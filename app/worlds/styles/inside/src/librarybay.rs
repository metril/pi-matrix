// Converted from the JS world "librarybay" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("librarybay.bin");
static BLOBS: [&[u8]; 13] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 0] = [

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
    A_: JC<Ta<u8>>,
    H_: JC<Ta<u8>>,
    U_: JC<Ta<u8>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r) } } }
pub struct S2 {
    n_: Cell<Sym>,
    f_: Cell<f64>,
    c_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
    b_: Cell<Sym>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { n_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r), r_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S3 {
    ev_: JC<R<S4>>,
    wk_: JC<R<S5>>,
    libbay_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), libbay_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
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
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S6 {
    q_: JC<NMap<Arr<f64>>>,
    cl_: JC<Arr<R<S14>>>,
    pr_: JC<Arr<R<S14>>>,
    hh_: JC<Arr<R<S14>>>,
    lp_: JC<Arr<f64>>,
    trk_: JC<Ta<f32>>,
    age_: Cell<f64>,
    tw_: Cell<f64>,
    dr_: Cell<f64>,
    sd_: Cell<f64>,
    swp_: Cell<f64>,
    wv_: Cell<f64>,
    gl_: Cell<f64>,
    gv_: Cell<f64>,
    bow_: Cell<f64>,
    pg_: Cell<Sym>,
    L_: JC<Arr<Ta<f64>>>,
    cat_: JC<R<S15>>,
    dt_: Cell<f64>,
    dump_: Cell<f64>,
    cp_: Cell<Sym>,
    ci_: Cell<f64>,
    ct_: Cell<f64>,
    sfr_: JC<R<S16>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { q_: Ld::ld(r), cl_: Ld::ld(r), pr_: Ld::ld(r), hh_: Ld::ld(r), lp_: Ld::ld(r), trk_: Ld::ld(r), age_: Ld::ld(r), tw_: Ld::ld(r), dr_: Ld::ld(r), sd_: Ld::ld(r), swp_: Ld::ld(r), wv_: Ld::ld(r), gl_: Ld::ld(r), gv_: Ld::ld(r), bow_: Ld::ld(r), pg_: Ld::ld(r), L_: Ld::ld(r), cat_: Ld::ld(r), dt_: Ld::ld(r), dump_: Ld::ld(r), cp_: Ld::ld(r), ci_: Ld::ld(r), ct_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S37>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S8 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S5>>,
    el_: Cell<f64>,
    sky_: JC<Arr<[f64; 3]>>,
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
    sa_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S10 {
    page_: Cell<Sym>,
    pg_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    hc_: JC<Arr<f64>>,
    fd_: JC<Arr<f64>>,
    tr_: JC<Arr<f64>>,
    lr_: JC<Arr<f64>>,
    bm_: JC<Arr<f64>>,
    mO_: JC<NMap<Arr<f64>>>,
    pn_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    warm_: Cell<f64>,
    la_: Cell<f64>,
    lb_: Cell<f64>,
    fire_: Cell<f64>,
    fi0_: Cell<f64>,
    bow_: Cell<f64>,
    pw_: Cell<f64>,
    pool_: Cell<f64>,
    fogc_: JC<Arr<f64>>,
    fl_: Cell<f64>,
    fx_: Cell<[f64; 2]>,
    tw_: Cell<f64>,
    skA_: JC<Arr<f64>>,
    skB_: JC<Arr<f64>>,
    gu_: Cell<f64>,
    gl_: Cell<f64>,
    frost_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), hc_: Ld::ld(r), fd_: Ld::ld(r), tr_: Ld::ld(r), lr_: Ld::ld(r), bm_: Ld::ld(r), mO_: Ld::ld(r), pn_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), warm_: Ld::ld(r), la_: Ld::ld(r), lb_: Ld::ld(r), fire_: Ld::ld(r), fi0_: Ld::ld(r), bow_: Ld::ld(r), pw_: Ld::ld(r), pool_: Ld::ld(r), fogc_: Ld::ld(r), fl_: Ld::ld(r), fx_: Ld::ld(r), tw_: Ld::ld(r), skA_: Ld::ld(r), skB_: Ld::ld(r), gu_: Ld::ld(r), gl_: Ld::ld(r), frost_: Ld::ld(r) } } }
pub struct S11 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S12 {
    /// day dusk night
    d: [JC<R<S11>>; 3],
    x: Extra<R<S11>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 3] = [Sym(334), Sym(135), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 334 => Some(0), 135 => Some(1), 134 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    a_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<bool>,
    k_: Cell<f64>,
    p_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    d_: Cell<f64>,
    f_: Cell<f64>,
    m_: Cell<Sym>,
    l_: Cell<f64>,
    u_: Cell<f64>,
    a_: Cell<f64>,
    mv_: Cell<f64>,
    fl_: Cell<f64>,
    j_: Cell<f64>,
    tg_: Cell<f64>,
    bx_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), d_: Ld::ld(r), f_: Ld::ld(r), m_: Ld::ld(r), l_: Ld::ld(r), u_: Ld::ld(r), a_: Ld::ld(r), mv_: Ld::ld(r), fl_: Ld::ld(r), j_: Ld::ld(r), tg_: Ld::ld(r), bx_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S25>>,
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S17 {
    /// step low tall gale cold treeA treeB treeC lid
    d: [JC<R<S18>>; 9],
    x: Extra<R<S18>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 9] = [Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(335), Sym(336), Sym(337), Sym(338)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 248 => Some(0), 249 => Some(1), 250 => Some(2), 251 => Some(3), 252 => Some(4), 335 => Some(5), 336 => Some(6), 337 => Some(7), 338 => Some(8), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
    d_: JC<Ta<u8>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S19 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 12] = [Sym(133), Sym(339), Sym(340), Sym(341), Sym(342), Sym(132), Sym(343), Sym(344), Sym(345), Sym(131), Sym(346), Sym(130)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 339 => Some(1), 340 => Some(2), 341 => Some(3), 342 => Some(4), 132 => Some(5), 343 => Some(6), 344 => Some(7), 345 => Some(8), 131 => Some(9), 346 => Some(10), 130 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> Sym { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [Cell<Sym>; 36],
    x: Extra<Sym>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 36] = [Sym(347), Sym(173), Sym(175), Sym(348), Sym(349), Sym(350), Sym(351), Sym(352), Sym(353), Sym(354), Sym(355), Sym(356), Sym(357), Sym(358), Sym(359), Sym(360), Sym(361), Sym(362), Sym(363), Sym(179), Sym(181), Sym(364), Sym(365), Sym(366), Sym(367), Sym(368), Sym(369), Sym(370), Sym(371), Sym(372), Sym(373), Sym(374), Sym(375), Sym(376), Sym(377), Sym(378)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 347 => Some(0), 173 => Some(1), 175 => Some(2), 348 => Some(3), 349 => Some(4), 350 => Some(5), 351 => Some(6), 352 => Some(7), 353 => Some(8), 354 => Some(9), 355 => Some(10), 356 => Some(11), 357 => Some(12), 358 => Some(13), 359 => Some(14), 360 => Some(15), 361 => Some(16), 362 => Some(17), 363 => Some(18), 179 => Some(19), 181 => Some(20), 364 => Some(21), 365 => Some(22), 366 => Some(23), 367 => Some(24), 368 => Some(25), 369 => Some(26), 370 => Some(27), 371 => Some(28), 372 => Some(29), 373 => Some(30), 374 => Some(31), 375 => Some(32), 376 => Some(33), 377 => Some(34), 378 => Some(35), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Sym { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2 R0 D0 E0 F0 O0 S0
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 30] = [Sym(173), Sym(349), Sym(352), Sym(355), Sym(358), Sym(361), Sym(179), Sym(365), Sym(368), Sym(371), Sym(374), Sym(377), Sym(175), Sym(350), Sym(353), Sym(356), Sym(359), Sym(362), Sym(181), Sym(366), Sym(369), Sym(372), Sym(375), Sym(378), Sym(360), Sym(363), Sym(367), Sym(357), Sym(354), Sym(376)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 349 => Some(1), 352 => Some(2), 355 => Some(3), 358 => Some(4), 361 => Some(5), 179 => Some(6), 365 => Some(7), 368 => Some(8), 371 => Some(9), 374 => Some(10), 377 => Some(11), 175 => Some(12), 350 => Some(13), 353 => Some(14), 356 => Some(15), 359 => Some(16), 362 => Some(17), 181 => Some(18), 366 => Some(19), 369 => Some(20), 372 => Some(21), 375 => Some(22), 378 => Some(23), 360 => Some(24), 363 => Some(25), 367 => Some(26), 357 => Some(27), 354 => Some(28), 376 => Some(29), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// C0 P0 W0 O0 G0 H0 F0 R0 D0 E0 N0 S0 C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2
    d: [Cell<[f64; 3]>; 36],
    x: Extra<[f64; 3]>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 36] = [Sym(347), Sym(348), Sym(351), Sym(354), Sym(373), Sym(364), Sym(357), Sym(360), Sym(363), Sym(367), Sym(370), Sym(376), Sym(173), Sym(349), Sym(352), Sym(355), Sym(358), Sym(361), Sym(179), Sym(365), Sym(368), Sym(371), Sym(374), Sym(377), Sym(175), Sym(350), Sym(353), Sym(356), Sym(359), Sym(362), Sym(181), Sym(366), Sym(369), Sym(372), Sym(375), Sym(378)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 347 => Some(0), 348 => Some(1), 351 => Some(2), 354 => Some(3), 373 => Some(4), 364 => Some(5), 357 => Some(6), 360 => Some(7), 363 => Some(8), 367 => Some(9), 370 => Some(10), 376 => Some(11), 173 => Some(12), 349 => Some(13), 352 => Some(14), 355 => Some(15), 358 => Some(16), 361 => Some(17), 179 => Some(18), 365 => Some(19), 368 => Some(20), 371 => Some(21), 374 => Some(22), 377 => Some(23), 175 => Some(24), 350 => Some(25), 353 => Some(26), 356 => Some(27), 359 => Some(28), 362 => Some(29), 181 => Some(30), 366 => Some(31), 369 => Some(32), 372 => Some(33), 375 => Some(34), 378 => Some(35), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S25 {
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
    en_: JC<Arr<R<S26>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S28 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<Sym>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S29 {
    /// a b
    d: [JC<Arr<f64>>; 2],
    x: Extra<Arr<f64>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 2] = [Sym(99), Sym(100)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
    a_: JC<Arr<f64>>,
    b_: JC<Arr<f64>>,
    f_: JC<Arr<f64>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { p_: Ld::ld(r), c_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S31 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<Sym>>; 36],
    x: Extra<Arr<Sym>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 36] = [Sym(347), Sym(173), Sym(175), Sym(348), Sym(349), Sym(350), Sym(351), Sym(352), Sym(353), Sym(354), Sym(355), Sym(356), Sym(357), Sym(358), Sym(359), Sym(360), Sym(361), Sym(362), Sym(363), Sym(179), Sym(181), Sym(364), Sym(365), Sym(366), Sym(367), Sym(368), Sym(369), Sym(370), Sym(371), Sym(372), Sym(373), Sym(374), Sym(375), Sym(376), Sym(377), Sym(378)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 347 => Some(0), 173 => Some(1), 175 => Some(2), 348 => Some(3), 349 => Some(4), 350 => Some(5), 351 => Some(6), 352 => Some(7), 353 => Some(8), 354 => Some(9), 355 => Some(10), 356 => Some(11), 357 => Some(12), 358 => Some(13), 359 => Some(14), 360 => Some(15), 361 => Some(16), 362 => Some(17), 363 => Some(18), 179 => Some(19), 181 => Some(20), 364 => Some(21), 365 => Some(22), 366 => Some(23), 367 => Some(24), 368 => Some(25), 369 => Some(26), 370 => Some(27), 371 => Some(28), 372 => Some(29), 373 => Some(30), 374 => Some(31), 375 => Some(32), 376 => Some(33), 377 => Some(34), 378 => Some(35), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 36] = [Sym(347), Sym(173), Sym(175), Sym(348), Sym(349), Sym(350), Sym(351), Sym(352), Sym(353), Sym(354), Sym(355), Sym(356), Sym(357), Sym(358), Sym(359), Sym(360), Sym(361), Sym(362), Sym(363), Sym(179), Sym(181), Sym(364), Sym(365), Sym(366), Sym(367), Sym(368), Sym(369), Sym(370), Sym(371), Sym(372), Sym(373), Sym(374), Sym(375), Sym(376), Sym(377), Sym(378)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 347 => Some(0), 173 => Some(1), 175 => Some(2), 348 => Some(3), 349 => Some(4), 350 => Some(5), 351 => Some(6), 352 => Some(7), 353 => Some(8), 354 => Some(9), 355 => Some(10), 356 => Some(11), 357 => Some(12), 358 => Some(13), 359 => Some(14), 360 => Some(15), 361 => Some(16), 362 => Some(17), 363 => Some(18), 179 => Some(19), 181 => Some(20), 364 => Some(21), 365 => Some(22), 366 => Some(23), 367 => Some(24), 368 => Some(25), 369 => Some(26), 370 => Some(27), 371 => Some(28), 372 => Some(29), 373 => Some(30), 374 => Some(31), 375 => Some(32), 376 => Some(33), 377 => Some(34), 378 => Some(35), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    x_: Cell<f64>,
    p_: Cell<Sym>,
    f_: Cell<f64>,
    h_: Cell<f64>,
    b_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { x_: Ld::ld(r), p_: Ld::ld(r), f_: Ld::ld(r), h_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S34 {
    /// wash look lookl bat sit prowl chase curl str arch hearth hstr hsit hwash
    d: [JC<R<S33>>; 14],
    x: Extra<R<S33>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 14] = [Sym(155), Sym(310), Sym(311), Sym(157), Sym(307), Sym(312), Sym(152), Sym(309), Sym(153), Sym(154), Sym(313), Sym(314), Sym(316), Sym(315)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 155 => Some(0), 310 => Some(1), 311 => Some(2), 157 => Some(3), 307 => Some(4), 312 => Some(5), 152 => Some(6), 309 => Some(7), 153 => Some(8), 154 => Some(9), 313 => Some(10), 314 => Some(11), 316 => Some(12), 315 => Some(13), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> R<S33> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S33>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// curl wash back bat sit walk arch str
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 8] = [Sym(309), Sym(155), Sym(156), Sym(157), Sym(307), Sym(308), Sym(154), Sym(153)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 309 => Some(0), 155 => Some(1), 156 => Some(2), 157 => Some(3), 307 => Some(4), 308 => Some(5), 154 => Some(6), 153 => Some(7), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> f64 { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    /// w s o k n p m d
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 8] = [Sym(121), Sym(117), Sym(113), Sym(109), Sym(112), Sym(114), Sym(111), Sym(102)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 117 => Some(1), 113 => Some(2), 109 => Some(3), 112 => Some(4), 114 => Some(5), 111 => Some(6), 102 => Some(7), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_hc_7: NMap<[f64; 3]>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_TT_6276: Cell<f64>,
    g_DT_6277: Cell<f64>,
    g_FIRST_6278: Cell<bool>,
    g_ST_6279: JC<R<S6>>,
    g_G0_6280: JC<R<S10>>,
    g_PAL_6295: R<S20>,
    g_GR_6296: R<S21>,
    g_PN_6298: NMap<Arr<f64>>,
    g_MS_6300: JC<R<S17>>,
    g_STEP_6301: Arr<Sym>,
    g_LOW_6302: Arr<Sym>,
    g_TALL_6303: Arr<Sym>,
    g_CLD_6309: Arr<R<S27>>,
    g_TOWN_6314: Arr<R<S28>>,
    g_LAWN_6317: JC<Ta<u8>>,
    g_POND_6320: JC<Ta<f32>>,
    g_PUD_6321: JC<Ta<f32>>,
    g_SLU_6322: JC<Ta<f32>>,
    g_FLO_6325: Arr<[f64; 3]>,
    g_RIM_6327: Ta<i16>,
    g_PCOL_6328: Arr<f64>,
    g_LF_6338: Arr<[f64; 4]>,
    g_LINE_6343: Ta<f32>,
    g_CLN_6344: Arr<f64>,
    g_GLN_6345: Cell<f64>,
    g_MIST_6346: JC<Ta<f32>>,
    g_FERN_6347: JC<Ta<f32>>,
    g_LEAF_6359: Arr<Sym>,
    g_ROOM_6364: JC<R<S30>>,
    g_BK_6365: Arr<Arr<f64>>,
    g_LT_6374: Cell<[f64; 3]>,
    g_DUST_6380: Arr<[f64; 3]>,
    g_KH_6392: Arr<Sym>,
    g_KZ_6393: Arr<Sym>,
    g_KP_6394: Arr<Sym>,
    g_KS_6395: Arr<Sym>,
    g_KC_6396: Arr<Sym>,
    g_KW_6397: Arr<Sym>,
    g_KA_6398: Arr<Sym>,
    g_KG_6399: Arr<Sym>,
    g_KT_6400: R<S34>,
    g_KL_6401: R<S35>,
    g_CATN_6403: R<S31>,
    g_CATT_6404: R<S32>,
    g_CHAIR_6411: JC<R<S30>>,
    g_WARM_6414: R<S22>,
    g_LITE_6415: R<S23>,
    g_GN_6417: Arr<Sym>,
    g_TA_6418: Arr<[f64; 3]>,
    g_TB_6419: Arr<[f64; 3]>,
    g_TC_6420: Arr<[f64; 3]>,
}
impl Core for W {
    const ID: &'static str = "librarybay";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_TT_6276: Ld::ld(r), g_DT_6277: Ld::ld(r), g_FIRST_6278: Ld::ld(r), g_ST_6279: Ld::ld(r), g_G0_6280: Ld::ld(r), g_PAL_6295: Ld::ld(r), g_GR_6296: Ld::ld(r), g_PN_6298: Ld::ld(r), g_MS_6300: Ld::ld(r), g_STEP_6301: Ld::ld(r), g_LOW_6302: Ld::ld(r), g_TALL_6303: Ld::ld(r), g_CLD_6309: Ld::ld(r), g_TOWN_6314: Ld::ld(r), g_LAWN_6317: Ld::ld(r), g_POND_6320: Ld::ld(r), g_PUD_6321: Ld::ld(r), g_SLU_6322: Ld::ld(r), g_FLO_6325: Ld::ld(r), g_RIM_6327: Ld::ld(r), g_PCOL_6328: Ld::ld(r), g_LF_6338: Ld::ld(r), g_LINE_6343: Ld::ld(r), g_CLN_6344: Ld::ld(r), g_GLN_6345: Ld::ld(r), g_MIST_6346: Ld::ld(r), g_FERN_6347: Ld::ld(r), g_LEAF_6359: Ld::ld(r), g_ROOM_6364: Ld::ld(r), g_BK_6365: Ld::ld(r), g_LT_6374: Ld::ld(r), g_DUST_6380: Ld::ld(r), g_KH_6392: Ld::ld(r), g_KZ_6393: Ld::ld(r), g_KP_6394: Ld::ld(r), g_KS_6395: Ld::ld(r), g_KC_6396: Ld::ld(r), g_KW_6397: Ld::ld(r), g_KA_6398: Ld::ld(r), g_KG_6399: Ld::ld(r), g_KT_6400: Ld::ld(r), g_KL_6401: Ld::ld(r), g_CATN_6403: Ld::ld(r), g_CATT_6404: Ld::ld(r), g_CHAIR_6411: Ld::ld(r), g_WARM_6414: Ld::ld(r), g_LITE_6415: Ld::ld(r), g_GN_6417: Ld::ld(r), g_TA_6418: Ld::ld(r), g_TB_6419: Ld::ld(r), g_TC_6420: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1016(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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

    fn f_open_592(&self, n_3747: f64) -> R<S1> {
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
        let mut k_2_8484: i64 = 0;
        let mut k_3_8485: i64 = 0;
        let mut k_4_8486: i64 = 0;
        let mut i_2_8487: i64 = 0;
        let mut i_3_8488: i64 = 0;
        let mut i_4_8489: i64 = 0;
        let mut p_2_8494: i64 = 0;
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
        i_2_8487 = 0;;
        'l2: while (i_2_8487 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8487 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8487 = i_2_8487 + 1;
        }
        i_3_8488 = 0;;
        'l3: while (i_3_8488 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8488 = i_3_8488 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8489 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8489 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8489 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8489; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8489, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8489, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8484 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8489; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8484) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8485 = (H_3761.geti(i_4_8489) - p_3765);;
                    k_4_8486 = (if (k_3_8485 < (-1)) { 0 } else { (if (k_3_8485 < 0) { 1 } else { (if (k_3_8485 == 0) { 2 } else { (if (k_3_8485 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8494 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8489; let t6 = self.f_sym_594((4096 + (((p_2_8494 * 5) + k_4_8486) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
                }
                x_3751 = x_3751 + 1;
            }
            y_3752 = y_3752 + 1;
        }
        return { let t7 = n_3747; let t8 = R::new(S1 { A_: JC::new(A_3760.clone()), H_: JC::new(H_3761.clone()), U_: JC::new(U_3762.clone()) }); self.g_MAPS_3702.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4011: i64 = 0;
        i_4011 = 0;
        'l1: while (i_4011 < 11) {
            let _ = self.f_open_592((i_4011 as f64));
            i_4011 = i_4011 + 1;
        }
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

    fn f_C_1_0(&self, h_315: [f64; 3]) -> [f64; 3] {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315;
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

    fn f_toLab_11(&self, c_339: [f64; 3]) -> [f64; 3] {
        let mut r_340: f64 = f64::NAN;
        let mut g_341: f64 = f64::NAN;
        let mut b_342: f64 = f64::NAN;
        let mut l_343: f64 = f64::NAN;
        let mut m_344: f64 = f64::NAN;
        let mut s_345: f64 = f64::NAN;
        let mut c_2_7338: [f64; 3] = <[f64; 3]>::u();
        c_2_7338 = self.f_C_1_0(c_339);;
        r_340 = self.f_lin_9(c_2_7338[0]);
        g_341 = self.f_lin_9(c_2_7338[1]);
        b_342 = self.f_lin_9(c_2_7338[2]);
        l_343 = m::cbrt((((0.4122214708 * r_340) + (0.5363325363 * g_341)) + (0.0514459929 * b_342)));
        m_344 = m::cbrt((((0.2119034982 * r_340) + (0.6806995451 * g_341)) + (0.1073969566 * b_342)));
        s_345 = m::cbrt((((0.0883024619 * r_340) + (0.2817188376 * g_341)) + (0.6299787005 * b_342)));
        return [(((0.2104542553 * l_343) + (0.793617785 * m_344)) - (0.0040720468 * s_345)), (((1.9779984951 * l_343) - (2.428592205 * m_344)) + (0.4505937099 * s_345)), (((0.0259040371 * l_343) + (0.7827717662 * m_344)) - (0.808675766 * s_345))];
    }

    fn f_labOf_13(&self, h_350: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_350);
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

    fn f_fromLab_12(&self, L_346: [f64; 3]) -> [f64; 3] {
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut l_2_7339: f64 = f64::NAN;
        let mut m_2_7340: f64 = f64::NAN;
        let mut s_2_7341: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7339 = ((l_347 * l_347) * l_347);;
        m_2_7340 = ((m_348 * m_348) * m_348);;
        s_2_7341 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7339) - (3.3077115913 * m_2_7340)) + (0.2309699292 * s_2_7341))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7339) + (2.6097574011 * m_2_7340)) - (0.3413193965 * s_2_7341))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7339) - (0.7034186147 * m_2_7340)) + (1.707614701 * s_2_7341))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
        let mut k_716: Arr<R<S13>> = <Arr<R<S13>>>::u();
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_719: f64 = b0_;         return self.f_mixLab_14(k_716.at((i_717 - 1)).c_.r().getf(n_719), k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S9> {
        let mut s_815: R<S5> = <R<S5>>::u();
        let mut T_816: R<S11> = <R<S11>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t2 = self.g_TOD_84.dg(o_814.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t3 = c_813.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(130));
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
        {  let t16 = self.f_clamp_2_0((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_grid_642(&self, n_4331: i64, fn_4332: u16) -> Arr<R<S14>> {
        let mut a_4333: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_4334: i64 = 0;
        a_4333 = Arr::<R<S14>>::of(vec![]);
        i_4334 = 0;
        'l1: while (i_4334 < n_4331) {
            let _ = a_4333.clone().push(self.call0(fn_4332, (i_4334 as f64)));
            i_4334 = i_4334 + 1;
        }
        return a_4333.clone();
    }

    fn f_newState_1002(&self) -> R<S6> {
        return { let t0: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t1: Arr<R<S14>> = self.f_grid_642(6, 1003); let t2: Arr<R<S14>> = self.f_grid_642(90, 1004); let t3: Arr<R<S14>> = self.f_grid_642(26, 1005); let t4: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9]); let t5: Ta<f32> = Ta::<f32>::new(90.0); let t6: f64 = 60.0; let t7: f64 = 1e-9; let t8: f64 = 1e-9; let t9: f64 = 1.2; let t10: f64 = 1e-9; let t11: f64 = 1e-9; let t12: f64 = 2.3; let t13: f64 = 1e-9; let t14: f64 = 0.0; let t15: Sym = Sym(0); let t16: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t17: R<S15> = <R<S15>>::u(); let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: Sym = Sym(0); let t21: f64 = 0.0; let t22: f64 = 1e-9; R::new(S6 { q_: JC::new(t0), cl_: JC::new(t1), pr_: JC::new(t2), hh_: JC::new(t3), lp_: JC::new(t4), trk_: JC::new(t5), age_: Cell::new(t6), tw_: Cell::new(t7), dr_: Cell::new(t8), sd_: Cell::new(t9), swp_: Cell::new(t10), wv_: Cell::new(t11), gl_: Cell::new(t12), gv_: Cell::new(t13), bow_: Cell::new(t14), pg_: Cell::new(t15), L_: JC::new(t16), cat_: JC::new(t17), dt_: Cell::new(t18), dump_: Cell::new(t19), cp_: Cell::new(t20), ci_: Cell::new(t21), ct_: Cell::new(t22), sfr_: JC::new(<R<S16>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN) }) };
    }

    fn f_hsh_900_0(&self, n_6425: f64) -> f64 {
        let mut s_6426: f64 = f64::NAN;
        s_6426 = (m::sin(((n_6425 * 127.1) + 5.3)) * 43758.5453);
        return (s_6426 - (i64f(m::floor(s_6426)) as f64));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hand2_916(&self, R_6515: &Arr<Sym>, w_6516: i64) -> R<S18> {
        let mut h_6517: i64 = 0;
        let mut A_6518: Ta<u8> = <Ta<u8>>::u();
        let mut D_6519: Ta<u8> = <Ta<u8>>::u();
        let mut x_6520: i64 = 0;
        let mut y_6521: i64 = 0;
        h_6517 = R_6515.len();
        A_6518 = Ta::<u8>::new(((w_6516 * h_6517) as f64));
        D_6519 = Ta::<u8>::new(((w_6516 * h_6517) as f64));
        y_6521 = 0;;
        'l1: while (y_6521 < h_6517) {
            x_6520 = 0;;
            'l2: while (x_6520 < w_6516) {
                A_6518.set(((y_6521 * w_6516) + x_6520), { let t0 = self.st.to_num(self.st.char_at(R_6515.get(y_6521), (x_6520 as f64))); if tr(t0) { t0 } else { 0.0 } });;
                { let t1 = ((y_6521 * w_6516) + x_6520); let t2 = self.f_clamp_2_1(i64f(m::round((((236.0 - (m::abs(((y_6521 as f64) - ((h_6517 as f64) / 2.0))) * 9.0)) - (m::abs(((x_6520 as f64) - ((w_6516 as f64) / 2.0))) * 5.0)) - (self.f_hsh_900_0((((x_6520 as f64) * 3.7) + ((y_6521 as f64) * 9.1))) * 24.0)))), 1, 255); D_6519.seti(t1, t2); };
                x_6520 = x_6520 + 1;
            }
            y_6521 = y_6521 + 1;
        }
        return R::new(S18 { w_: Cell::new((w_6516 as f64)), h_: Cell::new((h_6517 as f64)), a_: JC::new(A_6518.clone()), d_: JC::new(D_6519.clone()) });
    }

    fn f_q_906(&self, i_6470: f64, j_6471: i64, p_6464: f64, s_6463: i64) -> f64 {
        let mut i_6470 = i_6470;
        if tr(p_6464) {
            i_6470 = (((i_6470 % p_6464) + p_6464) % p_6464);;
        }
        return self.f_hsh_900_0((((i_6470 * 3.17) + ((j_6471 as f64) * 57.3)) + ((s_6463 as f64) * 11.9)));
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_vn_905(&self, x_6461: f64, y_6462: f64, s_6463: i64, p_6464: f64) -> f64 {
        let mut a_6465: i64 = 0;
        let mut b_6466: i64 = 0;
        let mut u_6467: f64 = f64::NAN;
        let mut v_6468: f64 = f64::NAN;
        let mut u_2_9681: f64 = f64::NAN;
        let mut v_2_9682: f64 = f64::NAN;
        a_6465 = i64f(m::floor(x_6461));
        b_6466 = i64f(m::floor(y_6462));
        u_6467 = (x_6461 - (a_6465 as f64));
        v_6468 = (y_6462 - (b_6466 as f64));
        u_2_9681 = ((u_6467 * u_6467) * (3.0 - (2.0 * u_6467)));;
        v_2_9682 = ((v_6468 * v_6468) * (3.0 - (2.0 * v_6468)));;
        return self.f_lerp_3_0(self.f_lerp_3_0(self.f_q_906((a_6465 as f64), b_6466, p_6464, s_6463), self.f_q_906(((a_6465 + 1) as f64), b_6466, p_6464, s_6463), u_2_9681), self.f_lerp_3_0(self.f_q_906((a_6465 as f64), (b_6466 + 1), p_6464, s_6463), self.f_q_906(((a_6465 + 1) as f64), (b_6466 + 1), p_6464, s_6463), u_2_9681), v_2_9682);
    }

    fn f_mass_907(&self, w_6472: i64, h_6473: i64, sd_6474: i64, shape_6475: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>, sx_6476: f64, sy_6477: f64, light_6478: u16, rg_6479: f64) -> R<S18> {
        let mut A_6480: Ta<u8> = <Ta<u8>>::u();
        let mut D_6481: Ta<u8> = <Ta<u8>>::u();
        let mut x_6482: i64 = 0;
        let mut y_6483: i64 = 0;
        let mut d_6484: f64 = f64::NAN;
        let mut t_6485: i64 = 0;
        let mut k_6486: i64 = 0;
        let mut rg_2_9683: f64 = f64::NAN;
        let mut x_2_9684: i64 = 0;
        let mut t_3_9686: i64 = 0;
        let mut y_3_9688: i64 = 0;
        rg_2_9683 = { let t0 = rg_6479; if tr(t0) { t0 } else { 1.0 } };;
        A_6480 = Ta::<u8>::new(((w_6472 * h_6473) as f64));
        D_6481 = Ta::<u8>::new(((w_6472 * h_6473) as f64));
        x_6482 = 0;;
        'l1: while (x_6482 < w_6472) {
            t_6485 = (-1);;
            y_6483 = 0;;
            'l2: while (y_6483 < h_6473) {
                'c2: {
                    d_6484 = (((shape_6475.f())(self, (((x_6482 as f64) + 0.5) / (w_6472 as f64)), (((y_6483 as f64) + 0.5) / (h_6473 as f64))) + (((self.f_vn_905(((x_6482 as f64) / sx_6476), ((y_6483 as f64) / sy_6477), sd_6474, f64::NAN) - 0.5) * 0.9) * rg_2_9683)) + (((self.f_vn_905((((x_6482 as f64) / sx_6476) * 2.3), (((y_6483 as f64) / sy_6477) * 2.3), (sd_6474 + 5), f64::NAN) - 0.5) * 0.45) * rg_2_9683));;
                    if (d_6484 <= 0.0) {
                        break 'c2;
                    }
                    if (t_6485 < 0) {
                        t_6485 = y_6483;;
                    }
                    k_6486 = ((y_6483 * w_6472) + x_6482);;
                    { let t1 = k_6486; let t2 = self.call1(light_6478, (((x_6482 as f64) + 0.5) / (w_6472 as f64)), (((y_6483 as f64) + 0.5) / (h_6473 as f64)), ((y_6483 - t_6485) as f64), self.f_vn_905((((x_6482 as f64) / sx_6476) * 1.6), (((y_6483 as f64) / sy_6477) * 1.6), (sd_6474 + 9), f64::NAN), d_6484); A_6480.set(t1, t2); };
                    { let t3 = k_6486; let t4 = self.f_clamp_2_1(i64f(m::round((d_6484 * 190.0))), 1, 255); D_6481.seti(t3, t4); };
                }
                y_6483 = y_6483 + 1;
            }
            x_6482 = x_6482 + 1;
        }
        y_3_9688 = 0;;
        'l3: while (y_3_9688 < h_6473) {
            x_2_9684 = 0;;
            'l4: while (x_2_9684 < w_6472) {
                if (A_6480.geti(((y_3_9688 * w_6472) + x_2_9684)) != 0) {
                    t_3_9686 = 0;;
                    if ((x_2_9684 != 0) && (A_6480.geti((((y_3_9688 * w_6472) + x_2_9684) - 1)) != 0)) {
                        t_3_9686 = t_3_9686 + 1;
                    }
                    if ((x_2_9684 < (w_6472 - 1)) && (A_6480.geti((((y_3_9688 * w_6472) + x_2_9684) + 1)) != 0)) {
                        t_3_9686 = t_3_9686 + 1;
                    }
                    if ((y_3_9688 != 0) && (A_6480.geti((((y_3_9688 * w_6472) - w_6472) + x_2_9684)) != 0)) {
                        t_3_9686 = t_3_9686 + 1;
                    }
                    if ((y_3_9688 < (h_6473 - 1)) && (A_6480.geti((((y_3_9688 * w_6472) + w_6472) + x_2_9684)) != 0)) {
                        t_3_9686 = t_3_9686 + 1;
                    }
                    if (t_3_9686 < 2) {
                        A_6480.seti(((y_3_9688 * w_6472) + x_2_9684), 0);;
                    }
                }
                x_2_9684 = x_2_9684 + 1;
            }
            y_3_9688 = y_3_9688 + 1;
        }
        return R::new(S18 { w_: Cell::new((w_6472 as f64)), h_: Cell::new((h_6473 as f64)), a_: JC::new(A_6480.clone()), d_: JC::new(D_6481.clone()) });
    }

    fn f_ell_909(&self, cx_6499: f64, cy_6500: f64, rx_6501: f64, ry_6502: f64, fl_6503: f64) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let cx_6499 = cx_6499.clone(); let rx_6501 = rx_6501.clone(); let cy_6500 = cy_6500.clone(); let ry_6502 = ry_6502.clone(); let fl_6503 = fl_6503.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6504: f64 = a0_; let mut v_6505: f64 = a1_;         let mut u_2_9698: f64 = f64::NAN;
        let mut v_2_9699: f64 = f64::NAN;
        u_2_9698 = ((u_6504 - cx_6499) / rx_6501);;
        v_2_9699 = ((v_6505 - cy_6500) / ry_6502);;
        if (v_2_9699 > 0.0) {
            v_2_9699 = (v_2_9699 * { let t0 = fl_6503; if tr(t0) { t0 } else { 1.0 } });;
        }
        return ((1.0 - (u_2_9698 * u_2_9698)) - (v_2_9699 * v_2_9699));
 } }); FnV::of(r_) };
    }

    fn f_any_911(&self, a_6506: &Arr<FnV<dyn Fn(&W, f64, f64) -> f64 + 'static>>) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let a_6506 = a_6506.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6507: f64 = a0_; let mut v_6508: f64 = a1_;         let mut m_6509: f64 = f64::NAN;
        let mut i_6510: i64 = 0;
        m_6509 = -9.0;
        i_6510 = 0;;
        'l1: while (i_6510 < a_6506.len()) {
            m_6509 = m::max(m_6509, (a_6506.get(i_6510).f())(w_, u_6507, v_6508));;
            i_6510 = i_6510 + 1;
        }
        return m_6509;
 } }); FnV::of(r_) };
    }

    fn f_masses_917(&self) -> R<S17> {
        let mut x_6524: i64 = 0;
        let mut y_6525: i64 = 0;
        let mut n_6526: f64 = f64::NAN;
        let mut A_6527: Ta<u8> = <Ta<u8>>::u();
        let mut D_6528: f64 = f64::NAN;
        if self.g_MS_6300.get().some() {
            return self.g_MS_6300.get();
        }
        self.g_MS_6300.set({ let t0: R<S18> = self.f_hand2_916(&self.g_STEP_6301, 40); let t1: R<S18> = self.f_hand2_916(&self.g_LOW_6302, 28); let t2: R<S18> = self.f_hand2_916(&self.g_TALL_6303, 44); let t3: R<S18> = self.f_mass_907(52, 7, 31, &{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6537: f64 = a0_; let mut v_6538: f64 = a1_;         let mut c_6539: f64 = f64::NAN;
        c_6539 = (0.35 + (u_6537 * 0.35));
        return ((0.8 - m::sq(((v_6538 - c_6539) / (0.36 - (0.24 * u_6537))))) - m::pow(((u_6537 - 0.42) / 0.46), 4.0));
 } }); FnV::of(r_) }, 7.0, 2.0, 918, f64::NAN); let t4: R<S18> = self.f_mass_907(46, 9, 58, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.66, 0.5, 0.3, 0.56, 1.5), self.f_ell_909(0.3, 0.42, 0.3, 0.36, 1.3)])), 4.4, 2.5, 921, f64::NAN); let t5: R<S18> = self.f_mass_907(26, 22, 12, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.55, 0.36, 0.34, 0.3, 1.1), self.f_ell_909(0.3, 0.6, 0.26, 0.24, 1.2), self.f_ell_909(0.76, 0.66, 0.2, 0.2, 1.3)])), 2.6, 2.2, 919, 0.8); let t6: R<S18> = self.f_mass_907(30, 27, 74, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.52, 0.3, 0.3, 0.27, 1.1), self.f_ell_909(0.68, 0.6, 0.3, 0.24, 1.2), self.f_ell_909(0.28, 0.56, 0.24, 0.18, 1.3)])), 2.5, 2.2, 919, 0.8); let t7: R<S18> = self.f_mass_907(13, 12, 33, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.5, 0.42, 0.4, 0.4, 1.1), self.f_ell_909(0.6, 0.7, 0.36, 0.22, 1.2)])), 2.3, 2.0, 919, 0.75); R::new(S17 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(<R<S18>>::u())], x: Default::default() }) });;
        A_6527 = Ta::<u8>::new(((160 * 22) as f64));;
        x_6524 = 0;;
        'l1: while (x_6524 < 160) {
            n_6526 = ((7.0 + (9.0 * self.f_vn_905(((x_6524 as f64) / 20.0), 0.5, 14, 8.0))) + (4.0 * self.f_vn_905(((x_6524 as f64) / 5.0), 2.5, 16, 32.0)));;
            y_6525 = 0;;
            'l2: while (((y_6525 as f64) < n_6526) && (y_6525 < 22)) {
                D_6528 = (((self.f_vn_905(((x_6524 as f64) / 20.0), ((y_6525 as f64) / 5.0), 42, 8.0) * 0.75) + (self.f_vn_905(((x_6524 as f64) / 8.0), ((y_6525 as f64) / 3.0), 44, 20.0) * 0.25)) + (if ((n_6526 - (y_6525 as f64)) < 2.4) { 0.16 } else { 0.0 }));;
                A_6527.seti(((y_6525 * 160) + x_6524), (if (D_6528 < 0.36) { 1 } else { (if (D_6528 < 0.5) { 2 } else { (if (D_6528 < 0.66) { 3 } else { 4 }) }) }));;
                y_6525 = y_6525 + 1;
            }
            x_6524 = x_6524 + 1;
        }
        self.g_MS_6300.r().d[8].set(R::new(S18 { w_: Cell::new(160.0), h_: Cell::new(22.0), a_: JC::new(A_6527.clone()), d_: JC::new(<Ta<u8>>::u()) }));;
        return self.g_MS_6300.get();
    }

    fn f_lawn0_931(&self) {
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut v_6630: i64 = 0;
        let mut q_6631: i64 = 0;
        let mut e_6632: i64 = 0;
        let mut q_2_9742: f64 = f64::NAN;
        self.g_LAWN_6317.set(Ta::<u8>::new(((128 * 18) as f64)));;
        self.g_POND_6320.set(Ta::<f32>::new(((128 * 18) as f64)));;
        self.g_PUD_6321.set(Ta::<f32>::new(((128 * 18) as f64)));;
        self.g_SLU_6322.set(Ta::<f32>::new(((128 * 18) as f64)));;
        y_6629 = 0;;
        'l1: while (y_6629 < 18) {
            x_6628 = 0;;
            'l2: while (x_6628 < 128) {
                e_6632 = ((y_6629 * 128) + x_6628);;
                v_6630 = (1 + (if (self.f_vn_905(((x_6628 as f64) / 11.0), ((y_6629 as f64) / 2.5), 3, f64::NAN) > 0.62) { 1 } else { 0 }));;
                q_6631 = (y_6629 + 28);;
                if (m::abs((((q_6631 as f64) - 32.6) - (m::sin(((x_6628 as f64) * 0.09)) * 0.7))) < 0.9) {
                    v_6630 = 3;;
                }
                if (((q_6631 > 42) && (x_6628 > (74 - ((q_6631 - 42) * 3)))) && (x_6628 < (82 - ((q_6631 - 42) * 2)))) {
                    v_6630 = 3;;
                }
                if ((q_6631 == 43) && (self.f_hsh_900_0(((x_6628 as f64) * 0.7)) > 0.5)) {
                    v_6630 = 4;;
                }
                if (y_6629 < 2) {
                    v_6630 = 5;;
                }
                self.g_LAWN_6317.r().seti(e_6632, v_6630);;
                q_2_9742 = (((1.0 - m::sq((((x_6628 - 63) as f64) / 23.0))) - m::sq((((q_6631 as f64) - 38.4) / 4.1))) + ((self.f_vn_905(((x_6628 as f64) / 7.0), ((y_6629 as f64) / 3.0), 61, f64::NAN) - 0.5) * 0.36));;
                self.g_POND_6320.r().set(e_6632, q_2_9742);;
                { let t0 = self.g_PUD_6321.get(); let t1 = e_6632; let t2 = (self.f_vn_905(((x_6628 as f64) / 9.0), ((y_6629 as f64) / 1.6), 8, f64::NAN) * (if (v_6630 == 3) { 0.7 } else { 1.0 })); t0.set(t1, t2); };
                { let t3 = self.g_SLU_6322.get(); let t4 = e_6632; let t5 = self.f_vn_905(((x_6628 as f64) / 4.6), ((y_6629 as f64) / 1.3), 18, f64::NAN); t3.set(t4, t5); };
                x_6628 = x_6628 + 1;
            }
            y_6629 = y_6629 + 1;
        }
    }

    fn f_inGlass_949(&self, x_6815: i64, y_6816: i64) -> bool {
        return ((((((x_6815 > 26) && (x_6815 < 38)) && (y_6816 > 3)) && (y_6816 < 46)) || ((((x_6815 > 41) && (x_6815 < 90)) && (y_6816 > 3)) && (y_6816 < 44))) || ((((x_6815 > 92) && (x_6815 < 105)) && (y_6816 > 3)) && (y_6816 < 46)));
    }

    fn f_put_951(&self, x_6825: f64, y_6826: f64, o_6827: f64) {
        let mut e_6828: i64 = 0;
        let mut x_2_9839: i64 = 0;
        let mut y_2_9840: i64 = 0;
        x_2_9839 = i64f(m::round(x_6825));;
        y_2_9840 = i64f(m::round(y_6826));;
        if !self.f_inGlass_949(x_2_9839, y_2_9840) {
            return;
        }
        e_6828 = ((y_2_9840 * 128) + x_2_9839);
        if (!tr(self.g_FERN_6347.r().get(e_6828)) || (o_6827 < m::abs(self.g_FERN_6347.r().get(e_6828)))) {
            self.g_FERN_6347.r().set(e_6828, o_6827);;
        }
    }

    fn f_frond_952(&self, x_6829: f64, y_6830: f64, a_6831: f64, n_6832: f64, o0_6833: f64, bend_6834: f64, f_6835: f64) {
        let mut a_6831 = a_6831;
        let mut j_6836: i64 = 0;
        let mut k_6837: i64 = 0;
        let mut m_6838: f64 = f64::NAN;
        let mut s_6839: i64 = 0;
        let mut X_6840: f64 = f64::NAN;
        let mut Y_6841: f64 = f64::NAN;
        let mut o_6842: f64 = f64::NAN;
        X_6840 = x_6829;
        Y_6841 = y_6830;
        j_6836 = 0;;
        'l1: while ((j_6836 as f64) < n_6832) {
            a_6831 = (a_6831 + bend_6834);;
            X_6840 = (X_6840 + m::cos(a_6831));;
            Y_6841 = (Y_6841 + m::sin(a_6831));;
            o_6842 = (o0_6833 + ((0.62 * (j_6836 as f64)) / 22.0));;
            self.f_put_951(X_6840, Y_6841, o_6842);
            if ((j_6836 % 3) == 1) {
                m_6838 = (((n_6832 - (j_6836 as f64)) * 0.36) + 1.5);;
                s_6839 = (-1);;
                'l2: while (s_6839 < 2) {
                    k_6837 = 1;;
                    'l3: while ((k_6837 as f64) < m_6838) {
                        self.f_put_951((X_6840 + (m::cos((a_6831 + ((s_6839 as f64) * 0.8))) * (k_6837 as f64))), (Y_6841 + (m::sin((a_6831 + ((s_6839 as f64) * 0.8))) * (k_6837 as f64))), ((o_6842 + ((k_6837 as f64) * 0.03)) + 0.02));
                        k_6837 = k_6837 + 1;
                    }
                    s_6839 = (s_6839 + 2);;
                }
            }
            if (tr(f_6835) && (j_6836 == (i32f(n_6832) >> (1 & 31)))) {
                self.f_frond_952(X_6840, Y_6841, ((a_6831 - (bend_6834 * 14.0)) - (if (bend_6834 > 0.0) { 0.7 } else { (-0.7) })), ((i32f((n_6832 * 0.55)) | i32i(0)) as f64), o_6842, (-bend_6834), 0.0);
            }
            j_6836 = j_6836 + 1;
        }
    }

    fn f_glass0_950(&self) {
        let mut x_6817: i64 = 0;
        let mut y_6818: i64 = 0;
        let mut q_6819: i64 = 0;
        let mut i_6820: i64 = 0;
        let mut r_6821: RngF = <RngF>::u();
        let mut Fz_6822: Arr<[f64; 7]> = <Arr<[f64; 7]>>::u();
        let mut q_3_9838: [f64; 7] = <[f64; 7]>::u();
        r_6821 = RngF::of(77.0);
        self.g_GLN_6345.set(1.0);;
        self.g_MIST_6346.set(Ta::<f32>::new(((128 * 48) as f64)));;
        self.g_FERN_6347.set(Ta::<f32>::new(((128 * 48) as f64)));;
        y_6818 = 0;;
        'l1: while (y_6818 < 48) {
            x_6817 = 24;;
            'l2: while (x_6817 < 108) {
                q_6819 = (if (x_6817 < 40) { (x_6817 - 26).min((38 - x_6817)) } else { (if (x_6817 < 91) { (x_6817 - 41).min((90 - x_6817)) } else { (x_6817 - 92).min((105 - x_6817)) }) });;
                { let t0 = self.g_MIST_6346.get(); let t1 = ((y_6818 * 128) + x_6817); let t2 = ((((self.f_clamp_2_0((((y_6818 - 20) as f64) / 24.0), 0, 1) * 0.8) + (self.f_clamp_2_0((1.0 - ((q_6819 as f64) / 9.0)), 0, 1) * 0.35)) + (self.f_clamp_2_0((((8 - y_6818) as f64) / 8.0), 0, 1) * 0.2)) + ((self.f_vn_905(((x_6817 as f64) / 6.0), ((y_6818 as f64) / 4.0), 91, f64::NAN) - 0.5) * 0.5)); t0.set(t1, t2); };
                x_6817 = x_6817 + 1;
            }
            y_6818 = y_6818 + 1;
        }
        Fz_6822 = Arr::<[f64; 7]>::of(vec![[89.0, 5.0, 2.45, 24.0, 0.02, (-0.03), 0.0], [89.0, 17.0, 2.75, 19.0, 0.1, 0.03, 0.0], [82.0, 4.0, 2.0, 12.0, 0.24, 0.04, 0.0], [89.0, 31.0, 2.9, 14.0, 0.3, 0.05, 0.0], [42.0, 7.0, 0.75, 12.0, 0.36, 0.04, 0.0], [104.0, 5.0, 2.0, 15.0, 0.04, (-0.03), 0.0], [104.0, 27.0, 2.6, 12.0, 0.2, 0.05, 0.0], [27.0, 5.0, 1.1, 15.0, 0.1, 0.03, 0.0], [27.0, 30.0, 0.4, 11.0, 0.24, (-0.05), 0.0]]);;
        i_6820 = 0;;
        'l3: while (i_6820 < Fz_6822.len()) {
            q_3_9838 = Fz_6822.get(i_6820);;
            self.f_frond_952(q_3_9838[0], q_3_9838[1], q_3_9838[2], q_3_9838[3], q_3_9838[4], q_3_9838[5], q_3_9838[6]);
            i_6820 = i_6820 + 1;
        }
    }

    fn f_C_1_1(&self, h_315: Sym) -> [f64; 3] {
        let mut c_316: [f64; 3] = <[f64; 3]>::u();
        let mut v_317: f64 = f64::NAN;
        c_316 = self.g_hc_7.get((h_315.0 as f64));
        if !c_316.some() {
            v_317 = self.st.parse_int(self.st.slice(h_315, 1.0, f64::NAN), 16 as u32);
            c_316 = { let t0 = h_315; let t1 = [((i32i((i32f(v_317) >> (16 & 31))) & i32i(255)) as f64), ((i32i((i32f(v_317) >> (8 & 31))) & i32i(255)) as f64), ((i32f(v_317) & i32i(255)) as f64)]; self.g_hc_7.set((t0.0 as f64), t1); t1 };;
        }
        return c_316;
    }

    fn f_PALN_914(&self, p_6512: Sym) -> Arr<f64> {
        let mut a_6513: Arr<f64> = <Arr<f64>>::u();
        if (self.g_PN_6298.get((p_6512.0 as f64))).some() {
            return self.g_PN_6298.get((p_6512.0 as f64));
        }
        a_6513 = Arr::<f64>::of(vec![]);
        (self.st.split(self.g_PAL_6295.dg(p_6512), Sym(34))).for_each(|b0_: Sym, b1_: i64| { let mut h_6514: Sym = b0_;         let mut h_2_9700: [f64; 3] = <[f64; 3]>::u();
        h_2_9700 = self.f_C_1_1(self.st.cat(Sym(37), h_6514));;
        let _ = { let t0 = a_6513.clone(); t0.push(h_2_9700[0]); t0.push(h_2_9700[1]); t0.push(h_2_9700[2]); t0.len() };
 });
        return { let t1 = p_6512; let t2 = a_6513.clone(); self.g_PN_6298.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_es_1006_0(&self, id_7222: Sym, v_7223: f64, r_7224: f64) -> f64 {
        let mut z_7225: Arr<f64> = <Arr<f64>>::u();
        let mut f_7226: f64 = f64::NAN;
        z_7225 = self.g_ST_6279.r().q_.r().get((id_7222.0 as f64));
        if !z_7225.clone().some() {
            z_7225 = { let t0 = (self.g_ST_6279.r().q_.get()); let t1 = id_7222; let t2 = Arr::<f64>::of(vec![(v_7223 + 1e-9), (v_7223 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7226 = (1.0 - m::exp(((-self.g_DT_6277.get()) * { let t3 = r_7224; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7225.get(0); let t5 = (t4 + ((v_7223 - z_7225.get(0)) * f_7226)); z_7225.set(0, t5);  };
        {  let t6 = z_7225.get(1); let t7 = (t6 + ((z_7225.get(0) - z_7225.get(1)) * f_7226)); z_7225.set(1, t7);  };
        return z_7225.get(1);
    }

    fn f_pc_1008(&self, j_7247: i64, Lg_7237: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7237.at(1).get((j_7247 * 3)), Lg_7237.at(1).get(((j_7247 * 3) + 1)), Lg_7237.at(1).get(((j_7247 * 3) + 2))]);
    }

    fn f_es_1006_1(&self, id_7222: Sym, v_7223: i64, r_7224: f64) -> f64 {
        let mut z_7225: Arr<f64> = <Arr<f64>>::u();
        let mut f_7226: f64 = f64::NAN;
        z_7225 = self.g_ST_6279.r().q_.r().get((id_7222.0 as f64));
        if !z_7225.clone().some() {
            z_7225 = { let t0 = (self.g_ST_6279.r().q_.get()); let t1 = id_7222; let t2 = Arr::<f64>::of(vec![((v_7223 as f64) + 1e-9), ((v_7223 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7226 = (1.0 - m::exp(((-self.g_DT_6277.get()) * { let t3 = r_7224; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7225.get(0); let t5 = (t4 + (((v_7223 as f64) - z_7225.get(0)) * f_7226)); z_7225.set(0, t5);  };
        {  let t6 = z_7225.get(1); let t7 = (t6 + ((z_7225.get(0) - z_7225.get(1)) * f_7226)); z_7225.set(1, t7);  };
        return z_7225.get(1);
    }

    fn f_C_1_2(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7334: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7335: Arr<f64> = <Arr<f64>>::u();
        a_2_7334 = self.f_C_1_2(&a_324);;
        b_2_7335 = self.f_C_1_2(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7334.get(0) + ((b_2_7335.get(0) - a_2_7334.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7334.get(1) + ((b_2_7335.get(1) - a_2_7334.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7334.get(2) + ((b_2_7335.get(2) - a_2_7334.get(2)) * t_326)))) as f64)]);
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_900_1(&self, n_6425: i64) -> f64 {
        let mut s_6426: f64 = f64::NAN;
        s_6426 = (m::sin((((n_6425 as f64) * 127.1) + 5.3)) * 43758.5453);
        return (s_6426 - (i64f(m::floor(s_6426)) as f64));
    }

    fn f_gust_1009(&self, z_7248: f64) -> f64 {
        let mut n_7249: i64 = 0;
        let mut p_7250: f64 = f64::NAN;
        n_7249 = i64f(m::floor((z_7248 / 6.5)));
        p_7250 = ((z_7248 / 6.5) - (n_7249 as f64));
        return ((self.f_smooth01_150(p_7250, 0.08, 0.32) * (1.0 - self.f_smooth01_150(p_7250, 0.45, 0.92))) * (0.75 + (0.25 * self.f_hsh_900_1(n_7249))));
    }

    fn f_pulse_913(&self, v_6511: f64) -> f64 {
        return (if (v_6511 < 0.0) { 0.0 } else { (if (v_6511 < 0.2) { (v_6511 / 0.2) } else { m::exp(((-(v_6511 - 0.2)) * 2.4)) }) });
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

    fn f_make_595(&self, c_3777: &R<S24>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(149)) { 1.0 } else { (if (c_3777.size_.get() == Sym(147)) { 0.66 } else { (if (c_3777.size_.get() == Sym(150)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8497: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8497 = (K_3783 - 1);;
        'l2: while (i_2_8497 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8497) * ((i_2_8497 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8497);;
            o_3795.set(i_2_8497, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8497 = i_2_8497 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(151) } };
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
        let mut j_2_8481: i64 = 0;
        let mut f_2_8482: f64 = f64::NAN;
        let mut g_2_8483: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8482 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8483 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8481 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8482)) + (l_g_NZ_3703.get((a_3745 + j_2_8481)) * f_2_8482)) * (1.0 - g_2_8483)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8482)) + (l_g_NZ_3703.get((b_3746 + j_2_8481)) * f_2_8482)) * g_2_8483));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S16>) {
        let mut k_3797: R<S2> = <R<S2>>::u();
        let mut M_3798: R<S1> = <R<S1>>::u();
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
        let mut m_3824: R<S25> = <R<S25>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8500: i64 = 0;
        let mut y_3_8501: i64 = 0;
        let mut y_4_8502: i64 = 0;
        let mut y_5_8503: i64 = 0;
        let mut y_6_8504: i64 = 0;
        let mut x_3_8506: i64 = 0;
        let mut x_4_8507: i64 = 0;
        let mut x_5_8508: i64 = 0;
        let mut d_3_8510: f64 = f64::NAN;
        let mut c_3_8512: i64 = 0;
        let mut c_4_8513: i64 = 0;
        let mut c_5_8514: i64 = 0;
        let mut b_3_8516: f64 = f64::NAN;
        let mut a_3_8518: f64 = f64::NAN;
        let mut a_4_8519: f64 = f64::NAN;
        let mut i_3_8521: i64 = 0;
        let mut i_4_8522: i64 = 0;
        let mut i_5_8523: i64 = 0;
        let mut p_3_8525: i64 = 0;
        let mut p_4_8526: f64 = f64::NAN;
        let mut j_3_8528: i64 = 0;
        let mut j_4_8529: i64 = 0;
        let mut q_3_8531: i64 = 0;
        let mut q_4_8532: f64 = f64::NAN;
        let mut g_3_8534: i64 = 0;
        let mut g_4_8535: f64 = f64::NAN;
        let mut g_5_8536: f64 = f64::NAN;
        let mut g_6_8537: f64 = f64::NAN;
        let mut g_7_8538: f64 = f64::NAN;
        let mut g_8_8539: f64 = f64::NAN;
        let mut e_3_8541: f64 = f64::NAN;
        let mut e_4_8542: R<S26> = <R<S26>>::u();
        let mut hi_3_8545: f64 = f64::NAN;
        let mut lo_3_8547: f64 = f64::NAN;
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
                g_3_8534 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8534, (a_3813 / d_3816));;
                    H_3822.set(g_3_8534, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8534, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8541 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8541 > 1.01) {
            i_3_8521 = 0;;
            'l5: while (i_3_8521 < A_3821.len()) {
                { let t0 = i_3_8521; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8521) - 0.45) * e_3_8541)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8521; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8521) - 0.4) * e_3_8541)), 0, 1); U_3823.set(t2, t3); };
                i_3_8521 = i_3_8521 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S25 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8506 = 0;;
        'l6: while (x_3_8506 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8506; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8506; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8500 = 0;;
            'l7: while (y_2_8500 < h_3806) {
                if (A_3821.get(((((y_2_8500 + 1) * s_3807) + x_3_8506) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8506) < 0) {
                        m_3824.ty_.r().seti(x_3_8506, y_2_8500);;
                    }
                    m_3824.by_.r().seti(x_3_8506, y_2_8500);;
                }
                y_2_8500 = y_2_8500 + 1;
            }
            x_3_8506 = x_3_8506 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8522 = 0;;
        'l8: while (i_4_8522 < 2) {
            c_3_8512 = 0;; y_3_8501 = 1;;
            'l9: while (y_3_8501 <= h_3806) {
                if (A_3821.get(((y_3_8501 * s_3807) + (if (i_4_8522 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8512 = c_3_8512 + 1;
                }
                y_3_8501 = y_3_8501 + 1;
            }
            q_3_8531 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8522; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8512 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8512 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8542 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8531 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8531 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8531 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8531 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8542.clone());
            d_3_8510 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8522 * 40) as f64));;
            x_4_8507 = 0;;
            'l10: while (x_4_8507 < q_3_8531) {
                u_3802 = (((x_4_8507 as f64) + 0.5) / (q_3_8531 as f64));;
                j_3_8528 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8507 as f64) * 1.35)))));;
                if (i_4_8522 != 0) {
                    j_3_8528 = ((w_3805 - 1) - j_3_8528);;
                }
                g_4_8535 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8518 = self.f_cl_590_1((m::pow(g_4_8535, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8507 as f64) * 0.17) / sx_3803) + d_3_8510), 3.0) * 2.0) + self.f_nz_591(((((x_4_8507 as f64) * 0.45) / sx_3803) + d_3_8510), 9.0))))), 0.05, 1);;
                a_4_8519 = (1.0 - ((1.0 - a_3_8518) * m::min(1.0, ((x_4_8507 as f64) / 3.0))));;
                b_3_8516 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8507 as f64) * 0.09) / sx_3803) + d_3_8510), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8502 = (h_3806 - 1);;
                'l11: while (y_4_8502 >= 0) {
                    if (A_3821.get(((((y_4_8502 + 1) * s_3807) + j_3_8528) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8502 as f64);;
                        }
                        lo_3826 = (y_4_8502 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8502 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8502 = y_4_8502 - 1;
                }
                if ((x_4_8507 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8507 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8542.m_.r().set(x_4_8507, (0.85 * m::min(1.0, (((x_4_8507 + 1) as f64) / 4.0))));;
                y_5_8503 = 0;;
                'l12: while (y_5_8503 < h_3806) {
                    'c12: {
                        g_5_8536 = (b_3_8516 + ((((y_5_8503 as f64) + 0.5) - b_3_8516) / (if ((y_5_8503 as f64) < b_3_8516) { a_4_8519 } else { (0.2 + (0.8 * a_4_8519)) })));;
                        p_3_8525 = i64f(m::floor(g_5_8536));;
                        if (((p_3_8525 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8525 > (-5))) {
                            p_3_8525 = 0;;
                        }
                        c_4_8513 = ((y_5_8503 * q_3_8531) + x_4_8507);;
                        if ((p_3_8525 < 0) || (p_3_8525 >= h_3806)) {
                            e_4_8542.k_.r().seti(c_4_8513, 0);;
                            break 'c12;
                        }
                        e_4_8542.p_.r().seti(c_4_8513, ((p_3_8525 * w_3805) + j_3_8528));;
                        g_6_8537 = ((0.5 + (self.f_nz_591((((((x_4_8507 as f64) * 0.1) / sx_3803) + ((y_5_8503 as f64) * 0.05)) + d_3_8510), ((((y_5_8503 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8507 as f64) * 0.31) / sx_3803) + d_3_8510), ((((y_5_8503 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8542.k_.get(); let t15 = c_4_8513; let t16 = self.f_cl_590_0((((g_6_8537 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8525 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8542.k_.get(); let t18 = c_4_8513; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8507 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8538 = self.f_cl_590_0((((p_3_8525 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8542.v_.get(); let t22 = c_4_8513; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8538)) + (0.4 * self.f_nz_591(((((x_4_8507 as f64) * 0.13) / sx_3803) + d_3_8510), ((((y_5_8503 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8522 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8503 = y_5_8503 + 1;
                }
                x_4_8507 = x_4_8507 + 1;
            }
            i_4_8522 = i_4_8522 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8523 = 0;;
        'l13: while (i_5_8523 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8523)) {
                y_6_8504 = 0;;
                'l14: while (y_6_8504 < h_3806) {
                    'c14: {
                        x_5_8508 = 0;;
                        'l15: while ((x_5_8508 < w_3805) && (A_3821.get((((y_6_8504 + 1) * s_3807) + (if (i_5_8523 != 0) { (w_3805 - x_5_8508) } else { (x_5_8508 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8504 * w_3805) + (if (i_5_8523 != 0) { ((w_3805 - 1) - x_5_8508) } else { x_5_8508 })), 1);;
                            x_5_8508 = x_5_8508 + 1;
                        }
                        if (x_5_8508 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8529 = 0;;
                        'l16: while ((j_4_8529 < 26) && ((x_5_8508 + j_4_8529) < w_3805)) {
                            c_5_8514 = (if (i_5_8523 != 0) { (((w_3805 - 1) - x_5_8508) - j_4_8529) } else { (x_5_8508 + j_4_8529) });;
                            g_8_8539 = ((0.45 + (self.f_nz_591(((((c_5_8514 as f64) * 0.09) / sx_3803) + ((i_5_8523 * 40) as f64)), ((((y_6_8504 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8514 as f64) * 0.3) / sx_3803), ((((y_6_8504 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8504 * w_3805) + c_5_8514); let t26 = m::max(m_3824.F_.r().get(((y_6_8504 * w_3805) + c_5_8514)), (1.0 - self.f_cl_590_0((((j_4_8529 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8539, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8504 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8514 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8504 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8529 = j_4_8529 + 1;
                        }
                    }
                    y_6_8504 = y_6_8504 + 1;
                }
            }
            i_5_8523 = i_5_8523 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8526 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8532 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8526) + (((v3_3801 - 0.5) * q_4_8532) * 0.4)));;
        lo_3_8547 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8545 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8547 = { let a_ = f_3796.rest_.get(); hi_3_8545 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8547, hi_3_8545))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S16>, w_3831: f64, t_3832: f64) -> R<S16> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S25> = <R<S25>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8548: f64 = f64::NAN;
        let mut p_2_8549: i64 = 0;
        let mut p_3_8550: f64 = f64::NAN;
        let mut p_4_8551: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8552: i64 = 0;
        let mut a_3_8553: f64 = f64::NAN;
        let mut u_2_8554: f64 = f64::NAN;
        let mut u_3_8555: f64 = f64::NAN;
        let mut u_4_8556: f64 = f64::NAN;
        let mut i_3_8558: i64 = 0;
        let mut k_3_8560: f64 = f64::NAN;
        let mut k_4_8561: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8548 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8548 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8548) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8548);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8548);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8548 < 0.004)) {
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
        if ((w_2_8548 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8548 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8552 = 0;;
            'l1: while (a_2_8552 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8552 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8549 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8549 > 0) && ((p_2_8549 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8549) - m_3838.ty_.r().geti(p_2_8549)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8552 = a_2_8552 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8550 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8550) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8550) as f64)) + (((m_3838.by_.r().getif(p_3_8550) - m_3838.ty_.r().getif(p_3_8550)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8553 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8551 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8551 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8558 = 0;;
            'l2: while (i_3_8558 < p_4_8551.len()) {
                'c2: {
                    u_2_8554 = (f_3830.ub_.get() - p_4_8551.at(i_3_8558)[0]);;
                    if (u_2_8554 < 0.0) {
                        break 'c2;
                    }
                    u_3_8555 = ((if (u_2_8554 < 0.07) { (u_2_8554 / 0.07) } else { m::exp(((-(u_2_8554 - 0.07)) * 4.2)) }) * p_4_8551.at(i_3_8558)[1]);;
                    if (u_3_8555 >= a_3_8553) {
                        a_3_8553 = u_3_8555;;
                        {  let t16 = ((if (((i_3_8558 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8558) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8558 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8558 = i_3_8558 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8556 = ((f_3830.ub_.get() - p_4_8551.at(1)[0]) - 0.03);;
                k_3_8560 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8556 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8556 < k_3_8560) { 1.0 } else { m::exp(((-(u_4_8556 - k_3_8560)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8561 = (self.f_cl_590_0(((w_2_8548 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8553 < 0.02) { 1e-9 } else { (a_3_8553 * k_4_8561) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8561)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__922(&self, st_6544: &R<S6>, on_6545: bool, dt_6546: f64, t_6547: f64) -> R<S16> {
        let mut f_6548: R<S16> = <R<S16>>::u();
        f_6548 = { let t0 = st_6544.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(146)), x0_: Cell::new(24.0), x1_: Cell::new(108.0), y0_: Cell::new(1.0), y1_: Cell::new(30.0), top_: Cell::new(3.0), base_: Cell::new(19.0), ground_: Cell::new(27.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(148)), free_: Cell::new([36.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(147)) })); st_6544.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6544.stw_.get().is_nan()) { ((if on_6545 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6544.stw_.get() + (if on_6545 { (dt_6546 / 4.0) } else { ((-dt_6546) / 6.0) })), 0, 1) }); st_6544.stw_.set(t2); };
        let _ = self.f_step_599(&f_6548, ((st_6544.stw_.get() * st_6544.stw_.get()) * (3.0 - (2.0 * st_6544.stw_.get()))), t_6547);
        {  let t3 = (if (st_6544.dfa_.get().is_nan()) { ((if tr(f_6548.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6544.dfa_.get() + ((if tr(f_6548.on_.get()) { (-dt_6546) } else { dt_6546 }) / 1.5)), 0, 1) }); st_6544.dfa_.set(t3); };
        return f_6548.clone();
    }

    fn f_ease_1007(&self, page_7227: Sym, tn_7228: i64, first_7229: bool, dt_7230: f64, t_7231: f64) -> R<S10> {
        let mut st_7232: R<S6> = <R<S6>>::u();
        let mut pg_7233: Sym = Sym(0);
        let mut i_7234: i64 = 0;
        let mut q_7235: f64 = f64::NAN;
        let mut tp_7236: Arr<f64> = <Arr<f64>>::u();
        let mut Lg_7237: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut f5_7238: f64 = f64::NAN;
        let mut g_7240: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7241: Arr<f64> = <Arr<f64>>::u();
        let mut G_7242: R<S10> = <R<S10>>::u();
        let mut fn_7244: i64 = 0;
        let mut fv_7245: f64 = f64::NAN;
        let mut sf_7246: R<S16> = <R<S16>>::u();
        let mut i_2_10024: i64 = 0;
        let mut i_3_10025: [f64; 3] = <[f64; 3]>::u();
        let mut i_4_10026: i64 = 0;
        st_7232 = self.g_ST_6279.get();
        pg_7233 = self.st.cat(page_7227, self.st.num((tn_7228 as f64)));
        if (st_7232.pg_.get() != pg_7233) {
            if st_7232.pg_.get().some() {
                if (self.st.char_at(st_7232.pg_.get(), 0.0) != page_7227) {
                    st_7232.bow_.set(((if ((re_test("[RDHE]", &self.st.str(st_7232.pg_.get())) && re_test("[CP]", &self.st.str(page_7227))) && (tn_7228 == 0)) { 1 } else { 0 }) as f64));;
                }
                st_7232.age_.set(0.0);;
            }
            st_7232.pg_.set(pg_7233);;
        }
        {  let t0 = st_7232.age_.get(); let t1 = (t0 + dt_7230); st_7232.age_.set(t1);  };
        if (tn_7228 != 0) {
            st_7232.bow_.set(0.0);;
        }
        tp_7236 = self.f_PALN_914(pg_7233);
        Lg_7237 = { let t2 = st_7232.L_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7236), Ta::<f64>::from(&tp_7236)]); st_7232.L_.set(t3.clone()); t3 } } };
        f5_7238 = (1.0 - m::exp(((-dt_7230) * 0.5)));
        i_7234 = 0;;
        'l1: while (i_7234 < 21) {
            { let t4 = Lg_7237.get(0); let t5 = i_7234; let t6 = t4.get(t5); let t7 = (t6 + ((tp_7236.get(i_7234) - Lg_7237.at(0).get(i_7234)) * f5_7238)); t4.set(t5, t7);  };
            { let t8 = Lg_7237.get(1); let t9 = i_7234; let t10 = t8.get(t9); let t11 = (t10 + ((Lg_7237.at(0).get(i_7234) - Lg_7237.at(1).get(i_7234)) * f5_7238)); t8.set(t9, t11);  };
            i_7234 = i_7234 + 1;
        }
        g_7240 = Ta::<f64>::new(17.0);
        gr_7241 = self.g_GR_6296.dg(page_7227);
        i_2_10024 = 0;;
        'l2: while (i_2_10024 < 17) {
            { let t12 = i_2_10024; let t13 = self.f_es_1006_0(self.g_GN_6417.get(i_2_10024), gr_7241.get(i_2_10024), (if (((i_2_10024 == 4) || (i_2_10024 == 5)) || (i_2_10024 == 11)) { 0.34 } else { (if (i_2_10024 > 13) { 0.6 } else { 0.45 }) })); g_7240.set(t12, t13); };
            i_2_10024 = i_2_10024 + 1;
        }
        G_7242 = { let a_ = { let t14: Sym = page_7227; let t15: Sym = pg_7233; let t16: f64 = (tn_7228 as f64); let t17: Ta<f64> = g_7240.clone(); let t18: Arr<f64> = self.f_pc_1008(0, &Lg_7237); let t19: Arr<f64> = self.f_pc_1008(1, &Lg_7237); let t20: Arr<f64> = self.f_pc_1008(2, &Lg_7237); let t21: Arr<f64> = self.f_pc_1008(3, &Lg_7237); let t22: Arr<f64> = self.f_pc_1008(4, &Lg_7237); let t23: Arr<f64> = self.f_pc_1008(5, &Lg_7237); let t24: Arr<f64> = self.f_pc_1008(6, &Lg_7237); let t25: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t26: f64 = self.st.code_at(page_7227, 0.0); let t27: f64 = 0.0; let t28: f64 = 0.0; let t29: f64 = 0.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: Arr<f64> = <Arr<f64>>::u(); let t38: f64 = 1e-9; let t39: [f64; 2] = <[f64; 2]>::u(); let t40: f64 = 0.0; let t41: Arr<f64> = <Arr<f64>>::u(); let t42: Arr<f64> = <Arr<f64>>::u(); let t43: f64 = 0.0; let t44: f64 = 0.0; let t45: f64 = 0.0; R::new(S10 { page_: Cell::new(t14), pg_: Cell::new(t15), tn_: Cell::new(t16), g_: JC::new(t17), s0_: JC::new(t18), s1_: JC::new(t19), hc_: JC::new(t20), fd_: JC::new(t21), tr_: JC::new(t22), lr_: JC::new(t23), bm_: JC::new(t24), mO_: JC::new(t25), pn_: Cell::new(t26), du_: Cell::new(t27), ni_: Cell::new(t28), warm_: Cell::new(t29), la_: Cell::new(t30), lb_: Cell::new(t31), fire_: Cell::new(t32), fi0_: Cell::new(t33), bow_: Cell::new(t34), pw_: Cell::new(t35), pool_: Cell::new(t36), fogc_: JC::new(t37), fl_: Cell::new(t38), fx_: Cell::new(t39), tw_: Cell::new(t40), skA_: JC::new(t41), skB_: JC::new(t42), gu_: Cell::new(t43), gl_: Cell::new(t44), frost_: Cell::new(t45) }) }; self.g_G0_6280.set(a_.clone()); a_ };
        {  let t46 = self.f_es_1006_1(Sym(136), (if (tn_7228 == 1) { 1 } else { 0 }), f64::NAN); G_7242.du_.set(t46); };
        {  let t47 = self.f_es_1006_1(Sym(137), (if (tn_7228 == 2) { 1 } else { 0 }), f64::NAN); G_7242.ni_.set(t47); };
        {  let t48 = self.f_es_1006_0(Sym(138), { let t49 = self.g_WARM_6414.dg(pg_7233); if tr(t49) { t49 } else { 0.01 } }, 0.7); G_7242.warm_.set(t48); };
        i_3_10025 = self.g_LITE_6415.dg(pg_7233);;
        {  let t50 = self.f_es_1006_0(Sym(139), i_3_10025[0], (if (page_7227 == Sym(85)) { 1.6 } else { 0.7 })); G_7242.la_.set(t50); };
        {  let t51 = self.f_es_1006_0(Sym(140), i_3_10025[1], (if (page_7227 == Sym(85)) { 1.6 } else { 0.6 })); G_7242.lb_.set(t51); };
        {  let t52 = self.f_es_1006_0(Sym(141), i_3_10025[2], 0.5); G_7242.fi0_.set(t52); };
        {  let t53 = ((G_7242.fi0_.get() * (0.42 + (0.3 * self.f_clamp_2_0(((G_7242.du_.get() + G_7242.ni_.get()) + g_7240.get(8)), 0, 1)))) * ((1.0 + (0.05 * m::sin((t_7231 * 2.3)))) + (0.03 * m::sin((t_7231 * 3.7))))); G_7242.fire_.set(t53); };
        {  let t54 = self.f_es_1006_1(Sym(142), (if ((tr(st_7232.bow_.get()) && (st_7232.age_.get() > 5.0)) && (st_7232.age_.get() < 80.0)) { 1 } else { 0 }), 0.6); G_7242.bow_.set(t54); };
        {  let t55 = self.f_es_1006_1(Sym(143), (if (page_7227 == Sym(82)) { 1 } else { 0 }), f64::NAN); G_7242.pw_.set(t55); };
        {  let t56 = st_7232.sd_.get(); let t57 = (t56 + (dt_7230 * 0.26)); st_7232.sd_.set(t57);  };
        G_7242.pool_.set((64.0 + (28.0 * m::sin(st_7232.sd_.get()))));;
        {  let t58 = self.f_mix_4(&G_7242.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 - (0.25 * G_7242.ni_.get()))); G_7242.fogc_.set(t58); };
        {  let t59 = self.f_gust_1009(t_7231); G_7242.gu_.set(t59); };
        {  let t60 = self.f_gust_1009((t_7231 - 0.5)); G_7242.gl_.set(t60); };
        {  let t61 = (self.f_es_1006_0(Sym(144), (if (page_7227 == Sym(80)) { 1.0 } else { (if (page_7227 == Sym(71)) { 0.16 } else { 0.0 }) }), 0.3) * (0.86 + (0.14 * m::sin((t_7231 * 0.3))))); G_7242.frost_.set(t61); };
        if (G_7242.pw_.get() > 0.02) {
            q_7235 = (1.0 - ((0.2 * G_7242.pw_.get()) * self.f_clamp_2_0((m::abs((G_7242.pool_.get() - 56.0)) / 26.0), 0, 1)));;
            i_4_10026 = 0;;
            'l3: while (i_4_10026 < 3) {
                { let t62 = G_7242.lr_.get(); let t63 = i_4_10026; let t64 = t62.get(t63); let t65 = (t64 * q_7235); t62.set(t63, t65);  };
                i_4_10026 = i_4_10026 + 1;
            }
        }
        fn_7244 = i64f(m::floor((t_7231 / 7.2)));
        fv_7245 = (((t_7231 - ((fn_7244 as f64) * 7.2)) - 1.0) - (self.f_hsh_900_1(fn_7244) * 1.2));
        {  let t66 = ((self.f_es_1006_0(Sym(145), (if (page_7227 == Sym(73)) { 1.0 } else { (if (page_7227 == Sym(85)) { 0.4 } else { 0.0 }) }), f64::NAN) * vg(&([1.0, 0.6, 0.85, 0.5, 0.95]), (fn_7244 % 5))) * m::max(self.f_pulse_913(fv_7245), (if (((fn_7244 % 5) == 1) || ((fn_7244 % 5) == 3)) { 0.0 } else { (0.7 * self.f_pulse_913(((fv_7245 - 0.8) - (((fn_7244 % 5) as f64) * 0.12)))) }))); G_7242.fl_.set(t66); };
        if first_7229 {
            st_7232.tw_.set(((if (page_7227 == Sym(73)) { 1 } else { 0 }) as f64));;
        }
        {  let t67 = self.f_clamp_2_0((st_7232.tw_.get() + (if (page_7227 == Sym(73)) { (dt_7230 / 9.0) } else { ((-dt_7230) / 6.0) })), 0, 1); st_7232.tw_.set(t67); };
        G_7242.tw_.set(st_7232.tw_.get());;
        sf_7246 = self.f_storm__922(&st_7232, (page_7227 == Sym(73)), dt_7230, t_7231);
        if (tr(sf_7246.on_.get()) && (page_7227 != Sym(85))) {
            G_7242.fl_.set(sf_7246.flash_.get());;
            G_7242.fx_.set([{ let t68 = sf_7246.fx_.get(); if tr(t68) { t68 } else { 50.0 } }, { let t69 = sf_7246.fy_.get(); if tr(t69) { t69 } else { 10.0 } }]);;
        } else {
            G_7242.fx_.set([50.0, 10.0]);;
        }
        {  let t70 = st_7232.dr_.get(); let t71 = (t70 + (dt_7230 * (1.0 + (g_7240.get(10) * 5.0)))); st_7232.dr_.set(t71);  };
        {  let t72 = st_7232.swp_.get(); let t73 = (t72 + (dt_7230 * (0.8 + (g_7240.get(10) * 1.5)))); st_7232.swp_.set(t73);  };
        {  let t74 = st_7232.wv_.get(); let t75 = (t74 + (dt_7230 * (0.8 + (g_7240.get(10) * 1.8)))); st_7232.wv_.set(t75);  };
        {  let t76 = st_7232.gv_.get(); let t77 = (t76 + (((((g_7240.get(10) * g_7240.get(14)) * G_7242.gl_.get()) * 1.6) - st_7232.gv_.get()) * m::min(1.0, (dt_7230 * 0.8)))); st_7232.gv_.set(t77);  };
        if (g_7240.get(10) < 0.4) {
            {  let t78 = st_7232.gv_.get(); let t79 = (t78 * (1.0 - m::min(1.0, dt_7230))); st_7232.gv_.set(t79);  };
        }
        {  let t80 = st_7232.gl_.get(); let t81 = (t80 + (dt_7230 * st_7232.gv_.get())); st_7232.gl_.set(t81);  };
        {  let t82 = self.f_mix_4(&G_7242.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.22); G_7242.skA_.set(t82); };
        {  let t83 = self.f_mix_4(&G_7242.s0_.get(), &Arr::of(vec![44.0, 52.0, 88.0]), 0.14); G_7242.skB_.set(t83); };
        return G_7242.clone();
    }

    fn f_fl__615(&self, v_4080: f64) -> i64 {
        let mut n_4081: i64 = 0;
        n_4081 = (i32f(v_4080) | i32i(0));
        return (if (v_4080 < (n_4081 as f64)) { (n_4081 - 1) } else { n_4081 });
    }

    fn f_rect_617(&self, x_4087: f64, y_4088: f64, w_4089: f64, h_4090: f64, c_4091: &Arr<f64>, a_4092: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4091 = c_4091.clone();
        let mut xa_4093: f64 = f64::NAN;
        let mut xb_4094: f64 = f64::NAN;
        let mut ya_4095: f64 = f64::NAN;
        let mut yb_4096: f64 = f64::NAN;
        let mut i_4097: f64 = f64::NAN;
        let mut j_4098: f64 = f64::NAN;
        let mut n_4099: f64 = f64::NAN;
        let mut r_4100: f64 = f64::NAN;
        let mut g_4101: f64 = f64::NAN;
        let mut b_4102: f64 = f64::NAN;
        let mut f_4103: bool = false;
        let mut x_2_8670: i64 = 0;
        let mut y_2_8671: i64 = 0;
        let mut w_2_8672: i64 = 0;
        let mut h_2_8673: i64 = 0;
        x_2_8670 = self.f_fl__615(x_4087);;
        y_2_8671 = self.f_fl__615(y_4088);;
        w_2_8672 = i64f(m::ceil(w_4089));;
        h_2_8673 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8670 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8670 as f64) });
        xb_4094 = (if (((x_2_8670 + w_2_8672) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8670 + w_2_8672) as f64) });
        ya_4095 = (if ((y_2_8671 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8671 as f64) });
        yb_4096 = (if (((y_2_8671 + h_2_8673) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8671 + h_2_8673) as f64) });
        r_4100 = c_4091.get(0);
        g_4101 = c_4091.get(1);
        b_4102 = c_4091.get(2);
        f_4103 = (a_4092.is_nan() || (a_4092 >= 1.0));
        if (!f_4103 && !(a_4092 > 0.0)) {
            return;
        }
        j_4098 = ya_4095;;
        'l1: while (j_4098 < yb_4096) {
            n_4099 = xa_4093;; i_4097 = (((j_4098 * 128.0) + xa_4093) * 3.0);;
            'l2: while (n_4099 < xb_4094) {
                if f_4103 {
                    l_g_fb_5.setf(i_4097, r_4100);;
                    l_g_fb_5.setf((i_4097 + 1.0), g_4101);;
                    l_g_fb_5.setf((i_4097 + 2.0), b_4102);;
                } else {
                    l_g_fb_5.setif(i_4097, (i32f((((l_g_fb_5.getif(i_4097) as f64) + ((r_4100 - (l_g_fb_5.getif(i_4097) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4097 + 1.0), (i32f((((l_g_fb_5.getif((i_4097 + 1.0)) as f64) + ((g_4101 - (l_g_fb_5.getif((i_4097 + 1.0)) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4097 + 2.0), (i32f((((l_g_fb_5.getif((i_4097 + 2.0)) as f64) + ((b_4102 - (l_g_fb_5.getif((i_4097 + 2.0)) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                }
                n_4099 = n_4099 + 1.0; i_4097 = (i_4097 + 3.0);;
            }
            j_4098 = j_4098 + 1.0;
        }
    }

    fn f_hl_618_0(&self, x_4104: i64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_sky_923(&self, G_6549: &R<S10>) {
        let mut y_6550: i64 = 0;
        let mut q_6551: f64 = f64::NAN;
        let mut c_6552: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9705: f64 = f64::NAN;
        y_6550 = 1;;
        'l1: while (y_6550 < 30) {
            q_6551 = self.f_clamp_2_0((((y_6550 - 3) as f64) / 21.0), 0, 1);;
            q_2_9705 = ((i64f(m::round(((q_6551 * (0.5 + (0.5 * q_6551))) * 18.0))) as f64) / 18.0);;
            c_6552 = self.f_mix_4(&G_6549.s0_.get(), &G_6549.s1_.get(), q_2_9705);;
            if (G_6549.fl_.get() > 0.01) {
                c_6552 = self.f_mix_4(&c_6552, &Arr::of(vec![244.0, 236.0, 255.0]), (G_6549.fl_.get() * 0.2));;
            }
            self.f_hl_618_0(24, y_6550, (108 - 24), &c_6552, f64::NAN);
            y_6550 = y_6550 + 1;
        }
    }

    fn f_gp_902_0(&self, x_6429: f64, y_6430: f64, w_6431: i64, h_6432: i64, c_6433: &Arr<f64>, a_6434: f64) {
        self.f_rect_617((i64f(m::round(x_6429)) as f64), (i64f(m::round(y_6430)) as f64), (w_6431 as f64), (h_6432 as f64), &c_6433, a_6434);
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_lite_904_0(&self, cx_6443: i64, cy_6444: f64, rx_6445: i64, ry_6446: i64, g_6447: f64, r1_6448: f64, g1_6449: f64, b1_6450: f64) {
        let mut ya_6451: f64 = f64::NAN;
        let mut yb_6452: f64 = f64::NAN;
        let mut xa_6453: f64 = f64::NAN;
        let mut xb_6454: f64 = f64::NAN;
        let mut x_6455: f64 = f64::NAN;
        let mut y_6456: f64 = f64::NAN;
        let mut d_6457: f64 = f64::NAN;
        let mut v_6458: f64 = f64::NAN;
        let mut i_6459: f64 = f64::NAN;
        let mut f_6460: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9679: f64 = f64::NAN;
        if (g_6447 < 0.02) {
            return;
        }
        ya_6451 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6444 - (ry_6446 as f64)))) as f64));
        yb_6452 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6444 + (ry_6446 as f64)))) as f64));
        xa_6453 = m::max(self.g_clip_6.x0_.get(), ((cx_6443 - rx_6445) as f64));
        xb_6454 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6443 + rx_6445) as f64));
        f_6460 = self.g_fb_5.clone();
        y_6456 = ya_6451;;
        'l1: while (y_6456 <= yb_6452) {
            v_6458 = ((y_6456 - cy_6444) / (ry_6446 as f64));;
            v_6458 = (v_6458 * v_6458);;
            x_6455 = xa_6453;; i_6459 = (((y_6456 * 128.0) + xa_6453) * 3.0);;
            'l2: while (x_6455 <= xb_6454) {
                'c2: {
                    d_6457 = ((x_6455 - (cx_6443 as f64)) / (rx_6445 as f64));;
                    d_2_9679 = ((1.0 - (d_6457 * d_6457)) - v_6458);;
                    if (d_2_9679 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9679 = (d_2_9679 * ((d_2_9679 * g_6447) * 255.0));;
                    f_6460.setf(i_6459, m::min(255.0, ((f_6460.getif(i_6459) as f64) + (d_2_9679 * r1_6448))));;
                    f_6460.setf((i_6459 + 1.0), m::min(255.0, ((f_6460.getif((i_6459 + 1.0)) as f64) + (d_2_9679 * g1_6449))));;
                    f_6460.setf((i_6459 + 2.0), m::min(255.0, ((f_6460.getif((i_6459 + 2.0)) as f64) + (d_2_9679 * b1_6450))));;
                }
                x_6455 = x_6455 + 1.0; i_6459 = (i_6459 + 3.0);;
            }
            y_6456 = y_6456 + 1.0;
        }
    }

    fn f_discAt_924_0(&self, x_6553: i64, y_6554: f64, c_6555: &Arr<f64>, a_6556: f64) {
        let mut i_6557: i64 = 0;
        let mut n_6558: i64 = 0;
        i_6557 = (-3);
        'l1: while (i_6557 <= 3) {
            n_6558 = i64f(m::round(m::sqrt((11.5 - ((i_6557 * i_6557) as f64)))));
            self.f_hl_618_0((x_6553 - n_6558), (i64f(m::round(y_6554)) + i_6557), ((n_6558 * 2) + 1), &c_6555, a_6556);
            i_6557 = i_6557 + 1;
        }
    }

    fn f_lite_904_1(&self, cx_6443: i64, cy_6444: f64, rx_6445: i64, ry_6446: i64, g_6447: f64, r1_6448: f64, g1_6449: f64, b1_6450: i64) {
        let mut ya_6451: f64 = f64::NAN;
        let mut yb_6452: f64 = f64::NAN;
        let mut xa_6453: f64 = f64::NAN;
        let mut xb_6454: f64 = f64::NAN;
        let mut x_6455: f64 = f64::NAN;
        let mut y_6456: f64 = f64::NAN;
        let mut d_6457: f64 = f64::NAN;
        let mut v_6458: f64 = f64::NAN;
        let mut i_6459: f64 = f64::NAN;
        let mut f_6460: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9679: f64 = f64::NAN;
        if (g_6447 < 0.02) {
            return;
        }
        ya_6451 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6444 - (ry_6446 as f64)))) as f64));
        yb_6452 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6444 + (ry_6446 as f64)))) as f64));
        xa_6453 = m::max(self.g_clip_6.x0_.get(), ((cx_6443 - rx_6445) as f64));
        xb_6454 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6443 + rx_6445) as f64));
        f_6460 = self.g_fb_5.clone();
        y_6456 = ya_6451;;
        'l1: while (y_6456 <= yb_6452) {
            v_6458 = ((y_6456 - cy_6444) / (ry_6446 as f64));;
            v_6458 = (v_6458 * v_6458);;
            x_6455 = xa_6453;; i_6459 = (((y_6456 * 128.0) + xa_6453) * 3.0);;
            'l2: while (x_6455 <= xb_6454) {
                'c2: {
                    d_6457 = ((x_6455 - (cx_6443 as f64)) / (rx_6445 as f64));;
                    d_2_9679 = ((1.0 - (d_6457 * d_6457)) - v_6458);;
                    if (d_2_9679 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9679 = (d_2_9679 * ((d_2_9679 * g_6447) * 255.0));;
                    f_6460.setf(i_6459, m::min(255.0, ((f_6460.getif(i_6459) as f64) + (d_2_9679 * r1_6448))));;
                    f_6460.setf((i_6459 + 1.0), m::min(255.0, ((f_6460.getif((i_6459 + 1.0)) as f64) + (d_2_9679 * g1_6449))));;
                    f_6460.setf((i_6459 + 2.0), m::min(255.0, ((f_6460.getif((i_6459 + 2.0)) as f64) + (d_2_9679 * (b1_6450 as f64)))));;
                }
                x_6455 = x_6455 + 1.0; i_6459 = (i_6459 + 3.0);;
            }
            y_6456 = y_6456 + 1.0;
        }
    }

    fn f_gp_902_1(&self, x_6429: i64, y_6430: f64, w_6431: i64, h_6432: i64, c_6433: &Arr<f64>, a_6434: f64) {
        self.f_rect_617((x_6429 as f64), (i64f(m::round(y_6430)) as f64), (w_6431 as f64), (h_6432 as f64), &c_6433, a_6434);
    }

    fn f_vl_619_0(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_lay_908(&self, m_6487: &R<S18>, x0_6488: f64, y0_6489: f64, L_6490: &Arr<Arr<f64>>, amt_6491: f64) {
        let mut x_6492: f64 = f64::NAN;
        let mut y_6493: f64 = f64::NAN;
        let mut c_6494: i64 = 0;
        let mut i_6495: f64 = f64::NAN;
        let mut f_6496: Ta<u8> = <Ta<u8>>::u();
        let mut th_6497: f64 = f64::NAN;
        let mut k_6498: f64 = f64::NAN;
        let mut x0_2_9691: i64 = 0;
        let mut y0_2_9692: i64 = 0;
        let mut c_2_9695: Arr<f64> = <Arr<f64>>::u();
        f_6496 = self.g_fb_5.clone();
        th_6497 = (if (amt_6491 >= 1.0) { 0.0 } else { ((1.0 - amt_6491) * 256.0) });
        if (amt_6491 < 0.02) {
            return;
        }
        x0_2_9691 = i64f(m::round(x0_6488));;
        y0_2_9692 = i64f(m::round(y0_6489));;
        y_6493 = m::max(0.0, (self.g_clip_6.y0_.get() - (y0_2_9692 as f64)));;
        'l1: while ((y_6493 < m_6487.h_.get()) && ((y_6493 + (y0_2_9692 as f64)) < self.g_clip_6.y1_.get())) {
            x_6492 = m::max(0.0, (self.g_clip_6.x0_.get() - (x0_2_9691 as f64)));;
            'l2: while ((x_6492 < m_6487.w_.get()) && ((x_6492 + (x0_2_9691 as f64)) < self.g_clip_6.x1_.get())) {
                'c2: {
                    k_6498 = ((y_6493 * m_6487.w_.get()) + x_6492);;
                    c_6494 = m_6487.a_.r().getif(k_6498);;
                    if (!(c_6494 != 0) || ((m_6487.d_.r().getif(k_6498) as f64) < th_6497)) {
                        break 'c2;
                    }
                    c_2_9695 = L_6490.get(c_6494);;
                    i_6495 = (((((y_6493 + (y0_2_9692 as f64)) * 128.0) + x_6492) + (x0_2_9691 as f64)) * 3.0);;
                    f_6496.setf(i_6495, c_2_9695.get(0));;
                    f_6496.setf((i_6495 + 1.0), c_2_9695.get(1));;
                    f_6496.setf((i_6495 + 2.0), c_2_9695.get(2));;
                }
                x_6492 = x_6492 + 1.0;
            }
            y_6493 = y_6493 + 1.0;
        }
    }

    fn f_cloud_927(&self, G_6586: &R<S10>, S_6587: &R<S17>, n_6588: i64, L_6589: &Arr<Arr<f64>>) {
        let mut z_6590: R<S27> = <R<S27>>::u();
        let mut c_6591: R<S14> = <R<S14>>::u();
        let mut on_6592: bool = false;
        let mut r_6593: f64 = f64::NAN;
        z_6590 = self.g_CLD_6309.get(n_6588);
        c_6591 = self.g_ST_6279.r().cl_.r().get(n_6588);
        on_6592 = (G_6586.page_.get() == z_6590._1_.get());
        if self.g_FIRST_6278.get() {
            c_6591.a_.set(((if on_6592 { 1 } else { 0 }) as f64));;
        }
        if ((on_6592 && (c_6591.a_.get() <= 0.0)) || self.g_FIRST_6278.get()) {
            c_6591.x_.set(z_6590._2_.get());;
        }
        {  let t0 = self.f_clamp_2_0((c_6591.a_.get() + (if on_6592 { (self.g_DT_6277.get() / 7.0) } else { ((-self.g_DT_6277.get()) / 6.0) })), 0, 1); c_6591.a_.set(t0); };
        if !tr(c_6591.a_.get()) {
            return;
        }
        {  let t1 = c_6591.x_.get(); let t2 = (t1 + (self.g_DT_6277.get() * z_6590._4_.get())); c_6591.x_.set(t2);  };
        r_6593 = (S_6587.dg(z_6590._0_.get())).w_.get();;
        if (c_6591.x_.get() > 108.0) {
            c_6591.x_.set((24.0 - r_6593));;
        }
        if (c_6591.x_.get() < (24.0 - r_6593)) {
            c_6591.x_.set(108.0);;
        }
        self.f_lay_908(&S_6587.dg(z_6590._0_.get()), c_6591.x_.get(), z_6590._3_.get(), &L_6589, c_6591.a_.get());
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S16>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8578: f64 = f64::NAN;
        let mut u_4_8580: f64 = f64::NAN;
        let mut n_2_8582: i64 = 0;
        let mut n_3_8583: i64 = 0;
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
                n_2_8582 = 0;;
                'l3: while (n_2_8582 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8582), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8582) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8582) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8582) * hw_3877[2])));;
                    n_2_8582 = n_2_8582 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8578 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8578)) + (self.f_lum_601(&b_3886) * u_2_8578)));;
                    n_3_8583 = 0;;
                    'l4: while (n_3_8583 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8583) * (1.0 - u_2_8578)) + (b_3886.get(n_3_8583) * u_2_8578)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8583); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8583))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8583 = n_3_8583 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8580 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8580)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8580)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8580)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S25> = <R<S25>>::u();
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
        let mut q_2_8565: f64 = f64::NAN;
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
                    q_2_8565 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8565) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8565 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8565 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8565 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8565) * a_3862) + (H_3849.getf((q_2_8565 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8565 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8565 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8565) * a_3862) + (U_3850.getf((q_2_8565 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8565 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8565 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S16>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S16>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S25> = <R<S25>>::u();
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
                            if (((((((xs_3907 as f64) < f_3891.x0_.get()) || ((xs_3907 as f64) >= f_3891.x1_.get())) || ((y_3901 + (d_3906 as f64)) < f_3891.y0_.get())) || ((y_3901 + (d_3906 as f64)) >= f_3891.y1_.get())) || ((y_3901 + (d_3906 as f64)) >= bh_3894)) || (mask_3896.clone().some() && !tr(mask_3896.getf((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64)))))) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S16>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S16>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S25> = <R<S25>>::u();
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
        let mut lean_2_8601: f64 = f64::NAN;
        let mut run_2_8602: i64 = 0;
        let mut x_3_8604: i64 = 0;
        let mut k_3_8606: i64 = 0;
        let mut k_4_8607: f64 = f64::NAN;
        let mut k_5_8608: i64 = 0;
        let mut k_6_8609: i64 = 0;
        let mut k_7_8610: i64 = 0;
        let mut y0_3_8612: f64 = f64::NAN;
        let mut g_3_8614: f64 = f64::NAN;
        let mut n_3_8616: f64 = f64::NAN;
        let mut y_3_8619: f64 = f64::NAN;
        let mut y_4_8620: i64 = 0;
        let mut v_3_8622: f64 = f64::NAN;
        let mut v_4_8623: f64 = f64::NAN;
        let mut xx_2_8624: f64 = f64::NAN;
        let mut d_2_8625: i64 = 0;
        let mut i_3_8627: i64 = 0;
        let mut bn_3_8629: i64 = 0;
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
                    if (!mask_3918.clone().some() || ((tr(mask_3918.getf(((y_3924 * bw_3916) + (x_3923 as f64)))) && tr(mask_3918.getf((((y_3924 * bw_3916) + (x_3923 as f64)) + 2.0)))) && tr(mask_3918.getf((((y_3924 * bw_3916) + (x_3923 as f64)) - 2.0))))) {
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
        x_3_8604 = best_3939;;
        k_3_8606 = (x_3_8604 - X_3915);;
        y0_3_8612 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8606) as f64));;
        g_3_8614 = self.f_gnd_603(&f_3914, x_3_8604);;
        f_3914.bx_.set((x_3_8604 as f64));;
        f_3914.by_.set(y0_3_8612);;
        n_3_8616 = (g_3_8614 - y0_3_8612);;
        lean_2_8601 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8622 = 0.0;;
        run_2_8602 = 0;;
        xx_3941 = (x_3_8604 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8619 = (y0_3_8612 - 3.0);;
        'l3: while (y_3_8619 < g_3_8614) {
            if ({ let o_ = run_2_8602; run_2_8602 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8604 as f64))) > (3.0 + (n_3_8616 * 0.2))) { (if (xx_3941 > (x_3_8604 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8607 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8622 = (((d_3928 as f64) * (if (k_4_8607 < 0.3) { 0.2 } else { (if (k_4_8607 < 0.65) { 0.5 } else { (if (k_4_8607 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8601);;
                run_2_8602 = (if ((v_3_8622 * v_3_8622) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8622), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8608 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8619, (if (y_3_8619 < y0_3_8612) { (0.35 + (0.2 * ((y_3_8619 - y0_3_8612) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8608 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8608 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8608) {
                    self.f_put_606(bn_3932, y_3_8619, (if (y_3_8619 < y0_3_8612) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8608 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8619, v_3_8622]);
            y_3_8619 = y_3_8619 + 1.0;
        }
        bn_3_8629 = (if (n_3_8616 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8627 = 0;;
        'l5: while (i_3_8627 < bn_3_8629) {
            'c5: {
                k_6_8609 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8627 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8629 as f64))) * n_3_8616))));;
                if (k_6_8609 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8609)[0];;
                by_3934 = S_3937.at(k_6_8609)[1];;
                d_2_8625 = (if ((i_3_8627 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8625 = (-d_2_8625);;
                }
                len_3935 = m::min(((g_3_8614 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8616)))) as f64));;
                v_4_8623 = ((d_2_8625 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8624 = (bx_3933 + (d_2_8625 as f64));;
                y_4_8620 = 1;;
                'l6: while ((y_4_8620 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8624)), (by_3934 + (y_4_8620 as f64)), (0.72 - ((0.5 * (y_4_8620 as f64)) / len_3935)), &f_3914);
                    k_7_8610 = i64f(m::round(xx_2_8624));;
                    xx_2_8624 = (xx_2_8624 + (v_4_8623 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8624)) - k_7_8610)).abs() > 1) && ((y_4_8620 as f64) < len_3935)) {
                        self.f_put_606((k_7_8610 + d_2_8625), (by_3934 + (y_4_8620 as f64)), (0.66 - ((0.5 * (y_4_8620 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8620 = y_4_8620 + 1;
                }
            }
            i_3_8627 = i_3_8627 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7295: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7295 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7295; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7295) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7295 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7295 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7295 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7295 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S16>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8637: f64 = f64::NAN;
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
                    q_2_8637 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8637)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8637)), (hb_3965 + ((246.0 - hb_3965) * q_2_8637)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S25> = <R<S25>>::u();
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
        let mut E_4005: R<S26> = <R<S26>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8639: f64 = f64::NAN;
        let mut R_2_8640: f64 = f64::NAN;
        let mut x_3_8643: f64 = f64::NAN;
        let mut x_4_8644: f64 = f64::NAN;
        let mut v_3_8646: f64 = f64::NAN;
        let mut v_4_8647: f64 = f64::NAN;
        let mut v_5_8648: f64 = f64::NAN;
        let mut v_6_8649: f64 = f64::NAN;
        let mut v_7_8650: f64 = f64::NAN;
        let mut v_8_8651: f64 = f64::NAN;
        let mut y_3_8653: f64 = f64::NAN;
        let mut y_4_8654: f64 = f64::NAN;
        let mut E_2_8656: R<S26> = <R<S26>>::u();
        let mut q_2_8657: f64 = f64::NAN;
        let mut p_3_8659: f64 = f64::NAN;
        let mut j_3_8662: f64 = f64::NAN;
        let mut i_3_8666: f64 = f64::NAN;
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
            R_2_8640 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8646 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8640);;
                if (v_3_8646 > 0.0) {
                    v_3_8646 = (v_3_8646 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8646) * v_3_8646)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8653 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8653 < h_3985) && ((y_3_8653 + Y_3987) < f_3974.y1_.get())) && ((y_3_8653 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8653 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8643 = xa_4000;;
            'l4: while (x_3_8643 < xb_4001) {
                'c4: {
                    e_2_8639 = 0.0;;
                    if ((x_3_8643 < 0.0) || (x_3_8643 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8643 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8643 < 0.0) { (((y_3_8653 * L_4006) - 1.0) - x_3_8643) } else { (((y_3_8653 * M_4007) + x_3_8643) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8639 = E_4005.m_.r().getf((if (x_3_8643 < 0.0) { (-1.0 - x_3_8643) } else { (x_3_8643 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8653 * w_3984) + x_3_8643);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8643 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8643));;
                            } else {
                                if (x_3_8643 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8643 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8653 + Y_3987) * bw_3976) + x_3_8643) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8647 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8639 != 0.0) {
                        v_4_8647 = (v_4_8647 + ((E_4005.v_.r().getf(q_3997) - v_4_8647) * e_2_8639));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8643 + 50.0)) * m_3982.gy_.r().getf(y_3_8653));;
                        v_4_8647 = (v_4_8647 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8647))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8648 = ((((i64f(m::floor(((v_4_8647 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8648 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8648 = 7.99;;
                        }
                        k_3996 = (v_5_8648 - ((i32f(v_5_8648) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8648) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8647) | i32i(0));;
                        v_4_8647 = (v_4_8647 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8647 } else { (if (v_4_8647 > 0.68) { ((v_4_8647 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8649 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8649 = (v_6_8649 + ((hz_4010.get(0) - v_6_8649) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8649 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8650 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8650 = (v_7_8650 + ((hz_4010.get(1) - v_7_8650) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8650 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8651 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8651 = (v_8_8651 + ((hz_4010.get(2) - v_8_8651) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8651 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8643 = x_3_8643 + 1.0;
            }
            y_3_8653 = y_3_8653 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8654 = f_3974.y0_.get();;
            'l5: while (y_4_8654 < Y_3987) {
                x_4_8644 = f_3974.x0_.get();;
                'l6: while (x_4_8644 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8659 = (x_4_8644 - (X_3986 as f64));;
                        if ((p_3_8659 < (-L_4006)) || (p_3_8659 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8659 < 0.0) || (p_3_8659 >= w_3984)) {
                            E_2_8656 = m_3982.en_.r().get((if (p_3_8659 < 0.0) { 0 } else { 1 }));;
                            q_2_8657 = (if (p_3_8659 < 0.0) { (-1.0 - p_3_8659) } else { (p_3_8659 - w_3984) });;
                            if ((E_2_8656.k_.r().getf(q_2_8657) * m_3982.a_.r().get(E_2_8656.p_.r().getif(q_2_8657))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8659) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8662 = (((y_4_8654 * bw_3976) + x_4_8644) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8662 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8666 = (((Y_3987 * bw_3976) + x_4_8644) * 3.0);;
                        buf_3975.setif(j_3_8662, buf_3975.getif(i_3_8666));;
                        buf_3975.setif((j_3_8662 + 1.0), buf_3975.getif((i_3_8666 + 1.0)));;
                        buf_3975.setif((j_3_8662 + 2.0), buf_3975.getif((i_3_8666 + 2.0)));;
                    }
                    x_4_8644 = x_4_8644 + 1.0;
                }
                y_4_8654 = y_4_8654 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_lidOf_925(&self, G_6559: &R<S10>) {
        let mut g_6560: Ta<f64> = <Ta<f64>>::u();
        let mut S_6561: R<S18> = <R<S18>>::u();
        let mut c0_6562: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6563: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6564: i64 = 0;
        let mut x_6565: i64 = 0;
        let mut y_6566: i64 = 0;
        let mut u_6567: i64 = 0;
        let mut q_6568: f64 = f64::NAN;
        let mut n_6569: i64 = 0;
        let mut tl_6570: i64 = 0;
        let mut a_6571: i64 = 0;
        let mut f_6572: Ta<u8> = <Ta<u8>>::u();
        let mut i_2_9709: i64 = 0;
        let mut a_2_9713: Arr<f64> = <Arr<f64>>::u();
        g_6560 = G_6559.g_.get();
        S_6561 = self.g_MS_6300.r().d[8].get();
        c0_6562 = self.f_mix_4(&G_6559.s0_.get(), &Arr::of(vec![16.0, 24.0, 32.0]), 0.2);
        sc_6563 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        q_6568 = ((-(1.0 - g_6560.get(8))) * 26.0);
        n_6569 = i64f(m::floor((self.g_ST_6279.r().dr_.get() * 0.8)));
        f_6572 = self.g_fb_5.clone();
        i_6564 = 1;;
        'l1: while (i_6564 < 5) {
            { let t0 = i_6564; let t1 = self.f_mix_4(&self.f_mix_4(&c0_6562, &G_6559.s1_.get(), vg(&([0.0, 0.05, 0.16, 0.3, 0.46]), i_6564)), &Arr::of(vec![232.0, 224.0, 255.0]), (G_6559.fl_.get() * 0.4)); sc_6563.set(t0, t1); };
            i_6564 = i_6564 + 1;
        }
        x_6565 = 24;;
        'l2: while (x_6565 < 108) {
            u_6567 = ((x_6565 + n_6569) % 160);;
            tl_6570 = i64f(m::round(((q_6568 + 1.0) + (((104 - x_6565) as f64) * 0.08))));;
            if (tl_6570 > 0) {
                self.f_vl_619_0(x_6565, 1, tl_6570, &sc_6563.get(2), f64::NAN);
            }
            y_6566 = 0;;
            'l3: while (y_6566 < 22) {
                a_6571 = S_6561.a_.r().geti(((y_6566 * 160) + u_6567));;
                if (((a_6571 != 0) && ((y_6566 + tl_6570) >= 0)) && (((y_6566 + 1) + tl_6570) < 25)) {
                    i_2_9709 = (((((y_6566 + 1) + tl_6570) * 128) + x_6565) * 3);;
                    a_2_9713 = sc_6563.get(a_6571);;
                    f_6572.set(i_2_9709, a_2_9713.get(0));;
                    f_6572.set((i_2_9709 + 1), a_2_9713.get(1));;
                    f_6572.set((i_2_9709 + 2), a_2_9713.get(2));;
                }
                y_6566 = y_6566 + 1;
            }
            x_6565 = x_6565 + 1;
        }
    }

    fn f_hyp_901_0(&self, a_6427: i64, b_6428: i64) -> f64 {
        return m::sqrt((((a_6427 * a_6427) + (b_6428 * b_6428)) as f64));
    }

    fn f_px_616_0(&self, x_4082: i64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615((x_4082 as f64));;
        y_2_8669 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_heavens_926(&self, G_6573: &R<S10>) {
        let mut g_6574: Ta<f64> = <Ta<f64>>::u();
        let mut x_6575: f64 = f64::NAN;
        let mut y_6576: f64 = f64::NAN;
        let mut i_6577: i64 = 0;
        let mut q_6578: f64 = f64::NAN;
        let mut S_6579: R<S17> = <R<S17>>::u();
        let mut a_6580: f64 = f64::NAN;
        let mut clr_6581: f64 = f64::NAN;
        let mut w_6582: Arr<f64> = <Arr<f64>>::u();
        let mut m_6583: Arr<f64> = <Arr<f64>>::u();
        let mut d_6584: Arr<f64> = <Arr<f64>>::u();
        let mut L_6585: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_9716: i64 = 0;
        let mut i_4_9717: i64 = 0;
        let mut i_5_9718: f64 = f64::NAN;
        let mut x_3_9720: i64 = 0;
        let mut x_4_9721: i64 = 0;
        let mut y_3_9723: f64 = f64::NAN;
        let mut y_4_9724: f64 = f64::NAN;
        let mut y_5_9725: i64 = 0;
        let mut q_3_9727: f64 = f64::NAN;
        let mut q_4_9728: f64 = f64::NAN;
        let mut q_5_9729: f64 = f64::NAN;
        let mut a_2_9730: f64 = f64::NAN;
        g_6574 = G_6573.g_.get();
        S_6579 = self.f_masses_917();
        clr_6581 = (G_6573.ni_.get() * self.f_clamp_2_0(((g_6574.get(0) * 1.6) - 0.5), 0, 1));
        if (clr_6581 > 0.02) {
            i_6577 = 0;;
            'l1: while (i_6577 < 26) {
                x_6575 = (28.0 + (self.f_hsh_900_0(((i_6577 as f64) * 3.1)) * 60.0));;
                y_6576 = (4.0 + (self.f_hsh_900_0(((i_6577 as f64) * 7.7)) * 15.0));;
                q_6578 = self.f_hsh_900_0(((i_6577 as f64) * 1.9));;
                self.f_gp_902_0(x_6575, y_6576, 1, 1, &(if (q_6578 > 0.6) { Arr::of(vec![255.0, 244.0, 208.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), (clr_6581 * (0.45 + (q_6578 * 0.5))));
                i_6577 = i_6577 + 1;
            }
        }
        a_6580 = self.f_clamp_2_0((g_6574.get(0) * 1.6), 0, 1);;
        if (((a_6580 > 0.02) && (G_6573.du_.get() > 0.03)) && (G_6573.ni_.get() < 0.9)) {
            y_3_9723 = (21.0 + ((1.0 - G_6573.du_.get()) * self.f_lerp_3_1((-24), 14, self.f_clamp_2_0((G_6573.ni_.get() * 4.0), 0, 1))));;
            a_6580 = (a_6580 * self.g_ST_6279.r().dfa_.get());;
            q_3_9727 = (G_6573.du_.get() * a_6580);;
            self.f_lite_904_0(69, y_3_9723, 40, 15, (q_3_9727 * 0.26), (G_6573.s1_.r().get(0) / 255.0), (G_6573.s1_.r().get(1) / 290.0), (G_6573.s1_.r().get(2) / 330.0));
            self.f_discAt_924_0(69, y_3_9723, &self.f_mix_4(&G_6573.bm_.get(), &Arr::of(vec![255.0, 254.0, 240.0]), 0.85), ((a_6580 * self.f_clamp_2_0((G_6573.du_.get() * 3.0), 0, 1)) * self.f_clamp_2_0((1.0 - (g_6574.get(9) * 1.6)), 0, 1)));
        }
        a_2_9730 = ((self.f_clamp_2_0(((g_6574.get(0) * 3.0) - 0.3), 0, 1) * (1.0 - g_6574.get(9))) * self.g_ST_6279.r().dfa_.get());;
        if ((a_2_9730 > 0.02) && (G_6573.ni_.get() > 0.5)) {
            y_4_9724 = (11.0 + ((1.0 - G_6573.ni_.get()) * 34.0));;
            self.f_lite_904_1(74, y_4_9724, 17, 12, ((a_2_9730 * 0.4) * ((G_6573.ni_.get() * 2.0) - 1.0)), 0.6, 0.75, 1);
            self.f_discAt_924_0(74, y_4_9724, &Arr::of(vec![255.0, 248.0, 228.0]), a_2_9730);
            self.f_gp_902_1(72, (y_4_9724 - 1.0), 2, 2, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9730);
            self.f_gp_902_1(75, (y_4_9724 + 1.0), 2, 1, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9730);
        }
        if (g_6574.get(7) > 0.03) {
            i_3_9716 = 0;;
            'l2: while (i_3_9716 < 4) {
                x_3_9720 = 24;;
                'l3: while (x_3_9720 < 108) {
                    q_4_9728 = (m::sin((((((x_3_9720 as f64) + (self.g_ST_6279.r().dr_.get() * 0.8)) * 0.047) + ((i_3_9716 as f64) * 2.3)) + G_6573.pn_.get())) + (0.45 * m::sin(((((x_3_9720 as f64) + (self.g_ST_6279.r().dr_.get() * 0.5)) * 0.1) - ((i_3_9716 as f64) * 1.7)))));;
                    if (q_4_9728 > 0.0) {
                        self.f_vl_619_0(x_3_9720, i64f(m::round(((5.0 + ((i_3_9716 as f64) * 4.6)) + (m::sin((((x_3_9720 as f64) * 0.06) + (i_3_9716 as f64))) * 0.8)))), (if (q_4_9728 > 0.8) { 2 } else { 1 }), &(if ((i_3_9716 % 2) != 0) { G_6573.skA_.get() } else { G_6573.skB_.get() }), ((g_6574.get(7) * 0.6) * m::min(1.0, (q_4_9728 * 2.2))));
                    }
                    x_3_9720 = x_3_9720 + 1;
                }
                i_3_9716 = i_3_9716 + 1;
            }
        }
        w_6582 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&G_6573.s1_.get(), &Arr::of(vec![255.0, 244.0, 224.0]), 0.35), G_6573.du_.get()), &self.f_mix_4(&G_6573.s1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.35), G_6573.ni_.get());
        m_6583 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![224.0, 236.0, 250.0]), &self.f_mix_4(&self.f_mix_4(&G_6573.s0_.get(), &G_6573.s1_.get(), 0.7), &Arr::of(vec![255.0, 156.0, 120.0]), 0.3), G_6573.du_.get()), &self.f_mix_4(&G_6573.s0_.get(), &G_6573.s1_.get(), 0.85), G_6573.ni_.get());
        d_6584 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![176.0, 196.0, 232.0]), &self.f_mix_4(&self.f_mix_4(&G_6573.s0_.get(), &G_6573.s1_.get(), 0.4), &Arr::of(vec![200.0, 112.0, 136.0]), 0.3), G_6573.du_.get()), &self.f_mix_4(&G_6573.s0_.get(), &G_6573.s1_.get(), 0.55), G_6573.ni_.get());
        L_6585 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), w_6582.clone(), m_6583.clone(), d_6584.clone(), d_6584.clone()]);
        i_4_9717 = 0;;
        'l4: while (i_4_9717 < self.g_CLD_6309.len()) {
            self.f_cloud_927(&G_6573, &S_6579, i_4_9717, &L_6585);
            i_4_9717 = i_4_9717 + 1;
        }
        if tr(self.g_ST_6279.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6279.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.f_clamp_2_2(((1.0 - G_6573.du_.get()) - G_6573.ni_.get()), 0.0, 1.0), G_6573.du_.get(), G_6573.ni_.get()], &Arr::<Arr<f64>>::of(vec![G_6573.s0_.get(), G_6573.s1_.get()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6574.get(8) > 0.03) {
            self.f_lidOf_925(&G_6573);
        }
        q_5_9729 = G_6573.bow_.get();;
        if (q_5_9729 > 0.02) {
            y_5_9725 = 3;;
            'l5: while (y_5_9725 < 26) {
                x_4_9721 = 24;;
                'l6: while (x_4_9721 < 66) {
                    i_5_9718 = (self.f_hyp_901_0((x_4_9721 - 28), (y_5_9725 - 38)) - 27.0);;
                    if ((i_5_9718 >= 0.0) && (i_5_9718 < 6.0)) {
                        self.f_px_616_0(x_4_9721, y_5_9725, (Arr::<[f64; 3]>::of(vec![[168.0, 120.0, 240.0], [88.0, 160.0, 248.0], [96.0, 216.0, 144.0], [255.0, 240.0, 128.0], [255.0, 176.0, 88.0], [255.0, 112.0, 112.0]])).get((i32f(i_5_9718) | i32i(0))), (q_5_9729 * 0.55));
                    }
                    x_4_9721 = x_4_9721 + 1;
                }
                y_5_9725 = y_5_9725 + 1;
            }
        }
    }

    fn f_px_616_1(&self, x_4082: f64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615(x_4082);;
        y_2_8669 = self.f_fl__615(y_4083);;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_shoot_1012(&self, G_7254: &R<S10>) {
        let mut p_7255: f64 = f64::NAN;
        let mut n_7256: i64 = 0;
        let mut q_7257: f64 = f64::NAN;
        let mut a_7258: f64 = f64::NAN;
        let mut i_7259: i64 = 0;
        let mut x_7260: f64 = f64::NAN;
        p_7255 = ((self.g_TT_6276.get() + 9.0) / 19.0);
        n_7256 = i64f(m::floor(p_7255));
        q_7257 = ((p_7255 - (n_7256 as f64)) * 19.0);
        a_7258 = (G_7254.ni_.get() * self.f_clamp_2_0(((G_7254.g_.r().get(0) * 4.0) - 3.0), 0, 1));
        if ((q_7257 > 0.9) || (a_7258 < 0.1)) {
            return;
        }
        x_7260 = (46.0 + (self.f_hsh_900_1(n_7256) * 16.0));;
        i_7259 = 0;;
        'l1: while (i_7259 < 9) {
            self.f_px_616_1(((x_7260 + (q_7257 * 22.0)) - (i_7259 as f64)), (6.0 + (((q_7257 * 22.0) - (i_7259 as f64)) * 0.4)), [232.0, 240.0, 255.0], ((a_7258 * (1.0 - ((i_7259 as f64) / 9.0))) * m::min(1.0, ((0.9 - q_7257) * 4.0))));
            i_7259 = i_7259 + 1;
        }
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7336: Arr<f64> = <Arr<f64>>::u();
        c_2_7336 = self.f_C_1_2(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7336.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7336.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7336.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_hl_618_1(&self, x_4104: f64, y_4105: f64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_town_929(&self, G_6604: &R<S10>) {
        let mut g_6605: Ta<f64> = <Ta<f64>>::u();
        let mut i_6606: i64 = 0;
        let mut j_6607: i64 = 0;
        let mut t_6608: R<S28> = <R<S28>>::u();
        let mut c_6609: Arr<f64> = <Arr<f64>>::u();
        let mut r_6610: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6611: f64 = f64::NAN;
        let mut wh_6612: Arr<f64> = <Arr<f64>>::u();
        let mut k_6613: f64 = f64::NAN;
        let mut on_6614: f64 = f64::NAN;
        let mut sm_6615: Arr<f64> = <Arr<f64>>::u();
        let mut w_6616: f64 = f64::NAN;
        let mut j_2_9735: i64 = 0;
        let mut j_4_9737: i64 = 0;
        g_6605 = G_6604.g_.get();
        sn_6611 = self.f_clamp_2_0(((g_6605.get(4) * 1.5) - 0.2), 0, 1);
        wh_6612 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &G_6604.s1_.get(), (0.3 + (0.4 * G_6604.ni_.get())));
        k_6613 = (g_6605.get(6) * 0.82);
        on_6614 = self.f_clamp_2_0(((G_6604.warm_.get() * 2.2) - 0.2), 0, 1);
        sm_6615 = self.f_mix_4(&self.f_mix_4(&G_6604.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), &G_6604.hc_.get(), 0.25);
        w_6616 = g_6605.get(10);
        i_6606 = 0;;
        'l1: while (i_6606 < 10) {
            t_6608 = self.g_TOWN_6314.get(i_6606);;
            c_6609 = self.f_mix_4(&self.f_mix_4(&G_6604.hc_.get(), &(if ((i_6606 % 3) != 0) { Arr::of(vec![255.0, 228.0, 212.0]) } else { Arr::of(vec![232.0, 192.0, 192.0]) }), (0.12 * (1.0 - G_6604.ni_.get()))), &G_6604.s1_.get(), k_6613);;
            r_6610 = self.f_mix_4(&self.f_scl_5(&c_6609, 0.84), &wh_6612, (sn_6611 * 0.85));;
            self.f_rect_617(t_6608._0_.get(), t_6608._2_.get(), t_6608._1_.get(), (30.0 - t_6608._2_.get()), &c_6609, f64::NAN);
            if (t_6608._3_.get() == Sym(105)) {
                j_6607 = 0;;
                'l2: while (j_6607 < 3) {
                    self.f_hl_618_1(((t_6608._0_.get() + 1.0) + (j_6607 as f64)), ((t_6608._2_.get() - 1.0) - (j_6607 as f64)), ((t_6608._1_.get() - 2.0) - ((j_6607 * 2) as f64)), &r_6610, f64::NAN);
                    j_6607 = j_6607 + 1;
                }
            } else {
                self.f_hl_618_1(t_6608._0_.get(), (t_6608._2_.get() - 1.0), t_6608._1_.get(), &r_6610, f64::NAN);
                self.f_hl_618_1((t_6608._0_.get() + 1.0), (t_6608._2_.get() - 2.0), (t_6608._1_.get() - 2.0), &r_6610, f64::NAN);
                self.f_rect_617(((t_6608._0_.get() + t_6608._1_.get()) - 3.0), (t_6608._2_.get() - 4.0), 1.0, 2.0, &r_6610, f64::NAN);
                if (((i_6606 % 3) != 1) && (k_6613 < 0.5)) {
                    j_2_9735 = 1;;
                    'l3: while (j_2_9735 < 7) {
                        self.f_gp_902_0(((((t_6608._0_.get() + t_6608._1_.get()) - 3.0) - ((j_2_9735 as f64) * (0.25 + (w_6616 * 1.4)))) + (m::sin((((self.g_TT_6276.get() * 0.9) + (i_6606 as f64)) - ((j_2_9735 as f64) * 0.6))) * 0.6)), ((t_6608._2_.get() - 4.0) - ((j_2_9735 as f64) * (1.0 - (w_6616 * 0.5)))), (if (j_2_9735 > 2) { 2 } else { 1 }), 1, &sm_6615, (0.75 - ((j_2_9735 as f64) * 0.1)));
                        j_2_9735 = j_2_9735 + 1;
                    }
                }
            }
            j_4_9737 = 1;;
            'l4: while ((j_4_9737 as f64) < (t_6608._1_.get() - 1.0)) {
                if (self.f_hsh_900_1(((i_6606 * 5) + j_4_9737)) < 0.75) {
                    self.f_gp_902_0((t_6608._0_.get() + (j_4_9737 as f64)), (t_6608._2_.get() + 2.0), 1, 2, &(if ((on_6614 > 0.03) && (self.f_hsh_900_0((((i_6606 as f64) * 3.3) + (j_4_9737 as f64))) < 0.7)) { self.f_mix_4(&r_6610, &Arr::of(vec![255.0, 216.0, 128.0]), (on_6614 * (1.0 - (k_6613 * 0.7)))) } else { r_6610.clone() }), f64::NAN);
                }
                j_4_9737 = (j_4_9737 + 3);;
            }
            i_6606 = i_6606 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_O_928(&self, h_6594: [f64; 3], d_6595: f64, t_6596: f64) -> Arr<f64> {
        let mut z_6597: Sym = Sym(0);
        let mut m_6598: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6599: Arr<f64> = <Arr<f64>>::u();
        let mut i_6600: i64 = 0;
        let mut r_6601: Arr<f64> = <Arr<f64>>::u();
        let mut k_6602: f64 = f64::NAN;
        let mut l_6603: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9731: [f64; 3] = <[f64; 3]>::u();
        z_6597 = self.st.cat(self.st.cat(self.st.hex(&h_6594), self.st.num(d_6595)), (if tr(t_6596) { Sym(118) } else { Sym(110) }));
        m_6598 = self.g_G0_6280.r().mO_.get();
        v_6599 = m_6598.get((z_6597.0 as f64));
        if v_6599.clone().some() {
            return v_6599.clone();
        }
        v_2_9731 = self.f_C_1_0(h_6594);;
        l_6603 = (if tr(t_6596) { self.g_G0_6280.r().tr_.get() } else { self.g_G0_6280.r().fd_.get() });;
        r_6601 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        k_6602 = self.f_clamp_2_3(({ let t0 = d_6595; if tr(t0) { t0 } else { 0.0 } } * (0.1 + (self.g_G0_6280.r().g_.r().get(6) * 2.0))), 0, 0.96);;
        i_6600 = 0;;
        'l1: while (i_6600 < 3) {
            r_6601.set(i_6600, m::min(255.0, (((((vg(&v_2_9731, i_6600) * l_6603.get(i_6600)) / 200.0) + (self.g_G0_6280.r().fl_.get() * 24.0)) * (1.0 - k_6602)) + (self.g_G0_6280.r().s1_.r().get(i_6600) * k_6602))));;
            i_6600 = i_6600 + 1;
        }
        return { let t1 = z_6597; let t2 = r_6601.clone(); m_6598.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_lite_904_2(&self, cx_6443: i64, cy_6444: i64, rx_6445: i64, ry_6446: i64, g_6447: f64, r1_6448: i64, g1_6449: f64, b1_6450: f64) {
        let mut ya_6451: f64 = f64::NAN;
        let mut yb_6452: f64 = f64::NAN;
        let mut xa_6453: f64 = f64::NAN;
        let mut xb_6454: f64 = f64::NAN;
        let mut x_6455: f64 = f64::NAN;
        let mut y_6456: f64 = f64::NAN;
        let mut d_6457: f64 = f64::NAN;
        let mut v_6458: f64 = f64::NAN;
        let mut i_6459: f64 = f64::NAN;
        let mut f_6460: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9679: f64 = f64::NAN;
        if (g_6447 < 0.02) {
            return;
        }
        ya_6451 = m::max(self.g_clip_6.y0_.get(), ((cy_6444 - ry_6446) as f64));
        yb_6452 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6444 + ry_6446) as f64));
        xa_6453 = m::max(self.g_clip_6.x0_.get(), ((cx_6443 - rx_6445) as f64));
        xb_6454 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6443 + rx_6445) as f64));
        f_6460 = self.g_fb_5.clone();
        y_6456 = ya_6451;;
        'l1: while (y_6456 <= yb_6452) {
            v_6458 = ((y_6456 - (cy_6444 as f64)) / (ry_6446 as f64));;
            v_6458 = (v_6458 * v_6458);;
            x_6455 = xa_6453;; i_6459 = (((y_6456 * 128.0) + xa_6453) * 3.0);;
            'l2: while (x_6455 <= xb_6454) {
                'c2: {
                    d_6457 = ((x_6455 - (cx_6443 as f64)) / (rx_6445 as f64));;
                    d_2_9679 = ((1.0 - (d_6457 * d_6457)) - v_6458);;
                    if (d_2_9679 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9679 = (d_2_9679 * ((d_2_9679 * g_6447) * 255.0));;
                    f_6460.setf(i_6459, m::min(255.0, ((f_6460.getif(i_6459) as f64) + (d_2_9679 * (r1_6448 as f64)))));;
                    f_6460.setf((i_6459 + 1.0), m::min(255.0, ((f_6460.getif((i_6459 + 1.0)) as f64) + (d_2_9679 * g1_6449))));;
                    f_6460.setf((i_6459 + 2.0), m::min(255.0, ((f_6460.getif((i_6459 + 2.0)) as f64) + (d_2_9679 * b1_6450))));;
                }
                x_6455 = x_6455 + 1.0; i_6459 = (i_6459 + 3.0);;
            }
            y_6456 = y_6456 + 1.0;
        }
    }

    fn f_tram_930(&self, G_6617: &R<S10>) {
        let mut p_6618: f64 = f64::NAN;
        let mut n_6619: i64 = 0;
        let mut q_6620: f64 = f64::NAN;
        let mut d_6621: i64 = 0;
        let mut x_6622: i64 = 0;
        let mut on_6623: f64 = f64::NAN;
        let mut c_6624: Arr<f64> = <Arr<f64>>::u();
        let mut i_6625: i64 = 0;
        let mut w_6626: Arr<f64> = <Arr<f64>>::u();
        let mut a_6627: f64 = f64::NAN;
        let mut i_2_9738: f64 = f64::NAN;
        p_6618 = ((self.g_TT_6276.get() + 19.0) / 27.0);
        n_6619 = i64f(m::floor(p_6618));
        q_6620 = ((p_6618 - (n_6619 as f64)) * 27.0);
        d_6621 = (if ((n_6619 % 2) != 0) { (-1) } else { 1 });
        on_6623 = (self.f_clamp_2_0(((G_6617.warm_.get() * 2.2) - 0.2), 0, 1) * (1.0 - G_6617.g_.r().get(8)));
        if (q_6620 > 13.5) {
            return;
        }
        x_6622 = i64f(m::round((if (d_6621 > 0) { (((24 - 20) as f64) + (q_6620 * 8.0)) } else { (((108 + 2) as f64) - (q_6620 * 8.0)) })));;
        c_6624 = self.f_O_928([232.0, 128.0, 120.0], 0.3, f64::NAN);;
        a_6627 = self.f_clamp_2_0((1.0 - (G_6617.g_.r().get(8) * 1.5)), 0, 1);;
        if (a_6627 < 0.5) {
            return;
        }
        self.f_rect_617((x_6622 as f64), 25.0, 18.0, 5.0, &c_6624, f64::NAN);
        self.f_hl_618_0((x_6622 + 1), 24, 16, &self.f_O_928([255.0, 240.0, 216.0], 0.3, f64::NAN), f64::NAN);
        self.f_hl_618_0(x_6622, 28, 18, &self.f_O_928([255.0, 240.0, 216.0], 0.3, f64::NAN), f64::NAN);
        w_6626 = self.f_mix_4(&self.f_O_928([92.0, 124.0, 164.0], 0.3, f64::NAN), &Arr::of(vec![255.0, 228.0, 156.0]), (on_6623 * (1.0 - (G_6617.g_.r().get(6) * 0.5))));;
        i_6625 = 0;;
        'l1: while (i_6625 < 4) {
            self.f_rect_617((((x_6622 + 2) + (i_6625 * 4)) as f64), 26.0, 2.0, 2.0, &w_6626, f64::NAN);
            i_6625 = i_6625 + 1;
        }
        self.f_rect_617(((x_6622 + 8) as f64), 22.0, 1.0, 2.0, &self.f_O_928([92.0, 108.0, 152.0], 0.3, f64::NAN), f64::NAN);
        if ((on_6623 > 0.05) || (G_6617.g_.r().get(6) > 0.5)) {
            i_2_9738 = m::max(on_6623, (0.6 * G_6617.g_.r().get(6)));;
            self.f_lite_904_2((x_6622 + 9), 28, 15, 5, (i_2_9738 * 0.3), 1, 0.75, 0.36);
            self.f_lite_904_2((if (d_6621 > 0) { (x_6622 + 19) } else { (x_6622 - 2) }), 28, 7, 4, (i_2_9738 * 0.5), 1, 0.9, 0.6);
        }
    }

    fn f_banks_938(&self, G_6734: &R<S10>, y0_6735: i64, n_6736: i64, sp_6737: i64) {
        let mut a_6738: f64 = f64::NAN;
        let mut i_6739: i64 = 0;
        let mut x_6740: i64 = 0;
        let mut q_6741: f64 = f64::NAN;
        let mut y_6742: i64 = 0;
        a_6738 = G_6734.g_.r().get(6);
        if (a_6738 < 0.2) {
            return;
        }
        i_6739 = 0;;
        'l1: while (i_6739 < n_6736) {
            x_6740 = 24;;
            'l2: while (x_6740 < 108) {
                q_6741 = (m::sin(((((x_6740 as f64) + ((self.g_TT_6276.get() * (sp_6737 as f64)) * (1.0 + ((i_6739 as f64) * 0.3)))) * 0.06) + ((i_6739 as f64) * 2.4))) + (0.5 * m::sin(((((x_6740 as f64) - (self.g_TT_6276.get() * (sp_6737 as f64))) * 0.13) + (i_6739 as f64)))));;
                y_6742 = i64f(m::round((((y0_6735 + (i_6739 * 4)) as f64) + m::sin((((x_6740 as f64) * 0.05) + ((i_6739 * 2) as f64))))));;
                if (q_6741 > (-0.3)) {
                    self.f_vl_619_0(x_6740, y_6742, (if (q_6741 > 0.5) { 4 } else { 2 }), &G_6734.fogc_.get(), self.f_clamp_2_2((((a_6738 - 0.2) * (q_6741 + 0.3)) * 0.7), 0.0, 0.7));
                }
                x_6740 = x_6740 + 1;
            }
            i_6739 = i_6739 + 1;
        }
    }

    fn f_park_932(&self, G_6633: &R<S10>) {
        let mut g_6634: Ta<f64> = <Ta<f64>>::u();
        let mut f_6635: Ta<u8> = <Ta<u8>>::u();
        let mut x_6636: i64 = 0;
        let mut y_6637: i64 = 0;
        let mut k_6638: i64 = 0;
        let mut i_6639: i64 = 0;
        let mut c_6640: Arr<f64> = <Arr<f64>>::u();
        let mut L_6641: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sn_6642: f64 = f64::NAN;
        let mut sl_6643: f64 = f64::NAN;
        let mut fl_6644: f64 = f64::NAN;
        let mut wh_6645: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6646: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6647: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6648: Arr<f64> = <Arr<f64>>::u();
        let mut d_6649: f64 = f64::NAN;
        let mut v_6650: f64 = f64::NAN;
        let mut pd_6651: f64 = f64::NAN;
        let mut e_6652: i64 = 0;
        let mut i_2_9745: i64 = 0;
        let mut i_4_9747: i64 = 0;
        g_6634 = G_6633.g_.get();
        f_6635 = self.g_fb_5.clone();
        L_6641 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        sn_6642 = self.f_clamp_2_0(((g_6634.get(4) * 1.4) - 0.2), 0, 1);
        sl_6643 = g_6634.get(5);
        fl_6644 = g_6634.get(11);
        wh_6645 = self.f_O_928([255.0, 255.0, 255.0], 0.1, f64::NAN);
        w2_6646 = self.f_O_928([216.0, 228.0, 250.0], 0.1, f64::NAN);
        w3_6647 = self.f_O_928([188.0, 205.0, 240.0], 0.1, f64::NAN);
        wt_6648 = self.f_mix_4(&self.f_mix_4(&G_6633.s0_.get(), &G_6633.s1_.get(), 0.65), &G_6633.bm_.get(), 0.15);
        pd_6651 = (G_6633.pw_.get() * (0.34 - (0.1 * G_6633.ni_.get())));
        y_6637 = 0;;
        'l1: while (y_6637 < 18) {
            d_6649 = (0.6 - ((y_6637 as f64) * 0.04));;
            i_6639 = 1;;
            'l2: while (i_6639 < 6) {
                { let t0 = i_6639; let t1 = self.f_O_928(self.g_FLO_6325.get(i_6639), ((i64f(m::round((d_6649 * 20.0))) as f64) / 20.0), f64::NAN); L_6641.set(t0, t1); };
                { let t2 = i_6639; let t3 = self.f_mix_4(&L_6641.get(i_6639), &(if (i_6639 == 3) { w3_6647.clone() } else { (if ((i_6639 == 2) || (i_6639 > 3)) { w2_6646.clone() } else { wh_6645.clone() }) }), (sn_6642 * 0.92)); L_6641.set(t2, t3); };
                i_6639 = i_6639 + 1;
            }
            x_6636 = 24;;
            'l3: while (x_6636 < 108) {
                e_6652 = ((y_6637 * 128) + x_6636);;
                k_6638 = self.g_LAWN_6317.r().geti(e_6652);;
                c_6640 = L_6641.get(k_6638);;
                if (((fl_6644 > 0.05) && (y_6637 > 3)) && (self.g_PUD_6321.r().get(e_6652) < (fl_6644 * 0.42))) {
                    c_6640 = wt_6648.clone();;
                } else {
                    if ((sl_6643 > 0.05) && (self.g_SLU_6322.r().get(e_6652) < (sl_6643 * 0.52))) {
                        c_6640 = w2_6646.clone();;
                    }
                }
                v_6650 = 1.0;;
                if (pd_6651 > 0.02) {
                    v_6650 = (1.0 - (pd_6651 * self.f_clamp_2_0(((m::abs((((x_6636 as f64) - G_6633.pool_.get()) - (((y_6637 - 6) as f64) * 1.6))) - 13.0) / 6.0), 0, 1)));;
                }
                i_2_9745 = ((((y_6637 + 28) * 128) + x_6636) * 3);;
                f_6635.set(i_2_9745, (c_6640.get(0) * v_6650));;
                f_6635.set((i_2_9745 + 1), (c_6640.get(1) * v_6650));;
                f_6635.set((i_2_9745 + 2), (c_6640.get(2) * v_6650));;
                x_6636 = x_6636 + 1;
            }
            y_6637 = y_6637 + 1;
        }
        if (sn_6642 < 0.6) {
            i_4_9747 = 0;;
            'l4: while (i_4_9747 < 22) {
                self.f_gp_902_0((if ((i_4_9747 % 2) != 0) { (26.0 + (self.f_hsh_900_0(((i_4_9747 as f64) * 3.7)) * 18.0)) } else { (84.0 + (self.f_hsh_900_0(((i_4_9747 as f64) * 3.7)) * 22.0)) }), (36.0 + (self.f_hsh_900_0(((i_4_9747 as f64) * 5.1)) * 9.0)), (if ((i_4_9747 % 3) != 0) { 1 } else { 2 }), 1, &self.f_O_928((if ((i_4_9747 % 4) < 2) { [240.0, 160.0, 80.0] } else { [224.0, 120.0, 88.0] }), 0.2, f64::NAN), (1.0 - sn_6642));
                i_4_9747 = i_4_9747 + 1;
            }
        }
    }

    fn f_lb_903_0(&self, x0_6435: i64, y0_6436: i64, x1_6437: f64, y1_6438: i64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(i64f(m::round(m::max(m::abs((x1_6437 - (x0_6435 as f64))), ((y1_6438 - y0_6436).abs() as f64)))));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round(((x0_6435 as f64) + (((x1_6437 - (x0_6435 as f64)) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (i64f(m::round(((y0_6436 as f64) + ((((y1_6438 - y0_6436) * z_6442) as f64) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_tree_936(&self, G_6700: &R<S10>, m_6701: &R<S18>, x_6702: i64, y_6703: i64, tx_6704: i64, ty_6705: i64, th_6706: i64, c_6707: &Arr<[f64; 3]>, d_6708: f64, n_6709: i64) {
        let mut g_6710: Ta<f64> = <Ta<f64>>::u();
        let mut L_6711: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6712: i64 = 0;
        let mut sn_6713: f64 = f64::NAN;
        let mut sl_6714: f64 = f64::NAN;
        let mut w_6715: f64 = f64::NAN;
        let mut f_6716: Ta<u8> = <Ta<u8>>::u();
        let mut sh_6717: f64 = f64::NAN;
        let mut tk_6718: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6719: Arr<f64> = <Arr<f64>>::u();
        let mut X_6720: i64 = 0;
        let mut Y_6721: i64 = 0;
        let mut k_6722: i64 = 0;
        let mut q_6723: i64 = 0;
        let mut a_6724: i64 = 0;
        let mut v_6725: i64 = 0;
        let mut i3_6726: i64 = 0;
        let mut t1_6727: f64 = f64::NAN;
        let mut a_2_9782: Arr<f64> = <Arr<f64>>::u();
        g_6710 = G_6700.g_.get();
        L_6711 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        sn_6713 = g_6710.get(4);
        sl_6714 = g_6710.get(5);
        w_6715 = g_6710.get(10);
        f_6716 = self.g_fb_5.clone();
        sh_6717 = ((m::sin(((self.g_ST_6279.r().swp_.get() * (0.8 + ((n_6709 as f64) * 0.13))) + ((n_6709 * 2) as f64))) * (0.3 + (w_6715 * 1.1))) - (w_6715 * 1.1));
        tk_6718 = self.f_O_928([148.0, 104.0, 140.0], d_6708, 1.0);
        wh_6719 = self.f_O_928([255.0, 255.0, 255.0], (d_6708 * 0.7), f64::NAN);
        t1_6727 = self.f_clamp_2_2(((sn_6713 * 1.3) - 0.15), 0.0, 1.0);
        self.f_rect_617((tx_6704 as f64), (ty_6705 as f64), (th_6706 as f64), ((if (th_6706 > 2) { 14 } else { 8 }) as f64), &tk_6718, f64::NAN);
        self.f_vl_619_0(tx_6704, ty_6705, (if (th_6706 > 2) { 14 } else { 8 }), &self.f_mix_4(&tk_6718, &G_6700.bm_.get(), (0.2 * g_6710.get(0))), f64::NAN);
        self.f_lb_903_0((tx_6704 + (i32i(th_6706) >> (1 & 31))), (ty_6705 + 3), ((((tx_6704 - th_6706) - 1) as f64) + (sh_6717 * 0.5)), (ty_6705 - 4), &tk_6718, (if (th_6706 > 2) { 2 } else { 1 }));
        self.f_lb_903_0((tx_6704 + (i32i(th_6706) >> (1 & 31))), (ty_6705 + 2), ((((tx_6704 + th_6706) + 3) as f64) + (sh_6717 * 0.5)), (ty_6705 - 4), &tk_6718, (if (th_6706 > 2) { 2 } else { 1 }));
        i_6712 = 0;;
        'l1: while (i_6712 < 4) {
            let _ = L_6711.clone().push(self.f_mix_4(&self.f_O_928(c_6707.get(i_6712), d_6708, 1.0), &G_6700.bm_.get(), (if (i_6712 == 0) { (g_6710.get(0) * ((0.1 + (0.3 * G_6700.du_.get())) + (0.2 * G_6700.ni_.get()))) } else { 0.0 })));
            i_6712 = i_6712 + 1;
        }
        if (t1_6727 > 0.0) {
            {  let t0 = self.f_mix_4(&L_6711.get(1), &wh_6719, t1_6727); L_6711.set(1, t0); };
            {  let t1 = self.f_mix_4(&L_6711.get(4), &wh_6719, (t1_6727 * 0.55)); L_6711.set(4, t1); };
            {  let t2 = self.f_mix_4(&L_6711.get(2), &wh_6719, (t1_6727 * 0.22)); L_6711.set(2, t2); };
        } else {
            if (sl_6714 > 0.1) {
                {  let t3 = self.f_mix_4(&L_6711.get(1), &wh_6719, (sl_6714 * 0.45)); L_6711.set(1, t3); };
            }
        }
        Y_6721 = 0;;
        'l2: while ((Y_6721 as f64) < m_6701.h_.get()) {
            'c2: {
                v_6725 = (Y_6721 + y_6703);;
                if ((v_6725 < 1) || (v_6725 > 44)) {
                    break 'c2;
                }
                q_6723 = i64f(m::round(((sh_6717 * (1.0 - (((Y_6721 as f64) / m_6701.h_.get()) * 0.7))) + ((w_6715 * 0.6) * m::sin(((self.g_ST_6279.r().swp_.get() * 1.9) + ((Y_6721 as f64) * 0.35)))))));;
                X_6720 = 0;;
                'l3: while ((X_6720 as f64) < m_6701.w_.get()) {
                    'c3: {
                        a_6724 = m_6701.a_.r().getif((((Y_6721 as f64) * m_6701.w_.get()) + (X_6720 as f64)));;
                        if !(a_6724 != 0) {
                            break 'c3;
                        }
                        k_6722 = ((X_6720 + x_6702) + q_6723);;
                        if ((k_6722 < 24) || (k_6722 >= 108)) {
                            break 'c3;
                        }
                        a_2_9782 = L_6711.get(a_6724);;
                        i3_6726 = (((v_6725 * 128) + k_6722) * 3);;
                        f_6716.set(i3_6726, a_2_9782.get(0));;
                        f_6716.set((i3_6726 + 1), a_2_9782.get(1));;
                        f_6716.set((i3_6726 + 2), a_2_9782.get(2));;
                    }
                    X_6720 = X_6720 + 1;
                }
            }
            Y_6721 = Y_6721 + 1;
        }
    }

    fn f_gp_902_2(&self, x_6429: i64, y_6430: i64, w_6431: i64, h_6432: i64, c_6433: &Arr<f64>, a_6434: f64) {
        self.f_rect_617((x_6429 as f64), (y_6430 as f64), (w_6431 as f64), (h_6432 as f64), &c_6433, a_6434);
    }

    fn f_bandstand_935(&self, G_6690: &R<S10>) {
        let mut sn_6691: f64 = f64::NAN;
        let mut r_6692: Arr<f64> = <Arr<f64>>::u();
        let mut r1_6693: Arr<f64> = <Arr<f64>>::u();
        let mut p_6694: Arr<f64> = <Arr<f64>>::u();
        let mut b_6695: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6696: Arr<f64> = <Arr<f64>>::u();
        let mut x_6697: i64 = 0;
        let mut i_6698: i64 = 0;
        let mut a_6699: f64 = f64::NAN;
        let mut sn_2_9775: f64 = f64::NAN;
        let mut p_2_9776: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9777: i64 = 0;
        let mut i_3_9778: i64 = 0;
        sn_6691 = self.f_clamp_2_2(((G_6690.g_.r().get(4) * 1.4) - 0.2), 0.0, 1.0);
        r_6692 = self.f_O_928([88.0, 168.0, 164.0], 0.32, f64::NAN);
        r1_6693 = self.f_mix_4(&self.f_O_928([140.0, 208.0, 192.0], 0.32, f64::NAN), &G_6690.bm_.get(), (G_6690.g_.r().get(0) * 0.2));
        p_6694 = self.f_mix_4(&self.f_O_928([255.0, 244.0, 228.0], 0.32, f64::NAN), &self.f_O_928([168.0, 152.0, 184.0], 0.2, f64::NAN), sn_6691);
        b_6695 = self.f_O_928([212.0, 164.0, 152.0], 0.32, f64::NAN);
        wh_6696 = self.f_O_928([255.0, 255.0, 255.0], 0.25, f64::NAN);
        x_6697 = 53;
        p_2_9776 = self.f_mix_4(&p_6694, &r_6692, (G_6690.g_.r().get(8) * 0.45));;
        i_6698 = 0;;
        'l1: while (i_6698 < 5) {
            self.f_hl_618_0(((x_6697 - 1) - (i_6698 * 2)), (20 + i_6698), (3 + (i_6698 * 4)), &self.f_mix_4(&r_6692, &wh_6696, (if (i_6698 > 2) { 0.0 } else { (sn_6691 * 0.9) })), f64::NAN);
            self.f_hl_618_0(x_6697, (20 + i_6698), (2 + (i_6698 * 2)), &self.f_mix_4(&r1_6693, &wh_6696, (if (i_6698 > 2) { (sn_6691 * 0.2) } else { sn_6691 })), f64::NAN);
            i_6698 = i_6698 + 1;
        }
        self.f_vl_619_0(x_6697, 18, 2, &p_2_9776, f64::NAN);
        self.f_hl_618_0((x_6697 - 9), 25, 19, &self.f_mix_4(&p_2_9776, &r_6692, self.f_clamp_2_2(G_6690.g_.r().get(8), 0.0, 1.0)), f64::NAN);
        self.f_hl_618_0((x_6697 - 9), 26, 19, &self.f_mix_4(&p_2_9776, &r_6692, (0.6 + (0.4 * self.f_clamp_2_2(G_6690.g_.r().get(8), 0.0, 1.0)))), f64::NAN);
        i_2_9777 = 0;;
        'l2: while (i_2_9777 < 4) {
            self.f_vl_619_0((((x_6697 - 8) + (i_2_9777 * 5)) + (if (i_2_9777 > 1) { 1 } else { 0 })), 27, 5, &p_2_9776, f64::NAN);
            i_2_9777 = i_2_9777 + 1;
        }
        self.f_hl_618_0((x_6697 - 8), 30, 17, &p_2_9776, f64::NAN);
        self.f_rect_617(((x_6697 - 9) as f64), 32.0, 19.0, 2.0, &b_6695, f64::NAN);
        self.f_hl_618_0((x_6697 - 9), 32, 19, &p_2_9776, f64::NAN);
        a_6699 = ((self.f_clamp_2_0(((G_6690.warm_.get() * 2.0) - 0.5), 0, 1) * (1.0 - G_6690.g_.r().get(8))) * (1.0 - (G_6690.g_.r().get(6) * 0.7)));;
        if (a_6699 > 0.03) {
            i_3_9778 = 0;;
            'l3: while (i_3_9778 < 6) {
                sn_2_9775 = self.f_clamp_2_2(((a_6699 * 3.0) - ((i_3_9778 as f64) * 0.35)), 0.0, 1.0);;
                self.f_gp_902_2((((x_6697 - 8) + (i_3_9778 * 3)) + (if (i_3_9778 > 2) { 1 } else { 0 })), (27 + (i_3_9778 % 2)), 1, 1, &(if ((i_3_9778 % 3) == 1) { Arr::of(vec![255.0, 176.0, 160.0]) } else { Arr::of(vec![255.0, 232.0, 160.0]) }), sn_2_9775);
                i_3_9778 = i_3_9778 + 1;
            }
            self.f_lite_904_2(x_6697, 29, 12, 6, (a_6699 * 0.42), 1, 0.7, 0.3);
        }
    }

    fn f_lite_904_3(&self, cx_6443: i64, cy_6444: i64, rx_6445: f64, ry_6446: f64, g_6447: f64, r1_6448: i64, g1_6449: f64, b1_6450: f64) {
        let mut ya_6451: f64 = f64::NAN;
        let mut yb_6452: f64 = f64::NAN;
        let mut xa_6453: f64 = f64::NAN;
        let mut xb_6454: f64 = f64::NAN;
        let mut x_6455: f64 = f64::NAN;
        let mut y_6456: f64 = f64::NAN;
        let mut d_6457: f64 = f64::NAN;
        let mut v_6458: f64 = f64::NAN;
        let mut i_6459: f64 = f64::NAN;
        let mut f_6460: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9679: f64 = f64::NAN;
        if (g_6447 < 0.02) {
            return;
        }
        ya_6451 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil(((cy_6444 as f64) - ry_6446))) as f64));
        yb_6452 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor(((cy_6444 as f64) + ry_6446))) as f64));
        xa_6453 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil(((cx_6443 as f64) - rx_6445))) as f64));
        xb_6454 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor(((cx_6443 as f64) + rx_6445))) as f64));
        f_6460 = self.g_fb_5.clone();
        y_6456 = ya_6451;;
        'l1: while (y_6456 <= yb_6452) {
            v_6458 = ((y_6456 - (cy_6444 as f64)) / ry_6446);;
            v_6458 = (v_6458 * v_6458);;
            x_6455 = xa_6453;; i_6459 = (((y_6456 * 128.0) + xa_6453) * 3.0);;
            'l2: while (x_6455 <= xb_6454) {
                'c2: {
                    d_6457 = ((x_6455 - (cx_6443 as f64)) / rx_6445);;
                    d_2_9679 = ((1.0 - (d_6457 * d_6457)) - v_6458);;
                    if (d_2_9679 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9679 = (d_2_9679 * ((d_2_9679 * g_6447) * 255.0));;
                    f_6460.setf(i_6459, m::min(255.0, ((f_6460.getif(i_6459) as f64) + (d_2_9679 * (r1_6448 as f64)))));;
                    f_6460.setf((i_6459 + 1.0), m::min(255.0, ((f_6460.getif((i_6459 + 1.0)) as f64) + (d_2_9679 * g1_6449))));;
                    f_6460.setf((i_6459 + 2.0), m::min(255.0, ((f_6460.getif((i_6459 + 2.0)) as f64) + (d_2_9679 * b1_6450))));;
                }
                x_6455 = x_6455 + 1.0; i_6459 = (i_6459 + 3.0);;
            }
            y_6456 = y_6456 + 1.0;
        }
    }

    fn f_lampposts_937(&self, G_6728: &R<S10>) {
        let mut i_6729: i64 = 0;
        let mut x_6730: i64 = 0;
        let mut on_6731: f64 = f64::NAN;
        let mut a_6732: f64 = f64::NAN;
        let mut c_6733: Arr<f64> = <Arr<f64>>::u();
        on_6731 = (self.f_clamp_2_0(((G_6728.warm_.get() * 2.0) - 0.35), 0, 1) * (1.0 - G_6728.g_.r().get(8)));
        c_6733 = self.f_O_928([92.0, 108.0, 152.0], 0.15, f64::NAN);
        i_6729 = 0;;
        'l1: while (i_6729 < 2) {
            x_6730 = (if (i_6729 != 0) { 87 } else { 41 });;
            a_6732 = (if on_6731.is_nan() { self.g_ST_6279.r().lp_.r().get(i_6729) } else { on_6731 });;
            self.g_ST_6279.r().lp_.r().set(i_6729, (if on_6731.is_nan() { a_6732 } else { on_6731 }));;
            self.f_vl_619_0(x_6730, 29, 11, &c_6733, f64::NAN);
            self.f_hl_618_0((x_6730 - 1), 39, 3, &c_6733, f64::NAN);
            self.f_rect_617(((x_6730 - 1) as f64), 26.0, 3.0, 3.0, &self.f_mix_4(&self.f_O_928([228.0, 236.0, 244.0], 0.15, f64::NAN), &Arr::of(vec![255.0, 236.0, 168.0]), a_6732), f64::NAN);
            self.f_hl_618_0((x_6730 - 1), 25, 3, &c_6733, f64::NAN);
            if (a_6732 > 0.03) {
                self.f_lite_904_3(x_6730, 27, (9.0 + (G_6728.g_.r().get(6) * 5.0)), (8.0 + (G_6728.g_.r().get(6) * 4.0)), (a_6732 * (0.4 - (G_6728.g_.r().get(6) * (0.12 + (0.1 * G_6728.du_.get()))))), 1, 0.74, 0.36);
                self.f_lite_904_2(x_6730, 39, 11, 3, (a_6732 * 0.3), 1, 0.74, 0.36);
            }
            i_6729 = i_6729 + 1;
        }
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_gp_902_3(&self, x_6429: f64, y_6430: i64, w_6431: i64, h_6432: i64, c_6433: &Arr<f64>, a_6434: f64) {
        self.f_rect_617((i64f(m::round(x_6429)) as f64), (y_6430 as f64), (w_6431 as f64), (h_6432 as f64), &c_6433, a_6434);
    }

    fn f_lb_903_1(&self, x0_6435: i64, y0_6436: i64, x1_6437: i64, y1_6438: i64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(((x1_6437 - x0_6435).abs()).max((y1_6438 - y0_6436).abs()));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round(((x0_6435 as f64) + ((((x1_6437 - x0_6435) * z_6442) as f64) / (n_6441 as f64))))) as f64), (i64f(m::round(((y0_6436 as f64) + ((((y1_6438 - y0_6436) * z_6442) as f64) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_px_616_2(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615((x_4082 as f64));;
        y_2_8669 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_boat_934(&self, G_6678: &R<S10>, ice_6679: f64) {
        let mut w_6680: f64 = f64::NAN;
        let mut r_6681: f64 = f64::NAN;
        let mut a_6682: f64 = f64::NAN;
        let mut X_6683: i64 = 0;
        let mut Y_6684: i64 = 0;
        let mut t_6685: i64 = 0;
        let mut c_6686: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6687: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6688: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6689: Arr<f64> = <Arr<f64>>::u();
        w_6680 = G_6678.g_.r().get(10);
        r_6681 = (1.0 - ice_6679);
        a_6682 = (m::sin((self.g_TT_6276.get() * (1.1 + (w_6680 * 0.8)))) * r_6681);
        X_6683 = (55 + i64f(m::round(((m::sin((self.g_TT_6276.get() * 0.33)) * 1.2) * r_6681))));
        Y_6684 = (38 - i64f(m::round((G_6678.g_.r().get(11) * 0.8))));
        t_6685 = i64f(m::round((a_6682 * (0.5 + (w_6680 * 0.5)))));
        c_6686 = self.f_O_928([224.0, 100.0, 88.0], 0.1, f64::NAN);
        c1_6687 = self.f_O_928([255.0, 240.0, 220.0], 0.1, f64::NAN);
        dk_6688 = self.f_O_928([140.0, 84.0, 112.0], 0.1, f64::NAN);
        wh_6689 = self.f_O_928([255.0, 255.0, 255.0], 0.05, f64::NAN);
        self.f_rect_617(69.0, 35.0, 2.0, 5.0, &dk_6688, f64::NAN);
        self.f_hl_618_0(69, 34, 2, &c1_6687, f64::NAN);
        if (ice_6679 < 0.55) {
            self.f_lb_903_1((X_6683 + 9), (Y_6684 + t_6685), 68, 37, &dk_6688, 1);
        }
        if (ice_6679 > 0.3) {
            self.f_hl_618_0(68, 34, 4, &wh_6689, f64::NAN);
        }
        self.f_hl_618_0((X_6683 + 1), (Y_6684 + 2), 9, &c_6686, f64::NAN);
        self.f_hl_618_0((X_6683 + 2), (Y_6684 + 3), 7, &dk_6688, f64::NAN);
        self.f_hl_618_0(X_6683, (Y_6684 + 1), 11, &c_6686, f64::NAN);
        self.f_hl_618_0(X_6683, (Y_6684 - (if (t_6685 > 0) { 1 } else { 0 })), 3, &c1_6687, f64::NAN);
        self.f_hl_618_0((X_6683 + 3), Y_6684, 5, &(if (ice_6679 > 0.4) { wh_6689.clone() } else { dk_6688.clone() }), f64::NAN);
        self.f_hl_618_0((X_6683 + 8), (Y_6684 - (if (t_6685 < 0) { 1 } else { 0 })), 3, &c1_6687, f64::NAN);
        self.f_px_616_2((X_6683 + 5), Y_6684, &c1_6687, f64::NAN);
        if (ice_6679 > 0.6) {
            self.f_hl_618_0((X_6683 + 2), (Y_6684 - 1), 7, &wh_6689, f64::NAN);
            self.f_hl_618_0((X_6683 + 1), Y_6684, 9, &wh_6689, f64::NAN);
            self.f_hl_618_0((X_6683 - 1), (Y_6684 + 3), 13, &wh_6689, f64::NAN);
        }
    }

    fn f_pond_933(&self, G_6653: &R<S10>) {
        let l_g_RIM_6327 = self.g_RIM_6327.sl();
        let mut g_6654: Ta<f64> = <Ta<f64>>::u();
        let mut f_6655: Ta<u8> = <Ta<u8>>::u();
        let mut x_6656: i64 = 0;
        let mut y_6657: i64 = 0;
        let mut e_6658: i64 = 0;
        let mut i_6659: i64 = 0;
        let mut j_6660: i64 = 0;
        let mut th_6661: f64 = f64::NAN;
        let mut ice_6662: f64 = f64::NAN;
        let mut w_6663: f64 = f64::NAN;
        let mut tp_6664: i64 = 0;
        let mut sy_6665: i64 = 0;
        let mut sx_6666: i64 = 0;
        let mut q_6667: f64 = f64::NAN;
        let mut amp_6668: f64 = f64::NAN;
        let mut t_6669: f64 = f64::NAN;
        let mut c0_6670: Arr<f64> = <Arr<f64>>::u();
        let mut wc_6671: Arr<f64> = <Arr<f64>>::u();
        let mut ic_6672: Arr<f64> = <Arr<f64>>::u();
        let mut k_6673: f64 = f64::NAN;
        let mut rm_6674: Arr<f64> = <Arr<f64>>::u();
        let mut br_6675: f64 = f64::NAN;
        let mut dk_6676: Arr<f64> = <Arr<f64>>::u();
        let mut sp_6677: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9753: i64 = 0;
        let mut y_3_9755: i64 = 0;
        let mut y_4_9756: i64 = 0;
        let mut e_2_9757: i64 = 0;
        let mut e_4_9759: f64 = f64::NAN;
        let mut e_5_9760: f64 = f64::NAN;
        let mut i_3_9762: i64 = 0;
        let mut i_4_9763: i64 = 0;
        let mut i_5_9764: i64 = 0;
        let mut j_3_9767: i64 = 0;
        let mut j_4_9768: i64 = 0;
        let mut q_2_9770: f64 = f64::NAN;
        let mut q_4_9772: f64 = f64::NAN;
        let mut q_5_9773: f64 = f64::NAN;
        g_6654 = G_6653.g_.get();
        f_6655 = self.g_fb_5.clone();
        th_6661 = ((-g_6654.get(11)) * 0.42);
        ice_6662 = self.f_clamp_2_0(((g_6654.get(4) * 1.3) - 0.2), 0, 1);
        w_6663 = self.f_clamp_2_2(g_6654.get(10), 0.0, 1.2);
        amp_6668 = ((0.25 + (w_6663 * 2.0)) + (g_6654.get(1) * 0.6));
        t_6669 = self.g_ST_6279.r().wv_.get();
        c0_6670 = self.f_mix_4(&G_6653.s0_.get(), &G_6653.s1_.get(), 0.35);
        wc_6671 = self.f_mix_4(&c0_6670, &Arr::of(vec![60.0, 152.0, 208.0]), ((0.25 * (1.0 - G_6653.ni_.get())) * (1.0 - g_6654.get(6))));
        ic_6672 = self.f_mix_4(&self.f_O_928([224.0, 240.0, 255.0], 0.1, f64::NAN), &G_6653.s1_.get(), 0.2);
        k_6673 = ((0.42 + (w_6663 * 0.16)) + (g_6654.get(6) * 0.3));
        rm_6674 = self.f_O_928([255.0, 240.0, 220.0], 0.2, f64::NAN);
        br_6675 = (0.9 - (0.06 * G_6653.ni_.get()));
        dk_6676 = self.f_O_928([108.0, 140.0, 136.0], 0.15, f64::NAN);
        sp_6677 = self.f_mix_4(&G_6653.bm_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        x_6656 = 38;;
        'l1: while (x_6656 < 90) {
            l_g_RIM_6327.seti(x_6656, 0);;
            y_6657 = 4;;
            'l2: while (y_6657 < 18) {
                'c2: {
                    e_6658 = ((y_6657 * 128) + x_6656);;
                    if (self.g_POND_6320.r().get(e_6658) <= th_6661) {
                        if (l_g_RIM_6327.geti(x_6656) != 0) {
                            break 'l2;
                        }
                        break 'c2;
                    }
                    if !(l_g_RIM_6327.geti(x_6656) != 0) {
                        l_g_RIM_6327.seti(x_6656, y_6657);;
                        i_6659 = (((((y_6657 + 28) - 1) * 128) + x_6656) * 3);;
                        f_6655.set(i_6659, rm_6674.get(0));;
                        f_6655.set((i_6659 + 1), rm_6674.get(1));;
                        f_6655.set((i_6659 + 2), rm_6674.get(2));;
                    }
                    tp_6664 = (l_g_RIM_6327.geti(x_6656) + 28);;
                    i_3_9762 = ((((y_6657 + 28) * 128) + x_6656) * 3);;
                    j_6660 = ((y_6657 + 28) - tp_6664);;
                    sy_6665 = 2.max(i64f(m::round((((tp_6664 - 1) as f64) - ((j_6660 as f64) * 2.7)))));;
                    q_6667 = (m::sin(((((x_6656 as f64) * 0.5) + ((y_6657 as f64) * 2.1)) + (t_6669 * 1.7))) + (0.6 * m::sin(((((x_6656 as f64) * 0.23) - ((y_6657 as f64) * 3.3)) - (t_6669 * 1.1)))));;
                    sx_6666 = self.f_clamp_2_1(i64f(m::round(((x_6656 as f64) + ((q_6667 * amp_6668) * (0.35 + ((j_6660 as f64) * 0.13)))))), 24, (108 - 1));;
                    e_2_9757 = (((sy_6665 * 128) + sx_6666) * 3);;
                    {  let t0 = (self.f_lerp_3_2(f_6655.geti(e_2_9757), wc_6671.get(0), k_6673) * br_6675); self.g_PCOL_6328.set(0, t0); };
                    {  let t1 = (self.f_lerp_3_2(f_6655.geti((e_2_9757 + 1)), wc_6671.get(1), k_6673) * br_6675); self.g_PCOL_6328.set(1, t1); };
                    {  let t2 = (self.f_lerp_3_2(f_6655.geti((e_2_9757 + 2)), wc_6671.get(2), k_6673) * br_6675); self.g_PCOL_6328.set(2, t2); };
                    if (j_6660 == 0) {
                        {  let t3 = self.f_lerp_3_0(self.g_PCOL_6328.get(0), dk_6676.get(0), 0.6); self.g_PCOL_6328.set(0, t3); };
                        {  let t4 = self.f_lerp_3_0(self.g_PCOL_6328.get(1), dk_6676.get(1), 0.6); self.g_PCOL_6328.set(1, t4); };
                        {  let t5 = self.f_lerp_3_0(self.g_PCOL_6328.get(2), dk_6676.get(2), 0.6); self.g_PCOL_6328.set(2, t5); };
                    } else {
                        if ((q_6667 > (1.2 - (w_6663 * 0.35))) && (g_6654.get(6) < 0.6)) {
                            {  let t6 = self.f_lerp_3_0(self.g_PCOL_6328.get(0), sp_6677.get(0), 0.3); self.g_PCOL_6328.set(0, t6); };
                            {  let t7 = self.f_lerp_3_0(self.g_PCOL_6328.get(1), sp_6677.get(1), 0.3); self.g_PCOL_6328.set(1, t7); };
                            {  let t8 = self.f_lerp_3_0(self.g_PCOL_6328.get(2), sp_6677.get(2), 0.3); self.g_PCOL_6328.set(2, t8); };
                        }
                    }
                    if (ice_6662 > 0.0) {
                        q_2_9770 = self.f_clamp_2_0(((((ice_6662 * 2.2) - 1.0) + self.g_SLU_6322.r().get(((y_6657 * 128) + x_6656))) - (self.g_POND_6320.r().get(((y_6657 * 128) + x_6656)) * 0.6)), 0, 1);;
                        {  let t9 = self.f_lerp_3_0(self.g_PCOL_6328.get(0), ic_6672.get(0), q_2_9770); self.g_PCOL_6328.set(0, t9); };
                        {  let t10 = self.f_lerp_3_0(self.g_PCOL_6328.get(1), ic_6672.get(1), q_2_9770); self.g_PCOL_6328.set(1, t10); };
                        {  let t11 = self.f_lerp_3_0(self.g_PCOL_6328.get(2), ic_6672.get(2), q_2_9770); self.g_PCOL_6328.set(2, t11); };
                    }
                    f_6655.set(i_3_9762, self.g_PCOL_6328.get(0));;
                    f_6655.set((i_3_9762 + 1), self.g_PCOL_6328.get(1));;
                    f_6655.set((i_3_9762 + 2), self.g_PCOL_6328.get(2));;
                }
                y_6657 = y_6657 + 1;
            }
            x_6656 = x_6656 + 1;
        }
        q_4_9772 = (((self.f_clamp_2_0(((g_6654.get(0) * 1.6) - 0.3), 0, 1) * m::max(G_6653.du_.get(), (G_6653.ni_.get() * 0.8))) * (1.0 - ice_6662)) * (1.0 - g_6654.get(9)));;
        if (q_4_9772 > 0.03) {
            i_4_9763 = (if (G_6653.ni_.get() > 0.5) { 74 } else { 69 });;
            y_3_9755 = 36;;
            'l3: while (y_3_9755 < 42) {
                j_3_9767 = 0;;
                'l4: while (j_3_9767 < 3) {
                    e_4_9759 = m::sin((((t_6669 * 1.5) + ((y_3_9755 as f64) * 2.3)) + ((j_3_9767 as f64) * 2.1)));;
                    if (e_4_9759 > (-0.5)) {
                        self.f_gp_902_3(((((i_4_9763 - 3) as f64) + (e_4_9759 * 2.0)) + (((j_3_9767 - 1) * 2) as f64)), y_3_9755, 3, 1, &sp_6677, (q_4_9772 * 0.7));
                    }
                    j_3_9767 = j_3_9767 + 1;
                }
                y_3_9755 = y_3_9755 + 1;
            }
        }
        q_5_9773 = (self.f_clamp_2_0(((g_6654.get(1) * 1.3) + (g_6654.get(12) * 0.6)), 0, 1) * (1.0 - ice_6662));;
        if (q_5_9773 > 0.05) {
            i_5_9764 = 0;;
            'l5: while (i_5_9764 < 12) {
                'c5: {
                    e_5_9760 = ((self.g_TT_6276.get() * 1.1) + self.f_hsh_900_0(((i_5_9764 as f64) * 3.3)));;
                    j_4_9768 = i64f(m::floor(e_5_9760));;
                    e_5_9760 = (e_5_9760 - (j_4_9768 as f64));;
                    if (self.f_hsh_900_0(((i_5_9764 as f64) * 1.7)) > q_5_9773) {
                        break 'c5;
                    }
                    x_2_9753 = i64f(m::round((48.0 + (self.f_hsh_900_0((((i_5_9764 as f64) * 5.7) + ((j_4_9768 as f64) * 3.1))) * 30.0))));;
                    y_4_9756 = i64f(m::round((36.0 + (self.f_hsh_900_0((((i_5_9764 as f64) * 2.9) + ((j_4_9768 as f64) * 7.3))) * 5.0))));;
                    if (e_5_9760 < 0.3) {
                        self.f_px_616_0(x_2_9753, y_4_9756, [255.0, 255.0, 255.0], 0.85);
                    } else {
                        self.f_hl_618_0(((x_2_9753 - 1) - i64f(m::floor((e_5_9760 * 3.0)))), y_4_9756, 2, &sp_6677, (0.6 * (1.0 - e_5_9760)));
                        self.f_hl_618_0((((x_2_9753 + 1) + i64f(m::floor((e_5_9760 * 3.0)))) - 1), y_4_9756, 2, &sp_6677, (0.6 * (1.0 - e_5_9760)));
                        self.f_hl_618_0((x_2_9753 - 1), (y_4_9756 + 1), 3, &sp_6677, (0.45 * (1.0 - e_5_9760)));
                    }
                }
                i_5_9764 = i_5_9764 + 1;
            }
        }
        self.f_boat_934(&G_6653, ice_6662);
    }

    fn f_leafAt_942(&self, x_6770: f64, y_6771: f64, s_6772: f64, c_6773: &Arr<f64>) {
        if (s_6772 > 0.3) {
            self.f_gp_902_0(x_6770, y_6771, 3, 1, &c_6773, f64::NAN);
            self.f_gp_902_0((x_6770 + 1.0), (y_6771 - 1.0), 2, 1, &c_6773, f64::NAN);
        } else {
            if (s_6772 > (-0.3)) {
                self.f_gp_902_0(x_6770, y_6771, 2, 2, &c_6773, f64::NAN);
            } else {
                self.f_gp_902_0(x_6770, (y_6771 - 1.0), 1, 3, &c_6773, f64::NAN);
                self.f_gp_902_0((x_6770 + 1.0), y_6771, 1, 1, &c_6773, f64::NAN);
            }
        }
    }

    fn f_leavesOut_941(&self, G_6763: &R<S10>) {
        let mut i_6764: i64 = 0;
        let mut q_6765: f64 = f64::NAN;
        let mut x_6766: f64 = f64::NAN;
        let mut y_6767: f64 = f64::NAN;
        let mut g_6768: Ta<f64> = <Ta<f64>>::u();
        let mut n_6769: i64 = 0;
        g_6768 = G_6763.g_.get();
        n_6769 = (if (g_6768.get(10) > 0.4) { 16 } else { 3 });
        if (g_6768.get(4) > 0.5) {
            return;
        }
        i_6764 = 0;;
        'l1: while (i_6764 < n_6769) {
            'c1: {
                if ((i_6764 > 2) && (self.f_hsh_900_0(((i_6764 as f64) * 5.3)) > ((g_6768.get(10) - 0.35) * 1.9))) {
                    break 'c1;
                }
                q_6765 = ((self.g_TT_6276.get() * (if (g_6768.get(10) > 0.4) { (0.2 + (self.f_hsh_900_1(i_6764) * 0.12)) } else { 0.07 })) + self.f_hsh_900_1((i_6764 * 3)));;
                q_6765 = (q_6765 - (i64f(m::floor(q_6765)) as f64));;
                x_6766 = (if ((i_6764 < 3) && (g_6768.get(10) < 0.4)) { ((vg(&([44.0, 88.0, 74.0]), i_6764) - (q_6765 * 10.0)) + (m::sin((q_6765 * 16.0)) * 2.0)) } else { (106.0 - (q_6765 * 76.0)) });;
                y_6767 = (if ((i_6764 < 3) && (g_6768.get(10) < 0.4)) { (22.0 + (q_6765 * 15.0)) } else { (((5.0 + (self.f_hsh_900_1((i_6764 * 7)) * 18.0)) + (q_6765 * 9.0)) + (m::sin(((self.g_TT_6276.get() * 2.4) + ((i_6764 * 2) as f64))) * 3.0)) });;
                self.f_leafAt_942(x_6766, y_6767, m::sin(((self.g_TT_6276.get() * 4.0) + ((i_6764 as f64) * 1.7))), &self.f_mix_4(&self.f_O_928((if ((i_6764 % 2) != 0) { [252.0, 176.0, 80.0] } else { [236.0, 108.0, 80.0] }), 0.05, f64::NAN), &Arr::of(vec![224.0, 152.0, 88.0]), (0.4 * G_6763.ni_.get())));
            }
            i_6764 = i_6764 + 1;
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_kind_940(&self, i_6761: i64, r_6749: f64, s_6750: f64, e_6751: f64) -> i64 {
        let mut z_6762: f64 = f64::NAN;
        z_6762 = (self.f_hsh_900_0((((i_6761 as f64) * 9.1) + (i64f(m::floor(self.g_TT_6276.get())) as f64))) * (((r_6749 + s_6750) + e_6751) + 0.000001));
        return (if (z_6762 < s_6750) { 1 } else { (if (z_6762 < (s_6750 + e_6751)) { 2 } else { 0 }) });
    }

    fn f_rR_135_0(&self, a_1307: i64, b_1308: i64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * ((b_1308 - a_1307) as f64)));
    }

    fn f_rR_135_1(&self, a_1307: i64, b_1308: f64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * (b_1308 - (a_1307 as f64))));
    }

    fn f_px_616_3(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615(x_4082);;
        y_2_8669 = self.f_fl__615(y_4083);;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_falling_939(&self, G_6743: &R<S10>) {
        let mut g_6744: Ta<f64> = <Ta<f64>>::u();
        let mut P_6745: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_6746: i64 = 0;
        let mut p_6747: R<S14> = <R<S14>>::u();
        let mut w_6748: f64 = f64::NAN;
        let mut r_6749: f64 = f64::NAN;
        let mut s_6750: f64 = f64::NAN;
        let mut e_6751: f64 = f64::NAN;
        let mut n_6752: i64 = 0;
        let mut dn_6753: bool = false;
        let mut c_6754: Arr<f64> = <Arr<f64>>::u();
        let mut v_6755: f64 = f64::NAN;
        let mut sl_6756: f64 = f64::NAN;
        let mut k_6757: i64 = 0;
        let mut j_6758: i64 = 0;
        let mut ln_6759: i64 = 0;
        let mut k_2_9793: f64 = f64::NAN;
        g_6744 = G_6743.g_.get();
        P_6745 = self.g_ST_6279.r().pr_.get();
        w_6748 = g_6744.get(10);
        r_6749 = g_6744.get(1);
        s_6750 = g_6744.get(13);
        e_6751 = g_6744.get(12);
        n_6752 = i64f(m::round((((r_6749 * 66.0) + (s_6750 * 48.0)) + (e_6751 * 42.0))));
        dn_6753 = (g_6744.get(3) > 0.6);
        c_6754 = self.f_mix_4(&G_6743.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        sl_6756 = (w_6748 * 0.7);
        i_6746 = 0;;
        'l1: while (i_6746 < 90) {
            'c1: {
                p_6747 = P_6745.get(i_6746);;
                if !p_6747.on_.get() {
                    if ((i_6746 < n_6752) && (self.g_FIRST_6278.get() || (self.f_rU_134() < (self.g_DT_6277.get() * 2.0)))) {
                        p_6747.on_.set(true);;
                        {  let t0 = (self.f_kind_940(i_6746, r_6749, s_6750, e_6751) as f64); p_6747.k_.set(t0); };
                        if !self.g_FIRST_6278.get() {
                            {  let t1 = (1.0 - self.f_rR_135_0(0, 8)); p_6747.y_.set(t1); };
                            {  let t2 = self.f_rR_135_0(24, (108 + 14)); p_6747.x_.set(t2); };
                        }
                    } else {
                        break 'c1;
                    }
                }
                v_6755 = (if (p_6747.k_.get() == 1.0) { (5.0 + (p_6747.z_.get() * 5.0)) } else { (if (p_6747.k_.get() == 2.0) { (22.0 + (p_6747.z_.get() * 12.0)) } else { ((56.0 + (p_6747.z_.get() * 32.0)) + (26.0 * g_6744.get(3))) }) });;
                {  let t3 = p_6747.y_.get(); let t4 = (t3 + (v_6755 * self.g_DT_6277.get())); p_6747.y_.set(t4);  };
                {  let t5 = p_6747.x_.get(); let t6 = (t5 - (if (p_6747.k_.get() == 1.0) { (self.g_DT_6277.get() * ((w_6748 * 12.0) + (m::sin((self.g_TT_6276.get() + (i_6746 as f64))) * 1.4))) } else { ((v_6755 * self.g_DT_6277.get()) * sl_6756) })); p_6747.x_.set(t6);  };
                if (p_6747.y_.get() > (44.0 - (p_6747.z_.get() * 9.0))) {
                    {  let t7 = (1.0 - self.f_rR_135_0(0, 5)); p_6747.y_.set(t7); };
                    {  let t8 = self.f_rR_135_1(24, (108.0 + (34.0 * sl_6756))); p_6747.x_.set(t8); };
                    p_6747.on_.set((i_6746 < n_6752));;
                    {  let t9 = (self.f_kind_940(i_6746, r_6749, s_6750, e_6751) as f64); p_6747.k_.set(t9); };
                    if !p_6747.on_.get() {
                        break 'c1;
                    }
                }
                if (p_6747.x_.get() < 24.0) {
                    {  let t10 = p_6747.x_.get(); let t11 = (t10 + ((108 - 24) as f64)); p_6747.x_.set(t11);  };
                }
                if tr(p_6747.k_.get()) {
                    k_6757 = (if (p_6747.z_.get() > 0.5) { 2 } else { 1 });;
                    self.f_rect_617(p_6747.x_.get(), p_6747.y_.get(), (k_6757 as f64), (k_6757 as f64), &(if (p_6747.k_.get() == 2.0) { Arr::of(vec![212.0, 224.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
                    if (p_6747.k_.get() == 2.0) {
                        self.f_px_616_1((p_6747.x_.get() + 1.0), (p_6747.y_.get() - 1.0), [184.0, 204.0, 220.0], 0.7);
                    }
                } else {
                    ln_6759 = (if dn_6753 { 6 } else { (if (g_6744.get(8) > 0.5) { 5 } else { 3 }) });;
                    k_2_9793 = ((if (p_6747.z_.get() > 0.6) { 0.95 } else { 0.7 }) * (1.0 - (0.3 * self.f_clamp_2_2(g_6744.get(8), 0.0, 1.0))));;
                    j_6758 = 0;;
                    'l2: while (j_6758 < ln_6759) {
                        self.f_px_616_3((p_6747.x_.get() + ((j_6758 as f64) * sl_6756)), (p_6747.y_.get() - (j_6758 as f64)), &c_6754, (k_2_9793 * (1.0 - ((j_6758 as f64) / ((ln_6759 + 2) as f64)))));
                        j_6758 = j_6758 + 1;
                    }
                }
            }
            i_6746 = i_6746 + 1;
        }
    }

    fn f_hail_959(&self, G_6906: &R<S10>) {
        let mut g_6907: Ta<f64> = <Ta<f64>>::u();
        let mut H_6908: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_6909: i64 = 0;
        let mut z_6910: R<S14> = <R<S14>>::u();
        let mut q_6911: f64 = f64::NAN;
        let mut y_6912: f64 = f64::NAN;
        let mut w_6913: f64 = f64::NAN;
        let mut b_6914: f64 = f64::NAN;
        let mut i_2_9885: i64 = 0;
        let mut q_2_9887: f64 = f64::NAN;
        g_6907 = G_6906.g_.get();
        H_6908 = self.g_ST_6279.r().hh_.get();
        i_6909 = 0;;
        'l1: while (i_6909 < 26) {
            'c1: {
                z_6910 = H_6908.get(i_6909);;
                {  let t0 = z_6910.p_.get(); let t1 = (t0 + (self.g_DT_6277.get() * 0.95)); z_6910.p_.set(t1);  };
                if (z_6910.p_.get() >= 1.0) {
                    {  let t2 = z_6910.p_.get(); let t3 = (t2 - 1.0); z_6910.p_.set(t3);  };
                    {  let t4 = (self.f_hsh_900_0(((i_6909 as f64) * 4.1)) < (g_6907.get(2) * 1.05)); z_6910.on_.set(t4); };
                    {  let t5 = self.f_rR_135_0((24 + 3), (108 - 3)); z_6910.x_.set(t5); };
                }
                if !z_6910.on_.get() {
                    break 'c1;
                }
                q_6911 = z_6910.p_.get();;
                b_6914 = (if ((i_6909 % 3) != 0) { z_6910.y_.get() } else { 42.0 });;
                if (q_6911 < 0.45) {
                    y_6912 = (1.0 + ((((b_6914 - 1.0) * q_6911) * q_6911) / 0.2025));;
                } else {
                    q_2_9887 = ((q_6911 - 0.45) / 0.55);;
                    y_6912 = (b_6914 - (if (q_2_9887 < 0.6) { ((((13 * 4) as f64) * (q_2_9887 / 0.6)) * (1.0 - (q_2_9887 / 0.6))) } else { ((((4 * 4) as f64) * ((q_2_9887 - 0.6) / 0.4)) * (1.0 - ((q_2_9887 - 0.6) / 0.4))) }));;
                }
                w_6913 = (if (z_6910.p_.get() > 0.45) { (((z_6910.p_.get() - 0.45) * 8.0) * ((if ((i_6909 % 2) != 0) { 1 } else { (-1) }) as f64)) } else { 0.0 });;
                self.f_gp_902_0((z_6910.x_.get() + w_6913), y_6912, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                if ((i_6909 % 3) == 0) {
                    self.f_gp_902_0(((z_6910.x_.get() + w_6913) + 1.0), (y_6912 + 1.0), 1, 1, &Arr::of(vec![184.0, 208.0, 240.0]), f64::NAN);
                }
            }
            i_6909 = i_6909 + 1;
        }
        i_2_9885 = 0;;
        'l2: while (i_2_9885 < 40) {
            if (self.f_hsh_900_0(((i_2_9885 as f64) * 2.7)) < (g_6907.get(2) * 1.1)) {
                self.f_gp_902_0((27.0 + (self.f_hsh_900_0(((i_2_9885 as f64) * 6.1)) * 78.0)), (34.0 + (self.f_hsh_900_0(((i_2_9885 as f64) * 8.3)) * 9.0)), (if ((i_2_9885 % 3) != 0) { 1 } else { 2 }), 1, &Arr::of(vec![255.0, 255.0, 255.0]), 0.9);
            }
            i_2_9885 = i_2_9885 + 1;
        }
    }

    fn f_boughY_944(&self, u_6775: f64) -> f64 {
        return ((13.0 + (u_6775 * 4.0)) + (m::sin((u_6775 * 5.0)) * 1.6));
    }

    fn f_lb_903_2(&self, x0_6435: f64, y0_6436: f64, x1_6437: f64, y1_6438: f64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(i64f(m::round(m::max(m::abs((x1_6437 - x0_6435)), m::abs((y1_6438 - y0_6436))))));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round((x0_6435 + (((x1_6437 - x0_6435) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (i64f(m::round((y0_6436 + (((y1_6438 - y0_6436) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_near3_946(&self, x_6798: f64, y_6799: f64, k_6800: f64, a_6801: f64, c_6802: &Arr<f64>, h_6803: &Arr<f64>) {
        let mut x_2_9831: i64 = 0;
        let mut y_2_9832: i64 = 0;
        x_2_9831 = i64f(m::round(x_6798));;
        y_2_9832 = i64f(m::round(y_6799));;
        if (a_6801 > 0.45) {
            self.f_rect_617((x_2_9831 as f64), (y_2_9832 as f64), 4.0, 2.0, &c_6802, f64::NAN);
            self.f_rect_617(((x_2_9831 + 1) as f64), ((y_2_9832 - 1) as f64), 2.0, 1.0, &h_6803, f64::NAN);
        } else {
            if (a_6801 > (-0.3)) {
                self.f_rect_617((x_2_9831 as f64), ((y_2_9832 - 1) as f64), 3.0, 3.0, &c_6802, f64::NAN);
                self.f_px_616_2((x_2_9831 + (if (k_6800 == 1.0) { 3 } else { (-1) })), y_2_9832, &c_6802, f64::NAN);
                self.f_hl_618_0((x_2_9831 + (if tr(k_6800) { 1 } else { 0 })), (y_2_9832 - 1), 2, &h_6803, f64::NAN);
            } else {
                self.f_rect_617((x_2_9831 as f64), ((y_2_9832 - 1) as f64), 2.0, 4.0, &c_6802, f64::NAN);
                self.f_px_616_2((x_2_9831 + 2), y_2_9832, &c_6802, f64::NAN);
                self.f_hl_618_0(x_2_9831, (y_2_9832 - 1), 2, &h_6803, f64::NAN);
            }
        }
    }

    fn f_bough_945(&self, G_6776: &R<S10>) {
        let mut g_6777: Ta<f64> = <Ta<f64>>::u();
        let mut w_6778: f64 = f64::NAN;
        let mut k_6779: f64 = f64::NAN;
        let mut dy_6780: f64 = f64::NAN;
        let mut dx_6781: f64 = f64::NAN;
        let mut i_6782: i64 = 0;
        let mut u_6783: f64 = f64::NAN;
        let mut x_6784: f64 = f64::NAN;
        let mut y_6785: f64 = f64::NAN;
        let mut q_6786: f64 = f64::NAN;
        let mut c_6787: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6788: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6789: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6790: f64 = f64::NAN;
        let mut ic_6791: f64 = f64::NAN;
        let mut n_6792: i64 = 0;
        let mut dmp_6793: f64 = f64::NAN;
        let mut z_6794: [f64; 4] = <[f64; 4]>::u();
        let mut a_6795: f64 = f64::NAN;
        let mut L0_6796: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6797: i64 = 0;
        let mut i_2_9800: i64 = 0;
        let mut i_3_9801: i64 = 0;
        let mut i_4_9802: i64 = 0;
        let mut i_5_9803: i64 = 0;
        let mut u_3_9805: f64 = f64::NAN;
        let mut u_4_9806: f64 = f64::NAN;
        let mut u_5_9807: f64 = f64::NAN;
        let mut q_3_9809: f64 = f64::NAN;
        let mut q_4_9810: f64 = f64::NAN;
        let mut q_5_9811: f64 = f64::NAN;
        let mut q_6_9812: i64 = 0;
        let mut q_7_9813: f64 = f64::NAN;
        let mut x_3_9815: f64 = f64::NAN;
        let mut x_4_9816: f64 = f64::NAN;
        let mut x_5_9817: f64 = f64::NAN;
        let mut x_6_9818: f64 = f64::NAN;
        let mut y_3_9820: f64 = f64::NAN;
        let mut y_4_9821: f64 = f64::NAN;
        let mut y_5_9822: f64 = f64::NAN;
        let mut y_6_9823: f64 = f64::NAN;
        let mut a_3_9827: f64 = f64::NAN;
        let mut a_4_9828: f64 = f64::NAN;
        let mut a_5_9829: f64 = f64::NAN;
        g_6777 = G_6776.g_.get();
        w_6778 = g_6777.get(10);
        k_6779 = G_6776.gu_.get();
        dy_6780 = (((((m::sin((self.g_TT_6276.get() * 1.1)) * 0.5) + ((k_6779 * 5.0) * m::min(1.2, w_6778))) + (g_6777.get(4) * 1.6)) + (g_6777.get(5) * 1.2)) + (g_6777.get(3) * 1.5));
        dx_6781 = ((((-k_6779) * 6.0) * m::min(1.2, w_6778)) + (m::sin((self.g_TT_6276.get() * 0.7)) * 0.4));
        c_6787 = self.f_O_928([140.0, 96.0, 136.0], 0.0, 1.0);
        hi_6788 = self.f_mix_4(&c_6787, &G_6776.bm_.get(), 0.3);
        wh_6789 = self.f_O_928([255.0, 255.0, 255.0], 0.0, f64::NAN);
        sn_6790 = self.f_clamp_2_2(((g_6777.get(4) * 1.5) - 0.3), 0.0, 1.0);
        ic_6791 = self.f_clamp_2_2(((g_6777.get(5) * 1.4) - 0.3), 0.0, 1.0);
        n_6792 = 22;
        dmp_6793 = self.g_ST_6279.r().dump_.get();
        i_6782 = 0;;
        'l1: while (i_6782 <= n_6792) {
            u_6783 = ((i_6782 as f64) / (n_6792 as f64));;
            q_6786 = (u_6783 * u_6783);;
            x_6784 = (((105 - i_6782) as f64) + (dx_6781 * q_6786));;
            y_6785 = (self.f_boughY_944(u_6783) + (dy_6780 * q_6786));;
            wd_6797 = (if (i_6782 < 9) { 2 } else { 1 });;
            self.f_gp_902_0(x_6784, y_6785, 2, wd_6797, &c_6787, f64::NAN);
            if ((i_6782 % 3) != 0) {
                self.f_gp_902_0(x_6784, y_6785, 1, 1, &hi_6788, f64::NAN);
            }
            if ((i_6782 == 8) || (i_6782 == 15)) {
                self.f_lb_903_2(x_6784, y_6785, ((x_6784 - 5.0) + (dx_6781 * 0.3)), ((y_6785 - 5.0) + (dy_6780 * 0.2)), &c_6787, 1);
            }
            if ((i_6782 == 12) || (i_6782 == 19)) {
                self.f_lb_903_2(x_6784, y_6785, ((x_6784 - 4.0) + (dx_6781 * 0.3)), ((y_6785 + 5.0) + (dy_6780 * 0.3)), &c_6787, 1);
            }
            i_6782 = i_6782 + 1;
        }
        i_2_9800 = 0;;
        'l2: while (i_2_9800 < 20) {
            z_6794 = self.g_LF_6338.get(i_2_9800);;
            u_3_9805 = z_6794[0];;
            q_3_9809 = (u_3_9805 * u_3_9805);;
            x_3_9815 = ((((105.0 - (u_3_9805 * (n_6792 as f64))) + ((dx_6781 * q_3_9809) * 1.1)) + ((i_2_9800 % 3) as f64)) - 2.0);;
            y_3_9820 = ((self.f_boughY_944(u_3_9805) + (dy_6780 * q_3_9809)) + z_6794[1]);;
            a_6795 = (m::sin(((self.g_ST_6279.r().swp_.get() * 2.4) + ((i_2_9800 as f64) * 1.7))) * (0.3 + w_6778));;
            L0_6796 = self.f_mix_4(&self.f_O_928(self.g_TB_6419.getf(z_6794[3]), 0.0, 1.0), &Arr::of(vec![200.0, 96.0, 88.0]), (0.4 * G_6776.ni_.get()));;
            self.f_near3_946(x_3_9815, y_3_9820, z_6794[2], a_6795, &L0_6796, &(if (sn_6790 > 0.3) { self.f_mix_4(&L0_6796, &wh_6789, sn_6790) } else { self.f_mix_4(&L0_6796, &G_6776.bm_.get(), 0.25) }));
            i_2_9800 = i_2_9800 + 1;
        }
        if (sn_6790 > 0.02) {
            i_3_9801 = 0;;
            'l3: while (i_3_9801 <= n_6792) {
                'c3: {
                    u_4_9806 = ((i_3_9801 as f64) / (n_6792 as f64));;
                    q_4_9810 = (u_4_9806 * u_4_9806);;
                    a_3_9827 = (sn_6790 * (if (i_3_9801 > 11) { (1.0 - dmp_6793) } else { 1.0 }));;
                    if (self.f_hsh_900_0(((i_3_9801 as f64) * 2.3)) > (a_3_9827 * 1.3)) {
                        break 'c3;
                    }
                    x_4_9816 = (((105 - i_3_9801) as f64) + (dx_6781 * q_4_9810));;
                    y_4_9821 = (self.f_boughY_944(u_4_9806) + (dy_6780 * q_4_9810));;
                    self.f_gp_902_0(x_4_9816, (y_4_9821 - 1.0), 1, 1, &wh_6789, f64::NAN);
                    if (self.f_hsh_900_0(((i_3_9801 as f64) * 4.1)) < (a_3_9827 * 0.7)) {
                        self.f_gp_902_0(x_4_9816, (y_4_9821 - 2.0), 1, 1, &wh_6789, f64::NAN);
                    }
                }
                i_3_9801 = i_3_9801 + 1;
            }
        }
        if (ic_6791 > 0.02) {
            i_4_9802 = 2;;
            'l4: while (i_4_9802 <= n_6792) {
                u_5_9807 = ((i_4_9802 as f64) / (n_6792 as f64));;
                q_5_9811 = (u_5_9807 * u_5_9807);;
                x_5_9817 = (((105 - i_4_9802) as f64) + (dx_6781 * q_5_9811));;
                y_5_9822 = (self.f_boughY_944(u_5_9807) + (dy_6780 * q_5_9811));;
                self.f_gp_902_0((x_5_9817 - 1.0), y_5_9822, 2, 1, &Arr::of(vec![232.0, 246.0, 255.0]), (ic_6791 * 0.8));
                q_6_9812 = i64f(m::round(((1.0 + (self.f_hsh_900_1(i_4_9802) * 3.0)) * ic_6791)));;
                if (q_6_9812 > 0) {
                    self.f_gp_902_0(x_5_9817, (y_5_9822 + 1.0), 1, q_6_9812, &Arr::of(vec![216.0, 240.0, 255.0]), 0.9);
                    a_4_9828 = ((self.g_TT_6276.get() * 0.5) + self.f_hsh_900_1((i_4_9802 * 7)));;
                    a_4_9828 = (a_4_9828 - (i64f(m::floor(a_4_9828)) as f64));;
                    if (a_4_9828 > 0.5) {
                        self.f_gp_902_0(x_5_9817, (((y_5_9822 + 1.0) + (q_6_9812 as f64)) + (m::sq(((a_4_9828 - 0.5) * 2.0)) * 30.0)), 1, 2, &Arr::of(vec![232.0, 246.0, 255.0]), ic_6791);
                    }
                }
                i_4_9802 = (i_4_9802 + 3);;
            }
        }
        if (g_6777.get(1) > 0.15) {
            i_5_9803 = 0;;
            'l5: while (i_5_9803 < 3) {
                a_5_9829 = ((self.g_TT_6276.get() * (0.7 + ((i_5_9803 as f64) * 0.13))) + ((i_5_9803 as f64) * 0.4));;
                a_5_9829 = (a_5_9829 - (i64f(m::floor(a_5_9829)) as f64));;
                q_7_9813 = vg(&([1.0, 0.62, 0.35]), i_5_9803);;
                x_6_9818 = ((105.0 - (q_7_9813 * (n_6792 as f64))) + ((dx_6781 * q_7_9813) * q_7_9813));;
                y_6_9823 = (((self.f_boughY_944(q_7_9813) + ((dy_6780 * q_7_9813) * q_7_9813)) + 1.0) + (if (a_5_9829 > 0.4) { (m::sq(((a_5_9829 - 0.4) / 0.6)) * 32.0) } else { 0.0 }));;
                self.f_gp_902_0(x_6_9818, y_6_9823, 1, (if (a_5_9829 > 0.4) { 2 } else { 1 }), &Arr::of(vec![232.0, 246.0, 255.0]), 0.9);
                i_5_9803 = i_5_9803 + 1;
            }
        }
    }

    fn f_snowSlip_947(&self, G_6804: &R<S10>) {
        let mut st_6805: R<S6> = <R<S6>>::u();
        let mut sn_6806: f64 = f64::NAN;
        let mut p_6807: f64 = f64::NAN;
        let mut i_6808: i64 = 0;
        let mut q_6809: f64 = f64::NAN;
        let mut x_6810: f64 = f64::NAN;
        let mut y_6811: f64 = f64::NAN;
        let mut wh_6812: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6813: Arr<f64> = <Arr<f64>>::u();
        st_6805 = self.g_ST_6279.get();
        sn_6806 = G_6804.g_.r().get(4);
        wh_6812 = self.f_O_928([255.0, 255.0, 255.0], 0.0, f64::NAN);
        w2_6813 = self.f_O_928([208.0, 222.0, 248.0], 0.0, f64::NAN);
        {  let t0 = st_6805.dt_.get(); let t1 = (t0 + (self.g_DT_6277.get() * ((if (sn_6806 > 0.7) { 1 } else { 0 }) as f64))); st_6805.dt_.set(t1);  };
        if (st_6805.dt_.get() > 14.0) {
            st_6805.dt_.set(0.0);;
        }
        p_6807 = (st_6805.dt_.get() - 9.0);;
        {  let t2 = self.f_clamp_2_0((st_6805.dump_.get() + (if ((p_6807 > 0.0) && (p_6807 < 2.0)) { (self.g_DT_6277.get() * 1.6) } else { ((-self.g_DT_6277.get()) / 6.0) })), 0, 1); st_6805.dump_.set(t2); };
        if ((p_6807 <= 0.0) || (p_6807 > 2.6)) {
            return;
        }
        i_6808 = 0;;
        'l1: while (i_6808 < 26) {
            'c1: {
                q_6809 = (p_6807 - (self.f_hsh_900_0(((i_6808 as f64) * 1.9)) * 0.55));;
                if (q_6809 < 0.0) {
                    break 'c1;
                }
                x_6810 = ((93.0 - (self.f_hsh_900_0(((i_6808 as f64) * 3.1)) * 13.0)) + (((self.f_hsh_900_0(((i_6808 as f64) * 5.3)) - 0.5) * q_6809) * 7.0));;
                y_6811 = (16.0 + (((q_6809 * q_6809) * 13.0) * (0.6 + (self.f_hsh_900_0(((i_6808 as f64) * 2.7)) * 0.6))));;
                if (y_6811 > 45.0) {
                    break 'c1;
                }
                self.f_gp_902_0(x_6810, y_6811, (if ((self.f_hsh_900_1(i_6808) > 0.5) && (q_6809 < 1.0)) { 3 } else { 2 }), (if ((i_6808 % 3) != 0) { 2 } else { 1 }), &(if ((i_6808 % 4) != 0) { wh_6812.clone() } else { w2_6813.clone() }), self.f_clamp_2_2((2.0 - q_6809), 0.0, 1.0));
            }
            i_6808 = i_6808 + 1;
        }
    }

    fn f_outside_1011(&self, G_7252: &R<S10>) {
        let mut S_7253: R<S17> = <R<S17>>::u();
        S_7253 = self.g_MS_6300.get();
        self.g_clip_6.x0_.set(24.0);;
        self.g_clip_6.x1_.set(108.0);;
        self.g_clip_6.y0_.set(1.0);;
        self.g_clip_6.y1_.set(47.0);;
        self.f_sky_923(&G_7252);
        self.f_heavens_926(&G_7252);
        self.f_shoot_1012(&G_7252);
        self.f_town_929(&G_7252);
        self.f_tram_930(&G_7252);
        self.f_banks_938(&G_7252, 23, 2, 3);
        self.f_park_932(&G_7252);
        self.f_tree_936(&G_7252, &S_7253.d[7].get(), 71, 21, 77, 29, 2, &self.g_TC_6420, 0.45, 2);
        self.f_tree_936(&G_7252, &S_7253.d[5].get(), 19, 11, 32, 29, 3, &self.g_TA_6418, 0.25, 0);
        self.f_bandstand_935(&G_7252);
        self.f_lampposts_937(&G_7252);
        self.f_pond_933(&G_7252);
        self.f_banks_938(&G_7252, 31, 2, 5);
        self.f_tree_936(&G_7252, &S_7253.d[6].get(), 89, 1, 99, 26, 3, &self.g_TB_6419, 0.14, 1);
        self.f_leavesOut_941(&G_7252);
        self.f_falling_939(&G_7252);
        if (G_7252.g_.r().get(2) > 0.02) {
            self.f_hail_959(&G_7252);
        }
        self.f_bough_945(&G_7252);
        self.f_snowSlip_947(&G_7252);
    }

    fn f_sheets_953(&self, G_6843: &R<S10>) {
        let l_g_LINE_6343 = self.g_LINE_6343.sl();
        let mut g_6844: Ta<f64> = <Ta<f64>>::u();
        let mut a_6845: f64 = f64::NAN;
        let mut f_6846: Ta<u8> = <Ta<u8>>::u();
        let mut x_6847: i64 = 0;
        let mut y_6848: i64 = 0;
        let mut i_6849: i64 = 0;
        let mut j_6850: i64 = 0;
        let mut u_6851: f64 = f64::NAN;
        let mut q_6852: f64 = f64::NAN;
        let mut o_6853: i64 = 0;
        let mut s_6854: i64 = 0;
        let mut d_6855: f64 = f64::NAN;
        let mut i_2_9846: i64 = 0;
        let mut q_2_9850: f64 = f64::NAN;
        let mut s_2_9852: f64 = f64::NAN;
        let mut j_2_9854: i64 = 0;
        g_6844 = G_6843.g_.get();
        a_6845 = self.f_clamp_2_3((((g_6844.get(1) * 0.8) + (g_6844.get(3) * 0.9)) - 0.1), 0, 1.7);
        f_6846 = self.g_fb_5.clone();
        d_6855 = (g_6844.get(8) * 0.5);
        if (a_6845 < 0.05) {
            return;
        }
        y_6848 = 4;;
        'l1: while (y_6848 < 46) {
            o_6853 = ((y_6848 * 128) * 3);;
            i_6849 = (24 * 3);;
            'l2: while (i_6849 < (108 * 3)) {
                l_g_LINE_6343.seti(i_6849, f_6846.geti((o_6853 + i_6849)));;
                i_6849 = i_6849 + 1;
            }
            x_6847 = 24;;
            'l3: while (x_6847 < 108) {
                'c3: {
                    u_6851 = ((self.g_CLN_6344.get(x_6847) - (((y_6848 as f64) - ((x_6847 as f64) * d_6855)) * 0.17)) + (self.g_TT_6276.get() * (1.6 + (g_6844.get(3) * 0.6))));;
                    q_6852 = (m::sin(u_6851) + (0.5 * m::sin(((u_6851 * 2.3) + ((x_6847 as f64) * 0.21)))));;
                    s_6854 = (if (q_6852 > (1.05 - (a_6845 * 0.5))) { 1 } else { 0 });;
                    if !(s_6854 != 0) {
                        break 'c3;
                    }
                    j_6850 = (i64f(m::round((((q_6852 - 0.4) * a_6845) * 1.5))) * (if (self.g_CLN_6344.get(x_6847) > 3.0) { 1 } else { (-1) }));;
                    j_2_9854 = (self.f_clamp_2_1((x_6847 + j_6850), 24, (108 - 1)) * 3);;
                    i_2_9846 = (o_6853 + (x_6847 * 3));;
                    s_2_9852 = (1.0 + (0.12 * a_6845));;
                    q_2_9850 = (8.0 * a_6845);;
                    f_6846.set(i_2_9846, m::min(255.0, ((l_g_LINE_6343.get(j_2_9854) * s_2_9852) + q_2_9850)));;
                    f_6846.set((i_2_9846 + 1), m::min(255.0, ((l_g_LINE_6343.get((j_2_9854 + 1)) * s_2_9852) + q_2_9850)));;
                    f_6846.set((i_2_9846 + 2), m::min(255.0, ((l_g_LINE_6343.get((j_2_9854 + 2)) * s_2_9852) + (q_2_9850 * 1.3))));;
                }
                x_6847 = x_6847 + 1;
            }
            y_6848 = y_6848 + 1;
        }
    }

    fn f_spout_961(&self, G_6927: &R<S10>) {
        let mut i_6928: i64 = 0;
        let mut x_6929: f64 = f64::NAN;
        let mut y_6930: i64 = 0;
        let mut h_6931: f64 = f64::NAN;
        let mut q_6932: f64 = f64::NAN;
        let mut c_6933: Arr<f64> = <Arr<f64>>::u();
        c_6933 = self.f_mix_4(&G_6927.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (G_6927.g_.r().get(3) < 0.05) {
            return;
        }
        i_6928 = 0;;
        'l1: while (i_6928 < 6) {
            x_6929 = vg(&([31.0, 48.0, 60.0, 71.0, 82.0, 98.0]), i_6928);;
            h_6931 = (self.f_clamp_2_0((((G_6927.g_.r().get(3) * 1.8) - 0.2) - ((i_6928 as f64) * 0.12)), 0, 1) * 44.0);;
            y_6930 = 2;;
            'l2: while ((y_6930 as f64) < h_6931) {
                q_6932 = (m::sin(((((y_6930 as f64) * 0.4) - (self.g_TT_6276.get() * 9.0)) + ((i_6928 as f64) * 2.1))) + m::sin(((((y_6930 as f64) * 0.21) - (self.g_TT_6276.get() * 6.0)) + ((i_6928 * 5) as f64))));;
                if (q_6932 > (-0.3)) {
                    self.f_gp_902_3((x_6929 + (m::sin(((((y_6930 as f64) * 0.16) - (self.g_TT_6276.get() * 3.0)) + (i_6928 as f64))) * (0.4 + ((y_6930 as f64) * 0.03)))), y_6930, (if (q_6932 > 0.5) { 2 } else { 1 }), 1, &(if (q_6932 > 1.0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { c_6933.clone() }), 0.85);
                }
                y_6930 = y_6930 + 1;
            }
            i_6928 = i_6928 + 1;
        }
    }

    fn f_sprite_623_0(&self, rows_4136: &Arr<Sym>, pal_4137: &R<S29>, x_4138: i64, y_4139: i64, flip_4140: bool, a_4141: f64) {
        let mut j_4142: i64 = 0;
        let mut i_4143: i64 = 0;
        let mut w_4144: Sym = Sym(0);
        let mut n_4145: i64 = 0;
        let mut col_4146: Arr<f64> = <Arr<f64>>::u();
        j_4142 = 0;
        'l1: while (j_4142 < rows_4136.len()) {
            i_4143 = 0;
            w_4144 = rows_4136.get(j_4142);
            n_4145 = self.st.len(w_4144);
            'l2: while (i_4143 < n_4145) {
                col_4146 = pal_4137.dg(self.st.char_at(w_4144, ((if flip_4140 { ((n_4145 - 1) - i_4143) } else { i_4143 }) as f64)));
                if col_4146.clone().some() {
                    self.f_px_616_2((x_4138 + i_4143), (y_4139 + j_4142), &col_4146, a_4141);
                }
                i_4143 = i_4143 + 1;
            }
            j_4142 = j_4142 + 1;
        }
    }

    fn f_stuck_962(&self, G_6934: &R<S10>) {
        let mut a_6935: f64 = f64::NAN;
        let mut i_6936: i64 = 0;
        let mut u_6937: f64 = f64::NAN;
        let mut k_6938: i64 = 0;
        let mut x_6939: f64 = f64::NAN;
        let mut y_6940: f64 = f64::NAN;
        let mut c_6941: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9907: i64 = 0;
        let mut y_2_9909: i64 = 0;
        a_6935 = self.f_clamp_2_0(((G_6934.g_.r().get(10) * 1.4) - 0.5), 0, 1);
        if ((a_6935 < 0.1) || (G_6934.g_.r().get(4) > 0.4)) {
            return;
        }
        i_6936 = 0;;
        'l1: while (i_6936 < 5) {
            'c1: {
                if (self.f_hsh_900_0(((i_6936 as f64) * 8.3)) > a_6935) {
                    break 'c1;
                }
                u_6937 = ((self.g_TT_6276.get() * 0.13) + ((i_6936 as f64) * 0.21));;
                k_6938 = i64f(m::floor(u_6937));;
                u_6937 = (u_6937 - (k_6938 as f64));;
                x_6939 = (34.0 + (self.f_hsh_900_0((((i_6936 as f64) * 3.1) + ((k_6938 as f64) * 4.7))) * 56.0));;
                y_6940 = (12.0 + (self.f_hsh_900_0((((i_6936 as f64) * 5.9) + ((k_6938 as f64) * 2.3))) * 24.0));;
                c_6941 = self.f_mix_4(&self.f_O_928(self.g_TB_6419.get((i32i((i_6936 + k_6938)) & i32i(3))), 0.0, f64::NAN), &Arr::of(vec![224.0, 120.0, 88.0]), (0.45 * G_6934.ni_.get()));;
                if (u_6937 < 0.12) {
                    x_6939 = (x_6939 + ((0.12 - u_6937) * 280.0));;
                    y_6940 = (y_6940 - ((0.12 - u_6937) * 60.0));;
                    self.f_leafAt_942(x_6939, y_6940, m::sin(((self.g_TT_6276.get() * 9.0) + (i_6936 as f64))), &c_6941);
                } else {
                    if (u_6937 < 0.8) {
                        y_6940 = (y_6940 + ((u_6937 - 0.12) * 5.0));;
                        x_2_9907 = i64f(m::round((x_6939 + ((if ((G_6934.gu_.get() > 0.5) && (m::sin((self.g_TT_6276.get() * 9.0)) > 0.0)) { 1 } else { 0 }) as f64))));;
                        y_2_9909 = i64f(m::round(y_6940));;
                        self.f_sprite_623_0(&self.g_LEAF_6359, &{ let t0: Arr<f64> = c_6941.clone(); let t1: Arr<f64> = self.f_mix_4(&c_6941, &Arr::of(vec![255.0, 240.0, 192.0]), 0.4); R::new(S29 { d: [JC::new(t0), JC::new(t1)], x: Default::default() }) }, x_2_9907, (y_2_9909 - 2), ((i_6936 % 2) == 1), f64::NAN);
                    } else {
                        x_6939 = (x_6939 - ((u_6937 - 0.8) * 420.0));;
                        y_6940 = (y_6940 + (((m::sin((u_6937 * 40.0)) * 2.0) - ((u_6937 - 0.8) * 20.0)) + 3.0));;
                        self.f_leafAt_942(x_6939, y_6940, m::sin(((self.g_TT_6276.get() * 9.0) + (i_6936 as f64))), &c_6941);
                    }
                }
            }
            i_6936 = i_6936 + 1;
        }
    }

    fn f_mirror_963(&self, G_6942: &R<S10>) {
        let mut a_6943: f64 = f64::NAN;
        a_6943 = ((G_6942.ni_.get() * (0.5 + (0.5 * (1.0 - G_6942.g_.r().get(0))))) * (1.0 - G_6942.g_.r().get(6)));
        if (a_6943 < 0.05) {
            return;
        }
        self.f_lite_904_2(84, 38, 13, 10, ((a_6943 * G_6942.fire_.get()) * 0.22), 1, 0.5, 0.2);
        self.f_lite_904_2(46, 24, 10, 9, ((a_6943 * G_6942.la_.get()) * 0.25), 1, 0.7, 0.34);
    }

    fn f_drift_958(&self, G_6896: &R<S10>) {
        let mut g_6897: Ta<f64> = <Ta<f64>>::u();
        let mut x_6898: i64 = 0;
        let mut h_6899: i64 = 0;
        let mut w_6900: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6901: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6902: Arr<f64> = <Arr<f64>>::u();
        let mut b_6903: i64 = 0;
        let mut i_6904: f64 = f64::NAN;
        let mut q_6905: f64 = f64::NAN;
        let mut x_2_9878: i64 = 0;
        let mut i_2_9880: f64 = f64::NAN;
        let mut h_2_9883: f64 = f64::NAN;
        g_6897 = G_6896.g_.get();
        w_6900 = self.f_O_928([255.0, 255.0, 255.0], 0.0, f64::NAN);
        w2_6901 = self.f_O_928([200.0, 216.0, 248.0], 0.0, f64::NAN);
        wh_6902 = Arr::of(vec![255.0, 255.0, 255.0]);
        if (((g_6897.get(4) < 0.03) && (g_6897.get(5) < 0.03)) && (g_6897.get(2) < 0.03)) {
            return;
        }
        x_6898 = 24;;
        'l1: while (x_6898 < 108) {
            b_6903 = (if ((x_6898 < 40) || (x_6898 > 91)) { 46 } else { 44 });;
            i_6904 = (if (x_6898 < 40) { (((x_6898 - 32).abs() as f64) / 7.0) } else { (if (x_6898 > 91) { (((x_6898 - 99).abs() as f64) / 7.0) } else { (((x_6898 - 66).abs() as f64) / 25.0) }) });;
            i_2_9880 = (i_6904 * i_6904);;
            q_6905 = self.f_hsh_900_0(((i64f(m::floor(((x_6898 as f64) / 3.0))) as f64) * 1.3));;
            h_6899 = i64f(m::round(((g_6897.get(4) * ((2.2 + (i_2_9880 * 4.0)) + (m::sin(((x_6898 as f64) * 0.21)) * 0.8))) + (g_6897.get(5) * ((1.6 + (i_2_9880 * 2.4)) + (q_6905 * 1.4))))));;
            if (h_6899 > 0) {
                self.f_vl_619_0(x_6898, (b_6903 - h_6899), h_6899, &w_6900, f64::NAN);
                if (h_6899 > 2) {
                    self.f_vl_619_0(x_6898, ((b_6903 - h_6899) + 2), (h_6899 - 2), &w2_6901, 0.55);
                }
            }
            h_2_9883 = (g_6897.get(2) * ((0.8 + (i_2_9880 * 1.8)) + (self.f_hsh_900_0(((x_6898 as f64) * 1.7)) * 1.8)));;
            if (h_2_9883 > 1.0) {
                self.f_vl_619_0(x_6898, (b_6903 - i64f(m::floor(h_2_9883))), i64f(m::floor(h_2_9883)), &(if (self.f_hsh_900_0(((x_6898 as f64) * 3.1)) > 0.35) { wh_6902.clone() } else { w2_6901.clone() }), f64::NAN);
            }
            x_6898 = x_6898 + 1;
        }
        if (g_6897.get(4) > 0.1) {
            x_2_9878 = 27;;
            'l2: while (x_2_9878 < 105) {
                if (((x_2_9878 < 38) || (x_2_9878 > 92)) && (m::sin(((x_2_9878 as f64) * 0.7)) > (-0.6))) {
                    self.f_gp_902_2(x_2_9878, 15, 1, 1, &w_6900, self.f_clamp_2_2(((g_6897.get(4) * 2.0) - 0.5), 0.0, 1.0));
                }
                x_2_9878 = x_2_9878 + 1;
            }
        }
    }

    fn f_g0_956(&self, G_6884: &R<S10>, i_6885: i64) -> f64 {
        return G_6884.g_.r().get(i_6885);
    }

    fn f_mist_955(&self, G_6871: &R<S10>) {
        let mut a_6872: f64 = f64::NAN;
        let mut f_6873: Ta<u8> = <Ta<u8>>::u();
        let mut x_6874: i64 = 0;
        let mut y_6875: i64 = 0;
        let mut q_6876: f64 = f64::NAN;
        let mut i_6877: i64 = 0;
        let mut c_6878: Arr<f64> = <Arr<f64>>::u();
        let mut v_6879: f64 = f64::NAN;
        let mut TR_6880: Ta<f32> = <Ta<f32>>::u();
        let mut z_6881: f64 = f64::NAN;
        let mut hd_6882: f64 = f64::NAN;
        let mut k_6883: i64 = 0;
        let mut i_2_9863: i64 = 0;
        let mut i_3_9864: i64 = 0;
        let mut x_3_9868: i64 = 0;
        let mut q_2_9871: f64 = f64::NAN;
        a_6872 = self.f_clamp_2_0(((((self.f_g0_956(&G_6871, 6) * 0.95) + (self.f_g0_956(&G_6871, 5) * 0.55)) + (self.f_g0_956(&G_6871, 1) * 0.28)) + (self.f_g0_956(&G_6871, 4) * 0.2)), 0, 1);
        f_6873 = self.g_fb_5.clone();
        c_6878 = self.f_mix_4(&G_6871.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 - (0.2 * G_6871.ni_.get())));
        TR_6880 = self.g_ST_6279.r().trk_.get();
        if (a_6872 < 0.05) {
            return;
        }
        i_6877 = 0;;
        'l1: while (i_6877 < 84) {
            TR_6880.seti(i_6877, (-9));;
            i_6877 = i_6877 + 1;
        }
        i_2_9863 = 0;;
        'l2: while (i_2_9863 < 9) {
            'c2: {
                z_6881 = ((self.g_TT_6276.get() * (0.045 + (self.f_hsh_900_1(i_2_9863) * 0.02))) + self.f_hsh_900_0(((i_2_9863 as f64) * 3.9)));;
                k_6883 = i64f(m::floor(z_6881));;
                z_6881 = (z_6881 - (k_6883 as f64));;
                x_6874 = i64f(m::floor((3.0 + (self.f_hsh_900_0((((i_2_9863 as f64) * 2.1) + ((k_6883 as f64) * 3.7))) * 78.0))));;
                hd_6882 = (if (z_6881 < 0.62) { (14.0 + (34.0 * self.f_smooth01_150(z_6881, 0.0, 0.62))) } else { 48.0 });;
                v_6879 = self.f_clamp_2_0(((1.0 - z_6881) * 4.0), 0, 1);;
                if (v_6879 <= 0.0) {
                    break 'c2;
                }
                TR_6880.set(x_6874, hd_6882);;
                TR_6880.set((x_6874 + 1), (hd_6882 - 3.0));;
                if (z_6881 < 0.62) {
                    self.f_gp_902_1((x_6874 + 24), (hd_6882 - 1.0), 1, 2, &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
                }
                if (z_6881 >= 0.62) {
                    TR_6880.set(x_6874, (48.0 - ((1.0 - v_6879) * 40.0)));;
                    TR_6880.set((x_6874 + 1), (TR_6880.get(x_6874) - 4.0));;
                }
            }
            i_2_9863 = i_2_9863 + 1;
        }
        y_6875 = 4;;
        'l3: while (y_6875 < 46) {
            x_3_9868 = 24;;
            'l4: while (x_3_9868 < 108) {
                'c4: {
                    q_6876 = ((((self.g_MIST_6346.r().get(((y_6875 * 128) + x_3_9868)) - 0.62) + (a_6872 * 0.62)) * 1.5) * a_6872);;
                    if (q_6876 <= 0.03) {
                        break 'c4;
                    }
                    if (q_6876 > 0.72) {
                        q_6876 = 0.72;;
                    }
                    if ((y_6875 > 13) && ((y_6875 as f64) < TR_6880.get((x_3_9868 - 24)))) {
                        q_6876 = (q_6876 * 0.15);;
                    }
                    q_2_9871 = ((i64f(m::round((q_6876 * 12.0))) as f64) / 12.0);;
                    i_3_9864 = (((y_6875 * 128) + x_3_9868) * 3);;
                    { let t0 = i_3_9864; let t1 = f_6873.geti(t0); let t2 = ((t1 as f64) + ((c_6878.get(0) - (f_6873.geti(i_3_9864) as f64)) * q_2_9871)); f_6873.set(t0, t2);  };
                    { let t3 = (i_3_9864 + 1); let t4 = f_6873.geti(t3); let t5 = ((t4 as f64) + ((c_6878.get(1) - (f_6873.geti((i_3_9864 + 1)) as f64)) * q_2_9871)); f_6873.set(t3, t5);  };
                    { let t6 = (i_3_9864 + 2); let t7 = f_6873.geti(t6); let t8 = ((t7 as f64) + ((c_6878.get(2) - (f_6873.geti((i_3_9864 + 2)) as f64)) * q_2_9871)); f_6873.set(t6, t8);  };
                }
                x_3_9868 = x_3_9868 + 1;
            }
            y_6875 = y_6875 + 1;
        }
    }

    fn f_lerp_3_3(&self, a_321: f64, b_322: i64, t_323: f64) -> f64 {
        return (a_321 + (((b_322 as f64) - a_321) * t_323));
    }

    fn f_drops_954(&self, G_6856: &R<S10>) {
        let mut g_6857: Ta<f64> = <Ta<f64>>::u();
        let mut a_6858: f64 = f64::NAN;
        let mut i_6859: i64 = 0;
        let mut u_6860: f64 = f64::NAN;
        let mut k_6861: i64 = 0;
        let mut x_6862: f64 = f64::NAN;
        let mut y_6863: f64 = f64::NAN;
        let mut q_6864: f64 = f64::NAN;
        let mut j_6865: f64 = f64::NAN;
        let mut n_6866: i64 = 0;
        let mut sl_6867: f64 = f64::NAN;
        let mut c_6868: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6869: Arr<f64> = <Arr<f64>>::u();
        let mut v_6870: f64 = f64::NAN;
        g_6857 = G_6856.g_.get();
        a_6858 = self.f_clamp_2_0((((g_6857.get(1) * 1.5) + (g_6857.get(12) * 0.4)) + (g_6857.get(6) * 0.2)), 0, 1);
        n_6866 = 24;
        sl_6867 = (self.f_clamp_2_0((g_6857.get(10) - 0.45), 0, 1) * 1.1);
        c_6868 = self.f_mix_4(&G_6856.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        dk_6869 = self.f_mix_4(&G_6856.s0_.get(), &Arr::of(vec![32.0, 48.0, 80.0]), 0.3);
        if (a_6858 < 0.03) {
            return;
        }
        i_6859 = 0;;
        'l1: while (i_6859 < n_6866) {
            'c1: {
                if (self.f_hsh_900_0(((i_6859 as f64) * 6.7)) > a_6858) {
                    break 'c1;
                }
                u_6860 = (((self.g_TT_6276.get() * (0.06 + (self.f_hsh_900_1(i_6859) * 0.06))) * ((1.0 + g_6857.get(3)) + g_6857.get(8))) + self.f_hsh_900_0(((i_6859 as f64) * 4.4)));;
                k_6861 = i64f(m::floor(u_6860));;
                u_6860 = (u_6860 - (k_6861 as f64));;
                q_6864 = (if (u_6860 < 0.35) { 0.0 } else { (if (u_6860 < 0.55) { (self.f_smooth01_150(u_6860, 0.35, 0.55) * 0.3) } else { (if (u_6860 < 0.7) { 0.3 } else { (0.3 + (0.7 * self.f_smooth01_150(u_6860, 0.7, 1.0))) }) }) });;
                v_6870 = (5.0 + (self.f_hsh_900_0((((i_6859 as f64) * 9.3) + ((k_6861 as f64) * 1.3))) * 20.0));;
                y_6863 = self.f_lerp_3_3(v_6870, 45, q_6864);;
                x_6862 = ((27.0 + (self.f_hsh_900_0((((i_6859 as f64) * 2.3) + ((k_6861 as f64) * 7.7))) * 82.0)) - ((y_6863 - v_6870) * sl_6867));;
                j_6865 = m::min(9.0, (y_6863 - v_6870));;
                'l2: while (j_6865 > 1.0) {
                    self.f_px_616_3((x_6862 + (j_6865 * sl_6867)), (y_6863 - j_6865), &c_6868, (0.5 * (1.0 - (j_6865 / 11.0))));
                    j_6865 = j_6865 - 1.0;
                }
                self.f_gp_902_0(x_6862, (y_6863 - 1.0), 1, 2, &c_6868, self.f_clamp_2_2((u_6860 * 9.0), 0.0, 1.0));
                self.f_gp_902_0((x_6862 + 1.0), y_6863, 1, 1, &dk_6869, (0.45 * self.f_clamp_2_0((u_6860 * 9.0), 0, 1)));
            }
            i_6859 = i_6859 + 1;
        }
    }

    fn f_gp_902_4(&self, x_6429: i64, y_6430: f64, w_6431: i64, h_6432: f64, c_6433: &Arr<f64>, a_6434: f64) {
        self.f_rect_617((x_6429 as f64), (i64f(m::round(y_6430)) as f64), (w_6431 as f64), h_6432, &c_6433, a_6434);
    }

    fn f_clumps_960(&self, G_6915: &R<S10>) {
        let mut g_6916: Ta<f64> = <Ta<f64>>::u();
        let mut a_6917: f64 = f64::NAN;
        let mut i_6918: i64 = 0;
        let mut u_6919: f64 = f64::NAN;
        let mut k_6920: i64 = 0;
        let mut x_6921: i64 = 0;
        let mut y_6922: f64 = f64::NAN;
        let mut q_6923: f64 = f64::NAN;
        let mut c_6924: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6925: Arr<f64> = <Arr<f64>>::u();
        let mut w_6926: i64 = 0;
        let mut k_2_9893: f64 = f64::NAN;
        let mut y_2_9896: i64 = 0;
        let mut q_2_9898: f64 = f64::NAN;
        g_6916 = G_6915.g_.get();
        a_6917 = (g_6916.get(12) * self.f_clamp_2_0((g_6916.get(5) * 2.0), 0, 1));
        c_6924 = self.f_O_928([255.0, 255.0, 255.0], 0.0, f64::NAN);
        c2_6925 = self.f_O_928([180.0, 200.0, 228.0], 0.0, f64::NAN);
        if (a_6917 < 0.05) {
            return;
        }
        i_6918 = 0;;
        'l1: while (i_6918 < 18) {
            'c1: {
                if (self.f_hsh_900_0(((i_6918 as f64) * 3.9)) > (a_6917 * 1.1)) {
                    break 'c1;
                }
                u_6919 = ((self.g_TT_6276.get() * (0.07 + (self.f_hsh_900_0(((i_6918 as f64) * 1.1)) * 0.05))) + self.f_hsh_900_0(((i_6918 as f64) * 5.1)));;
                k_6920 = i64f(m::floor(u_6919));;
                u_6919 = (u_6919 - (k_6920 as f64));;
                x_6921 = i64f(m::round((28.0 + (self.f_hsh_900_0((((i_6918 as f64) * 7.7) + ((k_6920 as f64) * 2.9))) * 74.0))));;
                y_6922 = (5.0 + (self.f_hsh_900_0((((i_6918 as f64) * 2.2) + ((k_6920 as f64) * 5.5))) * 22.0));;
                q_6923 = (u_6919 * 5.0);;
                q_2_9898 = (((i64f(m::floor(q_6923)) as f64) + self.f_smooth01_150((q_6923 - (i64f(m::floor(q_6923)) as f64)), 0.3, 0.9)) / 5.0);;
                w_6926 = (3 + (i_6918 % 3));;
                if (u_6919 < 0.03) {
                    self.f_gp_902_1((x_6921 - 1), (y_6922 - 1.0), (w_6926 + 2), 1, &c_6924, 0.7);
                    self.f_gp_902_1((x_6921 + 1), (y_6922 - 2.0), 1, 5, &c_6924, 0.7);
                }
                k_2_9893 = y_6922;;
                y_2_9896 = i64f(m::round(self.f_lerp_3_3(y_6922, 45, q_2_9898)));;
                if (((y_2_9896 as f64) - k_2_9893) > 3.0) {
                    self.f_gp_902_4((x_6921 + 1), k_2_9893, 1, (((y_2_9896 as f64) - k_2_9893) - 1.0), &c_6924, 0.22);
                }
                self.f_rect_617((x_6921 as f64), ((y_2_9896 - 1) as f64), (w_6926 as f64), 2.0, &c_6924, f64::NAN);
                self.f_hl_618_0((x_6921 + (i_6918 % 2)), (y_2_9896 - 2), (w_6926 - 1), &c_6924, f64::NAN);
                self.f_hl_618_0(x_6921, (y_2_9896 + 1), w_6926, &c2_6925, f64::NAN);
                if ((i_6918 % 2) != 0) {
                    self.f_px_616_2((x_6921 + 1), (y_2_9896 + 2), &c2_6925, f64::NAN);
                }
            }
            i_6918 = i_6918 + 1;
        }
    }

    fn f_ferns_957(&self, G_6886: &R<S10>) {
        let mut lv_6887: f64 = f64::NAN;
        let mut f_6888: Ta<u8> = <Ta<u8>>::u();
        let mut x_6889: i64 = 0;
        let mut y_6890: i64 = 0;
        let mut o_6891: f64 = f64::NAN;
        let mut i_6892: i64 = 0;
        let mut c_6893: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6894: Arr<f64> = <Arr<f64>>::u();
        let mut q_6895: f64 = f64::NAN;
        let mut o_2_9874: Arr<f64> = <Arr<f64>>::u();
        lv_6887 = G_6886.frost_.get();
        f_6888 = self.g_fb_5.clone();
        if (lv_6887 < 0.02) {
            return;
        }
        c_6893 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &G_6886.s1_.get(), (0.1 * G_6886.ni_.get()));;
        c2_6894 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![228.0, 240.0, 255.0]), &Arr::of(vec![244.0, 228.0, 252.0]), G_6886.du_.get()), &Arr::of(vec![200.0, 220.0, 255.0]), G_6886.ni_.get());;
        if (G_6886.fire_.get() > 0.1) {
            c_6893 = self.f_mix_4(&c_6893, &Arr::of(vec![255.0, 228.0, 196.0]), (0.12 * (G_6886.ni_.get() + G_6886.du_.get())));;
        }
        y_6890 = 3;;
        'l1: while (y_6890 < 46) {
            x_6889 = 24;;
            'l2: while (x_6889 < 108) {
                'c2: {
                    o_6891 = self.g_FERN_6347.r().get(((y_6890 * 128) + x_6889));;
                    if (!tr(o_6891) || (o_6891 > lv_6887)) {
                        break 'c2;
                    }
                    i_6892 = (((y_6890 * 128) + x_6889) * 3);;
                    q_6895 = (if ((lv_6887 - o_6891) < 0.05) { 0.95 } else { 0.78 });;
                    o_2_9874 = (if ((lv_6887 - o_6891) < 0.1) { c_6893.clone() } else { c2_6894.clone() });;
                    { let t0 = i_6892; let t1 = f_6888.geti(t0); let t2 = ((t1 as f64) + ((o_2_9874.get(0) - (f_6888.geti(i_6892) as f64)) * q_6895)); f_6888.set(t0, t2);  };
                    { let t3 = (i_6892 + 1); let t4 = f_6888.geti(t3); let t5 = ((t4 as f64) + ((o_2_9874.get(1) - (f_6888.geti((i_6892 + 1)) as f64)) * q_6895)); f_6888.set(t3, t5);  };
                    { let t6 = (i_6892 + 2); let t7 = f_6888.geti(t6); let t8 = ((t7 as f64) + ((o_2_9874.get(2) - (f_6888.geti((i_6892 + 2)) as f64)) * q_6895)); f_6888.set(t6, t8);  };
                }
                x_6889 = x_6889 + 1;
            }
            y_6890 = y_6890 + 1;
        }
    }

    fn f_onGlass_1013(&self, G_7261: &R<S10>) {
        self.f_sheets_953(&G_7261);
        self.f_spout_961(&G_7261);
        self.f_stuck_962(&G_7261);
        self.f_mirror_963(&G_7261);
        self.f_drift_958(&G_7261);
        self.f_mist_955(&G_7261);
        self.f_drops_954(&G_7261);
        self.f_clumps_960(&G_7261);
        self.f_ferns_957(&G_7261);
    }

    fn f_hyp_901_1(&self, a_6427: f64, b_6428: f64) -> f64 {
        return m::sqrt(((a_6427 * a_6427) + (b_6428 * b_6428)));
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_lights_971_0(&self, x_6987: i64, y_6988: f64) -> [f64; 4] {
        let mut q_6989: f64 = f64::NAN;
        let mut a_6990: f64 = f64::NAN;
        let mut b_6991: f64 = f64::NAN;
        let mut f_6992: f64 = f64::NAN;
        q_6989 = self.f_clamp_2_4((1.12 - (self.f_hyp_901_1((((x_6987 - 66) as f64) * 0.56), ((y_6988 - 44.0) * 0.9)) / 62.0)), 0.35, 1);
        a_6990 = m::pow(self.f_clamp_2_0((1.08 - (self.f_hyp_901_1((((x_6987 - 10) as f64) * 0.8), (((y_6988 - 26.0) - 5.0) * 1.0)) / 34.0)), 0, 1), 1.4);
        b_6991 = m::pow(self.f_clamp_2_0((1.08 - (self.f_hyp_901_1((((x_6987 - 118) as f64) * 0.8), (((y_6988 - 25.0) - 6.0) * 1.0)) / 36.0)), 0, 1), 1.4);
        f_6992 = self.f_lerp_3_0(0.12, m::pow(self.f_clamp_2_0((1.05 - (self.f_hyp_901_1((((x_6987 - 121) as f64) * 0.6), ((y_6988 - 50.0) * 1.05)) / 38.0)), 0, 1), 1.2), self.f_smooth01_150(y_6988, 24.0, 42.0));
        return [q_6989, a_6990, f_6992, b_6991];
    }

    fn f_capture_970(&self, fn_6980: u16) -> R<S30> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6981: Ta<u8> = <Ta<u8>>::u();
        let mut R_6982: R<S30> = <R<S30>>::u();
        let mut x_6983: i64 = 0;
        let mut y_6984: i64 = 0;
        let mut i_6985: i64 = 0;
        let mut j_6986: i64 = 0;
        let mut i_2_9937: [f64; 4] = <[f64; 4]>::u();
        sv_6981 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        R_6982 = R::new(S30 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), w_: JC::new(Arr::<f64>::of(vec![])), a_: JC::new(Arr::<f64>::of(vec![])), b_: JC::new(Arr::<f64>::of(vec![])), f_: JC::new(Arr::<f64>::of(vec![])) });
        self.f_noClip_19();
        i_6985 = 0;;
        'l1: while (i_6985 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6985, 1);;
            l_g_fb_5.seti((i_6985 + 1), 2);;
            l_g_fb_5.seti((i_6985 + 2), 3);;
            i_6985 = (i_6985 + 3);;
        }
        self.call2(fn_6980);
        y_6984 = 0;;
        'l2: while (y_6984 < 64) {
            x_6983 = 0;;
            'l3: while (x_6983 < 128) {
                'c3: {
                    j_6986 = (((y_6984 * 128) + x_6983) * 3);;
                    if (((l_g_fb_5.geti(j_6986) == 1) && (l_g_fb_5.geti((j_6986 + 1)) == 2)) && (l_g_fb_5.geti((j_6986 + 2)) == 3)) {
                        break 'c3;
                    }
                    let _ = R_6982.p_.r().push((j_6986 as f64));
                    let _ = { let t0 = R_6982.c_.get(); t0.push((l_g_fb_5.geti(j_6986) as f64)); t0.push((l_g_fb_5.geti((j_6986 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_6986 + 2)) as f64)); t0.len() };
                    i_2_9937 = self.f_lights_971_0(x_6983, (y_6984 as f64));;
                    let _ = R_6982.w_.r().push(i_2_9937[0]);
                    let _ = R_6982.a_.r().push(i_2_9937[1]);
                    let _ = R_6982.f_.r().push(i_2_9937[2]);
                    let _ = R_6982.b_.r().push(i_2_9937[3]);
                }
                x_6983 = x_6983 + 1;
            }
            y_6984 = y_6984 + 1;
        }
        self.g_fb_5.put(&sv_6981, f64::NAN);
        R_6982.c_.set(R_6982.c_.r().conv::<f32>());;
        R_6982.w_.set(R_6982.w_.r().conv::<f32>());;
        R_6982.a_.set(R_6982.a_.r().conv::<f32>());;
        R_6982.f_.set(R_6982.f_.r().conv::<f32>());;
        R_6982.b_.set(R_6982.b_.r().conv::<f32>());;
        R_6982.p_.set(R_6982.p_.r().conv::<i32>());;
        return R_6982.clone();
    }

    fn f_toneBlit_972(&self, R_6993: &R<S30>, G_6994: &R<S10>) {
        let mut f_6995: Ta<u8> = <Ta<u8>>::u();
        let mut n_6996: i64 = 0;
        let mut i_6997: i64 = 0;
        let mut j_6998: f64 = f64::NAN;
        let mut k_6999: i64 = 0;
        let mut l_7000: f64 = f64::NAN;
        let mut q_7001: f64 = f64::NAN;
        let mut u_7002: f64 = f64::NAN;
        let mut lr_7003: Arr<f64> = <Arr<f64>>::u();
        let mut r_7004: f64 = f64::NAN;
        let mut g_7005: f64 = f64::NAN;
        let mut b_7006: f64 = f64::NAN;
        let mut P_7007: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7008: Arr<f64> = <Arr<f64>>::u();
        let mut A_7009: Arr<f64> = <Arr<f64>>::u();
        let mut B_7010: Arr<f64> = <Arr<f64>>::u();
        let mut D_7011: Arr<f64> = <Arr<f64>>::u();
        let mut E_7012: Arr<f64> = <Arr<f64>>::u();
        let mut w1_7013: f64 = f64::NAN;
        let mut w2_7014: f64 = f64::NAN;
        let mut fi_7015: f64 = f64::NAN;
        f_6995 = self.g_fb_5.clone();
        n_6996 = R_6993.p_.r().len();
        lr_7003 = G_6994.lr_.get();
        r_7004 = ((lr_7003.get(0) / 200.0) + (G_6994.fl_.get() * 0.2));
        g_7005 = ((lr_7003.get(1) / 200.0) + (G_6994.fl_.get() * 0.18));
        b_7006 = ((lr_7003.get(2) / 200.0) + (G_6994.fl_.get() * 0.24));
        P_7007 = R_6993.p_.get();
        Q_7008 = R_6993.c_.get();
        A_7009 = R_6993.w_.get();
        B_7010 = R_6993.a_.get();
        D_7011 = R_6993.f_.get();
        E_7012 = R_6993.b_.get();
        w1_7013 = G_6994.la_.get();
        w2_7014 = G_6994.lb_.get();
        fi_7015 = G_6994.fire_.get();
        i_6997 = 0;; k_6999 = 0;;
        'l1: while (i_6997 < n_6996) {
            j_6998 = P_7007.get(i_6997);;
            l_7000 = (0.68 + (0.36 * A_7009.get(i_6997)));;
            q_7001 = ((B_7010.get(i_6997) * w1_7013) + (E_7012.get(i_6997) * w2_7014));;
            u_7002 = (D_7011.get(i_6997) * fi_7015);;
            f_6995.setf(j_6998, m::min(255.0, (Q_7008.get(k_6999) * (((r_7004 * l_7000) + (1.05 * q_7001)) + (1.0 * u_7002)))));;
            f_6995.setf((j_6998 + 1.0), m::min(255.0, (Q_7008.get((k_6999 + 1)) * (((g_7005 * l_7000) + (0.74 * q_7001)) + (0.46 * u_7002)))));;
            f_6995.setf((j_6998 + 2.0), m::min(255.0, (Q_7008.get((k_6999 + 2)) * (((b_7006 * l_7000) + (0.36 * q_7001)) + (0.18 * u_7002)))));;
            i_6997 = i_6997 + 1; k_6999 = (k_6999 + 3);;
        }
    }

    fn f_catWant_993(&self, G_7153: &R<S10>) -> Sym {
        let mut st_7154: R<S6> = <R<S6>>::u();
        let mut L_7155: Arr<Sym> = <Arr<Sym>>::u();
        let mut LT__7156: Arr<f64> = <Arr<f64>>::u();
        st_7154 = self.g_ST_6279.get();
        L_7155 = self.g_CATN_6403.dg(G_7153.pg_.get());
        LT__7156 = self.g_CATT_6404.dg(G_7153.pg_.get());
        if (st_7154.cp_.get() != G_7153.pg_.get()) {
            st_7154.cp_.set(G_7153.pg_.get());;
            st_7154.ci_.set(0.0);;
            st_7154.ct_.set(0.0);;
        }
        {  let t0 = st_7154.ct_.get(); let t1 = (t0 + self.g_DT_6277.get()); st_7154.ct_.set(t1);  };
        if (st_7154.ct_.get() > (LT__7156.getf(st_7154.ci_.get()) + 1.6)) {
            st_7154.ct_.set(0.0);;
            st_7154.ci_.set(((st_7154.ci_.get() + 1.0) % (L_7155.len() as f64)));;
        }
        return L_7155.getf(st_7154.ci_.get());
    }

    fn f_catStep_994(&self, G_7157: &R<S10>, want_7158: Sym) {
        let mut s_7159: R<S15> = <R<S15>>::u();
        let mut D_7160: R<S33> = <R<S33>>::u();
        let mut tx_7161: f64 = f64::NAN;
        let mut far_7162: f64 = f64::NAN;
        let mut v_7163: i64 = 0;
        let mut q_7164: i64 = 0;
        let mut a_7165: f64 = f64::NAN;
        let mut lv_7166: f64 = f64::NAN;
        s_7159 = self.g_ST_6279.r().cat_.get();
        D_7160 = self.g_KT_6400.dg(want_7158);
        v_7163 = 13;
        if !s_7159.clone().some() {
            s_7159 = { let t0 = self.g_ST_6279.get(); let t1 = R::new(S15 { x_: Cell::new((D_7160.x_.get() + 1e-9)), d_: Cell::new(D_7160.f_.get()), f_: Cell::new((D_7160.f_.get() + 1e-9)), m_: Cell::new(want_7158), l_: Cell::new((self.g_KL_6401.dg(D_7160.p_.get()) + 1e-9)), u_: Cell::new(1e-9), a_: Cell::new((3.0 + 1e-9)), mv_: Cell::new(0.0), fl_: Cell::new(((if tr(D_7160.h_.get()) { 1 } else { 0 }) as f64)), j_: Cell::new((-1.0 + 1e-9)), tg_: Cell::new(0.0), bx_: Cell::new(1e-9) }); t0.cat_.set(t1.clone()); t1 };;
        }
        {  let t2 = s_7159.a_.get(); let t3 = (t2 + self.g_DT_6277.get()); s_7159.a_.set(t3);  };
        s_7159.mv_.set(0.0);;
        if (s_7159.m_.get() != want_7158) {
            s_7159.m_.set(want_7158);;
            s_7159.a_.set(0.0);;
            s_7159.tg_.set(0.0);;
        }
        if (s_7159.j_.get() >= 0.0) {
            {  let t4 = s_7159.j_.get(); let t5 = (t4 + (self.g_DT_6277.get() / 0.55)); s_7159.j_.set(t5);  };
            if (s_7159.j_.get() >= 1.0) {
                s_7159.j_.set(-1.0);;
                s_7159.fl_.set((1.0 - s_7159.fl_.get()));;
            } else {
                {  let t6 = self.f_lerp_3_1((if tr(s_7159.fl_.get()) { 104 } else { 86 }), (if tr(s_7159.fl_.get()) { 86 } else { 104 }), s_7159.j_.get()); s_7159.x_.set(t6); };
                return;
            }
        }
        if (s_7159.fl_.get() != ((if tr(D_7160.h_.get()) { 1 } else { 0 }) as f64)) {
            tx_7161 = ((if tr(s_7159.fl_.get()) { 104 } else { 86 }) as f64);;
        } else {
            if tr(D_7160.b_.get()) {
                if (want_7158 == Sym(152)) {
                    tx_7161 = self.f_clamp_2_0(G_7157.pool_.get(), 72, 83);;
                } else {
                    if !tr(s_7159.tg_.get()) {
                        s_7159.tg_.set(D_7160.b_.get());;
                    }
                    tx_7161 = s_7159.tg_.get();;
                }
            } else {
                tx_7161 = D_7160.x_.get();;
            }
        }
        far_7162 = (tx_7161 - s_7159.x_.get());;
        lv_7166 = (if (m::abs(far_7162) > (if ((want_7158 == Sym(152)) && (s_7159.l_.get() < 3.0)) { 3.0 } else { 0.5 })) { 3.0 } else { self.g_KL_6401.dg(D_7160.p_.get()) });;
        if ((want_7158 == Sym(152)) && (m::abs(far_7162) < 1.5)) {
            lv_7166 = 2.0;;
        }
        if (!same(s_7159.l_.get(), lv_7166) && ((lv_7166 != 3.0) || (s_7159.l_.get() < 2.95))) {
            s_7159.l_.set((if (s_7159.l_.get() < lv_7166) { m::min(lv_7166, (s_7159.l_.get() + (self.g_DT_6277.get() * 3.2))) } else { m::max(lv_7166, (s_7159.l_.get() - (self.g_DT_6277.get() * 3.2))) }));;
            if (lv_7166 == 3.0) {
                return;
            }
        }
        if ((lv_7166 == 3.0) && (m::abs(far_7162) > 0.5)) {
            q_7164 = (if (far_7162 > 0.0) { 1 } else { (-1) });;
            s_7159.d_.set((q_7164 as f64));;
            if (m::abs((s_7159.f_.get() - (q_7164 as f64))) < 0.6) {
                a_7165 = m::min(m::abs(far_7162), ((v_7163 as f64) * self.g_DT_6277.get()));;
                {  let t7 = s_7159.x_.get(); let t8 = (t7 + ((q_7164 as f64) * a_7165)); s_7159.x_.set(t8);  };
                {  let t9 = s_7159.u_.get(); let t10 = (t9 + a_7165); s_7159.u_.set(t10);  };
                s_7159.mv_.set(1.0);;
            }
        } else {
            if (s_7159.fl_.get() != ((if tr(D_7160.h_.get()) { 1 } else { 0 }) as f64)) {
                s_7159.d_.set(((if tr(s_7159.fl_.get()) { (-1) } else { 1 }) as f64));;
                if (m::abs((s_7159.f_.get() - s_7159.d_.get())) < 0.3) {
                    s_7159.j_.set(0.0);;
                }
            } else {
                if (tr(D_7160.b_.get()) && (want_7158 != Sym(152))) {
                    {  let t11 = s_7159.bx_.get(); let t12 = (t11 + self.g_DT_6277.get()); s_7159.bx_.set(t12);  };
                    if (s_7159.bx_.get() > 1.4) {
                        s_7159.bx_.set(0.0);;
                        s_7159.tg_.set((if same(s_7159.tg_.get(), D_7160.b_.get()) { D_7160.x_.get() } else { D_7160.b_.get() }));;
                    }
                } else {
                    if (want_7158 != Sym(152)) {
                        s_7159.d_.set(D_7160.f_.get());;
                    }
                }
            }
        }
        {  let t13 = s_7159.f_.get(); let t14 = (t13 + self.f_clamp_2_2((s_7159.d_.get() - s_7159.f_.get()), ((-self.g_DT_6277.get()) * 5.0), (self.g_DT_6277.get() * 5.0))); s_7159.f_.set(t14);  };
    }

    fn f_near_973_0(&self, X_7016: i64, y_7017: f64) {
        let mut i_7018: [f64; 4] = <[f64; 4]>::u();
        let mut lr_7019: Arr<f64> = <Arr<f64>>::u();
        let mut q_7020: f64 = f64::NAN;
        let mut u_7021: f64 = f64::NAN;
        let mut l_7022: f64 = f64::NAN;
        i_7018 = self.f_lights_971_0(X_7016, { let t0 = y_7017; if tr(t0) { t0 } else { 46.0 } });
        lr_7019 = self.g_G0_6280.r().lr_.get();
        q_7020 = ((i_7018[1] * self.g_G0_6280.r().la_.get()) + (i_7018[3] * self.g_G0_6280.r().lb_.get()));
        u_7021 = ((i_7018[2] * self.g_G0_6280.r().fire_.get()) * 0.8);
        l_7022 = ((0.74 + (0.24 * self.g_G0_6280.r().ni_.get())) + (0.36 * i_7018[0]));
        self.g_LT_6374.set([(((((lr_7019.get(0) / 200.0) * l_7022) + (q_7020 * 0.72)) + (u_7021 * 0.8)) + (self.g_G0_6280.r().fl_.get() * 0.1)), (((((lr_7019.get(1) / 200.0) * l_7022) + (q_7020 * 0.52)) + (u_7021 * 0.38)) + (self.g_G0_6280.r().fl_.get() * 0.08)), (((((lr_7019.get(2) / 200.0) * l_7022) + (q_7020 * 0.26)) + (u_7021 * 0.16)) + (self.g_G0_6280.r().fl_.get() * 0.12))]);;
    }

    fn f_A_974(&self, h_7023: &Arr<f64>) -> Arr<f64> {
        let mut v_7024: Arr<f64> = <Arr<f64>>::u();
        v_7024 = self.f_C_1_2(&h_7023);
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (v_7024.get(0) * self.g_LT_6374.get()[0]))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_7024.get(1) * self.g_LT_6374.get()[1]))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_7024.get(2) * self.g_LT_6374.get()[2]))) | i32i(0)) as f64)]);
    }

    fn f_casement_981(&self, G_7076: &R<S10>) {
        let mut o_7077: f64 = f64::NAN;
        let mut w_7078: i64 = 0;
        let mut c_7079: Arr<f64> = <Arr<f64>>::u();
        let mut d_7080: Arr<f64> = <Arr<f64>>::u();
        o_7077 = G_7076.g_.r().get(14);
        w_7078 = i64f(m::round((self.f_lerp_3_1(11, 4, self.f_smooth01_150(o_7077, 0.0, 1.0)) + (if (o_7077 > 0.5) { ((G_7076.gu_.get() * m::min(1.0, G_7076.g_.r().get(10))) * 2.0) } else { 0.0 }))));
        self.f_near_973_0(98, 20.0);
        c_7079 = self.f_A_974(&Arr::of(vec![255.0, 240.0, 220.0]));;
        d_7080 = self.f_A_974(&Arr::of(vec![216.0, 180.0, 176.0]));;
        if (o_7077 < 0.03) {
            self.f_rect_617(98.0, 4.0, 2.0, 42.0, &c_7079, f64::NAN);
            return;
        }
        self.f_vl_619_0(93, 4, 41, &c_7079, f64::NAN);
        self.f_vl_619_0((93 + w_7078), 3, 43, &c_7079, f64::NAN);
        self.f_hl_618_0(93, 4, (w_7078 + 1), &c_7079, f64::NAN);
        self.f_hl_618_0(93, 44, (w_7078 + 1), &c_7079, f64::NAN);
        self.f_hl_618_0(93, 16, w_7078, &d_7080, f64::NAN);
        self.f_hl_618_0(93, 30, w_7078, &d_7080, f64::NAN);
        self.f_vl_619_0(94, 5, 39, &d_7080, f64::NAN);
    }

    fn f_clock_983(&self, G_7096: &R<S10>) {
        let mut a_7097: f64 = f64::NAN;
        let mut h_7098: f64 = f64::NAN;
        let mut d_7099: Arr<f64> = <Arr<f64>>::u();
        a_7097 = (m::sin((self.g_TT_6276.get() * 3.1)) * 1.4);
        h_7098 = (self.g_TT_6276.get() * 0.012);
        self.f_near_973_0(19, 26.0);
        self.f_gp_902_3((18.5 + (a_7097 * 0.4)), 24, 1, 7, &self.f_A_974(&Arr::of(vec![192.0, 136.0, 80.0])), f64::NAN);
        self.f_gp_902_3((18.5 + (a_7097 * 0.8)), 30, 1, 5, &self.f_A_974(&Arr::of(vec![192.0, 136.0, 80.0])), f64::NAN);
        self.f_gp_902_3((17.5 + a_7097), 34, 3, 3, &self.f_A_974(&Arr::of(vec![252.0, 216.0, 128.0])), f64::NAN);
        self.f_gp_902_3((17.5 + a_7097), 34, 1, 1, &self.f_A_974(&Arr::of(vec![255.0, 244.0, 200.0])), f64::NAN);
        d_7099 = self.f_A_974(&Arr::of(vec![76.0, 48.0, 88.0]));;
        self.f_rect_617(18.0, 15.0, 2.0, 1.0, &d_7099, f64::NAN);
        self.f_gp_902_0((18.5 + (m::sin(h_7098) * 2.0)), (15.0 - (m::cos(h_7098) * 3.0)), 1, 1, &d_7099, f64::NAN);
        self.f_vl_619_0(19, 13, 3, &d_7099, f64::NAN);
        self.f_hl_618_0(19, 15, 2, &d_7099, f64::NAN);
    }

    fn f_lampShade_985(&self, G_7112: &R<S10>, x_7113: i64, y_7114: i64, on_7115: f64, s_7116: i64) {
        let mut c_7117: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7118: Arr<f64> = <Arr<f64>>::u();
        let mut b_7119: Arr<f64> = <Arr<f64>>::u();
        c_7117 = self.f_mix_4(&self.f_A_974(&Arr::of(vec![60.0, 156.0, 116.0])), &Arr::of(vec![140.0, 240.0, 176.0]), (on_7115 * 0.55));
        c1_7118 = self.f_mix_4(&self.f_A_974(&Arr::of(vec![108.0, 200.0, 152.0])), &Arr::of(vec![224.0, 255.0, 192.0]), (on_7115 * 0.6));
        b_7119 = self.f_A_974(&Arr::of(vec![248.0, 208.0, 128.0]));
        self.f_rect_617((x_7113 as f64), ((y_7114 + 3) as f64), 1.0, (s_7116 as f64), &b_7119, f64::NAN);
        self.f_hl_618_0((x_7113 - 2), ((y_7114 + 3) + s_7116), 5, &b_7119, f64::NAN);
        self.f_hl_618_0((x_7113 - 2), y_7114, 6, &c1_7118, f64::NAN);
        self.f_hl_618_0((x_7113 - 3), (y_7114 + 1), 8, &c_7117, f64::NAN);
        self.f_hl_618_0((x_7113 - 4), (y_7114 + 2), 10, &c_7117, f64::NAN);
        if (on_7115 > 0.04) {
            self.f_hl_618_0((x_7113 - 3), (y_7114 + 3), 8, &Arr::of(vec![255.0, 244.0, 192.0]), on_7115);
            self.f_lite_904_2(x_7113, (y_7114 + 6), 15, 9, (on_7115 * 0.5), 1, 0.76, 0.36);
        }
    }

    fn f_lamps_986(&self, G_7120: &R<S10>) {
        let mut on_7121: f64 = f64::NAN;
        let mut c_7122: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7123: Arr<f64> = <Arr<f64>>::u();
        let mut x_7124: i64 = 0;
        let mut y_7125: i64 = 0;
        on_7121 = m::min(1.0, (G_7120.la_.get() * 1.3));
        x_7124 = 10;
        y_7125 = 26;
        self.f_near_973_0(x_7124, 30.0);
        self.f_vl_619_0(x_7124, (y_7125 + 4), 9, &self.f_A_974(&Arr::of(vec![248.0, 208.0, 128.0])), f64::NAN);
        self.f_vl_619_0((x_7124 + 1), (y_7125 + 4), 9, &self.f_A_974(&Arr::of(vec![192.0, 136.0, 80.0])), f64::NAN);
        c_7122 = self.f_mix_4(&self.f_A_974(&Arr::of(vec![244.0, 220.0, 192.0])), &Arr::of(vec![255.0, 232.0, 164.0]), (on_7121 * 0.85));;
        c1_7123 = self.f_mix_4(&self.f_A_974(&Arr::of(vec![255.0, 244.0, 228.0])), &Arr::of(vec![255.0, 251.0, 224.0]), (on_7121 * 0.8));;
        self.f_hl_618_0((x_7124 - 2), (y_7125 - 3), 6, &c1_7123, f64::NAN);
        self.f_hl_618_0((x_7124 - 3), (y_7125 - 2), 8, &c_7122, f64::NAN);
        self.f_hl_618_0((x_7124 - 3), (y_7125 - 1), 8, &c_7122, f64::NAN);
        self.f_hl_618_0((x_7124 - 4), y_7125, 10, &c_7122, f64::NAN);
        self.f_hl_618_0((x_7124 - 4), (y_7125 + 1), 10, &c_7122, f64::NAN);
        self.f_hl_618_0((x_7124 - 5), (y_7125 + 2), 12, &self.f_mix_4(&self.f_A_974(&Arr::of(vec![224.0, 120.0, 112.0])), &Arr::of(vec![255.0, 168.0, 128.0]), (on_7121 * 0.6)), f64::NAN);
        self.f_vl_619_0((x_7124 - 1), (y_7125 - 3), 5, &c1_7123, f64::NAN);
        if (on_7121 > 0.04) {
            self.f_lite_904_2(x_7124, (y_7125 + 6), 20, 15, (on_7121 * 0.42), 1, 0.74, 0.36);
        }
        self.f_near_973_0(118, 26.0);
        self.f_lampShade_985(&G_7120, 118, (25 - 5), m::min(1.0, (G_7120.lb_.get() * 1.3)), 4);
    }

    fn f_box_976(&self, x_7032: i64, y_7033: i64, w_7034: i64, h_7035: i64, c_7036: &Arr<f64>) {
        self.f_rect_617((x_7032 as f64), (y_7033 as f64), (w_7034 as f64), (h_7035 as f64), &self.f_A_974(&c_7036), f64::NAN);
    }

    fn f_fire_987(&self, G_7126: &R<S10>) {
        let mut i_7127: i64 = 0;
        let mut x_7128: i64 = 0;
        let mut h_7129: f64 = f64::NAN;
        let mut f_7130: f64 = f64::NAN;
        let mut w_7131: f64 = f64::NAN;
        let mut p_7132: f64 = f64::NAN;
        let mut k_7133: i64 = 0;
        let mut q_7134: f64 = f64::NAN;
        let mut p_2_9992: f64 = f64::NAN;
        let mut i_2_9993: i64 = 0;
        let mut i_3_9994: i64 = 0;
        f_7130 = G_7126.fi0_.get();
        w_7131 = (G_7126.g_.r().get(8) * (0.5 + G_7126.gu_.get()));
        p_7132 = (self.g_TT_6276.get() / 11.0);
        k_7133 = i64f(m::floor(p_7132));
        p_2_9992 = ((p_7132 - (k_7133 as f64)) * 11.0);;
        self.f_near_973_0(121, 47.0);
        self.f_rect_617(114.0, 39.0, 14.0, 14.0, &Arr::of(vec![224.0, 96.0, 60.0]), (f_7130 * 0.4));
        self.f_rect_617(115.0, 45.0, 13.0, 8.0, &Arr::of(vec![240.0, 124.0, 60.0]), (f_7130 * 0.5));
        self.f_box_976(115, 50, 13, 2, &Arr::of(vec![168.0, 104.0, 124.0]));
        self.f_box_976(117, 48, 10, 2, &Arr::of(vec![140.0, 84.0, 112.0]));
        self.f_hl_618_0(117, 48, 4, &self.f_A_974(&Arr::of(vec![200.0, 140.0, 148.0])), f64::NAN);
        self.f_hl_618_0(116, 51, 11, &Arr::of(vec![255.0, 120.0, 64.0]), (0.3 + (f_7130 * 0.4)));
        i_7127 = 0;;
        'l1: while (i_7127 < 6) {
            'c1: {
                x_7128 = (116 + (i_7127 * 2));;
                h_7129 = ((((2.6 + (5.4 * self.f_hsh_900_0(((i_7127 as f64) * 3.7)))) + (2.2 * m::sin(((self.g_TT_6276.get() * (2.6 + (self.f_hsh_900_1(i_7127) * 2.0))) + ((i_7127 * 2) as f64))))) + (w_7131 * 3.0)) * (0.3 + (0.7 * f_7130)));;
                if (h_7129 < 1.0) {
                    break 'c1;
                }
                self.f_gp_902_4(x_7128, (49.0 - h_7129), 2, (h_7129 + 1.0), &Arr::of(vec![255.0, 140.0, 56.0]), f64::NAN);
                self.f_gp_902_1((x_7128 + (if (m::sin(((self.g_TT_6276.get() * 2.0) + (i_7127 as f64))) > 0.0) { 1 } else { 0 })), (48.0 - h_7129), 1, 1, &Arr::of(vec![255.0, 140.0, 56.0]), f64::NAN);
                if (h_7129 > 2.0) {
                    self.f_gp_902_4(x_7128, (50.0 - (h_7129 * 0.6)), 2, (h_7129 * 0.6), &Arr::of(vec![255.0, 220.0, 104.0]), f64::NAN);
                }
                if (h_7129 > 5.0) {
                    self.f_gp_902_4(x_7128, (50.0 - (h_7129 * 0.25)), 2, (h_7129 * 0.25), &Arr::of(vec![255.0, 251.0, 208.0]), f64::NAN);
                }
            }
            i_7127 = i_7127 + 1;
        }
        if (p_2_9992 < 2.2) {
            i_2_9993 = 0;;
            'l2: while (i_2_9993 < 7) {
                'c2: {
                    q_7134 = (p_2_9992 - (self.f_hsh_900_1((i_2_9993 + k_7133)) * 0.7));;
                    if ((q_7134 < 0.0) || (q_7134 > 1.4)) {
                        break 'c2;
                    }
                    self.f_gp_902_0(((117.0 + (self.f_hsh_900_1(((i_2_9993 * 3) + k_7133)) * 9.0)) + (m::sin(((q_7134 * 5.0) + (i_2_9993 as f64))) * 1.2)), (46.0 - (q_7134 * 7.0)), 1, 1, &(if (q_7134 < 0.7) { Arr::of(vec![255.0, 232.0, 144.0]) } else { Arr::of(vec![255.0, 144.0, 72.0]) }), (1.0 - (q_7134 * 0.6)));
                }
                i_2_9993 = i_2_9993 + 1;
            }
        }
        i_3_9994 = 0;;
        'l3: while (i_3_9994 < 4) {
            self.f_box_976((115 + (i_3_9994 * 4)), 49, 1, 3, &Arr::of(vec![192.0, 136.0, 80.0]));
            i_3_9994 = i_3_9994 + 1;
        }
        self.f_box_976(113, 52, 15, 1, &Arr::of(vec![248.0, 208.0, 128.0]));
        self.f_lite_904_2(120, 50, 40, 18, (G_7126.fire_.get() * 0.4), 1, 0.5, 0.18);
    }

    fn f_lb_903_3(&self, x0_6435: i64, y0_6436: i64, x1_6437: f64, y1_6438: f64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(i64f(m::round(m::max(m::abs((x1_6437 - (x0_6435 as f64))), m::abs((y1_6438 - (y0_6436 as f64)))))));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round(((x0_6435 as f64) + (((x1_6437 - (x0_6435 as f64)) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (i64f(m::round(((y0_6436 as f64) + (((y1_6438 - (y0_6436 as f64)) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_tea_988(&self, G_7135: &R<S10>) {
        let mut i_7136: i64 = 0;
        let mut j_7137: i64 = 0;
        let mut a_7138: f64 = f64::NAN;
        let mut x_7139: f64 = f64::NAN;
        let mut w_7141: f64 = f64::NAN;
        let mut u_7142: f64 = f64::NAN;
        let mut w_2_9998: f64 = f64::NAN;
        let mut i_2_9999: i64 = 0;
        let mut x_3_10003: i64 = 0;
        w_7141 = ((G_7135.g_.r().get(10) * G_7135.g_.r().get(14)) * G_7135.gl_.get());
        self.f_near_973_0(48, 42.0);
        self.f_box_976(45, 39, 6, 5, &Arr::of(vec![255.0, 248.0, 236.0]));
        self.f_box_976(45, 39, 6, 1, &Arr::of(vec![184.0, 112.0, 92.0]));
        self.f_box_976(45, 41, 6, 1, &Arr::of(vec![92.0, 156.0, 216.0]));
        self.f_box_976(51, 40, 2, 1, &Arr::of(vec![255.0, 248.0, 236.0]));
        self.f_box_976(52, 41, 1, 1, &Arr::of(vec![255.0, 248.0, 236.0]));
        self.f_box_976(51, 42, 2, 1, &Arr::of(vec![255.0, 248.0, 236.0]));
        self.f_box_976(50, 39, 1, 5, &Arr::of(vec![224.0, 204.0, 208.0]));
        i_7136 = 0;;
        'l1: while (i_7136 < 2) {
            j_7137 = 0;;
            'l2: while (j_7137 < 13) {
                a_7138 = (((1.0 - ((j_7137 as f64) / 13.0)) * m::min(1.0, (((j_7137 as f64) / 2.0) + 0.4))) * 0.62);;
                x_7139 = (((46.5 + ((i_7136 as f64) * 2.4)) + (m::sin((((self.g_TT_6276.get() * 1.4) + ((i_7136 as f64) * 2.2)) - ((j_7137 as f64) * 0.45))) * (0.5 + ((j_7137 as f64) * 0.1)))) - (((j_7137 as f64) * w_7141) * 0.9));;
                self.f_gp_902_0((x_7139 + 1.0), (37.0 - ((j_7137 as f64) * (1.0 - (w_7141 * 0.4)))), 1, 1, &Arr::of(vec![132.0, 152.0, 184.0]), (a_7138 * 0.6));
                self.f_gp_902_0(x_7139, (37.0 - ((j_7137 as f64) * (1.0 - (w_7141 * 0.4)))), 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), (a_7138 * 1.3));
                j_7137 = j_7137 + 1;
            }
            i_7136 = i_7136 + 1;
        }
        self.f_near_973_0(60, 46.0);
        x_3_10003 = 56;;
        self.f_box_976(x_3_10003, 47, 13, 1, &Arr::of(vec![200.0, 108.0, 120.0]));
        self.f_box_976(x_3_10003, 45, 6, 2, &Arr::of(vec![255.0, 250.0, 240.0]));
        self.f_box_976((x_3_10003 + 7), 45, 6, 2, &Arr::of(vec![255.0, 250.0, 240.0]));
        self.f_box_976((x_3_10003 + 6), 46, 1, 1, &Arr::of(vec![200.0, 176.0, 184.0]));
        self.f_hl_618_0((x_3_10003 + 1), 46, 4, &self.f_A_974(&Arr::of(vec![192.0, 176.0, 192.0])), f64::NAN);
        self.f_hl_618_0((x_3_10003 + 8), 46, 4, &self.f_A_974(&Arr::of(vec![192.0, 176.0, 192.0])), f64::NAN);
        w_2_9998 = (G_7135.g_.r().get(10) * G_7135.g_.r().get(14));;
        if ((w_2_9998 > 0.4) && (G_7135.gl_.get() > 0.12)) {
            i_2_9999 = 0;;
            'l3: while (i_2_9999 < 2) {
                u_7142 = ((((self.g_TT_6276.get() * 1.3) + ((i_2_9999 as f64) * 0.5)) % 1.0) * 3.141592653589793);;
                self.f_lb_903_3((x_3_10003 + 6), 45, (((x_3_10003 + 6) as f64) + (m::cos(u_7142) * 6.0)), (45.0 - (m::sin(u_7142) * 5.0)), &self.f_A_974(&Arr::of(vec![255.0, 255.0, 255.0])), 1);
                i_2_9999 = i_2_9999 + 1;
            }
        }
    }

    fn f_drop_990(&self, x_7145: i64, y0_7146: i64, y1_7147: i64, q_7148: f64) {
        let mut q_7148 = q_7148;
        let mut q_2_10005: f64 = f64::NAN;
        let mut q_3_10006: f64 = f64::NAN;
        q_7148 = (q_7148 - (i64f(m::floor(q_7148)) as f64));;
        if (q_7148 < 0.25) {
            self.f_gp_902_2(x_7145, y0_7146, 1, (if (q_7148 > 0.12) { 2 } else { 1 }), &Arr::of(vec![240.0, 250.0, 255.0]), f64::NAN);
        } else {
            if (q_7148 < 0.7) {
                q_2_10005 = ((q_7148 - 0.25) / 0.45);;
                self.f_gp_902_1(x_7145, ((y0_7146 as f64) + ((((y1_7147 - y0_7146) as f64) * q_2_10005) * q_2_10005)), 1, 3, &Arr::of(vec![240.0, 250.0, 255.0]), f64::NAN);
            } else {
                if (q_7148 < 0.9) {
                    q_3_10006 = ((q_7148 - 0.7) / 0.2);;
                    self.f_gp_902_0((((x_7145 - 1) as f64) - (q_3_10006 * 3.0)), (((y1_7147 - 1) as f64) - (m::sin((q_3_10006 * 3.141592653589793)) * 3.0)), 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    self.f_gp_902_0((((x_7145 + 1) as f64) + (q_3_10006 * 3.0)), (((y1_7147 - 1) as f64) - (m::sin((q_3_10006 * 3.141592653589793)) * 3.0)), 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                }
            }
        }
    }

    fn f_vase_989(&self, G_7143: &R<S10>) {
        let mut r_7144: f64 = f64::NAN;
        r_7144 = self.f_clamp_2_0(((G_7143.g_.r().get(1) * 1.5) + (G_7143.g_.r().get(5) * 0.5)), 0, 1);
        self.f_near_973_0(34, 42.0);
        self.f_box_976(32, 40, 5, 1, &Arr::of(vec![160.0, 192.0, 240.0]));
        self.f_box_976(33, 41, 3, 1, &Arr::of(vec![104.0, 144.0, 216.0]));
        self.f_box_976(32, 42, 5, 5, &Arr::of(vec![104.0, 144.0, 216.0]));
        self.f_box_976(32, 42, 1, 4, &Arr::of(vec![160.0, 192.0, 240.0]));
        self.f_box_976(34, 43, 2, 2, &Arr::of(vec![244.0, 248.0, 255.0]));
        self.f_box_976(33, 47, 3, 1, &Arr::of(vec![76.0, 112.0, 184.0]));
        if (r_7144 > 0.12) {
            self.f_drop_990(34, 3, 40, (self.g_TT_6276.get() * (0.5 + (G_7143.g_.r().get(3) * 0.9))));
        }
    }

    fn f_lights_971_1(&self, x_6987: f64, y_6988: f64) -> [f64; 4] {
        let mut q_6989: f64 = f64::NAN;
        let mut a_6990: f64 = f64::NAN;
        let mut b_6991: f64 = f64::NAN;
        let mut f_6992: f64 = f64::NAN;
        q_6989 = self.f_clamp_2_4((1.12 - (self.f_hyp_901_1(((x_6987 - 66.0) * 0.56), ((y_6988 - 44.0) * 0.9)) / 62.0)), 0.35, 1);
        a_6990 = m::pow(self.f_clamp_2_0((1.08 - (self.f_hyp_901_1(((x_6987 - 10.0) * 0.8), (((y_6988 - 26.0) - 5.0) * 1.0)) / 34.0)), 0, 1), 1.4);
        b_6991 = m::pow(self.f_clamp_2_0((1.08 - (self.f_hyp_901_1(((x_6987 - 118.0) * 0.8), (((y_6988 - 25.0) - 6.0) * 1.0)) / 36.0)), 0, 1), 1.4);
        f_6992 = self.f_lerp_3_0(0.12, m::pow(self.f_clamp_2_0((1.05 - (self.f_hyp_901_1(((x_6987 - 121.0) * 0.6), ((y_6988 - 50.0) * 1.05)) / 38.0)), 0, 1), 1.2), self.f_smooth01_150(y_6988, 24.0, 42.0));
        return [q_6989, a_6990, f_6992, b_6991];
    }

    fn f_near_973_1(&self, X_7016: f64, y_7017: f64) {
        let mut i_7018: [f64; 4] = <[f64; 4]>::u();
        let mut lr_7019: Arr<f64> = <Arr<f64>>::u();
        let mut q_7020: f64 = f64::NAN;
        let mut u_7021: f64 = f64::NAN;
        let mut l_7022: f64 = f64::NAN;
        i_7018 = self.f_lights_971_1(X_7016, { let t0 = y_7017; if tr(t0) { t0 } else { 46.0 } });
        lr_7019 = self.g_G0_6280.r().lr_.get();
        q_7020 = ((i_7018[1] * self.g_G0_6280.r().la_.get()) + (i_7018[3] * self.g_G0_6280.r().lb_.get()));
        u_7021 = ((i_7018[2] * self.g_G0_6280.r().fire_.get()) * 0.8);
        l_7022 = ((0.74 + (0.24 * self.g_G0_6280.r().ni_.get())) + (0.36 * i_7018[0]));
        self.g_LT_6374.set([(((((lr_7019.get(0) / 200.0) * l_7022) + (q_7020 * 0.72)) + (u_7021 * 0.8)) + (self.g_G0_6280.r().fl_.get() * 0.1)), (((((lr_7019.get(1) / 200.0) * l_7022) + (q_7020 * 0.52)) + (u_7021 * 0.38)) + (self.g_G0_6280.r().fl_.get() * 0.08)), (((((lr_7019.get(2) / 200.0) * l_7022) + (q_7020 * 0.26)) + (u_7021 * 0.16)) + (self.g_G0_6280.r().fl_.get() * 0.12))]);;
    }

    fn f_W2_975(&self, h_7025: [f64; 3], q_7026: f64) -> Arr<f64> {
        let mut v_7027: [f64; 3] = <[f64; 3]>::u();
        let mut l_7028: f64 = f64::NAN;
        let mut i_7029: i64 = 0;
        let mut r_7030: Arr<f64> = <Arr<f64>>::u();
        let mut u_7031: [f64; 3] = <[f64; 3]>::u();
        let mut l_2_9944: f64 = f64::NAN;
        v_7027 = self.f_C_1_0(h_7025);
        l_7028 = (((self.g_LT_6374.get()[0] * 0.34) + (self.g_LT_6374.get()[1] * 0.46)) + (self.g_LT_6374.get()[2] * 0.2));
        r_7030 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        u_7031 = [1.05, 1.0, 0.94];
        l_2_9944 = m::max(l_7028, 0.5);;
        i_7029 = 0;;
        'l1: while (i_7029 < 3) {
            { let t0 = i_7029; let t1 = ((i32f(m::min(255.0, (vg(&v_7027, i_7029) * self.f_lerp_3_0((l_2_9944 * vg(&u_7031, i_7029)), vg(&self.g_LT_6374.get(), i_7029), q_7026)))) | i32i(0)) as f64); r_7030.set(t0, t1); };
            i_7029 = i_7029 + 1;
        }
        return r_7030.clone();
    }

    fn f_px_616_4(&self, x_4082: i64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615((x_4082 as f64));;
        y_2_8669 = self.f_fl__615(y_4083);;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_sprite_623_1(&self, rows_4136: &Arr<Sym>, pal_4137: &R<S36>, x_4138: i64, y_4139: f64, flip_4140: bool, a_4141: f64) {
        let mut j_4142: i64 = 0;
        let mut i_4143: i64 = 0;
        let mut w_4144: Sym = Sym(0);
        let mut n_4145: i64 = 0;
        let mut col_4146: Arr<f64> = <Arr<f64>>::u();
        j_4142 = 0;
        'l1: while (j_4142 < rows_4136.len()) {
            i_4143 = 0;
            w_4144 = rows_4136.get(j_4142);
            n_4145 = self.st.len(w_4144);
            'l2: while (i_4143 < n_4145) {
                col_4146 = pal_4137.dg(self.st.char_at(w_4144, ((if flip_4140 { ((n_4145 - 1) - i_4143) } else { i_4143 }) as f64)));
                if col_4146.clone().some() {
                    self.f_px_616_4((x_4138 + i_4143), (y_4139 + (j_4142 as f64)), &col_4146, a_4141);
                }
                i_4143 = i_4143 + 1;
            }
            j_4142 = j_4142 + 1;
        }
    }

    fn f_lb_903_4(&self, x0_6435: i64, y0_6436: f64, x1_6437: i64, y1_6438: f64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(i64f(m::round(m::max(((x1_6437 - x0_6435).abs() as f64), m::abs((y1_6438 - y0_6436))))));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round(((x0_6435 as f64) + ((((x1_6437 - x0_6435) * z_6442) as f64) / (n_6441 as f64))))) as f64), (i64f(m::round((y0_6436 + (((y1_6438 - y0_6436) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_plume_995_0(&self, x_7167: i64, y_7168: f64, d_7169: i64, up_7170: f64, K_7171: &R<S36>, sw_7172: i64) {
        let mut i_7173: i64 = 0;
        let mut w_7174: i64 = 0;
        i_7173 = 0;;
        'l1: while (i_7173 < 7) {
            w_7174 = (if (i_7173 < 1) { 2 } else { (if (i_7173 < 5) { 3 } else { 2 }) });;
            self.f_gp_902_0(((((x_7167 as f64) - ((d_7169 as f64) * m::min(3.0, ((i_7173 as f64) * 0.9)))) + (if tr(up_7170) { (((sw_7172 * i_7173) as f64) * 0.22) } else { 0.0 })) - 1.0), (y_7168 - (((i_7173 as f64) * 1.15) * up_7170)), w_7174, 2, &(if (i_7173 > 4) { K_7171.d[2].get() } else { K_7171.d[3].get() }), f64::NAN);
            i_7173 = i_7173 + 1;
        }
    }

    fn f_px_616_5(&self, x_4082: i64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8668: i64 = 0;
        let mut y_2_8669: i64 = 0;
        x_2_8668 = self.f_fl__615((x_4082 as f64));;
        y_2_8669 = self.f_fl__615(y_4083);;
        if (((((x_2_8668 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8668 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8669 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8669 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8669 * 128) + x_2_8668) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_side_1000(&self, x_7208: i64, y_7209: f64, K_7187: &R<S36>, fl_7199: bool, eye_7196: &Arr<f64>) {
        let mut u_7330: bool = false;
        let mut i_7331: i64 = 0;
        let mut hx_7332: i64 = 0;
        self.f_sprite_623_1(&self.g_KP_6394, &K_7187, x_7208, y_7209, fl_7199, f64::NAN);
        u_7330 = ((self.g_TT_6276.get() % 4.7) < 0.16);;
        i_7331 = (if fl_7199 { (-1) } else { 1 });;
        hx_7332 = (if fl_7199 { (x_7208 + 9) } else { x_7208 });;
        if u_7330 {
            self.f_gp_902_1(((hx_7332 + (i_7331 * 5)) - (if fl_7199 { 1 } else { 0 })), (y_7209 + 5.0), 2, 1, &K_7187.d[7].get(), f64::NAN);
        } else {
            self.f_gp_902_1((hx_7332 + (i_7331 * 5)), (y_7209 + 4.0), 1, 2, &eye_7196, f64::NAN);
            self.f_gp_902_1((hx_7332 + (i_7331 * 6)), (y_7209 + 4.0), 1, 2, &Arr::of(vec![36.0, 28.0, 48.0]), f64::NAN);
            self.f_px_616_5((hx_7332 + (i_7331 * 5)), (y_7209 + 4.0), [248.0, 255.0, 224.0], 0.7);
        }
        self.f_px_616_4((hx_7332 + (i_7331 * 9)), (y_7209 + 6.0), &K_7187.d[0].get(), 0.6);
        self.f_px_616_4((hx_7332 + (i_7331 * 10)), (y_7209 + 7.0), &K_7187.d[0].get(), 0.4);
    }

    fn f_plume_995_1(&self, x_7167: i64, y_7168: i64, d_7169: i64, up_7170: f64, K_7171: &R<S36>, sw_7172: f64) {
        let mut i_7173: i64 = 0;
        let mut w_7174: i64 = 0;
        i_7173 = 0;;
        'l1: while (i_7173 < 7) {
            w_7174 = (if (i_7173 < 1) { 2 } else { (if (i_7173 < 5) { 3 } else { 2 }) });;
            self.f_gp_902_0(((((x_7167 as f64) - ((d_7169 as f64) * m::min(3.0, ((i_7173 as f64) * 0.9)))) + (if tr(up_7170) { ((sw_7172 * (i_7173 as f64)) * 0.22) } else { 0.0 })) - 1.0), ((y_7168 as f64) - (((i_7173 as f64) * 1.15) * up_7170)), w_7174, 2, &(if (i_7173 > 4) { K_7171.d[2].get() } else { K_7171.d[3].get() }), f64::NAN);
            i_7173 = i_7173 + 1;
        }
    }

    fn f_sprite_623_2(&self, rows_4136: &Arr<Sym>, pal_4137: &R<S36>, x_4138: i64, y_4139: i64, flip_4140: bool, a_4141: f64) {
        let mut j_4142: i64 = 0;
        let mut i_4143: i64 = 0;
        let mut w_4144: Sym = Sym(0);
        let mut n_4145: i64 = 0;
        let mut col_4146: Arr<f64> = <Arr<f64>>::u();
        j_4142 = 0;
        'l1: while (j_4142 < rows_4136.len()) {
            i_4143 = 0;
            w_4144 = rows_4136.get(j_4142);
            n_4145 = self.st.len(w_4144);
            'l2: while (i_4143 < n_4145) {
                col_4146 = pal_4137.dg(self.st.char_at(w_4144, ((if flip_4140 { ((n_4145 - 1) - i_4143) } else { i_4143 }) as f64)));
                if col_4146.clone().some() {
                    self.f_px_616_2((x_4138 + i_4143), (y_4139 + j_4142), &col_4146, a_4141);
                }
                i_4143 = i_4143 + 1;
            }
            j_4142 = j_4142 + 1;
        }
    }

    fn f_sprite_623_3(&self, rows_4136: &Arr<Sym>, pal_4137: &R<S36>, x_4138: i64, y_4139: i64, flip_4140: f64, a_4141: f64) {
        let mut j_4142: i64 = 0;
        let mut i_4143: i64 = 0;
        let mut w_4144: Sym = Sym(0);
        let mut n_4145: i64 = 0;
        let mut col_4146: Arr<f64> = <Arr<f64>>::u();
        j_4142 = 0;
        'l1: while (j_4142 < rows_4136.len()) {
            i_4143 = 0;
            w_4144 = rows_4136.get(j_4142);
            n_4145 = self.st.len(w_4144);
            'l2: while (i_4143 < n_4145) {
                col_4146 = pal_4137.dg(self.st.char_at(w_4144, ((if tr(flip_4140) { ((n_4145 - 1) - i_4143) } else { i_4143 }) as f64)));
                if col_4146.clone().some() {
                    self.f_px_616_2((x_4138 + i_4143), (y_4139 + j_4142), &col_4146, a_4141);
                }
                i_4143 = i_4143 + 1;
            }
            j_4142 = j_4142 + 1;
        }
    }

    fn f_arcs_998(&self, x_7203: i64, y_7204: i64, K_7187: &R<S36>) {
        self.f_gp_902_2((x_7203 + 1), (y_7204 + 1), 2, 1, &K_7187.d[7].get(), f64::NAN);
        self.f_gp_902_2((x_7203 + 6), (y_7204 + 1), 2, 1, &K_7187.d[6].get(), f64::NAN);
    }

    fn f_head_999(&self, x_7205: i64, y_7206: i64, sl_7207: f64, K_7187: &R<S36>, p_7189: Sym, t_7190: f64, s_7182: &R<S15>, eye_7196: &Arr<f64>) {
        let mut u_7329: bool = false;
        self.f_sprite_623_3(&(if tr(sl_7207) { self.g_KZ_6393.clone() } else { self.g_KH_6392.clone() }), &K_7187, x_7205, y_7206, f64::NAN, f64::NAN);
        u_7329 = (((self.g_TT_6276.get() % 5.3) < 0.16) || ((((p_7189 == Sym(155)) && (m::sin((t_7190 * 3.0)) > (-0.5))) && (s_7182.l_.get() == 2.0)) && !tr(s_7182.mv_.get())));;
        if tr(sl_7207) {
            self.f_gp_902_2((x_7205 + 1), (y_7206 + 4), 2, 1, &K_7187.d[7].get(), f64::NAN);
            self.f_gp_902_2((x_7205 + 6), (y_7206 + 4), 2, 1, &K_7187.d[7].get(), f64::NAN);
        } else {
            if u_7329 {
                self.f_arcs_998(x_7205, (y_7206 + 4), &K_7187);
            } else {
                self.f_gp_902_2((x_7205 + 1), (y_7206 + 4), 1, 2, &eye_7196, f64::NAN);
                self.f_gp_902_2((x_7205 + 7), (y_7206 + 4), 1, 2, &eye_7196, f64::NAN);
                self.f_gp_902_2((x_7205 + 2), (y_7206 + 4), 1, 2, &Arr::of(vec![36.0, 28.0, 48.0]), f64::NAN);
                self.f_gp_902_2((x_7205 + 6), (y_7206 + 4), 1, 2, &Arr::of(vec![36.0, 28.0, 48.0]), f64::NAN);
                self.f_px_616_0((x_7205 + 1), (y_7206 + 4), [248.0, 255.0, 224.0], 0.75);
                self.f_px_616_0((x_7205 + 7), (y_7206 + 4), [248.0, 255.0, 224.0], 0.75);
            }
        }
    }

    fn f_plume_995_2(&self, x_7167: i64, y_7168: i64, d_7169: i64, up_7170: i64, K_7171: &R<S36>, sw_7172: f64) {
        let mut i_7173: i64 = 0;
        let mut w_7174: i64 = 0;
        i_7173 = 0;;
        'l1: while (i_7173 < 7) {
            w_7174 = (if (i_7173 < 1) { 2 } else { (if (i_7173 < 5) { 3 } else { 2 }) });;
            self.f_gp_902_0(((((x_7167 as f64) - ((d_7169 as f64) * m::min(3.0, ((i_7173 as f64) * 0.9)))) + (if (up_7170 != 0) { ((sw_7172 * (i_7173 as f64)) * 0.22) } else { 0.0 })) - 1.0), ((y_7168 as f64) - (((i_7173 as f64) * 1.15) * (up_7170 as f64))), w_7174, 2, &(if (i_7173 > 4) { K_7171.d[2].get() } else { K_7171.d[3].get() }), f64::NAN);
            i_7173 = i_7173 + 1;
        }
    }

    fn f_lb_903_5(&self, x0_6435: f64, y0_6436: i64, x1_6437: f64, y1_6438: i64, c_6439: &Arr<f64>, wd_6440: i64) {
        let mut n_6441: i64 = 0;
        let mut z_6442: i64 = 0;
        n_6441 = 1.max(i64f(m::round(m::max(m::abs((x1_6437 - x0_6435)), ((y1_6438 - y0_6436).abs() as f64)))));
        z_6442 = 0;
        'l1: while (z_6442 <= n_6441) {
            self.f_rect_617((i64f(m::round((x0_6435 + (((x1_6437 - x0_6435) * (z_6442 as f64)) / (n_6441 as f64))))) as f64), (i64f(m::round(((y0_6436 as f64) + ((((y1_6438 - y0_6436) * z_6442) as f64) / (n_6441 as f64))))) as f64), (wd_6440 as f64), (wd_6440 as f64), &c_6439, f64::NAN);
            z_6442 = z_6442 + 1;
        }
    }

    fn f_lay2_996(&self, x_7175: i64, y_7176: i64, d_7177: i64, K_7178: &R<S36>, sw_7179: f64) {
        let mut i_7180: i64 = 0;
        i_7180 = 0;;
        'l1: while (i_7180 < 7) {
            self.f_gp_902_2(((x_7175 + (d_7177 * i_7180)) - (if (d_7177 < 0) { 1 } else { 0 })), (y_7176 - (if (i_7180 > 4) { (if (sw_7179 > 0.0) { 1 } else { 0 }) } else { 0 })), 2, 2, &(if (i_7180 > 4) { K_7178.d[2].get() } else { K_7178.d[3].get() }), f64::NAN);
            i_7180 = i_7180 + 1;
        }
    }

    fn f_cat_997(&self, G_7181: &R<S10>) {
        let mut s_7182: R<S15> = <R<S15>>::u();
        let mut D_7183: R<S33> = <R<S33>>::u();
        let mut B_7184: i64 = 0;
        let mut X_7185: i64 = 0;
        let mut d_7186: i64 = 0;
        let mut K_7187: R<S36> = <R<S36>>::u();
        let mut l_7188: f64 = f64::NAN;
        let mut p_7189: Sym = Sym(0);
        let mut t_7190: f64 = f64::NAN;
        let mut x_7191: i64 = 0;
        let mut y_7192: f64 = f64::NAN;
        let mut i_7193: i64 = 0;
        let mut u_7194: f64 = f64::NAN;
        let mut sw_7195: f64 = f64::NAN;
        let mut eye_7196: Arr<f64> = <Arr<f64>>::u();
        let mut hx_7197: i64 = 0;
        let mut hy_7198: i64 = 0;
        let mut fl_7199: bool = false;
        let mut y_2_10010: i64 = 0;
        let mut y_3_10011: i64 = 0;
        let mut y_4_10012: i64 = 0;
        let mut u_2_10013: f64 = f64::NAN;
        let mut i_2_10015: i64 = 0;
        let mut i_3_10016: i64 = 0;
        let mut i_4_10017: i64 = 0;
        let mut i_5_10018: i64 = 0;
        let mut i_6_10019: f64 = f64::NAN;
        let mut i_7_10020: i64 = 0;
        let mut i_8_10021: i64 = 0;
        let mut hx_3_10023: i64 = 0;
        s_7182 = self.g_ST_6279.r().cat_.get();
        D_7183 = self.g_KT_6400.dg(s_7182.m_.get());
        B_7184 = (if tr(s_7182.fl_.get()) { 61 } else { 47 });
        d_7186 = (if (s_7182.f_.get() >= 0.0) { 1 } else { (-1) });
        l_7188 = s_7182.l_.get();
        p_7189 = D_7183.p_.get();
        t_7190 = s_7182.a_.get();
        sw_7195 = m::sin((self.g_TT_6276.get() * 1.7));
        fl_7199 = (d_7186 < 0);
        self.f_near_973_1(s_7182.x_.get(), (B_7184 as f64));
        X_7185 = i64f(m::round(s_7182.x_.get()));;
        K_7187 = { let t0: Arr<f64> = self.f_W2_975([255.0, 250.0, 240.0], 0.2); let t1: Arr<f64> = self.f_W2_975([204.0, 192.0, 204.0], 0.34); let t2: Arr<f64> = self.f_W2_975([244.0, 156.0, 80.0], 0.14); let t3: Arr<f64> = self.f_W2_975([84.0, 70.0, 92.0], 0.3); let t4: Arr<f64> = self.f_W2_975([240.0, 132.0, 148.0], 0.14); let t5: Arr<f64> = self.f_W2_975([248.0, 176.0, 168.0], 0.14); let t6: Arr<f64> = self.f_W2_975([192.0, 136.0, 136.0], 0.2); let t7: Arr<f64> = self.f_W2_975([60.0, 44.0, 72.0], 0.2); R::new(S36 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7)], x: Default::default() }) };;
        eye_7196 = self.f_mix_4(&self.f_W2_975([180.0, 224.0, 96.0], 0.1), &Arr::of(vec![180.0, 224.0, 96.0]), 0.35);;
        if (s_7182.j_.get() >= 0.0) {
            y_7192 = (self.f_lerp_3_0(((if tr(s_7182.fl_.get()) { 61 } else { 47 }) as f64), ((if tr(s_7182.fl_.get()) { 47 } else { 61 }) as f64), s_7182.j_.get()) - (m::sin((s_7182.j_.get() * 3.141592653589793)) * 7.0));;
            self.f_sprite_623_1(&self.g_KW_6397, &K_7187, (X_7185 - 6), (y_7192 - 9.0), fl_7199, f64::NAN);
            self.f_lb_903_4((X_7185 + (d_7186 * 6)), (y_7192 - 5.0), (X_7185 + (d_7186 * 9)), ((y_7192 - 3.0) + (s_7182.j_.get() * 2.0)), &K_7187.d[0].get(), 2);
            self.f_lb_903_4((X_7185 - (d_7186 * 5)), (y_7192 - 5.0), (X_7185 - (d_7186 * 8)), (y_7192 - 3.0), &K_7187.d[2].get(), 2);
            self.f_plume_995_0((X_7185 - (d_7186 * 6)), (y_7192 - 8.0), d_7186, 0.4, &K_7187, 0);
            self.f_side_1000((X_7185 + (if (d_7186 > 0) { 3 } else { (-12) })), (y_7192 - 14.0), &K_7187, fl_7199, &eye_7196);
            return;
        }
        if (l_7188 > 2.5) {
            x_7191 = (X_7185 - 6);;
            u_7194 = (if tr(s_7182.mv_.get()) { (s_7182.u_.get() * 0.75) } else { 0.0 });;
            y_2_10010 = (B_7184 - 9);;
            if ((p_7189 == Sym(153)) && !tr(s_7182.mv_.get())) {
                if ((s_7182.a_.get() < 0.4) || (s_7182.a_.get() > 3.6)) {
                } else {
                    self.f_plume_995_1((X_7185 - (d_7186 * 5)), y_2_10010, d_7186, 1.1, &K_7187, (sw_7195 * 0.5));
                    self.f_sprite_623_2(&self.g_KG_6399, &K_7187, (X_7185 - 6), (B_7184 - 8), fl_7199, f64::NAN);
                    self.f_side_1000((X_7185 + (if (d_7186 > 0) { 2 } else { (-11) })), (((B_7184 - 11) + (if (m::sin((t_7190 * 2.0)) > 0.0) { 1 } else { 0 })) as f64), &K_7187, fl_7199, &eye_7196);
                    return;
                }
            }
            if ((p_7189 == Sym(154)) && !tr(s_7182.mv_.get())) {
                y_3_10011 = (B_7184 - 10);;
                self.f_plume_995_1((X_7185 - (d_7186 * 5)), (y_3_10011 + 2), d_7186, 1.35, &K_7187, (sw_7195 * 0.4));
                i_7193 = 0;;
                'l1: while (i_7193 < 4) {
                    self.f_gp_902_3((((X_7185 as f64) + ((d_7186 as f64) * vg(&([-5.0, -3.0, 3.0, 5.0]), i_7193))) - 1.0), (y_3_10011 + 4), 2, 6, &(if ((i_7193 % 2) != 0) { K_7187.d[0].get() } else { K_7187.d[1].get() }), f64::NAN);
                    i_7193 = i_7193 + 1;
                }
                self.f_sprite_623_2(&self.g_KA_6398, &K_7187, x_7191, y_3_10011, fl_7199, f64::NAN);
                self.f_head_999((X_7185 + (if (d_7186 > 0) { 2 } else { (-10) })), (y_3_10011 - 2), f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
                return;
            }
            self.f_plume_995_2((X_7185 - (d_7186 * 5)), (y_2_10010 + 1), d_7186, 1, &K_7187, sw_7195);
            i_2_10015 = 0;;
            'l2: while (i_2_10015 < 4) {
                hx_7197 = i64f(m::round((m::sin((u_7194 + vg(&([0.0, 3.141592653589793, 3.141592653589793, 0.0]), i_2_10015))) * (if tr(s_7182.mv_.get()) { 1.8 } else { 0.0 }))));;
                self.f_lb_903_5((((X_7185 as f64) + ((d_7186 as f64) * vg(&([-5.0, -3.0, 3.0, 5.0]), i_2_10015))) - 1.0), (y_2_10010 + 4), ((((X_7185 as f64) + ((d_7186 as f64) * vg(&([-5.0, -3.0, 3.0, 5.0]), i_2_10015))) - 1.0) + (hx_7197 as f64)), ((B_7184 - 2) - (if (tr(s_7182.mv_.get()) && ((hx_7197 * d_7186) > 1)) { 1 } else { 0 })), &(if ((i_2_10015 % 2) != 0) { K_7187.d[0].get() } else { K_7187.d[1].get() }), 2);
                i_2_10015 = i_2_10015 + 1;
            }
            self.f_sprite_623_2(&self.g_KW_6397, &K_7187, x_7191, y_2_10010, fl_7199, f64::NAN);
            i_3_10016 = ((y_2_10010 - 5) + (if (tr(s_7182.mv_.get()) && (m::sin((u_7194 * 2.0)) > 0.5)) { 1 } else { 0 }));;
            if tr(s_7182.mv_.get()) {
                self.f_side_1000((X_7185 + (if (d_7186 > 0) { 3 } else { (-12) })), (i_3_10016 as f64), &K_7187, fl_7199, &eye_7196);
            } else {
                self.f_head_999((X_7185 + (if (d_7186 > 0) { 3 } else { (-11) })), i_3_10016, f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
            }
            return;
        }
        if (l_7188 > 1.2) {
            y_4_10012 = (B_7184 - 7);;
            i_4_10017 = (if (l_7188 < 1.7) { 2 } else { 0 });;
            self.f_lay2_996((X_7185 - (d_7186 * 5)), (B_7184 - 2), (-d_7186), &K_7187, sw_7195);
            self.f_sprite_623_2(&self.g_KS_6395, &K_7187, (X_7185 - 6), y_4_10012, fl_7199, f64::NAN);
            hx_3_10023 = (X_7185 + (if (d_7186 > 0) { (-3) } else { (-5) }));;
            hy_7198 = ((B_7184 - 14) + i_4_10017);;
            if (p_7189 == Sym(156)) {
                self.f_side_1000((X_7185 + (if (d_7186 > 0) { (-2) } else { (-7) })), (hy_7198 as f64), &K_7187, fl_7199, &eye_7196);
                return;
            }
            if ((l_7188 > 1.9) && (p_7189 == Sym(155))) {
                u_2_10013 = m::sin((t_7190 * 3.0));;
                i_5_10018 = (if (u_2_10013 > 0.0) { 1 } else { 0 });;
                self.f_head_999(hx_3_10023, (hy_7198 + i_5_10018), f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
                self.f_lb_903_1((X_7185 + (d_7186 * 4)), (B_7184 - 5), (X_7185 + (d_7186 * 5)), ((hy_7198 + 8) + i_5_10018), &K_7187.d[0].get(), 2);
            } else {
                if ((l_7188 > 1.9) && (p_7189 == Sym(157))) {
                    self.f_head_999(hx_3_10023, hy_7198, f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
                    i_6_10019 = self.f_smooth01_150(m::sin((t_7190 * 2.3)), 0.1, 0.7);;
                    self.f_lb_903_3((X_7185 + (d_7186 * 5)), (B_7184 - 5), ((X_7185 as f64) + ((d_7186 as f64) * (6.0 + (i_6_10019 * 3.0)))), (((B_7184 - 5) as f64) - (i_6_10019 * 6.0)), &K_7187.d[0].get(), 2);
                } else {
                    self.f_head_999(hx_3_10023, hy_7198, f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
                }
            }
            return;
        }
        i_7_10020 = (if (l_7188 > 0.5) { 1 } else { 0 });;
        self.f_sprite_623_2(&self.g_KC_6396, &K_7187, (X_7185 - 7), (B_7184 - 7), fl_7199, f64::NAN);
        if ((m::sin((self.g_TT_6276.get() * 1.25)) > 0.0) && !(i_7_10020 != 0)) {
            self.f_hl_618_0(((X_7185 - 4) + (if fl_7199 { 1 } else { 0 })), (B_7184 - 8), 5, &self.f_A_974(&Arr::of(vec![244.0, 156.0, 80.0])), f64::NAN);
        }
        if (i_7_10020 != 0) {
            self.f_head_999((X_7185 + (if (d_7186 > 0) { 1 } else { (-9) })), (B_7184 - 11), f64::NAN, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
        } else {
            i_8_10021 = 0;;
            'l3: while (i_8_10021 < 8) {
                self.f_gp_902_2(((X_7185 - (d_7186 * (6 - i_8_10021))) - 1), (B_7184 - 2), 2, 2, &(if (i_8_10021 > 5) { K_7187.d[2].get() } else { K_7187.d[3].get() }), f64::NAN);
                i_8_10021 = i_8_10021 + 1;
            }
            self.f_head_999((X_7185 + (if (d_7186 > 0) { 1 } else { (-9) })), (B_7184 - 8), 1.0, &K_7187, p_7189, t_7190, &s_7182, &eye_7196);
        }
    }

    fn f_curtains_982(&self, G_7081: &R<S10>) {
        let mut o_7082: f64 = f64::NAN;
        let mut k_7083: f64 = f64::NAN;
        let mut dr_7084: f64 = f64::NAN;
        let mut s_7085: i64 = 0;
        let mut y_7086: i64 = 0;
        let mut x_7087: i64 = 0;
        let mut w_7088: i64 = 0;
        let mut x0_7089: i64 = 0;
        let mut b_7090: f64 = f64::NAN;
        let mut c_7091: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_7092: f64 = f64::NAN;
        let mut q_7093: f64 = f64::NAN;
        let mut ln_7094: f64 = f64::NAN;
        let mut m_7095: f64 = f64::NAN;
        let mut c_2_9971: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9974: i64 = 0;
        let mut x_3_9979: i64 = 0;
        let mut q_2_9980: f64 = f64::NAN;
        o_7082 = (G_7081.g_.r().get(14) * self.f_clamp_2_3(((G_7081.g_.r().get(10) * 1.3) - 0.1), 0, 1.2));
        k_7083 = ((0.15 * o_7082) + (G_7081.gl_.get() * o_7082));
        dr_7084 = (self.f_clamp_2_2(G_7081.g_.r().get(8), 0.0, 1.0) * 0.13);
        c_7091 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]);
        self.f_near_973_0(24, 24.0);
        s_7085 = 0;;
        'l1: while (s_7085 < 2) {
            self.f_near_973_0((if (s_7085 != 0) { 104 } else { 26 }), 26.0);
            {  let t0 = self.f_A_974(&Arr::of(vec![140.0, 212.0, 204.0])); c_7091.set(0, t0); };
            {  let t1 = self.f_A_974(&Arr::of(vec![92.0, 176.0, 180.0])); c_7091.set(1, t1); };
            {  let t2 = self.f_A_974(&Arr::of(vec![60.0, 138.0, 156.0])); c_7091.set(2, t2); };
            m_7095 = (if (s_7085 != 0) { 1.0 } else { 0.32 });;
            ln_7094 = (53.0 - (k_7083 * ((if (s_7085 != 0) { 9 } else { 2 }) as f64)));;
            y_7086 = 3;;
            'l2: while ((y_7086 as f64) < ln_7094) {
                u_7092 = (((y_7086 - 3) as f64) / 50.0);;
                b_7090 = ((5.4 + ((m::sin((((self.g_TT_6276.get() * 0.8) + (u_7092 * 3.0)) + (s_7085 as f64))) * 0.35) * u_7092)) + (((((k_7083 + dr_7084) * m_7095) * 19.0) * m::pow(u_7092, 1.3)) * (1.0 + (0.16 * m::sin(((self.g_TT_6276.get() * 3.2) - (u_7092 * 6.0)))))));;
                w_7088 = i64f(m::round(b_7090));;
                x0_7089 = (if (s_7085 != 0) { (109 - w_7088) } else { 23 });;
                x_7087 = 0;;
                'l3: while (x_7087 < w_7088) {
                    q_7093 = ((((((x_7087 as f64) / (w_7088 as f64)) * (2.3 + ((w_7088 as f64) * 0.05))) * 3.141592653589793) + (m::sin(((u_7092 * 4.0) - (self.g_TT_6276.get() * 1.6))) * m::min(1.0, (k_7083 * 1.4)))) + (s_7085 as f64));;
                    q_2_9980 = m::sin(q_7093);;
                    self.f_px_616_2((x0_7089 + x_7087), y_7086, &c_7091.get((if (q_2_9980 > 0.45) { 0 } else { (if (q_2_9980 > (-0.5)) { 1 } else { 2 }) })), f64::NAN);
                    x_7087 = x_7087 + 1;
                }
                y_7086 = y_7086 + 1;
            }
            y_2_9974 = (i64f(m::floor(ln_7094)) - 1);;
            x_3_9979 = 0;;
            'l4: while (x_3_9979 < w_7088) {
                self.f_px_616_2((x0_7089 + x_3_9979), y_2_9974, &c_7091.get(2), f64::NAN);
                x_3_9979 = x_3_9979 + 1;
            }
            s_7085 = s_7085 + 1;
        }
        self.f_near_973_0(64, 4.0);
        c_2_9971 = self.f_A_974(&Arr::of(vec![248.0, 208.0, 128.0]));;
        self.f_hl_618_0(20, 2, 91, &c_2_9971, f64::NAN);
        self.f_rect_617(19.0, 1.0, 2.0, 3.0, &c_2_9971, f64::NAN);
        self.f_rect_617(110.0, 1.0, 2.0, 3.0, &c_2_9971, f64::NAN);
    }

    fn f_patches_977(&self, G_7037: &R<S10>) {
        let mut g_7038: Ta<f64> = <Ta<f64>>::u();
        let mut d_7039: f64 = f64::NAN;
        let mut a_7040: f64 = f64::NAN;
        let mut x_7041: i64 = 0;
        let mut y_7042: i64 = 0;
        let mut z_7043: i64 = 0;
        let mut u_7044: f64 = f64::NAN;
        let mut q_7045: f64 = f64::NAN;
        let mut i_7046: i64 = 0;
        let mut f_7047: Ta<u8> = <Ta<u8>>::u();
        let mut c_7048: Arr<f64> = <Arr<f64>>::u();
        let mut dn_7049: f64 = f64::NAN;
        let mut mv_7050: f64 = f64::NAN;
        let mut sl_7051: f64 = f64::NAN;
        let mut sx_7052: i64 = 0;
        let mut c0_7053: f64 = f64::NAN;
        let mut c1_7054: f64 = f64::NAN;
        let mut c2_7055: f64 = f64::NAN;
        let mut lf_7056: f64 = f64::NAN;
        let mut y_2_9945: i64 = 0;
        let mut y_3_9946: i64 = 0;
        let mut z_3_9948: f64 = f64::NAN;
        let mut q_3_9950: f64 = f64::NAN;
        let mut q_4_9951: f64 = f64::NAN;
        let mut x_3_9953: i64 = 0;
        let mut x_4_9954: i64 = 0;
        let mut i_3_9956: i64 = 0;
        let mut i_4_9957: i64 = 0;
        let mut u_2_9958: f64 = f64::NAN;
        let mut u_4_9960: f64 = f64::NAN;
        let mut u_5_9961: f64 = f64::NAN;
        g_7038 = G_7037.g_.get();
        d_7039 = G_7037.du_.get();
        a_7040 = ((((g_7038.get(0) * self.f_lerp_3_0(self.f_lerp_3_0(0.42, 0.55, d_7039), 0.4, G_7037.ni_.get())) + (g_7038.get(4) * 0.07)) + (G_7037.fl_.get() * 0.3)) + (g_7038.get(9) * 0.06));
        f_7047 = self.g_fb_5.clone();
        c_7048 = G_7037.bm_.get();
        dn_7049 = self.f_clamp_2_0((d_7039 + G_7037.ni_.get()), 0, 1);
        mv_7050 = (6.0 * m::sin((self.g_ST_6279.r().sd_.get() * 0.7)));
        sl_7051 = self.f_lerp_3_3(2.1, 0, dn_7049);
        if (a_7040 < 0.02) {
            return;
        }
        sx_7052 = (if (G_7037.ni_.get() > 0.5) { 74 } else { 69 });
        c0_7053 = (c_7048.get(0) / 255.0);
        c1_7054 = (c_7048.get(1) / 255.0);
        c2_7055 = (c_7048.get(2) / 255.0);
        lf_7056 = (m::sin((self.g_ST_6279.r().swp_.get() * 1.6)) * (0.6 + g_7038.get(10)));
        y_7042 = 53;;
        'l1: while (y_7042 < 64) {
            z_7043 = (y_7042 - 52);;
            q_7045 = (1.0 + (((z_7043 as f64) * 0.04) * dn_7049));;
            x_7041 = 4;; i_7046 = (((y_7042 * 128) + 4) * 3);;
            'l2: while (x_7041 < 124) {
                'c2: {
                    u_7044 = (((((sx_7052 as f64) + ((((x_7041 as f64) + 0.5) - (sx_7052 as f64)) / q_7045)) + (sl_7051 * (z_7043 as f64))) + (4.0 * (1.0 - dn_7049))) - mv_7050);;
                    if !((((u_7044 > 43.0) && (u_7044 < 89.0)) || ((u_7044 > 93.0) && (u_7044 < 104.0))) || ((u_7044 > 27.0) && (u_7044 < 38.0))) {
                        break 'c2;
                    }
                    u_2_9958 = (a_7040 * (1.0 - ((z_7043 as f64) * 0.02)));;
                    if ((dn_7049 < 0.6) && ((m::sin(((((x_7041 as f64) * 0.55) + ((y_7042 as f64) * 1.9)) + lf_7056)) + m::sin(((((x_7041 as f64) * 0.23) - ((y_7042 as f64) * 0.8)) - (lf_7056 * 0.7)))) > 1.05)) {
                        u_2_9958 = (u_2_9958 * 0.35);;
                    }
                    if (G_7037.pw_.get() > 0.02) {
                        u_2_9958 = (u_2_9958 * ((1.0 - G_7037.pw_.get()) + (G_7037.pw_.get() * self.f_clamp_2_3((1.8 - (m::abs((((x_7041 as f64) - G_7037.pool_.get()) + 6.0)) / 13.0)), 0, 1.35))));;
                    }
                    f_7047.set(i_7046, m::min(255.0, ((f_7047.geti(i_7046) as f64) * (1.0 + (u_2_9958 * c0_7053)))));;
                    f_7047.set((i_7046 + 1), m::min(255.0, ((f_7047.geti((i_7046 + 1)) as f64) * (1.0 + (u_2_9958 * c1_7054)))));;
                    f_7047.set((i_7046 + 2), m::min(255.0, ((f_7047.geti((i_7046 + 2)) as f64) * (1.0 + (u_2_9958 * c2_7055)))));;
                }
                x_7041 = x_7041 + 1; i_7046 = (i_7046 + 3);;
            }
            y_7042 = y_7042 + 1;
        }
        if (G_7037.ni_.get() < 0.5) {
            u_4_9960 = ((a_7040 * 1.05) * (1.0 - (G_7037.ni_.get() * 2.0)));;
            z_3_9948 = (9.0 + mv_7050);;
            if (G_7037.pw_.get() > 0.02) {
                u_4_9960 = (u_4_9960 * ((1.0 - G_7037.pw_.get()) + (G_7037.pw_.get() * self.f_clamp_2_3((1.5 - ((G_7037.pool_.get() - 44.0) / 16.0)), 0, 1.3))));;
            }
            y_2_9945 = 17;;
            'l3: while (y_2_9945 < 53) {
                x_3_9953 = 0;;
                'l4: while (x_3_9953 < 23) {
                    'c4: {
                        q_3_9950 = (((x_3_9953 as f64) - z_3_9948) + (((y_2_9945 - 17) as f64) * 0.3));;
                        if ((((q_3_9950 < -5.0) || (q_3_9950 > 6.0)) || (y_2_9945 == 30)) || (y_2_9945 == 31)) {
                            break 'c4;
                        }
                        i_3_9956 = (((y_2_9945 * 128) + x_3_9953) * 3);;
                        f_7047.set(i_3_9956, m::min(255.0, ((f_7047.geti(i_3_9956) as f64) * (1.0 + (u_4_9960 * c0_7053)))));;
                        f_7047.set((i_3_9956 + 1), m::min(255.0, ((f_7047.geti((i_3_9956 + 1)) as f64) * (1.0 + (u_4_9960 * c1_7054)))));;
                        f_7047.set((i_3_9956 + 2), m::min(255.0, ((f_7047.geti((i_3_9956 + 2)) as f64) * (1.0 + (u_4_9960 * c2_7055)))));;
                    }
                    x_3_9953 = x_3_9953 + 1;
                }
                y_2_9945 = y_2_9945 + 1;
            }
        }
        u_5_9961 = ((g_7038.get(1) * 0.16) * (1.0 - (g_7038.get(8) * 0.5)));;
        if (u_5_9961 > 0.02) {
            y_3_9946 = 53;;
            'l5: while (y_3_9946 < 64) {
                x_4_9954 = 30;;
                'l6: while (x_4_9954 < 100) {
                    q_4_9951 = (1.0 + (u_5_9961 * (m::sin((((((x_4_9954 as f64) * 0.42) + self.g_CLN_6344.get(x_4_9954)) + ((y_3_9946 as f64) * 0.5)) - (self.g_TT_6276.get() * 1.8))) - 0.1)));;
                    i_4_9957 = (((y_3_9946 * 128) + x_4_9954) * 3);;
                    f_7047.set(i_4_9957, m::min(255.0, ((f_7047.geti(i_4_9957) as f64) * q_4_9951)));;
                    f_7047.set((i_4_9957 + 1), m::min(255.0, ((f_7047.geti((i_4_9957 + 1)) as f64) * q_4_9951)));;
                    f_7047.set((i_4_9957 + 2), m::min(255.0, ((f_7047.geti((i_4_9957 + 2)) as f64) * q_4_9951)));;
                    x_4_9954 = x_4_9954 + 1;
                }
                y_3_9946 = y_3_9946 + 1;
            }
        }
    }

    fn f_globe_984(&self, G_7100: &R<S10>) {
        let mut X_7101: i64 = 0;
        let mut Y_7102: i64 = 0;
        let mut r_7103: i64 = 0;
        let mut x_7104: i64 = 0;
        let mut y_7105: i64 = 0;
        let mut q_7106: f64 = f64::NAN;
        let mut l_7107: f64 = f64::NAN;
        let mut n_7108: f64 = f64::NAN;
        let mut c_7109: Arr<f64> = <Arr<f64>>::u();
        let mut sp_7110: f64 = f64::NAN;
        let mut w_7111: u16 = <u16>::u();
        let mut y_2_9982: i64 = 0;
        let mut n_3_9984: i64 = 0;
        let mut n_4_9985: i64 = 0;
        let mut x_3_9987: i64 = 0;
        let mut c_3_9991: Arr<f64> = <Arr<f64>>::u();
        X_7101 = 95;
        Y_7102 = 49;
        r_7103 = 7;
        sp_7110 = self.g_ST_6279.r().gl_.get();
        w_7111 = 974;
        self.f_near_973_0(95, f64::NAN);
        self.f_box_976((X_7101 - 1), 57, 2, 3, &Arr::of(vec![192.0, 136.0, 80.0]));
        self.f_box_976((X_7101 - 4), 60, 9, 2, &Arr::of(vec![168.0, 92.0, 88.0]));
        self.f_box_976((X_7101 - 4), 59, 9, 1, &Arr::of(vec![232.0, 160.0, 112.0]));
        y_7105 = (-r_7103);;
        'l1: while (y_7105 <= r_7103) {
            n_7108 = m::sqrt(((((r_7103 * r_7103) + 3) - (y_7105 * y_7105)) as f64));;
            x_7104 = (-(i64f(m::floor(n_7108))));;
            'l2: while ((x_7104 as f64) <= n_7108) {
                l_7107 = (m::asin(self.f_clamp_2_0(((x_7104 as f64) / (n_7108 + 0.4)), (-1), 1)) + sp_7110);;
                q_7106 = self.f_vn_905(((l_7107 * 1.75) + 20.0), (((y_7105 + 8) as f64) / 3.4), 6, 11.0);;
                c_7109 = (if (q_7106 > 0.5) { (if (q_7106 > 0.74) { Arr::of(vec![240.0, 216.0, 144.0]) } else { Arr::of(vec![140.0, 204.0, 136.0]) }) } else { Arr::of(vec![96.0, 180.0, 220.0]) });;
                if (((x_7104 as f64) + ((y_7105 as f64) * 0.6)) > 5.0) {
                    c_7109 = self.f_scl_5(&c_7109, 0.78);;
                } else {
                    if ((x_7104 < (-2)) && (y_7105 < (-2))) {
                        c_7109 = self.f_mix_4(&c_7109, &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);;
                    }
                }
                self.f_px_616_2((X_7101 + x_7104), (Y_7102 + y_7105), &self.f_A_974(&c_7109), f64::NAN);
                x_7104 = x_7104 + 1;
            }
            y_7105 = y_7105 + 1;
        }
        c_3_9991 = self.f_A_974(&Arr::of(vec![252.0, 216.0, 128.0]));;
        y_2_9982 = (-8);;
        'l3: while (y_2_9982 <= 8) {
            n_3_9984 = i64f(m::round(m::sqrt(((74 - (y_2_9982 * y_2_9982)) as f64))));;
            self.f_px_616_2((X_7101 + n_3_9984), (Y_7102 + y_2_9982), &c_3_9991, f64::NAN);
            if (y_2_9982 > 5) {
                self.f_px_616_2((X_7101 - n_3_9984), (Y_7102 + y_2_9982), &c_3_9991, f64::NAN);
            }
            y_2_9982 = y_2_9982 + 1;
        }
        x_3_9987 = 0;;
        'l4: while (x_3_9987 < 9) {
            n_4_9985 = i64f(m::round(m::sqrt(((74 - (x_3_9987 * x_3_9987)) as f64))));;
            self.f_px_616_2((X_7101 + x_3_9987), (Y_7102 + n_4_9985), &c_3_9991, f64::NAN);
            self.f_px_616_2((X_7101 + x_3_9987), (Y_7102 - n_4_9985), &c_3_9991, f64::NAN);
            x_3_9987 = x_3_9987 + 1;
        }
        self.f_hl_618_0((X_7101 - 4), (Y_7102 + 8), 9, &c_3_9991, f64::NAN);
        self.f_box_976(X_7101, (Y_7102 - 9), 1, 2, &Arr::of(vec![252.0, 216.0, 128.0]));
    }

    fn f_in2_980(&self, x_7074: f64, y_7075: f64, sl_7069: f64, mv_7070: f64) -> f64 {
        let mut u_7328: f64 = f64::NAN;
        u_7328 = ((x_7074 + ((y_7075 - 30.0) * sl_7069)) - mv_7070);;
        return (if ((u_7328 > 47.0) && (u_7328 < 58.0)) { m::min(m::min(1.0, ((u_7328 - 47.0) / 3.0)), ((58.0 - u_7328) / 3.0)) } else { (if ((u_7328 > 64.0) && (u_7328 < 82.0)) { m::min(m::min(1.0, ((u_7328 - 64.0) / 3.0)), ((82.0 - u_7328) / 3.0)) } else { 0.0 }) });
    }

    fn f_beam_979(&self, G_7058: &R<S10>) {
        let mut g_7059: Ta<f64> = <Ta<f64>>::u();
        let mut dn_7060: f64 = f64::NAN;
        let mut a_7061: f64 = f64::NAN;
        let mut f_7062: Ta<u8> = <Ta<u8>>::u();
        let mut x_7063: i64 = 0;
        let mut y_7064: i64 = 0;
        let mut i_7065: i64 = 0;
        let mut q_7067: f64 = f64::NAN;
        let mut c_7068: Arr<f64> = <Arr<f64>>::u();
        let mut sl_7069: f64 = f64::NAN;
        let mut mv_7070: f64 = f64::NAN;
        let mut v_7071: f64 = f64::NAN;
        let mut z_7072: [f64; 3] = <[f64; 3]>::u();
        let mut y_2_9962: f64 = f64::NAN;
        let mut x_3_9965: f64 = f64::NAN;
        let mut q_3_9967: f64 = f64::NAN;
        let mut i_3_9969: i64 = 0;
        g_7059 = G_7058.g_.get();
        dn_7060 = self.f_clamp_2_0((G_7058.du_.get() + G_7058.ni_.get()), 0, 1);
        a_7061 = (((self.f_clamp_2_0(((g_7059.get(0) * 1.4) - 0.4), 0, 1) * self.f_lerp_3_0(0.17, 0.13, dn_7060)) * (1.0 - (G_7058.ni_.get() * 0.35))) * (1.0 - g_7059.get(9)));
        f_7062 = self.g_fb_5.clone();
        c_7068 = G_7058.bm_.get();
        sl_7069 = self.f_lerp_3_0(0.95, 0.12, dn_7060);
        mv_7070 = (6.0 * m::sin((self.g_ST_6279.r().sd_.get() * 0.7)));
        if (a_7061 < 0.01) {
            return;
        }
        if (G_7058.pw_.get() > 0.02) {
            a_7061 = (a_7061 * (1.0 - (G_7058.pw_.get() * self.f_clamp_2_0((m::abs((G_7058.pool_.get() - 60.0)) / 26.0), 0, 1))));;
        }
        a_7061 = (a_7061 * 255.0);;
        y_7064 = 26;;
        'l1: while (y_7064 < 63) {
            v_7071 = m::min(1.0, (((y_7064 - 25) as f64) / 14.0));;
            x_7063 = 16;;
            'l2: while (x_7063 < 100) {
                'c2: {
                    q_7067 = self.f_in2_980((x_7063 as f64), (y_7064 as f64), sl_7069, mv_7070);;
                    if (q_7067 <= 0.0) {
                        break 'c2;
                    }
                    q_7067 = (q_7067 * (a_7061 * v_7071));;
                    i_7065 = (((y_7064 * 128) + x_7063) * 3);;
                    f_7062.set(i_7065, m::min(255.0, ((f_7062.geti(i_7065) as f64) + ((q_7067 * c_7068.get(0)) / 255.0))));;
                    f_7062.set((i_7065 + 1), m::min(255.0, ((f_7062.geti((i_7065 + 1)) as f64) + ((q_7067 * c_7068.get(1)) / 255.0))));;
                    f_7062.set((i_7065 + 2), m::min(255.0, ((f_7062.geti((i_7065 + 2)) as f64) + ((q_7067 * c_7068.get(2)) / 255.0))));;
                }
                x_7063 = x_7063 + 1;
            }
            y_7064 = y_7064 + 1;
        }
        i_3_9969 = 0;;
        'l3: while (i_3_9969 < 22) {
            z_7072 = self.g_DUST_6380.get(i_3_9969);;
            x_3_9965 = (24.0 + (((z_7072[0] + (self.g_TT_6276.get() * (0.7 + z_7072[2]))) + (m::sin(((self.g_TT_6276.get() * 0.5) + (i_3_9969 as f64))) * 2.0)) % 70.0));;
            y_2_9962 = (30.0 + (((((z_7072[1] - (self.g_TT_6276.get() * (0.5 + (z_7072[2] * 0.6)))) + (m::sin(((self.g_TT_6276.get() * 0.8) + ((i_3_9969 * 2) as f64))) * 1.5)) % 30.0) + 30.0) % 30.0));;
            q_3_9967 = (self.f_in2_980(x_3_9965, y_2_9962, sl_7069, mv_7070) * m::min(m::min(m::min(1.0, ((y_2_9962 - 30.0) / 4.0)), ((60.0 - y_2_9962) / 4.0)), (a_7061 / 25.0)));;
            if (q_3_9967 > 0.1) {
                self.f_gp_902_0(x_3_9965, y_2_9962, 1, 1, &Arr::of(vec![255.0, 251.0, 232.0]), (q_3_9967 * (0.55 + (0.35 * m::sin(((self.g_TT_6276.get() * 1.1) + ((i_3_9969 as f64) * 2.3)))))));
            }
            i_3_9969 = i_3_9969 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4104: f64, y_4105: f64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_pages_964(&self, G_6944: &R<S10>) {
        let mut i_6945: i64 = 0;
        let mut q_6946: f64 = f64::NAN;
        let mut x_6947: f64 = f64::NAN;
        let mut y_6948: f64 = f64::NAN;
        let mut s_6949: f64 = f64::NAN;
        let mut w_6950: f64 = f64::NAN;
        let mut c_6951: Arr<f64> = <Arr<f64>>::u();
        let mut d_6952: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9914: f64 = f64::NAN;
        w_6950 = (G_6944.g_.r().get(10) * G_6944.g_.r().get(14));
        if (w_6950 < 0.45) {
            return;
        }
        i_6945 = 0;;
        'l1: while (i_6945 < 8) {
            'c1: {
                if (self.f_hsh_900_0(((i_6945 as f64) * 5.7)) > ((w_6950 - 0.4) * 2.2)) {
                    break 'c1;
                }
                q_6946 = ((self.g_TT_6276.get() * (0.13 + (self.f_hsh_900_0(((i_6945 as f64) * 2.1)) * 0.05))) + self.f_hsh_900_0(((i_6945 as f64) * 3.3)));;
                q_6946 = (q_6946 - (i64f(m::floor(q_6946)) as f64));;
                x_6947 = (97.0 - (q_6946 * 112.0));;
                y_6948 = (if (q_6946 < 0.7) { (((20.0 + (self.f_hsh_900_1((i_6945 * 7)) * 12.0)) + (m::sin(((q_6946 * 11.0) + (i_6945 as f64))) * 6.0)) + ((q_6946 * q_6946) * 46.0)) } else { self.f_lerp_3_3((((20.0 + (self.f_hsh_900_1((i_6945 * 7)) * 12.0)) + 22.5) + (m::sin((7.7 + (i_6945 as f64))) * 6.0)), 60, self.f_smooth01_150(q_6946, 0.7, 0.8)) });;
                y_2_9914 = m::min(60.0, y_6948);;
                self.f_near_973_1(x_6947, f64::NAN);
                s_6949 = m::sin(((self.g_TT_6276.get() * 5.0) + ((i_6945 * 2) as f64)));;
                c_6951 = self.f_A_974(&Arr::of(vec![255.0, 250.0, 240.0]));;
                d_6952 = self.f_A_974(&Arr::of(vec![216.0, 204.0, 216.0]));;
                if (s_6949 > 0.35) {
                    self.f_gp_902_0(x_6947, y_2_9914, 4, 2, &c_6951, f64::NAN);
                    self.f_hl_618_2((x_6947 + 1.0), (y_2_9914 + 1.0), 2, &d_6952, f64::NAN);
                } else {
                    if (s_6949 > (-0.35)) {
                        self.f_gp_902_0(x_6947, (y_2_9914 - 1.0), 3, 3, &c_6951, f64::NAN);
                        self.f_gp_902_0((x_6947 + 1.0), y_2_9914, 2, 1, &d_6952, f64::NAN);
                    } else {
                        self.f_gp_902_0((x_6947 + 1.0), (y_2_9914 - 1.0), 2, 4, &c_6951, f64::NAN);
                    }
                }
            }
            i_6945 = i_6945 + 1;
        }
    }

    fn f_hailIn_965(&self, G_6953: &R<S10>) {
        let mut i_6954: i64 = 0;
        let mut q_6955: f64 = f64::NAN;
        let mut x_6956: f64 = f64::NAN;
        let mut y_6957: f64 = f64::NAN;
        let mut a_6958: f64 = f64::NAN;
        let mut k_6959: i64 = 0;
        let mut i_2_9919: i64 = 0;
        a_6958 = (G_6953.g_.r().get(2) * G_6953.g_.r().get(14));
        if (a_6958 < 0.35) {
            return;
        }
        i_6954 = 0;;
        'l1: while (i_6954 < 6) {
            'c1: {
                q_6955 = ((self.g_TT_6276.get() * 0.62) + self.f_hsh_900_0(((i_6954 as f64) * 3.9)));;
                k_6959 = i64f(m::floor(q_6955));
                q_6955 = (q_6955 - (k_6959 as f64));;
                x_6956 = (97.0 - (q_6955 * (24.0 + (self.f_hsh_900_1((i_6954 + (k_6959 * 3))) * 22.0))));;
                y_6957 = (if (q_6955 < 0.35) { (18.0 + (((28.0 * q_6955) * q_6955) / 0.1225)) } else { (if (q_6955 < 0.65) { (46.0 - (((((9 * 4) as f64) * (q_6955 - 0.35)) / 0.3) * (1.0 - ((q_6955 - 0.35) / 0.3)))) } else { (46.0 + (13.0 * m::sq(((q_6955 - 0.65) / 0.35)))) }) });;
                if ((x_6956 > 87.0) && (y_6957 > 42.0)) {
                    break 'c1;
                }
                self.f_gp_902_0(x_6956, y_6957, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_6954 = i_6954 + 1;
        }
        i_2_9919 = 0;;
        'l2: while (i_2_9919 < 12) {
            if (self.f_hsh_900_0(((i_2_9919 as f64) * 2.9)) < a_6958) {
                self.f_gp_902_3((58.0 + (self.f_hsh_900_0(((i_2_9919 as f64) * 4.7)) * 27.0)), (if ((i_2_9919 % 2) != 0) { 47 } else { (58 + (i_2_9919 % 3)) }), 2, 1, &Arr::of(vec![244.0, 248.0, 255.0]), f64::NAN);
            }
            i_2_9919 = i_2_9919 + 1;
        }
    }

    fn f_inside_1014(&self, G_7262: &R<S10>) {
        let mut st_7263: R<S6> = <R<S6>>::u();
        st_7263 = self.g_ST_6279.get();
        self.f_catStep_994(&G_7262, self.f_catWant_993(&G_7262));
        self.f_casement_981(&G_7262);
        self.f_clock_983(&G_7262);
        self.f_lamps_986(&G_7262);
        self.f_fire_987(&G_7262);
        self.f_tea_988(&G_7262);
        self.f_vase_989(&G_7262);
        if (!tr(st_7263.cat_.r().fl_.get()) && (st_7263.cat_.r().j_.get() < 0.0)) {
            self.f_cat_997(&G_7262);
        }
        self.f_curtains_982(&G_7262);
        self.f_patches_977(&G_7262);
        self.f_globe_984(&G_7262);
        if (tr(st_7263.cat_.r().fl_.get()) || (st_7263.cat_.r().j_.get() >= 0.0)) {
            self.f_cat_997(&G_7262);
        }
        self.f_toneBlit_972(&self.g_CHAIR_6411.get(), &G_7262);
        self.f_beam_979(&G_7262);
        self.f_pages_964(&G_7262);
        self.f_hailIn_965(&G_7262);
    }

    fn f_anon_1001(&self, c_7210: &R<S7>, o_7211: &R<S0>) {
        let mut k_7212: R<S9> = <R<S9>>::u();
        let mut t_7213: f64 = f64::NAN;
        let mut dt_7214: f64 = f64::NAN;
        let mut st_7215: R<S6> = <R<S6>>::u();
        let mut first_7216: bool = false;
        let mut page_7217: Sym = Sym(0);
        let mut tn_7218: i64 = 0;
        let mut G_7219: R<S10> = <R<S10>>::u();
        k_7212 = self.f_wk_88(&c_7210, &o_7211);
        t_7213 = k_7212.t_.get();
        dt_7214 = k_7212.dt_.get();
        st_7215 = c_7210.st_.r().libbay_.get();
        first_7216 = !st_7215.clone().some();
        if first_7216 {
            st_7215 = { let t0 = c_7210.st_.get(); let t1 = self.f_newState_1002(); t0.libbay_.set(t1.clone()); t1 };;
        }
        self.g_ST_6279.set(st_7215.clone());;
        self.g_TT_6276.set(t_7213);;
        self.g_DT_6277.set(dt_7214);;
        self.g_FIRST_6278.set(first_7216);;
        let _ = self.f_masses_917();
        if !self.g_LAWN_6317.get().some() {
            self.f_lawn0_931();
        }
        if !tr(self.g_GLN_6345.get()) {
            self.f_glass0_950();
        }
        page_7217 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S19 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_7211.page_.get()); if t2.some() { t2 } else { (if k_7212.storm_.get() { Sym(85) } else { (if k_7212.snow_.get() { Sym(80) } else { (if k_7212.rain_.get() { Sym(84) } else { (if (o_7211.wind_.get() >= 19.0) { Sym(89) } else { (if k_7212.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_7218 = (if (o_7211.tod_.get() == Sym(134)) { 2 } else { (if (o_7211.tod_.get() == Sym(135)) { 1 } else { 0 }) });
        G_7219 = self.f_ease_1007(page_7217, tn_7218, first_7216, dt_7214, t_7213);
        self.f_outside_1011(&G_7219);
        self.f_onGlass_1013(&G_7219);
        self.f_noClip_19();
        if !self.g_ROOM_6364.get().some() {
            self.g_ROOM_6364.set(self.f_capture_970(967));;
            self.g_CHAIR_6411.set(self.f_capture_970(969));;
        }
        self.f_toneBlit_972(&self.g_ROOM_6364.get(), &G_7219);
        self.f_inside_1014(&G_7219);
    }

    fn f___frame_1016(&self, op_7265: f64, t_7266: f64, dt_7267: f64, tod_7268: Sym, wx_7269: Sym, wind_7270: f64, page_7271: Sym, haze_7272: f64, lights_7273: bool, k_7274: f64, tt_7275: f64, p_7276: f64) {
        let mut o_7277: R<S0> = <R<S0>>::u();
        if (op_7265 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), libbay_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7277 = R::new(S0 { tod_: Cell::new(tod_7268), wx_: Cell::new(wx_7269), wind_: Cell::new(wind_7270), haze_: Cell::new(haze_7272), lights_: Cell::new(lights_7273), future_: Cell::new(wx_7269), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7271) });
        self.g___c_308.t_.set(t_7266);;
        self.g___c_308.dt_.set(dt_7267);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1001(&self.g___c_308, &o_7277);
        self.f_noClip_19();
    }

    fn f_anon_1003(&self) -> R<S14> {
        return R::new(S14 { a_: Cell::new(1e-9), x_: Cell::new(1e-9), y_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), on_: Cell::new(false), k_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN) });
    }

    fn f_anon_1004(&self, i_7220: f64) -> R<S14> {
        return { let t0: f64 = self.f_rR_135_0(24, 108); let t1: f64 = self.f_rR_135_0(1, 44); let t2: f64 = self.f_hsh_900_0((i_7220 * 1.7)); let t3: bool = false; let t4: f64 = 0.0; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), on_: Cell::new(t3), k_: Cell::new(t4), p_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_1005(&self, i_7221: f64) -> R<S14> {
        return { let t0: f64 = self.f_hsh_900_0((i_7221 * 2.9)); let t1: f64 = (((24 + 3) as f64) + (self.f_hsh_900_0(i_7221) * 76.0)); let t2: f64 = (35.0 + (self.f_hsh_900_0((i_7221 * 3.0)) * 8.0)); let t3: bool = false; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t1), y_: Cell::new(t2), z_: Cell::new(f64::NAN), on_: Cell::new(t3), k_: Cell::new(f64::NAN), p_: Cell::new(t0) }) };
    }

    fn call0(&self, f_: u16, a0_: f64) -> R<S14> {
        match f_ {
            1003 => self.f_anon_1003(),
            1004 => self.f_anon_1004(a0_),
            1005 => self.f_anon_1005(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_lt_918(&self, u_6529: f64, v_6530: f64, d_6531: f64, n_6532: f64) -> i64 {
        return (if (v_6530 > 0.82) { 3 } else { (if (d_6531 < (2.0 + (n_6532 * 2.0))) { 1 } else { (if (d_6531 < (4.0 + (n_6532 * 4.0))) { 2 } else { 3 }) }) });
    }

    fn f_anon_921(&self, u_6540: f64, v_6541: f64, d_6542: f64, n_6543: f64) -> f64 {
        return ((if (d_6542 < (1.0 + (n_6543 * 2.0))) { 1 } else { (if (d_6542 < (3.0 + (n_6543 * 3.0))) { 2 } else { 3 }) }) as f64);
    }

    fn f_lf_919(&self, u_6533: f64, v_6534: f64, d_6535: f64, n_6536: f64) -> i64 {
        return (if (n_6536 > 0.7) { 4 } else { (if ((d_6535 + (u_6533 * 3.0)) < (2.4 + (n_6536 * 3.0))) { 1 } else { (if ((d_6535 + (u_6533 * 3.0)) < (5.5 + (n_6536 * 4.0))) { 2 } else { 3 }) }) });
    }

    fn call1(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64, a3_: f64, a4_: f64) -> f64 {
        match f_ {
            918 => (self.f_lt_918(a0_, a1_, a2_, a3_) as f64),
            921 => self.f_anon_921(a0_, a1_, a2_, a3_),
            919 => (self.f_lf_919(a0_, a1_, a2_, a3_) as f64),
            _ => undef_fn(f_),
        }
    }

    fn f_poly_652(&self, pts_4455: &Arr<[f64; 2]>, col_4456: &Arr<f64>, a_4457: f64) {
        let mut y_4458: i64 = 0;
        let mut i_4459: i64 = 0;
        let mut j_4460: i64 = 0;
        let mut xs_4461: Arr<f64> = <Arr<f64>>::u();
        let mut n_4462: i64 = 0;
        let mut f_4463: bool = false;
        let mut p_4464: [f64; 2] = <[f64; 2]>::u();
        let mut q_4465: [f64; 2] = <[f64; 2]>::u();
        let mut i_2_8800: i64 = 0;
        let mut j_2_8802: i64 = 0;
        n_4462 = pts_4455.len();
        f_4463 = ((if col_4456.clone().some() { Sym(158) } else { Sym(159) }) == Sym(160));
        y_4458 = 0;;
        'l1: while (y_4458 < 64) {
            xs_4461 = Arr::<f64>::of(vec![]);;
            i_4459 = 0;; j_4460 = (n_4462 - 1);;
            'l2: while (i_4459 < n_4462) {
                p_4464 = pts_4455.get(i_4459);
                q_4465 = pts_4455.get(j_4460);
                if ((p_4464[1] <= ((y_4458 as f64) + 0.5)) != (q_4465[1] <= ((y_4458 as f64) + 0.5))) {
                    let _ = xs_4461.push((p_4464[0] + (((((y_4458 as f64) + 0.5) - p_4464[1]) / (q_4465[1] - p_4464[1])) * (q_4465[0] - p_4464[0]))));
                }
                j_4460 = { let o_ = i_4459; i_4459 = o_ + 1; o_ };;
            }
            let _ = xs_4461.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut m_4466: f64 = b0_; let mut w_4467: f64 = b1_;         return (m_4466 - w_4467);
 });
            i_2_8800 = 0;;
            'l3: while ((i_2_8800 + 1) < xs_4461.len()) {
                j_2_8802 = i64f(m::round(xs_4461.get(i_2_8800)));;
                'l4: while (j_2_8802 < i64f(m::round(xs_4461.get((i_2_8800 + 1))))) {
                    self.f_px_616_2(j_2_8802, y_4458, &col_4456, a_4457);
                    j_2_8802 = j_2_8802 + 1;
                }
                i_2_8800 = (i_2_8800 + 2);;
            }
            y_4458 = y_4458 + 1;
        }
    }

    fn f_facet_966(&self, a_6960: [f64; 3], b_6961: [f64; 3]) {
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[a_6960[0], a_6960[1]], [b_6961[0], b_6961[1]], [b_6961[0], b_6961[2]], [a_6960[0], a_6960[2]]]), &Arr::<f64>::of(vec![1.0, 2.0, 3.0]), f64::NAN);
    }

    fn f_paintRoom_967(&self) {
        let mut x_6962: i64 = 0;
        let mut y_6963: i64 = 0;
        let mut i_6964: i64 = 0;
        let mut r_6966: RngF = <RngF>::u();
        let mut X_6967: i64 = 0;
        let mut bw_6968: i64 = 0;
        let mut bh_6969: i64 = 0;
        let mut bc_6970: Arr<f64> = <Arr<f64>>::u();
        let mut ry_6971: i64 = 0;
        let mut q_6972: f64 = f64::NAN;
        let mut i_2_9924: i64 = 0;
        let mut i_3_9925: i64 = 0;
        let mut bw_2_9928: i64 = 0;
        let mut y_2_9932: i64 = 0;
        let mut q_3_9935: i64 = 0;
        r_6966 = RngF::of(41.0);
        self.f_rect_617(0.0, 0.0, 128.0, 53.0, &Arr::of(vec![184.0, 108.0, 128.0]), f64::NAN);
        self.f_rect_617(0.0, 0.0, 128.0, 2.0, &Arr::of(vec![244.0, 220.0, 200.0]), f64::NAN);
        self.f_hl_618_0(0, 2, 128, &Arr::of(vec![200.0, 144.0, 152.0]), f64::NAN);
        self.f_rect_617(0.0, 3.0, 15.0, 50.0, &Arr::of(vec![168.0, 96.0, 124.0]), f64::NAN);
        self.f_vl_619_0(14, 3, 50, &Arr::of(vec![212.0, 140.0, 152.0]), f64::NAN);
        i_6964 = 0;;
        'l1: while (i_6964 < 5) {
            ry_6971 = (4 + (i_6964 * 9));;
            self.f_rect_617(0.0, (ry_6971 as f64), 14.0, 8.0, &Arr::of(vec![124.0, 72.0, 104.0]), f64::NAN);
            X_6967 = 0;;
            'l2: while (X_6967 < 13) {
                'c2: {
                    bw_6968 = (2 + i64f(m::floor((r_6966.clone().next() * 3.0))));;
                    bh_6969 = (5 + i64f(m::floor((r_6966.clone().next() * 3.0))));;
                    bc_6970 = self.g_BK_6365.clone().get(i64f(m::floor((r_6966.clone().next() * 8.0))));;
                    bw_2_9928 = bw_6968.min((14 - X_6967));;
                    if (r_6966.clone().next() < 0.08) {
                        X_6967 = (X_6967 + 2);;
                        break 'c2;
                    }
                    if (i_6964 < 2) {
                        bc_6970 = self.f_mix_4(&bc_6970, &Arr::of(vec![168.0, 96.0, 124.0]), 0.45);;
                    }
                    self.f_rect_617((X_6967 as f64), (((ry_6971 + 8) - bh_6969) as f64), (bw_2_9928 as f64), (bh_6969 as f64), &bc_6970, f64::NAN);
                    if (bw_2_9928 > 2) {
                        self.f_hl_618_0(X_6967, ((ry_6971 + 10) - bh_6969), bw_2_9928, &self.f_mix_4(&bc_6970, &Arr::of(vec![255.0, 240.0, 200.0]), 0.5), f64::NAN);
                    }
                    self.f_vl_619_0(((X_6967 + bw_2_9928) - 1), ((ry_6971 + 8) - bh_6969), bh_6969, &self.f_scl_5(&bc_6970, 0.88), f64::NAN);
                    X_6967 = (X_6967 + bw_2_9928);;
                }
            }
            self.f_hl_618_0(0, (ry_6971 + 8), 14, &Arr::of(vec![212.0, 140.0, 152.0]), f64::NAN);
            i_6964 = i_6964 + 1;
        }
        self.f_rect_617(15.0, 9.0, 8.0, 2.0, &Arr::of(vec![200.0, 124.0, 96.0]), f64::NAN);
        self.f_hl_618_0(16, 8, 6, &Arr::of(vec![232.0, 160.0, 112.0]), f64::NAN);
        self.f_px_616_0(18, 7, [248.0, 208.0, 128.0], f64::NAN);
        self.f_px_616_0(19, 7, [248.0, 208.0, 128.0], f64::NAN);
        self.f_rect_617(15.0, 11.0, 8.0, 10.0, &Arr::of(vec![168.0, 92.0, 88.0]), f64::NAN);
        self.f_rect_617(16.0, 11.0, 6.0, 9.0, &Arr::of(vec![255.0, 244.0, 216.0]), f64::NAN);
        self.f_rect_617(16.0, 21.0, 6.0, 30.0, &Arr::of(vec![168.0, 92.0, 88.0]), f64::NAN);
        self.f_vl_619_0(15, 21, 32, &Arr::of(vec![200.0, 124.0, 96.0]), f64::NAN);
        self.f_vl_619_0(22, 21, 32, &Arr::of(vec![140.0, 72.0, 84.0]), f64::NAN);
        self.f_rect_617(17.0, 23.0, 4.0, 17.0, &Arr::of(vec![92.0, 56.0, 84.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[24.0, 0.0], [40.0, 3.0], [40.0, 45.0], [24.0, 48.0]]), &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
        self.f_rect_617(39.0, 2.0, 53.0, 43.0, &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[91.0, 3.0], [108.0, 0.0], [108.0, 48.0], [91.0, 45.0]]), &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
        self.f_rect_617(24.0, 0.0, 84.0, 2.0, &Arr::of(vec![244.0, 220.0, 200.0]), f64::NAN);
        self.f_facet_966([27.0, 3.0, 46.0], [38.0, 4.0, 44.0]);
        self.f_rect_617(42.0, 4.0, 48.0, 40.0, &Arr::<f64>::of(vec![1.0, 2.0, 3.0]), f64::NAN);
        self.f_facet_966([93.0, 4.0, 44.0], [104.0, 3.0, 46.0]);
        (Arr::<[f64; 3]>::of(vec![[42.0, 4.0, 4.0], [42.0, 5.0, 2.0], [42.0, 6.0, 1.0], [86.0, 4.0, 4.0], [88.0, 5.0, 2.0], [89.0, 6.0, 1.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut z_6973: [f64; 3] = b0_;         self.f_hl_618_1(z_6973[0], z_6973[1], z_6973[2], &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
 });
        self.f_hl_618_0(27, 16, 12, &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
        self.f_hl_618_0(99, 16, 6, &Arr::of(vec![255.0, 240.0, 220.0]), f64::NAN);
        self.f_hl_618_0(42, 44, 48, &Arr::of(vec![216.0, 180.0, 176.0]), f64::NAN);
        self.f_vl_619_0(41, 4, 41, &Arr::of(vec![216.0, 180.0, 176.0]), f64::NAN);
        self.f_vl_619_0(90, 4, 41, &Arr::of(vec![216.0, 180.0, 176.0]), f64::NAN);
        self.f_vl_619_0(26, 2, 45, &Arr::of(vec![216.0, 180.0, 176.0]), f64::NAN);
        self.f_vl_619_0(105, 2, 45, &Arr::of(vec![216.0, 180.0, 176.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[24.0, 48.0], [40.0, 45.0], [91.0, 45.0], [108.0, 48.0], [108.0, 50.0], [24.0, 50.0]]), &Arr::of(vec![92.0, 176.0, 180.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[26.0, 48.0], [41.0, 46.0], [90.0, 46.0], [106.0, 48.0]]), &Arr::of(vec![136.0, 208.0, 200.0]), f64::NAN);
        self.f_hl_618_0(24, 49, 84, &Arr::of(vec![60.0, 140.0, 156.0]), f64::NAN);
        self.f_rect_617(24.0, 50.0, 84.0, 5.0, &Arr::of(vec![200.0, 128.0, 144.0]), f64::NAN);
        self.f_hl_618_0(24, 50, 84, &Arr::of(vec![160.0, 92.0, 116.0]), f64::NAN);
        i_2_9924 = 0;;
        'l3: while (i_2_9924 < 5) {
            self.f_rect_617(((27 + (i_2_9924 * 16)) as f64), 52.0, 13.0, 2.0, &Arr::of(vec![220.0, 152.0, 160.0]), f64::NAN);
            i_2_9924 = i_2_9924 + 1;
        }
        self.f_rect_617(43.0, 46.0, 11.0, 2.0, &Arr::of(vec![104.0, 136.0, 200.0]), f64::NAN);
        self.f_hl_618_0(43, 46, 11, &Arr::of(vec![148.0, 176.0, 228.0]), f64::NAN);
        self.f_vl_619_0(53, 46, 2, &Arr::of(vec![255.0, 244.0, 220.0]), f64::NAN);
        self.f_rect_617(44.0, 44.0, 9.0, 2.0, &Arr::of(vec![224.0, 120.0, 112.0]), f64::NAN);
        self.f_hl_618_0(44, 44, 9, &Arr::of(vec![244.0, 160.0, 144.0]), f64::NAN);
        self.f_vl_619_0(44, 44, 2, &Arr::of(vec![255.0, 244.0, 220.0]), f64::NAN);
        self.f_rect_617(108.0, 3.0, 1.0, 50.0, &Arr::of(vec![160.0, 92.0, 116.0]), f64::NAN);
        self.f_rect_617(109.0, 3.0, 19.0, 26.0, &Arr::of(vec![200.0, 120.0, 136.0]), f64::NAN);
        self.f_rect_617(119.0, 11.0, 9.0, 10.0, &Arr::of(vec![248.0, 208.0, 128.0]), f64::NAN);
        self.f_rect_617(120.0, 12.0, 8.0, 8.0, &Arr::of(vec![168.0, 216.0, 228.0]), f64::NAN);
        self.f_rect_617(120.0, 16.0, 8.0, 4.0, &Arr::of(vec![144.0, 192.0, 136.0]), f64::NAN);
        self.f_hl_618_0(122, 15, 6, &Arr::of(vec![144.0, 192.0, 136.0]), f64::NAN);
        self.f_rect_617(108.0, 29.0, 20.0, 2.0, &Arr::of(vec![255.0, 244.0, 236.0]), f64::NAN);
        self.f_hl_618_0(108, 31, 20, &Arr::of(vec![200.0, 168.0, 180.0]), f64::NAN);
        self.f_rect_617(109.0, 32.0, 19.0, 21.0, &Arr::of(vec![236.0, 216.0, 220.0]), f64::NAN);
        self.f_vl_619_0(109, 32, 21, &Arr::of(vec![255.0, 244.0, 236.0]), f64::NAN);
        self.f_hl_618_0(113, 36, 15, &Arr::of(vec![200.0, 168.0, 180.0]), f64::NAN);
        self.f_rect_617(113.0, 37.0, 15.0, 16.0, &Arr::of(vec![108.0, 68.0, 96.0]), f64::NAN);
        self.f_rect_617(114.0, 38.0, 14.0, 15.0, &Arr::of(vec![76.0, 48.0, 80.0]), f64::NAN);
        y_6963 = 53;;
        'l4: while (y_6963 < 64) {
            x_6962 = 0;;
            'l5: while (x_6962 < 128) {
                q_6972 = (((x_6962 - 64) as f64) / (1.0 + (((y_6963 - 53) as f64) * 0.05)));;
                i_3_9925 = i64f(m::floor(((q_6972 / 9.0) + 40.0)));;
                self.f_px_616_0(x_6962, y_6963, (if ((i_3_9925 % 2) != 0) { [232.0, 180.0, 156.0] } else { [224.0, 168.0, 144.0] }), f64::NAN);
                x_6962 = x_6962 + 1;
            }
            y_6963 = y_6963 + 1;
        }
        self.f_hl_618_0(0, 53, 128, &Arr::of(vec![176.0, 120.0, 128.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[26.0, 55.0], [106.0, 55.0], [116.0, 64.0], [16.0, 64.0]]), &Arr::of(vec![76.0, 140.0, 172.0]), f64::NAN);
        y_2_9932 = 56;;
        'l6: while (y_2_9932 < 64) {
            q_3_9935 = (y_2_9932 - 55);;
            self.f_px_616_0((28 - q_3_9935), y_2_9932, [240.0, 208.0, 156.0], f64::NAN);
            self.f_px_616_0((29 - q_3_9935), y_2_9932, [240.0, 208.0, 156.0], f64::NAN);
            self.f_px_616_0((104 + q_3_9935), y_2_9932, [240.0, 208.0, 156.0], f64::NAN);
            self.f_px_616_0((103 + q_3_9935), y_2_9932, [240.0, 208.0, 156.0], f64::NAN);
            y_2_9932 = y_2_9932 + 1;
        }
        self.f_hl_618_0(28, 56, 77, &Arr::of(vec![240.0, 208.0, 156.0]), f64::NAN);
        self.f_hl_618_0(21, 63, 91, &Arr::of(vec![240.0, 208.0, 156.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[46.0, 60.0], [62.0, 57.0], [66.0, 57.0], [82.0, 60.0], [66.0, 62.0], [62.0, 62.0]]), &Arr::of(vec![120.0, 180.0, 196.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[54.0, 60.0], [63.0, 58.0], [65.0, 58.0], [74.0, 60.0], [65.0, 61.0], [63.0, 61.0]]), &Arr::of(vec![232.0, 160.0, 148.0]), f64::NAN);
        self.f_rect_617(108.0, 53.0, 20.0, 3.0, &Arr::of(vec![216.0, 192.0, 204.0]), f64::NAN);
        self.f_hl_618_0(108, 53, 20, &Arr::of(vec![255.0, 244.0, 236.0]), f64::NAN);
    }

    fn f_paintChair_969(&self) {
        let mut b_6974: Arr<f64> = <Arr<f64>>::u();
        let mut l_6975: Arr<f64> = <Arr<f64>>::u();
        let mut d_6976: Arr<f64> = <Arr<f64>>::u();
        let mut k_6977: Arr<f64> = <Arr<f64>>::u();
        let mut k2_6978: Arr<f64> = <Arr<f64>>::u();
        let mut y_6979: i64 = 0;
        let mut y_2_9936: i64 = 0;
        b_6974 = Arr::of(vec![108.0, 132.0, 200.0]);
        l_6975 = Arr::of(vec![144.0, 168.0, 228.0]);
        d_6976 = Arr::of(vec![76.0, 92.0, 160.0]);
        k_6977 = Arr::of(vec![240.0, 140.0, 120.0]);
        k2_6978 = Arr::of(vec![255.0, 240.0, 220.0]);
        self.f_rect_617(3.0, 60.0, 2.0, 2.0, &Arr::of(vec![140.0, 72.0, 84.0]), f64::NAN);
        self.f_rect_617(21.0, 60.0, 2.0, 2.0, &Arr::of(vec![140.0, 72.0, 84.0]), f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[1.0, 41.0], [3.0, 38.0], [9.0, 37.0], [12.0, 39.0], [13.0, 42.0], [12.0, 48.0], [12.0, 60.0], [2.0, 60.0]]), &b_6974, f64::NAN);
        self.f_hl_618_0(4, 37, 6, &l_6975, f64::NAN);
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[9.0, 38.0], [12.0, 38.0], [14.0, 41.0], [14.0, 46.0], [11.0, 49.0], [9.0, 46.0]]), &l_6975, f64::NAN);
        self.f_vl_619_0(9, 40, 8, &d_6976, f64::NAN);
        self.f_rect_617(11.0, 47.0, 11.0, 3.0, &Arr::of(vec![168.0, 188.0, 240.0]), f64::NAN);
        self.f_rect_617(4.0, 50.0, 20.0, 10.0, &b_6974, f64::NAN);
        self.f_hl_618_0(4, 49, 18, &l_6975, f64::NAN);
        self.f_hl_618_0(5, 48, 5, &l_6975, f64::NAN);
        self.f_rect_617(21.0, 49.0, 3.0, 11.0, &l_6975, f64::NAN);
        self.f_rect_617(22.0, 51.0, 1.0, 8.0, &b_6974, f64::NAN);
        self.f_hl_618_0(4, 59, 20, &d_6976, f64::NAN);
        self.f_vl_619_0(2, 42, 17, &d_6976, f64::NAN);
        y_6979 = 47;;
        'l1: while (y_6979 < 58) {
            self.f_hl_618_0(12, y_6979, 7, &(if ((y_6979 % 4) == 1) { k2_6978.clone() } else { k_6977.clone() }), f64::NAN);
            y_6979 = y_6979 + 1;
        }
        self.f_hl_618_0(12, 47, 7, &Arr::of(vec![252.0, 168.0, 152.0]), f64::NAN);
        y_2_9936 = 0;;
        'l2: while (y_2_9936 < 7) {
            self.f_px_616_2((12 + y_2_9936), 58, &k2_6978, f64::NAN);
            y_2_9936 = (y_2_9936 + 2);;
        }
    }

    fn call2(&self, f_: u16) {
        match f_ {
            967 => { self.f_paintRoom_967(); },
            969 => { self.f_paintChair_969(); },
            _ => undef_fn(f_),
        }
    }
}
