// Converted from the JS world "sunflowerfield" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("sunflowerfield.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/349ffcc82a.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("finch", 420.0, 14.0).ok(|q| !q.night && (!q.rain && !q.snow)),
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
    b_: JC<Arr<[f64; 3]>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r), b_: Ld::ld(r) } } }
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
    sf9_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), sf9_: Ld::ld(r) } } }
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
    /// gr am attic beat bmx bp bo bt bw ca cov ct cy cy2 dry el fg1 fg2 fgn fl9 fr ft fw gA gw gx hang hold hp lfl li lnx lt lx lx9 ly ly9 my on px shut smk td torn up west wet wet9 win wn wp wr dph fo ln nk lim clu hol bed
    d: [Cell<f64>; 60],
    x: Extra<f64>,
    ck_: JC<Arr<Arr<f64>>>,
    dp_: JC<Arr<R<S22>>>,
    fA_: JC<R<S23>>,
    fB_: JC<R<S23>>,
    fN_: JC<R<S23>>,
    fb_: JC<Arr<R<S24>>>,
    hd_: JC<Arr<R<S25>>>,
    I_: JC<Ta<f64>>,
    Io_: JC<Ta<f64>>,
    K9_: JC<Arr<Arr<f64>>>,
    kb_: JC<Ta<f32>>,
    pt_: JC<Arr<Arr<f64>>>,
    sp_: JC<Arr<Arr<f64>>>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    tips_: JC<Arr<[f64; 2]>>,
    sfr_: JC<R<S26>>,
    fgs_: JC<Arr<Ta<f32>>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), ck_: Ld::ld(r), dp_: Ld::ld(r), fA_: Ld::ld(r), fB_: Ld::ld(r), fN_: Ld::ld(r), fb_: Ld::ld(r), hd_: Ld::ld(r), I_: Ld::ld(r), Io_: Ld::ld(r), K9_: Ld::ld(r), kb_: Ld::ld(r), pt_: Ld::ld(r), sp_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), tips_: Ld::ld(r), sfr_: Ld::ld(r), fgs_: Ld::ld(r) } } }
static K_S8: [Sym; 60] = [Sym(157), Sym(350), Sym(159), Sym(351), Sym(352), Sym(353), Sym(154), Sym(354), Sym(355), Sym(356), Sym(144), Sym(357), Sym(358), Sym(359), Sym(148), Sym(360), Sym(361), Sym(362), Sym(363), Sym(364), Sym(365), Sym(366), Sym(145), Sym(156), Sym(367), Sym(368), Sym(149), Sym(369), Sym(147), Sym(370), Sym(371), Sym(372), Sym(373), Sym(374), Sym(375), Sym(376), Sym(377), Sym(378), Sym(379), Sym(380), Sym(150), Sym(152), Sym(381), Sym(151), Sym(382), Sym(155), Sym(383), Sym(153), Sym(158), Sym(146), Sym(384), Sym(385), Sym(386), Sym(137), Sym(143), Sym(138), Sym(141), Sym(139), Sym(140), Sym(142)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 157 => Some(0), 350 => Some(1), 159 => Some(2), 351 => Some(3), 352 => Some(4), 353 => Some(5), 154 => Some(6), 354 => Some(7), 355 => Some(8), 356 => Some(9), 144 => Some(10), 357 => Some(11), 358 => Some(12), 359 => Some(13), 148 => Some(14), 360 => Some(15), 361 => Some(16), 362 => Some(17), 363 => Some(18), 364 => Some(19), 365 => Some(20), 366 => Some(21), 145 => Some(22), 156 => Some(23), 367 => Some(24), 368 => Some(25), 149 => Some(26), 369 => Some(27), 147 => Some(28), 370 => Some(29), 371 => Some(30), 372 => Some(31), 373 => Some(32), 374 => Some(33), 375 => Some(34), 376 => Some(35), 377 => Some(36), 378 => Some(37), 379 => Some(38), 380 => Some(39), 150 => Some(40), 152 => Some(41), 381 => Some(42), 151 => Some(43), 382 => Some(44), 155 => Some(45), 383 => Some(46), 153 => Some(47), 158 => Some(48), 146 => Some(49), 384 => Some(50), 385 => Some(51), 386 => Some(52), 137 => Some(53), 143 => Some(54), 138 => Some(55), 141 => Some(56), 139 => Some(57), 140 => Some(58), 142 => Some(59), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S34>>,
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
    t_: Cell<f64>,
    dt_: Cell<f64>,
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
    sa_: Cell<f64>,
    k1_: Cell<f64>,
    k2_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    dw_: Cell<f64>,
    wl_: Cell<f64>,
    b1_: Cell<f64>,
    b2_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    sunv_: Cell<f64>,
    moov_: Cell<f64>,
    vd_: Cell<f64>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    Qq_: JC<Arr<Arr<f64>>>,
    gold_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sq_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    tc_: JC<NMap<Arr<f64>>>,
    Q_: JC<Arr<R<S13>>>,
    PC_: JC<Arr<Arr<Arr<f64>>>>,
    LC_: JC<Arr<Arr<f64>>>,
    RP_: JC<Arr<Arr<f64>>>,
    SDC_: JC<Arr<Arr<f64>>>,
    straw_: JC<Arr<Arr<f64>>>,
    pale_: JC<Arr<f64>>,
    ln1_: JC<Arr<f64>>,
    mid_: JC<Arr<f64>>,
    shd_: JC<Arr<f64>>,
    ln2_: JC<Arr<f64>>,
    rut_: JC<Arr<f64>>,
    dk_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), dw_: Ld::ld(r), wl_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sunv_: Ld::ld(r), moov_: Ld::ld(r), vd_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), Qq_: Ld::ld(r), gold_: Ld::ld(r), sc_: Ld::ld(r), sq_: Ld::ld(r), wt_: Ld::ld(r), tc_: Ld::ld(r), Q_: Ld::ld(r), PC_: Ld::ld(r), LC_: Ld::ld(r), RP_: Ld::ld(r), SDC_: Ld::ld(r), straw_: Ld::ld(r), pale_: Ld::ld(r), ln1_: Ld::ld(r), mid_: Ld::ld(r), shd_: Ld::ld(r), ln2_: Ld::ld(r), rut_: Ld::ld(r), dk_: Ld::ld(r) } } }
pub struct S13 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S14 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S15 {
    /// day dusk night
    d: [JC<R<S14>>; 3],
    x: Extra<R<S14>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(387), Sym(388), Sym(389), Sym(390), Sym(133), Sym(391), Sym(392), Sym(393), Sym(135), Sym(394), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 387 => Some(1), 388 => Some(2), 389 => Some(3), 390 => Some(4), 133 => Some(5), 391 => Some(6), 392 => Some(7), 393 => Some(8), 135 => Some(9), 394 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    a_: Cell<f64>,
    b_: Cell<f64>,
    c_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), c_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    bx_: Cell<f64>,
    bow_: Cell<f64>,
    n_: Cell<f64>,
    m_: Cell<f64>,
    sd_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    fo_: Cell<f64>,
    sw_: Cell<f64>,
    ph_: Cell<f64>,
    th_: Cell<f64>,
    ds_: Cell<f64>,
    tn_: Cell<f64>,
    op_: Cell<f64>,
    miss_: JC<Arr<f64>>,
    lv_: JC<Arr<[f64; 4]>>,
    T_: JC<R<S20>>,
    pt_: JC<Arr<R<S21>>>,
    br_: Cell<f64>,
    i_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), bx_: Ld::ld(r), bow_: Ld::ld(r), n_: Ld::ld(r), m_: Ld::ld(r), sd_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), fo_: Ld::ld(r), sw_: Ld::ld(r), ph_: Ld::ld(r), th_: Ld::ld(r), ds_: Ld::ld(r), tn_: Ld::ld(r), op_: Ld::ld(r), miss_: Ld::ld(r), lv_: Ld::ld(r), T_: Ld::ld(r), pt_: Ld::ld(r), br_: Ld::ld(r), i_: Ld::ld(r) } } }
pub struct S20 {
    m_: Cell<f64>,
    n_: Cell<f64>,
    fp_: JC<Ta<i8>>,
    fn__: JC<Ta<f32>>,
    bp_: JC<Ta<i8>>,
    bn_: JC<Ta<f32>>,
    sh_: JC<Ta<f32>>,
    dx_: JC<Ta<f32>>,
    dy_: JC<Ta<f32>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), n_: Ld::ld(r), fp_: Ld::ld(r), fn__: Ld::ld(r), bp_: Ld::ld(r), bn_: Ld::ld(r), sh_: Ld::ld(r), dx_: Ld::ld(r), dy_: Ld::ld(r) } } }
pub struct S21 {
    a_: Cell<f64>,
    L_: Cell<f64>,
    th_: Cell<f64>,
    l_: Cell<f64>,
    gone_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { a_: Ld::ld(r), L_: Ld::ld(r), th_: Ld::ld(r), l_: Ld::ld(r), gone_: Ld::ld(r) } } }
pub struct S22 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S23 {
    h_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    L_: JC<Ta<f32>>,
    p_: JC<Ta<f32>>,
    up_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), L_: Ld::ld(r), p_: Ld::ld(r), up_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    p_: Cell<f64>,
    at_: Cell<f64>,
    to_: Cell<f64>,
    w_: Cell<f64>,
    e_: Cell<f64>,
    l_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    sh_: Cell<bool>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), p_: Ld::ld(r), at_: Ld::ld(r), to_: Ld::ld(r), w_: Ld::ld(r), e_: Ld::ld(r), l_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), sh_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    cl_: Cell<f64>,
    dry_: Cell<f64>,
    g_: Cell<f64>,
    gv_: Cell<f64>,
    kick_: Cell<f64>,
    cap_: Cell<f64>,
    cw_: Cell<f64>,
    K_: JC<Arr<Arr<f64>>>,
    tp_: JC<Ta<i16>>,
    tm_: Cell<f64>,
    tx_: Cell<f64>,
    len_: JC<Ta<f32>>,
    wilt_: JC<Ta<f32>>,
    wx_: Cell<f64>,
    wy_: Cell<f64>,
    bt_: JC<Ta<f32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), cl_: Ld::ld(r), dry_: Ld::ld(r), g_: Ld::ld(r), gv_: Ld::ld(r), kick_: Ld::ld(r), cap_: Ld::ld(r), cw_: Ld::ld(r), K_: Ld::ld(r), tp_: Ld::ld(r), tm_: Ld::ld(r), tx_: Ld::ld(r), len_: Ld::ld(r), wilt_: Ld::ld(r), wx_: Ld::ld(r), wy_: Ld::ld(r), bt_: Ld::ld(r) } } }
pub struct S26 {
    m_: JC<R<S30>>,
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
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S27 {
    ord: Ord_,
    /// fo nk clu hol lim bed ln
    d: [JC<Arr<f64>>; 7],
    x: Extra<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 7] = [Sym(137), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 137 => Some(0), 138 => Some(1), 139 => Some(2), 140 => Some(3), 141 => Some(4), 142 => Some(5), 143 => Some(6), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S28 {
    /// fo nk clu hol lim bed ln
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 7] = [Sym(137), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 137 => Some(0), 138 => Some(1), 139 => Some(2), 140 => Some(3), 141 => Some(4), 142 => Some(5), 143 => Some(6), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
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
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S30 {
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
    en_: JC<Arr<R<S31>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S31 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S32 {
    _0_: JC<Arr<f64>>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S33 {
    /// k w r t y o
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 6] = [Sym(109), Sym(121), Sym(116), Sym(118), Sym(123), Sym(113)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 109 => Some(0), 121 => Some(1), 116 => Some(2), 118 => Some(3), 123 => Some(4), 113 => Some(5), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S15>,
    g_SKY_KEYS_85: Arr<R<S16>>,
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
    g_NT_4054: Ta<f32>,
    g_IX_6461: R<S17>,
    g_PD_6463: Arr<Arr<[f64; 3]>>,
    g_PU_6464: Arr<Arr<[f64; 3]>>,
    g_PN_6465: Arr<Arr<[f64; 3]>>,
    g_LB0_6468: Arr<Arr<f64>>,
    g_CP_6469: Arr<[f64; 6]>,
    g_NV_6470: Ta<f32>,
    g_HT_6479: NMap<Ta<f32>>,
    g_GT_6482: JC<Ta<u8>>,
    g_GS_6483: JC<Ta<f32>>,
    g_GW_6484: JC<Ta<f32>>,
    g_GG_6485: JC<Ta<f32>>,
    g_GF_6486: JC<Ta<f32>>,
    g_GL_6487: JC<Ta<f32>>,
    g_GH_6488: JC<Ta<f32>>,
    g_GU_6489: JC<Ta<i16>>,
    g_CH_6490: JC<Arr<R<S18>>>,
    g_WL_6500: Ta<f32>,
    g_WB_6501: Ta<f32>,
    g_SO_6505: NMap<Arr<Sym>>,
    g_SH_6506: NMap<Arr<Sym>>,
    g_SD_6507: NMap<Arr<Sym>>,
    g_SW_6508: NMap<Arr<Sym>>,
    g_SE_6509: NMap<Arr<Sym>>,
    g_HB9_6511: Arr<R<S19>>,
    g_TOPS_6514: Ta<i16>,
    g_PLN_6515: Ta<f32>,
    g_LKT_6523: Arr<[f64; 2]>,
    g_NKX_6524: [f64; 4],
    g_NKY_6525: [f64; 4],
    g_PCH_6535: Arr<[f64; 2]>,
    g_PCR_6536: Arr<[f64; 2]>,
    g_FCO_6537: Arr<R<S32>>,
    g_FNO_6538: Arr<[f64; 3]>,
    g_BSIT_6539: Arr<Arr<Sym>>,
    g_BFLY_6540: Arr<Arr<Sym>>,
    g_BOX_6541: [f64; 3],
    g_BOY_6542: [f64; 3],
    g_FLK_6546: Arr<[f64; 3]>,
    g_RATE_6551: [f64; 6],
    g_VEL_6552: [f64; 6],
    g_LN_6553: [f64; 6],
    g_SUN9_6559: Arr<f64>,
    g_MOO9_6560: Arr<f64>,
    g_SUNV_6561: Arr<f64>,
    g_MOOV_6562: Arr<f64>,
    g_FWS_6563: Arr<f64>,
    g_WIN_6564: Arr<f64>,
    g_GUS_6565: Arr<f64>,
    g_GAP_6566: Arr<f64>,
    g_COV_6567: Arr<f64>,
    g_DRY_6568: Arr<f64>,
    g_HNG_6569: Arr<f64>,
    g_SHT_6570: Arr<f64>,
    g_SMK_6571: Arr<f64>,
    g_HOW_6572: R<S27>,
    g_HRT_6573: R<S28>,
    g_NSH_6574: Arr<f64>,
    g_FP_6581: Arr<Arr<f64>>,
    g_FS_6582: Arr<Arr<f64>>,
    g_RBQ_6584: Arr<[f64; 3]>,
    g_FY_6590: Arr<f64>,
    g_PW_6591: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "sunflowerfield";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_NT_4054: Ld::ld(r), g_IX_6461: Ld::ld(r), g_PD_6463: Ld::ld(r), g_PU_6464: Ld::ld(r), g_PN_6465: Ld::ld(r), g_LB0_6468: Ld::ld(r), g_CP_6469: Ld::ld(r), g_NV_6470: Ld::ld(r), g_HT_6479: Ld::ld(r), g_GT_6482: Ld::ld(r), g_GS_6483: Ld::ld(r), g_GW_6484: Ld::ld(r), g_GG_6485: Ld::ld(r), g_GF_6486: Ld::ld(r), g_GL_6487: Ld::ld(r), g_GH_6488: Ld::ld(r), g_GU_6489: Ld::ld(r), g_CH_6490: Ld::ld(r), g_WL_6500: Ld::ld(r), g_WB_6501: Ld::ld(r), g_SO_6505: Ld::ld(r), g_SH_6506: Ld::ld(r), g_SD_6507: Ld::ld(r), g_SW_6508: Ld::ld(r), g_SE_6509: Ld::ld(r), g_HB9_6511: Ld::ld(r), g_TOPS_6514: Ld::ld(r), g_PLN_6515: Ld::ld(r), g_LKT_6523: Ld::ld(r), g_NKX_6524: Ld::ld(r), g_NKY_6525: Ld::ld(r), g_PCH_6535: Ld::ld(r), g_PCR_6536: Ld::ld(r), g_FCO_6537: Ld::ld(r), g_FNO_6538: Ld::ld(r), g_BSIT_6539: Ld::ld(r), g_BFLY_6540: Ld::ld(r), g_BOX_6541: Ld::ld(r), g_BOY_6542: Ld::ld(r), g_FLK_6546: Ld::ld(r), g_RATE_6551: Ld::ld(r), g_VEL_6552: Ld::ld(r), g_LN_6553: Ld::ld(r), g_SUN9_6559: Ld::ld(r), g_MOO9_6560: Ld::ld(r), g_SUNV_6561: Ld::ld(r), g_MOOV_6562: Ld::ld(r), g_FWS_6563: Ld::ld(r), g_WIN_6564: Ld::ld(r), g_GUS_6565: Ld::ld(r), g_GAP_6566: Ld::ld(r), g_COV_6567: Ld::ld(r), g_DRY_6568: Ld::ld(r), g_HNG_6569: Ld::ld(r), g_SHT_6570: Ld::ld(r), g_SMK_6571: Ld::ld(r), g_HOW_6572: Ld::ld(r), g_HRT_6573: Ld::ld(r), g_NSH_6574: Ld::ld(r), g_FP_6581: Ld::ld(r), g_FS_6582: Ld::ld(r), g_RBQ_6584: Ld::ld(r), g_FY_6590: Ld::ld(r), g_PW_6591: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1022(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8560: i64 = 0;
        let mut k_3_8561: i64 = 0;
        let mut k_4_8562: i64 = 0;
        let mut i_2_8563: i64 = 0;
        let mut i_3_8564: i64 = 0;
        let mut i_4_8565: i64 = 0;
        let mut p_2_8570: i64 = 0;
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
        i_2_8563 = 0;;
        'l2: while (i_2_8563 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8563 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8563 = i_2_8563 + 1;
        }
        i_3_8564 = 0;;
        'l3: while (i_3_8564 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8564 = i_3_8564 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8565 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8565 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8565 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8565; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8565, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8565, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8560 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8565; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8560) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8561 = (H_3761.geti(i_4_8565) - p_3765);;
                    k_4_8562 = (if (k_3_8561 < (-1)) { 0 } else { (if (k_3_8561 < 0) { 1 } else { (if (k_3_8561 == 0) { 2 } else { (if (k_3_8561 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8570 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8565; let t6 = self.f_sym_594((4096 + (((p_2_8570 * 5) + k_4_8562) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7414: Arr<f64> = <Arr<f64>>::u();
        c_2_7414 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7414.get(0));
        g_341 = self.f_lin_9(c_2_7414.get(1));
        b_342 = self.f_lin_9(c_2_7414.get(2));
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
        let mut l_2_7415: f64 = f64::NAN;
        let mut m_2_7416: f64 = f64::NAN;
        let mut s_2_7417: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7415 = ((l_347 * l_347) * l_347);;
        m_2_7416 = ((m_348 * m_348) * m_348);;
        s_2_7417 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7415) - (3.3077115913 * m_2_7416)) + (0.2309699292 * s_2_7417))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7415) + (2.6097574011 * m_2_7416)) - (0.3413193965 * s_2_7417))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7415) - (0.7034186147 * m_2_7416)) + (1.707614701 * s_2_7417))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S16>> = <Arr<R<S16>>>::u();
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
        let mut T_816: R<S14> = <R<S14>>::u();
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), dw_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), sunv_: Cell::new(f64::NAN), moov_: Cell::new(f64::NAN), vd_: Cell::new(f64::NAN), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), Qq_: JC::new(<Arr<Arr<f64>>>::u()), gold_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sq_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), tc_: JC::new(<NMap<Arr<f64>>>::u()), Q_: JC::new(<Arr<R<S13>>>::u()), PC_: JC::new(<Arr<Arr<Arr<f64>>>>::u()), LC_: JC::new(<Arr<Arr<f64>>>::u()), RP_: JC::new(<Arr<Arr<f64>>>::u()), SDC_: JC::new(<Arr<Arr<f64>>>::u()), straw_: JC::new(<Arr<Arr<f64>>>::u()), pale_: JC::new(<Arr<f64>>::u()), ln1_: JC::new(<Arr<f64>>::u()), mid_: JC::new(<Arr<f64>>::u()), shd_: JC::new(<Arr<f64>>::u()), ln2_: JC::new(<Arr<f64>>::u()), rut_: JC::new(<Arr<f64>>::u()), dk_: Cell::new(f64::NAN) }) };
    }

    fn f_figures_1001(&self, k_7230: &R<S12>) {
        k_7230.fl_.set(0.5);;
        k_7230.k1_.set(0.5);;
        k_7230.k2_.set(0.5);;
        k_7230.nW_.set(0.5);;
        k_7230.uW_.set(0.5);;
        k_7230.dw_.set(0.5);;
        k_7230.wl_.set(0.0);;
        k_7230.b1_.set(0.5);;
        k_7230.b2_.set(0.5);;
        k_7230.lx_.set(0.5);;
        k_7230.ly_.set(0.5);;
        k_7230.sunv_.set(0.5);;
        k_7230.moov_.set(0.5);;
        k_7230.vd_.set(0.5);;
        k_7230.A1_.set(<Arr<f64>>::u());;
        k_7230.A2_.set(<Arr<f64>>::u());;
        k_7230.Qq_.set(<Arr<Arr<f64>>>::u());;
        k_7230.gold_.set(<Arr<f64>>::u());;
        k_7230.sc_.set(<Arr<f64>>::u());;
        k_7230.sq_.set(<Arr<f64>>::u());;
        k_7230.wt_.set(<Arr<f64>>::u());;
        k_7230.tc_.set(<NMap<Arr<f64>>>::u());;
        k_7230.Q_.set(<Arr<R<S13>>>::u());;
        k_7230.PC_.set(<Arr<Arr<Arr<f64>>>>::u());;
        k_7230.LC_.set(<Arr<Arr<f64>>>::u());;
        k_7230.RP_.set(<Arr<Arr<f64>>>::u());;
        k_7230.SDC_.set(<Arr<Arr<f64>>>::u());;
        k_7230.straw_.set(<Arr<Arr<f64>>>::u());;
        k_7230.pale_.set(<Arr<f64>>::u());;
        k_7230.ln1_.set(<Arr<f64>>::u());;
        k_7230.mid_.set(<Arr<f64>>::u());;
        k_7230.shd_.set(<Arr<f64>>::u());;
        k_7230.ln2_.set(<Arr<f64>>::u());;
        k_7230.rut_.set(<Arr<f64>>::u());;
    }

    fn f_N1_667(&self, x_4455: f64) -> f64 {
        let l_g_NT_4054 = self.g_NT_4054.sl();
        let mut x_4455 = x_4455;
        let mut i_4456: i64 = 0;
        let mut f_4457: f64 = f64::NAN;
        let mut a_4458: f64 = f64::NAN;
        x_4455 = (x_4455 * 8.0);;
        i_4456 = i64f(m::floor(x_4455));
        f_4457 = (x_4455 - (i_4456 as f64));
        a_4458 = l_g_NT_4054.get((i32i(i_4456) & i32i(2047)));
        return (a_4458 + ((l_g_NT_4054.get((i32i((i_4456 + 1)) & i32i(2047))) - a_4458) * f_4457));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_windex_958_0(&self, x_6737: i64, y_6738: i64) -> i64 {
        return self.f_clamp_2_1((i32f((((x_6737 as f64) - (((y_6738 - 34) as f64) * 1.3)) + 50.0)) | i32i(0)), 0, (330 - 1));
    }

    fn f_n2_944(&self, x_6597: f64, y_6598: f64) -> f64 {
        let l_g_NV_6470 = self.g_NV_6470.sl();
        let mut i_6599: i64 = 0;
        let mut j_6600: i64 = 0;
        let mut f_6601: f64 = f64::NAN;
        let mut g_6602: f64 = f64::NAN;
        let mut a_6603: i64 = 0;
        let mut b_6604: i64 = 0;
        let mut c_6605: i64 = 0;
        let mut d_6606: i64 = 0;
        let mut p_6607: f64 = f64::NAN;
        let mut q_6608: f64 = f64::NAN;
        let mut f_2_9520: f64 = f64::NAN;
        let mut g_2_9521: f64 = f64::NAN;
        i_6599 = i64f(m::floor(x_6597));
        j_6600 = i64f(m::floor(y_6598));
        f_6601 = (x_6597 - (i_6599 as f64));
        g_6602 = (y_6598 - (j_6600 as f64));
        f_2_9520 = ((f_6601 * f_6601) * (3.0 - (2.0 * f_6601)));;
        g_2_9521 = ((g_6602 * g_6602) * (3.0 - (2.0 * g_6602)));;
        a_6603 = i32i(i32i((i32i(j_6600) & i32i(31))) << (5 & 31));
        b_6604 = i32i(i32i((i32i((j_6600 + 1)) & i32i(31))) << (5 & 31));
        c_6605 = (i32i(i_6599) & i32i(31));
        d_6606 = (i32i((i_6599 + 1)) & i32i(31));
        p_6607 = l_g_NV_6470.get((a_6603 + c_6605));
        q_6608 = l_g_NV_6470.get((b_6604 + c_6605));
        p_6607 = (p_6607 + ((l_g_NV_6470.get((a_6603 + d_6606)) - p_6607) * f_2_9520));;
        q_6608 = (q_6608 + ((l_g_NV_6470.get((b_6604 + d_6606)) - q_6608) * f_2_9520));;
        return (p_6607 + ((q_6608 - p_6607) * g_2_9521));
    }

    fn f_lanec_955(&self, y_6726: f64) -> f64 {
        let mut t_6727: f64 = f64::NAN;
        t_6727 = ((y_6726 - 37.0) / 26.0);
        return ((51.0 - (((13.0 * t_6727) * (1.0 - t_6727)) * 1.6)) - (5.0 * t_6727));
    }

    fn f_lanew_956(&self, y_6728: f64) -> f64 {
        let mut t_6729: f64 = f64::NAN;
        t_6729 = m::max(0.0, ((y_6728 - 36.5) / 26.0));
        return (0.8 + (m::pow(t_6729, 1.15) * 13.5));
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7560: f64 = f64::NAN;
        n_2_7560 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7560 - (i64f(m::floor(n_2_7560)) as f64));
    }

    fn f_close9_957(&self, x_6730: f64, y_6731: f64, s_6732: f64) -> bool {
        let mut i_6733: i64 = 0;
        let mut h_6734: R<S19> = <R<S19>>::u();
        let mut a_6735: f64 = f64::NAN;
        let mut b_6736: f64 = f64::NAN;
        if ((((x_6730 > 80.0) && (x_6730 < 97.0)) && (y_6731 > 37.0)) && (y_6731 < 52.0)) {
            return true;
        }
        i_6733 = 0;;
        'l1: while (i_6733 < 4) {
            h_6734 = self.g_HB9_6511.get(i_6733);;
            a_6735 = (x_6730 - h_6734.x_.get());;
            b_6736 = (y_6731 - h_6734.y_.get());;
            if (((a_6735 * a_6735) + (b_6736 * b_6736)) < (((h_6734.r_.get() + (s_6732 * 0.5)) + 1.0) * ((h_6734.r_.get() + (s_6732 * 0.5)) + 1.0))) {
                return true;
            }
            if (((i_6733 != 1) && (y_6731 > h_6734.y_.get())) && (m::abs((x_6730 - h_6734.bx_.get())) < ((s_6732 * 0.5) + 2.0))) {
                return true;
            }
            i_6733 = i_6733 + 1;
        }
        return false;
    }

    fn f_place_959(&self) {
        let mut x_6739: i64 = 0;
        let mut y_6740: i64 = 0;
        let mut i_6741: i64 = 0;
        let mut j_6742: i64 = 0;
        let mut r_6743: f64 = f64::NAN;
        let mut f_6744: f64 = f64::NAN;
        let mut d_6745: f64 = f64::NAN;
        let mut h1_6746: i64 = 0;
        let mut h2_6747: i64 = 0;
        let mut h3_6748: i64 = 0;
        let mut c_6749: f64 = f64::NAN;
        let mut w_6750: f64 = f64::NAN;
        let mut u_6751: f64 = f64::NAN;
        let mut e_6752: f64 = f64::NAN;
        let mut ys_6753: [f64; 7] = <[f64; 7]>::u();
        let mut sz_6754: [f64; 7] = <[f64; 7]>::u();
        let mut n_6755: i64 = 0;
        let mut x_2_9581: f64 = f64::NAN;
        let mut y_3_9586: f64 = f64::NAN;
        let mut u_2_9590: f64 = f64::NAN;
        let mut r_3_9595: i64 = 0;
        let mut d_3_9598: f64 = f64::NAN;
        if self.g_GT_6482.get().some() {
            return;
        }
        self.g_GT_6482.set(Ta::<u8>::new(8192.0));;
        self.g_GS_6483.set(Ta::<f32>::new(8192.0));;
        self.g_GW_6484.set(Ta::<f32>::new(8192.0));;
        self.g_GG_6485.set(Ta::<f32>::new(8192.0));;
        self.g_GF_6486.set(Ta::<f32>::new(8192.0));;
        self.g_GL_6487.set(Ta::<f32>::new(8192.0));;
        self.g_GH_6488.set(Ta::<f32>::new(8192.0));;
        self.g_GU_6489.set(Ta::<i16>::new(8192.0));;
        x_6739 = 0;;
        'l1: while (x_6739 < 128) {
            h1_6746 = i64f(m::round(((((30.6 - (4.2 * m::exp((-(m::sq((((x_6739 - 12) as f64) / 15.0))))))) - (5.4 * m::exp((-(m::sq((((x_6739 - 80) as f64) / 17.0))))))) - (2.4 * m::exp((-(m::sq((((x_6739 - 122) as f64) / 12.0))))))) - (self.f_N1_667((((x_6739 as f64) * 0.02) + 7.0)) * 1.2))));;
            h2_6747 = i64f(m::round(((((33.6 - (3.4 * m::exp((-(m::sq((((x_6739 - 60) as f64) / 17.0))))))) - (2.6 * m::exp((-(m::sq((((x_6739 - 106) as f64) / 18.0))))))) - (1.6 * m::exp((-(m::sq((((x_6739 - 4) as f64) / 14.0))))))) - self.f_N1_667((((x_6739 as f64) * 0.03) + 21.0)))));;
            h3_6748 = i64f(m::round((36.4 - (1.6 * m::exp((-(m::sq((((x_6739 - 49) as f64) / 15.0)))))))));;
            y_6740 = h1_6746.min(h2_6747);;
            'l2: while (y_6740 < 64) {
                'c2: {
                    i_6741 = ((y_6740 * 128) + x_6739);;
                    { let t0 = self.g_GU_6489.get(); let t1 = i_6741; let t2 = self.f_windex_958_0(x_6739, y_6740); t0.seti(t1, t2); };
                    { let t3 = self.g_GS_6483.get(); let t4 = i_6741; let t5 = ((self.f_n2_944(((x_6739 as f64) * 0.11), ((y_6740 as f64) * 0.27)) * 0.6) + (self.f_n2_944((((x_6739 as f64) * 0.33) + 9.0), ((y_6740 as f64) * 0.6)) * 0.3)); t3.set(t4, t5); };
                    { let t6 = self.g_GW_6484.get(); let t7 = i_6741; let t8 = self.f_n2_944((((x_6739 as f64) * 0.09) + 4.0), (((y_6740 as f64) * 0.3) + 8.0)); t6.set(t7, t8); };
                    c_6749 = self.f_lanec_955(((y_6740 as f64) + 0.5));;
                    w_6750 = self.f_lanew_956(((y_6740 as f64) + 0.5));;
                    u_6751 = ((((x_6739 as f64) + 0.5) - c_6749) / w_6750);;
                    if ((y_6740 < 37) && (y_6740 < h3_6748)) {
                        self.g_GT_6482.r().seti(i_6741, (if (y_6740 >= h2_6747) { 2 } else { 1 }));;
                        break 'c2;
                    }
                    if (y_6740 < 37) {
                        self.g_GT_6482.r().seti(i_6741, 3);;
                        break 'c2;
                    }
                    if (m::abs(u_6751) < 1.0) {
                        self.g_GT_6482.r().seti(i_6741, 6);;
                        e_6752 = m::abs(u_6751);;
                        self.g_GH_6488.r().set(i_6741, (if (e_6752 < 0.22) { 0.62 } else { (if (e_6752 < 0.38) { 0.42 } else { (if (e_6752 < 0.7) { 0.14 } else { (if (e_6752 < 0.86) { 0.5 } else { 0.8 }) }) }) }));;
                        if (y_6740 < 42) {
                            self.g_GH_6488.r().set(i_6741, 0.55);;
                        }
                        self.g_GL_6487.r().set(i_6741, u_6751);;
                        break 'c2;
                    }
                    if (m::abs((((x_6739 as f64) + 0.5) - c_6749)) < ((w_6750 + 0.8) + (((y_6740 - 37) as f64) * 0.06))) {
                        self.g_GT_6482.r().seti(i_6741, 7);;
                        break 'c2;
                    }
                    if (y_6740 < 38) {
                        self.g_GT_6482.r().seti(i_6741, 4);;
                        break 'c2;
                    }
                    self.g_GT_6482.r().seti(i_6741, 5);;
                    j_6742 = 0;;
                    'l3: while (j_6742 < 4) {
                        r_6743 = (((((x_6739 as f64) + 0.125) + ((j_6742 as f64) * 0.25)) - 51.0) / ((((y_6740 as f64) + 0.5) - 33.6) * 0.62));;
                        f_6744 = (r_6743 - (i64f(m::floor(r_6743)) as f64));;
                        if (f_6744 < 0.34) {
                            { let t9 = self.g_GG_6485.get(); let t10 = i_6741; let t11 = t9.get(t10); let t12 = (t11 + 0.25); t9.set(t10, t12);  };
                        } else {
                            if (f_6744 < 0.56) {
                                { let t13 = self.g_GL_6487.get(); let t14 = i_6741; let t15 = t13.get(t14); let t16 = (t15 + 0.25); t13.set(t14, t16);  };
                            } else {
                                if (f_6744 > 0.8) {
                                    { let t17 = self.g_GF_6486.get(); let t18 = i_6741; let t19 = t17.get(t18); let t20 = (t19 + 0.25); t17.set(t18, t20);  };
                                }
                            }
                        }
                        j_6742 = j_6742 + 1;
                    }
                    d_6745 = self.f_clamp_2_0((((44 - y_6740) as f64) / 5.0), 0, 1);;
                    { let t21 = self.g_GG_6485.get(); let t22 = i_6741; let t23 = m::max((self.g_GG_6485.r().get(i_6741) * (0.25 + (0.75 * d_6745))), (0.5 * self.f_clamp_2_0((((40 - y_6740) as f64) / 2.0), 0, 1))); t21.set(t22, t23); };
                    u_2_9590 = self.f_clamp_2_0((((49 - y_6740) as f64) / 8.0), 0, 1);;
                    { let t24 = self.g_GF_6486.get(); let t25 = i_6741; let t26 = t24.get(t25); let t27 = (t26 * (1.0 - (0.75 * u_2_9590))); t24.set(t25, t27);  };
                    { let t28 = self.g_GG_6485.get(); let t29 = i_6741; let t30 = t28.get(t29); let t31 = (t30 + (((0.3 - self.g_GG_6485.r().get(i_6741)) * 0.6) * u_2_9590)); t28.set(t29, t31);  };
                    { let t32 = self.g_GL_6487.get(); let t33 = i_6741; let t34 = t32.get(t33); let t35 = (t34 * (1.0 - (0.6 * u_2_9590))); t32.set(t33, t35);  };
                    { let t36 = self.g_GL_6487.get(); let t37 = i_6741; let t38 = ((self.g_GL_6487.r().get(i_6741) * 0.8) + ((1.0 - d_6745) * (if (self.f_n2_944((((x_6739 as f64) * 0.2) + 3.0), ((y_6740 as f64) * 0.4)) > 0.58) { 0.4 } else { 0.0 }))); t36.set(t37, t38); };
                }
                y_6740 = y_6740 + 1;
            }
            x_6739 = x_6739 + 1;
        }
        self.g_CH_6490.set(Arr::<R<S18>>::of(vec![]));;
        ys_6753 = [40.2, 42.0, 44.3, 47.2, 50.8, 55.4, 61.0];
        sz_6754 = [1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0];
        n_6755 = 0;;
        'l4: while (n_6755 < 7) {
            r_3_9595 = (-7);;
            'l5: while (r_3_9595 < 9) {
                'c5: {
                    d_3_9598 = ((vg(&ys_6753, n_6755) - 33.6) * 0.62);;
                    x_2_9581 = ((51.0 + (((r_3_9595 as f64) + 0.17) * d_3_9598)) + (((self.f_hsh_84_0((((r_3_9595 as f64) * 7.1) + ((n_6755 * 13) as f64))) - 0.5) * d_3_9598) * 0.12));;
                    y_3_9586 = (vg(&ys_6753, n_6755) + ((self.f_hsh_84_0((((r_3_9595 as f64) * 3.3) + ((n_6755 * 5) as f64))) - 0.5) * (if (n_6755 > 3) { 1.6 } else { 0.6 })));;
                    if ((((x_2_9581 < -2.0) || (x_2_9581 > 130.0)) || (m::abs((x_2_9581 - self.f_lanec_955(y_3_9586))) < ((self.f_lanew_956(y_3_9586) + (vg(&sz_6754, n_6755) * 0.5)) + 0.8))) || (((n_6755 > 2) || ((x_2_9581 > 80.0) && (x_2_9581 < 97.0))) && self.f_close9_957(x_2_9581, y_3_9586, vg(&sz_6754, n_6755)))) {
                        break 'c5;
                    }
                    let _ = self.g_CH_6490.get().push({ let t39: f64 = (x_2_9581 + 0.000001); let t40: f64 = (y_3_9586 + 0.000001); let t41: f64 = vg(&sz_6754, n_6755); let t42: f64 = self.f_hsh_84_0((((r_3_9595 as f64) * 11.3) + ((n_6755 as f64) * 3.7))); let t43: f64 = self.f_hsh_84_0((((r_3_9595 as f64) * 5.9) + ((n_6755 as f64) * 8.1))); let t44: f64 = self.f_hsh_84_0((((r_3_9595 as f64) * 2.3) + ((n_6755 as f64) * 6.7))); let t45: f64 = (n_6755 as f64); R::new(S18 { x_: Cell::new(t39), y_: Cell::new(t40), s_: Cell::new(t41), a_: Cell::new(t42), b_: Cell::new(t43), c_: Cell::new(t44), n_: Cell::new(t45) }) });
                }
                r_3_9595 = r_3_9595 + 1;
            }
            n_6755 = n_6755 + 1;
        }
    }

    fn f_bakehead_969(&self, h_6844: &R<S19>) {
        let mut R_6845: f64 = f64::NAN;
        let mut m_6846: i64 = 0;
        let mut n_6847: i64 = 0;
        let mut i_6848: i64 = 0;
        let mut j_6849: i64 = 0;
        let mut x_6850: f64 = f64::NAN;
        let mut y_6851: f64 = f64::NAN;
        let mut d_6852: f64 = f64::NAN;
        let mut an_6853: f64 = f64::NAN;
        let mut l_6854: i64 = 0;
        let mut p_6855: f64 = f64::NAN;
        let mut a_6856: f64 = f64::NAN;
        let mut q_6857: f64 = f64::NAN;
        let mut w_6858: f64 = f64::NAN;
        let mut L_6859: f64 = f64::NAN;
        let mut W0_6860: f64 = f64::NAN;
        let mut r0_6861: f64 = f64::NAN;
        let mut T_6862: R<S20> = <R<S20>>::u();
        let mut a_3_9649: f64 = f64::NAN;
        R_6845 = h_6844.r_.get();
        m_6846 = (i64f(m::ceil((R_6845 * 1.3))) * 2);
        n_6847 = ((m_6846 * 2) + 1);
        r0_6861 = (R_6845 * 0.3);
        T_6862 = {  let t0 = R::new(S20 { m_: Cell::new((m_6846 as f64)), n_: Cell::new((n_6847 as f64)), fp_: JC::new(Ta::<i8>::new(((n_6847 * n_6847) as f64))), fn__: JC::new(Ta::<f32>::new(((n_6847 * n_6847) as f64))), bp_: JC::new(Ta::<i8>::new(((n_6847 * n_6847) as f64))), bn_: JC::new(Ta::<f32>::new(((n_6847 * n_6847) as f64))), sh_: JC::new(Ta::<f32>::new(((n_6847 * n_6847) as f64))), dx_: JC::new(Ta::<f32>::new(60.0)), dy_: JC::new(Ta::<f32>::new(60.0)) }); h_6844.T_.set(t0.clone()); t0 };
        let _ = T_6862.fp_.r().fill(-1.0, f64::NAN, f64::NAN);
        let _ = T_6862.bp_.r().fill(-1.0, f64::NAN, f64::NAN);
        h_6844.pt_.set(Arr::<R<S21>>::of(vec![]));;
        l_6854 = 0;;
        'l1: while (l_6854 < 2) {
            p_6855 = 0.0;;
            'l2: while (p_6855 < (if (l_6854 != 0) { h_6844.m_.get() } else { h_6844.n_.get() })) {
                a_6856 = ((((p_6855 + (if (l_6854 != 0) { 0.5 } else { 0.0 })) + ((self.f_hsh_84_0((((p_6855 * 3.1) + h_6844.sd_.get()) + ((l_6854 * 50) as f64))) - 0.5) * 0.5)) / (if (l_6854 != 0) { h_6844.m_.get() } else { h_6844.n_.get() })) * 6.283185307179586);;
                let _ = h_6844.pt_.get().push({ let t1: f64 = a_6856; let t2: f64 = ((if (l_6854 != 0) { 0.93 } else { 0.98 }) + ((self.f_hsh_84_0((((p_6855 * 7.7) + h_6844.sd_.get()) + ((l_6854 * 9) as f64))) - 0.5) * 0.26)); let t3: f64 = self.f_hsh_84_0((((p_6855 * 2.9) + (h_6844.sd_.get() * 1.3)) + ((l_6854 * 31) as f64))); let t4: f64 = (l_6854 as f64); let t9: f64 = ({ let t5 = ({ let t6 = !(l_6854 != 0); if t6 { ({ let x_ = p_6855; h_6844.miss_.r().index_by(|y| *y == x_) } >= 0) } else { t6 } } as i64); if (t5 != 0) { t5 } else { { let t7 = { let t8 = l_6854; if (t8 != 0) { (({ let x_ = p_6855; h_6844.miss_.r().index_by(|y| *y == x_) } >= 0) as i64) } else { t8 } }; if (t7 != 0) { ((self.f_hsh_84_0((p_6855 + h_6844.sd_.get())) > 0.4) as i64) } else { t7 } } } } as f64); R::new(S21 { a_: Cell::new(t1), L_: Cell::new(t2), th_: Cell::new(t3), l_: Cell::new(t4), gone_: Cell::new(t9) }) });
                p_6855 = p_6855 + 1.0;
            }
            l_6854 = l_6854 + 1;
        }
        h_6844.pt_.get().for_each(|b0_: R<S21>, b1_: i64| { let mut P_6863: R<S21> = b0_; let mut z_6864: i64 = b1_;         T_6862.dx_.r().set(z_6864, m::cos(P_6863.a_.get()));;
        T_6862.dy_.r().set(z_6864, m::sin(P_6863.a_.get()));;
 });
        j_6849 = (-m_6846);;
        'l3: while (j_6849 <= m_6846) {
            i_6848 = (-m_6846);;
            'l4: while (i_6848 <= m_6846) {
                x_6850 = ((i_6848 as f64) / 2.0);;
                y_6851 = ((j_6849 as f64) / 2.0);;
                d_6852 = m::sqrt(((x_6850 * x_6850) + (y_6851 * y_6851)));;
                an_6853 = m::atan2(y_6851, x_6850);;
                if (d_6852 < r0_6861) {
                    d_6852 = r0_6861;;
                }
                h_6844.pt_.get().for_each(|b0_: R<S21>, b1_: i64| { let mut P_6865: R<S21> = b0_; let mut z_6866: i64 = b1_;         let mut c_6867: i64 = 0;
        let mut F_6868: Ta<i8> = <Ta<i8>>::u();
        let mut N_6869: Ta<f32> = <Ta<f32>>::u();
        let mut s_6870: f64 = f64::NAN;
        a_3_9649 = (an_6853 - P_6865.a_.get());;
        a_3_9649 = (a_3_9649 - ((i64f(m::round((a_3_9649 / 6.283185307179586))) as f64) * 6.283185307179586));;
        if (m::abs(a_3_9649) > 0.9) {
            return;
        }
        q_6857 = m::abs((d_6852 * m::sin(a_3_9649)));;
        W0_6860 = (((((std::f64::consts::PI * R_6845) * 0.6) / (if tr(P_6865.l_.get()) { h_6844.m_.get() } else { h_6844.n_.get() })) * (if tr(P_6865.l_.get()) { 1.1 } else { 0.98 })) + 0.25);;
        L_6859 = 0.34;;
        'l5: while (L_6859 < 1.32) {
            'c5: {
                p_6855 = ((d_6852 - r0_6861) / ((R_6845 * L_6859) - r0_6861));;
                if (p_6855 > 1.0) {
                    break 'c5;
                }
                w_6858 = (W0_6860 * m::pow(m::sin((3.141592653589793 * (0.3 + (0.7 * p_6855)))), 0.75));;
                if (q_6857 <= w_6858) {
                    break 'l5;
                }
            }
            L_6859 = (L_6859 + 0.03);;
        }
        if (L_6859 >= 1.32) {
            return;
        }
        c_6867 = ((((j_6849 + m_6846) * n_6847) + i_6848) + m_6846);
        F_6868 = (if tr(P_6865.l_.get()) { T_6862.bp_.get() } else { T_6862.fp_.get() });
        N_6869 = (if tr(P_6865.l_.get()) { T_6862.bn_.get() } else { T_6862.fn__.get() });
        s_6870 = (L_6859 + (q_6857 * 0.09));;
        if ((F_6868.geti(c_6867) < 0) || (s_6870 < N_6869.get(c_6867))) {
            F_6868.seti(c_6867, z_6866);;
            N_6869.set(c_6867, s_6870);;
            if !tr(P_6865.l_.get()) {
                T_6862.sh_.r().set(c_6867, ((((if (a_3_9649 > 0.0) { (-1) } else { 1 }) as f64) * m::min(1.0, (q_6857 / 1.2))) + (if (p_6855 < 0.45) { (-0.8) } else { 0.2 })));;
            }
        }
 });
                i_6848 = i_6848 + 1;
            }
            j_6849 = j_6849 + 1;
        }
        h_6844.br_.set(((i64f(m::round(((R_6845 * 0.7) + 1.0))) as f64) / 6.283185307179586));;
    }

    fn f_heroes0_972(&self) {
        if !(self.g_HB9_6511.at(0).T_.get()).some() {
            self.g_HB9_6511.clone().for_each(|b0_: R<S19>, b1_: i64| { self.f_bakehead_969(&b0_); });
        }
    }

    fn f_begin_1015(&self, c_7341: &R<S9>, k_7342: &R<S12>, on_7343: f64) -> R<S8> {
        let mut S_7344: R<S8> = <R<S8>>::u();
        let mut i_7345: Sym = Sym(0);
        let mut i_3_9865: i64 = 0;
        let mut i_4_9866: i64 = 0;
        S_7344 = { let t0: f64 = 1e-9; let t1: f64 = 1e-9; let t2: f64 = 1e-9; let t3: f64 = 1e-9; let t4: f64 = 48.5; let t5: f64 = (-0.6); let t6: f64 = (if ((on_7343 < 2.0) || (on_7343 == 10.0)) { 1.9 } else { (if (on_7343 < 4.0) { 1.01 } else { 1e-9 }) }); let t7: f64 = (-1.01); let t8: f64 = 1e-9; let t9: f64 = 99.5; let t10: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t11: f64 = (self.g_COV_6567.getf(on_7343) + 1e-9); let t12: f64 = 99.5; let t13: f64 = 0.0; let t14: f64 = 0.5; let t15: Arr<R<S22>> = <Arr<R<S22>>>::u(); let t16: f64 = (self.g_DRY_6568.getf(on_7343) + 1e-9); let t17: f64 = (k_7342.el_.get() + 1e-9); let t18: R<S23> = <R<S23>>::u(); let t19: R<S23> = <R<S23>>::u(); let t20: R<S23> = <R<S23>>::u(); let t21: Arr<R<S24>> = Arr::<R<S24>>::of(vec![]); let t22: f64 = f64::NAN; let t23: f64 = f64::NAN; let t24: f64 = 0.0; let t25: f64 = 1e-9; let t26: f64 = 0.0; let t27: f64 = 19.5; let t28: f64 = (self.g_FWS_6563.getf(on_7343) + 1e-9); let t29: f64 = (self.g_GUS_6565.getf(on_7343) + 1e-9); let t30: f64 = 1.5; let t31: f64 = 300.5; let t32: f64 = (self.g_HNG_6569.getf(on_7343) + 1e-9); let t33: Arr<R<S25>> = Arr::<R<S25>>::of(vec![]); let t34: f64 = 72.5; let t35: f64 = (if (on_7343 == 7.0) { 0.6 } else { 1e-9 }); let t36: Ta<f64> = Ta::<f64>::new(6.0); let t37: Ta<f64> = Ta::<f64>::new(6.0); let t38: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t39: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); let t40: f64 = 1e-9; let t41: f64 = 0.0; let t42: f64 = 2.6; let t43: f64 = 1e-9; let t44: f64 = 59.5; let t45: f64 = 1e-9; let t46: f64 = 12.5; let t47: f64 = 1e-9; let t48: f64 = 27.5; let t49: f64 = on_7343; let t50: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t51: f64 = 52.5; let t52: f64 = 1e-9; let t53: f64 = self.g_SMK_6571.getf(on_7343); let t54: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t55: f64 = 0.0; let t56: f64 = (if (on_7343 == 11.0) { (1.0 + 1e-9) } else { (if (on_7343 == 7.0) { 0.45 } else { 1e-9 }) }); let t57: f64 = 0.01; let t58: Ta<f64> = Ta::<f64>::new(12.0); let t59: Ta<f64> = Ta::<f64>::new(12.0); let t60: f64 = 1e-9; let t61: f64 = 1e-9; let t62: f64 = (if (((on_7343 == 5.0) || (on_7343 == 6.0)) || (on_7343 == 11.0)) { 1.0 } else { 1e-9 }); let t63: f64 = 1e-9; let t64: f64 = self.g_WIN_6564.getf(on_7343); let t65: f64 = 0.01; let t66: f64 = 0.2; R::new(S8 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t16), Cell::new(t17), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t34), Cell::new(t35), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t60), Cell::new(t61), Cell::new(t62), Cell::new(t63), Cell::new(t64), Cell::new(t65), Cell::new(t66), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), ck_: JC::new(t10), dp_: JC::new(t15), fA_: JC::new(t18), fB_: JC::new(t19), fN_: JC::new(t20), fb_: JC::new(t21), hd_: JC::new(t33), I_: JC::new(t36), Io_: JC::new(t37), K9_: JC::new(t38), kb_: JC::new(t39), pt_: JC::new(t50), sp_: JC::new(t54), v_: JC::new(t58), w_: JC::new(t59), tips_: JC::new(<Arr<[f64; 2]>>::u()), sfr_: JC::new(<R<S26>>::u()), fgs_: JC::new(<Arr<Ta<f32>>>::u()) }) };
        c_7341.st_.r().sf9_.set(S_7344.clone());;
        { let t70 = S_7344.w_.get(); let t71 = on_7343; let t72 = { let t67 = S_7344.v_.get(); let t68 = on_7343; let t69 = 1; t67.setif(t68, t69); t69 }; t70.setif(t71, t72); };
        S_7344.d[42].set(((if (k_7342.el_.get() > 0.36) { 0 } else { (if (k_7342.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64));;
        S_7344.d[40].set((m::max(self.g_SHT_6570.getf(on_7343), (if (S_7344.d[42].get() == 2.0) { self.g_NSH_6574.getf(on_7343) } else { 0.0 })) + 1e-9));;
        let t73 = self.g_HOW_6572.clone();
        'l1: for k_ in t73.ord.keys(&[Sym(137), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143)]) {
            let on_ = match k_ { _ => t73.dg(k_).some() };
            if !on_ { continue; }
            i_7345 = k_;
                S_7344.ds(i_7345, (self.g_HOW_6572.dg(i_7345).getf(on_7343) + 1e-9));;
        }
        S_7344.tips_.set(Arr::<[f64; 2]>::of(vec![]));;
        S_7344.d[52].set(0.01);;
        if (S_7344.d[42].get() == 2.0) {
            S_7344.d[6].set(1e-9);;
        } else {
            S_7344.d[37].set(44.5);;
        }
        i_3_9865 = 0;;
        'l2: while (i_3_9865 < 4) {
            self.g_HB9_6511.at(i_3_9865).i_.set((i_3_9865 as f64));;
            let _ = S_7344.hd_.r().push(R::new(S25 { x_: Cell::new((self.g_HB9_6511.at(i_3_9865).x_.get() + 0.000001)), y_: Cell::new((self.g_HB9_6511.at(i_3_9865).y_.get() + 0.000001)), fx_: Cell::new(0.01), fy_: Cell::new(0.01), cl_: Cell::new(S_7344.d[40].get()), dry_: Cell::new(1e-9), g_: Cell::new(1e-9), gv_: Cell::new(1e-9), kick_: Cell::new(1e-9), cap_: Cell::new((1.0 - 1e-9)), cw_: Cell::new((3.5 + ((i_3_9865 as f64) * 5.3))), K_: JC::new(<Arr<Arr<f64>>>::u()), tp_: JC::new(<Ta<i16>>::u()), tm_: Cell::new(0.0), tx_: Cell::new(0.0), len_: JC::new(Ta::<f32>::new(40.0)), wilt_: JC::new(Ta::<f32>::new(40.0)), wx_: Cell::new(f64::NAN), wy_: Cell::new(f64::NAN), bt_: JC::new(<Ta<f32>>::u()) }));
            i_3_9865 = i_3_9865 + 1;
        }
        i_4_9866 = 0;;
        'l3: while (i_4_9866 < 3) {
            let _ = S_7344.fb_.r().push(R::new(S24 { x_: Cell::new(140.5), y_: Cell::new(10.5), p_: Cell::new(1.01), at_: Cell::new(-1.0), to_: Cell::new(-1.0), w_: Cell::new(1.5), e_: Cell::new(0.1), l_: Cell::new(-1.0), fx_: Cell::new(0.5), fy_: Cell::new(0.5), sh_: Cell::new(false) }));
            i_4_9866 = i_4_9866 + 1;
        }
        return S_7344.clone();
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_go9_1003_0(&self, S_7238: &R<S8>, k_7239: &R<S12>, n_7240: Sym, to_7241: f64, r_7242: f64, d_7243: f64) {
        if (S_7238.d[11].get() > d_7243) {
            { let t0 = n_7240; let t1 = S_7238.dg(t0); let t2 = (t1 + self.f_clamp_2_2((to_7241 - S_7238.dg(n_7240)), ((-r_7242) * k_7239.dt_.get()), (r_7242 * k_7239.dt_.get()))); S_7238.ds(t0, t2);  };
        }
    }

    fn f_go9_1003_1(&self, S_7238: &R<S8>, k_7239: &R<S12>, n_7240: Sym, to_7241: f64, r_7242: f64, d_7243: i64) {
        if (S_7238.d[11].get() > (d_7243 as f64)) {
            { let t0 = n_7240; let t1 = S_7238.dg(t0); let t2 = (t1 + self.f_clamp_2_2((to_7241 - S_7238.dg(n_7240)), ((-r_7242) * k_7239.dt_.get()), (r_7242 * k_7239.dt_.get()))); S_7238.ds(t0, t2);  };
        }
    }

    fn f_go9_1003_2(&self, S_7238: &R<S8>, k_7239: &R<S12>, n_7240: Sym, to_7241: i64, r_7242: f64, d_7243: i64) {
        if (S_7238.d[11].get() > (d_7243 as f64)) {
            { let t0 = n_7240; let t1 = S_7238.dg(t0); let t2 = (t1 + self.f_clamp_2_2(((to_7241 as f64) - S_7238.dg(n_7240)), ((-r_7242) * k_7239.dt_.get()), (r_7242 * k_7239.dt_.get()))); S_7238.ds(t0, t2);  };
        }
    }

    fn f_clock_1004(&self, k_7244: &R<S12>, S_7245: &R<S8>, on_7246: f64, fresh_7247: bool) {
        let mut t_7248: f64 = f64::NAN;
        let mut i_7249: i64 = 0;
        let mut v_7250: f64 = f64::NAN;
        let mut td_7251: i64 = 0;
        let mut need_7252: bool = false;
        let mut e_7253: f64 = f64::NAN;
        let mut w_7254: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9821: Sym = Sym(0);
        let mut v_2_9822: f64 = f64::NAN;
        t_7248 = k_7244.t_.get();
        e_7253 = (1.0 - m::exp(((-k_7244.dt_.get()) * 0.5)));
        w_7254 = S_7245.w_.get();
        i_7249 = 0;;
        'l1: while (i_7249 < 12) {
            { let t0 = S_7245.v_.get(); let t1 = i_7249; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7249 as f64) == on_7246) { 1 } else { 0 }) as f64) - S_7245.v_.r().get(i_7249)) * e_7253)); t0.set(t1, t3);  };
            { let t4 = i_7249; let t5 = w_7254.get(t4); let t6 = (t5 + ((S_7245.v_.r().get(i_7249) - w_7254.get(i_7249)) * e_7253)); w_7254.set(t4, t6);  };
            i_7249 = i_7249 + 1;
        }
        {  let t7 = S_7245.d[15].get(); let t8 = (t7 + ((k_7244.el_.get() - S_7245.d[15].get()) * (1.0 - m::exp(((-k_7244.dt_.get()) * 0.35))))); S_7245.d[15].set(t8);  };
        k_7244.el_.set(S_7245.d[15].get());;
        td_7251 = (if (k_7244.el_.get() > (if (S_7245.d[42].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7244.el_.get() > (if (S_7245.d[42].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7251 as f64) != S_7245.d[42].get()) {
            S_7245.d[42].set((td_7251 as f64));;
            S_7245.d[9].set(0.0);;
        }
        {  let t9 = self.f_clamp_2_2(((k_7244.el_.get() - 0.12) / 0.5), 0.0, 1.0); k_7244.dw_.set(t9); };
        if (k_7244.dw_.get() > 0.996) {
            k_7244.dw_.set(1.0);;
        }
        if (k_7244.dw_.get() < 0.004) {
            k_7244.dw_.set(0.0);;
        }
        {  let t10 = (if (k_7244.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7244.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7244.nW_.set(t10); };
        if (k_7244.nW_.get() > 0.996) {
            k_7244.nW_.set(1.0);;
        }
        k_7244.uW_.set(((1.0 - k_7244.dw_.get()) - k_7244.nW_.get()));;
        k_7244.lx_.set(((((-0.7) * k_7244.dw_.get()) - (0.88 * k_7244.uW_.get())) + (0.6 * k_7244.nW_.get())));;
        k_7244.ly_.set(((((-0.72) * k_7244.dw_.get()) + (0.3 * k_7244.uW_.get())) - (0.5 * k_7244.nW_.get())));;
        S_7245.d[34].set(k_7244.lx_.get());;
        S_7245.d[36].set(k_7244.ly_.get());;
        {  let t11 = S_7245.d[44].get(); let t12 = (t11 + (k_7244.dt_.get() * ((0.03 + (w_7254.get(2) * 0.05)) + (w_7254.get(11) * 0.06)))); S_7245.d[44].set(t12);  };
        self.f_go9_1003_0(&S_7245, &k_7244, Sym(144), self.g_COV_6567.getf(on_7246), 0.075, (if ((on_7246 > 7.0) && (on_7246 < 10.0)) { 6.0 } else { 2.5 }));
        self.f_go9_1003_0(&S_7245, &k_7244, Sym(145), self.g_FWS_6563.getf(on_7246), 0.09, (if (self.g_FWS_6563.getf(on_7246) > 0.2) { 4.5 } else { 3.0 }));
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(146), self.g_WIN_6564.getf(on_7246), 0.16, 0);
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(147), (if (on_7246 == 7.0) { 0.6 } else { 0.0 }), (if (on_7246 == 7.0) { 0.05 } else { 0.09 }), (if (on_7246 == 7.0) { 4 } else { 2 }));
        self.f_go9_1003_0(&S_7245, &k_7244, Sym(148), self.g_DRY_6568.getf(on_7246), 0.072, (if ((on_7246 > 7.0) && (on_7246 < 10.0)) { 0.6 } else { 3.0 }));
        self.f_go9_1003_0(&S_7245, &k_7244, Sym(149), self.g_HNG_6569.getf(on_7246), 0.1, 1.5);
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(150), m::max(self.g_SHT_6570.getf(on_7246), (k_7244.nW_.get() * self.g_NSH_6574.getf(on_7246))), 0.12, 0);
        let t13 = self.g_HOW_6572.clone();
        'l2: for k_ in t13.ord.keys(&[Sym(137), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143)]) {
            let on_ = match k_ { _ => t13.dg(k_).some() };
            if !on_ { continue; }
            i_2_9821 = k_;
                self.f_go9_1003_1(&S_7245, &k_7244, i_2_9821, self.g_HOW_6572.dg(i_2_9821).getf(on_7246), self.g_HRT_6573.dg(i_2_9821), (if (i_2_9821 == Sym(140)) { 3 } else { 1 }));
        }
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(151), (if (on_7246 == 11.0) { 1.0 } else { (if (on_7246 == 7.0) { 0.45 } else { 0.0 }) }), 0.06, 2);
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(152), self.g_SMK_6571.getf(on_7246), 0.1, 1);
        self.f_go9_1003_2(&S_7245, &k_7244, Sym(153), (if (((on_7246 == 5.0) || (on_7246 == 6.0)) || (on_7246 == 11.0)) { 1 } else { 0 }), 0.09, 3);
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(154), (if ((((on_7246 == 0.0) || (on_7246 == 1.0)) || (on_7246 == 10.0)) && (k_7244.nW_.get() < 0.1)) { 1.9 } else { ((if ((on_7246 == 2.0) || (on_7246 == 3.0)) { 1 } else { 0 }) as f64) }), 0.16, 3);
        v_7250 = (k_7244.uW_.get() * self.g_HOW_6572.d[0].r().getf(on_7246));;
        if fresh_7247 {
            S_7245.d[45].set(v_7250);;
        }
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(155), v_7250, 0.12, 0);
        v_2_9822 = ((0.72 + (0.4 * m::sin((t_7248 * 0.55)))) + (0.16 * m::sin(((t_7248 * 1.27) + 1.0))));;
        {  let t14 = S_7245.d[50].get(); let t15 = (t14 + (k_7244.dt_.get() * (0.55 + (S_7245.d[49].get() * 1.6)))); S_7245.d[50].set(t15);  };
        S_7245.d[1].set(((0.2 * m::min(1.0, (S_7245.d[49].get() * 6.0))) + ((S_7245.d[49].get() * 1.5) * v_2_9822)));;
        {  let t16 = S_7245.d[25].get(); let t17 = (t16 + (k_7244.dt_.get() * (34.0 + (30.0 * S_7245.d[49].get())))); S_7245.d[25].set(t17);  };
        if (S_7245.d[25].get() > 420.0) {
            {  let t18 = S_7245.d[24].get(); let t19 = (t18 - k_7244.dt_.get()); S_7245.d[24].set(t19);  };
            if (S_7245.d[24].get() < 0.0) {
                S_7245.d[25].set(-30.0);;
                S_7245.d[24].set((self.g_GAP_6566.getf(on_7246) - 5.0));;
            }
        }
        self.f_go9_1003_1(&S_7245, &k_7244, Sym(156), self.g_GUS_6565.getf(on_7246), 0.3, 0);
        S_7245.d[3].set((w_7254.get(6) * (0.5 + (0.5 * m::sin((t_7248 * 9.0))))));;
        {  let t20 = S_7245.d[51].get(); let t21 = (t20 + ((k_7244.dt_.get() * m::min(2.0, ((0.35 + (S_7245.d[49].get() * 1.7)) + ((S_7245.d[23].get() * 0.4) * m::exp((-(m::sq(((S_7245.d[25].get() - 90.0) / 60.0))))))))) * (1.0 - (0.7 * w_7254.get(4))))); S_7245.d[51].set(t21);  };
        if (S_7245.d[51].get() > 6.283185307179586) {
            {  let t22 = S_7245.d[51].get(); let t23 = (t22 - 6.283185307179586); S_7245.d[51].set(t23);  };
        }
        {  let t24 = S_7245.d[19].get(); let t25 = (t24 + (k_7244.dt_.get() * (1.6 + (S_7245.d[22].get() * 2.6)))); S_7245.d[19].set(t25);  };
        {  let t26 = S_7245.d[5].get(); let t27 = (t26 + (k_7244.dt_.get() * (0.07 + (0.05 * w_7254.get(11))))); S_7245.d[5].set(t27);  };
        S_7245.d[4].set((60.0 + (44.0 * m::sin(S_7245.d[5].get()))));;
        {  let t28 = S_7245.d[37].get(); let t29 = (t28 + (if (k_7244.nW_.get() > 0.5) { (((17.0 - (2.0 * w_7254.get(7))) - S_7245.d[37].get()) * (1.0 - m::exp(((-k_7244.dt_.get()) * 0.075)))) } else { ((36.0 - S_7245.d[37].get()) * (1.0 - m::exp(((-k_7244.dt_.get()) * 0.4)))) })); S_7245.d[37].set(t29);  };
        self.f_go9_1003_2(&S_7245, &k_7244, Sym(157), (if ((on_7246 != 10.0) && (w_7254.get(10) > 0.02)) { 1 } else { 0 }), (if (on_7246 == 10.0) { 0.3 } else { (if (w_7254.get(10) > 0.02) { 0.13 } else { 9.0 }) }), 0);
        {  let t30 = S_7245.d[39].get(); let t31 = (t30 + (k_7244.dt_.get() * 7.0)); S_7245.d[39].set(t31);  };
        if (S_7245.d[39].get() > 118.0) {
            {  let t32 = S_7245.d[39].get(); let t33 = (t32 - 104.0); S_7245.d[39].set(t33);  };
        }
        need_7252 = ((((((S_7245.d[42].get() > 0.0) || (on_7246 == 5.0)) || (on_7246 == 6.0)) || (on_7246 == 11.0)) || (on_7246 == 8.0)) || (on_7246 == 4.0));;
        if fresh_7247 {
            S_7245.d[48].set(((if need_7252 { 1 } else { 0 }) as f64));;
            S_7245.d[2].set(((if (S_7245.d[42].get() == 2.0) { 1 } else { 0 }) as f64));;
        }
        if (S_7245.d[9].get() > 3.0) {
            self.f_go9_1003_2(&S_7245, &k_7244, Sym(158), (if need_7252 { 1 } else { 0 }), 0.45, 0);
        }
        if (S_7245.d[9].get() > 5.0) {
            self.f_go9_1003_2(&S_7245, &k_7244, Sym(159), (if (S_7245.d[42].get() == 2.0) { 1 } else { 0 }), 0.4, 0);
        }
    }

    fn f_winds_960(&self, k_6756: &R<S12>, S_6757: &R<S8>) {
        let l_g_WL_6500 = self.g_WL_6500.sl();
        let l_g_WB_6501 = self.g_WB_6501.sl();
        let mut i_6758: i64 = 0;
        let mut a_6759: f64 = f64::NAN;
        let mut s_6760: f64 = f64::NAN;
        let mut u_6761: f64 = f64::NAN;
        let mut g_6762: f64 = f64::NAN;
        let mut A_6763: f64 = f64::NAN;
        let mut a_2_9599: f64 = f64::NAN;
        g_6762 = (0.12 + (S_6757.d[49].get() * 0.5));
        A_6763 = S_6757.d[23].get();
        i_6758 = 0;;
        'l1: while (i_6758 < 330) {
            a_6759 = (((i_6758 as f64) - S_6757.d[25].get()) / ((if ((i_6758 as f64) > S_6757.d[25].get()) { 9 } else { 30 }) as f64));;
            a_2_9599 = (m::exp(((-a_6759) * a_6759)) * A_6763);;
            s_6760 = ((m::sin(((S_6757.d[50].get() * 1.9) - ((i_6758 as f64) * 0.085))) * 0.6) + (m::sin((((S_6757.d[50].get() * 1.25) - ((i_6758 as f64) * 0.043)) + 2.0)) * 0.4));;
            l_g_WL_6500.set(i_6758, (((s_6760 * g_6762) + (S_6757.d[49].get() * 0.4)) + a_2_9599));;
            u_6761 = ((self.f_clamp_2_0(((s_6760 - 0.35) * 1.9), 0, 1) * (0.2 + (0.5 * m::min(1.0, (S_6757.d[49].get() * 1.4))))) + (a_2_9599 * 0.7));;
            l_g_WB_6501.set(i_6758, (m::min(0.75, u_6761) * (1.0 - (0.8 * S_6757.d[10].get()))));;
            i_6758 = i_6758 + 1;
        }
    }

    fn f_tints_1002(&self, k_7231: &R<S12>, w_7232: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7233: i64 = 0;
        let mut j_7234: i64 = 0;
        let mut n_7235: i64 = 0;
        let mut q_7236: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7237: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        Q_7237 = Arr::<Arr<f64>>::of(vec![]);
        j_7234 = 0;;
        'l1: while (j_7234 < 18) {
            q_7236 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 1e-7; q_7236.set(2, t2); t2 }; q_7236.set(1, t1); t1 }; q_7236.set(0, t0); };
            i_7233 = 0;;
            'l2: while (i_7233 < 12) {
                if (w_7232.get(i_7233) > 0.002) {
                    n_7235 = 0;;
                    'l3: while (n_7235 < 3) {
                        { let t3 = n_7235; let t4 = q_7236.get(t3); let t5 = (t4 + (w_7232.get(i_7233) * (((vg(&self.g_PD_6463.at(i_7233).at(j_7234), n_7235) * k_7231.dw_.get()) + (vg(&self.g_PU_6464.at(i_7233).at(j_7234), n_7235) * k_7231.uW_.get())) + (vg(&self.g_PN_6465.at(i_7233).at(j_7234), n_7235) * k_7231.nW_.get())))); q_7236.set(t3, t5);  };
                        n_7235 = n_7235 + 1;
                    }
                }
                i_7233 = i_7233 + 1;
            }
            Q_7237.set(j_7234, q_7236.clone());;
            j_7234 = j_7234 + 1;
        }
        return Q_7237.clone();
    }

    fn f_mix_615(&self, a_4136: &Arr<f64>, b_4137: &Arr<f64>, t_4138: f64) -> Arr<f64> {
        let mut a_4136 = a_4136.clone();
        let mut b_4137 = b_4137.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4136.get(0) + ((b_4137.get(0) - a_4136.get(0)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(1) + ((b_4137.get(1) - a_4136.get(1)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(2) + ((b_4137.get(2) - a_4136.get(2)) * t_4138)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4196: &R<S12>, d_4197: &Arr<f64>, u_4198: &Arr<f64>, n_4199: &Arr<f64>) -> Arr<f64> {
        return (if (k_4196.el_.get() >= 0.12) { self.f_mix_615(&u_4198, &d_4197, self.f_clamp_2_2(((k_4196.el_.get() - 0.12) / 0.5), 0.0, 1.0)) } else { self.f_mix_615(&n_4199, &u_4198, self.f_clamp_2_2(((k_4196.el_.get() + 0.4) / 0.5), 0.0, 1.0)) });
    }

    fn f_ramp_642(&self, st_4297: &Arr<Arr<f64>>, n_4298: f64) -> Arr<Arr<f64>> {
        let mut o_4299: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4300: i64 = 0;
        let mut t_4301: f64 = f64::NAN;
        let mut j_4302: i64 = 0;
        o_4299 = Arr::<Arr<f64>>::of(vec![]);
        i_4300 = 0;;
        'l1: while (i_4300 < 16) {
            t_4301 = (((i_4300 as f64) / 15.0) * ((st_4297.len() - 1) as f64));
            j_4302 = (st_4297.len() - 2).min(i64f(m::floor(t_4301)));
            let _ = o_4299.clone().push(self.f_mix_615(&st_4297.get(j_4302), &st_4297.get((j_4302 + 1)), (t_4301 - (j_4302 as f64))));
            i_4300 = i_4300 + 1;
        }
        return o_4299.clone();
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7412: Arr<f64> = <Arr<f64>>::u();
        c_2_7412 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7412.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7412.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7412.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_T6_730(&self, k_4795: &R<S12>, d_4796: &Arr<f64>) -> Arr<f64> {
        let mut q_4797: Arr<f64> = <Arr<f64>>::u();
        q_4797 = (if (k_4795.nW_.get() < 1.0) { self.f_mix_615(&self.f_scl_5(&d_4796, k_4795.b1_.get()), &k_4795.A1_.get(), 0.32) } else { d_4796.clone() });
        if (k_4795.nW_.get() > 0.0) {
            q_4797 = self.f_mix_615(&q_4797, &self.f_mix_615(&self.f_scl_5(&d_4796, k_4795.b2_.get()), &k_4795.A2_.get(), 0.38), k_4795.nW_.get());;
        }
        return (if (k_4795.dw_.get() > 0.0) { self.f_mix_615(&q_4797, &d_4796, k_4795.dw_.get()) } else { q_4797.clone() });
    }

    fn f_T5_729(&self, k_4793: &R<S12>, d_4794: &Arr<f64>) -> Arr<f64> {
        if (k_4793.dw_.get() >= 1.0) {
            return self.f_C_1(&d_4794);
        }
        if (true || !k_4793.tc_.get().some()) {
            return self.f_T6_730(&k_4793, &d_4794);
        }
        return { let t0 = k_4793.tc_.r().get(ckey(&d_4794.clone().slice(f64::NAN, f64::NAN).arr3())); if t0.some() { t0 } else { { let t1 = k_4793.tc_.get(); let t2 = d_4794.clone(); let t3 = self.f_T6_730(&k_4793, &d_4794); t1.set(ckey(&t2.slice(f64::NAN, f64::NAN).arr3()), t3.clone()); t3 } } };
    }

    fn f_nq_750(&self, k_4994: &R<S12>, q_4995: &Arr<f64>) -> Arr<f64> {
        return (if ((k_4994.wl_.get() > 0.0) && (k_4994.dw_.get() < 1.0)) { self.f_mix_615(&self.f_T5_729(&k_4994, &q_4995), &self.f_mix_615(&self.f_scl_5(&q_4995, 0.96), &Arr::of(vec![255.0, 156.0, 76.0]), 0.14), (k_4994.wl_.get() * (1.0 - k_4994.dw_.get()))) } else { self.f_T5_729(&k_4994, &q_4995) });
    }

    fn f_hues_1005(&self, k_7255: &R<S12>, S_7256: &R<S8>, w_7257: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7258: i64 = 0;
        let mut v_7259: f64 = f64::NAN;
        let mut Q_7260: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7261: Arr<f64> = <Arr<f64>>::u();
        let mut b_7262: f64 = f64::NAN;
        let mut m_7263: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_7264: i64 = 0;
        let mut i_2_9823: i64 = 0;
        let mut v_2_9824: Arr<f64> = <Arr<f64>>::u();
        Q_7260 = {  let t0 = self.f_tints_1002(&k_7255, &w_7257); k_7255.Qq_.set(t0.clone()); t0 };
        {  let t1 = {  let t2 = {  let t3 = {  let t4 = 1e-7; k_7255.moov_.set(t4); t4 }; k_7255.sunv_.set(t3); t3 }; k_7255.k2_.set(t2); t2 }; k_7255.k1_.set(t1); };
        i_7258 = 0;;
        'l1: while (i_7258 < 12) {
            {  let t5 = k_7255.k1_.get(); let t6 = (t5 + ((w_7257.get(i_7258) * self.g_SUN9_6559.get(i_7258)) * k_7255.uW_.get())); k_7255.k1_.set(t6);  };
            {  let t7 = k_7255.k2_.get(); let t8 = (t7 + ((w_7257.get(i_7258) * self.g_MOO9_6560.get(i_7258)) * k_7255.nW_.get())); k_7255.k2_.set(t8);  };
            {  let t9 = k_7255.sunv_.get(); let t10 = (t9 + (w_7257.get(i_7258) * self.g_SUNV_6561.get(i_7258))); k_7255.sunv_.set(t10);  };
            {  let t11 = k_7255.moov_.get(); let t12 = (t11 + (w_7257.get(i_7258) * self.g_MOOV_6562.get(i_7258))); k_7255.moov_.set(t12);  };
            i_7258 = i_7258 + 1;
        }
        {  let t13 = self.f_mix_615(&Arr::of(vec![255.0, 208.0, 112.0]), &Q_7260.get(6), 0.35); k_7255.gold_.set(t13); };
        {  let t14 = self.f_mix_615(&Q_7260.get(17), &Q_7260.get(4), 0.35); k_7255.A1_.set(t14); };
        {  let t15 = self.f_mix_615(&self.f_mix_615(&Q_7260.get(17), &Q_7260.get(5), 0.42), &Arr::of(vec![76.0, 100.0, 176.0]), 0.25); k_7255.A2_.set(t15); };
        k_7255.b1_.set(1.0);;
        k_7255.b2_.set((((0.84 + (0.1 * w_7257.get(9))) + (0.12 * w_7257.get(10))) + (0.06 * w_7257.get(11))));;
        k_7255.wl_.set(0.0);;
        k_7255.tc_.set(<NMap<Arr<f64>>>::of());;
        {  let t16 = self.f_T3_624(&k_7255, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7255.wt_.set(t16); };
        {  let t17 = self.f_mix_615(&self.f_T3_624(&k_7255, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 236.0, 232.0]), &Arr::of(vec![212.0, 226.0, 255.0])), &Q_7260.get(5), 0.16); k_7255.sc_.set(t17); };
        {  let t18 = self.f_mix_615(&k_7255.sc_.get(), &Q_7260.get(17), 0.24); k_7255.sq_.set(t18); };
        k_7255.Q_.set(Arr::<R<S13>>::of(vec![]));;
        {  let t19 = self.f_mix_615(&self.f_mix_615(&Q_7260.get(9), &Arr::of(vec![228.0, 240.0, 232.0]), 0.62), &Q_7260.get(17), (0.12 + (0.3 * k_7255.nW_.get()))); k_7255.pale_.set(t19); };
        v_7259 = (k_7255.dw_.get() * (((((0.08 * w_7257.get(3)) + (0.12 * w_7257.get(5))) + (0.28 * w_7257.get(6))) + (0.12 * w_7257.get(8))) + (0.28 * w_7257.get(11))));;
        k_7255.vd_.set((if (v_7259 > 0.004) { v_7259 } else { 0.0 }));;
        a_7261 = self.f_mix_615(&Q_7260.get(14), &Q_7260.get(17), 0.45);;
        {  let t20 = self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![a_7261.clone(), Q_7260.get(14), self.f_mix_615(&Q_7260.get(14), &Q_7260.get(13), 0.6), Q_7260.get(13), self.f_mix_615(&Q_7260.get(13), &Q_7260.get(12), 0.6), Q_7260.get(12), self.f_mix_615(&Q_7260.get(12), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35)]), f64::NAN); k_7255.RP_.set(t20); };
        {  let t21 = Arr::<Arr<f64>>::of(vec![Q_7260.get(9), Q_7260.get(10), Q_7260.get(11), self.f_mix_615(&Q_7260.get(9), &Q_7260.get(12), 0.4)]); k_7255.LC_.set(t21); };
        v_2_9824 = self.f_mix_615(&Q_7260.get(15), &Q_7260.get(13), 0.42);;
        {  let t22 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&v_2_9824, &Q_7260.get(12), 0.25), self.f_mix_615(&v_2_9824, &Q_7260.get(14), 0.35), self.f_mix_615(&Q_7260.get(14), &Q_7260.get(17), 0.42), self.f_mix_615(&v_2_9824, &Q_7260.get(12), 0.5)]); k_7255.straw_.set(t22); };
        {  let t23 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&self.f_nq_750(&k_7255, &Arr::of(vec![100.0, 48.0, 64.0])), &Q_7260.get(17), 0.12), self.f_mix_615(&self.f_nq_750(&k_7255, &Arr::of(vec![156.0, 84.0, 64.0])), &Q_7260.get(17), 0.05), self.f_nq_750(&k_7255, &Arr::of(vec![208.0, 140.0, 80.0]))]); k_7255.SDC_.set(t23); };
        if (S_7256.d[14].get() > 0.02) {
            i_2_9823 = 0;;
            'l2: while (i_2_9823 < 3) {
                { let t24 = k_7255.SDC_.get(); let t25 = i_2_9823; let t26 = self.f_mix_615(&k_7255.SDC_.r().get(i_2_9823), &self.f_nq_750(&k_7255, &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![92.0, 64.0, 80.0]), Arr::of(vec![140.0, 100.0, 96.0]), Arr::of(vec![184.0, 140.0, 120.0])])).get(i_2_9823)), S_7256.d[14].get()); t24.set(t25, t26); };
                i_2_9823 = i_2_9823 + 1;
            }
        }
        k_7255.PC_.set(Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![])]));;
        n_7264 = 0;;
        'l3: while (n_7264 < 3) {
            m_7263 = k_7255.PC_.r().get(n_7264);;
            b_7262 = (if (n_7264 == 1) { 0.3 } else { 0.0 });;
            {  let t27 = self.f_mix_615(&Q_7260.get(12), &Arr::of(vec![255.0, 255.0, 255.0]), b_7262); m_7263.set(80, t27); };
            {  let t28 = self.f_mix_615(&Q_7260.get(13), &Q_7260.get(12), (b_7262 * 2.0)); m_7263.set(112, t28); };
            {  let t29 = self.f_mix_615(&Q_7260.get(14), &Q_7260.get(13), (0.45 + b_7262)); m_7263.set(100, t29); };
            {  let t30 = (if (n_7264 == 2) { k_7255.straw_.r().get(2) } else { self.f_mix_615(&k_7255.SDC_.r().get(0), &k_7255.LC_.r().get(1), (0.35 * k_7255.nW_.get())) }); m_7263.set(107, t30); };
            m_7263.set(99, k_7255.SDC_.r().get(1));;
            m_7263.set(103, Q_7260.get(9));;
            {  let t31 = self.f_mix_615(&k_7255.straw_.r().get(1), &k_7255.SDC_.r().get(1), 0.45); m_7263.set(98, t31); };
            n_7264 = n_7264 + 1;
        }
        {  let t32 = self.f_mix_615(&self.f_mix_615(&Q_7260.get(11), &k_7255.straw_.r().get(2), (S_7256.d[14].get() * 0.8)), &Q_7260.get(17), 0.4); k_7255.shd_.set(t32); };
        {  let t33 = self.f_mix_615(&self.f_mix_615(&self.f_mix_615(&Q_7260.get(10), &Q_7260.get(9), 0.35), &k_7255.straw_.r().get(1), (S_7256.d[14].get() * 0.7)), &Q_7260.get(15), 0.3); k_7255.mid_.set(t33); };
        {  let t34 = self.f_mix_615(&Q_7260.get(15), &self.f_nq_750(&k_7255, &Arr::of(vec![255.0, 216.0, 160.0])), 0.3); k_7255.ln1_.set(t34); };
        {  let t35 = self.f_mix_615(&k_7255.ln1_.get(), &Q_7260.get(16), 0.5); k_7255.ln2_.set(t35); };
        {  let t36 = self.f_mix_615(&Q_7260.get(16), &self.f_nq_750(&k_7255, &Arr::of(vec![224.0, 164.0, 124.0])), 0.3); k_7255.rut_.set(t36); };
        return Q_7260.clone();
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7560: f64 = f64::NAN;
        n_2_7560 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7560 - (i64f(m::floor(n_2_7560)) as f64));
    }

    fn f_windex_958_1(&self, x_6737: f64, y_6738: i64) -> i64 {
        return self.f_clamp_2_1((i32f(((x_6737 - (((y_6738 - 34) as f64) * 1.3)) + 50.0)) | i32i(0)), 0, (330 - 1));
    }

    fn f_posture_980(&self, k_7001: &R<S12>, S_7002: &R<S8>, i_7003: i64, fresh_7004: bool) {
        let l_g_WL_6500 = self.g_WL_6500.sl();
        let mut h_7005: R<S19> = <R<S19>>::u();
        let mut st_7006: R<S25> = <R<S25>>::u();
        let mut w_7007: Ta<f64> = <Ta<f64>>::u();
        let mut d_7008: f64 = f64::NAN;
        let mut t_7009: f64 = f64::NAN;
        let mut gx_7010: f64 = f64::NAN;
        let mut gy_7011: f64 = f64::NAN;
        let mut e_7012: f64 = f64::NAN;
        let mut p_7013: f64 = f64::NAN;
        let mut L_7014: f64 = f64::NAN;
        let mut g_7015: f64 = f64::NAN;
        let mut P_7016: R<S21> = <R<S21>>::u();
        let mut dd_7017: f64 = f64::NAN;
        let mut t_3_9732: f64 = f64::NAN;
        let mut p_2_9733: i64 = 0;
        let mut L_2_9734: f64 = f64::NAN;
        let mut g_2_9735: f64 = f64::NAN;
        let mut g_3_9736: f64 = f64::NAN;
        let mut g_4_9737: f64 = f64::NAN;
        let mut dd_2_9738: f64 = f64::NAN;
        h_7005 = self.g_HB9_6511.get(i_7003);
        st_7006 = S_7002.hd_.r().get(i_7003);
        w_7007 = S_7002.w_.get();
        d_7008 = S_7002.d[14].get();
        e_7012 = (if fresh_7004 { 1.0 } else { (1.0 - m::exp(((-k_7001.dt_.get()) * 0.9))) });
        gx_7010 = ((S_7002.d[53].get() * ((k_7001.dw_.get() * ((-0.5) + (0.5 * m::sin(((k_7001.t_.get() * 0.1) + ((i_7003 as f64) * 0.2)))))) + (k_7001.uW_.get() * (if (i_7003 == 1) { 0.6 } else { (-1.7) })))) + (k_7001.nW_.get() * (-0.1)));;
        gy_7011 = ((S_7002.d[53].get() * ((k_7001.dw_.get() * ((-0.5) + (0.2 * m::cos((k_7001.t_.get() * 0.1))))) + (k_7001.uW_.get() * 0.12))) + (k_7001.nW_.get() * 0.1));;
        if (w_7007.get(1) > 0.02) {
            t_7009 = m::exp((-(m::sq((((((((h_7005.x_.get() + ((h_7005.y_.get() - 36.0) * 0.9)) - S_7002.d[39].get()) + 520.0) + 52.0) % 104.0) - 52.0) / 26.0)))));;
            gy_7011 = (gy_7011 + ((w_7007.get(1) * k_7001.dw_.get()) * (0.5 - (t_7009 * 0.6))));;
        }
        t_3_9732 = m::max(m::max(S_7002.d[26].get(), (S_7002.d[40].get() * 0.9)), (d_7008 * 1.05));;
        p_7013 = (((((h_7005.fx_.get() + (gx_7010 * h_7005.fo_.get())) * (1.0 - (t_3_9732 * 0.6))) - (t_3_9732 * (if (i_7003 == 1) { (-0.1) } else { 0.16 }))) + (st_7006.g_.get() * 0.2)) + (S_7002.d[54].get() * 0.3));;
        L_7014 = (((h_7005.fy_.get() + (gy_7011 * h_7005.fo_.get())) + (t_3_9732 * (if (i_7003 == 1) { 0.24 } else { 0.68 }))) + (S_7002.d[55].get() * 0.15));;
        g_7015 = S_7002.d[56].get();;
        p_7013 = (p_7013 + (((self.g_LKT_6523.at(i_7003)[0] + (0.05 * m::sin(((k_7001.t_.get() * 0.4) + (i_7003 as f64))))) - p_7013) * g_7015));;
        L_7014 = (L_7014 + ((self.g_LKT_6523.at(i_7003)[1] - L_7014) * g_7015));;
        {  let t0 = st_7006.fx_.get(); let t1 = (t0 + ((p_7013 - st_7006.fx_.get()) * e_7012)); st_7006.fx_.set(t1);  };
        {  let t2 = st_7006.fy_.get(); let t3 = (t2 + ((L_7014 - st_7006.fy_.get()) * e_7012)); st_7006.fy_.set(t3);  };
        st_7006.wx_.set(((S_7002.d[54].get() * 3.4) + (st_7006.g_.get() * 2.6)));;
        st_7006.wy_.set((((((((S_7002.d[26].get() * 2.0) + (S_7002.d[55].get() * 2.6)) + (S_7002.d[57].get() * 2.2)) + (S_7002.d[56].get() * 0.8)) * (1.0 - d_7008)) * h_7005.r_.get()) / 12.0));;
        {  let t4 = st_7006.cl_.get(); let t5 = (t4 + (((if (i_7003 == 1) { (S_7002.d[40].get() * 0.7) } else { S_7002.d[40].get() }) - st_7006.cl_.get()) * e_7012)); st_7006.cl_.set(t5);  };
        dd_7017 = self.f_clamp_2_2((((d_7008 - 0.1) - (0.16 * self.f_hsh_84_1((i_7003 + 5)))) / 0.62), 0.0, 1.0);;
        if fresh_7004 {
            st_7006.dry_.set(dd_7017);;
        }
        {  let t6 = st_7006.dry_.get(); let t7 = (t6 + self.f_clamp_2_2((dd_7017 - st_7006.dry_.get()), ((-k_7001.dt_.get()) * 0.09), (k_7001.dt_.get() * 0.09))); st_7006.dry_.set(t7);  };
        L_2_9734 = (h_7005.op_.get() + (if (h_7005.op_.get() < 0.8) { ((0.16 * S_7002.d[6].get()) - 0.1) } else { 0.0 }));;
        p_2_9733 = 0;;
        'l1: while (p_2_9733 < h_7005.pt_.r().len()) {
            P_7016 = h_7005.pt_.r().get(p_2_9733);;
            g_2_9735 = (if tr(P_7016.gone_.get()) { 0.0 } else { self.f_clamp_2_0(((((1.0 - (d_7008 * 1.5)) - (P_7016.th_.get() * 0.45)) * 5.0) + 1.8), 0, 1) });;
            if (((S_7002.d[43].get() > 0.02) && !tr(P_7016.gone_.get())) && (P_7016.th_.get() > (1.02 - (S_7002.d[43].get() * 0.42)))) {
                g_2_9735 = 0.0;;
            }
            dd_2_9738 = ((P_7016.L_.get() * g_2_9735) * L_2_9734);;
            if fresh_7004 {
                st_7006.len_.r().set(p_2_9733, dd_2_9738);;
            }
            if (dd_2_9738 < st_7006.len_.r().get(p_2_9733)) {
                if (((g_2_9735 < 0.3) && (st_7006.len_.r().get(p_2_9733) > 0.5)) && (S_7002.pt_.r().len() < 60)) {
                    let _ = S_7002.pt_.get().push(Arr::<f64>::of(vec![(st_7006.x_.get() + ((m::cos(P_7016.a_.get()) * h_7005.r_.get()) * 0.8)), (st_7006.y_.get() + ((m::sin(P_7016.a_.get()) * h_7005.r_.get()) * 0.8)), (k_7001.t_.get() + (p_2_9733 as f64)), ((i32f((self.f_hsh_84_1(p_2_9733) * 3.0)) | i32i(0)) as f64), (0.3 + (self.f_hsh_84_1((p_2_9733 * 3)) * 0.7))]));
                    st_7006.len_.r().seti(p_2_9733, 0);;
                } else {
                    st_7006.len_.r().set(p_2_9733, m::max(dd_2_9738, (st_7006.len_.r().get(p_2_9733) - (k_7001.dt_.get() * 0.12))));;
                }
            } else {
                st_7006.len_.r().set(p_2_9733, m::min(dd_2_9738, (st_7006.len_.r().get(p_2_9733) + (k_7001.dt_.get() * 0.16))));;
            }
            { let t8 = st_7006.wilt_.get(); let t9 = p_2_9733; let t10 = self.f_clamp_2_0(((d_7008 * 1.6) - (P_7016.th_.get() * 0.3)), 0, 1); t8.set(t9, t10); };
            p_2_9733 = p_2_9733 + 1;
        }
        g_3_9736 = self.f_clamp_2_2(l_g_WL_6500.get(self.f_windex_958_1(h_7005.x_.get(), 40)), (-0.3), 1.3);;
        if fresh_7004 {
            st_7006.g_.set(g_3_9736);;
        }
        {  let t11 = st_7006.gv_.get(); let t12 = (t11 + ((((g_3_9736 - st_7006.g_.get()) * 14.0) - (st_7006.gv_.get() * 3.4)) * k_7001.dt_.get())); st_7006.gv_.set(t12);  };
        {  let t13 = st_7006.g_.get(); let t14 = (t13 + (st_7006.gv_.get() * k_7001.dt_.get())); st_7006.g_.set(t14);  };
        {  let t15 = st_7006.kick_.get(); let t16 = (t15 * m::exp(((-k_7001.dt_.get()) * 3.5))); st_7006.kick_.set(t16);  };
        if (S_7002.d[10].get() > 0.25) {
            st_7006.cap_.set(m::min(1.0, (st_7006.cap_.get() + (k_7001.dt_.get() * 0.09))));;
            {  let t17 = st_7006.cw_.get(); let t18 = (t17 - k_7001.dt_.get()); st_7006.cw_.set(t18);  };
            if (st_7006.cw_.get() < 0.0) {
                st_7006.cw_.set((17.0 + ((i_7003 as f64) * 3.7)));;
                if ((st_7006.cap_.get() > 0.8) && st_7006.tp_.get().some()) {
                    let _ = S_7002.ck_.r().push(Arr::<f64>::of(vec![(st_7006.x_.get() + (if (i_7003 == 3) { ((-h_7005.r_.get()) * 1.35) } else { (h_7005.r_.get() * 0.6) })), (st_7006.y_.get() - (h_7005.r_.get() * 0.75)), 0.01, (h_7005.r_.get() * 0.75), 0.01, (if (i_7003 == 3) { (-9.5) } else { 9.5 })]));
                    st_7006.cap_.set(0.12);;
                    st_7006.kick_.set((-1.6));;
                }
            }
        } else {
            st_7006.cap_.set(m::min(1.0, (st_7006.cap_.get() + (k_7001.dt_.get() * 0.2))));;
        }
        g_4_9737 = m::sin(((k_7001.t_.get() * 0.75) + h_7005.ph_.get()));;
        st_7006.x_.set(((((h_7005.x_.get() + ((0.7 * g_4_9737) * h_7005.sw_.get())) + ((st_7006.g_.get() * 4.8) * h_7005.sw_.get())) + (S_7002.d[54].get() * 3.0)) + (S_7002.d[55].get() * vg(&self.g_NKX_6524, i_7003))));;
        st_7006.y_.set(((((((h_7005.y_.get() + (0.7 * m::sin((((k_7001.t_.get() * 1.03) + h_7005.ph_.get()) + 1.2)))) + (m::max(0.0, st_7006.g_.get()) * 1.6)) + (((if (i_7003 == 1) { 1.5 } else { ((if (i_7003 == 0) { 3 } else { 2 }) as f64) }) * (1.0 + (w_7007.get(6) * 0.9))) * m::max(m::max((S_7002.d[26].get() * 0.9), (S_7002.d[40].get() * 0.8)), (d_7008 * 1.2)))) + (S_7002.d[55].get() * vg(&self.g_NKY_6525, i_7003))) + (S_7002.d[54].get() * 1.2)) + st_7006.kick_.get()));;
    }

    fn f_cinit_947(&self) -> R<S23> {
        return R::new(S23 { h_: JC::new(Ta::<f32>::new(8192.0)), d_: JC::new(Ta::<f32>::new(8192.0)), v_: JC::new(Ta::<f32>::new(8192.0)), a_: JC::new(Ta::<f32>::new(8192.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Ta<f32>>::u()), up_: Cell::new(0.5), lx_: Cell::new(0.5), ly_: Cell::new(0.5) });
    }

    fn f_cset_948(&self, S_6656: &R<S8>, k_6657: &R<S12>, J_6658: &R<S23>) {
        let mut i_6659: i64 = 0;
        let mut n_6660: i64 = 0;
        let mut dx_6661: f64 = f64::NAN;
        let mut i_2_9547: i64 = 0;
        let mut i_4_9549: i64 = 0;
        let mut dx_2_9550: f64 = f64::NAN;
        J_6658.L_.set(Ta::<f32>::new(48.0));;
        J_6658.p_.set(Ta::<f32>::new(6.0));;
        n_6660 = 0;;
        'l1: while (n_6660 < 12) {
            if (S_6656.w_.r().get(n_6660) > 0.002) {
                i_6659 = 0;;
                'l2: while (i_6659 < 48) {
                    { let t0 = J_6658.L_.get(); let t1 = i_6659; let t2 = t0.get(t1); let t3 = (t2 + (self.g_LB0_6468.at(n_6660).get(i_6659) * S_6656.w_.r().get(n_6660))); t0.set(t1, t3);  };
                    i_6659 = i_6659 + 1;
                }
                i_2_9547 = 0;;
                'l3: while (i_2_9547 < 6) {
                    { let t4 = J_6658.p_.get(); let t5 = i_2_9547; let t6 = t4.get(t5); let t7 = (t6 + (vg(&self.g_CP_6469.at(n_6660), i_2_9547) * S_6656.w_.r().get(n_6660))); t4.set(t5, t7);  };
                    i_2_9547 = i_2_9547 + 1;
                }
            }
            n_6660 = n_6660 + 1;
        }
        dx_6661 = (((S_6656.w_.r().get(1) * m::sin((k_6657.t_.get() * 0.05))) * 5.0) + ((S_6656.w_.r().get(2) * m::sin((k_6657.t_.get() * 0.08))) * 11.0));;
        i_4_9549 = 0;;
        'l4: while (i_4_9549 < 48) {
            { let t8 = J_6658.L_.get(); let t9 = i_4_9549; let t10 = t8.get(t9); let t11 = (t10 + ((dx_6661 * (if (i_4_9549 < 20) { 1.0 } else { 0.6 })) + (m::sin(((k_6657.t_.get() * 0.11) + (i_4_9549 as f64))) * 0.7))); t8.set(t9, t11);  };
            { let t12 = J_6658.L_.get(); let t13 = (i_4_9549 + 1); let t14 = t12.get(t13); let t15 = (t14 + (m::sin(((k_6657.t_.get() * 0.16) + ((i_4_9549 as f64) * 1.7))) * 0.5)); t12.set(t13, t15);  };
            i_4_9549 = (i_4_9549 + 4);;
        }
        dx_2_9550 = (S_6656.w_.r().get(7) * k_6657.nW_.get());;
        if (dx_2_9550 > 0.01) {
            { let t16 = J_6658.L_.get(); let t17 = t16.get(1); let t18 = (t17 - (8.0 * dx_2_9550)); t16.set(1, t18);  };
            { let t19 = J_6658.L_.get(); let t20 = t19.get(5); let t21 = (t20 - (9.0 * dx_2_9550)); t19.set(5, t21);  };
            { let t22 = J_6658.L_.get(); let t23 = t22.get(21); let t24 = (t23 - (24.0 * dx_2_9550)); t22.set(21, t24);  };
            { let t25 = J_6658.L_.get(); let t26 = t25.get(25); let t27 = (t26 - (24.0 * dx_2_9550)); t25.set(25, t27);  };
            { let t28 = J_6658.L_.get(); let t29 = t28.get(17); let t30 = (t29 - (5.0 * dx_2_9550)); t28.set(17, t30);  };
        }
        J_6658.up_.set(S_6656.d[44].get());;
        J_6658.lx_.set(k_6657.lx_.get());;
        J_6658.ly_.set(k_6657.ly_.get());;
    }

    fn f_crow_945(&self, J_6609: &R<S23>, y_6610: f64) {
        let mut L_6611: Ta<f32> = <Ta<f32>>::u();
        let mut p_6612: Ta<f32> = <Ta<f32>>::u();
        let mut A_6613: f64 = f64::NAN;
        let mut sx_6614: f64 = f64::NAN;
        let mut x_6615: i64 = 0;
        let mut i_6616: i64 = 0;
        let mut o_6617: f64 = f64::NAN;
        let mut up_6618: f64 = f64::NAN;
        let mut H0_6619: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6620: Ta<f32> = <Ta<f32>>::u();
        let mut fl_6621: f64 = f64::NAN;
        let mut yy_6622: f64 = f64::NAN;
        let mut u_6623: f64 = f64::NAN;
        let mut wa_6624: f64 = f64::NAN;
        let mut wb_6625: f64 = f64::NAN;
        let mut wc_6626: f64 = f64::NAN;
        let mut X_6627: f64 = f64::NAN;
        let mut Y_6628: f64 = f64::NAN;
        let mut d_6629: f64 = f64::NAN;
        let mut s_6630: f64 = f64::NAN;
        let mut a_6631: f64 = f64::NAN;
        let mut b_6632: f64 = f64::NAN;
        let mut q_6633: f64 = f64::NAN;
        let mut b1_6634: f64 = f64::NAN;
        let mut b2_6635: f64 = f64::NAN;
        let mut q_2_9534: f64 = f64::NAN;
        let mut b1_2_9536: f64 = f64::NAN;
        let mut b2_2_9538: f64 = f64::NAN;
        L_6611 = J_6609.L_.get();
        p_6612 = J_6609.p_.get();
        A_6613 = p_6612.get(0);
        sx_6614 = (1.0 / p_6612.get(1));
        o_6617 = (y_6610 * 128.0);
        up_6618 = J_6609.up_.get();
        H0_6619 = J_6609.h_.get();
        D0_6620 = J_6609.d_.get();
        fl_6621 = (1.0 + (p_6612.get(4) * 1.9));
        x_6615 = 0;;
        'l1: while (x_6615 < 128) {
            yy_6622 = (y_6610 - (((x_6615 - 62) as f64) * p_6612.get(5)));
            u_6623 = (((x_6615 as f64) * sx_6614) + (up_6618 * 2.0));
            wa_6624 = (self.f_n2_944(((u_6623 * 0.16) + 5.0), ((yy_6622 * 0.18) + (up_6618 * 0.5))) - 0.5);
            wb_6625 = (self.f_n2_944(((u_6623 * 0.16) + 37.0), (((yy_6622 * 0.18) + 6.0) + (up_6618 * 0.5))) - 0.5);
            wc_6626 = (self.f_n2_944(((u_6623 * 0.45) + 15.0), ((yy_6622 * 0.48) + up_6618)) - 0.5);
            X_6627 = ((x_6615 as f64) + ((((wa_6624 * 5.4) + (wc_6626 * 2.2)) * A_6613) * (if (p_6612.get(1) > 2.0) { 2.4 } else { 1.0 })));
            Y_6628 = (yy_6622 + (((wb_6625 * 4.0) + (wc_6626 * 1.6)) * (0.3 + (0.7 * A_6613))));
            d_6629 = -9.0;
            s_6630 = 0.0;
            i_6616 = 0;;
            'l2: while (i_6616 < 48) {
                'c2: {
                    a_6631 = ((X_6627 - L_6611.get(i_6616)) / L_6611.get((i_6616 + 2)));
                    b_6632 = ((Y_6628 - L_6611.get((i_6616 + 1))) / L_6611.get((i_6616 + 3)));
                    if (b_6632 > 0.0) {
                        b_6632 = (b_6632 * fl_6621);;
                    }
                    q_6633 = ((a_6631 * a_6631) + (b_6632 * b_6632));;
                    if (q_6633 > 2.2) {
                        break 'c2;
                    }
                    q_2_9534 = ((1.0 - m::sqrt(q_6633)) * m::min(L_6611.get((i_6616 + 2)), (L_6611.get((i_6616 + 3)) * 1.3)));;
                    if (q_2_9534 > d_6629) {
                        s_6630 = d_6629;;
                        d_6629 = q_2_9534;;
                    } else {
                        if (q_2_9534 > s_6630) {
                            s_6630 = q_2_9534;;
                        }
                    }
                }
                i_6616 = (i_6616 + 4);;
            }
            if ((s_6630 > 0.0) && (d_6629 > 0.0)) {
                d_6629 = (d_6629 + (m::min(d_6629, s_6630) * 0.3));;
            }
            b1_6634 = (self.f_n2_944((((u_6623 * 0.18) + 23.0) + (wc_6626 * 0.5)), ((yy_6622 * 0.21) + (up_6618 * 0.8))) - 0.5);
            b2_6635 = (self.f_n2_944(((u_6623 * 0.42) + 7.0), ((yy_6622 * 0.46) + (up_6618 * 1.2))) - 0.5);
            b1_2_9536 = m::sqrt((((b1_6634 * b1_6634) * 4.0) + 0.02));;
            b2_2_9538 = m::sqrt((((b2_6635 * b2_6635) * 4.0) + 0.03));;
            D0_6620.setf((o_6617 + (x_6615 as f64)), (d_6629 + ((((b1_2_9536 * 1.5) + (b2_2_9538 * 1.4)) - 1.0) * A_6613)));;
            H0_6619.setf((o_6617 + (x_6615 as f64)), ((m::sqrt((m::max(0.0, d_6629) * 14.0)) + ((b1_2_9536 * 4.4) * A_6613)) + ((b2_2_9538 * 1.7) * A_6613)));;
            x_6615 = x_6615 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ctone_946_0(&self, J_6636: &R<S23>, y_6637: i64) {
        let mut o_6638: i64 = 0;
        let mut x_6639: i64 = 0;
        let mut H0_6640: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6641: Ta<f32> = <Ta<f32>>::u();
        let mut p_6642: Ta<f32> = <Ta<f32>>::u();
        let mut V_6643: Ta<f32> = <Ta<f32>>::u();
        let mut M_6644: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6645: f64 = f64::NAN;
        let mut ly_6646: f64 = f64::NAN;
        let mut e_6647: i64 = 0;
        let mut u_6648: i64 = 0;
        let mut dn_6649: i64 = 0;
        let mut j_6650: i64 = 0;
        let mut l_6651: i64 = 0;
        let mut r_6652: i64 = 0;
        let mut gx_6653: f64 = f64::NAN;
        let mut gy_6654: f64 = f64::NAN;
        let mut t_6655: f64 = f64::NAN;
        let mut t_2_9545: f64 = f64::NAN;
        o_6638 = (y_6637 * 128);
        H0_6640 = J_6636.h_.get();
        D0_6641 = J_6636.d_.get();
        p_6642 = J_6636.p_.get();
        V_6643 = J_6636.v_.get();
        M_6644 = J_6636.a_.get();
        lx_6645 = J_6636.lx_.get();
        ly_6646 = J_6636.ly_.get();
        e_6647 = (35 - 1);
        u_6648 = (if (y_6637 > 1) { (128 * 2) } else { (y_6637 * 128) });
        dn_6649 = (if ((e_6647 - y_6637) > 1) { (128 * 2) } else { ((e_6647 - y_6637) * 128) });
        x_6639 = 0;;
        'l1: while (x_6639 < 128) {
            j_6650 = (o_6638 + x_6639);
            l_6651 = (if (x_6639 > 1) { 2 } else { x_6639 });
            r_6652 = (if (x_6639 < (128 - 2)) { 2 } else { ((128 - 1) - x_6639) });
            gx_6653 = ((H0_6640.get((j_6650 + r_6652)) - H0_6640.get((j_6650 - l_6651))) * 0.15);
            gy_6654 = ((H0_6640.get((j_6650 + dn_6649)) - H0_6640.get((j_6650 - u_6648))) * 0.15);
            t_6655 = ((gx_6653 * (-lx_6645)) + (gy_6654 * (-ly_6646)));
            t_2_9545 = (t_6655 / m::sqrt(((1.0 + (gx_6653 * gx_6653)) + (gy_6654 * gy_6654))));;
            { let t0 = j_6650; let t1 = self.f_clamp_2_3((((0.58 + (t_2_9545 * 0.64)) + (((0.5 - ((y_6637 as f64) / 30.0)) * p_6642.get(3)) * 0.62)) + ((((x_6639 - 60) as f64) * lx_6645) * 0.003)), 0, 0.999); V_6643.set(t0, t1); };
            { let t2 = j_6650; let t3 = self.f_clamp_2_0(((D0_6641.get(j_6650) * p_6642.get(2)) + 0.35), 0, 1); M_6644.set(t2, t3); };
            x_6639 = x_6639 + 1;
        }
    }

    fn f_ctone_946_1(&self, J_6636: &R<S23>, y_6637: f64) {
        let mut o_6638: f64 = f64::NAN;
        let mut x_6639: i64 = 0;
        let mut H0_6640: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6641: Ta<f32> = <Ta<f32>>::u();
        let mut p_6642: Ta<f32> = <Ta<f32>>::u();
        let mut V_6643: Ta<f32> = <Ta<f32>>::u();
        let mut M_6644: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6645: f64 = f64::NAN;
        let mut ly_6646: f64 = f64::NAN;
        let mut e_6647: i64 = 0;
        let mut u_6648: f64 = f64::NAN;
        let mut dn_6649: f64 = f64::NAN;
        let mut j_6650: f64 = f64::NAN;
        let mut l_6651: i64 = 0;
        let mut r_6652: i64 = 0;
        let mut gx_6653: f64 = f64::NAN;
        let mut gy_6654: f64 = f64::NAN;
        let mut t_6655: f64 = f64::NAN;
        let mut t_2_9545: f64 = f64::NAN;
        o_6638 = (y_6637 * 128.0);
        H0_6640 = J_6636.h_.get();
        D0_6641 = J_6636.d_.get();
        p_6642 = J_6636.p_.get();
        V_6643 = J_6636.v_.get();
        M_6644 = J_6636.a_.get();
        lx_6645 = J_6636.lx_.get();
        ly_6646 = J_6636.ly_.get();
        e_6647 = (35 - 1);
        u_6648 = (if (y_6637 > 1.0) { ((128 * 2) as f64) } else { (y_6637 * 128.0) });
        dn_6649 = (if (((e_6647 as f64) - y_6637) > 1.0) { ((128 * 2) as f64) } else { (((e_6647 as f64) - y_6637) * 128.0) });
        x_6639 = 0;;
        'l1: while (x_6639 < 128) {
            j_6650 = (o_6638 + (x_6639 as f64));
            l_6651 = (if (x_6639 > 1) { 2 } else { x_6639 });
            r_6652 = (if (x_6639 < (128 - 2)) { 2 } else { ((128 - 1) - x_6639) });
            gx_6653 = ((H0_6640.getf((j_6650 + (r_6652 as f64))) - H0_6640.getf((j_6650 - (l_6651 as f64)))) * 0.15);
            gy_6654 = ((H0_6640.getf((j_6650 + dn_6649)) - H0_6640.getf((j_6650 - u_6648))) * 0.15);
            t_6655 = ((gx_6653 * (-lx_6645)) + (gy_6654 * (-ly_6646)));
            t_2_9545 = (t_6655 / m::sqrt(((1.0 + (gx_6653 * gx_6653)) + (gy_6654 * gy_6654))));;
            { let t0 = j_6650; let t1 = self.f_clamp_2_3((((0.58 + (t_2_9545 * 0.64)) + (((0.5 - (y_6637 / 30.0)) * p_6642.get(3)) * 0.62)) + ((((x_6639 - 60) as f64) * lx_6645) * 0.003)), 0, 0.999); V_6643.setf(t0, t1); };
            { let t2 = j_6650; let t3 = self.f_clamp_2_0(((D0_6641.getf(j_6650) * p_6642.get(2)) + 0.35), 0, 1); M_6644.setf(t2, t3); };
            x_6639 = x_6639 + 1;
        }
    }

    fn f_cfield_949(&self, S_6662: &R<S8>, k_6663: &R<S12>) {
        let mut y_6664: i64 = 0;
        let mut a_6665: R<S23> = <R<S23>>::u();
        let mut m_6666: f64 = f64::NAN;
        let mut y_2_9551: i64 = 0;
        m_6666 = (if (S_6662.d[11].get() < 22.0) { 4.0 } else { 2.2 });
        if !S_6662.fA_.get().some() {
            {  let t0 = self.f_cinit_947(); S_6662.fA_.set(t0); };
            {  let t1 = self.f_cinit_947(); S_6662.fB_.set(t1); };
            {  let t2 = self.f_cinit_947(); S_6662.fN_.set(t2); };
            (Arr::<R<S23>>::of(vec![S_6662.fA_.get(), S_6662.fB_.get()])).for_each(|b0_: R<S23>, b1_: i64| { let mut J_6667: R<S23> = b0_; let mut i_6668: i64 = b1_;         if (i_6668 != 0) {
            {  let t3 = S_6662.d[44].get(); let t4 = (t3 + 0.03); S_6662.d[44].set(t4);  };
        }
        self.f_cset_948(&S_6662, &k_6663, &J_6667);
        y_6664 = 0;;
        'l1: while (y_6664 < 35) {
            self.f_crow_945(&J_6667, (y_6664 as f64));
            y_6664 = y_6664 + 1;
        }
        y_2_9551 = 0;;
        'l2: while (y_2_9551 < 35) {
            self.f_ctone_946_0(&J_6667, y_2_9551);
            y_2_9551 = y_2_9551 + 1;
        }
 });
            self.f_cset_948(&S_6662, &k_6663, &S_6662.fN_.get());
            S_6662.d[12].set(0.0);;
            S_6662.d[13].set(0.5);;
        }
        {  let t5 = S_6662.d[13].get(); let t6 = (t5 + m_6666); S_6662.d[13].set(t6);  };
        'l3: while ((S_6662.d[12].get() < S_6662.d[13].get()) && (S_6662.d[12].get() < ((35 + 2) as f64))) {
            if (S_6662.d[12].get() < 35.0) {
                self.f_crow_945(&S_6662.fN_.get(), S_6662.d[12].get());
            }
            if (S_6662.d[12].get() > 1.0) {
                self.f_ctone_946_1(&S_6662.fN_.get(), (S_6662.d[12].get() - 2.0));
            }
            {  let t7 = S_6662.d[12].get(); let n_ = t7 + 1.0; S_6662.d[12].set(n_);  };
        }
        if (S_6662.d[13].get() >= ((35 + 4) as f64)) {
            a_6665 = S_6662.fA_.get();;
            S_6662.fA_.set(S_6662.fB_.get());;
            S_6662.fB_.set(S_6662.fN_.get());;
            S_6662.fN_.set(a_6665.clone());;
            S_6662.d[12].set(0.0);;
            S_6662.d[13].set(0.01);;
            self.f_cset_948(&S_6662, &k_6663, &S_6662.fN_.get());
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

    fn f_make_595(&self, c_3777: &R<S29>) -> R<S26> {
        let mut f_3778: R<S26> = <R<S26>>::u();
        f_3778 = R::new(S26 { m_: JC::new(<R<S30>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(161)) { 1.0 } else { (if (c_3777.size_.get() == Sym(162)) { 0.66 } else { (if (c_3777.size_.get() == Sym(163)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8573: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8573 = (K_3783 - 1);;
        'l2: while (i_2_8573 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8573) * ((i_2_8573 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8573);;
            o_3795.set(i_2_8573, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8573 = i_2_8573 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(164) } };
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
        let mut j_2_8557: i64 = 0;
        let mut f_2_8558: f64 = f64::NAN;
        let mut g_2_8559: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8558 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8559 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8557 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8558)) + (l_g_NZ_3703.get((a_3745 + j_2_8557)) * f_2_8558)) * (1.0 - g_2_8559)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8558)) + (l_g_NZ_3703.get((b_3746 + j_2_8557)) * f_2_8558)) * g_2_8559));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S26>) {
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
        let mut m_3824: R<S30> = <R<S30>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8576: i64 = 0;
        let mut y_3_8577: i64 = 0;
        let mut y_4_8578: i64 = 0;
        let mut y_5_8579: i64 = 0;
        let mut y_6_8580: i64 = 0;
        let mut x_3_8582: i64 = 0;
        let mut x_4_8583: i64 = 0;
        let mut x_5_8584: i64 = 0;
        let mut d_3_8586: f64 = f64::NAN;
        let mut c_3_8588: i64 = 0;
        let mut c_4_8589: i64 = 0;
        let mut c_5_8590: i64 = 0;
        let mut b_3_8592: f64 = f64::NAN;
        let mut a_3_8594: f64 = f64::NAN;
        let mut a_4_8595: f64 = f64::NAN;
        let mut i_3_8597: i64 = 0;
        let mut i_4_8598: i64 = 0;
        let mut i_5_8599: i64 = 0;
        let mut p_3_8601: i64 = 0;
        let mut p_4_8602: f64 = f64::NAN;
        let mut j_3_8604: i64 = 0;
        let mut j_4_8605: i64 = 0;
        let mut q_3_8607: i64 = 0;
        let mut q_4_8608: f64 = f64::NAN;
        let mut g_3_8610: i64 = 0;
        let mut g_4_8611: f64 = f64::NAN;
        let mut g_5_8612: f64 = f64::NAN;
        let mut g_6_8613: f64 = f64::NAN;
        let mut g_7_8614: f64 = f64::NAN;
        let mut g_8_8615: f64 = f64::NAN;
        let mut e_3_8617: f64 = f64::NAN;
        let mut e_4_8618: R<S31> = <R<S31>>::u();
        let mut hi_3_8621: f64 = f64::NAN;
        let mut lo_3_8623: f64 = f64::NAN;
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
                g_3_8610 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8610, (a_3813 / d_3816));;
                    H_3822.set(g_3_8610, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8610, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8617 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8617 > 1.01) {
            i_3_8597 = 0;;
            'l5: while (i_3_8597 < A_3821.len()) {
                { let t0 = i_3_8597; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8597) - 0.45) * e_3_8617)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8597; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8597) - 0.4) * e_3_8617)), 0, 1); U_3823.set(t2, t3); };
                i_3_8597 = i_3_8597 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S30 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S31>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8582 = 0;;
        'l6: while (x_3_8582 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8582; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8582; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8576 = 0;;
            'l7: while (y_2_8576 < h_3806) {
                if (A_3821.get(((((y_2_8576 + 1) * s_3807) + x_3_8582) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8582) < 0) {
                        m_3824.ty_.r().seti(x_3_8582, y_2_8576);;
                    }
                    m_3824.by_.r().seti(x_3_8582, y_2_8576);;
                }
                y_2_8576 = y_2_8576 + 1;
            }
            x_3_8582 = x_3_8582 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S31>>::of(vec![]));;
        i_4_8598 = 0;;
        'l8: while (i_4_8598 < 2) {
            c_3_8588 = 0;; y_3_8577 = 1;;
            'l9: while (y_3_8577 <= h_3806) {
                if (A_3821.get(((y_3_8577 * s_3807) + (if (i_4_8598 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8588 = c_3_8588 + 1;
                }
                y_3_8577 = y_3_8577 + 1;
            }
            q_3_8607 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8598; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8588 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8588 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8618 = R::new(S31 { p_: JC::new(Ta::<i32>::new(((q_3_8607 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8607 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8607 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8607 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8618.clone());
            d_3_8586 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8598 * 40) as f64));;
            x_4_8583 = 0;;
            'l10: while (x_4_8583 < q_3_8607) {
                u_3802 = (((x_4_8583 as f64) + 0.5) / (q_3_8607 as f64));;
                j_3_8604 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8583 as f64) * 1.35)))));;
                if (i_4_8598 != 0) {
                    j_3_8604 = ((w_3805 - 1) - j_3_8604);;
                }
                g_4_8611 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8594 = self.f_cl_590_2((m::pow(g_4_8611, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8583 as f64) * 0.17) / sx_3803) + d_3_8586), 3.0) * 2.0) + self.f_nz_591(((((x_4_8583 as f64) * 0.45) / sx_3803) + d_3_8586), 9.0))))), 0.05, 1);;
                a_4_8595 = (1.0 - ((1.0 - a_3_8594) * m::min(1.0, ((x_4_8583 as f64) / 3.0))));;
                b_3_8592 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8583 as f64) * 0.09) / sx_3803) + d_3_8586), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8578 = (h_3806 - 1);;
                'l11: while (y_4_8578 >= 0) {
                    if (A_3821.get(((((y_4_8578 + 1) * s_3807) + j_3_8604) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8578 as f64);;
                        }
                        lo_3826 = (y_4_8578 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8578 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8578 = y_4_8578 - 1;
                }
                if ((x_4_8583 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8583 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8618.m_.r().set(x_4_8583, (0.85 * m::min(1.0, (((x_4_8583 + 1) as f64) / 4.0))));;
                y_5_8579 = 0;;
                'l12: while (y_5_8579 < h_3806) {
                    'c12: {
                        g_5_8612 = (b_3_8592 + ((((y_5_8579 as f64) + 0.5) - b_3_8592) / (if ((y_5_8579 as f64) < b_3_8592) { a_4_8595 } else { (0.2 + (0.8 * a_4_8595)) })));;
                        p_3_8601 = i64f(m::floor(g_5_8612));;
                        if (((p_3_8601 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8601 > (-5))) {
                            p_3_8601 = 0;;
                        }
                        c_4_8589 = ((y_5_8579 * q_3_8607) + x_4_8583);;
                        if ((p_3_8601 < 0) || (p_3_8601 >= h_3806)) {
                            e_4_8618.k_.r().seti(c_4_8589, 0);;
                            break 'c12;
                        }
                        e_4_8618.p_.r().seti(c_4_8589, ((p_3_8601 * w_3805) + j_3_8604));;
                        g_6_8613 = ((0.5 + (self.f_nz_591((((((x_4_8583 as f64) * 0.1) / sx_3803) + ((y_5_8579 as f64) * 0.05)) + d_3_8586), ((((y_5_8579 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8583 as f64) * 0.31) / sx_3803) + d_3_8586), ((((y_5_8579 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8618.k_.get(); let t15 = c_4_8589; let t16 = self.f_cl_590_1((((g_6_8613 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8601 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8618.k_.get(); let t18 = c_4_8589; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8583 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8614 = self.f_cl_590_1((((p_3_8601 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8618.v_.get(); let t22 = c_4_8589; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8614)) + (0.4 * self.f_nz_591(((((x_4_8583 as f64) * 0.13) / sx_3803) + d_3_8586), ((((y_5_8579 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8598 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8579 = y_5_8579 + 1;
                }
                x_4_8583 = x_4_8583 + 1;
            }
            i_4_8598 = i_4_8598 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8599 = 0;;
        'l13: while (i_5_8599 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8599)) {
                y_6_8580 = 0;;
                'l14: while (y_6_8580 < h_3806) {
                    'c14: {
                        x_5_8584 = 0;;
                        'l15: while ((x_5_8584 < w_3805) && (A_3821.get((((y_6_8580 + 1) * s_3807) + (if (i_5_8599 != 0) { (w_3805 - x_5_8584) } else { (x_5_8584 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8580 * w_3805) + (if (i_5_8599 != 0) { ((w_3805 - 1) - x_5_8584) } else { x_5_8584 })), 1);;
                            x_5_8584 = x_5_8584 + 1;
                        }
                        if (x_5_8584 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8605 = 0;;
                        'l16: while ((j_4_8605 < 26) && ((x_5_8584 + j_4_8605) < w_3805)) {
                            c_5_8590 = (if (i_5_8599 != 0) { (((w_3805 - 1) - x_5_8584) - j_4_8605) } else { (x_5_8584 + j_4_8605) });;
                            g_8_8615 = ((0.45 + (self.f_nz_591(((((c_5_8590 as f64) * 0.09) / sx_3803) + ((i_5_8599 * 40) as f64)), ((((y_6_8580 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8590 as f64) * 0.3) / sx_3803), ((((y_6_8580 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8580 * w_3805) + c_5_8590); let t26 = m::max(m_3824.F_.r().get(((y_6_8580 * w_3805) + c_5_8590)), (1.0 - self.f_cl_590_1((((j_4_8605 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8615, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8580 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8590 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8580 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8605 = j_4_8605 + 1;
                        }
                    }
                    y_6_8580 = y_6_8580 + 1;
                }
            }
            i_5_8599 = i_5_8599 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8602 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8608 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8602) + (((v3_3801 - 0.5) * q_4_8608) * 0.4)));;
        lo_3_8623 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8621 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8623 = { let a_ = f_3796.rest_.get(); hi_3_8621 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8623, hi_3_8621))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S26>, w_3831: f64, t_3832: f64) -> R<S26> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S30> = <R<S30>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8624: f64 = f64::NAN;
        let mut p_2_8625: i64 = 0;
        let mut p_3_8626: f64 = f64::NAN;
        let mut p_4_8627: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8628: i64 = 0;
        let mut a_3_8629: f64 = f64::NAN;
        let mut u_2_8630: f64 = f64::NAN;
        let mut u_3_8631: f64 = f64::NAN;
        let mut u_4_8632: f64 = f64::NAN;
        let mut i_3_8634: i64 = 0;
        let mut k_3_8636: f64 = f64::NAN;
        let mut k_4_8637: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8624 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8624 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8624) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8624);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8624);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8624 < 0.004)) {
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
        if ((w_2_8624 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8624 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8628 = 0;;
            'l1: while (a_2_8628 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8628 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8625 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8625 > 0) && ((p_2_8625 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8625) - m_3838.ty_.r().geti(p_2_8625)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8628 = a_2_8628 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8626 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8626) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8626) as f64)) + (((m_3838.by_.r().getif(p_3_8626) - m_3838.ty_.r().getif(p_3_8626)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8629 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8627 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8627 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8634 = 0;;
            'l2: while (i_3_8634 < p_4_8627.len()) {
                'c2: {
                    u_2_8630 = (f_3830.ub_.get() - p_4_8627.at(i_3_8634)[0]);;
                    if (u_2_8630 < 0.0) {
                        break 'c2;
                    }
                    u_3_8631 = ((if (u_2_8630 < 0.07) { (u_2_8630 / 0.07) } else { m::exp(((-(u_2_8630 - 0.07)) * 4.2)) }) * p_4_8627.at(i_3_8634)[1]);;
                    if (u_3_8631 >= a_3_8629) {
                        a_3_8629 = u_3_8631;;
                        {  let t16 = ((if (((i_3_8634 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8634) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8634 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8634 = i_3_8634 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8632 = ((f_3830.ub_.get() - p_4_8627.at(1)[0]) - 0.03);;
                k_3_8636 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8632 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8632 < k_3_8636) { 1.0 } else { m::exp(((-(u_4_8632 - k_3_8636)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8637 = (self.f_cl_590_1(((w_2_8624 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8629 < 0.02) { 1e-9 } else { (a_3_8629 * k_4_8637) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8637)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_flash_1006(&self, k_7265: &R<S12>, S_7266: &R<S8>, on_7267: f64) -> f64 {
        let mut w_7268: Ta<f64> = <Ta<f64>>::u();
        let mut p_7269: Arr<f64> = <Arr<f64>>::u();
        let mut lf_7270: f64 = f64::NAN;
        let mut sf_7271: R<S26> = <R<S26>>::u();
        w_7268 = S_7266.w_.get();
        {  let t0 = S_7266.d[31].get(); let t1 = (t0 - k_7265.dt_.get()); S_7266.d[31].set(t1);  };
        if ((S_7266.d[31].get() < 0.0) && ((on_7267 == 11.0) && (w_7268.get(11) > 0.8))) {
            {  let t2 = S_7266.d[30].get(); let n_ = t2 + 1.0; S_7266.d[30].set(n_);  };
            p_7269 = self.g_FP_6581.getf((S_7266.d[30].get() % 6.0));;
            S_7266.d[32].set(1.0);;
            S_7266.d[31].set((p_7269.get(2) + 1.0));;
            if (on_7267 == 11.0) {
                p_7269 = self.g_FS_6582.getf((S_7266.d[30].get() % 6.0));;
            }
            S_7266.d[33].set(p_7269.get(0));;
            S_7266.d[35].set(p_7269.get(1));;
        }
        S_7266.d[32].set(m::max(0.0, (S_7266.d[32].get() - (k_7265.dt_.get() * 0.62))));;
        lf_7270 = ((m::sq(m::sin((S_7266.d[32].get() * 3.141592653589793))) * (0.78 + (0.22 * m::sin(((S_7266.d[32].get() * 10.0) + S_7266.d[30].get()))))) * (w_7268.get(11) * 0.6));;
        sf_7271 = { let t3 = S_7266.sfr_.get(); if t3.some() { t3 } else { {  let t4 = self.f_make_595(&R::new(S29 { id_: Cell::new(Sym(160)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((35 + 1) as f64)), top_: Cell::new(1.0), base_: Cell::new(26.0), ground_: Cell::new(35.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([46.0, 86.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(161)) })); S_7266.sfr_.set(t4.clone()); t4 } } };
        let _ = self.f_step_599(&sf_7271, w_7268.get(10), k_7265.t_.get());
        if (sf_7271.flash_.get() > lf_7270) {
            lf_7270 = sf_7271.flash_.get();;
        }
        S_7266.d[29].set((lf_7270 * 0.95));;
        if ((on_7267 == 5.0) || (on_7267 == 6.0)) {
            S_7266.d[46].set(m::min(10.0, (S_7266.d[46].get() + k_7265.dt_.get())));;
            S_7266.d[7].set(-1.0);;
        } else {
            if (((on_7267 > 1.0) || (k_7265.nW_.get() > 0.05)) || (k_7265.uW_.get() > 0.6)) {
                S_7266.d[46].set(0.0);;
                S_7266.d[7].set(-1.0);;
            } else {
                if (S_7266.d[46].get() >= 9.0) {
                    S_7266.d[7].set(0.0);;
                    S_7266.d[27].set(72.0);;
                }
                S_7266.d[46].set(0.0);;
            }
        }
        if (S_7266.d[7].get() >= 0.0) {
            {  let t5 = S_7266.d[7].get(); let t6 = (t5 + k_7265.dt_.get()); S_7266.d[7].set(t6);  };
            if (S_7266.d[7].get() > (S_7266.d[27].get() + 9.0)) {
                S_7266.d[7].set(-1.0);;
            }
        }
        {  let t7 = self.f_clamp_2_2((S_7266.d[8].get() + (k_7265.dt_.get() * (if (S_7266.d[7].get() > 4.0) { 0.17 } else { (if (on_7267 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0.0, 1.0); S_7266.d[8].set(t7); };
        return lf_7270;
    }

    fn f_ramp24_952(&self, st_6697: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        let mut o_6698: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6699: i64 = 0;
        let mut t_6700: f64 = f64::NAN;
        let mut j_6701: i64 = 0;
        o_6698 = Arr::<Arr<f64>>::of(vec![]);
        i_6699 = 0;;
        'l1: while (i_6699 < 24) {
            t_6700 = (((i_6699 as f64) / 23.0) * ((st_6697.len() - 1) as f64));
            j_6701 = (st_6697.len() - 2).min(i64f(m::floor(t_6700)));
            let _ = o_6698.clone().push(self.f_mix_615(&st_6697.get(j_6701), &st_6697.get((j_6701 + 1)), (t_6700 - (j_6701 as f64))));
            i_6699 = i_6699 + 1;
        }
        return o_6698.clone();
    }

    fn f_g3_646(&self, s_4337: &Arr<Arr<f64>>, t_4338: f64) -> Arr<f64> {
        return (if (t_4338 < 0.5) { self.f_mix_615(&s_4337.get(0), &s_4337.get(1), (t_4338 * 2.0)) } else { self.f_mix_615(&s_4337.get(1), &s_4337.get(2), ((t_4338 * 2.0) - 1.0)) });
    }

    fn f_row_645(&self, y_4333: i64, q_4334: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_4335: i64 = 0;
        let mut i_4336: i64 = 0;
        if ((y_4333 < 0) || (y_4333 >= 64)) {
            return;
        }
        x_4335 = 0;
        i_4336 = ((y_4333 * 128) * 3);
        'l1: while (x_4335 < 128) {
            l_g_fb_5.set(i_4336, q_4334.get(0));;
            l_g_fb_5.set((i_4336 + 1), q_4334.get(1));;
            l_g_fb_5.set((i_4336 + 2), q_4334.get(2));;
            x_4335 = x_4335 + 1; i_4336 = (i_4336 + 3);;
        }
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7419: i64 = 0;
        let mut y_2_7420: i64 = 0;
        let mut c_2_7421: Arr<f64> = <Arr<f64>>::u();
        x_2_7419 = x_367;;
        y_2_7420 = y_368;;
        if (((((x_2_7419 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7419 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7420 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7420 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7421 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7420 * 128) + x_2_7419) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7421.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7421.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7421.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7421.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7421.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7421.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_wStars_91(&self, k_838: &R<S12>, y0_839: i64, y1_840: i64, n_841: i64, seed_842: i64, dim_843: f64) {
        let mut a_844: f64 = f64::NAN;
        let mut i_845: i64 = 0;
        let mut r_846: RngF = <RngF>::u();
        let mut sx_847: i64 = 0;
        let mut sy_848: i64 = 0;
        let mut ph_849: f64 = f64::NAN;
        let mut br_850: f64 = f64::NAN;
        a_844 = (self.f_clamp_2_0(((0.08 - k_838.el_.get()) * 3.0), 0, 1) * (if dim_843.is_nan() { 1.0 } else { dim_843 }));
        a_844 = (a_844 * (if k_838.storm_.get() { 0.1 } else { (if k_838.rain_.get() { 0.2 } else { (if k_838.snow_.get() { 0.25 } else { (if k_838.cloudy_.get() { 0.45 } else { 1.0 }) }) }) }));;
        if (a_844 < 0.03) {
            return;
        }
        r_846 = RngF::of((seed_842 as f64));
        i_845 = 0;;
        'l1: while (i_845 < n_841) {
            sx_847 = i64f(m::floor((r_846.clone().next() * 128.0)));
            sy_848 = (y0_839 + i64f(m::floor((r_846.clone().next() * ((y1_840 - y0_839) as f64)))));
            ph_849 = r_846.clone().next();
            br_850 = (0.5 + (r_846.clone().next() * 0.5));
            self.f_px_20(sx_847, sy_848, &(if (br_850 > 0.85) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![200.0, 208.0, 255.0]) }), ((a_844 * br_850) * (0.65 + (0.35 * m::sin(((k_838.t_.get() * 0.8) + (ph_849 * 9.0)))))));
            i_845 = i_845 + 1;
        }
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_halo_953(&self, cx_6702: f64, cy_6703: f64, r_6704: f64, q_6705: &Arr<f64>, a_6706: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6702 = cx_6702;
        let mut cy_6703 = cy_6703;
        let mut n_6707: f64 = f64::NAN;
        let mut T_6708: Ta<f32> = <Ta<f32>>::u();
        let mut i_6709: i64 = 0;
        let mut j_6710: i64 = 0;
        let mut v_6711: i64 = 0;
        let mut p_6712: f64 = f64::NAN;
        let mut x0_6713: f64 = f64::NAN;
        let mut x1_6714: f64 = f64::NAN;
        let mut y1_6715: f64 = f64::NAN;
        let mut q0_6716: f64 = f64::NAN;
        let mut q1_6717: f64 = f64::NAN;
        let mut q2_6718: f64 = f64::NAN;
        let mut o_6719: f64 = f64::NAN;
        let mut q_2_9568: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9570: f64 = f64::NAN;
        let mut i_3_9572: f64 = f64::NAN;
        let mut v_2_9573: f64 = f64::NAN;
        let mut v_4_9575: f64 = f64::NAN;
        n_6707 = (r_6704 + 1.0);
        T_6708 = self.g_HT_6479.get(r_6704);
        if !T_6708.clone().some() {
            T_6708 = { let t0 = r_6704; let t1 = Ta::<f32>::new((n_6707 * n_6707)); self.g_HT_6479.set(t0, t1.clone()); t1 };;
            j_6710 = 0;;
            'l1: while ((j_6710 as f64) < n_6707) {
                i_6709 = 0;;
                'l2: while ((i_6709 as f64) < n_6707) {
                    'c2: {
                        v_6711 = ((i_6709 * i_6709) + (j_6710 * j_6710));;
                        if ((v_6711 as f64) >= (r_6704 * r_6704)) {
                            break 'c2;
                        }
                        v_2_9573 = (1.0 - (m::sqrt((v_6711 as f64)) / r_6704));;
                        T_6708.setf((((j_6710 as f64) * n_6707) + (i_6709 as f64)), (((v_2_9573 * (0.5 + (0.5 * v_2_9573))) * 1.5) / 255.0));;
                    }
                    i_6709 = i_6709 + 1;
                }
                j_6710 = j_6710 + 1;
            }
        }
        q_2_9568 = self.f_C_1(&q_6705);;
        cx_6702 = ((i32f(cx_6702) | i32i(0)) as f64);;
        cy_6703 = ((i32f(cy_6703) | i32i(0)) as f64);;
        q0_6716 = (q_2_9568.get(0) * a_6706);
        q1_6717 = (q_2_9568.get(1) * a_6706);
        q2_6718 = (q_2_9568.get(2) * a_6706);
        x0_6713 = m::max((-r_6704), (-cx_6702));;
        x1_6714 = m::min(r_6704, (((128 - 1) as f64) - cx_6702));;
        y1_6715 = m::min(r_6704, (((64 - 1) as f64) - cy_6703));;
        j_3_9570 = m::max((-r_6704), (-cy_6703));;
        'l3: while (j_3_9570 <= y1_6715) {
            o_6719 = ((if (j_3_9570 < 0.0) { (-j_3_9570) } else { j_3_9570 }) * n_6707);
            p_6712 = (((((cy_6703 + j_3_9570) * 128.0) + cx_6702) + x0_6713) * 3.0);;
            i_3_9572 = x0_6713;;
            'l4: while (i_3_9572 <= x1_6714) {
                'c4: {
                    v_4_9575 = T_6708.getf((o_6719 + (if (i_3_9572 < 0.0) { (-i_3_9572) } else { i_3_9572 })));;
                    if (v_4_9575 == 0.0) {
                        break 'c4;
                    }
                    { let t2 = p_6712; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((((255 - l_g_fb_5.getif(p_6712)) as f64) * q0_6716) * v_4_9575)); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (p_6712 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((((255 - l_g_fb_5.getif((p_6712 + 1.0))) as f64) * q1_6717) * v_4_9575)); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (p_6712 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((((255 - l_g_fb_5.getif((p_6712 + 2.0))) as f64) * q2_6718) * v_4_9575)); l_g_fb_5.setf(t8, t10);  };
                }
                i_3_9572 = i_3_9572 + 1.0; p_6712 = (p_6712 + 3.0);;
            }
            j_3_9570 = j_3_9570 + 1.0;
        }
    }

    fn f_px_616_0(&self, x_4139: i64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141.clone();
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0) && (y_4140 >= 0)) && (x_4139 < 128)) && (y_4140 < 64)) {
            return;
        }
        i_4143 = ((((i32i(y_4140) | i32i(0)) * 128) + (i32i(x_4139) | i32i(0))) * 3);
        if (a_4142.is_nan() || (a_4142 >= 1.0)) {
            l_g_fb_5.set(i_4143, q_4141.get(0));;
            l_g_fb_5.set((i_4143 + 1), q_4141.get(1));;
            l_g_fb_5.set((i_4143 + 2), q_4141.get(2));;
        } else {
            if (a_4142 > 0.0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141.get(0) - (l_g_fb_5.geti(i_4143) as f64)) * a_4142)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141.get(1) - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * a_4142)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141.get(2) - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * a_4142)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_disc_620(&self, cx_4166: i64, cy_4167: i64, r_4168: i64, q_4169: &Arr<f64>, a_4170: f64) {
        let mut rr_4171: f64 = f64::NAN;
        let mut i_4172: i64 = 0;
        let mut j_4173: i64 = 0;
        let mut q_2_8746: Arr<f64> = <Arr<f64>>::u();
        rr_4171 = (((r_4168 * r_4168) as f64) + ((r_4168 as f64) * 0.6));
        q_2_8746 = self.f_C_1(&q_4169);;
        j_4173 = (-r_4168);;
        'l1: while (j_4173 <= r_4168) {
            i_4172 = (-r_4168);;
            'l2: while (i_4172 <= r_4168) {
                if ((((i_4172 * i_4172) + (j_4173 * j_4173)) as f64) <= rr_4171) {
                    self.f_px_616_0((cx_4166 + i_4172), (cy_4167 + j_4173), &q_2_8746, a_4170);
                }
                i_4172 = i_4172 + 1;
            }
            j_4173 = j_4173 + 1;
        }
    }

    fn f_rect_617_0(&self, x_4144: i64, y_4145: i64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8744: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8744 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8744, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_0(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_0(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_cshade_951(&self, S_6669: &R<S8>, R_6670: &Arr<Arr<f64>>, lf_6671: f64, g_6672: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6673: f64 = f64::NAN;
        let mut a_6674: R<S23> = <R<S23>>::u();
        let mut b_6675: R<S23> = <R<S23>>::u();
        let mut av_6676: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6677: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6678: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6679: Ta<f32> = <Ta<f32>>::u();
        let mut i_6680: i64 = 0;
        let mut n_6681: i64 = 0;
        let mut j_6682: i64 = 0;
        let mut v_6683: f64 = f64::NAN;
        let mut z_6684: f64 = f64::NAN;
        let mut q_6685: Arr<f64> = <Arr<f64>>::u();
        let mut h_6686: f64 = f64::NAN;
        let mut x_6687: i64 = 0;
        let mut y_6688: i64 = 0;
        let mut dx_6689: f64 = f64::NAN;
        let mut dy_6690: f64 = f64::NAN;
        let mut a0_6691: f64 = f64::NAN;
        let mut a1_6692: f64 = f64::NAN;
        let mut a2_6693: f64 = f64::NAN;
        let mut fl_6694: bool = false;
        let mut lx_6695: f64 = f64::NAN;
        let mut ly_6696: f64 = f64::NAN;
        let mut h_2_9564: f64 = f64::NAN;
        f_6673 = m::min(1.0, (S_6669.d[13].get() / ((35 + 4) as f64)));
        a_6674 = S_6669.fA_.get();
        b_6675 = S_6669.fB_.get();
        av_6676 = a_6674.v_.get();
        bv_6677 = b_6675.v_.get();
        aa_6678 = a_6674.a_.get();
        ba_6679 = b_6675.a_.get();
        i_6680 = 0;
        n_6681 = (35 * 128);
        j_6682 = 0;
        fl_6694 = (lf_6671 > 0.01);
        lx_6695 = S_6669.d[33].get();
        ly_6696 = S_6669.d[35].get();
        'l1: while (i_6680 < n_6681) {
            'c1: {
                v_6683 = (aa_6678.get(i_6680) + ((ba_6679.get(i_6680) - aa_6678.get(i_6680)) * f_6673));;
                if (v_6683 < 0.03) {
                    break 'c1;
                }
                z_6684 = (av_6676.get(i_6680) + ((bv_6677.get(i_6680) - av_6676.get(i_6680)) * f_6673));;
                q_6685 = R_6670.get((i32f((z_6684 * 24.0)) | i32i(0)));;
                a0_6691 = q_6685.get(0);;
                a1_6692 = q_6685.get(1);;
                a2_6693 = q_6685.get(2);;
                if fl_6694 {
                    x_6687 = (i32i(i_6680) & i32i(127));;
                    y_6688 = (i32i(i_6680) >> (7 & 31));;
                    dx_6689 = ((x_6687 as f64) - lx_6695);;
                    dy_6690 = ((y_6688 as f64) - ly_6696);;
                    h_6686 = (1.0 - (((dx_6689 * dx_6689) + ((dy_6690 * dy_6690) * 1.6)) / 560.0));;
                    h_2_9564 = (if (h_6686 > 0.0) { (((h_6686 * h_6686) * lf_6671) * (0.3 + (0.95 * z_6684))) } else { 0.0 });;
                    if (h_2_9564 > 0.94) {
                        h_2_9564 = 0.94;;
                    }
                    a0_6691 = (a0_6691 + ((g_6672.get(0) - a0_6691) * h_2_9564));;
                    a1_6692 = (a1_6692 + ((g_6672.get(1) - a1_6692) * h_2_9564));;
                    a2_6693 = (a2_6693 + ((g_6672.get(2) - a2_6693) * h_2_9564));;
                }
                { let t0 = j_6682; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6691 - (l_g_fb_5.geti(j_6682) as f64)) * v_6683)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6682 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6692 - (l_g_fb_5.geti((j_6682 + 1)) as f64)) * v_6683)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6682 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6693 - (l_g_fb_5.geti((j_6682 + 2)) as f64)) * v_6683)); l_g_fb_5.set(t6, t8);  };
            }
            i_6680 = i_6680 + 1; j_6682 = (j_6682 + 3);;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S26>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8654: f64 = f64::NAN;
        let mut u_4_8656: f64 = f64::NAN;
        let mut n_2_8658: i64 = 0;
        let mut n_3_8659: i64 = 0;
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
                n_2_8658 = 0;;
                'l3: while (n_2_8658 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8658), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8658) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8658) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8658) * hw_3877[2])));;
                    n_2_8658 = n_2_8658 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8654 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8654)) + (self.f_lum_601(&b_3886) * u_2_8654)));;
                    n_3_8659 = 0;;
                    'l4: while (n_3_8659 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8659) * (1.0 - u_2_8654)) + (b_3886.get(n_3_8659) * u_2_8654)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8659); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8659))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8659 = n_3_8659 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8656 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8656)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8656)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8656)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S26>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S30> = <R<S30>>::u();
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
        let mut q_2_8641: f64 = f64::NAN;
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
                    q_2_8641 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8641) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8641 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8641 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8641 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8641) * a_3862) + (H_3849.getf((q_2_8641 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8641 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8641 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8641) * a_3862) + (U_3850.getf((q_2_8641 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8641 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8641 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S26>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S26>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S30> = <R<S30>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S26>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S26>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S30> = <R<S30>>::u();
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
        let mut lean_2_8677: f64 = f64::NAN;
        let mut run_2_8678: i64 = 0;
        let mut x_3_8680: i64 = 0;
        let mut k_3_8682: i64 = 0;
        let mut k_4_8683: f64 = f64::NAN;
        let mut k_5_8684: i64 = 0;
        let mut k_6_8685: i64 = 0;
        let mut k_7_8686: i64 = 0;
        let mut y0_3_8688: f64 = f64::NAN;
        let mut g_3_8690: f64 = f64::NAN;
        let mut n_3_8692: f64 = f64::NAN;
        let mut y_3_8695: f64 = f64::NAN;
        let mut y_4_8696: i64 = 0;
        let mut v_3_8698: f64 = f64::NAN;
        let mut v_4_8699: f64 = f64::NAN;
        let mut xx_2_8700: f64 = f64::NAN;
        let mut d_2_8701: i64 = 0;
        let mut i_3_8703: i64 = 0;
        let mut bn_3_8705: i64 = 0;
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
        x_3_8680 = best_3939;;
        k_3_8682 = (x_3_8680 - X_3915);;
        y0_3_8688 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8682) as f64));;
        g_3_8690 = self.f_gnd_603_0(&f_3914, x_3_8680);;
        f_3914.bx_.set((x_3_8680 as f64));;
        f_3914.by_.set(y0_3_8688);;
        n_3_8692 = (g_3_8690 - y0_3_8688);;
        lean_2_8677 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8698 = 0.0;;
        run_2_8678 = 0;;
        xx_3941 = (x_3_8680 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8695 = (y0_3_8688 - 3.0);;
        'l3: while (y_3_8695 < g_3_8690) {
            if ({ let o_ = run_2_8678; run_2_8678 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8680 as f64))) > (3.0 + (n_3_8692 * 0.2))) { (if (xx_3941 > (x_3_8680 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8683 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8698 = (((d_3928 as f64) * (if (k_4_8683 < 0.3) { 0.2 } else { (if (k_4_8683 < 0.65) { 0.5 } else { (if (k_4_8683 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8677);;
                run_2_8678 = (if ((v_3_8698 * v_3_8698) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8698), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8684 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8695, (if (y_3_8695 < y0_3_8688) { (0.35 + (0.2 * ((y_3_8695 - y0_3_8688) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8684 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8684 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8684) {
                    self.f_put_606(bn_3932, y_3_8695, (if (y_3_8695 < y0_3_8688) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8684 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8695, v_3_8698]);
            y_3_8695 = y_3_8695 + 1.0;
        }
        bn_3_8705 = (if (n_3_8692 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8703 = 0;;
        'l5: while (i_3_8703 < bn_3_8705) {
            'c5: {
                k_6_8685 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8703 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8705 as f64))) * n_3_8692))));;
                if (k_6_8685 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8685)[0];;
                by_3934 = S_3937.at(k_6_8685)[1];;
                d_2_8701 = (if ((i_3_8703 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8701 = (-d_2_8701);;
                }
                len_3935 = m::min(((g_3_8690 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8692)))) as f64));;
                v_4_8699 = ((d_2_8701 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8700 = (bx_3933 + (d_2_8701 as f64));;
                y_4_8696 = 1;;
                'l6: while ((y_4_8696 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8700)), (by_3934 + (y_4_8696 as f64)), (0.72 - ((0.5 * (y_4_8696 as f64)) / len_3935)), &f_3914);
                    k_7_8686 = i64f(m::round(xx_2_8700));;
                    xx_2_8700 = (xx_2_8700 + (v_4_8699 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8700)) - k_7_8686)).abs() > 1) && ((y_4_8696 as f64) < len_3935)) {
                        self.f_put_606((k_7_8686 + d_2_8701), (by_3934 + (y_4_8696 as f64)), (0.66 - ((0.5 * (y_4_8696 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8696 = y_4_8696 + 1;
                }
            }
            i_3_8703 = i_3_8703 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S26>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7404: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7404 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7404; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7404) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7404 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7404 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7404 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7404 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S26>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8713: f64 = f64::NAN;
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
                    q_2_8713 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8713)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8713)), (hb_3965 + ((246.0 - hb_3965) * q_2_8713)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S26>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S30> = <R<S30>>::u();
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
        let mut E_4005: R<S31> = <R<S31>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8715: f64 = f64::NAN;
        let mut R_2_8716: f64 = f64::NAN;
        let mut x_3_8719: f64 = f64::NAN;
        let mut x_4_8720: f64 = f64::NAN;
        let mut v_3_8722: f64 = f64::NAN;
        let mut v_4_8723: f64 = f64::NAN;
        let mut v_5_8724: f64 = f64::NAN;
        let mut v_6_8725: f64 = f64::NAN;
        let mut v_7_8726: f64 = f64::NAN;
        let mut v_8_8727: f64 = f64::NAN;
        let mut y_3_8729: f64 = f64::NAN;
        let mut y_4_8730: f64 = f64::NAN;
        let mut E_2_8732: R<S31> = <R<S31>>::u();
        let mut q_2_8733: f64 = f64::NAN;
        let mut p_3_8735: f64 = f64::NAN;
        let mut j_3_8738: f64 = f64::NAN;
        let mut i_3_8742: f64 = f64::NAN;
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
            R_2_8716 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8722 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8716);;
                if (v_3_8722 > 0.0) {
                    v_3_8722 = (v_3_8722 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8722) * v_3_8722)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8729 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8729 < h_3985) && ((y_3_8729 + Y_3987) < f_3974.y1_.get())) && ((y_3_8729 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8729 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8719 = xa_4000;;
            'l4: while (x_3_8719 < xb_4001) {
                'c4: {
                    e_2_8715 = 0.0;;
                    if ((x_3_8719 < 0.0) || (x_3_8719 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8719 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8719 < 0.0) { (((y_3_8729 * L_4006) - 1.0) - x_3_8719) } else { (((y_3_8729 * M_4007) + x_3_8719) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8715 = E_4005.m_.r().getf((if (x_3_8719 < 0.0) { (-1.0 - x_3_8719) } else { (x_3_8719 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8729 * w_3984) + x_3_8719);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8719 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8719));;
                            } else {
                                if (x_3_8719 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8719 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8729 + Y_3987) * bw_3976) + x_3_8719) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8723 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8715 != 0.0) {
                        v_4_8723 = (v_4_8723 + ((E_4005.v_.r().getf(q_3997) - v_4_8723) * e_2_8715));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8719 + 50.0)) * m_3982.gy_.r().getf(y_3_8729));;
                        v_4_8723 = (v_4_8723 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8723))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8724 = ((((i64f(m::floor(((v_4_8723 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8724 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8724 = 7.99;;
                        }
                        k_3996 = (v_5_8724 - ((i32f(v_5_8724) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8724) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8723) | i32i(0));;
                        v_4_8723 = (v_4_8723 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8723 } else { (if (v_4_8723 > 0.68) { ((v_4_8723 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8725 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8725 = (v_6_8725 + ((hz_4010.get(0) - v_6_8725) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8725 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8726 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8726 = (v_7_8726 + ((hz_4010.get(1) - v_7_8726) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8726 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8727 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8727 = (v_8_8727 + ((hz_4010.get(2) - v_8_8727) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8727 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8719 = x_3_8719 + 1.0;
            }
            y_3_8729 = y_3_8729 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8730 = f_3974.y0_.get();;
            'l5: while (y_4_8730 < Y_3987) {
                x_4_8720 = f_3974.x0_.get();;
                'l6: while (x_4_8720 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8735 = (x_4_8720 - (X_3986 as f64));;
                        if ((p_3_8735 < (-L_4006)) || (p_3_8735 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8735 < 0.0) || (p_3_8735 >= w_3984)) {
                            E_2_8732 = m_3982.en_.r().get((if (p_3_8735 < 0.0) { 0 } else { 1 }));;
                            q_2_8733 = (if (p_3_8735 < 0.0) { (-1.0 - p_3_8735) } else { (p_3_8735 - w_3984) });;
                            if ((E_2_8732.k_.r().getf(q_2_8733) * m_3982.a_.r().get(E_2_8732.p_.r().getif(q_2_8733))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8735) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8738 = (((y_4_8730 * bw_3976) + x_4_8720) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8738 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8742 = (((Y_3987 * bw_3976) + x_4_8720) * 3.0);;
                        buf_3975.setif(j_3_8738, buf_3975.getif(i_3_8742));;
                        buf_3975.setif((j_3_8738 + 1.0), buf_3975.getif((i_3_8742 + 1.0)));;
                        buf_3975.setif((j_3_8738 + 2.0), buf_3975.getif((i_3_8742 + 2.0)));;
                    }
                    x_4_8720 = x_4_8720 + 1.0;
                }
                y_4_8730 = y_4_8730 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_px_616_1(&self, x_4139: i64, y_4140: i64, q_4141: [f64; 3], a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141;
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0) && (y_4140 >= 0)) && (x_4139 < 128)) && (y_4140 < 64)) {
            return;
        }
        i_4143 = ((((i32i(y_4140) | i32i(0)) * 128) + (i32i(x_4139) | i32i(0))) * 3);
        if (a_4142.is_nan() || (a_4142 >= 1.0)) {
            l_g_fb_5.set(i_4143, q_4141[0]);;
            l_g_fb_5.set((i_4143 + 1), q_4141[1]);;
            l_g_fb_5.set((i_4143 + 2), q_4141[2]);;
        } else {
            if (a_4142 > 0.0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141[0] - (l_g_fb_5.geti(i_4143) as f64)) * a_4142)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141[1] - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * a_4142)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141[2] - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * a_4142)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_bow_1007(&self, S_7272: &R<S8>, k_7273: &R<S12>, v_7274: f64) {
        let mut x_7275: i64 = 0;
        let mut y_7276: i64 = 0;
        let mut r_7277: f64 = f64::NAN;
        y_7276 = 0;;
        'l1: while (y_7276 < 34) {
            x_7275 = 30;;
            'l2: while (x_7275 < 128) {
                r_7277 = m::sqrt(((((x_7275 - 92) * (x_7275 - 92)) + ((y_7276 - 54) * (y_7276 - 54))) as f64));;
                if ((r_7277 < 50.0) && (r_7277 >= 43.0)) {
                    self.f_px_616_1(x_7275, y_7276, self.g_RBQ_6584.get(5.min((i32f((((50.0 - r_7277) / 7.0) * 6.0)) | i32i(0)))), ((0.5 * v_7274) * m::min(m::min(1.0, ((50.0 - r_7277) * 1.2)), ((r_7277 - 42.4) * 1.2))));
                }
                x_7275 = x_7275 + 1;
            }
            y_7276 = y_7276 + 1;
        }
    }

    fn f_paint_961(&self, k_6764: &R<S12>, S_6765: &R<S8>, Q_6766: &Arr<Arr<f64>>) {
        let l_g_WB_6501 = self.g_WB_6501.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut L_6767: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6768: i64 = 0;
        let mut j_6769: i64 = 0;
        let mut m_6770: i64 = 0;
        let mut q_6771: Arr<f64> = <Arr<f64>>::u();
        let mut x_6772: i64 = 0;
        let mut y_6773: i64 = 0;
        let mut a_6774: f64 = f64::NAN;
        let mut r_6775: f64 = f64::NAN;
        let mut g_6776: f64 = f64::NAN;
        let mut b_6777: f64 = f64::NAN;
        let mut z_6778: f64 = f64::NAN;
        let mut sc_6779: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6780: f64 = f64::NAN;
        let mut fw_6781: f64 = f64::NAN;
        let mut st_6782: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut d1_6783: f64 = f64::NAN;
        let mut hz_6784: Arr<f64> = <Arr<f64>>::u();
        let mut hp_6785: f64 = f64::NAN;
        let mut sq_6786: Arr<f64> = <Arr<f64>>::u();
        let mut vi_6787: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6788: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6789: Arr<f64> = <Arr<f64>>::u();
        let mut md_6790: Arr<f64> = <Arr<f64>>::u();
        let mut fu_6791: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6792: Arr<f64> = <Arr<f64>>::u();
        let mut wq_6793: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6794: Arr<f64> = <Arr<f64>>::u();
        let mut t9_6795: f64 = f64::NAN;
        let mut dr_6796: Arr<f64> = <Arr<f64>>::u();
        let mut un_6797: f64 = f64::NAN;
        let mut z_2_9611: f64 = f64::NAN;
        let mut z_3_9612: f64 = f64::NAN;
        let mut z_4_9613: f64 = f64::NAN;
        let mut z_5_9614: f64 = f64::NAN;
        let mut z_6_9615: f64 = f64::NAN;
        let mut z_7_9616: f64 = f64::NAN;
        let mut q_3_9619: f64 = f64::NAN;
        let mut q_4_9620: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9621: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9622: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9623: Arr<f64> = <Arr<f64>>::u();
        L_6767 = Arr::<Arr<f64>>::of(vec![]);
        sc_6779 = k_6764.sc_.get();
        cv_6780 = S_6765.d[10].get();
        fw_6781 = S_6765.d[22].get();
        st_6782 = k_6764.straw_.get();
        d1_6783 = S_6765.d[14].get();
        hz_6784 = Q_6766.get(2);
        hp_6785 = S_6765.d[28].get();
        sq_6786 = self.f_mix_615(&sc_6779, &Q_6766.get(17), 0.26);
        vi_6787 = self.f_T3_624(&k_6764, &Arr::of(vec![140.0, 124.0, 224.0]), &Arr::of(vec![112.0, 72.0, 140.0]), &Arr::of(vec![60.0, 60.0, 152.0]));
        gd_6788 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(13), &Q_6766.get(12), 0.25), &st_6782.get(2), m::min(1.0, (d1_6783 * 1.2)));
        lt_6789 = self.f_mix_615(&Q_6766.get(9), &st_6782.get(1), d1_6783);
        md_6790 = self.f_mix_615(&Q_6766.get(10), &st_6782.get(1), d1_6783);
        fu_6791 = self.f_mix_615(&Q_6766.get(11), &st_6782.get(2), d1_6783);
        hi_6792 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(12), &Q_6766.get(9), 0.35), &Arr::of(vec![255.0, 255.0, 255.0]), (0.12 * k_6764.dw_.get()));
        wq_6793 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(2), &Q_6766.get(1), 0.55), &Q_6766.get(5), 0.5);
        wd_6794 = self.f_mix_615(&wq_6793, &Q_6766.get(17), 0.42);
        t9_6795 = k_6764.t_.get();
        dr_6796 = self.f_mix_615(&Q_6766.get(16), &Q_6766.get(17), 0.3);
        un_6797 = S_6765.w_.r().get(11);
        if (un_6797 > 0.02) {
            hi_6792 = self.f_mix_615(&hi_6792, &self.f_mix_615(&Q_6766.get(9), &Arr::of(vec![212.0, 228.0, 220.0]), 0.5), un_6797);;
        }
        {  let t0 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(7), &vi_6787, 0.34), &hz_6784, 0.42); L_6767.set(1, t0); };
        {  let t1 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(7), &vi_6787, 0.42), &Q_6766.get(17), 0.12); L_6767.set(2, t1); };
        {  let t2 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(9), &Q_6766.get(8), 0.35), &st_6782.get(1), (d1_6783 * 0.7)); L_6767.set(3, t2); };
        {  let t3 = self.f_mix_615(&Q_6766.get(8), &st_6782.get(1), (d1_6783 * 0.8)); L_6767.set(4, t3); };
        {  let t4 = self.f_mix_615(&self.f_mix_615(&Q_6766.get(9), &Q_6766.get(8), 0.25), &st_6782.get(1), (d1_6783 * 0.7)); L_6767.set(7, t4); };
        if (cv_6780 > 0.02) {
            {  let t5 = self.f_mix_615(&L_6767.get(1), &self.f_mix_615(&sc_6779, &L_6767.get(1), 0.45), cv_6780); L_6767.set(1, t5); };
            {  let t6 = self.f_mix_615(&L_6767.get(2), &self.f_mix_615(&sc_6779, &L_6767.get(2), 0.3), cv_6780); L_6767.set(2, t6); };
        }
        y_6773 = 22;;
        'l1: while (y_6773 < 64) {
            a_6774 = (if ((y_6773 > 36) && (y_6773 < 50)) { ((((50 - y_6773) as f64) / 13.0) * 0.3) } else { 0.0 });;
            x_6772 = 0;; i_6768 = (y_6773 * 128);;
            'l2: while (x_6772 < 128) {
                'c2: {
                    m_6770 = self.g_GT_6482.r().geti(i_6768);;
                    if !(m_6770 != 0) {
                        break 'c2;
                    }
                    j_6769 = (i_6768 * 3);;
                    if (m_6770 == 5) {
                        r_6775 = md_6790.get(0);;
                        g_6776 = md_6790.get(1);;
                        b_6777 = md_6790.get(2);;
                        z_6778 = self.g_GL_6487.r().get(i_6768);;
                        if (z_6778 > 0.0) {
                            r_6775 = (r_6775 + ((lt_6789.get(0) - r_6775) * z_6778));;
                            g_6776 = (g_6776 + ((lt_6789.get(1) - g_6776) * z_6778));;
                            b_6777 = (b_6777 + ((lt_6789.get(2) - b_6777) * z_6778));;
                        }
                        z_2_9611 = self.g_GF_6486.r().get(i_6768);;
                        if (z_2_9611 > 0.0) {
                            r_6775 = (r_6775 + ((fu_6791.get(0) - r_6775) * z_2_9611));;
                            g_6776 = (g_6776 + ((fu_6791.get(1) - g_6776) * z_2_9611));;
                            b_6777 = (b_6777 + ((fu_6791.get(2) - b_6777) * z_2_9611));;
                        }
                        z_3_9612 = self.g_GG_6485.r().get(i_6768);;
                        if (z_3_9612 > 0.0) {
                            r_6775 = (r_6775 + ((gd_6788.get(0) - r_6775) * z_3_9612));;
                            g_6776 = (g_6776 + ((gd_6788.get(1) - g_6776) * z_3_9612));;
                            b_6777 = (b_6777 + ((gd_6788.get(2) - b_6777) * z_3_9612));;
                        }
                        z_4_9613 = (l_g_WB_6501.get(self.g_GU_6489.r().geti(i_6768)) * (1.0 - self.g_GF_6486.r().get(i_6768)));;
                        if (z_4_9613 > 0.02) {
                            r_6775 = (r_6775 + ((hi_6792.get(0) - r_6775) * z_4_9613));;
                            g_6776 = (g_6776 + ((hi_6792.get(1) - g_6776) * z_4_9613));;
                            b_6777 = (b_6777 + ((hi_6792.get(2) - b_6777) * z_4_9613));;
                        }
                        if ((cv_6780 > 0.02) && ((cv_6780 * 1.3) > ((self.g_GS_6483.r().get(i_6768) + (self.g_GF_6486.r().get(i_6768) * (-0.1))) + 0.12))) {
                            q_6771 = (if ((self.g_GF_6486.r().get(i_6768) > 0.4) || ((self.g_GG_6485.r().get(i_6768) > 0.4) && (y_6773 > 43))) { sq_6786.clone() } else { sc_6779.clone() });;
                            r_6775 = q_6771.get(0);;
                            g_6776 = q_6771.get(1);;
                            b_6777 = q_6771.get(2);;
                        } else {
                            if ((hp_6785 > 0.02) && ((hp_6785 * 0.62) > (self.g_GS_6483.r().get(i_6768) + 0.08))) {
                                r_6775 = sc_6779.get(0);;
                                g_6776 = sc_6779.get(1);;
                                b_6777 = sc_6779.get(2);;
                            }
                        }
                    } else {
                        if (m_6770 == 6) {
                            z_5_9614 = self.g_GL_6487.r().get(i_6768);;
                            q_3_9619 = (if (z_5_9614 < 0.0) { (-z_5_9614) } else { z_5_9614 });;
                            q_4_9620 = (if ((q_3_9619 < 0.24) && (y_6773 > 42)) { k_6764.mid_.get() } else { (if (((q_3_9619 > 0.38) && (q_3_9619 < 0.7)) && (y_6773 > 41)) { k_6764.rut_.get() } else { (if (z_5_9614 < (-0.7)) { k_6764.ln2_.get() } else { k_6764.ln1_.get() }) }) });;
                            r_6775 = q_4_9620.get(0);;
                            g_6776 = q_4_9620.get(1);;
                            b_6777 = q_4_9620.get(2);;
                            if (fw_6781 > 0.02) {
                                z_6_9615 = ((((fw_6781 * 1.12) - self.g_GH_6488.r().get(i_6768)) - (self.g_GW_6484.r().get(i_6768) * 0.22)) + 0.06);;
                                if (z_6_9615 > 0.0) {
                                    q_5_9621 = (if (z_6_9615 < 0.05) { wd_6794.clone() } else { wq_6793.clone() });;
                                    r_6775 = q_5_9621.get(0);;
                                    g_6776 = q_5_9621.get(1);;
                                    b_6777 = q_5_9621.get(2);;
                                } else {
                                    if (z_6_9615 > (-0.12)) {
                                        r_6775 = (r_6775 + ((dr_6796.get(0) - r_6775) * 0.6));;
                                        g_6776 = (g_6776 + ((dr_6796.get(1) - g_6776) * 0.6));;
                                        b_6777 = (b_6777 + ((dr_6796.get(2) - b_6777) * 0.6));;
                                    } else {
                                        r_6775 = (r_6775 + (((dr_6796.get(0) - r_6775) * 0.3) * fw_6781));;
                                        g_6776 = (g_6776 + (((dr_6796.get(1) - g_6776) * 0.3) * fw_6781));;
                                        b_6777 = (b_6777 + (((dr_6796.get(2) - b_6777) * 0.3) * fw_6781));;
                                    }
                                }
                            }
                            if ((cv_6780 > 0.02) && ((cv_6780 * 1.35) > ((self.g_GS_6483.r().get(i_6768) * 0.8) + (if (self.g_GH_6488.r().get(i_6768) < 0.2) { 0.34 } else { 0.06 })))) {
                                q_6_9622 = (if (self.g_GH_6488.r().get(i_6768) < 0.2) { sq_6786.clone() } else { sc_6779.clone() });;
                                r_6775 = q_6_9622.get(0);;
                                g_6776 = q_6_9622.get(1);;
                                b_6777 = q_6_9622.get(2);;
                            } else {
                                if ((hp_6785 > 0.02) && ((hp_6785 * 0.95) > self.g_GS_6483.r().get(i_6768))) {
                                    r_6775 = sc_6779.get(0);;
                                    g_6776 = sc_6779.get(1);;
                                    b_6777 = sc_6779.get(2);;
                                }
                            }
                        } else {
                            q_7_9623 = L_6767.get(m_6770);;
                            r_6775 = q_7_9623.get(0);;
                            g_6776 = q_7_9623.get(1);;
                            b_6777 = q_7_9623.get(2);;
                            if (m_6770 > 2) {
                                if (m_6770 == 4) {
                                    z_7_9616 = (l_g_WB_6501.get(self.g_GU_6489.r().geti(i_6768)) * 0.8);;
                                    r_6775 = (r_6775 + ((hi_6792.get(0) - r_6775) * z_7_9616));;
                                    g_6776 = (g_6776 + ((hi_6792.get(1) - g_6776) * z_7_9616));;
                                    b_6777 = (b_6777 + ((hi_6792.get(2) - b_6777) * z_7_9616));;
                                }
                                if ((cv_6780 > 0.02) && ((cv_6780 * 1.2) > (self.g_GS_6483.r().get(i_6768) + 0.1))) {
                                    r_6775 = sc_6779.get(0);;
                                    g_6776 = sc_6779.get(1);;
                                    b_6777 = sc_6779.get(2);;
                                } else {
                                    if ((hp_6785 > 0.02) && ((hp_6785 * 0.7) > self.g_GS_6483.r().get(i_6768))) {
                                        r_6775 = sc_6779.get(0);;
                                        g_6776 = sc_6779.get(1);;
                                        b_6777 = sc_6779.get(2);;
                                    }
                                }
                            }
                        }
                    }
                    if (a_6774 > 0.0) {
                        r_6775 = (r_6775 + ((hz_6784.get(0) - r_6775) * a_6774));;
                        g_6776 = (g_6776 + ((hz_6784.get(1) - g_6776) * a_6774));;
                        b_6777 = (b_6777 + ((hz_6784.get(2) - b_6777) * a_6774));;
                    }
                    l_g_fb_5.set(j_6769, r_6775);;
                    l_g_fb_5.set((j_6769 + 1), g_6776);;
                    l_g_fb_5.set((j_6769 + 2), b_6777);;
                }
                x_6772 = x_6772 + 1; i_6768 = i_6768 + 1;
            }
            y_6773 = y_6773 + 1;
        }
    }

    fn f_rect_617_1(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8744: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8744 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8744, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_evelight_1010(&self, k_7296: &R<S12>, S_7297: &R<S8>, Q_7298: &Arr<Arr<f64>>, lf_7299: f64, gq_7300: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7301: f64 = f64::NAN;
        let mut b_7302: f64 = f64::NAN;
        let mut g_7303: Arr<f64> = <Arr<f64>>::u();
        let mut m_7304: Arr<f64> = <Arr<f64>>::u();
        let mut d_7305: Arr<f64> = <Arr<f64>>::u();
        let mut x_7306: i64 = 0;
        let mut y_7307: i64 = 0;
        let mut i_7308: i64 = 0;
        let mut v_7309: f64 = f64::NAN;
        let mut u_7310: f64 = f64::NAN;
        let mut q_7311: Arr<f64> = <Arr<f64>>::u();
        let mut f_7312: f64 = f64::NAN;
        let mut X_7313: i64 = 0;
        let mut al_7314: f64 = f64::NAN;
        let mut b_2_9838: f64 = f64::NAN;
        let mut y_2_9839: f64 = f64::NAN;
        let mut i_3_9841: i64 = 0;
        let mut x_3_9843: i64 = 0;
        let mut u_2_9844: f64 = f64::NAN;
        let mut u_4_9846: f64 = f64::NAN;
        let mut v_2_9847: f64 = f64::NAN;
        let mut v_3_9848: f64 = f64::NAN;
        let mut v_5_9850: f64 = f64::NAN;
        a_7301 = (k_7296.k1_.get() * 0.55);
        b_7302 = (k_7296.k2_.get() * 0.34);
        g_7303 = k_7296.gold_.get();
        m_7304 = self.f_C_1(&Arr::of(vec![200.0, 220.0, 255.0]));
        d_7305 = Q_7298.get(17);
        f_7312 = (S_7297.sfr_.r().flash_.get() * 0.36);
        X_7313 = (if (k_7296.nW_.get() > 0.5) { 83 } else { 29 });
        al_7314 = m::max(a_7301, b_7302);
        if ((al_7314 + f_7312) < 0.02) {
            return;
        }
        q_7311 = (if (a_7301 > b_7302) { g_7303.clone() } else { m_7304.clone() });;
        if (f_7312 > al_7314) {
            q_7311 = gq_7300.clone();;
            X_7313 = 60;;
            al_7314 = f_7312;;
        }
        y_7307 = 34;;
        'l1: while (y_7307 < 64) {
            i_7308 = ((y_7307 * 128) * 3);;
            x_7306 = 0;;
            'l2: while (x_7306 < 128) {
                'c2: {
                    if (self.g_GT_6482.r().geti(((y_7307 * 128) + x_7306)) < 3) {
                        break 'c2;
                    }
                    u_7310 = (((x_7306 - X_7313) as f64) / ((y_7307 - 22) as f64));;
                    u_2_9844 = (if (u_7310 < 0.0) { (-u_7310) } else { u_7310 });;
                    v_7309 = ((1.15 - (u_2_9844 * 0.55)) - (((y_7307 - 36) as f64) * 0.012));;
                    if (v_7309 > 0.0) {
                        v_2_9847 = (m::min(1.0, v_7309) * al_7314);;
                        { let t0 = i_7308; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7311.get(0) - (l_g_fb_5.geti(i_7308) as f64)) * v_2_9847)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_7308 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7311.get(1) - (l_g_fb_5.geti((i_7308 + 1)) as f64)) * v_2_9847)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_7308 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7311.get(2) - (l_g_fb_5.geti((i_7308 + 2)) as f64)) * v_2_9847)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        v_3_9848 = ((m::min(1.0, (-v_7309)) * al_7314) * 0.5);;
                        { let t9 = i_7308; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((d_7305.get(0) - (l_g_fb_5.geti(i_7308) as f64)) * v_3_9848)); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (i_7308 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((d_7305.get(1) - (l_g_fb_5.geti((i_7308 + 1)) as f64)) * v_3_9848)); l_g_fb_5.set(t12, t14);  };
                        { let t15 = (i_7308 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((d_7305.get(2) - (l_g_fb_5.geti((i_7308 + 2)) as f64)) * v_3_9848)); l_g_fb_5.set(t15, t17);  };
                    }
                }
                x_7306 = x_7306 + 1; i_7308 = (i_7308 + 3);;
            }
            y_7307 = y_7307 + 1;
        }
        if (a_7301 > 0.04) {
            i_3_9841 = 0;;
            'l3: while (i_3_9841 < 5) {
                y_2_9839 = vg(&([38.0, 42.0, 47.0, 53.0, 60.0]), i_3_9841);;
                u_4_9846 = ((self.f_lanec_955(y_2_9839) - self.f_lanew_956(y_2_9839)) - 1.0);;
                v_5_9850 = (self.f_lanew_956(y_2_9839) * 1.5);;
                x_3_9843 = 0;;
                'l4: while ((x_3_9843 as f64) < v_5_9850) {
                    b_2_9838 = (y_2_9839 + ((((x_3_9843 as f64) * (y_2_9839 - 32.0)) / ((u_4_9846 - 29.0) + 12.0)) * 0.35));;
                    self.f_rect_617_1((u_4_9846 + (x_3_9843 as f64)), b_2_9838, 1, (if (i_3_9841 > 2) { 2 } else { 1 }), &d_7305, ((a_7301 * 0.85) * (1.0 - (((x_3_9843 as f64) / v_5_9850) * 0.6))));
                    x_3_9843 = x_3_9843 + 1;
                }
                i_3_9841 = i_3_9841 + 1;
            }
        }
    }

    fn f_farmland_1009(&self, k_7291: &R<S12>, S_7292: &R<S8>, Q_7293: &Arr<Arr<f64>>, lf_7294: f64, gq_7295: &Arr<f64>) {
        self.f_paint_961(&k_7291, &S_7292, &Q_7293);
        self.f_evelight_1010(&k_7291, &S_7292, &Q_7293, lf_7294, &gq_7295);
    }

    fn f_heavens_1008(&self, k_7278: &R<S12>, S_7279: &R<S8>, Q_7280: &Arr<Arr<f64>>, lf_7281: f64, gq_7282: &Arr<f64>) {
        let mut w_7283: Ta<f64> = <Ta<f64>>::u();
        let mut y_7284: i64 = 0;
        let mut q_7285: Arr<f64> = <Arr<f64>>::u();
        let mut v_7286: f64 = f64::NAN;
        let mut r_7287: i64 = 0;
        let mut R_7288: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s3_7289: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut clr_7290: f64 = f64::NAN;
        let mut y_2_9830: i64 = 0;
        let mut v_2_9831: f64 = f64::NAN;
        let mut v_3_9832: f64 = f64::NAN;
        let mut v_4_9833: f64 = f64::NAN;
        let mut v_5_9834: f64 = f64::NAN;
        let mut q_3_9836: Arr<f64> = <Arr<f64>>::u();
        w_7283 = S_7279.w_.get();
        R_7288 = self.f_ramp24_952(&Arr::<Arr<f64>>::of(vec![Q_7280.get(3), Q_7280.get(4), Q_7280.get(5), Q_7280.get(6)]));
        s3_7289 = Arr::<Arr<f64>>::of(vec![Q_7280.get(0), Q_7280.get(1), Q_7280.get(2)]);
        clr_7290 = ((((w_7283.get(0) + w_7283.get(1)) + w_7283.get(2)) + (w_7283.get(7) * 0.6)) + (w_7283.get(10) * 0.5));
        y_7284 = 0;;
        'l1: while (y_7284 < (35 + 1)) {
            self.f_row_645(y_7284, &self.f_g3_646(&s3_7289, m::pow(((y_7284 as f64) / 35.0), 1.15)));
            y_7284 = y_7284 + 1;
        }
        if (k_7278.nW_.get() > 0.02) {
            {  let t0 = {  let t1 = {  let t2 = {  let t3 = false; k_7278.cloudy_.set(t3); t3 }; k_7278.snow_.set(t2); t2 }; k_7278.rain_.set(t1); t1 }; k_7278.storm_.set(t0); };
            self.f_wStars_91(&k_7278, 0, 26, 46, 57, (clr_7290 * k_7278.nW_.get()));
        }
        v_7286 = (((k_7278.k1_.get() + ((w_7283.get(4) * 0.4) * k_7278.uW_.get())) * (1.0 - (0.75 * w_7283.get(10)))) * (1.0 - self.f_smooth01_150(S_7279.w_.r().get(10), 0.0, 0.5)));;
        if (v_7286 > 0.02) {
            q_7285 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_7280.get(6), 0.3);;
            self.f_halo_953(29.0, 28.0, 44.0, &q_7285, (0.4 * v_7286));
            self.f_halo_953(29.0, 28.0, 17.0, &q_7285, (0.5 * v_7286));
            v_2_9831 = ((k_7278.uW_.get() * k_7278.sunv_.get()) * (1.0 - self.f_clamp_2_0((w_7283.get(10) * 1.5), 0, 1)));;
            if (v_2_9831 > 0.03) {
                self.f_disc_620(29, i64f(m::round((27.0 + (14.0 * k_7278.nW_.get())))), 5, &Arr::of(vec![255.0, 242.0, 192.0]), m::min(1.0, (v_2_9831 * 1.3)));
            }
        }
        v_3_9832 = (w_7283.get(4) * k_7278.dw_.get());;
        if (v_3_9832 > 0.02) {
            self.f_halo_953(60.0, 14.0, 30.0, &Arr::of(vec![255.0, 244.0, 200.0]), (0.45 * v_3_9832));
        }
        v_4_9833 = (w_7283.get(4) * k_7278.nW_.get());;
        if (v_4_9833 > 0.02) {
            self.f_halo_953(80.0, 12.0, 58.0, &Arr::of(vec![216.0, 232.0, 240.0]), (0.64 * v_4_9833));
            self.f_halo_953(80.0, 12.0, 26.0, &Arr::of(vec![232.0, 240.0, 236.0]), (0.33 * v_4_9833));
        }
        v_5_9834 = ((k_7278.moov_.get() * k_7278.nW_.get()) * (1.0 - self.f_smooth01_150(S_7279.w_.r().get(10), 0.0, 0.5)));;
        if (v_5_9834 > 0.02) {
            y_2_9830 = i64f(m::round(S_7279.d[37].get()));;
            r_7287 = 9;;
            self.f_halo_953(83.0, (y_2_9830 as f64), 36.0, &Arr::of(vec![140.0, 164.0, 232.0]), (0.5 * v_5_9834));
            self.f_disc_620(83, y_2_9830, r_7287, &Arr::of(vec![251.0, 240.0, 208.0]), v_5_9834);
            q_3_9836 = Arr::of(vec![220.0, 208.0, 184.0]);;
            self.f_hl_618_0(77, (y_2_9830 - 3), 4, &q_3_9836, v_5_9834);
            self.f_hl_618_0(76, (y_2_9830 - 2), 5, &q_3_9836, v_5_9834);
            self.f_hl_618_0(77, (y_2_9830 - 1), 3, &q_3_9836, v_5_9834);
            self.f_hl_618_0(81, (y_2_9830 + 3), 5, &q_3_9836, v_5_9834);
            self.f_hl_618_0(80, (y_2_9830 + 4), 4, &q_3_9836, v_5_9834);
            self.f_hl_618_0(82, (y_2_9830 - 6), 3, &q_3_9836, v_5_9834);
            self.f_rect_617_0(76, (y_2_9830 + 3), 2, 2, &q_3_9836, v_5_9834);
        }
        self.f_cshade_951(&S_7279, &R_7288, ((lf_7281 * w_7283.get(11)) * 0.7), &gq_7282);
        if tr(S_7279.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7279.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7278.dw_.get(), k_7278.uW_.get(), k_7278.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7280.get(0), Q_7280.get(1), Q_7280.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (S_7279.d[8].get() > 0.01) {
            self.f_bow_1007(&S_7279, &k_7278, self.f_smooth01_150(S_7279.d[8].get(), 0.0, 1.0));
        }
        self.f_farmland_1009(&k_7278, &S_7279, &Q_7280, lf_7281, &gq_7282);
    }

    fn f_F_984(&self, c_7066: &Arr<f64>, k_7033: &R<S12>, vd_7036: f64, sh_7037: &Arr<f64>) -> Arr<f64> {
        let mut z_7067: Arr<f64> = <Arr<f64>>::u();
        z_7067 = self.f_nq_750(&k_7033, &c_7066);
        return (if (vd_7036 > 0.01) { self.f_mix_615(&z_7067, &sh_7037, vd_7036) } else { z_7067.clone() });
    }

    fn f_snowed_982(&self, k_7024: &R<S12>, S_7025: &R<S8>, x0_7026: i64, x1_7027: i64, y_7028: i64, n_7029: f64, sd_7030: i64) {
        let mut x_7031: i64 = 0;
        let mut d_7032: f64 = f64::NAN;
        x_7031 = x0_7026;;
        'l1: while (x_7031 <= x1_7027) {
            d_7032 = (((S_7025.d[10].get() * 1.25) - (0.25 * self.f_hsh_84_0((((x_7031 as f64) * 1.3) + (sd_7030 as f64))))) - (n_7029 * 0.13));;
            if (d_7032 > 0.0) {
                self.f_px_616_0(x_7031, y_7028, &(if (d_7032 < 0.16) { k_7024.sq_.get() } else { k_7024.sc_.get() }), f64::NAN);
            }
            x_7031 = x_7031 + 1;
        }
    }

    fn f_vl_619(&self, x_4161: i64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_0(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_gl9_954(&self, k_6720: &R<S12>, x_6721: i64, y_6722: i64, r_6723: i64, q_6724: &Arr<f64>, a_6725: f64) {
        if k_6720.Q_.get().some() {
            let _ = k_6720.Q_.r().push(R::new(S13 { _0_: Cell::new((x_6721 as f64)), _1_: Cell::new((y_6722 as f64)), _2_: Cell::new((r_6723 as f64)), _3_: JC::new(q_6724.clone()), _4_: Cell::new(a_6725) }));
        } else {
            self.f_halo_953((x_6721 as f64), (y_6722 as f64), (r_6723 as f64), &q_6724, a_6725);
        }
    }

    fn f_farm_983(&self, k_7033: &R<S12>, S_7034: &R<S8>, Q_7035: &Arr<Arr<f64>>) {
        let l_g_WL_6500 = self.g_WL_6500.sl();
        let mut vd_7036: f64 = f64::NAN;
        let mut sh_7037: Arr<f64> = <Arr<f64>>::u();
        let mut i_7038: i64 = 0;
        let mut x_7039: i64 = 0;
        let mut y_7040: i64 = 0;
        let mut n_7041: i64 = 0;
        let mut q_7042: i64 = 0;
        let mut lg_7043: f64 = f64::NAN;
        let mut warm_7044: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7045: Arr<f64> = <Arr<f64>>::u();
        let mut e_7046: i64 = 0;
        let mut r1_7047: i64 = 0;
        let mut r_7048: i64 = 0;
        let mut s1_7050: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7051: Arr<f64> = <Arr<f64>>::u();
        let mut s3_7052: Arr<f64> = <Arr<f64>>::u();
        let mut w1_7053: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7054: Arr<f64> = <Arr<f64>>::u();
        let mut t1_7055: Arr<f64> = <Arr<f64>>::u();
        let mut t2_7056: Arr<f64> = <Arr<f64>>::u();
        let mut t3_7057: Arr<f64> = <Arr<f64>>::u();
        let mut g1_7058: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7059: Arr<f64> = <Arr<f64>>::u();
        let mut g3_7060: Arr<f64> = <Arr<f64>>::u();
        let mut nl_7061: bool = false;
        let mut gl9q_7062: Arr<f64> = <Arr<f64>>::u();
        let mut a_7063: f64 = f64::NAN;
        let mut m_7064: f64 = f64::NAN;
        let mut mq_7065: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9743: i64 = 0;
        let mut x_3_9745: i64 = 0;
        let mut x_4_9746: i64 = 0;
        let mut n_3_9748: i64 = 0;
        let mut e_3_9750: f64 = f64::NAN;
        let mut i_2_9751: i64 = 0;
        let mut i_3_9752: f64 = f64::NAN;
        vd_7036 = k_7033.vd_.get();
        sh_7037 = Q_7035.get(17);
        lg_7043 = S_7034.d[48].get();
        warm_7044 = self.f_C_1(&Arr::of(vec![255.0, 204.0, 92.0]));
        s1_7050 = self.f_F_984(&Arr::of(vec![255.0, 240.0, 216.0]), &k_7033, vd_7036, &sh_7037);
        s2_7051 = self.f_F_984(&Arr::of(vec![220.0, 200.0, 196.0]), &k_7033, vd_7036, &sh_7037);
        s3_7052 = self.f_F_984(&Arr::of(vec![168.0, 152.0, 180.0]), &k_7033, vd_7036, &sh_7037);
        w1_7053 = self.f_F_984(&Arr::of(vec![255.0, 250.0, 240.0]), &k_7033, vd_7036, &sh_7037);
        w2_7054 = self.f_F_984(&Arr::of(vec![208.0, 204.0, 228.0]), &k_7033, vd_7036, &sh_7037);
        t1_7055 = self.f_F_984(&Arr::of(vec![255.0, 148.0, 104.0]), &k_7033, vd_7036, &sh_7037);
        t2_7056 = self.f_F_984(&Arr::of(vec![228.0, 104.0, 76.0]), &k_7033, vd_7036, &sh_7037);
        t3_7057 = self.f_F_984(&Arr::of(vec![180.0, 76.0, 80.0]), &k_7033, vd_7036, &sh_7037);
        g1_7058 = self.f_F_984(&Arr::of(vec![76.0, 160.0, 112.0]), &k_7033, vd_7036, &sh_7037);
        g2_7059 = self.f_F_984(&Arr::of(vec![44.0, 116.0, 104.0]), &k_7033, vd_7036, &sh_7037);
        g3_7060 = self.f_F_984(&Arr::of(vec![28.0, 84.0, 96.0]), &k_7033, vd_7036, &sh_7037);
        nl_7061 = (k_7033.k1_.get() > 0.03);
        gl9q_7062 = k_7033.gold_.get();
        a_7063 = (k_7033.k1_.get() * 0.75);
        m_7064 = (k_7033.k2_.get() * 0.45);
        mq_7065 = self.f_C_1(&Arr::of(vec![212.0, 228.0, 255.0]));
        dk_7045 = self.f_mix_615(&self.f_F_984(&Arr::of(vec![108.0, 124.0, 172.0]), &k_7033, vd_7036, &sh_7037), &warm_7044, lg_7043);;
        y_7040 = 21;;
        'l1: while (y_7040 < 37) {
            x_7039 = (if (y_7040 > 32) { 37 } else { 37 });;
            n_7041 = (if (y_7040 > 31) { 7 } else { 6 });;
            e_7046 = (if (y_7040 > 31) { 0 } else { 0 });;
            self.f_hl_618_0(x_7039, y_7040, n_7041, &s2_7051, f64::NAN);
            self.f_hl_618_0(x_7039, y_7040, 2, &s1_7050, f64::NAN);
            self.f_hl_618_0(((x_7039 + n_7041) - 2), y_7040, 2, &s3_7052, f64::NAN);
            if ((y_7040 % 4) == 1) {
                self.f_px_616_0((x_7039 + 2), y_7040, &s3_7052, f64::NAN);
            }
            if ((y_7040 % 4) == 3) {
                self.f_px_616_0(((x_7039 + 3) + e_7046), y_7040, &s1_7050, f64::NAN);
            }
            if (a_7063 > 0.02) {
                self.f_px_616_0(x_7039, y_7040, &gl9q_7062, a_7063);
            }
            if (m_7064 > 0.02) {
                self.f_hl_618_0(((x_7039 + n_7041) - 1), y_7040, 1, &mq_7065, m_7064);
            }
            y_7040 = y_7040 + 1;
        }
        self.f_rect_617_0(39, 33, 2, 4, &self.f_mix_615(&self.f_F_984(&Arr::of(vec![124.0, 88.0, 112.0]), &k_7033, vd_7036, &sh_7037), &warm_7044, 0.0), f64::NAN);
        self.f_rect_617_0(39, 27, 2, 2, &(if (lg_7043 > 0.02) { self.f_mix_615(&self.f_F_984(&Arr::of(vec![108.0, 108.0, 148.0]), &k_7033, vd_7036, &sh_7037), &warm_7044, (lg_7043 * S_7034.d[2].get())) } else { self.f_F_984(&Arr::of(vec![108.0, 108.0, 148.0]), &k_7033, vd_7036, &sh_7037) }), f64::NAN);
        self.f_hl_618_0(36, 20, 8, &t1_7055, f64::NAN);
        self.f_hl_618_0(37, 19, 6, &t1_7055, f64::NAN);
        self.f_hl_618_0(38, 18, 4, &t2_7056, f64::NAN);
        self.f_hl_618_0(40, 20, 4, &t3_7057, f64::NAN);
        if (S_7034.d[10].get() > 0.05) {
            self.f_snowed_982(&k_7033, &S_7034, 36, 43, 20, 1.0, 5);
            self.f_snowed_982(&k_7033, &S_7034, 37, 42, 19, 0.0, 6);
            self.f_snowed_982(&k_7033, &S_7034, 38, 41, 18, 0.0, 2);
        }
        self.f_rect_617_0(46, 31, 13, 6, &w1_7053, f64::NAN);
        self.f_rect_617_0(56, 31, 3, 6, &w2_7054, f64::NAN);
        self.f_hl_618_0(46, 31, 13, &w2_7054, f64::NAN);
        self.f_rect_617_0(59, 33, 4, 4, &w2_7054, f64::NAN);
        self.f_vl_619(59, 33, 4, &self.f_F_984(&Arr::of(vec![180.0, 176.0, 208.0]), &k_7033, vd_7036, &sh_7037), f64::NAN);
        self.f_rect_617_0(55, 24, 2, 4, &s2_7051, f64::NAN);
        self.f_px_616_0(55, 25, &s1_7050, f64::NAN);
        self.f_px_616_0(55, 26, &s1_7050, f64::NAN);
        self.f_hl_618_0(54, 24, 4, &s1_7050, f64::NAN);
        i_7038 = 0;;
        'l2: while (i_7038 < 4) {
            self.f_hl_618_0(((47 - i_7038) + (if (i_7038 > 2) { 1 } else { 0 })), (27 + i_7038), ((11 + (i_7038 * 2)) - (if (i_7038 > 2) { 1 } else { 0 })), &(if (i_7038 == 0) { t1_7055.clone() } else { (if (i_7038 == 3) { t3_7057.clone() } else { t2_7056.clone() }) }), f64::NAN);
            if ((i_7038 == 1) || (i_7038 == 2)) {
                x_3_9745 = (48 + i_7038);;
                'l3: while (x_3_9745 < 59) {
                    self.f_px_616_0(x_3_9745, (27 + i_7038), &t1_7055, f64::NAN);
                    x_3_9745 = (x_3_9745 + 4);;
                }
            }
            i_7038 = i_7038 + 1;
        }
        self.f_hl_618_0(59, 32, 5, &t2_7056, f64::NAN);
        self.f_hl_618_0(60, 31, 3, &t1_7055, f64::NAN);
        if (a_7063 > 0.02) {
            self.f_vl_619(46, 32, 5, &gl9q_7062, a_7063);
            self.f_px_616_0(47, 27, &gl9q_7062, a_7063);
            self.f_px_616_0(46, 28, &gl9q_7062, a_7063);
            self.f_px_616_0(45, 29, &gl9q_7062, a_7063);
        }
        self.f_rect_617_0(48, 33, 2, 2, &dk_7045, f64::NAN);
        self.f_rect_617_0(55, 33, 2, 2, &dk_7045, f64::NAN);
        self.f_rect_617_0(51, 33, 2, 4, &self.f_F_984(&Arr::of(vec![60.0, 140.0, 148.0]), &k_7033, vd_7036, &sh_7037), f64::NAN);
        self.f_px_616_0(61, 34, &self.f_mix_615(&dk_7045, &w2_7054, 0.2), f64::NAN);
        if (S_7034.d[10].get() > 0.05) {
            i_2_9751 = 0;;
            'l4: while (i_2_9751 < 3) {
                self.f_snowed_982(&k_7033, &S_7034, (47 - i_2_9751), (57 + i_2_9751), (27 + i_2_9751), ((i_2_9751 as f64) * 0.8), 7);
                i_2_9751 = i_2_9751 + 1;
            }
            self.f_snowed_982(&k_7033, &S_7034, 59, 63, 32, 0.5, 3);
            self.f_snowed_982(&k_7033, &S_7034, 60, 62, 31, 0.0, 3);
            self.f_snowed_982(&k_7033, &S_7034, 54, 57, 24, 0.0, 1);
        }
        if ((lg_7043 > 0.05) && (k_7033.dw_.get() < 1.0)) {
            self.f_gl9_954(&k_7033, 49, 35, 9, &Arr::of(vec![255.0, 176.0, 80.0]), ((0.42 * lg_7043) * (1.0 - k_7033.dw_.get())));
            self.f_gl9_954(&k_7033, 56, 35, 9, &Arr::of(vec![255.0, 176.0, 80.0]), ((0.42 * lg_7043) * (1.0 - k_7033.dw_.get())));
        }
        n_3_9748 = 0;;
        'l5: while (n_3_9748 < 2) {
            r1_7047 = (if (n_3_9748 != 0) { 11 } else { 15 });;
            e_3_9750 = l_g_WL_6500.get(self.f_windex_958_0((if (n_3_9748 != 0) { 72 } else { 67 }), 30));;
            y_2_9743 = 0;;
            'l6: while (y_2_9743 < r1_7047) {
                'c6: {
                    i_3_9752 = ((y_2_9743 as f64) / (r1_7047 as f64));;
                    x_4_9746 = ((if (n_3_9748 != 0) { 72 } else { 67 }) + i64f(m::round(((((e_3_9750 * i_3_9752) * i_3_9752) * 2.6) + 0.2))));;
                    q_7042 = (if ((y_2_9743 == 0) || (y_2_9743 > (r1_7047 - 4))) { 1 } else { (if (((n_3_9748 != 0) || (y_2_9743 > (r1_7047 - 7))) || (y_2_9743 == 1)) { 2 } else { 3 }) });;
                    if (y_2_9743 == (r1_7047 - 1)) {
                        q_7042 = 0;;
                    }
                    if (q_7042 == 0) {
                        self.f_px_616_0(x_4_9746, (36 - y_2_9743), &g1_7058, f64::NAN);
                        if (S_7034.d[10].get() > 0.4) {
                            self.f_px_616_0(x_4_9746, (35 - y_2_9743), &k_7033.sc_.get(), f64::NAN);
                        }
                        break 'c6;
                    }
                    r_7048 = (if (q_7042 == 1) { 2 } else { (if (q_7042 == 2) { 3 } else { 4 }) });;
                    self.f_hl_618_0((x_4_9746 - 1), (36 - y_2_9743), r_7048, &g2_7059, f64::NAN);
                    self.f_px_616_0((x_4_9746 - 1), (36 - y_2_9743), &(if (a_7063 > 0.02) { self.f_mix_615(&g1_7058, &gl9q_7062, a_7063) } else { g1_7058.clone() }), f64::NAN);
                    if ((q_7042 == 3) && ((y_2_9743 % 4) != 1)) {
                        self.f_px_616_0(x_4_9746, (36 - y_2_9743), &g1_7058, f64::NAN);
                    }
                    if (r_7048 > 2) {
                        self.f_px_616_0(((x_4_9746 + r_7048) - 2), (36 - y_2_9743), &(if (m_7064 > 0.02) { self.f_mix_615(&g3_7060, &mq_7065, m_7064) } else { g3_7060.clone() }), f64::NAN);
                    }
                    if (((S_7034.d[10].get() > 0.3) && ((y_2_9743 % 4) > 1)) && (y_2_9743 > 1)) {
                        self.f_hl_618_0((x_4_9746 - 1), (36 - y_2_9743), (if (r_7048 > 3) { 2 } else { 1 }), &k_7033.sc_.get(), self.f_clamp_2_0(((S_7034.d[10].get() * 1.6) - 0.4), 0, 1));
                    }
                }
                y_2_9743 = y_2_9743 + 1;
            }
            n_3_9748 = n_3_9748 + 1;
        }
    }

    fn f_wheel_985(&self, k_7068: &R<S12>, S_7069: &R<S8>, Q_7070: &Arr<Arr<f64>>) {
        let mut a_7073: f64 = f64::NAN;
        let mut x_7074: i64 = 0;
        let mut y_7075: i64 = 0;
        let mut d_7076: f64 = f64::NAN;
        let mut v_7077: f64 = f64::NAN;
        let mut w_7078: Arr<f64> = <Arr<f64>>::u();
        let mut s_7079: Arr<f64> = <Arr<f64>>::u();
        let mut h_7080: Arr<f64> = <Arr<f64>>::u();
        v_7077 = k_7068.vd_.get();
        w_7078 = self.f_mix_615(&self.f_nq_750(&k_7068, &Arr::of(vec![255.0, 248.0, 236.0])), &Q_7070.get(17), v_7077);
        s_7079 = self.f_mix_615(&self.f_nq_750(&k_7068, &Arr::of(vec![168.0, 120.0, 132.0])), &Q_7070.get(17), v_7077);
        h_7080 = self.f_mix_615(&self.f_nq_750(&k_7068, &Arr::of(vec![216.0, 88.0, 76.0])), &Q_7070.get(17), v_7077);
        if (k_7068.k1_.get() > 0.03) {
            w_7078 = self.f_mix_615(&w_7078, &k_7068.gold_.get(), (0.5 * k_7068.k1_.get()));;
        }
        self.f_rect_617_0((40 + 6), (22 - 1), 4, 3, &h_7080, f64::NAN);
        self.f_hl_618_0((40 + 5), 22, 2, &s_7079, f64::NAN);
        self.f_px_616_0((40 + 9), (22 - 2), &h_7080, f64::NAN);
        self.f_px_616_0((40 + 9), (22 + 2), &h_7080, f64::NAN);
        y_7075 = (-5);;
        'l1: while (y_7075 <= 5) {
            x_7074 = (-5);;
            'l2: while (x_7074 <= 5) {
                'c2: {
                    d_7076 = m::sqrt((((x_7074 * x_7074) + (y_7075 * y_7075)) as f64));;
                    if (d_7076 > 5.4) {
                        break 'c2;
                    }
                    if (d_7076 > 4.45) {
                        self.f_px_616_0((40 + x_7074), (22 + y_7075), &s_7079, f64::NAN);
                    } else {
                        a_7073 = (((m::atan2((y_7075 as f64), (x_7074 as f64)) - S_7069.d[51].get()) / 6.283185307179586) * 6.0);;
                        a_7073 = (a_7073 - (i64f(m::floor(a_7073)) as f64));;
                        if (d_7076 < 1.5) {
                            self.f_px_616_0((40 + x_7074), (22 + y_7075), &h_7080, f64::NAN);
                        } else {
                            if (a_7073 < 0.5) {
                                self.f_px_616_0((40 + x_7074), (22 + y_7075), &w_7078, f64::NAN);
                            } else {
                                self.f_px_616_0((40 + x_7074), (22 + y_7075), &s_7079, 0.55);
                            }
                        }
                    }
                }
                x_7074 = x_7074 + 1;
            }
            y_7075 = y_7075 + 1;
        }
    }

    fn f_smoke_986(&self, k_7081: &R<S12>, S_7082: &R<S8>, Q_7083: &Arr<Arr<f64>>) {
        let mut i_7084: i64 = 0;
        let mut p_7085: f64 = f64::NAN;
        let mut x_7086: f64 = f64::NAN;
        let mut y_7087: f64 = f64::NAN;
        let mut h_7088: i64 = 0;
        let mut q_7089: Arr<f64> = <Arr<f64>>::u();
        let mut a_7090: f64 = f64::NAN;
        let mut v_7091: f64 = f64::NAN;
        let mut wn_7092: f64 = f64::NAN;
        q_7089 = self.f_mix_615(&self.f_mix_615(&Q_7083.get(2), &Q_7083.get(4), 0.35), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 + (0.4 * k_7081.dw_.get())));
        v_7091 = S_7082.d[41].get();
        wn_7092 = m::min(1.0, S_7082.d[49].get());
        if (v_7091 < 0.05) {
            return;
        }
        i_7084 = 0;;
        'l1: while (i_7084 < 18) {
            p_7085 = (((k_7081.t_.get() * 0.05) + ((i_7084 as f64) / 18.0)) % 1.0);;
            y_7087 = (23.0 - ((p_7085 * 14.0) * (1.0 - (wn_7092 * 0.7))));;
            x_7086 = (((55.0 + (m::sin(((p_7085 * 6.0) + (i_7084 as f64))) * 1.2)) + ((p_7085 * p_7085) * (4.0 + (wn_7092 * 26.0)))) + ((p_7085 * wn_7092) * 8.0));;
            a_7090 = (((v_7091 * 0.5) * (1.0 - p_7085)) * m::min(1.0, (p_7085 * 6.0)));;
            h_7088 = (if (p_7085 < 0.3) { 2 } else { (if (p_7085 < 0.7) { 3 } else { 4 }) });;
            self.f_hl_618_0(i64f(m::round(x_7086)), i64f(m::round(y_7087)), h_7088, &q_7089, a_7090);
            self.f_hl_618_0((i64f(m::round(x_7086)) + 1), (i64f(m::round(y_7087)) - 1), h_7088, &q_7089, a_7090);
            i_7084 = i_7084 + 1;
        }
    }

    fn f_brook_962(&self, k_6798: &R<S12>, S_6799: &R<S8>, Q_6800: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6801: f64 = f64::NAN;
        let mut x_6802: i64 = 0;
        let mut y_6803: i64 = 0;
        let mut i_6804: i64 = 0;
        let mut j_6805: i64 = 0;
        let mut z_6806: f64 = f64::NAN;
        let mut s_6807: f64 = f64::NAN;
        let mut q_6808: Arr<f64> = <Arr<f64>>::u();
        let mut d_6809: Arr<f64> = <Arr<f64>>::u();
        let mut dp_6810: f64 = f64::NAN;
        let mut z_3_9629: f64 = f64::NAN;
        v_6801 = self.f_clamp_2_0(((S_6799.d[22].get() * 1.5) - 0.32), 0, 1);
        q_6808 = self.f_mix_615(&Q_6800.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 + (0.2 * k_6798.dw_.get())));
        d_6809 = self.f_mix_615(&Q_6800.get(1), &Q_6800.get(17), 0.5);
        if (v_6801 < 0.03) {
            return;
        }
        y_6803 = 40;;
        'l1: while (y_6803 < 64) {
            dp_6810 = (60.0 / ((y_6803 - 33) as f64));;
            x_6802 = 14;;
            'l2: while (x_6802 < 70) {
                'c2: {
                    i_6804 = ((y_6803 * 128) + x_6802);;
                    if (self.g_GT_6482.r().geti(i_6804) != 6) {
                        break 'c2;
                    }
                    if (((((S_6799.d[22].get() * 1.12) - self.g_GH_6488.r().get(i_6804)) - (self.g_GW_6484.r().get(i_6804) * 0.22)) + 0.02) < 0.0) {
                        break 'c2;
                    }
                    s_6807 = self.f_n2_944((((self.g_GL_6487.r().get(i_6804) * 4.2) + 9.0) + (m::sin((dp_6810 * 2.2)) * 0.4)), ((dp_6810 * 3.2) + S_6799.d[19].get()));;
                    z_6806 = (if (s_6807 > 0.6) { (((s_6807 - 0.6) * 5.0) * v_6801) } else { (if (s_6807 < 0.32) { (((s_6807 - 0.32) * 4.0) * v_6801) } else { 0.0 }) });;
                    if (z_6806 == 0.0) {
                        break 'c2;
                    }
                    z_6806 = (z_6806 * m::min(1.0, (((y_6803 - 38) as f64) / 14.0)));;
                    j_6805 = (i_6804 * 3);;
                    if (z_6806 > 0.0) {
                        if (z_6806 > 0.72) {
                            z_6806 = 0.72;;
                        }
                        { let t0 = j_6805; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6808.get(0) - (l_g_fb_5.geti(j_6805) as f64)) * z_6806)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6805 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6808.get(1) - (l_g_fb_5.geti((j_6805 + 1)) as f64)) * z_6806)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6805 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6808.get(2) - (l_g_fb_5.geti((j_6805 + 2)) as f64)) * z_6806)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        z_3_9629 = m::min(0.6, (-z_6806));;
                        { let t9 = j_6805; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((d_6809.get(0) - (l_g_fb_5.geti(j_6805) as f64)) * z_3_9629)); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (j_6805 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((d_6809.get(1) - (l_g_fb_5.geti((j_6805 + 1)) as f64)) * z_3_9629)); l_g_fb_5.set(t12, t14);  };
                        { let t15 = (j_6805 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((d_6809.get(2) - (l_g_fb_5.geti((j_6805 + 2)) as f64)) * z_3_9629)); l_g_fb_5.set(t15, t17);  };
                    }
                }
                x_6802 = x_6802 + 1;
            }
            y_6803 = y_6803 + 1;
        }
    }

    fn f_windex_958_2(&self, x_6737: f64, y_6738: f64) -> i64 {
        return self.f_clamp_2_1((i32f(((x_6737 - ((y_6738 - 34.0) * 1.3)) + 50.0)) | i32i(0)), 0, (330 - 1));
    }

    fn f_px_616_2(&self, x_4139: f64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141.clone();
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0.0) && (y_4140 >= 0)) && (x_4139 < 128.0)) && (y_4140 < 64)) {
            return;
        }
        i_4143 = ((((i32i(y_4140) | i32i(0)) * 128) + (i32f(x_4139) | i32i(0))) * 3);
        if (a_4142.is_nan() || (a_4142 >= 1.0)) {
            l_g_fb_5.set(i_4143, q_4141.get(0));;
            l_g_fb_5.set((i_4143 + 1), q_4141.get(1));;
            l_g_fb_5.set((i_4143 + 2), q_4141.get(2));;
        } else {
            if (a_4142 > 0.0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141.get(0) - (l_g_fb_5.geti(i_4143) as f64)) * a_4142)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141.get(1) - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * a_4142)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141.get(2) - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * a_4142)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_px_616_3(&self, x_4139: f64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141.clone();
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0.0) && (y_4140 >= 0.0)) && (x_4139 < 128.0)) && (y_4140 < 64.0)) {
            return;
        }
        i_4143 = ((((i32f(y_4140) | i32i(0)) * 128) + (i32f(x_4139) | i32i(0))) * 3);
        if (a_4142.is_nan() || (a_4142 >= 1.0)) {
            l_g_fb_5.set(i_4143, q_4141.get(0));;
            l_g_fb_5.set((i_4143 + 1), q_4141.get(1));;
            l_g_fb_5.set((i_4143 + 2), q_4141.get(2));;
        } else {
            if (a_4142 > 0.0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141.get(0) - (l_g_fb_5.geti(i_4143) as f64)) * a_4142)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141.get(1) - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * a_4142)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141.get(2) - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * a_4142)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_hl_618_1(&self, x_4156: f64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_1(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_rect_617_2(&self, x_4144: i64, y_4145: i64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8744: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = m::min(128.0, ((x_4144 as f64) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8744 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8744, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4156: i64, y_4157: i64, w_4158: f64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_2(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_heads_968(&self, k_6816: &R<S12>, S_6817: &R<S8>, Q_6818: &Arr<Arr<f64>>, y0_6819: i64, y1_6820: i64) {
        let l_g_WL_6500 = self.g_WL_6500.sl();
        let mut i_6821: i64 = 0;
        let mut n_6822: i64 = 0;
        let mut h_6823: R<S18> = <R<S18>>::u();
        let mut T_6824: Arr<Sym> = <Arr<Sym>>::u();
        let mut w_6825: f64 = f64::NAN;
        let mut x_6826: i64 = 0;
        let mut y_6827: i64 = 0;
        let mut a_6828: i64 = 0;
        let mut b_6829: i64 = 0;
        let mut r_6830: Sym = Sym(0);
        let mut ch_6831: f64 = f64::NAN;
        let mut q_6832: Arr<f64> = <Arr<f64>>::u();
        let mut st_6833: i64 = 0;
        let mut yy_6834: i64 = 0;
        let mut dr_6835: f64 = f64::NAN;
        let mut cl_6836: f64 = f64::NAN;
        let mut ws_6837: f64 = f64::NAN;
        let mut cv_6838: f64 = f64::NAN;
        let mut G_6839: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut P_6840: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut o_6841: f64 = f64::NAN;
        let mut L0_6842: Arr<f64> = <Arr<f64>>::u();
        let mut L1_6843: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9641: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_9642: i64 = 0;
        let mut b_4_9644: i64 = 0;
        n_6822 = self.g_CH_6490.r().len();
        dr_6835 = S_6817.d[14].get();
        cl_6836 = m::max(S_6817.d[26].get(), S_6817.d[40].get());
        ws_6837 = S_6817.d[45].get();
        cv_6838 = S_6817.d[10].get();
        P_6840 = k_6816.PC_.get();
        L0_6842 = self.f_mix_615(&k_6816.LC_.r().get(0), &k_6816.straw_.r().get(1), dr_6835);
        L1_6843 = self.f_mix_615(&k_6816.LC_.r().get(1), &k_6816.straw_.r().get(2), dr_6835);
        i_6821 = 0;;
        'l1: while (i_6821 < n_6822) {
            'c1: {
                h_6823 = self.g_CH_6490.r().get(i_6821);;
                if ((h_6823.y_.get() < (y0_6819 as f64)) || (h_6823.y_.get() >= (y1_6820 as f64))) {
                    break 'c1;
                }
                o_6841 = h_6823.s_.get();;
                w_6825 = l_g_WL_6500.get(self.f_windex_958_2(h_6823.x_.get(), h_6823.y_.get()));;
                x_6826 = i64f(m::round(((h_6823.x_.get() + ((w_6825 * o_6841) * 0.42)) - (o_6841 * 0.5))));;
                y_6827 = i64f(m::round(((((h_6823.y_.get() - (o_6841 * 0.62)) + (if (w_6825 > 0.55) { (((w_6825 - 0.5) * o_6841) * 0.35) } else { 0.0 })) + (if (cl_6836 > h_6823.a_.get()) { (o_6841 * 0.2) } else { 0.0 })) + ((S_6817.d[3].get() * o_6841) * 0.12))));;
                st_6833 = (if (dr_6835 > (0.12 + (h_6823.a_.get() * 0.56))) { 2 } else { (if (cl_6836 > (0.14 + (h_6823.b_.get() * 0.72))) { 1 } else { (if (S_6817.d[56].get() > (0.1 + (h_6823.c_.get() * 0.6))) { (if (h_6823.x_.get() < 56.0) { 4 } else { (if (h_6823.x_.get() > 72.0) { 3 } else { 0 }) }) } else { (if (ws_6837 > (0.1 + (h_6823.c_.get() * 0.8))) { 3 } else { 0 }) }) }) });;
                T_6824 = (if (st_6833 == 2) { self.g_SD_6507.get(o_6841) } else { (if (st_6833 == 1) { self.g_SH_6506.get(o_6841) } else { (if (st_6833 == 3) { self.g_SW_6508.get(o_6841) } else { (if (st_6833 == 4) { self.g_SE_6509.get(o_6841) } else { self.g_SO_6505.get(o_6841) }) }) }) });;
                if ((((dr_6835 < 0.02) && (st_6833 == 1)) && (o_6841 > 3.0)) && (S_6817.d[55].get() > 0.5)) {
                    y_6827 = y_6827 + 1;
                }
                G_6839 = P_6840.get((if (st_6833 == 2) { 2 } else { (if (w_6825 > 0.6) { 1 } else { 0 }) }));;
                if (o_6841 > 2.0) {
                    yy_6834 = (if (o_6841 > 4.0) { 5 } else { (if (o_6841 > 3.0) { 4 } else { 2 }) });;
                    if (st_6833 == 2) {
                        q_6832 = (if (o_6841 > 3.0) { L1_6843.clone() } else { self.f_mix_615(&L0_6842, &k_6816.sc_.get(), (0.45 * cv_6838)) });;
                        b_6829 = (if (o_6841 > 3.0) { i64f(m::round((o_6841 * 0.6))) } else { 3 });;
                        'l2: while ((b_6829 as f64) < ((o_6841 + (yy_6834 as f64)) - ((if (o_6841 > 3.0) { 0 } else { 1 }) as f64))) {
                            self.f_px_616_2((h_6823.x_.get() + (if (o_6841 > 3.0) { 0.5 } else { 0.0 })), (y_6827 + b_6829), &q_6832, f64::NAN);
                            b_6829 = b_6829 + 1;
                        }
                    } else {
                        b_2_9642 = 0;;
                        'l3: while (b_2_9642 < yy_6834) {
                            self.f_px_616_3((h_6823.x_.get() + ((((x_6826 as f64) + (o_6841 * 0.5)) - h_6823.x_.get()) * (1.0 - ((b_2_9642 as f64) / (yy_6834 as f64))))), ((((y_6827 as f64) + o_6841) - 1.0) + (b_2_9642 as f64)), &L1_6843, f64::NAN);
                            b_2_9642 = b_2_9642 + 1;
                        }
                    }
                    if (st_6833 == 2) {
                        if (o_6841 > 3.0) {
                            self.f_px_616_3((h_6823.x_.get() - 0.5), (((y_6827 as f64) + o_6841) + 1.0), &L0_6842, f64::NAN);
                            self.f_px_616_3((h_6823.x_.get() - 0.5), (((y_6827 as f64) + o_6841) + 2.0), &L0_6842, f64::NAN);
                        }
                    } else {
                        if (o_6841 > 3.0) {
                            self.f_hl_618_1((h_6823.x_.get() - 4.0), (((y_6827 as f64) + o_6841) + 1.0), 4, &L0_6842, f64::NAN);
                            self.f_hl_618_1((h_6823.x_.get() - 3.0), (((y_6827 as f64) + o_6841) + 2.0), 3, &L1_6843, f64::NAN);
                            self.f_hl_618_1((h_6823.x_.get() + 1.0), (((y_6827 as f64) + o_6841) + 2.0), 4, &L0_6842, f64::NAN);
                            self.f_hl_618_1((h_6823.x_.get() + 1.0), (((y_6827 as f64) + o_6841) + 3.0), 3, &L1_6843, f64::NAN);
                        } else {
                            if (st_6833 != 2) {
                                self.f_px_616_3((h_6823.x_.get() - 1.0), ((y_6827 as f64) + o_6841), &L0_6842, f64::NAN);
                            }
                        }
                    }
                }
                b_4_9644 = 0;;
                'l4: while (b_4_9644 < T_6824.len()) {
                    r_6830 = T_6824.get(b_4_9644);;
                    a_6828 = 0;;
                    'l5: while (a_6828 < self.st.len(r_6830)) {
                        'c5: {
                            ch_6831 = self.st.code_at(r_6830, (a_6828 as f64));;
                            if (ch_6831 == 46.0) {
                                break 'c5;
                            }
                            self.f_px_616_0((x_6826 + a_6828), (y_6827 + b_4_9644), &G_6839.getf(ch_6831), f64::NAN);
                        }
                        a_6828 = a_6828 + 1;
                    }
                    b_4_9644 = b_4_9644 + 1;
                }
                if ((cv_6838 > 0.1) && (cv_6838 > (h_6823.b_.get() * 0.7))) {
                    q_3_9641 = k_6816.sc_.get();;
                    if (o_6841 < 3.0) {
                        self.f_px_616_0((x_6826 + (if (o_6841 > 1.0) { 1 } else { 0 })), (y_6827 - (if (o_6841 > 1.0) { 1 } else { 0 })), &q_3_9641, f64::NAN);
                    } else {
                        if (st_6833 == 2) {
                            self.f_hl_618_0((x_6826 + (if (o_6841 > 4.0) { 2 } else { 1 })), y_6827, (if (o_6841 > 5.0) { 3 } else { 2 }), &q_3_9641, f64::NAN);
                        } else {
                            self.f_hl_618_0((x_6826 + (if (o_6841 > 4.0) { 2 } else { 1 })), y_6827, (if (o_6841 > 4.0) { 4 } else { (if (o_6841 > 3.0) { 3 } else { 2 }) }), &q_3_9641, f64::NAN);
                            if ((o_6841 > 3.0) && (cv_6838 > 0.6)) {
                                self.f_hl_618_2((x_6826 + 1), (y_6827 + 1), o_6841, &q_3_9641, f64::NAN);
                            }
                        }
                    }
                }
            }
            i_6821 = i_6821 + 1;
        }
    }

    fn f_fogs_1011(&self, k_7315: &R<S12>, S_7316: &R<S8>, q_7317: &Arr<f64>, wf_7318: f64, m_7319: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7320: i64 = 0;
        let mut y_7321: i64 = 0;
        let mut b_7322: f64 = f64::NAN;
        let mut v_7323: f64 = f64::NAN;
        let mut j_7324: i64 = 0;
        let mut F_7325: Ta<f32> = <Ta<f32>>::u();
        let mut y_3_9852: i64 = 0;
        let mut x_3_9854: i64 = 0;
        let mut b_2_9856: f64 = f64::NAN;
        if (wf_7318 < 0.02) {
            return;
        }
        if !S_7316.fgs_.get().some() {
            S_7316.fgs_.set(Arr::<Ta<f32>>::of(vec![<Ta<f32>>::u(), <Ta<f32>>::u(), <Ta<f32>>::u(), <Ta<f32>>::u()]));;
        }
        F_7325 = S_7316.fgs_.r().get(m_7319);;
        if !F_7325.clone().some() {
            F_7325 = { let t0 = S_7316.fgs_.get(); let t1 = m_7319; let t2 = Ta::<f32>::new(8192.0); t0.set(t1, t2.clone()); t2 };;
        }
        if (((S_7316.d[20].get() % 4.0) == (m_7319 as f64)) || (S_7316.d[18].get() != 3.0)) {
            S_7316.d[18].set(((i32f(S_7316.d[18].get()) | i32i(m_7319)) as f64));;
            y_7321 = (if (m_7319 == 1) { 0 } else { 25 });;
            'l1: while (y_7321 < 64) {
                x_7320 = 0;;
                'l2: while (x_7320 < 128) {
                    { let t3 = ((y_7321 * 128) + x_7320); let t4 = self.f_n2_944(((((x_7320 as f64) * 0.032) - (k_7315.t_.get() * 0.11)) + ((m_7319 * 5) as f64)), ((((y_7321 as f64) * 0.09) + (k_7315.t_.get() * 0.03)) + (m_7319 as f64))); F_7325.set(t3, t4); };
                    x_7320 = x_7320 + 1;
                }
                y_7321 = y_7321 + 1;
            }
        }
        y_3_9852 = (if (m_7319 == 1) { 0 } else { 25 });;
        'l3: while (y_3_9852 < (if (m_7319 == 1) { 50 } else { 64 })) {
            x_3_9854 = 0;; j_7324 = ((y_3_9852 * 128) * 3);;
            'l4: while (x_3_9854 < 128) {
                'c4: {
                    b_7322 = F_7325.get(((y_3_9852 * 128) + x_3_9854));;
                    if (m_7319 == 1) {
                        v_7323 = self.f_clamp_2_2((0.46 + (self.g_FY_6590.get(y_3_9852) * (0.26 + ((b_7322 - 0.5) * 1.9)))), 0.25, 0.97);;
                        if (y_3_9852 > 37) {
                            v_7323 = (v_7323 * (((50 - y_3_9852) as f64) / 13.0));;
                        }
                    } else {
                        v_7323 = (self.f_clamp_2_2(((((74 - y_3_9852) as f64) / 34.0) + ((b_7322 - 0.5) * 0.9)), 0.1, 0.94) * self.f_clamp_2_0((((y_3_9852 - 24) as f64) / 14.0), 0, 1));;
                    }
                    v_7323 = (v_7323 * wf_7318);;
                    if (v_7323 < 0.02) {
                        break 'c4;
                    }
                    b_2_9856 = m::min(((b_7322 - 0.5) * 16.0), (254.0 - m::max(m::max(q_7317.get(0), q_7317.get(1)), q_7317.get(2))));;
                    { let t5 = j_7324; let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + (((q_7317.get(0) + b_2_9856) - (l_g_fb_5.geti(j_7324) as f64)) * v_7323)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (j_7324 + 1); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + (((q_7317.get(1) + b_2_9856) - (l_g_fb_5.geti((j_7324 + 1)) as f64)) * v_7323)); l_g_fb_5.set(t8, t10);  };
                    { let t11 = (j_7324 + 2); let t12 = l_g_fb_5.geti(t11); let t13 = ((t12 as f64) + (((q_7317.get(2) + b_2_9856) - (l_g_fb_5.geti((j_7324 + 2)) as f64)) * v_7323)); l_g_fb_5.set(t11, t13);  };
                }
                x_3_9854 = x_3_9854 + 1; j_7324 = (j_7324 + 3);;
            }
            y_3_9852 = y_3_9852 + 1;
        }
    }

    fn f_pools_1014(&self, k_7330: &R<S12>, S_7331: &R<S8>, Q_7332: &Arr<Arr<f64>>, v_7333: f64) {
        let l_g_PW_6591 = self.g_PW_6591.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7334: i64 = 0;
        let mut j_7335: i64 = 0;
        let mut sq_7336: Arr<f64> = <Arr<f64>>::u();
        let mut h_7337: f64 = f64::NAN;
        let mut y_7338: i64 = 0;
        let mut lv_7339: f64 = f64::NAN;
        let mut gw_7340: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_9860: f64 = f64::NAN;
        let mut h_3_9861: f64 = f64::NAN;
        let mut h_5_9863: f64 = f64::NAN;
        i_7334 = (24 * 128);
        j_7335 = (i_7334 * 3);
        sq_7336 = Q_7332.get(17);
        lv_7339 = ((0.26 * v_7333) * (k_7330.dw_.get() + (0.4 * k_7330.uW_.get())));
        gw_7340 = self.f_mix_615(&Arr::of(vec![255.0, 246.0, 200.0]), &Q_7332.get(2), 0.3);
        'l1: while (i_7334 < 8192) {
            'c1: {
                if !(self.g_GT_6482.r().geti(i_7334) != 0) {
                    break 'c1;
                }
                y_7338 = (i32i(i_7334) >> (7 & 31));;
                h_7337 = (((((i32i(i_7334) & i32i(127)) as f64) + (((y_7338 - 36) as f64) * 0.9)) - S_7331.d[39].get()) + l_g_PW_6591.get(y_7338));;
                h_7337 = (h_7337 - ((i64f(m::round((h_7337 / 104.0))) * 104) as f64));;
                h_2_9860 = (m::abs(h_7337) / 24.0);;
                if (h_2_9860 < 0.95) {
                    h_3_9861 = (self.f_clamp_2_0(((0.95 - h_2_9860) * 5.0), 0, 1) * lv_7339);;
                    { let t0 = j_7335; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((gw_7340.get(0) - (l_g_fb_5.geti(j_7335) as f64)) * h_3_9861)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7335 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((gw_7340.get(1) - (l_g_fb_5.geti((j_7335 + 1)) as f64)) * h_3_9861)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7335 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((gw_7340.get(2) - (l_g_fb_5.geti((j_7335 + 2)) as f64)) * h_3_9861)); l_g_fb_5.set(t6, t8);  };
                    break 'c1;
                }
                h_5_9863 = ((self.f_smooth01_150(h_2_9860, 0.95, 1.25) * 0.36) * v_7333);;
                { let t9 = j_7335; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((sq_7336.get(0) - (l_g_fb_5.geti(j_7335) as f64)) * h_5_9863)); l_g_fb_5.set(t9, t11);  };
                { let t12 = (j_7335 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((sq_7336.get(1) - (l_g_fb_5.geti((j_7335 + 1)) as f64)) * h_5_9863)); l_g_fb_5.set(t12, t14);  };
                { let t15 = (j_7335 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((sq_7336.get(2) - (l_g_fb_5.geti((j_7335 + 2)) as f64)) * h_5_9863)); l_g_fb_5.set(t15, t17);  };
            }
            i_7334 = i_7334 + 1; j_7335 = (j_7335 + 3);;
        }
    }

    fn f_beam_992(&self, k_7149: &R<S12>, S_7150: &R<S8>, Q_7151: &Arr<Arr<f64>>, v_7152: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7153: i64 = 0;
        let mut y_7154: i64 = 0;
        let mut j_7155: i64 = 0;
        let mut a_7156: f64 = f64::NAN;
        let mut c_7157: f64 = f64::NAN;
        let mut w_7158: f64 = f64::NAN;
        let mut X_7159: f64 = f64::NAN;
        let mut q_7160: Arr<f64> = <Arr<f64>>::u();
        let mut g_7161: f64 = f64::NAN;
        X_7159 = S_7150.d[4].get();
        q_7160 = self.f_mix_615(&Q_7151.get(12), &self.f_T3_624(&k_7149, &Arr::of(vec![255.0, 248.0, 220.0]), &Arr::of(vec![255.0, 200.0, 144.0]), &Arr::of(vec![200.0, 220.0, 255.0])), 0.55);
        if (v_7152 < 0.02) {
            return;
        }
        y_7154 = 0;;
        'l1: while (y_7154 < 64) {
            c_7157 = (X_7159 + (((y_7154 - 36) as f64) * 0.55));;
            w_7158 = (if (y_7154 < 38) { (5.0 + ((y_7154 as f64) * 0.13)) } else { (13.0 + (((y_7154 - 38) as f64) * 0.5)) });;
            g_7161 = (if (y_7154 < 38) { 0.32 } else { 0.5 });;
            j_7155 = ((y_7154 * 128) * 3);;
            x_7153 = 0.max(i64f(m::floor(((c_7157 - w_7158) - 3.0))));; j_7155 = (j_7155 + (x_7153 * 3));;
            'l2: while ((x_7153 as f64) < m::min(128.0, ((c_7157 + w_7158) + 3.0))) {
                'c2: {
                    a_7156 = (((w_7158 + 2.0) - m::abs(((x_7153 as f64) - c_7157))) / 4.0);;
                    if (a_7156 <= 0.0) {
                        break 'c2;
                    }
                    if (a_7156 > 1.0) {
                        a_7156 = 1.0;;
                    }
                    a_7156 = (a_7156 * ((v_7152 * g_7161) * (if (y_7154 < 38) { self.f_clamp_2_0(((((y_7154 - 5) as f64) - (15.0 * S_7150.w_.r().get(11))) / 12.0), 0, 1) } else { 1.0 })));;
                    { let t0 = j_7155; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7160.get(0) - (l_g_fb_5.geti(j_7155) as f64)) * a_7156)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7155 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7160.get(1) - (l_g_fb_5.geti((j_7155 + 1)) as f64)) * a_7156)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7155 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7160.get(2) - (l_g_fb_5.geti((j_7155 + 2)) as f64)) * a_7156)); l_g_fb_5.set(t6, t8);  };
                }
                x_7153 = x_7153 + 1; j_7155 = (j_7155 + 3);;
            }
            y_7154 = y_7154 + 1;
        }
    }

    fn f_flock_991(&self, k_7136: &R<S12>, S_7137: &R<S8>, on_7138: f64) {
        let mut i_7139: i64 = 0;
        let mut b_7140: [f64; 3] = <[f64; 3]>::u();
        let mut p_7141: f64 = f64::NAN;
        let mut u_7142: f64 = f64::NAN;
        let mut x_7143: f64 = f64::NAN;
        let mut y_7144: f64 = f64::NAN;
        let mut f_7145: f64 = f64::NAN;
        let mut q_7146: Arr<f64> = <Arr<f64>>::u();
        let mut d_7147: Arr<f64> = <Arr<f64>>::u();
        let mut want_7148: bool = false;
        let mut x_2_9773: i64 = 0;
        let mut y_2_9775: i64 = 0;
        want_7148 = ((((on_7138 == 0.0) || (on_7138 == 3.0)) || (on_7138 == 1.0)) && (S_7137.d[42].get() < 2.0));
        {  let t0 = S_7137.d[21].get(); let t1 = (t0 + k_7136.dt_.get()); S_7137.d[21].set(t1);  };
        if (((S_7137.d[21].get() > 25.0) && want_7148) && (S_7137.d[11].get() > 13.0)) {
            S_7137.d[21].set(0.0);;
        }
        if (S_7137.d[21].get() > 9.6) {
            return;
        }
        q_7146 = self.f_mix_615(&self.f_mix_615(&self.f_nq_750(&k_7136, &Arr::of(vec![255.0, 216.0, 80.0])), &k_7136.Qq_.r().get(17), 0.06), &Arr::of(vec![255.0, 255.0, 255.0]), 0.0);;
        d_7147 = self.f_mix_615(&self.f_nq_750(&k_7136, &Arr::of(vec![60.0, 44.0, 84.0])), &k_7136.Qq_.r().get(17), 0.1);;
        i_7139 = 0;;
        'l1: while (i_7139 < 9) {
            'c1: {
                b_7140 = self.g_FLK_6546.get(i_7139);;
                p_7141 = ((S_7137.d[21].get() - ((i_7139 as f64) * 0.3)) / 7.0);;
                if ((p_7141 < 0.0) || (p_7141 > 1.0)) {
                    break 'c1;
                }
                u_7142 = ((p_7141 * p_7141) * (1.6 - (0.6 * p_7141)));;
                x_7143 = (((((26 + ((i_7139 * 5) % 14)) as f64) + (u_7142 * 116.0)) - ((((i_7139 * 5) % 14) as f64) * p_7141)) - ((b_7140[0] * p_7141) * 0.3));;
                y_7144 = ((((((51 - ((i_7139 % 3) * 2)) as f64) - (m::sin(((m::min(1.0, (p_7141 * 1.5)) * 3.141592653589793) / 2.0)) * 38.0)) + ((b_7140[1] * p_7141) * 1.5)) + ((5.0 * m::sin((p_7141 * 9.0))) * p_7141)) + (if (p_7141 > 0.6) { ((p_7141 - 0.6) * 10.0) } else { 0.0 }));;
                x_2_9773 = i64f(m::round(x_7143));;
                y_2_9775 = i64f(m::round(y_7144));;
                f_7145 = m::sin(((k_7136.t_.get() * 15.0) + (b_7140[2] * 3.0)));;
                self.f_hl_618_0((x_2_9773 - 2), y_2_9775, 4, &q_7146, f64::NAN);
                self.f_px_616_0((x_2_9773 - 2), y_2_9775, &d_7147, f64::NAN);
                self.f_px_616_1((x_2_9773 + 2), y_2_9775, [232.0, 76.0, 60.0], f64::NAN);
                if (f_7145 > 0.25) {
                    self.f_hl_618_0((x_2_9773 - 1), (y_2_9775 - 1), 2, &d_7147, f64::NAN);
                    self.f_hl_618_0((x_2_9773 - 2), (y_2_9775 - 2), 2, &d_7147, f64::NAN);
                } else {
                    if (f_7145 < (-0.25)) {
                        self.f_hl_618_0((x_2_9773 - 1), (y_2_9775 + 1), 2, &d_7147, f64::NAN);
                        self.f_px_616_0((x_2_9773 - 1), (y_2_9775 + 2), &d_7147, f64::NAN);
                    } else {
                        self.f_hl_618_0((x_2_9773 - 2), (y_2_9775 - 1), 3, &d_7147, f64::NAN);
                    }
                }
            }
            i_7139 = i_7139 + 1;
        }
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_rect_617_3(&self, x_4144: i64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8744: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8744 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8744, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_3(&self, x_4156: i64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_3(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_px_616_4(&self, x_4139: i64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141.clone();
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0) && (y_4140 >= 0.0)) && (x_4139 < 128)) && (y_4140 < 64.0)) {
            return;
        }
        i_4143 = ((((i32f(y_4140) | i32i(0)) * 128) + (i32i(x_4139) | i32i(0))) * 3);
        if (a_4142.is_nan() || (a_4142 >= 1.0)) {
            l_g_fb_5.set(i_4143, q_4141.get(0));;
            l_g_fb_5.set((i_4143 + 1), q_4141.get(1));;
            l_g_fb_5.set((i_4143 + 2), q_4141.get(2));;
        } else {
            if (a_4142 > 0.0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141.get(0) - (l_g_fb_5.geti(i_4143) as f64)) * a_4142)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141.get(1) - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * a_4142)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141.get(2) - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * a_4142)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_stem_977(&self, k_6967: &R<S12>, S_6968: &R<S8>, h_6969: &R<S19>, x_6970: f64, y_6971: f64, lean_6972: f64) {
        let mut x_6970 = x_6970;
        let mut y_6971 = y_6971;
        let mut n_6973: f64 = f64::NAN;
        let mut i_6974: i64 = 0;
        let mut t_6975: f64 = f64::NAN;
        let mut X_6976: f64 = f64::NAN;
        let mut Y_6977: f64 = f64::NAN;
        let mut b_6978: f64 = f64::NAN;
        let mut z_6979: f64 = f64::NAN;
        let mut A_6980: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_9713: i64 = 0;
        let mut i_4_9715: i64 = 0;
        let mut t_3_9717: f64 = f64::NAN;
        let mut t_4_9718: f64 = f64::NAN;
        let mut X_3_9720: f64 = f64::NAN;
        let mut X_4_9721: i64 = 0;
        let mut Y_3_9723: f64 = f64::NAN;
        let mut b_2_9724: f64 = f64::NAN;
        n_6973 = ((64 - i64f(m::round(y_6971))) as f64);
        A_6980 = S_6968.K9_.get();
        if (h_6969.i_.get() == 1.0) {
            i_6974 = 0;;
            'l1: while (i_6974 <= 84) {
                t_6975 = ((i_6974 as f64) / 84.0);;
                X_6976 = (((((1.0 - t_6975) * (1.0 - t_6975)) * 3.0) + (((2.0 * t_6975) * (1.0 - t_6975)) * (-1.0 + lean_6972))) + ((t_6975 * t_6975) * (x_6970 - 1.0)));;
                Y_6977 = (((((1.0 - t_6975) * (1.0 - t_6975)) * 66.0) + (((2.0 * t_6975) * (1.0 - t_6975)) * 6.0)) + ((t_6975 * t_6975) * (y_6971 - 7.0)));;
                self.f_rect_617_1((X_6976 - 1.0), Y_6977, 3, 2, &A_6980.get(2), f64::NAN);
                self.f_rect_617_1((X_6976 - 1.0), Y_6977, 2, 1, &A_6980.get(0), f64::NAN);
                self.f_rect_617_1(X_6976, Y_6977, 1, 1, &A_6980.get(1), f64::NAN);
                i_6974 = i_6974 + 1;
            }
            return;
        }
        if (S_6968.d[55].get() > 0.04) {
            t_3_9717 = (vgf(&self.g_NKX_6524, h_6969.i_.get()) * S_6968.d[55].get());;
            X_3_9720 = x_6970;;
            y_6971 = (i64f(m::round((y_6971 - ((h_6969.r_.get() * 0.45) * S_6968.d[55].get())))) as f64);;
            x_6970 = (x_6970 - t_3_9717);;
            n_6973 = (64.0 - y_6971);;
            Y_3_9723 = ((h_6969.r_.get() * 0.62) * S_6968.d[55].get());;
            i_2_9713 = 0;;
            'l2: while (i_2_9713 <= 24) {
                b_6978 = (((i_2_9713 as f64) / 24.0) * 3.141592653589793);;
                z_6979 = (X_3_9720 + ((x_6970 - X_3_9720) * (0.5 - (0.5 * m::cos(b_6978)))));;
                b_2_9724 = (y_6971 - (m::sin(b_6978) * Y_3_9723));;
                self.f_rect_617_1((z_6979 - 1.0), b_2_9724, 3, 2, &A_6980.get(1), f64::NAN);
                self.f_px_616_3((z_6979 - 1.0), b_2_9724, &A_6980.get(0), f64::NAN);
                self.f_px_616_3((z_6979 + 1.0), (b_2_9724 + 1.0), &A_6980.get(2), f64::NAN);
                i_2_9713 = i_2_9713 + 1;
            }
        }
        i_4_9715 = 0;;
        'l3: while ((i_4_9715 as f64) <= n_6973) {
            t_4_9718 = ((i_4_9715 as f64) / n_6973);;
            X_4_9721 = i64f(m::round((self.f_lerp_3(x_6970, h_6969.bx_.get(), ((t_4_9718 * t_4_9718) * (3.0 - (2.0 * t_4_9718)))) + (m::sin((t_4_9718 * 3.141592653589793)) * (h_6969.bow_.get() + (S_6968.d[54].get() * 2.5))))));;
            if (h_6969.th_.get() > 2.0) {
                self.f_hl_618_3((X_4_9721 - 1), (y_6971 + (i_4_9715 as f64)), 3, &A_6980.get(1), f64::NAN);
                self.f_px_616_4((X_4_9721 - 1), (y_6971 + (i_4_9715 as f64)), &A_6980.get(0), f64::NAN);
                self.f_px_616_4((X_4_9721 + 1), (y_6971 + (i_4_9715 as f64)), &A_6980.get(2), f64::NAN);
            } else {
                self.f_px_616_4(X_4_9721, (y_6971 + (i_4_9715 as f64)), &A_6980.get(0), f64::NAN);
                self.f_px_616_4((X_4_9721 + 1), (y_6971 + (i_4_9715 as f64)), &A_6980.get(2), f64::NAN);
            }
            i_4_9715 = i_4_9715 + 1;
        }
    }

    fn f_hstem_978(&self, h_6981: &R<S19>, x_6982: f64, y_6983: f64, t_6984: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(self.f_lerp_3(x_6982, h_6981.bx_.get(), ((t_6984 * t_6984) * (3.0 - (2.0 * t_6984)))) + (m::sin((t_6984 * 3.141592653589793)) * h_6981.bow_.get())), self.f_lerp_3(y_6983, 64.0, t_6984)]);
    }

    fn f_leaf9_976(&self, k_6936: &R<S12>, S_6937: &R<S8>, x_6938: f64, y_6939: f64, l_6940: f64, len_6941: f64, wid_6942: f64, a0_6943: f64, dry_6944: f64) {
        let mut len_6941 = len_6941;
        let mut wid_6942 = wid_6942;
        let mut n_6945: i64 = 0;
        let mut z_6946: f64 = f64::NAN;
        let mut i_6947: i64 = 0;
        let mut t_6948: f64 = f64::NAN;
        let mut w_6949: f64 = f64::NAN;
        let mut a_6950: f64 = f64::NAN;
        let mut X_6951: f64 = f64::NAN;
        let mut Y_6952: f64 = f64::NAN;
        let mut b_6953: f64 = f64::NAN;
        let mut A_6954: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c0_6955: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6956: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6957: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6958: Arr<f64> = <Arr<f64>>::u();
        let mut sx_6959: f64 = f64::NAN;
        let mut sy_6960: f64 = f64::NAN;
        let mut q_6961: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6962: f64 = f64::NAN;
        let mut wt_6963: f64 = f64::NAN;
        let mut ho_6964: f64 = f64::NAN;
        let mut sd_6965: f64 = f64::NAN;
        let mut cu_6966: f64 = f64::NAN;
        let mut a_2_9704: f64 = f64::NAN;
        let mut b_2_9708: f64 = f64::NAN;
        n_6945 = i64f(m::ceil((len_6941 * 1.7)));
        a_6950 = a0_6943;
        X_6951 = x_6938;
        Y_6952 = y_6939;
        A_6954 = S_6937.K9_.get();
        c0_6955 = A_6954.get(0);
        c1_6956 = A_6954.get(1);
        c2_6957 = A_6954.get(2);
        c3_6958 = A_6954.get(3);
        cv_6962 = S_6937.d[10].get();
        wt_6963 = S_6937.d[47].get();
        ho_6964 = (S_6937.d[58].get() * (1.0 - dry_6944));
        sd_6965 = ((l_6940 * 5.0) + (wid_6942 * 9.0));
        cu_6966 = ((0.75 + (S_6937.d[56].get() * 1.0)) + (S_6937.d[55].get() * 0.7));
        wid_6942 = (wid_6942 * (1.0 - (0.5 * dry_6944)));;
        len_6941 = (len_6941 * (1.0 - (0.25 * dry_6944)));;
        i_6947 = 0;;
        'l1: while (i_6947 <= n_6945) {
            'c1: {
                t_6948 = ((i_6947 as f64) / (n_6945 as f64));;
                a_2_9704 = ((a0_6943 + ((t_6948 - 0.2) * cu_6966)) + (dry_6944 * 0.6));;
                sx_6959 = (m::cos(a_2_9704) * l_6940);;
                sy_6960 = m::sin(a_2_9704);;
                X_6951 = (X_6951 + ((sx_6959 * len_6941) / (n_6945 as f64)));;
                Y_6952 = (Y_6952 + ((sy_6960 * len_6941) / (n_6945 as f64)));;
                if (t_6948 < 0.16) {
                    self.f_px_616_3(X_6951, Y_6952, &c1_6956, f64::NAN);
                    break 'c1;
                }
                b_6953 = ((t_6948 - 0.16) / 0.84);;
                w_6949 = (wid_6942 * (if (b_6953 < 0.24) { m::sqrt((b_6953 / 0.24)) } else { m::pow((1.0 - ((b_6953 - 0.24) / 0.76)), 0.8) }));;
                if ((i32i(i_6947) & i32i(3)) == 0) {
                    w_6949 = (w_6949 + 0.4);;
                }
                self.f_px_616_3(X_6951, (Y_6952 + (m::abs(sx_6959) * ((w_6949 * 0.62) + 1.1))), &k_6936.shd_.get(), f64::NAN);
                self.f_px_616_3(X_6951, (Y_6952 + (m::abs(sx_6959) * ((w_6949 * 0.62) + 0.3))), &k_6936.shd_.get(), f64::NAN);
                b_2_9708 = ((-w_6949) * 0.62);;
                'l2: while (b_2_9708 <= ((w_6949 * 0.62) + 0.01)) {
                    'c2: {
                        q_6961 = (if (b_2_9708 < ((-w_6949) * 0.3)) { c0_6955.clone() } else { (if (b_2_9708 < 0.1) { c0_6955.clone() } else { (if (b_2_9708 < (w_6949 * 0.42)) { c1_6956.clone() } else { c2_6957.clone() }) }) });;
                        if (((m::abs(b_2_9708) < 0.34) && (t_6948 < 0.9)) && (w_6949 > 1.4)) {
                            q_6961 = c3_6958.clone();;
                        }
                        if (((ho_6964 > 0.03) && (t_6948 > 0.24)) && (if (m::abs(b_2_9708) > (w_6949 * 0.2)) { (self.f_hsh_84_0((((((i32f(((i_6947 as f64) / 3.0)) | i32i(0)) as f64) * 3.1) + ((if (b_2_9708 > 0.0) { 7 } else { 0 }) as f64)) + sd_6965)) < (0.5 * ho_6964)) } else { (((ho_6964 > 0.5) && (m::abs(b_2_9708) > 0.4)) && ((i_6947 % 7) == 3)) })) {
                            break 'c2;
                        }
                        if (((wt_6963 > 0.05) && (b_2_9708 < ((-w_6949) * 0.16))) && (b_2_9708 > ((-w_6949) * 0.5))) {
                            z_6946 = (((t_6948 * 1.3) - (k_6936.t_.get() * 0.22)) + sd_6965);;
                            z_6946 = (z_6946 - (i64f(m::floor(z_6946)) as f64));;
                            if (z_6946 < 0.42) {
                                q_6961 = self.f_mix_615(&q_6961, &k_6936.wt_.get(), (wt_6963 * 0.62));;
                            }
                        }
                        self.f_px_616_3((X_6951 - ((sy_6960 * b_2_9708) * l_6940)), (Y_6952 + (m::abs(sx_6959) * b_2_9708)), &q_6961, f64::NAN);
                    }
                    b_2_9708 = (b_2_9708 + 0.66);;
                }
                if ((cv_6962 > 0.35) && ((i32i(i_6947) & i32i(1)) != 0)) {
                    self.f_px_616_3(X_6951, (Y_6952 - ((m::abs(sx_6959) * w_6949) * 0.62)), &k_6936.sc_.get(), f64::NAN);
                }
            }
            i_6947 = i_6947 + 1;
        }
        let _ = S_6937.tips_.r().push([X_6951, (Y_6952 + 1.0)]);
    }

    fn f_gap9_973(&self, h_6871: &R<S19>, P_6872: &R<S21>, p_6873: i64) -> f64 {
        let mut i_6874: i64 = 0;
        let mut a_6875: f64 = f64::NAN;
        i_6874 = 0;;
        'l1: while (i_6874 < 3) {
            a_6875 = (P_6872.a_.get() - (((h_6871.sd_.get() * 0.7) + ((i_6874 as f64) * 2.1)) + (if (i_6874 == 1) { 0.35 } else { 0.0 })));;
            a_6875 = (a_6875 - ((i64f(m::round((a_6875 / 6.283185307179586))) as f64) * 6.283185307179586));;
            if (m::abs(a_6875) < (if (i_6874 == 0) { 0.42 } else { 0.27 })) {
                return 0.95;
            }
            i_6874 = i_6874 + 1;
        }
        return (if ((p_6873 % 4) == 1) { 0.38 } else { 0.0 });
    }

    fn f_head9_975(&self, k_6884: &R<S12>, S_6885: &R<S8>, Q_6886: &Arr<Arr<f64>>, h_6887: &R<S19>, st_6888: &R<S25>, cx_6889: f64, cy_6890: f64, fx_6891: f64, fy_6892: f64) {
        let l_g_TOPS_6514 = self.g_TOPS_6514.sl();
        let l_g_PLN_6515 = self.g_PLN_6515.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut fx_6891 = fx_6891;
        let mut fy_6892 = fy_6892;
        let mut R_6893: f64 = f64::NAN;
        let mut T_6894: R<S20> = <R<S20>>::u();
        let mut cl_6895: f64 = f64::NAN;
        let mut s_6896: f64 = f64::NAN;
        let mut c_6897: f64 = f64::NAN;
        let mut ux_6898: f64 = f64::NAN;
        let mut uy_6899: f64 = f64::NAN;
        let mut i_6900: i64 = 0;
        let mut j_6901: i64 = 0;
        let mut u_6902: f64 = f64::NAN;
        let mut v_6903: f64 = f64::NAN;
        let mut a_6904: f64 = f64::NAN;
        let mut x_6905: f64 = f64::NAN;
        let mut y_6906: f64 = f64::NAN;
        let mut d_6907: f64 = f64::NAN;
        let mut q_6908: Arr<f64> = <Arr<f64>>::u();
        let mut z_6909: R<S21> = <R<S21>>::u();
        let mut t_6910: f64 = f64::NAN;
        let mut m_6911: i64 = 0;
        let mut ln_6912: Ta<f32> = <Ta<f32>>::u();
        let mut wx_6913: f64 = f64::NAN;
        let mut wy_6914: f64 = f64::NAN;
        let mut R2_6915: f64 = f64::NAN;
        let mut BT_6916: Ta<f32> = <Ta<f32>>::u();
        let mut n_6917: f64 = f64::NAN;
        let mut mm_6918: f64 = f64::NAN;
        let mut RP_6919: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lx_6920: f64 = f64::NAN;
        let mut ly_6921: f64 = f64::NAN;
        let mut dr_6922: f64 = f64::NAN;
        let mut dark_6923: f64 = f64::NAN;
        let mut sd_6924: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut gb_6925: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_6926: f64 = f64::NAN;
        let mut rq_6927: f64 = f64::NAN;
        let mut tn_6928: i64 = 0;
        let mut off_6929: f64 = f64::NAN;
        let mut p_6930: i64 = 0;
        let mut oy_6931: i64 = 0;
        let mut ox_6932: i64 = 0;
        let mut lf_6933: f64 = f64::NAN;
        let mut cp_6934: f64 = f64::NAN;
        let mut back_6935: i64 = 0;
        let mut cx_2_9661: i64 = 0;
        let mut cy_2_9662: i64 = 0;
        let mut i_2_9663: i64 = 0;
        let mut i_3_9664: i64 = 0;
        let mut p_2_9665: i64 = 0;
        let mut z_3_9667: f64 = f64::NAN;
        let mut z_4_9668: i64 = 0;
        let mut t_3_9670: f64 = f64::NAN;
        let mut t_4_9671: f64 = f64::NAN;
        let mut t_5_9672: f64 = f64::NAN;
        let mut t_6_9673: f64 = f64::NAN;
        let mut t_7_9674: i64 = 0;
        let mut t_8_9675: f64 = f64::NAN;
        let mut t_9_9676: f64 = f64::NAN;
        let mut t_10_9677: f64 = f64::NAN;
        let mut t_11_9678: i64 = 0;
        let mut j_2_9679: i64 = 0;
        let mut u_2_9682: f64 = f64::NAN;
        let mut v_2_9684: f64 = f64::NAN;
        let mut v_3_9685: f64 = f64::NAN;
        let mut v_4_9686: f64 = f64::NAN;
        let mut a_2_9689: f64 = f64::NAN;
        let mut a_3_9690: f64 = f64::NAN;
        let mut d_2_9692: f64 = f64::NAN;
        let mut d_3_9693: f64 = f64::NAN;
        let mut x_3_9697: f64 = f64::NAN;
        let mut x_4_9698: f64 = f64::NAN;
        let mut y_3_9700: f64 = f64::NAN;
        let mut y_4_9701: f64 = f64::NAN;
        let mut y_5_9702: i64 = 0;
        R_6893 = h_6887.r_.get();
        T_6894 = h_6887.T_.get();
        cl_6895 = st_6888.cl_.get();
        s_6896 = m::sqrt(((fx_6891 * fx_6891) + (fy_6892 * fy_6892)));
        m_6911 = ((i64f(m::ceil((R_6893 * 1.24))) + 1) + (if ((st_6888.wx_.get() + st_6888.wy_.get()) > 1.5) { 4 } else { 0 }));
        ln_6912 = self.g_PLN_6515.clone();
        wx_6913 = st_6888.wx_.get();
        wy_6914 = st_6888.wy_.get();
        R2_6915 = (1.0 / (R_6893 * R_6893));
        BT_6916 = { let t0 = st_6888.bt_.get(); if t0.some() { t0 } else { {  let t1 = Ta::<f32>::new(120.0); st_6888.bt_.set(t1.clone()); t1 } } };
        n_6917 = T_6894.n_.get();
        mm_6918 = T_6894.m_.get();
        RP_6919 = k_6884.RP_.get();
        lx_6920 = k_6884.lx_.get();
        ly_6921 = k_6884.ly_.get();
        dr_6922 = st_6888.dry_.get();
        dark_6923 = k_6884.dk_.get();
        sd_6924 = (if ((h_6887.op_.get() < 0.8) && (dr_6922 < 0.6)) { Arr::<Arr<f64>>::of(vec![self.f_mix_615(&k_6884.SDC_.r().get(0), &k_6884.LC_.r().get(2), 0.45), self.f_mix_615(&k_6884.SDC_.r().get(1), &k_6884.LC_.r().get(0), 0.5), self.f_mix_615(&k_6884.SDC_.r().get(2), &k_6884.LC_.r().get(3), 0.55)]) } else { k_6884.SDC_.get() });
        gb_6925 = st_6888.K_.get();
        lf_6933 = S_6885.d[29].get();
        cp_6934 = (1.0 - (0.36 * cl_6895));
        if (s_6896 > 0.86) {
            fx_6891 = (fx_6891 * (0.86 / s_6896));;
            fy_6892 = (fy_6892 * (0.86 / s_6896));;
            s_6896 = 0.86;;
        }
        if (s_6896 < 0.01) {
            ux_6898 = 1.0;;
            uy_6899 = 0.0;;
        } else {
            ux_6898 = (fx_6891 / s_6896);;
            uy_6899 = (fy_6892 / s_6896);;
        }
        c_6897 = m::sqrt((1.0 - (s_6896 * s_6896)));;
        rd_6926 = ((R_6893 * (h_6887.ds_.get() + (0.06 * dr_6922))) * (1.0 - (((if (h_6887.op_.get() < 0.8) { 0.95 } else { 0.5 }) * cl_6895) * (1.0 - dr_6922))));;
        rq_6927 = (m::max(0.42, c_6897) * rd_6926);;
        off_6929 = ((s_6896 * R_6893) * 0.24);;
        cx_2_9661 = i64f(m::round(cx_6889));;
        cy_2_9662 = i64f(m::round(cy_6890));;
        i_6900 = 0;;
        'l1: while (i_6900 <= (m_6911 * 2)) {
            l_g_TOPS_6514.seti(i_6900, 99);;
            i_6900 = i_6900 + 1;
        }
        p_6930 = 0;;
        'l2: while (p_6930 < h_6887.pt_.r().len()) {
            z_6909 = h_6887.pt_.r().get(p_6930);;
            t_6910 = st_6888.len_.r().get(p_6930);;
            if (S_6885.d[57].get() > 0.01) {
                t_6910 = (t_6910 * (1.0 - ((S_6885.d[57].get() * (if (h_6887.op_.get() < 0.8) { 0.2 } else { 1.0 })) * (if tr(z_6909.l_.get()) { 0.5 } else { (if ((p_6930 % 3) == 0) { 0.42 } else { 0.0 }) }))));;
            }
            if (S_6885.d[58].get() > 0.01) {
                t_6910 = (t_6910 * (1.0 - (S_6885.d[58].get() * self.f_gap9_973(&h_6887, &z_6909, p_6930))));;
            }
            l_g_PLN_6515.set(p_6930, t_6910);;
            BT_6916.seti(((p_6930 * 3) + 2), (-1));;
            p_6930 = p_6930 + 1;
        }
        j_6901 = (-m_6911);;
        'l3: while (j_6901 <= m_6911) {
            'c3: {
                oy_6931 = (cy_2_9662 + j_6901);;
                if ((oy_6931 < 0) || (oy_6931 > 63)) {
                    break 'c3;
                }
                i_2_9663 = (-m_6911);;
                'l4: while (i_2_9663 <= m_6911) {
                    'c4: {
                        ox_6932 = (cx_2_9661 + i_2_9663);;
                        if ((ox_6932 < 0) || (ox_6932 > 127)) {
                            break 'c4;
                        }
                        u_6902 = (((i_2_9663 as f64) * ux_6898) + ((j_6901 as f64) * uy_6899));;
                        v_6903 = ((((-i_2_9663) as f64) * uy_6899) + ((j_6901 as f64) * ux_6898));;
                        q_6908 = <Arr<f64>>::u();;
                        a_6904 = ((u_6902 - off_6929) / rq_6927);;
                        t_3_9670 = (v_6903 / rd_6926);;
                        d_6907 = ((a_6904 * a_6904) + (t_3_9670 * t_3_9670));;
                        if (d_6907 < 1.0) {
                            d_2_9692 = m::sqrt(d_6907);;
                            tn_6928 = (if (d_2_9692 > 0.8) { 0 } else { (if (d_2_9692 > 0.5) { 1 } else { 2 }) });;
                            if (((rd_6926 > 4.2) && (tn_6928 != 0)) && ((((i_2_9663 + (j_6901 * 2)) + 40) % 3) == 0)) {
                                tn_6928 = tn_6928 - 1;
                            }
                            if ((((((i_2_9663 as f64) * lx_6920) + ((j_6901 as f64) * ly_6921)) > (rd_6926 * 0.35)) && (d_2_9692 > 0.5)) && (tn_6928 < 2)) {
                                tn_6928 = tn_6928 + 1;
                            }
                            q_6908 = sd_6924.get(tn_6928);;
                        } else {
                            t_4_9671 = m::min(1.3, ((((i_2_9663 * i_2_9663) + (j_6901 * j_6901)) as f64) * R2_6915));;
                            if (t_4_9671 > 0.15) {
                                t_5_9672 = (t_4_9671 - 0.15);;
                                x_6905 = ((i_2_9663 as f64) - (wx_6913 * t_5_9672));;
                                y_6906 = ((j_6901 as f64) - (wy_6914 * t_5_9672));;
                                u_6902 = ((x_6905 * ux_6898) + (y_6906 * uy_6899));;
                                v_6903 = (((-x_6905) * uy_6899) + (y_6906 * ux_6898));;
                            }
                            a_2_9689 = ((u_6902 / c_6897) * (if (u_6902 < 0.0) { 0.92 } else { 1.06 }));;
                            x_3_9697 = ((a_2_9689 * ux_6898) - (v_6903 * uy_6899));;
                            y_3_9700 = ((a_2_9689 * uy_6899) + (v_6903 * ux_6898));;
                            x_4_9698 = ((i64f(m::round((x_3_9697 * 2.0))) as f64) + mm_6918);;
                            y_4_9701 = ((i64f(m::round((y_3_9700 * 2.0))) as f64) + mm_6918);;
                            if ((((x_4_9698 >= 0.0) && (y_4_9701 >= 0.0)) && (x_4_9698 < n_6917)) && (y_4_9701 < n_6917)) {
                                z_3_9667 = ((y_4_9701 * n_6917) + x_4_9698);;
                                p_2_9665 = T_6894.fp_.r().getif(z_3_9667);;
                                back_6935 = 0;;
                                if ((p_2_9665 < 0) || (T_6894.fn__.r().getf(z_3_9667) > (ln_6912.get(p_2_9665) * cp_6934))) {
                                    p_2_9665 = T_6894.bp_.r().getif(z_3_9667);;
                                    back_6935 = 1;;
                                    if ((p_2_9665 >= 0) && (T_6894.bn_.r().getf(z_3_9667) > (ln_6912.get(p_2_9665) * cp_6934))) {
                                        p_2_9665 = (-1);;
                                    }
                                }
                                if (p_2_9665 >= 0) {
                                    t_6_9673 = (((((((8.6 + (((T_6894.dx_.r().get(p_2_9665) * lx_6920) + (T_6894.dy_.r().get(p_2_9665) * ly_6921)) * 3.6)) - ((back_6935 * 4) as f64)) + (if (back_6935 != 0) { 0.0 } else { (T_6894.sh_.r().getf(z_3_9667) * 1.5) })) - (cl_6895 * 1.4)) + (lf_6933 * (if (i_2_9663 < 0) { 4.0 } else { 0.6 }))) - (st_6888.wilt_.r().get(p_2_9665) * 3.0)) + h_6887.tn_.get());;
                                    t_6_9673 = (t_6_9673 - (S_6885.d[57].get() * (if (back_6935 != 0) { 2.4 } else { (if ((p_2_9665 % 3) == 0) { 1.6 } else { 0.6 }) })));;
                                    q_6908 = RP_6919.get((if (t_6_9673 < 0.0) { 0 } else { (if (t_6_9673 > 15.0) { 15 } else { (i32f(t_6_9673) | i32i(0)) }) }));;
                                    if !(back_6935 != 0) {
                                        t_7_9674 = ((i_2_9663 * i_2_9663) + (j_6901 * j_6901));;
                                        if ((t_7_9674 as f64) > BT_6916.get(((p_2_9665 * 3) + 2))) {
                                            BT_6916.seti((p_2_9665 * 3), ox_6932);;
                                            BT_6916.seti(((p_2_9665 * 3) + 1), oy_6931);;
                                            BT_6916.seti(((p_2_9665 * 3) + 2), t_7_9674);;
                                        }
                                    }
                                }
                            }
                            if !q_6908.clone().some() {
                                u_2_9682 = (R_6893 * self.f_lerp_3(0.3, 0.12, dr_6922));;
                                a_3_9690 = ((i_2_9663 as f64) + (fx_6891 * u_2_9682));;
                                t_8_9675 = ((j_6901 as f64) + (fy_6892 * u_2_9682));;
                                d_3_9693 = m::sqrt(((a_3_9690 * a_3_9690) + (t_8_9675 * t_8_9675)));;
                                if (d_3_9693 < (R_6893 * 0.95)) {
                                    v_2_9684 = ((m::atan2(t_8_9675, a_3_9690) * h_6887.br_.get()) + h_6887.sd_.get());;
                                    v_3_9685 = (v_2_9684 - (i64f(m::floor(v_2_9684)) as f64));;
                                    v_4_9686 = (if (v_3_9685 < 0.5) { (v_3_9685 * 2.0) } else { (2.0 - (v_3_9685 * 2.0)) });;
                                    if (d_3_9693 < (R_6893 * ((0.44 + (0.3 * v_4_9686)) + (if (h_6887.op_.get() < 0.8) { 0.16 } else { 0.0 })))) {
                                        q_6908 = (if ((v_4_9686 > 0.7) || (((a_3_9690 * lx_6920) + (t_8_9675 * ly_6921)) > (R_6893 * 0.16))) { gb_6925.get(0) } else { (if (v_4_9686 < 0.25) { gb_6925.get(2) } else { gb_6925.get(1) }) });;
                                    }
                                }
                            }
                        }
                        if !q_6908.clone().some() {
                            break 'c4;
                        }
                        z_4_9668 = (((oy_6931 * 128) + ox_6932) * 3);;
                        l_g_fb_5.set(z_4_9668, q_6908.get(0));;
                        l_g_fb_5.set((z_4_9668 + 1), q_6908.get(1));;
                        l_g_fb_5.set((z_4_9668 + 2), q_6908.get(2));;
                        if (l_g_TOPS_6514.geti((i_2_9663 + m_6911)) > 90) {
                            l_g_TOPS_6514.seti((i_2_9663 + m_6911), oy_6931);;
                        }
                    }
                    i_2_9663 = i_2_9663 + 1;
                }
            }
            j_6901 = j_6901 + 1;
        }
        if !st_6888.tp_.get().some() {
            st_6888.tp_.set(Ta::<i16>::new(64.0));;
        }
        st_6888.tp_.r().put(&self.g_TOPS_6514, f64::NAN);
        st_6888.tm_.set((m_6911 as f64));;
        st_6888.tx_.set((cx_2_9661 as f64));;
        if (S_6885.d[10].get() > 0.03) {
            i_3_9664 = (-m_6911);;
            'l5: while (i_3_9664 <= m_6911) {
                'c5: {
                    y_5_9702 = l_g_TOPS_6514.geti((i_3_9664 + m_6911));;
                    if (y_5_9702 > 90) {
                        break 'c5;
                    }
                    t_9_9676 = ((i_3_9664 as f64) / (R_6893 * 0.8));;
                    t_10_9677 = ((S_6885.d[10].get() * st_6888.cap_.get()) * (((R_6893 * 0.3) * (1.0 - (t_9_9676 * t_9_9676))) + 0.9));;
                    if (dr_6922 < 0.6) {
                        t_10_9677 = (t_10_9677 * 0.6);;
                    }
                    t_11_9678 = i64f(m::round(((t_10_9677 + (self.f_hsh_84_0(((i_3_9664 as f64) + h_6887.sd_.get())) * 0.5)) - 0.2)));;
                    j_2_9679 = 0;;
                    'l6: while (j_2_9679 < t_11_9678) {
                        self.f_px_616_0((cx_2_9661 + i_3_9664), ((y_5_9702 - (if (t_11_9678 > 2) { 1 } else { 0 })) + j_2_9679), &(if ((j_2_9679 == (t_11_9678 - 1)) && (t_11_9678 > 1)) { k_6884.sq_.get() } else { k_6884.sc_.get() }), f64::NAN);
                        j_2_9679 = j_2_9679 + 1;
                    }
                }
                i_3_9664 = i_3_9664 + 1;
            }
        }
    }

    fn f_beads_974(&self, k_6876: &R<S12>, S_6877: &R<S8>, h_6878: &R<S19>, st_6879: &R<S25>) {
        let mut p_6880: i64 = 0;
        let mut B_6881: Ta<f32> = <Ta<f32>>::u();
        let mut v_6882: f64 = f64::NAN;
        let mut u_6883: f64 = f64::NAN;
        B_6881 = st_6879.bt_.get();
        v_6882 = S_6877.d[59].get();
        p_6880 = 0;;
        'l1: while ((p_6880 as f64) < h_6878.n_.get()) {
            'c1: {
                if (((B_6881.get(((p_6880 * 3) + 2)) < 0.0) || ((p_6880 % 3) == 2)) || ((h_6878.op_.get() < 0.8) && ((p_6880 % 4) != 0))) {
                    break 'c1;
                }
                u_6883 = (0.5 + (0.5 * m::sin((((k_6876.t_.get() * 0.9) + ((p_6880 as f64) * 2.3)) + h_6878.sd_.get()))));;
                self.f_px_616_3(B_6881.get((p_6880 * 3)), B_6881.get(((p_6880 * 3) + 1)), &k_6876.wt_.get(), (v_6882 * (0.6 + (0.4 * u_6883))));
                if ((p_6880 % 3) == 0) {
                    self.f_px_616_3(B_6881.get((p_6880 * 3)), (B_6881.get(((p_6880 * 3) + 1)) + 1.0), &k_6876.wt_.get(), (v_6882 * (0.3 + (0.6 * u_6883))));
                }
            }
            p_6880 = p_6880 + 1;
        }
    }

    fn f_hero_979(&self, k_6985: &R<S12>, S_6986: &R<S8>, Q_6987: &Arr<Arr<f64>>, i_6988: i64) {
        let mut h_6989: R<S19> = <R<S19>>::u();
        let mut st_6990: R<S25> = <R<S25>>::u();
        let mut x_6991: f64 = f64::NAN;
        let mut y_6992: f64 = f64::NAN;
        let mut p_6993: Arr<f64> = <Arr<f64>>::u();
        let mut n_6994: i64 = 0;
        let mut z_6995: f64 = f64::NAN;
        let mut l_6996: [f64; 4] = <[f64; 4]>::u();
        let mut dr_6997: f64 = f64::NAN;
        let mut dp_6998: f64 = f64::NAN;
        let mut un_6999: f64 = f64::NAN;
        let mut pa_7000: Arr<f64> = <Arr<f64>>::u();
        h_6989 = self.g_HB9_6511.get(i_6988);
        st_6990 = S_6986.hd_.r().get(i_6988);
        x_6991 = st_6990.x_.get();
        y_6992 = st_6990.y_.get();
        dr_6997 = st_6990.dry_.get();
        dp_6998 = ((((S_6986.d[26].get() * 0.45) + (S_6986.d[40].get() * 0.35)) + (S_6986.d[47].get() * 0.2)) + (S_6986.d[56].get() * 0.95));
        un_6999 = self.f_clamp_2_2(((S_6986.w_.r().get(11) * 0.35) + (((S_6986.w_.r().get(11) + (S_6986.w_.r().get(2) * 0.4)) * st_6990.g_.get()) * 0.7)), 0.0, 0.9);
        {  let t0 = {  let t1 = (if (dr_6997 < 0.003) { k_6985.LC_.get() } else { Arr::<Arr<f64>>::of(vec![self.f_mix_615(&k_6985.LC_.r().get(0), &k_6985.straw_.r().get(0), dr_6997), self.f_mix_615(&k_6985.LC_.r().get(1), &k_6985.straw_.r().get(1), dr_6997), self.f_mix_615(&k_6985.LC_.r().get(2), &k_6985.straw_.r().get(2), dr_6997), self.f_mix_615(&k_6985.LC_.r().get(3), &k_6985.straw_.r().get(3), dr_6997)]) }); S_6986.K9_.set(t1.clone()); t1 }; st_6990.K_.set(t0); };
        self.f_stem_977(&k_6985, &S_6986, &h_6989, x_6991, y_6992, (st_6990.g_.get() * 2.0));
        if (un_6999 > 0.04) {
            pa_7000 = self.f_mix_615(&S_6986.K9_.r().get(0), &k_6985.pale_.get(), un_6999);;
            {  let t2 = Arr::<Arr<f64>>::of(vec![pa_7000.clone(), self.f_mix_615(&S_6986.K9_.r().get(1), &k_6985.pale_.get(), (un_6999 * 0.6)), self.f_mix_615(&S_6986.K9_.r().get(2), &S_6986.K9_.r().get(0), (un_6999 * 0.6)), self.f_mix_615(&S_6986.K9_.r().get(1), &S_6986.K9_.r().get(2), (un_6999 * 0.3))]); S_6986.K9_.set(t2); };
        }
        n_6994 = 0;;
        'l1: while (n_6994 < h_6989.lv_.r().len()) {
            l_6996 = h_6989.lv_.r().get(n_6994);;
            if (i_6988 == 1) {
                p_6993 = Arr::<f64>::of(vec![2.4, self.f_lerp_3(20.0, 64.0, l_6996[0])]);;
            } else {
                p_6993 = self.f_hstem_978(&h_6989, (x_6991 - (S_6986.d[55].get() * vg(&self.g_NKX_6524, i_6988))), y_6992, l_6996[0]);;
                {  let t3 = p_6993.get(0); let t4 = (t3 + ((m::sin((l_6996[0] * 3.141592653589793)) * S_6986.d[54].get()) * 2.5)); p_6993.set(0, t4);  };
            }
            z_6995 = ((m::sin((((S_6986.d[50].get() * 1.9) + ((n_6994 as f64) * 1.7)) + h_6989.ph_.get())) * (0.07 + (S_6986.d[1].get() * 0.16))) + (m::sin((((k_6985.t_.get() * 1.1) + ((n_6994 as f64) * 2.1)) + h_6989.ph_.get())) * 0.06));;
            self.f_leaf9_976(&k_6985, &S_6986, (p_6993.get(0) + ((if (l_6996[1] > 0.0) { 1 } else { 0 }) as f64)), p_6993.get(1), l_6996[1], l_6996[2], l_6996[3], (((((((0.02 - (0.32 * (1.0 - dp_6998))) + (dp_6998 * 0.5)) + z_6995) - (((if (l_6996[1] > 0.0) { 1.0 } else { (-0.7) }) * st_6990.g_.get()) * 0.5)) + (dr_6997 * 0.7)) + (S_6986.d[10].get() * 0.1)) + (st_6990.kick_.get() * 0.25)), dr_6997);
            n_6994 = n_6994 + 1;
        }
        S_6986.K9_.set(st_6990.K_.get());;
        k_6985.lx_.set((if (k_6985.nW_.get() > 0.3) { (((if (h_6989.x_.get() < 86.0) { 0.6 } else { (-0.6) }) * k_6985.nW_.get()) - (0.88 * k_6985.uW_.get())) } else { S_6986.d[34].get() }));;
        k_6985.ly_.set(S_6986.d[36].get());;
        self.f_head9_975(&k_6985, &S_6986, &Q_6987, &h_6989, &st_6990, x_6991, y_6992, st_6990.fx_.get(), st_6990.fy_.get());
        if (S_6986.d[59].get() > 0.03) {
            self.f_beads_974(&k_6985, &S_6986, &h_6989, &st_6990);
        }
        k_6985.lx_.set(S_6986.d[34].get());;
    }

    fn f_rim_988(&self, h_7104: &R<S25>, x_7105: f64) -> f64 {
        let mut i_7106: f64 = f64::NAN;
        let mut y_7107: i64 = 0;
        let mut j_7108: i64 = 0;
        i_7106 = (((i64f(m::round(x_7105)) as f64) - h_7104.tx_.get()) + h_7104.tm_.get());
        y_7107 = 99;
        if h_7104.tp_.get().some() {
            j_7108 = (-1);;
            'l1: while (j_7108 < 2) {
                if (((i_7106 + (j_7108 as f64)) >= 0.0) && ((i_7106 + (j_7108 as f64)) < 64.0)) {
                    y_7107 = y_7107.min(h_7104.tp_.r().getif((i_7106 + (j_7108 as f64))));;
                }
                j_7108 = j_7108 + 1;
            }
        }
        return (if (y_7107 > 90) { h_7104.y_.get() } else { (y_7107 as f64) });
    }

    fn f_spr9_987(&self, R_7093: &Arr<Sym>, x_7094: f64, y_7095: f64, ox_7096: f64, l_7097: f64, M_7098: &R<S33>) {
        let mut j_7099: i64 = 0;
        let mut i_7100: i64 = 0;
        let mut r_7101: Sym = Sym(0);
        let mut c_7102: Arr<f64> = <Arr<f64>>::u();
        let mut n_7103: i64 = 0;
        let mut x_2_9764: i64 = 0;
        let mut y_2_9765: i64 = 0;
        n_7103 = R_7093.len();
        x_2_9764 = i64f(m::round(x_7094));;
        y_2_9765 = i64f(m::round(y_7095));;
        j_7099 = 0;;
        'l1: while (j_7099 < n_7103) {
            r_7101 = R_7093.get(j_7099);;
            i_7100 = 0;;
            'l2: while (i_7100 < self.st.len(r_7101)) {
                c_7102 = M_7098.dg(self.st.char_at(r_7101, (i_7100 as f64)));;
                if c_7102.clone().some() {
                    self.f_px_616_2((if (l_7097 < 0.0) { (((x_2_9764 - i_7100) as f64) + ox_7096) } else { (((x_2_9764 + i_7100) as f64) - ox_7096) }), ((y_2_9765 - n_7103) + j_7099), &c_7102, f64::NAN);
                }
                i_7100 = i_7100 + 1;
            }
            j_7099 = j_7099 + 1;
        }
    }

    fn f_bird_989_0(&self, x_7109: f64, y_7110: f64, l_7111: f64, pose_7112: f64, fly_7113: bool, a_7114: &Arr<f64>, r_7115: &Arr<f64>, k_7116: &R<S12>) {
        let mut M_7117: R<S33> = <R<S33>>::u();
        M_7117 = { let t0: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![52.0, 44.0, 72.0])); let t1: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![255.0, 240.0, 220.0])); let t2: Arr<f64> = self.f_nq_750(&k_7116, &r_7115); let t3: Arr<f64> = self.f_nq_750(&k_7116, &a_7114); let t4: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![255.0, 212.0, 28.0])); let t5: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![240.0, 200.0, 160.0])); R::new(S33 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5)], x: Default::default() }) };
        if fly_7113 {
            self.f_spr9_987(&self.g_BFLY_6540.getf(pose_7112), x_7109, (y_7110 + vgf(&self.g_BOY_6542, pose_7112)), vgf(&self.g_BOX_6541, pose_7112), l_7111, &M_7117);
        } else {
            self.f_spr9_987(&self.g_BSIT_6539.getf(pose_7112), x_7109, y_7110, 4.0, l_7111, &M_7117);
        }
    }

    fn f_bird_989_1(&self, x_7109: f64, y_7110: f64, l_7111: f64, pose_7112: i64, fly_7113: bool, a_7114: &Arr<f64>, r_7115: &Arr<f64>, k_7116: &R<S12>) {
        let mut M_7117: R<S33> = <R<S33>>::u();
        M_7117 = { let t0: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![52.0, 44.0, 72.0])); let t1: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![255.0, 240.0, 220.0])); let t2: Arr<f64> = self.f_nq_750(&k_7116, &r_7115); let t3: Arr<f64> = self.f_nq_750(&k_7116, &a_7114); let t4: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![255.0, 212.0, 28.0])); let t5: Arr<f64> = self.f_nq_750(&k_7116, &Arr::of(vec![240.0, 200.0, 160.0])); R::new(S33 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5)], x: Default::default() }) };
        if fly_7113 {
            self.f_spr9_987(&self.g_BFLY_6540.get(pose_7112), x_7109, (y_7110 + vg(&self.g_BOY_6542, pose_7112)), vg(&self.g_BOX_6541, pose_7112), l_7111, &M_7117);
        } else {
            self.f_spr9_987(&self.g_BSIT_6539.get(pose_7112), x_7109, y_7110, 4.0, l_7111, &M_7117);
        }
    }

    fn f_finch_990(&self, k_7118: &R<S12>, S_7119: &R<S8>, i_7120: i64, fresh_7121: bool) {
        let mut B_7122: R<S24> = <R<S24>>::u();
        let mut n_7123: f64 = f64::NAN;
        let mut on_7124: bool = false;
        let mut tx_7125: f64 = f64::NAN;
        let mut ty_7126: f64 = f64::NAN;
        let mut p_7127: [f64; 2] = <[f64; 2]>::u();
        let mut h_7128: R<S25> = <R<S25>>::u();
        let mut q_7129: R<S32> = <R<S32>>::u();
        let mut u_7130: f64 = f64::NAN;
        let mut a_7131: f64 = f64::NAN;
        let mut r_7132: f64 = f64::NAN;
        let mut w_7133: bool = false;
        let mut y_7134: i64 = 0;
        let mut sheltered_7135: bool = false;
        B_7122 = S_7119.fb_.r().get(i_7120);
        n_7123 = vgf(&self.g_FNO_6538.atf(S_7119.d[38].get()), S_7119.d[42].get());
        on_7124 = ((i_7120 as f64) < n_7123);
        q_7129 = self.g_FCO_6537.get(i_7120);
        sheltered_7135 = false;
        if fresh_7121 {
            B_7122.at_.set(((if on_7124 { i_7120 } else { (-1) }) as f64));;
            B_7122.p_.set(1.01);;
            B_7122.x_.set(140.0);;
            B_7122.y_.set(10.0);;
            B_7122.w_.set((3.0 + ((i_7120 as f64) * 2.7)));;
            B_7122.l_.set(-1.0);;
            B_7122.to_.set(B_7122.at_.get());;
            B_7122.sh_.set(sheltered_7135);;
        }
        if (B_7122.p_.get() >= 1.0) {
            {  let t0 = B_7122.w_.get(); let t1 = (t0 - k_7118.dt_.get()); B_7122.w_.set(t1);  };
            if ((on_7124 && (B_7122.at_.get() < 0.0)) && (S_7119.d[9].get() > (3.0 + ((i_7120 as f64) * 1.3)))) {
                B_7122.p_.set(0.0);;
                B_7122.at_.set((i_7120 as f64));;
                B_7122.fx_.set(134.0);;
                B_7122.fy_.set(((8 + (i_7120 * 3)) as f64));;
                B_7122.l_.set(-1.0);;
                B_7122.sh_.set(sheltered_7135);;
            } else {
                if ((!on_7124 && (B_7122.at_.get() >= 0.0)) && (S_7119.d[9].get() > (0.6 + ((i_7120 as f64) * 0.5)))) {
                    B_7122.p_.set(0.0);;
                    B_7122.at_.set(-1.0);;
                    B_7122.fx_.set(B_7122.x_.get());;
                    B_7122.fy_.set(B_7122.y_.get());;
                    B_7122.l_.set(1.0);;
                } else {
                    if (((on_7124 && (B_7122.at_.get() >= 0.0)) && ((B_7122.w_.get() < 0.0) || (B_7122.sh_.get() != sheltered_7135))) && !fresh_7121) {
                        B_7122.w_.set((9.0 + ((i_7120 as f64) * 2.3)));;
                        B_7122.p_.set(0.0);;
                        B_7122.fx_.set(B_7122.x_.get());;
                        B_7122.fy_.set(B_7122.y_.get());;
                        B_7122.sh_.set(sheltered_7135);;
                    }
                }
            }
        }
        p_7127 = (if B_7122.sh_.get() { self.g_PCR_6536.get((i32i(i_7120) & i32i(1))) } else { self.g_PCH_6535.get(i_7120) });;
        h_7128 = S_7119.hd_.r().getf(p_7127[0]);;
        tx_7125 = (h_7128.x_.get() + p_7127[1]);;
        ty_7126 = self.f_rim_988(&h_7128, tx_7125);;
        if (B_7122.at_.get() < 0.0) {
            tx_7125 = 138.0;;
            ty_7126 = ((6 + (i_7120 * 4)) as f64);;
        }
        if (B_7122.p_.get() < 1.0) {
            r_7132 = (m::abs((tx_7125 - B_7122.fx_.get())) + m::abs((ty_7126 - B_7122.fy_.get())));;
            B_7122.p_.set(m::min(1.0, (B_7122.p_.get() + ((k_7118.dt_.get() * 24.0) / m::max(22.0, r_7132)))));;
            u_7130 = B_7122.p_.get();;
            a_7131 = ((u_7130 * u_7130) * (3.0 - (2.0 * u_7130)));;
            w_7133 = (r_7132 < 14.0);;
            {  let t2 = (self.f_lerp_3(B_7122.fx_.get(), tx_7125, a_7131) + (if w_7133 { (m::sin((u_7130 * 3.141592653589793)) * 9.0) } else { 0.0 })); B_7122.x_.set(t2); };
            {  let t3 = ((self.f_lerp_3(B_7122.fy_.get(), ty_7126, a_7131) - (m::sin((u_7130 * 3.141592653589793)) * ((if w_7133 { 7 } else { 5 }) as f64))) + (m::sin((u_7130 * 15.0)) * (if w_7133 { 0.0 } else { 1.6 }))); B_7122.y_.set(t3); };
            if !w_7133 {
                B_7122.l_.set(((if (tx_7125 > B_7122.fx_.get()) { 1 } else { (-1) }) as f64));;
            } else {
                B_7122.l_.set(((if (u_7130 < 0.5) { 1 } else { (-1) }) as f64));;
            }
            self.f_bird_989_0(B_7122.x_.get(), (B_7122.y_.get() - 2.0), B_7122.l_.get(), vg(&([0.0, 1.0, 2.0, 1.0]), ((i32f(((k_7118.t_.get() * 11.0) + ((i_7120 as f64) * 1.3))) | i32i(0)) % 4)), true, &q_7129._0_.get(), &q_7129._1_.get(), &k_7118);
            return;
        }
        if (B_7122.at_.get() < 0.0) {
            return;
        }
        B_7122.x_.set(tx_7125);;
        B_7122.y_.set(ty_7126);;
        B_7122.l_.set(((if ((i32i((i32i(i_7120) & i32i(1))) ^ i32i((if (m::sin(((k_7118.t_.get() * 0.3) + q_7129._2_.get())) > 0.4) { 1 } else { 0 }))) != 0) { 1 } else { (-1) }) as f64));;
        y_7134 = (if ((m::sin(((k_7118.t_.get() * 3.6) + (q_7129._2_.get() * 3.0))) > 0.3) && (m::sin(((k_7118.t_.get() * 0.7) + q_7129._2_.get())) > (-0.3))) { 1 } else { 0 });;
        self.f_bird_989_1(B_7122.x_.get(), B_7122.y_.get(), B_7122.l_.get(), y_7134, false, &q_7129._0_.get(), &q_7129._1_.get(), &k_7118);
    }

    fn f_chunks_981(&self, k_7018: &R<S12>, S_7019: &R<S8>) {
        let mut L_7020: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7021: i64 = 0;
        let mut q_7022: Arr<f64> = <Arr<f64>>::u();
        let mut w_7023: i64 = 0;
        L_7020 = S_7019.ck_.get();
        i_7021 = (L_7020.len() - 1);;
        'l1: while (i_7021 >= 0) {
            'c1: {
                q_7022 = L_7020.get(i_7021);;
                {  let t0 = q_7022.get(2); let t1 = (t0 + (42.0 * k_7018.dt_.get())); q_7022.set(2, t1);  };
                {  let t2 = q_7022.get(1); let t3 = (t2 + (q_7022.get(2) * k_7018.dt_.get())); q_7022.set(1, t3);  };
                {  let t4 = q_7022.get(0); let t5 = (t4 + (q_7022.get(5) * k_7018.dt_.get())); q_7022.set(0, t5);  };
                {  let t6 = q_7022.get(4); let t7 = (t6 + k_7018.dt_.get()); q_7022.set(4, t7);  };
                if (q_7022.get(1) > 66.0) {
                    let _ = L_7020.splice((i_7021 as f64), 1.0, vec![]);
                    break 'c1;
                }
                w_7023 = i64f(m::round((q_7022.get(3) * (1.0 - (q_7022.get(4) * 0.35)))));
                if (w_7023 < 2) {
                    w_7023 = 2;;
                }
                self.f_hl_618_1(q_7022.get(0), q_7022.get(1), w_7023, &k_7018.sc_.get(), f64::NAN);
                self.f_hl_618_1((q_7022.get(0) + 1.0), (q_7022.get(1) + 1.0), (w_7023 - 1), &k_7018.sc_.get(), f64::NAN);
                self.f_hl_618_1((q_7022.get(0) + 2.0), (q_7022.get(1) + 2.0), 1.max((w_7023 - 3)), &k_7018.sq_.get(), f64::NAN);
                self.f_px_616_3((q_7022.get(0) - 2.0), (q_7022.get(1) - 3.0), &k_7018.sc_.get(), f64::NAN);
                self.f_px_616_3(((q_7022.get(0) + (w_7023 as f64)) + 1.0), (q_7022.get(1) - 2.0), &k_7018.sc_.get(), f64::NAN);
                if (q_7022.get(4) > 0.4) {
                    self.f_px_616_3((q_7022.get(0) + ((w_7023 as f64) * 0.4)), (q_7022.get(1) - 5.0), &k_7018.sc_.get(), f64::NAN);
                }
            }
            i_7021 = i_7021 - 1;
        }
    }

    fn f_drip_998(&self, k_7213: &R<S12>, x_7214: f64, y_7215: f64, u_7216: f64, v_7217: f64, f_7218: i64) {
        let mut u_2_9812: f64 = f64::NAN;
        if (u_7216 < 0.4) {
            self.f_px_616_3(x_7214, y_7215, &k_7213.wt_.get(), ((v_7217 * u_7216) * 2.2));
            if (u_7216 > 0.2) {
                self.f_px_616_3(x_7214, (y_7215 + 1.0), &k_7213.wt_.get(), ((v_7217 * (u_7216 - 0.2)) * 4.0));
            }
        } else {
            u_2_9812 = ((u_7216 - 0.4) / 0.6);;
            self.f_rect_617_1(x_7214, ((y_7215 + 1.0) + ((u_2_9812 * u_2_9812) * (f_7218 as f64))), 1, 2, &k_7213.wt_.get(), v_7217);
        }
    }

    fn f_drips_999(&self, k_7219: &R<S12>, S_7220: &R<S8>) {
        let mut v_7221: f64 = f64::NAN;
        let mut i_7222: i64 = 0;
        let mut p_7223: i64 = 0;
        let mut B_7224: Ta<f32> = <Ta<f32>>::u();
        let mut sp_7225: f64 = f64::NAN;
        let mut L_7226: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_2_9813: i64 = 0;
        v_7221 = m::max(m::max(S_7220.d[47].get(), (S_7220.w_.r().get(8) * 0.8)), (S_7220.d[59].get() * 0.7));
        sp_7225 = ((0.28 + (0.27 * S_7220.d[47].get())) + (0.25 * S_7220.d[57].get()));
        L_7226 = S_7220.tips_.get();
        if (v_7221 >= 0.12) {
            i_7222 = 0;;
            'l1: while (i_7222 < L_7226.len()) {
                self.f_drip_998(&k_7219, L_7226.at(i_7222)[0], L_7226.at(i_7222)[1], (((S_7220.d[52].get() * (1.0 + (((i_7222 % 3) as f64) * 0.13))) + ((i_7222 as f64) * 0.37)) % 1.0), v_7221, 20);
                i_7222 = i_7222 + 1;
            }
            i_2_9813 = 0;;
            'l2: while (i_2_9813 < 4) {
                B_7224 = S_7220.hd_.r().at(i_2_9813).bt_.get();;
                p_7223 = 0;;
                'l3: while ((p_7223 as f64) < self.g_HB9_6511.at(i_2_9813).n_.get()) {
                    if (((B_7224.get(((p_7223 * 3) + 2)) > 0.0) && (B_7224.get(((p_7223 * 3) + 1)) > (S_7220.hd_.r().at(i_2_9813).y_.get() + (self.g_HB9_6511.at(i_2_9813).r_.get() * 0.35)))) && ((p_7223 % 2) == 0)) {
                        self.f_drip_998(&k_7219, B_7224.get((p_7223 * 3)), (B_7224.get(((p_7223 * 3) + 1)) + 1.0), ((((S_7220.d[52].get() * (1.0 + (((p_7223 % 3) as f64) * 0.11))) + ((p_7223 as f64) * 0.29)) + ((i_2_9813 as f64) * 0.4)) % 1.0), v_7221, 26);
                    }
                    p_7223 = p_7223 + 1;
                }
                i_2_9813 = i_2_9813 + 1;
            }
            {  let t0 = S_7220.d[52].get(); let t1 = (t0 + (k_7219.dt_.get() * sp_7225)); S_7220.d[52].set(t1);  };
        }
        L_7226.set_len(0.0);
    }

    fn f_petals_993(&self, k_7162: &R<S12>, S_7163: &R<S8>) {
        let mut L_7164: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7165: i64 = 0;
        let mut q_7166: R<S25> = <R<S25>>::u();
        let mut w_7167: Ta<f64> = <Ta<f64>>::u();
        let mut r_7168: f64 = f64::NAN;
        let mut wn_7169: f64 = f64::NAN;
        let mut h_7170: f64 = f64::NAN;
        let mut y_7171: bool = false;
        let mut CC_7172: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_3_9786: Arr<f64> = <Arr<f64>>::u();
        L_7164 = S_7163.pt_.get();
        w_7167 = S_7163.w_.get();
        r_7168 = ((((((5.0 * w_7167.get(2)) + (8.0 * w_7167.get(11))) + (0.25 * w_7167.get(3))) + (0.12 * w_7167.get(0))) + (if (((S_7163.d[38].get() == 7.0) && (S_7163.d[58].get() > 0.05)) && (S_7163.d[58].get() < 0.98)) { 2.6 } else { (0.3 * w_7167.get(7)) })) * (1.0 - S_7163.d[14].get()));
        wn_7169 = S_7163.d[49].get();
        CC_7172 = Arr::<Arr<f64>>::of(vec![k_7162.RP_.r().get(11), k_7162.RP_.r().get(7), k_7162.RP_.r().get(13)]);
        if ((self.rng.next() < (r_7168 * k_7162.dt_.get())) && (L_7164.len() < 60)) {
            h_7170 = self.rng.next();;
            if (h_7170 < 0.45) {
                q_7166 = S_7163.hd_.r().get((i32f((self.rng.next() * 4.0)) | i32i(0)));;
                let _ = L_7164.push(Arr::<f64>::of(vec![(q_7166.x_.get() + ((self.rng.next() - 0.5) * 14.0)), (q_7166.y_.get() + ((self.rng.next() - 0.5) * 12.0)), (self.rng.next() * 6.0), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), self.rng.next()]));
            } else {
                let _ = L_7164.push(Arr::<f64>::of(vec![-3.0, (6.0 + (self.rng.next() * 44.0)), (self.rng.next() * 6.0), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), self.rng.next()]));
            }
        }
        i_7165 = (L_7164.len() - 1);;
        'l1: while (i_7165 >= 0) {
            'c1: {
                q_3_9786 = L_7164.get(i_7165);;
                {  let t0 = q_3_9786.get(0); let t1 = (t0 + ((k_7162.dt_.get() * (1.0 + (wn_7169 * 44.0))) * (0.7 + (q_3_9786.get(4) * 0.5)))); q_3_9786.set(0, t1);  };
                {  let t2 = q_3_9786.get(1); let t3 = (t2 + (k_7162.dt_.get() * (((7.0 - m::min(5.0, (wn_7169 * 6.0))) + (m::sin(((k_7162.t_.get() * 2.0) + q_3_9786.get(2))) * 3.4)) + ((wn_7169 * 5.0) * m::sin(((k_7162.t_.get() * 1.3) + q_3_9786.get(2))))))); q_3_9786.set(1, t3);  };
                if ((q_3_9786.get(0) > 130.0) || (q_3_9786.get(1) > 65.0)) {
                    let _ = L_7164.splice((i_7165 as f64), 1.0, vec![]);
                    break 'c1;
                }
                y_7171 = (m::sin(((k_7162.t_.get() * 5.0) + q_3_9786.get(2))) > 0.0);;
                self.f_rect_617_1((q_3_9786.get(0) + (m::sin(((k_7162.t_.get() * 1.7) + q_3_9786.get(2))) * 1.4)), q_3_9786.get(1), (if y_7171 { 2 } else { 1 }), (if y_7171 { 1 } else { 2 }), &CC_7172.getf(q_3_9786.get(3)), f64::NAN);
            }
            i_7165 = i_7165 - 1;
        }
    }

    fn f_land_994(&self, S_7173: &R<S8>, x_7174: f64) -> [f64; 2] {
        let mut r_7175: f64 = f64::NAN;
        let mut h_7176: R<S25> = <R<S25>>::u();
        let mut d_7177: f64 = f64::NAN;
        let mut i_7178: i64 = 0;
        r_7175 = self.rng.next();
        i_7178 = 0;;
        'l1: while (i_7178 < 4) {
            h_7176 = S_7173.hd_.r().get(i_7178);;
            d_7177 = ((x_7174 - h_7176.x_.get()) / self.g_HB9_6511.at(i_7178).r_.get());;
            if ((m::abs(d_7177) < 0.95) && (r_7175 < 0.45)) {
                return [(h_7176.y_.get() - ((self.g_HB9_6511.at(i_7178).r_.get() * m::sqrt((1.0 - (d_7177 * d_7177)))) * 0.9)), ((2 + i_7178) as f64)];
            }
            i_7178 = i_7178 + 1;
        }
        if (((x_7174 > 44.0) && (x_7174 < 64.0)) && (r_7175 < 0.25)) {
            return [(28.0 + (self.rng.next() * 3.0)), 1.0];
        }
        return [(40.0 + (m::pow(self.rng.next(), 0.7) * 25.0)), 0.0];
    }

    fn f_pick_995(&self, S_7179: &R<S8>, q_7180: &R<S22>, warm_7181: i64) {
        let mut r_7182: f64 = f64::NAN;
        let mut z_7183: f64 = f64::NAN;
        let mut m_7184: i64 = 0;
        let mut L_7185: [f64; 2] = <[f64; 2]>::u();
        let mut X_7186: f64 = f64::NAN;
        let mut I_7187: Ta<f64> = <Ta<f64>>::u();
        r_7182 = self.rng.next();
        z_7183 = 0.0;
        I_7187 = S_7179.I_.get();
        q_7180.k_.set(-1.0);;
        m_7184 = 0;;
        'l1: while (m_7184 < 6) {
            z_7183 = (z_7183 + I_7187.get(m_7184));;
            if (r_7182 < z_7183) {
                q_7180.k_.set((m_7184 as f64));;
                break 'l1;
            }
            m_7184 = m_7184 + 1;
        }
        q_7180.w_.set((self.rng.next() * 0.9));;
        if (q_7180.k_.get() < 0.0) {
            return;
        }
        q_7180.y_.set((if (warm_7181 != 0) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7180.s_.set(vgf(&self.g_RATE_6551, q_7180.k_.get()));;
        X_7186 = (self.rng.next() * 128.0);;
        L_7185 = self.f_land_994(&S_7179, X_7186);;
        q_7180.l_.set(L_7185[0]);;
        q_7180.g_.set(L_7185[1]);;
        q_7180.x_.set((X_7186 - (q_7180.s_.get() * (q_7180.l_.get() - q_7180.y_.get()))));;
        q_7180.b_.set(0.0);;
        q_7180.h_.set((self.rng.next() * 6.0));;
        q_7180.v_.set(((vgf(&self.g_VEL_6552, q_7180.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7180.k_.get() == 4.0) { (0.8 + (q_7180.f_.get() * 0.3)) } else { 1.0 })));;
        if (q_7180.y_.get() > q_7180.l_.get()) {
            q_7180.y_.set((q_7180.l_.get() - 1.0));;
        }
    }

    fn f_ondisc_996(&self, S_7188: &R<S8>, x_7189: f64, y_7190: f64) -> bool {
        let mut i_7191: i64 = 0;
        let mut h_7192: R<S25> = <R<S25>>::u();
        let mut a_7193: f64 = f64::NAN;
        let mut b_7194: f64 = f64::NAN;
        let mut r_7195: f64 = f64::NAN;
        i_7191 = 0;;
        'l1: while (i_7191 < 4) {
            h_7192 = S_7188.hd_.r().get(i_7191);;
            a_7193 = (((x_7189 + 0.5) - h_7192.x_.get()) - ((h_7192.fx_.get() * self.g_HB9_6511.at(i_7191).r_.get()) * 0.3));;
            b_7194 = (((y_7190 + 0.5) - h_7192.y_.get()) - ((h_7192.fy_.get() * self.g_HB9_6511.at(i_7191).r_.get()) * 0.3));;
            r_7195 = ((self.g_HB9_6511.at(i_7191).r_.get() * 0.62) + 1.0);;
            if (((a_7193 * a_7193) + (b_7194 * b_7194)) < (r_7195 * r_7195)) {
                return true;
            }
            i_7191 = i_7191 + 1;
        }
        return false;
    }

    fn f_fall_997(&self, k_7196: &R<S12>, S_7197: &R<S8>) {
        let mut I_7198: Ta<f64> = <Ta<f64>>::u();
        let mut i_7199: i64 = 0;
        let mut q_7200: R<S22> = <R<S22>>::u();
        let mut n_7201: i64 = 0;
        let mut x_7202: f64 = f64::NAN;
        let mut y_7203: f64 = f64::NAN;
        let mut j_7204: i64 = 0;
        let mut A_7205: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut to_7206: Ta<f64> = <Ta<f64>>::u();
        let mut sum_7207: f64 = f64::NAN;
        let mut f_7208: f64 = f64::NAN;
        let mut L_7209: f64 = f64::NAN;
        let mut c1_7210: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7211: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7212: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9794: i64 = 0;
        let mut i_3_9795: i64 = 0;
        let mut i_4_9796: i64 = 0;
        let mut i_5_9797: i64 = 0;
        let mut i_6_9798: i64 = 0;
        let mut i_7_9799: i64 = 0;
        let mut i_8_9800: i64 = 0;
        let mut q_3_9802: Arr<f64> = <Arr<f64>>::u();
        let mut L_3_9804: f64 = f64::NAN;
        let mut x_3_9806: i64 = 0;
        let mut y_3_9808: i64 = 0;
        let mut j_3_9810: i64 = 0;
        I_7198 = S_7197.I_.get();
        n_7201 = 190;
        A_7205 = S_7197.dp_.get();
        to_7206 = S_7197.Io_.get();
        sum_7207 = 0.0;
        i_7199 = 0;;
        'l1: while (i_7199 < 6) {
            to_7206.seti(i_7199, 0);;
            i_7199 = i_7199 + 1;
        }
        if (S_7197.d[11].get() > 2.6) {
            if (S_7197.d[38].get() == 5.0) {
                to_7206.set(0, 0.3);;
            }
            if (S_7197.d[38].get() == 6.0) {
                to_7206.set(1, 0.72);;
            }
            if (S_7197.d[38].get() == 7.0) {
                to_7206.set(2, 0.22);;
            }
            if (S_7197.d[38].get() == 8.0) {
                to_7206.set(3, 0.32);;
            }
            if (S_7197.d[38].get() == 9.0) {
                to_7206.set(4, 0.46);;
            }
            if (S_7197.d[38].get() == 11.0) {
                to_7206.set(5, 0.5);;
            }
        }
        i_2_9794 = 0;;
        'l2: while (i_2_9794 < 6) {
            I_7198.set(i_2_9794, (if (to_7206.get(i_2_9794) > I_7198.get(i_2_9794)) { m::min(to_7206.get(i_2_9794), (I_7198.get(i_2_9794) + (k_7196.dt_.get() * (0.012 + (I_7198.get(i_2_9794) * 0.45))))) } else { m::max(to_7206.get(i_2_9794), (I_7198.get(i_2_9794) - (k_7196.dt_.get() * (0.02 + (I_7198.get(i_2_9794) * 0.4))))) }));;
            sum_7207 = (sum_7207 + I_7198.get(i_2_9794));;
            i_2_9794 = i_2_9794 + 1;
        }
        if !A_7205.clone().some() {
            A_7205 = {  let t0 = Arr::<R<S22>>::of(vec![]); S_7197.dp_.set(t0.clone()); t0 };;
            i_3_9795 = 0;;
            'l3: while (i_3_9795 < n_7201) {
                let _ = A_7205.push(R::new(S22 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_9795 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.5), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                i_3_9795 = i_3_9795 + 1;
            }
            S_7197.sp_.set(Arr::<Arr<f64>>::of(vec![]));;
            if (S_7197.d[11].get() > 90.0) {
                i_4_9796 = 0;;
                'l4: while (i_4_9796 < 6) {
                    I_7198.set(i_4_9796, to_7206.get(i_4_9796));;
                    i_4_9796 = i_4_9796 + 1;
                }
                i_5_9797 = 0;;
                'l5: while (i_5_9797 < n_7201) {
                    self.f_pick_995(&S_7197, &A_7205.get(i_5_9797), 1);
                    i_5_9797 = i_5_9797 + 1;
                }
            }
        }
        if (sum_7207 < 0.002) {
            i_6_9798 = 0;;
            'l6: while (i_6_9798 < n_7201) {
                if (A_7205.at(i_6_9798).k_.get() >= 0.0) {
                    break 'l6;
                }
                i_6_9798 = i_6_9798 + 1;
            }
            if ((i_6_9798 == n_7201) && !(S_7197.sp_.r().len() != 0)) {
                return;
            }
        }
        c1_7210 = self.f_nq_750(&k_7196, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7211 = self.f_nq_750(&k_7196, &Arr::of(vec![188.0, 204.0, 240.0]));
        cs_7212 = k_7196.wt_.get();
        if (k_7196.dw_.get() < 1.0) {
            c1_7210 = self.f_mix_615(&c1_7210, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7196.dw_.get())));;
        }
        i_7_9799 = 0;;
        'l7: while (i_7_9799 < n_7201) {
            'c7: {
                q_7200 = A_7205.get(i_7_9799);;
                if (q_7200.k_.get() < 0.0) {
                    {  let t1 = q_7200.w_.get(); let t2 = (t1 - k_7196.dt_.get()); q_7200.w_.set(t2);  };
                    if ((q_7200.w_.get() < 0.0) && (sum_7207 > 0.004)) {
                        self.f_pick_995(&S_7197, &q_7200, 0);
                    }
                    break 'c7;
                }
                if tr(q_7200.b_.get()) {
                    {  let t3 = q_7200.vy_.get(); let t4 = (t3 + (95.0 * k_7196.dt_.get())); q_7200.vy_.set(t4);  };
                    {  let t5 = q_7200.y_.get(); let t6 = (t5 + (q_7200.vy_.get() * k_7196.dt_.get())); q_7200.y_.set(t6);  };
                    {  let t7 = q_7200.x_.get(); let t8 = (t7 + (q_7200.s_.get() * k_7196.dt_.get())); q_7200.x_.set(t8);  };
                    if (q_7200.y_.get() > q_7200.l_.get()) {
                        q_7200.y_.set(q_7200.l_.get());;
                        {  let t9 = q_7200.b_.get(); let n_ = t9 + 1.0; q_7200.b_.set(n_);  };
                        q_7200.vy_.set(-14.0);;
                        if (q_7200.b_.get() > 4.0) {
                            q_7200.k_.set(-1.0);;
                            break 'c7;
                        }
                    }
                    if (q_7200.y_.get() > 66.0) {
                        q_7200.k_.set(-1.0);;
                        break 'c7;
                    }
                    if !self.f_ondisc_996(&S_7197, q_7200.x_.get(), (q_7200.y_.get() - 1.0)) {
                        self.f_rect_617_1(q_7200.x_.get(), (q_7200.y_.get() - 1.0), 2, 2, &cs_7212, f64::NAN);
                    }
                    break 'c7;
                }
                {  let t10 = q_7200.y_.get(); let t11 = (t10 + (q_7200.v_.get() * k_7196.dt_.get())); q_7200.y_.set(t11);  };
                {  let t12 = q_7200.x_.get(); let t13 = (t12 + ((q_7200.v_.get() * q_7200.s_.get()) * k_7196.dt_.get())); q_7200.x_.set(t13);  };
                if (q_7200.y_.get() >= q_7200.l_.get()) {
                    if (q_7200.k_.get() == 2.0) {
                        q_7200.b_.set(1.0);;
                        q_7200.vy_.set((-18.0 - (self.rng.next() * 12.0)));;
                        q_7200.s_.set(((self.rng.next() * 18.0) - 9.0));;
                        if (q_7200.g_.get() > 1.0) {
                            S_7197.hd_.r().atf((q_7200.g_.get() - 2.0)).kick_.set(1.0);;
                        }
                        if tr(q_7200.g_.get()) {
                            q_7200.l_.set((47.0 + (self.rng.next() * 14.0)));;
                            q_7200.b_.set(2.0);;
                        }
                        break 'c7;
                    }
                    if ((q_7200.k_.get() != 4.0) && (S_7197.sp_.r().len() < 46)) {
                        let _ = S_7197.sp_.r().push(Arr::<f64>::of(vec![q_7200.x_.get(), q_7200.l_.get(), 0.001]));
                    }
                    self.f_pick_995(&S_7197, &q_7200, 0);
                    if (q_7200.k_.get() >= 0.0) {
                        L_7209 = (-2.0 - (self.rng.next() * 20.0));;
                        {  let t14 = q_7200.x_.get(); let t15 = (t14 + (q_7200.s_.get() * (L_7209 - q_7200.y_.get()))); q_7200.x_.set(t15);  };
                        q_7200.y_.set(L_7209);;
                    }
                    break 'c7;
                }
                x_7202 = q_7200.x_.get();;
                y_7203 = q_7200.y_.get();;
                if (((q_7200.k_.get() > 1.0) && (q_7200.k_.get() < 5.0)) && self.f_ondisc_996(&S_7197, x_7202, y_7203)) {
                    break 'c7;
                }
                if (q_7200.k_.get() == 4.0) {
                    x_3_9806 = i64f(m::round((x_7202 + (m::sin(((k_7196.t_.get() * 0.9) + q_7200.h_.get())) * 1.8))));;
                    y_3_9808 = i64f(m::round(y_7203));;
                    if (q_7200.f_.get() == 1.0) {
                        self.f_rect_617_0(x_3_9806, y_3_9808, 2, 2, &cs_7212, f64::NAN);
                    } else {
                        self.f_px_616_0(x_3_9806, y_3_9808, &cs_7212, f64::NAN);
                    }
                    break 'c7;
                }
                if (q_7200.k_.get() == 2.0) {
                    self.f_rect_617_1(x_7202, y_7203, 2, 2, &cs_7212, f64::NAN);
                    break 'c7;
                }
                if (q_7200.k_.get() == 3.0) {
                    if ((i32i(i_7_9799) & i32i(1)) != 0) {
                        self.f_px_616_3(x_7202, y_7203, &cs_7212, f64::NAN);
                        self.f_px_616_3((x_7202 + 1.0), y_7203, &cs_7212, f64::NAN);
                        self.f_px_616_3(x_7202, (y_7203 + 1.0), &c2_7211, f64::NAN);
                    } else {
                        j_7204 = 0;;
                        'l8: while (j_7204 < 3) {
                            self.f_px_616_3((x_7202 - ((j_7204 as f64) * q_7200.s_.get())), (y_7203 - (j_7204 as f64)), &c2_7211, (0.9 - ((j_7204 as f64) * 0.2)));
                            j_7204 = j_7204 + 1;
                        }
                    }
                    break 'c7;
                }
                L_3_9804 = (vgf(&self.g_LN_6553, q_7200.k_.get()) - ((if (q_7200.f_.get() < 1.0) { 2 } else { 0 }) as f64));;
                j_3_9810 = 0;;
                'l9: while ((j_3_9810 as f64) < L_3_9804) {
                    self.f_px_616_3((x_7202 - ((j_3_9810 as f64) * q_7200.s_.get())), (y_7203 - (j_3_9810 as f64)), &(if ((j_3_9810 < 2) && (q_7200.f_.get() == 1.0)) { c1_7210.clone() } else { c2_7211.clone() }), ((if (q_7200.f_.get() < 1.0) { 0.42 } else { 0.74 }) * (1.0 - (((j_3_9810 as f64) / L_3_9804) * 0.6))));
                    j_3_9810 = j_3_9810 + 1;
                }
            }
            i_7_9799 = i_7_9799 + 1;
        }
        i_8_9800 = (S_7197.sp_.r().len() - 1);;
        'l10: while (i_8_9800 >= 0) {
            'c10: {
                q_3_9802 = S_7197.sp_.r().get(i_8_9800);;
                {  let t16 = q_3_9802.get(2); let t17 = (t16 + (k_7196.dt_.get() * 3.6)); q_3_9802.set(2, t17);  };
                if (q_3_9802.get(2) > 1.0) {
                    let _ = S_7197.sp_.r().splice((i_8_9800 as f64), 1.0, vec![]);
                    break 'c10;
                }
                f_7208 = q_3_9802.get(2);;
                self.f_px_616_3(((q_3_9802.get(0) - 1.0) - (f_7208 * 2.0)), ((q_3_9802.get(1) - 1.0) - f_7208), &c1_7210, (0.75 * (1.0 - f_7208)));
                self.f_px_616_3(((q_3_9802.get(0) + 1.0) + (f_7208 * 2.0)), ((q_3_9802.get(1) - 1.0) - f_7208), &c1_7210, (0.75 * (1.0 - f_7208)));
            }
            i_8_9800 = i_8_9800 - 1;
        }
    }

    fn f_anon_1020(&self, c_7356: &R<S9>, o_7357: &R<S0>) {
        let mut k_7358: R<S12> = <R<S12>>::u();
        let mut S_7359: R<S8> = <R<S8>>::u();
        let mut i_7360: i64 = 0;
        let mut q_7361: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut v_7362: f64 = f64::NAN;
        let mut w_7363: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7364: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7365: f64 = f64::NAN;
        let mut gq_7366: Arr<f64> = <Arr<f64>>::u();
        let mut fq_7367: Arr<f64> = <Arr<f64>>::u();
        let mut fg_7368: f64 = f64::NAN;
        let mut on_7369: f64 = f64::NAN;
        let mut fresh_7370: bool = false;
        let mut i_2_9867: i64 = 0;
        let mut i_3_9868: i64 = 0;
        let mut v_2_9869: f64 = f64::NAN;
        k_7358 = self.f_wk_88(&c_7356, &o_7357);
        S_7359 = c_7356.st_.r().sf9_.get();
        on_7369 = (if (o_7357.page_.get().some() && !((self.g_IX_6461.dg(o_7357.page_.get())).is_nan())) { self.g_IX_6461.dg(o_7357.page_.get()) } else { ((if k_7358.storm_.get() { 11 } else { (if k_7358.snow_.get() { 9 } else { (if k_7358.rain_.get() { 5 } else { (if k_7358.cloudy_.get() { 3 } else { (if (o_7357.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7370 = !S_7359.clone().some();
        self.f_figures_1001(&k_7358);
        k_7358.fl_.set(0.0);;
        self.f_place_959();
        self.f_heroes0_972();
        if fresh_7370 {
            S_7359 = self.f_begin_1015(&c_7356, &k_7358, on_7369);;
        }
        if !same(S_7359.d[38].get(), on_7369) {
            S_7359.d[38].set(on_7369);;
            S_7359.d[11].set(0.0);;
            S_7359.d[9].set(0.0);;
        }
        {  let t0 = S_7359.d[11].get(); let t1 = (t0 + k_7358.dt_.get()); S_7359.d[11].set(t1);  };
        {  let t2 = S_7359.d[9].get(); let t3 = (t2 + k_7358.dt_.get()); S_7359.d[9].set(t3);  };
        {  let t4 = S_7359.d[20].get(); let n_ = t4 + 1.0; S_7359.d[20].set(n_);  };
        self.f_clock_1004(&k_7358, &S_7359, on_7369, fresh_7370);
        self.f_winds_960(&k_7358, &S_7359);
        w_7363 = S_7359.w_.get();;
        Q_7364 = self.f_hues_1005(&k_7358, &S_7359, &w_7363);;
        i_7360 = 0;;
        'l1: while (i_7360 < 4) {
            self.f_posture_980(&k_7358, &S_7359, i_7360, fresh_7370);
            i_7360 = i_7360 + 1;
        }
        if (fresh_7370 || ((i32f(S_7359.d[20].get()) & i32i(1)) != 0)) {
            self.f_cfield_949(&S_7359, &k_7358);
        }
        lf_7365 = self.f_flash_1006(&k_7358, &S_7359, on_7369);;
        gq_7366 = self.f_C_1(&(if (k_7358.nW_.get() > 0.5) { Arr::of(vec![255.0, 232.0, 240.0]) } else { Arr::of(vec![255.0, 244.0, 204.0]) }));;
        if (fresh_7370 || !((i32f(S_7359.d[20].get()) & i32i(1)) != 0)) {
            self.f_heavens_1008(&k_7358, &S_7359, &Q_7364, lf_7365, &gq_7366);
            S_7359.kb_.r().put(&self.g_fb_5, f64::NAN);
        } else {
            self.g_fb_5.put(&S_7359.kb_.r(), f64::NAN);
        }
        fg_7368 = w_7363.get(4);;
        fq_7367 = self.f_mix_615(&self.f_mix_615(&Q_7364.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.06 * k_7358.dw_.get())), &Q_7364.get(17), (0.34 * k_7358.nW_.get()));;
        self.f_farm_983(&k_7358, &S_7359, &Q_7364);
        self.f_wheel_985(&k_7358, &S_7359, &Q_7364);
        self.f_smoke_986(&k_7358, &S_7359, &Q_7364);
        self.f_brook_962(&k_7358, &S_7359, &Q_7364);
        self.f_heads_968(&k_7358, &S_7359, &Q_7364, 0, 46);
        if (fg_7368 > 0.02) {
            self.f_fogs_1011(&k_7358, &S_7359, &fq_7367, (fg_7368 * (1.0 - (0.18 * k_7358.nW_.get()))), 1);
        }
        self.f_heads_968(&k_7358, &S_7359, &Q_7364, 46, 99);
        if (fg_7368 > 0.02) {
            self.f_fogs_1011(&k_7358, &S_7359, &fq_7367, (fg_7368 * (1.0 - (0.3 * k_7358.nW_.get()))), 2);
        }
        v_7362 = (w_7363.get(1) * (1.0 - (0.4 * k_7358.nW_.get())));;
        if (v_7362 > 0.03) {
            self.f_pools_1014(&k_7358, &S_7359, &Q_7364, v_7362);
        }
        v_2_9869 = ((w_7363.get(3) * (1.0 - (0.5 * k_7358.nW_.get()))) + ((w_7363.get(11) * 0.7) * (1.0 - k_7358.nW_.get())));;
        if (v_2_9869 > 0.03) {
            self.f_beam_992(&k_7358, &S_7359, &Q_7364, v_2_9869);
        }
        q_7361 = k_7358.Q_.get();;
        k_7358.Q_.set(<Arr<R<S13>>>::u());;
        i_2_9867 = 0;;
        'l2: while (i_2_9867 < q_7361.len()) {
            self.f_halo_953(q_7361.at(i_2_9867)._0_.get(), q_7361.at(i_2_9867)._1_.get(), q_7361.at(i_2_9867)._2_.get(), &q_7361.at(i_2_9867)._3_.get(), (q_7361.at(i_2_9867)._4_.get() * (1.0 - (0.5 * fg_7368))));
            i_2_9867 = i_2_9867 + 1;
        }
        self.f_flock_991(&k_7358, &S_7359, on_7369);
        self.f_hero_979(&k_7358, &S_7359, &Q_7364, 1);
        self.f_hero_979(&k_7358, &S_7359, &Q_7364, 0);
        self.f_hero_979(&k_7358, &S_7359, &Q_7364, 3);
        self.f_hero_979(&k_7358, &S_7359, &Q_7364, 2);
        i_3_9868 = 0;;
        'l3: while (i_3_9868 < 3) {
            self.f_finch_990(&k_7358, &S_7359, i_3_9868, fresh_7370);
            i_3_9868 = i_3_9868 + 1;
        }
        self.f_chunks_981(&k_7358, &S_7359);
        self.f_drips_999(&k_7358, &S_7359);
        self.f_petals_993(&k_7358, &S_7359);
        self.f_fall_997(&k_7358, &S_7359);
    }

    fn f___frame_1022(&self, op_7372: f64, t_7373: f64, dt_7374: f64, tod_7375: Sym, wx_7376: Sym, wind_7377: f64, page_7378: Sym, haze_7379: f64, lights_7380: bool, k_7381: f64, tt_7382: f64, p_7383: f64) {
        let mut o_7384: R<S0> = <R<S0>>::u();
        let mut a_7385: R<S1> = <R<S1>>::u();
        let mut q_7386: R<S2> = <R<S2>>::u();
        let mut q_2_9870: R<S2> = <R<S2>>::u();
        let mut q_4_9872: R<S2> = <R<S2>>::u();
        let mut a_2_9873: R<S1> = <R<S1>>::u();
        let mut a_3_9874: R<S1> = <R<S1>>::u();
        let mut a_4_9875: R<S1> = <R<S1>>::u();
        if (op_7372 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), sf9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7384 = R::new(S0 { tod_: Cell::new(tod_7375), wx_: Cell::new(wx_7376), wind_: Cell::new(wind_7377), haze_: Cell::new(haze_7379), lights_: Cell::new(lights_7380), future_: Cell::new(wx_7376), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7378) });
        self.g___c_308.t_.set(t_7373);;
        self.g___c_308.dt_.set(dt_7374);;
        if (op_7372 == 1.0) {
            q_7386 = self.f_evCtx_154(&o_7384, &self.g___c_308);;
            a_7385 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7381)), t0_: Cell::new(t_7373), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7382), skip_: Cell::new(false), b_: JC::new(<Arr<[f64; 3]>>::u()) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7385.clone());;
            if (a_7385.d_.r().start_.get()).some() {
                self.call0((a_7385.d_.r().start_.get()), &a_7385.clone(), &q_7386.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7385.skip_.get());;
            self.g___dur_311.set(a_7385.dur_.get());;
            if a_7385.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7372 == 2.0) {
            a_2_9873 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9873.clone().some() {
                a_2_9873.tt_.set(tt_7382);;
                a_2_9873.p_.set(p_7383);;
                if (a_2_9873.d_.r().draw_.get()).some() {
                    q_2_9870 = self.f_evCtx_154(&o_7384, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9873.d_.r().draw_.get()), &a_2_9873.clone(), &q_2_9870.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7372 == 3.0) {
            a_3_9874 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9874.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9874.d_.r().end_.get()).some() {
                    q_4_9872 = self.f_evCtx_154(&o_7384, &self.g___c_308);;
                    self.call2((a_3_9874.d_.r().end_.get()), &a_3_9874.clone(), &q_4_9872.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9875 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9875.clone().some() {
            a_4_9875.tt_.set(tt_7382);;
            a_4_9875.p_.set(p_7383);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1020(&self.g___c_308, &o_7384);
        self.f_noClip_19();
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135(&self, a_1307: i64, b_1308: i64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * ((b_1308 - a_1307) as f64)));
    }

    fn f_anon_1017(&self, e_7347: &R<S1>) {
        let mut i_7348: i64 = 0;
        e_7347.b_.set(Arr::<[f64; 3]>::of(vec![]));;
        i_7348 = 0;
        'l1: while (i_7348 < 7) {
            let _ = e_7347.b_.get().push([(((i_7348 * 5) as f64) + self.f_rR_135((-1), 1)), self.f_rR_135((-3), 3), self.f_rR_135(0, 6)]);
            i_7348 = i_7348 + 1;
        }
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1017 => { self.f_anon_1017(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_1018(&self, e_7349: &R<S1>, q_7350: &R<S2>) {
        let mut M_7351: R<S33> = <R<S33>>::u();
        M_7351 = (if q_7350.dusk_.get() { { let t0: Arr<f64> = Arr::of(vec![76.0, 56.0, 96.0]); let t1: Arr<f64> = Arr::of(vec![232.0, 200.0, 192.0]); let t2: Arr<f64> = Arr::of(vec![224.0, 72.0, 64.0]); let t3: Arr<f64> = Arr::of(vec![168.0, 124.0, 112.0]); let t4: Arr<f64> = Arr::of(vec![248.0, 188.0, 48.0]); let t5: Arr<f64> = Arr::of(vec![200.0, 152.0, 128.0]); R::new(S33 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5)], x: Default::default() }) } } else { { let t6: Arr<f64> = Arr::of(vec![52.0, 44.0, 72.0]); let t7: Arr<f64> = Arr::of(vec![255.0, 240.0, 220.0]); let t8: Arr<f64> = Arr::of(vec![240.0, 60.0, 52.0]); let t9: Arr<f64> = Arr::of(vec![216.0, 168.0, 120.0]); let t10: Arr<f64> = Arr::of(vec![255.0, 212.0, 28.0]); let t11: Arr<f64> = Arr::of(vec![240.0, 200.0, 160.0]); R::new(S33 { d: [JC::new(t6), JC::new(t7), JC::new(t8), JC::new(t9), JC::new(t10), JC::new(t11)], x: Default::default() }) } });
        e_7349.b_.get().for_each(|b0_: [f64; 3], b1_: i64| { let mut b_7352: [f64; 3] = b0_;         let mut x_7353: f64 = f64::NAN;
        let mut y_7354: f64 = f64::NAN;
        let mut s_7355: f64 = f64::NAN;
        x_7353 = ((-6.0 + (e_7349.p_.get() * 172.0)) - (b_7352[0] * 2.0));
        y_7354 = ((13.0 + (b_7352[1] * 1.6)) + (m::sin(((e_7349.p_.get() * 30.0) + (b_7352[2] * 0.3))) * 2.0));
        s_7355 = vg(&([0.0, 1.0, 2.0, 1.0]), ((i32f(((e_7349.tt_.get() * 11.0) + b_7352[2])) | i32i(0)) % 4));
        self.f_spr9_987(&self.g_BFLY_6540.getf(s_7355), x_7353, (y_7354 + vgf(&self.g_BOY_6542, s_7355)), 5.0, 1.0, &M_7351);
 });
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1018 => { self.f_anon_1018(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
