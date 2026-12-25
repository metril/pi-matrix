// Converted from the JS world "bridgeshower" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("bridgeshower.bin");
static BLOBS: [&[u8]; 23] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/20db7758bd.bin"), include_bytes!("blobs/9cd6a4c41f.bin"), include_bytes!("blobs/dd8afec08e.bin"), include_bytes!("blobs/97d7051611.bin"), include_bytes!("blobs/56ca586a65.bin"), include_bytes!("blobs/0d17a76170.bin"), include_bytes!("blobs/44c5140f9d.bin"), include_bytes!("blobs/698cd66d5c.bin"), include_bytes!("blobs/b799cb94c2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    brs_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), brs_: Ld::ld(r) } } }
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
    /// kd th tk ck t now sun moon twn lvl sn ice pile wet bow bt wr cx cs fl wt W gx gw fz f0 fn fa fw fk wk wx lp lw sv lan slx sla slw slb sp
    d: [Cell<f64>; 41],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    g_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    lamp_: JC<Arr<f64>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    wc_: JC<Arr<f64>>,
    leaf_: JC<Arr<R<S16>>>,
    log_: JC<R<S17>>,
    sail_: JC<Arr<Arr<f64>>>,
    sfr_: JC<R<S18>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), hv_: Ld::ld(r), lamp_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), wc_: Ld::ld(r), leaf_: Ld::ld(r), log_: Ld::ld(r), sail_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 41] = [Sym(245), Sym(246), Sym(247), Sym(248), Sym(118), Sym(249), Sym(250), Sym(251), Sym(143), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(89), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(169), Sym(181), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 245 => Some(0), 246 => Some(1), 247 => Some(2), 248 => Some(3), 118 => Some(4), 249 => Some(5), 250 => Some(6), 251 => Some(7), 143 => Some(8), 138 => Some(9), 139 => Some(10), 140 => Some(11), 141 => Some(12), 142 => Some(13), 252 => Some(14), 253 => Some(15), 254 => Some(16), 255 => Some(17), 256 => Some(18), 257 => Some(19), 258 => Some(20), 89 => Some(21), 259 => Some(22), 260 => Some(23), 261 => Some(24), 262 => Some(25), 263 => Some(26), 264 => Some(27), 265 => Some(28), 266 => Some(29), 267 => Some(30), 268 => Some(31), 269 => Some(32), 270 => Some(33), 169 => Some(34), 181 => Some(35), 271 => Some(36), 272 => Some(37), 273 => Some(38), 274 => Some(39), 275 => Some(40), _ => None } }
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
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    u_: Cell<f64>,
    a_: Cell<f64>,
    on_: Cell<f64>,
    l_: Cell<f64>,
    k_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), u_: Ld::ld(r), a_: Ld::ld(r), on_: Ld::ld(r), l_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S18 {
    m_: JC<R<S21>>,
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
    /// ink low gl sn s0 s1 s2 s3 s4 wf mid town wl wd hill wall gr st far near
    d: [JC<Arr<f64>>; 20],
    x: Extra<Arr<f64>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 20] = [Sym(222), Sym(223), Sym(219), Sym(139), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(152), Sym(217), Sym(161), Sym(151), Sym(153), Sym(158), Sym(220), Sym(165), Sym(166), Sym(160), Sym(218)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 222 => Some(0), 223 => Some(1), 219 => Some(2), 139 => Some(3), 212 => Some(4), 213 => Some(5), 214 => Some(6), 215 => Some(7), 216 => Some(8), 152 => Some(9), 217 => Some(10), 161 => Some(11), 151 => Some(12), 153 => Some(13), 158 => Some(14), 220 => Some(15), 165 => Some(16), 166 => Some(17), 160 => Some(18), 218 => Some(19), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S21 {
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
    en_: JC<Arr<R<S22>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S22 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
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
    /// dk dk2 wl wf wd ud post pc hill hil2 far town tw pag pagw gr st st2 st3 cap
    d: [Cell<f64>; 20],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 20] = [Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(157)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 149 => Some(0), 150 => Some(1), 151 => Some(2), 152 => Some(3), 153 => Some(4), 154 => Some(5), 155 => Some(6), 156 => Some(7), 158 => Some(8), 159 => Some(9), 160 => Some(10), 161 => Some(11), 162 => Some(12), 163 => Some(13), 164 => Some(14), 165 => Some(15), 166 => Some(16), 167 => Some(17), 168 => Some(18), 157 => Some(19), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    n_: JC<Ta<i32>>,
    k_: JC<Ta<u8>>,
    f_: JC<Ta<f32>>,
    y_: JC<Ta<u8>>,
    x_: JC<Ta<u8>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { n_: Ld::ld(r), k_: Ld::ld(r), f_: Ld::ld(r), y_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S27 {
    /// far rear p0 p1 p2 p3 deck rail land
    d: [JC<R<S26>>; 9],
    x: Extra<R<S26>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 9] = [Sym(160), Sym(276), Sym(179), Sym(180), Sym(182), Sym(183), Sym(184), Sym(185), Sym(277)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 160 => Some(0), 276 => Some(1), 179 => Some(2), 180 => Some(3), 182 => Some(4), 183 => Some(5), 184 => Some(6), 185 => Some(7), 277 => Some(8), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> R<S26> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S26>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    rail_: JC<Arr<[f64; 3]>>,
    tie_: JC<Arr<[f64; 4]>>,
    pag_: JC<Arr<[f64; 3]>>,
    town_: JC<Arr<[f64; 3]>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { rail_: Ld::ld(r), tie_: Ld::ld(r), pag_: Ld::ld(r), town_: Ld::ld(r) } } }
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
    g_GM_5779: NMap<Ta<f32>>,
    g_PAL_5783: Arr<Arr<Arr<[f64; 3]>>>,
    g_PN_5784: Arr<Sym>,
    g_PIER_5790: [f64; 4],
    g_LAMP_5791: [f64; 3],
    g_DK_5795: Arr<f64>,
    g_SZ_5796: Arr<f64>,
    g_DB_5797: Arr<f64>,
    g_KI_5800: R<S25>,
    g_LY_5801: R<S27>,
    g_RFL_5802: Ta<u8>,
    g_TOPS_5803: R<S28>,
    g_BE_5804: Arr<[f64; 4]>,
    g_TOWNW_5805: Arr<[f64; 2]>,
    g_NT_5808: Ta<f32>,
    g_ISC_5809: Arr<f64>,
    g_RSP_5810: Arr<f64>,
    g_TC_5811: Arr<Arr<[f64; 3]>>,
    g_CU_5813: Arr<Arr<Sym>>,
    g_WIL_5814: Arr<[f64; 5]>,
    g_s_5815: JC<R<S8>>,
    g_t_5816: Cell<f64>,
    g_dt_5817: Cell<f64>,
    g_w_5818: JC<Ta<f64>>,
    g_g_5819: JC<Ta<f64>>,
    g_r_5820: JC<Ta<f64>>,
    g_P_5821: JC<R<S19>>,
    g_wd_5822: Cell<f64>,
    g_wu_5823: Cell<f64>,
    g_wn_5824: Cell<f64>,
    g_sunV_5825: Cell<f64>,
    g_moonV_5826: Cell<f64>,
    g_ik_5827: JC<Arr<f64>>,
    g_low_5828: JC<Arr<f64>>,
    g_foam_5829: JC<Arr<f64>>,
    g_snow_5830: JC<Arr<f64>>,
    g_lv_5831: Cell<f64>,
    g_bg_5832: JC<Arr<Arr<f64>>>,
    g_hz_5833: Cell<f64>,
    g_GL_5834: JC<Arr<R<S23>>>,
    g_pg_5835: Cell<f64>,
    g_T3_5836: Cell<f64>,
    g_chop_5837: Cell<f64>,
    g_KC_5838: Ta<f32>,
    g_FIRE_5839: [f64; 3],
    g_MOON_5840: [f64; 3],
    g_WARM_5841: Arr<f64>,
    g_ORDER_5846: Arr<Sym>,
    g_LVL_5847: Arr<f64>,
    g_RB_5856: Arr<[f64; 3]>,
    g_RC_5867: Ta<f32>,
    g_SPT_5881: Arr<f64>,
    g_FM_5887: Arr<f64>,
    g_SHT_5889: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "bridgeshower";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___c_312: Ld::ld(r), g___skip_314: Ld::ld(r), g___dur_315: Ld::ld(r), g___evd_316: Ld::ld(r), g_DATA_3702: Ld::ld(r), g_MAPS_3707: Ld::ld(r), g_NZ_3708: Ld::ld(r), g_C64_3709: Ld::ld(r), g_RAMP_3711: Ld::ld(r), g_GAP_3712: Ld::ld(r), g_BLT_3713: Ld::ld(r), g_PUL_3714: Ld::ld(r), g_PH_4947: Ld::ld(r), g_AM_4948: Ld::ld(r), g_BEND_4950: Ld::ld(r), g_NZ_4951: Ld::ld(r), g_x_5141: Ld::ld(r), g_y_5142: Ld::ld(r), g_i_5143: Ld::ld(r), g_v_5145: Ld::ld(r), g_GM_5779: Ld::ld(r), g_PAL_5783: Ld::ld(r), g_PN_5784: Ld::ld(r), g_PIER_5790: Ld::ld(r), g_LAMP_5791: Ld::ld(r), g_DK_5795: Ld::ld(r), g_SZ_5796: Ld::ld(r), g_DB_5797: Ld::ld(r), g_KI_5800: Ld::ld(r), g_LY_5801: Ld::ld(r), g_RFL_5802: Ld::ld(r), g_TOPS_5803: Ld::ld(r), g_BE_5804: Ld::ld(r), g_TOWNW_5805: Ld::ld(r), g_NT_5808: Ld::ld(r), g_ISC_5809: Ld::ld(r), g_RSP_5810: Ld::ld(r), g_TC_5811: Ld::ld(r), g_CU_5813: Ld::ld(r), g_WIL_5814: Ld::ld(r), g_s_5815: Ld::ld(r), g_t_5816: Ld::ld(r), g_dt_5817: Ld::ld(r), g_w_5818: Ld::ld(r), g_g_5819: Ld::ld(r), g_r_5820: Ld::ld(r), g_P_5821: Ld::ld(r), g_wd_5822: Ld::ld(r), g_wu_5823: Ld::ld(r), g_wn_5824: Ld::ld(r), g_sunV_5825: Ld::ld(r), g_moonV_5826: Ld::ld(r), g_ik_5827: Ld::ld(r), g_low_5828: Ld::ld(r), g_foam_5829: Ld::ld(r), g_snow_5830: Ld::ld(r), g_lv_5831: Ld::ld(r), g_bg_5832: Ld::ld(r), g_hz_5833: Ld::ld(r), g_GL_5834: Ld::ld(r), g_pg_5835: Ld::ld(r), g_T3_5836: Ld::ld(r), g_chop_5837: Ld::ld(r), g_KC_5838: Ld::ld(r), g_FIRE_5839: Ld::ld(r), g_MOON_5840: Ld::ld(r), g_WARM_5841: Ld::ld(r), g_ORDER_5846: Ld::ld(r), g_LVL_5847: Ld::ld(r), g_RB_5856: Ld::ld(r), g_RC_5867: Ld::ld(r), g_SPT_5881: Ld::ld(r), g_FM_5887: Ld::ld(r), g_SHT_5889: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_314.get(), self.g___dur_315.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_918(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_917(&self) {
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
        let mut k_2_7652: i64 = 0;
        let mut k_3_7653: i64 = 0;
        let mut k_4_7654: i64 = 0;
        let mut i_2_7655: i64 = 0;
        let mut i_3_7656: i64 = 0;
        let mut i_4_7657: i64 = 0;
        let mut p_2_7662: i64 = 0;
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
        i_2_7655 = 0;;
        'l2: while (i_2_7655 < self.st.len(s_3753)) {
            v_3759 = (i32i(i32i(i32i(v_3759) << (6 & 31))) | i32f(L_3754.get((self.st.char_at(s_3753, (i_2_7655 as f64)).0 as f64))));;
            k_3760 = (k_3760 + 6);;
            if (k_3760 >= 8) {
                k_3760 = (k_3760 - 8);;
                let _ = B_3758.push(((i32i((i32i(v_3759) >> (k_3760 & 31))) & i32i(255)) as f64));
                v_3759 = (i32i(v_3759) & i32i((i32i(i32i(1) << (k_3760 & 31)) - 1)));;
            }
            i_2_7655 = i_2_7655 + 1;
        }
        i_3_7656 = 0;;
        'l3: while (i_3_7656 < 4) {
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7656 = i_3_7656 + 1;
        }
        y_3757 = 0;;
        'l4: while (y_3757 < 40) {
            x_3756 = 0;;
            'l5: while (x_3756 < 148) {
                'c5: {
                    i_4_7657 = ((y_3757 * 148) + x_3756);;
                    l_3768 = (if (x_3756 != 0) { (i_4_7657 - 1) } else { (-1) });;
                    u_3769 = (if (y_3757 != 0) { (i_4_7657 - 148) } else { (-1) });;
                    a_3771 = { let t1 = i_4_7657; let t2 = self.f_sym_594((((((if (l_3768 < 0) { 0 } else { A_3765.geti(l_3768) }) * 16) + ((if (u_3769 < 0) { 0 } else { A_3765.geti(u_3769) }) * 4)) + (if ((u_3769 < 0) || (x_3756 == (148 - 1))) { 0 } else { A_3765.geti((u_3769 + 1)) })) * 4), 2, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); A_3765.seti(t1, t2); t2 };;
                    if !(a_3771 != 0) {
                        if (l_3768 >= 0) {
                            H_3766.seti(i_4_7657, H_3766.geti(l_3768));;
                            U_3767.seti(i_4_7657, U_3767.geti(l_3768));;
                        }
                        break 'c5;
                    }
                    p_3770 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { H_3766.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { H_3766.geti(l_3768) } else { (i32i(((H_3766.geti(l_3768) + H_3766.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    k_2_7652 = (if ((l_3768 < 0) || (u_3769 < 0)) { 0 } else { 3.min((H_3766.geti(l_3768) - H_3766.geti(u_3769)).abs()) });;
                    { let t3 = i_4_7657; let t4 = self.f_sym_594((1024 + (((p_3770 * 4) + k_2_7652) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); H_3766.seti(t3, t4); };
                    k_3_7653 = (H_3766.geti(i_4_7657) - p_3770);;
                    k_4_7654 = (if (k_3_7653 < (-1)) { 0 } else { (if (k_3_7653 < 0) { 1 } else { (if (k_3_7653 == 0) { 2 } else { (if (k_3_7653 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7662 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { U_3767.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { U_3767.geti(l_3768) } else { (i32i(((U_3767.geti(l_3768) + U_3767.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7657; let t6 = self.f_sym_594((4096 + (((p_2_7662 * 5) + k_4_7654) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); U_3767.seti(t5, t6); };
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
        let mut c_2_6506: [f64; 3] = <[f64; 3]>::u();
        c_2_6506 = self.f_C_1(c_344);;
        r_345 = self.f_lin_9(c_2_6506[0]);
        g_346 = self.f_lin_9(c_2_6506[1]);
        b_347 = self.f_lin_9(c_2_6506[2]);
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
        let mut l_2_6507: f64 = f64::NAN;
        let mut m_2_6508: f64 = f64::NAN;
        let mut s_2_6509: f64 = f64::NAN;
        l_352 = ((L_351[0] + (0.3963377774 * L_351[1])) + (0.2158037573 * L_351[2]));
        m_353 = ((L_351[0] - (0.1055613458 * L_351[1])) - (0.0638541728 * L_351[2]));
        s_354 = ((L_351[0] - (0.0894841775 * L_351[1])) - (1.291485548 * L_351[2]));
        l_2_6507 = ((l_352 * l_352) * l_352);;
        m_2_6508 = ((m_353 * m_353) * m_353);;
        s_2_6509 = ((s_354 * s_354) * s_354);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6507) - (3.3077115913 * m_2_6508)) + (0.2309699292 * s_2_6509))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6507) + (2.6097574011 * m_2_6508)) - (0.3413193965 * s_2_6509))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6507) - (0.7034186147 * m_2_6508)) + (1.707614701 * s_2_6509))) as f64)];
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

    fn f_one_863(&self, n_6043: f64) -> Ta<f64> {
        let mut a_6044: Ta<f64> = <Ta<f64>>::u();
        a_6044 = Ta::<f64>::new(12.0);
        a_6044.setif(n_6043, 1);;
        return a_6044.clone();
    }

    fn f_init_867(&self) -> R<S8> {
        let mut a_6056: i64 = 0;
        a_6056 = (if (tr(self.g_T3_5836.get()) || (((self.g_pg_5835.get() > 3.0) && (self.g_pg_5835.get() != 7.0)) && (self.g_pg_5835.get() != 9.0))) { 1 } else { 0 });
        return { let t0: Ta<f64> = self.f_one_863(self.g_pg_5835.get()); let t1: Ta<f64> = self.f_one_863(self.g_pg_5835.get()); let t2: Ta<f64> = self.f_one_863(self.g_pg_5835.get()); let t3: Ta<f64> = Ta::<f64>::from(&Arr::of([(((self.g_T3_5836.get() == 0.0) as i64) as f64), (((self.g_T3_5836.get() == 1.0) as i64) as f64), (((self.g_T3_5836.get() == 2.0) as i64) as f64)].to_vec())); let t4: f64 = self.g_pg_5835.get(); let t5: f64 = self.g_T3_5836.get(); let t6: f64 = 99.5; let t7: f64 = 99.5; let t8: f64 = 1e-9; let t9: f64 = 1.0; let t10: f64 = (vgf(&([-20.0, 28.0, 48.0]), self.g_T3_5836.get()) + 1e-9); let t11: f64 = (vgf(&([-14.0, -14.0, 7.0]), self.g_T3_5836.get()) + 1e-9); let t12: Arr<f64> = Arr::<f64>::of(vec![(a_6056 as f64), (a_6056 as f64), (a_6056 as f64)]); let t13: f64 = ((a_6056 as f64) + 1e-9); let t14: f64 = (self.g_LVL_5847.getf(self.g_pg_5835.get()) + 1e-9); let t15: f64 = (if (self.g_pg_5835.get() == 9.0) { 1.0 } else { 1e-9 }); let t16: f64 = (if (self.g_pg_5835.get() == 8.0) { 1.0 } else { 1e-9 }); let t17: f64 = (if (self.g_pg_5835.get() == 7.0) { 0.8 } else { 1e-9 }); let t18: f64 = (if ((((self.g_pg_5835.get() == 5.0) || (self.g_pg_5835.get() == 6.0)) || (self.g_pg_5835.get() == 11.0)) || (self.g_pg_5835.get() == 8.0)) { 1.0 } else { 1e-9 }); let t19: f64 = 1e-9; let t20: f64 = 0.5; let t21: f64 = 0.0; let t22: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t23: NMap<f64> = <NMap<f64>>::of(); let t24: f64 = 30.5; let t25: f64 = 60.5; let t26: f64 = 0.5; let t27: f64 = 0.5; let t28: f64 = (1e-9 + (Arr::<f64>::of(vec![0.1, 0.16, 1.0, 0.1, 0.03, 0.2, 0.12, 0.25, 0.25, 0.08, 0.0, 1.25])).getf(self.g_pg_5835.get())); let t29: f64 = 150.5; let t30: f64 = 1.5; let t31: f64 = 2.2; let t32: f64 = 9.5; let t33: f64 = 0.0; let t34: f64 = 1e-9; let t35: f64 = 1.5; let t36: f64 = 0.0; let t37: f64 = 1e-9; let t38: f64 = 76.0; let t39: Arr<f64> = Arr::<f64>::of(vec![255.0, 214.0, 120.0]); let t40: Arr<R<S16>> = Arr::<R<S16>>::of(vec![]); let t41: f64 = 0.5; let t42: R<S17> = R::new(S17 { x_: Cell::new(20.5), on_: Cell::new(1.0) }); let t43: f64 = 1e-9; let t44: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![58.5, 44.0, 1.0]), Arr::<f64>::of(vec![112.5, 45.0, 0.0])]); let t45: f64 = (if (self.g_pg_5835.get() < 5.0) { 1.0 } else { 1e-9 }); let t46: f64 = (if ((self.g_T3_5836.get() == 2.0) && (self.g_pg_5835.get() == 0.0)) { 1.0 } else { 1e-9 }); let t47: f64 = 0.0; let t48: f64 = 9.5; let t49: f64 = 3.5; let t50: f64 = 0.0; let t51: f64 = 0.5; R::new(S8 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t41), Cell::new(t43), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51)], x: Default::default(), v_: JC::new(t0), g_: JC::new(t1), r_: JC::new(t2), hv_: JC::new(t3), lamp_: JC::new(t12), DF_: JC::new(t22), LV_: JC::new(t23), wc_: JC::new(t39), leaf_: JC::new(t40), log_: JC::new(t42), sail_: JC::new(t44), sfr_: JC::new(<R<S18>>::u()) }) };
    }

    fn f_clamp_828_0(&self, v_5897: f64, a_5898: i64, b_5899: i64) -> f64 {
        return (if (v_5897 < (a_5898 as f64)) { (a_5898 as f64) } else { (if (v_5897 > (b_5899 as f64)) { (b_5899 as f64) } else { v_5897 }) });
    }

    fn f_share_864(&self, v_6045: &Ta<f64>) -> Ta<f64> {
        let mut z_6046: f64 = f64::NAN;
        let mut o_6047: Ta<f64> = <Ta<f64>>::u();
        let mut i_6048: i64 = 0;
        let mut q_6049: f64 = f64::NAN;
        let mut i_2_8709: i64 = 0;
        let mut q_2_8710: f64 = f64::NAN;
        z_6046 = 1e-9;
        o_6047 = Ta::<f64>::new((v_6045.len() as f64));
        i_6048 = 0;;
        'l1: while (i_6048 < v_6045.len()) {
            q_6049 = v_6045.get(i_6048);;
            q_2_8710 = (if (q_6049 < 0.005) { 0.0 } else { ((q_6049 * q_6049) * (3.0 - (2.0 * q_6049))) });;
            o_6047.set(i_6048, q_2_8710);;
            z_6046 = (z_6046 + q_2_8710);;
            i_6048 = i_6048 + 1;
        }
        i_2_8709 = 0;;
        'l2: while (i_2_8709 < v_6045.len()) {
            { let t0 = i_2_8709; let t1 = o_6047.get(t0); let t2 = (t1 / z_6046); o_6047.set(t0, t2);  };
            i_2_8709 = i_2_8709 + 1;
        }
        return o_6047.clone();
    }

    fn f_by_865(&self, A_6050: &Arr<f64>) -> f64 {
        let mut z_6051: f64 = f64::NAN;
        let mut i_6052: i64 = 0;
        z_6051 = 1e-9;
        i_6052 = 0;
        'l1: while (i_6052 < 12) {
            z_6051 = (z_6051 + (A_6050.get(i_6052) * self.g_w_5818.r().get(i_6052)));;
            i_6052 = i_6052 + 1;
        }
        return z_6051;
    }

    fn f_clamp_828_1(&self, v_5897: f64, a_5898: f64, b_5899: f64) -> f64 {
        return (if (v_5897 < a_5898) { a_5898 } else { (if (v_5897 > b_5899) { b_5899 } else { v_5897 }) });
    }

    fn f_go_866_0(&self, key_6053: Sym, to_6054: f64, sp_6055: f64) {
        { let t0 = self.g_s_5815.get(); let t1 = key_6053; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1((to_6054 - self.g_s_5815.r().dg(key_6053)), ((-sp_6055) * self.g_dt_5817.get()), (sp_6055 * self.g_dt_5817.get()))); t0.ds(t1, t3);  };
    }

    fn f_go_866_1(&self, key_6053: Sym, to_6054: i64, sp_6055: f64) {
        { let t0 = self.g_s_5815.get(); let t1 = key_6053; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1(((to_6054 as f64) - self.g_s_5815.r().dg(key_6053)), ((-sp_6055) * self.g_dt_5817.get()), (sp_6055 * self.g_dt_5817.get()))); t0.ds(t1, t3);  };
    }

    fn f_hs_831_0(&self, n_5907: f64) -> f64 {
        let mut n_2_8676: f64 = f64::NAN;
        n_2_8676 = (m::sin(((n_5907 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8676 - (i64f(m::floor(n_2_8676)) as f64));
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

    fn f_make_595(&self, c_3782: &R<S20>) -> R<S18> {
        let mut f_3783: R<S18> = <R<S18>>::u();
        f_3783 = R::new(S18 { m_: JC::new(<R<S21>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3782.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3782.tint_.get().is_nan()) { 0.45 } else { c_3782.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3782.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3782.rain_.get().is_nan()) { 1.0 } else { c_3782.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3782.ground_.get(); if tr(t7) { t7 } else { c_3782.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3782.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3782.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3782.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3782.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3782.haze_.get().is_nan()) { 0.2 } else { c_3782.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3782.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3782.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3782.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3782.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3782.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3782.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3782.flash_.get().is_nan()) { 1.0 } else { c_3782.flash_.get() })), top_: Cell::new((if (c_3782.top_.get().is_nan()) { 1.0 } else { c_3782.top_.get() })), pt_: Cell::new(0.0) });
        f_3783.sy_.set(((f_3783.base_.get() - f_3783.top_.get()) / 29.0));;
        f_3783.sa_.set(m::min((f_3783.sy_.get() * 1.08), 1.0));;
        if !f_3783.free_.get().some() {
            f_3783.free_.set([f_3783.x0_.get(), f_3783.x1_.get()]);;
        }
        f_3783.sx_.set((if (c_3782.size_.get() == Sym(146)) { 1.0 } else { (if (c_3782.size_.get() == Sym(145)) { 0.66 } else { (if (c_3782.size_.get() == Sym(147)) { 0.42 } else { ((c_3782.size_.get().some() || tr(m::min(1.0, (f_3783.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7665: i64 = 0;
        o_3800 = Arr::<f64>::of(vec![]);
        i_3797 = 0;;
        'l1: while (i_3797 < K_3788) {
            let _ = o_3800.push((i_3797 as f64));
            i_3797 = i_3797 + 1;
        }
        i_2_7665 = (K_3788 - 1);;
        'l2: while (i_2_7665 > 0) {
            j_3798 = i64f(m::floor((self.f_hs_588_0((id_3784 + ((b_3796 * 17) as f64)), i_2_7665) * ((i_2_7665 + 1) as f64))));;
            v_3799 = o_3800.get(i_2_7665);;
            o_3800.set(i_2_7665, o_3800.get(j_3798));;
            o_3800.set(j_3798, v_3799);;
            i_2_7665 = i_2_7665 - 1;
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
        L_3787 = { let t0 = only_3786; if t0.some() { t0 } else { Sym(148) } };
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
        let mut j_2_7649: i64 = 0;
        let mut f_2_7650: f64 = f64::NAN;
        let mut g_2_7651: f64 = f64::NAN;
        i_3746 = i64f(m::floor(x_3744));
        j_3747 = i64f(m::floor(y_3745));
        f_3748 = (x_3744 - (i_3746 as f64));
        g_3749 = (y_3745 - (j_3747 as f64));
        f_2_7650 = ((f_3748 * f_3748) * (3.0 - (2.0 * f_3748)));;
        g_2_7651 = ((g_3749 * g_3749) * (3.0 - (2.0 * g_3749)));;
        a_3750 = i32i(i32i((i32i(j_3747) & i32i(63))) << (6 & 31));;
        b_3751 = i32i(i32i((i32i((j_3747 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7649 = (i32i((i_3746 + 1)) & i32i(63));;
        i_3746 = (i32i(i_3746) & i32i(63));;
        return ((((l_g_NZ_3708.get((a_3750 + i_3746)) * (1.0 - f_2_7650)) + (l_g_NZ_3708.get((a_3750 + j_2_7649)) * f_2_7650)) * (1.0 - g_2_7651)) + (((l_g_NZ_3708.get((b_3751 + i_3746)) * (1.0 - f_2_7650)) + (l_g_NZ_3708.get((b_3751 + j_2_7649)) * f_2_7650)) * g_2_7651));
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
        let mut m_3829: R<S21> = <R<S21>>::u();
        let mut cw_3830: f64 = f64::NAN;
        let mut lo_3831: f64 = f64::NAN;
        let mut hi_3832: f64 = f64::NAN;
        let mut ma_3833: f64 = f64::NAN;
        let mut mb_3834: f64 = f64::NAN;
        let mut y_2_7668: i64 = 0;
        let mut y_3_7669: i64 = 0;
        let mut y_4_7670: i64 = 0;
        let mut y_5_7671: i64 = 0;
        let mut y_6_7672: i64 = 0;
        let mut x_3_7674: i64 = 0;
        let mut x_4_7675: i64 = 0;
        let mut x_5_7676: i64 = 0;
        let mut d_3_7678: f64 = f64::NAN;
        let mut c_3_7680: i64 = 0;
        let mut c_4_7681: i64 = 0;
        let mut c_5_7682: i64 = 0;
        let mut b_3_7684: f64 = f64::NAN;
        let mut a_3_7686: f64 = f64::NAN;
        let mut a_4_7687: f64 = f64::NAN;
        let mut i_3_7689: i64 = 0;
        let mut i_4_7690: i64 = 0;
        let mut i_5_7691: i64 = 0;
        let mut p_3_7693: i64 = 0;
        let mut p_4_7694: f64 = f64::NAN;
        let mut j_3_7696: i64 = 0;
        let mut j_4_7697: i64 = 0;
        let mut q_3_7699: i64 = 0;
        let mut q_4_7700: f64 = f64::NAN;
        let mut g_3_7702: i64 = 0;
        let mut g_4_7703: f64 = f64::NAN;
        let mut g_5_7704: f64 = f64::NAN;
        let mut g_6_7705: f64 = f64::NAN;
        let mut g_7_7706: f64 = f64::NAN;
        let mut g_8_7707: f64 = f64::NAN;
        let mut e_3_7709: f64 = f64::NAN;
        let mut e_4_7710: R<S22> = <R<S22>>::u();
        let mut hi_3_7713: f64 = f64::NAN;
        let mut lo_3_7715: f64 = f64::NAN;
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
                g_3_7702 = ((((y_3815 + 1) * s_3812) + x_3814) + 1);;
                if (a_3818 > 0.0) {
                    A_3826.set(g_3_7702, (a_3818 / d_3821));;
                    H_3827.set(g_3_7702, ((b_3819 / a_3818) / 15.0));;
                    U_3828.set(g_3_7702, ((c_3820 / a_3818) / 15.0));;
                }
                x_3814 = x_3814 + 1;
            }
            y_3815 = y_3815 + 1;
        }
        e_3_7709 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3808))));;
        if (e_3_7709 > 1.01) {
            i_3_7689 = 0;;
            'l5: while (i_3_7689 < A_3826.len()) {
                { let t0 = i_3_7689; let t1 = self.f_cl_590_1((0.45 + ((H_3827.get(i_3_7689) - 0.45) * e_3_7709)), 0, 1); H_3827.set(t0, t1); };
                { let t2 = i_3_7689; let t3 = self.f_cl_590_1((0.4 + ((U_3828.get(i_3_7689) - 0.4) * e_3_7709)), 0, 1); U_3828.set(t2, t3); };
                i_3_7689 = i_3_7689 + 1;
            }
        }
        m_3829 = {  let t4 = R::new(S21 { w_: Cell::new((w_3810 as f64)), h_: Cell::new((h_3811 as f64)), sx_: Cell::new(sx_3808), sy_: Cell::new(sy_3809), A_: JC::new(A_3826.clone()), H_: JC::new(H_3827.clone()), U_: JC::new(U_3828.clone()), a_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), t_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), by_: JC::new(Ta::<i16>::new((w_3810 as f64))), ty_: JC::new(Ta::<i16>::new((w_3810 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3810 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3811 as f64))), rn_: JC::new(k_3802.r_.get()), fl_: Cell::new(fl_3813), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S22>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3801.m_.set(t4.clone()); t4 };;
        x_3_7674 = 0;;
        'l6: while (x_3_7674 < w_3810) {
            { let t8 = m_3829.by_.get(); let t9 = x_3_7674; let t10 = { let t5 = m_3829.ty_.get(); let t6 = x_3_7674; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7668 = 0;;
            'l7: while (y_2_7668 < h_3811) {
                if (A_3826.get(((((y_2_7668 + 1) * s_3812) + x_3_7674) + 1)) > 0.6) {
                    if (m_3829.ty_.r().geti(x_3_7674) < 0) {
                        m_3829.ty_.r().seti(x_3_7674, y_2_7668);;
                    }
                    m_3829.by_.r().seti(x_3_7674, y_2_7668);;
                }
                y_2_7668 = y_2_7668 + 1;
            }
            x_3_7674 = x_3_7674 + 1;
        }
        ma_3833 = 0.0;
        mb_3834 = 0.0;
        m_3829.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3829.en_.set(Arr::<R<S22>>::of(vec![]));;
        i_4_7690 = 0;;
        'l8: while (i_4_7690 < 2) {
            c_3_7680 = 0;; y_3_7669 = 1;;
            'l9: while (y_3_7669 <= h_3811) {
                if (A_3826.get(((y_3_7669 * s_3812) + (if (i_4_7690 != 0) { (w_3810 - 1) } else { 2 }))) > 0.5) {
                    c_3_7680 = c_3_7680 + 1;
                }
                y_3_7669 = y_3_7669 + 1;
            }
            q_3_7699 = i64f({ let t11 = m_3829.L_.get(); let t12 = i_4_7690; let t13 = ((if (tr(k_3802.c_.get()) && ((c_3_7680 as f64) > (3.0 * sy_3809))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3808 * 1.1))) * self.f_cl_590_2((((c_3_7680 as f64) / 17.0) / sy_3809), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7710 = R::new(S22 { p_: JC::new(Ta::<i32>::new(((q_3_7699 * h_3811) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7699 * h_3811) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7699 * h_3811) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7699 as f64))) });;
            let _ = m_3829.en_.r().push(e_4_7710.clone());
            d_3_7678 = (((f_3801.storm_.get() * 5.0) + (f_3801.id_.get() % 97.0)) + ((i_4_7690 * 40) as f64));;
            x_4_7675 = 0;;
            'l10: while (x_4_7675 < q_3_7699) {
                u_3807 = (((x_4_7675 as f64) + 0.5) / (q_3_7699 as f64));;
                j_3_7696 = (w_3810 - 1).min((3 + i64f(m::round(((x_4_7675 as f64) * 1.35)))));;
                if (i_4_7690 != 0) {
                    j_3_7696 = ((w_3810 - 1) - j_3_7696);;
                }
                g_4_7703 = m::max(0.0, (1.0 - (1.12 * u_3807)));;
                a_3_7686 = self.f_cl_590_2((m::pow(g_4_7703, 0.95) * (1.0 + ((0.55 * u_3807) * ((self.f_nz_591(((((x_4_7675 as f64) * 0.17) / sx_3808) + d_3_7678), 3.0) * 2.0) + self.f_nz_591(((((x_4_7675 as f64) * 0.45) / sx_3808) + d_3_7678), 9.0))))), 0.05, 1);;
                a_4_7687 = (1.0 - ((1.0 - a_3_7686) * m::min(1.0, ((x_4_7675 as f64) / 3.0))));;
                b_3_7684 = (((25.5 - (4.0 * u_3807)) + (3.0 * self.f_nz_591(((((x_4_7675 as f64) * 0.09) / sx_3808) + d_3_7678), 20.0))) * sy_3809);;
                lo_3831 = { let a_ = -1.0; hi_3832 = a_; a_ };;
                y_4_7670 = (h_3811 - 1);;
                'l11: while (y_4_7670 >= 0) {
                    if (A_3826.get(((((y_4_7670 + 1) * s_3812) + j_3_7696) + 1)) > 0.5) {
                        if (hi_3832 < 0.0) {
                            hi_3832 = (y_4_7670 as f64);;
                        }
                        lo_3831 = (y_4_7670 as f64);;
                    } else {
                        if ((hi_3832 >= 0.0) && ((lo_3831 - (y_4_7670 as f64)) > (1.5 * sy_3809))) {
                            break 'l11;
                        }
                    }
                    y_4_7670 = y_4_7670 - 1;
                }
                if ((x_4_7675 != 0) && (hi_3832 >= 0.0)) {
                    lo_3831 = (ma_3833 + ((lo_3831 - ma_3833) * 0.25));;
                    hi_3832 = (mb_3834 + ((hi_3832 - mb_3834) * 0.25));;
                } else {
                    if (x_4_7675 != 0) {
                        lo_3831 = ma_3833;;
                        hi_3832 = mb_3834;;
                    }
                }
                ma_3833 = lo_3831;;
                mb_3834 = hi_3832;;
                e_4_7710.m_.r().set(x_4_7675, (0.85 * m::min(1.0, (((x_4_7675 + 1) as f64) / 4.0))));;
                y_5_7671 = 0;;
                'l12: while (y_5_7671 < h_3811) {
                    'c12: {
                        g_5_7704 = (b_3_7684 + ((((y_5_7671 as f64) + 0.5) - b_3_7684) / (if ((y_5_7671 as f64) < b_3_7684) { a_4_7687 } else { (0.2 + (0.8 * a_4_7687)) })));;
                        p_3_7693 = i64f(m::floor(g_5_7704));;
                        if (((p_3_7693 < 0) && (k_3802.c_.get() == 2.0)) && (p_3_7693 > (-5))) {
                            p_3_7693 = 0;;
                        }
                        c_4_7681 = ((y_5_7671 * q_3_7699) + x_4_7675);;
                        if ((p_3_7693 < 0) || (p_3_7693 >= h_3811)) {
                            e_4_7710.k_.r().seti(c_4_7681, 0);;
                            break 'c12;
                        }
                        e_4_7710.p_.r().seti(c_4_7681, ((p_3_7693 * w_3810) + j_3_7696));;
                        g_6_7705 = ((0.5 + (self.f_nz_591((((((x_4_7675 as f64) * 0.1) / sx_3808) + ((y_5_7671 as f64) * 0.05)) + d_3_7678), ((((y_5_7671 as f64) * 0.62) / sy_3809) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7675 as f64) * 0.31) / sx_3808) + d_3_7678), ((((y_5_7671 as f64) * 0.9) / sy_3809) + 31.0)) * 0.45));;
                        { let t14 = e_4_7710.k_.get(); let t15 = c_4_7681; let t16 = self.f_cl_590_1((((g_6_7705 + 0.62) - ((1.25 * u_3807) * m::sqrt(u_3807))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7693 as f64) < (lo_3831 - 1.0)) {
                            { let t17 = e_4_7710.k_.get(); let t18 = c_4_7681; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7675 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7706 = self.f_cl_590_1((((p_3_7693 as f64) - lo_3831) / m::max(1.0, (hi_3832 - lo_3831))), 0, 1);;
                        { let t21 = e_4_7710.v_.get(); let t22 = c_4_7681; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7706)) + (0.4 * self.f_nz_591(((((x_4_7675 as f64) * 0.13) / sx_3808) + d_3_7678), ((((y_5_7671 as f64) * 0.3) / sy_3809) + 50.0)))) + ((if ((((if (i_4_7690 != 0) { 1 } else { (-1) }) as f64) * f_3801.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3807 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7671 = y_5_7671 + 1;
                }
                x_4_7675 = x_4_7675 + 1;
            }
            i_4_7690 = i_4_7690 + 1;
        }
        m_3829.F_.set(Ta::<f32>::new(((w_3810 * h_3811) as f64)));;
        i_5_7691 = 0;;
        'l13: while (i_5_7691 < 2) {
            if !tr(m_3829.L_.r().get(i_5_7691)) {
                y_6_7672 = 0;;
                'l14: while (y_6_7672 < h_3811) {
                    'c14: {
                        x_5_7676 = 0;;
                        'l15: while ((x_5_7676 < w_3810) && (A_3826.get((((y_6_7672 + 1) * s_3812) + (if (i_5_7691 != 0) { (w_3810 - x_5_7676) } else { (x_5_7676 + 1) }))) < 0.3)) {
                            m_3829.F_.r().seti(((y_6_7672 * w_3810) + (if (i_5_7691 != 0) { ((w_3810 - 1) - x_5_7676) } else { x_5_7676 })), 1);;
                            x_5_7676 = x_5_7676 + 1;
                        }
                        if (x_5_7676 >= w_3810) {
                            break 'c14;
                        }
                        j_4_7697 = 0;;
                        'l16: while ((j_4_7697 < 26) && ((x_5_7676 + j_4_7697) < w_3810)) {
                            c_5_7682 = (if (i_5_7691 != 0) { (((w_3810 - 1) - x_5_7676) - j_4_7697) } else { (x_5_7676 + j_4_7697) });;
                            g_8_7707 = ((0.45 + (self.f_nz_591(((((c_5_7682 as f64) * 0.09) / sx_3808) + ((i_5_7691 * 40) as f64)), ((((y_6_7672 as f64) * 0.34) / sy_3809) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7682 as f64) * 0.3) / sx_3808), ((((y_6_7672 as f64) * 0.8) / sy_3809) + 90.0)) * 0.35));;
                            { let t24 = m_3829.F_.get(); let t25 = ((y_6_7672 * w_3810) + c_5_7682); let t26 = m::max(m_3829.F_.r().get(((y_6_7672 * w_3810) + c_5_7682)), (1.0 - self.f_cl_590_1((((j_4_7697 as f64) - (sx_3808 * ((6.5 * self.f_cl_590_3(g_8_7707, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7672 as f64) / sy_3809) - 25.5) - (2.0 * self.f_nz_591((((c_5_7682 as f64) * 0.1) / sx_3808), 7.0)))))) * self.f_cl_590_1(((((y_6_7672 as f64) / sy_3809) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7697 = j_4_7697 + 1;
                        }
                    }
                    y_6_7672 = y_6_7672 + 1;
                }
            }
            i_5_7691 = i_5_7691 + 1;
        }
        m_3829.c_.set(k_3802.c_.get());;
        p_4_7694 = ((if fl_3813 { (148.0 - (k_3802.f_.get() + 10.0)) } else { (k_3802.f_.get() + 10.0) }) * sx_3808);;
        q_4_7700 = (f_3801.free_.get()[1] - f_3801.free_.get()[0]);;
        f_3801.rest_.set(((((f_3801.free_.get()[0] + f_3801.free_.get()[1]) / 2.0) - p_4_7694) + (((v3_3806 - 0.5) * q_4_7700) * 0.4)));;
        lo_3_7715 = ((f_3801.x1_.get() - (w_3810 as f64)) + 4.0);;
        hi_3_7713 = (f_3801.x0_.get() - 4.0);;
        if !tr(k_3802.c_.get()) {
            lo_3_7715 = { let a_ = f_3801.rest_.get(); hi_3_7713 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3801.rest_.get(), lo_3_7715, hi_3_7713))) as f64); f_3801.rest_.set(t27); };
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
        let mut m_3843: R<S21> = <R<S21>>::u();
        let mut k_3844: f64 = f64::NAN;
        let mut x_3845: f64 = f64::NAN;
        let mut n_3846: f64 = f64::NAN;
        let mut w_2_7716: f64 = f64::NAN;
        let mut p_2_7717: i64 = 0;
        let mut p_3_7718: f64 = f64::NAN;
        let mut p_4_7719: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7720: i64 = 0;
        let mut a_3_7721: f64 = f64::NAN;
        let mut u_2_7722: f64 = f64::NAN;
        let mut u_3_7723: f64 = f64::NAN;
        let mut u_4_7724: f64 = f64::NAN;
        let mut i_3_7726: i64 = 0;
        let mut k_3_7728: f64 = f64::NAN;
        let mut k_4_7729: f64 = f64::NAN;
        dt_3838 = (t_3837 - f_3835.t_.get());
        f_3835.t_.set(t_3837);;
        if !((dt_3838 > 0.0) && (dt_3838 < 0.3)) {
            dt_3838 = (if (dt_3838 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7716 = self.f_cl_590_0(w_3836, 0.0, 1.0);;
        if !tr(f_3835.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3835.w_.set(t2); t2 }; f_3835.bolt_.set(t1); t1 }; f_3835.flash_.set(t0); };
            if (w_2_7716 < 0.004) {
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
            f_3835.u_.set((if tr(f_3835.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7716) + 1e-9) }));;
            self.f_fit_598(&f_3835);
        }
        m_3843 = f_3835.m_.get();;
        f_3835.born_.set(1.0);;
        p_3841 = (1.0 - w_2_7716);;
        a_3842 = (dt_3838 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3841 - f_3835.u_.get()))))), ((0.03 + (0.7 * (if (f_3835.side_.get() > 0.0) { (1.03 - f_3835.u_.get()) } else { (f_3835.u_.get() + 0.02) }))) + (if (f_3835.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3835.u_.set((if (p_3841 > f_3835.u_.get()) { m::min(p_3841, (f_3835.u_.get() + a_3842)) } else { m::max(p_3841, (f_3835.u_.get() - a_3842)) }));;
        f_3835.w_.set(w_2_7716);;
        u_3839 = self.f_cl_590_1(((f_3835.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3839 >= 0.999) && (w_2_7716 < 0.004)) {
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
        if ((w_2_7716 > 0.8) && (u_3839 < 0.2)) {
            {  let t8 = f_3835.clk_.get(); let t9 = (t8 + dt_3838); f_3835.clk_.set(t9);  };
        }
        {  let t10 = f_3835.ub_.get(); let t11 = (t10 + dt_3838); f_3835.ub_.set(t11);  };
        if (((f_3835.clk_.get() >= f_3835.tb_.get()) && (w_2_7716 > 0.8)) && (u_3839 < 0.2)) {
            i_3840 = ((f_3835.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3835.id_.get() + 5.0), f_3835.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3835.tb_.get(); let t13 = (t12 + self.g_GAP_3712.getf(i_3840)); f_3835.tb_.set(t13);  };
            f_3835.bs_.set(i_3840);;
            f_3835.ub_.set(0.0);;
            k_3844 = f_3835.last_.get();;
            a_2_7720 = 0;;
            'l1: while (a_2_7720 < 6) {
                x_3845 = (0.08 + (0.84 * self.f_hs_588_1(((f_3835.id_.get() + (f_3835.storm_.get() * 7.0)) + ((a_2_7720 * 3) as f64)), f_3835.nb_.get())));;
                if (m::abs((x_3845 - k_3844)) > 0.2) {
                    p_2_7717 = i64f(m::round(((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))) - f_3835.X_.get())));;
                    if (((p_2_7717 > 0) && ((p_2_7717 as f64) < m_3843.w_.get())) && (((m_3843.by_.r().geti(p_2_7717) - m_3843.ty_.r().geti(p_2_7717)) as f64) > (5.0 * m_3843.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7720 = a_2_7720 + 1;
            }
            f_3835.last_.set(x_3845);;
            f_3835.px_.set((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))));;
            p_3_7718 = self.f_cl_590_4(i64f(m::round((f_3835.px_.get() - f_3835.X_.get()))), 0, (m_3843.w_.get() - 1.0));;
            {  let t14 = (if (m_3843.by_.r().getif(p_3_7718) < 0) { (f_3835.base_.get() - (8.0 * m_3843.sy_.get())) } else { ((m_3843.Y_.get() + (m_3843.ty_.r().getif(p_3_7718) as f64)) + (((m_3843.by_.r().getif(p_3_7718) - m_3843.ty_.r().getif(p_3_7718)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3835.nb_.get(), f_3835.id_.get()))))) }); f_3835.py_.set(t14); };
            {  let t15 = f_3835.nb_.get(); let n_ = t15 + 1.0; f_3835.nb_.set(n_);  };
        }
        a_3_7721 = 0.0;;
        f_3835.bolt_.set(1e-9);;
        if (f_3835.ub_.get() < 2.4) {
            p_4_7719 = self.g_PUL_3714.getf(((((f_3835.nb_.get() * 2.0) + f_3835.id_.get()) + f_3835.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                p_4_7719 = self.g_PUL_3714.get(((i32f(f_3835.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7726 = 0;;
            'l2: while (i_3_7726 < p_4_7719.len()) {
                'c2: {
                    u_2_7722 = (f_3835.ub_.get() - p_4_7719.at(i_3_7726)[0]);;
                    if (u_2_7722 < 0.0) {
                        break 'c2;
                    }
                    u_3_7723 = ((if (u_2_7722 < 0.07) { (u_2_7722 / 0.07) } else { m::exp(((-(u_2_7722 - 0.07)) * 4.2)) }) * p_4_7719.at(i_3_7726)[1]);;
                    if (u_3_7723 >= a_3_7721) {
                        a_3_7721 = u_3_7723;;
                        {  let t16 = ((if (((i_3_7726 != 0) && same(f_3835.bid_.get(), f_3835.nb_.get())) && tr(f_3835.pn_.get())) { f_3835.bx_.get() } else { f_3835.px_.get() }) + (((self.f_hs_588_0(f_3835.nb_.get(), i_3_7726) - 0.5) * 17.0) * m_3843.sx_.get())); f_3835.fx_.set(t16); };
                        {  let t17 = (f_3835.py_.get() + (((self.f_hs_588_0(f_3835.nb_.get(), (i_3_7726 + 5)) - 0.5) * 6.0) * m_3843.sy_.get())); f_3835.fy_.set(t17); };
                    }
                }
                i_3_7726 = i_3_7726 + 1;
            }
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                u_4_7724 = ((f_3835.ub_.get() - p_4_7719.at(1)[0]) - 0.03);;
                k_3_7728 = (0.11 + (0.09 * self.f_hs_588_0(f_3835.nb_.get(), 9)));;
                if (u_4_7724 >= 0.0) {
                    f_3835.bolt_.set((if (u_4_7724 < k_3_7728) { 1.0 } else { m::exp(((-(u_4_7724 - k_3_7728)) * 6.0)) }));;
                }
                if (f_3835.bolt_.get() < 0.03) {
                    f_3835.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7729 = (self.f_cl_590_1(((w_2_7716 - 0.7) * 5.0), 0, 1) * f_3835.gain_.get());;
        f_3835.flash_.set((if (a_3_7721 < 0.02) { 1e-9 } else { (a_3_7721 * k_4_7729) }));;
        {  let t18 = f_3835.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7729)); f_3835.bolt_.set(t19);  };
        return f_3835.clone();
    }

    fn f_step_868(&self, o_6057: &R<S0>) {
        let mut i_6058: i64 = 0;
        let mut a_6059: f64 = f64::NAN;
        let mut u_6060: i64 = 0;
        let mut c0_6061: f64 = f64::NAN;
        let mut c1_6062: f64 = f64::NAN;
        let mut c2_6063: f64 = f64::NAN;
        let mut h_6064: Ta<f64> = <Ta<f64>>::u();
        let mut j_6065: i64 = 0;
        let mut dy_6066: bool = false;
        let mut sf_6067: R<S18> = <R<S18>>::u();
        let mut o_2_8712: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_8713: i64 = 0;
        let mut i_3_8714: i64 = 0;
        let mut i_4_8715: i64 = 0;
        let mut a_3_8721: i64 = 0;
        let mut a_4_8722: i64 = 0;
        dy_6066 = (self.g_T3_5836.get() == 0.0);
        { let t0 = self.g_s_5815.get(); let t1 = t0.d[4].get(); let t2 = (t1 + self.g_dt_5817.get()); t0.d[4].set(t2);  };
        { let t3 = self.g_s_5815.get(); let t4 = t3.d[5].get(); let n_ = t4 + 1.0; t3.d[5].set(n_);  };
        self.g_t_5816.set(self.g_s_5815.r().d[4].get());;
        if !same(self.g_s_5815.r().d[0].get(), self.g_pg_5835.get()) {
            self.g_s_5815.r().d[16].set(((if (((self.g_s_5815.r().d[0].get() >= 5.0) && (self.g_s_5815.r().d[0].get() <= 8.0)) && (self.g_pg_5835.get() < 2.0)) { 1 } else { 0 }) as f64));;
            self.g_s_5815.r().d[2].set(0.0);;
            self.g_s_5815.r().d[15].set(0.0);;
        }
        if (!same(self.g_s_5815.r().d[0].get(), self.g_pg_5835.get()) || !same(self.g_s_5815.r().d[1].get(), self.g_T3_5836.get())) {
            self.g_s_5815.r().d[3].set(0.0);;
        }
        { let t5 = self.g_s_5815.get(); let t6 = t5.d[2].get(); let t7 = (t6 + self.g_dt_5817.get()); t5.d[2].set(t7);  };
        { let t8 = self.g_s_5815.get(); let t9 = t8.d[3].get(); let t10 = (t9 + self.g_dt_5817.get()); t8.d[3].set(t10);  };
        { let t11 = self.g_s_5815.get(); let t12 = t11.d[15].get(); let t13 = (t12 + self.g_dt_5817.get()); t11.d[15].set(t13);  };
        self.g_s_5815.r().d[0].set(self.g_pg_5835.get());;
        self.g_s_5815.r().d[1].set(self.g_T3_5836.get());;
        i_6058 = 0;;
        'l1: while (i_6058 < 12) {
            { let t14 = (self.g_s_5815.r().v_.get()); let t15 = i_6058; let t16 = t14.get(t15); let t17 = (t16 + ((((if ((i_6058 as f64) == self.g_pg_5835.get()) { 1 } else { 0 }) as f64) - self.g_s_5815.r().v_.r().get(i_6058)) * (1.0 - m::exp(((-self.g_dt_5817.get()) * 0.27))))); t14.set(t15, t17);  };
            { let t18 = (self.g_s_5815.r().g_.get()); let t19 = i_6058; let t20 = t18.get(t19); let t21 = (t20 + ((self.g_s_5815.r().v_.r().get(i_6058) - self.g_s_5815.r().g_.r().get(i_6058)) * (1.0 - m::exp(((-self.g_dt_5817.get()) * 0.4))))); t18.set(t19, t21);  };
            { let t22 = (self.g_s_5815.r().r_.get()); let t23 = i_6058; let t24 = self.f_clamp_828_0((self.g_s_5815.r().r_.r().get(i_6058) + (if ((i_6058 as f64) == self.g_pg_5835.get()) { (if (self.g_s_5815.r().d[2].get() > 3.0) { (self.g_dt_5817.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5817.get()) / 8.0) })), 0, 1); t22.set(t23, t24); };
            i_6058 = i_6058 + 1;
        }
        self.g_w_5818.set(self.f_share_864(&self.g_s_5815.r().v_.get()));;
        self.g_g_5819.set(self.f_share_864(&self.g_s_5815.r().g_.get()));;
        self.g_r_5820.set(self.g_s_5815.r().r_.get());;
        i_2_8713 = 0;;
        'l2: while (i_2_8713 < 3) {
            { let t25 = (self.g_s_5815.r().hv_.get()); let t26 = i_2_8713; let t27 = self.f_clamp_828_0((self.g_s_5815.r().hv_.r().get(i_2_8713) + ((if ((i_2_8713 as f64) == self.g_T3_5836.get()) { self.g_dt_5817.get() } else { (-self.g_dt_5817.get()) }) / 10.0)), 0, 1); t25.set(t26, t27); };
            i_2_8713 = i_2_8713 + 1;
        }
        h_6064 = self.f_share_864(&self.g_s_5815.r().hv_.get());;
        self.g_wd_5822.set(h_6064.get(0));;
        self.g_wu_5823.set(h_6064.get(1));;
        self.g_wn_5824.set(h_6064.get(2));;
        self.g_P_5821.set(R::new(S19 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6065 = 0;;
        'l3: while (j_6065 < self.g_PN_5784.len()) {
            c0_6061 = { let a_ = { let a_ = 1e-7; c2_6063 = a_; a_ }; c1_6062 = a_; a_ };;
            i_3_8714 = 0;;
            'l4: while (i_3_8714 < 12) {
                if (self.g_w_5818.r().get(i_3_8714) > 0.0) {
                    u_6060 = 0;;
                    'l5: while (u_6060 < 3) {
                        if (h_6064.get(u_6060) > 0.0) {
                            a_6059 = (h_6064.get(u_6060) * self.g_w_5818.r().get(i_3_8714));;
                            o_2_8712 = self.g_PAL_5783.at(u_6060).at(i_3_8714).get(j_6065);;
                            c0_6061 = (c0_6061 + (o_2_8712[0] * a_6059));;
                            c1_6062 = (c1_6062 + (o_2_8712[1] * a_6059));;
                            c2_6063 = (c2_6063 + (o_2_8712[2] * a_6059));;
                        }
                        u_6060 = u_6060 + 1;
                    }
                }
                i_3_8714 = i_3_8714 + 1;
            }
            self.g_P_5821.r().ds(self.g_PN_5784.get(j_6065), Arr::<f64>::of(vec![c0_6061, c1_6062, c2_6063]));;
            j_6065 = j_6065 + 1;
        }
        self.g_ik_5827.set(self.g_P_5821.r().d[0].get());;
        self.g_low_5828.set(self.g_P_5821.r().d[1].get());;
        self.g_foam_5829.set(self.g_P_5821.r().d[2].get());;
        self.g_snow_5830.set(self.g_P_5821.r().d[3].get());;
        self.g_sunV_5825.set((self.g_wu_5823.get() * self.f_by_865(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.42, 0.0, 0.0, 1.0, 0.0, 0.45, 0.6, 0.25]))));;
        self.g_moonV_5826.set((self.g_wn_5824.get() * self.f_by_865(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        a_3_8721 = (if (self.g_s_5815.r().d[2].get() > 5.0) { 1 } else { 0 });;
        self.f_go_866_0(Sym(138), self.g_LVL_5847.getf(self.g_pg_5835.get()), ((a_3_8721 as f64) * 0.5));
        self.f_go_866_1(Sym(139), (if (self.g_pg_5835.get() == 9.0) { 1 } else { 0 }), ((a_3_8721 as f64) * 0.09));
        self.f_go_866_1(Sym(140), (if (self.g_pg_5835.get() == 8.0) { 1 } else { 0 }), ((a_3_8721 as f64) * 0.09));
        self.f_go_866_1(Sym(141), (if (self.g_pg_5835.get() == 7.0) { 1 } else { 0 }), ((a_3_8721 as f64) * 0.08));
        self.f_go_866_1(Sym(142), (if ((((self.g_pg_5835.get() == 5.0) || (self.g_pg_5835.get() == 6.0)) || (self.g_pg_5835.get() == 11.0)) || (self.g_pg_5835.get() == 8.0)) { 1 } else { 0 }), ((a_3_8721 as f64) * 0.1));
        self.g_lv_5831.set(self.g_s_5815.r().d[9].get());;
        a_4_8722 = (if (!dy_6066 || (((self.g_pg_5835.get() > 3.0) && (self.g_pg_5835.get() != 7.0)) && (self.g_pg_5835.get() != 9.0))) { 1 } else { 0 });;
        i_4_8715 = 0;;
        'l6: while (i_4_8715 < 3) {
            { let t28 = (self.g_s_5815.r().lamp_.get()); let t29 = i_4_8715; let t30 = t28.get(t29); let t31 = (t30 + self.f_clamp_828_1(((a_4_8722 as f64) - self.g_s_5815.r().lamp_.r().get(i_4_8715)), ((-0.35) * self.g_dt_5817.get()), ((if (self.g_s_5815.r().d[3].get() > (2.0 + ((i_4_8715 as f64) * 2.4))) { 0.5 } else { 0.0 }) * self.g_dt_5817.get()))); t28.set(t29, t31);  };
            i_4_8715 = i_4_8715 + 1;
        }
        self.f_go_866_1(Sym(143), a_4_8722, 0.12);
        { let t32 = self.g_s_5815.get(); let t33 = t32.d[19].get(); let t34 = (t33 + (self.g_dt_5817.get() * (((((((3.0 + (3.0 * self.g_g_5819.r().get(2))) + (2.0 * self.g_g_5819.r().get(5))) + (9.0 * self.g_g_5819.r().get(6))) + (7.0 * self.g_g_5819.r().get(11))) - (1.8 * self.g_g_5819.r().get(4))) - (1.9 * self.g_g_5819.r().get(10))) - (1.0 * self.g_g_5819.r().get(3))))); t32.d[19].set(t34);  };
        { let t35 = self.g_s_5815.get(); let t36 = t35.d[17].get(); let t37 = (t36 + (self.g_dt_5817.get() * ((0.8 + (3.0 * self.g_w_5818.r().get(2))) + (1.6 * self.g_w_5818.r().get(11))))); t35.d[17].set(t37);  };
        { let t38 = self.g_s_5815.get(); let t39 = t38.d[18].get(); let t40 = (t39 + (self.g_dt_5817.get() * 8.0)); t38.d[18].set(t40);  };
        self.f_go_866_0(Sym(89), (Arr::<f64>::of(vec![0.1, 0.16, 1.0, 0.1, 0.03, 0.2, 0.12, 0.25, 0.25, 0.08, 0.0, 1.25])).getf(self.g_pg_5835.get()), 0.11);
        { let t41 = self.g_s_5815.get(); let t42 = t41.d[20].get(); let t43 = (t42 + (self.g_dt_5817.get() * (0.8 + (1.7 * self.g_s_5815.r().d[21].get())))); t41.d[20].set(t43);  };
        if (self.g_s_5815.r().d[22].get() < -60.0) {
            { let t44 = self.g_s_5815.get(); let t45 = t44.d[23].get(); let t46 = (t45 - self.g_dt_5817.get()); t44.d[23].set(t46);  };
            if (self.g_s_5815.r().d[23].get() < 0.0) {
                self.g_s_5815.r().d[22].set(168.0);;
                { let t47 = self.g_s_5815.get(); let t48 = (2.2 + (self.f_hs_831_0(self.g_t_5816.get()) * 1.6)); t47.d[23].set(t48); };
            }
        } else {
            { let t49 = self.g_s_5815.get(); let t50 = t49.d[22].get(); let t51 = (t50 - (44.0 * self.g_dt_5817.get())); t49.d[22].set(t51);  };
        }
        sf_6067 = { let t52 = self.g_s_5815.r().sfr_.get(); if t52.some() { t52 } else { { let t53 = self.g_s_5815.get(); let t54 = self.f_make_595(&R::new(S20 { id_: Cell::new(Sym(144)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(42.0), top_: Cell::new(2.0), base_: Cell::new(23.0), ground_: Cell::new(40.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([10.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(145)) })); t53.sfr_.set(t54.clone()); t54 } } };
        let _ = self.f_step_599(&sf_6067, self.g_w_5818.r().get(10), self.g_t_5816.get());
        self.g_s_5815.r().d[27].set(sf_6067.flash_.get());;
        self.g_chop_5837.set(self.f_clamp_828_1((((((self.g_g_5819.r().get(2) * 0.75) + self.g_g_5819.r().get(11)) + (self.g_g_5819.r().get(6) * 0.55)) + (self.g_g_5819.r().get(7) * 0.25)) + (self.g_g_5819.r().get(5) * 0.12)), 0.0, 1.0));;
    }

    fn f_mx_832(&self, a_5908: &Arr<f64>, b_5909: &Arr<f64>, t_5910: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5908.get(0) + ((b_5909.get(0) - a_5908.get(0)) * t_5910)), (a_5908.get(1) + ((b_5909.get(1) - a_5908.get(1)) * t_5910)), (a_5908.get(2) + ((b_5909.get(2) - a_5908.get(2)) * t_5910))]);
    }

    fn f_rows_839(&self, st_5953: &Arr<R<S24>>) -> Arr<Arr<f64>> {
        let mut o_5954: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_5955: i64 = 0;
        let mut y_5956: i64 = 0;
        o_5954 = Arr::<Arr<f64>>::of(vec![]);
        i_5955 = 0;
        y_5956 = 0;;
        'l1: while (y_5956 < 64) {
            'l2: while ((i_5955 < (st_5953.len() - 2)) && ((y_5956 as f64) >= st_5953.at((i_5955 + 1))._0_.get())) {
                i_5955 = i_5955 + 1;
            }
            let _ = o_5954.clone().push(self.f_mx_832(&st_5953.at(i_5955)._1_.get(), &st_5953.at((i_5955 + 1))._1_.get(), self.f_clamp_828_1((((y_5956 as f64) - st_5953.at(i_5955)._0_.get()) / (st_5953.at((i_5955 + 1))._0_.get() - st_5953.at(i_5955)._0_.get())), 0.0, 1.0)));
            y_5956 = y_5956 + 1;
        }
        return o_5954.clone();
    }

    fn f_hs_831_1(&self, n_5907: i64) -> f64 {
        let mut n_2_8676: f64 = f64::NAN;
        n_2_8676 = (m::sin((((n_5907 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8676 - (i64f(m::floor(n_2_8676)) as f64));
    }

    fn f_q_834_0(&self, x_5913: i64, y_5914: i64, c_5915: &Arr<f64>, a_5916: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = x_5913;;
        y_2_8678 = y_5914;;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (a_5916.is_nan() || (a_5916 >= 1.0)) {
            l_g_fb_5.set(i_5917, c_5915.get(0));;
            l_g_fb_5.set((i_5917 + 1), c_5915.get(1));;
            l_g_fb_5.set((i_5917 + 2), c_5915.get(2));;
        } else {
            if (a_5916 > 0.0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915.get(0) - (l_g_fb_5.geti(i_5917) as f64)) * a_5916)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915.get(1) - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * a_5916)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915.get(2) - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * a_5916)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_sm_830_0(&self, p_5903: f64, a_5904: i64, b_5905: f64) -> f64 {
        let mut t_5906: f64 = f64::NAN;
        t_5906 = self.f_clamp_828_0(((p_5903 - (a_5904 as f64)) / (b_5905 - (a_5904 as f64))), 0, 1);
        return ((t_5906 * t_5906) * (3.0 - (2.0 * t_5906)));
    }

    fn f_glo_838_0(&self, cx_5942: i64, cy_5943: f64, r_5944: i64, c_5945: &Arr<f64>, a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: i64 = 0;
        let mut x_5949: i64 = 0;
        let mut y_5950: i64 = 0;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: i64 = 0;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: i64 = 0;
        let mut x_3_8693: i64 = 0;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = cx_5942;;
        cy_2_8689 = i64f(m::round(cy_5943));;
        g_5947 = self.g_GM_5779.get((r_5944 as f64));
        n_5948 = ((2 * r_5944) + 1);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new(((n_5948 * n_5948) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt((((x_5949 * x_5949) + (y_5950 * y_5950)) as f64)) / (r_5944 as f64))));;
                    g_5947.set(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1;
                }
                y_5950 = y_5950 + 1;
            }
        }
        y_3_8691 = 0.max((cy_2_8689 - r_5944));;
        'l3: while (y_3_8691 <= (64 - 1).min((cy_2_8689 + r_5944))) {
            x_3_8693 = 0.max((cx_2_8688 - r_5944));;
            'l4: while (x_3_8693 <= (128 - 1).min((cx_2_8688 + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.get(((((((y_3_8691 - cy_2_8689) + r_5944) * n_5948) + x_3_8693) - cx_2_8688) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128) + x_3_8693) * 3);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5945.get(0) * d_3_8695) * (1.0 - ((l_g_fb_5.geti(i_5952) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5952 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5945.get(1) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5952 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5945.get(2) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1;
            }
            y_3_8691 = y_3_8691 + 1;
        }
    }

    fn f_bar_835_0(&self, x_5918: i64, y_5919: i64, w_5920: i64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = x_5918;;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_dsc_837_0(&self, cx_5934: i64, cy_5935: i64, r_5936: f64, c_5937: &Arr<f64>, a_5938: f64) {
        let mut y_5939: i64 = 0;
        let mut h_5940: f64 = f64::NAN;
        let mut x_5941: i64 = 0;
        if (r_5936 < 1.2) {
            self.f_bar_835_0(cx_5934, cy_5935, 2, 2, &c_5937, a_5938);
            return;
        }
        y_5939 = i64f(m::ceil(((cy_5935 as f64) - r_5936)));
        'l1: while ((y_5939 as f64) <= ((cy_5935 as f64) + r_5936)) {
            h_5940 = m::sqrt(m::max(0.0, ((r_5936 * r_5936) - (((y_5939 - cy_5935) * (y_5939 - cy_5935)) as f64))));
            x_5941 = i64f(m::ceil(((cx_5934 as f64) - h_5940)));
            'l2: while ((x_5941 as f64) <= ((cx_5934 as f64) + h_5940)) {
                self.f_q_834_0(x_5941, y_5939, &c_5937, a_5938);
                x_5941 = x_5941 + 1;
            }
            y_5939 = y_5939 + 1;
        }
    }

    fn f_glo_838_1(&self, cx_5942: i64, cy_5943: i64, r_5944: i64, c_5945: &Arr<f64>, a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: i64 = 0;
        let mut x_5949: i64 = 0;
        let mut y_5950: i64 = 0;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: i64 = 0;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: i64 = 0;
        let mut x_3_8693: i64 = 0;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = cx_5942;;
        cy_2_8689 = cy_5943;;
        g_5947 = self.g_GM_5779.get((r_5944 as f64));
        n_5948 = ((2 * r_5944) + 1);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new(((n_5948 * n_5948) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt((((x_5949 * x_5949) + (y_5950 * y_5950)) as f64)) / (r_5944 as f64))));;
                    g_5947.set(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1;
                }
                y_5950 = y_5950 + 1;
            }
        }
        y_3_8691 = 0.max((cy_2_8689 - r_5944));;
        'l3: while (y_3_8691 <= (64 - 1).min((cy_2_8689 + r_5944))) {
            x_3_8693 = 0.max((cx_2_8688 - r_5944));;
            'l4: while (x_3_8693 <= (128 - 1).min((cx_2_8688 + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.get(((((((y_3_8691 - cy_2_8689) + r_5944) * n_5948) + x_3_8693) - cx_2_8688) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128) + x_3_8693) * 3);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5945.get(0) * d_3_8695) * (1.0 - ((l_g_fb_5.geti(i_5952) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5952 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5945.get(1) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5952 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5945.get(2) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1;
            }
            y_3_8691 = y_3_8691 + 1;
        }
    }

    fn f_q_834_1(&self, x_5913: i64, y_5914: i64, c_5915: [f64; 3], a_5916: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = x_5913;;
        y_2_8678 = y_5914;;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (a_5916.is_nan() || (a_5916 >= 1.0)) {
            l_g_fb_5.set(i_5917, c_5915[0]);;
            l_g_fb_5.set((i_5917 + 1), c_5915[1]);;
            l_g_fb_5.set((i_5917 + 2), c_5915[2]);;
        } else {
            if (a_5916 > 0.0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915[0] - (l_g_fb_5.geti(i_5917) as f64)) * a_5916)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915[1] - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * a_5916)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915[2] - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * a_5916)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_bar_835_1(&self, x_5918: i64, y_5919: i64, w_5920: i64, h_5921: i64, c_5922: [f64; 3], a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = x_5918;;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_1((x_2_8679 + i_5925), (y_2_8680 + j_5924), c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_dsc_837_1(&self, cx_5934: i64, cy_5935: i64, r_5936: f64, c_5937: [f64; 3], a_5938: f64) {
        let mut y_5939: i64 = 0;
        let mut h_5940: f64 = f64::NAN;
        let mut x_5941: i64 = 0;
        if (r_5936 < 1.2) {
            self.f_bar_835_1(cx_5934, cy_5935, 2, 2, c_5937, a_5938);
            return;
        }
        y_5939 = i64f(m::ceil(((cy_5935 as f64) - r_5936)));
        'l1: while ((y_5939 as f64) <= ((cy_5935 as f64) + r_5936)) {
            h_5940 = m::sqrt(m::max(0.0, ((r_5936 * r_5936) - (((y_5939 - cy_5935) * (y_5939 - cy_5935)) as f64))));
            x_5941 = i64f(m::ceil(((cx_5934 as f64) - h_5940)));
            'l2: while ((x_5941 as f64) <= ((cx_5934 as f64) + h_5940)) {
                self.f_q_834_1(x_5941, y_5939, c_5937, a_5938);
                x_5941 = x_5941 + 1;
            }
            y_5939 = y_5939 + 1;
        }
    }

    fn f_sky_870(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6070: i64 = 0;
        let mut x_6071: i64 = 0;
        let mut i_6072: i64 = 0;
        let mut u_6073: Arr<f64> = <Arr<f64>>::u();
        let mut i3_6074: i64 = 0;
        let mut a_6075: f64 = f64::NAN;
        let mut y_2_8723: i64 = 0;
        let mut y_3_8724: i64 = 0;
        let mut x_3_8728: i64 = 0;
        let mut a_2_8729: f64 = f64::NAN;
        self.g_bg_5832.set(self.f_rows_839(&Arr::<R<S24>>::of(vec![R::new(S24 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5821.r().d[4].get()) }), R::new(S24 { _0_: Cell::new(11.0), _1_: JC::new(self.g_P_5821.r().d[5].get()) }), R::new(S24 { _0_: Cell::new(21.0), _1_: JC::new(self.g_P_5821.r().d[6].get()) }), R::new(S24 { _0_: Cell::new(31.0), _1_: JC::new(self.g_P_5821.r().d[7].get()) }), R::new(S24 { _0_: Cell::new(41.0), _1_: JC::new(self.g_P_5821.r().d[8].get()) })])));;
        y_6070 = 0;;
        'l1: while (y_6070 < 44) {
            u_6073 = self.g_bg_5832.r().get(y_6070);; i3_6074 = ((y_6070 * 128) * 3);; x_6071 = (i3_6074 + (128 * 3));;
            'l2: while (i3_6074 < x_6071) {
                l_g_fb_5.set(i3_6074, u_6073.get(0));;
                l_g_fb_5.set((i3_6074 + 1), u_6073.get(1));;
                l_g_fb_5.set((i3_6074 + 2), u_6073.get(2));;
                i3_6074 = (i3_6074 + 3);;
            }
            y_6070 = y_6070 + 1;
        }
        a_6075 = (self.g_wn_5824.get() * self.f_by_865(&Arr::<f64>::of(vec![1.0, 0.6, 0.9, 0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.0, 0.25, 0.0])));;
        if (a_6075 > 0.03) {
            i_6072 = 0;;
            'l3: while (i_6072 < 34) {
                x_3_8728 = i64f(m::floor((self.f_hs_831_0(((i_6072 as f64) * 3.1)) * 110.0)));;
                y_2_8723 = i64f(m::floor((self.f_hs_831_0(((i_6072 as f64) * 7.7)) * 27.0)));;
                if ((((x_3_8728 - 79) * (x_3_8728 - 79)) + ((y_2_8723 - 7) * (y_2_8723 - 7))) > 90) {
                    self.f_q_834_0(x_3_8728, y_2_8723, &self.g_P_5821.r().d[3].get(), ((a_6075 * (0.35 + (0.4 * self.f_hs_831_1(i_6072)))) * (0.85 + (0.15 * m::sin(((self.g_t_5816.get() * 0.7) + ((i_6072 * 2) as f64)))))));
                }
                i_6072 = i_6072 + 1;
            }
        }
        { let t0 = self.g_s_5815.get(); let t1 = t0.d[6].get(); let t2 = (t1 + (self.f_clamp_828_0(((vgf(&([-20.0, 28.0, 48.0]), self.g_T3_5836.get()) - self.g_s_5815.r().d[6].get()) * 0.5), (-6), 6) * self.g_dt_5817.get())); t0.d[6].set(t2);  };
        { let t3 = self.g_s_5815.get(); let t4 = t3.d[7].get(); let t5 = (t4 + (self.f_clamp_828_0(((vgf(&([-14.0, -14.0, 7.0]), self.g_T3_5836.get()) - self.g_s_5815.r().d[7].get()) * 0.5), (-4), 4) * self.g_dt_5817.get())); t3.d[7].set(t5);  };
        if (((self.g_sunV_5825.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5815.r().d[6].get() < 46.0)) {
            a_2_8729 = m::min(1.0, ((self.g_sunV_5825.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))) * 1.3));;
            self.f_glo_838_0(12, self.g_s_5815.r().d[6].get(), 40, &self.g_low_5828.get(), (0.42 * a_2_8729));
            self.f_dsc_837_0(12, i64f(m::round(self.g_s_5815.r().d[6].get())), 7.6, &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 120.0, 50.0]), 0.35), (0.6 * a_2_8729));
            self.f_dsc_837_0(12, i64f(m::round(self.g_s_5815.r().d[6].get())), 5.7, &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), 0.6), a_2_8729);
        }
        if (((self.g_moonV_5826.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5815.r().d[7].get() > -8.0)) {
            y_3_8724 = i64f(m::round(self.g_s_5815.r().d[7].get()));;
            self.f_glo_838_1(79, y_3_8724, 26, &self.g_P_5821.r().d[8].get(), (0.4 * (self.g_moonV_5826.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5)))));
            self.f_dsc_837_1(79, y_3_8724, 5.4, [250.0, 244.0, 222.0], m::min(1.0, ((self.g_moonV_5826.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))) * 1.6)));
            self.f_bar_835_1((79 - 2), (y_3_8724 - 2), 2, 1, [220.0, 214.0, 202.0], (self.g_moonV_5826.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))));
            self.f_bar_835_1((79 + 1), (y_3_8724 + 1), 2, 2, [224.0, 218.0, 206.0], (self.g_moonV_5826.get() * (1.0 - self.f_sm_830_0(self.g_w_5818.r().get(10), 0, 0.5))));
        }
    }

    fn f_mod_833(&self, a_5911: f64, b_5912: i64) -> f64 {
        return (((a_5911 % (b_5912 as f64)) + (b_5912 as f64)) % (b_5912 as f64));
    }

    fn f_bar_835_2(&self, x_5918: f64, y_5919: i64, w_5920: i64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_sm_830_1(&self, p_5903: f64, a_5904: f64, b_5905: f64) -> f64 {
        let mut t_5906: f64 = f64::NAN;
        t_5906 = self.f_clamp_828_0(((p_5903 - a_5904) / (b_5905 - a_5904)), 0, 1);
        return ((t_5906 * t_5906) * (3.0 - (2.0 * t_5906)));
    }

    fn f_q_834_2(&self, x_5913: i64, y_5914: i64, c_5915: &Arr<f64>, a_5916: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = x_5913;;
        y_2_8678 = y_5914;;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (false || (a_5916 >= 1)) {
            l_g_fb_5.set(i_5917, c_5915.get(0));;
            l_g_fb_5.set((i_5917 + 1), c_5915.get(1));;
            l_g_fb_5.set((i_5917 + 2), c_5915.get(2));;
        } else {
            if (a_5916 > 0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915.get(0) - (l_g_fb_5.geti(i_5917) as f64)) * (a_5916 as f64))); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915.get(1) - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * (a_5916 as f64))); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915.get(2) - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * (a_5916 as f64))); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_stamp_871(&self, A_6077: &Arr<Sym>, X_6078: f64, Y_6079: i64, K_6080: &Arr<Arr<f64>>) {
        let mut j_6081: i64 = 0;
        let mut i_6082: i64 = 0;
        let mut c_6083: f64 = f64::NAN;
        let mut o_6084: Sym = Sym(0);
        let mut X_2_8731: i64 = 0;
        let mut Y_2_8732: i64 = 0;
        X_2_8731 = i64f(m::round(X_6078));;
        Y_2_8732 = Y_6079;;
        j_6081 = 0;;
        'l1: while (j_6081 < A_6077.len()) {
            o_6084 = A_6077.get(j_6081);;
            i_6082 = 0;;
            'l2: while (i_6082 < self.st.len(o_6084)) {
                c_6083 = self.st.code_at(o_6084, (i_6082 as f64));;
                if (c_6083 != 46.0) {
                    self.f_q_834_2((X_2_8731 + i_6082), (Y_2_8732 + j_6081), &K_6080.getf((c_6083 - 97.0)), 1);
                }
                i_6082 = i_6082 + 1;
            }
            j_6081 = j_6081 + 1;
        }
    }

    fn f_q_834_3(&self, x_5913: f64, y_5914: f64, c_5915: &Arr<f64>, a_5916: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = i64f(m::floor(x_5913));;
        y_2_8678 = i64f(m::floor(y_5914));;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (a_5916.is_nan() || (a_5916 >= 1.0)) {
            l_g_fb_5.set(i_5917, c_5915.get(0));;
            l_g_fb_5.set((i_5917 + 1), c_5915.get(1));;
            l_g_fb_5.set((i_5917 + 2), c_5915.get(2));;
        } else {
            if (a_5916 > 0.0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915.get(0) - (l_g_fb_5.geti(i_5917) as f64)) * a_5916)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915.get(1) - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * a_5916)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915.get(2) - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * a_5916)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_bar_835_3(&self, x_5918: f64, y_5919: f64, w_5920: i64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_sm_830_2(&self, p_5903: i64, a_5904: i64, b_5905: i64) -> f64 {
        let mut t_5906: f64 = f64::NAN;
        t_5906 = self.f_clamp_828_0((((p_5903 - a_5904) as f64) / ((b_5905 - a_5904) as f64)), 0, 1);
        return ((t_5906 * t_5906) * (3.0 - (2.0 * t_5906)));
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
        let mut u_2_7746: f64 = f64::NAN;
        let mut u_4_7748: f64 = f64::NAN;
        let mut n_2_7750: i64 = 0;
        let mut n_3_7751: i64 = 0;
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
                n_2_7750 = 0;;
                'l3: while (n_2_7750 < 3) {
                    c_3885.set(((i_3886 * 3) + n_2_7750), (((vg(&self.g_RAMP_3711.at(0).at(i_3886), n_2_7750) * hw_3882[0]) + (vg(&self.g_RAMP_3711.at(1).at(i_3886), n_2_7750) * hw_3882[1])) + (vg(&self.g_RAMP_3711.at(2).at(i_3886), n_2_7750) * hw_3882[2])));;
                    n_2_7750 = n_2_7750 + 1;
                }
                if sky_3883.clone().some() {
                    a_3890 = sky_3883.get(0);;
                    b_3891 = sky_3883.get((sky_3883.len() - 1));;
                    f_3881.q_.r().set(0, c_3885.get((i_3886 * 3)));;
                    f_3881.q_.r().set(1, c_3885.get(((i_3886 * 3) + 1)));;
                    f_3881.q_.r().set(2, c_3885.get(((i_3886 * 3) + 2)));;
                    u_2_7746 = ((i_3886 as f64) / 7.0);;
                    g_3893 = (self.f_lum_601(&f_3881.q_.get()) / ((self.f_lum_601(&a_3890) * (1.0 - u_2_7746)) + (self.f_lum_601(&b_3891) * u_2_7746)));;
                    n_3_7751 = 0;;
                    'l4: while (n_3_7751 < 3) {
                        s_3892 = m::min(255.0, (((a_3890.get(n_3_7751) * (1.0 - u_2_7746)) + (b_3891.get(n_3_7751) * u_2_7746)) * g_3893));;
                        { let t0 = ((i_3886 * 3) + n_3_7751); let t1 = c_3885.get(t0); let t2 = (t1 + ((s_3892 - c_3885.get(((i_3886 * 3) + n_3_7751))) * f_3881.tint_.get())); c_3885.set(t0, t2);  };
                        n_3_7751 = n_3_7751 + 1;
                    }
                }
            }
            i_3886 = i_3886 + 1;
        }
        'l5: while (i_3886 < 11) {
            u_4_7748 = vg(&([0.5, 0.85, 1.0]), (i_3886 - 8));;
            c_3885.set((i_3886 * 3), (c_3885.get(21) + ((255.0 - c_3885.get(21)) * u_4_7748)));;
            c_3885.set(((i_3886 * 3) + 1), (c_3885.get(22) + ((251.0 - c_3885.get(22)) * u_4_7748)));;
            c_3885.set(((i_3886 * 3) + 2), (c_3885.get(23) + (((240.0 + (14.0 * hw_3882[2])) - c_3885.get(23)) * u_4_7748)));;
            i_3886 = i_3886 + 1;
        }
    }

    fn f_boil_600(&self, f_3847: &R<S18>, hw_3848: [f64; 3]) {
        let mut m_3849: R<S21> = <R<S21>>::u();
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
        let mut q_2_7733: f64 = f64::NAN;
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
                    q_2_7733 = (((j_3864 as f64) * s_3852) + (i_3863 as f64));;
                    a_3867 = ((A_3853.getf(q_2_7733) * (1.0 - u_3865)) * (1.0 - v_3866));;
                    b_3868 = ((A_3853.getf((q_2_7733 + 1.0)) * u_3865) * (1.0 - v_3866));;
                    c_3869 = ((A_3853.getf((q_2_7733 + s_3852)) * (1.0 - u_3865)) * v_3866);;
                    d_3870 = ((A_3853.getf(((q_2_7733 + s_3852) + 1.0)) * u_3865) * v_3866);;
                    e_3871 = (((a_3867 + b_3868) + c_3869) + d_3870);;
                    if (e_3871 < 0.05) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    m_3849.a_.r().setf(p_3859, (if (e_3871 > 0.72) { 1.0 } else { ((e_3871 - 0.05) * 1.49) }));;
                    m_3849.t_.r().setf(p_3859, (((((((H_3854.getf(q_2_7733) * a_3867) + (H_3854.getf((q_2_7733 + 1.0)) * b_3868)) + (H_3854.getf((q_2_7733 + s_3852)) * c_3869)) + (H_3854.getf(((q_2_7733 + s_3852) + 1.0)) * d_3870)) * hd_3878) + (((((U_3855.getf(q_2_7733) * a_3867) + (U_3855.getf((q_2_7733 + 1.0)) * b_3868)) + (U_3855.getf((q_2_7733 + s_3852)) * c_3869)) + (U_3855.getf(((q_2_7733 + s_3852) + 1.0)) * d_3870)) * hu_3877)) / e_3871));;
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
        let mut m_3902: R<S21> = <R<S21>>::u();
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
        let mut m_3924: R<S21> = <R<S21>>::u();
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
        let mut lean_2_7769: f64 = f64::NAN;
        let mut run_2_7770: i64 = 0;
        let mut x_3_7772: i64 = 0;
        let mut k_3_7774: i64 = 0;
        let mut k_4_7775: f64 = f64::NAN;
        let mut k_5_7776: i64 = 0;
        let mut k_6_7777: i64 = 0;
        let mut k_7_7778: i64 = 0;
        let mut y0_3_7780: f64 = f64::NAN;
        let mut g_3_7782: f64 = f64::NAN;
        let mut n_3_7784: f64 = f64::NAN;
        let mut y_3_7787: f64 = f64::NAN;
        let mut y_4_7788: i64 = 0;
        let mut v_3_7790: f64 = f64::NAN;
        let mut v_4_7791: f64 = f64::NAN;
        let mut xx_2_7792: f64 = f64::NAN;
        let mut d_2_7793: i64 = 0;
        let mut i_3_7795: i64 = 0;
        let mut bn_3_7797: i64 = 0;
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
        x_3_7772 = best_3944;;
        k_3_7774 = (x_3_7772 - X_3920);;
        y0_3_7780 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3_7774) as f64));;
        g_3_7782 = self.f_gnd_603_0(&f_3919, x_3_7772);;
        f_3919.bx_.set((x_3_7772 as f64));;
        f_3919.by_.set(y0_3_7780);;
        n_3_7784 = (g_3_7782 - y0_3_7780);;
        lean_2_7769 = ((self.f_R_607(sd_3925, &r_3936) - 0.5) * 0.7);;
        v_3_7790 = 0.0;;
        run_2_7770 = 0;;
        xx_3946 = (x_3_7772 as f64);;
        d_3933 = (if (self.f_R_607(sd_3925, &r_3936) < 0.5) { (-1) } else { 1 });;
        y_3_7787 = (y0_3_7780 - 3.0);;
        'l3: while (y_3_7787 < g_3_7782) {
            if ({ let o_ = run_2_7770; run_2_7770 = o_ - 1; o_ } <= 0) {
                d_3933 = (if (m::abs((xx_3946 - (x_3_7772 as f64))) > (3.0 + (n_3_7784 * 0.2))) { (if (xx_3946 > (x_3_7772 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3925, &r_3936) < 0.72) { (-d_3933) } else { d_3933 }) });;
                k_4_7775 = self.f_R_607(sd_3925, &r_3936);;
                v_3_7790 = (((d_3933 as f64) * (if (k_4_7775 < 0.3) { 0.2 } else { (if (k_4_7775 < 0.65) { 0.5 } else { (if (k_4_7775 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7769);;
                run_2_7770 = (if ((v_3_7790 * v_3_7790) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 3.6)))) });;
            }
            i_3926 = i64f(m::round(xx_3946));;
            xx_3946 = self.f_cl_590_0((xx_3946 + v_3_7790), (f_3919.x0_.get() + 1.0), (f_3919.x1_.get() - 2.0));;
            k_5_7776 = i64f(m::round(xx_3946));;
            self.f_put_606(i_3926, y_3_7787, (if (y_3_7787 < y0_3_7780) { (0.35 + (0.2 * ((y_3_7787 - y0_3_7780) + 3.0))) } else { 1.0 }), &f_3919);
            if ((k_5_7776 - i_3926).abs() > 1) {
                bn_3937 = (i_3926 + (if (k_5_7776 > i_3926) { 1 } else { (-1) }));;
                'l4: while (bn_3937 != k_5_7776) {
                    self.f_put_606(bn_3937, y_3_7787, (if (y_3_7787 < y0_3_7780) { 0.4 } else { 1.0 }), &f_3919);
                    bn_3937 = (bn_3937 + (if (k_5_7776 > i_3926) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3942.push([(i_3926 as f64), y_3_7787, v_3_7790]);
            y_3_7787 = y_3_7787 + 1.0;
        }
        bn_3_7797 = (if (n_3_7784 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 2.99)))) });;
        i_3_7795 = 0;;
        'l5: while (i_3_7795 < bn_3_7797) {
            'c5: {
                k_6_7777 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7795 as f64) + (self.f_R_607(sd_3925, &r_3936) * 0.8))) / (bn_3_7797 as f64))) * n_3_7784))));;
                if (k_6_7777 >= (S_3942.len() - 2)) {
                    break 'c5;
                }
                bx_3938 = S_3942.at(k_6_7777)[0];;
                by_3939 = S_3942.at(k_6_7777)[1];;
                d_2_7793 = (if ((i_3_7795 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3925, 3) < 0.5) {
                    d_2_7793 = (-d_2_7793);;
                }
                len_3940 = m::min(((g_3_7782 - 1.0) - by_3939), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3925, &r_3936))) * n_3_7784)))) as f64));;
                v_4_7791 = ((d_2_7793 as f64) * (0.8 + (self.f_R_607(sd_3925, &r_3936) * 0.7)));;
                xx_2_7792 = (bx_3938 + (d_2_7793 as f64));;
                y_4_7788 = 1;;
                'l6: while ((y_4_7788 as f64) <= len_3940) {
                    self.f_put_606(i64f(m::round(xx_2_7792)), (by_3939 + (y_4_7788 as f64)), (0.72 - ((0.5 * (y_4_7788 as f64)) / len_3940)), &f_3919);
                    k_7_7778 = i64f(m::round(xx_2_7792));;
                    xx_2_7792 = (xx_2_7792 + (v_4_7791 * (0.45 + (1.0 * self.f_R_607(sd_3925, &r_3936)))));;
                    if ((((i64f(m::round(xx_2_7792)) - k_7_7778)).abs() > 1) && ((y_4_7788 as f64) < len_3940)) {
                        self.f_put_606((k_7_7778 + d_2_7793), (by_3939 + (y_4_7788 as f64)), (0.66 - ((0.5 * (y_4_7788 as f64)) / len_3940)), &f_3919);
                    }
                    y_4_7788 = y_4_7788 + 1;
                }
            }
            i_3_7795 = i_3_7795 + 1;
        }
    }

    fn f_dot_609(&self, x_3973: i64, y_3974: i64, r_3975: f64, g_3976: f64, bl_3977: f64, a_3978: f64, f_3953: &R<S18>, bh_3956: f64, mask_3959: &Arr<f64>, bw_3955: f64, buf_3954: &Ta<u8>) {
        let mut j_6497: f64 = f64::NAN;
        if ((((((x_3973 as f64) < f_3953.x0_.get()) || ((x_3973 as f64) >= f_3953.x1_.get())) || ((y_3974 as f64) < f_3953.y0_.get())) || ((y_3974 as f64) >= bh_3956)) || (mask_3959.clone().some() && !tr(mask_3959.getf((((y_3974 as f64) * bw_3955) + (x_3973 as f64)))))) {
            return;
        }
        j_6497 = ((((y_3974 as f64) * bw_3955) + (x_3973 as f64)) * 3.0);;
        { let t0 = j_6497; let t1 = buf_3954.getif(t0); let t2 = ((t1 as f64) + ((r_3975 - (buf_3954.getif(j_6497) as f64)) * a_3978)); buf_3954.setf(t0, t2);  };
        { let t3 = (j_6497 + 1.0); let t4 = buf_3954.getif(t3); let t5 = ((t4 as f64) + ((g_3976 - (buf_3954.getif((j_6497 + 1.0)) as f64)) * a_3978)); buf_3954.setf(t3, t5);  };
        { let t6 = (j_6497 + 2.0); let t7 = buf_3954.getif(t6); let t8 = ((t7 as f64) + ((bl_3977 - (buf_3954.getif((j_6497 + 2.0)) as f64)) * a_3978)); buf_3954.setf(t6, t8);  };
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
        let mut q_2_7805: f64 = f64::NAN;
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
                    q_2_7805 = self.f_cl_590_1(((b_3966 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3961, y_3962, (hr_3968 + ((255.0 - hr_3968) * q_2_7805)), ((hg_3969 as f64) + (((254 - hg_3969) as f64) * q_2_7805)), (hb_3970 + ((246.0 - hb_3970) * q_2_7805)), (core_3967 * a_3963), &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                }
                i_3960 = i_3960 + 1;
            }
            k_3965 = k_3965 + 1;
        }
    }

    fn f_draw_610(&self, f_3979: &R<S18>, buf_3980: &Ta<u8>, bw_3981: f64, bh_3982: f64, hw_3983: [f64; 3], sky_3984: &Arr<Arr<f64>>, tones_3985: &Arr<[f64; 3]>, mask_3986: &Arr<f64>) {
        let mut m_3987: R<S21> = <R<S21>>::u();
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
        let mut E_4010: R<S22> = <R<S22>>::u();
        let mut L_4011: f64 = f64::NAN;
        let mut M_4012: f64 = f64::NAN;
        let mut R_4013: f64 = f64::NAN;
        let mut lv_4014: f64 = f64::NAN;
        let mut hz_4015: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7807: f64 = f64::NAN;
        let mut R_2_7808: f64 = f64::NAN;
        let mut x_3_7811: f64 = f64::NAN;
        let mut x_4_7812: f64 = f64::NAN;
        let mut v_3_7814: f64 = f64::NAN;
        let mut v_4_7815: f64 = f64::NAN;
        let mut v_5_7816: f64 = f64::NAN;
        let mut v_6_7817: f64 = f64::NAN;
        let mut v_7_7818: f64 = f64::NAN;
        let mut v_8_7819: f64 = f64::NAN;
        let mut y_3_7821: f64 = f64::NAN;
        let mut y_4_7822: f64 = f64::NAN;
        let mut E_2_7824: R<S22> = <R<S22>>::u();
        let mut q_2_7825: f64 = f64::NAN;
        let mut p_3_7827: f64 = f64::NAN;
        let mut j_3_7830: f64 = f64::NAN;
        let mut i_3_7834: f64 = f64::NAN;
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
            R_2_7808 = ((10.0 * m_3987.sy_.get()) + 1.5);;
            y_3994 = 0;;
            'l2: while ((y_3994 as f64) < h_3990) {
                v_3_7814 = ((((y_3994 as f64) + Y_3992) - f_3979.fy_.get()) / R_2_7808);;
                if (v_3_7814 > 0.0) {
                    v_3_7814 = (v_3_7814 * 1.15);;
                }
                m_3987.gy_.r().set(y_3994, m::exp(((-v_3_7814) * v_3_7814)));;
                y_3994 = y_3994 + 1;
            }
        } else {
            F_4007 = 0.0;;
        }
        xa_4005 = m::max((-L_4011), (f_3979.x0_.get() - (X_3991 as f64)));;
        xb_4006 = m::min((w_3989 + M_4012), (f_3979.x1_.get() - (X_3991 as f64)));;
        y_3_7821 = m::max(0.0, (f_3979.y0_.get() - Y_3992));;
        'l3: while (((y_3_7821 < h_3990) && ((y_3_7821 + Y_3992) < f_3979.y1_.get())) && ((y_3_7821 + Y_3992) < bh_3982)) {
            H_4004 = (if hz_4015.clone().some() { (f_3979.haze_.get() * self.f_cl_590_1(((y_3_7821 - (20.0 * m_3987.sy_.get())) / (14.0 * m_3987.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7811 = xa_4005;;
            'l4: while (x_3_7811 < xb_4006) {
                'c4: {
                    e_2_7807 = 0.0;;
                    if ((x_3_7811 < 0.0) || (x_3_7811 >= w_3989)) {
                        E_4010 = m_3987.en_.r().get((if (x_3_7811 < 0.0) { 0 } else { 1 }));;
                        q_4002 = (if (x_3_7811 < 0.0) { (((y_3_7821 * L_4011) - 1.0) - x_3_7811) } else { (((y_3_7821 * M_4012) + x_3_7811) - w_3989) });;
                        if (E_4010.k_.r().getf(q_4002) == 0.0) {
                            break 'c4;
                        }
                        p_3995 = (E_4010.p_.r().getif(q_4002) as f64);;
                        a_3996 = (m_3987.a_.r().getf(p_3995) * E_4010.k_.r().getf(q_4002));;
                        e_2_7807 = E_4010.m_.r().getf((if (x_3_7811 < 0.0) { (-1.0 - x_3_7811) } else { (x_3_7811 - w_3989) }));;
                    } else {
                        p_3995 = ((y_3_7821 * w_3989) + x_3_7811);;
                        a_3996 = m_3987.a_.r().getf(p_3995);;
                        if (Z_4009 > 0.0) {
                            a_3996 = (a_3996 * (1.0 - (Z_4009 * m_3987.F_.r().getf(p_3995))));;
                            if (x_3_7811 < 3.0) {
                                p_3995 = (p_3995 + (3.0 - x_3_7811));;
                            } else {
                                if (x_3_7811 > (w_3989 - 4.0)) {
                                    p_3995 = (p_3995 - ((x_3_7811 - w_3989) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3996 == 0.0) {
                        break 'c4;
                    }
                    j_4000 = ((((y_3_7821 + Y_3992) * bw_3981) + x_3_7811) + (X_3991 as f64));;
                    if (mask_3986.clone().some() && !tr(mask_3986.getf(j_4000))) {
                        break 'c4;
                    }
                    v_4_7815 = (m_3987.t_.r().getf(p_3995) * 7.4);;
                    if (e_2_7807 != 0.0) {
                        v_4_7815 = (v_4_7815 + ((E_4010.v_.r().getf(q_4002) - v_4_7815) * e_2_7807));;
                    }
                    g_3998 = 0.0;;
                    if (F_4007 > 0.0) {
                        g_3998 = (m_3987.gx_.r().getf((x_3_7811 + 50.0)) * m_3987.gy_.r().getf(y_3_7821));;
                        v_4_7815 = (v_4_7815 + ((F_4007 * ((g_3998 * (2.1 + (0.5 * v_4_7815))) + 0.45)) * (if tr(lv_4014) { 0.55 } else { 1.0 })));;
                        g_3998 = (g_3998 * (F_4007 * 0.35));;
                    }
                    if tr(lv_4014) {
                        if (a_3996 < 0.5) {
                            break 'c4;
                        }
                        a_3996 = 1.0;;
                        v_5_7816 = ((((i64f(m::floor(((v_4_7815 / 8.0) * lv_4014))) as f64) + 0.5) / lv_4014) * 7.99);;
                        if ((v_5_7816 > 7.99) && (F_4007 == 0.0)) {
                            v_5_7816 = 7.99;;
                        }
                        k_4001 = (v_5_7816 - ((i32f(v_5_7816) | i32i(0)) as f64));;
                        i_3999 = (i32f(v_5_7816) | i32i(0));;
                    } else {
                        i_3999 = (i32f(v_4_7815) | i32i(0));;
                        v_4_7815 = (v_4_7815 - (i_3999 as f64));;
                        k_4001 = (if (i_3999 > 6) { v_4_7815 } else { (if (v_4_7815 > 0.68) { ((v_4_7815 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7817 = (c_3988.getf(q_4002) + ((c_3988.getf((q_4002 + 3.0)) - c_3988.getf(q_4002)) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_6_7817 = (v_6_7817 + ((hz_4015.get(0) - v_6_7817) * n_4003));;
                    }
                    { let t0 = j_4000; let t1 = buf_3980.getif(t0); let t2 = ((t1 as f64) + ((v_6_7817 - (buf_3980.getif(j_4000) as f64)) * a_3996)); buf_3980.setf(t0, t2);  };
                    v_7_7818 = (c_3988.getf((q_4002 + 1.0)) + ((c_3988.getf((q_4002 + 4.0)) - c_3988.getf((q_4002 + 1.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_7_7818 = (v_7_7818 + ((hz_4015.get(1) - v_7_7818) * n_4003));;
                    }
                    { let t3 = (j_4000 + 1.0); let t4 = buf_3980.getif(t3); let t5 = ((t4 as f64) + ((v_7_7818 - (buf_3980.getif((j_4000 + 1.0)) as f64)) * a_3996)); buf_3980.setf(t3, t5);  };
                    v_8_7819 = (c_3988.getf((q_4002 + 2.0)) + ((c_3988.getf((q_4002 + 5.0)) - c_3988.getf((q_4002 + 2.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_8_7819 = (v_8_7819 + ((hz_4015.get(2) - v_8_7819) * n_4003));;
                    }
                    { let t6 = (j_4000 + 2.0); let t7 = buf_3980.getif(t6); let t8 = ((t7 as f64) + ((v_8_7819 - (buf_3980.getif((j_4000 + 2.0)) as f64)) * a_3996)); buf_3980.setf(t6, t8);  };
                }
                x_3_7811 = x_3_7811 + 1.0;
            }
            y_3_7821 = y_3_7821 + 1.0;
        }
        if ((m_3987.c_.get() == 2.0) && (Y_3992 > f_3979.y0_.get())) {
            y_4_7822 = f_3979.y0_.get();;
            'l5: while (y_4_7822 < Y_3992) {
                x_4_7812 = f_3979.x0_.get();;
                'l6: while (x_4_7812 < f_3979.x1_.get()) {
                    'c6: {
                        p_3_7827 = (x_4_7812 - (X_3991 as f64));;
                        if ((p_3_7827 < (-L_4011)) || (p_3_7827 >= (w_3989 + M_4012))) {
                            break 'c6;
                        }
                        if ((p_3_7827 < 0.0) || (p_3_7827 >= w_3989)) {
                            E_2_7824 = m_3987.en_.r().get((if (p_3_7827 < 0.0) { 0 } else { 1 }));;
                            q_2_7825 = (if (p_3_7827 < 0.0) { (-1.0 - p_3_7827) } else { (p_3_7827 - w_3989) });;
                            if ((E_2_7824.k_.r().getf(q_2_7825) * m_3987.a_.r().get(E_2_7824.p_.r().getif(q_2_7825))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3987.a_.r().getf(p_3_7827) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7830 = (((y_4_7822 * bw_3981) + x_4_7812) * 3.0);;
                        if (mask_3986.clone().some() && !tr(mask_3986.getf((j_3_7830 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7834 = (((Y_3992 * bw_3981) + x_4_7812) * 3.0);;
                        buf_3980.setif(j_3_7830, buf_3980.getif(i_3_7834));;
                        buf_3980.setif((j_3_7830 + 1.0), buf_3980.getif((i_3_7834 + 1.0)));;
                        buf_3980.setif((j_3_7830 + 2.0), buf_3980.getif((i_3_7834 + 2.0)));;
                    }
                    x_4_7812 = x_4_7812 + 1.0;
                }
                y_4_7822 = y_4_7822 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3713.getf(f_3979.bs_.get())) && (f_3979.ub_.get() < 0.3)) && !same(f_3979.bid_.get(), f_3979.nb_.get())) {
            self.f_forge_605(&f_3979, X_3991, bw_3981, bh_3982, &mask_3986);
        }
        if (f_3979.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, hw_3983, &mask_3986);
        }
    }

    fn f_thunder_873(&self) {
        let mut K_6097: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6098: i64 = 0;
        let mut m_6099: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        K_6097 = Arr::<[f64; 3]>::of(vec![]);
        i_6098 = 0;;
        'l1: while (i_6098 < 5) {
            m_6099 = self.g_TC_5811.get(i_6098);;
            let _ = K_6097.push([(((m_6099.at(0)[0] * self.g_wd_5822.get()) + (m_6099.at(1)[0] * self.g_wu_5823.get())) + (m_6099.at(2)[0] * self.g_wn_5824.get())), (((m_6099.at(0)[1] * self.g_wd_5822.get()) + (m_6099.at(1)[1] * self.g_wu_5823.get())) + (m_6099.at(2)[1] * self.g_wn_5824.get())), (((m_6099.at(0)[2] * self.g_wd_5822.get()) + (m_6099.at(1)[2] * self.g_wu_5823.get())) + (m_6099.at(2)[2] * self.g_wn_5824.get()))]);
            i_6098 = i_6098 + 1;
        }
        self.f_draw_610(&self.g_s_5815.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_wd_5822.get(), self.g_wu_5823.get(), self.g_wn_5824.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5821.r().d[4].get(), self.g_P_5821.r().d[6].get()]), &K_6097.reverse(), &<Arr<f64>>::u());
    }

    fn f_black_874(&self, k0_6100: f64) {
        let mut x_6101: i64 = 0;
        let mut y_6102: i64 = 0;
        let mut u_6103: f64 = f64::NAN;
        let mut v_6104: f64 = f64::NAN;
        let mut z_6105: f64 = f64::NAN;
        let mut a1_6106: Arr<f64> = <Arr<f64>>::u();
        let mut a2_6107: Arr<f64> = <Arr<f64>>::u();
        let mut a3_6108: Arr<f64> = <Arr<f64>>::u();
        let mut X_6109: f64 = f64::NAN;
        a1_6106 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[11].get(), (0.15 * self.g_wd_5822.get()));
        a2_6107 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_ik_5827.get(), (0.35 - (0.2 * self.g_wn_5824.get())));
        a3_6108 = self.f_mx_832(&self.g_P_5821.r().d[5].get(), &self.g_P_5821.r().d[6].get(), 0.3);
        X_6109 = (self.g_s_5815.r().d[17].get() * 0.9);
        x_6101 = 0;;
        'l1: while (x_6101 < 128) {
            u_6103 = (((((19.0 + (17.0 * m::pow(((x_6101 as f64) / 127.0), 0.8))) + (2.0 * m::sin((((x_6101 as f64) * 0.05) + 0.5)))) + (3.4 * (self.f_hs_831_0(((i64f(m::floor((((x_6101 as f64) - X_6109) / 5.0))) as f64) * 1.7)) - 0.5))) + (1.4 * self.f_hs_831_1(i64f(m::floor((((x_6101 as f64) - X_6109) / 2.0)))))) - ((1.0 - k0_6100) * 46.0));;
            v_6104 = (((u_6103 - 5.0) - (4.0 * m::sin(((((x_6101 as f64) - X_6109) * 0.05) + 0.4)))) - (2.0 * self.f_hs_831_0(((i64f(m::floor((((x_6101 as f64) - X_6109) / 6.0))) as f64) * 2.9))));;
            z_6105 = (((v_6104 - 7.0) - (4.0 * m::sin(((((x_6101 as f64) - X_6109) * 0.035) + 2.0)))) - (2.0 * self.f_hs_831_0(((i64f(m::floor((((x_6101 as f64) - X_6109) / 7.0))) as f64) * 1.3))));;
            y_6102 = 0;;
            'l2: while (((y_6102 as f64) < u_6103) && (y_6102 < 42)) {
                self.f_q_834_0(x_6101, y_6102, &(if ((y_6102 as f64) < z_6105) { a3_6108.clone() } else { (if ((y_6102 as f64) < v_6104) { a1_6106.clone() } else { a2_6107.clone() }) }), f64::NAN);
                y_6102 = y_6102 + 1;
            }
            x_6101 = x_6101 + 1;
        }
    }

    fn f_clouds_872(&self) {
        let mut a_6085: f64 = f64::NAN;
        let mut k0_6086: f64 = f64::NAN;
        let mut i_6087: i64 = 0;
        let mut x_6088: i64 = 0;
        let mut y_6089: f64 = f64::NAN;
        let mut X_6090: f64 = f64::NAN;
        let mut u_6091: i64 = 0;
        let mut v_6092: f64 = f64::NAN;
        let mut c_6093: Arr<f64> = <Arr<f64>>::u();
        let mut d_6094: Arr<f64> = <Arr<f64>>::u();
        let mut K_6095: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut j_6096: i64 = 0;
        let mut a_2_8736: i64 = 0;
        let mut a_3_8737: f64 = f64::NAN;
        let mut a_4_8738: f64 = f64::NAN;
        let mut c_3_8740: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_8741: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_8742: Arr<f64> = <Arr<f64>>::u();
        let mut c_6_8743: Arr<f64> = <Arr<f64>>::u();
        let mut X_3_8745: f64 = f64::NAN;
        let mut X_4_8746: f64 = f64::NAN;
        let mut X_5_8747: f64 = f64::NAN;
        let mut X_6_8748: f64 = f64::NAN;
        let mut X_7_8749: f64 = f64::NAN;
        let mut k0_2_8750: f64 = f64::NAN;
        let mut k0_3_8751: f64 = f64::NAN;
        let mut k0_4_8752: f64 = f64::NAN;
        let mut d_3_8755: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_8757: i64 = 0;
        let mut y_3_8759: i64 = 0;
        let mut y_4_8760: i64 = 0;
        let mut y_5_8761: i64 = 0;
        let mut u_3_8763: f64 = f64::NAN;
        let mut u_4_8764: f64 = f64::NAN;
        let mut u_5_8765: f64 = f64::NAN;
        let mut x_3_8767: i64 = 0;
        let mut x_4_8768: i64 = 0;
        a_6085 = (self.g_w_5818.r().get(0) * 0.75);;
        if (a_6085 > 0.02) {
            c_6093 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[3].get(), &self.g_P_5821.r().d[6].get(), 0.25), &self.g_low_5828.get(), (0.5 * self.g_wu_5823.get()));;
            X_6090 = (self.g_s_5815.r().d[17].get() * 0.6);;
            self.f_bar_835_2((self.f_mod_833(X_6090, 190) - 50.0), 22, 40, 1, &c_6093, (0.6 * a_6085));
            self.f_bar_835_2((self.f_mod_833(X_6090, 190) - 42.0), 23, 22, 1, &c_6093, (0.4 * a_6085));
            self.f_bar_835_2((self.f_mod_833((X_6090 + 78.0), 190) - 40.0), 13, 30, 1, &c_6093, (0.45 * a_6085));
            self.f_bar_835_2((self.f_mod_833((X_6090 + 84.0), 190) - 40.0), 12, 12, 1, &c_6093, (0.35 * a_6085));
        }
        k0_6086 = self.f_sm_830_1(self.g_w_5818.r().get(1), 0.02, 0.9);;
        if (k0_6086 > 0.01) {
            K_6095 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[3].get(), &self.g_low_5828.get(), 0.08), &self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[6].get(), 0.6), (0.7 * self.g_wu_5823.get())), self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[3].get(), &self.g_P_5821.r().d[4].get(), 0.2), &self.f_mx_832(&self.g_low_5828.get(), &self.g_P_5821.r().d[3].get(), 0.35), self.g_wu_5823.get()), self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[3].get(), &self.g_P_5821.r().d[4].get(), 0.42), &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 130.0, 80.0]), 0.45), self.g_wu_5823.get())]);;
            if (self.g_wn_5824.get() > 0.01) {
                {  let t0 = self.f_mx_832(&K_6095.get(0), &self.g_P_5821.r().d[3].get(), (self.g_wn_5824.get() * 0.6)); K_6095.set(0, t0); };
                {  let t1 = self.f_mx_832(&K_6095.get(1), &self.f_mx_832(&self.g_P_5821.r().d[5].get(), &self.g_P_5821.r().d[3].get(), 0.35), self.g_wn_5824.get()); K_6095.set(1, t1); };
                {  let t2 = self.f_mx_832(&K_6095.get(2), &self.f_mx_832(&self.g_P_5821.r().d[5].get(), &self.g_P_5821.r().d[4].get(), 0.3), self.g_wn_5824.get()); K_6095.set(2, t2); };
            }
            X_3_8745 = (self.f_mod_833(((self.g_s_5815.r().d[17].get() * 0.9) + 24.0), 190) - 50.0);;
            self.f_stamp_871(&self.g_CU_5813.get(0), (X_3_8745 - ((1.0 - k0_6086) * 130.0)), 5, &K_6095);
            X_4_8746 = (self.f_mod_833(((self.g_s_5815.r().d[17].get() * 0.9) + 124.0), 190) - 50.0);;
            self.f_stamp_871(&self.g_CU_5813.get(1), (X_4_8746 + ((1.0 - k0_6086) * 140.0)), 15, &K_6095);
        }
        k0_2_8750 = self.f_sm_830_1(self.g_w_5818.r().get(2), 0.02, 0.85);;
        if (k0_2_8750 > 0.01) {
            c_3_8740 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[3].get(), &self.g_P_5821.r().d[5].get(), 0.12), &self.f_mx_832(&self.g_P_5821.r().d[9].get(), &self.g_low_5828.get(), 0.5), self.g_wu_5823.get());;
            d_6094 = self.f_mx_832(&c_3_8740, &self.g_P_5821.r().d[5].get(), 0.45);;
            i_6087 = 0;;
            'l1: while (i_6087 < 4) {
                X_5_8747 = ((150.0 - self.f_mod_833(((self.g_s_5815.r().d[17].get() * (1.5 + ((i_6087 as f64) * 0.16))) + ((i_6087 * 53) as f64)), 200)) + ((1.0 - k0_2_8750) * 170.0));;
                y_6089 = vg(&([5.0, 12.0, 19.0, 25.0]), i_6087);;
                u_6091 = (26 + (i_6087 * 5));;
                x_6088 = 0;;
                'l2: while (x_6088 < u_6091) {
                    v_6092 = ((x_6088 as f64) / (u_6091 as f64));;
                    a_2_8736 = i64f(m::round(((((2.6 * m::sin((v_6092 * 3.141592653589793))) * (1.0 - v_6092)) * 1.7) + self.f_hs_831_1((i64f(m::floor(((x_6088 as f64) / 3.0))) + (i_6087 * 9))))));;
                    j_6096 = 0;
                    'l3: while (j_6096 <= a_2_8736) {
                        self.f_q_834_3((X_5_8747 + (x_6088 as f64)), ((y_6089 - (j_6096 as f64)) - (i64f(m::round((v_6092 * 3.0))) as f64)), &(if (j_6096 == 0) { d_6094.clone() } else { c_3_8740.clone() }), 0.9);
                        j_6096 = j_6096 + 1;
                    }
                    x_6088 = x_6088 + 1;
                }
                i_6087 = i_6087 + 1;
            }
        }
        a_3_8737 = m::max(m::max(self.g_w_5818.r().get(3), (self.g_w_5818.r().get(9) * 0.55)), (self.g_w_5818.r().get(4) * 0.2));;
        if (a_3_8737 > 0.02) {
            i_3_8757 = 0;;
            'l4: while (i_3_8757 < 6) {
                X_6_8748 = (self.f_mod_833((((i_3_8757 * 53) as f64) + ((self.g_s_5815.r().d[17].get() * 0.35) * (1.0 + (((i_3_8757 % 3) as f64) * 0.3)))), 210) - 70.0);;
                u_3_8763 = vg(&([3.0, 8.0, 13.0, 18.0, 23.0, 28.0]), i_3_8757);;
                c_4_8741 = (if ((i_3_8757 % 2) != 0) { self.g_P_5821.r().d[4].get() } else { self.f_mx_832(&self.g_P_5821.r().d[6].get(), &self.g_P_5821.r().d[3].get(), 0.2) });;
                self.f_bar_835_3(X_6_8748, u_3_8763, (60 + ((i_3_8757 % 3) * 16)), 2, &c_4_8741, (0.4 * a_3_8737));
                self.f_bar_835_3((X_6_8748 + 14.0), (u_3_8763 + 2.0), (36 + ((i_3_8757 % 2) * 20)), 1, &c_4_8741, (0.3 * a_3_8737));
                self.f_bar_835_3((X_6_8748 + 20.0), (u_3_8763 - 1.0), 24, 1, &c_4_8741, (0.3 * a_3_8737));
                i_3_8757 = i_3_8757 + 1;
            }
        }
        if ((self.g_w_5818.r().get(3) > 0.02) && (self.g_wu_5823.get() > 0.02)) {
            y_3_8759 = 29;;
            'l5: while (y_3_8759 < 35) {
                self.f_bar_835_0((-4), y_3_8759, (66 - ((y_3_8759 - 32).abs() * 11)), 1, &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 110.0, 60.0]), 0.3), ((vg(&([0.3, 0.6, 0.9, 1.0, 0.8, 0.5]), (y_3_8759 - 29)) * self.g_w_5818.r().get(3)) * self.g_wu_5823.get()));
                y_3_8759 = y_3_8759 + 1;
            }
        }
        a_4_8738 = m::max(m::max(self.g_w_5818.r().get(5), (self.g_w_5818.r().get(6) * 0.6)), (self.g_w_5818.r().get(8) * 0.6));;
        if (a_4_8738 > 0.02) {
            c_5_8742 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_ik_5827.get(), (0.45 * self.g_w_5818.r().get(5)));;
            x_3_8767 = 0;;
            'l6: while (x_3_8767 < 128) {
                u_4_8764 = (((8.0 + (2.4 * m::sin((((x_3_8767 as f64) * 0.041) + (self.g_s_5815.r().d[17].get() * 0.05))))) + (1.2 * m::sin((((x_3_8767 as f64) * 0.11) - (self.g_s_5815.r().d[17].get() * 0.03))))) * (0.3 + (0.7 * a_4_8738)));;
                y_4_8760 = 0;;
                'l7: while ((y_4_8760 as f64) < (u_4_8764 + 6.0)) {
                    self.f_q_834_0(x_3_8767, y_4_8760, &c_5_8742, ((if ((y_4_8760 as f64) < u_4_8764) { 0.8 } else { (if ((y_4_8760 as f64) < (u_4_8764 + 3.0)) { 0.45 } else { 0.2 }) }) * a_4_8738));
                    y_4_8760 = y_4_8760 + 1;
                }
                x_3_8767 = x_3_8767 + 1;
            }
        }
        k0_3_8751 = self.f_sm_830_1(self.g_w_5818.r().get(7), 0.02, 0.9);;
        if (k0_3_8751 > 0.01) {
            c_6_8743 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[10].get(), 0.3);;
            d_3_8755 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[5].get(), 0.45);;
            X_7_8749 = (self.g_s_5815.r().d[17].get() * 0.8);;
            x_4_8768 = 0;;
            'l8: while (x_4_8768 < 128) {
                u_5_8765 = ((((3.0 + (13.0 * self.f_sm_830_2(x_4_8768, 34, 118))) + (1.6 * m::sin(((((x_4_8768 as f64) * 0.07) + 1.0) + (self.g_s_5815.r().d[17].get() * 0.04))))) + (2.0 * self.f_hs_831_1(i64f(m::floor((((x_4_8768 as f64) + X_7_8749) / 4.0)))))) - ((1.0 - k0_3_8751) * 26.0));;
                y_5_8761 = 0;;
                'l9: while ((y_5_8761 as f64) < u_5_8765) {
                    self.f_q_834_0(x_4_8768, y_5_8761, &(if ((y_5_8761 as f64) > ((u_5_8765 - 2.0) - (3.0 * self.f_hs_831_1((i64f(m::floor((((x_4_8768 as f64) + X_7_8749) / 7.0))) * 3))))) { d_3_8755.clone() } else { c_6_8743.clone() }), f64::NAN);
                    y_5_8761 = y_5_8761 + 1;
                }
                x_4_8768 = x_4_8768 + 1;
            }
        }
        if tr(self.g_s_5815.r().sfr_.r().on_.get()) {
            self.f_thunder_873();
        }
        k0_4_8752 = self.f_sm_830_1(self.g_w_5818.r().get(11), 0.02, 0.95);;
        if (k0_4_8752 > 0.01) {
            self.f_black_874(k0_4_8752);
        }
    }

    fn f_sm_830_3(&self, p_5903: f64, a_5904: i64, b_5905: i64) -> f64 {
        let mut t_5906: f64 = f64::NAN;
        t_5906 = self.f_clamp_828_0(((p_5903 - (a_5904 as f64)) / ((b_5905 - a_5904) as f64)), 0, 1);
        return ((t_5906 * t_5906) * (3.0 - (2.0 * t_5906)));
    }

    fn f_rainbow_875(&self) {
        let mut x_6110: i64 = 0;
        let mut y_6111: i64 = 0;
        let mut u_6112: f64 = f64::NAN;
        let mut a_6113: i64 = 0;
        a_6113 = (if ((((tr(self.g_s_5815.r().d[16].get()) && (self.g_T3_5836.get() == 0.0)) && (self.g_pg_5835.get() < 2.0)) && (self.g_s_5815.r().d[15].get() > 14.0)) && (self.g_s_5815.r().d[15].get() < 95.0)) { 1 } else { 0 });
        { let t0 = self.g_s_5815.get(); let t1 = self.f_clamp_828_1((self.g_s_5815.r().d[14].get() + (if (a_6113 != 0) { (self.g_dt_5817.get() / 6.0) } else { ((-self.g_dt_5817.get()) / 10.0) })), 0.0, 1.0); t0.d[14].set(t1); };
        if (self.g_s_5815.r().d[14].get() < 0.01) {
            return;
        }
        y_6111 = 2;;
        'l1: while (y_6111 < 42) {
            x_6110 = 18;;
            'l2: while (x_6110 < 122) {
                u_6112 = (m::sqrt(((((x_6110 - 70) * (x_6110 - 70)) + ((y_6111 - 52) * (y_6111 - 52))) as f64)) - 42.0);;
                if ((u_6112 >= 0.0) && (u_6112 < 7.2)) {
                    self.f_q_834_1(x_6110, y_6111, self.g_RB_5856.get(5.min(i64f(m::floor((u_6112 / 1.2))))), (0.5 * self.f_sm_830_3(self.g_s_5815.r().d[14].get(), 0, 1)));
                }
                x_6110 = x_6110 + 1;
            }
            y_6111 = y_6111 + 1;
        }
    }

    fn f_lerp_829(&self, a_5900: f64, b_5901: f64, t_5902: f64) -> f64 {
        return (a_5900 + ((b_5901 - a_5900) * t_5902));
    }

    fn f_bar_835_4(&self, x_5918: f64, y_5919: f64, w_5920: i64, h_5921: i64, c_5922: [f64; 3], a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_1((x_2_8679 + i_5925), (y_2_8680 + j_5924), c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_glo_838_2(&self, cx_5942: f64, cy_5943: f64, r_5944: i64, c_5945: &Arr<f64>, a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: i64 = 0;
        let mut x_5949: i64 = 0;
        let mut y_5950: i64 = 0;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: i64 = 0;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: i64 = 0;
        let mut x_3_8693: i64 = 0;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = i64f(m::round(cx_5942));;
        cy_2_8689 = i64f(m::round(cy_5943));;
        g_5947 = self.g_GM_5779.get((r_5944 as f64));
        n_5948 = ((2 * r_5944) + 1);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new(((n_5948 * n_5948) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt((((x_5949 * x_5949) + (y_5950 * y_5950)) as f64)) / (r_5944 as f64))));;
                    g_5947.set(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1;
                }
                y_5950 = y_5950 + 1;
            }
        }
        y_3_8691 = 0.max((cy_2_8689 - r_5944));;
        'l3: while (y_3_8691 <= (64 - 1).min((cy_2_8689 + r_5944))) {
            x_3_8693 = 0.max((cx_2_8688 - r_5944));;
            'l4: while (x_3_8693 <= (128 - 1).min((cx_2_8688 + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.get(((((((y_3_8691 - cy_2_8689) + r_5944) * n_5948) + x_3_8693) - cx_2_8688) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128) + x_3_8693) * 3);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5945.get(0) * d_3_8695) * (1.0 - ((l_g_fb_5.geti(i_5952) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5952 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5945.get(1) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5952 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5945.get(2) * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1;
            }
            y_3_8691 = y_3_8691 + 1;
        }
    }

    fn f_works_876(&self) {
        let mut i_6114: i64 = 0;
        let mut n_6115: i64 = 0;
        let mut x_6116: f64 = f64::NAN;
        let mut y_6117: f64 = f64::NAN;
        let mut e_6118: f64 = f64::NAN;
        let mut col_6119: Arr<f64> = <Arr<f64>>::u();
        let mut R_6120: f64 = f64::NAN;
        let mut tt_6121: f64 = f64::NAN;
        let mut u_6122: f64 = f64::NAN;
        let mut a_6123: f64 = f64::NAN;
        let mut cx_6124: f64 = f64::NAN;
        let mut cy_6125: f64 = f64::NAN;
        let mut vis_6126: f64 = f64::NAN;
        let mut u_2_8778: f64 = f64::NAN;
        let mut y_2_8780: f64 = f64::NAN;
        self.g_s_5815.r().d[30].set(0.0);;
        vis_6126 = self.f_sm_830_1((self.g_wn_5824.get() * self.g_w_5818.r().get(3)), 0.02, 0.5);
        if (vis_6126 < 0.01) {
            self.g_s_5815.r().d[28].set(1.5);;
            return;
        }
        { let t0 = self.g_s_5815.get(); let t1 = t0.d[28].get(); let t2 = (t1 + self.g_dt_5817.get()); t0.d[28].set(t2);  };
        if (self.g_s_5815.r().d[28].get() > 6.2) {
            if ((self.g_T3_5836.get() != 2.0) || (self.g_pg_5835.get() != 3.0)) {
                self.g_s_5815.r().d[28].set(6.2);;
                return;
            }
            self.g_s_5815.r().d[28].set(0.0);;
            { let t3 = self.g_s_5815.get(); let t4 = t3.d[29].get(); let n_ = t4 + 1.0; t3.d[29].set(n_);  };
        }
        tt_6121 = self.g_s_5815.r().d[28].get();;
        cx_6124 = vgf(&([72.0, 34.0, 58.0]), (self.g_s_5815.r().d[29].get() % 3.0));;
        cy_6125 = vgf(&([8.0, 12.0, 9.0]), (self.g_s_5815.r().d[29].get() % 3.0));;
        col_6119 = (Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![255.0, 206.0, 110.0]), Arr::<f64>::of(vec![255.0, 140.0, 110.0]), Arr::<f64>::of(vec![170.0, 214.0, 255.0])])).getf((self.g_s_5815.r().d[29].get() % 3.0));;
        self.g_s_5815.r().d[31].set(cx_6124);;
        self.g_s_5815.r().wc_.set(col_6119.clone());;
        if (tt_6121 < 1.2) {
            u_6122 = (tt_6121 / 1.2);;
            y_6117 = self.f_lerp_829(36.0, cy_6125, (1.0 - ((1.0 - u_6122) * (1.0 - u_6122))));;
            self.f_bar_835_4(cx_6124, y_6117, 1, 3, [255.0, 220.0, 150.0], f64::NAN);
            self.f_bar_835_4(cx_6124, (y_6117 + 3.0), 1, 3, [255.0, 190.0, 120.0], 0.4);
            return;
        }
        tt_6121 = (tt_6121 - 1.2);;
        e_6118 = (vis_6126 * (1.0 - self.f_sm_830_1(tt_6121, 2.8, 4.9)));;
        { let t5 = self.g_s_5815.get(); let t6 = (e_6118 * self.f_sm_830_0(tt_6121, 0, 0.6)); t5.d[30].set(t6); };
        self.f_glo_838_2(cx_6124, cy_6125, 32, &col_6119, (0.42 * self.g_s_5815.r().d[30].get()));
        R_6120 = (13.0 * (1.0 - m::exp(((-tt_6121) * 1.9))));;
        i_6114 = 0;;
        'l1: while (i_6114 < 18) {
            n_6115 = 0;;
            'l2: while (n_6115 < 8) {
                'c2: {
                    u_2_8778 = (1.0 - (((n_6115 as f64) * 0.09) * (1.0 + (tt_6121 * 0.25))));;
                    if (u_2_8778 < 0.2) {
                        break 'c2;
                    }
                    a_6123 = ((((i_6114 as f64) / 18.0) * 6.283185307179586) + 0.2);;
                    x_6116 = (cx_6124 + (((m::cos(a_6123) * R_6120) * u_2_8778) * 1.15));;
                    y_2_8780 = ((cy_6125 + (((m::sin(a_6123) * R_6120) * u_2_8778) * 0.8)) + ((((0.9 * tt_6121) * tt_6121) * u_2_8778) * u_2_8778));;
                    if (n_6115 < 2) {
                        self.f_bar_835_3(x_6116, y_2_8780, 2, 1, &self.f_mx_832(&col_6119, &Arr::<f64>::of(vec![255.0, 255.0, 240.0]), 0.5), e_6118);
                    } else {
                        self.f_q_834_3(x_6116, y_2_8780, &col_6119, (e_6118 * (1.0 - ((n_6115 as f64) * 0.08))));
                    }
                }
                n_6115 = n_6115 + 1;
            }
            i_6114 = i_6114 + 1;
        }
    }

    fn f_kc_877(&self, k_6127: Sym, c_6128: &Arr<f64>) {
        let l_g_KC_5838 = self.g_KC_5838.sl();
        let mut i_6129: f64 = f64::NAN;
        i_6129 = (self.g_KI_5800.dg(k_6127) * 3.0);
        l_g_KC_5838.setf(i_6129, c_6128.get(0));;
        l_g_KC_5838.setf((i_6129 + 1.0), c_6128.get(1));;
        l_g_KC_5838.setf((i_6129 + 2.0), c_6128.get(2));;
    }

    fn f_inks_878(&self) {
        let mut h2_6130: Arr<f64> = <Arr<f64>>::u();
        let mut f_6131: f64 = f64::NAN;
        let mut dr_6132: f64 = f64::NAN;
        let mut wet_6133: f64 = f64::NAN;
        let mut wl_6134: Arr<f64> = <Arr<f64>>::u();
        let mut wf_6135: Arr<f64> = <Arr<f64>>::u();
        let mut wdk_6136: Arr<f64> = <Arr<f64>>::u();
        let mut L_6137: f64 = f64::NAN;
        let mut rl_6138: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6139: f64 = f64::NAN;
        let mut sh_6140: f64 = f64::NAN;
        let mut hl_6141: Arr<f64> = <Arr<f64>>::u();
        let mut fm_6142: Arr<f64> = <Arr<f64>>::u();
        let mut h2_2_8785: Arr<f64> = <Arr<f64>>::u();
        let mut f_2_8786: f64 = f64::NAN;
        h2_6130 = self.g_P_5821.r().d[7].get();
        f_6131 = self.g_w_5818.r().get(4);
        dr_6132 = ((f_6131 * 0.07) * m::sin((self.g_t_5816.get() * 0.3)));
        wet_6133 = (0.32 * self.g_s_5815.r().d[13].get());
        L_6137 = m::max((self.g_sunV_5825.get() * 0.8), (self.g_s_5815.r().d[27].get() * 0.7));
        rl_6138 = (if ((self.g_sunV_5825.get() + self.g_s_5815.r().d[27].get()) > self.g_moonV_5826.get()) { self.g_low_5828.get() } else { self.g_snow_5830.get() });
        ra_6139 = m::max(L_6137, (self.g_moonV_5826.get() * 0.55));
        sh_6140 = self.f_clamp_828_1(self.g_hz_5833.get(), 0.0, 0.95);
        h2_2_8785 = self.f_mx_832(&self.g_bg_5832.r().get(36), &self.g_bg_5832.r().get(30), 0.4);;
        wl_6134 = self.g_P_5821.r().d[12].get();;
        wf_6135 = self.g_P_5821.r().d[9].get();;
        wdk_6136 = self.g_P_5821.r().d[13].get();;
        self.f_kc_877(Sym(149), &self.f_mx_832(&self.f_mx_832(&wl_6134, &self.g_P_5821.r().d[8].get(), wet_6133), &rl_6138, (ra_6139 * 0.7)));
        self.f_kc_877(Sym(150), &self.f_mx_832(&wf_6135, &wdk_6136, 0.4));
        self.f_kc_877(Sym(151), &self.f_mx_832(&self.f_mx_832(&wl_6134, &wf_6135, 0.25), &rl_6138, (ra_6139 * 0.6)));
        self.f_kc_877(Sym(152), &self.f_mx_832(&wf_6135, &self.f_mx_832(&wdk_6136, &self.g_ik_5827.get(), 0.2), (0.18 * self.g_s_5815.r().d[13].get())));
        self.f_kc_877(Sym(153), &wdk_6136);
        self.f_kc_877(Sym(154), &self.f_mx_832(&wdk_6136, &self.g_ik_5827.get(), 0.42));
        self.f_kc_877(Sym(155), &self.f_mx_832(&wl_6134, &rl_6138, ra_6139));
        self.f_kc_877(Sym(156), &self.f_mx_832(&wf_6135, &wdk_6136, 0.12));
        self.f_kc_877(Sym(157), &self.f_mx_832(&wl_6134, &self.g_low_5828.get(), 0.25));
        hl_6141 = self.f_mx_832(&self.g_P_5821.r().d[14].get(), &self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[14].get(), 0.5), (0.6 * self.g_s_5815.r().d[10].get()));
        fm_6142 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[14].get(), &self.g_P_5821.r().d[5].get(), 0.55), &self.g_snow_5830.get(), (0.4 * self.g_s_5815.r().d[10].get()));
        self.f_kc_877(Sym(158), &self.f_mx_832(&hl_6141, &h2_2_8785, sh_6140));
        self.f_kc_877(Sym(159), &self.f_mx_832(&self.f_mx_832(&hl_6141, &self.g_P_5821.r().d[11].get(), 0.32), &h2_2_8785, sh_6140));
        self.f_kc_877(Sym(160), &self.f_mx_832(&fm_6142, &h2_2_8785, self.f_clamp_828_1((0.3 + (sh_6140 * 0.75)), 0.0, 0.97)));
        self.f_kc_877(Sym(161), &self.f_mx_832(&self.g_P_5821.r().d[11].get(), &h2_2_8785, sh_6140));
        self.f_kc_877(Sym(162), &self.f_mx_832(&self.g_P_5821.r().d[15].get(), &h2_2_8785, sh_6140));
        f_2_8786 = self.f_clamp_828_1(((sh_6140 - (0.22 * self.g_w_5818.r().get(4))) + (dr_6132 * 4.0)), 0.0, 0.93);;
        self.f_kc_877(Sym(163), &self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[11].get(), &self.g_ik_5827.get(), 0.3), &h2_2_8785, (f_2_8786 * 0.92)));
        self.f_kc_877(Sym(164), &self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[15].get(), &self.g_P_5821.r().d[9].get(), 0.3), &h2_2_8785, f_2_8786));
        self.f_kc_877(Sym(165), &self.f_mx_832(&self.g_P_5821.r().d[16].get(), &h2_2_8785, (sh_6140 * 0.8)));
        self.f_kc_877(Sym(166), &self.f_mx_832(&self.g_P_5821.r().d[17].get(), &self.g_ik_5827.get(), (0.08 + (0.14 * self.g_s_5815.r().d[13].get()))));
        self.f_kc_877(Sym(167), &self.f_mx_832(&self.g_P_5821.r().d[17].get(), &self.g_ik_5827.get(), 0.3));
        self.f_kc_877(Sym(168), &self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[17].get(), &self.g_P_5821.r().d[3].get(), (0.35 - (0.1 * self.g_s_5815.r().d[13].get()))), &rl_6138, (ra_6139 * 0.5)));
    }

    fn f_put_879(&self, L_6143: Sym, clip_6144: f64) {
        let l_g_KC_5838 = self.g_KC_5838.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut l_6145: R<S26> = <R<S26>>::u();
        let mut i_6146: i64 = 0;
        let mut k_6147: i64 = 0;
        let mut n_6148: i64 = 0;
        let mut m_6149: i64 = 0;
        l_6145 = self.g_LY_5801.dg(L_6143);
        m_6149 = l_6145.n_.r().len();
        i_6146 = 0;;
        'l1: while (i_6146 < m_6149) {
            'c1: {
                if (tr(clip_6144) && ((l_6145.y_.r().geti(i_6146) as f64) > ((l_6145.f_.r().get(i_6146) - ((self.g_lv_5831.get() * (l_6145.f_.r().get(i_6146) - 40.0)) / 18.0)) + (0.5 * m::sin((((l_6145.x_.r().geti(i_6146) as f64) * 0.6) + (self.g_t_5816.get() * 1.4))))))) {
                    break 'c1;
                }
                k_6147 = (l_6145.k_.r().geti(i_6146) * 3);;
                n_6148 = l_6145.n_.r().geti(i_6146);;
                l_g_fb_5.set(n_6148, l_g_KC_5838.get(k_6147));;
                l_g_fb_5.set((n_6148 + 1), l_g_KC_5838.get((k_6147 + 1)));;
                l_g_fb_5.set((n_6148 + 2), l_g_KC_5838.get((k_6147 + 2)));;
            }
            i_6146 = i_6146 + 1;
        }
    }

    fn f_bar_835_5(&self, x_5918: f64, y_5919: f64, w_5920: f64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while ((i_5925 as f64) < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_farsnow_882(&self) {
        let mut i_6161: i64 = 0;
        let mut m_6162: [f64; 3] = <[f64; 3]>::u();
        let mut h2_6163: Arr<f64> = <Arr<f64>>::u();
        let mut a_6164: f64 = f64::NAN;
        let mut i_2_8800: i64 = 0;
        let mut m_3_8802: [f64; 3] = <[f64; 3]>::u();
        a_6164 = self.g_s_5815.r().d[10].get();
        if (a_6164 < 0.05) {
            return;
        }
        h2_6163 = self.f_mx_832(&self.g_snow_5830.get(), &self.g_bg_5832.r().get(34), (self.g_hz_5833.get() * 0.8));;
        i_6161 = 0;;
        'l1: while (i_6161 < self.g_TOPS_5803.town_.r().len()) {
            m_6162 = self.g_TOPS_5803.town_.r().get(i_6161);;
            self.f_bar_835_5(m_6162[0], m_6162[1], m_6162[2], 1, &h2_6163, a_6164);
            i_6161 = i_6161 + 1;
        }
        i_2_8800 = 0;;
        'l2: while (i_2_8800 < 3) {
            m_3_8802 = self.g_TOPS_5803.pag_.r().get(i_2_8800);;
            self.f_bar_835_5(m_3_8802[0], (m_3_8802[1] + 1.0), m_3_8802[2], 1, &h2_6163, a_6164);
            i_2_8800 = i_2_8800 + 1;
        }
    }

    fn f_glo_838_3(&self, cx_5942: i64, cy_5943: i64, r_5944: i64, c_5945: [f64; 3], a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: i64 = 0;
        let mut x_5949: i64 = 0;
        let mut y_5950: i64 = 0;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: i64 = 0;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: i64 = 0;
        let mut x_3_8693: i64 = 0;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = cx_5942;;
        cy_2_8689 = cy_5943;;
        g_5947 = self.g_GM_5779.get((r_5944 as f64));
        n_5948 = ((2 * r_5944) + 1);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new(((n_5948 * n_5948) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt((((x_5949 * x_5949) + (y_5950 * y_5950)) as f64)) / (r_5944 as f64))));;
                    g_5947.set(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1;
                }
                y_5950 = y_5950 + 1;
            }
        }
        y_3_8691 = 0.max((cy_2_8689 - r_5944));;
        'l3: while (y_3_8691 <= (64 - 1).min((cy_2_8689 + r_5944))) {
            x_3_8693 = 0.max((cx_2_8688 - r_5944));;
            'l4: while (x_3_8693 <= (128 - 1).min((cx_2_8688 + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.get(((((((y_3_8691 - cy_2_8689) + r_5944) * n_5948) + x_3_8693) - cx_2_8688) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128) + x_3_8693) * 3);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5945[0] * d_3_8695) * (1.0 - ((l_g_fb_5.geti(i_5952) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5952 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5945[1] * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5952 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5945[2] * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1;
            }
            y_3_8691 = y_3_8691 + 1;
        }
    }

    fn f_windows_881(&self) {
        let mut i_6157: i64 = 0;
        let mut m_6158: [f64; 2] = <[f64; 2]>::u();
        let mut a_6159: f64 = f64::NAN;
        let mut u_6160: f64 = f64::NAN;
        a_6159 = ((self.g_s_5815.r().d[8].get() * (((self.g_wd_5822.get() * 0.8) + self.g_wu_5823.get()) + self.g_wn_5824.get())) * (1.0 - (self.g_hz_5833.get() * 0.7)));
        if (a_6159 < 0.03) {
            return;
        }
        i_6157 = 0;;
        'l1: while (i_6157 < self.g_TOWNW_5805.len()) {
            'c1: {
                u_6160 = (self.f_sm_830_1(self.g_s_5815.r().d[8].get(), ((i_6157 as f64) / 14.0), (((i_6157 as f64) / 14.0) + 0.12)) * a_6159);;
                if (u_6160 < 0.02) {
                    break 'c1;
                }
                m_6158 = self.g_TOWNW_5805.get(i_6157);;
                self.f_bar_835_3(m_6158[0], m_6158[1], 1, 2, &self.g_WARM_5841, u_6160);
            }
            i_6157 = i_6157 + 1;
        }
        self.f_bar_835_0(70, 36, 2, 1, &self.g_WARM_5841, a_6159);
        self.f_bar_835_0(70, 39, 2, 2, &self.g_WARM_5841, a_6159);
        self.f_bar_835_0(70, 33, 2, 1, &self.g_WARM_5841, (a_6159 * 0.8));
        if ((self.g_wn_5824.get() + self.g_wu_5823.get()) > 0.1) {
            self.f_glo_838_3(71, 38, 9, self.g_FIRE_5839, ((0.25 * a_6159) * (1.0 - self.g_wd_5822.get())));
            self.f_glo_838_3(48, 39, 11, self.g_FIRE_5839, ((0.2 * a_6159) * (1.0 - self.g_wd_5822.get())));
        }
    }

    fn f_smoke_883(&self) {
        let mut a_6165: f64 = f64::NAN;
        let mut i_6166: i64 = 0;
        let mut j_6167: i64 = 0;
        let mut u_6168: f64 = f64::NAN;
        let mut x_6169: f64 = f64::NAN;
        let mut y_6170: i64 = 0;
        let mut c_6171: Arr<f64> = <Arr<f64>>::u();
        let mut X_6172: [f64; 2] = <[f64; 2]>::u();
        a_6165 = (m::max(m::max(self.g_w_5818.r().get(3), ((self.g_wu_5823.get() * 0.8) * (self.g_w_5818.r().get(0) + self.g_w_5818.r().get(1)))), (self.g_w_5818.r().get(9) * 0.9)) * (1.0 - (0.8 * self.g_s_5815.r().d[21].get())));
        X_6172 = [49.0, 105.0];
        if (a_6165 < 0.05) {
            return;
        }
        c_6171 = self.f_mx_832(&self.g_P_5821.r().d[6].get(), &self.g_P_5821.r().d[3].get(), 0.45);;
        i_6166 = 0;;
        'l1: while (i_6166 < 2) {
            j_6167 = 0;;
            'l2: while (j_6167 < 13) {
                y_6170 = (36 - j_6167);;
                u_6168 = ((j_6167 as f64) / 13.0);;
                x_6169 = ((vg(&X_6172, i_6166) - ((u_6168 * u_6168) * 9.0)) + (m::sin(((((j_6167 as f64) * 0.6) - (self.g_t_5816.get() * 0.9)) + (i_6166 as f64))) * (0.4 + (u_6168 * 1.3))));;
                self.f_bar_835_2(x_6169, y_6170, (1 + (if (self.f_hs_831_1((j_6167 + i64f(m::floor((self.g_t_5816.get() * 0.8))))) > (0.4 - (u_6168 * 0.4))) { 1 } else { 0 })), 1, &c_6171, ((a_6165 * 0.8) * (1.0 - u_6168)));
                j_6167 = j_6167 + 1;
            }
            i_6166 = i_6166 + 1;
        }
    }

    fn f_bar_835_6(&self, x_5918: f64, y_5919: i64, w_5920: f64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while ((i_5925 as f64) < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_path_886_0(&self, X_6211: i64, y0_6212: i64, wA_6213: i64, wB_6214: i64, c_6215: &Arr<f64>, a_6216: f64, ph_6217: i64) {
        let mut y_6218: i64 = 0;
        let mut v_6219: f64 = f64::NAN;
        let mut l_6220: f64 = f64::NAN;
        y_6218 = y0_6212;;
        'l1: while (y_6218 < 64) {
            v_6219 = (((y_6218 - y0_6212) as f64) / ((63 - y0_6212) as f64));;
            l_6220 = (((wA_6213 as f64) + (v_6219 * (wB_6214 as f64))) + (2.4 * m::sin(((((y_6218 as f64) * 2.1) + (self.g_t_5816.get() * 1.5)) + (ph_6217 as f64)))));;
            if (m::sin(((((y_6218 as f64) * 1.7) - (self.g_t_5816.get() * 0.9)) + (ph_6217 as f64))) > ((-0.5) - (v_6219 * 0.1))) {
                self.f_bar_835_6((((X_6211 + i64f(m::round(((0.6 + (self.g_chop_5837.get() * 2.0)) * m::sin(((((y_6218 as f64) * 0.9) + self.g_t_5816.get()) + (ph_6217 as f64))))))) as f64) - (l_6220 / 2.0)), y_6218, l_6220, 1, &c_6215, (a_6216 * (1.0 - (0.3 * v_6219))));
            }
            y_6218 = y_6218 + 1;
        }
    }

    fn f_bar_835_7(&self, x_5918: f64, y_5919: i64, w_5920: f64, h_5921: i64, c_5922: [f64; 3], a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while ((i_5925 as f64) < w_5920) {
                self.f_q_834_1((x_2_8679 + i_5925), (y_2_8680 + j_5924), c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_path_886_1(&self, X_6211: i64, y0_6212: i64, wA_6213: i64, wB_6214: i64, c_6215: [f64; 3], a_6216: f64, ph_6217: i64) {
        let mut y_6218: i64 = 0;
        let mut v_6219: f64 = f64::NAN;
        let mut l_6220: f64 = f64::NAN;
        y_6218 = y0_6212;;
        'l1: while (y_6218 < 64) {
            v_6219 = (((y_6218 - y0_6212) as f64) / ((63 - y0_6212) as f64));;
            l_6220 = (((wA_6213 as f64) + (v_6219 * (wB_6214 as f64))) + (2.4 * m::sin(((((y_6218 as f64) * 2.1) + (self.g_t_5816.get() * 1.5)) + (ph_6217 as f64)))));;
            if (m::sin(((((y_6218 as f64) * 1.7) - (self.g_t_5816.get() * 0.9)) + (ph_6217 as f64))) > ((-0.5) - (v_6219 * 0.1))) {
                self.f_bar_835_7((((X_6211 + i64f(m::round(((0.6 + (self.g_chop_5837.get() * 2.0)) * m::sin(((((y_6218 as f64) * 0.9) + self.g_t_5816.get()) + (ph_6217 as f64))))))) as f64) - (l_6220 / 2.0)), y_6218, l_6220, 1, c_6215, (a_6216 * (1.0 - (0.3 * v_6219))));
            }
            y_6218 = y_6218 + 1;
        }
    }

    fn f_path_886_2(&self, X_6211: f64, y0_6212: i64, wA_6213: i64, wB_6214: i64, c_6215: &Arr<f64>, a_6216: f64, ph_6217: i64) {
        let mut y_6218: i64 = 0;
        let mut v_6219: f64 = f64::NAN;
        let mut l_6220: f64 = f64::NAN;
        y_6218 = y0_6212;;
        'l1: while (y_6218 < 64) {
            v_6219 = (((y_6218 - y0_6212) as f64) / ((63 - y0_6212) as f64));;
            l_6220 = (((wA_6213 as f64) + (v_6219 * (wB_6214 as f64))) + (2.4 * m::sin(((((y_6218 as f64) * 2.1) + (self.g_t_5816.get() * 1.5)) + (ph_6217 as f64)))));;
            if (m::sin(((((y_6218 as f64) * 1.7) - (self.g_t_5816.get() * 0.9)) + (ph_6217 as f64))) > ((-0.5) - (v_6219 * 0.1))) {
                self.f_bar_835_6(((X_6211 + (i64f(m::round(((0.6 + (self.g_chop_5837.get() * 2.0)) * m::sin(((((y_6218 as f64) * 0.9) + self.g_t_5816.get()) + (ph_6217 as f64)))))) as f64)) - (l_6220 / 2.0)), y_6218, l_6220, 1, &c_6215, (a_6216 * (1.0 - (0.3 * v_6219))));
            }
            y_6218 = y_6218 + 1;
        }
    }

    fn f_foot_846(&self, x_5964: f64) -> f64 {
        return (44.0 + (14.4 * m::pow((self.f_clamp_828_1(x_5964, 0.0, 128.0) / 96.0), 1.5)));
    }

    fn f_bar_835_8(&self, x_5918: f64, y_5919: i64, w_5920: i64, h_5921: i64, c_5922: [f64; 3], a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = y_5919;;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_1((x_2_8679 + i_5925), (y_2_8680 + j_5924), c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_bar_835_9(&self, x_5918: f64, y_5919: f64, w_5920: f64, h_5921: i64, c_5922: [f64; 3], a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while ((i_5925 as f64) < w_5920) {
                self.f_q_834_1((x_2_8679 + i_5925), (y_2_8680 + j_5924), c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_gust_869(&self, x_6068: f64) -> f64 {
        let mut u_6069: f64 = f64::NAN;
        u_6069 = ((x_6068 - self.g_s_5815.r().d[22].get()) / 22.0);
        return (if (self.g_s_5815.r().d[21].get() > 0.35) { (m::exp(((-u_6069) * u_6069)) * m::min(1.0, ((self.g_s_5815.r().d[21].get() - 0.35) * 2.5))) } else { 0.0 });
    }

    fn f_sm_830_4(&self, p_5903: f64, a_5904: f64, b_5905: i64) -> f64 {
        let mut t_5906: f64 = f64::NAN;
        t_5906 = self.f_clamp_828_0(((p_5903 - a_5904) / ((b_5905 as f64) - a_5904)), 0, 1);
        return ((t_5906 * t_5906) * (3.0 - (2.0 * t_5906)));
    }

    fn f_glints_887(&self, wr_6221: &Arr<Arr<f64>>) {
        let mut i_6222: i64 = 0;
        let mut x_6223: f64 = f64::NAN;
        let mut y_6224: i64 = 0;
        let mut u_6225: f64 = f64::NAN;
        let mut v_6226: f64 = f64::NAN;
        let mut l_6227: i64 = 0;
        let mut a_6228: f64 = f64::NAN;
        let mut j_6230: i64 = 0;
        let mut i_3_8838: i64 = 0;
        let mut i_4_8839: i64 = 0;
        let mut i_5_8840: i64 = 0;
        let mut i_6_8841: i64 = 0;
        let mut i_7_8842: i64 = 0;
        let mut i_8_8843: i64 = 0;
        let mut x_3_8845: f64 = f64::NAN;
        let mut x_4_8846: f64 = f64::NAN;
        let mut x_5_8847: f64 = f64::NAN;
        let mut x_6_8848: i64 = 0;
        let mut x_7_8849: f64 = f64::NAN;
        let mut a_3_8851: f64 = f64::NAN;
        let mut a_4_8852: f64 = f64::NAN;
        let mut a_5_8853: f64 = f64::NAN;
        let mut y_3_8855: f64 = f64::NAN;
        let mut y_4_8856: f64 = f64::NAN;
        let mut y_5_8857: f64 = f64::NAN;
        let mut y_6_8858: i64 = 0;
        let mut y_7_8859: f64 = f64::NAN;
        let mut u_3_8861: f64 = f64::NAN;
        let mut u_4_8862: f64 = f64::NAN;
        let mut u_5_8863: f64 = f64::NAN;
        let mut l_3_8865: i64 = 0;
        let mut l_4_8866: i64 = 0;
        let mut l_5_8867: i64 = 0;
        let mut v_3_8869: f64 = f64::NAN;
        let mut v_4_8870: f64 = f64::NAN;
        let mut v_5_8871: i64 = 0;
        let mut v_6_8872: f64 = f64::NAN;
        let mut v_7_8873: i64 = 0;
        if (self.g_sunV_5825.get() > 0.04) {
            self.f_path_886_0((12 + 3), 43, 5, 13, &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 250.0, 220.0]), 0.35), (0.95 * m::min(1.0, (self.g_sunV_5825.get() * 1.1))), 0);
        }
        if (self.g_moonV_5826.get() > 0.04) {
            self.f_path_886_1(79, 43, 5, 8, self.g_MOON_5840, (0.8 * self.g_moonV_5826.get()), 1);
        }
        if (self.g_s_5815.r().d[27].get() > 0.03) {
            self.f_path_886_0(26, 43, 16, 14, &self.f_mx_832(&self.g_low_5828.get(), &Arr::<f64>::of(vec![255.0, 255.0, 236.0]), 0.5), (0.6 * self.g_s_5815.r().d[27].get()), 2);
        }
        if (self.g_s_5815.r().d[30].get() > 0.02) {
            self.f_path_886_2(self.g_s_5815.r().d[31].get(), 43, 6, 6, &self.g_s_5815.r().wc_.get(), (0.42 * self.g_s_5815.r().d[30].get()), 3);
        }
        if (self.g_wd_5822.get() < 0.9) {
            i_6222 = 0;;
            'l1: while (i_6222 < 3) {
                x_6223 = vg(&self.g_LAMP_5791, i_6222);;
                a_6228 = ((self.g_s_5815.r().lamp_.r().get(i_6222) * (1.0 - self.g_wd_5822.get())) * 0.6);;
                if (a_6228 > 0.03) {
                    y_6224 = (i64f(m::round(self.f_foot_846(x_6223))) + (if (i_6222 > 1) { (-2) } else { 3 }));;
                    'l2: while (y_6224 < 64) {
                        if (m::sin(((((y_6224 as f64) * 1.8) + (i_6222 as f64)) - (self.g_t_5816.get() * 1.1))) > (-0.2)) {
                            self.f_bar_835_8(((x_6223 - ((if (i_6222 > 1) { 1 } else { 0 }) as f64)) + (i64f(m::round(((0.7 + self.g_chop_5837.get()) * m::sin(((((y_6224 as f64) * 0.9) + (self.g_t_5816.get() * 1.2)) + (i_6222 as f64)))))) as f64)), y_6224, (if (i_6222 > 1) { 3 } else { 2 }), 1, [255.0, 176.0, 84.0], a_6228);
                        }
                        y_6224 = y_6224 + 1;
                    }
                }
                i_6222 = i_6222 + 1;
            }
        }
        a_3_8851 = (self.g_wd_5822.get() * ((self.g_w_5818.r().get(0) + (0.7 * self.g_w_5818.r().get(1))) + (0.5 * self.g_w_5818.r().get(7))));;
        if (a_3_8851 > 0.05) {
            i_3_8838 = 0;;
            'l3: while (i_3_8838 < 16) {
                u_6225 = self.f_mod_833(((self.g_t_5816.get() * 0.45) + (self.f_hs_831_1(i_3_8838) * 7.0)), 1);;
                l_6227 = i64f(m::floor(((self.g_t_5816.get() * 0.45) + (self.f_hs_831_1(i_3_8838) * 7.0))));;
                x_3_8845 = (40.0 + (self.f_hs_831_0((((i_3_8838 as f64) * 3.3) + ((l_6227 as f64) * 1.7))) * 58.0));;
                y_3_8855 = (44.0 + (self.f_hs_831_0((((i_3_8838 as f64) * 5.1) + ((l_6227 as f64) * 2.3))) * 18.0));;
                v_6226 = (m::sin((u_6225 * 3.141592653589793)) * (1.4 + ((y_3_8855 - 42.0) * 0.12)));;
                if (v_6226 > 0.8) {
                    self.f_bar_835_9((x_3_8845 - v_6226), y_3_8855, (v_6226 * 2.0), 1, [255.0, 255.0, 250.0], a_3_8851);
                }
                i_3_8838 = i_3_8838 + 1;
            }
        }
        if (self.g_chop_5837.get() > 0.2) {
            i_4_8839 = 0;;
            'l4: while (i_4_8839 < 22) {
                'c4: {
                    u_3_8861 = self.f_mod_833(((self.g_t_5816.get() * 0.42) + (self.f_hs_831_1(i_4_8839) * 9.0)), 1);;
                    l_3_8865 = i64f(m::floor(((self.g_t_5816.get() * 0.42) + (self.f_hs_831_1(i_4_8839) * 9.0))));;
                    y_4_8856 = (45.0 + (self.f_hs_831_0((((i_4_8839 as f64) * 5.37) + ((l_3_8865 as f64) * 3.1))) * 17.0));;
                    x_4_8846 = ((self.f_hs_831_0((((i_4_8839 as f64) * 7.31) + ((l_3_8865 as f64) * 2.17))) * 132.0) - (u_3_8861 * 9.0));;
                    v_3_8869 = (((m::sin((u_3_8861 * 3.141592653589793)) * self.g_chop_5837.get()) * (1.6 + ((y_4_8856 - 42.0) * 0.2))) * (0.75 + (0.7 * self.f_gust_869(x_4_8846))));;
                    if (v_3_8869 < 0.9) {
                        break 'c4;
                    }
                    self.f_bar_835_5((x_4_8846 - v_3_8869), y_4_8856, (v_3_8869 * 2.0), 1, &self.g_foam_5829.get(), 0.95);
                    if (v_3_8869 > 2.0) {
                        self.f_bar_835_5(((x_4_8846 - v_3_8869) - 1.0), (y_4_8856 - 1.0), (v_3_8869 * 1.1), 1, &self.g_foam_5829.get(), 0.95);
                        self.f_bar_835_5((x_4_8846 - (v_3_8869 * 0.4)), (y_4_8856 + 1.0), (v_3_8869 * 1.7), 1, &self.g_P_5821.r().d[18].get(), 0.7);
                    }
                    if (v_3_8869 > 3.6) {
                        self.f_bar_835_3(((x_4_8846 - v_3_8869) - 1.0), (y_4_8856 - 2.0), 2, 1, &self.g_foam_5829.get(), 0.95);
                    }
                }
                i_4_8839 = i_4_8839 + 1;
            }
        }
        a_4_8852 = self.g_r_5820.r().get(5);;
        i_5_8840 = 0;;
        'l5: while ((i_5_8840 as f64) < (a_4_8852 * 17.0)) {
            u_4_8862 = self.f_mod_833(((self.g_t_5816.get() * 0.9) + ((i_5_8840 as f64) * 0.618)), 1);;
            l_4_8866 = i64f(m::floor(((self.g_t_5816.get() * 0.9) + ((i_5_8840 as f64) * 0.618))));;
            x_5_8847 = (self.f_hs_831_0((((i_5_8840 as f64) * 7.31) + ((l_4_8866 as f64) * 2.17))) * 124.0);;
            y_5_8857 = (45.0 + (self.f_hs_831_0((((i_5_8840 as f64) * 3.77) + ((l_4_8866 as f64) * 5.13))) * 17.0));;
            v_4_8870 = (1.0 + (u_4_8862 * (1.6 + ((y_5_8857 - 42.0) * 0.17))));;
            j_6230 = 0;
            'l6: while (j_6230 < 14) {
                self.f_q_834_3((x_5_8847 + (m::cos(((j_6230 as f64) * 0.449)) * v_4_8870)), (y_5_8857 + ((m::sin(((j_6230 as f64) * 0.449)) * v_4_8870) * 0.36)), &self.g_foam_5829.get(), (0.75 * (1.0 - u_4_8862)));
                j_6230 = j_6230 + 1;
            }
            i_5_8840 = i_5_8840 + 1;
        }
        a_5_8853 = m::max(m::max(self.g_r_5820.r().get(6), (self.g_r_5820.r().get(11) * 0.4)), (self.g_r_5820.r().get(7) * 0.45));;
        i_6_8841 = 0;;
        'l7: while ((i_6_8841 as f64) < (a_5_8853 * 40.0)) {
            'c7: {
                u_5_8863 = self.f_mod_833(((self.g_t_5816.get() * 1.6) + ((i_6_8841 as f64) * 0.618)), 1);;
                l_5_8867 = i64f(m::floor(((self.g_t_5816.get() * 1.6) + ((i_6_8841 as f64) * 0.618))));;
                if (u_5_8863 > 0.7) {
                    break 'c7;
                }
                x_6_8848 = i64f(m::round((self.f_hs_831_0((((i_6_8841 as f64) * 7.31) + ((l_5_8867 as f64) * 2.17))) * 126.0)));;
                y_6_8858 = i64f(m::round((45.0 + (self.f_hs_831_0((((i_6_8841 as f64) * 3.77) + ((l_5_8867 as f64) * 5.13))) * 18.0))));;
                v_5_8871 = (if (u_5_8863 < 0.35) { 1 } else { 2 });;
                self.f_q_834_0((x_6_8848 - v_5_8871), (y_6_8858 - v_5_8871), &self.g_foam_5829.get(), 0.8);
                self.f_q_834_0((x_6_8848 + v_5_8871), (y_6_8858 - v_5_8871), &self.g_foam_5829.get(), 0.8);
                self.f_bar_835_0((x_6_8848 - 1), y_6_8858, 3, 1, &self.g_foam_5829.get(), 0.6);
            }
            i_6_8841 = i_6_8841 + 1;
        }
        if (self.g_s_5815.r().d[11].get() > 0.05) {
            i_7_8842 = 0;;
            'l8: while (i_7_8842 < 26) {
                'c8: {
                    v_6_8872 = ((1.6 + (self.f_hs_831_1((i_7_8842 * 3)) * 3.4)) * self.f_sm_830_1(self.g_s_5815.r().d[11].get(), (self.f_hs_831_1(i_7_8842) * 0.5), ((self.f_hs_831_1(i_7_8842) * 0.5) + 0.4)));;
                    if (v_6_8872 < 0.7) {
                        break 'c8;
                    }
                    y_7_8859 = (45.0 + (self.f_hs_831_1((i_7_8842 * 5)) * 18.0));;
                    v_6_8872 = (v_6_8872 * (0.5 + ((y_7_8859 - 42.0) * 0.045)));;
                    x_7_8849 = (self.f_mod_833(((self.f_hs_831_1((i_7_8842 * 7)) * 150.0) + (((self.g_s_5815.r().d[19].get() * self.g_RSP_5810.get(i64f(m::floor(y_7_8859)))) / self.g_ISC_5809.get(i64f(m::floor(y_7_8859)))) * 0.8)), 150) - 10.0);;
                    self.f_bar_835_5((x_7_8849 - v_6_8872), y_7_8859, ((v_6_8872 * 2.0) + 1.0), 1, &self.f_mx_832(&self.g_foam_5829.get(), &self.g_snow_5830.get(), 0.5), f64::NAN);
                    self.f_bar_835_5(((x_7_8849 - v_6_8872) + 1.0), (y_7_8859 + 1.0), ((v_6_8872 * 2.0) - 1.0), 1, &self.f_mx_832(&self.g_P_5821.r().d[10].get(), &self.g_foam_5829.get(), 0.45), f64::NAN);
                }
                i_7_8842 = i_7_8842 + 1;
            }
        }
        if (self.g_s_5815.r().d[10].get() > 0.4) {
            i_8_8843 = 0;;
            'l9: while (i_8_8843 < 5) {
                v_7_8873 = (4 + (i_8_8843 * 2));;
                self.f_bar_835_2(((100.0 - ((v_7_8873 as f64) * 0.6)) + (self.f_hs_831_1(i_8_8843) * 3.0)), (58 + i_8_8843), v_7_8873, 1, &self.g_snow_5830.get(), self.f_sm_830_4(self.g_s_5815.r().d[10].get(), 0.4, 1));
                i_8_8843 = i_8_8843 + 1;
            }
        }
    }

    fn f_river_885(&self) {
        let l_g_RC_5867 = self.g_RC_5867.sl();
        let l_g_NT_5808 = self.g_NT_5808.sl();
        let l_g_RFL_5802 = self.g_RFL_5802.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6183: i64 = 0;
        let mut x_6184: i64 = 0;
        let mut i_6185: i64 = 0;
        let mut j_6186: i64 = 0;
        let mut k_6187: i64 = 0;
        let mut m_6188: i64 = 0;
        let mut v_6189: f64 = f64::NAN;
        let mut c_6191: Arr<f64> = <Arr<f64>>::u();
        let mut n_6192: i64 = 0;
        let mut f_6193: f64 = f64::NAN;
        let mut wr_6194: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut calm_6195: f64 = f64::NAN;
        let mut T_6196: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut M_6197: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut St_6198: [f64; 6] = <[f64; 6]>::u();
        let mut rs_6199: f64 = f64::NAN;
        let mut hi_6200: f64 = f64::NAN;
        let mut mid_6201: f64 = f64::NAN;
        let mut lo_6202: f64 = f64::NAN;
        let mut wa_6203: f64 = f64::NAN;
        let mut row_6204: i64 = 0;
        let mut rx_6205: i64 = 0;
        let mut fx_6206: f64 = f64::NAN;
        let mut of_6207: f64 = f64::NAN;
        let mut sp_6208: f64 = f64::NAN;
        let mut sw_6209: f64 = f64::NAN;
        let mut j_2_8814: i64 = 0;
        let mut y_3_8816: i64 = 0;
        let mut k_3_8818: i64 = 0;
        let mut m_3_8820: i64 = 0;
        let mut n_3_8823: i64 = 0;
        let mut of_2_8826: f64 = f64::NAN;
        let mut i_2_8831: i64 = 0;
        wr_6194 = self.f_rows_839(&Arr::<R<S24>>::of(vec![R::new(S24 { _0_: Cell::new(42.0), _1_: JC::new(self.g_P_5821.r().d[18].get()) }), R::new(S24 { _0_: Cell::new(49.0), _1_: JC::new(self.g_P_5821.r().d[10].get()) }), R::new(S24 { _0_: Cell::new(63.0), _1_: JC::new(self.g_P_5821.r().d[19].get()) })]));
        calm_6195 = m::max(m::max(m::max(self.g_g_5819.r().get(4), self.g_g_5819.r().get(10)), (self.g_g_5819.r().get(3) * 0.75)), (self.g_g_5819.r().get(9) * 0.4));
        T_6196 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_foam_5829.get(), &self.g_P_5821.r().d[18].get(), 0.25), self.g_P_5821.r().d[18].get(), <Arr<f64>>::u(), <Arr<f64>>::u()]);
        M_6197 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mx_832(&self.g_P_5821.r().d[14].get(), &self.g_P_5821.r().d[10].get(), 0.25), self.f_mx_832(&self.g_P_5821.r().d[15].get(), &self.g_P_5821.r().d[10].get(), 0.35), self.f_mx_832(&self.g_P_5821.r().d[9].get(), &self.g_P_5821.r().d[13].get(), 0.55), self.f_mx_832(&self.g_P_5821.r().d[13].get(), &self.g_P_5821.r().d[19].get(), 0.25), self.f_mx_832(&self.g_P_5821.r().d[14].get(), &self.g_P_5821.r().d[18].get(), 0.5)]);
        St_6198 = [0.0, 0.55, 0.5, 0.3, 0.66, 0.3];
        rs_6199 = ((((1.0 - (0.85 * self.g_chop_5837.get())) * (1.0 - (0.45 * m::max(self.g_r_5820.r().get(5), self.g_r_5820.r().get(7))))) * (1.0 - (0.4 * self.g_g_5819.r().get(4)))) + 1e-9);
        hi_6200 = ((0.8 + (0.13 * calm_6195)) - (0.2 * self.g_chop_5837.get()));
        mid_6201 = ((0.63 + (0.17 * calm_6195)) - (0.06 * self.g_chop_5837.get()));
        lo_6202 = ((0.26 - (0.14 * calm_6195)) + (0.06 * self.g_chop_5837.get()));
        wa_6203 = (((0.5 + (1.8 * self.g_chop_5837.get())) + (0.7 * self.g_g_5819.r().get(0))) + (0.5 * self.g_g_5819.r().get(1)));
        sw_6209 = (self.g_chop_5837.get() * 0.3);
        j_6186 = 0;;
        'l1: while (j_6186 < 22) {
            y_6183 = (42 + j_6186);;
            T_6196.set(2, wr_6194.get(y_6183));;
            {  let t0 = self.f_mx_832(&wr_6194.get(y_6183), &self.g_ik_5827.get(), 0.14); T_6196.set(3, t0); };
            k_6187 = 0;;
            'l2: while (k_6187 < 4) {
                m_6188 = 0;;
                'l3: while (m_6188 < 6) {
                    c_6191 = (if (k_6187 == 0) { self.f_mx_832(&T_6196.get(0), &wr_6194.get(y_6183), 0.1) } else { (if (k_6187 == 1) { self.f_mx_832(&self.g_P_5821.r().d[18].get(), &wr_6194.get(y_6183), 0.45) } else { T_6196.get(k_6187) }) });;
                    if (m_6188 != 0) {
                        c_6191 = self.f_mx_832(&c_6191, &M_6197.get(m_6188), (((vg(&St_6198, m_6188) * rs_6199) * (if (k_6187 == 0) { 0.12 } else { (if (k_6187 == 1) { 0.6 } else { 1.0 }) })) * (if ((m_6188 == 3) || (m_6188 == 4)) { (1.0 - ((j_6186 as f64) * 0.014)) } else { 1.0 })));;
                    }
                    n_6192 = ((((j_6186 * 24) + (k_6187 * 6)) + m_6188) * 3);;
                    l_g_RC_5867.set(n_6192, c_6191.get(0));;
                    l_g_RC_5867.set((n_6192 + 1), c_6191.get(1));;
                    l_g_RC_5867.set((n_6192 + 2), c_6191.get(2));;
                    m_6188 = m_6188 + 1;
                }
                k_6187 = k_6187 + 1;
            }
            j_6186 = j_6186 + 1;
        }
        j_2_8814 = 0;;
        'l4: while (j_2_8814 < 22) {
            y_3_8816 = (42 + j_2_8814);;
            row_6204 = (y_3_8816 * 256);;
            f_6193 = self.g_ISC_5809.get(y_3_8816);;
            of_6207 = (4096.0 - (self.g_s_5815.r().d[19].get() * self.g_RSP_5810.get(y_3_8816)));;
            of_2_8826 = (of_6207 - ((i64f(m::floor((of_6207 / 256.0))) * 256) as f64));;
            n_3_8823 = ((y_3_8816 * 128) * 3);;
            sp_6208 = ((m::sin((((y_3_8816 as f64) * 1.25) + (self.g_t_5816.get() * 1.7))) * wa_6203) + ((m::sin((((y_3_8816 as f64) * 0.6) - (self.g_t_5816.get() * 0.9))) * wa_6203) * 0.6));;
            x_6184 = 0;;
            'l5: while (x_6184 < 128) {
                fx_6206 = (((x_6184 as f64) * f_6193) + of_2_8826);;
                i_6185 = (i32f(fx_6206) | i32i(0));;
                fx_6206 = (fx_6206 - (i_6185 as f64));;
                i_6185 = (i32i(i_6185) & i32i(255));;
                v_6189 = l_g_NT_5808.get((row_6204 + i_6185));;
                v_6189 = (v_6189 + ((l_g_NT_5808.get((row_6204 + (i32i((i_6185 + 1)) & i32i(255)))) - v_6189) * fx_6206));;
                if (sw_6209 > 0.02) {
                    v_6189 = (v_6189 + (sw_6209 * m::sin(((((y_3_8816 as f64) * 1.15) + ((x_6184 as f64) * 0.075)) + (self.g_t_5816.get() * 2.1)))));;
                }
                k_3_8818 = (if (v_6189 > hi_6200) { 0 } else { (if (v_6189 > mid_6201) { 1 } else { (if (v_6189 > lo_6202) { 2 } else { 3 }) }) });;
                rx_6205 = (i32f((((x_6184 as f64) + sp_6208) + (((v_6189 - 0.5) * 2.4) * wa_6203))) | i32i(0));;
                m_3_8820 = (if ((rx_6205 >= 0) && (rx_6205 < 128)) { l_g_RFL_5802.geti(((y_3_8816 * 128) + rx_6205)) } else { 0 });;
                i_2_8831 = ((((j_2_8814 * 24) + (k_3_8818 * 6)) + m_3_8820) * 3);;
                l_g_fb_5.set(n_3_8823, l_g_RC_5867.get(i_2_8831));;
                l_g_fb_5.set((n_3_8823 + 1), l_g_RC_5867.get((i_2_8831 + 1)));;
                l_g_fb_5.set((n_3_8823 + 2), l_g_RC_5867.get((i_2_8831 + 2)));;
                x_6184 = x_6184 + 1; n_3_8823 = (n_3_8823 + 3);;
            }
            j_2_8814 = j_2_8814 + 1;
        }
        self.f_glints_887(&wr_6194);
    }

    fn f_bar_835_10(&self, x_5918: i64, y_5919: f64, w_5920: i64, h_5921: i64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = x_5918;;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while (j_5924 < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_q_834_4(&self, x_5913: i64, y_5914: f64, c_5915: &Arr<f64>, a_5916: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = x_5913;;
        y_2_8678 = i64f(m::floor(y_5914));;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (a_5916.is_nan() || (a_5916 >= 1.0)) {
            l_g_fb_5.set(i_5917, c_5915.get(0));;
            l_g_fb_5.set((i_5917 + 1), c_5915.get(1));;
            l_g_fb_5.set((i_5917 + 2), c_5915.get(2));;
        } else {
            if (a_5916 > 0.0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915.get(0) - (l_g_fb_5.geti(i_5917) as f64)) * a_5916)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915.get(1) - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * a_5916)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915.get(2) - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * a_5916)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_sails_884(&self) {
        let mut i_6173: i64 = 0;
        let mut z_6174: Arr<f64> = <Arr<f64>>::u();
        let mut a_6175: f64 = f64::NAN;
        let mut c_6176: Arr<f64> = <Arr<f64>>::u();
        let mut d_6177: Arr<f64> = <Arr<f64>>::u();
        let mut x_6178: i64 = 0;
        let mut y_6179: f64 = f64::NAN;
        let mut ok_6180: i64 = 0;
        let mut u_6181: f64 = f64::NAN;
        let mut h_6182: i64 = 0;
        ok_6180 = (if (self.g_pg_5835.get() < 5.0) { 1 } else { 0 });
        self.f_go_866_1(Sym(169), ok_6180, (if (ok_6180 != 0) { 0.12 } else { 0.12 }));
        a_6175 = self.g_s_5815.r().d[34].get();;
        i_6173 = 0;;
        'l1: while (i_6173 < 2) {
            'c1: {
                z_6174 = self.g_s_5815.r().sail_.r().get(i_6173);;
                {  let t0 = z_6174.get(0); let t1 = (t0 - ((self.g_dt_5817.get() * (1.5 + ((i_6173 as f64) * 0.5))) * ((0.5 + (self.g_s_5815.r().d[21].get() * 1.6)) + (if (ok_6180 != 0) { 0.4 } else { 1.0 })))); z_6174.set(0, t1);  };
                if (z_6174.get(0) < -10.0) {
                    z_6174.set(0, ((134 + (i_6173 * 30)) as f64));;
                }
                if ((a_6175 < 0.02) || (z_6174.get(0) > 130.0)) {
                    break 'c1;
                }
                x_6178 = i64f(m::round(z_6174.get(0)));;
                y_6179 = z_6174.get(1);;
                u_6181 = self.f_clamp_828_1(((self.g_hz_5833.get() * 0.9) + 0.1), 0.0, 0.92);;
                c_6176 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[15].get(), &self.g_low_5828.get(), (0.3 * self.g_wu_5823.get())), &self.g_bg_5832.r().get(34), u_6181);;
                d_6177 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[11].get(), &self.g_ik_5827.get(), 0.3), &self.g_bg_5832.r().get(34), u_6181);;
                h_6182 = (if (i_6173 != 0) { 5 } else { 7 });
                self.f_bar_835_10(x_6178, (y_6179 - (h_6182 as f64)), 1, (h_6182 + 1), &d_6177, a_6175);
                self.f_bar_835_10(((x_6178 - 3) + i_6173), (y_6179 - (h_6182 as f64)), (6 - i_6173), (h_6182 - 1), &c_6176, a_6175);
                self.f_bar_835_10(((x_6178 - 3) + i_6173), (((y_6179 - (h_6182 as f64)) + 2.0) + (i_6173 as f64)), (6 - i_6173), 1, &self.f_mx_832(&c_6176, &d_6177, 0.25), a_6175);
                self.f_bar_835_10(((x_6178 - 4) + i_6173), y_6179, (9 - (i_6173 * 2)), 1, &d_6177, a_6175);
                self.f_bar_835_10(((x_6178 - 3) + i_6173), (y_6179 + 1.0), (7 - (i_6173 * 2)), 1, &self.g_P_5821.r().d[10].get(), (0.5 * a_6175));
                a_6175 = (a_6175 * m::max((1.0 - self.g_wd_5822.get()), self.g_g_5819.r().get(4)));;
                if (a_6175 > 0.05) {
                    self.f_q_834_4(((x_6178 + 3) - i_6173), (y_6179 - 1.0), &self.g_WARM_5841, a_6175);
                    let _ = self.g_GL_5834.r().push(R::new(S23 { _0_: Cell::new((((x_6178 + 3) - i_6173) as f64)), _1_: Cell::new((y_6179 - 1.0)), _2_: Cell::new(7.0), _3_: Cell::new(self.g_FIRE_5839), _4_: Cell::new((0.4 * a_6175)) }));
                }
            }
            i_6173 = i_6173 + 1;
        }
    }

    fn f_live_908(&self, id_6421: Sym, qn_6422: f64) -> bool {
        return ((qn_6422 > 0.01) || (self.g_s_5815.r().LV_.r().get((id_6421.0 as f64)) >= (self.g_s_5815.r().d[5].get() - 1.0)));
    }

    fn f_drops_907_0(&self, id_6415: Sym, i_6416: i64, lap_6417: i64, qn_6418: f64) -> f64 {
        let mut a_6419: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6420: Arr<f64> = <Arr<f64>>::u();
        a_6419 = { let t0 = self.g_s_5815.r().DF_.r().get((id_6415.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_s_5815.r().DF_.get()); let t2 = id_6415; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6420 = a_6419.get(i_6416);
        if !e_6420.clone().some() {
            e_6420 = { let t4 = i_6416; let t5 = Arr::<f64>::of(vec![(lap_6417 as f64), ({ let t6 = (self.g_s_5815.r().d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6416 as f64) * 5.3) + 2.0)) < qn_6418) } else { t6 } } as i64 as f64)]); a_6419.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6420.get(0) != (lap_6417 as f64)) {
                e_6420.set(0, (lap_6417 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6416 as f64) * 5.3) + 2.0) + ((lap_6417 as f64) * 0.7))) < qn_6418) as i64 as f64); e_6420.set(1, t7); };
            }
        }
        if tr(e_6420.get(1)) {
            self.g_s_5815.r().LV_.r().set((id_6415.0 as f64), self.g_s_5815.r().d[5].get());;
        }
        return e_6420.get(1);
    }

    fn f_lines_909(&self, id_6423: Sym, qn_6424: f64, n_6425: i64, sp_6426: i64, len_6427: i64, sl_6428: f64, c_6429: &Arr<f64>, a_6430: f64, y1_6431: i64, sd_6432: i64) {
        let mut i_6433: i64 = 0;
        let mut j_6434: i64 = 0;
        let mut u_6435: f64 = f64::NAN;
        let mut l_6436: i64 = 0;
        let mut x_6437: f64 = f64::NAN;
        let mut y_6438: i64 = 0;
        let mut m_6439: i64 = 0;
        if !self.f_live_908(id_6423, qn_6424) {
            return;
        }
        i_6433 = 0;;
        'l1: while (i_6433 < n_6425) {
            'c1: {
                u_6435 = ((((self.g_t_5816.get() * (sp_6426 as f64)) * (1.0 + (((i_6433 % 3) as f64) * 0.06))) / 92.0) + (((i_6433 as f64) * 0.618034) % 1.0));;
                l_6436 = i64f(m::floor(u_6435));;
                if !tr(self.f_drops_907_0(id_6423, i_6433, l_6436, qn_6424)) {
                    break 'c1;
                }
                y_6438 = (i64f(m::floor(((u_6435 - (l_6436 as f64)) * 92.0))) - len_6427);;
                x_6437 = (((self.f_hs_831_0(((((i_6433 as f64) * 1.9) + ((l_6436 as f64) * 3.7)) + (sd_6432 as f64))) * (128.0 + (70.0 * sl_6428))) - 2.0) - ((y_6438 as f64) * sl_6428));;
                m_6439 = (y1_6431 - ((i_6433 * 7) % 13));;
                j_6434 = 0;;
                'l2: while ((j_6434 < len_6427) && ((y_6438 + j_6434) < m_6439)) {
                    self.f_q_834_0(i64f(m::floor((x_6437 - ((j_6434 as f64) * sl_6428)))), (y_6438 + j_6434), &c_6429, a_6430);
                    j_6434 = j_6434 + 1;
                }
            }
            i_6433 = i_6433 + 1;
        }
    }

    fn f_rains_912(&self, far_6452: i64) {
        let mut pale_6453: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6454: Arr<f64> = <Arr<f64>>::u();
        let mut fr_6455: Arr<f64> = <Arr<f64>>::u();
        pale_6453 = self.f_mx_832(&self.g_P_5821.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5822.get()));
        dk_6454 = self.f_mx_832(&self.g_ik_5827.get(), &self.g_P_5821.r().d[19].get(), 0.3);
        fr_6455 = self.f_mx_832(&self.g_P_5821.r().d[4].get(), &self.g_P_5821.r().d[19].get(), 0.4);
        if (far_6452 != 0) {
            self.f_lines_909(Sym(170), self.g_r_5820.r().get(5), 46, 52, 7, 0.3, &fr_6455, 0.5, 46, 1);
            self.f_lines_909(Sym(171), self.g_r_5820.r().get(6), 60, 80, 9, 0.02, &fr_6455, 0.4, 48, 4);
            self.f_lines_909(Sym(172), self.g_r_5820.r().get(11), 44, 74, 7, 0.95, &fr_6455, 0.45, 48, 7);
            return;
        }
        self.f_lines_909(Sym(173), self.g_r_5820.r().get(5), 58, 66, 11, 0.32, &dk_6454, 0.62, 62, 2);
        self.f_lines_909(Sym(174), self.g_r_5820.r().get(5), 50, 84, 15, 0.34, &pale_6453, 0.72, 64, 3);
        self.f_lines_909(Sym(175), self.g_r_5820.r().get(6), 46, 94, 11, 0.03, &dk_6454, 0.34, 62, 5);
        self.f_lines_909(Sym(176), self.g_r_5820.r().get(6), 62, 112, 15, 0.03, &pale_6453, 0.55, 64, 6);
        self.f_lines_909(Sym(177), self.g_r_5820.r().get(11), 44, 84, 9, 1.0, &dk_6454, 0.5, 62, 8);
        self.f_lines_909(Sym(178), self.g_r_5820.r().get(11), 48, 104, 12, 1.0, &pale_6453, 0.62, 64, 9);
    }

    fn f_siz_845(&self, x_5963: f64) -> f64 {
        return (0.3 + (0.7 * m::pow((self.f_clamp_828_1(x_5963, 0.0, 110.0) / 100.0), 1.15)));
    }

    fn f_clamp_828_2(&self, v_5897: f64, a_5898: f64, b_5899: i64) -> f64 {
        return (if (v_5897 < a_5898) { a_5898 } else { (if (v_5897 > (b_5899 as f64)) { (b_5899 as f64) } else { v_5897 }) });
    }

    fn f_q_834_5(&self, x_5913: f64, y_5914: i64, c_5915: &Arr<f64>, a_5916: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5917: i64 = 0;
        let mut x_2_8677: i64 = 0;
        let mut y_2_8678: i64 = 0;
        x_2_8677 = i64f(m::floor(x_5913));;
        y_2_8678 = y_5914;;
        if ((((x_2_8677 < 0) || (y_2_8678 < 0)) || (x_2_8677 >= 128)) || (y_2_8678 >= 64)) {
            return;
        }
        i_5917 = (((y_2_8678 * 128) + x_2_8677) * 3);
        if (a_5916.is_nan() || (a_5916 >= 1.0)) {
            l_g_fb_5.set(i_5917, c_5915.get(0));;
            l_g_fb_5.set((i_5917 + 1), c_5915.get(1));;
            l_g_fb_5.set((i_5917 + 2), c_5915.get(2));;
        } else {
            if (a_5916 > 0.0) {
                { let t0 = i_5917; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5915.get(0) - (l_g_fb_5.geti(i_5917) as f64)) * a_5916)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5917 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5915.get(1) - (l_g_fb_5.geti((i_5917 + 1)) as f64)) * a_5916)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5917 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5915.get(2) - (l_g_fb_5.geti((i_5917 + 2)) as f64)) * a_5916)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_curls_888(&self, n_6231: i64) {
        let mut p_6232: f64 = f64::NAN;
        let mut z_6233: f64 = f64::NAN;
        let mut wF_6234: f64 = f64::NAN;
        let mut y_6235: i64 = 0;
        let mut F_6236: f64 = f64::NAN;
        let mut i_6237: i64 = 0;
        let mut l_6238: f64 = f64::NAN;
        let mut x_6239: f64 = f64::NAN;
        let mut u_6240: f64 = f64::NAN;
        let mut a_6241: f64 = f64::NAN;
        let mut L_6242: f64 = f64::NAN;
        let mut T_6243: f64 = f64::NAN;
        let mut u_3_8876: f64 = f64::NAN;
        let mut x_3_8878: f64 = f64::NAN;
        p_6232 = vg(&self.g_PIER_5790, n_6231);
        z_6233 = self.f_siz_845(p_6232);
        wF_6234 = vg(&([2.0, 3.0, 4.0, 6.0]), n_6231);
        y_6235 = i64f(m::round((self.f_foot_846(p_6232) - ((self.g_lv_5831.get() * (self.f_foot_846(p_6232) - 40.0)) / 18.0))));
        F_6236 = ((((0.45 + (0.35 * self.g_chop_5837.get())) + (0.25 * self.g_r_5820.r().get(5))) + (0.3 * self.f_sm_830_3(self.g_lv_5831.get(), 2, 6))) - (0.35 * m::max(self.g_g_5819.r().get(4), self.g_g_5819.r().get(10))));
        a_6241 = self.f_clamp_828_2((F_6236 + 0.15), 0.25, 1);
        L_6242 = ((6.0 + (16.0 * z_6233)) * (0.6 + F_6236));
        T_6243 = (self.g_s_5815.r().d[19].get() * 1.6);
        self.f_bar_835_6(((p_6232 - ((i32f(wF_6234) >> (1 & 31)) as f64)) - 1.0), y_6235, (wF_6234 + 2.0), 1, &self.g_foam_5829.get(), a_6241);
        if (n_6231 > 1) {
            self.f_bar_835_2(((p_6232 - ((i32f(wF_6234) >> (1 & 31)) as f64)) - 2.0), (y_6235 - 1), 2, 1, &self.g_foam_5829.get(), (a_6241 * 0.8));
        }
        i_6237 = 0;;
        'l1: while ((i_6237 as f64) < L_6242) {
            u_6240 = ((i_6237 as f64) / L_6242);;
            x_6239 = ((p_6232 + ((i32f(wF_6234) >> (1 & 31)) as f64)) + (i_6237 as f64));;
            if ((((i64f(m::floor((((i_6237 * 1) as f64) - (T_6243 * z_6233)))) % 7) + 7) % 7) < 5) {
                self.f_q_834_5(x_6239, ((y_6235 + 1) + i64f(m::round((((u_6240 * 3.4) * z_6233) + (0.5 * m::sin((((i_6237 as f64) * 0.7) - (self.g_t_5816.get() * 2.0)))))))), &self.g_foam_5829.get(), (a_6241 * (1.0 - (u_6240 * 0.8))));
            }
            if ((((i64f(m::floor(((i_6237 as f64) - (T_6243 * z_6233)))) % 9) + 9) % 9) < 4) {
                self.f_q_834_5(x_6239, ((y_6235 - 1) - i64f(m::round(((u_6240 * 1.6) * z_6233)))), &self.g_foam_5829.get(), ((a_6241 * 0.7) * (1.0 - u_6240)));
            }
            i_6237 = i_6237 + 1;
        }
        if ((n_6231 > 1) && (F_6236 > 0.3)) {
            u_3_8876 = self.f_mod_833(((self.g_t_5816.get() * 0.35) + ((n_6231 as f64) * 0.4)), 1);;
            x_3_8878 = (((p_6232 + wF_6234) + 2.0) + ((u_3_8876 * 16.0) * z_6233));;
            l_6238 = (((2.6 - u_3_8876) * z_6233) * 1.5);;
            self.f_bar_835_6((x_3_8878 - l_6238), (y_6235 + 2), (l_6238 * 2.0), 1, &self.g_foam_5829.get(), ((a_6241 * (1.0 - u_3_8876)) * 0.8));
            self.f_q_834_5((x_3_8878 - l_6238), (y_6235 + 1), &self.g_foam_5829.get(), (a_6241 * (1.0 - u_3_8876)));
            self.f_q_834_5(((x_3_8878 + l_6238) - 1.0), (y_6235 + 3), &self.g_foam_5829.get(), (a_6241 * (1.0 - u_3_8876)));
        }
    }

    fn f_glo_838_4(&self, cx_5942: f64, cy_5943: i64, r_5944: i64, c_5945: [f64; 3], a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: i64 = 0;
        let mut x_5949: i64 = 0;
        let mut y_5950: i64 = 0;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: i64 = 0;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: i64 = 0;
        let mut x_3_8693: i64 = 0;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = i64f(m::round(cx_5942));;
        cy_2_8689 = cy_5943;;
        g_5947 = self.g_GM_5779.get((r_5944 as f64));
        n_5948 = ((2 * r_5944) + 1);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new(((n_5948 * n_5948) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt((((x_5949 * x_5949) + (y_5950 * y_5950)) as f64)) / (r_5944 as f64))));;
                    g_5947.set(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1;
                }
                y_5950 = y_5950 + 1;
            }
        }
        y_3_8691 = 0.max((cy_2_8689 - r_5944));;
        'l3: while (y_3_8691 <= (64 - 1).min((cy_2_8689 + r_5944))) {
            x_3_8693 = 0.max((cx_2_8688 - r_5944));;
            'l4: while (x_3_8693 <= (128 - 1).min((cx_2_8688 + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.get(((((((y_3_8691 - cy_2_8689) + r_5944) * n_5948) + x_3_8693) - cx_2_8688) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128) + x_3_8693) * 3);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5945[0] * d_3_8695) * (1.0 - ((l_g_fb_5.geti(i_5952) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5952 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5945[1] * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5952 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5945[2] * d_3_8695) * (1.0 - ((l_g_fb_5.geti((i_5952 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1;
            }
            y_3_8691 = y_3_8691 + 1;
        }
    }

    fn f_lanterns_895(&self, near_6306: i64) {
        let mut i_6307: i64 = 0;
        let mut x_6308: f64 = f64::NAN;
        let mut y_6309: f64 = f64::NAN;
        let mut h_6310: f64 = f64::NAN;
        let mut z_6311: i64 = 0;
        let mut u_6312: f64 = f64::NAN;
        let mut Y_6313: i64 = 0;
        let mut j_6314: i64 = 0;
        if !(near_6306 != 0) {
            self.f_go_866_1(Sym(181), (if ((self.g_T3_5836.get() == 2.0) && (self.g_pg_5835.get() == 0.0)) { 1 } else { 0 }), 0.14);
        }
        if (self.g_s_5815.r().d[35].get() < 0.02) {
            return;
        }
        i_6307 = 0;;
        'l1: while (i_6307 < 11) {
            'c1: {
                y_6309 = (Arr::<f64>::of(vec![45.0, 47.0, 46.0, 49.0, 51.0, 48.0, 53.0, 60.0, 50.0, 61.0, 56.0])).get(i_6307);;
                if ((y_6309 > 54.0) != !!(near_6306 != 0)) {
                    break 'c1;
                }
                h_6310 = (y_6309 - 42.0);;
                x_6308 = (self.f_mod_833(((self.f_hs_831_0(((i_6307 as f64) * 2.7)) * 170.0) + (self.g_t_5816.get() * (1.2 + (h_6310 * 0.13)))), 170) - 18.0);;
                u_6312 = self.f_sm_830_1(self.g_s_5815.r().d[35].get(), (self.f_hs_831_1(i_6307) * 0.6), ((self.f_hs_831_1(i_6307) * 0.6) + 0.35));;
                if (u_6312 < 0.02) {
                    break 'c1;
                }
                z_6311 = (if (y_6309 > 54.0) { 4 } else { (if (y_6309 > 48.0) { 3 } else { 2 }) });;
                Y_6313 = i64f(m::round((y_6309 + (0.5 * m::sin(((self.g_t_5816.get() * 1.3) + (i_6307 as f64)))))));;
                self.f_bar_835_8(x_6308, (Y_6313 - z_6311), z_6311, z_6311, (if ((i_6307 % 3) != 0) { [255.0, 206.0, 118.0] } else { [255.0, 168.0, 110.0] }), u_6312);
                self.f_bar_835_8((x_6308 + ((if (z_6311 > 2) { 1 } else { 0 }) as f64)), ((Y_6313 - z_6311) + 1), (if (z_6311 > 3) { 2 } else { 1 }), (z_6311 - 1), [255.0, 240.0, 190.0], u_6312);
                self.f_bar_835_2(x_6308, Y_6313, z_6311, 1, &self.g_P_5821.r().d[13].get(), u_6312);
                j_6314 = 1;
                'l2: while (j_6314 < (2 + z_6311)) {
                    if (m::sin(((((j_6314 as f64) * 1.9) - (self.g_t_5816.get() * 1.5)) + (i_6307 as f64))) > (-0.5)) {
                        self.f_bar_835_8((x_6308 + (i64f(m::round((0.7 * m::sin(((j_6314 as f64) + (self.g_t_5816.get() * 1.4)))))) as f64)), (Y_6313 + j_6314), z_6311, 1, [255.0, 176.0, 90.0], (0.6 * u_6312));
                    }
                    j_6314 = j_6314 + 1;
                }
                self.f_glo_838_4((x_6308 + ((z_6311 as f64) / 2.0)), (Y_6313 - 1), (4 + (z_6311 * 2)), self.g_FIRE_5839, (0.4 * u_6312));
            }
            i_6307 = i_6307 + 1;
        }
    }

    fn f_swells_889(&self, near_6244: i64) {
        let mut a_6245: f64 = f64::NAN;
        let mut i_6246: i64 = 0;
        let mut j_6247: i64 = 0;
        let mut u_6248: f64 = f64::NAN;
        let mut l_6249: i64 = 0;
        let mut X_6250: f64 = f64::NAN;
        let mut y_6251: f64 = f64::NAN;
        let mut L_6252: i64 = 0;
        let mut H1_6253: f64 = f64::NAN;
        let mut h_6254: f64 = f64::NAN;
        let mut c1_6255: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6256: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_8881: f64 = f64::NAN;
        let mut h_2_8888: i64 = 0;
        a_6245 = m::max(self.g_g_5819.r().get(11), (self.g_g_5819.r().get(2) * 0.5));
        if (a_6245 < 0.15) {
            return;
        }
        c1_6255 = self.f_mx_832(&self.g_P_5821.r().d[19].get(), &self.g_ik_5827.get(), 0.28);;
        c2_6256 = self.f_mx_832(&self.g_P_5821.r().d[10].get(), &self.g_P_5821.r().d[18].get(), 0.35);;
        i_6246 = (if (near_6244 != 0) { 3 } else { 0 });;
        'l1: while (i_6246 < (if (near_6244 != 0) { 6 } else { 3 })) {
            'c1: {
                y_6251 = (vg(&([47.0, 50.0, 53.0, 57.0, 60.0, 62.0]), i_6246) + 1.0);;
                u_6248 = (((self.g_t_5816.get() * (6.0 + ((i_6246 as f64) * 1.7))) / 178.0) + self.f_hs_831_0((((i_6246 as f64) * 2.7) + 1.0)));;
                l_6249 = i64f(m::floor(u_6248));;
                X_6250 = (150.0 - ((u_6248 - (l_6249 as f64)) * 178.0));;
                L_6252 = (15 + (i_6246 * 4));;
                H1_6253 = (((2.0 + ((i_6246 as f64) * 0.75)) * a_6245) * (0.75 + (0.25 * m::sin(((self.g_t_5816.get() * 0.9) + ((i_6246 * 2) as f64))))));;
                if (H1_6253 < 0.9) {
                    break 'c1;
                }
                j_6247 = 0;;
                'l2: while (j_6247 < L_6252) {
                    'c2: {
                        u_2_8881 = ((j_6247 as f64) / (L_6252 as f64));;
                        h_6254 = (if (j_6247 < 3) { (H1_6253 * (0.4 + (0.3 * (j_6247 as f64)))) } else { (H1_6253 * m::pow((1.0 - (((j_6247 - 3) as f64) / ((L_6252 - 3) as f64))), 1.35)) });;
                        h_2_8888 = i64f(m::round(h_6254));;
                        if (h_2_8888 < 1) {
                            if ((j_6247 % 5) < 3) {
                                self.f_q_834_3((X_6250 + (j_6247 as f64)), y_6251, &self.g_foam_5829.get(), 0.8);
                            }
                            break 'c2;
                        }
                        self.f_bar_835_3((X_6250 + (j_6247 as f64)), (y_6251 - (h_2_8888 as f64)), 1, (h_2_8888 + 1), &(if (j_6247 < 3) { c1_6255.clone() } else { (if (u_2_8881 < 0.5) { self.g_P_5821.r().d[19].get() } else { c2_6256.clone() }) }), f64::NAN);
                        if ((j_6247 > 0) && (u_2_8881 < 0.62)) {
                            self.f_q_834_3((X_6250 + (j_6247 as f64)), (y_6251 - (h_2_8888 as f64)), &self.g_foam_5829.get(), f64::NAN);
                        }
                        if (((j_6247 > 1) && (j_6247 < (6 + i_6246))) && (H1_6253 > 2.0)) {
                            self.f_q_834_3((X_6250 + (j_6247 as f64)), ((y_6251 - (h_2_8888 as f64)) + 1.0), &self.g_foam_5829.get(), 0.85);
                        }
                        if ((u_2_8881 > 0.35) && (((j_6247 + i_6246) % 4) < 2)) {
                            self.f_q_834_3((X_6250 + (j_6247 as f64)), (y_6251 - (i64f(m::round(((h_2_8888 as f64) * 0.4))) as f64)), &self.g_foam_5829.get(), 0.7);
                        }
                    }
                    j_6247 = j_6247 + 1;
                }
                if (H1_6253 > 2.4) {
                    self.f_q_834_3((X_6250 - 1.0), (y_6251 - (i64f(m::round((H1_6253 * 0.75))) as f64)), &self.g_foam_5829.get(), f64::NAN);
                    self.f_q_834_3((X_6250 - 2.0), ((y_6251 - (i64f(m::round((H1_6253 * 0.75))) as f64)) + 1.0), &self.g_foam_5829.get(), 0.8);
                }
                self.f_bar_835_3((X_6250 - 1.0), y_6251, 4, 1, &self.g_foam_5829.get(), 0.7);
            }
            i_6246 = i_6246 + 1;
        }
    }

    fn f_hull_891(&self, X_6266: i64, Y_6267: i64, L_6268: i64, c1_6269: &Arr<f64>, c2_6270: &Arr<f64>, c3_6271: &Arr<f64>, bow_6272: f64, pit_6273: f64) {
        let mut i_6274: i64 = 0;
        let mut h_6275: f64 = f64::NAN;
        let mut y_6276: i64 = 0;
        i_6274 = 0;;
        'l1: while (i_6274 < L_6268) {
            h_6275 = ((bow_6272 * m::pow(m::max(0.0, (((6 - i_6274) as f64) / 6.0)), 1.5)) + ((bow_6272 * 0.7) * m::pow(m::max(0.0, ((((i_6274 - L_6268) + 6) as f64) / 6.0)), 1.5)));;
            y_6276 = i64f(m::round((((Y_6267 as f64) - h_6275) + (pit_6273 * (((i_6274 as f64) / (L_6268 as f64)) - 0.5)))));;
            self.f_bar_835_0((X_6266 + i_6274), (y_6276 - 3), 1, 1, &c1_6269, f64::NAN);
            self.f_bar_835_0((X_6266 + i_6274), (y_6276 - 2), 1, (if ((i_6274 < 2) || (i_6274 > (L_6268 - 3))) { 2 } else { (3 + (if (h_6275 > 1.0) { 1 } else { 0 })) }), &c2_6270, f64::NAN);
            self.f_q_834_0((X_6266 + i_6274), (Y_6267 + (if (h_6275 > 2.0) { 0 } else { 1 })), &c3_6271, 0.8);
            i_6274 = i_6274 + 1;
        }
    }

    fn f_rope_892_0(&self, x0_6277: i64, y0_6278: i64, x1_6279: i64, y1_6280: i64, sag_6281: f64, c_6282: &Arr<f64>) {
        let mut i_6283: i64 = 0;
        let mut n_6284: i64 = 0;
        n_6284 = 2.max((x1_6279 - x0_6277).abs());
        i_6283 = 0;;
        'l1: while (i_6283 <= n_6284) {
            self.f_q_834_5(((x0_6277 as f64) + ((((x1_6279 - x0_6277) * i_6283) as f64) / (n_6284 as f64))), i64f(m::round((self.f_lerp_829((y0_6278 as f64), (y1_6280 as f64), ((i_6283 as f64) / (n_6284 as f64))) + ((((sag_6281 * 4.0) * (i_6283 as f64)) / (n_6284 as f64)) * (1.0 - ((i_6283 as f64) / (n_6284 as f64))))))), &c_6282, f64::NAN);
            i_6283 = i_6283 + 1;
        }
    }

    fn f_rope_892_1(&self, x0_6277: i64, y0_6278: f64, x1_6279: i64, y1_6280: i64, sag_6281: f64, c_6282: &Arr<f64>) {
        let mut i_6283: i64 = 0;
        let mut n_6284: i64 = 0;
        n_6284 = 2.max((x1_6279 - x0_6277).abs());
        i_6283 = 0;;
        'l1: while (i_6283 <= n_6284) {
            self.f_q_834_5(((x0_6277 as f64) + ((((x1_6279 - x0_6277) * i_6283) as f64) / (n_6284 as f64))), i64f(m::round((self.f_lerp_829(y0_6278, (y1_6280 as f64), ((i_6283 as f64) / (n_6284 as f64))) + ((((sag_6281 * 4.0) * (i_6283 as f64)) / (n_6284 as f64)) * (1.0 - ((i_6283 as f64) / (n_6284 as f64))))))), &c_6282, f64::NAN);
            i_6283 = i_6283 + 1;
        }
    }

    fn f_boats_893(&self) {
        let mut wv_6285: f64 = f64::NAN;
        let mut tug_6286: f64 = f64::NAN;
        let mut l1_6287: f64 = f64::NAN;
        let mut X_6288: i64 = 0;
        let mut Y_6289: i64 = 0;
        let mut i_6290: i64 = 0;
        let mut c_6291: Arr<f64> = <Arr<f64>>::u();
        let mut d_6292: i64 = 0;
        let mut wood_6293: Arr<f64> = <Arr<f64>>::u();
        let mut red_6294: Arr<f64> = <Arr<f64>>::u();
        let mut blu_6295: Arr<f64> = <Arr<f64>>::u();
        let mut mat_6296: Arr<f64> = <Arr<f64>>::u();
        let mut pit_6297: f64 = f64::NAN;
        let mut X_2_8899: i64 = 0;
        let mut Y_2_8900: i64 = 0;
        let mut i_2_8901: f64 = f64::NAN;
        let mut d_3_8903: i64 = 0;
        wv_6285 = (((0.35 + (1.1 * self.g_chop_5837.get())) + ((0.5 * self.g_g_5819.r().get(1)) * 0.3)) - (0.3 * m::max(self.g_g_5819.r().get(4), self.g_g_5819.r().get(10))));
        tug_6286 = ((m::sin((self.g_t_5816.get() * 0.8)) * 0.6) + (m::sin((self.g_t_5816.get() * 0.33)) * 0.8));
        l1_6287 = ((self.g_lv_5831.get() * ((52 - 40) as f64)) / 18.0);
        wood_6293 = self.f_mx_832(&self.g_P_5821.r().d[12].get(), &self.g_P_5821.r().d[9].get(), 0.2);
        red_6294 = self.f_mx_832(&Arr::<f64>::of(vec![222.0, 78.0, 58.0]), &self.f_mx_832(&self.g_ik_5827.get(), &self.g_P_5821.r().d[13].get(), 0.35), (((self.g_wu_5823.get() * 0.32) + (self.g_wn_5824.get() * 0.4)) + (self.g_wd_5822.get() * self.f_by_865(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.08, 0.25, 0.1, 0.12, 0.0, 0.14, 0.04, 0.12, 0.22])))));
        blu_6295 = self.f_mx_832(&Arr::<f64>::of(vec![64.0, 100.0, 168.0]), &self.g_ik_5827.get(), (((self.g_wu_5823.get() * 0.3) + (self.g_wn_5824.get() * 0.35)) + ((0.1 * self.g_wd_5822.get()) * self.g_w_5818.r().get(4))));
        mat_6296 = self.f_mx_832(&Arr::<f64>::of(vec![250.0, 220.0, 150.0]), &self.f_mx_832(&self.g_ik_5827.get(), &self.g_P_5821.r().d[13].get(), 0.4), (((self.g_wu_5823.get() * 0.36) + (self.g_wn_5824.get() * 0.5)) + (self.g_wd_5822.get() * self.f_by_865(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.1, 0.16, 0.16, 0.2, 0.0, 0.18, 0.04, 0.14, 0.25])))));
        if (self.g_w_5818.r().get(4) > 0.05) {
            red_6294 = self.f_mx_832(&red_6294, &self.g_P_5821.r().d[7].get(), (0.25 * self.g_w_5818.r().get(4)));;
            mat_6296 = self.f_mx_832(&mat_6296, &self.g_P_5821.r().d[7].get(), (0.3 * self.g_w_5818.r().get(4)));;
        }
        X_6288 = i64f(m::round((18.0 + ((tug_6286 * 0.5) * (0.4 + wv_6285)))));;
        Y_6289 = i64f(m::round((((49.0 - (self.g_lv_5831.get() * 0.45)) + ((m::sin(((self.g_t_5816.get() * 1.4) + 2.0)) * 0.55) * wv_6285)) + 0.2)));;
        self.f_hull_891(X_6288, Y_6289, 11, &wood_6293, &blu_6295, &self.f_mx_832(&self.g_P_5821.r().d[19].get(), &self.g_ik_5827.get(), 0.3), 1.6, 0.0);
        self.f_rope_892_0(16, (Y_6289 - 4), X_6288, (Y_6289 - 4), (0.5 - (tug_6286 * 0.4)), &self.g_P_5821.r().d[13].get());
        if ((self.g_s_5815.r().d[10].get() > 0.3) || (self.g_s_5815.r().d[12].get() > 0.5)) {
            self.f_bar_835_0((X_6288 + 2), (Y_6289 - 3), 7, 1, &self.g_snow_5830.get(), f64::NAN);
        }
        X_2_8899 = i64f(m::round(((60.6 + (tug_6286 * (0.4 + (wv_6285 * 0.7)))) + (self.g_g_5819.r().get(6) * 1.5))));;
        Y_2_8900 = i64f(m::round(((52.0 - l1_6287) + ((m::sin((self.g_t_5816.get() * 1.15)) * 0.7) * wv_6285))));;
        pit_6297 = ((m::sin(((self.g_t_5816.get() * 1.15) + 1.1)) * 2.6) * m::max(0.0, (self.g_chop_5837.get() - 0.3)));;
        self.f_hull_891(X_2_8899, Y_2_8900, 20, &wood_6293, &red_6294, &self.f_mx_832(&self.g_P_5821.r().d[19].get(), &self.g_ik_5827.get(), 0.4), 2.2, pit_6297);
        i_6290 = 0;;
        'l1: while (i_6290 < 10) {
            d_6292 = i64f(m::round((pit_6297 * ((((i_6290 + 5) as f64) / 20.0) - 0.5))));;
            c_6291 = (if ((i_6290 % 3) == 2) { self.f_mx_832(&mat_6296, &self.g_P_5821.r().d[13].get(), 0.3) } else { mat_6296.clone() });;
            self.f_bar_835_0(((X_2_8899 + 5) + i_6290), ((Y_2_8900 - 6) + d_6292), 1, 3, &c_6291, f64::NAN);
            if ((i_6290 > 0) && (i_6290 < 9)) {
                self.f_bar_835_0(((X_2_8899 + 5) + i_6290), ((Y_2_8900 - 7) + d_6292), 1, 1, &(if ((self.g_s_5815.r().d[10].get() > 0.3) || ((self.g_s_5815.r().d[12].get() > 0.35) && (self.f_hs_831_1(i_6290) < self.g_s_5815.r().d[12].get()))) { self.g_snow_5830.get() } else { self.f_mx_832(&mat_6296, &self.g_P_5821.r().d[12].get(), 0.4) }), f64::NAN);
            }
            if (self.g_s_5815.r().d[10].get() > 0.5) {
                self.f_q_834_0(((X_2_8899 + 5) + i_6290), ((Y_2_8900 - 6) + d_6292), &self.g_snow_5830.get(), f64::NAN);
            }
            i_6290 = i_6290 + 1;
        }
        self.f_rope_892_1(58, (47.0 - (l1_6287 * 0.6)), X_2_8899, (Y_2_8900 - 5), (1.6 - (tug_6286 * 1.3)), &self.f_mx_832(&self.g_P_5821.r().d[13].get(), &self.g_ik_5827.get(), 0.3));
        if (self.g_s_5815.r().d[10].get() > 0.4) {
            self.f_bar_835_0((X_2_8899 + 1), (Y_2_8900 - 4), 5, 1, &self.g_snow_5830.get(), f64::NAN);
            self.f_bar_835_0((X_2_8899 + 15), (Y_2_8900 - 4), 4, 1, &self.g_snow_5830.get(), f64::NAN);
        }
        i_2_8901 = (self.g_s_5815.r().lamp_.r().get(2) * (1.0 - (self.g_wd_5822.get() * 0.4)));;
        if (i_2_8901 > 0.05) {
            self.f_bar_835_0((X_2_8899 + 16), (Y_2_8900 - 7), 1, 4, &self.g_P_5821.r().d[13].get(), f64::NAN);
            self.f_bar_835_0((X_2_8899 + 15), (Y_2_8900 - 8), 3, 3, &self.f_mx_832(&mat_6296, &self.g_WARM_5841, i_2_8901), f64::NAN);
            let _ = self.g_GL_5834.r().push(R::new(S23 { _0_: Cell::new(((X_2_8899 + 16) as f64)), _1_: Cell::new(((Y_2_8900 - 7) as f64)), _2_: Cell::new(11.0), _3_: Cell::new(self.g_FIRE_5839), _4_: Cell::new(((0.45 * i_2_8901) * (1.0 - (self.g_wd_5822.get() * 0.7)))) }));
            if (self.g_wd_5822.get() < 0.8) {
                d_3_8903 = 1;;
                'l2: while (d_3_8903 < 7) {
                    if (m::sin((((d_3_8903 as f64) * 1.7) - (self.g_t_5816.get() * 1.3))) > (-0.3)) {
                        self.f_bar_835_1(((X_2_8899 + 15) + i64f(m::round(m::sin(((d_3_8903 as f64) + self.g_t_5816.get()))))), ((Y_2_8900 + 1) + d_3_8903), 3, 1, [255.0, 184.0, 96.0], ((0.5 * i_2_8901) * (1.0 - self.g_wd_5822.get())));
                    }
                    d_3_8903 = d_3_8903 + 1;
                }
            }
        }
        if ((self.g_chop_5837.get() > 0.5) || (self.g_g_5819.r().get(6) > 0.4)) {
            self.f_bar_835_0((X_2_8899 - 2), (Y_2_8900 + 1), 5, 1, &self.g_foam_5829.get(), 0.9);
            self.f_bar_835_0((X_2_8899 + 18), (Y_2_8900 + 1), 5, 1, &self.g_foam_5829.get(), 0.7);
        }
    }

    fn f_timber_894(&self) {
        let mut z_6298: R<S17> = <R<S17>>::u();
        let mut v_6299: f64 = f64::NAN;
        let mut X_6300: i64 = 0;
        let mut Y_6301: i64 = 0;
        let mut c1_6302: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6303: Arr<f64> = <Arr<f64>>::u();
        let mut L_6305: i64 = 0;
        z_6298 = self.g_s_5815.r().log_.get();
        v_6299 = (((((3.6 + (7.0 * self.g_g_5819.r().get(6))) + (5.0 * self.g_g_5819.r().get(11))) + (1.5 * self.g_g_5819.r().get(2))) - (2.0 * self.g_g_5819.r().get(4))) - (2.2 * self.g_g_5819.r().get(10)));
        L_6305 = 21;
        if !tr(z_6298.on_.get()) {
            { let t0 = self.g_s_5815.get(); let t1 = t0.d[33].get(); let t2 = (t1 - self.g_dt_5817.get()); t0.d[33].set(t2);  };
            if (self.g_s_5815.r().d[33].get() < 0.0) {
                z_6298.on_.set(1.0);;
                z_6298.x_.set(-27.0);;
            }
            return;
        }
        {  let t3 = z_6298.x_.get(); let t4 = (t3 + (v_6299 * self.g_dt_5817.get())); z_6298.x_.set(t4);  };
        if (z_6298.x_.get() > 132.0) {
            z_6298.on_.set(0.0);;
            self.g_s_5815.r().d[33].set((7.0 - (5.0 * self.g_g_5819.r().get(6))));;
            return;
        }
        X_6300 = i64f(m::round(z_6298.x_.get()));;
        Y_6301 = i64f(m::round(((57.0 - (self.g_lv_5831.get() * 0.55)) + ((0.6 * m::sin(((self.g_t_5816.get() * 1.1) + (z_6298.x_.get() * 0.05)))) * (0.5 + self.g_chop_5837.get())))));;
        c1_6302 = self.f_mx_832(&self.g_P_5821.r().d[9].get(), &self.g_P_5821.r().d[12].get(), 0.35);;
        c2_6303 = self.f_mx_832(&self.g_P_5821.r().d[13].get(), &self.g_P_5821.r().d[9].get(), 0.2);;
        self.f_bar_835_0(X_6300, (Y_6301 - 2), L_6305, 1, &(if ((self.g_s_5815.r().d[10].get() > 0.4) || (self.g_s_5815.r().d[12].get() > 0.6)) { self.g_snow_5830.get() } else { c1_6302.clone() }), f64::NAN);
        self.f_bar_835_0((X_6300 - 1), (Y_6301 - 1), (L_6305 + 1), 1, &c1_6302, f64::NAN);
        self.f_bar_835_0(X_6300, Y_6301, L_6305, 1, &c2_6303, f64::NAN);
        self.f_bar_835_0(((X_6300 + L_6305) - 1), (Y_6301 - 2), 2, 3, &self.f_mx_832(&self.g_P_5821.r().d[12].get(), &self.g_P_5821.r().d[3].get(), 0.2), f64::NAN);
        self.f_q_834_0((X_6300 + L_6305), (Y_6301 - 1), &c2_6303, f64::NAN);
        self.f_bar_835_0((X_6300 + 5), (Y_6301 - 1), 6, 1, &c2_6303, f64::NAN);
        self.f_q_834_0((X_6300 + 5), (Y_6301 - 3), &c2_6303, f64::NAN);
        self.f_bar_835_0((X_6300 + 2), (Y_6301 - 4), 3, 1, &self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_P_5821.r().d[12].get(), 0.2), f64::NAN);
        self.f_bar_835_0((X_6300 - 4), (Y_6301 + 1), (L_6305 + 3), 1, &self.g_foam_5829.get(), 0.55);
        self.f_bar_835_0(((X_6300 + L_6305) + 1), (Y_6301 + 1), 3, 1, &self.g_foam_5829.get(), 0.8);
    }

    fn f_burst_890(&self) {
        let mut a_6257: f64 = f64::NAN;
        let mut n_6258: i64 = 0;
        let mut i_6259: i64 = 0;
        let mut u_6260: f64 = f64::NAN;
        let mut h_6261: f64 = f64::NAN;
        let mut k_6262: i64 = 0;
        let mut p_6263: f64 = f64::NAN;
        let mut y_6264: f64 = f64::NAN;
        let mut x_6265: f64 = f64::NAN;
        a_6257 = (m::max(self.g_g_5819.r().get(11), (self.g_g_5819.r().get(2) * 0.3)) * self.f_sm_830_1(self.g_chop_5837.get(), 0.4, 0.75));
        if (a_6257 < 0.2) {
            return;
        }
        n_6258 = 2;;
        'l1: while (n_6258 < 4) {
            'c1: {
                u_6260 = (self.f_mod_833(((self.g_t_5816.get() * 0.36) + ((n_6258 as f64) * 0.47)), 1) / 0.55);;
                if (u_6260 > 1.0) {
                    break 'c1;
                }
                p_6263 = vg(&self.g_PIER_5790, n_6258);;
                y_6264 = ((self.f_foot_846(p_6263) - ((self.g_lv_5831.get() * (self.f_foot_846(p_6263) - 40.0)) / 18.0)) + 1.0);;
                i_6259 = 0;;
                'l2: while (i_6259 < 9) {
                    h_6261 = ((((((4.0 + (11.0 * self.f_hs_831_0((((i_6259 as f64) * 3.7) + (n_6258 as f64))))) * a_6257) * (if (n_6258 > 2) { 1.0 } else { 0.65 })) * 4.0) * u_6260) * (1.0 - u_6260));;
                    x_6265 = (((p_6263 + ((((i_6259 - 5) as f64) * (0.8 + (1.5 * u_6260))) * (if (n_6258 > 2) { 1.3 } else { 0.8 }))) + (2.4 * (self.f_hs_831_0(((i_6259 as f64) * 5.1)) - 0.5))) - (u_6260 * 3.0));;
                    k_6262 = 0;;
                    'l3: while ((k_6262 as f64) < h_6261) {
                        self.f_bar_835_3((x_6265 + ((((i_6259 - 5) as f64) * 0.15) * (k_6262 as f64))), (y_6264 - (k_6262 as f64)), (if ((k_6262 as f64) < (h_6261 * 0.55)) { 3 } else { (if ((k_6262 as f64) < (h_6261 * 0.8)) { 2 } else { 1 }) }), 1, &(if ((k_6262 as f64) > (h_6261 - 2.0)) { self.g_P_5821.r().d[18].get() } else { self.g_foam_5829.get() }), 0.95);
                        k_6262 = k_6262 + 1;
                    }
                    i_6259 = i_6259 + 1;
                }
            }
            n_6258 = n_6258 + 1;
        }
    }

    fn f_bar_835_11(&self, x_5918: i64, y_5919: f64, w_5920: i64, h_5921: f64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = x_5918;;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while ((j_5924 as f64) < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_bar_835_12(&self, x_5918: f64, y_5919: f64, w_5920: i64, h_5921: f64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while ((j_5924 as f64) < h_5921) {
            i_5925 = 0;
            'l2: while (i_5925 < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_bar_835_13(&self, x_5918: f64, y_5919: f64, w_5920: f64, h_5921: f64, c_5922: &Arr<f64>, a_5923: f64) {
        let mut j_5924: i64 = 0;
        let mut i_5925: i64 = 0;
        let mut x_2_8679: i64 = 0;
        let mut y_2_8680: i64 = 0;
        x_2_8679 = i64f(m::round(x_5918));;
        y_2_8680 = i64f(m::round(y_5919));;
        j_5924 = 0;
        'l1: while ((j_5924 as f64) < h_5921) {
            i_5925 = 0;
            'l2: while ((i_5925 as f64) < w_5920) {
                self.f_q_834_0((x_2_8679 + i_5925), (y_2_8680 + j_5924), &c_5922, a_5923);
                i_5925 = i_5925 + 1;
            }
            j_5924 = j_5924 + 1;
        }
    }

    fn f_lamps_897(&self) {
        let mut i_6324: i64 = 0;
        let mut x_6325: f64 = f64::NAN;
        let mut y_6326: f64 = f64::NAN;
        let mut h_6327: f64 = f64::NAN;
        let mut z_6328: f64 = f64::NAN;
        let mut a_6329: f64 = f64::NAN;
        let mut c_6330: Arr<f64> = <Arr<f64>>::u();
        i_6324 = 0;;
        'l1: while (i_6324 < 3) {
            x_6325 = vg(&self.g_LAMP_5791, i_6324);;
            h_6327 = vg(&([7.0, 9.0, 13.0]), i_6324);;
            y_6326 = (self.g_DK_5795.getf(x_6325) - h_6327);;
            a_6329 = self.g_s_5815.r().lamp_.r().get(i_6324);;
            self.f_bar_835_12(x_6325, y_6326, (if (i_6324 > 1) { 2 } else { 1 }), (h_6327 + 1.0), &self.g_P_5821.r().d[13].get(), f64::NAN);
            z_6328 = vg(&([2.0, 3.0, 4.0]), i_6324);;
            if (i_6324 != 0) {
                x_6325 = (x_6325 - 1.0);;
            }
            c_6330 = self.f_mx_832(&self.f_mx_832(&self.g_P_5821.r().d[15].get(), &self.g_P_5821.r().d[9].get(), 0.2), &Arr::<f64>::of(vec![255.0, 224.0, 136.0]), a_6329);;
            self.f_bar_835_13(x_6325, (y_6326 - z_6328), z_6328, z_6328, &c_6330, f64::NAN);
            if (i_6324 > 1) {
                self.f_bar_835_12(x_6325, (y_6326 - z_6328), 1, z_6328, &self.f_mx_832(&c_6330, &self.g_P_5821.r().d[13].get(), 0.3), f64::NAN);
                self.f_bar_835_12(((x_6325 + z_6328) - 1.0), (y_6326 - z_6328), 1, z_6328, &self.f_mx_832(&c_6330, &self.g_P_5821.r().d[13].get(), 0.3), f64::NAN);
            }
            self.f_bar_835_5((x_6325 - 1.0), ((y_6326 - z_6328) - 1.0), (z_6328 + 2.0), 1, &(if (self.g_s_5815.r().d[10].get() > 0.5) { self.g_snow_5830.get() } else { self.g_P_5821.r().d[13].get() }), f64::NAN);
            if (i_6324 > 1) {
                self.f_bar_835_5((x_6325 + 1.0), ((y_6326 - z_6328) - 2.0), (z_6328 - 2.0), 1, &(if (self.g_s_5815.r().d[10].get() > 0.5) { self.g_snow_5830.get() } else { self.g_P_5821.r().d[13].get() }), f64::NAN);
            }
            if (a_6329 > 0.02) {
                let _ = self.g_GL_5834.r().push(R::new(S23 { _0_: Cell::new((x_6325 + (z_6328 / 2.0))), _1_: Cell::new((y_6326 - (z_6328 / 2.0))), _2_: Cell::new(vg(&([8.0, 13.0, 18.0]), i_6324)), _3_: Cell::new(self.g_FIRE_5839), _4_: Cell::new((a_6329 * (((0.5 * (self.g_wn_5824.get() + self.g_wu_5823.get())) + (0.14 * self.g_wd_5822.get())) + (0.2 * self.g_w_5818.r().get(4))))) }));
            }
            if ((a_6329 > 0.1) && ((self.g_wn_5824.get() + self.g_wu_5823.get()) > 0.1)) {
                let _ = self.g_GL_5834.r().push(R::new(S23 { _0_: Cell::new((x_6325 + (z_6328 / 2.0))), _1_: Cell::new((self.g_DK_5795.getf(vg(&self.g_LAMP_5791, i_6324)) + 3.0)), _2_: Cell::new(vg(&([7.0, 12.0, 18.0]), i_6324)), _3_: Cell::new(self.g_FIRE_5839), _4_: Cell::new(((0.3 * a_6329) * (self.g_wn_5824.get() + (self.g_wu_5823.get() * 0.6)))) }));
            }
            i_6324 = i_6324 + 1;
        }
    }

    fn f_span_896(&self) {
        let mut i_6315: i64 = 0;
        let mut x_6316: i64 = 0;
        let mut y_6317: f64 = f64::NAN;
        let mut a_6318: f64 = f64::NAN;
        let mut b_6319: f64 = f64::NAN;
        let mut c_6320: Arr<f64> = <Arr<f64>>::u();
        let mut m_6321: f64 = f64::NAN;
        let mut u_6322: f64 = f64::NAN;
        let mut v_6323: f64 = f64::NAN;
        let mut a_2_8912: f64 = f64::NAN;
        let mut x_2_8914: f64 = f64::NAN;
        let mut x_4_8916: i64 = 0;
        let mut m_3_8918: f64 = f64::NAN;
        let mut m_4_8919: f64 = f64::NAN;
        let mut m_5_8920: [f64; 4] = <[f64; 4]>::u();
        let mut b_3_8922: i64 = 0;
        let mut y_3_8924: i64 = 0;
        let mut y_4_8925: f64 = f64::NAN;
        let mut u_3_8927: f64 = f64::NAN;
        let mut i_3_8929: i64 = 0;
        self.f_put_879(Sym(184), f64::NAN);
        a_6318 = ((((self.g_wd_5822.get() * (((self.g_w_5818.r().get(0) + (0.75 * self.g_w_5818.r().get(1))) + (0.35 * self.g_w_5818.r().get(2))) + (0.3 * self.g_w_5818.r().get(7)))) + (self.g_sunV_5825.get() * 0.7)) + (self.g_moonV_5826.get() * 0.35)) * (1.0 - (self.g_chop_5837.get() * 0.4)));;
        if (a_6318 > 0.05) {
            c_6320 = (if (self.g_sunV_5825.get() > 0.3) { self.g_low_5828.get() } else { (if (self.g_moonV_5826.get() > 0.3) { self.g_snow_5830.get() } else { self.f_mx_832(&self.g_P_5821.r().d[12].get(), &self.g_low_5828.get(), 0.3) }) });;
            x_6316 = 14;;
            'l1: while (x_6316 < 128) {
                m_6321 = self.g_SZ_5796.get(x_6316);;
                b_6319 = (self.g_DB_5797.get(x_6316) - (i64f(m::round((4.9 * m_6321))) as f64));;
                y_6317 = b_6319;;
                'l2: while (y_6317 < self.g_DB_5797.get(x_6316)) {
                    u_6322 = (m::sin((((((x_6316 as f64) * 0.42) / m_6321) + (self.g_t_5816.get() * 1.5)) + (y_6317 * 0.9))) + m::sin((((((x_6316 as f64) * 0.23) / m_6321) - (self.g_t_5816.get() * 1.1)) + (y_6317 * 0.5))));;
                    if (u_6322 > 1.05) {
                        self.f_q_834_4(x_6316, y_6317, &c_6320, (a_6318 * 0.5));
                    }
                    y_6317 = y_6317 + 1.0;
                }
                x_6316 = x_6316 + 1;
            }
            i_6315 = 2;;
            'l3: while (i_6315 < 4) {
                x_2_8914 = (vg(&self.g_PIER_5790, i_6315) - vg(&([0.0, 0.0, 2.0, 3.0]), i_6315));;
                m_3_8918 = self.f_foot_846(vg(&self.g_PIER_5790, i_6315));;
                y_3_8924 = (i64f(m::round(m_3_8918)) - 16);;
                'l4: while ((y_3_8924 as f64) < (m_3_8918 - 2.0)) {
                    if (m::sin(((((y_3_8924 as f64) * 0.8) + (self.g_t_5816.get() * 1.9)) + m::sin((((y_3_8924 as f64) * 0.3) - self.g_t_5816.get())))) > 0.55) {
                        self.f_bar_835_2((x_2_8914 + 1.0), y_3_8924, (if (i_6315 > 2) { 4 } else { 2 }), 1, &c_6320, (a_6318 * 0.45));
                    }
                    y_3_8924 = y_3_8924 + 1;
                }
                i_6315 = i_6315 + 1;
            }
        }
        self.f_put_879(Sym(185), f64::NAN);
        a_2_8912 = self.g_s_5815.r().d[10].get();;
        if (((a_2_8912 > 0.02) || (self.g_s_5815.r().d[11].get() > 0.02)) || (self.g_s_5815.r().d[12].get() > 0.02)) {
            x_4_8916 = 0;;
            'l5: while (x_4_8916 < 128) {
                y_4_8925 = self.g_DK_5795.get(x_4_8916);;
                m_4_8919 = self.g_SZ_5796.get(x_4_8916);;
                u_3_8927 = self.f_hs_831_0(((x_4_8916 as f64) * 1.7));;
                v_6323 = (if ((m::abs(((x_4_8916 as f64) - self.g_s_5815.r().d[36].get())) < 9.0) && (self.g_s_5815.r().d[39].get() > 0.0)) { self.g_s_5815.r().d[39].get() } else { 0.0 });;
                if (u_3_8927 < ((a_2_8912 * 1.3) - (v_6323 * 1.2))) {
                    b_3_8922 = (if (m_4_8919 > 0.55) { 3 } else { 2 });;
                    self.f_bar_835_10(x_4_8916, (y_4_8925 - 1.0), 1, b_3_8922, &self.g_snow_5830.get(), f64::NAN);
                    if ((m_4_8919 > 0.6) && (self.f_hs_831_0(((x_4_8916 as f64) * 3.1)) < 0.5)) {
                        self.f_q_834_4(x_4_8916, ((y_4_8925 - 1.0) + (b_3_8922 as f64)), &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[4].get(), 0.12), f64::NAN);
                    }
                    self.f_q_834_4(x_4_8916, ((y_4_8925 - (i64f(m::round((1.6 + (5.6 * m_4_8919)))) as f64)) - 1.0), &self.g_snow_5830.get(), f64::NAN);
                    self.f_q_834_4(x_4_8916, (y_4_8925 - (i64f(m::round((1.6 + (5.6 * m_4_8919)))) as f64)), &self.g_snow_5830.get(), f64::NAN);
                }
                if (self.f_hs_831_0(((x_4_8916 as f64) * 2.9)) < (self.g_s_5815.r().d[11].get() * 0.8)) {
                    self.f_q_834_4(x_4_8916, y_4_8925, &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[17].get(), 0.25), f64::NAN);
                    if ((m_4_8919 > 0.55) && (u_3_8927 < 0.6)) {
                        self.f_q_834_4(x_4_8916, (y_4_8925 + 1.0), &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[17].get(), 0.35), f64::NAN);
                    }
                    self.f_q_834_4(x_4_8916, (y_4_8925 - (i64f(m::round((1.6 + (5.6 * m_4_8919)))) as f64)), &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[17].get(), 0.3), f64::NAN);
                }
                if ((self.g_s_5815.r().d[11].get() > 0.1) && (((x_4_8916 as f64) % ((if (m_4_8919 > 0.7) { 4 } else { 3 }) as f64)) == 0.0)) {
                    self.f_bar_835_11(x_4_8916, (self.g_DB_5797.get(x_4_8916) - (i64f(m::round((3.0 * m_4_8919))) as f64)), 1, (self.g_s_5815.r().d[11].get() * (1.0 + ((6.0 * m_4_8919) * self.f_hs_831_1((x_4_8916 * 5))))), &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[18].get(), 0.25), f64::NAN);
                }
                if (u_3_8927 < (self.g_s_5815.r().d[12].get() * 0.75)) {
                    self.f_q_834_4(x_4_8916, (y_4_8925 - 1.0), &self.g_snow_5830.get(), f64::NAN);
                    if (self.f_hs_831_0(((x_4_8916 as f64) * 5.3)) < (self.g_s_5815.r().d[12].get() * 0.5)) {
                        self.f_q_834_4(x_4_8916, (y_4_8925 - 2.0), &self.g_snow_5830.get(), f64::NAN);
                    }
                    if (u_3_8927 < 0.2) {
                        self.f_q_834_4(x_4_8916, ((y_4_8925 - (i64f(m::round((1.6 + (5.6 * m_4_8919)))) as f64)) - 1.0), &self.g_snow_5830.get(), f64::NAN);
                    }
                }
                x_4_8916 = x_4_8916 + 1;
            }
        }
        if (a_2_8912 > 0.3) {
            i_3_8929 = 0;;
            'l6: while (i_3_8929 < self.g_TOPS_5803.tie_.r().len()) {
                m_5_8920 = self.g_TOPS_5803.tie_.r().get(i_3_8929);;
                self.f_bar_835_5(m_5_8920[0], (m_5_8920[1] + ((if (m_5_8920[3] > 1.0) { 0 } else { 1 }) as f64)), m_5_8920[2], (if (m_5_8920[3] > 1.0) { 2 } else { 1 }), &self.g_snow_5830.get(), self.f_sm_830_1(a_2_8912, 0.3, 0.8));
                i_3_8929 = i_3_8929 + 1;
            }
        }
        self.f_lamps_897();
    }

    fn f_stepY_857_0(&self, x_6033: f64) -> i64 {
        return (if (x_6033 >= 121.0) { 47 } else { (if (x_6033 >= 116.0) { 50 } else { (if (x_6033 >= 111.0) { 53 } else { (if (x_6033 >= 106.0) { 56 } else { (if (x_6033 >= 101.0) { 59 } else { 99 }) }) }) }) });
    }

    fn f_water_898(&self) {
        let mut a_6331: f64 = f64::NAN;
        let mut i_6332: i64 = 0;
        let mut m_6333: [f64; 4] = <[f64; 4]>::u();
        let mut u_6334: f64 = f64::NAN;
        let mut y_6335: f64 = f64::NAN;
        let mut y1_6336: f64 = f64::NAN;
        let mut x_6337: f64 = f64::NAN;
        let mut l_6338: i64 = 0;
        let mut z_6339: f64 = f64::NAN;
        let mut k_6340: i64 = 0;
        let mut a_2_8937: f64 = f64::NAN;
        let mut a_3_8938: f64 = f64::NAN;
        let mut i_3_8940: i64 = 0;
        let mut k_3_8943: f64 = f64::NAN;
        let mut u_3_8945: f64 = f64::NAN;
        let mut u_4_8946: i64 = 0;
        let mut u_5_8947: f64 = f64::NAN;
        let mut y1_3_8949: i64 = 0;
        let mut y_3_8951: f64 = f64::NAN;
        let mut x_3_8953: f64 = f64::NAN;
        let mut x_4_8954: i64 = 0;
        a_6331 = (((self.g_r_5820.r().get(5) * 0.9) + (self.g_r_5820.r().get(11) * 0.7)) + (self.g_r_5820.r().get(8) * 0.5));
        if (a_6331 > 0.05) {
            i_6332 = 1;;
            'l1: while (i_6332 < self.g_BE_5804.len()) {
                'c1: {
                    m_6333 = self.g_BE_5804.get(i_6332);;
                    if (m_6333[0] < 14.0) {
                        break 'c1;
                    }
                    k_6340 = 0;;
                    'l2: while (k_6340 < 2) {
                        'c2: {
                            u_6334 = ((self.f_mod_833((((self.g_t_5816.get() * (0.75 + (self.f_hs_831_1(i_6332) * 0.3))) + (self.f_hs_831_1((i_6332 * 3)) * 5.0)) + ((k_6340 as f64) * 0.5)), 1) * 1.15) - 0.15);;
                            y1_6336 = m::min((self.f_foot_846(m_6333[0]) - (self.g_lv_5831.get() * 0.6)), (self.f_stepY_857_0(m_6333[0]) as f64));;
                            if (self.f_hs_831_1(((i_6332 * 7) + k_6340)) > a_6331) {
                                break 'c2;
                            }
                            if (u_6334 < 0.0) {
                                self.f_q_834_3(m_6333[0], (m_6333[1] + m_6333[3]), &self.g_foam_5829.get(), 0.9);
                                break 'c2;
                            }
                            y_6335 = ((m_6333[1] + m_6333[3]) + (((((y1_6336 - m_6333[1]) - m_6333[3]) * u_6334) * u_6334) * 1.2));;
                            x_6337 = (m_6333[0] - ((u_6334 * u_6334) * (2.0 + (5.0 * self.g_r_5820.r().get(11)))));;
                            if (y_6335 < y1_6336) {
                                self.f_bar_835_3(x_6337, y_6335, 1, (1 + i64f(m::round((2.4 * self.g_SZ_5796.getf(m_6333[0]))))), &self.g_foam_5829.get(), 0.95);
                            } else {
                                self.f_bar_835_3((x_6337 - 1.0), y1_6336, 3, 1, &self.g_foam_5829.get(), 0.8);
                                self.f_q_834_3((x_6337 - 2.0), (y1_6336 - 1.0), &self.g_foam_5829.get(), 0.6);
                                self.f_q_834_3((x_6337 + 2.0), (y1_6336 - 1.0), &self.g_foam_5829.get(), 0.6);
                            }
                        }
                        k_6340 = k_6340 + 1;
                    }
                }
                i_6332 = i_6332 + 1;
            }
        }
        a_2_8937 = self.g_r_5820.r().get(6);;
        if (a_2_8937 > 0.03) {
            i_3_8940 = 0;;
            'l3: while (i_3_8940 < self.g_SPT_5881.len()) {
                'c3: {
                    x_3_8953 = self.g_SPT_5881.get(i_3_8940);;
                    z_6339 = self.g_SZ_5796.getf(x_3_8953);;
                    if (self.f_hs_831_0(((i_3_8940 as f64) * 3.1)) > (a_2_8937 * 1.2)) {
                        break 'c3;
                    }
                    y_3_8951 = (self.g_DK_5795.getf(x_3_8953) + 1.0);;
                    y1_3_8949 = i64f(m::round(m::min(((self.f_foot_846(x_3_8953) - ((self.g_lv_5831.get() * (self.f_foot_846(x_3_8953) - 40.0)) / 18.0)) + 1.0), (self.f_stepY_857_0(x_3_8953) as f64))));;
                    l_6338 = (if ((z_6339 > 0.6) && ((i_3_8940 % 3) != 1)) { 2 } else { 1 });;
                    'l4: while (y_3_8951 < (y1_3_8949 as f64)) {
                        'c4: {
                            u_3_8945 = ((y_3_8951 - self.g_DK_5795.getf(x_3_8953)) / 26.0);;
                            k_3_8943 = self.f_mod_833(((((y_3_8951 * 1.0) - (self.g_t_5816.get() * 34.0)) + ((i_3_8940 as f64) * 5.3)) + (3.0 * self.f_hs_831_1(i_3_8940))), (13 + (i_3_8940 % 4)));;
                            if (k_3_8943 < (2.2 + (2.6 * u_3_8945))) {
                                break 'c4;
                            }
                            self.f_bar_835_3((x_3_8953 - (i64f(m::round((u_3_8945 * 2.4))) as f64)), y_3_8951, (if ((k_3_8943 > 9.0) && (l_6338 > 1)) { 1 } else { l_6338 }), 1, &(if (k_3_8943 > 7.0) { self.g_foam_5829.get() } else { self.f_mx_832(&self.g_foam_5829.get(), &self.g_P_5821.r().d[18].get(), 0.4) }), 0.95);
                        }
                        y_3_8951 = y_3_8951 + 1.0;
                    }
                    self.f_bar_835_2((x_3_8953 - 4.0), y1_3_8949, (3 + i64f(m::round((4.0 * z_6339)))), 1, &self.g_foam_5829.get(), 0.95);
                    u_4_8946 = (i64f(m::floor(((self.g_t_5816.get() * 6.0) + ((i_3_8940 as f64) * 1.7)))) % 3);;
                    self.f_q_834_5(((x_3_8953 - 4.0) - (u_4_8946 as f64)), ((y1_3_8949 - 1) - (if (u_4_8946 == 1) { 1 } else { 0 })), &self.g_foam_5829.get(), 0.9);
                    self.f_q_834_5(((x_3_8953 + 1.0) + (u_4_8946 as f64)), ((y1_3_8949 - 1) - (if (u_4_8946 == 2) { 1 } else { 0 })), &self.g_foam_5829.get(), 0.9);
                }
                i_3_8940 = i_3_8940 + 1;
            }
        }
        a_3_8938 = (self.g_r_5820.r().get(6) + (0.5 * self.g_r_5820.r().get(11)));;
        if (a_3_8938 > 0.05) {
            x_4_8954 = 8;;
            'l5: while (x_4_8954 < 128) {
                u_5_8947 = self.f_hs_831_0((((x_4_8954 as f64) * 1.3) + ((i64f(m::floor((self.g_t_5816.get() * 7.0))) as f64) * 3.7)));;
                if (u_5_8947 < (0.45 * a_3_8938)) {
                    self.f_q_834_4(x_4_8954, ((self.g_DK_5795.get(x_4_8954) - 1.0) - ((if (u_5_8947 < (0.14 * a_3_8938)) { 1 } else { 0 }) as f64)), &self.g_foam_5829.get(), 0.85);
                }
                x_4_8954 = x_4_8954 + 1;
            }
        }
    }

    fn f_stepY_857_1(&self, x_6033: i64) -> i64 {
        return (if (x_6033 >= 121) { 47 } else { (if (x_6033 >= 116) { 50 } else { (if (x_6033 >= 111) { 53 } else { (if (x_6033 >= 106) { 56 } else { (if (x_6033 >= 101) { 59 } else { 99 }) }) }) }) });
    }

    fn f_landing_880(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_KC_5838 = self.g_KC_5838.sl();
        let mut l_6150: R<S26> = <R<S26>>::u();
        let mut i_6151: i64 = 0;
        let mut k_6152: f64 = f64::NAN;
        let mut n_6153: i64 = 0;
        let mut m_6154: i64 = 0;
        let mut yl_6155: f64 = f64::NAN;
        let mut a_6156: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8789: i64 = 0;
        let mut n_2_8790: i64 = 0;
        let mut n_4_8792: i64 = 0;
        let mut n_5_8793: i64 = 0;
        let mut n_6_8794: i64 = 0;
        let mut k_2_8795: f64 = f64::NAN;
        let mut k_4_8797: i64 = 0;
        l_6150 = self.g_LY_5801.d[8].get();
        m_6154 = l_6150.n_.r().len();
        yl_6155 = ((61.5 - (self.g_lv_5831.get() * 1.35)) + ((0.5 * m::sin((self.g_t_5816.get() * 1.3))) * (0.6 + self.g_chop_5837.get())));
        a_6156 = self.g_P_5821.r().d[19].get();
        i_6151 = 0;;
        'l1: while (i_6151 < m_6154) {
            'c1: {
                if ((l_6150.y_.r().geti(i_6151) as f64) > yl_6155) {
                    if ((l_6150.y_.r().geti(i_6151) as f64) < (yl_6155 + 1.1)) {
                        n_6153 = l_6150.n_.r().geti(i_6151);;
                        k_6152 = (if (((l_6150.x_.r().geti(i_6151) + i64f(m::floor((self.g_t_5816.get() * 3.0)))) % 7) > 1) { 0.75 } else { 0.2 });;
                        { let t0 = n_6153; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_foam_5829.r().get(0) - (l_g_fb_5.geti(n_6153) as f64)) * k_6152)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (n_6153 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_foam_5829.r().get(1) - (l_g_fb_5.geti((n_6153 + 1)) as f64)) * k_6152)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (n_6153 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_foam_5829.r().get(2) - (l_g_fb_5.geti((n_6153 + 2)) as f64)) * k_6152)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        if ((l_6150.y_.r().geti(i_6151) as f64) < (yl_6155 + 4.0)) {
                            k_2_8795 = (self.g_KI_5800.d[16].get() * 3.0);;
                            n_2_8790 = l_6150.n_.r().geti(i_6151);;
                            { let t9 = n_2_8790; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((l_g_KC_5838.getf(k_2_8795) - (l_g_fb_5.geti(n_2_8790) as f64)) * 0.3)); l_g_fb_5.set(t9, t11);  };
                            { let t12 = (n_2_8790 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((l_g_KC_5838.getf((k_2_8795 + 1.0)) - (l_g_fb_5.geti((n_2_8790 + 1)) as f64)) * 0.3)); l_g_fb_5.set(t12, t14);  };
                            { let t15 = (n_2_8790 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((l_g_KC_5838.getf((k_2_8795 + 2.0)) - (l_g_fb_5.geti((n_2_8790 + 2)) as f64)) * 0.3)); l_g_fb_5.set(t15, t17);  };
                        }
                    }
                    break 'c1;
                }
                k_4_8797 = (l_6150.k_.r().geti(i_6151) * 3);;
                if ((k_4_8797 as f64) == (self.g_KI_5800.d[15].get() * 3.0)) {
                    n_4_8792 = l_6150.n_.r().geti(i_6151);;
                    l_g_fb_5.set(n_4_8792, self.g_P_5821.r().d[16].r().get(0));;
                    l_g_fb_5.set((n_4_8792 + 1), self.g_P_5821.r().d[16].r().get(1));;
                    l_g_fb_5.set((n_4_8792 + 2), self.g_P_5821.r().d[16].r().get(2));;
                    break 'c1;
                }
                n_5_8793 = l_6150.n_.r().geti(i_6151);;
                l_g_fb_5.set(n_5_8793, l_g_KC_5838.get(k_4_8797));;
                l_g_fb_5.set((n_5_8793 + 1), l_g_KC_5838.get((k_4_8797 + 1)));;
                l_g_fb_5.set((n_5_8793 + 2), l_g_KC_5838.get((k_4_8797 + 2)));;
            }
            i_6151 = i_6151 + 1;
        }
        if (((self.g_s_5815.r().d[10].get() > 0.02) || (self.g_s_5815.r().d[11].get() > 0.02)) || (self.g_s_5815.r().d[12].get() > 0.02)) {
            i_2_8789 = 101;;
            'l2: while (i_2_8789 < 128) {
                'c2: {
                    n_6_8794 = self.f_stepY_857_1(i_2_8789);;
                    if ((n_6_8794 as f64) > yl_6155) {
                        break 'c2;
                    }
                    if (self.f_hs_831_0(((i_2_8789 as f64) * 1.9)) < (self.g_s_5815.r().d[10].get() * 1.3)) {
                        self.f_bar_835_0(i_2_8789, (n_6_8794 - 1), 1, 2, &self.g_snow_5830.get(), f64::NAN);
                    } else {
                        if ((self.f_hs_831_0(((i_2_8789 as f64) * 1.9)) < self.g_s_5815.r().d[11].get()) || (self.f_hs_831_0(((i_2_8789 as f64) * 2.7)) < (self.g_s_5815.r().d[12].get() * 0.7))) {
                            self.f_q_834_0(i_2_8789, n_6_8794, &self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[17].get(), (self.g_s_5815.r().d[11].get() * 0.25)), f64::NAN);
                        }
                    }
                }
                i_2_8789 = i_2_8789 + 1;
            }
        }
    }

    fn f_slab_899(&self) {
        let mut i_6341: i64 = 0;
        let mut u_6342: f64 = f64::NAN;
        let mut x_6343: f64 = f64::NAN;
        let mut y_6344: f64 = f64::NAN;
        let mut y1_6345: f64 = f64::NAN;
        let mut a_6346: f64 = f64::NAN;
        let mut i_2_8957: i64 = 0;
        let mut u_3_8959: f64 = f64::NAN;
        let mut x_3_8961: f64 = f64::NAN;
        let mut y_3_8963: f64 = f64::NAN;
        a_6346 = self.g_s_5815.r().d[37].get();
        { let t0 = self.g_s_5815.get(); let t1 = t0.d[37].get(); let t2 = (t1 + self.g_dt_5817.get()); t0.d[37].set(t2);  };
        if ((self.g_s_5815.r().d[10].get() > 0.85) && (self.g_pg_5835.get() == 9.0)) {
            { let t3 = self.g_s_5815.get(); let t4 = t3.d[38].get(); let t5 = (t4 - self.g_dt_5817.get()); t3.d[38].set(t5);  };
            if (self.g_s_5815.r().d[38].get() < 0.0) {
                self.g_s_5815.r().d[38].set(11.0);;
                self.g_s_5815.r().d[37].set(0.0);;
                self.g_s_5815.r().d[36].set(vg(&([76.0, 48.0, 106.0, 84.0]), (i64f(m::floor((self.g_t_5816.get() / 11.0))) % 4)));;
                self.g_s_5815.r().d[39].set(1.0);;
            }
        }
        self.g_s_5815.r().d[39].set(m::max(0.0, (self.g_s_5815.r().d[39].get() - (self.g_dt_5817.get() * 0.13))));;
        if (a_6346 > 2.4) {
            return;
        }
        y1_6345 = (self.f_foot_846(self.g_s_5815.r().d[36].get()) + 1.0);;
        i_6341 = 0;;
        'l1: while (i_6341 < 30) {
            'c1: {
                u_6342 = (a_6346 - (self.f_hs_831_0(((i_6341 as f64) * 1.7)) * 0.45));;
                if (u_6342 < 0.0) {
                    break 'c1;
                }
                x_6343 = ((self.g_s_5815.r().d[36].get() - 8.0) + (self.f_hs_831_0(((i_6341 as f64) * 3.1)) * 16.0));;
                y_6344 = (((self.g_DK_5795.getf(self.g_s_5815.r().d[36].get()) + 1.0) + ((32.0 * u_6342) * u_6342)) + (3.0 * u_6342));;
                if (y_6344 < y1_6345) {
                    self.f_bar_835_3(x_6343, y_6344, (1 + (i_6341 % 3)), (1 + (i_6341 % 2)), &self.g_snow_5830.get(), f64::NAN);
                }
            }
            i_6341 = i_6341 + 1;
        }
        if (a_6346 > 0.95) {
            u_3_8959 = (a_6346 - 0.95);;
            i_2_8957 = 0;;
            'l2: while (i_2_8957 < 12) {
                y_3_8963 = ((y1_6345 - ((12.0 + (self.f_hs_831_1((i_2_8957 * 3)) * 13.0)) * u_3_8959)) + ((22.0 * u_3_8959) * u_3_8959));;
                if (y_3_8963 < (y1_6345 + 1.0)) {
                    self.f_bar_835_3((self.g_s_5815.r().d[36].get() + (((i_2_8957 - 6) as f64) * (1.0 + (1.8 * u_3_8959)))), y_3_8963, (1 + (i_2_8957 % 2)), (1 + (i_2_8957 % 2)), &self.g_foam_5829.get(), f64::NAN);
                }
                i_2_8957 = i_2_8957 + 1;
            }
            if (u_3_8959 < 1.4) {
                x_3_8961 = (5.0 + (u_3_8959 * 9.0));;
                self.f_bar_835_5((self.g_s_5815.r().d[36].get() - x_3_8961), y1_6345, (x_3_8961 * 0.7), 1, &self.g_foam_5829.get(), (1.0 - (u_3_8959 / 1.4)));
                self.f_bar_835_5((self.g_s_5815.r().d[36].get() + (x_3_8961 * 0.3)), (y1_6345 + 1.0), (x_3_8961 * 0.7), 1, &self.g_foam_5829.get(), (1.0 - (u_3_8959 / 1.4)));
            }
        }
    }

    fn f_glo_838_5(&self, cx_5942: f64, cy_5943: f64, r_5944: f64, c_5945: [f64; 3], a_5946: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5947: Ta<f32> = <Ta<f32>>::u();
        let mut n_5948: f64 = f64::NAN;
        let mut x_5949: f64 = f64::NAN;
        let mut y_5950: f64 = f64::NAN;
        let mut d_5951: f64 = f64::NAN;
        let mut i_5952: f64 = f64::NAN;
        let mut cx_2_8688: i64 = 0;
        let mut cy_2_8689: i64 = 0;
        let mut y_3_8691: f64 = f64::NAN;
        let mut x_3_8693: f64 = f64::NAN;
        let mut d_3_8695: f64 = f64::NAN;
        cx_2_8688 = i64f(m::round(cx_5942));;
        cy_2_8689 = i64f(m::round(cy_5943));;
        g_5947 = self.g_GM_5779.get(r_5944);
        n_5948 = ((2.0 * r_5944) + 1.0);
        if (a_5946 <= 0.01) {
            return;
        }
        if !g_5947.clone().some() {
            g_5947 = { let t0 = r_5944; let t1 = Ta::<f32>::new((n_5948 * n_5948)); self.g_GM_5779.set(t0, t1.clone()); t1 };;
            y_5950 = (-r_5944);;
            'l1: while (y_5950 <= r_5944) {
                x_5949 = (-r_5944);;
                'l2: while (x_5949 <= r_5944) {
                    d_5951 = m::max(0.0, (1.0 - (m::sqrt(((x_5949 * x_5949) + (y_5950 * y_5950))) / r_5944)));;
                    g_5947.setf(((((y_5950 + r_5944) * n_5948) + x_5949) + r_5944), ((d_5951 * d_5951) * (1.6 - (0.6 * d_5951))));;
                    x_5949 = x_5949 + 1.0;
                }
                y_5950 = y_5950 + 1.0;
            }
        }
        y_3_8691 = m::max(0.0, ((cy_2_8689 as f64) - r_5944));;
        'l3: while (y_3_8691 <= m::min(((64 - 1) as f64), ((cy_2_8689 as f64) + r_5944))) {
            x_3_8693 = m::max(0.0, ((cx_2_8688 as f64) - r_5944));;
            'l4: while (x_3_8693 <= m::min(((128 - 1) as f64), ((cx_2_8688 as f64) + r_5944))) {
                'c4: {
                    d_3_8695 = (g_5947.getf(((((((y_3_8691 - (cy_2_8689 as f64)) + r_5944) * n_5948) + x_3_8693) - (cx_2_8688 as f64)) + r_5944)) * a_5946);;
                    if !tr(d_3_8695) {
                        break 'c4;
                    }
                    i_5952 = (((y_3_8691 * 128.0) + x_3_8693) * 3.0);;
                    { let t2 = i_5952; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_5945[0] * d_3_8695) * (1.0 - ((l_g_fb_5.getif(i_5952) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_5952 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_5945[1] * d_3_8695) * (1.0 - ((l_g_fb_5.getif((i_5952 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_5952 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_5945[2] * d_3_8695) * (1.0 - ((l_g_fb_5.getif((i_5952 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8693 = x_3_8693 + 1.0;
            }
            y_3_8691 = y_3_8691 + 1.0;
        }
    }

    fn f_withe_902(&self, z_6371: [f64; 5], i_6372: i64, K_6373: &Arr<Arr<f64>>) {
        let mut x_6374: f64 = f64::NAN;
        let mut y_6375: f64 = f64::NAN;
        let mut L_6376: f64 = f64::NAN;
        let mut bk_6377: f64 = f64::NAN;
        let mut gg_6378: f64 = f64::NAN;
        let mut G_6379: f64 = f64::NAN;
        let mut j_6380: i64 = 0;
        let mut k_6381: f64 = f64::NAN;
        let mut a_6382: f64 = f64::NAN;
        let mut lf_6383: i64 = 0;
        let mut c_6384: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6385: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6386: Arr<f64> = <Arr<f64>>::u();
        let mut st_6387: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6388: f64 = f64::NAN;
        let mut wx_6389: i64 = 0;
        let mut ic_6390: Arr<f64> = <Arr<f64>>::u();
        let mut ss_6391: Arr<f64> = <Arr<f64>>::u();
        x_6374 = z_6371[0];
        y_6375 = z_6371[1];
        L_6376 = z_6371[2];
        bk_6377 = z_6371[3];
        gg_6378 = self.f_gust_869(x_6374);
        G_6379 = ((self.g_s_5815.r().d[21].get() * 0.62) + (gg_6378 * 0.55));
        c0_6385 = K_6373.get((if tr(bk_6377) { 0 } else { 2 }));
        c1_6386 = K_6373.get(1);
        st_6387 = self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_ik_5827.get(), 0.45);
        sh_6388 = self.f_hs_831_0(((i_6372 as f64) * 7.7));
        wx_6389 = (if tr(bk_6377) { 2 } else { 3 });
        ic_6390 = self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[17].get(), 0.3);
        ss_6391 = self.f_mx_832(&self.g_snow_5830.get(), &self.g_P_5821.r().d[4].get(), 0.5);
        j_6380 = 0;;
        'l1: while ((j_6380 as f64) < L_6376) {
            'c1: {
                k_6381 = ((j_6380 as f64) / L_6376);;
                a_6382 = ((-((G_6379 * (0.35 + (0.65 * k_6381))))) + ((((0.06 + (0.2 * self.g_s_5815.r().d[21].get())) + (0.12 * gg_6378)) * m::sin((((self.g_s_5815.r().d[20].get() * 1.5) - (k_6381 * 2.6)) + z_6371[4]))) * (0.4 + k_6381)));;
                a_6382 = (a_6382 * (m::min(1.0, (40.0 / (L_6376 + 6.0))) * 1.15));;
                if (a_6382 < (-1.35)) {
                    a_6382 = (-1.35);;
                }
                x_6374 = (x_6374 + m::sin(a_6382));;
                y_6375 = (y_6375 + m::cos(a_6382));;
                if (y_6375 > 62.0) {
                    break 'l1;
                }
                lf_6383 = (i64f(m::floor((((j_6380 as f64) + (sh_6388 * 6.0)) + (2.0 * self.f_hs_831_0(((i64f(m::floor(((j_6380 as f64) / 6.0))) as f64) + ((i_6372 as f64) * 3.1))))))) % 9);;
                c_6384 = (if ((lf_6383 < 7) || !tr(bk_6377)) { c0_6385.clone() } else { c1_6386.clone() });;
                if ((self.g_s_5815.r().d[10].get() > 0.05) && (self.f_hs_831_0(((i64f(m::floor(((j_6380 as f64) / 5.0))) as f64) + ((i_6372 as f64) * 4.7))) < (self.g_s_5815.r().d[10].get() * (if tr(bk_6377) { 0.86 } else { 0.8 })))) {
                    c_6384 = (if tr(bk_6377) { self.g_snow_5830.get() } else { ss_6391.clone() });;
                } else {
                    if (((self.g_s_5815.r().d[11].get() > 0.05) && tr(bk_6377)) && (self.f_hs_831_0(((i64f(m::floor(((j_6380 as f64) / 4.0))) as f64) + ((i_6372 as f64) * 4.7))) < (self.g_s_5815.r().d[11].get() * 0.6))) {
                        c_6384 = ic_6390.clone();;
                    }
                }
                if (k_6381 > 0.9) {
                    self.f_q_834_3(x_6374, y_6375, &c_6384, f64::NAN);
                    break 'c1;
                }
                if ((lf_6383 == 8) && tr(bk_6377)) {
                    self.f_q_834_3(x_6374, y_6375, &c1_6386, f64::NAN);
                } else {
                    self.f_bar_835_3((x_6374 - ((if (lf_6383 < 4) { 1 } else { 0 }) as f64)), y_6375, wx_6389, 1, &c_6384, f64::NAN);
                }
            }
            j_6380 = j_6380 + 1;
        }
    }

    fn f_willow_900(&self) {
        let mut i_6347: i64 = 0;
        let mut x_6349: i64 = 0;
        let mut y_6350: i64 = 0;
        let mut W0_6354: f64 = f64::NAN;
        let mut K_6355: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fog_6359: f64 = f64::NAN;
        let mut rl_6360: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6361: f64 = f64::NAN;
        let mut dn_6362: f64 = f64::NAN;
        let mut sag_6363: f64 = f64::NAN;
        let mut b_6368: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        W0_6354 = self.g_s_5815.r().d[21].get();
        fog_6359 = (0.2 * self.g_w_5818.r().get(4));
        rl_6360 = (if ((self.g_sunV_5825.get() + self.g_s_5815.r().d[27].get()) > self.g_moonV_5826.get()) { self.g_low_5828.get() } else { self.g_snow_5830.get() });
        ra_6361 = m::max(m::max((self.g_sunV_5825.get() * 0.5), (self.g_moonV_5826.get() * 0.35)), (self.g_s_5815.r().d[27].get() * 0.45));
        dn_6362 = (self.g_wn_5824.get() * 0.12);
        sag_6363 = ((self.g_s_5815.r().d[10].get() * 0.0) + (self.g_s_5815.r().d[11].get() * 0.1));
        b_6368 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_P_5821.r().d[12].get(), 0.36), self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_P_5821.r().d[14].get(), 0.12), self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_ik_5827.get(), 0.25)]);
        K_6355 = b_6368.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6369: Arr<f64> = b0_; let mut i_6370: i64 = b1_;         return self.f_mx_832(&self.f_mx_832(&c_6369, &self.g_P_5821.r().d[7].get(), fog_6359), &rl_6360, (ra_6361 * vg(&([0.6, 0.25, 0.05]), i_6370)));
 });;
        x_6349 = 104;;
        'l1: while (x_6349 < 128) {
            y_6350 = i64f(m::round((3.4 * m::pow((((x_6349 - 102) as f64) / 26.0), 1.6))));;
            self.f_bar_835_0(x_6349, y_6350, 1, (if (x_6349 > 114) { 2 } else { 1 }), &self.f_mx_832(&self.g_P_5821.r().d[13].get(), &self.g_ik_5827.get(), 0.25), f64::NAN);
            if ((self.g_s_5815.r().d[10].get() > 0.4) && (y_6350 > 0)) {
                self.f_q_834_0(x_6349, (y_6350 - 1), &self.g_snow_5830.get(), f64::NAN);
            }
            x_6349 = x_6349 + 1;
        }
        i_6347 = 0;;
        'l2: while (i_6347 < self.g_WIL_5814.len()) {
            self.f_withe_902(self.g_WIL_5814.get(i_6347), i_6347, &K_6355);
            i_6347 = i_6347 + 1;
        }
    }

    fn f_leaves_903(&self) {
        let mut A_6392: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_6393: i64 = 0;
        let mut p_6394: R<S16> = <R<S16>>::u();
        let mut c_6395: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut want_6396: f64 = f64::NAN;
        A_6392 = self.g_s_5815.r().leaf_.get();
        want_6396 = (if (self.g_pg_5835.get() == 2.0) { 0.16 } else { (if (self.g_pg_5835.get() == 11.0) { 0.3 } else { (if (self.g_pg_5835.get() < 2.0) { 1.5 } else { (if (self.g_pg_5835.get() == 3.0) { 2.6 } else { 99.0 }) }) }) });
        { let t0 = self.g_s_5815.get(); let t1 = t0.d[32].get(); let t2 = (t1 - self.g_dt_5817.get()); t0.d[32].set(t2);  };
        if (self.g_s_5815.r().d[32].get() < 0.0) {
            { let t3 = self.g_s_5815.get(); let t4 = (want_6396 * (0.6 + (0.8 * self.f_hs_831_0(self.g_t_5816.get())))); t3.d[32].set(t4); };
            if ((want_6396 < 50.0) && (A_6392.len() < 44)) {
                let _ = A_6392.clone().push({ let t5: f64 = (104.0 + (self.f_hs_831_0((self.g_t_5816.get() * 3.0)) * 26.0)); let t6: f64 = (4.0 + (self.f_hs_831_0((self.g_t_5816.get() * 7.0)) * 34.0)); let t7: f64 = (-2.5); let t8: f64 = 3.5; let t9: f64 = (self.f_hs_831_0((self.g_t_5816.get() * 9.0)) * 6.0); let t10: f64 = 0.0; let t11: f64 = (45.0 + (self.f_hs_831_0((self.g_t_5816.get() * 11.0)) * 17.5)); let t12: f64 = (i64f(m::floor((self.f_hs_831_0((self.g_t_5816.get() * 5.0)) * 3.0))) as f64); R::new(S16 { x_: Cell::new(t5), y_: Cell::new(t6), v_: Cell::new(t7), u_: Cell::new(t8), a_: Cell::new(t9), on_: Cell::new(t10), l_: Cell::new(t11), k_: Cell::new(t12) }) });
            }
        }
        c_6395 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_P_5821.r().d[12].get(), 0.6), self.f_mx_832(&self.g_P_5821.r().d[16].get(), &self.g_P_5821.r().d[12].get(), 0.25), self.f_mx_832(&self.g_P_5821.r().d[12].get(), &Arr::<f64>::of(vec![250.0, 226.0, 90.0]), 0.4)]);;
        i_6393 = (A_6392.len() - 1);;
        'l1: while (i_6393 >= 0) {
            'c1: {
                p_6394 = A_6392.get(i_6393);;
                {  let t13 = p_6394.a_.get(); let t14 = (t13 + (self.g_dt_5817.get() * (2.0 + (2.0 * self.g_s_5815.r().d[21].get())))); p_6394.a_.set(t14);  };
                if !tr(p_6394.on_.get()) {
                    {  let t15 = p_6394.v_.get(); let t16 = (t15 + ((((-((3.0 + ((52.0 * self.g_s_5815.r().d[21].get()) * (0.7 + (0.5 * self.f_gust_869(p_6394.x_.get()))))))) - p_6394.v_.get()) * self.g_dt_5817.get()) * 1.4)); p_6394.v_.set(t16);  };
                    {  let t17 = p_6394.u_.get(); let t18 = (t17 + (((((5.5 + ((7.0 * m::sin((p_6394.a_.get() * 1.3))) * (0.5 + self.g_s_5815.r().d[21].get()))) - (1.5 * m::min(1.0, self.g_s_5815.r().d[21].get()))) - p_6394.u_.get()) * self.g_dt_5817.get()) * 2.0)); p_6394.u_.set(t18);  };
                    {  let t19 = p_6394.x_.get(); let t20 = (t19 + ((p_6394.v_.get() + (5.0 * m::sin(p_6394.a_.get()))) * self.g_dt_5817.get())); p_6394.x_.set(t20);  };
                    {  let t21 = p_6394.y_.get(); let t22 = (t21 + (p_6394.u_.get() * self.g_dt_5817.get())); p_6394.y_.set(t22);  };
                    if (p_6394.y_.get() > p_6394.l_.get()) {
                        p_6394.on_.set(1.0);;
                    }
                    if (p_6394.y_.get() < 0.0) {
                        p_6394.u_.set(3.0);;
                    }
                } else {
                    {  let t23 = p_6394.x_.get(); let t24 = (t23 + ((self.g_dt_5817.get() * (2.0 + ((p_6394.y_.get() - 42.0) * 0.16))) * ((0.6 + (self.g_g_5819.r().get(6) * 2.0)) + self.g_g_5819.r().get(11)))); p_6394.x_.set(t24);  };
                }
                if ((p_6394.x_.get() < -4.0) || (p_6394.x_.get() > 131.0)) {
                    let _ = A_6392.splice((i_6393 as f64), 1.0, vec![]);
                    break 'c1;
                }
                if tr(p_6394.on_.get()) {
                    self.f_bar_835_3(p_6394.x_.get(), p_6394.y_.get(), 2, 1, &c_6395.getf(p_6394.k_.get()), f64::NAN);
                    break 'c1;
                }
                if ((i64f(m::floor((p_6394.a_.get() * 1.6))) % 2) != 0) {
                    self.f_bar_835_3(p_6394.x_.get(), p_6394.y_.get(), 3, 1, &c_6395.getf(p_6394.k_.get()), f64::NAN);
                } else {
                    self.f_bar_835_3(p_6394.x_.get(), p_6394.y_.get(), 1, 2, &c_6395.getf(p_6394.k_.get()), f64::NAN);
                    self.f_q_834_3((p_6394.x_.get() + 1.0), p_6394.y_.get(), &c_6395.getf(p_6394.k_.get()), f64::NAN);
                }
            }
            i_6393 = i_6393 - 1;
        }
    }

    fn f_veil_905(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6398: f64 = f64::NAN;
        let mut x_6399: i64 = 0;
        let mut y_6400: i64 = 0;
        let mut i_6401: i64 = 0;
        let mut v_6402: f64 = f64::NAN;
        let mut c_6403: Arr<f64> = <Arr<f64>>::u();
        let mut X_6404: f64 = f64::NAN;
        let mut n_6405: i64 = 0;
        let mut m_6406: f64 = f64::NAN;
        let mut L_6407: i64 = 0;
        let mut u_6408: f64 = f64::NAN;
        let mut j_6409: i64 = 0;
        let mut x_2_8970: i64 = 0;
        let mut y_3_8973: f64 = f64::NAN;
        a_6398 = self.g_w_5818.r().get(4);
        if (a_6398 < 0.02) {
            return;
        }
        c_6403 = self.f_mx_832(&self.g_P_5821.r().d[7].get(), &self.g_P_5821.r().d[6].get(), 0.25);;
        m_6406 = (0.09 * m::sin((self.g_t_5816.get() * 0.22)));;
        x_6399 = 0;;
        'l1: while (x_6399 < 128) {
            v_6402 = (a_6398 * self.f_clamp_828_1((self.g_FM_5887.get(x_6399) + (m_6406 * (1.0 - (((x_6399 - 50).abs() as f64) / 60.0)))), 0.03, 0.9));;
            y_6400 = 4;; n_6405 = (((4 * 128) + x_6399) * 3);;
            'l2: while (y_6400 < 64) {
                u_6408 = (if (y_6400 > 50) { (v_6402 * (1.0 - (((y_6400 - 50) as f64) * 0.035))) } else { (if (y_6400 < 28) { ((v_6402 * ((y_6400 - 4) as f64)) / 24.0) } else { v_6402 }) });
                { let t0 = n_6405; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6403.get(0) - (l_g_fb_5.geti(n_6405) as f64)) * u_6408)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (n_6405 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6403.get(1) - (l_g_fb_5.geti((n_6405 + 1)) as f64)) * u_6408)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (n_6405 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6403.get(2) - (l_g_fb_5.geti((n_6405 + 2)) as f64)) * u_6408)); l_g_fb_5.set(t6, t8);  };
                y_6400 = y_6400 + 1; n_6405 = (n_6405 + (128 * 3));;
            }
            x_6399 = x_6399 + 1;
        }
        i_6401 = 0;;
        'l3: while (i_6401 < 5) {
            L_6407 = 96;;
            X_6404 = (self.f_mod_833(((self.f_hs_831_1((i_6401 * 3)) * 230.0) + (self.g_t_5816.get() * (2.2 + ((i_6401 as f64) * 0.7)))), 236) - 100.0);;
            y_3_8973 = vg(&([27.0, 36.0, 42.0, 47.0, 54.0]), i_6401);;
            j_6409 = 0;
            'l4: while (j_6409 < 5) {
                x_2_8970 = 0.max(i64f(m::floor((X_6404 + (((j_6409 % 3) * 7) as f64)))));;
                'l5: while ((x_2_8970 as f64) < m::min(128.0, ((X_6404 + (L_6407 as f64)) - (((j_6409 * 5) % 11) as f64)))) {
                    self.f_q_834_4(x_2_8970, (y_3_8973 + (j_6409 as f64)), &self.f_mx_832(&c_6403, &self.g_P_5821.r().d[3].get(), 0.25), (((m::sin(((((x_2_8970 as f64) - X_6404) / (L_6407 as f64)) * 3.141592653589793)) * vg(&([0.3, 0.7, 0.85, 0.6, 0.3]), j_6409)) * a_6398) * 0.62));
                    x_2_8970 = x_2_8970 + 1;
                }
                j_6409 = j_6409 + 1;
            }
            i_6401 = i_6401 + 1;
        }
    }

    fn f_shadow_906(&self) {
        let l_g_SHT_5889 = self.g_SHT_5889.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6410: f64 = f64::NAN;
        let mut x_6411: i64 = 0;
        let mut y_6412: i64 = 0;
        let mut v_6413: f64 = f64::NAN;
        let mut n_6414: i64 = 0;
        let mut x_2_8979: i64 = 0;
        a_6410 = (self.g_w_5818.r().get(1) * (((0.36 * self.g_wd_5822.get()) + (0.28 * self.g_wn_5824.get())) + (0.26 * self.g_wu_5823.get())));
        if (a_6410 < 0.02) {
            return;
        }
        x_6411 = 0;;
        'l1: while (x_6411 < 260) {
            { let t0 = x_6411; let t1 = (a_6410 * self.f_sm_830_1(m::sin(((((x_6411 as f64) - self.g_s_5815.r().d[18].get()) * 6.283185307179586) / 118.0)), (-0.12), 0.2)); l_g_SHT_5889.set(t0, t1); };
            x_6411 = x_6411 + 1;
        }
        y_6412 = 2;;
        'l2: while (y_6412 < 64) {
            x_2_8979 = (if (y_6412 < 17) { 104 } else { 0 });; n_6414 = (((y_6412 * 128) + x_2_8979) * 3);;
            'l3: while (x_2_8979 < 128) {
                'c3: {
                    v_6413 = l_g_SHT_5889.get((x_2_8979 + (i32f(((y_6412 as f64) * 0.7)) | i32i(0))));;
                    if ((v_6413 < 0.01) || ((x_2_8979 < 104) && ((y_6412 as f64) < self.g_DK_5795.get(x_2_8979)))) {
                        break 'c3;
                    }
                    { let t2 = n_6414; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * (1.0 - (v_6413 * 1.05))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (n_6414 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_6413 * 0.95))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (n_6414 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (1.0 - (v_6413 * 0.7))); l_g_fb_5.set(t8, t10);  };
                }
                x_2_8979 = x_2_8979 + 1; n_6414 = (n_6414 + 3);;
            }
            y_6412 = y_6412 + 1;
        }
    }

    fn f_clamp_828_3(&self, v_5897: i64, a_5898: i64, b_5899: i64) -> i64 {
        return (if (v_5897 < a_5898) { a_5898 } else { (if (v_5897 > b_5899) { b_5899 } else { v_5897 }) });
    }

    fn f_surf_910(&self, x_6440: f64, n_6441: f64) -> f64 {
        let mut k_6442: i64 = 0;
        k_6442 = self.f_clamp_828_3(i64f(m::floor(x_6440)), 0, 127);
        return (if (n_6441 < 0.4) { (self.g_DK_5795.get(k_6442) - 1.0) } else { (if (((n_6441 < 0.5) && (x_6440 > 73.0)) && (x_6440 < 86.0)) { (46.0 - (self.g_lv_5831.get() * 0.6)) } else { m::min((self.f_stepY_857_1(k_6442) as f64), ((45.0 + (n_6441 * 18.0)) - (self.g_lv_5831.get() * 0.6))) }) });
    }

    fn f_falling_911(&self) {
        let mut pale_6443: Arr<f64> = <Arr<f64>>::u();
        let mut i_6444: i64 = 0;
        let mut j_6445: f64 = f64::NAN;
        let mut u_6446: f64 = f64::NAN;
        let mut l_6447: i64 = 0;
        let mut x_6448: f64 = f64::NAN;
        let mut y_6449: f64 = f64::NAN;
        let mut v_6450: f64 = f64::NAN;
        let mut a_6451: f64 = f64::NAN;
        let mut i_3_8989: i64 = 0;
        let mut i_4_8990: i64 = 0;
        let mut u_2_8991: f64 = f64::NAN;
        let mut u_4_8993: f64 = f64::NAN;
        let mut u_5_8994: f64 = f64::NAN;
        let mut l_3_8996: i64 = 0;
        let mut l_4_8997: i64 = 0;
        let mut a_2_8998: f64 = f64::NAN;
        let mut x_3_9001: i64 = 0;
        let mut x_4_9002: f64 = f64::NAN;
        let mut y_3_9004: i64 = 0;
        let mut y_4_9005: f64 = f64::NAN;
        let mut v_3_9007: i64 = 0;
        let mut v_4_9008: i64 = 0;
        let mut j_3_9010: i64 = 0;
        pale_6443 = self.f_mx_832(&self.g_P_5821.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5822.get()));
        if self.f_live_908(Sym(186), self.g_r_5820.r().get(7)) {
            i_6444 = 0;;
            'l1: while (i_6444 < 60) {
                'c1: {
                    u_6446 = ((self.g_t_5816.get() * (0.95 + (((i_6444 % 5) as f64) * 0.06))) + (((i_6444 as f64) * 0.618034) % 1.0));;
                    l_6447 = i64f(m::floor(u_6446));;
                    if !tr(self.f_drops_907_0(Sym(186), i_6444, l_6447, self.g_r_5820.r().get(7))) {
                        break 'c1;
                    }
                    u_6446 = (u_6446 - (l_6447 as f64));;
                    a_6451 = self.f_hs_831_0((((i_6444 as f64) * 2.3) + (l_6447 as f64)));;
                    x_6448 = (self.f_hs_831_0((((i_6444 as f64) * 1.9) + ((l_6447 as f64) * 3.7))) * 132.0);;
                    y_6449 = self.f_surf_910(x_6448, a_6451);;
                    v_6450 = 0.6;;
                    if (u_6446 < v_6450) {
                        j_6445 = (x_6448 + (6.0 * (1.0 - (u_6446 / v_6450))));;
                        a_2_8998 = (-4.0 + (((y_6449 + 4.0) * u_6446) / v_6450));;
                    } else {
                        u_2_8991 = ((u_6446 - v_6450) / (1.0 - v_6450));;
                        if (((a_6451 >= 0.5) && (y_6449 > 43.0)) && ((self.f_stepY_857_1(self.f_clamp_828_3(i64f(m::floor(x_6448)), 0, 127)) as f64) > y_6449)) {
                            if (u_2_8991 < 0.6) {
                                self.f_bar_835_5(((x_6448 - 1.0) - (u_2_8991 * 3.0)), y_6449, (3.0 + (u_2_8991 * 6.0)), 1, &self.g_foam_5829.get(), (0.9 - u_2_8991));
                                self.f_bar_835_3(x_6448, (y_6449 - (4.0 * u_2_8991)), 1, 2, &self.g_foam_5829.get(), f64::NAN);
                            }
                            break 'c1;
                        }
                        j_6445 = (x_6448 - (((self.f_hs_831_1(((i_6444 * 3) + l_6447)) - 0.25) * 12.0) * u_2_8991));;
                        a_2_8998 = (y_6449 - ((((5.0 + (6.0 * self.f_hs_831_1(i_6444))) * 4.0) * u_2_8991) * (1.0 - u_2_8991)));;
                    }
                    self.f_bar_835_3(j_6445, a_2_8998, 2, 2, &pale_6443, f64::NAN);
                }
                i_6444 = i_6444 + 1;
            }
        }
        if self.f_live_908(Sym(187), self.g_r_5820.r().get(8)) {
            i_3_8989 = 0;;
            'l2: while (i_3_8989 < 78) {
                'c2: {
                    v_3_9007 = (if ((i_3_8989 % 2) != 0) { 40 } else { 54 });;
                    u_4_8993 = (((self.g_t_5816.get() * (v_3_9007 as f64)) / 84.0) + (((i_3_8989 as f64) * 0.618034) % 1.0));;
                    l_3_8996 = i64f(m::floor(u_4_8993));;
                    if !tr(self.f_drops_907_0(Sym(187), i_3_8989, l_3_8996, self.g_r_5820.r().get(8))) {
                        break 'c2;
                    }
                    y_3_9004 = (i64f(m::floor(((u_4_8993 - (l_3_8996 as f64)) * 84.0))) - 10);;
                    x_3_9001 = i64f(m::floor(((self.f_hs_831_0((((i_3_8989 as f64) * 1.9) + ((l_3_8996 as f64) * 3.7))) * 160.0) - (((y_3_9004 + 10) as f64) * 0.4))));;
                    if (y_3_9004 > (62 - ((i_3_8989 * 7) % 11))) {
                        break 'c2;
                    }
                    if ((i_3_8989 % 2) != 0) {
                        self.f_bar_835_0(x_3_9001, y_3_9004, 2, 1, &pale_6443, 0.9);
                        self.f_q_834_0(x_3_9001, (y_3_9004 + 1), &pale_6443, 0.7);
                    } else {
                        j_3_9010 = 0;;
                        'l3: while (j_3_9010 < 4) {
                            self.f_q_834_0((x_3_9001 - i64f(m::floor(((j_3_9010 as f64) * 0.5)))), (y_3_9004 + j_3_9010), &pale_6443, 0.55);
                            j_3_9010 = j_3_9010 + 1;
                        }
                    }
                }
                i_3_8989 = i_3_8989 + 1;
            }
        }
        if self.f_live_908(Sym(135), self.g_r_5820.r().get(9)) {
            i_4_8990 = 0;;
            'l4: while (i_4_8990 < 84) {
                'c4: {
                    v_4_9008 = (7 + (i_4_8990 % 6));;
                    u_5_8994 = (((self.g_t_5816.get() * (v_4_9008 as f64)) / 74.0) + (((i_4_8990 as f64) * 0.7549) % 1.0));;
                    l_4_8997 = i64f(m::floor(u_5_8994));;
                    if !tr(self.f_drops_907_0(Sym(135), i_4_8990, l_4_8997, self.g_r_5820.r().get(9))) {
                        break 'c4;
                    }
                    y_4_9005 = (((u_5_8994 - (l_4_8997 as f64)) * 74.0) - 4.0);;
                    x_4_9002 = ((((self.f_hs_831_0((((i_4_8990 as f64) * 1.9) + ((l_4_8997 as f64) * 3.7))) * 138.0) - 2.0) + (m::sin(((self.g_t_5816.get() * 0.7) + (i_4_8990 as f64))) * 2.4)) - (y_4_9005 * 0.08));;
                    if (y_4_9005 > ((63 - ((i_4_8990 * 7) % 12)) as f64)) {
                        break 'c4;
                    }
                    if ((i_4_8990 % 5) < 2) {
                        self.f_bar_835_3(x_4_9002, y_4_9005, 2, 2, &pale_6443, f64::NAN);
                    } else {
                        self.f_q_834_3(x_4_9002, y_4_9005, &pale_6443, 0.95);
                    }
                }
                i_4_8990 = i_4_8990 + 1;
            }
        }
    }

    fn f_anon_915(&self, c_6459: &R<S9>, o_6460: &R<S0>) {
        let mut k_6461: R<S12> = <R<S12>>::u();
        let mut i_6462: i64 = 0;
        let mut wi_6463: f64 = f64::NAN;
        k_6461 = self.f_wk_88(&c_6459, &o_6460);
        wi_6463 = { let t0 = o_6460.wind_.get(); if tr(t0) { t0 } else { 0.0 } };
        self.g_T3_5836.set(((if (o_6460.tod_.get() == Sym(131)) { 1 } else { (if (o_6460.tod_.get() == Sym(132)) { 2 } else { 0 }) }) as f64));;
        self.g_pg_5835.set(({ let x_ = o_6460.page_.get(); self.g_ORDER_5846.index_by(|y| *y == x_) } as f64));;
        self.g_s_5815.set(c_6459.st_.r().brs_.get());;
        if (self.g_pg_5835.get() < 0.0) {
            self.g_pg_5835.set(((if (o_6460.wx_.get() == Sym(133)) { 5 } else { (if (o_6460.wx_.get() == Sym(135)) { 9 } else { (if (o_6460.wx_.get() == Sym(134)) { 11 } else { (if (wi_6463 >= ((if (self.g_s_5815.get().some() && (self.g_s_5815.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6460.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_dt_5817.set(m::min(0.1, { let t1 = c_6459.dt_.get(); if tr(t1) { t1 } else { 0.0 } }));;
        self.g_s_5815.set({ let t2 = c_6459.st_.r().brs_.get(); if t2.some() { t2 } else { { let t3 = c_6459.st_.get(); let t4 = self.f_init_867(); t3.brs_.set(t4.clone()); t4 } } });;
        self.f_step_868(&o_6460);
        self.g_GL_5834.set(Arr::<R<S23>>::of(vec![]));;
        self.g_hz_5833.set(m::min(0.94, self.f_by_865(&Arr::<f64>::of(vec![0.12, 0.06, 0.04, 0.16, 0.84, 0.42, 0.68, 0.08, 0.42, 0.16, 0.12, 0.3]))));;
        self.f_sky_870();
        self.f_clouds_872();
        self.f_rainbow_875();
        self.f_works_876();
        self.f_inks_878();
        self.f_put_879(Sym(160), f64::NAN);
        self.f_farsnow_882();
        self.f_windows_881();
        self.f_smoke_883();
        self.f_river_885();
        self.f_sails_884();
        self.f_rains_912(1);
        self.f_put_879(Sym(179), 1.0);
        self.f_curls_888(0);
        self.f_put_879(Sym(180), 1.0);
        self.f_curls_888(1);
        if ((self.g_s_5815.r().d[35].get() > 0.02) || (self.g_T3_5836.get() == 2.0)) {
            self.f_lanterns_895(0);
        }
        self.f_put_879(Sym(182), 1.0);
        self.f_swells_889(0);
        self.f_boats_893();
        self.f_curls_888(2);
        self.f_timber_894();
        self.f_put_879(Sym(183), 1.0);
        self.f_curls_888(3);
        self.f_burst_890();
        self.f_swells_889(1);
        self.f_span_896();
        self.f_water_898();
        self.f_landing_880();
        self.f_slab_899();
        self.f_lanterns_895(1);
        i_6462 = 0;;
        'l1: while (i_6462 < self.g_GL_5834.r().len()) {
            self.f_glo_838_5(self.g_GL_5834.r().at(i_6462)._0_.get(), self.g_GL_5834.r().at(i_6462)._1_.get(), self.g_GL_5834.r().at(i_6462)._2_.get(), self.g_GL_5834.r().at(i_6462)._3_.get(), self.g_GL_5834.r().at(i_6462)._4_.get());
            i_6462 = i_6462 + 1;
        }
        self.f_willow_900();
        self.f_leaves_903();
        self.f_veil_905();
        self.f_shadow_906();
        self.f_rains_912(0);
        self.f_falling_911();
    }

    fn f___frame_918(&self, op_6465: f64, t_6466: f64, dt_6467: f64, tod_6468: Sym, wx_6469: Sym, wind_6470: f64, page_6471: Sym, haze_6472: f64, lights_6473: bool, k_6474: f64, tt_6475: f64, p_6476: f64) {
        let mut o_6477: R<S0> = <R<S0>>::u();
        let mut a_6478: R<S1> = <R<S1>>::u();
        let mut q_6479: R<S2> = <R<S2>>::u();
        let mut q_2_9011: R<S2> = <R<S2>>::u();
        let mut q_4_9013: R<S2> = <R<S2>>::u();
        let mut a_2_9014: R<S1> = <R<S1>>::u();
        let mut a_3_9015: R<S1> = <R<S1>>::u();
        let mut a_4_9016: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_917();
        }
        if (op_6465 == 9.0) {
            self.f_anon_611();
            self.g___c_312.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), brs_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6477 = R::new(S0 { tod_: Cell::new(tod_6468), wx_: Cell::new(wx_6469), wind_: Cell::new(wind_6470), haze_: Cell::new(haze_6472), lights_: Cell::new(lights_6473), future_: Cell::new(wx_6469), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6471) });
        self.g___c_312.t_.set(t_6466);;
        self.g___c_312.dt_.set(dt_6467);;
        if (op_6465 == 1.0) {
            q_6479 = self.f_evCtx_154(&o_6477, &self.g___c_312);;
            a_6478 = R::new(S1 { d_: JC::new(self.g___evd_316.getf(k_6474)), t0_: Cell::new(t_6466), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6475), skip_: Cell::new(false) });;
            self.g___c_312.st_.r().ev_.r().act_.set(a_6478.clone());;
            if (a_6478.d_.r().start_.get()).some() {
                self.call3((a_6478.d_.r().start_.get()), &a_6478.clone(), &q_6479.clone(), &self.g___c_312.clone());
            }
            self.g___skip_314.set(a_6478.skip_.get());;
            self.g___dur_315.set(a_6478.dur_.get());;
            if a_6478.skip_.get() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6465 == 2.0) {
            a_2_9014 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_2_9014.clone().some() {
                a_2_9014.tt_.set(tt_6475);;
                a_2_9014.p_.set(p_6476);;
                if (a_2_9014.d_.r().draw_.get()).some() {
                    q_2_9011 = self.f_evCtx_154(&o_6477, &self.g___c_312);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call4((a_2_9014.d_.r().draw_.get()), &a_2_9014.clone(), &q_2_9011.clone(), &self.g___c_312.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6465 == 3.0) {
            a_3_9015 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_3_9015.clone().some() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9015.d_.r().end_.get()).some() {
                    q_4_9013 = self.f_evCtx_154(&o_6477, &self.g___c_312);;
                    self.call5((a_3_9015.d_.r().end_.get()), &a_3_9015.clone(), &q_4_9013.clone(), &self.g___c_312.clone());
                }
            }
            return;
        }
        a_4_9016 = self.g___c_312.st_.r().ev_.r().act_.get();;
        if a_4_9016.clone().some() {
            a_4_9016.tt_.set(tt_6475);;
            a_4_9016.p_.set(p_6476);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_915(&self.g___c_312, &o_6477);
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
        let mut n_2_8232: f64 = f64::NAN;
        n_2_8232 = (m::sin(((n_5075 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8232 - (i64f(m::floor(n_2_8232)) as f64));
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

    fn f_anon_859(&self) {
        let l_g_NT_5808 = self.g_NT_5808.sl();
        let mut x_6034: i64 = 0;
        let mut y_6035: i64 = 0;
        let mut a_6036: i64 = 0;
        let mut b_6037: f64 = f64::NAN;
        let mut c_6038: f64 = f64::NAN;
        let mut b_2_8706: f64 = f64::NAN;
        y_6035 = 0;;
        'l1: while (y_6035 < 64) {
            let _ = self.g_ISC_5809.push((1.0 / (2.2 + ((0.max((y_6035 - 42)) as f64) * 0.24))));
            let _ = self.g_RSP_5810.push((0.35 + ((0.max((y_6035 - 42)) as f64) * 0.075)));
            x_6034 = 0;;
            'l2: while (x_6034 < 256) {
                a_6036 = (i32i(x_6034) >> (2 & 31));;
                b_6037 = (((i32i(x_6034) & i32i(3)) as f64) / 4.0);;
                b_2_8706 = ((b_6037 * b_6037) * (3.0 - (2.0 * b_6037)));;
                c_6038 = self.f_lerp_829(self.f_hs_831_0((((a_6036 as f64) * 1.37) + ((y_6035 as f64) * 71.3))), self.f_hs_831_0(((((i32i((a_6036 + 1)) & i32i(63)) as f64) * 1.37) + ((y_6035 as f64) * 71.3))), b_2_8706);;
                { let t0 = ((y_6035 * 256) + x_6034); let t1 = ((c_6038 * 0.8) + (0.2 * self.f_lerp_829(self.f_hs_831_0(((((a_6036 as f64) * 1.37) + (((i32i(y_6035) & i32i((!i32i(1)))) as f64) * 31.3)) + 500.0)), self.f_hs_831_0((((((i32i((a_6036 + 1)) & i32i(63)) as f64) * 1.37) + (((i32i(y_6035) & i32i((!i32i(1)))) as f64) * 31.3)) + 500.0)), b_2_8706))); l_g_NT_5808.set(t0, t1); };
                x_6034 = x_6034 + 1;
            }
            y_6035 = y_6035 + 1;
        }
    }

    fn f_anon_858(&self) {
        self.f_anon_859();
    }

    fn call2(&self, f_: u16) {
        match f_ {
            858 => { self.f_anon_858(); },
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
        let mut x_2_6511: i64 = 0;
        let mut y_2_6512: i64 = 0;
        let mut c_2_6513: [f64; 3] = <[f64; 3]>::u();
        x_2_6511 = x_372;;
        y_2_6512 = y_373;;
        if (((((x_2_6511 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6511 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6512 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6512 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6513 = self.f_C_1(c_374);;
        i_376 = (((y_2_6512 * 128) + x_2_6511) * 3);
        if (a_375.is_nan() || (a_375 >= 1.0)) {
            l_g_fb_5.set(i_376, c_2_6513[0]);;
            l_g_fb_5.set((i_376 + 1), c_2_6513[1]);;
            l_g_fb_5.set((i_376 + 2), c_2_6513[2]);;
        } else {
            if (a_375 > 0.0) {
                l_g_fb_5.seti(i_376, (i32f((((l_g_fb_5.geti(i_376) as f64) + ((c_2_6513[0] - (l_g_fb_5.geti(i_376) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 1), (i32f((((l_g_fb_5.geti((i_376 + 1)) as f64) + ((c_2_6513[1] - (l_g_fb_5.geti((i_376 + 1)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 2), (i32f((((l_g_fb_5.geti((i_376 + 2)) as f64) + ((c_2_6513[2] - (l_g_fb_5.geti((i_376 + 2)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1321: i64, y_1322: i64, col_1323: [f64; 3], a_1324: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1324 = a_1324;
        let mut x_2_6908: i64 = 0;
        let mut y_2_6909: i64 = 0;
        x_2_6908 = x_1321;;
        y_2_6909 = y_1322;;
        if ((((x_2_6908 < 0) || (y_2_6909 < 0)) || (x_2_6908 >= 128)) || (y_2_6909 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_6909 * 128) + x_2_6908)) != 0) {
            a_1324 = ((if a_1324.is_nan() { 1.0 } else { a_1324 }) * 0.5);;
        }
        self.f_px_20(x_2_6908, y_2_6909, col_1323, a_1324);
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

    fn f_anon_914(&self, e_6457: &R<S1>) {
        let mut i_6458: i64 = 0;
        i_6458 = 0;
        'l1: while (i_6458 < 3) {
            self.f_ebird_148(i64f(m::round(((-6.0 + (e_6457.p_.get() * 142.0)) - ((i_6458 * 7) as f64)))), i64f(m::round((((26.0 - (e_6457.p_.get() * 8.0)) + (m::sin((e_6457.p_.get() * 9.0)) * 2.0)) - (((i_6458 % 2) * 4) as f64)))), (i64f(m::floor(((e_6457.tt_.get() * 2.0) + ((i_6458 as f64) * 0.6)))) % 2), [56.0, 80.0, 140.0], 1);
            i_6458 = i_6458 + 1;
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            914 => { self.f_anon_914(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
