// Converted from the JS world "maplegorge" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("maplegorge.bin");
static BLOBS: [&[u8]; 44] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/43518ee4f8.bin"), include_bytes!("blobs/564b30b1b8.bin"), include_bytes!("blobs/0f09a6a1a9.bin"), include_bytes!("blobs/5172cff577.bin"), include_bytes!("blobs/079bf61dd1.bin"), include_bytes!("blobs/ad58e0b41a.bin"), include_bytes!("blobs/ff7eb013cc.bin"), include_bytes!("blobs/9c6338bb42.bin"), include_bytes!("blobs/b6fcdc6e95.bin"), include_bytes!("blobs/08179fa0c7.bin"), include_bytes!("blobs/b56c2b9a4c.bin"), include_bytes!("blobs/6013e7261d.bin"), include_bytes!("blobs/307f642cc9.bin"), include_bytes!("blobs/60a5468da6.bin"), include_bytes!("blobs/83acf90ce9.bin"), include_bytes!("blobs/b7187e7b9f.bin"), include_bytes!("blobs/0a3d9ff868.bin"), include_bytes!("blobs/26b0067767.bin"), include_bytes!("blobs/b66bc0dab7.bin"), include_bytes!("blobs/26777bc517.bin"), include_bytes!("blobs/931c227203.bin"), include_bytes!("blobs/00027c9ddb.bin"), include_bytes!("blobs/62b0f1bd33.bin"), include_bytes!("blobs/220c8994b7.bin"), include_bytes!("blobs/eee57e2913.bin"), include_bytes!("blobs/46c64097f1.bin"), include_bytes!("blobs/a700dd69eb.bin"), include_bytes!("blobs/550afd3241.bin"), include_bytes!("blobs/d6e736265e.bin"), include_bytes!("blobs/f4aa2cb3de.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("egrets", 900.0, 12.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    mgv_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), mgv_: Ld::ld(r) } } }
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
    /// kd th tk ck t bt wr bow sun moon lamp sn ice pile W fl lvl rush froth sway cx cs lt wt bt2 ft ed fz f0 fn fa fk nb pk pp now ga gz gp gq gn rf da dz dx dy dk sa sp sz ra sk
    d: [Cell<f64>; 52],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    g_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    mv_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    pw_: JC<Ta<f64>>,
    plk_: JC<Arr<f64>>,
    plate_: JC<Ta<u8>>,
    K_: JC<R<S17>>,
    rl_: JC<Arr<Arr<f64>>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    ps_: JC<Ta<f64>>,
    sfr_: JC<R<S18>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), mv_: Ld::ld(r), hv_: Ld::ld(r), pw_: Ld::ld(r), plk_: Ld::ld(r), plate_: Ld::ld(r), K_: Ld::ld(r), rl_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), ps_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 52] = [Sym(255), Sym(256), Sym(257), Sym(258), Sym(118), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(146), Sym(138), Sym(139), Sym(140), Sym(89), Sym(141), Sym(142), Sym(144), Sym(145), Sym(143), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 255 => Some(0), 256 => Some(1), 257 => Some(2), 258 => Some(3), 118 => Some(4), 259 => Some(5), 260 => Some(6), 261 => Some(7), 262 => Some(8), 263 => Some(9), 146 => Some(10), 138 => Some(11), 139 => Some(12), 140 => Some(13), 89 => Some(14), 141 => Some(15), 142 => Some(16), 144 => Some(17), 145 => Some(18), 143 => Some(19), 264 => Some(20), 265 => Some(21), 266 => Some(22), 267 => Some(23), 268 => Some(24), 269 => Some(25), 270 => Some(26), 271 => Some(27), 272 => Some(28), 273 => Some(29), 274 => Some(30), 275 => Some(31), 276 => Some(32), 277 => Some(33), 278 => Some(34), 279 => Some(35), 280 => Some(36), 281 => Some(37), 282 => Some(38), 283 => Some(39), 284 => Some(40), 285 => Some(41), 286 => Some(42), 287 => Some(43), 288 => Some(44), 289 => Some(45), 290 => Some(46), 291 => Some(47), 292 => Some(48), 293 => Some(49), 294 => Some(50), 295 => Some(51), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S29>>,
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
static K_S16: [Sym; 12] = [Sym(136), Sym(296), Sym(297), Sym(137), Sym(298), Sym(133), Sym(299), Sym(158), Sym(159), Sym(135), Sym(300), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 296 => Some(1), 297 => Some(2), 137 => Some(3), 298 => Some(4), 133 => Some(5), 299 => Some(6), 158 => Some(7), 159 => Some(8), 135 => Some(9), 300 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    c_: Cell<f64>,
    u_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { c_: Ld::ld(r), u_: Ld::ld(r) } } }
pub struct S18 {
    m_: JC<R<S20>>,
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S19 {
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
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S20 {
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
    en_: JC<Arr<R<S21>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S21 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S22 {
    /// ik lo sn s0 s1 s2 s3 r0 r1 r2 ss l0 l1 a2 a1 g1 fo a0 g0 g2 w0 w1 w2 b1 b0 t0 t1 t2
    d: [JC<Arr<f64>>; 28],
    x: Extra<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 28] = [Sym(208), Sym(209), Sym(138), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(210), Sym(201), Sym(202), Sym(193), Sym(192), Sym(195), Sym(200), Sym(191), Sym(194), Sym(196), Sym(197), Sym(198), Sym(199), Sym(204), Sym(203), Sym(205), Sym(206), Sym(207)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 208 => Some(0), 209 => Some(1), 138 => Some(2), 184 => Some(3), 185 => Some(4), 186 => Some(5), 187 => Some(6), 188 => Some(7), 189 => Some(8), 190 => Some(9), 210 => Some(10), 201 => Some(11), 202 => Some(12), 193 => Some(13), 192 => Some(14), 195 => Some(15), 200 => Some(16), 191 => Some(17), 194 => Some(18), 196 => Some(19), 197 => Some(20), 198 => Some(21), 199 => Some(22), 204 => Some(23), 203 => Some(24), 205 => Some(25), 206 => Some(26), 207 => Some(27), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S24 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    w_: Cell<f64>,
    fam_: Cell<f64>,
    ph_: Cell<f64>,
    fx_: Cell<f64>,
    a_: JC<Ta<f64>>,
    bk_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), w_: Ld::ld(r), fam_: Ld::ld(r), ph_: Ld::ld(r), fx_: Ld::ld(r), a_: Ld::ld(r), bk_: Ld::ld(r) } } }
pub struct S26 {
    /// wd pa fr bn un fl po st su t0 t1 t2 rd
    d: [JC<Arr<f64>>; 13],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 13] = [Sym(211), Sym(212), Sym(213), Sym(216), Sym(214), Sym(141), Sym(215), Sym(218), Sym(217), Sym(205), Sym(206), Sym(207), Sym(219)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 211 => Some(0), 212 => Some(1), 213 => Some(2), 216 => Some(3), 214 => Some(4), 141 => Some(5), 215 => Some(6), 218 => Some(7), 217 => Some(8), 205 => Some(9), 206 => Some(10), 207 => Some(11), 219 => Some(12), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S28 {
    /// n u U o W k h e
    d: [Cell<[f64; 3]>; 8],
    x: Extra<[f64; 3]>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 8] = [Sym(112), Sym(119), Sym(87), Sym(113), Sym(89), Sym(109), Sym(106), Sym(103)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 112 => Some(0), 119 => Some(1), 87 => Some(2), 113 => Some(3), 89 => Some(4), 109 => Some(5), 106 => Some(6), 103 => Some(7), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 {  } } }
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
    g___c_312: R<S9>,
    g___skip_314: Cell<bool>,
    g___dur_315: Cell<f64>,
    g___evd_316: Arr<R<S10>>,
    g_DATA_3702: Arr<R<S4>>,
    g_MAPS_3707: Arr<R<S3>>,
    g_NZ_3708: Ta<f32>,
    g_C64_3709: Sym,
    g_RAMP_3711: Arr<Arr<[f64; 3]>>,
    g_GAP_3712: Arr<f64>,
    g_BLT_3713: Arr<f64>,
    g_PUL_3714: Arr<Arr<[f64; 2]>>,
    g_PH_4947: Ta<f32>,
    g_AM_4948: Ta<f32>,
    g_BEND_4950: Ta<f32>,
    g_NZ_4951: Ta<f32>,
    g_x_5141: Cell<i64>,
    g_y_5142: Cell<i64>,
    g_i_5143: Cell<i64>,
    g_v_5145: Cell<f64>,
    g_TB_5777: Ta<f32>,
    g_TM_5778: Ta<u8>,
    g_ton_5779: Cell<i64>,
    g_bx0_5780: Cell<f64>,
    g_bx1_5781: Cell<f64>,
    g_by0_5782: Cell<f64>,
    g_by1_5783: Cell<f64>,
    g_GM_5790: NMap<Ta<f32>>,
    g_PN_5795: Arr<Sym>,
    g_PAL_5796: Arr<Arr<Arr<[f64; 3]>>>,
    g_CX_5807: Arr<f64>,
    g_HWD_5808: Arr<f64>,
    g_REG_5809: Ta<u8>,
    g_TD_5810: Ta<u8>,
    g_TG_5811: Ta<u8>,
    g_RIM_5812: Ta<f32>,
    g_SNW_5813: Ta<f32>,
    g_NZ_5814: Ta<f32>,
    g_LAND_5815: Ta<i32>,
    g_LCUT_5816: [f64; 5],
    g_RUN_5817: Arr<f64>,
    g_LIT_5818: Ta<u8>,
    g_GR_5819: Ta<f32>,
    g_WN_5820: Arr<f64>,
    g_WU_5821: Arr<f64>,
    g_WV_5822: Arr<f64>,
    g_WB_5823: Arr<f64>,
    g_WE_5824: Arr<f64>,
    g_WK_5825: Arr<f64>,
    g_WP_5826: Arr<f64>,
    g_WS_5827: Arr<f64>,
    g_WM_5828: Arr<f64>,
    g_NT_5829: Ta<f32>,
    g_ROCKS_5830: Arr<[f64; 4]>,
    g_RK_5831: Arr<[f64; 4]>,
    g_BN_5832: Ta<f32>,
    g_PADS_5833: Arr<R<S25>>,
    g_HB_5834: Arr<R<S27>>,
    g_HR_5835: Arr<R<S27>>,
    g_TRUNK_5837: Arr<[f64; 3]>,
    g_SPRAY_5838: Arr<[f64; 4]>,
    g_LEAF_5839: Arr<Sym>,
    g_s_5842: JC<R<S8>>,
    g_P_5843: JC<R<S22>>,
    g_t_5844: Cell<f64>,
    g_dt_5845: Cell<f64>,
    g_w_5846: JC<Ta<f64>>,
    g_r_5847: JC<Ta<f64>>,
    g_wd_5848: Cell<f64>,
    g_wu_5849: Cell<f64>,
    g_wn_5850: Cell<f64>,
    g_T3_5851: Cell<f64>,
    g_pg_5852: Cell<f64>,
    g_ik_5853: JC<Arr<f64>>,
    g_low_5854: JC<Arr<f64>>,
    g_snow_5855: JC<Arr<f64>>,
    g_GL_5856: JC<Arr<R<S23>>>,
    g_bg_5857: JC<Arr<[f64; 3]>>,
    g_stp_5858: Cell<i64>,
    g_toneInk_5859: Cell<[f64; 3]>,
    g_toneA_5860: Cell<f64>,
    g_sunV_5861: Cell<f64>,
    g_moonV_5862: Cell<f64>,
    g_dark_5863: Cell<f64>,
    g_WHITE_5864: [f64; 3],
    g_FIRE_5865: [f64; 3],
    g_LAMP_5866: [f64; 3],
    g_MOON_5867: Arr<f64>,
    g_WIND_5868: Arr<f64>,
    g_LEVEL_5869: Arr<f64>,
    g_RUSH_5870: Arr<f64>,
    g_FROTH_5871: Arr<f64>,
    g_CP1_5883: Arr<[f64; 3]>,
    g_CP2_5884: Arr<[f64; 3]>,
    g_CH1_5885: Arr<[f64; 3]>,
    g_TC_5897: Arr<Arr<[f64; 3]>>,
    g_GRD_5899: Ta<f32>,
    g_RC_5903: Ta<f32>,
    g_FK_5907: Arr<Arr<Arr<f64>>>,
    g_SPT_5922: Arr<[f64; 5]>,
    g_ZM_5924: R<S28>,
    g_KF_5926: Arr<Arr<Sym>>,
    g_KW_5927: Arr<Arr<Sym>>,
    g_NOFISH_5928: Arr<f64>,
    g_L5_5931: Arr<Arr<Sym>>,
    g_EDDY_5932: [f64; 2],
    g_E0_5934: [f64; 1],
    g_MB_5953: Arr<Arr<[f64; 5]>>,
    g_SV_5955: Ta<f32>,
    g_SLIDE_5961: [f64; 6],
    g_SWAY_5962: Arr<f64>,
    g_GUSTY_5963: Arr<f64>,
    g_x_6062: Cell<i64>,
    g_y_6063: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "maplegorge";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___c_312: Ld::ld(r), g___skip_314: Ld::ld(r), g___dur_315: Ld::ld(r), g___evd_316: Ld::ld(r), g_DATA_3702: Ld::ld(r), g_MAPS_3707: Ld::ld(r), g_NZ_3708: Ld::ld(r), g_C64_3709: Ld::ld(r), g_RAMP_3711: Ld::ld(r), g_GAP_3712: Ld::ld(r), g_BLT_3713: Ld::ld(r), g_PUL_3714: Ld::ld(r), g_PH_4947: Ld::ld(r), g_AM_4948: Ld::ld(r), g_BEND_4950: Ld::ld(r), g_NZ_4951: Ld::ld(r), g_x_5141: Ld::ld(r), g_y_5142: Ld::ld(r), g_i_5143: Ld::ld(r), g_v_5145: Ld::ld(r), g_TB_5777: Ld::ld(r), g_TM_5778: Ld::ld(r), g_ton_5779: Ld::ld(r), g_bx0_5780: Ld::ld(r), g_bx1_5781: Ld::ld(r), g_by0_5782: Ld::ld(r), g_by1_5783: Ld::ld(r), g_GM_5790: Ld::ld(r), g_PN_5795: Ld::ld(r), g_PAL_5796: Ld::ld(r), g_CX_5807: Ld::ld(r), g_HWD_5808: Ld::ld(r), g_REG_5809: Ld::ld(r), g_TD_5810: Ld::ld(r), g_TG_5811: Ld::ld(r), g_RIM_5812: Ld::ld(r), g_SNW_5813: Ld::ld(r), g_NZ_5814: Ld::ld(r), g_LAND_5815: Ld::ld(r), g_LCUT_5816: Ld::ld(r), g_RUN_5817: Ld::ld(r), g_LIT_5818: Ld::ld(r), g_GR_5819: Ld::ld(r), g_WN_5820: Ld::ld(r), g_WU_5821: Ld::ld(r), g_WV_5822: Ld::ld(r), g_WB_5823: Ld::ld(r), g_WE_5824: Ld::ld(r), g_WK_5825: Ld::ld(r), g_WP_5826: Ld::ld(r), g_WS_5827: Ld::ld(r), g_WM_5828: Ld::ld(r), g_NT_5829: Ld::ld(r), g_ROCKS_5830: Ld::ld(r), g_RK_5831: Ld::ld(r), g_BN_5832: Ld::ld(r), g_PADS_5833: Ld::ld(r), g_HB_5834: Ld::ld(r), g_HR_5835: Ld::ld(r), g_TRUNK_5837: Ld::ld(r), g_SPRAY_5838: Ld::ld(r), g_LEAF_5839: Ld::ld(r), g_s_5842: Ld::ld(r), g_P_5843: Ld::ld(r), g_t_5844: Ld::ld(r), g_dt_5845: Ld::ld(r), g_w_5846: Ld::ld(r), g_r_5847: Ld::ld(r), g_wd_5848: Ld::ld(r), g_wu_5849: Ld::ld(r), g_wn_5850: Ld::ld(r), g_T3_5851: Ld::ld(r), g_pg_5852: Ld::ld(r), g_ik_5853: Ld::ld(r), g_low_5854: Ld::ld(r), g_snow_5855: Ld::ld(r), g_GL_5856: Ld::ld(r), g_bg_5857: Ld::ld(r), g_stp_5858: Ld::ld(r), g_toneInk_5859: Ld::ld(r), g_toneA_5860: Ld::ld(r), g_sunV_5861: Ld::ld(r), g_moonV_5862: Ld::ld(r), g_dark_5863: Ld::ld(r), g_WHITE_5864: Ld::ld(r), g_FIRE_5865: Ld::ld(r), g_LAMP_5866: Ld::ld(r), g_MOON_5867: Ld::ld(r), g_WIND_5868: Ld::ld(r), g_LEVEL_5869: Ld::ld(r), g_RUSH_5870: Ld::ld(r), g_FROTH_5871: Ld::ld(r), g_CP1_5883: Ld::ld(r), g_CP2_5884: Ld::ld(r), g_CH1_5885: Ld::ld(r), g_TC_5897: Ld::ld(r), g_GRD_5899: Ld::ld(r), g_RC_5903: Ld::ld(r), g_FK_5907: Ld::ld(r), g_SPT_5922: Ld::ld(r), g_ZM_5924: Ld::ld(r), g_KF_5926: Ld::ld(r), g_KW_5927: Ld::ld(r), g_NOFISH_5928: Ld::ld(r), g_L5_5931: Ld::ld(r), g_EDDY_5932: Ld::ld(r), g_E0_5934: Ld::ld(r), g_MB_5953: Ld::ld(r), g_SV_5955: Ld::ld(r), g_SLIDE_5961: Ld::ld(r), g_SWAY_5962: Ld::ld(r), g_GUSTY_5963: Ld::ld(r), g_x_6062: Ld::ld(r), g_y_6063: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_314.get(), self.g___dur_315.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_948(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_947(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
    }

    fn f_bit_593(&self, c_3774: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut q_3775: i64 = 0;
        let mut b_3776: i64 = 0;
        let mut r_3777: i64 = 0;
        q_3775 = P_3764.geti(c_3774);
        b_3776 = (i64f(m::floor(((rng_3761.get() as f64) / 2048.0))) * q_3775);
        if (code_3762.get() < (b_3776 as f64)) {
            rng_3761.set(b_3776);;
            P_3764.seti(c_3774, (q_3775 + (i32i((2048 - q_3775)) >> (4 & 31))));;
            r_3777 = 0;;
        } else {
            code_3762.set((code_3762.get() - (b_3776 as f64)));;
            rng_3761.set((rng_3761.get() - b_3776));;
            P_3764.seti(c_3774, (q_3775 - (i32i(q_3775) >> (4 & 31))));;
            r_3777 = 1;;
        }
        'l1: while (rng_3761.get() < 16777216) {
            rng_3761.set((rng_3761.get() * 256));;
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3777;
    }

    fn f_sym_594(&self, c_3778: i64, n_3779: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut m_3780: i64 = 0;
        let mut i_3781: i64 = 0;
        m_3780 = 1;
        i_3781 = 0;;
        'l1: while (i_3781 < n_3779) {
            m_3780 = (i32i(i32i(i32i(m_3780) << (1 & 31))) | i32i(self.f_bit_593((c_3778 + m_3780), &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763)));;
            i_3781 = i_3781 + 1;
        }
        return (m_3780 - i32i(i32i(1) << (n_3779 & 31)));
    }

    fn f_open_592(&self, n_3752: f64) -> R<S3> {
        let mut s_3753: Sym = Sym(0);
        let mut L_3754: NMap<f64> = <NMap<f64>>::u();
        let mut i_3755: i64 = 0;
        let mut x_3756: i64 = 0;
        let mut y_3757: i64 = 0;
        let mut B_3758: Arr<f64> = <Arr<f64>>::u();
        let mut v_3759: i64 = 0;
        let mut k_3760: i64 = 0;
        let rng_3761 = Cell::new(0);
        let code_3762 = Cell::new(f64::NAN);
        let at_3763 = Cell::new(0);
        let mut P_3764: Ta<u16> = <Ta<u16>>::u();
        let mut A_3765: Ta<u8> = <Ta<u8>>::u();
        let mut H_3766: Ta<u8> = <Ta<u8>>::u();
        let mut U_3767: Ta<u8> = <Ta<u8>>::u();
        let mut l_3768: i64 = 0;
        let mut u_3769: i64 = 0;
        let mut p_3770: i64 = 0;
        let mut a_3771: i64 = 0;
        let mut k_2_7912: i64 = 0;
        let mut k_3_7913: i64 = 0;
        let mut k_4_7914: i64 = 0;
        let mut i_2_7915: i64 = 0;
        let mut i_3_7916: i64 = 0;
        let mut i_4_7917: i64 = 0;
        let mut p_2_7922: i64 = 0;
        if self.g_MAPS_3707.getf(n_3752).some() {
            return self.g_MAPS_3707.getf(n_3752);
        }
        s_3753 = self.g_DATA_3702.atf(n_3752).b_.get();
        L_3754 = <NMap<f64>>::of();
        B_3758 = Arr::<f64>::of(vec![]);
        v_3759 = 0;
        k_3760 = 0;
        rng_3761.set(4294967295);
        code_3762.set(0.0);
        at_3763.set(1);
        P_3764 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3765 = Ta::<u8>::new(((148 * 40) as f64));
        H_3766 = Ta::<u8>::new(((148 * 40) as f64));
        U_3767 = Ta::<u8>::new(((148 * 40) as f64));
        i_3755 = 0;;
        'l1: while (i_3755 < 64) {
            L_3754.set((self.st.char_at(self.g_C64_3709, (i_3755 as f64)).0 as f64), (i_3755 as f64));;
            i_3755 = i_3755 + 1;
        }
        i_2_7915 = 0;;
        'l2: while (i_2_7915 < self.st.len(s_3753)) {
            v_3759 = (i32i(i32i(i32i(v_3759) << (6 & 31))) | i32f(L_3754.get((self.st.char_at(s_3753, (i_2_7915 as f64)).0 as f64))));;
            k_3760 = (k_3760 + 6);;
            if (k_3760 >= 8) {
                k_3760 = (k_3760 - 8);;
                let _ = B_3758.push(((i32i((i32i(v_3759) >> (k_3760 & 31))) & i32i(255)) as f64));
                v_3759 = (i32i(v_3759) & i32i((i32i(i32i(1) << (k_3760 & 31)) - 1)));;
            }
            i_2_7915 = i_2_7915 + 1;
        }
        i_3_7916 = 0;;
        'l3: while (i_3_7916 < 4) {
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7916 = i_3_7916 + 1;
        }
        y_3757 = 0;;
        'l4: while (y_3757 < 40) {
            x_3756 = 0;;
            'l5: while (x_3756 < 148) {
                'c5: {
                    i_4_7917 = ((y_3757 * 148) + x_3756);;
                    l_3768 = (if (x_3756 != 0) { (i_4_7917 - 1) } else { (-1) });;
                    u_3769 = (if (y_3757 != 0) { (i_4_7917 - 148) } else { (-1) });;
                    a_3771 = { let t1 = i_4_7917; let t2 = self.f_sym_594((((((if (l_3768 < 0) { 0 } else { A_3765.geti(l_3768) }) * 16) + ((if (u_3769 < 0) { 0 } else { A_3765.geti(u_3769) }) * 4)) + (if ((u_3769 < 0) || (x_3756 == (148 - 1))) { 0 } else { A_3765.geti((u_3769 + 1)) })) * 4), 2, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); A_3765.seti(t1, t2); t2 };;
                    if !(a_3771 != 0) {
                        if (l_3768 >= 0) {
                            H_3766.seti(i_4_7917, H_3766.geti(l_3768));;
                            U_3767.seti(i_4_7917, U_3767.geti(l_3768));;
                        }
                        break 'c5;
                    }
                    p_3770 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { H_3766.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { H_3766.geti(l_3768) } else { (i32i(((H_3766.geti(l_3768) + H_3766.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    k_2_7912 = (if ((l_3768 < 0) || (u_3769 < 0)) { 0 } else { 3.min((H_3766.geti(l_3768) - H_3766.geti(u_3769)).abs()) });;
                    { let t3 = i_4_7917; let t4 = self.f_sym_594((1024 + (((p_3770 * 4) + k_2_7912) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); H_3766.seti(t3, t4); };
                    k_3_7913 = (H_3766.geti(i_4_7917) - p_3770);;
                    k_4_7914 = (if (k_3_7913 < (-1)) { 0 } else { (if (k_3_7913 < 0) { 1 } else { (if (k_3_7913 == 0) { 2 } else { (if (k_3_7913 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7922 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { U_3767.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { U_3767.geti(l_3768) } else { (i32i(((U_3767.geti(l_3768) + U_3767.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7917; let t6 = self.f_sym_594((4096 + (((p_2_7922 * 5) + k_4_7914) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); U_3767.seti(t5, t6); };
                }
                x_3756 = x_3756 + 1;
            }
            y_3757 = y_3757 + 1;
        }
        return { let t7 = n_3752; let t8 = R::new(S3 { A_: JC::new(A_3765.clone()), H_: JC::new(H_3766.clone()), U_: JC::new(U_3767.clone()) }); self.g_MAPS_3707.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4016: i64 = 0;
        i_4016 = 0;
        'l1: while (i_4016 < 11) {
            let _ = self.f_open_592((i_4016 as f64));
            i_4016 = i_4016 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1426: &R<S0>, c_1427: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1426.clone()), tod_: Cell::new(o_1426.tod_.get()), day_: Cell::new((o_1426.tod_.get() == Sym(130))), dusk_: Cell::new((o_1426.tod_.get() == Sym(131))), night_: Cell::new((o_1426.tod_.get() == Sym(132))), wx_: Cell::new(o_1426.wx_.get()), wind_: Cell::new(o_1426.wind_.get()), haze_: Cell::new(o_1426.haze_.get()), lights_: Cell::new(o_1426.lights_.get()), rain_: Cell::new(((o_1426.wx_.get() == Sym(133)) || (o_1426.wx_.get() == Sym(134)))), snow_: Cell::new((o_1426.wx_.get() == Sym(135))), storm_: Cell::new((o_1426.wx_.get() == Sym(134))), clear_: Cell::new((o_1426.wx_.get() == Sym(136))), t_: Cell::new(c_1427.t_.get()), dt_: Cell::new({ let t0 = c_1427.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1426.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_368: i64, y_369: i64, w_370: i64, h_371: i64) {
        self.g_clip_6.x0_.set((0.max(x_368) as f64));;
        self.g_clip_6.y0_.set((0.max(y_369) as f64));;
        self.g_clip_6.x1_.set((128.min((x_368 + w_370)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_369 + h_371)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_323: f64, a_324: i64, b_325: i64) -> f64 {
        return (if (v_323 < (a_324 as f64)) { (a_324 as f64) } else { (if (v_323 > (b_325 as f64)) { (b_325 as f64) } else { v_323 }) });
    }

    fn f_C_1(&self, h_320: [f64; 3]) -> [f64; 3] {
        let mut c_321: f64 = f64::NAN;
        let mut v_322: f64 = f64::NAN;
        return h_320;
    }

    fn f_lin9_6(&self, v_334: f64) -> f64 {
        let mut v_334 = v_334;
        v_334 = (v_334 / 255.0);;
        return (if (v_334 <= 0.04045) { (v_334 / 12.92) } else { m::pow(((v_334 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_340: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_340 >= 0.0) && (v_340 <= 255.0)) && (v_340 == (i64f(m::floor(v_340)) as f64))) { l_g_LIN9_17.getf(v_340) } else { self.f_lin9_6(v_340) });
    }

    fn f_toLab_11(&self, c_344: [f64; 3]) -> [f64; 3] {
        let mut r_345: f64 = f64::NAN;
        let mut g_346: f64 = f64::NAN;
        let mut b_347: f64 = f64::NAN;
        let mut l_348: f64 = f64::NAN;
        let mut m_349: f64 = f64::NAN;
        let mut s_350: f64 = f64::NAN;
        let mut c_2_6766: [f64; 3] = <[f64; 3]>::u();
        c_2_6766 = self.f_C_1(c_344);;
        r_345 = self.f_lin_9(c_2_6766[0]);
        g_346 = self.f_lin_9(c_2_6766[1]);
        b_347 = self.f_lin_9(c_2_6766[2]);
        l_348 = m::cbrt((((0.4122214708 * r_345) + (0.5363325363 * g_346)) + (0.0514459929 * b_347)));
        m_349 = m::cbrt((((0.2119034982 * r_345) + (0.6806995451 * g_346)) + (0.1073969566 * b_347)));
        s_350 = m::cbrt((((0.0883024619 * r_345) + (0.2817188376 * g_346)) + (0.6299787005 * b_347)));
        return [(((0.2104542553 * l_348) + (0.793617785 * m_349)) - (0.0040720468 * s_350)), (((1.9779984951 * l_348) - (2.428592205 * m_349)) + (0.4505937099 * s_350)), (((0.0259040371 * l_348) + (0.7827717662 * m_349)) - (0.808675766 * s_350))];
    }

    fn f_labOf_13(&self, h_355: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_355);
    }

    fn f_dlin_10(&self, v_341: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_342: i64 = 0;
        let mut i_343: i64 = 0;
        a_342 = 0;
        i_343 = 128;;
        'l1: while (i_343 >= 1) {
            if (v_341 >= l_g_DLI9_18.get(((a_342 + i_343) - 1))) {
                a_342 = (a_342 + i_343);;
            }
            i_343 = (i32i(i_343) >> (1 & 31));;
        }
        return a_342;
    }

    fn f_fromLab_12(&self, L_351: [f64; 3]) -> [f64; 3] {
        let mut l_352: f64 = f64::NAN;
        let mut m_353: f64 = f64::NAN;
        let mut s_354: f64 = f64::NAN;
        let mut l_2_6767: f64 = f64::NAN;
        let mut m_2_6768: f64 = f64::NAN;
        let mut s_2_6769: f64 = f64::NAN;
        l_352 = ((L_351[0] + (0.3963377774 * L_351[1])) + (0.2158037573 * L_351[2]));
        m_353 = ((L_351[0] - (0.1055613458 * L_351[1])) - (0.0638541728 * L_351[2]));
        s_354 = ((L_351[0] - (0.0894841775 * L_351[1])) - (1.291485548 * L_351[2]));
        l_2_6767 = ((l_352 * l_352) * l_352);;
        m_2_6768 = ((m_353 * m_353) * m_353);;
        s_2_6769 = ((s_354 * s_354) * s_354);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6767) - (3.3077115913 * m_2_6768)) + (0.2309699292 * s_2_6769))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6767) + (2.6097574011 * m_2_6768)) - (0.3413193965 * s_2_6769))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6767) - (0.7034186147 * m_2_6768)) + (1.707614701 * s_2_6769))) as f64)];
    }

    fn f_mixLab_14(&self, a_356: [f64; 3], b_357: [f64; 3], t_358: f64) -> [f64; 3] {
        let mut A_359: [f64; 3] = <[f64; 3]>::u();
        let mut B_360: [f64; 3] = <[f64; 3]>::u();
        A_359 = self.f_labOf_13(a_356);
        B_360 = self.f_labOf_13(b_357);
        return self.f_fromLab_12([(A_359[0] + ((B_360[0] - A_359[0]) * t_358)), (A_359[1] + ((B_360[1] - A_359[1]) * t_358)), (A_359[2] + ((B_360[2] - A_359[2]) * t_358))]);
    }

    fn f_skyAt_75(&self, el_720: f64) -> Arr<[f64; 3]> {
        let mut k_721: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_722: i64 = 0;
        let mut t_723: f64 = f64::NAN;
        k_721 = self.g_SKY_KEYS_85.clone();
        if (el_720 <= k_721.at(0).e_.get()) {
            return k_721.at(0).c_.get();
        }
        if (el_720 >= k_721.at((k_721.len() - 1)).e_.get()) {
            return k_721.at((k_721.len() - 1)).c_.get();
        }
        i_722 = 1;;
        'l1: while (i_722 < k_721.len()) {
            if (el_720 <= k_721.at(i_722).e_.get()) {
                t_723 = ((el_720 - k_721.at((i_722 - 1)).e_.get()) / (k_721.at(i_722).e_.get() - k_721.at((i_722 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_724: f64 = b0_;         return self.f_mixLab_14(k_721.at((i_722 - 1)).c_.r().getf(n_724), k_721.at(i_722).c_.r().getf(n_724), t_723);
 });
            }
            i_722 = i_722 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_818: &R<S9>, o_819: &R<S0>) -> R<S12> {
        let mut s_820: R<S7> = <R<S7>>::u();
        let mut T_821: R<S13> = <R<S13>>::u();
        let mut dt_822: f64 = f64::NAN;
        let mut t_823: f64 = f64::NAN;
        let mut storm_824: bool = false;
        let mut kk_825: f64 = f64::NAN;
        let mut wf_826: f64 = f64::NAN;
        let mut el_827: f64 = f64::NAN;
        s_820 = c_818.st_.r().wk_.get();
        if !s_820.clone().some() {
            s_820 = { let t0 = c_818.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_819.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_819.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_819.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_821 = { let t2 = self.g_TOD_84.dg(o_819.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_822 = m::min(0.1, { let t3 = c_818.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_823 = c_818.t_.get();
        storm_824 = (o_819.wx_.get() == Sym(134));
        if (s_820.el_.get().is_nan()) {
            s_820.el_.set(T_821.el_.get());;
            s_820.bx_.set(T_821.bx_.get());;
            s_820.by_.set(T_821.by_.get());;
        }
        kk_825 = (1.0 - m::exp(((-dt_822) * 1.3)));
        {  let t4 = s_820.el_.get(); let t5 = (t4 + ((T_821.el_.get() - s_820.el_.get()) * kk_825)); s_820.el_.set(t5);  };
        {  let t6 = s_820.bx_.get(); let t7 = (t6 + ((T_821.bx_.get() - s_820.bx_.get()) * kk_825)); s_820.bx_.set(t7);  };
        {  let t8 = s_820.by_.get(); let t9 = (t8 + ((T_821.by_.get() - s_820.by_.get()) * kk_825)); s_820.by_.set(t9);  };
        {  let t10 = s_820.wind_.get(); let t11 = (t10 + ((o_819.wind_.get() - s_820.wind_.get()) * (1.0 - m::exp(((-dt_822) * 0.8))))); s_820.wind_.set(t11);  };
        wf_826 = (s_820.wind_.get() / 40.0);
        {  let t12 = s_820.dr_.get(); let t13 = (t12 + (dt_822 * (0.9 + (s_820.wind_.get() * 0.35)))); s_820.dr_.set(t13);  };
        {  let t14 = s_820.sw_.get(); let t15 = (t14 + (dt_822 * (0.7 + (wf_826 * 3.0)))); s_820.sw_.set(t15);  };
        if (storm_824 && (self.rng.next() < (dt_822 * 0.45))) {
            s_820.fl_.set(1.0);;
            s_820.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_820.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_820.fl_.set(m::max(0.0, (s_820.fl_.get() - (dt_822 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_820.sa_.get() + (dt_822 * (if (o_819.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_819.wx_.get() == Sym(133)) || storm_824) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_820.sa_.set(t16); };
        el_827 = s_820.el_.get();
        return { let t17: f64 = t_823; let t18: f64 = dt_822; let t19: R<S7> = s_820.clone(); let t20: f64 = el_827; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_827); let t22: f64 = self.f_clamp_2(((el_827 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_820.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_820.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_827 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_827) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_827 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_820.wind_.get(); let t29: f64 = wf_826; let t30: f64 = s_820.dr_.get(); let t31: f64 = s_820.sw_.get(); let t32: f64 = s_820.fl_.get(); let t33: Sym = o_819.wx_.get(); let t34: bool = ((o_819.wx_.get() == Sym(133)) || storm_824); let t35: bool = (o_819.wx_.get() == Sym(135)); let t36: bool = storm_824; let t37: bool = (o_819.wx_.get() != Sym(136)); let t38: bool = o_819.lights_.get(); let t39: f64 = o_819.haze_.get(); let t40: Sym = o_819.future_.get(); let t41: f64 = s_820.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_939(&self, n_6690: f64) -> Ta<f64> {
        let mut o_6691: Ta<f64> = <Ta<f64>>::u();
        o_6691 = Ta::<f64>::new(12.0);
        o_6691.setif(n_6690, 1);;
        return o_6691.clone();
    }

    fn f_hs_831_0(&self, n_5976: f64) -> f64 {
        let mut n_2_8936: f64 = f64::NAN;
        n_2_8936 = (m::sin(((n_5976 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8936 - (i64f(m::floor(n_2_8936)) as f64));
    }

    fn f_clamp_828_0(&self, v_5966: f64, a_5967: i64, b_5968: i64) -> f64 {
        return (if (v_5966 < (a_5967 as f64)) { (a_5967 as f64) } else { (if (v_5966 > (b_5968 as f64)) { (b_5968 as f64) } else { v_5966 }) });
    }

    fn f_lerp_829_0(&self, a_5969: f64, b_5970: f64, t_5971: f64) -> f64 {
        return (a_5969 + ((b_5970 - a_5969) * t_5971));
    }

    fn f_along_835(&self, A_5988: &Arr<f64>, y_5989: f64) -> f64 {
        let mut i_5990: i64 = 0;
        i_5990 = 0;
        'l1: while (i_5990 < (A_5988.len() - 2)) {
            if (y_5989 < A_5988.get((i_5990 + 2))) {
                return self.f_lerp_829_0(A_5988.get((i_5990 + 1)), A_5988.get((i_5990 + 3)), self.f_clamp_828_0(((y_5989 - A_5988.get(i_5990)) / (A_5988.get((i_5990 + 2)) - A_5988.get(i_5990))), 0, 1));
            }
            i_5990 = (i_5990 + 2);;
        }
        return A_5988.get((A_5988.len() - 1));
    }

    fn f_vel_849(&self, x_6056: f64, y_6057: f64) -> [f64; 2] {
        let mut v_6058: f64 = f64::NAN;
        let mut a_6059: f64 = f64::NAN;
        let mut b_6060: f64 = f64::NAN;
        let mut k_6061: f64 = f64::NAN;
        v_6058 = ((y_6057 - 35.0) * 1.05);
        a_6059 = self.f_along_835(&self.g_CX_5807, y_6057);
        b_6060 = self.f_along_835(&self.g_HWD_5808, y_6057);
        k_6061 = ((x_6056 - a_6059) / b_6060);
        return [(v_6058 * ((self.f_along_835(&self.g_CX_5807, (y_6057 + 1.0)) - a_6059) + (k_6061 * (self.f_along_835(&self.g_HWD_5808, (y_6057 + 1.0)) - b_6060)))), v_6058];
    }

    fn f_setup_940(&self, c_6692: &R<S9>, lampOn_6693: i64) {
        let mut i_6694: i64 = 0;
        let mut j_6695: i64 = 0;
        let mut z_6696: Arr<f64> = <Arr<f64>>::u();
        let mut m_6697: [f64; 2] = <[f64; 2]>::u();
        self.g_s_5842.set({ let t0 = c_6692.st_.get(); let t1 = { let t2: Ta<f64> = self.f_one_939(self.g_pg_5852.get()); let t3: Ta<f64> = self.f_one_939(self.g_pg_5852.get()); let t4: Ta<f64> = self.f_one_939(self.g_pg_5852.get()); let t5: Ta<f64> = self.f_one_939(self.g_pg_5852.get()); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: f64 = self.g_pg_5852.get(); let t8: f64 = self.g_T3_5851.get(); let t9: f64 = 99.0; let t10: f64 = 99.0; let t11: f64 = 1e-9; let t12: f64 = 1e-9; let t13: f64 = 0.0; let t14: f64 = 1e-9; let t15: f64 = (((if (self.g_T3_5851.get() == 1.0) { 20 } else { 46 }) as f64) + 1e-9); let t16: f64 = (((if (self.g_T3_5851.get() == 2.0) { 9 } else { (-14) }) as f64) + 1e-9); let t17: f64 = ((lampOn_6693 as f64) + 1e-9); let t18: f64 = (((if (self.g_pg_5852.get() == 9.0) { 1 } else { 0 }) as f64) + 1e-9); let t19: f64 = (((if (self.g_pg_5852.get() == 8.0) { 1 } else { 0 }) as f64) + 1e-9); let t20: f64 = (((if (self.g_pg_5852.get() == 7.0) { 1 } else { 0 }) as f64) + 1e-9); let t21: f64 = (self.g_WIND_5868.getf(self.g_pg_5852.get()) + 1e-9); let t22: f64 = ((if (self.g_pg_5852.get() == 6.0) { 1.0 } else { (if (self.g_pg_5852.get() == 11.0) { 0.45 } else { 0.0 }) }) + 1e-9); let t23: f64 = (self.g_LEVEL_5869.getf(self.g_pg_5852.get()) + 1e-9); let t24: f64 = (self.g_RUSH_5870.getf(self.g_pg_5852.get()) + 1e-9); let t25: f64 = (self.g_FROTH_5871.getf(self.g_pg_5852.get()) + 1e-9); let t26: f64 = (self.g_SWAY_5962.getf(self.g_pg_5852.get()) + 1e-9); let t27: f64 = (8.0 + 1e-9); let t28: f64 = (40.0 + 1e-9); let t29: f64 = 3.3; let t30: f64 = 2.1; let t31: f64 = 0.4; let t32: f64 = 40.5; let t33: f64 = 1e-9; let t34: f64 = 1.5; let t35: f64 = (9.0 + 1e-9); let t36: f64 = 0.0; let t37: f64 = 1e-9; let t38: f64 = 1e-9; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: Ta<f64> = Ta::<f64>::new(36.0); let t42: f64 = f64::NAN; let t43: Arr<f64> = Arr::<f64>::of(vec![-1.0, -1.0, -1.0, -1.0]); let t44: Ta<u8> = Ta::<u8>::new(((8192 * 3) as f64)); let t45: R<S17> = R::new(S17 { c_: Cell::new(2.5), u_: Cell::new((if (((self.g_pg_5852.get() == 6.0) || (self.g_pg_5852.get() == 11.0)) || (self.g_pg_5852.get() == 2.0)) { 1.0 } else { 1e-9 })) }); let t46: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t47: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t48: NMap<f64> = <NMap<f64>>::of(); let t49: f64 = 0.0; let t50: f64 = (8.0 + 1e-9); let t51: f64 = 5.5; let t52: f64 = 1e-9; let t53: f64 = 1e-9; let t54: f64 = 1.0; let t55: f64 = (6.0 + 1e-9); let t56: f64 = (99.0 + 1e-9); let t57: f64 = 9.5; let t58: f64 = (80.0 + 1e-9); let t59: f64 = (40.0 + 1e-9); let t60: f64 = 0.0; let t61: f64 = (9.0 + 1e-9); let t62: f64 = -1.0; let t63: f64 = 5.5; let t64: f64 = (99.0 + 1e-9); let t65: f64 = 0.0; let t66: Ta<f64> = Ta::<f64>::new((self.g_PADS_5833.len() as f64)); R::new(S8 { d: [Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t42), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t54), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t58), Cell::new(t59), Cell::new(t60), Cell::new(t61), Cell::new(t62), Cell::new(t63), Cell::new(t64), Cell::new(t65)], x: Default::default(), v_: JC::new(t2), g_: JC::new(t3), r_: JC::new(t4), mv_: JC::new(t5), hv_: JC::new(t6), pw_: JC::new(t41), plk_: JC::new(t43), plate_: JC::new(t44), K_: JC::new(t45), rl_: JC::new(t46), DF_: JC::new(t47), LV_: JC::new(t48), ps_: JC::new(t66), sfr_: JC::new(<R<S18>>::u()) }) }; t0.mgv_.set(t1.clone()); t1 });;
        self.g_s_5842.r().hv_.r().setif(self.g_T3_5851.get(), 1);;
        i_6694 = 0;;
        'l1: while (i_6694 < 28) {
            z_6696 = Arr::<f64>::of(vec![(81.0 + ((self.f_hs_831_0(((i_6694 as f64) * 3.1)) - 0.5) * 14.0)), (46.6 + 1e-9), ((i_6694 % 4) as f64), 0.0, 0.0, 1e-9, 1e-9, 1e-9]);;
            if (((i_6694 % 5) == 0) && (self.g_s_5842.r().d[16].get() < 0.6)) {
                z_6696.set(4, 1.0);;
                z_6696.set(5, ((i_6694 as f64) * 1.3));;
                {  let t67 = self.f_hs_831_0(((i_6694 as f64) * 5.7)); z_6696.set(6, t67); };
                z_6696.set(0, (self.g_EDDY_5932[0] + ((2.4 + (z_6696.get(6) * 7.0)) * m::cos(z_6696.get(5)))));;
                z_6696.set(1, (self.g_EDDY_5932[1] + (((2.4 + (z_6696.get(6) * 7.0)) * 0.36) * m::sin(z_6696.get(5)))));;
            } else {
                j_6695 = 0;;
                'l2: while ((j_6695 as f64) < ((i_6694 as f64) * 1.5)) {
                    if (z_6696.get(1) > 64.0) {
                        break 'l2;
                    }
                    m_6697 = self.f_vel_849(z_6696.get(0), z_6696.get(1));;
                    {  let t68 = z_6696.get(0); let t69 = (t68 + (m_6697[0] * 0.03)); z_6696.set(0, t69);  };
                    {  let t70 = z_6696.get(1); let t71 = (t70 + (m_6697[1] * 0.03)); z_6696.set(1, t71);  };
                    j_6695 = j_6695 + 1;
                }
            }
            let _ = self.g_s_5842.r().rl_.r().push(z_6696.clone());
            i_6694 = i_6694 + 1;
        }
    }

    fn f_share_870(&self, v_6177: &Ta<f64>) -> Ta<f64> {
        let mut z_6178: f64 = f64::NAN;
        let mut i_6179: i64 = 0;
        let mut o_6180: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_8986: i64 = 0;
        z_6178 = 0.0;
        o_6180 = Ta::<f64>::new((v_6177.len() as f64));
        i_6179 = 0;;
        'l1: while (i_6179 < v_6177.len()) {
            o_6180.set(i_6179, (if (v_6177.get(i_6179) < 0.005) { 0.0 } else { ((v_6177.get(i_6179) * v_6177.get(i_6179)) * (3.0 - (2.0 * v_6177.get(i_6179)))) }));;
            z_6178 = (z_6178 + o_6180.get(i_6179));;
            i_6179 = i_6179 + 1;
        }
        i_2_8986 = 0;;
        'l2: while (i_2_8986 < v_6177.len()) {
            { let t0 = i_2_8986; let t1 = o_6180.get(t0); let t2 = (t1 / z_6178); o_6180.set(t0, t2);  };
            i_2_8986 = i_2_8986 + 1;
        }
        return o_6180.clone();
    }

    fn f_clamp_828_1(&self, v_5966: f64, a_5967: f64, b_5968: f64) -> f64 {
        return (if (v_5966 < a_5967) { a_5967 } else { (if (v_5966 > b_5968) { b_5968 } else { v_5966 }) });
    }

    fn f_go_869_0(&self, key_6174: Sym, to_6175: i64, sp_6176: f64) -> f64 {
        { let t0 = self.g_s_5842.get(); let t1 = key_6174; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1(((to_6175 as f64) - self.g_s_5842.r().dg(key_6174)), ((-sp_6176) * self.g_dt_5845.get()), (sp_6176 * self.g_dt_5845.get()))); t0.ds(t1, t3);  };
        return self.g_s_5842.r().dg(key_6174);
    }

    fn f_go_869_1(&self, key_6174: Sym, to_6175: f64, sp_6176: f64) -> f64 {
        { let t0 = self.g_s_5842.get(); let t1 = key_6174; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1((to_6175 - self.g_s_5842.r().dg(key_6174)), ((-sp_6176) * self.g_dt_5845.get()), (sp_6176 * self.g_dt_5845.get()))); t0.ds(t1, t3);  };
        return self.g_s_5842.r().dg(key_6174);
    }

    fn f_idn_589(&self, s_3738: Sym) -> f64 {
        let mut i_3739: i64 = 0;
        let mut h_3740: f64 = f64::NAN;
        h_3740 = 7.0;
        i_3739 = 0;;
        'l1: while (i_3739 < self.st.len(s_3738)) {
            h_3740 = (((h_3740 * 31.0) + self.st.code_at(s_3738, (i_3739 as f64))) % 9973.0);;
            i_3739 = i_3739 + 1;
        }
        return h_3740;
    }

    fn f_make_595(&self, c_3782: &R<S19>) -> R<S18> {
        let mut f_3783: R<S18> = <R<S18>>::u();
        f_3783 = R::new(S18 { m_: JC::new(<R<S20>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3782.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3782.tint_.get().is_nan()) { 0.45 } else { c_3782.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3782.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3782.rain_.get().is_nan()) { 1.0 } else { c_3782.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3782.ground_.get(); if tr(t7) { t7 } else { c_3782.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3782.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3782.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3782.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3782.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3782.haze_.get().is_nan()) { 0.2 } else { c_3782.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3782.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3782.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3782.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3782.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3782.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3782.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3782.flash_.get().is_nan()) { 1.0 } else { c_3782.flash_.get() })), top_: Cell::new((if (c_3782.top_.get().is_nan()) { 1.0 } else { c_3782.top_.get() })), pt_: Cell::new(0.0) });
        f_3783.sy_.set(((f_3783.base_.get() - f_3783.top_.get()) / 29.0));;
        f_3783.sa_.set(m::min((f_3783.sy_.get() * 1.08), 1.0));;
        if !f_3783.free_.get().some() {
            f_3783.free_.set([f_3783.x0_.get(), f_3783.x1_.get()]);;
        }
        f_3783.sx_.set((if (c_3782.size_.get() == Sym(150)) { 1.0 } else { (if (c_3782.size_.get() == Sym(148)) { 0.66 } else { (if (c_3782.size_.get() == Sym(151)) { 0.42 } else { ((c_3782.size_.get().some() || tr(m::min(1.0, (f_3783.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3783.sx_.set(m::max(f_3783.sx_.get(), (((f_3783.x1_.get() - f_3783.x0_.get()) + 12.0) / 148.0)));;
        return f_3783.clone();
    }

    fn f_cl_590_0(&self, v_3741: f64, a_3742: f64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_hs_588_0(&self, a_3735: f64, b_3736: i64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + ((b_3736 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_deal_597(&self, b_3796: i64, K_3788: i64, id_3784: f64) -> Arr<f64> {
        let mut i_3797: i64 = 0;
        let mut j_3798: i64 = 0;
        let mut v_3799: f64 = f64::NAN;
        let mut o_3800: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7925: i64 = 0;
        o_3800 = Arr::<f64>::of(vec![]);
        i_3797 = 0;;
        'l1: while (i_3797 < K_3788) {
            let _ = o_3800.push((i_3797 as f64));
            i_3797 = i_3797 + 1;
        }
        i_2_7925 = (K_3788 - 1);;
        'l2: while (i_2_7925 > 0) {
            j_3798 = i64f(m::floor((self.f_hs_588_0((id_3784 + ((b_3796 * 17) as f64)), i_2_7925) * ((i_2_7925 + 1) as f64))));;
            v_3799 = o_3800.get(i_2_7925);;
            o_3800.set(i_2_7925, o_3800.get(j_3798));;
            o_3800.set(j_3798, v_3799);;
            i_2_7925 = i_2_7925 - 1;
        }
        return o_3800.clone();
    }

    fn f_hs_588_1(&self, a_3735: f64, b_3736: f64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + (b_3736 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_pick_596(&self, id_3784: f64, n_3785: f64, only_3786: Sym) -> f64 {
        let mut L_3787: Sym = Sym(0);
        let mut K_3788: i64 = 0;
        let mut b_3789: i64 = 0;
        let mut i_3790: i64 = 0;
        let mut o_3791: Arr<f64> = <Arr<f64>>::u();
        let mut p_3792: f64 = f64::NAN;
        let mut v_3793: Sym = Sym(0);
        let mut V_3794: Arr<f64> = <Arr<f64>>::u();
        L_3787 = { let t0 = only_3786; if t0.some() { t0 } else { Sym(152) } };
        K_3788 = self.st.len(L_3787);
        b_3789 = i64f(m::floor((n_3785 / (K_3788 as f64))));
        V_3794 = Arr::<f64>::of(vec![]);
        o_3791 = (if (K_3788 == 2) { Arr::<f64>::of(vec![(id_3784 % 2.0), (1.0 - (id_3784 % 2.0))]) } else { self.f_deal_597(b_3789, K_3788, id_3784) });;
        if ((K_3788 > 2) && (b_3789 > 0)) {
            p_3792 = (self.f_deal_597((b_3789 - 1), K_3788, id_3784)).get((K_3788 - 1));;
            if same(o_3791.get(0), p_3792) {
                o_3791.set(0, o_3791.get(1));;
                o_3791.set(1, p_3792);;
            }
        }
        v_3793 = self.st.char_at(L_3787, o_3791.getf((n_3785 - ((b_3789 * K_3788) as f64))));;
        i_3790 = 0;;
        'l1: while (i_3790 < 11) {
            if (self.st.char_at(self.g_DATA_3702.at(i_3790).n_.get(), 0.0) == v_3793) {
                let _ = V_3794.push((i_3790 as f64));
            }
            i_3790 = i_3790 + 1;
        }
        return V_3794.clone().getf((((b_3789 + i64f(m::floor((self.f_hs_588_1(id_3784, self.st.code_at(v_3793, 0.0)) * (V_3794.len() as f64))))) as f64) % (V_3794.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3741: f64, a_3742: i64, b_3743: i64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_cl_590_2(&self, v_3741: f64, a_3742: f64, b_3743: i64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_nz_591(&self, x_3744: f64, y_3745: f64) -> f64 {
        let l_g_NZ_3708 = self.g_NZ_3708.sl();
        let mut i_3746: i64 = 0;
        let mut j_3747: i64 = 0;
        let mut f_3748: f64 = f64::NAN;
        let mut g_3749: f64 = f64::NAN;
        let mut a_3750: i64 = 0;
        let mut b_3751: i64 = 0;
        let mut j_2_7909: i64 = 0;
        let mut f_2_7910: f64 = f64::NAN;
        let mut g_2_7911: f64 = f64::NAN;
        i_3746 = i64f(m::floor(x_3744));
        j_3747 = i64f(m::floor(y_3745));
        f_3748 = (x_3744 - (i_3746 as f64));
        g_3749 = (y_3745 - (j_3747 as f64));
        f_2_7910 = ((f_3748 * f_3748) * (3.0 - (2.0 * f_3748)));;
        g_2_7911 = ((g_3749 * g_3749) * (3.0 - (2.0 * g_3749)));;
        a_3750 = i32i(i32i((i32i(j_3747) & i32i(63))) << (6 & 31));;
        b_3751 = i32i(i32i((i32i((j_3747 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7909 = (i32i((i_3746 + 1)) & i32i(63));;
        i_3746 = (i32i(i_3746) & i32i(63));;
        return ((((l_g_NZ_3708.get((a_3750 + i_3746)) * (1.0 - f_2_7910)) + (l_g_NZ_3708.get((a_3750 + j_2_7909)) * f_2_7910)) * (1.0 - g_2_7911)) + (((l_g_NZ_3708.get((b_3751 + i_3746)) * (1.0 - f_2_7910)) + (l_g_NZ_3708.get((b_3751 + j_2_7909)) * f_2_7910)) * g_2_7911));
    }

    fn f_cl_590_3(&self, v_3741: f64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_fit_598(&self, f_3801: &R<S18>) {
        let mut k_3802: R<S4> = <R<S4>>::u();
        let mut M_3803: R<S3> = <R<S3>>::u();
        let mut v1_3804: f64 = f64::NAN;
        let mut v2_3805: f64 = f64::NAN;
        let mut v3_3806: f64 = f64::NAN;
        let mut u_3807: f64 = f64::NAN;
        let mut sx_3808: f64 = f64::NAN;
        let mut sy_3809: f64 = f64::NAN;
        let mut w_3810: i64 = 0;
        let mut h_3811: i64 = 0;
        let mut s_3812: i64 = 0;
        let mut fl_3813: bool = false;
        let mut x_3814: i64 = 0;
        let mut y_3815: i64 = 0;
        let mut i_3816: i64 = 0;
        let mut j_3817: i64 = 0;
        let mut a_3818: f64 = f64::NAN;
        let mut b_3819: f64 = f64::NAN;
        let mut c_3820: f64 = f64::NAN;
        let mut d_3821: f64 = f64::NAN;
        let mut e_3822: f64 = f64::NAN;
        let mut g_3823: i64 = 0;
        let mut p_3824: f64 = f64::NAN;
        let mut q_3825: f64 = f64::NAN;
        let mut A_3826: Ta<f32> = <Ta<f32>>::u();
        let mut H_3827: Ta<f32> = <Ta<f32>>::u();
        let mut U_3828: Ta<f32> = <Ta<f32>>::u();
        let mut m_3829: R<S20> = <R<S20>>::u();
        let mut cw_3830: f64 = f64::NAN;
        let mut lo_3831: f64 = f64::NAN;
        let mut hi_3832: f64 = f64::NAN;
        let mut ma_3833: f64 = f64::NAN;
        let mut mb_3834: f64 = f64::NAN;
        let mut y_2_7928: i64 = 0;
        let mut y_3_7929: i64 = 0;
        let mut y_4_7930: i64 = 0;
        let mut y_5_7931: i64 = 0;
        let mut y_6_7932: i64 = 0;
        let mut x_3_7934: i64 = 0;
        let mut x_4_7935: i64 = 0;
        let mut x_5_7936: i64 = 0;
        let mut d_3_7938: f64 = f64::NAN;
        let mut c_3_7940: i64 = 0;
        let mut c_4_7941: i64 = 0;
        let mut c_5_7942: i64 = 0;
        let mut b_3_7944: f64 = f64::NAN;
        let mut a_3_7946: f64 = f64::NAN;
        let mut a_4_7947: f64 = f64::NAN;
        let mut i_3_7949: i64 = 0;
        let mut i_4_7950: i64 = 0;
        let mut i_5_7951: i64 = 0;
        let mut p_3_7953: i64 = 0;
        let mut p_4_7954: f64 = f64::NAN;
        let mut j_3_7956: i64 = 0;
        let mut j_4_7957: i64 = 0;
        let mut q_3_7959: i64 = 0;
        let mut q_4_7960: f64 = f64::NAN;
        let mut g_3_7962: i64 = 0;
        let mut g_4_7963: f64 = f64::NAN;
        let mut g_5_7964: f64 = f64::NAN;
        let mut g_6_7965: f64 = f64::NAN;
        let mut g_7_7966: f64 = f64::NAN;
        let mut g_8_7967: f64 = f64::NAN;
        let mut e_3_7969: f64 = f64::NAN;
        let mut e_4_7970: R<S21> = <R<S21>>::u();
        let mut hi_3_7973: f64 = f64::NAN;
        let mut lo_3_7975: f64 = f64::NAN;
        k_3802 = self.g_DATA_3702.getf(f_3801.kind_.get());
        M_3803 = self.f_open_592(f_3801.kind_.get());
        v1_3804 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 1);
        v2_3805 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 2);
        v3_3806 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 4);
        sx_3808 = ((if tr(k_3802.c_.get()) { f_3801.sx_.get() } else { f_3801.sa_.get() }) * (1.0 + (0.07 * v1_3804)));
        sy_3809 = (f_3801.sy_.get() * (0.95 + (0.07 * v2_3805)));
        w_3810 = i64f(m::ceil((148.0 * sx_3808)));
        h_3811 = i64f(m::ceil((40.0 * sy_3809)));
        s_3812 = (w_3810 + 2);
        fl_3813 = (f_3801.light_.get() > 0.0);
        A_3826 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        H_3827 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        U_3828 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        cw_3830 = (f_3801.x1_.get() - f_3801.x0_.get());
        y_3815 = 0;;
        'l1: while (y_3815 < h_3811) {
            x_3814 = 0;;
            'l2: while (x_3814 < w_3810) {
                a_3818 = { let a_ = { let a_ = { let a_ = 0.0; d_3821 = a_; a_ }; c_3820 = a_; a_ }; b_3819 = a_; a_ };;
                i_3816 = i64f(m::floor(((y_3815 as f64) / sy_3809)));;
                'l3: loop {
                    p_3824 = (m::min(((i_3816 + 1) as f64), (((y_3815 + 1) as f64) / sy_3809)) - m::max((i_3816 as f64), ((y_3815 as f64) / sy_3809)));;
                    if ((i_3816 < 40) && (p_3824 > 0.0)) {
                        j_3817 = i64f(m::floor(((x_3814 as f64) / sx_3808)));;
                        'l4: loop {
                            q_3825 = (m::min(((j_3817 + 1) as f64), (((x_3814 + 1) as f64) / sx_3808)) - m::max((j_3817 as f64), ((x_3814 as f64) / sx_3808)));;
                            if ((j_3817 < 148) && (q_3825 > 0.0)) {
                                g_3823 = ((i_3816 * 148) + (if fl_3813 { ((148 - 1) - j_3817) } else { j_3817 }));;
                                e_3822 = (((p_3824 * q_3825) * (M_3803.A_.r().geti(g_3823) as f64)) / 3.0);;
                                a_3818 = (a_3818 + e_3822);;
                                b_3819 = (b_3819 + (e_3822 * (M_3803.H_.r().geti(g_3823) as f64)));;
                                c_3820 = (c_3820 + (e_3822 * (M_3803.U_.r().geti(g_3823) as f64)));;
                                d_3821 = (d_3821 + (p_3824 * q_3825));;
                            }
                            j_3817 = j_3817 + 1;
                            if !(((j_3817 as f64) < (((x_3814 + 1) as f64) / sx_3808))) { break; }
                        }
                    }
                    i_3816 = i_3816 + 1;
                    if !(((i_3816 as f64) < (((y_3815 + 1) as f64) / sy_3809))) { break; }
                }
                g_3_7962 = ((((y_3815 + 1) * s_3812) + x_3814) + 1);;
                if (a_3818 > 0.0) {
                    A_3826.set(g_3_7962, (a_3818 / d_3821));;
                    H_3827.set(g_3_7962, ((b_3819 / a_3818) / 15.0));;
                    U_3828.set(g_3_7962, ((c_3820 / a_3818) / 15.0));;
                }
                x_3814 = x_3814 + 1;
            }
            y_3815 = y_3815 + 1;
        }
        e_3_7969 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3808))));;
        if (e_3_7969 > 1.01) {
            i_3_7949 = 0;;
            'l5: while (i_3_7949 < A_3826.len()) {
                { let t0 = i_3_7949; let t1 = self.f_cl_590_1((0.45 + ((H_3827.get(i_3_7949) - 0.45) * e_3_7969)), 0, 1); H_3827.set(t0, t1); };
                { let t2 = i_3_7949; let t3 = self.f_cl_590_1((0.4 + ((U_3828.get(i_3_7949) - 0.4) * e_3_7969)), 0, 1); U_3828.set(t2, t3); };
                i_3_7949 = i_3_7949 + 1;
            }
        }
        m_3829 = {  let t4 = R::new(S20 { w_: Cell::new((w_3810 as f64)), h_: Cell::new((h_3811 as f64)), sx_: Cell::new(sx_3808), sy_: Cell::new(sy_3809), A_: JC::new(A_3826.clone()), H_: JC::new(H_3827.clone()), U_: JC::new(U_3828.clone()), a_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), t_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), by_: JC::new(Ta::<i16>::new((w_3810 as f64))), ty_: JC::new(Ta::<i16>::new((w_3810 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3810 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3811 as f64))), rn_: JC::new(k_3802.r_.get()), fl_: Cell::new(fl_3813), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S21>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3801.m_.set(t4.clone()); t4 };;
        x_3_7934 = 0;;
        'l6: while (x_3_7934 < w_3810) {
            { let t8 = m_3829.by_.get(); let t9 = x_3_7934; let t10 = { let t5 = m_3829.ty_.get(); let t6 = x_3_7934; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7928 = 0;;
            'l7: while (y_2_7928 < h_3811) {
                if (A_3826.get(((((y_2_7928 + 1) * s_3812) + x_3_7934) + 1)) > 0.6) {
                    if (m_3829.ty_.r().geti(x_3_7934) < 0) {
                        m_3829.ty_.r().seti(x_3_7934, y_2_7928);;
                    }
                    m_3829.by_.r().seti(x_3_7934, y_2_7928);;
                }
                y_2_7928 = y_2_7928 + 1;
            }
            x_3_7934 = x_3_7934 + 1;
        }
        ma_3833 = 0.0;
        mb_3834 = 0.0;
        m_3829.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3829.en_.set(Arr::<R<S21>>::of(vec![]));;
        i_4_7950 = 0;;
        'l8: while (i_4_7950 < 2) {
            c_3_7940 = 0;; y_3_7929 = 1;;
            'l9: while (y_3_7929 <= h_3811) {
                if (A_3826.get(((y_3_7929 * s_3812) + (if (i_4_7950 != 0) { (w_3810 - 1) } else { 2 }))) > 0.5) {
                    c_3_7940 = c_3_7940 + 1;
                }
                y_3_7929 = y_3_7929 + 1;
            }
            q_3_7959 = i64f({ let t11 = m_3829.L_.get(); let t12 = i_4_7950; let t13 = ((if (tr(k_3802.c_.get()) && ((c_3_7940 as f64) > (3.0 * sy_3809))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3808 * 1.1))) * self.f_cl_590_2((((c_3_7940 as f64) / 17.0) / sy_3809), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7970 = R::new(S21 { p_: JC::new(Ta::<i32>::new(((q_3_7959 * h_3811) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7959 * h_3811) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7959 * h_3811) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7959 as f64))) });;
            let _ = m_3829.en_.r().push(e_4_7970.clone());
            d_3_7938 = (((f_3801.storm_.get() * 5.0) + (f_3801.id_.get() % 97.0)) + ((i_4_7950 * 40) as f64));;
            x_4_7935 = 0;;
            'l10: while (x_4_7935 < q_3_7959) {
                u_3807 = (((x_4_7935 as f64) + 0.5) / (q_3_7959 as f64));;
                j_3_7956 = (w_3810 - 1).min((3 + i64f(m::round(((x_4_7935 as f64) * 1.35)))));;
                if (i_4_7950 != 0) {
                    j_3_7956 = ((w_3810 - 1) - j_3_7956);;
                }
                g_4_7963 = m::max(0.0, (1.0 - (1.12 * u_3807)));;
                a_3_7946 = self.f_cl_590_2((m::pow(g_4_7963, 0.95) * (1.0 + ((0.55 * u_3807) * ((self.f_nz_591(((((x_4_7935 as f64) * 0.17) / sx_3808) + d_3_7938), 3.0) * 2.0) + self.f_nz_591(((((x_4_7935 as f64) * 0.45) / sx_3808) + d_3_7938), 9.0))))), 0.05, 1);;
                a_4_7947 = (1.0 - ((1.0 - a_3_7946) * m::min(1.0, ((x_4_7935 as f64) / 3.0))));;
                b_3_7944 = (((25.5 - (4.0 * u_3807)) + (3.0 * self.f_nz_591(((((x_4_7935 as f64) * 0.09) / sx_3808) + d_3_7938), 20.0))) * sy_3809);;
                lo_3831 = { let a_ = -1.0; hi_3832 = a_; a_ };;
                y_4_7930 = (h_3811 - 1);;
                'l11: while (y_4_7930 >= 0) {
                    if (A_3826.get(((((y_4_7930 + 1) * s_3812) + j_3_7956) + 1)) > 0.5) {
                        if (hi_3832 < 0.0) {
                            hi_3832 = (y_4_7930 as f64);;
                        }
                        lo_3831 = (y_4_7930 as f64);;
                    } else {
                        if ((hi_3832 >= 0.0) && ((lo_3831 - (y_4_7930 as f64)) > (1.5 * sy_3809))) {
                            break 'l11;
                        }
                    }
                    y_4_7930 = y_4_7930 - 1;
                }
                if ((x_4_7935 != 0) && (hi_3832 >= 0.0)) {
                    lo_3831 = (ma_3833 + ((lo_3831 - ma_3833) * 0.25));;
                    hi_3832 = (mb_3834 + ((hi_3832 - mb_3834) * 0.25));;
                } else {
                    if (x_4_7935 != 0) {
                        lo_3831 = ma_3833;;
                        hi_3832 = mb_3834;;
                    }
                }
                ma_3833 = lo_3831;;
                mb_3834 = hi_3832;;
                e_4_7970.m_.r().set(x_4_7935, (0.85 * m::min(1.0, (((x_4_7935 + 1) as f64) / 4.0))));;
                y_5_7931 = 0;;
                'l12: while (y_5_7931 < h_3811) {
                    'c12: {
                        g_5_7964 = (b_3_7944 + ((((y_5_7931 as f64) + 0.5) - b_3_7944) / (if ((y_5_7931 as f64) < b_3_7944) { a_4_7947 } else { (0.2 + (0.8 * a_4_7947)) })));;
                        p_3_7953 = i64f(m::floor(g_5_7964));;
                        if (((p_3_7953 < 0) && (k_3802.c_.get() == 2.0)) && (p_3_7953 > (-5))) {
                            p_3_7953 = 0;;
                        }
                        c_4_7941 = ((y_5_7931 * q_3_7959) + x_4_7935);;
                        if ((p_3_7953 < 0) || (p_3_7953 >= h_3811)) {
                            e_4_7970.k_.r().seti(c_4_7941, 0);;
                            break 'c12;
                        }
                        e_4_7970.p_.r().seti(c_4_7941, ((p_3_7953 * w_3810) + j_3_7956));;
                        g_6_7965 = ((0.5 + (self.f_nz_591((((((x_4_7935 as f64) * 0.1) / sx_3808) + ((y_5_7931 as f64) * 0.05)) + d_3_7938), ((((y_5_7931 as f64) * 0.62) / sy_3809) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7935 as f64) * 0.31) / sx_3808) + d_3_7938), ((((y_5_7931 as f64) * 0.9) / sy_3809) + 31.0)) * 0.45));;
                        { let t14 = e_4_7970.k_.get(); let t15 = c_4_7941; let t16 = self.f_cl_590_1((((g_6_7965 + 0.62) - ((1.25 * u_3807) * m::sqrt(u_3807))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7953 as f64) < (lo_3831 - 1.0)) {
                            { let t17 = e_4_7970.k_.get(); let t18 = c_4_7941; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7935 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7966 = self.f_cl_590_1((((p_3_7953 as f64) - lo_3831) / m::max(1.0, (hi_3832 - lo_3831))), 0, 1);;
                        { let t21 = e_4_7970.v_.get(); let t22 = c_4_7941; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7966)) + (0.4 * self.f_nz_591(((((x_4_7935 as f64) * 0.13) / sx_3808) + d_3_7938), ((((y_5_7931 as f64) * 0.3) / sy_3809) + 50.0)))) + ((if ((((if (i_4_7950 != 0) { 1 } else { (-1) }) as f64) * f_3801.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3807 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7931 = y_5_7931 + 1;
                }
                x_4_7935 = x_4_7935 + 1;
            }
            i_4_7950 = i_4_7950 + 1;
        }
        m_3829.F_.set(Ta::<f32>::new(((w_3810 * h_3811) as f64)));;
        i_5_7951 = 0;;
        'l13: while (i_5_7951 < 2) {
            if !tr(m_3829.L_.r().get(i_5_7951)) {
                y_6_7932 = 0;;
                'l14: while (y_6_7932 < h_3811) {
                    'c14: {
                        x_5_7936 = 0;;
                        'l15: while ((x_5_7936 < w_3810) && (A_3826.get((((y_6_7932 + 1) * s_3812) + (if (i_5_7951 != 0) { (w_3810 - x_5_7936) } else { (x_5_7936 + 1) }))) < 0.3)) {
                            m_3829.F_.r().seti(((y_6_7932 * w_3810) + (if (i_5_7951 != 0) { ((w_3810 - 1) - x_5_7936) } else { x_5_7936 })), 1);;
                            x_5_7936 = x_5_7936 + 1;
                        }
                        if (x_5_7936 >= w_3810) {
                            break 'c14;
                        }
                        j_4_7957 = 0;;
                        'l16: while ((j_4_7957 < 26) && ((x_5_7936 + j_4_7957) < w_3810)) {
                            c_5_7942 = (if (i_5_7951 != 0) { (((w_3810 - 1) - x_5_7936) - j_4_7957) } else { (x_5_7936 + j_4_7957) });;
                            g_8_7967 = ((0.45 + (self.f_nz_591(((((c_5_7942 as f64) * 0.09) / sx_3808) + ((i_5_7951 * 40) as f64)), ((((y_6_7932 as f64) * 0.34) / sy_3809) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7942 as f64) * 0.3) / sx_3808), ((((y_6_7932 as f64) * 0.8) / sy_3809) + 90.0)) * 0.35));;
                            { let t24 = m_3829.F_.get(); let t25 = ((y_6_7932 * w_3810) + c_5_7942); let t26 = m::max(m_3829.F_.r().get(((y_6_7932 * w_3810) + c_5_7942)), (1.0 - self.f_cl_590_1((((j_4_7957 as f64) - (sx_3808 * ((6.5 * self.f_cl_590_3(g_8_7967, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7932 as f64) / sy_3809) - 25.5) - (2.0 * self.f_nz_591((((c_5_7942 as f64) * 0.1) / sx_3808), 7.0)))))) * self.f_cl_590_1(((((y_6_7932 as f64) / sy_3809) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7957 = j_4_7957 + 1;
                        }
                    }
                    y_6_7932 = y_6_7932 + 1;
                }
            }
            i_5_7951 = i_5_7951 + 1;
        }
        m_3829.c_.set(k_3802.c_.get());;
        p_4_7954 = ((if fl_3813 { (148.0 - (k_3802.f_.get() + 10.0)) } else { (k_3802.f_.get() + 10.0) }) * sx_3808);;
        q_4_7960 = (f_3801.free_.get()[1] - f_3801.free_.get()[0]);;
        f_3801.rest_.set(((((f_3801.free_.get()[0] + f_3801.free_.get()[1]) / 2.0) - p_4_7954) + (((v3_3806 - 0.5) * q_4_7960) * 0.4)));;
        lo_3_7975 = ((f_3801.x1_.get() - (w_3810 as f64)) + 4.0);;
        hi_3_7973 = (f_3801.x0_.get() - 4.0);;
        if !tr(k_3802.c_.get()) {
            lo_3_7975 = { let a_ = f_3801.rest_.get(); hi_3_7973 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3801.rest_.get(), lo_3_7975, hi_3_7973))) as f64); f_3801.rest_.set(t27); };
        m_3829.Y_.set((i64f(m::round(((f_3801.base_.get() - (30.0 * sy_3809)) + ((v2_3805 - 0.5) * 1.6)))) as f64));;
        f_3801.row_.set(0.0);;
        f_3801.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3741: i64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { (a_3742 as f64) } else { (if ((v_3741 as f64) > b_3743) { b_3743 } else { (v_3741 as f64) }) });
    }

    fn f_step_599(&self, f_3835: &R<S18>, w_3836: f64, t_3837: f64) -> R<S18> {
        let mut dt_3838: f64 = f64::NAN;
        let mut u_3839: f64 = f64::NAN;
        let mut i_3840: f64 = f64::NAN;
        let mut p_3841: f64 = f64::NAN;
        let mut a_3842: f64 = f64::NAN;
        let mut m_3843: R<S20> = <R<S20>>::u();
        let mut k_3844: f64 = f64::NAN;
        let mut x_3845: f64 = f64::NAN;
        let mut n_3846: f64 = f64::NAN;
        let mut w_2_7976: f64 = f64::NAN;
        let mut p_2_7977: i64 = 0;
        let mut p_3_7978: f64 = f64::NAN;
        let mut p_4_7979: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7980: i64 = 0;
        let mut a_3_7981: f64 = f64::NAN;
        let mut u_2_7982: f64 = f64::NAN;
        let mut u_3_7983: f64 = f64::NAN;
        let mut u_4_7984: f64 = f64::NAN;
        let mut i_3_7986: i64 = 0;
        let mut k_3_7988: f64 = f64::NAN;
        let mut k_4_7989: f64 = f64::NAN;
        dt_3838 = (t_3837 - f_3835.t_.get());
        f_3835.t_.set(t_3837);;
        if !((dt_3838 > 0.0) && (dt_3838 < 0.3)) {
            dt_3838 = (if (dt_3838 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7976 = self.f_cl_590_0(w_3836, 0.0, 1.0);;
        if !tr(f_3835.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3835.w_.set(t2); t2 }; f_3835.bolt_.set(t1); t1 }; f_3835.flash_.set(t0); };
            if (w_2_7976 < 0.004) {
                f_3835.born_.set(1.0);;
                return f_3835.clone();
            }
            f_3835.on_.set(1.0);;
            {  let t3 = f_3835.storm_.get(); let n_ = t3 + 1.0; f_3835.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3835.id_.get(), f_3835.storm_.get(), f_3835.only_.get()); f_3835.kind_.set(t4); };
            f_3835.side_.set(1.0);;
            f_3835.clk_.set(1e-9);;
            f_3835.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3835.id_.get(), f_3835.storm_.get()) * 1.6)); f_3835.tb_.set(t5); };
            f_3835.ub_.set(9.01);;
            f_3835.bid_.set(-1.0);;
            f_3835.u_.set((if tr(f_3835.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7976) + 1e-9) }));;
            self.f_fit_598(&f_3835);
        }
        m_3843 = f_3835.m_.get();;
        f_3835.born_.set(1.0);;
        p_3841 = (1.0 - w_2_7976);;
        a_3842 = (dt_3838 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3841 - f_3835.u_.get()))))), ((0.03 + (0.7 * (if (f_3835.side_.get() > 0.0) { (1.03 - f_3835.u_.get()) } else { (f_3835.u_.get() + 0.02) }))) + (if (f_3835.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3835.u_.set((if (p_3841 > f_3835.u_.get()) { m::min(p_3841, (f_3835.u_.get() + a_3842)) } else { m::max(p_3841, (f_3835.u_.get() - a_3842)) }));;
        f_3835.w_.set(w_2_7976);;
        u_3839 = self.f_cl_590_1(((f_3835.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3839 >= 0.999) && (w_2_7976 < 0.004)) {
            f_3835.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3835.bolt_.set(t7); t7 }; f_3835.flash_.set(t6); };
            return f_3835.clone();
        }
        f_3835.sl_.set(u_3839);;
        if (u_3839 == 0.0) {
            f_3835.side_.set(-1.0);;
        }
        n_3846 = (f_3835.from_.get() * f_3835.side_.get());;
        f_3835.X_.set(((f_3835.rest_.get() + (if (n_3846 < 0.0) { ((-u_3839) * ((((f_3835.rest_.get() + m_3843.w_.get()) + m_3843.L_.r().get(1)) - f_3835.x0_.get()) + 1.0)) } else { (u_3839 * (((f_3835.x1_.get() - f_3835.rest_.get()) + m_3843.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3839) * 1.8) * m::sin(((t_3837 * 0.045) + f_3835.id_.get())))));;
        if ((w_2_7976 > 0.8) && (u_3839 < 0.2)) {
            {  let t8 = f_3835.clk_.get(); let t9 = (t8 + dt_3838); f_3835.clk_.set(t9);  };
        }
        {  let t10 = f_3835.ub_.get(); let t11 = (t10 + dt_3838); f_3835.ub_.set(t11);  };
        if (((f_3835.clk_.get() >= f_3835.tb_.get()) && (w_2_7976 > 0.8)) && (u_3839 < 0.2)) {
            i_3840 = ((f_3835.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3835.id_.get() + 5.0), f_3835.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3835.tb_.get(); let t13 = (t12 + self.g_GAP_3712.getf(i_3840)); f_3835.tb_.set(t13);  };
            f_3835.bs_.set(i_3840);;
            f_3835.ub_.set(0.0);;
            k_3844 = f_3835.last_.get();;
            a_2_7980 = 0;;
            'l1: while (a_2_7980 < 6) {
                x_3845 = (0.08 + (0.84 * self.f_hs_588_1(((f_3835.id_.get() + (f_3835.storm_.get() * 7.0)) + ((a_2_7980 * 3) as f64)), f_3835.nb_.get())));;
                if (m::abs((x_3845 - k_3844)) > 0.2) {
                    p_2_7977 = i64f(m::round(((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))) - f_3835.X_.get())));;
                    if (((p_2_7977 > 0) && ((p_2_7977 as f64) < m_3843.w_.get())) && (((m_3843.by_.r().geti(p_2_7977) - m_3843.ty_.r().geti(p_2_7977)) as f64) > (5.0 * m_3843.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7980 = a_2_7980 + 1;
            }
            f_3835.last_.set(x_3845);;
            f_3835.px_.set((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))));;
            p_3_7978 = self.f_cl_590_4(i64f(m::round((f_3835.px_.get() - f_3835.X_.get()))), 0, (m_3843.w_.get() - 1.0));;
            {  let t14 = (if (m_3843.by_.r().getif(p_3_7978) < 0) { (f_3835.base_.get() - (8.0 * m_3843.sy_.get())) } else { ((m_3843.Y_.get() + (m_3843.ty_.r().getif(p_3_7978) as f64)) + (((m_3843.by_.r().getif(p_3_7978) - m_3843.ty_.r().getif(p_3_7978)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3835.nb_.get(), f_3835.id_.get()))))) }); f_3835.py_.set(t14); };
            {  let t15 = f_3835.nb_.get(); let n_ = t15 + 1.0; f_3835.nb_.set(n_);  };
        }
        a_3_7981 = 0.0;;
        f_3835.bolt_.set(1e-9);;
        if (f_3835.ub_.get() < 2.4) {
            p_4_7979 = self.g_PUL_3714.getf(((((f_3835.nb_.get() * 2.0) + f_3835.id_.get()) + f_3835.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                p_4_7979 = self.g_PUL_3714.get(((i32f(f_3835.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7986 = 0;;
            'l2: while (i_3_7986 < p_4_7979.len()) {
                'c2: {
                    u_2_7982 = (f_3835.ub_.get() - p_4_7979.at(i_3_7986)[0]);;
                    if (u_2_7982 < 0.0) {
                        break 'c2;
                    }
                    u_3_7983 = ((if (u_2_7982 < 0.07) { (u_2_7982 / 0.07) } else { m::exp(((-(u_2_7982 - 0.07)) * 4.2)) }) * p_4_7979.at(i_3_7986)[1]);;
                    if (u_3_7983 >= a_3_7981) {
                        a_3_7981 = u_3_7983;;
                        {  let t16 = ((if (((i_3_7986 != 0) && same(f_3835.bid_.get(), f_3835.nb_.get())) && tr(f_3835.pn_.get())) { f_3835.bx_.get() } else { f_3835.px_.get() }) + (((self.f_hs_588_0(f_3835.nb_.get(), i_3_7986) - 0.5) * 17.0) * m_3843.sx_.get())); f_3835.fx_.set(t16); };
                        {  let t17 = (f_3835.py_.get() + (((self.f_hs_588_0(f_3835.nb_.get(), (i_3_7986 + 5)) - 0.5) * 6.0) * m_3843.sy_.get())); f_3835.fy_.set(t17); };
                    }
                }
                i_3_7986 = i_3_7986 + 1;
            }
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                u_4_7984 = ((f_3835.ub_.get() - p_4_7979.at(1)[0]) - 0.03);;
                k_3_7988 = (0.11 + (0.09 * self.f_hs_588_0(f_3835.nb_.get(), 9)));;
                if (u_4_7984 >= 0.0) {
                    f_3835.bolt_.set((if (u_4_7984 < k_3_7988) { 1.0 } else { m::exp(((-(u_4_7984 - k_3_7988)) * 6.0)) }));;
                }
                if (f_3835.bolt_.get() < 0.03) {
                    f_3835.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7989 = (self.f_cl_590_1(((w_2_7976 - 0.7) * 5.0), 0, 1) * f_3835.gain_.get());;
        f_3835.flash_.set((if (a_3_7981 < 0.02) { 1e-9 } else { (a_3_7981 * k_4_7989) }));;
        {  let t18 = f_3835.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7989)); f_3835.bolt_.set(t19);  };
        return f_3835.clone();
    }

    fn f_clocks_941(&self, lampOn_6698: i64) {
        let mut i_6699: i64 = 0;
        let mut j_6700: f64 = f64::NAN;
        let mut sf_6701: R<S18> = <R<S18>>::u();
        let mut i_2_9291: i64 = 0;
        if !same(self.g_s_5842.r().d[0].get(), self.g_pg_5852.get()) {
            self.g_s_5842.r().d[6].set(((if ((self.g_pg_5852.get() < 2.0) && (((self.g_s_5842.r().d[0].get() >= 5.0) && (self.g_s_5842.r().d[0].get() <= 8.0)) || tr(self.g_s_5842.r().d[6].get()))) { 1 } else { 0 }) as f64));;
            self.g_s_5842.r().d[2].set(0.0);;
            if ((self.g_s_5842.r().d[0].get() > 1.0) || (self.g_pg_5852.get() > 1.0)) {
                self.g_s_5842.r().d[5].set(0.0);;
            }
        }
        if (!same(self.g_s_5842.r().d[0].get(), self.g_pg_5852.get()) || !same(self.g_s_5842.r().d[1].get(), self.g_T3_5851.get())) {
            self.g_s_5842.r().d[3].set(0.0);;
        }
        { let t0 = self.g_s_5842.get(); let t1 = t0.d[2].get(); let t2 = (t1 + self.g_dt_5845.get()); t0.d[2].set(t2);  };
        { let t3 = self.g_s_5842.get(); let t4 = t3.d[3].get(); let t5 = (t4 + self.g_dt_5845.get()); t3.d[3].set(t5);  };
        { let t6 = self.g_s_5842.get(); let t7 = t6.d[5].get(); let t8 = (t7 + self.g_dt_5845.get()); t6.d[5].set(t8);  };
        self.g_s_5842.r().d[0].set(self.g_pg_5852.get());;
        self.g_s_5842.r().d[1].set(self.g_T3_5851.get());;
        i_6699 = 0;;
        'l1: while (i_6699 < 12) {
            { let t9 = (self.g_s_5842.r().v_.get()); let t10 = i_6699; let t11 = t9.get(t10); let t12 = (t11 + ((((if ((i_6699 as f64) == self.g_pg_5852.get()) { 1 } else { 0 }) as f64) - self.g_s_5842.r().v_.r().get(i_6699)) * (1.0 - m::exp(((-self.g_dt_5845.get()) * 0.27))))); t9.set(t10, t12);  };
            { let t13 = (self.g_s_5842.r().g_.get()); let t14 = i_6699; let t15 = t13.get(t14); let t16 = (t15 + ((self.g_s_5842.r().v_.r().get(i_6699) - self.g_s_5842.r().g_.r().get(i_6699)) * (1.0 - m::exp(((-self.g_dt_5845.get()) * 0.4))))); t13.set(t14, t16);  };
            { let t17 = (self.g_s_5842.r().mv_.get()); let t18 = i_6699; let t19 = self.f_clamp_828_0((self.g_s_5842.r().mv_.r().get(i_6699) + ((if ((i_6699 as f64) == self.g_pg_5852.get()) { self.g_dt_5845.get() } else { (-self.g_dt_5845.get()) }) / 9.0)), 0, 1); t17.set(t18, t19); };
            { let t20 = (self.g_s_5842.r().r_.get()); let t21 = i_6699; let t22 = self.f_clamp_828_0((self.g_s_5842.r().r_.r().get(i_6699) + (if ((i_6699 as f64) == self.g_pg_5852.get()) { (if (self.g_s_5842.r().d[2].get() > 3.0) { (self.g_dt_5845.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5845.get()) / 8.0) })), 0, 1); t20.set(t21, t22); };
            i_6699 = i_6699 + 1;
        }
        j_6700 = (if (self.g_s_5842.r().d[2].get() > 5.0) { 0.09 } else { 0.0 });;
        let _ = self.f_go_869_0(Sym(138), (if (self.g_pg_5852.get() == 9.0) { 1 } else { 0 }), j_6700);
        let _ = self.f_go_869_0(Sym(139), (if (self.g_pg_5852.get() == 8.0) { 1 } else { 0 }), j_6700);
        let _ = self.f_go_869_0(Sym(140), (if (self.g_pg_5852.get() == 7.0) { 1 } else { 0 }), j_6700);
        let _ = self.f_go_869_1(Sym(141), (if (self.g_pg_5852.get() == 6.0) { 1.0 } else { (if (self.g_pg_5852.get() == 11.0) { 0.45 } else { 0.0 }) }), j_6700);
        let _ = self.f_go_869_1(Sym(142), self.g_LEVEL_5869.getf(self.g_pg_5852.get()), (if (self.g_s_5842.r().d[2].get() > 4.0) { 0.07 } else { 0.0 }));
        let _ = self.f_go_869_1(Sym(89), self.g_WIND_5868.getf(self.g_pg_5852.get()), 0.12);
        let _ = self.f_go_869_1(Sym(143), self.g_SWAY_5962.getf(self.g_pg_5852.get()), 0.22);
        let _ = self.f_go_869_1(Sym(144), self.g_RUSH_5870.getf(self.g_pg_5852.get()), 0.08);
        let _ = self.f_go_869_1(Sym(145), self.g_FROTH_5871.getf(self.g_pg_5852.get()), 0.02);
        let _ = self.f_go_869_0(Sym(146), lampOn_6698, 0.5);
        { let t23 = self.g_s_5842.get(); let t24 = t23.d[20].get(); let t25 = (t24 + (self.g_dt_5845.get() * (0.7 + ((5.0 * self.g_s_5842.r().d[14].get()) * self.g_s_5842.r().d[14].get())))); t23.d[20].set(t25);  };
        { let t26 = self.g_s_5842.get(); let t27 = t26.d[21].get(); let t28 = (t27 + (self.g_dt_5845.get() * 6.0)); t26.d[21].set(t28);  };
        { let t29 = self.g_s_5842.get(); let t30 = t29.d[22].get(); let t31 = (t30 + (self.g_dt_5845.get() * (0.9 + (0.4 * self.g_s_5842.r().d[14].get())))); t29.d[22].set(t31);  };
        { let t32 = self.g_s_5842.get(); let t33 = t32.d[23].get(); let t34 = (t33 + (self.g_dt_5845.get() * (0.8 + (1.2 * m::min(1.0, self.g_s_5842.r().d[14].get()))))); t32.d[23].set(t34);  };
        { let t35 = self.g_s_5842.get(); let t36 = t35.d[24].get(); let t37 = (t36 + (self.g_dt_5845.get() * (0.6 + (0.7 * m::min(1.4, self.g_s_5842.r().d[14].get()))))); t35.d[24].set(t37);  };
        { let t38 = self.g_s_5842.get(); let t39 = t38.d[25].get(); let t40 = (t39 + ((self.g_dt_5845.get() * 16.0) * self.g_s_5842.r().d[17].get())); t38.d[25].set(t40);  };
        { let t41 = self.g_s_5842.get(); let t42 = t41.d[26].get(); let t43 = (t42 + ((self.g_dt_5845.get() * 0.55) * self.g_s_5842.r().d[17].get())); t41.d[26].set(t43);  };
        { let t44 = self.g_s_5842.get(); let t45 = t44.d[8].get(); let t46 = (t45 + (self.f_clamp_828_1(((((if (self.g_T3_5851.get() == 1.0) { 20 } else { 46 }) as f64) - self.g_s_5842.r().d[8].get()) * 0.5), (-2.6), 2.6) * self.g_dt_5845.get())); t44.d[8].set(t46);  };
        { let t47 = self.g_s_5842.get(); let t48 = t47.d[9].get(); let t49 = (t48 + (self.f_clamp_828_0(((((if (self.g_T3_5851.get() == 2.0) { 9 } else { (-14) }) as f64) - self.g_s_5842.r().d[9].get()) * 0.5), (-5), 5) * self.g_dt_5845.get())); t47.d[9].set(t49);  };
        sf_6701 = { let t50 = self.g_s_5842.r().sfr_.get(); if t50.some() { t50 } else { { let t51 = self.g_s_5842.get(); let t52 = self.f_make_595(&R::new(S19 { id_: Cell::new(Sym(147)), x0_: Cell::new(14.0), x1_: Cell::new(112.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(1.0), base_: Cell::new(20.0), ground_: Cell::new(30.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(149)), free_: Cell::new([34.0, 88.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(148)) })); t51.sfr_.set(t52.clone()); t52 } } };
        let _ = self.f_step_599(&sf_6701, self.g_w_5846.r().get(10), self.g_t_5844.get());
        self.g_s_5842.r().d[30].set(sf_6701.flash_.get());;
        self.g_s_5842.r().d[31].set(((i64f(m::round((self.g_s_5842.r().d[30].get() * 8.0))) as f64) / 8.0));;
        { let t53 = self.g_s_5842.get(); let t54 = t53.d[36].get(); let t55 = (t54 + self.g_dt_5845.get()); t53.d[36].set(t55);  };
        { let t56 = self.g_s_5842.get(); let t57 = t56.d[37].get(); let t58 = (t57 - self.g_dt_5845.get()); t56.d[37].set(t58);  };
        if (self.g_s_5842.r().d[37].get() <= 0.0) {
            { let t59 = self.g_s_5842.get(); let t60 = t59.d[40].get(); let n_ = t60 + 1.0; t59.d[40].set(n_);  };
            { let t61 = self.g_s_5842.get(); let t62 = (12.0 + (5.0 * self.f_hs_831_0((self.g_s_5842.r().d[40].get() * 1.7)))); t61.d[37].set(t62); };
            self.g_s_5842.r().d[36].set(1e-9);;
            self.g_s_5842.r().d[38].set(self.g_GUSTY_5963.getf(self.g_pg_5852.get()));;
            self.g_s_5842.r().d[39].set((if (self.g_pg_5852.get() == 9.0) { 0.15 } else { (if (self.g_pg_5852.get() == 8.0) { 0.3 } else { (if ((self.g_pg_5852.get() == 2.0) || (self.g_pg_5852.get() == 11.0)) { 1.0 } else { (0.8 * m::min(1.0, (self.g_s_5842.r().d[38].get() + 0.3))) }) }) }));;
        }
        { let t63 = self.g_s_5842.get(); let t64 = t63.d[41].get(); let t65 = (t64 + self.g_dt_5845.get()); t63.d[41].set(t65);  };
        if (self.g_s_5842.r().d[41].get() > 21.0) {
            self.g_s_5842.r().d[41].set(1e-9);;
        }
        { let t66 = self.g_s_5842.get(); let t67 = t66.d[42].get(); let t68 = (t67 + self.g_dt_5845.get()); t66.d[42].set(t68);  };
        { let t69 = self.g_s_5842.get(); let t70 = t69.d[43].get(); let t71 = (t70 - self.g_dt_5845.get()); t69.d[43].set(t71);  };
        if (self.g_s_5842.r().d[43].get() <= 0.0) {
            { let t72 = self.g_s_5842.get(); let t73 = (19.0 + (6.0 * self.f_hs_831_0((self.g_s_5842.r().d[40].get() * 2.3)))); t72.d[43].set(t73); };
            if (self.g_s_5842.r().d[42].get() > 9.0) {
                self.g_s_5842.r().d[42].set(1e-9);;
                self.g_s_5842.r().d[45].set((40.0 + 1e-9));;
                self.g_s_5842.r().d[46].set(((if (self.g_s_5842.r().d[16].get() > 0.5) { 1 } else { 0 }) as f64));;
            }
        }
        { let t74 = self.g_s_5842.get(); let t75 = t74.d[47].get(); let t76 = (t75 + self.g_dt_5845.get()); t74.d[47].set(t76);  };
        { let t77 = self.g_s_5842.get(); let t78 = t77.d[50].get(); let t79 = (t78 + self.g_dt_5845.get()); t77.d[50].set(t79);  };
        i_2_9291 = 0;;
        'l2: while (i_2_9291 < self.g_s_5842.r().ps_.r().len()) {
            if (self.g_s_5842.r().ps_.r().get(i_2_9291) > 0.0) {
                self.g_s_5842.r().ps_.r().set(i_2_9291, m::max(0.0, (self.g_s_5842.r().ps_.r().get(i_2_9291) - (self.g_dt_5845.get() / 14.0))));;
            }
            i_2_9291 = i_2_9291 + 1;
        }
        { let t80 = self.g_s_5842.get(); let t81 = t80.d[49].get(); let t82 = (t81 - self.g_dt_5845.get()); t80.d[49].set(t82);  };
        if (self.g_s_5842.r().d[49].get() <= 0.0) {
            self.g_s_5842.r().d[49].set(9.0);;
            { let t83 = self.g_s_5842.get(); let t84 = t83.d[51].get(); let n_ = t84 + 1.0; t83.d[51].set(n_);  };
            if (self.g_s_5842.r().d[11].get() > 0.7) {
                if ((self.g_s_5842.r().d[51].get() % 3.0) == 0.0) {
                    self.g_s_5842.r().d[50].set(1e-9);;
                } else {
                    self.g_s_5842.r().d[48].set(vgf(&self.g_SLIDE_5961, (self.g_s_5842.r().d[51].get() % 6.0)));;
                    self.g_s_5842.r().d[47].set(1e-9);;
                    self.g_s_5842.r().ps_.r().setf(self.g_s_5842.r().d[48].get(), 0.92);;
                }
            }
        }
    }

    fn f_palette_942(&self, h_6702: &Ta<f64>) {
        let mut ua_6703: Arr<f64> = <Arr<f64>>::u();
        let mut u_6704: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut id_6705: Sym = Sym(0);
        let mut z_6706: i64 = 0;
        let mut i_6707: i64 = 0;
        let mut j_6708: i64 = 0;
        let mut a_6709: f64 = f64::NAN;
        let mut e_6710: [f64; 3] = <[f64; 3]>::u();
        let mut c0_6711: f64 = f64::NAN;
        let mut c1_6712: f64 = f64::NAN;
        let mut c2_6713: f64 = f64::NAN;
        let mut z_2_9292: i64 = 0;
        let mut i_3_9294: i64 = 0;
        let mut i_4_9295: i64 = 0;
        let mut a_3_9297: f64 = f64::NAN;
        let mut a_4_9298: f64 = f64::NAN;
        ua_6703 = Arr::<f64>::of(vec![]);
        u_6704 = Arr::<Arr<[f64; 3]>>::of(vec![]);
        id_6705 = Sym(1);
        z_6706 = 0;;
        'l1: while (z_6706 < 3) {
            i_6707 = 0;;
            'l2: while (i_6707 < 12) {
                a_6709 = (if ((h_6702.get(z_6706) > 0.0) && (self.g_w_5846.r().get(i_6707) > 0.0)) { (h_6702.get(z_6706) * self.g_w_5846.r().get(i_6707)) } else { 0.0 });;
                if !same(self.g_s_5842.r().pw_.r().get(((z_6706 * 12) + i_6707)), a_6709) {
                    self.g_s_5842.r().pw_.r().set(((z_6706 * 12) + i_6707), a_6709);;
                    { let t0 = self.g_s_5842.get(); let t1 = t0.d[33].get(); let n_ = t1 + 1.0; t0.d[33].set(n_);  };
                }
                i_6707 = i_6707 + 1;
            }
            z_6706 = z_6706 + 1;
        }
        z_2_9292 = 0;;
        'l3: while (z_2_9292 < 3) {
            if (h_6702.get(z_2_9292) > 0.0) {
                i_3_9294 = 0;;
                'l4: while (i_3_9294 < 12) {
                    if (self.g_w_5846.r().get(i_3_9294) > 0.0) {
                        a_3_9297 = (h_6702.get(z_2_9292) * self.g_w_5846.r().get(i_3_9294));;
                        let _ = u_6704.push(self.g_PAL_5796.at(z_2_9292).get(i_3_9294));
                        let _ = ua_6703.push(a_3_9297);
                    }
                    i_3_9294 = i_3_9294 + 1;
                }
            }
            z_2_9292 = z_2_9292 + 1;
        }
        self.g_P_5843.set(R::new(S22 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6708 = 0;;
        'l5: while (j_6708 < self.g_PN_5795.len()) {
            c0_6711 = { let a_ = { let a_ = 1e-7; c2_6713 = a_; a_ }; c1_6712 = a_; a_ };;
            i_4_9295 = 0;;
            'l6: while (i_4_9295 < u_6704.len()) {
                a_4_9298 = ua_6703.get(i_4_9295);;
                e_6710 = u_6704.at(i_4_9295).get(j_6708);;
                c0_6711 = (c0_6711 + (e_6710[0] * a_4_9298));;
                c1_6712 = (c1_6712 + (e_6710[1] * a_4_9298));;
                c2_6713 = (c2_6713 + (e_6710[2] * a_4_9298));;
                i_4_9295 = i_4_9295 + 1;
            }
            self.g_P_5843.r().ds(self.g_PN_5795.get(j_6708), Arr::<f64>::of(vec![c0_6711, c1_6712, c2_6713]));;
            j_6708 = j_6708 + 1;
        }
    }

    fn f_by_868(&self, A_6171: &Arr<f64>) -> f64 {
        let mut z_6172: f64 = f64::NAN;
        let mut i_6173: i64 = 0;
        z_6172 = 0.0;
        i_6173 = 0;
        'l1: while (i_6173 < 12) {
            z_6172 = (z_6172 + (A_6171.get(i_6173) * self.g_w_5846.r().get(i_6173)));;
            i_6173 = i_6173 + 1;
        }
        return z_6172;
    }

    fn f_mx_832_0(&self, a_5977: &Arr<f64>, b_5978: &Arr<f64>, t_5979: f64) -> [f64; 3] {
        return [(a_5977.get(0) + ((b_5978.get(0) - a_5977.get(0)) * t_5979)), (a_5977.get(1) + ((b_5978.get(1) - a_5977.get(1)) * t_5979)), (a_5977.get(2) + ((b_5978.get(2) - a_5977.get(2)) * t_5979))];
    }

    fn f_rows_843(&self, st_6046: &Arr<R<S24>>) -> Arr<[f64; 3]> {
        let mut o_6047: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6048: i64 = 0;
        let mut y_6049: i64 = 0;
        o_6047 = Arr::<[f64; 3]>::of(vec![]);
        i_6048 = 0;
        y_6049 = 0;;
        'l1: while (y_6049 < 64) {
            'l2: while ((i_6048 < (st_6046.len() - 2)) && ((y_6049 as f64) >= st_6046.at((i_6048 + 1))._0_.get())) {
                i_6048 = i_6048 + 1;
            }
            let _ = o_6047.clone().push(self.f_mx_832_0(&st_6046.at(i_6048)._1_.get(), &st_6046.at((i_6048 + 1))._1_.get(), self.f_clamp_828_0((((y_6049 as f64) - st_6046.at(i_6048)._0_.get()) / (st_6046.at((i_6048 + 1))._0_.get() - st_6046.at(i_6048)._0_.get())), 0, 1)));
            y_6049 = y_6049 + 1;
        }
        return o_6047.clone();
    }

    fn f_mx_832_1(&self, a_5977: &Arr<f64>, b_5978: &Arr<f64>, t_5979: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5977.get(0) + ((b_5978.get(0) - a_5977.get(0)) * t_5979)), (a_5977.get(1) + ((b_5978.get(1) - a_5977.get(1)) * t_5979)), (a_5977.get(2) + ((b_5978.get(2) - a_5977.get(2)) * t_5979))]);
    }

    fn f_mx_832_2(&self, a_5977: &Arr<f64>, b_5978: &Arr<f64>, t_5979: i64) -> [f64; 3] {
        return [(a_5977.get(0) + ((b_5978.get(0) - a_5977.get(0)) * (t_5979 as f64))), (a_5977.get(1) + ((b_5978.get(1) - a_5977.get(1)) * (t_5979 as f64))), (a_5977.get(2) + ((b_5978.get(2) - a_5977.get(2)) * (t_5979 as f64)))];
    }

    fn f_mx_832_3(&self, a_5977: [f64; 3], b_5978: &Arr<f64>, t_5979: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5977[0] + ((b_5978.get(0) - a_5977[0]) * t_5979)), (a_5977[1] + ((b_5978.get(1) - a_5977[1]) * t_5979)), (a_5977[2] + ((b_5978.get(2) - a_5977[2]) * t_5979))]);
    }

    fn f_mx_832_4(&self, a_5977: [f64; 3], b_5978: &Arr<f64>, t_5979: f64) -> [f64; 3] {
        return [(a_5977[0] + ((b_5978.get(0) - a_5977[0]) * t_5979)), (a_5977[1] + ((b_5978.get(1) - a_5977[1]) * t_5979)), (a_5977[2] + ((b_5978.get(2) - a_5977[2]) * t_5979))];
    }

    fn f_mx_832_5(&self, a_5977: [f64; 3], b_5978: [f64; 3], t_5979: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5977[0] + ((b_5978[0] - a_5977[0]) * t_5979)), (a_5977[1] + ((b_5978[1] - a_5977[1]) * t_5979)), (a_5977[2] + ((b_5978[2] - a_5977[2]) * t_5979))]);
    }

    fn f_mx_832_6(&self, a_5977: &Arr<f64>, b_5978: [f64; 3], t_5979: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5977.get(0) + ((b_5978[0] - a_5977.get(0)) * t_5979)), (a_5977.get(1) + ((b_5978[1] - a_5977.get(1)) * t_5979)), (a_5977.get(2) + ((b_5978[2] - a_5977.get(2)) * t_5979))]);
    }

    fn f_mx_832_7(&self, a_5977: [f64; 3], b_5978: [f64; 3], t_5979: f64) -> [f64; 3] {
        return [(a_5977[0] + ((b_5978[0] - a_5977[0]) * t_5979)), (a_5977[1] + ((b_5978[1] - a_5977[1]) * t_5979)), (a_5977[2] + ((b_5978[2] - a_5977[2]) * t_5979))];
    }

    fn f_clamp_828_2(&self, v_5966: i64, a_5967: i64, b_5968: i64) -> i64 {
        return (if (v_5966 < a_5967) { a_5967 } else { (if (v_5966 > b_5968) { b_5968 } else { v_5966 }) });
    }

    fn f_plate_893(&self, half_6305: i64) {
        let l_g_LAND_5815 = self.g_LAND_5815.sl();
        let l_g_REG_5809 = self.g_REG_5809.sl();
        let l_g_TD_5810 = self.g_TD_5810.sl();
        let l_g_TG_5811 = self.g_TG_5811.sl();
        let l_g_RIM_5812 = self.g_RIM_5812.sl();
        let l_g_LIT_5818 = self.g_LIT_5818.sl();
        let l_g_SNW_5813 = self.g_SNW_5813.sl();
        let mut i_6306: i64 = 0;
        let mut n_6307: i64 = 0;
        let mut m_6308: i64 = 0;
        let mut c_6309: Arr<f64> = <Arr<f64>>::u();
        let mut d_6310: [f64; 3] = <[f64; 3]>::u();
        let mut g_6311: f64 = f64::NAN;
        let mut z_6312: i64 = 0;
        let mut T_6313: Ta<u8> = <Ta<u8>>::u();
        let mut RD_6314: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut air_6315: f64 = f64::NAN;
        let mut fog_6316: f64 = f64::NAN;
        let mut far_6317: [f64; 3] = <[f64; 3]>::u();
        let mut gl_6318: f64 = f64::NAN;
        let mut sn_6319: f64 = f64::NAN;
        let mut ice_6320: f64 = f64::NAN;
        let mut top_6321: Arr<f64> = <Arr<f64>>::u();
        let mut rl_6322: [f64; 3] = <[f64; 3]>::u();
        let mut ra_6323: f64 = f64::NAN;
        let mut LV_6324: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut RV_6325: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut DD_6326: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut GG_6327: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut M3_6328: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut M6_6329: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut M7_6330: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut N3_6331: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L2_6332: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut f4_6333: Arr<f64> = <Arr<f64>>::u();
        let mut f5_6334: Arr<f64> = <Arr<f64>>::u();
        let mut f9_6335: [f64; 3] = <[f64; 3]>::u();
        let mut lit_6336: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut F9_6337: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut from_6338: f64 = f64::NAN;
        let mut to_6339: f64 = f64::NAN;
        let mut i_2_9050: i64 = 0;
        let mut i_3_9051: f64 = f64::NAN;
        T_6313 = self.g_s_5842.r().plate_.get();
        RD_6314 = Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[7].get(), self.g_P_5843.r().d[8].get(), self.g_P_5843.r().d[9].get()]);
        air_6315 = self.f_by_868(&Arr::<f64>::of(vec![0.4, 0.34, 0.36, 0.46, 0.8, 0.5, 0.58, 0.4, 0.52, 0.42, 0.36, 0.46]));
        fog_6316 = self.f_by_868(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.04, 0.3, 0.03, 0.08, 0.0, 0.05, 0.03, 0.0, 0.03]));
        far_6317 = self.f_mx_832_0(&self.g_P_5843.r().d[6].get(), &self.g_P_5843.r().d[5].get(), 0.4);
        gl_6318 = (self.g_wu_5849.get() + self.g_wn_5850.get());
        sn_6319 = self.g_s_5842.r().d[11].get();
        ice_6320 = self.g_s_5842.r().d[12].get();
        top_6321 = self.f_mx_832_1(&self.g_snow_5855.get(), &self.g_P_5843.r().d[10].get(), 0.15);
        rl_6322 = self.f_mx_832_2(&self.g_low_5854.get(), &self.g_snow_5855.get(), (if (self.g_moonV_5862.get() > self.g_sunV_5861.get()) { 1 } else { 0 }));
        ra_6323 = m::max(m::max((self.g_sunV_5861.get() * 0.85), (self.g_moonV_5862.get() * 0.45)), (self.g_s_5842.r().d[31].get() * 0.6));
        LV_6324 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut k_6340: f64 = b0_;         return self.f_mx_832_0(&self.g_P_5843.r().dg(self.st.cat(Sym(99), self.st.num(k_6340))), &self.g_P_5843.r().dg(self.st.cat(Sym(105), self.st.num(k_6340))), 0.35);
 });
        RV_6325 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut k_6341: f64 = b0_;         return self.f_mx_832_0(&self.g_P_5843.r().dg(self.st.cat(Sym(105), self.st.num(k_6341))), &self.g_P_5843.r().dg(self.st.cat(Sym(99), self.st.num(k_6341))), 0.3);
 });
        DD_6326 = Arr::<Arr<f64>>::of(vec![]);
        GG_6327 = Arr::<[f64; 3]>::of(vec![]);
        M3_6328 = Arr::<Arr<f64>>::of(vec![]);
        M6_6329 = Arr::<Arr<f64>>::of(vec![]);
        M7_6330 = Arr::<Arr<f64>>::of(vec![]);
        N3_6331 = Arr::<Arr<f64>>::of(vec![]);
        L2_6332 = Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[11].get(), &self.g_P_5843.r().d[7].get(), 0.25), self.g_P_5843.r().d[12].get(), self.g_P_5843.r().d[9].get()]);
        f4_6333 = self.f_mx_832_3(self.f_mx_832_0(&self.g_P_5843.r().d[7].get(), &self.g_P_5843.r().d[4].get(), 0.35), &self.g_P_5843.r().d[6].get(), (0.45 + (0.42 * self.g_w_5846.r().get(4))));
        f5_6334 = self.f_mx_832_3(self.f_mx_832_0(&self.g_P_5843.r().d[8].get(), &self.g_P_5843.r().d[4].get(), 0.3), &self.g_P_5843.r().d[6].get(), (0.32 + (0.45 * self.g_w_5846.r().get(4))));
        f9_6335 = self.f_mx_832_4(self.f_mx_832_0(&self.g_P_5843.r().d[8].get(), &self.g_P_5843.r().d[13].get(), 0.25), &self.g_P_5843.r().d[6].get(), (0.12 + (0.55 * self.g_w_5846.r().get(4))));
        lit_6336 = Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[14].get(), self.g_P_5843.r().d[15].get()]);
        F9_6337 = Arr::<Arr<f64>>::of(vec![]);
        i_6306 = 0;;
        'l1: while (i_6306 < 16) {
            let _ = F9_6337.clone().push(self.f_mx_832_5(f9_6335, self.f_mx_832_0(&self.g_P_5843.r().d[6].get(), &self.g_P_5843.r().d[16].get(), 0.3), (0.1 + (0.045 * (i_6306 as f64)))));
            i_6306 = i_6306 + 1;
        }
        i_2_9050 = 0;;
        'l2: while (i_2_9050 < 3) {
            let _ = DD_6326.clone().push(self.f_mx_832_6(&RD_6314.get(i_2_9050), far_6317, fog_6316));
            let _ = GG_6327.clone().push(self.f_mx_832_7(self.f_mx_832_0(&RD_6314.get(i_2_9050), &self.g_P_5843.r().d[8].get(), (if (i_2_9050 == 0) { 0.0 } else { 0.15 })), far_6317, fog_6316));
            let _ = M3_6328.clone().push(self.f_mx_832_6(&RD_6314.get(i_2_9050), far_6317, air_6315));
            let _ = N3_6331.clone().push(self.f_mx_832_6(&RD_6314.get(i_2_9050), far_6317, (air_6315 * 0.9)));
            let _ = M6_6329.clone().push(self.f_mx_832_5(LV_6324.get(i_2_9050), far_6317, (air_6315 * 0.7)));
            let _ = M7_6330.clone().push(self.f_mx_832_5(RV_6325.get(i_2_9050), far_6317, (air_6315 * 0.7)));
            i_2_9050 = i_2_9050 + 1;
        }
        from_6338 = (if (half_6305 < 4) { vg(&self.g_LCUT_5816, half_6305) } else { 0.0 });
        to_6339 = (if (half_6305 < 4) { vg(&self.g_LCUT_5816, (half_6305 + 1)) } else { (self.g_LAND_5815.len() as f64) });
        i_3_9051 = from_6338;;
        'l3: while (i_3_9051 < to_6339) {
            n_6307 = l_g_LAND_5815.getif(i_3_9051);;
            m_6308 = l_g_REG_5809.geti(n_6307);;
            z_6312 = (n_6307 * 3);;
            if (m_6308 == 1) {
                c_6309 = DD_6326.get(l_g_TD_5810.geti(n_6307));;
                if (gl_6318 > 0.004) {
                    d_6310 = GG_6327.get(l_g_TG_5811.geti(n_6307));;
                    c_6309 = Arr::<f64>::of(vec![(c_6309.get(0) + ((d_6310[0] - c_6309.get(0)) * gl_6318)), (c_6309.get(1) + ((d_6310[1] - c_6309.get(1)) * gl_6318)), (c_6309.get(2) + ((d_6310[2] - c_6309.get(2)) * gl_6318))]);;
                    g_6311 = (l_g_RIM_5812.get(n_6307) * ra_6323);;
                    if (g_6311 > 0.02) {
                        c_6309 = self.f_mx_832_6(&c_6309, rl_6322, g_6311);;
                    }
                } else {
                    if ((ra_6323 > 0.02) && tr(l_g_RIM_5812.get(n_6307))) {
                        c_6309 = self.f_mx_832_6(&c_6309, rl_6322, (l_g_RIM_5812.get(n_6307) * ra_6323));;
                    }
                }
            } else {
                if (m_6308 == 2) {
                    c_6309 = L2_6332.get(l_g_TD_5810.geti(n_6307));;
                    if ((l_g_LIT_5818.geti(n_6307) != 0) && (sn_6319 < 0.4)) {
                        c_6309 = lit_6336.get(((i32i((n_6307 % 128)) >> (2 & 31)) % 2));;
                    }
                } else {
                    if (m_6308 == 3) {
                        c_6309 = (if (gl_6318 > 0.5) { N3_6331.get(l_g_TG_5811.geti(n_6307)) } else { M3_6328.get(l_g_TD_5810.geti(n_6307)) });;
                        if ((ra_6323 > 0.02) && tr(l_g_RIM_5812.get(n_6307))) {
                            c_6309 = self.f_mx_832_6(&c_6309, rl_6322, ((l_g_RIM_5812.get(n_6307) * ra_6323) * 0.7));;
                        }
                    } else {
                        if (m_6308 == 4) {
                            c_6309 = f4_6333.clone();;
                        } else {
                            if (m_6308 == 5) {
                                c_6309 = f5_6334.clone();;
                            } else {
                                if (m_6308 == 6) {
                                    c_6309 = M6_6329.get(l_g_TD_5810.geti(n_6307));;
                                } else {
                                    if (m_6308 == 7) {
                                        c_6309 = M7_6330.get(l_g_TD_5810.geti(n_6307));;
                                    } else {
                                        c_6309 = F9_6337.clone().get(self.f_clamp_828_2(((i32i(n_6307) >> (7 & 31)) - 31), 0, 15));;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if ((sn_6319 > 0.01) && (l_g_SNW_5813.get(n_6307) < sn_6319)) {
                c_6309 = (if ((m_6308 == 1) || (m_6308 == 2)) { top_6321.clone() } else { self.f_mx_832_6(&top_6321, far_6317, (air_6315 * 0.6)) });;
            } else {
                if ((ice_6320 > 0.01) && (l_g_SNW_5813.get(n_6307) < (ice_6320 * 0.4))) {
                    c_6309 = self.f_mx_832_1(&c_6309, &self.g_P_5843.r().d[10].get(), 0.75);;
                }
            }
            T_6313.set(z_6312, c_6309.get(0));;
            T_6313.set((z_6312 + 1), c_6309.get(1));;
            T_6313.set((z_6312 + 2), c_6309.get(2));;
            i_3_9051 = i_3_9051 + 1.0;
        }
    }

    fn f_mx_832_8(&self, a_5977: &Arr<f64>, b_5978: [f64; 3], t_5979: f64) -> [f64; 3] {
        return [(a_5977.get(0) + ((b_5978[0] - a_5977.get(0)) * t_5979)), (a_5977.get(1) + ((b_5978[1] - a_5977.get(1)) * t_5979)), (a_5977.get(2) + ((b_5978[2] - a_5977.get(2)) * t_5979))];
    }

    fn f_inks_900(&self) {
        let mut F_6399: i64 = 0;
        let mut i_6400: i64 = 0;
        let mut j_6401: i64 = 0;
        let mut A_6402: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut far_6403: [f64; 3] = <[f64; 3]>::u();
        let mut fog_6404: f64 = f64::NAN;
        let mut rl_6405: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6406: f64 = f64::NAN;
        A_6402 = Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[17].get(), self.g_P_5843.r().d[14].get(), self.g_P_5843.r().d[13].get()]), Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[17].get(), &self.g_P_5843.r().d[14].get(), 0.75), self.f_mx_832_1(&self.g_P_5843.r().d[14].get(), &self.g_P_5843.r().d[13].get(), 0.6), self.f_mx_832_1(&self.g_P_5843.r().d[13].get(), &self.g_ik_5853.get(), 0.25)]), Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[18].get(), self.g_P_5843.r().d[15].get(), self.g_P_5843.r().d[19].get()]), Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[18].get(), &self.g_P_5843.r().d[17].get(), 0.5), self.f_mx_832_1(&self.g_P_5843.r().d[15].get(), &self.g_P_5843.r().d[14].get(), 0.4), self.f_mx_832_1(&self.g_P_5843.r().d[19].get(), &self.g_P_5843.r().d[13].get(), 0.4)])]);
        far_6403 = self.f_mx_832_0(&self.g_P_5843.r().d[6].get(), &self.g_P_5843.r().d[5].get(), 0.4);
        fog_6404 = ((0.3 * self.g_w_5846.r().get(4)) + (0.05 * self.g_w_5846.r().get(6)));
        rl_6405 = (if ((self.g_sunV_5861.get() + self.g_s_5842.r().d[30].get()) > self.g_moonV_5862.get()) { self.g_low_5854.get() } else { self.g_snow_5855.get() });
        ra_6406 = m::max(m::max((self.g_sunV_5861.get() * 0.75), (self.g_moonV_5862.get() * 0.5)), (self.g_s_5842.r().d[30].get() * 0.8));
        F_6399 = 0;;
        'l1: while (F_6399 < 4) {
            self.g_FK_5907.set(F_6399, { let t0 = self.g_FK_5907.get(F_6399); if t0.some() { t0 } else { Arr::<Arr<f64>>::of(vec![]) } });;
            i_6400 = 0;;
            'l2: while (i_6400 < 3) {
                j_6401 = 0;;
                'l3: while (j_6401 < 3) {
                    { let t1 = self.g_FK_5907.get(F_6399); let t2 = (i_6400 + (j_6401 * 3)); let t3 = self.f_mx_832_3(self.f_mx_832_8(&A_6402.at(F_6399).get(i_6400), far_6403, fog_6404), &rl_6405, ((ra_6406 * vg(&([0.0, 0.4, 0.85]), j_6401)) * (if (i_6400 == 0) { 1.0 } else { (if (i_6400 == 1) { 0.6 } else { 0.2 }) }))); t1.set(t2, t3); };
                    j_6401 = j_6401 + 1;
                }
                i_6400 = i_6400 + 1;
            }
            { let t4 = self.g_FK_5907.get(F_6399); let t5 = self.f_mx_832_1(&A_6402.at(F_6399).get(2), &self.g_ik_5853.get(), 0.5); t4.set(9, t5); };
            F_6399 = F_6399 + 1;
        }
    }

    fn f_skyFill_875(&self) {
        let l_g_GR_5819 = self.g_GR_5819.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6191: i64 = 0;
        let mut x_6192: i64 = 0;
        let mut u_6193: [f64; 3] = <[f64; 3]>::u();
        let mut i_6194: i64 = 0;
        let mut e_6195: i64 = 0;
        let mut g_6196: f64 = f64::NAN;
        y_6191 = 0;;
        'l1: while (y_6191 < 44) {
            u_6193 = self.g_bg_5857.r().get(y_6191);; i_6194 = (((y_6191 * 128) + 14) * 3);; e_6195 = (i_6194 + (98 * 3));; x_6192 = ((y_6191 * 128) + 14);;
            'l2: while (i_6194 < e_6195) {
                g_6196 = (1.0 + l_g_GR_5819.get(x_6192));;
                l_g_fb_5.set(i_6194, m::min(255.0, (u_6193[0] * g_6196)));;
                l_g_fb_5.set((i_6194 + 1), m::min(255.0, (u_6193[1] * g_6196)));;
                l_g_fb_5.set((i_6194 + 2), m::min(255.0, (u_6193[2] * g_6196)));;
                i_6194 = (i_6194 + 3);; x_6192 = x_6192 + 1;
            }
            y_6191 = y_6191 + 1;
        }
    }

    fn f_hs_831_1(&self, n_5976: i64) -> f64 {
        let mut n_2_8936: f64 = f64::NAN;
        n_2_8936 = (m::sin((((n_5976 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8936 - (i64f(m::floor(n_2_8936)) as f64));
    }

    fn f_q_836(&self, x_5991: f64, y_5992: f64, c_5993: &Arr<f64>, a_5994: f64) {
        let l_g_TM_5778 = self.g_TM_5778.sl();
        let l_g_TB_5777 = self.g_TB_5777.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_5995: i64 = 0;
        let mut i_5996: i64 = 0;
        let mut x_2_8939: i64 = 0;
        let mut y_2_8940: i64 = 0;
        x_2_8939 = i64f(m::floor(x_5991));;
        y_2_8940 = i64f(m::floor(y_5992));;
        if ((((x_2_8939 < 0) || (y_2_8940 < 0)) || (x_2_8939 >= 128)) || (y_2_8940 >= 64)) {
            return;
        }
        n_5995 = ((y_2_8940 * 128) + x_2_8939);
        i_5996 = (n_5995 * 3);
        if (self.g_ton_5779.get() != 0) {
            if !(l_g_TM_5778.geti(n_5995) != 0) {
                if (a_5994 < 1.0) {
                    return;
                }
                l_g_TM_5778.seti(n_5995, 1);;
                if ((x_2_8939 as f64) < self.g_bx0_5780.get()) {
                    self.g_bx0_5780.set((x_2_8939 as f64));;
                }
                if ((x_2_8939 as f64) > self.g_bx1_5781.get()) {
                    self.g_bx1_5781.set((x_2_8939 as f64));;
                }
                if ((y_2_8940 as f64) < self.g_by0_5782.get()) {
                    self.g_by0_5782.set((y_2_8940 as f64));;
                }
                if ((y_2_8940 as f64) > self.g_by1_5783.get()) {
                    self.g_by1_5783.set((y_2_8940 as f64));;
                }
            }
            if (a_5994.is_nan() || (a_5994 >= 1.0)) {
                l_g_TB_5777.set(i_5996, c_5993.get(0));;
                l_g_TB_5777.set((i_5996 + 1), c_5993.get(1));;
                l_g_TB_5777.set((i_5996 + 2), c_5993.get(2));;
            } else {
                if (a_5994 > 0.0) {
                    { let t0 = i_5996; let t1 = l_g_TB_5777.get(t0); let t2 = (t1 + ((c_5993.get(0) - l_g_TB_5777.get(i_5996)) * a_5994)); l_g_TB_5777.set(t0, t2);  };
                    { let t3 = (i_5996 + 1); let t4 = l_g_TB_5777.get(t3); let t5 = (t4 + ((c_5993.get(1) - l_g_TB_5777.get((i_5996 + 1))) * a_5994)); l_g_TB_5777.set(t3, t5);  };
                    { let t6 = (i_5996 + 2); let t7 = l_g_TB_5777.get(t6); let t8 = (t7 + ((c_5993.get(2) - l_g_TB_5777.get((i_5996 + 2))) * a_5994)); l_g_TB_5777.set(t6, t8);  };
                }
            }
        } else {
            if (a_5994.is_nan() || (a_5994 >= 1.0)) {
                l_g_fb_5.set(i_5996, c_5993.get(0));;
                l_g_fb_5.set((i_5996 + 1), c_5993.get(1));;
                l_g_fb_5.set((i_5996 + 2), c_5993.get(2));;
            } else {
                if (a_5994 > 0.0) {
                    { let t9 = i_5996; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_5993.get(0) - (l_g_fb_5.geti(i_5996) as f64)) * a_5994)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (i_5996 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_5993.get(1) - (l_g_fb_5.geti((i_5996 + 1)) as f64)) * a_5994)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (i_5996 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_5993.get(2) - (l_g_fb_5.geti((i_5996 + 2)) as f64)) * a_5994)); l_g_fb_5.set(t15, t17);  };
                }
            }
        }
    }

    fn f_skStars_878(&self, a_6221: f64) {
        let mut i_6222: i64 = 0;
        let mut x_6223: i64 = 0;
        let mut y_6224: i64 = 0;
        i_6222 = 0;
        'l1: while (i_6222 < 30) {
            x_6223 = (24 + i64f(m::floor((self.f_hs_831_0(((i_6222 as f64) * 3.1)) * 76.0))));;
            y_6224 = i64f(m::floor((self.f_hs_831_0(((i_6222 as f64) * 7.7)) * 23.0)));;
            if ((((x_6223 - 84) * (x_6223 - 84)) + ((y_6224 - 9) * (y_6224 - 9))) > 80) {
                self.f_q_836((x_6223 as f64), (y_6224 as f64), &self.g_snow_5855.get(), ((a_6221 * (0.4 + (0.45 * self.f_hs_831_1(i_6222)))) * (0.85 + (0.15 * m::sin(((self.g_t_5844.get() * 0.7) + ((i_6222 * 2) as f64)))))));
            }
            i_6222 = i_6222 + 1;
        }
    }

    fn f_sm_830_0(&self, p_5972: f64, a_5973: i64, b_5974: f64) -> f64 {
        let mut t_5975: f64 = f64::NAN;
        t_5975 = self.f_clamp_828_0(((p_5972 - (a_5973 as f64)) / (b_5974 - (a_5973 as f64))), 0, 1);
        return ((t_5975 * t_5975) * (3.0 - (2.0 * t_5975)));
    }

    fn f_glo_842_0(&self, cx_6035: i64, cy_6036: f64, r_6037: i64, c_6038: &Arr<f64>, a_6039: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6040: Ta<f32> = <Ta<f32>>::u();
        let mut n_6041: i64 = 0;
        let mut x_6042: i64 = 0;
        let mut y_6043: i64 = 0;
        let mut d_6044: f64 = f64::NAN;
        let mut i_6045: i64 = 0;
        let mut cx_2_8956: i64 = 0;
        let mut cy_2_8957: i64 = 0;
        let mut y_3_8959: i64 = 0;
        let mut x_3_8961: i64 = 0;
        let mut d_3_8963: f64 = f64::NAN;
        cx_2_8956 = cx_6035;;
        cy_2_8957 = i64f(m::round(cy_6036));;
        g_6040 = self.g_GM_5790.get((r_6037 as f64));
        n_6041 = ((2 * r_6037) + 1);
        if (a_6039 <= 0.01) {
            return;
        }
        if !g_6040.clone().some() {
            g_6040 = { let t0 = r_6037; let t1 = Ta::<f32>::new(((n_6041 * n_6041) as f64)); self.g_GM_5790.set((t0 as f64), t1.clone()); t1 };;
            y_6043 = (-r_6037);;
            'l1: while (y_6043 <= r_6037) {
                x_6042 = (-r_6037);;
                'l2: while (x_6042 <= r_6037) {
                    d_6044 = m::max(0.0, (1.0 - (m::sqrt((((x_6042 * x_6042) + (y_6043 * y_6043)) as f64)) / (r_6037 as f64))));;
                    g_6040.set(((((y_6043 + r_6037) * n_6041) + x_6042) + r_6037), ((d_6044 * d_6044) * (1.6 - (0.6 * d_6044))));;
                    x_6042 = x_6042 + 1;
                }
                y_6043 = y_6043 + 1;
            }
        }
        y_3_8959 = 0.max((cy_2_8957 - r_6037));;
        'l3: while (y_3_8959 <= (64 - 1).min((cy_2_8957 + r_6037))) {
            x_3_8961 = 0.max((cx_2_8956 - r_6037));;
            'l4: while (x_3_8961 <= (128 - 1).min((cx_2_8956 + r_6037))) {
                'c4: {
                    d_3_8963 = (g_6040.get(((((((y_3_8959 - cy_2_8957) + r_6037) * n_6041) + x_3_8961) - cx_2_8956) + r_6037)) * a_6039);;
                    if !tr(d_3_8963) {
                        break 'c4;
                    }
                    i_6045 = (((y_3_8959 * 128) + x_3_8961) * 3);;
                    { let t2 = i_6045; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6038.get(0) * d_3_8963) * (1.0 - ((l_g_fb_5.geti(i_6045) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6045 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6038.get(1) * d_3_8963) * (1.0 - ((l_g_fb_5.geti((i_6045 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6045 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6038.get(2) * d_3_8963) * (1.0 - ((l_g_fb_5.geti((i_6045 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8961 = x_3_8961 + 1;
            }
            y_3_8959 = y_3_8959 + 1;
        }
    }

    fn f_dsc_839(&self, cx_6013: i64, cy_6014: i64, r_6015: f64, c_6016: &Arr<f64>, a_6017: f64, ymax_6018: i64) {
        let mut y_6019: i64 = 0;
        let mut h_6020: f64 = f64::NAN;
        let mut x_6021: i64 = 0;
        y_6019 = i64f(m::ceil(((cy_6014 as f64) - r_6015)));
        'l1: while ((y_6019 as f64) <= ((cy_6014 as f64) + r_6015)) {
            if (y_6019 > ymax_6018) {
                return;
            }
            h_6020 = m::sqrt(m::max(0.0, ((r_6015 * r_6015) - (((y_6019 - cy_6014) * (y_6019 - cy_6014)) as f64))));
            x_6021 = i64f(m::ceil(((cx_6013 as f64) - h_6020)));
            'l2: while ((x_6021 as f64) <= ((cx_6013 as f64) + h_6020)) {
                self.f_q_836((x_6021 as f64), (y_6019 as f64), &c_6016, a_6017);
                x_6021 = x_6021 + 1;
            }
            y_6019 = y_6019 + 1;
        }
    }

    fn f_glo_842_1(&self, cx_6035: i64, cy_6036: i64, r_6037: i64, c_6038: &Arr<f64>, a_6039: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6040: Ta<f32> = <Ta<f32>>::u();
        let mut n_6041: i64 = 0;
        let mut x_6042: i64 = 0;
        let mut y_6043: i64 = 0;
        let mut d_6044: f64 = f64::NAN;
        let mut i_6045: i64 = 0;
        let mut cx_2_8956: i64 = 0;
        let mut cy_2_8957: i64 = 0;
        let mut y_3_8959: i64 = 0;
        let mut x_3_8961: i64 = 0;
        let mut d_3_8963: f64 = f64::NAN;
        cx_2_8956 = cx_6035;;
        cy_2_8957 = cy_6036;;
        g_6040 = self.g_GM_5790.get((r_6037 as f64));
        n_6041 = ((2 * r_6037) + 1);
        if (a_6039 <= 0.01) {
            return;
        }
        if !g_6040.clone().some() {
            g_6040 = { let t0 = r_6037; let t1 = Ta::<f32>::new(((n_6041 * n_6041) as f64)); self.g_GM_5790.set((t0 as f64), t1.clone()); t1 };;
            y_6043 = (-r_6037);;
            'l1: while (y_6043 <= r_6037) {
                x_6042 = (-r_6037);;
                'l2: while (x_6042 <= r_6037) {
                    d_6044 = m::max(0.0, (1.0 - (m::sqrt((((x_6042 * x_6042) + (y_6043 * y_6043)) as f64)) / (r_6037 as f64))));;
                    g_6040.set(((((y_6043 + r_6037) * n_6041) + x_6042) + r_6037), ((d_6044 * d_6044) * (1.6 - (0.6 * d_6044))));;
                    x_6042 = x_6042 + 1;
                }
                y_6043 = y_6043 + 1;
            }
        }
        y_3_8959 = 0.max((cy_2_8957 - r_6037));;
        'l3: while (y_3_8959 <= (64 - 1).min((cy_2_8957 + r_6037))) {
            x_3_8961 = 0.max((cx_2_8956 - r_6037));;
            'l4: while (x_3_8961 <= (128 - 1).min((cx_2_8956 + r_6037))) {
                'c4: {
                    d_3_8963 = (g_6040.get(((((((y_3_8959 - cy_2_8957) + r_6037) * n_6041) + x_3_8961) - cx_2_8956) + r_6037)) * a_6039);;
                    if !tr(d_3_8963) {
                        break 'c4;
                    }
                    i_6045 = (((y_3_8959 * 128) + x_3_8961) * 3);;
                    { let t2 = i_6045; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6038.get(0) * d_3_8963) * (1.0 - ((l_g_fb_5.geti(i_6045) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6045 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6038.get(1) * d_3_8963) * (1.0 - ((l_g_fb_5.geti((i_6045 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6045 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6038.get(2) * d_3_8963) * (1.0 - ((l_g_fb_5.geti((i_6045 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8961 = x_3_8961 + 1;
            }
            y_3_8959 = y_3_8959 + 1;
        }
    }

    fn f_sm_830_1(&self, p_5972: f64, a_5973: i64, b_5974: i64) -> f64 {
        let mut t_5975: f64 = f64::NAN;
        t_5975 = self.f_clamp_828_0(((p_5972 - (a_5973 as f64)) / ((b_5974 - a_5973) as f64)), 0, 1);
        return ((t_5975 * t_5975) * (3.0 - (2.0 * t_5975)));
    }

    fn f_rainbow_886(&self) {
        let mut x_6260: i64 = 0;
        let mut y_6261: i64 = 0;
        let mut u_6262: f64 = f64::NAN;
        let mut RB_6263: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6264: f64 = f64::NAN;
        RB_6263 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![150.0, 110.0, 210.0]), Arr::<f64>::of(vec![90.0, 150.0, 230.0]), Arr::<f64>::of(vec![110.0, 200.0, 130.0]), Arr::<f64>::of(vec![250.0, 236.0, 120.0]), Arr::<f64>::of(vec![250.0, 180.0, 80.0]), Arr::<f64>::of(vec![240.0, 90.0, 80.0])]);
        a_6264 = (0.62 * self.f_sm_830_1(self.g_s_5842.r().d[7].get(), 0, 1));
        y_6261 = 0;;
        'l1: while (y_6261 < 40) {
            x_6260 = 22;;
            'l2: while (x_6260 < 104) {
                u_6262 = (m::sqrt(((((x_6260 - 62) * (x_6260 - 62)) + ((y_6261 - 42) * (y_6261 - 42))) as f64)) - 29.0);;
                if ((u_6262 >= 0.0) && (u_6262 < 6.0)) {
                    self.f_q_836((x_6260 as f64), (y_6261 as f64), &RB_6263.get(i64f(m::floor(u_6262))), a_6264);
                }
                x_6260 = x_6260 + 1;
            }
            y_6261 = y_6261 + 1;
        }
    }

    fn f_mod_833_0(&self, a_5980: f64, b_5981: i64) -> f64 {
        return (((a_5980 % (b_5981 as f64)) + (b_5981 as f64)) % (b_5981 as f64));
    }

    fn f_streak_876(&self, X_6197: f64, y_6198: i64, L_6199: i64, c_6200: &Arr<f64>, a_6201: f64, h_6202: i64) {
        let mut x_6203: i64 = 0;
        let mut u_6204: f64 = f64::NAN;
        let mut th_6205: f64 = f64::NAN;
        let mut j_6206: i64 = 0;
        x_6203 = 14.max(i64f(m::floor(X_6197)));;
        'l1: while ((x_6203 as f64) < m::min(112.0, (X_6197 + (L_6199 as f64)))) {
            u_6204 = (((x_6203 as f64) - X_6197) / (L_6199 as f64));;
            th_6205 = ((({ let t0 = h_6202; if (t0 != 0) { t0 } else { 2 } } as f64) * m::pow(m::sin((u_6204 * 3.141592653589793)), 0.5)) + (0.5 * m::sin(((u_6204 * 9.0) + (y_6198 as f64)))));;
            j_6206 = 0;;
            'l2: while ((j_6206 as f64) < th_6205) {
                self.f_q_836((x_6203 as f64), ((y_6198 + j_6206) as f64), &c_6200, a_6201);
                j_6206 = j_6206 + 1;
            }
            x_6203 = x_6203 + 1;
        }
    }

    fn f_skClear_884(&self, a_6253: f64) {
        let mut u_6254: Arr<f64> = <Arr<f64>>::u();
        u_6254 = self.f_mx_832_1(&self.g_P_5843.r().d[6].get(), &self.g_snow_5855.get(), 0.55);
        self.f_streak_876((self.f_mod_833_0((56.0 + (self.g_s_5842.r().d[20].get() * 0.5)), 170) - 50.0), 17, 44, &u_6254, (0.6 * a_6253), 2);
        self.f_streak_876((self.f_mod_833_0((92.0 + (self.g_s_5842.r().d[20].get() * 0.6)), 170) - 50.0), 12, 26, &u_6254, (0.5 * a_6253), 1);
    }

    fn f_sl_871(&self, i_6181: i64) -> f64 {
        return (1.0 - self.f_sm_830_1(self.g_s_5842.r().mv_.r().get(i_6181), 0, 1));
    }

    fn f_mod_833_1(&self, a_5980: i64, b_5981: i64) -> f64 {
        return ((((a_5980 as f64) % (b_5981 as f64)) + (b_5981 as f64)) % (b_5981 as f64));
    }

    fn f_mass_877(&self, M_6207: &Arr<[f64; 3]>, X_6208: i64, Y_6209: i64, K_6210: &Arr<Arr<f64>>, a_6211: f64) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let mut i_6212: i64 = 0;
        let mut x_6213: f64 = f64::NAN;
        let mut p_6214: [f64; 3] = <[f64; 3]>::u();
        let mut z_6215: [f64; 3] = <[f64; 3]>::u();
        let mut u_6216: f64 = f64::NAN;
        let mut tp_6217: i64 = 0;
        let mut bt_6218: i64 = 0;
        let mut y_6219: i64 = 0;
        let mut v_6220: f64 = f64::NAN;
        let mut u_2_8998: f64 = f64::NAN;
        i_6212 = 0;;
        'l1: while (i_6212 < (M_6207.len() - 1)) {
            p_6214 = M_6207.get(i_6212);;
            z_6215 = M_6207.get((i_6212 + 1));;
            x_6213 = p_6214[0];;
            'l2: while (x_6213 < z_6215[0]) {
                'c2: {
                    if ((((X_6208 as f64) + x_6213) < 14.0) || (((X_6208 as f64) + x_6213) >= 112.0)) {
                        break 'c2;
                    }
                    u_6216 = ((x_6213 - p_6214[0]) / (z_6215[0] - p_6214[0]));;
                    u_2_8998 = (if (u_6216 < 0.34) { 0.0 } else { (if (u_6216 < 0.67) { 0.5 } else { 1.0 }) });;
                    tp_6217 = i64f(m::round(self.f_lerp_829_0(p_6214[1], z_6215[1], u_2_8998)));;
                    bt_6218 = i64f(m::round(self.f_lerp_829_0(p_6214[2], z_6215[2], u_2_8998)));;
                    y_6219 = tp_6217;;
                    'l3: while (y_6219 < bt_6218) {
                        if ((Y_6209 + y_6219) > 40) {
                            break 'l3;
                        }
                        v_6220 = (((((y_6219 - tp_6217) as f64) / (((bt_6218 - tp_6217) + 2) as f64)) + (0.75 * (l_g_NZ_5814.getf(((self.f_mod_833_1((y_6219 + 20), 44) * 128.0) + self.f_mod_833_0((x_6213 + 9.0), 128))) - 0.5))) + (x_6213 * 0.003));;
                        self.f_q_836(((X_6208 as f64) + x_6213), ((Y_6209 + y_6219) as f64), &(if (y_6219 >= (bt_6218 - 1)) { K_6210.get(3) } else { (if (v_6220 < 0.34) { K_6210.get(0) } else { (if (v_6220 < 0.58) { K_6210.get(1) } else { (if (v_6220 < 0.82) { K_6210.get(2) } else { K_6210.get(3) }) }) }) }), a_6211);
                        y_6219 = y_6219 + 1;
                    }
                }
                x_6213 = x_6213 + 1.0;
            }
            i_6212 = i_6212 + 1;
        }
    }

    fn f_skPartly_885(&self, a_6255: f64, c1_6256: &Arr<f64>, c2_6257: &Arr<f64>, c3_6258: &Arr<f64>) {
        let mut X_6259: f64 = f64::NAN;
        X_6259 = (self.g_s_5842.r().d[20].get() * 0.35);
        self.f_mass_877(&self.g_CP1_5883, i64f(m::round(((self.f_mod_833_0((X_6259 + 104.0), 190) - 62.0) - (a_6255 * 100.0)))), 8, &Arr::<Arr<f64>>::of(vec![c1_6256.clone(), c1_6256.clone(), c2_6257.clone(), c3_6258.clone()]), 1.0);
        self.f_mass_877(&self.g_CP2_5884, i64f(m::round(((self.f_mod_833_0(((X_6259 * 0.7) + 146.0), 180) - 40.0) + (a_6255 * 120.0)))), 16, &Arr::<Arr<f64>>::of(vec![c1_6256.clone(), c2_6257.clone(), c2_6257.clone(), c3_6258.clone()]), 1.0);
    }

    fn f_skGale_879(&self, a_6225: f64, c1_6226: &Arr<f64>, c2_6227: &Arr<f64>, c3_6228: &Arr<f64>) {
        let mut i_6229: i64 = 0;
        let mut j_6230: i64 = 0;
        let mut x_6231: i64 = 0;
        let mut u_6232: f64 = f64::NAN;
        let mut L_6233: f64 = f64::NAN;
        let mut X_6234: f64 = f64::NAN;
        let mut y_6235: f64 = f64::NAN;
        let mut o_6236: f64 = f64::NAN;
        i_6229 = 0;;
        'l1: while (i_6229 < 3) {
            u_6232 = (self.f_mod_833_0(((((i_6229 * 62) + 34) as f64) + (self.g_s_5842.r().d[20].get() * (1.5 + ((i_6229 as f64) * 0.3)))), 200) - 72.0);;
            j_6230 = 0;;
            'l2: while (j_6230 < 5) {
                L_6233 = (((62 - (i_6229 * 14)) as f64) * (0.42 + (0.58 * self.f_hs_831_0((((i_6229 * 5) as f64) + ((j_6230 as f64) * 2.3))))));;
                o_6236 = (self.f_hs_831_0((((i_6229 * 3) as f64) + ((j_6230 as f64) * 1.9))) * 22.0);;
                x_6231 = 0;;
                'l3: while ((x_6231 as f64) < L_6233) {
                    X_6234 = (((x_6231 as f64) + o_6236) / 60.0);;
                    y_6235 = (((vg(&([21.0, 12.0, 26.0]), i_6229) + (j_6230 as f64)) - (9.0 * X_6234)) + ((2.4 * X_6234) * X_6234));;
                    self.f_q_836(((u_6232 + o_6236) + (x_6231 as f64)), y_6235, &(if (j_6230 < 2) { c1_6226.clone() } else { (if (j_6230 < 4) { c2_6227.clone() } else { c3_6228.clone() }) }), ((0.85 * a_6225) * m::min(1.0, ((L_6233 - (x_6231 as f64)) / 9.0))));
                    if ((x_6231 > 5) && ((x_6231 as f64) < (L_6233 * 0.6))) {
                        self.f_q_836(((u_6232 + o_6236) + (x_6231 as f64)), (y_6235 + 1.0), &(if (j_6230 < 1) { c1_6226.clone() } else { (if (j_6230 < 3) { c2_6227.clone() } else { c3_6228.clone() }) }), (0.85 * a_6225));
                    }
                    x_6231 = x_6231 + 1;
                }
                j_6230 = j_6230 + 1;
            }
            i_6229 = i_6229 + 1;
        }
    }

    fn f_bar_837_0(&self, x_5997: i64, y_5998: i64, w_5999: i64, h_6000: i64, c_6001: &Arr<f64>, a_6002: f64) {
        let mut j_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut x_2_8941: i64 = 0;
        let mut y_2_8942: i64 = 0;
        let mut w_2_8943: i64 = 0;
        x_2_8941 = x_5997;;
        y_2_8942 = y_5998;;
        w_2_8943 = w_5999;;
        j_6003 = 0;
        'l1: while (j_6003 < h_6000) {
            i_6004 = 0;
            'l2: while (i_6004 < w_2_8943) {
                self.f_q_836(((x_2_8941 + i_6004) as f64), ((y_2_8942 + j_6003) as f64), &c_6001, a_6002);
                i_6004 = i_6004 + 1;
            }
            j_6003 = j_6003 + 1;
        }
    }

    fn f_skDull_880(&self, a_6237: f64) {
        let mut x_6238: i64 = 0;
        let mut y_6239: i64 = 0;
        let mut h_6240: f64 = f64::NAN;
        let mut u_6241: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9015: i64 = 0;
        u_6241 = self.f_mx_832_1(&self.g_P_5843.r().d[3].get(), &self.g_P_5843.r().d[4].get(), 0.4);
        x_6238 = 14;;
        'l1: while (x_6238 < 112) {
            h_6240 = ((6.0 + (2.4 * m::sin((((x_6238 as f64) * 0.045) + (self.g_s_5842.r().d[20].get() * 0.06))))) + (1.2 * m::sin((((x_6238 as f64) * 0.11) + 2.0))));;
            y_6239 = 0;;
            'l2: while ((y_6239 as f64) < h_6240) {
                self.f_q_836((x_6238 as f64), (y_6239 as f64), &self.g_P_5843.r().d[3].get(), (0.6 * a_6237));
                y_6239 = y_6239 + 1;
            }
            x_6238 = x_6238 + 1;
        }
        self.f_streak_876((self.f_mod_833_0((100.0 + (self.g_s_5842.r().d[20].get() * 0.5)), 200) - 80.0), 11, 66, &u_6241, (0.6 * a_6237), 4);
        self.f_streak_876((self.f_mod_833_0((10.0 + (self.g_s_5842.r().d[20].get() * 0.4)), 200) - 80.0), 19, 78, &u_6241, (0.45 * a_6237), 2);
        if (self.g_wu_5849.get() > 0.02) {
            y_3_9015 = 0;;
            'l3: while (y_3_9015 < 3) {
                self.f_bar_837_0((56 - (y_3_9015 * 3)), (22 + y_3_9015), (24 + (y_3_9015 * 6)), 1, &self.f_mx_832_6(&self.g_low_5854.get(), [255.0, 120.0, 60.0], 0.25), ((0.8 * a_6237) * self.g_wu_5849.get()));
                y_3_9015 = y_3_9015 + 1;
            }
        }
    }

    fn f_hem_888(&self, a_6272: f64, k_6273: i64, d_6274: i64, am_6275: f64, n_6276: i64) {
        let mut x_6277: i64 = 0;
        let mut y_6278: i64 = 0;
        let mut h_6279: f64 = f64::NAN;
        let mut u_6280: Arr<f64> = <Arr<f64>>::u();
        let mut u2_6281: Arr<f64> = <Arr<f64>>::u();
        let mut X_6282: f64 = f64::NAN;
        let mut v_6283: f64 = f64::NAN;
        u_6280 = self.f_mx_832_1(&self.g_P_5843.r().d[3].get(), &self.g_ik_5853.get(), 0.12);
        u2_6281 = self.f_mx_832_1(&self.g_P_5843.r().d[3].get(), &self.g_P_5843.r().d[4].get(), 0.6);
        X_6282 = (self.g_s_5842.r().d[20].get() * 0.5);
        x_6277 = 14;;
        'l1: while (x_6277 < 112) {
            v_6283 = (((x_6277 as f64) + X_6282) / (n_6276 as f64));;
            h_6279 = (((((d_6274 as f64) + ((((if (k_6273 != 0) { (-1) } else { 1 }) * 5) as f64) * m::sin((((x_6277 - 50) as f64) * 0.036)))) + ((am_6275 * (self.f_hs_831_0((((i64f(m::floor(v_6283)) as f64) * 2.3) + (k_6273 as f64))) - 0.5)) * 2.0)) + (2.0 * m::sin((((x_6277 as f64) + X_6282) * 0.06)))) - (a_6272 * ((d_6274 + 14) as f64)));;
            y_6278 = 0;;
            'l2: while ((y_6278 as f64) < h_6279) {
                self.f_q_836((x_6277 as f64), (y_6278 as f64), &(if ((y_6278 as f64) > ((h_6279 - 2.0) - (3.0 * self.f_hs_831_1((i64f(m::floor((v_6283 / 2.0))) * 5))))) { u2_6281.clone() } else { u_6280.clone() }), 0.9);
                y_6278 = y_6278 + 1;
            }
            x_6277 = x_6277 + 1;
        }
    }

    fn f_skPour_881(&self, a_6242: f64) {
        let mut x_6243: i64 = 0;
        let mut y_6244: i64 = 0;
        let mut u_6245: f64 = f64::NAN;
        let mut h_6246: f64 = f64::NAN;
        let mut X_6247: Arr<f64> = <Arr<f64>>::u();
        let mut c5_6248: Arr<f64> = <Arr<f64>>::u();
        c5_6248 = self.f_mx_832_1(&self.g_P_5843.r().d[5].get(), &self.g_P_5843.r().d[4].get(), 0.5);
        x_6243 = 14;;
        'l1: while (x_6243 < 112) {
            u_6245 = self.f_hs_831_0(((i64f(m::floor((((x_6243 + i64f(m::floor((self.g_s_5842.r().d[20].get() * 0.7)))) as f64) / 6.0))) as f64) * 1.7));;
            h_6246 = (16.0 + (16.0 * u_6245));;
            X_6247 = (if (u_6245 > 0.5) { self.g_P_5843.r().d[3].get() } else { c5_6248.clone() });;
            y_6244 = 0;;
            'l2: while ((y_6244 as f64) < h_6246) {
                self.f_q_836((x_6243 as f64), (y_6244 as f64), &X_6247, ((0.36 * a_6242) * (1.0 - (((y_6244 as f64) / h_6246) * 0.6))));
                y_6244 = y_6244 + 1;
            }
            x_6243 = x_6243 + 1;
        }
    }

    fn f_skHail_882(&self, a_6249: f64) {
        let mut u_6250: [f64; 3] = <[f64; 3]>::u();
        u_6250 = self.f_mx_832_0(&self.g_P_5843.r().d[3].get(), &self.g_P_5843.r().d[4].get(), 0.5);
        self.f_mass_877(&self.g_CH1_5885, i64f(m::round((50.0 + (a_6249 * 70.0)))), 0, &Arr::<Arr<f64>>::of(vec![self.f_mx_832_3(u_6250, &self.g_P_5843.r().d[5].get(), 0.4), self.f_mx_832_3(u_6250, &self.g_P_5843.r().d[5].get(), 0.26), self.f_mx_832_3(u_6250, &self.g_P_5843.r().d[5].get(), 0.12), self.f_mx_832_3(u_6250, &self.g_ik_5853.get(), 0.14)]), 1.0);
    }

    fn f_skSnow_883(&self, a_6251: f64) {
        let mut u_6252: Arr<f64> = <Arr<f64>>::u();
        u_6252 = self.f_mx_832_6(&self.g_P_5843.r().d[5].get(), self.g_WHITE_5864, (0.35 * self.g_wd_5848.get()));
        self.f_streak_876((self.f_mod_833_0((90.0 + (self.g_s_5842.r().d[20].get() * 0.3)), 220) - 90.0), 7, 78, &u_6252, (0.5 * a_6251), 4);
        self.f_streak_876((self.f_mod_833_0((10.0 + (self.g_s_5842.r().d[20].get() * 0.3)), 220) - 90.0), 17, 90, &u_6252, (0.45 * a_6251), 4);
    }

    fn f_lum_601(&self, c_3880: &Arr<f64>) -> f64 {
        return ((((c_3880.get(0) * 0.3) + (c_3880.get(1) * 0.59)) + (c_3880.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3881: &R<S18>, hw_3882: [f64; 3], sky_3883: &Arr<Arr<f64>>, tones_3884: &Arr<[f64; 3]>) {
        let mut c_3885: Ta<f64> = <Ta<f64>>::u();
        let mut i_3886: i64 = 0;
        let mut n_3887: i64 = 0;
        let mut u_3888: f64 = f64::NAN;
        let mut k_3889: i64 = 0;
        let mut a_3890: Arr<f64> = <Arr<f64>>::u();
        let mut b_3891: Arr<f64> = <Arr<f64>>::u();
        let mut s_3892: f64 = f64::NAN;
        let mut g_3893: f64 = f64::NAN;
        let mut u_2_8006: f64 = f64::NAN;
        let mut u_4_8008: f64 = f64::NAN;
        let mut n_2_8010: i64 = 0;
        let mut n_3_8011: i64 = 0;
        c_3885 = f_3881.c_.get();
        i_3886 = 0;;
        'l1: while (i_3886 < 8) {
            if tones_3884.clone().some() {
                u_3888 = (((i_3886 as f64) / 7.0) * ((tones_3884.len() - 1) as f64));;
                k_3889 = (tones_3884.len() - 2).min(i64f(m::floor(u_3888)));;
                u_3888 = (u_3888 - (k_3889 as f64));;
                n_3887 = 0;;
                'l2: while (n_3887 < 3) {
                    c_3885.set(((i_3886 * 3) + n_3887), (vg(&tones_3884.at(k_3889), n_3887) + ((vg(&tones_3884.at((k_3889 + 1)), n_3887) - vg(&tones_3884.at(k_3889), n_3887)) * u_3888)));;
                    n_3887 = n_3887 + 1;
                }
            } else {
                n_2_8010 = 0;;
                'l3: while (n_2_8010 < 3) {
                    c_3885.set(((i_3886 * 3) + n_2_8010), (((vg(&self.g_RAMP_3711.at(0).at(i_3886), n_2_8010) * hw_3882[0]) + (vg(&self.g_RAMP_3711.at(1).at(i_3886), n_2_8010) * hw_3882[1])) + (vg(&self.g_RAMP_3711.at(2).at(i_3886), n_2_8010) * hw_3882[2])));;
                    n_2_8010 = n_2_8010 + 1;
                }
                if sky_3883.clone().some() {
                    a_3890 = sky_3883.get(0);;
                    b_3891 = sky_3883.get((sky_3883.len() - 1));;
                    f_3881.q_.r().set(0, c_3885.get((i_3886 * 3)));;
                    f_3881.q_.r().set(1, c_3885.get(((i_3886 * 3) + 1)));;
                    f_3881.q_.r().set(2, c_3885.get(((i_3886 * 3) + 2)));;
                    u_2_8006 = ((i_3886 as f64) / 7.0);;
                    g_3893 = (self.f_lum_601(&f_3881.q_.get()) / ((self.f_lum_601(&a_3890) * (1.0 - u_2_8006)) + (self.f_lum_601(&b_3891) * u_2_8006)));;
                    n_3_8011 = 0;;
                    'l4: while (n_3_8011 < 3) {
                        s_3892 = m::min(255.0, (((a_3890.get(n_3_8011) * (1.0 - u_2_8006)) + (b_3891.get(n_3_8011) * u_2_8006)) * g_3893));;
                        { let t0 = ((i_3886 * 3) + n_3_8011); let t1 = c_3885.get(t0); let t2 = (t1 + ((s_3892 - c_3885.get(((i_3886 * 3) + n_3_8011))) * f_3881.tint_.get())); c_3885.set(t0, t2);  };
                        n_3_8011 = n_3_8011 + 1;
                    }
                }
            }
            i_3886 = i_3886 + 1;
        }
        'l5: while (i_3886 < 11) {
            u_4_8008 = vg(&([0.5, 0.85, 1.0]), (i_3886 - 8));;
            c_3885.set((i_3886 * 3), (c_3885.get(21) + ((255.0 - c_3885.get(21)) * u_4_8008)));;
            c_3885.set(((i_3886 * 3) + 1), (c_3885.get(22) + ((251.0 - c_3885.get(22)) * u_4_8008)));;
            c_3885.set(((i_3886 * 3) + 2), (c_3885.get(23) + (((240.0 + (14.0 * hw_3882[2])) - c_3885.get(23)) * u_4_8008)));;
            i_3886 = i_3886 + 1;
        }
    }

    fn f_boil_600(&self, f_3847: &R<S18>, hw_3848: [f64; 3]) {
        let mut m_3849: R<S20> = <R<S20>>::u();
        let mut w_3850: f64 = f64::NAN;
        let mut h_3851: f64 = f64::NAN;
        let mut s_3852: f64 = f64::NAN;
        let mut A_3853: Ta<f32> = <Ta<f32>>::u();
        let mut H_3854: Ta<f32> = <Ta<f32>>::u();
        let mut U_3855: Ta<f32> = <Ta<f32>>::u();
        let mut r_3856: f64 = f64::NAN;
        let mut x_3857: i64 = 0;
        let mut y_3858: f64 = f64::NAN;
        let mut p_3859: f64 = f64::NAN;
        let mut q_3860: f64 = f64::NAN;
        let mut X_3861: f64 = f64::NAN;
        let mut Y_3862: f64 = f64::NAN;
        let mut i_3863: i64 = 0;
        let mut j_3864: i64 = 0;
        let mut u_3865: f64 = f64::NAN;
        let mut v_3866: f64 = f64::NAN;
        let mut a_3867: f64 = f64::NAN;
        let mut b_3868: f64 = f64::NAN;
        let mut c_3869: f64 = f64::NAN;
        let mut d_3870: f64 = f64::NAN;
        let mut e_3871: f64 = f64::NAN;
        let mut t_3872: f64 = f64::NAN;
        let mut fx_3873: f64 = f64::NAN;
        let mut fy_3874: f64 = f64::NAN;
        let mut ax_3875: f64 = f64::NAN;
        let mut ay_3876: f64 = f64::NAN;
        let mut hu_3877: f64 = f64::NAN;
        let mut hd_3878: f64 = f64::NAN;
        let mut g_3879: f64 = f64::NAN;
        let mut q_2_7993: f64 = f64::NAN;
        m_3849 = f_3847.m_.get();
        w_3850 = m_3849.w_.get();
        h_3851 = m_3849.h_.get();
        s_3852 = (w_3850 + 2.0);
        A_3853 = m_3849.A_.get();
        H_3854 = m_3849.H_.get();
        U_3855 = m_3849.U_.get();
        r_3856 = f_3847.row_.get();
        t_3872 = (f_3847.t_.get() + f_3847.id_.get());
        fx_3873 = (0.17 / m_3849.sx_.get());
        fy_3874 = (0.17 / m_3849.sy_.get());
        ax_3875 = (2.5 * m_3849.sx_.get());
        ay_3876 = (2.1 * m_3849.sy_.get());
        hu_3877 = hw_3848[1];
        hd_3878 = (hw_3848[0] + hw_3848[2]);
        y_3858 = (if tr(f_3847.fresh_.get()) { 0.0 } else { r_3856 });;
        'l1: while (y_3858 < h_3851) {
            g_3879 = (1.0 - ((0.6 * y_3858) / h_3851));;
            x_3857 = 0;;
            'l2: while ((x_3857 as f64) < w_3850) {
                'c2: {
                    p_3859 = ((y_3858 * w_3850) + (x_3857 as f64));;
                    q_3860 = ((((y_3858 + 1.0) * s_3852) + (x_3857 as f64)) + 1.0);;
                    if (((((A_3853.getf(q_3860) + A_3853.getf((q_3860 - 1.0))) + A_3853.getf((q_3860 + 1.0))) + A_3853.getf((q_3860 - s_3852))) + A_3853.getf((q_3860 + s_3852))) == 0.0) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    X_3861 = (((x_3857 + 1) as f64) + ((self.f_nz_591(((x_3857 as f64) * fx_3873), ((y_3858 * fy_3874) + (t_3872 * 0.1))) * ax_3875) * g_3879));;
                    Y_3862 = ((y_3858 + 1.0) + ((self.f_nz_591((((x_3857 as f64) * fx_3873) + 31.0), (((y_3858 * fy_3874) + (t_3872 * 0.13)) + 9.0)) * ay_3876) * g_3879));;
                    if (X_3861 < 1.0) {
                        X_3861 = 1.0;;
                    } else {
                        if (X_3861 > w_3850) {
                            X_3861 = w_3850;;
                        }
                    }
                    if (Y_3862 < 1.0) {
                        Y_3862 = 1.0;;
                    } else {
                        if (Y_3862 > h_3851) {
                            Y_3862 = h_3851;;
                        }
                    }
                    i_3863 = (i32f(X_3861) | i32i(0));;
                    j_3864 = (i32f(Y_3862) | i32i(0));;
                    u_3865 = (X_3861 - (i_3863 as f64));;
                    v_3866 = (Y_3862 - (j_3864 as f64));;
                    q_2_7993 = (((j_3864 as f64) * s_3852) + (i_3863 as f64));;
                    a_3867 = ((A_3853.getf(q_2_7993) * (1.0 - u_3865)) * (1.0 - v_3866));;
                    b_3868 = ((A_3853.getf((q_2_7993 + 1.0)) * u_3865) * (1.0 - v_3866));;
                    c_3869 = ((A_3853.getf((q_2_7993 + s_3852)) * (1.0 - u_3865)) * v_3866);;
                    d_3870 = ((A_3853.getf(((q_2_7993 + s_3852) + 1.0)) * u_3865) * v_3866);;
                    e_3871 = (((a_3867 + b_3868) + c_3869) + d_3870);;
                    if (e_3871 < 0.05) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    m_3849.a_.r().setf(p_3859, (if (e_3871 > 0.72) { 1.0 } else { ((e_3871 - 0.05) * 1.49) }));;
                    m_3849.t_.r().setf(p_3859, (((((((H_3854.getf(q_2_7993) * a_3867) + (H_3854.getf((q_2_7993 + 1.0)) * b_3868)) + (H_3854.getf((q_2_7993 + s_3852)) * c_3869)) + (H_3854.getf(((q_2_7993 + s_3852) + 1.0)) * d_3870)) * hd_3878) + (((((U_3855.getf(q_2_7993) * a_3867) + (U_3855.getf((q_2_7993 + 1.0)) * b_3868)) + (U_3855.getf((q_2_7993 + s_3852)) * c_3869)) + (U_3855.getf(((q_2_7993 + s_3852) + 1.0)) * d_3870)) * hu_3877)) / e_3871));;
                }
                x_3857 = x_3857 + 1;
            }
            y_3858 = (y_3858 + ((if tr(f_3847.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3847.row_.set(((r_3856 + 1.0) % 3.0));;
        f_3847.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3894: &R<S18>, x_3895: i64) -> f64 {
        return f_3894.ground_.get();
    }

    fn f_rain_604(&self, f_3896: &R<S18>, buf_3897: &Ta<u8>, bw_3898: f64, bh_3899: f64, X_3900: i64, mask_3901: &Arr<f64>) {
        let mut m_3902: R<S20> = <R<S20>>::u();
        let mut R_3903: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3904: i64 = 0;
        let mut x_3905: i64 = 0;
        let mut y_3906: f64 = f64::NAN;
        let mut r_3907: [f64; 4] = <[f64; 4]>::u();
        let mut a_3908: f64 = f64::NAN;
        let mut e_3909: f64 = f64::NAN;
        let mut j_3910: f64 = f64::NAN;
        let mut d_3911: i64 = 0;
        let mut xs_3912: i64 = 0;
        let mut x0_3913: f64 = f64::NAN;
        let mut x1_3914: f64 = f64::NAN;
        let mut sl_3915: f64 = f64::NAN;
        let mut n_3916: f64 = f64::NAN;
        let mut c_3917: Ta<f64> = <Ta<f64>>::u();
        let mut K_3918: f64 = f64::NAN;
        m_3902 = f_3896.m_.get();
        R_3903 = m_3902.rn_.get();
        c_3917 = f_3896.c_.get();
        K_3918 = (148.0 * m_3902.sx_.get());
        i_3904 = 0;;
        'l1: while (i_3904 < R_3903.len()) {
            r_3907 = R_3903.get(i_3904);;
            x0_3913 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[1]) } else { (r_3907[0] + 10.0) }) * m_3902.sx_.get());;
            x1_3914 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[0]) } else { (r_3907[1] + 10.0) }) * m_3902.sx_.get());;
            sl_3915 = (((if m_3902.fl_.get() { (-1) } else { 1 }) as f64) * r_3907[3]);;
            x_3905 = i64f(m::ceil(x0_3913));;
            'l2: while (((x_3905 as f64) < x1_3914) && ((x_3905 as f64) < K_3918)) {
                'c2: {
                    if (m_3902.by_.r().geti(x_3905) < 0) {
                        break 'c2;
                    }
                    e_3909 = ((m::min(m::min(1.0, ((((x_3905 as f64) - x0_3913) + 1.0) / (7.0 * m_3902.sx_.get()))), ((x1_3914 - (x_3905 as f64)) / (7.0 * m_3902.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3905 as f64) * 0.23) / m_3902.sx_.get()) + 7.0), ((f_3896.t_.get() * 0.14) + ((i_3904 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3905 as f64) * 0.7), ((f_3896.t_.get() * 0.3) + 20.0))))) * f_3896.rain_.get());;
                    if (e_3909 <= 0.02) {
                        break 'c2;
                    }
                    y_3906 = (m_3902.Y_.get() + (m_3902.by_.r().geti(x_3905) as f64));;
                    n_3916 = m::min((r_3907[2] * m_3902.sy_.get()), ((self.f_gnd_603_0(&f_3896, (x_3905 + X_3900)) - y_3906) + 1.0));;
                    d_3911 = 0;;
                    'l3: while ((d_3911 as f64) < n_3916) {
                        'c3: {
                            xs_3912 = ((X_3900 + x_3905) - i64f(m::round(((((y_3906 + (d_3911 as f64)) - m_3902.Y_.get()) - (26.0 * m_3902.sy_.get())) * sl_3915))));;
                            if (((((((xs_3912 as f64) < f_3896.x0_.get()) || ((xs_3912 as f64) >= f_3896.x1_.get())) || ((y_3906 + (d_3911 as f64)) < f_3896.y0_.get())) || ((y_3906 + (d_3911 as f64)) >= f_3896.y1_.get())) || ((y_3906 + (d_3911 as f64)) >= bh_3899)) || (mask_3901.clone().some() && !tr(mask_3901.getf((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)))))) {
                                break 'c3;
                            }
                            a_3908 = (e_3909 * (1.0 - ((d_3911 as f64) / n_3916)));;
                            j_3910 = ((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)) * 3.0);;
                            { let t0 = j_3910; let t1 = buf_3897.getif(t0); let t2 = ((t1 as f64) + ((c_3917.get(6) - (buf_3897.getif(j_3910) as f64)) * a_3908)); buf_3897.setf(t0, t2);  };
                            { let t3 = (j_3910 + 1.0); let t4 = buf_3897.getif(t3); let t5 = ((t4 as f64) + ((c_3917.get(7) - (buf_3897.getif((j_3910 + 1.0)) as f64)) * a_3908)); buf_3897.setf(t3, t5);  };
                            { let t6 = (j_3910 + 2.0); let t7 = buf_3897.getif(t6); let t8 = ((t7 as f64) + ((c_3917.get(8) - (buf_3897.getif((j_3910 + 2.0)) as f64)) * a_3908)); buf_3897.setf(t6, t8);  };
                        }
                        d_3911 = d_3911 + 1;
                    }
                }
                x_3905 = x_3905 + 1;
            }
            i_3904 = i_3904 + 1;
        }
    }

    fn f_R_607(&self, sd_3925: f64, r_3936: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3925, (50 + { let o_ = r_3936.get(); r_3936.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3950: i64, y_3951: f64, a_3952: f64, f_3919: &R<S18>) {
        if (f_3919.pn_.get() < 200.0) {
            f_3919.pp_.r().setif((f_3919.pn_.get() * 2.0), x_3950);;
            f_3919.pp_.r().setf(((f_3919.pn_.get() * 2.0) + 1.0), y_3951);;
            { let t0 = f_3919.pa_.get(); let t2 = {  let t1 = f_3919.pn_.get(); let n_ = t1 + 1.0; f_3919.pn_.set(n_); t1 }; let t3 = a_3952; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3919: &R<S18>, X_3920: i64, bw_3921: f64, bh_3922: f64, mask_3923: &Arr<f64>) {
        let mut m_3924: R<S20> = <R<S20>>::u();
        let mut sd_3925: f64 = f64::NAN;
        let mut i_3926: i64 = 0;
        let mut k_3927: i64 = 0;
        let mut x_3928: i64 = 0;
        let mut y_3929: f64 = f64::NAN;
        let mut y0_3930: f64 = f64::NAN;
        let mut g_3931: f64 = f64::NAN;
        let mut n_3932: i64 = 0;
        let mut d_3933: i64 = 0;
        let mut v_3934: f64 = f64::NAN;
        let mut run_3935: f64 = f64::NAN;
        let r_3936 = Cell::new(0);
        let mut bn_3937: i64 = 0;
        let mut bx_3938: f64 = f64::NAN;
        let mut by_3939: f64 = f64::NAN;
        let mut len_3940: f64 = f64::NAN;
        let mut ok_3941: i64 = 0;
        let mut S_3942: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3943: i64 = 0;
        let mut best_3944: i64 = 0;
        let mut bo_3945: f64 = f64::NAN;
        let mut xx_3946: f64 = f64::NAN;
        let mut lean_3947: f64 = f64::NAN;
        let mut lean_2_8029: f64 = f64::NAN;
        let mut run_2_8030: i64 = 0;
        let mut x_3_8032: i64 = 0;
        let mut k_3_8034: i64 = 0;
        let mut k_4_8035: f64 = f64::NAN;
        let mut k_5_8036: i64 = 0;
        let mut k_6_8037: i64 = 0;
        let mut k_7_8038: i64 = 0;
        let mut y0_3_8040: f64 = f64::NAN;
        let mut g_3_8042: f64 = f64::NAN;
        let mut n_3_8044: f64 = f64::NAN;
        let mut y_3_8047: f64 = f64::NAN;
        let mut y_4_8048: i64 = 0;
        let mut v_3_8050: f64 = f64::NAN;
        let mut v_4_8051: f64 = f64::NAN;
        let mut xx_2_8052: f64 = f64::NAN;
        let mut d_2_8053: i64 = 0;
        let mut i_3_8055: i64 = 0;
        let mut bn_3_8057: i64 = 0;
        m_3924 = f_3919.m_.get();
        sd_3925 = ((f_3919.id_.get() + (f_3919.storm_.get() * 31.0)) + (f_3919.nb_.get() * 7.0));
        r_3936.set(0);
        S_3942 = Arr::<[f64; 3]>::of(vec![]);
        best_3944 = (-1);
        bo_3945 = -1.0;
        f_3919.pn_.set(0.0);;
        f_3919.bid_.set(f_3919.nb_.get());;
        lean_3947 = ((f_3919.free_.get()[0] + f_3919.free_.get()[1]) / 2.0);;
        run_3935 = (((f_3919.free_.get()[1] - f_3919.free_.get()[0]) * 0.5) + 6.0);;
        tr_3943 = 0;;
        'l1: while (tr_3943 < 18) {
            'c1: {
                x_3928 = i64f(m::round((lean_3947 + (((self.f_R_607(sd_3925, &r_3936) * 2.0) - 1.0) * run_3935))));;
                if (((x_3928 as f64) < (f_3919.x0_.get() + 4.0)) || ((x_3928 as f64) > (f_3919.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3927 = (x_3928 - X_3920);;
                if (((k_3927 < 0) || ((k_3927 as f64) >= m_3924.w_.get())) || (m_3924.by_.r().geti(k_3927) < 0)) {
                    break 'c1;
                }
                y0_3930 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3927) as f64));;
                g_3931 = self.f_gnd_603_0(&f_3919, x_3928);;
                ok_3941 = { let a_ = 0; n_3932 = a_; a_ };;
                y_3929 = y0_3930;;
                'l2: while (y_3929 < g_3931) {
                    n_3932 = n_3932 + 1;
                    if (!mask_3923.clone().some() || ((tr(mask_3923.getf(((y_3929 * bw_3921) + (x_3928 as f64)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) + 2.0)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) - 2.0))))) {
                        ok_3941 = ok_3941 + 1;
                    }
                    y_3929 = y_3929 + 1.0;
                }
                if (n_3932 < 4) {
                    break 'c1;
                }
                v_3934 = (((((ok_3941 as f64) / (n_3932 as f64)) + (0.35 * m::min(1.0, (((m_3924.by_.r().geti(k_3927) - m_3924.ty_.r().geti(k_3927)) as f64) / (17.0 * m_3924.sy_.get()))))) - ((0.25 * m::abs(((x_3928 as f64) - f_3919.px_.get()))) / (f_3919.x1_.get() - f_3919.x0_.get()))) + (0.1 * self.f_R_607(sd_3925, &r_3936)));;
                if ((((ok_3941 as f64) / (n_3932 as f64)) > 0.6) && (v_3934 > bo_3945)) {
                    bo_3945 = v_3934;;
                    best_3944 = x_3928;;
                }
            }
            tr_3943 = tr_3943 + 1;
        }
        if (best_3944 < 0) {
            return;
        }
        x_3_8032 = best_3944;;
        k_3_8034 = (x_3_8032 - X_3920);;
        y0_3_8040 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3_8034) as f64));;
        g_3_8042 = self.f_gnd_603_0(&f_3919, x_3_8032);;
        f_3919.bx_.set((x_3_8032 as f64));;
        f_3919.by_.set(y0_3_8040);;
        n_3_8044 = (g_3_8042 - y0_3_8040);;
        lean_2_8029 = ((self.f_R_607(sd_3925, &r_3936) - 0.5) * 0.7);;
        v_3_8050 = 0.0;;
        run_2_8030 = 0;;
        xx_3946 = (x_3_8032 as f64);;
        d_3933 = (if (self.f_R_607(sd_3925, &r_3936) < 0.5) { (-1) } else { 1 });;
        y_3_8047 = (y0_3_8040 - 3.0);;
        'l3: while (y_3_8047 < g_3_8042) {
            if ({ let o_ = run_2_8030; run_2_8030 = o_ - 1; o_ } <= 0) {
                d_3933 = (if (m::abs((xx_3946 - (x_3_8032 as f64))) > (3.0 + (n_3_8044 * 0.2))) { (if (xx_3946 > (x_3_8032 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3925, &r_3936) < 0.72) { (-d_3933) } else { d_3933 }) });;
                k_4_8035 = self.f_R_607(sd_3925, &r_3936);;
                v_3_8050 = (((d_3933 as f64) * (if (k_4_8035 < 0.3) { 0.2 } else { (if (k_4_8035 < 0.65) { 0.5 } else { (if (k_4_8035 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8029);;
                run_2_8030 = (if ((v_3_8050 * v_3_8050) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 3.6)))) });;
            }
            i_3926 = i64f(m::round(xx_3946));;
            xx_3946 = self.f_cl_590_0((xx_3946 + v_3_8050), (f_3919.x0_.get() + 1.0), (f_3919.x1_.get() - 2.0));;
            k_5_8036 = i64f(m::round(xx_3946));;
            self.f_put_606(i_3926, y_3_8047, (if (y_3_8047 < y0_3_8040) { (0.35 + (0.2 * ((y_3_8047 - y0_3_8040) + 3.0))) } else { 1.0 }), &f_3919);
            if ((k_5_8036 - i_3926).abs() > 1) {
                bn_3937 = (i_3926 + (if (k_5_8036 > i_3926) { 1 } else { (-1) }));;
                'l4: while (bn_3937 != k_5_8036) {
                    self.f_put_606(bn_3937, y_3_8047, (if (y_3_8047 < y0_3_8040) { 0.4 } else { 1.0 }), &f_3919);
                    bn_3937 = (bn_3937 + (if (k_5_8036 > i_3926) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3942.push([(i_3926 as f64), y_3_8047, v_3_8050]);
            y_3_8047 = y_3_8047 + 1.0;
        }
        bn_3_8057 = (if (n_3_8044 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 2.99)))) });;
        i_3_8055 = 0;;
        'l5: while (i_3_8055 < bn_3_8057) {
            'c5: {
                k_6_8037 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8055 as f64) + (self.f_R_607(sd_3925, &r_3936) * 0.8))) / (bn_3_8057 as f64))) * n_3_8044))));;
                if (k_6_8037 >= (S_3942.len() - 2)) {
                    break 'c5;
                }
                bx_3938 = S_3942.at(k_6_8037)[0];;
                by_3939 = S_3942.at(k_6_8037)[1];;
                d_2_8053 = (if ((i_3_8055 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3925, 3) < 0.5) {
                    d_2_8053 = (-d_2_8053);;
                }
                len_3940 = m::min(((g_3_8042 - 1.0) - by_3939), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3925, &r_3936))) * n_3_8044)))) as f64));;
                v_4_8051 = ((d_2_8053 as f64) * (0.8 + (self.f_R_607(sd_3925, &r_3936) * 0.7)));;
                xx_2_8052 = (bx_3938 + (d_2_8053 as f64));;
                y_4_8048 = 1;;
                'l6: while ((y_4_8048 as f64) <= len_3940) {
                    self.f_put_606(i64f(m::round(xx_2_8052)), (by_3939 + (y_4_8048 as f64)), (0.72 - ((0.5 * (y_4_8048 as f64)) / len_3940)), &f_3919);
                    k_7_8038 = i64f(m::round(xx_2_8052));;
                    xx_2_8052 = (xx_2_8052 + (v_4_8051 * (0.45 + (1.0 * self.f_R_607(sd_3925, &r_3936)))));;
                    if ((((i64f(m::round(xx_2_8052)) - k_7_8038)).abs() > 1) && ((y_4_8048 as f64) < len_3940)) {
                        self.f_put_606((k_7_8038 + d_2_8053), (by_3939 + (y_4_8048 as f64)), (0.66 - ((0.5 * (y_4_8048 as f64)) / len_3940)), &f_3919);
                    }
                    y_4_8048 = y_4_8048 + 1;
                }
            }
            i_3_8055 = i_3_8055 + 1;
        }
    }

    fn f_dot_609(&self, x_3973: i64, y_3974: i64, r_3975: f64, g_3976: f64, bl_3977: f64, a_3978: f64, f_3953: &R<S18>, bh_3956: f64, mask_3959: &Arr<f64>, bw_3955: f64, buf_3954: &Ta<u8>) {
        let mut j_6757: f64 = f64::NAN;
        if ((((((x_3973 as f64) < f_3953.x0_.get()) || ((x_3973 as f64) >= f_3953.x1_.get())) || ((y_3974 as f64) < f_3953.y0_.get())) || ((y_3974 as f64) >= bh_3956)) || (mask_3959.clone().some() && !tr(mask_3959.getf((((y_3974 as f64) * bw_3955) + (x_3973 as f64)))))) {
            return;
        }
        j_6757 = ((((y_3974 as f64) * bw_3955) + (x_3973 as f64)) * 3.0);;
        { let t0 = j_6757; let t1 = buf_3954.getif(t0); let t2 = ((t1 as f64) + ((r_3975 - (buf_3954.getif(j_6757) as f64)) * a_3978)); buf_3954.setf(t0, t2);  };
        { let t3 = (j_6757 + 1.0); let t4 = buf_3954.getif(t3); let t5 = ((t4 as f64) + ((g_3976 - (buf_3954.getif((j_6757 + 1.0)) as f64)) * a_3978)); buf_3954.setf(t3, t5);  };
        { let t6 = (j_6757 + 2.0); let t7 = buf_3954.getif(t6); let t8 = ((t7 as f64) + ((bl_3977 - (buf_3954.getif((j_6757 + 2.0)) as f64)) * a_3978)); buf_3954.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3953: &R<S18>, buf_3954: &Ta<u8>, bw_3955: f64, bh_3956: f64, X_3957: i64, hw_3958: [f64; 3], mask_3959: &Arr<f64>) {
        let mut i_3960: i64 = 0;
        let mut x_3961: i64 = 0;
        let mut y_3962: i64 = 0;
        let mut a_3963: f64 = f64::NAN;
        let mut k_3965: i64 = 0;
        let mut b_3966: f64 = f64::NAN;
        let mut core_3967: f64 = f64::NAN;
        let mut hr_3968: f64 = f64::NAN;
        let mut hg_3969: i64 = 0;
        let mut hb_3970: f64 = f64::NAN;
        let mut q_3971: f64 = f64::NAN;
        let mut q_2_8065: f64 = f64::NAN;
        b_3966 = f_3953.bolt_.get();
        core_3967 = m::min(1.0, (b_3966 * 1.25));
        hr_3968 = (210.0 + (45.0 * hw_3958[1]));
        hg_3969 = 200;
        hb_3970 = (255.0 - (40.0 * hw_3958[1]));
        if !same(f_3953.bid_.get(), f_3953.nb_.get()) {
            self.f_forge_605(&f_3953, X_3957, bw_3955, bh_3956, &mask_3959);
        }
        k_3965 = 0;;
        'l1: while (k_3965 < 2) {
            i_3960 = 0;;
            'l2: while ((i_3960 as f64) < f_3953.pn_.get()) {
                x_3961 = f_3953.pp_.r().geti((i_3960 * 2));;
                y_3962 = f_3953.pp_.r().geti(((i_3960 * 2) + 1));;
                a_3963 = f_3953.pa_.r().get(i_3960);;
                if !(k_3965 != 0) {
                    q_3971 = (((0.3 * b_3966) * a_3963) * a_3963);;
                    if (q_3971 > 0.02) {
                        self.f_dot_609((x_3961 - 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                        self.f_dot_609((x_3961 + 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                    }
                } else {
                    q_2_8065 = self.f_cl_590_1(((b_3966 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3961, y_3962, (hr_3968 + ((255.0 - hr_3968) * q_2_8065)), ((hg_3969 as f64) + (((254 - hg_3969) as f64) * q_2_8065)), (hb_3970 + ((246.0 - hb_3970) * q_2_8065)), (core_3967 * a_3963), &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                }
                i_3960 = i_3960 + 1;
            }
            k_3965 = k_3965 + 1;
        }
    }

    fn f_draw_610(&self, f_3979: &R<S18>, buf_3980: &Ta<u8>, bw_3981: f64, bh_3982: f64, hw_3983: [f64; 3], sky_3984: &Arr<Arr<f64>>, tones_3985: &Arr<[f64; 3]>, mask_3986: &Arr<f64>) {
        let mut m_3987: R<S20> = <R<S20>>::u();
        let mut c_3988: Ta<f64> = <Ta<f64>>::u();
        let mut w_3989: f64 = f64::NAN;
        let mut h_3990: f64 = f64::NAN;
        let mut X_3991: i64 = 0;
        let mut Y_3992: f64 = f64::NAN;
        let mut x_3993: f64 = f64::NAN;
        let mut y_3994: i64 = 0;
        let mut p_3995: f64 = f64::NAN;
        let mut a_3996: f64 = f64::NAN;
        let mut v_3997: f64 = f64::NAN;
        let mut g_3998: f64 = f64::NAN;
        let mut i_3999: i64 = 0;
        let mut j_4000: f64 = f64::NAN;
        let mut k_4001: f64 = f64::NAN;
        let mut q_4002: f64 = f64::NAN;
        let mut n_4003: f64 = f64::NAN;
        let mut H_4004: f64 = f64::NAN;
        let mut xa_4005: f64 = f64::NAN;
        let mut xb_4006: f64 = f64::NAN;
        let mut F_4007: f64 = f64::NAN;
        let mut e_4008: i64 = 0;
        let mut Z_4009: f64 = f64::NAN;
        let mut E_4010: R<S21> = <R<S21>>::u();
        let mut L_4011: f64 = f64::NAN;
        let mut M_4012: f64 = f64::NAN;
        let mut R_4013: f64 = f64::NAN;
        let mut lv_4014: f64 = f64::NAN;
        let mut hz_4015: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8067: f64 = f64::NAN;
        let mut R_2_8068: f64 = f64::NAN;
        let mut x_3_8071: f64 = f64::NAN;
        let mut x_4_8072: f64 = f64::NAN;
        let mut v_3_8074: f64 = f64::NAN;
        let mut v_4_8075: f64 = f64::NAN;
        let mut v_5_8076: f64 = f64::NAN;
        let mut v_6_8077: f64 = f64::NAN;
        let mut v_7_8078: f64 = f64::NAN;
        let mut v_8_8079: f64 = f64::NAN;
        let mut y_3_8081: f64 = f64::NAN;
        let mut y_4_8082: f64 = f64::NAN;
        let mut E_2_8084: R<S21> = <R<S21>>::u();
        let mut q_2_8085: f64 = f64::NAN;
        let mut p_3_8087: f64 = f64::NAN;
        let mut j_3_8090: f64 = f64::NAN;
        let mut i_3_8094: f64 = f64::NAN;
        m_3987 = f_3979.m_.get();
        c_3988 = f_3979.c_.get();
        e_4008 = 0;
        Z_4009 = m::min(1.0, (f_3979.sl_.get() * 7.0));
        lv_4014 = f_3979.levels_.get();
        if (!tr(f_3979.on_.get()) || !m_3987.clone().some()) {
            return;
        }
        w_3989 = m_3987.w_.get();;
        h_3990 = m_3987.h_.get();;
        L_4011 = m_3987.L_.r().get(0);;
        M_4012 = m_3987.L_.r().get(1);;
        X_3991 = i64f(m::round(f_3979.X_.get()));;
        Y_3992 = m_3987.Y_.get();;
        self.f_ramp_602(&f_3979, hw_3983, &sky_3984, &tones_3985);
        self.f_boil_600(&f_3979, hw_3983);
        hz_4015 = (if sky_3984.clone().some() { sky_3984.get((sky_3984.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3979.rain_.get() > 0.0) {
            self.f_rain_604(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, &mask_3986);
        }
        F_4007 = f_3979.flash_.get();;
        if (F_4007 > 0.01) {
            R_4013 = ((15.0 * m_3987.sx_.get()) + 2.0);;
            x_3993 = (-L_4011);;
            'l1: while (x_3993 < (w_3989 + M_4012)) {
                v_3997 = (((x_3993 + (X_3991 as f64)) - f_3979.fx_.get()) / R_4013);;
                m_3987.gx_.r().setf((x_3993 + 50.0), m::exp(((-v_3997) * v_3997)));;
                x_3993 = x_3993 + 1.0;
            }
            R_2_8068 = ((10.0 * m_3987.sy_.get()) + 1.5);;
            y_3994 = 0;;
            'l2: while ((y_3994 as f64) < h_3990) {
                v_3_8074 = ((((y_3994 as f64) + Y_3992) - f_3979.fy_.get()) / R_2_8068);;
                if (v_3_8074 > 0.0) {
                    v_3_8074 = (v_3_8074 * 1.15);;
                }
                m_3987.gy_.r().set(y_3994, m::exp(((-v_3_8074) * v_3_8074)));;
                y_3994 = y_3994 + 1;
            }
        } else {
            F_4007 = 0.0;;
        }
        xa_4005 = m::max((-L_4011), (f_3979.x0_.get() - (X_3991 as f64)));;
        xb_4006 = m::min((w_3989 + M_4012), (f_3979.x1_.get() - (X_3991 as f64)));;
        y_3_8081 = m::max(0.0, (f_3979.y0_.get() - Y_3992));;
        'l3: while (((y_3_8081 < h_3990) && ((y_3_8081 + Y_3992) < f_3979.y1_.get())) && ((y_3_8081 + Y_3992) < bh_3982)) {
            H_4004 = (if hz_4015.clone().some() { (f_3979.haze_.get() * self.f_cl_590_1(((y_3_8081 - (20.0 * m_3987.sy_.get())) / (14.0 * m_3987.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8071 = xa_4005;;
            'l4: while (x_3_8071 < xb_4006) {
                'c4: {
                    e_2_8067 = 0.0;;
                    if ((x_3_8071 < 0.0) || (x_3_8071 >= w_3989)) {
                        E_4010 = m_3987.en_.r().get((if (x_3_8071 < 0.0) { 0 } else { 1 }));;
                        q_4002 = (if (x_3_8071 < 0.0) { (((y_3_8081 * L_4011) - 1.0) - x_3_8071) } else { (((y_3_8081 * M_4012) + x_3_8071) - w_3989) });;
                        if (E_4010.k_.r().getf(q_4002) == 0.0) {
                            break 'c4;
                        }
                        p_3995 = (E_4010.p_.r().getif(q_4002) as f64);;
                        a_3996 = (m_3987.a_.r().getf(p_3995) * E_4010.k_.r().getf(q_4002));;
                        e_2_8067 = E_4010.m_.r().getf((if (x_3_8071 < 0.0) { (-1.0 - x_3_8071) } else { (x_3_8071 - w_3989) }));;
                    } else {
                        p_3995 = ((y_3_8081 * w_3989) + x_3_8071);;
                        a_3996 = m_3987.a_.r().getf(p_3995);;
                        if (Z_4009 > 0.0) {
                            a_3996 = (a_3996 * (1.0 - (Z_4009 * m_3987.F_.r().getf(p_3995))));;
                            if (x_3_8071 < 3.0) {
                                p_3995 = (p_3995 + (3.0 - x_3_8071));;
                            } else {
                                if (x_3_8071 > (w_3989 - 4.0)) {
                                    p_3995 = (p_3995 - ((x_3_8071 - w_3989) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3996 == 0.0) {
                        break 'c4;
                    }
                    j_4000 = ((((y_3_8081 + Y_3992) * bw_3981) + x_3_8071) + (X_3991 as f64));;
                    if (mask_3986.clone().some() && !tr(mask_3986.getf(j_4000))) {
                        break 'c4;
                    }
                    v_4_8075 = (m_3987.t_.r().getf(p_3995) * 7.4);;
                    if (e_2_8067 != 0.0) {
                        v_4_8075 = (v_4_8075 + ((E_4010.v_.r().getf(q_4002) - v_4_8075) * e_2_8067));;
                    }
                    g_3998 = 0.0;;
                    if (F_4007 > 0.0) {
                        g_3998 = (m_3987.gx_.r().getf((x_3_8071 + 50.0)) * m_3987.gy_.r().getf(y_3_8081));;
                        v_4_8075 = (v_4_8075 + ((F_4007 * ((g_3998 * (2.1 + (0.5 * v_4_8075))) + 0.45)) * (if tr(lv_4014) { 0.55 } else { 1.0 })));;
                        g_3998 = (g_3998 * (F_4007 * 0.35));;
                    }
                    if tr(lv_4014) {
                        if (a_3996 < 0.5) {
                            break 'c4;
                        }
                        a_3996 = 1.0;;
                        v_5_8076 = ((((i64f(m::floor(((v_4_8075 / 8.0) * lv_4014))) as f64) + 0.5) / lv_4014) * 7.99);;
                        if ((v_5_8076 > 7.99) && (F_4007 == 0.0)) {
                            v_5_8076 = 7.99;;
                        }
                        k_4001 = (v_5_8076 - ((i32f(v_5_8076) | i32i(0)) as f64));;
                        i_3999 = (i32f(v_5_8076) | i32i(0));;
                    } else {
                        i_3999 = (i32f(v_4_8075) | i32i(0));;
                        v_4_8075 = (v_4_8075 - (i_3999 as f64));;
                        k_4001 = (if (i_3999 > 6) { v_4_8075 } else { (if (v_4_8075 > 0.68) { ((v_4_8075 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3999 > 7) && (F_4007 == 0.0)) {
                        i_3999 = 7;;
                        k_4001 = 0.0;;
                    } else {
                        if (i_3999 > 8) {
                            i_3999 = 9;;
                            k_4001 = 0.0;;
                        }
                    }
                    q_4002 = ((i_3999 * 3) as f64);;
                    j_4000 = (j_4000 * 3.0);;
                    n_4003 = (H_4004 * (1.0 - g_3998));;
                    v_6_8077 = (c_3988.getf(q_4002) + ((c_3988.getf((q_4002 + 3.0)) - c_3988.getf(q_4002)) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_6_8077 = (v_6_8077 + ((hz_4015.get(0) - v_6_8077) * n_4003));;
                    }
                    { let t0 = j_4000; let t1 = buf_3980.getif(t0); let t2 = ((t1 as f64) + ((v_6_8077 - (buf_3980.getif(j_4000) as f64)) * a_3996)); buf_3980.setf(t0, t2);  };
                    v_7_8078 = (c_3988.getf((q_4002 + 1.0)) + ((c_3988.getf((q_4002 + 4.0)) - c_3988.getf((q_4002 + 1.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_7_8078 = (v_7_8078 + ((hz_4015.get(1) - v_7_8078) * n_4003));;
                    }
                    { let t3 = (j_4000 + 1.0); let t4 = buf_3980.getif(t3); let t5 = ((t4 as f64) + ((v_7_8078 - (buf_3980.getif((j_4000 + 1.0)) as f64)) * a_3996)); buf_3980.setf(t3, t5);  };
                    v_8_8079 = (c_3988.getf((q_4002 + 2.0)) + ((c_3988.getf((q_4002 + 5.0)) - c_3988.getf((q_4002 + 2.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_8_8079 = (v_8_8079 + ((hz_4015.get(2) - v_8_8079) * n_4003));;
                    }
                    { let t6 = (j_4000 + 2.0); let t7 = buf_3980.getif(t6); let t8 = ((t7 as f64) + ((v_8_8079 - (buf_3980.getif((j_4000 + 2.0)) as f64)) * a_3996)); buf_3980.setf(t6, t8);  };
                }
                x_3_8071 = x_3_8071 + 1.0;
            }
            y_3_8081 = y_3_8081 + 1.0;
        }
        if ((m_3987.c_.get() == 2.0) && (Y_3992 > f_3979.y0_.get())) {
            y_4_8082 = f_3979.y0_.get();;
            'l5: while (y_4_8082 < Y_3992) {
                x_4_8072 = f_3979.x0_.get();;
                'l6: while (x_4_8072 < f_3979.x1_.get()) {
                    'c6: {
                        p_3_8087 = (x_4_8072 - (X_3991 as f64));;
                        if ((p_3_8087 < (-L_4011)) || (p_3_8087 >= (w_3989 + M_4012))) {
                            break 'c6;
                        }
                        if ((p_3_8087 < 0.0) || (p_3_8087 >= w_3989)) {
                            E_2_8084 = m_3987.en_.r().get((if (p_3_8087 < 0.0) { 0 } else { 1 }));;
                            q_2_8085 = (if (p_3_8087 < 0.0) { (-1.0 - p_3_8087) } else { (p_3_8087 - w_3989) });;
                            if ((E_2_8084.k_.r().getf(q_2_8085) * m_3987.a_.r().get(E_2_8084.p_.r().getif(q_2_8085))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3987.a_.r().getf(p_3_8087) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8090 = (((y_4_8082 * bw_3981) + x_4_8072) * 3.0);;
                        if (mask_3986.clone().some() && !tr(mask_3986.getf((j_3_8090 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8094 = (((Y_3992 * bw_3981) + x_4_8072) * 3.0);;
                        buf_3980.setif(j_3_8090, buf_3980.getif(i_3_8094));;
                        buf_3980.setif((j_3_8090 + 1.0), buf_3980.getif((i_3_8094 + 1.0)));;
                        buf_3980.setif((j_3_8090 + 2.0), buf_3980.getif((i_3_8094 + 2.0)));;
                    }
                    x_4_8072 = x_4_8072 + 1.0;
                }
                y_4_8082 = y_4_8082 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3713.getf(f_3979.bs_.get())) && (f_3979.ub_.get() < 0.3)) && !same(f_3979.bid_.get(), f_3979.nb_.get())) {
            self.f_forge_605(&f_3979, X_3991, bw_3981, bh_3982, &mask_3986);
        }
        if (f_3979.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, hw_3983, &mask_3986);
        }
    }

    fn f_thunder_891(&self) {
        let mut K_6286: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6287: i64 = 0;
        let mut m_6288: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        K_6286 = Arr::<[f64; 3]>::of(vec![]);
        i_6287 = 0;;
        'l1: while (i_6287 < 5) {
            m_6288 = self.g_TC_5897.get(i_6287);;
            let _ = K_6286.push([(((m_6288.at(0)[0] * self.g_wd_5848.get()) + (m_6288.at(1)[0] * self.g_wu_5849.get())) + (m_6288.at(2)[0] * self.g_wn_5850.get())), (((m_6288.at(0)[1] * self.g_wd_5848.get()) + (m_6288.at(1)[1] * self.g_wu_5849.get())) + (m_6288.at(2)[1] * self.g_wn_5850.get())), (((m_6288.at(0)[2] * self.g_wd_5848.get()) + (m_6288.at(1)[2] * self.g_wu_5849.get())) + (m_6288.at(2)[2] * self.g_wn_5850.get()))]);
            i_6287 = i_6287 + 1;
        }
        self.f_draw_610(&self.g_s_5842.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_wd_5848.get(), self.g_wu_5849.get(), self.g_wn_5850.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[3].get(), self.g_P_5843.r().d[5].get()]), &K_6286.reverse(), &<Arr<f64>>::u());
    }

    fn f_clamp_828_3(&self, v_5966: f64, a_5967: i64, b_5968: f64) -> f64 {
        return (if (v_5966 < (a_5967 as f64)) { (a_5967 as f64) } else { (if (v_5966 > b_5968) { b_5968 } else { v_5966 }) });
    }

    fn f_sm_830_2(&self, p_5972: i64, a_5973: i64, b_5974: i64) -> f64 {
        let mut t_5975: f64 = f64::NAN;
        t_5975 = self.f_clamp_828_0((((p_5972 - a_5973) as f64) / ((b_5974 - a_5973) as f64)), 0, 1);
        return ((t_5975 * t_5975) * (3.0 - (2.0 * t_5975)));
    }

    fn f_blackMass_892(&self, a_6289: f64) {
        let l_g_GRD_5899 = self.g_GRD_5899.sl();
        let l_g_BN_5832 = self.g_BN_5832.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6290: i64 = 0;
        let mut y_6291: i64 = 0;
        let mut b_6292: f64 = f64::NAN;
        let mut n_6293: i64 = 0;
        let mut k_6294: i64 = 0;
        let mut c_6295: [f64; 3] = <[f64; 3]>::u();
        let mut e_6296: i64 = 0;
        let mut up_6297: f64 = f64::NAN;
        let mut c1_6298: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6299: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6300: Arr<f64> = <Arr<f64>>::u();
        let mut v_6301: f64 = f64::NAN;
        let mut X_6302: f64 = f64::NAN;
        let mut X2_6303: f64 = f64::NAN;
        let mut m_6304: f64 = f64::NAN;
        let mut k_2_9041: i64 = 0;
        let mut c_3_9043: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9044: f64 = f64::NAN;
        up_6297 = (a_6289 * 40.0);
        c1_6298 = self.f_mx_832_1(&self.g_P_5843.r().d[3].get(), &self.g_ik_5853.get(), 0.3);
        c2_6299 = self.f_mx_832_1(&self.g_P_5843.r().d[3].get(), &self.g_P_5843.r().d[4].get(), 0.7);
        c3_6300 = self.g_P_5843.r().d[5].get();
        X_6302 = (self.g_s_5842.r().d[20].get() * 0.6);
        X2_6303 = (X_6302 * 1.6);
        m_6304 = ((1.0 - a_6289) * 0.95);
        k_6294 = 0;;
        'l1: while (k_6294 < 40) {
            c_6295 = self.f_mx_832_0(&self.g_P_5843.r().d[6].get(), &self.g_P_5843.r().d[5].get(), self.f_clamp_828_3(((k_6294 as f64) / 32.0), 0, 0.7));;
            l_g_GRD_5899.set((k_6294 * 3), c_6295[0]);;
            l_g_GRD_5899.set(((k_6294 * 3) + 1), c_6295[1]);;
            l_g_GRD_5899.set(((k_6294 * 3) + 2), c_6295[2]);;
            k_6294 = k_6294 + 1;
        }
        x_6290 = 14;;
        'l2: while (x_6290 < 112) {
            v_6301 = (((x_6290 as f64) + X_6302) / 5.0);;
            b_6292 = (((((22.4 + (1.6 * self.f_sm_830_2(x_6290, 60, 88))) + (1.2 * m::sin((((x_6290 as f64) * 0.19) + 1.0)))) + ((self.f_hs_831_0(((i64f(m::floor(v_6301)) as f64) * 1.9)) - 0.5) * 3.4)) + ((if (self.f_mod_833_0(v_6301, 1) < 0.5) { 1 } else { 0 }) as f64)) - up_6297);;
            e_6296 = 0.max(40.min(i64f(m::ceil(b_6292))));;
            y_6291 = 0;; n_6293 = (x_6290 * 3);;
            'l3: while (y_6291 < e_6296) {
                c_3_9043 = c1_6298.clone();;
                if ((b_6292 - (y_6291 as f64)) >= 2.4) {
                    v_2_9044 = l_g_BN_5832.get(((i64f(m::floor((((y_6291 as f64) + ((x_6290 as f64) * 0.25)) * 1.6))) * 256) + (i32i(i64f(m::floor(((((x_6290 as f64) - ((y_6291 as f64) * 1.9)) + X2_6303) / 3.0)))) & i32i(255))));;
                    if (v_2_9044 >= 0.64) {
                        c_3_9043 = c3_6300.clone();;
                    } else {
                        if (v_2_9044 >= 0.44) {
                            c_3_9043 = c2_6299.clone();;
                        }
                    }
                }
                l_g_fb_5.set(n_6293, c_3_9043.get(0));;
                l_g_fb_5.set((n_6293 + 1), c_3_9043.get(1));;
                l_g_fb_5.set((n_6293 + 2), c_3_9043.get(2));;
                y_6291 = y_6291 + 1; n_6293 = (n_6293 + (128 * 3));;
            }
            if (a_6289 < 0.98) {
                'l4: while (y_6291 < 34) {
                    k_2_9041 = (39.min(i64f(m::floor((((y_6291 as f64) - b_6292) * 2.0)))) * 3);;
                    { let t0 = n_6293; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((l_g_GRD_5899.get(k_2_9041) - (l_g_fb_5.geti(n_6293) as f64)) * m_6304)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_6293 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((l_g_GRD_5899.get((k_2_9041 + 1)) - (l_g_fb_5.geti((n_6293 + 1)) as f64)) * m_6304)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_6293 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((l_g_GRD_5899.get((k_2_9041 + 2)) - (l_g_fb_5.geti((n_6293 + 2)) as f64)) * m_6304)); l_g_fb_5.set(t6, t8);  };
                    y_6291 = y_6291 + 1; n_6293 = (n_6293 + (128 * 3));;
                }
            }
            x_6290 = x_6290 + 1;
        }
    }

    fn f_heavens_887(&self) {
        let mut a_6265: f64 = f64::NAN;
        let mut x_6266: i64 = 0;
        let mut y_6267: i64 = 0;
        let mut X_6268: i64 = 0;
        let mut c1_6269: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6270: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6271: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9022: f64 = f64::NAN;
        let mut a_3_9023: i64 = 0;
        let mut a_4_9024: f64 = f64::NAN;
        let mut a_5_9025: f64 = f64::NAN;
        let mut a_6_9026: f64 = f64::NAN;
        let mut a_7_9027: f64 = f64::NAN;
        let mut a_8_9028: f64 = f64::NAN;
        let mut a_9_9029: f64 = f64::NAN;
        let mut a_10_9030: f64 = f64::NAN;
        let mut a_11_9031: f64 = f64::NAN;
        let mut a_12_9032: f64 = f64::NAN;
        let mut a_13_9033: f64 = f64::NAN;
        a_6265 = (self.g_wn_5850.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.8, 0.9, 0.0, 0.1, 0.0, 0.0, 0.9, 0.0, 0.0, 0.5, 0.0])));;
        if (a_6265 > 0.03) {
            self.f_skStars_878(a_6265);
        }
        if (((self.g_sunV_5861.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5842.r().d[8].get() < 40.0)) {
            self.f_glo_842_0(66, self.g_s_5842.r().d[8].get(), 34, &self.g_low_5854.get(), (0.6 * (self.g_sunV_5861.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5)))));
            a_2_9022 = m::min(1.0, ((1.6 * (self.g_wu_5849.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5)))) * self.f_by_868(&Arr::<f64>::of(vec![1.0, 1.0, 1.0, 0.0, 0.7, 0.0, 0.0, 1.0, 0.0, 0.9, 0.0, 0.0]))));;
            self.f_dsc_839(66, i64f(m::round(self.g_s_5842.r().d[8].get())), 7.6, &self.f_mx_832_6(&self.g_low_5854.get(), [255.0, 150.0, 60.0], 0.35), a_2_9022, 36);
            self.f_dsc_839(66, i64f(m::round(self.g_s_5842.r().d[8].get())), 5.6, &self.f_mx_832_6(&self.g_low_5854.get(), [255.0, 246.0, 200.0], 0.5), a_2_9022, 36);
        }
        if (((self.g_moonV_5862.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5842.r().d[9].get() > -8.0)) {
            X_6268 = i64f(m::round(self.g_s_5842.r().d[9].get()));;
            self.f_glo_842_1(84, X_6268, 22, &self.g_P_5843.r().d[6].get(), (0.5 * (self.g_moonV_5862.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5)))));
            y_6267 = (-5);;
            'l1: while (y_6267 <= 5) {
                x_6266 = (-5);;
                'l2: while (x_6266 <= 5) {
                    if (((x_6266 * x_6266) + (y_6267 * y_6267)) < 30) {
                        self.f_q_836(((84 + x_6266) as f64), ((X_6268 + y_6267) as f64), &(if ((((x_6266 < (-2)) && (y_6267 > (-1))) && (y_6267 < 3)) || ((((x_6266 > (-1)) && (x_6266 < 2)) && (y_6267 > 1)) && (y_6267 < 4))) { Arr::<f64>::of(vec![226.0, 218.0, 200.0]) } else { self.g_MOON_5867.clone() }), m::min(1.0, ((self.g_moonV_5862.get() * (1.0 - self.f_sm_830_0(self.g_w_5846.r().get(10), 0, 0.5))) * 1.7)));
                    }
                    x_6266 = x_6266 + 1;
                }
                y_6267 = y_6267 + 1;
            }
        }
        a_3_9023 = (if ((((tr(self.g_s_5842.r().d[6].get()) && (self.g_T3_5851.get() == 0.0)) && (self.g_pg_5852.get() < 2.0)) && (self.g_s_5842.r().d[5].get() > 14.0)) && (self.g_s_5842.r().d[5].get() < 95.0)) { 1 } else { 0 });;
        { let t0 = self.g_s_5842.get(); let t1 = self.f_clamp_828_1((self.g_s_5842.r().d[7].get() + (if (a_3_9023 != 0) { (self.g_dt_5845.get() / 6.0) } else { ((-self.g_dt_5845.get()) / 10.0) })), 0.0, 1.0); t0.d[7].set(t1); };
        if (self.g_s_5842.r().d[7].get() > 0.0) {
            self.f_rainbow_886();
        }
        c1_6269 = self.f_mx_832_3(self.f_mx_832_0(&self.g_snow_5855.get(), &self.g_P_5843.r().d[6].get(), 0.12), &self.g_low_5854.get(), (0.45 * self.g_wu_5849.get()));;
        c2_6270 = self.f_mx_832_3(self.f_mx_832_0(&self.g_snow_5855.get(), &self.g_P_5843.r().d[4].get(), 0.34), &self.g_low_5854.get(), (0.25 * self.g_wu_5849.get()));;
        c3_6271 = self.f_mx_832_3(self.f_mx_832_0(&self.g_snow_5855.get(), &self.g_P_5843.r().d[4].get(), 0.62), &self.g_low_5854.get(), (0.15 * self.g_wu_5849.get()));;
        a_4_9024 = self.g_w_5846.r().get(0);;
        if (a_4_9024 > 0.02) {
            self.f_skClear_884(a_4_9024);
        }
        a_5_9025 = self.f_sl_871(1);;
        if (a_5_9025 < 0.99) {
            self.f_skPartly_885(a_5_9025, &c1_6269, &c2_6270, &c3_6271);
        }
        a_6_9026 = self.g_w_5846.r().get(2);;
        if (a_6_9026 > 0.02) {
            self.f_skGale_879(a_6_9026, &c1_6269, &c2_6270, &c3_6271);
        }
        a_7_9027 = self.g_w_5846.r().get(3);;
        if (a_7_9027 > 0.02) {
            self.f_skDull_880(a_7_9027);
        }
        a_8_9028 = self.f_sl_871(5);;
        if (a_8_9028 < 0.99) {
            self.f_hem_888(a_8_9028, 0, 11, 3.0, 5);
        }
        a_9_9029 = self.f_sl_871(8);;
        if (a_9_9029 < 0.99) {
            self.f_hem_888(a_9_9029, 1, 14, 1.6, 7);
        }
        a_10_9030 = self.g_w_5846.r().get(6);;
        if (a_10_9030 > 0.02) {
            self.f_skPour_881(a_10_9030);
        }
        a_11_9031 = self.f_sl_871(7);;
        if (a_11_9031 < 0.99) {
            self.f_skHail_882(a_11_9031);
        }
        a_12_9032 = self.g_w_5846.r().get(9);;
        if (a_12_9032 > 0.02) {
            self.f_skSnow_883(a_12_9032);
        }
        if tr(self.g_s_5842.r().sfr_.r().on_.get()) {
            self.f_thunder_891();
        }
        a_13_9033 = self.f_sl_871(11);;
        if (a_13_9033 < 0.99) {
            self.f_blackMass_892(a_13_9033);
        }
    }

    fn f_land_896(&self) {
        let mut i_6342: i64 = 0;
        let mut T_6343: Ta<u8> = <Ta<u8>>::u();
        T_6343 = self.g_s_5842.r().plate_.get();
        i_6342 = 0;;
        'l1: while (i_6342 < self.g_RUN_5817.len()) {
            self.g_fb_5.put(&(T_6343.slice(self.g_RUN_5817.get(i_6342), self.g_RUN_5817.get((i_6342 + 1)))), self.g_RUN_5817.get(i_6342));
            i_6342 = (i_6342 + 2);;
        }
    }

    fn f_bar_837_1(&self, x_5997: f64, y_5998: i64, w_5999: i64, h_6000: i64, c_6001: &Arr<f64>, a_6002: f64) {
        let mut j_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut x_2_8941: i64 = 0;
        let mut y_2_8942: i64 = 0;
        let mut w_2_8943: i64 = 0;
        x_2_8941 = i64f(m::round(x_5997));;
        y_2_8942 = y_5998;;
        w_2_8943 = w_5999;;
        j_6003 = 0;
        'l1: while (j_6003 < h_6000) {
            i_6004 = 0;
            'l2: while (i_6004 < w_2_8943) {
                self.f_q_836(((x_2_8941 + i_6004) as f64), ((y_2_8942 + j_6003) as f64), &c_6001, a_6002);
                i_6004 = i_6004 + 1;
            }
            j_6003 = j_6003 + 1;
        }
    }

    fn f_falls_898(&self) {
        let mut x_6370: i64 = 0;
        let mut y_6371: i64 = 0;
        let mut l_6372: f64 = f64::NAN;
        let mut rr_6373: f64 = f64::NAN;
        let mut k_6374: i64 = 0;
        let mut v_6375: f64 = f64::NAN;
        let mut wide_6377: f64 = f64::NAN;
        let mut T_6378: f64 = f64::NAN;
        let mut sn_6379: f64 = f64::NAN;
        let mut far_6380: Arr<f64> = <Arr<f64>>::u();
        let mut A_6381: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L_6382: f64 = f64::NAN;
        let mut hi_6383: Arr<f64> = <Arr<f64>>::u();
        let mut i_6384: i64 = 0;
        let mut h_6385: f64 = f64::NAN;
        let mut u_6386: f64 = f64::NAN;
        let mut id_6387: i64 = 0;
        let mut l_2_9081: i64 = 0;
        let mut rr_2_9083: i64 = 0;
        let mut x_3_9086: f64 = f64::NAN;
        let mut u_3_9089: f64 = f64::NAN;
        let mut k_3_9092: i64 = 0;
        wide_6377 = ((2.4 * self.g_s_5842.r().d[16].get()) - 0.4);
        T_6378 = (self.g_s_5842.r().d[25].get() * 1.5);
        sn_6379 = m::max(self.g_s_5842.r().d[11].get(), (self.g_s_5842.r().d[12].get() * 0.6));
        far_6380 = self.g_P_5843.r().d[6].get();
        A_6381 = Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[16].get(), &far_6380, (0.04 + (0.22 * self.g_w_5846.r().get(4)))), self.f_mx_832_1(&self.g_P_5843.r().d[20].get(), &far_6380, (0.1 + (0.3 * self.g_w_5846.r().get(4)))), self.f_mx_832_1(&self.g_P_5843.r().d[21].get(), &far_6380, (0.12 + (0.36 * self.g_w_5846.r().get(4)))), self.f_mx_832_1(&self.g_P_5843.r().d[9].get(), &far_6380, (0.12 + (0.4 * self.g_w_5846.r().get(4))))]);
        L_6382 = m::max(m::max((self.g_sunV_5861.get() * 0.8), (self.g_moonV_5862.get() * 0.5)), (self.g_s_5842.r().d[30].get() * 0.6));
        hi_6383 = (if ((self.g_sunV_5861.get() + self.g_s_5842.r().d[30].get()) > self.g_moonV_5862.get()) { self.g_low_5854.get() } else { self.g_MOON_5867.clone() });
        if (L_6382 > 0.02) {
            {  let t0 = self.f_mx_832_1(&A_6381.get(0), &hi_6383, (L_6382 * 0.6)); A_6381.set(0, t0); };
            {  let t1 = self.f_mx_832_1(&A_6381.get(1), &hi_6383, (L_6382 * 0.42)); A_6381.set(1, t1); };
        }
        y_6371 = 22;;
        'l1: while (y_6371 < 47) {
            if (y_6371 < 34) {
                l_6372 = ((78.2 - (((y_6371 - 22) as f64) * 0.06)) - (wide_6377 * 0.6));;
                rr_6373 = ((87.0 + (((y_6371 - 22) as f64) * 0.08)) + (wide_6377 * 0.4));;
            } else {
                if (y_6371 < 36) {
                    l_6372 = (76.0 - wide_6377);;
                    rr_6373 = 89.0;;
                } else {
                    l_6372 = ((76.6 - (((y_6371 - 36) as f64) * 0.2)) - wide_6377);;
                    rr_6373 = (89.0 + (((y_6371 - 36) as f64) * 0.1));;
                }
            }
            l_2_9081 = i64f(m::round(l_6372));;
            rr_2_9083 = 90.min(i64f(m::round(rr_6373)));;
            self.f_q_836(((l_2_9081 - 1) as f64), (y_6371 as f64), &A_6381.get(3), f64::NAN);
            self.f_q_836((rr_2_9083 as f64), (y_6371 as f64), &A_6381.get(3), f64::NAN);
            if (y_6371 > 35) {
                self.f_q_836(((l_2_9081 - 2) as f64), (y_6371 as f64), &A_6381.get(3), f64::NAN);
            }
            x_6370 = l_2_9081;;
            'l2: while (x_6370 < rr_2_9083) {
                'c2: {
                    id_6387 = (if (y_6371 < 36) { x_6370 } else { (x_6370 + 40) });;
                    u_6386 = self.f_hs_831_0(((id_6387 as f64) * 2.3));;
                    v_6375 = (if (((y_6371 == 22) || (y_6371 == 34)) || (y_6371 == 35)) { (0.3 + (0.5 * self.f_hs_831_1((x_6370 + i64f(m::floor(((T_6378 * 0.2) + ((x_6370 as f64) * 0.5)))))))) } else { ((self.f_hs_831_0((((id_6387 as f64) * 1.3) + ((i64f(m::floor(((((y_6371 as f64) - T_6378) + (u_6386 * 17.0)) / (5.0 + (3.0 * u_6386))))) as f64) * 1.9))) * 0.75) + (u_6386 * 0.25)) });;
                    k_6374 = (if (v_6375 < (0.46 + (self.g_s_5842.r().d[18].get() * 0.4))) { 0 } else { (if (v_6375 < 0.76) { 1 } else { 2 }) });;
                    if ((sn_6379 > (0.25 + (0.5 * self.f_hs_831_0((((i64f(m::floor(((y_6371 as f64) / 3.0))) as f64) * 2.3) + (x_6370 as f64)))))) && ((x_6370 < (l_2_9081 + 2)) || (x_6370 > (rr_2_9083 - 3)))) {
                        self.f_q_836((x_6370 as f64), (y_6371 as f64), &(if ((y_6371 % 4) == 3) { self.g_P_5843.r().d[10].get() } else { self.g_snow_5855.get() }), f64::NAN);
                        break 'c2;
                    }
                    self.f_q_836((x_6370 as f64), (y_6371 as f64), &A_6381.get(k_6374), f64::NAN);
                }
                x_6370 = x_6370 + 1;
            }
            y_6371 = y_6371 + 1;
        }
        i_6384 = 0;;
        'l3: while (i_6384 < 9) {
            u_3_9089 = self.f_mod_833_0(((self.g_t_5844.get() * (0.7 + (0.1 * ((i_6384 % 3) as f64)))) + ((i_6384 as f64) * 0.37)), 1);;
            h_6385 = (((3.0 + (4.5 * self.f_hs_831_0(((i_6384 as f64) * 3.7)))) * m::sin((u_3_9089 * 3.141592653589793))) * (0.8 + (self.g_s_5842.r().d[16].get() * 0.7)));;
            x_3_9086 = ((73.0 - wide_6377) + ((i_6384 as f64) * 2.1));;
            k_3_9092 = 0;;
            'l4: while ((k_3_9092 as f64) < h_6385) {
                self.f_bar_837_1((x_3_9086 + ((((i_6384 - 4) as f64) * 0.12) * (k_3_9092 as f64))), (47 - k_3_9092), (if ((k_3_9092 as f64) < (h_6385 * 0.45)) { 2 } else { 1 }), 1, &(if ((k_3_9092 as f64) > (h_6385 - 2.0)) { A_6381.get(1) } else { A_6381.get(0) }), 0.95);
                k_3_9092 = k_3_9092 + 1;
            }
            i_6384 = i_6384 + 1;
        }
    }

    fn f_sm_830_3(&self, p_5972: f64, a_5973: f64, b_5974: i64) -> f64 {
        let mut t_5975: f64 = f64::NAN;
        t_5975 = self.f_clamp_828_0(((p_5972 - a_5973) / ((b_5974 as f64) - a_5973)), 0, 1);
        return ((t_5975 * t_5975) * (3.0 - (2.0 * t_5975)));
    }

    fn f_river_897(&self) {
        let l_g_RC_5903 = self.g_RC_5903.sl();
        let l_g_NT_5829 = self.g_NT_5829.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let mut i_6344: i64 = 0;
        let mut n_6345: f64 = f64::NAN;
        let mut z_6346: f64 = f64::NAN;
        let mut v_6347: f64 = f64::NAN;
        let mut T_6348: f64 = f64::NAN;
        let mut o_6349: f64 = f64::NAN;
        let mut lv_6350: f64 = f64::NAN;
        let mut ice_6351: f64 = f64::NAN;
        let mut fr_6352: f64 = f64::NAN;
        let mut a_6353: f64 = f64::NAN;
        let mut L_6354: f64 = f64::NAN;
        let mut c_6355: [f64; 3] = <[f64; 3]>::u();
        let mut k_6356: i64 = 0;
        let mut e_6357: i64 = 0;
        let mut far_6358: Arr<f64> = <Arr<f64>>::u();
        let mut K_6359: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut pl_6360: Arr<f64> = <Arr<f64>>::u();
        let mut j_6361: i64 = 0;
        let mut oi_6362: i64 = 0;
        let mut of_6363: f64 = f64::NAN;
        let mut f_6364: f64 = f64::NAN;
        let mut still_6365: f64 = f64::NAN;
        let mut y_6366: i64 = 0;
        let mut x_6367: i64 = 0;
        let mut mr_6368: [f64; 3] = <[f64; 3]>::u();
        let mut ed_6369: f64 = f64::NAN;
        let mut k_2_9058: i64 = 0;
        let mut k_3_9059: i64 = 0;
        let mut j_3_9061: i64 = 0;
        let mut j_4_9062: i64 = 0;
        let mut c_3_9064: f64 = f64::NAN;
        let mut c_4_9065: i64 = 0;
        let mut c_5_9066: Arr<f64> = <Arr<f64>>::u();
        let mut T_2_9069: i64 = 0;
        let mut a_2_9071: f64 = f64::NAN;
        let mut a_3_9072: f64 = f64::NAN;
        let mut a_4_9073: f64 = f64::NAN;
        let mut a_5_9074: bool = false;
        let mut e_2_9076: f64 = f64::NAN;
        o_6349 = self.g_s_5842.r().d[25].get();
        lv_6350 = self.g_s_5842.r().d[16].get();
        ice_6351 = m::max((self.g_s_5842.r().d[12].get() * 0.7), self.g_s_5842.r().d[11].get());
        fr_6352 = self.g_s_5842.r().d[18].get();
        L_6354 = m::max(m::max((self.g_sunV_5861.get() * 1.1), (self.g_moonV_5862.get() * 0.8)), (self.g_s_5842.r().d[30].get() * 0.7));
        far_6358 = self.g_P_5843.r().d[6].get();
        K_6359 = Arr::<Arr<f64>>::of(vec![self.g_P_5843.r().d[16].get(), self.g_P_5843.r().d[20].get(), self.g_P_5843.r().d[21].get(), self.g_P_5843.r().d[22].get()]);
        pl_6360 = (if ((self.g_sunV_5861.get() + self.g_s_5842.r().d[30].get()) > self.g_moonV_5862.get()) { self.f_mx_832_6(&self.g_low_5854.get(), [255.0, 255.0, 230.0], 0.2) } else { self.g_MOON_5867.clone() });
        oi_6362 = i64f(m::floor(o_6349));
        of_6363 = (o_6349 - (oi_6362 as f64));
        f_6364 = (self.g_w_5846.r().get(4) * 0.5);
        still_6365 = (1.0 - (0.9 * self.f_sm_830_3(lv_6350, 0.5, 1)));
        mr_6368 = self.f_mx_832_0(&self.g_P_5843.r().d[14].get(), &self.g_P_5843.r().d[13].get(), 0.3);
        ed_6369 = self.g_s_5842.r().d[26].get();
        k_6356 = 0;;
        'l1: while (k_6356 < 4) {
            j_6361 = 0;;
            'l2: while (j_6361 < 4) {
                c_6355 = self.f_mx_832_0(&K_6359.get(k_6356), &far_6358, (((0.24 - ((j_6361 as f64) * 0.08)) * (if (k_6356 != 0) { 1.0 } else { 0.4 })) + (f_6364 * (1.0 - ((j_6361 as f64) * 0.15)))));;
                l_g_RC_5903.set((((k_6356 * 4) + j_6361) * 3), c_6355[0]);;
                l_g_RC_5903.set(((((k_6356 * 4) + j_6361) * 3) + 1), c_6355[1]);;
                l_g_RC_5903.set(((((k_6356 * 4) + j_6361) * 3) + 2), c_6355[2]);;
                j_6361 = j_6361 + 1;
            }
            k_6356 = k_6356 + 1;
        }
        i_6344 = 0;;
        'l3: while (i_6344 < self.g_WN_5820.len()) {
            'c3: {
                if (self.g_WK_5825.get(i_6344) > lv_6350) {
                    break 'c3;
                }
                n_6345 = self.g_WN_5820.get(i_6344);;
                z_6346 = (n_6345 * 3.0);;
                T_6348 = (self.g_WV_5822.get(i_6344) - o_6349);;
                j_3_9061 = i64f(m::floor(T_6348));;
                a_6353 = (T_6348 - (j_3_9061 as f64));;
                c_3_9064 = self.g_WU_5821.get(i_6344);;
                k_2_9058 = i64f(m::floor(c_3_9064));;
                c_3_9064 = (c_3_9064 - (k_2_9058 as f64));;
                j_3_9061 = (i32i(j_3_9061) & i32i(255));;
                e_6357 = ((i32i((j_3_9061 + 1)) & i32i(255)) * 64);;
                j_3_9061 = (j_3_9061 * 64);;
                T_2_9069 = (if (k_2_9058 > 62) { 63 } else { (k_2_9058 + 1) });;
                y_6366 = (i32f(n_6345) >> (7 & 31));;
                v_6347 = self.f_lerp_829_0(self.f_lerp_829_0(l_g_NT_5829.get((j_3_9061 + k_2_9058)), l_g_NT_5829.get((j_3_9061 + T_2_9069)), c_3_9064), self.f_lerp_829_0(l_g_NT_5829.get((e_6357 + k_2_9058)), l_g_NT_5829.get((e_6357 + T_2_9069)), c_3_9064), a_6353);;
                if (y_6366 < 54) {
                    v_6347 = (0.52 + ((v_6347 - 0.52) * (if (y_6366 < 48) { 0.25 } else { (if (y_6366 < 50) { 0.6 } else { 0.85 }) })));;
                }
                v_6347 = (v_6347 + ((self.g_WB_5823.get(i_6344) * (if (y_6366 < 48) { 0.5 } else { 1.0 })) + (fr_6352 * (if (y_6366 < 48) { 0.4 } else { 1.0 }))));;
                x_6367 = (i32f(n_6345) & i32i(127));;
                a_2_9071 = (self.g_WS_5827.get(i_6344) * still_6365);;
                if (a_2_9071 > 0.0) {
                    e_2_9076 = m::sin((((((y_6366 as f64) * 2.3) + ((x_6367 as f64) * 0.06)) + (ed_6369 * 1.7)) + (1.3 * m::sin((((x_6367 as f64) * 0.09) - ed_6369)))));;
                    v_6347 = (v_6347 + (((if (e_2_9076 > 0.86) { 0.66 } else { 0.5 }) - v_6347) * a_2_9071));;
                }
                j_4_9062 = (if (y_6366 < 47) { 0 } else { (if (y_6366 < 50) { 1 } else { (if (y_6366 < 54) { 2 } else { 3 }) }) });;
                k_3_9059 = (if (v_6347 > 0.76) { 0 } else { (if (v_6347 > 0.62) { 1 } else { (if (v_6347 > 0.4) { 2 } else { 3 }) }) });;
                if ((((self.g_WE_5824.get(i_6344) < 1.2) && (self.g_WK_5825.get(i_6344) == 0.0)) && (k_3_9059 > 1)) && (a_2_9071 < 0.5)) {
                    k_3_9059 = 1;;
                }
                c_4_9065 = (((k_3_9059 * 4) + j_4_9062) * 3);;
                l_g_fb_5.setf(z_6346, l_g_RC_5903.get(c_4_9065));;
                l_g_fb_5.setf((z_6346 + 1.0), l_g_RC_5903.get((c_4_9065 + 1)));;
                l_g_fb_5.setf((z_6346 + 2.0), l_g_RC_5903.get((c_4_9065 + 2)));;
                if ((a_2_9071 > 0.3) && (self.g_WM_5828.get(i_6344) > 0.3)) {
                    a_3_9072 = (if (self.g_WM_5828.get(i_6344) > 0.6) { 0.5 } else { 0.28 });;
                    { let t0 = z_6346; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((mr_6368[0] - (l_g_fb_5.getif(z_6346) as f64)) * a_3_9072)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (z_6346 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((mr_6368[1] - (l_g_fb_5.getif((z_6346 + 1.0)) as f64)) * a_3_9072)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (z_6346 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((mr_6368[2] - (l_g_fb_5.getif((z_6346 + 2.0)) as f64)) * a_3_9072)); l_g_fb_5.setf(t6, t8);  };
                }
                if (((L_6354 > 0.02) && (self.g_WP_5826.get(i_6344) > 0.0)) && (k_3_9059 < 3)) {
                    a_4_9073 = m::min(1.0, ((L_6354 * self.g_WP_5826.get(i_6344)) * (if (k_3_9059 == 0) { 1.0 } else { (if (k_3_9059 == 1) { 0.9 } else { 0.42 }) })));;
                    { let t9 = z_6346; let t10 = l_g_fb_5.getif(t9); let t11 = ((t10 as f64) + ((pl_6360.get(0) - (l_g_fb_5.getif(z_6346) as f64)) * a_4_9073)); l_g_fb_5.setf(t9, t11);  };
                    { let t12 = (z_6346 + 1.0); let t13 = l_g_fb_5.getif(t12); let t14 = ((t13 as f64) + ((pl_6360.get(1) - (l_g_fb_5.getif((z_6346 + 1.0)) as f64)) * a_4_9073)); l_g_fb_5.setf(t12, t14);  };
                    { let t15 = (z_6346 + 2.0); let t16 = l_g_fb_5.getif(t15); let t17 = ((t16 as f64) + ((pl_6360.get(2) - (l_g_fb_5.getif((z_6346 + 2.0)) as f64)) * a_4_9073)); l_g_fb_5.setf(t15, t17);  };
                }
                if (((ice_6351 > 0.02) && (self.g_WK_5825.get(i_6344) == 0.0)) && (self.g_WE_5824.get(i_6344) < (ice_6351 * (1.4 + (5.0 * l_g_NZ_5814.getf(n_6345)))))) {
                    a_5_9074 = (self.g_WE_5824.get(i_6344) > ((ice_6351 * (1.4 + (5.0 * l_g_NZ_5814.getf(n_6345)))) - 1.2));;
                    c_5_9066 = (if a_5_9074 { self.g_P_5843.r().d[10].get() } else { (if (self.g_s_5842.r().d[11].get() > 0.3) { self.g_snow_5855.get() } else { self.g_P_5843.r().d[10].get() }) });;
                    l_g_fb_5.setf(z_6346, c_5_9066.get(0));;
                    l_g_fb_5.setf((z_6346 + 1.0), c_5_9066.get(1));;
                    l_g_fb_5.setf((z_6346 + 2.0), c_5_9066.get(2));;
                }
            }
            i_6344 = i_6344 + 1;
        }
    }

    fn f_rocks_899(&self) {
        let mut i_6388: i64 = 0;
        let mut m_6389: [f64; 4] = <[f64; 4]>::u();
        let mut cut_6390: f64 = f64::NAN;
        let mut c_6391: Arr<f64> = <Arr<f64>>::u();
        let mut K_6392: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_6393: f64 = f64::NAN;
        let mut x_6394: i64 = 0;
        let mut k_6395: f64 = f64::NAN;
        let mut rl_6396: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6397: f64 = f64::NAN;
        let mut T_6398: i64 = 0;
        let mut i_2_9094: i64 = 0;
        let mut m_3_9096: [f64; 4] = <[f64; 4]>::u();
        let mut y_3_9098: i64 = 0;
        cut_6390 = (m::max(0.0, (self.g_s_5842.r().d[16].get() - 0.2)) * 4.2);
        K_6392 = Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[7].get(), &self.g_P_5843.r().d[11].get(), 0.3), self.g_P_5843.r().d[8].get(), self.g_P_5843.r().d[9].get()]);
        rl_6396 = (if ((self.g_sunV_5861.get() + self.g_s_5842.r().d[30].get()) > self.g_moonV_5862.get()) { self.g_low_5854.get() } else { self.g_snow_5855.get() });
        ra_6397 = m::max(m::max((self.g_sunV_5861.get() * 0.7), (self.g_moonV_5862.get() * 0.45)), (self.g_s_5842.r().d[30].get() * 0.6));
        T_6398 = i64f(m::floor((self.g_t_5844.get() * 5.0)));
        i_6388 = 0;;
        'l1: while (i_6388 < self.g_RK_5831.len()) {
            'c1: {
                m_6389 = self.g_RK_5831.get(i_6388);;
                y_6393 = (m_6389[1] + (i64f(m::round(cut_6390)) as f64));;
                if (y_6393 > (self.g_ROCKS_5830.atf(m_6389[3])[1] + 1.0)) {
                    break 'c1;
                }
                c_6391 = K_6392.getf(m_6389[2]);;
                if (m_6389[2] == 0.0) {
                    if (ra_6397 > 0.02) {
                        c_6391 = self.f_mx_832_1(&c_6391, &rl_6396, ra_6397);;
                    }
                    if ((self.g_s_5842.r().d[11].get() > (0.25 + (0.4 * self.f_hs_831_0(m_6389[0])))) || (self.g_s_5842.r().d[12].get() > (0.3 + (0.6 * self.f_hs_831_0((m_6389[0] * 3.0)))))) {
                        c_6391 = (if (self.g_s_5842.r().d[11].get() > 0.3) { self.g_snow_5855.get() } else { self.g_P_5843.r().d[10].get() });;
                    }
                } else {
                    if (((m_6389[2] == 1.0) && (self.g_s_5842.r().d[11].get() > 0.7)) && (y_6393 < (self.g_ROCKS_5830.atf(m_6389[3])[1] - 1.0))) {
                        c_6391 = self.g_P_5843.r().d[10].get();;
                    }
                }
                self.f_q_836(m_6389[0], y_6393, &c_6391, f64::NAN);
            }
            i_6388 = i_6388 + 1;
        }
        i_2_9094 = 0;;
        'l2: while (i_2_9094 < self.g_ROCKS_5830.len()) {
            m_3_9096 = self.g_ROCKS_5830.get(i_2_9094);;
            x_6394 = i64f(m::floor(((m_3_9096[0] - m_3_9096[2]) - 1.0)));;
            'l3: while ((x_6394 as f64) <= ((m_3_9096[0] + m_3_9096[2]) + 1.0)) {
                k_6395 = self.f_hs_831_0((((x_6394 as f64) * 1.3) + ((((T_6398 + (i_2_9094 * 3)) % 7) as f64) * 5.1)));;
                y_3_9098 = i64f(m::round(((m_3_9096[1] + 1.0) + ((if (m::abs(((x_6394 as f64) - m_3_9096[0])) > (m_3_9096[2] - 1.0)) { (-1) } else { 0 }) as f64))));;
                if (k_6395 > 0.3) {
                    self.f_q_836((x_6394 as f64), (y_3_9098 as f64), &self.g_P_5843.r().d[16].get(), 0.9);
                }
                if (k_6395 > (0.72 + (0.3 * (1.0 - (m::max(0.0, self.g_s_5842.r().d[18].get()) * 5.0))))) {
                    self.f_q_836((x_6394 as f64), (((y_3_9098 - 1) - (if (k_6395 > 0.9) { 1 } else { 0 })) as f64), &self.g_P_5843.r().d[16].get(), 0.9);
                }
                x_6394 = x_6394 + 1;
            }
            i_2_9094 = i_2_9094 + 1;
        }
    }

    fn f_spouts_914(&self) {
        let mut a_6503: f64 = f64::NAN;
        let mut i_6504: i64 = 0;
        let mut j_6505: i64 = 0;
        let mut y_6506: i64 = 0;
        let mut z_6507: [f64; 5] = <[f64; 5]>::u();
        let mut u_6508: f64 = f64::NAN;
        let mut x_6509: f64 = f64::NAN;
        let mut h_6510: f64 = f64::NAN;
        let mut c1_6511: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6512: Arr<f64> = <Arr<f64>>::u();
        let mut wdt_6513: f64 = f64::NAN;
        let mut u_3_9160: f64 = f64::NAN;
        let mut j_3_9164: i64 = 0;
        a_6503 = self.g_s_5842.r().d[15].get();
        c1_6511 = self.f_mx_832_1(&self.g_P_5843.r().d[16].get(), &self.g_P_5843.r().d[20].get(), 0.35);
        c2_6512 = self.g_P_5843.r().d[20].get();
        if (a_6503 < 0.03) {
            return;
        }
        i_6504 = 0;;
        'l1: while (i_6504 < self.g_SPT_5922.len()) {
            z_6507 = self.g_SPT_5922.get(i_6504);;
            h_6510 = ((z_6507[3] - z_6507[1]) * self.f_sm_830_0(a_6503, 0, 0.7));;
            y_6506 = 0;;
            'l2: while ((y_6506 as f64) < h_6510) {
                u_6508 = ((y_6506 as f64) / (z_6507[3] - z_6507[1]));;
                x_6509 = self.f_lerp_829_0(z_6507[0], z_6507[2], m::sqrt(u_6508));;
                wdt_6513 = ((z_6507[4] * (0.6 + (0.7 * u_6508))) * m::min(1.0, (a_6503 * 1.2)));;
                j_6505 = 0;;
                'l3: while ((j_6505 as f64) < wdt_6513) {
                    if (self.f_hs_831_0(((((j_6505 as f64) * 3.1) + ((i64f(m::floor((((y_6506 as f64) - (self.g_t_5844.get() * 22.0)) / 3.5))) as f64) * 1.7)) + (i_6504 as f64))) > 0.2) {
                        self.f_q_836(((x_6509 + (j_6505 as f64)) - (wdt_6513 / 2.0)), (z_6507[1] + (y_6506 as f64)), &(if (((j_6505 + i_6504) % 3) != 0) { c1_6511.clone() } else { c2_6512.clone() }), f64::NAN);
                    }
                    j_6505 = j_6505 + 1;
                }
                y_6506 = y_6506 + 1;
            }
            if (h_6510 > ((z_6507[3] - z_6507[1]) - 2.0)) {
                j_3_9164 = 0;;
                'l4: while (j_3_9164 < 6) {
                    u_3_9160 = self.f_mod_833_0(((self.g_t_5844.get() * 1.7) + self.f_hs_831_1(((j_3_9164 * 2) + i_6504))), 1);;
                    self.f_q_836((z_6507[2] + (((self.f_hs_831_1(((j_3_9164 * 5) + i_6504)) - 0.5) * 10.0) * u_3_9160)), (z_6507[3] - (((5.0 * u_3_9160) * (1.4 - u_3_9160)) * self.f_hs_831_1((j_3_9164 + 3)))), &self.g_P_5843.r().d[16].get(), (1.0 - (u_3_9160 * 0.5)));
                    j_3_9164 = j_3_9164 + 1;
                }
            }
            i_6504 = i_6504 + 1;
        }
    }

    fn f_floatLeaf_919_0(&self, x_6539: f64, y_6540: f64, i_6541: f64, big_6542: i64) {
        let mut c_6543: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_2_9179: i64 = 0;
        let mut y_2_9180: i64 = 0;
        c_6543 = self.g_FK_5907.getf((i_6541 % 4.0));
        x_2_9179 = i64f(m::round(x_6539));;
        y_2_9180 = i64f(m::round(y_6540));;
        if ((x_2_9179 < 0) || (y_2_9180 > 63)) {
            return;
        }
        if (y_2_9180 < 49) {
            self.f_q_836((x_2_9179 as f64), (y_2_9180 as f64), &c_6543.get(1), f64::NAN);
        } else {
            if ((y_2_9180 < 54) && !(big_6542 != 0)) {
                self.f_bar_837_0(x_2_9179, y_2_9180, 2, 1, &c_6543.getf((i_6541 % 2.0)), f64::NAN);
            } else {
                self.f_bar_837_0(x_2_9179, y_2_9180, 3, 1, &c_6543.get(0), f64::NAN);
                self.f_q_836(((x_2_9179 + (if tr((i_6541 % 2.0)) { 0 } else { 2 })) as f64), ((y_2_9180 - 1) as f64), &c_6543.get(1), f64::NAN);
            }
        }
    }

    fn f_rideLeaves_920(&self) {
        let mut i_6544: i64 = 0;
        let mut e_6545: Arr<f64> = <Arr<f64>>::u();
        let mut v_6546: [f64; 2] = <[f64; 2]>::u();
        let mut k_6547: f64 = f64::NAN;
        let mut c_6548: [f64; 4] = <[f64; 4]>::u();
        let mut rush_6549: f64 = f64::NAN;
        let mut h_6550: f64 = f64::NAN;
        let mut hold_6551: f64 = f64::NAN;
        let mut u_6552: f64 = f64::NAN;
        let mut X_6553: f64 = f64::NAN;
        let mut Y_6554: f64 = f64::NAN;
        let mut cap_6555: i64 = 0;
        let mut rel_6556: bool = false;
        let mut i_2_9181: i64 = 0;
        let mut k_2_9184: f64 = f64::NAN;
        let mut k_3_9185: f64 = f64::NAN;
        let mut k_4_9186: f64 = f64::NAN;
        let mut k_5_9187: i64 = 0;
        let mut X_2_9189: f64 = f64::NAN;
        let mut v_2_9193: [f64; 2] = <[f64; 2]>::u();
        rush_6549 = self.g_s_5842.r().d[17].get();
        hold_6551 = 0.0;
        cap_6555 = (if (self.g_s_5842.r().d[16].get() < 0.6) { 11 } else { 0 });
        rel_6556 = ((self.g_s_5842.r().d[41].get() > 17.0) || (self.g_s_5842.r().d[16].get() > 0.6));
        i_6544 = 0;;
        'l1: while (i_6544 < self.g_s_5842.r().rl_.r().len()) {
            hold_6551 = (hold_6551 + self.g_s_5842.r().rl_.r().at(i_6544).get(4));;
            i_6544 = i_6544 + 1;
        }
        i_2_9181 = 0;;
        'l2: while (i_2_9181 < self.g_s_5842.r().rl_.r().len()) {
            'c2: {
                e_6545 = self.g_s_5842.r().rl_.r().get(i_2_9181);;
                h_6550 = (self.g_dt_5845.get() * rush_6549);;
                if tr(e_6545.get(4)) {
                    {  let t0 = e_6545.get(5); let t1 = (t0 + ((self.g_dt_5845.get() * (0.42 + (0.5 / (0.4 + e_6545.get(6))))) * rush_6549)); e_6545.set(5, t1);  };
                    k_6547 = (2.4 + (e_6545.get(6) * 7.0));;
                    X_6553 = (self.g_EDDY_5932[0] + (k_6547 * m::cos(e_6545.get(5))));;
                    Y_6554 = (self.g_EDDY_5932[1] + ((k_6547 * 0.36) * m::sin(e_6545.get(5))));;
                    u_6552 = (1.0 - m::exp(((-self.g_dt_5845.get()) * 1.4)));;
                    {  let t2 = e_6545.get(0); let t3 = (t2 + ((X_6553 - e_6545.get(0)) * u_6552)); e_6545.set(0, t3);  };
                    {  let t4 = e_6545.get(1); let t5 = (t4 + ((Y_6554 - e_6545.get(1)) * u_6552)); e_6545.set(1, t5);  };
                    e_6545.set(7, self.g_E0_5934[0]);;
                    if ((rel_6556 && (self.g_s_5842.r().d[41].get() > (17.0 + ((i_2_9181 as f64) * 0.11)))) || (self.g_s_5842.r().d[16].get() > 0.6)) {
                        e_6545.set(4, 0.0);;
                        e_6545.set(7, 1.0);;
                    }
                } else {
                    if (e_6545.get(7) > 0.0) {
                        X_2_9189 = (self.f_along_835(&self.g_CX_5807, e_6545.get(1)) - (self.f_along_835(&self.g_HWD_5808, e_6545.get(1)) * 0.74));;
                        {  let t6 = e_6545.get(7); let t7 = (t6 + self.g_dt_5845.get()); e_6545.set(7, t7);  };
                        v_6546 = self.f_vel_849(X_2_9189, e_6545.get(1));;
                        k_2_9184 = self.f_sm_830_0(e_6545.get(7), 1, 2.6);;
                        {  let t8 = e_6545.get(0); let t9 = (t8 + (((v_6546[0] * k_2_9184) + (self.f_clamp_828_0((X_2_9189 - e_6545.get(0)), (-14), 14) * 0.9)) * h_6550)); e_6545.set(0, t9);  };
                        {  let t10 = e_6545.get(1); let t11 = (t10 + (((v_6546[1] * k_2_9184) + (if ((e_6545.get(1) > 52.0) && (k_2_9184 < 1.0)) { (-1.5) } else { 0.0 })) * h_6550)); e_6545.set(1, t11);  };
                        if ((m::abs((X_2_9189 - e_6545.get(0))) < 2.0) && (k_2_9184 >= 1.0)) {
                            e_6545.set(7, self.g_E0_5934[0]);;
                        }
                    } else {
                        v_2_9193 = self.f_vel_849(e_6545.get(0), e_6545.get(1));;
                        {  let t12 = e_6545.get(0); let t13 = (t12 + (v_2_9193[0] * h_6550)); e_6545.set(0, t13);  };
                        {  let t14 = e_6545.get(1); let t15 = (t14 + (v_2_9193[1] * h_6550)); e_6545.set(1, t15);  };
                        k_3_9185 = ((e_6545.get(0) - self.f_along_835(&self.g_CX_5807, e_6545.get(1))) / self.f_along_835(&self.g_HWD_5808, e_6545.get(1)));;
                        if ((((((!rel_6556 && (self.g_s_5842.r().d[41].get() > 1.0)) && (self.g_s_5842.r().d[41].get() < 15.0)) && (hold_6551 < (cap_6555 as f64))) && (k_3_9185 < (-0.45))) && (e_6545.get(1) > 51.0)) && (e_6545.get(1) < 54.5)) {
                            e_6545.set(4, 1.0);;
                            hold_6551 = hold_6551 + 1.0;
                            e_6545.set(5, (-0.6));;
                            {  let t16 = self.f_hs_831_0((((i_2_9181 as f64) * 5.7) + e_6545.get(3))); e_6545.set(6, t16); };
                        }
                    }
                }
                if (e_6545.get(1) > 64.0) {
                    {  let t17 = e_6545.get(3); let n_ = t17 + 1.0; e_6545.set(3, n_);  };
                    k_4_9186 = self.f_hs_831_0((((i_2_9181 as f64) * 3.1) + (e_6545.get(3) * 1.7)));;
                    e_6545.set(1, (46.6 + self.g_E0_5934[0]));;
                    e_6545.set(0, (81.0 + ((k_4_9186 - 0.5) * 14.0)));;
                    e_6545.set(4, 0.0);;
                    e_6545.set(7, self.g_E0_5934[0]);;
                }
                if ((self.g_s_5842.r().d[11].get() > (0.2 + (0.03 * (i_2_9181 as f64)))) && ((i_2_9181 % 2) != 0)) {
                    break 'c2;
                }
                k_5_9187 = 0;;
                'l3: while (k_5_9187 < self.g_ROCKS_5830.len()) {
                    c_6548 = self.g_ROCKS_5830.get(k_5_9187);;
                    if (((!tr(e_6545.get(4)) && (m::abs((e_6545.get(0) - c_6548[0])) < (c_6548[2] + 1.0))) && (e_6545.get(1) > (c_6548[1] - 2.0))) && (e_6545.get(1) < (c_6548[1] + 1.6))) {
                        {  let t18 = e_6545.get(0); let t19 = (t18 + ((((if (e_6545.get(0) < c_6548[0]) { (-1) } else { 1 }) * 16) as f64) * h_6550)); e_6545.set(0, t19);  };
                        {  let t20 = e_6545.get(1); let t21 = (t20 + (4.0 * h_6550)); e_6545.set(1, t21);  };
                    }
                    k_5_9187 = k_5_9187 + 1;
                }
                self.f_floatLeaf_919_0(e_6545.get(0), (e_6545.get(1) + (if tr(e_6545.get(4)) { 0.0 } else { (0.5 * m::sin(((self.g_t_5844.get() * 5.0) + (i_2_9181 as f64)))) })), e_6545.get(2), 0);
            }
            i_2_9181 = i_2_9181 + 1;
        }
    }

    fn f_lerp_829_1(&self, a_5969: i64, b_5970: i64, t_5971: f64) -> f64 {
        return ((a_5969 as f64) + (((b_5970 - a_5969) as f64) * t_5971));
    }

    fn f_ln_838(&self, x0_6005: f64, y0_6006: f64, x1_6007: f64, y1_6008: f64, c_6009: &Arr<f64>, a_6010: f64) {
        let mut n_6011: i64 = 0;
        let mut i_6012: i64 = 0;
        let mut x0_2_8945: i64 = 0;
        let mut y0_2_8946: i64 = 0;
        let mut x1_2_8947: i64 = 0;
        let mut y1_2_8948: i64 = 0;
        x0_2_8945 = i64f(m::round(x0_6005));;
        y0_2_8946 = i64f(m::round(y0_6006));;
        x1_2_8947 = i64f(m::round(x1_6007));;
        y1_2_8948 = i64f(m::round(y1_6008));;
        n_6011 = ((x1_2_8947 - x0_2_8945).abs()).max((y1_2_8948 - y0_2_8946).abs());
        i_6012 = 0;;
        'l1: while (i_6012 <= n_6011) {
            self.f_q_836((i64f(m::round(self.f_lerp_829_1(x0_2_8945, x1_2_8947, (if (n_6011 != 0) { ((i_6012 as f64) / (n_6011 as f64)) } else { 0.0 })))) as f64), (i64f(m::round(self.f_lerp_829_1(y0_2_8946, y1_2_8948, (if (n_6011 != 0) { ((i_6012 as f64) / (n_6011 as f64)) } else { 0.0 })))) as f64), &c_6009, a_6010);
            i_6012 = i_6012 + 1;
        }
    }

    fn f_bar_837_2(&self, x_5997: f64, y_5998: f64, w_5999: i64, h_6000: i64, c_6001: &Arr<f64>, a_6002: f64) {
        let mut j_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut x_2_8941: i64 = 0;
        let mut y_2_8942: i64 = 0;
        let mut w_2_8943: i64 = 0;
        x_2_8941 = i64f(m::round(x_5997));;
        y_2_8942 = i64f(m::round(y_5998));;
        w_2_8943 = w_5999;;
        j_6003 = 0;
        'l1: while (j_6003 < h_6000) {
            i_6004 = 0;
            'l2: while (i_6004 < w_2_8943) {
                self.f_q_836(((x_2_8941 + i_6004) as f64), ((y_2_8942 + j_6003) as f64), &c_6001, a_6002);
                i_6004 = i_6004 + 1;
            }
            j_6003 = j_6003 + 1;
        }
    }

    fn f_drift_921(&self) {
        let mut a_6557: f64 = f64::NAN;
        let mut x_6558: f64 = f64::NAN;
        let mut y_6559: f64 = f64::NAN;
        let mut u_6560: [f64; 2] = <[f64; 2]>::u();
        let mut d_6561: f64 = f64::NAN;
        let mut i_6562: i64 = 0;
        let mut big_6563: f64 = f64::NAN;
        let mut L_6564: f64 = f64::NAN;
        let mut c_6565: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6566: Arr<f64> = <Arr<f64>>::u();
        let mut X_6567: [f64; 4] = <[f64; 4]>::u();
        let mut Y_6568: f64 = f64::NAN;
        let mut u_3_9197: f64 = f64::NAN;
        let mut i_3_9199: i64 = 0;
        let mut i_4_9200: i64 = 0;
        let mut X_3_9202: f64 = f64::NAN;
        a_6557 = self.g_s_5842.r().d[42].get();
        big_6563 = self.g_s_5842.r().d[46].get();
        L_6564 = (if tr(big_6563) { 6.0 } else { 4.5 });
        c_6565 = self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_ik_5853.get(), 0.15);
        c1_6566 = self.g_P_5843.r().d[24].get();
        if (a_6557 > 9.0) {
            return;
        }
        if (a_6557 < 1.0) {
            y_6559 = (22.0 + ((25.0 * a_6557) * a_6557));;
            x_6558 = 82.0;;
            d_6561 = (0.9 + a_6557);;
            if (y_6559 > 45.0) {
                return;
            }
            L_6564 = (L_6564 * 0.7);;
        } else {
            if (a_6557 < 1.7) {
                return;
            } else {
                if (self.g_s_5842.r().d[45].get() < 46.0) {
                    self.g_s_5842.r().d[45].set(48.0);;
                    self.g_s_5842.r().d[44].set(80.0);;
                }
                u_6560 = self.f_vel_849(self.g_s_5842.r().d[44].get(), self.g_s_5842.r().d[45].get());;
                { let t0 = self.g_s_5842.get(); let t1 = t0.d[44].get(); let t2 = (t1 + ((((u_6560[0] + (1.2 * m::sin((a_6557 * 1.7)))) * self.g_dt_5845.get()) * self.g_s_5842.r().d[17].get()) * 0.8)); t0.d[44].set(t2);  };
                { let t3 = self.g_s_5842.get(); let t4 = t3.d[45].get(); let t5 = (t4 + (((u_6560[1] * self.g_dt_5845.get()) * self.g_s_5842.r().d[17].get()) * 0.8)); t3.d[45].set(t5);  };
                i_6562 = 0;;
                'l1: while (i_6562 < self.g_ROCKS_5830.len()) {
                    X_6567 = self.g_ROCKS_5830.get(i_6562);;
                    if (((m::abs((self.g_s_5842.r().d[44].get() - X_6567[0])) < (X_6567[2] + 5.0)) && (self.g_s_5842.r().d[45].get() > (X_6567[1] - 3.0))) && (self.g_s_5842.r().d[45].get() < (X_6567[1] + 2.0))) {
                        { let t6 = self.g_s_5842.get(); let t7 = t6.d[44].get(); let t8 = (t7 + ((((if (self.g_s_5842.r().d[44].get() < X_6567[0]) { (-1) } else { 1 }) * 14) as f64) * self.g_dt_5845.get())); t6.d[44].set(t8);  };
                    }
                    i_6562 = i_6562 + 1;
                }
                x_6558 = self.g_s_5842.r().d[44].get();;
                y_6559 = (self.g_s_5842.r().d[45].get() + (0.8 * m::sin((a_6557 * 6.0))));;
                d_6561 = ((0.5 * m::sin((a_6557 * 1.3))) - 0.2);;
                L_6564 = (L_6564 * self.f_clamp_828_1(((y_6559 - 40.0) / 13.0), 0.5, 1.5));;
                if (y_6559 > 70.0) {
                    self.g_s_5842.r().d[42].set(99.0);;
                    return;
                }
            }
        }
        X_3_9202 = (m::cos(d_6561) * L_6564);;
        Y_6568 = ((m::sin(d_6561) * L_6564) * 0.8);;
        self.f_ln_838((x_6558 - X_3_9202), ((y_6559 - Y_6568) + 1.0), (x_6558 + X_3_9202), ((y_6559 + Y_6568) + 1.0), &c_6565, f64::NAN);
        self.f_ln_838((x_6558 - X_3_9202), (y_6559 - Y_6568), (x_6558 + X_3_9202), (y_6559 + Y_6568), &c1_6566, f64::NAN);
        if tr(big_6563) {
            self.f_bar_837_2(((x_6558 - X_3_9202) - 1.0), (y_6559 - Y_6568), 2, 2, &self.f_mx_832_1(&self.g_P_5843.r().d[11].get(), &self.g_P_5843.r().d[24].get(), 0.3), f64::NAN);
            self.f_ln_838(x_6558, y_6559, (x_6558 + 1.0), (y_6559 - 3.0), &c_6565, f64::NAN);
        }
        i_3_9199 = 0;;
        'l2: while (i_3_9199 < (if tr(big_6563) { 2 } else { 5 })) {
            u_3_9197 = ((((i_3_9199 as f64) / ((if tr(big_6563) { 1 } else { 4 }) as f64)) * 1.6) - 0.6);;
            self.f_bar_837_2(((x_6558 + (X_3_9202 * u_3_9197)) - 1.0), (((y_6559 + (Y_6568 * u_3_9197)) - 1.0) - (((i_3_9199 % 2) * 2) as f64)), 3, 2, &self.g_FK_5907.at((if ((i_3_9199 % 2) != 0) { 1 } else { 0 })).get((if ((i_3_9199 % 2) != 0) { 1 } else { 0 })), f64::NAN);
            self.f_q_836(((x_6558 + (X_3_9202 * u_3_9197)) + ((if ((i_3_9199 % 2) != 0) { (-2) } else { 2 }) as f64)), ((y_6559 + (Y_6568 * u_3_9197)) - 2.0), &self.g_FK_5907.at(0).get(0), f64::NAN);
            i_3_9199 = i_3_9199 + 1;
        }
        if (a_6557 > 1.7) {
            i_4_9200 = (-5);;
            'l3: while (i_4_9200 < 6) {
                if (self.f_hs_831_0((((i_4_9200 as f64) * 1.7) + (i64f(m::floor((a_6557 * 7.0))) as f64))) > 0.45) {
                    self.f_q_836((x_6558 + (((i_4_9200 as f64) * L_6564) / 5.0)), ((y_6559 + 2.0) + ((i_4_9200.abs() as f64) * 0.1)), &self.g_P_5843.r().d[16].get(), 0.9);
                }
                i_4_9200 = i_4_9200 + 1;
            }
        }
    }

    fn f_lerp_829_2(&self, a_5969: f64, b_5970: f64, t_5971: i64) -> f64 {
        return (a_5969 + ((b_5970 - a_5969) * (t_5971 as f64)));
    }

    fn f_noise_834(&self, x_5982: f64, y_5983: i64) -> f64 {
        let mut i_5984: i64 = 0;
        let mut j_5985: i64 = 0;
        let mut u_5986: f64 = f64::NAN;
        let mut v_5987: i64 = 0;
        let mut u_2_8937: f64 = f64::NAN;
        let mut v_2_8938: i64 = 0;
        i_5984 = i64f(m::floor(x_5982));
        j_5985 = y_5983;
        u_5986 = (x_5982 - (i_5984 as f64));
        v_5987 = (y_5983 - j_5985);
        u_2_8937 = ((u_5986 * u_5986) * (3.0 - (2.0 * u_5986)));;
        v_2_8938 = ((v_5987 * v_5987) * (3 - (2 * v_5987)));;
        return self.f_lerp_829_2(self.f_lerp_829_0(self.f_hs_831_1((i_5984 + (j_5985 * 57))), self.f_hs_831_1(((i_5984 + 1) + (j_5985 * 57))), u_2_8937), self.f_lerp_829_0(self.f_hs_831_1(((i_5984 + (j_5985 * 57)) + 57)), self.f_hs_831_1(((i_5984 + 58) + (j_5985 * 57))), u_2_8937), v_2_8938);
    }

    fn f_mist_937(&self, k_6671: i64) {
        let mut a_6672: f64 = f64::NAN;
        let mut c_6673: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6674: Arr<f64> = <Arr<f64>>::u();
        let mut B_6675: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut i_6676: i64 = 0;
        let mut b_6677: [f64; 5] = <[f64; 5]>::u();
        let mut X_6678: f64 = f64::NAN;
        let mut x_6679: i64 = 0;
        let mut y_6680: i64 = 0;
        let mut h_6681: f64 = f64::NAN;
        let mut e_6682: f64 = f64::NAN;
        let mut u_6683: f64 = f64::NAN;
        a_6672 = self.g_w_5846.r().get(4);
        c_6673 = self.f_mx_832_1(&self.g_P_5843.r().d[6].get(), &self.g_P_5843.r().d[5].get(), (0.1 + (0.14 * (k_6671 as f64))));
        hi_6674 = self.f_mx_832_6(&c_6673, self.g_WHITE_5864, ((0.24 * self.g_wd_5848.get()) + 0.07));
        B_6675 = self.g_MB_5953.get(k_6671);
        if (a_6672 < 0.02) {
            return;
        }
        i_6676 = 0;;
        'l1: while (i_6676 < B_6675.len()) {
            b_6677 = B_6675.get(i_6676);;
            X_6678 = (self.f_mod_833_0(((b_6677[0] + (self.g_t_5844.get() * b_6677[4])) + 130.0), 270) - 130.0);;
            x_6679 = 0.max(i64f(m::floor(X_6678)));;
            'l2: while ((x_6679 as f64) < m::min(128.0, (X_6678 + b_6677[2]))) {
                u_6683 = (((x_6679 as f64) - X_6678) / b_6677[2]);;
                e_6682 = m::min(1.0, (m::min(u_6683, (1.0 - u_6683)) * 6.0));;
                h_6681 = (((b_6677[3] * e_6682) + (1.6 * m::sin(((((x_6679 as f64) * 0.11) + ((i_6676 * 2) as f64)) + (self.g_t_5844.get() * 0.12))))) + (1.2 * (self.f_noise_834(((x_6679 as f64) / 4.0), i_6676) - 0.5)));;
                y_6680 = 0;;
                'l3: while ((y_6680 as f64) < h_6681) {
                    self.f_q_836((x_6679 as f64), ((b_6677[1] + (y_6680 as f64)) - (h_6681 * 0.5)), &(if (y_6680 < 3) { hi_6674.clone() } else { c_6673.clone() }), ((((if (k_6671 != 0) { 0.5 } else { 0.84 }) * a_6672) * e_6682) * (if ((y_6680 as f64) > (h_6681 - 3.0)) { 0.6 } else { (if (y_6680 < 4) { (0.3 + (0.18 * (y_6680 as f64))) } else { 1.0 }) })));
                    y_6680 = y_6680 + 1;
                }
                x_6679 = x_6679 + 1;
            }
            i_6676 = i_6676 + 1;
        }
    }

    fn f_trunk_905(&self) {
        let mut i_6446: i64 = 0;
        let mut m_6447: [f64; 3] = <[f64; 3]>::u();
        let mut K_6448: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        K_6448 = Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_P_5843.r().d[9].get(), 0.3), self.f_mx_832_1(&self.g_P_5843.r().d[24].get(), &self.g_P_5843.r().d[8].get(), 0.3), self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_ik_5853.get(), 0.4)]);
        i_6446 = 0;;
        'l1: while (i_6446 < self.g_TRUNK_5837.len()) {
            m_6447 = self.g_TRUNK_5837.get(i_6446);;
            self.f_q_836(m_6447[0], m_6447[1], &K_6448.getf(m_6447[2]), f64::NAN);
            i_6446 = i_6446 + 1;
        }
    }

    fn f_sm_830_4(&self, p_5972: f64, a_5973: f64, b_5974: f64) -> f64 {
        let mut t_5975: f64 = f64::NAN;
        t_5975 = self.f_clamp_828_0(((p_5972 - a_5973) / (b_5974 - a_5973)), 0, 1);
        return ((t_5975 * t_5975) * (3.0 - (2.0 * t_5975)));
    }

    fn f_gust_902(&self, x_6423: f64) -> f64 {
        let mut u_6424: f64 = f64::NAN;
        u_6424 = ((((self.g_s_5842.r().d[36].get() * 34.0) - x_6423) - 6.0) / 20.0);
        return (self.g_s_5842.r().d[38].get() * m::exp(((-u_6424) * u_6424)));
    }

    fn f_dab_901(&self, p_6407: &R<S25>, X_6408: f64, Y_6409: f64, K_6410: &Arr<Arr<f64>>, a_6411: f64, b_6412: f64, top_6413: &Arr<f64>, ss_6414: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut A_6415: Ta<f64> = <Ta<f64>>::u();
        let mut n_6416: i64 = 0;
        let mut j_6417: i64 = 0;
        let mut x_6418: f64 = f64::NAN;
        let mut y_6419: f64 = f64::NAN;
        let mut z_6420: f64 = f64::NAN;
        let mut c_6421: Arr<f64> = <Arr<f64>>::u();
        let mut h_6422: f64 = f64::NAN;
        A_6415 = p_6407.a_.get();
        n_6416 = A_6415.len();
        j_6417 = 0;;
        'l1: while (j_6417 < n_6416) {
            'c1: {
                x_6418 = (X_6408 + A_6415.get(j_6417));;
                y_6419 = (Y_6409 + A_6415.get((j_6417 + 1)));;
                if ((((x_6418 < 0.0) || (x_6418 >= 128.0)) || (y_6419 < 0.0)) || (y_6419 >= 64.0)) {
                    break 'c1;
                }
                h_6422 = A_6415.get((j_6417 + 3));;
                c_6421 = (if (h_6422 < a_6411) { top_6413.clone() } else { (if (h_6422 < b_6412) { ss_6414.clone() } else { K_6410.getf(A_6415.get((j_6417 + 2))) }) });;
                z_6420 = (((y_6419 * 128.0) + x_6418) * 3.0);;
                l_g_fb_5.setf(z_6420, c_6421.get(0));;
                l_g_fb_5.setf((z_6420 + 1.0), c_6421.get(1));;
                l_g_fb_5.setf((z_6420 + 2.0), c_6421.get(2));;
            }
            j_6417 = (j_6417 + 4);;
        }
    }

    fn f_crowns_903(&self, bk_6425: i64) {
        let mut i_6426: i64 = 0;
        let mut p_6427: R<S25> = <R<S25>>::u();
        let mut K_6428: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut dx_6429: i64 = 0;
        let mut dy_6430: f64 = f64::NAN;
        let mut W0_6431: f64 = f64::NAN;
        let mut sn_6432: f64 = f64::NAN;
        let mut ice_6433: f64 = f64::NAN;
        let mut top_6434: Arr<f64> = <Arr<f64>>::u();
        let mut lean_6435: f64 = f64::NAN;
        let mut sg_6436: f64 = f64::NAN;
        let mut L_6437: i64 = 0;
        let mut g_6438: f64 = f64::NAN;
        let mut wd0_6439: f64 = f64::NAN;
        let mut dy_2_9115: i64 = 0;
        W0_6431 = self.g_s_5842.r().d[14].get();
        ice_6433 = self.g_s_5842.r().d[12].get();
        top_6434 = self.f_mx_832_1(&self.g_snow_5855.get(), &self.g_P_5843.r().d[10].get(), 0.1);
        lean_6435 = (self.f_sm_830_4(W0_6431, 0.15, 1.5) * 3.4);
        L_6437 = self.g_PADS_5833.len();
        wd0_6439 = m::min(1.0, W0_6431);
        i_6426 = 0;;
        'l1: while (i_6426 < L_6437) {
            'c1: {
                p_6427 = self.g_PADS_5833.get(i_6426);;
                if (p_6427.bk_.get() != (bk_6425 as f64)) {
                    break 'c1;
                }
                K_6428 = self.g_FK_5907.getf(p_6427.fam_.get());;
                g_6438 = self.f_gust_902(p_6427.x_.get());;
                sn_6432 = (self.g_s_5842.r().d[11].get() * (1.0 - self.g_s_5842.r().ps_.r().get(i_6426)));;
                sg_6436 = (((1.4 * sn_6432) + (0.8 * ice_6433)) + (0.7 * self.g_r_5847.r().get(6)));;
                dx_6429 = i64f(m::round((p_6427.fx_.get() * ((lean_6435 + (2.4 * g_6438)) + (((0.35 + (0.9 * wd0_6439)) + (0.5 * g_6438)) * m::sin(((self.g_s_5842.r().d[23].get() * (1.1 + (0.2 * p_6427.fx_.get()))) + p_6427.ph_.get())))))));;
                dy_6430 = ((p_6427.fx_.get() * 0.7) * ((sg_6436 - (0.9 * g_6438)) + ((0.25 + (wd0_6439 * 0.5)) * m::sin(((self.g_s_5842.r().d[23].get() * 0.9) + (p_6427.ph_.get() * 2.0))))));;
                if (((i_6426 as f64) == self.g_s_5842.r().d[48].get()) && (self.g_s_5842.r().d[47].get() < 2.0)) {
                    dy_6430 = (dy_6430 - ((1.8 * m::exp(((-(self.g_s_5842.r().d[47].get())) * 2.0))) * m::cos((self.g_s_5842.r().d[47].get() * 9.0))));;
                }
                dy_2_9115 = i64f(m::round(dy_6430));;
                if ((p_6427.x_.get() > 120.0) && (p_6427.y_.get() < 12.0)) {
                    dx_6429 = 0.max(dx_6429);;
                }
                self.f_dab_901(&p_6427, (p_6427.x_.get() + (dx_6429 as f64)), (p_6427.y_.get() + (dy_2_9115 as f64)), &K_6428, (sn_6432 * 0.8), (ice_6433 * 0.36), &top_6434, &self.g_P_5843.r().d[10].get());
            }
            i_6426 = i_6426 + 1;
        }
    }

    fn f_cells_910(&self, l_6481: &Arr<R<S27>>, K_6482: &R<S26>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6483: i64 = 0;
        let mut m_6484: R<S27> = <R<S27>>::u();
        let mut c_6485: Arr<f64> = <Arr<f64>>::u();
        let mut i_6486: f64 = f64::NAN;
        n_6483 = 0;
        'l1: while (n_6483 < l_6481.len()) {
            m_6484 = l_6481.get(n_6483);;
            c_6485 = K_6482.dg(m_6484._1_.get());;
            i_6486 = (m_6484._0_.get() * 3.0);;
            l_g_fb_5.setf(i_6486, c_6485.get(0));;
            l_g_fb_5.setf((i_6486 + 1.0), c_6485.get(1));;
            l_g_fb_5.setf((i_6486 + 2.0), c_6485.get(2));;
            n_6483 = n_6483 + 1;
        }
    }

    fn f_hut_911(&self) {
        let mut lk_6487: f64 = f64::NAN;
        let mut wa_6488: [f64; 3] = <[f64; 3]>::u();
        let mut pa_6489: Arr<f64> = <Arr<f64>>::u();
        let mut K_6490: R<S26> = <R<S26>>::u();
        lk_6487 = ((self.g_s_5842.r().d[10].get() * ((0.5 + (0.45 * self.g_wn_5850.get())) + (0.35 * self.g_wu_5849.get()))) * (0.96 + (0.04 * m::sin((self.g_t_5844.get() * 1.3)))));
        wa_6488 = [255.0, 206.0, 120.0];
        pa_6489 = self.f_mx_832_5(self.f_mx_832_8(&self.g_P_5843.r().d[11].get(), self.g_WHITE_5864, (0.4 * self.g_wd_5848.get())), [255.0, 218.0, 120.0], m::max((0.22 * self.g_wd_5848.get()), lk_6487));
        K_6490 = { let t0: Arr<f64> = self.f_mx_832_5(self.f_mx_832_0(&self.g_P_5843.r().d[23].get(), &self.g_P_5843.r().d[12].get(), 0.2), wa_6488, (lk_6487 * 0.22)); let t1: Arr<f64> = pa_6489.clone(); let t2: Arr<f64> = self.f_mx_832_6(&self.g_P_5843.r().d[23].get(), wa_6488, (lk_6487 * 0.25)); let t3: Arr<f64> = self.g_P_5843.r().d[23].get(); let t4: Arr<f64> = self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_ik_5853.get(), 0.4); let t5: Arr<f64> = self.f_mx_832_1(&self.g_P_5843.r().d[24].get(), &self.g_P_5843.r().d[11].get(), 0.4); let t6: Arr<f64> = self.g_P_5843.r().d[24].get(); let t7: Arr<f64> = self.f_mx_832_1(&self.g_P_5843.r().d[7].get(), &self.g_P_5843.r().d[11].get(), 0.4); let t8: Arr<f64> = self.g_P_5843.r().d[7].get(); R::new(S26 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }) };
        self.f_cells_910(&self.g_HB_5834, &K_6490);
        if (self.g_s_5842.r().d[10].get() > 0.02) {
            let _ = self.g_GL_5856.r().push(R::new(S23 { _0_: Cell::new(108.0), _1_: Cell::new(17.0), _2_: Cell::new(20.0), _3_: Cell::new(self.g_FIRE_5865), _4_: Cell::new((self.g_s_5842.r().d[10].get() * ((0.1 + (0.32 * self.g_wn_5850.get())) + (0.24 * self.g_wu_5849.get())))) }));
            let _ = self.g_GL_5856.r().push(R::new(S23 { _0_: Cell::new(122.0), _1_: Cell::new(17.0), _2_: Cell::new(16.0), _3_: Cell::new(self.g_FIRE_5865), _4_: Cell::new((self.g_s_5842.r().d[10].get() * ((0.08 + (0.26 * self.g_wn_5850.get())) + (0.2 * self.g_wu_5849.get())))) }));
        }
        if (self.g_s_5842.r().d[11].get() > 0.3) {
            self.f_bar_837_0(97, 20, 4, 1, &self.g_snow_5855.get(), f64::NAN);
            self.f_bar_837_0(91, 25, 2, 1, &self.g_snow_5855.get(), f64::NAN);
            self.f_bar_837_0(93, 23, 2, 1, &self.g_snow_5855.get(), f64::NAN);
        }
    }

    fn f_roof_913(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let mut K_6495: R<S26> = <R<S26>>::u();
        let mut i_6496: i64 = 0;
        let mut m_6497: R<S27> = <R<S27>>::u();
        let mut x_6498: i64 = 0;
        let mut y_6499: f64 = f64::NAN;
        let mut n_6500: f64 = f64::NAN;
        let mut a_6501: f64 = f64::NAN;
        let mut bare_6502: bool = false;
        let mut i_3_9144: i64 = 0;
        let mut i_4_9145: i64 = 0;
        let mut x_3_9150: i64 = 0;
        let mut x_4_9151: f64 = f64::NAN;
        let mut a_3_9153: f64 = f64::NAN;
        let mut y_3_9155: i64 = 0;
        K_6495 = { let t0: Arr<f64> = self.f_mx_832_1(&self.g_P_5843.r().d[25].get(), &self.g_low_5854.get(), (0.2 * self.g_sunV_5861.get())); let t1: Arr<f64> = self.g_P_5843.r().d[26].get(); let t2: Arr<f64> = self.g_P_5843.r().d[27].get(); let t3: Arr<f64> = self.f_mx_832_1(&self.g_P_5843.r().d[27].get(), &self.g_ik_5853.get(), 0.3); R::new(S26 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };
        if (self.g_moonV_5862.get() > 0.02) {
            {  let t4 = self.f_mx_832_1(&K_6495.d[9].get(), &self.g_snow_5855.get(), (0.3 * self.g_moonV_5862.get())); K_6495.d[9].set(t4); };
        }
        if (self.g_s_5842.r().d[30].get() > 0.02) {
            {  let t5 = self.f_mx_832_1(&K_6495.d[9].get(), &self.g_low_5854.get(), (0.5 * self.g_s_5842.r().d[30].get())); K_6495.d[9].set(t5); };
        }
        self.f_cells_910(&self.g_HR_5835, &K_6495);
        if (((self.g_s_5842.r().d[11].get() > 0.02) || (self.g_s_5842.r().d[12].get() > 0.02)) || (self.g_s_5842.r().d[13].get() > 0.02)) {
            i_6496 = 0;;
            'l1: while (i_6496 < self.g_HR_5835.len()) {
                'c1: {
                    m_6497 = self.g_HR_5835.get(i_6496);;
                    if (m_6497._3_.get() > 11.0) {
                        break 'c1;
                    }
                    n_6500 = ((l_g_NZ_5814.getf(((((m_6497._3_.get() + 9.0) * 128.0) + m_6497._2_.get()) - 20.0)) * 0.7) + ((m_6497._3_.get() - 3.0) * 0.02));;
                    bare_6502 = (if (self.g_s_5842.r().d[50].get() < 1.0) { (m_6497._3_.get() < (3.0 + (self.g_s_5842.r().d[50].get() * 10.0))) } else { (self.f_hs_831_0((m_6497._0_.get() * 1.7)) > ((self.g_s_5842.r().d[50].get() - 1.0) / 9.0)) });;
                    if ((bare_6502 && (m_6497._3_.get() > 4.0)) && (self.g_s_5842.r().d[11].get() > 0.02)) {
                        break 'c1;
                    }
                    if (n_6500 < (self.g_s_5842.r().d[11].get() * 1.15)) {
                        self.f_q_836(m_6497._2_.get(), m_6497._3_.get(), &(if (m_6497._3_.get() > 9.0) { self.g_P_5843.r().d[10].get() } else { self.g_snow_5855.get() }), f64::NAN);
                    } else {
                        if (n_6500 < (0.36 * self.g_s_5842.r().d[12].get())) {
                            self.f_q_836(m_6497._2_.get(), m_6497._3_.get(), &self.g_P_5843.r().d[10].get(), f64::NAN);
                        } else {
                            if (self.f_hs_831_0((m_6497._0_.get() * 1.3)) < (0.22 * self.g_s_5842.r().d[13].get())) {
                                self.f_q_836(m_6497._2_.get(), m_6497._3_.get(), &self.g_snow_5855.get(), f64::NAN);
                            }
                        }
                    }
                }
                i_6496 = i_6496 + 1;
            }
        }
        if (self.g_s_5842.r().d[11].get() > 0.3) {
            x_6498 = 106;;
            'l2: while (x_6498 < 128) {
                if (self.g_s_5842.r().d[11].get() > (0.3 + (0.6 * self.f_hs_831_0(((x_6498 as f64) * 1.3))))) {
                    self.f_q_836((x_6498 as f64), 2.0, &self.g_snow_5855.get(), f64::NAN);
                }
                x_6498 = x_6498 + 1;
            }
        }
        if ((self.g_s_5842.r().d[12].get() > 0.05) || (self.g_s_5842.r().d[11].get() > 0.05)) {
            x_3_9150 = 96;;
            'l3: while (x_3_9150 < 127) {
                self.f_bar_837_0(x_3_9150, 12, 1, i64f(m::floor((((1.0 + (3.0 * self.f_hs_831_1(x_3_9150))) * m::max(self.g_s_5842.r().d[12].get(), (self.g_s_5842.r().d[11].get() * 0.7))) + 0.3))), &self.f_mx_832_1(&self.g_snow_5855.get(), &self.g_P_5843.r().d[5].get(), 0.2), f64::NAN);
                x_3_9150 = (x_3_9150 + 3);;
            }
        }
        if ((self.g_s_5842.r().d[50].get() < 1.9) && (self.g_s_5842.r().d[11].get() > 0.3)) {
            i_3_9144 = 0;;
            'l4: while (i_3_9144 < 26) {
                'c4: {
                    a_6501 = ((self.g_s_5842.r().d[50].get() - 0.35) - (self.f_hs_831_0(((i_3_9144 as f64) * 2.7)) * 0.5));;
                    if (a_6501 < 0.0) {
                        break 'c4;
                    }
                    x_4_9151 = (95.0 + (self.f_hs_831_0(((i_3_9144 as f64) * 1.9)) * 31.0));;
                    y_6499 = (12.0 + ((24.0 * a_6501) * a_6501));;
                    if (y_6499 < 30.0) {
                        self.f_bar_837_2(x_4_9151, y_6499, (2 + (i_3_9144 % 2)), (1 + (i_3_9144 % 2)), &(if ((i_3_9144 % 4) != 0) { self.g_snow_5855.get() } else { self.g_P_5843.r().d[10].get() }), f64::NAN);
                    }
                }
                i_3_9144 = i_3_9144 + 1;
            }
        }
        a_3_9153 = m::max(m::max((self.g_r_5847.r().get(5) * 0.5), self.g_r_5847.r().get(6)), (0.7 * self.g_r_5847.r().get(11)));;
        if (a_3_9153 > 0.05) {
            i_4_9145 = 0;;
            'l5: while (i_4_9145 < 2) {
                y_3_9155 = 13;;
                'l6: while (y_3_9155 < 28) {
                    if (self.f_mod_833_1(((y_3_9155 - i64f(m::floor((self.g_t_5844.get() * 24.0)))) + (i_4_9145 * 5)), 9) > (3.0 + (3.0 * (1.0 - a_3_9153)))) {
                        self.f_q_836(((94 + i_4_9145) as f64), (y_3_9155 as f64), &self.f_mx_832_1(&self.g_P_5843.r().d[6].get(), &self.g_snow_5855.get(), 0.6), 0.85);
                    }
                    y_3_9155 = y_3_9155 + 1;
                }
                i_4_9145 = i_4_9145 + 1;
            }
        }
    }

    fn f_stoneLamp_912(&self) {
        let mut o_6491: f64 = f64::NAN;
        let mut c_6492: Arr<f64> = <Arr<f64>>::u();
        let mut d_6493: Arr<f64> = <Arr<f64>>::u();
        let mut x_6494: i64 = 0;
        o_6491 = self.g_s_5842.r().d[10].get();
        c_6492 = self.g_P_5843.r().d[7].get();
        d_6493 = self.g_P_5843.r().d[9].get();
        x_6494 = 31;
        self.f_bar_837_0((x_6494 + 1), 27, 5, 1, &d_6493, f64::NAN);
        self.f_bar_837_0((x_6494 + 2), 24, 3, 3, &self.g_P_5843.r().d[8].get(), f64::NAN);
        self.f_bar_837_0((x_6494 + 2), 24, 1, 3, &c_6492, f64::NAN);
        self.f_bar_837_0((x_6494 + 1), 21, 5, 3, &self.g_P_5843.r().d[8].get(), f64::NAN);
        self.f_bar_837_0((x_6494 + 1), 21, 1, 3, &c_6492, f64::NAN);
        self.f_bar_837_0((x_6494 + 2), 21, 3, 2, &self.f_mx_832_6(&self.g_P_5843.r().d[9].get(), self.g_LAMP_5866, o_6491), f64::NAN);
        self.f_bar_837_0(x_6494, 20, 7, 1, &d_6493, f64::NAN);
        self.f_bar_837_0((x_6494 + 1), 19, 5, 1, &c_6492, f64::NAN);
        self.f_bar_837_0((x_6494 + 3), 18, 1, 1, &c_6492, f64::NAN);
        if (self.g_s_5842.r().d[11].get() > 0.4) {
            self.f_bar_837_0(x_6494, 19, 7, 1, &self.g_snow_5855.get(), f64::NAN);
            self.f_bar_837_0((x_6494 + 2), 18, 3, 1, &self.g_snow_5855.get(), f64::NAN);
        }
        if (o_6491 > 0.02) {
            let _ = self.g_GL_5856.r().push(R::new(S23 { _0_: Cell::new(((x_6494 + 3) as f64)), _1_: Cell::new(22.0), _2_: Cell::new(15.0), _3_: Cell::new(self.g_FIRE_5865), _4_: Cell::new((o_6491 * ((0.14 + (0.42 * self.g_wn_5850.get())) + (0.3 * self.g_wu_5849.get())))) }));
        }
    }

    fn f_sag_907(&self, x_6461: f64) -> f64 {
        let mut u_6462: f64 = f64::NAN;
        let mut e_6463: f64 = f64::NAN;
        let mut a_6464: f64 = f64::NAN;
        u_6462 = ((x_6461 - 40.0) / ((91 - 40) as f64));
        if ((u_6462 <= 0.0) || (u_6462 >= 1.0)) {
            return 0.0;
        }
        e_6463 = m::sin((u_6462 * 3.141592653589793));;
        a_6464 = (self.g_s_5842.r().d[19].get() + ((0.9 * self.g_s_5842.r().d[38].get()) * m::exp((-(m::sq(((self.g_s_5842.r().d[36].get() - 2.6) / 1.5)))))));;
        return ((3.2 * e_6463) + (a_6464 * (((e_6463 * m::sin((self.g_s_5842.r().d[24].get() * 1.7))) * 0.9) + ((m::sin((u_6462 * 6.283185307179586)) * m::sin(((self.g_s_5842.r().d[24].get() * 2.3) + 1.0))) * 0.9))));
    }

    fn f_floorY_908_0(&self, x_6465: i64) -> i64 {
        return i64f(m::round((29.0 + self.f_sag_907((x_6465 as f64)))));
    }

    fn f_bridge_909(&self) {
        let mut x_6466: i64 = 0;
        let mut y_6467: i64 = 0;
        let mut i_6468: i64 = 0;
        let mut j_6469: i64 = 0;
        let mut u_6470: f64 = f64::NAN;
        let mut h_6471: f64 = f64::NAN;
        let mut c_6472: Arr<f64> = <Arr<f64>>::u();
        let mut ro_6473: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6474: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6475: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6476: Arr<f64> = <Arr<f64>>::u();
        let mut e_6477: bool = false;
        let mut k_6478: i64 = 0;
        let mut rl_6479: f64 = f64::NAN;
        let mut hi_6480: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9130: i64 = 0;
        let mut k_2_9135: f64 = f64::NAN;
        let mut i_3_9139: i64 = 0;
        c_6472 = self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_P_5843.r().d[27].get(), 0.2);
        ro_6473 = self.f_mx_832_1(&self.g_P_5843.r().d[24].get(), &self.g_P_5843.r().d[11].get(), 0.3);
        c0_6474 = self.g_P_5843.r().d[24].get();
        c1_6475 = self.f_mx_832_1(&self.g_P_5843.r().d[24].get(), &self.g_P_5843.r().d[11].get(), 0.4);
        c2_6476 = self.g_P_5843.r().d[23].get();
        rl_6479 = m::max(m::max((self.g_sunV_5861.get() * 0.5), (self.g_moonV_5862.get() * 0.4)), (self.g_s_5842.r().d[30].get() * 0.5));
        hi_6480 = (if ((self.g_sunV_5861.get() + self.g_s_5842.r().d[30].get()) > self.g_moonV_5862.get()) { self.g_low_5854.get() } else { self.g_snow_5855.get() });
        if (rl_6479 > 0.02) {
            c1_6475 = self.f_mx_832_1(&c1_6475, &hi_6480, rl_6479);;
            ro_6473 = self.f_mx_832_1(&ro_6473, &hi_6480, (rl_6479 * 0.7));;
        }
        x_6466 = 40;;
        'l1: while (x_6466 <= 91) {
            u_6470 = (((x_6466 - 40) as f64) / ((91 - 40) as f64));;
            h_6471 = (8.0 - (3.4 * m::sin((u_6470 * 3.141592653589793))));;
            y_6467 = self.f_floorY_908_0(x_6466);;
            if (((x_6466 - 40) % 6) == 3) {
                j_6469 = 1;;
                'l2: while ((j_6469 as f64) < h_6471) {
                    self.f_q_836((x_6466 as f64), ((y_6467 - j_6469) as f64), &c_6472, f64::NAN);
                    j_6469 = j_6469 + 1;
                }
            }
            k_6478 = i64f(m::round(((y_6467 as f64) - h_6471)));;
            self.f_q_836((x_6466 as f64), (k_6478 as f64), &ro_6473, f64::NAN);
            if (self.g_s_5842.r().d[11].get() > (0.25 + (0.65 * self.f_hs_831_0(((x_6466 as f64) * 1.7))))) {
                self.f_q_836((x_6466 as f64), ((k_6478 - 1) as f64), &self.g_snow_5855.get(), f64::NAN);
            }
            e_6477 = ((x_6466 % 4) == 0);;
            k_2_9135 = self.f_hs_831_0(((x_6466 as f64) * 1.9));;
            self.f_q_836((x_6466 as f64), ((y_6467 + 1) as f64), &(if e_6477 { c2_6476.clone() } else { c1_6475.clone() }), f64::NAN);
            self.f_q_836((x_6466 as f64), ((y_6467 + 2) as f64), &(if e_6477 { c2_6476.clone() } else { c0_6474.clone() }), f64::NAN);
            self.f_q_836((x_6466 as f64), ((y_6467 + 3) as f64), &c2_6476, f64::NAN);
            if (self.g_s_5842.r().d[11].get() > (0.15 + (k_2_9135 * 0.6))) {
                self.f_q_836((x_6466 as f64), (y_6467 as f64), &self.g_snow_5855.get(), f64::NAN);
                if (k_2_9135 > 0.5) {
                    self.f_q_836((x_6466 as f64), ((y_6467 + 1) as f64), &self.g_snow_5855.get(), f64::NAN);
                }
            } else {
                if (self.g_s_5842.r().d[12].get() > (0.2 + (k_2_9135 * 0.7))) {
                    self.f_q_836((x_6466 as f64), (y_6467 as f64), &self.g_P_5843.r().d[10].get(), f64::NAN);
                } else {
                    if (self.g_s_5842.r().d[13].get() > (0.3 + k_2_9135)) {
                        self.f_q_836((x_6466 as f64), (y_6467 as f64), &self.g_snow_5855.get(), f64::NAN);
                    } else {
                        if (((self.f_noise_834(((x_6466 as f64) / 3.0), 2) > 0.7) && (self.g_s_5842.r().d[16].get() < 0.7)) && (self.g_s_5842.r().d[14].get() < 0.7)) {
                            self.f_q_836((x_6466 as f64), (y_6467 as f64), &(if ((i32i(x_6466) & i32i(2)) != 0) { self.g_P_5843.r().d[14].get() } else { self.g_P_5843.r().d[15].get() }), f64::NAN);
                        }
                    }
                }
            }
            if (((x_6466 % 5) == 1) && ((self.g_s_5842.r().d[12].get() > 0.3) || (self.g_s_5842.r().d[11].get() > 0.6))) {
                i_6468 = 0;;
                'l3: while ((i_6468 as f64) < (1.0 + ((3.0 * k_2_9135) * m::max(self.g_s_5842.r().d[12].get(), (self.g_s_5842.r().d[11].get() * 0.5))))) {
                    self.f_q_836((x_6466 as f64), (((y_6467 + 4) + i_6468) as f64), &self.f_mx_832_1(&self.g_snow_5855.get(), &self.g_P_5843.r().d[5].get(), 0.2), f64::NAN);
                    i_6468 = i_6468 + 1;
                }
            }
            x_6466 = x_6466 + 1;
        }
        i_3_9139 = 0;;
        'l4: while (i_3_9139 < 2) {
            x_2_9130 = (if (i_3_9139 != 0) { 91 } else { (40 - 2) });;
            self.f_bar_837_0(x_2_9130, (29 - 9), 3, 12, &self.g_P_5843.r().d[24].get(), f64::NAN);
            self.f_bar_837_0((x_2_9130 + (if (i_3_9139 != 0) { 2 } else { 0 })), (29 - 9), 1, 12, &self.g_P_5843.r().d[23].get(), f64::NAN);
            self.f_bar_837_0((x_2_9130 - 1), (29 - 10), 5, 1, &self.g_P_5843.r().d[23].get(), f64::NAN);
            if (self.g_s_5842.r().d[11].get() > 0.3) {
                self.f_bar_837_0((x_2_9130 - 1), (29 - 11), 5, 1, &self.g_snow_5855.get(), f64::NAN);
            }
            if (rl_6479 > 0.05) {
                self.f_bar_837_0((x_2_9130 + (if (i_3_9139 != 0) { 0 } else { 2 })), (29 - 9), 1, 11, &hi_6480, m::min(1.0, (rl_6479 * 1.4)));
            }
            i_3_9139 = i_3_9139 + 1;
        }
    }

    fn f_branch_916(&self) {
        let mut c_6522: Arr<f64> = <Arr<f64>>::u();
        let mut d_6523: Arr<f64> = <Arr<f64>>::u();
        c_6522 = self.f_mx_832_1(&self.g_P_5843.r().d[23].get(), &self.g_P_5843.r().d[9].get(), 0.35);
        d_6523 = self.f_mx_832_1(&self.g_P_5843.r().d[24].get(), &self.g_P_5843.r().d[8].get(), 0.35);
        self.f_ln_838(32.0, 50.0, 40.0, 47.0, &c_6522, f64::NAN);
        self.f_ln_838(32.0, 49.0, 40.0, 46.0, &d_6523, f64::NAN);
        self.f_ln_838(40.0, 46.0, 48.0, 45.0, &d_6523, f64::NAN);
        if (self.g_s_5842.r().d[11].get() > 0.4) {
            self.f_ln_838(37.0, 46.0, 48.0, 44.0, &self.g_snow_5855.get(), f64::NAN);
        }
        (Arr::<[f64; 2]>::of(vec![[49.0, 44.0], [50.0, 45.0], [49.0, 46.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut z_6524: [f64; 2] = b0_; let mut i_6525: i64 = b1_;         if ((self.g_s_5842.r().d[11].get() < 0.4) || (i_6525 > 1)) {
            self.f_q_836(z_6524[0], z_6524[1], &self.g_FK_5907.at((if ((i_6525 % 2) != 0) { 1 } else { 0 })).get((i_6525 % 2)), f64::NAN);
        }
 });
    }

    fn f_bar_837_3(&self, x_5997: f64, y_5998: i64, w_5999: f64, h_6000: i64, c_6001: &Arr<f64>, a_6002: f64) {
        let mut j_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut x_2_8941: i64 = 0;
        let mut y_2_8942: i64 = 0;
        let mut w_2_8943: i64 = 0;
        x_2_8941 = i64f(m::round(x_5997));;
        y_2_8942 = y_5998;;
        w_2_8943 = i64f(m::round(w_5999));;
        j_6003 = 0;
        'l1: while (j_6003 < h_6000) {
            i_6004 = 0;
            'l2: while (i_6004 < w_2_8943) {
                self.f_q_836(((x_2_8941 + i_6004) as f64), ((y_2_8942 + j_6003) as f64), &c_6001, a_6002);
                i_6004 = i_6004 + 1;
            }
            j_6003 = j_6003 + 1;
        }
    }

    fn f_lampAt_872(&self, x_6182: f64, y_6183: i64) -> f64 {
        return (if (y_6183 < 34) { ((0.6 * self.g_s_5842.r().d[10].get()) * m::max(0.0, (1.0 - (m::abs((x_6182 - 108.0)) / 26.0)))) } else { 0.0 });
    }

    fn f_set_873(&self, x_6184: f64, y_6185: i64, L_6186: f64) {
        self.g_stp_5858.set(self.g_stp_5858.get() + 1);
        self.g_toneInk_5859.set(self.f_mx_832_0(&self.g_ik_5853.get(), &self.g_P_5843.r().d[9].get(), 0.5));;
        self.g_toneA_5860.set(self.f_clamp_828_3(((self.g_dark_5863.get() - (self.f_lampAt_872(x_6184, y_6185) * ((self.g_wn_5850.get() + (0.7 * self.g_wu_5849.get())) + (0.3 * self.g_wd_5848.get())))) - { let t0 = L_6186; if tr(t0) { t0 } else { 0.0 } }), 0, 0.8));;
        if (self.g_w_5846.r().get(4) > 0.0) {
            self.g_toneInk_5859.set(self.f_mx_832_4(self.g_toneInk_5859.get(), &self.g_P_5843.r().d[6].get(), self.g_w_5846.r().get(4)));;
            self.g_toneA_5860.set((self.g_toneA_5860.get() + (0.32 * self.g_w_5846.r().get(4))));;
        }
    }

    fn f_cutOn_840(&self) {
        self.g_ton_5779.set(1);;
        self.g_bx0_5780.set(999.0);;
        self.g_by0_5782.set(999.0);;
        self.g_bx1_5781.set(-1.0);;
        self.g_by1_5783.set(-1.0);;
    }

    fn f_tn_867(&self, c_6170: [f64; 3]) -> Arr<f64> {
        return self.f_mx_832_5(c_6170, self.g_toneInk_5859.get(), self.g_toneA_5860.get());
    }

    fn f_stamp_915(&self, S_6514: &Arr<Sym>, x_6515: i64, y_6516: i64, f_6517: i64) {
        let mut j_6518: i64 = 0;
        let mut i_6519: i64 = 0;
        let mut n_6520: i64 = 0;
        let mut ch_6521: Sym = Sym(0);
        j_6518 = 0;
        'l1: while (j_6518 < S_6514.len()) {
            n_6520 = self.st.len(S_6514.get(j_6518));;
            i_6519 = 0;;
            'l2: while (i_6519 < n_6520) {
                ch_6521 = self.st.char_at(S_6514.get(j_6518), ((if (f_6517 > 0) { i_6519 } else { ((n_6520 - 1) - i_6519) }) as f64));;
                if (ch_6521 != Sym(48)) {
                    self.f_q_836(((x_6515 + i_6519) as f64), ((y_6516 + j_6518) as f64), &self.f_tn_867(self.g_ZM_5924.dg(ch_6521)), f64::NAN);
                }
                i_6519 = i_6519 + 1;
            }
            j_6518 = j_6518 + 1;
        }
    }

    fn f_cutOff_841(&self, ink_6022: &Arr<f64>, ia_6023: f64, rim_6024: &Arr<f64>, ra_6025: f64, side_6026: i64) {
        let l_g_TM_5778 = self.g_TM_5778.sl();
        let l_g_TB_5777 = self.g_TB_5777.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6027: f64 = f64::NAN;
        let mut y_6028: f64 = f64::NAN;
        let mut n_6029: f64 = f64::NAN;
        let mut i_6030: f64 = f64::NAN;
        let mut x0_6031: f64 = f64::NAN;
        let mut x1_6032: f64 = f64::NAN;
        let mut y0_6033: f64 = f64::NAN;
        let mut y1_6034: f64 = f64::NAN;
        let mut y_2_8951: f64 = f64::NAN;
        let mut x_3_8953: f64 = f64::NAN;
        self.g_ton_5779.set(0);;
        if (self.g_bx1_5781.get() < 0.0) {
            return;
        }
        x0_6031 = m::max(0.0, (self.g_bx0_5780.get() - 1.0));
        x1_6032 = m::min(((128 - 1) as f64), (self.g_bx1_5781.get() + 1.0));
        y0_6033 = m::max(0.0, (self.g_by0_5782.get() - 1.0));
        y1_6034 = m::min(((64 - 1) as f64), (self.g_by1_5783.get() + 1.0));
        y_6028 = y0_6033;;
        'l1: while (y_6028 <= y1_6034) {
            x_6027 = x0_6031;;
            'l2: while (x_6027 <= x1_6032) {
                n_6029 = ((y_6028 * 128.0) + x_6027);;
                i_6030 = (n_6029 * 3.0);;
                if (l_g_TM_5778.getif(n_6029) != 0) {
                    l_g_fb_5.setf(i_6030, l_g_TB_5777.getf(i_6030));;
                    l_g_fb_5.setf((i_6030 + 1.0), l_g_TB_5777.getf((i_6030 + 1.0)));;
                    l_g_fb_5.setf((i_6030 + 2.0), l_g_TB_5777.getf((i_6030 + 2.0)));;
                    if ((ra_6025 > 0.03) && ((((x_6027 + (side_6026 as f64)) < 0.0) || ((x_6027 + (side_6026 as f64)) >= 128.0)) || !(l_g_TM_5778.getif((n_6029 + (side_6026 as f64))) != 0))) {
                        { let t0 = i_6030; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((rim_6024.get(0) - (l_g_fb_5.getif(i_6030) as f64)) * ra_6025)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (i_6030 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((rim_6024.get(1) - (l_g_fb_5.getif((i_6030 + 1.0)) as f64)) * ra_6025)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (i_6030 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((rim_6024.get(2) - (l_g_fb_5.getif((i_6030 + 2.0)) as f64)) * ra_6025)); l_g_fb_5.setf(t6, t8);  };
                    }
                } else {
                    if (((((x_6027 > 0.0) && (l_g_TM_5778.getif((n_6029 - 1.0)) != 0)) || ((x_6027 < ((128 - 1) as f64)) && (l_g_TM_5778.getif((n_6029 + 1.0)) != 0))) || ((y_6028 > 0.0) && (l_g_TM_5778.getif((n_6029 - 128.0)) != 0))) || ((y_6028 < ((64 - 1) as f64)) && (l_g_TM_5778.getif((n_6029 + 128.0)) != 0))) {
                        { let t9 = i_6030; let t10 = l_g_fb_5.getif(t9); let t11 = ((t10 as f64) + ((ink_6022.get(0) - (l_g_fb_5.getif(i_6030) as f64)) * ia_6023)); l_g_fb_5.setf(t9, t11);  };
                        { let t12 = (i_6030 + 1.0); let t13 = l_g_fb_5.getif(t12); let t14 = ((t13 as f64) + ((ink_6022.get(1) - (l_g_fb_5.getif((i_6030 + 1.0)) as f64)) * ia_6023)); l_g_fb_5.setf(t12, t14);  };
                        { let t15 = (i_6030 + 2.0); let t16 = l_g_fb_5.getif(t15); let t17 = ((t16 as f64) + ((ink_6022.get(2) - (l_g_fb_5.getif((i_6030 + 2.0)) as f64)) * ia_6023)); l_g_fb_5.setf(t15, t17);  };
                    }
                }
                x_6027 = x_6027 + 1.0;
            }
            y_6028 = y_6028 + 1.0;
        }
        y_2_8951 = self.g_by0_5782.get();;
        'l3: while (y_2_8951 <= self.g_by1_5783.get()) {
            x_3_8953 = self.g_bx0_5780.get();;
            'l4: while (x_3_8953 <= self.g_bx1_5781.get()) {
                l_g_TM_5778.setif(((y_2_8951 * 128.0) + x_3_8953), 0);;
                x_3_8953 = x_3_8953 + 1.0;
            }
            y_2_8951 = y_2_8951 + 1.0;
        }
    }

    fn f_done_874(&self, ia_6187: f64, x_6188: f64) {
        let mut L_6189: f64 = f64::NAN;
        let mut sd_6190: i64 = 0;
        L_6189 = m::max((self.g_sunV_5861.get() * 0.75), (self.g_s_5842.r().d[30].get() * 0.75));
        sd_6190 = (if (x_6188 < 66.0) { 1 } else { (-1) });
        if (L_6189 > (self.g_moonV_5862.get() * 0.5)) {
            self.f_cutOff_841(&self.g_ik_5853.get(), ia_6187, &self.g_low_5854.get(), L_6189, sd_6190);
        } else {
            self.f_cutOff_841(&self.g_ik_5853.get(), ia_6187, &self.g_snow_5855.get(), (self.g_moonV_5862.get() * 0.55), sd_6190);
        }
    }

    fn f_fisher_918(&self) {
        let mut b_6526: R<S17> = <R<S17>>::u();
        let mut away_6527: bool = false;
        let mut idle_6528: f64 = f64::NAN;
        let mut x_6529: f64 = f64::NAN;
        let mut y_6530: f64 = f64::NAN;
        let mut f_6531: i64 = 0;
        let mut S_6532: Arr<Sym> = <Arr<Sym>>::u();
        let mut u_6533: f64 = f64::NAN;
        let mut X_6534: f64 = f64::NAN;
        let mut Y_6535: f64 = f64::NAN;
        let mut i_6536: i64 = 0;
        let mut DX_6537: i64 = 0;
        let mut DY_6538: i64 = 0;
        let mut u_2_9168: f64 = f64::NAN;
        let mut u_3_9169: f64 = f64::NAN;
        let mut u_4_9170: f64 = f64::NAN;
        let mut u_5_9171: f64 = f64::NAN;
        let mut i_2_9173: i64 = 0;
        let mut X_3_9176: i64 = 0;
        let mut Y_3_9178: i64 = 0;
        b_6526 = self.g_s_5842.r().K_.get();
        away_6527 = (((self.g_pg_5852.get() == 6.0) || (self.g_pg_5852.get() == 11.0)) || (self.g_pg_5852.get() == 2.0));
        idle_6528 = { let t0 = self.g_NOFISH_5928.getf(self.g_pg_5852.get()); if tr(t0) { t0 } else { ((self.g_T3_5851.get() == 2.0) as i64 as f64) } };
        x_6529 = 44.0;
        y_6530 = 45.0;
        f_6531 = 1;
        S_6532 = self.g_KF_5926.get(0);
        DX_6537 = 52;
        DY_6538 = 55;
        {  let t1 = b_6526.c_.get(); let t2 = (t1 + self.g_dt_5845.get()); b_6526.c_.set(t2);  };
        if (b_6526.c_.get() >= 13.4) {
            b_6526.c_.set(0.0);;
        }
        if (tr(idle_6528) && (b_6526.c_.get() < 6.0)) {
            b_6526.c_.set(1.0);;
        }
        if (away_6527 && (b_6526.c_.get() < 6.0)) {
            b_6526.u_.set(m::min(1.0, (b_6526.u_.get() + (self.g_dt_5845.get() / 2.2))));;
        } else {
            if !away_6527 {
                b_6526.u_.set(m::max(0.0, (b_6526.u_.get() - (self.g_dt_5845.get() / 2.2))));;
            }
        }
        if (b_6526.u_.get() >= 1.0) {
            return;
        }
        if (b_6526.u_.get() > 0.0) {
            u_6533 = b_6526.u_.get();;
            u_2_9168 = ((u_6533 * u_6533) * (1.6 - (0.6 * u_6533)));;
            x_6529 = (44.0 + (u_2_9168 * 92.0));;
            y_6530 = (44.0 + (6.0 * m::sin((u_2_9168 * 3.141592653589793))));;
            f_6531 = (if away_6527 { 1 } else { (-1) });;
            S_6532 = self.g_KW_5927.get((i64f(m::floor((self.g_t_5844.get() * 7.0))) % 2));;
            if (!away_6527 && (u_2_9168 < 0.06)) {
                S_6532 = self.g_KF_5926.get(0);;
            }
            if (S_6532.clone().same(&self.g_KF_5926.get(0))) {
                x_6529 = 44.0;;
                y_6530 = 45.0;;
            }
        } else {
            if (((self.g_T3_5851.get() == 2.0) || (self.g_pg_5852.get() == 4.0)) || ((self.g_pg_5852.get() > 6.0) && (self.g_pg_5852.get() < 10.0))) {
                S_6532 = self.g_KF_5926.get((if (self.g_pg_5852.get() == 7.0) { 0 } else { 1 }));;
            } else {
                if ((b_6526.c_.get() < 6.0) || (b_6526.c_.get() > 8.0)) {
                    f_6531 = (if ((i64f(m::floor((b_6526.c_.get() / 1.7))) % 3) == 1) { (-1) } else { 1 });;
                } else {
                    if (b_6526.c_.get() < 6.5) {
                        u_3_9169 = ((b_6526.c_.get() - 6.0) / 0.5);;
                        x_6529 = self.f_lerp_829_1(44, DX_6537, u_3_9169);;
                        y_6530 = self.f_lerp_829_1(43, DY_6538, (u_3_9169 * u_3_9169));;
                        S_6532 = self.g_KW_5927.get(0);;
                        if (u_3_9169 > 0.4) {
                            S_6532 = self.g_KW_5927.get(1);;
                        }
                    } else {
                        if (b_6526.c_.get() < 7.0) {
                            u_4_9170 = ((b_6526.c_.get() - 6.5) / 0.5);;
                            i_6536 = 0;;
                            'l1: while (i_6536 < 7) {
                                X_6534 = (((i_6536 - 3) as f64) * (1.0 + (1.6 * u_4_9170)));;
                                Y_6535 = ((3.0 + (5.0 * self.f_hs_831_1((i_6536 * 3)))) * m::sin((m::min(1.0, (u_4_9170 * 1.2)) * 3.141592653589793)));;
                                self.f_bar_837_2(((DX_6537 as f64) + X_6534), (((DY_6538 + 1) as f64) - Y_6535), 1, 2, &self.g_P_5843.r().d[16].get(), f64::NAN);
                                i_6536 = i_6536 + 1;
                            }
                            self.f_bar_837_3((((DX_6537 - 3) as f64) - (u_4_9170 * 2.0)), (DY_6538 + 1), (7.0 + (u_4_9170 * 4.0)), 1, &self.g_P_5843.r().d[16].get(), f64::NAN);
                            return;
                        } else {
                            if (b_6526.c_.get() < 8.0) {
                                u_5_9171 = (b_6526.c_.get() - 7.0);;
                                x_6529 = self.f_lerp_829_1(DX_6537, 44, self.f_sm_830_1(u_5_9171, 0, 1));;
                                y_6530 = (self.f_lerp_829_1((DY_6538 - 1), 44, self.f_sm_830_0(u_5_9171, 0, 0.9)) - (3.0 * m::sin((u_5_9171 * 3.141592653589793))));;
                                f_6531 = (-1);;
                                S_6532 = self.g_KW_5927.get((i64f(m::floor((self.g_t_5844.get() * 8.0))) % 2));;
                            }
                        }
                    }
                }
            }
        }
        self.f_set_873(x_6529, 46, f64::NAN);
        X_3_9176 = (i64f(m::round(x_6529)) - (if (f_6531 > 0) { 2 } else { 3 }));;
        Y_3_9178 = (i64f(m::round(y_6530)) - S_6532.len());;
        self.f_cutOn_840();
        self.f_stamp_915(&S_6532, X_3_9176, Y_3_9178, f_6531);
        if (((b_6526.c_.get() > 7.0) && (b_6526.c_.get() < 9.6)) && (b_6526.u_.get() == 0.0)) {
            i_2_9173 = (X_3_9176 + (if (f_6531 > 0) { 5 } else { 0 }));;
            self.f_bar_837_0((i_2_9173 - (if (f_6531 < 0) { 1 } else { 0 })), ((Y_3_9178 + (if (S_6532.clone().same(&self.g_KF_5926.get(0))) { 1 } else { (if (S_6532.clone().same(&self.g_KW_5927.get(0))) { 2 } else { 0 }) })) - (if (((i64f(m::floor((b_6526.c_.get() * 5.0))) % 2) != 0) && (S_6532.clone().same(&self.g_KF_5926.get(0)))) { 1 } else { 0 })), 3, 2, &self.f_tn_867(self.g_ZM_5924.d[7].get()), f64::NAN);
        }
        self.f_done_874(0.8, x_6529);
    }

    fn f_slides_904(&self) {
        let mut p_6440: R<S25> = <R<S25>>::u();
        let mut i_6441: i64 = 0;
        let mut u_6442: f64 = f64::NAN;
        let mut x_6443: f64 = f64::NAN;
        let mut y_6444: f64 = f64::NAN;
        let mut a_6445: f64 = f64::NAN;
        a_6445 = self.g_s_5842.r().d[47].get();
        if ((self.g_s_5842.r().d[48].get() < 0.0) || (a_6445 > 2.2)) {
            return;
        }
        p_6440 = self.g_PADS_5833.getf(self.g_s_5842.r().d[48].get());;
        i_6441 = 0;;
        'l1: while (i_6441 < 26) {
            'c1: {
                u_6442 = (a_6445 - (self.f_hs_831_0(((i_6441 as f64) * 1.7)) * 0.5));;
                if (u_6442 < 0.0) {
                    break 'c1;
                }
                x_6443 = (((p_6440.x_.get() - (p_6440.w_.get() * 0.8)) + ((self.f_hs_831_0(((i_6441 as f64) * 3.1)) * p_6440.w_.get()) * 1.6)) + (((u_6442 * 2.0) * (self.f_hs_831_1(i_6441) - 0.5)) * 4.0));;
                y_6444 = (((p_6440.y_.get() + 2.0) + ((26.0 * u_6442) * u_6442)) + (3.0 * u_6442));;
                if ((y_6444 > 62.0) || (y_6444 > (p_6440.y_.get() + 34.0))) {
                    break 'c1;
                }
                if ((i_6441 % 3) == 0) {
                    self.f_bar_837_2(x_6443, y_6444, 3, 1, &self.g_snow_5855.get(), f64::NAN);
                }
                self.f_bar_837_2(x_6443, (y_6444 - 1.0), (if ((i_6441 % 3) == 1) { 1 } else { 2 }), (1 + (i_6441 % 2)), &(if ((i_6441 % 4) != 0) { self.g_snow_5855.get() } else { self.g_P_5843.r().d[10].get() }), (1.0 - (0.35 * u_6442)));
            }
            i_6441 = i_6441 + 1;
        }
    }

    fn f_live_923(&self, id_6575: Sym, qn_6576: f64) -> bool {
        return ((qn_6576 > 0.01) || (self.g_s_5842.r().LV_.r().get((id_6575.0 as f64)) >= (self.g_s_5842.r().d[35].get() - 1.0)));
    }

    fn f_drops_922_0(&self, id_6569: Sym, i_6570: i64, lap_6571: i64, qn_6572: f64) -> f64 {
        let mut a_6573: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6574: Arr<f64> = <Arr<f64>>::u();
        a_6573 = { let t0 = self.g_s_5842.r().DF_.r().get((id_6569.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_s_5842.r().DF_.get()); let t2 = id_6569; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6574 = a_6573.get(i_6570);
        if !e_6574.clone().some() {
            e_6574 = { let t4 = i_6570; let t5 = Arr::<f64>::of(vec![(lap_6571 as f64), ({ let t6 = (self.g_s_5842.r().d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6570 as f64) * 5.3) + 2.0)) < qn_6572) } else { t6 } } as i64 as f64)]); a_6573.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6574.get(0) != (lap_6571 as f64)) {
                e_6574.set(0, (lap_6571 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6570 as f64) * 5.3) + 2.0) + ((lap_6571 as f64) * 0.7))) < qn_6572) as i64 as f64); e_6574.set(1, t7); };
            }
        }
        if tr(e_6574.get(1)) {
            self.g_s_5842.r().LV_.r().set((id_6569.0 as f64), self.g_s_5842.r().d[35].get());;
        }
        return e_6574.get(1);
    }

    fn f_floatLeaf_919_1(&self, x_6539: f64, y_6540: f64, i_6541: i64, big_6542: i64) {
        let mut c_6543: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_2_9179: i64 = 0;
        let mut y_2_9180: i64 = 0;
        c_6543 = self.g_FK_5907.get((i_6541 % 4));
        x_2_9179 = i64f(m::round(x_6539));;
        y_2_9180 = i64f(m::round(y_6540));;
        if ((x_2_9179 < 0) || (y_2_9180 > 63)) {
            return;
        }
        if (y_2_9180 < 49) {
            self.f_q_836((x_2_9179 as f64), (y_2_9180 as f64), &c_6543.get(1), f64::NAN);
        } else {
            if ((y_2_9180 < 54) && !(big_6542 != 0)) {
                self.f_bar_837_0(x_2_9179, y_2_9180, 2, 1, &c_6543.get((i_6541 % 2)), f64::NAN);
            } else {
                self.f_bar_837_0(x_2_9179, y_2_9180, 3, 1, &c_6543.get(0), f64::NAN);
                self.f_q_836(((x_2_9179 + (if ((i_6541 % 2) != 0) { 0 } else { 2 })) as f64), ((y_2_9180 - 1) as f64), &c_6543.get(1), f64::NAN);
            }
        }
    }

    fn f_leafAt_924_0(&self, x_6577: f64, y_6578: f64, i_6579: i64, fr_6580: i64) {
        let mut S_6581: Arr<Sym> = <Arr<Sym>>::u();
        let mut j_6582: i64 = 0;
        let mut k_6583: i64 = 0;
        let mut ch_6584: Sym = Sym(0);
        let mut c_6585: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_2_9203: i64 = 0;
        let mut y_2_9204: i64 = 0;
        c_6585 = self.g_FK_5907.get((i_6579 % 4));
        x_2_9203 = i64f(m::round(x_6577));;
        y_2_9204 = i64f(m::round(y_6578));;
        if ((i_6579 % 4) == 0) {
            S_6581 = self.g_L5_5931.get((fr_6580 % 3));;
            j_6582 = 0;;
            'l1: while (j_6582 < 4) {
                k_6583 = 0;;
                'l2: while (k_6583 < 4) {
                    ch_6584 = self.st.char_at(S_6581.get(j_6582), (k_6583 as f64));;
                    if (ch_6584 != Sym(48)) {
                        self.f_q_836((((x_2_9203 + k_6583) - 2) as f64), (((y_2_9204 + j_6582) - 2) as f64), &(if (ch_6584 == Sym(100)) { c_6585.get(2) } else { (if (j_6582 == 1) { c_6585.get(0) } else { c_6585.get(1) }) }), f64::NAN);
                    }
                    k_6583 = k_6583 + 1;
                }
                j_6582 = j_6582 + 1;
            }
        } else {
            if ((fr_6580 % 3) == 0) {
                self.f_bar_837_0((x_2_9203 - 1), y_2_9204, 3, 1, &c_6585.get(0), f64::NAN);
                self.f_bar_837_0(x_2_9203, (y_2_9204 - 1), 2, 1, &c_6585.get(1), f64::NAN);
            } else {
                if ((fr_6580 % 3) == 1) {
                    self.f_bar_837_0(x_2_9203, y_2_9204, 2, 1, &c_6585.get(0), f64::NAN);
                    self.f_bar_837_0((x_2_9203 - 1), (y_2_9204 + 1), 2, 1, &c_6585.get(1), f64::NAN);
                } else {
                    self.f_bar_837_0((x_2_9203 - 1), y_2_9204, 2, 1, &c_6585.get(1), f64::NAN);
                }
            }
        }
    }

    fn f_calmLeaves_925(&self, qn_6586: f64) {
        let mut i_6587: i64 = 0;
        let mut u_6588: f64 = f64::NAN;
        let mut l_6589: i64 = 0;
        let mut x_6590: f64 = f64::NAN;
        let mut y_6591: f64 = f64::NAN;
        let mut a_6592: f64 = f64::NAN;
        let mut T_6593: f64 = f64::NAN;
        let mut yl_6594: f64 = f64::NAN;
        let mut k_6595: f64 = f64::NAN;
        let mut u1_6596: f64 = f64::NAN;
        let mut x_3_9216: f64 = f64::NAN;
        let mut y_3_9218: f64 = f64::NAN;
        i_6587 = 0;;
        'l1: while (i_6587 < 15) {
            'c1: {
                u_6588 = ((self.g_s_5842.r().d[22].get() * (0.085 + (0.014 * ((i_6587 % 5) as f64)))) + ((i_6587 as f64) * 0.618));;
                l_6589 = i64f(m::floor(u_6588));;
                if !tr(self.f_drops_922_0(Sym(153), i_6587, l_6589, qn_6586)) {
                    break 'c1;
                }
                u_6588 = (u_6588 - (l_6589 as f64));;
                yl_6594 = (49.0 + (self.f_hs_831_1(((i_6587 * 7) + l_6589)) * 9.0));;
                u1_6596 = ((yl_6594 + 3.0) / 68.0);;
                T_6593 = m::min(u_6588, u1_6596);;
                a_6592 = m::sin(((T_6593 * 17.0) + ((i_6587 * 2) as f64)));;
                x_6590 = (((16.0 + self.f_mod_833_0(((self.f_hs_831_1(((i_6587 * 5) + l_6589)) * 40.0) + ((if ((i_6587 % 2) != 0) { 58 } else { 0 }) as f64)), 98)) + (5.0 * a_6592)) + ((T_6593 * self.g_s_5842.r().d[14].get()) * 24.0));;
                y_6591 = ((T_6593 * 68.0) - 3.0);;
                if (u_6588 > u1_6596) {
                    k_6595 = ((x_6590 - self.f_along_835(&self.g_CX_5807, yl_6594)) / self.f_along_835(&self.g_HWD_5808, yl_6594));;
                    if ((k_6595 < -1.0) || (k_6595 > 1.0)) {
                        break 'c1;
                    }
                    y_3_9218 = (35.0 + ((yl_6594 - 35.0) * m::exp(((u_6588 - u1_6596) * 11.0))));;
                    if (y_3_9218 > 63.0) {
                        break 'c1;
                    }
                    x_3_9216 = (self.f_along_835(&self.g_CX_5807, y_3_9218) + (k_6595 * self.f_along_835(&self.g_HWD_5808, y_3_9218)));;
                    self.f_floatLeaf_919_1(x_3_9216, y_3_9218, i_6587, 1);
                } else {
                    self.f_leafAt_924_0(x_6590, y_6591, i_6587, (if (a_6592 > 0.4) { 0 } else { (if (a_6592 > (-0.4)) { 2 } else { 1 }) }));
                }
            }
            i_6587 = i_6587 + 1;
        }
    }

    fn f_galeLeaves_926(&self, qn_6597: f64) {
        let mut i_6598: i64 = 0;
        let mut u_6599: f64 = f64::NAN;
        let mut l_6600: i64 = 0;
        let mut x_6601: f64 = f64::NAN;
        let mut y_6602: f64 = f64::NAN;
        let mut v_6603: f64 = f64::NAN;
        let mut k_6604: f64 = f64::NAN;
        i_6598 = 0;;
        'l1: while (i_6598 < 52) {
            'c1: {
                u_6599 = (((self.g_s_5842.r().d[22].get() * 0.42) + (((i_6598 % 4) as f64) * 0.25)) + (self.f_hs_831_0(((i_6598 as f64) * 3.7)) * 0.13));;
                l_6600 = i64f(m::floor(u_6599));;
                if !tr(self.f_drops_922_0(Sym(154), i_6598, l_6600, (qn_6597 * (0.45 + (0.55 * (if (((l_6600 + i_6598) % 3) != 0) { 1.0 } else { 0.2 })))))) {
                    break 'c1;
                }
                u_6599 = (u_6599 - (l_6600 as f64));;
                v_6603 = self.f_hs_831_0((((i_6598 * 3) as f64) + ((l_6600 as f64) * 1.7)));;
                k_6604 = ((7.0 * self.f_sm_830_4(u_6599, 0.3, 0.45)) * (1.0 - self.f_sm_830_4(u_6599, 0.55, 0.7)));;
                x_6601 = (((u_6599 * 148.0) - 10.0) + (k_6604 * m::cos(((u_6599 * 26.0) + (i_6598 as f64)))));;
                y_6602 = ((((8.0 + (v_6603 * 44.0)) - (7.0 * m::sin((u_6599 * 3.141592653589793)))) + ((k_6604 * 0.8) * m::sin(((u_6599 * 26.0) + (i_6598 as f64))))) + (u_6599 * 6.0));;
                self.f_leafAt_924_0(x_6601, y_6602, i_6598, i64f(m::floor(((u_6599 * 26.0) + (i_6598 as f64)))));
            }
            i_6598 = i_6598 + 1;
        }
    }

    fn f_pourLeaves_927(&self, qn_6605: f64) {
        let mut i_6606: i64 = 0;
        let mut u_6607: f64 = f64::NAN;
        let mut l_6608: i64 = 0;
        i_6606 = 0;;
        'l1: while (i_6606 < 12) {
            'c1: {
                u_6607 = ((self.g_t_5844.get() * (0.6 + (0.05 * ((i_6606 % 4) as f64)))) + ((i_6606 as f64) * 0.618));;
                l_6608 = i64f(m::floor(u_6607));;
                if !tr(self.f_drops_922_0(Sym(155), i_6606, l_6608, qn_6605)) {
                    break 'c1;
                }
                u_6607 = (u_6607 - (l_6608 as f64));;
                self.f_leafAt_924_0(((12.0 + (self.f_hs_831_1(((i_6606 * 5) + l_6608)) * 104.0)) + (u_6607 * 3.0)), ((u_6607 * 66.0) - 2.0), ((i_6606 * 2) + 1), i_6606);
            }
            i_6606 = i_6606 + 1;
        }
    }

    fn f_gustLeaves_928(&self) {
        let mut i_6609: i64 = 0;
        let mut a_6610: f64 = f64::NAN;
        let mut x0_6611: f64 = f64::NAN;
        let mut x_6612: f64 = f64::NAN;
        let mut y_6613: f64 = f64::NAN;
        let mut n_6614: i64 = 0;
        n_6614 = i64f(m::round((22.0 * self.g_s_5842.r().d[39].get())));
        if (self.g_s_5842.r().d[36].get() > 9.0) {
            return;
        }
        i_6609 = 0;;
        'l1: while (i_6609 < n_6614) {
            'c1: {
                x0_6611 = (4.0 + (self.f_hs_831_0((((i_6609 as f64) * 3.3) + self.g_s_5842.r().d[40].get())) * 40.0));;
                a_6610 = ((self.g_s_5842.r().d[36].get() - ((x0_6611 + 6.0) / 34.0)) - (self.f_hs_831_0(((i_6609 as f64) * 1.3)) * 0.7));;
                if (a_6610 < 0.0) {
                    break 'c1;
                }
                x_6612 = ((x0_6611 + ((11.0 + (10.0 * self.f_hs_831_0(((i_6609 as f64) * 2.9)))) * a_6610)) + (3.0 * m::sin(((a_6610 * 2.4) + (i_6609 as f64)))));;
                y_6613 = ((((6.0 + (self.f_hs_831_0((((i_6609 as f64) * 5.1) + self.g_s_5842.r().d[40].get())) * 13.0)) + (2.0 * a_6610)) + ((1.5 * a_6610) * a_6610)) + (1.6 * m::sin(((a_6610 * 3.0) + ((i_6609 * 2) as f64)))));;
                if (y_6613 > ((48 + ((i_6609 * 5) % 13)) as f64)) {
                    break 'c1;
                }
                self.f_leafAt_924_0(x_6612, y_6613, i_6609, i64f(m::floor(((a_6610 * 4.0) + (i_6609 as f64)))));
            }
            i_6609 = i_6609 + 1;
        }
    }

    fn f_flying_929(&self) {
        let mut a_6615: f64 = f64::NAN;
        let mut g_6616: f64 = f64::NAN;
        let mut g_2_9232: f64 = f64::NAN;
        a_6615 = (Arr::<f64>::of(vec![0.8, 0.75, 0.55, 0.7, 0.45, 0.4, 0.1, 0.5, 0.35, 0.18, 0.4, 0.0])).getf(self.g_pg_5852.get());
        g_6616 = (if (self.g_pg_5852.get() == 2.0) { 1.0 } else { (if (self.g_pg_5852.get() == 11.0) { 0.8 } else { 0.0 }) });
        if (self.g_s_5842.r().d[2].get() < 1.5) {
            g_6616 = { let a_ = 0.0; a_6615 = a_; a_ };;
        }
        if self.f_live_923(Sym(153), a_6615) {
            self.f_calmLeaves_925(a_6615);
        }
        if self.f_live_923(Sym(154), g_6616) {
            self.f_galeLeaves_926(g_6616);
        }
        g_2_9232 = (if ((self.g_pg_5852.get() == 6.0) && (self.g_s_5842.r().d[2].get() > 5.0)) { 0.9 } else { 0.0 });;
        if self.f_live_923(Sym(155), g_2_9232) {
            self.f_pourLeaves_927(g_2_9232);
        }
        self.f_gustLeaves_928();
    }

    fn f_spray_906(&self) {
        let mut i_6449: i64 = 0;
        let mut j_6450: i64 = 0;
        let mut k_6451: i64 = 0;
        let mut z_6452: [f64; 4] = <[f64; 4]>::u();
        let mut row_6453: Sym = Sym(0);
        let mut x_6454: f64 = f64::NAN;
        let mut y_6455: f64 = f64::NAN;
        let mut K_6456: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W0_6457: f64 = f64::NAN;
        let mut c_6458: Arr<f64> = <Arr<f64>>::u();
        let mut e_6459: Sym = Sym(0);
        let mut g_6460: f64 = f64::NAN;
        W0_6457 = self.g_s_5842.r().d[14].get();
        g_6460 = self.f_gust_902(112.0);
        i_6449 = 0;;
        'l1: while (i_6449 < self.g_SPRAY_5838.len()) {
            z_6452 = self.g_SPRAY_5838.get(i_6449);;
            K_6456 = Arr::<Arr<f64>>::of(vec![self.f_mx_832_1(&self.g_FK_5907.atf(z_6452[3]).get(0), &self.g_snow_5855.get(), 0.08), self.g_FK_5907.atf(z_6452[3]).get(1), self.f_mx_832_1(&self.g_FK_5907.atf(z_6452[3]).get(2), &self.g_ik_5853.get(), 0.2)]);;
            x_6454 = (z_6452[0] + (i64f(m::round((((0.4 + (W0_6457 * 0.8)) + g_6460) + ((0.4 + (W0_6457 * 0.6)) * m::sin(((self.g_s_5842.r().d[23].get() * 1.7) + ((i_6449 * 2) as f64))))))) as f64));;
            y_6455 = (z_6452[1] + (i64f(m::round((((0.4 + (W0_6457 * 0.4)) * m::sin(((self.g_s_5842.r().d[23].get() * 1.2) + ((i_6449 as f64) * 1.3)))) + self.g_s_5842.r().d[11].get()))) as f64));;
            self.f_cutOn_840();
            j_6450 = 0;;
            'l2: while (j_6450 < 13) {
                row_6453 = self.g_LEAF_5839.get(j_6450);;
                k_6451 = 0;;
                'l3: while (k_6451 < 15) {
                    'c3: {
                        e_6459 = self.st.char_at(row_6453, ((if tr(z_6452[2]) { (14 - k_6451) } else { k_6451 }) as f64));;
                        if (e_6459 == Sym(48)) {
                            break 'c3;
                        }
                        c_6458 = (if (e_6459 == Sym(100)) { K_6456.get(2) } else { (if (e_6459 == Sym(110)) { K_6456.get(0) } else { K_6456.get(1) }) });;
                        if ((((self.g_s_5842.r().d[11].get() > 0.3) && (j_6450 < 8)) && (e_6459 != Sym(100))) && ((j_6450 as f64) < (self.g_s_5842.r().d[11].get() * (2.5 + (5.0 * self.f_noise_834((((k_6451 as f64) / 3.5) + (i_6449 as f64)), 4)))))) {
                            c_6458 = self.g_snow_5855.get();;
                        } else {
                            if ((self.g_s_5842.r().d[12].get() > 0.4) && (e_6459 == Sym(110))) {
                                c_6458 = self.g_P_5843.r().d[10].get();;
                            }
                        }
                        self.f_q_836((x_6454 + (k_6451 as f64)), (y_6455 + (j_6450 as f64)), &c_6458, f64::NAN);
                    }
                    k_6451 = k_6451 + 1;
                }
                j_6450 = j_6450 + 1;
            }
            self.f_done_874((0.45 * (1.0 - (0.6 * m::max(self.g_s_5842.r().d[11].get(), self.g_s_5842.r().d[12].get())))), x_6454);
            i_6449 = i_6449 + 1;
        }
    }

    fn f_shade_938(&self, a_6684: f64) {
        let l_g_SV_5955 = self.g_SV_5955.sl();
        let l_g_REG_5809 = self.g_REG_5809.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6685: i64 = 0;
        let mut y_6686: i64 = 0;
        let mut v_6687: f64 = f64::NAN;
        let mut n_6688: i64 = 0;
        let mut k_6689: i64 = 0;
        k_6689 = 0;;
        'l1: while (k_6689 < 1700) {
            { let t0 = k_6689; let t1 = (self.f_sm_830_4(m::sin((((((k_6689 as f64) / 10.0) - self.g_s_5842.r().d[21].get()) * 6.283185307179586) / 104.0)), (-0.05), 0.2) * a_6684); l_g_SV_5955.set(t0, t1); };
            k_6689 = k_6689 + 1;
        }
        y_6686 = 0;;
        'l2: while (y_6686 < 64) {
            x_6685 = 0;;
            'l3: while (x_6685 < 128) {
                'c3: {
                    n_6688 = ((y_6686 * 128) + x_6685);;
                    if ((y_6686 < 24) && !(l_g_REG_5809.geti(n_6688) != 0)) {
                        break 'c3;
                    }
                    v_6687 = l_g_SV_5955.get(((10 * x_6685) + (7 * 0.max((y_6686 - 24)))));;
                    if (v_6687 < 0.01) {
                        break 'c3;
                    }
                    n_6688 = (n_6688 * 3);;
                    { let t2 = n_6688; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * (1.0 - (v_6687 * 1.05))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (n_6688 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_6687 * 0.9))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (n_6688 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (1.0 - (v_6687 * 0.62))); l_g_fb_5.set(t8, t10);  };
                }
                x_6685 = x_6685 + 1;
            }
            y_6686 = y_6686 + 1;
        }
    }

    fn f_glo_842_2(&self, cx_6035: f64, cy_6036: f64, r_6037: f64, c_6038: [f64; 3], a_6039: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6040: Ta<f32> = <Ta<f32>>::u();
        let mut n_6041: f64 = f64::NAN;
        let mut x_6042: f64 = f64::NAN;
        let mut y_6043: f64 = f64::NAN;
        let mut d_6044: f64 = f64::NAN;
        let mut i_6045: f64 = f64::NAN;
        let mut cx_2_8956: i64 = 0;
        let mut cy_2_8957: i64 = 0;
        let mut y_3_8959: f64 = f64::NAN;
        let mut x_3_8961: f64 = f64::NAN;
        let mut d_3_8963: f64 = f64::NAN;
        cx_2_8956 = i64f(m::round(cx_6035));;
        cy_2_8957 = i64f(m::round(cy_6036));;
        g_6040 = self.g_GM_5790.get(r_6037);
        n_6041 = ((2.0 * r_6037) + 1.0);
        if (a_6039 <= 0.01) {
            return;
        }
        if !g_6040.clone().some() {
            g_6040 = { let t0 = r_6037; let t1 = Ta::<f32>::new((n_6041 * n_6041)); self.g_GM_5790.set(t0, t1.clone()); t1 };;
            y_6043 = (-r_6037);;
            'l1: while (y_6043 <= r_6037) {
                x_6042 = (-r_6037);;
                'l2: while (x_6042 <= r_6037) {
                    d_6044 = m::max(0.0, (1.0 - (m::sqrt(((x_6042 * x_6042) + (y_6043 * y_6043))) / r_6037)));;
                    g_6040.setf(((((y_6043 + r_6037) * n_6041) + x_6042) + r_6037), ((d_6044 * d_6044) * (1.6 - (0.6 * d_6044))));;
                    x_6042 = x_6042 + 1.0;
                }
                y_6043 = y_6043 + 1.0;
            }
        }
        y_3_8959 = m::max(0.0, ((cy_2_8957 as f64) - r_6037));;
        'l3: while (y_3_8959 <= m::min(((64 - 1) as f64), ((cy_2_8957 as f64) + r_6037))) {
            x_3_8961 = m::max(0.0, ((cx_2_8956 as f64) - r_6037));;
            'l4: while (x_3_8961 <= m::min(((128 - 1) as f64), ((cx_2_8956 as f64) + r_6037))) {
                'c4: {
                    d_3_8963 = (g_6040.getf(((((((y_3_8959 - (cy_2_8957 as f64)) + r_6037) * n_6041) + x_3_8961) - (cx_2_8956 as f64)) + r_6037)) * a_6039);;
                    if !tr(d_3_8963) {
                        break 'c4;
                    }
                    i_6045 = (((y_3_8959 * 128.0) + x_3_8961) * 3.0);;
                    { let t2 = i_6045; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_6038[0] * d_3_8963) * (1.0 - ((l_g_fb_5.getif(i_6045) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_6045 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_6038[1] * d_3_8963) * (1.0 - ((l_g_fb_5.getif((i_6045 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_6045 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_6038[2] * d_3_8963) * (1.0 - ((l_g_fb_5.getif((i_6045 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8961 = x_3_8961 + 1.0;
            }
            y_3_8959 = y_3_8959 + 1.0;
        }
    }

    fn f_fRain_930(&self, p_6617: &Arr<f64>, d_6618: &Arr<f64>) {
        let l_g_REG_5809 = self.g_REG_5809.sl();
        let mut i_6619: i64 = 0;
        let mut j_6620: i64 = 0;
        let mut u_6621: f64 = f64::NAN;
        let mut l_6622: i64 = 0;
        let mut x_6623: i64 = 0;
        let mut y_6624: i64 = 0;
        let mut v_6625: i64 = 0;
        let mut i_2_9233: i64 = 0;
        let mut u_3_9236: f64 = f64::NAN;
        let mut l_3_9238: i64 = 0;
        let mut l_4_9239: f64 = f64::NAN;
        let mut y_3_9241: f64 = f64::NAN;
        let mut x_3_9243: f64 = f64::NAN;
        i_6619 = 0;;
        'l1: while (i_6619 < 64) {
            'c1: {
                v_6625 = (if ((i_6619 % 2) != 0) { 70 } else { 58 });;
                u_6621 = (((self.g_t_5844.get() * (v_6625 as f64)) / 86.0) + (((i_6619 as f64) * 0.618034) % 1.0));;
                l_6622 = i64f(m::floor(u_6621));;
                if !tr(self.f_drops_922_0(Sym(133), i_6619, l_6622, self.g_r_5847.r().get(5))) {
                    break 'c1;
                }
                y_6624 = (i64f(m::floor(((u_6621 - (l_6622 as f64)) * 86.0))) - 14);;
                x_6623 = i64f(m::floor(((self.f_hs_831_0((((i_6619 as f64) * 1.9) + ((l_6622 as f64) * 3.7))) * 150.0) - (((y_6624 + 14) as f64) * 0.22))));;
                if (y_6624 > (60 - ((i_6619 * 7) % 14))) {
                    break 'c1;
                }
                j_6620 = 0;;
                'l2: while (j_6620 < 8) {
                    self.f_q_836(((x_6623 - i64f(m::floor(((j_6620 as f64) * 0.22)))) as f64), ((y_6624 + j_6620) as f64), &(if ((i_6619 % 2) != 0) { p_6617.clone() } else { d_6618.clone() }), (if ((i_6619 % 2) != 0) { 0.6 } else { 0.4 }));
                    j_6620 = j_6620 + 1;
                }
            }
            i_6619 = i_6619 + 1;
        }
        if (self.g_r_5847.r().get(5) > 0.4) {
            i_2_9233 = 0;;
            'l3: while (i_2_9233 < 18) {
                u_3_9236 = ((self.g_t_5844.get() * 1.1) + ((i_2_9233 as f64) * 0.37));;
                l_3_9238 = i64f(m::floor(u_3_9236));;
                u_3_9236 = (u_3_9236 - (l_3_9238 as f64));;
                x_3_9243 = (14.0 + (self.f_hs_831_0((((i_2_9233 * 3) as f64) + ((l_3_9238 as f64) * 1.3))) * 94.0));;
                y_3_9241 = (49.0 + (self.f_hs_831_1(((i_2_9233 * 5) + l_3_9238)) * 13.0));;
                if ((u_3_9236 < 0.5) && (l_g_REG_5809.geti(((i64f(m::floor(y_3_9241)) * 128) + i64f(m::floor(x_3_9243)))) == 0)) {
                    l_4_9239 = (1.0 + (u_3_9236 * 5.0));;
                    self.f_bar_837_2((x_3_9243 - l_4_9239), y_3_9241, 2, 1, &p_6617, 0.7);
                    self.f_bar_837_2((x_3_9243 + l_4_9239), y_3_9241, 2, 1, &p_6617, 0.7);
                }
                i_2_9233 = i_2_9233 + 1;
            }
        }
    }

    fn f_fPour_931(&self, p_6626: &Arr<f64>, d_6627: &Arr<f64>) {
        let mut i_6628: i64 = 0;
        let mut j_6629: i64 = 0;
        let mut u_6630: f64 = f64::NAN;
        let mut l_6631: i64 = 0;
        let mut x_6632: i64 = 0;
        let mut y_6633: i64 = 0;
        let mut v_6634: i64 = 0;
        let mut j_2_9250: i64 = 0;
        i_6628 = 0;;
        'l1: while (i_6628 < 100) {
            'c1: {
                v_6634 = (if ((i_6628 % 3) != 0) { 104 } else { 84 });;
                u_6630 = (((self.g_t_5844.get() * (v_6634 as f64)) / 90.0) + (((i_6628 as f64) * 0.618034) % 1.0));;
                l_6631 = i64f(m::floor(u_6630));;
                if !tr(self.f_drops_922_0(Sym(156), i_6628, l_6631, self.g_r_5847.r().get(6))) {
                    break 'c1;
                }
                y_6633 = (i64f(m::floor(((u_6630 - (l_6631 as f64)) * 90.0))) - 14);;
                x_6632 = i64f(m::floor((self.f_hs_831_0((((i_6628 as f64) * 1.9) + ((l_6631 as f64) * 3.7))) * 128.0)));;
                j_6629 = 0;;
                'l2: while (j_6629 < (if ((i_6628 % 3) != 0) { 13 } else { 8 })) {
                    if ((y_6633 + j_6629) < (62 - ((i_6628 * 5) % 14))) {
                        self.f_q_836((x_6632 as f64), ((y_6633 + j_6629) as f64), &(if ((i_6628 % 3) != 0) { p_6626.clone() } else { d_6627.clone() }), (if ((i_6628 % 3) != 0) { 0.5 } else { 0.3 }));
                    }
                    j_6629 = j_6629 + 1;
                }
                if ((((y_6633 > 20) && (y_6633 < 34)) && (x_6632 > 40)) && (x_6632 < 91)) {
                    j_2_9250 = self.f_floorY_908_0(x_6632);;
                    self.f_q_836(((x_6632 - 1) as f64), ((j_2_9250 - 1) as f64), &p_6626, 0.9);
                    self.f_q_836(((x_6632 + 1) as f64), ((j_2_9250 - 1) as f64), &p_6626, 0.9);
                }
            }
            i_6628 = i_6628 + 1;
        }
    }

    fn f_fGale_932(&self, p_6635: &Arr<f64>, d_6636: &Arr<f64>) {
        let mut i_6637: i64 = 0;
        let mut j_6638: i64 = 0;
        let mut u_6639: f64 = f64::NAN;
        let mut l_6640: i64 = 0;
        let mut x_6641: i64 = 0;
        let mut y_6642: i64 = 0;
        let mut v_6643: i64 = 0;
        i_6637 = 0;;
        'l1: while (i_6637 < 66) {
            'c1: {
                v_6643 = (if ((i_6637 % 3) != 0) { 92 } else { 76 });;
                u_6639 = (((self.g_t_5844.get() * (v_6643 as f64)) / 88.0) + (((i_6637 as f64) * 0.618034) % 1.0));;
                l_6640 = i64f(m::floor(u_6639));;
                if !tr(self.f_drops_922_0(Sym(157), i_6637, l_6640, self.g_r_5847.r().get(11))) {
                    break 'c1;
                }
                y_6642 = (i64f(m::floor(((u_6639 - (l_6640 as f64)) * 88.0))) - 14);;
                x_6641 = i64f(m::floor((((self.f_hs_831_0((((i_6637 as f64) * 1.9) + ((l_6640 as f64) * 3.7))) * 220.0) - 96.0) + (((y_6642 + 14) as f64) * 1.2))));;
                if (y_6642 > (62 - ((i_6637 * 7) % 14))) {
                    break 'c1;
                }
                j_6638 = 0;;
                'l2: while (j_6638 < 8) {
                    self.f_q_836(((x_6641 + i64f(m::floor(((j_6638 as f64) * 1.2)))) as f64), ((y_6642 + j_6638) as f64), &(if ((i_6637 % 3) != 0) { p_6635.clone() } else { d_6636.clone() }), (if ((i_6637 % 3) != 0) { 0.5 } else { 0.35 }));
                    j_6638 = j_6638 + 1;
                }
            }
            i_6637 = i_6637 + 1;
        }
    }

    fn f_floorY_908_1(&self, x_6465: f64) -> i64 {
        return i64f(m::round((29.0 + self.f_sag_907(x_6465))));
    }

    fn f_fHail_933(&self, p_6644: &Arr<f64>) {
        let mut i_6645: i64 = 0;
        let mut u_6646: f64 = f64::NAN;
        let mut l_6647: i64 = 0;
        let mut x_6648: f64 = f64::NAN;
        let mut y_6649: f64 = f64::NAN;
        let mut v_6650: f64 = f64::NAN;
        let mut a_6651: f64 = f64::NAN;
        let mut j_6652: f64 = f64::NAN;
        let mut z_6653: bool = false;
        let mut u_2_9258: f64 = f64::NAN;
        i_6645 = 0;;
        'l1: while (i_6645 < 56) {
            'c1: {
                u_6646 = ((self.g_t_5844.get() * (0.95 + (((i_6645 % 5) as f64) * 0.06))) + (((i_6645 as f64) * 0.618034) % 1.0));;
                l_6647 = i64f(m::floor(u_6646));;
                if !tr(self.f_drops_922_0(Sym(158), i_6645, l_6647, self.g_r_5847.r().get(7))) {
                    break 'c1;
                }
                u_6646 = (u_6646 - (l_6647 as f64));;
                x_6648 = ((self.f_hs_831_0((((i_6645 as f64) * 1.9) + ((l_6647 as f64) * 3.7))) * 132.0) - 4.0);;
                z_6653 = ((i_6645 % 4) == 3);;
                y_6649 = (if z_6653 { (47.0 + (self.f_hs_831_0((((i_6645 as f64) * 2.3) + (l_6647 as f64))) * 14.0)) } else { (if ((x_6648 > 40.0) && (x_6648 < 91.0)) { (self.f_floorY_908_1(x_6648) as f64) } else { (if (x_6648 > 95.0) { (5.0 + (self.f_hs_831_0((((i_6645 as f64) * 2.3) + (l_6647 as f64))) * 6.0)) } else { ((if (x_6648 < 40.0) { (if ((i_6645 % 2) != 0) { 29 } else { 50 }) } else { 46 }) as f64) }) }) });;
                v_6650 = 0.62;;
                if (u_6646 < v_6650) {
                    a_6651 = (-4.0 + (((y_6649 + 3.0) * u_6646) / v_6650));;
                    j_6652 = (x_6648 + ((5.0 * u_6646) / v_6650));;
                } else {
                    u_2_9258 = ((u_6646 - v_6650) / (1.0 - v_6650));;
                    if (z_6653 && (x_6648 > 40.0)) {
                        self.f_bar_837_2(((x_6648 + 4.0) - (u_2_9258 * 2.0)), (y_6649 - (3.0 * m::sin((u_2_9258 * 3.141592653589793)))), 1, 2, &p_6644, f64::NAN);
                        self.f_bar_837_2(((x_6648 + 7.0) + (u_2_9258 * 2.0)), (y_6649 - (3.0 * m::sin((u_2_9258 * 3.141592653589793)))), 1, 2, &p_6644, f64::NAN);
                        break 'c1;
                    }
                    a_6651 = ((y_6649 - 1.0) - (((((7 * 4) as f64) * u_2_9258) * (1.0 - u_2_9258)) * (0.6 + (0.6 * self.f_hs_831_1(i_6645)))));;
                    j_6652 = ((x_6648 + 5.0) + (((self.f_hs_831_1(((i_6645 * 3) + l_6647)) - 0.4) * 9.0) * u_2_9258));;
                }
                self.f_bar_837_2(j_6652, a_6651, 2, 2, &p_6644, f64::NAN);
            }
            i_6645 = i_6645 + 1;
        }
    }

    fn f_fSleet_934(&self, p_6654: &Arr<f64>) {
        let mut i_6655: i64 = 0;
        let mut j_6656: i64 = 0;
        let mut u_6657: f64 = f64::NAN;
        let mut l_6658: i64 = 0;
        let mut x_6659: i64 = 0;
        let mut y_6660: i64 = 0;
        let mut v_6661: i64 = 0;
        i_6655 = 0;;
        'l1: while (i_6655 < 70) {
            'c1: {
                v_6661 = (if ((i_6655 % 2) != 0) { 40 } else { 54 });;
                u_6657 = (((self.g_t_5844.get() * (v_6661 as f64)) / 84.0) + (((i_6655 as f64) * 0.618034) % 1.0));;
                l_6658 = i64f(m::floor(u_6657));;
                if !tr(self.f_drops_922_0(Sym(159), i_6655, l_6658, self.g_r_5847.r().get(8))) {
                    break 'c1;
                }
                y_6660 = (i64f(m::floor(((u_6657 - (l_6658 as f64)) * 84.0))) - 10);;
                x_6659 = i64f(m::floor((((self.f_hs_831_0((((i_6655 as f64) * 1.9) + ((l_6658 as f64) * 3.7))) * 160.0) - 32.0) + (((y_6660 + 10) as f64) * 0.4))));;
                if (y_6660 > (61 - ((i_6655 * 7) % 14))) {
                    break 'c1;
                }
                if ((i_6655 % 2) != 0) {
                    self.f_q_836((x_6659 as f64), (y_6660 as f64), &p_6654, 0.9);
                    self.f_q_836(((x_6659 + 1) as f64), (y_6660 as f64), &p_6654, 0.9);
                    self.f_q_836(((x_6659 + 1) as f64), ((y_6660 + 1) as f64), &p_6654, 0.7);
                } else {
                    j_6656 = 0;;
                    'l2: while (j_6656 < 4) {
                        self.f_q_836(((x_6659 + i64f(m::floor(((j_6656 as f64) * 0.5)))) as f64), ((y_6660 + j_6656) as f64), &p_6654, 0.55);
                        j_6656 = j_6656 + 1;
                    }
                }
            }
            i_6655 = i_6655 + 1;
        }
    }

    fn f_fSnow_935(&self, p_6662: &Arr<f64>) {
        let mut i_6663: i64 = 0;
        let mut u_6664: f64 = f64::NAN;
        let mut l_6665: i64 = 0;
        let mut x_6666: f64 = f64::NAN;
        let mut y_6667: f64 = f64::NAN;
        let mut v_6668: i64 = 0;
        i_6663 = 0;;
        'l1: while (i_6663 < 74) {
            'c1: {
                v_6668 = (7 + (i_6663 % 6));;
                u_6664 = (((self.g_t_5844.get() * (v_6668 as f64)) / 74.0) + (((i_6663 as f64) * 0.7549) % 1.0));;
                l_6665 = i64f(m::floor(u_6664));;
                if !tr(self.f_drops_922_0(Sym(135), i_6663, l_6665, self.g_r_5847.r().get(9))) {
                    break 'c1;
                }
                y_6667 = (((u_6664 - (l_6665 as f64)) * 74.0) - 4.0);;
                x_6666 = ((((self.f_hs_831_0((((i_6663 as f64) * 1.9) + ((l_6665 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((self.g_t_5844.get() * 0.7) + (i_6663 as f64))) * 2.4)) + (y_6667 * 0.06));;
                if (y_6667 > ((62 - ((i_6663 * 7) % 14)) as f64)) {
                    break 'c1;
                }
                if ((i_6663 % 5) < 2) {
                    self.f_bar_837_2(x_6666, y_6667, 2, 2, &p_6662, f64::NAN);
                } else {
                    self.f_q_836(x_6666, y_6667, &p_6662, 0.95);
                }
            }
            i_6663 = i_6663 + 1;
        }
    }

    fn f_fall_936(&self) {
        let mut p_6669: Arr<f64> = <Arr<f64>>::u();
        let mut d_6670: Arr<f64> = <Arr<f64>>::u();
        p_6669 = self.f_mx_832_6(&self.g_snow_5855.get(), self.g_WHITE_5864, (0.4 * self.g_wd_5848.get()));
        d_6670 = self.f_mx_832_1(&self.g_ik_5853.get(), &self.g_P_5843.r().d[3].get(), 0.4);
        if self.f_live_923(Sym(133), self.g_r_5847.r().get(5)) {
            self.f_fRain_930(&p_6669, &d_6670);
        }
        if self.f_live_923(Sym(156), self.g_r_5847.r().get(6)) {
            self.f_fPour_931(&p_6669, &d_6670);
        }
        if self.f_live_923(Sym(157), self.g_r_5847.r().get(11)) {
            self.f_fGale_932(&p_6669, &d_6670);
        }
        if self.f_live_923(Sym(158), self.g_r_5847.r().get(7)) {
            self.f_fHail_933(&p_6669);
        }
        if self.f_live_923(Sym(159), self.g_r_5847.r().get(8)) {
            self.f_fSleet_934(&p_6669);
        }
        if self.f_live_923(Sym(135), self.g_r_5847.r().get(9)) {
            self.f_fSnow_935(&p_6669);
        }
    }

    fn f_anon_945(&self, c_6717: &R<S9>, o_6718: &R<S0>) {
        let mut k_6719: R<S12> = <R<S12>>::u();
        let mut i_6720: i64 = 0;
        let mut a_6721: f64 = f64::NAN;
        let mut h_6722: Ta<f64> = <Ta<f64>>::u();
        let mut lampOn_6723: i64 = 0;
        let mut i_2_9303: f64 = f64::NAN;
        let mut i_3_9304: i64 = 0;
        k_6719 = self.f_wk_88(&c_6717, &o_6718);
        self.g_pg_5852.set(({ let t0: f64 = 0.0; let t1: f64 = 1.0; let t2: f64 = 2.0; let t3: f64 = 3.0; let t4: f64 = 4.0; let t5: f64 = 5.0; let t6: f64 = 6.0; let t7: f64 = 7.0; let t8: f64 = 8.0; let t9: f64 = 9.0; let t10: f64 = 10.0; let t11: f64 = 11.0; R::new(S16 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11)], x: Default::default() }) }).dg(o_6718.page_.get()));;
        self.g_s_5842.set(c_6717.st_.r().mgv_.get());;
        self.g_dt_5845.set(k_6719.dt_.get());;
        if (self.g_pg_5852.get().is_nan()) {
            self.g_pg_5852.set(((if (o_6718.wx_.get() == Sym(134)) { 11 } else { (if (o_6718.wx_.get() == Sym(133)) { 5 } else { (if (o_6718.wx_.get() == Sym(135)) { 9 } else { (if (o_6718.wind_.get() >= ((if (self.g_s_5842.get().some() && (self.g_s_5842.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6718.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5851.set(((if (o_6718.tod_.get() == Sym(132)) { 2 } else { (if (o_6718.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        lampOn_6723 = (if (tr(self.g_T3_5851.get()) || (((self.g_pg_5852.get() > 2.0) && (self.g_pg_5852.get() != 7.0)) && (self.g_pg_5852.get() != 10.0))) { 1 } else { 0 });;
        if !self.g_s_5842.get().some() {
            self.f_setup_940(&c_6717, lampOn_6723);
        }
        { let t12 = self.g_s_5842.get(); let t13 = t12.d[4].get(); let t14 = (t13 + self.g_dt_5845.get()); t12.d[4].set(t14);  };
        { let t15 = self.g_s_5842.get(); let t16 = t15.d[35].get(); let n_ = t16 + 1.0; t15.d[35].set(n_);  };
        self.g_t_5844.set(self.g_s_5842.r().d[4].get());;
        self.g_w_5846.set(self.f_share_870(&self.g_s_5842.r().v_.get()));;
        self.f_clocks_941(lampOn_6723);
        self.g_w_5846.set(self.f_share_870(&self.g_s_5842.r().v_.get()));;
        self.g_r_5847.set(self.g_s_5842.r().r_.get());;
        i_6720 = 0;;
        'l1: while (i_6720 < 3) {
            { let t17 = (self.g_s_5842.r().hv_.get()); let t18 = i_6720; let t19 = self.f_clamp_828_0((self.g_s_5842.r().hv_.r().get(i_6720) + ((if ((i_6720 as f64) == self.g_T3_5851.get()) { self.g_dt_5845.get() } else { (-self.g_dt_5845.get()) }) / 10.0)), 0, 1); t17.set(t18, t19); };
            i_6720 = i_6720 + 1;
        }
        h_6722 = self.f_share_870(&self.g_s_5842.r().hv_.get());;
        self.g_wd_5848.set(h_6722.get(0));;
        self.g_wu_5849.set(h_6722.get(1));;
        self.g_wn_5850.set(h_6722.get(2));;
        self.f_palette_942(&h_6722);
        self.g_ik_5853.set(self.g_P_5843.r().d[0].get());;
        self.g_low_5854.set(self.g_P_5843.r().d[1].get());;
        self.g_snow_5855.set(self.g_P_5843.r().d[2].get());;
        self.g_GL_5856.set(Arr::<R<S23>>::of(vec![]));;
        self.g_sunV_5861.set((self.g_wu_5849.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.85, 1.0, 0.12, 0.35, 0.0, 0.0, 1.0, 0.0, 0.7, 0.55, 0.08]))));;
        self.g_moonV_5862.set((self.g_wn_5850.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.9, 0.95, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_dark_5863.set(((self.g_wu_5849.get() * 0.2) + (self.g_wn_5850.get() * 0.24)));;
        self.g_bg_5857.set(self.f_rows_843(&Arr::<R<S24>>::of(vec![R::new(S24 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5843.r().d[3].get()) }), R::new(S24 { _0_: Cell::new(11.0), _1_: JC::new(self.g_P_5843.r().d[4].get()) }), R::new(S24 { _0_: Cell::new(20.0), _1_: JC::new(self.g_P_5843.r().d[5].get()) }), R::new(S24 { _0_: Cell::new(29.0), _1_: JC::new(self.g_P_5843.r().d[6].get()) })])));;
        i_2_9303 = ((((((self.g_s_5842.r().d[33].get() * 61.0) + (i64f(m::round((self.g_s_5842.r().d[11].get() * 60.0))) as f64)) * 61.0) + (i64f(m::round((self.g_s_5842.r().d[12].get() * 60.0))) as f64)) * 9.0) + (i64f(m::round((self.g_s_5842.r().d[31].get() * 8.0))) as f64));;
        if (self.g_s_5842.r().plk_.r().get(0) == -1.0) {
            self.f_plate_893(4);
            self.g_s_5842.r().plk_.set(Arr::<f64>::of(vec![i_2_9303, i_2_9303, i_2_9303, i_2_9303]));;
        } else {
            if !same(self.g_s_5842.r().plk_.r().get((i32f(self.g_s_5842.r().d[35].get()) & i32i(3))), i_2_9303) {
                self.g_s_5842.r().plk_.r().set((i32f(self.g_s_5842.r().d[35].get()) & i32i(3)), i_2_9303);;
                self.f_plate_893((i32f(self.g_s_5842.r().d[35].get()) & i32i(3)));
            }
        }
        self.f_inks_900();
        self.f_skyFill_875();
        self.f_heavens_887();
        self.f_land_896();
        self.f_falls_898();
        self.f_river_897();
        self.f_rocks_899();
        self.f_spouts_914();
        self.f_rideLeaves_920();
        self.f_drift_921();
        self.f_mist_937(0);
        self.f_trunk_905();
        self.f_crowns_903(1);
        self.f_hut_911();
        self.f_roof_913();
        self.f_stoneLamp_912();
        self.f_bridge_909();
        self.f_crowns_903(0);
        self.f_branch_916();
        self.f_fisher_918();
        self.f_slides_904();
        self.f_flying_929();
        self.f_spray_906();
        self.f_mist_937(1);
        a_6721 = (self.g_w_5846.r().get(1) * (((0.25 * self.g_wd_5848.get()) + (0.2 * self.g_wn_5850.get())) + (0.18 * self.g_wu_5849.get())));;
        if (a_6721 > 0.02) {
            self.f_shade_938(a_6721);
        }
        i_3_9304 = 0;;
        'l2: while (i_3_9304 < self.g_GL_5856.r().len()) {
            self.f_glo_842_2(self.g_GL_5856.r().at(i_3_9304)._0_.get(), self.g_GL_5856.r().at(i_3_9304)._1_.get(), self.g_GL_5856.r().at(i_3_9304)._2_.get(), self.g_GL_5856.r().at(i_3_9304)._3_.get(), self.g_GL_5856.r().at(i_3_9304)._4_.get());
            i_3_9304 = i_3_9304 + 1;
        }
        self.f_fall_936();
    }

    fn f___frame_948(&self, op_6725: f64, t_6726: f64, dt_6727: f64, tod_6728: Sym, wx_6729: Sym, wind_6730: f64, page_6731: Sym, haze_6732: f64, lights_6733: bool, k_6734: f64, tt_6735: f64, p_6736: f64) {
        let mut o_6737: R<S0> = <R<S0>>::u();
        let mut a_6738: R<S1> = <R<S1>>::u();
        let mut q_6739: R<S2> = <R<S2>>::u();
        let mut q_2_9305: R<S2> = <R<S2>>::u();
        let mut q_4_9307: R<S2> = <R<S2>>::u();
        let mut a_2_9308: R<S1> = <R<S1>>::u();
        let mut a_3_9309: R<S1> = <R<S1>>::u();
        let mut a_4_9310: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_947();
        }
        if (op_6725 == 9.0) {
            self.f_anon_611();
            self.g___c_312.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), mgv_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6737 = R::new(S0 { tod_: Cell::new(tod_6728), wx_: Cell::new(wx_6729), wind_: Cell::new(wind_6730), haze_: Cell::new(haze_6732), lights_: Cell::new(lights_6733), future_: Cell::new(wx_6729), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6731) });
        self.g___c_312.t_.set(t_6726);;
        self.g___c_312.dt_.set(dt_6727);;
        if (op_6725 == 1.0) {
            q_6739 = self.f_evCtx_154(&o_6737, &self.g___c_312);;
            a_6738 = R::new(S1 { d_: JC::new(self.g___evd_316.getf(k_6734)), t0_: Cell::new(t_6726), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6735), skip_: Cell::new(false) });;
            self.g___c_312.st_.r().ev_.r().act_.set(a_6738.clone());;
            if (a_6738.d_.r().start_.get()).some() {
                self.call3((a_6738.d_.r().start_.get()), &a_6738.clone(), &q_6739.clone(), &self.g___c_312.clone());
            }
            self.g___skip_314.set(a_6738.skip_.get());;
            self.g___dur_315.set(a_6738.dur_.get());;
            if a_6738.skip_.get() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6725 == 2.0) {
            a_2_9308 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_2_9308.clone().some() {
                a_2_9308.tt_.set(tt_6735);;
                a_2_9308.p_.set(p_6736);;
                if (a_2_9308.d_.r().draw_.get()).some() {
                    q_2_9305 = self.f_evCtx_154(&o_6737, &self.g___c_312);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call4((a_2_9308.d_.r().draw_.get()), &a_2_9308.clone(), &q_2_9305.clone(), &self.g___c_312.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6725 == 3.0) {
            a_3_9309 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_3_9309.clone().some() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9309.d_.r().end_.get()).some() {
                    q_4_9307 = self.f_evCtx_154(&o_6737, &self.g___c_312);;
                    self.call5((a_3_9309.d_.r().end_.get()), &a_3_9309.clone(), &q_4_9307.clone(), &self.g___c_312.clone());
                }
            }
            return;
        }
        a_4_9310 = self.g___c_312.st_.r().ev_.r().act_.get();;
        if a_4_9310.clone().some() {
            a_4_9310.tt_.set(tt_6735);;
            a_4_9310.p_.set(p_6736);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_945(&self.g___c_312, &o_6737);
        self.f_noClip_19();
    }

    fn f_cyc_735(&self, y_5132: f64) -> f64 {
        return (m::log((2.3 + ((y_5132 - 41.0) * 0.3))) / 0.3);
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let l_g_PH_4947 = self.g_PH_4947.sl();
        let l_g_AM_4948 = self.g_AM_4948.sl();
        self.g_y_5142.set(41);;
        'l1: while (self.g_y_5142.get() < 64) {
            self.g_x_5141.set(0);;
            'l2: while (self.g_x_5141.get() < 128) {
                self.g_i_5143.set(((self.g_y_5142.get() * 128) + self.g_x_5141.get()));;
                { let t0 = self.g_i_5143.get(); let t1 = ((self.f_cyc_735(((self.g_y_5142.get() as f64) + 0.5)) + l_g_BEND_4950.get(self.g_x_5141.get())) + 40.0); l_g_PH_4947.set(t0, t1); };
                self.g_v_5145.set((0.5 + ((0.5 * m::sin((((self.g_x_5141.get() as f64) * (0.5 - (((self.g_y_5142.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5142.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5141.get() as f64) * 0.11) + ((self.g_y_5142.get() as f64) * 1.3))))));;
                l_g_AM_4948.set(self.g_i_5143.get(), (0.35 + (0.75 * self.g_v_5145.get())));;
                self.g_x_5141.set(self.g_x_5141.get() + 1);
            }
            self.g_y_5142.set(self.g_y_5142.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_722(&self, n_5075: f64) -> f64 {
        let mut n_2_8492: f64 = f64::NAN;
        n_2_8492 = (m::sin(((n_5075 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8492 - (i64f(m::floor(n_2_8492)) as f64));
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4951 = self.g_NZ_4951.sl();
        self.g_i_5143.set(0);;
        'l1: while (self.g_i_5143.get() < 8192) {
            { let t0 = self.g_i_5143.get(); let t1 = self.f_hs_722(((self.g_i_5143.get() as f64) * 1.37)); l_g_NZ_4951.set(t0, t1); };
            self.g_i_5143.set(self.g_i_5143.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_H4_852(&self, a_6098: i64, b_6099: i64) -> f64 {
        return self.f_hs_831_1(((i32i(a_6098) & i32i(31)) + (b_6099 * 57)));
    }

    fn f_anon_851(&self) {
        let l_g_BN_5832 = self.g_BN_5832.sl();
        let mut c0_6093: i64 = 0;
        let mut e0_6094: f64 = f64::NAN;
        let mut r0_6095: i64 = 0;
        let mut g0_6096: f64 = f64::NAN;
        let mut e0_2_8967: f64 = f64::NAN;
        let mut g0_2_8970: f64 = f64::NAN;
        self.g_y_6063.set(0);;
        'l1: while (self.g_y_6063.get() < 96) {
            self.g_x_6062.set(0);;
            'l2: while (self.g_x_6062.get() < 256) {
                c0_6093 = (i32i(self.g_x_6062.get()) >> (3 & 31));
                e0_6094 = (((i32i(self.g_x_6062.get()) & i32i(7)) as f64) / 8.0);
                r0_6095 = i64f(m::floor(((self.g_y_6063.get() as f64) / 8.0)));
                g0_6096 = (((i32i(self.g_y_6063.get()) & i32i(7)) as f64) / 8.0);
                e0_2_8967 = ((e0_6094 * e0_6094) * (3.0 - (2.0 * e0_6094)));;
                g0_2_8970 = ((g0_6096 * g0_6096) * (3.0 - (2.0 * g0_6096)));;
                { let t0 = ((self.g_y_6063.get() * 256) + self.g_x_6062.get()); let t1 = self.f_lerp_829_0(self.f_lerp_829_0(self.f_H4_852(c0_6093, r0_6095), self.f_H4_852((c0_6093 + 1), r0_6095), e0_2_8967), self.f_lerp_829_0(self.f_H4_852(c0_6093, (r0_6095 + 1)), self.f_H4_852((c0_6093 + 1), (r0_6095 + 1)), e0_2_8967), g0_2_8970); l_g_BN_5832.set(t0, t1); };
                self.g_x_6062.set(self.g_x_6062.get() + 1);
            }
            self.g_y_6063.set(self.g_y_6063.get() + 1);
        }
    }

    fn call2(&self, f_: u16) {
        match f_ {
            851 => { self.f_anon_851(); },
            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_372: i64, y_373: i64, c_374: [f64; 3], a_375: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_376: i64 = 0;
        let mut x_2_6771: i64 = 0;
        let mut y_2_6772: i64 = 0;
        let mut c_2_6773: [f64; 3] = <[f64; 3]>::u();
        x_2_6771 = x_372;;
        y_2_6772 = y_373;;
        if (((((x_2_6771 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6771 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6772 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6772 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6773 = self.f_C_1(c_374);;
        i_376 = (((y_2_6772 * 128) + x_2_6771) * 3);
        if (a_375.is_nan() || (a_375 >= 1.0)) {
            l_g_fb_5.set(i_376, c_2_6773[0]);;
            l_g_fb_5.set((i_376 + 1), c_2_6773[1]);;
            l_g_fb_5.set((i_376 + 2), c_2_6773[2]);;
        } else {
            if (a_375 > 0.0) {
                l_g_fb_5.seti(i_376, (i32f((((l_g_fb_5.geti(i_376) as f64) + ((c_2_6773[0] - (l_g_fb_5.geti(i_376) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 1), (i32f((((l_g_fb_5.geti((i_376 + 1)) as f64) + ((c_2_6773[1] - (l_g_fb_5.geti((i_376 + 1)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 2), (i32f((((l_g_fb_5.geti((i_376 + 2)) as f64) + ((c_2_6773[2] - (l_g_fb_5.geti((i_376 + 2)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1321: i64, y_1322: i64, col_1323: [f64; 3], a_1324: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1324 = a_1324;
        let mut x_2_7168: i64 = 0;
        let mut y_2_7169: i64 = 0;
        x_2_7168 = x_1321;;
        y_2_7169 = y_1322;;
        if ((((x_2_7168 < 0) || (y_2_7169 < 0)) || (x_2_7168 >= 128)) || (y_2_7169 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7169 * 128) + x_2_7168)) != 0) {
            a_1324 = ((if a_1324.is_nan() { 1.0 } else { a_1324 }) * 0.5);;
        }
        self.f_px_20(x_2_7168, y_2_7169, col_1323, a_1324);
    }

    fn f_ebird_148(&self, x_1383: i64, y_1384: i64, up_1385: i64, col_1386: [f64; 3], a_1387: i64) {
        let mut d_1388: i64 = 0;
        d_1388 = (if (up_1385 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1383 - 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 - 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0(x_1383, y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
    }

    fn f_anon_944(&self, e_6715: &R<S1>) {
        let mut i_6716: i64 = 0;
        i_6716 = 0;
        'l1: while (i_6716 < 3) {
            self.f_ebird_148(i64f(m::round(((100.0 - (e_6715.p_.get() * 60.0)) - ((i_6716 * 7) as f64)))), i64f(m::round(((26.0 - (e_6715.p_.get() * 40.0)) + (((i_6716 % 2) * 3) as f64)))), (i64f(m::floor(((e_6715.tt_.get() * 2.0) + ((i_6716 as f64) * 0.6)))) % 2), [255.0, 255.0, 255.0], 1);
            i_6716 = i_6716 + 1;
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            944 => { self.f_anon_944(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
