// Converted from the JS world "treehouse" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("treehouse.bin");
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
    treeh_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), treeh_: Ld::ld(r) } } }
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
    bt_: JC<R<S15>>,
    ch_: JC<Ta<f64>>,
    lf_: JC<Ta<f64>>,
    rs_: JC<Ta<f64>>,
    wet_: Cell<f64>,
    age_: Cell<f64>,
    tw_: Cell<f64>,
    dr_: Cell<f64>,
    sd_: Cell<f64>,
    swp_: Cell<f64>,
    swy_: Cell<f64>,
    wv_: Cell<f64>,
    dp_: Cell<f64>,
    lan_: Cell<f64>,
    bow_: Cell<f64>,
    pg_: Cell<Sym>,
    L_: JC<Arr<Ta<f64>>>,
    sfr_: JC<R<S16>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { q_: Ld::ld(r), cl_: Ld::ld(r), pr_: Ld::ld(r), hh_: Ld::ld(r), bt_: Ld::ld(r), ch_: Ld::ld(r), lf_: Ld::ld(r), rs_: Ld::ld(r), wet_: Ld::ld(r), age_: Ld::ld(r), tw_: Ld::ld(r), dr_: Ld::ld(r), sd_: Ld::ld(r), swp_: Ld::ld(r), swy_: Ld::ld(r), wv_: Ld::ld(r), dp_: Ld::ld(r), lan_: Ld::ld(r), bow_: Ld::ld(r), pg_: Ld::ld(r), L_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r) } } }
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
    wm_: Cell<f64>,
    fire_: Cell<f64>,
    fire0_: Cell<f64>,
    bow_: Cell<f64>,
    pw_: Cell<f64>,
    dsn_: Cell<f64>,
    pool_: Cell<f64>,
    fogc_: JC<Arr<f64>>,
    fogd_: JC<Arr<f64>>,
    fl_: Cell<f64>,
    fx_: Cell<[f64; 2]>,
    tw_: Cell<f64>,
    ox_: Cell<f64>,
    skA_: JC<Arr<f64>>,
    skB_: JC<Arr<f64>>,
    mi_: Cell<f64>,
    frost_: Cell<f64>,
    ice_: Cell<f64>,
    hl_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), hc_: Ld::ld(r), fd_: Ld::ld(r), tr_: Ld::ld(r), lr_: Ld::ld(r), bm_: Ld::ld(r), mO_: Ld::ld(r), pn_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), warm_: Ld::ld(r), wm_: Ld::ld(r), fire_: Ld::ld(r), fire0_: Ld::ld(r), bow_: Ld::ld(r), pw_: Ld::ld(r), dsn_: Ld::ld(r), pool_: Ld::ld(r), fogc_: Ld::ld(r), fogd_: Ld::ld(r), fl_: Ld::ld(r), fx_: Ld::ld(r), tw_: Ld::ld(r), ox_: Ld::ld(r), skA_: Ld::ld(r), skB_: Ld::ld(r), mi_: Ld::ld(r), frost_: Ld::ld(r), ice_: Ld::ld(r), hl_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(233), Sym(135), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 233 => Some(0), 135 => Some(1), 134 => Some(2), _ => None } }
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
    p_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { p_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S27>>,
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
    /// fair wisp big race cold leafH leafA leafB leafC lid
    d: [JC<R<S18>>; 10],
    x: Extra<R<S18>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 10] = [Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 214 => Some(0), 215 => Some(1), 216 => Some(2), 217 => Some(3), 218 => Some(4), 234 => Some(5), 235 => Some(6), 236 => Some(7), 237 => Some(8), 238 => Some(9), _ => None } }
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
    a_: JC<Ta<u8>>,
    d_: JC<Ta<u8>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { a_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S20 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 12] = [Sym(133), Sym(239), Sym(240), Sym(241), Sym(242), Sym(132), Sym(243), Sym(244), Sym(245), Sym(131), Sym(246), Sym(130)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 239 => Some(1), 240 => Some(2), 241 => Some(3), 242 => Some(4), 132 => Some(5), 243 => Some(6), 244 => Some(7), 245 => Some(8), 131 => Some(9), 246 => Some(10), 130 => Some(11), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Sym { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [Cell<Sym>; 36],
    x: Extra<Sym>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 36] = [Sym(247), Sym(167), Sym(169), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(173), Sym(175), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 247 => Some(0), 167 => Some(1), 169 => Some(2), 248 => Some(3), 249 => Some(4), 250 => Some(5), 251 => Some(6), 252 => Some(7), 253 => Some(8), 254 => Some(9), 255 => Some(10), 256 => Some(11), 257 => Some(12), 258 => Some(13), 259 => Some(14), 260 => Some(15), 261 => Some(16), 262 => Some(17), 263 => Some(18), 173 => Some(19), 175 => Some(20), 264 => Some(21), 265 => Some(22), 266 => Some(23), 267 => Some(24), 268 => Some(25), 269 => Some(26), 270 => Some(27), 271 => Some(28), 272 => Some(29), 273 => Some(30), 274 => Some(31), 275 => Some(32), 276 => Some(33), 277 => Some(34), 278 => Some(35), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Sym { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2 R0 D0 E0 S0 F0
    d: [Cell<f64>; 29],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 29] = [Sym(167), Sym(249), Sym(252), Sym(255), Sym(258), Sym(261), Sym(173), Sym(265), Sym(268), Sym(271), Sym(274), Sym(277), Sym(169), Sym(250), Sym(253), Sym(256), Sym(259), Sym(262), Sym(175), Sym(266), Sym(269), Sym(272), Sym(275), Sym(278), Sym(260), Sym(263), Sym(267), Sym(276), Sym(257)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 167 => Some(0), 249 => Some(1), 252 => Some(2), 255 => Some(3), 258 => Some(4), 261 => Some(5), 173 => Some(6), 265 => Some(7), 268 => Some(8), 271 => Some(9), 274 => Some(10), 277 => Some(11), 169 => Some(12), 250 => Some(13), 253 => Some(14), 256 => Some(15), 259 => Some(16), 262 => Some(17), 175 => Some(18), 266 => Some(19), 269 => Some(20), 272 => Some(21), 275 => Some(22), 278 => Some(23), 260 => Some(24), 263 => Some(25), 267 => Some(26), 276 => Some(27), 257 => Some(28), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// C P W O F R D H E N G S
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// C P W O F R D H E N G S
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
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
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S27 {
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
    en_: JC<Arr<R<S28>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S28 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S29 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S30 {
    p_: JC<Ta<i32>>,
    c_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { p_: Ld::ld(r), c_: Ld::ld(r), u_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S31 {
    /// C P W O F R D H E N G S
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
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
    g_PAL_6295: R<S21>,
    g_GR_6296: R<S22>,
    g_MS_6297: JC<R<S17>>,
    g_CLD_6304: Arr<R<S29>>,
    g_HF_6308: Arr<f64>,
    g_HN_6309: Arr<f64>,
    g_FOR_6310: JC<Arr<R<S19>>>,
    g_FY_6311: [f64; 3],
    g_FH_6312: [f64; 3],
    g_RVX_6313: Arr<f64>,
    g_RVW_6314: Arr<f64>,
    g_LWV_6315: Ta<f64>,
    g_T1_6316: JC<Ta<f32>>,
    g_T2_6317: JC<Ta<f32>>,
    g_CSL_6320: Arr<Arr<[f64; 3]>>,
    g_MI_6322: Arr<[f64; 3]>,
    g_LPX_6330: [f64; 4],
    g_POS_6333: [f64; 6],
    g_TWG_6334: [f64; 8],
    g_SHX_6336: [f64; 6],
    g_ROOM_6338: JC<R<S30>>,
    g_FRONT_6339: JC<R<S30>>,
    g_CHC_6359: Arr<[f64; 3]>,
    g_CHL_6360: [f64; 4],
    g_k1_6368: Cell<f64>,
    g_q1_6369: Cell<f64>,
    g_LRX_6371: Arr<[f64; 3]>,
    g_LCO_6372: Arr<[f64; 3]>,
    g_LAM_6373: R<S31>,
    g_WARM_6385: R<S23>,
    g_STO_6386: R<S24>,
    g_MIS_6387: R<S25>,
    g_GN_6388: Arr<Sym>,
    g_PN_6390: NMap<Arr<f64>>,
}
impl Core for W {
    const ID: &'static str = "treehouse";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_TT_6276: Ld::ld(r), g_DT_6277: Ld::ld(r), g_FIRST_6278: Ld::ld(r), g_ST_6279: Ld::ld(r), g_G0_6280: Ld::ld(r), g_PAL_6295: Ld::ld(r), g_GR_6296: Ld::ld(r), g_MS_6297: Ld::ld(r), g_CLD_6304: Ld::ld(r), g_HF_6308: Ld::ld(r), g_HN_6309: Ld::ld(r), g_FOR_6310: Ld::ld(r), g_FY_6311: Ld::ld(r), g_FH_6312: Ld::ld(r), g_RVX_6313: Ld::ld(r), g_RVW_6314: Ld::ld(r), g_LWV_6315: Ld::ld(r), g_T1_6316: Ld::ld(r), g_T2_6317: Ld::ld(r), g_CSL_6320: Ld::ld(r), g_MI_6322: Ld::ld(r), g_LPX_6330: Ld::ld(r), g_POS_6333: Ld::ld(r), g_TWG_6334: Ld::ld(r), g_SHX_6336: Ld::ld(r), g_ROOM_6338: Ld::ld(r), g_FRONT_6339: Ld::ld(r), g_CHC_6359: Ld::ld(r), g_CHL_6360: Ld::ld(r), g_k1_6368: Ld::ld(r), g_q1_6369: Ld::ld(r), g_LRX_6371: Ld::ld(r), g_LCO_6372: Ld::ld(r), g_LAM_6373: Ld::ld(r), g_WARM_6385: Ld::ld(r), g_STO_6386: Ld::ld(r), g_MIS_6387: Ld::ld(r), g_GN_6388: Ld::ld(r), g_PN_6390: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_988(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8308: i64 = 0;
        let mut k_3_8309: i64 = 0;
        let mut k_4_8310: i64 = 0;
        let mut i_2_8311: i64 = 0;
        let mut i_3_8312: i64 = 0;
        let mut i_4_8313: i64 = 0;
        let mut p_2_8318: i64 = 0;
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
        i_2_8311 = 0;;
        'l2: while (i_2_8311 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8311 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8311 = i_2_8311 + 1;
        }
        i_3_8312 = 0;;
        'l3: while (i_3_8312 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8312 = i_3_8312 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8313 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8313 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8313 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8313; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8313, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8313, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8308 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8313; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8308) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8309 = (H_3761.geti(i_4_8313) - p_3765);;
                    k_4_8310 = (if (k_3_8309 < (-1)) { 0 } else { (if (k_3_8309 < 0) { 1 } else { (if (k_3_8309 == 0) { 2 } else { (if (k_3_8309 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8318 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8313; let t6 = self.f_sym_594((4096 + (((p_2_8318 * 5) + k_4_8310) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7162: [f64; 3] = <[f64; 3]>::u();
        c_2_7162 = self.f_C_1_0(c_339);;
        r_340 = self.f_lin_9(c_2_7162[0]);
        g_341 = self.f_lin_9(c_2_7162[1]);
        b_342 = self.f_lin_9(c_2_7162[2]);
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
        let mut l_2_7163: f64 = f64::NAN;
        let mut m_2_7164: f64 = f64::NAN;
        let mut s_2_7165: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7163 = ((l_347 * l_347) * l_347);;
        m_2_7164 = ((m_348 * m_348) * m_348);;
        s_2_7165 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7163) - (3.3077115913 * m_2_7164)) + (0.2309699292 * s_2_7165))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7163) + (2.6097574011 * m_2_7164)) - (0.3413193965 * s_2_7165))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7163) - (0.7034186147 * m_2_7164)) + (1.707614701 * s_2_7165))) as f64)];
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

    fn f_newState_975(&self) -> R<S6> {
        return { let t0: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t1: Arr<R<S14>> = self.f_grid_642(6, 976); let t2: Arr<R<S14>> = self.f_grid_642(110, 977); let t3: Arr<R<S14>> = self.f_grid_642(30, 978); let t4: R<S15> = R::new(S15 { p_: Cell::new(0.35), w_: Cell::new(1e-9) }); let t5: Ta<f64> = Ta::<f64>::new(4.0); let t6: Ta<f64> = Ta::<f64>::new(16.0); let t7: Ta<f64> = Ta::<f64>::from(&Arr::of([1.0, 1.0, 1.0, 1.0, 1.0, 1.0].to_vec())); let t8: f64 = 1e-9; let t9: f64 = 60.0; let t10: f64 = 1e-9; let t11: f64 = 1e-9; let t12: f64 = 30.0; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 0.0; let t19: Sym = Sym(0); let t20: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); R::new(S6 { q_: JC::new(t0), cl_: JC::new(t1), pr_: JC::new(t2), hh_: JC::new(t3), bt_: JC::new(t4), ch_: JC::new(t5), lf_: JC::new(t6), rs_: JC::new(t7), wet_: Cell::new(t8), age_: Cell::new(t9), tw_: Cell::new(t10), dr_: Cell::new(t11), sd_: Cell::new(t12), swp_: Cell::new(t13), swy_: Cell::new(t14), wv_: Cell::new(t15), dp_: Cell::new(t16), lan_: Cell::new(t17), bow_: Cell::new(t18), pg_: Cell::new(t19), L_: JC::new(t20), sfr_: JC::new(<R<S16>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN) }) };
    }

    fn f_ell_909(&self, cx_6468: f64, cy_6469: f64, rx_6470: f64, ry_6471: f64, fl_6472: f64) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let cx_6468 = cx_6468.clone(); let rx_6470 = rx_6470.clone(); let cy_6469 = cy_6469.clone(); let ry_6471 = ry_6471.clone(); let fl_6472 = fl_6472.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6473: f64 = a0_; let mut v_6474: f64 = a1_;         let mut u_2_9522: f64 = f64::NAN;
        let mut v_2_9523: f64 = f64::NAN;
        u_2_9522 = ((u_6473 - cx_6468) / rx_6470);;
        v_2_9523 = ((v_6474 - cy_6469) / ry_6471);;
        if (v_2_9523 > 0.0) {
            v_2_9523 = (v_2_9523 * { let t0 = fl_6472; if tr(t0) { t0 } else { 1.0 } });;
        }
        return ((1.0 - (u_2_9522 * u_2_9522)) - (v_2_9523 * v_2_9523));
 } }); FnV::of(r_) };
    }

    fn f_any_911(&self, a_6475: &Arr<FnV<dyn Fn(&W, f64, f64) -> f64 + 'static>>) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let a_6475 = a_6475.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6476: f64 = a0_; let mut v_6477: f64 = a1_;         let mut m_6478: f64 = f64::NAN;
        let mut i_6479: i64 = 0;
        m_6478 = -9.0;
        i_6479 = 0;;
        'l1: while (i_6479 < a_6475.len()) {
            m_6478 = m::max(m_6478, (a_6475.get(i_6479).f())(w_, u_6476, v_6477));;
            i_6479 = i_6479 + 1;
        }
        return m_6478;
 } }); FnV::of(r_) };
    }

    fn f_hsh_900_0(&self, n_6394: f64) -> f64 {
        let mut s_6395: f64 = f64::NAN;
        s_6395 = (m::sin(((n_6394 * 127.1) + 5.3)) * 43758.5453);
        return (s_6395 - (i64f(m::floor(s_6395)) as f64));
    }

    fn f_q_906(&self, i_6439: f64, j_6440: i64, p_6433: f64, s_6432: i64) -> f64 {
        let mut i_6439 = i_6439;
        if tr(p_6433) {
            i_6439 = (((i_6439 % p_6433) + p_6433) % p_6433);;
        }
        return self.f_hsh_900_0((((i_6439 * 3.17) + ((j_6440 as f64) * 57.3)) + ((s_6432 as f64) * 11.9)));
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_vn_905(&self, x_6430: f64, y_6431: f64, s_6432: i64, p_6433: f64) -> f64 {
        let mut a_6434: i64 = 0;
        let mut b_6435: i64 = 0;
        let mut u_6436: f64 = f64::NAN;
        let mut v_6437: f64 = f64::NAN;
        let mut u_2_9505: f64 = f64::NAN;
        let mut v_2_9506: f64 = f64::NAN;
        a_6434 = i64f(m::floor(x_6430));
        b_6435 = i64f(m::floor(y_6431));
        u_6436 = (x_6430 - (a_6434 as f64));
        v_6437 = (y_6431 - (b_6435 as f64));
        u_2_9505 = ((u_6436 * u_6436) * (3.0 - (2.0 * u_6436)));;
        v_2_9506 = ((v_6437 * v_6437) * (3.0 - (2.0 * v_6437)));;
        return self.f_lerp_3_0(self.f_lerp_3_0(self.f_q_906((a_6434 as f64), b_6435, p_6433, s_6432), self.f_q_906(((a_6434 + 1) as f64), b_6435, p_6433, s_6432), u_2_9505), self.f_lerp_3_0(self.f_q_906((a_6434 as f64), (b_6435 + 1), p_6433, s_6432), self.f_q_906(((a_6434 + 1) as f64), (b_6435 + 1), p_6433, s_6432), u_2_9505), v_2_9506);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_mass_907(&self, w_6441: i64, h_6442: i64, sd_6443: i64, shape_6444: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>, sx_6445: f64, sy_6446: f64, light_6447: u16, rg_6448: f64) -> R<S18> {
        let mut A_6449: Ta<u8> = <Ta<u8>>::u();
        let mut D_6450: Ta<u8> = <Ta<u8>>::u();
        let mut x_6451: i64 = 0;
        let mut y_6452: i64 = 0;
        let mut d_6453: f64 = f64::NAN;
        let mut t_6454: i64 = 0;
        let mut k_6455: i64 = 0;
        let mut rg_2_9507: f64 = f64::NAN;
        let mut x_2_9508: i64 = 0;
        let mut t_3_9510: i64 = 0;
        let mut y_3_9512: i64 = 0;
        rg_2_9507 = { let t0 = rg_6448; if tr(t0) { t0 } else { 1.0 } };;
        A_6449 = Ta::<u8>::new(((w_6441 * h_6442) as f64));
        D_6450 = Ta::<u8>::new(((w_6441 * h_6442) as f64));
        x_6451 = 0;;
        'l1: while (x_6451 < w_6441) {
            t_6454 = (-1);;
            y_6452 = 0;;
            'l2: while (y_6452 < h_6442) {
                'c2: {
                    d_6453 = (((shape_6444.f())(self, (((x_6451 as f64) + 0.5) / (w_6441 as f64)), (((y_6452 as f64) + 0.5) / (h_6442 as f64))) + (((self.f_vn_905(((x_6451 as f64) / sx_6445), ((y_6452 as f64) / sy_6446), sd_6443, f64::NAN) - 0.5) * 0.9) * rg_2_9507)) + (((self.f_vn_905((((x_6451 as f64) / sx_6445) * 2.3), (((y_6452 as f64) / sy_6446) * 2.3), (sd_6443 + 5), f64::NAN) - 0.5) * 0.45) * rg_2_9507));;
                    if (d_6453 <= 0.0) {
                        break 'c2;
                    }
                    if (t_6454 < 0) {
                        t_6454 = y_6452;;
                    }
                    k_6455 = ((y_6452 * w_6441) + x_6451);;
                    { let t1 = k_6455; let t2 = self.call1(light_6447, (((x_6451 as f64) + 0.5) / (w_6441 as f64)), (((y_6452 as f64) + 0.5) / (h_6442 as f64)), ((y_6452 - t_6454) as f64), self.f_vn_905((((x_6451 as f64) / sx_6445) * 1.6), (((y_6452 as f64) / sy_6446) * 1.6), (sd_6443 + 9), f64::NAN), d_6453); A_6449.set(t1, t2); };
                    { let t3 = k_6455; let t4 = self.f_clamp_2_1(i64f(m::round((d_6453 * 190.0))), 1, 255); D_6450.seti(t3, t4); };
                }
                y_6452 = y_6452 + 1;
            }
            x_6451 = x_6451 + 1;
        }
        y_3_9512 = 0;;
        'l3: while (y_3_9512 < h_6442) {
            x_2_9508 = 0;;
            'l4: while (x_2_9508 < w_6441) {
                if (A_6449.geti(((y_3_9512 * w_6441) + x_2_9508)) != 0) {
                    t_3_9510 = 0;;
                    if ((x_2_9508 != 0) && (A_6449.geti((((y_3_9512 * w_6441) + x_2_9508) - 1)) != 0)) {
                        t_3_9510 = t_3_9510 + 1;
                    }
                    if ((x_2_9508 < (w_6441 - 1)) && (A_6449.geti((((y_3_9512 * w_6441) + x_2_9508) + 1)) != 0)) {
                        t_3_9510 = t_3_9510 + 1;
                    }
                    if ((y_3_9512 != 0) && (A_6449.geti((((y_3_9512 * w_6441) - w_6441) + x_2_9508)) != 0)) {
                        t_3_9510 = t_3_9510 + 1;
                    }
                    if ((y_3_9512 < (h_6442 - 1)) && (A_6449.geti((((y_3_9512 * w_6441) + w_6441) + x_2_9508)) != 0)) {
                        t_3_9510 = t_3_9510 + 1;
                    }
                    if (t_3_9510 < 2) {
                        A_6449.seti(((y_3_9512 * w_6441) + x_2_9508), 0);;
                    }
                }
                x_2_9508 = x_2_9508 + 1;
            }
            y_3_9512 = y_3_9512 + 1;
        }
        return R::new(S18 { w_: Cell::new((w_6441 as f64)), h_: Cell::new((h_6442 as f64)), a_: JC::new(A_6449.clone()), d_: JC::new(D_6450.clone()) });
    }

    fn f_masses_914(&self) -> R<S17> {
        let mut x_6483: i64 = 0;
        let mut y_6484: i64 = 0;
        let mut n_6485: f64 = f64::NAN;
        let mut A_6486: Ta<u8> = <Ta<u8>>::u();
        let mut D_6487: f64 = f64::NAN;
        if self.g_MS_6297.get().some() {
            return self.g_MS_6297.get();
        }
        self.g_MS_6297.set({ let t0: R<S18> = self.f_mass_907(48, 11, 71, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.36, 0.8, 0.28, 0.6, 3.0), self.f_ell_909(0.66, 0.86, 0.32, 0.42, 2.8)])), 4.4, 2.5, 915, f64::NAN); let t1: R<S18> = self.f_mass_907(34, 6, 19, &self.f_ell_909(0.5, 0.7, 0.48, 0.6, 2.4), 6.0, 2.0, 915, f64::NAN); let t2: R<S18> = self.f_mass_907(56, 13, 83, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.66, 0.82, 0.25, 0.6, 3.0), self.f_ell_909(0.36, 0.88, 0.34, 0.5, 3.0)])), 4.6, 2.7, 915, f64::NAN); let t3: R<S18> = self.f_mass_907(58, 9, 47, &{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6496: f64 = a0_; let mut v_6497: f64 = a1_;         let mut c_6498: f64 = f64::NAN;
        c_6498 = (0.7 - (u_6496 * 0.4));
        return ((0.85 - m::sq(((v_6497 - c_6498) / (0.14 + (0.24 * u_6496))))) - m::pow(((u_6496 - 0.55) / 0.5), 4.0));
 } }); FnV::of(r_) }, 8.0, 2.0, 915, f64::NAN); let t4: R<S18> = self.f_mass_907(50, 10, 91, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.3, 0.5, 0.3, 0.52, 1.6), self.f_ell_909(0.68, 0.4, 0.33, 0.4, 1.4)])), 5.0, 2.6, 918, f64::NAN); let t5: R<S18> = self.f_mass_907(32, 22, 29, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.5, 0.4, 0.36, 0.3, 1.1), self.f_ell_909(0.26, 0.58, 0.24, 0.2, 1.3), self.f_ell_909(0.76, 0.56, 0.24, 0.22, 1.3), self.f_ell_909(0.5, 0.74, 0.3, 0.2, 1.2)])), 2.8, 2.2, 916, 0.85); let t6: R<S18> = self.f_mass_907(36, 17, 63, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.64, 0.34, 0.3, 0.23, 1.1), self.f_ell_909(0.32, 0.54, 0.26, 0.2, 1.3), self.f_ell_909(0.8, 0.72, 0.24, 0.26, 1.4)])), 2.8, 2.1, 916, 0.85); let t7: R<S18> = self.f_mass_907(19, 12, 38, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.42, 0.56, 0.32, 0.3, 1.2), self.f_ell_909(0.7, 0.42, 0.24, 0.24, 1.2)])), 2.6, 2.0, 916, 0.9); let t8: R<S18> = self.f_mass_907(20, 13, 12, &self.f_any_911(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_909(0.35, 0.6, 0.28, 0.28, 1.2), self.f_ell_909(0.66, 0.42, 0.25, 0.24, 1.2)])), 2.6, 2.0, 916, 0.9); R::new(S17 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8), JC::new(<R<S18>>::u())], x: Default::default() }) });;
        A_6486 = Ta::<u8>::new(((160 * 24) as f64));;
        x_6483 = 0;;
        'l1: while (x_6483 < 160) {
            n_6485 = ((8.0 + (9.0 * self.f_vn_905(((x_6483 as f64) / 20.0), 0.5, 4, 8.0))) + (4.0 * self.f_vn_905(((x_6483 as f64) / 5.0), 2.5, 6, 32.0)));;
            y_6484 = 0;;
            'l2: while (((y_6484 as f64) < n_6485) && (y_6484 < 24)) {
                D_6487 = (((self.f_vn_905(((x_6483 as f64) / 20.0), ((y_6484 as f64) / 5.0), 12, 8.0) * 0.75) + (self.f_vn_905(((x_6483 as f64) / 8.0), ((y_6484 as f64) / 3.0), 14, 20.0) * 0.25)) + (if ((n_6485 - (y_6484 as f64)) < 2.4) { 0.16 } else { 0.0 }));;
                A_6486.seti(((y_6484 * 160) + x_6483), (if (D_6487 < 0.36) { 1 } else { (if (D_6487 < 0.5) { 2 } else { (if (D_6487 < 0.66) { 3 } else { 4 }) }) }));;
                y_6484 = y_6484 + 1;
            }
            x_6483 = x_6483 + 1;
        }
        self.g_MS_6297.r().d[9].set(R::new(S18 { w_: Cell::new(160.0), h_: Cell::new(24.0), a_: JC::new(A_6486.clone()), d_: JC::new(<Ta<u8>>::u()) }));;
        return self.g_MS_6297.get();
    }

    fn f_forest0_927(&self) {
        let mut x_6572: i64 = 0;
        let mut y_6573: i64 = 0;
        let mut v_6574: f64 = f64::NAN;
        let mut l_6575: i64 = 0;
        let mut i_6576: i64 = 0;
        let mut t_6577: i64 = 0;
        let mut b_6578: f64 = f64::NAN;
        let mut q_6579: f64 = f64::NAN;
        let mut bi_6580: i64 = 0;
        let mut A_6581: Ta<u8> = <Ta<u8>>::u();
        let mut D_6582: Ta<u8> = <Ta<u8>>::u();
        let mut cr_6583: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut sp_6584: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n_6585: f64 = f64::NAN;
        let mut x_2_9557: i64 = 0;
        let mut x_3_9558: i64 = 0;
        let mut x_4_9559: i64 = 0;
        let mut y_2_9560: i64 = 0;
        let mut y_3_9561: i64 = 0;
        let mut y_4_9562: f64 = f64::NAN;
        let mut y_5_9563: i64 = 0;
        let mut q_3_9565: f64 = f64::NAN;
        let mut q_4_9566: f64 = f64::NAN;
        let mut q_5_9567: f64 = f64::NAN;
        let mut q_6_9568: f64 = f64::NAN;
        let mut q_7_9569: f64 = f64::NAN;
        let mut A_2_9570: Ta<u8> = <Ta<u8>>::u();
        let mut D_2_9571: Ta<u8> = <Ta<u8>>::u();
        let mut t_3_9573: i64 = 0;
        let mut n_3_9575: f64 = f64::NAN;
        let mut v_3_9577: f64 = f64::NAN;
        let mut i_3_9579: i64 = 0;
        let mut i_4_9580: f64 = f64::NAN;
        let mut i_5_9581: i64 = 0;
        let mut b_2_9584: f64 = f64::NAN;
        x_6572 = 0;;
        'l1: while (x_6572 < 128) {
            self.g_HF_6308.set(x_6572, (i64f(m::round((((24.0 - (2.6 * m::exp((-(m::sq((((x_6572 - 27) as f64) / 15.0))))))) - (2.6 * m::exp((-(m::sq((((x_6572 - 92) as f64) / 14.0))))))) - (0.5 * m::sin(((x_6572 as f64) * 0.25)))))) as f64));;
            self.g_HN_6309.set(x_6572, (i64f(m::round(((26.0 - (1.8 * m::exp((-(m::sq((((x_6572 - 82) as f64) / 11.0))))))) - (1.4 * m::exp((-(m::sq((((x_6572 - 10) as f64) / 14.0))))))))) as f64));;
            x_6572 = x_6572 + 1;
        }
        y_6573 = 0;;
        'l2: while (y_6573 < 20) {
            q_6579 = ((y_6573 as f64) / 15.0);;
            self.g_RVX_6313.set(y_6573, (70.0 + ((7.0 * m::sin(((q_6579 * 5.2) + 0.2))) * (0.5 + (q_6579 * 0.5)))));;
            self.g_RVW_6314.set(y_6573, (0.8 + (q_6579 * 5.2)));;
            y_6573 = y_6573 + 1;
        }
        self.g_FOR_6310.set(Arr::<R<S19>>::of(vec![]));;
        A_6581 = Ta::<u8>::new(((128 * 20) as f64));;
        D_6582 = Ta::<u8>::new(((128 * 20) as f64));;
        x_2_9557 = 0;;
        'l3: while (x_2_9557 < 128) {
            t_6577 = i64f(m::round((((self.f_vn_905(((x_2_9557 as f64) / 3.0), 1.0, 61, f64::NAN) - 0.5) * 2.2) + ((if (self.f_hsh_900_0(((x_2_9557 as f64) * 1.3)) > 0.7) { 0 } else { 1 }) as f64))));;
            y_2_9560 = 0.max(t_6577);;
            'l4: while (y_2_9560 < 20) {
                n_6585 = (1.0 + ((y_2_9560 as f64) * 0.12));;
                v_6574 = self.f_vn_905(((x_2_9557 as f64) / (3.4 * n_6585)), ((y_2_9560 as f64) / (1.2 * n_6585)), 71, f64::NAN);;
                i_6576 = (if (v_6574 < 0.3) { 1 } else { (if (v_6574 < 0.52) { 2 } else { (if (v_6574 < 0.74) { 3 } else { 4 }) }) });;
                A_6581.seti(((y_2_9560 * 128) + x_2_9557), i_6576);;
                D_6582.seti(((y_2_9560 * 128) + x_2_9557), (if (v_6574 < 0.3) { 0 } else { (if (v_6574 < 0.6) { 3 } else { 6 }) }));;
                q_3_9565 = m::abs(((x_2_9557 as f64) - self.g_RVX_6313.get(y_2_9560)));;
                if ((y_2_9560 > 1) && (q_3_9565 < self.g_RVW_6314.get(y_2_9560))) {
                    A_6581.seti(((y_2_9560 * 128) + x_2_9557), 9);;
                } else {
                    if (((y_2_9560 > 1) && (q_3_9565 < (self.g_RVW_6314.get(y_2_9560) + 1.7))) && (y_2_9560 > 4)) {
                        A_6581.seti(((y_2_9560 * 128) + x_2_9557), 8);;
                    }
                }
                y_2_9560 = y_2_9560 + 1;
            }
            x_2_9557 = x_2_9557 + 1;
        }
        let _ = self.g_FOR_6310.r().push(R::new(S19 { a_: JC::new(A_6581.clone()), d_: JC::new(D_6582.clone()) }));
        l_6575 = 1;;
        'l5: while (l_6575 < 3) {
            n_3_9575 = vg(&self.g_FH_6312, l_6575);;
            A_2_9570 = Ta::<u8>::new((128.0 * n_3_9575));;
            D_2_9571 = Ta::<u8>::new((128.0 * n_3_9575));;
            cr_6583 = (if (l_6575 == 1) { Arr::<[f64; 3]>::of(vec![[7.0, 7.0, 11.0], [24.0, 9.0, 12.0], [40.0, 9.0, 10.0], [55.0, 10.0, 9.0], [68.0, 16.0, 7.0], [80.0, 9.0, 8.0], [92.0, 6.0, 11.0], [106.0, 7.0, 11.0]]) } else { Arr::<[f64; 3]>::of(vec![[12.0, 3.0, 13.0], [31.0, 1.0, 12.0], [50.0, 4.0, 12.0], [66.0, 6.0, 11.0], [84.0, 3.0, 12.0], [103.0, 2.0, 13.0]]) });;
            sp_6584 = (if (l_6575 == 1) { Arr::<[f64; 3]>::of(vec![[27.0, 3.0, 0.36], [39.0, 0.0, 0.34], [66.0, 6.0, 0.36], [81.0, 0.0, 0.34]]) } else { Arr::<[f64; 3]>::of(vec![]) });;
            x_3_9558 = 0;;
            'l6: while (x_3_9558 < 128) {
                b_6578 = 99.0;;
                bi_6580 = 0;;
                i_3_9579 = 0;;
                'l7: while (i_3_9579 < cr_6583.len()) {
                    q_4_9566 = (((x_3_9558 as f64) - cr_6583.at(i_3_9579)[0]) / cr_6583.at(i_3_9579)[2]);;
                    q_5_9567 = (cr_6583.at(i_3_9579)[1] + ((6.0 * q_4_9566) * q_4_9566));;
                    if (q_5_9567 < b_6578) {
                        b_6578 = q_5_9567;;
                        bi_6580 = i_3_9579;;
                    }
                    i_3_9579 = i_3_9579 + 1;
                }
                t_3_9573 = i64f(m::round(((b_6578 + ((self.f_vn_905(((x_3_9558 as f64) / 2.3), 1.0, (21 + l_6575), f64::NAN) - 0.5) * 4.0)) + ((if (self.f_hsh_900_0((((x_3_9558 as f64) * 1.7) + (l_6575 as f64))) > 0.7) { (-1) } else { 0 }) as f64))));;
                if (t_3_9573 < 0) {
                    t_3_9573 = 0;;
                }
                q_6_9568 = (((x_3_9558 as f64) - cr_6583.at(bi_6580)[0]) / cr_6583.at(bi_6580)[2]);;
                y_3_9561 = t_3_9573;;
                'l8: while ((y_3_9561 as f64) < n_3_9575) {
                    i_4_9580 = ((((((y_3_9561 - t_3_9573) as f64) * 0.32) - (q_6_9568 * 1.1)) + ((self.f_vn_905(((x_3_9558 as f64) / 3.4), ((y_3_9561 as f64) / 1.7), (33 + l_6575), f64::NAN) - 0.5) * 3.8)) + 1.3);;
                    A_2_9570.seti(((y_3_9561 * 128) + x_3_9558), (if (i_4_9580 < 1.0) { 1 } else { (if (i_4_9580 < 2.1) { 2 } else { (if (i_4_9580 < 3.5) { 3 } else { 4 }) }) }));;
                    D_2_9571.seti(((y_3_9561 * 128) + x_3_9558), 17.min((y_3_9561 - t_3_9573)));;
                    y_3_9561 = y_3_9561 + 1;
                }
                i_5_9581 = 0;;
                'l9: while (i_5_9581 < sp_6584.len()) {
                    y_4_9562 = sp_6584.at(i_5_9581)[1];;
                    'l10: while (y_4_9562 < n_3_9575) {
                        v_3_9577 = (y_4_9562 - sp_6584.at(i_5_9581)[1]);;
                        q_7_9569 = ((x_3_9558 as f64) - sp_6584.at(i_5_9581)[0]);;
                        b_2_9584 = (if (v_3_9577 < 2.0) { 0.6 } else { ((0.8 + ((v_3_9577 % 4.0) * 0.75)) + ((v_3_9577 * sp_6584.at(i_5_9581)[2]) * 0.7)) });;
                        if (m::abs((q_7_9569 + (self.f_hsh_900_0(((v_3_9577 * 3.3) + (i_5_9581 as f64))) - 0.5))) <= b_2_9584) {
                            A_2_9570.setif(((y_4_9562 * 128.0) + (x_3_9558 as f64)), (if (q_7_9569 > (b_2_9584 * 0.25)) { (if ((v_3_9577 % 4.0) < 1.0) { 2 } else { 1 }) } else { (if ((v_3_9577 % 4.0) < 1.0) { 4 } else { 3 }) }));;
                            if (((v_3_9577 % 4.0) == 3.0) && (q_7_9569 > 0.0)) {
                                A_2_9570.setif(((y_4_9562 * 128.0) + (x_3_9558 as f64)), 1);;
                            }
                            D_2_9571.setf(((y_4_9562 * 128.0) + (x_3_9558 as f64)), (if (((v_3_9577 % 4.0) == 3.0) || (v_3_9577 < 2.0)) { 0.0 } else { m::min(17.0, (2.0 + (v_3_9577 % 4.0))) }));;
                            { let t0 = ((y_4_9562 * 128.0) + (x_3_9558 as f64)); let t1 = A_2_9570.getif(t0); let t2 = (t1 + (4 * 0)); A_2_9570.setif(t0, t2);  };
                        }
                        y_4_9562 = y_4_9562 + 1.0;
                    }
                    i_5_9581 = i_5_9581 + 1;
                }
                x_3_9558 = x_3_9558 + 1;
            }
            let _ = self.g_FOR_6310.r().push(R::new(S19 { a_: JC::new(A_2_9570.clone()), d_: JC::new(D_2_9571.clone()) }));
            l_6575 = l_6575 + 1;
        }
        self.g_T1_6316.set(Ta::<f32>::new(((256 * 40) as f64)));;
        self.g_T2_6317.set(Ta::<f32>::new(((256 * 40) as f64)));;
        y_5_9563 = 0;;
        'l11: while (y_5_9563 < 40) {
            x_4_9559 = 0;;
            'l12: while (x_4_9559 < 256) {
                { let t3 = self.g_T1_6316.get(); let t4 = ((y_5_9563 * 256) + x_4_9559); let t5 = self.f_vn_905(((x_4_9559 as f64) / 8.0), ((y_5_9563 as f64) / 2.6), 5, 32.0); t3.set(t4, t5); };
                { let t6 = self.g_T2_6317.get(); let t7 = ((y_5_9563 * 256) + x_4_9559); let t8 = self.f_vn_905(((x_4_9559 as f64) / 4.0), ((y_5_9563 as f64) / 1.5), 9, 64.0); t6.set(t7, t8); };
                x_4_9559 = x_4_9559 + 1;
            }
            y_5_9563 = y_5_9563 + 1;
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

    fn f_PALN_983(&self, p_7087: Sym) -> Arr<f64> {
        let mut a_7088: Arr<f64> = <Arr<f64>>::u();
        if (self.g_PN_6390.get((p_7087.0 as f64))).some() {
            return self.g_PN_6390.get((p_7087.0 as f64));
        }
        a_7088 = Arr::<f64>::of(vec![]);
        (self.st.split(self.g_PAL_6295.dg(p_7087), Sym(34))).for_each(|b0_: Sym, b1_: i64| { let mut h_7089: Sym = b0_;         let mut h_2_9804: [f64; 3] = <[f64; 3]>::u();
        h_2_9804 = self.f_C_1_1(self.st.cat(Sym(37), h_7089));;
        let _ = { let t0 = a_7088.clone(); t0.push(h_2_9804[0]); t0.push(h_2_9804[1]); t0.push(h_2_9804[2]); t0.len() };
 });
        return { let t1 = p_7087; let t2 = a_7088.clone(); self.g_PN_6390.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_es_979_0(&self, id_7060: Sym, v_7061: f64, r_7062: f64) -> f64 {
        let mut z_7063: Arr<f64> = <Arr<f64>>::u();
        let mut f_7064: f64 = f64::NAN;
        z_7063 = self.g_ST_6279.r().q_.r().get((id_7060.0 as f64));
        if !z_7063.clone().some() {
            z_7063 = { let t0 = (self.g_ST_6279.r().q_.get()); let t1 = id_7060; let t2 = Arr::<f64>::of(vec![(v_7061 + 1e-9), (v_7061 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7064 = (1.0 - m::exp(((-self.g_DT_6277.get()) * { let t3 = r_7062; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7063.get(0); let t5 = (t4 + ((v_7061 - z_7063.get(0)) * f_7064)); z_7063.set(0, t5);  };
        {  let t6 = z_7063.get(1); let t7 = (t6 + ((z_7063.get(0) - z_7063.get(1)) * f_7064)); z_7063.set(1, t7);  };
        return z_7063.get(1);
    }

    fn f_pc_982(&self, j_7086: i64, Lg_7077: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7077.at(1).get((j_7086 * 3)), Lg_7077.at(1).get(((j_7086 * 3) + 1)), Lg_7077.at(1).get(((j_7086 * 3) + 2))]);
    }

    fn f_es_979_1(&self, id_7060: Sym, v_7061: i64, r_7062: f64) -> f64 {
        let mut z_7063: Arr<f64> = <Arr<f64>>::u();
        let mut f_7064: f64 = f64::NAN;
        z_7063 = self.g_ST_6279.r().q_.r().get((id_7060.0 as f64));
        if !z_7063.clone().some() {
            z_7063 = { let t0 = (self.g_ST_6279.r().q_.get()); let t1 = id_7060; let t2 = Arr::<f64>::of(vec![((v_7061 as f64) + 1e-9), ((v_7061 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7064 = (1.0 - m::exp(((-self.g_DT_6277.get()) * { let t3 = r_7062; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7063.get(0); let t5 = (t4 + (((v_7061 as f64) - z_7063.get(0)) * f_7064)); z_7063.set(0, t5);  };
        {  let t6 = z_7063.get(1); let t7 = (t6 + ((z_7063.get(0) - z_7063.get(1)) * f_7064)); z_7063.set(1, t7);  };
        return z_7063.get(1);
    }

    fn f_C_1_2(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7158: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7159: Arr<f64> = <Arr<f64>>::u();
        a_2_7158 = self.f_C_1_2(&a_324);;
        b_2_7159 = self.f_C_1_2(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7158.get(0) + ((b_2_7159.get(0) - a_2_7158.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7158.get(1) + ((b_2_7159.get(1) - a_2_7158.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7158.get(2) + ((b_2_7159.get(2) - a_2_7158.get(2)) * t_326)))) as f64)]);
    }

    fn f_hsh_900_1(&self, n_6394: i64) -> f64 {
        let mut s_6395: f64 = f64::NAN;
        s_6395 = (m::sin((((n_6394 as f64) * 127.1) + 5.3)) * 43758.5453);
        return (s_6395 - (i64f(m::floor(s_6395)) as f64));
    }

    fn f_pulse_913(&self, v_6480: f64) -> f64 {
        return (if (v_6480 < 0.0) { 0.0 } else { (if (v_6480 < 0.2) { (v_6480 / 0.2) } else { m::exp(((-(v_6480 - 0.2)) * 2.4)) }) });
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

    fn f_make_595(&self, c_3777: &R<S26>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S27>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(152)) { 1.0 } else { (if (c_3777.size_.get() == Sym(150)) { 0.66 } else { (if (c_3777.size_.get() == Sym(153)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8321: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8321 = (K_3783 - 1);;
        'l2: while (i_2_8321 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8321) * ((i_2_8321 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8321);;
            o_3795.set(i_2_8321, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8321 = i_2_8321 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(154) } };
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
        let mut j_2_8305: i64 = 0;
        let mut f_2_8306: f64 = f64::NAN;
        let mut g_2_8307: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8306 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8307 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8305 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8306)) + (l_g_NZ_3703.get((a_3745 + j_2_8305)) * f_2_8306)) * (1.0 - g_2_8307)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8306)) + (l_g_NZ_3703.get((b_3746 + j_2_8305)) * f_2_8306)) * g_2_8307));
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
        let mut m_3824: R<S27> = <R<S27>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8324: i64 = 0;
        let mut y_3_8325: i64 = 0;
        let mut y_4_8326: i64 = 0;
        let mut y_5_8327: i64 = 0;
        let mut y_6_8328: i64 = 0;
        let mut x_3_8330: i64 = 0;
        let mut x_4_8331: i64 = 0;
        let mut x_5_8332: i64 = 0;
        let mut d_3_8334: f64 = f64::NAN;
        let mut c_3_8336: i64 = 0;
        let mut c_4_8337: i64 = 0;
        let mut c_5_8338: i64 = 0;
        let mut b_3_8340: f64 = f64::NAN;
        let mut a_3_8342: f64 = f64::NAN;
        let mut a_4_8343: f64 = f64::NAN;
        let mut i_3_8345: i64 = 0;
        let mut i_4_8346: i64 = 0;
        let mut i_5_8347: i64 = 0;
        let mut p_3_8349: i64 = 0;
        let mut p_4_8350: f64 = f64::NAN;
        let mut j_3_8352: i64 = 0;
        let mut j_4_8353: i64 = 0;
        let mut q_3_8355: i64 = 0;
        let mut q_4_8356: f64 = f64::NAN;
        let mut g_3_8358: i64 = 0;
        let mut g_4_8359: f64 = f64::NAN;
        let mut g_5_8360: f64 = f64::NAN;
        let mut g_6_8361: f64 = f64::NAN;
        let mut g_7_8362: f64 = f64::NAN;
        let mut g_8_8363: f64 = f64::NAN;
        let mut e_3_8365: f64 = f64::NAN;
        let mut e_4_8366: R<S28> = <R<S28>>::u();
        let mut hi_3_8369: f64 = f64::NAN;
        let mut lo_3_8371: f64 = f64::NAN;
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
                g_3_8358 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8358, (a_3813 / d_3816));;
                    H_3822.set(g_3_8358, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8358, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8365 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8365 > 1.01) {
            i_3_8345 = 0;;
            'l5: while (i_3_8345 < A_3821.len()) {
                { let t0 = i_3_8345; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8345) - 0.45) * e_3_8365)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8345; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8345) - 0.4) * e_3_8365)), 0, 1); U_3823.set(t2, t3); };
                i_3_8345 = i_3_8345 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S27 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S28>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8330 = 0;;
        'l6: while (x_3_8330 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8330; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8330; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8324 = 0;;
            'l7: while (y_2_8324 < h_3806) {
                if (A_3821.get(((((y_2_8324 + 1) * s_3807) + x_3_8330) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8330) < 0) {
                        m_3824.ty_.r().seti(x_3_8330, y_2_8324);;
                    }
                    m_3824.by_.r().seti(x_3_8330, y_2_8324);;
                }
                y_2_8324 = y_2_8324 + 1;
            }
            x_3_8330 = x_3_8330 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S28>>::of(vec![]));;
        i_4_8346 = 0;;
        'l8: while (i_4_8346 < 2) {
            c_3_8336 = 0;; y_3_8325 = 1;;
            'l9: while (y_3_8325 <= h_3806) {
                if (A_3821.get(((y_3_8325 * s_3807) + (if (i_4_8346 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8336 = c_3_8336 + 1;
                }
                y_3_8325 = y_3_8325 + 1;
            }
            q_3_8355 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8346; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8336 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8336 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8366 = R::new(S28 { p_: JC::new(Ta::<i32>::new(((q_3_8355 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8355 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8355 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8355 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8366.clone());
            d_3_8334 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8346 * 40) as f64));;
            x_4_8331 = 0;;
            'l10: while (x_4_8331 < q_3_8355) {
                u_3802 = (((x_4_8331 as f64) + 0.5) / (q_3_8355 as f64));;
                j_3_8352 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8331 as f64) * 1.35)))));;
                if (i_4_8346 != 0) {
                    j_3_8352 = ((w_3805 - 1) - j_3_8352);;
                }
                g_4_8359 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8342 = self.f_cl_590_1((m::pow(g_4_8359, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8331 as f64) * 0.17) / sx_3803) + d_3_8334), 3.0) * 2.0) + self.f_nz_591(((((x_4_8331 as f64) * 0.45) / sx_3803) + d_3_8334), 9.0))))), 0.05, 1);;
                a_4_8343 = (1.0 - ((1.0 - a_3_8342) * m::min(1.0, ((x_4_8331 as f64) / 3.0))));;
                b_3_8340 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8331 as f64) * 0.09) / sx_3803) + d_3_8334), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8326 = (h_3806 - 1);;
                'l11: while (y_4_8326 >= 0) {
                    if (A_3821.get(((((y_4_8326 + 1) * s_3807) + j_3_8352) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8326 as f64);;
                        }
                        lo_3826 = (y_4_8326 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8326 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8326 = y_4_8326 - 1;
                }
                if ((x_4_8331 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8331 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8366.m_.r().set(x_4_8331, (0.85 * m::min(1.0, (((x_4_8331 + 1) as f64) / 4.0))));;
                y_5_8327 = 0;;
                'l12: while (y_5_8327 < h_3806) {
                    'c12: {
                        g_5_8360 = (b_3_8340 + ((((y_5_8327 as f64) + 0.5) - b_3_8340) / (if ((y_5_8327 as f64) < b_3_8340) { a_4_8343 } else { (0.2 + (0.8 * a_4_8343)) })));;
                        p_3_8349 = i64f(m::floor(g_5_8360));;
                        if (((p_3_8349 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8349 > (-5))) {
                            p_3_8349 = 0;;
                        }
                        c_4_8337 = ((y_5_8327 * q_3_8355) + x_4_8331);;
                        if ((p_3_8349 < 0) || (p_3_8349 >= h_3806)) {
                            e_4_8366.k_.r().seti(c_4_8337, 0);;
                            break 'c12;
                        }
                        e_4_8366.p_.r().seti(c_4_8337, ((p_3_8349 * w_3805) + j_3_8352));;
                        g_6_8361 = ((0.5 + (self.f_nz_591((((((x_4_8331 as f64) * 0.1) / sx_3803) + ((y_5_8327 as f64) * 0.05)) + d_3_8334), ((((y_5_8327 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8331 as f64) * 0.31) / sx_3803) + d_3_8334), ((((y_5_8327 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8366.k_.get(); let t15 = c_4_8337; let t16 = self.f_cl_590_0((((g_6_8361 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8349 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8366.k_.get(); let t18 = c_4_8337; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8331 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8362 = self.f_cl_590_0((((p_3_8349 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8366.v_.get(); let t22 = c_4_8337; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8362)) + (0.4 * self.f_nz_591(((((x_4_8331 as f64) * 0.13) / sx_3803) + d_3_8334), ((((y_5_8327 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8346 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8327 = y_5_8327 + 1;
                }
                x_4_8331 = x_4_8331 + 1;
            }
            i_4_8346 = i_4_8346 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8347 = 0;;
        'l13: while (i_5_8347 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8347)) {
                y_6_8328 = 0;;
                'l14: while (y_6_8328 < h_3806) {
                    'c14: {
                        x_5_8332 = 0;;
                        'l15: while ((x_5_8332 < w_3805) && (A_3821.get((((y_6_8328 + 1) * s_3807) + (if (i_5_8347 != 0) { (w_3805 - x_5_8332) } else { (x_5_8332 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8328 * w_3805) + (if (i_5_8347 != 0) { ((w_3805 - 1) - x_5_8332) } else { x_5_8332 })), 1);;
                            x_5_8332 = x_5_8332 + 1;
                        }
                        if (x_5_8332 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8353 = 0;;
                        'l16: while ((j_4_8353 < 26) && ((x_5_8332 + j_4_8353) < w_3805)) {
                            c_5_8338 = (if (i_5_8347 != 0) { (((w_3805 - 1) - x_5_8332) - j_4_8353) } else { (x_5_8332 + j_4_8353) });;
                            g_8_8363 = ((0.45 + (self.f_nz_591(((((c_5_8338 as f64) * 0.09) / sx_3803) + ((i_5_8347 * 40) as f64)), ((((y_6_8328 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8338 as f64) * 0.3) / sx_3803), ((((y_6_8328 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8328 * w_3805) + c_5_8338); let t26 = m::max(m_3824.F_.r().get(((y_6_8328 * w_3805) + c_5_8338)), (1.0 - self.f_cl_590_0((((j_4_8353 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8363, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8328 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8338 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8328 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8353 = j_4_8353 + 1;
                        }
                    }
                    y_6_8328 = y_6_8328 + 1;
                }
            }
            i_5_8347 = i_5_8347 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8350 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8356 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8350) + (((v3_3801 - 0.5) * q_4_8356) * 0.4)));;
        lo_3_8371 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8369 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8371 = { let a_ = f_3796.rest_.get(); hi_3_8369 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8371, hi_3_8369))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S27> = <R<S27>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8372: f64 = f64::NAN;
        let mut p_2_8373: i64 = 0;
        let mut p_3_8374: f64 = f64::NAN;
        let mut p_4_8375: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8376: i64 = 0;
        let mut a_3_8377: f64 = f64::NAN;
        let mut u_2_8378: f64 = f64::NAN;
        let mut u_3_8379: f64 = f64::NAN;
        let mut u_4_8380: f64 = f64::NAN;
        let mut i_3_8382: i64 = 0;
        let mut k_3_8384: f64 = f64::NAN;
        let mut k_4_8385: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8372 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8372 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8372) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8372);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8372);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8372 < 0.004)) {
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
        if ((w_2_8372 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8372 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8376 = 0;;
            'l1: while (a_2_8376 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8376 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8373 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8373 > 0) && ((p_2_8373 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8373) - m_3838.ty_.r().geti(p_2_8373)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8376 = a_2_8376 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8374 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8374) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8374) as f64)) + (((m_3838.by_.r().getif(p_3_8374) - m_3838.ty_.r().getif(p_3_8374)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8377 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8375 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8375 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8382 = 0;;
            'l2: while (i_3_8382 < p_4_8375.len()) {
                'c2: {
                    u_2_8378 = (f_3830.ub_.get() - p_4_8375.at(i_3_8382)[0]);;
                    if (u_2_8378 < 0.0) {
                        break 'c2;
                    }
                    u_3_8379 = ((if (u_2_8378 < 0.07) { (u_2_8378 / 0.07) } else { m::exp(((-(u_2_8378 - 0.07)) * 4.2)) }) * p_4_8375.at(i_3_8382)[1]);;
                    if (u_3_8379 >= a_3_8377) {
                        a_3_8377 = u_3_8379;;
                        {  let t16 = ((if (((i_3_8382 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8382) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8382 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8382 = i_3_8382 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8380 = ((f_3830.ub_.get() - p_4_8375.at(1)[0]) - 0.03);;
                k_3_8384 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8380 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8380 < k_3_8384) { 1.0 } else { m::exp(((-(u_4_8380 - k_3_8384)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8385 = (self.f_cl_590_0(((w_2_8372 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8377 < 0.02) { 1e-9 } else { (a_3_8377 * k_4_8385) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8385)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__920(&self, st_6513: &R<S6>, on_6514: bool, dt_6515: f64, t_6516: f64) -> R<S16> {
        let mut f_6517: R<S16> = <R<S16>>::u();
        f_6517 = { let t0 = st_6513.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S26 { id_: Cell::new(Sym(149)), x0_: Cell::new(9.0), x1_: Cell::new(96.0), y0_: Cell::new(4.0), y1_: Cell::new(30.0), top_: Cell::new(5.0), base_: Cell::new(18.0), ground_: Cell::new(26.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(151)), free_: Cell::new([14.0, 66.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(150)) })); st_6513.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6513.stw_.get().is_nan()) { ((if on_6514 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6513.stw_.get() + (if on_6514 { (dt_6515 / 4.0) } else { ((-dt_6515) / 6.0) })), 0, 1) }); st_6513.stw_.set(t2); };
        let _ = self.f_step_599(&f_6517, ((st_6513.stw_.get() * st_6513.stw_.get()) * (3.0 - (2.0 * st_6513.stw_.get()))), t_6516);
        {  let t3 = (if (st_6513.dfa_.get().is_nan()) { ((if tr(f_6517.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6513.dfa_.get() + ((if tr(f_6517.on_.get()) { (-dt_6515) } else { dt_6515 }) / 1.5)), 0, 1) }); st_6513.dfa_.set(t3); };
        return f_6517.clone();
    }

    fn f_ease_981(&self, page_7066: Sym, tn_7067: i64, first_7068: bool, dt_7069: f64, t_7070: f64) -> R<S10> {
        let mut st_7071: R<S6> = <R<S6>>::u();
        let mut pg_7072: Sym = Sym(0);
        let mut i_7073: i64 = 0;
        let mut w_7074: f64 = f64::NAN;
        let mut tp_7076: Arr<f64> = <Arr<f64>>::u();
        let mut Lg_7077: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut f5_7078: f64 = f64::NAN;
        let mut g_7080: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7081: Arr<f64> = <Arr<f64>>::u();
        let mut G_7082: R<S10> = <R<S10>>::u();
        let mut fn_7083: i64 = 0;
        let mut fv_7084: f64 = f64::NAN;
        let mut sf_7085: R<S16> = <R<S16>>::u();
        let mut i_2_9802: i64 = 0;
        let mut i_3_9803: i64 = 0;
        st_7071 = self.g_ST_6279.get();
        pg_7072 = self.st.cat(page_7066, self.st.num((tn_7067 as f64)));
        if (st_7071.pg_.get() != pg_7072) {
            if st_7071.pg_.get().some() {
                if (self.st.char_at(st_7071.pg_.get(), 0.0) != page_7066) {
                    st_7071.bow_.set(((if ((re_test("[RDHE]", &self.st.str(st_7071.pg_.get())) && re_test("[CP]", &self.st.str(page_7066))) && (tn_7067 == 0)) { 1 } else { 0 }) as f64));;
                }
                st_7071.age_.set(0.0);;
            }
            st_7071.pg_.set(pg_7072);;
        }
        {  let t0 = st_7071.age_.get(); let t1 = (t0 + dt_7069); st_7071.age_.set(t1);  };
        if (tn_7067 != 0) {
            st_7071.bow_.set(0.0);;
        }
        tp_7076 = self.f_PALN_983(pg_7072);
        Lg_7077 = { let t2 = st_7071.L_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7076), Ta::<f64>::from(&tp_7076)]); st_7071.L_.set(t3.clone()); t3 } } };
        f5_7078 = (1.0 - m::exp(((-dt_7069) * 0.5)));
        i_7073 = 0;;
        'l1: while (i_7073 < 24) {
            { let t4 = Lg_7077.get(0); let t5 = i_7073; let t6 = t4.get(t5); let t7 = (t6 + ((tp_7076.get(i_7073) - Lg_7077.at(0).get(i_7073)) * f5_7078)); t4.set(t5, t7);  };
            { let t8 = Lg_7077.get(1); let t9 = i_7073; let t10 = t8.get(t9); let t11 = (t10 + ((Lg_7077.at(0).get(i_7073) - Lg_7077.at(1).get(i_7073)) * f5_7078)); t8.set(t9, t11);  };
            i_7073 = i_7073 + 1;
        }
        g_7080 = Ta::<f64>::new(14.0);
        gr_7081 = self.g_GR_6296.dg(page_7066);
        i_2_9802 = 0;;
        'l2: while (i_2_9802 < 14) {
            { let t12 = i_2_9802; let t13 = self.f_es_979_0(self.g_GN_6388.get(i_2_9802), gr_7081.get(i_2_9802), (if (((i_2_9802 == 4) || (i_2_9802 == 5)) || (i_2_9802 == 11)) { 0.3 } else { 0.45 })); g_7080.set(t12, t13); };
            i_2_9802 = i_2_9802 + 1;
        }
        G_7082 = { let a_ = { let t14: Sym = page_7066; let t15: Sym = pg_7072; let t16: f64 = (tn_7067 as f64); let t17: Ta<f64> = g_7080.clone(); let t18: Arr<f64> = self.f_pc_982(0, &Lg_7077); let t19: Arr<f64> = self.f_pc_982(1, &Lg_7077); let t20: Arr<f64> = self.f_pc_982(2, &Lg_7077); let t21: Arr<f64> = self.f_pc_982(3, &Lg_7077); let t22: Arr<f64> = self.f_pc_982(4, &Lg_7077); let t23: Arr<f64> = self.f_pc_982(5, &Lg_7077); let t24: Arr<f64> = self.f_pc_982(7, &Lg_7077); let t25: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t26: f64 = self.st.code_at(page_7066, 0.0); let t27: f64 = 0.0; let t28: f64 = 0.0; let t29: f64 = 0.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: Arr<f64> = <Arr<f64>>::u(); let t38: Arr<f64> = <Arr<f64>>::u(); let t39: f64 = 1e-9; let t40: [f64; 2] = <[f64; 2]>::u(); let t41: f64 = 0.0; let t42: f64 = 0.0; let t43: Arr<f64> = <Arr<f64>>::u(); let t44: Arr<f64> = <Arr<f64>>::u(); let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: f64 = 0.0; let t48: f64 = 0.0; R::new(S10 { page_: Cell::new(t14), pg_: Cell::new(t15), tn_: Cell::new(t16), g_: JC::new(t17), s0_: JC::new(t18), s1_: JC::new(t19), hc_: JC::new(t20), fd_: JC::new(t21), tr_: JC::new(t22), lr_: JC::new(t23), bm_: JC::new(t24), mO_: JC::new(t25), pn_: Cell::new(t26), du_: Cell::new(t27), ni_: Cell::new(t28), warm_: Cell::new(t29), wm_: Cell::new(t30), fire_: Cell::new(t31), fire0_: Cell::new(t32), bow_: Cell::new(t33), pw_: Cell::new(t34), dsn_: Cell::new(t35), pool_: Cell::new(t36), fogc_: JC::new(t37), fogd_: JC::new(t38), fl_: Cell::new(t39), fx_: Cell::new(t40), tw_: Cell::new(t41), ox_: Cell::new(t42), skA_: JC::new(t43), skB_: JC::new(t44), mi_: Cell::new(t45), frost_: Cell::new(t46), ice_: Cell::new(t47), hl_: Cell::new(t48) }) }; self.g_G0_6280.set(a_.clone()); a_ };
        {  let t49 = self.f_es_979_1(Sym(136), (if (tn_7067 == 1) { 1 } else { 0 }), f64::NAN); G_7082.du_.set(t49); };
        {  let t50 = self.f_es_979_1(Sym(137), (if (tn_7067 == 2) { 1 } else { 0 }), f64::NAN); G_7082.ni_.set(t50); };
        {  let t51 = self.f_es_979_0(Sym(138), { let t52 = self.g_WARM_6385.dg(pg_7072); if tr(t52) { t52 } else { 0.01 } }, 0.7); G_7082.warm_.set(t51); };
        G_7082.wm_.set((G_7082.warm_.get() * (1.0 + (0.02 * m::sin((t_7070 * 1.9))))));;
        {  let t53 = self.f_es_979_0(Sym(139), (self.g_STO_6386.dg(page_7066) + (if (tn_7067 != 0) { 0.22 } else { 0.0 })), 0.5); G_7082.fire0_.set(t53); };
        {  let t54 = ((G_7082.fire0_.get() * (0.16 + (0.34 * self.f_clamp_2_0((((G_7082.du_.get() + G_7082.ni_.get()) + (g_7080.get(8) * 0.6)) + (g_7080.get(1) * 0.4)), 0, 1)))) * ((1.0 + (0.06 * m::sin((t_7070 * 2.3)))) + (0.04 * m::sin((t_7070 * 3.7))))); G_7082.fire_.set(t54); };
        {  let t55 = self.f_es_979_1(Sym(140), (if ((tr(st_7071.bow_.get()) && (st_7071.age_.get() > 5.0)) && (st_7071.age_.get() < 80.0)) { 1 } else { 0 }), 0.6); G_7082.bow_.set(t55); };
        {  let t56 = self.f_es_979_1(Sym(141), (if (page_7066 == Sym(82)) { 1 } else { 0 }), f64::NAN); G_7082.pw_.set(t56); };
        {  let t57 = self.f_es_979_1(Sym(142), (if (page_7066 == Sym(80)) { 1 } else { 0 }), 0.3); G_7082.dsn_.set(t57); };
        {  let t58 = self.f_es_979_0(Sym(143), (if (page_7066 == Sym(71)) { 1.0 } else { (if (page_7066 == Sym(80)) { 0.75 } else { 0.0 }) }), 0.3); G_7082.ice_.set(t58); };
        {  let t59 = self.f_es_979_0(Sym(144), (if (page_7066 == Sym(80)) { 1.0 } else { (if (page_7066 == Sym(71)) { 0.4 } else { 0.0 }) }), 0.3); G_7082.frost_.set(t59); };
        {  let t60 = self.f_es_979_1(Sym(145), (if (page_7066 == Sym(74)) { 1 } else { 0 }), 0.3); G_7082.hl_.set(t60); };
        {  let t61 = self.f_es_979_0(Sym(146), self.g_MIS_6387.dg(page_7066), 0.4); G_7082.mi_.set(t61); };
        {  let t62 = self.f_es_979_0(Sym(147), (if (page_7066 == Sym(70)) { 1.0 } else { (if (page_7066 == Sym(85)) { 0.72 } else { (if (page_7066 == Sym(84)) { 0.4 } else { (if (page_7066 == Sym(71)) { 0.35 } else { 0.0 }) }) }) }), 0.3); st_7071.wet_.set(t62); };
        {  let t63 = st_7071.sd_.get(); let t64 = (t63 + (dt_7069 * 0.24)); st_7071.sd_.set(t64);  };
        G_7082.pool_.set((54.0 + (34.0 * m::sin(st_7071.sd_.get()))));;
        {  let t65 = self.f_mix_4(&G_7082.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.4 - (0.25 * G_7082.ni_.get()))); G_7082.fogc_.set(t65); };
        {  let t66 = self.f_mix_4(&G_7082.s1_.get(), &G_7082.s0_.get(), 0.75); G_7082.fogd_.set(t66); };
        fn_7083 = i64f(m::floor((t_7070 / 7.2)));
        fv_7084 = (((t_7070 - ((fn_7083 as f64) * 7.2)) - 1.0) - (self.f_hsh_900_1(fn_7083) * 1.2));
        {  let t67 = ((self.f_es_979_0(Sym(148), (if (page_7066 == Sym(73)) { 1.0 } else { (if (page_7066 == Sym(85)) { 0.4 } else { 0.0 }) }), f64::NAN) * vg(&([1.0, 0.6, 0.85, 0.5, 0.95]), (fn_7083 % 5))) * m::max(self.f_pulse_913(fv_7084), (if (((fn_7083 % 5) == 1) || ((fn_7083 % 5) == 3)) { 0.0 } else { (0.7 * self.f_pulse_913(((fv_7084 - 0.8) - (((fn_7083 % 5) as f64) * 0.12)))) }))); G_7082.fl_.set(t67); };
        if first_7068 {
            st_7071.tw_.set(((if (page_7066 == Sym(73)) { 1 } else { 0 }) as f64));;
        }
        {  let t68 = self.f_clamp_2_0((st_7071.tw_.get() + (if (page_7066 == Sym(73)) { (dt_7069 / 9.0) } else { ((-dt_7069) / 7.0) })), 0, 1); st_7071.tw_.set(t68); };
        G_7082.tw_.set(st_7071.tw_.get());;
        sf_7085 = self.f_storm__920(&st_7071, (page_7066 == Sym(73)), dt_7069, t_7070);
        if (tr(sf_7085.on_.get()) && (page_7066 != Sym(85))) {
            G_7082.fl_.set(sf_7085.flash_.get());;
            G_7082.fx_.set([{ let t69 = sf_7085.fx_.get(); if tr(t69) { t69 } else { 50.0 } }, { let t70 = sf_7085.fy_.get(); if tr(t70) { t70 } else { 10.0 } }]);;
        } else {
            G_7082.fx_.set([50.0, 10.0]);;
        }
        w_7074 = g_7080.get(10);;
        {  let t71 = st_7071.dr_.get(); let t72 = (t71 + (dt_7069 * (1.0 + (w_7074 * 5.0)))); st_7071.dr_.set(t72);  };
        {  let t73 = st_7071.swp_.get(); let t74 = (t73 + (dt_7069 * (0.8 + (w_7074 * 1.5)))); st_7071.swp_.set(t74);  };
        {  let t75 = st_7071.wv_.get(); let t76 = (t75 + (dt_7069 * (0.75 + (w_7074 * 1.5)))); st_7071.wv_.set(t76);  };
        {  let t77 = st_7071.dp_.get(); let t78 = (t77 + (dt_7069 * (1.1 + (w_7074 * 3.4)))); st_7071.dp_.set(t78);  };
        st_7071.swy_.set(((((-w_7074) * 2.6) * ((0.75 + (0.45 * m::sin((st_7071.swp_.get() * 1.7)))) + (0.25 * m::sin((st_7071.swp_.get() * 3.1))))) + (m::sin(st_7071.swp_.get()) * 0.5)));;
        G_7082.ox_.set(((m::max(0.0, (w_7074 - 0.7)) * 2.4) * m::sin((st_7071.swp_.get() * 0.55))));;
        st_7071.lan_.set((m::sin((st_7071.swp_.get() * 1.15)) * (0.1 + (w_7074 * 0.4))));;
        i_3_9803 = 0;;
        'l3: while (i_3_9803 < 4) {
            st_7071.ch_.r().set(i_3_9803, (m::sin(((st_7071.swp_.get() * (1.3 + ((i_3_9803 as f64) * 0.17))) + ((i_3_9803 as f64) * 1.9))) * (0.7 + (w_7074 * 2.6))));;
            i_3_9803 = i_3_9803 + 1;
        }
        {  let t79 = self.f_mix_4(&G_7082.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.22); G_7082.skA_.set(t79); };
        {  let t80 = self.f_mix_4(&G_7082.s0_.get(), &Arr::of(vec![44.0, 52.0, 88.0]), 0.14); G_7082.skB_.set(t80); };
        return G_7082.clone();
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
        let mut x_2_8494: i64 = 0;
        let mut y_2_8495: i64 = 0;
        let mut w_2_8496: i64 = 0;
        let mut h_2_8497: i64 = 0;
        x_2_8494 = self.f_fl__615(x_4087);;
        y_2_8495 = self.f_fl__615(y_4088);;
        w_2_8496 = i64f(m::ceil(w_4089));;
        h_2_8497 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8494 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8494 as f64) });
        xb_4094 = (if (((x_2_8494 + w_2_8496) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8494 + w_2_8496) as f64) });
        ya_4095 = (if ((y_2_8495 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8495 as f64) });
        yb_4096 = (if (((y_2_8495 + h_2_8497) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8495 + h_2_8497) as f64) });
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

    fn f_sky_921(&self, G_6518: &R<S10>) {
        let mut y_6519: i64 = 0;
        let mut q_6520: f64 = f64::NAN;
        let mut c_6521: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9528: f64 = f64::NAN;
        y_6519 = 4;;
        'l1: while (y_6519 < 30) {
            q_6520 = self.f_clamp_2_0((((y_6519 - 4) as f64) / 20.0), 0, 1);;
            q_2_9528 = ((i64f(m::round(((q_6520 * (0.55 + (0.45 * q_6520))) * 18.0))) as f64) / 18.0);;
            c_6521 = self.f_mix_4(&G_6518.s0_.get(), &G_6518.s1_.get(), q_2_9528);;
            if (G_6518.fl_.get() > 0.01) {
                c_6521 = self.f_mix_4(&c_6521, &Arr::of(vec![244.0, 236.0, 255.0]), (G_6518.fl_.get() * 0.2));;
            }
            self.f_hl_618_0(9, y_6519, (96 - 9), &c_6521, f64::NAN);
            y_6519 = y_6519 + 1;
        }
    }

    fn f_gp_902_0(&self, x_6398: f64, y_6399: f64, w_6400: i64, h_6401: i64, c_6402: &Arr<f64>, a_6403: f64) {
        self.f_rect_617((i64f(m::round(x_6398)) as f64), (i64f(m::round(y_6399)) as f64), (w_6400 as f64), (h_6401 as f64), &c_6402, a_6403);
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_lite_904_0(&self, cx_6412: i64, cy_6413: f64, rx_6414: i64, ry_6415: i64, g_6416: f64, r1_6417: f64, g1_6418: f64, b1_6419: f64) {
        let mut ya_6420: f64 = f64::NAN;
        let mut yb_6421: f64 = f64::NAN;
        let mut xa_6422: f64 = f64::NAN;
        let mut xb_6423: f64 = f64::NAN;
        let mut x_6424: f64 = f64::NAN;
        let mut y_6425: f64 = f64::NAN;
        let mut d_6426: f64 = f64::NAN;
        let mut v_6427: f64 = f64::NAN;
        let mut i_6428: f64 = f64::NAN;
        let mut f_6429: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9503: f64 = f64::NAN;
        if (g_6416 < 0.02) {
            return;
        }
        ya_6420 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6413 - (ry_6415 as f64)))) as f64));
        yb_6421 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6413 + (ry_6415 as f64)))) as f64));
        xa_6422 = m::max(self.g_clip_6.x0_.get(), ((cx_6412 - rx_6414) as f64));
        xb_6423 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6412 + rx_6414) as f64));
        f_6429 = self.g_fb_5.clone();
        y_6425 = ya_6420;;
        'l1: while (y_6425 <= yb_6421) {
            v_6427 = ((y_6425 - cy_6413) / (ry_6415 as f64));;
            v_6427 = (v_6427 * v_6427);;
            x_6424 = xa_6422;; i_6428 = (((y_6425 * 128.0) + xa_6422) * 3.0);;
            'l2: while (x_6424 <= xb_6423) {
                'c2: {
                    d_6426 = ((x_6424 - (cx_6412 as f64)) / (rx_6414 as f64));;
                    d_2_9503 = ((1.0 - (d_6426 * d_6426)) - v_6427);;
                    if (d_2_9503 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9503 = (d_2_9503 * ((d_2_9503 * g_6416) * 255.0));;
                    f_6429.setf(i_6428, m::min(255.0, ((f_6429.getif(i_6428) as f64) + (d_2_9503 * r1_6417))));;
                    f_6429.setf((i_6428 + 1.0), m::min(255.0, ((f_6429.getif((i_6428 + 1.0)) as f64) + (d_2_9503 * g1_6418))));;
                    f_6429.setf((i_6428 + 2.0), m::min(255.0, ((f_6429.getif((i_6428 + 2.0)) as f64) + (d_2_9503 * b1_6419))));;
                }
                x_6424 = x_6424 + 1.0; i_6428 = (i_6428 + 3.0);;
            }
            y_6425 = y_6425 + 1.0;
        }
    }

    fn f_discAt_923(&self, x_6531: i64, y_6532: f64, c_6533: &Arr<f64>, a_6534: f64) {
        let mut i_6535: i64 = 0;
        let mut n_6536: i64 = 0;
        i_6535 = (-4);
        'l1: while (i_6535 <= 4) {
            n_6536 = i64f(m::round(m::sqrt(((18 - (i_6535 * i_6535)) as f64))));
            self.f_hl_618_0((x_6531 - n_6536), (i64f(m::round(y_6532)) + i_6535), ((n_6536 * 2) + 1), &c_6533, a_6534);
            i_6535 = i_6535 + 1;
        }
    }

    fn f_lite_904_1(&self, cx_6412: i64, cy_6413: f64, rx_6414: i64, ry_6415: i64, g_6416: f64, r1_6417: f64, g1_6418: f64, b1_6419: i64) {
        let mut ya_6420: f64 = f64::NAN;
        let mut yb_6421: f64 = f64::NAN;
        let mut xa_6422: f64 = f64::NAN;
        let mut xb_6423: f64 = f64::NAN;
        let mut x_6424: f64 = f64::NAN;
        let mut y_6425: f64 = f64::NAN;
        let mut d_6426: f64 = f64::NAN;
        let mut v_6427: f64 = f64::NAN;
        let mut i_6428: f64 = f64::NAN;
        let mut f_6429: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9503: f64 = f64::NAN;
        if (g_6416 < 0.02) {
            return;
        }
        ya_6420 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6413 - (ry_6415 as f64)))) as f64));
        yb_6421 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6413 + (ry_6415 as f64)))) as f64));
        xa_6422 = m::max(self.g_clip_6.x0_.get(), ((cx_6412 - rx_6414) as f64));
        xb_6423 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6412 + rx_6414) as f64));
        f_6429 = self.g_fb_5.clone();
        y_6425 = ya_6420;;
        'l1: while (y_6425 <= yb_6421) {
            v_6427 = ((y_6425 - cy_6413) / (ry_6415 as f64));;
            v_6427 = (v_6427 * v_6427);;
            x_6424 = xa_6422;; i_6428 = (((y_6425 * 128.0) + xa_6422) * 3.0);;
            'l2: while (x_6424 <= xb_6423) {
                'c2: {
                    d_6426 = ((x_6424 - (cx_6412 as f64)) / (rx_6414 as f64));;
                    d_2_9503 = ((1.0 - (d_6426 * d_6426)) - v_6427);;
                    if (d_2_9503 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9503 = (d_2_9503 * ((d_2_9503 * g_6416) * 255.0));;
                    f_6429.setf(i_6428, m::min(255.0, ((f_6429.getif(i_6428) as f64) + (d_2_9503 * r1_6417))));;
                    f_6429.setf((i_6428 + 1.0), m::min(255.0, ((f_6429.getif((i_6428 + 1.0)) as f64) + (d_2_9503 * g1_6418))));;
                    f_6429.setf((i_6428 + 2.0), m::min(255.0, ((f_6429.getif((i_6428 + 2.0)) as f64) + (d_2_9503 * (b1_6419 as f64)))));;
                }
                x_6424 = x_6424 + 1.0; i_6428 = (i_6428 + 3.0);;
            }
            y_6425 = y_6425 + 1.0;
        }
    }

    fn f_gp_902_1(&self, x_6398: i64, y_6399: f64, w_6400: i64, h_6401: i64, c_6402: &Arr<f64>, a_6403: f64) {
        self.f_rect_617((x_6398 as f64), (i64f(m::round(y_6399)) as f64), (w_6400 as f64), (h_6401 as f64), &c_6402, a_6403);
    }

    fn f_vl_619_0(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_lay_908(&self, m_6456: &R<S18>, x0_6457: f64, y0_6458: f64, L_6459: &Arr<Arr<f64>>, amt_6460: f64) {
        let mut x_6461: f64 = f64::NAN;
        let mut y_6462: f64 = f64::NAN;
        let mut c_6463: i64 = 0;
        let mut i_6464: f64 = f64::NAN;
        let mut f_6465: Ta<u8> = <Ta<u8>>::u();
        let mut th_6466: f64 = f64::NAN;
        let mut k_6467: f64 = f64::NAN;
        let mut x0_2_9515: i64 = 0;
        let mut y0_2_9516: i64 = 0;
        let mut c_2_9519: Arr<f64> = <Arr<f64>>::u();
        f_6465 = self.g_fb_5.clone();
        th_6466 = (if (amt_6460 >= 1.0) { 0.0 } else { ((1.0 - amt_6460) * 256.0) });
        if (amt_6460 < 0.02) {
            return;
        }
        x0_2_9515 = i64f(m::round(x0_6457));;
        y0_2_9516 = i64f(m::round(y0_6458));;
        y_6462 = m::max(0.0, (self.g_clip_6.y0_.get() - (y0_2_9516 as f64)));;
        'l1: while ((y_6462 < m_6456.h_.get()) && ((y_6462 + (y0_2_9516 as f64)) < self.g_clip_6.y1_.get())) {
            x_6461 = m::max(0.0, (self.g_clip_6.x0_.get() - (x0_2_9515 as f64)));;
            'l2: while ((x_6461 < m_6456.w_.get()) && ((x_6461 + (x0_2_9515 as f64)) < self.g_clip_6.x1_.get())) {
                'c2: {
                    k_6467 = ((y_6462 * m_6456.w_.get()) + x_6461);;
                    c_6463 = m_6456.a_.r().getif(k_6467);;
                    if (!(c_6463 != 0) || ((m_6456.d_.r().getif(k_6467) as f64) < th_6466)) {
                        break 'c2;
                    }
                    c_2_9519 = L_6459.get(c_6463);;
                    i_6464 = (((((y_6462 + (y0_2_9516 as f64)) * 128.0) + x_6461) + (x0_2_9515 as f64)) * 3.0);;
                    f_6465.setf(i_6464, c_2_9519.get(0));;
                    f_6465.setf((i_6464 + 1.0), c_2_9519.get(1));;
                    f_6465.setf((i_6464 + 2.0), c_2_9519.get(2));;
                }
                x_6461 = x_6461 + 1.0;
            }
            y_6462 = y_6462 + 1.0;
        }
    }

    fn f_cloud_926(&self, G_6564: &R<S10>, S_6565: &R<S17>, n_6566: i64, L_6567: &Arr<Arr<f64>>) {
        let mut z_6568: R<S29> = <R<S29>>::u();
        let mut c_6569: R<S14> = <R<S14>>::u();
        let mut on_6570: bool = false;
        let mut r_6571: f64 = f64::NAN;
        z_6568 = self.g_CLD_6304.get(n_6566);
        c_6569 = self.g_ST_6279.r().cl_.r().get(n_6566);
        on_6570 = (G_6564.page_.get() == z_6568._1_.get());
        if self.g_FIRST_6278.get() {
            c_6569.a_.set(((if on_6570 { 1 } else { 0 }) as f64));;
            c_6569.x_.set(z_6568._2_.get());;
        }
        if (on_6570 && (c_6569.a_.get() <= 0.0)) {
            c_6569.x_.set(z_6568._2_.get());;
        }
        {  let t0 = self.f_clamp_2_0((c_6569.a_.get() + (if on_6570 { (self.g_DT_6277.get() / 7.0) } else { ((-self.g_DT_6277.get()) / 6.0) })), 0, 1); c_6569.a_.set(t0); };
        if !tr(c_6569.a_.get()) {
            return;
        }
        {  let t1 = c_6569.x_.get(); let t2 = (t1 + (self.g_DT_6277.get() * z_6568._4_.get())); c_6569.x_.set(t2);  };
        r_6571 = (S_6565.dg(z_6568._0_.get())).w_.get();;
        if (c_6569.x_.get() > 96.0) {
            c_6569.x_.set((9.0 - r_6571));;
        }
        self.f_lay_908(&S_6565.dg(z_6568._0_.get()), c_6569.x_.get(), z_6568._3_.get(), &L_6567, c_6569.a_.get());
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
        let mut u_2_8402: f64 = f64::NAN;
        let mut u_4_8404: f64 = f64::NAN;
        let mut n_2_8406: i64 = 0;
        let mut n_3_8407: i64 = 0;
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
                n_2_8406 = 0;;
                'l3: while (n_2_8406 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8406), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8406) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8406) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8406) * hw_3877[2])));;
                    n_2_8406 = n_2_8406 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8402 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8402)) + (self.f_lum_601(&b_3886) * u_2_8402)));;
                    n_3_8407 = 0;;
                    'l4: while (n_3_8407 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8407) * (1.0 - u_2_8402)) + (b_3886.get(n_3_8407) * u_2_8402)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8407); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8407))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8407 = n_3_8407 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8404 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8404)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8404)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8404)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S27> = <R<S27>>::u();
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
        let mut q_2_8389: f64 = f64::NAN;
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
                    q_2_8389 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8389) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8389 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8389 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8389 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8389) * a_3862) + (H_3849.getf((q_2_8389 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8389 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8389 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8389) * a_3862) + (U_3850.getf((q_2_8389 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8389 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8389 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S27> = <R<S27>>::u();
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
        let mut m_3919: R<S27> = <R<S27>>::u();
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
        let mut lean_2_8425: f64 = f64::NAN;
        let mut run_2_8426: i64 = 0;
        let mut x_3_8428: i64 = 0;
        let mut k_3_8430: i64 = 0;
        let mut k_4_8431: f64 = f64::NAN;
        let mut k_5_8432: i64 = 0;
        let mut k_6_8433: i64 = 0;
        let mut k_7_8434: i64 = 0;
        let mut y0_3_8436: f64 = f64::NAN;
        let mut g_3_8438: f64 = f64::NAN;
        let mut n_3_8440: f64 = f64::NAN;
        let mut y_3_8443: f64 = f64::NAN;
        let mut y_4_8444: i64 = 0;
        let mut v_3_8446: f64 = f64::NAN;
        let mut v_4_8447: f64 = f64::NAN;
        let mut xx_2_8448: f64 = f64::NAN;
        let mut d_2_8449: i64 = 0;
        let mut i_3_8451: i64 = 0;
        let mut bn_3_8453: i64 = 0;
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
        x_3_8428 = best_3939;;
        k_3_8430 = (x_3_8428 - X_3915);;
        y0_3_8436 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8430) as f64));;
        g_3_8438 = self.f_gnd_603(&f_3914, x_3_8428);;
        f_3914.bx_.set((x_3_8428 as f64));;
        f_3914.by_.set(y0_3_8436);;
        n_3_8440 = (g_3_8438 - y0_3_8436);;
        lean_2_8425 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8446 = 0.0;;
        run_2_8426 = 0;;
        xx_3941 = (x_3_8428 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8443 = (y0_3_8436 - 3.0);;
        'l3: while (y_3_8443 < g_3_8438) {
            if ({ let o_ = run_2_8426; run_2_8426 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8428 as f64))) > (3.0 + (n_3_8440 * 0.2))) { (if (xx_3941 > (x_3_8428 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8431 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8446 = (((d_3928 as f64) * (if (k_4_8431 < 0.3) { 0.2 } else { (if (k_4_8431 < 0.65) { 0.5 } else { (if (k_4_8431 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8425);;
                run_2_8426 = (if ((v_3_8446 * v_3_8446) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8446), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8432 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8443, (if (y_3_8443 < y0_3_8436) { (0.35 + (0.2 * ((y_3_8443 - y0_3_8436) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8432 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8432 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8432) {
                    self.f_put_606(bn_3932, y_3_8443, (if (y_3_8443 < y0_3_8436) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8432 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8443, v_3_8446]);
            y_3_8443 = y_3_8443 + 1.0;
        }
        bn_3_8453 = (if (n_3_8440 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8451 = 0;;
        'l5: while (i_3_8451 < bn_3_8453) {
            'c5: {
                k_6_8433 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8451 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8453 as f64))) * n_3_8440))));;
                if (k_6_8433 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8433)[0];;
                by_3934 = S_3937.at(k_6_8433)[1];;
                d_2_8449 = (if ((i_3_8451 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8449 = (-d_2_8449);;
                }
                len_3935 = m::min(((g_3_8438 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8440)))) as f64));;
                v_4_8447 = ((d_2_8449 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8448 = (bx_3933 + (d_2_8449 as f64));;
                y_4_8444 = 1;;
                'l6: while ((y_4_8444 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8448)), (by_3934 + (y_4_8444 as f64)), (0.72 - ((0.5 * (y_4_8444 as f64)) / len_3935)), &f_3914);
                    k_7_8434 = i64f(m::round(xx_2_8448));;
                    xx_2_8448 = (xx_2_8448 + (v_4_8447 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8448)) - k_7_8434)).abs() > 1) && ((y_4_8444 as f64) < len_3935)) {
                        self.f_put_606((k_7_8434 + d_2_8449), (by_3934 + (y_4_8444 as f64)), (0.66 - ((0.5 * (y_4_8444 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8444 = y_4_8444 + 1;
                }
            }
            i_3_8451 = i_3_8451 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7123: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7123 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7123; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7123) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7123 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7123 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7123 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7123 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8461: f64 = f64::NAN;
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
                    q_2_8461 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8461)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8461)), (hb_3965 + ((246.0 - hb_3965) * q_2_8461)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S27> = <R<S27>>::u();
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
        let mut E_4005: R<S28> = <R<S28>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8463: f64 = f64::NAN;
        let mut R_2_8464: f64 = f64::NAN;
        let mut x_3_8467: f64 = f64::NAN;
        let mut x_4_8468: f64 = f64::NAN;
        let mut v_3_8470: f64 = f64::NAN;
        let mut v_4_8471: f64 = f64::NAN;
        let mut v_5_8472: f64 = f64::NAN;
        let mut v_6_8473: f64 = f64::NAN;
        let mut v_7_8474: f64 = f64::NAN;
        let mut v_8_8475: f64 = f64::NAN;
        let mut y_3_8477: f64 = f64::NAN;
        let mut y_4_8478: f64 = f64::NAN;
        let mut E_2_8480: R<S28> = <R<S28>>::u();
        let mut q_2_8481: f64 = f64::NAN;
        let mut p_3_8483: f64 = f64::NAN;
        let mut j_3_8486: f64 = f64::NAN;
        let mut i_3_8490: f64 = f64::NAN;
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
            R_2_8464 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8470 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8464);;
                if (v_3_8470 > 0.0) {
                    v_3_8470 = (v_3_8470 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8470) * v_3_8470)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8477 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8477 < h_3985) && ((y_3_8477 + Y_3987) < f_3974.y1_.get())) && ((y_3_8477 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8477 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8467 = xa_4000;;
            'l4: while (x_3_8467 < xb_4001) {
                'c4: {
                    e_2_8463 = 0.0;;
                    if ((x_3_8467 < 0.0) || (x_3_8467 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8467 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8467 < 0.0) { (((y_3_8477 * L_4006) - 1.0) - x_3_8467) } else { (((y_3_8477 * M_4007) + x_3_8467) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8463 = E_4005.m_.r().getf((if (x_3_8467 < 0.0) { (-1.0 - x_3_8467) } else { (x_3_8467 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8477 * w_3984) + x_3_8467);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8467 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8467));;
                            } else {
                                if (x_3_8467 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8467 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8477 + Y_3987) * bw_3976) + x_3_8467) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8471 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8463 != 0.0) {
                        v_4_8471 = (v_4_8471 + ((E_4005.v_.r().getf(q_3997) - v_4_8471) * e_2_8463));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8467 + 50.0)) * m_3982.gy_.r().getf(y_3_8477));;
                        v_4_8471 = (v_4_8471 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8471))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8472 = ((((i64f(m::floor(((v_4_8471 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8472 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8472 = 7.99;;
                        }
                        k_3996 = (v_5_8472 - ((i32f(v_5_8472) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8472) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8471) | i32i(0));;
                        v_4_8471 = (v_4_8471 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8471 } else { (if (v_4_8471 > 0.68) { ((v_4_8471 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8473 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8473 = (v_6_8473 + ((hz_4010.get(0) - v_6_8473) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8473 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8474 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8474 = (v_7_8474 + ((hz_4010.get(1) - v_7_8474) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8474 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8475 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8475 = (v_8_8475 + ((hz_4010.get(2) - v_8_8475) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8475 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8467 = x_3_8467 + 1.0;
            }
            y_3_8477 = y_3_8477 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8478 = f_3974.y0_.get();;
            'l5: while (y_4_8478 < Y_3987) {
                x_4_8468 = f_3974.x0_.get();;
                'l6: while (x_4_8468 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8483 = (x_4_8468 - (X_3986 as f64));;
                        if ((p_3_8483 < (-L_4006)) || (p_3_8483 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8483 < 0.0) || (p_3_8483 >= w_3984)) {
                            E_2_8480 = m_3982.en_.r().get((if (p_3_8483 < 0.0) { 0 } else { 1 }));;
                            q_2_8481 = (if (p_3_8483 < 0.0) { (-1.0 - p_3_8483) } else { (p_3_8483 - w_3984) });;
                            if ((E_2_8480.k_.r().getf(q_2_8481) * m_3982.a_.r().get(E_2_8480.p_.r().getif(q_2_8481))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8483) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8486 = (((y_4_8478 * bw_3976) + x_4_8468) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8486 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8490 = (((Y_3987 * bw_3976) + x_4_8468) * 3.0);;
                        buf_3975.setif(j_3_8486, buf_3975.getif(i_3_8490));;
                        buf_3975.setif((j_3_8486 + 1.0), buf_3975.getif((i_3_8490 + 1.0)));;
                        buf_3975.setif((j_3_8486 + 2.0), buf_3975.getif((i_3_8490 + 2.0)));;
                    }
                    x_4_8468 = x_4_8468 + 1.0;
                }
                y_4_8478 = y_4_8478 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_lidOf_924(&self, G_6537: &R<S10>) {
        let mut g_6538: Ta<f64> = <Ta<f64>>::u();
        let mut S_6539: R<S18> = <R<S18>>::u();
        let mut c0_6540: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6541: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6542: i64 = 0;
        let mut x_6543: i64 = 0;
        let mut y_6544: i64 = 0;
        let mut u_6545: i64 = 0;
        let mut q_6546: f64 = f64::NAN;
        let mut n_6547: i64 = 0;
        let mut tl_6548: i64 = 0;
        let mut a_6549: i64 = 0;
        let mut f_6550: Ta<u8> = <Ta<u8>>::u();
        let mut i_2_9535: i64 = 0;
        let mut a_2_9539: Arr<f64> = <Arr<f64>>::u();
        g_6538 = G_6537.g_.get();
        S_6539 = self.g_MS_6297.r().d[9].get();
        c0_6540 = self.f_mix_4(&G_6537.s0_.get(), &Arr::of(vec![16.0, 24.0, 32.0]), 0.2);
        sc_6541 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        q_6546 = ((-(1.0 - g_6538.get(8))) * 28.0);
        n_6547 = i64f(m::floor((self.g_ST_6279.r().dr_.get() * 0.8)));
        f_6550 = self.g_fb_5.clone();
        i_6542 = 1;;
        'l1: while (i_6542 < 5) {
            { let t0 = i_6542; let t1 = self.f_mix_4(&self.f_mix_4(&c0_6540, &G_6537.s1_.get(), vg(&([0.0, 0.05, 0.16, 0.3, 0.46]), i_6542)), &Arr::of(vec![232.0, 224.0, 255.0]), (G_6537.fl_.get() * 0.4)); sc_6541.set(t0, t1); };
            i_6542 = i_6542 + 1;
        }
        x_6543 = 9;;
        'l2: while (x_6543 < 96) {
            u_6545 = ((x_6543 + n_6547) % 160);;
            tl_6548 = i64f(m::round(((q_6546 + 1.0) + (((x_6543 - 60) as f64) * 0.05))));;
            if (tl_6548 > 0) {
                self.f_vl_619_0(x_6543, 4, tl_6548, &sc_6541.get(2), f64::NAN);
            }
            y_6544 = 0;;
            'l3: while (y_6544 < 24) {
                a_6549 = S_6539.a_.r().geti(((y_6544 * 160) + u_6545));;
                if (((a_6549 != 0) && ((y_6544 + tl_6548) >= 0)) && (((y_6544 + 4) + tl_6548) < 27)) {
                    i_2_9535 = (((((y_6544 + 4) + tl_6548) * 128) + x_6543) * 3);;
                    a_2_9539 = sc_6541.get(a_6549);;
                    f_6550.set(i_2_9535, a_2_9539.get(0));;
                    f_6550.set((i_2_9535 + 1), a_2_9539.get(1));;
                    f_6550.set((i_2_9535 + 2), a_2_9539.get(2));;
                }
                y_6544 = y_6544 + 1;
            }
            x_6543 = x_6543 + 1;
        }
    }

    fn f_hyp_901_0(&self, a_6396: i64, b_6397: i64) -> f64 {
        return m::sqrt((((a_6396 * a_6396) + (b_6397 * b_6397)) as f64));
    }

    fn f_px_616_0(&self, x_4082: i64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615((x_4082 as f64));;
        y_2_8493 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_heavens_925(&self, G_6551: &R<S10>) {
        let mut g_6552: Ta<f64> = <Ta<f64>>::u();
        let mut x_6553: f64 = f64::NAN;
        let mut y_6554: f64 = f64::NAN;
        let mut i_6555: i64 = 0;
        let mut q_6556: f64 = f64::NAN;
        let mut S_6557: R<S17> = <R<S17>>::u();
        let mut a_6558: f64 = f64::NAN;
        let mut clr_6559: f64 = f64::NAN;
        let mut w_6560: Arr<f64> = <Arr<f64>>::u();
        let mut m_6561: Arr<f64> = <Arr<f64>>::u();
        let mut d_6562: Arr<f64> = <Arr<f64>>::u();
        let mut L_6563: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_9542: i64 = 0;
        let mut i_4_9543: i64 = 0;
        let mut i_5_9544: f64 = f64::NAN;
        let mut x_3_9546: i64 = 0;
        let mut x_4_9547: i64 = 0;
        let mut y_3_9549: f64 = f64::NAN;
        let mut y_4_9550: f64 = f64::NAN;
        let mut y_5_9551: i64 = 0;
        let mut q_3_9553: f64 = f64::NAN;
        let mut q_4_9554: f64 = f64::NAN;
        let mut q_5_9555: f64 = f64::NAN;
        let mut a_2_9556: f64 = f64::NAN;
        g_6552 = G_6551.g_.get();
        S_6557 = self.f_masses_914();
        clr_6559 = (G_6551.ni_.get() * self.f_clamp_2_0(((g_6552.get(0) * 1.6) - 0.5), 0, 1));
        if (clr_6559 > 0.02) {
            i_6555 = 0;;
            'l1: while (i_6555 < 30) {
                x_6553 = (10.0 + (self.f_hsh_900_0(((i_6555 as f64) * 3.1)) * 84.0));;
                y_6554 = (5.0 + (self.f_hsh_900_0(((i_6555 as f64) * 7.7)) * 15.0));;
                q_6556 = self.f_hsh_900_0(((i_6555 as f64) * 1.9));;
                self.f_gp_902_0(x_6553, y_6554, 1, 1, &(if (q_6556 > 0.6) { Arr::of(vec![255.0, 244.0, 208.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), (clr_6559 * (0.45 + (q_6556 * 0.5))));
                i_6555 = i_6555 + 1;
            }
        }
        a_6558 = self.f_clamp_2_0((g_6552.get(0) * 1.6), 0, 1);;
        if (((a_6558 > 0.02) && (G_6551.du_.get() > 0.03)) && (G_6551.ni_.get() < 0.9)) {
            y_3_9549 = (20.0 + ((1.0 - G_6551.du_.get()) * self.f_lerp_3_1((-22), 16, self.f_clamp_2_0((G_6551.ni_.get() * 4.0), 0, 1))));;
            a_6558 = (a_6558 * self.g_ST_6279.r().dfa_.get());;
            q_3_9553 = (G_6551.du_.get() * a_6558);;
            self.f_lite_904_0(29, y_3_9549, 46, 16, (q_3_9553 * 0.24), (G_6551.s1_.r().get(0) / 255.0), (G_6551.s1_.r().get(1) / 290.0), (G_6551.s1_.r().get(2) / 330.0));
            self.f_discAt_923(29, y_3_9549, &self.f_mix_4(&G_6551.bm_.get(), &Arr::of(vec![255.0, 254.0, 240.0]), 0.85), ((a_6558 * self.f_clamp_2_0((G_6551.du_.get() * 3.0), 0, 1)) * self.f_clamp_2_0((1.0 - (g_6552.get(9) * 1.6)), 0, 1)));
        }
        a_2_9556 = ((self.f_clamp_2_0(((g_6552.get(0) * 3.0) - 0.3), 0, 1) * (1.0 - g_6552.get(9))) * self.g_ST_6279.r().dfa_.get());;
        if ((a_2_9556 > 0.02) && (G_6551.ni_.get() > 0.5)) {
            y_4_9550 = (12.0 + ((1.0 - G_6551.ni_.get()) * 34.0));;
            self.f_lite_904_1(61, y_4_9550, 20, 13, ((a_2_9556 * 0.4) * ((G_6551.ni_.get() * 2.0) - 1.0)), 0.6, 0.75, 1);
            self.f_discAt_923(61, y_4_9550, &Arr::of(vec![255.0, 248.0, 228.0]), a_2_9556);
            self.f_gp_902_1((61 - 2), (y_4_9550 - 2.0), 2, 2, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9556);
            self.f_gp_902_1((61 + 1), (y_4_9550 + 1.0), 2, 1, &Arr::of(vec![220.0, 216.0, 220.0]), a_2_9556);
        }
        if (g_6552.get(7) > 0.03) {
            i_3_9542 = 0;;
            'l2: while (i_3_9542 < 4) {
                x_3_9546 = 9;;
                'l3: while (x_3_9546 < 96) {
                    q_4_9554 = (m::sin((((((x_3_9546 as f64) + (self.g_ST_6279.r().dr_.get() * 0.8)) * 0.041) + ((i_3_9542 as f64) * 2.1)) + G_6551.pn_.get())) + (0.45 * m::sin(((((x_3_9546 as f64) + (self.g_ST_6279.r().dr_.get() * 0.5)) * 0.09) - ((i_3_9542 as f64) * 1.7)))));;
                    if (q_4_9554 > 0.0) {
                        self.f_vl_619_0(x_3_9546, i64f(m::round(((6.0 + ((i_3_9542 as f64) * 4.4)) + (m::sin((((x_3_9546 as f64) * 0.05) + (i_3_9542 as f64))) * 0.8)))), (if (q_4_9554 > 0.8) { 2 } else { 1 }), &(if ((i_3_9542 % 2) != 0) { G_6551.skA_.get() } else { G_6551.skB_.get() }), ((g_6552.get(7) * 0.6) * m::min(1.0, (q_4_9554 * 2.2))));
                    }
                    x_3_9546 = x_3_9546 + 1;
                }
                i_3_9542 = i_3_9542 + 1;
            }
        }
        w_6560 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&G_6551.s1_.get(), &Arr::of(vec![255.0, 244.0, 224.0]), 0.35), G_6551.du_.get()), &self.f_mix_4(&G_6551.s1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.35), G_6551.ni_.get());
        m_6561 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![224.0, 236.0, 250.0]), &self.f_mix_4(&self.f_mix_4(&G_6551.s0_.get(), &G_6551.s1_.get(), 0.7), &Arr::of(vec![255.0, 156.0, 120.0]), 0.3), G_6551.du_.get()), &self.f_mix_4(&G_6551.s0_.get(), &G_6551.s1_.get(), 0.85), G_6551.ni_.get());
        d_6562 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![180.0, 202.0, 232.0]), &self.f_mix_4(&self.f_mix_4(&G_6551.s0_.get(), &G_6551.s1_.get(), 0.4), &Arr::of(vec![200.0, 112.0, 136.0]), 0.3), G_6551.du_.get()), &self.f_mix_4(&G_6551.s0_.get(), &G_6551.s1_.get(), 0.55), G_6551.ni_.get());
        L_6563 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), w_6560.clone(), m_6561.clone(), d_6562.clone(), d_6562.clone()]);
        i_4_9543 = 0;;
        'l4: while (i_4_9543 < self.g_CLD_6304.len()) {
            self.f_cloud_926(&G_6551, &S_6557, i_4_9543, &L_6563);
            i_4_9543 = i_4_9543 + 1;
        }
        if tr(self.g_ST_6279.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6279.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.f_clamp_2_0(((1.0 - G_6551.du_.get()) - G_6551.ni_.get()), 0, 1), G_6551.du_.get(), G_6551.ni_.get()], &Arr::<Arr<f64>>::of(vec![G_6551.s0_.get(), G_6551.s1_.get()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6552.get(8) > 0.03) {
            self.f_lidOf_924(&G_6551);
        }
        q_5_9555 = G_6551.bow_.get();;
        if (q_5_9555 > 0.02) {
            y_5_9551 = 4;;
            'l5: while (y_5_9551 < 27) {
                x_4_9547 = 9;;
                'l6: while (x_4_9547 < 74) {
                    i_5_9544 = (self.f_hyp_901_0((x_4_9547 - 36), (y_5_9551 - 34)) - 21.0);;
                    if (((i_5_9544 >= 0.0) && (i_5_9544 < 6.0)) && ((y_5_9551 as f64) < self.g_HF_6308.get(x_4_9547))) {
                        self.f_px_616_0(x_4_9547, y_5_9551, (Arr::<[f64; 3]>::of(vec![[168.0, 120.0, 240.0], [88.0, 160.0, 248.0], [96.0, 216.0, 144.0], [255.0, 240.0, 128.0], [255.0, 176.0, 88.0], [255.0, 112.0, 112.0]])).get((i32f(i_5_9544) | i32i(0))), (q_5_9555 * 0.55));
                    }
                    x_4_9547 = x_4_9547 + 1;
                }
                y_5_9551 = y_5_9551 + 1;
            }
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_O_919(&self, h_6503: [f64; 3], d_6504: f64, n_6505: f64) -> Arr<f64> {
        let mut z_6506: Sym = Sym(0);
        let mut m_6507: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6508: Arr<f64> = <Arr<f64>>::u();
        let mut i_6509: i64 = 0;
        let mut r_6510: Arr<f64> = <Arr<f64>>::u();
        let mut k_6511: f64 = f64::NAN;
        let mut l_6512: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9527: [f64; 3] = <[f64; 3]>::u();
        z_6506 = self.st.cat(self.st.cat(self.st.hex(&h_6503), self.st.num(d_6504)), self.st.num({ let t0 = n_6505; if tr(t0) { t0 } else { 4.0 } }));
        m_6507 = self.g_G0_6280.r().mO_.get();
        v_6508 = m_6507.get((z_6506.0 as f64));
        if v_6508.clone().some() {
            return v_6508.clone();
        }
        v_2_9527 = self.f_C_1_0(h_6503);;
        l_6512 = (if (n_6505 == 3.0) { self.g_G0_6280.r().fd_.get() } else { self.g_G0_6280.r().tr_.get() });;
        r_6510 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        k_6511 = self.f_clamp_2_2(({ let t1 = d_6504; if tr(t1) { t1 } else { 0.0 } } * (0.08 + (self.g_G0_6280.r().g_.r().get(6) * (if (n_6505 == 3.0) { 2.1 } else { 1.3 })))), 0, 0.96);;
        i_6509 = 0;;
        'l1: while (i_6509 < 3) {
            r_6510.set(i_6509, m::min(255.0, (((((vg(&v_2_9527, i_6509) * l_6512.get(i_6509)) / 200.0) + (self.g_G0_6280.r().fl_.get() * 24.0)) * (1.0 - k_6511)) + (self.g_G0_6280.r().s1_.r().get(i_6509) * k_6511))));;
            i_6509 = i_6509 + 1;
        }
        return { let t2 = z_6506; let t3 = r_6510.clone(); m_6507.set((t2.0 as f64), t3.clone()); t3 };
    }

    fn f_vl_619_1(&self, x_4109: i64, y_4110: f64, h_4111: f64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), y_4110, 1.0, h_4111, &c_4112, a_4113);
    }

    fn f_px_616_1(&self, x_4082: i64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615((x_4082 as f64));;
        y_2_8493 = self.f_fl__615(y_4083);;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_hills_928(&self, G_6586: &R<S10>) {
        let mut g_6587: Ta<f64> = <Ta<f64>>::u();
        let mut x_6588: i64 = 0;
        let mut sn_6589: f64 = f64::NAN;
        let mut k_6590: f64 = f64::NAN;
        let mut c1_6591: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6592: Arr<f64> = <Arr<f64>>::u();
        let mut li_6593: Arr<f64> = <Arr<f64>>::u();
        let mut l2_6594: Arr<f64> = <Arr<f64>>::u();
        g_6587 = G_6586.g_.get();
        sn_6589 = self.f_clamp_2_0(((g_6587.get(4) * 1.5) - 0.2), 0, 1);
        k_6590 = m::min(0.97, (g_6587.get(6) * 1.1));
        c1_6591 = self.f_mix_4(&G_6586.hc_.get(), &G_6586.s1_.get(), (k_6590 * 0.9));
        c2_6592 = self.f_mix_4(&self.f_mix_4(&G_6586.hc_.get(), &self.f_O_919([76.0, 160.0, 136.0], 0.3, f64::NAN), 0.32), &G_6586.s1_.get(), (k_6590 * 0.8));
        li_6593 = self.f_mix_4(&c1_6591, &G_6586.bm_.get(), (0.35 * g_6587.get(0)));
        l2_6594 = self.f_mix_4(&c2_6592, &G_6586.bm_.get(), (0.22 * g_6587.get(0)));
        if (sn_6589 > 0.0) {
            c1_6591 = self.f_mix_4(&c1_6591, &Arr::of(vec![232.0, 240.0, 255.0]), ((sn_6589 * 0.4) * (1.0 - (G_6586.ni_.get() * 0.6))));;
            c2_6592 = self.f_mix_4(&c2_6592, &Arr::of(vec![240.0, 244.0, 255.0]), ((sn_6589 * 0.35) * (1.0 - (G_6586.ni_.get() * 0.6))));;
            li_6593 = self.f_mix_4(&li_6593, &Arr::of(vec![255.0, 255.0, 255.0]), ((sn_6589 * 0.5) * (1.0 - (G_6586.ni_.get() * 0.6))));;
        }
        x_6588 = 9;;
        'l1: while (x_6588 < 96) {
            self.f_vl_619_1(x_6588, self.g_HF_6308.get(x_6588), (30.0 - self.g_HF_6308.get(x_6588)), &c1_6591, f64::NAN);
            self.f_px_616_1(x_6588, self.g_HF_6308.get(x_6588), &li_6593, f64::NAN);
            self.f_vl_619_1(x_6588, self.g_HN_6309.get(x_6588), (30.0 - self.g_HN_6309.get(x_6588)), &c2_6592, f64::NAN);
            self.f_px_616_1(x_6588, self.g_HN_6309.get(x_6588), &l2_6594, f64::NAN);
            x_6588 = x_6588 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_px_616_2(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615((x_4082 as f64));;
        y_2_8493 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_banks_922(&self, G_6522: &R<S10>, y0_6523: i64, n_6524: i64, sp_6525: i64) {
        let mut a_6526: f64 = f64::NAN;
        let mut i_6527: i64 = 0;
        let mut x_6528: i64 = 0;
        let mut q_6529: f64 = f64::NAN;
        let mut y_6530: i64 = 0;
        a_6526 = G_6522.g_.r().get(6);
        if (a_6526 < 0.2) {
            return;
        }
        i_6527 = 0;;
        'l1: while (i_6527 < n_6524) {
            x_6528 = 9;;
            'l2: while (x_6528 < 96) {
                q_6529 = (m::sin(((((x_6528 as f64) + ((self.g_TT_6276.get() * (sp_6525 as f64)) * (1.0 + ((i_6527 as f64) * 0.3)))) * 0.05) + ((i_6527 as f64) * 2.4))) + (0.5 * m::sin(((((x_6528 as f64) - (self.g_TT_6276.get() * (sp_6525 as f64))) * 0.113) + (i_6527 as f64)))));;
                y_6530 = i64f(m::round((((y0_6523 + (i_6527 * 3)) as f64) + (m::sin((((x_6528 as f64) * 0.04) + ((i_6527 * 2) as f64))) * 1.0))));;
                if (q_6529 > (-0.3)) {
                    self.f_vl_619_0(x_6528, y_6530, (if (q_6529 > 0.5) { 3 } else { 2 }), &G_6522.fogc_.get(), self.f_clamp_2_3((((a_6526 - 0.2) * (q_6529 + 0.3)) * 0.9), 0.0, 0.9));
                    self.f_px_616_2(x_6528, (y_6530 + (if (q_6529 > 0.5) { 3 } else { 2 })), &G_6522.fogd_.get(), self.f_clamp_2_2((((a_6526 - 0.2) * (q_6529 + 0.3)) * 0.6), 0, 0.5));
                }
                x_6528 = x_6528 + 1;
            }
            i_6527 = i_6527 + 1;
        }
    }

    fn f_woods_929(&self, G_6595: &R<S10>, l_6596: i64) {
        let l_g_LWV_6315 = self.g_LWV_6315.sl();
        let mut g_6597: Ta<f64> = <Ta<f64>>::u();
        let mut B_6598: R<S19> = <R<S19>>::u();
        let mut f_6599: Ta<u8> = <Ta<u8>>::u();
        let mut x_6600: i64 = 0;
        let mut y_6601: i64 = 0;
        let mut k_6602: i64 = 0;
        let mut a_6603: i64 = 0;
        let mut c_6604: Arr<f64> = <Arr<f64>>::u();
        let mut i_6605: i64 = 0;
        let mut y0_6606: f64 = f64::NAN;
        let mut h_6607: f64 = f64::NAN;
        let mut dp_6608: f64 = f64::NAN;
        let mut cs_6609: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut L_6610: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wh_6611: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6612: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6613: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6614: f64 = f64::NAN;
        let mut sl_6615: f64 = f64::NAN;
        let mut w_6616: f64 = f64::NAN;
        let mut q_6617: f64 = f64::NAN;
        let mut sh_6618: i64 = 0;
        let mut ys_6619: f64 = f64::NAN;
        let mut wv_6620: f64 = f64::NAN;
        let mut lt_6621: f64 = f64::NAN;
        let mut fg_6622: f64 = f64::NAN;
        let mut pd_6623: f64 = f64::NAN;
        let mut r0_6624: f64 = f64::NAN;
        let mut r1_6625: f64 = f64::NAN;
        let mut r2_6626: f64 = f64::NAN;
        let mut ph_6627: f64 = f64::NAN;
        let mut ox_6628: i64 = 0;
        let mut p_6629: f64 = f64::NAN;
        let mut c1_6630: Arr<f64> = <Arr<f64>>::u();
        let mut e_6631: f64 = f64::NAN;
        let mut wt_6632: Arr<f64> = <Arr<f64>>::u();
        let mut bk_6633: Arr<f64> = <Arr<f64>>::u();
        let mut gs_6634: Arr<f64> = <Arr<f64>>::u();
        let mut fy_6635: f64 = f64::NAN;
        let mut fk_6636: f64 = f64::NAN;
        let mut am_6637: f64 = f64::NAN;
        let mut rx_6638: i64 = 0;
        let mut u0_6639: f64 = f64::NAN;
        let mut u1_6640: f64 = f64::NAN;
        let mut u2_6641: f64 = f64::NAN;
        let mut i_2_9587: i64 = 0;
        let mut i_3_9588: f64 = f64::NAN;
        let mut x_2_9589: i64 = 0;
        let mut q_3_9591: f64 = f64::NAN;
        let mut q_4_9592: f64 = f64::NAN;
        let mut a_2_9599: f64 = f64::NAN;
        g_6597 = G_6595.g_.get();
        B_6598 = self.g_FOR_6310.r().get(l_6596);
        f_6599 = self.g_fb_5.clone();
        y0_6606 = vg(&self.g_FY_6311, l_6596);
        h_6607 = vg(&self.g_FH_6312, l_6596);
        dp_6608 = vg(&([0.62, 0.3, 0.08]), l_6596);
        cs_6609 = self.g_CSL_6320.get(l_6596);
        L_6610 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        wh_6611 = self.f_O_919([255.0, 255.0, 255.0], (dp_6608 * 0.6), f64::NAN);
        w2_6612 = self.f_mix_4(&wh_6611, &self.f_mix_4(&G_6595.s0_.get(), &G_6595.s1_.get(), 0.5), 0.2);
        w3_6613 = self.f_mix_4(&wh_6611, &self.f_mix_4(&G_6595.s0_.get(), &G_6595.s1_.get(), 0.3), 0.46);
        sn_6614 = g_6597.get(4);
        sl_6615 = g_6597.get(5);
        w_6616 = g_6597.get(10);
        lt_6621 = (self.f_clamp_2_0((G_6595.du_.get() + (G_6595.ni_.get() * 0.55)), 0, 1) * g_6597.get(0));
        fg_6622 = g_6597.get(6);
        pd_6623 = (G_6595.pw_.get() * (0.32 - (0.1 * G_6595.ni_.get())));
        r0_6624 = G_6595.s1_.r().get(0);
        r1_6625 = G_6595.s1_.r().get(1);
        r2_6626 = G_6595.s1_.r().get(2);
        ph_6627 = ((self.g_ST_6279.r().wv_.get() * (1.0 - ((l_6596 as f64) * 0.12))) - ((l_6596 as f64) * 1.3));
        ox_6628 = i64f(m::round((G_6595.ox_.get() * (l_6596 as f64))));
        fy_6635 = vg(&([0.16, 0.05, (-0.12)]), l_6596);
        fk_6636 = vg(&([0.05, 0.075, 0.1]), l_6596);
        am_6637 = ((0.16 + (0.62 * w_6616)) * (1.0 - (0.5 * fg_6622)));
        rx_6638 = 70;
        i_6605 = 0;;
        'l1: while (i_6605 < 4) {
            let _ = L_6610.clone().push(self.f_mix_4(&self.f_O_919(cs_6609.get(i_6605), dp_6608, f64::NAN), &G_6595.bm_.get(), (if (i_6605 == 0) { ((lt_6621 * 0.6) + (g_6597.get(0) * 0.08)) } else { (if (i_6605 == 1) { (lt_6621 * 0.26) } else { 0.0 }) })));
            i_6605 = i_6605 + 1;
        }
        if (G_6595.fl_.get() > 0.01) {
            {  let t0 = self.f_mix_4(&L_6610.get(1), &Arr::of(vec![248.0, 240.0, 255.0]), (G_6595.fl_.get() * 0.4)); L_6610.set(1, t0); };
        }
        wt_6632 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&G_6595.s0_.get(), &G_6595.s1_.get(), 0.6), &Arr::of(vec![88.0, 180.0, 228.0]), (((0.3 * (1.0 - G_6595.ni_.get())) * (1.0 - G_6595.du_.get())) * (1.0 - fg_6622))), &G_6595.bm_.get(), 0.08);;
        bk_6633 = self.f_mix_4(&L_6610.get(2), &self.f_O_919([240.0, 220.0, 184.0], dp_6608, f64::NAN), 0.5);;
        gs_6634 = self.f_mix_4(&wt_6632, &self.f_mix_4(&G_6595.bm_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.55);;
        if (sn_6614 > 0.3) {
            bk_6633 = self.f_mix_4(&bk_6633, &wh_6611, sn_6614);;
        }
        x_6600 = 0;;
        'l2: while (x_6600 < (128 + 20)) {
            q_6617 = (m::sin((ph_6627 - ((x_6600 as f64) * 0.075))) + (0.4 * m::sin(((ph_6627 * 0.63) + ((x_6600 as f64) * 0.041)))));;
            l_g_LWV_6315.set(x_6600, (if (q_6617 > 0.3) { (m::min(1.0, ((q_6617 - 0.3) * 1.5)) * am_6637) } else { 0.0 }));;
            x_6600 = x_6600 + 1;
        }
        x_2_9589 = 9;;
        'l3: while (x_2_9589 < 96) {
            wv_6620 = m::sin((((ph_6627 * 1.15) - ((x_2_9589 as f64) * 0.09)) + ((l_6596 * 2) as f64)));;
            sh_6618 = (if (l_6596 != 0) { i64f(m::round((wv_6620 * ((w_6616 * 1.7) * (if (l_6596 == 2) { 1.0 } else { 0.7 }))))) } else { 0 });;
            ys_6619 = (y0_6606 + ((if (((l_6596 != 0) && (w_6616 > 0.5)) && (wv_6620 > 0.6)) { 1 } else { 0 }) as f64));;
            k_6602 = self.f_clamp_2_1(((x_2_9589 + sh_6618) - ox_6628), 0, (128 - 1));;
            e_6631 = (if (pd_6623 > 0.02) { (1.0 - (pd_6623 * self.f_clamp_2_0(((m::abs((((x_2_9589 as f64) - G_6595.pool_.get()) - (((2 - l_6596) * 6) as f64))) - 13.0) / 6.0), 0, 1))) } else { 1.0 });;
            y_6601 = 0;;
            'l4: while (((y_6601 as f64) < h_6607) && (((y_6601 as f64) + ys_6619) < 50.0)) {
                'c4: {
                    a_6603 = B_6598.a_.r().geti(((y_6601 * 128) + k_6602));;
                    if !(a_6603 != 0) {
                        break 'c4;
                    }
                    i_2_9587 = B_6598.d_.r().geti(((y_6601 * 128) + k_6602));;
                    if (a_6603 > 7) {
                        if (a_6603 == 8) {
                            c_6604 = (if (g_6597.get(11) > 0.55) { wt_6632.clone() } else { bk_6633.clone() });;
                        } else {
                            c_6604 = wt_6632.clone();;
                            q_3_9591 = m::sin((((((y_6601 as f64) * 2.3) + ((x_2_9589 as f64) * 0.9)) + (self.g_TT_6276.get() * 1.6)) + (m::sin((((x_2_9589 as f64) * 0.7) - self.g_TT_6276.get())) * 1.3)));;
                            if (q_3_9591 > (if ((x_2_9589 - rx_6638).abs() < 4) { 0.1 } else { 0.75 })) {
                                c_6604 = gs_6634.clone();;
                            }
                            if ((sn_6614 > 0.8) && (((y_6601 + (i32i(x_2_9589) >> (2 & 31))) % 5) < 2)) {
                                c_6604 = w2_6612.clone();;
                            }
                        }
                        p_6629 = 0.0;;
                    } else {
                        c_6604 = L_6610.get(a_6603);;
                        p_6629 = l_g_LWV_6315.get((x_2_9589 + (i32i(y_6601) >> (1 & 31))));;
                        if ((sn_6614 > 0.05) && (((i_2_9587 as f64) + (self.f_hsh_900_0((((k_6602 as f64) * 0.7) + ((y_6601 as f64) * 2.3))) * 2.6)) < (sn_6614 * (if (l_6596 != 0) { 4.8 } else { 5.4 })))) {
                            c_6604 = (if ((i_2_9587 > 2) || (a_6603 == 4)) { w3_6613.clone() } else { (if (a_6603 > 1) { w2_6612.clone() } else { wh_6611.clone() }) });;
                            p_6629 = (p_6629 * 0.2);;
                        } else {
                            if (((sl_6615 > 0.05) && (i_2_9587 < 2)) && (self.f_hsh_900_0((((k_6602 as f64) * 1.7) + (y_6601 as f64))) < (sl_6615 * 0.6))) {
                                c_6604 = w2_6612.clone();;
                                p_6629 = 0.0;;
                            }
                        }
                    }
                    i_3_9588 = (((((y_6601 as f64) + ys_6619) * 128.0) + (x_2_9589 as f64)) * 3.0);;
                    c1_6630 = (if tr(p_6629) { L_6610.get((if (a_6603 > 1) { (a_6603 - 1) } else { 1 })) } else { c_6604.clone() });;
                    q_4_9592 = (if (a_6603 == 1) { (p_6629 * 26.0) } else { 0.0 });;
                    u0_6639 = (((c_6604.get(0) + ((c1_6630.get(0) - c_6604.get(0)) * p_6629)) + q_4_9592) * e_6631);
                    u1_6640 = (((c_6604.get(1) + ((c1_6630.get(1) - c_6604.get(1)) * p_6629)) + q_4_9592) * e_6631);
                    u2_6641 = (((c_6604.get(2) + ((c1_6630.get(2) - c_6604.get(2)) * p_6629)) + q_4_9592) * e_6631);
                    if (fg_6622 > 0.03) {
                        a_2_9599 = self.f_clamp_2_2(((fg_6622 * ((fy_6635 + ((y_6601 as f64) * fk_6636)) + (0.14 * m::sin(((((x_2_9589 as f64) * 0.08) + (self.g_TT_6276.get() * 0.25)) + ((l_6596 * 2) as f64)))))) * 1.25), 0, 0.97);;
                        f_6599.setf(i_3_9588, ((u0_6639 * (1.0 - a_2_9599)) + (r0_6624 * a_2_9599)));;
                        f_6599.setf((i_3_9588 + 1.0), ((u1_6640 * (1.0 - a_2_9599)) + (r1_6625 * a_2_9599)));;
                        f_6599.setf((i_3_9588 + 2.0), ((u2_6641 * (1.0 - a_2_9599)) + (r2_6626 * a_2_9599)));;
                    } else {
                        f_6599.setf(i_3_9588, (if (u0_6639 > 255.0) { 255.0 } else { u0_6639 }));;
                        f_6599.setf((i_3_9588 + 1.0), (if (u1_6640 > 255.0) { 255.0 } else { u1_6640 }));;
                        f_6599.setf((i_3_9588 + 2.0), (if (u2_6641 > 255.0) { 255.0 } else { u2_6641 }));;
                    }
                }
                y_6601 = y_6601 + 1;
            }
            x_2_9589 = x_2_9589 + 1;
        }
    }

    fn f_lite_904_2(&self, cx_6412: i64, cy_6413: i64, rx_6414: i64, ry_6415: i64, g_6416: f64, r1_6417: i64, g1_6418: f64, b1_6419: f64) {
        let mut ya_6420: f64 = f64::NAN;
        let mut yb_6421: f64 = f64::NAN;
        let mut xa_6422: f64 = f64::NAN;
        let mut xb_6423: f64 = f64::NAN;
        let mut x_6424: f64 = f64::NAN;
        let mut y_6425: f64 = f64::NAN;
        let mut d_6426: f64 = f64::NAN;
        let mut v_6427: f64 = f64::NAN;
        let mut i_6428: f64 = f64::NAN;
        let mut f_6429: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9503: f64 = f64::NAN;
        if (g_6416 < 0.02) {
            return;
        }
        ya_6420 = m::max(self.g_clip_6.y0_.get(), ((cy_6413 - ry_6415) as f64));
        yb_6421 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6413 + ry_6415) as f64));
        xa_6422 = m::max(self.g_clip_6.x0_.get(), ((cx_6412 - rx_6414) as f64));
        xb_6423 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6412 + rx_6414) as f64));
        f_6429 = self.g_fb_5.clone();
        y_6425 = ya_6420;;
        'l1: while (y_6425 <= yb_6421) {
            v_6427 = ((y_6425 - (cy_6413 as f64)) / (ry_6415 as f64));;
            v_6427 = (v_6427 * v_6427);;
            x_6424 = xa_6422;; i_6428 = (((y_6425 * 128.0) + xa_6422) * 3.0);;
            'l2: while (x_6424 <= xb_6423) {
                'c2: {
                    d_6426 = ((x_6424 - (cx_6412 as f64)) / (rx_6414 as f64));;
                    d_2_9503 = ((1.0 - (d_6426 * d_6426)) - v_6427);;
                    if (d_2_9503 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9503 = (d_2_9503 * ((d_2_9503 * g_6416) * 255.0));;
                    f_6429.setf(i_6428, m::min(255.0, ((f_6429.getif(i_6428) as f64) + (d_2_9503 * (r1_6417 as f64)))));;
                    f_6429.setf((i_6428 + 1.0), m::min(255.0, ((f_6429.getif((i_6428 + 1.0)) as f64) + (d_2_9503 * g1_6418))));;
                    f_6429.setf((i_6428 + 2.0), m::min(255.0, ((f_6429.getif((i_6428 + 2.0)) as f64) + (d_2_9503 * b1_6419))));;
                }
                x_6424 = x_6424 + 1.0; i_6428 = (i_6428 + 3.0);;
            }
            y_6425 = y_6425 + 1.0;
        }
    }

    fn f_boat_931(&self, G_6654: &R<S10>) {
        let mut b_6655: R<S15> = <R<S15>>::u();
        let mut y_6656: f64 = f64::NAN;
        let mut u_6657: i64 = 0;
        let mut x_6658: f64 = f64::NAN;
        let mut c_6659: Arr<f64> = <Arr<f64>>::u();
        let mut s_6660: i64 = 0;
        let mut ok_6661: bool = false;
        let mut y_2_9613: i64 = 0;
        let mut x_2_9614: i64 = 0;
        b_6655 = self.g_ST_6279.r().bt_.get();
        ok_6661 = re_test("[CPWOH]", &self.st.str(G_6654.page_.get()));
        if ((b_6655.p_.get() < 0.0) && ok_6661) {
            {  let t0 = b_6655.w_.get(); let t1 = (t0 + self.g_DT_6277.get()); b_6655.w_.set(t1);  };
            if (b_6655.w_.get() > 5.0) {
                b_6655.p_.set(0.0);;
                b_6655.w_.set(1e-9);;
            }
        }
        if (b_6655.p_.get() < 0.0) {
            return;
        }
        {  let t2 = b_6655.p_.get(); let t3 = (t2 + (self.g_DT_6277.get() / ((if ok_6661 { 26 } else { 9 }) as f64))); b_6655.p_.set(t3);  };
        if (b_6655.p_.get() >= 1.0) {
            b_6655.p_.set(-1.0);;
            return;
        }
        y_6656 = (2.0 + (b_6655.p_.get() * 13.0));;
        u_6657 = 17.min(i64f(m::floor(y_6656)));;
        x_6658 = (self.f_lerp_3_0(self.g_RVX_6313.get(u_6657), self.g_RVX_6313.get((u_6657 + 1)), (y_6656 - (u_6657 as f64))) + 0.5);;
        y_6656 = (y_6656 + self.g_FY_6311[0]);;
        s_6660 = (if (b_6655.p_.get() > 0.55) { 2 } else { (if (b_6655.p_.get() > 0.22) { 1 } else { 0 }) });;
        c_6659 = self.f_O_919([255.0, 255.0, 255.0], 0.2, f64::NAN);;
        x_2_9614 = i64f(m::round(x_6658));;
        y_2_9613 = i64f(m::round(y_6656));;
        self.f_hl_618_0((x_2_9614 - s_6660), y_2_9613, (2 + s_6660), &self.f_O_919([216.0, 104.0, 88.0], 0.25, f64::NAN), f64::NAN);
        self.f_vl_619_0(x_2_9614, ((y_2_9613 - 2) - s_6660), (2 + s_6660), &c_6659, f64::NAN);
        if (s_6660 != 0) {
            self.f_vl_619_0((x_2_9614 - 1), ((y_2_9613 - 1) - s_6660), (1 + s_6660), &c_6659, f64::NAN);
        }
        if (s_6660 > 1) {
            self.f_vl_619_0((x_2_9614 - 2), (y_2_9613 - 2), 2, &c_6659, f64::NAN);
        }
        if (G_6654.warm_.get() > 0.25) {
            self.f_lite_904_2((x_2_9614 + 1), y_2_9613, 6, 3, G_6654.warm_.get(), 1, 0.7, 0.3);
            self.f_px_616_0((x_2_9614 + 1), (y_2_9613 - 1), [255.0, 232.0, 160.0], f64::NAN);
        }
    }

    fn f_mist_930(&self, G_6642: &R<S10>, l_6643: i64) {
        let mut g_6644: Ta<f64> = <Ta<f64>>::u();
        let mut a_6645: f64 = f64::NAN;
        let mut i_6646: i64 = 0;
        let mut j_6647: i64 = 0;
        let mut m_6648: [f64; 3] = <[f64; 3]>::u();
        let mut q_6649: f64 = f64::NAN;
        let mut x_6650: f64 = f64::NAN;
        let mut y_6651: f64 = f64::NAN;
        let mut w_6652: i64 = 0;
        let mut c_6653: Arr<f64> = <Arr<f64>>::u();
        g_6644 = G_6642.g_.get();
        a_6645 = G_6642.mi_.get();
        c_6653 = G_6642.fogc_.get();
        if (a_6645 < 0.03) {
            return;
        }
        i_6646 = 0;;
        'l1: while (i_6646 < 5) {
            'c1: {
                if ((if (i_6646 > 2) { 0 } else { 1 }) != l_6643) {
                    break 'c1;
                }
                m_6648 = self.g_MI_6322.get(i_6646);;
                q_6649 = ((self.g_TT_6276.get() * 0.045) + m_6648[2]);;
                q_6649 = (q_6649 - (i64f(m::floor(q_6649)) as f64));;
                j_6647 = 0;;
                'l2: while (j_6647 < 6) {
                    w_6652 = i64f(m::round(((7.0 - (((j_6647 - 2).abs() as f64) * 1.6)) * (0.6 + q_6649))));;
                    x_6650 = (((m_6648[0] - ((w_6652 as f64) / 2.0)) + (m::sin(((((j_6647 as f64) * 2.1) + (i_6646 as f64)) + (self.g_TT_6276.get() * 0.2))) * 2.4)) - ((q_6649 * 8.0) * (0.3 + g_6644.get(10))));;
                    y_6651 = ((m_6648[1] - (q_6649 * 13.0)) - (j_6647 as f64));;
                    self.f_gp_902_0(x_6650, y_6651, w_6652, 1, &c_6653, ((a_6645 * m::sin((q_6649 * 3.141592653589793))) * (0.75 - ((j_6647 as f64) * 0.1))));
                    j_6647 = j_6647 + 1;
                }
            }
            i_6646 = i_6646 + 1;
        }
    }

    fn f_farHouse_933(&self, G_6673: &R<S10>) {
        let mut g_6674: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6675: f64 = f64::NAN;
        let mut d_6676: f64 = f64::NAN;
        let mut wl_6677: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6678: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6679: Arr<f64> = <Arr<f64>>::u();
        let mut tr_6680: Arr<f64> = <Arr<f64>>::u();
        let mut on_6681: f64 = f64::NAN;
        let mut L_6682: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wh_6683: Arr<f64> = <Arr<f64>>::u();
        g_6674 = G_6673.g_.get();
        sn_6675 = self.f_clamp_2_0(((g_6674.get(4) * 1.4) - 0.2), 0, 1);
        d_6676 = 0.42;
        wl_6677 = self.f_O_919([252.0, 220.0, 184.0], d_6676, f64::NAN);
        ws_6678 = self.f_O_919([200.0, 152.0, 144.0], d_6676, f64::NAN);
        rf_6679 = self.f_mix_4(&self.f_O_919([72.0, 160.0, 180.0], d_6676, f64::NAN), &self.f_O_919([255.0, 255.0, 255.0], d_6676, f64::NAN), sn_6675);
        tr_6680 = self.f_O_919([140.0, 104.0, 128.0], d_6676, f64::NAN);
        on_6681 = self.f_clamp_2_0((G_6673.warm_.get() * 2.4), 0, 1);
        L_6682 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&self.f_O_919([164.0, 220.0, 152.0], d_6676, f64::NAN), &G_6673.bm_.get(), ((G_6673.du_.get() * 0.4) * g_6674.get(0))), self.f_O_919([116.0, 188.0, 148.0], d_6676, f64::NAN), self.f_O_919([84.0, 156.0, 144.0], d_6676, f64::NAN), self.f_O_919([144.0, 208.0, 152.0], d_6676, f64::NAN)]);
        wh_6683 = self.f_O_919([255.0, 255.0, 255.0], d_6676, f64::NAN);
        if (sn_6675 > 0.0) {
            {  let t0 = self.f_mix_4(&L_6682.get(1), &wh_6683, sn_6675); L_6682.set(1, t0); };
            {  let t1 = self.f_mix_4(&L_6682.get(4), &wh_6683, (sn_6675 * 0.7)); L_6682.set(4, t1); };
        }
        self.f_lay_908(&self.g_MS_6297.r().d[8].get(), (8.0 + (self.g_ST_6279.r().swy_.get() * 0.3)), 20.0, &L_6682, 1.0);
        self.f_rect_617(17.0, 29.0, 2.0, 10.0, &tr_6680, f64::NAN);
        self.f_rect_617(14.0, 25.0, 7.0, 4.0, &wl_6677, f64::NAN);
        self.f_rect_617(14.0, 25.0, 2.0, 4.0, &ws_6678, f64::NAN);
        self.f_hl_618_0(13, 24, 9, &rf_6679, f64::NAN);
        self.f_hl_618_0(14, 23, 7, &rf_6679, f64::NAN);
        self.f_hl_618_0(16, 22, 3, &rf_6679, f64::NAN);
        self.f_hl_618_0(12, 29, 11, &tr_6680, f64::NAN);
        self.f_rect_617(17.0, 26.0, 2.0, 2.0, &self.f_mix_4(&self.f_O_919([92.0, 124.0, 156.0], d_6676, f64::NAN), &Arr::of(vec![255.0, 220.0, 128.0]), on_6681), f64::NAN);
        if (on_6681 > 0.05) {
            self.f_lite_904_2(18, 27, 9, 6, (on_6681 * (0.3 + (g_6674.get(6) * 0.35))), 1, 0.7, 0.32);
        }
    }

    fn f_rope_934(&self, x0_6684: i64, y0_6685: i64, x1_6686: i64, y1_6687: i64, sag_6688: f64, c_6689: &Arr<f64>, a_6690: f64) {
        let mut x_6691: i64 = 0;
        let mut u_6692: f64 = f64::NAN;
        x_6691 = x0_6684;;
        'l1: while (x_6691 <= x1_6686) {
            u_6692 = (((x_6691 - x0_6684) as f64) / ((x1_6686 - x0_6684) as f64));;
            self.f_px_616_2(x_6691, i64f(m::round((self.f_lerp_3_1(y0_6685, y1_6687, u_6692) + (((sag_6688 * 4.0) * u_6692) * (1.0 - u_6692))))), &c_6689, a_6690);
            x_6691 = x_6691 + 1;
        }
    }

    fn f_farBridge_935(&self, G_6693: &R<S10>) {
        let mut w_6694: f64 = f64::NAN;
        let mut s_6695: f64 = f64::NAN;
        let mut c_6696: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6697: Arr<f64> = <Arr<f64>>::u();
        let mut x_6698: i64 = 0;
        let mut u_6699: f64 = f64::NAN;
        let mut y_6700: f64 = f64::NAN;
        w_6694 = G_6693.g_.r().get(10);
        s_6695 = (4.0 + (m::sin((self.g_ST_6279.r().swp_.get() * 1.1)) * (0.3 + (w_6694 * 0.9))));
        c_6696 = self.f_O_919([180.0, 132.0, 132.0], 0.36, f64::NAN);
        c1_6697 = self.f_mix_4(&self.f_O_919([240.0, 204.0, 164.0], 0.36, f64::NAN), &self.f_O_919([255.0, 255.0, 255.0], 0.3, f64::NAN), self.f_clamp_2_0(((G_6693.g_.r().get(4) * 1.4) - 0.2), 0, 1));
        self.f_rope_934(22, 29, 45, 30, s_6695, &c_6696, f64::NAN);
        self.f_rope_934(22, 28, 45, 29, s_6695, &c1_6697, f64::NAN);
        self.f_rope_934(22, 26, 45, 27, (s_6695 * 0.9), &c_6696, 0.8);
        x_6698 = 25;;
        'l1: while (x_6698 < 45) {
            u_6699 = (((x_6698 - 22) as f64) / 23.0);;
            y_6700 = ((4.0 * u_6699) * (1.0 - u_6699));;
            self.f_vl_619_0(x_6698, i64f(m::round(((26.0 + u_6699) + ((y_6700 * s_6695) * 0.9)))), 3, &c_6696, 0.7);
            x_6698 = (x_6698 + 4);;
        }
    }

    fn f_lb_903_0(&self, x0_6404: i64, y0_6405: i64, x1_6406: i64, y1_6407: i64, c_6408: &Arr<f64>, wd_6409: i64) {
        let mut n_6410: i64 = 0;
        let mut z_6411: i64 = 0;
        n_6410 = 1.max(((x1_6406 - x0_6404).abs()).max((y1_6407 - y0_6405).abs()));
        z_6411 = 0;
        'l1: while (z_6411 <= n_6410) {
            self.f_rect_617((i64f(m::round(((x0_6404 as f64) + ((((x1_6406 - x0_6404) * z_6411) as f64) / (n_6410 as f64))))) as f64), (i64f(m::round(((y0_6405 as f64) + ((((y1_6407 - y0_6405) * z_6411) as f64) / (n_6410 as f64))))) as f64), (wd_6409 as f64), (wd_6409 as f64), &c_6408, f64::NAN);
            z_6411 = z_6411 + 1;
        }
    }

    fn f_gp_902_2(&self, x_6398: f64, y_6399: f64, w_6400: f64, h_6401: f64, c_6402: &Arr<f64>, a_6403: f64) {
        self.f_rect_617((i64f(m::round(x_6398)) as f64), (i64f(m::round(y_6399)) as f64), w_6400, h_6401, &c_6402, a_6403);
    }

    fn f_smoke_932(&self, G_6662: &R<S10>, x_6663: i64, y_6664: i64, n_6665: i64, s_6666: f64, a_6667: f64) {
        let mut i_6668: i64 = 0;
        let mut w_6669: f64 = f64::NAN;
        let mut c_6670: Arr<f64> = <Arr<f64>>::u();
        let mut u_6671: f64 = f64::NAN;
        let mut r_6672: f64 = f64::NAN;
        w_6669 = G_6662.g_.r().get(10);
        c_6670 = self.f_mix_4(&self.f_mix_4(&G_6662.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), &G_6662.hc_.get(), (0.22 + (0.2 * G_6662.ni_.get())));
        i_6668 = 0;;
        'l1: while (i_6668 < n_6665) {
            u_6671 = (((i_6668 as f64) + ((self.g_TT_6276.get() * 1.1) % 1.0)) / (n_6665 as f64));;
            r_6672 = (s_6666 * (1.0 + (u_6671 * 2.6)));;
            self.f_gp_902_2(((((x_6663 as f64) - ((u_6671 * (n_6665 as f64)) * (0.5 + (w_6669 * 1.9)))) + ((m::sin(((self.g_TT_6276.get() * 0.8) - ((i_6668 as f64) * 0.8))) * 0.8) * u_6671)) - (r_6672 / 2.0)), ((y_6664 as f64) - ((u_6671 * (n_6665 as f64)) * m::max(0.12, (1.0 - (w_6669 * 0.75))))), r_6672, m::max(1.0, (r_6672 * 0.55)), &c_6670, ((a_6667 * m::min(1.0, ((1.0 - u_6671) * 1.3))) * 0.8));
            i_6668 = i_6668 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4104: f64, y_4105: i64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_hl_618_2(&self, x_4104: f64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_house_936(&self, G_6701: &R<S10>) {
        let mut g_6702: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6703: f64 = f64::NAN;
        let mut d_6704: f64 = f64::NAN;
        let mut wh_6705: Arr<f64> = <Arr<f64>>::u();
        let mut L_6706: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut on_6707: f64 = f64::NAN;
        let mut wl_6708: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6709: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6710: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6711: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6712: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6713: Arr<f64> = <Arr<f64>>::u();
        let mut rl_6714: Arr<f64> = <Arr<f64>>::u();
        let mut wi_6715: Arr<f64> = <Arr<f64>>::u();
        let mut i_6716: i64 = 0;
        let mut w_6717: f64 = f64::NAN;
        g_6702 = G_6701.g_.get();
        sn_6703 = self.f_clamp_2_0(((g_6702.get(4) * 1.4) - 0.2), 0, 1);
        d_6704 = 0.14;
        wh_6705 = self.f_O_919([255.0, 255.0, 255.0], d_6704, f64::NAN);
        L_6706 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&self.f_O_919([176.0, 224.0, 144.0], d_6704, f64::NAN), &G_6701.bm_.get(), (0.1 + ((G_6701.du_.get() * 0.4) * g_6702.get(0)))), self.f_O_919([124.0, 196.0, 140.0], d_6704, f64::NAN), self.f_O_919([84.0, 164.0, 136.0], d_6704, f64::NAN), self.f_O_919([152.0, 212.0, 140.0], d_6704, f64::NAN)]);
        on_6707 = self.f_clamp_2_0((((G_6701.warm_.get() * 2.2) + ((g_6702.get(1) + g_6702.get(5)) * 0.3)) + (g_6702.get(8) * 0.5)), 0, 1);
        wl_6708 = self.f_mix_4(&self.f_O_919([252.0, 224.0, 184.0], d_6704, f64::NAN), &G_6701.bm_.get(), (G_6701.du_.get() * 0.2));
        ws_6709 = self.f_O_919([216.0, 160.0, 144.0], d_6704, f64::NAN);
        wd_6710 = self.f_O_919([184.0, 124.0, 120.0], d_6704, f64::NAN);
        dk_6711 = self.f_O_919([140.0, 92.0, 112.0], d_6704, f64::NAN);
        rf_6712 = self.f_mix_4(&self.f_O_919([236.0, 108.0, 92.0], d_6704, f64::NAN), &wh_6705, sn_6703);
        rd_6713 = self.f_mix_4(&self.f_O_919([192.0, 76.0, 88.0], d_6704, f64::NAN), &wh_6705, (sn_6703 * 0.75));
        rl_6714 = self.f_mix_4(&self.f_O_919([255.0, 156.0, 128.0], d_6704, f64::NAN), &wh_6705, sn_6703);
        wi_6715 = self.f_mix_4(&self.f_O_919([108.0, 148.0, 180.0], d_6704, f64::NAN), &Arr::of(vec![255.0, 224.0, 140.0]), on_6707);
        w_6717 = self.g_ST_6279.r().swy_.get();
        if (sn_6703 > 0.0) {
            {  let t0 = self.f_mix_4(&L_6706.get(1), &wh_6705, sn_6703); L_6706.set(1, t0); };
            {  let t1 = self.f_mix_4(&L_6706.get(4), &wh_6705, (sn_6703 * 0.7)); L_6706.set(4, t1); };
            {  let t2 = self.f_mix_4(&L_6706.get(2), &wh_6705, (sn_6703 * 0.25)); L_6706.set(2, t2); };
        }
        self.f_lay_908(&self.g_MS_6297.r().d[5].get(), (36.0 + (w_6717 * 0.5)), 12.0, &L_6706, 1.0);
        self.f_rect_617(50.0, 32.0, 4.0, 14.0, &dk_6711, f64::NAN);
        self.f_vl_619_0(53, 32, 14, &wd_6710, f64::NAN);
        self.f_lb_903_0(47, 32, 50, 36, &dk_6711, 1);
        self.f_lb_903_0(57, 32, 54, 36, &dk_6711, 1);
        self.f_rect_617(56.0, 15.0, 2.0, 5.0, &ws_6709, f64::NAN);
        self.f_smoke_932(&G_6701, 57, 14, 11, 1.4, (0.8 * (1.0 - (0.5 * g_6702.get(8)))));
        i_6716 = 0;;
        'l1: while (i_6716 < 6) {
            self.f_hl_618_1((51.0 - ((i_6716 as f64) * 1.4)), (17 + i_6716), (3.0 + ((i_6716 as f64) * 2.8)), &(if (i_6716 < 2) { rl_6714.clone() } else { rf_6712.clone() }), f64::NAN);
            if (i_6716 > 1) {
                self.f_hl_618_2((51.0 - ((i_6716 as f64) * 1.4)), (17 + i_6716), (1 + i_6716), &rd_6713, f64::NAN);
            }
            i_6716 = i_6716 + 1;
        }
        self.f_hl_618_0(43, 23, 18, &rd_6713, f64::NAN);
        self.f_rect_617(45.0, 24.0, 14.0, 7.0, &wl_6708, f64::NAN);
        self.f_rect_617(45.0, 24.0, 4.0, 7.0, &ws_6709, f64::NAN);
        self.f_hl_618_0(45, 24, 14, &ws_6709, f64::NAN);
        self.f_rect_617(46.0, 26.0, 2.0, 3.0, &wi_6715, f64::NAN);
        self.f_rect_617(51.0, 26.0, 3.0, 3.0, &wi_6715, f64::NAN);
        self.f_rect_617(56.0, 26.0, 2.0, 5.0, &wd_6710, f64::NAN);
        self.f_hl_618_0(42, 31, 20, &(if (sn_6703 > 0.5) { wh_6705.clone() } else { self.f_mix_4(&wd_6710, &G_6701.bm_.get(), 0.3) }), f64::NAN);
        self.f_hl_618_0(42, 32, 20, &dk_6711, f64::NAN);
        self.f_hl_618_0(42, 28, 4, &wd_6710, f64::NAN);
        self.f_vl_619_0(42, 28, 3, &wd_6710, f64::NAN);
        self.f_vl_619_0(61, 27, 4, &wd_6710, f64::NAN);
        if (on_6707 > 0.05) {
            self.f_lite_904_2(52, 27, 13, 8, (on_6707 * (0.34 + (g_6702.get(6) * 0.2))), 1, 0.7, 0.32);
            self.f_lite_904_2(47, 34, 8, 3, (on_6707 * 0.12), 1, 0.7, 0.3);
        }
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_bpt_937(&self, u_6718: f64, q_6719: f64) -> [f64; 4] {
        return [(self.f_lerp_3_2(79, 61.5, u_6718) + ((q_6719 * m::sin((u_6718 * 3.141592653589793))) * 1.5)), (self.f_lerp_3_2(48, 31.4, u_6718) + ((8.0 * u_6718) * (1.0 - u_6718))), self.f_lerp_3_1(13, 3, m::pow(u_6718, 0.7)), self.f_lerp_3_2(9, 3.6, u_6718)];
    }

    fn f_gp_902_3(&self, x_6398: f64, y_6399: i64, w_6400: f64, h_6401: i64, c_6402: &Arr<f64>, a_6403: f64) {
        self.f_rect_617((i64f(m::round(x_6398)) as f64), (y_6399 as f64), w_6400, (h_6401 as f64), &c_6402, a_6403);
    }

    fn f_px_616_3(&self, x_4082: f64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615(x_4082);;
        y_2_8493 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_lb_903_1(&self, x0_6404: f64, y0_6405: f64, x1_6406: f64, y1_6407: f64, c_6408: &Arr<f64>, wd_6409: i64) {
        let mut n_6410: i64 = 0;
        let mut z_6411: i64 = 0;
        n_6410 = 1.max(i64f(m::round(m::max(m::abs((x1_6406 - x0_6404)), m::abs((y1_6407 - y0_6405))))));
        z_6411 = 0;
        'l1: while (z_6411 <= n_6410) {
            self.f_rect_617((i64f(m::round((x0_6404 + (((x1_6406 - x0_6404) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (i64f(m::round((y0_6405 + (((y1_6407 - y0_6405) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (wd_6409 as f64), (wd_6409 as f64), &c_6408, f64::NAN);
            z_6411 = z_6411 + 1;
        }
    }

    fn f_gp_902_4(&self, x_6398: f64, y_6399: f64, w_6400: i64, h_6401: f64, c_6402: &Arr<f64>, a_6403: f64) {
        self.f_rect_617((i64f(m::round(x_6398)) as f64), (i64f(m::round(y_6399)) as f64), (w_6400 as f64), h_6401, &c_6402, a_6403);
    }

    fn f_lite_904_3(&self, cx_6412: f64, cy_6413: f64, rx_6414: f64, ry_6415: f64, g_6416: f64, r1_6417: i64, g1_6418: f64, b1_6419: f64) {
        let mut ya_6420: f64 = f64::NAN;
        let mut yb_6421: f64 = f64::NAN;
        let mut xa_6422: f64 = f64::NAN;
        let mut xb_6423: f64 = f64::NAN;
        let mut x_6424: f64 = f64::NAN;
        let mut y_6425: f64 = f64::NAN;
        let mut d_6426: f64 = f64::NAN;
        let mut v_6427: f64 = f64::NAN;
        let mut i_6428: f64 = f64::NAN;
        let mut f_6429: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9503: f64 = f64::NAN;
        if (g_6416 < 0.02) {
            return;
        }
        ya_6420 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6413 - ry_6415))) as f64));
        yb_6421 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6413 + ry_6415))) as f64));
        xa_6422 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6412 - rx_6414))) as f64));
        xb_6423 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6412 + rx_6414))) as f64));
        f_6429 = self.g_fb_5.clone();
        y_6425 = ya_6420;;
        'l1: while (y_6425 <= yb_6421) {
            v_6427 = ((y_6425 - cy_6413) / ry_6415);;
            v_6427 = (v_6427 * v_6427);;
            x_6424 = xa_6422;; i_6428 = (((y_6425 * 128.0) + xa_6422) * 3.0);;
            'l2: while (x_6424 <= xb_6423) {
                'c2: {
                    d_6426 = ((x_6424 - cx_6412) / rx_6414);;
                    d_2_9503 = ((1.0 - (d_6426 * d_6426)) - v_6427);;
                    if (d_2_9503 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9503 = (d_2_9503 * ((d_2_9503 * g_6416) * 255.0));;
                    f_6429.setf(i_6428, m::min(255.0, ((f_6429.getif(i_6428) as f64) + (d_2_9503 * (r1_6417 as f64)))));;
                    f_6429.setf((i_6428 + 1.0), m::min(255.0, ((f_6429.getif((i_6428 + 1.0)) as f64) + (d_2_9503 * g1_6418))));;
                    f_6429.setf((i_6428 + 2.0), m::min(255.0, ((f_6429.getif((i_6428 + 2.0)) as f64) + (d_2_9503 * b1_6419))));;
                }
                x_6424 = x_6424 + 1.0; i_6428 = (i_6428 + 3.0);;
            }
            y_6425 = y_6425 + 1.0;
        }
    }

    fn f_bridge_938(&self, G_6720: &R<S10>) {
        let mut g_6721: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6722: f64 = f64::NAN;
        let mut i_6723: i64 = 0;
        let mut y_6724: i64 = 0;
        let mut u_6725: f64 = f64::NAN;
        let mut x_6726: f64 = f64::NAN;
        let mut w_6727: f64 = f64::NAN;
        let mut q_6728: f64 = f64::NAN;
        let mut c_6729: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6730: Arr<f64> = <Arr<f64>>::u();
        let mut a_6731: Arr<f64> = <Arr<f64>>::u();
        let mut b_6732: Arr<f64> = <Arr<f64>>::u();
        let mut rp_6733: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6734: Arr<f64> = <Arr<f64>>::u();
        let mut on_6735: f64 = f64::NAN;
        let mut wet_6736: f64 = f64::NAN;
        let mut fk_6737: f64 = f64::NAN;
        let mut p_6738: [f64; 4] = <[f64; 4]>::u();
        let mut z_6739: [f64; 4] = <[f64; 4]>::u();
        let mut u_2_9620: f64 = f64::NAN;
        let mut u_3_9621: f64 = f64::NAN;
        let mut y_2_9622: f64 = f64::NAN;
        let mut p_3_9624: [f64; 4] = <[f64; 4]>::u();
        let mut p_4_9625: [f64; 4] = <[f64; 4]>::u();
        let mut fk_3_9627: f64 = f64::NAN;
        let mut i_3_9629: i64 = 0;
        let mut i_4_9630: i64 = 0;
        let mut c_3_9632: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9633: Arr<f64> = <Arr<f64>>::u();
        g_6721 = G_6720.g_.get();
        sn_6722 = self.f_clamp_2_0(((g_6721.get(4) * 1.4) - 0.2), 0, 1);
        q_6728 = (m::sin((self.g_ST_6279.r().swp_.get() * 1.25)) * (0.35 + (g_6721.get(10) * 1.5)));
        wh_6730 = self.f_O_919([255.0, 255.0, 255.0], 0.06, f64::NAN);
        a_6731 = self.f_O_919([252.0, 216.0, 172.0], 0.06, f64::NAN);
        b_6732 = self.f_O_919([204.0, 144.0, 132.0], 0.06, f64::NAN);
        rp_6733 = self.f_O_919([255.0, 240.0, 204.0], 0.05, f64::NAN);
        dk_6734 = self.f_O_919([156.0, 108.0, 128.0], 0.06, f64::NAN);
        on_6735 = (self.f_clamp_2_0(((G_6720.warm_.get() * 2.0) - 0.15), 0, 1) * (1.0 - g_6721.get(8)));
        wet_6736 = self.f_clamp_2_2((g_6721.get(1) * 0.6), 0, 0.5);
        u_6725 = 1.0;;
        y_6724 = 31;;
        'l1: while (y_6724 < 49) {
            'l2: while ((u_6725 > 0.0) && ((self.f_lerp_3_2(48, 31.4, u_6725) + ((8.0 * u_6725) * (1.0 - u_6725))) < (y_6724 as f64))) {
                u_6725 = (u_6725 - 0.02);;
            }
            if (u_6725 < 0.0) {
                u_6725 = 0.0;;
            }
            p_6738 = self.f_bpt_937(u_6725, q_6728);;
            fk_6737 = self.f_clamp_2_2((g_6721.get(6) * (0.3 + (u_6725 * 0.75))), 0, 0.93);;
            i_6723 = (i32i((if (y_6724 < 37) { y_6724 } else { (i32i(y_6724) >> (1 & 31)) })) & i32i(1));;
            c_6729 = (if (i_6723 != 0) { b_6732.clone() } else { a_6731.clone() });;
            if (sn_6722 > 0.2) {
                c_6729 = self.f_mix_4(&c_6729, &wh_6730, (sn_6722 * (if (i_6723 != 0) { 0.8 } else { 1.0 })));;
            }
            if ((wet_6736 > 0.05) && (i_6723 != 0)) {
                c_6729 = self.f_mix_4(&c_6729, &G_6720.s1_.get(), wet_6736);;
            }
            self.f_gp_902_3((p_6738[0] - (p_6738[2] / 2.0)), y_6724, p_6738[2], 1, &self.f_mix_4(&c_6729, &G_6720.s1_.get(), fk_6737), f64::NAN);
            self.f_px_616_3((p_6738[0] - (p_6738[2] / 2.0)), y_6724, &self.f_mix_4(&b_6732, &G_6720.s1_.get(), fk_6737), f64::NAN);
            y_6724 = y_6724 + 1;
        }
        i_3_9629 = 5;;
        'l3: while (i_3_9629 >= 0) {
            u_2_9620 = ((i_3_9629 as f64) / 5.0);;
            p_3_9624 = self.f_bpt_937(u_2_9620, q_6728);;
            fk_3_9627 = self.f_clamp_2_2((g_6721.get(6) * (0.3 + (u_2_9620 * 0.75))), 0, 0.93);;
            if (i_3_9629 < 5) {
                z_6739 = self.f_bpt_937((u_2_9620 + 0.2), q_6728);;
                c_3_9632 = self.f_mix_4(&(if (sn_6722 > 0.4) { self.f_mix_4(&rp_6733, &wh_6730, 0.6) } else { rp_6733.clone() }), &G_6720.s1_.get(), fk_3_9627);;
                self.f_lb_903_1(((p_3_9624[0] - (p_3_9624[2] / 2.0)) - 1.0), (p_3_9624[1] - p_3_9624[3]), ((z_6739[0] - (z_6739[2] / 2.0)) - 1.0), (z_6739[1] - z_6739[3]), &c_3_9632, 1);
                self.f_lb_903_1((p_3_9624[0] + (p_3_9624[2] / 2.0)), (p_3_9624[1] - p_3_9624[3]), (z_6739[0] + (z_6739[2] / 2.0)), (z_6739[1] - z_6739[3]), &c_3_9632, 1);
            }
            c_4_9633 = self.f_mix_4(&dk_6734, &G_6720.s1_.get(), fk_3_9627);;
            if (i_3_9629 != 0) {
                self.f_gp_902_4(((p_3_9624[0] - (p_3_9624[2] / 2.0)) - 1.0), ((p_3_9624[1] - p_3_9624[3]) + 1.0), 1, p_3_9624[3], &c_4_9633, f64::NAN);
                self.f_gp_902_4((p_3_9624[0] + (p_3_9624[2] / 2.0)), ((p_3_9624[1] - p_3_9624[3]) + 1.0), 1, p_3_9624[3], &c_4_9633, f64::NAN);
            }
            i_3_9629 = i_3_9629 - 1;
        }
        if (on_6735 > 0.03) {
            i_4_9630 = 0;;
            'l4: while (i_4_9630 < 4) {
                u_3_9621 = vg(&self.g_LPX_6330, (3 - i_4_9630));;
                w_6727 = self.f_clamp_2_3(((on_6735 * 4.0) - ((i_4_9630 as f64) * 0.6)), 0.0, 1.0);;
                p_4_9625 = self.f_bpt_937(u_3_9621, q_6728);;
                x_6726 = (p_4_9625[0] + (p_4_9625[2] / 2.0));;
                y_2_9622 = ((p_4_9625[1] - p_4_9625[3]) + 1.0);;
                self.f_lite_904_3(x_6726, (y_2_9622 + 1.0), (8.0 - (u_3_9621 * 4.0)), (5.0 - (u_3_9621 * 2.0)), (w_6727 * 0.26), 1, 0.68, 0.3);
                self.f_gp_902_0(x_6726, y_2_9622, (if (u_3_9621 < 0.6) { 2 } else { 1 }), (if (u_3_9621 < 0.6) { 3 } else { 2 }), &Arr::of(vec![255.0, 224.0, 140.0]), w_6727);
                i_4_9630 = i_4_9630 + 1;
            }
        }
    }

    fn f_R_940(&self, h_6757: [f64; 3]) -> Arr<f64> {
        return self.f_O_919(h_6757, 0.05, f64::NAN);
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7160: Arr<f64> = <Arr<f64>>::u();
        c_2_7160 = self.f_C_1_2(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7160.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7160.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7160.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_lb_903_2(&self, x0_6404: f64, y0_6405: i64, x1_6406: f64, y1_6407: i64, c_6408: &Arr<f64>, wd_6409: i64) {
        let mut n_6410: i64 = 0;
        let mut z_6411: i64 = 0;
        n_6410 = 1.max(i64f(m::round(m::max(m::abs((x1_6406 - x0_6404)), ((y1_6407 - y0_6405).abs() as f64)))));
        z_6411 = 0;
        'l1: while (z_6411 <= n_6410) {
            self.f_rect_617((i64f(m::round((x0_6404 + (((x1_6406 - x0_6404) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (i64f(m::round(((y0_6405 as f64) + ((((y1_6407 - y0_6405) * z_6411) as f64) / (n_6410 as f64))))) as f64), (wd_6409 as f64), (wd_6409 as f64), &c_6408, f64::NAN);
            z_6411 = z_6411 + 1;
        }
    }

    fn f_vl_619_2(&self, x_4109: f64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_rail_939(&self, G_6741: &R<S10>) {
        let mut g_6742: Ta<f64> = <Ta<f64>>::u();
        let mut a_6744: Arr<f64> = <Arr<f64>>::u();
        let mut b_6745: Arr<f64> = <Arr<f64>>::u();
        let mut d_6746: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6747: f64 = f64::NAN;
        let mut wh_6748: Arr<f64> = <Arr<f64>>::u();
        let mut x_6749: i64 = 0;
        let mut i_6750: i64 = 0;
        let mut h_6751: i64 = 0;
        let mut q_6752: f64 = f64::NAN;
        let mut k_6753: i64 = 0;
        let mut wd_6754: Arr<f64> = <Arr<f64>>::u();
        let mut li_6755: Arr<f64> = <Arr<f64>>::u();
        let mut s_6756: Ta<f64> = <Ta<f64>>::u();
        let mut x_2_9637: i64 = 0;
        let mut x_3_9638: i64 = 0;
        let mut x_4_9639: i64 = 0;
        let mut x_5_9640: f64 = f64::NAN;
        let mut i_2_9641: i64 = 0;
        let mut i_3_9642: f64 = f64::NAN;
        let mut i_4_9643: i64 = 0;
        let mut h_3_9645: i64 = 0;
        let mut h_4_9646: i64 = 0;
        let mut k_3_9648: i64 = 0;
        let mut q_3_9650: f64 = f64::NAN;
        g_6742 = G_6741.g_.get();
        a_6744 = self.f_R_940([196.0, 140.0, 128.0]);
        b_6745 = self.f_R_940([236.0, 188.0, 156.0]);
        d_6746 = self.f_R_940([152.0, 104.0, 124.0]);
        sn_6747 = self.f_clamp_2_0(((g_6742.get(4) * 1.4) - 0.2), 0, 1);
        wh_6748 = self.f_R_940([255.0, 255.0, 255.0]);
        wd_6754 = self.f_mix_4(&self.f_R_940([236.0, 196.0, 164.0]), &self.f_mix_4(&G_6741.s0_.get(), &G_6741.s1_.get(), 0.6), self.f_clamp_2_2(((g_6742.get(1) * 1.1) + (g_6742.get(5) * 0.4)), 0, 0.5));
        li_6755 = self.f_mix_4(&b_6745, &G_6741.bm_.get(), ((self.f_clamp_2_0((G_6741.du_.get() + G_6741.ni_.get()), 0, 1) * 0.5) * g_6742.get(0)));
        s_6756 = self.g_ST_6279.r().rs_.get();
        self.f_rect_617(9.0, 47.0, ((96 - 9) as f64), ((50 - 47) as f64), &wd_6754, f64::NAN);
        self.f_hl_618_0(9, 47, (96 - 9), &self.f_mix_4(&wd_6754, &G_6741.bm_.get(), 0.35), f64::NAN);
        self.f_hl_618_0(9, (50 - 1), (96 - 9), &self.f_scl_5(&wd_6754, 0.78), f64::NAN);
        x_6749 = (9 + 6);;
        'l1: while (x_6749 < 96) {
            self.f_vl_619_0(x_6749, (47 + 1), 2, &self.f_scl_5(&wd_6754, 0.86), f64::NAN);
            x_6749 = (x_6749 + 11);;
        }
        i_6750 = 0;;
        'l2: while (i_6750 < 8) {
            self.f_lb_903_2(vg(&self.g_TWG_6334, i_6750), 45, (vg(&self.g_TWG_6334, i_6750) + ((if ((i_6750 % 2) != 0) { 2 } else { (-2) }) as f64)), 42, &d_6746, 1);
            i_6750 = i_6750 + 1;
        }
        self.f_hl_618_0(9, 45, 62, &d_6746, f64::NAN);
        self.f_rect_617(9.0, 40.0, 62.0, 2.0, &a_6744, f64::NAN);
        self.f_hl_618_0(9, 40, 62, &li_6755, f64::NAN);
        self.f_hl_618_0(87, 45, 9, &d_6746, f64::NAN);
        self.f_rect_617(87.0, 40.0, 9.0, 2.0, &a_6744, f64::NAN);
        self.f_hl_618_0(87, 40, 9, &li_6755, f64::NAN);
        i_2_9641 = 0;;
        'l3: while (i_2_9641 < 6) {
            h_6751 = (if (i_2_9641 > 3) { 37 } else { 39 });;
            self.f_rect_617(vg(&self.g_POS_6333, i_2_9641), (h_6751 as f64), 2.0, ((48 - h_6751) as f64), &a_6744, f64::NAN);
            self.f_vl_619_2((vg(&self.g_POS_6333, i_2_9641) + 1.0), h_6751, (48 - h_6751), &li_6755, f64::NAN);
            if (i_2_9641 > 3) {
                self.f_hl_618_2(vg(&self.g_POS_6333, i_2_9641), h_6751, 2, &li_6755, f64::NAN);
            }
            i_2_9641 = i_2_9641 + 1;
        }
        if (sn_6747 > 0.05) {
            x_2_9637 = 9;;
            'l4: while (x_2_9637 < 94) {
                'c4: {
                    if ((x_2_9637 > 70) && (x_2_9637 < 87)) {
                        break 'c4;
                    }
                    k_6753 = (i32i(x_2_9637) >> (4 & 31));;
                    q_6752 = (((sn_6747 * 3.4) * (0.75 + (0.4 * self.f_vn_905(((x_2_9637 as f64) / 5.0), 1.0, 44, f64::NAN)))) * s_6756.get(k_6753));;
                    if (q_6752 > 0.5) {
                        h_3_9645 = 3.min(i64f(m::round(q_6752)));;
                        self.f_vl_619_0(x_2_9637, (40 - h_3_9645), h_3_9645, &wh_6748, f64::NAN);
                    }
                }
                x_2_9637 = x_2_9637 + 1;
            }
        }
        i_3_9642 = G_6741.dsn_.get();;
        x_3_9638 = 9;;
        'l5: while (x_3_9638 < 96) {
            if (i_3_9642 > 0.02) {
                h_4_9646 = 3.min(i64f(m::round(((i_3_9642 * 3.4) * (0.55 + (0.6 * self.f_vn_905(((x_3_9638 as f64) / 6.0), 1.0, 3, f64::NAN)))))));;
                if (h_4_9646 > 0) {
                    self.f_vl_619_0(x_3_9638, ((50 - 1) - h_4_9646), h_4_9646, &wh_6748, f64::NAN);
                    self.f_px_616_2(x_3_9638, (50 - 1), &self.f_mix_4(&wh_6748, &wd_6754, 0.4), f64::NAN);
                }
            }
            if ((g_6742.get(5) > 0.1) && (self.f_vn_905(((x_3_9638 as f64) / 5.0), 4.0, 7, f64::NAN) < (g_6742.get(5) * 0.62))) {
                self.f_px_616_2(x_3_9638, (47 + 1), &self.f_R_940([228.0, 236.0, 244.0]), f64::NAN);
                self.f_px_616_2(x_3_9638, (47 + 2), &self.f_R_940([176.0, 192.0, 208.0]), f64::NAN);
                if (self.f_vn_905(((x_3_9638 as f64) / 5.0), 4.0, 7, f64::NAN) < (g_6742.get(5) * 0.4)) {
                    self.f_px_616_2(x_3_9638, 39, &self.f_R_940([220.0, 228.0, 236.0]), f64::NAN);
                }
            }
            x_3_9638 = x_3_9638 + 1;
        }
        if (g_6742.get(1) > 0.12) {
            x_4_9639 = 9;;
            'l6: while (x_4_9639 < 96) {
                if (self.f_vn_905(((x_4_9639 as f64) / 7.0), 2.0, 5, f64::NAN) < (g_6742.get(1) * 0.75)) {
                    self.f_px_616_2(x_4_9639, (47 + 2), &self.f_mix_4(&G_6741.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), f64::NAN);
                }
                x_4_9639 = x_4_9639 + 1;
            }
            i_4_9643 = 0;;
            'l7: while (i_4_9643 < 10) {
                q_3_9650 = ((self.g_TT_6276.get() * 1.6) + self.f_hsh_900_0(((i_4_9643 as f64) * 7.1)));;
                k_3_9648 = i64f(m::floor(q_3_9650));;
                q_3_9650 = (q_3_9650 - (k_3_9648 as f64));;
                if ((i_4_9643 as f64) > (g_6742.get(1) * 10.0)) {
                    break 'l7;
                }
                x_5_9640 = (((9 + 3) as f64) + (self.f_hsh_900_0((((i_4_9643 as f64) * 3.3) + ((k_3_9648 as f64) * 1.7))) * 80.0));;
                if (q_3_9650 < 0.4) {
                    self.f_gp_902_0(((x_5_9640 - 1.0) - (q_3_9650 * 4.0)), (((47 + 1) as f64) - (q_3_9650 * 4.0)), 1, 1, &Arr::of(vec![240.0, 248.0, 255.0]), f64::NAN);
                    self.f_gp_902_0(((x_5_9640 + 1.0) + (q_3_9650 * 4.0)), (((47 + 1) as f64) - (q_3_9650 * 4.0)), 1, 1, &Arr::of(vec![240.0, 248.0, 255.0]), f64::NAN);
                }
                i_4_9643 = i_4_9643 + 1;
            }
        }
    }

    fn f_sheds_941(&self, G_6758: &R<S10>) {
        let mut g_6759: Ta<f64> = <Ta<f64>>::u();
        let mut s_6760: Ta<f64> = <Ta<f64>>::u();
        let mut i_6761: i64 = 0;
        let mut n_6762: i64 = 0;
        let mut p_6763: f64 = f64::NAN;
        let mut k_6764: i64 = 0;
        let mut q_6765: f64 = f64::NAN;
        let mut x_6766: f64 = f64::NAN;
        let mut sn_6767: f64 = f64::NAN;
        let mut wh_6768: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6769: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9651: i64 = 0;
        g_6759 = G_6758.g_.get();
        s_6760 = self.g_ST_6279.r().rs_.get();
        n_6762 = i64f(m::floor((self.g_TT_6276.get() / 6.5)));
        p_6763 = (self.g_TT_6276.get() - ((n_6762 as f64) * 6.5));
        k_6764 = (i32f(vg(&self.g_SHX_6336, (n_6762 % 6))) >> (4 & 31));
        sn_6767 = self.f_clamp_2_0(((g_6759.get(4) * 1.4) - 0.4), 0, 1);
        wh_6768 = self.f_O_919([255.0, 255.0, 255.0], 0.04, f64::NAN);
        w2_6769 = self.f_O_919([220.0, 232.0, 252.0], 0.06, f64::NAN);
        i_6761 = 0;;
        'l1: while (i_6761 < 6) {
            { let t0 = i_6761; let t1 = s_6760.get(t0); let t2 = (t1 + ((1.0 - s_6760.get(i_6761)) * m::min(1.0, (self.g_DT_6277.get() * 0.35)))); s_6760.set(t0, t2);  };
            i_6761 = i_6761 + 1;
        }
        if (sn_6767 < 0.3) {
            return;
        }
        if ((p_6763 > 1.0) && (p_6763 < 1.6)) {
            { let t3 = k_6764; let t4 = s_6760.get(t3); let t5 = (t4 + ((0.0 - s_6760.get(k_6764)) * m::min(1.0, (self.g_DT_6277.get() * 9.0)))); s_6760.set(t3, t5);  };
        }
        q_6765 = ((p_6763 - 1.0) / 0.9);;
        if ((q_6765 > 0.0) && (q_6765 < 1.3)) {
            i_2_9651 = 0;;
            'l2: while (i_2_9651 < 9) {
                'c2: {
                    x_6766 = (((((k_6764 * 16) + 1) as f64) + ((i_2_9651 as f64) * 1.7)) + (m::sin(((i_2_9651 * 5) as f64)) * 2.0));;
                    if (((x_6766 < 9.0) || (x_6766 > 92.0)) || ((x_6766 > 69.0) && (x_6766 < 87.0))) {
                        break 'c2;
                    }
                    self.f_gp_902_0(x_6766, (39.0 + (((q_6765 - (self.f_hsh_900_1(i_2_9651) * 0.2)) * (q_6765 - (self.f_hsh_900_1(i_2_9651) * 0.2))) * 14.0)), (if (self.f_hsh_900_1((i_2_9651 * 3)) > 0.5) { 2 } else { 1 }), (if (self.f_hsh_900_1((i_2_9651 * 7)) > 0.4) { 2 } else { 1 }), &(if ((i_2_9651 % 3) != 0) { wh_6768.clone() } else { w2_6769.clone() }), self.f_clamp_2_3((5.0 - (q_6765 * 4.0)), 0.0, 1.0));
                }
                i_2_9651 = i_2_9651 + 1;
            }
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_kind_971(&self, i_7025: i64, r_7012: f64, s_7013: f64, e_7014: f64) -> i64 {
        let mut z_7156: f64 = f64::NAN;
        z_7156 = (self.f_hsh_900_0((((i_7025 as f64) * 9.1) + (i64f(m::floor(self.g_TT_6276.get())) as f64))) * (((r_7012 + s_7013) + e_7014) + 0.000001));;
        return (if (z_7156 < s_7013) { 1 } else { (if (z_7156 < (s_7013 + e_7014)) { 2 } else { 0 }) });
    }

    fn f_rR_135_0(&self, a_1307: i64, b_1308: i64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * ((b_1308 - a_1307) as f64)));
    }

    fn f_rR_135_1(&self, a_1307: i64, b_1308: f64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * (b_1308 - (a_1307 as f64))));
    }

    fn f_px_616_4(&self, x_4082: f64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615(x_4082);;
        y_2_8493 = self.f_fl__615(y_4083);;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_px_616_5(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8492: i64 = 0;
        let mut y_2_8493: i64 = 0;
        x_2_8492 = self.f_fl__615(x_4082);;
        y_2_8493 = self.f_fl__615(y_4083);;
        if (((((x_2_8492 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8492 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8493 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8493 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8493 * 128) + x_2_8492) * 3);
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

    fn f_hail_973(&self, G_7040: &R<S10>) {
        let mut g_7041: Ta<f64> = <Ta<f64>>::u();
        let mut H_7042: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_7043: i64 = 0;
        let mut z_7044: R<S14> = <R<S14>>::u();
        let mut q_7045: f64 = f64::NAN;
        let mut y_7046: f64 = f64::NAN;
        let mut w_7047: f64 = f64::NAN;
        let mut q_2_9798: f64 = f64::NAN;
        g_7041 = G_7040.g_.get();
        H_7042 = self.g_ST_6279.r().hh_.get();
        i_7043 = 0;;
        'l1: while (i_7043 < 30) {
            'c1: {
                z_7044 = H_7042.get(i_7043);;
                {  let t0 = z_7044.p_.get(); let t1 = (t0 + (self.g_DT_6277.get() * 0.95)); z_7044.p_.set(t1);  };
                if (z_7044.p_.get() >= 1.0) {
                    {  let t2 = z_7044.p_.get(); let t3 = (t2 - 1.0); z_7044.p_.set(t3);  };
                    {  let t4 = (self.f_hsh_900_0(((i_7043 as f64) * 4.1)) < (g_7041.get(2) * 1.05)); z_7044.on_.set(t4); };
                    {  let t5 = self.f_rR_135_0((9 + 3), (96 - 3)); z_7044.x_.set(t5); };
                }
                if !z_7044.on_.get() {
                    break 'c1;
                }
                q_7045 = z_7044.p_.get();;
                if (q_7045 < 0.45) {
                    y_7046 = (4.0 + ((((z_7044.y_.get() - 4.0) * q_7045) * q_7045) / 0.2025));;
                } else {
                    q_2_9798 = ((q_7045 - 0.45) / 0.55);;
                    y_7046 = (z_7044.y_.get() - (if (q_2_9798 < 0.6) { ((((12 * 4) as f64) * (q_2_9798 / 0.6)) * (1.0 - (q_2_9798 / 0.6))) } else { ((((3 * 4) as f64) * ((q_2_9798 - 0.6) / 0.4)) * (1.0 - ((q_2_9798 - 0.6) / 0.4))) }));;
                }
                w_7047 = (if (z_7044.p_.get() > 0.45) { (((z_7044.p_.get() - 0.45) * 8.0) * ((if ((i_7043 % 2) != 0) { 1 } else { (-1) }) as f64)) } else { 0.0 });;
                self.f_gp_902_0((z_7044.x_.get() + w_7047), y_7046, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_7043 = i_7043 + 1;
        }
    }

    fn f_eave_972(&self, G_7026: &R<S10>, c_7027: &Arr<f64>) {
        let mut g_7028: Ta<f64> = <Ta<f64>>::u();
        let mut i_7029: i64 = 0;
        let mut j_7030: i64 = 0;
        let mut x_7031: i64 = 0;
        let mut y_7032: i64 = 0;
        let mut q_7033: f64 = f64::NAN;
        let mut h_7034: f64 = f64::NAN;
        let mut f_7035: f64 = f64::NAN;
        let mut r_7036: f64 = f64::NAN;
        let mut sl_7037: f64 = f64::NAN;
        let mut w_7038: i64 = 0;
        let mut hi_7039: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9792: f64 = f64::NAN;
        let mut q_3_9795: f64 = f64::NAN;
        g_7028 = G_7026.g_.get();
        f_7035 = g_7028.get(3);
        r_7036 = self.f_clamp_2_0((g_7028.get(1) * 1.7), 0, 1);
        sl_7037 = (if (g_7028.get(12) > 0.4) { 0.45 } else { 0.8 });
        w_7038 = (if (g_7028.get(10) > 0.8) { 1 } else { 0 });
        hi_7039 = self.f_mix_4(&c_7027, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        i_7029 = 0;;
        'l1: while (i_7029 < 21) {
            x_7031 = (11 + (i_7029 * 4));;
            if ((f_7035 > (0.35 + (self.f_hsh_900_0(((i_7029 as f64) * 6.7)) * 0.5))) && ((i_7029 % 3) != 1)) {
                h_7034 = self.f_clamp_2_0((((f_7035 - 0.35) - (self.f_hsh_900_0(((i_7029 as f64) * 6.7)) * 0.5)) * 9.0), 0, 1);;
                y_7032 = 4;;
                'l2: while ((y_7032 as f64) < (4.0 + (44.0 * h_7034))) {
                    q_7033 = (m::sin(((((y_7032 as f64) * 0.42) - (self.g_TT_6276.get() * 13.0)) + ((i_7029 as f64) * 2.1))) + m::sin(((((y_7032 as f64) * 0.21) - (self.g_TT_6276.get() * 9.0)) + ((i_7029 * 5) as f64))));;
                    if (q_7033 > (0.0 - (((26 - y_7032) as f64) * 0.035))) {
                        self.f_rect_617((x_7031 as f64), (y_7032 as f64), ((if ((y_7032 < 16) && ((i_7029 % 3) == 0)) { 2 } else { 1 }) as f64), 1.0, &(if (q_7033 > 1.0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { c_7027.clone() }), 0.85);
                    }
                    y_7032 = y_7032 + 1;
                }
            } else {
                j_7030 = 0;;
                'l3: while (j_7030 < 3) {
                    'c3: {
                        if (self.f_hsh_900_0((((i_7029 as f64) * 2.7) + ((j_7030 as f64) * 9.1))) > (r_7036 + (g_7028.get(12) * 0.5))) {
                            break 'c3;
                        }
                        q_3_9795 = (((self.g_TT_6276.get() * sl_7037) + self.f_hsh_900_1((i_7029 * 9))) + ((j_7030 as f64) / 3.0));;
                        q_3_9795 = (q_3_9795 - (i64f(m::floor(q_3_9795)) as f64));;
                        y_2_9792 = (4.0 + ((46.0 * q_3_9795) * q_3_9795));;
                        if (y_2_9792 > ((50 - 3) as f64)) {
                            break 'c3;
                        }
                        self.f_rect_617(((x_7031 as f64) - (if (w_7038 != 0) { (y_2_9792 * 0.2) } else { 0.0 })), y_2_9792, 1.0, ((if (q_3_9795 < 0.25) { 1 } else { 3 }) as f64), &hi_7039, (if (q_3_9795 < 0.25) { 0.9 } else { 0.62 }));
                    }
                    j_7030 = j_7030 + 1;
                }
            }
            i_7029 = i_7029 + 1;
        }
    }

    fn f_falling_970(&self, G_7006: &R<S10>) {
        let mut g_7007: Ta<f64> = <Ta<f64>>::u();
        let mut P_7008: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_7009: i64 = 0;
        let mut p_7010: R<S14> = <R<S14>>::u();
        let mut w_7011: f64 = f64::NAN;
        let mut r_7012: f64 = f64::NAN;
        let mut s_7013: f64 = f64::NAN;
        let mut e_7014: f64 = f64::NAN;
        let mut n_7015: i64 = 0;
        let mut dn_7016: bool = false;
        let mut c_7017: Arr<f64> = <Arr<f64>>::u();
        let mut v_7018: f64 = f64::NAN;
        let mut sl_7019: f64 = f64::NAN;
        let mut k_7020: i64 = 0;
        let mut j_7021: i64 = 0;
        let mut ln_7022: i64 = 0;
        let mut k_2_9786: f64 = f64::NAN;
        g_7007 = G_7006.g_.get();
        P_7008 = self.g_ST_6279.r().pr_.get();
        w_7011 = g_7007.get(10);
        r_7012 = g_7007.get(1);
        s_7013 = g_7007.get(13);
        e_7014 = g_7007.get(12);
        n_7015 = i64f(m::round((((r_7012 * 58.0) + (s_7013 * 56.0)) + (e_7014 * 46.0))));
        dn_7016 = (g_7007.get(3) > 0.6);
        c_7017 = self.f_mix_4(&G_7006.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        sl_7019 = (w_7011 * 0.7);
        i_7009 = 0;;
        'l1: while (i_7009 < 110) {
            'c1: {
                p_7010 = P_7008.get(i_7009);;
                if !p_7010.on_.get() {
                    if ((i_7009 < n_7015) && (self.g_FIRST_6278.get() || (self.f_rU_134() < (self.g_DT_6277.get() * 2.0)))) {
                        p_7010.on_.set(true);;
                        {  let t0 = (self.f_kind_971(i_7009, r_7012, s_7013, e_7014) as f64); p_7010.k_.set(t0); };
                        if !self.g_FIRST_6278.get() {
                            {  let t1 = (4.0 - self.f_rR_135_0(0, 8)); p_7010.y_.set(t1); };
                            {  let t2 = self.f_rR_135_0(9, (96 + 14)); p_7010.x_.set(t2); };
                        }
                    } else {
                        break 'c1;
                    }
                }
                v_7018 = (if (p_7010.k_.get() == 1.0) { (6.0 + (p_7010.z_.get() * 5.0)) } else { (if (p_7010.k_.get() == 2.0) { (24.0 + (p_7010.z_.get() * 12.0)) } else { ((60.0 + (p_7010.z_.get() * 34.0)) + (26.0 * g_7007.get(3))) }) });;
                {  let t3 = p_7010.y_.get(); let t4 = (t3 + (v_7018 * self.g_DT_6277.get())); p_7010.y_.set(t4);  };
                {  let t5 = p_7010.x_.get(); let t6 = (t5 - (if (p_7010.k_.get() == 1.0) { (self.g_DT_6277.get() * ((w_7011 * 14.0) + (m::sin((self.g_TT_6276.get() + (i_7009 as f64))) * 1.6))) } else { ((v_7018 * self.g_DT_6277.get()) * sl_7019) })); p_7010.x_.set(t6);  };
                if (p_7010.y_.get() > (((50 - 1) as f64) - (p_7010.z_.get() * 9.0))) {
                    {  let t7 = (4.0 - self.f_rR_135_0(0, 5)); p_7010.y_.set(t7); };
                    {  let t8 = self.f_rR_135_1(9, (96.0 + (40.0 * sl_7019))); p_7010.x_.set(t8); };
                    p_7010.on_.set((i_7009 < n_7015));;
                    {  let t9 = (self.f_kind_971(i_7009, r_7012, s_7013, e_7014) as f64); p_7010.k_.set(t9); };
                    if !p_7010.on_.get() {
                        break 'c1;
                    }
                }
                if (p_7010.x_.get() < 9.0) {
                    {  let t10 = p_7010.x_.get(); let t11 = (t10 + ((96 - 9) as f64)); p_7010.x_.set(t11);  };
                }
                if tr(p_7010.k_.get()) {
                    k_7020 = (if (p_7010.z_.get() > 0.45) { 2 } else { 1 });;
                    self.f_rect_617(p_7010.x_.get(), p_7010.y_.get(), (k_7020 as f64), (k_7020 as f64), &(if (p_7010.k_.get() == 2.0) { Arr::of(vec![220.0, 232.0, 240.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
                    if (p_7010.k_.get() == 2.0) {
                        self.f_px_616_4((p_7010.x_.get() + 1.0), (p_7010.y_.get() - 1.0), [192.0, 212.0, 224.0], 0.7);
                    }
                } else {
                    ln_7022 = (if dn_7016 { 7 } else { (if (g_7007.get(8) > 0.5) { 6 } else { 5 }) });;
                    k_2_9786 = (if (p_7010.z_.get() > 0.7) { 0.8 } else { (if (g_7007.get(8) > 0.5) { 0.7 } else { 0.5 }) });;
                    j_7021 = 0;;
                    'l2: while (j_7021 < ln_7022) {
                        self.f_px_616_5((p_7010.x_.get() + ((j_7021 as f64) * sl_7019)), (p_7010.y_.get() - (j_7021 as f64)), &c_7017, (k_2_9786 * (1.0 - ((j_7021 as f64) / ((ln_7022 + 2) as f64)))));
                        j_7021 = j_7021 + 1;
                    }
                }
            }
            i_7009 = i_7009 + 1;
        }
        if (g_7007.get(2) > 0.02) {
            self.f_hail_973(&G_7006);
        }
        if ((r_7012 > 0.1) || (e_7014 > 0.1)) {
            self.f_eave_972(&G_7006, &c_7017);
        }
    }

    fn f_leaf_965(&self, x_6977: f64, y_6978: f64, s_6979: f64, c_6980: &Arr<f64>) {
        if (s_6979 > 0.3) {
            self.f_gp_902_0(x_6977, y_6978, 3, 1, &c_6980, f64::NAN);
            self.f_gp_902_0((x_6977 + 1.0), (y_6978 - 1.0), 2, 1, &c_6980, f64::NAN);
        } else {
            if (s_6979 > (-0.3)) {
                self.f_gp_902_0(x_6977, y_6978, 2, 2, &c_6980, f64::NAN);
            } else {
                self.f_gp_902_0(x_6977, (y_6978 - 1.0), 1, 3, &c_6980, f64::NAN);
                self.f_gp_902_0((x_6977 + 1.0), y_6978, 1, 1, &c_6980, f64::NAN);
            }
        }
    }

    fn f_flying_966(&self, G_6981: &R<S10>) {
        let mut i_6982: i64 = 0;
        let mut q_6983: f64 = f64::NAN;
        let mut x_6984: f64 = f64::NAN;
        let mut y_6985: f64 = f64::NAN;
        let mut g_6986: Ta<f64> = <Ta<f64>>::u();
        g_6986 = G_6981.g_.get();
        if (g_6986.get(10) < 0.45) {
            return;
        }
        i_6982 = 0;;
        'l1: while (i_6982 < 14) {
            'c1: {
                if (self.f_hsh_900_0(((i_6982 as f64) * 5.3)) > ((g_6986.get(10) - 0.4) * 1.8)) {
                    break 'c1;
                }
                q_6983 = ((self.g_TT_6276.get() * (0.2 + (self.f_hsh_900_1(i_6982) * 0.12))) + self.f_hsh_900_1((i_6982 * 3)));;
                q_6983 = (q_6983 - (i64f(m::floor(q_6983)) as f64));;
                x_6984 = (112.0 - (q_6983 * 122.0));;
                y_6985 = (((6.0 + (self.f_hsh_900_1((i_6982 * 7)) * 22.0)) + (q_6983 * 7.0)) + (m::sin(((self.g_TT_6276.get() * 2.4) + ((i_6982 * 2) as f64))) * 3.0));;
                self.f_leaf_965(x_6984, y_6985, m::sin(((self.g_TT_6276.get() * 4.0) + ((i_6982 as f64) * 1.7))), &self.f_O_919(self.g_LCO_6372.get((i_6982 % 4)), 0.05, f64::NAN));
            }
            i_6982 = i_6982 + 1;
        }
    }

    fn f_outside_985(&self, G_7090: &R<S10>) {
        self.g_clip_6.x0_.set(9.0);;
        self.g_clip_6.x1_.set(96.0);;
        self.g_clip_6.y0_.set(4.0);;
        self.g_clip_6.y1_.set(50.0);;
        self.f_sky_921(&G_7090);
        self.f_heavens_925(&G_7090);
        self.f_hills_928(&G_7090);
        self.f_banks_922(&G_7090, 23, 2, 3);
        self.f_woods_929(&G_7090, 0);
        self.f_boat_931(&G_7090);
        self.f_mist_930(&G_7090, 0);
        self.f_farHouse_933(&G_7090);
        self.f_farBridge_935(&G_7090);
        self.f_banks_922(&G_7090, 29, 2, 4);
        self.f_woods_929(&G_7090, 1);
        self.f_mist_930(&G_7090, 1);
        self.f_house_936(&G_7090);
        self.f_banks_922(&G_7090, 36, 1, 6);
        self.f_woods_929(&G_7090, 2);
        self.f_banks_922(&G_7090, 40, 1, 8);
        self.f_bridge_938(&G_7090);
        self.f_rail_939(&G_7090);
        self.f_sheds_941(&G_7090);
        self.f_falling_970(&G_7090);
        self.f_flying_966(&G_7090);
    }

    fn f_hyp_901_1(&self, a_6396: f64, b_6397: f64) -> f64 {
        return m::sqrt(((a_6396 * a_6396) + (b_6397 * b_6397)));
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_lan_943_0(&self, x_6781: i64, y_6782: i64) -> f64 {
        return self.f_clamp_2_4((1.12 - (self.f_hyp_901_1((((x_6781 - 84) as f64) * 0.85), (((y_6782 - 24) as f64) * 1.05)) / 66.0)), 0.1, 1);
    }

    fn f_hyp_901_2(&self, a_6396: i64, b_6397: f64) -> f64 {
        return m::sqrt((((a_6396 * a_6396) as f64) + (b_6397 * b_6397)));
    }

    fn f_stv_944_0(&self, x_6783: i64, y_6784: i64) -> f64 {
        let mut d_6785: f64 = f64::NAN;
        d_6785 = self.f_hyp_901_2((x_6783 - 116), (((y_6784 - 50) as f64) * 1.1));
        return (self.f_clamp_2_0((1.1 - (d_6785 / 46.0)), 0, 1) * (if (y_6784 > 51) { 1.0 } else { (if ((y_6784 > 38) && (x_6783 > 109)) { 0.9 } else { 0.6 }) }));
    }

    fn f_snap_942(&self, fn_6770: u16) -> R<S30> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6771: Ta<u8> = <Ta<u8>>::u();
        let mut P_6772: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6773: Arr<f64> = <Arr<f64>>::u();
        let mut U_6774: Arr<f64> = <Arr<f64>>::u();
        let mut V_6775: Arr<f64> = <Arr<f64>>::u();
        let mut x_6776: i64 = 0;
        let mut y_6777: i64 = 0;
        let mut i_6778: i64 = 0;
        let mut j_6779: i64 = 0;
        sv_6771 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        P_6772 = Arr::<f64>::of(vec![]);
        Q_6773 = Arr::<f64>::of(vec![]);
        U_6774 = Arr::<f64>::of(vec![]);
        V_6775 = Arr::<f64>::of(vec![]);
        self.f_noClip_19();
        i_6778 = 0;;
        'l1: while (i_6778 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6778, 1);;
            l_g_fb_5.seti((i_6778 + 1), 2);;
            l_g_fb_5.seti((i_6778 + 2), 3);;
            i_6778 = (i_6778 + 3);;
        }
        self.call2(fn_6770);
        y_6777 = 0;;
        'l2: while (y_6777 < 64) {
            x_6776 = 0;;
            'l3: while (x_6776 < 128) {
                'c3: {
                    j_6779 = (((y_6777 * 128) + x_6776) * 3);;
                    if (((l_g_fb_5.geti(j_6779) == 1) && (l_g_fb_5.geti((j_6779 + 1)) == 2)) && (l_g_fb_5.geti((j_6779 + 2)) == 3)) {
                        break 'c3;
                    }
                    let _ = P_6772.push((j_6779 as f64));
                    let _ = { let t0 = Q_6773.clone(); t0.push((l_g_fb_5.geti(j_6779) as f64)); t0.push((l_g_fb_5.geti((j_6779 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_6779 + 2)) as f64)); t0.len() };
                    let _ = U_6774.clone().push(self.f_lan_943_0(x_6776, y_6777));
                    let _ = V_6775.clone().push(self.f_stv_944_0(x_6776, y_6777));
                }
                x_6776 = x_6776 + 1;
            }
            y_6777 = y_6777 + 1;
        }
        self.g_fb_5.put(&sv_6771, f64::NAN);
        return R::new(S30 { p_: JC::new(Ta::<i32>::from(&P_6772)), c_: JC::new(Ta::<f32>::from(&Q_6773)), u_: JC::new(Ta::<f32>::from(&U_6774)), v_: JC::new(Ta::<f32>::from(&V_6775)) });
    }

    fn f_relight_945(&self, R_6786: &R<S30>, G_6787: &R<S10>) {
        let mut f_6788: Ta<u8> = <Ta<u8>>::u();
        let mut n_6789: i64 = 0;
        let mut i_6790: i64 = 0;
        let mut j_6791: i64 = 0;
        let mut k_6792: i64 = 0;
        let mut l_6793: f64 = f64::NAN;
        let mut P_6794: Ta<i32> = <Ta<i32>>::u();
        let mut Q_6795: Ta<f32> = <Ta<f32>>::u();
        let mut U_6796: Ta<f32> = <Ta<f32>>::u();
        let mut V_6797: Ta<f32> = <Ta<f32>>::u();
        let mut r0_6798: f64 = f64::NAN;
        let mut r1_6799: f64 = f64::NAN;
        let mut r2_6800: f64 = f64::NAN;
        let mut a_6801: f64 = f64::NAN;
        let mut b_6802: f64 = f64::NAN;
        let mut m_6803: f64 = f64::NAN;
        f_6788 = self.g_fb_5.clone();
        n_6789 = R_6786.p_.r().len();
        P_6794 = R_6786.p_.get();
        Q_6795 = R_6786.c_.get();
        U_6796 = R_6786.u_.get();
        V_6797 = R_6786.v_.get();
        r0_6798 = ((G_6787.lr_.r().get(0) / 200.0) + (G_6787.fl_.get() * 0.16));
        r1_6799 = ((G_6787.lr_.r().get(1) / 200.0) + (G_6787.fl_.get() * 0.16));
        r2_6800 = ((G_6787.lr_.r().get(2) / 200.0) + (G_6787.fl_.get() * 0.18));
        a_6801 = G_6787.wm_.get();
        b_6802 = G_6787.fire_.get();
        i_6790 = 0;; k_6792 = 0;;
        'l1: while (i_6790 < n_6789) {
            j_6791 = P_6794.geti(i_6790);;
            l_6793 = (U_6796.get(i_6790) * a_6801);;
            m_6803 = (V_6797.get(i_6790) * b_6802);
            f_6788.set(j_6791, m::min(255.0, (Q_6795.get(k_6792) * ((r0_6798 + (0.74 * l_6793)) + (0.8 * m_6803)))));;
            f_6788.set((j_6791 + 1), m::min(255.0, (Q_6795.get((k_6792 + 1)) * ((r1_6799 + (0.56 * l_6793)) + (0.46 * m_6803)))));;
            f_6788.set((j_6791 + 2), m::min(255.0, (Q_6795.get((k_6792 + 2)) * ((r2_6800 + (0.32 * l_6793)) + (0.22 * m_6803)))));;
            i_6790 = i_6790 + 1; k_6792 = (k_6792 + 3);;
        }
    }

    fn f_T_946_0(&self, h_6804: [f64; 3], x_6805: i64, y_6806: i64) -> Arr<f64> {
        let mut l_6807: f64 = f64::NAN;
        let mut m_6808: f64 = f64::NAN;
        let mut r_6809: Arr<f64> = <Arr<f64>>::u();
        let mut q_6810: f64 = f64::NAN;
        let mut h_2_9658: [f64; 3] = <[f64; 3]>::u();
        l_6807 = (self.f_lan_943_0(x_6805, y_6806) * self.g_G0_6280.r().wm_.get());
        m_6808 = (self.f_stv_944_0(x_6805, y_6806) * self.g_G0_6280.r().fire_.get());
        r_6809 = self.g_G0_6280.r().lr_.get();
        q_6810 = (self.g_G0_6280.r().fl_.get() * 0.16);
        h_2_9658 = self.f_C_1_0(h_6804);;
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (h_2_9658[0] * ((((r_6809.get(0) / 200.0) + q_6810) + (0.74 * l_6807)) + (0.8 * m_6808))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9658[1] * ((((r_6809.get(1) / 200.0) + q_6810) + (0.56 * l_6807)) + (0.46 * m_6808))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9658[2] * ((((r_6809.get(2) / 200.0) + q_6810) + (0.32 * l_6807)) + (0.22 * m_6808))))) | i32i(0)) as f64)]);
    }

    fn f_porthole_954(&self, G_6839: &R<S10>) {
        let mut g_6840: Ta<f64> = <Ta<f64>>::u();
        let mut f_6841: Ta<u8> = <Ta<u8>>::u();
        let mut x_6842: i64 = 0;
        let mut y_6843: i64 = 0;
        let mut i_6844: i64 = 0;
        let mut q_6845: f64 = f64::NAN;
        let mut c_6846: Arr<f64> = <Arr<f64>>::u();
        let mut L_6847: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wh_6848: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6849: f64 = f64::NAN;
        let mut s_6850: f64 = f64::NAN;
        let mut n_6851: f64 = f64::NAN;
        let mut k_6852: i64 = 0;
        let mut fr_6853: f64 = f64::NAN;
        let mut ln_6854: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9701: f64 = f64::NAN;
        let mut x_3_9703: i64 = 0;
        let mut q_3_9705: f64 = f64::NAN;
        let mut n_3_9708: f64 = f64::NAN;
        let mut i_3_9710: i64 = 0;
        let mut i_4_9711: i64 = 0;
        let mut k_3_9713: i64 = 0;
        let mut k_4_9714: i64 = 0;
        g_6840 = G_6839.g_.get();
        f_6841 = self.g_fb_5.clone();
        L_6847 = Arr::<Arr<f64>>::of(vec![self.f_O_919([168.0, 220.0, 140.0], 0.1, f64::NAN), self.f_O_919([116.0, 192.0, 140.0], 0.1, f64::NAN), self.f_O_919([76.0, 160.0, 136.0], 0.1, f64::NAN)]);
        wh_6848 = self.f_O_919([255.0, 255.0, 255.0], 0.1, f64::NAN);
        sn_6849 = self.f_clamp_2_0(((g_6840.get(4) * 1.3) - 0.1), 0, 1);
        s_6850 = self.g_ST_6279.r().swy_.get();
        fr_6853 = G_6839.frost_.get();
        ln_6854 = self.f_mix_4(&G_6839.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);
        if (sn_6849 > 0.0) {
            {  let t0 = self.f_mix_4(&L_6847.get(0), &wh_6848, sn_6849); L_6847.set(0, t0); };
            {  let t1 = self.f_mix_4(&L_6847.get(1), &wh_6848, (sn_6849 * 0.4)); L_6847.set(1, t1); };
        }
        y_6843 = (21 - 6);;
        'l1: while (y_6843 < (21 + 7)) {
            x_6842 = (119 - 6);;
            'l2: while (x_6842 < (119 + 7)) {
                'c2: {
                    q_6845 = self.f_hyp_901_0((x_6842 - 119), (y_6843 - 21));;
                    if (q_6845 > 6.5) {
                        break 'c2;
                    }
                    c_6846 = self.f_mix_4(&G_6839.s0_.get(), &G_6839.s1_.get(), ((((y_6843 - 21) + 7) as f64) / 13.0));;
                    n_6851 = (((self.f_vn_905((((x_6842 as f64) + s_6850) / 3.4), (((y_6843 as f64) + (s_6850 * 0.3)) / 2.1), 88, f64::NAN) * 0.75) + (((y_6843 - 21) as f64) * 0.05)) + (((x_6842 - 119) as f64) * 0.03));;
                    if (n_6851 > 0.38) {
                        c_6846 = self.f_mix_4(&L_6847.get((if (n_6851 > 0.62) { 2 } else { (if (n_6851 > 0.48) { 1 } else { 0 }) })), &G_6839.s1_.get(), (g_6840.get(6) * 0.7));;
                    }
                    if ((fr_6853 > 0.02) && ((q_6845 + ((self.f_vn_905(((x_6842 as f64) / 1.7), ((y_6843 as f64) / 1.7), 55, f64::NAN) - 0.5) * 3.0)) > (6.6 - (fr_6853 * 3.0)))) {
                        c_6846 = self.f_mix_4(&c_6846, &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 - (0.25 * G_6839.ni_.get())));;
                    }
                    i_6844 = (((y_6843 * 128) + x_6842) * 3);;
                    f_6841.set(i_6844, c_6846.get(0));;
                    f_6841.set((i_6844 + 1), c_6846.get(1));;
                    f_6841.set((i_6844 + 2), c_6846.get(2));;
                }
                x_6842 = x_6842 + 1;
            }
            y_6843 = y_6843 + 1;
        }
        if (sn_6849 > 0.2) {
            i_3_9710 = 0;;
            'l3: while (i_3_9710 < 9) {
                k_6852 = i64f(m::round(((sn_6849 * 2.6) * (0.7 + (0.4 * self.f_hsh_900_1(i_3_9710))))));;
                if (k_6852 > 0) {
                    self.f_vl_619_0((115 + i_3_9710), (((21 + 6) - k_6852) + (if ((i_3_9710 < 1) || (i_3_9710 > 7)) { (-1) } else { 0 })), k_6852, &wh_6848, f64::NAN);
                }
                i_3_9710 = i_3_9710 + 1;
            }
        }
        q_3_9705 = self.f_clamp_2_0(((g_6840.get(1) * 1.2) + (g_6840.get(12) * 0.6)), 0, 1);;
        if (q_3_9705 > 0.1) {
            i_4_9711 = 0;;
            'l4: while (i_4_9711 < 6) {
                'c4: {
                    if (self.f_hsh_900_1((i_4_9711 * 5)) > q_3_9705) {
                        break 'c4;
                    }
                    n_3_9708 = (((self.g_TT_6276.get() * (0.16 + (0.24 * self.f_hsh_900_1((i_4_9711 * 3))))) * (1.0 + g_6840.get(3))) + self.f_hsh_900_1(i_4_9711));;
                    k_3_9713 = i64f(m::floor(n_3_9708));;
                    n_3_9708 = (n_3_9708 - (k_3_9713 as f64));;
                    x_3_9703 = ((119 - 5) + i64f(m::round((self.f_hsh_900_1(((i_4_9711 * 7) + k_3_9713)) * 10.0))));;
                    y_2_9701 = (((21 - 6) as f64) + (n_3_9708 * 13.0));;
                    k_4_9714 = 0;;
                    'l5: while (k_4_9714 < 4) {
                        if (self.f_hyp_901_2((x_3_9703 - 119), ((y_2_9701 - (k_4_9714 as f64)) - 21.0)) < 6.0) {
                            self.f_px_616_1(x_3_9703, (y_2_9701 - (k_4_9714 as f64)), &(if (k_4_9714 != 0) { ln_6854.clone() } else { Arr::of(vec![255.0, 255.0, 255.0]) }), (if (k_4_9714 != 0) { (0.55 - ((k_4_9714 as f64) * 0.12)) } else { 0.95 }));
                        }
                        k_4_9714 = k_4_9714 + 1;
                    }
                }
                i_4_9711 = i_4_9711 + 1;
            }
        }
        self.f_vl_619_0(119, (21 - 6), 13, &self.f_T_946_0([232.0, 176.0, 148.0], 119, 21), f64::NAN);
    }

    fn f_boards_963(&self, G_6955: &R<S10>) {
        let mut g_6956: Ta<f64> = <Ta<f64>>::u();
        let mut x_6957: i64 = 0;
        let mut y_6958: i64 = 0;
        let mut q_6959: f64 = f64::NAN;
        let mut a_6960: f64 = f64::NAN;
        let mut s_6961: f64 = f64::NAN;
        let mut c_6962: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6963: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6964: Arr<f64> = <Arr<f64>>::u();
        let mut h_6965: f64 = f64::NAN;
        let mut i_6966: i64 = 0;
        let mut y_3_9752: f64 = f64::NAN;
        let mut x_3_9754: i64 = 0;
        let mut x_4_9755: f64 = f64::NAN;
        let mut q_3_9757: f64 = f64::NAN;
        let mut q_4_9758: i64 = 0;
        g_6956 = G_6955.g_.get();
        a_6960 = self.g_ST_6279.r().wet_.get();
        s_6961 = G_6955.dsn_.get();
        c_6962 = self.f_mix_4(&self.f_mix_4(&G_6955.s0_.get(), &G_6955.s1_.get(), 0.7), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12);
        wh_6963 = self.f_T_946_0([255.0, 255.0, 255.0], 60, 48);
        w2_6964 = self.f_T_946_0([212.0, 224.0, 248.0], 60, 50);
        h_6965 = G_6955.hl_.get();
        if (a_6960 > 0.05) {
            y_6958 = 50;;
            'l1: while (y_6958 < 56) {
                x_6957 = 10;;
                'l2: while (x_6957 < 91) {
                    q_6959 = (self.f_vn_905(((x_6957 as f64) / 9.0), ((y_6958 as f64) / 2.2), 91, f64::NAN) + (((y_6958 - 50) as f64) * 0.09));;
                    if (q_6959 < (a_6960 * 0.62)) {
                        self.f_px_616_2(x_6957, y_6958, &c_6962, (if (q_6959 < ((a_6960 * 0.62) - 0.07)) { 0.72 } else { 0.4 }));
                    }
                    x_6957 = x_6957 + 1;
                }
                y_6958 = y_6958 + 1;
            }
        }
        if (s_6961 > 0.05) {
            x_3_9754 = 10;;
            'l3: while (x_3_9754 < 91) {
                q_3_9757 = (((s_6961 * 5.4) * (self.f_vn_905(((x_3_9754 as f64) / 11.0), 1.0, 37, f64::NAN) - 0.12)) + (s_6961 * 0.6));;
                q_4_9758 = i64f(m::round(q_3_9757));;
                if (q_4_9758 > 0) {
                    self.f_vl_619_0(x_3_9754, 50, q_4_9758, &wh_6963, f64::NAN);
                    self.f_px_616_2(x_3_9754, (50 + q_4_9758), &w2_6964, f64::NAN);
                }
                x_3_9754 = x_3_9754 + 1;
            }
        }
        if (h_6965 > 0.03) {
            i_6966 = 0;;
            'l4: while (i_6966 < 46) {
                'c4: {
                    if (self.f_hsh_900_0(((i_6966 as f64) * 2.3)) > h_6965) {
                        break 'c4;
                    }
                    x_4_9755 = (10.0 + (self.f_hsh_900_0(((i_6966 as f64) * 5.9)) * 80.0));;
                    y_3_9752 = (50.0 + (m::pow(self.f_hsh_900_0(((i_6966 as f64) * 8.3)), 2.4) * 11.0));;
                    self.f_gp_902_0(x_4_9755, y_3_9752, 2, 2, &(if ((i_6966 % 3) != 0) { wh_6963.clone() } else { w2_6964.clone() }), f64::NAN);
                    self.f_gp_902_0(x_4_9755, (y_3_9752 + 2.0), 2, 1, &Arr::of(vec![140.0, 100.0, 116.0]), 0.35);
                }
                i_6966 = i_6966 + 1;
            }
        }
    }

    fn f_creep_969(&self, G_7000: &R<S10>) {
        let mut a_7001: f64 = f64::NAN;
        let mut i_7002: i64 = 0;
        let mut x_7003: i64 = 0;
        let mut q_7004: f64 = f64::NAN;
        let mut y_7005: i64 = 0;
        a_7001 = self.f_clamp_2_0(((G_7000.g_.r().get(6) * 1.3) - 0.35), 0, 1);
        if (a_7001 < 0.03) {
            return;
        }
        i_7002 = 0;;
        'l1: while (i_7002 < 3) {
            x_7003 = 10;;
            'l2: while (x_7003 < 91) {
                q_7004 = (m::sin(((((x_7003 as f64) + (self.g_TT_6276.get() * ((3 + i_7002) as f64))) * 0.06) + ((i_7002 as f64) * 2.2))) + (0.5 * m::sin(((((x_7003 as f64) - (self.g_TT_6276.get() * 2.0)) * 0.13) + (i_7002 as f64)))));;
                if (q_7004 > (-0.2)) {
                    y_7005 = (((50 - 3) + (i_7002 * 2)) + (if (m::sin(((((x_7003 as f64) * 0.07) + ((i_7002 * 2) as f64)) + (self.g_TT_6276.get() * 0.2))) > 0.0) { 1 } else { 0 }));;
                    self.f_vl_619_0(x_7003, y_7005, (if (q_7004 > 0.6) { 3 } else { 2 }), &G_7000.fogc_.get(), (a_7001 * self.f_clamp_2_2(((q_7004 + 0.2) * 0.42), 0, 0.5)));
                }
                x_7003 = x_7003 + 1;
            }
            i_7002 = i_7002 + 1;
        }
    }

    fn f_pail_960(&self, G_6906: &R<S10>) {
        let mut r_6907: f64 = f64::NAN;
        let mut i_6908: i64 = 0;
        let mut q_6909: f64 = f64::NAN;
        let mut x_6910: i64 = 0;
        let mut y_6911: f64 = f64::NAN;
        let mut c_6912: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6913: Arr<f64> = <Arr<f64>>::u();
        r_6907 = self.f_clamp_2_0((G_6906.g_.r().get(1) * 1.6), 0, 1);
        x_6910 = 40;
        c_6912 = self.f_T_946_0([168.0, 188.0, 208.0], 40, 51);
        c1_6913 = self.f_T_946_0([220.0, 232.0, 244.0], 40, 51);
        self.f_rect_617(36.0, 50.0, 8.0, 5.0, &c_6912, f64::NAN);
        self.f_vl_619_0(36, 50, 5, &c1_6913, f64::NAN);
        self.f_hl_618_0(35, 49, 10, &c1_6913, f64::NAN);
        self.f_hl_618_0(37, 55, 6, &self.f_T_946_0([128.0, 148.0, 176.0], 40, 51), f64::NAN);
        if (self.g_ST_6279.r().wet_.get() > 0.1) {
            self.f_hl_618_0(36, 49, 8, &self.f_mix_4(&G_6906.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), f64::NAN);
        }
        if (r_6907 < 0.1) {
            return;
        }
        i_6908 = 0;;
        'l1: while (i_6908 < (if (G_6906.g_.r().get(3) > 0.5) { 2 } else { 1 })) {
            q_6909 = ((self.g_TT_6276.get() * (0.8 + (G_6906.g_.r().get(3) * 0.9))) + ((i_6908 as f64) * 0.5));;
            q_6909 = (q_6909 - (i64f(m::floor(q_6909)) as f64));;
            if (q_6909 < 0.55) {
                self.f_rect_617((x_6910 as f64), (5.0 + (((43.0 * q_6909) * q_6909) / 0.3)), 1.0, 3.0, &Arr::of(vec![240.0, 250.0, 255.0]), f64::NAN);
            } else {
                if (q_6909 < 0.8) {
                    y_6911 = (47.0 - (m::sin(((q_6909 - 0.55) * 12.0)) * 2.0));;
                    self.f_gp_902_0((((x_6910 - 1) as f64) - ((q_6909 - 0.55) * 14.0)), y_6911, 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    self.f_gp_902_0((((x_6910 + 1) as f64) + ((q_6909 - 0.55) * 14.0)), y_6911, 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                }
            }
            i_6908 = i_6908 + 1;
        }
    }

    fn f_dapple_962(&self, G_6930: &R<S10>) {
        let mut g_6931: Ta<f64> = <Ta<f64>>::u();
        let mut f_6932: Ta<u8> = <Ta<u8>>::u();
        let mut s_6933: f64 = f64::NAN;
        let mut x_6934: i64 = 0;
        let mut y_6935: i64 = 0;
        let mut i_6936: i64 = 0;
        let mut z_6937: i64 = 0;
        let mut v_6938: i64 = 0;
        let mut c_6939: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6940: f64 = f64::NAN;
        let mut c1_6941: f64 = f64::NAN;
        let mut c2_6942: f64 = f64::NAN;
        let mut s1_6943: f64 = f64::NAN;
        let mut s2_6944: f64 = f64::NAN;
        let mut w_6945: f64 = f64::NAN;
        let mut u_6946: f64 = f64::NAN;
        let mut a_6947: f64 = f64::NAN;
        let mut r_6948: f64 = f64::NAN;
        let mut i1_6949: f64 = f64::NAN;
        let mut sx_6950: i64 = 0;
        let mut k_6951: f64 = f64::NAN;
        let mut pw_6952: f64 = f64::NAN;
        let mut dn_6953: f64 = f64::NAN;
        let mut lo_6954: f64 = f64::NAN;
        let mut i1_2_9745: f64 = f64::NAN;
        let mut v_2_9747: f64 = f64::NAN;
        let mut v_3_9748: f64 = f64::NAN;
        let mut v_4_9749: f64 = f64::NAN;
        g_6931 = G_6930.g_.get();
        f_6932 = self.g_fb_5.clone();
        s_6933 = (((self.f_clamp_2_0((g_6931.get(0) - (g_6931.get(9) * 0.2)), 0, 1) * self.f_lerp_3_0(self.f_lerp_3_0(0.27, 0.5, G_6930.du_.get()), 0.42, G_6930.ni_.get())) + (0.1 * (1.0 - g_6931.get(0)))) + (G_6930.fl_.get() * 0.2));
        c_6939 = G_6930.bm_.get();
        c0_6940 = (c_6939.get(0) / 255.0);
        c1_6941 = (c_6939.get(1) / 255.0);
        c2_6942 = (c_6939.get(2) / 255.0);
        s1_6943 = self.g_ST_6279.r().dp_.get();
        s2_6944 = ((-(self.g_ST_6279.r().dp_.get())) * 0.6);
        w_6945 = (self.g_ST_6279.r().swy_.get() * 1.5);
        sx_6950 = (if (G_6930.ni_.get() > 0.5) { 61 } else { 29 });
        pw_6952 = G_6930.pw_.get();
        dn_6953 = (0.2 * s_6933);
        lo_6954 = self.f_clamp_2_0((G_6930.du_.get() + (G_6930.ni_.get() * 0.6)), 0, 1);
        y_6935 = 6;;
        'l1: while (y_6935 < 64) {
            z_6937 = (y_6935 - 50);;
            if (z_6937 < 0) {
                k_6951 = 1.0;;
                r_6948 = ((14 + (i32f(((y_6935 as f64) * 0.42)) | i32i(0))) as f64);;
                a_6947 = (s_6933 * 0.55);;
            } else {
                k_6951 = (1.0 / (1.0 + (0.035 * (z_6937 as f64))));;
                r_6948 = ((2 + z_6937) as f64);;
                a_6947 = s_6933;;
            }
            x_6934 = (if (z_6937 < 0) { 91 } else { 0 });; i_6936 = (((y_6935 * 128) + x_6934) * 3);;
            'l2: while (x_6934 < 128) {
                'c2: {
                    if (((z_6937 < 0) && (x_6934 > 109)) && (((y_6935 > 32) && (x_6934 > 109)) || (self.f_hyp_901_0((x_6934 - 119), (y_6935 - 21)) < 7.0))) {
                        break 'c2;
                    }
                    u_6946 = ((if (z_6937 < 0) { (x_6934 as f64) } else { ((sx_6950 as f64) + (((x_6934 - sx_6950) as f64) * k_6951)) }) + 128.0);;
                    i1_6949 = ((u_6946 + s1_6943) + w_6945);;
                    v_6938 = (i32f(i1_6949) | i32i(0));;
                    i1_6949 = (i1_6949 - (v_6938 as f64));;
                    r_6948 = (r_6948 % 40.0);;
                    v_2_9747 = ((self.g_T1_6316.r().getf(((r_6948 * 256.0) + ((i32i(v_6938) & i32i(255)) as f64))) * (1.0 - i1_6949)) + (self.g_T1_6316.r().getf(((r_6948 * 256.0) + ((i32i((v_6938 + 1)) & i32i(255)) as f64))) * i1_6949));;
                    i1_2_9745 = (((u_6946 + s2_6944) + 900.0) + w_6945);;
                    self.g_k1_6368.set(((i32f(i1_2_9745) | i32i(0)) as f64));;
                    i1_2_9745 = (i1_2_9745 - self.g_k1_6368.get());;
                    v_3_9748 = ((v_2_9747 * 0.62) + (0.38 * ((self.g_T2_6317.r().getf(((r_6948 * 256.0) + ((i32f(self.g_k1_6368.get()) & i32i(255)) as f64))) * (1.0 - i1_2_9745)) + (self.g_T2_6317.r().getf(((r_6948 * 256.0) + ((i32f((self.g_k1_6368.get() + 1.0)) & i32i(255)) as f64))) * i1_2_9745))));;
                    v_4_9749 = self.f_clamp_2_0(((v_3_9748 - 0.44) * 6.5), 0, 1);;
                    if ((lo_6954 > 0.1) && (z_6937 >= 0)) {
                        self.g_k1_6368.set((u_6946 - 128.0));;
                        if ((self.g_k1_6368.get() < 9.0) || (self.g_k1_6368.get() > 94.0)) {
                            v_4_9749 = (v_4_9749 * 0.3);;
                        } else {
                            if ((self.g_k1_6368.get() % 14.4) > 12.0) {
                                v_4_9749 = (v_4_9749 * (1.0 - (0.75 * lo_6954)));;
                            }
                        }
                    }
                    if (pw_6952 > 0.02) {
                        v_4_9749 = (v_4_9749 * ((1.0 - pw_6952) + (pw_6952 * self.f_clamp_2_2((1.7 - (m::abs(((x_6934 as f64) - G_6930.pool_.get())) / 13.0)), 0, 1.2))));;
                    }
                    self.g_q1_6369.set((1.0 - (dn_6953 * (1.0 - v_4_9749))));;
                    v_4_9749 = (v_4_9749 * a_6947);;
                    f_6932.set(i_6936, m::min(255.0, ((f_6932.geti(i_6936) as f64) * (self.g_q1_6369.get() + (v_4_9749 * c0_6940)))));;
                    f_6932.set((i_6936 + 1), m::min(255.0, ((f_6932.geti((i_6936 + 1)) as f64) * (self.g_q1_6369.get() + (v_4_9749 * c1_6941)))));;
                    f_6932.set((i_6936 + 2), m::min(255.0, ((f_6932.geti((i_6936 + 2)) as f64) * (self.g_q1_6369.get() + (v_4_9749 * c2_6942)))));;
                }
                x_6934 = x_6934 + 1; i_6936 = (i_6936 + 3);;
            }
            y_6935 = y_6935 + 1;
        }
    }

    fn f_runnels_968(&self, G_6993: &R<S10>) {
        let mut a_6994: f64 = f64::NAN;
        let mut i_6995: i64 = 0;
        let mut y_6996: i64 = 0;
        let mut q_6997: f64 = f64::NAN;
        let mut x_6998: i64 = 0;
        let mut c_6999: Arr<f64> = <Arr<f64>>::u();
        a_6994 = self.f_clamp_2_0(((G_6993.g_.r().get(1) * 1.5) - 0.6), 0, 1);
        c_6999 = self.f_mix_4(&G_6993.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        if (a_6994 < 0.04) {
            return;
        }
        i_6995 = 0;;
        'l1: while (i_6995 < 4) {
            y_6996 = 4;;
            'l2: while (y_6996 < 58) {
                q_6997 = (m::sin(((((y_6996 as f64) * 0.36) - (self.g_TT_6276.get() * 9.0)) + ((i_6995 as f64) * 2.4))) + (0.5 * m::sin(((((y_6996 as f64) * 0.17) - (self.g_TT_6276.get() * 5.0)) + (i_6995 as f64)))));;
                if (q_6997 > 0.35) {
                    x_6998 = ((95 + (i_6995 * 4)) + i64f(m::round(((1.4 * m::sin((((y_6996 as f64) * 0.09) + 0.4))) + (0.8 * m::sin((((y_6996 as f64) * 0.3) + (i_6995 as f64))))))));;
                    self.f_px_616_2(x_6998, y_6996, &c_6999, (a_6994 * 0.75));
                }
                y_6996 = y_6996 + 1;
            }
            i_6995 = i_6995 + 1;
        }
    }

    fn f_icicles_967(&self, G_6987: &R<S10>) {
        let mut a_6988: f64 = f64::NAN;
        let mut i_6989: i64 = 0;
        let mut x_6990: i64 = 0;
        let mut h_6991: i64 = 0;
        let mut c_6992: Arr<f64> = <Arr<f64>>::u();
        a_6988 = G_6987.ice_.get();
        if (a_6988 < 0.04) {
            return;
        }
        i_6989 = 0;;
        'l1: while (i_6989 < 16) {
            'c1: {
                x_6990 = (12 + (i_6989 * 5));;
                h_6991 = i64f(m::round((a_6988 * (1.4 + (3.4 * self.f_hsh_900_0(((i_6989 as f64) * 4.7)))))));;
                if ((h_6991 < 1) || (x_6990 > 66)) {
                    break 'c1;
                }
                c_6992 = self.f_mix_4(&G_6987.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);;
                self.f_vl_619_0(x_6990, 4, h_6991, &c_6992, f64::NAN);
                if (h_6991 > 2) {
                    self.f_vl_619_0((x_6990 + 1), 4, (h_6991 - 2), &self.f_mix_4(&c_6992, &G_6987.s0_.get(), 0.3), f64::NAN);
                }
            }
            i_6989 = i_6989 + 1;
        }
    }

    fn f_steam_958(&self, x_6888: i64, y_6889: i64, n_6890: i64, a_6891: f64, s_6892: f64) {
        let mut i_6893: i64 = 0;
        let mut u_6894: f64 = f64::NAN;
        if (a_6891 < 0.05) {
            return;
        }
        i_6893 = 0;;
        'l1: while (i_6893 < n_6890) {
            u_6894 = (((i_6893 as f64) + ((self.g_TT_6276.get() * 2.2) % 1.0)) / (n_6890 as f64));;
            self.f_gp_902_0(((x_6888 as f64) + (m::sin(((self.g_TT_6276.get() * 1.6) - ((i_6893 as f64) * 0.9))) * (0.4 + (u_6894 * 1.6)))), ((y_6889 as f64) - (((u_6894 * (n_6890 as f64)) * s_6892) * 0.8)), (if ((u_6894 > 0.35) && (u_6894 < 0.8)) { 2 } else { 1 }), 1, &Arr::of(vec![255.0, 255.0, 255.0]), ((a_6891 * (1.0 - u_6894)) * 0.8));
            i_6893 = i_6893 + 1;
        }
    }

    fn f_fire_957(&self, G_6877: &R<S10>) {
        let mut a_6878: f64 = f64::NAN;
        let mut i_6879: i64 = 0;
        let mut h_6880: f64 = f64::NAN;
        let mut x_6881: i64 = 0;
        let mut f_6882: f64 = f64::NAN;
        let mut t_6883: f64 = f64::NAN;
        let mut c_6884: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6885: Arr<f64> = <Arr<f64>>::u();
        let mut d_6886: Arr<f64> = <Arr<f64>>::u();
        let mut u_6887: i64 = 0;
        a_6878 = G_6877.fire0_.get();
        x_6881 = 115;
        f_6882 = self.f_clamp_2_2(a_6878, 0, 1.2);
        t_6883 = self.g_TT_6276.get();
        self.f_rect_617((x_6881 as f64), 46.0, 8.0, 5.0, &self.f_mix_4(&Arr::of(vec![76.0, 52.0, 72.0]), &Arr::of(vec![232.0, 96.0, 56.0]), self.f_clamp_2_2((f_6882 * 0.75), 0, 0.75)), f64::NAN);
        self.f_hl_618_0(x_6881, 50, 8, &self.f_mix_4(&Arr::of(vec![108.0, 64.0, 72.0]), &Arr::of(vec![255.0, 176.0, 72.0]), self.f_clamp_2_0((f_6882 * 1.4), 0, 1)), f64::NAN);
        i_6879 = 0;;
        'l1: while (i_6879 < 8) {
            h_6880 = (f_6882 * ((2.2 + (1.5 * m::sin(((t_6883 * 3.1) + ((i_6879 as f64) * 1.9))))) + (0.9 * m::sin(((t_6883 * 5.3) - ((i_6879 as f64) * 2.7))))));;
            if (h_6880 > 0.6) {
                self.f_vl_619_0((x_6881 + i_6879), (51 - 5.min(i64f(m::round(h_6880)))), 5.min(i64f(m::round(h_6880))), &(if ((i_6879 % 3) != 0) { Arr::of(vec![255.0, 184.0, 72.0]) } else { Arr::of(vec![255.0, 140.0, 64.0]) }), f64::NAN);
            }
            if (h_6880 > 2.4) {
                self.f_vl_619_0((x_6881 + i_6879), (50 - 2.min(i64f(m::round((h_6880 * 0.4))))), 3.min((i64f(m::round((h_6880 * 0.4))) + 1)), &Arr::of(vec![255.0, 240.0, 160.0]), f64::NAN);
            }
            i_6879 = i_6879 + 1;
        }
        self.f_lite_904_2(119, 49, 13, 9, (f_6882 * 0.3), 1, 0.5, 0.2);
        self.f_lite_904_2(116, 57, 18, 4, (f_6882 * 0.2), 1, 0.55, 0.22);
        c_6884 = self.f_T_946_0([232.0, 120.0, 100.0], 113, 36);
        c1_6885 = self.f_T_946_0([255.0, 176.0, 156.0], 113, 36);
        d_6886 = self.f_T_946_0([168.0, 80.0, 92.0], 113, 36);
        u_6887 = (if ((m::sin((t_6883 * 9.0)) > 0.6) && (f_6882 > 0.75)) { 1 } else { 0 });
        self.f_rect_617(111.0, 38.0, 7.0, 4.0, &c_6884, f64::NAN);
        self.f_hl_618_0(112, 37, 5, &c1_6885, f64::NAN);
        self.f_vl_619_0(111, 38, 3, &c1_6885, f64::NAN);
        self.f_hl_618_0(111, 41, 7, &d_6886, f64::NAN);
        self.f_px_616_2(114, (36 - u_6887), &d_6886, f64::NAN);
        self.f_rect_617(109.0, 38.0, 2.0, 1.0, &c_6884, f64::NAN);
        self.f_px_616_2(110, 39, &c_6884, f64::NAN);
        self.f_lb_903_0(112, 36, 113, 34, &d_6886, 1);
        self.f_hl_618_0(113, 34, 3, &d_6886, f64::NAN);
        self.f_lb_903_0(116, 34, 117, 36, &d_6886, 1);
        self.f_steam_958(108, 37, 9, self.f_clamp_2_2(((f_6882 * 1.1) - 0.2), 0, 0.85), 1.5);
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_book_959(&self, G_6895: &R<S10>) {
        let mut w_6896: f64 = f64::NAN;
        let mut c_6897: Arr<f64> = <Arr<f64>>::u();
        let mut d_6898: Arr<f64> = <Arr<f64>>::u();
        let mut k_6899: Arr<f64> = <Arr<f64>>::u();
        let mut q_6900: f64 = f64::NAN;
        let mut e_6901: f64 = f64::NAN;
        let mut h_6902: f64 = f64::NAN;
        let mut n_6903: i64 = 0;
        let mut z_6904: i64 = 0;
        let mut y_6905: i64 = 0;
        let mut q_2_9724: f64 = f64::NAN;
        w_6896 = self.f_clamp_2_0(((G_6895.g_.r().get(10) * 1.3) - 0.35), 0, 1);
        c_6897 = self.f_T_946_0([255.0, 252.0, 244.0], 64, 57);
        d_6898 = self.f_T_946_0([220.0, 192.0, 200.0], 64, 57);
        k_6899 = self.f_T_946_0([76.0, 120.0, 184.0], 64, 57);
        self.f_rect_617(56.0, 56.0, 15.0, 3.0, &k_6899, f64::NAN);
        self.f_rect_617(57.0, 55.0, 6.0, 3.0, &c_6897, f64::NAN);
        self.f_rect_617(64.0, 55.0, 6.0, 3.0, &c_6897, f64::NAN);
        self.f_vl_619_0(63, 56, 2, &d_6898, f64::NAN);
        self.f_hl_618_0(58, 56, 4, &d_6898, f64::NAN);
        self.f_hl_618_0(65, 56, 4, &d_6898, f64::NAN);
        if (w_6896 > 0.05) {
            q_6900 = (self.g_TT_6276.get() * 0.9);;
            q_6900 = (q_6900 - (i64f(m::floor(q_6900)) as f64));;
            q_2_9724 = self.f_smooth01_150(q_6900, 0.1, 0.9);;
            e_6901 = (m::cos((q_2_9724 * 3.141592653589793)) * 5.0);
            h_6902 = ((m::sin((q_2_9724 * 3.141592653589793)) * 3.4) * w_6896);
            n_6903 = 1.max(i64f(m::round(m::abs(e_6901))));
            z_6904 = 0;;
            'l1: while (z_6904 <= n_6903) {
                y_6905 = i64f(m::round((h_6902 * (0.35 + ((0.65 * (z_6904 as f64)) / (n_6903 as f64))))));;
                if (y_6905 > 0) {
                    self.f_vl_619_0((63 + (if (e_6901 < 0.0) { (-z_6904) } else { z_6904 })), (55 - y_6905), y_6905, &(if (z_6904 == n_6903) { d_6898.clone() } else { c_6897.clone() }), f64::NAN);
                }
                z_6904 = z_6904 + 1;
            }
        }
    }

    fn f_lb_903_3(&self, x0_6404: i64, y0_6405: i64, x1_6406: i64, y1_6407: f64, c_6408: &Arr<f64>, wd_6409: i64) {
        let mut n_6410: i64 = 0;
        let mut z_6411: i64 = 0;
        n_6410 = 1.max(i64f(m::round(m::max(((x1_6406 - x0_6404).abs() as f64), m::abs((y1_6407 - (y0_6405 as f64)))))));
        z_6411 = 0;
        'l1: while (z_6411 <= n_6410) {
            self.f_rect_617((i64f(m::round(((x0_6404 as f64) + ((((x1_6406 - x0_6404) * z_6411) as f64) / (n_6410 as f64))))) as f64), (i64f(m::round(((y0_6405 as f64) + (((y1_6407 - (y0_6405 as f64)) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (wd_6409 as f64), (wd_6409 as f64), &c_6408, f64::NAN);
            z_6411 = z_6411 + 1;
        }
    }

    fn f_lb_903_4(&self, x0_6404: i64, y0_6405: i64, x1_6406: f64, y1_6407: f64, c_6408: &Arr<f64>, wd_6409: i64) {
        let mut n_6410: i64 = 0;
        let mut z_6411: i64 = 0;
        n_6410 = 1.max(i64f(m::round(m::max(m::abs((x1_6406 - (x0_6404 as f64))), m::abs((y1_6407 - (y0_6405 as f64)))))));
        z_6411 = 0;
        'l1: while (z_6411 <= n_6410) {
            self.f_rect_617((i64f(m::round(((x0_6404 as f64) + (((x1_6406 - (x0_6404 as f64)) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (i64f(m::round(((y0_6405 as f64) + (((y1_6407 - (y0_6405 as f64)) * (z_6411 as f64)) / (n_6410 as f64))))) as f64), (wd_6409 as f64), (wd_6409 as f64), &c_6408, f64::NAN);
            z_6411 = z_6411 + 1;
        }
    }

    fn f_pads_961(&self, G_6914: &R<S10>) {
        let mut w_6915: f64 = f64::NAN;
        let mut g_6916: Ta<f64> = <Ta<f64>>::u();
        let mut S_6917: R<S17> = <R<S17>>::u();
        let mut L_6918: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wh_6919: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6920: f64 = f64::NAN;
        let mut n_6921: i64 = 0;
        let mut p_6922: f64 = f64::NAN;
        let mut i_6923: i64 = 0;
        let mut k_6924: f64 = f64::NAN;
        let mut b_6925: f64 = f64::NAN;
        let mut dr_6926: f64 = f64::NAN;
        let mut cc_6927: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut m_6928: i64 = 0;
        let mut hv_6929: f64 = f64::NAN;
        w_6915 = self.g_ST_6279.r().swy_.get();
        g_6916 = G_6914.g_.get();
        S_6917 = self.g_MS_6297.get();
        wh_6919 = self.f_T_946_0([255.0, 255.0, 255.0], 90, 20);
        sn_6920 = self.f_clamp_2_0(((g_6916.get(4) * 1.3) - 0.1), 0, 1);
        n_6921 = i64f(m::floor((self.g_TT_6276.get() / 8.0)));
        p_6922 = (self.g_TT_6276.get() - ((n_6921 * 8) as f64));
        L_6918 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_T_946_0([188.0, 232.0, 144.0], 90, 18), self.f_T_946_0([132.0, 204.0, 140.0], 90, 18), self.f_T_946_0([88.0, 172.0, 136.0], 90, 18), self.f_T_946_0([156.0, 220.0, 144.0], 90, 18)]);;
        cc_6927 = Arr::<Arr<f64>>::of(vec![L_6918.get(1), L_6918.get(4), L_6918.get(2)]);;
        i_6923 = 0;;
        'l1: while (i_6923 < 3) {
            k_6924 = (if (((n_6921 % 3) == i_6923) && (p_6922 > 2.0)) { (self.f_clamp_2_0(((p_6922 - 2.0) / 0.5), 0, 1) * (1.0 - self.f_clamp_2_0(((p_6922 - 3.0) / 5.0), 0, 1))) } else { 0.0 });;
            b_6925 = (sn_6920 * (1.0 - k_6924));;
            hv_6929 = (((sn_6920 * 1.6) * (1.0 - k_6924)) - ((((k_6924 * sn_6920) * 0.8) * m::sin((p_6922 * 6.0))) * m::exp(((-(p_6922 - 2.0)) * 0.9))));;
            {  let t0 = self.f_mix_4(&cc_6927.get(0), &wh_6919, b_6925); L_6918.set(1, t0); };
            {  let t1 = self.f_mix_4(&cc_6927.get(1), &wh_6919, (b_6925 * 0.6)); L_6918.set(4, t1); };
            {  let t2 = self.f_mix_4(&cc_6927.get(2), &wh_6919, (b_6925 * 0.35)); L_6918.set(2, t2); };
            if (i_6923 == 0) {
                self.f_lay_908(&S_6917.d[6].get(), (82.0 + (w_6915 * 0.7)), ((-3.0 + (hv_6929 * 0.5)) + ((m::sin((self.g_ST_6279.r().swp_.get() * 1.3)) * 0.4) * (0.4 + g_6916.get(10)))), &L_6918, 1.0);
            } else {
                if (i_6923 == 1) {
                    self.f_lb_903_3(94, 33, 88, (31.0 + hv_6929), &self.f_T_946_0([184.0, 132.0, 144.0], 90, 30), 2);
                    self.f_lay_908(&S_6917.d[7].get(), (81.0 + (w_6915 * 0.8)), ((25.0 - (w_6915 * 0.4)) + hv_6929), &L_6918, 1.0);
                } else {
                    self.f_lb_903_4(0, 25, (8.0 + (w_6915 * 0.3)), (22.0 + hv_6929), &self.f_T_946_0([184.0, 132.0, 144.0], 6, 24), 2);
                    self.f_lay_908(&S_6917.d[8].get(), (-3.0 + (w_6915 * 0.8)), ((12.0 - (w_6915 * 0.3)) + hv_6929), &L_6918, 1.0);
                }
            }
            if ((((k_6924 > 0.0) && (p_6922 > 2.0)) && (p_6922 < 4.0)) && (sn_6920 > 0.4)) {
                m_6928 = 0;;
                'l2: while (m_6928 < 10) {
                    dr_6926 = ((p_6922 - 2.0) - (self.f_hsh_900_1((m_6928 * 3)) * 0.25));;
                    if (dr_6926 > 0.0) {
                        self.f_gp_902_0(((vg(&([90.0, 83.0, 4.0]), i_6923) + ((m_6928 as f64) * 1.5)) + m::sin(((m_6928 * 7) as f64))), (vg(&([13.0, 35.0, 24.0]), i_6923) + ((dr_6926 * dr_6926) * 26.0)), (if (self.f_hsh_900_1(m_6928) > 0.4) { 2 } else { 1 }), (if (self.f_hsh_900_1((m_6928 * 5)) > 0.5) { 2 } else { 1 }), &wh_6919, self.f_clamp_2_3((4.0 - (dr_6926 * 2.4)), 0.0, 1.0));
                    }
                    m_6928 = m_6928 + 1;
                }
            }
            i_6923 = i_6923 + 1;
        }
    }

    fn f_chime_956(&self, G_6864: &R<S10>) {
        let mut i_6865: i64 = 0;
        let mut w_6866: f64 = f64::NAN;
        let mut a_6867: f64 = f64::NAN;
        let mut x_6868: i64 = 0;
        let mut y_6869: i64 = 0;
        let mut c_6870: Arr<f64> = <Arr<f64>>::u();
        let mut s_6871: f64 = f64::NAN;
        let mut wd_6872: Arr<f64> = <Arr<f64>>::u();
        let mut rp_6873: Arr<f64> = <Arr<f64>>::u();
        let mut j_6874: i64 = 0;
        let mut q_6875: Arr<f64> = <Arr<f64>>::u();
        let mut u_6876: i64 = 0;
        w_6866 = G_6864.g_.r().get(10);
        a_6867 = (self.g_ST_6279.r().lan_.get() * 0.8);
        x_6868 = (73 + i64f(m::round((a_6867 * 5.0))));
        y_6869 = 12;
        wd_6872 = self.f_T_946_0([216.0, 156.0, 132.0], 73, 14);
        rp_6873 = self.f_T_946_0([252.0, 228.0, 184.0], 73, 14);
        self.f_lb_903_0(73, 8, (x_6868 - 4), y_6869, &rp_6873, 1);
        self.f_lb_903_0(73, 8, (x_6868 + 4), y_6869, &rp_6873, 1);
        self.f_rect_617(((x_6868 - 6) as f64), (y_6869 as f64), 12.0, 1.0, &self.f_T_946_0([248.0, 200.0, 160.0], 73, 14), f64::NAN);
        self.f_rect_617(((x_6868 - 6) as f64), ((y_6869 + 1) as f64), 12.0, 1.0, &wd_6872, f64::NAN);
        i_6865 = 0;;
        'l1: while (i_6865 < 4) {
            s_6871 = self.g_ST_6279.r().ch_.r().get(i_6865);;
            c_6870 = self.f_T_946_0(self.g_CHC_6359.get(i_6865), 73, 16);;
            q_6875 = self.f_scl_5(&c_6870, 0.78);;
            j_6874 = 0;;
            'l2: while ((j_6874 as f64) < vg(&self.g_CHL_6360, i_6865)) {
                u_6876 = i64f(m::round(((((x_6868 - 5) + (i_6865 * 3)) as f64) + ((s_6871 * ((j_6874 + 1) as f64)) / 8.0))));
                self.f_px_616_2(u_6876, ((y_6869 + 3) + j_6874), &c_6870, f64::NAN);
                self.f_px_616_2((u_6876 + 1), ((y_6869 + 3) + j_6874), &q_6875, f64::NAN);
                j_6874 = j_6874 + 1;
            }
            self.f_px_616_2(((x_6868 - 5) + (i_6865 * 3)), (y_6869 + 2), &rp_6873, f64::NAN);
            i_6865 = i_6865 + 1;
        }
    }

    fn f_lantern_955(&self, G_6855: &R<S10>) {
        let mut a_6856: f64 = f64::NAN;
        let mut on_6857: f64 = f64::NAN;
        let mut y0_6858: i64 = 0;
        let mut x_6859: f64 = f64::NAN;
        let mut y_6860: f64 = f64::NAN;
        let mut k_6861: Arr<f64> = <Arr<f64>>::u();
        let mut k2_6862: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6863: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9715: i64 = 0;
        let mut y_2_9716: i64 = 0;
        a_6856 = self.g_ST_6279.r().lan_.get();
        on_6857 = self.f_clamp_2_0((G_6855.warm_.get() * 1.7), 0, 1);
        y0_6858 = 12;
        x_6859 = (84.0 + (m::sin(a_6856) * 6.0));
        y_6860 = ((y0_6858 as f64) + (m::cos(a_6856) * 3.0));
        k_6861 = self.f_T_946_0([108.0, 156.0, 180.0], 84, 24);
        k2_6862 = self.f_T_946_0([76.0, 116.0, 148.0], 84, 24);
        gl_6863 = self.f_mix_4(&self.f_T_946_0([255.0, 244.0, 216.0], 84, 24), &Arr::of(vec![255.0, 240.0, 160.0]), on_6857);
        self.f_lb_903_4(84, y0_6858, x_6859, y_6860, &self.f_T_946_0([252.0, 228.0, 184.0], 84, 24), 1);
        x_2_9715 = i64f(m::round(x_6859));;
        y_2_9716 = i64f(m::round(y_6860));;
        self.f_hl_618_0((x_2_9715 - 1), y_2_9716, 3, &k_6861, f64::NAN);
        self.f_hl_618_0((x_2_9715 - 2), (y_2_9716 + 1), 5, &k_6861, f64::NAN);
        self.f_rect_617(((x_2_9715 - 2) as f64), ((y_2_9716 + 2) as f64), 5.0, 5.0, &gl_6863, f64::NAN);
        self.f_rect_617(((x_2_9715 - 1) as f64), ((y_2_9716 + 3) as f64), 3.0, 3.0, &self.f_mix_4(&gl_6863, &Arr::of(vec![255.0, 255.0, 255.0]), (on_6857 * 0.6)), f64::NAN);
        self.f_vl_619_0((x_2_9715 - 3), (y_2_9716 + 2), 5, &k2_6862, f64::NAN);
        self.f_vl_619_0((x_2_9715 + 3), (y_2_9716 + 2), 5, &k2_6862, f64::NAN);
        self.f_hl_618_0((x_2_9715 - 3), (y_2_9716 + 7), 7, &k_6861, f64::NAN);
        if (on_6857 > 0.05) {
            self.f_lite_904_2(x_2_9715, (y_2_9716 + 4), 17, 14, (on_6857 * 0.45), 1, 0.72, 0.32);
        }
    }

    fn f_lan_943_1(&self, x_6781: f64, y_6782: f64) -> f64 {
        return self.f_clamp_2_4((1.12 - (self.f_hyp_901_1(((x_6781 - 84.0) * 0.85), ((y_6782 - 24.0) * 1.05)) / 66.0)), 0.1, 1);
    }

    fn f_stv_944_1(&self, x_6783: f64, y_6784: f64) -> f64 {
        let mut d_6785: f64 = f64::NAN;
        d_6785 = self.f_hyp_901_1((x_6783 - 116.0), ((y_6784 - 50.0) * 1.1));
        return (self.f_clamp_2_0((1.1 - (d_6785 / 46.0)), 0, 1) * (if (y_6784 > 51.0) { 1.0 } else { (if ((y_6784 > 38.0) && (x_6783 > 109.0)) { 0.9 } else { 0.6 }) }));
    }

    fn f_T_946_1(&self, h_6804: [f64; 3], x_6805: f64, y_6806: f64) -> Arr<f64> {
        let mut l_6807: f64 = f64::NAN;
        let mut m_6808: f64 = f64::NAN;
        let mut r_6809: Arr<f64> = <Arr<f64>>::u();
        let mut q_6810: f64 = f64::NAN;
        let mut h_2_9658: [f64; 3] = <[f64; 3]>::u();
        l_6807 = (self.f_lan_943_1(x_6805, y_6806) * self.g_G0_6280.r().wm_.get());
        m_6808 = (self.f_stv_944_1(x_6805, y_6806) * self.g_G0_6280.r().fire_.get());
        r_6809 = self.g_G0_6280.r().lr_.get();
        q_6810 = (self.g_G0_6280.r().fl_.get() * 0.16);
        h_2_9658 = self.f_C_1_0(h_6804);;
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (h_2_9658[0] * ((((r_6809.get(0) / 200.0) + q_6810) + (0.74 * l_6807)) + (0.8 * m_6808))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9658[1] * ((((r_6809.get(1) / 200.0) + q_6810) + (0.56 * l_6807)) + (0.46 * m_6808))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9658[2] * ((((r_6809.get(2) / 200.0) + q_6810) + (0.32 * l_6807)) + (0.22 * m_6808))))) | i32i(0)) as f64)]);
    }

    fn f_litter_964(&self, G_6967: &R<S10>) {
        let mut i_6968: i64 = 0;
        let mut l_6969: [f64; 3] = <[f64; 3]>::u();
        let mut z_6970: f64 = f64::NAN;
        let mut on_6971: bool = false;
        let mut x_6972: f64 = f64::NAN;
        let mut y_6973: f64 = f64::NAN;
        let mut u_6974: f64 = f64::NAN;
        let mut c_6975: Arr<f64> = <Arr<f64>>::u();
        let mut k_6976: f64 = f64::NAN;
        let mut k_2_9763: i64 = 0;
        let mut u_2_9766: f64 = f64::NAN;
        let mut x_2_9768: f64 = f64::NAN;
        let mut y_2_9770: f64 = f64::NAN;
        i_6968 = 0;;
        'l1: while (i_6968 < self.g_LRX_6371.len()) {
            'c1: {
                l_6969 = self.g_LRX_6371.get(i_6968);;
                z_6970 = self.g_ST_6279.r().lf_.r().get(i_6968);;
                on_6971 = (l_6969[2] < self.g_LAM_6373.dg(G_6967.page_.get()));;
                if self.g_FIRST_6278.get() {
                    z_6970 = ((if on_6971 { 1 } else { 0 }) as f64);;
                }
                k_6976 = ((0.3 + (self.f_hsh_900_1((i_6968 * 3)) * 0.15)) * (0.7 + (G_6967.g_.r().get(10) * 0.4)));;
                if (on_6971 && (z_6970 < 1.0)) {
                    z_6970 = m::min(1.0, (z_6970 + (self.g_DT_6277.get() * k_6976)));;
                } else {
                    if ((!on_6971 && (z_6970 >= 1.0)) || (z_6970 > 1.0)) {
                        z_6970 = (z_6970 + (self.g_DT_6277.get() * k_6976));;
                    }
                }
                if (z_6970 >= 2.0) {
                    z_6970 = 0.0;;
                }
                if ((!on_6971 && (z_6970 > 0.0)) && (z_6970 < 1.0)) {
                    z_6970 = m::min(1.0, (z_6970 + (self.g_DT_6277.get() * k_6976)));;
                }
                self.g_ST_6279.r().lf_.r().set(i_6968, z_6970);;
                if (z_6970 <= 0.0) {
                    break 'c1;
                }
                c_6975 = self.f_T_946_1(self.g_LCO_6372.get((i_6968 % 4)), l_6969[0], l_6969[1]);;
                if (z_6970 < 1.0) {
                    u_6974 = z_6970;;
                    x_6972 = ((l_6969[0] + ((1.0 - u_6974) * 26.0)) + ((m::sin(((u_6974 * 9.0) + (i_6968 as f64))) * 3.0) * (1.0 - u_6974)));;
                    y_6973 = self.f_lerp_3_2((-2), l_6969[1], (((u_6974 * u_6974) * 0.5) + (u_6974 * 0.5)));;
                    self.g_clip_6.y0_.set(4.0);;
                    self.f_leaf_965(x_6972, y_6973, (if (u_6974 > 0.94) { 0.0 } else { m::sin(((u_6974 * 13.0) + (i_6968 as f64))) }), &c_6975);
                    self.g_clip_6.y0_.set(0.0);;
                } else {
                    if (z_6970 > 1.0) {
                        u_2_9766 = (z_6970 - 1.0);;
                        x_2_9768 = (l_6969[0] - ((u_2_9766 * u_2_9766) * (l_6969[0] + 8.0)));;
                        y_2_9770 = (l_6969[1] - ((m::abs(m::sin((u_2_9766 * 9.0))) * 4.0) * u_2_9766));;
                        self.f_leaf_965(x_2_9768, y_2_9770, m::sin((u_2_9766 * 16.0)), &c_6975);
                    } else {
                        k_2_9763 = (if ((G_6967.g_.r().get(10) > 0.8) && (m::sin(((self.g_TT_6276.get() * 1.3) + ((i_6968 as f64) * 2.1))) > 0.8)) { 1 } else { 0 });;
                        self.f_leaf_965(l_6969[0], (l_6969[1] - (k_2_9763 as f64)), (if (k_2_9763 != 0) { 0.5 } else { ((if ((i_6968 % 2) != 0) { 0 } else { 1 }) as f64) }), &c_6975);
                    }
                }
            }
            i_6968 = i_6968 + 1;
        }
    }

    fn f_inside_986(&self, G_7091: &R<S10>) {
        self.f_relight_945(&self.g_ROOM_6338.get(), &G_7091);
        self.f_porthole_954(&G_7091);
        self.f_boards_963(&G_7091);
        self.f_creep_969(&G_7091);
        self.f_pail_960(&G_7091);
        self.f_relight_945(&self.g_FRONT_6339.get(), &G_7091);
        self.f_dapple_962(&G_7091);
        self.f_runnels_968(&G_7091);
        self.f_icicles_967(&G_7091);
        self.f_fire_957(&G_7091);
        self.f_book_959(&G_7091);
        self.f_steam_958(75, 54, 6, 0.6, 1.3);
        self.f_pads_961(&G_7091);
        self.f_chime_956(&G_7091);
        self.f_lantern_955(&G_7091);
        self.f_litter_964(&G_7091);
        if (G_7091.wm_.get() > 0.05) {
            self.f_lite_904_2(84, 40, 60, 32, (G_7091.wm_.get() * 0.18), 1, 0.66, 0.3);
        }
    }

    fn f_anon_974(&self, c_7048: &R<S7>, o_7049: &R<S0>) {
        let mut k_7050: R<S9> = <R<S9>>::u();
        let mut t_7051: f64 = f64::NAN;
        let mut dt_7052: f64 = f64::NAN;
        let mut st_7053: R<S6> = <R<S6>>::u();
        let mut first_7054: bool = false;
        let mut page_7055: Sym = Sym(0);
        let mut tn_7056: i64 = 0;
        let mut G_7057: R<S10> = <R<S10>>::u();
        k_7050 = self.f_wk_88(&c_7048, &o_7049);
        t_7051 = k_7050.t_.get();
        dt_7052 = k_7050.dt_.get();
        st_7053 = c_7048.st_.r().treeh_.get();
        first_7054 = !st_7053.clone().some();
        if first_7054 {
            st_7053 = { let t0 = c_7048.st_.get(); let t1 = self.f_newState_975(); t0.treeh_.set(t1.clone()); t1 };;
        }
        self.g_ST_6279.set(st_7053.clone());;
        self.g_TT_6276.set(t_7051);;
        self.g_DT_6277.set(dt_7052);;
        self.g_FIRST_6278.set(first_7054);;
        let _ = self.f_masses_914();
        if !self.g_FOR_6310.get().some() {
            self.f_forest0_927();
        }
        page_7055 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S20 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_7049.page_.get()); if t2.some() { t2 } else { (if k_7050.storm_.get() { Sym(85) } else { (if k_7050.snow_.get() { Sym(80) } else { (if k_7050.rain_.get() { Sym(84) } else { (if (o_7049.wind_.get() >= 19.0) { Sym(89) } else { (if k_7050.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_7056 = (if (o_7049.tod_.get() == Sym(134)) { 2 } else { (if (o_7049.tod_.get() == Sym(135)) { 1 } else { 0 }) });
        G_7057 = self.f_ease_981(page_7055, tn_7056, first_7054, dt_7052, t_7051);
        self.f_outside_985(&G_7057);
        self.f_noClip_19();
        if !self.g_ROOM_6338.get().some() {
            self.g_ROOM_6338.set(self.f_snap_942(947));;
            self.g_FRONT_6339.set(self.f_snap_942(953));;
        }
        self.f_inside_986(&G_7057);
    }

    fn f___frame_988(&self, op_7093: f64, t_7094: f64, dt_7095: f64, tod_7096: Sym, wx_7097: Sym, wind_7098: f64, page_7099: Sym, haze_7100: f64, lights_7101: bool, k_7102: f64, tt_7103: f64, p_7104: f64) {
        let mut o_7105: R<S0> = <R<S0>>::u();
        if (op_7093 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), treeh_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7105 = R::new(S0 { tod_: Cell::new(tod_7096), wx_: Cell::new(wx_7097), wind_: Cell::new(wind_7098), haze_: Cell::new(haze_7100), lights_: Cell::new(lights_7101), future_: Cell::new(wx_7097), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7099) });
        self.g___c_308.t_.set(t_7094);;
        self.g___c_308.dt_.set(dt_7095);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_974(&self.g___c_308, &o_7105);
        self.f_noClip_19();
    }

    fn f_anon_976(&self) -> R<S14> {
        return R::new(S14 { a_: Cell::new(1e-9), x_: Cell::new(1e-9), y_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), on_: Cell::new(false), k_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN) });
    }

    fn f_anon_977(&self, i_7058: f64) -> R<S14> {
        return { let t0: f64 = self.f_rR_135_0(9, 96); let t1: f64 = self.f_rR_135_0(4, 44); let t2: f64 = self.f_hsh_900_0((i_7058 * 1.7)); let t3: bool = false; let t4: f64 = 0.0; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), on_: Cell::new(t3), k_: Cell::new(t4), p_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_978(&self, i_7059: f64) -> R<S14> {
        return { let t0: f64 = self.f_hsh_900_0((i_7059 * 2.9)); let t1: f64 = (((9 + 3) as f64) + (self.f_hsh_900_0(i_7059) * 78.0)); let t2: f64 = (42.0 + (self.f_hsh_900_0((i_7059 * 3.0)) * 9.0)); let t3: bool = false; R::new(S14 { a_: Cell::new(f64::NAN), x_: Cell::new(t1), y_: Cell::new(t2), z_: Cell::new(f64::NAN), on_: Cell::new(t3), k_: Cell::new(f64::NAN), p_: Cell::new(t0) }) };
    }

    fn call0(&self, f_: u16, a0_: f64) -> R<S14> {
        match f_ {
            976 => self.f_anon_976(),
            977 => self.f_anon_977(a0_),
            978 => self.f_anon_978(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_lt_915(&self, u_6488: f64, v_6489: f64, d_6490: f64, n_6491: f64) -> i64 {
        return (if (d_6490 < (2.0 + (n_6491 * 2.0))) { 1 } else { (if (d_6490 < (4.0 + (n_6491 * 4.0))) { 2 } else { 3 }) });
    }

    fn f_anon_918(&self, u_6499: f64, v_6500: f64, d_6501: f64, n_6502: f64) -> f64 {
        return ((if (d_6501 < (1.0 + (n_6502 * 2.0))) { 1 } else { (if (d_6501 < (3.0 + (n_6502 * 3.0))) { 2 } else { 3 }) }) as f64);
    }

    fn f_lf_916(&self, u_6492: f64, v_6493: f64, d_6494: f64, n_6495: f64) -> i64 {
        return (if (n_6495 > 0.68) { 4 } else { (if (d_6494 < (1.0 + (n_6495 * 3.0))) { 1 } else { (if (d_6494 < (3.0 + (n_6495 * 4.0))) { 2 } else { 3 }) }) });
    }

    fn call1(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64, a3_: f64, a4_: f64) -> f64 {
        match f_ {
            915 => (self.f_lt_915(a0_, a1_, a2_, a3_) as f64),
            918 => self.f_anon_918(a0_, a1_, a2_, a3_),
            916 => (self.f_lf_916(a0_, a1_, a2_, a3_) as f64),
            _ => undef_fn(f_),
        }
    }

    fn f_paintRug_948(&self) {
        let mut x_6818: i64 = 0;
        let mut y_6819: i64 = 0;
        let mut q_6820: f64 = f64::NAN;
        y_6819 = 51;;
        'l1: while (y_6819 < 64) {
            x_6818 = 46;;
            'l2: while (x_6818 < 92) {
                q_6820 = self.f_hyp_901_1(((((x_6818 as f64) + 0.5) - 70.0) / 20.0), ((((y_6819 as f64) + 0.5) - 57.0) / 5.4));;
                if (q_6820 < 1.0) {
                    self.f_px_616_0(x_6818, y_6819, (if (q_6820 > 0.8) { [76.0, 148.0, 164.0] } else { (if (q_6820 > 0.64) { [252.0, 232.0, 200.0] } else { [236.0, 140.0, 124.0] }) }), f64::NAN);
                } else {
                    if ((q_6820 < 1.12) && (y_6819 > 57)) {
                        self.f_px_616_0(x_6818, y_6819, [200.0, 144.0, 132.0], f64::NAN);
                    }
                }
                x_6818 = x_6818 + 1;
            }
            y_6819 = y_6819 + 1;
        }
    }

    fn f_paintRoom_947(&self) {
        let mut x_6811: i64 = 0;
        let mut y_6812: i64 = 0;
        let mut c_6813: i64 = 0;
        let mut i_6814: i64 = 0;
        let mut q_6815: i64 = 0;
        let mut d_6816: i64 = 0;
        let mut BK_6817: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_2_9659: i64 = 0;
        let mut y_3_9660: i64 = 0;
        let mut y_4_9661: i64 = 0;
        let mut y_5_9662: i64 = 0;
        let mut y_6_9663: i64 = 0;
        let mut x_3_9665: i64 = 0;
        let mut x_4_9666: i64 = 0;
        let mut x_5_9667: i64 = 0;
        let mut x_6_9668: i64 = 0;
        let mut x_7_9669: i64 = 0;
        let mut x_8_9670: i64 = 0;
        let mut q_2_9671: f64 = f64::NAN;
        let mut q_3_9672: f64 = f64::NAN;
        let mut i_3_9674: f64 = f64::NAN;
        let mut c_3_9676: i64 = 0;
        BK_6817 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![232.0, 120.0, 108.0]), Arr::of(vec![104.0, 168.0, 200.0]), Arr::of(vec![240.0, 196.0, 104.0]), Arr::of(vec![140.0, 188.0, 140.0]), Arr::of(vec![192.0, 136.0, 184.0]), Arr::of(vec![240.0, 224.0, 196.0])]);
        y_6812 = 0;;
        'l1: while (y_6812 < 4) {
            x_6811 = 0;;
            'l2: while (x_6811 < 128) {
                self.f_px_616_0(x_6811, y_6812, (if (y_6812 == 3) { (if ((x_6811 % 6) < 3) { [140.0, 164.0, 192.0] } else { [164.0, 188.0, 212.0] }) } else { (if ((x_6811 % 6) < 1) { [156.0, 180.0, 204.0] } else { (if ((x_6811 % 6) < 4) { [192.0, 212.0, 228.0] } else { [176.0, 200.0, 220.0] }) }) }), f64::NAN);
                x_6811 = x_6811 + 1;
            }
            y_6812 = y_6812 + 1;
        }
        self.f_hl_618_0(0, 0, 128, &Arr::of(vec![168.0, 136.0, 124.0]), f64::NAN);
        y_2_9659 = 4;;
        'l3: while (y_2_9659 < 50) {
            x_3_9665 = 0;;
            'l4: while (x_3_9665 < 10) {
                self.f_px_616_0(x_3_9665, y_2_9659, (if (x_3_9665 == 9) { [244.0, 196.0, 160.0] } else { (if (x_3_9665 == 8) { [224.0, 164.0, 140.0] } else { (if ((x_3_9665 % 4) == 3) { [184.0, 120.0, 116.0] } else { [212.0, 148.0, 132.0] }) }) }), f64::NAN);
                x_3_9665 = x_3_9665 + 1;
            }
            y_2_9659 = y_2_9659 + 1;
        }
        q_6815 = 0;;
        'l5: while (q_6815 < 2) {
            y_3_9660 = (27 + (q_6815 * 10));;
            self.f_rect_617(0.0, (y_3_9660 as f64), 8.0, 9.0, &Arr::of(vec![164.0, 108.0, 120.0]), f64::NAN);
            x_4_9666 = 0;; i_6814 = 0;;
            'l6: while (x_4_9666 < 8) {
                c_6813 = (1 + (if (self.f_hsh_900_0((((i_6814 as f64) * 3.7) + ((q_6815 * 5) as f64))) > 0.45) { 1 } else { 0 }));;
                d_6816 = (5 + i64f(m::floor((self.f_hsh_900_0((((i_6814 as f64) * 7.1) + ((q_6815 * 3) as f64))) * 3.0))));;
                if ((x_4_9666 + c_6813) > 8) {
                    c_6813 = (8 - x_4_9666);;
                }
                self.f_rect_617((x_4_9666 as f64), (((y_3_9660 + 8) - d_6816) as f64), (c_6813 as f64), (d_6816 as f64), &BK_6817.get((((i_6814 * 2) + (q_6815 * 3)) % 6)), f64::NAN);
                if ((d_6816 > 6) && (c_6813 > 1)) {
                    self.f_hl_618_0(x_4_9666, (y_3_9660 + 3), c_6813, &Arr::of(vec![255.0, 240.0, 208.0]), f64::NAN);
                }
                x_4_9666 = (x_4_9666 + c_6813);;
                i_6814 = i_6814 + 1;
            }
            self.f_hl_618_0(0, (y_3_9660 + 8), 9, &Arr::of(vec![240.0, 192.0, 156.0]), f64::NAN);
            q_6815 = q_6815 + 1;
        }
        y_4_9661 = 4;;
        'l7: while (y_4_9661 < (50 + 2)) {
            x_5_9667 = 104;;
            'l8: while (x_5_9667 < 128) {
                self.f_px_616_0(x_5_9667, y_4_9661, (if (((x_5_9667 - 104) % 6) == 5) { [180.0, 120.0, 120.0] } else { (if (((x_5_9667 - 104) % 6) == 0) { [220.0, 160.0, 140.0] } else { [208.0, 144.0, 128.0] }) }), f64::NAN);
                x_5_9667 = x_5_9667 + 1;
            }
            y_4_9661 = y_4_9661 + 1;
        }
        y_5_9662 = 9;;
        'l9: while (y_5_9662 < 32) {
            x_6_9668 = 108;;
            'l10: while (x_6_9668 < 128) {
                q_2_9671 = self.f_hyp_901_0((x_6_9668 - 119), (y_5_9662 - 21));;
                if ((q_2_9671 > 6.4) && (q_2_9671 <= 8.4)) {
                    self.f_px_616_0(x_6_9668, y_5_9662, (if ((((y_5_9662 - 21) + x_6_9668) - 119) < (-3)) { [252.0, 212.0, 172.0] } else { (if ((((y_5_9662 - 21) + x_6_9668) - 119) < 5) { [232.0, 176.0, 148.0] } else { [192.0, 136.0, 132.0] }) }), f64::NAN);
                }
                x_6_9668 = x_6_9668 + 1;
            }
            y_5_9662 = y_5_9662 + 1;
        }
        y_6_9663 = 50;;
        'l11: while (y_6_9663 < 64) {
            x_7_9669 = 0;;
            'l12: while (x_7_9669 < 128) {
                i_3_9674 = (((y_6_9663 - 50) as f64) / 17.0);;
                q_3_9672 = ((((x_7_9669 - 64) as f64) / (9.0 + (i_3_9674 * 7.0))) + 40.5);;
                c_3_9676 = i64f(m::floor(q_3_9672));;
                q_3_9672 = (q_3_9672 - (c_3_9676 as f64));;
                self.f_px_616_0(x_7_9669, y_6_9663, (if (q_3_9672 < (0.09 - (i_3_9674 * 0.02))) { [204.0, 148.0, 132.0] } else { (Arr::<[f64; 3]>::of(vec![[240.0, 196.0, 164.0], [232.0, 184.0, 152.0], [244.0, 204.0, 172.0]])).get((c_3_9676 % 3)) }), f64::NAN);
                x_7_9669 = x_7_9669 + 1;
            }
            y_6_9663 = y_6_9663 + 1;
        }
        self.f_hl_618_0(0, 50, 128, &Arr::of(vec![252.0, 220.0, 184.0]), f64::NAN);
        self.f_hl_618_0(0, (50 + 1), 128, &Arr::of(vec![204.0, 148.0, 132.0]), f64::NAN);
        self.f_rect_617(108.0, 54.0, 20.0, 4.0, &Arr::of(vec![184.0, 188.0, 204.0]), f64::NAN);
        self.f_hl_618_0(108, 54, 20, &Arr::of(vec![216.0, 220.0, 232.0]), f64::NAN);
        self.f_hl_618_0(108, 57, 20, &Arr::of(vec![148.0, 152.0, 176.0]), f64::NAN);
        x_8_9670 = 113;;
        'l13: while (x_8_9670 < 128) {
            self.f_vl_619_0(x_8_9670, 55, 2, &Arr::of(vec![156.0, 160.0, 184.0]), f64::NAN);
            x_8_9670 = (x_8_9670 + 7);;
        }
        self.f_paintRug_948();
    }

    fn f_bct_949(&self, u_6821: f64) -> [f64; 2] {
        return [self.f_lerp_3_0(self.f_lerp_3_1(97, 85, u_6821), self.f_lerp_3_1(85, 61, u_6821), u_6821), self.f_lerp_3_0(self.f_lerp_3_1(25, 8, u_6821), self.f_lerp_3_1(8, 1, u_6821), u_6821)];
    }

    fn f_paintTree_950(&self) {
        let mut x_6822: i64 = 0;
        let mut y_6823: i64 = 0;
        let mut a_6824: f64 = f64::NAN;
        let mut w_6825: f64 = f64::NAN;
        let mut n_6826: f64 = f64::NAN;
        let mut i_6827: i64 = 0;
        let mut p_6828: [f64; 2] = <[f64; 2]>::u();
        let mut h_6829: f64 = f64::NAN;
        let mut q_6830: f64 = f64::NAN;
        let mut i_2_9680: i64 = 0;
        let mut i_3_9681: i64 = 0;
        let mut p_3_9684: [f64; 2] = <[f64; 2]>::u();
        let mut y_3_9687: i64 = 0;
        let mut y_4_9688: i64 = 0;
        let mut n_3_9690: f64 = f64::NAN;
        let mut n_4_9691: f64 = f64::NAN;
        let mut x_3_9695: f64 = f64::NAN;
        let mut x_4_9696: i64 = 0;
        i_6827 = 0;;
        'l1: while (i_6827 <= 90) {
            q_6830 = ((i_6827 as f64) / 90.0);;
            p_6828 = self.f_bct_949(q_6830);;
            h_6829 = self.f_lerp_3_2(9, 3.6, m::pow(q_6830, 0.7));;
            y_6823 = (-(i64f(m::ceil((h_6829 / 2.0)))));;
            'l2: while ((y_6823 as f64) <= (h_6829 / 2.0)) {
                'c2: {
                    n_6826 = ((((y_6823 as f64) + (h_6829 / 2.0)) / h_6829) + ((self.f_vn_905((p_6828[0] / 4.0), ((y_6823 as f64) / 1.5), 23, f64::NAN) - 0.5) * 0.45));;
                    if ((p_6828[1] + (y_6823 as f64)) < 4.0) {
                        break 'c2;
                    }
                    self.f_rect_617(p_6828[0], (p_6828[1] + (y_6823 as f64)), 2.0, 1.0, &(if (n_6826 < 0.24) { Arr::of(vec![224.0, 176.0, 172.0]) } else { (if (n_6826 < 0.56) { Arr::of(vec![184.0, 132.0, 144.0]) } else { (if (n_6826 < 0.86) { Arr::of(vec![156.0, 108.0, 128.0]) } else { Arr::of(vec![128.0, 88.0, 116.0]) }) }) }), f64::NAN);
                }
                y_6823 = y_6823 + 1;
            }
            i_6827 = i_6827 + 1;
        }
        y_3_9687 = 0;;
        'l3: while (y_3_9687 < 64) {
            a_6824 = (101.0 + (1.4 * m::sin((((y_3_9687 as f64) * 0.09) + 0.4))));;
            w_6825 = (((8.4 + (if (y_3_9687 > 45) { (((y_3_9687 - 45) as f64) * 0.16) } else { 0.0 })) + (if (y_3_9687 < 9) { (((9 - y_3_9687) as f64) * 0.36) } else { 0.0 })) + (if ((y_3_9687 > 16) && (y_3_9687 < 30)) { 0.8 } else { 0.0 }));;
            x_6822 = i64f(m::round((a_6824 - w_6825)));;
            'l4: while (x_6822 <= i64f(m::round((a_6824 + w_6825)))) {
                n_3_9690 = ((((x_6822 as f64) - a_6824) / w_6825) + ((self.f_vn_905((((x_6822 as f64) / 1.8) + (m::sin(((y_3_9687 as f64) * 0.11)) * 0.8)), ((y_3_9687 as f64) / 7.0), 17, f64::NAN) - 0.5) * 0.95));;
                self.f_px_616_0(x_6822, y_3_9687, (if (n_3_9690 < (-0.66)) { [224.0, 176.0, 172.0] } else { (if (n_3_9690 < (-0.05)) { [184.0, 132.0, 144.0] } else { (if (n_3_9690 < 0.52) { [156.0, 108.0, 128.0] } else { [128.0, 88.0, 116.0] }) }) }), f64::NAN);
                x_6822 = x_6822 + 1;
            }
            y_3_9687 = y_3_9687 + 1;
        }
        self.f_rect_617(101.0, 34.0, 5.0, 8.0, &Arr::of(vec![128.0, 88.0, 116.0]), f64::NAN);
        self.f_rect_617(100.0, 36.0, 7.0, 4.0, &Arr::of(vec![128.0, 88.0, 116.0]), f64::NAN);
        self.f_rect_617(102.0, 35.0, 3.0, 6.0, &Arr::of(vec![92.0, 64.0, 96.0]), f64::NAN);
        self.f_vl_619_0(100, 35, 6, &Arr::of(vec![224.0, 176.0, 172.0]), f64::NAN);
        self.f_hl_618_0(101, 42, 5, &Arr::of(vec![204.0, 156.0, 160.0]), f64::NAN);
        i_2_9680 = 0;;
        'l5: while (i_2_9680 < 26) {
            x_3_9695 = (88.0 + (self.f_hsh_900_0(((i_2_9680 as f64) * 3.1)) * 7.0));;
            p_3_9684 = self.f_bct_949(((97.0 - x_3_9695) / 26.0));;
            self.f_px_616_4(x_3_9695, ((p_3_9684[1] - 4.0) + (self.f_hsh_900_1((i_2_9680 * 5)) * 3.0)), (if (self.f_hsh_900_1((i_2_9680 * 9)) > 0.5) { [164.0, 208.0, 140.0] } else { [124.0, 180.0, 136.0] }), f64::NAN);
            i_2_9680 = i_2_9680 + 1;
        }
        x_4_9696 = 88;;
        'l6: while (x_4_9696 < 115) {
            n_4_9691 = (((x_4_9696 - 101) as f64) / 13.0);;
            y_4_9688 = i64f(m::round((58.0 + (3.0 * m::sqrt(m::max(0.0, (1.0 - (n_4_9691 * n_4_9691))))))));;
            i_3_9681 = 0;;
            'l7: while (i_3_9681 < 2) {
                self.f_px_616_0(x_4_9696, (y_4_9688 + i_3_9681), (if (((x_4_9696 + i_3_9681) % 3) != 0) { [252.0, 224.0, 176.0] } else { [216.0, 168.0, 140.0] }), f64::NAN);
                i_3_9681 = i_3_9681 + 1;
            }
            self.f_px_616_0(x_4_9696, (y_4_9688 + 2), [196.0, 140.0, 132.0], f64::NAN);
            x_4_9696 = x_4_9696 + 1;
        }
    }

    fn f_paintScope_951(&self) {
        let mut x_6831: i64 = 0;
        let mut y_6832: i64 = 0;
        let mut u_6833: f64 = f64::NAN;
        let mut v_6834: f64 = f64::NAN;
        let mut L_6835: i64 = 0;
        let mut dx_6836: f64 = f64::NAN;
        let mut dy_6837: f64 = f64::NAN;
        let mut c_6838: f64 = f64::NAN;
        L_6835 = 23;
        dx_6836 = 0.857;
        dy_6837 = (-0.515);
        self.f_lb_903_0(22, 42, 16, 56, &Arr::of(vec![168.0, 116.0, 120.0]), 1);
        self.f_lb_903_0(24, 42, 30, 56, &Arr::of(vec![168.0, 116.0, 120.0]), 1);
        self.f_lb_903_0(23, 42, 23, 57, &Arr::of(vec![204.0, 148.0, 136.0]), 1);
        self.f_hl_618_0(20, 49, 7, &Arr::of(vec![204.0, 148.0, 136.0]), f64::NAN);
        self.f_rect_617(21.0, 40.0, 5.0, 3.0, &Arr::of(vec![108.0, 132.0, 172.0]), f64::NAN);
        self.f_hl_618_0(21, 40, 5, &Arr::of(vec![164.0, 188.0, 220.0]), f64::NAN);
        y_6832 = 26;;
        'l1: while (y_6832 < 50) {
            x_6831 = 9;;
            'l2: while (x_6831 < 40) {
                'c2: {
                    u_6833 = ((((x_6831 - 13) as f64) * dx_6836) + (((y_6832 - 45) as f64) * dy_6837));;
                    v_6834 = (((((x_6831 - 13) as f64) * dy_6837) * -1.0) + (((y_6832 - 45) as f64) * dx_6836));;
                    if ((u_6833 < (-0.5)) || (u_6833 > ((L_6835 as f64) + 0.5))) {
                        break 'c2;
                    }
                    c_6838 = (if (u_6833 < 2.0) { 1.0 } else { (if (u_6833 < 9.0) { 1.6 } else { (if (u_6833 < 19.0) { 2.5 } else { 3.2 }) }) });;
                    if (m::abs(v_6834) > c_6838) {
                        break 'c2;
                    }
                    self.f_px_616_0(x_6831, y_6832, (if (((u_6833 > 19.0) && (u_6833 < 20.4)) || ((u_6833 > 9.0) && (u_6833 < 10.3))) { [255.0, 244.0, 192.0] } else { (if (u_6833 < 2.0) { [92.0, 108.0, 152.0] } else { (if (u_6833 > ((L_6835 - 1) as f64)) { [140.0, 208.0, 236.0] } else { (if (v_6834 < ((-c_6838) * 0.35)) { [255.0, 232.0, 144.0] } else { (if (v_6834 < (c_6838 * 0.4)) { [240.0, 188.0, 88.0] } else { [192.0, 136.0, 80.0] }) }) }) }) }), f64::NAN);
                }
                x_6831 = x_6831 + 1;
            }
            y_6832 = y_6832 + 1;
        }
    }

    fn f_paintStove_952(&self) {
        self.f_rect_617(121.0, 33.0, 4.0, 9.0, &Arr::of(vec![108.0, 120.0, 148.0]), f64::NAN);
        self.f_vl_619_0(121, 33, 9, &Arr::of(vec![152.0, 168.0, 196.0]), f64::NAN);
        self.f_rect_617(121.0, 33.0, 7.0, 3.0, &Arr::of(vec![108.0, 120.0, 148.0]), f64::NAN);
        self.f_hl_618_0(121, 33, 7, &Arr::of(vec![152.0, 168.0, 196.0]), f64::NAN);
        self.f_hl_618_0(120, 40, 6, &Arr::of(vec![132.0, 148.0, 180.0]), f64::NAN);
        self.f_rect_617(111.0, 42.0, 16.0, 2.0, &Arr::of(vec![132.0, 148.0, 180.0]), f64::NAN);
        self.f_hl_618_0(111, 42, 16, &Arr::of(vec![172.0, 188.0, 216.0]), f64::NAN);
        self.f_rect_617(112.0, 44.0, 14.0, 10.0, &Arr::of(vec![100.0, 112.0, 140.0]), f64::NAN);
        self.f_vl_619_0(112, 44, 10, &Arr::of(vec![136.0, 152.0, 184.0]), f64::NAN);
        self.f_vl_619_0(125, 44, 10, &Arr::of(vec![80.0, 92.0, 124.0]), f64::NAN);
        self.f_hl_618_0(112, 53, 14, &Arr::of(vec![80.0, 92.0, 124.0]), f64::NAN);
        self.f_rect_617(113.0, 54.0, 2.0, 2.0, &Arr::of(vec![80.0, 92.0, 124.0]), f64::NAN);
        self.f_rect_617(123.0, 54.0, 2.0, 2.0, &Arr::of(vec![80.0, 92.0, 124.0]), f64::NAN);
        self.f_rect_617(114.0, 45.0, 10.0, 7.0, &Arr::of(vec![132.0, 148.0, 180.0]), f64::NAN);
        self.f_rect_617(115.0, 46.0, 8.0, 5.0, &Arr::of(vec![76.0, 52.0, 72.0]), f64::NAN);
    }

    fn f_paintFront_953(&self) {
        self.f_paintTree_950();
        self.f_paintScope_951();
        self.f_paintStove_952();
        self.f_rect_617(79.0, 54.0, 11.0, 4.0, &Arr::of(vec![124.0, 140.0, 208.0]), f64::NAN);
        self.f_hl_618_0(80, 53, 9, &Arr::of(vec![180.0, 192.0, 240.0]), f64::NAN);
        self.f_hl_618_0(79, 54, 11, &Arr::of(vec![148.0, 164.0, 228.0]), f64::NAN);
        self.f_hl_618_0(80, 58, 9, &Arr::of(vec![96.0, 108.0, 172.0]), f64::NAN);
        self.f_rect_617(84.0, 53.0, 2.0, 6.0, &Arr::of(vec![248.0, 216.0, 136.0]), f64::NAN);
        self.f_rect_617(73.0, 55.0, 4.0, 4.0, &Arr::of(vec![92.0, 176.0, 196.0]), f64::NAN);
        self.f_hl_618_0(73, 55, 4, &Arr::of(vec![164.0, 220.0, 228.0]), f64::NAN);
        self.f_vl_619_0(76, 56, 3, &Arr::of(vec![64.0, 140.0, 164.0]), f64::NAN);
        self.f_vl_619_0(77, 56, 2, &Arr::of(vec![64.0, 140.0, 164.0]), f64::NAN);
    }

    fn call2(&self, f_: u16) {
        match f_ {
            947 => { self.f_paintRoom_947(); },
            953 => { self.f_paintFront_953(); },
            _ => undef_fn(f_),
        }
    }
}
