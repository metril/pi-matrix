// Converted from the JS world "plumgarden" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("plumgarden.bin");
static BLOBS: [&[u8]; 30] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3c3834e0b0.bin"), include_bytes!("blobs/bf5b3b6b02.bin"), include_bytes!("blobs/93dde5af75.bin"), include_bytes!("blobs/0992341f0f.bin"), include_bytes!("blobs/ae6768a87f.bin"), include_bytes!("blobs/dd844da51f.bin"), include_bytes!("blobs/a05842b6ac.bin"), include_bytes!("blobs/b0e9885daa.bin"), include_bytes!("blobs/b2b59bd189.bin"), include_bytes!("blobs/a11bfaea9c.bin"), include_bytes!("blobs/8c6550fb22.bin"), include_bytes!("blobs/d53d213275.bin"), include_bytes!("blobs/848239e013.bin"), include_bytes!("blobs/49f44caadd.bin"), include_bytes!("blobs/e7b657e8fb.bin"), include_bytes!("blobs/6c57d85ff8.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("swallows", 900.0, 11.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    plg_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), plg_: Ld::ld(r) } } }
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
    /// kd th tk ck t now sun moon lvl sn ice pile wet frz pet fe ea gz gt shut cook bow bt wr cx cs fz f0 fs fn fa bp bo am gu fresh pe pn li ht
    d: [Cell<f64>; 40],
    x: Extra<f64>,
    v_: JC<Arr<f64>>,
    g_: JC<Arr<f64>>,
    r_: JC<Arr<f64>>,
    hv_: JC<Arr<f64>>,
    bg_: JC<Arr<Arr<f64>>>,
    fgx_: JC<Arr<f64>>,
    lamp_: JC<Arr<f64>>,
    rg_: JC<Arr<Arr<f64>>>,
    kn_: JC<R<S17>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    tw_: JC<Arr<[f64; 6]>>,
    fo_: JC<Arr<f64>>,
    op_: JC<Arr<[f64; 2]>>,
    pt_: JC<Arr<R<S18>>>,
    ly_: JC<Arr<Arr<f64>>>,
    fp_: JC<Arr<Arr<f64>>>,
    sl_: JC<Arr<f64>>,
    bird_: JC<R<S19>>,
    sfr_: JC<R<S20>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), hv_: Ld::ld(r), bg_: Ld::ld(r), fgx_: Ld::ld(r), lamp_: Ld::ld(r), rg_: Ld::ld(r), kn_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), tw_: Ld::ld(r), fo_: Ld::ld(r), op_: Ld::ld(r), pt_: Ld::ld(r), ly_: Ld::ld(r), fp_: Ld::ld(r), sl_: Ld::ld(r), bird_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 40] = [Sym(263), Sym(264), Sym(265), Sym(266), Sym(118), Sym(267), Sym(268), Sym(269), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(148), Sym(149), Sym(270), Sym(271), Sym(272), Sym(273), Sym(147), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(202), Sym(290), Sym(291), Sym(292)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 263 => Some(0), 264 => Some(1), 265 => Some(2), 266 => Some(3), 118 => Some(4), 267 => Some(5), 268 => Some(6), 269 => Some(7), 142 => Some(8), 143 => Some(9), 144 => Some(10), 145 => Some(11), 146 => Some(12), 148 => Some(13), 149 => Some(14), 270 => Some(15), 271 => Some(16), 272 => Some(17), 273 => Some(18), 147 => Some(19), 274 => Some(20), 275 => Some(21), 276 => Some(22), 277 => Some(23), 278 => Some(24), 279 => Some(25), 280 => Some(26), 281 => Some(27), 282 => Some(28), 283 => Some(29), 284 => Some(30), 285 => Some(31), 286 => Some(32), 287 => Some(33), 288 => Some(34), 289 => Some(35), 202 => Some(36), 290 => Some(37), 291 => Some(38), 292 => Some(39), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S32>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S13>>; 3],
    x: Extra<R<S13>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S13> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S13>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(136), Sym(293), Sym(294), Sym(137), Sym(295), Sym(133), Sym(296), Sym(162), Sym(163), Sym(135), Sym(297), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 293 => Some(1), 294 => Some(2), 137 => Some(3), 295 => Some(4), 133 => Some(5), 296 => Some(6), 162 => Some(7), 163 => Some(8), 135 => Some(9), 297 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    f_: Cell<f64>,
    p_: Cell<f64>,
    t_: Cell<f64>,
    a_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    k_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { f_: Ld::ld(r), p_: Ld::ld(r), t_: Ld::ld(r), a_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vy_: Cell<f64>,
    a_: Cell<f64>,
    z_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), vy_: Ld::ld(r), a_: Ld::ld(r), z_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S19 {
    k_: Cell<Sym>,
    st_: Cell<Sym>,
    x_: Cell<f64>,
    x0_: Cell<f64>,
    u_: Cell<f64>,
    tm_: Cell<f64>,
    hp_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { k_: Ld::ld(r), st_: Ld::ld(r), x_: Ld::ld(r), x0_: Ld::ld(r), u_: Ld::ld(r), tm_: Ld::ld(r), hp_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<R<S26>>,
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S21 {
    /// sn low bd wat s3 s2 s0 s1 s4 hill wa2 pe pe2 lawn law2 path bm wall roof bl
    d: [JC<Arr<f64>>; 20],
    x: Extra<Arr<f64>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 20] = [Sym(143), Sym(206), Sym(201), Sym(197), Sym(191), Sym(190), Sym(188), Sym(189), Sym(192), Sym(193), Sym(198), Sym(202), Sym(203), Sym(194), Sym(195), Sym(196), Sym(200), Sym(204), Sym(205), Sym(199)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 143 => Some(0), 206 => Some(1), 201 => Some(2), 197 => Some(3), 191 => Some(4), 190 => Some(5), 188 => Some(6), 189 => Some(7), 192 => Some(8), 193 => Some(9), 198 => Some(10), 202 => Some(11), 203 => Some(12), 194 => Some(13), 195 => Some(14), 196 => Some(15), 200 => Some(16), 204 => Some(17), 205 => Some(18), 199 => Some(19), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S23 {
    par_: JC<R<S24>>,
    par2_: JC<R<S24>>,
    win_: JC<R<S24>>,
    clo_: JC<R<S24>>,
    rai_: JC<R<S24>>,
    pou_: JC<R<S24>>,
    hai_: JC<R<S24>>,
    sle_: JC<R<S24>>,
    sno_: JC<R<S24>>,
    thu_: Cell<f64>,
    sto_: JC<R<S24>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { par_: Ld::ld(r), par2_: Ld::ld(r), win_: Ld::ld(r), clo_: Ld::ld(r), rai_: Ld::ld(r), pou_: Ld::ld(r), hai_: Ld::ld(r), sle_: Ld::ld(r), sno_: Ld::ld(r), thu_: Ld::ld(r), sto_: Ld::ld(r) } } }
pub struct S24 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
    b_: JC<Ta<u8>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S25 {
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
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S26 {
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
    en_: JC<Arr<R<S27>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S27 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S28 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S29 {
    a_: JC<Arr<Sym>>,
    b_: JC<Arr<Sym>>,
    l_: JC<Arr<Sym>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { a_: Ld::ld(r), b_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S30 {
    /// b d w y k o g l
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 8] = [Sym(100), Sym(102), Sym(121), Sym(123), Sym(109), Sym(113), Sym(105), Sym(110)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 102 => Some(1), 121 => Some(2), 123 => Some(3), 109 => Some(4), 113 => Some(5), 105 => Some(6), 110 => Some(7), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    sit_: JC<Arr<Sym>>,
    dip_: JC<Arr<Sym>>,
    sing_: JC<Arr<Sym>>,
    puff_: JC<Arr<Sym>>,
    up_: JC<Arr<Sym>>,
    dn_: JC<Arr<Sym>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { sit_: Ld::ld(r), dip_: Ld::ld(r), sing_: Ld::ld(r), puff_: Ld::ld(r), up_: Ld::ld(r), dn_: Ld::ld(r) } } }
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___L2_307: u16,
    g___L3_308: u16,
    g___L4_309: u16,
    g___c_314: R<S9>,
    g___skip_316: Cell<bool>,
    g___dur_317: Cell<f64>,
    g___evd_318: Arr<R<S10>>,
    g_DATA_3704: Arr<R<S4>>,
    g_MAPS_3709: Arr<R<S3>>,
    g_NZ_3710: Ta<f32>,
    g_C64_3711: Sym,
    g_RAMP_3713: Arr<Arr<[f64; 3]>>,
    g_GAP_3714: Arr<f64>,
    g_BLT_3715: Arr<f64>,
    g_PUL_3716: Arr<Arr<[f64; 2]>>,
    g_PH_4949: Ta<f32>,
    g_AM_4950: Ta<f32>,
    g_BEND_4952: Ta<f32>,
    g_NZ_4953: Ta<f32>,
    g_x_5143: Cell<i64>,
    g_y_5144: Cell<i64>,
    g_i_5145: Cell<i64>,
    g_v_5147: Cell<f64>,
    g_F_5771: JC<Ta<u8>>,
    g_GM_5782: NMap<Ta<f32>>,
    g_PAL_5787: Arr<Arr<Arr<Arr<f64>>>>,
    g_PN_5788: Arr<Sym>,
    g_i9_5794: Cell<f64>,
    g_x9_5795: Cell<f64>,
    g_y9_5796: Cell<f64>,
    g_GF_5797: Ta<f32>,
    g_SF_5798: Ta<f32>,
    g_GK_5799: Ta<u8>,
    g_ORC_5800: Arr<[f64; 3]>,
    g_HIL_5801: Arr<f64>,
    g_CAPA_5806: Arr<f64>,
    g_CAPB_5807: Arr<f64>,
    g_RFN_5808: Arr<f64>,
    g_BK_5809: Arr<Arr<f64>>,
    g_TOP_5810: Arr<f64>,
    g_BOT_5811: Arr<f64>,
    g_RTOP_5812: Arr<f64>,
    g_FLW_5816: Arr<Arr<[f64; 3]>>,
    g_CUP_5817: Arr<[f64; 3]>,
    g_CUD_5818: Arr<[f64; 3]>,
    g_BUD_5819: Arr<[f64; 3]>,
    g_BAR_5820: Arr<[f64; 3]>,
    g_TW_5822: Arr<Arr<f64>>,
    g_FL_5823: Arr<Arr<f64>>,
    g_BKX_5825: Ta<i16>,
    g_BKY_5826: Ta<i16>,
    g_BKK_5827: Ta<u8>,
    g_BKF_5828: Ta<f32>,
    g_PH_5829: Ta<f32>,
    g_BIG_5830: Arr<Arr<[f64; 3]>>,
    g_CM_5833: R<S23>,
    g_FIRE_5836: [f64; 3],
    g_INKC_5837: Arr<f64>,
    g_WHT_5839: Arr<f64>,
    g_BIRDS_5840: Arr<Arr<Sym>>,
    g_BIRDC_5841: R<S30>,
    g_BIRD_5842: R<S31>,
    g_OWLC_5843: R<S30>,
    g_OWL_5844: R<S29>,
    g_S_5845: JC<R<S8>>,
    g_P_5846: JC<R<S21>>,
    g_w_5847: JC<Arr<f64>>,
    g_g_5848: JC<Arr<f64>>,
    g_r_5849: JC<Arr<f64>>,
    g_t_5850: Cell<f64>,
    g_dt_5851: Cell<f64>,
    g_pg_5852: Cell<f64>,
    g_T3_5853: Cell<f64>,
    g_wd_5854: Cell<f64>,
    g_wu_5855: Cell<f64>,
    g_wn_5856: Cell<f64>,
    g_sunV_5858: Cell<f64>,
    g_moonV_5859: Cell<f64>,
    g_dark_5860: Cell<f64>,
    g_GL_5861: Arr<R<S28>>,
    g_ik_5862: JC<Arr<f64>>,
    g_foam_5863: JC<Arr<f64>>,
    g_snow_5864: JC<Arr<f64>>,
    g_low_5865: JC<Arr<f64>>,
    g_WF_5866: Cell<f64>,
    g_MK9_5868: Arr<f64>,
    g_MV9_5869: Arr<Arr<f64>>,
    g_BR_5888: Arr<[f64; 5]>,
    g_ST_5889: Arr<[f64; 4]>,
    g_VAS_5896: Arr<[f64; 4]>,
    g_SHA_5898: Ta<u8>,
    g_DRP_5910: Arr<f64>,
    g_LVL_5919: Arr<f64>,
    g_WET_5920: Arr<f64>,
    g_FRZ_5921: Arr<f64>,
    g_PET_5922: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "plumgarden";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___L3_308: Ld::ld(r), g___L4_309: Ld::ld(r), g___c_314: Ld::ld(r), g___skip_316: Ld::ld(r), g___dur_317: Ld::ld(r), g___evd_318: Ld::ld(r), g_DATA_3704: Ld::ld(r), g_MAPS_3709: Ld::ld(r), g_NZ_3710: Ld::ld(r), g_C64_3711: Ld::ld(r), g_RAMP_3713: Ld::ld(r), g_GAP_3714: Ld::ld(r), g_BLT_3715: Ld::ld(r), g_PUL_3716: Ld::ld(r), g_PH_4949: Ld::ld(r), g_AM_4950: Ld::ld(r), g_BEND_4952: Ld::ld(r), g_NZ_4953: Ld::ld(r), g_x_5143: Ld::ld(r), g_y_5144: Ld::ld(r), g_i_5145: Ld::ld(r), g_v_5147: Ld::ld(r), g_F_5771: Ld::ld(r), g_GM_5782: Ld::ld(r), g_PAL_5787: Ld::ld(r), g_PN_5788: Ld::ld(r), g_i9_5794: Ld::ld(r), g_x9_5795: Ld::ld(r), g_y9_5796: Ld::ld(r), g_GF_5797: Ld::ld(r), g_SF_5798: Ld::ld(r), g_GK_5799: Ld::ld(r), g_ORC_5800: Ld::ld(r), g_HIL_5801: Ld::ld(r), g_CAPA_5806: Ld::ld(r), g_CAPB_5807: Ld::ld(r), g_RFN_5808: Ld::ld(r), g_BK_5809: Ld::ld(r), g_TOP_5810: Ld::ld(r), g_BOT_5811: Ld::ld(r), g_RTOP_5812: Ld::ld(r), g_FLW_5816: Ld::ld(r), g_CUP_5817: Ld::ld(r), g_CUD_5818: Ld::ld(r), g_BUD_5819: Ld::ld(r), g_BAR_5820: Ld::ld(r), g_TW_5822: Ld::ld(r), g_FL_5823: Ld::ld(r), g_BKX_5825: Ld::ld(r), g_BKY_5826: Ld::ld(r), g_BKK_5827: Ld::ld(r), g_BKF_5828: Ld::ld(r), g_PH_5829: Ld::ld(r), g_BIG_5830: Ld::ld(r), g_CM_5833: Ld::ld(r), g_FIRE_5836: Ld::ld(r), g_INKC_5837: Ld::ld(r), g_WHT_5839: Ld::ld(r), g_BIRDS_5840: Ld::ld(r), g_BIRDC_5841: Ld::ld(r), g_BIRD_5842: Ld::ld(r), g_OWLC_5843: Ld::ld(r), g_OWL_5844: Ld::ld(r), g_S_5845: Ld::ld(r), g_P_5846: Ld::ld(r), g_w_5847: Ld::ld(r), g_g_5848: Ld::ld(r), g_r_5849: Ld::ld(r), g_t_5850: Ld::ld(r), g_dt_5851: Ld::ld(r), g_pg_5852: Ld::ld(r), g_T3_5853: Ld::ld(r), g_wd_5854: Ld::ld(r), g_wu_5855: Ld::ld(r), g_wn_5856: Ld::ld(r), g_sunV_5858: Ld::ld(r), g_moonV_5859: Ld::ld(r), g_dark_5860: Ld::ld(r), g_GL_5861: Ld::ld(r), g_ik_5862: Ld::ld(r), g_foam_5863: Ld::ld(r), g_snow_5864: Ld::ld(r), g_low_5865: Ld::ld(r), g_WF_5866: Ld::ld(r), g_MK9_5868: Ld::ld(r), g_MV9_5869: Ld::ld(r), g_BR_5888: Ld::ld(r), g_ST_5889: Ld::ld(r), g_VAS_5896: Ld::ld(r), g_SHA_5898: Ld::ld(r), g_DRP_5910: Ld::ld(r), g_LVL_5919: Ld::ld(r), g_WET_5920: Ld::ld(r), g_FRZ_5921: Ld::ld(r), g_PET_5922: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_316.get(), self.g___dur_317.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_934(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_933(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
        self.call3(self.g___L3_308);
        self.call4(self.g___L4_309);
    }

    fn f_bit_593(&self, c_3776: i64, P_3766: &Ta<u16>, rng_3763: &Cell<i64>, code_3764: &Cell<f64>, B_3760: &Arr<f64>, at_3765: &Cell<i64>) -> i64 {
        let mut q_3777: i64 = 0;
        let mut b_3778: i64 = 0;
        let mut r_3779: i64 = 0;
        q_3777 = P_3766.geti(c_3776);
        b_3778 = (i64f(m::floor(((rng_3763.get() as f64) / 2048.0))) * q_3777);
        if (code_3764.get() < (b_3778 as f64)) {
            rng_3763.set(b_3778);;
            P_3766.seti(c_3776, (q_3777 + (i32i((2048 - q_3777)) >> (4 & 31))));;
            r_3779 = 0;;
        } else {
            code_3764.set((code_3764.get() - (b_3778 as f64)));;
            rng_3763.set((rng_3763.get() - b_3778));;
            P_3766.seti(c_3776, (q_3777 - (i32i(q_3777) >> (4 & 31))));;
            r_3779 = 1;;
        }
        'l1: while (rng_3763.get() < 16777216) {
            rng_3763.set((rng_3763.get() * 256));;
            code_3764.set(((code_3764.get() * 256.0) + { let t0 = B_3760.get({ let o_ = at_3765.get(); at_3765.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3779;
    }

    fn f_sym_594(&self, c_3780: i64, n_3781: i64, P_3766: &Ta<u16>, rng_3763: &Cell<i64>, code_3764: &Cell<f64>, B_3760: &Arr<f64>, at_3765: &Cell<i64>) -> i64 {
        let mut m_3782: i64 = 0;
        let mut i_3783: i64 = 0;
        m_3782 = 1;
        i_3783 = 0;;
        'l1: while (i_3783 < n_3781) {
            m_3782 = (i32i(i32i(i32i(m_3782) << (1 & 31))) | i32i(self.f_bit_593((c_3780 + m_3782), &P_3766, &rng_3763, &code_3764, &B_3760, &at_3765)));;
            i_3783 = i_3783 + 1;
        }
        return (m_3782 - i32i(i32i(1) << (n_3781 & 31)));
    }

    fn f_open_592(&self, n_3754: f64) -> R<S3> {
        let mut s_3755: Sym = Sym(0);
        let mut L_3756: NMap<f64> = <NMap<f64>>::u();
        let mut i_3757: i64 = 0;
        let mut x_3758: i64 = 0;
        let mut y_3759: i64 = 0;
        let mut B_3760: Arr<f64> = <Arr<f64>>::u();
        let mut v_3761: i64 = 0;
        let mut k_3762: i64 = 0;
        let rng_3763 = Cell::new(0);
        let code_3764 = Cell::new(f64::NAN);
        let at_3765 = Cell::new(0);
        let mut P_3766: Ta<u16> = <Ta<u16>>::u();
        let mut A_3767: Ta<u8> = <Ta<u8>>::u();
        let mut H_3768: Ta<u8> = <Ta<u8>>::u();
        let mut U_3769: Ta<u8> = <Ta<u8>>::u();
        let mut l_3770: i64 = 0;
        let mut u_3771: i64 = 0;
        let mut p_3772: i64 = 0;
        let mut a_3773: i64 = 0;
        let mut k_2_7786: i64 = 0;
        let mut k_3_7787: i64 = 0;
        let mut k_4_7788: i64 = 0;
        let mut i_2_7789: i64 = 0;
        let mut i_3_7790: i64 = 0;
        let mut i_4_7791: i64 = 0;
        let mut p_2_7796: i64 = 0;
        if self.g_MAPS_3709.getf(n_3754).some() {
            return self.g_MAPS_3709.getf(n_3754);
        }
        s_3755 = self.g_DATA_3704.atf(n_3754).b_.get();
        L_3756 = <NMap<f64>>::of();
        B_3760 = Arr::<f64>::of(vec![]);
        v_3761 = 0;
        k_3762 = 0;
        rng_3763.set(4294967295);
        code_3764.set(0.0);
        at_3765.set(1);
        P_3766 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3767 = Ta::<u8>::new(((148 * 40) as f64));
        H_3768 = Ta::<u8>::new(((148 * 40) as f64));
        U_3769 = Ta::<u8>::new(((148 * 40) as f64));
        i_3757 = 0;;
        'l1: while (i_3757 < 64) {
            L_3756.set((self.st.char_at(self.g_C64_3711, (i_3757 as f64)).0 as f64), (i_3757 as f64));;
            i_3757 = i_3757 + 1;
        }
        i_2_7789 = 0;;
        'l2: while (i_2_7789 < self.st.len(s_3755)) {
            v_3761 = (i32i(i32i(i32i(v_3761) << (6 & 31))) | i32f(L_3756.get((self.st.char_at(s_3755, (i_2_7789 as f64)).0 as f64))));;
            k_3762 = (k_3762 + 6);;
            if (k_3762 >= 8) {
                k_3762 = (k_3762 - 8);;
                let _ = B_3760.push(((i32i((i32i(v_3761) >> (k_3762 & 31))) & i32i(255)) as f64));
                v_3761 = (i32i(v_3761) & i32i((i32i(i32i(1) << (k_3762 & 31)) - 1)));;
            }
            i_2_7789 = i_2_7789 + 1;
        }
        i_3_7790 = 0;;
        'l3: while (i_3_7790 < 4) {
            code_3764.set(((code_3764.get() * 256.0) + { let t0 = B_3760.get({ let o_ = at_3765.get(); at_3765.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7790 = i_3_7790 + 1;
        }
        y_3759 = 0;;
        'l4: while (y_3759 < 40) {
            x_3758 = 0;;
            'l5: while (x_3758 < 148) {
                'c5: {
                    i_4_7791 = ((y_3759 * 148) + x_3758);;
                    l_3770 = (if (x_3758 != 0) { (i_4_7791 - 1) } else { (-1) });;
                    u_3771 = (if (y_3759 != 0) { (i_4_7791 - 148) } else { (-1) });;
                    a_3773 = { let t1 = i_4_7791; let t2 = self.f_sym_594((((((if (l_3770 < 0) { 0 } else { A_3767.geti(l_3770) }) * 16) + ((if (u_3771 < 0) { 0 } else { A_3767.geti(u_3771) }) * 4)) + (if ((u_3771 < 0) || (x_3758 == (148 - 1))) { 0 } else { A_3767.geti((u_3771 + 1)) })) * 4), 2, &P_3766, &rng_3763, &code_3764, &B_3760, &at_3765); A_3767.seti(t1, t2); t2 };;
                    if !(a_3773 != 0) {
                        if (l_3770 >= 0) {
                            H_3768.seti(i_4_7791, H_3768.geti(l_3770));;
                            U_3769.seti(i_4_7791, U_3769.geti(l_3770));;
                        }
                        break 'c5;
                    }
                    p_3772 = (if ((l_3770 < 0) || !(A_3767.geti(l_3770) != 0)) { (if (u_3771 < 0) { 0 } else { H_3768.geti(u_3771) }) } else { (if ((u_3771 < 0) || !(A_3767.geti(u_3771) != 0)) { H_3768.geti(l_3770) } else { (i32i(((H_3768.geti(l_3770) + H_3768.geti(u_3771)) + 1)) >> (1 & 31)) }) });;
                    k_2_7786 = (if ((l_3770 < 0) || (u_3771 < 0)) { 0 } else { 3.min((H_3768.geti(l_3770) - H_3768.geti(u_3771)).abs()) });;
                    { let t3 = i_4_7791; let t4 = self.f_sym_594((1024 + (((p_3772 * 4) + k_2_7786) * 16)), 4, &P_3766, &rng_3763, &code_3764, &B_3760, &at_3765); H_3768.seti(t3, t4); };
                    k_3_7787 = (H_3768.geti(i_4_7791) - p_3772);;
                    k_4_7788 = (if (k_3_7787 < (-1)) { 0 } else { (if (k_3_7787 < 0) { 1 } else { (if (k_3_7787 == 0) { 2 } else { (if (k_3_7787 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7796 = (if ((l_3770 < 0) || !(A_3767.geti(l_3770) != 0)) { (if (u_3771 < 0) { 0 } else { U_3769.geti(u_3771) }) } else { (if ((u_3771 < 0) || !(A_3767.geti(u_3771) != 0)) { U_3769.geti(l_3770) } else { (i32i(((U_3769.geti(l_3770) + U_3769.geti(u_3771)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7791; let t6 = self.f_sym_594((4096 + (((p_2_7796 * 5) + k_4_7788) * 16)), 4, &P_3766, &rng_3763, &code_3764, &B_3760, &at_3765); U_3769.seti(t5, t6); };
                }
                x_3758 = x_3758 + 1;
            }
            y_3759 = y_3759 + 1;
        }
        return { let t7 = n_3754; let t8 = R::new(S3 { A_: JC::new(A_3767.clone()), H_: JC::new(H_3768.clone()), U_: JC::new(U_3769.clone()) }); self.g_MAPS_3709.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4018: i64 = 0;
        i_4018 = 0;
        'l1: while (i_4018 < 11) {
            let _ = self.f_open_592((i_4018 as f64));
            i_4018 = i_4018 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1428: &R<S0>, c_1429: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1428.clone()), tod_: Cell::new(o_1428.tod_.get()), day_: Cell::new((o_1428.tod_.get() == Sym(130))), dusk_: Cell::new((o_1428.tod_.get() == Sym(131))), night_: Cell::new((o_1428.tod_.get() == Sym(132))), wx_: Cell::new(o_1428.wx_.get()), wind_: Cell::new(o_1428.wind_.get()), haze_: Cell::new(o_1428.haze_.get()), lights_: Cell::new(o_1428.lights_.get()), rain_: Cell::new(((o_1428.wx_.get() == Sym(133)) || (o_1428.wx_.get() == Sym(134)))), snow_: Cell::new((o_1428.wx_.get() == Sym(135))), storm_: Cell::new((o_1428.wx_.get() == Sym(134))), clear_: Cell::new((o_1428.wx_.get() == Sym(136))), t_: Cell::new(c_1429.t_.get()), dt_: Cell::new({ let t0 = c_1429.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1428.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_370: i64, y_371: i64, w_372: i64, h_373: i64) {
        self.g_clip_6.x0_.set((0.max(x_370) as f64));;
        self.g_clip_6.y0_.set((0.max(y_371) as f64));;
        self.g_clip_6.x1_.set((128.min((x_370 + w_372)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_371 + h_373)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_325: f64, a_326: i64, b_327: i64) -> f64 {
        return (if (v_325 < (a_326 as f64)) { (a_326 as f64) } else { (if (v_325 > (b_327 as f64)) { (b_327 as f64) } else { v_325 }) });
    }

    fn f_C_1(&self, h_322: [f64; 3]) -> [f64; 3] {
        let mut c_323: f64 = f64::NAN;
        let mut v_324: f64 = f64::NAN;
        return h_322;
    }

    fn f_lin9_6(&self, v_336: f64) -> f64 {
        let mut v_336 = v_336;
        v_336 = (v_336 / 255.0);;
        return (if (v_336 <= 0.04045) { (v_336 / 12.92) } else { m::pow(((v_336 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_342: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_342 >= 0.0) && (v_342 <= 255.0)) && (v_342 == (i64f(m::floor(v_342)) as f64))) { l_g_LIN9_17.getf(v_342) } else { self.f_lin9_6(v_342) });
    }

    fn f_toLab_11(&self, c_346: [f64; 3]) -> [f64; 3] {
        let mut r_347: f64 = f64::NAN;
        let mut g_348: f64 = f64::NAN;
        let mut b_349: f64 = f64::NAN;
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut c_2_6640: [f64; 3] = <[f64; 3]>::u();
        c_2_6640 = self.f_C_1(c_346);;
        r_347 = self.f_lin_9(c_2_6640[0]);
        g_348 = self.f_lin_9(c_2_6640[1]);
        b_349 = self.f_lin_9(c_2_6640[2]);
        l_350 = m::cbrt((((0.4122214708 * r_347) + (0.5363325363 * g_348)) + (0.0514459929 * b_349)));
        m_351 = m::cbrt((((0.2119034982 * r_347) + (0.6806995451 * g_348)) + (0.1073969566 * b_349)));
        s_352 = m::cbrt((((0.0883024619 * r_347) + (0.2817188376 * g_348)) + (0.6299787005 * b_349)));
        return [(((0.2104542553 * l_350) + (0.793617785 * m_351)) - (0.0040720468 * s_352)), (((1.9779984951 * l_350) - (2.428592205 * m_351)) + (0.4505937099 * s_352)), (((0.0259040371 * l_350) + (0.7827717662 * m_351)) - (0.808675766 * s_352))];
    }

    fn f_labOf_13(&self, h_357: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_357);
    }

    fn f_dlin_10(&self, v_343: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_344: i64 = 0;
        let mut i_345: i64 = 0;
        a_344 = 0;
        i_345 = 128;;
        'l1: while (i_345 >= 1) {
            if (v_343 >= l_g_DLI9_18.get(((a_344 + i_345) - 1))) {
                a_344 = (a_344 + i_345);;
            }
            i_345 = (i32i(i_345) >> (1 & 31));;
        }
        return a_344;
    }

    fn f_fromLab_12(&self, L_353: [f64; 3]) -> [f64; 3] {
        let mut l_354: f64 = f64::NAN;
        let mut m_355: f64 = f64::NAN;
        let mut s_356: f64 = f64::NAN;
        let mut l_2_6641: f64 = f64::NAN;
        let mut m_2_6642: f64 = f64::NAN;
        let mut s_2_6643: f64 = f64::NAN;
        l_354 = ((L_353[0] + (0.3963377774 * L_353[1])) + (0.2158037573 * L_353[2]));
        m_355 = ((L_353[0] - (0.1055613458 * L_353[1])) - (0.0638541728 * L_353[2]));
        s_356 = ((L_353[0] - (0.0894841775 * L_353[1])) - (1.291485548 * L_353[2]));
        l_2_6641 = ((l_354 * l_354) * l_354);;
        m_2_6642 = ((m_355 * m_355) * m_355);;
        s_2_6643 = ((s_356 * s_356) * s_356);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6641) - (3.3077115913 * m_2_6642)) + (0.2309699292 * s_2_6643))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6641) + (2.6097574011 * m_2_6642)) - (0.3413193965 * s_2_6643))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6641) - (0.7034186147 * m_2_6642)) + (1.707614701 * s_2_6643))) as f64)];
    }

    fn f_mixLab_14(&self, a_358: [f64; 3], b_359: [f64; 3], t_360: f64) -> [f64; 3] {
        let mut A_361: [f64; 3] = <[f64; 3]>::u();
        let mut B_362: [f64; 3] = <[f64; 3]>::u();
        A_361 = self.f_labOf_13(a_358);
        B_362 = self.f_labOf_13(b_359);
        return self.f_fromLab_12([(A_361[0] + ((B_362[0] - A_361[0]) * t_360)), (A_361[1] + ((B_362[1] - A_361[1]) * t_360)), (A_361[2] + ((B_362[2] - A_361[2]) * t_360))]);
    }

    fn f_skyAt_75(&self, el_722: f64) -> Arr<[f64; 3]> {
        let mut k_723: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_724: i64 = 0;
        let mut t_725: f64 = f64::NAN;
        k_723 = self.g_SKY_KEYS_85.clone();
        if (el_722 <= k_723.at(0).e_.get()) {
            return k_723.at(0).c_.get();
        }
        if (el_722 >= k_723.at((k_723.len() - 1)).e_.get()) {
            return k_723.at((k_723.len() - 1)).c_.get();
        }
        i_724 = 1;;
        'l1: while (i_724 < k_723.len()) {
            if (el_722 <= k_723.at(i_724).e_.get()) {
                t_725 = ((el_722 - k_723.at((i_724 - 1)).e_.get()) / (k_723.at(i_724).e_.get() - k_723.at((i_724 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_726: f64 = b0_;         return self.f_mixLab_14(k_723.at((i_724 - 1)).c_.r().getf(n_726), k_723.at(i_724).c_.r().getf(n_726), t_725);
 });
            }
            i_724 = i_724 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_820: &R<S9>, o_821: &R<S0>) -> R<S12> {
        let mut s_822: R<S7> = <R<S7>>::u();
        let mut T_823: R<S13> = <R<S13>>::u();
        let mut dt_824: f64 = f64::NAN;
        let mut t_825: f64 = f64::NAN;
        let mut storm_826: bool = false;
        let mut kk_827: f64 = f64::NAN;
        let mut wf_828: f64 = f64::NAN;
        let mut el_829: f64 = f64::NAN;
        s_822 = c_820.st_.r().wk_.get();
        if !s_822.clone().some() {
            s_822 = { let t0 = c_820.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_821.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_821.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_821.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_823 = { let t2 = self.g_TOD_84.dg(o_821.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_824 = m::min(0.1, { let t3 = c_820.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_825 = c_820.t_.get();
        storm_826 = (o_821.wx_.get() == Sym(134));
        if (s_822.el_.get().is_nan()) {
            s_822.el_.set(T_823.el_.get());;
            s_822.bx_.set(T_823.bx_.get());;
            s_822.by_.set(T_823.by_.get());;
        }
        kk_827 = (1.0 - m::exp(((-dt_824) * 1.3)));
        {  let t4 = s_822.el_.get(); let t5 = (t4 + ((T_823.el_.get() - s_822.el_.get()) * kk_827)); s_822.el_.set(t5);  };
        {  let t6 = s_822.bx_.get(); let t7 = (t6 + ((T_823.bx_.get() - s_822.bx_.get()) * kk_827)); s_822.bx_.set(t7);  };
        {  let t8 = s_822.by_.get(); let t9 = (t8 + ((T_823.by_.get() - s_822.by_.get()) * kk_827)); s_822.by_.set(t9);  };
        {  let t10 = s_822.wind_.get(); let t11 = (t10 + ((o_821.wind_.get() - s_822.wind_.get()) * (1.0 - m::exp(((-dt_824) * 0.8))))); s_822.wind_.set(t11);  };
        wf_828 = (s_822.wind_.get() / 40.0);
        {  let t12 = s_822.dr_.get(); let t13 = (t12 + (dt_824 * (0.9 + (s_822.wind_.get() * 0.35)))); s_822.dr_.set(t13);  };
        {  let t14 = s_822.sw_.get(); let t15 = (t14 + (dt_824 * (0.7 + (wf_828 * 3.0)))); s_822.sw_.set(t15);  };
        if (storm_826 && (self.rng.next() < (dt_824 * 0.45))) {
            s_822.fl_.set(1.0);;
            s_822.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_822.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_822.fl_.set(m::max(0.0, (s_822.fl_.get() - (dt_824 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_822.sa_.get() + (dt_824 * (if (o_821.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_821.wx_.get() == Sym(133)) || storm_826) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_822.sa_.set(t16); };
        el_829 = s_822.el_.get();
        return { let t17: f64 = t_825; let t18: f64 = dt_824; let t19: R<S7> = s_822.clone(); let t20: f64 = el_829; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_829); let t22: f64 = self.f_clamp_2(((el_829 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_822.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_822.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_829 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_829) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_829 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_822.wind_.get(); let t29: f64 = wf_828; let t30: f64 = s_822.dr_.get(); let t31: f64 = s_822.sw_.get(); let t32: f64 = s_822.fl_.get(); let t33: Sym = o_821.wx_.get(); let t34: bool = ((o_821.wx_.get() == Sym(133)) || storm_826); let t35: bool = (o_821.wx_.get() == Sym(135)); let t36: bool = storm_826; let t37: bool = (o_821.wx_.get() != Sym(136)); let t38: bool = o_821.lights_.get(); let t39: f64 = o_821.haze_.get(); let t40: Sym = o_821.future_.get(); let t41: f64 = s_822.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_926(&self, n_6573: f64) -> Arr<f64> {
        let mut o_6574: Arr<f64> = <Arr<f64>>::u();
        let mut i_6575: i64 = 0;
        o_6574 = Arr::<f64>::of(vec![]);
        i_6575 = 0;;
        'l1: while (i_6575 < 12) {
            let _ = o_6574.push(((if ((i_6575 as f64) == n_6573) { 1 } else { 0 }) as f64));
            i_6575 = i_6575 + 1;
        }
        return o_6574.clone();
    }

    fn f_clamp_828_0(&self, v_5925: f64, a_5926: i64, b_5927: i64) -> f64 {
        return (if (v_5925 < (a_5926 as f64)) { (a_5926 as f64) } else { (if (v_5925 > (b_5927 as f64)) { (b_5927 as f64) } else { v_5925 }) });
    }

    fn f_sm_830_0(&self, p_5931: i64, a_5932: i64, b_5933: i64) -> f64 {
        let mut t_5934: f64 = f64::NAN;
        t_5934 = self.f_clamp_828_0((((p_5931 - a_5932) as f64) / ((b_5933 - a_5932) as f64)), 0, 1);
        return ((t_5934 * t_5934) * (3.0 - (2.0 * t_5934)));
    }

    fn f_LAMPS_928(&self) -> [f64; 3] {
        return (if (self.g_T3_5853.get() > 0.0) { [1.0, 0.0, 1.0] } else { (if (self.g_pg_5852.get() == 4.0) { [1.0, 0.0, 0.75] } else { (if ((self.g_pg_5852.get() == 11.0) || (self.g_pg_5852.get() == 6.0)) { [0.0, 0.0, 1.0] } else { (if ((self.g_pg_5852.get() == 5.0) || (self.g_pg_5852.get() == 8.0)) { [0.0, 0.0, 0.7] } else { [0.0, 0.0, 0.0] }) }) }) });
    }

    fn f_hs_831_0(&self, n_5935: f64) -> f64 {
        let mut n_2_8810: f64 = f64::NAN;
        n_2_8810 = (m::sin(((n_5935 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8810 - (i64f(m::floor(n_2_8810)) as f64));
    }

    fn f_hs_831_1(&self, n_5935: i64) -> f64 {
        let mut n_2_8810: f64 = f64::NAN;
        n_2_8810 = (m::sin((((n_5935 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8810 - (i64f(m::floor(n_2_8810)) as f64));
    }

    fn f_share_923(&self, v_6568: &Arr<f64>) -> Arr<f64> {
        let mut z_6569: f64 = f64::NAN;
        let mut o_6570: Arr<f64> = <Arr<f64>>::u();
        z_6569 = 0.0;
        o_6570 = v_6568.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6571: f64 = b0_;         let mut q_2_9215: f64 = f64::NAN;
        q_2_9215 = (if (q_6571 < 0.005) { 0.0 } else { ((q_6571 * q_6571) * (3.0 - (2.0 * q_6571))) });;
        z_6569 = (z_6569 + q_2_9215);;
        return q_2_9215;
 });
        return o_6570.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6572: f64 = b0_;         return (q_6572 / z_6569);
 });
    }

    fn f_mx_832(&self, a_5936: &Arr<f64>, b_5937: &Arr<f64>, t_5938: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5936.get(0) + ((b_5937.get(0) - a_5936.get(0)) * t_5938)), (a_5936.get(1) + ((b_5937.get(1) - a_5936.get(1)) * t_5938)), (a_5936.get(2) + ((b_5937.get(2) - a_5936.get(2)) * t_5938))]);
    }

    fn f_by_879(&self, A_6171: &Arr<f64>) -> f64 {
        let mut z_6172: f64 = f64::NAN;
        let mut i_6173: i64 = 0;
        z_6172 = 0.0;
        i_6173 = 0;
        'l1: while (i_6173 < 12) {
            z_6172 = (z_6172 + (A_6171.get(i_6173) * self.g_w_5847.r().get(i_6173)));;
            i_6173 = i_6173 + 1;
        }
        return z_6172;
    }

    fn f_clamp_828_1(&self, v_5925: f64, a_5926: f64, b_5927: f64) -> f64 {
        return (if (v_5925 < a_5926) { a_5926 } else { (if (v_5925 > b_5927) { b_5927 } else { v_5925 }) });
    }

    fn f_to_880_0(&self, key_6174: Sym, v_6175: f64, sp_6176: f64) -> f64 {
        { let t0 = self.g_S_5845.get(); let t1 = key_6174; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1((v_6175 - self.g_S_5845.r().dg(key_6174)), ((-sp_6176) * self.g_dt_5851.get()), (sp_6176 * self.g_dt_5851.get()))); t0.ds(t1, t3);  };
        return self.g_S_5845.r().dg(key_6174);
    }

    fn f_to_880_1(&self, key_6174: Sym, v_6175: i64, sp_6176: f64) -> f64 {
        { let t0 = self.g_S_5845.get(); let t1 = key_6174; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1(((v_6175 as f64) - self.g_S_5845.r().dg(key_6174)), ((-sp_6176) * self.g_dt_5851.get()), (sp_6176 * self.g_dt_5851.get()))); t0.ds(t1, t3);  };
        return self.g_S_5845.r().dg(key_6174);
    }

    fn f_begin_927(&self, c_6576: &R<S9>, o_6577: &R<S0>) {
        let mut k_6578: R<S12> = <R<S12>>::u();
        let mut i_6579: i64 = 0;
        let mut a_6580: [f64; 3] = <[f64; 3]>::u();
        let mut n_6581: f64 = f64::NAN;
        let mut j_6582: i64 = 0;
        let mut h_6583: i64 = 0;
        let mut u_6584: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6586: f64 = f64::NAN;
        let mut c1_6587: f64 = f64::NAN;
        let mut c2_6588: f64 = f64::NAN;
        let mut i_2_9216: i64 = 0;
        let mut i_3_9217: i64 = 0;
        let mut i_4_9218: i64 = 0;
        let mut i_6_9220: i64 = 0;
        let mut i_7_9221: i64 = 0;
        let mut i_8_9222: i64 = 0;
        let mut i_9_9223: i64 = 0;
        let mut i_10_9224: i64 = 0;
        let mut a_2_9225: f64 = f64::NAN;
        let mut a_4_9227: Arr<f64> = <Arr<f64>>::u();
        let mut n_3_9233: [f64; 3] = <[f64; 3]>::u();
        let mut u_3_9235: i64 = 0;
        k_6578 = self.f_wk_88(&c_6576, &o_6577);
        self.g_S_5845.set(c_6576.st_.r().plg_.get());;
        self.g_F_5771.set(self.g_fb_5.clone());;
        self.g_dt_5851.set(k_6578.dt_.get());;
        self.g_GL_5861.set_len(0.0);
        self.g_MK9_5868.set_len(0.0);
        self.g_MV9_5869.set_len(0.0);
        self.g_pg_5852.set(({ let t0: f64 = 0.0; let t1: f64 = 1.0; let t2: f64 = 2.0; let t3: f64 = 3.0; let t4: f64 = 4.0; let t5: f64 = 5.0; let t6: f64 = 6.0; let t7: f64 = 7.0; let t8: f64 = 8.0; let t9: f64 = 9.0; let t10: f64 = 10.0; let t11: f64 = 11.0; R::new(S16 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11)], x: Default::default() }) }).dg(o_6577.page_.get()));;
        if (self.g_pg_5852.get().is_nan()) {
            self.g_pg_5852.set(((if (o_6577.wx_.get() == Sym(134)) { 11 } else { (if (o_6577.wx_.get() == Sym(133)) { 5 } else { (if (o_6577.wx_.get() == Sym(135)) { 9 } else { (if (o_6577.wind_.get() >= ((if (self.g_S_5845.get().some() && (self.g_S_5845.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6577.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5853.set(((if (o_6577.tod_.get() == Sym(132)) { 2 } else { (if (o_6577.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        if !self.g_S_5845.get().some() {
            self.g_S_5845.set({ let t12 = c_6576.st_.get(); let t13 = { let t14: Arr<f64> = self.f_one_926(self.g_pg_5852.get()); let t15: Arr<f64> = self.f_one_926(self.g_pg_5852.get()); let t16: Arr<f64> = self.f_one_926(self.g_pg_5852.get()); let t17: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t18: f64 = self.g_pg_5852.get(); let t19: f64 = self.g_T3_5853.get(); let t20: f64 = 99.0; let t21: f64 = 99.0; let t22: f64 = 0.0; let t23: f64 = 1.0; let t24: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t25: Arr<f64> = Arr::<f64>::of(vec![]); let t26: f64 = vgf(&([-20.0, 31.0, 46.0]), self.g_T3_5853.get()); let t27: f64 = vgf(&([-14.0, -14.0, 7.0]), self.g_T3_5853.get()); let t28: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t29: f64 = self.g_LVL_5919.getf(self.g_pg_5852.get()); let t30: f64 = ((if (self.g_pg_5852.get() == 9.0) { 1 } else { 0 }) as f64); let t31: f64 = ((if (self.g_pg_5852.get() == 8.0) { 1 } else { 0 }) as f64); let t32: f64 = (if (self.g_pg_5852.get() == 7.0) { 0.8 } else { 0.0 }); let t33: f64 = self.g_WET_5920.getf(self.g_pg_5852.get()); let t34: f64 = self.g_FRZ_5921.getf(self.g_pg_5852.get()); let t35: f64 = self.g_PET_5922.getf(self.g_pg_5852.get()); let t36: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t37: f64 = 0.0; let t38: f64 = 1e-9; let t39: f64 = 6.0; let t40: f64 = 9.0; let t41: R<S17> = R::new(S17 { f_: Cell::new(0.55), p_: Cell::new(0.0), t_: Cell::new(1e-9), a_: Cell::new((-0.42)), v_: Cell::new(1e-9), b_: Cell::new(0.0), k_: Cell::new((9.0 + 1e-9)) }); let t42: f64 = ((if (self.g_pg_5852.get() == 11.0) { 1 } else { 0 }) as f64); let t43: f64 = 1.0; let t44: f64 = 0.0; let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t48: NMap<f64> = <NMap<f64>>::of(); let t49: f64 = 30.0; let t50: f64 = 40.0; let t51: f64 = 1.6; let t52: f64 = 9.0; let t53: f64 = 6.0; let t54: f64 = 0.0; let t55: f64 = 0.0; let t56: f64 = 0.6; let t57: f64 = 0.0; let t58: f64 = 1.0; let t59: f64 = 0.5; let t60: Arr<[f64; 6]> = Arr::<[f64; 6]>::of(vec![]); let t61: Arr<f64> = Arr::<f64>::of(vec![]); let t62: Arr<[f64; 2]> = Arr::<[f64; 2]>::of(vec![]); let t63: f64 = 1.0; let t64: Arr<R<S18>> = Arr::<R<S18>>::of(vec![]); let t65: f64 = 0.0; let t66: f64 = 1.0; let t67: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t68: f64 = 0.0; let t69: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t70: Arr<f64> = Arr::<f64>::of(vec![44.0, 0.0, 0.0, 20.0]); let t71: f64 = 0.0; let t72: R<S19> = R::new(S19 { k_: Cell::new((if (self.g_BIRDS_5840.atf(self.g_T3_5853.get()).getf(self.g_pg_5852.get()) == Sym(138)) { Sym(138) } else { (if (self.g_BIRDS_5840.atf(self.g_T3_5853.get()).getf(self.g_pg_5852.get()) == Sym(47)) { Sym(1) } else { Sym(139) }) })), st_: Cell::new(Sym(140)), x_: Cell::new(((if (self.g_BIRDS_5840.atf(self.g_T3_5853.get()).getf(self.g_pg_5852.get()) == Sym(138)) { 79 } else { (if (self.g_BIRDS_5840.atf(self.g_T3_5853.get()).getf(self.g_pg_5852.get()) == Sym(141)) { 61 } else { 65 }) }) as f64)), x0_: Cell::new(0.0), u_: Cell::new(1.0), tm_: Cell::new(0.0), hp_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN) }); R::new(S8 { d: [Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t26), Cell::new(t27), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t54), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t58), Cell::new(t59), Cell::new(t63), Cell::new(t65), Cell::new(t66), Cell::new(t68), Cell::new(t71)], x: Default::default(), v_: JC::new(t14), g_: JC::new(t15), r_: JC::new(t16), hv_: JC::new(t17), bg_: JC::new(t24), fgx_: JC::new(t25), lamp_: JC::new(t28), rg_: JC::new(t36), kn_: JC::new(t41), DF_: JC::new(t47), LV_: JC::new(t48), tw_: JC::new(t60), fo_: JC::new(t61), op_: JC::new(t62), pt_: JC::new(t64), ly_: JC::new(t67), fp_: JC::new(t69), sl_: JC::new(t70), bird_: JC::new(t72), sfr_: JC::new(<R<S20>>::u()) }) }; t12.plg_.set(t13.clone()); t13 });;
            self.g_S_5845.r().hv_.r().setf(self.g_T3_5853.get(), 1.0);;
            i_6579 = 0;;
            'l1: while (i_6579 < 128) {
                let _ = (self.g_S_5845.r().fgx_.get()).push(self.f_sm_830_0(i_6579, 24, 104));
                i_6579 = i_6579 + 1;
            }
            a_6580 = self.f_LAMPS_928();;
            self.g_S_5845.r().lamp_.set(Arr::<f64>::of(vec![a_6580[0], a_6580[1], a_6580[2]]));;
            i_2_9216 = 0;;
            'l2: while (i_2_9216 < 64) {
                let _ = (self.g_S_5845.r().ly_.get()).push(Arr::<f64>::of(vec![(i64f(m::floor((self.f_hs_831_0(((i_2_9216 as f64) * 3.1)) * 126.0))) as f64), (i64f(m::floor((49.0 + (self.f_hs_831_0(((i_2_9216 as f64) * 7.3)) * 14.0)))) as f64), ((if (self.f_hs_831_0(((i_2_9216 as f64) * 2.2)) < (Arr::<f64>::of(vec![0.75, 0.7, 0.5, 0.9, 0.8, 0.8, 0.5, 1.0, 0.5, 0.0, 0.8, 0.8])).getf(self.g_pg_5852.get())) { 1 } else { 0 }) as f64)]));
                i_2_9216 = i_2_9216 + 1;
            }
            i_3_9217 = 0;;
            'l3: while ((i_3_9217 as f64) < (Arr::<f64>::of(vec![44.0, 38.0, 26.0, 48.0, 32.0, 24.0, 8.0, 26.0, 12.0, 4.0, 42.0, 10.0])).getf(self.g_pg_5852.get())) {
                a_2_9225 = (2.0 + (29.0 * m::pow(self.f_hs_831_0(((i_3_9217 as f64) * 5.1)), 0.9)));;
                let _ = (self.g_S_5845.r().fp_.get()).push(Arr::<f64>::of(vec![((a_2_9225 * 0.16) + (((i_3_9217 % 2) as f64) * 3.141592653589793)), a_2_9225, ((i_3_9217 % 2) as f64), self.f_hs_831_0(((i_3_9217 as f64) * 9.1))]));
                i_3_9217 = i_3_9217 + 1;
            }
            i_4_9218 = 0;;
            'l4: while (i_4_9218 < 14) {
                let _ = (self.g_S_5845.r().pt_.get()).push({ let t73: f64 = (self.f_hs_831_0(((i_4_9218 as f64) * 3.3)) * 128.0); let t74: f64 = (10.0 + (self.f_hs_831_0(((i_4_9218 as f64) * 5.7)) * 40.0)); let t75: f64 = 4.0; let t76: f64 = (self.f_hs_831_1(i_4_9218) * 9.0); let t77: f64 = (50.0 + (self.f_hs_831_0(((i_4_9218 as f64) * 7.7)) * 12.0)); let t78: f64 = ((i_4_9218 % 6) as f64); R::new(S18 { x_: Cell::new(t73), y_: Cell::new(t74), vy_: Cell::new(t75), a_: Cell::new(t76), z_: Cell::new(t77), n_: Cell::new(t78) }) });
                i_4_9218 = i_4_9218 + 1;
            }
        }
        { let t79 = self.g_S_5845.get(); let t80 = t79.d[4].get(); let t81 = (t80 + self.g_dt_5851.get()); t79.d[4].set(t81);  };
        { let t82 = self.g_S_5845.get(); let t83 = t82.d[5].get(); let n_ = t83 + 1.0; t82.d[5].set(n_);  };
        self.g_t_5850.set(self.g_S_5845.r().d[4].get());;
        if !same(self.g_S_5845.r().d[0].get(), self.g_pg_5852.get()) {
            self.g_S_5845.r().d[23].set(((if (((self.g_S_5845.r().d[0].get() >= 5.0) && (self.g_S_5845.r().d[0].get() <= 8.0)) && (self.g_pg_5852.get() < 4.0)) { 1 } else { 0 }) as f64));;
            self.g_S_5845.r().d[2].set(0.0);;
            self.g_S_5845.r().d[22].set(0.0);;
        }
        if (!same(self.g_S_5845.r().d[0].get(), self.g_pg_5852.get()) || !same(self.g_S_5845.r().d[1].get(), self.g_T3_5853.get())) {
            self.g_S_5845.r().d[3].set(0.0);;
        }
        { let t84 = self.g_S_5845.get(); let t85 = t84.d[2].get(); let t86 = (t85 + self.g_dt_5851.get()); t84.d[2].set(t86);  };
        { let t87 = self.g_S_5845.get(); let t88 = t87.d[3].get(); let t89 = (t88 + self.g_dt_5851.get()); t87.d[3].set(t89);  };
        { let t90 = self.g_S_5845.get(); let t91 = t90.d[22].get(); let t92 = (t91 + self.g_dt_5851.get()); t90.d[22].set(t92);  };
        self.g_S_5845.r().d[0].set(self.g_pg_5852.get());;
        self.g_S_5845.r().d[1].set(self.g_T3_5853.get());;
        i_6_9220 = 0;;
        'l5: while (i_6_9220 < 12) {
            { let t93 = (self.g_S_5845.r().v_.get()); let t94 = i_6_9220; let t95 = t93.get(t94); let t96 = (t95 + ((((if ((i_6_9220 as f64) == self.g_pg_5852.get()) { 1 } else { 0 }) as f64) - self.g_S_5845.r().v_.r().get(i_6_9220)) * (1.0 - m::exp(((-self.g_dt_5851.get()) * 0.27))))); t93.set(t94, t96);  };
            { let t97 = (self.g_S_5845.r().g_.get()); let t98 = i_6_9220; let t99 = t97.get(t98); let t100 = (t99 + ((self.g_S_5845.r().v_.r().get(i_6_9220) - self.g_S_5845.r().g_.r().get(i_6_9220)) * (1.0 - m::exp(((-self.g_dt_5851.get()) * 0.4))))); t97.set(t98, t100);  };
            { let t101 = (self.g_S_5845.r().r_.get()); let t102 = i_6_9220; let t103 = self.f_clamp_828_0((self.g_S_5845.r().r_.r().get(i_6_9220) + (if ((i_6_9220 as f64) == self.g_pg_5852.get()) { (if (self.g_S_5845.r().d[2].get() > 3.0) { (self.g_dt_5851.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5851.get()) / 8.0) })), 0, 1); t101.set(t102, t103); };
            i_6_9220 = i_6_9220 + 1;
        }
        self.g_w_5847.set(self.f_share_923(&self.g_S_5845.r().v_.get()));;
        self.g_g_5848.set(self.f_share_923(&self.g_S_5845.r().g_.get()));;
        self.g_r_5849.set(self.g_S_5845.r().r_.get());;
        i_7_9221 = 0;;
        'l6: while (i_7_9221 < 3) {
            { let t104 = (self.g_S_5845.r().hv_.get()); let t105 = i_7_9221; let t106 = self.f_clamp_828_0((self.g_S_5845.r().hv_.r().get(i_7_9221) + ((if ((i_7_9221 as f64) == self.g_T3_5853.get()) { self.g_dt_5851.get() } else { (-self.g_dt_5851.get()) }) / 10.0)), 0, 1); t104.set(t105, t106); };
            i_7_9221 = i_7_9221 + 1;
        }
        a_4_9227 = self.f_share_923(&self.g_S_5845.r().hv_.get());;
        self.g_wd_5854.set(a_4_9227.get(0));;
        self.g_wu_5855.set(a_4_9227.get(1));;
        self.g_wn_5856.set(a_4_9227.get(2));;
        self.g_P_5846.set(R::new(S21 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6582 = 0;;
        'l7: while (j_6582 < self.g_PN_5788.len()) {
            c0_6586 = 0.0;
            c1_6587 = 0.0;
            c2_6588 = 0.0;
            h_6583 = 0;;
            'l8: while (h_6583 < 3) {
                if (a_4_9227.get(h_6583) > 0.0) {
                    i_8_9222 = 0;;
                    'l9: while (i_8_9222 < 12) {
                        if (self.g_w_5847.r().get(i_8_9222) > 0.0) {
                            n_6581 = (a_4_9227.get(h_6583) * self.g_w_5847.r().get(i_8_9222));;
                            u_6584 = self.g_PAL_5787.at(h_6583).at(i_8_9222).get(j_6582);;
                            c0_6586 = (c0_6586 + (u_6584.get(0) * n_6581));;
                            c1_6587 = (c1_6587 + (u_6584.get(1) * n_6581));;
                            c2_6588 = (c2_6588 + (u_6584.get(2) * n_6581));;
                        }
                        i_8_9222 = i_8_9222 + 1;
                    }
                }
                h_6583 = h_6583 + 1;
            }
            self.g_P_5846.r().ds(self.g_PN_5788.get(j_6582), Arr::<f64>::of(vec![c0_6586, c1_6587, c2_6588]));;
            j_6582 = j_6582 + 1;
        }
        self.g_snow_5864.set(self.g_P_5846.r().d[0].get());;
        self.g_low_5865.set(self.g_P_5846.r().d[1].get());;
        self.g_ik_5862.set(self.f_mx_832(&self.g_P_5846.r().d[2].get(), &Arr::<f64>::of(vec![16.0, 12.0, 40.0]), 0.45));;
        self.g_foam_5863.set(self.f_mx_832(&self.f_mx_832(&self.g_P_5846.r().d[0].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.5 * self.g_wd_5854.get())), &self.g_P_5846.r().d[3].get(), 0.1));;
        self.g_WF_5866.set(self.f_by_879(&Arr::<f64>::of(vec![0.12, 0.15, 0.7, 0.12, 0.04, 0.15, 0.2, 0.2, 0.2, 0.1, 0.06, 0.9])));;
        self.g_sunV_5858.set((self.g_wu_5855.get() * self.f_by_879(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.45, 0.6, 0.3]))));;
        self.g_moonV_5859.set((self.g_wn_5856.get() * self.f_by_879(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.1, 0.0, 0.0, 1.0, 0.0, 0.3, 0.0, 0.0]))));;
        self.g_dark_5860.set((((self.g_wu_5855.get() * self.f_by_879(&Arr::<f64>::of(vec![0.36, 0.3, 0.38, 0.28, 0.3, 0.24, 0.3, 0.32, 0.26, 0.2, 0.34, 0.38]))) + (self.g_wn_5856.get() * self.f_by_879(&Arr::<f64>::of(vec![0.36, 0.34, 0.36, 0.42, 0.38, 0.36, 0.38, 0.28, 0.38, 0.28, 0.36, 0.42])))) + (self.g_wd_5854.get() * self.f_by_879(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.05, 0.12, 0.06, 0.12, 0.0, 0.1, 0.0, 0.03, 0.14])))));;
        u_3_9235 = (if (self.g_S_5845.r().d[2].get() > 5.0) { 1 } else { 0 });;
        let _ = self.f_to_880_0(Sym(142), self.g_LVL_5919.getf(self.g_pg_5852.get()), (0.55 * (u_3_9235 as f64)));
        let _ = self.f_to_880_1(Sym(143), (if (self.g_pg_5852.get() == 9.0) { 1 } else { 0 }), (0.09 * (u_3_9235 as f64)));
        let _ = self.f_to_880_1(Sym(144), (if (self.g_pg_5852.get() == 8.0) { 1 } else { 0 }), (0.09 * (u_3_9235 as f64)));
        let _ = self.f_to_880_1(Sym(145), (if (self.g_pg_5852.get() == 7.0) { 1 } else { 0 }), ((if (self.g_pg_5852.get() == 7.0) { 0.07 } else { 0.1 }) * (u_3_9235 as f64)));
        let _ = self.f_to_880_0(Sym(146), self.g_WET_5920.getf(self.g_pg_5852.get()), (0.1 * (u_3_9235 as f64)));
        let _ = self.f_to_880_1(Sym(147), (if (self.g_pg_5852.get() == 11.0) { 1 } else { 0 }), (if (self.g_S_5845.r().d[2].get() > 3.0) { 0.4 } else { 0.0 }));
        let _ = self.f_to_880_0(Sym(148), self.g_FRZ_5921.getf(self.g_pg_5852.get()), ((if (self.g_FRZ_5921.getf(self.g_pg_5852.get()) > self.g_S_5845.r().d[13].get()) { 0.045 } else { 0.07 }) * (u_3_9235 as f64)));
        let _ = self.f_to_880_0(Sym(149), self.g_PET_5922.getf(self.g_pg_5852.get()), (0.06 * (u_3_9235 as f64)));
        n_3_9233 = self.f_LAMPS_928();;
        i_9_9223 = 0;;
        'l10: while (i_9_9223 < 3) {
            { let t107 = (self.g_S_5845.r().lamp_.get()); let t108 = i_9_9223; let t109 = t107.get(t108); let t110 = (t109 + self.f_clamp_828_1((vg(&n_3_9233, i_9_9223) - self.g_S_5845.r().lamp_.r().get(i_9_9223)), ((-0.35) * self.g_dt_5851.get()), ((if (self.g_S_5845.r().d[3].get() > ((2 + ((2 - i_9_9223) * 2)) as f64)) { 0.5 } else { 0.0 }) * self.g_dt_5851.get()))); t107.set(t108, t110);  };
            i_9_9223 = i_9_9223 + 1;
        }
        { let t111 = self.g_S_5845.get(); let t112 = t111.d[24].get(); let t113 = (t112 + (self.g_dt_5851.get() * ((0.8 + (3.0 * self.g_w_5847.r().get(2))) + (1.6 * self.g_w_5847.r().get(11))))); t111.d[24].set(t113);  };
        { let t114 = self.g_S_5845.get(); let t115 = t114.d[25].get(); let t116 = (t115 + (self.g_dt_5851.get() * 7.0)); t114.d[25].set(t116);  };
        if ((self.g_pg_5852.get() == 9.0) && (self.g_S_5845.r().d[9].get() > 0.5)) {
            i_10_9224 = 0;;
            'l11: while (i_10_9224 < self.g_S_5845.r().ly_.r().len()) {
                if (self.g_S_5845.r().d[9].get() > (0.5 + (self.f_hs_831_1(i_10_9224) * 0.4))) {
                    self.g_S_5845.r().ly_.r().at(i_10_9224).set(2, 0.0);;
                }
                i_10_9224 = i_10_9224 + 1;
            }
        }
    }

    fn f_sm_830_1(&self, p_5931: f64, a_5932: i64, b_5933: i64) -> f64 {
        let mut t_5934: f64 = f64::NAN;
        t_5934 = self.f_clamp_828_0(((p_5931 - (a_5932 as f64)) / ((b_5933 - a_5932) as f64)), 0, 1);
        return ((t_5934 * t_5934) * (3.0 - (2.0 * t_5934)));
    }

    fn f_sway_907(&self) {
        let mut A_6411: f64 = f64::NAN;
        let mut fq_6412: f64 = f64::NAN;
        let mut u_6413: f64 = f64::NAN;
        A_6411 = self.f_by_879(&Arr::<f64>::of(vec![0.7, 0.9, 2.4, 0.6, 0.3, 0.7, 1.0, 0.8, 0.6, 0.5, 0.4, 4.4]));
        fq_6412 = self.f_by_879(&Arr::<f64>::of(vec![0.75, 0.8, 1.9, 0.6, 0.45, 0.7, 1.1, 1.0, 0.7, 0.55, 0.5, 3.1]));
        { let t0 = self.g_S_5845.get(); let t1 = t0.d[31].get(); let t2 = (t1 + (self.g_dt_5851.get() * fq_6412)); t0.d[31].set(t2);  };
        self.g_S_5845.r().d[33].set(A_6411);;
        u_6413 = m::sin(self.g_S_5845.r().d[31].get());;
        self.g_S_5845.r().d[34].set((0.5 + (0.5 * u_6413)));;
        { let t3 = self.g_S_5845.get(); let t4 = (((((u_6413 + ((0.3 * m::sin(((self.g_S_5845.r().d[31].get() * 1.7) + 1.0))) * self.f_sm_830_1(A_6411, 1, 3))) * A_6411) + (1.2 * self.g_S_5845.r().d[9].get())) + (0.8 * self.g_r_5849.r().get(6))) + (0.7 * self.g_S_5845.r().d[10].get())); t3.d[32].set(t4); };
    }

    fn f_q_834_0(&self, x_5941: i64, y_5942: i64, c_5943: &Arr<f64>, a_5944: f64) {
        let mut i_5945: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = x_5941;;
        y_2_8812 = y_5942;;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        i_5945 = (((y_2_8812 * 128) + x_2_8811) * 3);
        if (a_5944.is_nan() || (a_5944 >= 1.0)) {
            self.g_F_5771.r().set(i_5945, c_5943.get(0));;
            self.g_F_5771.r().set((i_5945 + 1), c_5943.get(1));;
            self.g_F_5771.r().set((i_5945 + 2), c_5943.get(2));;
        } else {
            if (a_5944 > 0.0) {
                { let t0 = self.g_F_5771.get(); let t1 = i_5945; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5943.get(0) - (self.g_F_5771.r().geti(i_5945) as f64)) * a_5944)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_5945 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5943.get(1) - (self.g_F_5771.r().geti((i_5945 + 1)) as f64)) * a_5944)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_5945 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5943.get(2) - (self.g_F_5771.r().geti((i_5945 + 2)) as f64)) * a_5944)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_sm_830_2(&self, p_5931: f64, a_5932: i64, b_5933: f64) -> f64 {
        let mut t_5934: f64 = f64::NAN;
        t_5934 = self.f_clamp_828_0(((p_5931 - (a_5932 as f64)) / (b_5933 - (a_5932 as f64))), 0, 1);
        return ((t_5934 * t_5934) * (3.0 - (2.0 * t_5934)));
    }

    fn f_glo_838_0(&self, cx_5970: i64, cy_5971: f64, r_5972: i64, c_5973: &Arr<f64>, a_5974: f64) {
        let mut g_5975: Ta<f32> = <Ta<f32>>::u();
        let mut n_5976: i64 = 0;
        let mut x_5977: i64 = 0;
        let mut y_5978: i64 = 0;
        let mut d_5979: f64 = f64::NAN;
        let mut i_5980: i64 = 0;
        let mut cx_2_8822: i64 = 0;
        let mut cy_2_8823: i64 = 0;
        let mut y_3_8825: i64 = 0;
        let mut x_3_8827: i64 = 0;
        let mut d_3_8829: f64 = f64::NAN;
        cx_2_8822 = cx_5970;;
        cy_2_8823 = i64f(m::round(cy_5971));;
        g_5975 = self.g_GM_5782.get((r_5972 as f64));
        n_5976 = ((2 * r_5972) + 1);
        if (a_5974 <= 0.01) {
            return;
        }
        if !g_5975.clone().some() {
            g_5975 = { let t0 = r_5972; let t1 = Ta::<f32>::new(((n_5976 * n_5976) as f64)); self.g_GM_5782.set((t0 as f64), t1.clone()); t1 };;
            y_5978 = (-r_5972);;
            'l1: while (y_5978 <= r_5972) {
                x_5977 = (-r_5972);;
                'l2: while (x_5977 <= r_5972) {
                    d_5979 = m::max(0.0, (1.0 - (m::sqrt((((x_5977 * x_5977) + (y_5978 * y_5978)) as f64)) / (r_5972 as f64))));;
                    g_5975.set(((((y_5978 + r_5972) * n_5976) + x_5977) + r_5972), ((d_5979 * d_5979) * (1.6 - (0.6 * d_5979))));;
                    x_5977 = x_5977 + 1;
                }
                y_5978 = y_5978 + 1;
            }
        }
        y_3_8825 = 0.max((cy_2_8823 - r_5972));;
        'l3: while (y_3_8825 <= (64 - 1).min((cy_2_8823 + r_5972))) {
            x_3_8827 = 0.max((cx_2_8822 - r_5972));;
            'l4: while (x_3_8827 <= (128 - 1).min((cx_2_8822 + r_5972))) {
                'c4: {
                    d_3_8829 = (g_5975.get(((((((y_3_8825 - cy_2_8823) + r_5972) * n_5976) + x_3_8827) - cx_2_8822) + r_5972)) * a_5974);;
                    if !tr(d_3_8829) {
                        break 'c4;
                    }
                    i_5980 = (((y_3_8825 * 128) + x_3_8827) * 3);;
                    { let t2 = self.g_F_5771.get(); let t3 = i_5980; let t4 = t2.geti(t3); let t5 = ((t4 as f64) + ((c_5973.get(0) * d_3_8829) * (1.0 - ((self.g_F_5771.r().geti(i_5980) as f64) / 255.0)))); t2.set(t3, t5);  };
                    { let t6 = self.g_F_5771.get(); let t7 = (i_5980 + 1); let t8 = t6.geti(t7); let t9 = ((t8 as f64) + ((c_5973.get(1) * d_3_8829) * (1.0 - ((self.g_F_5771.r().geti((i_5980 + 1)) as f64) / 255.0)))); t6.set(t7, t9);  };
                    { let t10 = self.g_F_5771.get(); let t11 = (i_5980 + 2); let t12 = t10.geti(t11); let t13 = ((t12 as f64) + ((c_5973.get(2) * d_3_8829) * (1.0 - ((self.g_F_5771.r().geti((i_5980 + 2)) as f64) / 255.0)))); t10.set(t11, t13);  };
                }
                x_3_8827 = x_3_8827 + 1;
            }
            y_3_8825 = y_3_8825 + 1;
        }
    }

    fn f_dsc_837_0(&self, cx_5962: f64, cy_5963: f64, r_5964: f64, c_5965: &Arr<f64>, a_5966: f64) {
        let mut y_5967: i64 = 0;
        let mut h_5968: f64 = f64::NAN;
        let mut x_5969: i64 = 0;
        y_5967 = i64f(m::ceil((cy_5963 - r_5964)));
        'l1: while ((y_5967 as f64) <= (cy_5963 + r_5964)) {
            h_5968 = m::sqrt(m::max(0.0, ((r_5964 * r_5964) - (((y_5967 as f64) - cy_5963) * ((y_5967 as f64) - cy_5963)))));
            x_5969 = i64f(m::ceil((cx_5962 - h_5968)));
            'l2: while ((x_5969 as f64) <= (cx_5962 + h_5968)) {
                self.f_q_834_0(x_5969, y_5967, &c_5965, a_5966);
                x_5969 = x_5969 + 1;
            }
            y_5967 = y_5967 + 1;
        }
    }

    fn f_dsc_837_1(&self, cx_5962: f64, cy_5963: f64, r_5964: i64, c_5965: &Arr<f64>, a_5966: f64) {
        let mut y_5967: i64 = 0;
        let mut h_5968: f64 = f64::NAN;
        let mut x_5969: i64 = 0;
        y_5967 = i64f(m::ceil((cy_5963 - (r_5964 as f64))));
        'l1: while ((y_5967 as f64) <= (cy_5963 + (r_5964 as f64))) {
            h_5968 = m::sqrt(m::max(0.0, (((r_5964 * r_5964) as f64) - (((y_5967 as f64) - cy_5963) * ((y_5967 as f64) - cy_5963)))));
            x_5969 = i64f(m::ceil((cx_5962 - h_5968)));
            'l2: while ((x_5969 as f64) <= (cx_5962 + h_5968)) {
                self.f_q_834_0(x_5969, y_5967, &c_5965, a_5966);
                x_5969 = x_5969 + 1;
            }
            y_5967 = y_5967 + 1;
        }
    }

    fn f_q_834_1(&self, x_5941: i64, y_5942: i64, c_5943: [f64; 3], a_5944: f64) {
        let mut i_5945: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = x_5941;;
        y_2_8812 = y_5942;;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        i_5945 = (((y_2_8812 * 128) + x_2_8811) * 3);
        if (a_5944.is_nan() || (a_5944 >= 1.0)) {
            self.g_F_5771.r().set(i_5945, c_5943[0]);;
            self.g_F_5771.r().set((i_5945 + 1), c_5943[1]);;
            self.g_F_5771.r().set((i_5945 + 2), c_5943[2]);;
        } else {
            if (a_5944 > 0.0) {
                { let t0 = self.g_F_5771.get(); let t1 = i_5945; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5943[0] - (self.g_F_5771.r().geti(i_5945) as f64)) * a_5944)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_5945 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5943[1] - (self.g_F_5771.r().geti((i_5945 + 1)) as f64)) * a_5944)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_5945 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5943[2] - (self.g_F_5771.r().geti((i_5945 + 2)) as f64)) * a_5944)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_dsc_837_2(&self, cx_5962: i64, cy_5963: f64, r_5964: f64, c_5965: [f64; 3], a_5966: f64) {
        let mut y_5967: i64 = 0;
        let mut h_5968: f64 = f64::NAN;
        let mut x_5969: i64 = 0;
        y_5967 = i64f(m::ceil((cy_5963 - r_5964)));
        'l1: while ((y_5967 as f64) <= (cy_5963 + r_5964)) {
            h_5968 = m::sqrt(m::max(0.0, ((r_5964 * r_5964) - (((y_5967 as f64) - cy_5963) * ((y_5967 as f64) - cy_5963)))));
            x_5969 = i64f(m::ceil(((cx_5962 as f64) - h_5968)));
            'l2: while ((x_5969 as f64) <= ((cx_5962 as f64) + h_5968)) {
                self.f_q_834_1(x_5969, y_5967, c_5965, a_5966);
                x_5969 = x_5969 + 1;
            }
            y_5967 = y_5967 + 1;
        }
    }

    fn f_bar_835_0(&self, x_5946: i64, y_5947: f64, w_5948: i64, h_5949: i64, c_5950: [f64; 3], a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = x_5946;;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_1((x_2_8813 + i_5953), (y_2_8814 + j_5952), c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_sm_830_3(&self, p_5931: f64, a_5932: f64, b_5933: f64) -> f64 {
        let mut t_5934: f64 = f64::NAN;
        t_5934 = self.f_clamp_828_0(((p_5931 - a_5932) / (b_5933 - a_5932)), 0, 1);
        return ((t_5934 * t_5934) * (3.0 - (2.0 * t_5934)));
    }

    fn f_mod_833(&self, a_5939: f64, b_5940: f64) -> f64 {
        return (((a_5939 % b_5940) + b_5940) % b_5940);
    }

    fn f_lerp_829_0(&self, a_5928: f64, b_5929: f64, t_5930: f64) -> f64 {
        return (a_5928 + ((b_5929 - a_5928) * t_5930));
    }

    fn f_soft_878(&self, M_6158: &R<S24>, X_6159: i64, Y_6160: i64, A_6161: &Arr<Arr<f64>>, B_6162: &Arr<Arr<f64>>, ub_6163: f64, a_6164: f64) {
        let mut w_6165: f64 = f64::NAN;
        let mut y_6166: i64 = 0;
        let mut x_6167: i64 = 0;
        let mut i_6168: f64 = f64::NAN;
        let mut u_6169: Arr<f64> = <Arr<f64>>::u();
        let mut v_6170: Arr<f64> = <Arr<f64>>::u();
        w_6165 = M_6158.w_.get();
        y_6166 = 0;;
        'l1: while ((y_6166 as f64) < M_6158.h_.get()) {
            if (((y_6166 + Y_6160) >= 0) && ((y_6166 + Y_6160) < 37)) {
                x_6167 = 0.max((-X_6159));;
                'l2: while ((x_6167 as f64) < m::min(w_6165, ((128 - X_6159) as f64))) {
                    i_6168 = (((y_6166 as f64) * w_6165) + (x_6167 as f64));;
                    if (M_6158.a_.r().getif(i_6168) != 0) {
                        u_6169 = A_6161.get((M_6158.a_.r().getif(i_6168) - 1));;
                        v_6170 = B_6162.get((M_6158.b_.r().getif(i_6168) - 1));;
                        self.f_q_834_1((x_6167 + X_6159), (y_6166 + Y_6160), [self.f_lerp_829_0(u_6169.get(0), v_6170.get(0), ub_6163), self.f_lerp_829_0(u_6169.get(1), v_6170.get(1), ub_6163), self.f_lerp_829_0(u_6169.get(2), v_6170.get(2), ub_6163)], a_6164);
                    }
                    x_6167 = x_6167 + 1;
                }
            }
            y_6166 = y_6166 + 1;
        }
    }

    fn f_cld_877(&self, M_6140: &R<S24>, X_6141: f64, Y_6142: f64, A_6143: &Arr<Arr<f64>>, B_6144: &Arr<Arr<f64>>, ub_6145: f64, a_6146: f64) {
        let mut w_6147: f64 = f64::NAN;
        let mut y_6148: i64 = 0;
        let mut x_6149: i64 = 0;
        let mut j_6151: i64 = 0;
        let mut c_6152: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut t_6153: i64 = 0;
        let mut x0_6154: i64 = 0;
        let mut x1_6155: f64 = f64::NAN;
        let mut y1_6156: f64 = f64::NAN;
        let mut m_6157: Ta<u8> = <Ta<u8>>::u();
        let mut X_2_8881: i64 = 0;
        let mut Y_2_8882: i64 = 0;
        let mut t_2_8883: i64 = 0;
        let mut t_3_8884: i64 = 0;
        let mut t_4_8885: Arr<f64> = <Arr<f64>>::u();
        X_2_8881 = i64f(m::round(X_6141));;
        Y_2_8882 = i64f(m::round(Y_6142));;
        w_6147 = M_6140.w_.get();
        c_6152 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        x0_6154 = 0.max((-X_2_8881));
        x1_6155 = m::min(w_6147, ((128 - X_2_8881) as f64));
        y1_6156 = m::min(M_6140.h_.get(), ((37 - Y_2_8882) as f64));
        if (a_6146 <= 0.01) {
            return;
        }
        t_6153 = 0;;
        'l1: while (t_6153 < 5) {
            let _ = c_6152.push(A_6143.get(t_6153));
            t_6153 = t_6153 + 1;
        }
        m_6157 = (if (ub_6145 > 0.5) { M_6140.b_.get() } else { M_6140.a_.get() });
        if ((ub_6145 > 0.02) && (ub_6145 < 0.98)) {
            self.f_soft_878(&M_6140, X_2_8881, Y_2_8882, &A_6143, &B_6144, ub_6145, a_6146);
            return;
        }
        if (ub_6145 > 0.5) {
            t_2_8883 = 0;;
            'l2: while (t_2_8883 < 5) {
                c_6152.set((t_2_8883 + 1), B_6144.get(t_2_8883));;
                t_2_8883 = t_2_8883 + 1;
            }
        }
        y_6148 = 0.max((-Y_2_8882));;
        'l3: while ((y_6148 as f64) < y1_6156) {
            x_6149 = x0_6154;;
            'l4: while ((x_6149 as f64) < x1_6155) {
                'c4: {
                    t_3_8884 = m_6157.getif((((y_6148 as f64) * w_6147) + (x_6149 as f64)));;
                    if !(t_3_8884 != 0) {
                        break 'c4;
                    }
                    t_4_8885 = c_6152.get(t_3_8884);;
                    j_6151 = (((((y_6148 + Y_2_8882) * 128) + x_6149) + X_2_8881) * 3);;
                    if (a_6146 > 0.99) {
                        self.g_F_5771.r().set(j_6151, t_4_8885.get(0));;
                        self.g_F_5771.r().set((j_6151 + 1), t_4_8885.get(1));;
                        self.g_F_5771.r().set((j_6151 + 2), t_4_8885.get(2));;
                    } else {
                        { let t0 = self.g_F_5771.get(); let t1 = j_6151; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((t_4_8885.get(0) - (self.g_F_5771.r().geti(j_6151) as f64)) * a_6146)); t0.set(t1, t3);  };
                        { let t4 = self.g_F_5771.get(); let t5 = (j_6151 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((t_4_8885.get(1) - (self.g_F_5771.r().geti((j_6151 + 1)) as f64)) * a_6146)); t4.set(t5, t7);  };
                        { let t8 = self.g_F_5771.get(); let t9 = (j_6151 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((t_4_8885.get(2) - (self.g_F_5771.r().geti((j_6151 + 2)) as f64)) * a_6146)); t8.set(t9, t11);  };
                    }
                }
                x_6149 = x_6149 + 1;
            }
            y_6148 = y_6148 + 1;
        }
    }

    fn f_bar_835_1(&self, x_5946: i64, y_5947: i64, w_5948: i64, h_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = x_5946;;
        y_2_8814 = y_5947;;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_idn_589(&self, s_3740: Sym) -> f64 {
        let mut i_3741: i64 = 0;
        let mut h_3742: f64 = f64::NAN;
        h_3742 = 7.0;
        i_3741 = 0;;
        'l1: while (i_3741 < self.st.len(s_3740)) {
            h_3742 = (((h_3742 * 31.0) + self.st.code_at(s_3740, (i_3741 as f64))) % 9973.0);;
            i_3741 = i_3741 + 1;
        }
        return h_3742;
    }

    fn f_make_595(&self, c_3784: &R<S25>) -> R<S20> {
        let mut f_3785: R<S20> = <R<S20>>::u();
        f_3785 = R::new(S20 { m_: JC::new(<R<S26>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3784.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3784.tint_.get().is_nan()) { 0.45 } else { c_3784.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3784.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3784.rain_.get().is_nan()) { 1.0 } else { c_3784.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3784.ground_.get(); if tr(t7) { t7 } else { c_3784.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3784.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3784.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3784.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3784.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3784.haze_.get().is_nan()) { 0.2 } else { c_3784.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3784.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3784.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3784.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3784.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3784.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3784.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3784.flash_.get().is_nan()) { 1.0 } else { c_3784.flash_.get() })), top_: Cell::new((if (c_3784.top_.get().is_nan()) { 1.0 } else { c_3784.top_.get() })), pt_: Cell::new(0.0) });
        f_3785.sy_.set(((f_3785.base_.get() - f_3785.top_.get()) / 29.0));;
        f_3785.sa_.set(m::min((f_3785.sy_.get() * 1.08), 1.0));;
        if !f_3785.free_.get().some() {
            f_3785.free_.set([f_3785.x0_.get(), f_3785.x1_.get()]);;
        }
        f_3785.sx_.set((if (c_3784.size_.get() == Sym(152)) { 1.0 } else { (if (c_3784.size_.get() == Sym(153)) { 0.66 } else { (if (c_3784.size_.get() == Sym(151)) { 0.42 } else { ((c_3784.size_.get().some() || tr(m::min(1.0, (f_3785.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3785.sx_.set(m::max(f_3785.sx_.get(), (((f_3785.x1_.get() - f_3785.x0_.get()) + 12.0) / 148.0)));;
        return f_3785.clone();
    }

    fn f_cl_590_0(&self, v_3743: f64, a_3744: f64, b_3745: f64) -> f64 {
        return (if (v_3743 < a_3744) { a_3744 } else { (if (v_3743 > b_3745) { b_3745 } else { v_3743 }) });
    }

    fn f_hs_588_0(&self, a_3737: f64, b_3738: i64) -> f64 {
        let mut n_3739: f64 = f64::NAN;
        n_3739 = (m::sin((((a_3737 * 127.1) + ((b_3738 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3739 - (i64f(m::floor(n_3739)) as f64));
    }

    fn f_deal_597(&self, b_3798: i64, K_3790: i64, id_3786: f64) -> Arr<f64> {
        let mut i_3799: i64 = 0;
        let mut j_3800: i64 = 0;
        let mut v_3801: f64 = f64::NAN;
        let mut o_3802: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7799: i64 = 0;
        o_3802 = Arr::<f64>::of(vec![]);
        i_3799 = 0;;
        'l1: while (i_3799 < K_3790) {
            let _ = o_3802.push((i_3799 as f64));
            i_3799 = i_3799 + 1;
        }
        i_2_7799 = (K_3790 - 1);;
        'l2: while (i_2_7799 > 0) {
            j_3800 = i64f(m::floor((self.f_hs_588_0((id_3786 + ((b_3798 * 17) as f64)), i_2_7799) * ((i_2_7799 + 1) as f64))));;
            v_3801 = o_3802.get(i_2_7799);;
            o_3802.set(i_2_7799, o_3802.get(j_3800));;
            o_3802.set(j_3800, v_3801);;
            i_2_7799 = i_2_7799 - 1;
        }
        return o_3802.clone();
    }

    fn f_hs_588_1(&self, a_3737: f64, b_3738: f64) -> f64 {
        let mut n_3739: f64 = f64::NAN;
        n_3739 = (m::sin((((a_3737 * 127.1) + (b_3738 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3739 - (i64f(m::floor(n_3739)) as f64));
    }

    fn f_pick_596(&self, id_3786: f64, n_3787: f64, only_3788: Sym) -> f64 {
        let mut L_3789: Sym = Sym(0);
        let mut K_3790: i64 = 0;
        let mut b_3791: i64 = 0;
        let mut i_3792: i64 = 0;
        let mut o_3793: Arr<f64> = <Arr<f64>>::u();
        let mut p_3794: f64 = f64::NAN;
        let mut v_3795: Sym = Sym(0);
        let mut V_3796: Arr<f64> = <Arr<f64>>::u();
        L_3789 = { let t0 = only_3788; if t0.some() { t0 } else { Sym(154) } };
        K_3790 = self.st.len(L_3789);
        b_3791 = i64f(m::floor((n_3787 / (K_3790 as f64))));
        V_3796 = Arr::<f64>::of(vec![]);
        o_3793 = (if (K_3790 == 2) { Arr::<f64>::of(vec![(id_3786 % 2.0), (1.0 - (id_3786 % 2.0))]) } else { self.f_deal_597(b_3791, K_3790, id_3786) });;
        if ((K_3790 > 2) && (b_3791 > 0)) {
            p_3794 = (self.f_deal_597((b_3791 - 1), K_3790, id_3786)).get((K_3790 - 1));;
            if same(o_3793.get(0), p_3794) {
                o_3793.set(0, o_3793.get(1));;
                o_3793.set(1, p_3794);;
            }
        }
        v_3795 = self.st.char_at(L_3789, o_3793.getf((n_3787 - ((b_3791 * K_3790) as f64))));;
        i_3792 = 0;;
        'l1: while (i_3792 < 11) {
            if (self.st.char_at(self.g_DATA_3704.at(i_3792).n_.get(), 0.0) == v_3795) {
                let _ = V_3796.push((i_3792 as f64));
            }
            i_3792 = i_3792 + 1;
        }
        return V_3796.clone().getf((((b_3791 + i64f(m::floor((self.f_hs_588_1(id_3786, self.st.code_at(v_3795, 0.0)) * (V_3796.len() as f64))))) as f64) % (V_3796.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3743: f64, a_3744: i64, b_3745: i64) -> f64 {
        return (if (v_3743 < (a_3744 as f64)) { (a_3744 as f64) } else { (if (v_3743 > (b_3745 as f64)) { (b_3745 as f64) } else { v_3743 }) });
    }

    fn f_cl_590_2(&self, v_3743: f64, a_3744: f64, b_3745: i64) -> f64 {
        return (if (v_3743 < a_3744) { a_3744 } else { (if (v_3743 > (b_3745 as f64)) { (b_3745 as f64) } else { v_3743 }) });
    }

    fn f_nz_591(&self, x_3746: f64, y_3747: f64) -> f64 {
        let l_g_NZ_3710 = self.g_NZ_3710.sl();
        let mut i_3748: i64 = 0;
        let mut j_3749: i64 = 0;
        let mut f_3750: f64 = f64::NAN;
        let mut g_3751: f64 = f64::NAN;
        let mut a_3752: i64 = 0;
        let mut b_3753: i64 = 0;
        let mut j_2_7783: i64 = 0;
        let mut f_2_7784: f64 = f64::NAN;
        let mut g_2_7785: f64 = f64::NAN;
        i_3748 = i64f(m::floor(x_3746));
        j_3749 = i64f(m::floor(y_3747));
        f_3750 = (x_3746 - (i_3748 as f64));
        g_3751 = (y_3747 - (j_3749 as f64));
        f_2_7784 = ((f_3750 * f_3750) * (3.0 - (2.0 * f_3750)));;
        g_2_7785 = ((g_3751 * g_3751) * (3.0 - (2.0 * g_3751)));;
        a_3752 = i32i(i32i((i32i(j_3749) & i32i(63))) << (6 & 31));;
        b_3753 = i32i(i32i((i32i((j_3749 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7783 = (i32i((i_3748 + 1)) & i32i(63));;
        i_3748 = (i32i(i_3748) & i32i(63));;
        return ((((l_g_NZ_3710.get((a_3752 + i_3748)) * (1.0 - f_2_7784)) + (l_g_NZ_3710.get((a_3752 + j_2_7783)) * f_2_7784)) * (1.0 - g_2_7785)) + (((l_g_NZ_3710.get((b_3753 + i_3748)) * (1.0 - f_2_7784)) + (l_g_NZ_3710.get((b_3753 + j_2_7783)) * f_2_7784)) * g_2_7785));
    }

    fn f_cl_590_3(&self, v_3743: f64, a_3744: i64, b_3745: f64) -> f64 {
        return (if (v_3743 < (a_3744 as f64)) { (a_3744 as f64) } else { (if (v_3743 > b_3745) { b_3745 } else { v_3743 }) });
    }

    fn f_fit_598(&self, f_3803: &R<S20>) {
        let mut k_3804: R<S4> = <R<S4>>::u();
        let mut M_3805: R<S3> = <R<S3>>::u();
        let mut v1_3806: f64 = f64::NAN;
        let mut v2_3807: f64 = f64::NAN;
        let mut v3_3808: f64 = f64::NAN;
        let mut u_3809: f64 = f64::NAN;
        let mut sx_3810: f64 = f64::NAN;
        let mut sy_3811: f64 = f64::NAN;
        let mut w_3812: i64 = 0;
        let mut h_3813: i64 = 0;
        let mut s_3814: i64 = 0;
        let mut fl_3815: bool = false;
        let mut x_3816: i64 = 0;
        let mut y_3817: i64 = 0;
        let mut i_3818: i64 = 0;
        let mut j_3819: i64 = 0;
        let mut a_3820: f64 = f64::NAN;
        let mut b_3821: f64 = f64::NAN;
        let mut c_3822: f64 = f64::NAN;
        let mut d_3823: f64 = f64::NAN;
        let mut e_3824: f64 = f64::NAN;
        let mut g_3825: i64 = 0;
        let mut p_3826: f64 = f64::NAN;
        let mut q_3827: f64 = f64::NAN;
        let mut A_3828: Ta<f32> = <Ta<f32>>::u();
        let mut H_3829: Ta<f32> = <Ta<f32>>::u();
        let mut U_3830: Ta<f32> = <Ta<f32>>::u();
        let mut m_3831: R<S26> = <R<S26>>::u();
        let mut cw_3832: f64 = f64::NAN;
        let mut lo_3833: f64 = f64::NAN;
        let mut hi_3834: f64 = f64::NAN;
        let mut ma_3835: f64 = f64::NAN;
        let mut mb_3836: f64 = f64::NAN;
        let mut y_2_7802: i64 = 0;
        let mut y_3_7803: i64 = 0;
        let mut y_4_7804: i64 = 0;
        let mut y_5_7805: i64 = 0;
        let mut y_6_7806: i64 = 0;
        let mut x_3_7808: i64 = 0;
        let mut x_4_7809: i64 = 0;
        let mut x_5_7810: i64 = 0;
        let mut d_3_7812: f64 = f64::NAN;
        let mut c_3_7814: i64 = 0;
        let mut c_4_7815: i64 = 0;
        let mut c_5_7816: i64 = 0;
        let mut b_3_7818: f64 = f64::NAN;
        let mut a_3_7820: f64 = f64::NAN;
        let mut a_4_7821: f64 = f64::NAN;
        let mut i_3_7823: i64 = 0;
        let mut i_4_7824: i64 = 0;
        let mut i_5_7825: i64 = 0;
        let mut p_3_7827: i64 = 0;
        let mut p_4_7828: f64 = f64::NAN;
        let mut j_3_7830: i64 = 0;
        let mut j_4_7831: i64 = 0;
        let mut q_3_7833: i64 = 0;
        let mut q_4_7834: f64 = f64::NAN;
        let mut g_3_7836: i64 = 0;
        let mut g_4_7837: f64 = f64::NAN;
        let mut g_5_7838: f64 = f64::NAN;
        let mut g_6_7839: f64 = f64::NAN;
        let mut g_7_7840: f64 = f64::NAN;
        let mut g_8_7841: f64 = f64::NAN;
        let mut e_3_7843: f64 = f64::NAN;
        let mut e_4_7844: R<S27> = <R<S27>>::u();
        let mut hi_3_7847: f64 = f64::NAN;
        let mut lo_3_7849: f64 = f64::NAN;
        k_3804 = self.g_DATA_3704.getf(f_3803.kind_.get());
        M_3805 = self.f_open_592(f_3803.kind_.get());
        v1_3806 = self.f_hs_588_0((f_3803.id_.get() + (f_3803.storm_.get() * 3.0)), 1);
        v2_3807 = self.f_hs_588_0((f_3803.id_.get() + (f_3803.storm_.get() * 3.0)), 2);
        v3_3808 = self.f_hs_588_0((f_3803.id_.get() + (f_3803.storm_.get() * 3.0)), 4);
        sx_3810 = ((if tr(k_3804.c_.get()) { f_3803.sx_.get() } else { f_3803.sa_.get() }) * (1.0 + (0.07 * v1_3806)));
        sy_3811 = (f_3803.sy_.get() * (0.95 + (0.07 * v2_3807)));
        w_3812 = i64f(m::ceil((148.0 * sx_3810)));
        h_3813 = i64f(m::ceil((40.0 * sy_3811)));
        s_3814 = (w_3812 + 2);
        fl_3815 = (f_3803.light_.get() > 0.0);
        A_3828 = Ta::<f32>::new(((s_3814 * (h_3813 + 2)) as f64));
        H_3829 = Ta::<f32>::new(((s_3814 * (h_3813 + 2)) as f64));
        U_3830 = Ta::<f32>::new(((s_3814 * (h_3813 + 2)) as f64));
        cw_3832 = (f_3803.x1_.get() - f_3803.x0_.get());
        y_3817 = 0;;
        'l1: while (y_3817 < h_3813) {
            x_3816 = 0;;
            'l2: while (x_3816 < w_3812) {
                a_3820 = { let a_ = { let a_ = { let a_ = 0.0; d_3823 = a_; a_ }; c_3822 = a_; a_ }; b_3821 = a_; a_ };;
                i_3818 = i64f(m::floor(((y_3817 as f64) / sy_3811)));;
                'l3: loop {
                    p_3826 = (m::min(((i_3818 + 1) as f64), (((y_3817 + 1) as f64) / sy_3811)) - m::max((i_3818 as f64), ((y_3817 as f64) / sy_3811)));;
                    if ((i_3818 < 40) && (p_3826 > 0.0)) {
                        j_3819 = i64f(m::floor(((x_3816 as f64) / sx_3810)));;
                        'l4: loop {
                            q_3827 = (m::min(((j_3819 + 1) as f64), (((x_3816 + 1) as f64) / sx_3810)) - m::max((j_3819 as f64), ((x_3816 as f64) / sx_3810)));;
                            if ((j_3819 < 148) && (q_3827 > 0.0)) {
                                g_3825 = ((i_3818 * 148) + (if fl_3815 { ((148 - 1) - j_3819) } else { j_3819 }));;
                                e_3824 = (((p_3826 * q_3827) * (M_3805.A_.r().geti(g_3825) as f64)) / 3.0);;
                                a_3820 = (a_3820 + e_3824);;
                                b_3821 = (b_3821 + (e_3824 * (M_3805.H_.r().geti(g_3825) as f64)));;
                                c_3822 = (c_3822 + (e_3824 * (M_3805.U_.r().geti(g_3825) as f64)));;
                                d_3823 = (d_3823 + (p_3826 * q_3827));;
                            }
                            j_3819 = j_3819 + 1;
                            if !(((j_3819 as f64) < (((x_3816 + 1) as f64) / sx_3810))) { break; }
                        }
                    }
                    i_3818 = i_3818 + 1;
                    if !(((i_3818 as f64) < (((y_3817 + 1) as f64) / sy_3811))) { break; }
                }
                g_3_7836 = ((((y_3817 + 1) * s_3814) + x_3816) + 1);;
                if (a_3820 > 0.0) {
                    A_3828.set(g_3_7836, (a_3820 / d_3823));;
                    H_3829.set(g_3_7836, ((b_3821 / a_3820) / 15.0));;
                    U_3830.set(g_3_7836, ((c_3822 / a_3820) / 15.0));;
                }
                x_3816 = x_3816 + 1;
            }
            y_3817 = y_3817 + 1;
        }
        e_3_7843 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3810))));;
        if (e_3_7843 > 1.01) {
            i_3_7823 = 0;;
            'l5: while (i_3_7823 < A_3828.len()) {
                { let t0 = i_3_7823; let t1 = self.f_cl_590_1((0.45 + ((H_3829.get(i_3_7823) - 0.45) * e_3_7843)), 0, 1); H_3829.set(t0, t1); };
                { let t2 = i_3_7823; let t3 = self.f_cl_590_1((0.4 + ((U_3830.get(i_3_7823) - 0.4) * e_3_7843)), 0, 1); U_3830.set(t2, t3); };
                i_3_7823 = i_3_7823 + 1;
            }
        }
        m_3831 = {  let t4 = R::new(S26 { w_: Cell::new((w_3812 as f64)), h_: Cell::new((h_3813 as f64)), sx_: Cell::new(sx_3810), sy_: Cell::new(sy_3811), A_: JC::new(A_3828.clone()), H_: JC::new(H_3829.clone()), U_: JC::new(U_3830.clone()), a_: JC::new(Ta::<f32>::new(((w_3812 * h_3813) as f64))), t_: JC::new(Ta::<f32>::new(((w_3812 * h_3813) as f64))), by_: JC::new(Ta::<i16>::new((w_3812 as f64))), ty_: JC::new(Ta::<i16>::new((w_3812 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3812 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3813 as f64))), rn_: JC::new(k_3804.r_.get()), fl_: Cell::new(fl_3815), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S27>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3803.m_.set(t4.clone()); t4 };;
        x_3_7808 = 0;;
        'l6: while (x_3_7808 < w_3812) {
            { let t8 = m_3831.by_.get(); let t9 = x_3_7808; let t10 = { let t5 = m_3831.ty_.get(); let t6 = x_3_7808; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7802 = 0;;
            'l7: while (y_2_7802 < h_3813) {
                if (A_3828.get(((((y_2_7802 + 1) * s_3814) + x_3_7808) + 1)) > 0.6) {
                    if (m_3831.ty_.r().geti(x_3_7808) < 0) {
                        m_3831.ty_.r().seti(x_3_7808, y_2_7802);;
                    }
                    m_3831.by_.r().seti(x_3_7808, y_2_7802);;
                }
                y_2_7802 = y_2_7802 + 1;
            }
            x_3_7808 = x_3_7808 + 1;
        }
        ma_3835 = 0.0;
        mb_3836 = 0.0;
        m_3831.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3831.en_.set(Arr::<R<S27>>::of(vec![]));;
        i_4_7824 = 0;;
        'l8: while (i_4_7824 < 2) {
            c_3_7814 = 0;; y_3_7803 = 1;;
            'l9: while (y_3_7803 <= h_3813) {
                if (A_3828.get(((y_3_7803 * s_3814) + (if (i_4_7824 != 0) { (w_3812 - 1) } else { 2 }))) > 0.5) {
                    c_3_7814 = c_3_7814 + 1;
                }
                y_3_7803 = y_3_7803 + 1;
            }
            q_3_7833 = i64f({ let t11 = m_3831.L_.get(); let t12 = i_4_7824; let t13 = ((if (tr(k_3804.c_.get()) && ((c_3_7814 as f64) > (3.0 * sy_3811))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3810 * 1.1))) * self.f_cl_590_2((((c_3_7814 as f64) / 17.0) / sy_3811), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7844 = R::new(S27 { p_: JC::new(Ta::<i32>::new(((q_3_7833 * h_3813) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7833 * h_3813) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7833 * h_3813) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7833 as f64))) });;
            let _ = m_3831.en_.r().push(e_4_7844.clone());
            d_3_7812 = (((f_3803.storm_.get() * 5.0) + (f_3803.id_.get() % 97.0)) + ((i_4_7824 * 40) as f64));;
            x_4_7809 = 0;;
            'l10: while (x_4_7809 < q_3_7833) {
                u_3809 = (((x_4_7809 as f64) + 0.5) / (q_3_7833 as f64));;
                j_3_7830 = (w_3812 - 1).min((3 + i64f(m::round(((x_4_7809 as f64) * 1.35)))));;
                if (i_4_7824 != 0) {
                    j_3_7830 = ((w_3812 - 1) - j_3_7830);;
                }
                g_4_7837 = m::max(0.0, (1.0 - (1.12 * u_3809)));;
                a_3_7820 = self.f_cl_590_2((m::pow(g_4_7837, 0.95) * (1.0 + ((0.55 * u_3809) * ((self.f_nz_591(((((x_4_7809 as f64) * 0.17) / sx_3810) + d_3_7812), 3.0) * 2.0) + self.f_nz_591(((((x_4_7809 as f64) * 0.45) / sx_3810) + d_3_7812), 9.0))))), 0.05, 1);;
                a_4_7821 = (1.0 - ((1.0 - a_3_7820) * m::min(1.0, ((x_4_7809 as f64) / 3.0))));;
                b_3_7818 = (((25.5 - (4.0 * u_3809)) + (3.0 * self.f_nz_591(((((x_4_7809 as f64) * 0.09) / sx_3810) + d_3_7812), 20.0))) * sy_3811);;
                lo_3833 = { let a_ = -1.0; hi_3834 = a_; a_ };;
                y_4_7804 = (h_3813 - 1);;
                'l11: while (y_4_7804 >= 0) {
                    if (A_3828.get(((((y_4_7804 + 1) * s_3814) + j_3_7830) + 1)) > 0.5) {
                        if (hi_3834 < 0.0) {
                            hi_3834 = (y_4_7804 as f64);;
                        }
                        lo_3833 = (y_4_7804 as f64);;
                    } else {
                        if ((hi_3834 >= 0.0) && ((lo_3833 - (y_4_7804 as f64)) > (1.5 * sy_3811))) {
                            break 'l11;
                        }
                    }
                    y_4_7804 = y_4_7804 - 1;
                }
                if ((x_4_7809 != 0) && (hi_3834 >= 0.0)) {
                    lo_3833 = (ma_3835 + ((lo_3833 - ma_3835) * 0.25));;
                    hi_3834 = (mb_3836 + ((hi_3834 - mb_3836) * 0.25));;
                } else {
                    if (x_4_7809 != 0) {
                        lo_3833 = ma_3835;;
                        hi_3834 = mb_3836;;
                    }
                }
                ma_3835 = lo_3833;;
                mb_3836 = hi_3834;;
                e_4_7844.m_.r().set(x_4_7809, (0.85 * m::min(1.0, (((x_4_7809 + 1) as f64) / 4.0))));;
                y_5_7805 = 0;;
                'l12: while (y_5_7805 < h_3813) {
                    'c12: {
                        g_5_7838 = (b_3_7818 + ((((y_5_7805 as f64) + 0.5) - b_3_7818) / (if ((y_5_7805 as f64) < b_3_7818) { a_4_7821 } else { (0.2 + (0.8 * a_4_7821)) })));;
                        p_3_7827 = i64f(m::floor(g_5_7838));;
                        if (((p_3_7827 < 0) && (k_3804.c_.get() == 2.0)) && (p_3_7827 > (-5))) {
                            p_3_7827 = 0;;
                        }
                        c_4_7815 = ((y_5_7805 * q_3_7833) + x_4_7809);;
                        if ((p_3_7827 < 0) || (p_3_7827 >= h_3813)) {
                            e_4_7844.k_.r().seti(c_4_7815, 0);;
                            break 'c12;
                        }
                        e_4_7844.p_.r().seti(c_4_7815, ((p_3_7827 * w_3812) + j_3_7830));;
                        g_6_7839 = ((0.5 + (self.f_nz_591((((((x_4_7809 as f64) * 0.1) / sx_3810) + ((y_5_7805 as f64) * 0.05)) + d_3_7812), ((((y_5_7805 as f64) * 0.62) / sy_3811) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7809 as f64) * 0.31) / sx_3810) + d_3_7812), ((((y_5_7805 as f64) * 0.9) / sy_3811) + 31.0)) * 0.45));;
                        { let t14 = e_4_7844.k_.get(); let t15 = c_4_7815; let t16 = self.f_cl_590_1((((g_6_7839 + 0.62) - ((1.25 * u_3809) * m::sqrt(u_3809))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7827 as f64) < (lo_3833 - 1.0)) {
                            { let t17 = e_4_7844.k_.get(); let t18 = c_4_7815; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7809 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7840 = self.f_cl_590_1((((p_3_7827 as f64) - lo_3833) / m::max(1.0, (hi_3834 - lo_3833))), 0, 1);;
                        { let t21 = e_4_7844.v_.get(); let t22 = c_4_7815; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7840)) + (0.4 * self.f_nz_591(((((x_4_7809 as f64) * 0.13) / sx_3810) + d_3_7812), ((((y_5_7805 as f64) * 0.3) / sy_3811) + 50.0)))) + ((if ((((if (i_4_7824 != 0) { 1 } else { (-1) }) as f64) * f_3803.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3809 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7805 = y_5_7805 + 1;
                }
                x_4_7809 = x_4_7809 + 1;
            }
            i_4_7824 = i_4_7824 + 1;
        }
        m_3831.F_.set(Ta::<f32>::new(((w_3812 * h_3813) as f64)));;
        i_5_7825 = 0;;
        'l13: while (i_5_7825 < 2) {
            if !tr(m_3831.L_.r().get(i_5_7825)) {
                y_6_7806 = 0;;
                'l14: while (y_6_7806 < h_3813) {
                    'c14: {
                        x_5_7810 = 0;;
                        'l15: while ((x_5_7810 < w_3812) && (A_3828.get((((y_6_7806 + 1) * s_3814) + (if (i_5_7825 != 0) { (w_3812 - x_5_7810) } else { (x_5_7810 + 1) }))) < 0.3)) {
                            m_3831.F_.r().seti(((y_6_7806 * w_3812) + (if (i_5_7825 != 0) { ((w_3812 - 1) - x_5_7810) } else { x_5_7810 })), 1);;
                            x_5_7810 = x_5_7810 + 1;
                        }
                        if (x_5_7810 >= w_3812) {
                            break 'c14;
                        }
                        j_4_7831 = 0;;
                        'l16: while ((j_4_7831 < 26) && ((x_5_7810 + j_4_7831) < w_3812)) {
                            c_5_7816 = (if (i_5_7825 != 0) { (((w_3812 - 1) - x_5_7810) - j_4_7831) } else { (x_5_7810 + j_4_7831) });;
                            g_8_7841 = ((0.45 + (self.f_nz_591(((((c_5_7816 as f64) * 0.09) / sx_3810) + ((i_5_7825 * 40) as f64)), ((((y_6_7806 as f64) * 0.34) / sy_3811) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7816 as f64) * 0.3) / sx_3810), ((((y_6_7806 as f64) * 0.8) / sy_3811) + 90.0)) * 0.35));;
                            { let t24 = m_3831.F_.get(); let t25 = ((y_6_7806 * w_3812) + c_5_7816); let t26 = m::max(m_3831.F_.r().get(((y_6_7806 * w_3812) + c_5_7816)), (1.0 - self.f_cl_590_1((((j_4_7831 as f64) - (sx_3810 * ((6.5 * self.f_cl_590_3(g_8_7841, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7806 as f64) / sy_3811) - 25.5) - (2.0 * self.f_nz_591((((c_5_7816 as f64) * 0.1) / sx_3810), 7.0)))))) * self.f_cl_590_1(((((y_6_7806 as f64) / sy_3811) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7831 = j_4_7831 + 1;
                        }
                    }
                    y_6_7806 = y_6_7806 + 1;
                }
            }
            i_5_7825 = i_5_7825 + 1;
        }
        m_3831.c_.set(k_3804.c_.get());;
        p_4_7828 = ((if fl_3815 { (148.0 - (k_3804.f_.get() + 10.0)) } else { (k_3804.f_.get() + 10.0) }) * sx_3810);;
        q_4_7834 = (f_3803.free_.get()[1] - f_3803.free_.get()[0]);;
        f_3803.rest_.set(((((f_3803.free_.get()[0] + f_3803.free_.get()[1]) / 2.0) - p_4_7828) + (((v3_3808 - 0.5) * q_4_7834) * 0.4)));;
        lo_3_7849 = ((f_3803.x1_.get() - (w_3812 as f64)) + 4.0);;
        hi_3_7847 = (f_3803.x0_.get() - 4.0);;
        if !tr(k_3804.c_.get()) {
            lo_3_7849 = { let a_ = f_3803.rest_.get(); hi_3_7847 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3803.rest_.get(), lo_3_7849, hi_3_7847))) as f64); f_3803.rest_.set(t27); };
        m_3831.Y_.set((i64f(m::round(((f_3803.base_.get() - (30.0 * sy_3811)) + ((v2_3807 - 0.5) * 1.6)))) as f64));;
        f_3803.row_.set(0.0);;
        f_3803.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3743: i64, a_3744: i64, b_3745: f64) -> f64 {
        return (if (v_3743 < a_3744) { (a_3744 as f64) } else { (if ((v_3743 as f64) > b_3745) { b_3745 } else { (v_3743 as f64) }) });
    }

    fn f_step_599(&self, f_3837: &R<S20>, w_3838: f64, t_3839: f64) -> R<S20> {
        let mut dt_3840: f64 = f64::NAN;
        let mut u_3841: f64 = f64::NAN;
        let mut i_3842: f64 = f64::NAN;
        let mut p_3843: f64 = f64::NAN;
        let mut a_3844: f64 = f64::NAN;
        let mut m_3845: R<S26> = <R<S26>>::u();
        let mut k_3846: f64 = f64::NAN;
        let mut x_3847: f64 = f64::NAN;
        let mut n_3848: f64 = f64::NAN;
        let mut w_2_7850: f64 = f64::NAN;
        let mut p_2_7851: i64 = 0;
        let mut p_3_7852: f64 = f64::NAN;
        let mut p_4_7853: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7854: i64 = 0;
        let mut a_3_7855: f64 = f64::NAN;
        let mut u_2_7856: f64 = f64::NAN;
        let mut u_3_7857: f64 = f64::NAN;
        let mut u_4_7858: f64 = f64::NAN;
        let mut i_3_7860: i64 = 0;
        let mut k_3_7862: f64 = f64::NAN;
        let mut k_4_7863: f64 = f64::NAN;
        dt_3840 = (t_3839 - f_3837.t_.get());
        f_3837.t_.set(t_3839);;
        if !((dt_3840 > 0.0) && (dt_3840 < 0.3)) {
            dt_3840 = (if (dt_3840 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7850 = self.f_cl_590_0(w_3838, 0.0, 1.0);;
        if !tr(f_3837.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3837.w_.set(t2); t2 }; f_3837.bolt_.set(t1); t1 }; f_3837.flash_.set(t0); };
            if (w_2_7850 < 0.004) {
                f_3837.born_.set(1.0);;
                return f_3837.clone();
            }
            f_3837.on_.set(1.0);;
            {  let t3 = f_3837.storm_.get(); let n_ = t3 + 1.0; f_3837.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3837.id_.get(), f_3837.storm_.get(), f_3837.only_.get()); f_3837.kind_.set(t4); };
            f_3837.side_.set(1.0);;
            f_3837.clk_.set(1e-9);;
            f_3837.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3837.id_.get(), f_3837.storm_.get()) * 1.6)); f_3837.tb_.set(t5); };
            f_3837.ub_.set(9.01);;
            f_3837.bid_.set(-1.0);;
            f_3837.u_.set((if tr(f_3837.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7850) + 1e-9) }));;
            self.f_fit_598(&f_3837);
        }
        m_3845 = f_3837.m_.get();;
        f_3837.born_.set(1.0);;
        p_3843 = (1.0 - w_2_7850);;
        a_3844 = (dt_3840 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3843 - f_3837.u_.get()))))), ((0.03 + (0.7 * (if (f_3837.side_.get() > 0.0) { (1.03 - f_3837.u_.get()) } else { (f_3837.u_.get() + 0.02) }))) + (if (f_3837.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3837.u_.set((if (p_3843 > f_3837.u_.get()) { m::min(p_3843, (f_3837.u_.get() + a_3844)) } else { m::max(p_3843, (f_3837.u_.get() - a_3844)) }));;
        f_3837.w_.set(w_2_7850);;
        u_3841 = self.f_cl_590_1(((f_3837.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3841 >= 0.999) && (w_2_7850 < 0.004)) {
            f_3837.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3837.bolt_.set(t7); t7 }; f_3837.flash_.set(t6); };
            return f_3837.clone();
        }
        f_3837.sl_.set(u_3841);;
        if (u_3841 == 0.0) {
            f_3837.side_.set(-1.0);;
        }
        n_3848 = (f_3837.from_.get() * f_3837.side_.get());;
        f_3837.X_.set(((f_3837.rest_.get() + (if (n_3848 < 0.0) { ((-u_3841) * ((((f_3837.rest_.get() + m_3845.w_.get()) + m_3845.L_.r().get(1)) - f_3837.x0_.get()) + 1.0)) } else { (u_3841 * (((f_3837.x1_.get() - f_3837.rest_.get()) + m_3845.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3841) * 1.8) * m::sin(((t_3839 * 0.045) + f_3837.id_.get())))));;
        if ((w_2_7850 > 0.8) && (u_3841 < 0.2)) {
            {  let t8 = f_3837.clk_.get(); let t9 = (t8 + dt_3840); f_3837.clk_.set(t9);  };
        }
        {  let t10 = f_3837.ub_.get(); let t11 = (t10 + dt_3840); f_3837.ub_.set(t11);  };
        if (((f_3837.clk_.get() >= f_3837.tb_.get()) && (w_2_7850 > 0.8)) && (u_3841 < 0.2)) {
            i_3842 = ((f_3837.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3837.id_.get() + 5.0), f_3837.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3837.tb_.get(); let t13 = (t12 + self.g_GAP_3714.getf(i_3842)); f_3837.tb_.set(t13);  };
            f_3837.bs_.set(i_3842);;
            f_3837.ub_.set(0.0);;
            k_3846 = f_3837.last_.get();;
            a_2_7854 = 0;;
            'l1: while (a_2_7854 < 6) {
                x_3847 = (0.08 + (0.84 * self.f_hs_588_1(((f_3837.id_.get() + (f_3837.storm_.get() * 7.0)) + ((a_2_7854 * 3) as f64)), f_3837.nb_.get())));;
                if (m::abs((x_3847 - k_3846)) > 0.2) {
                    p_2_7851 = i64f(m::round(((f_3837.x0_.get() + (x_3847 * (f_3837.x1_.get() - f_3837.x0_.get()))) - f_3837.X_.get())));;
                    if (((p_2_7851 > 0) && ((p_2_7851 as f64) < m_3845.w_.get())) && (((m_3845.by_.r().geti(p_2_7851) - m_3845.ty_.r().geti(p_2_7851)) as f64) > (5.0 * m_3845.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7854 = a_2_7854 + 1;
            }
            f_3837.last_.set(x_3847);;
            f_3837.px_.set((f_3837.x0_.get() + (x_3847 * (f_3837.x1_.get() - f_3837.x0_.get()))));;
            p_3_7852 = self.f_cl_590_4(i64f(m::round((f_3837.px_.get() - f_3837.X_.get()))), 0, (m_3845.w_.get() - 1.0));;
            {  let t14 = (if (m_3845.by_.r().getif(p_3_7852) < 0) { (f_3837.base_.get() - (8.0 * m_3845.sy_.get())) } else { ((m_3845.Y_.get() + (m_3845.ty_.r().getif(p_3_7852) as f64)) + (((m_3845.by_.r().getif(p_3_7852) - m_3845.ty_.r().getif(p_3_7852)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3837.nb_.get(), f_3837.id_.get()))))) }); f_3837.py_.set(t14); };
            {  let t15 = f_3837.nb_.get(); let n_ = t15 + 1.0; f_3837.nb_.set(n_);  };
        }
        a_3_7855 = 0.0;;
        f_3837.bolt_.set(1e-9);;
        if (f_3837.ub_.get() < 2.4) {
            p_4_7853 = self.g_PUL_3716.getf(((((f_3837.nb_.get() * 2.0) + f_3837.id_.get()) + f_3837.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3715.getf(f_3837.bs_.get())) {
                p_4_7853 = self.g_PUL_3716.get(((i32f(f_3837.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7860 = 0;;
            'l2: while (i_3_7860 < p_4_7853.len()) {
                'c2: {
                    u_2_7856 = (f_3837.ub_.get() - p_4_7853.at(i_3_7860)[0]);;
                    if (u_2_7856 < 0.0) {
                        break 'c2;
                    }
                    u_3_7857 = ((if (u_2_7856 < 0.07) { (u_2_7856 / 0.07) } else { m::exp(((-(u_2_7856 - 0.07)) * 4.2)) }) * p_4_7853.at(i_3_7860)[1]);;
                    if (u_3_7857 >= a_3_7855) {
                        a_3_7855 = u_3_7857;;
                        {  let t16 = ((if (((i_3_7860 != 0) && same(f_3837.bid_.get(), f_3837.nb_.get())) && tr(f_3837.pn_.get())) { f_3837.bx_.get() } else { f_3837.px_.get() }) + (((self.f_hs_588_0(f_3837.nb_.get(), i_3_7860) - 0.5) * 17.0) * m_3845.sx_.get())); f_3837.fx_.set(t16); };
                        {  let t17 = (f_3837.py_.get() + (((self.f_hs_588_0(f_3837.nb_.get(), (i_3_7860 + 5)) - 0.5) * 6.0) * m_3845.sy_.get())); f_3837.fy_.set(t17); };
                    }
                }
                i_3_7860 = i_3_7860 + 1;
            }
            if tr(self.g_BLT_3715.getf(f_3837.bs_.get())) {
                u_4_7858 = ((f_3837.ub_.get() - p_4_7853.at(1)[0]) - 0.03);;
                k_3_7862 = (0.11 + (0.09 * self.f_hs_588_0(f_3837.nb_.get(), 9)));;
                if (u_4_7858 >= 0.0) {
                    f_3837.bolt_.set((if (u_4_7858 < k_3_7862) { 1.0 } else { m::exp(((-(u_4_7858 - k_3_7862)) * 6.0)) }));;
                }
                if (f_3837.bolt_.get() < 0.03) {
                    f_3837.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7863 = (self.f_cl_590_1(((w_2_7850 - 0.7) * 5.0), 0, 1) * f_3837.gain_.get());;
        f_3837.flash_.set((if (a_3_7855 < 0.02) { 1e-9 } else { (a_3_7855 * k_4_7863) }));;
        {  let t18 = f_3837.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7863)); f_3837.bolt_.set(t19);  };
        return f_3837.clone();
    }

    fn f_lum_601(&self, c_3882: &Arr<f64>) -> f64 {
        return ((((c_3882.get(0) * 0.3) + (c_3882.get(1) * 0.59)) + (c_3882.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3883: &R<S20>, hw_3884: [f64; 3], sky_3885: &Arr<Arr<f64>>, tones_3886: &Arr<Arr<f64>>) {
        let mut c_3887: Ta<f64> = <Ta<f64>>::u();
        let mut i_3888: i64 = 0;
        let mut n_3889: i64 = 0;
        let mut u_3890: f64 = f64::NAN;
        let mut k_3891: i64 = 0;
        let mut a_3892: Arr<f64> = <Arr<f64>>::u();
        let mut b_3893: Arr<f64> = <Arr<f64>>::u();
        let mut s_3894: f64 = f64::NAN;
        let mut g_3895: f64 = f64::NAN;
        let mut u_2_7880: f64 = f64::NAN;
        let mut u_4_7882: f64 = f64::NAN;
        let mut n_2_7884: i64 = 0;
        let mut n_3_7885: i64 = 0;
        c_3887 = f_3883.c_.get();
        i_3888 = 0;;
        'l1: while (i_3888 < 8) {
            if tones_3886.clone().some() {
                u_3890 = (((i_3888 as f64) / 7.0) * ((tones_3886.len() - 1) as f64));;
                k_3891 = (tones_3886.len() - 2).min(i64f(m::floor(u_3890)));;
                u_3890 = (u_3890 - (k_3891 as f64));;
                n_3889 = 0;;
                'l2: while (n_3889 < 3) {
                    c_3887.set(((i_3888 * 3) + n_3889), (tones_3886.at(k_3891).get(n_3889) + ((tones_3886.at((k_3891 + 1)).get(n_3889) - tones_3886.at(k_3891).get(n_3889)) * u_3890)));;
                    n_3889 = n_3889 + 1;
                }
            } else {
                n_2_7884 = 0;;
                'l3: while (n_2_7884 < 3) {
                    c_3887.set(((i_3888 * 3) + n_2_7884), (((vg(&self.g_RAMP_3713.at(0).at(i_3888), n_2_7884) * hw_3884[0]) + (vg(&self.g_RAMP_3713.at(1).at(i_3888), n_2_7884) * hw_3884[1])) + (vg(&self.g_RAMP_3713.at(2).at(i_3888), n_2_7884) * hw_3884[2])));;
                    n_2_7884 = n_2_7884 + 1;
                }
                if sky_3885.clone().some() {
                    a_3892 = sky_3885.get(0);;
                    b_3893 = sky_3885.get((sky_3885.len() - 1));;
                    f_3883.q_.r().set(0, c_3887.get((i_3888 * 3)));;
                    f_3883.q_.r().set(1, c_3887.get(((i_3888 * 3) + 1)));;
                    f_3883.q_.r().set(2, c_3887.get(((i_3888 * 3) + 2)));;
                    u_2_7880 = ((i_3888 as f64) / 7.0);;
                    g_3895 = (self.f_lum_601(&f_3883.q_.get()) / ((self.f_lum_601(&a_3892) * (1.0 - u_2_7880)) + (self.f_lum_601(&b_3893) * u_2_7880)));;
                    n_3_7885 = 0;;
                    'l4: while (n_3_7885 < 3) {
                        s_3894 = m::min(255.0, (((a_3892.get(n_3_7885) * (1.0 - u_2_7880)) + (b_3893.get(n_3_7885) * u_2_7880)) * g_3895));;
                        { let t0 = ((i_3888 * 3) + n_3_7885); let t1 = c_3887.get(t0); let t2 = (t1 + ((s_3894 - c_3887.get(((i_3888 * 3) + n_3_7885))) * f_3883.tint_.get())); c_3887.set(t0, t2);  };
                        n_3_7885 = n_3_7885 + 1;
                    }
                }
            }
            i_3888 = i_3888 + 1;
        }
        'l5: while (i_3888 < 11) {
            u_4_7882 = vg(&([0.5, 0.85, 1.0]), (i_3888 - 8));;
            c_3887.set((i_3888 * 3), (c_3887.get(21) + ((255.0 - c_3887.get(21)) * u_4_7882)));;
            c_3887.set(((i_3888 * 3) + 1), (c_3887.get(22) + ((251.0 - c_3887.get(22)) * u_4_7882)));;
            c_3887.set(((i_3888 * 3) + 2), (c_3887.get(23) + (((240.0 + (14.0 * hw_3884[2])) - c_3887.get(23)) * u_4_7882)));;
            i_3888 = i_3888 + 1;
        }
    }

    fn f_boil_600(&self, f_3849: &R<S20>, hw_3850: [f64; 3]) {
        let mut m_3851: R<S26> = <R<S26>>::u();
        let mut w_3852: f64 = f64::NAN;
        let mut h_3853: f64 = f64::NAN;
        let mut s_3854: f64 = f64::NAN;
        let mut A_3855: Ta<f32> = <Ta<f32>>::u();
        let mut H_3856: Ta<f32> = <Ta<f32>>::u();
        let mut U_3857: Ta<f32> = <Ta<f32>>::u();
        let mut r_3858: f64 = f64::NAN;
        let mut x_3859: i64 = 0;
        let mut y_3860: f64 = f64::NAN;
        let mut p_3861: f64 = f64::NAN;
        let mut q_3862: f64 = f64::NAN;
        let mut X_3863: f64 = f64::NAN;
        let mut Y_3864: f64 = f64::NAN;
        let mut i_3865: i64 = 0;
        let mut j_3866: i64 = 0;
        let mut u_3867: f64 = f64::NAN;
        let mut v_3868: f64 = f64::NAN;
        let mut a_3869: f64 = f64::NAN;
        let mut b_3870: f64 = f64::NAN;
        let mut c_3871: f64 = f64::NAN;
        let mut d_3872: f64 = f64::NAN;
        let mut e_3873: f64 = f64::NAN;
        let mut t_3874: f64 = f64::NAN;
        let mut fx_3875: f64 = f64::NAN;
        let mut fy_3876: f64 = f64::NAN;
        let mut ax_3877: f64 = f64::NAN;
        let mut ay_3878: f64 = f64::NAN;
        let mut hu_3879: f64 = f64::NAN;
        let mut hd_3880: f64 = f64::NAN;
        let mut g_3881: f64 = f64::NAN;
        let mut q_2_7867: f64 = f64::NAN;
        m_3851 = f_3849.m_.get();
        w_3852 = m_3851.w_.get();
        h_3853 = m_3851.h_.get();
        s_3854 = (w_3852 + 2.0);
        A_3855 = m_3851.A_.get();
        H_3856 = m_3851.H_.get();
        U_3857 = m_3851.U_.get();
        r_3858 = f_3849.row_.get();
        t_3874 = (f_3849.t_.get() + f_3849.id_.get());
        fx_3875 = (0.17 / m_3851.sx_.get());
        fy_3876 = (0.17 / m_3851.sy_.get());
        ax_3877 = (2.5 * m_3851.sx_.get());
        ay_3878 = (2.1 * m_3851.sy_.get());
        hu_3879 = hw_3850[1];
        hd_3880 = (hw_3850[0] + hw_3850[2]);
        y_3860 = (if tr(f_3849.fresh_.get()) { 0.0 } else { r_3858 });;
        'l1: while (y_3860 < h_3853) {
            g_3881 = (1.0 - ((0.6 * y_3860) / h_3853));;
            x_3859 = 0;;
            'l2: while ((x_3859 as f64) < w_3852) {
                'c2: {
                    p_3861 = ((y_3860 * w_3852) + (x_3859 as f64));;
                    q_3862 = ((((y_3860 + 1.0) * s_3854) + (x_3859 as f64)) + 1.0);;
                    if (((((A_3855.getf(q_3862) + A_3855.getf((q_3862 - 1.0))) + A_3855.getf((q_3862 + 1.0))) + A_3855.getf((q_3862 - s_3854))) + A_3855.getf((q_3862 + s_3854))) == 0.0) {
                        m_3851.a_.r().setif(p_3861, 0);;
                        break 'c2;
                    }
                    X_3863 = (((x_3859 + 1) as f64) + ((self.f_nz_591(((x_3859 as f64) * fx_3875), ((y_3860 * fy_3876) + (t_3874 * 0.1))) * ax_3877) * g_3881));;
                    Y_3864 = ((y_3860 + 1.0) + ((self.f_nz_591((((x_3859 as f64) * fx_3875) + 31.0), (((y_3860 * fy_3876) + (t_3874 * 0.13)) + 9.0)) * ay_3878) * g_3881));;
                    if (X_3863 < 1.0) {
                        X_3863 = 1.0;;
                    } else {
                        if (X_3863 > w_3852) {
                            X_3863 = w_3852;;
                        }
                    }
                    if (Y_3864 < 1.0) {
                        Y_3864 = 1.0;;
                    } else {
                        if (Y_3864 > h_3853) {
                            Y_3864 = h_3853;;
                        }
                    }
                    i_3865 = (i32f(X_3863) | i32i(0));;
                    j_3866 = (i32f(Y_3864) | i32i(0));;
                    u_3867 = (X_3863 - (i_3865 as f64));;
                    v_3868 = (Y_3864 - (j_3866 as f64));;
                    q_2_7867 = (((j_3866 as f64) * s_3854) + (i_3865 as f64));;
                    a_3869 = ((A_3855.getf(q_2_7867) * (1.0 - u_3867)) * (1.0 - v_3868));;
                    b_3870 = ((A_3855.getf((q_2_7867 + 1.0)) * u_3867) * (1.0 - v_3868));;
                    c_3871 = ((A_3855.getf((q_2_7867 + s_3854)) * (1.0 - u_3867)) * v_3868);;
                    d_3872 = ((A_3855.getf(((q_2_7867 + s_3854) + 1.0)) * u_3867) * v_3868);;
                    e_3873 = (((a_3869 + b_3870) + c_3871) + d_3872);;
                    if (e_3873 < 0.05) {
                        m_3851.a_.r().setif(p_3861, 0);;
                        break 'c2;
                    }
                    m_3851.a_.r().setf(p_3861, (if (e_3873 > 0.72) { 1.0 } else { ((e_3873 - 0.05) * 1.49) }));;
                    m_3851.t_.r().setf(p_3861, (((((((H_3856.getf(q_2_7867) * a_3869) + (H_3856.getf((q_2_7867 + 1.0)) * b_3870)) + (H_3856.getf((q_2_7867 + s_3854)) * c_3871)) + (H_3856.getf(((q_2_7867 + s_3854) + 1.0)) * d_3872)) * hd_3880) + (((((U_3857.getf(q_2_7867) * a_3869) + (U_3857.getf((q_2_7867 + 1.0)) * b_3870)) + (U_3857.getf((q_2_7867 + s_3854)) * c_3871)) + (U_3857.getf(((q_2_7867 + s_3854) + 1.0)) * d_3872)) * hu_3879)) / e_3873));;
                }
                x_3859 = x_3859 + 1;
            }
            y_3860 = (y_3860 + ((if tr(f_3849.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3849.row_.set(((r_3858 + 1.0) % 3.0));;
        f_3849.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3896: &R<S20>, x_3897: i64) -> f64 {
        return f_3896.ground_.get();
    }

    fn f_rain_604(&self, f_3898: &R<S20>, buf_3899: &Ta<u8>, bw_3900: f64, bh_3901: f64, X_3902: i64, mask_3903: &Arr<f64>) {
        let mut m_3904: R<S26> = <R<S26>>::u();
        let mut R_3905: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3906: i64 = 0;
        let mut x_3907: i64 = 0;
        let mut y_3908: f64 = f64::NAN;
        let mut r_3909: [f64; 4] = <[f64; 4]>::u();
        let mut a_3910: f64 = f64::NAN;
        let mut e_3911: f64 = f64::NAN;
        let mut j_3912: f64 = f64::NAN;
        let mut d_3913: i64 = 0;
        let mut xs_3914: i64 = 0;
        let mut x0_3915: f64 = f64::NAN;
        let mut x1_3916: f64 = f64::NAN;
        let mut sl_3917: f64 = f64::NAN;
        let mut n_3918: f64 = f64::NAN;
        let mut c_3919: Ta<f64> = <Ta<f64>>::u();
        let mut K_3920: f64 = f64::NAN;
        m_3904 = f_3898.m_.get();
        R_3905 = m_3904.rn_.get();
        c_3919 = f_3898.c_.get();
        K_3920 = (148.0 * m_3904.sx_.get());
        i_3906 = 0;;
        'l1: while (i_3906 < R_3905.len()) {
            r_3909 = R_3905.get(i_3906);;
            x0_3915 = ((if m_3904.fl_.get() { (((148 - 10) as f64) - r_3909[1]) } else { (r_3909[0] + 10.0) }) * m_3904.sx_.get());;
            x1_3916 = ((if m_3904.fl_.get() { (((148 - 10) as f64) - r_3909[0]) } else { (r_3909[1] + 10.0) }) * m_3904.sx_.get());;
            sl_3917 = (((if m_3904.fl_.get() { (-1) } else { 1 }) as f64) * r_3909[3]);;
            x_3907 = i64f(m::ceil(x0_3915));;
            'l2: while (((x_3907 as f64) < x1_3916) && ((x_3907 as f64) < K_3920)) {
                'c2: {
                    if (m_3904.by_.r().geti(x_3907) < 0) {
                        break 'c2;
                    }
                    e_3911 = ((m::min(m::min(1.0, ((((x_3907 as f64) - x0_3915) + 1.0) / (7.0 * m_3904.sx_.get()))), ((x1_3916 - (x_3907 as f64)) / (7.0 * m_3904.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3907 as f64) * 0.23) / m_3904.sx_.get()) + 7.0), ((f_3898.t_.get() * 0.14) + ((i_3906 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3907 as f64) * 0.7), ((f_3898.t_.get() * 0.3) + 20.0))))) * f_3898.rain_.get());;
                    if (e_3911 <= 0.02) {
                        break 'c2;
                    }
                    y_3908 = (m_3904.Y_.get() + (m_3904.by_.r().geti(x_3907) as f64));;
                    n_3918 = m::min((r_3909[2] * m_3904.sy_.get()), ((self.f_gnd_603_0(&f_3898, (x_3907 + X_3902)) - y_3908) + 1.0));;
                    d_3913 = 0;;
                    'l3: while ((d_3913 as f64) < n_3918) {
                        'c3: {
                            xs_3914 = ((X_3902 + x_3907) - i64f(m::round(((((y_3908 + (d_3913 as f64)) - m_3904.Y_.get()) - (26.0 * m_3904.sy_.get())) * sl_3917))));;
                            if (((((((xs_3914 as f64) < f_3898.x0_.get()) || ((xs_3914 as f64) >= f_3898.x1_.get())) || ((y_3908 + (d_3913 as f64)) < f_3898.y0_.get())) || ((y_3908 + (d_3913 as f64)) >= f_3898.y1_.get())) || ((y_3908 + (d_3913 as f64)) >= bh_3901)) || (mask_3903.clone().some() && !tr(mask_3903.getf((((y_3908 + (d_3913 as f64)) * bw_3900) + (xs_3914 as f64)))))) {
                                break 'c3;
                            }
                            a_3910 = (e_3911 * (1.0 - ((d_3913 as f64) / n_3918)));;
                            j_3912 = ((((y_3908 + (d_3913 as f64)) * bw_3900) + (xs_3914 as f64)) * 3.0);;
                            { let t0 = j_3912; let t1 = buf_3899.getif(t0); let t2 = ((t1 as f64) + ((c_3919.get(6) - (buf_3899.getif(j_3912) as f64)) * a_3910)); buf_3899.setf(t0, t2);  };
                            { let t3 = (j_3912 + 1.0); let t4 = buf_3899.getif(t3); let t5 = ((t4 as f64) + ((c_3919.get(7) - (buf_3899.getif((j_3912 + 1.0)) as f64)) * a_3910)); buf_3899.setf(t3, t5);  };
                            { let t6 = (j_3912 + 2.0); let t7 = buf_3899.getif(t6); let t8 = ((t7 as f64) + ((c_3919.get(8) - (buf_3899.getif((j_3912 + 2.0)) as f64)) * a_3910)); buf_3899.setf(t6, t8);  };
                        }
                        d_3913 = d_3913 + 1;
                    }
                }
                x_3907 = x_3907 + 1;
            }
            i_3906 = i_3906 + 1;
        }
    }

    fn f_R_607(&self, sd_3927: f64, r_3938: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3927, (50 + { let o_ = r_3938.get(); r_3938.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3952: i64, y_3953: f64, a_3954: f64, f_3921: &R<S20>) {
        if (f_3921.pn_.get() < 200.0) {
            f_3921.pp_.r().setif((f_3921.pn_.get() * 2.0), x_3952);;
            f_3921.pp_.r().setf(((f_3921.pn_.get() * 2.0) + 1.0), y_3953);;
            { let t0 = f_3921.pa_.get(); let t2 = {  let t1 = f_3921.pn_.get(); let n_ = t1 + 1.0; f_3921.pn_.set(n_); t1 }; let t3 = a_3954; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3921: &R<S20>, X_3922: i64, bw_3923: f64, bh_3924: f64, mask_3925: &Arr<f64>) {
        let mut m_3926: R<S26> = <R<S26>>::u();
        let mut sd_3927: f64 = f64::NAN;
        let mut i_3928: i64 = 0;
        let mut k_3929: i64 = 0;
        let mut x_3930: i64 = 0;
        let mut y_3931: f64 = f64::NAN;
        let mut y0_3932: f64 = f64::NAN;
        let mut g_3933: f64 = f64::NAN;
        let mut n_3934: i64 = 0;
        let mut d_3935: i64 = 0;
        let mut v_3936: f64 = f64::NAN;
        let mut run_3937: f64 = f64::NAN;
        let r_3938 = Cell::new(0);
        let mut bn_3939: i64 = 0;
        let mut bx_3940: f64 = f64::NAN;
        let mut by_3941: f64 = f64::NAN;
        let mut len_3942: f64 = f64::NAN;
        let mut ok_3943: i64 = 0;
        let mut S_3944: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3945: i64 = 0;
        let mut best_3946: i64 = 0;
        let mut bo_3947: f64 = f64::NAN;
        let mut xx_3948: f64 = f64::NAN;
        let mut lean_3949: f64 = f64::NAN;
        let mut lean_2_7903: f64 = f64::NAN;
        let mut run_2_7904: i64 = 0;
        let mut x_3_7906: i64 = 0;
        let mut k_3_7908: i64 = 0;
        let mut k_4_7909: f64 = f64::NAN;
        let mut k_5_7910: i64 = 0;
        let mut k_6_7911: i64 = 0;
        let mut k_7_7912: i64 = 0;
        let mut y0_3_7914: f64 = f64::NAN;
        let mut g_3_7916: f64 = f64::NAN;
        let mut n_3_7918: f64 = f64::NAN;
        let mut y_3_7921: f64 = f64::NAN;
        let mut y_4_7922: i64 = 0;
        let mut v_3_7924: f64 = f64::NAN;
        let mut v_4_7925: f64 = f64::NAN;
        let mut xx_2_7926: f64 = f64::NAN;
        let mut d_2_7927: i64 = 0;
        let mut i_3_7929: i64 = 0;
        let mut bn_3_7931: i64 = 0;
        m_3926 = f_3921.m_.get();
        sd_3927 = ((f_3921.id_.get() + (f_3921.storm_.get() * 31.0)) + (f_3921.nb_.get() * 7.0));
        r_3938.set(0);
        S_3944 = Arr::<[f64; 3]>::of(vec![]);
        best_3946 = (-1);
        bo_3947 = -1.0;
        f_3921.pn_.set(0.0);;
        f_3921.bid_.set(f_3921.nb_.get());;
        lean_3949 = ((f_3921.free_.get()[0] + f_3921.free_.get()[1]) / 2.0);;
        run_3937 = (((f_3921.free_.get()[1] - f_3921.free_.get()[0]) * 0.5) + 6.0);;
        tr_3945 = 0;;
        'l1: while (tr_3945 < 18) {
            'c1: {
                x_3930 = i64f(m::round((lean_3949 + (((self.f_R_607(sd_3927, &r_3938) * 2.0) - 1.0) * run_3937))));;
                if (((x_3930 as f64) < (f_3921.x0_.get() + 4.0)) || ((x_3930 as f64) > (f_3921.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3929 = (x_3930 - X_3922);;
                if (((k_3929 < 0) || ((k_3929 as f64) >= m_3926.w_.get())) || (m_3926.by_.r().geti(k_3929) < 0)) {
                    break 'c1;
                }
                y0_3932 = (m_3926.Y_.get() + (m_3926.by_.r().geti(k_3929) as f64));;
                g_3933 = self.f_gnd_603_0(&f_3921, x_3930);;
                ok_3943 = { let a_ = 0; n_3934 = a_; a_ };;
                y_3931 = y0_3932;;
                'l2: while (y_3931 < g_3933) {
                    n_3934 = n_3934 + 1;
                    if (!mask_3925.clone().some() || ((tr(mask_3925.getf(((y_3931 * bw_3923) + (x_3930 as f64)))) && tr(mask_3925.getf((((y_3931 * bw_3923) + (x_3930 as f64)) + 2.0)))) && tr(mask_3925.getf((((y_3931 * bw_3923) + (x_3930 as f64)) - 2.0))))) {
                        ok_3943 = ok_3943 + 1;
                    }
                    y_3931 = y_3931 + 1.0;
                }
                if (n_3934 < 4) {
                    break 'c1;
                }
                v_3936 = (((((ok_3943 as f64) / (n_3934 as f64)) + (0.35 * m::min(1.0, (((m_3926.by_.r().geti(k_3929) - m_3926.ty_.r().geti(k_3929)) as f64) / (17.0 * m_3926.sy_.get()))))) - ((0.25 * m::abs(((x_3930 as f64) - f_3921.px_.get()))) / (f_3921.x1_.get() - f_3921.x0_.get()))) + (0.1 * self.f_R_607(sd_3927, &r_3938)));;
                if ((((ok_3943 as f64) / (n_3934 as f64)) > 0.6) && (v_3936 > bo_3947)) {
                    bo_3947 = v_3936;;
                    best_3946 = x_3930;;
                }
            }
            tr_3945 = tr_3945 + 1;
        }
        if (best_3946 < 0) {
            return;
        }
        x_3_7906 = best_3946;;
        k_3_7908 = (x_3_7906 - X_3922);;
        y0_3_7914 = (m_3926.Y_.get() + (m_3926.by_.r().geti(k_3_7908) as f64));;
        g_3_7916 = self.f_gnd_603_0(&f_3921, x_3_7906);;
        f_3921.bx_.set((x_3_7906 as f64));;
        f_3921.by_.set(y0_3_7914);;
        n_3_7918 = (g_3_7916 - y0_3_7914);;
        lean_2_7903 = ((self.f_R_607(sd_3927, &r_3938) - 0.5) * 0.7);;
        v_3_7924 = 0.0;;
        run_2_7904 = 0;;
        xx_3948 = (x_3_7906 as f64);;
        d_3935 = (if (self.f_R_607(sd_3927, &r_3938) < 0.5) { (-1) } else { 1 });;
        y_3_7921 = (y0_3_7914 - 3.0);;
        'l3: while (y_3_7921 < g_3_7916) {
            if ({ let o_ = run_2_7904; run_2_7904 = o_ - 1; o_ } <= 0) {
                d_3935 = (if (m::abs((xx_3948 - (x_3_7906 as f64))) > (3.0 + (n_3_7918 * 0.2))) { (if (xx_3948 > (x_3_7906 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3927, &r_3938) < 0.72) { (-d_3935) } else { d_3935 }) });;
                k_4_7909 = self.f_R_607(sd_3927, &r_3938);;
                v_3_7924 = (((d_3935 as f64) * (if (k_4_7909 < 0.3) { 0.2 } else { (if (k_4_7909 < 0.65) { 0.5 } else { (if (k_4_7909 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7903);;
                run_2_7904 = (if ((v_3_7924 * v_3_7924) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3927, &r_3938) * 3.6)))) });;
            }
            i_3928 = i64f(m::round(xx_3948));;
            xx_3948 = self.f_cl_590_0((xx_3948 + v_3_7924), (f_3921.x0_.get() + 1.0), (f_3921.x1_.get() - 2.0));;
            k_5_7910 = i64f(m::round(xx_3948));;
            self.f_put_606(i_3928, y_3_7921, (if (y_3_7921 < y0_3_7914) { (0.35 + (0.2 * ((y_3_7921 - y0_3_7914) + 3.0))) } else { 1.0 }), &f_3921);
            if ((k_5_7910 - i_3928).abs() > 1) {
                bn_3939 = (i_3928 + (if (k_5_7910 > i_3928) { 1 } else { (-1) }));;
                'l4: while (bn_3939 != k_5_7910) {
                    self.f_put_606(bn_3939, y_3_7921, (if (y_3_7921 < y0_3_7914) { 0.4 } else { 1.0 }), &f_3921);
                    bn_3939 = (bn_3939 + (if (k_5_7910 > i_3928) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3944.push([(i_3928 as f64), y_3_7921, v_3_7924]);
            y_3_7921 = y_3_7921 + 1.0;
        }
        bn_3_7931 = (if (n_3_7918 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3927, &r_3938) * 2.99)))) });;
        i_3_7929 = 0;;
        'l5: while (i_3_7929 < bn_3_7931) {
            'c5: {
                k_6_7911 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7929 as f64) + (self.f_R_607(sd_3927, &r_3938) * 0.8))) / (bn_3_7931 as f64))) * n_3_7918))));;
                if (k_6_7911 >= (S_3944.len() - 2)) {
                    break 'c5;
                }
                bx_3940 = S_3944.at(k_6_7911)[0];;
                by_3941 = S_3944.at(k_6_7911)[1];;
                d_2_7927 = (if ((i_3_7929 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3927, 3) < 0.5) {
                    d_2_7927 = (-d_2_7927);;
                }
                len_3942 = m::min(((g_3_7916 - 1.0) - by_3941), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3927, &r_3938))) * n_3_7918)))) as f64));;
                v_4_7925 = ((d_2_7927 as f64) * (0.8 + (self.f_R_607(sd_3927, &r_3938) * 0.7)));;
                xx_2_7926 = (bx_3940 + (d_2_7927 as f64));;
                y_4_7922 = 1;;
                'l6: while ((y_4_7922 as f64) <= len_3942) {
                    self.f_put_606(i64f(m::round(xx_2_7926)), (by_3941 + (y_4_7922 as f64)), (0.72 - ((0.5 * (y_4_7922 as f64)) / len_3942)), &f_3921);
                    k_7_7912 = i64f(m::round(xx_2_7926));;
                    xx_2_7926 = (xx_2_7926 + (v_4_7925 * (0.45 + (1.0 * self.f_R_607(sd_3927, &r_3938)))));;
                    if ((((i64f(m::round(xx_2_7926)) - k_7_7912)).abs() > 1) && ((y_4_7922 as f64) < len_3942)) {
                        self.f_put_606((k_7_7912 + d_2_7927), (by_3941 + (y_4_7922 as f64)), (0.66 - ((0.5 * (y_4_7922 as f64)) / len_3942)), &f_3921);
                    }
                    y_4_7922 = y_4_7922 + 1;
                }
            }
            i_3_7929 = i_3_7929 + 1;
        }
    }

    fn f_dot_609(&self, x_3975: i64, y_3976: i64, r_3977: f64, g_3978: f64, bl_3979: f64, a_3980: f64, f_3955: &R<S20>, bh_3958: f64, mask_3961: &Arr<f64>, bw_3957: f64, buf_3956: &Ta<u8>) {
        let mut j_6631: f64 = f64::NAN;
        if ((((((x_3975 as f64) < f_3955.x0_.get()) || ((x_3975 as f64) >= f_3955.x1_.get())) || ((y_3976 as f64) < f_3955.y0_.get())) || ((y_3976 as f64) >= bh_3958)) || (mask_3961.clone().some() && !tr(mask_3961.getf((((y_3976 as f64) * bw_3957) + (x_3975 as f64)))))) {
            return;
        }
        j_6631 = ((((y_3976 as f64) * bw_3957) + (x_3975 as f64)) * 3.0);;
        { let t0 = j_6631; let t1 = buf_3956.getif(t0); let t2 = ((t1 as f64) + ((r_3977 - (buf_3956.getif(j_6631) as f64)) * a_3980)); buf_3956.setf(t0, t2);  };
        { let t3 = (j_6631 + 1.0); let t4 = buf_3956.getif(t3); let t5 = ((t4 as f64) + ((g_3978 - (buf_3956.getif((j_6631 + 1.0)) as f64)) * a_3980)); buf_3956.setf(t3, t5);  };
        { let t6 = (j_6631 + 2.0); let t7 = buf_3956.getif(t6); let t8 = ((t7 as f64) + ((bl_3979 - (buf_3956.getif((j_6631 + 2.0)) as f64)) * a_3980)); buf_3956.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3955: &R<S20>, buf_3956: &Ta<u8>, bw_3957: f64, bh_3958: f64, X_3959: i64, hw_3960: [f64; 3], mask_3961: &Arr<f64>) {
        let mut i_3962: i64 = 0;
        let mut x_3963: i64 = 0;
        let mut y_3964: i64 = 0;
        let mut a_3965: f64 = f64::NAN;
        let mut k_3967: i64 = 0;
        let mut b_3968: f64 = f64::NAN;
        let mut core_3969: f64 = f64::NAN;
        let mut hr_3970: f64 = f64::NAN;
        let mut hg_3971: i64 = 0;
        let mut hb_3972: f64 = f64::NAN;
        let mut q_3973: f64 = f64::NAN;
        let mut q_2_7939: f64 = f64::NAN;
        b_3968 = f_3955.bolt_.get();
        core_3969 = m::min(1.0, (b_3968 * 1.25));
        hr_3970 = (210.0 + (45.0 * hw_3960[1]));
        hg_3971 = 200;
        hb_3972 = (255.0 - (40.0 * hw_3960[1]));
        if !same(f_3955.bid_.get(), f_3955.nb_.get()) {
            self.f_forge_605(&f_3955, X_3959, bw_3957, bh_3958, &mask_3961);
        }
        k_3967 = 0;;
        'l1: while (k_3967 < 2) {
            i_3962 = 0;;
            'l2: while ((i_3962 as f64) < f_3955.pn_.get()) {
                x_3963 = f_3955.pp_.r().geti((i_3962 * 2));;
                y_3964 = f_3955.pp_.r().geti(((i_3962 * 2) + 1));;
                a_3965 = f_3955.pa_.r().get(i_3962);;
                if !(k_3967 != 0) {
                    q_3973 = (((0.3 * b_3968) * a_3965) * a_3965);;
                    if (q_3973 > 0.02) {
                        self.f_dot_609((x_3963 - 1), y_3964, hr_3970, (hg_3971 as f64), hb_3972, q_3973, &f_3955, bh_3958, &mask_3961, bw_3957, &buf_3956);
                        self.f_dot_609((x_3963 + 1), y_3964, hr_3970, (hg_3971 as f64), hb_3972, q_3973, &f_3955, bh_3958, &mask_3961, bw_3957, &buf_3956);
                    }
                } else {
                    q_2_7939 = self.f_cl_590_1(((b_3968 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3963, y_3964, (hr_3970 + ((255.0 - hr_3970) * q_2_7939)), ((hg_3971 as f64) + (((254 - hg_3971) as f64) * q_2_7939)), (hb_3972 + ((246.0 - hb_3972) * q_2_7939)), (core_3969 * a_3965), &f_3955, bh_3958, &mask_3961, bw_3957, &buf_3956);
                }
                i_3962 = i_3962 + 1;
            }
            k_3967 = k_3967 + 1;
        }
    }

    fn f_draw_610(&self, f_3981: &R<S20>, buf_3982: &Ta<u8>, bw_3983: f64, bh_3984: f64, hw_3985: [f64; 3], sky_3986: &Arr<Arr<f64>>, tones_3987: &Arr<Arr<f64>>, mask_3988: &Arr<f64>) {
        let mut m_3989: R<S26> = <R<S26>>::u();
        let mut c_3990: Ta<f64> = <Ta<f64>>::u();
        let mut w_3991: f64 = f64::NAN;
        let mut h_3992: f64 = f64::NAN;
        let mut X_3993: i64 = 0;
        let mut Y_3994: f64 = f64::NAN;
        let mut x_3995: f64 = f64::NAN;
        let mut y_3996: i64 = 0;
        let mut p_3997: f64 = f64::NAN;
        let mut a_3998: f64 = f64::NAN;
        let mut v_3999: f64 = f64::NAN;
        let mut g_4000: f64 = f64::NAN;
        let mut i_4001: i64 = 0;
        let mut j_4002: f64 = f64::NAN;
        let mut k_4003: f64 = f64::NAN;
        let mut q_4004: f64 = f64::NAN;
        let mut n_4005: f64 = f64::NAN;
        let mut H_4006: f64 = f64::NAN;
        let mut xa_4007: f64 = f64::NAN;
        let mut xb_4008: f64 = f64::NAN;
        let mut F_4009: f64 = f64::NAN;
        let mut e_4010: i64 = 0;
        let mut Z_4011: f64 = f64::NAN;
        let mut E_4012: R<S27> = <R<S27>>::u();
        let mut L_4013: f64 = f64::NAN;
        let mut M_4014: f64 = f64::NAN;
        let mut R_4015: f64 = f64::NAN;
        let mut lv_4016: f64 = f64::NAN;
        let mut hz_4017: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7941: f64 = f64::NAN;
        let mut R_2_7942: f64 = f64::NAN;
        let mut x_3_7945: f64 = f64::NAN;
        let mut x_4_7946: f64 = f64::NAN;
        let mut v_3_7948: f64 = f64::NAN;
        let mut v_4_7949: f64 = f64::NAN;
        let mut v_5_7950: f64 = f64::NAN;
        let mut v_6_7951: f64 = f64::NAN;
        let mut v_7_7952: f64 = f64::NAN;
        let mut v_8_7953: f64 = f64::NAN;
        let mut y_3_7955: f64 = f64::NAN;
        let mut y_4_7956: f64 = f64::NAN;
        let mut E_2_7958: R<S27> = <R<S27>>::u();
        let mut q_2_7959: f64 = f64::NAN;
        let mut p_3_7961: f64 = f64::NAN;
        let mut j_3_7964: f64 = f64::NAN;
        let mut i_3_7968: f64 = f64::NAN;
        m_3989 = f_3981.m_.get();
        c_3990 = f_3981.c_.get();
        e_4010 = 0;
        Z_4011 = m::min(1.0, (f_3981.sl_.get() * 7.0));
        lv_4016 = f_3981.levels_.get();
        if (!tr(f_3981.on_.get()) || !m_3989.clone().some()) {
            return;
        }
        w_3991 = m_3989.w_.get();;
        h_3992 = m_3989.h_.get();;
        L_4013 = m_3989.L_.r().get(0);;
        M_4014 = m_3989.L_.r().get(1);;
        X_3993 = i64f(m::round(f_3981.X_.get()));;
        Y_3994 = m_3989.Y_.get();;
        self.f_ramp_602(&f_3981, hw_3985, &sky_3986, &tones_3987);
        self.f_boil_600(&f_3981, hw_3985);
        hz_4017 = (if sky_3986.clone().some() { sky_3986.get((sky_3986.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3981.rain_.get() > 0.0) {
            self.f_rain_604(&f_3981, &buf_3982, bw_3983, bh_3984, X_3993, &mask_3988);
        }
        F_4009 = f_3981.flash_.get();;
        if (F_4009 > 0.01) {
            R_4015 = ((15.0 * m_3989.sx_.get()) + 2.0);;
            x_3995 = (-L_4013);;
            'l1: while (x_3995 < (w_3991 + M_4014)) {
                v_3999 = (((x_3995 + (X_3993 as f64)) - f_3981.fx_.get()) / R_4015);;
                m_3989.gx_.r().setf((x_3995 + 50.0), m::exp(((-v_3999) * v_3999)));;
                x_3995 = x_3995 + 1.0;
            }
            R_2_7942 = ((10.0 * m_3989.sy_.get()) + 1.5);;
            y_3996 = 0;;
            'l2: while ((y_3996 as f64) < h_3992) {
                v_3_7948 = ((((y_3996 as f64) + Y_3994) - f_3981.fy_.get()) / R_2_7942);;
                if (v_3_7948 > 0.0) {
                    v_3_7948 = (v_3_7948 * 1.15);;
                }
                m_3989.gy_.r().set(y_3996, m::exp(((-v_3_7948) * v_3_7948)));;
                y_3996 = y_3996 + 1;
            }
        } else {
            F_4009 = 0.0;;
        }
        xa_4007 = m::max((-L_4013), (f_3981.x0_.get() - (X_3993 as f64)));;
        xb_4008 = m::min((w_3991 + M_4014), (f_3981.x1_.get() - (X_3993 as f64)));;
        y_3_7955 = m::max(0.0, (f_3981.y0_.get() - Y_3994));;
        'l3: while (((y_3_7955 < h_3992) && ((y_3_7955 + Y_3994) < f_3981.y1_.get())) && ((y_3_7955 + Y_3994) < bh_3984)) {
            H_4006 = (if hz_4017.clone().some() { (f_3981.haze_.get() * self.f_cl_590_1(((y_3_7955 - (20.0 * m_3989.sy_.get())) / (14.0 * m_3989.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7945 = xa_4007;;
            'l4: while (x_3_7945 < xb_4008) {
                'c4: {
                    e_2_7941 = 0.0;;
                    if ((x_3_7945 < 0.0) || (x_3_7945 >= w_3991)) {
                        E_4012 = m_3989.en_.r().get((if (x_3_7945 < 0.0) { 0 } else { 1 }));;
                        q_4004 = (if (x_3_7945 < 0.0) { (((y_3_7955 * L_4013) - 1.0) - x_3_7945) } else { (((y_3_7955 * M_4014) + x_3_7945) - w_3991) });;
                        if (E_4012.k_.r().getf(q_4004) == 0.0) {
                            break 'c4;
                        }
                        p_3997 = (E_4012.p_.r().getif(q_4004) as f64);;
                        a_3998 = (m_3989.a_.r().getf(p_3997) * E_4012.k_.r().getf(q_4004));;
                        e_2_7941 = E_4012.m_.r().getf((if (x_3_7945 < 0.0) { (-1.0 - x_3_7945) } else { (x_3_7945 - w_3991) }));;
                    } else {
                        p_3997 = ((y_3_7955 * w_3991) + x_3_7945);;
                        a_3998 = m_3989.a_.r().getf(p_3997);;
                        if (Z_4011 > 0.0) {
                            a_3998 = (a_3998 * (1.0 - (Z_4011 * m_3989.F_.r().getf(p_3997))));;
                            if (x_3_7945 < 3.0) {
                                p_3997 = (p_3997 + (3.0 - x_3_7945));;
                            } else {
                                if (x_3_7945 > (w_3991 - 4.0)) {
                                    p_3997 = (p_3997 - ((x_3_7945 - w_3991) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3998 == 0.0) {
                        break 'c4;
                    }
                    j_4002 = ((((y_3_7955 + Y_3994) * bw_3983) + x_3_7945) + (X_3993 as f64));;
                    if (mask_3988.clone().some() && !tr(mask_3988.getf(j_4002))) {
                        break 'c4;
                    }
                    v_4_7949 = (m_3989.t_.r().getf(p_3997) * 7.4);;
                    if (e_2_7941 != 0.0) {
                        v_4_7949 = (v_4_7949 + ((E_4012.v_.r().getf(q_4004) - v_4_7949) * e_2_7941));;
                    }
                    g_4000 = 0.0;;
                    if (F_4009 > 0.0) {
                        g_4000 = (m_3989.gx_.r().getf((x_3_7945 + 50.0)) * m_3989.gy_.r().getf(y_3_7955));;
                        v_4_7949 = (v_4_7949 + ((F_4009 * ((g_4000 * (2.1 + (0.5 * v_4_7949))) + 0.45)) * (if tr(lv_4016) { 0.55 } else { 1.0 })));;
                        g_4000 = (g_4000 * (F_4009 * 0.35));;
                    }
                    if tr(lv_4016) {
                        if (a_3998 < 0.5) {
                            break 'c4;
                        }
                        a_3998 = 1.0;;
                        v_5_7950 = ((((i64f(m::floor(((v_4_7949 / 8.0) * lv_4016))) as f64) + 0.5) / lv_4016) * 7.99);;
                        if ((v_5_7950 > 7.99) && (F_4009 == 0.0)) {
                            v_5_7950 = 7.99;;
                        }
                        k_4003 = (v_5_7950 - ((i32f(v_5_7950) | i32i(0)) as f64));;
                        i_4001 = (i32f(v_5_7950) | i32i(0));;
                    } else {
                        i_4001 = (i32f(v_4_7949) | i32i(0));;
                        v_4_7949 = (v_4_7949 - (i_4001 as f64));;
                        k_4003 = (if (i_4001 > 6) { v_4_7949 } else { (if (v_4_7949 > 0.68) { ((v_4_7949 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_4001 > 7) && (F_4009 == 0.0)) {
                        i_4001 = 7;;
                        k_4003 = 0.0;;
                    } else {
                        if (i_4001 > 8) {
                            i_4001 = 9;;
                            k_4003 = 0.0;;
                        }
                    }
                    q_4004 = ((i_4001 * 3) as f64);;
                    j_4002 = (j_4002 * 3.0);;
                    n_4005 = (H_4006 * (1.0 - g_4000));;
                    v_6_7951 = (c_3990.getf(q_4004) + ((c_3990.getf((q_4004 + 3.0)) - c_3990.getf(q_4004)) * k_4003));;
                    if (n_4005 > 0.0) {
                        v_6_7951 = (v_6_7951 + ((hz_4017.get(0) - v_6_7951) * n_4005));;
                    }
                    { let t0 = j_4002; let t1 = buf_3982.getif(t0); let t2 = ((t1 as f64) + ((v_6_7951 - (buf_3982.getif(j_4002) as f64)) * a_3998)); buf_3982.setf(t0, t2);  };
                    v_7_7952 = (c_3990.getf((q_4004 + 1.0)) + ((c_3990.getf((q_4004 + 4.0)) - c_3990.getf((q_4004 + 1.0))) * k_4003));;
                    if (n_4005 > 0.0) {
                        v_7_7952 = (v_7_7952 + ((hz_4017.get(1) - v_7_7952) * n_4005));;
                    }
                    { let t3 = (j_4002 + 1.0); let t4 = buf_3982.getif(t3); let t5 = ((t4 as f64) + ((v_7_7952 - (buf_3982.getif((j_4002 + 1.0)) as f64)) * a_3998)); buf_3982.setf(t3, t5);  };
                    v_8_7953 = (c_3990.getf((q_4004 + 2.0)) + ((c_3990.getf((q_4004 + 5.0)) - c_3990.getf((q_4004 + 2.0))) * k_4003));;
                    if (n_4005 > 0.0) {
                        v_8_7953 = (v_8_7953 + ((hz_4017.get(2) - v_8_7953) * n_4005));;
                    }
                    { let t6 = (j_4002 + 2.0); let t7 = buf_3982.getif(t6); let t8 = ((t7 as f64) + ((v_8_7953 - (buf_3982.getif((j_4002 + 2.0)) as f64)) * a_3998)); buf_3982.setf(t6, t8);  };
                }
                x_3_7945 = x_3_7945 + 1.0;
            }
            y_3_7955 = y_3_7955 + 1.0;
        }
        if ((m_3989.c_.get() == 2.0) && (Y_3994 > f_3981.y0_.get())) {
            y_4_7956 = f_3981.y0_.get();;
            'l5: while (y_4_7956 < Y_3994) {
                x_4_7946 = f_3981.x0_.get();;
                'l6: while (x_4_7946 < f_3981.x1_.get()) {
                    'c6: {
                        p_3_7961 = (x_4_7946 - (X_3993 as f64));;
                        if ((p_3_7961 < (-L_4013)) || (p_3_7961 >= (w_3991 + M_4014))) {
                            break 'c6;
                        }
                        if ((p_3_7961 < 0.0) || (p_3_7961 >= w_3991)) {
                            E_2_7958 = m_3989.en_.r().get((if (p_3_7961 < 0.0) { 0 } else { 1 }));;
                            q_2_7959 = (if (p_3_7961 < 0.0) { (-1.0 - p_3_7961) } else { (p_3_7961 - w_3991) });;
                            if ((E_2_7958.k_.r().getf(q_2_7959) * m_3989.a_.r().get(E_2_7958.p_.r().getif(q_2_7959))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3989.a_.r().getf(p_3_7961) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7964 = (((y_4_7956 * bw_3983) + x_4_7946) * 3.0);;
                        if (mask_3988.clone().some() && !tr(mask_3988.getf((j_3_7964 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7968 = (((Y_3994 * bw_3983) + x_4_7946) * 3.0);;
                        buf_3982.setif(j_3_7964, buf_3982.getif(i_3_7968));;
                        buf_3982.setif((j_3_7964 + 1.0), buf_3982.getif((i_3_7968 + 1.0)));;
                        buf_3982.setif((j_3_7964 + 2.0), buf_3982.getif((i_3_7968 + 2.0)));;
                    }
                    x_4_7946 = x_4_7946 + 1.0;
                }
                y_4_7956 = y_4_7956 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3715.getf(f_3981.bs_.get())) && (f_3981.ub_.get() < 0.3)) && !same(f_3981.bid_.get(), f_3981.nb_.get())) {
            self.f_forge_605(&f_3981, X_3993, bw_3983, bh_3984, &mask_3988);
        }
        if (f_3981.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3981, &buf_3982, bw_3983, bh_3984, X_3993, hw_3985, &mask_3988);
        }
    }

    fn f_clouds_885(&self, bg_6196: &Arr<Arr<f64>>) {
        let mut k0_6197: f64 = f64::NAN;
        let mut X_6198: f64 = f64::NAN;
        let mut i_6199: i64 = 0;
        let mut a_6200: Arr<f64> = <Arr<f64>>::u();
        let mut D_6201: f64 = f64::NAN;
        let mut wt_6202: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6203: Arr<f64> = <Arr<f64>>::u();
        let mut warm_6204: Arr<f64> = <Arr<f64>>::u();
        let mut A_6205: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6206: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B2_6207: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sf_6208: R<S20> = <R<S20>>::u();
        let mut RB_6209: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6210: i64 = 0;
        let mut y_6211: i64 = 0;
        let mut u_6212: f64 = f64::NAN;
        let mut A_2_8902: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_3_8903: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_4_8904: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_5_8905: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_6_8906: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_7_8907: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_8_8908: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_9_8909: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_2_8910: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_3_8911: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_4_8912: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_5_8913: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6_8914: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k0_2_8915: f64 = f64::NAN;
        let mut k0_3_8916: f64 = f64::NAN;
        let mut k0_4_8917: f64 = f64::NAN;
        let mut k0_5_8918: f64 = f64::NAN;
        let mut k0_6_8919: f64 = f64::NAN;
        let mut k0_7_8920: f64 = f64::NAN;
        let mut k0_8_8921: f64 = f64::NAN;
        let mut k0_9_8922: f64 = f64::NAN;
        let mut X_2_8924: f64 = f64::NAN;
        let mut X_4_8926: f64 = f64::NAN;
        let mut i_3_8928: i64 = 0;
        let mut a_3_8930: Arr<f64> = <Arr<f64>>::u();
        let mut a_4_8931: i64 = 0;
        D_6201 = (36.0 + (36.0 * m::sin((self.g_S_5845.r().d[24].get() * 0.012))));
        wt_6202 = self.f_mx_832(&self.g_snow_5864.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.5);
        sd_6203 = self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[9].get(), 0.3);
        warm_6204 = self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 120.0, 80.0]), 0.35);
        A_6205 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[6].get(), 0.35), self.f_mx_832(&wt_6202, &self.g_P_5846.r().d[7].get(), 0.62), self.f_mx_832(&wt_6202, &self.g_P_5846.r().d[7].get(), 0.36), self.f_mx_832(&wt_6202, &self.g_P_5846.r().d[5].get(), 0.14), wt_6202.clone()]);;
        B_6206 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.5), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &warm_6204, 0.3), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &warm_6204, 0.55), self.f_mx_832(&warm_6204, &self.g_low_5865.get(), 0.5), self.f_mx_832(&self.g_low_5865.get(), &wt_6202, 0.4)]);;
        if (self.g_wn_5856.get() > 0.5) {
            A_6205 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.6), self.g_P_5846.r().d[7].get(), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.6), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_P_5846.r().d[8].get(), 0.4), self.f_mx_832(&self.g_P_5846.r().d[4].get(), &self.g_P_5846.r().d[8].get(), 0.7)]);;
        }
        k0_6197 = self.f_sm_830_3(self.g_w_5847.r().get(1), 0.02, 0.85);;
        if (k0_6197 > 0.01) {
            B2_6207 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[7].get(), &warm_6204, 0.3), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &warm_6204, 0.4), self.f_mx_832(&warm_6204, &self.g_low_5865.get(), 0.25), self.f_mx_832(&self.g_low_5865.get(), &wt_6202, 0.2), self.f_mx_832(&self.g_low_5865.get(), &wt_6202, 0.6)]);
            X_6198 = (self.f_mod_833(((self.g_S_5845.r().d[24].get() * 0.8) + 96.0), 216.0) - 88.0);;
            self.f_cld_877(&self.g_CM_5833.par_.get(), (X_6198 + ((1.0 - k0_6197) * 150.0)), 0.0, &A_6205, &B2_6207, self.g_wu_5855.get(), 1.0);
            X_2_8924 = (self.f_mod_833(((self.g_S_5845.r().d[24].get() * 0.8) + 210.0), 216.0) - 60.0);;
            self.f_cld_877(&self.g_CM_5833.par2_.get(), (X_2_8924 - ((1.0 - k0_6197) * 170.0)), 13.0, &A_6205, &B2_6207, self.g_wu_5855.get(), 1.0);
        }
        k0_2_8915 = self.f_sm_830_3(self.g_w_5847.r().get(2), 0.02, 0.8);;
        if (k0_2_8915 > 0.01) {
            i_6199 = 0;;
            'l1: while (i_6199 < 3) {
                X_4_8926 = (128.0 - self.f_mod_833((((self.g_S_5845.r().d[24].get() * (1.7 + ((i_6199 as f64) * 0.22))) + ((i_6199 * 95) as f64)) + 30.0), 260.0));;
                self.f_cld_877(&self.g_CM_5833.win_.get(), (X_4_8926 + ((1.0 - k0_2_8915) * 190.0)), vg(&([2.0, 11.0, 20.0]), i_6199), &A_6205, &B_6206, self.g_wu_5855.get(), 0.8);
                i_6199 = i_6199 + 1;
            }
        }
        k0_3_8916 = m::max(self.g_w_5847.r().get(3), 0.0);;
        if (k0_3_8916 > 0.02) {
            A_2_8902 = Arr::<Arr<f64>>::of(vec![self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.5), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.6), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_P_5846.r().d[4].get(), 0.5), self.g_P_5846.r().d[4].get()]);;
            B_2_8910 = Arr::<Arr<f64>>::of(vec![self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.7), self.g_P_5846.r().d[7].get(), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &warm_6204, 0.15), self.f_mx_832(&self.g_P_5846.r().d[4].get(), &warm_6204, 0.35)]);;
            self.f_cld_877(&self.g_CM_5833.clo_.get(), (-D_6201), 0.0, &A_2_8902, &B_2_8910, self.g_wu_5855.get(), (0.75 * k0_3_8916));
            if (self.g_wu_5855.get() > 0.02) {
                i_3_8928 = 28;;
                'l2: while (i_3_8928 < 34) {
                    self.f_bar_835_1((24 + ((i_3_8928 - 30).abs() * 6)), i_3_8928, (66 - ((i_3_8928 - 31).abs() * 13)), 1, &warm_6204, ((vg(&([0.3, 0.7, 0.9, 0.9, 0.6, 0.3]), (i_3_8928 - 28)) * k0_3_8916) * self.g_wu_5855.get()));
                    i_3_8928 = i_3_8928 + 1;
                }
            }
        }
        k0_4_8917 = self.f_sm_830_3(self.g_w_5847.r().get(5), 0.02, 0.85);;
        if (k0_4_8917 > 0.01) {
            A_3_8903 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.35), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.15), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.45), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.9)]);;
            self.f_cld_877(&self.g_CM_5833.rai_.get(), (-D_6201), (-26.0 * (1.0 - k0_4_8917)), &A_3_8903, &A_3_8903, self.g_wu_5855.get(), 1.0);
        }
        k0_5_8918 = self.g_w_5847.r().get(6);;
        if (k0_5_8918 > 0.02) {
            A_4_8904 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.25), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.5), self.g_P_5846.r().d[7].get(), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.6)]);;
            self.f_cld_877(&self.g_CM_5833.pou_.get(), (-D_6201), 0.0, &A_4_8904, &A_4_8904, self.g_wu_5855.get(), (0.8 * k0_5_8918));
        }
        k0_6_8919 = self.f_sm_830_3(self.g_w_5847.r().get(7), 0.02, 0.85);;
        if (k0_6_8919 > 0.01) {
            a_6200 = self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[5].get(), 0.15);;
            A_5_8905 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[10].get(), 0.5), self.f_mx_832(&a_6200, &self.g_P_5846.r().d[10].get(), 0.2), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[6].get(), 0.4), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &wt_6202, 0.3), wt_6202.clone()]);;
            B_3_8911 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[10].get(), 0.5), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[6].get(), 0.3), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &warm_6204, 0.4), self.f_mx_832(&self.g_low_5865.get(), &wt_6202, 0.3)]);;
            self.f_cld_877(&self.g_CM_5833.hai_.get(), (-22.0 + (5.0 * m::sin((self.g_S_5845.r().d[24].get() * 0.02)))), (-30.0 * (1.0 - k0_6_8919)), &A_5_8905, &B_3_8911, self.g_wu_5855.get(), 1.0);
        }
        k0_7_8920 = self.g_w_5847.r().get(8);;
        if (k0_7_8920 > 0.02) {
            A_6_8906 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.18), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.6), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.5), self.g_P_5846.r().d[5].get()]);;
            self.f_cld_877(&self.g_CM_5833.sle_.get(), (-D_6201), 0.0, &A_6_8906, &A_6_8906, self.g_wu_5855.get(), (0.7 * k0_7_8920));
        }
        k0_8_8921 = self.g_w_5847.r().get(9);;
        if (k0_8_8921 > 0.02) {
            A_7_8907 = Arr::<Arr<f64>>::of(vec![self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.4), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.8), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.6), self.g_P_5846.r().d[5].get()]);;
            B_4_8912 = Arr::<Arr<f64>>::of(vec![self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.5), self.g_P_5846.r().d[7].get(), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_P_5846.r().d[4].get(), 0.5), self.f_mx_832(&self.g_P_5846.r().d[4].get(), &self.g_P_5846.r().d[8].get(), 0.4)]);;
            self.f_cld_877(&self.g_CM_5833.sno_.get(), (-D_6201), 0.0, &A_7_8907, &B_4_8912, self.g_wu_5855.get(), (0.85 * k0_8_8921));
        }
        sf_6208 = { let t0 = self.g_S_5845.r().sfr_.get(); if t0.some() { t0 } else { { let t1 = self.g_S_5845.get(); let t2 = self.f_make_595(&R::new(S25 { id_: Cell::new(Sym(150)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((37 + 1) as f64)), top_: Cell::new(2.0), base_: Cell::new(18.0), ground_: Cell::new(((37 - 2) as f64)), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(67)), free_: Cell::new([6.0, 46.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(151)) })); t1.sfr_.set(t2.clone()); t2 } } };
        let _ = self.f_step_599(&sf_6208, self.g_w_5847.r().get(10), self.g_t_5850.get());
        self.g_S_5845.r().d[30].set(sf_6208.flash_.get());;
        if tr(sf_6208.on_.get()) {
            a_3_8930 = self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.35);;
            A_8_8908 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&a_3_8930, &self.g_P_5846.r().d[9].get(), 0.15), self.f_mx_832(&a_3_8930, &self.g_P_5846.r().d[7].get(), 0.3), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &wt_6202, 0.2), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &wt_6202, 0.42), self.f_mx_832(&wt_6202, &self.g_low_5865.get(), 0.3)]);;
            B_5_8913 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.3), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.7), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.75), self.f_mx_832(&self.g_P_5846.r().d[4].get(), &self.g_P_5846.r().d[5].get(), 0.25), self.f_mx_832(&self.g_P_5846.r().d[8].get(), &self.g_low_5865.get(), 0.4)]);;
            if (self.g_wn_5856.get() > 0.5) {
                A_8_8908 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[2].get(), 0.45), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.75), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.45), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_snow_5864.get(), 0.32), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_snow_5864.get(), 0.68)]);;
            }
            self.f_draw_610(&self.g_S_5845.r().sfr_.get(), &self.g_F_5771.get(), 128.0, 64.0, [self.g_wd_5854.get(), self.g_wu_5855.get(), self.g_wn_5856.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5846.r().d[6].get(), self.g_P_5846.r().d[5].get()]), &A_8_8908.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6213: Arr<f64> = b0_; let mut i_6214: i64 = b1_;         return self.f_mx_832(&c_6213, &B_5_8913.get(i_6214), self.g_wu_5855.get());
 }), &<Arr<f64>>::u());
        }
        k0_9_8922 = self.f_sm_830_3(self.g_w_5847.r().get(11), 0.02, 0.9);;
        if (k0_9_8922 > 0.01) {
            A_9_8909 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_ik_5862.get(), 0.35), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_ik_5862.get(), 0.12), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.6), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[5].get(), 0.3)]);;
            B_6_8914 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_ik_5862.get(), 0.3), self.g_P_5846.r().d[6].get(), self.f_mx_832(&self.g_P_5846.r().d[6].get(), &self.g_P_5846.r().d[7].get(), 0.6), self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[4].get(), 0.25), self.f_mx_832(&self.g_P_5846.r().d[5].get(), &self.g_P_5846.r().d[4].get(), 0.45)]);;
            self.f_cld_877(&self.g_CM_5833.sto_.get(), (-34.0 + (30.0 * m::sin((self.g_S_5845.r().d[24].get() * 0.01)))), (-40.0 * (1.0 - k0_9_8922)), &A_9_8909, &B_6_8914, self.g_wu_5855.get(), 1.0);
        }
        a_4_8931 = (if ((((tr(self.g_S_5845.r().d[23].get()) && (self.g_T3_5853.get() == 0.0)) && (self.g_pg_5852.get() < 4.0)) && (self.g_S_5845.r().d[22].get() > 14.0)) && (self.g_S_5845.r().d[22].get() < 95.0)) { 1 } else { 0 });;
        { let t3 = self.g_S_5845.get(); let t4 = self.f_clamp_828_1((self.g_S_5845.r().d[21].get() + (if (a_4_8931 != 0) { (self.g_dt_5851.get() / 6.0) } else { ((-self.g_dt_5851.get()) / 10.0) })), 0.0, 1.0); t3.d[21].set(t4); };
        if (self.g_S_5845.r().d[21].get() > 0.0) {
            RB_6209 = Arr::<[f64; 3]>::of(vec![[240.0, 90.0, 80.0], [250.0, 180.0, 80.0], [250.0, 236.0, 120.0], [110.0, 200.0, 130.0], [90.0, 150.0, 230.0], [150.0, 110.0, 210.0]]);
            y_6211 = 6;;
            'l3: while (y_6211 < 37) {
                x_6210 = 0;;
                'l4: while (x_6210 < 80) {
                    u_6212 = (38.5 - m::sqrt(((((x_6210 - 36) * (x_6210 - 36)) + ((y_6211 - 50) * (y_6211 - 50))) as f64)));;
                    if ((u_6212 >= 0.0) && (u_6212 < 7.2)) {
                        self.f_q_834_1(x_6210, y_6211, RB_6209.get(5.min(i64f(m::floor((u_6212 / 1.2))))), ((if ((y_6211 < 18) && (x_6210 < 62)) { 0.36 } else { 0.5 }) * self.f_sm_830_1(self.g_S_5845.r().d[21].get(), 0, 1)));
                    }
                    x_6210 = x_6210 + 1;
                }
                y_6211 = y_6211 + 1;
            }
        }
    }

    fn f_sky_884(&self) {
        let mut bg_6188: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6189: i64 = 0;
        let mut x_6190: i64 = 0;
        let mut y_6191: i64 = 0;
        let mut u_6192: Arr<f64> = <Arr<f64>>::u();
        let mut i3_6193: i64 = 0;
        let mut a_6194: f64 = f64::NAN;
        let mut ST_6195: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut y_2_8893: i64 = 0;
        let mut y_3_8894: i64 = 0;
        let mut y_4_8895: f64 = f64::NAN;
        let mut i_2_8896: i64 = 0;
        let mut x_3_8900: i64 = 0;
        let mut a_2_8901: f64 = f64::NAN;
        bg_6188 = self.g_S_5845.r().bg_.get();
        ST_6195 = Arr::<R<S22>>::of(vec![R::new(S22 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5846.r().d[6].get()) }), R::new(S22 { _0_: Cell::new(9.0), _1_: JC::new(self.g_P_5846.r().d[7].get()) }), R::new(S22 { _0_: Cell::new(18.0), _1_: JC::new(self.g_P_5846.r().d[5].get()) }), R::new(S22 { _0_: Cell::new(27.0), _1_: JC::new(self.g_P_5846.r().d[4].get()) }), R::new(S22 { _0_: Cell::new(37.0), _1_: JC::new(self.g_P_5846.r().d[8].get()) })]);
        y_6191 = 0;; i_6189 = 0;;
        'l1: while (y_6191 <= 37) {
            'l2: while ((i_6189 < 3) && ((y_6191 as f64) >= ST_6195.at((i_6189 + 1))._0_.get())) {
                i_6189 = i_6189 + 1;
            }
            { let t0 = y_6191; let t1 = self.f_mx_832(&ST_6195.at(i_6189)._1_.get(), &ST_6195.at((i_6189 + 1))._1_.get(), (((y_6191 as f64) - ST_6195.at(i_6189)._0_.get()) / (ST_6195.at((i_6189 + 1))._0_.get() - ST_6195.at(i_6189)._0_.get()))); bg_6188.set(t0, t1); };
            y_6191 = y_6191 + 1;
        }
        y_2_8893 = 0;;
        'l3: while (y_2_8893 <= 37) {
            u_6192 = bg_6188.get(y_2_8893);; i3_6193 = ((y_2_8893 * 128) * 3);; x_6190 = (i3_6193 + (128 * 3));;
            'l4: while (i3_6193 < x_6190) {
                self.g_F_5771.r().set(i3_6193, u_6192.get(0));;
                self.g_F_5771.r().set((i3_6193 + 1), u_6192.get(1));;
                self.g_F_5771.r().set((i3_6193 + 2), u_6192.get(2));;
                i3_6193 = (i3_6193 + 3);;
            }
            y_2_8893 = y_2_8893 + 1;
        }
        a_6194 = (self.g_wn_5856.get() * self.f_by_879(&Arr::<f64>::of(vec![1.0, 0.7, 0.9, 0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.25, 0.0])));;
        if (a_6194 > 0.03) {
            i_2_8896 = 0;;
            'l5: while (i_2_8896 < 30) {
                x_3_8900 = i64f(m::floor((self.f_hs_831_0(((i_2_8896 as f64) * 3.1)) * 128.0)));;
                y_3_8894 = i64f(m::floor((self.f_hs_831_0(((i_2_8896 as f64) * 7.7)) * 27.0)));;
                if ((((x_3_8900 - 67) * (x_3_8900 - 67)) + ((y_3_8894 - 7) * (y_3_8894 - 7))) > 90) {
                    self.f_q_834_0(x_3_8900, y_3_8894, &self.g_snow_5864.get(), ((a_6194 * (0.3 + (0.4 * self.f_hs_831_1(i_2_8896)))) * (0.85 + (0.15 * m::sin(((self.g_t_5850.get() * 0.7) + ((i_2_8896 * 2) as f64)))))));
                }
                i_2_8896 = i_2_8896 + 1;
            }
        }
        if ((self.g_T3_5853.get() != 0.0) || (self.g_wd_5854.get() < 0.5)) {
            { let t2 = self.g_S_5845.get(); let t3 = t2.d[6].get(); let t4 = (t3 + (self.f_clamp_828_0(((vgf(&([-20.0, 31.0, 46.0]), self.g_T3_5853.get()) - self.g_S_5845.r().d[6].get()) * 0.5), (-5), 5) * self.g_dt_5851.get())); t2.d[6].set(t4);  };
        } else {
            self.g_S_5845.r().d[6].set(-20.0);;
        }
        { let t5 = self.g_S_5845.get(); let t6 = t5.d[7].get(); let t7 = (t6 + (self.f_clamp_828_0(((vgf(&([-14.0, -14.0, 7.0]), self.g_T3_5853.get()) - self.g_S_5845.r().d[7].get()) * 0.5), (-4), 4) * self.g_dt_5851.get())); t5.d[7].set(t7);  };
        if (((self.g_sunV_5858.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))) > 0.02) && (self.g_S_5845.r().d[6].get() < 42.0)) {
            a_2_8901 = m::min(1.0, ((self.g_sunV_5858.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))) * 1.3));;
            self.f_glo_838_0(54, self.g_S_5845.r().d[6].get(), 34, &self.g_low_5865.get(), (0.42 * a_2_8901));
            self.f_dsc_837_0((54.0 + 0.5), self.g_S_5845.r().d[6].get(), 6.6, &self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 120.0, 60.0]), 0.3), (0.55 * a_2_8901));
            self.f_dsc_837_1((54.0 + 0.5), self.g_S_5845.r().d[6].get(), 5, &self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 252.0, 232.0]), 0.65), a_2_8901);
        }
        if (((self.g_moonV_5859.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))) > 0.02) && (self.g_S_5845.r().d[7].get() > -8.0)) {
            y_4_8895 = self.g_S_5845.r().d[7].get();;
            self.f_glo_838_0(67, y_4_8895, 24, &self.g_P_5846.r().d[8].get(), (0.45 * (self.g_moonV_5859.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5)))));
            self.f_dsc_837_2(67, y_4_8895, 5.6, [252.0, 246.0, 224.0], m::min(1.0, ((self.g_moonV_5859.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))) * 1.6)));
            self.f_bar_835_0((67 - 3), (y_4_8895 - 2.0), 3, 1, [226.0, 220.0, 206.0], (self.g_moonV_5859.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))));
            self.f_bar_835_0(67, (y_4_8895 + 1.0), 3, 2, [228.0, 222.0, 208.0], (self.g_moonV_5859.get() * (1.0 - self.f_sm_830_2(self.g_w_5847.r().get(10), 0, 0.5))));
        }
        self.f_clouds_885(&bg_6188);
    }

    fn f_q_834_2(&self, x_5941: i64, y_5942: f64, c_5943: &Arr<f64>, a_5944: f64) {
        let mut i_5945: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = x_5941;;
        y_2_8812 = i64f(m::floor(y_5942));;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        i_5945 = (((y_2_8812 * 128) + x_2_8811) * 3);
        if (a_5944.is_nan() || (a_5944 >= 1.0)) {
            self.g_F_5771.r().set(i_5945, c_5943.get(0));;
            self.g_F_5771.r().set((i_5945 + 1), c_5943.get(1));;
            self.g_F_5771.r().set((i_5945 + 2), c_5943.get(2));;
        } else {
            if (a_5944 > 0.0) {
                { let t0 = self.g_F_5771.get(); let t1 = i_5945; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5943.get(0) - (self.g_F_5771.r().geti(i_5945) as f64)) * a_5944)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_5945 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5943.get(1) - (self.g_F_5771.r().geti((i_5945 + 1)) as f64)) * a_5944)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_5945 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5943.get(2) - (self.g_F_5771.r().geti((i_5945 + 2)) as f64)) * a_5944)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_inw_892_0(&self, x_6273: f64, y_6274: i64) -> bool {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let mut d_6275: f64 = f64::NAN;
        let mut x_2_8960: i64 = 0;
        let mut y_2_8961: i64 = 0;
        x_2_8960 = i64f(m::round(x_6273));;
        y_2_8961 = y_6274;;
        if ((((x_2_8960 < 0) || (x_2_8960 >= 128)) || (y_2_8961 < 37)) || (y_2_8961 >= 64)) {
            return false;
        }
        d_6275 = l_g_GF_5797.get(((y_2_8961 * 128) + x_2_8960));
        return (if (d_6275 < 0.0) { (d_6275 <= ((-(self.g_S_5845.r().d[13].get())) * 10.0)) } else { (d_6275 < self.g_S_5845.r().d[8].get()) });
    }

    fn f_q_834_3(&self, x_5941: f64, y_5942: i64, c_5943: &Arr<f64>, a_5944: f64) {
        let mut i_5945: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = i64f(m::floor(x_5941));;
        y_2_8812 = y_5942;;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        i_5945 = (((y_2_8812 * 128) + x_2_8811) * 3);
        if (a_5944.is_nan() || (a_5944 >= 1.0)) {
            self.g_F_5771.r().set(i_5945, c_5943.get(0));;
            self.g_F_5771.r().set((i_5945 + 1), c_5943.get(1));;
            self.g_F_5771.r().set((i_5945 + 2), c_5943.get(2));;
        } else {
            if (a_5944 > 0.0) {
                { let t0 = self.g_F_5771.get(); let t1 = i_5945; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5943.get(0) - (self.g_F_5771.r().geti(i_5945) as f64)) * a_5944)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_5945 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5943.get(1) - (self.g_F_5771.r().geti((i_5945 + 1)) as f64)) * a_5944)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_5945 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5943.get(2) - (self.g_F_5771.r().geti((i_5945 + 2)) as f64)) * a_5944)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_wq_893_0(&self, x_6276: f64, y_6277: i64, c_6278: &Arr<f64>, a_6279: f64) {
        if self.f_inw_892_0(x_6276, y_6277) {
            self.f_q_834_3(x_6276, y_6277, &c_6278, a_6279);
        }
    }

    fn f_inw_892_1(&self, x_6273: i64, y_6274: i64) -> bool {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let mut d_6275: f64 = f64::NAN;
        let mut x_2_8960: i64 = 0;
        let mut y_2_8961: i64 = 0;
        x_2_8960 = x_6273;;
        y_2_8961 = y_6274;;
        if ((((x_2_8960 < 0) || (x_2_8960 >= 128)) || (y_2_8961 < 37)) || (y_2_8961 >= 64)) {
            return false;
        }
        d_6275 = l_g_GF_5797.get(((y_2_8961 * 128) + x_2_8960));
        return (if (d_6275 < 0.0) { (d_6275 <= ((-(self.g_S_5845.r().d[13].get())) * 10.0)) } else { (d_6275 < self.g_S_5845.r().d[8].get()) });
    }

    fn f_wq_893_1(&self, x_6276: i64, y_6277: i64, c_6278: &Arr<f64>, a_6279: f64) {
        if self.f_inw_892_1(x_6276, y_6277) {
            self.f_q_834_0(x_6276, y_6277, &c_6278, a_6279);
        }
    }

    fn f_wbar_894_0(&self, x_6280: f64, y_6281: i64, l_6282: i64, c_6283: &Arr<f64>, a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = i64f(m::round(x_6280));;
        i_6285 = 0;
        'l1: while (i_6285 < l_6282) {
            self.f_wq_893_1((x_2_8962 + i_6285), y_6281, &c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_wq_893_2(&self, x_6276: i64, y_6277: i64, c_6278: [f64; 3], a_6279: f64) {
        if self.f_inw_892_1(x_6276, y_6277) {
            self.f_q_834_1(x_6276, y_6277, c_6278, a_6279);
        }
    }

    fn f_wbar_894_1(&self, x_6280: f64, y_6281: i64, l_6282: i64, c_6283: [f64; 3], a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = i64f(m::round(x_6280));;
        i_6285 = 0;
        'l1: while (i_6285 < l_6282) {
            self.f_wq_893_2((x_2_8962 + i_6285), y_6281, c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_mirror_895(&self) {
        let mut a_6286: f64 = f64::NAN;
        let mut x_6287: i64 = 0;
        let mut y_6288: i64 = 0;
        let mut i_6289: i64 = 0;
        let mut f_6290: Arr<f64> = <Arr<f64>>::u();
        let mut y0_6291: i64 = 0;
        let mut h_6292: f64 = f64::NAN;
        let mut s_6293: Arr<f64> = <Arr<f64>>::u();
        let mut c_6294: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6295: Arr<f64> = <Arr<f64>>::u();
        let mut pk_6296: Arr<f64> = <Arr<f64>>::u();
        let mut am_6297: f64 = f64::NAN;
        let mut sh_6298: Arr<f64> = <Arr<f64>>::u();
        let mut bw_6299: i64 = 0;
        let mut y_2_8963: i64 = 0;
        let mut y_3_8964: i64 = 0;
        let mut y_4_8965: i64 = 0;
        let mut y_5_8966: i64 = 0;
        let mut x_2_8967: i64 = 0;
        let mut x_3_8968: f64 = f64::NAN;
        let mut h_3_8970: i64 = 0;
        let mut h_4_8971: f64 = f64::NAN;
        a_6286 = self.f_by_879(&Arr::<f64>::of(vec![1.0, 0.9, 0.35, 0.8, 0.3, 0.45, 0.12, 0.55, 0.45, 0.8, 1.0, 0.12]));
        c_6294 = self.f_mx_832(&self.g_P_5846.r().d[16].get(), &self.g_P_5846.r().d[10].get(), 0.35);
        hc_6295 = self.f_mx_832(&self.g_P_5846.r().d[9].get(), &self.g_P_5846.r().d[3].get(), 0.25);
        pk_6296 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[11].get(), 0.5);
        am_6297 = (0.6 + (1.2 * self.g_WF_5866.get()));
        sh_6298 = Arr::<f64>::of(vec![]);
        bw_6299 = i64f(m::round((self.g_S_5845.r().d[32].get() * 0.5)));
        if (a_6286 < 0.05) {
            return;
        }
        y_6288 = 0;;
        'l1: while (y_6288 < 64) {
            let _ = sh_6298.push((i64f(m::round((am_6297 * m::sin((((y_6288 as f64) * 1.7) + (self.g_t_5850.get() * (1.1 + (2.0 * self.g_WF_5866.get())))))))) as f64));
            y_6288 = y_6288 + 1;
        }
        x_6287 = 0;;
        'l2: while (x_6287 < 60) {
            h_6292 = ((37.0 - self.g_HIL_5801.get(x_6287)) * 0.5);;
            y_2_8963 = 42;;
            'l3: while ((y_2_8963 as f64) < (42.0 + h_6292)) {
                self.f_wq_893_0(((x_6287 as f64) + sh_6298.get(y_2_8963)), y_2_8963, &hc_6295, (0.42 * a_6286));
                y_2_8963 = y_2_8963 + 1;
            }
            x_6287 = x_6287 + 1;
        }
        x_2_8967 = 0;;
        'l4: while (x_2_8967 < 92) {
            'c4: {
                if (self.g_BOT_5811.get(x_2_8967) < 0.0) {
                    break 'c4;
                }
                y0_6291 = ((49 + i64f(m::round(((34.0 - self.g_BOT_5811.get(x_2_8967)) * 0.42)))) - bw_6299);;
                h_3_8970 = (2 + i64f(m::round(((self.g_BOT_5811.get(x_2_8967) - self.g_TOP_5810.get(x_2_8967)) * 0.42))));;
                y_3_8964 = y0_6291;;
                'l5: while (y_3_8964 < (y0_6291 + h_3_8970)) {
                    self.f_wq_893_0(((x_2_8967 as f64) + sh_6298.get(y_3_8964)), y_3_8964, &c_6294, (0.5 * a_6286));
                    y_3_8964 = y_3_8964 + 1;
                }
            }
            x_2_8967 = x_2_8967 + 1;
        }
        i_6289 = 0;;
        'l6: while (i_6289 < self.g_FL_5823.len()) {
            'c6: {
                f_6290 = self.g_FL_5823.get(i_6289);;
                s_6293 = (if (f_6290.get(0) < 0.0) { f_6290.clone() } else { self.g_TW_5822.getf(f_6290.get(0)) });;
                x_3_8968 = (if (f_6290.get(0) < 0.0) { f_6290.get(1) } else { s_6293.get(2) });;
                if ((((x_3_8968 > 92.0) || (self.g_S_5845.r().fo_.r().get(i_6289) < 1.5)) || (f_6290.get(1) == 0.4)) || (f_6290.get(1) == 0.25)) {
                    break 'c6;
                }
                y_4_8965 = ((48 + i64f(m::round(((36.0 - (if (f_6290.get(0) < 0.0) { f_6290.get(2) } else { s_6293.get(3) })) * 0.42)))) - bw_6299);;
                self.f_wbar_894_0(((x_3_8968 - 1.0) + sh_6298.get(y_4_8965)), y_4_8965, 4, &pk_6296, (0.3 * a_6286));
            }
            i_6289 = i_6289 + 1;
        }
        h_4_8971 = (self.g_S_5845.r().lamp_.r().get(2) * (1.0 - (0.8 * self.g_wd_5854.get())));;
        if (h_4_8971 > 0.05) {
            y_5_8966 = 51;;
            'l7: while (y_5_8966 < 58) {
                self.f_wbar_894_1((69.0 + sh_6298.get(y_5_8966)), y_5_8966, 3, [255.0, 176.0, 92.0], ((0.6 * h_4_8971) * (1.0 - (((y_5_8966 - 51) as f64) / 9.0))));
                if ((y_5_8966 % 2) != 0) {
                    self.f_wbar_894_1((75.0 + (sh_6298.get(y_5_8966) * 2.0)), y_5_8966, (9 - (y_5_8966 - 51)), [255.0, 206.0, 124.0], (0.5 * h_4_8971));
                }
                y_5_8966 = y_5_8966 + 1;
            }
        }
    }

    fn f_wbar_894_2(&self, x_6280: f64, y_6281: i64, l_6282: f64, c_6283: &Arr<f64>, a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = i64f(m::round(x_6280));;
        i_6285 = 0;
        'l1: while ((i_6285 as f64) < l_6282) {
            self.f_wq_893_1((x_2_8962 + i_6285), y_6281, &c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_wbar_894_3(&self, x_6280: f64, y_6281: i64, l_6282: f64, c_6283: [f64; 3], a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = i64f(m::round(x_6280));;
        i_6285 = 0;
        'l1: while ((i_6285 as f64) < l_6282) {
            self.f_wq_893_2((x_2_8962 + i_6285), y_6281, c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_wbar_894_4(&self, x_6280: i64, y_6281: i64, l_6282: i64, c_6283: [f64; 3], a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = x_6280;;
        i_6285 = 0;
        'l1: while (i_6285 < l_6282) {
            self.f_wq_893_2((x_2_8962 + i_6285), y_6281, c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_inw_892_2(&self, x_6273: f64, y_6274: f64) -> bool {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let mut d_6275: f64 = f64::NAN;
        let mut x_2_8960: i64 = 0;
        let mut y_2_8961: i64 = 0;
        x_2_8960 = i64f(m::round(x_6273));;
        y_2_8961 = i64f(m::round(y_6274));;
        if ((((x_2_8960 < 0) || (x_2_8960 >= 128)) || (y_2_8961 < 37)) || (y_2_8961 >= 64)) {
            return false;
        }
        d_6275 = l_g_GF_5797.get(((y_2_8961 * 128) + x_2_8960));
        return (if (d_6275 < 0.0) { (d_6275 <= ((-(self.g_S_5845.r().d[13].get())) * 10.0)) } else { (d_6275 < self.g_S_5845.r().d[8].get()) });
    }

    fn f_q_834_4(&self, x_5941: f64, y_5942: f64, c_5943: &Arr<f64>, a_5944: f64) {
        let mut i_5945: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = i64f(m::floor(x_5941));;
        y_2_8812 = i64f(m::floor(y_5942));;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        i_5945 = (((y_2_8812 * 128) + x_2_8811) * 3);
        if (a_5944.is_nan() || (a_5944 >= 1.0)) {
            self.g_F_5771.r().set(i_5945, c_5943.get(0));;
            self.g_F_5771.r().set((i_5945 + 1), c_5943.get(1));;
            self.g_F_5771.r().set((i_5945 + 2), c_5943.get(2));;
        } else {
            if (a_5944 > 0.0) {
                { let t0 = self.g_F_5771.get(); let t1 = i_5945; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5943.get(0) - (self.g_F_5771.r().geti(i_5945) as f64)) * a_5944)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_5945 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5943.get(1) - (self.g_F_5771.r().geti((i_5945 + 1)) as f64)) * a_5944)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_5945 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5943.get(2) - (self.g_F_5771.r().geti((i_5945 + 2)) as f64)) * a_5944)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_wq_893_3(&self, x_6276: f64, y_6277: f64, c_6278: &Arr<f64>, a_6279: f64) {
        if self.f_inw_892_2(x_6276, y_6277) {
            self.f_q_834_4(x_6276, y_6277, &c_6278, a_6279);
        }
    }

    fn f_water_896(&self) {
        let mut i_6300: i64 = 0;
        let mut x_6301: f64 = f64::NAN;
        let mut y_6302: i64 = 0;
        let mut u_6303: f64 = f64::NAN;
        let mut l_6304: f64 = f64::NAN;
        let mut v_6305: f64 = f64::NAN;
        let mut a_6306: f64 = f64::NAN;
        let mut chop_6307: f64 = f64::NAN;
        let mut j_6308: i64 = 0;
        let mut y_3_8976: i64 = 0;
        let mut y_4_8977: i64 = 0;
        let mut y_5_8978: i64 = 0;
        let mut y_6_8979: i64 = 0;
        let mut y_7_8980: i64 = 0;
        let mut y_8_8981: f64 = f64::NAN;
        let mut y_9_8982: i64 = 0;
        let mut l_3_8984: f64 = f64::NAN;
        let mut l_4_8985: i64 = 0;
        let mut l_5_8986: i64 = 0;
        let mut l_6_8987: i64 = 0;
        let mut l_7_8988: i64 = 0;
        let mut i_2_8989: i64 = 0;
        let mut i_3_8990: i64 = 0;
        let mut i_4_8991: i64 = 0;
        let mut i_5_8992: i64 = 0;
        let mut x_3_8994: f64 = f64::NAN;
        let mut x_4_8995: f64 = f64::NAN;
        let mut x_5_8996: i64 = 0;
        let mut u_3_8998: f64 = f64::NAN;
        let mut u_4_8999: f64 = f64::NAN;
        let mut u_5_9000: Arr<f64> = <Arr<f64>>::u();
        let mut v_3_9002: f64 = f64::NAN;
        let mut v_4_9003: i64 = 0;
        let mut v_5_9004: f64 = f64::NAN;
        let mut a_2_9005: f64 = f64::NAN;
        let mut j_3_9007: i64 = 0;
        chop_6307 = m::max(m::max((self.g_g_5848.r().get(2) * 0.7), self.g_g_5848.r().get(11)), (self.g_g_5848.r().get(6) * 0.3));
        if (self.g_sunV_5858.get() > 0.04) {
            y_6302 = 42;;
            'l1: while (y_6302 < 59) {
                l_6304 = ((5.0 + (((y_6302 - 41) as f64) * 0.5)) + (2.2 * m::sin((((y_6302 as f64) * 2.1) + (self.g_t_5850.get() * 1.5)))));;
                self.f_wbar_894_2(((((54 - 1) + i64f(m::round((1.2 * m::sin((((y_6302 as f64) * 0.9) + self.g_t_5850.get())))))) as f64) - (l_6304 / 2.0)), y_6302, l_6304, &self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), 0.4), ((0.95 - (0.02 * ((y_6302 - 39) as f64))) * m::min(1.0, (self.g_sunV_5858.get() * 1.1))));
                y_6302 = y_6302 + 1;
            }
        }
        if (self.g_moonV_5859.get() > 0.04) {
            y_3_8976 = 47;;
            'l2: while (y_3_8976 < 59) {
                l_3_8984 = ((7.0 + (2.4 * m::sin((((y_3_8976 as f64) * 2.1) + (self.g_t_5850.get() * 1.4))))) - (((y_3_8976 - 53).abs() as f64) * 0.5));;
                self.f_wbar_894_3((((67 + i64f(m::round((1.4 * m::sin((((y_3_8976 as f64) * 0.9) + self.g_t_5850.get())))))) as f64) - (l_3_8984 / 2.0)), y_3_8976, l_3_8984, [248.0, 242.0, 218.0], (0.8 * self.g_moonV_5859.get()));
                y_3_8976 = y_3_8976 + 1;
            }
        }
        if (self.g_S_5845.r().lamp_.r().get(0) > 0.05) {
            y_4_8977 = 52;;
            'l3: while (y_4_8977 < 58) {
                if (m::sin((((y_4_8977 as f64) * 1.7) - (self.g_t_5850.get() * 1.1))) > (-0.3)) {
                    self.f_wbar_894_4((7 + i64f(m::round(m::sin((((y_4_8977 as f64) * 1.2) + self.g_t_5850.get()))))), y_4_8977, 3, [255.0, 184.0, 92.0], ((0.5 * self.g_S_5845.r().lamp_.r().get(0)) * (1.0 - self.g_wd_5854.get())));
                }
                y_4_8977 = y_4_8977 + 1;
            }
        }
        if (self.g_S_5845.r().d[30].get() > 0.03) {
            y_5_8978 = 43;;
            'l4: while (y_5_8978 < 57) {
                self.f_wbar_894_4((22 + i64f(m::round((2.0 * m::sin(((y_5_8978 as f64) + self.g_t_5850.get())))))), y_5_8978, (18 - (y_5_8978 - 49).abs()), [255.0, 240.0, 206.0], (0.4 * self.g_S_5845.r().d[30].get()));
                y_5_8978 = (y_5_8978 + 2);;
            }
        }
        i_6300 = 0;;
        'l5: while (i_6300 < 7) {
            x_6301 = (self.f_mod_833(((self.f_hs_831_1(i_6300) * 100.0) - ((self.g_t_5850.get() * (0.8 + (3.0 * chop_6307))) * (1.0 + self.f_hs_831_1((i_6300 * 3))))), 100.0) - 6.0);;
            y_6_8979 = (43 + ((i_6300 * 5) % 14));;
            self.f_wbar_894_2(x_6301, y_6_8979, (4.0 + (self.f_hs_831_1((i_6300 * 5)) * 9.0)), &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[3].get(), 0.4), (0.5 * (1.0 - (0.7 * self.g_w_5847.r().get(4)))));
            i_6300 = i_6300 + 1;
        }
        if (chop_6307 > 0.1) {
            i_2_8989 = 0;;
            'l6: while (i_2_8989 < 14) {
                u_6303 = (((self.g_t_5850.get() * 0.42) + (self.f_hs_831_1(i_2_8989) * 9.0)) % 1.0);;
                l_4_8985 = i64f(m::floor(((self.g_t_5850.get() * 0.42) + (self.f_hs_831_1(i_2_8989) * 9.0))));;
                y_7_8980 = (43 + i64f(m::round((self.f_hs_831_0((((i_2_8989 as f64) * 5.3) + ((l_4_8985 as f64) * 3.1))) * 13.0))));;
                x_3_8994 = ((6.0 + (self.f_hs_831_0((((i_2_8989 as f64) * 7.3) + ((l_4_8985 as f64) * 2.1))) * 78.0)) - (u_6303 * 9.0));;
                v_6305 = ((m::sin((u_6303 * 3.141592653589793)) * chop_6307) * (3.0 + (((y_7_8980 - 42) as f64) * 0.22)));;
                self.f_wbar_894_2((x_3_8994 - v_6305), y_7_8980, (v_6305 * 2.0), &self.g_foam_5863.get(), 0.95);
                self.f_wbar_894_2(((x_3_8994 - v_6305) + 1.0), (y_7_8980 + 1), (v_6305 * 2.0), &self.g_P_5846.r().d[10].get(), 0.8);
                if (v_6305 > 2.4) {
                    self.f_wbar_894_2((x_3_8994 - v_6305), (y_7_8980 - 1), v_6305, &self.g_foam_5863.get(), 0.95);
                }
                i_2_8989 = i_2_8989 + 1;
            }
        }
        a_6306 = m::max(m::max(self.g_r_5849.r().get(5), (self.g_r_5849.r().get(11) * 0.7)), (self.g_r_5849.r().get(8) * 0.4));;
        i_3_8990 = 0;;
        'l7: while ((i_3_8990 as f64) < (a_6306 * 17.0)) {
            u_3_8998 = (((self.g_t_5850.get() * 0.9) + ((i_3_8990 as f64) * 0.618)) % 1.0);;
            l_5_8986 = i64f(m::floor(((self.g_t_5850.get() * 0.9) + ((i_3_8990 as f64) * 0.618))));;
            x_4_8995 = (self.f_hs_831_0((((i_3_8990 as f64) * 7.31) + ((l_5_8986 as f64) * 2.17))) * 92.0);;
            y_8_8981 = (43.0 + (self.f_hs_831_0((((i_3_8990 as f64) * 3.77) + ((l_5_8986 as f64) * 5.13))) * 18.0));;
            v_3_9002 = (1.0 + (u_3_8998 * 3.4));;
            j_6308 = 0;;
            'l8: while (j_6308 < 14) {
                self.f_wq_893_3((x_4_8995 + (m::cos(((j_6308 as f64) * 0.449)) * v_3_9002)), (y_8_8981 + ((m::sin(((j_6308 as f64) * 0.449)) * v_3_9002) * 0.36)), &self.g_foam_5863.get(), (0.85 * (1.0 - u_3_8998)));
                j_6308 = j_6308 + 1;
            }
            i_3_8990 = i_3_8990 + 1;
        }
        a_2_9005 = m::max(self.g_r_5849.r().get(6), (self.g_r_5849.r().get(7) * 0.45));;
        i_4_8991 = 0;;
        'l9: while ((i_4_8991 as f64) < (a_2_9005 * 40.0)) {
            'c9: {
                u_4_8999 = (((self.g_t_5850.get() * 1.7) + ((i_4_8991 as f64) * 0.618)) % 1.0);;
                l_6_8987 = i64f(m::floor(((self.g_t_5850.get() * 1.7) + ((i_4_8991 as f64) * 0.618))));;
                if (u_4_8999 > 0.7) {
                    break 'c9;
                }
                x_5_8996 = i64f(m::round((self.f_hs_831_0((((i_4_8991 as f64) * 7.31) + ((l_6_8987 as f64) * 2.17))) * 126.0)));;
                y_9_8982 = i64f(m::round((42.0 + (self.f_hs_831_0((((i_4_8991 as f64) * 3.77) + ((l_6_8987 as f64) * 5.13))) * 20.0))));;
                if !self.f_inw_892_1(x_5_8996, y_9_8982) {
                    break 'c9;
                }
                v_4_9003 = (if (u_4_8999 < 0.35) { 1 } else { 2 });;
                self.f_q_834_0((x_5_8996 - v_4_9003), (y_9_8982 - v_4_9003), &self.g_foam_5863.get(), 0.8);
                self.f_q_834_0((x_5_8996 + v_4_9003), (y_9_8982 - v_4_9003), &self.g_foam_5863.get(), 0.8);
                self.f_bar_835_1((x_5_8996 - 1), y_9_8982, 3, 1, &self.g_foam_5863.get(), 0.6);
            }
            i_4_8991 = i_4_8991 + 1;
        }
        i_5_8992 = 0;;
        'l10: while (i_5_8992 < self.g_S_5845.r().rg_.r().len()) {
            'c10: {
                u_5_9000 = self.g_S_5845.r().rg_.r().get(i_5_8992);;
                {  let t0 = u_5_9000.get(2); let t1 = (t0 + self.g_dt_5851.get()); u_5_9000.set(2, t1);  };
                if (u_5_9000.get(2) > 3.4) {
                    let _ = self.g_S_5845.r().rg_.r().splice((i_5_8992 as f64), 1.0, vec![]);
                    i_5_8992 = i_5_8992 - 1;
                    break 'c10;
                }
                l_7_8988 = 0;;
                'l11: while (l_7_8988 < 2) {
                    v_5_9004 = ((u_5_9000.get(2) - ((l_7_8988 as f64) * 0.5)) * 4.0);;
                    if (v_5_9004 > 0.5) {
                        j_3_9007 = 0;;
                        'l12: while (j_3_9007 < 26) {
                            self.f_wq_893_3((u_5_9000.get(0) + (m::cos(((j_3_9007 as f64) * 0.242)) * v_5_9004)), (u_5_9000.get(1) + ((m::sin(((j_3_9007 as f64) * 0.242)) * v_5_9004) * 0.34)), &self.g_foam_5863.get(), (0.9 * (1.0 - (u_5_9000.get(2) / 3.4))));
                            j_3_9007 = j_3_9007 + 1;
                        }
                    }
                    l_7_8988 = l_7_8988 + 1;
                }
            }
            i_5_8992 = i_5_8992 + 1;
        }
    }

    fn f_wbar_894_5(&self, x_6280: i64, y_6281: i64, l_6282: i64, c_6283: &Arr<f64>, a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = x_6280;;
        i_6285 = 0;
        'l1: while (i_6285 < l_6282) {
            self.f_wq_893_1((x_2_8962 + i_6285), y_6281, &c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_floats_897(&self) {
        let mut A_6309: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6310: i64 = 0;
        let mut p_6311: Arr<f64> = <Arr<f64>>::u();
        let mut x_6312: i64 = 0;
        let mut y_6313: i64 = 0;
        let mut R_6314: f64 = f64::NAN;
        let mut a_6315: f64 = f64::NAN;
        let mut cap_6316: i64 = 0;
        let mut br_6317: f64 = f64::NAN;
        let mut c1_6318: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6319: Arr<f64> = <Arr<f64>>::u();
        let mut ru_6320: f64 = f64::NAN;
        let mut a_2_9009: f64 = f64::NAN;
        A_6309 = self.g_S_5845.r().fp_.get();
        cap_6316 = i64f(m::round(self.f_by_879(&Arr::<f64>::of(vec![56.0, 48.0, 34.0, 60.0, 44.0, 30.0, 12.0, 34.0, 16.0, 5.0, 54.0, 14.0]))));
        br_6317 = (1.0 + (0.12 * m::sin((self.g_t_5850.get() * 0.21))));
        c1_6318 = self.f_mx_832(&self.g_P_5846.r().d[11].get(), &self.g_P_5846.r().d[12].get(), 0.12);
        c2_6319 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[11].get(), 0.45);
        ru_6320 = m::max(m::max(self.g_w_5847.r().get(11), (self.g_w_5847.r().get(6) * 0.8)), (self.g_w_5847.r().get(2) * 0.35));
        { let t0 = self.g_S_5845.get(); let t1 = t0.d[16].get(); let t2 = (t1 + (self.g_dt_5851.get() * (((0.13 + ((0.3 * self.g_S_5845.r().d[34].get()) * self.g_w_5847.r().get(2))) + (0.5 * self.g_w_5847.r().get(11))) + (0.3 * self.g_w_5847.r().get(6))))); t0.d[16].set(t2);  };
        { let t3 = self.g_S_5845.get(); let t4 = t3.d[15].get(); let t5 = (t4 + self.g_dt_5851.get()); t3.d[15].set(t5);  };
        if (self.g_S_5845.r().d[15].get() > 0.45) {
            self.g_S_5845.r().d[15].set(0.0);;
            if (A_6309.len() > cap_6316) {
                let _ = A_6309.shift();
            }
        }
        i_6310 = 0;;
        'l1: while (i_6310 < A_6309.len()) {
            p_6311 = A_6309.get(i_6310);;
            a_6315 = ((p_6311.get(1) * 0.16) + (if (p_6311.get(2) < 0.5) { 0.0 } else { 3.141592653589793 }));;
            {  let t6 = p_6311.get(0); let t7 = (t6 + (self.f_clamp_828_1((self.f_mod_833(((a_6315 - p_6311.get(0)) + 3.141592653589793), 6.283185307179586) - 3.141592653589793), (-0.12), 0.12) * self.g_dt_5851.get())); p_6311.set(0, t7);  };
            a_2_9009 = ((p_6311.get(0) - self.g_S_5845.r().d[16].get()) + ((p_6311.get(3) - 0.5) * (0.35 + (2.4 * ru_6320))));;
            R_6314 = (p_6311.get(1) * br_6317);;
            x_6312 = i64f(m::round(((33.0 + (m::cos(a_2_9009) * R_6314)) - ((5.0 * self.g_g_5848.r().get(2)) * self.g_S_5845.r().d[34].get()))));;
            y_6313 = i64f(m::round(((50.5 + ((m::sin(a_2_9009) * R_6314) * 0.23)) + ((p_6311.get(3) - 0.5) * 1.2))));;
            self.f_wbar_894_5(x_6312, y_6313, (if (p_6311.get(3) > 0.5) { 3 } else { 2 }), &c1_6318, f64::NAN);
            if (p_6311.get(3) > 0.3) {
                self.f_wbar_894_5((x_6312 + 1), (y_6313 + 1), (if (p_6311.get(3) > 0.7) { 2 } else { 1 }), &c2_6319, f64::NAN);
            }
            i_6310 = i_6310 + 1;
        }
    }

    fn f_ground_890(&self) {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let l_g_SF_5798 = self.g_SF_5798.sl();
        let l_g_GK_5799 = self.g_GK_5799.sl();
        let l_g_PH_5829 = self.g_PH_5829.sl();
        let mut x_6243: i64 = 0;
        let mut y_6244: i64 = 0;
        let mut i_6245: i64 = 0;
        let mut i3_6246: i64 = 0;
        let mut k_6247: i64 = 0;
        let mut c_6248: Arr<f64> = <Arr<f64>>::u();
        let mut d_6249: f64 = f64::NAN;
        let mut lv_6250: f64 = f64::NAN;
        let mut sn_6251: f64 = f64::NAN;
        let mut ice_6252: f64 = f64::NAN;
        let mut pile_6253: f64 = f64::NAN;
        let mut n_6254: i64 = 0;
        let mut R0_6255: Arr<f64> = <Arr<f64>>::u();
        let mut R1_6256: Arr<f64> = <Arr<f64>>::u();
        let mut R2_6257: Arr<f64> = <Arr<f64>>::u();
        let mut R3_6258: Arr<f64> = <Arr<f64>>::u();
        let mut sn2_6259: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6260: Arr<f64> = <Arr<f64>>::u();
        let mut sl2_6261: Arr<f64> = <Arr<f64>>::u();
        let mut bank_6262: Arr<f64> = <Arr<f64>>::u();
        let mut cols_6263: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wt_6264: f64 = f64::NAN;
        let mut ro_6265: Arr<f64> = <Arr<f64>>::u();
        let mut gr_6266: f64 = f64::NAN;
        let mut fz_6267: f64 = f64::NAN;
        let mut ic_6268: Arr<f64> = <Arr<f64>>::u();
        let mut ic2_6269: Arr<f64> = <Arr<f64>>::u();
        let mut fd_6270: Arr<f64> = <Arr<f64>>::u();
        let mut z_6271: f64 = f64::NAN;
        let mut i_3_8951: i64 = 0;
        let mut d_3_8954: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_8956: Arr<f64> = <Arr<f64>>::u();
        let mut k_3_8959: Arr<f64> = <Arr<f64>>::u();
        lv_6250 = self.g_S_5845.r().d[8].get();
        sn_6251 = (self.g_S_5845.r().d[9].get() * 1.03);
        ice_6252 = (self.g_S_5845.r().d[10].get() * 0.62);
        pile_6253 = (self.g_S_5845.r().d[11].get() * 0.2);
        n_6254 = 0;
        R0_6255 = self.g_P_5846.r().d[13].get();
        R1_6256 = self.g_P_5846.r().d[14].get();
        R2_6257 = self.g_P_5846.r().d[15].get();
        R3_6258 = self.f_mx_832(&self.g_P_5846.r().d[15].get(), &self.g_P_5846.r().d[14].get(), 0.34);
        sn2_6259 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.2);
        sl_6260 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.32);
        sl2_6261 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[10].get(), 0.42);
        bank_6262 = self.f_mx_832(&self.g_P_5846.r().d[14].get(), &self.g_P_5846.r().d[2].get(), 0.35);
        cols_6263 = Arr::<Arr<f64>>::of(vec![R0_6255.clone(), R1_6256.clone(), R2_6257.clone(), R3_6258.clone()]);
        wt_6264 = (self.g_S_5845.r().d[12].get() * 0.22);
        fz_6267 = ((-(self.g_S_5845.r().d[13].get())) * 10.0);
        ic_6268 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[3].get(), 0.6);
        ic2_6269 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[3].get(), 0.8);
        fd_6270 = self.f_mx_832(&self.g_P_5846.r().d[3].get(), &self.g_P_5846.r().d[5].get(), 0.35);
        if (wt_6264 > 0.01) {
            cols_6263 = cols_6263.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6272: Arr<f64> = b0_;         return self.f_mx_832(&c_6272, &self.g_P_5846.r().d[10].get(), wt_6264);
 });;
        }
        y_6244 = 37;;
        'l1: while (y_6244 < 64) {
            ro_6265 = self.f_mx_832(&self.f_mx_832(&self.g_P_5846.r().d[3].get(), &self.g_P_5846.r().d[4].get(), 0.25), &self.g_P_5846.r().d[10].get(), self.f_sm_830_0(y_6244, 41, 60));;
            gr_6266 = (if (y_6244 < 42) { (0.35 * (1.0 - (((y_6244 - 37) as f64) / 5.0))) } else { 0.0 });;
            x_6243 = 0;; i_6245 = (y_6244 * 128);; i3_6246 = (i_6245 * 3);;
            'l2: while (x_6243 < 128) {
                d_6249 = l_g_GF_5797.get(i_6245);;
                if (d_6249 < 0.0) {
                    c_6248 = ro_6265.clone();;
                    if (d_6249 > fz_6267) {
                        z_6271 = (l_g_SF_5798.get(i_6245) + ((d_6249 - fz_6267) * 0.03));;
                        c_6248 = (if (self.g_S_5845.r().d[9].get() > 0.3) { (if (z_6271 > 0.56) { ic2_6269.clone() } else { (if (z_6271 > 0.36) { ic_6268.clone() } else { sn2_6259.clone() }) }) } else { (if (z_6271 > 0.5) { ic2_6269.clone() } else { ic_6268.clone() }) });;
                        if (d_6249 < (fz_6267 + 0.9)) {
                            c_6248 = ic2_6269.clone();;
                        }
                    }
                } else {
                    if (d_6249 < lv_6250) {
                        c_6248 = fd_6270.clone();;
                    } else {
                        k_6247 = l_g_GK_5799.geti(i_6245);;
                        c_6248 = cols_6263.get(k_6247);;
                        if (((k_6247 < 2) && (d_6249 < 3.7)) && (lv_6250 < 2.2)) {
                            c_6248 = bank_6262.clone();;
                        }
                        if (l_g_SF_5798.get(i_6245) < sn_6251) {
                            c_6248 = (if (((l_g_SF_5798.get(i_6245) > (sn_6251 - 0.1)) || (l_g_SF_5798.get(i_6245) > 0.7)) || ((k_6247 == 3) && (self.g_S_5845.r().d[9].get() > 0.9))) { sn2_6259.clone() } else { self.g_snow_5864.get() });;
                        } else {
                            if (l_g_SF_5798.get(i_6245) < ice_6252) {
                                c_6248 = (if (l_g_SF_5798.get(i_6245) > (ice_6252 - 0.07)) { sl2_6261.clone() } else { sl_6260.clone() });;
                            }
                        }
                        if ((pile_6253 > 0.0) && ((l_g_PH_5829.get(i_6245) < pile_6253) || (l_g_SF_5798.get(i_6245) < (pile_6253 * 1.1)))) {
                            c_6248 = self.g_snow_5864.get();;
                        }
                    }
                }
                if (gr_6266 > 0.0) {
                    self.g_F_5771.r().set(i3_6246, (c_6248.get(0) + ((self.g_P_5846.r().d[9].r().get(0) - c_6248.get(0)) * gr_6266)));;
                    self.g_F_5771.r().set((i3_6246 + 1), (c_6248.get(1) + ((self.g_P_5846.r().d[9].r().get(1) - c_6248.get(1)) * gr_6266)));;
                    self.g_F_5771.r().set((i3_6246 + 2), (c_6248.get(2) + ((self.g_P_5846.r().d[9].r().get(2) - c_6248.get(2)) * gr_6266)));;
                } else {
                    self.g_F_5771.r().set(i3_6246, c_6248.get(0));;
                    self.g_F_5771.r().set((i3_6246 + 1), c_6248.get(1));;
                    self.g_F_5771.r().set((i3_6246 + 2), c_6248.get(2));;
                }
                x_6243 = x_6243 + 1; i_6245 = i_6245 + 1; i3_6246 = (i3_6246 + 3);;
            }
            y_6244 = y_6244 + 1;
        }
        self.f_mirror_895();
        self.f_water_896();
        self.f_floats_897();
        c_3_8956 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[11].get(), 0.45);;
        d_3_8954 = self.f_mx_832(&self.g_P_5846.r().d[11].get(), &self.g_P_5846.r().d[12].get(), 0.12);;
        i_3_8951 = 0;;
        'l3: while (i_3_8951 < self.g_S_5845.r().ly_.r().len()) {
            k_3_8959 = self.g_S_5845.r().ly_.r().get(i_3_8951);;
            if (tr(k_3_8959.get(2)) && (l_g_GF_5797.getf(((k_3_8959.get(1) * 128.0) + k_3_8959.get(0))) > m::max(lv_6250, 0.0))) {
                self.f_q_834_4(k_3_8959.get(0), k_3_8959.get(1), &(if ((i_3_8951 % 3) != 0) { c_3_8956.clone() } else { d_3_8954.clone() }), f64::NAN);
                if ((i_3_8951 % 2) != 0) {
                    self.f_q_834_4((k_3_8959.get(0) + 1.0), k_3_8959.get(1), &(if ((i_3_8951 % 3) != 0) { c_3_8956.clone() } else { d_3_8954.clone() }), f64::NAN);
                }
            }
            i_3_8951 = i_3_8951 + 1;
        }
    }

    fn f_garden_889(&self) {
        let mut i_6231: i64 = 0;
        let mut m_6232: [f64; 3] = <[f64; 3]>::u();
        let mut x_6233: i64 = 0;
        let mut y_6234: f64 = f64::NAN;
        let mut bg_6237: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut hz_6238: f64 = f64::NAN;
        let mut hc_6239: Arr<f64> = <Arr<f64>>::u();
        let mut o1_6240: Arr<f64> = <Arr<f64>>::u();
        let mut o2_6241: Arr<f64> = <Arr<f64>>::u();
        let mut o3_6242: Arr<f64> = <Arr<f64>>::u();
        let mut o1_2_8942: Arr<f64> = <Arr<f64>>::u();
        let mut o2_2_8943: Arr<f64> = <Arr<f64>>::u();
        let mut o3_2_8944: Arr<f64> = <Arr<f64>>::u();
        bg_6237 = self.g_S_5845.r().bg_.get();
        hz_6238 = self.f_by_879(&Arr::<f64>::of(vec![0.1, 0.05, 0.02, 0.14, 0.86, 0.35, 0.62, 0.05, 0.36, 0.12, 0.12, 0.25]));
        hc_6239 = self.f_mx_832(&self.g_P_5846.r().d[9].get(), &bg_6237.get(31), hz_6238);
        o1_6240 = self.f_mx_832(&self.f_mx_832(&self.g_P_5846.r().d[11].get(), &self.g_P_5846.r().d[8].get(), 0.25), &self.g_P_5846.r().d[12].get(), 0.22);
        o2_6241 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[9].get(), 0.35);
        o3_6242 = self.f_mx_832(&self.g_P_5846.r().d[9].get(), &self.g_P_5846.r().d[2].get(), 0.5);
        o1_2_8942 = self.f_mx_832(&o1_6240, &bg_6237.get(33), (hz_6238 * 0.8));;
        o2_2_8943 = self.f_mx_832(&o2_6241, &bg_6237.get(33), (hz_6238 * 0.8));;
        o3_2_8944 = self.f_mx_832(&o3_6242, &bg_6237.get(34), (hz_6238 * 0.8));;
        if (self.g_wn_5856.get() > 0.0) {
            o1_2_8942 = self.f_mx_832(&o1_2_8942, &self.g_P_5846.r().d[9].get(), (0.35 * self.g_wn_5856.get()));;
            o2_2_8943 = self.f_mx_832(&o2_2_8943, &self.g_P_5846.r().d[9].get(), (0.3 * self.g_wn_5856.get()));;
        }
        if (self.g_S_5845.r().d[9].get() > 0.02) {
            hc_6239 = self.f_mx_832(&hc_6239, &self.g_snow_5864.get(), (0.5 * self.g_S_5845.r().d[9].get()));;
            o1_2_8942 = self.f_mx_832(&o1_2_8942, &self.g_snow_5864.get(), (0.55 * self.g_S_5845.r().d[9].get()));;
        }
        x_6233 = 0;;
        'l1: while (x_6233 < 128) {
            y_6234 = self.g_HIL_5801.get(x_6233);;
            'l2: while (y_6234 < 37.0) {
                self.f_q_834_2(x_6233, y_6234, &hc_6239, f64::NAN);
                y_6234 = y_6234 + 1.0;
            }
            x_6233 = x_6233 + 1;
        }
        self.f_ground_890();
        i_6231 = 0;;
        'l3: while (i_6231 < self.g_ORC_5800.len()) {
            m_6232 = self.g_ORC_5800.get(i_6231);;
            self.f_q_834_4(m_6232[0], m_6232[1], &(if (m_6232[2] == 0.0) { o1_2_8942.clone() } else { (if (m_6232[2] == 1.0) { o2_2_8943.clone() } else { o3_2_8944.clone() }) }), f64::NAN);
            i_6231 = i_6231 + 1;
        }
    }

    fn f_veil_887(&self, y0_6215: i64, y1_6216: i64, a_6217: f64, c_6218: &Arr<f64>) {
        let mut y_6219: i64 = 0;
        let mut x_6220: i64 = 0;
        let mut i_6221: i64 = 0;
        let mut v_6222: f64 = f64::NAN;
        if (a_6217 < 0.02) {
            return;
        }
        y_6219 = y0_6215;
        'l1: while (y_6219 < y1_6216) {
            x_6220 = 0;
            i_6221 = ((y_6219 * 128) * 3);
            'l2: while (x_6220 < 128) {
                v_6222 = m::min(0.97, (a_6217 * (1.0 - (0.3 * self.g_S_5845.r().fgx_.r().get(x_6220)))));
                { let t0 = self.g_F_5771.get(); let t1 = i_6221; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6218.get(0) - (self.g_F_5771.r().geti(i_6221) as f64)) * v_6222)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5771.get(); let t5 = (i_6221 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6218.get(1) - (self.g_F_5771.r().geti((i_6221 + 1)) as f64)) * v_6222)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5771.get(); let t9 = (i_6221 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6218.get(2) - (self.g_F_5771.r().geti((i_6221 + 2)) as f64)) * v_6222)); t8.set(t9, t11);  };
                x_6220 = x_6220 + 1; i_6221 = (i_6221 + 3);;
            }
            y_6219 = y_6219 + 1;
        }
    }

    fn f_wisps_888(&self, ys_6223: [f64; 3], a_6224: f64, c_6225: &Arr<f64>, sp_6226: f64) {
        let mut i_6227: i64 = 0;
        let mut X_6228: f64 = f64::NAN;
        let mut j_6229: i64 = 0;
        let mut x_6230: i64 = 0;
        if (a_6224 < 0.02) {
            return;
        }
        i_6227 = 0;
        'l1: while (i_6227 < 3) {
            X_6228 = (self.f_mod_833(((self.f_hs_831_0((((i_6227 * 3) as f64) + ys_6223[0])) * 230.0) + (self.g_t_5850.get() * (sp_6226 + ((i_6227 as f64) * 0.5)))), 236.0) - 90.0);
            j_6229 = 0;
            'l2: while (j_6229 < 4) {
                x_6230 = 0.max(i64f(m::floor(X_6228)));
                'l3: while ((x_6230 as f64) < m::min(128.0, (X_6228 + 90.0))) {
                    self.f_q_834_2(x_6230, (vg(&ys_6223, i_6227) + (j_6229 as f64)), &c_6225, ((m::sin(((((x_6230 as f64) - X_6228) / 90.0) * 3.141592653589793)) * vg(&([0.35, 0.8, 0.8, 0.35]), j_6229)) * a_6224));
                    x_6230 = x_6230 + 1;
                }
                j_6229 = j_6229 + 1;
            }
            i_6227 = i_6227 + 1;
        }
    }

    fn f_bar_835_2(&self, x_5946: f64, y_5947: f64, w_5948: f64, h_5949: f64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = i64f(m::round(x_5946));;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while ((j_5952 as f64) < h_5949) {
            i_5953 = 0;
            'l2: while ((i_5953 as f64) < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_clamp_828_2(&self, v_5925: i64, a_5926: i64, b_5927: i64) -> i64 {
        return (if (v_5925 < a_5926) { a_5926 } else { (if (v_5925 > b_5927) { b_5927 } else { v_5925 }) });
    }

    fn f_house_903(&self) {
        let l_g_SHA_5898 = self.g_SHA_5898.sl();
        let mut wl_6380: Arr<f64> = <Arr<f64>>::u();
        let mut wo_6381: Arr<f64> = <Arr<f64>>::u();
        let mut wo2_6382: Arr<f64> = <Arr<f64>>::u();
        let mut x_6383: i64 = 0;
        let mut y_6384: i64 = 0;
        let mut i_6385: i64 = 0;
        let mut a_6386: f64 = f64::NAN;
        let mut fire_6387: Arr<f64> = <Arr<f64>>::u();
        let mut inn_6388: Arr<f64> = <Arr<f64>>::u();
        let mut pap_6389: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6390: Arr<f64> = <Arr<f64>>::u();
        let mut c_6391: Arr<f64> = <Arr<f64>>::u();
        let mut sx_6392: f64 = f64::NAN;
        let mut gu_6393: f64 = f64::NAN;
        let mut fk_6394: f64 = f64::NAN;
        let mut c_3_9048: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9050: i64 = 0;
        let mut i_4_9051: i64 = 0;
        let mut x_3_9055: i64 = 0;
        let mut x_4_9056: i64 = 0;
        let mut x_5_9057: i64 = 0;
        let mut x_6_9058: i64 = 0;
        let mut x_7_9059: i64 = 0;
        wl_6380 = self.g_P_5846.r().d[17].get();
        wo_6381 = self.f_mx_832(&self.g_P_5846.r().d[16].get(), &self.g_P_5846.r().d[15].get(), 0.35);
        wo2_6382 = self.f_mx_832(&self.g_P_5846.r().d[2].get(), &self.g_P_5846.r().d[15].get(), 0.12);
        a_6386 = self.g_S_5845.r().lamp_.r().get(2);
        fire_6387 = Arr::<f64>::of(vec![255.0, 214.0, 128.0]);
        inn_6388 = self.f_mx_832(&self.f_mx_832(&self.g_P_5846.r().d[2].get(), &self.g_ik_5862.get(), 0.3), &Arr::<f64>::of(vec![255.0, 176.0, 96.0]), (0.12 + (a_6386 * (0.45 + (0.25 * (1.0 - self.g_wd_5854.get()))))));
        pap_6389 = self.f_mx_832(&self.f_mx_832(&self.g_P_5846.r().d[17].get(), &self.g_foam_5863.get(), 0.5), &fire_6387, (a_6386 * (0.55 + ((0.4 * (1.0 - self.g_wd_5854.get())) * (1.0 - self.g_wd_5854.get())))));
        lt_6390 = self.f_mx_832(&wl_6380, &fire_6387, ((0.35 * a_6386) * (1.0 - self.g_wd_5854.get())));
        fk_6394 = (0.94 + ((0.06 * m::sin((self.g_t_5850.get() * 1.7))) * m::sin((self.g_t_5850.get() * 0.63))));
        self.f_bar_835_1(72, 34, 32, 11, &lt_6390, f64::NAN);
        self.f_bar_835_1(74, 35, 8, 10, &inn_6388, f64::NAN);
        self.f_bar_835_1(75, 42, 6, 1, &self.f_mx_832(&inn_6388, &fire_6387, 0.25), f64::NAN);
        self.f_bar_835_1(76, 40, 3, 2, &self.f_mx_832(&inn_6388, &self.g_ik_5862.get(), 0.5), f64::NAN);
        self.f_bar_835_1(76, 43, 3, 1, &self.f_mx_832(&Arr::<f64>::of(vec![255.0, 140.0, 60.0]), &Arr::<f64>::of(vec![255.0, 210.0, 110.0]), (0.5 + (0.5 * m::sin((self.g_t_5850.get() * 2.3))))), 0.9);
        if (a_6386 > 0.05) {
            pap_6389 = self.f_mx_832(&self.f_mx_832(&pap_6389, &self.g_P_5846.r().d[17].get(), (0.2 * a_6386)), &pap_6389, fk_6394);;
        }
        self.f_bar_835_1(84, 35, 18, 10, &pap_6389, f64::NAN);
        if (a_6386 > 0.05) {
            self.f_bar_835_1(86, 38, 12, 5, &self.f_mx_832(&pap_6389, &Arr::<f64>::of(vec![255.0, 246.0, 200.0]), (0.45 * a_6386)), f64::NAN);
        }
        if (a_6386 > 0.45) {
            c_6391 = self.f_mx_832(&pap_6389, &self.g_ik_5862.get(), (((0.5 * (a_6386 - 0.45)) / 0.55) * (1.0 - (0.6 * self.g_wd_5854.get()))));;
            i_6385 = 0;;
            'l1: while (i_6385 < self.g_VAS_5896.len()) {
                self.f_bar_835_2(self.g_VAS_5896.at(i_6385)[0], self.g_VAS_5896.at(i_6385)[1], self.g_VAS_5896.at(i_6385)[2], self.g_VAS_5896.at(i_6385)[3], &c_6391, f64::NAN);
                i_6385 = i_6385 + 1;
            }
        }
        gu_6393 = ((self.f_by_879(&Arr::<f64>::of(vec![0.5, 0.55, 0.45, 0.12, 0.0, 0.0, 0.0, 0.4, 0.0, 0.12, 0.25, 0.0])) * m::max(self.g_wd_5854.get(), (self.g_wu_5855.get() * 0.8))) * (1.0 - self.g_wn_5856.get()));;
        if (gu_6393 > 0.03) {
            c_3_9048 = self.f_mx_832(&pap_6389, &self.g_P_5846.r().d[16].get(), 0.75);;
            sx_6392 = ((2.2 * m::sin(self.g_S_5845.r().d[31].get())) + (((self.g_w_5847.r().get(1) + self.g_w_5847.r().get(0)) * 2.0) * m::sin((self.g_t_5850.get() * 0.23))));;
            y_6384 = 35;;
            'l2: while (y_6384 < 45) {
                x_6383 = 84;;
                'l3: while (x_6383 < 102) {
                    i_3_9050 = l_g_SHA_5898.geti((((y_6384 - 35) * 30) + self.f_clamp_828_2(i64f(m::round((((((x_6383 - 84) + 6) as f64) + sx_6392) + ((((y_6384 - 35) as f64) * 0.12) * sx_6392)))), 0, 29)));;
                    if (i_3_9050 != 0) {
                        self.f_q_834_0(x_6383, y_6384, &c_3_9048, gu_6393);
                    }
                    x_6383 = x_6383 + 1;
                }
                y_6384 = y_6384 + 1;
            }
        }
        x_3_9055 = 84;;
        'l4: while (x_3_9055 < 103) {
            self.f_bar_835_1(x_3_9055, 35, 1, 10, &wo2_6382, f64::NAN);
            x_3_9055 = (x_3_9055 + 6);;
        }
        x_4_9056 = 87;;
        'l5: while (x_4_9056 < 102) {
            self.f_bar_835_1(x_4_9056, 35, 1, 10, &wo2_6382, 0.35);
            x_4_9056 = (x_4_9056 + 6);;
        }
        self.f_bar_835_1(84, 38, 18, 1, &wo2_6382, 0.5);
        self.f_bar_835_1(84, 41, 18, 1, &wo2_6382, 0.5);
        self.f_bar_835_1(84, 44, 18, 1, &wo2_6382, f64::NAN);
        if (self.g_S_5845.r().d[19].get() > 0.02) {
            x_5_9057 = i64f(m::round(((9.0 * self.g_S_5845.r().d[19].get()) * (0.62 + (0.38 * m::sin((self.g_S_5845.r().d[31].get() * 1.3)))))));;
            if (x_5_9057 > 0) {
                self.f_bar_835_1(84, 35, x_5_9057, 10, &wo_6381, f64::NAN);
                i_4_9051 = 2;;
                'l6: while (i_4_9051 < x_5_9057) {
                    self.f_bar_835_1((84 + i_4_9051), 35, 1, 10, &wo2_6382, f64::NAN);
                    i_4_9051 = (i_4_9051 + 3);;
                }
                self.f_bar_835_1(84, 37, x_5_9057, 1, &wo2_6382, f64::NAN);
                self.f_bar_835_1(84, 42, x_5_9057, 1, &wo2_6382, f64::NAN);
            }
        }
        self.f_bar_835_1(72, 34, 2, 11, &wo2_6382, f64::NAN);
        self.f_bar_835_1(82, 34, 2, 11, &wo2_6382, f64::NAN);
        self.f_bar_835_1(102, 34, 2, 11, &wo2_6382, f64::NAN);
        self.f_bar_835_1(68, 45, 38, 1, &self.f_mx_832(&wo_6381, &self.g_P_5846.r().d[11].get(), 0.25), f64::NAN);
        self.f_bar_835_1(68, 46, 38, 1, &wo_6381, f64::NAN);
        self.f_bar_835_1(69, 47, 36, 2, &self.f_mx_832(&wo2_6382, &self.g_ik_5862.get(), 0.35), f64::NAN);
        x_6_9058 = 70;;
        'l7: while (x_6_9058 < 104) {
            self.f_bar_835_1(x_6_9058, 47, 2, 4, &wo2_6382, f64::NAN);
            x_6_9058 = (x_6_9058 + 12);;
        }
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            x_7_9059 = 68;;
            'l8: while (x_7_9059 < 76) {
                if (self.f_hs_831_1(x_7_9059) < self.g_S_5845.r().d[9].get()) {
                    self.f_q_834_0(x_7_9059, 45, &self.g_snow_5864.get(), f64::NAN);
                }
                x_7_9059 = x_7_9059 + 1;
            }
        }
        self.f_bar_835_1(66, 48, 6, 1, &self.f_mx_832(&Arr::<f64>::of(vec![206.0, 204.0, 212.0]), &self.g_P_5846.r().d[15].get(), 0.4), f64::NAN);
        self.f_bar_835_1(66, 49, 7, 2, &self.f_mx_832(&Arr::<f64>::of(vec![150.0, 148.0, 166.0]), &self.g_P_5846.r().d[15].get(), 0.35), f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            self.f_bar_835_1(66, 48, 6, 1, &self.g_snow_5864.get(), self.g_S_5845.r().d[9].get());
        }
        let _ = self.g_GL_5861.push(R::new(S28 { _0_: Cell::new(78.0), _1_: Cell::new(40.0), _2_: Cell::new(13.0), _3_: Cell::new(self.g_FIRE_5836), _4_: Cell::new(((0.3 * a_6386) * (1.0 - (0.7 * self.g_wd_5854.get())))) }));
        if (a_6386 > 0.05) {
            let _ = self.g_GL_5861.push(R::new(S28 { _0_: Cell::new(92.0), _1_: Cell::new(40.0), _2_: Cell::new(17.0), _3_: Cell::new(self.g_FIRE_5836), _4_: Cell::new((((0.34 * a_6386) * fk_6394) * (1.0 - (0.7 * self.g_wd_5854.get())))) }));
        }
    }

    fn f_A9_906(&self) -> f64 {
        return (0.3 * self.g_S_5845.r().lamp_.r().get(2));
    }

    fn f_tone_881(&self, c_6177: &Arr<f64>, L_6178: f64) -> Arr<f64> {
        let mut A_6179: f64 = f64::NAN;
        let mut id_6180: f64 = f64::NAN;
        let mut i9_6181: i64 = 0;
        let mut m_6182: Arr<f64> = <Arr<f64>>::u();
        A_6179 = self.f_clamp_828_1((self.g_dark_5860.get() - { let t0 = L_6178; if tr(t0) { t0 } else { 0.0 } }), 0.0, 0.8);
        id_6180 = (((((c_6177.get(0) * 65536.0) + (c_6177.get(1) * 256.0)) + c_6177.get(2)) * 64.0) + (i64f(m::round((A_6179 * 20.0))) as f64));
        i9_6181 = 0;;
        'l1: while (i9_6181 < self.g_MK9_5868.len()) {
            if same(self.g_MK9_5868.get(i9_6181), id_6180) {
                return self.g_MV9_5869.get(i9_6181);
            }
            i9_6181 = i9_6181 + 1;
        }
        m_6182 = self.f_mx_832(&c_6177, &self.f_mx_832(&self.g_ik_5862.get(), &self.g_P_5846.r().d[2].get(), 0.35), A_6179);;
        let _ = self.g_MK9_5868.push(id_6180);
        let _ = self.g_MV9_5869.push(m_6182.clone());
        return m_6182.clone();
    }

    fn f_bar_835_3(&self, x_5946: f64, y_5947: f64, w_5948: i64, h_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = i64f(m::round(x_5946));;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_roof_905(&self) {
        let mut i_6399: i64 = 0;
        let mut x_6400: i64 = 0;
        let mut x0_6401: i64 = 0;
        let mut rf_6402: Arr<f64> = <Arr<f64>>::u();
        let mut r1_6403: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6404: Arr<f64> = <Arr<f64>>::u();
        let mut a_6405: f64 = f64::NAN;
        let mut u_6406: f64 = f64::NAN;
        let mut h_6407: f64 = f64::NAN;
        let mut y_6408: i64 = 0;
        let mut c_6409: Arr<f64> = <Arr<f64>>::u();
        let mut m_6410: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9060: i64 = 0;
        let mut i_3_9061: i64 = 0;
        let mut i_4_9062: i64 = 0;
        let mut x0_3_9064: i64 = 0;
        let mut x_3_9066: i64 = 0;
        let mut x_4_9067: i64 = 0;
        let mut x_5_9068: f64 = f64::NAN;
        let mut h_3_9070: i64 = 0;
        let mut h_4_9071: i64 = 0;
        let mut a_2_9072: f64 = f64::NAN;
        let mut u_2_9073: f64 = f64::NAN;
        let mut y_2_9074: f64 = f64::NAN;
        rf_6402 = self.g_P_5846.r().d[18].get();
        r1_6403 = self.f_mx_832(&rf_6402, &self.g_P_5846.r().d[4].get(), 0.22);
        r2_6404 = self.f_mx_832(&rf_6402, &self.g_ik_5862.get(), 0.3);
        i_6399 = 0;;
        'l1: while (i_6399 < 8) {
            x0_6401 = i64f(m::round(((81.0 - ((i_6399 as f64) * 1.75)) - ((if (i_6399 > 5) { (i_6399 - 5) } else { 0 }) as f64))));;
            self.f_bar_835_1(x0_6401, (26 + i_6399), (110 - x0_6401), 1, &(if (i_6399 == 0) { r2_6404.clone() } else { (if ((i_6399 % 3) == 1) { r1_6403.clone() } else { (if ((i_6399 % 3) == 0) { r2_6404.clone() } else { rf_6402.clone() }) }) }), f64::NAN);
            i_6399 = i_6399 + 1;
        }
        self.f_bar_835_1(80, 25, 28, 1, &r2_6404, f64::NAN);
        self.f_bar_835_1(67, 34, 43, 1, &self.f_mx_832(&r2_6404, &self.g_P_5846.r().d[2].get(), 0.5), f64::NAN);
        if (((self.g_S_5845.r().d[9].get() > 0.02) || (self.g_S_5845.r().d[10].get() > 0.05)) || (self.g_S_5845.r().d[11].get() > 0.05)) {
            i_2_9060 = (-1);;
            'l2: while (i_2_9060 < 8) {
                x0_3_9064 = i64f(m::round(((81.0 - ((i_2_9060 as f64) * 1.75)) - ((if (i_2_9060 > 5) { (i_2_9060 - 5) } else { 0 }) as f64))));;
                x_6400 = x0_3_9064;;
                'l3: while (x_6400 < 108) {
                    h_6407 = self.g_RFN_5808.get((((x_6400 * 9) + i_2_9060) + 1));;
                    if (h_6407 < (((self.g_S_5845.r().d[9].get() * 1.3) - 0.05) - (if (i_2_9060 > 5) { 0.12 } else { 0.0 }))) {
                        self.f_q_834_0(x_6400, (25 + i_2_9060), &(if ((i_2_9060 > 4) || (h_6407 > ((self.g_S_5845.r().d[9].get() * 1.3) - 0.16))) { self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.22) } else { self.g_snow_5864.get() }), f64::NAN);
                    } else {
                        if (h_6407 < (self.g_S_5845.r().d[10].get() * 0.52)) {
                            self.f_q_834_0(x_6400, (25 + i_2_9060), &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.3), f64::NAN);
                        } else {
                            if (self.f_hs_831_0((((x_6400 as f64) * 3.3) + ((i_2_9060 * 7) as f64))) < (self.g_S_5845.r().d[11].get() * 0.22)) {
                                self.f_q_834_0(x_6400, (25 + i_2_9060), &self.g_snow_5864.get(), f64::NAN);
                            }
                        }
                    }
                    x_6400 = x_6400 + 1;
                }
                i_2_9060 = i_2_9060 + 1;
            }
        }
        if (self.g_S_5845.r().d[10].get() > 0.1) {
            x_3_9066 = 70;;
            'l4: while (x_3_9066 < 102) {
                self.f_bar_835_1(x_3_9066, 35, 1, (1 + i64f(m::floor(((self.f_hs_831_1(x_3_9066) * 2.6) * self.g_S_5845.r().d[10].get())))), &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[3].get(), 0.3), f64::NAN);
                x_3_9066 = (x_3_9066 + 3);;
            }
        }
        c_6409 = self.f_tone_881(&Arr::<f64>::of(vec![236.0, 120.0, 60.0]), (0.3 + self.f_A9_906()));;
        a_6405 = (m::max(0.0, (self.g_WF_5866.get() - 0.2)) * 1.5);;
        i_3_9061 = 0;;
        'l5: while (i_3_9061 < 8) {
            h_3_9070 = (4 + (if (m::sin(((self.g_t_5850.get() * (1.3 + (3.5 * self.g_WF_5866.get()))) + ((i_3_9061 as f64) * 0.7))) > (0.25 - (a_6405 * 0.4))) { 0 } else { (-(i64f(m::round((a_6405 * 2.0))))) }));;
            if ((i_3_9061 != 2) && (i_3_9061 != 5)) {
                self.f_bar_835_1((74 + i_3_9061), 35, 1, 1.max(h_3_9070), &c_6409, f64::NAN);
            }
            i_3_9061 = i_3_9061 + 1;
        }
        m_6410 = self.f_tone_881(&self.g_WHT_5839, 0.3);;
        self.f_q_834_0(74, 36, &m_6410, f64::NAN);
        self.f_bar_835_1(77, 36, 2, 1, &m_6410, f64::NAN);
        self.f_q_834_0(81, 36, &m_6410, f64::NAN);
        a_2_9072 = self.g_S_5845.r().lamp_.r().get(2);;
        u_6406 = (m::sin((self.g_S_5845.r().d[31].get() * 1.15)) * (0.4 + ((3.2 * self.g_WF_5866.get()) * self.g_WF_5866.get())));;
        x_4_9067 = (69 + i64f(m::round(u_6406)));;
        y_6408 = (36 + (if (m::abs(u_6406) > 1.6) { (-1) } else { 0 }));;
        self.f_q_834_0(69, 35, &self.f_tone_881(&self.g_INKC_5837, f64::NAN), f64::NAN);
        self.f_bar_835_1((x_4_9067 - 1), y_6408, 4, 5, &self.f_mx_832(&self.f_tone_881(&Arr::<f64>::of(vec![232.0, 84.0, 60.0]), f64::NAN), &Arr::<f64>::of(vec![255.0, 138.0, 72.0]), (0.75 * a_2_9072)), f64::NAN);
        self.f_bar_835_1((x_4_9067 - 1), (y_6408 + 1), 3, 3, &self.f_mx_832(&self.f_tone_881(&Arr::<f64>::of(vec![244.0, 128.0, 92.0]), f64::NAN), &Arr::<f64>::of(vec![255.0, 214.0, 128.0]), a_2_9072), f64::NAN);
        self.f_bar_835_1(x_4_9067, (y_6408 + 5), 2, 1, &self.f_tone_881(&self.g_INKC_5837, f64::NAN), f64::NAN);
        self.f_bar_835_1(x_4_9067, (y_6408 - 1), 2, 1, &self.f_tone_881(&self.g_INKC_5837, f64::NAN), f64::NAN);
        if (a_2_9072 > 0.02) {
            let _ = self.g_GL_5861.push(R::new(S28 { _0_: Cell::new((x_4_9067 as f64)), _1_: Cell::new(((y_6408 + 2) as f64)), _2_: Cell::new(14.0), _3_: Cell::new(self.g_FIRE_5836), _4_: Cell::new(((0.55 * a_2_9072) * (1.0 - (0.65 * self.g_wd_5854.get())))) }));
        }
        if ((self.g_S_5845.r().d[20].get() > 0.02) && (self.g_pg_5852.get() != 4.0)) {
            i_4_9062 = 0;;
            'l6: while (i_4_9062 < 5) {
                u_2_9073 = (((self.g_t_5850.get() * 0.16) + ((i_4_9062 as f64) / 5.0)) % 1.0);;
                x_5_9068 = ((96.0 + (u_2_9073 * 3.0)) - (((u_2_9073 * u_2_9073) * 26.0) * (0.3 + self.g_WF_5866.get())));;
                y_2_9074 = (25.0 - (u_2_9073 * 11.0));;
                h_4_9071 = i64f(m::round((1.0 + (u_2_9073 * 4.0))));;
                self.f_bar_835_3((x_5_9068 - ((h_4_9071 as f64) / 2.0)), y_2_9074, h_4_9071, 1, &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[5].get(), 0.45), (0.6 * (1.0 - u_2_9073)));
                self.f_bar_835_3(((x_5_9068 - ((h_4_9071 as f64) / 2.0)) + 1.0), (y_2_9074 - 1.0), (h_4_9071 - 1), 1, &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[5].get(), 0.3), (0.6 * (1.0 - u_2_9073)));
                i_4_9062 = i_4_9062 + 1;
            }
        }
    }

    fn f_bar_835_4(&self, x_5946: i64, y_5947: f64, w_5948: i64, h_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = x_5946;;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_inw_892_3(&self, x_6273: i64, y_6274: f64) -> bool {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let mut d_6275: f64 = f64::NAN;
        let mut x_2_8960: i64 = 0;
        let mut y_2_8961: i64 = 0;
        x_2_8960 = x_6273;;
        y_2_8961 = i64f(m::round(y_6274));;
        if ((((x_2_8960 < 0) || (x_2_8960 >= 128)) || (y_2_8961 < 37)) || (y_2_8961 >= 64)) {
            return false;
        }
        d_6275 = l_g_GF_5797.get(((y_2_8961 * 128) + x_2_8960));
        return (if (d_6275 < 0.0) { (d_6275 <= ((-(self.g_S_5845.r().d[13].get())) * 10.0)) } else { (d_6275 < self.g_S_5845.r().d[8].get()) });
    }

    fn f_wq_893_4(&self, x_6276: i64, y_6277: f64, c_6278: &Arr<f64>, a_6279: f64) {
        if self.f_inw_892_3(x_6276, y_6277) {
            self.f_q_834_2(x_6276, y_6277, &c_6278, a_6279);
        }
    }

    fn f_wbar_894_6(&self, x_6280: i64, y_6281: f64, l_6282: i64, c_6283: &Arr<f64>, a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = x_6280;;
        i_6285 = 0;
        'l1: while (i_6285 < l_6282) {
            self.f_wq_893_4((x_2_8962 + i_6285), y_6281, &c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_wbar_894_7(&self, x_6280: f64, y_6281: f64, l_6282: f64, c_6283: &Arr<f64>, a_6284: f64) {
        let mut i_6285: i64 = 0;
        let mut x_2_8962: i64 = 0;
        x_2_8962 = i64f(m::round(x_6280));;
        i_6285 = 0;
        'l1: while ((i_6285 as f64) < l_6282) {
            self.f_wq_893_4((x_2_8962 + i_6285), y_6281, &c_6283, a_6284);
            i_6285 = i_6285 + 1;
        }
    }

    fn f_bar_835_5(&self, x_5946: f64, y_5947: f64, w_5948: i64, h_5949: f64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = i64f(m::round(x_5946));;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while ((j_5952 as f64) < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_bar_835_6(&self, x_5946: f64, y_5947: f64, w_5948: f64, h_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = i64f(m::round(x_5946));;
        y_2_8814 = i64f(m::round(y_5947));;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while ((i_5953 as f64) < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_bridge_899(&self) {
        let mut n_6328: i64 = 0;
        let mut b_6329: [f64; 5] = <[f64; 5]>::u();
        let mut x_6330: i64 = 0;
        let mut y_6331: f64 = f64::NAN;
        let mut h_6332: f64 = f64::NAN;
        let mut U_6333: f64 = f64::NAN;
        let mut wd1_6334: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6335: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6336: Arr<f64> = <Arr<f64>>::u();
        let mut md_6337: Arr<f64> = <Arr<f64>>::u();
        let mut sn2_6338: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6339: Arr<f64> = <Arr<f64>>::u();
        let mut up_6340: i64 = 0;
        let mut i_6341: i64 = 0;
        let mut x1_6342: f64 = f64::NAN;
        let mut L_6343: f64 = f64::NAN;
        let mut e_6344: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6345: i64 = 0;
        let mut j_6346: i64 = 0;
        let mut i_2_9020: f64 = f64::NAN;
        let mut x_3_9023: f64 = f64::NAN;
        let mut x_4_9024: f64 = f64::NAN;
        let mut x_5_9025: f64 = f64::NAN;
        let mut x_6_9026: f64 = f64::NAN;
        U_6333 = m::max((self.g_sunV_5858.get() * 0.45), (self.g_moonV_5859.get() * 0.2));
        wd1_6334 = self.f_mx_832(&self.f_tone_881(&Arr::<f64>::of(vec![226.0, 200.0, 178.0]), 0.12), &(if (self.g_sunV_5858.get() > 0.05) { self.g_low_5865.get() } else { self.g_snow_5864.get() }), U_6333);
        lt_6335 = self.f_tone_881(&Arr::<f64>::of(vec![246.0, 226.0, 200.0]), 0.2);
        dk_6336 = self.f_tone_881(&Arr::<f64>::of(vec![112.0, 88.0, 116.0]), 0.0);
        md_6337 = self.f_mx_832(&wd1_6334, &dk_6336, 0.35);
        sn2_6338 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.25);
        sl_6339 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.3);
        up_6340 = i64f(m::round(self.f_clamp_828_0(((self.g_S_5845.r().d[8].get() - 2.0) * 0.3), 0, 2)));
        L_6343 = m::max((self.g_sunV_5858.get() * 0.7), (self.g_moonV_5859.get() * 0.5));
        n_6328 = 0;;
        'l1: while (n_6328 < 4) {
            b_6329 = self.g_BR_5888.get(n_6328);;
            x1_6342 = b_6329[1];;
            h_6332 = b_6329[3];;
            y_6331 = b_6329[2];;
            w1_6345 = (if (n_6328 != 0) { 2 } else { 1 });;
            e_6344 = self.f_mx_832(&lt_6335, &(if (self.g_sunV_5858.get() > 0.05) { self.g_low_5865.get() } else { self.g_snow_5864.get() }), L_6343);;
            i_6341 = 1;;
            'l2: while (i_6341 < 3) {
                x_6330 = i64f(m::round(self.f_lerp_829_0((b_6329[0] + 1.0), ((x1_6342 - 1.0) - (w1_6345 as f64)), ((i_6341 as f64) / 2.0))));;
                self.f_bar_835_4(x_6330, ((y_6331 + h_6332) + 1.0), w1_6345, ((1 + n_6328) - up_6340), &dk_6336, f64::NAN);
                j_6346 = 0;
                'l3: while (j_6346 < 3) {
                    self.f_wbar_894_6((x_6330 + i64f(m::round(m::sin((((self.g_t_5850.get() * 1.3) + ((j_6346 * 2) as f64)) + (n_6328 as f64)))))), (((((y_6331 + h_6332) + 2.0) + (n_6328 as f64)) - (up_6340 as f64)) + (j_6346 as f64)), w1_6345, &dk_6336, (0.4 - ((j_6346 as f64) * 0.1)));
                    j_6346 = j_6346 + 1;
                }
                i_6341 = i_6341 + 1;
            }
            self.f_wbar_894_7(b_6329[0], ((y_6331 + h_6332) + 1.0), (x1_6342 - b_6329[0]), &self.g_P_5846.r().d[10].get(), 0.6);
            if (n_6328 < 3) {
                self.f_bar_835_5(b_6329[4], y_6331, 5, (self.g_BR_5888.at((n_6328 + 1))[2] - y_6331), &wd1_6334, f64::NAN);
                self.f_bar_835_5((b_6329[4] + 5.0), (y_6331 + h_6332), 1, ((self.g_BR_5888.at((n_6328 + 1))[2] - y_6331) - h_6332), &dk_6336, f64::NAN);
                self.f_bar_835_3(b_6329[4], (y_6331 + 2.0), 5, 1, &md_6337, f64::NAN);
                if (self.g_S_5845.r().d[9].get() > 0.02) {
                    x_3_9023 = b_6329[4];;
                    'l4: while (x_3_9023 < (b_6329[4] + 5.0)) {
                        if (self.g_RFN_5808.getf(((x_3_9023 * 9.0) + (n_6328 as f64))) < ((self.g_S_5845.r().d[9].get() * 1.35) - 0.1)) {
                            self.f_bar_835_5(x_3_9023, y_6331, 1, (self.g_BR_5888.at((n_6328 + 1))[2] - y_6331), &self.g_snow_5864.get(), f64::NAN);
                        }
                        x_3_9023 = x_3_9023 + 1.0;
                    }
                }
            }
            self.f_bar_835_2(b_6329[0], y_6331, (x1_6342 - b_6329[0]), h_6332, &wd1_6334, f64::NAN);
            self.f_bar_835_6(b_6329[0], y_6331, (x1_6342 - b_6329[0]), 1, &e_6344, f64::NAN);
            self.f_bar_835_6((if (n_6328 < 3) { (b_6329[4] + 5.0) } else { b_6329[0] }), (y_6331 + h_6332), (x1_6342 - (if (n_6328 < 3) { (b_6329[4] + 5.0) } else { b_6329[0] })), 1, &dk_6336, f64::NAN);
            if (h_6332 > 1.0) {
                x_4_9024 = (b_6329[0] + 4.0);;
                'l5: while (x_4_9024 < x1_6342) {
                    self.f_bar_835_5(x_4_9024, (y_6331 + 1.0), 1, (h_6332 - 1.0), &md_6337, f64::NAN);
                    x_4_9024 = (x_4_9024 + 5.0);;
                }
            }
            if ((((self.g_S_5845.r().d[9].get() > 0.02) || (self.g_S_5845.r().d[10].get() > 0.05)) || (self.g_S_5845.r().d[11].get() > 0.05)) || (self.g_S_5845.r().d[14].get() > 0.05)) {
                x_5_9025 = m::max(0.0, b_6329[0]);;
                'l6: while (x_5_9025 < x1_6342) {
                    i_2_9020 = self.g_RFN_5808.getf(((x_5_9025 * 9.0) + (n_6328 as f64)));;
                    if (i_2_9020 < ((self.g_S_5845.r().d[9].get() * 1.35) - 0.1)) {
                        self.f_bar_835_5(x_5_9025, y_6331, 1, h_6332, &(if (i_2_9020 > ((self.g_S_5845.r().d[9].get() * 1.35) - 0.24)) { sn2_6338.clone() } else { self.g_snow_5864.get() }), f64::NAN);
                        if (((self.g_S_5845.r().d[9].get() > 0.7) && (x_5_9025 > b_6329[0])) && (x_5_9025 < (x1_6342 - 1.0))) {
                            self.f_q_834_4(x_5_9025, (y_6331 - 1.0), &self.g_snow_5864.get(), f64::NAN);
                        }
                    } else {
                        if (i_2_9020 < (self.g_S_5845.r().d[10].get() * 0.62)) {
                            self.f_bar_835_5(x_5_9025, y_6331, 1, (if ((h_6332 > 1.0) && (i_2_9020 > 0.4)) { 1.0 } else { h_6332 }), &sl_6339, f64::NAN);
                        } else {
                            if (self.f_hs_831_0(((x_5_9025 * 3.7) + (n_6328 as f64))) < (self.g_S_5845.r().d[11].get() * 0.5)) {
                                self.f_q_834_4(x_5_9025, (y_6331 - ((if tr((x_5_9025 % 3.0)) { 0 } else { 1 }) as f64)), &self.g_snow_5864.get(), f64::NAN);
                            } else {
                                if (self.f_hs_831_0(((x_5_9025 * 5.9) + ((n_6328 * 3) as f64))) < (self.g_S_5845.r().d[14].get() * 0.2)) {
                                    self.f_q_834_4(x_5_9025, (y_6331 + (x_5_9025 % h_6332)), &(if tr((x_5_9025 % 2.0)) { self.g_P_5846.r().d[11].get() } else { self.g_P_5846.r().d[12].get() }), f64::NAN);
                                }
                            }
                        }
                    }
                    x_5_9025 = x_5_9025 + 1.0;
                }
            }
            if (up_6340 > 1) {
                x_6_9026 = m::max(0.0, b_6329[0]);;
                'l7: while (x_6_9026 < x1_6342) {
                    if (m::sin((((x_6_9026 * 0.5) + (self.g_t_5850.get() * 3.0)) + ((n_6328 * 2) as f64))) > 0.1) {
                        self.f_q_834_4(x_6_9026, ((y_6331 + h_6332) - ((if (m::sin(((x_6_9026 * 0.23) - (self.g_t_5850.get() * 2.0))) > 0.5) { 1 } else { 0 }) as f64)), &self.g_foam_5863.get(), 0.85);
                    }
                    x_6_9026 = x_6_9026 + 1.0;
                }
            }
            n_6328 = n_6328 + 1;
        }
    }

    fn f_amb_882(&self, x_6183: i64) -> f64 {
        let mut a_6184: f64 = f64::NAN;
        let mut d_6185: i64 = 0;
        let mut d_2_8892: i64 = 0;
        a_6184 = 0.0;
        d_6185 = (x_6183 - 8).abs();;
        if (d_6185 < 16) {
            a_6184 = (a_6184 + ((0.35 * self.g_S_5845.r().lamp_.r().get(0)) * (1.0 - ((d_6185 as f64) / 16.0))));;
        }
        d_2_8892 = (x_6183 - 84).abs();;
        if (d_2_8892 < 26) {
            a_6184 = (a_6184 + ((0.4 * self.g_S_5845.r().lamp_.r().get(2)) * (1.0 - ((d_2_8892 as f64) / 26.0))));;
        }
        return a_6184;
    }

    fn f_lantern_901(&self) {
        let mut a_6357: f64 = f64::NAN;
        let mut c_6358: Arr<f64> = <Arr<f64>>::u();
        let mut d_6359: Arr<f64> = <Arr<f64>>::u();
        let mut pt_6360: Arr<f64> = <Arr<f64>>::u();
        a_6357 = self.g_S_5845.r().lamp_.r().get(0);
        c_6358 = self.f_tone_881(&self.f_mx_832(&Arr::<f64>::of(vec![196.0, 194.0, 206.0]), &self.g_P_5846.r().d[9].get(), 0.2), self.f_amb_882(8));
        d_6359 = self.f_tone_881(&self.f_mx_832(&Arr::<f64>::of(vec![134.0, 132.0, 158.0]), &self.g_P_5846.r().d[9].get(), 0.2), self.f_amb_882(8));
        self.f_bar_835_1(4, 49, 9, 1, &self.f_tone_881(&Arr::<f64>::of(vec![120.0, 152.0, 104.0]), 0.1), f64::NAN);
        self.f_bar_835_1(5, 48, 7, 2, &d_6359, f64::NAN);
        self.f_bar_835_1(5, 48, 4, 1, &c_6358, f64::NAN);
        self.f_bar_835_1(7, 43, 3, 5, &c_6358, f64::NAN);
        self.f_bar_835_1(9, 43, 1, 5, &d_6359, f64::NAN);
        self.f_bar_835_1(5, 42, 7, 1, &c_6358, f64::NAN);
        self.f_bar_835_1(5, 43, 7, 1, &d_6359, f64::NAN);
        self.f_bar_835_1(6, 39, 5, 3, &d_6359, f64::NAN);
        pt_6360 = self.f_mx_832(&self.f_mx_832(&self.g_ik_5862.get(), &self.g_P_5846.r().d[9].get(), 0.3), &Arr::<f64>::of(vec![255.0, 220.0, 130.0]), (a_6357 * (0.92 + (0.08 * m::sin((self.g_t_5850.get() * 2.1))))));;
        self.f_bar_835_1(7, 39, 3, 3, &pt_6360, f64::NAN);
        self.f_bar_835_1(3, 38, 11, 1, &d_6359, f64::NAN);
        self.f_bar_835_1(4, 37, 9, 1, &c_6358, f64::NAN);
        self.f_bar_835_1(6, 36, 5, 1, &c_6358, f64::NAN);
        self.f_bar_835_1(8, 34, 1, 2, &c_6358, f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.3) {
            self.f_bar_835_1(4, 36, 9, 1, &self.g_snow_5864.get(), f64::NAN);
            if (self.g_S_5845.r().d[9].get() > 0.7) {
                self.f_bar_835_1(5, 35, 7, 1, &self.g_snow_5864.get(), f64::NAN);
            }
            self.f_bar_835_1(3, 37, 11, 1, &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.2), f64::NAN);
            self.f_bar_835_1(4, 48, 9, 1, &self.g_snow_5864.get(), f64::NAN);
        }
        if (self.g_S_5845.r().d[10].get() > 0.4) {
            self.f_bar_835_1(5, 36, 6, 1, &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.3), f64::NAN);
            self.f_bar_835_1(4, 39, 1, 2, &self.g_foam_5863.get(), f64::NAN);
            self.f_bar_835_1(12, 39, 1, 3, &self.g_foam_5863.get(), f64::NAN);
        }
        if (self.g_S_5845.r().d[11].get() > 0.4) {
            self.f_q_834_0(5, 36, &self.g_snow_5864.get(), f64::NAN);
            self.f_q_834_0(11, 36, &self.g_snow_5864.get(), f64::NAN);
            self.f_q_834_0(7, 35, &self.g_snow_5864.get(), f64::NAN);
            self.f_q_834_0(6, 47, &self.g_snow_5864.get(), f64::NAN);
        }
        if (a_6357 > 0.02) {
            let _ = self.g_GL_5861.push(R::new(S28 { _0_: Cell::new(8.0), _1_: Cell::new(40.0), _2_: Cell::new(13.0), _3_: Cell::new(self.g_FIRE_5836), _4_: Cell::new(((0.55 * a_6357) * (1.0 - (0.6 * self.g_wd_5854.get())))) }));
        }
    }

    fn f_stones_900(&self) {
        let mut n_6347: i64 = 0;
        let mut s_6348: [f64; 4] = <[f64; 4]>::u();
        let mut y_6349: i64 = 0;
        let mut x_6350: i64 = 0;
        let mut h_6351: f64 = f64::NAN;
        let mut l_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        let mut d_6354: Arr<f64> = <Arr<f64>>::u();
        let mut z_6355: f64 = f64::NAN;
        let mut sh_6356: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9032: f64 = f64::NAN;
        c_6353 = self.f_tone_881(&Arr::<f64>::of(vec![188.0, 184.0, 200.0]), self.f_amb_882(66));
        d_6354 = self.f_tone_881(&Arr::<f64>::of(vec![128.0, 124.0, 152.0]), self.f_amb_882(66));
        z_6355 = self.f_clamp_828_0((1.7 - (self.g_S_5845.r().d[8].get() * 0.2)), 0, 2);
        sh_6356 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.25);
        n_6347 = 0;;
        'l1: while (n_6347 < 3) {
            s_6348 = self.g_ST_5889.get(n_6347);;
            self.f_wbar_894_7((s_6348[0] - s_6348[2]), (s_6348[1] + 1.8), ((2.0 * s_6348[2]) + 1.0), &self.g_P_5846.r().d[10].get(), 0.55);
            if (z_6355 > 0.35) {
                y_6349 = (-2);;
                'l2: while (y_6349 <= 1) {
                    h_6351 = (s_6348[2] * m::sqrt(m::max(0.0, (1.0 - (((y_6349 * y_6349) as f64) / ((s_6348[3] * s_6348[3]) + 1.2))))));;
                    self.f_bar_835_6((s_6348[0] - h_6351), (((s_6348[1] + (y_6349 as f64)) - z_6355) + 1.0), (2.0 * h_6351), 1, &(if (y_6349 > 0) { d_6354.clone() } else { (if ((self.g_S_5845.r().d[9].get() > 0.45) && (y_6349 < 1)) { self.g_snow_5864.get() } else { (if ((self.g_S_5845.r().d[10].get() > 0.4) && (y_6349 < 0)) { self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.3) } else { (if (y_6349 < (-1)) { self.f_mx_832(&c_6353, &self.g_snow_5864.get(), 0.25) } else { c_6353.clone() }) }) }) }), f64::NAN);
                    y_6349 = y_6349 + 1;
                }
                if (self.g_S_5845.r().d[12].get() > 0.3) {
                    self.f_bar_835_3((s_6348[0] - 1.0), (s_6348[1] - z_6355), 3, 1, &self.g_foam_5863.get(), (0.5 * self.g_S_5845.r().d[12].get()));
                }
                if (self.g_S_5845.r().d[9].get() > 0.7) {
                    self.f_bar_835_6((s_6348[0] - (s_6348[2] * 0.7)), ((s_6348[1] - z_6355) - 2.0), (s_6348[2] * 1.4), 1, &self.g_snow_5864.get(), f64::NAN);
                }
                if (self.g_S_5845.r().d[11].get() > 0.3) {
                    x_6350 = 0;;
                    'l3: while (x_6350 < 4) {
                        self.f_q_834_4(((s_6348[0] - 3.0) + ((x_6350 * 2) as f64)), ((s_6348[1] - z_6355) - ((x_6350 % 2) as f64)), &self.g_snow_5864.get(), f64::NAN);
                        x_6350 = x_6350 + 1;
                    }
                }
            }
            l_6352 = (if (z_6355 < 1.3) { 1 } else { 0 });;
            if (l_6352 != 0) {
                x_3_9032 = (-(s_6348[2]));;
                'l4: while (x_3_9032 <= s_6348[2]) {
                    if (m::sin((((x_3_9032 * 1.3) + (self.g_t_5850.get() * 4.0)) + (n_6347 as f64))) > (-0.2)) {
                        self.f_wq_893_3((s_6348[0] + x_3_9032), (s_6348[1] + 1.0), &self.g_foam_5863.get(), 0.8);
                    }
                    x_3_9032 = x_3_9032 + 1.0;
                }
            }
            n_6347 = n_6347 + 1;
        }
    }

    fn f_shade_883(&self, x_6186: i64, y_6187: i64) -> f64 {
        return (if (self.g_w_5847.r().get(1) < 0.02) { 0.0 } else { (self.g_w_5847.r().get(1) * self.f_sm_830_3(((m::sin((((((x_6186 as f64) + (((y_6187 - 34) as f64) * 0.8)) - self.g_S_5845.r().d[25].get()) * 6.283185307179586) / 124.0)) + (0.16 * m::sin(((((x_6186 as f64) - self.g_S_5845.r().d[25].get()) * 0.31) + ((y_6187 as f64) * 0.5))))) + (0.14 * m::sin(((((x_6186 as f64) - self.g_S_5845.r().d[25].get()) * 0.17) - ((y_6187 as f64) * 0.37))))), (-0.1), 0.16)) });
    }

    fn f_cloudShade_922(&self) {
        let mut a_6563: f64 = f64::NAN;
        let mut x_6564: i64 = 0;
        let mut y_6565: i64 = 0;
        let mut v_6566: f64 = f64::NAN;
        let mut n_6567: i64 = 0;
        a_6563 = (self.g_w_5847.r().get(1) * (((0.34 * self.g_wd_5854.get()) + (0.3 * self.g_wn_5856.get())) + (0.26 * self.g_wu_5855.get())));
        if (a_6563 < 0.02) {
            return;
        }
        y_6565 = (37 - 3);;
        'l1: while (y_6565 < 64) {
            x_6564 = 0;;
            'l2: while (x_6564 < 128) {
                'c2: {
                    v_6566 = ((self.f_shade_883(x_6564, y_6565) * a_6563) / m::max(0.01, self.g_w_5847.r().get(1)));;
                    if (v_6566 < 0.01) {
                        break 'c2;
                    }
                    n_6567 = (((y_6565 * 128) + x_6564) * 3);;
                    { let t0 = self.g_F_5771.get(); let t1 = n_6567; let t2 = t0.geti(t1); let t3 = ((t2 as f64) * (1.0 - (v_6566 * 1.05))); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5771.get(); let t5 = (n_6567 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_6566 * 0.95))); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5771.get(); let t9 = (n_6567 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) * (1.0 - (v_6566 * 0.7))); t8.set(t9, t11);  };
                    { let t12 = self.g_F_5771.get(); let t13 = (n_6567 + 3); let t14 = t12.geti(t13); let t15 = ((t14 as f64) * (1.0 - (v_6566 * 1.05))); t12.set(t13, t15);  };
                    { let t16 = self.g_F_5771.get(); let t17 = (n_6567 + 4); let t18 = t16.geti(t17); let t19 = ((t18 as f64) * (1.0 - (v_6566 * 0.95))); t16.set(t17, t19);  };
                    { let t20 = self.g_F_5771.get(); let t21 = (n_6567 + 5); let t22 = t20.geti(t21); let t23 = ((t22 as f64) * (1.0 - (v_6566 * 0.7))); t20.set(t21, t23);  };
                }
                x_6564 = (x_6564 + 2);;
            }
            y_6565 = y_6565 + 1;
        }
    }

    fn f_bar_835_7(&self, x_5946: f64, y_5947: i64, w_5948: i64, h_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let mut j_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        x_2_8813 = i64f(m::round(x_5946));;
        y_2_8814 = y_5947;;
        j_5952 = 0;
        'l1: while (j_5952 < h_5949) {
            i_5953 = 0;
            'l2: while (i_5953 < w_5948) {
                self.f_q_834_0((x_2_8813 + i_5953), (y_2_8814 + j_5952), &c_5950, a_5951);
                i_5953 = i_5953 + 1;
            }
            j_5952 = j_5952 + 1;
        }
    }

    fn f_knocker_902(&self) {
        let mut s_6361: R<S17> = <R<S17>>::u();
        let mut rate_6362: f64 = f64::NAN;
        let mut gn_6363: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6364: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6365: Arr<f64> = <Arr<f64>>::u();
        let mut st_6366: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6367: Arr<f64> = <Arr<f64>>::u();
        let mut wo_6368: Arr<f64> = <Arr<f64>>::u();
        let mut i_6369: i64 = 0;
        let mut x_6370: i64 = 0;
        let mut y_6371: f64 = f64::NAN;
        let mut u_6372: f64 = f64::NAN;
        let mut v_6373: f64 = f64::NAN;
        let mut ca_6374: f64 = f64::NAN;
        let mut sa_6375: f64 = f64::NAN;
        let mut tg_6376: f64 = f64::NAN;
        let mut mxp_6377: f64 = f64::NAN;
        let mut myp_6378: f64 = f64::NAN;
        let mut sh_6379: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9034: f64 = f64::NAN;
        let mut u_3_9035: f64 = f64::NAN;
        let mut u_4_9036: f64 = f64::NAN;
        let mut v_3_9038: f64 = f64::NAN;
        let mut y_3_9040: i64 = 0;
        let mut y_4_9041: i64 = 0;
        let mut i_3_9043: i64 = 0;
        let mut i_4_9044: i64 = 0;
        let mut i_5_9045: i64 = 0;
        s_6361 = self.g_S_5845.r().kn_.get();
        rate_6362 = (self.f_by_879(&Arr::<f64>::of(vec![0.12, 0.12, 0.13, 0.11, 0.12, 0.2, 0.5, 0.13, 0.07, 0.1, 0.1, 0.36])) * self.f_clamp_828_0((1.0 - (self.g_S_5845.r().d[9].get() * 1.4)), 0, 1));
        gn_6363 = self.f_tone_881(&Arr::<f64>::of(vec![176.0, 204.0, 104.0]), 0.12);
        gl_6364 = self.f_tone_881(&Arr::<f64>::of(vec![228.0, 240.0, 160.0]), 0.12);
        gd_6365 = self.f_tone_881(&Arr::<f64>::of(vec![88.0, 128.0, 84.0]), 0.12);
        st_6366 = self.f_tone_881(&Arr::<f64>::of(vec![184.0, 180.0, 196.0]), 0.1);
        sd_6367 = self.f_tone_881(&Arr::<f64>::of(vec![126.0, 122.0, 150.0]), 0.1);
        wo_6368 = self.f_tone_881(&Arr::<f64>::of(vec![112.0, 88.0, 116.0]), 0.05);
        sh_6379 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[7].get(), 0.25);
        if ((s_6361.f_.get() < 1.0) && (s_6361.p_.get() == 0.0)) {
            {  let t0 = s_6361.f_.get(); let t1 = (t0 + (rate_6362 * self.g_dt_5851.get())); s_6361.f_.set(t1);  };
        } else {
            if (s_6361.p_.get() == 0.0) {
                s_6361.p_.set(1.0);;
                s_6361.t_.set(0.0);;
            }
        }
        {  let t2 = s_6361.t_.get(); let t3 = (t2 + self.g_dt_5851.get()); s_6361.t_.set(t3);  };
        if ((s_6361.p_.get() == 1.0) && (s_6361.t_.get() > 0.3)) {
            s_6361.f_.set(m::max(0.0, (s_6361.f_.get() - (self.g_dt_5851.get() * 0.8))));;
        }
        if ((s_6361.p_.get() == 1.0) && (s_6361.f_.get() <= 0.0)) {
            s_6361.p_.set(0.0);;
            s_6361.f_.set(0.000001);;
            s_6361.b_.set(1.0);;
        }
        tg_6376 = (if (s_6361.p_.get() == 1.0) { 0.5 } else { (-0.42) });;
        {  let t4 = s_6361.v_.get(); let t5 = (t4 + ((((tg_6376 - s_6361.a_.get()) * 60.0) - (s_6361.v_.get() * 5.0)) * self.g_dt_5851.get())); s_6361.v_.set(t5);  };
        {  let t6 = s_6361.a_.get(); let t7 = (t6 + (s_6361.v_.get() * self.g_dt_5851.get())); s_6361.a_.set(t7);  };
        if (s_6361.a_.get() < (-0.42)) {
            s_6361.a_.set((-0.42));;
            if tr(s_6361.b_.get()) {
                s_6361.b_.set(0.0);;
                s_6361.k_.set(0.0);;
                if ((self.g_w_5847.r().get(11) < 0.2) && (self.g_w_5847.r().get(2) < 0.2)) {
                    let _ = self.g_S_5845.r().rg_.r().push(Arr::<f64>::of(vec![79.0, 55.0, 0.0]));
                }
            }
            s_6361.v_.set(((-s_6361.v_.get()) * 0.3));;
        }
        if (s_6361.a_.get() > 0.52) {
            s_6361.a_.set(0.52);;
            s_6361.v_.set(((-s_6361.v_.get()) * 0.25));;
        }
        {  let t8 = s_6361.k_.get(); let t9 = (t8 + self.g_dt_5851.get()); s_6361.k_.set(t9);  };
        self.f_bar_835_1(79, 60, 8, 2, &st_6366, f64::NAN);
        self.f_bar_835_1(80, 59, 6, 1, &st_6366, f64::NAN);
        self.f_bar_835_1(79, 62, 9, 1, &sd_6367, f64::NAN);
        self.f_bar_835_1(85, 60, 2, 2, &sd_6367, f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            self.f_bar_835_1(80, 59, 6, 1, &self.g_snow_5864.get(), f64::NAN);
        }
        self.f_bar_835_1(93, 58, 12, 1, &st_6366, f64::NAN);
        self.f_bar_835_1(92, 59, 14, 2, &st_6366, f64::NAN);
        self.f_bar_835_1(93, 61, 12, 2, &sd_6367, f64::NAN);
        self.f_bar_835_1(94, 63, 10, 1, &sd_6367, f64::NAN);
        self.f_bar_835_1(94, 58, 10, 1, &self.f_mx_832(&self.g_P_5846.r().d[10].get(), &self.g_P_5846.r().d[3].get(), 0.4), f64::NAN);
        self.f_bar_835_1(94, 59, 10, 1, &(if (self.g_S_5845.r().d[9].get() > 0.5) { self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[3].get(), 0.35) } else { self.g_P_5846.r().d[3].get() }), f64::NAN);
        u_6372 = self.f_mod_833((self.g_t_5850.get() * 1.3), 4.0);;
        if (self.g_S_5845.r().d[9].get() < 0.5) {
            self.f_bar_835_7((95.0 + (u_6372 * 2.0)), 59, 2, 1, &self.g_foam_5863.get(), 0.8);
        }
        self.f_bar_835_1(94, 60, 8, 1, &self.f_mx_832(&st_6366, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.25), f64::NAN);
        self.f_q_834_0(93, 61, &self.f_tone_881(&Arr::<f64>::of(vec![128.0, 164.0, 108.0]), 0.1), f64::NAN);
        self.f_bar_835_1(96, 62, 3, 1, &self.f_tone_881(&Arr::<f64>::of(vec![128.0, 164.0, 108.0]), 0.1), f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            self.f_bar_835_1(92, 58, 2, 1, &self.g_snow_5864.get(), f64::NAN);
            self.f_bar_835_1(103, 58, 3, 1, &self.g_snow_5864.get(), f64::NAN);
            self.f_bar_835_1(93, 57, 1, 1, &self.g_snow_5864.get(), f64::NAN);
        }
        self.f_bar_835_1((90 + 1), 52, 2, 9, &wo_6368, f64::NAN);
        self.f_bar_835_1(97, 48, 9, 1, &gl_6364, f64::NAN);
        self.f_bar_835_1(97, 49, 9, 1, &gd_6365, f64::NAN);
        self.f_bar_835_1(101, 47, 1, 3, &gn_6363, f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            self.f_bar_835_1(97, 47, 8, 1, &self.g_snow_5864.get(), f64::NAN);
        }
        ca_6374 = m::cos(s_6361.a_.get());;
        sa_6375 = m::sin(s_6361.a_.get());;
        mxp_6377 = (90.0 + (8.0 * ca_6374));;
        myp_6378 = (55.0 + (8.0 * sa_6375));;
        if (self.g_S_5845.r().d[9].get() < 0.6) {
            v_6373 = self.f_by_879(&Arr::<f64>::of(vec![0.6, 0.6, 0.6, 0.6, 0.6, 0.8, 1.0, 0.6, 0.4, 0.4, 0.6, 1.0]));;
            y_6371 = (if (s_6361.p_.get() == 1.0) { 58.0 } else { (myp_6378 - 1.0) });;
            i_6369 = 50;;
            'l1: while ((i_6369 as f64) < y_6371) {
                if (m::sin((((i_6369 as f64) * 1.4) - (self.g_t_5850.get() * 11.0))) > ((-0.9) + (1.0 - v_6373))) {
                    self.f_q_834_0(97, i_6369, &self.g_foam_5863.get(), 0.95);
                    if (v_6373 > 0.9) {
                        self.f_q_834_0(98, i_6369, &self.g_foam_5863.get(), 0.7);
                    }
                }
                i_6369 = i_6369 + 1;
            }
        } else {
            self.f_bar_835_1(97, 50, 1, (2 + i64f(m::round((2.0 * self.g_S_5845.r().d[9].get())))), &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[3].get(), 0.25), f64::NAN);
            self.f_q_834_0(98, 50, &self.g_foam_5863.get(), f64::NAN);
        }
        y_3_9040 = (55 - 7);;
        'l2: while (y_3_9040 <= (55 + 7)) {
            x_6370 = (90 - 10);;
            'l3: while (x_6370 <= (90 + 9)) {
                'c3: {
                    u_2_9034 = ((((x_6370 - 90) as f64) * ca_6374) + (((y_3_9040 - 55) as f64) * sa_6375));;
                    v_3_9038 = ((((-(x_6370 - 90)) as f64) * sa_6375) + (((y_3_9040 - 55) as f64) * ca_6374));;
                    if ((((u_2_9034 < -9.0) || (u_2_9034 > 8.4)) || (v_3_9038 < (-1.5))) || (v_3_9038 > 1.5)) {
                        break 'c3;
                    }
                    if ((u_2_9034 > 6.3) && (v_3_9038 < (((u_2_9034 - 6.3) * 1.2) - 1.2))) {
                        break 'c3;
                    }
                    self.f_q_834_0(x_6370, y_3_9040, &(if ((self.g_S_5845.r().d[9].get() > 0.5) && (v_3_9038 < (-0.5))) { self.g_snow_5864.get() } else { (if (((u_2_9034 > (-5.4)) && (u_2_9034 < (-4.3))) || ((u_2_9034 > 2.6) && (u_2_9034 < 3.7))) { self.f_mx_832(&gn_6363, &gd_6365, 0.5) } else { (if (v_3_9038 < (-0.45)) { gl_6364.clone() } else { (if (v_3_9038 > 0.55) { gd_6365.clone() } else { gn_6363.clone() }) }) }) }), f64::NAN);
                }
                x_6370 = x_6370 + 1;
            }
            y_3_9040 = y_3_9040 + 1;
        }
        self.f_bar_835_1((90 - 1), 52, 2, 9, &self.f_tone_881(&Arr::<f64>::of(vec![148.0, 118.0, 138.0]), 0.05), f64::NAN);
        self.f_q_834_0(90, 55, &wo_6368, f64::NAN);
        if (self.g_S_5845.r().d[9].get() > 0.4) {
            self.f_bar_835_1((90 - 1), 51, 4, 1, &self.g_snow_5864.get(), f64::NAN);
        }
        if ((s_6361.p_.get() == 1.0) && (s_6361.t_.get() > 0.22)) {
            i_3_9043 = 0;;
            'l4: while (i_3_9043 < 6) {
                y_4_9041 = i64f(m::round((myp_6378 + (i_3_9043 as f64))));;
                if ((y_4_9041 < 60) && (m::sin((((i_3_9043 as f64) * 1.7) - (self.g_t_5850.get() * 14.0))) > (-0.8))) {
                    self.f_bar_835_7((mxp_6377 + ((if (i_3_9043 > 2) { 1 } else { 0 }) as f64)), y_4_9041, 2, 1, &self.g_foam_5863.get(), f64::NAN);
                }
                i_3_9043 = i_3_9043 + 1;
            }
        }
        if ((s_6361.p_.get() == 1.0) && (s_6361.t_.get() > 0.35)) {
            i_4_9044 = 0;;
            'l5: while (i_4_9044 < 5) {
                u_3_9035 = self.f_mod_833(((self.g_t_5850.get() * 2.0) + ((i_4_9044 as f64) * 0.31)), 1.0);;
                self.f_q_834_4((98.0 + (((i_4_9044 - 2) as f64) * (1.0 + (1.6 * u_3_9035)))), (58.0 - ((9.0 * u_3_9035) * (1.0 - u_3_9035))), &self.g_foam_5863.get(), f64::NAN);
                i_4_9044 = i_4_9044 + 1;
            }
        }
        if (s_6361.k_.get() < 0.5) {
            u_4_9036 = (s_6361.k_.get() * 14.0);;
            i_5_9045 = 0;;
            'l6: while (i_5_9045 < 3) {
                self.f_q_834_4((81.0 - (u_4_9036 * vg(&([0.9, 0.5, 0.1]), i_5_9045))), (58.0 - (u_4_9036 * vg(&([0.3, 0.8, 1.0]), i_5_9045))), &self.g_foam_5863.get(), (1.0 - (s_6361.k_.get() * 1.6)));
                i_5_9045 = i_5_9045 + 1;
            }
        }
    }

    fn f_glo_838_1(&self, cx_5970: f64, cy_5971: f64, r_5972: f64, c_5973: [f64; 3], a_5974: f64) {
        let mut g_5975: Ta<f32> = <Ta<f32>>::u();
        let mut n_5976: f64 = f64::NAN;
        let mut x_5977: f64 = f64::NAN;
        let mut y_5978: f64 = f64::NAN;
        let mut d_5979: f64 = f64::NAN;
        let mut i_5980: f64 = f64::NAN;
        let mut cx_2_8822: i64 = 0;
        let mut cy_2_8823: i64 = 0;
        let mut y_3_8825: f64 = f64::NAN;
        let mut x_3_8827: f64 = f64::NAN;
        let mut d_3_8829: f64 = f64::NAN;
        cx_2_8822 = i64f(m::round(cx_5970));;
        cy_2_8823 = i64f(m::round(cy_5971));;
        g_5975 = self.g_GM_5782.get(r_5972);
        n_5976 = ((2.0 * r_5972) + 1.0);
        if (a_5974 <= 0.01) {
            return;
        }
        if !g_5975.clone().some() {
            g_5975 = { let t0 = r_5972; let t1 = Ta::<f32>::new((n_5976 * n_5976)); self.g_GM_5782.set(t0, t1.clone()); t1 };;
            y_5978 = (-r_5972);;
            'l1: while (y_5978 <= r_5972) {
                x_5977 = (-r_5972);;
                'l2: while (x_5977 <= r_5972) {
                    d_5979 = m::max(0.0, (1.0 - (m::sqrt(((x_5977 * x_5977) + (y_5978 * y_5978))) / r_5972)));;
                    g_5975.setf(((((y_5978 + r_5972) * n_5976) + x_5977) + r_5972), ((d_5979 * d_5979) * (1.6 - (0.6 * d_5979))));;
                    x_5977 = x_5977 + 1.0;
                }
                y_5978 = y_5978 + 1.0;
            }
        }
        y_3_8825 = m::max(0.0, ((cy_2_8823 as f64) - r_5972));;
        'l3: while (y_3_8825 <= m::min(((64 - 1) as f64), ((cy_2_8823 as f64) + r_5972))) {
            x_3_8827 = m::max(0.0, ((cx_2_8822 as f64) - r_5972));;
            'l4: while (x_3_8827 <= m::min(((128 - 1) as f64), ((cx_2_8822 as f64) + r_5972))) {
                'c4: {
                    d_3_8829 = (g_5975.getf(((((((y_3_8825 - (cy_2_8823 as f64)) + r_5972) * n_5976) + x_3_8827) - (cx_2_8822 as f64)) + r_5972)) * a_5974);;
                    if !tr(d_3_8829) {
                        break 'c4;
                    }
                    i_5980 = (((y_3_8825 * 128.0) + x_3_8827) * 3.0);;
                    { let t2 = self.g_F_5771.get(); let t3 = i_5980; let t4 = t2.getif(t3); let t5 = ((t4 as f64) + ((c_5973[0] * d_3_8829) * (1.0 - ((self.g_F_5771.r().getif(i_5980) as f64) / 255.0)))); t2.setf(t3, t5);  };
                    { let t6 = self.g_F_5771.get(); let t7 = (i_5980 + 1.0); let t8 = t6.getif(t7); let t9 = ((t8 as f64) + ((c_5973[1] * d_3_8829) * (1.0 - ((self.g_F_5771.r().getif((i_5980 + 1.0)) as f64) / 255.0)))); t6.setf(t7, t9);  };
                    { let t10 = self.g_F_5771.get(); let t11 = (i_5980 + 2.0); let t12 = t10.getif(t11); let t13 = ((t12 as f64) + ((c_5973[2] * d_3_8829) * (1.0 - ((self.g_F_5771.r().getif((i_5980 + 2.0)) as f64) / 255.0)))); t10.setf(t11, t13);  };
                }
                x_3_8827 = x_3_8827 + 1.0;
            }
            y_3_8825 = y_3_8825 + 1.0;
        }
    }

    fn f_dy_908_0(&self, x_6414: f64) -> i64 {
        return (if (x_6414 >= 101.0) { 0 } else { i64f(m::round((self.g_S_5845.r().d[32].get() * m::pow(((101.0 - x_6414) / 101.0), 1.25)))) });
    }

    fn f_lerp_829_1(&self, a_5928: i64, b_5929: i64, t_5930: f64) -> f64 {
        return ((a_5928 as f64) + (((b_5929 - a_5928) as f64) * t_5930));
    }

    fn f_ln_836(&self, x0_5954: f64, y0_5955: f64, x1_5956: f64, y1_5957: f64, c_5958: &Arr<f64>, a_5959: f64) {
        let mut n_5960: i64 = 0;
        let mut i_5961: i64 = 0;
        let mut x0_2_8816: i64 = 0;
        let mut y0_2_8817: i64 = 0;
        let mut x1_2_8818: i64 = 0;
        let mut y1_2_8819: i64 = 0;
        x0_2_8816 = i64f(m::round(x0_5954));;
        y0_2_8817 = i64f(m::round(y0_5955));;
        x1_2_8818 = i64f(m::round(x1_5956));;
        y1_2_8819 = i64f(m::round(y1_5957));;
        n_5960 = ((x1_2_8818 - x0_2_8816).abs()).max((y1_2_8819 - y0_2_8817).abs());
        i_5961 = 0;;
        'l1: while (i_5961 <= n_5960) {
            self.f_q_834_0(i64f(m::round(self.f_lerp_829_1(x0_2_8816, x1_2_8818, (if (n_5960 != 0) { ((i_5961 as f64) / (n_5960 as f64)) } else { 0.0 })))), i64f(m::round(self.f_lerp_829_1(y0_2_8817, y1_2_8819, (if (n_5960 != 0) { ((i_5961 as f64) / (n_5960 as f64)) } else { 0.0 })))), &c_5958, a_5959);
            i_5961 = i_5961 + 1;
        }
    }

    fn f_twigs_911(&self) {
        let mut i_6459: i64 = 0;
        let mut q1_6460: Arr<f64> = <Arr<f64>>::u();
        let mut x0_6461: f64 = f64::NAN;
        let mut y0_6462: f64 = f64::NAN;
        let mut x1_6463: f64 = f64::NAN;
        let mut y1_6464: f64 = f64::NAN;
        let mut D_6465: i64 = 0;
        let mut lean_6466: f64 = f64::NAN;
        let mut sw_6467: f64 = f64::NAN;
        let mut c1_6468: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6469: Arr<f64> = <Arr<f64>>::u();
        let mut len_6470: f64 = f64::NAN;
        let mut up_6471: f64 = f64::NAN;
        let mut c3_6472: Arr<f64> = <Arr<f64>>::u();
        let mut mx1_6473: f64 = f64::NAN;
        let mut my_6474: f64 = f64::NAN;
        lean_6466 = self.f_by_879(&Arr::<f64>::of(vec![0.0, (-0.3), -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -5.0]));
        sw_6467 = (m::sin((self.g_S_5845.r().d[31].get() - 0.7)) * (0.5 + (self.g_S_5845.r().d[33].get() * 0.75)));
        c1_6468 = self.g_P_5846.r().d[16].get();
        c2_6469 = self.g_P_5846.r().d[2].get();
        c3_6472 = self.f_mx_832(&self.g_P_5846.r().d[16].get(), &self.g_P_5846.r().d[19].get(), 0.5);
        self.g_S_5845.r().tw_.r().set_len(0.0);
        i_6459 = 0;;
        'l1: while (i_6459 < self.g_TW_5822.len()) {
            q1_6460 = self.g_TW_5822.get(i_6459);;
            D_6465 = (if ((q1_6460.get(0) < 101.0) && (q1_6460.get(1) < 38.0)) { self.f_dy_908_0(q1_6460.get(0)) } else { 0 });;
            len_6470 = (m::abs((q1_6460.get(3) - q1_6460.get(1))) / 13.0);;
            up_6471 = (if (q1_6460.get(3) < q1_6460.get(1)) { 1.0 } else { 0.6 });;
            x0_6461 = q1_6460.get(0);;
            y0_6462 = (q1_6460.get(1) + (D_6465 as f64));;
            x1_6463 = (q1_6460.get(2) + ((((sw_6467 + lean_6466) + ((0.4 * m::sin(((self.g_S_5845.r().d[31].get() * 2.0) + (i_6459 as f64)))) * m::min(1.0, (self.g_S_5845.r().d[33].get() * 0.4)))) * len_6470) * up_6471));;
            y1_6464 = ((q1_6460.get(3) + (D_6465 as f64)) + ((if ((self.g_S_5845.r().d[9].get() > 0.3) && (q1_6460.get(3) < q1_6460.get(1))) { 1 } else { 0 }) as f64));;
            mx1_6473 = ((((x0_6461 + x1_6463) / 2.0) + (q1_6460.get(4) * 1.2)) - (((sw_6467 + lean_6466) * 0.14) * len_6470));
            my_6474 = ((y0_6462 + y1_6464) / 2.0);
            self.f_ln_836(x0_6461, y0_6462, mx1_6473, my_6474, &c2_6469, f64::NAN);
            self.f_ln_836((x0_6461 + 1.0), y0_6462, (mx1_6473 + 1.0), my_6474, &c1_6468, f64::NAN);
            self.f_ln_836(mx1_6473, my_6474, x1_6463, y1_6464, &(if (q1_6460.get(3) < q1_6460.get(1)) { c1_6468.clone() } else { c2_6469.clone() }), f64::NAN);
            if ((self.g_S_5845.r().d[9].get() > 0.3) && (m::abs((x1_6463 - x0_6461)) > 4.0)) {
                self.f_q_834_4(mx1_6473, (my_6474 - 1.0), &self.g_snow_5864.get(), f64::NAN);
                self.f_q_834_4((mx1_6473 + 1.0), (my_6474 - 1.0), &self.g_snow_5864.get(), f64::NAN);
            }
            let _ = self.g_S_5845.r().tw_.r().push([x0_6461, y0_6462, mx1_6473, my_6474, x1_6463, y1_6464]);
            i_6459 = i_6459 + 1;
        }
    }

    fn f_bough_909(&self) {
        let l_g_BKX_5825 = self.g_BKX_5825.sl();
        let l_g_BKY_5826 = self.g_BKY_5826.sl();
        let l_g_BKK_5827 = self.g_BKK_5827.sl();
        let mut i_6415: i64 = 0;
        let mut v_6416: f64 = f64::NAN;
        let mut k_6417: i64 = 0;
        let mut c_6418: Arr<f64> = <Arr<f64>>::u();
        let mut x_6419: i64 = 0;
        let mut y_6420: i64 = 0;
        let mut bl_6421: Arr<f64> = <Arr<f64>>::u();
        let mut bm_6422: Arr<f64> = <Arr<f64>>::u();
        let mut bd_6423: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6424: f64 = f64::NAN;
        let mut bo_6425: f64 = f64::NAN;
        let mut md_6426: Arr<f64> = <Arr<f64>>::u();
        let mut lm_6427: Arr<f64> = <Arr<f64>>::u();
        let mut li_6428: Arr<f64> = <Arr<f64>>::u();
        let mut hot_6429: Arr<f64> = <Arr<f64>>::u();
        let mut sv_6430: f64 = f64::NAN;
        let mut dl_6431: f64 = f64::NAN;
        let mut gl_6432: Arr<f64> = <Arr<f64>>::u();
        let mut fa_6433: f64 = f64::NAN;
        let mut n_6434: i64 = 0;
        let mut s1_6435: f64 = f64::NAN;
        let mut s2_6436: f64 = f64::NAN;
        let mut bx_6437: f64 = f64::NAN;
        let mut by0_6438: f64 = f64::NAN;
        let mut kd_6439: f64 = f64::NAN;
        let mut li2_6440: Arr<f64> = <Arr<f64>>::u();
        let mut fl2_6441: Arr<f64> = <Arr<f64>>::u();
        let mut tw_6442: f64 = f64::NAN;
        let mut o_6443: i64 = 0;
        let mut a_6444: f64 = f64::NAN;
        let mut h_6445: Arr<f64> = <Arr<f64>>::u();
        let mut nx_6446: f64 = f64::NAN;
        let mut ny_6447: f64 = f64::NAN;
        let mut G_6448: Ta<f32> = <Ta<f32>>::u();
        bl_6421 = self.g_P_5846.r().d[19].get();
        bm_6422 = self.g_P_5846.r().d[16].get();
        bd_6423 = self.g_P_5846.r().d[2].get();
        wt_6424 = self.g_S_5845.r().d[12].get();
        bo_6425 = self.g_S_5845.r().d[32].get();
        md_6426 = self.f_mx_832(&bm_6422, &bd_6423, 0.55);
        lm_6427 = self.f_mx_832(&bl_6421, &bm_6422, 0.45);
        li_6428 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![164.0, 204.0, 148.0]), &self.g_P_5846.r().d[19].get(), 0.35), &self.g_P_5846.r().d[13].get(), 0.25);
        hot_6429 = self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 248.0, 220.0]), 0.15);
        sv_6430 = m::max(self.g_sunV_5858.get(), 0.0);
        dl_6431 = (1.0 - (0.75 * self.f_by_879(&Arr::<f64>::of(vec![0.0, 0.1, 0.0, 0.5, 0.6, 0.6, 0.8, 0.0, 0.7, 0.2, 0.1, 0.7]))));
        gl_6432 = self.f_mx_832(&bl_6421, &self.g_foam_5863.get(), 0.6);
        fa_6433 = self.g_S_5845.r().d[30].get();
        if (wt_6424 > 0.0) {
            bm_6422 = self.f_mx_832(&bm_6422, &bd_6423, (0.3 * wt_6424));;
            md_6426 = self.f_mx_832(&md_6426, &bd_6423, (0.35 * wt_6424));;
        }
        s1_6435 = ((self.g_wu_5855.get() * sv_6430) * 1.15);
        s2_6436 = (self.g_wn_5856.get() * m::max(self.g_moonV_5859.get(), 0.25));
        bx_6437 = (((-0.42) * self.g_wd_5854.get()) - (0.1 * self.g_wu_5855.get()));
        by0_6438 = (((-0.86) * self.g_wd_5854.get()) - ((0.5 * self.g_wu_5855.get()) * (1.0 - sv_6430)));
        kd_6439 = (0.62 + (0.38 * dl_6431));
        li2_6440 = self.f_mx_832(&li_6428, &bm_6422, 0.4);
        fl2_6441 = Arr::<f64>::of(vec![255.0, 240.0, 214.0]);
        tw_6442 = (self.g_t_5850.get() * (if (self.g_r_5849.r().get(6) > 0.3) { 5.0 } else { 1.6 }));
        G_6448 = self.g_BKF_5828.clone();
        i_6415 = 0;; o_6443 = 0;;
        'l1: while (i_6415 < 2234) {
            'c1: {
                x_6419 = l_g_BKX_5825.geti(i_6415);;
                y_6420 = (l_g_BKY_5826.geti(i_6415) + i64f(m::round((G_6448.get((o_6443 + 3)) * bo_6425))));;
                if ((y_6420 < 0) || (y_6420 >= 64)) {
                    break 'c1;
                }
                nx_6446 = G_6448.get(o_6443);;
                ny_6447 = G_6448.get((o_6443 + 1));;
                k_6417 = l_g_BKK_5827.geti(i_6415);;
                v_6416 = (((((nx_6446 * ((bx_6437 + (G_6448.get((o_6443 + 4)) * s1_6435)) + (G_6448.get((o_6443 + 6)) * s2_6436))) + (ny_6447 * ((by0_6438 + (G_6448.get((o_6443 + 5)) * s1_6435)) + (G_6448.get((o_6443 + 7)) * s2_6436)))) * kd_6439) + G_6448.get((o_6443 + 2))) + 0.06);;
                c_6418 = (if (k_6417 == 1) { bd_6423.clone() } else { (if (v_6416 > 0.5) { bl_6421.clone() } else { (if (v_6416 > 0.27) { lm_6427.clone() } else { (if (v_6416 > (-0.12)) { bm_6422.clone() } else { (if (v_6416 > (-0.42)) { md_6426.clone() } else { bd_6423.clone() }) }) }) }) });;
                if ((k_6417 == 2) && (v_6416 > (-0.3))) {
                    c_6418 = (if (v_6416 > 0.3) { li_6428.clone() } else { li2_6440.clone() });;
                }
                a_6444 = 0.0;;
                h_6445 = hot_6429.clone();;
                if ((sv_6430 > 0.1) && (v_6416 > 0.76)) {
                    a_6444 = m::min(0.8, (sv_6430 * G_6448.get((o_6443 + 8))));;
                }
                if (((fa_6433 > 0.03) && (nx_6446 < (-0.3))) && (k_6417 != 1)) {
                    h_6445 = fl2_6441.clone();;
                    a_6444 = m::max(a_6444, (fa_6433 * 0.72));;
                }
                if ((((wt_6424 > 0.2) && (ny_6447 < (-0.15))) && (ny_6447 > (-0.62))) && (m::sin(((((x_6419 as f64) * 0.55) + ((l_g_BKY_5826.geti(i_6415) as f64) * 0.4)) + tw_6442)) > 0.72)) {
                    h_6445 = gl_6432.clone();;
                    a_6444 = (0.75 * wt_6424);;
                }
                n_6434 = (((y_6420 * 128) + x_6419) * 3);;
                self.g_F_5771.r().set(n_6434, (c_6418.get(0) + ((h_6445.get(0) - c_6418.get(0)) * a_6444)));;
                self.g_F_5771.r().set((n_6434 + 1), (c_6418.get(1) + ((h_6445.get(1) - c_6418.get(1)) * a_6444)));;
                self.g_F_5771.r().set((n_6434 + 2), (c_6418.get(2) + ((h_6445.get(2) - c_6418.get(2)) * a_6444)));;
            }
            i_6415 = i_6415 + 1; o_6443 = (o_6443 + 9);;
        }
    }

    fn f_dy_908_1(&self, x_6414: i64) -> i64 {
        return (if (x_6414 >= 101) { 0 } else { i64f(m::round((self.g_S_5845.r().d[32].get() * m::pow((((101 - x_6414) as f64) / 101.0), 1.25)))) });
    }

    fn f_cap_910(&self) {
        let mut x_6449: i64 = 0;
        let mut y_6450: f64 = f64::NAN;
        let mut h_6451: f64 = f64::NAN;
        let mut a_6452: f64 = f64::NAN;
        let mut i_6453: i64 = 0;
        let mut c2_6454: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6455: Arr<f64> = <Arr<f64>>::u();
        let mut sl2_6456: Arr<f64> = <Arr<f64>>::u();
        let mut tp_6457: f64 = f64::NAN;
        let mut X_6458: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9085: i64 = 0;
        let mut h_2_9088: i64 = 0;
        let mut h_4_9090: f64 = f64::NAN;
        let mut h_5_9091: i64 = 0;
        let mut X_3_9094: i64 = 0;
        a_6452 = self.g_S_5845.r().d[9].get();
        c2_6454 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[6].get(), 0.28);
        sl_6455 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.25);
        sl2_6456 = self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[16].get(), 0.42);
        x_6449 = 0;;
        'l1: while (x_6449 < 128) {
            'c1: {
                tp_6457 = (if (x_6449 > 112) { self.g_RTOP_5812.get(x_6449) } else { self.g_TOP_5810.get(x_6449) });;
                if ((tp_6457 > 60.0) || ((x_6449 > 98) && (x_6449 < 108))) {
                    break 'c1;
                }
                y_6450 = (tp_6457 + ((if (x_6449 > 112) { 0 } else { self.f_dy_908_1(x_6449) }) as f64));;
                if (a_6452 > 0.05) {
                    h_6451 = ((a_6452 * (2.5 + (1.7 * self.g_CAPA_5806.get(x_6449)))) - 0.4);;
                    if ((self.g_S_5845.r().sl_.r().get(3) < 9.0) && (m::abs(((x_6449 as f64) - self.g_S_5845.r().sl_.r().get(0))) < 6.0)) {
                        h_6451 = (h_6451 * self.f_sm_830_3(self.g_S_5845.r().sl_.r().get(3), 3.4, 8.4));;
                    }
                    h_2_9088 = i64f(m::round(h_6451));;
                    if (h_2_9088 > 0) {
                        self.f_bar_835_4(x_6449, ((y_6450 - (h_2_9088 as f64)) + 1.0), 1, h_2_9088, &self.g_snow_5864.get(), f64::NAN);
                        self.f_q_834_2(x_6449, (y_6450 + 1.0), &c2_6454, f64::NAN);
                    }
                }
                if (self.g_S_5845.r().d[10].get() > 0.08) {
                    h_4_9090 = self.g_CAPB_5807.get(x_6449);;
                    if (h_4_9090 < (self.g_S_5845.r().d[10].get() * 0.62)) {
                        self.f_bar_835_4(x_6449, (y_6450 - ((if (h_4_9090 < (self.g_S_5845.r().d[10].get() * 0.4)) { 1 } else { 0 }) as f64)), 1, (if (h_4_9090 < (self.g_S_5845.r().d[10].get() * 0.4)) { 2 } else { 1 }), &(if (h_4_9090 < (self.g_S_5845.r().d[10].get() * 0.32)) { sl_6455.clone() } else { sl2_6456.clone() }), f64::NAN);
                        self.f_q_834_2(x_6449, (y_6450 + 1.0), &sl2_6456, f64::NAN);
                    }
                }
                if ((self.g_S_5845.r().d[11].get() > 0.05) && (self.f_hs_831_0(((x_6449 as f64) * 2.7)) < (self.g_S_5845.r().d[11].get() * 0.55))) {
                    self.f_q_834_2(x_6449, (y_6450 - 1.0), &self.g_snow_5864.get(), f64::NAN);
                    if (self.f_hs_831_0(((x_6449 as f64) * 5.1)) < 0.4) {
                        self.f_q_834_2(x_6449, (y_6450 - 2.0), &self.g_snow_5864.get(), f64::NAN);
                    }
                }
            }
            x_6449 = x_6449 + 1;
        }
        if (a_6452 > 0.05) {
            i_6453 = 0;;
            'l2: while (i_6453 < self.g_BK_5809.len()) {
                'c2: {
                    X_6458 = self.g_BK_5809.get(i_6453);;
                    if (((X_6458.get(6) == 1.0) || (X_6458.get(3) > (-0.5))) || (X_6458.get(8) > (a_6452 * 0.95))) {
                        break 'c2;
                    }
                    self.f_q_834_4(X_6458.get(0), X_6458.get(1), &self.g_snow_5864.get(), f64::NAN);
                }
                i_6453 = i_6453 + 1;
            }
        }
        if (self.g_S_5845.r().d[10].get() > 0.1) {
            x_2_9085 = 5;;
            'l3: while (x_2_9085 < 98) {
                'c3: {
                    X_3_9094 = (x_2_9085 + i64f(m::floor((self.f_hs_831_1(x_2_9085) * 3.0))));;
                    if (self.g_BOT_5811.get(X_3_9094) < 0.0) {
                        break 'c3;
                    }
                    h_5_9091 = (1 + i64f(m::floor(((self.f_hs_831_1((x_2_9085 * 3)) * 4.4) * self.g_S_5845.r().d[10].get()))));;
                    self.f_bar_835_4(X_3_9094, ((self.g_BOT_5811.get(X_3_9094) + 1.0) + (self.f_dy_908_1(X_3_9094) as f64)), 1, h_5_9091, &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[3].get(), 0.2), f64::NAN);
                    if (h_5_9091 > 3) {
                        self.f_bar_835_4((X_3_9094 + 1), ((self.g_BOT_5811.get(X_3_9094) + 1.0) + (self.f_dy_908_1(X_3_9094) as f64)), 1, 2, &self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[3].get(), 0.35), f64::NAN);
                    }
                }
                x_2_9085 = (x_2_9085 + 5);;
            }
        }
    }

    fn f_flowers_912(&self) {
        let mut i_6475: i64 = 0;
        let mut f_6476: Arr<f64> = <Arr<f64>>::u();
        let mut o_6477: f64 = f64::NAN;
        let mut x_6478: f64 = f64::NAN;
        let mut y_6479: f64 = f64::NAN;
        let mut z_6480: f64 = f64::NAN;
        let mut s_6481: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut k_6482: i64 = 0;
        let mut a_6484: f64 = f64::NAN;
        let mut d_6485: f64 = f64::NAN;
        let mut L_6486: [f64; 6] = <[f64; 6]>::u();
        let mut tg_6487: f64 = f64::NAN;
        let mut hc_6488: Arr<f64> = <Arr<f64>>::u();
        let mut yc_6489: Arr<f64> = <Arr<f64>>::u();
        let mut ca_6490: Arr<f64> = <Arr<f64>>::u();
        let mut cs_6491: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut hot_6492: Arr<f64> = <Arr<f64>>::u();
        let mut droop_6493: bool = false;
        let mut base_6494: f64 = f64::NAN;
        let mut x_2_9106: i64 = 0;
        let mut y_2_9108: i64 = 0;
        let mut a_3_9113: i64 = 0;
        let mut d_3_9118: f64 = f64::NAN;
        let mut d_4_9119: f64 = f64::NAN;
        hc_6488 = self.f_tone_881(&Arr::<f64>::of(vec![214.0, 56.0, 100.0]), 0.25);
        yc_6489 = self.f_tone_881(&Arr::<f64>::of(vec![255.0, 212.0, 96.0]), 0.3);
        ca_6490 = self.f_tone_881(&Arr::<f64>::of(vec![176.0, 52.0, 88.0]), 0.2);
        cs_6491 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), hc_6488.clone(), yc_6489.clone()]);
        hot_6492 = self.f_mx_832(&self.g_low_5865.get(), &Arr::<f64>::of(vec![255.0, 250.0, 230.0]), 0.3);
        droop_6493 = ((self.g_S_5845.r().d[12].get() > 0.4) || (self.g_S_5845.r().d[10].get() > 0.5));
        base_6494 = self.f_by_879(&Arr::<f64>::of(vec![3.35, 3.1, 2.5, 2.35, 2.9, 2.3, 1.7, 2.0, 2.0, 3.05, 3.3, 1.35]));
        self.g_S_5845.r().op_.r().set_len(0.0);
        i_6475 = 0;;
        'l1: while (i_6475 < self.g_FL_5823.len()) {
            f_6476 = self.g_FL_5823.get(i_6475);;
            if (f_6476.get(0) < 0.0) {
                x_6478 = f_6476.get(1);;
                y_6479 = (f_6476.get(2) + ((if (x_6478 < 101.0) { self.f_dy_908_0(x_6478) } else { 0 }) as f64));;
                z_6480 = f_6476.get(3);;
            } else {
                L_6486 = self.g_S_5845.r().tw_.r().getf(f_6476.get(0));;
                a_6484 = f_6476.get(1);;
                if (a_6484 < 0.5) {
                    x_6478 = self.f_lerp_829_0(L_6486[0], L_6486[2], (a_6484 * 2.0));;
                    y_6479 = self.f_lerp_829_0(L_6486[1], L_6486[3], (a_6484 * 2.0));;
                } else {
                    x_6478 = self.f_lerp_829_0(L_6486[2], L_6486[4], ((a_6484 * 2.0) - 1.0));;
                    y_6479 = self.f_lerp_829_0(L_6486[3], L_6486[5], ((a_6484 * 2.0) - 1.0));;
                }
                z_6480 = f_6476.get(2);;
            }
            tg_6487 = self.f_clamp_828_1((base_6494 + ((self.f_hs_831_0(((i_6475 as f64) * 3.3)) - 0.5) * 1.9)), 0.2, 3.4);;
            if (z_6480 == 9.0) {
                tg_6487 = m::min(tg_6487, 1.4);;
            }
            if (z_6480 > 19.0) {
                tg_6487 = m::max(tg_6487, (if (base_6494 > 2.8) { 2.4 } else { 0.9 }));;
            }
            if tr(self.g_S_5845.r().d[35].get()) {
                self.g_S_5845.r().fo_.r().set(i_6475, tg_6487);;
            }
            { let t0 = (self.g_S_5845.r().fo_.get()); let t1 = i_6475; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_828_1((tg_6487 - self.g_S_5845.r().fo_.r().get(i_6475)), (((-((0.12 + (0.2 * self.f_hs_831_1(i_6475))))) * self.g_dt_5851.get()) * ((if (self.g_S_5845.r().d[2].get() > 3.0) { 1 } else { 0 }) as f64)), (((0.12 + (0.2 * self.f_hs_831_1((i_6475 * 7)))) * self.g_dt_5851.get()) * ((if (self.g_S_5845.r().d[2].get() > 2.0) { 1 } else { 0 }) as f64)))); t0.set(t1, t3);  };
            o_6477 = self.g_S_5845.r().fo_.r().get(i_6475);;
            x_2_9106 = i64f(m::round(x_6478));;
            y_2_9108 = i64f(m::round(y_6479));;
            s_6481 = (if (o_6477 < 0.6) { self.g_BAR_5820.clone() } else { (if (o_6477 < 1.5) { self.g_BUD_5819.clone() } else { (if (o_6477 < 2.25) { (if droop_6493 { self.g_CUD_5818.clone() } else { self.g_CUP_5817.clone() }) } else { self.g_FLW_5816.getf((if (z_6480 == 9.0) { 5.0 } else { z_6480 })) }) }) });;
            if (z_6480 > 19.0) {
                s_6481 = self.g_BIG_5830.getf((if (o_6477 < 0.8) { 3.0 } else { (if (o_6477 < 1.6) { 2.0 } else { (z_6480 - 20.0) }) }));;
            }
            cs_6491.set(0, self.g_P_5846.r().d[11].get());;
            cs_6491.set(1, self.g_P_5846.r().d[12].get());;
            if (self.g_sunV_5858.get() > 0.05) {
                d_6485 = (1.0 - ((((x_2_9106 - 54).abs() + (y_2_9108 - 31).abs()) as f64) / 62.0));;
                if (d_6485 > 0.0) {
                    {  let t4 = self.f_mx_832(&self.g_P_5846.r().d[11].get(), &hot_6492, ((0.75 * d_6485) * self.g_sunV_5858.get())); cs_6491.set(0, t4); };
                    {  let t5 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_low_5865.get(), ((0.5 * d_6485) * self.g_sunV_5858.get())); cs_6491.set(1, t5); };
                }
            }
            if (self.g_moonV_5859.get() > 0.05) {
                d_3_9118 = (1.0 - ((((x_2_9106 - 67).abs() + (y_2_9108 - 7).abs()) as f64) / 52.0));;
                if (d_3_9118 < 0.0) {
                    d_3_9118 = 0.0;;
                }
                {  let t6 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[11].get(), ((0.35 * d_3_9118) * self.g_moonV_5859.get())); cs_6491.set(1, t6); };
                {  let t7 = self.f_mx_832(&self.g_P_5846.r().d[11].get(), &self.f_mx_832(&self.g_P_5846.r().d[7].get(), &self.g_P_5846.r().d[11].get(), 0.55), ((0.55 * (1.0 - d_3_9118)) * self.g_moonV_5859.get())); cs_6491.set(0, t7); };
            }
            if (self.g_S_5845.r().d[30].get() > 0.03) {
                {  let t8 = self.f_mx_832(&cs_6491.get(0), &Arr::<f64>::of(vec![255.0, 252.0, 236.0]), (self.g_S_5845.r().d[30].get() * 0.6)); cs_6491.set(0, t8); };
            }
            if ((s_6481.clone().same(&self.g_BAR_5820.clone())) || (s_6481.clone().same(&self.g_BUD_5819.clone()))) {
                cs_6491.set(2, ca_6490.clone());;
            } else {
                cs_6491.set(2, hc_6488.clone());;
            }
            if (s_6481.clone().same(&self.g_BUD_5819.clone())) {
                {  let t9 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &ca_6490, 0.4); cs_6491.set(1, t9); };
            }
            k_6482 = 0;;
            'l2: while (k_6482 < s_6481.len()) {
                self.f_q_834_4(((x_2_9106 as f64) + s_6481.at(k_6482)[0]), ((y_2_9108 as f64) + s_6481.at(k_6482)[1]), &cs_6491.getf(s_6481.at(k_6482)[2]), f64::NAN);
                k_6482 = k_6482 + 1;
            }
            if (!(s_6481.clone().same(&self.g_BAR_5820.clone())) && !(s_6481.clone().same(&self.g_BUD_5819.clone()))) {
                let _ = self.g_S_5845.r().op_.r().push([(x_2_9106 as f64), (y_2_9108 as f64)]);
                if ((self.g_S_5845.r().d[9].get() > 0.45) && (self.f_hs_831_1((i_6475 * 9)) < self.g_S_5845.r().d[9].get())) {
                    a_3_9113 = (if (z_6480 > 19.0) { 6 } else { (if (s_6481.clone().same(&self.g_CUP_5817.clone())) { 2 } else { (if (((z_6480 == 0.0) || (z_6480 == 7.0)) || (z_6480 == 1.0)) { 4 } else { 3 }) }) });;
                    self.f_bar_835_1((x_2_9106 - 2), (y_2_9108 - a_3_9113), 4, 1, &self.g_snow_5864.get(), f64::NAN);
                    self.f_bar_835_1((x_2_9106 - 1), ((y_2_9108 - a_3_9113) - 1), 3, 1, &self.g_snow_5864.get(), f64::NAN);
                }
            }
            if (((self.g_S_5845.r().d[12].get() > 0.5) && ((i_6475 % 3) == 0)) && !(s_6481.clone().same(&self.g_BAR_5820.clone()))) {
                d_4_9119 = (((self.g_t_5850.get() * (0.45 + (0.2 * self.f_hs_831_1(i_6475)))) + self.f_hs_831_1((i_6475 * 5))) % 1.0);;
                if (d_4_9119 < 0.55) {
                    self.f_bar_835_1(x_2_9106, (y_2_9108 + 3), 1, (if (d_4_9119 > 0.3) { 2 } else { 1 }), &self.g_foam_5863.get(), 0.95);
                } else {
                    self.f_q_834_2(x_2_9106, (((y_2_9108 + 4) as f64) + (((d_4_9119 - 0.55) * (d_4_9119 - 0.55)) * 150.0)), &self.g_foam_5863.get(), 0.9);
                }
            }
            i_6475 = i_6475 + 1;
        }
    }

    fn f_spr_914(&self, A_6507: &Arr<Sym>, C0_6508: &R<S30>, x_6509: i64, y_6510: i64, f_6511: i64, L_6512: f64, wd0_6513: f64) {
        let mut i_6514: i64 = 0;
        let mut j_6515: i64 = 0;
        let mut ch_6516: Sym = Sym(0);
        let mut n_6517: i64 = 0;
        let mut m_6518: i64 = 0;
        n_6517 = A_6507.len();
        m_6518 = self.st.len(A_6507.get(0));
        j_6515 = 0;;
        'l1: while (j_6515 < n_6517) {
            i_6514 = 0;;
            'l2: while (i_6514 < m_6518) {
                ch_6516 = self.st.char_at(A_6507.get(j_6515), ((if (f_6511 > 0) { i_6514 } else { ((m_6518 - 1) - i_6514) }) as f64));;
                if (ch_6516 != Sym(48)) {
                    self.f_q_834_0((x_6509 + i_6514), (((y_6510 - n_6517) + 1) + j_6515), &self.f_tone_881(&C0_6508.dg(ch_6516), L_6512), f64::NAN);
                }
                i_6514 = i_6514 + 1;
            }
            j_6515 = j_6515 + 1;
        }
    }

    fn f_bird_915(&self) {
        let mut b_6519: R<S19> = <R<S19>>::u();
        let mut want_6520: Sym = Sym(0);
        let mut kind_6521: Sym = Sym(0);
        let mut home_6522: i64 = 0;
        let mut y_6523: f64 = f64::NAN;
        let mut s_6524: Arr<Sym> = <Arr<Sym>>::u();
        let mut u_6525: f64 = f64::NAN;
        let mut X_6526: f64 = f64::NAN;
        let mut Y_6527: f64 = f64::NAN;
        let mut hop_6528: f64 = f64::NAN;
        let mut i_6529: i64 = 0;
        let mut u_2_9129: i64 = 0;
        let mut u_3_9130: f64 = f64::NAN;
        let mut hop_2_9131: f64 = f64::NAN;
        let mut hop_3_9132: f64 = f64::NAN;
        let mut X_2_9134: i64 = 0;
        let mut Y_2_9135: i64 = 0;
        let mut s_3_9137: Arr<Sym> = <Arr<Sym>>::u();
        b_6519 = self.g_S_5845.r().bird_.get();
        want_6520 = self.g_BIRDS_5840.atf(self.g_T3_5853.get()).getf(self.g_pg_5852.get());
        kind_6521 = (if (want_6520 == Sym(138)) { Sym(138) } else { (if (want_6520 == Sym(47)) { Sym(1) } else { Sym(139) }) });
        home_6522 = (if (kind_6521 == Sym(138)) { 79 } else { (if (want_6520 == Sym(141)) { 61 } else { 65 }) });
        {  let t0 = b_6519.tm_.get(); let t1 = (t0 + self.g_dt_5851.get()); b_6519.tm_.set(t1);  };
        if ((b_6519.k_.get().some() && (b_6519.k_.get() != kind_6521)) && (b_6519.st_.get() != Sym(155))) {
            if (b_6519.st_.get() != Sym(156)) {
                b_6519.st_.set(Sym(156));;
                b_6519.u_.set(0.0);;
                b_6519.x0_.set(b_6519.x_.get());;
            }
        }
        if (((!b_6519.k_.get().some() && kind_6521.some()) && (self.g_S_5845.r().d[2].get() > 4.0)) && (self.g_S_5845.r().d[3].get() > 3.0)) {
            b_6519.k_.set(kind_6521);;
            b_6519.st_.set(Sym(157));;
            b_6519.u_.set(0.0);;
            b_6519.x_.set((home_6522 as f64));;
            b_6519.x0_.set((home_6522 as f64));;
            b_6519.tm_.set(0.0);;
        }
        if !b_6519.k_.get().some() {
            return;
        }
        {  let t2 = b_6519.u_.get(); let t3 = (t2 + (self.g_dt_5851.get() / 1.6)); b_6519.u_.set(t3);  };
        u_6525 = m::min(1.0, b_6519.u_.get());;
        y_6523 = (self.g_TOP_5810.clone().get(self.f_clamp_828_2(i64f(m::round(b_6519.x_.get())), 0, 100)) + (self.f_dy_908_0(b_6519.x_.get()) as f64));;
        if ((b_6519.st_.get() == Sym(157)) || (b_6519.st_.get() == Sym(156))) {
            hop_6528 = (if (b_6519.st_.get() == Sym(157)) { (1.0 - u_6525) } else { u_6525 });;
            X_6526 = (b_6519.x_.get() + (if (b_6519.st_.get() == Sym(157)) { (hop_6528 * 62.0) } else { ((-hop_6528) * 80.0) }));;
            Y_6527 = (y_6523 - (m::sin(((hop_6528 * 3.141592653589793) * 0.55)) * 26.0));;
            if ((b_6519.st_.get() == Sym(157)) && (u_6525 >= 1.0)) {
                b_6519.st_.set(Sym(140));;
                b_6519.tm_.set(0.0);;
            }
            if ((b_6519.st_.get() == Sym(156)) && ((u_6525 >= 1.0) || (X_6526 < -9.0))) {
                b_6519.k_.set(Sym(1));;
                return;
            }
        } else {
            X_6526 = b_6519.x_.get();;
            Y_6527 = y_6523;;
            if ((kind_6521 == Sym(139)) && (want_6520 == Sym(158))) {
                hop_2_9131 = self.f_mod_833(b_6519.tm_.get(), 3.1);;
                if ((hop_2_9131 < 0.32) && (b_6519.tm_.get() > 3.0)) {
                    if !tr(b_6519.hp_.get()) {
                        b_6519.hp_.set(1.0);;
                        b_6519.g_.set(vg(&([67.0, 61.0, 66.0, 59.0, 63.0]), (i64f(m::floor((b_6519.tm_.get() / 3.1))) % 5)));;
                    }
                    {  let t4 = b_6519.x_.get(); let t5 = (t4 + self.f_clamp_828_1((b_6519.g_.get() - b_6519.x_.get()), (-28.0 * self.g_dt_5851.get()), (28.0 * self.g_dt_5851.get()))); b_6519.x_.set(t5);  };
                    X_6526 = b_6519.x_.get();;
                    Y_6527 = ((self.g_TOP_5810.clone().get(self.f_clamp_828_2(i64f(m::round(b_6519.x_.get())), 0, 100)) + (self.f_dy_908_0(b_6519.x_.get()) as f64)) - (m::sin(((hop_2_9131 / 0.32) * 3.141592653589793)) * 3.0));;
                } else {
                    b_6519.hp_.set(0.0);;
                }
            } else {
                if ((m::abs(((home_6522 as f64) - b_6519.x_.get())) > 1.0) && (self.g_S_5845.r().d[2].get() > 2.0)) {
                    hop_3_9132 = self.f_mod_833(b_6519.tm_.get(), 0.8);;
                    if (hop_3_9132 < 0.3) {
                        {  let t6 = b_6519.x_.get(); let t7 = (t6 + self.f_clamp_828_1(((home_6522 as f64) - b_6519.x_.get()), (-20.0 * self.g_dt_5851.get()), (20.0 * self.g_dt_5851.get()))); b_6519.x_.set(t7);  };
                        Y_6527 = (Y_6527 - (m::sin(((hop_3_9132 / 0.3) * 3.141592653589793)) * 2.0));;
                    }
                }
            }
        }
        X_2_9134 = i64f(m::round(X_6526));;
        Y_2_9135 = i64f(m::round(Y_6527));;
        if (b_6519.k_.get() == Sym(138)) {
            if (b_6519.st_.get() != Sym(140)) {
                s_6524 = self.g_OWL_5844.a_.get();;
                self.f_spr_914(&s_6524, &self.g_OWLC_5843, (X_2_9134 - 4), Y_2_9135, 1, 0.3, f64::NAN);
                u_2_9129 = (i64f(m::floor((self.g_t_5850.get() * 5.0))) % 2);;
                i_6529 = 0;
                'l1: while (i_6529 < 5) {
                    self.f_bar_835_4(((X_2_9134 - 6) - i_6529), (((Y_2_9135 - 6) as f64) + (((if (u_2_9129 != 0) { (-i_6529) } else { i_6529 }) as f64) * 0.8)), 2, 2, &self.f_tone_881(&self.g_OWLC_5843.d[0].get(), 0.3), f64::NAN);
                    self.f_bar_835_4(((X_2_9134 + 5) + i_6529), (((Y_2_9135 - 6) as f64) + (((if (u_2_9129 != 0) { (-i_6529) } else { i_6529 }) as f64) * 0.8)), 2, 2, &self.f_tone_881(&self.g_OWLC_5843.d[0].get(), 0.3), f64::NAN);
                    i_6529 = i_6529 + 1;
                }
            } else {
                u_3_9130 = self.f_mod_833(b_6519.tm_.get(), 9.0);;
                self.f_spr_914(&(if (self.f_mod_833(b_6519.tm_.get(), 4.7) < 0.2) { self.g_OWL_5844.b_.get() } else { (if ((u_3_9130 > 5.5) && (u_3_9130 < 7.5)) { self.g_OWL_5844.l_.get() } else { self.g_OWL_5844.a_.get() }) }), &self.g_OWLC_5843, (X_2_9134 - 4), Y_2_9135, 1, 0.3, f64::NAN);
            }
            return;
        }
        s_3_9137 = (if (b_6519.st_.get() != Sym(140)) { (if ((i64f(m::floor((self.g_t_5850.get() * 5.6))) % 2) != 0) { self.g_BIRD_5842.up_.get() } else { self.g_BIRD_5842.dn_.get() }) } else { (if (want_6520 == Sym(158)) { (if ((self.f_mod_833(b_6519.tm_.get(), 3.1) > 1.2) && (self.f_mod_833(b_6519.tm_.get(), 3.1) < 2.2)) { self.g_BIRD_5842.dip_.get() } else { self.g_BIRD_5842.sit_.get() }) } else { (if (want_6520 == Sym(159)) { (if ((self.f_mod_833(self.g_t_5850.get(), 3.0) < 1.5) && (m::sin((self.g_t_5850.get() * 9.0)) > (-0.3))) { self.g_BIRD_5842.sing_.get() } else { self.g_BIRD_5842.sit_.get() }) } else { (if (want_6520 == Sym(141)) { self.g_BIRD_5842.puff_.get() } else { self.g_BIRD_5842.sit_.get() }) }) }) });;
        self.f_spr_914(&s_3_9137, &self.g_BIRDC_5841, (X_2_9134 - 4), Y_2_9135, (if (b_6519.st_.get() == Sym(157)) { 1 } else { (if (b_6519.st_.get() == Sym(156)) { 1 } else { (if (self.f_mod_833(self.g_t_5850.get(), 13.0) > 9.0) { (-1) } else { 1 }) }) }), 0.2, f64::NAN);
    }

    fn f_runoff_916(&self) {
        let mut a_6530: f64 = f64::NAN;
        let mut i_6531: i64 = 0;
        let mut x_6532: f64 = f64::NAN;
        let mut y_6533: f64 = f64::NAN;
        let mut u_6534: f64 = f64::NAN;
        let mut l_6535: f64 = f64::NAN;
        let mut n_6536: f64 = f64::NAN;
        let mut y2_6537: f64 = f64::NAN;
        let mut j_6538: f64 = f64::NAN;
        let mut a_2_9139: f64 = f64::NAN;
        let mut i_3_9141: i64 = 0;
        let mut i_4_9142: i64 = 0;
        let mut i_5_9143: i64 = 0;
        let mut x_3_9145: f64 = f64::NAN;
        let mut x_4_9146: i64 = 0;
        let mut x_5_9147: f64 = f64::NAN;
        let mut u_3_9149: f64 = f64::NAN;
        let mut u_4_9150: f64 = f64::NAN;
        let mut u_5_9151: f64 = f64::NAN;
        let mut u_6_9152: f64 = f64::NAN;
        let mut u_7_9153: f64 = f64::NAN;
        let mut y_3_9155: f64 = f64::NAN;
        let mut y_4_9156: i64 = 0;
        let mut y_5_9157: f64 = f64::NAN;
        let mut y_6_9158: f64 = f64::NAN;
        let mut y2_3_9160: f64 = f64::NAN;
        let mut n_3_9162: i64 = 0;
        let mut l_2_9163: f64 = f64::NAN;
        let mut l_4_9165: f64 = f64::NAN;
        let mut l_5_9166: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_9167: f64 = f64::NAN;
        a_6530 = m::max(m::max(m::max(self.g_r_5849.r().get(5), (self.g_r_5849.r().get(8) * 0.8)), (self.g_r_5849.r().get(11) * 0.6)), (self.g_S_5845.r().d[12].get() * 0.5));
        if (a_6530 > 0.05) {
            i_6531 = 0;;
            'l1: while (i_6531 < self.g_DRP_5910.len()) {
                'c1: {
                    x_6532 = self.g_DRP_5910.get(i_6531);;
                    if (self.f_hs_831_0(((i_6531 as f64) * 3.1)) > (a_6530 * 1.1)) {
                        break 'c1;
                    }
                    u_6534 = (((self.g_t_5850.get() * (0.5 + (0.25 * self.f_hs_831_1(i_6531)))) + self.f_hs_831_1((i_6531 * 7))) % 1.0);;
                    y_6533 = ((self.g_BOT_5811.getf(x_6532) + 1.0) + (self.f_dy_908_0(x_6532) as f64));;
                    y2_6537 = (44.0 + (self.f_hs_831_1((i_6531 * 5)) * 13.0));;
                    if (u_6534 < 0.45) {
                        self.f_bar_835_3(x_6532, y_6533, 1, (if (u_6534 > 0.2) { 2 } else { 1 }), &self.g_foam_5863.get(), f64::NAN);
                    } else {
                        n_6536 = ((u_6534 - 0.45) / 0.55);;
                        l_6535 = (y_6533 + ((n_6536 * n_6536) * 46.0));;
                        if (l_6535 < y2_6537) {
                            self.f_bar_835_3(x_6532, l_6535, 1, 3, &self.g_foam_5863.get(), 0.95);
                        } else {
                            l_2_9163 = ((l_6535 - y2_6537) / 9.0);;
                            if (l_2_9163 < 1.0) {
                                self.f_q_834_4(((x_6532 - 1.0) - (l_2_9163 * 2.0)), ((y2_6537 - 1.0) - l_2_9163), &self.g_foam_5863.get(), (1.0 - l_2_9163));
                                self.f_q_834_4(((x_6532 + 1.0) + (l_2_9163 * 2.0)), ((y2_6537 - 1.0) - l_2_9163), &self.g_foam_5863.get(), (1.0 - l_2_9163));
                            }
                        }
                    }
                }
                i_6531 = i_6531 + 1;
            }
        }
        a_2_9139 = self.g_r_5849.r().get(6);;
        if (a_2_9139 > 0.05) {
            (Arr::<[f64; 3]>::of(vec![[30.0, 3.0, 55.0], [12.0, 2.0, 53.0], [64.0, 2.0, 54.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut s_6539: [f64; 3] = b0_; let mut n_6540: i64 = b1_;         x_3_9145 = s_6539[0];;
        y_3_9155 = ((self.g_BOT_5811.getf(x_3_9145) + 1.0) + (self.f_dy_908_0(x_3_9145) as f64));;
        j_6538 = y_3_9155;;
        'l2: while (j_6538 < s_6539[2]) {
            'c2: {
                u_3_9149 = ((j_6538 - y_3_9155) / (s_6539[2] - y_3_9155));;
                l_4_9165 = (m::sin((((j_6538 * 0.9) - (self.g_t_5850.get() * 13.0)) + ((n_6540 * 2) as f64))) + (0.6 * m::sin(((j_6538 * 0.37) - (self.g_t_5850.get() * 7.0)))));;
                if (l_4_9165 < ((-0.75) + (u_3_9149 * 0.6))) {
                    break 'c2;
                }
                self.f_bar_835_6(((x_3_9145 - (u_3_9149 * 2.0)) + (0.5 * m::sin(((j_6538 * 0.5) - (self.g_t_5850.get() * 6.0))))), j_6538, (if (l_4_9165 > 0.7) { s_6539[1] } else { (s_6539[1] - 1.0) }), 1, &(if (l_4_9165 > 0.2) { self.g_foam_5863.get() } else { self.f_mx_832(&self.g_foam_5863.get(), &self.g_P_5846.r().d[3].get(), 0.45) }), (0.92 * a_2_9139));
            }
            j_6538 = j_6538 + 1.0;
        }
        i_3_9141 = 0;;
        'l3: while (i_3_9141 < 7) {
            u_4_9150 = (((self.g_t_5850.get() * 1.9) + ((i_3_9141 as f64) * 0.37)) % 1.0);;
            j_2_9167 = ((self.f_hs_831_1(((i_3_9141 * 3) + n_6540)) - 0.5) * 2.0);;
            self.f_q_834_4(((x_3_9145 - 2.0) + (j_2_9167 * (2.0 + (6.0 * u_4_9150)))), (s_6539[2] - (((9.0 * u_4_9150) * (1.0 - u_4_9150)) * (1.4 - m::abs(j_2_9167)))), &self.g_foam_5863.get(), a_2_9139);
            i_3_9141 = i_3_9141 + 1;
        }
        self.f_bar_835_3((x_3_9145 - 5.0), s_6539[2], 7, 1, &self.g_foam_5863.get(), (0.8 * a_2_9139));
 });
        }
        if (a_2_9139 > 0.05) {
            x_4_9146 = 70;;
            'l4: while (x_4_9146 < 102) {
                y_4_9156 = 35;;
                'l5: while (y_4_9156 < 45) {
                    if (m::sin(((((y_4_9156 as f64) * 1.1) - (self.g_t_5850.get() * 14.0)) + (x_4_9146 as f64))) > (-0.1)) {
                        self.f_q_834_0(x_4_9146, y_4_9156, &self.g_foam_5863.get(), (0.55 * a_2_9139));
                    }
                    y_4_9156 = y_4_9156 + 1;
                }
                x_4_9146 = (x_4_9146 + 4);;
            }
        }
        l_5_9166 = self.g_S_5845.r().sl_.get();;
        {  let t0 = l_5_9166.get(3); let t1 = (t0 + self.g_dt_5851.get()); l_5_9166.set(3, t1);  };
        if ((self.g_S_5845.r().d[9].get() > 0.6) && (l_5_9166.get(3) > (9.5 + (3.0 * self.f_hs_831_0(l_5_9166.get(2)))))) {
            {  let t2 = l_5_9166.get(2); let n_ = t2 + 1.0; l_5_9166.set(2, n_);  };
            l_5_9166.set(0, vgf(&([44.0, 80.0, 24.0, 62.0]), (l_5_9166.get(2) % 4.0)));;
            l_5_9166.set(3, 0.0);;
        }
        if ((l_5_9166.get(3) < 3.0) && (self.g_S_5845.r().d[9].get() > 0.2)) {
            i_4_9142 = 0;;
            'l6: while (i_4_9142 < 22) {
                'c6: {
                    u_5_9151 = (l_5_9166.get(3) - (self.f_hs_831_0((((i_4_9142 * 3) as f64) + l_5_9166.get(2))) * 0.5));;
                    if (u_5_9151 < 0.0) {
                        break 'c6;
                    }
                    y_5_9157 = ((((self.g_TOP_5810.getf(l_5_9166.get(0)) + (self.f_dy_908_0(l_5_9166.get(0)) as f64)) - 2.0) + ((26.0 * u_5_9151) * u_5_9151)) + (3.0 * u_5_9151));;
                    y2_3_9160 = (46.0 + (self.f_hs_831_1((i_4_9142 * 7)) * 11.0));;
                    if (y_5_9157 < y2_3_9160) {
                        self.f_bar_835_3(((l_5_9166.get(0) - 6.0) + (self.f_hs_831_0((((i_4_9142 * 5) as f64) + l_5_9166.get(2))) * 12.0)), y_5_9157, (1 + (i_4_9142 % 3)), (1 + (i_4_9142 % 2)), &self.g_snow_5864.get(), f64::NAN);
                    } else {
                        if (u_5_9151 < 1.9) {
                            self.f_q_834_4(((l_5_9166.get(0) - 9.0) + (self.f_hs_831_0((((i_4_9142 * 5) as f64) + l_5_9166.get(2))) * 18.0)), (y2_3_9160 - (3.0 * m::sin(((u_5_9151 - 1.0) * 3.0)))), &self.g_snow_5864.get(), f64::NAN);
                        }
                    }
                }
                i_4_9142 = i_4_9142 + 1;
            }
        }
        if (self.g_S_5845.r().d[10].get() > 0.4) {
            i_5_9143 = 0;;
            'l7: while (i_5_9143 < 3) {
                u_6_9152 = (((self.g_t_5850.get() * 0.21) + ((i_5_9143 as f64) / 3.0)) % 1.0);;
                n_3_9162 = i64f(m::floor(((self.g_t_5850.get() * 0.21) + ((i_5_9143 as f64) / 3.0))));;
                x_5_9147 = vg(&([18.0, 40.0, 57.0, 73.0, 88.0]), (((n_3_9162 * 2) + i_5_9143) % 5));;
                y_6_9158 = ((self.g_BOT_5811.getf(x_5_9147) + (self.f_dy_908_0(x_5_9147) as f64)) + 1.0);;
                if (u_6_9152 < 0.3) {
                    self.f_bar_835_3((x_5_9147 - 1.0), y_6_9158, 3, (1 + i64f(m::round((u_6_9152 * 8.0)))), &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.25), f64::NAN);
                } else {
                    u_7_9153 = ((u_6_9152 - 0.3) * 4.7);;
                    y_6_9158 = (y_6_9158 + (2.0 + ((40.0 * u_7_9153) * u_7_9153)));;
                    if (y_6_9158 < 57.0) {
                        self.f_bar_835_3((x_5_9147 - 1.0), y_6_9158, 3, 3, &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.25), f64::NAN);
                        self.f_q_834_4(x_5_9147, (y_6_9158 + 3.0), &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.25), f64::NAN);
                    } else {
                        if (y_6_9158 < 80.0) {
                            self.f_bar_835_7((x_5_9147 - 3.0), 57, 7, 1, &self.f_mx_832(&self.g_snow_5864.get(), &self.g_P_5846.r().d[15].get(), 0.25), f64::NAN);
                            self.f_q_834_3((x_5_9147 - 4.0), 55, &self.g_snow_5864.get(), f64::NAN);
                            self.f_q_834_3((x_5_9147 + 4.0), 55, &self.g_snow_5864.get(), f64::NAN);
                        }
                    }
                }
                i_5_9143 = i_5_9143 + 1;
            }
        }
    }

    fn f_sm_830_4(&self, p_5931: f64, a_5932: f64, b_5933: i64) -> f64 {
        let mut t_5934: f64 = f64::NAN;
        t_5934 = self.f_clamp_828_0(((p_5931 - a_5932) / ((b_5933 as f64) - a_5932)), 0, 1);
        return ((t_5934 * t_5934) * (3.0 - (2.0 * t_5934)));
    }

    fn f_toPond_898(&self, x_6321: i64, y_6322: f64) {
        let mut u_6323: i64 = 0;
        let mut v_6324: f64 = f64::NAN;
        let mut R_6325: f64 = f64::NAN;
        let mut a_6326: f64 = f64::NAN;
        let mut b_6327: i64 = 0;
        u_6323 = (x_6321 - 33);
        v_6324 = ((y_6322 - 50.5) / 0.23);
        R_6325 = self.f_clamp_828_0(m::sqrt((((u_6323 * u_6323) as f64) + (v_6324 * v_6324))), 2, 32);
        a_6326 = (m::atan2(v_6324, (u_6323 as f64)) + self.g_S_5845.r().d[16].get());
        b_6327 = (if (self.f_mod_833(((a_6326 - (R_6325 * 0.16)) + (3.141592653589793 / 2.0)), 6.283185307179586) < 3.141592653589793) { 0 } else { 1 });
        let _ = (self.g_S_5845.r().fp_.get()).push(Arr::<f64>::of(vec![(self.f_mod_833((a_6326 + 3.141592653589793), 6.283185307179586) - 3.141592653589793), R_6325, (b_6327 as f64), self.f_hs_831_0((self.g_S_5845.r().d[37].get() * 3.3))]));
        if (self.g_S_5845.r().fp_.r().len() > 62) {
            let _ = self.g_S_5845.r().fp_.r().shift();
        }
    }

    fn f_petals_913(&self) {
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let mut rate_6495: f64 = f64::NAN;
        let mut i_6496: i64 = 0;
        let mut p_6497: R<S18> = <R<S18>>::u();
        let mut wx_6498: f64 = f64::NAN;
        let mut o_6499: [f64; 2] = <[f64; 2]>::u();
        let mut c1_6500: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6501: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6502: Arr<f64> = <Arr<f64>>::u();
        let mut sp_6503: f64 = f64::NAN;
        let mut fv_6504: f64 = f64::NAN;
        let mut n_6505: f64 = f64::NAN;
        let mut a_6506: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9121: i64 = 0;
        let mut n_3_9122: i64 = 0;
        rate_6495 = (self.f_by_879(&Arr::<f64>::of(vec![4.5, 4.0, 26.0, 3.0, 1.6, 2.0, 5.0, 9.0, 1.2, 1.0, 1.6, 22.0])) * (if (self.g_T3_5853.get() == 2.0) { 0.8 } else { 1.0 }));
        c1_6500 = self.g_P_5846.r().d[11].get();
        c2_6501 = self.f_mx_832(&self.g_P_5846.r().d[12].get(), &self.g_P_5846.r().d[11].get(), 0.3);
        c3_6502 = self.g_P_5846.r().d[12].get();
        sp_6503 = self.f_by_879(&Arr::<f64>::of(vec![4.0, 5.0, 30.0, 3.5, 1.5, 6.0, 6.0, 6.0, 6.0, 4.0, 2.5, 44.0]));
        fv_6504 = self.f_by_879(&Arr::<f64>::of(vec![5.0, 5.0, 4.5, 5.0, 3.5, 11.0, 20.0, 14.0, 12.0, 6.0, 4.5, 9.0]));
        { let t0 = self.g_S_5845.get(); let t1 = t0.d[17].get(); let t2 = (t1 - self.g_dt_5851.get()); t0.d[17].set(t2);  };
        { let t3 = self.g_S_5845.get(); let t4 = t3.d[18].get(); let t5 = (t4 + self.g_dt_5851.get()); t3.d[18].set(t5);  };
        if (self.g_S_5845.r().d[17].get() < 0.0) {
            { let t6 = self.g_S_5845.get(); let t7 = (15.0 + (7.0 * self.f_hs_831_0(self.g_S_5845.r().d[37].get()))); t6.d[17].set(t7); };
            self.g_S_5845.r().d[18].set(0.0);;
        }
        n_6505 = (if (self.g_S_5845.r().d[18].get() < 4.0) { (self.f_sm_830_2(self.g_S_5845.r().d[18].get(), 0, 0.8) * (1.0 - self.f_sm_830_4(self.g_S_5845.r().d[18].get(), 2.4, 4))) } else { 0.0 });;
        rate_6495 = (rate_6495 + (n_6505 * self.f_by_879(&Arr::<f64>::of(vec![26.0, 22.0, 20.0, 18.0, 9.0, 6.0, 0.0, 10.0, 4.0, 3.0, 16.0, 10.0]))));;
        sp_6503 = (sp_6503 + (n_6505 * self.f_by_879(&Arr::<f64>::of(vec![7.0, 8.0, 8.0, 5.0, 2.0, 2.0, 0.0, 5.0, 0.0, 2.0, 4.0, 6.0]))));;
        { let t8 = self.g_S_5845.get(); let t9 = t8.d[36].get(); let t10 = (t9 + (rate_6495 * self.g_dt_5851.get())); t8.d[36].set(t10);  };
        'l1: while (self.g_S_5845.r().d[36].get() > 1.0) {
            { let t11 = self.g_S_5845.get(); let t12 = t11.d[36].get(); let t13 = (t12 - 1.0); t11.d[36].set(t13);  };
            if (self.g_S_5845.r().pt_.r().len() > 90) {
                break 'l1;
            }
            o_6499 = (if (self.g_S_5845.r().op_.r().len() != 0) { (self.g_S_5845.r().op_.get()).get(i64f(m::floor((self.f_hs_831_0(((self.g_S_5845.r().d[37].get() * 3.7) + 1.0)) * (self.g_S_5845.r().op_.r().len() as f64))))) } else { [90.0, 20.0] });;
            { let t14 = self.g_S_5845.get(); let t15 = t14.d[37].get(); let n_ = t15 + 1.0; t14.d[37].set(n_);  };
            if (self.f_hs_831_0((self.g_S_5845.r().d[37].get() * 1.3)) < (0.55 * self.f_sm_830_1(sp_6503, 12, 28))) {
                let _ = (self.g_S_5845.r().pt_.get()).push({ let t16: f64 = 130.0; let t17: f64 = (6.0 + (self.f_hs_831_0((self.g_S_5845.r().d[37].get() * 5.1)) * 44.0)); let t18: f64 = 0.0; let t19: f64 = (self.f_hs_831_0(self.g_S_5845.r().d[37].get()) * 9.0); let t20: f64 = (50.0 + (self.f_hs_831_0((self.g_S_5845.r().d[37].get() * 7.7)) * 12.0)); let t21: f64 = (self.g_S_5845.r().d[37].get() % 6.0); R::new(S18 { x_: Cell::new(t16), y_: Cell::new(t17), vy_: Cell::new(t18), a_: Cell::new(t19), z_: Cell::new(t20), n_: Cell::new(t21) }) });
            } else {
                let _ = (self.g_S_5845.r().pt_.get()).push({ let t22: f64 = o_6499[0]; let t23: f64 = (o_6499[1] + 1.0); let t24: f64 = 0.0; let t25: f64 = (self.f_hs_831_0(self.g_S_5845.r().d[37].get()) * 9.0); let t26: f64 = (43.0 + (self.f_hs_831_0((self.g_S_5845.r().d[37].get() * 7.7)) * 19.0)); let t27: f64 = (self.g_S_5845.r().d[37].get() % 6.0); R::new(S18 { x_: Cell::new(t22), y_: Cell::new(t23), vy_: Cell::new(t24), a_: Cell::new(t25), z_: Cell::new(t26), n_: Cell::new(t27) }) });
            }
        }
        i_6496 = (self.g_S_5845.r().pt_.r().len() - 1);;
        'l2: while (i_6496 >= 0) {
            'c2: {
                p_6497 = self.g_S_5845.r().pt_.r().get(i_6496);;
                {  let t28 = p_6497.a_.get(); let t29 = (t28 + self.g_dt_5851.get()); p_6497.a_.set(t29);  };
                {  let t30 = p_6497.vy_.get(); let t31 = (t30 + (((fv_6504 * (1.15 - (0.5 * m::sin((p_6497.a_.get() * 2.3))))) - p_6497.vy_.get()) * m::min(1.0, (self.g_dt_5851.get() * 3.0)))); p_6497.vy_.set(t31);  };
                wx_6498 = ((((-sp_6503) * (0.6 + (0.75 * self.g_S_5845.r().d[34].get()))) * (0.85 + (0.05 * p_6497.n_.get()))) + (m::sin(((p_6497.a_.get() * 1.9) + p_6497.n_.get())) * 4.0));;
                {  let t32 = p_6497.x_.get(); let t33 = (t32 + (wx_6498 * self.g_dt_5851.get())); p_6497.x_.set(t33);  };
                {  let t34 = p_6497.y_.get(); let t35 = (t34 + ((p_6497.vy_.get() + (if (sp_6503 > 14.0) { ((m::sin(((p_6497.a_.get() * 2.7) + (p_6497.n_.get() * 2.0))) * 9.0) * m::min(1.0, ((sp_6503 - 14.0) / 14.0))) } else { 0.0 })) * self.g_dt_5851.get())); p_6497.y_.set(t35);  };
                if (p_6497.x_.get() < -4.0) {
                    let _ = self.g_S_5845.r().pt_.r().splice((i_6496 as f64), 1.0, vec![]);
                    break 'c2;
                }
                if (p_6497.y_.get() > p_6497.z_.get()) {
                    let _ = self.g_S_5845.r().pt_.r().splice((i_6496 as f64), 1.0, vec![]);
                    n_2_9121 = i64f(m::round(p_6497.x_.get()));;
                    if (self.f_inw_892_3(n_2_9121, p_6497.z_.get()) && (n_2_9121 < 92)) {
                        if (l_g_GF_5797.get(((i64f(m::round(p_6497.z_.get())) * 128) + n_2_9121)) < 0.0) {
                            self.f_toPond_898(n_2_9121, p_6497.z_.get());
                        }
                    } else {
                        if ((((n_2_9121 >= 0) && (n_2_9121 < 126)) && (p_6497.z_.get() > 49.0)) && (self.g_S_5845.r().d[9].get() < 0.5)) {
                            self.g_S_5845.r().ly_.r().setf((self.g_S_5845.r().d[38].get() % (self.g_S_5845.r().ly_.r().len() as f64)), Arr::<f64>::of(vec![(n_2_9121 as f64), (i64f(m::round(p_6497.z_.get())) as f64), 1.0]));;
                            { let t36 = self.g_S_5845.get(); let t37 = t36.d[38].get(); let n_ = t37 + 1.0; t36.d[38].set(n_);  };
                        }
                    }
                    break 'c2;
                }
                n_3_9122 = (i64f(m::floor(((p_6497.a_.get() * 2.6) + p_6497.n_.get()))) % 4);;
                a_6506 = (if ((p_6497.n_.get() % 3.0) == 0.0) { c3_6502.clone() } else { (if ((p_6497.n_.get() % 3.0) == 1.0) { c1_6500.clone() } else { c2_6501.clone() }) });;
                if (n_3_9122 == 0) {
                    self.f_bar_835_3(p_6497.x_.get(), p_6497.y_.get(), 2, 2, &a_6506, f64::NAN);
                    self.f_q_834_4((p_6497.x_.get() + 2.0), p_6497.y_.get(), &a_6506, f64::NAN);
                } else {
                    if (n_3_9122 == 1) {
                        self.f_bar_835_3(p_6497.x_.get(), p_6497.y_.get(), 3, 1, &a_6506, f64::NAN);
                    } else {
                        if (n_3_9122 == 2) {
                            self.f_bar_835_3(p_6497.x_.get(), p_6497.y_.get(), 2, 2, &a_6506, f64::NAN);
                            self.f_q_834_4((p_6497.x_.get() - 1.0), (p_6497.y_.get() + 1.0), &a_6506, f64::NAN);
                        } else {
                            self.f_bar_835_3(p_6497.x_.get(), p_6497.y_.get(), 1, 2, &a_6506, f64::NAN);
                        }
                    }
                }
            }
            i_6496 = i_6496 - 1;
        }
    }

    fn f_live_919(&self, id_6547: Sym, qn_6548: f64) -> bool {
        return ((qn_6548 > 0.01) || (self.g_S_5845.r().LV_.r().get((id_6547.0 as f64)) >= (self.g_S_5845.r().d[5].get() - 1.0)));
    }

    fn f_drops_918_0(&self, id_6541: Sym, i_6542: i64, lap_6543: i64, qn_6544: f64) -> f64 {
        let mut a_6545: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6546: Arr<f64> = <Arr<f64>>::u();
        a_6545 = { let t0 = self.g_S_5845.r().DF_.r().get((id_6541.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_S_5845.r().DF_.get()); let t2 = id_6541; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6546 = a_6545.get(i_6542);
        if !e_6546.clone().some() {
            e_6546 = { let t4 = i_6542; let t5 = Arr::<f64>::of(vec![(lap_6543 as f64), ({ let t6 = (self.g_S_5845.r().d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6542 as f64) * 5.3) + 2.0)) < qn_6544) } else { t6 } } as i64 as f64)]); a_6545.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6546.get(0) != (lap_6543 as f64)) {
                e_6546.set(0, (lap_6543 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6542 as f64) * 5.3) + 2.0) + ((lap_6543 as f64) * 0.7))) < qn_6544) as i64 as f64); e_6546.set(1, t7); };
            }
        }
        if tr(e_6546.get(1)) {
            self.g_S_5845.r().LV_.r().set((id_6541.0 as f64), self.g_S_5845.r().d[5].get());;
        }
        return e_6546.get(1);
    }

    fn f_surf_920(&self, x_6549: f64, n_6550: f64) -> f64 {
        let mut X_6551: i64 = 0;
        let mut y_6552: f64 = f64::NAN;
        X_6551 = self.f_clamp_828_2(i64f(m::floor(x_6549)), 0, 127);
        if ((n_6550 < 0.45) && (self.g_TOP_5810.get(X_6551) < 60.0)) {
            y_6552 = ((self.g_TOP_5810.get(X_6551) + (self.f_dy_908_1(X_6551) as f64)) - 1.0);;
        } else {
            if (((n_6550 < 0.6) && (X_6551 > 68)) && (X_6551 < 100)) {
                y_6552 = 26.0;;
            } else {
                y_6552 = (43.0 + ((n_6550 - 0.45) * 33.0));;
            }
        }
        return y_6552;
    }

    fn f_fall_921(&self) {
        let mut pale_6553: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6554: Arr<f64> = <Arr<f64>>::u();
        let mut i_6555: i64 = 0;
        let mut j_6556: i64 = 0;
        let mut u_6557: f64 = f64::NAN;
        let mut l_6558: i64 = 0;
        let mut x_6559: i64 = 0;
        let mut y_6560: i64 = 0;
        let mut v_6561: i64 = 0;
        let mut a_6562: f64 = f64::NAN;
        let mut i_3_9170: i64 = 0;
        let mut i_4_9171: i64 = 0;
        let mut i_5_9172: i64 = 0;
        let mut i_6_9173: i64 = 0;
        let mut i_7_9174: i64 = 0;
        let mut v_3_9176: i64 = 0;
        let mut v_4_9177: i64 = 0;
        let mut v_5_9178: f64 = f64::NAN;
        let mut v_6_9179: i64 = 0;
        let mut v_7_9180: i64 = 0;
        let mut u_3_9182: f64 = f64::NAN;
        let mut u_4_9183: f64 = f64::NAN;
        let mut u_5_9184: f64 = f64::NAN;
        let mut u_6_9185: f64 = f64::NAN;
        let mut u_7_9186: f64 = f64::NAN;
        let mut l_3_9188: i64 = 0;
        let mut l_4_9189: i64 = 0;
        let mut l_5_9190: i64 = 0;
        let mut l_6_9191: i64 = 0;
        let mut l_7_9192: i64 = 0;
        let mut y_3_9194: i64 = 0;
        let mut y_4_9195: i64 = 0;
        let mut y_5_9196: f64 = f64::NAN;
        let mut y_6_9197: i64 = 0;
        let mut y_7_9198: f64 = f64::NAN;
        let mut a_3_9200: f64 = f64::NAN;
        let mut x_3_9202: i64 = 0;
        let mut x_4_9203: i64 = 0;
        let mut x_5_9204: f64 = f64::NAN;
        let mut x_6_9205: i64 = 0;
        let mut x_7_9206: f64 = f64::NAN;
        let mut j_3_9208: i64 = 0;
        let mut j_4_9209: i64 = 0;
        let mut j_5_9210: f64 = f64::NAN;
        let mut j_6_9211: i64 = 0;
        pale_6553 = self.f_mx_832(&self.g_foam_5863.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5854.get()));
        dk_6554 = self.f_mx_832(&self.g_P_5846.r().d[2].get(), &self.g_P_5846.r().d[10].get(), 0.45);
        if self.f_live_919(Sym(133), self.g_r_5849.r().get(5)) {
            i_6555 = 0;;
            'l1: while (i_6555 < 74) {
                'c1: {
                    v_6561 = (if ((i_6555 % 2) != 0) { 72 } else { 60 });;
                    u_6557 = (((self.g_t_5850.get() * (v_6561 as f64)) / 86.0) + (((i_6555 as f64) * 0.618034) % 1.0));;
                    l_6558 = i64f(m::floor(u_6557));;
                    if !tr(self.f_drops_918_0(Sym(133), i_6555, l_6558, self.g_r_5849.r().get(5))) {
                        break 'c1;
                    }
                    y_6560 = (i64f(m::floor(((u_6557 - (l_6558 as f64)) * 86.0))) - 14);;
                    a_6562 = (if ((i_6555 % 2) != 0) { 0.3 } else { 0.2 });;
                    x_6559 = i64f(m::floor(((self.f_hs_831_0((((i_6555 as f64) * 1.9) + ((l_6558 as f64) * 3.7))) * 156.0) - (((y_6560 + 14) as f64) * a_6562))));;
                    if (y_6560 > (63 - ((i_6555 * 7) % 11))) {
                        break 'c1;
                    }
                    j_6556 = 0;;
                    'l2: while (j_6556 < 9) {
                        self.f_q_834_0((x_6559 - i64f(m::floor(((j_6556 as f64) * a_6562)))), (y_6560 + j_6556), &(if ((i_6555 % 2) != 0) { pale_6553.clone() } else { dk_6554.clone() }), (if ((i_6555 % 2) != 0) { 0.62 } else { 0.5 }));
                        j_6556 = j_6556 + 1;
                    }
                }
                i_6555 = i_6555 + 1;
            }
        }
        if self.f_live_919(Sym(160), self.g_r_5849.r().get(6)) {
            i_3_9170 = 0;;
            'l3: while (i_3_9170 < 116) {
                'c3: {
                    v_3_9176 = (if ((i_3_9170 % 3) != 0) { 104 } else { 84 });;
                    u_3_9182 = (((self.g_t_5850.get() * (v_3_9176 as f64)) / 90.0) + (((i_3_9170 as f64) * 0.618034) % 1.0));;
                    l_3_9188 = i64f(m::floor(u_3_9182));;
                    if !tr(self.f_drops_918_0(Sym(160), i_3_9170, l_3_9188, self.g_r_5849.r().get(6))) {
                        break 'c3;
                    }
                    y_3_9194 = (i64f(m::floor(((u_3_9182 - (l_3_9188 as f64)) * 90.0))) - 14);;
                    x_3_9202 = i64f(m::floor((self.f_hs_831_0((((i_3_9170 as f64) * 1.9) + ((l_3_9188 as f64) * 3.7))) * 128.0)));;
                    j_3_9208 = 0;;
                    'l4: while (j_3_9208 < (if ((i_3_9170 % 3) != 0) { 13 } else { 9 })) {
                        if ((y_3_9194 + j_3_9208) < (63 - ((i_3_9170 * 5) % 12))) {
                            self.f_q_834_0(x_3_9202, (y_3_9194 + j_3_9208), &(if ((i_3_9170 % 3) != 0) { pale_6553.clone() } else { dk_6554.clone() }), (if ((i_3_9170 % 3) != 0) { 0.5 } else { 0.32 }));
                        }
                        j_3_9208 = j_3_9208 + 1;
                    }
                }
                i_3_9170 = i_3_9170 + 1;
            }
        }
        if self.f_live_919(Sym(161), self.g_r_5849.r().get(11)) {
            i_4_9171 = 0;;
            'l5: while (i_4_9171 < 100) {
                'c5: {
                    v_4_9177 = (if ((i_4_9171 % 3) != 0) { 92 } else { 76 });;
                    u_4_9183 = (((self.g_t_5850.get() * (v_4_9177 as f64)) / 88.0) + (((i_4_9171 as f64) * 0.618034) % 1.0));;
                    l_4_9189 = i64f(m::floor(u_4_9183));;
                    if !tr(self.f_drops_918_0(Sym(161), i_4_9171, l_4_9189, self.g_r_5849.r().get(11))) {
                        break 'c5;
                    }
                    y_4_9195 = (i64f(m::floor(((u_4_9183 - (l_4_9189 as f64)) * 88.0))) - 14);;
                    x_4_9203 = i64f(m::floor(((self.f_hs_831_0((((i_4_9171 as f64) * 1.9) + ((l_4_9189 as f64) * 3.7))) * 212.0) - (((y_4_9195 + 14) as f64) * 0.95))));;
                    if (y_4_9195 > (63 - ((i_4_9171 * 7) % 11))) {
                        break 'c5;
                    }
                    j_4_9209 = 0;;
                    'l6: while (j_4_9209 < 8) {
                        self.f_q_834_0((x_4_9203 - i64f(m::floor(((j_4_9209 as f64) * 0.95)))), (y_4_9195 + j_4_9209), &(if ((i_4_9171 % 3) != 0) { pale_6553.clone() } else { dk_6554.clone() }), (if ((i_4_9171 % 3) != 0) { 0.58 } else { 0.45 }));
                        j_4_9209 = j_4_9209 + 1;
                    }
                }
                i_4_9171 = i_4_9171 + 1;
            }
        }
        if self.f_live_919(Sym(162), self.g_r_5849.r().get(7)) {
            i_5_9172 = 0;;
            'l7: while (i_5_9172 < 52) {
                'c7: {
                    u_5_9184 = ((self.g_t_5850.get() * (0.95 + (((i_5_9172 % 5) as f64) * 0.06))) + (((i_5_9172 as f64) * 0.618034) % 1.0));;
                    l_5_9190 = i64f(m::floor(u_5_9184));;
                    if !tr(self.f_drops_918_0(Sym(162), i_5_9172, l_5_9190, self.g_r_5849.r().get(7))) {
                        break 'c7;
                    }
                    u_5_9184 = (u_5_9184 - (l_5_9190 as f64));;
                    x_5_9204 = (self.f_hs_831_0((((i_5_9172 as f64) * 1.9) + ((l_5_9190 as f64) * 3.7))) * 134.0);;
                    y_5_9196 = self.f_surf_920((x_5_9204 - 5.0), self.f_hs_831_0((((i_5_9172 as f64) * 2.3) + (l_5_9190 as f64))));;
                    v_5_9178 = 0.62;;
                    if (u_5_9184 < v_5_9178) {
                        a_3_9200 = (-4.0 + (((y_5_9196 + 4.0) * u_5_9184) / v_5_9178));;
                        j_5_9210 = (x_5_9204 - ((5.0 * u_5_9184) / v_5_9178));;
                    } else {
                        if ((((y_5_9196 < 34.0) && (self.g_S_5845.r().d[39].get() != ((i_5_9172 + (l_5_9190 * 97)) as f64))) && (u_5_9184 < (v_5_9178 + 0.1))) && (self.g_S_5845.r().pt_.r().len() < 72)) {
                            self.g_S_5845.r().d[39].set(((i_5_9172 + (l_5_9190 * 97)) as f64));;
                            let _ = (self.g_S_5845.r().pt_.get()).push({ let t0: f64 = (x_5_9204 - 5.0); let t1: f64 = (y_5_9196 + 2.0); let t2: f64 = 4.0; let t3: f64 = (self.f_hs_831_1(i_5_9172) * 9.0); let t4: f64 = (50.0 + (self.f_hs_831_1((l_5_9190 + i_5_9172)) * 12.0)); let t5: f64 = ((i_5_9172 % 6) as f64); R::new(S18 { x_: Cell::new(t0), y_: Cell::new(t1), vy_: Cell::new(t2), a_: Cell::new(t3), z_: Cell::new(t4), n_: Cell::new(t5) }) });
                            let _ = (self.g_S_5845.r().pt_.get()).push({ let t6: f64 = (x_5_9204 - 3.0); let t7: f64 = y_5_9196; let t8: f64 = -6.0; let t9: f64 = (self.f_hs_831_1(l_5_9190) * 9.0); let t10: f64 = (50.0 + (self.f_hs_831_1(((l_5_9190 * 3) + i_5_9172)) * 12.0)); let t11: f64 = ((l_5_9190 % 6) as f64); R::new(S18 { x_: Cell::new(t6), y_: Cell::new(t7), vy_: Cell::new(t8), a_: Cell::new(t9), z_: Cell::new(t10), n_: Cell::new(t11) }) });
                        }
                        u_5_9184 = ((u_5_9184 - v_5_9178) / (1.0 - v_5_9178));;
                        a_3_9200 = (y_5_9196 - ((((((if (y_5_9196 < 34.0) { 5 } else { 7 }) * 4) as f64) * u_5_9184) * (1.0 - u_5_9184)) * (0.6 + (0.6 * self.f_hs_831_1(i_5_9172)))));;
                        j_5_9210 = ((x_5_9204 - 5.0) + (((self.f_hs_831_1(((i_5_9172 * 3) + l_5_9190)) - 0.6) * 9.0) * u_5_9184));;
                    }
                    if (((((((y_5_9196 > 41.0) && (u_5_9184 > 0.0)) && (a_3_9200 != y_5_9196)) && self.f_inw_892_2((x_5_9204 - 5.0), y_5_9196)) && (u_5_9184 < 1.0)) && (a_3_9200 > 34.0)) && (j_5_9210 != x_5_9204)) {
                        if (((a_3_9200 < (y_5_9196 - 0.01)) && (self.g_S_5845.r().d[39].get() >= 0.0)) && ((((self.g_t_5850.get() * (0.95 + (((i_5_9172 % 5) as f64) * 0.06))) + (((i_5_9172 as f64) * 0.618034) % 1.0)) % 1.0) > 0.62)) {
                            break 'c7;
                        }
                    }
                    self.f_bar_835_3(j_5_9210, a_3_9200, 2, 2, &pale_6553, f64::NAN);
                }
                i_5_9172 = i_5_9172 + 1;
            }
        }
        if self.f_live_919(Sym(163), self.g_r_5849.r().get(8)) {
            i_6_9173 = 0;;
            'l8: while (i_6_9173 < 70) {
                'c8: {
                    v_6_9179 = (if ((i_6_9173 % 2) != 0) { 40 } else { 54 });;
                    u_6_9185 = (((self.g_t_5850.get() * (v_6_9179 as f64)) / 84.0) + (((i_6_9173 as f64) * 0.618034) % 1.0));;
                    l_6_9191 = i64f(m::floor(u_6_9185));;
                    if !tr(self.f_drops_918_0(Sym(163), i_6_9173, l_6_9191, self.g_r_5849.r().get(8))) {
                        break 'c8;
                    }
                    y_6_9197 = (i64f(m::floor(((u_6_9185 - (l_6_9191 as f64)) * 84.0))) - 10);;
                    x_6_9205 = i64f(m::floor(((self.f_hs_831_0((((i_6_9173 as f64) * 1.9) + ((l_6_9191 as f64) * 3.7))) * 160.0) - (((y_6_9197 + 10) as f64) * 0.4))));;
                    if (y_6_9197 > (62 - ((i_6_9173 * 7) % 11))) {
                        break 'c8;
                    }
                    if ((i_6_9173 % 2) != 0) {
                        self.f_q_834_0(x_6_9205, y_6_9197, &pale_6553, 0.9);
                        self.f_q_834_0((x_6_9205 + 1), y_6_9197, &pale_6553, 0.9);
                        self.f_q_834_0(x_6_9205, (y_6_9197 + 1), &pale_6553, 0.7);
                    } else {
                        j_6_9211 = 0;;
                        'l9: while (j_6_9211 < 4) {
                            self.f_q_834_0((x_6_9205 - i64f(m::floor(((j_6_9211 as f64) * 0.5)))), (y_6_9197 + j_6_9211), &pale_6553, 0.55);
                            j_6_9211 = j_6_9211 + 1;
                        }
                    }
                }
                i_6_9173 = i_6_9173 + 1;
            }
        }
        if self.f_live_919(Sym(135), self.g_r_5849.r().get(9)) {
            i_7_9174 = 0;;
            'l10: while (i_7_9174 < 76) {
                'c10: {
                    v_7_9180 = (7 + (i_7_9174 % 6));;
                    u_7_9186 = (((self.g_t_5850.get() * (v_7_9180 as f64)) / 74.0) + (((i_7_9174 as f64) * 0.7549) % 1.0));;
                    l_7_9192 = i64f(m::floor(u_7_9186));;
                    if !tr(self.f_drops_918_0(Sym(135), i_7_9174, l_7_9192, self.g_r_5849.r().get(9))) {
                        break 'c10;
                    }
                    y_7_9198 = (((u_7_9186 - (l_7_9192 as f64)) * 74.0) - 4.0);;
                    x_7_9206 = ((((self.f_hs_831_0((((i_7_9174 as f64) * 1.9) + ((l_7_9192 as f64) * 3.7))) * 134.0) - 2.0) + (m::sin(((self.g_t_5850.get() * 0.7) + (i_7_9174 as f64))) * 2.4)) - (y_7_9198 * 0.08));;
                    if (y_7_9198 > ((63 - ((i_7_9174 * 7) % 12)) as f64)) {
                        break 'c10;
                    }
                    if ((i_7_9174 % 5) < 2) {
                        self.f_bar_835_3(x_7_9206, y_7_9198, 2, 2, &pale_6553, f64::NAN);
                    } else {
                        self.f_q_834_4(x_7_9206, y_7_9198, &pale_6553, 0.95);
                    }
                }
                i_7_9174 = i_7_9174 + 1;
            }
        }
    }

    fn f_anon_931(&self, c_6592: &R<S9>, o_6593: &R<S0>) {
        let mut i_6594: i64 = 0;
        let mut ff_6595: f64 = f64::NAN;
        let mut fc_6596: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6597: f64 = f64::NAN;
        self.f_begin_927(&c_6592, &o_6593);
        self.f_sway_907();
        ff_6595 = self.g_w_5847.r().get(4);
        fc_6596 = self.f_mx_832(&self.g_P_5846.r().d[4].get(), &self.g_P_5846.r().d[5].get(), 0.35);
        self.f_sky_884();
        self.f_garden_889();
        hz_6597 = (self.g_r_5849.r().get(6) * 0.3);;
        self.f_veil_887(20, 50, ((0.7 * ff_6595) + hz_6597), &fc_6596);
        self.f_wisps_888([33.0, 41.0, 46.0], (0.55 * ff_6595), &fc_6596, 1.6);
        self.f_house_903();
        self.f_roof_905();
        self.f_veil_887(22, 52, ((0.5 + (0.22 * m::sin((self.g_t_5850.get() * 0.24)))) * ff_6595), &fc_6596);
        self.f_bridge_899();
        self.f_lantern_901();
        self.f_stones_900();
        self.f_cloudShade_922();
        self.f_veil_887(37, 62, (0.34 * ff_6595), &fc_6596);
        self.f_wisps_888([37.0, 48.0, 55.0], (0.65 * ff_6595), &fc_6596, 2.6);
        self.f_knocker_902();
        i_6594 = 0;;
        'l1: while (i_6594 < self.g_GL_5861.len()) {
            self.f_glo_838_1(self.g_GL_5861.at(i_6594)._0_.get(), self.g_GL_5861.at(i_6594)._1_.get(), self.g_GL_5861.at(i_6594)._2_.get(), self.g_GL_5861.at(i_6594)._3_.get(), self.g_GL_5861.at(i_6594)._4_.get());
            i_6594 = i_6594 + 1;
        }
        self.f_twigs_911();
        self.f_bough_909();
        self.f_cap_910();
        self.f_flowers_912();
        self.f_bird_915();
        self.f_runoff_916();
        self.f_petals_913();
        self.f_fall_921();
        self.g_S_5845.r().d[35].set(0.0);;
    }

    fn f___frame_934(&self, op_6599: f64, t_6600: f64, dt_6601: f64, tod_6602: Sym, wx_6603: Sym, wind_6604: f64, page_6605: Sym, haze_6606: f64, lights_6607: bool, k_6608: f64, tt_6609: f64, p_6610: f64) {
        let mut o_6611: R<S0> = <R<S0>>::u();
        let mut a_6612: R<S1> = <R<S1>>::u();
        let mut q_6613: R<S2> = <R<S2>>::u();
        let mut q_2_9236: R<S2> = <R<S2>>::u();
        let mut q_4_9238: R<S2> = <R<S2>>::u();
        let mut a_2_9239: R<S1> = <R<S1>>::u();
        let mut a_3_9240: R<S1> = <R<S1>>::u();
        let mut a_4_9241: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_933();
        }
        if (op_6599 == 9.0) {
            self.f_anon_611();
            self.g___c_314.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), plg_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6611 = R::new(S0 { tod_: Cell::new(tod_6602), wx_: Cell::new(wx_6603), wind_: Cell::new(wind_6604), haze_: Cell::new(haze_6606), lights_: Cell::new(lights_6607), future_: Cell::new(wx_6603), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6605) });
        self.g___c_314.t_.set(t_6600);;
        self.g___c_314.dt_.set(dt_6601);;
        if (op_6599 == 1.0) {
            q_6613 = self.f_evCtx_154(&o_6611, &self.g___c_314);;
            a_6612 = R::new(S1 { d_: JC::new(self.g___evd_318.getf(k_6608)), t0_: Cell::new(t_6600), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6609), skip_: Cell::new(false) });;
            self.g___c_314.st_.r().ev_.r().act_.set(a_6612.clone());;
            if (a_6612.d_.r().start_.get()).some() {
                self.call5((a_6612.d_.r().start_.get()), &a_6612.clone(), &q_6613.clone(), &self.g___c_314.clone());
            }
            self.g___skip_316.set(a_6612.skip_.get());;
            self.g___dur_317.set(a_6612.dur_.get());;
            if a_6612.skip_.get() {
                self.g___c_314.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6599 == 2.0) {
            a_2_9239 = self.g___c_314.st_.r().ev_.r().act_.get();;
            if a_2_9239.clone().some() {
                a_2_9239.tt_.set(tt_6609);;
                a_2_9239.p_.set(p_6610);;
                if (a_2_9239.d_.r().draw_.get()).some() {
                    q_2_9236 = self.f_evCtx_154(&o_6611, &self.g___c_314);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call6((a_2_9239.d_.r().draw_.get()), &a_2_9239.clone(), &q_2_9236.clone(), &self.g___c_314.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6599 == 3.0) {
            a_3_9240 = self.g___c_314.st_.r().ev_.r().act_.get();;
            if a_3_9240.clone().some() {
                self.g___c_314.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9240.d_.r().end_.get()).some() {
                    q_4_9238 = self.f_evCtx_154(&o_6611, &self.g___c_314);;
                    self.call7((a_3_9240.d_.r().end_.get()), &a_3_9240.clone(), &q_4_9238.clone(), &self.g___c_314.clone());
                }
            }
            return;
        }
        a_4_9241 = self.g___c_314.st_.r().ev_.r().act_.get();;
        if a_4_9241.clone().some() {
            a_4_9241.tt_.set(tt_6609);;
            a_4_9241.p_.set(p_6610);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_931(&self.g___c_314, &o_6611);
        self.f_noClip_19();
    }

    fn f_cyc_735(&self, y_5134: f64) -> f64 {
        return (m::log((2.3 + ((y_5134 - 41.0) * 0.3))) / 0.3);
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4952 = self.g_BEND_4952.sl();
        let l_g_PH_4949 = self.g_PH_4949.sl();
        let l_g_AM_4950 = self.g_AM_4950.sl();
        self.g_y_5144.set(41);;
        'l1: while (self.g_y_5144.get() < 64) {
            self.g_x_5143.set(0);;
            'l2: while (self.g_x_5143.get() < 128) {
                self.g_i_5145.set(((self.g_y_5144.get() * 128) + self.g_x_5143.get()));;
                { let t0 = self.g_i_5145.get(); let t1 = ((self.f_cyc_735(((self.g_y_5144.get() as f64) + 0.5)) + l_g_BEND_4952.get(self.g_x_5143.get())) + 40.0); l_g_PH_4949.set(t0, t1); };
                self.g_v_5147.set((0.5 + ((0.5 * m::sin((((self.g_x_5143.get() as f64) * (0.5 - (((self.g_y_5144.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5144.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5143.get() as f64) * 0.11) + ((self.g_y_5144.get() as f64) * 1.3))))));;
                l_g_AM_4950.set(self.g_i_5145.get(), (0.35 + (0.75 * self.g_v_5147.get())));;
                self.g_x_5143.set(self.g_x_5143.get() + 1);
            }
            self.g_y_5144.set(self.g_y_5144.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_722(&self, n_5077: f64) -> f64 {
        let mut n_2_8366: f64 = f64::NAN;
        n_2_8366 = (m::sin(((n_5077 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8366 - (i64f(m::floor(n_2_8366)) as f64));
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4953 = self.g_NZ_4953.sl();
        self.g_i_5145.set(0);;
        'l1: while (self.g_i_5145.get() < 8192) {
            { let t0 = self.g_i_5145.get(); let t1 = self.f_hs_722(((self.g_i_5145.get() as f64) * 1.37)); l_g_NZ_4953.set(t0, t1); };
            self.g_i_5145.set(self.g_i_5145.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_vn_839_0(&self, x_5981: f64, y_5982: f64, s_5983: i64) -> f64 {
        let mut a_5984: i64 = 0;
        let mut b_5985: i64 = 0;
        let mut u_5986: f64 = f64::NAN;
        let mut v_5987: f64 = f64::NAN;
        let mut k_5988: f64 = f64::NAN;
        let mut u_2_8831: f64 = f64::NAN;
        let mut v_2_8832: f64 = f64::NAN;
        a_5984 = i64f(m::floor(x_5981));
        b_5985 = i64f(m::floor(y_5982));
        u_5986 = (x_5981 - (a_5984 as f64));
        v_5987 = (y_5982 - (b_5985 as f64));
        k_5988 = ((s_5983 as f64) * 57.3);
        u_2_8831 = ((u_5986 * u_5986) * (3.0 - (2.0 * u_5986)));;
        v_2_8832 = ((v_5987 * v_5987) * (3.0 - (2.0 * v_5987)));;
        return self.f_lerp_829_0(self.f_lerp_829_0(self.f_hs_831_0((((a_5984 as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), u_2_8831), self.f_lerp_829_0(self.f_hs_831_0((((a_5984 as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), u_2_8831), v_2_8832);
    }

    fn f_fbm_840(&self, x_5989: f64, y_5990: f64, s_5991: i64) -> f64 {
        return (((((self.f_vn_839_0(x_5989, y_5990, s_5991) * 0.5) + (self.f_vn_839_0((x_5989 * 2.1), (y_5990 * 2.1), (s_5991 + 3)) * 0.27)) + (self.f_vn_839_0((x_5989 * 4.3), (y_5990 * 4.3), (s_5991 + 7)) * 0.15)) + (self.f_vn_839_0((x_5989 * 8.7), (y_5990 * 8.7), (s_5991 + 11)) * 0.08)) - 0.5);
    }

    fn f_farShore_845(&self, x_5997: i64) -> f64 {
        return ((41.0 + (0.7 * m::sin(((x_5997 as f64) * 0.13)))) + (9.0 * self.f_sm_830_0(x_5997, 54, 68)));
    }

    fn f_nearShore_846_0(&self, x_5998: i64) -> f64 {
        return ((58.6 + (0.7 * m::sin((((x_5998 as f64) * 0.09) + 1.0)))) - (7.0 * self.f_sm_830_0(x_5998, 76, 96)));
    }

    fn f_lerp_829_2(&self, a_5928: f64, b_5929: f64, t_5930: i64) -> f64 {
        return (a_5928 + ((b_5929 - a_5928) * (t_5930 as f64)));
    }

    fn f_vn_839_1(&self, x_5981: f64, y_5982: i64, s_5983: i64) -> f64 {
        let mut a_5984: i64 = 0;
        let mut b_5985: i64 = 0;
        let mut u_5986: f64 = f64::NAN;
        let mut v_5987: i64 = 0;
        let mut k_5988: f64 = f64::NAN;
        let mut u_2_8831: f64 = f64::NAN;
        let mut v_2_8832: i64 = 0;
        a_5984 = i64f(m::floor(x_5981));
        b_5985 = y_5982;
        u_5986 = (x_5981 - (a_5984 as f64));
        v_5987 = (y_5982 - b_5985);
        k_5988 = ((s_5983 as f64) * 57.3);
        u_2_8831 = ((u_5986 * u_5986) * (3.0 - (2.0 * u_5986)));;
        v_2_8832 = ((v_5987 * v_5987) * (3 - (2 * v_5987)));;
        return self.f_lerp_829_2(self.f_lerp_829_0(self.f_hs_831_0((((a_5984 as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), u_2_8831), self.f_lerp_829_0(self.f_hs_831_0((((a_5984 as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), u_2_8831), v_2_8832);
    }

    fn f_vn_839_2(&self, x_5981: i64, y_5982: i64, s_5983: i64) -> f64 {
        let mut a_5984: i64 = 0;
        let mut b_5985: i64 = 0;
        let mut u_5986: i64 = 0;
        let mut v_5987: i64 = 0;
        let mut k_5988: f64 = f64::NAN;
        let mut u_2_8831: i64 = 0;
        let mut v_2_8832: i64 = 0;
        a_5984 = x_5981;
        b_5985 = y_5982;
        u_5986 = (x_5981 - a_5984);
        v_5987 = (y_5982 - b_5985);
        k_5988 = ((s_5983 as f64) * 57.3);
        u_2_8831 = ((u_5986 * u_5986) * (3 - (2 * u_5986)));;
        v_2_8832 = ((v_5987 * v_5987) * (3 - (2 * v_5987)));;
        return self.f_lerp_829_2(self.f_lerp_829_2(self.f_hs_831_0((((a_5984 as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + ((b_5985 as f64) * 71.7)) + k_5988)), u_2_8831), self.f_lerp_829_2(self.f_hs_831_0((((a_5984 as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), self.f_hs_831_0(((((a_5984 + 1) as f64) + (((b_5985 + 1) as f64) * 71.7)) + k_5988)), u_2_8831), v_2_8832);
    }

    fn f_anon_848(&self) {
        let l_g_SF_5798 = self.g_SF_5798.sl();
        let l_g_GF_5797 = self.g_GF_5797.sl();
        let l_g_GK_5799 = self.g_GK_5799.sl();
        let mut x_5999: i64 = 0;
        let mut y_6000: i64 = 0;
        let mut d_6001: f64 = f64::NAN;
        let mut n_6002: f64 = f64::NAN;
        let mut i_6003: i64 = 0;
        let mut u_6004: f64 = f64::NAN;
        let mut PU_6005: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut tp_6006: f64 = f64::NAN;
        let mut bt_6007: f64 = f64::NAN;
        PU_6005 = Arr::<[f64; 5]>::of(vec![[16.0, 62.0, 8.0, 1.1, 1.0], [44.0, 61.5, 9.0, 1.0, 1.5], [70.0, 62.5, 6.0, 1.0, 1.2]]);
        x_5999 = 0;;
        'l1: while (x_5999 < 128) {
            let _ = self.g_HIL_5801.clone().push((i64f(m::round((((34.5 - (((13.5 * self.f_sm_830_0(x_5999, (-26), 12)) * (1.0 - (0.72 * self.f_sm_830_0(x_5999, 14, 40)))) * (1.0 - self.f_sm_830_0(x_5999, 36, 66)))) - (3.0 * self.f_sm_830_0(x_5999, 96, 126))) + (1.6 * self.f_fbm_840(((x_5999 as f64) * 0.12), 1.0, 5))))) as f64));
            x_5999 = x_5999 + 1;
        }
        y_6000 = 37;;
        'l2: while (y_6000 < 64) {
            x_5999 = 0;;
            'l3: while (x_5999 < 128) {
                i_6003 = ((y_6000 * 128) + x_5999);;
                n_6002 = self.f_fbm_840(((x_5999 as f64) * 0.09), ((y_6000 as f64) * 0.26), 2);;
                { let t0 = i_6003; let t1 = self.f_clamp_828_1(((0.5 + (n_6002 * 1.3)) + ((self.f_hs_831_1(i_6003) - 0.5) * 0.14)), 0.02, 0.98); l_g_SF_5798.set(t0, t1); };
                d_6001 = m::max((self.f_farShore_845(x_5999) - (y_6000 as f64)), ((y_6000 as f64) - self.f_nearShore_846_0(x_5999)));;
                u_6004 = ((m::sqrt((((((x_5999 - 8) * (x_5999 - 8)) as f64) / 64.0) + ((((y_6000 - 50) * (y_6000 - 50)) as f64) / 5.0))) - 1.0) * -3.0);;
                d_6001 = m::max(d_6001, u_6004);;
                d_6001 = (if (d_6001 < 0.0) { (d_6001 - 0.2) } else { (((2.4 + (d_6001 * 1.1)) + (n_6002 * 2.0)) + ((if ((x_5999 > 80) && (y_6000 > 50)) { 5 } else { 0 }) as f64)) });;
                PU_6005.clone().for_each(|b0_: [f64; 5], b1_: i64| { let mut p_6008: [f64; 5] = b0_;         let mut e_6009: f64 = f64::NAN;
        let mut e_2_8838: f64 = f64::NAN;
        e_6009 = m::sqrt((((((x_5999 as f64) - p_6008[0]) * ((x_5999 as f64) - p_6008[0])) / (p_6008[2] * p_6008[2])) + ((((y_6000 as f64) - p_6008[1]) * ((y_6000 as f64) - p_6008[1])) / (p_6008[3] * p_6008[3]))));
        e_2_8838 = (if (e_6009 < 1.6) { ((p_6008[4] + ((e_6009 - 0.55) * 2.4)) + n_6002) } else { 99.0 });;
        if ((d_6001 > 0.4) && (e_2_8838 < d_6001)) {
            d_6001 = m::max(0.5, e_2_8838);;
        }
 });
                l_g_GF_5797.set(i_6003, d_6001);;
                { let t2 = i_6003; let t3 = (if (((y_6000 > 58) && ((x_5999 as f64) < (86.0 - (((y_6000 - 58) as f64) * 1.4)))) && (((y_6000 as f64) - self.f_nearShore_846_0(x_5999)) > 0.9)) { (if (((y_6000 + (if (x_5999 > 58) { 1 } else { 0 })) % 2) != 0) { 2 } else { 3 }) } else { (if ((n_6002 > 0.13) || ((y_6000 as f64) < 38.5)) { 1 } else { 0 }) }); l_g_GK_5799.seti(t2, t3); };
                x_5999 = x_5999 + 1;
            }
            y_6000 = y_6000 + 1;
        }
        x_5999 = 0;;
        'l4: while (x_5999 < 128) {
            'c4: {
                tp_6006 = ((35.2 - (6.0 * m::pow(self.f_vn_839_1(((x_5999 as f64) * 0.13), 3, 4), 1.4))) + (2.4 * self.f_fbm_840(((x_5999 as f64) * 0.6), 9.0, 6)));
                bt_6007 = (37.6 + (1.4 * self.f_fbm_840(((x_5999 as f64) * 0.4), 2.0, 9)));
                if ((self.f_vn_839_1(((x_5999 as f64) * 0.13), 3, 4) < 0.2) || ((x_5999 > 40) && ((x_5999 as f64) < (64.0 + (2.0 * self.f_vn_839_2(x_5999, 1, 2)))))) {
                    break 'c4;
                }
                y_6000 = i64f(m::round(tp_6006));;
                'l5: while ((y_6000 as f64) < bt_6007) {
                    'c5: {
                        d_6001 = (self.f_fbm_840(((x_5999 as f64) * 0.22), ((y_6000 as f64) * 0.5), 8) + (((y_6000 as f64) - tp_6006) * 0.05));;
                        if (d_6001 > 0.34) {
                            break 'c5;
                        }
                        let _ = self.g_ORC_5800.push([(x_5999 as f64), (y_6000 as f64), ((if (d_6001 > 0.1) { 1 } else { 0 }) as f64)]);
                    }
                    y_6000 = y_6000 + 1;
                }
                if ((x_5999 % 9) == 4) {
                    y_6000 = i64f(m::round(bt_6007));;
                    'l6: while (y_6000 < 40) {
                        let _ = self.g_ORC_5800.push([(x_5999 as f64), (y_6000 as f64), 2.0]);
                        y_6000 = y_6000 + 1;
                    }
                }
            }
            x_5999 = x_5999 + 1;
        }
    }

    fn f_anon_847(&self) {
        self.f_anon_848();
    }

    fn call2(&self, f_: u16) {
        match f_ {
            847 => { self.f_anon_847(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_860(&self) {
        let l_g_BKX_5825 = self.g_BKX_5825.sl();
        let l_g_BKY_5826 = self.g_BKY_5826.sl();
        let l_g_BKK_5827 = self.g_BKK_5827.sl();
        self.g_BK_5809.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut b_6073: Arr<f64> = b0_; let mut i_6074: i64 = b1_;         let mut ax_6075: f64 = f64::NAN;
        let mut ay_6076: f64 = f64::NAN;
        let mut al_6077: f64 = f64::NAN;
        let mut cx_6078: f64 = f64::NAN;
        let mut cy_6079: f64 = f64::NAN;
        let mut cl_6080: f64 = f64::NAN;
        ax_6075 = (54.0 - b_6073.get(0));
        ay_6076 = (31.0 - b_6073.get(1));
        al_6077 = { let t0 = m::sqrt(((ax_6075 * ax_6075) + (ay_6076 * ay_6076))); if tr(t0) { t0 } else { 1.0 } };
        cx_6078 = (67.0 - b_6073.get(0));
        cy_6079 = (7.0 - b_6073.get(1));
        cl_6080 = { let t1 = m::sqrt(((cx_6078 * cx_6078) + (cy_6079 * cy_6079))); if tr(t1) { t1 } else { 1.0 } };
        l_g_BKX_5825.set(i_6074, b_6073.get(0));;
        l_g_BKY_5826.set(i_6074, b_6073.get(1));;
        l_g_BKK_5827.set(i_6074, b_6073.get(5));;
        self.g_BKF_5828.put_arr(&(Arr::<f64>::of(vec![b_6073.get(2), b_6073.get(3), b_6073.get(4), b_6073.get(7), (ax_6075 / al_6077), (ay_6076 / al_6077), (cx_6078 / cl_6080), (cy_6079 / cl_6080), m::max(0.0, (1.05 - ((m::abs(ax_6075) + m::abs(ay_6076)) / 75.0)))])), ((i_6074 * 9) as f64));
 });
    }

    fn call3(&self, f_: u16) {
        match f_ {
            860 => { self.f_anon_860(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_862(&self) {
        let l_g_PH_5829 = self.g_PH_5829.sl();
        self.g_i9_5794.set(0.0);;
        'l1: while (self.g_i9_5794.get() < 8192.0) {
            self.g_x9_5795.set((self.g_i9_5794.get() % 128.0));;
            self.g_y9_5796.set((i64f(m::floor((self.g_i9_5794.get() / 128.0))) as f64));;
            { let t0 = self.g_i9_5794.get(); let t1 = (self.f_hs_831_0(((((i32f(self.g_x9_5795.get()) >> (1 & 31)) as f64) * 3.1) + (self.g_y9_5796.get() * 57.7))) / (if ((self.g_y9_5796.get() > 48.0) && (self.g_y9_5796.get() < 57.0)) { 0.6 } else { 0.34 })); l_g_PH_5829.setf(t0, t1); };
            self.g_i9_5794.set(self.g_i9_5794.get() + 1.0);
        }
    }

    fn call4(&self, f_: u16) {
        match f_ {
            862 => { self.f_anon_862(); },
            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_374: i64, y_375: i64, c_376: [f64; 3], a_377: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_378: i64 = 0;
        let mut x_2_6645: i64 = 0;
        let mut y_2_6646: i64 = 0;
        let mut c_2_6647: [f64; 3] = <[f64; 3]>::u();
        x_2_6645 = x_374;;
        y_2_6646 = y_375;;
        if (((((x_2_6645 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6645 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6646 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6646 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6647 = self.f_C_1(c_376);;
        i_378 = (((y_2_6646 * 128) + x_2_6645) * 3);
        if (a_377.is_nan() || (a_377 >= 1.0)) {
            l_g_fb_5.set(i_378, c_2_6647[0]);;
            l_g_fb_5.set((i_378 + 1), c_2_6647[1]);;
            l_g_fb_5.set((i_378 + 2), c_2_6647[2]);;
        } else {
            if (a_377 > 0.0) {
                l_g_fb_5.seti(i_378, (i32f((((l_g_fb_5.geti(i_378) as f64) + ((c_2_6647[0] - (l_g_fb_5.geti(i_378) as f64)) * a_377)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_378 + 1), (i32f((((l_g_fb_5.geti((i_378 + 1)) as f64) + ((c_2_6647[1] - (l_g_fb_5.geti((i_378 + 1)) as f64)) * a_377)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_378 + 2), (i32f((((l_g_fb_5.geti((i_378 + 2)) as f64) + ((c_2_6647[2] - (l_g_fb_5.geti((i_378 + 2)) as f64)) * a_377)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1323: i64, y_1324: i64, col_1325: [f64; 3], a_1326: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1326 = a_1326;
        let mut x_2_7042: i64 = 0;
        let mut y_2_7043: i64 = 0;
        x_2_7042 = x_1323;;
        y_2_7043 = y_1324;;
        if ((((x_2_7042 < 0) || (y_2_7043 < 0)) || (x_2_7042 >= 128)) || (y_2_7043 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7043 * 128) + x_2_7042)) != 0) {
            a_1326 = ((if a_1326.is_nan() { 1.0 } else { a_1326 }) * 0.5);;
        }
        self.f_px_20(x_2_7042, y_2_7043, col_1325, a_1326);
    }

    fn f_ebird_148(&self, x_1385: i64, y_1386: i64, up_1387: i64, col_1388: [f64; 3], a_1389: i64) {
        let mut d_1390: i64 = 0;
        d_1390 = (if (up_1387 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1385 - 2), (y_1386 + d_1390), col_1388, (a_1389 as f64));
        self.f_ep_141_0((x_1385 - 1), y_1386, col_1388, (a_1389 as f64));
        self.f_ep_141_0(x_1385, y_1386, col_1388, (a_1389 as f64));
        self.f_ep_141_0((x_1385 + 1), y_1386, col_1388, (a_1389 as f64));
        self.f_ep_141_0((x_1385 + 2), (y_1386 + d_1390), col_1388, (a_1389 as f64));
    }

    fn f_anon_930(&self, e_6590: &R<S1>) {
        let mut i_6591: i64 = 0;
        i_6591 = 0;
        'l1: while (i_6591 < 3) {
            self.f_ebird_148(i64f(m::round(((134.0 - (e_6590.p_.get() * 142.0)) + ((i_6591 * 7) as f64)))), i64f(m::round((((20.0 - (e_6590.p_.get() * 6.0)) + (m::sin((e_6590.p_.get() * 9.0)) * 2.0)) - (((i_6591 % 2) * 4) as f64)))), (i64f(m::floor(((e_6590.tt_.get() * 2.0) + ((i_6591 as f64) * 0.6)))) % 2), [88.0, 84.0, 140.0], 1);
            i_6591 = i_6591 + 1;
        }
    }

    fn call6(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            930 => { self.f_anon_930(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call7(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
