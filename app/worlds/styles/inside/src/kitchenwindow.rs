// Converted from the JS world "kitchenwindow" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("kitchenwindow.bin");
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
    ktch2_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), ktch2_: Ld::ld(r) } } }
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
    sh_: JC<Arr<R<S14>>>,
    tr_: JC<R<S15>>,
    trk_: JC<Ta<f32>>,
    age_: Cell<f64>,
    tw_: Cell<f64>,
    dr_: Cell<f64>,
    sd_: Cell<f64>,
    swp_: Cell<f64>,
    wv_: Cell<f64>,
    rot_: Cell<f64>,
    bow_: Cell<f64>,
    pg_: Cell<Sym>,
    L_: JC<Arr<Ta<f64>>>,
    dt_: Cell<f64>,
    dump_: Cell<f64>,
    gx_: Cell<f64>,
    sfr_: JC<R<S16>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { q_: Ld::ld(r), cl_: Ld::ld(r), pr_: Ld::ld(r), hh_: Ld::ld(r), sh_: Ld::ld(r), tr_: Ld::ld(r), trk_: Ld::ld(r), age_: Ld::ld(r), tw_: Ld::ld(r), dr_: Ld::ld(r), sd_: Ld::ld(r), swp_: Ld::ld(r), wv_: Ld::ld(r), rot_: Ld::ld(r), bow_: Ld::ld(r), pg_: Ld::ld(r), L_: Ld::ld(r), dt_: Ld::ld(r), dump_: Ld::ld(r), gx_: Ld::ld(r), sfr_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S32>>,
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
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S10 {
    page_: Cell<Sym>,
    pg_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    hf_: JC<Arr<f64>>,
    hm_: JC<Arr<f64>>,
    gy_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    lr_: JC<Arr<f64>>,
    bm_: JC<Arr<f64>>,
    mO_: JC<NMap<Arr<f64>>>,
    pn_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    dy_: Cell<f64>,
    warm_: Cell<f64>,
    la_: Cell<f64>,
    fire_: Cell<f64>,
    fi0_: Cell<f64>,
    bow_: Cell<f64>,
    pw_: Cell<f64>,
    pool_: Cell<f64>,
    fogc_: JC<Arr<f64>>,
    fl_: Cell<f64>,
    fx_: Cell<f64>,
    tw_: Cell<f64>,
    skA_: JC<Arr<f64>>,
    skB_: JC<Arr<f64>>,
    gu_: Cell<f64>,
    gl_: Cell<f64>,
    frost_: Cell<f64>,
    bo_: Cell<f64>,
    mb_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), hf_: Ld::ld(r), hm_: Ld::ld(r), gy_: Ld::ld(r), lt_: Ld::ld(r), lr_: Ld::ld(r), bm_: Ld::ld(r), mO_: Ld::ld(r), pn_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), dy_: Ld::ld(r), warm_: Ld::ld(r), la_: Ld::ld(r), fire_: Ld::ld(r), fi0_: Ld::ld(r), bow_: Ld::ld(r), pw_: Ld::ld(r), pool_: Ld::ld(r), fogc_: Ld::ld(r), fl_: Ld::ld(r), fx_: Ld::ld(r), tw_: Ld::ld(r), skA_: Ld::ld(r), skB_: Ld::ld(r), gu_: Ld::ld(r), gl_: Ld::ld(r), frost_: Ld::ld(r), bo_: Ld::ld(r), mb_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(253), Sym(135), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 253 => Some(0), 135 => Some(1), 134 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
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
    f_: Cell<f64>,
    u_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r), p_: Ld::ld(r), f_: Ld::ld(r), u_: Ld::ld(r) } } }
pub struct S15 {
    on_: Cell<f64>,
    x_: Cell<f64>,
    d_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { on_: Ld::ld(r), x_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S24>>,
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
    /// CA CB CP CQ CH CW CX t0 t1 t2 t3 lid
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(239), Sym(240), Sym(241), Sym(242), Sym(245), Sym(243), Sym(244), Sym(254), Sym(247), Sym(246), Sym(255), Sym(256)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 239 => Some(0), 240 => Some(1), 241 => Some(2), 242 => Some(3), 245 => Some(4), 243 => Some(5), 244 => Some(6), 254 => Some(7), 247 => Some(8), 246 => Some(9), 255 => Some(10), 256 => Some(11), _ => None } }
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
static K_S19: [Sym; 12] = [Sym(133), Sym(257), Sym(258), Sym(259), Sym(260), Sym(132), Sym(261), Sym(262), Sym(263), Sym(131), Sym(264), Sym(130)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 257 => Some(1), 258 => Some(2), 259 => Some(3), 260 => Some(4), 132 => Some(5), 261 => Some(6), 262 => Some(7), 263 => Some(8), 131 => Some(9), 264 => Some(10), 130 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> Sym { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 36] = [Sym(265), Sym(165), Sym(167), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(171), Sym(173), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 265 => Some(0), 165 => Some(1), 167 => Some(2), 266 => Some(3), 267 => Some(4), 268 => Some(5), 269 => Some(6), 270 => Some(7), 271 => Some(8), 272 => Some(9), 273 => Some(10), 274 => Some(11), 275 => Some(12), 276 => Some(13), 277 => Some(14), 278 => Some(15), 279 => Some(16), 280 => Some(17), 281 => Some(18), 171 => Some(19), 173 => Some(20), 282 => Some(21), 283 => Some(22), 284 => Some(23), 285 => Some(24), 286 => Some(25), 287 => Some(26), 288 => Some(27), 289 => Some(28), 290 => Some(29), 291 => Some(30), 292 => Some(31), 293 => Some(32), 294 => Some(33), 295 => Some(34), 296 => Some(35), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    /// C0 P0 W0 O0 F0 R0 D0 H0 E0 N0 G0 S0 C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2
    d: [Cell<[f64; 2]>; 36],
    x: Extra<[f64; 2]>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 36] = [Sym(265), Sym(266), Sym(269), Sym(272), Sym(275), Sym(278), Sym(281), Sym(282), Sym(285), Sym(288), Sym(291), Sym(294), Sym(165), Sym(267), Sym(270), Sym(273), Sym(276), Sym(279), Sym(171), Sym(283), Sym(286), Sym(289), Sym(292), Sym(295), Sym(167), Sym(268), Sym(271), Sym(274), Sym(277), Sym(280), Sym(173), Sym(284), Sym(287), Sym(290), Sym(293), Sym(296)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 265 => Some(0), 266 => Some(1), 269 => Some(2), 272 => Some(3), 275 => Some(4), 278 => Some(5), 281 => Some(6), 282 => Some(7), 285 => Some(8), 288 => Some(9), 291 => Some(10), 294 => Some(11), 165 => Some(12), 267 => Some(13), 270 => Some(14), 273 => Some(15), 276 => Some(16), 279 => Some(17), 171 => Some(18), 283 => Some(19), 286 => Some(20), 289 => Some(21), 292 => Some(22), 295 => Some(23), 167 => Some(24), 268 => Some(25), 271 => Some(26), 274 => Some(27), 277 => Some(28), 280 => Some(29), 173 => Some(30), 284 => Some(31), 287 => Some(32), 290 => Some(33), 293 => Some(34), 296 => Some(35), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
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
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S24 {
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
    en_: JC<Arr<R<S25>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S25 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S26 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S27 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S28 {
    /// a b
    d: [JC<Arr<f64>>; 2],
    x: Extra<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 2] = [Sym(99), Sym(100)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
    a_: JC<Arr<f64>>,
    f_: JC<Arr<f64>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { p_: Ld::ld(r), c_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: JC<Arr<f64>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S31 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: JC<Arr<f64>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S7>,
    g_DATA_3700: Arr<R<S2>>,
    g_MAPS_3705: Arr<R<S1>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_NZ_6278: Ta<f64>,
    g_TT_6280: Cell<f64>,
    g_DT_6281: Cell<f64>,
    g_FIRST_6282: Cell<bool>,
    g_ST_6283: JC<R<S6>>,
    g_G0_6284: JC<R<S10>>,
    g_PAL_6297: R<S20>,
    g_GR_6299: R<S21>,
    g_GN_6301: Arr<Sym>,
    g_LITE_6302: R<S22>,
    g_CA_6303: Arr<Sym>,
    g_CB_6304: Arr<Sym>,
    g_CP_6305: Arr<Sym>,
    g_CQ_6306: Arr<Sym>,
    g_CH_6307: Arr<Sym>,
    g_CW_6308: Arr<Sym>,
    g_CX_6309: Arr<Sym>,
    g_MS_6312: JC<R<S17>>,
    g_CLD_6319: Arr<R<S26>>,
    g_SHW_6322: Arr<f64>,
    g_LND_6325: JC<Ta<u8>>,
    g_FLD_6326: JC<Ta<f32>>,
    g_SLU_6327: JC<Ta<f32>>,
    g_RF_6335: [f64; 6],
    g_TREES_6339: Arr<R<S27>>,
    g_LC_6340: Arr<Arr<f64>>,
    g_SG_6343: Arr<[f64; 3]>,
    g_SH_6344: Arr<[f64; 2]>,
    g_LFC_6350: Arr<Arr<f64>>,
    g_LINE_6353: Ta<f32>,
    g_CLN_6354: Arr<f64>,
    g_MIST_6355: JC<Ta<f32>>,
    g_FERN_6356: JC<Ta<f32>>,
    g_GX_6357: Cell<i64>,
    g_LEAF_6368: Arr<Sym>,
    g_ROOM_6372: JC<R<S29>>,
    g_PROPS_6374: JC<R<S29>>,
    g_LT_6379: Cell<[f64; 3]>,
}
impl Core for W {
    const ID: &'static str = "kitchenwindow";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_NZ_6278: Ld::ld(r), g_TT_6280: Ld::ld(r), g_DT_6281: Ld::ld(r), g_FIRST_6282: Ld::ld(r), g_ST_6283: Ld::ld(r), g_G0_6284: Ld::ld(r), g_PAL_6297: Ld::ld(r), g_GR_6299: Ld::ld(r), g_GN_6301: Ld::ld(r), g_LITE_6302: Ld::ld(r), g_CA_6303: Ld::ld(r), g_CB_6304: Ld::ld(r), g_CP_6305: Ld::ld(r), g_CQ_6306: Ld::ld(r), g_CH_6307: Ld::ld(r), g_CW_6308: Ld::ld(r), g_CX_6309: Ld::ld(r), g_MS_6312: Ld::ld(r), g_CLD_6319: Ld::ld(r), g_SHW_6322: Ld::ld(r), g_LND_6325: Ld::ld(r), g_FLD_6326: Ld::ld(r), g_SLU_6327: Ld::ld(r), g_RF_6335: Ld::ld(r), g_TREES_6339: Ld::ld(r), g_LC_6340: Ld::ld(r), g_SG_6343: Ld::ld(r), g_SH_6344: Ld::ld(r), g_LFC_6350: Ld::ld(r), g_LINE_6353: Ld::ld(r), g_CLN_6354: Ld::ld(r), g_MIST_6355: Ld::ld(r), g_FERN_6356: Ld::ld(r), g_GX_6357: Ld::ld(r), g_LEAF_6368: Ld::ld(r), g_ROOM_6372: Ld::ld(r), g_PROPS_6374: Ld::ld(r), g_LT_6379: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_996(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_995(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
    }

    fn f_bit_593(&self, c_3772: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut q_3773: i64 = 0;
        let mut b_3774: i64 = 0;
        let mut r_3775: i64 = 0;
        q_3773 = P_3762.geti(c_3772);
        b_3774 = (i64f(m::floor(((rng_3759.get() as f64) / 2048.0))) * q_3773);
        if (code_3760.get() < (b_3774 as f64)) {
            rng_3759.set(b_3774);;
            P_3762.seti(c_3772, (q_3773 + (i32i((2048 - q_3773)) >> (4 & 31))));;
            r_3775 = 0;;
        } else {
            code_3760.set((code_3760.get() - (b_3774 as f64)));;
            rng_3759.set((rng_3759.get() - b_3774));;
            P_3762.seti(c_3772, (q_3773 - (i32i(q_3773) >> (4 & 31))));;
            r_3775 = 1;;
        }
        'l1: while (rng_3759.get() < 16777216) {
            rng_3759.set((rng_3759.get() * 256));;
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3775;
    }

    fn f_sym_594(&self, c_3776: i64, n_3777: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut m_3778: i64 = 0;
        let mut i_3779: i64 = 0;
        m_3778 = 1;
        i_3779 = 0;;
        'l1: while (i_3779 < n_3777) {
            m_3778 = (i32i(i32i(i32i(m_3778) << (1 & 31))) | i32i(self.f_bit_593((c_3776 + m_3778), &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761)));;
            i_3779 = i_3779 + 1;
        }
        return (m_3778 - i32i(i32i(1) << (n_3777 & 31)));
    }

    fn f_open_592(&self, n_3750: f64) -> R<S1> {
        let mut s_3751: Sym = Sym(0);
        let mut L_3752: NMap<f64> = <NMap<f64>>::u();
        let mut i_3753: i64 = 0;
        let mut x_3754: i64 = 0;
        let mut y_3755: i64 = 0;
        let mut B_3756: Arr<f64> = <Arr<f64>>::u();
        let mut v_3757: i64 = 0;
        let mut k_3758: i64 = 0;
        let rng_3759 = Cell::new(0);
        let code_3760 = Cell::new(f64::NAN);
        let at_3761 = Cell::new(0);
        let mut P_3762: Ta<u16> = <Ta<u16>>::u();
        let mut A_3763: Ta<u8> = <Ta<u8>>::u();
        let mut H_3764: Ta<u8> = <Ta<u8>>::u();
        let mut U_3765: Ta<u8> = <Ta<u8>>::u();
        let mut l_3766: i64 = 0;
        let mut u_3767: i64 = 0;
        let mut p_3768: i64 = 0;
        let mut a_3769: i64 = 0;
        let mut k_2_8348: i64 = 0;
        let mut k_3_8349: i64 = 0;
        let mut k_4_8350: i64 = 0;
        let mut i_2_8351: i64 = 0;
        let mut i_3_8352: i64 = 0;
        let mut i_4_8353: i64 = 0;
        let mut p_2_8358: i64 = 0;
        if self.g_MAPS_3705.getf(n_3750).some() {
            return self.g_MAPS_3705.getf(n_3750);
        }
        s_3751 = self.g_DATA_3700.atf(n_3750).b_.get();
        L_3752 = <NMap<f64>>::of();
        B_3756 = Arr::<f64>::of(vec![]);
        v_3757 = 0;
        k_3758 = 0;
        rng_3759.set(4294967295);
        code_3760.set(0.0);
        at_3761.set(1);
        P_3762 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3763 = Ta::<u8>::new(((148 * 40) as f64));
        H_3764 = Ta::<u8>::new(((148 * 40) as f64));
        U_3765 = Ta::<u8>::new(((148 * 40) as f64));
        i_3753 = 0;;
        'l1: while (i_3753 < 64) {
            L_3752.set((self.st.char_at(self.g_C64_3707, (i_3753 as f64)).0 as f64), (i_3753 as f64));;
            i_3753 = i_3753 + 1;
        }
        i_2_8351 = 0;;
        'l2: while (i_2_8351 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8351 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8351 = i_2_8351 + 1;
        }
        i_3_8352 = 0;;
        'l3: while (i_3_8352 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8352 = i_3_8352 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8353 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8353 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8353 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8353; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8353, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8353, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8348 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8353; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8348) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8349 = (H_3764.geti(i_4_8353) - p_3768);;
                    k_4_8350 = (if (k_3_8349 < (-1)) { 0 } else { (if (k_3_8349 < 0) { 1 } else { (if (k_3_8349 == 0) { 2 } else { (if (k_3_8349 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8358 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8353; let t6 = self.f_sym_594((4096 + (((p_2_8358 * 5) + k_4_8350) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S1 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_C_1(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
    }

    fn f_lin9_6(&self, v_332: f64) -> f64 {
        let mut v_332 = v_332;
        v_332 = (v_332 / 255.0);;
        return (if (v_332 <= 0.04045) { (v_332 / 12.92) } else { m::pow(((v_332 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_338: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_338 >= 0.0) && (v_338 <= 255.0)) && (v_338 == (i64f(m::floor(v_338)) as f64))) { l_g_LIN9_17.getf(v_338) } else { self.f_lin9_6(v_338) });
    }

    fn f_toLab_11(&self, c_342: &Arr<f64>) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_7202: Arr<f64> = <Arr<f64>>::u();
        c_2_7202 = self.f_C_1(&c_342);;
        r_343 = self.f_lin_9(c_2_7202.get(0));
        g_344 = self.f_lin_9(c_2_7202.get(1));
        b_345 = self.f_lin_9(c_2_7202.get(2));
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_353);
    }

    fn f_dlin_10(&self, v_339: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_340: i64 = 0;
        let mut i_341: i64 = 0;
        a_340 = 0;
        i_341 = 128;;
        'l1: while (i_341 >= 1) {
            if (v_339 >= l_g_DLI9_18.get(((a_340 + i_341) - 1))) {
                a_340 = (a_340 + i_341);;
            }
            i_341 = (i32i(i_341) >> (1 & 31));;
        }
        return a_340;
    }

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> Arr<f64> {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_7203: f64 = f64::NAN;
        let mut m_2_7204: f64 = f64::NAN;
        let mut s_2_7205: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7203 = ((l_350 * l_350) * l_350);;
        m_2_7204 = ((m_351 * m_351) * m_351);;
        s_2_7205 = ((s_352 * s_352) * s_352);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7203) - (3.3077115913 * m_2_7204)) + (0.2309699292 * s_2_7205))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7203) + (2.6097574011 * m_2_7204)) - (0.3413193965 * s_2_7205))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7203) - (0.7034186147 * m_2_7204)) + (1.707614701 * s_2_7205))) as f64)]);
    }

    fn f_mixLab_14(&self, a_354: &Arr<f64>, b_355: &Arr<f64>, t_356: f64) -> Arr<f64> {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(&a_354);
        B_358 = self.f_labOf_13(&b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<Arr<f64>> {
        let mut k_719: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut i_720: i64 = 0;
        let mut t_721: f64 = f64::NAN;
        k_719 = self.g_SKY_KEYS_85.clone();
        if (el_718 <= k_719.at(0).e_.get()) {
            return k_719.at(0).c_.get();
        }
        if (el_718 >= k_719.at((k_719.len() - 1)).e_.get()) {
            return k_719.at((k_719.len() - 1)).c_.get();
        }
        i_720 = 1;;
        'l1: while (i_720 < k_719.len()) {
            if (el_718 <= k_719.at(i_720).e_.get()) {
                t_721 = ((el_718 - k_719.at((i_720 - 1)).e_.get()) / (k_719.at(i_720).e_.get() - k_719.at((i_720 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_722: f64 = b0_;         return self.f_mixLab_14(&k_719.at((i_720 - 1)).c_.r().getf(n_722), &k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S11> = <R<S11>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(130));
        if (s_818.el_.get().is_nan()) {
            s_818.el_.set(T_819.el_.get());;
            s_818.bx_.set(T_819.bx_.get());;
            s_818.by_.set(T_819.by_.get());;
        }
        kk_823 = (1.0 - m::exp(((-dt_820) * 1.3)));
        {  let t4 = s_818.el_.get(); let t5 = (t4 + ((T_819.el_.get() - s_818.el_.get()) * kk_823)); s_818.el_.set(t5);  };
        {  let t6 = s_818.bx_.get(); let t7 = (t6 + ((T_819.bx_.get() - s_818.bx_.get()) * kk_823)); s_818.bx_.set(t7);  };
        {  let t8 = s_818.by_.get(); let t9 = (t8 + ((T_819.by_.get() - s_818.by_.get()) * kk_823)); s_818.by_.set(t9);  };
        {  let t10 = s_818.wind_.get(); let t11 = (t10 + ((o_817.wind_.get() - s_818.wind_.get()) * (1.0 - m::exp(((-dt_820) * 0.8))))); s_818.wind_.set(t11);  };
        wf_824 = (s_818.wind_.get() / 40.0);
        {  let t12 = s_818.dr_.get(); let t13 = (t12 + (dt_820 * (0.9 + (s_818.wind_.get() * 0.35)))); s_818.dr_.set(t13);  };
        {  let t14 = s_818.sw_.get(); let t15 = (t14 + (dt_820 * (0.7 + (wf_824 * 3.0)))); s_818.sw_.set(t15);  };
        if (storm_822 && (self.rng.next() < (dt_820 * 0.45))) {
            s_818.fl_.set(1.0);;
            s_818.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_818.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_818.fl_.set(m::max(0.0, (s_818.fl_.get() - (dt_820 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(132)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_grid_642(&self, n_4334: i64, fn_4335: u16) -> Arr<R<S14>> {
        let mut a_4336: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_4337: i64 = 0;
        a_4336 = Arr::<R<S14>>::of(vec![]);
        i_4337 = 0;
        'l1: while (i_4337 < n_4334) {
            let _ = a_4336.clone().push(self.call1(fn_4335, (i_4337 as f64)));
            i_4337 = i_4337 + 1;
        }
        return a_4336.clone();
    }

    fn f_newState_983(&self) -> R<S6> {
        return { let t0: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t1: Arr<R<S14>> = self.f_grid_642(7, 984); let t2: Arr<R<S14>> = self.f_grid_642(90, 985); let t3: Arr<R<S14>> = self.f_grid_642(26, 986); let t4: Arr<R<S14>> = self.f_grid_642(4, 987); let t5: R<S15> = R::new(S15 { on_: Cell::new(1.0), x_: Cell::new((84.0 + 1e-9)), d_: Cell::new(-1.0), v_: Cell::new((9.0 + 1e-9)), w_: Cell::new(1e-9) }); let t6: Ta<f32> = Ta::<f32>::new(132.0); let t7: f64 = 60.0; let t8: f64 = 1e-9; let t9: f64 = 1e-9; let t10: f64 = 1.2; let t11: f64 = 1e-9; let t12: f64 = 1e-9; let t13: f64 = 0.3; let t14: f64 = 0.0; let t15: Sym = Sym(0); let t16: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 68.0; R::new(S6 { q_: JC::new(t0), cl_: JC::new(t1), pr_: JC::new(t2), hh_: JC::new(t3), sh_: JC::new(t4), tr_: JC::new(t5), trk_: JC::new(t6), age_: Cell::new(t7), tw_: Cell::new(t8), dr_: Cell::new(t9), sd_: Cell::new(t10), swp_: Cell::new(t11), wv_: Cell::new(t12), rot_: Cell::new(t13), bow_: Cell::new(t14), pg_: Cell::new(t15), L_: JC::new(t16), dt_: Cell::new(t17), dump_: Cell::new(t18), gx_: Cell::new(t19), sfr_: JC::new(<R<S16>>::u()) }) };
    }

    fn f_hsh_900_0(&self, n_6403: f64) -> f64 {
        let mut s_6404: f64 = f64::NAN;
        s_6404 = (m::sin(((n_6403 * 127.1) + 3.7)) * 43758.5453);
        return (s_6404 - (i64f(m::floor(s_6404)) as f64));
    }

    fn f_clamp_2_1(&self, v_321: i64, a_322: i64, b_323: i64) -> i64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_hand2_910(&self, R_6453: &Arr<Sym>) -> R<S18> {
        let mut h_6454: i64 = 0;
        let mut w_6455: i64 = 0;
        let mut i_6456: i64 = 0;
        let mut A_6457: Ta<u8> = <Ta<u8>>::u();
        let mut D_6458: Ta<u8> = <Ta<u8>>::u();
        let mut x_6459: i64 = 0;
        let mut y_6460: i64 = 0;
        h_6454 = R_6453.len();
        w_6455 = 0;
        i_6456 = 0;;
        'l1: while (i_6456 < h_6454) {
            w_6455 = w_6455.max(self.st.len(R_6453.get(i_6456)));;
            i_6456 = i_6456 + 1;
        }
        A_6457 = Ta::<u8>::new(((w_6455 * h_6454) as f64));;
        D_6458 = Ta::<u8>::new(((w_6455 * h_6454) as f64));;
        y_6460 = 0;;
        'l2: while (y_6460 < h_6454) {
            x_6459 = 0;;
            'l3: while (x_6459 < w_6455) {
                A_6457.set(((y_6460 * w_6455) + x_6459), { let t0 = self.st.to_num(self.st.char_at(R_6453.get(y_6460), (x_6459 as f64))); if tr(t0) { t0 } else { 0.0 } });;
                { let t1 = ((y_6460 * w_6455) + x_6459); let t2 = self.f_clamp_2_1(i64f(m::round((((236.0 - (m::abs(((y_6460 as f64) - ((h_6454 as f64) / 2.0))) * 9.0)) - (m::abs(((x_6459 as f64) - ((w_6455 as f64) / 2.0))) * 5.0)) - (self.f_hsh_900_0((((x_6459 as f64) * 3.7) + ((y_6460 as f64) * 9.1))) * 24.0)))), 1, 255); D_6458.seti(t1, t2); };
                x_6459 = x_6459 + 1;
            }
            y_6460 = y_6460 + 1;
        }
        return R::new(S18 { w_: Cell::new((w_6455 as f64)), h_: Cell::new((h_6454 as f64)), a_: JC::new(A_6457.clone()), d_: JC::new(D_6458.clone()) });
    }

    fn f_nz_906(&self, x_6440: f64, y_6441: f64) -> f64 {
        let l_g_NZ_6278 = self.g_NZ_6278.sl();
        let mut a_6442: i64 = 0;
        let mut b_6443: i64 = 0;
        let mut u_6444: f64 = f64::NAN;
        let mut v_6445: f64 = f64::NAN;
        let mut p_6446: i64 = 0;
        let mut q_6447: i64 = 0;
        let mut b_2_9545: i64 = 0;
        let mut u_2_9546: f64 = f64::NAN;
        let mut v_2_9547: f64 = f64::NAN;
        a_6442 = i64f(m::floor(x_6440));
        b_6443 = i64f(m::floor(y_6441));
        u_6444 = (x_6440 - (a_6442 as f64));
        v_6445 = (y_6441 - (b_6443 as f64));
        u_2_9546 = ((u_6444 * u_6444) * (3.0 - (2.0 * u_6444)));;
        v_2_9547 = ((v_6445 * v_6445) * (3.0 - (2.0 * v_6445)));;
        a_6442 = (i32i(a_6442) & i32i(63));;
        b_6443 = (i32i(b_6443) & i32i(63));;
        p_6446 = (b_6443 * 64);;
        q_6447 = ((i32i((b_6443 + 1)) & i32i(63)) * 64);;
        b_2_9545 = (i32i((a_6442 + 1)) & i32i(63));;
        return ((((l_g_NZ_6278.get((p_6446 + a_6442)) * (1.0 - u_2_9546)) + (l_g_NZ_6278.get((p_6446 + b_2_9545)) * u_2_9546)) * (1.0 - v_2_9547)) + (((l_g_NZ_6278.get((q_6447 + a_6442)) * (1.0 - u_2_9546)) + (l_g_NZ_6278.get((q_6447 + b_2_9545)) * u_2_9546)) * v_2_9547));
    }

    fn f_crownMap_911(&self, w_6461: i64, h_6462: i64, sd_6463: i64) -> R<S18> {
        let mut A_6464: Ta<u8> = <Ta<u8>>::u();
        let mut x_6465: i64 = 0;
        let mut y_6466: i64 = 0;
        let mut u_6467: f64 = f64::NAN;
        let mut v_6468: f64 = f64::NAN;
        let mut d_6469: f64 = f64::NAN;
        let mut t_6470: i64 = 0;
        let mut n_6471: f64 = f64::NAN;
        let mut x_2_9549: i64 = 0;
        let mut y_3_9552: i64 = 0;
        let mut v_2_9554: f64 = f64::NAN;
        let mut n_3_9558: i64 = 0;
        A_6464 = Ta::<u8>::new(((w_6461 * h_6462) as f64));
        x_6465 = 0;;
        'l1: while (x_6465 < w_6461) {
            t_6470 = (-1);;
            y_6466 = 0;;
            'l2: while (y_6466 < h_6462) {
                'c2: {
                    u_6467 = (((((x_6465 as f64) + 0.5) / (w_6461 as f64)) * 2.0) - 1.0);;
                    v_6468 = (((((y_6466 as f64) + 0.5) / (h_6462 as f64)) * 2.0) - 1.0);;
                    d_6469 = (((1.0 - ((u_6467 * u_6467) * 0.95)) - (if (v_6468 > 0.0) { ((((v_6468 * v_6468) * v_6468) * v_6468) * 0.9) } else { ((v_6468 * v_6468) * 0.95) })) + ((self.f_nz_906((((x_6465 as f64) / 2.3) + (sd_6463 as f64)), (((y_6466 as f64) / 1.9) + ((sd_6463 * 3) as f64))) - 0.5) * 0.85));;
                    if (d_6469 <= 0.06) {
                        break 'c2;
                    }
                    if (t_6470 < 0) {
                        t_6470 = y_6466;;
                    }
                    n_6471 = self.f_nz_906((((x_6465 as f64) / 2.0) + ((sd_6463 * 5) as f64)), (((y_6466 as f64) / 1.6) + 9.0));;
                    v_2_9554 = ((((((y_6466 - t_6470) as f64) / (h_6462 as f64)) * 1.5) - (u_6467 * 0.28)) + ((n_6471 - 0.5) * 0.9));;
                    A_6464.seti(((y_6466 * w_6461) + x_6465), (if (v_2_9554 < 0.2) { 1 } else { (if (v_2_9554 < 0.62) { 2 } else { 3 }) }));;
                }
                y_6466 = y_6466 + 1;
            }
            x_6465 = x_6465 + 1;
        }
        n_3_9558 = 0;;
        'l3: while ((n_3_9558 as f64) < (((w_6461 * h_6462) as f64) / 34.0)) {
            x_2_9549 = (1 + i64f(m::floor((self.f_hsh_900_0(((sd_6463 as f64) + ((n_3_9558 as f64) * 3.3))) * ((w_6461 - 2) as f64)))));;
            y_3_9552 = (2 + i64f(m::floor((self.f_hsh_900_0(((sd_6463 as f64) + ((n_3_9558 as f64) * 7.1))) * ((h_6462 - 3) as f64)))));;
            if ((A_6464.geti(((y_3_9552 * w_6461) + x_2_9549)) != 0) && (A_6464.geti((((y_3_9552 * w_6461) + x_2_9549) - 1)) != 0)) {
                A_6464.seti(((y_3_9552 * w_6461) + x_2_9549), 4);;
            }
            n_3_9558 = n_3_9558 + 1;
        }
        return R::new(S18 { w_: Cell::new((w_6461 as f64)), h_: Cell::new((h_6462 as f64)), a_: JC::new(A_6464.clone()), d_: JC::new(<Ta<u8>>::u()) });
    }

    fn f_p_913(&self, x_6478: i64, s_6479: i64, y_6480: i64) -> f64 {
        let mut u_6481: f64 = f64::NAN;
        u_6481 = ((x_6478 as f64) / 160.0);
        return self.f_nz_906((((s_6479 as f64) + (6.0 * m::cos((u_6481 * 6.283185307179586)))) + (y_6480 as f64)), (((s_6479 * 2) as f64) + (6.0 * m::sin((u_6481 * 6.283185307179586)))));
    }

    fn f_masses_912(&self) -> R<S17> {
        let mut A_6472: Ta<u8> = <Ta<u8>>::u();
        let mut x_6473: i64 = 0;
        let mut y_6474: i64 = 0;
        let mut n_6475: f64 = f64::NAN;
        let mut D_6476: f64 = f64::NAN;
        if self.g_MS_6312.get().some() {
            return self.g_MS_6312.get();
        }
        A_6472 = Ta::<u8>::new(((160 * 24) as f64));
        self.g_MS_6312.set({ let t0: R<S18> = self.f_hand2_910(&self.g_CA_6303); let t1: R<S18> = self.f_hand2_910(&self.g_CB_6304); let t2: R<S18> = self.f_hand2_910(&self.g_CP_6305); let t3: R<S18> = self.f_hand2_910(&self.g_CQ_6306); let t4: R<S18> = self.f_hand2_910(&self.g_CH_6307); let t5: R<S18> = self.f_hand2_910(&self.g_CW_6308); let t6: R<S18> = self.f_hand2_910(&self.g_CX_6309); let t7: R<S18> = self.f_crownMap_911(19, 15, 3); let t8: R<S18> = self.f_crownMap_911(13, 10, 27); let t9: R<S18> = self.f_crownMap_911(9, 7, 45); let t10: R<S18> = self.f_crownMap_911(15, 12, 11); R::new(S17 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8), JC::new(t9), JC::new(t10), JC::new(<R<S18>>::u())], x: Default::default() }) });;
        x_6473 = 0;;
        'l1: while (x_6473 < 160) {
            n_6475 = ((8.0 + (9.0 * self.f_p_913(x_6473, 9, 0))) + (3.0 * self.f_nz_906(((x_6473 as f64) / 4.0), 40.5)));;
            y_6474 = 0;;
            'l2: while (((y_6474 as f64) < n_6475) && (y_6474 < 24)) {
                D_6476 = (((self.f_nz_906((((x_6473 as f64) / 160.0) * 9.999), (((y_6474 as f64) / 4.6) + 3.0)) * 0.8) + (self.f_nz_906(((x_6473 as f64) / 6.0), (((y_6474 as f64) / 2.4) + 20.0)) * 0.2)) + (if ((n_6475 - (y_6474 as f64)) < 2.4) { 0.14 } else { 0.0 }));;
                A_6472.seti(((y_6474 * 160) + x_6473), (if (D_6476 < 0.38) { 1 } else { (if (D_6476 < 0.5) { 2 } else { (if (D_6476 < 0.64) { 3 } else { 4 }) }) }));;
                y_6474 = y_6474 + 1;
            }
            x_6473 = x_6473 + 1;
        }
        self.g_MS_6312.r().d[11].set(R::new(S18 { w_: Cell::new(160.0), h_: Cell::new(24.0), a_: JC::new(A_6472.clone()), d_: JC::new(<Ta<u8>>::u()) }));;
        return self.g_MS_6312.get();
    }

    fn f_at_925(&self, x_6567: f64, y_6568: f64, v_6569: i64) {
        let mut x_2_9613: i64 = 0;
        let mut y_2_9614: i64 = 0;
        x_2_9613 = i64f(m::round(x_6567));;
        y_2_9614 = i64f(m::round(y_6568));;
        if ((((y_2_9614 >= 15) && (y_2_9614 < (15 + 22))) && (x_2_9613 >= 0)) && (x_2_9613 < 128)) {
            self.g_LND_6325.r().seti((((y_2_9614 - 15) * 128) + x_2_9613), v_6569);;
        }
    }

    fn f_lerp_3_0(&self, a_324: f64, b_325: f64, t_326: f64) -> f64 {
        return (a_324 + ((b_325 - a_324) * t_326));
    }

    fn f_road_923_0(&self, x_6555: i64) -> f64 {
        return (30.2 + (0.7 * m::sin((((x_6555 as f64) * 0.05) + 1.0))));
    }

    fn f_land0_924(&self) {
        let mut x_6556: i64 = 0;
        let mut y_6557: i64 = 0;
        let mut e_6558: i64 = 0;
        let mut v_6559: i64 = 0;
        let mut hf_6560: i64 = 0;
        let mut hm_6561: i64 = 0;
        let mut q_6562: f64 = f64::NAN;
        let mut i_6563: i64 = 0;
        let mut P_6564: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut k_6565: i64 = 0;
        let mut x_2_9596: f64 = f64::NAN;
        let mut x_3_9597: i64 = 0;
        let mut x_4_9598: i64 = 0;
        let mut hf_3_9600: f64 = f64::NAN;
        let mut y_3_9603: f64 = f64::NAN;
        let mut y_4_9604: f64 = f64::NAN;
        let mut y_5_9605: i64 = 0;
        let mut v_3_9607: f64 = f64::NAN;
        let mut v_4_9608: i64 = 0;
        let mut q_3_9611: i64 = 0;
        self.g_LND_6325.set(Ta::<u8>::new(((128 * 22) as f64)));;
        self.g_FLD_6326.set(Ta::<f32>::new(((128 * 22) as f64)));;
        self.g_SLU_6327.set(Ta::<f32>::new(((128 * 22) as f64)));;
        x_6556 = 0;;
        'l1: while (x_6556 < 128) {
            hf_6560 = i64f(m::round(((((22.5 - (5.0 * m::exp((-(m::sq((((x_6556 - 95) as f64) / 13.0))))))) - (1.6 * m::exp((-(m::sq((((x_6556 - 18) as f64) / 10.0))))))) - (2.0 * m::exp((-(m::sq((((x_6556 - 60) as f64) / 9.0))))))) + (0.5 * m::sin(((x_6556 as f64) * 0.3))))));;
            hm_6561 = i64f(m::round((((25.0 - (1.6 * m::exp((-(m::sq((((x_6556 - 90) as f64) / 20.0))))))) - (1.0 * m::exp((-(m::sq((((x_6556 - 14) as f64) / 18.0))))))) + (0.4 * m::sin(((x_6556 as f64) * 0.19))))));;
            y_6557 = 15;;
            'l2: while (y_6557 < (15 + 22)) {
                'c2: {
                    if (y_6557 < hf_6560) {
                        break 'c2;
                    }
                    v_6559 = (if (y_6557 == hf_6560) { 3 } else { (if (y_6557 < hm_6561) { (if ((m::sin((((x_6556 as f64) * 0.33) + ((y_6557 as f64) * 0.9))) > 0.35) && (y_6557 > (hf_6560 + 1))) { 2 } else { 1 }) } else { (if (y_6557 == hm_6561) { 11 } else { 4 }) }) });;
                    if (y_6557 > hm_6561) {
                        if (x_6556 > 63) {
                            v_6559 = (if (((x_6556 + (y_6557 * 2)) % 5) == 0) { 7 } else { 6 });;
                        } else {
                            v_6559 = (if (((x_6556 as f64) + ((y_6557 as f64) * 1.5)) < 62.0) { 4 } else { 5 });;
                        }
                        if ((x_6556 > 63) && ((x_6556 as f64) < 64.5)) {
                            v_6559 = 11;;
                        }
                    }
                    if (y_6557 >= 28) {
                        v_6559 = (if ((m::sin((((x_6556 as f64) * 0.16) + ((y_6557 as f64) * 0.6))) + m::sin((((x_6556 as f64) * 0.07) - ((y_6557 as f64) * 0.5)))) > 0.7) { 9 } else { 8 });;
                    }
                    if (y_6557 == 28) {
                        v_6559 = 11;;
                    }
                    if ((y_6557 > 32) && (m::sin(((((x_6556 - 66) as f64) * 0.2) + (((y_6557 - 33) as f64) * 0.35))) > 0.72)) {
                        v_6559 = 12;;
                    }
                    self.f_at_925((x_6556 as f64), (y_6557 as f64), v_6559);
                }
                y_6557 = y_6557 + 1;
            }
            x_6556 = x_6556 + 1;
        }
        P_6564 = Arr::<[f64; 3]>::of(vec![[80.0, 20.5, 1.0], [74.0, 22.0, 1.0], [70.0, 23.4, 1.0], [76.0, 25.0, 1.4], [71.0, 26.8, 1.8], [61.0, 28.4, 2.2], [57.0, 30.0, 3.0], [60.0, 31.6, 4.0], [66.0, 33.0, 5.0], [61.0, 34.8, 7.0], [50.0, 37.0, 10.0]]);;
        i_6563 = 0;;
        'l3: while (i_6563 < (P_6564.len() - 1)) {
            k_6565 = 0;;
            'l4: while (k_6565 <= 12) {
                q_6562 = ((k_6565 as f64) / 12.0);;
                hf_3_9600 = self.f_lerp_3_0(P_6564.at(i_6563)[2], P_6564.at((i_6563 + 1))[2], q_6562);;
                x_2_9596 = self.f_lerp_3_0(P_6564.at(i_6563)[0], P_6564.at((i_6563 + 1))[0], q_6562);;
                y_3_9603 = self.f_lerp_3_0(P_6564.at(i_6563)[1], P_6564.at((i_6563 + 1))[1], q_6562);;
                v_3_9607 = ((-hf_3_9600) / 2.0);;
                'l5: while (v_3_9607 <= (hf_3_9600 / 2.0)) {
                    self.f_at_925((x_2_9596 + v_3_9607), y_3_9603, 10);
                    v_3_9607 = (v_3_9607 + 0.5);;
                }
                k_6565 = k_6565 + 1;
            }
            i_6563 = i_6563 + 1;
        }
        x_3_9597 = 0;;
        'l6: while (x_3_9597 < 128) {
            y_4_9604 = self.f_road_923_0(x_3_9597);;
            self.f_at_925((x_3_9597 as f64), y_4_9604, 10);
            self.f_at_925((x_3_9597 as f64), (y_4_9604 + 1.0), 10);
            x_3_9597 = x_3_9597 + 1;
        }
        y_5_9605 = 0;;
        'l7: while (y_5_9605 < 22) {
            x_4_9598 = 0;;
            'l8: while (x_4_9598 < 128) {
                e_6558 = ((y_5_9605 * 128) + x_4_9598);;
                v_4_9608 = self.g_LND_6325.r().geti(e_6558);;
                q_3_9611 = (y_5_9605 + 15);;
                { let t0 = self.g_FLD_6326.get(); let t1 = e_6558; let t2 = (if (v_4_9608 == 10) { (0.05 + (((0.6 * self.f_nz_906((((x_4_9598 as f64) / 4.0) + 7.0), ((q_3_9611 as f64) / 1.3))) * self.f_nz_906(((x_4_9598 as f64) / 9.0), (((q_3_9611 as f64) / 3.0) + 4.0))) * 1.5)) } else { (if (q_3_9611 > 29) { ((0.4 + (0.65 * self.f_nz_906((((x_4_9598 as f64) / 6.0) + 30.0), (((q_3_9611 as f64) / 1.4) + 2.0)))) - (((q_3_9611 - 30) as f64) * 0.03)) } else { 9.0 }) }); t0.set(t1, t2); };
                if (q_3_9611 < 27) {
                    self.g_FLD_6326.r().seti(e_6558, 9);;
                }
                { let t3 = self.g_SLU_6327.get(); let t4 = e_6558; let t5 = self.f_nz_906((((x_4_9598 as f64) / 3.4) + 11.0), (((q_3_9611 as f64) / 1.2) + 6.0)); t3.set(t4, t5); };
                x_4_9598 = x_4_9598 + 1;
            }
            y_5_9605 = y_5_9605 + 1;
        }
    }

    fn f_inGlass_943(&self, x_6765: i64, y_6766: i64) -> bool {
        return (((y_6766 > 3) && (y_6766 < 36)) && (((x_6765 > 9) && (x_6765 < 63)) || ((x_6765 > self.g_GX_6357.get()) && (x_6765 < 100))));
    }

    fn f_put_945(&self, x_6774: f64, y_6775: f64, o_6776: f64) {
        let mut e_6777: i64 = 0;
        let mut x_2_9701: i64 = 0;
        let mut y_2_9702: i64 = 0;
        x_2_9701 = i64f(m::round(x_6774));;
        y_2_9702 = i64f(m::round(y_6775));;
        if !self.f_inGlass_943(x_2_9701, y_2_9702) {
            return;
        }
        e_6777 = ((y_2_9702 * 128) + x_2_9701);
        if (!tr(self.g_FERN_6356.r().get(e_6777)) || (o_6776 < self.g_FERN_6356.r().get(e_6777))) {
            self.g_FERN_6356.r().set(e_6777, o_6776);;
        }
    }

    fn f_frond_946(&self, x_6778: f64, y_6779: f64, a_6780: f64, n_6781: f64, o0_6782: f64, bend_6783: f64) {
        let mut a_6780 = a_6780;
        let mut j_6784: i64 = 0;
        let mut k_6785: i64 = 0;
        let mut m_6786: f64 = f64::NAN;
        let mut s_6787: i64 = 0;
        let mut X_6788: f64 = f64::NAN;
        let mut Y_6789: f64 = f64::NAN;
        let mut o_6790: f64 = f64::NAN;
        X_6788 = x_6778;
        Y_6789 = y_6779;
        j_6784 = 0;;
        'l1: while ((j_6784 as f64) < n_6781) {
            a_6780 = (a_6780 + bend_6783);;
            X_6788 = (X_6788 + m::cos(a_6780));;
            Y_6789 = (Y_6789 + m::sin(a_6780));;
            o_6790 = (o0_6782 + ((0.62 * (j_6784 as f64)) / 22.0));;
            self.f_put_945(X_6788, Y_6789, o_6790);
            if ((j_6784 % 4) == 2) {
                m_6786 = m::min(6.0, (((n_6781 - (j_6784 as f64)) * 0.45) + 1.0));;
                s_6787 = (if ((i32i((i32i(j_6784) >> (2 & 31))) & i32i(1)) != 0) { 1 } else { (-1) });;
                k_6785 = 1;;
                'l2: while ((k_6785 as f64) < m_6786) {
                    self.f_put_945((X_6788 + (m::cos((a_6780 + ((s_6787 as f64) * 0.75))) * (k_6785 as f64))), (Y_6789 + (m::sin((a_6780 + ((s_6787 as f64) * 0.75))) * (k_6785 as f64))), ((o_6790 + ((k_6785 as f64) * 0.03)) + 0.02));
                    if ((k_6785 as f64) < (m_6786 - 2.0)) {
                        self.f_put_945((X_6788 + (m::cos((a_6780 - ((s_6787 as f64) * 0.75))) * (k_6785 as f64))), (Y_6789 + (m::sin((a_6780 - ((s_6787 as f64) * 0.75))) * (k_6785 as f64))), ((o_6790 + ((k_6785 as f64) * 0.03)) + 0.05));
                    }
                    k_6785 = k_6785 + 1;
                }
            }
            j_6784 = j_6784 + 1;
        }
    }

    fn f_glass0_944(&self) {
        let mut x_6767: i64 = 0;
        let mut y_6768: i64 = 0;
        let mut q_6769: i64 = 0;
        let mut i_6770: i64 = 0;
        let mut Fz_6771: Arr<[f64; 6]> = <Arr<[f64; 6]>>::u();
        let mut q_3_9700: [f64; 6] = <[f64; 6]>::u();
        self.g_MIST_6355.set(Ta::<f32>::new(((128 * 38) as f64)));;
        self.g_FERN_6356.set(Ta::<f32>::new(((128 * 38) as f64)));;
        self.g_GX_6357.set(68);;
        y_6768 = 0;;
        'l1: while (y_6768 < 38) {
            x_6767 = 9;;
            'l2: while (x_6767 < 101) {
                q_6769 = (if (x_6767 < 66) { (x_6767 - 9).min((63 - x_6767)) } else { (x_6767 - 68).min((100 - x_6767)) });;
                { let t0 = self.g_MIST_6355.get(); let t1 = ((y_6768 * 128) + x_6767); let t2 = (((((self.f_clamp_2_0((((y_6768 - 15) as f64) / 20.0), 0, 1) * 0.75) + (self.f_clamp_2_0((1.0 - ((q_6769 as f64) / 9.0)), 0, 1) * 0.35)) + (self.f_clamp_2_0((((7 - y_6768) as f64) / 7.0), 0, 1) * 0.15)) + ((self.f_nz_906((((x_6767 as f64) / 6.0) + 2.0), (((y_6768 as f64) / 4.0) + 9.0)) - 0.5) * 0.6)) + (((x_6767 - 60) as f64) / 260.0)); t0.set(t1, t2); };
                x_6767 = x_6767 + 1;
            }
            y_6768 = y_6768 + 1;
        }
        Fz_6771 = Arr::<[f64; 6]>::of(vec![[63.0, 2.0, 2.45, 22.0, 0.02, (-0.035)], [63.0, 15.0, 2.75, 14.0, 0.16, 0.05], [48.0, 2.0, 1.9, 9.0, 0.34, 0.05], [9.0, 2.0, 0.6, 14.0, 0.12, 0.05], [9.0, 17.0, 0.45, 9.0, 0.3, (-0.06)], [63.0, 36.0, 3.75, 13.0, 0.3, 0.04], [100.0, 2.0, 2.35, 17.0, 0.05, (-0.04)], [100.0, 20.0, 2.75, 12.0, 0.22, 0.05], [68.0, 36.0, 5.6, 9.0, 0.34, 0.06]]);;
        i_6770 = 0;;
        'l3: while (i_6770 < Fz_6771.len()) {
            q_3_9700 = Fz_6771.get(i_6770);;
            self.f_frond_946(q_3_9700[0], q_3_9700[1], q_3_9700[2], q_3_9700[3], q_3_9700[4], q_3_9700[5]);
            i_6770 = i_6770 + 1;
        }
    }

    fn f_es_988_0(&self, id_7103: Sym, v_7104: f64, r_7105: f64) -> f64 {
        let mut z_7106: Arr<f64> = <Arr<f64>>::u();
        let mut f_7107: f64 = f64::NAN;
        z_7106 = self.g_ST_6283.r().q_.r().get((id_7103.0 as f64));
        if !z_7106.clone().some() {
            z_7106 = { let t0 = (self.g_ST_6283.r().q_.get()); let t1 = id_7103; let t2 = Arr::<f64>::of(vec![(v_7104 + 1e-9), (v_7104 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7107 = (1.0 - m::exp(((-self.g_DT_6281.get()) * { let t3 = r_7105; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7106.get(0); let t5 = (t4 + ((v_7104 - z_7106.get(0)) * f_7107)); z_7106.set(0, t5);  };
        {  let t6 = z_7106.get(1); let t7 = (t6 + ((z_7106.get(0) - z_7106.get(1)) * f_7107)); z_7106.set(1, t7);  };
        return z_7106.get(1);
    }

    fn f_pc_991(&self, j_7129: i64, Lg_7121: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7121.at(1).get((j_7129 * 3)), Lg_7121.at(1).get(((j_7129 * 3) + 1)), Lg_7121.at(1).get(((j_7129 * 3) + 2))]);
    }

    fn f_es_988_1(&self, id_7103: Sym, v_7104: i64, r_7105: f64) -> f64 {
        let mut z_7106: Arr<f64> = <Arr<f64>>::u();
        let mut f_7107: f64 = f64::NAN;
        z_7106 = self.g_ST_6283.r().q_.r().get((id_7103.0 as f64));
        if !z_7106.clone().some() {
            z_7106 = { let t0 = (self.g_ST_6283.r().q_.get()); let t1 = id_7103; let t2 = Arr::<f64>::of(vec![((v_7104 as f64) + 1e-9), ((v_7104 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7107 = (1.0 - m::exp(((-self.g_DT_6281.get()) * { let t3 = r_7105; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7106.get(0); let t5 = (t4 + (((v_7104 as f64) - z_7106.get(0)) * f_7107)); z_7106.set(0, t5);  };
        {  let t6 = z_7106.get(1); let t7 = (t6 + ((z_7106.get(0) - z_7106.get(1)) * f_7107)); z_7106.set(1, t7);  };
        return z_7106.get(1);
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_mix_4(&self, a_327: &Arr<f64>, b_328: &Arr<f64>, t_329: f64) -> Arr<f64> {
        let mut a_2_7198: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7199: Arr<f64> = <Arr<f64>>::u();
        a_2_7198 = self.f_C_1(&a_327);;
        b_2_7199 = self.f_C_1(&b_328);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7198.get(0) + ((b_2_7199.get(0) - a_2_7198.get(0)) * t_329)))) as f64), (i64f(m::round((a_2_7198.get(1) + ((b_2_7199.get(1) - a_2_7198.get(1)) * t_329)))) as f64), (i64f(m::round((a_2_7198.get(2) + ((b_2_7199.get(2) - a_2_7198.get(2)) * t_329)))) as f64)]);
    }

    fn f_smooth01_150(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_hsh_900_1(&self, n_6403: i64) -> f64 {
        let mut s_6404: f64 = f64::NAN;
        s_6404 = (m::sin((((n_6403 as f64) * 127.1) + 3.7)) * 43758.5453);
        return (s_6404 - (i64f(m::floor(s_6404)) as f64));
    }

    fn f_gust_989(&self, z_7108: f64) -> f64 {
        let mut n_7109: i64 = 0;
        let mut p_7110: f64 = f64::NAN;
        n_7109 = i64f(m::floor((z_7108 / 6.5)));
        p_7110 = ((z_7108 / 6.5) - (n_7109 as f64));
        return ((self.f_smooth01_150(p_7110, 0.08, 0.32) * (1.0 - self.f_smooth01_150(p_7110, 0.45, 0.92))) * (0.75 + (0.25 * self.f_hsh_900_1(n_7109))));
    }

    fn f_boil_972(&self, t_7012: f64) -> f64 {
        let mut p_7013: f64 = f64::NAN;
        p_7013 = ((t_7012 + 10.0) % 24.0);
        return (if (p_7013 < 0.0) { 0.0 } else { (self.f_smooth01_150(p_7013, 8.0, 14.0) * (1.0 - self.f_smooth01_150(p_7013, 20.0, 23.0))) });
    }

    fn f_pulse_915(&self, v_6494: f64) -> f64 {
        return (if (v_6494 < 0.0) { 0.0 } else { (if (v_6494 < 0.2) { (v_6494 / 0.2) } else { m::exp(((-(v_6494 - 0.2)) * 2.4)) }) });
    }

    fn f_idn_589(&self, s_3736: Sym) -> f64 {
        let mut i_3737: i64 = 0;
        let mut h_3738: f64 = f64::NAN;
        h_3738 = 7.0;
        i_3737 = 0;;
        'l1: while (i_3737 < self.st.len(s_3736)) {
            h_3738 = (((h_3738 * 31.0) + self.st.code_at(s_3736, (i_3737 as f64))) % 9973.0);;
            i_3737 = i_3737 + 1;
        }
        return h_3738;
    }

    fn f_make_595(&self, c_3780: &R<S23>) -> R<S16> {
        let mut f_3781: R<S16> = <R<S16>>::u();
        f_3781 = R::new(S16 { m_: JC::new(<R<S24>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(150)) { 1.0 } else { (if (c_3780.size_.get() == Sym(148)) { 0.66 } else { (if (c_3780.size_.get() == Sym(151)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_hs_588_0(&self, a_3733: f64, b_3734: i64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + ((b_3734 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_deal_597(&self, b_3794: i64, K_3786: i64, id_3782: f64) -> Arr<f64> {
        let mut i_3795: i64 = 0;
        let mut j_3796: i64 = 0;
        let mut v_3797: f64 = f64::NAN;
        let mut o_3798: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8361: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8361 = (K_3786 - 1);;
        'l2: while (i_2_8361 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8361) * ((i_2_8361 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8361);;
            o_3798.set(i_2_8361, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8361 = i_2_8361 - 1;
        }
        return o_3798.clone();
    }

    fn f_hs_588_1(&self, a_3733: f64, b_3734: f64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + (b_3734 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_pick_596(&self, id_3782: f64, n_3783: f64, only_3784: Sym) -> f64 {
        let mut L_3785: Sym = Sym(0);
        let mut K_3786: i64 = 0;
        let mut b_3787: i64 = 0;
        let mut i_3788: i64 = 0;
        let mut o_3789: Arr<f64> = <Arr<f64>>::u();
        let mut p_3790: f64 = f64::NAN;
        let mut v_3791: Sym = Sym(0);
        let mut V_3792: Arr<f64> = <Arr<f64>>::u();
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(152) } };
        K_3786 = self.st.len(L_3785);
        b_3787 = i64f(m::floor((n_3783 / (K_3786 as f64))));
        V_3792 = Arr::<f64>::of(vec![]);
        o_3789 = (if (K_3786 == 2) { Arr::<f64>::of(vec![(id_3782 % 2.0), (1.0 - (id_3782 % 2.0))]) } else { self.f_deal_597(b_3787, K_3786, id_3782) });;
        if ((K_3786 > 2) && (b_3787 > 0)) {
            p_3790 = (self.f_deal_597((b_3787 - 1), K_3786, id_3782)).get((K_3786 - 1));;
            if same(o_3789.get(0), p_3790) {
                o_3789.set(0, o_3789.get(1));;
                o_3789.set(1, p_3790);;
            }
        }
        v_3791 = self.st.char_at(L_3785, o_3789.getf((n_3783 - ((b_3787 * K_3786) as f64))));;
        i_3788 = 0;;
        'l1: while (i_3788 < 11) {
            if (self.st.char_at(self.g_DATA_3700.at(i_3788).n_.get(), 0.0) == v_3791) {
                let _ = V_3792.push((i_3788 as f64));
            }
            i_3788 = i_3788 + 1;
        }
        return V_3792.clone().getf((((b_3787 + i64f(m::floor((self.f_hs_588_1(id_3782, self.st.code_at(v_3791, 0.0)) * (V_3792.len() as f64))))) as f64) % (V_3792.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_nz_591(&self, x_3742: f64, y_3743: f64) -> f64 {
        let l_g_NZ_3706 = self.g_NZ_3706.sl();
        let mut i_3744: i64 = 0;
        let mut j_3745: i64 = 0;
        let mut f_3746: f64 = f64::NAN;
        let mut g_3747: f64 = f64::NAN;
        let mut a_3748: i64 = 0;
        let mut b_3749: i64 = 0;
        let mut j_2_8345: i64 = 0;
        let mut f_2_8346: f64 = f64::NAN;
        let mut g_2_8347: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8346 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8347 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8345 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8346)) + (l_g_NZ_3706.get((a_3748 + j_2_8345)) * f_2_8346)) * (1.0 - g_2_8347)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8346)) + (l_g_NZ_3706.get((b_3749 + j_2_8345)) * f_2_8346)) * g_2_8347));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S16>) {
        let mut k_3800: R<S2> = <R<S2>>::u();
        let mut M_3801: R<S1> = <R<S1>>::u();
        let mut v1_3802: f64 = f64::NAN;
        let mut v2_3803: f64 = f64::NAN;
        let mut v3_3804: f64 = f64::NAN;
        let mut u_3805: f64 = f64::NAN;
        let mut sx_3806: f64 = f64::NAN;
        let mut sy_3807: f64 = f64::NAN;
        let mut w_3808: i64 = 0;
        let mut h_3809: i64 = 0;
        let mut s_3810: i64 = 0;
        let mut fl_3811: bool = false;
        let mut x_3812: i64 = 0;
        let mut y_3813: i64 = 0;
        let mut i_3814: i64 = 0;
        let mut j_3815: i64 = 0;
        let mut a_3816: f64 = f64::NAN;
        let mut b_3817: f64 = f64::NAN;
        let mut c_3818: f64 = f64::NAN;
        let mut d_3819: f64 = f64::NAN;
        let mut e_3820: f64 = f64::NAN;
        let mut g_3821: i64 = 0;
        let mut p_3822: f64 = f64::NAN;
        let mut q_3823: f64 = f64::NAN;
        let mut A_3824: Ta<f32> = <Ta<f32>>::u();
        let mut H_3825: Ta<f32> = <Ta<f32>>::u();
        let mut U_3826: Ta<f32> = <Ta<f32>>::u();
        let mut m_3827: R<S24> = <R<S24>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8364: i64 = 0;
        let mut y_3_8365: i64 = 0;
        let mut y_4_8366: i64 = 0;
        let mut y_5_8367: i64 = 0;
        let mut y_6_8368: i64 = 0;
        let mut x_3_8370: i64 = 0;
        let mut x_4_8371: i64 = 0;
        let mut x_5_8372: i64 = 0;
        let mut d_3_8374: f64 = f64::NAN;
        let mut c_3_8376: i64 = 0;
        let mut c_4_8377: i64 = 0;
        let mut c_5_8378: i64 = 0;
        let mut b_3_8380: f64 = f64::NAN;
        let mut a_3_8382: f64 = f64::NAN;
        let mut a_4_8383: f64 = f64::NAN;
        let mut i_3_8385: i64 = 0;
        let mut i_4_8386: i64 = 0;
        let mut i_5_8387: i64 = 0;
        let mut p_3_8389: i64 = 0;
        let mut p_4_8390: f64 = f64::NAN;
        let mut j_3_8392: i64 = 0;
        let mut j_4_8393: i64 = 0;
        let mut q_3_8395: i64 = 0;
        let mut q_4_8396: f64 = f64::NAN;
        let mut g_3_8398: i64 = 0;
        let mut g_4_8399: f64 = f64::NAN;
        let mut g_5_8400: f64 = f64::NAN;
        let mut g_6_8401: f64 = f64::NAN;
        let mut g_7_8402: f64 = f64::NAN;
        let mut g_8_8403: f64 = f64::NAN;
        let mut e_3_8405: f64 = f64::NAN;
        let mut e_4_8406: R<S25> = <R<S25>>::u();
        let mut hi_3_8409: f64 = f64::NAN;
        let mut lo_3_8411: f64 = f64::NAN;
        k_3800 = self.g_DATA_3700.getf(f_3799.kind_.get());
        M_3801 = self.f_open_592(f_3799.kind_.get());
        v1_3802 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 1);
        v2_3803 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 2);
        v3_3804 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 4);
        sx_3806 = ((if tr(k_3800.c_.get()) { f_3799.sx_.get() } else { f_3799.sa_.get() }) * (1.0 + (0.07 * v1_3802)));
        sy_3807 = (f_3799.sy_.get() * (0.95 + (0.07 * v2_3803)));
        w_3808 = i64f(m::ceil((148.0 * sx_3806)));
        h_3809 = i64f(m::ceil((40.0 * sy_3807)));
        s_3810 = (w_3808 + 2);
        fl_3811 = (f_3799.light_.get() > 0.0);
        A_3824 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        H_3825 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        U_3826 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        cw_3828 = (f_3799.x1_.get() - f_3799.x0_.get());
        y_3813 = 0;;
        'l1: while (y_3813 < h_3809) {
            x_3812 = 0;;
            'l2: while (x_3812 < w_3808) {
                a_3816 = { let a_ = { let a_ = { let a_ = 0.0; d_3819 = a_; a_ }; c_3818 = a_; a_ }; b_3817 = a_; a_ };;
                i_3814 = i64f(m::floor(((y_3813 as f64) / sy_3807)));;
                'l3: loop {
                    p_3822 = (m::min(((i_3814 + 1) as f64), (((y_3813 + 1) as f64) / sy_3807)) - m::max((i_3814 as f64), ((y_3813 as f64) / sy_3807)));;
                    if ((i_3814 < 40) && (p_3822 > 0.0)) {
                        j_3815 = i64f(m::floor(((x_3812 as f64) / sx_3806)));;
                        'l4: loop {
                            q_3823 = (m::min(((j_3815 + 1) as f64), (((x_3812 + 1) as f64) / sx_3806)) - m::max((j_3815 as f64), ((x_3812 as f64) / sx_3806)));;
                            if ((j_3815 < 148) && (q_3823 > 0.0)) {
                                g_3821 = ((i_3814 * 148) + (if fl_3811 { ((148 - 1) - j_3815) } else { j_3815 }));;
                                e_3820 = (((p_3822 * q_3823) * (M_3801.A_.r().geti(g_3821) as f64)) / 3.0);;
                                a_3816 = (a_3816 + e_3820);;
                                b_3817 = (b_3817 + (e_3820 * (M_3801.H_.r().geti(g_3821) as f64)));;
                                c_3818 = (c_3818 + (e_3820 * (M_3801.U_.r().geti(g_3821) as f64)));;
                                d_3819 = (d_3819 + (p_3822 * q_3823));;
                            }
                            j_3815 = j_3815 + 1;
                            if !(((j_3815 as f64) < (((x_3812 + 1) as f64) / sx_3806))) { break; }
                        }
                    }
                    i_3814 = i_3814 + 1;
                    if !(((i_3814 as f64) < (((y_3813 + 1) as f64) / sy_3807))) { break; }
                }
                g_3_8398 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8398, (a_3816 / d_3819));;
                    H_3825.set(g_3_8398, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8398, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8405 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8405 > 1.01) {
            i_3_8385 = 0;;
            'l5: while (i_3_8385 < A_3824.len()) {
                { let t0 = i_3_8385; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8385) - 0.45) * e_3_8405)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8385; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8385) - 0.4) * e_3_8405)), 0, 1); U_3826.set(t2, t3); };
                i_3_8385 = i_3_8385 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S24 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S25>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8370 = 0;;
        'l6: while (x_3_8370 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8370; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8370; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8364 = 0;;
            'l7: while (y_2_8364 < h_3809) {
                if (A_3824.get(((((y_2_8364 + 1) * s_3810) + x_3_8370) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8370) < 0) {
                        m_3827.ty_.r().seti(x_3_8370, y_2_8364);;
                    }
                    m_3827.by_.r().seti(x_3_8370, y_2_8364);;
                }
                y_2_8364 = y_2_8364 + 1;
            }
            x_3_8370 = x_3_8370 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S25>>::of(vec![]));;
        i_4_8386 = 0;;
        'l8: while (i_4_8386 < 2) {
            c_3_8376 = 0;; y_3_8365 = 1;;
            'l9: while (y_3_8365 <= h_3809) {
                if (A_3824.get(((y_3_8365 * s_3810) + (if (i_4_8386 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8376 = c_3_8376 + 1;
                }
                y_3_8365 = y_3_8365 + 1;
            }
            q_3_8395 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8386; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8376 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8376 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8406 = R::new(S25 { p_: JC::new(Ta::<i32>::new(((q_3_8395 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8395 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8395 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8395 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8406.clone());
            d_3_8374 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8386 * 40) as f64));;
            x_4_8371 = 0;;
            'l10: while (x_4_8371 < q_3_8395) {
                u_3805 = (((x_4_8371 as f64) + 0.5) / (q_3_8395 as f64));;
                j_3_8392 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8371 as f64) * 1.35)))));;
                if (i_4_8386 != 0) {
                    j_3_8392 = ((w_3808 - 1) - j_3_8392);;
                }
                g_4_8399 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8382 = self.f_cl_590_1((m::pow(g_4_8399, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8371 as f64) * 0.17) / sx_3806) + d_3_8374), 3.0) * 2.0) + self.f_nz_591(((((x_4_8371 as f64) * 0.45) / sx_3806) + d_3_8374), 9.0))))), 0.05, 1);;
                a_4_8383 = (1.0 - ((1.0 - a_3_8382) * m::min(1.0, ((x_4_8371 as f64) / 3.0))));;
                b_3_8380 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8371 as f64) * 0.09) / sx_3806) + d_3_8374), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8366 = (h_3809 - 1);;
                'l11: while (y_4_8366 >= 0) {
                    if (A_3824.get(((((y_4_8366 + 1) * s_3810) + j_3_8392) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8366 as f64);;
                        }
                        lo_3829 = (y_4_8366 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8366 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8366 = y_4_8366 - 1;
                }
                if ((x_4_8371 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8371 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8406.m_.r().set(x_4_8371, (0.85 * m::min(1.0, (((x_4_8371 + 1) as f64) / 4.0))));;
                y_5_8367 = 0;;
                'l12: while (y_5_8367 < h_3809) {
                    'c12: {
                        g_5_8400 = (b_3_8380 + ((((y_5_8367 as f64) + 0.5) - b_3_8380) / (if ((y_5_8367 as f64) < b_3_8380) { a_4_8383 } else { (0.2 + (0.8 * a_4_8383)) })));;
                        p_3_8389 = i64f(m::floor(g_5_8400));;
                        if (((p_3_8389 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8389 > (-5))) {
                            p_3_8389 = 0;;
                        }
                        c_4_8377 = ((y_5_8367 * q_3_8395) + x_4_8371);;
                        if ((p_3_8389 < 0) || (p_3_8389 >= h_3809)) {
                            e_4_8406.k_.r().seti(c_4_8377, 0);;
                            break 'c12;
                        }
                        e_4_8406.p_.r().seti(c_4_8377, ((p_3_8389 * w_3808) + j_3_8392));;
                        g_6_8401 = ((0.5 + (self.f_nz_591((((((x_4_8371 as f64) * 0.1) / sx_3806) + ((y_5_8367 as f64) * 0.05)) + d_3_8374), ((((y_5_8367 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8371 as f64) * 0.31) / sx_3806) + d_3_8374), ((((y_5_8367 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8406.k_.get(); let t15 = c_4_8377; let t16 = self.f_cl_590_0((((g_6_8401 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8389 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8406.k_.get(); let t18 = c_4_8377; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8371 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8402 = self.f_cl_590_0((((p_3_8389 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8406.v_.get(); let t22 = c_4_8377; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8402)) + (0.4 * self.f_nz_591(((((x_4_8371 as f64) * 0.13) / sx_3806) + d_3_8374), ((((y_5_8367 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8386 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8367 = y_5_8367 + 1;
                }
                x_4_8371 = x_4_8371 + 1;
            }
            i_4_8386 = i_4_8386 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8387 = 0;;
        'l13: while (i_5_8387 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8387)) {
                y_6_8368 = 0;;
                'l14: while (y_6_8368 < h_3809) {
                    'c14: {
                        x_5_8372 = 0;;
                        'l15: while ((x_5_8372 < w_3808) && (A_3824.get((((y_6_8368 + 1) * s_3810) + (if (i_5_8387 != 0) { (w_3808 - x_5_8372) } else { (x_5_8372 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8368 * w_3808) + (if (i_5_8387 != 0) { ((w_3808 - 1) - x_5_8372) } else { x_5_8372 })), 1);;
                            x_5_8372 = x_5_8372 + 1;
                        }
                        if (x_5_8372 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8393 = 0;;
                        'l16: while ((j_4_8393 < 26) && ((x_5_8372 + j_4_8393) < w_3808)) {
                            c_5_8378 = (if (i_5_8387 != 0) { (((w_3808 - 1) - x_5_8372) - j_4_8393) } else { (x_5_8372 + j_4_8393) });;
                            g_8_8403 = ((0.45 + (self.f_nz_591(((((c_5_8378 as f64) * 0.09) / sx_3806) + ((i_5_8387 * 40) as f64)), ((((y_6_8368 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8378 as f64) * 0.3) / sx_3806), ((((y_6_8368 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8368 * w_3808) + c_5_8378); let t26 = m::max(m_3827.F_.r().get(((y_6_8368 * w_3808) + c_5_8378)), (1.0 - self.f_cl_590_0((((j_4_8393 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8403, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8368 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8378 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8368 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8393 = j_4_8393 + 1;
                        }
                    }
                    y_6_8368 = y_6_8368 + 1;
                }
            }
            i_5_8387 = i_5_8387 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8390 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8396 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8390) + (((v3_3804 - 0.5) * q_4_8396) * 0.4)));;
        lo_3_8411 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8409 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8411 = { let a_ = f_3799.rest_.get(); hi_3_8409 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8411, hi_3_8409))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S16>, w_3834: f64, t_3835: f64) -> R<S16> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S24> = <R<S24>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8412: f64 = f64::NAN;
        let mut p_2_8413: i64 = 0;
        let mut p_3_8414: f64 = f64::NAN;
        let mut p_4_8415: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8416: i64 = 0;
        let mut a_3_8417: f64 = f64::NAN;
        let mut u_2_8418: f64 = f64::NAN;
        let mut u_3_8419: f64 = f64::NAN;
        let mut u_4_8420: f64 = f64::NAN;
        let mut i_3_8422: i64 = 0;
        let mut k_3_8424: f64 = f64::NAN;
        let mut k_4_8425: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8412 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8412 < 0.004) {
                f_3833.born_.set(1.0);;
                return f_3833.clone();
            }
            f_3833.on_.set(1.0);;
            {  let t3 = f_3833.storm_.get(); let n_ = t3 + 1.0; f_3833.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3833.id_.get(), f_3833.storm_.get(), f_3833.only_.get()); f_3833.kind_.set(t4); };
            f_3833.side_.set(1.0);;
            f_3833.clk_.set(1e-9);;
            f_3833.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3833.id_.get(), f_3833.storm_.get()) * 1.6)); f_3833.tb_.set(t5); };
            f_3833.ub_.set(9.01);;
            f_3833.bid_.set(-1.0);;
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8412) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8412);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8412);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8412 < 0.004)) {
            f_3833.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3833.bolt_.set(t7); t7 }; f_3833.flash_.set(t6); };
            return f_3833.clone();
        }
        f_3833.sl_.set(u_3837);;
        if (u_3837 == 0.0) {
            f_3833.side_.set(-1.0);;
        }
        n_3844 = (f_3833.from_.get() * f_3833.side_.get());;
        f_3833.X_.set(((f_3833.rest_.get() + (if (n_3844 < 0.0) { ((-u_3837) * ((((f_3833.rest_.get() + m_3841.w_.get()) + m_3841.L_.r().get(1)) - f_3833.x0_.get()) + 1.0)) } else { (u_3837 * (((f_3833.x1_.get() - f_3833.rest_.get()) + m_3841.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3837) * 1.8) * m::sin(((t_3835 * 0.045) + f_3833.id_.get())))));;
        if ((w_2_8412 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8412 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8416 = 0;;
            'l1: while (a_2_8416 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8416 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8413 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8413 > 0) && ((p_2_8413 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8413) - m_3841.ty_.r().geti(p_2_8413)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8416 = a_2_8416 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8414 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8414) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8414) as f64)) + (((m_3841.by_.r().getif(p_3_8414) - m_3841.ty_.r().getif(p_3_8414)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8417 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8415 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8415 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8422 = 0;;
            'l2: while (i_3_8422 < p_4_8415.len()) {
                'c2: {
                    u_2_8418 = (f_3833.ub_.get() - p_4_8415.at(i_3_8422)[0]);;
                    if (u_2_8418 < 0.0) {
                        break 'c2;
                    }
                    u_3_8419 = ((if (u_2_8418 < 0.07) { (u_2_8418 / 0.07) } else { m::exp(((-(u_2_8418 - 0.07)) * 4.2)) }) * p_4_8415.at(i_3_8422)[1]);;
                    if (u_3_8419 >= a_3_8417) {
                        a_3_8417 = u_3_8419;;
                        {  let t16 = ((if (((i_3_8422 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8422) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8422 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8422 = i_3_8422 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8420 = ((f_3833.ub_.get() - p_4_8415.at(1)[0]) - 0.03);;
                k_3_8424 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8420 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8420 < k_3_8424) { 1.0 } else { m::exp(((-(u_4_8420 - k_3_8424)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8425 = (self.f_cl_590_0(((w_2_8412 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8417 < 0.02) { 1e-9 } else { (a_3_8417 * k_4_8425) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8425)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_ease_990(&self, page_7111: Sym, tn_7112: i64, first_7113: bool, dt_7114: f64, t_7115: f64) -> R<S10> {
        let mut st_7116: R<S6> = <R<S6>>::u();
        let mut pg_7117: Sym = Sym(0);
        let mut i_7118: i64 = 0;
        let mut q_7119: f64 = f64::NAN;
        let mut tp_7120: Arr<f64> = <Arr<f64>>::u();
        let mut Lg_7121: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut f5_7122: f64 = f64::NAN;
        let mut g_7124: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7125: Arr<f64> = <Arr<f64>>::u();
        let mut G_7126: R<S10> = <R<S10>>::u();
        let mut fn_7127: i64 = 0;
        let mut fv_7128: f64 = f64::NAN;
        let mut i_2_9875: i64 = 0;
        let mut i_3_9876: [f64; 2] = <[f64; 2]>::u();
        let mut i_4_9877: i64 = 0;
        let mut q_2_9878: f64 = f64::NAN;
        st_7116 = self.g_ST_6283.get();
        pg_7117 = self.st.cat(page_7111, self.st.num((tn_7112 as f64)));
        if (st_7116.pg_.get() != pg_7117) {
            if st_7116.pg_.get().some() {
                if (self.st.char_at(st_7116.pg_.get(), 0.0) != page_7111) {
                    st_7116.bow_.set(((if ((re_test("[RDHE]", &self.st.str(st_7116.pg_.get())) && re_test("[CP]", &self.st.str(page_7111))) && (tn_7112 == 0)) { 1 } else { 0 }) as f64));;
                }
                st_7116.age_.set(0.0);;
            }
            st_7116.pg_.set(pg_7117);;
        }
        {  let t0 = st_7116.age_.get(); let t1 = (t0 + dt_7114); st_7116.age_.set(t1);  };
        if (tn_7112 != 0) {
            st_7116.bow_.set(0.0);;
        }
        tp_7120 = self.g_PAL_6297.dg(pg_7117);
        Lg_7121 = { let t2 = st_7116.L_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7120), Ta::<f64>::from(&tp_7120)]); st_7116.L_.set(t3.clone()); t3 } } };
        f5_7122 = (1.0 - m::exp(((-dt_7114) * 0.5)));
        i_7118 = 0;;
        'l1: while (i_7118 < 27) {
            { let t4 = Lg_7121.get(0); let t5 = i_7118; let t6 = t4.get(t5); let t7 = (t6 + ((tp_7120.get(i_7118) - Lg_7121.at(0).get(i_7118)) * f5_7122)); t4.set(t5, t7);  };
            { let t8 = Lg_7121.get(1); let t9 = i_7118; let t10 = t8.get(t9); let t11 = (t10 + ((Lg_7121.at(0).get(i_7118) - Lg_7121.at(1).get(i_7118)) * f5_7122)); t8.set(t9, t11);  };
            i_7118 = i_7118 + 1;
        }
        g_7124 = Ta::<f64>::new(16.0);
        gr_7125 = self.g_GR_6299.dg(page_7111);
        i_2_9875 = 0;;
        'l2: while (i_2_9875 < 16) {
            { let t12 = i_2_9875; let t13 = self.f_es_988_0(self.g_GN_6301.get(i_2_9875), gr_7125.get(i_2_9875), (if (((i_2_9875 == 4) || (i_2_9875 == 5)) || (i_2_9875 == 11)) { 0.34 } else { (if (i_2_9875 > 13) { 0.6 } else { 0.45 }) })); g_7124.set(t12, t13); };
            i_2_9875 = i_2_9875 + 1;
        }
        G_7126 = { let a_ = { let t14: Sym = page_7111; let t15: Sym = pg_7117; let t16: f64 = (tn_7112 as f64); let t17: Ta<f64> = g_7124.clone(); let t18: Arr<f64> = self.f_pc_991(0, &Lg_7121); let t19: Arr<f64> = self.f_pc_991(1, &Lg_7121); let t20: Arr<f64> = self.f_pc_991(2, &Lg_7121); let t21: Arr<f64> = self.f_pc_991(3, &Lg_7121); let t22: Arr<f64> = self.f_pc_991(4, &Lg_7121); let t23: Arr<f64> = self.f_pc_991(5, &Lg_7121); let t24: Arr<f64> = self.f_pc_991(6, &Lg_7121); let t25: Arr<f64> = self.f_pc_991(8, &Lg_7121); let t26: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t27: f64 = self.st.code_at(page_7111, 0.0); let t28: f64 = 0.0; let t29: f64 = 0.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: Arr<f64> = <Arr<f64>>::u(); let t39: f64 = 1e-9; let t40: f64 = f64::NAN; let t41: f64 = 0.0; let t42: Arr<f64> = <Arr<f64>>::u(); let t43: Arr<f64> = <Arr<f64>>::u(); let t44: f64 = 0.0; let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: f64 = 0.0; let t48: f64 = 0.0; R::new(S10 { page_: Cell::new(t14), pg_: Cell::new(t15), tn_: Cell::new(t16), g_: JC::new(t17), s0_: JC::new(t18), s1_: JC::new(t19), hf_: JC::new(t20), hm_: JC::new(t21), gy_: JC::new(t22), lt_: JC::new(t23), lr_: JC::new(t24), bm_: JC::new(t25), mO_: JC::new(t26), pn_: Cell::new(t27), du_: Cell::new(t28), ni_: Cell::new(t29), dy_: Cell::new(t30), warm_: Cell::new(t31), la_: Cell::new(t32), fire_: Cell::new(t33), fi0_: Cell::new(t34), bow_: Cell::new(t35), pw_: Cell::new(t36), pool_: Cell::new(t37), fogc_: JC::new(t38), fl_: Cell::new(t39), fx_: Cell::new(t40), tw_: Cell::new(t41), skA_: JC::new(t42), skB_: JC::new(t43), gu_: Cell::new(t44), gl_: Cell::new(t45), frost_: Cell::new(t46), bo_: Cell::new(t47), mb_: Cell::new(t48) }) }; self.g_G0_6284.set(a_.clone()); a_ };
        {  let t49 = self.f_es_988_1(Sym(136), (if (tn_7112 == 1) { 1 } else { 0 }), f64::NAN); G_7126.du_.set(t49); };
        {  let t50 = self.f_es_988_1(Sym(137), (if (tn_7112 == 2) { 1 } else { 0 }), f64::NAN); G_7126.ni_.set(t50); };
        {  let t51 = self.f_clamp_2_2(((1.0 - G_7126.du_.get()) - G_7126.ni_.get()), 0.0, 1.0); G_7126.dy_.set(t51); };
        {  let t52 = self.f_es_988_0(Sym(138), (if (page_7111 == Sym(85)) { (if (tn_7112 != 0) { 0.4 } else { 0.1 }) } else { (if (tn_7112 == 2) { 0.75 } else { (if (tn_7112 == 1) { 0.55 } else { (if re_test("[RDEF]", &self.st.str(page_7111)) { 0.3 } else { 0.01 }) }) }) }), 0.7); G_7126.warm_.set(t52); };
        i_3_9876 = self.g_LITE_6302.dg(pg_7117);;
        {  let t53 = self.f_es_988_0(Sym(139), i_3_9876[0], 0.7); G_7126.la_.set(t53); };
        {  let t54 = self.f_es_988_0(Sym(140), i_3_9876[1], 0.5); G_7126.fi0_.set(t54); };
        {  let t55 = ((G_7126.fi0_.get() * (0.3 + (0.42 * self.f_clamp_2_0((((G_7126.du_.get() * 0.8) + G_7126.ni_.get()) + (g_7124.get(8) * 0.6)), 0, 1)))) * ((1.0 + (0.06 * m::sin((t_7115 * 2.3)))) + (0.04 * m::sin((t_7115 * 3.7))))); G_7126.fire_.set(t55); };
        {  let t56 = self.f_es_988_1(Sym(141), (if ((tr(st_7116.bow_.get()) && (st_7116.age_.get() > 5.0)) && (st_7116.age_.get() < 80.0)) { 1 } else { 0 }), 0.6); G_7126.bow_.set(t56); };
        {  let t57 = self.f_es_988_1(Sym(142), (if (page_7111 == Sym(82)) { 1 } else { 0 }), f64::NAN); G_7126.pw_.set(t57); };
        {  let t58 = st_7116.sd_.get(); let t59 = (t58 + (dt_7114 * 0.26)); st_7116.sd_.set(t59);  };
        G_7126.pool_.set((56.0 + (36.0 * m::sin(st_7116.sd_.get()))));;
        {  let t60 = self.f_mix_4(&G_7126.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 - (0.25 * G_7126.ni_.get()))); G_7126.fogc_.set(t60); };
        {  let t61 = self.f_gust_989(t_7115); G_7126.gu_.set(t61); };
        {  let t62 = self.f_gust_989((t_7115 - 0.5)); G_7126.gl_.set(t62); };
        {  let t63 = (self.f_es_988_0(Sym(143), (if (page_7111 == Sym(80)) { 1.0 } else { (if (page_7111 == Sym(71)) { 0.16 } else { 0.0 }) }), 0.3) * (0.86 + (0.14 * m::sin((t_7115 * 0.3))))); G_7126.frost_.set(t63); };
        {  let t64 = self.f_boil_972(t_7115); G_7126.bo_.set(t64); };
        q_7119 = self.f_es_988_0(Sym(144), (if (page_7111 == Sym(72)) { 1.0 } else { (if (page_7111 == Sym(84)) { 1.0 } else { (if (page_7111 == Sym(71)) { 0.85 } else { (if (page_7111 == Sym(80)) { 0.75 } else { (if (page_7111 == Sym(70)) { 0.55 } else { (if (page_7111 == Sym(81)) { 0.5 } else { (if (page_7111 == Sym(85)) { 0.35 } else { 0.0 }) }) }) }) }) }) }), f64::NAN);;
        {  let t65 = ((q_7119 * (0.22 + (0.62 * self.f_es_988_0(Sym(145), G_7126.bo_.get(), 0.8)))) * (1.0 - g_7124.get(14))); G_7126.mb_.set(t65); };
        if (G_7126.pw_.get() > 0.02) {
            q_2_9878 = (1.0 - ((0.2 * G_7126.pw_.get()) * self.f_clamp_2_0((m::abs((G_7126.pool_.get() - 56.0)) / 30.0), 0, 1)));;
            i_4_9877 = 0;;
            'l3: while (i_4_9877 < 3) {
                { let t66 = G_7126.lr_.get(); let t67 = i_4_9877; let t68 = t66.get(t67); let t69 = (t68 * q_2_9878); t66.set(t67, t69);  };
                i_4_9877 = i_4_9877 + 1;
            }
        }
        fn_7127 = i64f(m::floor((t_7115 / 7.2)));
        fv_7128 = (((t_7115 - ((fn_7127 as f64) * 7.2)) - 1.0) - (self.f_hsh_900_1(fn_7127) * 1.2));
        {  let t70 = ((self.f_es_988_0(Sym(146), (if (page_7111 == Sym(73)) { 1.0 } else { (if (page_7111 == Sym(85)) { 0.4 } else { 0.0 }) }), f64::NAN) * vg(&([1.0, 0.6, 0.85, 0.5, 0.95]), (fn_7127 % 5))) * m::max(self.f_pulse_915(fv_7128), (if (((fn_7127 % 5) == 1) || ((fn_7127 % 5) == 3)) { 0.0 } else { (0.7 * self.f_pulse_915(((fv_7128 - 0.8) - (((fn_7127 % 5) as f64) * 0.12)))) }))); G_7126.fl_.set(t70); };
        if !st_7116.sfr_.get().some() {
            {  let t71 = self.f_make_595(&R::new(S23 { id_: Cell::new(Sym(147)), x0_: Cell::new(9.0), x1_: Cell::new(101.0), y0_: Cell::new(2.0), y1_: Cell::new(26.0), top_: Cell::new(3.0), base_: Cell::new(19.0), ground_: Cell::new(25.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(149)), free_: Cell::new([20.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(148)) })); st_7116.sfr_.set(t71); };
        }
        if first_7113 {
            st_7116.tw_.set(((if (page_7111 == Sym(73)) { 1 } else { 0 }) as f64));;
        }
        {  let t72 = self.f_clamp_2_0((st_7116.tw_.get() + (if (page_7111 == Sym(73)) { (dt_7114 / 9.0) } else { ((-dt_7114) / 6.0) })), 0, 1); st_7116.tw_.set(t72); };
        let _ = self.f_step_599(&st_7116.sfr_.get(), ((st_7116.tw_.get() * st_7116.tw_.get()) * (3.0 - (2.0 * st_7116.tw_.get()))), t_7115);
        if (tr(st_7116.sfr_.r().on_.get()) && (page_7111 != Sym(85))) {
            G_7126.fl_.set(st_7116.sfr_.r().flash_.get());;
        }
        {  let t73 = st_7116.dr_.get(); let t74 = (t73 + (dt_7114 * (1.0 + (g_7124.get(10) * 5.0)))); st_7116.dr_.set(t74);  };
        {  let t75 = st_7116.swp_.get(); let t76 = (t75 + (dt_7114 * (0.8 + (g_7124.get(10) * 1.5)))); st_7116.swp_.set(t76);  };
        {  let t77 = st_7116.wv_.get(); let t78 = (t77 + (dt_7114 * (0.8 + (g_7124.get(10) * 1.8)))); st_7116.wv_.set(t78);  };
        {  let t79 = st_7116.rot_.get(); let t80 = (t79 + ((dt_7114 * (0.12 + m::min(2.3, (((g_7124.get(10) * 2.1) * (0.75 + (0.4 * G_7126.gu_.get()))) + (if (g_7124.get(4) > 0.5) { 0.0 } else { 0.35 }))))) * (1.0 - (0.6 * g_7124.get(4))))); st_7116.rot_.set(t80);  };
        {  let t81 = self.f_mix_4(&G_7126.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.22); G_7126.skA_.set(t81); };
        {  let t82 = self.f_mix_4(&G_7126.s0_.get(), &Arr::of(vec![44.0, 52.0, 88.0]), 0.14); G_7126.skB_.set(t82); };
        return G_7126.clone();
    }

    fn f_fl__615(&self, v_4083: f64) -> i64 {
        let mut n_4084: i64 = 0;
        n_4084 = (i32f(v_4083) | i32i(0));
        return (if (v_4083 < (n_4084 as f64)) { (n_4084 - 1) } else { n_4084 });
    }

    fn f_rect_617(&self, x_4090: f64, y_4091: f64, w_4092: f64, h_4093: f64, c_4094: &Arr<f64>, a_4095: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4094 = c_4094.clone();
        let mut xa_4096: f64 = f64::NAN;
        let mut xb_4097: f64 = f64::NAN;
        let mut ya_4098: f64 = f64::NAN;
        let mut yb_4099: f64 = f64::NAN;
        let mut i_4100: f64 = f64::NAN;
        let mut j_4101: f64 = f64::NAN;
        let mut n_4102: f64 = f64::NAN;
        let mut r_4103: f64 = f64::NAN;
        let mut g_4104: f64 = f64::NAN;
        let mut b_4105: f64 = f64::NAN;
        let mut f_4106: bool = false;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        let mut w_2_8536: i64 = 0;
        let mut h_2_8537: i64 = 0;
        x_2_8534 = self.f_fl__615(x_4090);;
        y_2_8535 = self.f_fl__615(y_4091);;
        w_2_8536 = i64f(m::ceil(w_4092));;
        h_2_8537 = i64f(m::ceil(h_4093));;
        xa_4096 = (if ((x_2_8534 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8534 as f64) });
        xb_4097 = (if (((x_2_8534 + w_2_8536) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8534 + w_2_8536) as f64) });
        ya_4098 = (if ((y_2_8535 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8535 as f64) });
        yb_4099 = (if (((y_2_8535 + h_2_8537) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8535 + h_2_8537) as f64) });
        r_4103 = c_4094.get(0);
        g_4104 = c_4094.get(1);
        b_4105 = c_4094.get(2);
        f_4106 = (a_4095.is_nan() || (a_4095 >= 1.0));
        if (!f_4106 && !(a_4095 > 0.0)) {
            return;
        }
        j_4101 = ya_4098;;
        'l1: while (j_4101 < yb_4099) {
            n_4102 = xa_4096;; i_4100 = (((j_4101 * 128.0) + xa_4096) * 3.0);;
            'l2: while (n_4102 < xb_4097) {
                if f_4106 {
                    l_g_fb_5.setf(i_4100, r_4103);;
                    l_g_fb_5.setf((i_4100 + 1.0), g_4104);;
                    l_g_fb_5.setf((i_4100 + 2.0), b_4105);;
                } else {
                    l_g_fb_5.setif(i_4100, (i32f((((l_g_fb_5.getif(i_4100) as f64) + ((r_4103 - (l_g_fb_5.getif(i_4100) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 1.0), (i32f((((l_g_fb_5.getif((i_4100 + 1.0)) as f64) + ((g_4104 - (l_g_fb_5.getif((i_4100 + 1.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 2.0), (i32f((((l_g_fb_5.getif((i_4100 + 2.0)) as f64) + ((b_4105 - (l_g_fb_5.getif((i_4100 + 2.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                }
                n_4102 = n_4102 + 1.0; i_4100 = (i_4100 + 3.0);;
            }
            j_4101 = j_4101 + 1.0;
        }
    }

    fn f_hl_618_0(&self, x_4107: i64, y_4108: i64, w_4109: i64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617((x_4107 as f64), (y_4108 as f64), (w_4109 as f64), 1.0, &c_4110, a_4111);
    }

    fn f_sky_917(&self, G_6503: &R<S10>) {
        let mut y_6504: i64 = 0;
        let mut q_6505: f64 = f64::NAN;
        let mut c_6506: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9570: f64 = f64::NAN;
        y_6504 = 2;;
        'l1: while (y_6504 < 26) {
            q_6505 = self.f_clamp_2_0((((y_6504 - 3) as f64) / 19.0), 0, 1);;
            q_2_9570 = ((i64f(m::round(((q_6505 * (0.5 + (0.5 * q_6505))) * 18.0))) as f64) / 18.0);;
            c_6506 = self.f_mix_4(&G_6503.s0_.get(), &G_6503.s1_.get(), q_2_9570);;
            if (G_6503.fl_.get() > 0.01) {
                c_6506 = self.f_mix_4(&c_6506, &Arr::of(vec![244.0, 236.0, 255.0]), (G_6503.fl_.get() * 0.2));;
            }
            self.f_hl_618_0(9, y_6504, (101 - 9), &c_6506, f64::NAN);
            y_6504 = y_6504 + 1;
        }
    }

    fn f_gp_902_0(&self, x_6407: f64, y_6408: f64, w_6409: i64, h_6410: i64, c_6411: &Arr<f64>, a_6412: f64) {
        self.f_rect_617((i64f(m::round(x_6407)) as f64), (i64f(m::round(y_6408)) as f64), (w_6409 as f64), (h_6410 as f64), &c_6411, a_6412);
    }

    fn f_lerp_3_1(&self, a_324: i64, b_325: i64, t_326: f64) -> f64 {
        return ((a_324 as f64) + (((b_325 - a_324) as f64) * t_326));
    }

    fn f_lite_904_0(&self, cx_6421: i64, cy_6422: f64, rx_6423: i64, ry_6424: i64, g_6425: f64, r1_6426: f64, g1_6427: f64, b1_6428: f64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6422 - (ry_6424 as f64)))) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6422 + (ry_6424 as f64)))) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), ((cx_6421 - rx_6423) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6421 + rx_6423) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - cy_6422) / (ry_6424 as f64));;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - (cx_6421 as f64)) / (rx_6423 as f64));;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * r1_6426))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * b1_6428))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_discAt_918_0(&self, x_6507: i64, y_6508: f64, c_6509: &Arr<f64>, a_6510: f64) {
        let mut i_6511: i64 = 0;
        let mut n_6512: i64 = 0;
        i_6511 = (-3);
        'l1: while (i_6511 <= 3) {
            n_6512 = i64f(m::round(m::sqrt((11.5 - ((i_6511 * i_6511) as f64)))));
            self.f_hl_618_0((x_6507 - n_6512), (i64f(m::round(y_6508)) + i_6511), ((n_6512 * 2) + 1), &c_6509, a_6510);
            i_6511 = i_6511 + 1;
        }
    }

    fn f_lite_904_1(&self, cx_6421: i64, cy_6422: f64, rx_6423: i64, ry_6424: i64, g_6425: f64, r1_6426: f64, g1_6427: f64, b1_6428: i64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6422 - (ry_6424 as f64)))) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6422 + (ry_6424 as f64)))) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), ((cx_6421 - rx_6423) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6421 + rx_6423) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - cy_6422) / (ry_6424 as f64));;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - (cx_6421 as f64)) / (rx_6423 as f64));;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * r1_6426))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * (b1_6428 as f64)))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_gp_902_1(&self, x_6407: i64, y_6408: f64, w_6409: i64, h_6410: i64, c_6411: &Arr<f64>, a_6412: f64) {
        self.f_rect_617((x_6407 as f64), (i64f(m::round(y_6408)) as f64), (w_6409 as f64), (h_6410 as f64), &c_6411, a_6412);
    }

    fn f_vl_619_0(&self, x_4112: i64, y_4113: i64, h_4114: i64, c_4115: &Arr<f64>, a_4116: f64) {
        self.f_rect_617((x_4112 as f64), (y_4113 as f64), 1.0, (h_4114 as f64), &c_4115, a_4116);
    }

    fn f_lay_914(&self, m_6482: &R<S18>, x0_6483: f64, y0_6484: f64, L_6485: &Arr<Arr<f64>>, amt_6486: f64) {
        let mut x_6487: f64 = f64::NAN;
        let mut y_6488: f64 = f64::NAN;
        let mut c_6489: i64 = 0;
        let mut i_6490: f64 = f64::NAN;
        let mut f_6491: Ta<u8> = <Ta<u8>>::u();
        let mut th_6492: f64 = f64::NAN;
        let mut k_6493: f64 = f64::NAN;
        let mut x0_2_9562: i64 = 0;
        let mut y0_2_9563: i64 = 0;
        let mut c_2_9566: Arr<f64> = <Arr<f64>>::u();
        f_6491 = self.g_fb_5.clone();
        th_6492 = (if (amt_6486 >= 1.0) { 0.0 } else { ((1.0 - amt_6486) * 256.0) });
        if (amt_6486 < 0.02) {
            return;
        }
        x0_2_9562 = i64f(m::round(x0_6483));;
        y0_2_9563 = i64f(m::round(y0_6484));;
        y_6488 = m::max(0.0, (self.g_clip_6.y0_.get() - (y0_2_9563 as f64)));;
        'l1: while ((y_6488 < m_6482.h_.get()) && ((y_6488 + (y0_2_9563 as f64)) < self.g_clip_6.y1_.get())) {
            x_6487 = m::max(0.0, (self.g_clip_6.x0_.get() - (x0_2_9562 as f64)));;
            'l2: while ((x_6487 < m_6482.w_.get()) && ((x_6487 + (x0_2_9562 as f64)) < self.g_clip_6.x1_.get())) {
                'c2: {
                    k_6493 = ((y_6488 * m_6482.w_.get()) + x_6487);;
                    c_6489 = m_6482.a_.r().getif(k_6493);;
                    if (!(c_6489 != 0) || ((m_6482.d_.r().getif(k_6493) as f64) < th_6492)) {
                        break 'c2;
                    }
                    c_2_9566 = L_6485.get(c_6489);;
                    i_6490 = (((((y_6488 + (y0_2_9563 as f64)) * 128.0) + x_6487) + (x0_2_9562 as f64)) * 3.0);;
                    f_6491.setf(i_6490, c_2_9566.get(0));;
                    f_6491.setf((i_6490 + 1.0), c_2_9566.get(1));;
                    f_6491.setf((i_6490 + 2.0), c_2_9566.get(2));;
                }
                x_6487 = x_6487 + 1.0;
            }
            y_6488 = y_6488 + 1.0;
        }
    }

    fn f_cloud_919(&self, G_6513: &R<S10>, S_6514: &R<S17>, n_6515: i64, L_6516: &Arr<Arr<f64>>) {
        let mut z_6517: R<S26> = <R<S26>>::u();
        let mut c_6518: R<S14> = <R<S14>>::u();
        let mut on_6519: bool = false;
        let mut r_6520: f64 = f64::NAN;
        z_6517 = self.g_CLD_6319.get(n_6515);
        c_6518 = self.g_ST_6283.r().cl_.r().get(n_6515);
        on_6519 = (G_6513.page_.get() == z_6517._1_.get());
        if self.g_FIRST_6282.get() {
            c_6518.a_.set(((if on_6519 { 1 } else { 0 }) as f64));;
        }
        if ((on_6519 && (c_6518.a_.get() <= 0.0)) || self.g_FIRST_6282.get()) {
            c_6518.x_.set(z_6517._2_.get());;
        }
        {  let t0 = self.f_clamp_2_0((c_6518.a_.get() + (if on_6519 { (self.g_DT_6281.get() / 7.0) } else { ((-self.g_DT_6281.get()) / 6.0) })), 0, 1); c_6518.a_.set(t0); };
        if !tr(c_6518.a_.get()) {
            return;
        }
        {  let t1 = c_6518.x_.get(); let t2 = (t1 + (self.g_DT_6281.get() * z_6517._4_.get())); c_6518.x_.set(t2);  };
        r_6520 = (S_6514.dg(z_6517._0_.get())).w_.get();;
        if (c_6518.x_.get() > 101.0) {
            c_6518.x_.set((9.0 - r_6520));;
        }
        if (c_6518.x_.get() < (9.0 - r_6520)) {
            c_6518.x_.set(101.0);;
        }
        self.f_lay_914(&S_6514.dg(z_6517._0_.get()), c_6518.x_.get(), z_6517._3_.get(), &L_6516, c_6518.a_.get());
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S16>, hw_3880: &Arr<f64>, sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8442: f64 = f64::NAN;
        let mut u_4_8444: f64 = f64::NAN;
        let mut n_2_8446: i64 = 0;
        let mut n_3_8447: i64 = 0;
        c_3883 = f_3879.c_.get();
        i_3884 = 0;;
        'l1: while (i_3884 < 8) {
            if tones_3882.clone().some() {
                u_3886 = (((i_3884 as f64) / 7.0) * ((tones_3882.len() - 1) as f64));;
                k_3887 = (tones_3882.len() - 2).min(i64f(m::floor(u_3886)));;
                u_3886 = (u_3886 - (k_3887 as f64));;
                n_3885 = 0;;
                'l2: while (n_3885 < 3) {
                    c_3883.set(((i_3884 * 3) + n_3885), (tones_3882.at(k_3887).get(n_3885) + ((tones_3882.at((k_3887 + 1)).get(n_3885) - tones_3882.at(k_3887).get(n_3885)) * u_3886)));;
                    n_3885 = n_3885 + 1;
                }
            } else {
                n_2_8446 = 0;;
                'l3: while (n_2_8446 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8446), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8446) * hw_3880.get(0)) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8446) * hw_3880.get(1))) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8446) * hw_3880.get(2))));;
                    n_2_8446 = n_2_8446 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8442 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8442)) + (self.f_lum_601(&b_3889) * u_2_8442)));;
                    n_3_8447 = 0;;
                    'l4: while (n_3_8447 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8447) * (1.0 - u_2_8442)) + (b_3889.get(n_3_8447) * u_2_8442)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8447); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8447))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8447 = n_3_8447 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8444 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8444)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8444)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880.get(2))) - c_3883.get(23)) * u_4_8444)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S16>, hw_3846: &Arr<f64>) {
        let mut m_3847: R<S24> = <R<S24>>::u();
        let mut w_3848: f64 = f64::NAN;
        let mut h_3849: f64 = f64::NAN;
        let mut s_3850: f64 = f64::NAN;
        let mut A_3851: Ta<f32> = <Ta<f32>>::u();
        let mut H_3852: Ta<f32> = <Ta<f32>>::u();
        let mut U_3853: Ta<f32> = <Ta<f32>>::u();
        let mut r_3854: f64 = f64::NAN;
        let mut x_3855: i64 = 0;
        let mut y_3856: f64 = f64::NAN;
        let mut p_3857: f64 = f64::NAN;
        let mut q_3858: f64 = f64::NAN;
        let mut X_3859: f64 = f64::NAN;
        let mut Y_3860: f64 = f64::NAN;
        let mut i_3861: i64 = 0;
        let mut j_3862: i64 = 0;
        let mut u_3863: f64 = f64::NAN;
        let mut v_3864: f64 = f64::NAN;
        let mut a_3865: f64 = f64::NAN;
        let mut b_3866: f64 = f64::NAN;
        let mut c_3867: f64 = f64::NAN;
        let mut d_3868: f64 = f64::NAN;
        let mut e_3869: f64 = f64::NAN;
        let mut t_3870: f64 = f64::NAN;
        let mut fx_3871: f64 = f64::NAN;
        let mut fy_3872: f64 = f64::NAN;
        let mut ax_3873: f64 = f64::NAN;
        let mut ay_3874: f64 = f64::NAN;
        let mut hu_3875: f64 = f64::NAN;
        let mut hd_3876: f64 = f64::NAN;
        let mut g_3877: f64 = f64::NAN;
        let mut q_2_8429: f64 = f64::NAN;
        m_3847 = f_3845.m_.get();
        w_3848 = m_3847.w_.get();
        h_3849 = m_3847.h_.get();
        s_3850 = (w_3848 + 2.0);
        A_3851 = m_3847.A_.get();
        H_3852 = m_3847.H_.get();
        U_3853 = m_3847.U_.get();
        r_3854 = f_3845.row_.get();
        t_3870 = (f_3845.t_.get() + f_3845.id_.get());
        fx_3871 = (0.17 / m_3847.sx_.get());
        fy_3872 = (0.17 / m_3847.sy_.get());
        ax_3873 = (2.5 * m_3847.sx_.get());
        ay_3874 = (2.1 * m_3847.sy_.get());
        hu_3875 = hw_3846.get(1);
        hd_3876 = (hw_3846.get(0) + hw_3846.get(2));
        y_3856 = (if tr(f_3845.fresh_.get()) { 0.0 } else { r_3854 });;
        'l1: while (y_3856 < h_3849) {
            g_3877 = (1.0 - ((0.6 * y_3856) / h_3849));;
            x_3855 = 0;;
            'l2: while ((x_3855 as f64) < w_3848) {
                'c2: {
                    p_3857 = ((y_3856 * w_3848) + (x_3855 as f64));;
                    q_3858 = ((((y_3856 + 1.0) * s_3850) + (x_3855 as f64)) + 1.0);;
                    if (((((A_3851.getf(q_3858) + A_3851.getf((q_3858 - 1.0))) + A_3851.getf((q_3858 + 1.0))) + A_3851.getf((q_3858 - s_3850))) + A_3851.getf((q_3858 + s_3850))) == 0.0) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    X_3859 = (((x_3855 + 1) as f64) + ((self.f_nz_591(((x_3855 as f64) * fx_3871), ((y_3856 * fy_3872) + (t_3870 * 0.1))) * ax_3873) * g_3877));;
                    Y_3860 = ((y_3856 + 1.0) + ((self.f_nz_591((((x_3855 as f64) * fx_3871) + 31.0), (((y_3856 * fy_3872) + (t_3870 * 0.13)) + 9.0)) * ay_3874) * g_3877));;
                    if (X_3859 < 1.0) {
                        X_3859 = 1.0;;
                    } else {
                        if (X_3859 > w_3848) {
                            X_3859 = w_3848;;
                        }
                    }
                    if (Y_3860 < 1.0) {
                        Y_3860 = 1.0;;
                    } else {
                        if (Y_3860 > h_3849) {
                            Y_3860 = h_3849;;
                        }
                    }
                    i_3861 = (i32f(X_3859) | i32i(0));;
                    j_3862 = (i32f(Y_3860) | i32i(0));;
                    u_3863 = (X_3859 - (i_3861 as f64));;
                    v_3864 = (Y_3860 - (j_3862 as f64));;
                    q_2_8429 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8429) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8429 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8429 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8429 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8429) * a_3865) + (H_3852.getf((q_2_8429 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8429 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8429 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8429) * a_3865) + (U_3853.getf((q_2_8429 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8429 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8429 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3892: &R<S16>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S16>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S24> = <R<S24>>::u();
        let mut R_3901: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3902: i64 = 0;
        let mut x_3903: i64 = 0;
        let mut y_3904: f64 = f64::NAN;
        let mut r_3905: [f64; 4] = <[f64; 4]>::u();
        let mut a_3906: f64 = f64::NAN;
        let mut e_3907: f64 = f64::NAN;
        let mut j_3908: f64 = f64::NAN;
        let mut d_3909: i64 = 0;
        let mut xs_3910: i64 = 0;
        let mut x0_3911: f64 = f64::NAN;
        let mut x1_3912: f64 = f64::NAN;
        let mut sl_3913: f64 = f64::NAN;
        let mut n_3914: f64 = f64::NAN;
        let mut c_3915: Ta<f64> = <Ta<f64>>::u();
        let mut K_3916: f64 = f64::NAN;
        m_3900 = f_3894.m_.get();
        R_3901 = m_3900.rn_.get();
        c_3915 = f_3894.c_.get();
        K_3916 = (148.0 * m_3900.sx_.get());
        i_3902 = 0;;
        'l1: while (i_3902 < R_3901.len()) {
            r_3905 = R_3901.get(i_3902);;
            x0_3911 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[1]) } else { (r_3905[0] + 10.0) }) * m_3900.sx_.get());;
            x1_3912 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[0]) } else { (r_3905[1] + 10.0) }) * m_3900.sx_.get());;
            sl_3913 = (((if m_3900.fl_.get() { (-1) } else { 1 }) as f64) * r_3905[3]);;
            x_3903 = i64f(m::ceil(x0_3911));;
            'l2: while (((x_3903 as f64) < x1_3912) && ((x_3903 as f64) < K_3916)) {
                'c2: {
                    if (m_3900.by_.r().geti(x_3903) < 0) {
                        break 'c2;
                    }
                    e_3907 = ((m::min(m::min(1.0, ((((x_3903 as f64) - x0_3911) + 1.0) / (7.0 * m_3900.sx_.get()))), ((x1_3912 - (x_3903 as f64)) / (7.0 * m_3900.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3903 as f64) * 0.23) / m_3900.sx_.get()) + 7.0), ((f_3894.t_.get() * 0.14) + ((i_3902 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3903 as f64) * 0.7), ((f_3894.t_.get() * 0.3) + 20.0))))) * f_3894.rain_.get());;
                    if (e_3907 <= 0.02) {
                        break 'c2;
                    }
                    y_3904 = (m_3900.Y_.get() + (m_3900.by_.r().geti(x_3903) as f64));;
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
                    d_3909 = 0;;
                    'l3: while ((d_3909 as f64) < n_3914) {
                        'c3: {
                            xs_3910 = ((X_3898 + x_3903) - i64f(m::round(((((y_3904 + (d_3909 as f64)) - m_3900.Y_.get()) - (26.0 * m_3900.sy_.get())) * sl_3913))));;
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !tr(mask_3899.getf((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)))))) {
                                break 'c3;
                            }
                            a_3906 = (e_3907 * (1.0 - ((d_3909 as f64) / n_3914)));;
                            j_3908 = ((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)) * 3.0);;
                            { let t0 = j_3908; let t1 = buf_3895.getif(t0); let t2 = ((t1 as f64) + ((c_3915.get(6) - (buf_3895.getif(j_3908) as f64)) * a_3906)); buf_3895.setf(t0, t2);  };
                            { let t3 = (j_3908 + 1.0); let t4 = buf_3895.getif(t3); let t5 = ((t4 as f64) + ((c_3915.get(7) - (buf_3895.getif((j_3908 + 1.0)) as f64)) * a_3906)); buf_3895.setf(t3, t5);  };
                            { let t6 = (j_3908 + 2.0); let t7 = buf_3895.getif(t6); let t8 = ((t7 as f64) + ((c_3915.get(8) - (buf_3895.getif((j_3908 + 2.0)) as f64)) * a_3906)); buf_3895.setf(t6, t8);  };
                        }
                        d_3909 = d_3909 + 1;
                    }
                }
                x_3903 = x_3903 + 1;
            }
            i_3902 = i_3902 + 1;
        }
    }

    fn f_R_607(&self, sd_3923: f64, r_3934: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3923, (50 + { let o_ = r_3934.get(); r_3934.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S16>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S16>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S24> = <R<S24>>::u();
        let mut sd_3923: f64 = f64::NAN;
        let mut i_3924: i64 = 0;
        let mut k_3925: i64 = 0;
        let mut x_3926: i64 = 0;
        let mut y_3927: f64 = f64::NAN;
        let mut y0_3928: f64 = f64::NAN;
        let mut g_3929: f64 = f64::NAN;
        let mut n_3930: i64 = 0;
        let mut d_3931: i64 = 0;
        let mut v_3932: f64 = f64::NAN;
        let mut run_3933: f64 = f64::NAN;
        let r_3934 = Cell::new(0);
        let mut bn_3935: i64 = 0;
        let mut bx_3936: f64 = f64::NAN;
        let mut by_3937: f64 = f64::NAN;
        let mut len_3938: f64 = f64::NAN;
        let mut ok_3939: i64 = 0;
        let mut S_3940: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3941: i64 = 0;
        let mut best_3942: i64 = 0;
        let mut bo_3943: f64 = f64::NAN;
        let mut xx_3944: f64 = f64::NAN;
        let mut lean_3945: f64 = f64::NAN;
        let mut lean_2_8465: f64 = f64::NAN;
        let mut run_2_8466: i64 = 0;
        let mut x_3_8468: i64 = 0;
        let mut k_3_8470: i64 = 0;
        let mut k_4_8471: f64 = f64::NAN;
        let mut k_5_8472: i64 = 0;
        let mut k_6_8473: i64 = 0;
        let mut k_7_8474: i64 = 0;
        let mut y0_3_8476: f64 = f64::NAN;
        let mut g_3_8478: f64 = f64::NAN;
        let mut n_3_8480: f64 = f64::NAN;
        let mut y_3_8483: f64 = f64::NAN;
        let mut y_4_8484: i64 = 0;
        let mut v_3_8486: f64 = f64::NAN;
        let mut v_4_8487: f64 = f64::NAN;
        let mut xx_2_8488: f64 = f64::NAN;
        let mut d_2_8489: i64 = 0;
        let mut i_3_8491: i64 = 0;
        let mut bn_3_8493: i64 = 0;
        m_3922 = f_3917.m_.get();
        sd_3923 = ((f_3917.id_.get() + (f_3917.storm_.get() * 31.0)) + (f_3917.nb_.get() * 7.0));
        r_3934.set(0);
        S_3940 = Arr::<[f64; 3]>::of(vec![]);
        best_3942 = (-1);
        bo_3943 = -1.0;
        f_3917.pn_.set(0.0);;
        f_3917.bid_.set(f_3917.nb_.get());;
        lean_3945 = ((f_3917.free_.get()[0] + f_3917.free_.get()[1]) / 2.0);;
        run_3933 = (((f_3917.free_.get()[1] - f_3917.free_.get()[0]) * 0.5) + 6.0);;
        tr_3941 = 0;;
        'l1: while (tr_3941 < 18) {
            'c1: {
                x_3926 = i64f(m::round((lean_3945 + (((self.f_R_607(sd_3923, &r_3934) * 2.0) - 1.0) * run_3933))));;
                if (((x_3926 as f64) < (f_3917.x0_.get() + 4.0)) || ((x_3926 as f64) > (f_3917.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3925 = (x_3926 - X_3918);;
                if (((k_3925 < 0) || ((k_3925 as f64) >= m_3922.w_.get())) || (m_3922.by_.r().geti(k_3925) < 0)) {
                    break 'c1;
                }
                y0_3928 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3925) as f64));;
                g_3929 = self.f_gnd_603(&f_3917, x_3926);;
                ok_3939 = { let a_ = 0; n_3930 = a_; a_ };;
                y_3927 = y0_3928;;
                'l2: while (y_3927 < g_3929) {
                    n_3930 = n_3930 + 1;
                    if (!mask_3921.clone().some() || ((tr(mask_3921.getf(((y_3927 * bw_3919) + (x_3926 as f64)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0))))) {
                        ok_3939 = ok_3939 + 1;
                    }
                    y_3927 = y_3927 + 1.0;
                }
                if (n_3930 < 4) {
                    break 'c1;
                }
                v_3932 = (((((ok_3939 as f64) / (n_3930 as f64)) + (0.35 * m::min(1.0, (((m_3922.by_.r().geti(k_3925) - m_3922.ty_.r().geti(k_3925)) as f64) / (17.0 * m_3922.sy_.get()))))) - ((0.25 * m::abs(((x_3926 as f64) - f_3917.px_.get()))) / (f_3917.x1_.get() - f_3917.x0_.get()))) + (0.1 * self.f_R_607(sd_3923, &r_3934)));;
                if ((((ok_3939 as f64) / (n_3930 as f64)) > 0.6) && (v_3932 > bo_3943)) {
                    bo_3943 = v_3932;;
                    best_3942 = x_3926;;
                }
            }
            tr_3941 = tr_3941 + 1;
        }
        if (best_3942 < 0) {
            return;
        }
        x_3_8468 = best_3942;;
        k_3_8470 = (x_3_8468 - X_3918);;
        y0_3_8476 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8470) as f64));;
        g_3_8478 = self.f_gnd_603(&f_3917, x_3_8468);;
        f_3917.bx_.set((x_3_8468 as f64));;
        f_3917.by_.set(y0_3_8476);;
        n_3_8480 = (g_3_8478 - y0_3_8476);;
        lean_2_8465 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8486 = 0.0;;
        run_2_8466 = 0;;
        xx_3944 = (x_3_8468 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8483 = (y0_3_8476 - 3.0);;
        'l3: while (y_3_8483 < g_3_8478) {
            if ({ let o_ = run_2_8466; run_2_8466 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8468 as f64))) > (3.0 + (n_3_8480 * 0.2))) { (if (xx_3944 > (x_3_8468 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8471 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8486 = (((d_3931 as f64) * (if (k_4_8471 < 0.3) { 0.2 } else { (if (k_4_8471 < 0.65) { 0.5 } else { (if (k_4_8471 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8465);;
                run_2_8466 = (if ((v_3_8486 * v_3_8486) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8486), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8472 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8483, (if (y_3_8483 < y0_3_8476) { (0.35 + (0.2 * ((y_3_8483 - y0_3_8476) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8472 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8472 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8472) {
                    self.f_put_606(bn_3935, y_3_8483, (if (y_3_8483 < y0_3_8476) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8472 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8483, v_3_8486]);
            y_3_8483 = y_3_8483 + 1.0;
        }
        bn_3_8493 = (if (n_3_8480 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8491 = 0;;
        'l5: while (i_3_8491 < bn_3_8493) {
            'c5: {
                k_6_8473 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8491 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8493 as f64))) * n_3_8480))));;
                if (k_6_8473 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8473)[0];;
                by_3937 = S_3940.at(k_6_8473)[1];;
                d_2_8489 = (if ((i_3_8491 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8489 = (-d_2_8489);;
                }
                len_3938 = m::min(((g_3_8478 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8480)))) as f64));;
                v_4_8487 = ((d_2_8489 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8488 = (bx_3936 + (d_2_8489 as f64));;
                y_4_8484 = 1;;
                'l6: while ((y_4_8484 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8488)), (by_3937 + (y_4_8484 as f64)), (0.72 - ((0.5 * (y_4_8484 as f64)) / len_3938)), &f_3917);
                    k_7_8474 = i64f(m::round(xx_2_8488));;
                    xx_2_8488 = (xx_2_8488 + (v_4_8487 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8488)) - k_7_8474)).abs() > 1) && ((y_4_8484 as f64) < len_3938)) {
                        self.f_put_606((k_7_8474 + d_2_8489), (by_3937 + (y_4_8484 as f64)), (0.66 - ((0.5 * (y_4_8484 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8484 = y_4_8484 + 1;
                }
            }
            i_3_8491 = i_3_8491 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S16>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7164: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_7164 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7164; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7164) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7164 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7164 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7164 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7164 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S16>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: &Arr<f64>, mask_3957: &Arr<f64>) {
        let mut i_3958: i64 = 0;
        let mut x_3959: i64 = 0;
        let mut y_3960: i64 = 0;
        let mut a_3961: f64 = f64::NAN;
        let mut k_3963: i64 = 0;
        let mut b_3964: f64 = f64::NAN;
        let mut core_3965: f64 = f64::NAN;
        let mut hr_3966: f64 = f64::NAN;
        let mut hg_3967: i64 = 0;
        let mut hb_3968: f64 = f64::NAN;
        let mut q_3969: f64 = f64::NAN;
        let mut q_2_8501: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956.get(1)));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956.get(1)));
        if !same(f_3951.bid_.get(), f_3951.nb_.get()) {
            self.f_forge_605(&f_3951, X_3955, bw_3953, bh_3954, &mask_3957);
        }
        k_3963 = 0;;
        'l1: while (k_3963 < 2) {
            i_3958 = 0;;
            'l2: while ((i_3958 as f64) < f_3951.pn_.get()) {
                x_3959 = f_3951.pp_.r().geti((i_3958 * 2));;
                y_3960 = f_3951.pp_.r().geti(((i_3958 * 2) + 1));;
                a_3961 = f_3951.pa_.r().get(i_3958);;
                if !(k_3963 != 0) {
                    q_3969 = (((0.3 * b_3964) * a_3961) * a_3961);;
                    if (q_3969 > 0.02) {
                        self.f_dot_609((x_3959 - 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                        self.f_dot_609((x_3959 + 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                    }
                } else {
                    q_2_8501 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8501)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8501)), (hb_3968 + ((246.0 - hb_3968) * q_2_8501)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S16>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: &Arr<f64>, sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S24> = <R<S24>>::u();
        let mut c_3986: Ta<f64> = <Ta<f64>>::u();
        let mut w_3987: f64 = f64::NAN;
        let mut h_3988: f64 = f64::NAN;
        let mut X_3989: i64 = 0;
        let mut Y_3990: f64 = f64::NAN;
        let mut x_3991: f64 = f64::NAN;
        let mut y_3992: i64 = 0;
        let mut p_3993: f64 = f64::NAN;
        let mut a_3994: f64 = f64::NAN;
        let mut v_3995: f64 = f64::NAN;
        let mut g_3996: f64 = f64::NAN;
        let mut i_3997: i64 = 0;
        let mut j_3998: f64 = f64::NAN;
        let mut k_3999: f64 = f64::NAN;
        let mut q_4000: f64 = f64::NAN;
        let mut n_4001: f64 = f64::NAN;
        let mut H_4002: f64 = f64::NAN;
        let mut xa_4003: f64 = f64::NAN;
        let mut xb_4004: f64 = f64::NAN;
        let mut F_4005: f64 = f64::NAN;
        let mut e_4006: i64 = 0;
        let mut Z_4007: f64 = f64::NAN;
        let mut E_4008: R<S25> = <R<S25>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8503: f64 = f64::NAN;
        let mut R_2_8504: f64 = f64::NAN;
        let mut x_3_8507: f64 = f64::NAN;
        let mut x_4_8508: f64 = f64::NAN;
        let mut v_3_8510: f64 = f64::NAN;
        let mut v_4_8511: f64 = f64::NAN;
        let mut v_5_8512: f64 = f64::NAN;
        let mut v_6_8513: f64 = f64::NAN;
        let mut v_7_8514: f64 = f64::NAN;
        let mut v_8_8515: f64 = f64::NAN;
        let mut y_3_8517: f64 = f64::NAN;
        let mut y_4_8518: f64 = f64::NAN;
        let mut E_2_8520: R<S25> = <R<S25>>::u();
        let mut q_2_8521: f64 = f64::NAN;
        let mut p_3_8523: f64 = f64::NAN;
        let mut j_3_8526: f64 = f64::NAN;
        let mut i_3_8530: f64 = f64::NAN;
        m_3985 = f_3977.m_.get();
        c_3986 = f_3977.c_.get();
        e_4006 = 0;
        Z_4007 = m::min(1.0, (f_3977.sl_.get() * 7.0));
        lv_4012 = f_3977.levels_.get();
        if (!tr(f_3977.on_.get()) || !m_3985.clone().some()) {
            return;
        }
        w_3987 = m_3985.w_.get();;
        h_3988 = m_3985.h_.get();;
        L_4009 = m_3985.L_.r().get(0);;
        M_4010 = m_3985.L_.r().get(1);;
        X_3989 = i64f(m::round(f_3977.X_.get()));;
        Y_3990 = m_3985.Y_.get();;
        self.f_ramp_602(&f_3977, &hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, &hw_3981);
        hz_4013 = (if sky_3982.clone().some() { sky_3982.get((sky_3982.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3977.rain_.get() > 0.0) {
            self.f_rain_604(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &mask_3984);
        }
        F_4005 = f_3977.flash_.get();;
        if (F_4005 > 0.01) {
            R_4011 = ((15.0 * m_3985.sx_.get()) + 2.0);;
            x_3991 = (-L_4009);;
            'l1: while (x_3991 < (w_3987 + M_4010)) {
                v_3995 = (((x_3991 + (X_3989 as f64)) - f_3977.fx_.get()) / R_4011);;
                m_3985.gx_.r().setf((x_3991 + 50.0), m::exp(((-v_3995) * v_3995)));;
                x_3991 = x_3991 + 1.0;
            }
            R_2_8504 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8510 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8504);;
                if (v_3_8510 > 0.0) {
                    v_3_8510 = (v_3_8510 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8510) * v_3_8510)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8517 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8517 < h_3988) && ((y_3_8517 + Y_3990) < f_3977.y1_.get())) && ((y_3_8517 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8517 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8507 = xa_4003;;
            'l4: while (x_3_8507 < xb_4004) {
                'c4: {
                    e_2_8503 = 0.0;;
                    if ((x_3_8507 < 0.0) || (x_3_8507 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8507 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8507 < 0.0) { (((y_3_8517 * L_4009) - 1.0) - x_3_8507) } else { (((y_3_8517 * M_4010) + x_3_8507) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8503 = E_4008.m_.r().getf((if (x_3_8507 < 0.0) { (-1.0 - x_3_8507) } else { (x_3_8507 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8517 * w_3987) + x_3_8507);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8507 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8507));;
                            } else {
                                if (x_3_8507 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8507 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8517 + Y_3990) * bw_3979) + x_3_8507) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8511 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8503 != 0.0) {
                        v_4_8511 = (v_4_8511 + ((E_4008.v_.r().getf(q_4000) - v_4_8511) * e_2_8503));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8507 + 50.0)) * m_3985.gy_.r().getf(y_3_8517));;
                        v_4_8511 = (v_4_8511 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8511))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8512 = ((((i64f(m::floor(((v_4_8511 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8512 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8512 = 7.99;;
                        }
                        k_3999 = (v_5_8512 - ((i32f(v_5_8512) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8512) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8511) | i32i(0));;
                        v_4_8511 = (v_4_8511 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8511 } else { (if (v_4_8511 > 0.68) { ((v_4_8511 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3997 > 7) && (F_4005 == 0.0)) {
                        i_3997 = 7;;
                        k_3999 = 0.0;;
                    } else {
                        if (i_3997 > 8) {
                            i_3997 = 9;;
                            k_3999 = 0.0;;
                        }
                    }
                    q_4000 = ((i_3997 * 3) as f64);;
                    j_3998 = (j_3998 * 3.0);;
                    n_4001 = (H_4002 * (1.0 - g_3996));;
                    v_6_8513 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8513 = (v_6_8513 + ((hz_4013.get(0) - v_6_8513) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8513 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8514 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8514 = (v_7_8514 + ((hz_4013.get(1) - v_7_8514) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8514 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8515 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8515 = (v_8_8515 + ((hz_4013.get(2) - v_8_8515) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8515 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8507 = x_3_8507 + 1.0;
            }
            y_3_8517 = y_3_8517 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8518 = f_3977.y0_.get();;
            'l5: while (y_4_8518 < Y_3990) {
                x_4_8508 = f_3977.x0_.get();;
                'l6: while (x_4_8508 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8523 = (x_4_8508 - (X_3989 as f64));;
                        if ((p_3_8523 < (-L_4009)) || (p_3_8523 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8523 < 0.0) || (p_3_8523 >= w_3987)) {
                            E_2_8520 = m_3985.en_.r().get((if (p_3_8523 < 0.0) { 0 } else { 1 }));;
                            q_2_8521 = (if (p_3_8523 < 0.0) { (-1.0 - p_3_8523) } else { (p_3_8523 - w_3987) });;
                            if ((E_2_8520.k_.r().getf(q_2_8521) * m_3985.a_.r().get(E_2_8520.p_.r().getif(q_2_8521))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8523) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8526 = (((y_4_8518 * bw_3979) + x_4_8508) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8526 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8530 = (((Y_3990 * bw_3979) + x_4_8508) * 3.0);;
                        buf_3978.setif(j_3_8526, buf_3978.getif(i_3_8530));;
                        buf_3978.setif((j_3_8526 + 1.0), buf_3978.getif((i_3_8530 + 1.0)));;
                        buf_3978.setif((j_3_8526 + 2.0), buf_3978.getif((i_3_8530 + 2.0)));;
                    }
                    x_4_8508 = x_4_8508 + 1.0;
                }
                y_4_8518 = y_4_8518 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &hw_3981, &mask_3984);
        }
    }

    fn f_lidOf_920(&self, G_6521: &R<S10>) {
        let mut g_6522: Ta<f64> = <Ta<f64>>::u();
        let mut S_6523: R<S18> = <R<S18>>::u();
        let mut c0_6524: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6525: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6526: i64 = 0;
        let mut x_6527: i64 = 0;
        let mut y_6528: i64 = 0;
        let mut u_6529: i64 = 0;
        let mut q_6530: f64 = f64::NAN;
        let mut n_6531: i64 = 0;
        let mut tl_6532: i64 = 0;
        let mut a_6533: i64 = 0;
        let mut f_6534: Ta<u8> = <Ta<u8>>::u();
        let mut i_2_9574: i64 = 0;
        let mut a_2_9578: Arr<f64> = <Arr<f64>>::u();
        g_6522 = G_6521.g_.get();
        S_6523 = self.g_MS_6312.r().d[11].get();
        c0_6524 = self.f_mix_4(&G_6521.s0_.get(), &Arr::of(vec![16.0, 24.0, 32.0]), 0.15);
        sc_6525 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        q_6530 = ((-(1.0 - g_6522.get(8))) * 26.0);
        n_6531 = i64f(m::floor((self.g_ST_6283.r().dr_.get() * 0.8)));
        f_6534 = self.g_fb_5.clone();
        i_6526 = 1;;
        'l1: while (i_6526 < 5) {
            { let t0 = i_6526; let t1 = self.f_mix_4(&self.f_mix_4(&c0_6524, &G_6521.s1_.get(), vg(&([0.0, 0.04, 0.12, 0.22, 0.36]), i_6526)), &Arr::of(vec![232.0, 224.0, 255.0]), (G_6521.fl_.get() * 0.4)); sc_6525.set(t0, t1); };
            i_6526 = i_6526 + 1;
        }
        x_6527 = 9;;
        'l2: while (x_6527 < 101) {
            u_6529 = ((x_6527 + n_6531) % 160);;
            tl_6532 = i64f(m::round((q_6530 + (((100 - x_6527) as f64) * 0.06))));;
            if (tl_6532 > 0) {
                self.f_vl_619_0(x_6527, 2, tl_6532, &sc_6525.get(2), f64::NAN);
            }
            y_6528 = 0;;
            'l3: while (y_6528 < 24) {
                a_6533 = S_6523.a_.r().geti(((y_6528 * 160) + u_6529));;
                if (((a_6533 != 0) && ((y_6528 + tl_6532) >= 0)) && (((y_6528 + 2) + tl_6532) < 24)) {
                    i_2_9574 = (((((y_6528 + 2) + tl_6532) * 128) + x_6527) * 3);;
                    a_2_9578 = sc_6525.get(a_6533);;
                    f_6534.set(i_2_9574, a_2_9578.get(0));;
                    f_6534.set((i_2_9574 + 1), a_2_9578.get(1));;
                    f_6534.set((i_2_9574 + 2), a_2_9578.get(2));;
                }
                y_6528 = y_6528 + 1;
            }
            x_6527 = x_6527 + 1;
        }
    }

    fn f_hyp_901_0(&self, a_6405: i64, b_6406: i64) -> f64 {
        return m::sqrt((((a_6405 * a_6405) + (b_6406 * b_6406)) as f64));
    }

    fn f_px_616_0(&self, x_4085: i64, y_4086: i64, c_4087: [f64; 3], a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087;
        let mut i_4089: i64 = 0;
        let mut x_2_8532: i64 = 0;
        let mut y_2_8533: i64 = 0;
        x_2_8532 = self.f_fl__615((x_4085 as f64));;
        y_2_8533 = self.f_fl__615((y_4086 as f64));;
        if (((((x_2_8532 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8532 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8533 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8533 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8533 * 128) + x_2_8532) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087[0]);;
            l_g_fb_5.set((i_4089 + 1), c_4087[1]);;
            l_g_fb_5.set((i_4089 + 2), c_4087[2]);;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087[0] - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087[1] - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087[2] - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_heavens_921(&self, G_6535: &R<S10>) {
        let mut g_6536: Ta<f64> = <Ta<f64>>::u();
        let mut x_6537: f64 = f64::NAN;
        let mut y_6538: f64 = f64::NAN;
        let mut i_6539: i64 = 0;
        let mut q_6540: f64 = f64::NAN;
        let mut S_6541: R<S17> = <R<S17>>::u();
        let mut a_6542: f64 = f64::NAN;
        let mut clr_6543: f64 = f64::NAN;
        let mut w_6544: Arr<f64> = <Arr<f64>>::u();
        let mut m_6545: Arr<f64> = <Arr<f64>>::u();
        let mut d_6546: Arr<f64> = <Arr<f64>>::u();
        let mut L_6547: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_9581: i64 = 0;
        let mut i_4_9582: i64 = 0;
        let mut i_5_9583: f64 = f64::NAN;
        let mut x_3_9585: i64 = 0;
        let mut x_4_9586: i64 = 0;
        let mut y_3_9588: f64 = f64::NAN;
        let mut y_4_9589: f64 = f64::NAN;
        let mut y_5_9590: i64 = 0;
        let mut q_3_9592: f64 = f64::NAN;
        let mut q_4_9593: f64 = f64::NAN;
        let mut q_5_9594: f64 = f64::NAN;
        let mut a_2_9595: f64 = f64::NAN;
        g_6536 = G_6535.g_.get();
        S_6541 = self.f_masses_912();
        clr_6543 = (G_6535.ni_.get() * self.f_clamp_2_0(((g_6536.get(0) * 1.6) - 0.5), 0, 1));
        if (clr_6543 > 0.02) {
            i_6539 = 0;;
            'l1: while (i_6539 < 26) {
                x_6537 = (((9 + 3) as f64) + (self.f_hsh_900_0(((i_6539 as f64) * 3.1)) * 86.0));;
                y_6538 = (4.0 + (self.f_hsh_900_0(((i_6539 as f64) * 7.7)) * 13.0));;
                q_6540 = self.f_hsh_900_0(((i_6539 as f64) * 1.9));;
                self.f_gp_902_0(x_6537, y_6538, 1, 1, &(if (q_6540 > 0.6) { Arr::of(vec![255.0, 244.0, 208.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), ((clr_6543 * (0.45 + (q_6540 * 0.5))) * (0.8 + (0.2 * m::sin(((self.g_TT_6280.get() * 0.8) + (i_6539 as f64)))))));
                i_6539 = i_6539 + 1;
            }
        }
        a_6542 = self.f_clamp_2_0((g_6536.get(0) * 1.6), 0, 1);;
        if (((a_6542 > 0.02) && (G_6535.du_.get() > 0.03)) && (G_6535.ni_.get() < 0.9)) {
            y_3_9588 = (19.0 + ((1.0 - G_6535.du_.get()) * self.f_lerp_3_1((-24), 14, self.f_clamp_2_0((G_6535.ni_.get() * 4.0), 0, 1))));;
            q_3_9592 = (G_6535.du_.get() * a_6542);;
            self.f_lite_904_0(74, y_3_9588, 40, 14, (q_3_9592 * 0.26), (G_6535.s1_.r().get(0) / 255.0), (G_6535.s1_.r().get(1) / 290.0), (G_6535.s1_.r().get(2) / 330.0));
            self.f_discAt_918_0(74, y_3_9588, &self.f_mix_4(&G_6535.bm_.get(), &Arr::of(vec![255.0, 254.0, 240.0]), 0.85), ((a_6542 * self.f_clamp_2_0((G_6535.du_.get() * 3.0), 0, 1)) * self.f_clamp_2_0((1.0 - (g_6536.get(9) * 1.6)), 0, 1)));
        }
        a_2_9595 = (self.f_clamp_2_0(((g_6536.get(0) * 3.0) - 0.3), 0, 1) * (1.0 - g_6536.get(9)));;
        if ((a_2_9595 > 0.02) && (G_6535.ni_.get() > 0.5)) {
            y_4_9589 = (16.0 + ((1.0 - G_6535.ni_.get()) * 30.0));;
            self.f_lite_904_1(76, y_4_9589, 17, 12, ((a_2_9595 * 0.4) * ((G_6535.ni_.get() * 2.0) - 1.0)), 0.6, 0.75, 1);
            self.f_discAt_918_0(76, y_4_9589, &Arr::of(vec![255.0, 248.0, 228.0]), a_2_9595);
            self.f_gp_902_1(74, (y_4_9589 - 1.0), 2, 2, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9595);
            self.f_gp_902_1(77, (y_4_9589 + 1.0), 2, 1, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9595);
        }
        if (g_6536.get(7) > 0.03) {
            i_3_9581 = 0;;
            'l2: while (i_3_9581 < 4) {
                x_3_9585 = 9;;
                'l3: while (x_3_9585 < 101) {
                    q_4_9593 = (m::sin((((((x_3_9585 as f64) + (self.g_ST_6283.r().dr_.get() * 0.8)) * 0.047) + ((i_3_9581 as f64) * 2.3)) + G_6535.pn_.get())) + (0.45 * m::sin(((((x_3_9585 as f64) + (self.g_ST_6283.r().dr_.get() * 0.5)) * 0.1) - ((i_3_9581 as f64) * 1.7)))));;
                    if (q_4_9593 > 0.0) {
                        self.f_vl_619_0(x_3_9585, i64f(m::round((((5 + (i_3_9581 * 4)) as f64) + (m::sin((((x_3_9585 as f64) * 0.06) + (i_3_9581 as f64))) * 0.8)))), (if (q_4_9593 > 0.8) { 2 } else { 1 }), &(if ((i_3_9581 % 2) != 0) { G_6535.skA_.get() } else { G_6535.skB_.get() }), ((g_6536.get(7) * 0.6) * m::min(1.0, (q_4_9593 * 2.2))));
                    }
                    x_3_9585 = x_3_9585 + 1;
                }
                i_3_9581 = i_3_9581 + 1;
            }
        }
        w_6544 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&G_6535.s1_.get(), &Arr::of(vec![255.0, 244.0, 224.0]), 0.35), G_6535.du_.get()), &self.f_mix_4(&G_6535.s1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.35), G_6535.ni_.get());
        m_6545 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![224.0, 236.0, 250.0]), &self.f_mix_4(&self.f_mix_4(&G_6535.s0_.get(), &G_6535.s1_.get(), 0.7), &Arr::of(vec![255.0, 156.0, 120.0]), 0.3), G_6535.du_.get()), &self.f_mix_4(&G_6535.s0_.get(), &G_6535.s1_.get(), 0.85), G_6535.ni_.get());
        d_6546 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![180.0, 200.0, 232.0]), &self.f_mix_4(&self.f_mix_4(&G_6535.s0_.get(), &G_6535.s1_.get(), 0.4), &Arr::of(vec![200.0, 112.0, 136.0]), 0.3), G_6535.du_.get()), &self.f_mix_4(&G_6535.s0_.get(), &G_6535.s1_.get(), 0.55), G_6535.ni_.get());
        L_6547 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), w_6544.clone(), m_6545.clone(), d_6546.clone(), self.f_mix_4(&d_6546, &G_6535.s0_.get(), 0.3)]);
        i_4_9582 = 0;;
        'l4: while (i_4_9582 < self.g_CLD_6319.len()) {
            self.f_cloud_919(&G_6535, &S_6541, i_4_9582, &L_6547);
            i_4_9582 = i_4_9582 + 1;
        }
        if tr(self.g_ST_6283.r().sfr_.r().on_.get()) {
            self.g_SHW_6322.set(0, G_6535.dy_.get());;
            self.g_SHW_6322.set(1, G_6535.du_.get());;
            self.g_SHW_6322.set(2, G_6535.ni_.get());;
            self.f_draw_610(&self.g_ST_6283.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_SHW_6322, &Arr::<Arr<f64>>::of(vec![G_6535.s0_.get(), G_6535.s1_.get()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6536.get(8) > 0.03) {
            self.f_lidOf_920(&G_6535);
        }
        q_5_9594 = G_6535.bow_.get();;
        if (q_5_9594 > 0.02) {
            y_5_9590 = 3;;
            'l5: while (y_5_9590 < 26) {
                x_4_9586 = 9;;
                'l6: while (x_4_9586 < 62) {
                    i_5_9583 = (self.f_hyp_901_0((x_4_9586 - 36), (y_5_9590 - 34)) - 23.0);;
                    if ((i_5_9583 >= 0.0) && (i_5_9583 < 6.0)) {
                        self.f_px_616_0(x_4_9586, y_5_9590, (Arr::<[f64; 3]>::of(vec![[168.0, 120.0, 240.0], [88.0, 160.0, 248.0], [96.0, 216.0, 144.0], [255.0, 240.0, 128.0], [255.0, 176.0, 88.0], [255.0, 112.0, 112.0]])).get((i32f(i_5_9583) | i32i(0))), (q_5_9594 * 0.55));
                    }
                    x_4_9586 = x_4_9586 + 1;
                }
                y_5_9590 = y_5_9590 + 1;
            }
        }
    }

    fn f_px_616_1(&self, x_4085: f64, y_4086: f64, c_4087: [f64; 3], a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087;
        let mut i_4089: i64 = 0;
        let mut x_2_8532: i64 = 0;
        let mut y_2_8533: i64 = 0;
        x_2_8532 = self.f_fl__615(x_4085);;
        y_2_8533 = self.f_fl__615(y_4086);;
        if (((((x_2_8532 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8532 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8533 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8533 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8533 * 128) + x_2_8532) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087[0]);;
            l_g_fb_5.set((i_4089 + 1), c_4087[1]);;
            l_g_fb_5.set((i_4089 + 2), c_4087[2]);;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087[0] - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087[1] - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087[2] - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_shoot_922(&self, G_6548: &R<S10>) {
        let mut p_6549: f64 = f64::NAN;
        let mut n_6550: i64 = 0;
        let mut q_6551: f64 = f64::NAN;
        let mut a_6552: f64 = f64::NAN;
        let mut i_6553: i64 = 0;
        let mut x_6554: f64 = f64::NAN;
        p_6549 = ((self.g_TT_6280.get() + 9.0) / 19.0);
        n_6550 = i64f(m::floor(p_6549));
        q_6551 = ((p_6549 - (n_6550 as f64)) * 19.0);
        a_6552 = (G_6548.ni_.get() * self.f_clamp_2_0(((G_6548.g_.r().get(0) * 4.0) - 3.0), 0, 1));
        if ((q_6551 > 0.9) || (a_6552 < 0.1)) {
            return;
        }
        x_6554 = (26.0 + (self.f_hsh_900_1(n_6550) * 16.0));;
        i_6553 = 0;;
        'l1: while (i_6553 < 9) {
            self.f_px_616_1(((x_6554 + (q_6551 * 22.0)) - (i_6553 as f64)), (5.0 + (((q_6551 * 22.0) - (i_6553 as f64)) * 0.35)), [232.0, 240.0, 255.0], ((a_6552 * (1.0 - ((i_6553 as f64) / 9.0))) * m::min(1.0, ((0.9 - q_6551) * 4.0))));
            i_6553 = i_6553 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_O_916(&self, h_6495: &Arr<f64>, d_6496: f64) -> Arr<f64> {
        let mut z_6497: Sym = Sym(0);
        let mut m_6498: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6499: Arr<f64> = <Arr<f64>>::u();
        let mut i_6500: i64 = 0;
        let mut r_6501: Arr<f64> = <Arr<f64>>::u();
        let mut k_6502: f64 = f64::NAN;
        let mut v_2_9569: Arr<f64> = <Arr<f64>>::u();
        z_6497 = self.st.cat(self.st.hex(&h_6495.clone().arr3()), self.st.num(d_6496));
        m_6498 = self.g_G0_6284.r().mO_.get();
        v_6499 = m_6498.get((z_6497.0 as f64));
        if v_6499.clone().some() {
            return v_6499.clone();
        }
        v_2_9569 = self.f_C_1(&h_6495);;
        r_6501 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        k_6502 = self.f_clamp_2_3(({ let t0 = d_6496; if tr(t0) { t0 } else { 0.0 } } * (0.12 + (self.g_G0_6284.r().g_.r().get(6) * 2.0))), 0, 0.95);;
        i_6500 = 0;;
        'l1: while (i_6500 < 3) {
            r_6501.set(i_6500, m::min(255.0, (((((v_2_9569.get(i_6500) * self.g_G0_6284.r().lt_.r().get(i_6500)) / 200.0) + (self.g_G0_6284.r().fl_.get() * 24.0)) * (1.0 - k_6502)) + (self.g_G0_6284.r().s1_.r().get(i_6500) * k_6502))));;
            i_6500 = i_6500 + 1;
        }
        return { let t1 = z_6497; let t2 = r_6501.clone(); m_6498.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_land_926(&self, G_6570: &R<S10>) {
        let mut g_6571: Ta<f64> = <Ta<f64>>::u();
        let mut f_6572: Ta<u8> = <Ta<u8>>::u();
        let mut x_6573: i64 = 0;
        let mut y_6574: i64 = 0;
        let mut k_6575: i64 = 0;
        let mut i_6576: i64 = 0;
        let mut c_6577: Arr<f64> = <Arr<f64>>::u();
        let mut e_6578: i64 = 0;
        let mut L_6579: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sn_6580: f64 = f64::NAN;
        let mut sl_6581: f64 = f64::NAN;
        let mut hv_6582: f64 = f64::NAN;
        let mut fl_6583: f64 = f64::NAN;
        let mut fg_6584: f64 = f64::NAN;
        let mut wh_6585: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6586: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6587: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6588: Arr<f64> = <Arr<f64>>::u();
        let mut v_6589: f64 = f64::NAN;
        let mut pd_6590: f64 = f64::NAN;
        let mut wt_6591: Arr<f64> = <Arr<f64>>::u();
        let mut gm_6595: Arr<f64> = <Arr<f64>>::u();
        let mut gy_6596: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9616: i64 = 0;
        let mut i_4_9617: i64 = 0;
        g_6571 = G_6570.g_.get();
        f_6572 = self.g_fb_5.clone();
        L_6579 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        sn_6580 = self.f_clamp_2_0(((g_6571.get(4) * 1.4) - 0.2), 0, 1);
        sl_6581 = g_6571.get(5);
        hv_6582 = g_6571.get(2);
        fl_6583 = g_6571.get(11);
        fg_6584 = g_6571.get(6);
        wh_6585 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15);
        w2_6586 = self.f_O_916(&Arr::of(vec![216.0, 228.0, 250.0]), 0.15);
        w3_6587 = self.f_O_916(&Arr::of(vec![192.0, 208.0, 240.0]), 0.15);
        hz_6588 = self.f_mix_4(&G_6570.hf_.get(), &G_6570.s1_.get(), (0.1 + (fg_6584 * 0.85)));
        pd_6590 = (G_6570.pw_.get() * (0.36 - (0.1 * G_6570.ni_.get())));
        wt_6591 = self.f_mix_4(&self.f_mix_4(&G_6570.s0_.get(), &G_6570.s1_.get(), 0.62), &G_6570.bm_.get(), 0.12);
        gm_6595 = self.f_mix_4(&G_6570.hm_.get(), &G_6570.s1_.get(), (fg_6584 * 0.72));
        gy_6596 = self.f_mix_4(&G_6570.gy_.get(), &G_6570.s1_.get(), (fg_6584 * 0.42));
        let _ = { let t0 = L_6579.clone(); t0.push(hz_6588.clone()); t0.push(self.f_mix_4(&hz_6588, &G_6570.s0_.get(), (0.1 * (1.0 - fg_6584)))); t0.push(self.f_mix_4(&hz_6588, &G_6570.bm_.get(), (0.35 * g_6571.get(0)))); t0.push(gm_6595.clone()); t0.push(self.f_mix_4(&gm_6595, &G_6570.gy_.get(), 0.5)); t0.push(self.f_O_916(&Arr::of(vec![252.0, 216.0, 128.0]), 0.38)); t0.push(self.f_O_916(&Arr::of(vec![236.0, 188.0, 100.0]), 0.38)); t0.push(gy_6596.clone()); t0.push(self.f_mix_4(&gy_6596, &G_6570.hm_.get(), 0.42)); t0.push(self.f_O_916(&Arr::of(vec![248.0, 220.0, 180.0]), 0.2)); t0.push(self.f_mix_4(&gm_6595, &self.f_O_916(&Arr::of(vec![60.0, 140.0, 108.0]), 0.3), 0.45)); t0.push(self.f_mix_4(&gy_6596, &G_6570.bm_.get(), 0.16)); t0.len() };
        if (sn_6580 > 0.0) {
            i_6576 = 3;;
            'l1: while (i_6576 < 13) {
                { let t1 = i_6576; let t2 = self.f_mix_4(&L_6579.get(i_6576), &(if ((i_6576 == 10) || (i_6576 == 7)) { w3_6587.clone() } else { (if (i_6576 == 11) { w3_6587.clone() } else { (if (((i_6576 == 9) || (i_6576 == 12)) || (i_6576 == 5)) { w2_6586.clone() } else { wh_6585.clone() }) }) }), ((sn_6580 * (if (i_6576 == 11) { 0.6 } else { 0.93 })) * (1.0 - (fg_6584 * 0.5)))); L_6579.set(t1, t2); };
                i_6576 = i_6576 + 1;
            }
        }
        if (G_6570.fl_.get() > 0.01) {
            i_3_9616 = 1;;
            'l2: while (i_3_9616 < 13) {
                { let t3 = i_3_9616; let t4 = self.f_mix_4(&L_6579.get(i_3_9616), &Arr::of(vec![240.0, 228.0, 255.0]), (G_6570.fl_.get() * 0.14)); L_6579.set(t3, t4); };
                i_3_9616 = i_3_9616 + 1;
            }
        }
        y_6574 = 0;;
        'l3: while (y_6574 < 22) {
            x_6573 = 9;;
            'l4: while (x_6573 < 101) {
                'c4: {
                    e_6578 = ((y_6574 * 128) + x_6573);;
                    k_6575 = self.g_LND_6325.r().geti(e_6578);;
                    if !(k_6575 != 0) {
                        break 'c4;
                    }
                    c_6577 = L_6579.get(k_6575);;
                    i_4_9617 = ((((y_6574 + 15) * 128) + x_6573) * 3);;
                    if ((k_6575 > 3) && (((sl_6581 > 0.05) && (self.g_SLU_6327.r().get(e_6578) < (sl_6581 * 0.5))) || ((hv_6582 > 0.05) && (self.g_SLU_6327.r().get(e_6578) < (hv_6582 * 0.42))))) {
                        c_6577 = (if (k_6575 == 10) { w2_6586.clone() } else { wh_6585.clone() });;
                    }
                    v_6589 = 1.0;;
                    if (pd_6590 > 0.02) {
                        v_6589 = (1.0 - (pd_6590 * self.f_clamp_2_0(((m::abs((((x_6573 as f64) - G_6570.pool_.get()) - (((y_6574 - 8) as f64) * 1.2))) - 13.0) / 6.0), 0, 1)));;
                    }
                    f_6572.set(i_4_9617, (c_6577.get(0) * v_6589));;
                    f_6572.set((i_4_9617 + 1), (c_6577.get(1) * v_6589));;
                    f_6572.set((i_4_9617 + 2), (c_6577.get(2) * v_6589));;
                }
                x_6573 = x_6573 + 1;
            }
            y_6574 = y_6574 + 1;
        }
    }

    fn f_banks_936(&self, G_6719: &R<S10>, y0_6720: i64, n_6721: i64, sp_6722: i64) {
        let mut a_6723: f64 = f64::NAN;
        let mut i_6724: i64 = 0;
        let mut x_6725: i64 = 0;
        let mut q_6726: f64 = f64::NAN;
        let mut y_6727: i64 = 0;
        a_6723 = G_6719.g_.r().get(6);
        if (a_6723 < 0.2) {
            return;
        }
        i_6724 = 0;;
        'l1: while (i_6724 < n_6721) {
            x_6725 = 9;;
            'l2: while (x_6725 < 101) {
                q_6726 = (m::sin(((((x_6725 as f64) + ((self.g_TT_6280.get() * (sp_6722 as f64)) * (1.0 + ((i_6724 as f64) * 0.3)))) * 0.06) + ((i_6724 as f64) * 2.4))) + (0.5 * m::sin(((((x_6725 as f64) - (self.g_TT_6280.get() * (sp_6722 as f64))) * 0.13) + (i_6724 as f64)))));;
                y_6727 = i64f(m::round((((y0_6720 + (i_6724 * 4)) as f64) + m::sin((((x_6725 as f64) * 0.05) + ((i_6724 * 2) as f64))))));;
                if (q_6726 > (-0.3)) {
                    self.f_vl_619_0(x_6725, y_6727, (if (q_6726 > 0.5) { 4 } else { 2 }), &G_6719.fogc_.get(), self.f_clamp_2_2((((a_6723 - 0.2) * (q_6726 + 0.3)) * 0.75), 0.0, 0.8));
                }
                x_6725 = x_6725 + 1;
            }
            i_6724 = i_6724 + 1;
        }
    }

    fn f_lb_903_0(&self, x0_6413: f64, y0_6414: f64, x1_6415: f64, y1_6416: f64, c_6417: &Arr<f64>, wd_6418: i64) {
        let mut n_6419: i64 = 0;
        let mut z_6420: i64 = 0;
        n_6419 = 1.max(i64f(m::round(m::max(m::abs((x1_6415 - x0_6413)), m::abs((y1_6416 - y0_6414))))));
        z_6420 = 0;
        'l1: while (z_6420 <= n_6419) {
            self.f_rect_617((i64f(m::round((x0_6413 + (((x1_6415 - x0_6413) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (i64f(m::round((y0_6414 + (((y1_6416 - y0_6414) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (wd_6418 as f64), (wd_6418 as f64), &c_6417, f64::NAN);
            z_6420 = z_6420 + 1;
        }
    }

    fn f_scl_5(&self, c_330: &Arr<f64>, k_331: f64) -> Arr<f64> {
        let mut c_2_7200: Arr<f64> = <Arr<f64>>::u();
        c_2_7200 = self.f_C_1(&c_330);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7200.get(0) * k_331))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7200.get(1) * k_331))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7200.get(2) * k_331))), 0, 255) as f64)]);
    }

    fn f_tree_932(&self, G_6657: &R<S10>, z_6658: &R<S27>) {
        let mut g_6659: Ta<f64> = <Ta<f64>>::u();
        let mut m_6660: R<S18> = <R<S18>>::u();
        let mut cx_6661: f64 = f64::NAN;
        let mut by_6662: f64 = f64::NAN;
        let mut d_6663: f64 = f64::NAN;
        let mut n_6664: f64 = f64::NAN;
        let mut L_6665: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6666: f64 = f64::NAN;
        let mut sn_6667: f64 = f64::NAN;
        let mut sl_6668: f64 = f64::NAN;
        let mut w_6669: f64 = f64::NAN;
        let mut f_6670: Ta<u8> = <Ta<u8>>::u();
        let mut sh_6671: f64 = f64::NAN;
        let mut tk_6672: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6673: Arr<f64> = <Arr<f64>>::u();
        let mut X_6674: i64 = 0;
        let mut Y_6675: i64 = 0;
        let mut k_6676: f64 = f64::NAN;
        let mut q_6677: f64 = f64::NAN;
        let mut a_6678: Arr<f64> = <Arr<f64>>::u();
        let mut v_6679: f64 = f64::NAN;
        let mut i3_6680: f64 = f64::NAN;
        let mut x0_6681: f64 = f64::NAN;
        let mut y0_6682: f64 = f64::NAN;
        let mut th_6683: i64 = 0;
        let mut pd_6684: f64 = f64::NAN;
        let mut sf_6685: f64 = f64::NAN;
        let mut i_2_9660: i64 = 0;
        let mut q_3_9662: i64 = 0;
        let mut a_3_9664: i64 = 0;
        let mut a_4_9665: Arr<f64> = <Arr<f64>>::u();
        g_6659 = G_6657.g_.get();
        m_6660 = self.g_MS_6312.r().dg(z_6658._0_.get());
        cx_6661 = z_6658._1_.get();
        by_6662 = z_6658._2_.get();
        d_6663 = z_6658._3_.get();
        n_6664 = z_6658._4_.get();
        L_6665 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        sn_6667 = self.f_clamp_2_2(((g_6659.get(4) * 1.3) - 0.15), 0.0, 1.0);
        sl_6668 = g_6659.get(5);
        w_6669 = g_6659.get(10);
        f_6670 = self.g_fb_5.clone();
        sh_6671 = ((m::sin(((self.g_ST_6283.r().swp_.get() * (0.8 + (n_6664 * 0.11))) + (n_6664 * 2.0))) * (0.25 + (w_6669 * 0.9))) - (((w_6669 * (1.0 + (2.6 * G_6657.gu_.get()))) * m_6660.h_.get()) / 13.0));
        tk_6672 = self.f_O_916(&Arr::of(vec![168.0, 124.0, 120.0]), d_6663);
        wh_6673 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), (d_6663 * 0.6));
        x0_6681 = (cx_6661 - ((i32f(m_6660.w_.get()) >> (1 & 31)) as f64));
        y0_6682 = ((by_6662 - m_6660.h_.get()) - ((i32f(m_6660.h_.get()) >> (2 & 31)) as f64));
        th_6683 = (if (m_6660.w_.get() > 12.0) { 2 } else { 1 });
        pd_6684 = (G_6657.pw_.get() * 0.34);
        sf_6685 = 1.0;
        if (pd_6684 > 0.02) {
            sf_6685 = (1.0 - (pd_6684 * self.f_clamp_2_0(((m::abs(((cx_6661 - G_6657.pool_.get()) - 10.0)) - 11.0) / 8.0), 0, 1)));;
        }
        i_6666 = ((y0_6682 + m_6660.h_.get()) - 4.0);;
        'l1: while (i_6666 < by_6662) {
            q_6677 = ((sh_6671 * 0.45) * m::pow(((by_6662 - i_6666) / (by_6662 - y0_6682)), 1.4));;
            self.f_gp_902_0((cx_6661 + q_6677), i_6666, th_6683, 1, &tk_6672, f64::NAN);
            i_6666 = i_6666 + 1.0;
        }
        if (th_6683 > 1) {
            self.f_lb_903_0(cx_6661, ((y0_6682 + m_6660.h_.get()) - 1.0), ((cx_6661 - 3.0) + (sh_6671 * 0.4)), ((y0_6682 + m_6660.h_.get()) - 4.0), &tk_6672, 1);
            self.f_lb_903_0((cx_6661 + 1.0), ((y0_6682 + m_6660.h_.get()) - 1.0), ((cx_6661 + 4.0) + (sh_6671 * 0.4)), ((y0_6682 + m_6660.h_.get()) - 4.0), &tk_6672, 1);
        }
        i_2_9660 = 0;;
        'l2: while (i_2_9660 < 4) {
            a_6678 = self.f_mix_4(&self.f_O_916(&self.g_LC_6340.get(i_2_9660), d_6663), &G_6657.bm_.get(), (if (i_2_9660 == 0) { (g_6659.get(0) * ((0.08 + (0.3 * G_6657.du_.get())) + (0.18 * G_6657.ni_.get()))) } else { 0.0 }));;
            let _ = L_6665.clone().push((if (sf_6685 < 1.0) { self.f_scl_5(&a_6678, sf_6685) } else { a_6678.clone() }));
            i_2_9660 = i_2_9660 + 1;
        }
        if (sn_6667 > 0.0) {
            {  let t0 = self.f_mix_4(&L_6665.get(1), &wh_6673, sn_6667); L_6665.set(1, t0); };
            {  let t1 = self.f_mix_4(&L_6665.get(2), &wh_6673, (sn_6667 * 0.55)); L_6665.set(2, t1); };
            {  let t2 = self.f_mix_4(&L_6665.get(3), &wh_6673, (sn_6667 * 0.15)); L_6665.set(3, t2); };
        } else {
            if (sl_6668 > 0.1) {
                {  let t3 = self.f_mix_4(&L_6665.get(1), &wh_6673, (sl_6668 * 0.6)); L_6665.set(1, t3); };
            }
        }
        Y_6675 = 0;;
        'l3: while ((Y_6675 as f64) < m_6660.h_.get()) {
            'c3: {
                v_6679 = ((Y_6675 as f64) + y0_6682);;
                if ((v_6679 < self.g_clip_6.y0_.get()) || (v_6679 >= self.g_clip_6.y1_.get())) {
                    break 'c3;
                }
                q_3_9662 = i64f(m::round(((sh_6671 * (1.0 - (((Y_6675 as f64) / m_6660.h_.get()) * 0.65))) + ((w_6669 * 0.5) * m::sin((((self.g_ST_6283.r().swp_.get() * 1.7) + ((Y_6675 as f64) * 0.4)) + n_6664))))));;
                X_6674 = 0;;
                'l4: while ((X_6674 as f64) < m_6660.w_.get()) {
                    'c4: {
                        a_3_9664 = m_6660.a_.r().getif((((Y_6675 as f64) * m_6660.w_.get()) + (X_6674 as f64)));;
                        if !(a_3_9664 != 0) {
                            break 'c4;
                        }
                        k_6676 = (((X_6674 as f64) + x0_6681) + (q_3_9662 as f64));;
                        if ((k_6676 < 9.0) || (k_6676 >= 101.0)) {
                            break 'c4;
                        }
                        a_4_9665 = L_6665.get(a_3_9664);;
                        i3_6680 = (((v_6679 * 128.0) + k_6676) * 3.0);;
                        f_6670.setf(i3_6680, a_4_9665.get(0));;
                        f_6670.setf((i3_6680 + 1.0), a_4_9665.get(1));;
                        f_6670.setf((i3_6680 + 2.0), a_4_9665.get(2));;
                    }
                    X_6674 = X_6674 + 1;
                }
            }
            Y_6675 = Y_6675 + 1;
        }
    }

    fn f_g__929(&self, i_6630: i64, G_6612: &R<S10>) -> f64 {
        return G_6612.g_.r().get(i_6630);
    }

    fn f_px_616_2(&self, x_4085: i64, y_4086: i64, c_4087: &Arr<f64>, a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087.clone();
        let mut i_4089: i64 = 0;
        let mut x_2_8532: i64 = 0;
        let mut y_2_8533: i64 = 0;
        x_2_8532 = self.f_fl__615((x_4085 as f64));;
        y_2_8533 = self.f_fl__615((y_4086 as f64));;
        if (((((x_2_8532 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8532 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8533 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8533 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8533 * 128) + x_2_8532) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087.get(0));;
            l_g_fb_5.set((i_4089 + 1), c_4087.get(1));;
            l_g_fb_5.set((i_4089 + 2), c_4087.get(2));;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087.get(0) - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087.get(1) - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087.get(2) - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_618_1(&self, x_4107: f64, y_4108: i64, w_4109: f64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, (y_4108 as f64), w_4109, 1.0, &c_4110, a_4111);
    }

    fn f_lb_903_1(&self, x0_6413: i64, y0_6414: i64, x1_6415: i64, y1_6416: i64, c_6417: &Arr<f64>, wd_6418: i64) {
        let mut n_6419: i64 = 0;
        let mut z_6420: i64 = 0;
        n_6419 = 1.max(((x1_6415 - x0_6413).abs()).max((y1_6416 - y0_6414).abs()));
        z_6420 = 0;
        'l1: while (z_6420 <= n_6419) {
            self.f_rect_617((i64f(m::round(((x0_6413 as f64) + ((((x1_6415 - x0_6413) * z_6420) as f64) / (n_6419 as f64))))) as f64), (i64f(m::round(((y0_6414 as f64) + ((((y1_6416 - y0_6414) * z_6420) as f64) / (n_6419 as f64))))) as f64), (wd_6418 as f64), (wd_6418 as f64), &c_6417, f64::NAN);
            z_6420 = z_6420 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4107: f64, y_4108: i64, w_4109: i64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, (y_4108 as f64), (w_4109 as f64), 1.0, &c_4110, a_4111);
    }

    fn f_lite_904_2(&self, cx_6421: i64, cy_6422: i64, rx_6423: f64, ry_6424: f64, g_6425: f64, r1_6426: i64, g1_6427: f64, b1_6428: f64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil(((cy_6422 as f64) - ry_6424))) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor(((cy_6422 as f64) + ry_6424))) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil(((cx_6421 as f64) - rx_6423))) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor(((cx_6421 as f64) + rx_6423))) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - (cy_6422 as f64)) / ry_6424);;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - (cx_6421 as f64)) / rx_6423);;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * (r1_6426 as f64)))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * b1_6428))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_lite_904_3(&self, cx_6421: i64, cy_6422: i64, rx_6423: i64, ry_6424: i64, g_6425: f64, r1_6426: i64, g1_6427: f64, b1_6428: f64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), ((cy_6422 - ry_6424) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6422 + ry_6424) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), ((cx_6421 - rx_6423) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6421 + rx_6423) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - (cy_6422 as f64)) / (ry_6424 as f64));;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - (cx_6421 as f64)) / (rx_6423 as f64));;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * (r1_6426 as f64)))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * b1_6428))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_barn_928(&self, G_6612: &R<S10>) {
        let mut r_6613: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6614: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6615: Arr<f64> = <Arr<f64>>::u();
        let mut w_6616: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6617: Arr<f64> = <Arr<f64>>::u();
        let mut sw_6618: Arr<f64> = <Arr<f64>>::u();
        let mut sw2_6619: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6620: f64 = f64::NAN;
        let mut sl_6621: f64 = f64::NAN;
        let mut i_6622: i64 = 0;
        let mut n_6623: f64 = f64::NAN;
        let mut a_6624: f64 = f64::NAN;
        let mut k_6625: i64 = 0;
        let mut sd_6626: f64 = f64::NAN;
        let mut on_6627: f64 = f64::NAN;
        let mut rim_6628: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9637: i64 = 0;
        let mut i_3_9638: i64 = 0;
        let mut n_3_9640: f64 = f64::NAN;
        let mut n_4_9641: i64 = 0;
        let mut a_3_9643: Arr<f64> = <Arr<f64>>::u();
        let mut a_4_9644: f64 = f64::NAN;
        let mut a_5_9645: f64 = f64::NAN;
        let mut a_6_9646: f64 = f64::NAN;
        r_6613 = self.f_O_916(&Arr::of(vec![236.0, 100.0, 80.0]), 0.36);
        rd_6614 = self.f_O_916(&Arr::of(vec![200.0, 76.0, 72.0]), 0.36);
        rf_6615 = self.f_O_916(&Arr::of(vec![140.0, 132.0, 172.0]), 0.36);
        w_6616 = self.f_O_916(&Arr::of(vec![255.0, 244.0, 228.0]), 0.34);
        wh_6617 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        sw_6618 = self.f_O_916(&Arr::of(vec![220.0, 228.0, 244.0]), 0.36);
        sw2_6619 = self.f_O_916(&Arr::of(vec![180.0, 192.0, 220.0]), 0.36);
        sn_6620 = self.f_clamp_2_0(((self.f_g__929(4, &G_6612) * 1.4) - 0.2), 0, 1);
        sl_6621 = self.f_g__929(5, &G_6612);
        sd_6626 = (1.0 - self.g_ST_6283.r().dump_.get());
        on_6627 = self.f_clamp_2_0(((G_6612.warm_.get() * 2.2) - 0.2), 0, 1);
        rim_6628 = self.f_mix_4(&rf_6615, &G_6612.bm_.get(), (0.5 * G_6612.g_.r().get(0)));
        self.f_rect_617(61.0, 19.0, 3.0, 10.0, &sw_6618, f64::NAN);
        self.f_vl_619_0(63, 19, 10, &sw2_6619, f64::NAN);
        self.f_hl_618_0(61, 22, 3, &sw2_6619, f64::NAN);
        self.f_hl_618_0(61, 25, 3, &sw2_6619, f64::NAN);
        self.f_rect_617(61.0, 18.0, 3.0, 1.0, &self.f_O_916(&Arr::of(vec![140.0, 164.0, 200.0]), 0.36), f64::NAN);
        self.f_px_616_2(62, 17, &self.f_O_916(&Arr::of(vec![140.0, 164.0, 200.0]), 0.36), f64::NAN);
        if (sn_6620 > 0.4) {
            self.f_hl_618_0(61, 18, 3, &wh_6617, f64::NAN);
            self.f_px_616_2(62, 17, &wh_6617, f64::NAN);
        }
        i_6622 = 0;;
        'l1: while (i_6622 < 6) {
            n_6623 = vg(&self.g_RF_6335, i_6622);;
            self.f_hl_618_1((52.0 - n_6623), (17 + i_6622), ((n_6623 * 2.0) + 1.0), &(if (i_6622 != 0) { r_6613.clone() } else { rf_6615.clone() }), f64::NAN);
            a_6624 = (if (i_6622 != 0) { vg(&self.g_RF_6335, (i_6622 - 1)) } else { 0.0 });;
            self.f_hl_618_1((52.0 - n_6623), (17 + i_6622), m::max(2.0, ((n_6623 - a_6624) + 1.0)), &rf_6615, f64::NAN);
            self.f_hl_618_1(((52.0 + a_6624) - ((if ((n_6623 - a_6624) < 1.0) { 1 } else { 0 }) as f64)), (17 + i_6622), (((n_6623 - a_6624) + 1.0) + ((if ((n_6623 - a_6624) < 1.0) { 1 } else { 0 }) as f64)), &rim_6628, f64::NAN);
            i_6622 = i_6622 + 1;
        }
        self.f_rect_617(((52 - 7) as f64), 23.0, 15.0, 6.0, &r_6613, f64::NAN);
        self.f_rect_617(((52 - 7) as f64), 23.0, 2.0, 6.0, &rd_6614, f64::NAN);
        self.f_hl_618_0((52 - 7), 28, 15, &rd_6614, f64::NAN);
        self.f_vl_619_0((52 - 7), 22, 7, &w_6616, f64::NAN);
        self.f_vl_619_0((52 + 7), 22, 7, &w_6616, f64::NAN);
        self.f_rect_617(((52 - 3) as f64), 23.0, 7.0, 6.0, &w_6616, f64::NAN);
        self.f_rect_617(((52 - 2) as f64), 24.0, 5.0, 5.0, &rd_6614, f64::NAN);
        self.f_lb_903_1((52 - 2), 24, (52 + 2), 28, &w_6616, 1);
        self.f_lb_903_1((52 + 2), 24, (52 - 2), 28, &w_6616, 1);
        a_3_9643 = self.f_mix_4(&self.f_O_916(&Arr::of(vec![108.0, 84.0, 120.0]), 0.3), &Arr::of(vec![255.0, 220.0, 132.0]), (on_6627 * (1.0 - (G_6612.g_.r().get(6) * 0.5))));;
        self.f_rect_617(((52 - 1) as f64), 19.0, 3.0, 2.0, &a_3_9643, f64::NAN);
        if (sn_6620 > 0.02) {
            i_2_9637 = 0;;
            'l2: while (i_2_9637 < 6) {
                'c2: {
                    n_3_9640 = vg(&self.g_RF_6335, i_2_9637);;
                    a_4_9644 = (if (i_2_9637 != 0) { vg(&self.g_RF_6335, (i_2_9637 - 1)) } else { -1.0 });;
                    if (sn_6620 < 0.3) {
                        break 'c2;
                    }
                    self.f_hl_618_1((52.0 - n_3_9640), (16 + i_2_9637), (n_3_9640 - a_4_9644), &wh_6617, f64::NAN);
                    if ((sd_6626 > 0.2) || (i_2_9637 < 2)) {
                        self.f_hl_618_1(((52.0 + a_4_9644) + 1.0), (16 + i_2_9637), (n_3_9640 - a_4_9644), &wh_6617, f64::NAN);
                    }
                }
                i_2_9637 = i_2_9637 + 1;
            }
        } else {
            if (sl_6621 > 0.1) {
                i_3_9638 = 0;;
                'l3: while (i_3_9638 < 5) {
                    'c3: {
                        a_5_9645 = (((self.g_TT_6280.get() * 0.12) + self.f_hsh_900_0(((i_3_9638 as f64) * 3.3))) % 1.0);;
                        n_4_9641 = i64f(m::floor((a_5_9645 * 6.0)));;
                        if (self.f_hsh_900_1((i_3_9638 * 7)) > sl_6621) {
                            break 'c3;
                        }
                        k_6625 = (if ((i_3_9638 % 2) != 0) { 1 } else { (-1) });;
                        self.f_hl_618_2(((52.0 + ((k_6625 as f64) * vg(&self.g_RF_6335, n_4_9641))) - ((if (k_6625 > 0) { 2 } else { 0 }) as f64)), (16 + n_4_9641), 3, &wh_6617, f64::NAN);
                    }
                    i_3_9638 = i_3_9638 + 1;
                }
            }
        }
        a_6_9646 = (on_6627 * (1.0 - (G_6612.g_.r().get(8) * 0.5)));;
        self.f_hl_618_0((52 - 1), 22, 3, &self.f_mix_4(&w_6616, &Arr::of(vec![255.0, 232.0, 160.0]), a_6_9646), f64::NAN);
        if (a_6_9646 > 0.03) {
            self.f_lite_904_2(52, 25, (13.0 + (G_6612.g_.r().get(6) * 5.0)), (7.0 + (G_6612.g_.r().get(6) * 3.0)), (a_6_9646 * (0.22 + (0.04 * G_6612.g_.r().get(6)))), 1, 0.72, 0.32);
            self.f_lite_904_3(52, 29, 12, 3, (a_6_9646 * 0.3), 1, 0.72, 0.32);
        }
    }

    fn f_snowSlip_930(&self, G_6631: &R<S10>) {
        let mut st_6632: R<S6> = <R<S6>>::u();
        let mut sn_6633: f64 = f64::NAN;
        let mut p_6634: f64 = f64::NAN;
        let mut i_6635: i64 = 0;
        let mut q_6636: f64 = f64::NAN;
        let mut x_6637: f64 = f64::NAN;
        let mut y_6638: f64 = f64::NAN;
        let mut wh_6639: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6640: Arr<f64> = <Arr<f64>>::u();
        st_6632 = self.g_ST_6283.get();
        sn_6633 = G_6631.g_.r().get(4);
        wh_6639 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15);
        w2_6640 = self.f_O_916(&Arr::of(vec![208.0, 222.0, 248.0]), 0.15);
        {  let t0 = st_6632.dt_.get(); let t1 = (t0 + (self.g_DT_6281.get() * ((if (sn_6633 > 0.7) { 1 } else { 0 }) as f64))); st_6632.dt_.set(t1);  };
        if (st_6632.dt_.get() > 17.0) {
            st_6632.dt_.set(0.0);;
        }
        p_6634 = (st_6632.dt_.get() - 7.0);;
        {  let t2 = self.f_clamp_2_0((st_6632.dump_.get() + (if ((p_6634 > 0.0) && (p_6634 < 2.0)) { (self.g_DT_6281.get() * 1.5) } else { ((-self.g_DT_6281.get()) / 7.0) })), 0, 1); st_6632.dump_.set(t2); };
        if ((p_6634 <= 0.0) || (p_6634 > 2.4)) {
            return;
        }
        i_6635 = 0;;
        'l1: while (i_6635 < 24) {
            'c1: {
                q_6636 = (p_6634 - (self.f_hsh_900_0(((i_6635 as f64) * 1.9)) * 0.8));;
                if ((q_6636 < 0.0) || (q_6636 > 1.2)) {
                    break 'c1;
                }
                x_6637 = ((((52 + 5) as f64) + (self.f_hsh_900_0(((i_6635 as f64) * 3.1)) * 5.0)) + (q_6636 * 3.0));;
                y_6638 = ((20.0 + ((q_6636 * q_6636) * 8.0)) + self.f_hsh_900_0(((i_6635 as f64) * 2.7)));;
                if (y_6638 > 29.0) {
                    y_6638 = 29.0;;
                }
                self.f_gp_902_0(x_6637, y_6638, (if (self.f_hsh_900_1(i_6635) > 0.5) { 2 } else { 1 }), 1, &(if ((i_6635 % 4) != 0) { wh_6639.clone() } else { w2_6640.clone() }), self.f_clamp_2_2(((1.2 - q_6636) * 3.0), 0.0, 1.0));
            }
            i_6635 = i_6635 + 1;
        }
    }

    fn f_sheep_934(&self, G_6693: &R<S10>) {
        let mut i_6694: i64 = 0;
        let mut s_6695: R<S14> = <R<S14>>::u();
        let mut z_6696: [f64; 3] = <[f64; 3]>::u();
        let mut tx_6697: f64 = f64::NAN;
        let mut ty_6698: f64 = f64::NAN;
        let mut d_6699: f64 = f64::NAN;
        let mut w_6700: Arr<f64> = <Arr<f64>>::u();
        let mut k_6701: Arr<f64> = <Arr<f64>>::u();
        let mut far_6702: bool = false;
        let mut st_6703: R<S6> = <R<S6>>::u();
        let mut home_6704: bool = false;
        let mut q_6705: i64 = 0;
        let mut z_2_9671: i64 = 0;
        let mut d_2_9675: i64 = 0;
        w_6700 = self.f_O_916(&Arr::of(vec![255.0, 248.0, 236.0]), 0.4);
        k_6701 = self.f_O_916(&Arr::of(vec![92.0, 80.0, 112.0]), 0.4);
        st_6703 = self.g_ST_6283.get();
        home_6704 = ((G_6693.tn_.get() > 0.0) || re_test("[RDHENS]", &self.st.str(G_6693.page_.get())));
        i_6694 = 0;;
        'l1: while (i_6694 < 4) {
            s_6695 = st_6703.sh_.r().get(i_6694);;
            z_6696 = self.g_SG_6343.get(i_6694);;
            tx_6697 = (if home_6704 { self.g_SH_6344.at(i_6694)[0] } else { (z_6696[0] + (2.5 * m::sin(((self.g_TT_6280.get() * 0.07) + ((i_6694 * 2) as f64))))) });;
            ty_6698 = (if home_6704 { self.g_SH_6344.at(i_6694)[1] } else { z_6696[1] });;
            if self.g_FIRST_6282.get() {
                s_6695.x_.set(tx_6697);;
                s_6695.y_.set(ty_6698);;
                s_6695.f_.set(((if ((i_6694 % 2) != 0) { 1 } else { (-1) }) as f64));;
            }
            d_6699 = (tx_6697 - s_6695.x_.get());;
            far_6702 = (m::abs(d_6699) > 0.6);;
            if far_6702 {
                if (m::abs(d_6699) > 1.0) {
                    s_6695.f_.set(((if (d_6699 > 0.0) { 1 } else { (-1) }) as f64));;
                }
                {  let t0 = s_6695.x_.get(); let t1 = (t0 + self.f_clamp_2_2(d_6699, ((-self.g_DT_6281.get()) * (if home_6704 { 3.2 } else { 2.6 })), (self.g_DT_6281.get() * (if home_6704 { 3.2 } else { 2.6 })))); s_6695.x_.set(t1);  };
                {  let t2 = s_6695.u_.get(); let t3 = (t2 + (self.g_DT_6281.get() * 6.0)); s_6695.u_.set(t3);  };
            }
            {  let t4 = s_6695.y_.get(); let t5 = (t4 + self.f_clamp_2_2((ty_6698 - s_6695.y_.get()), ((-self.g_DT_6281.get()) * 0.5), (self.g_DT_6281.get() * 0.5))); s_6695.y_.set(t5);  };
            q_6705 = (if (far_6702 && (m::sin(s_6695.u_.get()) > 0.0)) { 1 } else { 0 });;
            d_2_9675 = i64f(m::round(s_6695.x_.get()));;
            z_2_9671 = i64f(m::round(s_6695.y_.get()));;
            if !((G_6693.tn_.get() == 2.0) && !far_6702) {
                self.f_px_616_2(((d_2_9675 - 1) + q_6705), (z_2_9671 + 1), &k_6701, f64::NAN);
                self.f_px_616_2(((d_2_9675 + 1) - q_6705), (z_2_9671 + 1), &k_6701, f64::NAN);
            }
            self.f_rect_617(((d_2_9675 - 2) as f64), ((z_2_9671 - 1) as f64), 4.0, 2.0, &w_6700, f64::NAN);
            self.f_px_616_2((d_2_9675 + (if (s_6695.f_.get() > 0.0) { 2 } else { (-3) })), (z_2_9671 - (if ((!far_6702 && !home_6704) && (m::sin(((self.g_TT_6280.get() * 0.4) + ((i_6694 * 2) as f64))) > 0.0)) { 0 } else { 1 })), &k_6701, f64::NAN);
            i_6694 = i_6694 + 1;
        }
    }

    fn f_gp_902_2(&self, x_6407: f64, y_6408: i64, w_6409: i64, h_6410: i64, c_6411: &Arr<f64>, a_6412: f64) {
        self.f_rect_617((i64f(m::round(x_6407)) as f64), (y_6408 as f64), (w_6409 as f64), (h_6410 as f64), &c_6411, a_6412);
    }

    fn f_gp_902_3(&self, x_6407: i64, y_6408: i64, w_6409: i64, h_6410: i64, c_6411: &Arr<f64>, a_6412: f64) {
        self.f_rect_617((x_6407 as f64), (y_6408 as f64), (w_6409 as f64), (h_6410 as f64), &c_6411, a_6412);
    }

    fn f_pump_931(&self, G_6641: &R<S10>) {
        let mut c_6642: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6643: Arr<f64> = <Arr<f64>>::u();
        let mut m_6644: Arr<f64> = <Arr<f64>>::u();
        let mut v_6645: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6646: Arr<f64> = <Arr<f64>>::u();
        let mut x_6647: i64 = 0;
        let mut y_6648: i64 = 0;
        let mut d_6649: f64 = f64::NAN;
        let mut a_6650: f64 = f64::NAN;
        let mut i_6651: i64 = 0;
        let mut f_6652: Ta<u8> = <Ta<u8>>::u();
        let mut q_6653: f64 = f64::NAN;
        let mut bl_6654: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6655: f64 = f64::NAN;
        let mut ic_6656: f64 = f64::NAN;
        let mut y_2_9651: i64 = 0;
        let mut d_3_9653: f64 = f64::NAN;
        let mut q_2_9654: f64 = f64::NAN;
        let mut q_4_9656: f64 = f64::NAN;
        let mut i_2_9657: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9658: i64 = 0;
        c_6642 = self.f_O_916(&Arr::of(vec![240.0, 244.0, 252.0]), 0.22);
        c2_6643 = self.f_O_916(&Arr::of(vec![164.0, 180.0, 208.0]), 0.22);
        m_6644 = self.f_O_916(&Arr::of(vec![132.0, 148.0, 184.0]), 0.24);
        v_6645 = self.f_O_916(&Arr::of(vec![240.0, 120.0, 96.0]), 0.22);
        wh_6646 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.1);
        f_6652 = self.g_fb_5.clone();
        bl_6654 = self.f_mix_4(&c_6642, &G_6641.bm_.get(), (0.3 * G_6641.g_.r().get(0)));
        sn_6655 = self.f_clamp_2_0(((G_6641.g_.r().get(4) * 1.4) - 0.2), 0, 1);
        ic_6656 = G_6641.g_.r().get(5);
        y_6648 = (11 + 2);;
        'l1: while (y_6648 < 30) {
            d_6649 = (1.0 + (((y_6648 - 11) as f64) * 0.2));;
            self.f_gp_902_2((88.0 - d_6649), y_6648, 1, 1, &m_6644, f64::NAN);
            self.f_gp_902_2((88.0 + d_6649), y_6648, 1, 1, &m_6644, f64::NAN);
            if (((y_6648 - 11) % 5) == 4) {
                self.f_hl_618_0(i64f(m::round((88.0 - d_6649))), y_6648, (i64f(m::round((d_6649 * 2.0))) + 1), &m_6644, f64::NAN);
            } else {
                q_6653 = ((((y_6648 - 11) % 5) as f64) / 4.0);;
                q_2_9654 = (((if ((i32i(i64f(m::floor((((y_6648 - 11) as f64) / 5.0)))) & i32i(1)) != 0) { (1.0 - q_6653) } else { q_6653 }) * 2.0) - 1.0);;
                self.f_gp_902_2((88.0 + ((q_2_9654 * d_6649) * 0.9)), y_6648, 1, 1, &c2_6643, 0.75);
            }
            y_6648 = y_6648 + 1;
        }
        self.f_rect_617(((88 - 1) as f64), 29.0, 3.0, 1.0, &m_6644, f64::NAN);
        self.f_rect_617(((88 + 5) as f64), 28.0, 6.0, 2.0, &c2_6643, f64::NAN);
        self.f_hl_618_0((88 + 5), 28, 6, &self.f_mix_4(&G_6641.s0_.get(), &G_6641.s1_.get(), 0.6), f64::NAN);
        if (sn_6655 > 0.3) {
            self.f_hl_618_0((88 + 5), 27, 6, &wh_6646, f64::NAN);
        }
        i_6651 = i64f(m::round(((m::sin((self.g_TT_6280.get() * (0.9 + G_6641.g_.r().get(10)))) * G_6641.g_.r().get(10)) * 0.8)));;
        self.f_lb_903_1((88 - 6), 11, (88 - 8), (11 + i_6651), &m_6644, 1);
        self.f_rect_617(((88 - 12) as f64), (((11 - 2) + i_6651) as f64), 3.0, 5.0, &v_6645, f64::NAN);
        self.f_rect_617(((88 - 9) as f64), (((11 - 1) + i_6651) as f64), 2.0, 3.0, &v_6645, f64::NAN);
        self.f_hl_618_0((88 - 12), ((11 - 2) + i_6651), 3, &self.f_mix_4(&v_6645, &Arr::of(vec![255.0, 240.0, 216.0]), 0.4), f64::NAN);
        self.f_hl_618_0((88 - 9), ((11 - 1) + i_6651), 2, &self.f_mix_4(&v_6645, &Arr::of(vec![255.0, 240.0, 216.0]), 0.4), f64::NAN);
        if (sn_6655 > 0.4) {
            self.f_hl_618_0((88 - 12), ((11 - 3) + i_6651), 3, &wh_6646, f64::NAN);
            self.f_hl_618_0((88 - 9), ((11 - 2) + i_6651), 2, &wh_6646, f64::NAN);
        }
        a_6650 = self.g_ST_6283.r().rot_.get();;
        y_2_9651 = (-6);;
        'l2: while (y_2_9651 <= 6) {
            x_6647 = (-6);;
            'l3: while (x_6647 <= 6) {
                'c3: {
                    d_3_9653 = self.f_hyp_901_0(x_6647, y_2_9651);;
                    if (d_3_9653 > 6.2) {
                        break 'c3;
                    }
                    if (d_3_9653 < 1.5) {
                        self.f_px_616_2((88 + x_6647), (11 + y_2_9651), &m_6644, f64::NAN);
                        break 'c3;
                    }
                    q_4_9656 = m::cos((6.0 * (m::atan2((y_2_9651 as f64), (x_6647 as f64)) - a_6650)));;
                    i_2_9657 = (if (q_4_9656 > (-0.1)) { (if (q_4_9656 > 0.55) { bl_6654.clone() } else { c_6642.clone() }) } else { <Arr<f64>>::u() });;
                    if i_2_9657.clone().some() {
                        self.f_px_616_2((88 + x_6647), (11 + y_2_9651), &i_2_9657, f64::NAN);
                    } else {
                        self.f_px_616_2((88 + x_6647), (11 + y_2_9651), &c2_6643, (if (d_3_9653 > 5.2) { 1.0 } else { 0.4 }));
                    }
                }
                x_6647 = x_6647 + 1;
            }
            y_2_9651 = y_2_9651 + 1;
        }
        if (sn_6655 > 0.4) {
            self.f_hl_618_0((88 - 2), (11 - 7), 5, &wh_6646, f64::NAN);
            self.f_hl_618_0((88 - 4), (11 - 6), 2, &wh_6646, f64::NAN);
            self.f_hl_618_0((88 + 3), (11 - 6), 2, &wh_6646, f64::NAN);
        }
        if ((sn_6655 > 0.5) || (ic_6656 > 0.4)) {
            i_3_9658 = 0;;
            'l4: while (i_3_9658 < 3) {
                self.f_gp_902_3(((88 - 3) + (i_3_9658 * 3)), ((11 + 6) + (if (i_3_9658 == 1) { 1 } else { 0 })), 1, 2, &Arr::of(vec![224.0, 242.0, 255.0]), (m::max(sn_6655, ic_6656) * 0.85));
                i_3_9658 = i_3_9658 + 1;
            }
        }
    }

    fn f_lerp_3_2(&self, a_324: f64, b_325: i64, t_326: f64) -> f64 {
        return (a_324 + (((b_325 as f64) - a_324) * t_326));
    }

    fn f_water_927(&self, G_6597: &R<S10>) {
        let mut g_6598: Ta<f64> = <Ta<f64>>::u();
        let mut fl_6599: f64 = f64::NAN;
        let mut f_6600: Ta<u8> = <Ta<u8>>::u();
        let mut x_6601: i64 = 0;
        let mut y_6602: i64 = 0;
        let mut e_6603: i64 = 0;
        let mut i_6604: i64 = 0;
        let mut q_6605: f64 = f64::NAN;
        let mut sx_6606: i64 = 0;
        let mut sy_6607: i64 = 0;
        let mut wc_6608: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6609: Arr<f64> = <Arr<f64>>::u();
        let mut t_6610: f64 = f64::NAN;
        let mut r_6611: f64 = f64::NAN;
        let mut y_2_9623: i64 = 0;
        let mut x_3_9625: i64 = 0;
        let mut e_2_9626: i64 = 0;
        let mut e_4_9628: f64 = f64::NAN;
        let mut i_3_9630: i64 = 0;
        let mut q_3_9632: i64 = 0;
        let mut sx_2_9633: f64 = f64::NAN;
        let mut sy_2_9635: f64 = f64::NAN;
        g_6598 = G_6597.g_.get();
        fl_6599 = (g_6598.get(11) * 1.08);
        f_6600 = self.g_fb_5.clone();
        wc_6608 = self.f_mix_4(&self.f_mix_4(&G_6597.s0_.get(), &G_6597.s1_.get(), 0.6), &G_6597.bm_.get(), 0.12);
        hi_6609 = self.f_mix_4(&G_6597.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        t_6610 = self.g_ST_6283.r().wv_.get();
        r_6611 = (g_6598.get(1) + (g_6598.get(12) * 0.5));
        if ((fl_6599 < 0.06) || (g_6598.get(4) > 0.7)) {
            return;
        }
        y_6602 = 27;;
        'l1: while (y_6602 < 37) {
            x_6601 = 9;;
            'l2: while (x_6601 < 101) {
                'c2: {
                    e_6603 = (((y_6602 - 15) * 128) + x_6601);;
                    if (self.g_FLD_6326.r().get(e_6603) > fl_6599) {
                        break 'c2;
                    }
                    i_6604 = (((y_6602 * 128) + x_6601) * 3);;
                    q_6605 = (m::sin(((((x_6601 as f64) * 0.45) + ((y_6602 as f64) * 2.1)) + (t_6610 * 1.6))) + (0.6 * m::sin(((((x_6601 as f64) * 0.21) - ((y_6602 as f64) * 3.1)) - t_6610))));;
                    sx_6606 = self.f_clamp_2_1(i64f(m::round(((x_6601 as f64) + (q_6605 * (0.5 + g_6598.get(10)))))), 9, (101 - 1));;
                    sy_6607 = self.f_clamp_2_1(i64f(m::round((28.0 - (((y_6602 - 29) as f64) * 1.35)))), 4, 28);;
                    e_2_9626 = (((sy_6607 * 128) + sx_6606) * 3);;
                    sx_2_9633 = (if (fl_6599 > 0.6) { 0.5 } else { 0.3 });;
                    sy_2_9635 = (if (q_6605 > 1.15) { 0.45 } else { 0.0 });;
                    { let t0 = i_6604; let t1 = self.f_lerp_3_0(self.f_lerp_3_2(wc_6608.get(0), f_6600.geti(e_2_9626), sx_2_9633), hi_6609.get(0), sy_2_9635); f_6600.set(t0, t1); };
                    { let t2 = (i_6604 + 1); let t3 = self.f_lerp_3_0(self.f_lerp_3_2(wc_6608.get(1), f_6600.geti((e_2_9626 + 1)), sx_2_9633), hi_6609.get(1), sy_2_9635); f_6600.set(t2, t3); };
                    { let t4 = (i_6604 + 2); let t5 = self.f_lerp_3_0(self.f_lerp_3_2(wc_6608.get(2), f_6600.geti((e_2_9626 + 2)), sx_2_9633), hi_6609.get(2), sy_2_9635); f_6600.set(t4, t5); };
                }
                x_6601 = x_6601 + 1;
            }
            y_6602 = y_6602 + 1;
        }
        if (r_6611 > 0.08) {
            i_3_9630 = 0;;
            'l3: while (i_3_9630 < 14) {
                'c3: {
                    e_4_9628 = ((self.g_TT_6280.get() * 1.1) + self.f_hsh_900_0(((i_3_9630 as f64) * 3.3)));;
                    q_3_9632 = i64f(m::floor(e_4_9628));;
                    e_4_9628 = (e_4_9628 - (q_3_9632 as f64));;
                    if (self.f_hsh_900_0(((i_3_9630 as f64) * 1.7)) > (r_6611 * 1.3)) {
                        break 'c3;
                    }
                    x_3_9625 = i64f(m::round((((9 + 4) as f64) + (self.f_hsh_900_0((((i_3_9630 as f64) * 5.7) + ((q_3_9632 as f64) * 3.1))) * 86.0))));;
                    y_2_9623 = i64f(m::round((30.0 + (self.f_hsh_900_0((((i_3_9630 as f64) * 2.9) + ((q_3_9632 as f64) * 7.3))) * 6.0))));;
                    if (self.g_FLD_6326.r().get((((y_2_9623 - 15) * 128) + x_3_9625)) > fl_6599) {
                        break 'c3;
                    }
                    if (e_4_9628 < 0.3) {
                        self.f_px_616_0(x_3_9625, y_2_9623, [255.0, 255.0, 255.0], 0.85);
                    } else {
                        self.f_hl_618_0(((x_3_9625 - 1) - i64f(m::floor((e_4_9628 * 3.0)))), y_2_9623, 2, &hi_6609, (0.7 * (1.0 - e_4_9628)));
                        self.f_hl_618_0((x_3_9625 + i64f(m::floor((e_4_9628 * 3.0)))), y_2_9623, 2, &hi_6609, (0.7 * (1.0 - e_4_9628)));
                    }
                }
                i_3_9630 = i_3_9630 + 1;
            }
        }
    }

    fn f_road_923_1(&self, x_6555: f64) -> f64 {
        return (30.2 + (0.7 * m::sin(((x_6555 * 0.05) + 1.0))));
    }

    fn f_lite_904_4(&self, cx_6421: f64, cy_6422: i64, rx_6423: f64, ry_6424: f64, g_6425: f64, r1_6426: i64, g1_6427: f64, b1_6428: f64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil(((cy_6422 as f64) - ry_6424))) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor(((cy_6422 as f64) + ry_6424))) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6421 - rx_6423))) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6421 + rx_6423))) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - (cy_6422 as f64)) / ry_6424);;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - cx_6421) / rx_6423);;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * (r1_6426 as f64)))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * b1_6428))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_truck_935(&self, G_6706: &R<S10>) {
        let mut s_6707: R<S15> = <R<S15>>::u();
        let mut ok_6708: bool = false;
        let mut x_6709: i64 = 0;
        let mut y_6710: i64 = 0;
        let mut d_6711: f64 = f64::NAN;
        let mut c_6712: Arr<f64> = <Arr<f64>>::u();
        let mut w_6713: Arr<f64> = <Arr<f64>>::u();
        let mut k_6714: Arr<f64> = <Arr<f64>>::u();
        let mut i_6715: i64 = 0;
        let mut q_6716: i64 = 0;
        let mut on_6717: f64 = f64::NAN;
        let mut a_6718: f64 = f64::NAN;
        let mut c_2_9679: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9680: i64 = 0;
        let mut q_2_9681: i64 = 0;
        let mut q_3_9682: f64 = f64::NAN;
        s_6707 = self.g_ST_6283.r().tr_.get();
        ok_6708 = !re_test("[DS]", &self.st.str(G_6706.page_.get()));
        if (self.g_FIRST_6282.get() && !ok_6708) {
            s_6707.on_.set(0.0);;
            s_6707.w_.set(2.0);;
        }
        if !tr(s_6707.on_.get()) {
            {  let t0 = s_6707.w_.get(); let t1 = (t0 - self.g_DT_6281.get()); s_6707.w_.set(t1);  };
            if ((s_6707.w_.get() > 0.0) || !ok_6708) {
                if !ok_6708 {
                    s_6707.w_.set(m::max(s_6707.w_.get(), 2.0));;
                }
                return;
            }
            s_6707.on_.set(1.0);;
            s_6707.d_.set((-s_6707.d_.get()));;
            s_6707.x_.set(((if (s_6707.d_.get() > 0.0) { (9 - 13) } else { (101 + 1) }) as f64));;
        }
        {  let t2 = s_6707.v_.get(); let t3 = (t2 + (((if re_test("[NEF]", &self.st.str(G_6706.page_.get())) { 6.5 } else { 9.0 }) - s_6707.v_.get()) * m::min(1.0, self.g_DT_6281.get()))); s_6707.v_.set(t3);  };
        {  let t4 = s_6707.x_.get(); let t5 = (t4 + ((s_6707.d_.get() * s_6707.v_.get()) * self.g_DT_6281.get())); s_6707.x_.set(t5);  };
        if (if (s_6707.d_.get() > 0.0) { (s_6707.x_.get() > ((101 + 2) as f64)) } else { (s_6707.x_.get() < ((9 - 14) as f64)) }) {
            s_6707.on_.set(0.0);;
            s_6707.w_.set(15.0);;
            return;
        }
        x_6709 = i64f(m::round(s_6707.x_.get()));;
        y_6710 = ((i64f(m::round(self.f_road_923_1((s_6707.x_.get() + 6.0)))) - 4) + (if (m::sin((self.g_TT_6280.get() * 5.0)) > 0.7) { (-1) } else { 0 }));;
        d_6711 = s_6707.d_.get();;
        c_6712 = self.f_O_916(&Arr::of(vec![88.0, 188.0, 200.0]), 0.16);;
        w_6713 = self.f_O_916(&Arr::of(vec![255.0, 248.0, 232.0]), 0.16);;
        k_6714 = self.f_O_916(&Arr::of(vec![76.0, 72.0, 104.0]), 0.16);;
        on_6717 = self.f_clamp_2_2(m::max(m::max((G_6706.warm_.get() * 2.0), G_6706.g_.r().get(6)), G_6706.g_.r().get(12)), 0.0, 1.0);;
        i_6715 = (if (d_6711 > 0.0) { x_6709 } else { (x_6709 + 4) });;
        self.f_rect_617((i_6715 as f64), ((y_6710 - 1) as f64), 8.0, 5.0, &w_6713, f64::NAN);
        self.f_hl_618_0(i_6715, (y_6710 + 1), 8, &c_6712, f64::NAN);
        self.f_hl_618_0(i_6715, (y_6710 - 1), 8, &self.f_mix_4(&w_6713, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), f64::NAN);
        q_6716 = (if (d_6711 > 0.0) { (x_6709 + 8) } else { x_6709 });;
        self.f_rect_617((q_6716 as f64), (y_6710 as f64), 4.0, 4.0, &c_6712, f64::NAN);
        self.f_rect_617(((if (d_6711 > 0.0) { (q_6716 + 1) } else { (q_6716 + 1) }) as f64), (y_6710 as f64), 2.0, 2.0, &self.f_mix_4(&k_6714, &G_6706.s1_.get(), 0.3), f64::NAN);
        self.f_hl_618_0(x_6709, (y_6710 + 3), 12, &self.f_scl_5(&c_6712, 0.8), f64::NAN);
        self.f_rect_617(((x_6709 + 2) as f64), ((y_6710 + 4) as f64), 2.0, 1.0, &k_6714, f64::NAN);
        self.f_rect_617(((x_6709 + 8) as f64), ((y_6710 + 4) as f64), 2.0, 1.0, &k_6714, f64::NAN);
        if (G_6706.g_.r().get(4) > 0.4) {
            self.f_hl_618_0(i_6715, (y_6710 - 2), 8, &self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.1), f64::NAN);
        }
        q_2_9681 = (if (d_6711 > 0.0) { (x_6709 + 12) } else { (x_6709 - 1) });;
        if (on_6717 > 0.05) {
            self.f_gp_902_3((q_2_9681 - (if (d_6711 > 0.0) { 1 } else { 0 })), (y_6710 + 2), (1 + (if (d_6711 > 0.0) { 0 } else { 1 })), 1, &Arr::of(vec![255.0, 248.0, 208.0]), on_6717);
            self.f_lite_904_4(((q_2_9681 as f64) + (d_6711 * 5.0)), (y_6710 + 3), (9.0 + (3.0 * G_6706.g_.r().get(6))), (3.5 + (2.0 * G_6706.g_.r().get(6))), (on_6717 * 0.5), 1, 0.88, 0.55);
            self.f_lite_904_3(q_2_9681, (y_6710 + 2), 3, 3, (on_6717 * 0.7), 1, 0.9, 0.6);
            self.f_px_616_0((if (d_6711 > 0.0) { x_6709 } else { (x_6709 + 11) }), (y_6710 + 2), [255.0, 108.0, 92.0], f64::NAN);
        }
        a_6718 = (if ((G_6706.g_.r().get(11) > 0.15) || (G_6706.g_.r().get(5) > 0.3)) { 0.75 } else { self.f_clamp_2_0(((0.55 - (G_6706.g_.r().get(4) * 0.2)) - (G_6706.g_.r().get(6) * 0.4)), 0, 1) });;
        c_2_9679 = (if (((G_6706.g_.r().get(11) > 0.15) || (G_6706.g_.r().get(4) > 0.3)) || (G_6706.g_.r().get(5) > 0.3)) { self.f_mix_4(&G_6706.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5) } else { self.f_O_916(&Arr::of(vec![252.0, 232.0, 200.0]), 0.2) });;
        i_2_9680 = 0;;
        'l1: while (i_2_9680 < 12) {
            'c1: {
                q_3_9682 = self.f_nz_906((((i_2_9680 as f64) * 0.7) + (self.g_TT_6280.get() * 3.0)), ((i_2_9680 as f64) * 2.3));;
                if (q_3_9682 < 0.42) {
                    break 'c1;
                }
                self.f_gp_902_3((if (d_6711 > 0.0) { ((x_6709 - 1) - i_2_9680) } else { ((x_6709 + 12) + i_2_9680) }), ((y_6710 + 4) - i64f(m::round(((((i_2_9680 as f64) * 0.22) * q_3_9682) * 1.6)))), 2, 1, &c_2_9679, (a_6718 * (1.0 - ((i_2_9680 as f64) / 12.0))));
            }
            i_2_9680 = i_2_9680 + 1;
        }
    }

    fn f_apples_941(&self, G_6759: &R<S10>) {
        let mut i_6760: i64 = 0;
        let mut q_6761: f64 = f64::NAN;
        let mut k_6762: i64 = 0;
        let mut a_6763: f64 = f64::NAN;
        let mut q_2_9695: f64 = f64::NAN;
        a_6763 = self.f_clamp_2_0(((G_6759.g_.r().get(10) * 1.6) - 0.7), 0, 1);
        if ((a_6763 < 0.1) || (G_6759.g_.r().get(4) > 0.4)) {
            return;
        }
        i_6760 = 0;;
        'l1: while (i_6760 < 4) {
            'c1: {
                q_6761 = ((self.g_TT_6280.get() * 0.31) + self.f_hsh_900_0(((i_6760 as f64) * 3.3)));;
                k_6762 = i64f(m::floor(q_6761));;
                q_2_9695 = ((q_6761 - (k_6762 as f64)) * 3.2);;
                if ((q_2_9695 > 1.3) || (self.f_hsh_900_0(((i_6760 as f64) + ((k_6762 as f64) * 2.1))) > a_6763)) {
                    break 'c1;
                }
                self.f_gp_902_0(((vg(&([37.0, 40.0, 34.0, 96.0]), i_6760) - (q_2_9695 * 5.0)) + (self.f_hsh_900_1((k_6762 + i_6760)) * 4.0)), m::min(31.0, (26.0 + ((q_2_9695 * q_2_9695) * 18.0))), 2, 2, &self.f_O_916(&Arr::of(vec![255.0, 108.0, 88.0]), 0.05), f64::NAN);
            }
            i_6760 = i_6760 + 1;
        }
    }

    fn f_fence_933(&self, G_6686: &R<S10>) {
        let mut c_6687: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6688: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6689: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6690: f64 = f64::NAN;
        let mut x_6691: i64 = 0;
        let mut i_6692: i64 = 0;
        c_6687 = self.f_mix_4(&self.f_O_916(&Arr::of(vec![255.0, 250.0, 240.0]), 0.1), &G_6686.gy_.get(), 0.12);
        c2_6688 = self.f_mix_4(&self.f_O_916(&Arr::of(vec![236.0, 228.0, 228.0]), 0.1), &G_6686.gy_.get(), 0.3);
        wh_6689 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.05);
        sn_6690 = G_6686.g_.r().get(4);
        i_6692 = 0;;
        'l1: while (i_6692 < 2) {
            self.f_hl_618_0(9, (33 + (i_6692 * 2)), 36, &c2_6688, f64::NAN);
            self.f_hl_618_0(72, (33 + (i_6692 * 2)), (101 - 72), &c2_6688, f64::NAN);
            i_6692 = i_6692 + 1;
        }
        x_6691 = 12;;
        'l2: while (x_6691 < 101) {
            'c2: {
                if ((x_6691 > 44) && (x_6691 < 72)) {
                    break 'c2;
                }
                self.f_vl_619_0(x_6691, 32, 5, &c_6687, f64::NAN);
                if (sn_6690 > 0.4) {
                    self.f_hl_618_0((x_6691 - 1), 31, 3, &wh_6689, f64::NAN);
                }
            }
            x_6691 = (x_6691 + 8);;
        }
        if (sn_6690 > 0.5) {
            self.f_hl_618_0(9, 32, 36, &wh_6689, 0.8);
            self.f_hl_618_0(72, 32, (101 - 72), &wh_6689, 0.8);
        }
    }

    fn f_leafAt_939(&self, x_6748: f64, y_6749: f64, s_6750: f64, c_6751: &Arr<f64>) {
        if (s_6750 > 0.3) {
            self.f_gp_902_0(x_6748, y_6749, 3, 1, &c_6751, f64::NAN);
            self.f_gp_902_0((x_6748 + 1.0), (y_6749 - 1.0), 2, 1, &c_6751, f64::NAN);
        } else {
            if (s_6750 > (-0.3)) {
                self.f_gp_902_0(x_6748, y_6749, 2, 2, &c_6751, f64::NAN);
            } else {
                self.f_gp_902_0(x_6748, (y_6749 - 1.0), 1, 3, &c_6751, f64::NAN);
                self.f_gp_902_0((x_6748 + 1.0), y_6749, 1, 1, &c_6751, f64::NAN);
            }
        }
    }

    fn f_leavesOut_940(&self, G_6752: &R<S10>) {
        let mut i_6753: i64 = 0;
        let mut q_6754: f64 = f64::NAN;
        let mut x_6755: f64 = f64::NAN;
        let mut y_6756: f64 = f64::NAN;
        let mut g_6757: Ta<f64> = <Ta<f64>>::u();
        let mut w_6758: f64 = f64::NAN;
        g_6757 = G_6752.g_.get();
        w_6758 = g_6757.get(10);
        if ((w_6758 < 0.35) || (g_6757.get(4) > 0.5)) {
            return;
        }
        i_6753 = 0;;
        'l1: while (i_6753 < 15) {
            'c1: {
                if (self.f_hsh_900_0(((i_6753 as f64) * 5.3)) > ((w_6758 - 0.35) * 1.9)) {
                    break 'c1;
                }
                q_6754 = ((self.g_TT_6280.get() * (0.2 + (self.f_hsh_900_1(i_6753) * 0.12))) + self.f_hsh_900_1((i_6753 * 3)));;
                q_6754 = (q_6754 - (i64f(m::floor(q_6754)) as f64));;
                x_6755 = (((101 + 3) as f64) - (q_6754 * 98.0));;
                y_6756 = ((((14.0 + (self.f_hsh_900_1((i_6753 * 7)) * 16.0)) + (q_6754 * 4.0)) + (m::sin(((self.g_TT_6280.get() * 2.4) + ((i_6753 * 2) as f64))) * 3.0)) - ((8.0 * m::sin((q_6754 * 3.141592653589793))) * self.f_hsh_900_0(((i_6753 as f64) * 3.7))));;
                self.f_leafAt_939(x_6755, y_6756, m::sin(((self.g_TT_6280.get() * 4.0) + ((i_6753 as f64) * 1.7))), &self.f_O_916(&self.g_LFC_6350.get((i32i(i_6753) & i32i(3))), 0.05));
            }
            i_6753 = i_6753 + 1;
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_kind_938(&self, i_6746: i64, r_6734: f64, s_6735: f64, e_6736: f64) -> i64 {
        let mut z_6747: f64 = f64::NAN;
        z_6747 = (self.f_hsh_900_0((((i_6746 as f64) * 9.1) + (i64f(m::floor(self.g_TT_6280.get())) as f64))) * (((r_6734 + s_6735) + e_6736) + 0.000001));
        return (if (z_6747 < s_6735) { 1 } else { (if (z_6747 < (s_6735 + e_6736)) { 2 } else { 0 }) });
    }

    fn f_rR_135_0(&self, a_1310: i64, b_1311: i64) -> f64 {
        return ((a_1310 as f64) + (self.f_rU_134() * ((b_1311 - a_1310) as f64)));
    }

    fn f_rR_135_1(&self, a_1310: i64, b_1311: f64) -> f64 {
        return ((a_1310 as f64) + (self.f_rU_134() * (b_1311 - (a_1310 as f64))));
    }

    fn f_px_616_3(&self, x_4085: f64, y_4086: f64, c_4087: &Arr<f64>, a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087.clone();
        let mut i_4089: i64 = 0;
        let mut x_2_8532: i64 = 0;
        let mut y_2_8533: i64 = 0;
        x_2_8532 = self.f_fl__615(x_4085);;
        y_2_8533 = self.f_fl__615(y_4086);;
        if (((((x_2_8532 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8532 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8533 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8533 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8533 * 128) + x_2_8532) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087.get(0));;
            l_g_fb_5.set((i_4089 + 1), c_4087.get(1));;
            l_g_fb_5.set((i_4089 + 2), c_4087.get(2));;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087.get(0) - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087.get(1) - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087.get(2) - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_falling_937(&self, G_6728: &R<S10>) {
        let mut g_6729: Ta<f64> = <Ta<f64>>::u();
        let mut P_6730: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_6731: i64 = 0;
        let mut p_6732: R<S14> = <R<S14>>::u();
        let mut w_6733: f64 = f64::NAN;
        let mut r_6734: f64 = f64::NAN;
        let mut s_6735: f64 = f64::NAN;
        let mut e_6736: f64 = f64::NAN;
        let mut n_6737: i64 = 0;
        let mut dn_6738: bool = false;
        let mut c_6739: Arr<f64> = <Arr<f64>>::u();
        let mut v_6740: f64 = f64::NAN;
        let mut sl_6741: f64 = f64::NAN;
        let mut k_6742: i64 = 0;
        let mut j_6743: i64 = 0;
        let mut ln_6744: i64 = 0;
        let mut k_2_9688: f64 = f64::NAN;
        g_6729 = G_6728.g_.get();
        P_6730 = self.g_ST_6283.r().pr_.get();
        w_6733 = g_6729.get(10);
        r_6734 = g_6729.get(1);
        s_6735 = g_6729.get(13);
        e_6736 = g_6729.get(12);
        n_6737 = i64f(m::round((((r_6734 * 66.0) + (s_6735 * 52.0)) + (e_6736 * 44.0))));
        dn_6738 = (g_6729.get(3) > 0.6);
        c_6739 = self.f_mix_4(&G_6728.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        sl_6741 = (w_6733 * 0.7);
        i_6731 = 0;;
        'l1: while (i_6731 < 90) {
            'c1: {
                p_6732 = P_6730.get(i_6731);;
                if !p_6732.on_.get() {
                    if ((i_6731 < n_6737) && (self.g_FIRST_6282.get() || (self.f_rU_134() < (self.g_DT_6281.get() * 2.0)))) {
                        p_6732.on_.set(true);;
                        {  let t0 = (self.f_kind_938(i_6731, r_6734, s_6735, e_6736) as f64); p_6732.k_.set(t0); };
                        if !self.g_FIRST_6282.get() {
                            {  let t1 = (1.0 - self.f_rR_135_0(0, 8)); p_6732.y_.set(t1); };
                            {  let t2 = self.f_rR_135_0(9, (101 + 14)); p_6732.x_.set(t2); };
                        }
                    } else {
                        break 'c1;
                    }
                }
                v_6740 = (if (p_6732.k_.get() == 1.0) { (5.0 + (p_6732.z_.get() * 5.0)) } else { (if (p_6732.k_.get() == 2.0) { (22.0 + (p_6732.z_.get() * 12.0)) } else { ((56.0 + (p_6732.z_.get() * 32.0)) + (26.0 * g_6729.get(3))) }) });;
                {  let t3 = p_6732.y_.get(); let t4 = (t3 + (v_6740 * self.g_DT_6281.get())); p_6732.y_.set(t4);  };
                {  let t5 = p_6732.x_.get(); let t6 = (t5 - (if (p_6732.k_.get() == 1.0) { (self.g_DT_6281.get() * ((w_6733 * 12.0) + (m::sin((self.g_TT_6280.get() + (i_6731 as f64))) * 1.4))) } else { ((v_6740 * self.g_DT_6281.get()) * sl_6741) })); p_6732.x_.set(t6);  };
                if (p_6732.y_.get() > (36.0 - (p_6732.z_.get() * 7.0))) {
                    {  let t7 = (1.0 - self.f_rR_135_0(0, 5)); p_6732.y_.set(t7); };
                    {  let t8 = self.f_rR_135_1(9, (101.0 + (30.0 * sl_6741))); p_6732.x_.set(t8); };
                    p_6732.on_.set((i_6731 < n_6737));;
                    {  let t9 = (self.f_kind_938(i_6731, r_6734, s_6735, e_6736) as f64); p_6732.k_.set(t9); };
                    if !p_6732.on_.get() {
                        break 'c1;
                    }
                }
                if (p_6732.x_.get() < 9.0) {
                    {  let t10 = p_6732.x_.get(); let t11 = (t10 + ((101 - 9) as f64)); p_6732.x_.set(t11);  };
                }
                if tr(p_6732.k_.get()) {
                    k_6742 = (if (p_6732.z_.get() > 0.5) { 2 } else { 1 });;
                    self.f_rect_617(p_6732.x_.get(), p_6732.y_.get(), (k_6742 as f64), (k_6742 as f64), &(if (p_6732.k_.get() == 2.0) { Arr::of(vec![212.0, 224.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
                    if (p_6732.k_.get() == 2.0) {
                        self.f_px_616_1((p_6732.x_.get() + 1.0), (p_6732.y_.get() - 1.0), [184.0, 204.0, 220.0], 0.7);
                    }
                } else {
                    ln_6744 = (if dn_6738 { 6 } else { (if (g_6729.get(8) > 0.5) { 5 } else { 3 }) });;
                    k_2_9688 = ((if (p_6732.z_.get() > 0.6) { 0.85 } else { 0.55 }) * (1.0 - (0.3 * self.f_clamp_2_2(g_6729.get(8), 0.0, 1.0))));;
                    j_6743 = 0;;
                    'l2: while (j_6743 < ln_6744) {
                        self.f_px_616_3((p_6732.x_.get() + ((j_6743 as f64) * sl_6741)), (p_6732.y_.get() - (j_6743 as f64)), &c_6739, (k_2_9688 * (1.0 - ((j_6743 as f64) / ((ln_6744 + 2) as f64)))));
                        j_6743 = j_6743 + 1;
                    }
                }
            }
            i_6731 = i_6731 + 1;
        }
    }

    fn f_hail_952(&self, G_6850: &R<S10>) {
        let mut g_6851: Ta<f64> = <Ta<f64>>::u();
        let mut H_6852: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_6853: i64 = 0;
        let mut z_6854: R<S14> = <R<S14>>::u();
        let mut q_6855: f64 = f64::NAN;
        let mut y_6856: f64 = f64::NAN;
        let mut w_6857: f64 = f64::NAN;
        let mut b_6858: f64 = f64::NAN;
        let mut q_2_9748: f64 = f64::NAN;
        g_6851 = G_6850.g_.get();
        H_6852 = self.g_ST_6283.r().hh_.get();
        i_6853 = 0;;
        'l1: while (i_6853 < 26) {
            'c1: {
                z_6854 = H_6852.get(i_6853);;
                {  let t0 = z_6854.p_.get(); let t1 = (t0 + (self.g_DT_6281.get() * 0.95)); z_6854.p_.set(t1);  };
                if (z_6854.p_.get() >= 1.0) {
                    {  let t2 = z_6854.p_.get(); let t3 = (t2 - 1.0); z_6854.p_.set(t3);  };
                    {  let t4 = (self.f_hsh_900_0(((i_6853 as f64) * 4.1)) < (g_6851.get(2) * 1.05)); z_6854.on_.set(t4); };
                    {  let t5 = self.f_rR_135_0((9 + 3), (101 - 3)); z_6854.x_.set(t5); };
                }
                if !z_6854.on_.get() {
                    break 'c1;
                }
                q_6855 = z_6854.p_.get();;
                b_6858 = (if ((i_6853 % 3) != 0) { z_6854.y_.get() } else { 35.0 });;
                if (q_6855 < 0.45) {
                    y_6856 = (1.0 + ((((b_6858 - 1.0) * q_6855) * q_6855) / 0.2025));;
                } else {
                    q_2_9748 = ((q_6855 - 0.45) / 0.55);;
                    y_6856 = (b_6858 - (if (q_2_9748 < 0.6) { ((((11 * 4) as f64) * (q_2_9748 / 0.6)) * (1.0 - (q_2_9748 / 0.6))) } else { ((((4 * 4) as f64) * ((q_2_9748 - 0.6) / 0.4)) * (1.0 - ((q_2_9748 - 0.6) / 0.4))) }));;
                }
                w_6857 = (if (z_6854.p_.get() > 0.45) { (((z_6854.p_.get() - 0.45) * 8.0) * ((if ((i_6853 % 2) != 0) { 1 } else { (-1) }) as f64)) } else { 0.0 });;
                self.f_gp_902_0((z_6854.x_.get() + w_6857), y_6856, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                if ((i_6853 % 3) == 0) {
                    self.f_gp_902_0(((z_6854.x_.get() + w_6857) + 1.0), (y_6856 + 1.0), 1, 1, &Arr::of(vec![184.0, 208.0, 240.0]), f64::NAN);
                }
            }
            i_6853 = i_6853 + 1;
        }
    }

    fn f_A_966(&self, h_6953: &Arr<f64>) -> Arr<f64> {
        let mut v_6954: Arr<f64> = <Arr<f64>>::u();
        v_6954 = self.f_C_1(&h_6953);
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (v_6954.get(0) * self.g_LT_6379.get()[0]))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_6954.get(1) * self.g_LT_6379.get()[1]))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_6954.get(2) * self.g_LT_6379.get()[2]))) | i32i(0)) as f64)]);
    }

    fn f_hyp_901_1(&self, a_6405: f64, b_6406: f64) -> f64 {
        return m::sqrt(((a_6405 * a_6405) + (b_6406 * b_6406)));
    }

    fn f_clamp_2_4(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_lights_963_0(&self, x_6918: i64, y_6919: i64) -> [f64; 3] {
        let mut q_6920: f64 = f64::NAN;
        let mut a_6921: f64 = f64::NAN;
        let mut f_6922: f64 = f64::NAN;
        q_6920 = self.f_clamp_2_4((1.12 - (self.f_hyp_901_1((((x_6918 - 58) as f64) * 0.5), (((y_6919 - 44) as f64) * 0.9)) / 62.0)), 0.35, 1);
        a_6921 = (m::pow(self.f_clamp_2_0((1.06 - (self.f_hyp_901_1((((x_6918 - 66) as f64) * 0.78), (((y_6919 - 26) as f64) * 1.1)) / 52.0)), 0, 1), 1.3) * (if (y_6919 < 9) { 0.55 } else { (if (((y_6919 < 37) && (x_6918 > 5)) && (x_6918 < 105)) { 0.6 } else { 1.0 }) }));
        f_6922 = m::pow(self.f_clamp_2_0((1.05 - (self.f_hyp_901_1((((x_6918 - 115) as f64) * 0.62), (((y_6919 - 50) as f64) * 0.8)) / 40.0)), 0, 1), 1.2);
        return [q_6920, a_6921, f_6922];
    }

    fn f_near_965_0(&self, X_6946: i64, y_6947: i64) {
        let mut i_6948: [f64; 3] = <[f64; 3]>::u();
        let mut lr_6949: Arr<f64> = <Arr<f64>>::u();
        let mut q_6950: f64 = f64::NAN;
        let mut u_6951: f64 = f64::NAN;
        let mut l_6952: f64 = f64::NAN;
        i_6948 = self.f_lights_963_0(X_6946, { let t0 = y_6947; if (t0 != 0) { t0 } else { 46 } });
        lr_6949 = self.g_G0_6284.r().lr_.get();
        q_6950 = (i_6948[1] * self.g_G0_6284.r().la_.get());
        u_6951 = (i_6948[2] * self.g_G0_6284.r().fire_.get());
        l_6952 = (0.68 + (0.36 * i_6948[0]));
        self.g_LT_6379.set([(((((lr_6949.get(0) / 200.0) * l_6952) + q_6950) + (u_6951 * 0.95)) + (self.g_G0_6284.r().fl_.get() * 0.2)), (((((lr_6949.get(1) / 200.0) * l_6952) + (q_6950 * 0.72)) + (u_6951 * 0.44)) + (self.g_G0_6284.r().fl_.get() * 0.18)), (((((lr_6949.get(2) / 200.0) * l_6952) + (q_6950 * 0.36)) + (u_6951 * 0.18)) + (self.g_G0_6284.r().fl_.get() * 0.24))]);;
    }

    fn f_casement_957(&self, G_6888: &R<S10>) {
        let mut o_6889: f64 = f64::NAN;
        let mut w_6890: f64 = f64::NAN;
        let mut x_6891: i64 = 0;
        let mut c_6892: Arr<f64> = <Arr<f64>>::u();
        let mut d_6893: Arr<f64> = <Arr<f64>>::u();
        let mut s_6894: f64 = f64::NAN;
        let mut q_6895: f64 = f64::NAN;
        let mut y_6896: i64 = 0;
        let mut c_2_9771: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9772: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9773: i64 = 0;
        o_6889 = G_6888.g_.r().get(14);
        w_6890 = (self.f_lerp_3_1(33, 5, self.f_smooth01_150(o_6889, 0.0, 1.0)) + (if (o_6889 > 0.5) { ((G_6888.gu_.get() * m::min(1.0, G_6888.g_.r().get(10))) * 5.0) } else { 0.0 }));
        c_6892 = self.f_A_966(&Arr::of(vec![255.0, 250.0, 240.0]));
        d_6893 = self.f_A_966(&Arr::of(vec![224.0, 208.0, 196.0]));
        self.f_near_965_0(90, 20);
        c_2_9771 = self.f_A_966(&Arr::of(vec![255.0, 250.0, 240.0]));;
        d_2_9772 = self.f_A_966(&Arr::of(vec![220.0, 204.0, 196.0]));;
        s_6894 = G_6888.g_.r().get(15);;
        if (s_6894 > 0.03) {
            q_6895 = (s_6894 * (0.25 + ((0.75 * (0.5 + (0.5 * m::sin((self.g_ST_6283.r().swp_.get() * 1.15))))) * (0.6 + (0.4 * G_6888.gu_.get())))));;
            q_2_9773 = i64f(m::round((q_6895 * 17.0)));;
            if (q_2_9773 > 0) {
                self.f_rect_617(((101 - q_2_9773) as f64), 3.0, (q_2_9773 as f64), 33.0, &self.f_O_916(&Arr::of(vec![76.0, 140.0, 208.0]), 0.03), f64::NAN);
                y_6896 = 5;;
                'l1: while (y_6896 < 35) {
                    if (q_2_9773 > 4) {
                        self.f_hl_618_0(((101 - q_2_9773) + 1), y_6896, (q_2_9773 - 2), &self.f_O_916(&Arr::of(vec![124.0, 180.0, 240.0]), 0.03), f64::NAN);
                    }
                    y_6896 = (y_6896 + 3);;
                }
                self.f_vl_619_0((101 - q_2_9773), 3, 33, &self.f_O_916(&Arr::of(vec![140.0, 192.0, 244.0]), 0.03), f64::NAN);
            }
        }
        x_6891 = i64f(m::round((101.0 - w_6890)));;
        self.g_GX_6357.set((x_6891 + 1));;
        self.g_ST_6283.r().gx_.set((self.g_GX_6357.get() as f64));;
        if (o_6889 < 0.03) {
            x_6891 = 68;;
            self.g_GX_6357.set(68);;
        }
        self.f_vl_619_0(x_6891, 2, (37 - 2), &c_2_9771, f64::NAN);
        self.f_vl_619_0((101 - 1), 2, (37 - 2), &c_2_9771, f64::NAN);
        self.f_hl_618_0(x_6891, 2, (101 - x_6891), &c_2_9771, f64::NAN);
        self.f_hl_618_0(x_6891, (37 - 1), (101 - x_6891), &d_2_9772, f64::NAN);
        if (x_6891 > 68) {
            self.f_vl_619_0((x_6891 + 1), (2 + 1), ((37 - 2) - 2), &d_2_9772, f64::NAN);
        }
    }

    fn f_sheets_947(&self, G_6791: &R<S10>) {
        let l_g_LINE_6353 = self.g_LINE_6353.sl();
        let mut g_6792: Ta<f64> = <Ta<f64>>::u();
        let mut a_6793: f64 = f64::NAN;
        let mut f_6794: Ta<u8> = <Ta<u8>>::u();
        let mut x_6795: i64 = 0;
        let mut y_6796: i64 = 0;
        let mut i_6797: i64 = 0;
        let mut j_6798: i64 = 0;
        let mut u_6799: f64 = f64::NAN;
        let mut q_6800: f64 = f64::NAN;
        let mut o_6801: i64 = 0;
        let mut s_6802: f64 = f64::NAN;
        let mut d_6803: f64 = f64::NAN;
        let mut i_2_9708: i64 = 0;
        let mut q_3_9713: f64 = f64::NAN;
        let mut j_2_9714: i64 = 0;
        g_6792 = G_6791.g_.get();
        a_6793 = self.f_clamp_2_3((((g_6792.get(1) * 0.75) + (g_6792.get(3) * 0.6)) - 0.1), 0, 1.7);
        f_6794 = self.g_fb_5.clone();
        d_6803 = (g_6792.get(8) * 0.5);
        if (a_6793 < 0.05) {
            return;
        }
        y_6796 = 2;;
        'l1: while (y_6796 < 37) {
            o_6801 = ((y_6796 * 128) * 3);;
            i_6797 = (9 * 3);;
            'l2: while (i_6797 < (101 * 3)) {
                l_g_LINE_6353.seti(i_6797, f_6794.geti((o_6801 + i_6797)));;
                i_6797 = i_6797 + 1;
            }
            x_6795 = 9;;
            'l3: while (x_6795 < 101) {
                'c3: {
                    if ((x_6795 > 63) && (x_6795 < self.g_GX_6357.get())) {
                        break 'c3;
                    }
                    u_6799 = ((self.g_CLN_6354.get(x_6795) - (((y_6796 as f64) - ((x_6795 as f64) * d_6803)) * 0.17)) + (self.g_TT_6280.get() * (1.6 + (g_6792.get(3) * 0.6))));;
                    q_6800 = (m::sin(u_6799) + (0.5 * m::sin(((u_6799 * 2.3) + ((x_6795 as f64) * 0.21)))));;
                    if (q_6800 <= (1.05 - (a_6793 * 0.5))) {
                        break 'c3;
                    }
                    j_6798 = (i64f(m::round((((q_6800 - 0.4) * a_6793) * 1.4))) * (if (self.g_CLN_6354.get(x_6795) > 3.0) { 1 } else { (-1) }));;
                    j_2_9714 = (self.f_clamp_2_1((x_6795 + j_6798), 9, (101 - 1)) * 3);;
                    i_2_9708 = (o_6801 + (x_6795 * 3));;
                    s_6802 = (1.0 + (0.12 * a_6793));;
                    q_3_9713 = (8.0 * a_6793);;
                    f_6794.set(i_2_9708, m::min(255.0, ((l_g_LINE_6353.get(j_2_9714) * s_6802) + q_3_9713)));;
                    f_6794.set((i_2_9708 + 1), m::min(255.0, ((l_g_LINE_6353.get((j_2_9714 + 1)) * s_6802) + q_3_9713)));;
                    f_6794.set((i_2_9708 + 2), m::min(255.0, ((l_g_LINE_6353.get((j_2_9714 + 2)) * s_6802) + (q_3_9713 * 1.3))));;
                }
                x_6795 = x_6795 + 1;
            }
            y_6796 = y_6796 + 1;
        }
    }

    fn f_spout_954(&self, G_6871: &R<S10>) {
        let mut i_6872: i64 = 0;
        let mut x_6873: f64 = f64::NAN;
        let mut y_6874: i64 = 0;
        let mut h_6875: f64 = f64::NAN;
        let mut q_6876: f64 = f64::NAN;
        let mut c_6877: Arr<f64> = <Arr<f64>>::u();
        c_6877 = self.f_mix_4(&G_6871.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (G_6871.g_.r().get(3) < 0.05) {
            return;
        }
        i_6872 = 0;;
        'l1: while (i_6872 < 6) {
            x_6873 = vg(&([15.0, 29.0, 43.0, 58.0, 73.0, 93.0]), i_6872);;
            h_6875 = (self.f_clamp_2_0((((G_6871.g_.r().get(3) * 1.8) - 0.2) - ((i_6872 as f64) * 0.12)), 0, 1) * 36.0);;
            y_6874 = 2;;
            'l2: while ((y_6874 as f64) < h_6875) {
                q_6876 = (m::sin(((((y_6874 as f64) * 0.4) - (self.g_TT_6280.get() * 9.0)) + ((i_6872 as f64) * 2.1))) + m::sin(((((y_6874 as f64) * 0.21) - (self.g_TT_6280.get() * 6.0)) + ((i_6872 * 5) as f64))));;
                if (q_6876 > (-0.3)) {
                    self.f_gp_902_2((x_6873 + (m::sin(((((y_6874 as f64) * 0.16) - (self.g_TT_6280.get() * 3.0)) + (i_6872 as f64))) * (0.4 + ((y_6874 as f64) * 0.03)))), y_6874, (if (q_6876 > 0.5) { 2 } else { 1 }), 1, &(if (q_6876 > 1.0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { c_6877.clone() }), 0.85);
                }
                y_6874 = y_6874 + 1;
            }
            i_6872 = i_6872 + 1;
        }
    }

    fn f_sprite_623(&self, rows_4139: &Arr<Sym>, pal_4140: &R<S28>, x_4141: i64, y_4142: i64, flip_4143: bool, a_4144: f64) {
        let mut j_4145: i64 = 0;
        let mut i_4146: i64 = 0;
        let mut w_4147: Sym = Sym(0);
        let mut n_4148: i64 = 0;
        let mut col_4149: Arr<f64> = <Arr<f64>>::u();
        j_4145 = 0;
        'l1: while (j_4145 < rows_4139.len()) {
            i_4146 = 0;
            w_4147 = rows_4139.get(j_4145);
            n_4148 = self.st.len(w_4147);
            'l2: while (i_4146 < n_4148) {
                col_4149 = pal_4140.dg(self.st.char_at(w_4147, ((if flip_4143 { ((n_4148 - 1) - i_4146) } else { i_4146 }) as f64)));
                if col_4149.clone().some() {
                    self.f_px_616_2((x_4141 + i_4146), (y_4142 + j_4145), &col_4149, a_4144);
                }
                i_4146 = i_4146 + 1;
            }
            j_4145 = j_4145 + 1;
        }
    }

    fn f_stuck_955(&self, G_6878: &R<S10>) {
        let mut a_6879: f64 = f64::NAN;
        let mut i_6880: i64 = 0;
        let mut u_6881: f64 = f64::NAN;
        let mut k_6882: i64 = 0;
        let mut x_6883: f64 = f64::NAN;
        let mut y_6884: f64 = f64::NAN;
        let mut c_6885: Arr<f64> = <Arr<f64>>::u();
        a_6879 = self.f_clamp_2_0(((G_6878.g_.r().get(8) * 1.4) - 0.4), 0, 1);
        if ((a_6879 < 0.1) || (G_6878.g_.r().get(4) > 0.4)) {
            return;
        }
        i_6880 = 0;;
        'l1: while (i_6880 < 4) {
            'c1: {
                if (self.f_hsh_900_0(((i_6880 as f64) * 8.3)) > a_6879) {
                    break 'c1;
                }
                u_6881 = ((self.g_TT_6280.get() * 0.13) + ((i_6880 as f64) * 0.23));;
                k_6882 = i64f(m::floor(u_6881));;
                u_6881 = (u_6881 - (k_6882 as f64));;
                x_6883 = (14.0 + (self.f_hsh_900_0((((i_6880 as f64) * 3.1) + ((k_6882 as f64) * 4.7))) * 44.0));;
                y_6884 = (9.0 + (self.f_hsh_900_0((((i_6880 as f64) * 5.9) + ((k_6882 as f64) * 2.3))) * 18.0));;
                c_6885 = self.f_O_916(&self.g_LFC_6350.get((i32i((i_6880 + k_6882)) & i32i(3))), 0.0);;
                if (u_6881 < 0.12) {
                    x_6883 = (x_6883 + ((0.12 - u_6881) * 280.0));;
                    y_6884 = (y_6884 - ((0.12 - u_6881) * 60.0));;
                    self.f_leafAt_939(x_6883, y_6884, m::sin(((self.g_TT_6280.get() * 9.0) + (i_6880 as f64))), &c_6885);
                } else {
                    if (u_6881 < 0.8) {
                        y_6884 = (y_6884 + ((u_6881 - 0.12) * 5.0));;
                        self.f_sprite_623(&self.g_LEAF_6368, &{ let t0: Arr<f64> = c_6885.clone(); let t1: Arr<f64> = self.f_mix_4(&c_6885, &Arr::of(vec![255.0, 240.0, 192.0]), 0.4); R::new(S28 { d: [JC::new(t0), JC::new(t1)], x: Default::default() }) }, i64f(m::round(x_6883)), (i64f(m::round(y_6884)) - 2), ((i_6880 % 2) == 1), f64::NAN);
                    } else {
                        x_6883 = (x_6883 - ((u_6881 - 0.8) * 420.0));;
                        y_6884 = (y_6884 - (((u_6881 - 0.8) * 20.0) - 3.0));;
                        self.f_leafAt_939(x_6883, y_6884, m::sin(((self.g_TT_6280.get() * 9.0) + (i_6880 as f64))), &c_6885);
                    }
                }
            }
            i_6880 = i_6880 + 1;
        }
    }

    fn f_mirror_956(&self, G_6886: &R<S10>) {
        let mut a_6887: f64 = f64::NAN;
        a_6887 = ((G_6886.ni_.get() * (0.5 + (0.5 * (1.0 - G_6886.g_.r().get(0))))) * (1.0 - (G_6886.g_.r().get(6) * 0.7)));
        if (a_6887 < 0.05) {
            return;
        }
        self.f_lite_904_3(92, 31, 11, 8, ((a_6887 * G_6886.fire_.get()) * 0.2), 1, 0.5, 0.2);
    }

    fn f_ledge_951(&self, G_6841: &R<S10>) {
        let mut g_6842: Ta<f64> = <Ta<f64>>::u();
        let mut x_6843: i64 = 0;
        let mut h_6844: i64 = 0;
        let mut w_6845: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6846: Arr<f64> = <Arr<f64>>::u();
        let mut i_6847: f64 = f64::NAN;
        let mut q_6848: f64 = f64::NAN;
        let mut a_6849: f64 = f64::NAN;
        let mut x_3_9739: i64 = 0;
        let mut i_3_9741: i64 = 0;
        let mut q_3_9743: f64 = f64::NAN;
        let mut h_2_9744: f64 = f64::NAN;
        let mut h_4_9746: i64 = 0;
        g_6842 = G_6841.g_.get();
        w_6845 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0);
        w2_6846 = self.f_O_916(&Arr::of(vec![200.0, 216.0, 248.0]), 0.0);
        if (((g_6842.get(4) > 0.03) || (g_6842.get(5) > 0.03)) || (g_6842.get(2) > 0.03)) {
            x_6843 = 9;;
            'l1: while (x_6843 < 101) {
                i_6847 = (if (x_6843 < 66) { (((x_6843 - 36).abs() as f64) / 27.0) } else { (((x_6843 - 84).abs() as f64) / 16.0) });;
                i_6847 = (i_6847 * i_6847);;
                q_6848 = self.f_hsh_900_0(((i64f(m::floor(((x_6843 as f64) / 3.0))) as f64) * 1.3));;
                h_6844 = i64f(m::round((((g_6842.get(4) * ((2.4 + (i_6847 * 3.4)) + (m::sin(((x_6843 as f64) * 0.21)) * 0.9))) * (0.85 + (0.15 * m::sin((self.g_TT_6280.get() * 0.1))))) + (g_6842.get(5) * ((1.4 + (i_6847 * 2.0)) + (q_6848 * 1.3))))));;
                if (h_6844 > 0) {
                    self.f_vl_619_0(x_6843, (37 - h_6844), h_6844, &w_6845, f64::NAN);
                    if (h_6844 > 2) {
                        self.f_vl_619_0(x_6843, ((37 - h_6844) + 2), (h_6844 - 2), &w2_6846, 0.55);
                    }
                }
                h_2_9744 = (g_6842.get(2) * ((0.8 + (i_6847 * 1.6)) + (self.f_hsh_900_0(((x_6843 as f64) * 1.7)) * 1.6)));;
                if (h_2_9744 > 1.0) {
                    self.f_vl_619_0(x_6843, (37 - i64f(m::floor(h_2_9744))), i64f(m::floor(h_2_9744)), &(if (self.f_hsh_900_0(((x_6843 as f64) * 3.1)) > 0.35) { Arr::of(vec![255.0, 255.0, 255.0]) } else { w2_6846.clone() }), f64::NAN);
                }
                x_6843 = x_6843 + 1;
            }
        }
        a_6849 = self.f_clamp_2_0(((m::max(g_6842.get(5), (g_6842.get(4) * 0.8)) * 1.3) - 0.3), 0, 1);;
        if (a_6849 > 0.03) {
            i_3_9741 = 0;;
            'l2: while (i_3_9741 < 13) {
                'c2: {
                    x_3_9739 = ((13 + (i_3_9741 * 7)) + i64f(m::round((self.f_hsh_900_0(((i_3_9741 as f64) * 3.7)) * 3.0))));;
                    if ((x_3_9739 > 62) && (x_3_9739 < 70)) {
                        break 'c2;
                    }
                    h_4_9746 = i64f(m::round(((1.5 + (self.f_hsh_900_0(((i_3_9741 as f64) * 5.1)) * 4.5)) * a_6849)));;
                    if (h_4_9746 < 1) {
                        break 'c2;
                    }
                    if (h_4_9746 > 2) {
                        self.f_vl_619_0((x_3_9739 + 1), 2, (i32i(h_4_9746) >> (1 & 31)), &Arr::of(vec![196.0, 220.0, 244.0]), 0.85);
                    }
                    self.f_vl_619_0(x_3_9739, 2, h_4_9746, &Arr::of(vec![238.0, 248.0, 255.0]), 0.9);
                    if (g_6842.get(5) > 0.3) {
                        q_3_9743 = ((self.g_TT_6280.get() * (0.4 + (self.f_hsh_900_1(i_3_9741) * 0.3))) + self.f_hsh_900_1((i_3_9741 * 7)));;
                        q_3_9743 = (q_3_9743 - (i64f(m::floor(q_3_9743)) as f64));;
                        if (q_3_9743 > 0.5) {
                            self.f_gp_902_1(x_3_9739, (((2 + h_4_9746) as f64) + (m::sq(((q_3_9743 - 0.5) * 2.0)) * 32.0)), 1, 2, &Arr::of(vec![232.0, 246.0, 255.0]), g_6842.get(5));
                        }
                    }
                }
                i_3_9741 = i_3_9741 + 1;
            }
        }
    }

    fn f_mist_949(&self, G_6818: &R<S10>) {
        let mut a_6819: f64 = f64::NAN;
        let mut f_6820: Ta<u8> = <Ta<u8>>::u();
        let mut x_6821: i64 = 0;
        let mut y_6822: i64 = 0;
        let mut q_6823: f64 = f64::NAN;
        let mut i_6824: i64 = 0;
        let mut c_6825: Arr<f64> = <Arr<f64>>::u();
        let mut v_6826: f64 = f64::NAN;
        let mut TR_6827: Ta<f32> = <Ta<f32>>::u();
        let mut z_6828: f64 = f64::NAN;
        let mut hd_6829: f64 = f64::NAN;
        let mut k_6830: i64 = 0;
        let mut i_2_9724: i64 = 0;
        let mut x_3_9728: i64 = 0;
        let mut q_3_9732: f64 = f64::NAN;
        a_6819 = self.f_clamp_2_0(G_6818.mb_.get(), 0, 1);
        f_6820 = self.g_fb_5.clone();
        c_6825 = self.f_mix_4(&G_6818.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 - (0.2 * G_6818.ni_.get())));
        TR_6827 = self.g_ST_6283.r().trk_.get();
        if (a_6819 < 0.05) {
            return;
        }
        let _ = TR_6827.fill(-9.0, f64::NAN, f64::NAN);
        i_6824 = 0;;
        'l1: while (i_6824 < 9) {
            z_6828 = ((self.g_TT_6280.get() * (0.045 + (self.f_hsh_900_1(i_6824) * 0.02))) + self.f_hsh_900_0(((i_6824 as f64) * 3.9)));;
            k_6830 = i64f(m::floor(z_6828));;
            z_6828 = (z_6828 - (k_6830 as f64));;
            x_6821 = i64f(m::floor((((9 + 2) as f64) + (self.f_hsh_900_0((((i_6824 as f64) * 2.1) + ((k_6830 as f64) * 3.7))) * 86.0))));;
            hd_6829 = (if (z_6828 < 0.62) { (8.0 + (30.0 * self.f_smooth01_150(z_6828, 0.0, 0.62))) } else { 38.0 });;
            v_6826 = self.f_clamp_2_0(((1.0 - z_6828) * 4.0), 0, 1);;
            TR_6827.set(x_6821, hd_6829);;
            TR_6827.set((x_6821 + 1), (hd_6829 - 3.0));;
            if (z_6828 < 0.62) {
                if ((x_6821 < 63) || (x_6821 > self.g_GX_6357.get())) {
                    self.f_gp_902_1(x_6821, (hd_6829 - 1.0), 1, 2, &Arr::of(vec![255.0, 255.0, 255.0]), (0.7 * a_6819));
                }
            } else {
                TR_6827.set(x_6821, (38.0 - ((1.0 - v_6826) * 40.0)));;
                TR_6827.set((x_6821 + 1), (TR_6827.get(x_6821) - 4.0));;
            }
            i_6824 = i_6824 + 1;
        }
        y_6822 = 2;;
        'l2: while (y_6822 < 37) {
            x_3_9728 = 9;;
            'l3: while (x_3_9728 < 101) {
                'c3: {
                    if ((x_3_9728 > 63) && (x_3_9728 < self.g_GX_6357.get())) {
                        break 'c3;
                    }
                    q_6823 = ((((self.g_MIST_6355.r().get(((y_6822 * 128) + x_3_9728)) - 0.72) + (a_6819 * 0.8)) * 1.5) * a_6819);;
                    if (q_6823 <= 0.03) {
                        break 'c3;
                    }
                    if (q_6823 > 0.74) {
                        q_6823 = 0.74;;
                    }
                    if ((y_6822 > 7) && ((y_6822 as f64) < TR_6827.get(x_3_9728))) {
                        q_6823 = (q_6823 * 0.15);;
                    }
                    q_3_9732 = ((i64f(m::round((q_6823 * 12.0))) as f64) / 12.0);;
                    i_2_9724 = (((y_6822 * 128) + x_3_9728) * 3);;
                    { let t0 = i_2_9724; let t1 = f_6820.geti(t0); let t2 = ((t1 as f64) + ((c_6825.get(0) - (f_6820.geti(i_2_9724) as f64)) * q_3_9732)); f_6820.set(t0, t2);  };
                    { let t3 = (i_2_9724 + 1); let t4 = f_6820.geti(t3); let t5 = ((t4 as f64) + ((c_6825.get(1) - (f_6820.geti((i_2_9724 + 1)) as f64)) * q_3_9732)); f_6820.set(t3, t5);  };
                    { let t6 = (i_2_9724 + 2); let t7 = f_6820.geti(t6); let t8 = ((t7 as f64) + ((c_6825.get(2) - (f_6820.geti((i_2_9724 + 2)) as f64)) * q_3_9732)); f_6820.set(t6, t8);  };
                }
                x_3_9728 = x_3_9728 + 1;
            }
            y_6822 = y_6822 + 1;
        }
    }

    fn f_drops_948(&self, G_6804: &R<S10>) {
        let mut g_6805: Ta<f64> = <Ta<f64>>::u();
        let mut a_6806: f64 = f64::NAN;
        let mut i_6807: i64 = 0;
        let mut u_6808: f64 = f64::NAN;
        let mut k_6809: i64 = 0;
        let mut x_6810: f64 = f64::NAN;
        let mut y_6811: f64 = f64::NAN;
        let mut q_6812: f64 = f64::NAN;
        let mut j_6813: f64 = f64::NAN;
        let mut sl_6814: f64 = f64::NAN;
        let mut c_6815: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6816: Arr<f64> = <Arr<f64>>::u();
        let mut v_6817: f64 = f64::NAN;
        g_6805 = G_6804.g_.get();
        a_6806 = self.f_clamp_2_0(((((g_6805.get(1) * 1.5) + (g_6805.get(12) * 0.4)) + (g_6805.get(6) * 0.2)) + (G_6804.mb_.get() * 0.2)), 0, 1);
        sl_6814 = (self.f_clamp_2_0((g_6805.get(10) - 0.45), 0, 1) * 1.1);
        c_6815 = self.f_mix_4(&G_6804.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        dk_6816 = self.f_mix_4(&G_6804.s0_.get(), &Arr::of(vec![32.0, 48.0, 80.0]), 0.3);
        if (a_6806 < 0.03) {
            return;
        }
        i_6807 = 0;;
        'l1: while (i_6807 < 26) {
            'c1: {
                if (self.f_hsh_900_0(((i_6807 as f64) * 6.7)) > a_6806) {
                    break 'c1;
                }
                u_6808 = (((self.g_TT_6280.get() * (0.06 + (self.f_hsh_900_1(i_6807) * 0.06))) * ((1.0 + g_6805.get(3)) + g_6805.get(8))) + self.f_hsh_900_0(((i_6807 as f64) * 4.4)));;
                k_6809 = i64f(m::floor(u_6808));;
                u_6808 = (u_6808 - (k_6809 as f64));;
                q_6812 = (if (u_6808 < 0.35) { 0.0 } else { (if (u_6808 < 0.55) { (self.f_smooth01_150(u_6808, 0.35, 0.55) * 0.3) } else { (if (u_6808 < 0.7) { 0.3 } else { (0.3 + (0.7 * self.f_smooth01_150(u_6808, 0.7, 1.0))) }) }) });;
                v_6817 = (5.0 + (self.f_hsh_900_0((((i_6807 as f64) * 9.3) + ((k_6809 as f64) * 1.3))) * 16.0));;
                y_6811 = self.f_lerp_3_2(v_6817, 36, q_6812);;
                x_6810 = ((((9 + 2) as f64) + (self.f_hsh_900_0((((i_6807 as f64) * 2.3) + ((k_6809 as f64) * 7.7))) * 90.0)) - ((y_6811 - v_6817) * sl_6814));;
                if ((x_6810 > 62.0) && (x_6810 < ((self.g_GX_6357.get() + 1) as f64))) {
                    break 'c1;
                }
                j_6813 = m::min(9.0, (y_6811 - v_6817));;
                'l2: while (j_6813 > 1.0) {
                    self.f_px_616_3((x_6810 + (j_6813 * sl_6814)), (y_6811 - j_6813), &c_6815, (0.5 * (1.0 - (j_6813 / 11.0))));
                    j_6813 = j_6813 - 1.0;
                }
                self.f_gp_902_0(x_6810, (y_6811 - 1.0), 1, 2, &c_6815, self.f_clamp_2_2((u_6808 * 9.0), 0.0, 1.0));
                self.f_gp_902_0((x_6810 + 1.0), y_6811, 1, 1, &dk_6816, (0.45 * self.f_clamp_2_0((u_6808 * 9.0), 0, 1)));
            }
            i_6807 = i_6807 + 1;
        }
    }

    fn f_gp_902_4(&self, x_6407: i64, y_6408: f64, w_6409: i64, h_6410: f64, c_6411: &Arr<f64>, a_6412: f64) {
        self.f_rect_617((x_6407 as f64), (i64f(m::round(y_6408)) as f64), (w_6409 as f64), h_6410, &c_6411, a_6412);
    }

    fn f_clumps_953(&self, G_6859: &R<S10>) {
        let mut g_6860: Ta<f64> = <Ta<f64>>::u();
        let mut a_6861: f64 = f64::NAN;
        let mut i_6862: i64 = 0;
        let mut u_6863: f64 = f64::NAN;
        let mut k_6864: i64 = 0;
        let mut x_6865: i64 = 0;
        let mut y_6866: f64 = f64::NAN;
        let mut q_6867: f64 = f64::NAN;
        let mut c_6868: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6869: Arr<f64> = <Arr<f64>>::u();
        let mut w_6870: i64 = 0;
        let mut k_3_9755: f64 = f64::NAN;
        let mut y_2_9757: i64 = 0;
        let mut q_2_9759: f64 = f64::NAN;
        g_6860 = G_6859.g_.get();
        a_6861 = (g_6860.get(12) * self.f_clamp_2_0((g_6860.get(5) * 2.0), 0, 1));
        c_6868 = self.f_O_916(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0);
        c2_6869 = self.f_O_916(&Arr::of(vec![180.0, 200.0, 228.0]), 0.0);
        if (a_6861 < 0.05) {
            return;
        }
        i_6862 = 0;;
        'l1: while (i_6862 < 18) {
            'c1: {
                if (self.f_hsh_900_0(((i_6862 as f64) * 3.9)) > (a_6861 * 1.1)) {
                    break 'c1;
                }
                u_6863 = ((self.g_TT_6280.get() * (0.07 + (self.f_hsh_900_0(((i_6862 as f64) * 1.1)) * 0.05))) + self.f_hsh_900_0(((i_6862 as f64) * 5.1)));;
                k_6864 = i64f(m::floor(u_6863));;
                u_6863 = (u_6863 - (k_6864 as f64));;
                x_6865 = i64f(m::round((((9 + 1) as f64) + (self.f_hsh_900_0((((i_6862 as f64) * 7.7) + ((k_6864 as f64) * 2.9))) * 86.0))));;
                if ((x_6865 > 59) && (x_6865 < (self.g_GX_6357.get() + 1))) {
                    break 'c1;
                }
                y_6866 = (5.0 + (self.f_hsh_900_0((((i_6862 as f64) * 2.2) + ((k_6864 as f64) * 5.5))) * 17.0));;
                q_6867 = (u_6863 * 5.0);;
                q_2_9759 = (((i64f(m::floor(q_6867)) as f64) + self.f_smooth01_150((q_6867 - (i64f(m::floor(q_6867)) as f64)), 0.3, 0.9)) / 5.0);;
                w_6870 = (3 + (i_6862 % 3));;
                if (u_6863 < 0.03) {
                    self.f_gp_902_1((x_6865 - 1), (y_6866 - 1.0), (w_6870 + 2), 1, &c_6868, 0.7);
                    self.f_gp_902_1((x_6865 + 1), (y_6866 - 2.0), 1, 5, &c_6868, 0.7);
                }
                k_3_9755 = y_6866;;
                y_2_9757 = i64f(m::round(self.f_lerp_3_2(y_6866, 36, q_2_9759)));;
                if (((y_2_9757 as f64) - k_3_9755) > 3.0) {
                    self.f_gp_902_4((x_6865 + 1), k_3_9755, 1, (((y_2_9757 as f64) - k_3_9755) - 1.0), &c_6868, 0.22);
                }
                self.f_rect_617((x_6865 as f64), ((y_2_9757 - 1) as f64), (w_6870 as f64), 2.0, &c_6868, f64::NAN);
                self.f_hl_618_0((x_6865 + (i_6862 % 2)), (y_2_9757 - 2), (w_6870 - 1), &c_6868, f64::NAN);
                self.f_hl_618_0(x_6865, (y_2_9757 + 1), w_6870, &c2_6869, f64::NAN);
                if ((i_6862 % 2) != 0) {
                    self.f_px_616_2((x_6865 + 1), (y_2_9757 + 2), &c2_6869, f64::NAN);
                }
            }
            i_6862 = i_6862 + 1;
        }
    }

    fn f_ferns_950(&self, G_6831: &R<S10>) {
        let mut lv_6832: f64 = f64::NAN;
        let mut f_6833: Ta<u8> = <Ta<u8>>::u();
        let mut x_6834: i64 = 0;
        let mut y_6835: i64 = 0;
        let mut o_6836: f64 = f64::NAN;
        let mut i_6837: i64 = 0;
        let mut c_6838: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6839: Arr<f64> = <Arr<f64>>::u();
        let mut q_6840: f64 = f64::NAN;
        let mut o_2_9734: Arr<f64> = <Arr<f64>>::u();
        lv_6832 = G_6831.frost_.get();
        f_6833 = self.g_fb_5.clone();
        if (lv_6832 < 0.02) {
            return;
        }
        c_6838 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &G_6831.s1_.get(), (0.1 * G_6831.ni_.get()));;
        c2_6839 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![228.0, 240.0, 255.0]), &Arr::of(vec![244.0, 228.0, 252.0]), G_6831.du_.get()), &Arr::of(vec![200.0, 220.0, 255.0]), G_6831.ni_.get());;
        y_6835 = 3;;
        'l1: while (y_6835 < 36) {
            x_6834 = 9;;
            'l2: while (x_6834 < 101) {
                'c2: {
                    o_6836 = self.g_FERN_6356.r().get(((y_6835 * 128) + x_6834));;
                    if ((!tr(o_6836) || (o_6836 > lv_6832)) || ((x_6834 > 63) && (x_6834 < self.g_GX_6357.get()))) {
                        break 'c2;
                    }
                    i_6837 = (((y_6835 * 128) + x_6834) * 3);;
                    q_6840 = (if ((lv_6832 - o_6836) < 0.05) { 0.95 } else { 0.76 });;
                    o_2_9734 = (if ((lv_6832 - o_6836) < 0.1) { c_6838.clone() } else { c2_6839.clone() });;
                    { let t0 = i_6837; let t1 = f_6833.geti(t0); let t2 = ((t1 as f64) + ((o_2_9734.get(0) - (f_6833.geti(i_6837) as f64)) * q_6840)); f_6833.set(t0, t2);  };
                    { let t3 = (i_6837 + 1); let t4 = f_6833.geti(t3); let t5 = ((t4 as f64) + ((o_2_9734.get(1) - (f_6833.geti((i_6837 + 1)) as f64)) * q_6840)); f_6833.set(t3, t5);  };
                    { let t6 = (i_6837 + 2); let t7 = f_6833.geti(t6); let t8 = ((t7 as f64) + ((o_2_9734.get(2) - (f_6833.geti((i_6837 + 2)) as f64)) * q_6840)); f_6833.set(t6, t8);  };
                }
                x_6834 = x_6834 + 1;
            }
            y_6835 = y_6835 + 1;
        }
    }

    fn f_outside_992(&self, G_7130: &R<S10>) {
        self.g_clip_6.x0_.set(9.0);;
        self.g_clip_6.x1_.set(101.0);;
        self.g_clip_6.y0_.set(2.0);;
        self.g_clip_6.y1_.set(37.0);;
        self.f_sky_917(&G_7130);
        self.f_heavens_921(&G_7130);
        self.f_shoot_922(&G_7130);
        self.f_land_926(&G_7130);
        self.f_banks_936(&G_7130, 18, 2, 3);
        self.f_tree_932(&G_7130, &self.g_TREES_6339.get(0));
        self.f_tree_932(&G_7130, &self.g_TREES_6339.get(1));
        self.f_barn_928(&G_7130);
        self.f_snowSlip_930(&G_7130);
        self.f_sheep_934(&G_7130);
        self.f_pump_931(&G_7130);
        self.f_water_927(&G_7130);
        self.f_banks_936(&G_7130, 24, 2, 5);
        self.f_truck_935(&G_7130);
        self.f_tree_932(&G_7130, &self.g_TREES_6339.get(2));
        self.f_apples_941(&G_7130);
        self.f_fence_933(&G_7130);
        self.f_tree_932(&G_7130, &self.g_TREES_6339.get(3));
        self.f_leavesOut_940(&G_7130);
        self.f_falling_937(&G_7130);
        if (G_7130.g_.r().get(2) > 0.02) {
            self.f_hail_952(&G_7130);
        }
        self.f_casement_957(&G_7130);
        self.f_sheets_947(&G_7130);
        self.f_spout_954(&G_7130);
        self.f_stuck_955(&G_7130);
        self.f_mirror_956(&G_7130);
        self.f_ledge_951(&G_7130);
        self.f_mist_949(&G_7130);
        self.f_drops_948(&G_7130);
        self.f_clumps_953(&G_7130);
        self.f_ferns_950(&G_7130);
    }

    fn f_capture_962(&self, fn_6911: u16) -> R<S29> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6912: Ta<u8> = <Ta<u8>>::u();
        let mut R_6913: R<S29> = <R<S29>>::u();
        let mut x_6914: i64 = 0;
        let mut y_6915: i64 = 0;
        let mut i_6916: i64 = 0;
        let mut j_6917: i64 = 0;
        let mut i_2_9785: [f64; 3] = <[f64; 3]>::u();
        sv_6912 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        R_6913 = R::new(S29 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), w_: JC::new(Arr::<f64>::of(vec![])), a_: JC::new(Arr::<f64>::of(vec![])), f_: JC::new(Arr::<f64>::of(vec![])) });
        self.f_noClip_19();
        i_6916 = 0;;
        'l1: while (i_6916 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6916, 1);;
            l_g_fb_5.seti((i_6916 + 1), 2);;
            l_g_fb_5.seti((i_6916 + 2), 3);;
            i_6916 = (i_6916 + 3);;
        }
        self.call2(fn_6911);
        y_6915 = 0;;
        'l2: while (y_6915 < 64) {
            x_6914 = 0;;
            'l3: while (x_6914 < 128) {
                'c3: {
                    j_6917 = (((y_6915 * 128) + x_6914) * 3);;
                    if (((l_g_fb_5.geti(j_6917) == 1) && (l_g_fb_5.geti((j_6917 + 1)) == 2)) && (l_g_fb_5.geti((j_6917 + 2)) == 3)) {
                        break 'c3;
                    }
                    let _ = R_6913.p_.r().push((j_6917 as f64));
                    let _ = { let t0 = R_6913.c_.get(); t0.push((l_g_fb_5.geti(j_6917) as f64)); t0.push((l_g_fb_5.geti((j_6917 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_6917 + 2)) as f64)); t0.len() };
                    i_2_9785 = self.f_lights_963_0(x_6914, y_6915);;
                    let _ = R_6913.w_.r().push(i_2_9785[0]);
                    let _ = R_6913.a_.r().push(i_2_9785[1]);
                    let _ = R_6913.f_.r().push(i_2_9785[2]);
                }
                x_6914 = x_6914 + 1;
            }
            y_6915 = y_6915 + 1;
        }
        self.g_fb_5.put(&sv_6912, f64::NAN);
        R_6913.c_.set(R_6913.c_.r().conv::<f32>());;
        R_6913.w_.set(R_6913.w_.r().conv::<f32>());;
        R_6913.a_.set(R_6913.a_.r().conv::<f32>());;
        R_6913.f_.set(R_6913.f_.r().conv::<f32>());;
        R_6913.p_.set(R_6913.p_.r().conv::<i32>());;
        return R_6913.clone();
    }

    fn f_toneBlit_964(&self, R_6923: &R<S29>, G_6924: &R<S10>, sun_6925: f64) {
        let mut f_6926: Ta<u8> = <Ta<u8>>::u();
        let mut sb_6927: f64 = f64::NAN;
        let mut n_6928: i64 = 0;
        let mut i_6929: i64 = 0;
        let mut j_6930: f64 = f64::NAN;
        let mut k_6931: i64 = 0;
        let mut l_6932: f64 = f64::NAN;
        let mut q_6933: f64 = f64::NAN;
        let mut u_6934: f64 = f64::NAN;
        let mut lr_6935: Arr<f64> = <Arr<f64>>::u();
        let mut r_6936: f64 = f64::NAN;
        let mut g_6937: f64 = f64::NAN;
        let mut b_6938: f64 = f64::NAN;
        let mut P_6939: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6940: Arr<f64> = <Arr<f64>>::u();
        let mut A_6941: Arr<f64> = <Arr<f64>>::u();
        let mut B_6942: Arr<f64> = <Arr<f64>>::u();
        let mut D_6943: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6944: f64 = f64::NAN;
        let mut fi_6945: f64 = f64::NAN;
        f_6926 = self.g_fb_5.clone();
        sb_6927 = { let t0 = sun_6925; if tr(t0) { t0 } else { 0.0 } };
        n_6928 = R_6923.p_.r().len();
        lr_6935 = G_6924.lr_.get();
        r_6936 = ((lr_6935.get(0) / 200.0) + (G_6924.fl_.get() * 0.2));
        g_6937 = ((lr_6935.get(1) / 200.0) + (G_6924.fl_.get() * 0.18));
        b_6938 = ((lr_6935.get(2) / 200.0) + (G_6924.fl_.get() * 0.24));
        P_6939 = R_6923.p_.get();
        Q_6940 = R_6923.c_.get();
        A_6941 = R_6923.w_.get();
        B_6942 = R_6923.a_.get();
        D_6943 = R_6923.f_.get();
        w1_6944 = G_6924.la_.get();
        fi_6945 = G_6924.fire_.get();
        i_6929 = 0;; k_6931 = 0;;
        'l1: while (i_6929 < n_6928) {
            j_6930 = P_6939.get(i_6929);;
            l_6932 = ((0.68 + (0.36 * A_6941.get(i_6929))) * (1.0 + sb_6927));;
            q_6933 = (B_6942.get(i_6929) * w1_6944);;
            u_6934 = (D_6943.get(i_6929) * fi_6945);;
            f_6926.setf(j_6930, m::min(255.0, (Q_6940.get(k_6931) * (((r_6936 * l_6932) + (1.0 * q_6933)) + (0.95 * u_6934)))));;
            f_6926.setf((j_6930 + 1.0), m::min(255.0, (Q_6940.get((k_6931 + 1)) * (((g_6937 * l_6932) + (0.72 * q_6933)) + (0.44 * u_6934)))));;
            f_6926.setf((j_6930 + 2.0), m::min(255.0, (Q_6940.get((k_6931 + 2)) * (((b_6938 * l_6932) + (0.36 * q_6933)) + (0.18 * u_6934)))));;
            i_6929 = i_6929 + 1; k_6931 = (k_6931 + 3);;
        }
    }

    fn f_fire_975(&self, G_7022: &R<S10>) {
        let mut x_7023: i64 = 0;
        let mut y_7024: i64 = 0;
        let mut h_7025: f64 = f64::NAN;
        let mut q_7026: f64 = f64::NAN;
        let mut f_7027: f64 = f64::NAN;
        let mut w_7028: f64 = f64::NAN;
        let mut p_7029: f64 = f64::NAN;
        let mut k_7030: i64 = 0;
        let mut i_7031: i64 = 0;
        let mut c_7032: [f64; 3] = <[f64; 3]>::u();
        let mut X_7033: i64 = 0;
        let mut B_7034: i64 = 0;
        let mut p_2_9830: f64 = f64::NAN;
        let mut h_2_9831: f64 = f64::NAN;
        let mut y_3_9834: f64 = f64::NAN;
        let mut q_3_9836: f64 = f64::NAN;
        f_7027 = G_7022.fi0_.get();
        w_7028 = (G_7022.g_.r().get(8) * (0.4 + (G_7022.gu_.get() * 0.6)));
        p_7029 = (self.g_TT_6280.get() / 13.0);
        k_7030 = i64f(m::floor(p_7029));
        X_7033 = 107;
        B_7034 = 56;
        p_2_9830 = ((p_7029 - (k_7030 as f64)) * 13.0);;
        self.f_rect_617((X_7033 as f64), 47.0, 16.0, 9.0, &Arr::of(vec![224.0, 96.0, 60.0]), self.f_clamp_2_2((f_7027 * 0.42), 0.0, 0.6));
        x_7023 = 0;;
        'l1: while (x_7023 < 16) {
            h_7025 = (((1.6 + (((7.6 * self.f_nz_906((((x_7023 as f64) * 0.42) + 3.0), (self.g_TT_6280.get() * 1.25))) * self.f_nz_906((((x_7023 as f64) * 0.2) + 20.0), ((self.g_TT_6280.get() * 0.6) + 7.0))) * 1.7)) + (w_7028 * 2.4)) * (0.45 + (0.6 * f_7027)));;
            h_2_9831 = m::min(9.0, (h_7025 * m::min(m::min(1.0, (0.45 + ((x_7023 as f64) * 0.2))), (0.45 + (((15 - x_7023) as f64) * 0.2)))));;
            y_7024 = 0;;
            'l2: while ((y_7024 as f64) < h_2_9831) {
                q_7026 = (((h_2_9831 - (y_7024 as f64)) / 8.0) + ((1.0 - ((y_7024 as f64) / 9.0)) * 0.16));;
                c_7032 = (if (q_7026 > 0.72) { [255.0, 244.0, 176.0] } else { (if (q_7026 > 0.42) { [255.0, 212.0, 92.0] } else { (if (q_7026 > 0.18) { [255.0, 156.0, 60.0] } else { [248.0, 108.0, 56.0] }) }) });;
                self.f_px_616_0((X_7033 + x_7023), ((B_7034 - 1) - y_7024), c_7032, f64::NAN);
                y_7024 = y_7024 + 1;
            }
            x_7023 = x_7023 + 1;
        }
        self.f_near_965_0(115, 52);
        self.f_hl_618_0(108, 55, 14, &Arr::of(vec![168.0, 72.0, 92.0]), f64::NAN);
        self.f_hl_618_0(109, 54, 6, &Arr::of(vec![200.0, 92.0, 84.0]), f64::NAN);
        self.f_hl_618_0(116, 54, 5, &Arr::of(vec![184.0, 80.0, 88.0]), f64::NAN);
        self.f_hl_618_0(110, 54, 3, &Arr::of(vec![255.0, 176.0, 88.0]), (0.4 + (0.4 * self.f_nz_906((self.g_TT_6280.get() * 0.8), 2.0))));
        if (p_2_9830 < 2.0) {
            i_7031 = 0;;
            'l3: while (i_7031 < 6) {
                'c3: {
                    q_3_9836 = (p_2_9830 - (self.f_hsh_900_1((i_7031 + k_7030)) * 0.7));;
                    if ((q_3_9836 < 0.0) || (q_3_9836 > 1.2)) {
                        break 'c3;
                    }
                    y_3_9834 = (53.0 - (q_3_9836 * 6.0));;
                    if (y_3_9834 < 47.0) {
                        break 'c3;
                    }
                    self.f_gp_902_0(((109.0 + (self.f_hsh_900_1(((i_7031 * 3) + k_7030)) * 12.0)) + m::sin(((q_3_9836 * 5.0) + (i_7031 as f64)))), y_3_9834, 1, 1, &Arr::of(vec![255.0, 240.0, 160.0]), (1.0 - (q_3_9836 * 0.6)));
                }
                i_7031 = i_7031 + 1;
            }
        }
        self.f_vl_619_0(115, 47, 9, &self.f_A_966(&Arr::of(vec![255.0, 208.0, 112.0])), f64::NAN);
        self.f_lite_904_3(115, 52, 30, 16, (G_7022.fire_.get() * 0.34), 1, 0.5, 0.18);
        self.f_lite_904_3(110, 60, 26, 6, (G_7022.fire_.get() * 0.22), 1, 0.5, 0.18);
    }

    fn f_lights_963_1(&self, x_6918: f64, y_6919: f64) -> [f64; 3] {
        let mut q_6920: f64 = f64::NAN;
        let mut a_6921: f64 = f64::NAN;
        let mut f_6922: f64 = f64::NAN;
        q_6920 = self.f_clamp_2_4((1.12 - (self.f_hyp_901_1(((x_6918 - 58.0) * 0.5), ((y_6919 - 44.0) * 0.9)) / 62.0)), 0.35, 1);
        a_6921 = (m::pow(self.f_clamp_2_0((1.06 - (self.f_hyp_901_1(((x_6918 - 66.0) * 0.78), ((y_6919 - 26.0) * 1.1)) / 52.0)), 0, 1), 1.3) * (if (y_6919 < 9.0) { 0.55 } else { (if (((y_6919 < 37.0) && (x_6918 > 5.0)) && (x_6918 < 105.0)) { 0.6 } else { 1.0 }) }));
        f_6922 = m::pow(self.f_clamp_2_0((1.05 - (self.f_hyp_901_1(((x_6918 - 115.0) * 0.62), ((y_6919 - 50.0) * 0.8)) / 40.0)), 0, 1), 1.2);
        return [q_6920, a_6921, f_6922];
    }

    fn f_near_965_1(&self, X_6946: f64, y_6947: f64) {
        let mut i_6948: [f64; 3] = <[f64; 3]>::u();
        let mut lr_6949: Arr<f64> = <Arr<f64>>::u();
        let mut q_6950: f64 = f64::NAN;
        let mut u_6951: f64 = f64::NAN;
        let mut l_6952: f64 = f64::NAN;
        i_6948 = self.f_lights_963_1(X_6946, { let t0 = y_6947; if tr(t0) { t0 } else { 46.0 } });
        lr_6949 = self.g_G0_6284.r().lr_.get();
        q_6950 = (i_6948[1] * self.g_G0_6284.r().la_.get());
        u_6951 = (i_6948[2] * self.g_G0_6284.r().fire_.get());
        l_6952 = (0.68 + (0.36 * i_6948[0]));
        self.g_LT_6379.set([(((((lr_6949.get(0) / 200.0) * l_6952) + q_6950) + (u_6951 * 0.95)) + (self.g_G0_6284.r().fl_.get() * 0.2)), (((((lr_6949.get(1) / 200.0) * l_6952) + (q_6950 * 0.72)) + (u_6951 * 0.44)) + (self.g_G0_6284.r().fl_.get() * 0.18)), (((((lr_6949.get(2) / 200.0) * l_6952) + (q_6950 * 0.36)) + (u_6951 * 0.18)) + (self.g_G0_6284.r().fl_.get() * 0.24))]);;
    }

    fn f_lb_903_2(&self, x0_6413: f64, y0_6414: i64, x1_6415: i64, y1_6416: f64, c_6417: &Arr<f64>, wd_6418: i64) {
        let mut n_6419: i64 = 0;
        let mut z_6420: i64 = 0;
        n_6419 = 1.max(i64f(m::round(m::max(m::abs(((x1_6415 as f64) - x0_6413)), m::abs((y1_6416 - (y0_6414 as f64)))))));
        z_6420 = 0;
        'l1: while (z_6420 <= n_6419) {
            self.f_rect_617((i64f(m::round((x0_6413 + ((((x1_6415 as f64) - x0_6413) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (i64f(m::round(((y0_6414 as f64) + (((y1_6416 - (y0_6414 as f64)) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (wd_6418 as f64), (wd_6418 as f64), &c_6417, f64::NAN);
            z_6420 = z_6420 + 1;
        }
    }

    fn f_disc_620_0(&self, cx_4117: i64, cy_4118: f64, r_4119: f64, c_4120: &Arr<f64>, a_4121: f64) {
        let mut rr_4122: f64 = f64::NAN;
        let mut i_4123: f64 = f64::NAN;
        let mut j_4124: f64 = f64::NAN;
        let mut i_2_8540: f64 = f64::NAN;
        rr_4122 = ((r_4119 * r_4119) + (r_4119 * 0.6));
        i_4123 = r_4119;
        j_4124 = (-r_4119);;
        'l1: while (j_4124 <= r_4119) {
            i_2_8540 = r_4119;;
            'l2: while ((i_2_8540 > 0.0) && (((i_2_8540 * i_2_8540) + (j_4124 * j_4124)) > rr_4122)) {
                i_2_8540 = i_2_8540 - 1.0;
            }
            self.f_rect_617(((cx_4117 as f64) - i_2_8540), (cy_4118 + j_4124), ((2.0 * i_2_8540) + 1.0), 1.0, &c_4120, a_4121);
            j_4124 = j_4124 + 1.0;
        }
    }

    fn f_hl_618_3(&self, x_4107: f64, y_4108: f64, w_4109: f64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, y_4108, w_4109, 1.0, &c_4110, a_4111);
    }

    fn f_vl_619_1(&self, x_4112: f64, y_4113: f64, h_4114: f64, c_4115: &Arr<f64>, a_4116: f64) {
        self.f_rect_617(x_4112, y_4113, 1.0, h_4114, &c_4115, a_4116);
    }

    fn f_pans_971(&self, G_6999: &R<S10>) {
        let mut P_7000: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_7001: i64 = 0;
        let mut z_7002: [f64; 3] = <[f64; 3]>::u();
        let mut a_7003: f64 = f64::NAN;
        let mut x_7004: i64 = 0;
        let mut y_7005: f64 = f64::NAN;
        let mut r_7006: f64 = f64::NAN;
        let mut c_7007: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7008: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7009: Arr<f64> = <Arr<f64>>::u();
        let mut l_7010: f64 = f64::NAN;
        let mut q_7011: f64 = f64::NAN;
        P_7000 = Arr::<[f64; 3]>::of(vec![[109.0, 4.0, 0.0], [118.0, 4.0, 1.7], [125.0, 2.0, 3.1]]);
        i_7001 = 0;;
        'l1: while (i_7001 < 3) {
            z_7002 = P_7000.get(i_7001);;
            r_7006 = z_7002[1];;
            a_7003 = (m::sin(((self.g_ST_6283.r().swp_.get() * 1.5) + z_7002[2])) * (0.04 + (0.24 * self.f_clamp_2_0((G_6999.g_.r().get(10) * ((G_6999.g_.r().get(14) * 0.7) + 0.25)), 0, 1))));;
            x_7004 = i64f(m::round((z_7002[0] + (m::sin(a_7003) * (4.0 + r_7006)))));;
            y_7005 = (14.0 + r_7006);;
            self.f_near_965_1(z_7002[0], y_7005);
            c_7007 = self.f_A_966(&Arr::of(vec![232.0, 136.0, 88.0]));;
            c1_7008 = self.f_A_966(&Arr::of(vec![255.0, 184.0, 136.0]));;
            c2_7009 = self.f_A_966(&Arr::of(vec![192.0, 104.0, 72.0]));;
            self.f_lb_903_2(z_7002[0], 11, x_7004, (y_7005 - r_7006), &self.f_A_966(&Arr::of(vec![124.0, 132.0, 168.0])), (if (i_7001 > 1) { 1 } else { 2 }));
            self.f_disc_620_0(x_7004, y_7005, r_7006, &c2_7009, f64::NAN);
            self.f_disc_620_0((x_7004 - (if (r_7006 > 2.0) { 0 } else { 0 })), y_7005, (r_7006 - 1.0), &c_7007, f64::NAN);
            if (r_7006 > 2.0) {
                self.f_hl_618_3((((x_7004 as f64) - r_7006) + 3.0), ((y_7005 - r_7006) + 2.0), r_7006, &c1_7008, f64::NAN);
                self.f_vl_619_1((((x_7004 as f64) - r_7006) + 2.0), ((y_7005 - r_7006) + 3.0), (r_7006 - 1.0), &c1_7008, f64::NAN);
            }
            l_7010 = self.f_clamp_2_2(((((G_6999.g_.r().get(0) * (1.0 - (0.4 * G_6999.ni_.get()))) + (G_6999.la_.get() * 0.7)) + (G_6999.fire_.get() * 0.5)) + G_6999.fl_.get()), 0.0, 1.0);;
            q_7011 = (((-1.7) + (1.5 * m::sin(((self.g_ST_6283.r().sd_.get() * 0.8) + ((i_7001 as f64) * 0.7))))) + (((G_6999.ni_.get() + G_6999.du_.get()) * 0.5) * m::sin(((self.g_TT_6280.get() * 0.4) + (i_7001 as f64)))));;
            self.f_gp_902_0((((x_7004 as f64) + (m::cos(q_7011) * (r_7006 - 1.0))) - (if (r_7006 > 2.0) { 0.5 } else { 0.0 })), (y_7005 + (m::sin(q_7011) * (r_7006 - 1.0))), (if (r_7006 > 2.0) { 2 } else { 1 }), (if (r_7006 > 2.0) { 2 } else { 1 }), &Arr::of(vec![255.0, 248.0, 220.0]), l_7010);
            if (r_7006 > 2.0) {
                self.f_gp_902_0(((x_7004 as f64) + (m::cos((q_7011 + 0.5)) * (r_7006 - 1.0))), (y_7005 + (m::sin((q_7011 + 0.5)) * (r_7006 - 1.0))), 1, 1, &Arr::of(vec![255.0, 228.0, 176.0]), (l_7010 * 0.8));
                self.f_gp_902_0(((x_7004 as f64) + (m::cos((q_7011 - 0.5)) * (r_7006 - 1.0))), (y_7005 + (m::sin((q_7011 - 0.5)) * (r_7006 - 1.0))), 1, 1, &Arr::of(vec![255.0, 228.0, 176.0]), (l_7010 * 0.8));
            }
            i_7001 = i_7001 + 1;
        }
    }

    fn f_shaft_967(&self, u_6955: f64) -> i64 {
        return (if (((u_6955 > 10.0) && (u_6955 < 63.0)) || ((u_6955 > 69.0) && (u_6955 < 100.0))) { 1 } else { 0 });
    }

    fn f_patches_968(&self, G_6956: &R<S10>) {
        let mut g_6957: Ta<f64> = <Ta<f64>>::u();
        let mut d_6958: f64 = f64::NAN;
        let mut a_6959: f64 = f64::NAN;
        let mut x_6960: i64 = 0;
        let mut y_6961: i64 = 0;
        let mut z_6962: i64 = 0;
        let mut u_6963: f64 = f64::NAN;
        let mut q_6964: f64 = f64::NAN;
        let mut i_6965: i64 = 0;
        let mut f_6966: Ta<u8> = <Ta<u8>>::u();
        let mut c_6967: Arr<f64> = <Arr<f64>>::u();
        let mut dn_6968: f64 = f64::NAN;
        let mut mv_6969: f64 = f64::NAN;
        let mut sl_6970: f64 = f64::NAN;
        let mut sx_6971: i64 = 0;
        let mut c0_6972: f64 = f64::NAN;
        let mut c1_6973: f64 = f64::NAN;
        let mut c2_6974: f64 = f64::NAN;
        let mut k_6975: f64 = f64::NAN;
        let mut y_3_9793: i64 = 0;
        let mut y_4_9794: i64 = 0;
        let mut q_3_9797: f64 = f64::NAN;
        let mut q_4_9798: f64 = f64::NAN;
        let mut q_5_9799: f64 = f64::NAN;
        let mut x_3_9801: i64 = 0;
        let mut x_4_9802: i64 = 0;
        let mut i_3_9804: i64 = 0;
        let mut i_4_9805: i64 = 0;
        let mut u_3_9807: f64 = f64::NAN;
        let mut u_4_9808: f64 = f64::NAN;
        g_6957 = G_6956.g_.get();
        d_6958 = G_6956.du_.get();
        a_6959 = ((((g_6957.get(0) * self.f_lerp_3_0(self.f_lerp_3_0(0.46, 0.62, d_6958), 0.46, G_6956.ni_.get())) + (g_6957.get(4) * 0.08)) + (G_6956.fl_.get() * 0.3)) + (g_6957.get(9) * 0.07));
        f_6966 = self.g_fb_5.clone();
        c_6967 = G_6956.bm_.get();
        dn_6968 = self.f_clamp_2_0((d_6958 + G_6956.ni_.get()), 0, 1);
        mv_6969 = (9.0 * m::sin((self.g_ST_6283.r().sd_.get() * 0.8)));
        sl_6970 = self.f_lerp_3_2(1.5, 0, dn_6968);
        sx_6971 = (if (G_6956.ni_.get() > 0.5) { 76 } else { 74 });
        c0_6972 = (c_6967.get(0) / 255.0);
        c1_6973 = (c_6967.get(1) / 255.0);
        c2_6974 = (c_6967.get(2) / 255.0);
        if (a_6959 > 0.02) {
            y_6961 = 37;;
            'l1: while (y_6961 < 57) {
                'c1: {
                    if ((y_6961 > 37) && (y_6961 < 45)) {
                        break 'c1;
                    }
                    z_6962 = ((y_6961 - 45) + 1);;
                    if (y_6961 == 37) {
                        z_6962 = 0;;
                    }
                    q_6964 = (1.0 + (((z_6962 as f64) * 0.045) * dn_6968));;
                    x_6960 = 3;; i_6965 = (((y_6961 * 128) + 3) * 3);;
                    'l2: while (x_6960 < 102) {
                        'c2: {
                            u_6963 = (((((sx_6971 as f64) + ((((x_6960 as f64) + 0.5) - (sx_6971 as f64)) / q_6964)) + (sl_6970 * (z_6962 as f64))) + (5.0 * (1.0 - dn_6968))) - (mv_6969 * (if (y_6961 == 37) { 0.4 } else { 1.0 })));;
                            if !(self.f_shaft_967(u_6963) != 0) {
                                break 'c2;
                            }
                            k_6975 = (a_6959 * (1.0 - ((z_6962 as f64) * 0.015)));;
                            if ((z_6962 > 1) && ((((u_6963 > 12.0) && (u_6963 < 18.0)) || ((u_6963 > 23.0) && (u_6963 < 28.0))) || ((u_6963 > 83.5) && (u_6963 < 85.5)))) {
                                k_6975 = (k_6975 * 0.3);;
                            }
                            if (G_6956.pw_.get() > 0.02) {
                                k_6975 = (k_6975 * ((1.0 - G_6956.pw_.get()) + (G_6956.pw_.get() * self.f_clamp_2_3((1.8 - (m::abs((((x_6960 as f64) - G_6956.pool_.get()) + 4.0)) / 13.0)), 0, 1.35))));;
                            }
                            f_6966.set(i_6965, m::min(255.0, ((f_6966.geti(i_6965) as f64) * (1.0 + (k_6975 * c0_6972)))));;
                            f_6966.set((i_6965 + 1), m::min(255.0, ((f_6966.geti((i_6965 + 1)) as f64) * (1.0 + (k_6975 * c1_6973)))));;
                            f_6966.set((i_6965 + 2), m::min(255.0, ((f_6966.geti((i_6965 + 2)) as f64) * (1.0 + (k_6975 * c2_6974)))));;
                        }
                        x_6960 = x_6960 + 1; i_6965 = (i_6965 + 3);;
                    }
                }
                y_6961 = y_6961 + 1;
            }
        }
        u_3_9807 = ((g_6957.get(1) * 0.17) * (1.0 - (g_6957.get(8) * 0.5)));;
        if (u_3_9807 > 0.02) {
            y_3_9793 = 45;;
            'l3: while (y_3_9793 < 57) {
                x_3_9801 = 3;;
                'l4: while (x_3_9801 < 102) {
                    q_3_9797 = (1.0 + ((u_3_9807 * 1.5) * (self.f_nz_906(((((x_3_9801 as f64) * 0.2) + ((y_3_9793 as f64) * 0.12)) + 5.0), (((y_3_9793 as f64) * 0.3) - (self.g_TT_6280.get() * 1.2))) - 0.5)));;
                    i_3_9804 = (((y_3_9793 * 128) + x_3_9801) * 3);;
                    f_6966.set(i_3_9804, m::min(255.0, ((f_6966.geti(i_3_9804) as f64) * q_3_9797)));;
                    f_6966.set((i_3_9804 + 1), m::min(255.0, ((f_6966.geti((i_3_9804 + 1)) as f64) * q_3_9797)));;
                    f_6966.set((i_3_9804 + 2), m::min(255.0, ((f_6966.geti((i_3_9804 + 2)) as f64) * q_3_9797)));;
                    x_3_9801 = x_3_9801 + 1;
                }
                y_3_9793 = y_3_9793 + 1;
            }
        }
        u_4_9808 = (((g_6957.get(0) * (1.0 - (G_6956.ni_.get() * 0.6))) * 0.26) * (1.0 - g_6957.get(9)));;
        if (G_6956.pw_.get() > 0.02) {
            u_4_9808 = (u_4_9808 * ((1.0 - G_6956.pw_.get()) + (G_6956.pw_.get() * self.f_clamp_2_3(((G_6956.pool_.get() - 52.0) / 20.0), 0, 1.2))));;
        }
        if (u_4_9808 > 0.02) {
            y_4_9794 = 10;;
            'l5: while (y_4_9794 < 38) {
                x_4_9802 = 104;;
                'l6: while (x_4_9802 < 128) {
                    'c6: {
                        q_4_9798 = (m::sin(((((x_4_9802 as f64) * 0.42) + (m::sin((((y_4_9794 as f64) * 0.33) + (self.g_TT_6280.get() * 0.7))) * 2.0)) + (self.g_TT_6280.get() * 0.5))) + m::sin((((((y_4_9794 as f64) * 0.5) - ((x_4_9802 as f64) * 0.2)) - (self.g_TT_6280.get() * 0.6)) + self.g_ST_6283.r().sd_.get())));;
                        if (q_4_9798 < 0.9) {
                            break 'c6;
                        }
                        q_5_9799 = (1.0 + (u_4_9808 * m::min(1.0, ((q_4_9798 - 0.9) * 2.0))));;
                        i_4_9805 = (((y_4_9794 * 128) + x_4_9802) * 3);;
                        f_6966.set(i_4_9805, m::min(255.0, ((f_6966.geti(i_4_9805) as f64) * q_5_9799)));;
                        f_6966.set((i_4_9805 + 1), m::min(255.0, ((f_6966.geti((i_4_9805 + 1)) as f64) * q_5_9799)));;
                        f_6966.set((i_4_9805 + 2), m::min(255.0, ((f_6966.geti((i_4_9805 + 2)) as f64) * q_5_9799)));;
                    }
                    x_4_9802 = x_4_9802 + 1;
                }
                y_4_9794 = y_4_9794 + 1;
            }
        }
    }

    fn f_lb_903_3(&self, x0_6413: f64, y0_6414: i64, x1_6415: f64, y1_6416: f64, c_6417: &Arr<f64>, wd_6418: i64) {
        let mut n_6419: i64 = 0;
        let mut z_6420: i64 = 0;
        n_6419 = 1.max(i64f(m::round(m::max(m::abs((x1_6415 - x0_6413)), m::abs((y1_6416 - (y0_6414 as f64)))))));
        z_6420 = 0;
        'l1: while (z_6420 <= n_6419) {
            self.f_rect_617((i64f(m::round((x0_6413 + (((x1_6415 - x0_6413) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (i64f(m::round(((y0_6414 as f64) + (((y1_6416 - (y0_6414 as f64)) * (z_6420 as f64)) / (n_6419 as f64))))) as f64), (wd_6418 as f64), (wd_6418 as f64), &c_6417, f64::NAN);
            z_6420 = z_6420 + 1;
        }
    }

    fn f_herbs_977(&self, G_7042: &R<S10>) {
        let mut w_7043: f64 = f64::NAN;
        let mut a_7044: f64 = f64::NAN;
        let mut i_7045: i64 = 0;
        let mut x_7046: f64 = f64::NAN;
        let mut y_7047: f64 = f64::NAN;
        let mut q_7048: f64 = f64::NAN;
        let mut c_7049: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7050: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7051: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9844: Arr<f64> = <Arr<f64>>::u();
        let mut c1_2_9845: Arr<f64> = <Arr<f64>>::u();
        let mut c2_2_9846: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9847: i64 = 0;
        let mut x_3_9849: f64 = f64::NAN;
        let mut q_3_9852: f64 = f64::NAN;
        w_7043 = (G_7042.g_.r().get(10) * (0.25 + (0.75 * G_7042.g_.r().get(14))));
        a_7044 = ((m::sin((self.g_ST_6283.r().swp_.get() * 1.3)) * (0.5 + (w_7043 * 0.9))) - (w_7043 * (0.6 + (2.6 * G_7042.gl_.get()))));
        self.f_near_965_0(16, 30);
        c_7049 = self.f_A_966(&Arr::of(vec![76.0, 184.0, 120.0]));;
        c1_7050 = self.f_A_966(&Arr::of(vec![148.0, 224.0, 132.0]));;
        c2_7051 = self.f_A_966(&Arr::of(vec![47.0, 144.0, 104.0]));;
        i_7045 = 0;;
        'l1: while (i_7045 < 9) {
            x_7046 = (14.0 + (Arr::<f64>::of(vec![-3.0, 0.0, 3.0, -2.0, 2.0, 0.0, -4.0, 4.0, 1.0])).get(i_7045));;
            y_7047 = (Arr::<f64>::of(vec![30.0, 30.0, 30.0, 27.0, 27.0, 25.0, 28.0, 28.0, 28.0])).get(i_7045);;
            q_7048 = ((33.0 - y_7047) / 8.0);;
            x_7046 = (x_7046 + ((a_7044 * q_7048) + (m::sin(((self.g_ST_6283.r().swp_.get() * 2.0) + ((i_7045 as f64) * 1.9))) * (0.25 + (w_7043 * 0.5)))));;
            self.f_gp_902_0((x_7046 - 1.0), y_7047, 3, 2, &(if ((i_7045 % 3) != 0) { c_7049.clone() } else { c2_7051.clone() }), f64::NAN);
            self.f_gp_902_0((x_7046 - ((i_7045 % 2) as f64)), y_7047, 2, 1, &c1_7050, f64::NAN);
            i_7045 = i_7045 + 1;
        }
        self.f_near_965_0(26, 28);
        c_2_9844 = self.f_A_966(&Arr::of(vec![108.0, 184.0, 144.0]));;
        c1_2_9845 = self.f_A_966(&Arr::of(vec![168.0, 124.0, 240.0]));;
        c2_2_9846 = self.f_A_966(&Arr::of(vec![220.0, 196.0, 255.0]));;
        i_2_9847 = 0;;
        'l2: while (i_2_9847 < 4) {
            q_3_9852 = vg(&([5.0, 8.0, 7.0, 4.0]), i_2_9847);;
            x_3_9849 = ((((24.0 + ((i_2_9847 as f64) * 1.7)) + vg(&([(-2.6), (-0.8), 1.2, 3.0]), i_2_9847)) + ((a_7044 * q_3_9852) * 0.14)) + (m::sin(((self.g_ST_6283.r().swp_.get() * 1.7) + (i_2_9847 as f64))) * 0.3));;
            self.f_lb_903_3((24.0 + ((i_2_9847 as f64) * 1.6)), 31, x_3_9849, (31.0 - q_3_9852), &c_2_9844, 1);
            self.f_gp_902_0(x_3_9849, (28.0 - q_3_9852), 2, 4, &c1_2_9845, f64::NAN);
            self.f_gp_902_0(x_3_9849, (28.0 - q_3_9852), 1, 3, &c2_2_9846, f64::NAN);
            i_2_9847 = i_2_9847 + 1;
        }
        self.f_gp_902_3(23, 29, 8, 3, &c_2_9844, f64::NAN);
        self.f_gp_902_2((24.0 + (a_7044 * 0.2)), 27, 3, 2, &c_2_9844, f64::NAN);
        self.f_gp_902_2((28.0 + (a_7044 * 0.2)), 28, 2, 1, &c_2_9844, f64::NAN);
    }

    fn f_tap_976(&self, G_7035: &R<S10>) {
        let mut p_7036: f64 = f64::NAN;
        let mut y_7037: f64 = f64::NAN;
        let mut c_7038: Arr<f64> = <Arr<f64>>::u();
        let mut x_7039: i64 = 0;
        let mut q_7040: f64 = f64::NAN;
        let mut w_7041: Arr<f64> = <Arr<f64>>::u();
        let mut w_2_9839: f64 = f64::NAN;
        let mut q_3_9841: f64 = f64::NAN;
        let mut y_2_9842: f64 = f64::NAN;
        p_7036 = (((self.g_TT_6280.get() * 0.42) + 0.1) % 1.0);
        c_7038 = Arr::of(vec![244.0, 252.0, 255.0]);
        self.f_near_965_0(84, 50);
        w_7041 = self.f_mix_4(&self.f_mix_4(&self.f_A_966(&Arr::of(vec![140.0, 200.0, 236.0])), &G_7035.s1_.get(), 0.3), &G_7035.bm_.get(), (0.2 * G_7035.g_.r().get(0)));;
        self.f_rect_617(75.0, 49.0, 21.0, 5.0, &w_7041, f64::NAN);
        x_7039 = 75;;
        'l1: while (x_7039 < 96) {
            q_7040 = (m::sin((((x_7039 as f64) * 0.5) + (self.g_TT_6280.get() * 0.9))) + m::sin((((x_7039 as f64) * 0.23) - (self.g_TT_6280.get() * 0.6))));;
            if (q_7040 > 0.7) {
                self.f_px_616_2(x_7039, (51 + (i32i(x_7039) & i32i(1))), &self.f_mix_4(&w_7041, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), f64::NAN);
            }
            x_7039 = x_7039 + 1;
        }
        self.f_hl_618_0(75, 49, 21, &self.f_mix_4(&w_7041, &G_7035.s0_.get(), 0.35), f64::NAN);
        if (p_7036 < 0.5) {
            self.f_gp_902_3(78, 38, (if (p_7036 > 0.16) { 2 } else { 1 }), (if (p_7036 > 0.36) { 2 } else { 1 }), &c_7038, 0.95);
        } else {
            if (p_7036 < 0.66) {
                y_7037 = ((p_7036 - 0.5) / 0.16);;
                self.f_gp_902_1(78, (39.0 + ((y_7037 * y_7037) * 11.0)), 2, 2, &c_7038, f64::NAN);
            } else {
                y_2_9842 = ((p_7036 - 0.66) / 0.34);;
                if (y_2_9842 < 0.5) {
                    self.f_gp_902_0((77.0 - (y_2_9842 * 5.0)), (49.0 - (m::sin((y_2_9842 * 6.283185307179586)) * 4.0)), 1, 1, &c_7038, f64::NAN);
                    self.f_gp_902_0((80.0 + (y_2_9842 * 5.0)), (49.0 - (m::sin((y_2_9842 * 6.283185307179586)) * 3.0)), 1, 1, &c_7038, f64::NAN);
                }
                q_3_9841 = m::min(8.0, (1.0 + (y_2_9842 * 10.0)));;
                w_2_9839 = (0.9 * (1.0 - y_2_9842));;
                self.f_hl_618_0(75.max(i64f(m::round((78.0 - (q_3_9841 * 0.6))))), 50, (i64f(m::round((q_3_9841 * 1.2))) + 1), &Arr::of(vec![255.0, 255.0, 255.0]), (w_2_9839 * 0.8));
                self.f_hl_618_0(75.max(i64f(m::round((78.0 - (q_3_9841 * 0.6))))), 53, (i64f(m::round((q_3_9841 * 1.2))) + 1), &Arr::of(vec![255.0, 255.0, 255.0]), (w_2_9839 * 0.6));
                if (q_3_9841 < 4.0) {
                    self.f_gp_902_2((78.0 - q_3_9841), 51, 1, 2, &Arr::of(vec![255.0, 255.0, 255.0]), w_2_9839);
                }
                self.f_gp_902_2((79.0 + q_3_9841), 51, 1, 2, &Arr::of(vec![255.0, 255.0, 255.0]), w_2_9839);
            }
        }
    }

    fn f_lite_904_5(&self, cx_6421: f64, cy_6422: i64, rx_6423: i64, ry_6424: i64, g_6425: f64, r1_6426: i64, g1_6427: f64, b1_6428: f64) {
        let mut ya_6429: f64 = f64::NAN;
        let mut yb_6430: f64 = f64::NAN;
        let mut xa_6431: f64 = f64::NAN;
        let mut xb_6432: f64 = f64::NAN;
        let mut x_6433: f64 = f64::NAN;
        let mut y_6434: f64 = f64::NAN;
        let mut d_6435: f64 = f64::NAN;
        let mut v_6436: f64 = f64::NAN;
        let mut i_6437: f64 = f64::NAN;
        let mut f_6438: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9543: f64 = f64::NAN;
        if (g_6425 < 0.02) {
            return;
        }
        ya_6429 = m::max(self.g_clip_6.y0_.get(), ((cy_6422 - ry_6424) as f64));
        yb_6430 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6422 + ry_6424) as f64));
        xa_6431 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6421 - (rx_6423 as f64)))) as f64));
        xb_6432 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6421 + (rx_6423 as f64)))) as f64));
        f_6438 = self.g_fb_5.clone();
        y_6434 = ya_6429;;
        'l1: while (y_6434 <= yb_6430) {
            v_6436 = ((y_6434 - (cy_6422 as f64)) / (ry_6424 as f64));;
            v_6436 = (v_6436 * v_6436);;
            x_6433 = xa_6431;; i_6437 = (((y_6434 * 128.0) + xa_6431) * 3.0);;
            'l2: while (x_6433 <= xb_6432) {
                'c2: {
                    d_6435 = ((x_6433 - cx_6421) / (rx_6423 as f64));;
                    d_2_9543 = ((1.0 - (d_6435 * d_6435)) - v_6436);;
                    if (d_2_9543 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9543 = (d_2_9543 * ((d_2_9543 * g_6425) * 255.0));;
                    f_6438.setf(i_6437, m::min(255.0, ((f_6438.getif(i_6437) as f64) + (d_2_9543 * (r1_6426 as f64)))));;
                    f_6438.setf((i_6437 + 1.0), m::min(255.0, ((f_6438.getif((i_6437 + 1.0)) as f64) + (d_2_9543 * g1_6427))));;
                    f_6438.setf((i_6437 + 2.0), m::min(255.0, ((f_6438.getif((i_6437 + 2.0)) as f64) + (d_2_9543 * b1_6428))));;
                }
                x_6433 = x_6433 + 1.0; i_6437 = (i_6437 + 3.0);;
            }
            y_6434 = y_6434 + 1.0;
        }
    }

    fn f_lamp_979(&self, G_7068: &R<S10>) {
        let mut g_7069: Ta<f64> = <Ta<f64>>::u();
        let mut w_7070: f64 = f64::NAN;
        let mut a_7071: f64 = f64::NAN;
        let mut x_7072: i64 = 0;
        let mut y_7073: i64 = 0;
        let mut on_7074: f64 = f64::NAN;
        let mut c_7075: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7076: Arr<f64> = <Arr<f64>>::u();
        g_7069 = G_7068.g_.get();
        w_7070 = self.f_clamp_2_3((((g_7069.get(10) * g_7069.get(14)) * 0.8) + (g_7069.get(8) * 0.9)), 0, 1.2);
        a_7071 = (m::sin((self.g_TT_6280.get() * 1.9)) * (0.02 + (0.2 * w_7070)));
        x_7072 = i64f(m::round((66.0 + (m::sin(a_7071) * 9.0))));
        y_7073 = 6;
        on_7074 = self.f_clamp_2_2((G_7068.la_.get() * 1.5), 0.0, 1.0);
        self.f_near_965_0(66, 8);
        self.f_lb_903_1(66, 0, x_7072, (y_7073 - 1), &self.f_A_966(&Arr::of(vec![108.0, 108.0, 144.0])), 1);
        c_7075 = self.f_mix_4(&self.f_A_966(&Arr::of(vec![76.0, 144.0, 220.0])), &Arr::of(vec![140.0, 192.0, 255.0]), (on_7074 * 0.35));;
        c1_7076 = self.f_A_966(&Arr::of(vec![148.0, 196.0, 252.0]));;
        self.f_hl_618_0((x_7072 - 1), y_7073, 3, &c1_7076, f64::NAN);
        self.f_hl_618_0((x_7072 - 3), (y_7073 + 1), 7, &c_7075, f64::NAN);
        self.f_hl_618_0((x_7072 - 4), (y_7073 + 2), 9, &c_7075, f64::NAN);
        self.f_hl_618_0((x_7072 - 5), (y_7073 + 3), 11, &c_7075, f64::NAN);
        self.f_hl_618_0((x_7072 - 5), (y_7073 + 4), 11, &self.f_A_966(&Arr::of(vec![60.0, 116.0, 188.0])), f64::NAN);
        self.f_px_616_2((x_7072 - 3), (y_7073 + 2), &c1_7076, f64::NAN);
        self.f_px_616_2((x_7072 - 4), (y_7073 + 3), &c1_7076, f64::NAN);
        self.f_hl_618_0((x_7072 - 2), (y_7073 + 5), 5, &self.f_mix_4(&self.f_A_966(&Arr::of(vec![232.0, 228.0, 224.0])), &Arr::of(vec![255.0, 248.0, 200.0]), on_7074), f64::NAN);
        if (on_7074 > 0.05) {
            self.f_lite_904_3(x_7072, (y_7073 + 7), 9, 7, (on_7074 * 0.36), 1, 0.8, 0.42);
            self.f_lite_904_5(((x_7072 as f64) - (a_7071 * 20.0)), 34, 52, 27, (G_7068.la_.get() * 0.2), 1, 0.7, 0.3);
        }
    }

    fn f_beam_969(&self, G_6976: &R<S10>) {
        let mut g_6977: Ta<f64> = <Ta<f64>>::u();
        let mut dn_6978: f64 = f64::NAN;
        let mut a_6979: f64 = f64::NAN;
        let mut i_6980: i64 = 0;
        let mut x_6981: f64 = f64::NAN;
        let mut y_6982: f64 = f64::NAN;
        let mut z_6983: f64 = f64::NAN;
        let mut q_6984: f64 = f64::NAN;
        g_6977 = G_6976.g_.get();
        dn_6978 = self.f_clamp_2_0((G_6976.du_.get() + G_6976.ni_.get()), 0, 1);
        a_6979 = (((self.f_clamp_2_0(((g_6977.get(0) * 1.4) - 0.4), 0, 1) * self.f_lerp_3_0(0.13, 0.12, dn_6978)) * (1.0 - (G_6976.ni_.get() * 0.35))) * (1.0 - g_6977.get(9)));
        if (a_6979 < 0.01) {
            return;
        }
        i_6980 = 0;;
        'l1: while (i_6980 < 20) {
            z_6983 = self.f_hsh_900_0(((i_6980 as f64) * 1.3));;
            x_6981 = (14.0 + ((((self.f_hsh_900_0(((i_6980 as f64) * 3.7)) * 82.0) + (self.g_TT_6280.get() * (0.7 + z_6983))) + (m::sin(((self.g_TT_6280.get() * 0.5) + (i_6980 as f64))) * 2.0)) % 82.0));;
            y_6982 = (26.0 + (((((self.f_hsh_900_0(((i_6980 as f64) * 8.1)) * 26.0) - (self.g_TT_6280.get() * (0.5 + (z_6983 * 0.6)))) % 26.0) + 26.0) % 26.0));;
            q_6984 = ((m::min(m::min(1.0, ((y_6982 - 26.0) / 4.0)), ((52.0 - y_6982) / 4.0)) * a_6979) * 5.0);;
            self.f_gp_902_0(x_6981, y_6982, 1, 1, &Arr::of(vec![255.0, 251.0, 232.0]), (q_6984 * (0.55 + (0.35 * m::sin(((self.g_TT_6280.get() * 1.1) + ((i_6980 as f64) * 2.3)))))));
            i_6980 = i_6980 + 1;
        }
    }

    fn f_plume_970(&self, x0_6985: i64, y0_6986: i64, n_6987: i64, lean_6988: f64, amp_6989: f64, wd_6990: f64, c_6991: &Arr<f64>, sd_6992: f64) {
        let mut j_6993: i64 = 0;
        let mut k_6994: i64 = 0;
        let mut w_6995: f64 = f64::NAN;
        let mut q_6996: f64 = f64::NAN;
        let mut X_6997: f64 = f64::NAN;
        let mut a_6998: f64 = f64::NAN;
        j_6993 = 0;;
        'l1: while (j_6993 < n_6987) {
            w_6995 = (0.6 + (((wd_6990 * (j_6993 as f64)) / (n_6987 as f64)) * 2.4));;
            X_6997 = (((x0_6985 as f64) + ((lean_6988 * (j_6993 as f64)) * (0.5 + ((0.7 * (j_6993 as f64)) / (n_6987 as f64))))) + (m::sin((((self.g_TT_6280.get() * 1.1) - ((j_6993 as f64) * 0.24)) + sd_6992)) * (0.3 + ((j_6993 as f64) * 0.09))));;
            k_6994 = (-(i64f(m::ceil(w_6995))));;
            'l2: while ((k_6994 as f64) <= w_6995) {
                'c2: {
                    q_6996 = ((self.f_nz_906((((k_6994 as f64) * 0.34) + (sd_6992 * 7.0)), ((((j_6993 as f64) * 0.2) + (self.g_TT_6280.get() * 1.5)) + (sd_6992 * 3.0))) - 0.16) - ((0.4 * (k_6994.abs() as f64)) / (w_6995 + 0.5)));;
                    if (q_6996 <= 0.0) {
                        break 'c2;
                    }
                    a_6998 = (((m::min(0.9, (q_6996 * 3.4)) * amp_6989) * m::min(1.0, (((j_6993 as f64) * 0.5) + 0.35))) * (1.0 - ((j_6993 as f64) / (n_6987 as f64))));;
                    if (a_6998 > 0.03) {
                        self.f_gp_902_2((X_6997 + (k_6994 as f64)), (y0_6986 - j_6993), 1, 1, &c_6991, a_6998);
                    }
                }
                k_6994 = k_6994 + 1;
            }
            j_6993 = j_6993 + 1;
        }
    }

    fn f_pie_974(&self, G_7018: &R<S10>) {
        let mut c_7019: Arr<f64> = <Arr<f64>>::u();
        let mut w_7020: f64 = f64::NAN;
        let mut i_7021: i64 = 0;
        c_7019 = self.f_mix_4(&self.f_mix_4(&G_7018.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7), &Arr::of(vec![255.0, 224.0, 184.0]), (0.25 * (G_7018.ni_.get() + G_7018.du_.get())));
        w_7020 = ((-0.12) - (((0.75 * G_7018.g_.r().get(10)) * G_7018.g_.r().get(14)) * (0.4 + G_7018.gl_.get())));
        i_7021 = 0;;
        'l1: while (i_7021 < 3) {
            self.f_plume_970((26 + (i_7021 * 7)), 41, (17 + (if (i_7021 == 1) { 6 } else { 0 })), w_7020, 1.0, 1.0, &c_7019, (((i_7021 as f64) * 2.3) + 0.4));
            i_7021 = i_7021 + 1;
        }
    }

    fn f_curtains_978(&self, G_7052: &R<S10>) {
        let mut o_7053: f64 = f64::NAN;
        let mut k_7054: f64 = f64::NAN;
        let mut dr_7055: f64 = f64::NAN;
        let mut s_7056: i64 = 0;
        let mut y_7057: i64 = 0;
        let mut x_7058: i64 = 0;
        let mut w_7059: i64 = 0;
        let mut x0_7060: i64 = 0;
        let mut b_7061: f64 = f64::NAN;
        let mut u_7062: f64 = f64::NAN;
        let mut ln_7063: f64 = f64::NAN;
        let mut m_7064: f64 = f64::NAN;
        let mut c_7065: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_7066: i64 = 0;
        let mut h_7067: f64 = f64::NAN;
        let mut c_2_9853: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9862: i64 = 0;
        o_7053 = (G_7052.g_.r().get(14) * self.f_clamp_2_3(((G_7052.g_.r().get(10) * 1.3) - 0.1), 0, 1.2));
        k_7054 = ((0.14 * o_7053) + (G_7052.gl_.get() * o_7053));
        dr_7055 = ((self.f_clamp_2_2(G_7052.g_.r().get(8), 0.0, 1.0) * 0.1) * (0.5 + G_7052.gu_.get()));
        c_7065 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]);
        s_7056 = 0;;
        'l1: while (s_7056 < 2) {
            self.f_near_965_0((if (s_7056 != 0) { 99 } else { 9 }), 22);
            {  let t0 = self.f_A_966(&Arr::of(vec![255.0, 248.0, 240.0])); c_7065.set(0, t0); };
            {  let t1 = self.f_A_966(&Arr::of(vec![248.0, 164.0, 164.0])); c_7065.set(1, t1); };
            {  let t2 = self.f_A_966(&Arr::of(vec![232.0, 92.0, 104.0])); c_7065.set(2, t2); };
            m_7064 = (if (s_7056 != 0) { 1.0 } else { 0.28 });;
            ln_7063 = (36.0 - (k_7054 * ((if (s_7056 != 0) { 9 } else { 1 }) as f64)));;
            y_7057 = 2;;
            'l2: while ((y_7057 as f64) < ln_7063) {
                u_7062 = (((y_7057 - 2) as f64) / 34.0);;
                b_7061 = (((7.0 - (1.6 * m::sin((u_7062 * 3.0)))) + ((m::sin((((self.g_TT_6280.get() * 0.8) + (u_7062 * 3.0)) + (s_7056 as f64))) * 0.4) * u_7062)) + (((((k_7054 + dr_7055) * m_7064) * 21.0) * m::pow(u_7062, 1.3)) * (1.0 + (0.14 * m::sin(((self.g_TT_6280.get() * 3.0) - (u_7062 * 6.0)))))));;
                w_7059 = i64f(m::round(b_7061));;
                x0_7060 = (if (s_7056 != 0) { (104 - w_7059) } else { 5 });;
                x_7058 = 0;;
                'l3: while (x_7058 < w_7059) {
                    e_7066 = i64f(m::floor((((x_7058 as f64) * (7.0 + (((w_7059 - 7) as f64) * 0.35))) / (w_7059 as f64))));;
                    e_2_9862 = ((i32i((i32i(e_7066) >> (1 & 31))) & i32i(1)) + (i32i((i32i((y_7057 - 2)) >> (1 & 31))) & i32i(1)));;
                    h_7067 = (if (m::sin(((((((x_7058 as f64) / (w_7059 as f64)) * 7.0) + (u_7062 * 3.0)) - ((self.g_TT_6280.get() * 1.6) * m::min(1.0, (k_7054 * 1.4)))) + (s_7056 as f64))) < (-0.6)) { 0.88 } else { 1.0 });;
                    self.f_px_616_2((x0_7060 + x_7058), y_7057, &(if (h_7067 < 1.0) { self.f_scl_5(&c_7065.get(e_2_9862), h_7067) } else { c_7065.get(e_2_9862) }), f64::NAN);
                    x_7058 = x_7058 + 1;
                }
                y_7057 = y_7057 + 1;
            }
            s_7056 = s_7056 + 1;
        }
        self.f_near_965_0(56, 3);
        c_2_9853 = self.f_A_966(&Arr::of(vec![240.0, 184.0, 72.0]));;
        self.f_hl_618_0(3, 1, 103, &c_2_9853, f64::NAN);
        self.f_rect_617(2.0, 0.0, 2.0, 3.0, &c_2_9853, f64::NAN);
        self.f_rect_617(105.0, 0.0, 2.0, 3.0, &c_2_9853, f64::NAN);
    }

    fn f_kettle_973(&self, G_7014: &R<S10>) {
        let mut b_7015: f64 = f64::NAN;
        let mut y_7016: i64 = 0;
        let mut c_7017: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9829: Arr<f64> = <Arr<f64>>::u();
        b_7015 = G_7014.bo_.get();
        y_7016 = (28 - (if ((b_7015 > 0.45) && (m::sin((self.g_TT_6280.get() * 14.0)) > 0.2)) { 1 } else { 0 }));
        c_7017 = self.f_mix_4(&G_7014.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 + (0.2 * G_7014.dy_.get())));
        self.f_near_965_0(114, 32);
        self.f_hl_618_0(110, y_7016, 9, &self.f_A_966(&Arr::of(vec![104.0, 208.0, 188.0])), f64::NAN);
        self.f_hl_618_0(113, (y_7016 - 1), 3, &self.f_A_966(&Arr::of(vec![255.0, 250.0, 240.0])), f64::NAN);
        if (y_7016 == 27) {
            self.f_hl_618_0(110, 28, 9, &self.f_A_966(&Arr::of(vec![44.0, 132.0, 120.0])), f64::NAN);
        }
        c_2_9829 = self.f_mix_4(&c_7017, &Arr::of(vec![255.0, 216.0, 168.0]), (0.3 * (G_7014.ni_.get() + (G_7014.du_.get() * 0.6))));;
        self.f_plume_970(103, 28, (8 + i64f(m::round((b_7015 * 18.0)))), (((-0.2) - (0.12 * b_7015)) - ((0.4 * G_7014.g_.r().get(10)) * G_7014.g_.r().get(14))), (0.45 + (1.6 * b_7015)), (0.5 + (b_7015 * 2.2)), &c_2_9829, 1.3);
        if (b_7015 > 0.3) {
            self.f_plume_970(114, (y_7016 - 1), 12, (-0.3), b_7015, 1.0, &c_2_9829, 4.1);
        }
    }

    fn f_lights_963_2(&self, x_6918: f64, y_6919: i64) -> [f64; 3] {
        let mut q_6920: f64 = f64::NAN;
        let mut a_6921: f64 = f64::NAN;
        let mut f_6922: f64 = f64::NAN;
        q_6920 = self.f_clamp_2_4((1.12 - (self.f_hyp_901_1(((x_6918 - 58.0) * 0.5), (((y_6919 - 44) as f64) * 0.9)) / 62.0)), 0.35, 1);
        a_6921 = (m::pow(self.f_clamp_2_0((1.06 - (self.f_hyp_901_1(((x_6918 - 66.0) * 0.78), (((y_6919 - 26) as f64) * 1.1)) / 52.0)), 0, 1), 1.3) * (if (y_6919 < 9) { 0.55 } else { (if (((y_6919 < 37) && (x_6918 > 5.0)) && (x_6918 < 105.0)) { 0.6 } else { 1.0 }) }));
        f_6922 = m::pow(self.f_clamp_2_0((1.05 - (self.f_hyp_901_1(((x_6918 - 115.0) * 0.62), (((y_6919 - 50) as f64) * 0.8)) / 40.0)), 0, 1), 1.2);
        return [q_6920, a_6921, f_6922];
    }

    fn f_near_965_2(&self, X_6946: f64, y_6947: i64) {
        let mut i_6948: [f64; 3] = <[f64; 3]>::u();
        let mut lr_6949: Arr<f64> = <Arr<f64>>::u();
        let mut q_6950: f64 = f64::NAN;
        let mut u_6951: f64 = f64::NAN;
        let mut l_6952: f64 = f64::NAN;
        i_6948 = self.f_lights_963_2(X_6946, { let t0 = y_6947; if (t0 != 0) { t0 } else { 46 } });
        lr_6949 = self.g_G0_6284.r().lr_.get();
        q_6950 = (i_6948[1] * self.g_G0_6284.r().la_.get());
        u_6951 = (i_6948[2] * self.g_G0_6284.r().fire_.get());
        l_6952 = (0.68 + (0.36 * i_6948[0]));
        self.g_LT_6379.set([(((((lr_6949.get(0) / 200.0) * l_6952) + q_6950) + (u_6951 * 0.95)) + (self.g_G0_6284.r().fl_.get() * 0.2)), (((((lr_6949.get(1) / 200.0) * l_6952) + (q_6950 * 0.72)) + (u_6951 * 0.44)) + (self.g_G0_6284.r().fl_.get() * 0.18)), (((((lr_6949.get(2) / 200.0) * l_6952) + (q_6950 * 0.36)) + (u_6951 * 0.18)) + (self.g_G0_6284.r().fl_.get() * 0.24))]);;
    }

    fn f_leavesIn_980(&self, G_7077: &R<S10>) {
        let mut i_7078: i64 = 0;
        let mut q_7079: f64 = f64::NAN;
        let mut x_7080: f64 = f64::NAN;
        let mut y_7081: f64 = f64::NAN;
        let mut w_7082: f64 = f64::NAN;
        let mut k_7083: f64 = f64::NAN;
        w_7082 = (G_7077.g_.r().get(10) * G_7077.g_.r().get(14));
        if (w_7082 < 0.45) {
            return;
        }
        i_7078 = 0;;
        'l1: while (i_7078 < 8) {
            'c1: {
                if (self.f_hsh_900_0(((i_7078 as f64) * 5.7)) > ((w_7082 - 0.4) * 2.2)) {
                    break 'c1;
                }
                q_7079 = ((self.g_TT_6280.get() * (0.15 + (self.f_hsh_900_0(((i_7078 as f64) * 2.1)) * 0.05))) + self.f_hsh_900_0(((i_7078 as f64) * 3.3)));;
                q_7079 = (q_7079 - (i64f(m::floor(q_7079)) as f64));;
                x_7080 = (92.0 - (q_7079 * 104.0));;
                k_7083 = (26.0 + (self.f_hsh_900_1((i_7078 * 7)) * 8.0));;
                y_7081 = (if (q_7079 < 0.6) { ((k_7083 + (m::sin(((q_7079 * 13.0) + (i_7078 as f64))) * 4.0)) + (q_7079 * 28.0)) } else { self.f_lerp_3_2(((k_7083 + (m::sin((7.8 + (i_7078 as f64))) * 4.0)) + 16.8), (55 - (i_7078 % 3)), self.f_smooth01_150(q_7079, 0.6, 0.72)) });;
                self.f_near_965_2(x_7080, 48);
                self.f_leafAt_939(x_7080, m::min(55.0, y_7081), m::sin(((self.g_TT_6280.get() * 5.0) + ((i_7078 * 2) as f64))), &self.f_A_966(&self.g_LFC_6350.get((i32i(i_7078) & i32i(3)))));
            }
            i_7078 = i_7078 + 1;
        }
    }

    fn f_hailIn_981(&self, G_7084: &R<S10>) {
        let mut i_7085: i64 = 0;
        let mut q_7086: f64 = f64::NAN;
        let mut x_7087: f64 = f64::NAN;
        let mut y_7088: f64 = f64::NAN;
        let mut k_7089: i64 = 0;
        let mut a_7090: f64 = f64::NAN;
        let mut i_2_9869: i64 = 0;
        let mut x_3_9873: f64 = f64::NAN;
        a_7090 = (G_7084.g_.r().get(2) * G_7084.g_.r().get(14));
        if (a_7090 < 0.35) {
            return;
        }
        i_7085 = 0;;
        'l1: while (i_7085 < 7) {
            q_7086 = ((self.g_TT_6280.get() * 0.62) + self.f_hsh_900_0(((i_7085 as f64) * 3.9)));;
            k_7089 = i64f(m::floor(q_7086));;
            q_7086 = (q_7086 - (k_7089 as f64));;
            x_7087 = (92.0 - (q_7086 * (26.0 + (self.f_hsh_900_1((i_7085 + (k_7089 * 3))) * 30.0))));;
            y_7088 = (if (q_7086 < 0.35) { (12.0 + (((24.0 * q_7086) * q_7086) / 0.1225)) } else { (if (q_7086 < 0.65) { (36.0 - (((((9 * 4) as f64) * (q_7086 - 0.35)) / 0.3) * (1.0 - ((q_7086 - 0.35) / 0.3)))) } else { (36.0 + (18.0 * m::sq(((q_7086 - 0.65) / 0.35)))) }) });;
            self.f_gp_902_0(x_7087, y_7088, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            self.f_gp_902_0((x_7087 + 1.0), (y_7088 + 1.0), 1, 1, &Arr::of(vec![196.0, 216.0, 244.0]), f64::NAN);
            i_7085 = i_7085 + 1;
        }
        i_2_9869 = 0;;
        'l2: while (i_2_9869 < 16) {
            if (self.f_hsh_900_0(((i_2_9869 as f64) * 2.9)) < a_7090) {
                x_3_9873 = (if ((i_2_9869 % 3) != 0) { (44.0 + (self.f_hsh_900_0(((i_2_9869 as f64) * 4.7)) * 28.0)) } else { (12.0 + (self.f_hsh_900_0(((i_2_9869 as f64) * 4.7)) * 84.0)) });;
                self.f_gp_902_2(x_3_9873, (if ((i_2_9869 % 3) != 0) { (53 + (i_2_9869 % 4)) } else { 36 }), 2, 1, &Arr::of(vec![248.0, 251.0, 255.0]), f64::NAN);
                if ((i_2_9869 % 3) != 0) {
                    self.f_gp_902_2(x_3_9873, (54 + (i_2_9869 % 4)), 2, 1, &Arr::of(vec![184.0, 180.0, 204.0]), 0.5);
                }
            }
            i_2_9869 = i_2_9869 + 1;
        }
    }

    fn f_inside_993(&self, G_7132: &R<S10>) {
        self.f_fire_975(&G_7132);
        self.f_pans_971(&G_7132);
        self.f_patches_968(&G_7132);
        self.f_toneBlit_964(&self.g_PROPS_6374.get(), &G_7132, (G_7132.g_.r().get(0) * ((0.12 + (0.16 * G_7132.du_.get())) + (0.12 * G_7132.ni_.get()))));
        self.f_herbs_977(&G_7132);
        self.f_tap_976(&G_7132);
        self.f_lamp_979(&G_7132);
        self.f_beam_969(&G_7132);
        self.f_pie_974(&G_7132);
        self.f_curtains_978(&G_7132);
        self.f_kettle_973(&G_7132);
        self.f_leavesIn_980(&G_7132);
        self.f_hailIn_981(&G_7132);
    }

    fn f_anon_982(&self, c_7091: &R<S7>, o_7092: &R<S0>) {
        let mut k_7093: R<S9> = <R<S9>>::u();
        let mut t_7094: f64 = f64::NAN;
        let mut dt_7095: f64 = f64::NAN;
        let mut st_7096: R<S6> = <R<S6>>::u();
        let mut first_7097: bool = false;
        let mut page_7098: Sym = Sym(0);
        let mut tn_7099: i64 = 0;
        let mut G_7100: R<S10> = <R<S10>>::u();
        k_7093 = self.f_wk_88(&c_7091, &o_7092);
        t_7094 = k_7093.t_.get();
        dt_7095 = k_7093.dt_.get();
        st_7096 = c_7091.st_.r().ktch2_.get();
        first_7097 = !st_7096.clone().some();
        if first_7097 {
            st_7096 = { let t0 = c_7091.st_.get(); let t1 = self.f_newState_983(); t0.ktch2_.set(t1.clone()); t1 };;
        }
        self.g_ST_6283.set(st_7096.clone());;
        self.g_TT_6280.set(t_7094);;
        self.g_DT_6281.set(dt_7095);;
        self.g_FIRST_6282.set(first_7097);;
        let _ = self.f_masses_912();
        if !self.g_LND_6325.get().some() {
            self.f_land0_924();
        }
        if !self.g_MIST_6355.get().some() {
            self.f_glass0_944();
        }
        page_7098 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S19 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_7092.page_.get()); if t2.some() { t2 } else { (if k_7093.storm_.get() { Sym(85) } else { (if k_7093.snow_.get() { Sym(80) } else { (if k_7093.rain_.get() { Sym(84) } else { (if (o_7092.wind_.get() >= 19.0) { Sym(89) } else { (if k_7093.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_7099 = (if (o_7092.tod_.get() == Sym(134)) { 2 } else { (if (o_7092.tod_.get() == Sym(135)) { 1 } else { 0 }) });
        G_7100 = self.f_ease_990(page_7098, tn_7099, first_7097, dt_7095, t_7094);
        self.f_outside_992(&G_7100);
        self.f_noClip_19();
        if !self.g_ROOM_6372.get().some() {
            self.g_ROOM_6372.set(self.f_capture_962(958));;
            self.g_PROPS_6374.set(self.f_capture_962(959));;
        }
        self.f_toneBlit_964(&self.g_ROOM_6372.get(), &G_7100, f64::NAN);
        self.f_inside_993(&G_7100);
    }

    fn f___frame_996(&self, op_7134: f64, t_7135: f64, dt_7136: f64, tod_7137: Sym, wx_7138: Sym, wind_7139: f64, page_7140: Sym, haze_7141: f64, lights_7142: bool, k_7143: f64, tt_7144: f64, p_7145: f64) {
        let mut o_7146: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_995();
        }
        if (op_7134 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), ktch2_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7146 = R::new(S0 { tod_: Cell::new(tod_7137), wx_: Cell::new(wx_7138), wind_: Cell::new(wind_7139), haze_: Cell::new(haze_7141), lights_: Cell::new(lights_7142), future_: Cell::new(wx_7138), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7140) });
        self.g___c_310.t_.set(t_7135);;
        self.g___c_310.dt_.set(dt_7136);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_982(&self.g___c_310, &o_7146);
        self.f_noClip_19();
    }

    fn f_anon_905(&self) {
        let l_g_NZ_6278 = self.g_NZ_6278.sl();
        let mut nq_6439: i64 = 0;
        nq_6439 = 0;
        'l1: while (nq_6439 < 4096) {
            { let t0 = nq_6439; let t1 = self.f_hsh_900_0((((nq_6439 as f64) * 1.37) + 0.11)); l_g_NZ_6278.set(t0, t1); };
            nq_6439 = nq_6439 + 1;
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            905 => { self.f_anon_905(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_984(&self) -> R<S14> {
        return R::new(S14 { a_: Cell::new(1e-9), x_: Cell::new(1e-9), y_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), on_: Cell::new(false), k_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), f_: Cell::new(f64::NAN), u_: Cell::new(f64::NAN) });
    }

    fn f_anon_985(&self, i_7101: f64) -> R<S14> {
        return { let t0: f64 = self.f_rR_135_0(9, 101); let t1: f64 = self.f_rR_135_0(1, 34); let t2: f64 = self.f_hsh_900_0((i_7101 * 1.7)); let t3: bool = false; let t4: f64 = 0.0; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), on_: Cell::new(t3), k_: Cell::new(t4), p_: Cell::new(f64::NAN), f_: Cell::new(f64::NAN), u_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_986(&self, i_7102: f64) -> R<S14> {
        return { let t0: f64 = self.f_hsh_900_0((i_7102 * 2.9)); let t1: f64 = (((9 + 3) as f64) + (self.f_hsh_900_0(i_7102) * 84.0)); let t2: f64 = (28.0 + (self.f_hsh_900_0((i_7102 * 3.0)) * 7.0)); let t3: bool = false; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t1), y_: Cell::new(t2), z_: Cell::new(f64::NAN), on_: Cell::new(t3), k_: Cell::new(f64::NAN), p_: Cell::new(t0), f_: Cell::new(f64::NAN), u_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_987(&self) -> R<S14> {
        return R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(f64::NAN), on_: Cell::new(false), k_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), f_: Cell::new(1.0), u_: Cell::new(1e-9) });
    }

    fn call1(&self, f_: u16, a0_: f64) -> R<S14> {
        match f_ {
            984 => self.f_anon_984(),
            985 => self.f_anon_985(a0_),
            986 => self.f_anon_986(a0_),
            987 => self.f_anon_987(),
            _ => undef_fn(f_),
        }
    }

    fn f_paintRoom_958(&self) {
        let mut x_6897: i64 = 0;
        let mut y_6898: i64 = 0;
        let mut i_6899: i64 = 0;
        let mut u_6900: f64 = f64::NAN;
        let mut v_6901: i64 = 0;
        let mut x_2_9776: i64 = 0;
        let mut x_3_9777: i64 = 0;
        self.f_rect_617(0.0, 0.0, 128.0, 45.0, &Arr::of(vec![255.0, 220.0, 148.0]), f64::NAN);
        self.f_hl_618_0(0, 0, 128, &Arr::of(vec![248.0, 204.0, 128.0]), f64::NAN);
        x_6897 = 105;;
        'l1: while (x_6897 < 128) {
            self.f_vl_619_0(x_6897, 1, 37, &Arr::of(vec![253.0, 213.0, 138.0]), f64::NAN);
            x_6897 = (x_6897 + 8);;
        }
        self.f_vl_619_0(2, 1, 37, &Arr::of(vec![253.0, 213.0, 138.0]), f64::NAN);
        self.f_rect_617(0.0, 39.0, 128.0, ((45 - 39) as f64), &Arr::of(vec![152.0, 196.0, 236.0]), f64::NAN);
        self.f_hl_618_0(0, 38, 128, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_hl_618_0(0, 42, 128, &Arr::of(vec![176.0, 212.0, 248.0]), f64::NAN);
        i_6899 = 0;;
        'l2: while (i_6899 < 19) {
            self.f_vl_619_0(((i_6899 * 7) + 2), 39, (45 - 39), &Arr::of(vec![176.0, 212.0, 248.0]), f64::NAN);
            i_6899 = i_6899 + 1;
        }
        self.f_rect_617(6.0, 0.0, 98.0, 39.0, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_vl_619_0(6, 0, 38, &Arr::of(vec![240.0, 220.0, 196.0]), f64::NAN);
        self.f_vl_619_0(103, 0, 38, &Arr::of(vec![232.0, 208.0, 188.0]), f64::NAN);
        self.f_hl_618_0(6, 0, 98, &Arr::of(vec![240.0, 224.0, 200.0]), f64::NAN);
        self.f_rect_617(9.0, 2.0, ((64 - 9) as f64), ((37 - 2) as f64), &Arr::<f64>::of(vec![1.0, 2.0, 3.0]), f64::NAN);
        self.f_rect_617(68.0, 2.0, ((101 - 68) as f64), ((37 - 2) as f64), &Arr::<f64>::of(vec![1.0, 2.0, 3.0]), f64::NAN);
        self.f_vl_619_0(8, 2, 35, &Arr::of(vec![220.0, 204.0, 196.0]), f64::NAN);
        self.f_vl_619_0(64, 2, 35, &Arr::of(vec![228.0, 212.0, 200.0]), f64::NAN);
        self.f_vl_619_0(67, 2, 35, &Arr::of(vec![220.0, 204.0, 196.0]), f64::NAN);
        self.f_rect_617(4.0, 37.0, 101.0, 2.0, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_hl_618_0(4, 38, 101, &Arr::of(vec![216.0, 196.0, 188.0]), f64::NAN);
        y_6898 = 45;;
        'l3: while (y_6898 < 57) {
            x_2_9776 = 0;;
            'l4: while (x_2_9776 < 128) {
                u_6900 = ((((((x_2_9776 as f64) + 0.5) - 64.0) / (1.0 + (((y_6898 - 45) as f64) * 0.05))) / 9.0) + 20.0);;
                v_6901 = (if (y_6898 < 48) { 0 } else { (if (y_6898 < 52) { 1 } else { 2 }) });;
                self.f_px_616_0(x_2_9776, y_6898, (if ((i32i((i64f(m::floor(u_6900)) + v_6901)) & i32i(1)) != 0) { [248.0, 196.0, 156.0] } else { [236.0, 168.0, 132.0] }), f64::NAN);
                x_2_9776 = x_2_9776 + 1;
            }
            y_6898 = y_6898 + 1;
        }
        self.f_hl_618_0(0, 45, 128, &Arr::of(vec![255.0, 224.0, 192.0]), f64::NAN);
        self.f_rect_617(0.0, 57.0, 128.0, 1.0, &Arr::of(vec![200.0, 224.0, 252.0]), f64::NAN);
        self.f_rect_617(0.0, ((57 + 1) as f64), 128.0, 6.0, &Arr::of(vec![108.0, 156.0, 224.0]), f64::NAN);
        self.f_hl_618_0(0, (57 + 1), 128, &Arr::of(vec![84.0, 132.0, 200.0]), f64::NAN);
        x_3_9777 = 2;;
        'l5: while (x_3_9777 < 72) {
            self.f_rect_617((x_3_9777 as f64), 60.0, 21.0, 4.0, &Arr::of(vec![124.0, 172.0, 236.0]), f64::NAN);
            self.f_rect_617(((x_3_9777 + 9) as f64), 61.0, 3.0, 1.0, &Arr::of(vec![255.0, 208.0, 112.0]), f64::NAN);
            x_3_9777 = (x_3_9777 + 24);;
        }
        self.f_rect_617(105.0, 10.0, 22.0, 1.0, &Arr::of(vec![132.0, 144.0, 180.0]), f64::NAN);
        self.f_rect_617(102.0, 38.0, 26.0, 2.0, &Arr::of(vec![116.0, 124.0, 152.0]), f64::NAN);
        self.f_hl_618_0(102, 38, 26, &Arr::of(vec![164.0, 172.0, 204.0]), f64::NAN);
        self.f_rect_617(103.0, 40.0, 25.0, 24.0, &Arr::of(vec![236.0, 88.0, 80.0]), f64::NAN);
        self.f_vl_619_0(103, 40, 24, &Arr::of(vec![255.0, 140.0, 120.0]), f64::NAN);
        self.f_hl_618_0(103, 40, 25, &Arr::of(vec![255.0, 132.0, 120.0]), f64::NAN);
        self.f_hl_618_0(104, 42, 24, &Arr::of(vec![255.0, 208.0, 112.0]), f64::NAN);
        self.f_rect_617(105.0, 45.0, 20.0, 13.0, &Arr::of(vec![212.0, 72.0, 72.0]), f64::NAN);
        self.f_rect_617(106.0, 46.0, 18.0, 11.0, &Arr::of(vec![255.0, 208.0, 112.0]), f64::NAN);
        self.f_rect_617(107.0, 47.0, 16.0, 9.0, &Arr::of(vec![92.0, 60.0, 88.0]), f64::NAN);
        self.f_hl_618_0(104, 60, 24, &Arr::of(vec![212.0, 72.0, 72.0]), f64::NAN);
        self.f_rect_617(112.0, 61.0, 7.0, 1.0, &Arr::of(vec![255.0, 208.0, 112.0]), f64::NAN);
        self.f_rect_617(102.0, 40.0, 1.0, 24.0, &Arr::of(vec![184.0, 68.0, 72.0]), f64::NAN);
        self.f_rect_617(108.0, 30.0, 13.0, 7.0, &Arr::of(vec![72.0, 184.0, 164.0]), f64::NAN);
        self.f_hl_618_0(109, 29, 11, &Arr::of(vec![72.0, 184.0, 164.0]), f64::NAN);
        self.f_hl_618_0(107, 33, 15, &Arr::of(vec![72.0, 184.0, 164.0]), f64::NAN);
        self.f_hl_618_0(107, 34, 15, &Arr::of(vec![72.0, 184.0, 164.0]), f64::NAN);
        self.f_hl_618_0(107, 35, 15, &Arr::of(vec![60.0, 160.0, 144.0]), f64::NAN);
        self.f_hl_618_0(108, 36, 13, &Arr::of(vec![44.0, 132.0, 120.0]), f64::NAN);
        self.f_hl_618_0(108, 33, 13, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_vl_619_0(110, 30, 5, &Arr::of(vec![164.0, 240.0, 220.0]), f64::NAN);
        self.f_lb_903_1(107, 34, 104, 30, &Arr::of(vec![72.0, 184.0, 164.0]), 2);
        self.f_rect_617(103.0, 29.0, 3.0, 1.0, &Arr::of(vec![164.0, 240.0, 220.0]), f64::NAN);
        self.f_vl_619_0(109, 25, 4, &Arr::of(vec![92.0, 84.0, 120.0]), f64::NAN);
        self.f_vl_619_0(119, 25, 4, &Arr::of(vec![92.0, 84.0, 120.0]), f64::NAN);
        self.f_hl_618_0(110, 24, 9, &Arr::of(vec![240.0, 168.0, 104.0]), f64::NAN);
        self.f_hl_618_0(108, 37, 13, &Arr::of(vec![92.0, 96.0, 128.0]), f64::NAN);
    }

    fn f_px_616_4(&self, x_4085: f64, y_4086: i64, c_4087: [f64; 3], a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087;
        let mut i_4089: i64 = 0;
        let mut x_2_8532: i64 = 0;
        let mut y_2_8533: i64 = 0;
        x_2_8532 = self.f_fl__615(x_4085);;
        y_2_8533 = self.f_fl__615((y_4086 as f64));;
        if (((((x_2_8532 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8532 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8533 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8533 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8533 * 128) + x_2_8532) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087[0]);;
            l_g_fb_5.set((i_4089 + 1), c_4087[1]);;
            l_g_fb_5.set((i_4089 + 2), c_4087[2]);;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087[0] - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087[1] - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087[2] - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_disc_620_1(&self, cx_4117: f64, cy_4118: f64, r_4119: f64, c_4120: &Arr<f64>, a_4121: f64) {
        let mut rr_4122: f64 = f64::NAN;
        let mut i_4123: f64 = f64::NAN;
        let mut j_4124: f64 = f64::NAN;
        let mut i_2_8540: f64 = f64::NAN;
        rr_4122 = ((r_4119 * r_4119) + (r_4119 * 0.6));
        i_4123 = r_4119;
        j_4124 = (-r_4119);;
        'l1: while (j_4124 <= r_4119) {
            i_2_8540 = r_4119;;
            'l2: while ((i_2_8540 > 0.0) && (((i_2_8540 * i_2_8540) + (j_4124 * j_4124)) > rr_4122)) {
                i_2_8540 = i_2_8540 - 1.0;
            }
            self.f_rect_617((cx_4117 - i_2_8540), (cy_4118 + j_4124), ((2.0 * i_2_8540) + 1.0), 1.0, &c_4120, a_4121);
            j_4124 = j_4124 + 1.0;
        }
    }

    fn f_disc_620_2(&self, cx_4117: i64, cy_4118: i64, r_4119: i64, c_4120: &Arr<f64>, a_4121: f64) {
        let mut rr_4122: f64 = f64::NAN;
        let mut i_4123: i64 = 0;
        let mut j_4124: i64 = 0;
        let mut i_2_8540: i64 = 0;
        rr_4122 = (((r_4119 * r_4119) as f64) + ((r_4119 as f64) * 0.6));
        i_4123 = r_4119;
        j_4124 = (-r_4119);;
        'l1: while (j_4124 <= r_4119) {
            i_2_8540 = r_4119;;
            'l2: while ((i_2_8540 > 0) && ((((i_2_8540 * i_2_8540) + (j_4124 * j_4124)) as f64) > rr_4122)) {
                i_2_8540 = i_2_8540 - 1;
            }
            self.f_rect_617(((cx_4117 - i_2_8540) as f64), ((cy_4118 + j_4124) as f64), (((2 * i_2_8540) + 1) as f64), 1.0, &c_4120, a_4121);
            j_4124 = j_4124 + 1;
        }
    }

    fn f_vl_619_2(&self, x_4112: f64, y_4113: i64, h_4114: i64, c_4115: &Arr<f64>, a_4116: f64) {
        self.f_rect_617(x_4112, (y_4113 as f64), 1.0, (h_4114 as f64), &c_4115, a_4116);
    }

    fn f_paintProps_959(&self) {
        let mut x_6903: f64 = f64::NAN;
        let mut y_6904: i64 = 0;
        let mut u_6906: f64 = f64::NAN;
        let mut v_6907: bool = false;
        let mut c_6908: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_9782: i64 = 0;
        self.f_vl_619_0(4, 38, 4, &Arr::of(vec![216.0, 152.0, 104.0]), f64::NAN);
        self.f_rect_617(3.0, 35.0, 3.0, 4.0, &Arr::of(vec![232.0, 176.0, 128.0]), f64::NAN);
        self.f_vl_619_0(10, 37, 5, &Arr::of(vec![232.0, 176.0, 128.0]), f64::NAN);
        self.f_rect_617(9.0, 33.0, 3.0, 5.0, &Arr::of(vec![244.0, 196.0, 152.0]), f64::NAN);
        self.f_vl_619_0(7, 38, 4, &Arr::of(vec![248.0, 208.0, 164.0]), f64::NAN);
        self.f_rect_617(3.0, 41.0, 9.0, 11.0, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_vl_619_0(3, 42, 9, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_vl_619_0(11, 42, 10, &Arr::of(vec![216.0, 204.0, 220.0]), f64::NAN);
        self.f_hl_618_0(3, 41, 9, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_rect_617(3.0, 44.0, 9.0, 2.0, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_rect_617(3.0, 48.0, 9.0, 1.0, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_vl_619_0(12, 43, 5, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_hl_618_0(4, 52, 9, &Arr::of(vec![204.0, 140.0, 112.0]), f64::NAN);
        self.f_hl_618_0(20, 53, 26, &Arr::of(vec![204.0, 140.0, 112.0]), f64::NAN);
        self.f_hl_618_0(23, 52, 20, &Arr::of(vec![68.0, 120.0, 188.0]), f64::NAN);
        self.f_rect_617(20.0, 49.0, 26.0, 1.0, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_rect_617(21.0, 50.0, 24.0, 1.0, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_rect_617(22.0, 51.0, 22.0, 1.0, &Arr::of(vec![92.0, 148.0, 220.0]), f64::NAN);
        self.f_vl_619_0(22, 50, 2, &Arr::of(vec![148.0, 192.0, 244.0]), f64::NAN);
        y_6904 = 0;;
        'l1: while (y_6904 < 6) {
            u_6906 = vg(&([7.0, 9.0, 11.0, 12.0, 12.0, 13.0]), y_6904);;
            x_6903 = (-u_6906);;
            'l2: while (x_6903 < u_6906) {
                v_6907 = (((((x_6903 + ((y_6904 * 2) as f64)) + 60.0) % 6.0) < 2.0) || ((((x_6903 - ((y_6904 * 2) as f64)) + 60.0) % 6.0) < 2.0));;
                c_6908 = (if v_6907 { (if (y_6904 < 2) { [255.0, 228.0, 164.0] } else { [248.0, 200.0, 120.0] }) } else { [232.0, 120.0, 80.0] });;
                if (!v_6907 && (((x_6903 + (y_6904 as f64)) % 3.0) == 0.0)) {
                    c_6908 = [255.0, 156.0, 104.0];;
                }
                self.f_px_616_4((33.0 + x_6903), (42 + y_6904), c_6908, f64::NAN);
                x_6903 = x_6903 + 1.0;
            }
            y_6904 = y_6904 + 1;
        }
        x_3_9782 = 0;;
        'l3: while (x_3_9782 < 28) {
            self.f_px_616_0((19 + x_3_9782), 48, (if ((x_3_9782 % 3) != 0) { [252.0, 208.0, 140.0] } else { [224.0, 160.0, 96.0] }), f64::NAN);
            self.f_px_616_0((19 + x_3_9782), 47, (if ((x_3_9782 % 3) == 1) { [255.0, 232.0, 180.0] } else { [244.0, 188.0, 112.0] }), f64::NAN);
            x_3_9782 = x_3_9782 + 1;
        }
        (Arr::<R<S30>>::of(vec![R::new(S30 { _0_: Cell::new(53.0), _1_: Cell::new(42.0), _2_: Cell::new(3.0), _3_: JC::new(Arr::of(vec![240.0, 100.0, 84.0])), _4_: JC::new(Arr::of(vec![255.0, 160.0, 132.0])) }), R::new(S30 { _0_: Cell::new(60.0), _1_: Cell::new(42.0), _2_: Cell::new(3.0), _3_: JC::new(Arr::of(vec![255.0, 176.0, 64.0])), _4_: JC::new(Arr::of(vec![255.0, 220.0, 140.0])) }), R::new(S30 { _0_: Cell::new(66.0), _1_: Cell::new(43.0), _2_: Cell::new(2.0), _3_: JC::new(Arr::of(vec![240.0, 100.0, 84.0])), _4_: JC::new(Arr::of(vec![255.0, 156.0, 132.0])) })])).for_each(|b0_: R<S30>, b1_: i64| { let mut z_6909: R<S30> = b0_;         self.f_disc_620_1(z_6909._0_.get(), z_6909._1_.get(), z_6909._2_.get(), &z_6909._3_.get(), f64::NAN);
        self.f_rect_617((z_6909._0_.get() - 1.0), (z_6909._1_.get() - 2.0), 2.0, 1.0, &z_6909._4_.get(), f64::NAN);
        self.f_px_616_3((z_6909._0_.get() - 2.0), (z_6909._1_.get() - 1.0), &z_6909._4_.get(), f64::NAN);
 });
        self.f_disc_620_2(57, 41, 2, &Arr::of(vec![180.0, 216.0, 96.0]), f64::NAN);
        self.f_rect_617(56.0, 37.0, 2.0, 3.0, &Arr::of(vec![180.0, 216.0, 96.0]), f64::NAN);
        self.f_px_616_0(57, 36, [160.0, 112.0, 80.0], f64::NAN);
        self.f_px_616_0(56, 38, [220.0, 244.0, 156.0], f64::NAN);
        self.f_px_616_0(53, 38, [124.0, 172.0, 88.0], f64::NAN);
        self.f_px_616_0(54, 38, [124.0, 172.0, 88.0], f64::NAN);
        self.f_disc_620_2(63, 44, 2, &Arr::of(vec![140.0, 104.0, 192.0]), f64::NAN);
        self.f_px_616_0(62, 43, [196.0, 168.0, 236.0], f64::NAN);
        self.f_hl_618_0(51, 53, 18, &Arr::of(vec![204.0, 140.0, 112.0]), f64::NAN);
        self.f_rect_617(50.0, 46.0, 19.0, 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_rect_617(50.0, 47.0, 19.0, 1.0, &Arr::of(vec![88.0, 184.0, 152.0]), f64::NAN);
        self.f_rect_617(51.0, 48.0, 17.0, 2.0, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_rect_617(52.0, 50.0, 15.0, 1.0, &Arr::of(vec![236.0, 220.0, 228.0]), f64::NAN);
        self.f_rect_617(54.0, 51.0, 11.0, 1.0, &Arr::of(vec![236.0, 220.0, 228.0]), f64::NAN);
        self.f_rect_617(55.0, 52.0, 9.0, 1.0, &Arr::of(vec![208.0, 188.0, 204.0]), f64::NAN);
        self.f_hl_618_0(51, 49, 17, &Arr::of(vec![140.0, 212.0, 188.0]), f64::NAN);
        self.f_rect_617(73.0, 46.0, 25.0, 10.0, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_hl_618_0(74, 46, 23, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_rect_617(75.0, 48.0, 21.0, 6.0, &Arr::of(vec![184.0, 200.0, 224.0]), f64::NAN);
        self.f_hl_618_0(75, 48, 21, &Arr::of(vec![152.0, 168.0, 204.0]), f64::NAN);
        self.f_hl_618_0(75, 54, 21, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_hl_618_0(73, 55, 25, &Arr::of(vec![228.0, 220.0, 228.0]), f64::NAN);
        self.f_rect_617(74.0, 56.0, 23.0, 7.0, &Arr::of(vec![240.0, 234.0, 240.0]), f64::NAN);
        self.f_vl_619_0(74, 56, 7, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_vl_619_0(96, 56, 7, &Arr::of(vec![208.0, 200.0, 216.0]), f64::NAN);
        self.f_hl_618_0(75, 62, 21, &Arr::of(vec![204.0, 196.0, 212.0]), f64::NAN);
        self.f_rect_617(74.0, 63.0, 23.0, 1.0, &Arr::of(vec![84.0, 132.0, 200.0]), f64::NAN);
        self.f_rect_617(84.0, 34.0, 2.0, 12.0, &Arr::of(vec![240.0, 184.0, 72.0]), f64::NAN);
        self.f_vl_619_0(84, 34, 12, &Arr::of(vec![255.0, 228.0, 154.0]), f64::NAN);
        self.f_rect_617(79.0, 33.0, 6.0, 2.0, &Arr::of(vec![240.0, 184.0, 72.0]), f64::NAN);
        self.f_hl_618_0(79, 33, 6, &Arr::of(vec![255.0, 228.0, 154.0]), f64::NAN);
        self.f_rect_617(78.0, 34.0, 2.0, 4.0, &Arr::of(vec![240.0, 184.0, 72.0]), f64::NAN);
        self.f_vl_619_0(78, 34, 4, &Arr::of(vec![255.0, 228.0, 154.0]), f64::NAN);
        self.f_rect_617(81.0, 42.0, 8.0, 1.0, &Arr::of(vec![240.0, 184.0, 72.0]), f64::NAN);
        self.f_px_616_0(81, 41, [255.0, 228.0, 154.0], f64::NAN);
        self.f_px_616_0(88, 41, [255.0, 228.0, 154.0], f64::NAN);
        self.f_rect_617(83.0, 45.0, 4.0, 2.0, &Arr::of(vec![216.0, 152.0, 56.0]), f64::NAN);
        (Arr::<R<S31>>::of(vec![R::new(S31 { _0_: Cell::new(11.0), _1_: JC::new(Arr::of(vec![240.0, 148.0, 104.0])), _2_: JC::new(Arr::of(vec![216.0, 112.0, 90.0])) }), R::new(S31 { _0_: Cell::new(23.0), _1_: JC::new(Arr::of(vec![120.0, 176.0, 236.0])), _2_: JC::new(Arr::of(vec![92.0, 148.0, 220.0])) })])).for_each(|b0_: R<S31>, b1_: i64| { let mut z_6910: R<S31> = b0_;         self.f_rect_617(z_6910._0_.get(), 32.0, 7.0, 2.0, &z_6910._1_.get(), f64::NAN);
        self.f_rect_617((z_6910._0_.get() + 1.0), 34.0, 5.0, 4.0, &z_6910._2_.get(), f64::NAN);
        self.f_vl_619_2((z_6910._0_.get() + 1.0), 34, 4, &z_6910._1_.get(), f64::NAN);
 });
    }

    fn call2(&self, f_: u16) {
        match f_ {
            958 => { self.f_paintRoom_958(); },
            959 => { self.f_paintProps_959(); },
            _ => undef_fn(f_),
        }
    }
}
