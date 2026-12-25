// Converted from the JS world "lagoon" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lagoon.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/e5ef0c39e4.bin"), include_bytes!("blobs/ae6ddf3270.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    lgn_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), lgn_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// dd dt gt hr ka lp sp wp cy nx ec swt sn_ pend first lf bow manta turtle coco rift squall burst slide frond el bx by wind dr sw fl acc smt lx ly sa rot cr hot tw dfa
    d: [Cell<f64>; 42],
    x: Extra<f64>,
    sc_: Cell<Sym>,
    et_: Cell<Sym>,
    wt_: JC<R<S12>>,
    hw_: JC<Arr<f64>>,
    g_: JC<NMap<f64>>,
    sws_: JC<Arr<R<S13>>>,
    rn_: JC<Arr<R<S14>>>,
    rg_: JC<Arr<Arr<f64>>>,
    hb_: JC<Arr<R<S15>>>,
    fk_: JC<Arr<R<S16>>>,
    p_: JC<Arr<f64>>,
    rp_: JC<Arr<f64>>,
    sm_: JC<Arr<f64>>,
    sfr_: JC<R<S17>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), sc_: Ld::ld(r), et_: Ld::ld(r), wt_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sws_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), hb_: Ld::ld(r), fk_: Ld::ld(r), p_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S5: [Sym; 42] = [Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(149), Sym(150), Sym(153), Sym(154), Sym(151), Sym(155), Sym(148), Sym(156), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(144), Sym(143), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 264 => Some(0), 265 => Some(1), 266 => Some(2), 267 => Some(3), 268 => Some(4), 269 => Some(5), 270 => Some(6), 271 => Some(7), 272 => Some(8), 273 => Some(9), 274 => Some(10), 275 => Some(11), 276 => Some(12), 277 => Some(13), 278 => Some(14), 279 => Some(15), 280 => Some(16), 149 => Some(17), 150 => Some(18), 153 => Some(19), 154 => Some(20), 151 => Some(21), 155 => Some(22), 148 => Some(23), 156 => Some(24), 281 => Some(25), 282 => Some(26), 283 => Some(27), 284 => Some(28), 285 => Some(29), 144 => Some(30), 143 => Some(31), 286 => Some(32), 287 => Some(33), 288 => Some(34), 289 => Some(35), 290 => Some(36), 291 => Some(37), 292 => Some(38), 293 => Some(39), 294 => Some(40), 295 => Some(41), _ => None } }
impl S5 {
    fn dg(&self, k: Sym) -> f64 { match K_S5_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S5_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S35>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S7 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S8 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    cu_: JC<Ta<u8>>,
    cv_: JC<Ta<u8>>,
    wu_: JC<Ta<u8>>,
    wv_: JC<Ta<i16>>,
    ph_: JC<Ta<u8>>,
    L_: JC<Arr<Ta<f32>>>,
    st_: JC<Ta<f32>>,
    nb_: JC<Ta<f32>>,
    wt_: JC<Ta<f32>>,
    ca_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    sd_: JC<Ta<f32>>,
    dp_: JC<Ta<f32>>,
    ch_: JC<Ta<f32>>,
    qt_: JC<Ta<f32>>,
    ps_: JC<Ta<f32>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { m_: Ld::ld(r), sh_: Ld::ld(r), cu_: Ld::ld(r), cv_: Ld::ld(r), wu_: Ld::ld(r), wv_: Ld::ld(r), ph_: Ld::ld(r), L_: Ld::ld(r), st_: Ld::ld(r), nb_: Ld::ld(r), wt_: Ld::ld(r), ca_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), sd_: Ld::ld(r), dp_: Ld::ld(r), ch_: Ld::ld(r), qt_: Ld::ld(r), ps_: Ld::ld(r) } } }
pub struct S9 {
    x_: Cell<f64>,
    eave_: Cell<f64>,
    floor_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { x_: Ld::ld(r), eave_: Ld::ld(r), floor_: Ld::ld(r) } } }
pub struct S10 {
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
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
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
    ord: Ord_,
    /// clear windy partly lightning cloudy
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 5] = [Sym(133), Sym(135), Sym(136), Sym(137), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 135 => Some(1), 136 => Some(2), 137 => Some(3), 134 => Some(4), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> f64 { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S13 {
    p_: Cell<f64>,
    a_: Cell<f64>,
    f_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { p_: Ld::ld(r), a_: Ld::ld(r), f_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S14 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    k_: Cell<f64>,
    c_: Cell<f64>,
    y_: Cell<f64>,
    rl_: Cell<f64>,
    rf_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r), c_: Ld::ld(r), y_: Ld::ld(r), rl_: Ld::ld(r), rf_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S17 {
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S18 {
    /// day dusk night
    d: [JC<R<S11>>; 3],
    x: Extra<R<S11>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 3] = [Sym(296), Sym(297), Sym(298)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 296 => Some(0), 297 => Some(1), 298 => Some(2), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    a_: Cell<f64>,
    n_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { a_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S21 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S24>>; 12],
    x: Extra<R<S24>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(185), Sym(132), Sym(186), Sym(187), Sym(147), Sym(131), Sym(137), Sym(130)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 185 => Some(4), 132 => Some(5), 186 => Some(6), 187 => Some(7), 147 => Some(8), 131 => Some(9), 137 => Some(10), 130 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> R<S24> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S24>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 3] = [Sym(296), Sym(297), Sym(298)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 296 => Some(0), 297 => Some(1), 298 => Some(2), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// rain downpour
    d: [Cell<f64>; 2],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 2] = [Sym(132), Sym(186)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 132 => Some(0), 186 => Some(1), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// sw wv en oc ms rn lu fl td bl bd hz lb mi cl fk sn su sm pk st sl dm hl ha bt fg nt cp sh
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 30] = [Sym(144), Sym(190), Sym(146), Sym(197), Sym(198), Sym(202), Sym(201), Sym(143), Sym(138), Sym(194), Sym(145), Sym(196), Sym(208), Sym(191), Sym(189), Sym(205), Sym(139), Sym(199), Sym(206), Sym(140), Sym(204), Sym(142), Sym(192), Sym(203), Sym(141), Sym(193), Sym(195), Sym(188), Sym(207), Sym(200)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 190 => Some(1), 146 => Some(2), 197 => Some(3), 198 => Some(4), 202 => Some(5), 201 => Some(6), 143 => Some(7), 138 => Some(8), 194 => Some(9), 145 => Some(10), 196 => Some(11), 208 => Some(12), 191 => Some(13), 189 => Some(14), 205 => Some(15), 139 => Some(16), 199 => Some(17), 206 => Some(18), 140 => Some(19), 204 => Some(20), 142 => Some(21), 192 => Some(22), 203 => Some(23), 141 => Some(24), 193 => Some(25), 195 => Some(26), 188 => Some(27), 207 => Some(28), 200 => Some(29), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// dk gw li bl wv sw en ms sn sl oc fg su cp lu cl bt td sh nt mi pk ha fl lb sm hz bd rn st hl fk dm
    d: [Cell<f64>; 33],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 33] = [Sym(299), Sym(300), Sym(301), Sym(194), Sym(190), Sym(144), Sym(146), Sym(198), Sym(139), Sym(142), Sym(197), Sym(195), Sym(199), Sym(207), Sym(201), Sym(189), Sym(193), Sym(138), Sym(200), Sym(188), Sym(191), Sym(140), Sym(141), Sym(143), Sym(208), Sym(206), Sym(196), Sym(145), Sym(202), Sym(204), Sym(203), Sym(205), Sym(192)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 299 => Some(0), 300 => Some(1), 301 => Some(2), 194 => Some(3), 190 => Some(4), 144 => Some(5), 146 => Some(6), 198 => Some(7), 139 => Some(8), 142 => Some(9), 197 => Some(10), 195 => Some(11), 199 => Some(12), 207 => Some(13), 201 => Some(14), 189 => Some(15), 193 => Some(16), 138 => Some(17), 200 => Some(18), 188 => Some(19), 191 => Some(20), 140 => Some(21), 141 => Some(22), 143 => Some(23), 208 => Some(24), 206 => Some(25), 196 => Some(26), 145 => Some(27), 202 => Some(28), 204 => Some(29), 203 => Some(30), 205 => Some(31), 192 => Some(32), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    ord: Ord_,
    /// sn pk ha sl fl td sw bd en
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 9] = [Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(138), Sym(144), Sym(145), Sym(146)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 139 => Some(0), 140 => Some(1), 141 => Some(2), 142 => Some(3), 143 => Some(4), 138 => Some(5), 144 => Some(6), 145 => Some(7), 146 => Some(8), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S27 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<Arr<f64>>>>; 12],
    x: Extra<Arr<Arr<Arr<f64>>>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(185), Sym(132), Sym(186), Sym(187), Sym(147), Sym(131), Sym(137), Sym(130)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 185 => Some(4), 132 => Some(5), 186 => Some(6), 187 => Some(7), 147 => Some(8), 131 => Some(9), 137 => Some(10), 130 => Some(11), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<Arr<Arr<f64>>> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<Arr<f64>>>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Sym>>; 12],
    x: Extra<Arr<Sym>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(185), Sym(132), Sym(186), Sym(187), Sym(147), Sym(131), Sym(137), Sym(130)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 185 => Some(4), 132 => Some(5), 186 => Some(6), 187 => Some(7), 147 => Some(8), 131 => Some(9), 137 => Some(10), 130 => Some(11), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    d_: JC<Arr<Arr<f64>>>,
    l_: JC<Arr<[f64; 3]>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S33 {
    n_: Cell<f64>,
    x_: Cell<f64>,
    rx_: Cell<f64>,
    y_: Cell<f64>,
    ry_: Cell<f64>,
    w_: Cell<f64>,
    p_: Cell<f64>,
    c_: JC<Arr<f64>>,
    d_: JC<Arr<f64>>,
    sx_: Cell<f64>,
    sy_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { n_: Ld::ld(r), x_: Ld::ld(r), rx_: Ld::ld(r), y_: Ld::ld(r), ry_: Ld::ld(r), w_: Ld::ld(r), p_: Ld::ld(r), c_: Ld::ld(r), d_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r) } } }
pub struct S34 {
    /// s g G f F e
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 6] = [Sym(117), Sym(105), Sym(73), Sym(104), Sym(72), Sym(103)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 73 => Some(2), 104 => Some(3), 72 => Some(4), 103 => Some(5), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_BAY_44: Arr<f64>,
    g_TOD_84: R<S18>,
    g_SKY_KEYS_85: Arr<R<S19>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S6>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_WX_7127: Arr<Sym>,
    g_MT_7128: Arr<R<S32>>,
    g_NUM_7129: R<S21>,
    g_KEYS_7130: Arr<Sym>,
    g_SLOW_7131: R<S26>,
    g_LT_7132: R<S27>,
    g_G_7135: JC<R<S8>>,
    g_HUT_7140: R<S9>,
    g_SUN_7141: [f64; 2],
    g_MOON_7142: [f64; 2],
    g_LAMP_7143: [f64; 2],
    g_CROWN_7145: [f64; 2],
    g_SPUR_7149: Arr<[f64; 6]>,
    g_FALLS_7150: Arr<[f64; 5]>,
    g_CORAL_7151: Arr<[f64; 4]>,
    g_P_7157: R<S25>,
    g_SK_7158: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7159: JC<Arr<Arr<f64>>>,
    g_HWT_7160: JC<Arr<f64>>,
    g_SR_7165: Ta<f32>,
    g_TRD_7168: Arr<Arr<Sym>>,
    g_CAPS_7170: Arr<[f64; 4]>,
    g_ROUND_7174: R<S28>,
    g_PA_7181: Arr<Ta<f32>>,
    g_PB_7182: Arr<Ta<f32>>,
    g_RM_7183: Ta<f32>,
    g_BD_7184: Ta<f32>,
    g_FR_7185: Ta<f32>,
    g_FD__7186: Ta<f32>,
    g_WET_7187: Ta<u8>,
    g_SWX_7188: Ta<f32>,
    g_SWL_7189: Ta<f32>,
    g_SWH_7190: Ta<f32>,
    g_SQ_7191: Ta<f32>,
    g_FW_7192: Ta<f32>,
    g_SFO_7193: Ta<f32>,
    g_HT_7198: Ta<f32>,
    g_W1_7199: Ta<f32>,
    g_SHO_7206: Arr<R<S33>>,
    g_TSW_7209: Arr<Arr<Sym>>,
    g_FRO_7211: Arr<[f64; 3]>,
    g_LO_7219: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "lagoon";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7129: Ld::ld(r), g_KEYS_7130: Ld::ld(r), g_SLOW_7131: Ld::ld(r), g_LT_7132: Ld::ld(r), g_G_7135: Ld::ld(r), g_HUT_7140: Ld::ld(r), g_SUN_7141: Ld::ld(r), g_MOON_7142: Ld::ld(r), g_LAMP_7143: Ld::ld(r), g_CROWN_7145: Ld::ld(r), g_SPUR_7149: Ld::ld(r), g_FALLS_7150: Ld::ld(r), g_CORAL_7151: Ld::ld(r), g_P_7157: Ld::ld(r), g_SK_7158: Ld::ld(r), g_CUR_7159: Ld::ld(r), g_HWT_7160: Ld::ld(r), g_SR_7165: Ld::ld(r), g_TRD_7168: Ld::ld(r), g_CAPS_7170: Ld::ld(r), g_ROUND_7174: Ld::ld(r), g_PA_7181: Ld::ld(r), g_PB_7182: Ld::ld(r), g_RM_7183: Ld::ld(r), g_BD_7184: Ld::ld(r), g_FR_7185: Ld::ld(r), g_FD__7186: Ld::ld(r), g_WET_7187: Ld::ld(r), g_SWX_7188: Ld::ld(r), g_SWL_7189: Ld::ld(r), g_SWH_7190: Ld::ld(r), g_SQ_7191: Ld::ld(r), g_FW_7192: Ld::ld(r), g_SFO_7193: Ld::ld(r), g_HT_7198: Ld::ld(r), g_W1_7199: Ld::ld(r), g_SHO_7206: Ld::ld(r), g_TSW_7209: Ld::ld(r), g_FRO_7211: Ld::ld(r), g_LO_7219: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1184(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9105: i64 = 0;
        let mut k_3_9106: i64 = 0;
        let mut k_4_9107: i64 = 0;
        let mut i_2_9108: i64 = 0;
        let mut i_3_9109: i64 = 0;
        let mut i_4_9110: i64 = 0;
        let mut p_2_9115: i64 = 0;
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
        i_2_9108 = 0;;
        'l2: while (i_2_9108 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9108 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9108 = i_2_9108 + 1;
        }
        i_3_9109 = 0;;
        'l3: while (i_3_9109 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9109 = i_3_9109 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9110 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9110 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9110 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9110; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9110, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9110, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9105 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9110; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9105) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9106 = (H_3761.geti(i_4_9110) - p_3765);;
                    k_4_9107 = (if (k_3_9106 < (-1)) { 0 } else { (if (k_3_9106 < 0) { 1 } else { (if (k_3_9106 == 0) { 2 } else { (if (k_3_9106 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9115 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9110; let t6 = self.f_sym_594((4096 + (((p_2_9115 * 5) + k_4_9107) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_anon_1109(&self) {
        self.g_G_7135.r().z_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1110(&self) {
        self.g_G_7135.r().sn_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1111(&self) {
        self.g_G_7135.r().ha_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1112(&self) {
        self.g_G_7135.r().sl_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1113(&self) {
        self.g_G_7135.r().fl_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1114(&self) {
        self.g_G_7135.r().sd_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1115(&self) {
        self.g_G_7135.r().dp_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1116(&self) {
        self.g_G_7135.r().ch_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1117(&self) {
        self.g_G_7135.r().qt_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_anon_1118(&self) {
        self.g_G_7135.r().ps_.set(Ta::<f32>::new(8192.0));;
    }

    fn f_clamp_2_0(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_0(&self, n_4044: i64) -> f64 {
        let mut n_2_9289: f64 = f64::NAN;
        n_2_9289 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9289 - (i64f(m::floor(n_2_9289)) as f64));
    }

    fn f_wnoise_616_0(&self, x_4045: f64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9290: f64 = f64::NAN;
        let mut yf_2_9291: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9290 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9291 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9290)) + ((c_4053 - a_4051) * yf_2_9291)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9290) * yf_2_9291));
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_0(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_0(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_0(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_wn_1119(&self, x_7265: i64, y_7266: i64) -> f64 {
        return self.f_wfbm_617((((x_7265 as f64) * 0.055) + 20.0), (((y_7266 as f64) * 0.2) + 31.0));
    }

    fn f_hsh_615_1(&self, n_4044: f64) -> f64 {
        let mut n_2_9289: f64 = f64::NAN;
        n_2_9289 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9289 - (i64f(m::floor(n_2_9289)) as f64));
    }

    fn f_m1_619_0(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9292: f64 = f64::NAN;
        v_2_9292 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9292 < 0.0) { (v_2_9292 + (n_4061 as f64)) } else { v_2_9292 });
    }

    fn f_maps_1108(&self) {
        let mut F_7238: i64 = 0;
        let mut x_7239: i64 = 0;
        let mut y_7240: i64 = 0;
        let mut i_7241: i64 = 0;
        let mut j_7242: i64 = 0;
        let mut a_7243: f64 = f64::NAN;
        let mut b_7244: f64 = f64::NAN;
        let mut d_7245: f64 = f64::NAN;
        let mut v_7246: f64 = f64::NAN;
        let mut f_7247: i64 = 0;
        let mut CC_7249: i64 = 0;
        let mut cs_7250: f64 = f64::NAN;
        let mut P__7251: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut ph_7252: f64 = f64::NAN;
        let mut pts_7253: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut X_7254: f64 = f64::NAN;
        let mut Y_7255: f64 = f64::NAN;
        let mut cx_7256: i64 = 0;
        let mut cy_7257: i64 = 0;
        let mut ux_7258: i64 = 0;
        let mut uy_7259: i64 = 0;
        let mut wx__7260: f64 = f64::NAN;
        let mut wy__7261: f64 = f64::NAN;
        let mut p_7262: [f64; 2] = <[f64; 2]>::u();
        let mut dx_7263: f64 = f64::NAN;
        let mut dy_7264: f64 = f64::NAN;
        let mut y_2_10269: i64 = 0;
        let mut y_3_10270: i64 = 0;
        let mut x_3_10272: i64 = 0;
        let mut x_4_10273: i64 = 0;
        let mut a_3_10275: f64 = f64::NAN;
        let mut a_4_10276: f64 = f64::NAN;
        let mut b_3_10278: f64 = f64::NAN;
        let mut b_4_10279: f64 = f64::NAN;
        let mut i_2_10280: i64 = 0;
        F_7238 = 0;
        self.g_G_7135.set(R::new(S8 { m_: JC::new(Ta::<u8>::new(8192.0)), sh_: JC::new(Ta::<u8>::new(8192.0)), cu_: JC::new(Ta::<u8>::new(8192.0)), cv_: JC::new(Ta::<u8>::new(8192.0)), wu_: JC::new(Ta::<u8>::new(8192.0)), wv_: JC::new(Ta::<i16>::new(8192.0)), ph_: JC::new(Ta::<u8>::new(8192.0)), L_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0)])), st_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), nb_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), wt_: JC::new(Ta::<f32>::new(((128 * 128) as f64))), ca_: JC::new(Ta::<u8>::new((((128 * 128) * 36) as f64))), z_: JC::new(<Ta<f32>>::u()), sn_: JC::new(<Ta<f32>>::u()), ha_: JC::new(<Ta<f32>>::u()), sl_: JC::new(<Ta<f32>>::u()), fl_: JC::new(<Ta<f32>>::u()), sd_: JC::new(<Ta<f32>>::u()), dp_: JC::new(<Ta<f32>>::u()), ch_: JC::new(<Ta<f32>>::u()), qt_: JC::new(<Ta<f32>>::u()), ps_: JC::new(<Ta<f32>>::u()) }));;
        self.f_anon_1109(); self.f_anon_1110(); self.f_anon_1111(); self.f_anon_1112(); self.f_anon_1113(); self.f_anon_1114(); self.f_anon_1115(); self.f_anon_1116(); self.f_anon_1117(); self.f_anon_1118();
        y_7240 = 0;;
        'l1: while (y_7240 < 64) {
            x_7239 = 0;;
            'l2: while (x_7239 < 256) {
                a_7243 = ((x_7239 as f64) / 256.0);;
                b_7244 = self.f_smooth01_150_0(a_7243, 0.75, 1);;
                { let t0 = (self.g_G_7135.r().st_.get()); let t1 = ((y_7240 * 256) + x_7239); let t2 = ((self.f_wfbm_617(((x_7239 as f64) * 0.022), (((y_7240 as f64) * 0.17) + 3.0)) * (1.0 - b_7244)) + (self.f_wfbm_617((((x_7239 - 256) as f64) * 0.022), (((y_7240 as f64) * 0.17) + 3.0)) * b_7244)); t0.set(t1, t2); };
                { let t3 = (self.g_G_7135.r().nb_.get()); let t4 = ((y_7240 * 256) + x_7239); let t5 = ((self.f_wfbm_617(((x_7239 as f64) * 0.05), (((y_7240 as f64) * 0.06) + 9.0)) * (1.0 - b_7244)) + (self.f_wfbm_617((((x_7239 - 256) as f64) * 0.05), (((y_7240 as f64) * 0.06) + 9.0)) * b_7244)); t3.set(t4, t5); };
                x_7239 = x_7239 + 1;
            }
            y_7240 = y_7240 + 1;
        }
        y_2_10269 = 0;;
        'l3: while (y_2_10269 < 128) {
            x_3_10272 = 0;;
            'l4: while (x_3_10272 < 128) {
                a_3_10275 = self.f_smooth01_150_0(((x_3_10272 as f64) / 128.0), 0.7, 1);;
                b_3_10278 = self.f_smooth01_150_0(((y_2_10269 as f64) / 128.0), 0.7, 1);;
                { let t6 = (self.g_G_7135.r().wt_.get()); let t7 = ((y_2_10269 * 128) + x_3_10272); let t8 = ((((self.f_wn_1119(x_3_10272, y_2_10269) * (1.0 - a_3_10275)) + (self.f_wn_1119((x_3_10272 - 128), y_2_10269) * a_3_10275)) * (1.0 - b_3_10278)) + (((self.f_wn_1119(x_3_10272, (y_2_10269 - 128)) * (1.0 - a_3_10275)) + (self.f_wn_1119((x_3_10272 - 128), (y_2_10269 - 128)) * a_3_10275)) * b_3_10278)); t6.set(t7, t8); };
                x_3_10272 = x_3_10272 + 1;
            }
            y_2_10269 = y_2_10269 + 1;
        }
        CC_7249 = 8;
        cs_7250 = (128.0 / (CC_7249 as f64));
        P__7251 = Arr::<[f64; 3]>::of(vec![]);
        i_7241 = 0;;
        'l5: while (i_7241 < (CC_7249 * CC_7249)) {
            let _ = P__7251.clone().push([self.f_hsh_615_1((((i_7241 as f64) * 3.1) + 1.0)), self.f_hsh_615_1((((i_7241 as f64) * 7.3) + 2.0)), (self.f_hsh_615_1(((i_7241 as f64) * 5.7)) * 6.283185307179586)]);
            i_7241 = i_7241 + 1;
        }
        f_7247 = 0;;
        'l6: while (f_7247 < 36) {
            ph_7252 = (((f_7247 as f64) / 36.0) * 6.283185307179586);
            pts_7253 = P__7251.clone().map(|b0_: [f64; 3], b1_: i64| -> [f64; 2] { let mut p_7267: [f64; 3] = b0_; let mut i_7268: i64 = b1_;         return [((((((i_7268 as f64) % (CC_7249 as f64)) + 0.5) + ((p_7267[0] - 0.5) * 0.6)) + (0.28 * m::cos((p_7267[2] + ph_7252)))) * cs_7250), ((((((i32f(((i_7268 as f64) / (CC_7249 as f64))) | i32i(0)) as f64) + 0.5) + ((p_7267[1] - 0.5) * 0.6)) + (0.28 * m::sin(((p_7267[2] * 1.7) + ph_7252)))) * cs_7250)];
 });
            y_3_10270 = 0;;
            'l7: while (y_3_10270 < 128) {
                x_4_10273 = 0;;
                'l8: while (x_4_10273 < 128) {
                    X_7254 = self.f_m1_619_0((((x_4_10273 as f64) + (3.2 * m::sin((((((y_3_10270 as f64) / 128.0) * 6.283185307179586) * 5.0) + ph_7252)))) + (1.5 * m::sin(((((y_3_10270 as f64) / 128.0) * 6.283185307179586) * 9.0)))), 128);
                    Y_7255 = self.f_m1_619_0((((y_3_10270 as f64) + (3.2 * m::sin(((((((x_4_10273 as f64) / 128.0) * 6.283185307179586) * 4.0) + 1.0) - ph_7252)))) + (1.4 * m::sin((((((x_4_10273 as f64) / 128.0) * 6.283185307179586) * 10.0) + 2.0)))), 128);
                    a_4_10276 = { let a_ = 1000000000.0; b_4_10279 = a_; a_ };;
                    cx_7256 = (i32f((X_7254 / cs_7250)) | i32i(0));
                    cy_7257 = (i32f((Y_7255 / cs_7250)) | i32i(0));
                    j_7242 = (-1);;
                    'l9: while (j_7242 < 2) {
                        i_2_10280 = (-1);;
                        'l10: while (i_2_10280 < 2) {
                            ux_7258 = (cx_7256 + i_2_10280);
                            uy_7259 = (cy_7257 + j_7242);
                            wx__7260 = (((ux_7258 + CC_7249) as f64) % (CC_7249 as f64));
                            wy__7261 = (((uy_7259 + CC_7249) as f64) % (CC_7249 as f64));
                            p_7262 = pts_7253.getf(((wy__7261 * (CC_7249 as f64)) + wx__7260));
                            dx_7263 = ((p_7262[0] + (((ux_7258 as f64) - wx__7260) * cs_7250)) - X_7254);
                            dy_7264 = ((p_7262[1] + (((uy_7259 as f64) - wy__7261) * cs_7250)) - Y_7255);
                            d_7245 = ((dx_7263 * dx_7263) + (dy_7264 * dy_7264));;
                            if (d_7245 < a_4_10276) {
                                b_4_10279 = a_4_10276;;
                                a_4_10276 = d_7245;;
                            } else {
                                if (d_7245 < b_4_10279) {
                                    b_4_10279 = d_7245;;
                                }
                            }
                            i_2_10280 = i_2_10280 + 1;
                        }
                        j_7242 = j_7242 + 1;
                    }
                    v_7246 = ((m::sqrt(b_4_10279) - m::sqrt(a_4_10276)) / cs_7250);;
                    self.g_G_7135.r().ca_.r().seti(((((f_7247 * 128) + y_3_10270) * 128) + x_4_10273), (if (v_7246 < 0.055) { 3 } else { (if (v_7246 < 0.115) { 2 } else { (if (v_7246 < 0.19) { 1 } else { 0 }) }) }));;
                    x_4_10273 = x_4_10273 + 1;
                }
                y_3_10270 = y_3_10270 + 1;
            }
            f_7247 = f_7247 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wnoise_616_1(&self, x_4045: f64, y_4046: i64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: i64 = 0;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9290: f64 = f64::NAN;
        let mut yf_2_9291: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9290 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9291 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9290)) + ((c_4053 - a_4051) * (yf_2_9291 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9290) * (yf_2_9291 as f64)));
    }

    fn f_peaks_1121(&self) {
        let mut n_7269: i64 = 0;
        let mut q_7270: [f64; 6] = <[f64; 6]>::u();
        let mut y_7271: i64 = 0;
        let mut d_7272: f64 = f64::NAN;
        let mut xl_7273: f64 = f64::NAN;
        let mut xr_7274: f64 = f64::NAN;
        let mut xs_7275: f64 = f64::NAN;
        let mut x_7276: i64 = 0;
        let mut i_7277: i64 = 0;
        let mut v_7278: f64 = f64::NAN;
        let mut lt_7279: bool = false;
        let mut h_7280: f64 = f64::NAN;
        let mut t_7281: f64 = f64::NAN;
        let mut x_2_10297: i64 = 0;
        let mut x_3_10298: i64 = 0;
        let mut h_3_10300: f64 = f64::NAN;
        let mut y_3_10302: i64 = 0;
        let mut y_4_10303: i64 = 0;
        let mut i_3_10305: i64 = 0;
        let mut i_4_10306: i64 = 0;
        let mut i_5_10307: i64 = 0;
        let mut v_3_10316: f64 = f64::NAN;
        x_7276 = 14;;
        'l1: while (x_7276 < 58) {
            h_7280 = (((3.6 * m::exp((-(m::sq((((x_7276 - 41) as f64) / 8.0)))))) + (2.2 * m::exp((-(m::sq((((x_7276 - 30) as f64) / 7.0))))))) - 0.5);;
            y_7271 = (23 - 1);;
            'l2: while (((23 - y_7271) as f64) <= h_7280) {
                i_7277 = ((y_7271 * 128) + x_7276);;
                self.g_G_7135.r().m_.r().seti(i_7277, 1);;
                self.g_G_7135.r().sn_.r().set(i_7277, 0.75);;
                { let t3 = (self.g_G_7135.r().sl_.get()); let t4 = i_7277; let t5 = { let t0 = (self.g_G_7135.r().ha_.get()); let t1 = i_7277; let t2 = 9; t0.seti(t1, t2); t2 }; t3.seti(t4, t5); };
                self.g_G_7135.r().sh_.r().seti(i_7277, (if (((23 - y_7271) as f64) > (h_7280 - 1.1)) { 3 } else { (if (x_7276 < 40) { 2 } else { 1 }) }));;
                self.g_G_7135.r().z_.r().set(i_7277, 0.86);;
                self.g_G_7135.r().L_.r().at(0).set(i_7277, 0.8);;
                self.g_G_7135.r().L_.r().at(1).set(i_7277, (if (((23 - y_7271) as f64) > (h_7280 - 1.2)) { 0.6 } else { 0.15 }));;
                self.g_G_7135.r().L_.r().at(2).set(i_7277, 0.3);;
                y_7271 = y_7271 - 1;
            }
            x_7276 = x_7276 + 1;
        }
        n_7269 = 0;;
        'l3: while (n_7269 < self.g_SPUR_7149.len()) {
            q_7270 = self.g_SPUR_7149.get(n_7269);;
            y_3_10302 = i64f(m::floor(q_7270[1]));;
            'l4: while (y_3_10302 < 25) {
                d_7272 = ((y_3_10302 as f64) - q_7270[1]);;
                if (d_7272 < 0.0) {
                    d_7272 = 0.0;;
                }
                t_7281 = m::pow(d_7272, 1.13);;
                xl_7273 = (((q_7270[0] - (q_7270[2] * t_7281)) - 0.4) - ((1.3 * (self.f_wnoise_616_0(((y_3_10302 as f64) * 0.8), ((n_7269 as f64) * 7.3)) - 0.35)) * m::min(1.0, d_7272)));;
                xr_7274 = (((q_7270[0] + (q_7270[3] * t_7281)) + 0.4) + ((1.3 * (self.f_wnoise_616_0(((y_3_10302 as f64) * 0.8), (((n_7269 as f64) * 7.3) + 3.0)) - 0.35)) * m::min(1.0, d_7272)));;
                xs_7275 = ((q_7270[0] + (q_7270[4] * d_7272)) + ((1.6 * (self.f_wnoise_616_0(((y_3_10302 as f64) * 0.55), (((n_7269 as f64) * 5.1) + 9.0)) - 0.5)) * m::min(1.0, (d_7272 * 0.5))));;
                x_2_10297 = 58.max(i64f(m::round(xl_7273)));;
                'l5: while ((x_2_10297 as f64) <= m::min(((128 - 1) as f64), xr_7274)) {
                    i_3_10305 = ((y_3_10302 * 128) + x_2_10297);;
                    lt_7279 = ((x_2_10297 as f64) < xs_7275);;
                    v_7278 = (if lt_7279 { (((0.62 + (0.22 * (self.f_wnoise_616_0((((x_2_10297 as f64) * 0.7) + (n_7269 as f64)), ((y_3_10302 as f64) * 0.35)) - 0.4))) + (if ((x_2_10297 as f64) < (xl_7273 + 1.3)) { 0.16 } else { 0.0 })) - (if ((xs_7275 - (x_2_10297 as f64)) < 1.1) { (-0.14) } else { 0.0 })) } else { ((0.14 + (0.2 * self.f_wnoise_616_0(((x_2_10297 as f64) * 0.8), (((y_3_10302 as f64) * 0.35) + (n_7269 as f64))))) + (if ((x_2_10297 as f64) > (xr_7274 - 0.8)) { 0.12 } else { 0.0 })) });;
                    v_7278 = (v_7278 + (((q_7270[5] * (if lt_7279 { 0.7 } else { 0.9 })) + (if (y_3_10302 > 21) { 0.12 } else { 0.0 })) - (if ((d_7272 < 2.5) && !lt_7279) { (-0.05) } else { 0.0 })));;
                    self.g_G_7135.r().m_.r().seti(i_3_10305, 10);;
                    { let t6 = (self.g_G_7135.r().sh_.get()); let t7 = i_3_10305; let t8 = self.f_clamp_2_1(i64f(m::floor((v_7278 * 5.0))), 0, 4); t6.seti(t7, t8); };
                    self.g_G_7135.r().z_.r().set(i_3_10305, (0.58 - (q_7270[5] * 0.6)));;
                    self.g_G_7135.r().L_.r().at(0).set(i_3_10305, (if lt_7279 { 0.95 } else { 0.55 }));;
                    self.g_G_7135.r().L_.r().at(1).set(i_3_10305, (if lt_7279 { (if ((x_2_10297 as f64) < (xl_7273 + 1.4)) { 1.05 } else { 0.72 }) } else { 0.08 }));;
                    self.g_G_7135.r().L_.r().at(2).set(i_3_10305, (if lt_7279 { (if ((x_2_10297 as f64) < (xl_7273 + 1.4)) { 0.95 } else { 0.55 }) } else { 0.1 }));;
                    { let t9 = (self.g_G_7135.r().sn_.get()); let t10 = i_3_10305; let t11 = (((0.12 + (((y_3_10302 - 3) as f64) * 0.042)) + (0.2 * self.f_wnoise_616_0(((x_2_10297 as f64) * 0.6), ((y_3_10302 as f64) * 0.6)))) + (if lt_7279 { 0.0 } else { 0.1 })); t9.set(t10, t11); };
                    { let t15 = (self.g_G_7135.r().sl_.get()); let t16 = i_3_10305; let t17 = { let t12 = (self.g_G_7135.r().ha_.get()); let t13 = i_3_10305; let t14 = 9; t12.seti(t13, t14); t14 }; t15.seti(t16, t17); };
                    x_2_10297 = x_2_10297 + 1;
                }
                y_3_10302 = y_3_10302 + 1;
            }
            n_7269 = n_7269 + 1;
        }
        x_3_10298 = 60;;
        'l6: while (x_3_10298 < 128) {
            h_3_10300 = ((1.6 + (1.4 * self.f_wnoise_616_1(((x_3_10298 as f64) * 0.45), 4))) + (if (x_3_10298 < 64) { (((x_3_10298 - 64) as f64) * 0.5) } else { 0.0 }));;
            y_4_10303 = 24;;
            'l7: while ((y_4_10303 as f64) > (24.0 - h_3_10300)) {
                i_4_10306 = ((y_4_10303 * 128) + x_3_10298);;
                self.g_G_7135.r().m_.r().seti(i_4_10306, 3);;
                v_3_10316 = (if ((y_4_10303 as f64) < (25.0 - h_3_10300)) { 0.75 } else { (0.2 + (0.25 * self.f_wnoise_616_1(((x_3_10298 as f64) * 0.9), y_4_10303))) });;
                { let t18 = (self.g_G_7135.r().sh_.get()); let t19 = i_4_10306; let t20 = self.f_clamp_2_1(i64f(m::floor((v_3_10316 * 5.0))), 0, 4); t18.seti(t19, t20); };
                self.g_G_7135.r().z_.r().set(i_4_10306, 0.42);;
                self.g_G_7135.r().L_.r().at(0).set(i_4_10306, 0.9);;
                self.g_G_7135.r().L_.r().at(1).set(i_4_10306, (if ((y_4_10303 as f64) < (25.0 - h_3_10300)) { 0.75 } else { 0.12 }));;
                self.g_G_7135.r().L_.r().at(2).set(i_4_10306, (if ((y_4_10303 as f64) < (25.0 - h_3_10300)) { 0.7 } else { 0.15 }));;
                self.g_G_7135.r().sn_.r().set(i_4_10306, 0.85);;
                { let t24 = (self.g_G_7135.r().sl_.get()); let t25 = i_4_10306; let t26 = { let t21 = (self.g_G_7135.r().ha_.get()); let t22 = i_4_10306; let t23 = 9; t21.seti(t22, t23); t23 }; t24.seti(t25, t26); };
                y_4_10303 = y_4_10303 - 1;
            }
            i_5_10307 = ((25 * 128) + x_3_10298);;
            if ((self.f_wnoise_616_1(((x_3_10298 as f64) * 0.12), 8) > 0.3) || (x_3_10298 < 72)) {
                self.g_G_7135.r().m_.r().seti(i_5_10307, 2);;
                self.g_G_7135.r().sh_.r().seti(i_5_10307, 3);;
                self.g_G_7135.r().z_.r().set(i_5_10307, 0.4);;
                self.g_G_7135.r().L_.r().at(0).set(i_5_10307, 0.9);;
                self.g_G_7135.r().L_.r().at(1).set(i_5_10307, 0.6);;
                self.g_G_7135.r().L_.r().at(2).set(i_5_10307, 0.6);;
                self.g_G_7135.r().sn_.r().set(i_5_10307, 0.7);;
                { let t30 = (self.g_G_7135.r().sl_.get()); let t31 = i_5_10307; let t32 = { let t27 = (self.g_G_7135.r().ha_.get()); let t28 = i_5_10307; let t29 = 9; t27.seti(t28, t29); t29 }; t30.seti(t31, t32); };
            }
            x_3_10298 = x_3_10298 + 1;
        }
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_shoreX_1105(&self, y_7232: i64) -> f64 {
        return (((-6.0 + (17.0 * self.f_smooth01_150_1(y_7232, 43, 52))) + (((y_7232 - 43) as f64) * 1.05)) + (0.8 * m::sin(((y_7232 as f64) * 0.6))));
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_m1_619_1(&self, v_4060: i64, n_4061: i64) -> f64 {
        let mut v_2_9292: f64 = f64::NAN;
        v_2_9292 = ((v_4060 as f64) % (n_4061 as f64));;
        return (if (v_2_9292 < 0.0) { (v_2_9292 + (n_4061 as f64)) } else { v_2_9292 });
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_bayer_32_0(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hailmap_1107_0(&self, x_7236: i64, y_7237: i64) -> f64 {
        return (((0.1 + (1.25 * self.f_wfbm_617((((x_7236 as f64) * 0.12) + 5.0), (((y_7237 as f64) * 0.24) + 8.0)))) - (if (self.f_hsh_615_1((((x_7236 as f64) * 7.13) + ((y_7237 as f64) * 13.7))) > 0.93) { 0.5 } else { 0.0 })) + (0.22 * (self.f_hsh_615_1((((x_7236 as f64) * 3.7) + ((y_7237 as f64) * 5.9))) - 0.5)));
    }

    fn f_lagoon_1122(&self) {
        let mut x_7282: i64 = 0;
        let mut y_7283: i64 = 0;
        let mut i_7284: i64 = 0;
        let mut a_7285: f64 = f64::NAN;
        let mut b_7286: f64 = f64::NAN;
        let mut d_7287: f64 = f64::NAN;
        let mut u_7288: f64 = f64::NAN;
        let mut w_7289: f64 = f64::NAN;
        let mut v_7290: f64 = f64::NAN;
        let mut sb_7291: f64 = f64::NAN;
        let mut a_2_10320: i64 = 0;
        let mut a_3_10321: f64 = f64::NAN;
        let mut a_4_10322: f64 = f64::NAN;
        let mut v_2_10328: f64 = f64::NAN;
        y_7283 = 23;;
        'l1: while (y_7283 < 64) {
            x_7282 = 0;;
            'l2: while (x_7282 < 128) {
                'c2: {
                    i_7284 = ((y_7283 * 128) + x_7282);;
                    if (self.g_G_7135.r().m_.r().geti(i_7284) != 0) {
                        self.g_G_7135.r().sd_.r().seti(i_7284, (-99));;
                        break 'c2;
                    }
                    sb_7291 = ((((x_7282 as f64) - self.f_shoreX_1105(y_7283)) * 0.55) + (if (y_7283 < 43) { (((43 - y_7283) as f64) * 0.8) } else { 0.0 }));;
                    if (y_7283 < 40) {
                        sb_7291 = 60.0;;
                    }
                    self.g_G_7135.r().sd_.r().set(i_7284, sb_7291);;
                    self.g_G_7135.r().m_.r().seti(i_7284, 11);;
                    { let t0 = (self.g_G_7135.r().z_.get()); let t1 = i_7284; let t2 = self.f_clamp_2_2((0.62 - (((y_7283 - 23) as f64) * 0.017)), 0.03, 0.62); t0.set(t1, t2); };
                    self.g_G_7135.r().L_.r().at(0).set(i_7284, 0.85);;
                    { let t6 = (self.g_G_7135.r().L_.r().get(1)); let t7 = i_7284; let t8 = { let t3 = (self.g_G_7135.r().L_.r().get(2)); let t4 = i_7284; let t5 = 0.5; t3.set(t4, t5); t5 }; t6.set(t7, t8); };
                    a_7285 = self.f_clamp_2_0((((y_7283 - 27) as f64) / 36.0), 0, 1);;
                    { let t9 = (self.g_G_7135.r().dp_.get()); let t10 = i_7284; let t11 = (if (y_7283 < 27) { 0.0 } else { self.f_clamp_2_0((((((0.06 + (0.66 * m::pow(a_7285, 0.85))) + (0.5 * m::exp(((-sb_7291) / 8.0)))) + (if (x_7282 > 58) { ((0.4 * m::exp((((-(y_7283 - 26)) as f64) / 2.6))) * self.f_smooth01_150_1(x_7282, 58, 66)) } else { 0.0 })) + (0.42 * (self.f_wnoise_616_0(((((x_7282 as f64) * 0.035) + ((y_7283 as f64) * 0.03)) + 4.0), (((y_7283 as f64) * 0.13) + 2.0)) - 0.5))) - ((0.1 * self.f_smooth01_150_1(x_7282, 96, 126)) * a_7285)), 0, 1) }); t9.set(t10, t11); };
                    { let t12 = (self.g_G_7135.r().ph_.get()); let t13 = i_7284; let t14 = i64f(m::floor((256.0 * self.f_m1_619_0(((self.g_G_7135.r().dp_.r().get(i_7284) * 2.4) + (1.3 * self.f_wnoise_616_0((((x_7282 as f64) * 0.03) + 9.0), ((y_7283 as f64) * 0.12)))), 1)))); t12.seti(t13, t14); };
                    a_2_10320 = (if (y_7283 > 25) { y_7283 } else { 25 });;
                    u_7288 = ((((x_7282 - 60) as f64) / ((a_2_10320 - 8) as f64)) * 40.0);;
                    w_7289 = (84.0 * m::log(((a_2_10320 - 8) as f64)));;
                    { let t15 = (self.g_G_7135.r().cu_.get()); let t16 = i_7284; let t17 = self.f_m1_619_1(i64f(m::floor((u_7288 + 960.0))), 128); t15.set(t16, t17); };
                    { let t18 = (self.g_G_7135.r().cv_.get()); let t19 = i_7284; let t20 = self.f_m1_619_1(i64f(m::floor(w_7289)), 128); t18.set(t19, t20); };
                    { let t21 = (self.g_G_7135.r().wu_.get()); let t22 = i_7284; let t23 = self.f_m1_619_1(i64f(m::floor(((u_7288 * 0.95) + 1291.0))), 128); t21.set(t22, t23); };
                    self.g_G_7135.r().wv_.r().seti(i_7284, i64f(m::floor((w_7289 * 0.66))));;
                    self.g_CORAL_7151.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7292: [f64; 4] = b0_; let mut n_7293: i64 = b1_;         let mut a_7294: f64 = f64::NAN;
        let mut b_7295: f64 = f64::NAN;
        let mut d_7296: f64 = f64::NAN;
        a_7294 = (((x_7282 as f64) - q_7292[0]) / q_7292[2]);
        b_7295 = (((y_7283 as f64) - q_7292[1]) / q_7292[3]);
        d_7296 = (((a_7294 * a_7294) + (b_7295 * b_7295)) + ((self.f_wnoise_616_0(((x_7282 as f64) * 0.3), (((y_7283 as f64) * 0.55) + ((n_7293 * 5) as f64))) - 0.5) * 1.3));
        if (d_7296 < 1.0) {
            self.g_G_7135.r().ch_.r().set(i_7284, m::max(self.g_G_7135.r().ch_.r().get(i_7284), (if (d_7296 < 0.5) { 1.0 } else { 0.55 })));;
        }
 });
                    a_3_10321 = (((x_7282 - 45) as f64) / 15.0);;
                    b_7286 = (((y_7283 - 47) as f64) / 4.6);;
                    d_7287 = ((a_3_10321 * a_3_10321) + (b_7286 * b_7286));;
                    v_7290 = (0.5 + (0.5 * m::sin(((m::atan2(b_7286, a_3_10321) * 9.0) + 1.0))));;
                    self.g_G_7135.r().ps_.r().seti(i_7284, (if (d_7287 < (0.25 + (0.75 * v_7290))) { 1 } else { 0 }));;
                    { let t24 = (self.g_G_7135.r().qt_.get()); let t25 = i_7284; let t26 = (1.0 - ((0.45 * (1.0 - self.f_smooth01_150_1(x_7282, 46, 58))) * self.f_smooth01_150_1(y_7283, 50, 55))); t24.set(t25, t26); };
                    if (sb_7291 < 7.0) {
                        v_2_10328 = (((0.6 + self.f_clamp_2_3(((-sb_7291) * 0.02), 0, 0.2)) + ((self.f_wnoise_616_0(((x_7282 as f64) * 0.12), ((y_7283 as f64) * 0.3)) - 0.5) * 0.3)) + ((self.f_bayer_32_0(x_7282, y_7283) - 0.5) * 0.06));;
                        { let t27 = (self.g_G_7135.r().sh_.get()); let t28 = i_7284; let t29 = self.f_clamp_2_1(i64f(m::floor((v_2_10328 * 5.0))), 0, 4); t27.seti(t28, t29); };
                        self.g_G_7135.r().L_.r().at(0).set(i_7284, 0.92);;
                        { let t30 = (self.g_G_7135.r().L_.r().get(1)); let t31 = i_7284; let t32 = (0.72 - (0.35 * self.f_smooth01_150_2(self.f_wnoise_616_0((((x_7282 as f64) * 0.12) - ((y_7283 as f64) * 0.2)), ((y_7283 as f64) * 0.5)), 0.5, 0.7))); t30.set(t31, t32); };
                        self.g_G_7135.r().L_.r().at(2).set(i_7284, 0.62);;
                        if (((y_7283 > 54) && (x_7282 > 4)) && (y_7283 < 58)) {
                            self.g_G_7135.r().L_.r().at(1).set(i_7284, 0.3);;
                            self.g_G_7135.r().L_.r().at(2).set(i_7284, 0.4);;
                        }
                        { let t33 = (self.g_G_7135.r().sn_.get()); let t34 = i_7284; let t35 = (0.35 + (0.75 * self.f_wnoise_616_0((((x_7282 as f64) * 0.16) + 4.0), ((y_7283 as f64) * 0.4)))); t33.set(t34, t35); };
                        { let t36 = (self.g_G_7135.r().ha_.get()); let t37 = i_7284; let t38 = self.f_hailmap_1107_0(x_7282, y_7283); t36.set(t37, t38); };
                        { let t39 = (self.g_G_7135.r().sl_.get()); let t40 = i_7284; let t41 = (0.2 + (0.85 * self.f_wfbm_617((((x_7282 as f64) * 0.1) + 2.0), ((y_7283 as f64) * 0.3)))); t39.set(t40, t41); };
                        a_4_10322 = m::abs(((((y_7283 - 51) as f64) - (((x_7282 - 2) as f64) * 0.45)) - m::sin(((x_7282 as f64) * 0.4))));;
                        self.g_G_7135.r().fl_.r().set(i_7284, (0.2 + (a_4_10322 * 0.35)));;
                    } else {
                        self.g_G_7135.r().fl_.r().seti(i_7284, 9);;
                    }
                }
                x_7282 = x_7282 + 1;
            }
            y_7283 = y_7283 + 1;
        }
    }

    fn f_bayer_32_1(&self, x_474: i64, y_475: f64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32f(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_hailmap_1107_1(&self, x_7236: f64, y_7237: f64) -> f64 {
        return (((0.1 + (1.25 * self.f_wfbm_617(((x_7236 * 0.12) + 5.0), ((y_7237 * 0.24) + 8.0)))) - (if (self.f_hsh_615_1(((x_7236 * 7.13) + (y_7237 * 13.7))) > 0.93) { 0.5 } else { 0.0 })) + (0.22 * (self.f_hsh_615_1(((x_7236 * 3.7) + (y_7237 * 5.9))) - 0.5)));
    }

    fn f_shelter_1124(&self) {
        let mut x_7297: i64 = 0;
        let mut y_7298: f64 = f64::NAN;
        let mut a_7299: f64 = f64::NAN;
        let mut b_7300: f64 = f64::NAN;
        let mut i_7301: f64 = f64::NAN;
        let mut m_7302: i64 = 0;
        let mut v_7303: f64 = f64::NAN;
        let mut L0_7304: f64 = f64::NAN;
        let mut L1_7305: f64 = f64::NAN;
        let mut L2_7306: f64 = f64::NAN;
        let mut n_7307: f64 = f64::NAN;
        let mut sn_7308: f64 = f64::NAN;
        let mut E_7309: f64 = f64::NAN;
        let mut Fl_7310: f64 = f64::NAN;
        let mut T_7311: f64 = f64::NAN;
        E_7309 = self.g_HUT_7140.eave_.get();
        Fl_7310 = self.g_HUT_7140.floor_.get();
        T_7311 = (E_7309 - 11.0);
        y_7298 = T_7311;;
        'l1: while (y_7298 <= (Fl_7310 + 1.0)) {
            x_7297 = 88;;
            'l2: while (x_7297 < 128) {
                'c2: {
                    i_7301 = ((y_7298 * 128.0) + (x_7297 as f64));;
                    a_7299 = m::abs((((x_7297 as f64) + 0.5) - self.g_HUT_7140.x_.get()));;
                    m_7302 = 0;;
                    sn_7308 = 9.0;;
                    if (((y_7298 >= E_7309) && (y_7298 < Fl_7310)) && (a_7299 < 11.5)) {
                        m_7302 = 6;;
                        v_7303 = (0.2 + ((0.5 * (y_7298 - E_7309)) / 13.0));;
                        L0_7304 = 0.8;;
                        L1_7305 = (if (x_7297 < 102) { 0.4 } else { 0.1 });;
                        L2_7306 = 0.12;;
                        if (((y_7298 > (E_7309 + 2.0)) && (y_7298 < (E_7309 + 9.0))) && (a_7299 > 3.0)) {
                            m_7302 = 4;;
                            v_7303 = (if ((i32i((x_7297 + (i32f(y_7298) >> (1 & 31)))) & i32i(1)) != 0) { 0.15 } else { 0.35 });;
                            L0_7304 = 0.35;;
                        }
                        if (y_7298 >= (E_7309 + 9.0)) {
                            m_7302 = 4;;
                            v_7303 = (if ((i32i((x_7297 + (i32f(y_7298) >> (1 & 31)))) & i32i(1)) != 0) { 0.3 } else { 0.6 });;
                            L0_7304 = 0.62;;
                            L1_7305 = (if (x_7297 < 106) { 0.7 } else { 0.25 });;
                            L2_7306 = (if (x_7297 < 106) { 0.4 } else { 0.15 });;
                            if (y_7298 == (E_7309 + 9.0)) {
                                m_7302 = 5;;
                                v_7303 = 0.7;;
                                L0_7304 = 0.9;;
                            }
                        }
                        if ((a_7299 > 5.4) && (a_7299 < 6.6)) {
                            m_7302 = 5;;
                            v_7303 = 0.45;;
                            L0_7304 = 0.65;;
                            L1_7305 = (if (x_7297 < 108) { 0.5 } else { 0.2 });;
                        }
                        if (a_7299 > 10.4) {
                            m_7302 = 5;;
                            v_7303 = (if (x_7297 < 108) { 0.75 } else { 0.45 });;
                            L0_7304 = 0.9;;
                            L1_7305 = (if (x_7297 < 108) { 1.0 } else { 0.15 });;
                            L2_7306 = (if (x_7297 < 108) { 0.85 } else { 0.2 });;
                        }
                    }
                    if ((y_7298 >= Fl_7310) && (a_7299 < 18.5)) {
                        m_7302 = 5;;
                        v_7303 = (if (y_7298 == Fl_7310) { 0.85 } else { 0.35 });;
                        L0_7304 = 0.92;;
                        L1_7305 = (if (y_7298 == Fl_7310) { 0.7 } else { 0.4 });;
                        L2_7306 = (if (y_7298 == Fl_7310) { 0.7 } else { 0.3 });;
                        if ((y_7298 == Fl_7310) && (a_7299 > 11.5)) {
                            sn_7308 = (0.75 + (0.2 * self.f_wnoise_616_1(((x_7297 as f64) * 0.6), 2)));;
                        }
                    }
                    if (y_7298 <= (E_7309 + 1.0)) {
                        b_7300 = ((4.0 + ((y_7298 - T_7311) * 1.12)) + (if (y_7298 > (E_7309 - 1.0)) { 0.6 } else { 0.0 }));;
                        if (y_7298 == T_7311) {
                            b_7300 = 3.2;;
                        }
                        if ((a_7299 < b_7300) && ((y_7298 <= E_7309) || (((x_7297 % 5) != 1) && ((x_7297 % 5) != 3)))) {
                            m_7302 = 4;;
                            n_7307 = ((y_7298 - T_7311) % 3.0);;
                            v_7303 = (((((0.62 + (if (n_7307 == 0.0) { 0.24 } else { (if (n_7307 == 2.0) { (-0.18) } else { 0.0 }) })) + ((self.f_hsh_615_1((((x_7297 as f64) * 1.7) + (((i32f(((y_7298 - T_7311) / 3.0)) | i32i(0)) * 9) as f64))) - 0.5) * 0.24)) - (if (y_7298 > E_7309) { 0.35 } else { 0.0 })) + (if (y_7298 < (T_7311 + 2.0)) { 0.2 } else { 0.0 })) - (if ((x_7297 as f64) > ((self.g_HUT_7140.x_.get() + 4.0) + ((y_7298 - T_7311) * 0.5))) { 0.14 } else { 0.0 }));;
                            sn_7308 = ((0.2 + ((y_7298 - T_7311) * 0.05)) + (0.4 * self.f_wnoise_616_0(((x_7297 as f64) * 0.4), (y_7298 * 0.5))));;
                            L0_7304 = 0.92;;
                            L1_7305 = (if ((x_7297 as f64) < ((self.g_HUT_7140.x_.get() - 3.0) - ((y_7298 - T_7311) * 0.35))) { 1.0 } else { (if (y_7298 < (T_7311 + 1.0)) { 0.85 } else { 0.24 }) });;
                            L2_7306 = (if ((x_7297 as f64) < ((self.g_HUT_7140.x_.get() - 1.0) - ((y_7298 - T_7311) * 0.2))) { 0.95 } else { (if (y_7298 < (T_7311 + 1.0)) { 0.8 } else { 0.22 }) });;
                        }
                    }
                    if !(m_7302 != 0) {
                        break 'c2;
                    }
                    v_7303 = (v_7303 + ((self.f_bayer_32_1(x_7297, y_7298) - 0.5) * 0.05));;
                    self.g_G_7135.r().m_.r().setif(i_7301, m_7302);;
                    { let t0 = (self.g_G_7135.r().sh_.get()); let t1 = i_7301; let t2 = self.f_clamp_2_1(i64f(m::floor((v_7303 * 5.0))), 0, 4); t0.setif(t1, t2); };
                    self.g_G_7135.r().z_.r().setf(i_7301, 0.12);;
                    self.g_G_7135.r().sd_.r().setif(i_7301, (-99));;
                    self.g_G_7135.r().sn_.r().setf(i_7301, sn_7308);;
                    self.g_G_7135.r().sl_.r().setf(i_7301, sn_7308);;
                    self.g_G_7135.r().fl_.r().setif(i_7301, 9);;
                    { let t3 = (self.g_G_7135.r().ha_.get()); let t4 = i_7301; let t5 = (if ((m_7302 == 4) && (y_7298 <= E_7309)) { (0.12 + self.f_hailmap_1107_1((((x_7297 as f64) * 1.3) + 40.0), (y_7298 * 0.8))) } else { (if ((y_7298 == Fl_7310) && (a_7299 > 11.5)) { (0.2 + (self.f_hsh_615_1(((x_7297 as f64) * 3.3)) * 0.7)) } else { 9.0 }) }); t3.setf(t4, t5); };
                    self.g_G_7135.r().L_.r().at(0).setf(i_7301, L0_7304);;
                    self.g_G_7135.r().L_.r().at(1).setf(i_7301, L1_7305);;
                    self.g_G_7135.r().L_.r().at(2).setf(i_7301, L2_7306);;
                }
                x_7297 = x_7297 + 1;
            }
            y_7298 = y_7298 + 1.0;
        }
    }

    fn f_build_1125(&self) {
        self.f_maps_1108();
        self.f_peaks_1121();
        self.f_lagoon_1122();
        self.f_shelter_1124();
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
        let mut c_2_7959: Arr<f64> = <Arr<f64>>::u();
        c_2_7959 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7959.get(0));
        g_341 = self.f_lin_9(c_2_7959.get(1));
        b_342 = self.f_lin_9(c_2_7959.get(2));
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
        let mut l_2_7960: f64 = f64::NAN;
        let mut m_2_7961: f64 = f64::NAN;
        let mut s_2_7962: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7960 = ((l_347 * l_347) * l_347);;
        m_2_7961 = ((m_348 * m_348) * m_348);;
        s_2_7962 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7960) - (3.3077115913 * m_2_7961)) + (0.2309699292 * s_2_7962))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7960) + (2.6097574011 * m_2_7961)) - (0.3413193965 * s_2_7962))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7960) - (0.7034186147 * m_2_7961)) + (1.707614701 * s_2_7962))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S19>> = <Arr<R<S19>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S6>, o_814: &R<S0>) -> R<S10> {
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = { let t2: f64 = f64::NAN; let t3: f64 = 0.0; let t4: f64 = 0.0; let t5: f64 = o_814.wind_.get(); let t6: f64 = 0.0; let t7: f64 = 0.0; let t8: f64 = (if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 }); let t9: Arr<f64> = Arr::<f64>::of(vec![]); let t10: f64 = 0.0; let t11: Arr<f64> = Arr::<f64>::of(vec![]); let t12: Arr<f64> = Arr::<f64>::of(vec![]); let t13: f64 = 0.0; let t14: f64 = 70.0; let t15: f64 = 48.0; let t16: f64 = (if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 }); let t17: f64 = 0.0; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 0.0; R::new(S5 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t10), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(f64::NAN)], x: Default::default(), sc_: Cell::new(Sym(0)), et_: Cell::new(Sym(0)), wt_: JC::new(<R<S12>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sws_: JC::new(<Arr<R<S13>>>::u()), rn_: JC::new(<Arr<R<S14>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), hb_: JC::new(<Arr<R<S15>>>::u()), fk_: JC::new(<Arr<R<S16>>>::u()), p_: JC::new(t9), rp_: JC::new(t11), sm_: JC::new(t12), sfr_: JC::new(<R<S17>>::u()) }) }; t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t21 = self.g_TOD_84.dg(o_814.tod_.get()); if t21.some() { t21 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t22 = c_813.dt_.get(); if tr(t22) { t22 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(130));
        if ((s_815.d[25].get()).is_nan()) {
            s_815.d[25].set(T_816.el_.get());;
            s_815.d[26].set(T_816.bx_.get());;
            s_815.d[27].set(T_816.by_.get());;
        }
        kk_820 = (1.0 - m::exp(((-dt_817) * 1.3)));
        {  let t23 = s_815.d[25].get(); let t24 = (t23 + ((T_816.el_.get() - s_815.d[25].get()) * kk_820)); s_815.d[25].set(t24);  };
        {  let t25 = s_815.d[26].get(); let t26 = (t25 + ((T_816.bx_.get() - s_815.d[26].get()) * kk_820)); s_815.d[26].set(t26);  };
        {  let t27 = s_815.d[27].get(); let t28 = (t27 + ((T_816.by_.get() - s_815.d[27].get()) * kk_820)); s_815.d[27].set(t28);  };
        {  let t29 = s_815.d[28].get(); let t30 = (t29 + ((o_814.wind_.get() - s_815.d[28].get()) * (1.0 - m::exp(((-dt_817) * 0.8))))); s_815.d[28].set(t30);  };
        wf_821 = (s_815.d[28].get() / 40.0);
        {  let t31 = s_815.d[29].get(); let t32 = (t31 + (dt_817 * (0.9 + (s_815.d[28].get() * 0.35)))); s_815.d[29].set(t32);  };
        {  let t33 = s_815.d[30].get(); let t34 = (t33 + (dt_817 * (0.7 + (wf_821 * 3.0)))); s_815.d[30].set(t34);  };
        if (storm_819 && (self.rng.next() < (dt_817 * 0.45))) {
            s_815.d[31].set(1.0);;
            s_815.d[34].set((8.0 + (self.rng.next() * 110.0)));;
            s_815.d[35].set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_815.d[31].set(m::max(0.0, (s_815.d[31].get() - (dt_817 * 4.5))));;
        {  let t35 = self.f_clamp_2_2((s_815.d[36].get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0.0, 1.0); s_815.d[36].set(t35); };
        el_822 = s_815.d[25].get();
        return { let t36: f64 = t_818; let t37: f64 = dt_817; let t38: R<S5> = s_815.clone(); let t39: f64 = el_822; let t40: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t41: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t42: f64 = (i64f(m::round(s_815.d[26].get())) as f64); let t43: f64 = (i64f(m::round(s_815.d[27].get())) as f64); let t44: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t45: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t46: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t47: f64 = s_815.d[28].get(); let t48: f64 = wf_821; let t49: f64 = s_815.d[29].get(); let t50: f64 = s_815.d[30].get(); let t51: f64 = s_815.d[31].get(); let t52: Sym = o_814.wx_.get(); let t53: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t54: bool = (o_814.wx_.get() == Sym(131)); let t55: bool = storm_819; let t56: bool = (o_814.wx_.get() != Sym(133)); let t57: bool = o_814.lights_.get(); let t58: f64 = o_814.haze_.get(); let t59: Sym = o_814.future_.get(); let t60: f64 = s_815.d[36].get(); R::new(S10 { t_: Cell::new(t36), dt_: Cell::new(t37), s_: JC::new(t38), el_: Cell::new(t39), sky_: JC::new(t40), sunA_: Cell::new(t41), bx_: Cell::new(t42), by_: Cell::new(t43), dayF_: Cell::new(t44), nightF_: Cell::new(t45), duskF_: Cell::new(t46), wind_: Cell::new(t47), wf_: Cell::new(t48), dr_: Cell::new(t49), sw_: Cell::new(t50), fl_: Cell::new(t51), wx_: Cell::new(t52), rain_: Cell::new(t53), snow_: Cell::new(t54), storm_: Cell::new(t55), cloudy_: Cell::new(t56), lights_: Cell::new(t57), haze_: Cell::new(t58), future_: Cell::new(t59), sa_: Cell::new(t60) }) };
    }

    fn f_ST_1178(&self) -> R<S5> {
        let mut this__7889: R<S5> = <R<S5>>::u();
        this__7889 = R::new(S5 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), sc_: Cell::new(Sym(0)), et_: Cell::new(Sym(0)), wt_: JC::new(<R<S12>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sws_: JC::new(<Arr<R<S13>>>::u()), rn_: JC::new(<Arr<R<S14>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), hb_: JC::new(<Arr<R<S15>>>::u()), fk_: JC::new(<Arr<R<S16>>>::u()), p_: JC::new(<Arr<f64>>::u()), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), sfr_: JC::new(<R<S17>>::u()) });
        this__7889.d[0].set(0.5);;
        this__7889.d[1].set(0.5);;
        this__7889.d[2].set(0.5);;
        this__7889.d[3].set(0.5);;
        this__7889.d[4].set(0.5);;
        this__7889.d[5].set(0.5);;
        this__7889.d[6].set(0.5);;
        this__7889.d[7].set(0.5);;
        this__7889.d[8].set(0.5);;
        this__7889.d[9].set(0.5);;
        this__7889.d[10].set(0.5);;
        this__7889.d[11].set(0.5);;
        this__7889.d[12].set(0.5);;
        this__7889.d[13].set(0.5);;
        this__7889.sc_.set(Sym(1));;
        this__7889.et_.set(Sym(1));;
        this__7889.d[14].set((false as i64 as f64));;
        this__7889.wt_.set(<R<S12>>::u());;
        this__7889.hw_.set(<Arr<f64>>::u());;
        this__7889.g_.set(<NMap<f64>>::u());;
        this__7889.sws_.set(<Arr<R<S13>>>::u());;
        this__7889.rn_.set(<Arr<R<S14>>>::u());;
        this__7889.rg_.set(<Arr<Arr<f64>>>::u());;
        this__7889.d[15].set(f64::NAN);;
        this__7889.hb_.set(<Arr<R<S15>>>::u());;
        this__7889.fk_.set(<Arr<R<S16>>>::u());;
        this__7889.d[16].set(f64::NAN);;
        this__7889.d[17].set(-1.0);;
        this__7889.d[18].set(-1.0);;
        this__7889.d[19].set(-1.0);;
        this__7889.d[20].set(-1.0);;
        this__7889.d[21].set(-1.0);;
        this__7889.d[22].set(-1.0);;
        this__7889.d[23].set(-1.0);;
        this__7889.d[24].set(-1.0);;
        return this__7889.clone();
    }

    fn f_ease__1126_0(&self, w_7312: &R<S12>, n_7313: Sym, dt_7314: f64, T_7315: i64) {
        let mut z_7316: Sym = Sym(0);
        let mut t_7317: f64 = f64::NAN;
        let mut i_7318: f64 = f64::NAN;
        if (w_7312.dg(n_7313) >= 1.0) {
            return;
        }
        t_7317 = m::min(1.0, (w_7312.dg(n_7313) + (dt_7314 / (T_7315 as f64))));
        i_7318 = ((1.0 - t_7317) / (1.0 - w_7312.dg(n_7313)));
        let t0 = w_7312.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(133), Sym(135), Sym(136), Sym(137), Sym(134)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            z_7316 = k_;
                { let t1 = z_7316; let t2 = w_7312.dg(t1); let t3 = (t2 * i_7318); w_7312.ds(t1, t3);  };
        }
        w_7312.ds(n_7313, t_7317);;
    }

    fn f_ease__1126_1(&self, w_7312: &Arr<f64>, n_7313: f64, dt_7314: f64, T_7315: i64) {
        let mut z_7316: i64 = 0;
        let mut t_7317: f64 = f64::NAN;
        let mut i_7318: f64 = f64::NAN;
        if (w_7312.getf(n_7313) >= 1.0) {
            return;
        }
        t_7317 = m::min(1.0, (w_7312.getf(n_7313) + (dt_7314 / (T_7315 as f64))));
        i_7318 = ((1.0 - t_7317) / (1.0 - w_7312.getf(n_7313)));
        let t0 = w_7312.clone();
        'l1: for i_ in 0..t0.len() {
            z_7316 = i_;
                { let t1 = z_7316; let t2 = w_7312.get(t1); let t3 = (t2 * i_7318); w_7312.set(t1, t3);  };
        }
        w_7312.setf(n_7313, t_7317);;
    }

    fn f_state_1127(&self, k_7319: &R<S10>, s_7320: &R<S5>, o_7321: &R<S0>) -> Sym {
        let mut sc_7322: Sym = Sym(0);
        let mut n_7323: f64 = f64::NAN;
        let mut i_7324: i64 = 0;
        let mut j_7325: i64 = 0;
        let mut w_7326: Sym = Sym(0);
        let mut q_7327: Sym = Sym(0);
        let mut dt_7328: f64 = f64::NAN;
        let mut a_7329: i64 = 0;
        let mut b_7330: Arr<f64> = <Arr<f64>>::u();
        let mut t_7331: f64 = f64::NAN;
        let mut v_7332: f64 = f64::NAN;
        let mut i_2_10338: i64 = 0;
        let mut w_3_10340: Sym = Sym(0);
        let mut q_3_10342: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut t_3_10345: f64 = f64::NAN;
        let mut t_4_10346: i64 = 0;
        let mut a_3_10348: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10349: i64 = 0;
        sc_7322 = (if (o_7321.page_.get().some() && (self.g_NUM_7129.dg(o_7321.page_.get())).some()) { o_7321.page_.get() } else { (if (o_7321.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7321.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7321.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7321.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7321.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7323 = { let t0 = ({ let t1: f64 = 0.0; let t2: f64 = 1.0; let t3: f64 = 2.0; R::new(S22 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }).dg(o_7321.tod_.get()); if tr(t0) { t0 } else { 0.0 } };
        dt_7328 = k_7319.dt_.get();
        if !s_7320.wt_.get().some() {
            s_7320.d[14].set((true as i64 as f64));;
            s_7320.wt_.set(R::new(S12 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), ord: Ord_::of(vec![]) }));;
            self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7333: Sym = b0_;         s_7320.wt_.r().ds(w_7333, 0.0);;
 });
            s_7320.wt_.r().ds(sc_7322, 1.0);;
            s_7320.hw_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));;
            s_7320.hw_.r().setf(n_7323, 1.0);;
            s_7320.g_.set(<NMap<f64>>::of());;
            s_7320.sc_.set(sc_7322);;
            s_7320.d[3].set(n_7323);;
            s_7320.d[4].set(99.0);;
            s_7320.d[2].set(0.3);;
            s_7320.d[7].set(0.0);;
            s_7320.d[6].set(0.0);;
            s_7320.d[0].set(0.0);;
            s_7320.d[8].set(0.0);;
        }
        if (s_7320.sc_.get() != sc_7322) {
            if ((((sc_7322 == Sym(133)) || (sc_7322 == Sym(136))) && tr(({ let t4: f64 = 1.0; let t5: f64 = 1.0; R::new(S23 { d: [Cell::new(t4), Cell::new(t5)], x: Default::default() }) }).dg(s_7320.sc_.get()))) && (s_7320.d[4].get() > 6.0)) {
                s_7320.d[16].set(0.0);;
            } else {
                if ((sc_7322 != Sym(133)) && (sc_7322 != Sym(136))) {
                    s_7320.d[16].set(f64::NAN);;
                }
            }
            s_7320.sc_.set(sc_7322);;
            s_7320.d[4].set(0.0);;
        }
        if !same(s_7320.d[3].get(), n_7323) {
            s_7320.d[3].set(n_7323);;
        }
        {  let t6 = s_7320.d[4].get(); let t7 = (t6 + dt_7328); s_7320.d[4].set(t7);  };
        self.f_ease__1126_0(&s_7320.wt_.get(), sc_7322, dt_7328, 10);
        self.f_ease__1126_1(&s_7320.hw_.get(), n_7323, dt_7328, 12);
        self.g_HWT_7160.set(s_7320.hw_.get());;
        i_7324 = 0;;
        'l1: while (i_7324 < 3) {
            if (self.g_HWT_7160.r().get(i_7324) < 0.001) {
                self.g_HWT_7160.r().set(i_7324, 0.0);;
            }
            i_7324 = i_7324 + 1;
        }
        self.g_KEYS_7130.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7334: Sym = b0_;         let mut v_7335: f64 = f64::NAN;
        v_7335 = 0.0;
        let t8 = s_7320.wt_.get();
        'l2: for k_ in t8.ord.keys(&[Sym(133), Sym(135), Sym(136), Sym(137), Sym(134)]) {
            let on_ = match k_ { _ => !t8.dg(k_).is_nan() };
            if !on_ { continue; }
            w_7326 = k_;
                v_7335 = (v_7335 + ({ let t9 = self.g_NUM_7129.dg(w_7326).dg(q_7334); if tr(t9) { t9 } else { 0.0 } } * s_7320.wt_.r().dg(w_7326)));;
        }
        self.g_P_7157.ds(q_7334, v_7335);;
 });
        let t10 = self.g_SLOW_7131.clone();
        'l3: for k_ in t10.ord.keys(&[Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(138), Sym(144), Sym(145), Sym(146)]) {
            let on_ = match k_ { _ => !t10.dg(k_).is_nan() };
            if !on_ { continue; }
            q_7327 = k_;
                v_7332 = s_7320.g_.r().get((q_7327.0 as f64));
                t_7331 = { let t11 = self.g_NUM_7129.dg(sc_7322).dg(q_7327); if tr(t11) { t11 } else { 0.0 } };;
                a_7329 = (if (q_7327 == Sym(138)) { 8 } else { 1 });;
                if v_7332.is_nan() {
                    v_7332 = t_7331;;
                } else {
                    if ((s_7320.d[4].get() > 4.0) || ((v_7332 > t_7331) && (s_7320.d[4].get() > 2.0))) {
                        v_7332 = (if (v_7332 < t_7331) { m::min(t_7331, (v_7332 + ((dt_7328 * (a_7329 as f64)) / self.g_SLOW_7131.dg(q_7327)))) } else { m::max(t_7331, (v_7332 - ((dt_7328 * (a_7329 as f64)) / (if ((q_7327 == Sym(139)) || (q_7327 == Sym(140))) { 9.0 } else { self.g_SLOW_7131.dg(q_7327) })))) });;
                    }
                }
                { let t12 = s_7320.g_.get(); let t13 = q_7327; let t14 = { let t15 = q_7327; let t16 = v_7332; self.g_P_7157.ds(t15, t16); t16 }; t12.set((t13.0 as f64), t14); };
        }
        {  let t17 = s_7320.d[2].get(); let t18 = (t17 + (dt_7328 / (6.5 - (2.2 * self.g_P_7157.d[3].get())))); s_7320.d[2].set(t18);  };
        {  let t19 = s_7320.d[7].get(); let t20 = (t19 + (dt_7328 * ((3.0 + (6.0 * self.g_P_7157.d[4].get())) + (3.0 * self.g_P_7157.d[5].get())))); s_7320.d[7].set(t20);  };
        {  let t21 = s_7320.d[6].get(); let t22 = (t21 + (dt_7328 * (0.1 + (0.035 * self.g_P_7157.d[6].get())))); s_7320.d[6].set(t22);  };
        {  let t23 = s_7320.d[0].get(); let t24 = (t23 + (dt_7328 * ((1.2 + (9.0 * self.g_P_7157.d[3].get())) + (2.0 * self.g_P_7157.d[7].get())))); s_7320.d[0].set(t24);  };
        {  let t25 = s_7320.d[8].get(); let t26 = (t25 + (dt_7328 * (0.055 + (0.05 * self.g_P_7157.d[6].get())))); s_7320.d[8].set(t26);  };
        self.g_CUR_7159.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7325 = 0;;
        'l4: while (j_7325 < 12) {
            let _ = self.g_CUR_7159.r().push(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));
            j_7325 = j_7325 + 1;
        }
        self.g_SK_7158.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_2_10338 = 0;;
        'l5: while (i_2_10338 < 3) {
            'c5: {
                if (s_7320.hw_.r().get(i_2_10338) < 0.001) {
                    break 'c5;
                }
                q_3_10342 = { let t27 = self.g_SK_7158.get(); let t28 = i_2_10338; let t29 = Arr::<Arr<f64>>::of(vec![]); t27.set(t28, t29.clone()); t29 };;
                j_2_10349 = 0;;
                'l6: while (j_2_10349 < 12) {
                    a_3_10348 = { let t30 = j_2_10349; let t31 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); q_3_10342.set(t30, t31.clone()); t31 };;
                    let t32 = s_7320.wt_.get();
                    'l7: for k_ in t32.ord.keys(&[Sym(133), Sym(135), Sym(136), Sym(137), Sym(134)]) {
                        let on_ = match k_ { _ => !t32.dg(k_).is_nan() };
                        if !on_ { continue; }
                        w_3_10340 = k_;
                            if (s_7320.wt_.r().dg(w_3_10340) > 0.001) {
                                b_7330 = self.g_LT_7132.dg(w_3_10340).at(i_2_10338).get(j_2_10349);;
                                t_3_10345 = s_7320.wt_.r().dg(w_3_10340);;
                                {  let t33 = a_3_10348.get(0); let t34 = (t33 + (b_7330.get(0) * t_3_10345)); a_3_10348.set(0, t34);  };
                                {  let t35 = a_3_10348.get(1); let t36 = (t35 + (b_7330.get(1) * t_3_10345)); a_3_10348.set(1, t36);  };
                                {  let t37 = a_3_10348.get(2); let t38 = (t37 + (b_7330.get(2) * t_3_10345)); a_3_10348.set(2, t38);  };
                            }
                    }
                    t_4_10346 = 0;;
                    'l8: while (t_4_10346 < 3) {
                        { let t39 = (self.g_CUR_7159.r().get(j_2_10349)); let t40 = t_4_10346; let t41 = t39.get(t40); let t42 = (t41 + (a_3_10348.get(t_4_10346) * s_7320.hw_.r().get(i_2_10338))); t39.set(t40, t42);  };
                        t_4_10346 = t_4_10346 + 1;
                    }
                    j_2_10349 = j_2_10349 + 1;
                }
            }
            i_2_10338 = i_2_10338 + 1;
        }
        self.g_P_7157.d[0].set((1.0 - s_7320.hw_.r().get(0)));;
        return sc_7322;
    }

    fn f_newswell_1141(&self, s_7440: &R<S5>, a_7441: f64, f_7442: f64) {
        let mut i_7443: i64 = 0;
        let mut e_7444: R<S13> = <R<S13>>::u();
        i_7443 = 0;;
        'l1: while (i_7443 < 6) {
            e_7444 = s_7440.sws_.r().get(i_7443);;
            if (e_7444.p_.get() >= 1.6) {
                e_7444.p_.set((-0.06));;
                e_7444.a_.set(a_7441);;
                e_7444.f_.set(f_7442);;
                {  let t0 = {  let t1 = s_7440.d[12].get(); let n_ = t1 + 1.0; s_7440.d[12].set(n_); t1 }; e_7444.n_.set(t0); };
                return;
            }
            i_7443 = i_7443 + 1;
        }
    }

    fn f_events_1140(&self, k_7432: &R<S10>, s_7433: &R<S5>) {
        let mut R_7434: Arr<Sym> = <Arr<Sym>>::u();
        let mut dt_7435: f64 = f64::NAN;
        let mut i_7436: i64 = 0;
        let mut e_7437: Sym = Sym(0);
        let mut q_7438: Arr<Sym> = <Arr<Sym>>::u();
        let mut a_7439: [f64; 8] = <[f64; 8]>::u();
        let mut i_2_10400: i64 = 0;
        let mut i_4_10402: i64 = 0;
        let mut i_5_10403: i64 = 0;
        let mut e_3_10405: R<S13> = <R<S13>>::u();
        R_7434 = self.g_ROUND_7174.dg(s_7433.sc_.get());
        dt_7435 = k_7432.dt_.get();
        if tr(s_7433.d[14].get()) {
            s_7433.d[9].set((if ((s_7433.sc_.get() == Sym(131)) || (s_7433.sc_.get() == Sym(147))) { 9.0 } else { 2.5 }));;
            s_7433.d[10].set(0.0);;
            s_7433.et_.set(s_7433.sc_.get());;
            s_7433.sws_.set(Arr::<R<S13>>::of(vec![]));;
            i_7436 = 0;;
            'l1: while (i_7436 < 6) {
                let _ = s_7433.sws_.r().push(R::new(S13 { p_: Cell::new(2.5), a_: Cell::new(1e-9), f_: Cell::new(1e-9), n_: Cell::new((i_7436 as f64)) }));
                i_7436 = i_7436 + 1;
            }
            s_7433.d[11].set(0.5);;
            s_7433.d[12].set(0.0);;
            s_7433.d[13].set(0.0);;
            if (s_7433.sc_.get() == Sym(130)) {
                i_2_10400 = 0;;
                'l2: while (i_2_10400 < 4) {
                    s_7433.sws_.r().at(i_2_10400).p_.set((0.2 + ((i_2_10400 as f64) * 0.27)));;
                    s_7433.sws_.r().at(i_2_10400).a_.set(1.0);;
                    s_7433.sws_.r().at(i_2_10400).f_.set(1.0);;
                    i_2_10400 = i_2_10400 + 1;
                }
            }
        }
        if (s_7433.et_.get() != s_7433.sc_.get()) {
            s_7433.et_.set(s_7433.sc_.get());;
            s_7433.d[10].set(0.0);;
            s_7433.d[9].set(m::max(s_7433.d[9].get(), 8.0));;
        }
        {  let t0 = s_7433.d[9].get(); let t1 = (t0 - dt_7435); s_7433.d[9].set(t1);  };
        if (((s_7433.d[9].get() <= 0.0) && (R_7434.getf((s_7433.d[10].get() % (R_7434.len() as f64))) == Sym(148))) && (m::max(self.g_P_7157.d[8].get(), self.g_P_7157.d[9].get()) < 0.7)) {
            s_7433.d[9].set(2.0);;
        }
        if (s_7433.d[9].get() <= 0.0) {
            e_7437 = R_7434.getf((s_7433.d[10].get() % (R_7434.len() as f64)));;
            {  let t2 = s_7433.d[10].get(); let n_ = t2 + 1.0; s_7433.d[10].set(n_);  };
            s_7433.d[9].set((if (e_7437 == Sym(149)) { 13.0 } else { (if (e_7437 == Sym(150)) { 19.0 } else { (if (e_7437 == Sym(151)) { 17.0 } else { 11.5 }) }) }));;
            if (e_7437 == Sym(152)) {
                s_7433.d[13].set(3.0);;
                s_7433.d[11].set(0.0);;
            } else {
                if (s_7433.dg(e_7437) < 0.0) {
                    s_7433.ds(e_7437, 0.0);;
                }
            }
        }
        q_7438 = Arr::<Sym>::of(vec![Sym(149), Sym(150), Sym(153), Sym(154), Sym(151), Sym(155), Sym(148), Sym(156)]);;
        a_7439 = [15.0, 27.0, 16.0, 11.0, 19.0, 6.0, 14.0, 9.0];;
        i_4_10402 = 0;;
        'l3: while (i_4_10402 < 8) {
            if (s_7433.dg(q_7438.get(i_4_10402)) >= 0.0) {
                { let t3 = q_7438.get(i_4_10402); let t4 = s_7433.dg(t3); let t5 = (t4 + dt_7435); s_7433.ds(t3, t5);  };
                if (s_7433.dg(q_7438.get(i_4_10402)) > vg(&a_7439, i_4_10402)) {
                    s_7433.ds(q_7438.get(i_4_10402), -1.0);;
                }
            }
            i_4_10402 = i_4_10402 + 1;
        }
        {  let t6 = s_7433.d[11].get(); let t7 = (t6 - dt_7435); s_7433.d[11].set(t7);  };
        if ((self.g_P_7157.d[5].get() > 0.25) && (s_7433.d[11].get() <= 0.0)) {
            self.f_newswell_1141(&s_7433, (0.55 + (0.45 * self.g_P_7157.d[5].get())), self.g_P_7157.d[5].get());
            {  let t8 = (3.1 + (0.9 * self.f_hsh_615_1((s_7433.d[12].get() * 3.3)))); s_7433.d[11].set(t8); };
        } else {
            if ((s_7433.d[13].get() > 0.0) && (s_7433.d[11].get() <= 0.0)) {
                self.f_newswell_1141(&s_7433, vgf(&([0.45, 0.7, 0.5]), (3.0 - s_7433.d[13].get())), 0.25);
                {  let t9 = s_7433.d[13].get(); let n_ = t9 - 1.0; s_7433.d[13].set(n_);  };
                s_7433.d[11].set(2.4);;
            }
        }
        i_5_10403 = 0;;
        'l4: while (i_5_10403 < 6) {
            e_3_10405 = s_7433.sws_.r().get(i_5_10403);;
            if (e_3_10405.p_.get() < 1.6) {
                {  let t10 = e_3_10405.p_.get(); let t11 = (t10 + (dt_7435 * (0.085 + (0.03 * self.g_P_7157.d[5].get())))); e_3_10405.p_.set(t11);  };
            }
            i_5_10403 = i_5_10403 + 1;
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

    fn f_make_595(&self, c_3777: &R<S29>) -> R<S17> {
        let mut f_3778: R<S17> = <R<S17>>::u();
        f_3778 = R::new(S17 { m_: JC::new(<R<S30>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(158)) { 1.0 } else { (if (c_3777.size_.get() == Sym(159)) { 0.66 } else { (if (c_3777.size_.get() == Sym(160)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_9118: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9118 = (K_3783 - 1);;
        'l2: while (i_2_9118 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9118) * ((i_2_9118 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9118);;
            o_3795.set(i_2_9118, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9118 = i_2_9118 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(161) } };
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
        let mut j_2_9102: i64 = 0;
        let mut f_2_9103: f64 = f64::NAN;
        let mut g_2_9104: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9103 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9104 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9102 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9103)) + (l_g_NZ_3703.get((a_3745 + j_2_9102)) * f_2_9103)) * (1.0 - g_2_9104)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9103)) + (l_g_NZ_3703.get((b_3746 + j_2_9102)) * f_2_9103)) * g_2_9104));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S17>) {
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
        let mut m_3824: R<S30> = <R<S30>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_9121: i64 = 0;
        let mut y_3_9122: i64 = 0;
        let mut y_4_9123: i64 = 0;
        let mut y_5_9124: i64 = 0;
        let mut y_6_9125: i64 = 0;
        let mut x_3_9127: i64 = 0;
        let mut x_4_9128: i64 = 0;
        let mut x_5_9129: i64 = 0;
        let mut d_3_9131: f64 = f64::NAN;
        let mut c_3_9133: i64 = 0;
        let mut c_4_9134: i64 = 0;
        let mut c_5_9135: i64 = 0;
        let mut b_3_9137: f64 = f64::NAN;
        let mut a_3_9139: f64 = f64::NAN;
        let mut a_4_9140: f64 = f64::NAN;
        let mut i_3_9142: i64 = 0;
        let mut i_4_9143: i64 = 0;
        let mut i_5_9144: i64 = 0;
        let mut p_3_9146: i64 = 0;
        let mut p_4_9147: f64 = f64::NAN;
        let mut j_3_9149: i64 = 0;
        let mut j_4_9150: i64 = 0;
        let mut q_3_9152: i64 = 0;
        let mut q_4_9153: f64 = f64::NAN;
        let mut g_3_9155: i64 = 0;
        let mut g_4_9156: f64 = f64::NAN;
        let mut g_5_9157: f64 = f64::NAN;
        let mut g_6_9158: f64 = f64::NAN;
        let mut g_7_9159: f64 = f64::NAN;
        let mut g_8_9160: f64 = f64::NAN;
        let mut e_3_9162: f64 = f64::NAN;
        let mut e_4_9163: R<S31> = <R<S31>>::u();
        let mut hi_3_9166: f64 = f64::NAN;
        let mut lo_3_9168: f64 = f64::NAN;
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
                g_3_9155 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9155, (a_3813 / d_3816));;
                    H_3822.set(g_3_9155, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9155, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9162 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9162 > 1.01) {
            i_3_9142 = 0;;
            'l5: while (i_3_9142 < A_3821.len()) {
                { let t0 = i_3_9142; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9142) - 0.45) * e_3_9162)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9142; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9142) - 0.4) * e_3_9162)), 0, 1); U_3823.set(t2, t3); };
                i_3_9142 = i_3_9142 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S30 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S31>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9127 = 0;;
        'l6: while (x_3_9127 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9127; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9127; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9121 = 0;;
            'l7: while (y_2_9121 < h_3806) {
                if (A_3821.get(((((y_2_9121 + 1) * s_3807) + x_3_9127) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9127) < 0) {
                        m_3824.ty_.r().seti(x_3_9127, y_2_9121);;
                    }
                    m_3824.by_.r().seti(x_3_9127, y_2_9121);;
                }
                y_2_9121 = y_2_9121 + 1;
            }
            x_3_9127 = x_3_9127 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S31>>::of(vec![]));;
        i_4_9143 = 0;;
        'l8: while (i_4_9143 < 2) {
            c_3_9133 = 0;; y_3_9122 = 1;;
            'l9: while (y_3_9122 <= h_3806) {
                if (A_3821.get(((y_3_9122 * s_3807) + (if (i_4_9143 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9133 = c_3_9133 + 1;
                }
                y_3_9122 = y_3_9122 + 1;
            }
            q_3_9152 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9143; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9133 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9133 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9163 = R::new(S31 { p_: JC::new(Ta::<i32>::new(((q_3_9152 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9152 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9152 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9152 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9163.clone());
            d_3_9131 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9143 * 40) as f64));;
            x_4_9128 = 0;;
            'l10: while (x_4_9128 < q_3_9152) {
                u_3802 = (((x_4_9128 as f64) + 0.5) / (q_3_9152 as f64));;
                j_3_9149 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9128 as f64) * 1.35)))));;
                if (i_4_9143 != 0) {
                    j_3_9149 = ((w_3805 - 1) - j_3_9149);;
                }
                g_4_9156 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9139 = self.f_cl_590_1((m::pow(g_4_9156, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9128 as f64) * 0.17) / sx_3803) + d_3_9131), 3.0) * 2.0) + self.f_nz_591(((((x_4_9128 as f64) * 0.45) / sx_3803) + d_3_9131), 9.0))))), 0.05, 1);;
                a_4_9140 = (1.0 - ((1.0 - a_3_9139) * m::min(1.0, ((x_4_9128 as f64) / 3.0))));;
                b_3_9137 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9128 as f64) * 0.09) / sx_3803) + d_3_9131), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9123 = (h_3806 - 1);;
                'l11: while (y_4_9123 >= 0) {
                    if (A_3821.get(((((y_4_9123 + 1) * s_3807) + j_3_9149) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9123 as f64);;
                        }
                        lo_3826 = (y_4_9123 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9123 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9123 = y_4_9123 - 1;
                }
                if ((x_4_9128 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9128 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9163.m_.r().set(x_4_9128, (0.85 * m::min(1.0, (((x_4_9128 + 1) as f64) / 4.0))));;
                y_5_9124 = 0;;
                'l12: while (y_5_9124 < h_3806) {
                    'c12: {
                        g_5_9157 = (b_3_9137 + ((((y_5_9124 as f64) + 0.5) - b_3_9137) / (if ((y_5_9124 as f64) < b_3_9137) { a_4_9140 } else { (0.2 + (0.8 * a_4_9140)) })));;
                        p_3_9146 = i64f(m::floor(g_5_9157));;
                        if (((p_3_9146 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9146 > (-5))) {
                            p_3_9146 = 0;;
                        }
                        c_4_9134 = ((y_5_9124 * q_3_9152) + x_4_9128);;
                        if ((p_3_9146 < 0) || (p_3_9146 >= h_3806)) {
                            e_4_9163.k_.r().seti(c_4_9134, 0);;
                            break 'c12;
                        }
                        e_4_9163.p_.r().seti(c_4_9134, ((p_3_9146 * w_3805) + j_3_9149));;
                        g_6_9158 = ((0.5 + (self.f_nz_591((((((x_4_9128 as f64) * 0.1) / sx_3803) + ((y_5_9124 as f64) * 0.05)) + d_3_9131), ((((y_5_9124 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9128 as f64) * 0.31) / sx_3803) + d_3_9131), ((((y_5_9124 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9163.k_.get(); let t15 = c_4_9134; let t16 = self.f_cl_590_0((((g_6_9158 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9146 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9163.k_.get(); let t18 = c_4_9134; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9128 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9159 = self.f_cl_590_0((((p_3_9146 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9163.v_.get(); let t22 = c_4_9134; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9159)) + (0.4 * self.f_nz_591(((((x_4_9128 as f64) * 0.13) / sx_3803) + d_3_9131), ((((y_5_9124 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9143 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9124 = y_5_9124 + 1;
                }
                x_4_9128 = x_4_9128 + 1;
            }
            i_4_9143 = i_4_9143 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9144 = 0;;
        'l13: while (i_5_9144 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9144)) {
                y_6_9125 = 0;;
                'l14: while (y_6_9125 < h_3806) {
                    'c14: {
                        x_5_9129 = 0;;
                        'l15: while ((x_5_9129 < w_3805) && (A_3821.get((((y_6_9125 + 1) * s_3807) + (if (i_5_9144 != 0) { (w_3805 - x_5_9129) } else { (x_5_9129 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9125 * w_3805) + (if (i_5_9144 != 0) { ((w_3805 - 1) - x_5_9129) } else { x_5_9129 })), 1);;
                            x_5_9129 = x_5_9129 + 1;
                        }
                        if (x_5_9129 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9150 = 0;;
                        'l16: while ((j_4_9150 < 26) && ((x_5_9129 + j_4_9150) < w_3805)) {
                            c_5_9135 = (if (i_5_9144 != 0) { (((w_3805 - 1) - x_5_9129) - j_4_9150) } else { (x_5_9129 + j_4_9150) });;
                            g_8_9160 = ((0.45 + (self.f_nz_591(((((c_5_9135 as f64) * 0.09) / sx_3803) + ((i_5_9144 * 40) as f64)), ((((y_6_9125 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9135 as f64) * 0.3) / sx_3803), ((((y_6_9125 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9125 * w_3805) + c_5_9135); let t26 = m::max(m_3824.F_.r().get(((y_6_9125 * w_3805) + c_5_9135)), (1.0 - self.f_cl_590_0((((j_4_9150 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9160, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9125 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9135 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9125 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9150 = j_4_9150 + 1;
                        }
                    }
                    y_6_9125 = y_6_9125 + 1;
                }
            }
            i_5_9144 = i_5_9144 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9147 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9153 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9147) + (((v3_3801 - 0.5) * q_4_9153) * 0.4)));;
        lo_3_9168 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9166 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9168 = { let a_ = f_3796.rest_.get(); hi_3_9166 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9168, hi_3_9166))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S17>, w_3831: f64, t_3832: f64) -> R<S17> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S30> = <R<S30>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9169: f64 = f64::NAN;
        let mut p_2_9170: i64 = 0;
        let mut p_3_9171: f64 = f64::NAN;
        let mut p_4_9172: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9173: i64 = 0;
        let mut a_3_9174: f64 = f64::NAN;
        let mut u_2_9175: f64 = f64::NAN;
        let mut u_3_9176: f64 = f64::NAN;
        let mut u_4_9177: f64 = f64::NAN;
        let mut i_3_9179: i64 = 0;
        let mut k_3_9181: f64 = f64::NAN;
        let mut k_4_9182: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9169 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9169 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9169) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9169);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9169);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9169 < 0.004)) {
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
        if ((w_2_9169 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9169 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9173 = 0;;
            'l1: while (a_2_9173 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9173 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9170 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9170 > 0) && ((p_2_9170 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9170) - m_3838.ty_.r().geti(p_2_9170)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9173 = a_2_9173 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9171 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9171) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9171) as f64)) + (((m_3838.by_.r().getif(p_3_9171) - m_3838.ty_.r().getif(p_3_9171)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9174 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9172 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9172 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9179 = 0;;
            'l2: while (i_3_9179 < p_4_9172.len()) {
                'c2: {
                    u_2_9175 = (f_3830.ub_.get() - p_4_9172.at(i_3_9179)[0]);;
                    if (u_2_9175 < 0.0) {
                        break 'c2;
                    }
                    u_3_9176 = ((if (u_2_9175 < 0.07) { (u_2_9175 / 0.07) } else { m::exp(((-(u_2_9175 - 0.07)) * 4.2)) }) * p_4_9172.at(i_3_9179)[1]);;
                    if (u_3_9176 >= a_3_9174) {
                        a_3_9174 = u_3_9176;;
                        {  let t16 = ((if (((i_3_9179 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9179) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9179 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9179 = i_3_9179 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9177 = ((f_3830.ub_.get() - p_4_9172.at(1)[0]) - 0.03);;
                k_3_9181 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9177 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9177 < k_3_9181) { 1.0 } else { m::exp(((-(u_4_9177 - k_3_9181)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9182 = (self.f_cl_590_0(((w_2_9169 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9174 < 0.02) { 1e-9 } else { (a_3_9174 * k_4_9182) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9182)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1132(&self, k_7358: &R<S10>, s_7359: &R<S5>) {
        let mut f_7360: R<S17> = <R<S17>>::u();
        f_7360 = { let t0 = s_7359.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S29 { id_: Cell::new(Sym(157)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(26.0), top_: Cell::new(0.0), base_: Cell::new(15.0), ground_: Cell::new(21.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([8.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(158)) })); s_7359.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7360, self.f_smooth01_150_3(s_7359.wt_.r().d[3].get(), 0, 0.45), k_7358.t_.get());
        {  let t2 = (if ((s_7359.d[41].get()).is_nan()) { ((if tr(f_7360.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_2((s_7359.d[41].get() + ((if tr(f_7360.on_.get()) { (-k_7358.dt_.get()) } else { k_7358.dt_.get() }) / 1.5)), 0.0, 1.0) }); s_7359.d[41].set(t2); };
    }

    fn f_px_20(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7964: i64 = 0;
        let mut y_2_7965: i64 = 0;
        let mut c_2_7966: Arr<f64> = <Arr<f64>>::u();
        x_2_7964 = i64f(m::floor(x_367));;
        y_2_7965 = i64f(m::floor(y_368));;
        if (((((x_2_7964 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7964 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7965 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7965 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7966 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7965 * 128) + x_2_7964) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7966.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7966.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7966.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7966.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7966.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7966.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_bl3_618(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_puff_659(&self, cx_4311: f64, cy_4312: f64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: f64 = f64::NAN;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9388: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9388 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max(i64f(m::floor((cx_4311 - (r_4313 as f64)))));
        x1_4320 = m::min(((128 - 1) as f64), (cx_4311 + (r_4313 as f64)));
        y1_4321 = m::min(((64 - 1) as f64), (cy_4312 + (r_4313 as f64)));
        q_4322 = ((1.0 / (r_4313 as f64)) / (r_4313 as f64));
        y_4317 = 0.max(i64f(m::floor((cy_4312 - (r_4313 as f64)))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while ((x_4316 as f64) <= x1_4320) {
                d_4318 = (((((x_4316 as f64) - cx_4311) * ((x_4316 as f64) - cx_4311)) + (((y_4317 as f64) - cy_4312) * ((y_4317 as f64) - cy_4312))) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9388, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_disc_27(&self, cx_413: f64, cy_414: i64, r_415: i64, c_416: &Arr<f64>, a_417: f64) {
        let mut rr_418: f64 = f64::NAN;
        let mut j_419: i64 = 0;
        let mut i_420: i64 = 0;
        rr_418 = (((r_415 * r_415) as f64) + ((r_415 as f64) * 0.6));
        j_419 = (-r_415);
        'l1: while (j_419 <= r_415) {
            i_420 = (-r_415);
            'l2: while (i_420 <= r_415) {
                if ((((i_420 * i_420) + (j_419 * j_419)) as f64) <= rr_418) {
                    self.f_px_20((cx_413 + (i_420 as f64)), ((cy_414 + j_419) as f64), &c_416, a_417);
                }
                i_420 = i_420 + 1;
            }
            j_419 = j_419 + 1;
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7955: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7956: Arr<f64> = <Arr<f64>>::u();
        a_2_7955 = self.f_C_1(&a_324);;
        b_2_7956 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7955.get(0) + ((b_2_7956.get(0) - a_2_7955.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7955.get(1) + ((b_2_7956.get(1) - a_2_7955.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7955.get(2) + ((b_2_7956.get(2) - a_2_7955.get(2)) * t_326)))) as f64)]);
    }

    fn f_trades_1135(&self, k_7384: &R<S10>, s_7385: &R<S5>, c0_7386: &Arr<f64>, c1_7387: &Arr<f64>) {
        let mut p_7388: f64 = f64::NAN;
        let mut md_7389: Arr<f64> = <Arr<f64>>::u();
        p_7388 = s_7385.wt_.r().d[2].get();
        md_7389 = self.f_mix_4(&c0_7386, &c1_7387, 0.6);
        if (p_7388 < 0.01) {
            return;
        }
        (Arr::<[f64; 3]>::of(vec![[0.0, 4.0, 12.0], [2.0, 38.0, 7.0], [3.0, 63.0, 14.0], [4.0, 88.0, 11.0], [1.0, 122.0, 8.0], [3.0, 141.0, 15.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_7390: [f64; 3] = b0_; let mut n_7391: i64 = b1_;         let mut R_7392: Arr<Sym> = <Arr<Sym>>::u();
        let mut h_7393: i64 = 0;
        let mut w_7394: i64 = 0;
        let mut i_7395: i64 = 0;
        let mut j_7396: i64 = 0;
        let mut ch_7397: Sym = Sym(0);
        let mut x0_7398: i64 = 0;
        let mut pw_7399: f64 = f64::NAN;
        R_7392 = self.g_TRD_7168.getf(q_7390[0]);
        h_7393 = R_7392.len();
        w_7394 = self.st.len(R_7392.get(0));
        x0_7398 = i64f(m::floor((self.f_m1_619_0(((q_7390[1] + (s_7385.d[0].get() * (1.1 - (q_7390[2] * 0.045)))) + 24.0), 164) - 24.0)));
        pw_7399 = self.f_clamp_2_0(((p_7388 * 1.5) - ((n_7391 as f64) * 0.08)), 0, 1);
        j_7396 = 0;;
        'l1: while (j_7396 < h_7393) {
            i_7395 = 0;;
            'l2: while (i_7395 < w_7394) {
                'c2: {
                    ch_7397 = self.st.char_at(R_7392.get(j_7396), (i_7395 as f64));;
                    if ((ch_7397 == Sym(48)) || ((((0.55 * (((h_7393 - 1) - j_7396) as f64)) / (h_7393 as f64)) + (((0.75 * m::abs(((i_7395 as f64) - ((w_7394 as f64) / 2.0)))) / (w_7394 as f64)) * 2.0)) > (pw_7399 * 1.35))) {
                        break 'c2;
                    }
                    self.f_px_20(((x0_7398 + i_7395) as f64), (((q_7390[2] - (h_7393 as f64)) + 1.0) + (j_7396 as f64)), &(if (ch_7397 == Sym(121)) { c1_7387.clone() } else { (if (ch_7397 == Sym(111)) { md_7389.clone() } else { c0_7386.clone() }) }), (m::min(1.0, (pw_7399 * 1.6)) * (if (q_7390[2] > 13.0) { 0.8 } else { 1.0 })));
                }
                i_7395 = i_7395 + 1;
            }
            j_7396 = j_7396 + 1;
        }
 });
    }

    fn f_heaven_1133(&self, k_7361: &R<S10>, s_7362: &R<S5>) {
        let l_g_SR_7165 = self.g_SR_7165.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7363: i64 = 0;
        let mut y_7364: i64 = 0;
        let mut i_7365: i64 = 0;
        let mut f_7366: f64 = f64::NAN;
        let mut c_7367: [f64; 3] = <[f64; 3]>::u();
        let mut a_7368: Arr<f64> = <Arr<f64>>::u();
        let mut v_7369: f64 = f64::NAN;
        let mut w_7370: Arr<f64> = <Arr<f64>>::u();
        let mut N_7371: i64 = 0;
        let mut j_7372: i64 = 0;
        let mut open_7373: f64 = f64::NAN;
        let mut sa_7374: f64 = f64::NAN;
        let mut up_7375: f64 = f64::NAN;
        let mut sy_7376: f64 = f64::NAN;
        let mut my_7377: f64 = f64::NAN;
        let mut sv_7378: f64 = f64::NAN;
        let mut d_7379: i64 = 0;
        let mut c0_7380: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7381: Arr<f64> = <Arr<f64>>::u();
        let mut cov_7382: f64 = f64::NAN;
        let mut y_2_10360: i64 = 0;
        let mut y_3_10361: i64 = 0;
        let mut y_4_10362: i64 = 0;
        let mut i_2_10363: i64 = 0;
        let mut i_3_10364: i64 = 0;
        let mut f_2_10365: f64 = f64::NAN;
        let mut f_4_10367: f64 = f64::NAN;
        let mut f_5_10368: f64 = f64::NAN;
        let mut f_6_10369: f64 = f64::NAN;
        let mut x_3_10373: i64 = 0;
        let mut x_4_10374: i64 = 0;
        let mut x_5_10375: i64 = 0;
        let mut a_3_10377: f64 = f64::NAN;
        let mut a_4_10378: f64 = f64::NAN;
        let mut a_5_10379: f64 = f64::NAN;
        let mut v_3_10381: f64 = f64::NAN;
        w_7370 = s_7362.hw_.get();
        N_7371 = 9;
        y_7364 = 0;; i_7365 = 0;;
        'l1: while (y_7364 < 23) {
            f_7366 = (((i64f(m::floor((((y_7364 as f64) / 23.0) * (N_7371 as f64)))) as f64) / ((N_7371 - 1) as f64)) * 2.0);;
            j_7372 = (if (f_7366 < 1.0) { 0 } else { 1 });
            f_2_10365 = m::min(1.0, (f_7366 - (j_7372 as f64)));;
            c_7367 = Arr::of([0.0, 1.0, 2.0].to_vec()).mapv::<f64, 3>(|b0_: f64, b1_: i64| -> f64 { let mut n_7383: f64 = b0_;         return (self.g_CUR_7159.r().at(j_7372).getf(n_7383) + ((self.g_CUR_7159.r().at((j_7372 + 1)).getf(n_7383) - self.g_CUR_7159.r().at(j_7372).getf(n_7383)) * f_2_10365));
 });;
            l_g_SR_7165.set((y_7364 * 3), c_7367[0]);;
            l_g_SR_7165.set(((y_7364 * 3) + 1), c_7367[1]);;
            l_g_SR_7165.set(((y_7364 * 3) + 2), c_7367[2]);;
            x_7363 = 0;;
            'l2: while (x_7363 < 128) {
                l_g_fb_5.set(i_7365, c_7367[0]);;
                l_g_fb_5.set((i_7365 + 1), c_7367[1]);;
                l_g_fb_5.set((i_7365 + 2), c_7367[2]);;
                x_7363 = x_7363 + 1; i_7365 = (i_7365 + 3);;
            }
            y_7364 = y_7364 + 1;
        }
        open_7373 = self.f_clamp_2_0((((1.0 - (self.g_P_7157.d[10].get() * 1.2)) - (self.g_P_7157.d[7].get() * 0.9)) - self.g_P_7157.d[11].get()), 0, 1);
        sa_7374 = (open_7373 * self.f_smooth01_150_0(w_7370.get(2), 0.5, 1));
        if (sa_7374 > 0.02) {
            i_2_10363 = 0;;
            'l3: while (i_2_10363 < 44) {
                x_3_10373 = i64f(m::floor((self.f_hsh_615_1(((i_2_10363 as f64) * 3.1)) * 128.0)));;
                y_2_10360 = i64f(m::floor((self.f_hsh_615_1(((i_2_10363 as f64) * 7.7)) * 15.0)));;
                self.f_px_20((x_3_10373 as f64), (y_2_10360 as f64), &(if ((i_2_10363 % 5) != 0) { Arr::of(vec![208.0, 220.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7374 * (0.4 + (0.5 * self.f_hsh_615_1(((i_2_10363 as f64) * 1.9))))) * (if (x_3_10373 < 62) { 0.6 } else { 1.0 })));
                i_2_10363 = i_2_10363 + 1;
            }
        }
        up_7375 = self.f_smooth01_150_4(w_7370.get(0), 0, 1);
        sy_7376 = ((self.g_SUN_7141[1] - (40.0 * up_7375)) + ((16.0 * w_7370.get(2)) * (1.0 - up_7375)));
        my_7377 = (self.g_MOON_7142[1] + (20.0 * (1.0 - self.f_smooth01_150_3(w_7370.get(2), 0, 0.9))));
        sv_7378 = self.f_smooth01_150_2(self.g_P_7157.d[12].get(), 0.25, 0.8);
        if (w_7370.get(1) > 0.02) {
            a_7368 = self.g_SK_7158.r().at(1).get(4);;
            self.f_puff_659(self.g_SUN_7141[0], m::min(sy_7376, 21.0), 40, &a_7368, ((0.7 * w_7370.get(1)) * (0.3 + (0.7 * self.g_P_7157.d[12].get()))));
            if (self.g_P_7157.d[12].get() > 0.05) {
                self.f_puff_659(self.g_SUN_7141[0], sy_7376, 13, &Arr::of(vec![255.0, 240.0, 184.0]), (((0.75 * self.g_P_7157.d[12].get()) * m::min(1.0, (w_7370.get(1) * 3.0))) * s_7362.d[41].get()));
                self.f_disc_27(self.g_SUN_7141[0], i64f(m::round(sy_7376)), 4, &Arr::of(vec![255.0, 248.0, 212.0]), ((sv_7378 * m::min(1.0, (w_7370.get(1) * 3.0))) * s_7362.d[41].get()));
            }
        }
        if ((w_7370.get(2) > 0.02) && (self.g_P_7157.d[12].get() > 0.05)) {
            self.f_puff_659(self.g_MOON_7142[0], my_7377, 15, &self.g_SK_7158.r().at(2).get(4), (((0.5 * self.g_P_7157.d[12].get()) * w_7370.get(2)) * s_7362.d[41].get()));
            a_3_10377 = ((sv_7378 * w_7370.get(2)) * s_7362.d[41].get());;
            self.f_disc_27(self.g_MOON_7142[0], i64f(m::round(my_7377)), 3, &Arr::of(vec![248.0, 246.0, 232.0]), a_3_10377);
            self.f_px_20((self.g_MOON_7142[0] + 1.0), ((i64f(m::round(my_7377)) - 1) as f64), &Arr::of(vec![216.0, 218.0, 223.0]), a_3_10377);
            self.f_px_20((self.g_MOON_7142[0] - 1.0), ((i64f(m::round(my_7377)) + 1) as f64), &Arr::of(vec![224.0, 226.0, 230.0]), a_3_10377);
        }
        d_7379 = i64f(m::floor(s_7362.d[0].get()));
        c0_7380 = self.g_CUR_7159.r().get(6);
        c1_7381 = self.g_CUR_7159.r().get(7);
        if (self.g_P_7157.d[10].get() > 0.02) {
            y_3_10361 = 0;; i_3_10364 = 0;;
            'l4: while (y_3_10361 < 23) {
                x_4_10374 = 0;;
                'l5: while (x_4_10374 < 128) {
                    v_7369 = self.g_G_7135.r().st_.r().get((((y_3_10361 + 8) * 256) + (i32i((x_4_10374 - (i32i(d_7379) >> (1 & 31)))) & i32i(255))));;
                    a_4_10378 = (self.f_clamp_2_0((((v_7369 - 0.78) + (self.g_P_7157.d[10].get() * 0.5)) * 5.0), 0, 1) * (if (y_3_10361 > 17) { (((23 - y_3_10361) as f64) / 6.0) } else { 1.0 }));;
                    if (a_4_10378 > 0.0) {
                        f_4_10367 = self.f_clamp_2_0((((self.g_G_7135.r().st_.r().get((((i32i((y_3_10361 + 9)) & i32i(63)) * 256) + (i32i((x_4_10374 - (i32i(d_7379) >> (1 & 31)))) & i32i(255)))) - 0.36) * 3.0) + ((y_3_10361 as f64) * 0.012)), 0, 1);;
                        f_5_10368 = ((i64f(m::floor((f_4_10367 * 4.0))) as f64) / 4.0);;
                        cov_7382 = (a_4_10378 * 0.85);;
                        { let t0 = i_3_10364; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7380.get(0) + ((c1_7381.get(0) - c0_7380.get(0)) * f_5_10368)) - (l_g_fb_5.geti(i_3_10364) as f64)) * cov_7382)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_3_10364 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7380.get(1) + ((c1_7381.get(1) - c0_7380.get(1)) * f_5_10368)) - (l_g_fb_5.geti((i_3_10364 + 1)) as f64)) * cov_7382)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_3_10364 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7380.get(2) + ((c1_7381.get(2) - c0_7380.get(2)) * f_5_10368)) - (l_g_fb_5.geti((i_3_10364 + 2)) as f64)) * cov_7382)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_4_10374 = x_4_10374 + 1; i_3_10364 = (i_3_10364 + 3);;
                }
                y_3_10361 = y_3_10361 + 1;
            }
        }
        self.f_trades_1135(&k_7361, &s_7362, &c0_7380, &c1_7381);
        if (self.g_P_7157.d[7].get() > 0.02) {
            x_5_10375 = 0;;
            'l6: while (x_5_10375 < 128) {
                f_6_10369 = ((((9.5 + (6.0 * self.f_smooth01_150_1(x_5_10375, 62, 118))) - ((3.0 * self.f_smooth01_150_1(x_5_10375, 26, 52)) * (1.0 - self.f_smooth01_150_1(x_5_10375, 60, 84)))) + ((self.g_G_7135.r().nb_.r().get(((10 * 256) + (i32i((x_5_10375 - (i32i(d_7379) >> (1 & 31)))) & i32i(255)))) - 0.5) * 9.0)) - ((1.0 - self.g_P_7157.d[7].get()) * 18.0));;
                y_4_10362 = 0;;
                'l7: while ((y_4_10362 as f64) < m::min(((23 - 2) as f64), f_6_10369)) {
                    v_3_10381 = self.f_clamp_2_0(((f_6_10369 - (y_4_10362 as f64)) / 4.0), 0, 1);;
                    a_5_10379 = self.f_clamp_2_0(((0.15 + ((f_6_10369 - (y_4_10362 as f64)) * 0.09)) + (self.g_G_7135.r().st_.r().get(((y_4_10362 * 256) + (i32i((x_5_10375 - (i32i(d_7379) >> (1 & 31)))) & i32i(255)))) - 0.5)), 0, 1);;
                    self.f_bl3_618((((y_4_10362 * 128) + x_5_10375) * 3), &Arr::<f64>::of(vec![(c1_7381.get(0) + ((c0_7380.get(0) - c1_7381.get(0)) * a_5_10379)), (c1_7381.get(1) + ((c0_7380.get(1) - c1_7381.get(1)) * a_5_10379)), (c1_7381.get(2) + ((c0_7380.get(2) - c1_7381.get(2)) * a_5_10379))]), (v_3_10381 * 0.95));
                    y_4_10362 = y_4_10362 + 1;
                }
                x_5_10375 = x_5_10375 + 1;
            }
        }
    }

    fn f_flash_1139(&self, k_7429: &R<S10>, s_7430: &R<S5>) -> R<S20> {
        let mut f_7431: R<S17> = <R<S17>>::u();
        f_7431 = s_7430.sfr_.get();
        return R::new(S20 { a_: Cell::new((if tr(f_7431.on_.get()) { f_7431.flash_.get() } else { 0.0 })), n_: Cell::new(((i32f(f_7431.nb_.get()) | i32i(0)) as f64)), x_: Cell::new({ let t0 = f_7431.fx_.get(); if tr(t0) { t0 } else { 64.0 } }), y_: Cell::new({ let t1 = f_7431.fy_.get(); if tr(t1) { t1 } else { 10.0 } }) });
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S17>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9199: f64 = f64::NAN;
        let mut u_4_9201: f64 = f64::NAN;
        let mut n_2_9203: i64 = 0;
        let mut n_3_9204: i64 = 0;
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
                n_2_9203 = 0;;
                'l3: while (n_2_9203 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9203), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9203) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9203) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9203) * hw_3877.get(2))));;
                    n_2_9203 = n_2_9203 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9199 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9199)) + (self.f_lum_601(&b_3886) * u_2_9199)));;
                    n_3_9204 = 0;;
                    'l4: while (n_3_9204 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9204) * (1.0 - u_2_9199)) + (b_3886.get(n_3_9204) * u_2_9199)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9204); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9204))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9204 = n_3_9204 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9201 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9201)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9201)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9201)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S17>, hw_3843: &Arr<f64>) {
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
        let mut q_2_9186: f64 = f64::NAN;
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
        hu_3872 = hw_3843.get(1);
        hd_3873 = (hw_3843.get(0) + hw_3843.get(2));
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
                    q_2_9186 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9186) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9186 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9186 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9186 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9186) * a_3862) + (H_3849.getf((q_2_9186 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9186 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9186 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9186) * a_3862) + (U_3850.getf((q_2_9186 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9186 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9186 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S17>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S17>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S17>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S17>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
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
        let mut lean_2_9222: f64 = f64::NAN;
        let mut run_2_9223: i64 = 0;
        let mut x_3_9225: i64 = 0;
        let mut k_3_9227: i64 = 0;
        let mut k_4_9228: f64 = f64::NAN;
        let mut k_5_9229: i64 = 0;
        let mut k_6_9230: i64 = 0;
        let mut k_7_9231: i64 = 0;
        let mut y0_3_9233: f64 = f64::NAN;
        let mut g_3_9235: f64 = f64::NAN;
        let mut n_3_9237: f64 = f64::NAN;
        let mut y_3_9240: f64 = f64::NAN;
        let mut y_4_9241: i64 = 0;
        let mut v_3_9243: f64 = f64::NAN;
        let mut v_4_9244: f64 = f64::NAN;
        let mut xx_2_9245: f64 = f64::NAN;
        let mut d_2_9246: i64 = 0;
        let mut i_3_9248: i64 = 0;
        let mut bn_3_9250: i64 = 0;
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
        x_3_9225 = best_3939;;
        k_3_9227 = (x_3_9225 - X_3915);;
        y0_3_9233 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9227) as f64));;
        g_3_9235 = self.f_gnd_603_0(&f_3914, x_3_9225);;
        f_3914.bx_.set((x_3_9225 as f64));;
        f_3914.by_.set(y0_3_9233);;
        n_3_9237 = (g_3_9235 - y0_3_9233);;
        lean_2_9222 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9243 = 0.0;;
        run_2_9223 = 0;;
        xx_3941 = (x_3_9225 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9240 = (y0_3_9233 - 3.0);;
        'l3: while (y_3_9240 < g_3_9235) {
            if ({ let o_ = run_2_9223; run_2_9223 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9225 as f64))) > (3.0 + (n_3_9237 * 0.2))) { (if (xx_3941 > (x_3_9225 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9228 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9243 = (((d_3928 as f64) * (if (k_4_9228 < 0.3) { 0.2 } else { (if (k_4_9228 < 0.65) { 0.5 } else { (if (k_4_9228 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9222);;
                run_2_9223 = (if ((v_3_9243 * v_3_9243) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9243), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9229 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9240, (if (y_3_9240 < y0_3_9233) { (0.35 + (0.2 * ((y_3_9240 - y0_3_9233) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9229 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9229 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9229) {
                    self.f_put_606(bn_3932, y_3_9240, (if (y_3_9240 < y0_3_9233) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9229 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9240, v_3_9243]);
            y_3_9240 = y_3_9240 + 1.0;
        }
        bn_3_9250 = (if (n_3_9237 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9248 = 0;;
        'l5: while (i_3_9248 < bn_3_9250) {
            'c5: {
                k_6_9230 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9248 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9250 as f64))) * n_3_9237))));;
                if (k_6_9230 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9230)[0];;
                by_3934 = S_3937.at(k_6_9230)[1];;
                d_2_9246 = (if ((i_3_9248 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9246 = (-d_2_9246);;
                }
                len_3935 = m::min(((g_3_9235 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9237)))) as f64));;
                v_4_9244 = ((d_2_9246 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9245 = (bx_3933 + (d_2_9246 as f64));;
                y_4_9241 = 1;;
                'l6: while ((y_4_9241 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9245)), (by_3934 + (y_4_9241 as f64)), (0.72 - ((0.5 * (y_4_9241 as f64)) / len_3935)), &f_3914);
                    k_7_9231 = i64f(m::round(xx_2_9245));;
                    xx_2_9245 = (xx_2_9245 + (v_4_9244 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9245)) - k_7_9231)).abs() > 1) && ((y_4_9241 as f64) < len_3935)) {
                        self.f_put_606((k_7_9231 + d_2_9246), (by_3934 + (y_4_9241 as f64)), (0.66 - ((0.5 * (y_4_9241 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9241 = y_4_9241 + 1;
                }
            }
            i_3_9248 = i_3_9248 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S17>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7939: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7939 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7939; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7939) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7939 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7939 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7939 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7939 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S17>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9258: f64 = f64::NAN;
        b_3961 = f_3948.bolt_.get();
        core_3962 = m::min(1.0, (b_3961 * 1.25));
        hr_3963 = (210.0 + (45.0 * hw_3953.get(1)));
        hg_3964 = 200;
        hb_3965 = (255.0 - (40.0 * hw_3953.get(1)));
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
                    q_2_9258 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9258)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9258)), (hb_3965 + ((246.0 - hb_3965) * q_2_9258)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S17>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_9260: f64 = f64::NAN;
        let mut R_2_9261: f64 = f64::NAN;
        let mut x_3_9264: f64 = f64::NAN;
        let mut x_4_9265: f64 = f64::NAN;
        let mut v_3_9267: f64 = f64::NAN;
        let mut v_4_9268: f64 = f64::NAN;
        let mut v_5_9269: f64 = f64::NAN;
        let mut v_6_9270: f64 = f64::NAN;
        let mut v_7_9271: f64 = f64::NAN;
        let mut v_8_9272: f64 = f64::NAN;
        let mut y_3_9274: f64 = f64::NAN;
        let mut y_4_9275: f64 = f64::NAN;
        let mut E_2_9277: R<S31> = <R<S31>>::u();
        let mut q_2_9278: f64 = f64::NAN;
        let mut p_3_9280: f64 = f64::NAN;
        let mut j_3_9283: f64 = f64::NAN;
        let mut i_3_9287: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3974, &hw_3978, &sky_3979, &tones_3980);
        self.f_boil_600(&f_3974, &hw_3978);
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
            R_2_9261 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9267 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9261);;
                if (v_3_9267 > 0.0) {
                    v_3_9267 = (v_3_9267 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9267) * v_3_9267)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9274 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9274 < h_3985) && ((y_3_9274 + Y_3987) < f_3974.y1_.get())) && ((y_3_9274 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9274 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9264 = xa_4000;;
            'l4: while (x_3_9264 < xb_4001) {
                'c4: {
                    e_2_9260 = 0.0;;
                    if ((x_3_9264 < 0.0) || (x_3_9264 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9264 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9264 < 0.0) { (((y_3_9274 * L_4006) - 1.0) - x_3_9264) } else { (((y_3_9274 * M_4007) + x_3_9264) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9260 = E_4005.m_.r().getf((if (x_3_9264 < 0.0) { (-1.0 - x_3_9264) } else { (x_3_9264 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9274 * w_3984) + x_3_9264);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9264 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9264));;
                            } else {
                                if (x_3_9264 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9264 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9274 + Y_3987) * bw_3976) + x_3_9264) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9268 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9260 != 0.0) {
                        v_4_9268 = (v_4_9268 + ((E_4005.v_.r().getf(q_3997) - v_4_9268) * e_2_9260));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9264 + 50.0)) * m_3982.gy_.r().getf(y_3_9274));;
                        v_4_9268 = (v_4_9268 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9268))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9269 = ((((i64f(m::floor(((v_4_9268 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9269 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9269 = 7.99;;
                        }
                        k_3996 = (v_5_9269 - ((i32f(v_5_9269) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9269) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9268) | i32i(0));;
                        v_4_9268 = (v_4_9268 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9268 } else { (if (v_4_9268 > 0.68) { ((v_4_9268 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9270 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9270 = (v_6_9270 + ((hz_4010.get(0) - v_6_9270) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9270 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9271 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9271 = (v_7_9271 + ((hz_4010.get(1) - v_7_9271) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9271 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9272 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9272 = (v_8_9272 + ((hz_4010.get(2) - v_8_9272) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9272 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9264 = x_3_9264 + 1.0;
            }
            y_3_9274 = y_3_9274 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9275 = f_3974.y0_.get();;
            'l5: while (y_4_9275 < Y_3987) {
                x_4_9265 = f_3974.x0_.get();;
                'l6: while (x_4_9265 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9280 = (x_4_9265 - (X_3986 as f64));;
                        if ((p_3_9280 < (-L_4006)) || (p_3_9280 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9280 < 0.0) || (p_3_9280 >= w_3984)) {
                            E_2_9277 = m_3982.en_.r().get((if (p_3_9280 < 0.0) { 0 } else { 1 }));;
                            q_2_9278 = (if (p_3_9280 < 0.0) { (-1.0 - p_3_9280) } else { (p_3_9280 - w_3984) });;
                            if ((E_2_9277.k_.r().getf(q_2_9278) * m_3982.a_.r().get(E_2_9277.p_.r().getif(q_2_9278))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9280) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9283 = (((y_4_9275 * bw_3976) + x_4_9265) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9283 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9287 = (((Y_3987 * bw_3976) + x_4_9265) * 3.0);;
                        buf_3975.setif(j_3_9283, buf_3975.getif(i_3_9287));;
                        buf_3975.setif((j_3_9283 + 1.0), buf_3975.getif((i_3_9287 + 1.0)));;
                        buf_3975.setif((j_3_9283 + 2.0), buf_3975.getif((i_3_9287 + 2.0)));;
                    }
                    x_4_9265 = x_4_9265 + 1.0;
                }
                y_4_9275 = y_4_9275 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_bow__1131(&self, cx_7347: i64, cy_7348: i64, R_7349: i64, w_7350: i64, a_7351: f64, y1_7352: i64) {
        let mut x_7353: i64 = 0;
        let mut y_7354: i64 = 0;
        let mut d_7355: f64 = f64::NAN;
        let mut i_7356: i64 = 0;
        let mut cl_7357: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        cl_7357 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![255.0, 96.0, 96.0]), Arr::<f64>::of(vec![255.0, 176.0, 80.0]), Arr::<f64>::of(vec![255.0, 238.0, 112.0]), Arr::<f64>::of(vec![112.0, 224.0, 128.0]), Arr::<f64>::of(vec![96.0, 184.0, 255.0]), Arr::<f64>::of(vec![160.0, 128.0, 240.0])]);
        if (a_7351 < 0.01) {
            return;
        }
        y_7354 = 0.max(((cy_7348 - R_7349) - 1));;
        'l1: while (y_7354 < y1_7352) {
            x_7353 = 0.max(((cx_7347 - R_7349) - 1));;
            'l2: while (x_7353 < 128.min(((cx_7347 + R_7349) + 1))) {
                'c2: {
                    d_7355 = ((R_7349 as f64) - m::sqrt(((((x_7353 - cx_7347) * (x_7353 - cx_7347)) + ((y_7354 - cy_7348) * (y_7354 - cy_7348))) as f64)));;
                    if ((d_7355 < 0.0) || (d_7355 >= (w_7350 as f64))) {
                        break 'c2;
                    }
                    i_7356 = i64f(m::floor(((d_7355 / (w_7350 as f64)) * 6.0)));;
                    self.f_bl3_618((((y_7354 * 128) + x_7353) * 3), &cl_7357.get(i_7356), a_7351);
                }
                x_7353 = x_7353 + 1;
            }
            y_7354 = y_7354 + 1;
        }
    }

    fn f_capcloud_1137(&self, k_7400: &R<S10>, s_7401: &R<S5>, front_7402: i64) {
        let mut a_7403: f64 = f64::NAN;
        let mut c0_7404: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7405: Arr<f64> = <Arr<f64>>::u();
        let mut cm_7406: Arr<f64> = <Arr<f64>>::u();
        let mut e_7407: f64 = f64::NAN;
        let mut x_7408: i64 = 0;
        let mut y_7409: i64 = 0;
        let mut v_7410: f64 = f64::NAN;
        let mut n_7411: f64 = f64::NAN;
        let mut i_7412: i64 = 0;
        let mut q_7413: [f64; 4] = <[f64; 4]>::u();
        let mut t_7414: i64 = 0;
        let mut up_7415: i64 = 0;
        let mut dn_7416: i64 = 0;
        let mut w_7417: f64 = f64::NAN;
        let mut X_7418: f64 = f64::NAN;
        let mut e_2_10390: f64 = f64::NAN;
        a_7403 = (self.g_P_7157.d[13].get() * (1.0 - self.g_P_7157.d[11].get()));
        t_7414 = i64f(m::floor((s_7401.d[0].get() * 0.8)));
        if (a_7403 < 0.03) {
            return;
        }
        c0_7404 = self.f_mix_4(&self.g_CUR_7159.r().get(6), &self.g_CUR_7159.r().get(7), 0.25);;
        c1_7405 = self.g_CUR_7159.r().get(7);;
        cm_7406 = self.f_mix_4(&self.g_CUR_7159.r().get(6), &c1_7405, 0.68);;
        i_7412 = (if (front_7402 != 0) { 3 } else { 0 });;
        'l1: while (i_7412 < (if (front_7402 != 0) { 4 } else { 3 })) {
            'c1: {
                q_7413 = self.g_CAPS_7170.get(i_7412);;
                w_7417 = ((q_7413[2] * self.f_clamp_2_0(((a_7403 * 1.5) - ((i_7412 as f64) * 0.12)), 0, 1)) * (1.0 + (0.25 * self.g_P_7157.d[3].get())));;
                if (w_7417 < 2.0) {
                    break 'c1;
                }
                X_7418 = ((q_7413[0] + (if (i_7412 > 1) { (4.0 * self.g_P_7157.d[3].get()) } else { 0.0 })) + (1.5 * m::sin(((k_7400.t_.get() * 0.11) + ((i_7412 * 2) as f64)))));;
                x_7408 = i64f(m::ceil((X_7418 - w_7417)));;
                'l2: while ((x_7408 as f64) <= (X_7418 + w_7417)) {
                    'c2: {
                        v_7410 = (((x_7408 as f64) - X_7418) / w_7417);;
                        e_7407 = self.g_G_7135.r().nb_.r().getf(((((q_7413[3] * 6.0) + 4.0) * 256.0) + ((i32i(((x_7408 * 3) - t_7414)) & i32i(255)) as f64)));;
                        n_7411 = ((1.0 - (v_7410 * v_7410)) * (0.1 + (2.2 * e_7407)));;
                        e_2_10390 = self.f_clamp_2_0((((e_7407 - 0.16) - (0.3 * m::abs(v_7410))) * 9.0), 0, 1);;
                        if (e_2_10390 < 0.08) {
                            break 'c2;
                        }
                        n_7411 = (n_7411 * e_2_10390);;
                        up_7415 = i64f(m::round((q_7413[1] - (n_7411 * (if (i_7412 != 0) { 2.3 } else { 3.2 })))));;
                        dn_7416 = i64f(m::round(((q_7413[1] + (((1.0 - m::abs(v_7410)) * 1.6) * e_2_10390)) - ((if (v_7410 > 0.5) { 1 } else { 0 }) as f64))));;
                        y_7409 = 0.max(up_7415);;
                        'l3: while (y_7409 <= dn_7416) {
                            self.f_px_20((x_7408 as f64), (y_7409 as f64), &(if ((y_7409 == dn_7416) && (dn_7416 > (up_7415 + 1))) { c0_7404.clone() } else { (if ((y_7409 - up_7415) < (1 + (if (v_7410 < 0.0) { 1 } else { 0 }))) { c1_7405.clone() } else { cm_7406.clone() }) }), 0.95);
                            y_7409 = y_7409 + 1;
                        }
                    }
                    x_7408 = x_7408 + 1;
                }
            }
            i_7412 = i_7412 + 1;
        }
    }

    fn f_wnoise1_1152_0(&self, x_7567: f64, n_7568: i64) -> f64 {
        let l_g_W1_7199 = self.g_W1_7199.sl();
        return l_g_W1_7199.getf(((i32i(i32i((i32i(n_7568) & i32i(7))) << (7 & 31)) as f64) + x_7567));
    }

    fn f_swellY_1142_0(&self, e_7445: &R<S13>, x_7446: i64) -> f64 {
        let mut p_7447: f64 = f64::NAN;
        p_7447 = e_7445.p_.get();
        return ((((25.0 + ((40.0 * p_7447) * (0.35 + (0.65 * p_7447)))) + ((1.0 + (3.4 * p_7447)) * m::sin((((x_7446 as f64) * 0.036) + (e_7445.n_.get() * 1.9))))) + ((0.4 + p_7447) * m::sin((((x_7446 as f64) * 0.11) + (e_7445.n_.get() * 4.0))))) + ((((x_7446 - 64) as f64) * 0.03) * ((if ((i32f(e_7445.n_.get()) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)));
    }

    fn f_wnoise1_1152_1(&self, x_7567: i64, n_7568: i64) -> f64 {
        let l_g_W1_7199 = self.g_W1_7199.sl();
        return l_g_W1_7199.get((i32i(i32i((i32i(n_7568) & i32i(7))) << (7 & 31)) + x_7567));
    }

    fn f_ramps_1147(&self, k_7458: &R<S10>, s_7459: &R<S5>) {
        let l_g_RM_7183 = self.g_RM_7183.sl();
        let l_g_BD_7184 = self.g_BD_7184.sl();
        let l_g_FD__7186 = self.g_FD__7186.sl();
        let l_g_FR_7185 = self.g_FR_7185.sl();
        let l_g_SWX_7188 = self.g_SWX_7188.sl();
        let l_g_SFO_7193 = self.g_SFO_7193.sl();
        let l_g_SWH_7190 = self.g_SWH_7190.sl();
        let l_g_SWL_7189 = self.g_SWL_7189.sl();
        let l_g_SQ_7191 = self.g_SQ_7191.sl();
        let l_g_FW_7192 = self.g_FW_7192.sl();
        let mut i_7460: i64 = 0;
        let mut j_7461: i64 = 0;
        let mut n_7462: i64 = 0;
        let mut m_7463: i64 = 0;
        let mut t_7464: i64 = 0;
        let mut c_7465: Arr<f64> = <Arr<f64>>::u();
        let mut a_7466: f64 = f64::NAN;
        let mut b_7467: f64 = f64::NAN;
        let mut l_7468: f64 = f64::NAN;
        let mut h_7469: i64 = 0;
        let mut q_7470: f64 = f64::NAN;
        let mut v_7471: f64 = f64::NAN;
        let mut hw_7472: Arr<f64> = <Arr<f64>>::u();
        let mut t__7473: f64 = f64::NAN;
        let mut x_7474: i64 = 0;
        let mut en_7475: f64 = f64::NAN;
        let mut j_3_10410: i64 = 0;
        let mut c_3_10412: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_4_10413: R<S13> = <R<S13>>::u();
        let mut t_3_10415: i64 = 0;
        let mut t_4_10416: i64 = 0;
        let mut t_5_10417: f64 = f64::NAN;
        let mut n_3_10420: i64 = 0;
        let mut n_4_10421: i64 = 0;
        let mut n_5_10422: i64 = 0;
        let mut q_3_10425: f64 = f64::NAN;
        let mut v_3_10427: f64 = f64::NAN;
        let mut v_4_10428: f64 = f64::NAN;
        let mut v_5_10429: f64 = f64::NAN;
        let mut v_6_10430: f64 = f64::NAN;
        let mut v_7_10431: f64 = f64::NAN;
        let mut v_8_10432: f64 = f64::NAN;
        let mut i_2_10433: i64 = 0;
        let mut i_3_10434: i64 = 0;
        let mut i_4_10435: i64 = 0;
        let mut a_2_10436: f64 = f64::NAN;
        let mut x_2_10438: i64 = 0;
        let mut x_3_10439: i64 = 0;
        let mut x_4_10440: i64 = 0;
        hw_7472 = s_7459.hw_.get();
        t__7473 = k_7458.t_.get();
        en_7475 = self.g_P_7157.d[6].get();
        m_7463 = 1;;
        'l1: while (m_7463 < 11) {
            j_7461 = 0;;
            'l2: while (j_7461 < 5) {
                c_7465 = self.g_MT_7128.at(m_7463).d_.r().at(j_7461).slice(f64::NAN, f64::NAN);;
                if (self.g_MT_7128.at(m_7463).l_.get()).some() {
                    t_7464 = 0;;
                    'l3: while (t_7464 < 3) {
                        { let t0 = t_7464; let t1 = c_7465.get(t0); let t2 = (t1 + ((vg(&self.g_MT_7128.at(m_7463).l_.r().at(j_7461), t_7464) - c_7465.get(t_7464)) * self.g_P_7157.d[14].get())); c_7465.set(t0, t2);  };
                        t_7464 = t_7464 + 1;
                    }
                }
                l_7468 = (((c_7465.get(0) * 0.3) + (c_7465.get(1) * 0.55)) + (c_7465.get(2) * 0.15));;
                n_7462 = (((m_7463 * 5) + j_7461) * 3);;
                h_7469 = 0;;
                'l4: while (h_7469 < 3) {
                    if (self.g_SK_7158.r().get(h_7469)).some() {
                        q_7470 = (if (h_7469 != 0) { 0.7 } else { 0.97 });;
                        if ((m_7463 == 10) && (h_7469 == 1)) {
                            c_7465 = self.f_mix_4(&c_7465, &(if (j_7461 > 2) { Arr::of(vec![232.0, 180.0, 180.0]) } else { Arr::of(vec![140.0, 120.0, 152.0]) }), 0.6);;
                            l_7468 = (((c_7465.get(0) * 0.3) + (c_7465.get(1) * 0.55)) + (c_7465.get(2) * 0.15));;
                        }
                        t_3_10415 = 0;;
                        'l5: while (t_3_10415 < 3) {
                            v_7471 = ((c_7465.get(t_3_10415) * q_7470) + (l_7468 * (1.0 - q_7470)));;
                            self.g_PA_7181.at(h_7469).set((n_7462 + t_3_10415), ((v_7471 * self.g_SK_7158.r().at(h_7469).at(3).get(t_3_10415)) / 255.0));;
                            self.g_PB_7182.at(h_7469).set((n_7462 + t_3_10415), (((v_7471 * self.g_SK_7158.r().at(h_7469).at(4).get(t_3_10415)) / 255.0) * (if ((m_7463 == 10) && (h_7469 == 1)) { (if (t_3_10415 == 1) { 0.86 } else { (if (t_3_10415 != 0) { 1.5 } else { 1.0 }) }) } else { 1.0 })));;
                            t_3_10415 = t_3_10415 + 1;
                        }
                    }
                    h_7469 = h_7469 + 1;
                }
                j_7461 = j_7461 + 1;
            }
            m_7463 = m_7463 + 1;
        }
        c_3_10412 = Arr::<Arr<f64>>::of(vec![self.g_CUR_7159.r().get(8), self.g_CUR_7159.r().get(9), self.g_CUR_7159.r().get(10), self.f_mix_4(&self.g_CUR_7159.r().get(10), &self.g_CUR_7159.r().get(11), 0.4)]);;
        i_7460 = 0;;
        'l6: while (i_7460 < 24) {
            v_3_10427 = ((i_7460 as f64) / ((24 - 1) as f64));;
            j_3_10410 = (if (v_3_10427 < 0.42) { 0 } else { (if (v_3_10427 < 0.82) { 1 } else { 2 }) });;
            v_4_10428 = (if (j_3_10410 == 0) { (v_3_10427 / 0.42) } else { (if (j_3_10410 == 1) { ((v_3_10427 - 0.42) / 0.4) } else { ((v_3_10427 - 0.82) / 0.18) }) });;
            t_4_10416 = 0;;
            'l7: while (t_4_10416 < 3) {
                l_g_RM_7183.set(((i_7460 * 3) + t_4_10416), (c_3_10412.at(j_3_10410).get(t_4_10416) + ((c_3_10412.at((j_3_10410 + 1)).get(t_4_10416) - c_3_10412.at(j_3_10410).get(t_4_10416)) * v_4_10428)));;
                t_4_10416 = t_4_10416 + 1;
            }
            i_7460 = i_7460 + 1;
        }
        a_7466 = (((1.5 + (0.9 * self.g_P_7157.d[15].get())) * (1.0 - (0.6 * self.g_P_7157.d[16].get()))) * (1.0 - (0.5 * self.g_P_7157.d[11].get())));;
        n_3_10420 = i64f(m::floor((s_7459.d[8].get() * 256.0)));;
        i_2_10433 = 0;;
        'l8: while (i_2_10433 < 256) {
            v_5_10429 = (((i32i((i_2_10433 + n_3_10420)) & i32i(255)) as f64) / 256.0);;
            l_g_BD_7184.set(i_2_10433, (a_7466 * (if (v_5_10429 < 0.1) { 1.5 } else { (if (v_5_10429 < 0.24) { 0.8 } else { (if (v_5_10429 < 0.5) { 0.0 } else { (if (v_5_10429 < 0.72) { (-0.7) } else { (if (v_5_10429 < 0.9) { (-1.3) } else { 0.0 }) }) }) }) })));;
            i_2_10433 = i_2_10433 + 1;
        }
        i_3_10434 = 0;;
        'l9: while (i_3_10434 < 120) {
            { let t5 = i_3_10434; let t6 = { let t3 = i_3_10434; let t4 = 0; l_g_FD__7186.seti(t3, t4); t4 }; l_g_FR_7185.seti(t5, t6); };
            i_3_10434 = i_3_10434 + 1;
        }
        n_4_10421 = 0;;
        'l10: while (n_4_10421 < 3) {
            q_3_10425 = self.f_m1_619_0((s_7459.d[6].get() + ((n_4_10421 as f64) / 3.0)), 1);;
            a_2_10436 = (20.0 * m::pow((1.0 - q_3_10425), 0.9));;
            b_7467 = ((0.45 + (en_7475 * 1.3)) * (0.5 + q_3_10425));;
            v_6_10430 = ((m::min(1.0, (q_3_10425 * 3.0)) * self.f_clamp_2_0((0.25 + (en_7475 * 1.1)), 0, 1)) * self.f_smooth01_150_3(q_3_10425, 0, 0.12));;
            i_4_10435 = 0;;
            'l11: while (i_4_10435 < 116) {
                t_5_10417 = (((i_4_10435 as f64) / 4.0) - a_2_10436);;
                if ((t_5_10417 >= (-b_7467)) && (t_5_10417 < 0.1)) {
                    l_g_FR_7185.set(i_4_10435, m::max(l_g_FR_7185.get(i_4_10435), (v_6_10430 * (if (q_3_10425 > 0.4) { 1.0 } else { 0.6 }))));;
                } else {
                    if ((t_5_10417 < (-b_7467)) && (t_5_10417 > (((-b_7467) - 1.6) - (en_7475 * 1.4)))) {
                        l_g_FD__7186.set(i_4_10435, m::max(l_g_FD__7186.get(i_4_10435), (v_6_10430 * 0.5)));;
                    }
                }
                i_4_10435 = i_4_10435 + 1;
            }
            n_4_10421 = n_4_10421 + 1;
        }
        x_7474 = 0;;
        'l12: while (x_7474 < 128) {
            l_g_SWX_7188.set(x_7474, (self.g_P_7157.d[17].get() + (((0.35 + (en_7475 * 1.5)) * m::sin(((t__7473 * 0.75) + ((x_7474 as f64) * 0.09)))) * 0.8)));;
            { let t7 = x_7474; let t8 = ((((0.45 * self.f_wnoise1_1152_0(self.f_m1_619_1(((x_7474 * 2) - i64f(m::floor((t__7473 * 1.5)))), 128), 3)) + 0.28) + (0.2 * m::sin(((t__7473 * 0.7) + ((x_7474 as f64) * 0.21))))) + (0.14 * m::sin(((t__7473 * 1.3) - ((x_7474 as f64) * 0.37))))); l_g_SFO_7193.set(t7, t8); };
            x_7474 = x_7474 + 1;
        }
        n_5_10422 = 0;;
        'l13: while (n_5_10422 < 6) {
            c_4_10413 = s_7459.sws_.r().get(n_5_10422);;
            if ((c_4_10413.p_.get() < 1.6) && (c_4_10413.a_.get() > 0.02)) {
                { let t9 = n_5_10422; let t10 = (((1.3 + (4.6 * self.f_clamp_2_0(c_4_10413.p_.get(), 0, 1))) * (0.55 + (0.6 * c_4_10413.a_.get()))) * (1.0 + ((0.6 * self.g_P_7157.d[5].get()) * c_4_10413.f_.get()))); l_g_SWH_7190.set(t9, t10); };
                x_2_10438 = 0;;
                'l14: while (x_2_10438 < 128) {
                    { let t11 = ((n_5_10422 * 128) + x_2_10438); let t12 = (self.f_swellY_1142_0(&c_4_10413, x_2_10438) + ((self.g_P_7157.d[5].get() * 1.6) * (self.f_wnoise1_1152_1(x_2_10438, n_5_10422) - 0.5))); l_g_SWL_7189.set(t11, t12); };
                    x_2_10438 = x_2_10438 + 1;
                }
            } else {
                l_g_SWH_7190.seti(n_5_10422, 0);;
            }
            n_5_10422 = n_5_10422 + 1;
        }
        v_7_10431 = (if (s_7459.d[21].get() < 0.0) { -99.0 } else { (-60.0 + (s_7459.d[21].get() * 13.0)) });;
        x_3_10439 = 0;;
        'l15: while (x_3_10439 < 200) {
            { let t13 = x_3_10439; let t14 = (if (v_7_10431 < -90.0) { 0.0 } else { (self.f_clamp_2_0((((((x_3_10439 - 30) as f64) - v_7_10431) + 24.0) / 7.0), 0, 1) * self.f_clamp_2_0(((((v_7_10431 + 24.0) - (x_3_10439 as f64)) + 30.0) / 5.0), 0, 1)) }); l_g_SQ_7191.set(t13, t14); };
            x_3_10439 = x_3_10439 + 1;
        }
        v_8_10432 = (if (s_7459.d[20].get() < 0.0) { 0.0 } else { (self.f_smooth01_150_4(s_7459.d[20].get(), 0, 3) * (1.0 - self.f_smooth01_150_4(s_7459.d[20].get(), 7, 11))) });;
        x_4_10440 = 0;;
        'l16: while (x_4_10440 < 128) {
            l_g_FW_7192.set(x_4_10440, (v_8_10432 * m::exp((-(m::sq(((((x_4_10440 - 70) as f64) - ((if (s_7459.d[20].get() < 0.0) { 0.0 } else { s_7459.d[20].get() }) * 2.4)) / 20.0)))))));;
            x_4_10440 = x_4_10440 + 1;
        }
    }

    fn f_shade__1146(&self, s_7455: &R<S5>, x_7456: i64, y_7457: i64) -> f64 {
        return (self.f_clamp_2_0(((self.g_G_7135.r().nb_.r().get((((i32i(y_7457) >> (1 & 31)) * 256) + (i32i((((i32i(x_7456) >> (1 & 31)) + (i32i(y_7457) >> (2 & 31))) - (i32i(i64f(m::floor((s_7455.d[0].get() * 1.7)))) >> (1 & 31)))) & i32i(255)))) - 0.46) * 9.0), 0, 1) * 0.9);
    }

    fn f_swellAt_1148(&self, x_7476: i64, y_7477: i64) -> f64 {
        let l_g_SWH_7190 = self.g_SWH_7190.sl();
        let l_g_SWL_7189 = self.g_SWL_7189.sl();
        let mut n_7478: i64 = 0;
        let mut d_7479: f64 = f64::NAN;
        let mut h_7480: f64 = f64::NAN;
        let mut r_7481: i64 = 0;
        let mut r_2_10441: f64 = f64::NAN;
        r_7481 = 0;
        n_7478 = 0;;
        'l1: while (n_7478 < 6) {
            'c1: {
                h_7480 = l_g_SWH_7190.get(n_7478);;
                if (h_7480 == 0.0) {
                    break 'c1;
                }
                d_7479 = ((y_7477 as f64) - l_g_SWL_7189.get(((n_7478 * 128) + x_7476)));;
                if ((d_7479 < ((-h_7480) * 1.6)) || (d_7479 > h_7480)) {
                    break 'c1;
                }
                r_2_10441 = (if (d_7479 >= 0.0) { (if (d_7479 < 1.0) { 9.0 } else { ((-(1.0 - (d_7479 / h_7480))) - 0.25) }) } else { (1.0 + (d_7479 / (h_7480 * 1.6))) });;
                if tr(r_2_10441) {
                    return (r_2_10441 + ((100 * n_7478) as f64));
                }
            }
            n_7478 = n_7478 + 1;
        }
        return -999.0;
    }

    fn f_wnoise1_1152_2(&self, x_7567: i64, n_7568: f64) -> f64 {
        let l_g_W1_7199 = self.g_W1_7199.sl();
        return l_g_W1_7199.get((i32i(i32i((i32f(n_7568) & i32i(7))) << (7 & 31)) + x_7567));
    }

    fn f_land_1149(&self, k_7482: &R<S10>, s_7483: &R<S5>) {
        let l_g_SWH_7190 = self.g_SWH_7190.sl();
        let l_g_WET_7187 = self.g_WET_7187.sl();
        let l_g_SWX_7188 = self.g_SWX_7188.sl();
        let l_g_BD_7184 = self.g_BD_7184.sl();
        let l_g_RM_7183 = self.g_RM_7183.sl();
        let l_g_FR_7185 = self.g_FR_7185.sl();
        let l_g_FD__7186 = self.g_FD__7186.sl();
        let l_g_SFO_7193 = self.g_SFO_7193.sl();
        let l_g_HT_7198 = self.g_HT_7198.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7484: i64 = 0;
        let mut j_7485: i64 = 0;
        let mut n_7486: i64 = 0;
        let mut m_7487: i64 = 0;
        let mut a_7488: f64 = f64::NAN;
        let mut c_7489: R<S13> = <R<S13>>::u();
        let mut b_7490: i64 = 0;
        let mut x_7491: i64 = 0;
        let mut y_7492: i64 = 0;
        let mut h_7493: i64 = 0;
        let mut q_7494: i64 = 0;
        let mut v_7495: f64 = f64::NAN;
        let mut r_7496: f64 = f64::NAN;
        let mut g_7497: f64 = f64::NAN;
        let mut bb_7498: f64 = f64::NAN;
        let mut L_7499: f64 = f64::NAN;
        let mut t__7500: f64 = f64::NAN;
        let mut hw_7501: Arr<f64> = <Arr<f64>>::u();
        let mut hs_7502: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7504: Arr<f64> = <Arr<f64>>::u();
        let mut glow_7505: f64 = f64::NAN;
        let mut foam_7506: Arr<f64> = <Arr<f64>>::u();
        let mut en_7507: f64 = f64::NAN;
        let mut reach_7508: f64 = f64::NAN;
        let mut fr_7509: f64 = f64::NAN;
        let mut wp_7510: i64 = 0;
        let mut wq_7511: i64 = 0;
        let mut sh_7512: f64 = f64::NAN;
        let mut nt_7513: f64 = f64::NAN;
        let mut mi_7514: f64 = f64::NAN;
        let mut sn_7515: f64 = f64::NAN;
        let mut pk_7516: f64 = f64::NAN;
        let mut ha_7517: f64 = f64::NAN;
        let mut sl_7518: f64 = f64::NAN;
        let mut fl_7519: f64 = f64::NAN;
        let mut cl_7520: f64 = f64::NAN;
        let mut bt_7521: f64 = f64::NAN;
        let mut btf_7522: i64 = 0;
        let mut spd_7523: f64 = f64::NAN;
        let mut spm_7524: f64 = f64::NAN;
        let mut C4_7525: Arr<f64> = <Arr<f64>>::u();
        let mut z_7526: f64 = f64::NAN;
        let mut sd_7527: f64 = f64::NAN;
        let mut d_7528: f64 = f64::NAN;
        let mut dk_7529: f64 = f64::NAN;
        let mut hi_7530: f64 = f64::NAN;
        let mut nsw_7531: i64 = 0;
        let mut ssh_7532: f64 = f64::NAN;
        let mut su_7533: Arr<f64> = <Arr<f64>>::u();
        let mut px__7534: i64 = 0;
        let mut rs_7535: f64 = f64::NAN;
        let mut Lt_7537: f64 = f64::NAN;
        let mut ca_7538: Ta<u8> = <Ta<u8>>::u();
        let mut ch_7539: Ta<f32> = <Ta<f32>>::u();
        let mut cu_7540: Ta<u8> = <Ta<u8>>::u();
        let mut cv_7541: Ta<u8> = <Ta<u8>>::u();
        let mut dp_7542: Ta<f32> = <Ta<f32>>::u();
        let mut gm_7543: Ta<u8> = <Ta<u8>>::u();
        let mut gn_7544: Ta<f32> = <Ta<f32>>::u();
        let mut gs_7545: Ta<f32> = <Ta<f32>>::u();
        let mut wt_7546: Ta<f32> = <Ta<f32>>::u();
        let mut wu_7547: Ta<u8> = <Ta<u8>>::u();
        let mut wv_7548: Ta<i16> = <Ta<i16>>::u();
        let mut ph_7549: Ta<u8> = <Ta<u8>>::u();
        let mut ps_7550: Ta<f32> = <Ta<f32>>::u();
        let mut gsd_7551: Ta<f32> = <Ta<f32>>::u();
        let mut qts_7552: Ta<f32> = <Ta<f32>>::u();
        let mut p_wv_7553: f64 = f64::NAN;
        let mut pa_7554: f64 = f64::NAN;
        let mut pb_7555: f64 = f64::NAN;
        let mut pm_7556: f64 = f64::NAN;
        let mut sf_7557: f64 = f64::NAN;
        let mut rr_7558: i64 = 0;
        let mut ro_7559: i64 = 0;
        let mut cs_7561: f64 = f64::NAN;
        let mut qt_7562: f64 = f64::NAN;
        let mut s0_7563: f64 = f64::NAN;
        let mut we_7564: bool = false;
        let mut h_2_10444: f64 = f64::NAN;
        let mut n_2_10445: i64 = 0;
        let mut hi_2_10458: f64 = f64::NAN;
        let mut v_3_10463: i64 = 0;
        let mut v_4_10464: f64 = f64::NAN;
        let mut v_5_10465: f64 = f64::NAN;
        let mut v_6_10466: f64 = f64::NAN;
        let mut v_7_10467: f64 = f64::NAN;
        let mut v_8_10468: f64 = f64::NAN;
        let mut v_9_10469: f64 = f64::NAN;
        let mut v_10_10470: f64 = f64::NAN;
        let mut v_11_10471: f64 = f64::NAN;
        let mut v_12_10472: f64 = f64::NAN;
        let mut v_13_10473: f64 = f64::NAN;
        let mut v_14_10474: f64 = f64::NAN;
        let mut j_3_10476: i64 = 0;
        let mut j_4_10477: i64 = 0;
        let mut j_5_10478: i64 = 0;
        let mut j_6_10479: i64 = 0;
        let mut c_3_10481: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_10483: f64 = f64::NAN;
        let mut a_4_10484: f64 = f64::NAN;
        let mut a_5_10485: f64 = f64::NAN;
        let mut a_6_10486: f64 = f64::NAN;
        let mut a_7_10487: f64 = f64::NAN;
        let mut a_8_10488: f64 = f64::NAN;
        let mut a_9_10489: f64 = f64::NAN;
        let mut a_10_10490: f64 = f64::NAN;
        let mut a_11_10491: f64 = f64::NAN;
        let mut a_12_10492: f64 = f64::NAN;
        let mut a_13_10493: f64 = f64::NAN;
        let mut a_14_10494: f64 = f64::NAN;
        let mut a_15_10495: f64 = f64::NAN;
        let mut r_3_10497: f64 = f64::NAN;
        let mut g_3_10499: f64 = f64::NAN;
        let mut bb_3_10501: f64 = f64::NAN;
        t__7500 = k_7482.t_.get();
        hw_7501 = s_7483.hw_.get();
        hs_7502 = Arr::<f64>::of(vec![]);
        h_7493 = 0;;
        'l1: while (h_7493 < 3) {
            if (hw_7501.get(h_7493) > 0.001) {
                let _ = hs_7502.push((h_7493 as f64));
            }
            h_7493 = h_7493 + 1;
        }
        gl_7504 = self.g_CUR_7159.r().at(11).slice(f64::NAN, f64::NAN);
        glow_7505 = self.g_P_7157.d[1].get();
        foam_7506 = Arr::<f64>::of(vec![(gl_7504.get(0) + ((92.0 - gl_7504.get(0)) * glow_7505)), (gl_7504.get(1) + ((255.0 - gl_7504.get(1)) * glow_7505)), (gl_7504.get(2) + ((236.0 - gl_7504.get(2)) * glow_7505))]);
        en_7507 = self.g_P_7157.d[6].get();
        reach_7508 = (((self.g_P_7157.d[17].get() * 0.6) + 1.2) + (en_7507 * 1.4));
        fr_7509 = ((((i64f(m::floor((t__7500 * 7.0))) % 36) * 128) * 128) as f64);
        wp_7510 = i64f(m::floor(s_7483.d[7].get()));
        wq_7511 = i64f(m::floor((s_7483.d[7].get() * 0.55)));
        sh_7512 = self.g_P_7157.d[18].get();
        nt_7513 = ((self.g_P_7157.d[19].get() * (1.0 - (0.55 * hw_7501.get(2)))) * (1.0 - (0.45 * hw_7501.get(1))));
        mi_7514 = self.g_P_7157.d[20].get();
        sn_7515 = self.g_P_7157.d[8].get();
        pk_7516 = self.g_P_7157.d[21].get();
        ha_7517 = self.g_P_7157.d[22].get();
        sl_7518 = self.g_P_7157.d[9].get();
        fl_7519 = self.g_P_7157.d[23].get();
        cl_7520 = self.g_P_7157.d[15].get();
        bt_7521 = self.g_P_7157.d[16].get();
        btf_7522 = i64f(m::floor((t__7500 * 5.0)));
        spd_7523 = (hw_7501.get(1) * self.f_smooth01_150_2(self.g_P_7157.d[12].get(), 0.1, 0.8));
        spm_7524 = (hw_7501.get(2) * self.f_smooth01_150_2(self.g_P_7157.d[12].get(), 0.1, 0.8));
        C4_7525 = (if tr(hw_7501.get(1)) { self.g_SK_7158.r().at(1).get(4) } else { gl_7504.clone() });
        nsw_7531 = 0;
        ssh_7532 = (((cl_7520 * (hw_7501.get(0) + ((0.45 * hw_7501.get(2)) * self.g_P_7157.d[12].get()))) * (1.0 - self.g_P_7157.d[10].get())) * 0.5);
        su_7533 = (if (hw_7501.get(1) > 0.01) { Arr::<f64>::of(vec![m::min(255.0, (C4_7525.get(0) + 20.0)), m::min(255.0, (C4_7525.get(1) + 24.0)), m::min(255.0, (C4_7525.get(2) + 20.0))]) } else { gl_7504.clone() });
        px__7534 = i64f(m::round((1.4 * m::sin((t__7500 * 0.9)))));
        rs_7535 = (if (s_7483.d[23].get() >= 0.0) { s_7483.d[23].get() } else { -1.0 });
        Lt_7537 = self.g_P_7157.d[2].get();
        n_7486 = 0;;
        'l2: while (n_7486 < 6) {
            if (l_g_SWH_7190.get(n_7486) > 0.0) {
                nsw_7531 = nsw_7531 + 1;
            }
            n_7486 = n_7486 + 1;
        }
        ca_7538 = self.g_G_7135.r().ca_.get();
        ch_7539 = self.g_G_7135.r().ch_.get();
        cu_7540 = self.g_G_7135.r().cu_.get();
        cv_7541 = self.g_G_7135.r().cv_.get();
        dp_7542 = self.g_G_7135.r().dp_.get();
        gm_7543 = self.g_G_7135.r().m_.get();
        gn_7544 = self.g_G_7135.r().nb_.get();
        gs_7545 = self.g_G_7135.r().st_.get();
        wt_7546 = self.g_G_7135.r().wt_.get();
        wu_7547 = self.g_G_7135.r().wu_.get();
        wv_7548 = self.g_G_7135.r().wv_.get();
        ph_7549 = self.g_G_7135.r().ph_.get();
        ps_7550 = self.g_G_7135.r().ps_.get();
        gsd_7551 = self.g_G_7135.r().sd_.get();
        qts_7552 = self.g_G_7135.r().qt_.get();
        p_wv_7553 = self.g_P_7157.d[4].get();
        y_7492 = 0;; i_7484 = 0;;
        'l3: while (y_7492 < 64) {
            sf_7557 = (1.0 - (self.f_smooth01_150_1(y_7492, 46, 61) * 0.7));;
            pa_7554 = (((2.0 + (((y_7492 - 23) as f64) * 0.13)) + (1.6 * m::sin((((y_7492 as f64) * 2.1) + (t__7500 * 1.1))))) + (if ((i32i(y_7492) & i32i(1)) != 0) { 1.5 } else { (-0.8) }));;
            pb_7555 = (0.8 * m::sin((((y_7492 as f64) * 1.3) - (t__7500 * 0.9))));;
            pm_7556 = (((1.8 + (((y_7492 - 23) as f64) * 0.14)) + (1.5 * m::sin((((y_7492 as f64) * 1.9) + (t__7500 * 1.2))))) + (if ((i32i(y_7492) & i32i(1)) != 0) { 1.5 } else { (-0.5) }));;
            rr_7558 = (if (y_7492 > 25) { (50 - y_7492) } else { (45 - y_7492) });;
            if (rr_7558 < 0) {
                rr_7558 = 0;;
            }
            if (rr_7558 > (23 + 1)) {
                rr_7558 = (23 + 1);;
            }
            ro_7559 = i64f(m::round((m::sin((((y_7492 as f64) * 1.9) + (t__7500 * 1.2))) * ((0.5 + (self.g_P_7157.d[4].get() * 2.0)) + (((y_7492 - 25) as f64) * 0.04)))));;
            x_7491 = 0;;
            'l4: while (x_7491 < 128) {
                'c4: {
                    m_7487 = gm_7543.geti(i_7484);;
                    l_g_WET_7187.seti(i_7484, 0);;
                    if !(m_7487 != 0) {
                        break 'c4;
                    }
                    n_2_10445 = (i_7484 * 3);;
                    cs_7561 = (if ((sh_7512 > 0.01) && (y_7492 > 9)) { (self.f_shade__1146(&s_7483, x_7491, y_7492) * sh_7512) } else { 0.0 });
                    if (m_7487 == 11) {
                        sd_7527 = (gsd_7551.get(i_7484) + l_g_SWX_7188.get(x_7491));;
                        if (sd_7527 > 0.0) {
                            l_g_WET_7187.seti(i_7484, 1);;
                            z_7526 = dp_7542.get(i_7484);;
                            hi_7530 = { let a_ = 0.0; dk_7529 = a_; a_ };;
                            qt_7562 = qts_7552.get(i_7484);
                            d_7528 = (((z_7526 * ((24 - 1) as f64)) + (if (y_7492 > 26) { (l_g_BD_7184.get(ph_7549.geti(i_7484)) * (0.35 + (0.65 * qt_7562))) } else { 0.0 })) + ((self.f_bayer_32_0(x_7491, y_7492) - 0.5) * 0.25));;
                            if ((nsw_7531 != 0) && (y_7492 > 24)) {
                                v_7495 = self.f_swellAt_1148(x_7491, y_7492);;
                                if (v_7495 > -900.0) {
                                    j_7485 = i64f(m::round((v_7495 / 100.0)));;
                                    v_7495 = (v_7495 - ((j_7485 * 100) as f64));;
                                    c_7489 = s_7483.sws_.r().get(j_7485);;
                                    if (v_7495 > 8.0) {
                                        a_7488 = (c_7489.f_.get() * (0.55 + (0.5 * self.g_P_7157.d[5].get())));;
                                        if ((self.f_wnoise1_1152_2((i32f((((x_7491 * 2) as f64) + (c_7489.n_.get() * 37.0))) & i32i(127)), c_7489.n_.get()) < (0.25 + a_7488)) || (y_7492 < 28)) {
                                            hi_7530 = 0.95;;
                                        } else {
                                            hi_7530 = 0.45;;
                                        }
                                    } else {
                                        if (v_7495 < 0.0) {
                                            d_7528 = (d_7528 + ((v_7495 * 5.5) * c_7489.a_.get()));;
                                            dk_7529 = (((-v_7495) * (0.12 + (0.3 * self.g_P_7157.d[5].get()))) * c_7489.a_.get());;
                                        } else {
                                            d_7528 = (d_7528 + ((v_7495 * 3.0) * c_7489.a_.get()));;
                                            if ((c_7489.f_.get() > 0.4) && (gn_7544.get((((i32f((((y_7492 * 5) as f64) + (c_7489.n_.get() * 9.0))) & i32i(63)) * 256) + (i32f((((x_7491 * 3) as f64) + (c_7489.n_.get() * 40.0))) & i32i(255)))) > (1.12 - (0.72 * v_7495)))) {
                                                hi_7530 = 0.95;;
                                            } else {
                                                if (((c_7489.f_.get() > 0.1) && (v_7495 > 0.3)) && (gs_7545.get((((i32i((y_7492 * 3)) & i32i(63)) * 256) + (i32f(((x_7491 as f64) + (c_7489.n_.get() * 40.0))) & i32i(255)))) < (0.34 + ((0.26 * c_7489.f_.get()) * v_7495)))) {
                                                    hi_7530 = (0.55 * c_7489.f_.get());;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            j_3_10476 = (self.f_clamp_2_1(i64f(m::floor((d_7528 + 0.5))), 0, (24 - 1)) * 3);;
                            r_7496 = l_g_RM_7183.get(j_3_10476);;
                            g_7497 = l_g_RM_7183.get((j_3_10476 + 1));;
                            bb_7498 = l_g_RM_7183.get((j_3_10476 + 2));;
                            if (y_7492 > 26) {
                                if ((ch_7539.get(i_7484) > 0.0) && (cl_7520 > 0.02)) {
                                    dk_7529 = (dk_7529 + ((ch_7539.get(i_7484) * cl_7520) * 0.3));;
                                }
                                if (ssh_7532 > 0.02) {
                                    if (ps_7550.get(((y_7492 * 128) + self.f_clamp_2_1((x_7491 - px__7534), 0, 127))) > 0.0) {
                                        dk_7529 = (dk_7529 + ssh_7532);;
                                    } else {
                                        if ((((y_7492 > 48) && (y_7492 < 59)) && (x_7491 > (91 - (i32i(y_7492) & i32i(1))))) && (((x_7491 as f64) + ((y_7492 as f64) * 0.7)) > 130.0)) {
                                            dk_7529 = (dk_7529 + (ssh_7532 * 0.9));;
                                        }
                                    }
                                }
                                if (nt_7513 > 0.02) {
                                    v_3_10463 = ca_7538.getif(((fr_7509 + (((i32i((cv_7541.geti(i_7484) - (i32i(wq_7511) >> (1 & 31)))) & i32i(127)) * 128) as f64)) + ((i32i((cu_7540.geti(i_7484) + (i32i(wq_7511) >> (2 & 31)))) & i32i(127)) as f64)));;
                                    if (v_3_10463 != 0) {
                                        hi_7530 = m::max(hi_7530, ((((((if (v_3_10463 == 3) { 0.85 } else { (if (v_3_10463 == 2) { 0.38 } else { 0.08 }) }) * nt_7513) * self.f_clamp_2_0((((y_7492 - 31) as f64) / 13.0), 0, 1)) * (0.45 + (0.55 * z_7526))) * (1.0 - (0.5 * ch_7539.get(i_7484)))) * (if (dk_7529 > 0.3) { 0.5 } else { 1.0 })));;
                                    }
                                }
                                if (p_wv_7553 > 0.02) {
                                    v_4_10464 = wt_7546.get((((i32i((wv_7548.geti(i_7484) - wp_7510)) & i32i(127)) * 128) + (i32i((wu_7547.geti(i_7484) - wq_7511)) & i32i(127))));;
                                    a_3_10483 = (0.73 - (0.12 * p_wv_7553));;
                                    if (v_4_10464 > a_3_10483) {
                                        hi_7530 = m::max(hi_7530, ((if (v_4_10464 > (a_3_10483 + 0.07)) { 0.95 } else { 0.45 }) * m::min(1.0, (p_wv_7553 * 1.3))));;
                                    } else {
                                        if (v_4_10464 < 0.42) {
                                            dk_7529 = (dk_7529 + (0.18 * p_wv_7553));;
                                        } else {
                                            if (v_4_10464 < 0.5) {
                                                dk_7529 = (dk_7529 + (0.08 * p_wv_7553));;
                                            }
                                        }
                                    }
                                }
                                if ((y_7492 > 42) && (sd_7527 < 26.0)) {
                                    j_4_10477 = i64f(m::floor(((sd_7527 + (1.5 * m::sin((((y_7492 as f64) * 0.35) + 1.0)))) * 4.0)));;
                                    if ((j_4_10477 >= 0) && (j_4_10477 < 116)) {
                                        a_4_10484 = l_g_FR_7185.get(j_4_10477);;
                                        if ((a_4_10484 > 0.0) && (self.f_wnoise1_1152_1((i32i(((y_7492 * 2) + 7)) & i32i(127)), i64f(m::floor(((s_7483.d[6].get() * 3.0) + ((j_4_10477 as f64) / 90.0))))) < (0.4 + en_7507))) {
                                            hi_7530 = m::max(hi_7530, a_4_10484);;
                                        } else {
                                            if (l_g_FD__7186.get(j_4_10477) > 0.0) {
                                                dk_7529 = (dk_7529 + (l_g_FD__7186.get(j_4_10477) * 0.3));;
                                            }
                                        }
                                    }
                                }
                            } else {
                                if (y_7492 < 25) {
                                    v_5_10465 = gs_7545.get((((i32i((y_7492 * 7)) & i32i(63)) * 256) + (i32i((x_7491 + (i32i(wq_7511) >> (1 & 31)))) & i32i(255))));;
                                    if (v_5_10465 > 0.55) {
                                        hi_7530 = m::max(hi_7530, (0.14 + (0.3 * p_wv_7553)));;
                                    }
                                } else {
                                    if (x_7491 < 66) {
                                        v_6_10466 = ((l_g_SFO_7193.get(x_7491) + (if (y_7492 == 26) { (-0.1) } else { 0.12 })) + (if (x_7491 > 60) { (((x_7491 - 60) as f64) * 0.05) } else { 0.0 }));;
                                        a_5_10485 = ((en_7507 * 0.2) + 0.1);;
                                        hi_7530 = m::max(hi_7530, (if (v_6_10466 < (0.42 + a_5_10485)) { 0.95 } else { (if (v_6_10466 < (0.56 + a_5_10485)) { 0.5 } else { 0.12 }) }));;
                                    }
                                }
                            }
                            if (sd_7527 < (0.9 + (en_7507 * 0.6))) {
                                hi_7530 = m::max(hi_7530, 0.92);;
                            }
                            if ((bt_7521 > 0.02) && (y_7492 > 26)) {
                                v_7_10467 = l_g_HT_7198.get((i32i(((((i32i(x_7491) >> (1 & 31)) * 37) + (y_7492 * 113)) + ((i32i((btf_7522 + (i32i((((i32i(x_7491) >> (1 & 31)) * 5) + (y_7492 * 3))) & i32i(7)))) >> (0 & 31)) * 19))) & i32i(1023)));;
                                if (v_7_10467 > 0.88) {
                                    hi_7530 = m::max(hi_7530, (bt_7521 * 0.5));;
                                }
                                v_8_10468 = gs_7545.get((((i32i(((y_7492 * 2) - btf_7522)) & i32i(63)) * 256) + (i32i((x_7491 + (y_7492 * 5))) & i32i(255))));;
                                if (v_8_10468 > 0.5) {
                                    hi_7530 = m::max(hi_7530, (bt_7521 * (if (v_8_10468 > 0.6) { 0.45 } else { 0.25 })));;
                                }
                            }
                            a_6_10486 = ((mi_7514 + ((0.05 * (1.0 - p_wv_7553)) * (1.0 - bt_7521))) * (if (hi_7530 > 0.5) { 0.3 } else { 1.0 }));;
                            if ((a_6_10486 > 0.03) && (y_7492 > 25)) {
                                v_9_10469 = gs_7545.get((((i32i(y_7492) & i32i(63)) * 256) + (i32i((x_7491 + (i32i(wq_7511) >> (1 & 31)))) & i32i(255))));;
                                a_6_10486 = (a_6_10486 * (((if (v_9_10469 > 0.55) { 0.9 } else { (if (v_9_10469 > 0.44) { 0.72 } else { 0.5 }) }) * (1.0 - (z_7526 * 0.5))) * (if (y_7492 > 49) { 0.6 } else { 1.0 })));;
                                j_5_10478 = (((rr_7558 * 128) + self.f_clamp_2_1((x_7491 + ro_7559), 0, 127)) * 3);;
                                r_7496 = (r_7496 + (((l_g_fb_5.geti(j_5_10478) as f64) - r_7496) * a_6_10486));;
                                g_7497 = (g_7497 + (((l_g_fb_5.geti((j_5_10478 + 1)) as f64) - g_7497) * a_6_10486));;
                                bb_7498 = (bb_7498 + (((l_g_fb_5.geti((j_5_10478 + 2)) as f64) - bb_7498) * a_6_10486));;
                            }
                            if (((sl_7518 > 0.02) && (y_7492 > 30)) && (sd_7527 < 7.0)) {
                                v_10_10470 = (((gs_7545.get((((i32i((y_7492 + 5)) & i32i(63)) * 256) + (i32i((x_7491 - i64f(m::floor(s_7483.d[0].get())))) & i32i(255)))) * 0.6) + (gn_7544.get((((i32i((y_7492 * 2)) & i32i(63)) * 256) + (i32i(((x_7491 * 2) - (i64f(m::floor(s_7483.d[0].get())) * 2))) & i32i(255)))) * 0.55)) + (0.22 * (1.0 - self.f_smooth01_150_4(sd_7527, 1, 9))));;
                                if (v_10_10470 > (0.88 - (sl_7518 * 0.2))) {
                                    hi_7530 = m::max(hi_7530, (if (v_10_10470 > (0.91 - (sl_7518 * 0.2))) { 0.7 } else { 0.4 }));;
                                }
                            }
                            if (((x_7491 > 90) && (y_7492 > 47)) && (y_7492 < 57)) {
                                hi_7530 = (hi_7530 * 0.45);;
                            }
                            dk_7529 = (dk_7529 * qt_7562);;
                            hi_7530 = (hi_7530 * (if (hi_7530 > 0.9) { (0.6 + (0.4 * qt_7562)) } else { qt_7562 }));;
                            if tr(dk_7529) {
                                a_7_10487 = (1.0 - dk_7529);;
                                r_7496 = (r_7496 * (a_7_10487 * (1.0 - (dk_7529 * 0.35))));;
                                g_7497 = (g_7497 * a_7_10487);;
                                bb_7498 = (bb_7498 * (1.0 - (dk_7529 * 0.55)));;
                            }
                            if (cs_7561 > 0.01) {
                                a_8_10488 = ((cs_7561 * 0.62) * (1.0 - (0.35 * self.g_P_7157.d[0].get())));;
                                r_7496 = (r_7496 * (1.0 - (a_8_10488 * 0.72)));;
                                g_7497 = (g_7497 * (1.0 - (a_8_10488 * 0.55)));;
                                bb_7498 = (bb_7498 * (1.0 - (a_8_10488 * 0.2)));;
                            }
                            if ((spd_7523 > 0.02) && (x_7491 < 60)) {
                                v_11_10471 = m::abs(((((x_7491 as f64) + 0.5) - self.g_SUN_7141[0]) - pb_7555));;
                                if (v_11_10471 < (pa_7554 + 5.0)) {
                                    a_9_10489 = (((if (v_11_10471 < pa_7554) { 0.9 } else { (if ((y_7492 % 3) == 0) { 0.35 } else { 0.0 }) }) * spd_7523) * sf_7557);;
                                    r_7496 = (r_7496 + ((su_7533.get(0) - r_7496) * a_9_10489));;
                                    g_7497 = (g_7497 + ((su_7533.get(1) - g_7497) * a_9_10489));;
                                    bb_7498 = (bb_7498 + ((su_7533.get(2) - bb_7498) * a_9_10489));;
                                }
                            }
                            if (((spm_7524 > 0.02) && (x_7491 > 40)) && (x_7491 < 84)) {
                                v_12_10472 = m::abs((((x_7491 as f64) + 0.5) - self.g_MOON_7142[0]));;
                                if (v_12_10472 < pm_7556) {
                                    a_10_10490 = ((spm_7524 * sf_7557) * (if ((i32i(y_7492) & i32i(1)) != 0) { 0.8 } else { 0.42 }));;
                                    r_7496 = (r_7496 + ((gl_7504.get(0) - r_7496) * a_10_10490));;
                                    g_7497 = (g_7497 + ((gl_7504.get(1) - g_7497) * a_10_10490));;
                                    bb_7498 = (bb_7498 + ((gl_7504.get(2) - bb_7498) * a_10_10490));;
                                }
                            }
                            hi_2_10458 = ((i64f(m::floor(((hi_7530 * 6.0) + 0.5))) as f64) / 6.0);;
                            if (hi_2_10458 > 0.0) {
                                c_3_10481 = (if ((hi_2_10458 > 0.5) || ((glow_7505 > 0.3) && (hi_2_10458 > 0.3))) { foam_7506.clone() } else { gl_7504.clone() });;
                                r_7496 = (r_7496 + ((c_3_10481.get(0) - r_7496) * hi_2_10458));;
                                g_7497 = (g_7497 + ((c_3_10481.get(1) - g_7497) * hi_2_10458));;
                                bb_7498 = (bb_7498 + ((c_3_10481.get(2) - bb_7498) * hi_2_10458));;
                            }
                            l_g_fb_5.set(n_2_10445, r_7496);;
                            l_g_fb_5.set((n_2_10445 + 1), g_7497);;
                            l_g_fb_5.set((n_2_10445 + 2), bb_7498);;
                            break 'c4;
                        }
                        s0_7563 = (-gsd_7551.get(i_7484));
                        we_7564 = (s0_7563 < reach_7508);
                        b_7490 = self.g_G_7135.r().sh_.r().geti(i_7484);;
                        if we_7564 {
                            q_7494 = (35 + self.f_clamp_2_1((b_7490 + 1), 0, 4));;
                        } else {
                            if (self.g_G_7135.r().fl_.r().get(i_7484) < fl_7519) {
                                q_7494 = (35 + (if (self.g_G_7135.r().fl_.r().get(i_7484) < (fl_7519 - 0.3)) { 0 } else { 1 }));;
                            } else {
                                if ((s0_7563 > (reach_7508 + 0.7)) && (self.g_G_7135.r().sn_.r().get(i_7484) < (sn_7515 * 0.8))) {
                                    q_7494 = (40 + self.f_clamp_2_1(b_7490, 2, 4));;
                                } else {
                                    if ((s0_7563 > (reach_7508 + 0.5)) && (self.g_G_7135.r().sl_.r().get(i_7484) < (sl_7518 * 0.72))) {
                                        q_7494 = (45 + self.f_clamp_2_1(b_7490, 1, 4));;
                                    } else {
                                        if (self.g_G_7135.r().ha_.r().get(i_7484) < (ha_7517 * 0.62)) {
                                            q_7494 = (40 + (if (l_g_HT_7198.get((i32i((i_7484 * 7)) & i32i(1023))) < 0.3) { 2 } else { (if (l_g_HT_7198.get((i32i((i_7484 * 7)) & i32i(1023))) < 0.6) { 3 } else { 4 }) }));;
                                        } else {
                                            q_7494 = (10 + b_7490);;
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        if (((m_7487 == 10) || (m_7487 == 3)) || (m_7487 == 2)) {
                            q_7494 = self.g_G_7135.r().sh_.r().geti(i_7484);;
                            if (self.g_G_7135.r().sn_.r().get(i_7484) < (pk_7516 * 1.02)) {
                                q_7494 = ((if ((pk_7516 < 0.8) && (sl_7518 > 0.3)) { 45 } else { 40 }) + 4.min((q_7494 + (if (m_7487 == 10) { 0 } else { 1 }))));;
                            } else {
                                q_7494 = (q_7494 + (m_7487 * 5));;
                            }
                        } else {
                            q_7494 = self.g_G_7135.r().sh_.r().geti(i_7484);;
                            a_11_10491 = 1.0;;
                            if (((m_7487 == 4) && (rs_7535 >= 0.0)) && ((x_7491 as f64) < (self.g_HUT_7140.x_.get() + 2.0))) {
                                v_13_10473 = self.f_clamp_2_0((((rs_7535 - 0.4) - (((y_7492 - 22) as f64) * 0.05)) * 4.0), 0, 1);;
                                a_11_10491 = (1.0 - (v_13_10473 * (1.0 - self.f_smooth01_150_4(rs_7535, 5, 14))));;
                            }
                            if (self.g_G_7135.r().sn_.r().get(i_7484) < (sn_7515 * a_11_10491)) {
                                q_7494 = (41 + 3.min(q_7494));;
                            } else {
                                if (self.g_G_7135.r().sn_.r().get(i_7484) < ((sl_7518 * 0.8) * a_11_10491)) {
                                    q_7494 = (45 + self.f_clamp_2_1(q_7494, 1, 4));;
                                } else {
                                    if (self.g_G_7135.r().ha_.r().get(i_7484) < (ha_7517 * 0.62)) {
                                        q_7494 = (if (l_g_HT_7198.get((i32i((i_7484 * 7)) & i32i(1023))) < 0.4) { 42 } else { 44 });;
                                    } else {
                                        q_7494 = (q_7494 + (m_7487 * 5));;
                                    }
                                }
                            }
                        }
                    }
                    q_7494 = (q_7494 * 3);;
                    r_3_10497 = { let a_ = { let a_ = 0.0; bb_3_10501 = a_; a_ }; g_3_10499 = a_; a_ };;
                    j_6_10479 = 0;;
                    'l5: while (j_6_10479 < hs_7502.len()) {
                        h_2_10444 = hs_7502.get(j_6_10479);;
                        L_7499 = (self.g_G_7135.r().L_.r().atf(h_2_10444).get(i_7484) * (1.0 - (cs_7561 * 0.7)));;
                        if (m_7487 == 10) {
                            L_7499 = (L_7499 * ((1.0 - (0.45 * self.g_P_7157.d[10].get())) - (0.35 * self.g_P_7157.d[7].get())));;
                        }
                        if (L_7499 > 1.0) {
                            L_7499 = 1.0;;
                        }
                        v_14_10474 = hw_7501.getf(h_2_10444);;
                        r_3_10497 = (r_3_10497 + (v_14_10474 * ((self.g_PA_7181.atf(h_2_10444).get(q_7494) * (1.0 - L_7499)) + (self.g_PB_7182.atf(h_2_10444).get(q_7494) * L_7499))));;
                        g_3_10499 = (g_3_10499 + (v_14_10474 * ((self.g_PA_7181.atf(h_2_10444).get((q_7494 + 1)) * (1.0 - L_7499)) + (self.g_PB_7182.atf(h_2_10444).get((q_7494 + 1)) * L_7499))));;
                        bb_3_10501 = (bb_3_10501 + (v_14_10474 * ((self.g_PA_7181.atf(h_2_10444).get((q_7494 + 2)) * (1.0 - L_7499)) + (self.g_PB_7182.atf(h_2_10444).get((q_7494 + 2)) * L_7499))));;
                        j_6_10479 = j_6_10479 + 1;
                    }
                    if (cs_7561 > 0.01) {
                        a_12_10492 = (cs_7561 * 0.3);;
                        r_3_10497 = (r_3_10497 * (1.0 - (a_12_10492 * 1.2)));;
                        g_3_10499 = (g_3_10499 * (1.0 - a_12_10492));;
                        bb_3_10501 = (bb_3_10501 * (1.0 - (a_12_10492 * 0.4)));;
                    }
                    if (m_7487 == 10) {
                        a_13_10493 = (0.1 + (0.1 * self.g_P_7157.d[10].get()));;
                        r_3_10497 = (r_3_10497 + ((self.g_CUR_7159.r().at(5).get(0) - r_3_10497) * a_13_10493));;
                        g_3_10499 = (g_3_10499 + ((self.g_CUR_7159.r().at(5).get(1) - g_3_10499) * a_13_10493));;
                        bb_3_10501 = (bb_3_10501 + ((self.g_CUR_7159.r().at(5).get(2) - bb_3_10501) * a_13_10493));;
                    } else {
                        if (((m_7487 == 11) && !we_7564) && (self.g_P_7157.d[14].get() > 0.02)) {
                            a_14_10494 = (self.g_P_7157.d[14].get() * 0.13);;
                            r_3_10497 = (r_3_10497 * (1.0 - a_14_10494));;
                            g_3_10499 = (g_3_10499 * (1.0 - (a_14_10494 * 0.9)));;
                            bb_3_10501 = (bb_3_10501 * (1.0 - (a_14_10494 * 0.6)));;
                        } else {
                            if ((m_7487 == 11) && we_7564) {
                                a_15_10495 = (0.22 + (0.2 * mi_7514));;
                                r_3_10497 = (r_3_10497 + ((self.g_CUR_7159.r().at(2).get(0) - r_3_10497) * a_15_10495));;
                                g_3_10499 = (g_3_10499 + ((self.g_CUR_7159.r().at(2).get(1) - g_3_10499) * a_15_10495));;
                                bb_3_10501 = (bb_3_10501 + ((self.g_CUR_7159.r().at(2).get(2) - bb_3_10501) * a_15_10495));;
                            }
                        }
                    }
                    l_g_fb_5.set(n_2_10445, (if (r_3_10497 > 255.0) { 255.0 } else { r_3_10497 }));;
                    l_g_fb_5.set((n_2_10445 + 1), (if (g_3_10499 > 255.0) { 255.0 } else { g_3_10499 }));;
                    l_g_fb_5.set((n_2_10445 + 2), (if (bb_3_10501 > 255.0) { 255.0 } else { bb_3_10501 }));;
                }
                x_7491 = x_7491 + 1; i_7484 = i_7484 + 1;
            }
            y_7492 = y_7492 + 1;
        }
    }

    fn f_lit_1130_0(&self, c_7336: [f64; 3], L_7337: [f64; 3], bo_7338: f64) -> Arr<f64> {
        let mut r_7339: Arr<f64> = <Arr<f64>>::u();
        let mut i_7340: i64 = 0;
        let mut j_7341: i64 = 0;
        let mut m_7342: f64 = f64::NAN;
        let mut w_7343: f64 = f64::NAN;
        let mut l_7344: f64 = f64::NAN;
        let mut u_7345: f64 = f64::NAN;
        let mut q_7346: f64 = f64::NAN;
        let mut j_3_10355: i64 = 0;
        r_7339 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7342 = (((c_7336[0] * 0.3) + (c_7336[1] * 0.55)) + (c_7336[2] * 0.15));
        i_7340 = 0;;
        'l1: while (i_7340 < 3) {
            'c1: {
                w_7343 = self.g_HWT_7160.r().get(i_7340);;
                if (w_7343 < 0.001) {
                    break 'c1;
                }
                l_7344 = vg(&L_7337, i_7340);;
                q_7346 = (if (i_7340 != 0) { 0.72 } else { 0.95 });;
                j_7341 = 0;;
                'l2: while (j_7341 < 3) {
                    u_7345 = ((vg(&c_7336, j_7341) * q_7346) + (m_7342 * (1.0 - q_7346)));;
                    { let t0 = j_7341; let t1 = r_7339.get(t0); let t2 = (t1 + (((w_7343 * u_7345) * (((self.g_SK_7158.r().at(i_7340).at(3).get(j_7341) * (1.0 - l_7344)) * (if (i_7340 != 0) { { let t3 = bo_7338; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7158.r().at(i_7340).at(4).get(j_7341) * l_7344))) / 255.0)); r_7339.set(t0, t2);  };
                    j_7341 = j_7341 + 1;
                }
            }
            i_7340 = i_7340 + 1;
        }
        j_3_10355 = 0;;
        'l3: while (j_3_10355 < 3) {
            r_7339.set(j_3_10355, m::min(255.0, r_7339.get(j_3_10355)));;
            j_3_10355 = j_3_10355 + 1;
        }
        return r_7339.clone();
    }

    fn f_hl_24_0(&self, x_388: f64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20((x_388 + (i_393 as f64)), (y_389 as f64), &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_falls_1155(&self, k_7605: &R<S10>) {
        let mut i_7606: i64 = 0;
        let mut q_7607: [f64; 5] = <[f64; 5]>::u();
        let mut y_7608: f64 = f64::NAN;
        let mut x_7609: f64 = f64::NAN;
        let mut w_7610: i64 = 0;
        let mut h_7611: i64 = 0;
        let mut v_7612: f64 = f64::NAN;
        let mut c_7613: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7614: Arr<f64> = <Arr<f64>>::u();
        let mut t_7615: f64 = f64::NAN;
        let mut y1_7616: f64 = f64::NAN;
        let mut v_2_10521: f64 = f64::NAN;
        c_7613 = self.f_lit_1130_0([255.0, 255.0, 255.0], [0.95, 0.55, 0.75], f64::NAN);
        c2_7614 = self.f_mix_4(&c_7613, &self.g_CUR_7159.r().get(9), 0.35);
        t_7615 = (k_7605.t_.get() * 9.0);
        i_7606 = 0;;
        'l1: while (i_7606 < self.g_FALLS_7150.len()) {
            'c1: {
                q_7607 = self.g_FALLS_7150.get(i_7606);;
                v_7612 = self.f_clamp_2_0(((self.g_P_7157.d[23].get() - q_7607[4]) * 4.0), 0, 1);;
                if (v_7612 <= 0.0) {
                    break 'c1;
                }
                y1_7616 = (q_7607[1] + (i64f(m::round(((q_7607[2] - q_7607[1]) * v_7612))) as f64));;
                w_7610 = (1 + (if tr(q_7607[3]) { (1 + i64f(m::round((self.g_P_7157.d[23].get() * 0.9)))) } else { (if (self.g_P_7157.d[23].get() > 0.8) { 1 } else { 0 }) }));;
                y_7608 = q_7607[1];;
                'l2: while (y_7608 <= y1_7616) {
                    x_7609 = ((q_7607[0] + ((if ((y_7608 > 17.0) && (i_7606 == 0)) { 1 } else { 0 }) as f64)) - ((if ((i_7606 == 4) && (y_7608 > 13.0)) { 1 } else { 0 }) as f64));;
                    h_7611 = 0;;
                    'l3: while (h_7611 < w_7610) {
                        self.f_px_20((x_7609 + (h_7611 as f64)), y_7608, &(if (self.f_m1_619_0((((y_7608 * 1.0) - t_7615) + ((h_7611 * 2) as f64)), 6) < 2.0) { c2_7614.clone() } else { c_7613.clone() }), 0.95);
                        h_7611 = h_7611 + 1;
                    }
                    y_7608 = y_7608 + 1.0;
                }
                if (i_7606 == 0) {
                    v_2_10521 = m::sin((k_7605.t_.get() * 3.0));;
                    self.f_hl_24_0(((x_7609 - 1.0) - ((if (self.g_P_7157.d[23].get() > 0.5) { 1 } else { 0 }) as f64)), 24, (4 + (if (self.g_P_7157.d[23].get() > 0.5) { 2 } else { 0 })), &c_7613, 0.8);
                    self.f_px_20(((x_7609 - 1.0) + ((if (v_2_10521 > 0.0) { 3 } else { 0 }) as f64)), 23.0, &c_7613, 0.6);
                }
            }
            i_7606 = i_7606 + 1;
        }
    }

    fn f_lowcloud_1138(&self, k_7419: &R<S10>, s_7420: &R<S5>) {
        let mut a_7421: f64 = f64::NAN;
        let mut x_7422: i64 = 0;
        let mut y_7423: i64 = 0;
        let mut b_7424: f64 = f64::NAN;
        let mut t_7425: i64 = 0;
        let mut c_7426: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7427: Arr<f64> = <Arr<f64>>::u();
        let mut v_7428: f64 = f64::NAN;
        let mut v_2_10398: f64 = f64::NAN;
        a_7421 = self.g_P_7157.d[24].get();
        t_7425 = i64f(m::floor((s_7420.d[0].get() * 0.5)));
        c_7426 = self.f_mix_4(&self.g_CUR_7159.r().get(6), &self.g_CUR_7159.r().get(7), 0.35);
        c2_7427 = self.f_mix_4(&self.g_CUR_7159.r().get(6), &self.g_CUR_7159.r().get(7), 0.6);
        if (a_7421 < 0.02) {
            return;
        }
        x_7422 = 56;;
        'l1: while (x_7422 < 128) {
            b_7424 = ((-3.0 + (a_7421 * 16.0)) + ((self.g_G_7135.r().nb_.r().get(((24 * 256) + (i32i((x_7422 - t_7425)) & i32i(255)))) - 0.48) * 13.0));;
            y_7423 = 0;;
            'l2: while (((y_7423 as f64) < b_7424) && (y_7423 < 23)) {
                v_7428 = self.f_clamp_2_0(((b_7424 - (y_7423 as f64)) / 4.0), 0, 1);;
                v_2_10398 = ((i64f(m::floor(((v_7428 * 4.0) + 0.5))) as f64) / 4.0);;
                self.f_bl3_618((((y_7423 * 128) + x_7422) * 3), &(if (self.g_G_7135.r().st_.r().get((((y_7423 + 20) * 256) + (i32i((x_7422 - t_7425)) & i32i(255)))) > 0.5) { c2_7427.clone() } else { c_7426.clone() }), ((v_2_10398 * self.f_smooth01_150_1(x_7422, 56, 74)) * 0.94));
                y_7423 = y_7423 + 1;
            }
            x_7422 = x_7422 + 1;
        }
    }

    fn f_plumes_1156(&self, k_7617: &R<S10>, s_7618: &R<S5>) {
        let mut a_7619: f64 = f64::NAN;
        let mut i_7620: i64 = 0;
        let mut j_7621: i64 = 0;
        let mut u_7622: f64 = f64::NAN;
        let mut x_7623: f64 = f64::NAN;
        let mut h_7624: f64 = f64::NAN;
        let mut y_7625: i64 = 0;
        let mut hh_7626: f64 = f64::NAN;
        let mut c_7627: Arr<f64> = <Arr<f64>>::u();
        let mut e_7628: R<S13> = <R<S13>>::u();
        let mut i_2_10527: i64 = 0;
        a_7619 = (self.g_P_7157.d[5].get() + (self.g_P_7157.d[4].get() * 0.3));
        c_7627 = self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * self.g_HWT_7160.r().get(0)));
        i_7620 = 0;;
        'l1: while (i_7620 < 6) {
            e_7628 = s_7618.sws_.r().get(i_7620);;
            if (e_7628.p_.get() < 0.12) {
                a_7619 = m::max(a_7619, (e_7628.a_.get() * 0.8));;
            }
            i_7620 = i_7620 + 1;
        }
        if (self.g_P_7157.d[1].get() > 0.05) {
            c_7627 = self.f_mix_4(&c_7627, &Arr::of(vec![92.0, 255.0, 236.0]), self.g_P_7157.d[1].get());;
        }
        if (a_7619 < 0.1) {
            return;
        }
        i_2_10527 = 0;;
        'l2: while (i_2_10527 < 6) {
            'c2: {
                u_7622 = self.f_m1_619_0(((k_7617.t_.get() * 0.2) + ((i_2_10527 as f64) * 0.37)), 1);;
                x_7623 = (vg(&([6.0, 20.0, 47.0, 56.0, 31.0, 38.0]), i_2_10527) + (u_7622 * 4.0));;
                h_7624 = (m::sin((self.f_clamp_2_0((u_7622 / 0.55), 0, 1) * 3.141592653589793)) * (1.5 + (6.0 * a_7619)));;
                if ((u_7622 > 0.55) || (h_7624 < 1.0)) {
                    break 'c2;
                }
                j_7621 = (-5);;
                'l3: while (j_7621 <= 5) {
                    hh_7626 = ((h_7624 * (1.0 - (((j_7621 + 1).abs() as f64) / 7.0))) * (0.35 + (0.95 * self.f_hsh_615_1((((i_2_10527 * 9) as f64) + ((j_7621 as f64) * 1.7))))));;
                    y_7625 = 0;;
                    'l4: while ((y_7625 as f64) < hh_7626) {
                        self.f_px_20(((x_7623 + (j_7621 as f64)) + ((y_7625 as f64) * (0.25 + (0.5 * self.g_P_7157.d[3].get())))), ((26 - y_7625) as f64), &c_7627, (0.92 - (((y_7625 as f64) / hh_7626) * 0.3)));
                        y_7625 = y_7625 + 1;
                    }
                    j_7621 = j_7621 + 1;
                }
            }
            i_2_10527 = i_2_10527 + 1;
        }
    }

    fn f_lit_1130_1(&self, c_7336: &Arr<f64>, L_7337: [f64; 3], bo_7338: f64) -> Arr<f64> {
        let mut r_7339: Arr<f64> = <Arr<f64>>::u();
        let mut i_7340: i64 = 0;
        let mut j_7341: i64 = 0;
        let mut m_7342: f64 = f64::NAN;
        let mut w_7343: f64 = f64::NAN;
        let mut l_7344: f64 = f64::NAN;
        let mut u_7345: f64 = f64::NAN;
        let mut q_7346: f64 = f64::NAN;
        let mut j_3_10355: i64 = 0;
        r_7339 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7342 = (((c_7336.get(0) * 0.3) + (c_7336.get(1) * 0.55)) + (c_7336.get(2) * 0.15));
        i_7340 = 0;;
        'l1: while (i_7340 < 3) {
            'c1: {
                w_7343 = self.g_HWT_7160.r().get(i_7340);;
                if (w_7343 < 0.001) {
                    break 'c1;
                }
                l_7344 = vg(&L_7337, i_7340);;
                q_7346 = (if (i_7340 != 0) { 0.72 } else { 0.95 });;
                j_7341 = 0;;
                'l2: while (j_7341 < 3) {
                    u_7345 = ((c_7336.get(j_7341) * q_7346) + (m_7342 * (1.0 - q_7346)));;
                    { let t0 = j_7341; let t1 = r_7339.get(t0); let t2 = (t1 + (((w_7343 * u_7345) * (((self.g_SK_7158.r().at(i_7340).at(3).get(j_7341) * (1.0 - l_7344)) * (if (i_7340 != 0) { { let t3 = bo_7338; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7158.r().at(i_7340).at(4).get(j_7341) * l_7344))) / 255.0)); r_7339.set(t0, t2);  };
                    j_7341 = j_7341 + 1;
                }
            }
            i_7340 = i_7340 + 1;
        }
        j_3_10355 = 0;;
        'l3: while (j_3_10355 < 3) {
            r_7339.set(j_3_10355, m::min(255.0, r_7339.get(j_3_10355)));;
            j_3_10355 = j_3_10355 + 1;
        }
        return r_7339.clone();
    }

    fn f_wpx_1157(&self, x_7629: f64, y_7630: f64, c_7631: &Arr<f64>, a_7632: f64) {
        let l_g_WET_7187 = self.g_WET_7187.sl();
        let mut i_7633: i64 = 0;
        let mut x_2_10535: i64 = 0;
        let mut y_2_10536: i64 = 0;
        x_2_10535 = i64f(m::floor(x_7629));;
        y_2_10536 = i64f(m::floor(y_7630));;
        if ((((x_2_10535 < 0) || (x_2_10535 >= 128)) || (y_2_10536 < 27)) || (y_2_10536 >= 64)) {
            return;
        }
        i_7633 = ((y_2_10536 * 128) + x_2_10535);
        if (l_g_WET_7187.geti(i_7633) == 1) {
            self.f_bl3_618((i_7633 * 3), &c_7631, a_7632);
        }
    }

    fn f_fish_1158(&self, k_7634: &R<S10>, s_7635: &R<S5>) {
        let mut al_7636: f64 = f64::NAN;
        let mut i_7637: i64 = 0;
        let mut j_7638: i64 = 0;
        let mut q_7639: R<S33> = <R<S33>>::u();
        let mut a_7640: f64 = f64::NAN;
        let mut X_7641: f64 = f64::NAN;
        let mut Y_7642: f64 = f64::NAN;
        let mut v_7643: f64 = f64::NAN;
        let mut f_7644: i64 = 0;
        let mut c_7645: Arr<f64> = <Arr<f64>>::u();
        let mut d_7646: Arr<f64> = <Arr<f64>>::u();
        let mut big_7647: bool = false;
        let mut t_7648: f64 = f64::NAN;
        let mut g_7649: f64 = f64::NAN;
        let mut sp_7650: f64 = f64::NAN;
        let mut a_2_10541: i64 = 0;
        let mut a_3_10542: i64 = 0;
        let mut X_2_10544: i64 = 0;
        let mut Y_2_10546: i64 = 0;
        al_7636 = self.f_smooth01_150_2(self.g_P_7157.d[15].get(), 0.12, 0.6);
        t_7648 = k_7634.t_.get();
        g_7649 = self.g_P_7157.d[1].get();
        sp_7650 = (if ((s_7635.d[19].get() >= 0.4) && (s_7635.d[19].get() < 3.0)) { (1.0 + (1.2 * m::sin((((s_7635.d[19].get() - 0.4) / 2.6) * 3.141592653589793)))) } else { 1.0 });
        if (al_7636 < 0.03) {
            return;
        }
        i_7637 = 0;;
        'l1: while (i_7637 < 3) {
            q_7639 = self.g_SHO_7206.get(i_7637);;
            c_7645 = self.f_mix_4(&self.f_lit_1130_1(&self.f_C_1(&q_7639.c_.get()), [1.0, 0.85, 0.75], 1.6), &self.g_CUR_7159.r().get(9), 0.12);;
            d_7646 = self.f_mix_4(&self.f_lit_1130_1(&self.f_C_1(&q_7639.d_.get()), [0.9, 0.6, 0.5], 1.6), &self.g_CUR_7159.r().get(9), 0.2);;
            j_7638 = 0;;
            'l2: while ((j_7638 as f64) < q_7639.n_.get()) {
                'c2: {
                    a_7640 = (((t_7648 * q_7639.w_.get()) + q_7639.p_.get()) - ((j_7638 as f64) * 0.045));;
                    X_7641 = (((q_7639.x_.get() + (q_7639.rx_.get() * m::sin(a_7640))) + ((((self.f_hsh_615_1((((j_7638 as f64) * 3.1) + (i_7637 as f64))) - 0.5) * 2.0) * q_7639.sx_.get()) * sp_7650)) + (0.8 * m::sin(((t_7648 * 1.1) + ((j_7638 * 2) as f64)))));;
                    Y_7642 = ((((q_7639.y_.get() + (q_7639.ry_.get() * m::sin(((a_7640 * 2.0) + 1.0)))) + ((((((((j_7638 * 5) as f64) % q_7639.n_.get()) / (q_7639.n_.get() - 1.0)) - 0.5) * 2.0) * q_7639.sy_.get()) * sp_7650)) + (0.5 * m::sin(((t_7648 * 0.9) + (j_7638 as f64))))) + ((self.f_hsh_615_1((((j_7638 as f64) * 7.7) + ((i_7637 * 3) as f64))) - 0.5) * q_7639.sy_.get()));;
                    v_7643 = m::cos(a_7640);;
                    f_7644 = (if (v_7643 > 0.0) { 1 } else { (-1) });;
                    big_7647 = (Y_7642 > 41.0);;
                    X_2_10544 = i64f(m::floor(X_7641));;
                    Y_2_10546 = i64f(m::floor(Y_7642));;
                    if (g_7649 > 0.05) {
                        a_2_10541 = 2;;
                        'l3: while (a_2_10541 < 9) {
                            self.f_wpx_1157(((X_2_10544 - (f_7644 * a_2_10541)) as f64), ((Y_2_10546 + (if ((a_2_10541 > 5) && ((i32i((a_2_10541 + j_7638)) & i32i(1)) != 0)) { 1 } else { 0 })) as f64), &Arr::<f64>::of(vec![100.0, 255.0, 226.0]), ((g_7649 * 0.8) * (1.0 - ((a_2_10541 as f64) / 9.0))));
                            a_2_10541 = a_2_10541 + 1;
                        }
                    }
                    if ((self.g_P_7157.d[15].get() > 0.4) && (self.g_P_7157.d[0].get() < 0.9)) {
                        a_3_10542 = (-1);;
                        'l4: while (a_3_10542 < 2) {
                            self.f_wpx_1157((((X_2_10544 + a_3_10542) + 1) as f64), ((Y_2_10546 + (if big_7647 { 5 } else { 3 })) as f64), &Arr::<f64>::of(vec![12.0, 52.0, 110.0]), ((0.4 * al_7636) * (1.0 - self.g_P_7157.d[0].get())));
                            a_3_10542 = a_3_10542 + 1;
                        }
                    }
                    if (m::abs(v_7643) < 0.14) {
                        self.f_wpx_1157((X_2_10544 as f64), (Y_2_10546 as f64), &c_7645, al_7636);
                        self.f_wpx_1157((X_2_10544 as f64), ((Y_2_10546 + 1) as f64), &d_7646, (al_7636 * 0.8));
                        break 'c2;
                    }
                    self.f_wpx_1157((X_2_10544 as f64), (Y_2_10546 as f64), &c_7645, al_7636);
                    self.f_wpx_1157(((X_2_10544 - f_7644) as f64), (Y_2_10546 as f64), &c_7645, al_7636);
                    if big_7647 {
                        self.f_wpx_1157((X_2_10544 as f64), ((Y_2_10546 + 1) as f64), &d_7646, (al_7636 * 0.9));
                        self.f_wpx_1157(((X_2_10544 - f_7644) as f64), ((Y_2_10546 + 1) as f64), &c_7645, (al_7636 * 0.9));
                        self.f_wpx_1157(((X_2_10544 - (2 * f_7644)) as f64), (Y_2_10546 as f64), &c_7645, al_7636);
                        self.f_wpx_1157(((X_2_10544 - (3 * f_7644)) as f64), ((Y_2_10546 + (if (m::sin(((t_7648 * 7.0) + ((j_7638 * 2) as f64))) > 0.0) { 1 } else { 0 })) as f64), &d_7646, (al_7636 * 0.8));
                    } else {
                        self.f_wpx_1157(((X_2_10544 - (2 * f_7644)) as f64), (Y_2_10546 as f64), &d_7646, (al_7636 * 0.8));
                    }
                }
                j_7638 = j_7638 + 1;
            }
            i_7637 = i_7637 + 1;
        }
    }

    fn f_manta_1159(&self, k_7651: &R<S10>, s_7652: &R<S5>) {
        let mut u_7653: f64 = f64::NAN;
        let mut n_7654: f64 = f64::NAN;
        let mut X_7655: f64 = f64::NAN;
        let mut Y_7656: f64 = f64::NAN;
        let mut vx_7657: f64 = f64::NAN;
        let mut vy_7658: f64 = f64::NAN;
        let mut sq_7659: f64 = f64::NAN;
        let mut L_7660: f64 = f64::NAN;
        let mut S_7661: f64 = f64::NAN;
        let mut fl_7662: f64 = f64::NAN;
        let mut x_7663: i64 = 0;
        let mut y_7664: i64 = 0;
        let mut ly_7666: f64 = f64::NAN;
        let mut v_7667: f64 = f64::NAN;
        let mut w_7668: f64 = f64::NAN;
        let mut f_7669: f64 = f64::NAN;
        let mut e_7670: bool = false;
        let mut g_7671: f64 = f64::NAN;
        let mut dark_7672: Arr<f64> = <Arr<f64>>::u();
        let mut rim_7673: Arr<f64> = <Arr<f64>>::u();
        let mut al_7674: f64 = f64::NAN;
        let mut dx_7675: f64 = f64::NAN;
        let mut dy_7676: f64 = f64::NAN;
        let mut b_7677: f64 = f64::NAN;
        if (s_7652.d[17].get() < 0.0) {
            return;
        }
        u_7653 = m::min(1.0, (s_7652.d[17].get() / 15.0));
        n_7654 = (1.0 - u_7653);
        X_7655 = ((((((n_7654 * n_7654) * n_7654) * 38.0) + ((((3.0 * n_7654) * n_7654) * u_7653) * 44.0)) + ((((3.0 * n_7654) * u_7653) * u_7653) * 72.0)) + (((u_7653 * u_7653) * u_7653) * 142.0));
        Y_7656 = ((((((n_7654 * n_7654) * n_7654) * 76.0) + ((((3.0 * n_7654) * n_7654) * u_7653) * 36.0)) + ((((3.0 * n_7654) * u_7653) * u_7653) * 30.0)) + (((u_7653 * u_7653) * u_7653) * 40.0));
        vx_7657 = (((((3.0 * n_7654) * n_7654) * 6.0) + (((6.0 * n_7654) * u_7653) * 28.0)) + (((3.0 * u_7653) * u_7653) * 70.0));
        vy_7658 = (((((-3.0 * n_7654) * n_7654) * 40.0) - (((6.0 * n_7654) * u_7653) * 6.0)) + (((3.0 * u_7653) * u_7653) * 10.0));
        sq_7659 = 0.62;
        S_7661 = (9.0 + (self.f_clamp_2_0((Y_7656 - 32.0), 0, 34) * 0.3));
        fl_7662 = (1.0 - (0.13 * (0.5 + (0.5 * m::sin((s_7652.d[17].get() * 2.3))))));
        g_7671 = self.g_P_7157.d[1].get();
        dark_7672 = self.f_mix_4(&self.g_CUR_7159.r().get(8), &Arr::<f64>::of(vec![8.0, 26.0, 62.0]), 0.55);
        rim_7673 = (if (g_7671 > 0.05) { self.f_mix_4(&self.g_CUR_7159.r().get(9), &Arr::<f64>::of(vec![92.0, 255.0, 232.0]), g_7671) } else { self.f_mix_4(&self.g_CUR_7159.r().get(9), &self.g_CUR_7159.r().get(11), 0.25) });
        al_7674 = (0.45 + (0.37 * self.g_P_7157.d[15].get()));
        vy_7658 = (vy_7658 / sq_7659);;
        L_7660 = m::sqrt(((vx_7657 * vx_7657) + (vy_7658 * vy_7658)));;
        vx_7657 = (vx_7657 / L_7660);;
        vy_7658 = (vy_7658 / L_7660);;
        y_7664 = 27.max(i64f(m::floor((Y_7656 - (S_7661 * 1.2)))));;
        'l1: while ((y_7664 as f64) <= m::min(((64 - 1) as f64), (Y_7656 + (S_7661 * 1.2)))) {
            x_7663 = 0.max(i64f(m::floor((X_7655 - (S_7661 * 1.4)))));;
            'l2: while ((x_7663 as f64) <= m::min(((128 - 1) as f64), (X_7655 + (S_7661 * 1.4)))) {
                'c2: {
                    dx_7675 = (((x_7663 as f64) + 0.5) - X_7655);;
                    dy_7676 = ((((y_7664 as f64) + 0.5) - Y_7656) / sq_7659);;
                    w_7668 = (((dx_7675 * vx_7657) + (dy_7676 * vy_7658)) / S_7661);;
                    ly_7666 = ((((-dx_7675) * vy_7658) + (dy_7676 * vx_7657)) / S_7661);;
                    v_7667 = (m::abs(ly_7666) / fl_7662);;
                    if (v_7667 < 1.0) {
                        f_7669 = ((0.44 - (0.44 * m::pow(v_7667, 1.7))) - (0.16 * m::pow(v_7667, 6.0)));;
                        b_7677 = (((-0.46) + (0.54 * m::pow(v_7667, 0.6))) - (((0.28 * v_7667) * v_7667) * v_7667));;
                        if ((w_7668 < f_7669) && (w_7668 > b_7677)) {
                            e_7670 = (((f_7669 - w_7668) < (1.1 / S_7661)) && (v_7667 > 0.2));;
                            self.f_wpx_1157((x_7663 as f64), (y_7664 as f64), &(if e_7670 { rim_7673.clone() } else { dark_7672.clone() }), (if e_7670 { ((0.4 * al_7674) + (0.45 * g_7671)) } else { al_7674 }));
                            break 'c2;
                        }
                    }
                    if ((((v_7667 > 0.1) && (v_7667 < 0.22)) && (w_7668 > 0.3)) && (w_7668 < 0.6)) {
                        self.f_wpx_1157((x_7663 as f64), (y_7664 as f64), &dark_7672, al_7674);
                    } else {
                        if (((v_7667 < (0.75 / S_7661)) && (w_7668 < (-0.4))) && (w_7668 > (-1.15))) {
                            self.f_wpx_1157((x_7663 as f64), (y_7664 as f64), &dark_7672, (al_7674 * (1.25 + (w_7668 * 0.7))));
                        }
                    }
                }
                x_7663 = x_7663 + 1;
            }
            y_7664 = y_7664 + 1;
        }
    }

    fn f_heave_1143_0(&self, s_7448: &R<S5>, x_7449: i64, y_7450: f64) -> f64 {
        let mut i_7451: i64 = 0;
        let mut e_7452: R<S13> = <R<S13>>::u();
        let mut d_7453: f64 = f64::NAN;
        let mut h_7454: f64 = f64::NAN;
        h_7454 = 0.0;
        i_7451 = 0;;
        'l1: while (i_7451 < 6) {
            'c1: {
                e_7452 = s_7448.sws_.r().get(i_7451);;
                if (e_7452.p_.get() >= 1.6) {
                    break 'c1;
                }
                d_7453 = ((y_7450 - self.f_swellY_1142_0(&e_7452, x_7449)) / (3.0 + (4.0 * e_7452.p_.get())));;
                if ((d_7453 > -2.0) && (d_7453 < 2.0)) {
                    h_7454 = (h_7454 + ((e_7452.a_.get() * m::cos(((d_7453 * 3.141592653589793) / 4.0))) * m::cos(((d_7453 * 3.141592653589793) / 4.0))));;
                }
            }
            i_7451 = i_7451 + 1;
        }
        return h_7454;
    }

    fn f_lit_1130_2(&self, c_7336: &Arr<f64>, L_7337: f64, bo_7338: f64) -> Arr<f64> {
        let mut r_7339: Arr<f64> = <Arr<f64>>::u();
        let mut i_7340: i64 = 0;
        let mut j_7341: i64 = 0;
        let mut m_7342: f64 = f64::NAN;
        let mut w_7343: f64 = f64::NAN;
        let mut l_7344: f64 = f64::NAN;
        let mut u_7345: f64 = f64::NAN;
        let mut q_7346: f64 = f64::NAN;
        let mut j_3_10355: i64 = 0;
        r_7339 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7342 = (((c_7336.get(0) * 0.3) + (c_7336.get(1) * 0.55)) + (c_7336.get(2) * 0.15));
        i_7340 = 0;;
        'l1: while (i_7340 < 3) {
            'c1: {
                w_7343 = self.g_HWT_7160.r().get(i_7340);;
                if (w_7343 < 0.001) {
                    break 'c1;
                }
                l_7344 = L_7337;;
                q_7346 = (if (i_7340 != 0) { 0.72 } else { 0.95 });;
                j_7341 = 0;;
                'l2: while (j_7341 < 3) {
                    u_7345 = ((c_7336.get(j_7341) * q_7346) + (m_7342 * (1.0 - q_7346)));;
                    { let t0 = j_7341; let t1 = r_7339.get(t0); let t2 = (t1 + (((w_7343 * u_7345) * (((self.g_SK_7158.r().at(i_7340).at(3).get(j_7341) * (1.0 - l_7344)) * (if (i_7340 != 0) { { let t3 = bo_7338; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7158.r().at(i_7340).at(4).get(j_7341) * l_7344))) / 255.0)); r_7339.set(t0, t2);  };
                    j_7341 = j_7341 + 1;
                }
            }
            i_7340 = i_7340 + 1;
        }
        j_3_10355 = 0;;
        'l3: while (j_3_10355 < 3) {
            r_7339.set(j_3_10355, m::min(255.0, r_7339.get(j_3_10355)));;
            j_3_10355 = j_3_10355 + 1;
        }
        return r_7339.clone();
    }

    fn f_m1_619_2(&self, v_4060: f64, n_4061: f64) -> f64 {
        let mut v_2_9292: f64 = f64::NAN;
        v_2_9292 = (v_4060 % n_4061);;
        return (if (v_2_9292 < 0.0) { (v_2_9292 + n_4061) } else { v_2_9292 });
    }

    fn f_hl_24_1(&self, x_388: f64, y_389: i64, w_390: f64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while ((i_393 as f64) < w_390) {
            self.f_px_20((x_388 + (i_393 as f64)), (y_389 as f64), &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_hl_24_2(&self, x_388: f64, y_389: f64, w_390: f64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while ((i_393 as f64) < w_390) {
            self.f_px_20((x_388 + (i_393 as f64)), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_turtle_1160(&self, k_7678: &R<S10>, s_7679: &R<S5>) {
        let mut u_7680: f64 = f64::NAN;
        let mut x_7681: f64 = f64::NAN;
        let mut y_7682: f64 = f64::NAN;
        let mut up_7683: f64 = f64::NAN;
        let mut a_7684: f64 = f64::NAN;
        let mut R_7685: Arr<Sym> = <Arr<Sym>>::u();
        let mut pal_7686: R<S34> = <R<S34>>::u();
        let mut dx_7687: i64 = 0;
        let mut dy_7688: i64 = 0;
        let mut v_7689: Sym = Sym(0);
        let mut t_7691: f64 = f64::NAN;
        let mut al_7692: f64 = f64::NAN;
        let mut c_7693: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10560: i64 = 0;
        let mut y_2_10561: i64 = 0;
        let mut dy_3_10563: i64 = 0;
        let mut dx_3_10565: i64 = 0;
        let mut dx_4_10566: i64 = 0;
        if (s_7679.d[18].get() < 0.0) {
            return;
        }
        u_7680 = s_7679.d[18].get();
        up_7683 = 0.0;
        t_7691 = k_7678.t_.get();
        al_7692 = (self.f_clamp_2_3((0.55 + (0.45 * self.g_P_7157.d[15].get())), 0, 0.95) * (1.0 - (self.g_P_7157.d[11].get() * 0.3)));
        if (u_7680 < 9.0) {
            x_7681 = (138.0 - (8.0 * u_7680));;
            y_7682 = 58.0;;
        } else {
            if (u_7680 < 14.0) {
                x_7681 = (66.0 - (1.6 * (u_7680 - 9.0)));;
                y_7682 = 58.0;;
                up_7683 = (self.f_smooth01_150_3(u_7680, 9, 9.6) * (1.0 - self.f_smooth01_150_4(u_7680, 13, 14)));;
            } else {
                x_7681 = (58.0 - (7.0 * (u_7680 - 14.0)));;
                y_7682 = (58.0 - (21.0 * self.f_smooth01_150_4(u_7680, 14, 20)));;
            }
        }
        if (u_7680 >= 14.0) {
            x_7681 = m::max(-14.0, x_7681);;
        }
        x_2_10560 = i64f(m::round(x_7681));;
        y_2_10561 = i64f(m::round((y_7682 + (self.f_heave_1143_0(&s_7679, x_2_10560, y_7682) * (-1.5)))));;
        R_7685 = self.g_TSW_7209.getf(vg(&([0.0, 1.0, 2.0, 1.0]), (i64f(m::floor((t_7691 * (if (up_7683 > 0.5) { 0.9 } else { 1.7 })))) % 4)));;
        pal_7686 = { let t0: Arr<f64> = self.f_mix_4(&self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![108.0, 88.0, 72.0])), 0.7, f64::NAN), &self.g_CUR_7159.r().get(8), 0.25); let t1: Arr<f64> = self.f_mix_4(&self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![200.0, 152.0, 88.0])), 0.85, f64::NAN), &self.g_CUR_7159.r().get(9), 0.12); let t2: Arr<f64> = self.f_mix_4(&self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![236.0, 196.0, 124.0])), 0.95, f64::NAN), &self.g_CUR_7159.r().get(9), 0.1); let t3: Arr<f64> = self.f_mix_4(&self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![168.0, 216.0, 152.0])), 0.9, f64::NAN), &self.g_CUR_7159.r().get(9), 0.1); let t4: Arr<f64> = self.f_mix_4(&self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![108.0, 172.0, 128.0])), 0.8, f64::NAN), &self.g_CUR_7159.r().get(9), 0.18); let t5: Arr<f64> = Arr::<f64>::of(vec![24.0, 32.0, 48.0]); R::new(S34 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5)], x: Default::default() }) };;
        if (self.g_P_7157.d[15].get() > 0.3) {
            dy_7688 = 0;;
            'l1: while (dy_7688 < 3) {
                dx_7687 = ((-7) + dy_7688);;
                'l2: while (dx_7687 < (8 - dy_7688)) {
                    self.f_wpx_1157((((x_2_10560 + dx_7687) + 3) as f64), (((y_2_10561 + 9) + dy_7688) as f64), &Arr::<f64>::of(vec![10.0, 40.0, 90.0]), ((0.3 * self.g_P_7157.d[15].get()) * (1.0 - (self.g_P_7157.d[0].get() * 0.6))));
                    dx_7687 = dx_7687 + 1;
                }
                dy_7688 = dy_7688 + 1;
            }
        }
        if (self.g_P_7157.d[1].get() > 0.05) {
            dx_3_10565 = 0;;
            'l3: while (dx_3_10565 < 14) {
                self.f_wpx_1157((((x_2_10560 + 9) + dx_3_10565) as f64), (((y_2_10561 - 2) + ((dx_3_10565 * 5) % 7)) as f64), &Arr::<f64>::of(vec![92.0, 255.0, 232.0]), ((self.g_P_7157.d[1].get() * 0.7) * (1.0 - ((dx_3_10565 as f64) / 14.0))));
                dx_3_10565 = dx_3_10565 + 1;
            }
        }
        dy_3_10563 = 0;;
        'l4: while (dy_3_10563 < R_7685.len()) {
            dx_4_10566 = 0;;
            'l5: while (dx_4_10566 < 18) {
                v_7689 = self.st.char_at(R_7685.get(dy_3_10563), ((17 - dx_4_10566) as f64));;
                if (v_7689 != Sym(48)) {
                    self.f_wpx_1157((((x_2_10560 - 8) + dx_4_10566) as f64), (((y_2_10561 - 5) + dy_3_10563) as f64), &pal_7686.dg(v_7689), al_7692);
                }
                dx_4_10566 = dx_4_10566 + 1;
            }
            dy_3_10563 = dy_3_10563 + 1;
        }
        if (up_7683 > 0.05) {
            c_7693 = (if (self.g_P_7157.d[1].get() > 0.3) { Arr::<f64>::of(vec![92.0, 255.0, 232.0]) } else { self.g_CUR_7159.r().get(11) });;
            self.f_px_20(((x_2_10560 - 8) as f64), ((y_2_10561 - 1) as f64), &pal_7686.d[3].get(), f64::NAN);
            self.f_px_20(((x_2_10560 - 9) as f64), ((y_2_10561 - 1) as f64), &pal_7686.d[3].get(), up_7683);
            self.f_px_20(((x_2_10560 - 9) as f64), (y_2_10561 as f64), &pal_7686.d[3].get(), up_7683);
            a_7684 = (self.f_m1_619_2((u_7680 - 9.0), 1.7) / 1.7);;
            self.f_hl_24_1((((x_2_10560 - 12) as f64) - (a_7684 * 4.0)), (y_2_10561 + 2), (9.0 + (a_7684 * 8.0)), &c_7693, ((0.8 * up_7683) * (1.0 - a_7684)));
            self.f_hl_24_2((((x_2_10560 - 10) as f64) - (a_7684 * 3.0)), (((y_2_10561 - 3) as f64) - a_7684), (6.0 + (a_7684 * 6.0)), &c_7693, ((0.55 * up_7683) * (1.0 - a_7684)));
        }
    }

    fn f_smoke_1154(&self, k_7595: &R<S10>, s_7596: &R<S5>) {
        let l_g_WET_7187 = self.g_WET_7187.sl();
        let mut x_7597: i64 = 0;
        let mut y_7598: i64 = 0;
        let mut i_7599: i64 = 0;
        let mut v_7600: f64 = f64::NAN;
        let mut a_7601: f64 = f64::NAN;
        let mut c_7602: Arr<f64> = <Arr<f64>>::u();
        let mut t_7603: i64 = 0;
        let mut u_7604: i64 = 0;
        if (self.g_P_7157.d[25].get() < 0.02) {
            return;
        }
        c_7602 = self.f_mix_4(&self.g_CUR_7159.r().get(5), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * self.g_HWT_7160.r().get(0)));
        t_7603 = i64f(m::floor((k_7595.t_.get() * 2.2)));
        u_7604 = i64f(m::floor((k_7595.t_.get() * 1.4)));
        y_7598 = 25;;
        'l1: while (y_7598 < 54) {
            x_7597 = 0;;
            'l2: while (x_7597 < 128) {
                'c2: {
                    i_7599 = ((y_7598 * 128) + x_7597);;
                    if (l_g_WET_7187.geti(i_7599) != 1) {
                        break 'c2;
                    }
                    v_7600 = ((self.g_G_7135.r().nb_.r().get((((i32i((y_7598 + (i32i(u_7604) >> (1 & 31)))) & i32i(63)) * 256) + (i32i(((i32i(x_7597) >> (1 & 31)) - t_7603)) & i32i(255)))) * 0.35) + (0.65 * self.g_G_7135.r().st_.r().get((((i32i((y_7598 + u_7604)) & i32i(63)) * 256) + (i32i((x_7597 - t_7603)) & i32i(255))))));;
                    a_7601 = (((self.f_clamp_2_0(((v_7600 - 0.44) * 4.5), 0, 1) * self.g_P_7157.d[25].get()) * 0.8) * (1.0 - (((y_7598 - 36).abs() as f64) / 20.0)));;
                    if (a_7601 > 0.03) {
                        self.f_bl3_618((i_7599 * 3), &c_7602, ((i64f(m::floor((a_7601 * 7.0))) as f64) / 7.0));
                    }
                }
                x_7597 = x_7597 + 1;
            }
            y_7598 = y_7598 + 1;
        }
    }

    fn f_mist_1153(&self, k_7569: &R<S10>, s_7570: &R<S5>) {
        let l_g_FW_7192 = self.g_FW_7192.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_SQ_7191 = self.g_SQ_7191.sl();
        let l_g_HT_7198 = self.g_HT_7198.sl();
        let mut i_7571: i64 = 0;
        let mut j_7572: i64 = 0;
        let mut x_7573: i64 = 0;
        let mut y_7574: i64 = 0;
        let mut z_7575: f64 = f64::NAN;
        let mut a_7576: f64 = f64::NAN;
        let mut c_7577: Arr<f64> = <Arr<f64>>::u();
        let mut c0_7578: f64 = f64::NAN;
        let mut c1_7579: f64 = f64::NAN;
        let mut c2_7580: f64 = f64::NAN;
        let mut u_7581: i64 = 0;
        let mut v_7582: i64 = 0;
        let mut fg_7583: f64 = f64::NAN;
        let mut hz_7584: f64 = f64::NAN;
        let mut nb_7585: Ta<f32> = <Ta<f32>>::u();
        let mut st_7586: Ta<f32> = <Ta<f32>>::u();
        let mut m_7587: Ta<u8> = <Ta<u8>>::u();
        let mut Z_7588: Ta<f32> = <Ta<f32>>::u();
        let mut r1_7589: i64 = 0;
        let mut r2_7590: i64 = 0;
        let mut fv_7591: f64 = f64::NAN;
        let mut sq_7592: i64 = 0;
        let mut q_7593: f64 = f64::NAN;
        let mut g_7594: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_10511: f64 = f64::NAN;
        let mut a_3_10512: f64 = f64::NAN;
        let mut a_4_10513: f64 = f64::NAN;
        c_7577 = self.g_CUR_7159.r().get(5);
        c0_7578 = c_7577.get(0);
        c1_7579 = c_7577.get(1);
        c2_7580 = c_7577.get(2);
        u_7581 = i64f(m::floor((k_7569.t_.get() * 1.6)));
        v_7582 = i64f(m::floor((k_7569.t_.get() * 2.4)));
        fg_7583 = self.g_P_7157.d[11].get();
        hz_7584 = (self.g_P_7157.d[26].get() * 0.8);
        nb_7585 = self.g_G_7135.r().nb_.get();
        st_7586 = self.g_G_7135.r().st_.get();
        m_7587 = self.g_G_7135.r().m_.get();
        Z_7588 = self.g_G_7135.r().z_.get();
        sq_7592 = (if (s_7570.d[21].get() >= 0.0) { 1 } else { 0 });
        if (((fg_7583 + hz_7584) < 0.01) && !(sq_7592 != 0)) {
            return;
        }
        g_7594 = self.f_mix_4(&self.g_CUR_7159.r().get(5), &self.g_CUR_7159.r().get(6), 0.35);;
        y_7574 = 0;; i_7571 = 0;; j_7572 = 0;;
        'l1: while (y_7574 < 64) {
            r1_7589 = ((i32i(((i32i(y_7574) >> (1 & 31)) + 20)) & i32i(63)) * 256);;
            r2_7590 = ((i32i(y_7574) & i32i(63)) * 256);;
            fv_7591 = (if (y_7574 < 23) { (0.28 + (0.62 * self.f_smooth01_150_1(y_7574, 5, 21))) } else { (0.9 - (0.62 * self.f_smooth01_150_1(y_7574, 30, 58))) });;
            x_7573 = 0;;
            'l2: while (x_7573 < 128) {
                'c2: {
                    z_7575 = (if (m_7587.geti(i_7571) != 0) { Z_7588.get(i_7571) } else { 0.6 });;
                    if ((z_7575 < 0.13) && (m_7587.geti(i_7571) != 11)) {
                        break 'c2;
                    }
                    a_7576 = (hz_7584 * z_7575);;
                    if (fg_7583 > 0.004) {
                        a_7576 = (a_7576 + ((fg_7583 * self.f_clamp_2_3((((fv_7591 + ((z_7575 - 0.4) * 0.25)) + (0.7 * (nb_7585.get((r1_7589 + (i32i((x_7573 - u_7581)) & i32i(255)))) - 0.5))) + (0.4 * (st_7586.get((r2_7590 + (i32i((x_7573 - v_7582)) & i32i(255)))) - 0.5))), 0, 0.95)) * (1.0 - (l_g_FW_7192.get(x_7573) * (if (y_7574 < 27) { 0.85 } else { 0.4 })))));;
                    }
                    if (a_7576 > 0.0625) {
                        a_2_10511 = (((if (a_7576 > 0.94) { 15 } else { (i32f((a_7576 * 16.0)) | i32i(0)) }) as f64) / 16.0);;
                        { let t0 = j_7572; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c0_7578 - (l_g_fb_5.geti(j_7572) as f64)) * a_2_10511)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_7572 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c1_7579 - (l_g_fb_5.geti((j_7572 + 1)) as f64)) * a_2_10511)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_7572 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c2_7580 - (l_g_fb_5.geti((j_7572 + 2)) as f64)) * a_2_10511)); l_g_fb_5.set(t6, t8);  };
                    }
                    if (sq_7592 != 0) {
                        q_7593 = l_g_SQ_7191.get(((x_7573 + 30) + (i32i((40 - y_7574)) >> (2 & 31))));;
                        if (q_7593 > 0.02) {
                            a_3_10512 = ((q_7593 * (if (y_7574 < 27) { 0.72 } else { (0.72 - (0.42 * self.f_smooth01_150_1(y_7574, 27, 56))) })) * (0.8 + (0.25 * l_g_HT_7198.get((i32i(((x_7573 * 3) + (i32i(y_7574) >> (4 & 31)))) & i32i(1023))))));;
                            a_4_10513 = ((i64f(m::floor((a_3_10512 * 12.0))) as f64) / 12.0);;
                            { let t9 = j_7572; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((g_7594.get(0) - (l_g_fb_5.geti(j_7572) as f64)) * a_4_10513)); l_g_fb_5.set(t9, t11);  };
                            { let t12 = (j_7572 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((g_7594.get(1) - (l_g_fb_5.geti((j_7572 + 1)) as f64)) * a_4_10513)); l_g_fb_5.set(t12, t14);  };
                            { let t15 = (j_7572 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((g_7594.get(2) - (l_g_fb_5.geti((j_7572 + 2)) as f64)) * a_4_10513)); l_g_fb_5.set(t15, t17);  };
                        }
                    }
                }
                x_7573 = x_7573 + 1; i_7571 = i_7571 + 1; j_7572 = (j_7572 + 3);;
            }
            y_7574 = y_7574 + 1;
        }
    }

    fn f_swellY_1142_1(&self, e_7445: &R<S13>, x_7446: f64) -> f64 {
        let mut p_7447: f64 = f64::NAN;
        p_7447 = e_7445.p_.get();
        return ((((25.0 + ((40.0 * p_7447) * (0.35 + (0.65 * p_7447)))) + ((1.0 + (3.4 * p_7447)) * m::sin(((x_7446 * 0.036) + (e_7445.n_.get() * 1.9))))) + ((0.4 + p_7447) * m::sin(((x_7446 * 0.11) + (e_7445.n_.get() * 4.0))))) + (((x_7446 - 64.0) * 0.03) * ((if ((i32f(e_7445.n_.get()) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)));
    }

    fn f_heave_1143_1(&self, s_7448: &R<S5>, x_7449: f64, y_7450: i64) -> f64 {
        let mut i_7451: i64 = 0;
        let mut e_7452: R<S13> = <R<S13>>::u();
        let mut d_7453: f64 = f64::NAN;
        let mut h_7454: f64 = f64::NAN;
        h_7454 = 0.0;
        i_7451 = 0;;
        'l1: while (i_7451 < 6) {
            'c1: {
                e_7452 = s_7448.sws_.r().get(i_7451);;
                if (e_7452.p_.get() >= 1.6) {
                    break 'c1;
                }
                d_7453 = (((y_7450 as f64) - self.f_swellY_1142_1(&e_7452, x_7449)) / (3.0 + (4.0 * e_7452.p_.get())));;
                if ((d_7453 > -2.0) && (d_7453 < 2.0)) {
                    h_7454 = (h_7454 + ((e_7452.a_.get() * m::cos(((d_7453 * 3.141592653589793) / 4.0))) * m::cos(((d_7453 * 3.141592653589793) / 4.0))));;
                }
            }
            i_7451 = i_7451 + 1;
        }
        return h_7454;
    }

    fn f_heave_1143_2(&self, s_7448: &R<S5>, x_7449: i64, y_7450: i64) -> f64 {
        let mut i_7451: i64 = 0;
        let mut e_7452: R<S13> = <R<S13>>::u();
        let mut d_7453: f64 = f64::NAN;
        let mut h_7454: f64 = f64::NAN;
        h_7454 = 0.0;
        i_7451 = 0;;
        'l1: while (i_7451 < 6) {
            'c1: {
                e_7452 = s_7448.sws_.r().get(i_7451);;
                if (e_7452.p_.get() >= 1.6) {
                    break 'c1;
                }
                d_7453 = (((y_7450 as f64) - self.f_swellY_1142_0(&e_7452, x_7449)) / (3.0 + (4.0 * e_7452.p_.get())));;
                if ((d_7453 > -2.0) && (d_7453 < 2.0)) {
                    h_7454 = (h_7454 + ((e_7452.a_.get() * m::cos(((d_7453 * 3.141592653589793) / 4.0))) * m::cos(((d_7453 * 3.141592653589793) / 4.0))));;
                }
            }
            i_7451 = i_7451 + 1;
        }
        return h_7454;
    }

    fn f_hl_24_3(&self, x_388: i64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20(((x_388 + i_393) as f64), (y_389 as f64), &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_legs_1170(&self, k_7806: &R<S10>, s_7807: &R<S5>) {
        let mut wl_7808: i64 = 0;
        let mut i_7809: i64 = 0;
        let mut x_7810: i64 = 0;
        let mut y_7811: i64 = 0;
        let mut c1_7812: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7813: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7814: Arr<f64> = <Arr<f64>>::u();
        let mut t_7815: f64 = f64::NAN;
        let mut gl_7816: Arr<f64> = <Arr<f64>>::u();
        let mut h_7817: i64 = 0;
        let mut a_7818: i64 = 0;
        let mut X_7819: [f64; 5] = <[f64; 5]>::u();
        let mut c1_2_10630: Arr<f64> = <Arr<f64>>::u();
        let mut c2_2_10631: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10632: i64 = 0;
        let mut y_3_10633: i64 = 0;
        let mut y_4_10634: i64 = 0;
        let mut x_3_10636: f64 = f64::NAN;
        let mut h_2_10637: i64 = 0;
        let mut h_4_10639: i64 = 0;
        let mut a_3_10641: f64 = f64::NAN;
        wl_7808 = (58 - i64f(m::round((self.g_P_7157.d[17].get() * 0.55))));
        c1_7812 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![232.0, 200.0, 176.0])), [0.95, 0.9, 0.85], f64::NAN);
        c2_7813 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![148.0, 112.0, 124.0])), [0.85, 0.25, 0.3], f64::NAN);
        cs_7814 = self.f_mix_4(&c1_7812, &c2_7813, 0.7);
        t_7815 = k_7806.t_.get();
        gl_7816 = (if (self.g_P_7157.d[1].get() > 0.05) { self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![92.0, 255.0, 236.0]), self.g_P_7157.d[1].get()) } else { self.g_CUR_7159.r().get(11) });
        y_7811 = 49;;
        'l1: while (y_7811 < 54) {
            x_7810 = 90;;
            'l2: while (x_7810 < 127) {
                self.f_wpx_1157((x_7810 as f64), (y_7811 as f64), &Arr::<f64>::of(vec![16.0, 44.0, 84.0]), (0.42 - (((y_7811 - 49) as f64) * 0.07)));
                x_7810 = x_7810 + 1;
            }
            y_7811 = y_7811 + 1;
        }
        X_7819 = [91.0, 98.0, 108.0, 118.0, 125.0];;
        i_7809 = 0;;
        'l3: while (i_7809 < 5) {
            x_3_10636 = vg(&X_7819, i_7809);;
            h_7817 = i64f(m::round((self.f_heave_1143_1(&s_7807, x_3_10636, 57) * 3.0)));;
            a_7818 = (if (i_7809 == 2) { 3 } else { 0 });;
            y_2_10632 = 49;;
            'l4: while (y_2_10632 < ((wl_7808 - h_7817) - a_7818)) {
                self.f_px_20(x_3_10636, (y_2_10632 as f64), &(if (y_2_10632 < 52) { cs_7814.clone() } else { c1_7812.clone() }), f64::NAN);
                self.f_px_20((x_3_10636 + 1.0), (y_2_10632 as f64), &c2_7813, f64::NAN);
                y_2_10632 = y_2_10632 + 1;
            }
            'l5: while (y_2_10632 < ((wl_7808 + 6) - a_7818)) {
                h_2_10637 = i64f(m::round((m::sin((((y_2_10632 as f64) * 1.6) + (t_7815 * 1.6))) * 0.7)));;
                self.f_wpx_1157((x_3_10636 + (h_2_10637 as f64)), (y_2_10632 as f64), &c2_7813, (0.5 * (1.0 - (((y_2_10632 - wl_7808) as f64) / 9.0))));
                self.f_wpx_1157(((x_3_10636 + 1.0) + (h_2_10637 as f64)), (y_2_10632 as f64), &c2_7813, (0.35 * (1.0 - (((y_2_10632 - wl_7808) as f64) / 9.0))));
                y_2_10632 = y_2_10632 + 1;
            }
            y_3_10633 = ((wl_7808 - a_7818) - i64f(m::round((self.f_heave_1143_1(&s_7807, x_3_10636, 57) * 3.0))));;
            self.f_hl_24_0(((x_3_10636 - 1.0) - ((if (m::sin(((t_7815 * 1.4) + (i_7809 as f64))) > 0.0) { 1 } else { 0 }) as f64)), y_3_10633, 4, &gl_7816, 0.75);
            i_7809 = i_7809 + 1;
        }
        c1_2_10630 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![252.0, 224.0, 184.0])), [1.0, 0.95, 0.95], f64::NAN);;
        c2_2_10631 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![196.0, 156.0, 136.0])), [0.9, 0.5, 0.5], f64::NAN);;
        h_4_10639 = (wl_7808 - i64f(m::round((self.f_heave_1143_2(&s_7807, 103, 57) * 3.0))));;
        y_4_10634 = 45;;
        'l6: while (y_4_10634 < (wl_7808 + 4)) {
            a_3_10641 = (if (y_4_10634 < h_4_10639) { 1.0 } else { (0.4 * (1.0 - (((y_4_10634 - h_4_10639) as f64) / 8.0))) });;
            self.f_px_20(101.0, (y_4_10634 as f64), &c1_2_10630, a_3_10641);
            self.f_px_20(105.0, (y_4_10634 as f64), &c2_2_10631, a_3_10641);
            if ((y_4_10634 > 47) && ((i32i(y_4_10634) & i32i(1)) == 0)) {
                self.f_px_20(102.0, (y_4_10634 as f64), &c1_2_10630, a_3_10641);
                self.f_px_20(103.0, (y_4_10634 as f64), &c1_2_10630, a_3_10641);
                self.f_px_20(104.0, (y_4_10634 as f64), &c1_2_10630, a_3_10641);
            }
            y_4_10634 = y_4_10634 + 1;
        }
        self.f_hl_24_3(100, h_4_10639, 7, &gl_7816, 0.45);
    }

    fn f_lamplight_1171(&self, k_7820: &R<S10>, s_7821: &R<S5>) {
        let mut want_7822: bool = false;
        let mut t_7823: f64 = f64::NAN;
        let mut i_7824: i64 = 0;
        let mut x_7825: i64 = 0;
        let mut y_7826: i64 = 0;
        let mut v_7827: f64 = f64::NAN;
        let mut d_7828: f64 = f64::NAN;
        let mut n_7829: f64 = f64::NAN;
        let mut c_7830: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_10643: i64 = 0;
        let mut x_3_10645: f64 = f64::NAN;
        let mut x_4_10646: f64 = f64::NAN;
        let mut i_3_10648: i64 = 0;
        let mut d_3_10650: f64 = f64::NAN;
        let mut d_4_10651: i64 = 0;
        let mut v_3_10653: f64 = f64::NAN;
        want_7822 = (((self.g_P_7157.d[0].get() > 0.35) || (self.g_P_7157.d[5].get() > 0.5)) || (self.g_P_7157.d[16].get() > 0.6));
        t_7823 = k_7820.t_.get();
        if tr(s_7821.d[14].get()) {
            s_7821.d[5].set(((if want_7822 { 1 } else { 0 }) as f64));;
        }
        {  let t0 = self.f_clamp_2_2((s_7821.d[5].get() + ((((if want_7822 { 1 } else { (-1) }) as f64) * k_7820.dt_.get()) * 0.6)), 0.0, 1.0); s_7821.d[5].set(t0); };
        self.g_LO_7219.set((s_7821.d[5].get() * (0.55 + (0.45 * self.g_P_7157.d[0].get()))));;
        if (self.g_LO_7219.get() > 0.02) {
            y_7826 = 31;;
            'l1: while (y_7826 < 58) {
                x_7825 = 86;;
                'l2: while (x_7825 < 128) {
                    'c2: {
                        i_7824 = ((y_7826 * 128) + x_7825);;
                        d_7828 = (((((x_7825 as f64) - self.g_LAMP_7143[0]) * ((x_7825 as f64) - self.g_LAMP_7143[0])) + (((((y_7826 as f64) - self.g_LAMP_7143[1]) - 3.0) * (((y_7826 as f64) - self.g_LAMP_7143[1]) - 3.0)) * 1.4)) / 430.0);;
                        if (d_7828 >= 1.0) {
                            break 'c2;
                        }
                        v_7827 = (((1.0 - d_7828) * (1.0 - d_7828)) * self.g_LO_7219.get());;
                        if ((y_7826 as f64) <= (self.g_HUT_7140.eave_.get() + 1.0)) {
                            v_7827 = (v_7827 * 0.35);;
                        } else {
                            if ((y_7826 < 47) && (m::abs((((x_7825 as f64) + 0.5) - self.g_HUT_7140.x_.get())) > 3.0)) {
                                v_7827 = (v_7827 * 0.62);;
                            } else {
                                if (y_7826 > 48) {
                                    v_7827 = (v_7827 * 0.4);;
                                }
                            }
                        }
                        if (v_7827 < 0.03) {
                            break 'c2;
                        }
                        v_3_10653 = ((i64f(m::ceil((v_7827 * 8.0))) as f64) / 8.0);;
                        self.f_bl3_618((i_7824 * 3), &Arr::<f64>::of(vec![255.0, ((162 + (self.g_G_7135.r().sh_.r().geti(i_7824) * 16)) as f64), 84.0]), (v_3_10653 * (0.4 + (0.42 * self.g_P_7157.d[0].get()))));
                    }
                    x_7825 = x_7825 + 1;
                }
                y_7826 = y_7826 + 1;
            }
        }
        if (self.g_LO_7219.get() > 0.05) {
            y_3_10643 = 52;;
            'l3: while (y_3_10643 < 64) {
                d_3_10650 = (m::sin((((y_3_10643 as f64) * 1.9) + (t_7823 * 1.5))) * 1.6);;
                n_7829 = ((3.0 + (((y_3_10643 - 52) as f64) * 0.25)) + (if ((i32i(y_3_10643) & i32i(1)) != 0) { 1.5 } else { 0.0 }));;
                x_3_10645 = (-n_7829);;
                'l4: while (x_3_10645 <= n_7829) {
                    self.f_wpx_1157(((self.g_LAMP_7143[0] + d_3_10650) + x_3_10645), (y_3_10643 as f64), &Arr::<f64>::of(vec![255.0, 196.0, 104.0]), ((self.g_LO_7219.get() * (if ((i32i(y_3_10643) & i32i(1)) != 0) { 0.62 } else { 0.34 })) * (1.0 - (((y_3_10643 - 52) as f64) / 22.0))));
                    x_3_10645 = x_3_10645 + 1.0;
                }
                y_3_10643 = y_3_10643 + 1;
            }
        }
        c_7830 = self.f_lit_1130_2(&self.f_C_1(&Arr::of(vec![168.0, 120.0, 96.0])), 0.4, f64::NAN);;
        d_4_10651 = i64f(m::round(((self.g_P_7157.d[3].get() * 1.6) * m::sin((t_7823 * 2.4)))));;
        x_4_10646 = (self.g_LAMP_7143[0] + (d_4_10651 as f64));;
        self.f_px_20(self.g_LAMP_7143[0], 34.0, &c_7830, f64::NAN);
        self.f_px_20((self.g_LAMP_7143[0] + (i64f(m::round(((d_4_10651 as f64) * 0.5))) as f64)), 35.0, &c_7830, f64::NAN);
        self.f_px_20(x_4_10646, 36.0, &c_7830, f64::NAN);
        if (self.g_LO_7219.get() > 0.03) {
            self.f_puff_659((x_4_10646 + 0.5), 39.0, 9, &Arr::of(vec![255.0, 200.0, 104.0]), (0.75 * s_7821.d[5].get()));
        }
        i_3_10648 = 0;;
        'l5: while (i_3_10648 < 2) {
            self.f_px_20((x_4_10646 + (i_3_10648 as f64)), 37.0, &c_7830, f64::NAN);
            self.f_px_20((x_4_10646 + (i_3_10648 as f64)), 38.0, &self.f_mix_4(&self.f_mix_4(&c_7830, &Arr::of(vec![232.0, 240.0, 240.0]), 0.5), &(if (i_3_10648 != 0) { Arr::of(vec![255.0, 232.0, 144.0]) } else { Arr::of(vec![255.0, 244.0, 192.0]) }), s_7821.d[5].get()), f64::NAN);
            self.f_px_20((x_4_10646 + (i_3_10648 as f64)), 39.0, &self.f_mix_4(&self.f_mix_4(&c_7830, &Arr::of(vec![192.0, 200.0, 208.0]), 0.3), &(if (i_3_10648 != 0) { Arr::of(vec![255.0, 184.0, 64.0]) } else { Arr::of(vec![255.0, 208.0, 88.0]) }), s_7821.d[5].get()), f64::NAN);
            self.f_px_20((x_4_10646 + (i_3_10648 as f64)), 40.0, &c_7830, f64::NAN);
            i_3_10648 = i_3_10648 + 1;
        }
    }

    fn f_blind_1174(&self, k_7849: &R<S10>, s_7850: &R<S5>) {
        let mut h_7851: i64 = 0;
        let mut y_7852: i64 = 0;
        let mut x_7853: i64 = 0;
        let mut a_7854: Arr<f64> = <Arr<f64>>::u();
        let mut b_7855: Arr<f64> = <Arr<f64>>::u();
        if (self.g_P_7157.d[27].get() < 0.03) {
            return;
        }
        h_7851 = i64f(m::round((12.0 * self.g_P_7157.d[27].get())));
        a_7854 = self.f_lit_1130_1(&self.g_MT_7128.at(4).d_.r().get(2), [0.7, 0.4, 0.3], f64::NAN);
        b_7855 = self.f_lit_1130_1(&self.g_MT_7128.at(4).d_.r().get(0), [0.7, 0.25, 0.25], f64::NAN);
        y_7852 = 0;;
        'l1: while (y_7852 < h_7851) {
            x_7853 = 97;;
            'l2: while (x_7853 < 103) {
                self.f_px_20(((x_7853 + (if (y_7852 > 5) { i64f(m::round((m::sin(((k_7849.t_.get() * 3.0) + ((y_7852 as f64) * 0.4))) * 0.5))) } else { 0 })) as f64), ((34 + y_7852) as f64), &(if ((i32i((x_7853 + (i32i(y_7852) >> (1 & 31)))) & i32i(1)) != 0) { a_7854.clone() } else { b_7855.clone() }), f64::NAN);
                x_7853 = x_7853 + 1;
            }
            y_7852 = y_7852 + 1;
        }
    }

    fn f_ringe_1166(&self, x_7749: i64, y_7750: i64, rx_7751: f64, ry_7752: i64, c_7753: &Arr<f64>, a_7754: f64) {
        let mut j_7755: i64 = 0;
        let mut n_7756: i64 = 0;
        j_7755 = (-(i64f(m::round(rx_7751))));;
        'l1: while ((j_7755 as f64) <= rx_7751) {
            n_7756 = i64f(m::round(((ry_7752 as f64) * m::sqrt(m::max(0.0, (1.0 - ((((j_7755 * j_7755) as f64) / rx_7751) / rx_7751)))))));;
            self.f_wpx_1157(((x_7749 + j_7755) as f64), ((y_7750 - n_7756) as f64), &c_7753, (a_7754 * 0.8));
            if (n_7756 != 0) {
                self.f_wpx_1157(((x_7749 + j_7755) as f64), ((y_7750 + n_7756) as f64), &c_7753, a_7754);
            }
            j_7755 = j_7755 + 1;
        }
    }

    fn f_splash_1165(&self, x_7739: i64, y_7740: i64, u_7741: f64, h_7742: i64, n_7743: i64) {
        let mut j_7744: i64 = 0;
        let mut hh_7745: f64 = f64::NAN;
        let mut i_7746: i64 = 0;
        let mut c_7747: Arr<f64> = <Arr<f64>>::u();
        let mut v_7748: i64 = 0;
        let mut j_3_10602: f64 = f64::NAN;
        let mut hh_3_10604: i64 = 0;
        let mut i_3_10606: f64 = f64::NAN;
        c_7747 = (if (self.g_P_7157.d[1].get() > 0.05) { self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![92.0, 255.0, 236.0]), self.g_P_7157.d[1].get()) } else { self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_HWT_7160.r().get(0))) });
        if (u_7741 < 0.0) {
            return;
        }
        if (u_7741 < 0.8) {
            j_7744 = (-4);;
            'l1: while (j_7744 <= 4) {
                hh_7745 = ((((h_7742 as f64) * m::sin(((u_7741 / 0.8) * 3.141592653589793))) * (1.0 - ((j_7744.abs() as f64) / 5.5))) * (0.4 + (0.8 * self.f_hsh_615_1((((j_7744 as f64) * 3.7) + (n_7743 as f64))))));;
                i_7746 = 0;;
                'l2: while ((i_7746 as f64) < hh_7745) {
                    self.f_px_20(((x_7739 as f64) + ((j_7744 as f64) * (0.7 + u_7741))), ((y_7740 - i_7746) as f64), &c_7747, 0.95);
                    i_7746 = i_7746 + 1;
                }
                j_7744 = j_7744 + 1;
            }
        }
        v_7748 = 0;;
        'l3: while (v_7748 < 3) {
            i_3_10606 = (u_7741 - ((v_7748 as f64) * 0.5));;
            if ((i_3_10606 > 0.0) && (i_3_10606 < 2.6)) {
                j_3_10602 = (2.0 + (i_3_10606 * 6.0));;
                hh_3_10604 = 1.max(i64f(m::round((i_3_10606 * 1.7))));;
                self.f_ringe_1166(x_7739, (y_7740 + 1), j_3_10602, hh_3_10604, &c_7747, (0.7 * (1.0 - (i_3_10606 / 2.6))));
            }
            v_7748 = v_7748 + 1;
        }
    }

    fn f_slide_1173(&self, k_7841: &R<S10>, s_7842: &R<S5>) {
        let mut u_7843: f64 = f64::NAN;
        let mut i_7844: i64 = 0;
        let mut y_7845: f64 = f64::NAN;
        let mut c_7846: Arr<f64> = <Arr<f64>>::u();
        let mut d_7847: Arr<f64> = <Arr<f64>>::u();
        let mut Y_7848: f64 = f64::NAN;
        u_7843 = s_7842.d[23].get();
        if ((u_7843 < 0.55) || (u_7843 > 4.6)) {
            return;
        }
        u_7843 = (u_7843 - 0.55);;
        c_7846 = self.f_lit_1130_1(&(if (self.g_P_7157.d[8].get() > 0.4) { self.g_MT_7128.at(8).d_.r().get(4) } else { self.g_MT_7128.at(9).d_.r().get(4) }), [0.95, 0.6, 0.85], f64::NAN);;
        d_7847 = self.f_lit_1130_1(&(if (self.g_P_7157.d[8].get() > 0.4) { self.g_MT_7128.at(8).d_.r().get(2) } else { self.g_MT_7128.at(9).d_.r().get(1) }), [0.9, 0.4, 0.6], f64::NAN);;
        if (m::max(self.g_P_7157.d[8].get(), self.g_P_7157.d[9].get()) > 0.3) {
            y_7845 = (35.0 + ((34.0 * u_7843) * u_7843));;
            i_7844 = 0;;
            'l1: while (i_7844 < 9) {
                Y_7848 = ((y_7845 + (self.f_hsh_615_1(((i_7844 as f64) * 3.3)) * 2.6)) - ((if (i_7844 > 6) { 2 } else { 0 }) as f64));
                if (Y_7848 < 56.0) {
                    self.f_px_20(((92 + i_7844) as f64), Y_7848, &c_7846, f64::NAN);
                    self.f_px_20(((92 + i_7844) as f64), (Y_7848 + 1.0), &c_7846, f64::NAN);
                    if (self.f_hsh_615_1(((i_7844 as f64) * 1.9)) > 0.3) {
                        self.f_px_20(((92 + i_7844) as f64), (Y_7848 + 2.0), &d_7847, f64::NAN);
                    }
                    if (self.f_hsh_615_1(((i_7844 as f64) * 7.1)) > 0.7) {
                        self.f_px_20(((92 + i_7844) as f64), (Y_7848 - 2.0), &c_7846, f64::NAN);
                    }
                }
                i_7844 = i_7844 + 1;
            }
        }
        self.f_splash_1165(96, 57, (u_7843 - 0.78), 9, 7);
    }

    fn f_hl_24_4(&self, x_388: f64, y_389: f64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20((x_388 + (i_393 as f64)), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_coconut_1167(&self, k_7757: &R<S10>, s_7758: &R<S5>) {
        let mut u_7759: f64 = f64::NAN;
        let mut x_7760: f64 = f64::NAN;
        let mut y_7761: f64 = f64::NAN;
        let mut c_7762: Arr<f64> = <Arr<f64>>::u();
        let mut d_7763: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10608: i64 = 0;
        u_7759 = s_7758.d[19].get();
        if (u_7759 < 0.0) {
            return;
        }
        c_7762 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![216.0, 164.0, 92.0])), [0.95, 0.75, 0.7], f64::NAN);;
        d_7763 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![128.0, 88.0, 104.0])), [0.8, 0.4, 0.4], f64::NAN);;
        if (u_7759 < 0.55) {
            x_7760 = ((self.g_CROWN_7145[0] + 1.0) + (u_7759 * 3.0));;
            y_7761 = (34.0 + ((46.0 * u_7759) * u_7759));;
        } else {
            self.f_splash_1165(37, 48, (u_7759 - 0.55), 8, 1);
            if (u_7759 < 1.0) {
                return;
            }
            x_7760 = (37.0 + ((u_7759 - 1.0) * 1.3));;
            y_7761 = (((48.0 + ((u_7759 - 1.0) * 1.15)) - (self.f_heave_1143_1(&s_7758, x_7760, { let t0 = y_2_10608; if (t0 != 0) { t0 } else { 50 } }) * 2.0)) + (0.6 * m::sin((u_7759 * 2.3))));;
            self.f_hl_24_4((x_7760 - 1.0), (y_7761 + 2.0), 4, &self.g_CUR_7159.r().get(11), 0.6);
        }
        self.f_px_20(x_7760, y_7761, &c_7762, f64::NAN);
        self.f_px_20((x_7760 + 1.0), y_7761, &c_7762, f64::NAN);
        self.f_px_20(x_7760, (y_7761 + 1.0), &c_7762, f64::NAN);
        self.f_px_20((x_7760 + 1.0), (y_7761 + 1.0), &d_7763, f64::NAN);
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_canoe_1169(&self, k_7774: &R<S10>, s_7775: &R<S5>) {
        let mut t_7776: f64 = f64::NAN;
        let mut rough_7777: f64 = f64::NAN;
        let mut hv_7778: f64 = f64::NAN;
        let mut hv2_7779: f64 = f64::NAN;
        let mut tug_7780: f64 = f64::NAN;
        let mut x_7781: i64 = 0;
        let mut full_7782: f64 = f64::NAN;
        let mut y_7783: i64 = 0;
        let mut tilt_7784: f64 = f64::NAN;
        let mut i_7785: i64 = 0;
        let mut j_7786: i64 = 0;
        let mut v_7788: f64 = f64::NAN;
        let mut yo_7789: i64 = 0;
        let mut top_7790: i64 = 0;
        let mut bot_7791: i64 = 0;
        let mut sl_7792: f64 = f64::NAN;
        let mut X_7793: i64 = 0;
        let mut Y_7794: i64 = 0;
        let mut W1__7796: Arr<f64> = <Arr<f64>>::u();
        let mut R1_7797: Arr<f64> = <Arr<f64>>::u();
        let mut R2_7798: Arr<f64> = <Arr<f64>>::u();
        let mut D_7799: Arr<f64> = <Arr<f64>>::u();
        let mut N_7800: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7801: Arr<f64> = <Arr<f64>>::u();
        let mut wk__7802: Arr<f64> = <Arr<f64>>::u();
        let mut sc_7803: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7804: Arr<f64> = <Arr<f64>>::u();
        let mut fz_7805: f64 = f64::NAN;
        let mut v_2_10611: f64 = f64::NAN;
        let mut v_3_10612: f64 = f64::NAN;
        let mut v_4_10613: i64 = 0;
        let mut v_5_10614: i64 = 0;
        let mut j_3_10616: i64 = 0;
        let mut i_3_10618: i64 = 0;
        let mut i_4_10619: i64 = 0;
        let mut i_5_10620: i64 = 0;
        let mut i_6_10621: i64 = 0;
        let mut i_7_10622: i64 = 0;
        let mut i_8_10623: i64 = 0;
        let mut i_9_10624: i64 = 0;
        let mut yo_3_10626: i64 = 0;
        let mut yo_4_10627: i64 = 0;
        t_7776 = k_7774.t_.get();
        rough_7777 = ((self.g_P_7157.d[4].get() * 0.5) + self.g_P_7157.d[5].get());
        hv_7778 = self.f_heave_1143_2(&s_7775, 68, 51);
        hv2_7779 = self.f_heave_1143_2(&s_7775, 76, 51);
        tug_7780 = ((m::sin((t_7776 * (0.42 + (0.3 * self.g_P_7157.d[3].get())))) * (1.6 + (0.8 * self.g_P_7157.d[3].get()))) - (self.g_P_7157.d[3].get() * (-1.2)));
        x_7781 = i64f(m::round((66.0 + tug_7780)));
        full_7782 = (self.g_P_7157.d[16].get() * 0.9);
        y_7783 = i64f(m::round(((((51.0 - (self.g_P_7157.d[17].get() * 0.3)) - (hv_7778 * 3.2)) + (m::sin((t_7776 * 1.15)) * (0.5 + (rough_7777 * 0.8)))) + (full_7782 * 1.2))));
        tilt_7784 = self.f_clamp_2_0((((hv_7778 - hv2_7779) * 5.0) + (m::sin(((t_7776 * 0.9) + 1.0)) * (0.35 + (rough_7777 * 0.9)))), (-2), 2);
        W1__7796 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![255.0, 232.0, 176.0])), [1.0, 0.9, 0.85], f64::NAN);
        R1_7797 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![255.0, 100.0, 68.0])), [0.95, 0.75, 0.7], 1.2);
        R2_7798 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![200.0, 60.0, 76.0])), [0.85, 0.35, 0.4], 1.2);
        D_7799 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![124.0, 68.0, 88.0])), [0.8, 0.25, 0.3], f64::NAN);
        N_7800 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![255.0, 250.0, 240.0])), [1.0, 0.9, 0.9], f64::NAN);
        wd_7801 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![240.0, 208.0, 160.0])), [0.95, 0.85, 0.8], f64::NAN);
        wk__7802 = self.f_lit_1130_1(&self.f_C_1(&Arr::of(vec![184.0, 140.0, 124.0])), [0.85, 0.35, 0.4], f64::NAN);
        sc_7803 = self.f_lit_1130_1(&self.g_MT_7128.at(8).d_.r().get(4), [0.95, 0.5, 0.8], f64::NAN);
        gl_7804 = (if (self.g_P_7157.d[1].get() > 0.05) { self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![92.0, 255.0, 236.0]), self.g_P_7157.d[1].get()) } else { self.g_CUR_7159.r().get(11) });
        fz_7805 = (self.g_P_7157.d[11].get() * 0.15);
        if (fz_7805 > 0.01) {
            W1__7796 = self.f_mix_4(&W1__7796, &self.g_CUR_7159.r().get(5), fz_7805);;
            R1_7797 = self.f_mix_4(&R1_7797, &self.g_CUR_7159.r().get(5), fz_7805);;
            R2_7798 = self.f_mix_4(&R2_7798, &self.g_CUR_7159.r().get(5), fz_7805);;
        }
        v_7788 = (((self.g_P_7157.d[15].get() * (1.0 - (self.g_P_7157.d[10].get() * 0.8))) * (1.0 - (self.g_P_7157.d[0].get() * 0.55))) * 0.55);;
        if (v_7788 > 0.03) {
            j_7786 = 0;;
            'l1: while (j_7786 < 3) {
                i_7785 = ((-11) + j_7786);;
                'l2: while (i_7785 < (12 - j_7786)) {
                    self.f_wpx_1157(((((x_7781 + 5) + i_7785) + (if (j_7786 == 1) { 0 } else { 0 })) as f64), ((59 + j_7786) as f64), &Arr::<f64>::of(vec![8.0, 60.0, 112.0]), v_7788);
                    i_7785 = i_7785 + 1;
                }
                j_7786 = j_7786 + 1;
            }
            i_3_10618 = (-6);;
            'l3: while (i_3_10618 < 8) {
                self.f_wpx_1157((((x_7781 + 6) + i_3_10618) as f64), 63.0, &Arr::<f64>::of(vec![8.0, 60.0, 112.0]), (v_7788 * 0.7));
                i_3_10618 = i_3_10618 + 1;
            }
        }
        v_2_10611 = (0.18 + (0.5 * self.g_P_7157.d[20].get()));;
        i_4_10619 = (-11);;
        'l4: while (i_4_10619 < 12) {
            self.f_wpx_1157(((x_7781 + i_4_10619) as f64), ((y_7783 + 2) as f64), &R2_7798, v_2_10611);
            if (i_4_10619.abs() < 10) {
                self.f_wpx_1157((((x_7781 + i_4_10619) + (i32i(y_7783) & i32i(1))) as f64), ((y_7783 + 3) as f64), &R1_7797, (v_2_10611 * 0.7));
            }
            i_4_10619 = i_4_10619 + 1;
        }
        sl_7792 = (2.2 - (tug_7780 * 0.9));;
        X_7793 = (x_7781 + 13);;
        Y_7794 = ((y_7783 - 3) + i64f(m::round(tilt_7784)));;
        i_5_10620 = 0;;
        'l5: while (i_5_10620 <= 12) {
            v_3_10612 = ((i_5_10620 as f64) / 12.0);;
            self.f_px_20(((X_7793 as f64) + (((91 - X_7793) as f64) * v_3_10612)), (((Y_7794 as f64) + (((51 - Y_7794) as f64) * v_3_10612)) + (m::sin((v_3_10612 * 3.141592653589793)) * self.f_clamp_2_4(sl_7792, 0.2, 4))), &wd_7801, f64::NAN);
            i_5_10620 = i_5_10620 + 1;
        }
        i_6_10621 = (-13);;
        'l6: while (i_6_10621 < 14) {
            j_3_10616 = i_6_10621.abs();;
            yo_7789 = (y_7783 + i64f(m::round(((tilt_7784 * (i_6_10621 as f64)) / 13.0))));;
            top_7790 = ((-2) - (if (j_3_10616 > 9) { i64f(m::round((((j_3_10616 - 9) as f64) * 0.7))) } else { 0 }));;
            bot_7791 = (1 - (if (j_3_10616 > 8) { i64f(m::round((((j_3_10616 - 8) as f64) * 0.75))) } else { 0 }));;
            v_4_10613 = top_7790;;
            'l7: while (v_4_10613 <= bot_7791) {
                self.f_px_20(((x_7781 + i_6_10621) as f64), ((yo_7789 + v_4_10613) as f64), &(if (j_3_10616 > 11) { N_7800.clone() } else { (if (v_4_10613 == top_7790) { W1__7796.clone() } else { (if (v_4_10613 == bot_7791) { R2_7798.clone() } else { R1_7797.clone() }) }) }), f64::NAN);
                v_4_10613 = v_4_10613 + 1;
            }
            if (j_3_10616 < 9) {
                self.f_px_20(((x_7781 + i_6_10621) as f64), ((yo_7789 - 3) as f64), &(if (full_7782 > 0.3) { gl_7804.clone() } else { D_7799.clone() }), 0.95);
            }
            if ((j_3_10616 < 9) && ((i_6_10621 == (-4)) || (i_6_10621 == 4))) {
                self.f_px_20(((x_7781 + i_6_10621) as f64), ((yo_7789 - 3) as f64), &wd_7801, f64::NAN);
            }
            if ((((self.g_P_7157.d[8].get() > 0.4) || ((self.g_P_7157.d[9].get() > 0.5) && ((i32i(i_6_10621) & i32i(3)) != 0))) || ((self.g_P_7157.d[22].get() > 0.5) && ((i_6_10621 % 3) == 0))) && (j_3_10616 < 10)) {
                self.f_px_20(((x_7781 + i_6_10621) as f64), (((yo_7789 - 3) - (if ((self.g_P_7157.d[8].get() > 0.7) && (j_3_10616 < 7)) { 1 } else { 0 })) as f64), &sc_7803, f64::NAN);
            }
            if ((self.g_P_7157.d[4].get() > 0.5) && ((i_6_10621 % 5) == 0)) {
                self.f_px_20(((x_7781 + i_6_10621) as f64), (((yo_7789 + bot_7791) + 1) as f64), &gl_7804, 0.8);
            }
            i_6_10621 = i_6_10621 + 1;
        }
        v_5_10614 = (-1);;
        'l8: while (v_5_10614 < 2) {
            i_7_10622 = (v_5_10614 * 6);;
            yo_3_10626 = (y_7783 + i64f(m::round(((tilt_7784 * (i_7_10622 as f64)) / 13.0))));;
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 - 3) as f64), &wd_7801, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 - 2) as f64), &wd_7801, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 - 1) as f64), &wd_7801, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), (yo_3_10626 as f64), &wd_7801, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 + 1) as f64), &wk__7802, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 + 2) as f64), &wd_7801, f64::NAN);
            self.f_px_20(((x_7781 + i_7_10622) as f64), ((yo_3_10626 + 3) as f64), &wk__7802, f64::NAN);
            v_5_10614 = (v_5_10614 + 2);;
        }
        yo_4_10627 = (y_7783 + 4);;
        i_8_10623 = (-9);;
        'l9: while (i_8_10623 < 11) {
            self.f_px_20(((x_7781 + i_8_10623) as f64), ((yo_4_10627 + i64f(m::round(((tilt_7784 * (i_8_10623 as f64)) / 16.0)))) as f64), &(if ((i_8_10623 < (-7)) || (i_8_10623 > 8)) { N_7800.clone() } else { wd_7801.clone() }), f64::NAN);
            if ((i_8_10623 > (-8)) && (i_8_10623 < 9)) {
                self.f_px_20(((x_7781 + i_8_10623) as f64), (((yo_4_10627 + 1) + i64f(m::round(((tilt_7784 * (i_8_10623 as f64)) / 16.0)))) as f64), &wk__7802, f64::NAN);
            }
            i_8_10623 = i_8_10623 + 1;
        }
        i_9_10624 = (-9);;
        'l10: while (i_9_10624 < 11) {
            if (self.f_m1_619_1(((i_9_10624 * 3) + i64f(m::floor((t_7776 * 3.0)))), 7) < 3.0) {
                self.f_wpx_1157(((x_7781 + i_9_10624) as f64), ((yo_4_10627 + 2) as f64), &gl_7804, 0.6);
            }
            i_9_10624 = (i_9_10624 + 1);;
        }
        self.f_hl_24_3(((x_7781 - 11) - (i32i(i64f(m::floor((t_7776 * 2.0)))) & i32i(1))), (y_7783 + 2), 3, &gl_7804, 0.7);
        self.f_hl_24_3(((x_7781 + 9) + (i32i(i64f(m::floor((t_7776 * 2.0)))) & i32i(1))), (y_7783 + 2), 3, &gl_7804, 0.7);
    }

    fn f_frond_1168(&self, k_7764: &R<S10>, s_7765: &R<S5>) {
        let mut u_7766: f64 = f64::NAN;
        let mut x_7767: f64 = f64::NAN;
        let mut y_7768: f64 = f64::NAN;
        let mut an_7769: f64 = f64::NAN;
        let mut i_7770: i64 = 0;
        let mut c_7771: Arr<f64> = <Arr<f64>>::u();
        let mut d_7772: Arr<f64> = <Arr<f64>>::u();
        let mut pt_7773: u16 = <u16>::u();
        let mut i_2_10609: i64 = 0;
        u_7766 = s_7765.d[24].get();
        if (u_7766 < 0.0) {
            return;
        }
        if (u_7766 < 1.8) {
            x_7767 = (42.0 + (21.0 * u_7766));;
            y_7768 = ((30.0 + (7.0 * u_7766)) + (2.2 * m::sin((u_7766 * 5.0))));;
            an_7769 = (u_7766 * 4.0);;
        } else {
            x_7767 = (80.0 + ((u_7766 - 1.8) * 8.0));;
            y_7768 = ((43.0 + ((u_7766 - 1.8) * 0.5)) - (self.f_heave_1143_1(&s_7765, x_7767, 43) * 2.0));;
            an_7769 = (0.1 * m::sin((u_7766 * 2.0)));;
        }
        c_7771 = self.f_lit_1130_1(&self.g_MT_7128.at(3).d_.r().get(3), [0.9, 0.7, 0.7], f64::NAN);;
        d_7772 = self.f_lit_1130_1(&self.g_MT_7128.at(3).d_.r().get(1), [0.85, 0.3, 0.3], f64::NAN);;
        i_7770 = (-4);;
        'l1: while (i_7770 <= 4) {
            pt_7773 = (if (u_7766 > 1.8) { 1157 } else { 20 });
            self.call0(pt_7773, (x_7767 + ((i_7770 as f64) * m::cos(an_7769))), (y_7768 + (((i_7770 as f64) * m::sin(an_7769)) * 0.8)), &c_7771.clone(), 1.0);
            if ((i32i(i_7770) & i32i(1)) != 0) {
                self.call0(pt_7773, ((x_7767 + ((i_7770 as f64) * m::cos(an_7769))) + (m::sin(an_7769) * 1.2)), ((y_7768 + (((i_7770 as f64) * m::sin(an_7769)) * 0.8)) + 1.0), &d_7772.clone(), 1.0);
            }
            i_7770 = i_7770 + 1;
        }
        if (u_7766 > 1.8) {
            i_2_10609 = (-5);;
            'l2: while (i_2_10609 < 6) {
                self.f_wpx_1157((x_7767 + (i_2_10609 as f64)), (y_7768 + 2.0), &self.g_CUR_7159.r().get(11), 0.4);
                i_2_10609 = i_2_10609 + 1;
            }
        }
    }

    fn f_gust_1106(&self, k_7233: &R<S10>, x_7234: i64) -> f64 {
        let mut p_7235: f64 = f64::NAN;
        p_7235 = self.f_m1_619_0((k_7233.s_.r().d[2].get() - ((x_7234 as f64) / 220.0)), 1);
        return (self.f_smooth01_150_3(p_7235, 0, 0.22) * (1.0 - self.f_smooth01_150_2(p_7235, 0.42, 0.85)));
    }

    fn f_mk_1162(&self, c_7731: &Arr<f64>, L_7732: [f64; 3], bo_7733: f64, air_7717: &Arr<f64>, fz_7715: f64) -> Arr<f64> {
        return self.f_mix_4(&self.f_lit_1130_1(&c_7731, L_7732, bo_7733), &air_7717, fz_7715);
    }

    fn f_p_1163(&self, x_7734: f64, y_7735: f64, c_7736: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7737: i64 = 0;
        let mut x_2_10599: i64 = 0;
        let mut y_2_10600: i64 = 0;
        x_2_10599 = i64f(m::round(x_7734));;
        y_2_10600 = i64f(m::round(y_7735));;
        if ((((x_2_10599 < 0) || (y_2_10600 < 0)) || (x_2_10599 >= 128)) || (y_2_10600 >= 64)) {
            return;
        }
        i_7737 = (((y_2_10600 * 128) + x_2_10599) * 3);
        l_g_fb_5.set(i_7737, c_7736.get(0));;
        l_g_fb_5.set((i_7737 + 1), c_7736.get(1));;
        l_g_fb_5.set((i_7737 + 2), c_7736.get(2));;
    }

    fn f_palm_1161(&self, k_7694: &R<S10>, s_7695: &R<S5>) {
        let mut g_7696: f64 = f64::NAN;
        let mut b_7697: f64 = f64::NAN;
        let mut t_7698: f64 = f64::NAN;
        let mut sway_7699: f64 = f64::NAN;
        let mut tx_7700: f64 = f64::NAN;
        let mut ty_7701: f64 = f64::NAN;
        let mut bx_7702: i64 = 0;
        let mut by_7703: i64 = 0;
        let mut qx_7704: i64 = 0;
        let mut qy_7705: i64 = 0;
        let mut i_7706: i64 = 0;
        let mut j_7707: i64 = 0;
        let mut u_7708: f64 = f64::NAN;
        let mut x_7709: f64 = f64::NAN;
        let mut y_7710: f64 = f64::NAN;
        let mut c_7711: Arr<f64> = <Arr<f64>>::u();
        let mut q_7712: i64 = 0;
        let mut lf_7713: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut tr_7714: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fz_7715: f64 = f64::NAN;
        let mut r_7716: i64 = 0;
        let mut air_7717: Arr<f64> = <Arr<f64>>::u();
        let mut dr_7720: f64 = f64::NAN;
        let mut an_7721: f64 = f64::NAN;
        let mut up_7722: f64 = f64::NAN;
        let mut dx_7723: f64 = f64::NAN;
        let mut kk_7724: f64 = f64::NAN;
        let mut rl_7725: f64 = f64::NAN;
        let mut ph_7726: i64 = 0;
        let mut flu_7727: f64 = f64::NAN;
        let mut ll_7728: i64 = 0;
        let mut tn_7729: i64 = 0;
        let mut sw_7730: i64 = 0;
        let mut i_2_10570: i64 = 0;
        let mut i_3_10571: i64 = 0;
        let mut c_3_10573: i64 = 0;
        let mut c_4_10574: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_10576: i64 = 0;
        let mut j_4_10577: i64 = 0;
        let mut u_3_10579: f64 = f64::NAN;
        let mut x_3_10581: f64 = f64::NAN;
        let mut y_3_10583: f64 = f64::NAN;
        let mut q_3_10585: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_10586: Arr<f64> = <Arr<f64>>::u();
        let mut up_2_10588: f64 = f64::NAN;
        let mut ph_2_10593: f64 = f64::NAN;
        g_7696 = self.f_gust_1106(&k_7694, 40);
        b_7697 = (self.g_P_7157.d[3].get() * (0.35 + (0.65 * g_7696)));
        t_7698 = k_7694.t_.get();
        sway_7699 = (m::sin((t_7698 * (0.7 + (self.g_P_7157.d[3].get() * 0.9)))) * (0.6 + (self.g_P_7157.d[3].get() * 0.7)));
        tx_7700 = ((self.g_CROWN_7145[0] + sway_7699) + (b_7697 * 5.0));
        ty_7701 = ((((self.g_CROWN_7145[1] + (b_7697 * 1.6)) + (sway_7699 * 0.3)) + (1.2 * (self.g_P_7157.d[8].get() + (self.g_P_7157.d[9].get() * 0.6)))) + (self.g_P_7157.d[16].get() * 0.7));
        bx_7702 = 3;
        by_7703 = 55;
        qx_7704 = 23;
        qy_7705 = 52;
        lf_7713 = Arr::<Arr<f64>>::of(vec![]);
        fz_7715 = ((self.g_P_7157.d[11].get() * 0.22) + (self.g_P_7157.d[26].get() * 0.12));
        r_7716 = 19;
        air_7717 = self.g_CUR_7159.r().get(5);
        i_7706 = 0;;
        'l1: while (i_7706 < 5) {
            c_7711 = self.g_MT_7128.at(3).d_.r().at(i_7706).slice(f64::NAN, f64::NAN);;
            j_7707 = 0;;
            'l2: while (j_7707 < 3) {
                { let t0 = j_7707; let t1 = c_7711.get(t0); let t2 = (t1 + ((vg(&self.g_MT_7128.at(3).l_.r().at(i_7706), j_7707) - c_7711.get(j_7707)) * self.g_P_7157.d[14].get())); c_7711.set(t0, t2);  };
                j_7707 = j_7707 + 1;
            }
            let _ = lf_7713.clone().push(self.f_mk_1162(&c_7711, [0.92, (if (i_7706 > 2) { 0.8 } else { (0.1 + ((i_7706 as f64) * 0.12)) }), (if (i_7706 > 2) { 0.85 } else { (0.16 + ((i_7706 as f64) * 0.1)) })], f64::NAN, &air_7717, fz_7715));
            i_7706 = i_7706 + 1;
        }
        let _ = lf_7713.clone().push(self.f_mk_1162(&self.g_MT_7128.at(8).d_.r().get(4), [0.95, 0.5, 0.8], f64::NAN, &air_7717, fz_7715));
        let _ = lf_7713.clone().push(self.f_mk_1162(&self.g_MT_7128.at(9).d_.r().get(3), [0.9, 0.3, 0.5], f64::NAN, &air_7717, fz_7715));
        tr_7714 = Arr::<Arr<f64>>::of(vec![self.f_mk_1162(&self.g_MT_7128.at(5).d_.r().get(4), [0.95, 0.95, 0.8], f64::NAN, &air_7717, fz_7715), self.f_mk_1162(&self.g_MT_7128.at(5).d_.r().get(2), [0.88, 0.4, 0.4], f64::NAN, &air_7717, fz_7715), self.f_mk_1162(&self.g_MT_7128.at(5).d_.r().get(0), [0.85, 0.12, 0.15], f64::NAN, &air_7717, fz_7715)]);;
        i_2_10570 = 0;;
        'l3: while (i_2_10570 <= 90) {
            u_7708 = ((i_2_10570 as f64) / 90.0);;
            x_7709 = (((((1.0 - u_7708) * (1.0 - u_7708)) * (bx_7702 as f64)) + (((2.0 * u_7708) * (1.0 - u_7708)) * (qx_7704 as f64))) + ((u_7708 * u_7708) * tx_7700));;
            y_7710 = (((((1.0 - u_7708) * (1.0 - u_7708)) * (by_7703 as f64)) + (((2.0 * u_7708) * (1.0 - u_7708)) * (qy_7705 as f64))) + ((u_7708 * u_7708) * ty_7701));;
            j_3_10576 = (i32i(i64f(m::floor(((i_2_10570 as f64) / 5.0)))) & i32i(1));;
            q_7712 = (if (u_7708 < 0.12) { 4 } else { (if (u_7708 < 0.6) { 3 } else { 2 }) });;
            self.f_p_1163(x_7709, (y_7710 - 1.0), &(if ((self.g_P_7157.d[8].get() > 0.5) && ((i_2_10570 % 7) < 4)) { lf_7713.get(5) } else { tr_7714.get(0) }));
            self.f_p_1163(x_7709, y_7710, &(if (j_3_10576 != 0) { tr_7714.get(1) } else { tr_7714.get(0) }));
            if (q_7712 > 2) {
                self.f_p_1163(x_7709, (y_7710 + 1.0), &tr_7714.get((if (j_3_10576 != 0) { 2 } else { 1 })));
            }
            if (q_7712 > 3) {
                self.f_p_1163(x_7709, (y_7710 + 2.0), &tr_7714.get(2));
            }
            if (u_7708 > 0.6) {
                self.f_p_1163((x_7709 + 1.0), y_7710, &tr_7714.get((if (j_3_10576 != 0) { 2 } else { 1 })));
            }
            i_2_10570 = i_2_10570 + 1;
        }
        dr_7720 = (0.8 + (0.2 * ((self.g_P_7157.d[16].get() + (self.g_P_7157.d[8].get() * 0.8)) + (self.g_P_7157.d[9].get() * 0.8))));
        i_3_10571 = 0;;
        'l4: while (i_3_10571 < self.g_FRO_7211.len()) {
            q_3_10585 = self.g_FRO_7211.get(i_3_10571);;
            an_7721 = (q_3_10585[0] + (0.05 * m::sin(((t_7698 * 0.9) + ((i_3_10571 as f64) * 1.7)))));
            up_7722 = (-m::sin(an_7721));
            dx_7723 = m::cos(an_7721);
            kk_7724 = (self.f_clamp_2_0(b_7697, 0, 1) * (0.72 + (0.28 * m::sin(((t_7698 * 4.6) + ((i_3_10571 as f64) * 1.7))))));
            rl_7725 = ((r_7716 as f64) * q_3_10585[1]);
            ph_7726 = 0;
            flu_7727 = (0.6 + (self.g_P_7157.d[3].get() * 1.2));
            dx_7723 = (dx_7723 + (((1.1 - dx_7723) * kk_7724) * 0.8));;
            up_2_10588 = ((up_7722 * (1.0 - (kk_7724 * 0.5))) + (if (dx_7723 < 0.4) { 0.0 } else { ((kk_7724 * 0.2) * m::sin(((t_7698 * 5.0) + ((i_3_10571 * 2) as f64)))) }));;
            if (m::abs(dx_7723) < 0.3) {
                dx_7723 = (if (dx_7723 < 0.0) { (-0.3) } else { 0.3 });;
            }
            j_4_10577 = 0;;
            'l5: while (j_4_10577 <= 36) {
                u_3_10579 = ((j_4_10577 as f64) / 36.0);;
                x_3_10581 = (tx_7700 + ((dx_7723 * rl_7725) * u_3_10579));;
                y_3_10583 = (((ty_7701 - (((up_2_10588 * rl_7725) * u_3_10579) * 0.92)) + (((((u_3_10579 * u_3_10579) * (r_7716 as f64)) * dr_7720) * (if tr(q_3_10585[2]) { 0.78 } else { 0.6 })) * (1.0 - (kk_7724 * 0.55)))) + (((m::sin((((t_7698 * 2.2) - (u_3_10579 * 3.0)) + (i_3_10571 as f64))) * u_3_10579) * flu_7727) * 0.6));;
                ll_7728 = i64f(m::round(((3.6 * m::sin((3.141592653589793 * m::pow(((u_3_10579 * 0.94) + 0.03), 0.8)))) * (if ((j_4_10577 % 4) == 0) { 0.3 } else { 1.0 }))));
                tn_7729 = (if tr(q_3_10585[2]) { 3 } else { 1 });
                sw_7730 = (if ((self.g_P_7157.d[8].get() * 0.75) > self.f_hsh_615_1((((i_3_10571 * 7) as f64) + ((j_4_10577 as f64) * 1.3)))) { 5 } else { (if (((self.g_P_7157.d[9].get() * 0.55) + (self.g_P_7157.d[22].get() * 0.2)) > self.f_hsh_615_1((((i_3_10571 * 7) as f64) + ((j_4_10577 as f64) * 1.3)))) { 6 } else { (-1) }) });
                ph_2_10593 = ((kk_7724 * 1.2) + (if (dx_7723 > 0.0) { 0.25 } else { (-0.25) }));;
                c_3_10573 = ll_7728;;
                'l6: while (c_3_10573 > 0) {
                    self.f_p_1163((x_3_10581 + (ph_2_10593 * (c_3_10573 as f64))), (y_3_10583 + (c_3_10573 as f64)), &lf_7713.get((if (c_3_10573 > 2) { 0 } else { (if (c_3_10573 > 1) { 0.max((tn_7729 - 2)) } else { 0.max((tn_7729 - 1)) }) })));
                    c_3_10573 = c_3_10573 - 1;
                }
                self.f_p_1163(x_3_10581, y_3_10583, &(if (sw_7730 >= 0) { lf_7713.get(sw_7730) } else { lf_7713.get(4.min((tn_7729 + (if ((u_3_10579 > 0.15) && (u_3_10579 < 0.7)) { 1 } else { 0 })))) }));
                j_4_10577 = j_4_10577 + 1;
            }
            i_3_10571 = i_3_10571 + 1;
        }
        c_4_10574 = self.f_mk_1162(&self.f_C_1(&Arr::of(vec![216.0, 164.0, 92.0])), [0.9, 0.7, 0.6], f64::NAN, &air_7717, fz_7715);;
        q_4_10586 = self.f_mk_1162(&self.f_C_1(&Arr::of(vec![140.0, 100.0, 112.0])), [0.8, 0.3, 0.3], f64::NAN, &air_7717, fz_7715);;
        (Arr::<[f64; 2]>::of(vec![[-2.0, 2.0], [0.0, 3.0], [2.0, 2.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut o_7738: [f64; 2] = b0_;         self.f_p_1163((tx_7700 + o_7738[0]), (ty_7701 + o_7738[1]), &c_4_10574);
        self.f_p_1163(((tx_7700 + o_7738[0]) + 1.0), (ty_7701 + o_7738[1]), &c_4_10574);
        self.f_p_1163((tx_7700 + o_7738[0]), ((ty_7701 + o_7738[1]) + 1.0), &c_4_10574);
        self.f_p_1163(((tx_7700 + o_7738[0]) + 1.0), ((ty_7701 + o_7738[1]) + 1.0), &q_4_10586);
 });
    }

    fn f_wnoise_616_2(&self, x_4045: i64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: i64 = 0;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9290: i64 = 0;
        let mut yf_2_9291: f64 = f64::NAN;
        xi_4047 = x_4045;
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - xi_4047);
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9290 = ((xf_4049 * xf_4049) * (3 - (2 * xf_4049)));;
        yf_2_9291 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * (xf_2_9290 as f64))) + ((c_4053 - a_4051) * yf_2_9291)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * (xf_2_9290 as f64)) * yf_2_9291));
    }

    fn f_eaves_1172(&self, k_7831: &R<S10>, s_7832: &R<S5>) {
        let mut a_7833: f64 = f64::NAN;
        let mut i_7834: i64 = 0;
        let mut y_7835: i64 = 0;
        let mut x_7836: f64 = f64::NAN;
        let mut c_7837: Arr<f64> = <Arr<f64>>::u();
        let mut v_7838: f64 = f64::NAN;
        let mut wl_7839: f64 = f64::NAN;
        let mut y0_7840: i64 = 0;
        let mut y_2_10657: f64 = f64::NAN;
        let mut v_3_10660: f64 = f64::NAN;
        a_7833 = (self.f_clamp_2_0(((self.g_P_7157.d[28].get() * 1.25) - 0.35), 0, 1) * ((if (self.g_P_7157.d[23].get() > 0.2) { 1 } else { 0 }) as f64));
        c_7837 = self.f_mix_4(&self.g_CUR_7159.r().get(11), &self.g_CUR_7159.r().get(10), 0.25);
        wl_7839 = (57.0 - (self.g_P_7157.d[17].get() * 0.5));
        if (((self.g_P_7157.d[23].get() < 0.05) && (self.g_P_7157.d[9].get() < 0.1)) && (self.g_P_7157.d[8].get() < 0.3)) {
            return;
        }
        i_7834 = 0;;
        'l1: while (i_7834 < 10) {
            x_7836 = (92.0 + ((i_7834 as f64) * 3.4));;
            y0_7840 = 36;;
            if (m::abs((x_7836 - 108.0)) < 5.0) {
                x_7836 = (x_7836 + ((if (x_7836 < 108.0) { (-2) } else { 2 }) as f64));;
            }
            if ((a_7833 > 0.15) && ((i_7834 != 4) && (i_7834 != 5))) {
                y_7835 = y0_7840;;
                'l2: while ((y_7835 as f64) < ((y0_7840 as f64) + ((wl_7839 - (y0_7840 as f64)) * m::min(1.0, (a_7833 * 1.5))))) {
                    'c2: {
                        v_7838 = self.f_wnoise_616_2((i_7834 * 9), (((y_7835 as f64) * 0.34) - (k_7831.t_.get() * 8.0)));;
                        if (v_7838 < (0.62 - (0.36 * a_7833))) {
                            break 'c2;
                        }
                        self.f_px_20((x_7836 + ((self.g_P_7157.d[3].get() * ((y_7835 - y0_7840) as f64)) * 0.22)), (y_7835 as f64), &c_7837, (0.55 + (0.35 * a_7833)));
                    }
                    y_7835 = y_7835 + 1;
                }
            } else {
                v_3_10660 = self.f_m1_619_0(((k_7831.t_.get() * (0.55 + (0.5 * a_7833))) + self.f_hsh_615_1(((i_7834 as f64) * 3.3))), 1);;
                if (self.f_hsh_615_1(((i_7834 as f64) * 5.7)) < m::max(m::max(self.g_P_7157.d[23].get(), self.g_P_7157.d[9].get()), (self.g_P_7157.d[8].get() * 0.45))) {
                    y_2_10657 = ((y0_7840 as f64) + ((v_3_10660 * v_3_10660) * 22.0));;
                    if (y_2_10657 < wl_7839) {
                        self.f_px_20(x_7836, y_2_10657, &c_7837, 0.9);
                        if (v_3_10660 > 0.5) {
                            self.f_px_20(x_7836, (y_2_10657 - 1.0), &c_7837, 0.5);
                        }
                    }
                }
            }
            if ((a_7833 > 0.3) && (self.f_wnoise_616_2((i_7834 * 4), (k_7831.t_.get() * 6.0)) > 0.4)) {
                self.f_px_20(((x_7836 - 1.0) + (self.g_P_7157.d[3].get() * 4.0)), wl_7839, &c_7837, (0.8 * a_7833));
                self.f_px_20(((x_7836 + 1.0) + (self.g_P_7157.d[3].get() * 4.0)), wl_7839, &c_7837, (0.8 * a_7833));
                self.f_px_20((x_7836 + (self.g_P_7157.d[3].get() * 4.0)), (wl_7839 - 1.0), &c_7837, (0.6 * a_7833));
            }
            i_7834 = i_7834 + 1;
        }
    }

    fn f_dry_1176(&self, x_7886: f64, y_7887: f64) -> bool {
        return ((((y_7887 > 34.0) && (y_7887 < 48.0)) && (x_7886 > 97.0)) && (x_7886 < 119.0));
    }

    fn f_lit_1130_3(&self, c_7336: [f64; 3], L_7337: f64, bo_7338: f64) -> Arr<f64> {
        let mut r_7339: Arr<f64> = <Arr<f64>>::u();
        let mut i_7340: i64 = 0;
        let mut j_7341: i64 = 0;
        let mut m_7342: f64 = f64::NAN;
        let mut w_7343: f64 = f64::NAN;
        let mut l_7344: f64 = f64::NAN;
        let mut u_7345: f64 = f64::NAN;
        let mut q_7346: f64 = f64::NAN;
        let mut j_3_10355: i64 = 0;
        r_7339 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7342 = (((c_7336[0] * 0.3) + (c_7336[1] * 0.55)) + (c_7336[2] * 0.15));
        i_7340 = 0;;
        'l1: while (i_7340 < 3) {
            'c1: {
                w_7343 = self.g_HWT_7160.r().get(i_7340);;
                if (w_7343 < 0.001) {
                    break 'c1;
                }
                l_7344 = L_7337;;
                q_7346 = (if (i_7340 != 0) { 0.72 } else { 0.95 });;
                j_7341 = 0;;
                'l2: while (j_7341 < 3) {
                    u_7345 = ((vg(&c_7336, j_7341) * q_7346) + (m_7342 * (1.0 - q_7346)));;
                    { let t0 = j_7341; let t1 = r_7339.get(t0); let t2 = (t1 + (((w_7343 * u_7345) * (((self.g_SK_7158.r().at(i_7340).at(3).get(j_7341) * (1.0 - l_7344)) * (if (i_7340 != 0) { { let t3 = bo_7338; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7158.r().at(i_7340).at(4).get(j_7341) * l_7344))) / 255.0)); r_7339.set(t0, t2);  };
                    j_7341 = j_7341 + 1;
                }
            }
            i_7340 = i_7340 + 1;
        }
        j_3_10355 = 0;;
        'l3: while (j_3_10355 < 3) {
            r_7339.set(j_3_10355, m::min(255.0, r_7339.get(j_3_10355)));;
            j_3_10355 = j_3_10355 + 1;
        }
        return r_7339.clone();
    }

    fn f_land__1177(&self, q_7888: &R<S15>) {
        q_7888.x_.set((self.rng.next() * 128.0));;
        q_7888.g_.set((if ((q_7888.x_.get() < 30.0) && (self.rng.next() < 0.75)) { (48.0 + (self.rng.next() * 15.0)) } else { (28.0 + (self.rng.next() * 35.0)) }));;
        if (m::abs((q_7888.x_.get() - 108.0)) < 15.0) {
            q_7888.g_.set((if (self.rng.next() < 0.75) { (22.0 + (m::abs((q_7888.x_.get() - 108.0)) * 0.85)) } else { (58.0 + (self.rng.next() * 5.0)) }));;
        }
    }

    fn f_falling_1175(&self, k_7856: &R<S10>, s_7857: &R<S5>) {
        let l_g_WET_7187 = self.g_WET_7187.sl();
        let l_g_SQ_7191 = self.g_SQ_7191.sl();
        let mut i_7858: i64 = 0;
        let mut q_7859: Arr<f64> = <Arr<f64>>::u();
        let mut j_7860: i64 = 0;
        let mut a_7861: f64 = f64::NAN;
        let mut dt_7862: f64 = f64::NAN;
        let mut t_7863: f64 = f64::NAN;
        let mut R_7864: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut c_7865: Arr<f64> = <Arr<f64>>::u();
        let mut n_7866: i64 = 0;
        let mut sl_7867: f64 = f64::NAN;
        let mut Lh_7868: i64 = 0;
        let mut x_7869: i64 = 0;
        let mut y_7870: i64 = 0;
        let mut rn_7871: f64 = f64::NAN;
        let mut st_7872: f64 = f64::NAN;
        let mut hl_7873: f64 = f64::NAN;
        let mut fk_7874: f64 = f64::NAN;
        let mut g_7876: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut big_7877: f64 = f64::NAN;
        let mut rx_7878: i64 = 0;
        let mut ry_7879: i64 = 0;
        let mut F_7880: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut wc_7881: Arr<f64> = <Arr<f64>>::u();
        let mut sc__7882: Arr<f64> = <Arr<f64>>::u();
        let mut sh__7883: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7884: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_3_10666: i64 = 0;
        let mut i_4_10667: i64 = 0;
        let mut i_5_10668: i64 = 0;
        let mut i_6_10669: i64 = 0;
        let mut i_7_10670: i64 = 0;
        let mut i_8_10671: i64 = 0;
        let mut i_9_10672: i64 = 0;
        let mut q_3_10674: R<S14> = <R<S14>>::u();
        let mut q_4_10675: R<S16> = <R<S16>>::u();
        let mut q_5_10676: R<S15> = <R<S15>>::u();
        let mut q_6_10677: R<S15> = <R<S15>>::u();
        let mut x_3_10679: i64 = 0;
        let mut x_4_10680: f64 = f64::NAN;
        let mut y_3_10682: i64 = 0;
        let mut y_4_10683: f64 = f64::NAN;
        let mut a_3_10688: f64 = f64::NAN;
        let mut a_4_10689: f64 = f64::NAN;
        let mut j_3_10691: i64 = 0;
        let mut j_4_10692: i64 = 0;
        let mut n_3_10694: f64 = f64::NAN;
        let mut n_4_10695: i64 = 0;
        dt_7862 = k_7856.dt_.get();
        t_7863 = k_7856.t_.get();
        R_7864 = { let t0 = s_7857.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S14>>::of(vec![]); s_7857.rn_.set(t1.clone()); t1 } } };
        c_7865 = self.f_mix_4(&self.g_CUR_7159.r().get(11), &Arr::of(vec![224.0, 236.0, 255.0]), 0.3);
        sl_7867 = ((self.g_P_7157.d[3].get() * 0.5) + 0.03);
        rn_7871 = self.f_clamp_2_0(((self.g_P_7157.d[28].get() - 0.12) * 1.15), 0, 1);
        st_7872 = self.f_clamp_2_0(((self.g_P_7157.d[29].get() - 0.25) * 1.35), 0, 1);
        hl_7873 = self.f_clamp_2_0(((self.g_P_7157.d[30].get() - 0.25) * 1.35), 0, 1);
        fk_7874 = self.f_clamp_2_0(((self.g_P_7157.d[31].get() - 0.25) * 1.35), 0, 1);
        g_7876 = { let t2 = s_7857.rg_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Arr<f64>>::of(vec![]); s_7857.rg_.set(t3.clone()); t3 } } };
        if !(g_7876.len() != 0) {
            i_7858 = 0;;
            'l1: while (i_7858 < 60) {
                let _ = g_7876.clone().push(Arr::<f64>::of(vec![(self.f_hsh_615_1(((i_7858 as f64) * 3.7)) * 128.0), (27.0 + (self.f_hsh_615_1(((i_7858 as f64) * 8.3)) * 36.0)), self.f_hsh_615_1(((i_7858 as f64) * 5.1)), ((self.f_hsh_615_1(((i_7858 as f64) * 1.7)) < self.g_P_7157.d[32].get()) as i64 as f64)]));
                i_7858 = i_7858 + 1;
            }
        }
        i_3_10666 = 0;;
        'l2: while (i_3_10666 < 60) {
            'c2: {
                q_7859 = g_7876.get(i_3_10666);;
                {  let t4 = q_7859.get(2); let t5 = (t4 + (dt_7862 * (0.62 + (0.25 * self.f_hsh_615_0(i_3_10666))))); q_7859.set(2, t5);  };
                if (q_7859.get(2) >= 1.0) {
                    q_7859.set(2, 0.0);;
                    q_7859.set(0, (self.rng.next() * 128.0));;
                    q_7859.set(1, (27.0 + (m::pow(self.rng.next(), 0.8) * 36.0)));;
                    q_7859.set(3, ((self.rng.next() < self.g_P_7157.d[32].get()) as i64 as f64));;
                }
                if !tr(q_7859.get(3)) {
                    break 'c2;
                }
                x_7869 = i64f(m::floor(q_7859.get(0)));;
                y_7870 = i64f(m::floor(q_7859.get(1)));;
                if ((y_7870 > 63) || (l_g_WET_7187.geti(((y_7870 * 128) + x_7869)) != 1)) {
                    break 'c2;
                }
                big_7877 = (2.4 + (((y_7870 - 24) as f64) * 0.12));
                rx_7878 = 1.max(i64f(m::round((((0.3 + q_7859.get(2)) * big_7877) * 0.8))));
                ry_7879 = i64f(m::round(((q_7859.get(2) * big_7877) * 0.38)));
                a_7861 = ((0.95 * (1.0 - (q_7859.get(2) * q_7859.get(2)))) * (if ((x_7869 < 52) && (y_7870 > 52)) { 0.55 } else { 1.0 }));;
                if (rx_7878 < 2) {
                    self.f_px_20(((x_7869 - 1) as f64), (y_7870 as f64), &c_7865, a_7861);
                    self.f_px_20(((x_7869 + 1) as f64), (y_7870 as f64), &c_7865, a_7861);
                } else {
                    j_7860 = (-rx_7878);;
                    'l3: while (j_7860 <= rx_7878) {
                        n_7866 = i64f(m::round(((ry_7879 as f64) * m::sqrt((1.0 - ((((j_7860 * j_7860) as f64) / (rx_7878 as f64)) / (rx_7878 as f64)))))));;
                        self.f_px_20(((x_7869 + j_7860) as f64), ((y_7870 - n_7866) as f64), &c_7865, (a_7861 * 0.75));
                        if (n_7866 != 0) {
                            self.f_px_20(((x_7869 + j_7860) as f64), ((y_7870 + n_7866) as f64), &c_7865, a_7861);
                        }
                        j_7860 = j_7860 + 1;
                    }
                }
                if (q_7859.get(2) < 0.2) {
                    self.f_px_20((x_7869 as f64), ((y_7870 - 1) as f64), &c_7865, 0.9);
                }
            }
            i_3_10666 = i_3_10666 + 1;
        }
        if !(R_7864.len() != 0) {
            i_4_10667 = 0;;
            'l4: while (i_4_10667 < 130) {
                let _ = R_7864.clone().push({ let t6: f64 = ((self.f_hsh_615_1(((i_4_10667 as f64) * 3.3)) * 150.0) - 20.0); let t7: f64 = (self.f_hsh_615_1(((i_4_10667 as f64) * 5.1)) * 70.0); let t8: f64 = (27.0 + (self.f_hsh_615_1(((i_4_10667 as f64) * 9.7)) * 37.0)); let t9: bool = (self.f_hsh_615_1(((i_4_10667 as f64) * 1.9)) < rn_7871); let t10: f64 = self.f_hsh_615_1(((i_4_10667 as f64) * 1.9)); let t11: f64 = ((i_4_10667 % 3) as f64); R::new(S14 { x_: Cell::new(t6), y_: Cell::new(t7), g_: Cell::new(t8), on_: Cell::new(t9), r_: Cell::new(t10), d_: Cell::new(t11) }) });
                i_4_10667 = i_4_10667 + 1;
            }
        }
        i_5_10668 = 0;;
        'l5: while (i_5_10668 < 130) {
            'c5: {
                q_3_10674 = R_7864.get(i_5_10668);;
                a_3_10688 = (((if tr(q_3_10674.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_3_10674.r_.get() * 0.2)));;
                {  let t12 = q_3_10674.y_.get(); let t13 = (t12 + (a_3_10688 * dt_7862)); q_3_10674.y_.set(t13);  };
                {  let t14 = q_3_10674.x_.get(); let t15 = (t14 + ((a_3_10688 * sl_7867) * dt_7862)); q_3_10674.x_.set(t15);  };
                if (q_3_10674.y_.get() > q_3_10674.g_.get()) {
                    if ((((q_3_10674.on_.get() && (q_3_10674.x_.get() > 0.0)) && (q_3_10674.x_.get() < 128.0)) && (self.g_P_7157.d[16].get() > 0.2)) && !self.f_dry_1176(q_3_10674.x_.get(), q_3_10674.g_.get())) {
                        self.f_px_20((q_3_10674.x_.get() - 1.0), (q_3_10674.g_.get() - 1.0), &c_7865, 0.8);
                        self.f_px_20((q_3_10674.x_.get() + 1.0), (q_3_10674.g_.get() - 1.0), &c_7865, 0.8);
                        self.f_px_20(q_3_10674.x_.get(), q_3_10674.g_.get(), &c_7865, 0.7);
                    }
                    q_3_10674.y_.set((-4.0 - (self.rng.next() * 14.0)));;
                    q_3_10674.x_.set(((self.rng.next() * (128.0 + (68.0 * sl_7867))) - (60.0 * sl_7867)));;
                    q_3_10674.g_.set((27.0 + (self.rng.next() * 37.0)));;
                    {  let t16 = (self.rng.next() < m::max(rn_7871, l_g_SQ_7191.get(self.f_clamp_2_1((i64f(m::floor(q_3_10674.x_.get())) + 30), 0, 199)))); q_3_10674.on_.set(t16); };
                }
                if !q_3_10674.on_.get() {
                    break 'c5;
                }
                Lh_7868 = i64f(m::round((((if tr(q_3_10674.d_.get()) { 4 } else { 2 }) as f64) + (self.g_P_7157.d[16].get() * 4.0))));;
                j_3_10691 = 0;;
                'l6: while (j_3_10691 < Lh_7868) {
                    x_3_10679 = i64f(m::floor((q_3_10674.x_.get() - ((j_3_10691 as f64) * sl_7867))));;
                    y_3_10682 = i64f(m::floor((q_3_10674.y_.get() - (j_3_10691 as f64))));;
                    if (((((x_3_10679 >= 0) && (x_3_10679 < 128)) && (y_3_10682 >= 0)) && (y_3_10682 < 64)) && !self.f_dry_1176((x_3_10679 as f64), (y_3_10682 as f64))) {
                        self.f_bl3_618((((y_3_10682 * 128) + x_3_10679) * 3), &c_7865, ((if tr(q_3_10674.d_.get()) { (0.6 + (0.16 * self.g_P_7157.d[16].get())) } else { 0.34 }) * (1.0 - (((j_3_10691 as f64) / (Lh_7868 as f64)) * 0.6))));
                    }
                    j_3_10691 = j_3_10691 + 1;
                }
            }
            i_5_10668 = i_5_10668 + 1;
        }
        F_7880 = { let t17 = s_7857.fk_.get(); if t17.some() { t17 } else { {  let t18 = Arr::<R<S16>>::of(vec![]); s_7857.fk_.set(t18.clone()); t18 } } };
        if !(F_7880.len() != 0) {
            i_6_10669 = 0;;
            'l7: while (i_6_10669 < 80) {
                let _ = F_7880.clone().push({ let t19: f64 = (self.f_hsh_615_1(((i_6_10669 as f64) * 4.1)) * 128.0); let t20: f64 = (self.f_hsh_615_1(((i_6_10669 as f64) * 6.3)) * 64.0); let t21: f64 = ((if (self.f_hsh_615_1(((i_6_10669 as f64) * 2.3)) < fk_7874) { 1 } else { (if ((i_6_10669 < 60) && (self.f_hsh_615_1(((i_6_10669 as f64) * 2.3)) < st_7872)) { 2 } else { 0 }) }) as f64); let t22: f64 = (5.0 + (self.f_hsh_615_0(i_6_10669) * 4.0)); let t23: bool = ((i_6_10669 % 3) == 0); R::new(S16 { x_: Cell::new(t19), y_: Cell::new(t20), on_: Cell::new(t21), v_: Cell::new(t22), b_: Cell::new(t23) }) });
                i_6_10669 = i_6_10669 + 1;
            }
        }
        wc_7881 = self.f_mix_4(&self.f_lit_1130_3([255.0, 255.0, 255.0], 0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__7882 = self.f_mix_4(&wc_7881, &self.g_CUR_7159.r().get(5), 0.15);
        i_7_10670 = 0;;
        'l8: while (i_7_10670 < 80) {
            'c8: {
                q_4_10675 = F_7880.get(i_7_10670);;
                {  let t24 = q_4_10675.y_.get(); let t25 = (t24 + (dt_7862 * (if (q_4_10675.on_.get() == 2.0) { 30.0 } else { q_4_10675.v_.get() }))); q_4_10675.y_.set(t25);  };
                {  let t26 = q_4_10675.x_.get(); let t27 = (t26 + ((dt_7862 * (1.0 + (self.g_P_7157.d[3].get() * 20.0))) * ((if (q_4_10675.on_.get() == 2.0) { 2 } else { 1 }) as f64))); q_4_10675.x_.set(t27);  };
                if (q_4_10675.y_.get() > (if q_4_10675.b_.get() { 63.0 } else { (34.0 + (29.0 * self.f_hsh_615_0((i_7_10670 * 8)))) })) {
                    q_4_10675.y_.set((-2.0 - (self.rng.next() * 8.0)));;
                    q_4_10675.x_.set(((self.rng.next() * 132.0) - 4.0));;
                    n_3_10694 = self.rng.next();;
                    q_4_10675.on_.set(((if (n_3_10694 < fk_7874) { 1 } else { (if ((i_7_10670 < 60) && (self.rng.next() < st_7872)) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_4_10675.on_.get()) {
                    break 'c8;
                }
                x_4_10680 = (q_4_10675.x_.get() + (if (q_4_10675.on_.get() == 1.0) { (m::sin(((t_7863 * 0.8) + (i_7_10670 as f64))) * 2.0) } else { 0.0 }));;
                y_4_10683 = q_4_10675.y_.get();;
                if self.f_dry_1176(x_4_10680, y_4_10683) {
                    break 'c8;
                }
                if (q_4_10675.on_.get() == 2.0) {
                    self.f_px_20(x_4_10680, y_4_10683, &sc__7882, 0.9);
                    self.f_px_20(x_4_10680, (y_4_10683 - 1.0), &sc__7882, 0.6);
                    if q_4_10675.b_.get() {
                        self.f_px_20((x_4_10680 + 1.0), y_4_10683, &sc__7882, 0.8);
                        self.f_px_20(x_4_10680, (y_4_10683 - 2.0), &sc__7882, 0.35);
                    }
                } else {
                    self.f_px_20(x_4_10680, y_4_10683, &wc_7881, 0.95);
                    if q_4_10675.b_.get() {
                        self.f_px_20((x_4_10680 + 1.0), y_4_10683, &wc_7881, 0.8);
                        self.f_px_20(x_4_10680, (y_4_10683 + 1.0), &wc_7881, 0.8);
                        self.f_px_20((x_4_10680 + 1.0), (y_4_10683 + 1.0), &wc_7881, 0.6);
                    }
                }
            }
            i_7_10670 = i_7_10670 + 1;
        }
        sh__7883 = self.f_mix_4(&wc_7881, &Arr::of(vec![120.0, 144.0, 184.0]), 0.6);
        Q_7884 = { let t28 = s_7857.hb_.get(); if t28.some() { t28 } else { {  let t29 = Arr::<R<S15>>::of(vec![]); s_7857.hb_.set(t29.clone()); t29 } } };
        if !(Q_7884.len() != 0) {
            i_8_10671 = 0;;
            'l9: while (i_8_10671 < 48) {
                q_5_10676 = R::new(S15 { x_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(58.0), b_: Cell::new(0.0), on_: Cell::new((self.f_hsh_615_1(((i_8_10671 as f64) * 3.9)) < (hl_7873 * 0.75))), k_: Cell::new(0.0), c_: Cell::new(0.0), y_: Cell::new(f64::NAN), rl_: Cell::new(f64::NAN), rf_: Cell::new(f64::NAN) });;
                self.f_land__1177(&q_5_10676);
                {  let t30 = (q_5_10676.g_.get() * self.f_hsh_615_1(((i_8_10671 as f64) * 5.9))); q_5_10676.y_.set(t30); };
                let _ = Q_7884.push(q_5_10676.clone());
                i_8_10671 = i_8_10671 + 1;
            }
        }
        i_9_10672 = 0;;
        'l10: while (i_9_10672 < 48) {
            'c10: {
                q_6_10677 = Q_7884.get(i_9_10672);;
                if (q_6_10677.c_.get() > 0.0) {
                    {  let t31 = q_6_10677.c_.get(); let t32 = (t31 - (dt_7862 * 2.6)); q_6_10677.c_.set(t32);  };
                    if q_6_10677.on_.get() {
                        a_4_10689 = (1.0 - q_6_10677.c_.get());;
                        j_4_10692 = (1 + i64f(m::round((a_4_10689 * 2.0))));;
                        self.f_px_20((q_6_10677.x_.get() - (j_4_10692 as f64)), ((q_6_10677.g_.get() - 1.0) - (m::sin((a_4_10689 * 3.141592653589793)) * 2.0)), &Arr::of(vec![255.0, 255.0, 255.0]), 0.95);
                        self.f_px_20((q_6_10677.x_.get() + (j_4_10692 as f64)), ((q_6_10677.g_.get() - 1.0) - (m::sin((a_4_10689 * 3.141592653589793)) * 2.0)), &Arr::of(vec![255.0, 255.0, 255.0]), 0.95);
                        self.f_px_20(q_6_10677.x_.get(), ((q_6_10677.g_.get() - 1.0) - (m::sin((a_4_10689 * 3.141592653589793)) * 3.4)), &Arr::of(vec![255.0, 255.0, 255.0]), 0.95);
                        self.f_px_20(q_6_10677.x_.get(), q_6_10677.g_.get(), &wc_7881, 0.8);
                    }
                    if (q_6_10677.c_.get() <= 0.0) {
                        q_6_10677.y_.set((-3.0 - (self.rng.next() * 24.0)));;
                        self.f_land__1177(&q_6_10677);
                        q_6_10677.v_.set(58.0);;
                        q_6_10677.b_.set(0.0);;
                        {  let t33 = {  let t34 = 0.0; q_6_10677.rf_.set(t34); t34 }; q_6_10677.rl_.set(t33); };
                        q_6_10677.on_.set((self.rng.next() < (hl_7873 * (if (s_7857.d[22].get() >= 0.0) { 1.0 } else { 0.65 }))));;
                    }
                    break 'c10;
                }
                if (q_6_10677.rl_.get() > 0.0) {
                    {  let t35 = q_6_10677.rl_.get(); let t36 = (t35 - dt_7862); q_6_10677.rl_.set(t36);  };
                    if tr(q_6_10677.rf_.get()) {
                        {  let t37 = q_6_10677.y_.get(); let t38 = (t37 + (13.0 * dt_7862)); q_6_10677.y_.set(t38);  };
                        {  let t39 = q_6_10677.x_.get(); let t40 = (t39 + (((((if (q_6_10677.x_.get() < 108.0) { (-1) } else { 1 }) * 15) as f64) * dt_7862) * m::min(1.0, ((1.0 + m::abs((q_6_10677.x_.get() - 108.0))) / 5.0)))); q_6_10677.x_.set(t40);  };
                        if (q_6_10677.y_.get() >= 35.0) {
                            q_6_10677.rl_.set(0.0);;
                            q_6_10677.rf_.set(2.0);;
                            {  let t41 = (57.0 + (self.f_hsh_615_0(i_9_10672) * 4.0)); q_6_10677.g_.set(t41); };
                            q_6_10677.v_.set(14.0);;
                            q_6_10677.b_.set(2.0);;
                            q_6_10677.k_.set(0.0);;
                        }
                    } else {
                        {  let t42 = q_6_10677.x_.get(); let t43 = (t42 + ((q_6_10677.k_.get() * m::min(1.0, q_6_10677.rl_.get())) * dt_7862)); q_6_10677.x_.set(t43);  };
                        q_6_10677.y_.set(q_6_10677.g_.get());;
                        if (q_6_10677.rl_.get() <= 0.0) {
                            q_6_10677.c_.set(0.01);;
                        }
                    }
                    if (q_6_10677.on_.get() && (l_g_WET_7187.geti(((self.f_clamp_2_1(i64f(m::floor(q_6_10677.y_.get())), 0, 63) * 128) + self.f_clamp_2_1(i64f(m::floor(q_6_10677.x_.get())), 0, 127))) != 1)) {
                        self.f_px_20(q_6_10677.x_.get(), q_6_10677.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                        if (tr(q_6_10677.rf_.get()) || (q_6_10677.rl_.get() > 0.35)) {
                            self.f_px_20((q_6_10677.x_.get() + 1.0), q_6_10677.y_.get(), &wc_7881, f64::NAN);
                            self.f_px_20((q_6_10677.x_.get() + 1.0), (q_6_10677.y_.get() + 1.0), &sh__7883, f64::NAN);
                        }
                        self.f_px_20(q_6_10677.x_.get(), (q_6_10677.y_.get() + 1.0), &sh__7883, f64::NAN);
                    }
                    break 'c10;
                }
                {  let t44 = q_6_10677.v_.get(); let t45 = (t44 + ((130.0 * dt_7862) * ((if tr(q_6_10677.b_.get()) { 1 } else { 0 }) as f64))); q_6_10677.v_.set(t45);  };
                {  let t46 = q_6_10677.y_.get(); let t47 = (t46 + (q_6_10677.v_.get() * dt_7862)); q_6_10677.y_.set(t47);  };
                {  let t48 = q_6_10677.x_.get(); let t49 = (t48 + (dt_7862 * (if tr(q_6_10677.b_.get()) { q_6_10677.k_.get() } else { 7.0 }))); q_6_10677.x_.set(t49);  };
                if ((q_6_10677.y_.get() >= q_6_10677.g_.get()) && (q_6_10677.v_.get() > 0.0)) {
                    n_4_10695 = l_g_WET_7187.geti(((self.f_clamp_2_1(i64f(m::floor(q_6_10677.g_.get())), 0, 63) * 128) + self.f_clamp_2_1(i64f(m::floor(q_6_10677.x_.get())), 0, 127)));;
                    if (n_4_10695 == 1) {
                        q_6_10677.c_.set(1.0);;
                        break 'c10;
                    } else {
                        if (((q_6_10677.g_.get() < 36.0) && (m::abs((q_6_10677.x_.get() - 108.0)) < 15.5)) && !tr(q_6_10677.rf_.get())) {
                            q_6_10677.y_.set(q_6_10677.g_.get());;
                            q_6_10677.rf_.set(1.0);;
                            q_6_10677.rl_.set(3.0);;
                            break 'c10;
                        } else {
                            if (q_6_10677.b_.get() > 1.0) {
                                q_6_10677.rf_.set(0.0);;
                                q_6_10677.y_.set(q_6_10677.g_.get());;
                                q_6_10677.rl_.set(1.6);;
                                {  let t50 = (((if (q_6_10677.k_.get() < 0.0) { (-1) } else { 1 }) as f64) * (7.0 + (8.0 * self.f_hsh_615_1(((i_9_10672 as f64) * 1.3))))); q_6_10677.k_.set(t50); };
                                break 'c10;
                            } else {
                                q_6_10677.y_.set(q_6_10677.g_.get());;
                                {  let t51 = q_6_10677.b_.get(); let n_ = t51 + 1.0; q_6_10677.b_.set(n_);  };
                                q_6_10677.v_.set(((if (q_6_10677.b_.get() == 1.0) { (-34) } else { (-18) }) as f64));;
                                q_6_10677.k_.set(((self.rng.next() - 0.5) * 26.0));;
                            }
                        }
                    }
                }
                if (!q_6_10677.on_.get() || ((q_6_10677.rf_.get() != 2.0) && self.f_dry_1176(q_6_10677.x_.get(), q_6_10677.y_.get()))) {
                    break 'c10;
                }
                self.f_px_20(q_6_10677.x_.get(), q_6_10677.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1.0);
                self.f_px_20((q_6_10677.x_.get() + 1.0), q_6_10677.y_.get(), &wc_7881, 1.0);
                self.f_px_20(q_6_10677.x_.get(), (q_6_10677.y_.get() + 1.0), &wc_7881, 1.0);
                self.f_px_20((q_6_10677.x_.get() + 1.0), (q_6_10677.y_.get() + 1.0), &self.f_mix_4(&wc_7881, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4), 1.0);
            }
            i_9_10672 = i_9_10672 + 1;
        }
    }

    fn f_frame_1181(&self, k_7900: &R<S10>, s_7901: &R<S5>, o_7902: &R<S0>) {
        let l_g_WET_7187 = self.g_WET_7187.sl();
        let mut f_7903: R<S20> = <R<S20>>::u();
        let mut i_7904: i64 = 0;
        let mut a_7905: f64 = f64::NAN;
        k_7900.s_.set(s_7901.clone());;
        let _ = self.f_state_1127(&k_7900, &s_7901, &o_7902);
        self.f_events_1140(&k_7900, &s_7901);
        {  let t0 = (s_7901.hw_.r().get(2) * self.f_clamp_2_0(((((s_7901.wt_.r().d[0].get() + (s_7901.wt_.r().d[1].get() * 0.8)) + (s_7901.wt_.r().d[2].get() * 0.7)) + (s_7901.wt_.r().d[3].get() * 0.55)) + (s_7901.wt_.r().d[4].get() * 0.3)), 0, 1)); self.g_P_7157.d[1].set(t0); };
        self.f_storm__1132(&k_7900, &s_7901);
        self.f_heaven_1133(&k_7900, &s_7901);
        f_7903 = self.f_flash_1139(&k_7900, &s_7901);;
        if tr(s_7901.sfr_.r().on_.get()) {
            self.f_draw_610(&s_7901.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &s_7901.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7159.r().get(0), self.g_CUR_7159.r().get(1), self.g_CUR_7159.r().get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if !((s_7901.d[16].get()).is_nan()) {
            {  let t1 = s_7901.d[16].get(); let t2 = (t1 + k_7900.dt_.get()); s_7901.d[16].set(t2);  };
            if (s_7901.d[16].get() > 90.0) {
                s_7901.d[16].set(f64::NAN);;
            }
        }
        a_7905 = (if ((s_7901.d[16].get()).is_nan()) { 0.0 } else { (((self.f_smooth01_150_4(s_7901.d[16].get(), 5, 11) * (1.0 - self.f_smooth01_150_4(s_7901.d[16].get(), 80, 90))) * s_7901.hw_.r().get(0)) * (s_7901.wt_.r().d[0].get() + s_7901.wt_.r().d[2].get())) });;
        self.f_bow__1131(66, 44, 38, 5, (a_7905 * 0.5), 26);
        self.f_capcloud_1137(&k_7900, &s_7901, 0);
        self.f_ramps_1147(&k_7900, &s_7901);
        self.f_land_1149(&k_7900, &s_7901);
        if (f_7903.a_.get() > 0.01) {
            i_7904 = (27 * 128);;
            'l1: while (i_7904 < 8192) {
                if ((l_g_WET_7187.geti(i_7904) != 0) && (self.g_G_7135.r().st_.r().get((((i32i((i32f(((i_7904 as f64) / 128.0)) | i32i(0))) & i32i(63)) * 256) + (i32i(i_7904) & i32i(127)))) > 0.48)) {
                    self.f_bl3_618((i_7904 * 3), &Arr::<f64>::of(vec![244.0, 240.0, 255.0]), ((f_7903.a_.get() * 0.35) * m::max(0.0, (1.0 - (m::abs((((i_7904 % 128) as f64) - f_7903.x_.get())) / 44.0)))));
                }
                i_7904 = i_7904 + 1;
            }
        }
        self.f_falls_1155(&k_7900);
        self.f_capcloud_1137(&k_7900, &s_7901, 1);
        self.f_lowcloud_1138(&k_7900, &s_7901);
        self.f_plumes_1156(&k_7900, &s_7901);
        self.f_fish_1158(&k_7900, &s_7901);
        self.f_manta_1159(&k_7900, &s_7901);
        self.f_turtle_1160(&k_7900, &s_7901);
        self.f_smoke_1154(&k_7900, &s_7901);
        self.f_mist_1153(&k_7900, &s_7901);
        self.f_legs_1170(&k_7900, &s_7901);
        self.f_lamplight_1171(&k_7900, &s_7901);
        self.f_blind_1174(&k_7900, &s_7901);
        self.f_slide_1173(&k_7900, &s_7901);
        self.f_coconut_1167(&k_7900, &s_7901);
        self.f_canoe_1169(&k_7900, &s_7901);
        self.f_frond_1168(&k_7900, &s_7901);
        self.f_palm_1161(&k_7900, &s_7901);
        self.f_eaves_1172(&k_7900, &s_7901);
        self.f_falling_1175(&k_7900, &s_7901);
        s_7901.d[14].set((false as i64 as f64));;
    }

    fn f_anon_1182(&self, c_7906: &R<S6>, o_7907: &R<S0>) {
        if !self.g_G_7135.get().some() {
            self.f_build_1125();
        }
        self.f_frame_1181(&self.f_wk_88(&c_7906, &o_7907), &{ let t0 = c_7906.st_.r().lgn_.get(); if t0.some() { t0 } else { { let t1 = c_7906.st_.get(); let t2 = self.f_ST_1178(); t1.lgn_.set(t2.clone()); t2 } } }, &o_7907);
    }

    fn f___frame_1184(&self, op_7909: f64, t_7910: f64, dt_7911: f64, tod_7912: Sym, wx_7913: Sym, wind_7914: f64, page_7915: Sym, haze_7916: f64, lights_7917: bool, k_7918: f64, tt_7919: f64, p_7920: f64) {
        let mut o_7921: R<S0> = <R<S0>>::u();
        if (op_7909 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), lgn_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7921 = R::new(S0 { tod_: Cell::new(tod_7912), wx_: Cell::new(wx_7913), wind_: Cell::new(wind_7914), haze_: Cell::new(haze_7916), lights_: Cell::new(lights_7917), future_: Cell::new(wx_7913), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7915) });
        self.g___c_308.t_.set(t_7910);;
        self.g___c_308.dt_.set(dt_7911);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1182(&self.g___c_308, &o_7921);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64, a2_: &Arr<f64>, a3_: f64) {
        match f_ {
            20 => { self.f_px_20(a0_, a1_, a2_, a3_); },
            1157 => { self.f_wpx_1157(a0_, a1_, a2_, a3_); },
            _ => undef_fn(f_),
        }
    }
}
