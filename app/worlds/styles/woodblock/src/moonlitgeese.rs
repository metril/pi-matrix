// Converted from the JS world "moonlitgeese" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("moonlitgeese.bin");
static BLOBS: [&[u8]; 35] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3df9500cd3.bin"), include_bytes!("blobs/63c577eeff.bin"), include_bytes!("blobs/5066bbe301.bin"), include_bytes!("blobs/bb932f9cfc.bin"), include_bytes!("blobs/741a7438ba.bin"), include_bytes!("blobs/ad313d8eb3.bin"), include_bytes!("blobs/625849e39c.bin"), include_bytes!("blobs/747293fccc.bin"), include_bytes!("blobs/8ffc748c97.bin"), include_bytes!("blobs/1a0e3404c2.bin"), include_bytes!("blobs/9f30eaa97c.bin"), include_bytes!("blobs/bd4d424a10.bin"), include_bytes!("blobs/2d7553c926.bin"), include_bytes!("blobs/fb03c5a1f6.bin"), include_bytes!("blobs/71a7e8cb73.bin"), include_bytes!("blobs/3d9c80d1a8.bin"), include_bytes!("blobs/fa07872267.bin"), include_bytes!("blobs/cd32d742f8.bin"), include_bytes!("blobs/0d99689565.bin"), include_bytes!("blobs/64c2ac6d17.bin"), include_bytes!("blobs/59e8ca0f07.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("plop", 600.0, 6.0).night().ok(|q| !q.snow),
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
    mlg_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), mlg_: Ld::ld(r) } } }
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
    /// kd tk t now sun th sx moon gz g0 gn lvl sn slush ice pile wet bow wr cx cs gp wx fz f0 fn air tl ck fresh settled sb
    d: [Cell<f64>; 32],
    x: Extra<f64>,
    v_: JC<Arr<f64>>,
    r_: JC<Arr<f64>>,
    hv_: JC<Arr<f64>>,
    bg_: JC<Arr<Arr<f64>>>,
    tr_: JC<R<S18>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    G_: JC<NMap<R<S12>>>,
    sk_: JC<R<S19>>,
    sp_: JC<Arr<Arr<f64>>>,
    rg_: JC<Arr<Arr<f64>>>,
    pf_: JC<Arr<Arr<f64>>>,
    HB_: JC<Arr<[f64; 3]>>,
    sfr_: JC<R<S20>>,
    farR_: JC<Arr<f64>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), r_: Ld::ld(r), hv_: Ld::ld(r), bg_: Ld::ld(r), tr_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), G_: Ld::ld(r), sk_: Ld::ld(r), sp_: Ld::ld(r), rg_: Ld::ld(r), pf_: Ld::ld(r), HB_: Ld::ld(r), sfr_: Ld::ld(r), farR_: Ld::ld(r) } } }
static K_S8: [Sym; 32] = [Sym(268), Sym(269), Sym(118), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(207), Sym(289), Sym(290), Sym(291)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 268 => Some(0), 269 => Some(1), 118 => Some(2), 270 => Some(3), 271 => Some(4), 272 => Some(5), 273 => Some(6), 274 => Some(7), 275 => Some(8), 276 => Some(9), 277 => Some(10), 138 => Some(11), 139 => Some(12), 140 => Some(13), 141 => Some(14), 142 => Some(15), 143 => Some(16), 278 => Some(17), 279 => Some(18), 280 => Some(19), 281 => Some(20), 282 => Some(21), 283 => Some(22), 284 => Some(23), 285 => Some(24), 286 => Some(25), 287 => Some(26), 288 => Some(27), 207 => Some(28), 289 => Some(29), 290 => Some(30), 291 => Some(31), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S37>>,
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
    x_: Cell<f64>,
    y_: Cell<f64>,
    f_: Cell<f64>,
    tn_: Cell<f64>,
    tf_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    ph_: Cell<f64>,
    mv_: Cell<f64>,
    z_: JC<Arr<f64>>,
    fo_: Cell<f64>,
    s_: Cell<f64>,
    wp_: Cell<f64>,
    cy_: Cell<f64>,
    bob_: Cell<f64>,
    e_: JC<R<S29>>,
    fly_: JC<R<S31>>,
    rest_: Cell<f64>,
    one_: Cell<f64>,
    sb_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    at_: Cell<f64>,
    pu_: Cell<f64>,
    stp_: Cell<f64>,
    hv_: Cell<f64>,
    cy0_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { x_: Ld::ld(r), y_: Ld::ld(r), f_: Ld::ld(r), tn_: Ld::ld(r), tf_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), ph_: Ld::ld(r), mv_: Ld::ld(r), z_: Ld::ld(r), fo_: Ld::ld(r), s_: Ld::ld(r), wp_: Ld::ld(r), cy_: Ld::ld(r), bob_: Ld::ld(r), e_: Ld::ld(r), fly_: Ld::ld(r), rest_: Ld::ld(r), one_: Ld::ld(r), sb_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), at_: Ld::ld(r), pu_: Ld::ld(r), stp_: Ld::ld(r), hv_: Ld::ld(r), cy0_: Ld::ld(r) } } }
pub struct S13 {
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
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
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
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(292), Sym(293), Sym(137), Sym(294), Sym(133), Sym(295), Sym(157), Sym(158), Sym(135), Sym(296), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 292 => Some(1), 293 => Some(2), 137 => Some(3), 294 => Some(4), 133 => Some(5), 295 => Some(6), 157 => Some(7), 158 => Some(8), 135 => Some(9), 296 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    on_: Cell<f64>,
    a_: Cell<f64>,
    b_: Cell<f64>,
    y_: Cell<f64>,
    q_: Cell<f64>,
    ice_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { on_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), y_: Ld::ld(r), q_: Ld::ld(r), ice_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    n_: Cell<f64>,
    st_: JC<Arr<f64>>,
    px_: JC<Arr<f64>>,
    py_: JC<Arr<f64>>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), n_: Ld::ld(r), st_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), ph_: Ld::ld(r) } } }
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
    /// h2 wb sn wa s3 s4 s0 s1 s2 lo h1 r1 r2 p1 g1 g2 p2
    d: [JC<Arr<f64>>; 17],
    x: Extra<Arr<f64>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 17] = [Sym(189), Sym(191), Sym(139), Sym(190), Sym(186), Sym(187), Sym(183), Sym(184), Sym(185), Sym(198), Sym(188), Sym(194), Sym(195), Sym(196), Sym(192), Sym(193), Sym(197)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 189 => Some(0), 191 => Some(1), 139 => Some(2), 190 => Some(3), 186 => Some(4), 187 => Some(5), 183 => Some(6), 184 => Some(7), 185 => Some(8), 198 => Some(9), 188 => Some(10), 194 => Some(11), 195 => Some(12), 196 => Some(13), 192 => Some(14), 193 => Some(15), 197 => Some(16), _ => None } }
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
    parn_: JC<R<S24>>,
    par2_: JC<R<S24>>,
    win_: JC<R<S24>>,
    clo_: JC<R<S24>>,
    rai_: JC<R<S24>>,
    pou_: JC<R<S24>>,
    hai_: JC<R<S24>>,
    sle_: JC<R<S24>>,
    sno_: JC<R<S24>>,
    sto_: JC<R<S24>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { par_: Ld::ld(r), parn_: Ld::ld(r), par2_: Ld::ld(r), win_: Ld::ld(r), clo_: Ld::ld(r), rai_: Ld::ld(r), pou_: Ld::ld(r), hai_: Ld::ld(r), sle_: Ld::ld(r), sno_: Ld::ld(r), sto_: Ld::ld(r) } } }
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
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S29 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    act_: Cell<Sym>,
    f_: Cell<f64>,
    r_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { x_: Ld::ld(r), y_: Ld::ld(r), act_: Ld::ld(r), f_: Ld::ld(r), r_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S30 {
    /// G W F L B Y
    d: [JC<R<S29>>; 6],
    x: Extra<R<S29>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 6] = [Sym(73), Sym(89), Sym(72), Sym(78), Sym(68), Sym(91)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 89 => Some(1), 72 => Some(2), 78 => Some(3), 68 => Some(4), 91 => Some(5), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> R<S29> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S29>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    m_: Cell<Sym>,
    k_: Cell<f64>,
    u_: Cell<f64>,
    d_: Cell<f64>,
    to_: Cell<[f64; 4]>,
    p_: JC<Arr<[f64; 2]>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { m_: Ld::ld(r), k_: Ld::ld(r), u_: Ld::ld(r), d_: Ld::ld(r), to_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S32 {
    /// G W F B L Y
    d: [JC<R<S33>>; 6],
    x: Extra<R<S33>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 6] = [Sym(73), Sym(89), Sym(72), Sym(68), Sym(78), Sym(91)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 89 => Some(1), 72 => Some(2), 68 => Some(3), 78 => Some(4), 91 => Some(5), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> R<S33> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S33>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// bk b2 fk br nk hd bl bt lg pr ck fc bb
    d: [JC<Arr<f64>>; 13],
    x: Extra<Arr<f64>>,
    z_: Cell<f64>,
    nl_: Cell<f64>,
    pl_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), z_: Ld::ld(r), nl_: Ld::ld(r), pl_: Ld::ld(r) } } }
static K_S33: [Sym; 13] = [Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(205), Sym(208), Sym(209), Sym(210), Sym(211), Sym(207), Sym(206), Sym(212)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 199 => Some(0), 200 => Some(1), 201 => Some(2), 202 => Some(3), 203 => Some(4), 205 => Some(5), 208 => Some(6), 209 => Some(7), 210 => Some(8), 211 => Some(9), 207 => Some(10), 206 => Some(11), 212 => Some(12), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    d_: Cell<f64>,
    p_: JC<Arr<[f64; 2]>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S35 {
    /// bk b2 fk br nk n2 hd fc ck bl bt lg pr bb wh ln sh ey
    d: [JC<Arr<f64>>; 18],
    x: Extra<Arr<f64>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 18] = [Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(297), Sym(298), Sym(299), Sym(300)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 199 => Some(0), 200 => Some(1), 201 => Some(2), 202 => Some(3), 203 => Some(4), 204 => Some(5), 205 => Some(6), 206 => Some(7), 207 => Some(8), 208 => Some(9), 209 => Some(10), 210 => Some(11), 211 => Some(12), 212 => Some(13), 297 => Some(14), 298 => Some(15), 299 => Some(16), 300 => Some(17), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S37 {
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S15>,
    g_SKY_KEYS_85: Arr<R<S16>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___L2_307: u16,
    g___L3_308: u16,
    g___c_313: R<S9>,
    g___skip_315: Cell<bool>,
    g___dur_316: Cell<f64>,
    g___evd_317: Arr<R<S10>>,
    g_DATA_3703: Arr<R<S4>>,
    g_MAPS_3708: Arr<R<S3>>,
    g_NZ_3709: Ta<f32>,
    g_C64_3710: Sym,
    g_RAMP_3712: Arr<Arr<[f64; 3]>>,
    g_GAP_3713: Arr<f64>,
    g_BLT_3714: Arr<f64>,
    g_PUL_3715: Arr<Arr<[f64; 2]>>,
    g_PH_4948: Ta<f32>,
    g_AM_4949: Ta<f32>,
    g_BEND_4951: Ta<f32>,
    g_NZ_4952: Ta<f32>,
    g_x_5142: Cell<i64>,
    g_y_5143: Cell<i64>,
    g_i_5144: Cell<i64>,
    g_v_5146: Cell<f64>,
    g_F_5769: JC<Ta<u8>>,
    g_GM_5788: NMap<Ta<f32>>,
    g_PAL_5794: Arr<Arr<Arr<Arr<f64>>>>,
    g_PN_5795: Arr<Sym>,
    g_HL1_5796: Arr<f64>,
    g_HL2_5797: Arr<f64>,
    g_YB_5798: Arr<f64>,
    g_GH_5799: Ta<f32>,
    g_IC_5800: Ta<f32>,
    g_TX_5801: Ta<f32>,
    g_SC_5802: Ta<f32>,
    g_SEG_5804: Arr<[f64; 3]>,
    g_SAG_5805: Arr<f64>,
    g_STARS_5806: Arr<[f64; 3]>,
    g_RM_5808: Arr<[f64; 6]>,
    g_RL_5809: Arr<[f64; 6]>,
    g_RR_5810: Arr<[f64; 6]>,
    g_CM_5813: R<S23>,
    g_GS_5815: R<S32>,
    g_GK_5816: Arr<Sym>,
    g_TOPT_5817: Arr<f64>,
    g_BOTT_5818: Arr<f64>,
    g_HEADS_5819: Arr<R<S36>>,
    g_HEADSM_5820: Arr<R<S36>>,
    g_S_5821: JC<R<S8>>,
    g_P_5822: JC<R<S21>>,
    g_w_5823: JC<Arr<f64>>,
    g_r_5824: JC<Arr<f64>>,
    g_t_5825: Cell<f64>,
    g_dt_5826: Cell<f64>,
    g_pg_5827: Cell<f64>,
    g_T3_5828: Cell<f64>,
    g_wd_5829: Cell<f64>,
    g_wu_5830: Cell<f64>,
    g_wn_5831: Cell<f64>,
    g_sunV_5832: Cell<f64>,
    g_moonV_5833: Cell<f64>,
    g_dark_5834: Cell<f64>,
    g_ik_5835: JC<Arr<f64>>,
    g_foam_5836: JC<Arr<f64>>,
    g_GL_5837: Arr<R<S28>>,
    g_LEAN_5838: Cell<f64>,
    g_GAMP_5839: Cell<f64>,
    g_WIND_5840: Cell<f64>,
    g_FL_5841: Cell<f64>,
    g_FS_5842: Cell<f64>,
    g_sunD_5843: Cell<f64>,
    g_lamp_5844: Cell<f64>,
    g_MEM_5847: JC<NMap<Arr<f64>>>,
    g_MM_5855: Arr<[f64; 3]>,
    g_RB_5863: Arr<Arr<f64>>,
    g_SKY_5864: Arr<Arr<f64>>,
    g_WB_5868: Arr<Arr<Sym>>,
    g_ROOF_5871: Arr<[f64; 3]>,
    g_TREE_5872: Arr<[f64; 3]>,
    g_HSH_5876: Ta<f32>,
    g_PW_5886: Arr<f64>,
    g_PT_5888: Ta<f64>,
    g_GID_5893: Arr<Sym>,
    g_RND_5909: Arr<R<S34>>,
    g_GPLAN_5926: Arr<Arr<R<S30>>>,
    g_SL_5927: JC<R<S30>>,
    g_LVL_5930: Arr<f64>,
    g_WET_5931: Arr<f64>,
    g_LN_5932: Arr<f64>,
    g_GA_5933: Arr<f64>,
    g_LM_5934: Arr<f64>,
    g_WI_5935: Arr<f64>,
    g_PG_5936: R<S17>,
    g_x_6028: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "moonlitgeese";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___L3_308: Ld::ld(r), g___c_313: Ld::ld(r), g___skip_315: Ld::ld(r), g___dur_316: Ld::ld(r), g___evd_317: Ld::ld(r), g_DATA_3703: Ld::ld(r), g_MAPS_3708: Ld::ld(r), g_NZ_3709: Ld::ld(r), g_C64_3710: Ld::ld(r), g_RAMP_3712: Ld::ld(r), g_GAP_3713: Ld::ld(r), g_BLT_3714: Ld::ld(r), g_PUL_3715: Ld::ld(r), g_PH_4948: Ld::ld(r), g_AM_4949: Ld::ld(r), g_BEND_4951: Ld::ld(r), g_NZ_4952: Ld::ld(r), g_x_5142: Ld::ld(r), g_y_5143: Ld::ld(r), g_i_5144: Ld::ld(r), g_v_5146: Ld::ld(r), g_F_5769: Ld::ld(r), g_GM_5788: Ld::ld(r), g_PAL_5794: Ld::ld(r), g_PN_5795: Ld::ld(r), g_HL1_5796: Ld::ld(r), g_HL2_5797: Ld::ld(r), g_YB_5798: Ld::ld(r), g_GH_5799: Ld::ld(r), g_IC_5800: Ld::ld(r), g_TX_5801: Ld::ld(r), g_SC_5802: Ld::ld(r), g_SEG_5804: Ld::ld(r), g_SAG_5805: Ld::ld(r), g_STARS_5806: Ld::ld(r), g_RM_5808: Ld::ld(r), g_RL_5809: Ld::ld(r), g_RR_5810: Ld::ld(r), g_CM_5813: Ld::ld(r), g_GS_5815: Ld::ld(r), g_GK_5816: Ld::ld(r), g_TOPT_5817: Ld::ld(r), g_BOTT_5818: Ld::ld(r), g_HEADS_5819: Ld::ld(r), g_HEADSM_5820: Ld::ld(r), g_S_5821: Ld::ld(r), g_P_5822: Ld::ld(r), g_w_5823: Ld::ld(r), g_r_5824: Ld::ld(r), g_t_5825: Ld::ld(r), g_dt_5826: Ld::ld(r), g_pg_5827: Ld::ld(r), g_T3_5828: Ld::ld(r), g_wd_5829: Ld::ld(r), g_wu_5830: Ld::ld(r), g_wn_5831: Ld::ld(r), g_sunV_5832: Ld::ld(r), g_moonV_5833: Ld::ld(r), g_dark_5834: Ld::ld(r), g_ik_5835: Ld::ld(r), g_foam_5836: Ld::ld(r), g_GL_5837: Ld::ld(r), g_LEAN_5838: Ld::ld(r), g_GAMP_5839: Ld::ld(r), g_WIND_5840: Ld::ld(r), g_FL_5841: Ld::ld(r), g_FS_5842: Ld::ld(r), g_sunD_5843: Ld::ld(r), g_lamp_5844: Ld::ld(r), g_MEM_5847: Ld::ld(r), g_MM_5855: Ld::ld(r), g_RB_5863: Ld::ld(r), g_SKY_5864: Ld::ld(r), g_WB_5868: Ld::ld(r), g_ROOF_5871: Ld::ld(r), g_TREE_5872: Ld::ld(r), g_HSH_5876: Ld::ld(r), g_PW_5886: Ld::ld(r), g_PT_5888: Ld::ld(r), g_GID_5893: Ld::ld(r), g_RND_5909: Ld::ld(r), g_GPLAN_5926: Ld::ld(r), g_SL_5927: Ld::ld(r), g_LVL_5930: Ld::ld(r), g_WET_5931: Ld::ld(r), g_LN_5932: Ld::ld(r), g_GA_5933: Ld::ld(r), g_LM_5934: Ld::ld(r), g_WI_5935: Ld::ld(r), g_PG_5936: Ld::ld(r), g_x_6028: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_315.get(), self.g___dur_316.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_966(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_965(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
        self.call3(self.g___L3_308);
    }

    fn f_bit_593(&self, c_3775: i64, P_3765: &Ta<u16>, rng_3762: &Cell<i64>, code_3763: &Cell<f64>, B_3759: &Arr<f64>, at_3764: &Cell<i64>) -> i64 {
        let mut q_3776: i64 = 0;
        let mut b_3777: i64 = 0;
        let mut r_3778: i64 = 0;
        q_3776 = P_3765.geti(c_3775);
        b_3777 = (i64f(m::floor(((rng_3762.get() as f64) / 2048.0))) * q_3776);
        if (code_3763.get() < (b_3777 as f64)) {
            rng_3762.set(b_3777);;
            P_3765.seti(c_3775, (q_3776 + (i32i((2048 - q_3776)) >> (4 & 31))));;
            r_3778 = 0;;
        } else {
            code_3763.set((code_3763.get() - (b_3777 as f64)));;
            rng_3762.set((rng_3762.get() - b_3777));;
            P_3765.seti(c_3775, (q_3776 - (i32i(q_3776) >> (4 & 31))));;
            r_3778 = 1;;
        }
        'l1: while (rng_3762.get() < 16777216) {
            rng_3762.set((rng_3762.get() * 256));;
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3778;
    }

    fn f_sym_594(&self, c_3779: i64, n_3780: i64, P_3765: &Ta<u16>, rng_3762: &Cell<i64>, code_3763: &Cell<f64>, B_3759: &Arr<f64>, at_3764: &Cell<i64>) -> i64 {
        let mut m_3781: i64 = 0;
        let mut i_3782: i64 = 0;
        m_3781 = 1;
        i_3782 = 0;;
        'l1: while (i_3782 < n_3780) {
            m_3781 = (i32i(i32i(i32i(m_3781) << (1 & 31))) | i32i(self.f_bit_593((c_3779 + m_3781), &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764)));;
            i_3782 = i_3782 + 1;
        }
        return (m_3781 - i32i(i32i(1) << (n_3780 & 31)));
    }

    fn f_open_592(&self, n_3753: f64) -> R<S3> {
        let mut s_3754: Sym = Sym(0);
        let mut L_3755: NMap<f64> = <NMap<f64>>::u();
        let mut i_3756: i64 = 0;
        let mut x_3757: i64 = 0;
        let mut y_3758: i64 = 0;
        let mut B_3759: Arr<f64> = <Arr<f64>>::u();
        let mut v_3760: i64 = 0;
        let mut k_3761: i64 = 0;
        let rng_3762 = Cell::new(0);
        let code_3763 = Cell::new(f64::NAN);
        let at_3764 = Cell::new(0);
        let mut P_3765: Ta<u16> = <Ta<u16>>::u();
        let mut A_3766: Ta<u8> = <Ta<u8>>::u();
        let mut H_3767: Ta<u8> = <Ta<u8>>::u();
        let mut U_3768: Ta<u8> = <Ta<u8>>::u();
        let mut l_3769: i64 = 0;
        let mut u_3770: i64 = 0;
        let mut p_3771: i64 = 0;
        let mut a_3772: i64 = 0;
        let mut k_2_7980: i64 = 0;
        let mut k_3_7981: i64 = 0;
        let mut k_4_7982: i64 = 0;
        let mut i_2_7983: i64 = 0;
        let mut i_3_7984: i64 = 0;
        let mut i_4_7985: i64 = 0;
        let mut p_2_7990: i64 = 0;
        if self.g_MAPS_3708.getf(n_3753).some() {
            return self.g_MAPS_3708.getf(n_3753);
        }
        s_3754 = self.g_DATA_3703.atf(n_3753).b_.get();
        L_3755 = <NMap<f64>>::of();
        B_3759 = Arr::<f64>::of(vec![]);
        v_3760 = 0;
        k_3761 = 0;
        rng_3762.set(4294967295);
        code_3763.set(0.0);
        at_3764.set(1);
        P_3765 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3766 = Ta::<u8>::new(((148 * 40) as f64));
        H_3767 = Ta::<u8>::new(((148 * 40) as f64));
        U_3768 = Ta::<u8>::new(((148 * 40) as f64));
        i_3756 = 0;;
        'l1: while (i_3756 < 64) {
            L_3755.set((self.st.char_at(self.g_C64_3710, (i_3756 as f64)).0 as f64), (i_3756 as f64));;
            i_3756 = i_3756 + 1;
        }
        i_2_7983 = 0;;
        'l2: while (i_2_7983 < self.st.len(s_3754)) {
            v_3760 = (i32i(i32i(i32i(v_3760) << (6 & 31))) | i32f(L_3755.get((self.st.char_at(s_3754, (i_2_7983 as f64)).0 as f64))));;
            k_3761 = (k_3761 + 6);;
            if (k_3761 >= 8) {
                k_3761 = (k_3761 - 8);;
                let _ = B_3759.push(((i32i((i32i(v_3760) >> (k_3761 & 31))) & i32i(255)) as f64));
                v_3760 = (i32i(v_3760) & i32i((i32i(i32i(1) << (k_3761 & 31)) - 1)));;
            }
            i_2_7983 = i_2_7983 + 1;
        }
        i_3_7984 = 0;;
        'l3: while (i_3_7984 < 4) {
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7984 = i_3_7984 + 1;
        }
        y_3758 = 0;;
        'l4: while (y_3758 < 40) {
            x_3757 = 0;;
            'l5: while (x_3757 < 148) {
                'c5: {
                    i_4_7985 = ((y_3758 * 148) + x_3757);;
                    l_3769 = (if (x_3757 != 0) { (i_4_7985 - 1) } else { (-1) });;
                    u_3770 = (if (y_3758 != 0) { (i_4_7985 - 148) } else { (-1) });;
                    a_3772 = { let t1 = i_4_7985; let t2 = self.f_sym_594((((((if (l_3769 < 0) { 0 } else { A_3766.geti(l_3769) }) * 16) + ((if (u_3770 < 0) { 0 } else { A_3766.geti(u_3770) }) * 4)) + (if ((u_3770 < 0) || (x_3757 == (148 - 1))) { 0 } else { A_3766.geti((u_3770 + 1)) })) * 4), 2, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); A_3766.seti(t1, t2); t2 };;
                    if !(a_3772 != 0) {
                        if (l_3769 >= 0) {
                            H_3767.seti(i_4_7985, H_3767.geti(l_3769));;
                            U_3768.seti(i_4_7985, U_3768.geti(l_3769));;
                        }
                        break 'c5;
                    }
                    p_3771 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { H_3767.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { H_3767.geti(l_3769) } else { (i32i(((H_3767.geti(l_3769) + H_3767.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    k_2_7980 = (if ((l_3769 < 0) || (u_3770 < 0)) { 0 } else { 3.min((H_3767.geti(l_3769) - H_3767.geti(u_3770)).abs()) });;
                    { let t3 = i_4_7985; let t4 = self.f_sym_594((1024 + (((p_3771 * 4) + k_2_7980) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); H_3767.seti(t3, t4); };
                    k_3_7981 = (H_3767.geti(i_4_7985) - p_3771);;
                    k_4_7982 = (if (k_3_7981 < (-1)) { 0 } else { (if (k_3_7981 < 0) { 1 } else { (if (k_3_7981 == 0) { 2 } else { (if (k_3_7981 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7990 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { U_3768.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { U_3768.geti(l_3769) } else { (i32i(((U_3768.geti(l_3769) + U_3768.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7985; let t6 = self.f_sym_594((4096 + (((p_2_7990 * 5) + k_4_7982) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); U_3768.seti(t5, t6); };
                }
                x_3757 = x_3757 + 1;
            }
            y_3758 = y_3758 + 1;
        }
        return { let t7 = n_3753; let t8 = R::new(S3 { A_: JC::new(A_3766.clone()), H_: JC::new(H_3767.clone()), U_: JC::new(U_3768.clone()) }); self.g_MAPS_3708.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4017: i64 = 0;
        i_4017 = 0;
        'l1: while (i_4017 < 11) {
            let _ = self.f_open_592((i_4017 as f64));
            i_4017 = i_4017 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1427: &R<S0>, c_1428: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1427.clone()), tod_: Cell::new(o_1427.tod_.get()), day_: Cell::new((o_1427.tod_.get() == Sym(130))), dusk_: Cell::new((o_1427.tod_.get() == Sym(131))), night_: Cell::new((o_1427.tod_.get() == Sym(132))), wx_: Cell::new(o_1427.wx_.get()), wind_: Cell::new(o_1427.wind_.get()), haze_: Cell::new(o_1427.haze_.get()), lights_: Cell::new(o_1427.lights_.get()), rain_: Cell::new(((o_1427.wx_.get() == Sym(133)) || (o_1427.wx_.get() == Sym(134)))), snow_: Cell::new((o_1427.wx_.get() == Sym(135))), storm_: Cell::new((o_1427.wx_.get() == Sym(134))), clear_: Cell::new((o_1427.wx_.get() == Sym(136))), t_: Cell::new(c_1428.t_.get()), dt_: Cell::new({ let t0 = c_1428.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1427.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_369: i64, y_370: i64, w_371: i64, h_372: i64) {
        self.g_clip_6.x0_.set((0.max(x_369) as f64));;
        self.g_clip_6.y0_.set((0.max(y_370) as f64));;
        self.g_clip_6.x1_.set((128.min((x_369 + w_371)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_370 + h_372)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_324: f64, a_325: i64, b_326: i64) -> f64 {
        return (if (v_324 < (a_325 as f64)) { (a_325 as f64) } else { (if (v_324 > (b_326 as f64)) { (b_326 as f64) } else { v_324 }) });
    }

    fn f_C_1(&self, h_321: [f64; 3]) -> [f64; 3] {
        let mut c_322: f64 = f64::NAN;
        let mut v_323: f64 = f64::NAN;
        return h_321;
    }

    fn f_lin9_6(&self, v_335: f64) -> f64 {
        let mut v_335 = v_335;
        v_335 = (v_335 / 255.0);;
        return (if (v_335 <= 0.04045) { (v_335 / 12.92) } else { m::pow(((v_335 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_341: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_341 >= 0.0) && (v_341 <= 255.0)) && (v_341 == (i64f(m::floor(v_341)) as f64))) { l_g_LIN9_17.getf(v_341) } else { self.f_lin9_6(v_341) });
    }

    fn f_toLab_11(&self, c_345: [f64; 3]) -> [f64; 3] {
        let mut r_346: f64 = f64::NAN;
        let mut g_347: f64 = f64::NAN;
        let mut b_348: f64 = f64::NAN;
        let mut l_349: f64 = f64::NAN;
        let mut m_350: f64 = f64::NAN;
        let mut s_351: f64 = f64::NAN;
        let mut c_2_6834: [f64; 3] = <[f64; 3]>::u();
        c_2_6834 = self.f_C_1(c_345);;
        r_346 = self.f_lin_9(c_2_6834[0]);
        g_347 = self.f_lin_9(c_2_6834[1]);
        b_348 = self.f_lin_9(c_2_6834[2]);
        l_349 = m::cbrt((((0.4122214708 * r_346) + (0.5363325363 * g_347)) + (0.0514459929 * b_348)));
        m_350 = m::cbrt((((0.2119034982 * r_346) + (0.6806995451 * g_347)) + (0.1073969566 * b_348)));
        s_351 = m::cbrt((((0.0883024619 * r_346) + (0.2817188376 * g_347)) + (0.6299787005 * b_348)));
        return [(((0.2104542553 * l_349) + (0.793617785 * m_350)) - (0.0040720468 * s_351)), (((1.9779984951 * l_349) - (2.428592205 * m_350)) + (0.4505937099 * s_351)), (((0.0259040371 * l_349) + (0.7827717662 * m_350)) - (0.808675766 * s_351))];
    }

    fn f_labOf_13(&self, h_356: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_356);
    }

    fn f_dlin_10(&self, v_342: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_343: i64 = 0;
        let mut i_344: i64 = 0;
        a_343 = 0;
        i_344 = 128;;
        'l1: while (i_344 >= 1) {
            if (v_342 >= l_g_DLI9_18.get(((a_343 + i_344) - 1))) {
                a_343 = (a_343 + i_344);;
            }
            i_344 = (i32i(i_344) >> (1 & 31));;
        }
        return a_343;
    }

    fn f_fromLab_12(&self, L_352: [f64; 3]) -> [f64; 3] {
        let mut l_353: f64 = f64::NAN;
        let mut m_354: f64 = f64::NAN;
        let mut s_355: f64 = f64::NAN;
        let mut l_2_6835: f64 = f64::NAN;
        let mut m_2_6836: f64 = f64::NAN;
        let mut s_2_6837: f64 = f64::NAN;
        l_353 = ((L_352[0] + (0.3963377774 * L_352[1])) + (0.2158037573 * L_352[2]));
        m_354 = ((L_352[0] - (0.1055613458 * L_352[1])) - (0.0638541728 * L_352[2]));
        s_355 = ((L_352[0] - (0.0894841775 * L_352[1])) - (1.291485548 * L_352[2]));
        l_2_6835 = ((l_353 * l_353) * l_353);;
        m_2_6836 = ((m_354 * m_354) * m_354);;
        s_2_6837 = ((s_355 * s_355) * s_355);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6835) - (3.3077115913 * m_2_6836)) + (0.2309699292 * s_2_6837))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6835) + (2.6097574011 * m_2_6836)) - (0.3413193965 * s_2_6837))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6835) - (0.7034186147 * m_2_6836)) + (1.707614701 * s_2_6837))) as f64)];
    }

    fn f_mixLab_14(&self, a_357: [f64; 3], b_358: [f64; 3], t_359: f64) -> [f64; 3] {
        let mut A_360: [f64; 3] = <[f64; 3]>::u();
        let mut B_361: [f64; 3] = <[f64; 3]>::u();
        A_360 = self.f_labOf_13(a_357);
        B_361 = self.f_labOf_13(b_358);
        return self.f_fromLab_12([(A_360[0] + ((B_361[0] - A_360[0]) * t_359)), (A_360[1] + ((B_361[1] - A_360[1]) * t_359)), (A_360[2] + ((B_361[2] - A_360[2]) * t_359))]);
    }

    fn f_skyAt_75(&self, el_721: f64) -> Arr<[f64; 3]> {
        let mut k_722: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_723: i64 = 0;
        let mut t_724: f64 = f64::NAN;
        k_722 = self.g_SKY_KEYS_85.clone();
        if (el_721 <= k_722.at(0).e_.get()) {
            return k_722.at(0).c_.get();
        }
        if (el_721 >= k_722.at((k_722.len() - 1)).e_.get()) {
            return k_722.at((k_722.len() - 1)).c_.get();
        }
        i_723 = 1;;
        'l1: while (i_723 < k_722.len()) {
            if (el_721 <= k_722.at(i_723).e_.get()) {
                t_724 = ((el_721 - k_722.at((i_723 - 1)).e_.get()) / (k_722.at(i_723).e_.get() - k_722.at((i_723 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_725: f64 = b0_;         return self.f_mixLab_14(k_722.at((i_723 - 1)).c_.r().getf(n_725), k_722.at(i_723).c_.r().getf(n_725), t_724);
 });
            }
            i_723 = i_723 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_819: &R<S9>, o_820: &R<S0>) -> R<S13> {
        let mut s_821: R<S7> = <R<S7>>::u();
        let mut T_822: R<S14> = <R<S14>>::u();
        let mut dt_823: f64 = f64::NAN;
        let mut t_824: f64 = f64::NAN;
        let mut storm_825: bool = false;
        let mut kk_826: f64 = f64::NAN;
        let mut wf_827: f64 = f64::NAN;
        let mut el_828: f64 = f64::NAN;
        s_821 = c_819.st_.r().wk_.get();
        if !s_821.clone().some() {
            s_821 = { let t0 = c_819.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_820.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_820.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_820.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_822 = { let t2 = self.g_TOD_84.dg(o_820.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_823 = m::min(0.1, { let t3 = c_819.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_824 = c_819.t_.get();
        storm_825 = (o_820.wx_.get() == Sym(134));
        if (s_821.el_.get().is_nan()) {
            s_821.el_.set(T_822.el_.get());;
            s_821.bx_.set(T_822.bx_.get());;
            s_821.by_.set(T_822.by_.get());;
        }
        kk_826 = (1.0 - m::exp(((-dt_823) * 1.3)));
        {  let t4 = s_821.el_.get(); let t5 = (t4 + ((T_822.el_.get() - s_821.el_.get()) * kk_826)); s_821.el_.set(t5);  };
        {  let t6 = s_821.bx_.get(); let t7 = (t6 + ((T_822.bx_.get() - s_821.bx_.get()) * kk_826)); s_821.bx_.set(t7);  };
        {  let t8 = s_821.by_.get(); let t9 = (t8 + ((T_822.by_.get() - s_821.by_.get()) * kk_826)); s_821.by_.set(t9);  };
        {  let t10 = s_821.wind_.get(); let t11 = (t10 + ((o_820.wind_.get() - s_821.wind_.get()) * (1.0 - m::exp(((-dt_823) * 0.8))))); s_821.wind_.set(t11);  };
        wf_827 = (s_821.wind_.get() / 40.0);
        {  let t12 = s_821.dr_.get(); let t13 = (t12 + (dt_823 * (0.9 + (s_821.wind_.get() * 0.35)))); s_821.dr_.set(t13);  };
        {  let t14 = s_821.sw_.get(); let t15 = (t14 + (dt_823 * (0.7 + (wf_827 * 3.0)))); s_821.sw_.set(t15);  };
        if (storm_825 && (self.rng.next() < (dt_823 * 0.45))) {
            s_821.fl_.set(1.0);;
            s_821.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_821.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_821.fl_.set(m::max(0.0, (s_821.fl_.get() - (dt_823 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_821.sa_.get() + (dt_823 * (if (o_820.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_820.wx_.get() == Sym(133)) || storm_825) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_821.sa_.set(t16); };
        el_828 = s_821.el_.get();
        return { let t17: f64 = t_824; let t18: f64 = dt_823; let t19: R<S7> = s_821.clone(); let t20: f64 = el_828; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_828); let t22: f64 = self.f_clamp_2(((el_828 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_821.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_821.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_828 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_828) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_828 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_821.wind_.get(); let t29: f64 = wf_827; let t30: f64 = s_821.dr_.get(); let t31: f64 = s_821.sw_.get(); let t32: f64 = s_821.fl_.get(); let t33: Sym = o_820.wx_.get(); let t34: bool = ((o_820.wx_.get() == Sym(133)) || storm_825); let t35: bool = (o_820.wx_.get() == Sym(135)); let t36: bool = storm_825; let t37: bool = (o_820.wx_.get() != Sym(136)); let t38: bool = o_820.lights_.get(); let t39: f64 = o_820.haze_.get(); let t40: Sym = o_820.future_.get(); let t41: f64 = s_821.sa_.get(); R::new(S13 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_957(&self, n_6760: f64) -> Arr<f64> {
        let mut o_6761: Arr<f64> = <Arr<f64>>::u();
        let mut i_6762: i64 = 0;
        o_6761 = Arr::<f64>::of(vec![]);
        i_6762 = 0;;
        'l1: while (i_6762 < 12) {
            let _ = o_6761.push(((if ((i_6762 as f64) == n_6760) { 1 } else { 0 }) as f64));
            i_6762 = i_6762 + 1;
        }
        return o_6761.clone();
    }

    fn f_seat_891(&self, j_6207: f64) -> [f64; 2] {
        return (Arr::<[f64; 2]>::of(vec![[0.0, 0.0], [15.0, (-5.4)], [18.0, 5.4], [35.0, 7.6]])).getf(j_6207);
    }

    fn f_newSkein_890(&self, x_6203: i64) -> R<S19> {
        let mut o_6204: R<S19> = <R<S19>>::u();
        let mut j_6205: i64 = 0;
        let mut s_6206: [f64; 2] = <[f64; 2]>::u();
        o_6204 = R::new(S19 { x_: Cell::new((x_6203 as f64)), n_: Cell::new(4.0), st_: JC::new(Arr::<f64>::of(vec![])), px_: JC::new(Arr::<f64>::of(vec![])), py_: JC::new(Arr::<f64>::of(vec![])), on_: Cell::new(1.0), v_: Cell::new((9.4 + 1e-9)), ph_: Cell::new(1e-9) });
        j_6205 = 0;;
        'l1: while (j_6205 < 4) {
            let _ = o_6204.st_.r().push((j_6205 as f64));
            s_6206 = self.f_seat_891((j_6205 as f64));;
            let _ = o_6204.px_.r().push((s_6206[0] + 1e-9));
            let _ = o_6204.py_.r().push((s_6206[1] + 1e-9));
            j_6205 = j_6205 + 1;
        }
        return o_6204.clone();
    }

    fn f_clamp_828(&self, v_5939: f64, a_5940: f64, b_5941: f64) -> f64 {
        return (if (v_5939 < a_5940) { a_5940 } else { (if (v_5939 > b_5941) { b_5941 } else { v_5939 }) });
    }

    fn f_share_954(&self, v_6755: &Arr<f64>) -> Arr<f64> {
        let mut z_6756: f64 = f64::NAN;
        let mut o_6757: Arr<f64> = <Arr<f64>>::u();
        z_6756 = 0.0;
        o_6757 = v_6755.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6758: f64 = b0_;         let mut q_2_9356: f64 = f64::NAN;
        q_2_9356 = (if (q_6758 < 0.005) { 0.0 } else { ((q_6758 * q_6758) * (3.0 - (2.0 * q_6758))) });;
        z_6756 = (z_6756 + q_2_9356);;
        return q_2_9356;
 });
        return o_6757.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6759: f64 = b0_;         return (q_6759 / z_6756);
 });
    }

    fn f_mx_832(&self, a_5950: &Arr<f64>, b_5951: &Arr<f64>, t_5952: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![((a_5950.get(0) + ((b_5951.get(0) - a_5950.get(0)) * t_5952)) + 1e-9), (a_5950.get(1) + ((b_5951.get(1) - a_5950.get(1)) * t_5952)), (a_5950.get(2) + ((b_5951.get(2) - a_5950.get(2)) * t_5952))]);
    }

    fn f_by_871(&self, A_6130: &Arr<f64>) -> f64 {
        let mut z_6131: f64 = f64::NAN;
        let mut i_6132: i64 = 0;
        z_6131 = 0.0;
        i_6132 = 0;
        'l1: while (i_6132 < 12) {
            z_6131 = (z_6131 + (A_6130.get(i_6132) * self.g_w_5823.r().get(i_6132)));;
            i_6132 = i_6132 + 1;
        }
        return z_6131;
    }

    fn f_to_872(&self, key_6133: Sym, v_6134: f64, sp_6135: f64) -> f64 {
        { let t0 = self.g_S_5821.get(); let t1 = key_6133; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828((v_6134 - self.g_S_5821.r().dg(key_6133)), ((-sp_6135) * self.g_dt_5826.get()), (sp_6135 * self.g_dt_5826.get()))); t0.ds(t1, t3);  };
        return self.g_S_5821.r().dg(key_6133);
    }

    fn f_begin_958(&self, c_6763: &R<S9>, o_6764: &R<S0>) {
        let mut k_6765: R<S13> = <R<S13>>::u();
        let mut i_6766: i64 = 0;
        let mut j_6767: i64 = 0;
        let mut h_6768: i64 = 0;
        let mut n_6769: f64 = f64::NAN;
        let mut u_6770: Arr<f64> = <Arr<f64>>::u();
        let mut a_6771: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6773: f64 = f64::NAN;
        let mut c1_6774: f64 = f64::NAN;
        let mut c2_6775: f64 = f64::NAN;
        let mut i_2_9357: i64 = 0;
        let mut i_3_9358: i64 = 0;
        let mut u_3_9365: i64 = 0;
        k_6765 = self.f_wk_88(&c_6763, &o_6764);
        self.g_S_5821.set(c_6763.st_.r().mlg_.get());;
        self.g_F_5769.set(self.g_fb_5.clone());;
        self.g_dt_5826.set(k_6765.dt_.get());;
        self.g_GL_5837.set_len(0.0);
        self.g_MEM_5847.set(<NMap<Arr<f64>>>::of());;
        self.g_pg_5827.set(self.g_PG_5936.dg(o_6764.page_.get()));;
        if (self.g_pg_5827.get().is_nan()) {
            self.g_pg_5827.set(((if (o_6764.wx_.get() == Sym(134)) { 11 } else { (if (o_6764.wx_.get() == Sym(133)) { 5 } else { (if (o_6764.wx_.get() == Sym(135)) { 9 } else { (if (o_6764.wind_.get() >= ((if (self.g_S_5821.get().some() && (self.g_S_5821.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6764.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5828.set(((if (o_6764.tod_.get() == Sym(132)) { 2 } else { (if (o_6764.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        self.g_SL_5927.set(self.g_GPLAN_5926.atf(self.g_T3_5828.get()).getf(self.g_pg_5827.get()));;
        if !self.g_S_5821.get().some() {
            self.g_S_5821.set({ let t0 = c_6763.st_.get(); let t1 = { let t2: Arr<f64> = self.f_one_957(self.g_pg_5827.get()); let t3: Arr<f64> = self.f_one_957(self.g_pg_5827.get()); let t4: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t5: f64 = self.g_pg_5827.get(); let t6: f64 = 99.0; let t7: f64 = 20.0; let t8: f64 = 1.0; let t9: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t10: f64 = (vgf(&([((if (((self.g_pg_5827.get() == 5.0) || (self.g_pg_5827.get() == 6.0)) || (self.g_pg_5827.get() == 8.0)) { (-16) } else { 14 }) as f64), 24.0, 44.0]), self.g_T3_5828.get()) + 1e-9); let t11: f64 = self.g_T3_5828.get(); let t12: f64 = (vgf(&([85.0, 52.0, 52.0]), self.g_T3_5828.get()) + 1e-9); let t13: f64 = (vgf(&([56.0, 56.0, 20.0]), self.g_T3_5828.get()) + 1e-9); let t14: f64 = 2.4; let t15: f64 = 9.0; let t16: f64 = 0.0; let t17: R<S18> = R::new(S18 { on_: Cell::new(0.0), a_: Cell::new(1e-9), b_: Cell::new(1e-9), y_: Cell::new(52.0), q_: Cell::new(9.0), ice_: Cell::new(0.0) }); let t18: f64 = self.g_LVL_5930.getf(self.g_pg_5827.get()); let t19: f64 = ((if (self.g_pg_5827.get() == 9.0) { 1 } else { 0 }) as f64); let t20: f64 = ((if (self.g_pg_5827.get() == 8.0) { 1 } else { 0 }) as f64); let t21: f64 = (if (self.g_pg_5827.get() == 9.0) { 1.0 } else { (if (self.g_pg_5827.get() == 8.0) { 0.42 } else { 0.0 }) }); let t22: f64 = (if (self.g_pg_5827.get() == 7.0) { 0.8 } else { 0.0 }); let t23: f64 = self.g_WET_5931.getf(self.g_pg_5827.get()); let t24: f64 = 0.0; let t25: f64 = 0.0; let t26: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t27: NMap<f64> = <NMap<f64>>::of(); let t28: f64 = 24.0; let t29: f64 = 30.0; let t30: f64 = 2.0; let t31: f64 = 0.0; let t32: f64 = 1.6; let t33: f64 = 9.0; let t34: f64 = 0.0; let t35: NMap<R<S12>> = <NMap<R<S12>>>::of(); let t36: R<S19> = self.f_newSkein_890(190); let t37: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t38: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t39: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t40: f64 = 0.0; let t41: f64 = 0.0; let t42: f64 = 99.0; let t43: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![]); let t44: f64 = 1.0; let t45: f64 = 1.0; let t46: f64 = 0.0; R::new(S8 { d: [Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t44), Cell::new(t45), Cell::new(t46)], x: Default::default(), v_: JC::new(t2), r_: JC::new(t3), hv_: JC::new(t4), bg_: JC::new(t9), tr_: JC::new(t17), DF_: JC::new(t26), LV_: JC::new(t27), G_: JC::new(t35), sk_: JC::new(t36), sp_: JC::new(t37), rg_: JC::new(t38), pf_: JC::new(t39), HB_: JC::new(t43), sfr_: JC::new(<R<S20>>::u()), farR_: JC::new(<Arr<f64>>::u()) }) }; t0.mlg_.set(t1.clone()); t1 });;
            self.g_S_5821.r().hv_.r().setf(self.g_T3_5828.get(), 1.0);;
            if !tr(self.g_SKY_5864.atf(self.g_T3_5828.get()).getf(self.g_pg_5827.get())) {
                self.g_S_5821.r().sk_.r().on_.set(0.0);;
            }
        }
        { let t47 = self.g_S_5821.get(); let t48 = t47.d[2].get(); let t49 = (t48 + self.g_dt_5826.get()); t47.d[2].set(t49);  };
        { let t50 = self.g_S_5821.get(); let t51 = t50.d[3].get(); let n_ = t51 + 1.0; t50.d[3].set(n_);  };
        self.g_t_5825.set(self.g_S_5821.r().d[2].get());;
        if !same(self.g_S_5821.r().d[0].get(), self.g_pg_5827.get()) {
            self.g_S_5821.r().d[18].set(((if (((self.g_S_5821.r().d[0].get() >= 5.0) && (self.g_S_5821.r().d[0].get() <= 8.0)) && (self.g_pg_5827.get() < 2.0)) { 1 } else { 0 }) as f64));;
            self.g_S_5821.r().d[1].set(0.0);;
            self.g_S_5821.r().d[30].set(0.0);;
        }
        if (!((self.g_S_5821.r().d[5].get()).is_nan()) && !same(self.g_S_5821.r().d[5].get(), self.g_T3_5828.get())) {
            self.g_S_5821.r().d[1].set(m::min(self.g_S_5821.r().d[1].get(), 1.4));;
            self.g_S_5821.r().d[28].set(0.0);;
        }
        if (self.g_S_5821.r().d[1].get() == 0.0) {
            self.g_S_5821.r().d[28].set(0.0);;
        }
        self.g_S_5821.r().d[5].set(self.g_T3_5828.get());;
        { let t52 = self.g_S_5821.get(); let t53 = t52.d[1].get(); let t54 = (t53 + self.g_dt_5826.get()); t52.d[1].set(t54);  };
        { let t55 = self.g_S_5821.get(); let t56 = t55.d[28].get(); let t57 = (t56 + self.g_dt_5826.get()); t55.d[28].set(t57);  };
        { let t58 = self.g_S_5821.get(); let t59 = t58.d[27].get(); let t60 = (t59 - self.g_dt_5826.get()); t58.d[27].set(t60);  };
        self.g_S_5821.r().d[0].set(self.g_pg_5827.get());;
        i_6766 = 0;;
        'l1: while (i_6766 < 12) {
            { let t61 = (self.g_S_5821.r().v_.get()); let t62 = i_6766; let t63 = t61.get(t62); let t64 = (t63 + ((((if ((i_6766 as f64) == self.g_pg_5827.get()) { 1 } else { 0 }) as f64) - self.g_S_5821.r().v_.r().get(i_6766)) * (1.0 - m::exp(((-self.g_dt_5826.get()) * 0.21))))); t61.set(t62, t64);  };
            { let t65 = (self.g_S_5821.r().r_.get()); let t66 = i_6766; let t67 = self.f_clamp_828((self.g_S_5821.r().r_.r().get(i_6766) + (if ((i_6766 as f64) == self.g_pg_5827.get()) { (if (self.g_S_5821.r().d[1].get() > 3.0) { (self.g_dt_5826.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5826.get()) / 8.0) })), 0.0, 1.0); t65.set(t66, t67); };
            i_6766 = i_6766 + 1;
        }
        self.g_w_5823.set(self.f_share_954(&self.g_S_5821.r().v_.get()));;
        self.g_r_5824.set(self.g_S_5821.r().r_.get());;
        i_2_9357 = 0;;
        'l2: while (i_2_9357 < 3) {
            { let t68 = (self.g_S_5821.r().hv_.get()); let t69 = i_2_9357; let t70 = self.f_clamp_828((self.g_S_5821.r().hv_.r().get(i_2_9357) + ((if ((i_2_9357 as f64) == self.g_T3_5828.get()) { self.g_dt_5826.get() } else { (-self.g_dt_5826.get()) }) / 10.0)), 0.0, 1.0); t68.set(t69, t70); };
            i_2_9357 = i_2_9357 + 1;
        }
        a_6771 = self.f_share_954(&self.g_S_5821.r().hv_.get());;
        self.g_wd_5829.set(a_6771.get(0));;
        self.g_wu_5830.set(a_6771.get(1));;
        self.g_wn_5831.set(a_6771.get(2));;
        self.g_P_5822.set(R::new(S21 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6767 = 0;;
        'l3: while (j_6767 < self.g_PN_5795.len()) {
            c0_6773 = 0.0;
            c1_6774 = 0.0;
            c2_6775 = 0.0;
            h_6768 = 0;;
            'l4: while (h_6768 < 3) {
                if (a_6771.get(h_6768) > 0.0) {
                    i_3_9358 = 0;;
                    'l5: while (i_3_9358 < 12) {
                        if (self.g_w_5823.r().get(i_3_9358) > 0.0) {
                            n_6769 = (a_6771.get(h_6768) * self.g_w_5823.r().get(i_3_9358));;
                            u_6770 = self.g_PAL_5794.at(h_6768).at(i_3_9358).get(j_6767);;
                            c0_6773 = (c0_6773 + (u_6770.get(0) * n_6769));;
                            c1_6774 = (c1_6774 + (u_6770.get(1) * n_6769));;
                            c2_6775 = (c2_6775 + (u_6770.get(2) * n_6769));;
                        }
                        i_3_9358 = i_3_9358 + 1;
                    }
                }
                h_6768 = h_6768 + 1;
            }
            self.g_P_5822.r().ds(self.g_PN_5795.get(j_6767), Arr::<f64>::of(vec![c0_6773, c1_6774, c2_6775]));;
            j_6767 = j_6767 + 1;
        }
        self.g_ik_5835.set(self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[0].get(), &self.g_P_5822.r().d[1].get(), 0.5), &Arr::<f64>::of(vec![18.0, 14.0, 52.0]), 0.62));;
        self.g_foam_5836.set(self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.5 * self.g_wd_5829.get())), &self.g_P_5822.r().d[3].get(), 0.12));;
        self.g_sunV_5832.set((self.g_wu_5830.get() * self.f_by_871(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.45, 0.7, 0.0]))));;
        self.g_sunD_5843.set((self.g_wd_5829.get() * self.f_by_871(&Arr::<f64>::of(vec![1.0, 0.9, 0.85, 0.0, 0.5, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_lamp_5844.set(m::max(0.0, ((self.g_wn_5831.get() + (0.95 * self.g_wu_5830.get())) + (self.g_wd_5829.get() * self.f_by_871(&self.g_LM_5934)))));;
        self.g_moonV_5833.set((self.g_wn_5831.get() * self.f_by_871(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.55, 0.0, 0.0, 0.9, 0.0, 0.55, 0.0, 0.0]))));;
        self.g_dark_5834.set((((self.g_wu_5830.get() * self.f_by_871(&Arr::<f64>::of(vec![0.32, 0.28, 0.34, 0.28, 0.2, 0.26, 0.3, 0.3, 0.26, 0.2, 0.32, 0.36]))) + (self.g_wn_5831.get() * self.f_by_871(&Arr::<f64>::of(vec![0.34, 0.32, 0.34, 0.38, 0.3, 0.36, 0.36, 0.26, 0.36, 0.26, 0.32, 0.4])))) + (self.g_wd_5829.get() * self.f_by_871(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.06, 0.06, 0.08, 0.14, 0.0, 0.12, 0.0, 0.0, 0.14])))));;
        self.g_LEAN_5838.set(self.f_by_871(&self.g_LN_5932));;
        self.g_GAMP_5839.set(self.f_by_871(&self.g_GA_5933));;
        self.g_WIND_5840.set(self.f_by_871(&self.g_WI_5935));;
        { let t71 = self.g_S_5821.get(); let t72 = t71.d[21].get(); let t73 = (t72 + (self.g_dt_5826.get() * (0.85 + (1.6 * self.g_WIND_5840.get())))); t71.d[21].set(t73);  };
        { let t74 = self.g_S_5821.get(); let t75 = t74.d[22].get(); let t76 = (t75 + (self.g_dt_5826.get() * (1.6 + (9.0 * self.g_WIND_5840.get())))); t74.d[22].set(t76);  };
        u_3_9365 = (if (self.g_S_5821.r().d[1].get() > 5.0) { 1 } else { 0 });;
        let _ = self.f_to_872(Sym(138), self.g_LVL_5930.getf(self.g_pg_5827.get()), (0.8 * (u_3_9365 as f64)));
        let _ = self.f_to_872(Sym(139), ((if (self.g_pg_5827.get() == 9.0) { 1 } else { 0 }) as f64), (0.085 * (u_3_9365 as f64)));
        let _ = self.f_to_872(Sym(140), ((if (self.g_pg_5827.get() == 8.0) { 1 } else { 0 }) as f64), (0.09 * (u_3_9365 as f64)));
        let _ = self.f_to_872(Sym(141), (if (self.g_pg_5827.get() == 9.0) { 1.0 } else { (if (self.g_pg_5827.get() == 8.0) { 0.42 } else { 0.0 }) }), (0.085 * (u_3_9365 as f64)));
        let _ = self.f_to_872(Sym(142), ((if (self.g_pg_5827.get() == 7.0) { 1 } else { 0 }) as f64), ((if (self.g_pg_5827.get() == 7.0) { 0.07 } else { 0.1 }) * (u_3_9365 as f64)));
        let _ = self.f_to_872(Sym(143), self.g_WET_5931.getf(self.g_pg_5827.get()), (0.1 * (u_3_9365 as f64)));
        self.g_S_5821.r().d[31].set(self.g_S_5821.r().d[12].get());;
        { let t77 = self.g_S_5821.get(); let t78 = t77.d[19].get(); let t79 = (t78 + (self.g_dt_5826.get() * ((0.8 + (1.5 * self.g_w_5823.r().get(2))) + (1.4 * self.g_w_5823.r().get(11))))); t77.d[19].set(t79);  };
        { let t80 = self.g_S_5821.get(); let t81 = t80.d[20].get(); let t82 = (t81 + (self.g_dt_5826.get() * 7.5)); t80.d[20].set(t82);  };
        if (self.g_S_5821.r().HB_.r().len() != 0) {
            self.g_S_5821.r().HB_.r().set_len(0.0);
        }
    }

    fn f_skyRows_874(&self) {
        let mut bg_6141: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6142: i64 = 0;
        let mut y_6143: i64 = 0;
        let mut ST_6144: Arr<R<S22>> = <Arr<R<S22>>>::u();
        bg_6141 = self.g_S_5821.r().bg_.get();
        ST_6144 = Arr::<R<S22>>::of(vec![R::new(S22 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5822.r().d[6].get()) }), R::new(S22 { _0_: Cell::new(8.0), _1_: JC::new(self.g_P_5822.r().d[7].get()) }), R::new(S22 { _0_: Cell::new(16.0), _1_: JC::new(self.g_P_5822.r().d[8].get()) }), R::new(S22 { _0_: Cell::new(24.0), _1_: JC::new(self.g_P_5822.r().d[4].get()) }), R::new(S22 { _0_: Cell::new(((31 + 1) as f64)), _1_: JC::new(self.g_P_5822.r().d[5].get()) })]);
        y_6143 = 0;; i_6142 = 0;;
        'l1: while (y_6143 <= 31) {
            'l2: while ((i_6142 < 3) && ((y_6143 as f64) >= ST_6144.at((i_6142 + 1))._0_.get())) {
                i_6142 = i_6142 + 1;
            }
            { let t0 = y_6143; let t1 = self.f_mx_832(&ST_6144.at(i_6142)._1_.get(), &ST_6144.at((i_6142 + 1))._1_.get(), (((y_6143 as f64) - ST_6144.at(i_6142)._0_.get()) / (ST_6144.at((i_6142 + 1))._0_.get() - ST_6144.at(i_6142)._0_.get()))); bg_6141.set(t0, t1); };
            y_6143 = y_6143 + 1;
        }
    }

    fn f_fillRow_875(&self, y_6145: i64, u_6146: &Arr<f64>) {
        let mut i3_6147: i64 = 0;
        let mut x_6148: i64 = 0;
        i3_6147 = ((y_6145 * 128) * 3);
        x_6148 = (i3_6147 + (128 * 3));
        'l1: while (i3_6147 < x_6148) {
            self.g_F_5769.r().set(i3_6147, u_6146.get(0));;
            self.g_F_5769.r().set((i3_6147 + 1), u_6146.get(1));;
            self.g_F_5769.r().set((i3_6147 + 2), u_6146.get(2));;
            i3_6147 = (i3_6147 + 3);;
        }
    }

    fn f_skyFill_876(&self) {
        let mut y_6149: i64 = 0;
        y_6149 = 0;
        'l1: while (y_6149 <= 31) {
            self.f_fillRow_875(y_6149, &self.g_S_5821.r().bg_.r().get(y_6149));
            y_6149 = y_6149 + 1;
        }
    }

    fn f_q_834(&self, x_5955: f64, y_5956: f64, c_5957: &Arr<f64>, a_5958: f64) {
        let mut i_5959: i64 = 0;
        let mut x_2_9005: i64 = 0;
        let mut y_2_9006: i64 = 0;
        x_2_9005 = i64f(m::floor(x_5955));;
        y_2_9006 = i64f(m::floor(y_5956));;
        if ((((x_2_9005 < 0) || (y_2_9006 < 0)) || (x_2_9005 >= 128)) || (y_2_9006 >= 64)) {
            return;
        }
        i_5959 = (((y_2_9006 * 128) + x_2_9005) * 3);
        if (a_5958.is_nan() || (a_5958 >= 1.0)) {
            self.g_F_5769.r().set(i_5959, c_5957.get(0));;
            self.g_F_5769.r().set((i_5959 + 1), c_5957.get(1));;
            self.g_F_5769.r().set((i_5959 + 2), c_5957.get(2));;
        } else {
            if (a_5958 > 0.0) {
                { let t0 = self.g_F_5769.get(); let t1 = i_5959; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5957.get(0) - (self.g_F_5769.r().geti(i_5959) as f64)) * a_5958)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5769.get(); let t5 = (i_5959 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5957.get(1) - (self.g_F_5769.r().geti((i_5959 + 1)) as f64)) * a_5958)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5769.get(); let t9 = (i_5959 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5957.get(2) - (self.g_F_5769.r().geti((i_5959 + 2)) as f64)) * a_5958)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_stars_878(&self) {
        let mut a_6150: f64 = f64::NAN;
        let mut i_6151: i64 = 0;
        let mut s_6152: [f64; 3] = <[f64; 3]>::u();
        a_6150 = (self.g_wn_5831.get() * self.f_by_871(&Arr::<f64>::of(vec![1.0, 0.8, 0.9, 0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.5, 0.0])));;
        if (a_6150 > 0.03) {
            i_6151 = 0;;
            'l1: while (i_6151 < self.g_STARS_5806.len()) {
                s_6152 = self.g_STARS_5806.get(i_6151);;
                if ((((s_6152[0] - 84.0) * (s_6152[0] - 84.0)) + ((s_6152[1] - 20.0) * (s_6152[1] - 20.0))) > 540.0) {
                    self.f_q_834(s_6152[0], s_6152[1], &self.g_P_5822.r().d[2].get(), ((a_6150 * (0.25 + (0.4 * s_6152[2]))) * (0.85 + (0.15 * m::sin(((self.g_t_5825.get() * 0.7) + ((i_6151 * 2) as f64)))))));
                }
                i_6151 = i_6151 + 1;
            }
        }
    }

    fn f_sm_830(&self, p_5945: f64, a_5946: f64, b_5947: f64) -> f64 {
        let mut t_5948: f64 = f64::NAN;
        t_5948 = self.f_clamp_828(((p_5945 - a_5946) / (b_5947 - a_5946)), 0.0, 1.0);
        return ((t_5948 * t_5948) * (3.0 - (2.0 * t_5948)));
    }

    fn f_glo_839(&self, cx_5991: f64, cy_5992: f64, r_5993: f64, c_5994: &Arr<f64>, a_5995: f64) {
        let mut g_5996: Ta<f32> = <Ta<f32>>::u();
        let mut n_5997: f64 = f64::NAN;
        let mut x_5998: f64 = f64::NAN;
        let mut y_5999: f64 = f64::NAN;
        let mut d_6000: f64 = f64::NAN;
        let mut i_6001: f64 = f64::NAN;
        let mut cx_2_9022: i64 = 0;
        let mut cy_2_9023: i64 = 0;
        let mut y_3_9025: f64 = f64::NAN;
        let mut x_3_9027: f64 = f64::NAN;
        let mut d_3_9029: f64 = f64::NAN;
        cx_2_9022 = i64f(m::round(cx_5991));;
        cy_2_9023 = i64f(m::round(cy_5992));;
        g_5996 = self.g_GM_5788.get(r_5993);
        n_5997 = ((2.0 * r_5993) + 1.0);
        if (a_5995 <= 0.01) {
            return;
        }
        if !g_5996.clone().some() {
            g_5996 = { let t0 = r_5993; let t1 = Ta::<f32>::new((n_5997 * n_5997)); self.g_GM_5788.set(t0, t1.clone()); t1 };;
            y_5999 = (-r_5993);;
            'l1: while (y_5999 <= r_5993) {
                x_5998 = (-r_5993);;
                'l2: while (x_5998 <= r_5993) {
                    d_6000 = m::max(0.0, (1.0 - (m::sqrt(((x_5998 * x_5998) + (y_5999 * y_5999))) / r_5993)));;
                    g_5996.setf(((((y_5999 + r_5993) * n_5997) + x_5998) + r_5993), ((d_6000 * d_6000) * (1.6 - (0.6 * d_6000))));;
                    x_5998 = x_5998 + 1.0;
                }
                y_5999 = y_5999 + 1.0;
            }
        }
        y_3_9025 = m::max(0.0, ((cy_2_9023 as f64) - r_5993));;
        'l3: while (y_3_9025 <= m::min(((64 - 1) as f64), ((cy_2_9023 as f64) + r_5993))) {
            x_3_9027 = m::max(0.0, ((cx_2_9022 as f64) - r_5993));;
            'l4: while (x_3_9027 <= m::min(((128 - 1) as f64), ((cx_2_9022 as f64) + r_5993))) {
                'c4: {
                    d_3_9029 = (g_5996.getf(((((((y_3_9025 - (cy_2_9023 as f64)) + r_5993) * n_5997) + x_3_9027) - (cx_2_9022 as f64)) + r_5993)) * a_5995);;
                    if !tr(d_3_9029) {
                        break 'c4;
                    }
                    i_6001 = (((y_3_9025 * 128.0) + x_3_9027) * 3.0);;
                    { let t2 = self.g_F_5769.get(); let t3 = i_6001; let t4 = t2.getif(t3); let t5 = ((t4 as f64) + ((c_5994.get(0) * d_3_9029) * (1.0 - ((self.g_F_5769.r().getif(i_6001) as f64) / 255.0)))); t2.setf(t3, t5);  };
                    { let t6 = self.g_F_5769.get(); let t7 = (i_6001 + 1.0); let t8 = t6.getif(t7); let t9 = ((t8 as f64) + ((c_5994.get(1) * d_3_9029) * (1.0 - ((self.g_F_5769.r().getif((i_6001 + 1.0)) as f64) / 255.0)))); t6.setf(t7, t9);  };
                    { let t10 = self.g_F_5769.get(); let t11 = (i_6001 + 2.0); let t12 = t10.getif(t11); let t13 = ((t12 as f64) + ((c_5994.get(2) * d_3_9029) * (1.0 - ((self.g_F_5769.r().getif((i_6001 + 2.0)) as f64) / 255.0)))); t10.setf(t11, t13);  };
                }
                x_3_9027 = x_3_9027 + 1.0;
            }
            y_3_9025 = y_3_9025 + 1.0;
        }
    }

    fn f_disc_840(&self, cx_6002: f64, cy_6003: f64, r_6004: f64, c_6005: &Arr<f64>, a_6006: f64, y1_6007: i64) {
        let mut y_6008: i64 = 0;
        let mut h_6009: f64 = f64::NAN;
        let mut x_6010: i64 = 0;
        y_6008 = i64f(m::ceil((cy_6003 - r_6004)));
        'l1: while ((y_6008 as f64) <= (cy_6003 + r_6004)) {
            if (y_6008 >= y1_6007) {
                break 'l1;
            }
            h_6009 = m::sqrt(m::max(0.0, ((r_6004 * r_6004) - (((y_6008 as f64) - cy_6003) * ((y_6008 as f64) - cy_6003)))));
            x_6010 = i64f(m::ceil((cx_6002 - h_6009)));
            'l2: while ((x_6010 as f64) <= (cx_6002 + h_6009)) {
                self.f_q_834((x_6010 as f64), (y_6008 as f64), &c_6005, a_6006);
                x_6010 = x_6010 + 1;
            }
            y_6008 = y_6008 + 1;
        }
    }

    fn f_moon_881(&self, cy_6158: f64, a_6159: f64) {
        let mut i_6160: i64 = 0;
        let mut m_6161: [f64; 3] = <[f64; 3]>::u();
        let mut y_6162: f64 = f64::NAN;
        let mut c_6163: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lo_6164: Arr<f64> = <Arr<f64>>::u();
        let mut cy_2_9067: i64 = 0;
        c_6163 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 253.0, 240.0]), 0.55), <Arr<f64>>::u(), <Arr<f64>>::u()]);
        cy_2_9067 = i64f(m::round(cy_6158));;
        {  let t0 = self.f_mx_832(&c_6163.get(0), &self.g_P_5822.r().d[4].get(), 0.12); c_6163.set(1, t0); };
        {  let t1 = self.f_mx_832(&c_6163.get(0), &self.g_P_5822.r().d[4].get(), 0.24); c_6163.set(2, t1); };
        lo_6164 = self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![250.0, 196.0, 120.0]), 0.5);;
        self.f_glo_839(84.0, (cy_2_9067 as f64), 34.0, &self.f_mx_832(&self.g_P_5822.r().d[9].get(), &self.g_P_5822.r().d[5].get(), 0.4), (0.42 * a_6159));
        i_6160 = 0;;
        'l1: while (i_6160 < self.g_MM_5855.len()) {
            'c1: {
                m_6161 = self.g_MM_5855.get(i_6160);;
                y_6162 = ((cy_2_9067 as f64) + m_6161[1]);;
                if (y_6162 > 31.0) {
                    break 'c1;
                }
                self.f_q_834((84.0 + m_6161[0]), y_6162, &self.f_mx_832(&c_6163.getf(m_6161[2]), &lo_6164, (0.55 * self.f_sm_830(y_6162, 12.0, 32.0))), a_6159);
            }
            i_6160 = i_6160 + 1;
        }
    }

    fn f_lights_879(&self) {
        let mut a_6153: f64 = f64::NAN;
        let mut u_6154: f64 = f64::NAN;
        let mut u_2_9065: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9066: f64 = f64::NAN;
        u_6154 = { let t0 = ((self.g_T3_5828.get() == 0.0) as i64 as f64); if tr(t0) { { let t1 = { let t2 = { let t3 = { let t4 = self.g_S_5821.r().d[18].get(); if tr(t4) { ((self.g_S_5821.r().d[1].get() < 100.0) as i64 as f64) } else { t4 } }; if tr(t3) { t3 } else { ((self.g_pg_5827.get() == 5.0) as i64 as f64) } }; if tr(t2) { t2 } else { ((self.g_pg_5827.get() == 6.0) as i64 as f64) } }; if tr(t1) { t1 } else { ((self.g_pg_5827.get() == 8.0) as i64 as f64) } } } else { t0 } };;
        { let t5 = self.g_S_5821.get(); let t6 = t5.d[4].get(); let t7 = (t6 + (self.f_clamp_828(((vgf(&([((if ((self.g_S_5821.r().d[4].get() > 40.0) && (self.g_S_5821.r().d[7].get() < 44.0)) { 44 } else { (if tr(u_6154) { (-16) } else { 14 }) }) as f64), 24.0, 44.0]), self.g_T3_5828.get()) - self.g_S_5821.r().d[4].get()) * 0.5), -4.0, 4.0) * self.g_dt_5826.get())); t5.d[4].set(t7);  };
        { let t8 = self.g_S_5821.get(); let t9 = t8.d[6].get(); let t10 = (t9 + (self.f_clamp_828(((vgf(&([85.0, 52.0, 52.0]), self.g_T3_5828.get()) - self.g_S_5821.r().d[6].get()) * 0.5), -5.0, 5.0) * self.g_dt_5826.get())); t8.d[6].set(t10);  };
        { let t11 = self.g_S_5821.get(); let t12 = t11.d[7].get(); let t13 = (t12 + (self.f_clamp_828(((vgf(&([56.0, 56.0, 20.0]), self.g_T3_5828.get()) - self.g_S_5821.r().d[7].get()) * 0.5), -5.0, 5.0) * self.g_dt_5826.get())); t11.d[7].set(t13);  };
        a_6153 = m::min(1.0, m::max(((self.g_sunV_5832.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5))) * 1.3), ((self.g_sunD_5843.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5))) * 1.2)));;
        if (((a_6153 > 0.02) && (self.g_S_5821.r().d[4].get() < 40.0)) && (self.g_S_5821.r().d[4].get() > -14.0)) {
            u_2_9065 = self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 252.0, 232.0]), 0.6);;
            self.f_glo_839(self.g_S_5821.r().d[6].get(), self.g_S_5821.r().d[4].get(), 34.0, &self.g_P_5822.r().d[9].get(), ((0.4 * (self.g_sunV_5832.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5)))) + (0.12 * (self.g_sunD_5843.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5))))));
            self.f_disc_840(self.g_S_5821.r().d[6].get(), self.g_S_5821.r().d[4].get(), 10.4, &self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 120.0, 60.0]), 0.35), &self.f_mx_832(&self.g_P_5822.r().d[4].get(), &u_2_9065, 0.5), self.g_wd_5829.get()), (0.6 * a_6153), 31);
            self.f_disc_840(self.g_S_5821.r().d[6].get(), self.g_S_5821.r().d[4].get(), 8.6, &self.f_mx_832(&u_2_9065, &Arr::<f64>::of(vec![255.0, 250.0, 214.0]), self.g_wd_5829.get()), a_6153, 31);
        }
        if (((self.g_moonV_5833.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5))) > 0.02) && (self.g_S_5821.r().d[7].get() < 54.0)) {
            a_2_9066 = m::min(1.0, (((self.g_moonV_5833.get() * (1.0 - self.f_sm_830(self.g_w_5823.r().get(10), 0.0, 0.5))) - ((0.55 * self.g_wn_5831.get()) * self.g_w_5823.r().get(9))) * 1.5));;
            if (a_2_9066 > 0.02) {
                self.f_moon_881(self.g_S_5821.r().d[7].get(), a_2_9066);
            }
        }
    }

    fn f_tones_883(&self, N_6171: &Arr<Arr<f64>>, D_6172: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        return N_6171.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6173: Arr<f64> = b0_; let mut i_6174: i64 = b1_;         return self.f_mx_832(&D_6172.get(i_6174), &c_6173, self.g_wn_5831.get());
 });
    }

    fn f_mod_833(&self, a_5953: f64, b_5954: f64) -> f64 {
        return (((a_5953 % b_5954) + b_5954) % b_5954);
    }

    fn f_cld_868(&self, M_6104: &R<S24>, X_6105: f64, Y_6106: f64, A_6107: &Arr<Arr<f64>>, B_6108: &Arr<Arr<f64>>, ub_6109: f64, a_6110: f64, y1_6111: f64) {
        let mut w_6112: f64 = f64::NAN;
        let mut y_6113: i64 = 0;
        let mut x_6114: i64 = 0;
        let mut i_6115: f64 = f64::NAN;
        let mut j_6116: i64 = 0;
        let mut t_6117: Arr<f64> = <Arr<f64>>::u();
        let mut u_6118: Arr<f64> = <Arr<f64>>::u();
        let mut v_6119: Arr<f64> = <Arr<f64>>::u();
        let mut k_6120: i64 = 0;
        let mut lo_6121: bool = false;
        let mut hi_6122: bool = false;
        let mut X_2_9053: i64 = 0;
        let mut Y_2_9054: i64 = 0;
        let mut y1_2_9055: f64 = f64::NAN;
        X_2_9053 = i64f(m::round(X_6105));;
        Y_2_9054 = i64f(m::round(Y_6106));;
        if (a_6110 <= 0.01) {
            return;
        }
        w_6112 = M_6104.w_.get();
        lo_6121 = (ub_6109 < 0.02);
        hi_6122 = (ub_6109 > 0.98);
        y1_2_9055 = m::min(M_6104.h_.get(), ({ let t0 = y1_6111; if tr(t0) { t0 } else { ((31 + 1) as f64) } } - (Y_2_9054 as f64)));;
        y_6113 = 0.max((-Y_2_9054));;
        'l1: while ((y_6113 as f64) < y1_2_9055) {
            x_6114 = 0.max((-X_2_9053));;
            'l2: while (((x_6114 as f64) < w_6112) && ((x_6114 + X_2_9053) < 128)) {
                'c2: {
                    i_6115 = (((y_6113 as f64) * w_6112) + (x_6114 as f64));;
                    if !(M_6104.a_.r().getif(i_6115) != 0) {
                        break 'c2;
                    }
                    j_6116 = (((((y_6113 + Y_2_9054) * 128) + x_6114) + X_2_9053) * 3);;
                    if lo_6121 {
                        t_6117 = A_6107.get((M_6104.a_.r().getif(i_6115) - 1));;
                    } else {
                        if hi_6122 {
                            t_6117 = B_6108.get((M_6104.b_.r().getif(i_6115) - 1));;
                        } else {
                            u_6118 = A_6107.get((M_6104.a_.r().getif(i_6115) - 1));;
                            v_6119 = B_6108.get((M_6104.b_.r().getif(i_6115) - 1));;
                            k_6120 = 0;;
                            'l3: while (k_6120 < 3) {
                                { let t1 = self.g_F_5769.get(); let t2 = (j_6116 + k_6120); let t3 = t1.geti(t2); let t4 = ((t3 as f64) + (((u_6118.get(k_6120) + ((v_6119.get(k_6120) - u_6118.get(k_6120)) * ub_6109)) - (self.g_F_5769.r().geti((j_6116 + k_6120)) as f64)) * a_6110)); t1.set(t2, t4);  };
                                k_6120 = k_6120 + 1;
                            }
                            break 'c2;
                        }
                    }
                    if (a_6110 > 0.99) {
                        self.g_F_5769.r().set(j_6116, t_6117.get(0));;
                        self.g_F_5769.r().set((j_6116 + 1), t_6117.get(1));;
                        self.g_F_5769.r().set((j_6116 + 2), t_6117.get(2));;
                    } else {
                        { let t5 = self.g_F_5769.get(); let t6 = j_6116; let t7 = t5.geti(t6); let t8 = ((t7 as f64) + ((t_6117.get(0) - (self.g_F_5769.r().geti(j_6116) as f64)) * a_6110)); t5.set(t6, t8);  };
                        { let t9 = self.g_F_5769.get(); let t10 = (j_6116 + 1); let t11 = t9.geti(t10); let t12 = ((t11 as f64) + ((t_6117.get(1) - (self.g_F_5769.r().geti((j_6116 + 1)) as f64)) * a_6110)); t9.set(t10, t12);  };
                        { let t13 = self.g_F_5769.get(); let t14 = (j_6116 + 2); let t15 = t13.geti(t14); let t16 = ((t15 as f64) + ((t_6117.get(2) - (self.g_F_5769.r().geti((j_6116 + 2)) as f64)) * a_6110)); t13.set(t14, t16);  };
                    }
                }
                x_6114 = x_6114 + 1;
            }
            y_6113 = y_6113 + 1;
        }
    }

    fn f_hs_831(&self, n_5949: f64) -> f64 {
        let mut n_2_9004: f64 = f64::NAN;
        n_2_9004 = (m::sin(((n_5949 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9004 - (i64f(m::floor(n_2_9004)) as f64));
    }

    fn f_lerp_829(&self, a_5942: f64, b_5943: f64, t_5944: f64) -> f64 {
        return (a_5942 + ((b_5943 - a_5942) * t_5944));
    }

    fn f_vn_841(&self, x_6011: f64, y_6012: f64, s_6013: i64) -> f64 {
        let mut a_6014: i64 = 0;
        let mut b_6015: i64 = 0;
        let mut u_6016: f64 = f64::NAN;
        let mut v_6017: f64 = f64::NAN;
        let mut k_6018: f64 = f64::NAN;
        let mut u_2_9033: f64 = f64::NAN;
        let mut v_2_9034: f64 = f64::NAN;
        a_6014 = i64f(m::floor(x_6011));
        b_6015 = i64f(m::floor(y_6012));
        u_6016 = (x_6011 - (a_6014 as f64));
        v_6017 = (y_6012 - (b_6015 as f64));
        k_6018 = ((s_6013 as f64) * 57.3);
        u_2_9033 = ((u_6016 * u_6016) * (3.0 - (2.0 * u_6016)));;
        v_2_9034 = ((v_6017 * v_6017) * (3.0 - (2.0 * v_6017)));;
        return self.f_lerp_829(self.f_lerp_829(self.f_hs_831((((a_6014 as f64) + ((b_6015 as f64) * 71.7)) + k_6018)), self.f_hs_831(((((a_6014 + 1) as f64) + ((b_6015 as f64) * 71.7)) + k_6018)), u_2_9033), self.f_lerp_829(self.f_hs_831((((a_6014 as f64) + (((b_6015 + 1) as f64) * 71.7)) + k_6018)), self.f_hs_831(((((a_6014 + 1) as f64) + (((b_6015 + 1) as f64) * 71.7)) + k_6018)), u_2_9033), v_2_9034);
    }

    fn f_idn_589(&self, s_3739: Sym) -> f64 {
        let mut i_3740: i64 = 0;
        let mut h_3741: f64 = f64::NAN;
        h_3741 = 7.0;
        i_3740 = 0;;
        'l1: while (i_3740 < self.st.len(s_3739)) {
            h_3741 = (((h_3741 * 31.0) + self.st.code_at(s_3739, (i_3740 as f64))) % 9973.0);;
            i_3740 = i_3740 + 1;
        }
        return h_3741;
    }

    fn f_make_595(&self, c_3783: &R<S25>) -> R<S20> {
        let mut f_3784: R<S20> = <R<S20>>::u();
        f_3784 = R::new(S20 { m_: JC::new(<R<S26>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3783.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3783.tint_.get().is_nan()) { 0.45 } else { c_3783.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3783.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3783.rain_.get().is_nan()) { 1.0 } else { c_3783.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3783.ground_.get(); if tr(t7) { t7 } else { c_3783.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3783.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3783.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3783.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3783.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3783.haze_.get().is_nan()) { 0.2 } else { c_3783.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3783.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3783.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3783.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3783.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3783.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3783.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3783.flash_.get().is_nan()) { 1.0 } else { c_3783.flash_.get() })), top_: Cell::new((if (c_3783.top_.get().is_nan()) { 1.0 } else { c_3783.top_.get() })), pt_: Cell::new(0.0) });
        f_3784.sy_.set(((f_3784.base_.get() - f_3784.top_.get()) / 29.0));;
        f_3784.sa_.set(m::min((f_3784.sy_.get() * 1.08), 1.0));;
        if !f_3784.free_.get().some() {
            f_3784.free_.set([f_3784.x0_.get(), f_3784.x1_.get()]);;
        }
        f_3784.sx_.set((if (c_3783.size_.get() == Sym(145)) { 1.0 } else { (if (c_3783.size_.get() == Sym(146)) { 0.66 } else { (if (c_3783.size_.get() == Sym(147)) { 0.42 } else { ((c_3783.size_.get().some() || tr(m::min(1.0, (f_3784.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3784.sx_.set(m::max(f_3784.sx_.get(), (((f_3784.x1_.get() - f_3784.x0_.get()) + 12.0) / 148.0)));;
        return f_3784.clone();
    }

    fn f_cl_590(&self, v_3742: f64, a_3743: f64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { a_3743 } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_hs_588(&self, a_3736: f64, b_3737: f64) -> f64 {
        let mut n_3738: f64 = f64::NAN;
        n_3738 = (m::sin((((a_3736 * 127.1) + (b_3737 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3738 - (i64f(m::floor(n_3738)) as f64));
    }

    fn f_deal_597(&self, b_3797: i64, K_3789: i64, id_3785: f64) -> Arr<f64> {
        let mut i_3798: i64 = 0;
        let mut j_3799: i64 = 0;
        let mut v_3800: f64 = f64::NAN;
        let mut o_3801: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7993: i64 = 0;
        o_3801 = Arr::<f64>::of(vec![]);
        i_3798 = 0;;
        'l1: while (i_3798 < K_3789) {
            let _ = o_3801.push((i_3798 as f64));
            i_3798 = i_3798 + 1;
        }
        i_2_7993 = (K_3789 - 1);;
        'l2: while (i_2_7993 > 0) {
            j_3799 = i64f(m::floor((self.f_hs_588((id_3785 + ((b_3797 * 17) as f64)), (i_2_7993 as f64)) * ((i_2_7993 + 1) as f64))));;
            v_3800 = o_3801.get(i_2_7993);;
            o_3801.set(i_2_7993, o_3801.get(j_3799));;
            o_3801.set(j_3799, v_3800);;
            i_2_7993 = i_2_7993 - 1;
        }
        return o_3801.clone();
    }

    fn f_pick_596(&self, id_3785: f64, n_3786: f64, only_3787: Sym) -> f64 {
        let mut L_3788: Sym = Sym(0);
        let mut K_3789: i64 = 0;
        let mut b_3790: i64 = 0;
        let mut i_3791: i64 = 0;
        let mut o_3792: Arr<f64> = <Arr<f64>>::u();
        let mut p_3793: f64 = f64::NAN;
        let mut v_3794: Sym = Sym(0);
        let mut V_3795: Arr<f64> = <Arr<f64>>::u();
        L_3788 = { let t0 = only_3787; if t0.some() { t0 } else { Sym(148) } };
        K_3789 = self.st.len(L_3788);
        b_3790 = i64f(m::floor((n_3786 / (K_3789 as f64))));
        V_3795 = Arr::<f64>::of(vec![]);
        o_3792 = (if (K_3789 == 2) { Arr::<f64>::of(vec![(id_3785 % 2.0), (1.0 - (id_3785 % 2.0))]) } else { self.f_deal_597(b_3790, K_3789, id_3785) });;
        if ((K_3789 > 2) && (b_3790 > 0)) {
            p_3793 = (self.f_deal_597((b_3790 - 1), K_3789, id_3785)).get((K_3789 - 1));;
            if same(o_3792.get(0), p_3793) {
                o_3792.set(0, o_3792.get(1));;
                o_3792.set(1, p_3793);;
            }
        }
        v_3794 = self.st.char_at(L_3788, o_3792.getf((n_3786 - ((b_3790 * K_3789) as f64))));;
        i_3791 = 0;;
        'l1: while (i_3791 < 11) {
            if (self.st.char_at(self.g_DATA_3703.at(i_3791).n_.get(), 0.0) == v_3794) {
                let _ = V_3795.push((i_3791 as f64));
            }
            i_3791 = i_3791 + 1;
        }
        return V_3795.clone().getf((((b_3790 + i64f(m::floor((self.f_hs_588(id_3785, self.st.code_at(v_3794, 0.0)) * (V_3795.len() as f64))))) as f64) % (V_3795.len() as f64)));
    }

    fn f_nz_591(&self, x_3745: f64, y_3746: f64) -> f64 {
        let l_g_NZ_3709 = self.g_NZ_3709.sl();
        let mut i_3747: i64 = 0;
        let mut j_3748: i64 = 0;
        let mut f_3749: f64 = f64::NAN;
        let mut g_3750: f64 = f64::NAN;
        let mut a_3751: i64 = 0;
        let mut b_3752: i64 = 0;
        let mut j_2_7977: i64 = 0;
        let mut f_2_7978: f64 = f64::NAN;
        let mut g_2_7979: f64 = f64::NAN;
        i_3747 = i64f(m::floor(x_3745));
        j_3748 = i64f(m::floor(y_3746));
        f_3749 = (x_3745 - (i_3747 as f64));
        g_3750 = (y_3746 - (j_3748 as f64));
        f_2_7978 = ((f_3749 * f_3749) * (3.0 - (2.0 * f_3749)));;
        g_2_7979 = ((g_3750 * g_3750) * (3.0 - (2.0 * g_3750)));;
        a_3751 = i32i(i32i((i32i(j_3748) & i32i(63))) << (6 & 31));;
        b_3752 = i32i(i32i((i32i((j_3748 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7977 = (i32i((i_3747 + 1)) & i32i(63));;
        i_3747 = (i32i(i_3747) & i32i(63));;
        return ((((l_g_NZ_3709.get((a_3751 + i_3747)) * (1.0 - f_2_7978)) + (l_g_NZ_3709.get((a_3751 + j_2_7977)) * f_2_7978)) * (1.0 - g_2_7979)) + (((l_g_NZ_3709.get((b_3752 + i_3747)) * (1.0 - f_2_7978)) + (l_g_NZ_3709.get((b_3752 + j_2_7977)) * f_2_7978)) * g_2_7979));
    }

    fn f_fit_598(&self, f_3802: &R<S20>) {
        let mut k_3803: R<S4> = <R<S4>>::u();
        let mut M_3804: R<S3> = <R<S3>>::u();
        let mut v1_3805: f64 = f64::NAN;
        let mut v2_3806: f64 = f64::NAN;
        let mut v3_3807: f64 = f64::NAN;
        let mut u_3808: f64 = f64::NAN;
        let mut sx_3809: f64 = f64::NAN;
        let mut sy_3810: f64 = f64::NAN;
        let mut w_3811: i64 = 0;
        let mut h_3812: i64 = 0;
        let mut s_3813: i64 = 0;
        let mut fl_3814: bool = false;
        let mut x_3815: i64 = 0;
        let mut y_3816: i64 = 0;
        let mut i_3817: i64 = 0;
        let mut j_3818: i64 = 0;
        let mut a_3819: f64 = f64::NAN;
        let mut b_3820: f64 = f64::NAN;
        let mut c_3821: f64 = f64::NAN;
        let mut d_3822: f64 = f64::NAN;
        let mut e_3823: f64 = f64::NAN;
        let mut g_3824: i64 = 0;
        let mut p_3825: f64 = f64::NAN;
        let mut q_3826: f64 = f64::NAN;
        let mut A_3827: Ta<f32> = <Ta<f32>>::u();
        let mut H_3828: Ta<f32> = <Ta<f32>>::u();
        let mut U_3829: Ta<f32> = <Ta<f32>>::u();
        let mut m_3830: R<S26> = <R<S26>>::u();
        let mut cw_3831: f64 = f64::NAN;
        let mut lo_3832: f64 = f64::NAN;
        let mut hi_3833: f64 = f64::NAN;
        let mut ma_3834: f64 = f64::NAN;
        let mut mb_3835: f64 = f64::NAN;
        let mut y_2_7996: i64 = 0;
        let mut y_3_7997: i64 = 0;
        let mut y_4_7998: i64 = 0;
        let mut y_5_7999: i64 = 0;
        let mut y_6_8000: i64 = 0;
        let mut x_3_8002: i64 = 0;
        let mut x_4_8003: i64 = 0;
        let mut x_5_8004: i64 = 0;
        let mut d_3_8006: f64 = f64::NAN;
        let mut c_3_8008: i64 = 0;
        let mut c_4_8009: i64 = 0;
        let mut c_5_8010: i64 = 0;
        let mut b_3_8012: f64 = f64::NAN;
        let mut a_3_8014: f64 = f64::NAN;
        let mut a_4_8015: f64 = f64::NAN;
        let mut i_3_8017: i64 = 0;
        let mut i_4_8018: i64 = 0;
        let mut i_5_8019: i64 = 0;
        let mut p_3_8021: i64 = 0;
        let mut p_4_8022: f64 = f64::NAN;
        let mut j_3_8024: i64 = 0;
        let mut j_4_8025: i64 = 0;
        let mut q_3_8027: i64 = 0;
        let mut q_4_8028: f64 = f64::NAN;
        let mut g_3_8030: i64 = 0;
        let mut g_4_8031: f64 = f64::NAN;
        let mut g_5_8032: f64 = f64::NAN;
        let mut g_6_8033: f64 = f64::NAN;
        let mut g_7_8034: f64 = f64::NAN;
        let mut g_8_8035: f64 = f64::NAN;
        let mut e_3_8037: f64 = f64::NAN;
        let mut e_4_8038: R<S27> = <R<S27>>::u();
        let mut hi_3_8041: f64 = f64::NAN;
        let mut lo_3_8043: f64 = f64::NAN;
        k_3803 = self.g_DATA_3703.getf(f_3802.kind_.get());
        M_3804 = self.f_open_592(f_3802.kind_.get());
        v1_3805 = self.f_hs_588((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 1.0);
        v2_3806 = self.f_hs_588((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 2.0);
        v3_3807 = self.f_hs_588((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 4.0);
        sx_3809 = ((if tr(k_3803.c_.get()) { f_3802.sx_.get() } else { f_3802.sa_.get() }) * (1.0 + (0.07 * v1_3805)));
        sy_3810 = (f_3802.sy_.get() * (0.95 + (0.07 * v2_3806)));
        w_3811 = i64f(m::ceil((148.0 * sx_3809)));
        h_3812 = i64f(m::ceil((40.0 * sy_3810)));
        s_3813 = (w_3811 + 2);
        fl_3814 = (f_3802.light_.get() > 0.0);
        A_3827 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        H_3828 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        U_3829 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        cw_3831 = (f_3802.x1_.get() - f_3802.x0_.get());
        y_3816 = 0;;
        'l1: while (y_3816 < h_3812) {
            x_3815 = 0;;
            'l2: while (x_3815 < w_3811) {
                a_3819 = { let a_ = { let a_ = { let a_ = 0.0; d_3822 = a_; a_ }; c_3821 = a_; a_ }; b_3820 = a_; a_ };;
                i_3817 = i64f(m::floor(((y_3816 as f64) / sy_3810)));;
                'l3: loop {
                    p_3825 = (m::min(((i_3817 + 1) as f64), (((y_3816 + 1) as f64) / sy_3810)) - m::max((i_3817 as f64), ((y_3816 as f64) / sy_3810)));;
                    if ((i_3817 < 40) && (p_3825 > 0.0)) {
                        j_3818 = i64f(m::floor(((x_3815 as f64) / sx_3809)));;
                        'l4: loop {
                            q_3826 = (m::min(((j_3818 + 1) as f64), (((x_3815 + 1) as f64) / sx_3809)) - m::max((j_3818 as f64), ((x_3815 as f64) / sx_3809)));;
                            if ((j_3818 < 148) && (q_3826 > 0.0)) {
                                g_3824 = ((i_3817 * 148) + (if fl_3814 { ((148 - 1) - j_3818) } else { j_3818 }));;
                                e_3823 = (((p_3825 * q_3826) * (M_3804.A_.r().geti(g_3824) as f64)) / 3.0);;
                                a_3819 = (a_3819 + e_3823);;
                                b_3820 = (b_3820 + (e_3823 * (M_3804.H_.r().geti(g_3824) as f64)));;
                                c_3821 = (c_3821 + (e_3823 * (M_3804.U_.r().geti(g_3824) as f64)));;
                                d_3822 = (d_3822 + (p_3825 * q_3826));;
                            }
                            j_3818 = j_3818 + 1;
                            if !(((j_3818 as f64) < (((x_3815 + 1) as f64) / sx_3809))) { break; }
                        }
                    }
                    i_3817 = i_3817 + 1;
                    if !(((i_3817 as f64) < (((y_3816 + 1) as f64) / sy_3810))) { break; }
                }
                g_3_8030 = ((((y_3816 + 1) * s_3813) + x_3815) + 1);;
                if (a_3819 > 0.0) {
                    A_3827.set(g_3_8030, (a_3819 / d_3822));;
                    H_3828.set(g_3_8030, ((b_3820 / a_3819) / 15.0));;
                    U_3829.set(g_3_8030, ((c_3821 / a_3819) / 15.0));;
                }
                x_3815 = x_3815 + 1;
            }
            y_3816 = y_3816 + 1;
        }
        e_3_8037 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3809))));;
        if (e_3_8037 > 1.01) {
            i_3_8017 = 0;;
            'l5: while (i_3_8017 < A_3827.len()) {
                { let t0 = i_3_8017; let t1 = self.f_cl_590((0.45 + ((H_3828.get(i_3_8017) - 0.45) * e_3_8037)), 0.0, 1.0); H_3828.set(t0, t1); };
                { let t2 = i_3_8017; let t3 = self.f_cl_590((0.4 + ((U_3829.get(i_3_8017) - 0.4) * e_3_8037)), 0.0, 1.0); U_3829.set(t2, t3); };
                i_3_8017 = i_3_8017 + 1;
            }
        }
        m_3830 = {  let t4 = R::new(S26 { w_: Cell::new((w_3811 as f64)), h_: Cell::new((h_3812 as f64)), sx_: Cell::new(sx_3809), sy_: Cell::new(sy_3810), A_: JC::new(A_3827.clone()), H_: JC::new(H_3828.clone()), U_: JC::new(U_3829.clone()), a_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), t_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), by_: JC::new(Ta::<i16>::new((w_3811 as f64))), ty_: JC::new(Ta::<i16>::new((w_3811 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3811 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3812 as f64))), rn_: JC::new(k_3803.r_.get()), fl_: Cell::new(fl_3814), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S27>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3802.m_.set(t4.clone()); t4 };;
        x_3_8002 = 0;;
        'l6: while (x_3_8002 < w_3811) {
            { let t8 = m_3830.by_.get(); let t9 = x_3_8002; let t10 = { let t5 = m_3830.ty_.get(); let t6 = x_3_8002; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7996 = 0;;
            'l7: while (y_2_7996 < h_3812) {
                if (A_3827.get(((((y_2_7996 + 1) * s_3813) + x_3_8002) + 1)) > 0.6) {
                    if (m_3830.ty_.r().geti(x_3_8002) < 0) {
                        m_3830.ty_.r().seti(x_3_8002, y_2_7996);;
                    }
                    m_3830.by_.r().seti(x_3_8002, y_2_7996);;
                }
                y_2_7996 = y_2_7996 + 1;
            }
            x_3_8002 = x_3_8002 + 1;
        }
        ma_3834 = 0.0;
        mb_3835 = 0.0;
        m_3830.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3830.en_.set(Arr::<R<S27>>::of(vec![]));;
        i_4_8018 = 0;;
        'l8: while (i_4_8018 < 2) {
            c_3_8008 = 0;; y_3_7997 = 1;;
            'l9: while (y_3_7997 <= h_3812) {
                if (A_3827.get(((y_3_7997 * s_3813) + (if (i_4_8018 != 0) { (w_3811 - 1) } else { 2 }))) > 0.5) {
                    c_3_8008 = c_3_8008 + 1;
                }
                y_3_7997 = y_3_7997 + 1;
            }
            q_3_8027 = i64f({ let t11 = m_3830.L_.get(); let t12 = i_4_8018; let t13 = ((if (tr(k_3803.c_.get()) && ((c_3_8008 as f64) > (3.0 * sy_3810))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3809 * 1.1))) * self.f_cl_590((((c_3_8008 as f64) / 17.0) / sy_3810), 0.4, 1.0)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8038 = R::new(S27 { p_: JC::new(Ta::<i32>::new(((q_3_8027 * h_3812) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8027 * h_3812) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8027 * h_3812) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8027 as f64))) });;
            let _ = m_3830.en_.r().push(e_4_8038.clone());
            d_3_8006 = (((f_3802.storm_.get() * 5.0) + (f_3802.id_.get() % 97.0)) + ((i_4_8018 * 40) as f64));;
            x_4_8003 = 0;;
            'l10: while (x_4_8003 < q_3_8027) {
                u_3808 = (((x_4_8003 as f64) + 0.5) / (q_3_8027 as f64));;
                j_3_8024 = (w_3811 - 1).min((3 + i64f(m::round(((x_4_8003 as f64) * 1.35)))));;
                if (i_4_8018 != 0) {
                    j_3_8024 = ((w_3811 - 1) - j_3_8024);;
                }
                g_4_8031 = m::max(0.0, (1.0 - (1.12 * u_3808)));;
                a_3_8014 = self.f_cl_590((m::pow(g_4_8031, 0.95) * (1.0 + ((0.55 * u_3808) * ((self.f_nz_591(((((x_4_8003 as f64) * 0.17) / sx_3809) + d_3_8006), 3.0) * 2.0) + self.f_nz_591(((((x_4_8003 as f64) * 0.45) / sx_3809) + d_3_8006), 9.0))))), 0.05, 1.0);;
                a_4_8015 = (1.0 - ((1.0 - a_3_8014) * m::min(1.0, ((x_4_8003 as f64) / 3.0))));;
                b_3_8012 = (((25.5 - (4.0 * u_3808)) + (3.0 * self.f_nz_591(((((x_4_8003 as f64) * 0.09) / sx_3809) + d_3_8006), 20.0))) * sy_3810);;
                lo_3832 = { let a_ = -1.0; hi_3833 = a_; a_ };;
                y_4_7998 = (h_3812 - 1);;
                'l11: while (y_4_7998 >= 0) {
                    if (A_3827.get(((((y_4_7998 + 1) * s_3813) + j_3_8024) + 1)) > 0.5) {
                        if (hi_3833 < 0.0) {
                            hi_3833 = (y_4_7998 as f64);;
                        }
                        lo_3832 = (y_4_7998 as f64);;
                    } else {
                        if ((hi_3833 >= 0.0) && ((lo_3832 - (y_4_7998 as f64)) > (1.5 * sy_3810))) {
                            break 'l11;
                        }
                    }
                    y_4_7998 = y_4_7998 - 1;
                }
                if ((x_4_8003 != 0) && (hi_3833 >= 0.0)) {
                    lo_3832 = (ma_3834 + ((lo_3832 - ma_3834) * 0.25));;
                    hi_3833 = (mb_3835 + ((hi_3833 - mb_3835) * 0.25));;
                } else {
                    if (x_4_8003 != 0) {
                        lo_3832 = ma_3834;;
                        hi_3833 = mb_3835;;
                    }
                }
                ma_3834 = lo_3832;;
                mb_3835 = hi_3833;;
                e_4_8038.m_.r().set(x_4_8003, (0.85 * m::min(1.0, (((x_4_8003 + 1) as f64) / 4.0))));;
                y_5_7999 = 0;;
                'l12: while (y_5_7999 < h_3812) {
                    'c12: {
                        g_5_8032 = (b_3_8012 + ((((y_5_7999 as f64) + 0.5) - b_3_8012) / (if ((y_5_7999 as f64) < b_3_8012) { a_4_8015 } else { (0.2 + (0.8 * a_4_8015)) })));;
                        p_3_8021 = i64f(m::floor(g_5_8032));;
                        if (((p_3_8021 < 0) && (k_3803.c_.get() == 2.0)) && (p_3_8021 > (-5))) {
                            p_3_8021 = 0;;
                        }
                        c_4_8009 = ((y_5_7999 * q_3_8027) + x_4_8003);;
                        if ((p_3_8021 < 0) || (p_3_8021 >= h_3812)) {
                            e_4_8038.k_.r().seti(c_4_8009, 0);;
                            break 'c12;
                        }
                        e_4_8038.p_.r().seti(c_4_8009, ((p_3_8021 * w_3811) + j_3_8024));;
                        g_6_8033 = ((0.5 + (self.f_nz_591((((((x_4_8003 as f64) * 0.1) / sx_3809) + ((y_5_7999 as f64) * 0.05)) + d_3_8006), ((((y_5_7999 as f64) * 0.62) / sy_3810) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8003 as f64) * 0.31) / sx_3809) + d_3_8006), ((((y_5_7999 as f64) * 0.9) / sy_3810) + 31.0)) * 0.45));;
                        { let t14 = e_4_8038.k_.get(); let t15 = c_4_8009; let t16 = self.f_cl_590((((g_6_8033 + 0.62) - ((1.25 * u_3808) * m::sqrt(u_3808))) * 3.2), 0.0, 1.0); t14.set(t15, t16); };
                        if ((p_3_8021 as f64) < (lo_3832 - 1.0)) {
                            { let t17 = e_4_8038.k_.get(); let t18 = c_4_8009; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590((1.0 - ((x_4_8003 as f64) / 12.0)), 0.0, 1.0)); t17.set(t18, t20);  };
                        }
                        g_7_8034 = self.f_cl_590((((p_3_8021 as f64) - lo_3832) / m::max(1.0, (hi_3833 - lo_3832))), 0.0, 1.0);;
                        { let t21 = e_4_8038.v_.get(); let t22 = c_4_8009; let t23 = (7.4 * self.f_cl_590((((0.86 - (0.72 * g_7_8034)) + (0.4 * self.f_nz_591(((((x_4_8003 as f64) * 0.13) / sx_3809) + d_3_8006), ((((y_5_7999 as f64) * 0.3) / sy_3810) + 50.0)))) + ((if ((((if (i_4_8018 != 0) { 1 } else { (-1) }) as f64) * f_3802.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3808 * 2.0)))), 0.03, 1.0)); t21.set(t22, t23); };
                    }
                    y_5_7999 = y_5_7999 + 1;
                }
                x_4_8003 = x_4_8003 + 1;
            }
            i_4_8018 = i_4_8018 + 1;
        }
        m_3830.F_.set(Ta::<f32>::new(((w_3811 * h_3812) as f64)));;
        i_5_8019 = 0;;
        'l13: while (i_5_8019 < 2) {
            if !tr(m_3830.L_.r().get(i_5_8019)) {
                y_6_8000 = 0;;
                'l14: while (y_6_8000 < h_3812) {
                    'c14: {
                        x_5_8004 = 0;;
                        'l15: while ((x_5_8004 < w_3811) && (A_3827.get((((y_6_8000 + 1) * s_3813) + (if (i_5_8019 != 0) { (w_3811 - x_5_8004) } else { (x_5_8004 + 1) }))) < 0.3)) {
                            m_3830.F_.r().seti(((y_6_8000 * w_3811) + (if (i_5_8019 != 0) { ((w_3811 - 1) - x_5_8004) } else { x_5_8004 })), 1);;
                            x_5_8004 = x_5_8004 + 1;
                        }
                        if (x_5_8004 >= w_3811) {
                            break 'c14;
                        }
                        j_4_8025 = 0;;
                        'l16: while ((j_4_8025 < 26) && ((x_5_8004 + j_4_8025) < w_3811)) {
                            c_5_8010 = (if (i_5_8019 != 0) { (((w_3811 - 1) - x_5_8004) - j_4_8025) } else { (x_5_8004 + j_4_8025) });;
                            g_8_8035 = ((0.45 + (self.f_nz_591(((((c_5_8010 as f64) * 0.09) / sx_3809) + ((i_5_8019 * 40) as f64)), ((((y_6_8000 as f64) * 0.34) / sy_3810) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8010 as f64) * 0.3) / sx_3809), ((((y_6_8000 as f64) * 0.8) / sy_3810) + 90.0)) * 0.35));;
                            { let t24 = m_3830.F_.get(); let t25 = ((y_6_8000 * w_3811) + c_5_8010); let t26 = m::max(m_3830.F_.r().get(((y_6_8000 * w_3811) + c_5_8010)), (1.0 - self.f_cl_590((((j_4_8025 as f64) - (sx_3809 * ((6.5 * self.f_cl_590(g_8_8035, 0.0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8000 as f64) / sy_3810) - 25.5) - (2.0 * self.f_nz_591((((c_5_8010 as f64) * 0.1) / sx_3809), 7.0)))))) * self.f_cl_590(((((y_6_8000 as f64) / sy_3810) - 20.0) / 3.0), 0.0, 1.0))))) / 3.0), 0.0, 1.0))); t24.set(t25, t26); };
                            j_4_8025 = j_4_8025 + 1;
                        }
                    }
                    y_6_8000 = y_6_8000 + 1;
                }
            }
            i_5_8019 = i_5_8019 + 1;
        }
        m_3830.c_.set(k_3803.c_.get());;
        p_4_8022 = ((if fl_3814 { (148.0 - (k_3803.f_.get() + 10.0)) } else { (k_3803.f_.get() + 10.0) }) * sx_3809);;
        q_4_8028 = (f_3802.free_.get()[1] - f_3802.free_.get()[0]);;
        f_3802.rest_.set(((((f_3802.free_.get()[0] + f_3802.free_.get()[1]) / 2.0) - p_4_8022) + (((v3_3807 - 0.5) * q_4_8028) * 0.4)));;
        lo_3_8043 = ((f_3802.x1_.get() - (w_3811 as f64)) + 4.0);;
        hi_3_8041 = (f_3802.x0_.get() - 4.0);;
        if !tr(k_3803.c_.get()) {
            lo_3_8043 = { let a_ = f_3802.rest_.get(); hi_3_8041 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590(f_3802.rest_.get(), lo_3_8043, hi_3_8041))) as f64); f_3802.rest_.set(t27); };
        m_3830.Y_.set((i64f(m::round(((f_3802.base_.get() - (30.0 * sy_3810)) + ((v2_3806 - 0.5) * 1.6)))) as f64));;
        f_3802.row_.set(0.0);;
        f_3802.fresh_.set(1.0);;
    }

    fn f_step_599(&self, f_3836: &R<S20>, w_3837: f64, t_3838: f64) -> R<S20> {
        let mut dt_3839: f64 = f64::NAN;
        let mut u_3840: f64 = f64::NAN;
        let mut i_3841: f64 = f64::NAN;
        let mut p_3842: f64 = f64::NAN;
        let mut a_3843: f64 = f64::NAN;
        let mut m_3844: R<S26> = <R<S26>>::u();
        let mut k_3845: f64 = f64::NAN;
        let mut x_3846: f64 = f64::NAN;
        let mut n_3847: f64 = f64::NAN;
        let mut w_2_8044: f64 = f64::NAN;
        let mut p_2_8045: i64 = 0;
        let mut p_3_8046: f64 = f64::NAN;
        let mut p_4_8047: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8048: i64 = 0;
        let mut a_3_8049: f64 = f64::NAN;
        let mut u_2_8050: f64 = f64::NAN;
        let mut u_3_8051: f64 = f64::NAN;
        let mut u_4_8052: f64 = f64::NAN;
        let mut i_3_8054: i64 = 0;
        let mut k_3_8056: f64 = f64::NAN;
        let mut k_4_8057: f64 = f64::NAN;
        dt_3839 = (t_3838 - f_3836.t_.get());
        f_3836.t_.set(t_3838);;
        if !((dt_3839 > 0.0) && (dt_3839 < 0.3)) {
            dt_3839 = (if (dt_3839 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8044 = self.f_cl_590(w_3837, 0.0, 1.0);;
        if !tr(f_3836.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3836.w_.set(t2); t2 }; f_3836.bolt_.set(t1); t1 }; f_3836.flash_.set(t0); };
            if (w_2_8044 < 0.004) {
                f_3836.born_.set(1.0);;
                return f_3836.clone();
            }
            f_3836.on_.set(1.0);;
            {  let t3 = f_3836.storm_.get(); let n_ = t3 + 1.0; f_3836.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3836.id_.get(), f_3836.storm_.get(), f_3836.only_.get()); f_3836.kind_.set(t4); };
            f_3836.side_.set(1.0);;
            f_3836.clk_.set(1e-9);;
            f_3836.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588(f_3836.id_.get(), f_3836.storm_.get()) * 1.6)); f_3836.tb_.set(t5); };
            f_3836.ub_.set(9.01);;
            f_3836.bid_.set(-1.0);;
            f_3836.u_.set((if tr(f_3836.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8044) + 1e-9) }));;
            self.f_fit_598(&f_3836);
        }
        m_3844 = f_3836.m_.get();;
        f_3836.born_.set(1.0);;
        p_3842 = (1.0 - w_2_8044);;
        a_3843 = (dt_3839 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3842 - f_3836.u_.get()))))), ((0.03 + (0.7 * (if (f_3836.side_.get() > 0.0) { (1.03 - f_3836.u_.get()) } else { (f_3836.u_.get() + 0.02) }))) + (if (f_3836.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3836.u_.set((if (p_3842 > f_3836.u_.get()) { m::min(p_3842, (f_3836.u_.get() + a_3843)) } else { m::max(p_3842, (f_3836.u_.get() - a_3843)) }));;
        f_3836.w_.set(w_2_8044);;
        u_3840 = self.f_cl_590(((f_3836.u_.get() * 1.012) - 0.012), 0.0, 1.0);;
        if ((u_3840 >= 0.999) && (w_2_8044 < 0.004)) {
            f_3836.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3836.bolt_.set(t7); t7 }; f_3836.flash_.set(t6); };
            return f_3836.clone();
        }
        f_3836.sl_.set(u_3840);;
        if (u_3840 == 0.0) {
            f_3836.side_.set(-1.0);;
        }
        n_3847 = (f_3836.from_.get() * f_3836.side_.get());;
        f_3836.X_.set(((f_3836.rest_.get() + (if (n_3847 < 0.0) { ((-u_3840) * ((((f_3836.rest_.get() + m_3844.w_.get()) + m_3844.L_.r().get(1)) - f_3836.x0_.get()) + 1.0)) } else { (u_3840 * (((f_3836.x1_.get() - f_3836.rest_.get()) + m_3844.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3840) * 1.8) * m::sin(((t_3838 * 0.045) + f_3836.id_.get())))));;
        if ((w_2_8044 > 0.8) && (u_3840 < 0.2)) {
            {  let t8 = f_3836.clk_.get(); let t9 = (t8 + dt_3839); f_3836.clk_.set(t9);  };
        }
        {  let t10 = f_3836.ub_.get(); let t11 = (t10 + dt_3839); f_3836.ub_.set(t11);  };
        if (((f_3836.clk_.get() >= f_3836.tb_.get()) && (w_2_8044 > 0.8)) && (u_3840 < 0.2)) {
            i_3841 = ((f_3836.nb_.get() + (i64f(m::floor((self.f_hs_588((f_3836.id_.get() + 5.0), f_3836.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3836.tb_.get(); let t13 = (t12 + self.g_GAP_3713.getf(i_3841)); f_3836.tb_.set(t13);  };
            f_3836.bs_.set(i_3841);;
            f_3836.ub_.set(0.0);;
            k_3845 = f_3836.last_.get();;
            a_2_8048 = 0;;
            'l1: while (a_2_8048 < 6) {
                x_3846 = (0.08 + (0.84 * self.f_hs_588(((f_3836.id_.get() + (f_3836.storm_.get() * 7.0)) + ((a_2_8048 * 3) as f64)), f_3836.nb_.get())));;
                if (m::abs((x_3846 - k_3845)) > 0.2) {
                    p_2_8045 = i64f(m::round(((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))) - f_3836.X_.get())));;
                    if (((p_2_8045 > 0) && ((p_2_8045 as f64) < m_3844.w_.get())) && (((m_3844.by_.r().geti(p_2_8045) - m_3844.ty_.r().geti(p_2_8045)) as f64) > (5.0 * m_3844.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8048 = a_2_8048 + 1;
            }
            f_3836.last_.set(x_3846);;
            f_3836.px_.set((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))));;
            p_3_8046 = self.f_cl_590((i64f(m::round((f_3836.px_.get() - f_3836.X_.get()))) as f64), 0.0, (m_3844.w_.get() - 1.0));;
            {  let t14 = (if (m_3844.by_.r().getif(p_3_8046) < 0) { (f_3836.base_.get() - (8.0 * m_3844.sy_.get())) } else { ((m_3844.Y_.get() + (m_3844.ty_.r().getif(p_3_8046) as f64)) + (((m_3844.by_.r().getif(p_3_8046) - m_3844.ty_.r().getif(p_3_8046)) as f64) * (0.25 + (0.35 * self.f_hs_588(f_3836.nb_.get(), f_3836.id_.get()))))) }); f_3836.py_.set(t14); };
            {  let t15 = f_3836.nb_.get(); let n_ = t15 + 1.0; f_3836.nb_.set(n_);  };
        }
        a_3_8049 = 0.0;;
        f_3836.bolt_.set(1e-9);;
        if (f_3836.ub_.get() < 2.4) {
            p_4_8047 = self.g_PUL_3715.getf(((((f_3836.nb_.get() * 2.0) + f_3836.id_.get()) + f_3836.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                p_4_8047 = self.g_PUL_3715.get(((i32f(f_3836.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8054 = 0;;
            'l2: while (i_3_8054 < p_4_8047.len()) {
                'c2: {
                    u_2_8050 = (f_3836.ub_.get() - p_4_8047.at(i_3_8054)[0]);;
                    if (u_2_8050 < 0.0) {
                        break 'c2;
                    }
                    u_3_8051 = ((if (u_2_8050 < 0.07) { (u_2_8050 / 0.07) } else { m::exp(((-(u_2_8050 - 0.07)) * 4.2)) }) * p_4_8047.at(i_3_8054)[1]);;
                    if (u_3_8051 >= a_3_8049) {
                        a_3_8049 = u_3_8051;;
                        {  let t16 = ((if (((i_3_8054 != 0) && same(f_3836.bid_.get(), f_3836.nb_.get())) && tr(f_3836.pn_.get())) { f_3836.bx_.get() } else { f_3836.px_.get() }) + (((self.f_hs_588(f_3836.nb_.get(), (i_3_8054 as f64)) - 0.5) * 17.0) * m_3844.sx_.get())); f_3836.fx_.set(t16); };
                        {  let t17 = (f_3836.py_.get() + (((self.f_hs_588(f_3836.nb_.get(), ((i_3_8054 + 5) as f64)) - 0.5) * 6.0) * m_3844.sy_.get())); f_3836.fy_.set(t17); };
                    }
                }
                i_3_8054 = i_3_8054 + 1;
            }
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                u_4_8052 = ((f_3836.ub_.get() - p_4_8047.at(1)[0]) - 0.03);;
                k_3_8056 = (0.11 + (0.09 * self.f_hs_588(f_3836.nb_.get(), 9.0)));;
                if (u_4_8052 >= 0.0) {
                    f_3836.bolt_.set((if (u_4_8052 < k_3_8056) { 1.0 } else { m::exp(((-(u_4_8052 - k_3_8056)) * 6.0)) }));;
                }
                if (f_3836.bolt_.get() < 0.03) {
                    f_3836.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8057 = (self.f_cl_590(((w_2_8044 - 0.7) * 5.0), 0.0, 1.0) * f_3836.gain_.get());;
        f_3836.flash_.set((if (a_3_8049 < 0.02) { 1e-9 } else { (a_3_8049 * k_4_8057) }));;
        {  let t18 = f_3836.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8057)); f_3836.bolt_.set(t19);  };
        return f_3836.clone();
    }

    fn f_lum_601(&self, c_3881: &Arr<f64>) -> f64 {
        return ((((c_3881.get(0) * 0.3) + (c_3881.get(1) * 0.59)) + (c_3881.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3882: &R<S20>, hw_3883: [f64; 3], sky_3884: &Arr<Arr<f64>>, tones_3885: &Arr<Arr<f64>>) {
        let mut c_3886: Ta<f64> = <Ta<f64>>::u();
        let mut i_3887: i64 = 0;
        let mut n_3888: i64 = 0;
        let mut u_3889: f64 = f64::NAN;
        let mut k_3890: i64 = 0;
        let mut a_3891: Arr<f64> = <Arr<f64>>::u();
        let mut b_3892: Arr<f64> = <Arr<f64>>::u();
        let mut s_3893: f64 = f64::NAN;
        let mut g_3894: f64 = f64::NAN;
        let mut u_2_8074: f64 = f64::NAN;
        let mut u_4_8076: f64 = f64::NAN;
        let mut n_2_8078: i64 = 0;
        let mut n_3_8079: i64 = 0;
        c_3886 = f_3882.c_.get();
        i_3887 = 0;;
        'l1: while (i_3887 < 8) {
            if tones_3885.clone().some() {
                u_3889 = (((i_3887 as f64) / 7.0) * ((tones_3885.len() - 1) as f64));;
                k_3890 = (tones_3885.len() - 2).min(i64f(m::floor(u_3889)));;
                u_3889 = (u_3889 - (k_3890 as f64));;
                n_3888 = 0;;
                'l2: while (n_3888 < 3) {
                    c_3886.set(((i_3887 * 3) + n_3888), (tones_3885.at(k_3890).get(n_3888) + ((tones_3885.at((k_3890 + 1)).get(n_3888) - tones_3885.at(k_3890).get(n_3888)) * u_3889)));;
                    n_3888 = n_3888 + 1;
                }
            } else {
                n_2_8078 = 0;;
                'l3: while (n_2_8078 < 3) {
                    c_3886.set(((i_3887 * 3) + n_2_8078), (((vg(&self.g_RAMP_3712.at(0).at(i_3887), n_2_8078) * hw_3883[0]) + (vg(&self.g_RAMP_3712.at(1).at(i_3887), n_2_8078) * hw_3883[1])) + (vg(&self.g_RAMP_3712.at(2).at(i_3887), n_2_8078) * hw_3883[2])));;
                    n_2_8078 = n_2_8078 + 1;
                }
                if sky_3884.clone().some() {
                    a_3891 = sky_3884.get(0);;
                    b_3892 = sky_3884.get((sky_3884.len() - 1));;
                    f_3882.q_.r().set(0, c_3886.get((i_3887 * 3)));;
                    f_3882.q_.r().set(1, c_3886.get(((i_3887 * 3) + 1)));;
                    f_3882.q_.r().set(2, c_3886.get(((i_3887 * 3) + 2)));;
                    u_2_8074 = ((i_3887 as f64) / 7.0);;
                    g_3894 = (self.f_lum_601(&f_3882.q_.get()) / ((self.f_lum_601(&a_3891) * (1.0 - u_2_8074)) + (self.f_lum_601(&b_3892) * u_2_8074)));;
                    n_3_8079 = 0;;
                    'l4: while (n_3_8079 < 3) {
                        s_3893 = m::min(255.0, (((a_3891.get(n_3_8079) * (1.0 - u_2_8074)) + (b_3892.get(n_3_8079) * u_2_8074)) * g_3894));;
                        { let t0 = ((i_3887 * 3) + n_3_8079); let t1 = c_3886.get(t0); let t2 = (t1 + ((s_3893 - c_3886.get(((i_3887 * 3) + n_3_8079))) * f_3882.tint_.get())); c_3886.set(t0, t2);  };
                        n_3_8079 = n_3_8079 + 1;
                    }
                }
            }
            i_3887 = i_3887 + 1;
        }
        'l5: while (i_3887 < 11) {
            u_4_8076 = vg(&([0.5, 0.85, 1.0]), (i_3887 - 8));;
            c_3886.set((i_3887 * 3), (c_3886.get(21) + ((255.0 - c_3886.get(21)) * u_4_8076)));;
            c_3886.set(((i_3887 * 3) + 1), (c_3886.get(22) + ((251.0 - c_3886.get(22)) * u_4_8076)));;
            c_3886.set(((i_3887 * 3) + 2), (c_3886.get(23) + (((240.0 + (14.0 * hw_3883[2])) - c_3886.get(23)) * u_4_8076)));;
            i_3887 = i_3887 + 1;
        }
    }

    fn f_boil_600(&self, f_3848: &R<S20>, hw_3849: [f64; 3]) {
        let mut m_3850: R<S26> = <R<S26>>::u();
        let mut w_3851: f64 = f64::NAN;
        let mut h_3852: f64 = f64::NAN;
        let mut s_3853: f64 = f64::NAN;
        let mut A_3854: Ta<f32> = <Ta<f32>>::u();
        let mut H_3855: Ta<f32> = <Ta<f32>>::u();
        let mut U_3856: Ta<f32> = <Ta<f32>>::u();
        let mut r_3857: f64 = f64::NAN;
        let mut x_3858: i64 = 0;
        let mut y_3859: f64 = f64::NAN;
        let mut p_3860: f64 = f64::NAN;
        let mut q_3861: f64 = f64::NAN;
        let mut X_3862: f64 = f64::NAN;
        let mut Y_3863: f64 = f64::NAN;
        let mut i_3864: i64 = 0;
        let mut j_3865: i64 = 0;
        let mut u_3866: f64 = f64::NAN;
        let mut v_3867: f64 = f64::NAN;
        let mut a_3868: f64 = f64::NAN;
        let mut b_3869: f64 = f64::NAN;
        let mut c_3870: f64 = f64::NAN;
        let mut d_3871: f64 = f64::NAN;
        let mut e_3872: f64 = f64::NAN;
        let mut t_3873: f64 = f64::NAN;
        let mut fx_3874: f64 = f64::NAN;
        let mut fy_3875: f64 = f64::NAN;
        let mut ax_3876: f64 = f64::NAN;
        let mut ay_3877: f64 = f64::NAN;
        let mut hu_3878: f64 = f64::NAN;
        let mut hd_3879: f64 = f64::NAN;
        let mut g_3880: f64 = f64::NAN;
        let mut q_2_8061: f64 = f64::NAN;
        m_3850 = f_3848.m_.get();
        w_3851 = m_3850.w_.get();
        h_3852 = m_3850.h_.get();
        s_3853 = (w_3851 + 2.0);
        A_3854 = m_3850.A_.get();
        H_3855 = m_3850.H_.get();
        U_3856 = m_3850.U_.get();
        r_3857 = f_3848.row_.get();
        t_3873 = (f_3848.t_.get() + f_3848.id_.get());
        fx_3874 = (0.17 / m_3850.sx_.get());
        fy_3875 = (0.17 / m_3850.sy_.get());
        ax_3876 = (2.5 * m_3850.sx_.get());
        ay_3877 = (2.1 * m_3850.sy_.get());
        hu_3878 = hw_3849[1];
        hd_3879 = (hw_3849[0] + hw_3849[2]);
        y_3859 = (if tr(f_3848.fresh_.get()) { 0.0 } else { r_3857 });;
        'l1: while (y_3859 < h_3852) {
            g_3880 = (1.0 - ((0.6 * y_3859) / h_3852));;
            x_3858 = 0;;
            'l2: while ((x_3858 as f64) < w_3851) {
                'c2: {
                    p_3860 = ((y_3859 * w_3851) + (x_3858 as f64));;
                    q_3861 = ((((y_3859 + 1.0) * s_3853) + (x_3858 as f64)) + 1.0);;
                    if (((((A_3854.getf(q_3861) + A_3854.getf((q_3861 - 1.0))) + A_3854.getf((q_3861 + 1.0))) + A_3854.getf((q_3861 - s_3853))) + A_3854.getf((q_3861 + s_3853))) == 0.0) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    X_3862 = (((x_3858 + 1) as f64) + ((self.f_nz_591(((x_3858 as f64) * fx_3874), ((y_3859 * fy_3875) + (t_3873 * 0.1))) * ax_3876) * g_3880));;
                    Y_3863 = ((y_3859 + 1.0) + ((self.f_nz_591((((x_3858 as f64) * fx_3874) + 31.0), (((y_3859 * fy_3875) + (t_3873 * 0.13)) + 9.0)) * ay_3877) * g_3880));;
                    if (X_3862 < 1.0) {
                        X_3862 = 1.0;;
                    } else {
                        if (X_3862 > w_3851) {
                            X_3862 = w_3851;;
                        }
                    }
                    if (Y_3863 < 1.0) {
                        Y_3863 = 1.0;;
                    } else {
                        if (Y_3863 > h_3852) {
                            Y_3863 = h_3852;;
                        }
                    }
                    i_3864 = (i32f(X_3862) | i32i(0));;
                    j_3865 = (i32f(Y_3863) | i32i(0));;
                    u_3866 = (X_3862 - (i_3864 as f64));;
                    v_3867 = (Y_3863 - (j_3865 as f64));;
                    q_2_8061 = (((j_3865 as f64) * s_3853) + (i_3864 as f64));;
                    a_3868 = ((A_3854.getf(q_2_8061) * (1.0 - u_3866)) * (1.0 - v_3867));;
                    b_3869 = ((A_3854.getf((q_2_8061 + 1.0)) * u_3866) * (1.0 - v_3867));;
                    c_3870 = ((A_3854.getf((q_2_8061 + s_3853)) * (1.0 - u_3866)) * v_3867);;
                    d_3871 = ((A_3854.getf(((q_2_8061 + s_3853) + 1.0)) * u_3866) * v_3867);;
                    e_3872 = (((a_3868 + b_3869) + c_3870) + d_3871);;
                    if (e_3872 < 0.05) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    m_3850.a_.r().setf(p_3860, (if (e_3872 > 0.72) { 1.0 } else { ((e_3872 - 0.05) * 1.49) }));;
                    m_3850.t_.r().setf(p_3860, (((((((H_3855.getf(q_2_8061) * a_3868) + (H_3855.getf((q_2_8061 + 1.0)) * b_3869)) + (H_3855.getf((q_2_8061 + s_3853)) * c_3870)) + (H_3855.getf(((q_2_8061 + s_3853) + 1.0)) * d_3871)) * hd_3879) + (((((U_3856.getf(q_2_8061) * a_3868) + (U_3856.getf((q_2_8061 + 1.0)) * b_3869)) + (U_3856.getf((q_2_8061 + s_3853)) * c_3870)) + (U_3856.getf(((q_2_8061 + s_3853) + 1.0)) * d_3871)) * hu_3878)) / e_3872));;
                }
                x_3858 = x_3858 + 1;
            }
            y_3859 = (y_3859 + ((if tr(f_3848.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3848.row_.set(((r_3857 + 1.0) % 3.0));;
        f_3848.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3895: &R<S20>, x_3896: f64) -> f64 {
        return f_3895.ground_.get();
    }

    fn f_rain_604(&self, f_3897: &R<S20>, buf_3898: &Ta<u8>, bw_3899: f64, bh_3900: f64, X_3901: i64, mask_3902: &Arr<f64>) {
        let mut m_3903: R<S26> = <R<S26>>::u();
        let mut R_3904: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3905: i64 = 0;
        let mut x_3906: i64 = 0;
        let mut y_3907: f64 = f64::NAN;
        let mut r_3908: [f64; 4] = <[f64; 4]>::u();
        let mut a_3909: f64 = f64::NAN;
        let mut e_3910: f64 = f64::NAN;
        let mut j_3911: f64 = f64::NAN;
        let mut d_3912: i64 = 0;
        let mut xs_3913: i64 = 0;
        let mut x0_3914: f64 = f64::NAN;
        let mut x1_3915: f64 = f64::NAN;
        let mut sl_3916: f64 = f64::NAN;
        let mut n_3917: f64 = f64::NAN;
        let mut c_3918: Ta<f64> = <Ta<f64>>::u();
        let mut K_3919: f64 = f64::NAN;
        m_3903 = f_3897.m_.get();
        R_3904 = m_3903.rn_.get();
        c_3918 = f_3897.c_.get();
        K_3919 = (148.0 * m_3903.sx_.get());
        i_3905 = 0;;
        'l1: while (i_3905 < R_3904.len()) {
            r_3908 = R_3904.get(i_3905);;
            x0_3914 = ((if m_3903.fl_.get() { (((148 - 10) as f64) - r_3908[1]) } else { (r_3908[0] + 10.0) }) * m_3903.sx_.get());;
            x1_3915 = ((if m_3903.fl_.get() { (((148 - 10) as f64) - r_3908[0]) } else { (r_3908[1] + 10.0) }) * m_3903.sx_.get());;
            sl_3916 = (((if m_3903.fl_.get() { (-1) } else { 1 }) as f64) * r_3908[3]);;
            x_3906 = i64f(m::ceil(x0_3914));;
            'l2: while (((x_3906 as f64) < x1_3915) && ((x_3906 as f64) < K_3919)) {
                'c2: {
                    if (m_3903.by_.r().geti(x_3906) < 0) {
                        break 'c2;
                    }
                    e_3910 = ((m::min(m::min(1.0, ((((x_3906 as f64) - x0_3914) + 1.0) / (7.0 * m_3903.sx_.get()))), ((x1_3915 - (x_3906 as f64)) / (7.0 * m_3903.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3906 as f64) * 0.23) / m_3903.sx_.get()) + 7.0), ((f_3897.t_.get() * 0.14) + ((i_3905 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3906 as f64) * 0.7), ((f_3897.t_.get() * 0.3) + 20.0))))) * f_3897.rain_.get());;
                    if (e_3910 <= 0.02) {
                        break 'c2;
                    }
                    y_3907 = (m_3903.Y_.get() + (m_3903.by_.r().geti(x_3906) as f64));;
                    n_3917 = m::min((r_3908[2] * m_3903.sy_.get()), ((self.f_gnd_603(&f_3897, ((x_3906 + X_3901) as f64)) - y_3907) + 1.0));;
                    d_3912 = 0;;
                    'l3: while ((d_3912 as f64) < n_3917) {
                        'c3: {
                            xs_3913 = ((X_3901 + x_3906) - i64f(m::round(((((y_3907 + (d_3912 as f64)) - m_3903.Y_.get()) - (26.0 * m_3903.sy_.get())) * sl_3916))));;
                            if (((((((xs_3913 as f64) < f_3897.x0_.get()) || ((xs_3913 as f64) >= f_3897.x1_.get())) || ((y_3907 + (d_3912 as f64)) < f_3897.y0_.get())) || ((y_3907 + (d_3912 as f64)) >= f_3897.y1_.get())) || ((y_3907 + (d_3912 as f64)) >= bh_3900)) || (mask_3902.clone().some() && !tr(mask_3902.getf((((y_3907 + (d_3912 as f64)) * bw_3899) + (xs_3913 as f64)))))) {
                                break 'c3;
                            }
                            a_3909 = (e_3910 * (1.0 - ((d_3912 as f64) / n_3917)));;
                            j_3911 = ((((y_3907 + (d_3912 as f64)) * bw_3899) + (xs_3913 as f64)) * 3.0);;
                            { let t0 = j_3911; let t1 = buf_3898.getif(t0); let t2 = ((t1 as f64) + ((c_3918.get(6) - (buf_3898.getif(j_3911) as f64)) * a_3909)); buf_3898.setf(t0, t2);  };
                            { let t3 = (j_3911 + 1.0); let t4 = buf_3898.getif(t3); let t5 = ((t4 as f64) + ((c_3918.get(7) - (buf_3898.getif((j_3911 + 1.0)) as f64)) * a_3909)); buf_3898.setf(t3, t5);  };
                            { let t6 = (j_3911 + 2.0); let t7 = buf_3898.getif(t6); let t8 = ((t7 as f64) + ((c_3918.get(8) - (buf_3898.getif((j_3911 + 2.0)) as f64)) * a_3909)); buf_3898.setf(t6, t8);  };
                        }
                        d_3912 = d_3912 + 1;
                    }
                }
                x_3906 = x_3906 + 1;
            }
            i_3905 = i_3905 + 1;
        }
    }

    fn f_R_607(&self, sd_3926: f64, r_3937: &Cell<i64>) -> f64 {
        return self.f_hs_588(sd_3926, ((50 + { let o_ = r_3937.get(); r_3937.set(o_ + 1); o_ }) as f64));
    }

    fn f_put_606(&self, x_3951: i64, y_3952: f64, a_3953: f64, f_3920: &R<S20>) {
        if (f_3920.pn_.get() < 200.0) {
            f_3920.pp_.r().setif((f_3920.pn_.get() * 2.0), x_3951);;
            f_3920.pp_.r().setf(((f_3920.pn_.get() * 2.0) + 1.0), y_3952);;
            { let t0 = f_3920.pa_.get(); let t2 = {  let t1 = f_3920.pn_.get(); let n_ = t1 + 1.0; f_3920.pn_.set(n_); t1 }; let t3 = a_3953; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3920: &R<S20>, X_3921: i64, bw_3922: f64, bh_3923: f64, mask_3924: &Arr<f64>) {
        let mut m_3925: R<S26> = <R<S26>>::u();
        let mut sd_3926: f64 = f64::NAN;
        let mut i_3927: i64 = 0;
        let mut k_3928: i64 = 0;
        let mut x_3929: i64 = 0;
        let mut y_3930: f64 = f64::NAN;
        let mut y0_3931: f64 = f64::NAN;
        let mut g_3932: f64 = f64::NAN;
        let mut n_3933: i64 = 0;
        let mut d_3934: i64 = 0;
        let mut v_3935: f64 = f64::NAN;
        let mut run_3936: f64 = f64::NAN;
        let r_3937 = Cell::new(0);
        let mut bn_3938: i64 = 0;
        let mut bx_3939: f64 = f64::NAN;
        let mut by_3940: f64 = f64::NAN;
        let mut len_3941: f64 = f64::NAN;
        let mut ok_3942: i64 = 0;
        let mut S_3943: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3944: i64 = 0;
        let mut best_3945: i64 = 0;
        let mut bo_3946: f64 = f64::NAN;
        let mut xx_3947: f64 = f64::NAN;
        let mut lean_3948: f64 = f64::NAN;
        let mut lean_2_8097: f64 = f64::NAN;
        let mut run_2_8098: i64 = 0;
        let mut x_3_8100: i64 = 0;
        let mut k_3_8102: i64 = 0;
        let mut k_4_8103: f64 = f64::NAN;
        let mut k_5_8104: i64 = 0;
        let mut k_6_8105: i64 = 0;
        let mut k_7_8106: i64 = 0;
        let mut y0_3_8108: f64 = f64::NAN;
        let mut g_3_8110: f64 = f64::NAN;
        let mut n_3_8112: f64 = f64::NAN;
        let mut y_3_8115: f64 = f64::NAN;
        let mut y_4_8116: i64 = 0;
        let mut v_3_8118: f64 = f64::NAN;
        let mut v_4_8119: f64 = f64::NAN;
        let mut xx_2_8120: f64 = f64::NAN;
        let mut d_2_8121: i64 = 0;
        let mut i_3_8123: i64 = 0;
        let mut bn_3_8125: i64 = 0;
        m_3925 = f_3920.m_.get();
        sd_3926 = ((f_3920.id_.get() + (f_3920.storm_.get() * 31.0)) + (f_3920.nb_.get() * 7.0));
        r_3937.set(0);
        S_3943 = Arr::<[f64; 3]>::of(vec![]);
        best_3945 = (-1);
        bo_3946 = -1.0;
        f_3920.pn_.set(0.0);;
        f_3920.bid_.set(f_3920.nb_.get());;
        lean_3948 = ((f_3920.free_.get()[0] + f_3920.free_.get()[1]) / 2.0);;
        run_3936 = (((f_3920.free_.get()[1] - f_3920.free_.get()[0]) * 0.5) + 6.0);;
        tr_3944 = 0;;
        'l1: while (tr_3944 < 18) {
            'c1: {
                x_3929 = i64f(m::round((lean_3948 + (((self.f_R_607(sd_3926, &r_3937) * 2.0) - 1.0) * run_3936))));;
                if (((x_3929 as f64) < (f_3920.x0_.get() + 4.0)) || ((x_3929 as f64) > (f_3920.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3928 = (x_3929 - X_3921);;
                if (((k_3928 < 0) || ((k_3928 as f64) >= m_3925.w_.get())) || (m_3925.by_.r().geti(k_3928) < 0)) {
                    break 'c1;
                }
                y0_3931 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3928) as f64));;
                g_3932 = self.f_gnd_603(&f_3920, (x_3929 as f64));;
                ok_3942 = { let a_ = 0; n_3933 = a_; a_ };;
                y_3930 = y0_3931;;
                'l2: while (y_3930 < g_3932) {
                    n_3933 = n_3933 + 1;
                    if (!mask_3924.clone().some() || ((tr(mask_3924.getf(((y_3930 * bw_3922) + (x_3929 as f64)))) && tr(mask_3924.getf((((y_3930 * bw_3922) + (x_3929 as f64)) + 2.0)))) && tr(mask_3924.getf((((y_3930 * bw_3922) + (x_3929 as f64)) - 2.0))))) {
                        ok_3942 = ok_3942 + 1;
                    }
                    y_3930 = y_3930 + 1.0;
                }
                if (n_3933 < 4) {
                    break 'c1;
                }
                v_3935 = (((((ok_3942 as f64) / (n_3933 as f64)) + (0.35 * m::min(1.0, (((m_3925.by_.r().geti(k_3928) - m_3925.ty_.r().geti(k_3928)) as f64) / (17.0 * m_3925.sy_.get()))))) - ((0.25 * m::abs(((x_3929 as f64) - f_3920.px_.get()))) / (f_3920.x1_.get() - f_3920.x0_.get()))) + (0.1 * self.f_R_607(sd_3926, &r_3937)));;
                if ((((ok_3942 as f64) / (n_3933 as f64)) > 0.6) && (v_3935 > bo_3946)) {
                    bo_3946 = v_3935;;
                    best_3945 = x_3929;;
                }
            }
            tr_3944 = tr_3944 + 1;
        }
        if (best_3945 < 0) {
            return;
        }
        x_3_8100 = best_3945;;
        k_3_8102 = (x_3_8100 - X_3921);;
        y0_3_8108 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3_8102) as f64));;
        g_3_8110 = self.f_gnd_603(&f_3920, (x_3_8100 as f64));;
        f_3920.bx_.set((x_3_8100 as f64));;
        f_3920.by_.set(y0_3_8108);;
        n_3_8112 = (g_3_8110 - y0_3_8108);;
        lean_2_8097 = ((self.f_R_607(sd_3926, &r_3937) - 0.5) * 0.7);;
        v_3_8118 = 0.0;;
        run_2_8098 = 0;;
        xx_3947 = (x_3_8100 as f64);;
        d_3934 = (if (self.f_R_607(sd_3926, &r_3937) < 0.5) { (-1) } else { 1 });;
        y_3_8115 = (y0_3_8108 - 3.0);;
        'l3: while (y_3_8115 < g_3_8110) {
            if ({ let o_ = run_2_8098; run_2_8098 = o_ - 1; o_ } <= 0) {
                d_3934 = (if (m::abs((xx_3947 - (x_3_8100 as f64))) > (3.0 + (n_3_8112 * 0.2))) { (if (xx_3947 > (x_3_8100 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3926, &r_3937) < 0.72) { (-d_3934) } else { d_3934 }) });;
                k_4_8103 = self.f_R_607(sd_3926, &r_3937);;
                v_3_8118 = (((d_3934 as f64) * (if (k_4_8103 < 0.3) { 0.2 } else { (if (k_4_8103 < 0.65) { 0.5 } else { (if (k_4_8103 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8097);;
                run_2_8098 = (if ((v_3_8118 * v_3_8118) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 3.6)))) });;
            }
            i_3927 = i64f(m::round(xx_3947));;
            xx_3947 = self.f_cl_590((xx_3947 + v_3_8118), (f_3920.x0_.get() + 1.0), (f_3920.x1_.get() - 2.0));;
            k_5_8104 = i64f(m::round(xx_3947));;
            self.f_put_606(i_3927, y_3_8115, (if (y_3_8115 < y0_3_8108) { (0.35 + (0.2 * ((y_3_8115 - y0_3_8108) + 3.0))) } else { 1.0 }), &f_3920);
            if ((k_5_8104 - i_3927).abs() > 1) {
                bn_3938 = (i_3927 + (if (k_5_8104 > i_3927) { 1 } else { (-1) }));;
                'l4: while (bn_3938 != k_5_8104) {
                    self.f_put_606(bn_3938, y_3_8115, (if (y_3_8115 < y0_3_8108) { 0.4 } else { 1.0 }), &f_3920);
                    bn_3938 = (bn_3938 + (if (k_5_8104 > i_3927) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3943.push([(i_3927 as f64), y_3_8115, v_3_8118]);
            y_3_8115 = y_3_8115 + 1.0;
        }
        bn_3_8125 = (if (n_3_8112 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 2.99)))) });;
        i_3_8123 = 0;;
        'l5: while (i_3_8123 < bn_3_8125) {
            'c5: {
                k_6_8105 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8123 as f64) + (self.f_R_607(sd_3926, &r_3937) * 0.8))) / (bn_3_8125 as f64))) * n_3_8112))));;
                if (k_6_8105 >= (S_3943.len() - 2)) {
                    break 'c5;
                }
                bx_3939 = S_3943.at(k_6_8105)[0];;
                by_3940 = S_3943.at(k_6_8105)[1];;
                d_2_8121 = (if ((i_3_8123 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588(sd_3926, 3.0) < 0.5) {
                    d_2_8121 = (-d_2_8121);;
                }
                len_3941 = m::min(((g_3_8110 - 1.0) - by_3940), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3926, &r_3937))) * n_3_8112)))) as f64));;
                v_4_8119 = ((d_2_8121 as f64) * (0.8 + (self.f_R_607(sd_3926, &r_3937) * 0.7)));;
                xx_2_8120 = (bx_3939 + (d_2_8121 as f64));;
                y_4_8116 = 1;;
                'l6: while ((y_4_8116 as f64) <= len_3941) {
                    self.f_put_606(i64f(m::round(xx_2_8120)), (by_3940 + (y_4_8116 as f64)), (0.72 - ((0.5 * (y_4_8116 as f64)) / len_3941)), &f_3920);
                    k_7_8106 = i64f(m::round(xx_2_8120));;
                    xx_2_8120 = (xx_2_8120 + (v_4_8119 * (0.45 + (1.0 * self.f_R_607(sd_3926, &r_3937)))));;
                    if ((((i64f(m::round(xx_2_8120)) - k_7_8106)).abs() > 1) && ((y_4_8116 as f64) < len_3941)) {
                        self.f_put_606((k_7_8106 + d_2_8121), (by_3940 + (y_4_8116 as f64)), (0.66 - ((0.5 * (y_4_8116 as f64)) / len_3941)), &f_3920);
                    }
                    y_4_8116 = y_4_8116 + 1;
                }
            }
            i_3_8123 = i_3_8123 + 1;
        }
    }

    fn f_dot_609(&self, x_3974: i64, y_3975: i64, r_3976: f64, g_3977: f64, bl_3978: f64, a_3979: f64, f_3954: &R<S20>, bh_3957: f64, mask_3960: &Arr<f64>, bw_3956: f64, buf_3955: &Ta<u8>) {
        let mut j_6825: f64 = f64::NAN;
        if ((((((x_3974 as f64) < f_3954.x0_.get()) || ((x_3974 as f64) >= f_3954.x1_.get())) || ((y_3975 as f64) < f_3954.y0_.get())) || ((y_3975 as f64) >= bh_3957)) || (mask_3960.clone().some() && !tr(mask_3960.getf((((y_3975 as f64) * bw_3956) + (x_3974 as f64)))))) {
            return;
        }
        j_6825 = ((((y_3975 as f64) * bw_3956) + (x_3974 as f64)) * 3.0);;
        { let t0 = j_6825; let t1 = buf_3955.getif(t0); let t2 = ((t1 as f64) + ((r_3976 - (buf_3955.getif(j_6825) as f64)) * a_3979)); buf_3955.setf(t0, t2);  };
        { let t3 = (j_6825 + 1.0); let t4 = buf_3955.getif(t3); let t5 = ((t4 as f64) + ((g_3977 - (buf_3955.getif((j_6825 + 1.0)) as f64)) * a_3979)); buf_3955.setf(t3, t5);  };
        { let t6 = (j_6825 + 2.0); let t7 = buf_3955.getif(t6); let t8 = ((t7 as f64) + ((bl_3978 - (buf_3955.getif((j_6825 + 2.0)) as f64)) * a_3979)); buf_3955.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3954: &R<S20>, buf_3955: &Ta<u8>, bw_3956: f64, bh_3957: f64, X_3958: i64, hw_3959: [f64; 3], mask_3960: &Arr<f64>) {
        let mut i_3961: i64 = 0;
        let mut x_3962: i64 = 0;
        let mut y_3963: i64 = 0;
        let mut a_3964: f64 = f64::NAN;
        let mut k_3966: i64 = 0;
        let mut b_3967: f64 = f64::NAN;
        let mut core_3968: f64 = f64::NAN;
        let mut hr_3969: f64 = f64::NAN;
        let mut hg_3970: i64 = 0;
        let mut hb_3971: f64 = f64::NAN;
        let mut q_3972: f64 = f64::NAN;
        let mut q_2_8133: f64 = f64::NAN;
        b_3967 = f_3954.bolt_.get();
        core_3968 = m::min(1.0, (b_3967 * 1.25));
        hr_3969 = (210.0 + (45.0 * hw_3959[1]));
        hg_3970 = 200;
        hb_3971 = (255.0 - (40.0 * hw_3959[1]));
        if !same(f_3954.bid_.get(), f_3954.nb_.get()) {
            self.f_forge_605(&f_3954, X_3958, bw_3956, bh_3957, &mask_3960);
        }
        k_3966 = 0;;
        'l1: while (k_3966 < 2) {
            i_3961 = 0;;
            'l2: while ((i_3961 as f64) < f_3954.pn_.get()) {
                x_3962 = f_3954.pp_.r().geti((i_3961 * 2));;
                y_3963 = f_3954.pp_.r().geti(((i_3961 * 2) + 1));;
                a_3964 = f_3954.pa_.r().get(i_3961);;
                if !(k_3966 != 0) {
                    q_3972 = (((0.3 * b_3967) * a_3964) * a_3964);;
                    if (q_3972 > 0.02) {
                        self.f_dot_609((x_3962 - 1), y_3963, hr_3969, (hg_3970 as f64), hb_3971, q_3972, &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                        self.f_dot_609((x_3962 + 1), y_3963, hr_3969, (hg_3970 as f64), hb_3971, q_3972, &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                    }
                } else {
                    q_2_8133 = self.f_cl_590(((b_3967 * 1.5) - 0.3), 0.0, 1.0);;
                    self.f_dot_609(x_3962, y_3963, (hr_3969 + ((255.0 - hr_3969) * q_2_8133)), ((hg_3970 as f64) + (((254 - hg_3970) as f64) * q_2_8133)), (hb_3971 + ((246.0 - hb_3971) * q_2_8133)), (core_3968 * a_3964), &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                }
                i_3961 = i_3961 + 1;
            }
            k_3966 = k_3966 + 1;
        }
    }

    fn f_draw_610(&self, f_3980: &R<S20>, buf_3981: &Ta<u8>, bw_3982: f64, bh_3983: f64, hw_3984: [f64; 3], sky_3985: &Arr<Arr<f64>>, tones_3986: &Arr<Arr<f64>>, mask_3987: &Arr<f64>) {
        let mut m_3988: R<S26> = <R<S26>>::u();
        let mut c_3989: Ta<f64> = <Ta<f64>>::u();
        let mut w_3990: f64 = f64::NAN;
        let mut h_3991: f64 = f64::NAN;
        let mut X_3992: i64 = 0;
        let mut Y_3993: f64 = f64::NAN;
        let mut x_3994: f64 = f64::NAN;
        let mut y_3995: i64 = 0;
        let mut p_3996: f64 = f64::NAN;
        let mut a_3997: f64 = f64::NAN;
        let mut v_3998: f64 = f64::NAN;
        let mut g_3999: f64 = f64::NAN;
        let mut i_4000: i64 = 0;
        let mut j_4001: f64 = f64::NAN;
        let mut k_4002: f64 = f64::NAN;
        let mut q_4003: f64 = f64::NAN;
        let mut n_4004: f64 = f64::NAN;
        let mut H_4005: f64 = f64::NAN;
        let mut xa_4006: f64 = f64::NAN;
        let mut xb_4007: f64 = f64::NAN;
        let mut F_4008: f64 = f64::NAN;
        let mut e_4009: i64 = 0;
        let mut Z_4010: f64 = f64::NAN;
        let mut E_4011: R<S27> = <R<S27>>::u();
        let mut L_4012: f64 = f64::NAN;
        let mut M_4013: f64 = f64::NAN;
        let mut R_4014: f64 = f64::NAN;
        let mut lv_4015: f64 = f64::NAN;
        let mut hz_4016: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8135: f64 = f64::NAN;
        let mut R_2_8136: f64 = f64::NAN;
        let mut x_3_8139: f64 = f64::NAN;
        let mut x_4_8140: f64 = f64::NAN;
        let mut v_3_8142: f64 = f64::NAN;
        let mut v_4_8143: f64 = f64::NAN;
        let mut v_5_8144: f64 = f64::NAN;
        let mut v_6_8145: f64 = f64::NAN;
        let mut v_7_8146: f64 = f64::NAN;
        let mut v_8_8147: f64 = f64::NAN;
        let mut y_3_8149: f64 = f64::NAN;
        let mut y_4_8150: f64 = f64::NAN;
        let mut E_2_8152: R<S27> = <R<S27>>::u();
        let mut q_2_8153: f64 = f64::NAN;
        let mut p_3_8155: f64 = f64::NAN;
        let mut j_3_8158: f64 = f64::NAN;
        let mut i_3_8162: f64 = f64::NAN;
        m_3988 = f_3980.m_.get();
        c_3989 = f_3980.c_.get();
        e_4009 = 0;
        Z_4010 = m::min(1.0, (f_3980.sl_.get() * 7.0));
        lv_4015 = f_3980.levels_.get();
        if (!tr(f_3980.on_.get()) || !m_3988.clone().some()) {
            return;
        }
        w_3990 = m_3988.w_.get();;
        h_3991 = m_3988.h_.get();;
        L_4012 = m_3988.L_.r().get(0);;
        M_4013 = m_3988.L_.r().get(1);;
        X_3992 = i64f(m::round(f_3980.X_.get()));;
        Y_3993 = m_3988.Y_.get();;
        self.f_ramp_602(&f_3980, hw_3984, &sky_3985, &tones_3986);
        self.f_boil_600(&f_3980, hw_3984);
        hz_4016 = (if sky_3985.clone().some() { sky_3985.get((sky_3985.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3980.rain_.get() > 0.0) {
            self.f_rain_604(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, &mask_3987);
        }
        F_4008 = f_3980.flash_.get();;
        if (F_4008 > 0.01) {
            R_4014 = ((15.0 * m_3988.sx_.get()) + 2.0);;
            x_3994 = (-L_4012);;
            'l1: while (x_3994 < (w_3990 + M_4013)) {
                v_3998 = (((x_3994 + (X_3992 as f64)) - f_3980.fx_.get()) / R_4014);;
                m_3988.gx_.r().setf((x_3994 + 50.0), m::exp(((-v_3998) * v_3998)));;
                x_3994 = x_3994 + 1.0;
            }
            R_2_8136 = ((10.0 * m_3988.sy_.get()) + 1.5);;
            y_3995 = 0;;
            'l2: while ((y_3995 as f64) < h_3991) {
                v_3_8142 = ((((y_3995 as f64) + Y_3993) - f_3980.fy_.get()) / R_2_8136);;
                if (v_3_8142 > 0.0) {
                    v_3_8142 = (v_3_8142 * 1.15);;
                }
                m_3988.gy_.r().set(y_3995, m::exp(((-v_3_8142) * v_3_8142)));;
                y_3995 = y_3995 + 1;
            }
        } else {
            F_4008 = 0.0;;
        }
        xa_4006 = m::max((-L_4012), (f_3980.x0_.get() - (X_3992 as f64)));;
        xb_4007 = m::min((w_3990 + M_4013), (f_3980.x1_.get() - (X_3992 as f64)));;
        y_3_8149 = m::max(0.0, (f_3980.y0_.get() - Y_3993));;
        'l3: while (((y_3_8149 < h_3991) && ((y_3_8149 + Y_3993) < f_3980.y1_.get())) && ((y_3_8149 + Y_3993) < bh_3983)) {
            H_4005 = (if hz_4016.clone().some() { (f_3980.haze_.get() * self.f_cl_590(((y_3_8149 - (20.0 * m_3988.sy_.get())) / (14.0 * m_3988.sy_.get())), 0.0, 1.0)) } else { 0.0 });;
            x_3_8139 = xa_4006;;
            'l4: while (x_3_8139 < xb_4007) {
                'c4: {
                    e_2_8135 = 0.0;;
                    if ((x_3_8139 < 0.0) || (x_3_8139 >= w_3990)) {
                        E_4011 = m_3988.en_.r().get((if (x_3_8139 < 0.0) { 0 } else { 1 }));;
                        q_4003 = (if (x_3_8139 < 0.0) { (((y_3_8149 * L_4012) - 1.0) - x_3_8139) } else { (((y_3_8149 * M_4013) + x_3_8139) - w_3990) });;
                        if (E_4011.k_.r().getf(q_4003) == 0.0) {
                            break 'c4;
                        }
                        p_3996 = (E_4011.p_.r().getif(q_4003) as f64);;
                        a_3997 = (m_3988.a_.r().getf(p_3996) * E_4011.k_.r().getf(q_4003));;
                        e_2_8135 = E_4011.m_.r().getf((if (x_3_8139 < 0.0) { (-1.0 - x_3_8139) } else { (x_3_8139 - w_3990) }));;
                    } else {
                        p_3996 = ((y_3_8149 * w_3990) + x_3_8139);;
                        a_3997 = m_3988.a_.r().getf(p_3996);;
                        if (Z_4010 > 0.0) {
                            a_3997 = (a_3997 * (1.0 - (Z_4010 * m_3988.F_.r().getf(p_3996))));;
                            if (x_3_8139 < 3.0) {
                                p_3996 = (p_3996 + (3.0 - x_3_8139));;
                            } else {
                                if (x_3_8139 > (w_3990 - 4.0)) {
                                    p_3996 = (p_3996 - ((x_3_8139 - w_3990) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3997 == 0.0) {
                        break 'c4;
                    }
                    j_4001 = ((((y_3_8149 + Y_3993) * bw_3982) + x_3_8139) + (X_3992 as f64));;
                    if (mask_3987.clone().some() && !tr(mask_3987.getf(j_4001))) {
                        break 'c4;
                    }
                    v_4_8143 = (m_3988.t_.r().getf(p_3996) * 7.4);;
                    if (e_2_8135 != 0.0) {
                        v_4_8143 = (v_4_8143 + ((E_4011.v_.r().getf(q_4003) - v_4_8143) * e_2_8135));;
                    }
                    g_3999 = 0.0;;
                    if (F_4008 > 0.0) {
                        g_3999 = (m_3988.gx_.r().getf((x_3_8139 + 50.0)) * m_3988.gy_.r().getf(y_3_8149));;
                        v_4_8143 = (v_4_8143 + ((F_4008 * ((g_3999 * (2.1 + (0.5 * v_4_8143))) + 0.45)) * (if tr(lv_4015) { 0.55 } else { 1.0 })));;
                        g_3999 = (g_3999 * (F_4008 * 0.35));;
                    }
                    if tr(lv_4015) {
                        if (a_3997 < 0.5) {
                            break 'c4;
                        }
                        a_3997 = 1.0;;
                        v_5_8144 = ((((i64f(m::floor(((v_4_8143 / 8.0) * lv_4015))) as f64) + 0.5) / lv_4015) * 7.99);;
                        if ((v_5_8144 > 7.99) && (F_4008 == 0.0)) {
                            v_5_8144 = 7.99;;
                        }
                        k_4002 = (v_5_8144 - ((i32f(v_5_8144) | i32i(0)) as f64));;
                        i_4000 = (i32f(v_5_8144) | i32i(0));;
                    } else {
                        i_4000 = (i32f(v_4_8143) | i32i(0));;
                        v_4_8143 = (v_4_8143 - (i_4000 as f64));;
                        k_4002 = (if (i_4000 > 6) { v_4_8143 } else { (if (v_4_8143 > 0.68) { ((v_4_8143 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_4000 > 7) && (F_4008 == 0.0)) {
                        i_4000 = 7;;
                        k_4002 = 0.0;;
                    } else {
                        if (i_4000 > 8) {
                            i_4000 = 9;;
                            k_4002 = 0.0;;
                        }
                    }
                    q_4003 = ((i_4000 * 3) as f64);;
                    j_4001 = (j_4001 * 3.0);;
                    n_4004 = (H_4005 * (1.0 - g_3999));;
                    v_6_8145 = (c_3989.getf(q_4003) + ((c_3989.getf((q_4003 + 3.0)) - c_3989.getf(q_4003)) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_6_8145 = (v_6_8145 + ((hz_4016.get(0) - v_6_8145) * n_4004));;
                    }
                    { let t0 = j_4001; let t1 = buf_3981.getif(t0); let t2 = ((t1 as f64) + ((v_6_8145 - (buf_3981.getif(j_4001) as f64)) * a_3997)); buf_3981.setf(t0, t2);  };
                    v_7_8146 = (c_3989.getf((q_4003 + 1.0)) + ((c_3989.getf((q_4003 + 4.0)) - c_3989.getf((q_4003 + 1.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_7_8146 = (v_7_8146 + ((hz_4016.get(1) - v_7_8146) * n_4004));;
                    }
                    { let t3 = (j_4001 + 1.0); let t4 = buf_3981.getif(t3); let t5 = ((t4 as f64) + ((v_7_8146 - (buf_3981.getif((j_4001 + 1.0)) as f64)) * a_3997)); buf_3981.setf(t3, t5);  };
                    v_8_8147 = (c_3989.getf((q_4003 + 2.0)) + ((c_3989.getf((q_4003 + 5.0)) - c_3989.getf((q_4003 + 2.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_8_8147 = (v_8_8147 + ((hz_4016.get(2) - v_8_8147) * n_4004));;
                    }
                    { let t6 = (j_4001 + 2.0); let t7 = buf_3981.getif(t6); let t8 = ((t7 as f64) + ((v_8_8147 - (buf_3981.getif((j_4001 + 2.0)) as f64)) * a_3997)); buf_3981.setf(t6, t8);  };
                }
                x_3_8139 = x_3_8139 + 1.0;
            }
            y_3_8149 = y_3_8149 + 1.0;
        }
        if ((m_3988.c_.get() == 2.0) && (Y_3993 > f_3980.y0_.get())) {
            y_4_8150 = f_3980.y0_.get();;
            'l5: while (y_4_8150 < Y_3993) {
                x_4_8140 = f_3980.x0_.get();;
                'l6: while (x_4_8140 < f_3980.x1_.get()) {
                    'c6: {
                        p_3_8155 = (x_4_8140 - (X_3992 as f64));;
                        if ((p_3_8155 < (-L_4012)) || (p_3_8155 >= (w_3990 + M_4013))) {
                            break 'c6;
                        }
                        if ((p_3_8155 < 0.0) || (p_3_8155 >= w_3990)) {
                            E_2_8152 = m_3988.en_.r().get((if (p_3_8155 < 0.0) { 0 } else { 1 }));;
                            q_2_8153 = (if (p_3_8155 < 0.0) { (-1.0 - p_3_8155) } else { (p_3_8155 - w_3990) });;
                            if ((E_2_8152.k_.r().getf(q_2_8153) * m_3988.a_.r().get(E_2_8152.p_.r().getif(q_2_8153))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3988.a_.r().getf(p_3_8155) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8158 = (((y_4_8150 * bw_3982) + x_4_8140) * 3.0);;
                        if (mask_3987.clone().some() && !tr(mask_3987.getf((j_3_8158 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8162 = (((Y_3993 * bw_3982) + x_4_8140) * 3.0);;
                        buf_3981.setif(j_3_8158, buf_3981.getif(i_3_8162));;
                        buf_3981.setif((j_3_8158 + 1.0), buf_3981.getif((i_3_8162 + 1.0)));;
                        buf_3981.setif((j_3_8158 + 2.0), buf_3981.getif((i_3_8162 + 2.0)));;
                    }
                    x_4_8140 = x_4_8140 + 1.0;
                }
                y_4_8150 = y_4_8150 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3714.getf(f_3980.bs_.get())) && (f_3980.ub_.get() < 0.3)) && !same(f_3980.bid_.get(), f_3980.nb_.get())) {
            self.f_forge_605(&f_3980, X_3992, bw_3982, bh_3983, &mask_3987);
        }
        if (f_3980.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, hw_3984, &mask_3987);
        }
    }

    fn f_thunder_887(&self) {
        let mut sf_6192: R<S20> = <R<S20>>::u();
        let mut wt_6193: Arr<f64> = <Arr<f64>>::u();
        let mut a_6194: Arr<f64> = <Arr<f64>>::u();
        let mut A_6195: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6196: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_2_9114: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        sf_6192 = { let t0 = self.g_S_5821.r().sfr_.get(); if t0.some() { t0 } else { { let t1 = self.g_S_5821.get(); let t2 = self.f_make_595(&R::new(S25 { id_: Cell::new(Sym(144)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((31 + 1) as f64)), top_: Cell::new(1.0), base_: Cell::new(24.0), ground_: Cell::new(31.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([40.0, 118.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(145)) })); t1.sfr_.set(t2.clone()); t2 } } };
        let _ = self.f_step_599(&sf_6192, self.g_w_5823.r().get(10), self.g_t_5825.get());
        self.g_FL_5841.set(sf_6192.flash_.get());;
        if !tr(sf_6192.on_.get()) {
            return;
        }
        wt_6193 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.6 * self.g_wd_5829.get()));
        a_6194 = self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.38);
        A_6195 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&a_6194, &self.g_P_5822.r().d[0].get(), 0.2), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[10].get(), 0.4), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &wt_6193, 0.25), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &wt_6193, 0.55), self.f_mx_832(&wt_6193, &self.g_P_5822.r().d[9].get(), 0.25)]);
        B_6196 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.35), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.5), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[4].get(), &self.g_P_5822.r().d[9].get(), 0.3), self.f_mx_832(&self.g_P_5822.r().d[9].get(), &wt_6193, 0.3)]);
        A_2_9114 = self.f_tones_883(&Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.45), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.8), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.6), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[2].get(), 0.3), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[2].get(), 0.66)]), &A_6195);;
        self.f_draw_610(&self.g_S_5821.r().sfr_.get(), &self.g_F_5769.get(), 128.0, 64.0, [self.g_wd_5829.get(), self.g_wu_5830.get(), self.g_wn_5831.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[6].get(), self.g_P_5822.r().d[8].get()]), &A_2_9114.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6197: Arr<f64> = b0_; let mut i_6198: i64 = b1_;         return self.f_mx_832(&c_6197, &B_6196.get(i_6198), self.g_wu_5830.get());
 }), &<Arr<f64>>::u());
    }

    fn f_sheet_886(&self) {
        let l_g_TX_5801 = self.g_TX_5801.sl();
        let mut x_6185: i64 = 0;
        let mut y_6186: i64 = 0;
        let mut i_6187: i64 = 0;
        let mut d_6188: f64 = f64::NAN;
        let mut u_6189: f64 = f64::NAN;
        let mut cx_6190: f64 = f64::NAN;
        let mut k_6191: f64 = f64::NAN;
        let mut u_2_9109: f64 = f64::NAN;
        let mut d_2_9111: f64 = f64::NAN;
        { let t0 = self.g_S_5821.get(); let t1 = t0.d[8].get(); let t2 = (t1 - self.g_dt_5826.get()); t0.d[8].set(t2);  };
        if (self.g_S_5821.r().d[8].get() <= 0.0) {
            { let t3 = self.g_S_5821.get(); let t4 = t3.d[10].get(); let n_ = t4 + 1.0; t3.d[10].set(n_);  };
            { let t5 = self.g_S_5821.get(); let t6 = (7.5 + (self.f_hs_831((self.g_S_5821.r().d[10].get() * 4.3)) * 3.0)); t5.d[8].set(t6); };
            self.g_S_5821.r().d[9].set(0.0);;
        }
        { let t7 = self.g_S_5821.get(); let t8 = t7.d[9].get(); let t9 = (t8 + self.g_dt_5826.get()); t7.d[9].set(t9);  };
        self.g_FS_5842.set((self.g_w_5823.r().get(11) * (if (self.g_S_5821.r().d[9].get() < 0.35) { self.f_sm_830(self.g_S_5821.r().d[9].get(), 0.0, 0.35) } else { (1.0 - self.f_sm_830(self.g_S_5821.r().d[9].get(), 0.35, 1.9)) })));;
        if (self.g_FS_5842.get() < 0.02) {
            return;
        }
        cx_6190 = vgf(&([102.0, 78.0, 112.0]), (self.g_S_5821.r().d[10].get() % 3.0));
        k_6191 = ((self.g_S_5821.r().d[10].get() * 37.0) % 60.0);
        y_6186 = 0;;
        'l1: while (y_6186 < 31) {
            x_6185 = 40;;
            'l2: while (x_6185 < 128) {
                'c2: {
                    u_6189 = (((x_6185 as f64) - cx_6190) / 44.0);;
                    d_6188 = (((y_6186 - 27) as f64) / 24.0);;
                    d_2_9111 = ((1.0 - (u_6189 * u_6189)) - (d_6188 * d_6188));;
                    if (d_2_9111 < (-0.3)) {
                        break 'c2;
                    }
                    d_2_9111 = (d_2_9111 + (1.6 * (l_g_TX_5801.getf(((((y_6186 + 24) * 128) as f64) + (((x_6185 as f64) + k_6191) % 128.0))) - 0.5)));;
                    u_2_9109 = (if (d_2_9111 > 0.86) { 0.72 } else { (if (d_2_9111 > 0.6) { 0.5 } else { (if (d_2_9111 > 0.36) { 0.3 } else { (if (d_2_9111 > 0.14) { 0.13 } else { 0.0 }) }) }) });;
                    if !tr(u_2_9109) {
                        break 'c2;
                    }
                    u_2_9109 = (u_2_9109 * self.g_FS_5842.get());;
                    i_6187 = (((y_6186 * 128) + x_6185) * 3);;
                    { let t10 = self.g_F_5769.get(); let t11 = i_6187; let t12 = t10.geti(t11); let t13 = ((t12 as f64) + (((214 - self.g_F_5769.r().geti(i_6187)) as f64) * u_2_9109)); t10.set(t11, t13);  };
                    { let t14 = self.g_F_5769.get(); let t15 = (i_6187 + 1); let t16 = t14.geti(t15); let t17 = ((t16 as f64) + (((224 - self.g_F_5769.r().geti((i_6187 + 1))) as f64) * u_2_9109)); t14.set(t15, t17);  };
                    { let t18 = self.g_F_5769.get(); let t19 = (i_6187 + 2); let t20 = t18.geti(t19); let t21 = ((t20 as f64) + (((252 - self.g_F_5769.r().geti((i_6187 + 2))) as f64) * u_2_9109)); t18.set(t19, t21);  };
                }
                x_6185 = x_6185 + 1;
            }
            y_6186 = y_6186 + 1;
        }
    }

    fn f_bow_889(&self) {
        let mut a_6199: i64 = 0;
        let mut x_6200: i64 = 0;
        let mut y_6201: i64 = 0;
        let mut u_6202: f64 = f64::NAN;
        a_6199 = (if ((((tr(self.g_S_5821.r().d[18].get()) && (self.g_T3_5828.get() == 0.0)) && (self.g_pg_5827.get() < 2.0)) && (self.g_S_5821.r().d[1].get() > 14.0)) && (self.g_S_5821.r().d[1].get() < 95.0)) { 1 } else { 0 });
        { let t0 = self.g_S_5821.get(); let t1 = self.f_clamp_828((self.g_S_5821.r().d[17].get() + (if (a_6199 != 0) { (self.g_dt_5826.get() / 6.0) } else { ((-self.g_dt_5826.get()) / 10.0) })), 0.0, 1.0); t0.d[17].set(t1); };
        if (self.g_S_5821.r().d[17].get() <= 0.0) {
            return;
        }
        y_6201 = 5;;
        'l1: while (y_6201 < 31) {
            x_6200 = 56;;
            'l2: while (x_6200 < 128) {
                u_6202 = (45.0 - m::sqrt(((((x_6200 - 104) * (x_6200 - 104)) + ((y_6201 - 53) * (y_6201 - 53))) as f64)));;
                if ((u_6202 >= 0.0) && (u_6202 < 7.2)) {
                    self.f_q_834((x_6200 as f64), (y_6201 as f64), &self.g_RB_5863.get(5.min(i64f(m::floor((u_6202 / 1.2))))), ((if ((x_6200 > 98) && (y_6201 < 11)) { 0.3 } else { 0.5 }) * self.f_sm_830(self.g_S_5821.r().d[17].get(), 0.0, 1.0)));
                }
                x_6200 = x_6200 + 1;
            }
            y_6201 = y_6201 + 1;
        }
    }

    fn f_clouds_885(&self, bg_6175: &Arr<Arr<f64>>) {
        let mut k0_6176: f64 = f64::NAN;
        let mut X_6177: f64 = f64::NAN;
        let mut i_6178: i64 = 0;
        let mut a_6179: f64 = f64::NAN;
        let mut D_6180: f64 = f64::NAN;
        let mut wt_6181: Arr<f64> = <Arr<f64>>::u();
        let mut warm_6182: Arr<f64> = <Arr<f64>>::u();
        let mut A_6183: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6184: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k0_2_9073: f64 = f64::NAN;
        let mut k0_3_9074: f64 = f64::NAN;
        let mut k0_4_9075: f64 = f64::NAN;
        let mut k0_5_9076: f64 = f64::NAN;
        let mut k0_6_9077: f64 = f64::NAN;
        let mut k0_7_9078: f64 = f64::NAN;
        let mut k0_8_9079: f64 = f64::NAN;
        let mut k0_9_9080: f64 = f64::NAN;
        let mut A_2_9081: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_4_9083: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_5_9084: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_6_9085: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_7_9086: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_8_9087: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_9_9088: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_10_9089: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_11_9090: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_3_9092: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_4_9093: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_5_9094: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6_9095: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_7_9096: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_2_9097: f64 = f64::NAN;
        let mut X_4_9099: f64 = f64::NAN;
        let mut X_5_9100: i64 = 0;
        let mut X_6_9101: i64 = 0;
        let mut a_2_9102: f64 = f64::NAN;
        let mut a_4_9104: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9106: i64 = 0;
        let mut i_4_9107: i64 = 0;
        D_6180 = (40.0 + (40.0 * m::sin((self.g_S_5821.r().d[19].get() * 0.011))));
        wt_6181 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.6 * self.g_wd_5829.get()));
        warm_6182 = self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 124.0, 84.0]), 0.38);
        k0_6176 = self.f_sm_830(self.g_w_5823.r().get(1), 0.02, 0.85);;
        if (k0_6176 > 0.01) {
            A_6183 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.7), self.g_P_5822.r().d[7].get(), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.5), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.35), self.f_mx_832(&self.g_P_5822.r().d[4].get(), &self.g_P_5822.r().d[2].get(), 0.25)]);;
            A_2_9081 = self.f_tones_883(&A_6183, &Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[10].get(), 0.55), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &wt_6181, 0.38), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &wt_6181, 0.6), self.f_mx_832(&wt_6181, &self.g_P_5822.r().d[4].get(), 0.2), wt_6181.clone()]));;
            B_6184 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.4), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &warm_6182, 0.35), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &warm_6182, 0.6), self.f_mx_832(&warm_6182, &self.g_P_5822.r().d[9].get(), 0.5), self.f_mx_832(&self.g_P_5822.r().d[9].get(), &wt_6181, 0.45)]);;
            X_6177 = (self.f_mod_833(((self.g_S_5821.r().d[19].get() * 0.7) + 88.0), 214.0) - 80.0);;
            a_6179 = self.f_sm_830((k0_6176 * (1.0 - self.g_wn_5831.get())), 0.0, 0.9);;
            if (a_6179 > 0.01) {
                self.f_cld_868(&self.g_CM_5813.par_.get(), (X_6177 + ((1.0 - a_6179) * 150.0)), 1.0, &A_2_9081, &B_6184, self.g_wu_5830.get(), 1.0, f64::NAN);
            }
            a_2_9102 = self.f_sm_830((k0_6176 * self.g_wn_5831.get()), 0.0, 0.9);;
            if (a_2_9102 > 0.01) {
                self.f_cld_868(&self.g_CM_5813.parn_.get(), ((78.0 + (4.0 * m::sin((self.g_S_5821.r().d[19].get() * 0.05)))) + ((1.0 - a_2_9102) * 60.0)), 0.0, &A_2_9081, &B_6184, self.g_wu_5830.get(), 1.0, f64::NAN);
            }
            X_2_9097 = (self.f_mod_833(((self.g_S_5821.r().d[19].get() * 0.55) + 28.0), 214.0) - 60.0);;
            self.f_cld_868(&self.g_CM_5813.par2_.get(), (X_2_9097 - ((1.0 - k0_6176) * 190.0)), 14.0, &A_2_9081, &B_6184, self.g_wu_5830.get(), 1.0, f64::NAN);
        }
        k0_2_9073 = self.f_sm_830(self.g_w_5823.r().get(2), 0.02, 0.8);;
        if (k0_2_9073 > 0.01) {
            A_4_9083 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[7].get(), &wt_6181, 0.2), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &wt_6181, 0.35), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &wt_6181, 0.45), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &wt_6181, 0.65), self.f_mx_832(&self.g_P_5822.r().d[4].get(), &wt_6181, 0.7)]);;
            B_3_9092 = Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.6), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &warm_6182, 0.45), warm_6182.clone(), self.f_mx_832(&warm_6182, &self.g_P_5822.r().d[9].get(), 0.7)]);;
            i_6178 = 0;;
            'l1: while (i_6178 < 2) {
                X_4_9099 = (self.f_mod_833((((self.g_S_5821.r().d[19].get() * (2.6 + ((i_6178 as f64) * 0.5))) + ((i_6178 * 150) as f64)) + 40.0), 300.0) - 150.0);;
                self.f_cld_868(&self.g_CM_5813.win_.get(), (X_4_9099 - ((1.0 - k0_2_9073) * 190.0)), vg(&([3.0, 13.0]), i_6178), &A_4_9083, &B_3_9092, self.g_wu_5830.get(), (0.85 - (0.35 * self.g_wn_5831.get())), f64::NAN);
                i_6178 = i_6178 + 1;
            }
        }
        k0_3_9074 = self.g_w_5823.r().get(3);;
        if (k0_3_9074 > 0.02) {
            A_5_9084 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.2), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.8), self.g_P_5822.r().d[7].get(), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.8), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.8)]);;
            B_4_9093 = Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.7), self.g_P_5822.r().d[7].get(), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[9].get(), 0.12), self.f_mx_832(&self.g_P_5822.r().d[4].get(), &self.g_P_5822.r().d[9].get(), 0.3)]);;
            self.f_cld_868(&self.g_CM_5813.clo_.get(), (-D_6180), 0.0, &A_5_9084, &B_4_9093, self.g_wu_5830.get(), (0.8 * k0_3_9074), f64::NAN);
            if (self.g_wu_5830.get() > 0.02) {
                i_3_9106 = 25;;
                'l2: while (i_3_9106 < 31) {
                    X_5_9100 = 14;;
                    'l3: while (X_5_9100 < 92) {
                        self.f_q_834((X_5_9100 as f64), (i_3_9106 as f64), &self.g_P_5822.r().d[9].get(), (((((k0_3_9074 * self.g_wu_5830.get()) * 0.95) * self.f_sm_830(((self.f_vn_841(((X_5_9100 as f64) * 0.07), ((i_3_9106 as f64) * 0.6), 71) + 0.35) - (((i_3_9106 - 28).abs() as f64) * 0.13)), 0.42, 0.62)) * self.f_sm_830((X_5_9100 as f64), 14.0, 34.0)) * (1.0 - self.f_sm_830((X_5_9100 as f64), 66.0, 92.0))));
                        X_5_9100 = X_5_9100 + 1;
                    }
                    i_3_9106 = i_3_9106 + 1;
                }
            }
        }
        k0_4_9075 = self.f_sm_830(self.g_w_5823.r().get(5), 0.02, 0.85);;
        if (k0_4_9075 > 0.01) {
            A_6_9085 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.22), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.08), self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.5), self.g_P_5822.r().d[7].get()]);;
            self.f_cld_868(&self.g_CM_5813.rai_.get(), (-D_6180), (-28.0 * (1.0 - k0_4_9075)), &A_6_9085, &A_6_9085, self.g_wu_5830.get(), 1.0, f64::NAN);
        }
        k0_5_9076 = self.g_w_5823.r().get(6);;
        if (k0_5_9076 > 0.02) {
            A_7_9086 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.16), self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.6), self.g_P_5822.r().d[4].get()]);;
            self.f_cld_868(&self.g_CM_5813.pou_.get(), (-D_6180), 0.0, &A_7_9086, &A_7_9086, self.g_wu_5830.get(), (0.75 * k0_5_9076), f64::NAN);
        }
        k0_6_9077 = self.f_sm_830(self.g_w_5823.r().get(7), 0.02, 0.85);;
        if (k0_6_9077 > 0.01) {
            a_4_9104 = self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[0].get(), 0.4);;
            A_8_9087 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&a_4_9104, &self.g_ik_5835.get(), 0.12), a_4_9104.clone(), self.f_mx_832(&a_4_9104, &self.g_P_5822.r().d[7].get(), 0.55), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &wt_6181, 0.5), wt_6181.clone()]);;
            B_5_9094 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.3), self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[6].get(), 0.4), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &warm_6182, 0.5), self.f_mx_832(&self.g_P_5822.r().d[9].get(), &wt_6181, 0.3)]);;
            self.f_cld_868(&self.g_CM_5813.hai_.get(), (14.0 + (6.0 * m::sin((self.g_S_5821.r().d[19].get() * 0.02)))), (-30.0 * (1.0 - k0_6_9077)), &A_8_9087, &B_5_9094, self.g_wu_5830.get(), 1.0, f64::NAN);
        }
        k0_7_9078 = self.g_w_5823.r().get(8);;
        if (k0_7_9078 > 0.02) {
            A_9_9088 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.12), self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.6), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.5)]);;
            self.f_cld_868(&self.g_CM_5813.sle_.get(), (-D_6180), 0.0, &A_9_9088, &A_9_9088, self.g_wu_5830.get(), (0.75 * k0_7_9078), f64::NAN);
        }
        k0_8_9079 = self.g_w_5823.r().get(9);;
        if (k0_8_9079 > 0.02) {
            A_10_9089 = Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.5), self.g_P_5822.r().d[7].get(), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.5)]);;
            B_6_9095 = Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.6), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.4), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.5), self.f_mx_832(&self.g_P_5822.r().d[4].get(), &self.g_P_5822.r().d[5].get(), 0.5)]);;
            self.f_cld_868(&self.g_CM_5813.sno_.get(), (-D_6180), 0.0, &A_10_9089, &B_6_9095, self.g_wu_5830.get(), (0.85 * k0_8_9079), f64::NAN);
        }
        self.f_thunder_887();
        k0_9_9080 = self.f_sm_830(self.g_w_5823.r().get(11), 0.02, 0.9);;
        if (k0_9_9080 > 0.01) {
            A_11_9090 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.36), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.14), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.5), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[4].get(), 0.8)]);;
            B_7_9096 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_ik_5835.get(), 0.3), self.g_P_5822.r().d[6].get(), self.f_mx_832(&self.g_P_5822.r().d[6].get(), &self.g_P_5822.r().d[7].get(), 0.7), self.f_mx_832(&self.g_P_5822.r().d[7].get(), &self.g_P_5822.r().d[8].get(), 0.6), self.f_mx_832(&self.g_P_5822.r().d[8].get(), &self.g_P_5822.r().d[9].get(), 0.35)]);;
            self.f_cld_868(&self.g_CM_5813.sto_.get(), (-30.0 + (26.0 * m::sin((self.g_S_5821.r().d[19].get() * 0.01)))), (-36.0 * (1.0 - k0_9_9080)), &A_11_9090, &B_7_9096, self.g_wu_5830.get(), 1.0, f64::NAN);
            if (self.g_wu_5830.get() > 0.02) {
                i_4_9107 = 25;;
                'l4: while (i_4_9107 < 32) {
                    X_6_9101 = 66;;
                    'l5: while (X_6_9101 < 128) {
                        self.f_q_834((X_6_9101 as f64), (i_4_9107 as f64), &self.g_P_5822.r().d[9].get(), ((((0.8 * k0_9_9080) * self.g_wu_5830.get()) * self.f_sm_830(((self.f_vn_841(((X_6_9101 as f64) * 0.09), ((i_4_9107 as f64) * 0.5), 77) + 0.3) - (((i_4_9107 - 29).abs() as f64) * 0.12)), 0.42, 0.6)) * self.f_sm_830((X_6_9101 as f64), 66.0, 84.0)));
                        X_6_9101 = X_6_9101 + 1;
                    }
                    i_4_9107 = i_4_9107 + 1;
                }
            }
        }
        self.g_FS_5842.set(0.0);;
        if (self.g_w_5823.r().get(11) > 0.03) {
            self.f_sheet_886();
        }
        self.f_bow_889();
    }

    fn f_haze_882(&self, cy_6165: f64, a_6166: f64) {
        let mut x_6167: i64 = 0;
        let mut y_6168: i64 = 0;
        let mut d_6169: f64 = f64::NAN;
        let mut c_6170: Arr<f64> = <Arr<f64>>::u();
        let mut cy_2_9070: i64 = 0;
        if ((a_6166 < 0.02) || (cy_6165 > 53.0)) {
            return;
        }
        c_6170 = self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 253.0, 240.0]), 0.45);
        cy_2_9070 = i64f(m::round(cy_6165));;
        y_6168 = (cy_2_9070 - 24);;
        'l1: while (y_6168 <= 31.min((cy_2_9070 + 24))) {
            x_6167 = (84 - 24);;
            'l2: while (x_6167 <= (84 + 24)) {
                d_6169 = (m::sqrt(((((x_6167 - 84) * (x_6167 - 84)) + ((y_6168 - cy_2_9070) * (y_6168 - cy_2_9070))) as f64)) / 24.0);;
                if (d_6169 < 1.0) {
                    self.f_q_834((x_6167 as f64), (y_6168 as f64), &c_6170, ((a_6166 * 0.7) * (1.0 - self.f_sm_830(d_6169, 0.3, 1.0))));
                }
                x_6167 = x_6167 + 1;
            }
            y_6168 = y_6168 + 1;
        }
    }

    fn f_sky_877(&self) {
        self.f_skyRows_874();
        self.f_skyFill_876();
        self.f_stars_878();
        self.f_lights_879();
        self.f_clouds_885(&self.g_S_5821.r().bg_.get());
        self.f_haze_882(self.g_S_5821.r().d[7].get(), (self.g_wn_5831.get() * self.g_w_5823.r().get(9)));
    }

    fn f_tone_873(&self, c_6136: &Arr<f64>, L_6137: f64) -> Arr<f64> {
        let mut n_6138: i64 = 0;
        let mut id_6139: i64 = 0;
        let mut m_6140: Arr<f64> = <Arr<f64>>::u();
        n_6138 = i64f(m::round((self.f_clamp_828((self.g_dark_5834.get() - { let t0 = L_6137; if tr(t0) { t0 } else { 0.0 } }), 0.0, 0.8) * 24.0)));
        id_6139 = (((((i64f(m::round(c_6136.get(0))) * 65536) + (i64f(m::round(c_6136.get(1))) * 256)) + i64f(m::round(c_6136.get(2)))) * 32) + n_6138);
        m_6140 = self.g_MEM_5847.r().get((id_6139 as f64));
        if (!m_6140.clone().some()) {
            m_6140 = self.f_mx_832(&c_6136, &self.g_ik_5835.get(), ((n_6138 as f64) / 24.0));;
            self.g_MEM_5847.r().set((id_6139 as f64), m_6140.clone());;
        }
        return m_6140.clone();
    }

    fn f_bird_893(&self, x_6222: f64, y_6223: f64, ph_6224: f64, c_6225: &Arr<f64>, c2_6226: &Arr<f64>) {
        let mut a_6227: f64 = f64::NAN;
        let mut M_6228: Arr<Sym> = <Arr<Sym>>::u();
        let mut i_6229: i64 = 0;
        let mut j_6230: i64 = 0;
        let mut h_6231: Sym = Sym(0);
        let mut x_2_9125: i64 = 0;
        let mut y_2_9126: i64 = 0;
        a_6227 = m::sin(ph_6224);
        M_6228 = self.g_WB_5868.get((if (a_6227 > 0.55) { 0 } else { (if (a_6227 > 0.05) { 1 } else { (if (a_6227 > (-0.45)) { 2 } else { 3 }) }) }));
        x_2_9125 = (i64f(m::round(x_6222)) - 7);;
        y_2_9126 = (i64f(m::round(y_6223)) - 4);;
        j_6230 = 0;;
        'l1: while (j_6230 < M_6228.len()) {
            i_6229 = 0;;
            'l2: while (i_6229 < 14) {
                h_6231 = self.st.char_at(M_6228.get(j_6230), (i_6229 as f64));;
                if (h_6231 != Sym(48)) {
                    self.f_q_834(((x_2_9125 + i_6229) as f64), ((y_2_9126 + j_6230) as f64), &(if (h_6231 == Sym(120)) { c2_6226.clone() } else { c_6225.clone() }), f64::NAN);
                }
                i_6229 = i_6229 + 1;
            }
            j_6230 = j_6230 + 1;
        }
    }

    fn f_skein_892(&self) {
        let mut j_6208: i64 = 0;
        let mut s_6209: R<S19> = <R<S19>>::u();
        let mut e_6210: f64 = f64::NAN;
        let mut x_6211: f64 = f64::NAN;
        let mut y_6212: f64 = f64::NAN;
        let mut z_6213: f64 = f64::NAN;
        let mut ok_6214: f64 = f64::NAN;
        let mut c_6215: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6216: Arr<f64> = <Arr<f64>>::u();
        let mut b_6217: Arr<f64> = <Arr<f64>>::u();
        let mut un_6218: f64 = f64::NAN;
        let mut f_6219: f64 = f64::NAN;
        let mut wob_6220: f64 = f64::NAN;
        let mut far_6221: f64 = f64::NAN;
        let mut e_2_9118: [f64; 2] = <[f64; 2]>::u();
        s_6209 = self.g_S_5821.r().sk_.get();
        ok_6214 = { let t0 = self.g_SKY_5864.atf(self.g_T3_5828.get()).getf(self.g_pg_5827.get()); if tr(t0) { ((self.g_S_5821.r().d[1].get() > 2.0) as i64 as f64) } else { t0 } };
        wob_6220 = self.f_by_871(&Arr::<f64>::of(vec![0.5, 0.6, 2.4, 0.4, 0.4, 0.4, 0.4, 1.4, 0.4, 0.5, 0.4, 2.0]));
        far_6221 = (0.5 * self.g_w_5823.r().get(4));
        e_6210 = (if tr(self.g_SKY_5864.atf(self.g_T3_5828.get()).getf(self.g_pg_5827.get())) { (9.4 - (2.6 * self.g_w_5823.r().get(2))) } else { 31.0 });;
        {  let t1 = s_6209.v_.get(); let t2 = (t1 + self.f_clamp_828((e_6210 - s_6209.v_.get()), (-9.0 * self.g_dt_5826.get()), (15.0 * self.g_dt_5826.get()))); s_6209.v_.set(t2);  };
        {  let t3 = s_6209.ph_.get(); let t4 = (t3 + (self.g_dt_5826.get() * (0.8 + (s_6209.v_.get() * 0.021)))); s_6209.ph_.set(t4);  };
        if (!tr(self.g_SKY_5864.atf(self.g_T3_5828.get()).getf(self.g_pg_5827.get())) && (s_6209.x_.get() > 137.0)) {
            s_6209.on_.set(0.0);;
        }
        {  let t5 = s_6209.x_.get(); let t6 = (t5 - (self.g_dt_5826.get() * s_6209.v_.get())); s_6209.x_.set(t6);  };
        if (s_6209.x_.get() < -48.0) {
            {  let t7 = s_6209.x_.get(); let t8 = (t7 + 218.0); s_6209.x_.set(t8);  };
            s_6209.on_.set(((if tr(ok_6214) { 1 } else { 0 }) as f64));;
        }
        if ((!tr(s_6209.on_.get()) && tr(ok_6214)) && (s_6209.x_.get() > 134.0)) {
            s_6209.on_.set(1.0);;
        }
        if !tr(s_6209.on_.get()) {
            return;
        }
        y_6212 = (11.4 + (1.2 * m::sin((self.g_t_5825.get() * 0.13))));;
        c_6215 = self.f_mx_832(&self.f_tone_873(&Arr::<f64>::of(vec![72.0, 76.0, 116.0]), 0.1), &self.g_P_5822.r().d[7].get(), 0.05);;
        j_6208 = 0;;
        'l1: while (j_6208 < 4) {
            'c1: {
                e_2_9118 = self.f_seat_891(s_6209.st_.r().get(j_6208));;
                { let t9 = s_6209.px_.get(); let t10 = j_6208; let t11 = t9.get(t10); let t12 = (t11 + ((e_2_9118[0] - s_6209.px_.r().get(j_6208)) * (1.0 - m::exp(((-self.g_dt_5826.get()) * 0.7))))); t9.set(t10, t12);  };
                { let t13 = s_6209.py_.get(); let t14 = j_6208; let t15 = t13.get(t14); let t16 = (t15 + ((e_2_9118[1] - s_6209.py_.r().get(j_6208)) * (1.0 - m::exp(((-self.g_dt_5826.get()) * 0.7))))); t13.set(t14, t16);  };
                x_6211 = ((s_6209.x_.get() + s_6209.px_.r().get(j_6208)) + ((wob_6220 * 0.5) * m::sin(((self.g_t_5825.get() * 0.7) + ((j_6208 as f64) * 1.9)))));;
                z_6213 = ((y_6212 + s_6209.py_.r().get(j_6208)) + ((wob_6220 * 0.5) * m::sin(((self.g_t_5825.get() * 1.1) + ((j_6208 as f64) * 2.3)))));;
                if ((x_6211 < -12.0) || (x_6211 > ((128 + 12) as f64))) {
                    break 'c1;
                }
                f_6219 = (if ((x_6211 < 62.0) && (z_6213 < 19.0)) { (0.42 * self.f_sm_830((66.0 - x_6211), 0.0, 14.0)) } else { (if ((x_6211 > 98.0) && (z_6213 < 11.0)) { 0.25 } else { 0.0 }) });;
                b_6217 = (self.g_S_5821.r().bg_.get()).getf(self.f_clamp_828((i64f(m::round(z_6213)) as f64), 0.0, 30.0));;
                un_6218 = (self.g_moonV_5833.get() * self.f_sm_830((((19 + 3) as f64) - m::sqrt((((x_6211 - 84.0) * (x_6211 - 84.0)) + ((z_6213 - 20.0) * (z_6213 - 20.0))))), 0.0, 5.0));;
                c2_6216 = self.f_mx_832(&self.f_mx_832(&c_6215, &b_6217, ((0.1 + f_6219) + (far_6221 * 0.8))), &self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![206.0, 218.0, 246.0]), &b_6217, ((0.3 + f_6219) + far_6221)), &Arr::<f64>::of(vec![40.0, 42.0, 88.0]), un_6218), self.f_sm_830(self.g_wn_5831.get(), 0.2, 0.8));;
                self.f_bird_893(x_6211, z_6213, ((s_6209.ph_.get() * (9.4 + (((j_6208 % 3) as f64) * 0.5))) + ((j_6208 as f64) * 1.7)), &c2_6216, &self.f_mx_832(&c2_6216, &self.g_P_5822.r().d[4].get(), 0.34));
            }
            j_6208 = j_6208 + 1;
        }
    }

    fn f_hills_894(&self) {
        let mut hz_6232: f64 = f64::NAN;
        let mut c1_6233: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6234: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6235: Arr<f64> = <Arr<f64>>::u();
        let mut x_6236: i64 = 0;
        let mut y_6237: f64 = f64::NAN;
        let mut sn_6238: f64 = f64::NAN;
        let mut rim_6239: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9129: f64 = f64::NAN;
        hz_6232 = self.f_by_871(&Arr::<f64>::of(vec![0.12, 0.05, 0.05, 0.12, 0.8, 0.3, 0.55, 0.05, 0.35, 0.1, 0.1, 0.2]));
        c1_6233 = self.f_mx_832(&self.g_P_5822.r().d[10].get(), &self.g_S_5821.r().bg_.r().get(29), hz_6232);
        c2_6234 = self.f_mx_832(&self.g_P_5822.r().d[0].get(), &self.g_S_5821.r().bg_.r().get(30), (hz_6232 * 0.9));
        c3_6235 = self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[11].get(), &self.g_P_5822.r().d[0].get(), 0.5), &self.g_S_5821.r().bg_.r().get(30), (hz_6232 * 0.8));
        sn_6238 = (self.g_S_5821.r().d[12].get() * 0.75);
        rim_6239 = self.f_mx_832(&c1_6233, &self.g_P_5822.r().d[9].get(), (0.5 * (self.g_sunV_5832.get() + (self.g_moonV_5833.get() * 0.5))));
        if (sn_6238 > 0.02) {
            c1_6233 = self.f_mx_832(&c1_6233, &self.g_P_5822.r().d[2].get(), (sn_6238 * 0.8));;
            c2_6234 = self.f_mx_832(&c2_6234, &self.g_P_5822.r().d[2].get(), (sn_6238 * 0.45));;
            c3_6235 = self.f_mx_832(&c3_6235, &self.g_P_5822.r().d[2].get(), (sn_6238 * 0.6));;
        }
        x_6236 = 0;;
        'l1: while (x_6236 < 128) {
            y_6237 = self.g_HL1_5796.get(x_6236);;
            'l2: while (y_6237 <= 31.0) {
                self.f_q_834((x_6236 as f64), y_6237, &c1_6233, f64::NAN);
                y_6237 = y_6237 + 1.0;
            }
            if (((self.g_sunV_5832.get() + self.g_moonV_5833.get()) > 0.1) && (((x_6236 - (if (self.g_wu_5830.get() > self.g_wn_5831.get()) { 52 } else { 84 }))).abs() < 30)) {
                self.f_q_834((x_6236 as f64), self.g_HL1_5796.get(x_6236), &rim_6239, f64::NAN);
            }
            y_2_9129 = self.g_HL2_5797.get(x_6236);;
            'l3: while (y_2_9129 <= 31.0) {
                self.f_q_834((x_6236 as f64), y_2_9129, &c2_6234, f64::NAN);
                y_2_9129 = y_2_9129 + 1.0;
            }
            x_6236 = x_6236 + 1;
        }
        self.g_S_5821.r().farR_.set(c3_6235.clone());;
    }

    fn f_bar_835(&self, x_5960: f64, y_5961: f64, w_5962: i64, h_5963: f64, c_5964: &Arr<f64>, a_5965: f64) {
        let mut j_5966: i64 = 0;
        let mut i_5967: i64 = 0;
        let mut x_2_9007: i64 = 0;
        let mut y_2_9008: i64 = 0;
        x_2_9007 = i64f(m::round(x_5960));;
        y_2_9008 = i64f(m::round(y_5961));;
        j_5966 = 0;
        'l1: while ((j_5966 as f64) < h_5963) {
            i_5967 = 0;
            'l2: while (i_5967 < w_5962) {
                self.f_q_834(((x_2_9007 + i_5967) as f64), ((y_2_9008 + j_5966) as f64), &c_5964, a_5965);
                i_5967 = i_5967 + 1;
            }
            j_5966 = j_5966 + 1;
        }
    }

    fn f_house_895(&self) {
        let mut hz_6240: f64 = f64::NAN;
        let mut b_6241: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6242: f64 = f64::NAN;
        let mut i_6243: i64 = 0;
        let mut x_6244: f64 = f64::NAN;
        let mut y_6245: f64 = f64::NAN;
        let mut r1_6246: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6247: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6248: Arr<f64> = <Arr<f64>>::u();
        let mut wo_6249: Arr<f64> = <Arr<f64>>::u();
        let mut tr_6250: Arr<f64> = <Arr<f64>>::u();
        let mut tr2_6251: Arr<f64> = <Arr<f64>>::u();
        let mut u_6252: f64 = f64::NAN;
        let mut v_6253: f64 = f64::NAN;
        let mut L_6254: f64 = f64::NAN;
        let mut c_6255: Arr<f64> = <Arr<f64>>::u();
        let mut tr_2_9131: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9132: i64 = 0;
        let mut i_3_9133: i64 = 0;
        let mut x_3_9135: f64 = f64::NAN;
        let mut x_4_9136: f64 = f64::NAN;
        let mut c_3_9138: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9139: Arr<f64> = <Arr<f64>>::u();
        hz_6240 = self.f_by_871(&Arr::<f64>::of(vec![0.1, 0.06, 0.06, 0.14, 0.72, 0.28, 0.48, 0.06, 0.3, 0.12, 0.08, 0.2]));
        b_6241 = self.g_S_5821.r().bg_.r().get(28);
        sn_6242 = self.g_S_5821.r().d[12].get();
        r1_6246 = self.f_mx_832(&self.f_tone_873(&Arr::<f64>::of(vec![226.0, 184.0, 124.0]), f64::NAN), &b_6241, hz_6240);
        r2_6247 = self.f_mx_832(&self.f_tone_873(&Arr::<f64>::of(vec![172.0, 124.0, 108.0]), f64::NAN), &b_6241, hz_6240);
        wl_6248 = self.f_mx_832(&self.f_tone_873(&Arr::<f64>::of(vec![236.0, 220.0, 196.0]), f64::NAN), &b_6241, hz_6240);
        wo_6249 = self.f_mx_832(&self.f_tone_873(&Arr::<f64>::of(vec![112.0, 80.0, 96.0]), f64::NAN), &b_6241, hz_6240);
        tr_6250 = self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[0].get(), &self.g_P_5822.r().d[12].get(), 0.5), &b_6241, hz_6240);
        tr2_6251 = self.f_mx_832(&tr_6250, &self.g_P_5822.r().d[0].get(), 0.6);
        tr_2_9131 = self.f_mx_832(&tr_6250, &self.g_ik_5835.get(), (0.22 * (1.0 - hz_6240)));;
        i_6243 = 0;;
        'l1: while (i_6243 < 9) {
            x_6244 = self.g_TREE_5872.at(i_6243)[1];;
            'l2: while (x_6244 <= self.g_TREE_5872.at(i_6243)[2]) {
                self.f_q_834(x_6244, self.g_TREE_5872.at(i_6243)[0], &(if ((sn_6242 > 0.05) && ((((i_6243 % 3) == 0) && (x_6244 < self.g_TREE_5872.at(i_6243)[2])) || (i_6243 == 1))) { self.f_mx_832(&tr_2_9131, &self.g_P_5822.r().d[2].get(), (0.8 * sn_6242)) } else { (if ((((x_6244 * 2.0) + ((i_6243 * 3) as f64)) % 7.0) < 2.0) { tr2_6251.clone() } else { tr_2_9131.clone() }) }), f64::NAN);
                x_6244 = x_6244 + 1.0;
            }
            i_6243 = i_6243 + 1;
        }
        self.f_bar_835(25.0, 27.0, 12, 4.0, &wl_6248, f64::NAN);
        self.f_bar_835(25.0, 27.0, 12, 1.0, &wo_6249, f64::NAN);
        self.f_bar_835(25.0, 27.0, 1, 4.0, &wo_6249, f64::NAN);
        self.f_bar_835(36.0, 27.0, 1, 4.0, &wo_6249, f64::NAN);
        self.f_bar_835(33.0, 28.0, 2, 3.0, &wo_6249, f64::NAN);
        i_2_9132 = 0;;
        'l3: while (i_2_9132 < 6) {
            x_3_9135 = self.g_ROOF_5871.at(i_2_9132)[1];;
            'l4: while (x_3_9135 <= self.g_ROOF_5871.at(i_2_9132)[2]) {
                c_6255 = (if (i_2_9132 == 0) { r2_6247.clone() } else { (if (i_2_9132 == 5) { r2_6247.clone() } else { (if ((x_3_9135 > (32.0 + ((i_2_9132 as f64) * 0.4))) && (self.g_wu_5830.get() < 0.5)) { r2_6247.clone() } else { (if ((x_3_9135 < 28.0) && (self.g_wu_5830.get() > 0.5)) { r2_6247.clone() } else { r1_6246.clone() }) }) }) });;
                if (((sn_6242 > 0.05) && (i_2_9132 < 5)) && (self.f_hs_831(((x_3_9135 * 1.7) + ((i_2_9132 * 5) as f64))) < (sn_6242 * 1.1))) {
                    c_6255 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &b_6241, (hz_6240 * 0.5));;
                } else {
                    if ((self.g_S_5821.r().d[13].get() > 0.05) && (self.f_hs_831(((x_3_9135 * 1.7) + ((i_2_9132 * 5) as f64))) < (self.g_S_5821.r().d[13].get() * 0.5))) {
                        c_6255 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &b_6241, 0.25);;
                    } else {
                        if ((self.g_S_5821.r().d[15].get() > 0.05) && (self.f_hs_831(((x_3_9135 * 2.7) + ((i_2_9132 * 5) as f64))) < (self.g_S_5821.r().d[15].get() * 0.25))) {
                            c_6255 = self.g_P_5822.r().d[2].get();;
                        }
                    }
                }
                self.f_q_834(x_3_9135, self.g_ROOF_5871.at(i_2_9132)[0], &c_6255, f64::NAN);
                x_3_9135 = x_3_9135 + 1.0;
            }
            i_2_9132 = i_2_9132 + 1;
        }
        c_3_9138 = self.f_mx_832(&self.f_mx_832(&wo_6249, &self.g_P_5822.r().d[10].get(), 0.3), &Arr::<f64>::of(vec![255.0, 214.0, 116.0]), self.g_lamp_5844.get());;
        self.f_bar_835(28.0, 28.0, 3, 2.0, &c_3_9138, f64::NAN);
        if (self.g_lamp_5844.get() > 0.05) {
            self.f_q_834(29.0, 29.0, &self.f_mx_832(&c_3_9138, &wo_6249, 0.3), f64::NAN);
            let _ = self.g_GL_5837.push(R::new(S28 { _0_: Cell::new(29.0), _1_: Cell::new(29.0), _2_: Cell::new(9.0), _3_: JC::new(Arr::<f64>::of(vec![255.0, 176.0, 84.0])), _4_: Cell::new((0.5 * self.g_lamp_5844.get())) }));
        }
        L_6254 = ((17.0 - (8.0 * self.g_w_5823.r().get(11))) - (5.0 * self.g_w_5823.r().get(6)));;
        i_3_9133 = 0;;
        'l5: while ((i_3_9133 as f64) < L_6254) {
            u_6252 = ((i_3_9133 as f64) / L_6254);;
            v_6253 = (((((i_3_9133 * i_3_9133) as f64) * (0.03 + (0.2 * self.g_WIND_5840.get()))) + ((i_3_9133 as f64) * (0.1 + (1.6 * self.g_WIND_5840.get())))) + ((1.0 + (1.6 * u_6252)) * m::sin((((i_3_9133 as f64) * 0.5) - (self.g_t_5825.get() * 1.5)))));;
            y_6245 = (20.0 - ((i_3_9133 as f64) * (1.0 - (0.6 * m::min(1.0, self.g_WIND_5840.get())))));;
            x_4_9136 = (31.0 + v_6253);;
            c_4_9139 = self.f_mx_832(&self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[8].get(), (0.25 + (0.3 * self.g_wn_5831.get()))), &self.f_tone_873(&Arr::<f64>::of(vec![150.0, 146.0, 170.0]), f64::NAN), (0.35 * self.g_wd_5829.get()));;
            self.f_bar_835(x_4_9136, y_6245, (2 + i64f(m::floor((2.4 * u_6252)))), 1.0, &c_4_9139, (((0.85 - (0.62 * u_6252)) * (if (y_6245 < 17.0) { 0.75 } else { 1.0 })) * (1.0 - (0.5 * hz_6240))));
            i_3_9133 = i_3_9133 + 1;
        }
    }

    fn f_gust_897(&self, x_6262: f64, d_6263: f64) -> f64 {
        let mut u_6264: f64 = f64::NAN;
        u_6264 = ((m::sin((((x_6262 * 0.05) - self.g_S_5821.r().d[21].get()) + (d_6263 * 2.0))) * 0.7) + (0.3 * m::sin((((x_6262 * 0.11) - (self.g_S_5821.r().d[21].get() * 1.6)) + d_6263))));
        return self.f_clamp_828(u_6264, 0.0, 1.0);
    }

    fn f_farReeds_896(&self) {
        let mut x_6256: i64 = 0;
        let mut h_6257: f64 = f64::NAN;
        let mut g_6258: f64 = f64::NAN;
        let mut c_6259: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6260: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6261: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_9144: i64 = 0;
        c_6259 = self.g_S_5821.r().farR_.get();
        c2_6260 = self.f_mx_832(&c_6259, &self.g_P_5822.r().d[13].get(), 0.45);
        c3_6261 = self.f_mx_832(&c_6259, &self.g_P_5822.r().d[0].get(), 0.4);
        x_6256 = 0;;
        'l1: while (x_6256 < 128) {
            'c1: {
                if ((x_6256 > 46) && (x_6256 < 70)) {
                    break 'c1;
                }
                g_6258 = self.f_gust_897((x_6256 as f64), 0.2);;
                h_6257 = (((1.4 + (2.0 * self.f_vn_841(((x_6256 as f64) * 0.5), 2.0, 44))) + (if (x_6256 < 46) { (self.f_sm_830(((46 - x_6256) as f64), 0.0, 10.0) - (if ((x_6256 > 22) && (x_6256 < 39)) { 1.2 } else { 0.0 })) } else { self.f_sm_830((x_6256 as f64), 70.0, 84.0) })) - ((g_6258 * self.g_LEAN_5838.get()) * 1.5));;
                h_2_9144 = i64f(m::round(h_6257));;
                if (h_2_9144 < 1) {
                    break 'c1;
                }
                self.f_bar_835((x_6256 as f64), (((31 + 2) - h_2_9144) as f64), 1, (h_2_9144 as f64), &(if ((x_6256 % 4) != 0) { c_6259.clone() } else { c3_6261.clone() }), f64::NAN);
                if ((g_6258 > 0.35) || ((x_6256 % 3) == 0)) {
                    self.f_q_834(((x_6256 + i64f(m::round(self.g_LEAN_5838.get()))) as f64), (((31 + 2) - h_2_9144) as f64), &c2_6260, f64::NAN);
                }
            }
            x_6256 = x_6256 + 1;
        }
    }

    fn f_ground_900(&self) {
        let l_g_GH_5799 = self.g_GH_5799.sl();
        let l_g_TX_5801 = self.g_TX_5801.sl();
        let l_g_SC_5802 = self.g_SC_5802.sl();
        let l_g_HSH_5876 = self.g_HSH_5876.sl();
        let l_g_IC_5800 = self.g_IC_5800.sl();
        let mut x_6266: i64 = 0;
        let mut y_6267: i64 = 0;
        let mut i_6268: i64 = 0;
        let mut i3_6269: i64 = 0;
        let mut c_6270: Arr<f64> = <Arr<f64>>::u();
        let mut d_6271: f64 = f64::NAN;
        let mut L_6272: f64 = f64::NAN;
        let mut ice_6273: f64 = f64::NAN;
        let mut sn_6274: f64 = f64::NAN;
        let mut wet_6275: f64 = f64::NAN;
        let mut wf_6276: Arr<f64> = <Arr<f64>>::u();
        let mut n_6277: i64 = 0;
        let mut g1_6278: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6279: Arr<f64> = <Arr<f64>>::u();
        let mut bank_6280: Arr<f64> = <Arr<f64>>::u();
        let mut silver_6281: Arr<f64> = <Arr<f64>>::u();
        let mut sn2_6282: Arr<f64> = <Arr<f64>>::u();
        let mut slu_6283: Arr<f64> = <Arr<f64>>::u();
        let mut slg_6284: Arr<f64> = <Arr<f64>>::u();
        let mut ic1_6285: Arr<f64> = <Arr<f64>>::u();
        let mut ic2_6286: Arr<f64> = <Arr<f64>>::u();
        let mut icE_6287: Arr<f64> = <Arr<f64>>::u();
        let mut pile_6288: f64 = f64::NAN;
        let mut cs_6289: f64 = f64::NAN;
        let mut gs_6290: f64 = f64::NAN;
        let mut sl_6291: f64 = f64::NAN;
        let mut bg_6292: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wv_6293: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9146: f64 = f64::NAN;
        L_6272 = self.g_S_5821.r().d[11].get();
        ice_6273 = self.g_S_5821.r().d[14].get();
        sn_6274 = self.g_S_5821.r().d[12].get();
        wet_6275 = self.g_S_5821.r().d[16].get();
        n_6277 = 0;
        g1_6278 = self.f_mx_832(&self.g_P_5822.r().d[14].get(), &self.g_P_5822.r().d[1].get(), (wet_6275 * 0.14));
        g2_6279 = self.f_mx_832(&self.g_P_5822.r().d[15].get(), &self.g_P_5822.r().d[1].get(), (wet_6275 * 0.18));
        bank_6280 = self.f_mx_832(&self.g_P_5822.r().d[15].get(), &self.g_ik_5835.get(), 0.28);
        silver_6281 = self.f_mx_832(&self.g_P_5822.r().d[14].get(), &self.g_P_5822.r().d[13].get(), 0.38);
        sn2_6282 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[7].get(), 0.24);
        slu_6283 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[1].get(), 0.36);
        slg_6284 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[15].get(), 0.4);
        ic1_6285 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[3].get(), 0.38);
        ic2_6286 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[1].get(), 0.34);
        icE_6287 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.3 * self.g_wd_5829.get()));
        pile_6288 = self.g_S_5821.r().d[15].get();
        cs_6289 = m::max(self.g_w_5823.r().get(2), (self.g_w_5823.r().get(11) * 0.8));
        sl_6291 = self.g_S_5821.r().d[13].get();
        bg_6292 = self.g_S_5821.r().bg_.get();
        y_6267 = (31 + 1);;
        'l1: while (y_6267 < 64) {
            d_6271 = (((y_6267 - 31) as f64) / 32.0);;
            wf_6276 = self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_P_5822.r().d[1].get(), self.f_sm_830(d_6271, 0.0, 0.62));;
            if (y_6267 > 52) {
                wf_6276 = self.f_mx_832(&wf_6276, &self.g_P_5822.r().d[3].get(), 0.05);;
            }
            wv_6293 = self.f_mx_832(&wf_6276, &self.g_P_5822.r().d[1].get(), 0.45);;
            x_6266 = 0;; i_6268 = (y_6267 * 128);; i3_6269 = (i_6268 * 3);;
            'l2: while (x_6266 < 128) {
                if (l_g_GH_5799.get(i_6268) > L_6272) {
                    c_6270 = (if (l_g_TX_5801.get(i_6268) > 0.52) { g1_6278.clone() } else { g2_6279.clone() });;
                    if (l_g_GH_5799.get(i_6268) < (L_6272 + 0.9)) {
                        c_6270 = bank_6280.clone();;
                    }
                    if ((cs_6289 > 0.05) && (l_g_GH_5799.get(i_6268) > (L_6272 + 1.0))) {
                        gs_6290 = self.f_gust_897(((x_6266 as f64) + (((y_6267 - 50) as f64) * 1.6)), 0.6);;
                        if ((gs_6290 * cs_6289) > (0.42 + (0.3 * l_g_SC_5802.get(i_6268)))) {
                            c_6270 = silver_6281.clone();;
                        }
                    }
                    if ((sn_6274 > 0.01) && (l_g_SC_5802.get(i_6268) < (sn_6274 * 1.03))) {
                        c_6270 = (if ((l_g_SC_5802.get(i_6268) > ((sn_6274 * 1.03) - 0.08)) || ((l_g_SC_5802.get(i_6268) > 0.72) && (l_g_TX_5801.get(i_6268) > 0.5))) { sn2_6282.clone() } else { self.g_P_5822.r().d[2].get() });;
                    } else {
                        if ((sl_6291 > 0.01) && (l_g_SC_5802.get(i_6268) < (sl_6291 * 0.62))) {
                            c_6270 = (if (l_g_SC_5802.get(i_6268) > ((sl_6291 * 0.62) - 0.1)) { slg_6284.clone() } else { slu_6283.clone() });;
                        } else {
                            if ((pile_6288 > 0.0) && (l_g_HSH_5876.get(i_6268) < (pile_6288 * 0.2))) {
                                c_6270 = self.g_P_5822.r().d[2].get();;
                            }
                        }
                    }
                } else {
                    c_6270 = wf_6276.clone();;
                    if ((y_6267 > 38) && (l_g_TX_5801.get(i_6268) > 0.66)) {
                        c_6270 = wv_6293.clone();;
                    }
                    if (ice_6273 > l_g_IC_5800.get(i_6268)) {
                        d_2_9146 = (ice_6273 - l_g_IC_5800.get(i_6268));;
                        c_6270 = (if (d_2_9146 < 0.05) { icE_6287.clone() } else { (if ((sl_6291 > 0.4) && (sn_6274 < 0.4)) { (if (l_g_SC_5802.get(i_6268) < 0.42) { slu_6283.clone() } else { ic2_6286.clone() }) } else { (if (l_g_SC_5802.get(i_6268) < (sn_6274 * 0.62)) { self.g_P_5822.r().d[2].get() } else { (if (l_g_TX_5801.get(i_6268) > 0.52) { ic1_6285.clone() } else { ic2_6286.clone() }) }) }) });;
                    }
                }
                self.g_F_5769.r().set(i3_6269, c_6270.get(0));;
                self.g_F_5769.r().set((i3_6269 + 1), c_6270.get(1));;
                self.g_F_5769.r().set((i3_6269 + 2), c_6270.get(2));;
                x_6266 = x_6266 + 1; i_6268 = i_6268 + 1; i3_6269 = (i3_6269 + 3);;
            }
            y_6267 = y_6267 + 1;
        }
    }

    fn f_wet1_901(&self, x_6294: f64, y_6295: f64) -> i64 {
        let l_g_GH_5799 = self.g_GH_5799.sl();
        let l_g_IC_5800 = self.g_IC_5800.sl();
        let mut i_6296: i64 = 0;
        let mut x_2_9155: i64 = 0;
        let mut y_2_9156: i64 = 0;
        x_2_9155 = i64f(m::floor(x_6294));;
        y_2_9156 = i64f(m::floor(y_6295));;
        if ((((x_2_9155 < 0) || (y_2_9156 <= 31)) || (x_2_9155 >= 128)) || (y_2_9156 >= 64)) {
            return 0;
        }
        i_6296 = ((y_2_9156 * 128) + x_2_9155);
        return ({ let t0 = (l_g_GH_5799.get(i_6296) <= self.g_S_5821.r().d[11].get()); if t0 { (self.g_S_5821.r().d[14].get() <= l_g_IC_5800.get(i_6296)) } else { t0 } } as i64);
    }

    fn f_wq_902(&self, x_6297: f64, y_6298: f64, c_6299: &Arr<f64>, a_6300: f64) {
        if (self.f_wet1_901(x_6297, y_6298) != 0) {
            self.f_q_834(x_6297, y_6298, &c_6299, a_6300);
        }
    }

    fn f_wbar_903(&self, x_6301: f64, y_6302: f64, l_6303: f64, c_6304: &Arr<f64>, a_6305: f64) {
        let mut i_6306: i64 = 0;
        let mut x_2_9157: i64 = 0;
        x_2_9157 = i64f(m::round(x_6301));;
        i_6306 = 0;
        'l1: while ((i_6306 as f64) < l_6303) {
            self.f_wq_902(((x_2_9157 + i_6306) as f64), y_6302, &c_6304, a_6305);
            i_6306 = i_6306 + 1;
        }
    }

    fn f_waves_906(&self, a_6323: f64) {
        let mut i_6324: i64 = 0;
        let mut u_6325: f64 = f64::NAN;
        let mut l_6326: i64 = 0;
        let mut x_6327: i64 = 0;
        let mut y_6328: i64 = 0;
        let mut h_6329: f64 = f64::NAN;
        let mut j_6330: i64 = 0;
        let mut k_6331: i64 = 0;
        let mut m_6332: i64 = 0;
        let mut dkc_6333: Arr<f64> = <Arr<f64>>::u();
        let mut md_6334: Arr<f64> = <Arr<f64>>::u();
        let mut li_6335: Arr<f64> = <Arr<f64>>::u();
        dkc_6333 = self.f_mx_832(&self.g_P_5822.r().d[1].get(), &self.g_ik_5835.get(), 0.3);
        md_6334 = self.f_mx_832(&self.g_P_5822.r().d[1].get(), &self.g_P_5822.r().d[3].get(), 0.3);
        li_6335 = self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_foam_5836.get(), 0.3);
        i_6324 = 0;;
        'l1: while (i_6324 < 7) {
            'c1: {
                u_6325 = (((self.g_S_5821.r().d[22].get() * 0.04) + ((i_6324 as f64) * 0.311)) % 1.0);;
                l_6326 = i64f(m::floor(((self.g_S_5821.r().d[22].get() * 0.04) + ((i_6324 as f64) * 0.311))));;
                y_6328 = (37 + ((i_6324 * 5) % 17));;
                x_6327 = i64f(m::round((-16.0 + (u_6325 * 156.0))));;
                h_6329 = (((a_6323 * (1.6 + (((y_6328 - 33) as f64) * 0.3))) * m::min(1.0, (5.0 * m::sin((u_6325 * 3.141592653589793))))) * (0.75 + (0.25 * m::sin((((self.g_t_5825.get() * 0.9) + ((i_6324 * 2) as f64)) + (l_6326 as f64))))));;
                if (h_6329 < 1.4) {
                    break 'c1;
                }
                j_6330 = (-13);;
                'l2: while (j_6330 <= 3) {
                    k_6331 = i64f(m::round((if (j_6330 <= 0) { (h_6329 * m::pow((1.0 + ((j_6330 as f64) / 14.0)), 1.5)) } else { (h_6329 * (1.0 - ((j_6330 as f64) / 4.0))) })));;
                    m_6332 = 0;;
                    'l3: while (m_6332 < k_6331) {
                        self.f_wq_902(((x_6327 + j_6330) as f64), ((y_6328 - m_6332) as f64), &(if (j_6330 > 0) { (if (m_6332 == (k_6331 - 1)) { self.g_foam_5836.get() } else { dkc_6333.clone() }) } else { (if (m_6332 >= (k_6331 - (if (j_6330 > (-5)) { 2 } else { 1 }))) { (if (j_6330 > (-6)) { self.g_foam_5836.get() } else { li_6335.clone() }) } else { (if (j_6330 > (-3)) { dkc_6333.clone() } else { md_6334.clone() }) }) }), f64::NAN);
                        m_6332 = m_6332 + 1;
                    }
                    j_6330 = j_6330 + 1;
                }
                self.f_wq_902(((x_6327 + 2) as f64), ((y_6328 as f64) - h_6329), &self.g_foam_5836.get(), f64::NAN);
                self.f_wq_902(((x_6327 + 3) as f64), (((y_6328 as f64) - h_6329) + 1.0), &self.g_foam_5836.get(), f64::NAN);
                if (((l_6326 + i_6324) % 2) != 0) {
                    self.f_wq_902(((x_6327 - 1) as f64), (((y_6328 as f64) - h_6329) - 1.0), &self.g_foam_5836.get(), f64::NAN);
                }
                self.f_wbar_903(((x_6327 - 11) as f64), ((y_6328 + 1) as f64), 7.0, &self.g_foam_5836.get(), 0.55);
                self.f_wbar_903(((x_6327 - 2) as f64), ((y_6328 + 1) as f64), 5.0, &dkc_6333, 0.6);
            }
            i_6324 = i_6324 + 1;
        }
    }

    fn f_ring_904(&self, x_6307: f64, y_6308: f64, v_6309: f64, c_6310: &Arr<f64>, a_6311: f64) {
        let mut j_6312: i64 = 0;
        j_6312 = 0;
        'l1: while (j_6312 < 18) {
            self.f_wq_902((x_6307 + (m::cos(((j_6312 as f64) * 0.349)) * v_6309)), (y_6308 + ((m::sin(((j_6312 as f64) * 0.349)) * v_6309) * 0.34)), &c_6310, a_6311);
            j_6312 = j_6312 + 1;
        }
    }

    fn f_water_905(&self) {
        let mut i_6313: i64 = 0;
        let mut x_6314: i64 = 0;
        let mut y_6315: i64 = 0;
        let mut u_6316: f64 = f64::NAN;
        let mut l_6317: f64 = f64::NAN;
        let mut v_6318: f64 = f64::NAN;
        let mut a_6319: f64 = f64::NAN;
        let mut chop_6320: f64 = f64::NAN;
        let mut hl_6321: Arr<f64> = <Arr<f64>>::u();
        let mut p_6322: f64 = f64::NAN;
        let mut x_2_9158: f64 = f64::NAN;
        let mut x_3_9159: i64 = 0;
        let mut x_4_9160: f64 = f64::NAN;
        let mut x_5_9161: i64 = 0;
        let mut y_3_9163: i64 = 0;
        let mut y_4_9164: i64 = 0;
        let mut y_5_9165: i64 = 0;
        let mut y_6_9166: i64 = 0;
        let mut y_7_9167: f64 = f64::NAN;
        let mut y_8_9168: i64 = 0;
        let mut l_3_9170: f64 = f64::NAN;
        let mut l_4_9171: f64 = f64::NAN;
        let mut l_5_9172: i64 = 0;
        let mut l_6_9173: i64 = 0;
        let mut i_3_9175: i64 = 0;
        let mut i_4_9176: i64 = 0;
        let mut i_5_9177: i64 = 0;
        let mut i_6_9178: i64 = 0;
        let mut i_7_9179: i64 = 0;
        let mut v_3_9181: i64 = 0;
        let mut a_2_9182: f64 = f64::NAN;
        let mut u_3_9184: f64 = f64::NAN;
        let mut u_4_9185: f64 = f64::NAN;
        let mut p_3_9187: Arr<f64> = <Arr<f64>>::u();
        chop_6320 = self.f_by_871(&Arr::<f64>::of(vec![0.1, 0.15, 0.8, 0.12, 0.0, 0.2, 0.3, 0.35, 0.25, 0.1, 0.02, 1.0]));
        hl_6321 = self.f_mx_832(&self.g_foam_5836.get(), &self.g_P_5822.r().d[3].get(), 0.45);
        x_6314 = 0;;
        'l1: while (x_6314 < 128) {
            self.f_wbar_903((x_6314 as f64), ((31 + 2) as f64), 1.0, &self.g_S_5821.r().farR_.get(), 0.5);
            if (self.g_HL1_5796.get(x_6314) < 28.0) {
                self.f_wbar_903((x_6314 as f64), ((31 + 3) as f64), 1.0, &self.g_P_5822.r().d[10].get(), 0.4);
            }
            x_6314 = x_6314 + 1;
        }
        if (self.g_sunV_5832.get() > 0.04) {
            y_6315 = (31 + 2);;
            'l2: while (y_6315 < 57) {
                l_6317 = ((5.0 + (((y_6315 - 32) as f64) * 0.55)) + (2.4 * m::sin((((y_6315 as f64) * 2.1) + (self.g_t_5825.get() * 1.4)))));;
                self.f_wbar_903(((self.g_S_5821.r().d[6].get() + (i64f(m::round((1.3 * m::sin((((y_6315 as f64) * 0.9) + self.g_t_5825.get()))))) as f64)) - (l_6317 / 2.0)), (y_6315 as f64), l_6317, &self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), 0.35), ((0.95 - (0.022 * ((y_6315 - 32) as f64))) * m::min(1.0, (self.g_sunV_5832.get() * 1.1))));
                y_6315 = y_6315 + 1;
            }
        }
        if (self.g_sunD_5843.get() > 0.05) {
            y_3_9163 = (31 + 2);;
            'l3: while (y_3_9163 < 54) {
                i_6313 = 0;;
                'l4: while (i_6313 < 3) {
                    l_3_9170 = (3.0 + (3.0 * m::sin(((((y_3_9163 as f64) * 1.7) + ((i_6313 as f64) * 2.4)) + (self.g_t_5825.get() * 1.3)))));;
                    if (l_3_9170 > 1.5) {
                        self.f_wbar_903(((((85 + ((i_6313 - 1) * 9)) as f64) + (4.0 * m::sin((((y_3_9163 as f64) * 3.1) + (i_6313 as f64))))) - (l_3_9170 / 2.0)), (y_3_9163 as f64), l_3_9170, &self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 255.0, 240.0]), 0.5), ((0.6 * self.g_sunD_5843.get()) * m::min(1.0, (l_3_9170 - 1.5))));
                    }
                    i_6313 = i_6313 + 1;
                }
                y_3_9163 = (y_3_9163 + 2);;
            }
        }
        if (self.g_moonV_5833.get() > 0.04) {
            y_4_9164 = (31 + 2);;
            'l5: while (y_4_9164 < 57) {
                l_4_9171 = ((30.0 - (((y_4_9164 - 32) as f64) * 0.5)) + (6.0 * m::sin((((y_4_9164 as f64) * 2.1) + (self.g_t_5825.get() * 1.2)))));;
                if ((y_4_9164 % 3) == 2) {
                    l_4_9171 = (l_4_9171 * 0.3);;
                    i_3_9175 = (-1);;
                    'l6: while (i_3_9175 < 2) {
                        if (m::sin(((((y_4_9164 as f64) * 5.3) + (i_3_9175 as f64)) + (self.g_t_5825.get() * 0.9))) > 0.0) {
                            self.f_wbar_903((84.0 + ((i_3_9175 as f64) * (15.0 + (3.0 * m::sin((y_4_9164 as f64)))))), (y_4_9164 as f64), 3.0, &self.g_P_5822.r().d[9].get(), (0.6 * self.g_moonV_5833.get()));
                        }
                        i_3_9175 = (i_3_9175 + 2);;
                    }
                }
                self.f_wbar_903((((84 + i64f(m::round((1.6 * m::sin((((y_4_9164 as f64) * 0.9) + self.g_t_5825.get())))))) as f64) - (l_4_9171 / 2.0)), (y_4_9164 as f64), l_4_9171, &self.f_mx_832(&self.g_P_5822.r().d[9].get(), &self.g_P_5822.r().d[3].get(), 0.12), (0.8 * m::min(1.0, (self.g_moonV_5833.get() * 1.2))));
                y_4_9164 = y_4_9164 + 1;
            }
        }
        i_4_9176 = 0;;
        'l7: while (i_4_9176 < 12) {
            v_6318 = (0.8 + (5.0 * chop_6320));;
            y_5_9165 = (34 + ((i_4_9176 * 7) % 21));;
            x_2_9158 = (self.f_mod_833(((self.f_hs_831((i_4_9176 as f64)) * 150.0) + ((self.g_S_5821.r().d[22].get() * (0.6 + (0.5 * self.f_hs_831(((i_4_9176 * 3) as f64))))) * (0.4 + (((y_5_9165 - 31) as f64) / 24.0)))), 150.0) - 14.0);;
            self.f_wbar_903(x_2_9158, (y_5_9165 as f64), (4.0 + ((self.f_hs_831(((i_4_9176 * 5) as f64)) * ((y_5_9165 - 26) as f64)) * 0.4)), &hl_6321, (if ((y_5_9165 > 53) && (x_2_9158 < 52.0)) { 0.35 } else { (0.65 * (1.0 - (0.7 * self.g_w_5823.r().get(4)))) }));
            i_4_9176 = i_4_9176 + 1;
        }
        if (self.g_w_5823.r().get(2) > 0.05) {
            y_6_9166 = 35;;
            'l8: while (y_6_9166 < 54) {
                x_3_9159 = 0;;
                'l9: while (x_3_9159 < 128) {
                    if ((self.f_gust_897(((x_3_9159 as f64) + ((y_6_9166 as f64) * 1.5)), 0.3) > 0.72) && (((x_3_9159 + (y_6_9166 * 3)) % 7) < 5)) {
                        self.f_wq_902((x_3_9159 as f64), (y_6_9166 as f64), &self.g_P_5822.r().d[1].get(), (0.55 * self.g_w_5823.r().get(2)));
                    }
                    x_3_9159 = (x_3_9159 + 1);;
                }
                y_6_9166 = (y_6_9166 + 2);;
            }
        }
        if (chop_6320 > 0.76) {
            self.f_waves_906(((chop_6320 - 0.7) / 0.3));
        }
        a_6319 = m::max(m::max(self.g_r_5824.r().get(5), (self.g_r_5824.r().get(11) * 0.6)), (self.g_r_5824.r().get(8) * 0.35));;
        i_5_9177 = 0;;
        'l10: while ((i_5_9177 as f64) < (a_6319 * 18.0)) {
            u_6316 = (((self.g_t_5825.get() * 0.9) + ((i_5_9177 as f64) * 0.618)) % 1.0);;
            l_5_9172 = i64f(m::floor(((self.g_t_5825.get() * 0.9) + ((i_5_9177 as f64) * 0.618))));;
            y_7_9167 = (34.0 + (self.f_hs_831((((i_5_9177 as f64) * 3.77) + ((l_5_9172 as f64) * 5.13))) * 24.0));;
            x_4_9160 = (self.f_hs_831((((i_5_9177 as f64) * 7.31) + ((l_5_9172 as f64) * 2.17))) * 124.0);;
            self.f_ring_904(x_4_9160, y_7_9167, (0.8 + ((u_6316 * (y_7_9167 - 28.0)) * 0.2)), &self.g_foam_5836.get(), ((0.85 * (1.0 - u_6316)) * (if ((y_7_9167 > 53.0) && (x_4_9160 < 52.0)) { 0.5 } else { 1.0 })));
            i_5_9177 = i_5_9177 + 1;
        }
        a_2_9182 = self.g_r_5824.r().get(6);;
        i_6_9178 = 0;;
        'l11: while ((i_6_9178 as f64) < (a_2_9182 * 40.0)) {
            'c11: {
                u_3_9184 = (((self.g_t_5825.get() * 1.7) + ((i_6_9178 as f64) * 0.618)) % 1.0);;
                l_6_9173 = i64f(m::floor(((self.g_t_5825.get() * 1.7) + ((i_6_9178 as f64) * 0.618))));;
                if (u_3_9184 > 0.7) {
                    break 'c11;
                }
                x_5_9161 = i64f(m::round((self.f_hs_831((((i_6_9178 as f64) * 7.31) + ((l_6_9173 as f64) * 2.17))) * 126.0)));;
                y_8_9168 = i64f(m::round((35.0 + (self.f_hs_831((((i_6_9178 as f64) * 3.77) + ((l_6_9173 as f64) * 5.13))) * 27.0))));;
                if !(self.f_wet1_901((x_5_9161 as f64), (y_8_9168 as f64)) != 0) {
                    break 'c11;
                }
                v_3_9181 = (if (u_3_9184 < 0.35) { 1 } else { 2 });;
                p_6322 = (if ((y_8_9168 > 53) && (x_5_9161 < 52)) { 0.45 } else { 0.85 });;
                self.f_q_834(((x_5_9161 - v_3_9181) as f64), ((y_8_9168 - v_3_9181) as f64), &self.g_foam_5836.get(), p_6322);
                self.f_q_834(((x_5_9161 + v_3_9181) as f64), ((y_8_9168 - v_3_9181) as f64), &self.g_foam_5836.get(), p_6322);
                if (y_8_9168 > 44) {
                    self.f_q_834((x_5_9161 as f64), (((y_8_9168 - v_3_9181) - 1) as f64), &self.g_foam_5836.get(), (p_6322 * 0.8));
                }
                self.f_bar_835(((x_5_9161 - 1) as f64), (y_8_9168 as f64), 3, 1.0, &self.g_foam_5836.get(), (p_6322 * 0.7));
            }
            i_6_9178 = i_6_9178 + 1;
        }
        i_7_9179 = 0;;
        'l12: while (i_7_9179 < self.g_S_5821.r().rg_.r().len()) {
            'c12: {
                p_3_9187 = self.g_S_5821.r().rg_.r().get(i_7_9179);;
                {  let t0 = p_3_9187.get(2); let t1 = (t0 + self.g_dt_5826.get()); p_3_9187.set(2, t1);  };
                if (p_3_9187.get(2) > p_3_9187.get(3)) {
                    let _ = self.g_S_5821.r().rg_.r().splice(({ let o_ = i_7_9179; i_7_9179 = o_ - 1; o_ } as f64), 1.0, vec![]);
                    break 'c12;
                }
                u_4_9185 = (p_3_9187.get(2) / p_3_9187.get(3));;
                self.f_ring_904(p_3_9187.get(0), p_3_9187.get(1), (1.0 + (u_4_9185 * p_3_9187.get(4))), &self.g_foam_5836.get(), (0.9 * (1.0 - u_4_9185)));
            }
            i_7_9179 = i_7_9179 + 1;
        }
    }

    fn f_veil_942(&self, y0_6684: i64, y1_6685: i64, a_6686: f64, c_6687: &Arr<f64>) {
        let mut y_6688: i64 = 0;
        let mut x_6689: i64 = 0;
        let mut i_6690: i64 = 0;
        let mut v_6691: f64 = f64::NAN;
        if (a_6686 < 0.02) {
            return;
        }
        y_6688 = y0_6684;
        'l1: while (y_6688 < y1_6685) {
            x_6689 = 0;
            i_6690 = ((y_6688 * 128) * 3);
            v_6691 = ((a_6686 * m::min(1.0, ((((y_6688 - y0_6684) + 1) as f64) / 5.0))) * m::min(1.0, (((y1_6685 - y_6688) as f64) / 4.0)));
            'l2: while (x_6689 < 128) {
                { let t0 = self.g_F_5769.get(); let t1 = i_6690; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6687.get(0) - (self.g_F_5769.r().geti(i_6690) as f64)) * v_6691)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5769.get(); let t5 = (i_6690 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6687.get(1) - (self.g_F_5769.r().geti((i_6690 + 1)) as f64)) * v_6691)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5769.get(); let t9 = (i_6690 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6687.get(2) - (self.g_F_5769.r().geti((i_6690 + 2)) as f64)) * v_6691)); t8.set(t9, t11);  };
                x_6689 = x_6689 + 1; i_6690 = (i_6690 + 3);;
            }
            y_6688 = y_6688 + 1;
        }
    }

    fn f_float_928(&self, g_6582: &R<S12>) -> f64 {
        let l_g_IC_5800 = self.g_IC_5800.sl();
        let l_g_GH_5799 = self.g_GH_5799.sl();
        let mut x_6583: f64 = f64::NAN;
        let mut y_6584: f64 = f64::NAN;
        let mut i_6585: f64 = f64::NAN;
        x_6583 = self.f_clamp_828((i64f(m::round(g_6582.x_.get())) as f64), 0.0, ((128 - 1) as f64));
        y_6584 = self.f_clamp_828((i64f(m::round(g_6582.y_.get())) as f64), 0.0, ((64 - 1) as f64));
        i_6585 = ((y_6584 * 128.0) + x_6583);
        return (if (self.g_S_5821.r().d[14].get() > l_g_IC_5800.getf(i_6585)) { 0.0 } else { self.f_sm_830((self.g_S_5821.r().d[11].get() - l_g_GH_5799.getf(i_6585)), 0.2, 2.6) });
    }

    fn f_newGoose_927(&self, id_6579: Sym, e_6580: &R<S29>) -> R<S12> {
        let mut g_6581: R<S12> = <R<S12>>::u();
        g_6581 = { let t0: f64 = e_6580.x_.get(); let t1: f64 = e_6580.y_.get(); let t2: f64 = e_6580.f_.get(); let t3: f64 = 0.0; let t4: f64 = e_6580.f_.get(); let t5: f64 = 0.0; let t6: f64 = 0.0; let t7: f64 = 0.0; let t8: f64 = 0.0; let t9: Arr<f64> = <Arr<f64>>::u(); let t10: f64 = 0.0; let t11: f64 = 0.0; let t12: f64 = 0.0; let t13: f64 = 0.0; let t14: f64 = 0.0; let t15: R<S29> = e_6580.clone(); let t16: R<S31> = <R<S31>>::u(); let t17: f64 = (3.0 + (if (e_6580.act_.get() == Sym(78)) { 1e-9 } else { (6.0 * self.f_hs_831(e_6580.n_.get())) })); let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 0.0; let t21: f64 = 0.0; let t22: f64 = 1.0; let t23: f64 = (self.f_hs_831(e_6580.n_.get()) * 3.0); let t24: f64 = 0.0; let t25: f64 = 0.0; R::new(S12 { x_: Cell::new(t0), y_: Cell::new(t1), f_: Cell::new(t2), tn_: Cell::new(t3), tf_: Cell::new(t4), vx_: Cell::new(t5), vy_: Cell::new(t6), ph_: Cell::new(t7), mv_: Cell::new(t8), z_: JC::new(t9), fo_: Cell::new(t10), s_: Cell::new(t11), wp_: Cell::new(t12), cy_: Cell::new(t13), bob_: Cell::new(t14), e_: JC::new(t15), fly_: JC::new(t16), rest_: Cell::new(t17), one_: Cell::new(t18), sb_: Cell::new(t19), hx_: Cell::new(t20), hy_: Cell::new(t21), at_: Cell::new(t22), pu_: Cell::new(t23), stp_: Cell::new(t24), hv_: Cell::new(t25), cy0_: Cell::new(f64::NAN) }) };
        {  let t26 = self.f_float_928(&g_6581); g_6581.fo_.set(t26); };
        return g_6581.clone();
    }

    fn f_splash_929(&self, x_6586: f64, y_6587: f64, k_6588: f64) {
        let _ = self.g_S_5821.r().sp_.r().push(Arr::<f64>::of(vec![x_6586, y_6587, 0.0, k_6588]));
        let _ = self.g_S_5821.r().rg_.r().push(Arr::<f64>::of(vec![x_6586, (y_6587 + 1.0), 0.0, 2.6, (13.0 * k_6588)]));
        let _ = self.g_S_5821.r().rg_.r().push(Arr::<f64>::of(vec![x_6586, (y_6587 + 1.0), (-0.4), 2.8, (9.0 * k_6588)]));
    }

    fn f_takeoff_935(&self, g_6626: &R<S12>, hang_6627: i64) {
        let mut f_6628: f64 = f64::NAN;
        let mut x_6629: f64 = f64::NAN;
        let mut y_6630: f64 = f64::NAN;
        f_6628 = g_6626.f_.get();
        x_6629 = g_6626.x_.get();
        y_6630 = g_6626.y_.get();
        g_6626.fly_.set((if (hang_6627 != 0) { R::new(S31 { m_: Cell::new(Sym(149)), k_: Cell::new(0.0), u_: Cell::new(1e-9), d_: Cell::new(3.4), to_: Cell::new(<[f64; 4]>::u()), p_: JC::new(Arr::<[f64; 2]>::of(vec![[x_6629, (y_6630 - 4.0)], [(x_6629 + (f_6628 * 16.0)), (y_6630 - 7.0)], [((if (f_6628 > 0.0) { 108 } else { 60 }) as f64), 26.0], [84.0, 18.0]])) }) } else { R::new(S31 { m_: Cell::new(Sym(150)), k_: Cell::new(0.0), u_: Cell::new(1e-9), d_: Cell::new(4.4), to_: Cell::new(<[f64; 4]>::u()), p_: JC::new(Arr::<[f64; 2]>::of(vec![[x_6629, (y_6630 - 3.0)], [(x_6629 + 20.0), (y_6630 - 6.0)], [66.0, 14.0], [92.0, 12.0]])) }) }));;
        g_6626.at_.set(0.0);;
        { let t0 = self.g_S_5821.get(); let t1 = t0.d[26].get(); let n_ = t1 + 1.0; t0.d[26].set(n_);  };
        g_6626.cy0_.set(0.0);;
        self.f_splash_929(x_6629, y_6630, (if (g_6626.fo_.get() > 0.5) { 0.5 } else { 0.0 }));
    }

    fn f_settle_934(&self, g_6619: &R<S12>, pz_6620: &Arr<f64>, sp_6621: f64) {
        let mut i_6622: i64 = 0;
        let mut k_6623: f64 = f64::NAN;
        let mut bk_6624: bool = false;
        let mut was_6625: bool = false;
        if !g_6619.z_.get().some() {
            {  let t0 = pz_6620.slice(f64::NAN, f64::NAN); g_6619.z_.set(t0); };
            g_6619.hv_.set(0.0);;
            return;
        }
        if tr(self.g_S_5821.r().d[29].get()) {
            g_6619.z_.set(pz_6620.clone());;
            return;
        }
        k_6623 = (1.0 - m::exp(((-self.g_dt_5826.get()) * sp_6621)));;
        i_6622 = 0;;
        'l1: while (i_6622 < 10) {
            if (i_6622 != 8) {
                { let t1 = g_6619.z_.get(); let t2 = i_6622; let t3 = t1.get(t2); let t4 = (t3 + ((pz_6620.get(i_6622) - g_6619.z_.r().get(i_6622)) * k_6623)); t1.set(t2, t4);  };
            }
            i_6622 = i_6622 + 1;
        }
        if !same(pz_6620.get(8), g_6619.z_.r().get(8)) {
            {  let t5 = g_6619.hv_.get(); let t6 = (t5 + self.g_dt_5826.get()); g_6619.hv_.set(t6);  };
            bk_6624 = ((pz_6620.get(8) == 3.0) || (pz_6620.get(8) == 5.0));
            was_6625 = ((g_6619.z_.r().get(8) == 3.0) || (g_6619.z_.r().get(8) == 5.0));
            if (((bk_6624 != was_6625) && (g_6619.z_.r().get(8) != 4.0)) && (pz_6620.get(8) != 4.0)) {
                if (g_6619.hv_.get() > 0.12) {
                    g_6619.z_.r().set(8, 4.0);;
                    g_6619.hv_.set(0.0);;
                }
            } else {
                if (g_6619.hv_.get() > 0.14) {
                    g_6619.z_.r().set(8, pz_6620.get(8));;
                    g_6619.hv_.set(0.0);;
                }
            }
        } else {
            g_6619.hv_.set(0.0);;
        }
    }

    fn f_skid_938(&self, g_6652: &R<S12>, F1_6653: &R<S31>) {
        let mut u_6654: f64 = f64::NAN;
        let mut T_6655: [f64; 4] = <[f64; 4]>::u();
        let mut ice_6656: f64 = f64::NAN;
        let mut up_6657: f64 = f64::NAN;
        u_6654 = m::min(1.0, F1_6653.u_.get());
        T_6655 = F1_6653.to_.get();
        ice_6656 = self.g_S_5821.r().tr_.r().ice_.get();
        up_6657 = (1.0 - self.f_sm_830(u_6654, 0.35, 0.75));
        {  let t0 = self.f_lerp_829(T_6655[0], T_6655[1], (1.0 - ((1.0 - u_6654) * (1.0 - u_6654)))); g_6652.x_.set(t0); };
        {  let t1 = ((g_6652.y_.get() + 0.5) - (self.f_lerp_829(3.6, (if tr(ice_6656) { 3.9 } else { 2.1 }), u_6654) * g_6652.s_.get())); g_6652.cy_.set(t1); };
        self.g_S_5821.r().tr_.r().b_.set(g_6652.x_.get());;
        {  let t2 = g_6652.wp_.get(); let t3 = (t2 + (self.g_dt_5826.get() * ((if (u_6654 < 0.35) { 13 } else { 5 }) as f64))); g_6652.wp_.set(t3);  };
        {  let t4 = g_6652.fo_.get(); let t5 = (t4 + self.f_clamp_828((self.f_float_928(&g_6652) - g_6652.fo_.get()), (-self.g_dt_5826.get()), self.g_dt_5826.get())); g_6652.fo_.set(t5);  };
        self.f_settle_934(&g_6652, &Arr::<f64>::of(vec![self.f_lerp_829(0.6, 0.0, self.f_sm_830(u_6654, 0.3, 0.9)), ((if tr(ice_6656) { 1 } else { 0 }) as f64), 9.0, 3.4, 10.0, 7.4, 0.0, (up_6657 * (if tr(ice_6656) { (0.6 + (0.4 * m::sin((self.g_t_5825.get() * 7.0)))) } else { 1.0 })), 0.0, (if (u_6654 < 0.8) { (1.0 - self.f_sm_830(u_6654, 0.4, 0.8)) } else { 0.0 })]), 8.0);
        if (((u_6654 < 0.6) && !tr(ice_6656)) && (self.rng.next() < (self.g_dt_5826.get() * 7.0))) {
            let _ = self.g_S_5821.r().sp_.r().push(Arr::<f64>::of(vec![(g_6652.x_.get() - (g_6652.f_.get() * 3.0)), (g_6652.y_.get() + 1.0), 0.0, (0.42 * (1.0 - (0.6 * u_6654)))]));
        }
        if (u_6654 >= 1.0) {
            g_6652.fly_.set(<R<S31>>::u());;
            g_6652.vx_.set((g_6652.f_.get() * 1.5));;
            g_6652.vy_.set(0.0);;
            {  let t6 = (5.5 + (3.0 * self.f_hs_831((i64f(m::floor(self.g_t_5825.get())) as f64)))); g_6652.rest_.set(t6); };
            g_6652.at_.set(0.0);;
            g_6652.bob_.set(0.0);;
            if tr(ice_6656) {
                g_6652.fo_.set(0.0);;
            }
        }
    }

    fn f_turn_933(&self, g_6617: &R<S12>, f_6618: f64) {
        if ((!same(f_6618, g_6617.tf_.get()) && (g_6617.tn_.get() <= 0.0)) && (self.g_S_5821.r().d[27].get() <= 0.0)) {
            g_6617.tf_.set(f_6618);;
            g_6617.tn_.set(0.5);;
            self.g_S_5821.r().d[27].set(0.3);;
        }
        if (g_6617.tn_.get() > 0.0) {
            {  let t0 = g_6617.tn_.get(); let t1 = (t0 - self.g_dt_5826.get()); g_6617.tn_.set(t1);  };
            if (g_6617.tn_.get() <= 0.25) {
                g_6617.f_.set(g_6617.tf_.get());;
            }
            if (g_6617.tn_.get() < 0.0) {
                g_6617.tn_.set(0.0);;
            }
        }
    }

    fn f_come_936(&self, g_6631: &R<S12>, gx_6632: f64, gy_6633: f64, x_6634: f64, y_6635: f64, f_6636: f64) -> R<S31> {
        let mut a_6637: f64 = f64::NAN;
        a_6637 = (gx_6632 - (f_6636 * 28.0));
        return R::new(S31 { m_: Cell::new(Sym(153)), k_: Cell::new(0.0), u_: Cell::new(1e-9), d_: Cell::new((if (f_6636 > 0.0) { 2.1 } else { 3.2 })), to_: Cell::new([a_6637, gx_6632, gy_6633, f_6636]), p_: JC::new(Arr::<[f64; 2]>::of(vec![[x_6634, y_6635], (if (f_6636 > 0.0) { [(x_6634 + 5.0), (y_6635 + 7.0)] } else { [(x_6634 - 14.0), (y_6635 - 1.0)] }), [(a_6637 - (f_6636 * 12.0)), (gy_6633 - 6.0)], [a_6637, (gy_6633 - 3.0)]])) });
    }

    fn f_bez_925(&self, p_6570: &Arr<[f64; 2]>, u_6571: f64) -> [f64; 2] {
        let mut v_6572: f64 = f64::NAN;
        let mut a_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut c_6575: f64 = f64::NAN;
        let mut d_6576: f64 = f64::NAN;
        v_6572 = (1.0 - u_6571);
        a_6573 = ((v_6572 * v_6572) * v_6572);
        b_6574 = (((3.0 * v_6572) * v_6572) * u_6571);
        c_6575 = (((3.0 * v_6572) * u_6571) * u_6571);
        d_6576 = ((u_6571 * u_6571) * u_6571);
        return [((((a_6573 * p_6570.at(0)[0]) + (b_6574 * p_6570.at(1)[0])) + (c_6575 * p_6570.at(2)[0])) + (d_6576 * p_6570.at(3)[0])), ((((a_6573 * p_6570.at(0)[1]) + (b_6574 * p_6570.at(1)[1])) + (c_6575 * p_6570.at(2)[1])) + (d_6576 * p_6570.at(3)[1]))];
    }

    fn f_gs_926(&self, y_6577: f64, id_6578: Sym) -> f64 {
        return (self.f_clamp_828(((y_6577 - 31.0) / 30.0), 0.42, 1.05) * self.g_GS_5815.dg(id_6578).z_.get());
    }

    fn f_flight_937(&self, id_6638: Sym, g_6639: &R<S12>, e_6640: &R<S29>) {
        let mut F1_6641: R<S31> = <R<S31>>::u();
        let mut u_6642: f64 = f64::NAN;
        let mut a_6643: f64 = f64::NAN;
        let mut b_6644: f64 = f64::NAN;
        let mut pz_6645: Arr<f64> = <Arr<f64>>::u();
        let mut k_6646: f64 = f64::NAN;
        let mut vx_6647: f64 = f64::NAN;
        let mut vy_6648: f64 = f64::NAN;
        let mut gx_6649: f64 = f64::NAN;
        let mut gy_6650: f64 = f64::NAN;
        let mut foul_6651: bool = false;
        let mut a_2_9292: [f64; 2] = <[f64; 2]>::u();
        let mut k_2_9293: f64 = f64::NAN;
        let mut k_3_9294: [f64; 4] = <[f64; 4]>::u();
        let mut k_4_9295: f64 = f64::NAN;
        F1_6641 = g_6639.fly_.get();
        gx_6649 = e_6640.x_.get();
        gy_6650 = e_6640.y_.get();
        foul_6651 = ((((self.g_pg_5827.get() >= 5.0) && (self.g_pg_5827.get() != 9.0)) && (F1_6641.m_.get() != Sym(151))) && (F1_6641.m_.get() != Sym(152)));
        {  let t0 = F1_6641.u_.get(); let t1 = (t0 + ((self.g_dt_5826.get() / F1_6641.d_.get()) * (if (foul_6651 && (F1_6641.m_.get() != Sym(153))) { 1.45 } else { 1.0 }))); F1_6641.u_.set(t1);  };
        g_6639.mv_.set(0.0);;
        g_6639.bob_.set(0.0);;
        if (((gx_6649 < 34.0) || (gx_6649 > 50.0)) || (gy_6650 > 54.0)) {
            gx_6649 = 40.0;;
            gy_6650 = 52.0;;
        }
        if (F1_6641.m_.get() == Sym(151)) {
            self.f_skid_938(&g_6639, &F1_6641);
            return;
        }
        if (F1_6641.m_.get() == Sym(152)) {
            a_6643 = ((84.0 + (5.0 * m::sin((self.g_t_5825.get() * 0.43)))) + (2.0 * m::sin((self.g_t_5825.get() * 1.1))));;
            b_6644 = (18.0 + (2.4 * m::sin(((self.g_t_5825.get() * 0.7) + 1.0))));;
            {  let t2 = g_6639.x_.get(); let t3 = (t2 + self.f_clamp_828((a_6643 - g_6639.x_.get()), (-9.0 * self.g_dt_5826.get()), (9.0 * self.g_dt_5826.get()))); g_6639.x_.set(t3);  };
            {  let t4 = g_6639.cy_.get(); let t5 = (t4 + self.f_clamp_828((b_6644 - g_6639.cy_.get()), (-7.0 * self.g_dt_5826.get()), (7.0 * self.g_dt_5826.get()))); g_6639.cy_.set(t5);  };
            self.f_turn_933(&g_6639, -1.0);
            k_6646 = (0.9 + (0.35 * m::sin((self.g_t_5825.get() * 0.9))));;
            {  let t6 = g_6639.wp_.get(); let t7 = (t6 + ((self.g_dt_5826.get() * 12.0) * k_6646)); g_6639.wp_.set(t7);  };
            self.f_settle_934(&g_6639, &Arr::<f64>::of(vec![(0.12 + (0.05 * m::sin((self.g_t_5825.get() * 1.3)))), 0.0, 10.0, 1.6, 13.2, 2.4, 0.0, 1.0, 0.0, 0.0]), 5.0);
            if ((e_6640.act_.get() != Sym(74)) && (self.g_S_5821.r().d[1].get() > 1.0)) {
                {  let t8 = self.f_come_936(&g_6639, gx_6649, gy_6650, g_6639.x_.get(), g_6639.cy_.get(), -1.0); g_6639.fly_.set(t8); };
            }
            return;
        }
        k_2_9293 = (if ((F1_6641.m_.get() == Sym(150)) || (F1_6641.m_.get() == Sym(149))) { m::pow(m::min(1.0, F1_6641.u_.get()), 1.35) } else { m::min(1.0, F1_6641.u_.get()) });;
        a_2_9292 = self.f_bez_925(&F1_6641.p_.get(), k_2_9293);;
        vx_6647 = (a_2_9292[0] - g_6639.x_.get());;
        vy_6648 = (a_2_9292[1] - g_6639.cy_.get());;
        if ((F1_6641.u_.get() < ((self.g_dt_5826.get() / F1_6641.d_.get()) * 1.5)) && ((F1_6641.m_.get() == Sym(150)) || (F1_6641.m_.get() == Sym(149)))) {
            vx_6647 = (F1_6641.p_.r().at(1)[0] - F1_6641.p_.r().at(0)[0]);;
            vy_6648 = 0.0;;
            g_6639.cy0_.set((g_6639.cy_.get() - a_2_9292[1]));;
        }
        g_6639.x_.set(a_2_9292[0]);;
        g_6639.cy_.set((a_2_9292[1] + ((g_6639.cy0_.get() * m::max(0.0, (1.0 - (F1_6641.u_.get() * 6.0)))) * ((if ((F1_6641.m_.get() == Sym(150)) || (F1_6641.m_.get() == Sym(149))) { 1 } else { 0 }) as f64))));;
        if (m::abs(vx_6647) > 0.05) {
            self.f_turn_933(&g_6639, ((if (vx_6647 > 0.0) { 1 } else { (-1) }) as f64));
        }
        {  let t9 = g_6639.wp_.get(); let t10 = (t9 + (self.g_dt_5826.get() * (if ((F1_6641.m_.get() == Sym(153)) && (F1_6641.u_.get() > 0.7)) { 14.5 } else { 12.0 }))); g_6639.wp_.set(t10);  };
        {  let t11 = g_6639.s_.get(); let t12 = (t11 + self.f_clamp_828(((if (F1_6641.m_.get() == Sym(153)) { self.f_gs_926(gy_6650, id_6638) } else { (0.62 * self.g_GS_5815.dg(id_6638).z_.get()) }) - g_6639.s_.get()), ((-0.12) * self.g_dt_5826.get()), (0.12 * self.g_dt_5826.get()))); g_6639.s_.set(t12);  };
        u_6642 = self.f_clamp_828(((-vy_6648) / (m::abs(vx_6647) + 0.3)), (-0.4), 0.5);;
        pz_6645 = Arr::<f64>::of(vec![(u_6642 * 0.8), 0.0, 10.0, 1.6, 13.4, 2.2, 0.0, 1.0, 0.0, 0.0]);;
        if ((F1_6641.m_.get() == Sym(153)) && (F1_6641.u_.get() > 0.55)) {
            pz_6645 = Arr::<f64>::of(vec![0.55, 0.0, 9.0, 3.0, 10.6, 7.0, 0.0, 1.0, 0.0, 1.0]);;
        }
        self.f_settle_934(&g_6639, &pz_6645, ((if (F1_6641.m_.get() == Sym(153)) { 9 } else { 7 }) as f64));
        if ((((F1_6641.m_.get() == Sym(150)) && (F1_6641.u_.get() < 0.22)) && (g_6639.fo_.get() > 0.5)) && (self.rng.next() < (self.g_dt_5826.get() * 5.0))) {
            let _ = self.g_S_5821.r().sp_.r().push(Arr::<f64>::of(vec![(g_6639.x_.get() - (g_6639.f_.get() * 5.0)), g_6639.y_.get(), 0.0, 0.36]));
        }
        if (F1_6641.u_.get() < 1.0) {
            return;
        }
        if (F1_6641.m_.get() == Sym(149)) {
            g_6639.fly_.set(R::new(S31 { m_: Cell::new(Sym(152)), k_: Cell::new(0.0), u_: Cell::new(1e-9), d_: Cell::new(1.0), to_: Cell::new(<[f64; 4]>::u()), p_: JC::new(<Arr<[f64; 2]>>::u()) }));;
            { let t13 = self.g_S_5821.get(); let t14 = t13.d[26].get(); let n_ = t14 - 1.0; t13.d[26].set(n_);  };
            return;
        }
        if (F1_6641.m_.get() == Sym(153)) {
            k_3_9294 = F1_6641.to_.get();;
            g_6639.y_.set(k_3_9294[2]);;
            g_6639.x_.set(k_3_9294[0]);;
            {  let t15 = self.f_float_928(&g_6639); g_6639.fo_.set(t15); };
            if (g_6639.fo_.get() > 0.4) {
                self.f_splash_929((g_6639.x_.get() + (g_6639.f_.get() * 2.0)), g_6639.y_.get(), 0.55);
            }
            self.g_S_5821.r().tr_.r().on_.set(1.0);;
            { let t16 = (self.g_S_5821.r().tr_.get()); let t17 = { let t18 = (self.g_S_5821.r().tr_.get()); let t19 = g_6639.x_.get(); t18.b_.set(t19); t19 }; t16.a_.set(t17); };
            self.g_S_5821.r().tr_.r().y_.set(g_6639.y_.get());;
            self.g_S_5821.r().tr_.r().q_.set(1e-9);;
            self.g_S_5821.r().tr_.r().ice_.set(((if (g_6639.fo_.get() < 0.3) { 1 } else { 0 }) as f64));;
            g_6639.fly_.set(R::new(S31 { m_: Cell::new(Sym(151)), k_: Cell::new(0.0), u_: Cell::new(1e-9), d_: Cell::new(2.9), to_: Cell::new(k_3_9294), p_: JC::new(<Arr<[f64; 2]>>::u()) }));;
            return;
        }
        k_4_9295 = (F1_6641.k_.get() + 1.0);;
        g_6639.cy0_.set(0.0);;
        if ((k_4_9295 == 2.0) && foul_6651) {
            { let t20 = self.g_S_5821.get(); let t21 = t20.d[26].get(); let n_ = t21 - 1.0; t20.d[26].set(n_);  };
            {  let t22 = self.f_come_936(&g_6639, gx_6649, gy_6650, g_6639.x_.get(), g_6639.cy_.get(), -1.0); g_6639.fly_.set(t22); };
        } else {
            if (k_4_9295 < 4.0) {
                g_6639.fly_.set(R::new(S31 { m_: Cell::new(Sym(154)), k_: Cell::new(k_4_9295), u_: Cell::new(1e-9), d_: Cell::new(self.g_RND_5909.atf(k_4_9295).d_.get()), to_: Cell::new(<[f64; 4]>::u()), p_: JC::new(self.g_RND_5909.atf(k_4_9295).p_.get()) }));;
            } else {
                { let t23 = self.g_S_5821.get(); let t24 = t23.d[26].get(); let n_ = t24 - 1.0; t23.d[26].set(n_);  };
                {  let t25 = self.f_come_936(&g_6639, gx_6649, gy_6650, 0.0, 38.0, 1.0); g_6639.fly_.set(t25); };
            }
        }
    }

    fn f_gpose_924(&self, act_6562: Sym, g_6563: &R<S12>, n_6564: f64) -> Arr<f64> {
        let mut act_6562 = act_6562;
        let mut T_6565: f64 = f64::NAN;
        let mut u_6566: f64 = f64::NAN;
        let mut v_6567: f64 = f64::NAN;
        let mut afl_6568: bool = false;
        let mut z_6569: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9276: f64 = f64::NAN;
        let mut u_3_9277: f64 = f64::NAN;
        let mut u_4_9278: f64 = f64::NAN;
        let mut u_5_9279: f64 = f64::NAN;
        let mut u_6_9280: f64 = f64::NAN;
        let mut u_7_9281: f64 = f64::NAN;
        let mut u_8_9282: f64 = f64::NAN;
        let mut u_9_9283: f64 = f64::NAN;
        let mut u_10_9284: f64 = f64::NAN;
        let mut v_2_9285: f64 = f64::NAN;
        T_6565 = (self.g_t_5825.get() + (n_6564 * 3.7));
        afl_6568 = (g_6563.fo_.get() > 0.5);
        z_6569 = (if afl_6568 { Arr::<f64>::of(vec![0.0, 0.0, 9.0, 5.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0]) } else { Arr::<f64>::of(vec![0.04, 0.0, 9.0, 5.5, 8.4, 10.4, 0.0, 0.0, 0.0, 0.0]) });
        if !afl_6568 {
            if (act_6562 == Sym(117)) {
                act_6562 = Sym(112);;
            }
            if (act_6562 == Sym(119)) {
                act_6562 = Sym(105);;
            }
            if (act_6562 == Sym(100)) {
                act_6562 = Sym(104);;
            }
        } else {
            if (act_6562 == Sym(105)) {
                act_6562 = Sym(103);;
            }
            if (((act_6562 == Sym(112)) || (act_6562 == Sym(109))) || (act_6562 == Sym(111))) {
                act_6562 = Sym(117);;
            }
        }
        'l1: {
            let t0 = act_6562;
            let t1 = if t0 == Sym(121) { 0 } else if t0 == Sym(110) { 1 } else if t0 == Sym(101) { 2 } else if t0 == Sym(105) { 3 } else if t0 == Sym(103) { 4 } else if t0 == Sym(114) { 5 } else if t0 == Sym(124) { 6 } else if t0 == Sym(92) { 7 } else if t0 == Sym(116) { 8 } else if t0 == Sym(104) { 9 } else if t0 == Sym(119) { 10 } else if t0 == Sym(100) { 11 } else if t0 == Sym(106) { 12 } else if t0 == Sym(107) { 13 } else if t0 == Sym(109) { 14 } else if t0 == Sym(102) { 15 } else { 16 };
            if t1 <= 0 {
                u_6566 = self.f_mod_833(T_6565, 9.0);;
                return Arr::<f64>::of(vec![0.14, 0.0, 8.6, 6.0, 7.4, 12.0, 0.0, 0.0, ((if (u_6566 < 4.5) { 0 } else { (if (u_6566 < 4.8) { 4 } else { (if (u_6566 < 7.4) { 3 } else { (if (u_6566 < 7.7) { 4 } else { 0 }) }) }) }) as f64), 0.0]);
            }
            if t1 <= 1 {
                return Arr::<f64>::of(vec![0.12, 0.0, 8.6, 6.0, 7.4, 12.6, 0.0, 0.0, 0.0, 0.0]);
            }
            if t1 <= 2 {
                u_2_9276 = self.f_mod_833(T_6565, 5.0);;
                return Arr::<f64>::of(vec![0.1, 0.0, 9.0, 6.0, 8.0, 11.6, 0.0, 0.0, ((if (u_2_9276 < 1.8) { 6 } else { 0 }) as f64), 0.0]);
            }
            if t1 <= 3 {
                u_3_9277 = self.f_mod_833(T_6565, 8.0);;
                if (u_3_9277 > 6.2) {
                    return Arr::<f64>::of(vec![0.05, 0.0, 9.0, 5.5, 8.6, 10.2, 0.0, 0.0, 0.0, 0.0]);
                }
                return Arr::<f64>::of(vec![(-0.12), 0.0, 13.0, 4.0, (11.6 + (0.8 * m::sin(((self.g_t_5825.get() * 3.0) + n_6564)))), ((-5.2) + (0.7 * m::sin(((self.g_t_5825.get() * 5.0) + n_6564)))), 0.0, 0.0, 2.0, 0.0]);
            }
            if t1 <= 4 {
                u_4_9278 = self.f_mod_833(T_6565, 6.0);;
                if (u_4_9278 > 3.4) {
                    return z_6569.clone();
                }
                return Arr::<f64>::of(vec![(-0.05), 0.0, 11.0, 3.5, 10.4, (0.4 + (0.8 * m::sin((self.g_t_5825.get() * 5.0)))), 0.0, 0.0, 2.0, 0.0]);
            }
            if t1 <= 5 {
                u_5_9279 = self.f_mod_833(T_6565, 10.0);;
                v_6567 = m::sin(((self.g_t_5825.get() * 5.5) + n_6564));;
                if (u_5_9279 < 6.0) {
                    return Arr::<f64>::of(vec![0.05, 0.0, 9.4, 9.0, ((-0.5) + (v_6567 * 0.8)), (6.0 + (v_6567 * 0.4)), 0.0, (if (u_5_9279 > 4.4) { 0.14 } else { 0.03 }), 3.0, 0.0]);
                }
                if (u_5_9279 < 6.9) {
                    return z_6569.clone();
                }
                return Arr::<f64>::of(vec![0.05, 0.0, 10.0, 6.0, 6.8, (2.4 + (v_6567 * 0.7)), 0.0, 0.0, 2.0, 0.0]);
            }
            if t1 <= 6 {
                return Arr::<f64>::of(vec![0.0, 0.0, 8.0, 7.4, 1.4, (5.6 + (0.2 * m::sin(self.g_t_5825.get()))), 0.0, 0.0, 5.0, 0.0]);
            }
            if t1 <= 7 {
                return Arr::<f64>::of(vec![0.0, 1.0, 8.0, 7.0, 1.4, (5.4 + (0.2 * m::sin(self.g_t_5825.get()))), 0.0, 0.0, 5.0, 0.0]);
            }
            if t1 <= 8 {
                return Arr::<f64>::of(vec![0.0, 1.0, 8.6, 5.0, 7.6, 8.4, 0.0, 0.0, ((if (self.f_mod_833(T_6565, 7.0) > 5.0) { 4 } else { 0 }) as f64), 0.0]);
            }
            if t1 <= 9 {
                u_6_9280 = self.f_mod_833(T_6565, 7.5);;
                if (u_6_9280 < 2.6) {
                    return Arr::<f64>::of(vec![0.62, 0.0, 8.0, 4.0, 8.6, 10.0, 0.0, m::min(1.0, ((1.6 * m::min(u_6_9280, (2.6 - u_6_9280))) + 0.1)), 0.0, 0.0]);
                }
                if (u_6_9280 < 3.4) {
                    return Arr::<f64>::of(vec![0.0, 0.0, 9.0, 5.0, 9.0, 9.0, 0.0, 0.12, 1.0, 0.0]);
                }
                return z_6569.clone();
            }
            if t1 <= 10 {
                u_7_9281 = self.f_mod_833(T_6565, 7.0);;
                if (u_7_9281 < 4.6) {
                    return Arr::<f64>::of(vec![((-1.3) + (0.07 * m::sin((self.g_t_5825.get() * 4.0)))), 0.0, 8.0, 0.0, 11.0, 0.0, 0.0, 0.0, 2.0, 0.0]);
                }
                if (u_7_9281 < 5.1) {
                    return Arr::<f64>::of(vec![(-0.3), 0.0, 11.0, 3.0, 10.5, 0.0, 0.0, 0.0, 2.0, 0.0]);
                }
                return z_6569.clone();
            }
            if t1 <= 11 {
                u_8_9282 = self.f_mod_833(T_6565, 6.0);;
                if (u_8_9282 < 1.8) {
                    return Arr::<f64>::of(vec![((-0.25) + (0.2 * m::sin((self.g_t_5825.get() * 6.0)))), 0.0, 11.0, 2.0, 10.0, 0.0, 0.0, 0.3, 2.0, 0.0]);
                }
                if (u_8_9282 < 4.0) {
                    return Arr::<f64>::of(vec![(0.3 + (0.08 * m::sin((self.g_t_5825.get() * 8.0)))), 0.0, 8.0, 6.0, 5.5, 9.5, 0.0, 0.55, 6.0, 0.0]);
                }
                return z_6569.clone();
            }
            if t1 <= 12 {
                return Arr::<f64>::of(vec![(-0.02), 1.0, 8.0, 1.6, 7.2, (3.2 + (0.3 * m::sin(((self.g_t_5825.get() * 2.2) + n_6564)))), 0.0, 0.03, 0.0, 0.0]);
            }
            if t1 <= 13 {
                u_9_9283 = self.f_mod_833(T_6565, 4.2);;
                if (u_9_9283 < 0.6) {
                    return Arr::<f64>::of(vec![0.1, 0.0, 9.0, 6.0, 7.6, 11.4, 0.0, 0.35, 6.0, 0.0]);
                }
                return Arr::<f64>::of(vec![0.0, 0.5, 7.6, 5.0, 4.6, (5.2 + (0.4 * m::sin((self.g_t_5825.get() * 7.0)))), 0.0, 0.16, 1.0, 0.0]);
            }
            if t1 <= 14 {
                u_10_9284 = self.f_mod_833(T_6565, 6.0);;
                if (u_10_9284 < 1.5) {
                    v_2_9285 = m::sin(((u_10_9284 / 1.5) * 3.141592653589793));;
                    return Arr::<f64>::of(vec![((0.5 * v_2_9285) * m::sin((self.g_t_5825.get() * 7.0))), 0.0, 9.0, 5.0, 9.4, 8.6, 0.0, (0.7 * v_2_9285), 0.0, 0.0]);
                }
                return (if (u_10_9284 < 3.4) { Arr::<f64>::of(vec![(-0.05), 0.0, 11.0, 5.0, 10.6, 2.0, 0.0, 0.0, 1.0, 0.0]) } else { z_6569.clone() });
            }
            if t1 <= 15 {
                return Arr::<f64>::of(vec![0.16, 0.0, 8.6, 5.0, 7.6, 11.0, 0.0, 0.0, ((if (self.f_mod_833(T_6565, 6.0) > 3.0) { 4 } else { 0 }) as f64), 0.0]);
            }
        }
        return z_6569.clone();
    }

    fn f_moveGoose_932(&self, id_6595: Sym, g_6596: &R<S12>, e_6597: &R<S29>) {
        let mut act_6598: Sym = Sym(0);
        let mut dx_6599: f64 = f64::NAN;
        let mut dy_6600: f64 = f64::NAN;
        let mut d_6601: f64 = f64::NAN;
        let mut v_6602: f64 = f64::NAN;
        let mut vx_6603: f64 = f64::NAN;
        let mut vy_6604: f64 = f64::NAN;
        let mut f_6605: f64 = f64::NAN;
        let mut pz_6607: Arr<f64> = <Arr<f64>>::u();
        let mut k_6609: f64 = f64::NAN;
        let mut gx_6611: f64 = f64::NAN;
        let mut gy_6612: f64 = f64::NAN;
        let mut sp_6615: f64 = f64::NAN;
        let mut base_6616: f64 = f64::NAN;
        let mut v_2_9289: f64 = f64::NAN;
        act_6598 = e_6597.act_.get();
        gx_6611 = e_6597.x_.get();
        gy_6612 = e_6597.y_.get();
        if (((((!g_6596.fly_.get().some() && tr(g_6596.at_.get())) && (self.g_S_5821.r().d[1].get() > (1.5 + (e_6597.n_.get() * 0.6)))) && (g_6596.e_.get().same(&(self.g_SL_5927.r().dg(id_6595))))) && (g_6596.tn_.get() <= 0.0)) && same(g_6596.f_.get(), e_6597.f_.get())) {
            {  let t0 = g_6596.rest_.get(); let t1 = (t0 - self.g_dt_5826.get()); g_6596.rest_.set(t1);  };
            if ((((act_6598 == Sym(78)) && (g_6596.rest_.get() < 0.0)) && (self.g_S_5821.r().d[26].get() < 1.0)) && (!tr(self.g_S_5821.r().sk_.r().on_.get()) || (self.g_S_5821.r().sk_.r().x_.get() < 12.0))) {
                self.f_takeoff_935(&g_6596, 0);
            }
            if (act_6598 == Sym(74)) {
                self.f_takeoff_935(&g_6596, 1);
            }
        }
        if g_6596.fly_.get().some() {
            self.f_flight_937(id_6595, &g_6596, &e_6597);
            return;
        }
        if (act_6598 == Sym(78)) {
            act_6598 = Sym(117);;
        }
        if (act_6598 == Sym(74)) {
            act_6598 = Sym(104);;
        }
        if (act_6598 == Sym(105)) {
            gx_6611 = (gx_6611 + (2.0 * m::sin(((i64f(m::floor(((self.g_t_5825.get() + (e_6597.n_.get() * 3.7)) / 8.0))) as f64) * 1.7))));;
        }
        if ((act_6598 == Sym(117)) || (act_6598 == Sym(103))) {
            gx_6611 = (gx_6611 + ((if (gy_6612 < 48.0) { 0.7 } else { (if (gy_6612 < 50.0) { 1.6 } else { 3.0 }) }) * m::sin(((self.g_t_5825.get() * 0.16) + (e_6597.n_.get() * 2.1)))));;
        }
        if (act_6598 == Sym(111)) {
            gx_6611 = (gx_6611 + (e_6597.r_.get() * m::sin((self.g_t_5825.get() * 0.21))));;
        }
        dx_6599 = (gx_6611 - g_6596.x_.get());;
        dy_6600 = (gy_6612 - g_6596.y_.get());;
        d_6601 = m::sqrt(((dx_6599 * dx_6599) + ((dy_6600 * dy_6600) * 4.0)));;
        sp_6615 = (((if (g_6596.fo_.get() > 0.5) { 8 } else { 9 }) as f64) * (if ((act_6598 == Sym(111)) || tr(g_6596.at_.get())) { 0.62 } else { 1.0 }));;
        v_6602 = m::min(sp_6615, (d_6601 * 1.6));;
        g_6596.at_.set(((if (d_6601 < (if tr(g_6596.at_.get()) { 9.0 } else { 1.6 })) { 1 } else { 0 }) as f64));;
        vx_6603 = (if (d_6601 > 0.4) { ((dx_6599 / d_6601) * v_6602) } else { 0.0 });;
        vy_6604 = (if (d_6601 > 0.4) { ((dy_6600 / d_6601) * v_6602) } else { 0.0 });;
        f_6605 = (if ((m::abs(vx_6603) > 1.2) && ((m::abs(dx_6599) > 5.0) || ((vx_6603 * g_6596.f_.get()) > 0.0))) { ((if (vx_6603 > 0.0) { 1 } else { (-1) }) as f64) } else { (if tr(g_6596.at_.get()) { (if (act_6598 == Sym(111)) { g_6596.f_.get() } else { e_6597.f_.get() }) } else { g_6596.f_.get() }) });;
        if (((g_6596.fo_.get() < 0.5) && (act_6598 == Sym(105))) && (m::abs(vx_6603) < 3.0)) {
            f_6605 = g_6596.f_.get();;
        }
        if ((act_6598 == Sym(105)) && (m::abs(dx_6599) < 4.0)) {
            f_6605 = e_6597.f_.get();;
        }
        self.f_turn_933(&g_6596, f_6605);
        if (g_6596.tn_.get() > 0.0) {
            vx_6603 = (vx_6603 * 0.15);;
            vy_6604 = (vy_6604 * 0.4);;
        }
        {  let t2 = g_6596.vx_.get(); let t3 = (t2 + self.f_clamp_828((vx_6603 - g_6596.vx_.get()), (-14.0 * self.g_dt_5826.get()), (14.0 * self.g_dt_5826.get()))); g_6596.vx_.set(t3);  };
        {  let t4 = g_6596.vy_.get(); let t5 = (t4 + self.f_clamp_828((vy_6604 - g_6596.vy_.get()), (-10.0 * self.g_dt_5826.get()), (10.0 * self.g_dt_5826.get()))); g_6596.vy_.set(t5);  };
        {  let t6 = g_6596.x_.get(); let t7 = (t6 + (g_6596.vx_.get() * self.g_dt_5826.get())); g_6596.x_.set(t7);  };
        {  let t8 = g_6596.y_.get(); let t9 = (t8 + (g_6596.vy_.get() * self.g_dt_5826.get())); g_6596.y_.set(t9);  };
        v_2_9289 = m::sqrt(((g_6596.vx_.get() * g_6596.vx_.get()) + ((g_6596.vy_.get() * g_6596.vy_.get()) * 2.0)));;
        {  let t10 = g_6596.ph_.get(); let t11 = (t10 + ((v_2_9289 * self.g_dt_5826.get()) / ((3.6 * g_6596.s_.get()) + 0.6))); g_6596.ph_.set(t11);  };
        {  let t12 = g_6596.mv_.get(); let t13 = (t12 + self.f_clamp_828((self.f_sm_830(v_2_9289, 0.6, 3.0) - g_6596.mv_.get()), (-5.0 * self.g_dt_5826.get()), (5.0 * self.g_dt_5826.get()))); g_6596.mv_.set(t13);  };
        k_6609 = self.f_float_928(&g_6596);;
        {  let t14 = g_6596.fo_.get(); let t15 = (t14 + self.f_clamp_828((k_6609 - g_6596.fo_.get()), ((-1.3) * self.g_dt_5826.get()), (1.3 * self.g_dt_5826.get()))); g_6596.fo_.set(t15);  };
        pz_6607 = self.f_gpose_924((if (((v_2_9289 > 3.0) && (act_6598 != Sym(111))) && (act_6598 != Sym(117))) { Sym(102) } else { act_6598 }), &g_6596, e_6597.n_.get());;
        if ((v_2_9289 > 1.5) && (g_6596.fo_.get() < 0.5)) {
            {  let t16 = pz_6607.get(4); let t17 = (t16 + (0.7 * m::sin((g_6596.ph_.get() * 6.283185307179586)))); pz_6607.set(4, t17);  };
            if (act_6598 == Sym(105)) {
                pz_6607 = self.f_gpose_924(Sym(102), &g_6596, e_6597.n_.get());;
            }
        }
        self.f_settle_934(&g_6596, &pz_6607, 5.5);
        {  let t18 = g_6596.s_.get(); let t19 = (t18 + self.f_clamp_828((self.f_gs_926(g_6596.y_.get(), id_6595) - g_6596.s_.get()), ((-0.3) * self.g_dt_5826.get()), (0.3 * self.g_dt_5826.get()))); g_6596.s_.set(t19);  };
        if tr(self.g_S_5821.r().d[29].get()) {
            {  let t20 = self.f_gs_926(g_6596.y_.get(), id_6595); g_6596.s_.set(t20); };
        }
        {  let t21 = g_6596.wp_.get(); let t22 = (t21 + ((self.g_dt_5826.get() * 13.5) * ((if (g_6596.z_.r().get(7) > 0.3) { 1 } else { 0 }) as f64))); g_6596.wp_.set(t22);  };
        base_6616 = self.f_lerp_829(self.f_lerp_829(7.6, 3.9, g_6596.z_.r().get(1)), 2.1, g_6596.fo_.get());;
        g_6596.cy_.set((((g_6596.y_.get() + 0.5) - (base_6616 * g_6596.s_.get())) - (if ((g_6596.fo_.get() > 0.5) && (g_6596.z_.r().get(0) < (-0.8))) { (1.5 * g_6596.s_.get()) } else { 0.0 })));;
        g_6596.bob_.set((if (g_6596.fo_.get() > 0.5) { (((0.35 + (1.6 * self.g_w_5823.r().get(11))) + (0.6 * self.g_w_5823.r().get(2))) * m::sin(((self.g_t_5825.get() * 1.7) + (e_6597.n_.get() * 2.0)))) } else { (((-g_6596.mv_.get()) * 0.6) * m::abs(m::sin((g_6596.ph_.get() * 3.141592653589793)))) }));;
        {  let t23 = g_6596.one_.get(); let t24 = (t23 + self.f_clamp_828((((if ((act_6598 == Sym(124)) && (g_6596.fo_.get() < 0.3)) { 1 } else { 0 }) as f64) - g_6596.one_.get()), (-3.0 * self.g_dt_5826.get()), (3.0 * self.g_dt_5826.get()))); g_6596.one_.set(t24);  };
        {  let t25 = self.f_clamp_828((g_6596.sb_.get() + (if ((((self.g_S_5821.r().d[12].get() > 0.5) && (self.g_r_5824.r().get(9) > 0.4)) && (g_6596.z_.r().get(7) < 0.1)) && ((((act_6598 == Sym(124)) || (act_6598 == Sym(92))) || (act_6598 == Sym(116))) || (act_6598 == Sym(121)))) { (self.g_dt_5826.get() * 0.08) } else { ((-self.g_dt_5826.get()) * 0.5) })), 0.0, 0.85); g_6596.sb_.set(t25); };
        if ((tr(self.g_S_5821.r().d[29].get()) && (self.g_pg_5827.get() == 9.0)) && ((act_6598 == Sym(124)) || (act_6598 == Sym(92)))) {
            g_6596.sb_.set(0.7);;
        }
        if (((g_6596.fo_.get() > 0.5) && (((act_6598 == Sym(100)) && (g_6596.z_.r().get(7) > 0.3)) || ((act_6598 == Sym(119)) && (g_6596.z_.r().get(0) < (-0.6))))) && (self.rng.next() < (self.g_dt_5826.get() * 5.0))) {
            if (act_6598 == Sym(100)) {
                let _ = self.g_S_5821.r().sp_.r().push(Arr::<f64>::of(vec![(g_6596.x_.get() + ((self.rng.next() - 0.5) * 8.0)), g_6596.y_.get(), 0.0, 0.35]));
            }
            let _ = self.g_S_5821.r().rg_.r().push(Arr::<f64>::of(vec![g_6596.x_.get(), (g_6596.y_.get() + 1.0), 0.0, 1.6, ((7.0 * g_6596.s_.get()) + 2.0)]));
        }
        if (((g_6596.fo_.get() > 0.5) && (v_2_9289 > 2.0)) && ({  let t26 = g_6596.stp_.get(); let t27 = (t26 - self.g_dt_5826.get()); g_6596.stp_.set(t27); t27 } < 0.0)) {
            g_6596.stp_.set(0.9);;
            let _ = self.g_S_5821.r().rg_.r().push(Arr::<f64>::of(vec![(g_6596.x_.get() - (g_6596.f_.get() * 4.0)), (g_6596.y_.get() + 1.0), 0.3, 2.0, 6.0]));
        }
    }

    fn f_geese_930(&self) {
        let mut id_6589: Sym = Sym(0);
        let mut g_6590: R<S12> = <R<S12>>::u();
        let mut e_6591: R<S29> = <R<S29>>::u();
        let mut L_6592: Arr<f64> = <Arr<f64>>::u();
        let mut i_6593: i64 = 0;
        L_6592 = Arr::<f64>::of(vec![]);
        i_6593 = 0;;
        'l1: while (i_6593 < 6) {
            id_6589 = self.g_GID_5893.get(i_6593);;
            e_6591 = self.g_SL_5927.r().dg(id_6589);;
            g_6590 = { let t0 = self.g_S_5821.r().G_.r().get((id_6589.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_S_5821.r().G_.get()); let t2 = id_6589; let t3 = self.f_newGoose_927(id_6589, &e_6591); t1.set((t2.0 as f64), t3.clone()); t3 } } };;
            if (tr(self.g_S_5821.r().d[29].get()) || (self.g_S_5821.r().d[28].get() > (0.3 + (e_6591.n_.get() * 0.65)))) {
                g_6590.e_.set(e_6591.clone());;
            }
            self.f_moveGoose_932(id_6589, &g_6590, &g_6590.e_.get());
            i_6593 = i_6593 + 1;
        }
    }

    fn f_put_913(&self, x_6383: i64, y_6384: f64, c_6385: &Arr<f64>) {
        let mut i_6386: f64 = f64::NAN;
        if ((((x_6383 < 0) || (y_6384 < 0.0)) || (x_6383 >= 128)) || (y_6384 >= 64.0)) {
            return;
        }
        i_6386 = (((y_6384 * 128.0) + (x_6383 as f64)) * 3.0);
        self.g_F_5769.r().setf(i_6386, c_6385.get(0));;
        self.g_F_5769.r().setf((i_6386 + 1.0), c_6385.get(1));;
        self.g_F_5769.r().setf((i_6386 + 2.0), c_6385.get(2));;
    }

    fn f_stem_914(&self, e_6387: [f64; 6], n_6388: i64, L_6389: f64, near_6390: i64, c_6391: &Arr<f64>, lit_6392: &Arr<f64>) {
        let l_g_PT_5888 = self.g_PT_5888.sl();
        let mut j_6393: i64 = 0;
        let mut x_6394: i64 = 0;
        let mut y0_6395: f64 = f64::NAN;
        let mut st_6396: f64 = f64::NAN;
        let mut X_6397: f64 = f64::NAN;
        let mut d_6398: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6399: Arr<f64> = <Arr<f64>>::u();
        let mut m_6400: f64 = f64::NAN;
        let mut m2_6401: f64 = f64::NAN;
        let mut hi_6402: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_9218: i64 = 0;
        y0_6395 = e_6387[1];
        st_6396 = (256.0 / (n_6388 as f64));
        X_6397 = (e_6387[0] + 0.5);
        m_6400 = ((n_6388 as f64) * 0.42);
        m2_6401 = ((n_6388 as f64) * 0.7);
        hi_6402 = (if (e_6387[4] == 0.0) { lit_6392.clone() } else { c_6391.clone() });
        if !(near_6390 != 0) {
            j_6393 = 0;;
            'l1: while (j_6393 < n_6388) {
                self.f_put_913(i64f(m::floor((X_6397 + (L_6389 * l_g_PT_5888.get(i64f(m::floor(((j_6393 as f64) * st_6396)))))))), (y0_6395 - (j_6393 as f64)), &c_6391);
                j_6393 = j_6393 + 1;
            }
            return;
        }
        d_6398 = self.f_mx_832(&c_6391, &self.g_P_5822.r().d[12].get(), 0.55);;
        lo_6399 = self.f_mx_832(&d_6398, &self.g_ik_5835.get(), 0.3);;
        j_2_9218 = 0;;
        'l2: while (j_2_9218 < n_6388) {
            x_6394 = i64f(m::floor((X_6397 + (L_6389 * l_g_PT_5888.get(i64f(m::floor(((j_2_9218 as f64) * st_6396))))))));;
            self.f_put_913(x_6394, (y0_6395 - (j_2_9218 as f64)), &(if ((j_2_9218 as f64) < m_6400) { d_6398.clone() } else { (if ((j_2_9218 as f64) > ((n_6388 as f64) * 0.5)) { hi_6402.clone() } else { c_6391.clone() }) }));
            if ((j_2_9218 as f64) < m2_6401) {
                self.f_put_913((x_6394 + 1), (y0_6395 - (j_2_9218 as f64)), &(if ((j_2_9218 as f64) < m_6400) { lo_6399.clone() } else { d_6398.clone() }));
            }
            j_2_9218 = j_2_9218 + 1;
        }
    }

    fn f_blades_915(&self, e_6403: [f64; 6], i_6404: i64, n_6405: i64, L_6406: f64, f_6407: f64, c_6408: &Arr<f64>, g_6409: f64) {
        let mut k_6410: i64 = 0;
        let mut j_6411: i64 = 0;
        let mut m_6412: f64 = f64::NAN;
        let mut x0_6413: f64 = f64::NAN;
        let mut y0_6414: f64 = f64::NAN;
        let mut sd_6415: i64 = 0;
        let mut len_6416: i64 = 0;
        let mut u_6417: f64 = f64::NAN;
        k_6410 = 0;;
        'l1: while (k_6410 < 2) {
            'c1: {
                if (((i_6404 + k_6410) % 3) == 2) {
                    break 'c1;
                }
                m_6412 = (0.36 + (0.24 * (k_6410 as f64)));;
                x0_6413 = (e_6403[0] + (L_6406 * m::pow(m_6412, 1.9)));;
                y0_6414 = (e_6403[1] - ((n_6405 as f64) * m_6412));;
                sd_6415 = (if (((e_6403[0] < 60.0) && ((i_6404 % 3) != 0)) && (f_6407 < 0.4)) { (-1) } else { 1 });;
                len_6416 = (9 + (((i_6404 * 5) + (k_6410 * 3)) % 6));;
                j_6411 = 1;;
                'l2: while (j_6411 < len_6416) {
                    u_6417 = ((j_6411 as f64) / (len_6416 as f64));;
                    self.f_q_834((i64f(m::round((x0_6413 + (((sd_6415 * j_6411) as f64) * (0.85 + (0.3 * f_6407)))))) as f64), (i64f(m::round(((y0_6414 - (((9.0 * u_6417) - ((11.0 * u_6417) * u_6417)) * (1.0 - (f_6407 * 0.7)))) + ((self.g_S_5821.r().d[12].get() * u_6417) * 2.0)))) as f64), &(if (j_6411 < 3) { self.f_mx_832(&c_6408, &self.g_P_5822.r().d[12].get(), 0.4) } else { c_6408.clone() }), f64::NAN);
                    j_6411 = j_6411 + 1;
                }
            }
            k_6410 = k_6410 + 1;
        }
    }

    fn f_plume_916(&self, x_6418: i64, y_6419: f64, f_6420: f64, near_6421: i64, i_6422: i64, p1_6423: &Arr<f64>, p2_6424: &Arr<f64>, hd_6425: f64) {
        let mut PL_6426: i64 = 0;
        let mut sag_6427: f64 = f64::NAN;
        let mut a_6428: f64 = f64::NAN;
        let mut px_6429: f64 = f64::NAN;
        let mut py_6430: f64 = f64::NAN;
        let mut j_6431: i64 = 0;
        let mut d_6432: i64 = 0;
        let mut wd2_6433: f64 = f64::NAN;
        let mut up_6434: bool = false;
        let mut c_6435: Arr<f64> = <Arr<f64>>::u();
        PL_6426 = (if (near_6421 != 0) { (11 + (i_6422 % 2)) } else { 3 });
        sag_6427 = (((0.3 + (0.35 * hd_6425)) + (0.3 * self.g_S_5821.r().d[16].get())) + (0.2 * self.g_S_5821.r().d[13].get()));
        a_6428 = (((-1.2) + (f_6420 * 1.1)) + ((sag_6427 * 0.3) * (1.0 - (0.8 * m::min(1.0, f_6420)))));
        px_6429 = ((x_6418 as f64) + 1e-9);
        py_6430 = ((y_6419 - 1.0) + 1e-9);
        j_6431 = 0;;
        'l1: while (j_6431 < PL_6426) {
            wd2_6433 = (if (near_6421 != 0) { self.g_PW_5886.get(j_6431) } else { 1.0 });;
            up_6434 = (a_6428 > (-0.75));;
            d_6432 = 0;;
            'l2: while ((d_6432 as f64) < wd2_6433) {
                c_6435 = (if (d_6432 == 0) { (if ((near_6421 != 0) && (hd_6425 > 0.35)) { self.g_P_5822.r().d[2].get() } else { p1_6423.clone() }) } else { (if (((d_6432 as f64) >= (wd2_6433 - 1.0)) && (wd2_6433 > 1.0)) { p2_6424.clone() } else { (if ((hd_6425 > 0.7) && (d_6432 == 1)) { self.g_P_5822.r().d[2].get() } else { (if ((((i_6422 + j_6431) % 4) == 0) && (d_6432 == 2)) { p2_6424.clone() } else { p1_6423.clone() }) }) }) });;
                self.f_q_834((if up_6434 { px_6429 } else { ((px_6429 + (d_6432 as f64)) - 1.0) }), (if up_6434 { ((py_6430 + (d_6432 as f64)) - 1.0) } else { py_6430 }), &c_6435, f64::NAN);
                d_6432 = d_6432 + 1;
            }
            if (((near_6421 != 0) && (self.g_S_5821.r().d[13].get() > 0.5)) && ((j_6431 % 3) == 1)) {
                self.f_bar_835(px_6429, ((py_6430 + wd2_6433) - 1.0), 1, 2.0, &self.g_P_5822.r().d[2].get(), 0.9);
            }
            px_6429 = (px_6429 + (m::cos(a_6428) * (if (near_6421 != 0) { 1.0 } else { 0.8 })));;
            py_6430 = (py_6430 + (m::sin(a_6428) * (if (near_6421 != 0) { 1.0 } else { 0.8 })));;
            a_6428 = (a_6428 + (((0.06 + (0.13 * sag_6427)) * (1.1 - m::min(1.0, f_6420))) * ((if (a_6428 < 1.1) { 1 } else { 0 }) as f64)));;
            j_6431 = j_6431 + 1;
        }
        if (((near_6421 != 0) && (f_6420 > 0.35)) && ((self.g_w_5823.r().get(2) + self.g_w_5823.r().get(11)) > 0.4)) {
            self.f_q_834(((px_6429 + 2.0) + (i64f(m::round((2.0 * m::sin(((self.g_t_5825.get() * 3.0) + (i_6422 as f64)))))) as f64)), py_6430, &p1_6423, 0.8);
        }
    }

    fn f_reeds_909(&self, R_6360: &Arr<[f64; 6]>, near_6361: i64) {
        let mut i_6362: i64 = 0;
        let mut e_6364: [f64; 6] = <[f64; 6]>::u();
        let mut x_6365: i64 = 0;
        let mut y_6366: f64 = f64::NAN;
        let mut n_6367: i64 = 0;
        let mut f_6368: f64 = f64::NAN;
        let mut L_6369: f64 = f64::NAN;
        let mut g_6370: f64 = f64::NAN;
        let mut h_6371: f64 = f64::NAN;
        let mut c_6372: Arr<f64> = <Arr<f64>>::u();
        let mut ph_6373: f64 = f64::NAN;
        let mut fr_6374: f64 = f64::NAN;
        let mut lit_6375: Arr<f64> = <Arr<f64>>::u();
        let mut cs_6376: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut p1_6377: Arr<f64> = <Arr<f64>>::u();
        let mut p2_6378: Arr<f64> = <Arr<f64>>::u();
        let mut hd_6379: f64 = f64::NAN;
        let mut L_3_9209: f64 = f64::NAN;
        ph_6373 = (if (near_6361 == 2) { 1.2 } else { ((near_6361 as f64) * 0.3) });
        fr_6374 = ((self.g_FL_5841.get() * 0.6) + self.g_FS_5842.get());
        lit_6375 = self.f_mx_832(&self.g_P_5822.r().d[11].get(), &self.g_P_5822.r().d[9].get(), m::min(0.6, ((0.35 * (self.g_sunV_5832.get() + self.g_moonV_5833.get())) + (0.5 * self.g_FL_5841.get()))));
        cs_6376 = Arr::<Arr<f64>>::of(vec![self.g_P_5822.r().d[11].get(), self.f_mx_832(&self.g_P_5822.r().d[11].get(), &self.g_P_5822.r().d[12].get(), 0.5), self.g_P_5822.r().d[12].get()]);
        p1_6377 = self.g_P_5822.r().d[13].get();
        p2_6378 = self.g_P_5822.r().d[16].get();
        hd_6379 = self.g_S_5821.r().d[12].get();
        if (near_6361 == 0) {
            L_6369 = self.f_by_871(&Arr::<f64>::of(vec![0.15, 0.05, 0.05, 0.15, 0.62, 0.3, 0.5, 0.05, 0.3, 0.15, 0.1, 0.2]));;
            cs_6376 = cs_6376.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6380: Arr<f64> = b0_;         return self.f_mx_832(&c_6380, &self.g_P_5822.r().d[5].get(), L_6369);
 });;
            p1_6377 = self.f_mx_832(&p1_6377, &self.g_P_5822.r().d[5].get(), (L_6369 * 0.7));;
            p2_6378 = self.f_mx_832(&p2_6378, &self.g_P_5822.r().d[5].get(), L_6369);;
            lit_6375 = self.f_mx_832(&lit_6375, &self.g_P_5822.r().d[5].get(), L_6369);;
        } else {
            if (fr_6374 > 0.02) {
                cs_6376 = cs_6376.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6381: Arr<f64> = b0_;         return self.f_mx_832(&c_6381, &self.g_ik_5835.get(), (0.55 * self.g_FS_5842.get()));
 });;
                p2_6378 = self.f_mx_832(&p2_6378, &self.g_ik_5835.get(), (0.4 * self.g_FS_5842.get()));;
                p1_6377 = self.f_mx_832(&p1_6377, &Arr::<f64>::of(vec![255.0, 252.0, 230.0]), (0.4 * fr_6374));;
            }
        }
        i_6362 = 0;;
        'l1: while (i_6362 < R_6360.len()) {
            e_6364 = R_6360.get(i_6362);;
            h_6371 = e_6364[2];;
            g_6370 = self.f_gust_897(e_6364[0], (ph_6373 + (e_6364[3] * 0.06)));;
            f_6368 = self.f_clamp_828(((self.g_LEAN_5838.get() + (self.g_GAMP_5839.get() * g_6370)) + ((0.03 * m::sin(((self.g_t_5825.get() * (1.1 + (e_6364[3] * 0.1))) + e_6364[3]))) * (1.0 - (self.g_w_5823.r().get(10) * 0.8)))), 0.0, 1.05);;
            n_6367 = i64f(m::round((h_6371 * (1.0 - ((0.3 * f_6368) * f_6368)))));;
            L_3_9209 = ((h_6371 * f_6368) * 0.95);;
            c_6372 = cs_6376.getf(e_6364[4]);;
            if (g_6370 > 0.4) {
                c_6372 = self.f_mx_832(&c_6372, &p1_6377, ((0.6 * (g_6370 - 0.4)) * m::min(1.0, (self.g_GAMP_5839.get() * 6.0))));;
            }
            self.f_stem_914(e_6364, n_6367, L_3_9209, near_6361, &c_6372, &lit_6375);
            x_6365 = i64f(m::round((e_6364[0] + L_3_9209)));;
            y_6366 = (e_6364[1] - (n_6367 as f64));;
            if (near_6361 != 0) {
                self.f_blades_915(e_6364, i_6362, n_6367, L_3_9209, f_6368, &c_6372, g_6370);
            }
            if tr(e_6364[5]) {
                self.f_plume_916(x_6365, y_6366, f_6368, near_6361, i_6362, &p1_6377, &p2_6378, hd_6379);
            } else {
                if ((hd_6379 > 0.5) && (near_6361 != 0)) {
                    self.f_bar_835(((x_6365 - 1) as f64), (y_6366 - 1.0), 3, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
                }
            }
            i_6362 = i_6362 + 1;
        }
    }

    fn f_path_907(&self) {
        let mut L_6336: f64 = f64::NAN;
        let mut wd1_6337: Arr<f64> = <Arr<f64>>::u();
        let mut wd2_6338: Arr<f64> = <Arr<f64>>::u();
        let mut pst_6339: Arr<f64> = <Arr<f64>>::u();
        let mut s_6340: [f64; 3] = <[f64; 3]>::u();
        let mut i_6341: i64 = 0;
        let mut x_6342: f64 = f64::NAN;
        let mut y_6343: f64 = f64::NAN;
        let mut n_6344: i64 = 0;
        let mut cov_6345: f64 = f64::NAN;
        let mut i_2_9196: i64 = 0;
        let mut y_3_9199: f64 = f64::NAN;
        let mut x_2_9200: f64 = f64::NAN;
        let mut x_3_9201: f64 = f64::NAN;
        let mut x_4_9202: f64 = f64::NAN;
        let mut x_6_9204: f64 = f64::NAN;
        let mut n_2_9205: f64 = f64::NAN;
        L_6336 = self.g_S_5821.r().d[11].get();
        wd1_6337 = self.f_tone_873(&Arr::<f64>::of(vec![214.0, 182.0, 150.0]), f64::NAN);
        wd2_6338 = self.f_tone_873(&Arr::<f64>::of(vec![140.0, 112.0, 120.0]), f64::NAN);
        pst_6339 = self.f_tone_873(&Arr::<f64>::of(vec![112.0, 92.0, 116.0]), f64::NAN);
        cov_6345 = self.f_sm_830(L_6336, 2.0, 4.4);
        i_6341 = 0;;
        'l1: while (i_6341 < 3) {
            s_6340 = self.g_SEG_5804.get(i_6341);;
            y_6343 = s_6340[2];;
            x_6342 = (s_6340[0] + 3.0);; n_6344 = 0;;
            'l2: while (x_6342 < s_6340[1]) {
                self.f_bar_835(x_6342, (y_6343 - (((n_6344 + i_6341) % 2) as f64)), 2, ((5 + (((n_6344 + i_6341) % 2) * 2)) as f64), &pst_6339, f64::NAN);
                self.f_wbar_903(x_6342, (y_6343 + 6.0), 2.0, &pst_6339, 0.4);
                x_6342 = (x_6342 + ((8 + (((n_6344 * 3) + i_6341) % 4)) as f64));; n_6344 = n_6344 + 1;
            }
            if (L_6336 < 4.4) {
                x_2_9200 = s_6340[0];;
                'l3: while (x_2_9200 < s_6340[1]) {
                    'c3: {
                        n_2_9205 = (y_6343 + self.g_SAG_5805.getf(((x_2_9200 + ((i_6341 * 9) as f64)) % 28.0)));;
                        if ((((x_2_9200 * 7.0) + ((i_6341 * 3) as f64)) % 23.0) == 0.0) {
                            self.f_q_834(x_2_9200, (n_2_9205 + 1.0), &wd2_6338, f64::NAN);
                            break 'c3;
                        }
                        self.f_q_834(x_2_9200, n_2_9205, &(if ((self.g_S_5821.r().d[12].get() > 0.05) && (self.f_hs_831((x_2_9200 * 1.3)) < (self.g_S_5821.r().d[12].get() * 1.1))) { self.g_P_5822.r().d[2].get() } else { (if ((self.g_S_5821.r().d[13].get() > 0.05) && (self.f_vn_841((x_2_9200 * 0.4), (i_6341 as f64), 9) < (self.g_S_5821.r().d[13].get() * 0.55))) { self.f_mx_832(&self.g_P_5822.r().d[2].get(), &wd2_6338, 0.2) } else { (if ((self.g_S_5821.r().d[15].get() > 0.05) && (self.f_hs_831((x_2_9200 * 2.7)) < (self.g_S_5821.r().d[15].get() * 0.35))) { self.g_P_5822.r().d[2].get() } else { wd1_6337.clone() }) }) }), f64::NAN);
                        if (L_6336 < 3.0) {
                            self.f_q_834(x_2_9200, (n_2_9205 + 1.0), &wd2_6338, f64::NAN);
                        }
                        if (((self.g_S_5821.r().d[13].get() > 0.3) && ((x_2_9200 % 5.0) == 1.0)) && (self.f_hs_831(x_2_9200) < self.g_S_5821.r().d[13].get())) {
                            self.f_bar_835(x_2_9200, (n_2_9205 + 2.0), 1, (1.0 + (x_2_9200 % 3.0)), &self.g_P_5822.r().d[2].get(), 0.85);
                        }
                        self.f_wq_902(x_2_9200, (y_6343 + 4.0), &wd2_6338, 0.25);
                    }
                    x_2_9200 = x_2_9200 + 1.0;
                }
            }
            if (cov_6345 > 0.02) {
                x_3_9201 = s_6340[0];;
                'l4: while (x_3_9201 < s_6340[1]) {
                    if (self.f_vn_841(((x_3_9201 * 0.3) - (self.g_t_5825.get() * 0.6)), ((i_6341 * 3) as f64), 15) < (cov_6345 * 1.25)) {
                        self.f_q_834(x_3_9201, (y_6343 + 1.0), &self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_P_5822.r().d[1].get(), 0.55), f64::NAN);
                        self.f_q_834(x_3_9201, (y_6343 + 2.0), &self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_P_5822.r().d[1].get(), 0.55), f64::NAN);
                        self.f_q_834(x_3_9201, y_6343, &(if (L_6336 > 3.6) { self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_P_5822.r().d[1].get(), 0.5) } else { self.g_foam_5836.get() }), (if (L_6336 > 3.6) { 1.0 } else { 0.6 }));
                    }
                    x_3_9201 = x_3_9201 + 1.0;
                }
                if (L_6336 > 3.6) {
                    x_4_9202 = (s_6340[0] + 1.0);;
                    'l5: while (x_4_9202 < s_6340[1]) {
                        self.f_wbar_903((x_4_9202 + (i64f(m::round(m::sin((self.g_t_5825.get() + x_4_9202)))) as f64)), (y_6343 + (x_4_9202 % 2.0)), 3.0, &self.g_foam_5836.get(), 0.5);
                        x_4_9202 = (x_4_9202 + 5.0);;
                    }
                }
            }
            i_6341 = i_6341 + 1;
        }
        i_2_9196 = 0;;
        'l6: while (i_2_9196 < 3) {
            x_6_9204 = vg(&([73.0, 88.0, 107.0]), i_2_9196);;
            y_3_9199 = vg(&([34.0, 36.0, 33.0]), i_2_9196);;
            self.f_bar_835(x_6_9204, y_3_9199, 2, (((if (L_6336 > 3.0) { 40 } else { 45 }) as f64) - y_3_9199), &pst_6339, f64::NAN);
            self.f_q_834(x_6_9204, y_3_9199, &wd1_6337, f64::NAN);
            if (self.g_S_5821.r().d[12].get() > 0.4) {
                self.f_bar_835((x_6_9204 - 1.0), (y_3_9199 - 1.0), 4, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
            }
            i_2_9196 = i_2_9196 + 1;
        }
    }

    fn f_boat_908(&self) {
        let mut tug_6346: f64 = f64::NAN;
        let mut x_6347: i64 = 0;
        let mut fr_6348: i64 = 0;
        let mut bob_6349: f64 = f64::NAN;
        let mut y_6350: i64 = 0;
        let mut i_6351: i64 = 0;
        let mut k_6352: Arr<f64> = <Arr<f64>>::u();
        let mut hl_6353: Arr<f64> = <Arr<f64>>::u();
        let mut hd_6354: Arr<f64> = <Arr<f64>>::u();
        let mut hm_6355: Arr<f64> = <Arr<f64>>::u();
        let mut g1_6356: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6357: Arr<f64> = <Arr<f64>>::u();
        let mut rp_6358: Arr<f64> = <Arr<f64>>::u();
        let mut sag_6359: f64 = f64::NAN;
        let mut i_2_9207: i64 = 0;
        tug_6346 = ((self.g_w_5823.r().get(2) + (1.6 * self.g_w_5823.r().get(11))) + 0.3);
        x_6347 = ((55 + i64f(m::round(((-0.4) - (tug_6346 * (0.5 + (0.5 * m::sin((self.g_t_5825.get() * 0.8))))))))) + (if ((self.g_w_5823.r().get(2) + self.g_w_5823.r().get(11)) > 0.5) { 1 } else { 0 }));
        fr_6348 = (if (self.g_S_5821.r().d[14].get() > 0.8) { 0 } else { 1 });
        bob_6349 = (((fr_6348 as f64) * ((0.35 + (1.1 * self.g_w_5823.r().get(11))) + (0.45 * self.g_w_5823.r().get(2)))) * m::sin((self.g_t_5825.get() * 1.5)));
        y_6350 = ((44 - i64f(m::round(m::min(2.0, (self.g_S_5821.r().d[11].get() * 0.35))))) + i64f(m::round(bob_6349)));
        hl_6353 = self.f_tone_873(&Arr::<f64>::of(vec![204.0, 148.0, 124.0]), f64::NAN);
        hd_6354 = self.f_tone_873(&Arr::<f64>::of(vec![128.0, 84.0, 108.0]), f64::NAN);
        hm_6355 = self.f_tone_873(&Arr::<f64>::of(vec![156.0, 108.0, 116.0]), f64::NAN);
        g1_6356 = self.f_tone_873(&Arr::<f64>::of(vec![244.0, 212.0, 128.0]), f64::NAN);
        g2_6357 = self.f_tone_873(&Arr::<f64>::of(vec![212.0, 164.0, 108.0]), f64::NAN);
        rp_6358 = self.f_tone_873(&Arr::<f64>::of(vec![236.0, 216.0, 176.0]), f64::NAN);
        sag_6359 = (2.6 - ((2.2 * m::min(1.0, (self.g_w_5823.r().get(2) + self.g_w_5823.r().get(11)))) * (0.5 + (0.5 * m::sin((self.g_t_5825.get() * 0.8))))));
        i_6351 = (-14);;
        'l1: while (i_6351 <= 13) {
            self.f_q_834(((x_6347 + i_6351) as f64), (((y_6350 - 3) - (if (i_6351.abs() > 11) { 1 } else { 0 })) as f64), &hm_6355, f64::NAN);
            i_6351 = i_6351 + 1;
        }
        self.f_bar_835(((x_6347 - 12) as f64), ((y_6350 - 2) as f64), 25, 1.0, &self.f_tone_873(&Arr::<f64>::of(vec![92.0, 64.0, 92.0]), f64::NAN), f64::NAN);
        k_6352 = self.f_tone_873(&Arr::<f64>::of(vec![252.0, 236.0, 184.0]), f64::NAN);;
        self.f_bar_835(((x_6347 - 10) as f64), ((y_6350 - 4) as f64), 16, 1.0, &g2_6357, f64::NAN);
        self.f_bar_835(((x_6347 - 9) as f64), ((y_6350 - 5) as f64), 14, 1.0, &g1_6356, f64::NAN);
        self.f_bar_835(((x_6347 - 6) as f64), ((y_6350 - 6) as f64), 9, 1.0, &g2_6357, f64::NAN);
        self.f_bar_835(((x_6347 + 6) as f64), ((y_6350 - 4) as f64), 3, 1.0, &k_6352, f64::NAN);
        self.f_bar_835(((x_6347 + 5) as f64), ((y_6350 - 5) as f64), 2, 1.0, &k_6352, f64::NAN);
        self.f_q_834(((x_6347 + 8) as f64), ((y_6350 - 5) as f64), &k_6352, f64::NAN);
        self.f_bar_835(((x_6347 + 3) as f64), ((y_6350 - 6) as f64), 2, 1.0, &k_6352, f64::NAN);
        self.f_q_834(((x_6347 + 6) as f64), ((y_6350 - 6) as f64), &k_6352, f64::NAN);
        self.f_q_834(((x_6347 + 7) as f64), ((y_6350 - 7) as f64), &k_6352, f64::NAN);
        self.f_bar_835(((x_6347 - 6) as f64), ((y_6350 - 5) as f64), 1, 2.0, &self.f_tone_873(&Arr::<f64>::of(vec![132.0, 84.0, 100.0]), f64::NAN), f64::NAN);
        self.f_bar_835(((x_6347 + 1) as f64), ((y_6350 - 5) as f64), 1, 2.0, &self.f_tone_873(&Arr::<f64>::of(vec![132.0, 84.0, 100.0]), f64::NAN), f64::NAN);
        if (self.g_S_5821.r().d[12].get() > 0.3) {
            self.f_bar_835(((x_6347 - 8) as f64), ((y_6350 - 5) as f64), 5, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
            self.f_bar_835(((x_6347 - 7) as f64), ((y_6350 - 6) as f64), 11, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
            self.f_bar_835(((x_6347 - 5) as f64), ((y_6350 - 7) as f64), 6, 1.0, &self.f_mx_832(&self.g_P_5822.r().d[2].get(), &self.g_P_5822.r().d[7].get(), 0.2), f64::NAN);
            self.f_bar_835(((x_6347 + 9) as f64), ((y_6350 - 3) as f64), 3, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
        } else {
            if ((self.g_S_5821.r().d[13].get() + self.g_S_5821.r().d[15].get()) > 0.4) {
                self.f_bar_835(((x_6347 - 5) as f64), ((y_6350 - 6) as f64), 4, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
                self.f_bar_835(((x_6347 + 1) as f64), ((y_6350 - 6) as f64), 2, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
                self.f_bar_835(((x_6347 + 9) as f64), ((y_6350 - 3) as f64), 2, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
            }
        }
        self.f_bar_835(((x_6347 - 13) as f64), ((y_6350 - 2) as f64), 27, 1.0, &hl_6353, f64::NAN);
        self.f_bar_835(((x_6347 - 13) as f64), ((y_6350 - 1) as f64), 26, 1.0, &hd_6354, f64::NAN);
        self.f_bar_835(((x_6347 - 11) as f64), (y_6350 as f64), 23, 1.0, &hd_6354, f64::NAN);
        self.f_bar_835(((x_6347 - 15) as f64), ((y_6350 - 3) as f64), 2, 1.0, &hl_6353, f64::NAN);
        self.f_bar_835(((x_6347 - 16) as f64), ((y_6350 - 4) as f64), 2, 1.0, &hl_6353, f64::NAN);
        self.f_bar_835(((x_6347 + 14) as f64), ((y_6350 - 3) as f64), 2, 1.0, &hl_6353, f64::NAN);
        self.f_bar_835(((x_6347 + 15) as f64), ((y_6350 - 4) as f64), 2, 1.0, &hl_6353, f64::NAN);
        if (self.g_S_5821.r().d[12].get() > 0.5) {
            self.f_bar_835(((x_6347 - 13) as f64), ((y_6350 - 3) as f64), 4, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
        }
        if (self.g_sunV_5832.get() > 0.2) {
            self.f_bar_835(((x_6347 - 13) as f64), ((y_6350 - 2) as f64), 27, 1.0, &self.f_mx_832(&hl_6353, &self.g_P_5822.r().d[9].get(), (0.45 * self.g_sunV_5832.get())), f64::NAN);
        } else {
            if (self.g_moonV_5833.get() > 0.2) {
                self.f_bar_835((x_6347 as f64), ((y_6350 - 2) as f64), 14, 1.0, &self.f_mx_832(&hl_6353, &self.g_P_5822.r().d[9].get(), (0.45 * self.g_moonV_5833.get())), f64::NAN);
            }
        }
        i_2_9207 = 0;;
        'l2: while (i_2_9207 <= 6) {
            self.f_q_834(self.f_lerp_829(((x_6347 + 16) as f64), 74.0, ((i_2_9207 as f64) / 6.0)), (self.f_lerp_829(((y_6350 - 4) as f64), 37.0, ((i_2_9207 as f64) / 6.0)) + (sag_6359 * m::sin((((i_2_9207 as f64) / 6.0) * 3.141592653589793)))), &rp_6358, f64::NAN);
            i_2_9207 = i_2_9207 + 1;
        }
        if (fr_6348 != 0) {
            self.f_wbar_903(((x_6347 - 12) as f64), ((y_6350 + 1) as f64), 26.0, &self.g_foam_5836.get(), 0.45);
            self.f_wbar_903(((x_6347 - 9) as f64), ((y_6350 + 2) as f64), 20.0, &hd_6354, 0.35);
            self.f_wbar_903((((x_6347 - 6) as f64) + m::sin(self.g_t_5825.get())), ((y_6350 + 3) as f64), 12.0, &hd_6354, 0.25);
        }
    }

    fn f_streak_939(&self) {
        let mut T_6658: R<S18> = <R<S18>>::u();
        let mut x_6659: f64 = f64::NAN;
        let mut a_6660: f64 = f64::NAN;
        let mut x0_6661: f64 = f64::NAN;
        let mut x1_6662: f64 = f64::NAN;
        let mut n_6663: f64 = f64::NAN;
        let mut br_6664: f64 = f64::NAN;
        let mut k_6665: f64 = f64::NAN;
        let mut l_6666: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9296: f64 = f64::NAN;
        T_6658 = self.g_S_5821.r().tr_.get();
        if !tr(T_6658.on_.get()) {
            return;
        }
        {  let t0 = T_6658.q_.get(); let t1 = (t0 + self.g_dt_5826.get()); T_6658.q_.set(t1);  };
        if (T_6658.q_.get() > 9.0) {
            T_6658.on_.set(0.0);;
            return;
        }
        x0_6661 = m::min(T_6658.a_.get(), T_6658.b_.get());;
        x1_6662 = m::max(T_6658.a_.get(), T_6658.b_.get());;
        a_6660 = (1.0 - self.f_sm_830(T_6658.q_.get(), 3.5, 9.0));;
        br_6664 = (self.f_sm_830(T_6658.q_.get(), 2.5, 8.0) * 0.8);;
        l_6666 = Arr::<f64>::of(vec![255.0, 255.0, 246.0]);;
        if tr(T_6658.ice_.get()) {
            x_6659 = x0_6661;;
            'l1: while (x_6659 < x1_6662) {
                if (self.f_hs_831((i64f(m::round(x_6659)) as f64)) > (br_6664 * 0.7)) {
                    self.f_q_834(x_6659, T_6658.y_.get(), &self.f_mx_832(&self.g_P_5822.r().d[3].get(), &self.g_P_5822.r().d[1].get(), 0.6), (0.75 * a_6660));
                    self.f_q_834(x_6659, (T_6658.y_.get() + 1.0), &l_6666, (0.8 * a_6660));
                }
                x_6659 = x_6659 + 1.0;
            }
            return;
        }
        x_2_9296 = x0_6661;;
        'l2: while (x_2_9296 <= x1_6662) {
            k_6665 = m::abs((x_2_9296 - T_6658.b_.get()));;
            n_6663 = m::min(3.4, ((T_6658.q_.get() * 0.5) + (k_6665 * 0.05)));;
            if ((self.f_vn_841((x_2_9296 * 0.35), T_6658.y_.get(), 5) + (0.12 * m::sin(((x_2_9296 * 0.7) + (self.g_t_5825.get() * 2.0))))) > br_6664) {
                self.f_wq_902(x_2_9296, (T_6658.y_.get() + 1.0), &l_6666, (0.95 * a_6660));
                if ((k_6665 > 2.0) && (T_6658.q_.get() < 5.0)) {
                    self.f_wq_902(x_2_9296, (T_6658.y_.get() + 2.0), &self.g_foam_5836.get(), (0.7 * a_6660));
                }
            }
            if (self.f_hs_831(((i64f(m::round(x_2_9296)) as f64) * 1.9)) > (0.35 + (br_6664 * 0.5))) {
                self.f_wq_902(x_2_9296, ((T_6658.y_.get() + 1.0) - n_6663), &self.g_foam_5836.get(), (0.75 * a_6660));
                self.f_wq_902(x_2_9296, ((T_6658.y_.get() + 2.0) + n_6663), &self.g_foam_5836.get(), (0.75 * a_6660));
            }
            x_2_9296 = x_2_9296 + 1.0;
        }
    }

    fn f_zy_959(&self, g_6776: &R<S12>) -> f64 {
        return (if (g_6776.fly_.get().some() && (g_6776.fly_.r().m_.get() != Sym(151))) { 70.0 } else { g_6776.y_.get() });
    }

    fn f_T_919(&self, u_6500: f64, v_6501: f64, far_6474: i64, cx_6467: f64, f_6470: f64, sq_6471: f64, s_6469: f64, cs_6480: f64, sn_6481: f64, cy_6468: f64) -> [f64; 2] {
        let mut u_6500 = u_6500;
        if (far_6474 != 0) {
            u_6500 = (u_6500 + 1.6);;
        }
        return [(cx_6467 + (((f_6470 * sq_6471) * s_6469) * ((u_6500 * cs_6480) - (v_6501 * sn_6481)))), (cy_6468 - (s_6469 * ((u_6500 * sn_6481) + (v_6501 * cs_6480))))];
    }

    fn f_poly_837(&self, p_5976: &Arr<[f64; 2]>, c_5977: &Arr<f64>, yMax_5978: i64) {
        let mut y_5979: i64 = 0;
        let mut i_5980: i64 = 0;
        let mut j_5981: i64 = 0;
        let mut n_5982: i64 = 0;
        let mut xs_5983: Arr<f64> = <Arr<f64>>::u();
        let mut a_5984: [f64; 2] = <[f64; 2]>::u();
        let mut b_5985: [f64; 2] = <[f64; 2]>::u();
        let mut x_5986: i64 = 0;
        let mut y0_5987: f64 = f64::NAN;
        let mut y1_5988: f64 = f64::NAN;
        let mut i_2_9014: i64 = 0;
        let mut i_3_9015: i64 = 0;
        let mut b_3_9020: i64 = 0;
        n_5982 = p_5976.len();
        y0_5987 = 99.0;
        y1_5988 = -99.0;
        i_5980 = 0;;
        'l1: while (i_5980 < n_5982) {
            y0_5987 = m::min(y0_5987, p_5976.at(i_5980)[1]);;
            y1_5988 = m::max(y1_5988, p_5976.at(i_5980)[1]);;
            i_5980 = i_5980 + 1;
        }
        y_5979 = 0.max(i64f(m::floor(y0_5987)));;
        'l2: while (y_5979 < ({ let t0 = yMax_5978; if (t0 != 0) { t0 } else { 64 } }).min(i64f(m::ceil(y1_5988)))) {
            xs_5983 = Arr::<f64>::of(vec![]);;
            i_2_9014 = 0;; j_5981 = (n_5982 - 1);;
            'l3: while (i_2_9014 < n_5982) {
                a_5984 = p_5976.get(i_2_9014);;
                b_5985 = p_5976.get(j_5981);;
                if ((a_5984[1] > ((y_5979 as f64) + 0.5)) != (b_5985[1] > ((y_5979 as f64) + 0.5))) {
                    let _ = xs_5983.push((a_5984[0] + (((((y_5979 as f64) + 0.5) - a_5984[1]) * (b_5985[0] - a_5984[0])) / (b_5985[1] - a_5984[1]))));
                }
                j_5981 = { let o_ = i_2_9014; i_2_9014 = o_ + 1; o_ };;
            }
            let _ = xs_5983.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut m_5989: f64 = b0_; let mut k_5990: f64 = b1_;         return (m_5989 - k_5990);
 });
            i_3_9015 = 0;;
            'l4: while ((i_3_9015 + 1) < xs_5983.len()) {
                x_5986 = i64f(m::round(xs_5983.get(i_3_9015)));; b_3_9020 = i64f(m::round(xs_5983.get((i_3_9015 + 1))));;
                'l5: while (x_5986 < b_3_9020) {
                    self.f_q_834((x_5986 as f64), (y_5979 as f64), &c_5977, f64::NAN);
                    x_5986 = x_5986 + 1;
                }
                i_3_9015 = (i_3_9015 + 2);;
            }
            y_5979 = y_5979 + 1;
        }
    }

    fn f_ln_836(&self, x0_5968: f64, y0_5969: f64, x1_5970: f64, y1_5971: f64, c_5972: &Arr<f64>, a_5973: f64) {
        let mut n_5974: i64 = 0;
        let mut i_5975: i64 = 0;
        let mut x0_2_9010: i64 = 0;
        let mut y0_2_9011: i64 = 0;
        let mut x1_2_9012: i64 = 0;
        let mut y1_2_9013: i64 = 0;
        x0_2_9010 = i64f(m::round(x0_5968));;
        y0_2_9011 = i64f(m::round(y0_5969));;
        x1_2_9012 = i64f(m::round(x1_5970));;
        y1_2_9013 = i64f(m::round(y1_5971));;
        n_5974 = ((x1_2_9012 - x0_2_9010).abs()).max((y1_2_9013 - y0_2_9011).abs());
        i_5975 = 0;;
        'l1: while (i_5975 <= n_5974) {
            self.f_q_834((i64f(m::round(self.f_lerp_829((x0_2_9010 as f64), (x1_2_9012 as f64), (if (n_5974 != 0) { ((i_5975 as f64) / (n_5974 as f64)) } else { 0.0 })))) as f64), (i64f(m::round(self.f_lerp_829((y0_2_9011 as f64), (y1_2_9013 as f64), (if (n_5974 != 0) { ((i_5975 as f64) / (n_5974 as f64)) } else { 0.0 })))) as f64), &c_5972, a_5973);
            i_5975 = i_5975 + 1;
        }
    }

    fn f_wing_918(&self, G_6466: &R<S33>, cx_6467: f64, cy_6468: f64, s_6469: f64, f_6470: f64, sq_6471: f64, ph_6472: f64, op_6473: f64, far_6474: i64, C_6475: &R<S35>, pi_6476: f64, y1_6477: i64) {
        let mut a_6478: f64 = f64::NAN;
        let mut b_6479: f64 = f64::NAN;
        let mut cs_6480: f64 = f64::NAN;
        let mut sn_6481: f64 = f64::NAN;
        let mut o_6482: f64 = f64::NAN;
        let mut ax_6483: i64 = 0;
        let mut ay_6484: f64 = f64::NAN;
        let mut bx_6485: f64 = f64::NAN;
        let mut by2_6486: f64 = f64::NAN;
        let mut cxx_6487: f64 = f64::NAN;
        let mut cy2_6488: f64 = f64::NAN;
        let mut dx_6489: f64 = f64::NAN;
        let mut dy_6490: f64 = f64::NAN;
        let mut ex_6491: f64 = f64::NAN;
        let mut ey_6492: f64 = f64::NAN;
        let mut A_6494: [f64; 2] = <[f64; 2]>::u();
        let mut B_6495: [f64; 2] = <[f64; 2]>::u();
        let mut Cc_6496: [f64; 2] = <[f64; 2]>::u();
        let mut D_6497: [f64; 2] = <[f64; 2]>::u();
        let mut E_6498: [f64; 2] = <[f64; 2]>::u();
        let mut mid_6499: Arr<f64> = <Arr<f64>>::u();
        a_6478 = (0.12 + (0.95 * m::sin(ph_6472)));
        b_6479 = (0.05 + (1.15 * m::sin((ph_6472 - 0.95))));
        cs_6480 = m::cos(pi_6476);
        sn_6481 = m::sin(pi_6476);
        o_6482 = (if (far_6474 != 0) { 1.6 } else { (-1.2) });
        ax_6483 = 4;
        ay_6484 = 2.4;
        bx_6485 = (-4.2);
        by2_6486 = 1.6;
        cxx_6487 = self.f_lerp_829(1.0, 3.2, op_6473);
        cy2_6488 = (2.2 + (op_6473 * ((8.2 * m::sin(a_6478)) + (o_6482 * m::cos(a_6478)))));
        dx_6489 = (cxx_6487 - self.f_lerp_829(4.0, 5.5, op_6473));
        dy_6490 = (cy2_6488 + (op_6473 * ((9.4 * m::sin(b_6479)) + (o_6482 * m::cos(b_6479)))));
        ex_6491 = (cxx_6487 - 6.6);
        ey_6492 = ((cy2_6488 - ((op_6473 * 0.8) * m::sin(a_6478))) - 0.5);
        A_6494 = self.f_T_919((ax_6483 as f64), ay_6484, far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468);
        B_6495 = self.f_T_919(bx_6485, by2_6486, far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468);
        Cc_6496 = self.f_T_919(cxx_6487, cy2_6488, far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468);
        D_6497 = self.f_T_919(dx_6489, dy_6490, far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468);
        E_6498 = self.f_T_919(ex_6491, ey_6492, far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468);
        mid_6499 = (if (far_6474 != 0) { C_6475.d[16].get() } else { C_6475.d[0].get() });
        self.f_poly_837(&Arr::<[f64; 2]>::of(vec![Cc_6496, D_6497, self.f_T_919((dx_6489 - 2.4), (dy_6490 - (if (dy_6490 > cy2_6488) { 1.2 } else { (-1.2) })), far_6474, cx_6467, f_6470, sq_6471, s_6469, cs_6480, sn_6481, cy_6468), E_6498]), &C_6475.d[12].get(), y1_6477);
        self.f_poly_837(&Arr::<[f64; 2]>::of(vec![A_6494, Cc_6496, E_6498, B_6495]), &mid_6499, y1_6477);
        self.f_ln_836(A_6494[0], A_6494[1], Cc_6496[0], Cc_6496[1], &(if (far_6474 != 0) { mid_6499.clone() } else { C_6475.d[1].get() }), f64::NAN);
        self.f_ln_836(Cc_6496[0], Cc_6496[1], D_6497[0], D_6497[1], &(if (far_6474 != 0) { C_6475.d[12].get() } else { mid_6499.clone() }), f64::NAN);
    }

    fn f_gbody_917(&self, G_6436: &R<S33>, cx_6437: f64, cy_6438: f64, s_6439: f64, f_6440: f64, sq_6441: f64, pi_6442: f64, y1_6443: i64, C_6444: &R<S35>, rim_6445: &Arr<f64>, ra_6446: f64, open_6447: f64, lx_6448: i64) {
        let mut cs_6449: f64 = f64::NAN;
        let mut sn_6450: f64 = f64::NAN;
        let mut R_6451: f64 = f64::NAN;
        let mut X_6452: i64 = 0;
        let mut Y_6453: i64 = 0;
        let mut dx_6454: f64 = f64::NAN;
        let mut dy_6455: f64 = f64::NAN;
        let mut u_6456: f64 = f64::NAN;
        let mut v_6457: f64 = f64::NAN;
        let mut n_6458: i64 = 0;
        let mut tp_6459: f64 = f64::NAN;
        let mut bt_6460: f64 = f64::NAN;
        let mut c_6461: Arr<f64> = <Arr<f64>>::u();
        let mut k_6462: f64 = f64::NAN;
        let mut ks_6463: f64 = f64::NAN;
        let mut pl_6464: f64 = f64::NAN;
        let mut sm1_6465: bool = false;
        cs_6449 = m::cos(pi_6442);
        sn_6450 = m::sin(pi_6442);
        R_6451 = ((11.0 * s_6439) + 1.0);
        k_6462 = ((1.0 / (s_6439 * sq_6441)) * f_6440);
        ks_6463 = (1.0 / s_6439);
        pl_6464 = G_6436.pl_.get();
        sm1_6465 = (s_6439 < 0.72);
        Y_6453 = i64f(m::floor((cy_6438 - R_6451)));;
        'l1: while ((Y_6453 as f64) <= (cy_6438 + R_6451)) {
            if (Y_6453 >= y1_6443) {
                break 'l1;
            }
            X_6452 = i64f(m::floor(((cx_6437 - (11.0 * s_6439)) - 1.0)));;
            'l2: while ((X_6452 as f64) <= ((cx_6437 + (11.0 * s_6439)) + 1.0)) {
                'c2: {
                    dx_6454 = ((((X_6452 as f64) + 0.5) - cx_6437) * k_6462);;
                    dy_6455 = (((cy_6438 - (Y_6453 as f64)) - 0.5) * ks_6463);;
                    u_6456 = ((dx_6454 * cs_6449) + (dy_6455 * sn_6450));;
                    v_6457 = ((((-dx_6454) * sn_6450) + (dy_6455 * cs_6449)) / pl_6464);;
                    if ((u_6456 < -10.0) || (u_6456 > 8.0)) {
                        break 'c2;
                    }
                    n_6458 = i64f(m::floor(((u_6456 + 10.0) * 2.0)));;
                    tp_6459 = self.g_TOPT_5817.get(n_6458);;
                    bt_6460 = self.g_BOTT_5818.get(n_6458);;
                    if ((v_6457 > tp_6459) || (v_6457 < bt_6460)) {
                        break 'c2;
                    }
                    if (u_6456 < (-7.2)) {
                        c_6461 = (if (v_6457 > 1.7) { C_6444.d[12].get() } else { C_6444.d[14].get() });;
                    } else {
                        if ((u_6456 < (-3.6)) && (v_6457 < (0.1 - ((u_6456 + 7.0) * 0.5)))) {
                            c_6461 = C_6444.d[14].get();;
                        } else {
                            if (u_6456 > 4.6) {
                                c_6461 = C_6444.d[3].get();;
                            } else {
                                if (v_6457 > ((-0.9) + (if (u_6456 < -3.0) { 0.9 } else { 0.0 }))) {
                                    c_6461 = (if ((u_6456 < -4.0) && (v_6457 < 1.6)) { C_6444.d[12].get() } else { C_6444.d[0].get() });;
                                    if ((((!sm1_6465 && (u_6456 > (-4.4))) && (u_6456 < 4.0)) && (((((u_6456 * 0.9) + (v_6457 * 1.1)) + 40.0) % 3.1) < 0.95)) && (v_6457 < (tp_6459 - 0.9))) {
                                        c_6461 = C_6444.d[1].get();;
                                    }
                                    if ((sm1_6465 && (v_6457 < 0.0)) && (u_6456 > -3.0)) {
                                        c_6461 = C_6444.d[1].get();;
                                    }
                                } else {
                                    if ((v_6457 > (-1.8)) && (u_6456 > -4.0)) {
                                        c_6461 = C_6444.d[15].get();;
                                    } else {
                                        c_6461 = C_6444.d[2].get();;
                                    }
                                }
                            }
                        }
                    }
                    if ((((((C_6444.d[13].get()).some() && (v_6457 < (-1.6))) && (v_6457 > (-3.6))) && (u_6456 > (-2.5))) && (u_6456 < 4.0)) && (((u_6456 + 20.0) % 2.4) < 1.1)) {
                        c_6461 = C_6444.d[13].get();;
                    }
                    if ((v_6457 < (bt_6460 + 1.1)) && (u_6456 > -5.0)) {
                        c_6461 = C_6444.d[16].get();;
                    }
                    if ((ra_6446 > 0.02) && ((v_6457 > (tp_6459 - (1.15 / s_6439))) || (((dx_6454 * f_6440) * (lx_6448 as f64)) > 5.5))) {
                        c_6461 = self.f_mx_832(&c_6461, &rim_6445, ra_6446);;
                    }
                    self.f_q_834((X_6452 as f64), (Y_6453 as f64), &c_6461, f64::NAN);
                }
                X_6452 = X_6452 + 1;
            }
            Y_6453 = Y_6453 + 1;
        }
    }

    fn f_TX1_922(&self, u_6558: f64, v_6559: f64, X_6525: i64, f_6520: f64, sq_6521: f64, s_6518: f64, cs_6543: f64, sn_6544: f64) -> f64 {
        return (((X_6525 as f64) + 0.5) + (((f_6520 * sq_6521) * s_6518) * ((u_6558 * cs_6543) - (v_6559 * sn_6544))));
    }

    fn f_TY1_923(&self, u_6560: f64, v_6561: f64, cy_6537: f64, s_6518: f64, sn_6544: f64, cs_6543: f64) -> f64 {
        return (cy_6537 - (s_6518 * ((u_6560 * sn_6544) + (v_6561 * cs_6543))));
    }

    fn f_head_920(&self, G_6502: &R<S33>, x_6503: i64, y_6504: i64, f_6505: f64, k_6506: f64, big_6507: bool, C_6508: &R<S35>) {
        let mut f_6505 = f_6505;
        let mut H0_6509: R<S36> = <R<S36>>::u();
        let mut M_6510: Arr<Sym> = <Arr<Sym>>::u();
        let mut j_6511: i64 = 0;
        let mut i_6512: i64 = 0;
        let mut ch_6513: Sym = Sym(0);
        let mut c_6514: Arr<f64> = <Arr<f64>>::u();
        H0_6509 = (if big_6507 { self.g_HEADS_5819.clone() } else { self.g_HEADSM_5820.clone() }).getf((if (k_6506 == 3.0) { 0.0 } else { k_6506 }));
        M_6510 = H0_6509._0_.get();
        if (k_6506 == 3.0) {
            f_6505 = (-f_6505);;
        }
        j_6511 = 0;;
        'l1: while (j_6511 < M_6510.len()) {
            i_6512 = 0;;
            'l2: while (i_6512 < self.st.len(M_6510.get(j_6511))) {
                'c2: {
                    ch_6513 = self.st.char_at(M_6510.get(j_6511), (i_6512 as f64));;
                    if (ch_6513 == Sym(48)) {
                        break 'c2;
                    }
                    c_6514 = (if (ch_6513 == Sym(106)) { C_6508.d[6].get() } else { (if (ch_6513 == Sym(103)) { C_6508.d[17].get() } else { (if (ch_6513 == Sym(104)) { C_6508.d[7].get() } else { (if (ch_6513 == Sym(109)) { C_6508.d[8].get() } else { (if (ch_6513 == Sym(100)) { C_6508.d[9].get() } else { C_6508.d[10].get() }) }) }) }) });;
                    self.f_q_834(((x_6503 as f64) + (f_6505 * ((i_6512 as f64) - H0_6509._1_.get()))), (((y_6504 + j_6511) as f64) - H0_6509._2_.get()), &c_6514, f64::NAN);
                }
                i_6512 = i_6512 + 1;
            }
            j_6511 = j_6511 + 1;
        }
    }

    fn f_drawGoose_921(&self, id_6515: Sym, g_6516: &R<S12>) {
        let mut G_6517: R<S33> = <R<S33>>::u();
        let mut s_6518: f64 = f64::NAN;
        let mut z_6519: Arr<f64> = <Arr<f64>>::u();
        let mut f_6520: f64 = f64::NAN;
        let mut sq_6521: f64 = f64::NAN;
        let mut A_6522: f64 = f64::NAN;
        let mut C_6523: R<S35> = <R<S35>>::u();
        let mut k_6524: Sym = Sym(0);
        let mut X_6525: i64 = 0;
        let mut fo_6526: f64 = f64::NAN;
        let mut gy_6527: i64 = 0;
        let mut i_6528: i64 = 0;
        let mut u_6529: f64 = f64::NAN;
        let mut v_6530: f64 = f64::NAN;
        let mut a_6531: f64 = f64::NAN;
        let mut b_6532: f64 = f64::NAN;
        let mut lx_6533: i64 = 0;
        let mut rim_6534: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6535: f64 = f64::NAN;
        let mut fly_6536: R<S31> = <R<S31>>::u();
        let mut cy_6537: f64 = f64::NAN;
        let mut y1_6538: i64 = 0;
        let mut pi_6539: f64 = f64::NAN;
        let mut by1_6540: f64 = f64::NAN;
        let mut x0_6541: f64 = f64::NAN;
        let mut y0_6542: f64 = f64::NAN;
        let mut cs_6543: f64 = f64::NAN;
        let mut sn_6544: f64 = f64::NAN;
        let mut hx_6545: f64 = f64::NAN;
        let mut hy_6546: f64 = f64::NAN;
        let mut px_6547: f64 = f64::NAN;
        let mut py_6548: f64 = f64::NAN;
        let mut wn2_6549: i64 = 0;
        let mut m_6550: f64 = f64::NAN;
        let mut n_6551: i64 = 0;
        let mut ct_6552: f64 = f64::NAN;
        let mut cu_6553: f64 = f64::NAN;
        let mut ox_6554: i64 = 0;
        let mut cc_6557: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9243: i64 = 0;
        let mut i_3_9244: i64 = 0;
        let mut i_4_9245: i64 = 0;
        let mut i_5_9246: i64 = 0;
        let mut i_6_9247: i64 = 0;
        let mut k_3_9249: f64 = f64::NAN;
        let mut k_4_9250: f64 = f64::NAN;
        let mut k_5_9251: i64 = 0;
        let mut k_6_9252: Arr<f64> = <Arr<f64>>::u();
        let mut k_7_9253: f64 = f64::NAN;
        let mut k_8_9254: f64 = f64::NAN;
        let mut a_2_9255: f64 = f64::NAN;
        let mut a_4_9257: i64 = 0;
        let mut u_3_9259: f64 = f64::NAN;
        let mut u_4_9260: f64 = f64::NAN;
        let mut u_5_9261: i64 = 0;
        let mut v_3_9263: f64 = f64::NAN;
        let mut v_4_9264: f64 = f64::NAN;
        let mut v_5_9265: i64 = 0;
        let mut b_3_9267: i64 = 0;
        let mut ox_2_9268: i64 = 0;
        let mut px_2_9270: i64 = 0;
        let mut py_2_9272: i64 = 0;
        G_6517 = self.g_GS_5815.dg(id_6515);
        s_6518 = ((i64f(m::round((g_6516.s_.get() * 40.0))) as f64) / 40.0);
        z_6519 = g_6516.z_.get();
        f_6520 = g_6516.f_.get();
        sq_6521 = (if (g_6516.tn_.get() > 0.0) { (0.42 + (0.58 * m::abs(((g_6516.tn_.get() / 0.25) - 1.0)))) } else { 1.0 });
        A_6522 = 0.1;
        C_6523 = { let t0: Arr<f64> = <Arr<f64>>::u(); let t1: Arr<f64> = <Arr<f64>>::u(); let t2: Arr<f64> = <Arr<f64>>::u(); let t3: Arr<f64> = <Arr<f64>>::u(); let t4: Arr<f64> = <Arr<f64>>::u(); let t5: Arr<f64> = <Arr<f64>>::u(); let t6: Arr<f64> = <Arr<f64>>::u(); let t7: Arr<f64> = <Arr<f64>>::u(); let t8: Arr<f64> = <Arr<f64>>::u(); let t9: Arr<f64> = <Arr<f64>>::u(); let t10: Arr<f64> = <Arr<f64>>::u(); let t11: Arr<f64> = <Arr<f64>>::u(); let t12: Arr<f64> = <Arr<f64>>::u(); let t13: Arr<f64> = <Arr<f64>>::u(); let t14: Arr<f64> = <Arr<f64>>::u(); let t15: Arr<f64> = <Arr<f64>>::u(); let t16: Arr<f64> = <Arr<f64>>::u(); let t17: Arr<f64> = <Arr<f64>>::u(); R::new(S35 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8), JC::new(t9), JC::new(t10), JC::new(t11), JC::new(t12), JC::new(t13), JC::new(t14), JC::new(t15), JC::new(t16), JC::new(t17)], x: Default::default() }) };
        X_6525 = i64f(m::round(g_6516.x_.get()));
        fo_6526 = g_6516.fo_.get();
        gy_6527 = i64f(m::round(g_6516.y_.get()));
        i_6528 = 0;;
        'l1: while (i_6528 < self.g_GK_5816.len()) {
            k_6524 = self.g_GK_5816.get(i_6528);;
            if G_6517.dg(k_6524).some() {
                { let t18 = k_6524; let t19 = self.f_tone_873(&G_6517.dg(k_6524), A_6522); C_6523.ds(t18, t19); };
            }
            i_6528 = i_6528 + 1;
        }
        if ((id_6515 == Sym(89)) && (self.g_S_5821.r().d[12].get() > 0.1)) {
            k_3_9249 = (0.3 * self.g_S_5821.r().d[12].get());;
            {  let t20 = self.f_mx_832(&C_6523.d[0].get(), &self.f_tone_873(&Arr::<f64>::of(vec![110.0, 140.0, 196.0]), A_6522), k_3_9249); C_6523.d[0].set(t20); };
            {  let t21 = self.f_mx_832(&C_6523.d[2].get(), &self.f_tone_873(&Arr::<f64>::of(vec![110.0, 140.0, 196.0]), A_6522), k_3_9249); C_6523.d[2].set(t21); };
            {  let t22 = self.f_mx_832(&C_6523.d[3].get(), &self.f_tone_873(&Arr::<f64>::of(vec![110.0, 140.0, 196.0]), A_6522), (k_3_9249 * 0.6)); C_6523.d[3].set(t22); };
            {  let t23 = self.f_mx_832(&C_6523.d[4].get(), &self.f_tone_873(&Arr::<f64>::of(vec![110.0, 140.0, 196.0]), A_6522), (k_3_9249 * 0.6)); C_6523.d[4].set(t23); };
            {  let t24 = self.f_mx_832(&C_6523.d[1].get(), &self.f_tone_873(&Arr::<f64>::of(vec![100.0, 130.0, 190.0]), A_6522), k_3_9249); C_6523.d[1].set(t24); };
        }
        {  let t25 = self.f_tone_873(&Arr::<f64>::of(vec![250.0, 250.0, 252.0]), A_6522); C_6523.d[14].set(t25); };
        {  let t26 = self.f_mx_832(&C_6523.d[2].get(), &C_6523.d[14].get(), 0.6); C_6523.d[15].set(t26); };
        {  let t27 = self.f_mx_832(&C_6523.d[2].get(), &self.g_ik_5835.get(), 0.3); C_6523.d[16].set(t27); };
        C_6523.d[17].set((if (id_6515 == Sym(68)) { Arr::<f64>::of(vec![250.0, 250.0, 250.0]) } else { (if ((id_6515 == Sym(89)) || (id_6515 == Sym(91))) { Arr::<f64>::of(vec![40.0, 40.0, 70.0]) } else { Arr::<f64>::of(vec![20.0, 20.0, 40.0]) }) }));;
        if (id_6515 == Sym(68)) {
            {  let t28 = self.f_tone_873(&Arr::<f64>::of(vec![20.0, 20.0, 36.0]), f64::NAN); C_6523.d[17].set(t28); };
        }
        C_6523.d[7].set({ let t29 = C_6523.d[7].get(); if t29.some() { t29 } else { C_6523.d[6].get() } });;
        C_6523.d[8].set({ let t30 = C_6523.d[8].get(); if t30.some() { t30 } else { C_6523.d[6].get() } });;
        if (id_6515 == Sym(73)) {
            {  let t31 = self.f_tone_873(&Arr::<f64>::of(vec![244.0, 236.0, 220.0]), A_6522); C_6523.d[17].set(t31); };
        }
        lx_6533 = (if (self.g_wu_5830.get() > self.g_wn_5831.get()) { (if (g_6516.x_.get() > self.g_S_5821.r().d[6].get()) { (-1) } else { 1 }) } else { (if (g_6516.x_.get() > 84.0) { (-1) } else { 1 }) });
        rim_6534 = self.f_mx_832(&self.g_P_5822.r().d[9].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.2);
        ra_6535 = m::min(0.85, ((((0.75 * self.g_sunV_5832.get()) + (0.6 * self.g_moonV_5833.get())) + (0.8 * self.g_FL_5841.get())) + (0.5 * self.g_FS_5842.get())));
        fly_6536 = g_6516.fly_.get();
        cy_6537 = (g_6516.cy_.get() + (if fly_6536.clone().some() { 0.0 } else { g_6516.bob_.get() }));
        y1_6538 = (if ((fo_6526 > 0.35) && !fly_6536.clone().some()) { (gy_6527 + 1) } else { 99 });
        pi_6539 = z_6519.get(0);
        by1_6540 = cy_6537;
        cy_6537 = ((i64f(m::round((cy_6537 * 2.0))) as f64) / 2.0);;
        if (z_6519.get(7) > 0.05) {
            self.f_wing_918(&G_6517, ((X_6525 as f64) + 0.5), cy_6537, s_6518, f_6520, sq_6521, g_6516.wp_.get(), z_6519.get(7), 1, &C_6523, pi_6539, y1_6538);
        }
        if (z_6519.get(9) > 0.05) {
            a_6531 = ((X_6525 as f64) + (((f_6520 * sq_6521) * s_6518) * 1.0));;
            i_2_9243 = 0;;
            'l2: while (i_2_9243 < 2) {
                u_6529 = (a_6531 + (((f_6520 * s_6518) * (5.5 + ((i_2_9243 as f64) * 1.5))) * z_6519.get(9)));;
                v_6530 = (cy_6537 + (s_6518 * ((4.0 + (3.2 * z_6519.get(9))) - (i_2_9243 as f64))));;
                self.f_ln_836((a_6531 - (f_6520 * (i_2_9243 as f64))), (cy_6537 + (3.0 * s_6518)), u_6529, v_6530, &C_6523.d[11].get(), f64::NAN);
                self.f_bar_835(u_6529, (v_6530 - 1.0), 2, 2.0, &C_6523.d[11].get(), f64::NAN);
                self.f_q_834((u_6529 + f_6520), (v_6530 - 2.0), &C_6523.d[11].get(), f64::NAN);
                i_2_9243 = i_2_9243 + 1;
            }
        } else {
            if (((fo_6526 < 0.6) && (z_6519.get(1) < 0.6)) && !fly_6536.clone().some()) {
                i_3_9244 = 0;;
                'l3: while (i_3_9244 < 2) {
                    'c3: {
                        if ((i_3_9244 != 0) && (g_6516.one_.get() > 0.5)) {
                            self.f_q_834(((X_6525 as f64) - (f_6520 * s_6518)), (cy_6537 + (4.0 * s_6518)), &C_6523.d[11].get(), f64::NAN);
                            break 'c3;
                        }
                        a_2_9255 = (((X_6525 as f64) + (((f_6520 * sq_6521) * s_6518) * (if (i_3_9244 != 0) { (-1.2) } else { 0.8 }))) + ((if (i_3_9244 != 0) { 0 } else { 0 }) as f64));;
                        v_3_9263 = m::sin(((g_6516.ph_.get() * 3.141592653589793) + (if (i_3_9244 != 0) { 3.141592653589793 } else { 0.0 })));;
                        b_6532 = g_6516.mv_.get();;
                        u_3_9259 = (a_2_9255 + ((((f_6520 * s_6518) * 2.4) * v_3_9263) * b_6532));;
                        k_4_9250 = ((gy_6527 as f64) - (((m::max(0.0, m::cos(((g_6516.ph_.get() * 3.141592653589793) + (if (i_3_9244 != 0) { 3.141592653589793 } else { 0.0 })))) * b_6532) * 1.6) * s_6518));;
                        k_5_9251 = i64f(m::round(m::min(k_4_9250, (y1_6538 as f64))));;
                        self.f_ln_836(a_2_9255, (cy_6537 + (3.0 * s_6518)), u_3_9259, (k_5_9251 as f64), &C_6523.d[11].get(), f64::NAN);
                        self.f_bar_835((if (f_6520 > 0.0) { u_3_9259 } else { (u_3_9259 - ((if (s_6518 > 0.7) { 2 } else { 1 }) as f64)) }), (k_5_9251 as f64), (if (s_6518 > 0.7) { 3 } else { 2 }), 1.0, &C_6523.d[11].get(), f64::NAN);
                    }
                    i_3_9244 = i_3_9244 + 1;
                }
            }
        }
        self.f_gbody_917(&G_6517, ((X_6525 as f64) + 0.5), cy_6537, s_6518, f_6520, sq_6521, pi_6539, y1_6538, &C_6523, &rim_6534, ra_6535, z_6519.get(7), lx_6533);
        if (((((self.g_S_5821.r().d[31].get() > 0.05) && !fly_6536.clone().some()) && (z_6519.get(7) < 0.1)) && (g_6516.sb_.get() > 0.05)) && (m::abs(pi_6539) < 0.4)) {
            i_4_9245 = (-6);;
            'l4: while (i_4_9245 < 4) {
                if (self.f_hs_831((((i_4_9245 as f64) * 3.7) + (X_6525 as f64))) < g_6516.sb_.get()) {
                    self.f_bar_835(((X_6525 as f64) + ((f_6520 * (i_4_9245 as f64)) * s_6518)), (cy_6537 - (((4.2 * s_6518) * G_6517.pl_.get()) * (if (i_4_9245 < (-3)) { 0.8 } else { 1.0 }))), 1, ((if ((s_6518 > 0.7) && (i_4_9245 > (-5))) { 2 } else { 1 }) as f64), &self.g_P_5822.r().d[2].get(), f64::NAN);
                }
                i_4_9245 = i_4_9245 + 1;
            }
        }
        if (z_6519.get(7) > 0.05) {
            self.f_wing_918(&G_6517, ((X_6525 as f64) + 0.5), cy_6537, s_6518, f_6520, sq_6521, g_6516.wp_.get(), z_6519.get(7), 0, &C_6523, pi_6539, y1_6538);
        }
        x0_6541 = 5.2;
        y0_6542 = 0.6;
        cs_6543 = m::cos(pi_6539);
        sn_6544 = m::sin(pi_6539);
        hx_6545 = z_6519.get(4);
        hy_6546 = (z_6519.get(5) * (if (z_6519.get(5) > 3.0) { G_6517.nl_.get() } else { 1.0 }));
        n_6551 = 9;
        ct_6552 = z_6519.get(2);
        cu_6553 = z_6519.get(3);
        ox_6554 = 0;
        if (sq_6521 < 0.99) {
            ox_2_9268 = 0;;
        }
        i_5_9246 = 0;;
        'l5: while (i_5_9246 <= n_6551) {
            m_6550 = ((i_5_9246 as f64) / (n_6551 as f64));;
            u_4_9260 = (((((1.0 - m_6550) * (1.0 - m_6550)) * x0_6541) + (((2.0 * m_6550) * (1.0 - m_6550)) * ct_6552)) + ((m_6550 * m_6550) * hx_6545));;
            v_4_9264 = (((((1.0 - m_6550) * (1.0 - m_6550)) * y0_6542) + (((2.0 * m_6550) * (1.0 - m_6550)) * cu_6553)) + ((m_6550 * m_6550) * hy_6546));;
            px_6547 = self.f_TX1_922(u_4_9260, v_4_9264, X_6525, f_6520, sq_6521, s_6518, cs_6543, sn_6544);;
            py_6548 = self.f_TY1_923(u_4_9260, v_4_9264, cy_6537, s_6518, sn_6544, cs_6543);;
            wn2_6549 = (if (s_6518 > 0.62) { 2 } else { 1 }).max(i64f(m::round((self.f_lerp_829(4.4, 2.3, m::min(1.0, (m_6550 * 1.5))) * s_6518))));;
            px_2_9270 = i64f(m::round((px_6547 - ((wn2_6549 as f64) / 2.0))));;
            py_2_9272 = i64f(m::round((py_6548 - ((wn2_6549 as f64) / 2.0))));;
            k_6_9252 = (if (m_6550 < 0.22) { C_6523.d[3].get() } else { C_6523.d[4].get() });;
            a_4_9257 = 0;;
            'l6: while (a_4_9257 < wn2_6549) {
                b_3_9267 = 0;;
                'l7: while (b_3_9267 < wn2_6549) {
                    if ((py_2_9272 + b_3_9267) < y1_6538) {
                        cc_6557 = k_6_9252.clone();
                        if (((C_6523.d[5].get()).some() && (m_6550 >= 0.22)) && (if (f_6520 > 0.0) { (a_4_9257 == (wn2_6549 - 1)) } else { (a_4_9257 == 0) })) {
                            cc_6557 = C_6523.d[5].get();;
                        }
                        if (((ra_6535 > 0.02) && (a_4_9257 == (if (lx_6533 > 0) { (wn2_6549 - 1) } else { 0 }))) && (m_6550 > 0.2)) {
                            cc_6557 = self.f_mx_832(&cc_6557, &rim_6534, (ra_6535 * 0.8));;
                        }
                        self.f_q_834(((px_2_9270 + a_4_9257) as f64), ((py_2_9272 + b_3_9267) as f64), &cc_6557, f64::NAN);
                    }
                    b_3_9267 = b_3_9267 + 1;
                }
                a_4_9257 = a_4_9257 + 1;
            }
            i_5_9246 = i_5_9246 + 1;
        }
        u_5_9261 = i64f(m::round((self.f_TX1_922(hx_6545, hy_6546, X_6525, f_6520, sq_6521, s_6518, cs_6543, sn_6544) - 0.5)));;
        v_5_9265 = i64f(m::round(self.f_TY1_923(hx_6545, hy_6546, cy_6537, s_6518, sn_6544, cs_6543)));;
        k_7_9253 = z_6519.get(8);;
        if (sq_6521 < 0.8) {
            k_7_9253 = 4.0;;
        }
        if (v_5_9265 < y1_6538) {
            self.f_head_920(&G_6517, u_5_9261, v_5_9265, f_6520, k_7_9253, (s_6518 > 0.66), &C_6523);
        }
        g_6516.hx_.set((u_5_9261 as f64));;
        g_6516.hy_.set((v_5_9265 as f64));;
        if ((fo_6526 > 0.35) && !fly_6536.clone().some()) {
            k_8_9254 = (9.0 * s_6518);;
            self.f_wbar_903(((X_6525 as f64) - k_8_9254), ((gy_6527 + 1) as f64), (i64f(m::round((2.0 * k_8_9254))) as f64), &self.g_foam_5836.get(), (0.5 * fo_6526));
            i_6_9247 = 1;;
            'l8: while (i_6_9247 < 4) {
                self.f_wbar_903((((X_6525 as f64) - (k_8_9254 * (0.8 - ((i_6_9247 as f64) * 0.14)))) + (i64f(m::round(m::sin(((self.g_t_5825.get() * 1.3) + (i_6_9247 as f64))))) as f64)), (((gy_6527 + 1) + i_6_9247) as f64), (i64f(m::round((k_8_9254 * (1.5 - ((i_6_9247 as f64) * 0.25))))) as f64), &C_6523.d[2].get(), ((if ((gy_6527 > 50) && (X_6525 < 60)) { 0.22 } else { 0.4 }) * fo_6526));
                i_6_9247 = i_6_9247 + 1;
            }
        }
    }

    fn f_splashes_940(&self) {
        let mut i_6667: i64 = 0;
        let mut p_6668: Arr<f64> = <Arr<f64>>::u();
        let mut j_6669: i64 = 0;
        let mut u_6670: f64 = f64::NAN;
        let mut h_6671: f64 = f64::NAN;
        let mut x_6672: f64 = f64::NAN;
        let mut k_6673: f64 = f64::NAN;
        i_6667 = 0;;
        'l1: while (i_6667 < self.g_S_5821.r().sp_.r().len()) {
            'c1: {
                p_6668 = self.g_S_5821.r().sp_.r().get(i_6667);;
                {  let t0 = p_6668.get(2); let t1 = (t0 + self.g_dt_5826.get()); p_6668.set(2, t1);  };
                if ((p_6668.get(2) > 0.95) || (p_6668.get(3) <= 0.0)) {
                    let _ = self.g_S_5821.r().sp_.r().splice(({ let o_ = i_6667; i_6667 = o_ - 1; o_ } as f64), 1.0, vec![]);
                    break 'c1;
                }
                u_6670 = p_6668.get(2);;
                j_6669 = (-4);;
                'l2: while (j_6669 <= 4) {
                    'c2: {
                        k_6673 = p_6668.get(3);;
                        if ((k_6673 < 0.65) && (((j_6669 + 8) % 3) == 1)) {
                            break 'c2;
                        }
                        h_6671 = ((((k_6673 * ((10.0 - ((j_6669.abs() as f64) * 1.3)) + (4.0 * (self.f_hs_831((((j_6669 as f64) * 3.1) + p_6668.get(0))) - 0.5)))) * 4.0) * u_6670) * (1.02 - u_6670));;
                        x_6672 = (p_6668.get(0) + (((j_6669 as f64) * k_6673) * (1.0 + (u_6670 * 2.2))));;
                        if (h_6671 > 1.5) {
                            self.f_ln_836((x_6672 - ((j_6669 as f64) * 0.3)), (p_6668.get(1) - (h_6671 * 0.6)), x_6672, (p_6668.get(1) - h_6671), &self.g_foam_5836.get(), f64::NAN);
                            if ((j_6669 % 2) == 0) {
                                self.f_q_834((x_6672 + ((if (j_6669 > 0) { 1 } else { (-1) }) as f64)), ((p_6668.get(1) - h_6671) - 2.0), &self.g_foam_5836.get(), 0.8);
                            }
                        }
                    }
                    j_6669 = j_6669 + 1;
                }
                if (u_6670 < 0.5) {
                    self.f_wbar_903((p_6668.get(0) - (6.0 * p_6668.get(3))), p_6668.get(1), (i64f(m::round((12.0 * p_6668.get(3)))) as f64), &self.g_foam_5836.get(), 0.9);
                }
            }
            i_6667 = i_6667 + 1;
        }
    }

    fn f_lowFog_943(&self, a_6692: f64, c_6693: &Arr<f64>) {
        let mut x_6694: i64 = 0;
        let mut y_6695: i64 = 0;
        let mut i_6696: i64 = 0;
        let mut tp_6697: f64 = f64::NAN;
        let mut v_6698: f64 = f64::NAN;
        let mut u_6699: f64 = f64::NAN;
        let mut e_6700: f64 = f64::NAN;
        if (a_6692 < 0.02) {
            return;
        }
        u_6699 = (self.g_t_5825.get() * 1.5);
        x_6694 = 0;;
        'l1: while (x_6694 < 128) {
            tp_6697 = ((47.5 + (5.0 * (self.f_vn_841((((x_6694 as f64) + u_6699) * 0.07), 1.0, 51) - 0.5))) + (3.0 * (self.f_vn_841((((x_6694 as f64) + (u_6699 * 1.6)) * 0.19), 5.0, 52) - 0.5)));;
            e_6700 = (0.8 + (0.4 * (self.f_vn_841((((x_6694 as f64) - u_6699) * 0.05), 8.0, 53) - 0.5)));;
            y_6695 = i64f(m::floor(tp_6697));;
            'l2: while (y_6695 < 64) {
                v_6698 = (((a_6692 * e_6700) * (if ((y_6695 as f64) < (tp_6697 + 2.0)) { 0.45 } else { (if ((y_6695 as f64) < (tp_6697 + 4.0)) { 0.75 } else { 1.0 }) })) * (if (y_6695 > 57) { (1.0 - (((y_6695 - 57) as f64) * 0.02)) } else { 1.0 }));;
                i_6696 = (((y_6695 * 128) + x_6694) * 3);;
                { let t0 = self.g_F_5769.get(); let t1 = i_6696; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6693.get(0) - (self.g_F_5769.r().geti(i_6696) as f64)) * v_6698)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5769.get(); let t5 = (i_6696 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6693.get(1) - (self.g_F_5769.r().geti((i_6696 + 1)) as f64)) * v_6698)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5769.get(); let t9 = (i_6696 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6693.get(2) - (self.g_F_5769.r().geti((i_6696 + 2)) as f64)) * v_6698)); t8.set(t9, t11);  };
                y_6695 = y_6695 + 1;
            }
            x_6694 = x_6694 + 1;
        }
    }

    fn f_breaths_941(&self) {
        let mut g_6675: R<S12> = <R<S12>>::u();
        let mut i_6676: i64 = 0;
        let mut p_6677: Arr<f64> = <Arr<f64>>::u();
        let mut on_6678: bool = false;
        let mut u_6679: f64 = f64::NAN;
        let mut c_6680: Arr<f64> = <Arr<f64>>::u();
        let mut X_6681: f64 = f64::NAN;
        let mut Y_6682: f64 = f64::NAN;
        let mut L_6683: i64 = 0;
        let mut i_3_9306: i64 = 0;
        on_6678 = (((self.g_w_5823.r().get(4) + self.g_w_5823.r().get(9)) + (0.6 * self.g_w_5823.r().get(8))) > 0.5);
        c_6680 = self.f_mx_832(&self.g_P_5822.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.4);
        if on_6678 {
            i_6676 = 0;;
            'l1: while (i_6676 < 6) {
                g_6675 = self.g_S_5821.r().G_.r().get((self.g_GID_5893.get(i_6676).0 as f64));;
                {  let t0 = g_6675.pu_.get(); let t1 = (t0 - self.g_dt_5826.get()); g_6675.pu_.set(t1);  };
                if ((((g_6675.pu_.get() < 0.0) && !g_6675.fly_.get().some()) && (g_6675.z_.r().get(8) != 5.0)) && (g_6675.z_.r().get(8) != 2.0)) {
                    {  let t2 = (2.6 + (2.6 * self.f_hs_831(((i64f(m::floor(self.g_t_5825.get())) as f64) + (g_6675.s_.get() * 9.0))))); g_6675.pu_.set(t2); };
                    let _ = self.g_S_5821.r().pf_.r().push(Arr::<f64>::of(vec![(g_6675.hx_.get() + (g_6675.f_.get() * 5.0)), g_6675.hy_.get(), 0.0, (if (g_6675.z_.r().get(8) == 3.0) { (-g_6675.f_.get()) } else { g_6675.f_.get() }), g_6675.s_.get()]));
                }
                i_6676 = i_6676 + 1;
            }
        }
        i_3_9306 = 0;;
        'l2: while (i_3_9306 < self.g_S_5821.r().pf_.r().len()) {
            'c2: {
                p_6677 = self.g_S_5821.r().pf_.r().get(i_3_9306);;
                {  let t3 = p_6677.get(2); let t4 = (t3 + self.g_dt_5826.get()); p_6677.set(2, t4);  };
                u_6679 = (p_6677.get(2) / 1.9);;
                if (u_6679 > 1.0) {
                    let _ = self.g_S_5821.r().pf_.r().splice(({ let o_ = i_3_9306; i_3_9306 = o_ - 1; o_ } as f64), 1.0, vec![]);
                    break 'c2;
                }
                X_6681 = ((p_6677.get(0) + (((p_6677.get(3) * u_6679) * 6.0) * p_6677.get(4))) + ((u_6679 * self.g_WIND_5840.get()) * 5.0));
                Y_6682 = (p_6677.get(1) - (u_6679 * 3.0));
                L_6683 = (1 + i64f(m::round(((3.5 * m::min(1.0, (u_6679 * 2.0))) * p_6677.get(4)))));
                self.f_bar_835(X_6681, Y_6682, L_6683, 1.0, &c_6680, (0.9 * (1.0 - u_6679)));
                self.f_bar_835(((X_6681 + p_6677.get(3)) + 1.0), (Y_6682 - 1.0), 1.max((L_6683 - 2)), 1.0, &c_6680, (0.8 * (1.0 - u_6679)));
                if (u_6679 > 0.3) {
                    self.f_q_834((X_6681 + (p_6677.get(3) * 3.0)), (Y_6682 + 1.0), &c_6680, (0.6 * (1.0 - u_6679)));
                }
            }
            i_3_9306 = i_3_9306 + 1;
        }
    }

    fn f_shade_944(&self, x_6701: i64, y_6702: i64) -> f64 {
        return self.f_sm_830(((m::sin((((((x_6701 as f64) + (((y_6702 - 32) as f64) * 0.9)) - self.g_S_5821.r().d[20].get()) * 6.283185307179586) / 118.0)) + (0.2 * m::sin(((((x_6701 as f64) - self.g_S_5821.r().d[20].get()) * 0.29) + ((y_6702 as f64) * 0.4))))) + (0.14 * m::sin(((((x_6701 as f64) - self.g_S_5821.r().d[20].get()) * 0.15) - ((y_6702 as f64) * 0.33))))), 0.0, 0.2);
    }

    fn f_cloudShade_945(&self) {
        let mut a_6703: f64 = f64::NAN;
        let mut x_6704: i64 = 0;
        let mut y_6705: i64 = 0;
        let mut v_6706: f64 = f64::NAN;
        let mut n_6707: i64 = 0;
        a_6703 = (self.g_w_5823.r().get(1) * (((0.3 * self.g_wd_5829.get()) + (0.3 * self.g_wn_5831.get())) + (0.24 * self.g_wu_5830.get())));
        if (a_6703 < 0.02) {
            return;
        }
        y_6705 = (31 - 5);;
        'l1: while (y_6705 < 64) {
            x_6704 = 0;;
            'l2: while (x_6704 < 128) {
                'c2: {
                    v_6706 = (self.f_shade_944(x_6704, y_6705) * a_6703);;
                    if (v_6706 < 0.01) {
                        break 'c2;
                    }
                    n_6707 = (((y_6705 * 128) + x_6704) * 3);;
                    { let t0 = self.g_F_5769.get(); let t1 = n_6707; let t2 = t0.geti(t1); let t3 = ((t2 as f64) * (1.0 - (v_6706 * 1.1))); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5769.get(); let t5 = (n_6707 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) * (1.0 - v_6706)); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5769.get(); let t9 = (n_6707 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) * (1.0 - (v_6706 * 0.68))); t8.set(t9, t11);  };
                    { let t12 = self.g_F_5769.get(); let t13 = (n_6707 + 3); let t14 = t12.geti(t13); let t15 = ((t14 as f64) * (1.0 - (v_6706 * 1.1))); t12.set(t13, t15);  };
                    { let t16 = self.g_F_5769.get(); let t17 = (n_6707 + 4); let t18 = t16.geti(t17); let t19 = ((t18 as f64) * (1.0 - v_6706)); t16.set(t17, t19);  };
                    { let t20 = self.g_F_5769.get(); let t21 = (n_6707 + 5); let t22 = t20.geti(t21); let t23 = ((t22 as f64) * (1.0 - (v_6706 * 0.68))); t20.set(t21, t23);  };
                }
                x_6704 = (x_6704 + 2);;
            }
            y_6705 = y_6705 + 1;
        }
    }

    fn f_fluff_950(&self) {
        let mut a_6745: f64 = f64::NAN;
        let mut i_6746: i64 = 0;
        let mut u_6747: f64 = f64::NAN;
        let mut x_6748: f64 = f64::NAN;
        let mut y_6749: f64 = f64::NAN;
        a_6745 = self.g_w_5823.r().get(2);
        if (a_6745 < 0.05) {
            return;
        }
        i_6746 = 0;;
        'l1: while (i_6746 < 16) {
            'c1: {
                if (self.f_hs_831(((i_6746 as f64) * 3.3)) > a_6745) {
                    break 'c1;
                }
                u_6747 = self.f_mod_833((((self.g_S_5821.r().d[22].get() * 0.03) * (0.8 + (0.5 * self.f_hs_831((i_6746 as f64))))) + self.f_hs_831(((i_6746 as f64) * 7.7))), 1.0);;
                x_6748 = (-6.0 + (u_6747 * 142.0));;
                y_6749 = (((26.0 + (self.f_hs_831((((i_6746 as f64) * 5.1) + (i64f(m::floor((self.g_S_5821.r().d[22].get() * 0.03))) as f64))) * 0.0)) + (((i_6746 * 11) % 27) as f64)) + (3.0 * m::sin(((u_6747 * 14.0) + (i_6746 as f64)))));;
                if (y_6749 < 20.0) {
                    break 'c1;
                }
                if ((i_6746 % 4) == 0) {
                    self.f_bar_835(x_6748, y_6749, 3, 1.0, &self.g_P_5822.r().d[2].get(), f64::NAN);
                    self.f_q_834((x_6748 - 1.0), (y_6749 - 1.0), &self.g_P_5822.r().d[2].get(), 0.8);
                } else {
                    self.f_q_834(x_6748, y_6749, &self.g_P_5822.r().d[13].get(), f64::NAN);
                    self.f_q_834((x_6748 - 1.0), y_6749, &self.g_P_5822.r().d[13].get(), 0.6);
                }
            }
            i_6746 = i_6746 + 1;
        }
    }

    fn f_live_947(&self, id_6714: Sym, qn_6715: f64) -> bool {
        return ((qn_6715 > 0.01) || (self.g_S_5821.r().LV_.r().get((id_6714.0 as f64)) >= (self.g_S_5821.r().d[3].get() - 1.0)));
    }

    fn f_drops_946(&self, id_6708: Sym, i_6709: f64, lap_6710: f64, qn_6711: f64) -> f64 {
        let mut a_6712: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6713: Arr<f64> = <Arr<f64>>::u();
        a_6712 = { let t0 = self.g_S_5821.r().DF_.r().get((id_6708.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_S_5821.r().DF_.get()); let t2 = id_6708; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6713 = a_6712.getf(i_6709);
        if !e_6713.clone().some() {
            e_6713 = { let t4 = i_6709; let t5 = Arr::<f64>::of(vec![lap_6710, { let t6 = self.g_S_5821.r().d[30].get(); if tr(t6) { ((self.f_hs_831(((i_6709 * 5.3) + 2.0)) < qn_6711) as i64 as f64) } else { t6 } }]); a_6712.setf(t4, t5.clone()); t5 };;
        } else {
            if !same(e_6713.get(0), lap_6710) {
                e_6713.set(0, lap_6710);;
                {  let t7 = ((self.f_hs_831((((i_6709 * 5.3) + 2.0) + (lap_6710 * 0.7))) < qn_6711) as i64 as f64); e_6713.set(1, t7); };
            }
        }
        if tr(e_6713.get(1)) {
            self.g_S_5821.r().LV_.r().set((id_6708.0 as f64), self.g_S_5821.r().d[3].get());;
        }
        return e_6713.get(1);
    }

    fn f_streaks_948(&self, id_6716: Sym, n_6717: i64, qn_6718: f64, v0_6719: i64, v1_6720: i64, sl_6721: f64, len_6722: i64, pale_6723: &Arr<f64>, dk_6724: &Arr<f64>, a0_6725: f64, a1_6726: f64) {
        let mut i_6727: i64 = 0;
        let mut v_6728: i64 = 0;
        let mut u_6729: f64 = f64::NAN;
        let mut l_6730: i64 = 0;
        let mut y_6731: i64 = 0;
        let mut x_6732: i64 = 0;
        let mut j_6733: i64 = 0;
        if !self.f_live_947(id_6716, qn_6718) {
            return;
        }
        i_6727 = 0;;
        'l1: while (i_6727 < n_6717) {
            'c1: {
                v_6728 = (if ((i_6727 % 3) != 0) { v0_6719 } else { v1_6720 });;
                u_6729 = (((self.g_t_5825.get() * (v_6728 as f64)) / 90.0) + (((i_6727 as f64) * 0.618034) % 1.0));;
                l_6730 = i64f(m::floor(u_6729));;
                if !tr(self.f_drops_946(id_6716, (i_6727 as f64), (l_6730 as f64), qn_6718)) {
                    break 'c1;
                }
                y_6731 = (i64f(m::floor(((u_6729 - (l_6730 as f64)) * 90.0))) - 15);;
                x_6732 = i64f(m::floor(((self.f_hs_831((((i_6727 as f64) * 1.9) + ((l_6730 as f64) * 3.7))) * (128.0 + (sl_6721 * 78.0))) - (((y_6731 + 15) as f64) * sl_6721))));;
                if (y_6731 > (62 - ((i_6727 * 7) % 14))) {
                    break 'c1;
                }
                j_6733 = 0;;
                'l2: while (j_6733 < (len_6722 - (if ((i_6727 % 3) != 0) { 0 } else { 3 }))) {
                    self.f_q_834(((x_6732 - i64f(m::floor(((j_6733 as f64) * sl_6721)))) as f64), ((y_6731 + j_6733) as f64), &(if ((i_6727 % 3) != 0) { pale_6723.clone() } else { dk_6724.clone() }), (if ((i_6727 % 3) != 0) { a0_6725 } else { a1_6726 }));
                    j_6733 = j_6733 + 1;
                }
            }
            i_6727 = i_6727 + 1;
        }
    }

    fn f_fall_949(&self) {
        let mut pale_6734: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6735: Arr<f64> = <Arr<f64>>::u();
        let mut i_6736: i64 = 0;
        let mut u_6737: f64 = f64::NAN;
        let mut l_6738: i64 = 0;
        let mut x_6739: f64 = f64::NAN;
        let mut y_6740: i64 = 0;
        let mut v_6741: f64 = f64::NAN;
        let mut a_6742: f64 = f64::NAN;
        let mut j_6743: i64 = 0;
        let mut gy_6744: f64 = f64::NAN;
        let mut i_3_9331: i64 = 0;
        let mut i_4_9332: i64 = 0;
        let mut u_2_9333: f64 = f64::NAN;
        let mut u_4_9335: f64 = f64::NAN;
        let mut u_5_9336: f64 = f64::NAN;
        let mut l_3_9338: i64 = 0;
        let mut l_4_9339: i64 = 0;
        let mut x_3_9341: i64 = 0;
        let mut x_4_9342: f64 = f64::NAN;
        let mut j_2_9344: f64 = f64::NAN;
        let mut j_4_9346: i64 = 0;
        let mut v_3_9348: i64 = 0;
        let mut v_4_9349: f64 = f64::NAN;
        let mut y_3_9352: f64 = f64::NAN;
        pale_6734 = self.f_mx_832(&self.g_foam_5836.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5829.get()));
        dk_6735 = self.f_mx_832(&self.g_P_5822.r().d[0].get(), &self.g_ik_5835.get(), 0.35);
        self.f_streaks_948(Sym(133), 72, self.g_r_5824.r().get(5), 66, 56, 0.3, 9, &pale_6734, &dk_6735, 0.62, 0.45);
        self.f_streaks_948(Sym(155), 128, self.g_r_5824.r().get(6), 108, 88, 0.0, 14, &pale_6734, &dk_6735, 0.5, 0.3);
        self.f_streaks_948(Sym(156), 104, self.g_r_5824.r().get(11), 96, 80, 0.92, 9, &pale_6734, &dk_6735, 0.56, 0.42);
        if self.f_live_947(Sym(157), self.g_r_5824.r().get(7)) {
            i_6736 = 0;;
            'l1: while (i_6736 < 50) {
                'c1: {
                    u_6737 = ((self.g_t_5825.get() * (0.95 + (((i_6736 % 5) as f64) * 0.06))) + (((i_6736 as f64) * 0.618034) % 1.0));;
                    l_6738 = i64f(m::floor(u_6737));;
                    if !tr(self.f_drops_946(Sym(157), (i_6736 as f64), (l_6738 as f64), self.g_r_5824.r().get(7))) {
                        break 'c1;
                    }
                    u_6737 = (u_6737 - (l_6738 as f64));;
                    x_6739 = (self.f_hs_831((((i_6736 as f64) * 1.9) + ((l_6738 as f64) * 3.7))) * 134.0);;
                    gy_6744 = (38.0 + (self.f_hs_831((((i_6736 as f64) * 2.3) + (l_6738 as f64))) * 23.0));;
                    j_6743 = 0;;
                    'l2: while (j_6743 < self.g_S_5821.r().HB_.r().len()) {
                        if ((m::abs(((x_6739 - 5.0) - self.g_S_5821.r().HB_.r().at(j_6743)[0])) < self.g_S_5821.r().HB_.r().at(j_6743)[1]) && (gy_6744 > self.g_S_5821.r().HB_.r().at(j_6743)[2])) {
                            gy_6744 = m::min(gy_6744, self.g_S_5821.r().HB_.r().at(j_6743)[2]);;
                        }
                        j_6743 = j_6743 + 1;
                    }
                    v_6741 = 0.62;;
                    if (u_6737 < v_6741) {
                        a_6742 = (-4.0 + (((gy_6744 + 4.0) * u_6737) / v_6741));;
                        j_2_9344 = (x_6739 - ((5.0 * u_6737) / v_6741));;
                    } else {
                        if ((gy_6744 > 40.0) && (self.f_wet1_901((x_6739 - 5.0), gy_6744) != 0)) {
                            if (u_6737 < 0.8) {
                                self.f_bar_835((x_6739 - 7.0), gy_6744, 5, 1.0, &self.g_foam_5836.get(), 0.7);
                                self.f_q_834((x_6739 - 5.0), (gy_6744 - 2.0), &self.g_foam_5836.get(), f64::NAN);
                            }
                            break 'c1;
                        }
                        u_2_9333 = ((u_6737 - v_6741) / (1.0 - v_6741));;
                        a_6742 = (gy_6744 - (((26.0 * u_2_9333) * (1.0 - u_2_9333)) * (0.6 + (0.6 * self.f_hs_831((i_6736 as f64))))));;
                        j_2_9344 = ((x_6739 - 5.0) + (((self.f_hs_831((((i_6736 * 3) + l_6738) as f64)) - 0.6) * 9.0) * u_2_9333));;
                    }
                    self.f_bar_835(j_2_9344, a_6742, 2, 2.0, &pale_6734, f64::NAN);
                }
                i_6736 = i_6736 + 1;
            }
        }
        if self.f_live_947(Sym(158), self.g_r_5824.r().get(8)) {
            i_3_9331 = 0;;
            'l3: while (i_3_9331 < 72) {
                'c3: {
                    v_3_9348 = (if ((i_3_9331 % 2) != 0) { 40 } else { 54 });;
                    u_4_9335 = (((self.g_t_5825.get() * (v_3_9348 as f64)) / 84.0) + (((i_3_9331 as f64) * 0.618034) % 1.0));;
                    l_3_9338 = i64f(m::floor(u_4_9335));;
                    if !tr(self.f_drops_946(Sym(158), (i_3_9331 as f64), (l_3_9338 as f64), self.g_r_5824.r().get(8))) {
                        break 'c3;
                    }
                    y_6740 = (i64f(m::floor(((u_4_9335 - (l_3_9338 as f64)) * 84.0))) - 10);;
                    x_3_9341 = i64f(m::floor(((self.f_hs_831((((i_3_9331 as f64) * 1.9) + ((l_3_9338 as f64) * 3.7))) * 160.0) - (((y_6740 + 10) as f64) * 0.42))));;
                    if (y_6740 > (62 - ((i_3_9331 * 7) % 14))) {
                        break 'c3;
                    }
                    if ((i_3_9331 % 2) != 0) {
                        self.f_q_834((x_3_9341 as f64), (y_6740 as f64), &pale_6734, 0.9);
                        self.f_q_834(((x_3_9341 + 1) as f64), (y_6740 as f64), &pale_6734, 0.9);
                        self.f_q_834((x_3_9341 as f64), ((y_6740 + 1) as f64), &pale_6734, 0.7);
                    } else {
                        j_4_9346 = 0;;
                        'l4: while (j_4_9346 < 4) {
                            self.f_q_834(((x_3_9341 - i64f(m::floor(((j_4_9346 as f64) * 0.5)))) as f64), ((y_6740 + j_4_9346) as f64), &pale_6734, 0.55);
                            j_4_9346 = j_4_9346 + 1;
                        }
                    }
                }
                i_3_9331 = i_3_9331 + 1;
            }
        }
        if self.f_live_947(Sym(135), self.g_r_5824.r().get(9)) {
            i_4_9332 = 0;;
            'l5: while (i_4_9332 < 80) {
                'c5: {
                    v_4_9349 = (6.5 + ((i_4_9332 % 6) as f64));;
                    u_5_9336 = (((self.g_t_5825.get() * v_4_9349) / 74.0) + (((i_4_9332 as f64) * 0.7549) % 1.0));;
                    l_4_9339 = i64f(m::floor(u_5_9336));;
                    if !tr(self.f_drops_946(Sym(135), (i_4_9332 as f64), (l_4_9339 as f64), self.g_r_5824.r().get(9))) {
                        break 'c5;
                    }
                    y_3_9352 = (((u_5_9336 - (l_4_9339 as f64)) * 74.0) - 4.0);;
                    x_4_9342 = ((((self.f_hs_831((((i_4_9332 as f64) * 1.9) + ((l_4_9339 as f64) * 3.7))) * 134.0) - 2.0) + (m::sin(((self.g_t_5825.get() * 0.7) + (i_4_9332 as f64))) * 2.4)) - (y_3_9352 * 0.08));;
                    if (y_3_9352 > ((62 - ((i_4_9332 * 7) % 14)) as f64)) {
                        break 'c5;
                    }
                    if ((i_4_9332 % 5) < 2) {
                        self.f_bar_835(x_4_9342, y_3_9352, 2, 2.0, &pale_6734, f64::NAN);
                    } else {
                        self.f_q_834(x_4_9342, y_3_9352, &pale_6734, 0.95);
                    }
                }
                i_4_9332 = i_4_9332 + 1;
            }
        }
    }

    fn f_anon_962(&self, c_6781: &R<S9>, o_6782: &R<S0>) {
        let mut ff_6783: f64 = f64::NAN;
        let mut fc_6784: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6785: f64 = f64::NAN;
        let mut i_6786: i64 = 0;
        let mut L_6787: R<S12> = <R<S12>>::u();
        let mut ids_6789: Arr<Sym> = <Arr<Sym>>::u();
        let mut i_2_9367: i64 = 0;
        self.f_begin_958(&c_6781, &o_6782);
        ff_6783 = self.g_w_5823.r().get(4);
        fc_6784 = self.f_mx_832(&self.g_P_5822.r().d[4].get(), &self.g_P_5822.r().d[5].get(), 0.4);
        hz_6785 = ((self.g_r_5824.r().get(6) * 0.28) + (self.g_r_5824.r().get(5) * 0.08));
        self.f_sky_877();
        self.f_skein_892();
        self.f_hills_894();
        self.f_house_895();
        self.f_farReeds_896();
        self.f_ground_900();
        self.f_water_905();
        self.f_veil_942(20, 46, ((0.62 * ff_6783) + hz_6785), &fc_6784);
        self.f_geese_930();
        self.f_reeds_909(&self.g_RM_5808, 0);
        self.f_path_907();
        self.f_boat_908();
        self.f_veil_942(24, 47, (0.52 * ff_6783), &fc_6784);
        self.f_streak_939();
        ids_6789 = Arr::<Sym>::of(vec![Sym(73), Sym(89), Sym(72), Sym(78), Sym(68), Sym(91)]);;
        let _ = ids_6789.clone().sort(|b0_: Sym, b1_: Sym| -> f64 { let mut a_6790: Sym = b0_; let mut b_6791: Sym = b1_;         return (self.f_zy_959(&self.g_S_5821.r().G_.r().get((a_6790.0 as f64))) - self.f_zy_959(&self.g_S_5821.r().G_.r().get((b_6791.0 as f64))));
 });
        i_6786 = 0;;
        'l1: while (i_6786 < 6) {
            L_6787 = self.g_S_5821.r().G_.r().get((ids_6789.get(i_6786).0 as f64));;
            self.f_drawGoose_921(ids_6789.get(i_6786), &L_6787);
            let _ = self.g_S_5821.r().HB_.r().push([L_6787.x_.get(), (7.0 * L_6787.s_.get()), (L_6787.cy_.get() - (5.0 * L_6787.s_.get()))]);
            i_6786 = i_6786 + 1;
        }
        self.f_splashes_940();
        self.f_lowFog_943(ff_6783, &fc_6784);
        self.f_breaths_941();
        self.f_cloudShade_945();
        self.f_fluff_950();
        self.f_reeds_909(&self.g_RL_5809, 1);
        self.f_reeds_909(&self.g_RR_5810, 2);
        if (ff_6783 > 0.02) {
            self.f_veil_942(48, 68, (0.6 * ff_6783), &fc_6784);
        }
        i_2_9367 = 0;;
        'l2: while (i_2_9367 < self.g_GL_5837.len()) {
            self.f_glo_839(self.g_GL_5837.at(i_2_9367)._0_.get(), self.g_GL_5837.at(i_2_9367)._1_.get(), self.g_GL_5837.at(i_2_9367)._2_.get(), &self.g_GL_5837.at(i_2_9367)._3_.get(), self.g_GL_5837.at(i_2_9367)._4_.get());
            i_2_9367 = i_2_9367 + 1;
        }
        self.f_fall_949();
        self.g_S_5821.r().d[29].set(0.0);;
    }

    fn f___frame_966(&self, op_6793: f64, t_6794: f64, dt_6795: f64, tod_6796: Sym, wx_6797: Sym, wind_6798: f64, page_6799: Sym, haze_6800: f64, lights_6801: bool, k_6802: f64, tt_6803: f64, p_6804: f64) {
        let mut o_6805: R<S0> = <R<S0>>::u();
        let mut a_6806: R<S1> = <R<S1>>::u();
        let mut q_6807: R<S2> = <R<S2>>::u();
        let mut q_2_9369: R<S2> = <R<S2>>::u();
        let mut q_4_9371: R<S2> = <R<S2>>::u();
        let mut a_2_9372: R<S1> = <R<S1>>::u();
        let mut a_3_9373: R<S1> = <R<S1>>::u();
        let mut a_4_9374: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_965();
        }
        if (op_6793 == 9.0) {
            self.f_anon_611();
            self.g___c_313.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), mlg_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6805 = R::new(S0 { tod_: Cell::new(tod_6796), wx_: Cell::new(wx_6797), wind_: Cell::new(wind_6798), haze_: Cell::new(haze_6800), lights_: Cell::new(lights_6801), future_: Cell::new(wx_6797), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6799) });
        self.g___c_313.t_.set(t_6794);;
        self.g___c_313.dt_.set(dt_6795);;
        if (op_6793 == 1.0) {
            q_6807 = self.f_evCtx_154(&o_6805, &self.g___c_313);;
            a_6806 = R::new(S1 { d_: JC::new(self.g___evd_317.getf(k_6802)), t0_: Cell::new(t_6794), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6803), skip_: Cell::new(false) });;
            self.g___c_313.st_.r().ev_.r().act_.set(a_6806.clone());;
            if (a_6806.d_.r().start_.get()).some() {
                self.call4((a_6806.d_.r().start_.get()), &a_6806.clone(), &q_6807.clone(), &self.g___c_313.clone());
            }
            self.g___skip_315.set(a_6806.skip_.get());;
            self.g___dur_316.set(a_6806.dur_.get());;
            if a_6806.skip_.get() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6793 == 2.0) {
            a_2_9372 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_2_9372.clone().some() {
                a_2_9372.tt_.set(tt_6803);;
                a_2_9372.p_.set(p_6804);;
                if (a_2_9372.d_.r().draw_.get()).some() {
                    q_2_9369 = self.f_evCtx_154(&o_6805, &self.g___c_313);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call5((a_2_9372.d_.r().draw_.get()), &a_2_9372.clone(), &q_2_9369.clone(), &self.g___c_313.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6793 == 3.0) {
            a_3_9373 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_3_9373.clone().some() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9373.d_.r().end_.get()).some() {
                    q_4_9371 = self.f_evCtx_154(&o_6805, &self.g___c_313);;
                    self.call6((a_3_9373.d_.r().end_.get()), &a_3_9373.clone(), &q_4_9371.clone(), &self.g___c_313.clone());
                }
            }
            return;
        }
        a_4_9374 = self.g___c_313.st_.r().ev_.r().act_.get();;
        if a_4_9374.clone().some() {
            a_4_9374.tt_.set(tt_6803);;
            a_4_9374.p_.set(p_6804);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_962(&self.g___c_313, &o_6805);
        self.f_noClip_19();
    }

    fn f_cyc_735(&self, y_5133: f64) -> f64 {
        return (m::log((2.3 + ((y_5133 - 41.0) * 0.3))) / 0.3);
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4951 = self.g_BEND_4951.sl();
        let l_g_PH_4948 = self.g_PH_4948.sl();
        let l_g_AM_4949 = self.g_AM_4949.sl();
        self.g_y_5143.set(41);;
        'l1: while (self.g_y_5143.get() < 64) {
            self.g_x_5142.set(0);;
            'l2: while (self.g_x_5142.get() < 128) {
                self.g_i_5144.set(((self.g_y_5143.get() * 128) + self.g_x_5142.get()));;
                { let t0 = self.g_i_5144.get(); let t1 = ((self.f_cyc_735(((self.g_y_5143.get() as f64) + 0.5)) + l_g_BEND_4951.get(self.g_x_5142.get())) + 40.0); l_g_PH_4948.set(t0, t1); };
                self.g_v_5146.set((0.5 + ((0.5 * m::sin((((self.g_x_5142.get() as f64) * (0.5 - (((self.g_y_5143.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5143.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5142.get() as f64) * 0.11) + ((self.g_y_5143.get() as f64) * 1.3))))));;
                l_g_AM_4949.set(self.g_i_5144.get(), (0.35 + (0.75 * self.g_v_5146.get())));;
                self.g_x_5142.set(self.g_x_5142.get() + 1);
            }
            self.g_y_5143.set(self.g_y_5143.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_722(&self, n_5076: f64) -> f64 {
        let mut n_2_8560: f64 = f64::NAN;
        n_2_8560 = (m::sin(((n_5076 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8560 - (i64f(m::floor(n_2_8560)) as f64));
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4952 = self.g_NZ_4952.sl();
        self.g_i_5144.set(0);;
        'l1: while (self.g_i_5144.get() < 8192) {
            { let t0 = self.g_i_5144.get(); let t1 = self.f_hs_722(((self.g_i_5144.get() as f64) * 1.37)); l_g_NZ_4952.set(t0, t1); };
            self.g_i_5144.set(self.g_i_5144.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_899(&self) {
        let l_g_HSH_5876 = self.g_HSH_5876.sl();
        let mut i_6265: i64 = 0;
        i_6265 = 0;
        'l1: while (i_6265 < (128 * 64)) {
            { let t0 = i_6265; let t1 = self.f_hs_831(((i_6265 as f64) * 1.37)); l_g_HSH_5876.set(t0, t1); };
            i_6265 = i_6265 + 1;
        }
    }

    fn f_anon_898(&self) {
        self.f_anon_899();
    }

    fn call2(&self, f_: u16) {
        match f_ {
            898 => { self.f_anon_898(); },
            _ => undef_fn(f_),
        }
    }

    fn f_fbm_842(&self, x_6019: f64, y_6020: f64, s_6021: i64) -> f64 {
        return (((((self.f_vn_841(x_6019, y_6020, s_6021) * 0.5) + (self.f_vn_841((x_6019 * 2.1), (y_6020 * 2.1), (s_6021 + 3)) * 0.27)) + (self.f_vn_841((x_6019 * 4.3), (y_6020 * 4.3), (s_6021 + 7)) * 0.15)) + (self.f_vn_841((x_6019 * 8.7), (y_6020 * 8.7), (s_6021 + 11)) * 0.08)) - 0.5);
    }

    fn f_anon_849(&self) {
        let l_g_GH_5799 = self.g_GH_5799.sl();
        let l_g_IC_5800 = self.g_IC_5800.sl();
        let l_g_TX_5801 = self.g_TX_5801.sl();
        let l_g_SC_5802 = self.g_SC_5802.sl();
        let mut y_6032: i64 = 0;
        let mut i_6033: i64 = 0;
        let mut b_6034: f64 = f64::NAN;
        let mut it_6035: f64 = f64::NAN;
        let mut is_6036: f64 = f64::NAN;
        let mut d_6037: f64 = f64::NAN;
        let mut pd_6038: f64 = f64::NAN;
        y_6032 = 0;
        'l1: while (y_6032 < 64) {
            self.g_x_6028.set(0);;
            'l2: while (self.g_x_6028.get() < 128) {
                i_6033 = ((y_6032 * 128) + self.g_x_6028.get());
                b_6034 = ((((y_6032 as f64) - self.g_YB_5798.get(self.g_x_6028.get())) * 0.9) + ((((self.g_x_6028.get() - 64) as f64) * 0.045) * ((if ((y_6032 as f64) > self.g_YB_5798.get(self.g_x_6028.get())) { 1 } else { 0 }) as f64)));
                it_6035 = (self.f_lerp_829(43.0, 37.0, self.f_sm_830((self.g_x_6028.get() as f64), 86.0, 97.0)) + (self.f_vn_841(((self.g_x_6028.get() as f64) * 0.4), 9.0, 7) - 0.5));
                is_6036 = (if (y_6032 < 47) { (m::min((((y_6032 as f64) - it_6035) * 1.2), (((41.8 + (((self.g_x_6028.get() - 90) as f64) * 0.02)) - (y_6032 as f64)) * 1.6)) + ((if (self.g_x_6028.get() > 96) { 1.4 } else { 0.0 }) * ((if (((y_6032 as f64) >= it_6035) && (y_6032 < 42)) { 1 } else { 0 }) as f64))) } else { -9.0 });
                l_g_GH_5799.set(i_6033, m::max(b_6034, is_6036));;
                d_6037 = m::min(m::min(m::max(0.0, (self.g_YB_5798.get(self.g_x_6028.get()) - (y_6032 as f64))), (m::max(0.0, (m::abs(((y_6032 as f64) - 39.5)) - 2.0)) + (0.max((92 - self.g_x_6028.get())) as f64))), (if (self.g_x_6028.get() < 14) { (m::max(0.0, (((y_6032 - 49).abs() as f64) - 1.5)) + ((0.max((self.g_x_6028.get() - 6)) as f64) * 0.8)) } else { 99.0 }));
                { let t0 = i_6033; let t1 = m::max(0.02, (((d_6037 / 24.0) + (0.5 * self.f_fbm_842(((self.g_x_6028.get() as f64) * 0.07), ((y_6032 as f64) * 0.16), 12))) + 0.1)); l_g_IC_5800.set(t0, t1); };
                if (l_g_IC_5800.get(i_6033) > 0.6) {
                    l_g_IC_5800.set(i_6033, (0.6 + (0.38 * (1.0 - m::exp(((-(l_g_IC_5800.get(i_6033) - 0.6)) * 0.9))))));;
                }
                if (y_6032 < 38) {
                    { let t2 = i_6033; let t3 = ((1.3 - (if (y_6032 > 35) { (((y_6032 - 35) as f64) * 0.12) } else { 0.0 })) + (0.25 * self.f_fbm_842(((self.g_x_6028.get() as f64) * 0.06), ((y_6032 as f64) * 0.3), 5))); l_g_IC_5800.set(t2, t3); };
                }
                pd_6038 = m::sqrt((((((self.g_x_6028.get() - 70) * (self.g_x_6028.get() - 70)) as f64) / 260.0) + ((((y_6032 as f64) - 48.6) * ((y_6032 as f64) - 48.6)) / 9.0)));
                if (pd_6038 < 1.25) {
                    { let t4 = i_6033; let t5 = m::max(l_g_IC_5800.get(i_6033), ((1.6 - (pd_6038 * 0.55)) + (0.5 * self.f_fbm_842(((self.g_x_6028.get() as f64) * 0.12), ((y_6032 as f64) * 0.3), 8)))); l_g_IC_5800.set(t4, t5); };
                }
                { let t6 = i_6033; let t7 = (self.f_fbm_842(((self.g_x_6028.get() as f64) * 0.06), ((y_6032 as f64) * 0.32), 21) + 0.5); l_g_TX_5801.set(t6, t7); };
                { let t8 = i_6033; let t9 = self.f_clamp_828((0.5 + (1.1 * self.f_fbm_842(((self.g_x_6028.get() as f64) * 0.09), ((y_6032 as f64) * 0.34), 31))), 0.03, 0.98); l_g_SC_5802.set(t8, t9); };
                self.g_x_6028.set(self.g_x_6028.get() + 1);
            }
            y_6032 = y_6032 + 1;
        }
    }

    fn call3(&self, f_: u16) {
        match f_ {
            849 => { self.f_anon_849(); },
            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_373: i64, y_374: i64, c_375: [f64; 3], a_376: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_377: i64 = 0;
        let mut x_2_6839: i64 = 0;
        let mut y_2_6840: i64 = 0;
        let mut c_2_6841: [f64; 3] = <[f64; 3]>::u();
        x_2_6839 = x_373;;
        y_2_6840 = y_374;;
        if (((((x_2_6839 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6839 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6840 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6840 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6841 = self.f_C_1(c_375);;
        i_377 = (((y_2_6840 * 128) + x_2_6839) * 3);
        if (a_376.is_nan() || (a_376 >= 1.0)) {
            l_g_fb_5.set(i_377, c_2_6841[0]);;
            l_g_fb_5.set((i_377 + 1), c_2_6841[1]);;
            l_g_fb_5.set((i_377 + 2), c_2_6841[2]);;
        } else {
            if (a_376 > 0.0) {
                l_g_fb_5.seti(i_377, (i32f((((l_g_fb_5.geti(i_377) as f64) + ((c_2_6841[0] - (l_g_fb_5.geti(i_377) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 1), (i32f((((l_g_fb_5.geti((i_377 + 1)) as f64) + ((c_2_6841[1] - (l_g_fb_5.geti((i_377 + 1)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 2), (i32f((((l_g_fb_5.geti((i_377 + 2)) as f64) + ((c_2_6841[2] - (l_g_fb_5.geti((i_377 + 2)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1322: f64, y_1323: f64, col_1324: [f64; 3], a_1325: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1325 = a_1325;
        let mut x_2_7236: i64 = 0;
        let mut y_2_7237: i64 = 0;
        x_2_7236 = i64f(m::floor(x_1322));;
        y_2_7237 = i64f(m::floor(y_1323));;
        if ((((x_2_7236 < 0) || (y_2_7237 < 0)) || (x_2_7236 >= 128)) || (y_2_7237 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7237 * 128) + x_2_7236)) != 0) {
            a_1325 = ((if a_1325.is_nan() { 1.0 } else { a_1325 }) * 0.5);;
        }
        self.f_px_20(x_2_7236, y_2_7237, col_1324, a_1325);
    }

    fn f_ering_146(&self, cx_1363: i64, cy_1364: i64, rx_1365: f64, ry_1366: f64, col_1367: [f64; 3], a_1368: f64) {
        let mut n_1369: i64 = 0;
        let mut i_1370: i64 = 0;
        let mut an_1371: f64 = f64::NAN;
        n_1369 = 8.max(i64f(m::ceil((rx_1365 * 4.0))));
        i_1370 = 0;
        'l1: while (i_1370 < n_1369) {
            an_1371 = (((i_1370 as f64) / (n_1369 as f64)) * 6.283185307179586);
            self.f_ep_141(((cx_1363 as f64) + (m::cos(an_1371) * rx_1365)), ((cy_1364 as f64) + (m::sin(an_1371) * ry_1366)), col_1367, a_1368);
            i_1370 = i_1370 + 1;
        }
    }

    fn f_anon_961(&self, e_6778: &R<S1>) {
        let mut i_6779: i64 = 0;
        let mut g_6780: f64 = f64::NAN;
        i_6779 = 0;
        'l1: while (i_6779 < 3) {
            g_6780 = self.f_clamp_828(((e_6778.p_.get() * 1.4) - ((i_6779 as f64) * 0.18)), 0.0, 1.0);
            if ((g_6780 > 0.0) && (g_6780 < 1.0)) {
                self.f_ering_146(66, 50, (2.0 + (g_6780 * 11.0)), (1.0 + (g_6780 * 2.4)), [232.0, 240.0, 255.0], (0.55 * (1.0 - g_6780)));
            }
            i_6779 = i_6779 + 1;
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            961 => { self.f_anon_961(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call6(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
