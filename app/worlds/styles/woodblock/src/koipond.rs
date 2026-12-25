// Converted from the JS world "koipond" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("koipond.bin");
static BLOBS: [&[u8]; 37] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/de266fc1a2.bin"), include_bytes!("blobs/040b24ff94.bin"), include_bytes!("blobs/8b9d9311c3.bin"), include_bytes!("blobs/f4059b7ce8.bin"), include_bytes!("blobs/8a6916bd19.bin"), include_bytes!("blobs/32ba544c64.bin"), include_bytes!("blobs/e4b74bad52.bin"), include_bytes!("blobs/c47555c99f.bin"), include_bytes!("blobs/0640265feb.bin"), include_bytes!("blobs/6185c5fa90.bin"), include_bytes!("blobs/1868a7a959.bin"), include_bytes!("blobs/463d6293b1.bin"), include_bytes!("blobs/1c1113d632.bin"), include_bytes!("blobs/aa97a46fbe.bin"), include_bytes!("blobs/a895498e36.bin"), include_bytes!("blobs/d69fbbe9ec.bin"), include_bytes!("blobs/2bd8676f2b.bin"), include_bytes!("blobs/8d477c85b2.bin"), include_bytes!("blobs/193df6f7b9.bin"), include_bytes!("blobs/cf9819ef7f.bin"), include_bytes!("blobs/898420f71b.bin"), include_bytes!("blobs/ca641b014e.bin"), include_bytes!("blobs/42bbe8c6d3.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("kiss", 600.0, 6.0).night().ok(|q| !q.snow),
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
    kpd_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), kpd_: Ld::ld(r) } } }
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
    /// kd th tk t now acc da dn tp tn sun moon lvl sn slush ice pile wet lf gt gx chop ln ga fw fp lamp fl bow wr cx gp wx lx ly fz f0 fn sz sa sd bz bn rs fm sp0 lt fresh settled pool
    d: [Cell<f64>; 50],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    wv_: JC<Ta<f64>>,
    ha_: JC<Ta<f64>>,
    bg_: JC<Arr<Arr<f64>>>,
    h_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    K_: JC<Arr<R<S18>>>,
    sp_: JC<Arr<Arr<f64>>>,
    pd_: JC<Arr<Arr<f64>>>,
    os_: JC<Arr<f64>>,
    sfr_: JC<R<S19>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), r_: Ld::ld(r), hv_: Ld::ld(r), wv_: Ld::ld(r), ha_: Ld::ld(r), bg_: Ld::ld(r), h_: Ld::ld(r), u_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), K_: Ld::ld(r), sp_: Ld::ld(r), pd_: Ld::ld(r), os_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 50] = [Sym(229), Sym(230), Sym(231), Sym(118), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(146), Sym(147), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 229 => Some(0), 230 => Some(1), 231 => Some(2), 118 => Some(3), 232 => Some(4), 233 => Some(5), 234 => Some(6), 235 => Some(7), 236 => Some(8), 237 => Some(9), 238 => Some(10), 239 => Some(11), 138 => Some(12), 139 => Some(13), 140 => Some(14), 141 => Some(15), 142 => Some(16), 143 => Some(17), 144 => Some(18), 145 => Some(19), 240 => Some(20), 241 => Some(21), 242 => Some(22), 243 => Some(23), 244 => Some(24), 245 => Some(25), 146 => Some(26), 147 => Some(27), 246 => Some(28), 247 => Some(29), 248 => Some(30), 249 => Some(31), 250 => Some(32), 251 => Some(33), 252 => Some(34), 253 => Some(35), 254 => Some(36), 255 => Some(37), 256 => Some(38), 257 => Some(39), 258 => Some(40), 259 => Some(41), 260 => Some(42), 261 => Some(43), 262 => Some(44), 263 => Some(45), 264 => Some(46), 265 => Some(47), 266 => Some(48), 267 => Some(49), _ => None } }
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
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 {  } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(268), Sym(269), Sym(137), Sym(270), Sym(133), Sym(271), Sym(157), Sym(158), Sym(135), Sym(272), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 268 => Some(1), 269 => Some(2), 137 => Some(3), 270 => Some(4), 133 => Some(5), 271 => Some(6), 157 => Some(7), 158 => Some(8), 135 => Some(9), 272 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    i_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    th_: Cell<f64>,
    v_: Cell<f64>,
    d_: Cell<f64>,
    n_: JC<Ta<f64>>,
    ph_: Cell<f64>,
    p_: Cell<f64>,
    am_: Cell<f64>,
    mo_: Cell<f64>,
    lp_: Cell<f64>,
    jx_: Cell<f64>,
    jy_: Cell<f64>,
    hu_: Cell<f64>,
    bk_: Cell<f64>,
    my_: Cell<f64>,
    lt_: Cell<f64>,
    sd_: Cell<f64>,
    q_: Cell<f64>,
    wk_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { i_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), th_: Ld::ld(r), v_: Ld::ld(r), d_: Ld::ld(r), n_: Ld::ld(r), ph_: Ld::ld(r), p_: Ld::ld(r), am_: Ld::ld(r), mo_: Ld::ld(r), lp_: Ld::ld(r), jx_: Ld::ld(r), jy_: Ld::ld(r), hu_: Ld::ld(r), bk_: Ld::ld(r), my_: Ld::ld(r), lt_: Ld::ld(r), sd_: Ld::ld(r), q_: Ld::ld(r), wk_: Ld::ld(r) } } }
pub struct S19 {
    m_: JC<R<S28>>,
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
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S20 {
    /// h2 wb sn wa s2 s3 s0 s1 lo h1 g2 g1 v2 v1
    d: [JC<Arr<f64>>; 14],
    x: Extra<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 14] = [Sym(188), Sym(190), Sym(139), Sym(189), Sym(185), Sym(186), Sym(183), Sym(184), Sym(195), Sym(187), Sym(192), Sym(191), Sym(194), Sym(193)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 188 => Some(0), 190 => Some(1), 139 => Some(2), 189 => Some(3), 185 => Some(4), 186 => Some(5), 183 => Some(6), 184 => Some(7), 195 => Some(8), 187 => Some(9), 192 => Some(10), 191 => Some(11), 194 => Some(12), 193 => Some(13), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    L_: Cell<f64>,
    w_: Cell<f64>,
    tr_: Cell<f64>,
    v_: Cell<f64>,
    d_: Cell<f64>,
    sp_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { L_: Ld::ld(r), w_: Ld::ld(r), tr_: Ld::ld(r), v_: Ld::ld(r), d_: Ld::ld(r), sp_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S22 {
    /// D L X H
    d: [JC<Arr<[f64; 3]>>; 4],
    x: Extra<Arr<[f64; 3]>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 4] = [Sym(70), Sym(78), Sym(90), Sym(74)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 70 => Some(0), 78 => Some(1), 90 => Some(2), 74 => Some(3), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<[f64; 3]> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 3]>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    a_: Cell<f64>,
    v_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), a_: Ld::ld(r), v_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S24 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S25 {
    par_: JC<R<S26>>,
    par2_: JC<R<S26>>,
    win_: JC<R<S26>>,
    clo_: JC<R<S26>>,
    rai_: JC<R<S26>>,
    pou_: JC<R<S26>>,
    hai_: JC<R<S26>>,
    sle_: JC<R<S26>>,
    sno_: JC<R<S26>>,
    sto_: JC<R<S26>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { par_: Ld::ld(r), par2_: Ld::ld(r), win_: Ld::ld(r), clo_: Ld::ld(r), rai_: Ld::ld(r), pou_: Ld::ld(r), hai_: Ld::ld(r), sle_: Ld::ld(r), sno_: Ld::ld(r), sto_: Ld::ld(r) } } }
pub struct S26 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
    b_: JC<Ta<u8>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S27 {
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
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S28 {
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
    en_: JC<Arr<R<S29>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S29 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S31 {
    /// a b d y
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 4] = [Sym(99), Sym(100), Sym(102), Sym(123)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), 102 => Some(2), 123 => Some(3), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    g_F_5763: JC<Ta<u8>>,
    g_GM_5775: NMap<Ta<f32>>,
    g_PAL_5781: Arr<Arr<Arr<[f64; 3]>>>,
    g_PN_5782: Arr<Sym>,
    g_STARS_5783: Arr<[f64; 3]>,
    g_RG_5787: Ta<u8>,
    g_SNW_5788: Ta<f32>,
    g_TX_5789: Ta<f32>,
    g_SC_5790: Ta<f32>,
    g_IC_5791: Ta<f32>,
    g_SHO_5792: Ta<f32>,
    g_PEB_5793: Ta<u8>,
    g_SOL_5794: Ta<u8>,
    g_EDG_5795: Ta<f32>,
    g_CRK_5796: Ta<u8>,
    g_CXX_5797: Ta<f32>,
    g_CYY_5798: Ta<f32>,
    g_STN_5799: Arr<[f64; 4]>,
    g_CM_5800: R<S25>,
    g_S_5801: JC<R<S8>>,
    g_P_5802: JC<R<S20>>,
    g_w_5803: JC<Ta<f64>>,
    g_r_5804: JC<Ta<f64>>,
    g_t_5805: Cell<f64>,
    g_dt_5806: Cell<f64>,
    g_pg_5807: Cell<f64>,
    g_T3_5808: Cell<f64>,
    g_wd_5809: Cell<f64>,
    g_wu_5810: Cell<f64>,
    g_wn_5811: Cell<f64>,
    g_sunV_5812: Cell<f64>,
    g_moonV_5813: Cell<f64>,
    g_dark_5814: Cell<f64>,
    g_ik_5815: JC<Arr<f64>>,
    g_foam_5816: JC<Arr<f64>>,
    g_GL_5817: Arr<R<S30>>,
    g_mem_5818: JC<R<S16>>,
    g_WIND_5819: Cell<f64>,
    g_FL_5820: Cell<f64>,
    g_LIT_5821: Arr<Arr<f64>>,
    g_THY_5837: Arr<Arr<f64>>,
    g_THD_5839: Arr<Arr<f64>>,
    g_RB_5842: Arr<[f64; 3]>,
    g_STL_5844: Arr<f64>,
    g_STM_5845: Arr<f64>,
    g_STD_5846: Arr<f64>,
    g_COL_5847: Arr<Arr<f64>>,
    g_WLW_5852: Arr<[f64; 5]>,
    g_TIP_5853: Arr<[f64; 2]>,
    g_ROOF_5856: Arr<[f64; 2]>,
    g_SPX_5861: [f64; 7],
    g_LV_5864: Ta<f32>,
    g_SHM_5865: Ta<u8>,
    g_FSH_5866: Ta<u8>,
    g_BUF_5867: Ta<f32>,
    g_CLR_5875: Arr<f64>,
    g_SB9_5876: JC<Ta<f64>>,
    g_BSS_5878: Arr<f64>,
    g_PADS_5884: Arr<[f64; 6]>,
    g_LOT_5885: Arr<[f64; 4]>,
    g_LSP_5886: Arr<Arr<Arr<Sym>>>,
    g_KOI_5889: Arr<R<S21>>,
    g_BW_5890: Arr<f64>,
    g_MODE_5894: Arr<Sym>,
    g_SPD_5895: Arr<f64>,
    g_DEP_5896: Arr<f64>,
    g_SLOT_5897: R<S22>,
    g_G_5899: R<S23>,
    g_LEAP_5910: Arr<f64>,
    g_MB_5923: Arr<[f64; 6]>,
    g_QX_5925: Ta<f64>,
    g_QY_5926: Ta<f64>,
    g_QA_5927: Ta<f64>,
    g_QB_5928: Ta<f64>,
    g_CP_5929: Arr<Arr<f64>>,
    g_SHR_5945: Ta<f64>,
    g_LVL_5947: Arr<f64>,
    g_WET_5948: Arr<f64>,
    g_CHO_5949: Arr<f64>,
    g_LEA_5950: Arr<f64>,
    g_GAM_5951: Arr<f64>,
    g_WI_5952: Arr<f64>,
    g_FW_5953: Arr<f64>,
    g_BLO_5954: Arr<Arr<f64>>,
    g_LMP_5955: Arr<Arr<f64>>,
    g_PG_5956: R<S17>,
}
impl Core for W {
    const ID: &'static str = "koipond";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_F_5763: Ld::ld(r), g_GM_5775: Ld::ld(r), g_PAL_5781: Ld::ld(r), g_PN_5782: Ld::ld(r), g_STARS_5783: Ld::ld(r), g_RG_5787: Ld::ld(r), g_SNW_5788: Ld::ld(r), g_TX_5789: Ld::ld(r), g_SC_5790: Ld::ld(r), g_IC_5791: Ld::ld(r), g_SHO_5792: Ld::ld(r), g_PEB_5793: Ld::ld(r), g_SOL_5794: Ld::ld(r), g_EDG_5795: Ld::ld(r), g_CRK_5796: Ld::ld(r), g_CXX_5797: Ld::ld(r), g_CYY_5798: Ld::ld(r), g_STN_5799: Ld::ld(r), g_CM_5800: Ld::ld(r), g_S_5801: Ld::ld(r), g_P_5802: Ld::ld(r), g_w_5803: Ld::ld(r), g_r_5804: Ld::ld(r), g_t_5805: Ld::ld(r), g_dt_5806: Ld::ld(r), g_pg_5807: Ld::ld(r), g_T3_5808: Ld::ld(r), g_wd_5809: Ld::ld(r), g_wu_5810: Ld::ld(r), g_wn_5811: Ld::ld(r), g_sunV_5812: Ld::ld(r), g_moonV_5813: Ld::ld(r), g_dark_5814: Ld::ld(r), g_ik_5815: Ld::ld(r), g_foam_5816: Ld::ld(r), g_GL_5817: Ld::ld(r), g_mem_5818: Ld::ld(r), g_WIND_5819: Ld::ld(r), g_FL_5820: Ld::ld(r), g_LIT_5821: Ld::ld(r), g_THY_5837: Ld::ld(r), g_THD_5839: Ld::ld(r), g_RB_5842: Ld::ld(r), g_STL_5844: Ld::ld(r), g_STM_5845: Ld::ld(r), g_STD_5846: Ld::ld(r), g_COL_5847: Ld::ld(r), g_WLW_5852: Ld::ld(r), g_TIP_5853: Ld::ld(r), g_ROOF_5856: Ld::ld(r), g_SPX_5861: Ld::ld(r), g_LV_5864: Ld::ld(r), g_SHM_5865: Ld::ld(r), g_FSH_5866: Ld::ld(r), g_BUF_5867: Ld::ld(r), g_CLR_5875: Ld::ld(r), g_SB9_5876: Ld::ld(r), g_BSS_5878: Ld::ld(r), g_PADS_5884: Ld::ld(r), g_LOT_5885: Ld::ld(r), g_LSP_5886: Ld::ld(r), g_KOI_5889: Ld::ld(r), g_BW_5890: Ld::ld(r), g_MODE_5894: Ld::ld(r), g_SPD_5895: Ld::ld(r), g_DEP_5896: Ld::ld(r), g_SLOT_5897: Ld::ld(r), g_G_5899: Ld::ld(r), g_LEAP_5910: Ld::ld(r), g_MB_5923: Ld::ld(r), g_QX_5925: Ld::ld(r), g_QY_5926: Ld::ld(r), g_QA_5927: Ld::ld(r), g_QB_5928: Ld::ld(r), g_CP_5929: Ld::ld(r), g_SHR_5945: Ld::ld(r), g_LVL_5947: Ld::ld(r), g_WET_5948: Ld::ld(r), g_CHO_5949: Ld::ld(r), g_LEA_5950: Ld::ld(r), g_GAM_5951: Ld::ld(r), g_WI_5952: Ld::ld(r), g_FW_5953: Ld::ld(r), g_BLO_5954: Ld::ld(r), g_LMP_5955: Ld::ld(r), g_PG_5956: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_957(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8017: i64 = 0;
        let mut k_3_8018: i64 = 0;
        let mut k_4_8019: i64 = 0;
        let mut i_2_8020: i64 = 0;
        let mut i_3_8021: i64 = 0;
        let mut i_4_8022: i64 = 0;
        let mut p_2_8027: i64 = 0;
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
        i_2_8020 = 0;;
        'l2: while (i_2_8020 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8020 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8020 = i_2_8020 + 1;
        }
        i_3_8021 = 0;;
        'l3: while (i_3_8021 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8021 = i_3_8021 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8022 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8022 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8022 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8022; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8022, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8022, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8017 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8022; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8017) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8018 = (H_3761.geti(i_4_8022) - p_3765);;
                    k_4_8019 = (if (k_3_8018 < (-1)) { 0 } else { (if (k_3_8018 < 0) { 1 } else { (if (k_3_8018 == 0) { 2 } else { (if (k_3_8018 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8027 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8022; let t6 = self.f_sym_594((4096 + (((p_2_8027 * 5) + k_4_8019) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_clamp_2(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_C_1(&self, h_315: [f64; 3]) -> [f64; 3] {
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
        let mut c_2_6871: [f64; 3] = <[f64; 3]>::u();
        c_2_6871 = self.f_C_1(c_339);;
        r_340 = self.f_lin_9(c_2_6871[0]);
        g_341 = self.f_lin_9(c_2_6871[1]);
        b_342 = self.f_lin_9(c_2_6871[2]);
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
        let mut l_2_6872: f64 = f64::NAN;
        let mut m_2_6873: f64 = f64::NAN;
        let mut s_2_6874: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6872 = ((l_347 * l_347) * l_347);;
        m_2_6873 = ((m_348 * m_348) * m_348);;
        s_2_6874 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6872) - (3.3077115913 * m_2_6873)) + (0.2309699292 * s_2_6874))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6872) + (2.6097574011 * m_2_6873)) - (0.3413193965 * s_2_6874))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6872) - (0.7034186147 * m_2_6873)) + (1.707614701 * s_2_6874))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
        let mut k_716: Arr<R<S15>> = <Arr<R<S15>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S9>, o_814: &R<S0>) -> R<S12> {
        let mut s_815: R<S7> = <R<S7>>::u();
        let mut T_816: R<S13> = <R<S13>>::u();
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
        {  let t16 = self.f_clamp_2((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(133)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_948(&self, n_6792: f64) -> Ta<f64> {
        let mut o_6793: Ta<f64> = <Ta<f64>>::u();
        o_6793 = Ta::<f64>::new(12.0);
        o_6793.setif(n_6792, 1);;
        return o_6793.clone();
    }

    fn f_setup_950(&self) -> R<S8> {
        let mut i_6803: i64 = 0;
        let mut E_6806: f64 = f64::NAN;
        E_6806 = 1e-9;
        self.g_S_5801.set({ let t0: Ta<f64> = self.f_one_948(self.g_pg_5807.get()); let t1: Ta<f64> = self.f_one_948(self.g_pg_5807.get()); let t2: Ta<f64> = self.f_one_948(self.g_T3_5808.get()); let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(3.0); let t5: f64 = self.g_pg_5807.get(); let t6: f64 = self.g_T3_5808.get(); let t7: f64 = 99.01; let t8: f64 = 20.01; let t9: f64 = 1.0; let t10: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t11: Ta<f32> = Ta::<f32>::new(8192.0); let t12: Ta<f32> = Ta::<f32>::new(8192.0); let t13: f64 = E_6806; let t14: f64 = E_6806; let t15: f64 = 0.0; let t16: f64 = 0.3; let t17: f64 = 0.0; let t18: f64 = vgf(&([(-14.01), (15.0 + E_6806), 34.01]), self.g_T3_5808.get()); let t19: f64 = vgf(&([36.01, 36.01, (8.0 + E_6806)]), self.g_T3_5808.get()); let t20: f64 = (self.g_LVL_5947.getf(self.g_pg_5807.get()) + E_6806); let t21: f64 = (((if (self.g_pg_5807.get() == 9.0) { 1 } else { 0 }) as f64) + E_6806); let t22: f64 = (((if (self.g_pg_5807.get() == 8.0) { 1 } else { 0 }) as f64) + E_6806); let t23: f64 = ((if (self.g_pg_5807.get() == 9.0) { 1.07 } else { (if (self.g_pg_5807.get() == 8.0) { 0.26 } else { 0.0 }) }) + E_6806); let t24: f64 = (((if (self.g_pg_5807.get() == 7.0) { 1 } else { 0 }) as f64) + E_6806); let t25: f64 = (self.g_WET_5948.getf(self.g_pg_5807.get()) + E_6806); let t26: f64 = (((if ((self.g_pg_5807.get() == 3.0) || (self.g_pg_5807.get() == 2.0)) { 1 } else { 0 }) as f64) + E_6806); let t27: f64 = ((if (self.g_pg_5807.get() == 4.0) { 0.55 } else { 0.0 }) + E_6806); let t28: f64 = 0.3; let t29: f64 = (self.g_CHO_5949.getf(self.g_pg_5807.get()) + E_6806); let t30: f64 = (self.g_LEA_5950.getf(self.g_pg_5807.get()) + E_6806); let t31: f64 = (self.g_GAM_5951.getf(self.g_pg_5807.get()) + E_6806); let t32: f64 = self.g_FW_5953.getf(self.g_pg_5807.get()); let t33: f64 = E_6806; let t34: f64 = (self.g_LMP_5955.atf(self.g_T3_5808.get()).getf(self.g_pg_5807.get()) + E_6806); let t35: f64 = (self.g_BLO_5954.atf(self.g_T3_5808.get()).getf(self.g_pg_5807.get()) + E_6806); let t36: f64 = E_6806; let t37: f64 = 0.0; let t38: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t39: NMap<f64> = <NMap<f64>>::of(); let t40: f64 = 24.01; let t41: f64 = 2.01; let t42: f64 = E_6806; let t43: f64 = E_6806; let t44: f64 = 3.01; let t45: f64 = 1.6; let t46: f64 = 9.01; let t47: f64 = 0.0; let t48: Arr<R<S18>> = Arr::<R<S18>>::of(vec![]); let t49: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t50: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t51: f64 = 4.5; let t52: f64 = 99.01; let t53: f64 = 1.0; let t54: f64 = 1.01; let t55: f64 = 0.0; let t56: f64 = 100.01; let t57: Arr<f64> = Arr::<f64>::of(vec![0.0, (167.9645943005142 / 4.0), (167.9645943005142 / 2.0), (167.9645943005142 * 0.75)]); let t58: f64 = 1.0; let t59: f64 = (self.g_SPD_5895.getf(self.g_pg_5807.get()) + E_6806); let t60: f64 = 3.01; let t61: f64 = 1.0; let t62: f64 = 1.0; let t63: f64 = 52.01; R::new(S8 { d: [Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t54), Cell::new(t55), Cell::new(t56), Cell::new(t58), Cell::new(t59), Cell::new(t60), Cell::new(t61), Cell::new(t62), Cell::new(t63)], x: Default::default(), v_: JC::new(t0), r_: JC::new(t1), hv_: JC::new(t2), wv_: JC::new(t3), ha_: JC::new(t4), bg_: JC::new(t10), h_: JC::new(t11), u_: JC::new(t12), DF_: JC::new(t38), LV_: JC::new(t39), K_: JC::new(t48), sp_: JC::new(t49), pd_: JC::new(t50), os_: JC::new(t57), sfr_: JC::new(<R<S19>>::u()) }) });;
        i_6803 = 0;;
        'l1: while (i_6803 < self.g_PADS_5884.len()) {
            let _ = self.g_S_5801.r().pd_.r().push(Arr::<f64>::of(vec![(self.g_PADS_5884.at(i_6803)[0] + E_6806), (self.g_PADS_5884.at(i_6803)[1] + E_6806)]));
            i_6803 = i_6803 + 1;
        }
        return self.g_S_5801.get();
    }

    fn f_clamp_826_0(&self, v_5961: f64, a_5962: i64, b_5963: i64) -> f64 {
        return (if (v_5961 < (a_5962 as f64)) { (a_5962 as f64) } else { (if (v_5961 > (b_5963 as f64)) { (b_5963 as f64) } else { v_5961 }) });
    }

    fn f_share_947(&self, v_6787: &Ta<f64>) -> Ta<f64> {
        let mut z_6788: f64 = f64::NAN;
        let mut i_6789: i64 = 0;
        let mut o_6790: Ta<f64> = <Ta<f64>>::u();
        let mut a_6791: f64 = f64::NAN;
        let mut i_2_9466: i64 = 0;
        let mut a_2_9467: f64 = f64::NAN;
        z_6788 = 1e-9;
        o_6790 = self.g_SHR_5945.clone();
        i_6789 = 0;;
        'l1: while (i_6789 < v_6787.len()) {
            a_6791 = v_6787.get(i_6789);
            a_2_9467 = (if (a_6791 < 0.005) { 0.0 } else { ((a_6791 * a_6791) * (3.0 - (2.0 * a_6791))) });;
            z_6788 = (z_6788 + a_2_9467);;
            o_6790.set(i_6789, a_2_9467);;
            i_6789 = i_6789 + 1;
        }
        i_2_9466 = 0;;
        'l2: while (i_2_9466 < v_6787.len()) {
            { let t0 = i_2_9466; let t1 = o_6790.get(t0); let t2 = (t1 / z_6788); o_6790.set(t0, t2);  };
            i_2_9466 = i_2_9466 + 1;
        }
        return o_6790.clone();
    }

    fn f_palette_949(&self) {
        let mut j_6794: i64 = 0;
        let mut h_6795: i64 = 0;
        let mut i_6796: i64 = 0;
        let mut n_6797: f64 = f64::NAN;
        let mut u_6798: [f64; 3] = <[f64; 3]>::u();
        let mut a_6799: Ta<f64> = <Ta<f64>>::u();
        let mut c0_6800: f64 = f64::NAN;
        let mut c1_6801: f64 = f64::NAN;
        let mut c2_6802: f64 = f64::NAN;
        a_6799 = self.g_S_5801.r().ha_.get();
        j_6794 = 0;;
        'l1: while (j_6794 < 14) {
            c0_6800 = 1e-7;
            c1_6801 = 1e-7;
            c2_6802 = 1e-7;
            h_6795 = 0;;
            'l2: while (h_6795 < 3) {
                if (a_6799.get(h_6795) > 0.0) {
                    i_6796 = 0;;
                    'l3: while (i_6796 < 12) {
                        if (self.g_w_5803.r().get(i_6796) > 0.0) {
                            n_6797 = (a_6799.get(h_6795) * self.g_w_5803.r().get(i_6796));;
                            u_6798 = self.g_PAL_5781.at(h_6795).at(i_6796).get(j_6794);;
                            c0_6800 = (c0_6800 + (u_6798[0] * n_6797));;
                            c1_6801 = (c1_6801 + (u_6798[1] * n_6797));;
                            c2_6802 = (c2_6802 + (u_6798[2] * n_6797));;
                        }
                        i_6796 = i_6796 + 1;
                    }
                }
                h_6795 = h_6795 + 1;
            }
            self.g_P_5802.r().ds(self.g_PN_5782.get(j_6794), Arr::<f64>::of(vec![c0_6800, c1_6801, c2_6802]));;
            j_6794 = j_6794 + 1;
        }
    }

    fn f_mod_831(&self, a_5975: f64, b_5976: f64) -> f64 {
        return (((a_5975 % b_5976) + b_5976) % b_5976);
    }

    fn f_ringAt_916_0(&self, s_6505: f64) {
        let mut B_6506: f64 = f64::NAN;
        let mut u_6507: f64 = f64::NAN;
        let mut s_2_9307: f64 = f64::NAN;
        let mut u_2_9308: f64 = f64::NAN;
        B_6506 = (3.141592653589793 * 14.0);
        s_2_9307 = self.f_mod_831(s_6505, 167.9645943005142);;
        if (s_2_9307 < 40.0) {
            self.g_G_5899.x_.set(((47.0 - (40.0 / 2.0)) + s_2_9307));;
            self.g_G_5899.y_.set((44.5 - (14.0 * 0.62)));;
        } else {
            if (s_2_9307 < (40.0 + B_6506)) {
                u_6507 = ((s_2_9307 - 40.0) / 14.0);;
                self.g_G_5899.x_.set(((47.0 + (40.0 / 2.0)) + (14.0 * m::sin(u_6507))));;
                self.g_G_5899.y_.set((44.5 - ((14.0 * 0.62) * m::cos(u_6507))));;
            } else {
                if (s_2_9307 < (((2 * 40) as f64) + B_6506)) {
                    self.g_G_5899.x_.set(((47.0 + (40.0 / 2.0)) - ((s_2_9307 - 40.0) - B_6506)));;
                    self.g_G_5899.y_.set((44.5 + (14.0 * 0.62)));;
                } else {
                    u_2_9308 = (((s_2_9307 - ((2 * 40) as f64)) - B_6506) / 14.0);;
                    self.g_G_5899.x_.set(((47.0 - (40.0 / 2.0)) - (14.0 * m::sin(u_2_9308))));;
                    self.g_G_5899.y_.set((44.5 + ((14.0 * 0.62) * m::cos(u_2_9308))));;
                }
            }
        }
    }

    fn f_goal_915(&self, f_6499: &R<S18>, i_6500: i64, m_6501: Sym) {
        let mut K_6502: R<S21> = <R<S21>>::u();
        let mut s_6503: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut u_6504: f64 = f64::NAN;
        let mut u_2_9305: f64 = f64::NAN;
        let mut u_3_9306: f64 = f64::NAN;
        K_6502 = self.g_KOI_5889.get(i_6500);
        s_6503 = self.g_SLOT_5897.dg(m_6501);
        self.g_G_5899.a_.set(-99.0);;
        self.g_G_5899.v_.set(K_6502.v_.get());;
        self.g_G_5899.d_.set((((self.g_DEP_5896.getf(self.g_pg_5807.get()) + (if (i_6500 == 1) { 0.07 } else { 0.0 })) + (if (self.g_T3_5808.get() == 2.0) { 0.05 } else { 0.0 })) + (0.05 * m::sin(((self.g_t_5805.get() * 0.21) + ((i_6500 * 2) as f64))))));;
        if s_6503.clone().some() {
            u_6504 = (if (m_6501 == Sym(74)) { 1.6 } else { 0.5 });;
            self.g_G_5899.x_.set((s_6503.at(i_6500)[0] + (u_6504 * m::sin(((self.g_t_5805.get() * 0.9) + ((i_6500 * 2) as f64))))));;
            self.g_G_5899.y_.set((s_6503.at(i_6500)[1] + ((u_6504 * 0.4) * m::sin(((self.g_t_5805.get() * 1.3) + (i_6500 as f64))))));;
            self.g_G_5899.a_.set(s_6503.at(i_6500)[2]);;
            self.g_G_5899.v_.set((K_6502.v_.get() * 1.5));;
            if ((((m_6501 != Sym(90)) && (m_6501 != Sym(74))) && !tr(self.g_S_5801.r().d[47].get())) && { u_2_9305 = m::cos(f_6499.th_.get());; if ((m::abs(u_2_9305) > 0.4) || !tr(f_6499.sd_.get())) { f_6499.sd_.set(((if (u_2_9305 > 0.0) { 1 } else { (-1) }) as f64));; } ((f_6499.sd_.get() * m::cos(self.g_G_5899.a_.get())) < 0.0) }) {
                {  let t0 = self.g_G_5899.x_.get(); let t1 = (t0 - ((m::cos(self.g_G_5899.a_.get()) * K_6502.L_.get()) * 0.85)); self.g_G_5899.x_.set(t1);  };
                self.g_G_5899.a_.set((3.141592653589793 - self.g_G_5899.a_.get()));;
            }
            return;
        }
        if (i_6500 == 4) {
            u_3_9306 = (self.g_t_5805.get() * (if (self.g_pg_5807.get() == 6.0) { 0.42 } else { 0.27 }));;
            self.g_G_5899.x_.set((47.0 + (17.0 * m::sin(u_3_9306))));;
            self.g_G_5899.y_.set((44.5 + (2.6 * m::sin(((2.0 * u_3_9306) + 0.6)))));;
            self.g_G_5899.v_.set(12.0);;
            return;
        }
        self.f_ringAt_916_0((self.g_S_5801.r().d[43].get() - self.g_S_5801.r().os_.r().get(i_6500)));
        self.g_G_5899.v_.set(((if (m_6501 == Sym(76)) { 24 } else { 16 }) as f64));;
    }

    fn f_newKoi_914(&self, i_6495: i64) -> R<S18> {
        let mut K_6496: R<S21> = <R<S21>>::u();
        let mut f_6497: R<S18> = <R<S18>>::u();
        let mut j_6498: i64 = 0;
        K_6496 = self.g_KOI_5889.get(i_6495);
        f_6497 = R::new(S18 { i_: Cell::new((i_6495 as f64)), x_: Cell::new(60.01), y_: Cell::new(48.01), th_: Cell::new(1e-9), v_: Cell::new(3.01), d_: Cell::new((self.g_DEP_5896.getf(self.g_pg_5807.get()) + 1e-9)), n_: JC::new(Ta::<f64>::new(22.0)), ph_: Cell::new((((i_6495 as f64) * 2.1) + 0.1)), p_: Cell::new((((i_6495 as f64) * 1.31) + 0.2)), am_: Cell::new(0.6), mo_: Cell::new(1e-9), lp_: Cell::new((-1.01)), jx_: Cell::new(1e-9), jy_: Cell::new(1e-9), hu_: Cell::new(1e-9), bk_: Cell::new(1e-9), my_: Cell::new(0.62), lt_: Cell::new(1e-9), sd_: Cell::new(0.0), q_: Cell::new(1e-9), wk_: Cell::new(1e-9) });
        self.f_goal_915(&f_6497, i_6495, self.st.char_at(self.g_MODE_5894.getf(self.g_T3_5808.get()), self.g_pg_5807.get()));
        f_6497.x_.set(self.g_G_5899.x_.get());;
        f_6497.y_.set(self.g_G_5899.y_.get());;
        f_6497.th_.set((if (self.g_G_5899.a_.get() > -9.0) { self.g_G_5899.a_.get() } else { (if (f_6497.y_.get() < 44.5) { (3.141592653589793 - 0.1) } else { 0.1 }) }));;
        j_6498 = 0;;
        'l1: while (j_6498 < 11) {
            f_6497.n_.r().set((j_6498 * 2), (f_6497.x_.get() - (((m::cos(f_6497.th_.get()) * (j_6498 as f64)) * K_6496.L_.get()) / 10.0)));;
            f_6497.n_.r().set(((j_6498 * 2) + 1), (f_6497.y_.get() - ((((m::sin(f_6497.th_.get()) * (j_6498 as f64)) * K_6496.L_.get()) / 10.0) * 0.62)));;
            j_6498 = j_6498 + 1;
        }
        return f_6497.clone();
    }

    fn f_go_918(&self, j_6522: i64, sum_6523: f64, sh_6524: i64, best_6514: &Cell<f64>, n_6508: i64, tr_6519: &Cell<i64>, top_6518: &JC<Arr<f64>>, cur_6517: &Arr<f64>, use_6516: &Arr<f64>, s_6515: &Arr<f64>) {
        let mut e_6525: i64 = 0;
        let mut d_6526: f64 = f64::NAN;
        if (sum_6523 >= best_6514.get()) {
            return;
        }
        if (j_6522 == n_6508) {
            best_6514.set(sum_6523);;
            tr_6519.set(sh_6524);;
            top_6518.set(cur_6517.slice(f64::NAN, f64::NAN));;
            return;
        }
        e_6525 = 0;
        'l1: while (e_6525 < n_6508) {
            if !tr(use_6516.get(e_6525)) {
                d_6526 = (self.f_mod_831(((s_6515.get(j_6522) - ((sh_6524 as f64) - (((e_6525 as f64) * 167.9645943005142) / 4.0))) + (167.9645943005142 / 2.0)), 167.9645943005142) - (167.9645943005142 / 2.0));
                use_6516.set(e_6525, 1.0);;
                cur_6517.set(j_6522, (e_6525 as f64));;
                self.f_go_918((j_6522 + 1), (sum_6523 + (d_6526 * d_6526)), sh_6524, &best_6514, n_6508, &tr_6519, &top_6518, &cur_6517, &use_6516, &s_6515);
                use_6516.set(e_6525, 0.0);;
            }
            e_6525 = e_6525 + 1;
        }
    }

    fn f_ringAssign_917(&self) {
        let mut n_6508: i64 = 0;
        let mut i_6509: i64 = 0;
        let mut k_6510: i64 = 0;
        let mut f_6511: R<S18> = <R<S18>>::u();
        let mut a_6512: f64 = f64::NAN;
        let mut b_6513: f64 = f64::NAN;
        let best_6514 = Cell::new(f64::NAN);
        let mut s_6515: Arr<f64> = <Arr<f64>>::u();
        let mut use_6516: Arr<f64> = <Arr<f64>>::u();
        let mut cur_6517: Arr<f64> = <Arr<f64>>::u();
        let top_6518 = JC::new(<Arr<f64>>::u());
        let tr_6519 = Cell::new(0);
        let mut rr_6520: i64 = 0;
        let mut i_2_9310: i64 = 0;
        n_6508 = 4;
        best_6514.set(1000000000.0);
        s_6515 = Arr::<f64>::of(vec![]);
        use_6516 = Arr::<f64>::of(vec![]);
        cur_6517 = Arr::<f64>::of(vec![]);
        top_6518.set(Arr::<f64>::of(vec![0.0, 1.0, 2.0, 3.0]));
        tr_6519.set(0);
        if tr(self.g_S_5801.r().d[47].get()) {
            return;
        }
        i_6509 = 0;;
        'l1: while (i_6509 < n_6508) {
            f_6511 = self.g_S_5801.r().K_.r().get(i_6509);;
            a_6512 = 1000000000.0;;
            k_6510 = 0;;
            'l2: while ((k_6510 as f64) < 167.9645943005142) {
                self.f_ringAt_916_0((k_6510 as f64));
                b_6513 = (m::abs((self.g_G_5899.x_.get() - f_6511.x_.get())) + (1.6 * m::abs((self.g_G_5899.y_.get() - f_6511.y_.get()))));;
                if (b_6513 < a_6512) {
                    a_6512 = b_6513;;
                    s_6515.set(i_6509, (k_6510 as f64));;
                }
                k_6510 = (k_6510 + 3);;
            }
            i_6509 = i_6509 + 1;
        }
        rr_6520 = 0;;
        'l3: while ((rr_6520 as f64) < 167.9645943005142) {
            self.f_go_918(0, 0.0, rr_6520, &best_6514, n_6508, &tr_6519, &top_6518, &cur_6517, &use_6516, &s_6515);
            rr_6520 = (rr_6520 + 6);;
        }
        self.g_S_5801.r().d[43].set(((tr_6519.get() as f64) + 0.01));;
        i_2_9310 = 0;;
        'l4: while (i_2_9310 < n_6508) {
            self.g_S_5801.r().os_.r().set(i_2_9310, ((top_6518.r().get(i_2_9310) * 167.9645943005142) / 4.0));;
            i_2_9310 = i_2_9310 + 1;
        }
    }

    fn f_clamp_826_1(&self, v_5961: f64, a_5962: f64, b_5963: f64) -> f64 {
        return (if (v_5961 < a_5962) { a_5962 } else { (if (v_5961 > b_5963) { b_5963 } else { v_5961 }) });
    }

    fn f_ringTick_919(&self) {
        let mut m_6527: Sym = Sym(0);
        let mut g_6528: i64 = 0;
        m_6527 = self.st.char_at(self.g_MODE_5894.getf(self.g_T3_5808.get()), self.g_pg_5807.get());
        g_6528 = (if ((m_6527 == Sym(101)) || (m_6527 == Sym(76))) { 1 } else { 0 });
        if ((g_6528 != 0) && !tr(self.g_S_5801.r().d[44].get())) {
            self.f_ringAssign_917();
        }
        self.g_S_5801.r().d[44].set((g_6528 as f64));;
        if (g_6528 != 0) {
            { let t0 = self.g_S_5801.get(); let t1 = t0.d[45].get(); let t2 = (t1 + self.f_clamp_826_1(((self.g_SPD_5895.getf(self.g_pg_5807.get()) * (if (self.g_T3_5808.get() == 2.0) { 0.85 } else { 1.0 })) - self.g_S_5801.r().d[45].get()), (-3.0 * self.g_dt_5806.get()), (3.0 * self.g_dt_5806.get()))); t0.d[45].set(t2);  };
            { let t3 = self.g_S_5801.get(); let t4 = t3.d[43].get(); let t5 = (t4 - (self.g_dt_5806.get() * self.g_S_5801.r().d[45].get())); t3.d[43].set(t5);  };
        }
    }

    fn f_sizeAt_913(&self, y_6494: f64) -> f64 {
        return self.f_clamp_826_1((0.62 + ((y_6494 - 26.0) * 0.0155)), 0.6, 1.16);
    }

    fn f_chain_911(&self, f_6475: &R<S18>, K_6476: &R<S21>) {
        let mut n_6477: Ta<f64> = <Ta<f64>>::u();
        let mut j_6478: i64 = 0;
        let mut dx_6479: f64 = f64::NAN;
        let mut dy_6480: f64 = f64::NAN;
        let mut d_6481: f64 = f64::NAN;
        let mut sp_6482: f64 = f64::NAN;
        let mut my_6483: f64 = f64::NAN;
        n_6477 = f_6475.n_.get();
        sp_6482 = ((K_6476.L_.get() * self.f_sizeAt_913(f_6475.y_.get())) / 10.0);
        my_6483 = f_6475.my_.get();
        n_6477.set(0, f_6475.x_.get());;
        n_6477.set(1, f_6475.y_.get());;
        j_6478 = 1;;
        'l1: while (j_6478 < 11) {
            dx_6479 = (n_6477.get((j_6478 * 2)) - n_6477.get(((j_6478 * 2) - 2)));;
            dy_6480 = ((n_6477.get(((j_6478 * 2) + 1)) - n_6477.get(((j_6478 * 2) - 1))) / my_6483);;
            d_6481 = { let t0 = m::sqrt(((dx_6479 * dx_6479) + (dy_6480 * dy_6480))); if tr(t0) { t0 } else { 1.0 } };;
            n_6477.set((j_6478 * 2), (n_6477.get(((j_6478 * 2) - 2)) + ((dx_6479 / d_6481) * sp_6482)));;
            n_6477.set(((j_6478 * 2) + 1), (n_6477.get(((j_6478 * 2) - 1)) + (((dy_6480 / d_6481) * sp_6482) * my_6483)));;
            j_6478 = j_6478 + 1;
        }
    }

    fn f_wet1_894(&self, x_6303: f64, y_6304: f64) -> bool {
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let l_g_IC_5791 = self.g_IC_5791.sl();
        let mut x_2_9174: i64 = 0;
        let mut y_2_9175: i64 = 0;
        x_2_9174 = i64f(m::floor(x_6303));;
        y_2_9175 = i64f(m::floor(y_6304));;
        return (((((x_2_9174 >= 0) && (x_2_9174 < 128)) && (y_2_9175 < 64)) && ((y_2_9175 as f64) >= l_g_LV_5864.get(x_2_9174))) && (self.g_S_5801.r().d[15].get() <= l_g_IC_5791.get(((y_2_9175 * 128) + x_2_9174))));
    }

    fn f_drop_897(&self, x_6315: f64, y_6316: f64, A_6317: f64, R_6318: f64) {
        let l_g_SOL_5794 = self.g_SOL_5794.sl();
        let mut i_6319: i64 = 0;
        let mut j_6320: i64 = 0;
        let mut n_6321: i64 = 0;
        let mut d_6322: f64 = f64::NAN;
        let mut h_6323: Ta<f32> = <Ta<f32>>::u();
        h_6323 = self.g_S_5801.r().h_.get();
        if !self.f_wet1_894(self.f_clamp_826_0(x_6315, 0, 127), self.f_clamp_826_0(y_6316, 21, 63)) {
            return;
        }
        j_6320 = (-(i64f(m::ceil(R_6318))));;
        'l1: while ((j_6320 as f64) <= R_6318) {
            i_6319 = (-(i64f(m::ceil((R_6318 * 1.8)))));;
            'l2: while ((i_6319 as f64) <= (R_6318 * 1.8)) {
                'c2: {
                    n_6321 = ((((i64f(m::floor(y_6316)) + j_6320) * 128) + i64f(m::floor(x_6315))) + i_6319);;
                    if ((((((i64f(m::floor(x_6315)) + i_6319) < 1) || ((i64f(m::floor(x_6315)) + i_6319) > 126)) || (n_6321 < (21 * 128))) || (n_6321 >= (63 * 128))) || (l_g_SOL_5794.geti(n_6321) != 0)) {
                        break 'c2;
                    }
                    d_6322 = (((((i_6319 * i_6319) as f64) * 0.36) + (((j_6320 * j_6320) as f64) * 1.3)) / (R_6318 * R_6318));;
                    if (d_6322 < 3.0) {
                        { let t0 = n_6321; let t1 = h_6323.get(t0); let t2 = (t1 - (A_6317 * m::exp(((-d_6322) * 1.6)))); h_6323.set(t0, t2);  };
                    }
                }
                i_6319 = i_6319 + 1;
            }
            j_6320 = j_6320 + 1;
        }
    }

    fn f_splash_926(&self, x_6586: f64, y_6587: f64, k_6588: f64) {
        let _ = self.g_S_5801.r().sp_.r().push(Arr::<f64>::of(vec![x_6586, y_6587, 1e-9, k_6588]));
        self.f_drop_897(x_6586, (y_6587 + 1.0), (5.0 * k_6588), 2.4);
    }

    fn f_leap_922(&self, f_6557: &R<S18>, K_6558: &R<S21>) {
        let mut u_6559: f64 = f64::NAN;
        let mut x_6560: f64 = f64::NAN;
        let mut y_6561: f64 = f64::NAN;
        let mut v0_6562: f64 = f64::NAN;
        v0_6562 = f_6557.lp_.get();
        {  let t0 = f_6557.lp_.get(); let t1 = (t0 + (self.g_dt_5806.get() / 1.35)); f_6557.lp_.set(t1);  };
        u_6559 = f_6557.lp_.get();;
        x_6560 = (f_6557.jx_.get() - (15.0 * u_6559));;
        y_6561 = ((f_6557.jy_.get() + ((36.5 - f_6557.jy_.get()) * u_6559)) - ((56.0 * u_6559) * (1.0 - u_6559)));;
        f_6557.th_.set(m::atan2((y_6561 - f_6557.y_.get()), (x_6560 - f_6557.x_.get())));;
        f_6557.x_.set(x_6560);;
        f_6557.y_.set(y_6561);;
        {  let t2 = f_6557.my_.get(); let t3 = (t2 + self.f_clamp_826_1((1.0 - f_6557.my_.get()), (-3.0 * self.g_dt_5806.get()), (3.0 * self.g_dt_5806.get()))); f_6557.my_.set(t3);  };
        f_6557.v_.set(14.0);;
        f_6557.d_.set(0.0);;
        f_6557.am_.set(0.9);;
        f_6557.mo_.set(0.0);;
        self.f_chain_911(&f_6557, &K_6558);
        if (u_6559 >= 1.0) {
            f_6557.lp_.set(-1.0);;
            self.f_splash_926(f_6557.x_.get(), 37.0, 1.25);
            f_6557.th_.set(2.7);;
            f_6557.v_.set(9.0);;
            f_6557.hu_.set(1.0);;
        }
    }

    fn f_sm_828_0(&self, p_5967: f64, a_5968: i64, b_5969: i64) -> f64 {
        let mut t_5970: f64 = f64::NAN;
        t_5970 = self.f_clamp_826_0(((p_5967 - (a_5968 as f64)) / ((b_5969 - a_5968) as f64)), 0, 1);
        return ((t_5970 * t_5970) * (3.0 - (2.0 * t_5970)));
    }

    fn f_hold_912(&self, f_6484: &R<S18>, K_6485: &R<S21>, vx_6486: f64, vy_6487: f64) {
        let mut j_6488: i64 = 0;
        let mut n_6489: Ta<f64> = <Ta<f64>>::u();
        let mut sp_6490: f64 = f64::NAN;
        let mut k_6491: f64 = f64::NAN;
        let mut cx_6492: f64 = f64::NAN;
        let mut cy_6493: f64 = f64::NAN;
        n_6489 = f_6484.n_.get();
        sp_6490 = ((K_6485.L_.get() * self.f_sizeAt_913(f_6484.y_.get())) / 10.0);
        k_6491 = (1.0 - m::exp(((-self.g_dt_5806.get()) * 0.8)));
        cx_6492 = (m::cos(f_6484.th_.get()) * sp_6490);
        cy_6493 = ((m::sin(f_6484.th_.get()) * sp_6490) * 0.62);
        {  let t0 = f_6484.x_.get(); let t1 = (t0 + vx_6486); f_6484.x_.set(t1);  };
        {  let t2 = f_6484.y_.get(); let t3 = (t2 + vy_6487); f_6484.y_.set(t3);  };
        j_6488 = 0;;
        'l1: while (j_6488 < 11) {
            { let t4 = (j_6488 * 2); let t5 = n_6489.get(t4); let t6 = (t5 + vx_6486); n_6489.set(t4, t6);  };
            { let t7 = ((j_6488 * 2) + 1); let t8 = n_6489.get(t7); let t9 = (t8 + vy_6487); n_6489.set(t7, t9);  };
            { let t10 = (j_6488 * 2); let t11 = n_6489.get(t10); let t12 = (t11 + (((f_6484.x_.get() - (cx_6492 * (j_6488 as f64))) - n_6489.get((j_6488 * 2))) * k_6491)); n_6489.set(t10, t12);  };
            { let t13 = ((j_6488 * 2) + 1); let t14 = n_6489.get(t13); let t15 = (t14 + (((f_6484.y_.get() - (cy_6493 * (j_6488 as f64))) - n_6489.get(((j_6488 * 2) + 1))) * k_6491)); n_6489.set(t13, t15);  };
            j_6488 = j_6488 + 1;
        }
    }

    fn f_clear4_921(&self, i_6552: i64, x_6553: f64) -> i64 {
        let mut j_6554: i64 = 0;
        let mut k_6555: i64 = 0;
        let mut n_6556: Ta<f64> = <Ta<f64>>::u();
        j_6554 = 0;
        'l1: while (j_6554 < 5) {
            if (j_6554 != i_6552) {
                n_6556 = self.g_S_5801.r().K_.r().at(j_6554).n_.get();; k_6555 = 0;;
                'l2: while (k_6555 < 22) {
                    if ((m::abs((n_6556.get(k_6555) - x_6553)) < (if (self.g_pg_5807.get() == 6.0) { 1.5 } else { 4.0 })) && (m::abs((n_6556.get((k_6555 + 1)) - 37.0)) < 5.0)) {
                        return 0;
                    }
                    k_6555 = (k_6555 + 2);;
                }
            }
            j_6554 = j_6554 + 1;
        }
        return 1;
    }

    fn f_hs_829_0(&self, n_5971: f64) -> f64 {
        let mut n_2_9041: f64 = f64::NAN;
        n_2_9041 = (m::sin(((n_5971 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9041 - (i64f(m::floor(n_2_9041)) as f64));
    }

    fn f_swim_920(&self, f_6529: &R<S18>, i_6530: i64) {
        let mut K_6531: R<S21> = <R<S21>>::u();
        let mut m_6532: Sym = Sym(0);
        let mut gx_6533: f64 = f64::NAN;
        let mut gy_6534: f64 = f64::NAN;
        let mut dx_6535: f64 = f64::NAN;
        let mut dy_6536: f64 = f64::NAN;
        let mut d_6537: f64 = f64::NAN;
        let mut a_6538: f64 = f64::NAN;
        let mut e_6539: f64 = f64::NAN;
        let mut v_6540: f64 = f64::NAN;
        let mut u_6541: f64 = f64::NAN;
        let mut tr_6542: f64 = f64::NAN;
        let mut o_6543: Ta<f64> = <Ta<f64>>::u();
        let mut b_6544: i64 = 0;
        let mut j_6545: i64 = 0;
        let mut z_6546: f64 = f64::NAN;
        let mut hx_6547: f64 = f64::NAN;
        let mut hy_6548: f64 = f64::NAN;
        let mut ox_6549: f64 = f64::NAN;
        let mut oy_6550: f64 = f64::NAN;
        let mut bk_6551: f64 = f64::NAN;
        let mut u_3_9317: f64 = f64::NAN;
        let mut u_4_9318: f64 = f64::NAN;
        let mut u_5_9319: f64 = f64::NAN;
        let mut u_6_9320: f64 = f64::NAN;
        let mut u_7_9321: i64 = 0;
        let mut a_3_9331: f64 = f64::NAN;
        let mut e_3_9333: f64 = f64::NAN;
        let mut e_4_9334: f64 = f64::NAN;
        let mut z_2_9335: f64 = f64::NAN;
        let mut z_4_9337: f64 = f64::NAN;
        K_6531 = self.g_KOI_5889.get(i_6530);
        m_6532 = self.st.char_at(self.g_MODE_5894.getf(self.g_T3_5808.get()), self.g_pg_5807.get());
        tr_6542 = K_6531.tr_.get();
        {  let t0 = f_6529.ph_.get(); let t1 = (t0 + (self.g_dt_5806.get() * ((2.2 + (0.55 * f_6529.v_.get())) + ((if (m_6532 == Sym(74)) { 5 } else { 0 }) as f64)))); f_6529.ph_.set(t1);  };
        if (f_6529.lp_.get() >= 0.0) {
            self.f_leap_922(&f_6529, &K_6531); return;
        }
        self.f_goal_915(&f_6529, i_6530, m_6532);
        gx_6533 = self.g_G_5899.x_.get();;
        gy_6534 = self.g_G_5899.y_.get();;
        dx_6535 = (gx_6533 - f_6529.x_.get());;
        dy_6536 = ((gy_6534 - f_6529.y_.get()) / 0.62);;
        d_6537 = m::sqrt(((dx_6535 * dx_6535) + (dy_6536 * dy_6536)));;
        if ((self.g_G_5899.a_.get() > -9.0) && (d_6537 > 2.5)) {
            u_6541 = m::min((d_6537 * 0.55), 15.0);;
            dx_6535 = (dx_6535 - (m::cos(self.g_G_5899.a_.get()) * u_6541));;
            dy_6536 = (dy_6536 - (m::sin(self.g_G_5899.a_.get()) * u_6541));;
        }
        {  let t2 = self.f_clamp_826_0((f_6529.lt_.get() + (if (d_6537 > 17.0) { self.g_dt_5806.get() } else { ((-self.g_dt_5806.get()) * 2.0) })), 0, 9); f_6529.lt_.set(t2); };
        if (d_6537 > 17.0) {
            hx_6547 = (f_6529.x_.get() + (m::cos(f_6529.th_.get()) * 5.0));;
            hy_6548 = (f_6529.y_.get() + (m::sin(f_6529.th_.get()) * 3.1));;
            ox_6549 = { let a_ = { let a_ = 1e-9; bk_6551 = a_; a_ }; oy_6550 = a_; a_ };;
            j_6545 = 0;;
            'l1: while (j_6545 < 5) {
                'c1: {
                    if ((j_6545 == i_6530) || (self.g_S_5801.r().K_.r().at(j_6545).lp_.get() >= 0.0)) {
                        break 'c1;
                    }
                    o_6543 = self.g_S_5801.r().K_.r().at(j_6545).n_.get();;
                    b_6544 = 0;;
                    'l2: while (b_6544 < 10) {
                        a_6538 = (hx_6547 - o_6543.get((b_6544 * 2)));;
                        e_6539 = ((hy_6548 - o_6543.get(((b_6544 * 2) + 1))) / 0.62);;
                        z_6546 = ((a_6538 * a_6538) + (e_6539 * e_6539));;
                        if (z_6546 < 230.0) {
                            z_2_9335 = (((230.0 - z_6546) / 230.0) / (m::sqrt(z_6546) + 1.0));;
                            ox_6549 = (ox_6549 + (a_6538 * z_2_9335));;
                            oy_6550 = (oy_6550 + (e_6539 * z_2_9335));;
                            if ((z_2_9335 > bk_6551) && (j_6545 != 4)) {
                                bk_6551 = z_2_9335;;
                            }
                        }
                        b_6544 = (b_6544 + 2);;
                    }
                }
                j_6545 = j_6545 + 1;
            }
            {  let t3 = (if (i_6530 == 4) { 0.0 } else { (m::min(0.6, (bk_6551 * 4.5)) * (1.0 - (0.8 * self.f_sm_828_0(f_6529.lt_.get(), 3, 6)))) }); f_6529.bk_.set(t3); };
            z_4_9337 = (1.0 - self.f_sm_828_0(f_6529.lt_.get(), 3, 6));;
            ox_6549 = (ox_6549 * z_4_9337);;
            oy_6550 = (oy_6550 * z_4_9337);;
            u_3_9317 = m::sqrt(((ox_6549 * ox_6549) + (oy_6550 * oy_6550)));;
            if (u_3_9317 > 1.3) {
                ox_6549 = (ox_6549 * (1.3 / u_3_9317));;
                oy_6550 = (oy_6550 * (1.3 / u_3_9317));;
            }
            dx_6535 = (((dx_6535 / (d_6537 + 1.0)) * m::min(d_6537, 9.0)) + (ox_6549 * 9.0));;
            dy_6536 = (((dy_6536 / (d_6537 + 1.0)) * m::min(d_6537, 9.0)) + (oy_6550 * 9.0));;
            if (f_6529.y_.get() < 35.0) {
                dy_6536 = (dy_6536 + ((35.0 - f_6529.y_.get()) * 3.0));;
            }
            if (f_6529.y_.get() > 56.0) {
                dy_6536 = (dy_6536 - ((f_6529.y_.get() - 56.0) * 3.0));;
            }
            if (f_6529.x_.get() < 14.0) {
                dx_6535 = (dx_6535 + ((14.0 - f_6529.x_.get()) * 1.4));;
            }
            u_4_9318 = (82.0 + ((f_6529.y_.get() - 40.0) * 0.9));;
            if (f_6529.x_.get() > u_4_9318) {
                dx_6535 = (dx_6535 - ((f_6529.x_.get() - u_4_9318) * 1.8));;
            }
        }
        if !((self.g_G_5899.a_.get() > -9.0) && (d_6537 > 2.5)) {
            f_6529.bk_.set(1e-9);;
        }
        a_3_9331 = (if ((self.g_G_5899.a_.get() > -9.0) && (d_6537 < 2.5)) { self.g_G_5899.a_.get() } else { m::atan2(dy_6536, dx_6535) });;
        e_3_9333 = (self.f_mod_831(((a_3_9331 - f_6529.th_.get()) + 3.141592653589793), 6.283185307179586) - 3.141592653589793);;
        u_5_9319 = m::min((tr_6542 * (0.35 + m::min(1.0, (f_6529.v_.get() / 6.0)))), m::max((if (i_6530 == 1) { 0.6 } else { 0.95 }), (f_6529.v_.get() / (0.4 * K_6531.L_.get()))));;
        if (f_6529.hu_.get() > 0.0) {
            {  let t4 = f_6529.hu_.get(); let t5 = (t4 - self.g_dt_5806.get()); f_6529.hu_.set(t5);  };
            a_3_9331 = 3.141592653589793;;
            e_3_9333 = (self.f_mod_831(((a_3_9331 - f_6529.th_.get()) + 3.141592653589793), 6.283185307179586) - 3.141592653589793);;
        }
        if tr(self.g_S_5801.r().d[47].get()) {
            f_6529.th_.set(a_3_9331);;
        } else {
            {  let t6 = f_6529.th_.get(); let t7 = (t6 + (self.f_clamp_826_1((e_3_9333 * 2.2), (-u_5_9319), u_5_9319) * self.g_dt_5806.get())); f_6529.th_.set(t7);  };
        }
        v_6540 = ((m::min(self.g_G_5899.v_.get(), (0.4 + (d_6537 * 0.9))) * (1.0 - ((if ((d_6537 > 17.0) || (self.g_G_5899.a_.get() > -9.0)) { 0.78 } else { 0.55 }) * m::min(1.0, (m::abs(e_3_9333) / 1.7))))) * (1.0 - (f_6529.bk_.get() * 0.8)));;
        if ((self.g_G_5899.a_.get() > -9.0) && (d_6537 < 2.5)) {
            v_6540 = (if (m_6532 == Sym(74)) { 0.6 } else { (if (m::abs(e_3_9333) > 0.2) { 1.6 } else { 0.25 }) });;
        }
        if ((self.g_G_5899.a_.get() > -9.0) && (d_6537 < 7.0)) {
            e_4_9334 = (self.f_mod_831(((self.g_G_5899.a_.get() - f_6529.th_.get()) + 3.141592653589793), 6.283185307179586) - 3.141592653589793);;
            if (m::abs(e_4_9334) < 0.7) {
                v_6540 = 1e-9;;
                self.f_hold_912(&f_6529, &K_6531, (self.f_clamp_826_1(((gx_6533 - f_6529.x_.get()) * 1.1), (-4.5), 4.5) * self.g_dt_5806.get()), (self.f_clamp_826_0(((gy_6534 - f_6529.y_.get()) * 1.1), (-3), 3) * self.g_dt_5806.get()));
                {  let t8 = f_6529.th_.get(); let t9 = (t8 + ((self.f_clamp_826_1(e_4_9334, (-0.5), 0.5) * self.g_dt_5806.get()) - (if tr(self.g_S_5801.r().d[47].get()) { 0.0 } else { (self.f_clamp_826_1(((self.f_mod_831(((a_3_9331 - f_6529.th_.get()) + 3.141592653589793), 6.283185307179586) - 3.141592653589793) * 2.2), (-u_5_9319), u_5_9319) * self.g_dt_5806.get()) }))); f_6529.th_.set(t9);  };
            }
        }
        if (f_6529.hu_.get() > 0.0) {
            v_6540 = 3.0;;
        }
        {  let t10 = f_6529.v_.get(); let t11 = (t10 + self.f_clamp_826_1((v_6540 - f_6529.v_.get()), (-9.0 * self.g_dt_5806.get()), (12.0 * self.g_dt_5806.get()))); f_6529.v_.set(t11);  };
        {  let t12 = f_6529.x_.get(); let t13 = (t12 + ((m::cos(f_6529.th_.get()) * f_6529.v_.get()) * self.g_dt_5806.get())); f_6529.x_.set(t13);  };
        {  let t14 = f_6529.y_.get(); let t15 = (t14 + (((m::sin(f_6529.th_.get()) * f_6529.v_.get()) * self.g_dt_5806.get()) * 0.62)); f_6529.y_.set(t15);  };
        if (f_6529.y_.get() < 33.0) {
            {  let t16 = f_6529.y_.get(); let t17 = (t16 + ((33.0 - f_6529.y_.get()) * m::min(1.0, (self.g_dt_5806.get() * 3.0)))); f_6529.y_.set(t17);  };
        }
        if (f_6529.y_.get() > 60.0) {
            {  let t18 = f_6529.y_.get(); let t19 = (t18 + ((60.0 - f_6529.y_.get()) * m::min(1.0, (self.g_dt_5806.get() * 3.0)))); f_6529.y_.set(t19);  };
        }
        {  let t20 = f_6529.d_.get(); let t21 = (t20 + self.f_clamp_826_1((self.g_G_5899.d_.get() - f_6529.d_.get()), ((-0.12) * self.g_dt_5806.get()), (0.12 * self.g_dt_5806.get()))); f_6529.d_.set(t21);  };
        {  let t22 = f_6529.my_.get(); let t23 = (t22 + self.f_clamp_826_1((0.62 - f_6529.my_.get()), ((-0.8) * self.g_dt_5806.get()), (0.8 * self.g_dt_5806.get()))); f_6529.my_.set(t23);  };
        u_6_9320 = (if (m_6532 == Sym(74)) { 1.2 } else { (0.4 + (m::min(1.0, (f_6529.v_.get() / 12.0)) * 0.8)) });;
        {  let t24 = f_6529.am_.get(); let t25 = (t24 + ((u_6_9320 - f_6529.am_.get()) * m::min(1.0, (self.g_dt_5806.get() * 2.0)))); f_6529.am_.set(t25);  };
        self.f_chain_911(&f_6529, &K_6531);
        u_7_9321 = (if (((self.g_pg_5807.get() == 5.0) && (m::sin(((self.g_t_5805.get() * 0.8) + ((i_6530 as f64) * 1.7))) > 0.5)) || (((self.g_pg_5807.get() == 3.0) || (self.g_pg_5807.get() == 0.0)) && (m::sin(((self.g_t_5805.get() * 0.37) + ((i_6530 as f64) * 1.6))) > 0.93))) { 1 } else { 0 });;
        {  let t26 = f_6529.mo_.get(); let t27 = (t26 + self.f_clamp_826_1(((u_7_9321 as f64) - f_6529.mo_.get()), (-5.0 * self.g_dt_5806.get()), (5.0 * self.g_dt_5806.get()))); f_6529.mo_.set(t27);  };
        {  let t28 = f_6529.q_.get(); let t29 = (t28 - self.g_dt_5806.get()); f_6529.q_.set(t29);  };
        if (((f_6529.q_.get() < 0.0) && (f_6529.d_.get() < 0.2)) && (f_6529.mo_.get() > 0.5)) {
            f_6529.q_.set(1.5);;
            self.f_drop_897((f_6529.x_.get() + (m::cos(f_6529.th_.get()) * 2.0)), f_6529.y_.get(), 1.5, 1.3);
        }
        {  let t30 = f_6529.wk_.get(); let t31 = (t30 - self.g_dt_5806.get()); f_6529.wk_.set(t31);  };
        if (((f_6529.wk_.get() < 0.0) && (f_6529.d_.get() < 0.16)) && (f_6529.v_.get() > 4.0)) {
            f_6529.wk_.set(0.25);;
            self.f_drop_897((f_6529.x_.get() + m::cos(f_6529.th_.get())), f_6529.y_.get(), (0.03 * f_6529.v_.get()), 1.1);
        }
        if (((((((((((tr(self.g_LEAP_5910.getf(self.g_pg_5807.get())) && (self.g_S_5801.r().d[46].get() < 0.0)) && (self.g_S_5801.r().d[15].get() < 0.02)) && (self.g_S_5801.r().d[14].get() < 0.1)) && (i_6530 < 4)) && (i_6530 != 1)) && (f_6529.x_.get() > 38.0)) && (f_6529.x_.get() < 50.0)) && (f_6529.y_.get() < 41.0)) && (self.f_clear4_921(i_6530, (f_6529.x_.get() - 8.0)) != 0)) && (m::cos(f_6529.th_.get()) < (-0.8))) && (f_6529.v_.get() > 3.0)) {
            { let t32 = self.g_S_5801.get(); let t33 = (self.g_LEAP_5910.getf(self.g_pg_5807.get()) * (0.8 + (0.4 * self.f_hs_829_0((self.g_S_5801.r().d[37].get() + (i64f(m::floor(self.g_t_5805.get())) as f64)))))); t32.d[46].set(t33); };
            f_6529.lp_.set(1e-9);;
            f_6529.jx_.set(f_6529.x_.get());;
            f_6529.jy_.set(f_6529.y_.get());;
            self.f_splash_926((f_6529.x_.get() - 3.0), (f_6529.y_.get() - 1.0), 0.7);
        }
    }

    fn f_ripple_898(&self) {
        let l_g_CXX_5797 = self.g_CXX_5797.sl();
        let l_g_CYY_5798 = self.g_CYY_5798.sl();
        let l_g_SOL_5794 = self.g_SOL_5794.sl();
        let l_g_EDG_5795 = self.g_EDG_5795.sl();
        let mut i_6324: i64 = 0;
        let mut x_6325: i64 = 0;
        let mut y_6326: f64 = f64::NAN;
        let mut h_6327: Ta<f32> = <Ta<f32>>::u();
        let mut u_6328: Ta<f32> = <Ta<f32>>::u();
        let mut a_6329: f64 = f64::NAN;
        let mut hx_6330: f64 = f64::NAN;
        let mut hy_6331: f64 = f64::NAN;
        let mut v_6332: f64 = f64::NAN;
        let mut big_6333: f64 = f64::NAN;
        let mut a_2_9181: f64 = f64::NAN;
        let mut a_4_9183: [f64; 2] = <[f64; 2]>::u();
        let mut a_5_9184: f64 = f64::NAN;
        let mut a_6_9185: f64 = f64::NAN;
        let mut a_7_9186: f64 = f64::NAN;
        let mut y_3_9188: i64 = 0;
        let mut i_3_9193: i64 = 0;
        h_6327 = self.g_S_5801.r().h_.get();
        u_6328 = self.g_S_5801.r().u_.get();
        big_6333 = self.g_r_5804.r().get(5);
        { let t0 = self.g_S_5801.get(); let t1 = t0.d[6].get(); let t2 = (t1 + ((((((self.g_r_5804.r().get(5) * 0.27) + (self.g_r_5804.r().get(6) * 1.3)) + (self.g_r_5804.r().get(7) * 0.7)) + (self.g_r_5804.r().get(8) * 0.3)) + (self.g_r_5804.r().get(11) * 0.6)) - (self.g_r_5804.r().get(11) * 1.3))); t0.d[6].set(t2);  };
        'l1: while (self.g_S_5801.r().d[6].get() > 1.0) {
            { let t3 = self.g_S_5801.get(); let t4 = t3.d[6].get(); let n_ = t4 - 1.0; t3.d[6].set(n_);  };
            { let t5 = self.g_S_5801.get(); let t6 = t5.d[7].get(); let n_ = t6 + 1.0; t5.d[7].set(n_);  };
            a_6329 = self.f_hs_829_0((self.g_S_5801.r().d[7].get() * 5.3));;
            y_6326 = (23.0 + (40.0 * m::pow(self.f_hs_829_0((self.g_S_5801.r().d[7].get() * 3.1)), 0.8)));;
            a_2_9181 = (if (big_6333 > 0.3) { (1.1 + (((3.6 * a_6329) * a_6329) * a_6329)) } else { (0.5 + (0.6 * a_6329)) });;
            self.f_drop_897((self.f_hs_829_0((self.g_S_5801.r().d[7].get() * 1.7)) * 128.0), y_6326, a_2_9181, ((if (big_6333 > 0.3) { (1.1 + (a_2_9181 * 0.35)) } else { 1.0 }) * (0.7 + ((y_6326 - 22.0) * 0.016))));
        }
        { let t7 = self.g_S_5801.get(); let t8 = t7.d[8].get(); let t9 = (t8 - ((0.05 * (1.0 + (2.0 * self.g_WIND_5819.get()))) * (1.0 - (0.8 * self.g_w_5803.r().get(10))))); t7.d[8].set(t9);  };
        if (self.g_S_5801.r().d[8].get() < 0.0) {
            { let t10 = self.g_S_5801.get(); let t11 = t10.d[9].get(); let n_ = t11 + 1.0; t10.d[9].set(n_);  };
            { let t12 = self.g_S_5801.get(); let t13 = (0.8 + (0.8 * self.f_hs_829_0((self.g_S_5801.r().d[9].get() * 1.9)))); t12.d[8].set(t13); };
            a_4_9183 = self.g_TIP_5853.getf((self.g_S_5801.r().d[9].get() % 5.0));;
            self.f_drop_897((a_4_9183[0] - (10.0 * self.g_S_5801.r().d[22].get())), a_4_9183[1], 0.9, 1.0);
        }
        a_5_9184 = (0.15 * self.g_S_5801.r().d[24].get());;
        { let t14 = self.g_S_5801.get(); let t15 = t14.d[7].get(); let n_ = t15 + 1.0; t14.d[7].set(n_);  };
        self.f_drop_897((11.0 + (12.0 * self.f_hs_829_0((self.g_S_5801.r().d[7].get() * 2.3)))), (32.0 + (self.f_hs_829_0((self.g_S_5801.r().d[7].get() * 7.1)) * 2.0)), a_5_9184, 1.0);
        if (self.g_r_5804.r().get(6) > 0.2) {
            self.f_drop_897(vgf(&self.g_SPX_5861, (self.g_S_5801.r().d[7].get() % 7.0)), 24.0, (0.5 * self.g_r_5804.r().get(6)), 1.0);
        }
        y_3_9188 = 21;;
        'l2: while (y_3_9188 < 63) {
            hx_6330 = l_g_CXX_5797.get(y_3_9188);;
            hy_6331 = l_g_CYY_5798.get(y_3_9188);;
            x_6325 = 1;; i_6324 = ((y_3_9188 * 128) + 1);;
            'l3: while (x_6325 < 127) {
                'c3: {
                    if (l_g_SOL_5794.geti(i_6324) != 0) {
                        break 'c3;
                    }
                    a_6_9185 = h_6327.get(i_6324);;
                    v_6332 = ((u_6328.get(i_6324) + (hx_6330 * (((h_6327.get((i_6324 - 1)) + h_6327.get((i_6324 + 1))) - a_6_9185) - a_6_9185))) + (hy_6331 * (((h_6327.get((i_6324 - 128)) + h_6327.get((i_6324 + 128))) - a_6_9185) - a_6_9185)));;
                    v_6332 = (v_6332 * l_g_EDG_5795.get(i_6324));;
                    u_6328.set(i_6324, (if ((v_6332 < 0.00001) && (v_6332 > (-0.00001))) { 0.0 } else { v_6332 }));;
                }
                x_6325 = x_6325 + 1; i_6324 = i_6324 + 1;
            }
            y_3_9188 = y_3_9188 + 1;
        }
        i_3_9193 = (21 * 128);;
        'l4: while (i_3_9193 < (63 * 128)) {
            if !(l_g_SOL_5794.geti(i_3_9193) != 0) {
                a_7_9186 = ((h_6327.get(i_3_9193) + u_6328.get(i_3_9193)) * 0.995);;
                h_6327.set(i_3_9193, (if ((a_7_9186 < 0.00001) && (a_7_9186 > (-0.00001))) { 0.0 } else { a_7_9186 }));;
            }
            i_3_9193 = i_3_9193 + 1;
        }
    }

    fn f_warmUp_951(&self) {
        let l_g_SHO_5792 = self.g_SHO_5792.sl();
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let mut a_6807: f64 = f64::NAN;
        let mut i_6808: i64 = 0;
        let mut k_6809: i64 = 0;
        let mut l_6810: f64 = f64::NAN;
        let mut i_2_9476: i64 = 0;
        let mut i_3_9477: i64 = 0;
        let mut i_4_9478: i64 = 0;
        a_6807 = self.g_dt_5806.get();
        l_6810 = self.g_S_5801.r().d[46].get();
        self.g_dt_5806.set(0.05);;
        self.g_WIND_5819.set(self.g_WI_5952.getf(self.g_pg_5807.get()));;
        i_6808 = 0;;
        'l1: while (i_6808 < 128) {
            l_g_LV_5864.set(i_6808, (l_g_SHO_5792.get(i_6808) - self.g_S_5801.r().d[12].get()));;
            i_6808 = i_6808 + 1;
        }
        i_2_9476 = 0;;
        'l2: while (i_2_9476 < 5) {
            let _ = (self.g_S_5801.r().K_.get()).push(self.f_newKoi_914(i_2_9476));
            i_2_9476 = i_2_9476 + 1;
        }
        self.g_S_5801.r().d[47].set(0.0);;
        i_3_9477 = 0;;
        'l3: while (i_3_9477 < 700) {
            self.g_t_5805.set(((self.g_S_5801.r().d[3].get() - 35.0) + ((i_3_9477 as f64) * 0.05)));;
            self.g_S_5801.r().d[46].set(9.0);;
            self.f_ringTick_919();
            k_6809 = 0;;
            'l4: while (k_6809 < 5) {
                self.f_swim_920(&self.g_S_5801.r().K_.r().get(k_6809), k_6809);
                k_6809 = k_6809 + 1;
            }
            i_3_9477 = i_3_9477 + 1;
        }
        self.g_S_5801.r().d[46].set(l_6810);;
        i_4_9478 = 0;;
        'l5: while (i_4_9478 < 60) {
            self.f_ripple_898();
            i_4_9478 = i_4_9478 + 1;
        }
        self.g_t_5805.set(self.g_S_5801.r().d[3].get());;
        self.g_dt_5806.set(a_6807);;
    }

    fn f_mx_830(&self, a_5972: &Arr<f64>, b_5973: &Arr<f64>, t_5974: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5972.get(0) + ((b_5973.get(0) - a_5972.get(0)) * t_5974)), (a_5972.get(1) + ((b_5973.get(1) - a_5972.get(1)) * t_5974)), (a_5972.get(2) + ((b_5973.get(2) - a_5972.get(2)) * t_5974))]);
    }

    fn f_by_866(&self, A_6149: &Arr<f64>) -> f64 {
        let mut z_6150: f64 = f64::NAN;
        let mut i_6151: i64 = 0;
        z_6150 = 1e-9;
        i_6151 = 0;
        'l1: while (i_6151 < 12) {
            z_6150 = (z_6150 + (A_6149.get(i_6151) * self.g_w_5803.r().get(i_6151)));;
            i_6151 = i_6151 + 1;
        }
        return z_6150;
    }

    fn f_to_867_0(&self, key_6152: Sym, v_6153: f64, sp_6154: f64) -> f64 {
        { let t0 = self.g_S_5801.get(); let t1 = key_6152; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_826_1((v_6153 - self.g_S_5801.r().dg(key_6152)), ((-sp_6154) * self.g_dt_5806.get()), (sp_6154 * self.g_dt_5806.get()))); t0.ds(t1, t3);  };
        return self.g_S_5801.r().dg(key_6152);
    }

    fn f_to_867_1(&self, key_6152: Sym, v_6153: i64, sp_6154: f64) -> f64 {
        { let t0 = self.g_S_5801.get(); let t1 = key_6152; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_826_1(((v_6153 as f64) - self.g_S_5801.r().dg(key_6152)), ((-sp_6154) * self.g_dt_5806.get()), (sp_6154 * self.g_dt_5806.get()))); t0.ds(t1, t3);  };
        return self.g_S_5801.r().dg(key_6152);
    }

    fn f_begin_952(&self, c_6811: &R<S9>, o_6812: &R<S0>) {
        let mut k_6813: R<S12> = <R<S12>>::u();
        let mut i_6814: i64 = 0;
        let mut a_6815: Ta<f64> = <Ta<f64>>::u();
        let mut u_6816: i64 = 0;
        let mut born_6817: i64 = 0;
        let mut i_2_9480: i64 = 0;
        let mut i_3_9481: i64 = 0;
        let mut i_4_9482: i64 = 0;
        let mut a_2_9483: Ta<f64> = <Ta<f64>>::u();
        k_6813 = self.f_wk_88(&c_6811, &o_6812);
        born_6817 = 0;
        self.g_S_5801.set(c_6811.st_.r().kpd_.get());;
        self.g_F_5763.set(self.g_fb_5.clone());;
        self.g_dt_5806.set(k_6813.dt_.get());;
        self.g_GL_5817.set_len(0.0);
        self.g_mem_5818.set(R::new(S16 {  }));;
        self.g_pg_5807.set(self.g_PG_5956.dg(o_6812.page_.get()));;
        if (self.g_pg_5807.get().is_nan()) {
            self.g_pg_5807.set(((if (o_6812.wx_.get() == Sym(134)) { 11 } else { (if (o_6812.wx_.get() == Sym(133)) { 5 } else { (if (o_6812.wx_.get() == Sym(135)) { 9 } else { (if (o_6812.wind_.get() >= ((if (self.g_S_5801.get().some() && (self.g_S_5801.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6812.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5808.set(((if (o_6812.tod_.get() == Sym(132)) { 2 } else { (if (o_6812.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        if !self.g_S_5801.get().some() {
            { let t0 = c_6811.st_.get(); let t1 = self.f_setup_950(); t0.kpd_.set(t1); };
            born_6817 = 1;;
        }
        { let t2 = self.g_S_5801.get(); let t3 = t2.d[3].get(); let t4 = (t3 + self.g_dt_5806.get()); t2.d[3].set(t4);  };
        { let t5 = self.g_S_5801.get(); let t6 = t5.d[4].get(); let n_ = t6 + 1.0; t5.d[4].set(n_);  };
        self.g_t_5805.set(self.g_S_5801.r().d[3].get());;
        if !same(self.g_S_5801.r().d[0].get(), self.g_pg_5807.get()) {
            self.g_S_5801.r().d[29].set(((if ((((self.g_S_5801.r().d[0].get() >= 5.0) && (self.g_S_5801.r().d[0].get() <= 8.0)) && (self.g_pg_5807.get() < 2.0)) || (tr(self.g_S_5801.r().d[29].get()) && (self.g_pg_5807.get() < 2.0))) { 1 } else { 0 }) as f64));;
            if !((self.g_S_5801.r().d[0].get() < 2.0) && (self.g_pg_5807.get() < 2.0)) {
                self.g_S_5801.r().d[2].set(0.0);;
            }
            self.g_S_5801.r().d[48].set(0.0);;
        }
        self.g_S_5801.r().d[1].set(self.g_T3_5808.get());;
        { let t7 = self.g_S_5801.get(); let t8 = t7.d[2].get(); let t9 = (t8 + self.g_dt_5806.get()); t7.d[2].set(t9);  };
        self.g_S_5801.r().d[0].set(self.g_pg_5807.get());;
        i_6814 = 0;;
        'l1: while (i_6814 < 12) {
            { let t10 = (self.g_S_5801.r().v_.get()); let t11 = i_6814; let t12 = t10.get(t11); let t13 = (t12 + ((((if ((i_6814 as f64) == self.g_pg_5807.get()) { 1 } else { 0 }) as f64) - self.g_S_5801.r().v_.r().get(i_6814)) * (1.0 - m::exp(((-self.g_dt_5806.get()) * 0.21))))); t10.set(t11, t13);  };
            { let t14 = (self.g_S_5801.r().r_.get()); let t15 = i_6814; let t16 = self.f_clamp_826_0((self.g_S_5801.r().r_.r().get(i_6814) + (if ((i_6814 as f64) == self.g_pg_5807.get()) { (if (self.g_S_5801.r().d[2].get() > 3.0) { (self.g_dt_5806.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5806.get()) / 8.0) })), 0, 1); t14.set(t15, t16); };
            i_6814 = i_6814 + 1;
        }
        self.g_r_5804.set(self.g_S_5801.r().r_.get());;
        a_6815 = self.f_share_947(&self.g_S_5801.r().v_.get());;
        i_2_9480 = 0;;
        'l2: while (i_2_9480 < 12) {
            self.g_S_5801.r().wv_.r().set(i_2_9480, a_6815.get(i_2_9480));;
            i_2_9480 = i_2_9480 + 1;
        }
        self.g_w_5803.set(self.g_S_5801.r().wv_.get());;
        i_3_9481 = 0;;
        'l3: while (i_3_9481 < 3) {
            { let t17 = (self.g_S_5801.r().hv_.get()); let t18 = i_3_9481; let t19 = self.f_clamp_826_0((self.g_S_5801.r().hv_.r().get(i_3_9481) + ((if ((i_3_9481 as f64) == self.g_T3_5808.get()) { self.g_dt_5806.get() } else { (-self.g_dt_5806.get()) }) / 10.0)), 0, 1); t17.set(t18, t19); };
            i_3_9481 = i_3_9481 + 1;
        }
        a_2_9483 = self.f_share_947(&self.g_S_5801.r().hv_.get());;
        i_4_9482 = 0;;
        'l4: while (i_4_9482 < 3) {
            self.g_S_5801.r().ha_.r().set(i_4_9482, a_2_9483.get(i_4_9482));;
            i_4_9482 = i_4_9482 + 1;
        }
        self.g_wd_5809.set(self.g_S_5801.r().ha_.r().get(0));;
        self.g_wu_5810.set(self.g_S_5801.r().ha_.r().get(1));;
        self.g_wn_5811.set(self.g_S_5801.r().ha_.r().get(2));;
        self.g_P_5802.set(R::new(S20 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        self.f_palette_949();
        if (born_6817 != 0) {
            self.f_warmUp_951();
        }
        self.g_ik_5815.set(self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[0].get(), &self.g_P_5802.r().d[1].get(), 0.5), &Arr::<f64>::of(vec![18.0, 14.0, 58.0]), 0.62));;
        self.g_foam_5816.set(self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.5 * self.g_wd_5809.get())), &self.g_P_5802.r().d[3].get(), 0.12));;
        self.g_sunV_5812.set((self.g_wu_5810.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.45, 0.0, 0.0, 1.0, 0.0, 0.0, 0.5, 0.0]))));;
        self.g_moonV_5813.set((self.g_wn_5811.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.3, 0.0, 0.0, 0.9, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_dark_5814.set((((self.g_wu_5810.get() * self.f_by_866(&Arr::<f64>::of(vec![0.22, 0.22, 0.24, 0.24, 0.16, 0.24, 0.26, 0.22, 0.24, 0.16, 0.24, 0.3]))) + (self.g_wn_5811.get() * self.f_by_866(&Arr::<f64>::of(vec![0.3, 0.28, 0.3, 0.32, 0.26, 0.32, 0.32, 0.22, 0.32, 0.22, 0.28, 0.36])))) + (self.g_wd_5809.get() * self.f_by_866(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.05, 0.05, 0.07, 0.13, 0.0, 0.11, 0.0, 0.0, 0.13])))));;
        self.g_WIND_5819.set(self.f_by_866(&self.g_WI_5952));;
        { let t20 = self.g_S_5801.get(); let t21 = self.f_by_866(&self.g_LEA_5950); t20.d[22].set(t21); };
        { let t22 = self.g_S_5801.get(); let t23 = self.f_by_866(&self.g_GAM_5951); t22.d[23].set(t23); };
        { let t24 = self.g_S_5801.get(); let t25 = self.f_by_866(&self.g_CHO_5949); t24.d[21].set(t25); };
        { let t26 = self.g_S_5801.get(); let t27 = self.f_by_866(&self.g_FW_5953); t26.d[24].set(t27); };
        { let t28 = self.g_S_5801.get(); let t29 = t28.d[31].get(); let t30 = (t29 + (self.g_dt_5806.get() * (0.5 + (1.9 * self.g_WIND_5819.get())))); t28.d[31].set(t30);  };
        { let t31 = self.g_S_5801.get(); let t32 = t31.d[32].get(); let t33 = (t32 + (self.g_dt_5806.get() * (1.6 + (9.0 * self.g_WIND_5819.get())))); t31.d[32].set(t33);  };
        { let t34 = self.g_S_5801.get(); let t35 = t34.d[25].get(); let t36 = (t35 + (self.g_dt_5806.get() * (15.0 + (6.0 * self.g_S_5801.r().d[24].get())))); t34.d[25].set(t36);  };
        { let t37 = self.g_S_5801.get(); let t38 = t37.d[33].get(); let t39 = (t38 + (self.g_dt_5806.get() * (1.0 + ((6.0 * self.g_WIND_5819.get()) * self.g_WIND_5819.get())))); t37.d[33].set(t39);  };
        { let t40 = self.g_S_5801.get(); let t41 = t40.d[34].get(); let t42 = (t41 + (self.g_dt_5806.get() * (0.4 + (0.8 * self.g_WIND_5819.get())))); t40.d[34].set(t42);  };
        u_6816 = (if (self.g_S_5801.r().d[2].get() > 5.0) { 1 } else { 0 });;
        let _ = self.f_to_867_0(Sym(138), self.g_LVL_5947.getf(self.g_pg_5807.get()), (0.35 * (u_6816 as f64)));
        let _ = self.f_to_867_1(Sym(139), (if (self.g_pg_5807.get() == 9.0) { 1 } else { 0 }), (0.085 * (u_6816 as f64)));
        let _ = self.f_to_867_1(Sym(140), (if (self.g_pg_5807.get() == 8.0) { 1 } else { 0 }), (0.09 * (u_6816 as f64)));
        let _ = self.f_to_867_0(Sym(141), (if (self.g_pg_5807.get() == 9.0) { 1.07 } else { (if (self.g_pg_5807.get() == 8.0) { 0.26 } else { 0.0 }) }), (0.085 * (u_6816 as f64)));
        let _ = self.f_to_867_1(Sym(142), (if (self.g_pg_5807.get() == 7.0) { 1 } else { 0 }), (0.08 * (u_6816 as f64)));
        let _ = self.f_to_867_0(Sym(143), self.g_WET_5948.getf(self.g_pg_5807.get()), (0.1 * (u_6816 as f64)));
        let _ = self.f_to_867_1(Sym(144), (if ((self.g_pg_5807.get() == 3.0) || (self.g_pg_5807.get() == 2.0)) { 1 } else { 0 }), 0.1);
        let _ = self.f_to_867_0(Sym(145), (if (self.g_pg_5807.get() == 4.0) { 0.55 } else { 0.0 }), 0.06);
        let _ = self.f_to_867_0(Sym(146), self.g_LMP_5955.atf(self.g_T3_5808.get()).getf(self.g_pg_5807.get()), 0.3);
        let _ = self.f_to_867_0(Sym(147), self.g_BLO_5954.atf(self.g_T3_5808.get()).getf(self.g_pg_5807.get()), 0.2);
        { let t43 = self.g_S_5801.get(); let t44 = t43.d[30].get(); let t45 = (t44 + (self.g_dt_5806.get() * ((0.8 + (1.5 * self.g_w_5803.r().get(2))) + (1.4 * self.g_w_5803.r().get(11))))); t43.d[30].set(t45);  };
        { let t46 = self.g_S_5801.get(); let t47 = t46.d[20].get(); let t48 = (t47 + (self.g_dt_5806.get() / 34.0)); t46.d[20].set(t48);  };
        { let t49 = self.g_S_5801.get(); let t50 = t49.d[49].get(); let t51 = (t50 + (self.g_dt_5806.get() * 4.0)); t49.d[49].set(t51);  };
    }

    fn f_q_832_0(&self, x_5977: f64, y_5978: f64, c_5979: &Arr<f64>, a_5980: f64) {
        let mut i_5981: i64 = 0;
        let mut x_2_9042: i64 = 0;
        let mut y_2_9043: i64 = 0;
        x_2_9042 = i64f(m::floor(x_5977));;
        y_2_9043 = i64f(m::floor(y_5978));;
        if ((((x_2_9042 < 0) || (y_2_9043 < 0)) || (x_2_9042 >= 128)) || (y_2_9043 >= 64)) {
            return;
        }
        i_5981 = (((y_2_9043 * 128) + x_2_9042) * 3);
        if (a_5980.is_nan() || (a_5980 >= 1.0)) {
            self.g_F_5763.r().set(i_5981, c_5979.get(0));;
            self.g_F_5763.r().set((i_5981 + 1), c_5979.get(1));;
            self.g_F_5763.r().set((i_5981 + 2), c_5979.get(2));;
        } else {
            if (a_5980 > 0.0) {
                { let t0 = self.g_F_5763.get(); let t1 = i_5981; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5979.get(0) - (self.g_F_5763.r().geti(i_5981) as f64)) * a_5980)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_5981 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5979.get(1) - (self.g_F_5763.r().geti((i_5981 + 1)) as f64)) * a_5980)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_5981 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5979.get(2) - (self.g_F_5763.r().geti((i_5981 + 2)) as f64)) * a_5980)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_sm_828_1(&self, p_5967: f64, a_5968: i64, b_5969: f64) -> f64 {
        let mut t_5970: f64 = f64::NAN;
        t_5970 = self.f_clamp_826_0(((p_5967 - (a_5968 as f64)) / (b_5969 - (a_5968 as f64))), 0, 1);
        return ((t_5970 * t_5970) * (3.0 - (2.0 * t_5970)));
    }

    fn f_glo_839_0(&self, cx_6017: i64, cy_6018: f64, r_6019: i64, c_6020: &Arr<f64>, a_6021: f64) {
        let mut g_6022: Ta<f32> = <Ta<f32>>::u();
        let mut n_6023: i64 = 0;
        let mut x_6024: i64 = 0;
        let mut y_6025: i64 = 0;
        let mut d_6026: f64 = f64::NAN;
        let mut i_6027: i64 = 0;
        let mut cx_2_9059: i64 = 0;
        let mut cy_2_9060: i64 = 0;
        let mut y_3_9062: i64 = 0;
        let mut x_3_9064: i64 = 0;
        let mut d_3_9066: f64 = f64::NAN;
        cx_2_9059 = cx_6017;;
        cy_2_9060 = i64f(m::round(cy_6018));;
        g_6022 = self.g_GM_5775.get((r_6019 as f64));
        n_6023 = ((2 * r_6019) + 1);
        if (a_6021 <= 0.01) {
            return;
        }
        if !g_6022.clone().some() {
            g_6022 = { let t0 = r_6019; let t1 = Ta::<f32>::new(((n_6023 * n_6023) as f64)); self.g_GM_5775.set((t0 as f64), t1.clone()); t1 };;
            y_6025 = (-r_6019);;
            'l1: while (y_6025 <= r_6019) {
                x_6024 = (-r_6019);;
                'l2: while (x_6024 <= r_6019) {
                    d_6026 = m::max(0.0, (1.0 - (m::sqrt((((x_6024 * x_6024) + (y_6025 * y_6025)) as f64)) / (r_6019 as f64))));;
                    g_6022.set(((((y_6025 + r_6019) * n_6023) + x_6024) + r_6019), ((d_6026 * d_6026) * (1.6 - (0.6 * d_6026))));;
                    x_6024 = x_6024 + 1;
                }
                y_6025 = y_6025 + 1;
            }
        }
        y_3_9062 = 0.max((cy_2_9060 - r_6019));;
        'l3: while (y_3_9062 <= (64 - 1).min((cy_2_9060 + r_6019))) {
            x_3_9064 = 0.max((cx_2_9059 - r_6019));;
            'l4: while (x_3_9064 <= (128 - 1).min((cx_2_9059 + r_6019))) {
                'c4: {
                    d_3_9066 = (g_6022.get(((((((y_3_9062 - cy_2_9060) + r_6019) * n_6023) + x_3_9064) - cx_2_9059) + r_6019)) * a_6021);;
                    if !tr(d_3_9066) {
                        break 'c4;
                    }
                    i_6027 = (((y_3_9062 * 128) + x_3_9064) * 3);;
                    { let t2 = self.g_F_5763.get(); let t3 = i_6027; let t4 = t2.geti(t3); let t5 = ((t4 as f64) + ((c_6020.get(0) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti(i_6027) as f64) / 255.0)))); t2.set(t3, t5);  };
                    { let t6 = self.g_F_5763.get(); let t7 = (i_6027 + 1); let t8 = t6.geti(t7); let t9 = ((t8 as f64) + ((c_6020.get(1) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti((i_6027 + 1)) as f64) / 255.0)))); t6.set(t7, t9);  };
                    { let t10 = self.g_F_5763.get(); let t11 = (i_6027 + 2); let t12 = t10.geti(t11); let t13 = ((t12 as f64) + ((c_6020.get(2) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti((i_6027 + 2)) as f64) / 255.0)))); t10.set(t11, t13);  };
                }
                x_3_9064 = x_3_9064 + 1;
            }
            y_3_9062 = y_3_9062 + 1;
        }
    }

    fn f_q_832_1(&self, x_5977: i64, y_5978: i64, c_5979: &Arr<f64>, a_5980: f64) {
        let mut i_5981: i64 = 0;
        let mut x_2_9042: i64 = 0;
        let mut y_2_9043: i64 = 0;
        x_2_9042 = x_5977;;
        y_2_9043 = y_5978;;
        if ((((x_2_9042 < 0) || (y_2_9043 < 0)) || (x_2_9042 >= 128)) || (y_2_9043 >= 64)) {
            return;
        }
        i_5981 = (((y_2_9043 * 128) + x_2_9042) * 3);
        if (a_5980.is_nan() || (a_5980 >= 1.0)) {
            self.g_F_5763.r().set(i_5981, c_5979.get(0));;
            self.g_F_5763.r().set((i_5981 + 1), c_5979.get(1));;
            self.g_F_5763.r().set((i_5981 + 2), c_5979.get(2));;
        } else {
            if (a_5980 > 0.0) {
                { let t0 = self.g_F_5763.get(); let t1 = i_5981; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5979.get(0) - (self.g_F_5763.r().geti(i_5981) as f64)) * a_5980)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_5981 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5979.get(1) - (self.g_F_5763.r().geti((i_5981 + 1)) as f64)) * a_5980)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_5981 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5979.get(2) - (self.g_F_5763.r().geti((i_5981 + 2)) as f64)) * a_5980)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_disc_840(&self, cx_6028: i64, cy_6029: f64, r_6030: f64, c_6031: &Arr<f64>, a_6032: f64) {
        let mut y_6033: i64 = 0;
        let mut h_6034: f64 = f64::NAN;
        let mut x_6035: i64 = 0;
        y_6033 = i64f(m::ceil((cy_6029 - r_6030)));
        'l1: while ((y_6033 as f64) <= (cy_6029 + r_6030)) {
            h_6034 = m::sqrt(m::max(0.0, ((r_6030 * r_6030) - (((y_6033 as f64) - cy_6029) * ((y_6033 as f64) - cy_6029)))));
            x_6035 = i64f(m::ceil(((cx_6028 as f64) - h_6034)));
            'l2: while ((x_6035 as f64) <= ((cx_6028 as f64) + h_6034)) {
                self.f_q_832_1(x_6035, y_6033, &c_6031, a_6032);
                x_6035 = x_6035 + 1;
            }
            y_6033 = y_6033 + 1;
        }
    }

    fn f_moonC_873(&self) -> Arr<f64> {
        return self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 254.0, 244.0]), 0.6);
    }

    fn f_glo_839_1(&self, cx_6017: i64, cy_6018: i64, r_6019: i64, c_6020: &Arr<f64>, a_6021: f64) {
        let mut g_6022: Ta<f32> = <Ta<f32>>::u();
        let mut n_6023: i64 = 0;
        let mut x_6024: i64 = 0;
        let mut y_6025: i64 = 0;
        let mut d_6026: f64 = f64::NAN;
        let mut i_6027: i64 = 0;
        let mut cx_2_9059: i64 = 0;
        let mut cy_2_9060: i64 = 0;
        let mut y_3_9062: i64 = 0;
        let mut x_3_9064: i64 = 0;
        let mut d_3_9066: f64 = f64::NAN;
        cx_2_9059 = cx_6017;;
        cy_2_9060 = cy_6018;;
        g_6022 = self.g_GM_5775.get((r_6019 as f64));
        n_6023 = ((2 * r_6019) + 1);
        if (a_6021 <= 0.01) {
            return;
        }
        if !g_6022.clone().some() {
            g_6022 = { let t0 = r_6019; let t1 = Ta::<f32>::new(((n_6023 * n_6023) as f64)); self.g_GM_5775.set((t0 as f64), t1.clone()); t1 };;
            y_6025 = (-r_6019);;
            'l1: while (y_6025 <= r_6019) {
                x_6024 = (-r_6019);;
                'l2: while (x_6024 <= r_6019) {
                    d_6026 = m::max(0.0, (1.0 - (m::sqrt((((x_6024 * x_6024) + (y_6025 * y_6025)) as f64)) / (r_6019 as f64))));;
                    g_6022.set(((((y_6025 + r_6019) * n_6023) + x_6024) + r_6019), ((d_6026 * d_6026) * (1.6 - (0.6 * d_6026))));;
                    x_6024 = x_6024 + 1;
                }
                y_6025 = y_6025 + 1;
            }
        }
        y_3_9062 = 0.max((cy_2_9060 - r_6019));;
        'l3: while (y_3_9062 <= (64 - 1).min((cy_2_9060 + r_6019))) {
            x_3_9064 = 0.max((cx_2_9059 - r_6019));;
            'l4: while (x_3_9064 <= (128 - 1).min((cx_2_9059 + r_6019))) {
                'c4: {
                    d_3_9066 = (g_6022.get(((((((y_3_9062 - cy_2_9060) + r_6019) * n_6023) + x_3_9064) - cx_2_9059) + r_6019)) * a_6021);;
                    if !tr(d_3_9066) {
                        break 'c4;
                    }
                    i_6027 = (((y_3_9062 * 128) + x_3_9064) * 3);;
                    { let t2 = self.g_F_5763.get(); let t3 = i_6027; let t4 = t2.geti(t3); let t5 = ((t4 as f64) + ((c_6020.get(0) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti(i_6027) as f64) / 255.0)))); t2.set(t3, t5);  };
                    { let t6 = self.g_F_5763.get(); let t7 = (i_6027 + 1); let t8 = t6.geti(t7); let t9 = ((t8 as f64) + ((c_6020.get(1) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti((i_6027 + 1)) as f64) / 255.0)))); t6.set(t7, t9);  };
                    { let t10 = self.g_F_5763.get(); let t11 = (i_6027 + 2); let t12 = t10.geti(t11); let t13 = ((t12 as f64) + ((c_6020.get(2) * d_3_9066) * (1.0 - ((self.g_F_5763.r().geti((i_6027 + 2)) as f64) / 255.0)))); t10.set(t11, t13);  };
                }
                x_3_9064 = x_3_9064 + 1;
            }
            y_3_9062 = y_3_9062 + 1;
        }
    }

    fn f_moon_874(&self, cy_6176: f64, a_6177: f64) {
        let mut x_6178: i64 = 0;
        let mut y_6179: i64 = 0;
        let mut c_6180: Arr<f64> = <Arr<f64>>::u();
        let mut d_6181: Arr<f64> = <Arr<f64>>::u();
        let mut cy_2_9102: i64 = 0;
        c_6180 = self.f_moonC_873();
        d_6181 = self.f_mx_830(&c_6180, &self.g_P_5802.r().d[4].get(), 0.13);
        cy_2_9102 = i64f(m::round(cy_6176));;
        self.f_glo_839_1(56, cy_2_9102, 26, &self.f_mx_830(&self.g_P_5802.r().d[8].get(), &self.g_P_5802.r().d[5].get(), 0.5), (0.4 * a_6177));
        y_6179 = (-6);;
        'l1: while (y_6179 <= 6) {
            x_6178 = (-6);;
            'l2: while (x_6178 <= 6) {
                if (((x_6178 * x_6178) + (y_6179 * y_6179)) <= ((5 * 5) + 1)) {
                    self.f_q_832_1((56 + x_6178), (cy_2_9102 + y_6179), &(if (((((((x_6178 + 2) * (x_6178 + 2)) as f64) * 0.6) + (((y_6179 + 1) * (y_6179 + 1)) as f64)) < 3.0) || ((((x_6178 > 0) && (x_6178 < 4)) && (y_6179 > 0)) && (y_6179 < 3))) { d_6181.clone() } else { c_6180.clone() }), a_6177);
                }
                x_6178 = x_6178 + 1;
            }
            y_6179 = y_6179 + 1;
        }
    }

    fn f_sm_828_2(&self, p_5967: f64, a_5968: f64, b_5969: f64) -> f64 {
        let mut t_5970: f64 = f64::NAN;
        t_5970 = self.f_clamp_826_0(((p_5967 - a_5968) / (b_5969 - a_5968)), 0, 1);
        return ((t_5970 * t_5970) * (3.0 - (2.0 * t_5970)));
    }

    fn f_tones_870(&self, N_6163: &Arr<Arr<f64>>, D_6164: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        return N_6163.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6165: Arr<f64> = b0_; let mut i_6166: i64 = b1_;         return self.f_mx_830(&D_6164.get(i_6166), &c_6165, self.g_wn_5811.get());
 });
    }

    fn f_cld_865(&self, M_6130: &R<S26>, X_6131: f64, Y_6132: f64, A_6133: &Arr<Arr<f64>>, B_6134: &Arr<Arr<f64>>, ub_6135: f64, a_6136: f64, y1_6137: f64) {
        let mut w_6138: f64 = f64::NAN;
        let mut y_6139: i64 = 0;
        let mut x_6140: i64 = 0;
        let mut i_6141: f64 = f64::NAN;
        let mut j_6142: i64 = 0;
        let mut t_6143: Arr<f64> = <Arr<f64>>::u();
        let mut u_6144: Arr<f64> = <Arr<f64>>::u();
        let mut v_6145: Arr<f64> = <Arr<f64>>::u();
        let mut k_6146: i64 = 0;
        let mut lo_6147: bool = false;
        let mut hi_6148: bool = false;
        let mut X_2_9084: i64 = 0;
        let mut Y_2_9085: i64 = 0;
        let mut y1_2_9086: f64 = f64::NAN;
        X_2_9084 = i64f(m::round(X_6131));;
        Y_2_9085 = i64f(m::round(Y_6132));;
        if (a_6136 <= 0.01) {
            return;
        }
        w_6138 = M_6130.w_.get();
        lo_6147 = (ub_6135 < 0.02);
        hi_6148 = (ub_6135 > 0.98);
        y1_2_9086 = m::min(M_6130.h_.get(), ({ let t0 = y1_6137; if tr(t0) { t0 } else { 30.0 } } - (Y_2_9085 as f64)));;
        y_6139 = 0.max((-Y_2_9085));;
        'l1: while ((y_6139 as f64) < y1_2_9086) {
            x_6140 = 0.max((-X_2_9084));;
            'l2: while (((x_6140 as f64) < w_6138) && ((x_6140 + X_2_9084) < 128)) {
                'c2: {
                    i_6141 = (((y_6139 as f64) * w_6138) + (x_6140 as f64));;
                    if !(M_6130.a_.r().getif(i_6141) != 0) {
                        break 'c2;
                    }
                    j_6142 = (((((y_6139 + Y_2_9085) * 128) + x_6140) + X_2_9084) * 3);;
                    if lo_6147 {
                        t_6143 = A_6133.get((M_6130.a_.r().getif(i_6141) - 1));;
                    } else {
                        if hi_6148 {
                            t_6143 = B_6134.get((M_6130.b_.r().getif(i_6141) - 1));;
                        } else {
                            u_6144 = A_6133.get((M_6130.a_.r().getif(i_6141) - 1));;
                            v_6145 = B_6134.get((M_6130.b_.r().getif(i_6141) - 1));;
                            k_6146 = 0;;
                            'l3: while (k_6146 < 3) {
                                { let t1 = self.g_F_5763.get(); let t2 = (j_6142 + k_6146); let t3 = t1.geti(t2); let t4 = ((t3 as f64) + (((u_6144.get(k_6146) + ((v_6145.get(k_6146) - u_6144.get(k_6146)) * ub_6135)) - (self.g_F_5763.r().geti((j_6142 + k_6146)) as f64)) * a_6136)); t1.set(t2, t4);  };
                                k_6146 = k_6146 + 1;
                            }
                            break 'c2;
                        }
                    }
                    if (a_6136 > 0.99) {
                        self.g_F_5763.r().set(j_6142, t_6143.get(0));;
                        self.g_F_5763.r().set((j_6142 + 1), t_6143.get(1));;
                        self.g_F_5763.r().set((j_6142 + 2), t_6143.get(2));;
                    } else {
                        { let t5 = self.g_F_5763.get(); let t6 = j_6142; let t7 = t5.geti(t6); let t8 = ((t7 as f64) + ((t_6143.get(0) - (self.g_F_5763.r().geti(j_6142) as f64)) * a_6136)); t5.set(t6, t8);  };
                        { let t9 = self.g_F_5763.get(); let t10 = (j_6142 + 1); let t11 = t9.geti(t10); let t12 = ((t11 as f64) + ((t_6143.get(1) - (self.g_F_5763.r().geti((j_6142 + 1)) as f64)) * a_6136)); t9.set(t10, t12);  };
                        { let t13 = self.g_F_5763.get(); let t14 = (j_6142 + 2); let t15 = t13.geti(t14); let t16 = ((t15 as f64) + ((t_6143.get(2) - (self.g_F_5763.r().geti((j_6142 + 2)) as f64)) * a_6136)); t13.set(t14, t16);  };
                    }
                }
                x_6140 = x_6140 + 1;
            }
            y_6139 = y_6139 + 1;
        }
    }

    fn f_lerp_827_0(&self, a_5964: f64, b_5965: f64, t_5966: f64) -> f64 {
        return (a_5964 + ((b_5965 - a_5964) * t_5966));
    }

    fn f_vn_841_0(&self, x_6036: f64, y_6037: f64, s_6038: i64) -> f64 {
        let mut a_6039: i64 = 0;
        let mut b_6040: i64 = 0;
        let mut u_6041: f64 = f64::NAN;
        let mut v_6042: f64 = f64::NAN;
        let mut k_6043: f64 = f64::NAN;
        let mut u_2_9070: f64 = f64::NAN;
        let mut v_2_9071: f64 = f64::NAN;
        a_6039 = i64f(m::floor(x_6036));
        b_6040 = i64f(m::floor(y_6037));
        u_6041 = (x_6036 - (a_6039 as f64));
        v_6042 = (y_6037 - (b_6040 as f64));
        k_6043 = ((s_6038 as f64) * 57.3);
        u_2_9070 = ((u_6041 * u_6041) * (3.0 - (2.0 * u_6041)));;
        v_2_9071 = ((v_6042 * v_6042) * (3.0 - (2.0 * v_6042)));;
        return self.f_lerp_827_0(self.f_lerp_827_0(self.f_hs_829_0((((a_6039 as f64) + ((b_6040 as f64) * 71.7)) + k_6043)), self.f_hs_829_0(((((a_6039 + 1) as f64) + ((b_6040 as f64) * 71.7)) + k_6043)), u_2_9070), self.f_lerp_827_0(self.f_hs_829_0((((a_6039 as f64) + (((b_6040 + 1) as f64) * 71.7)) + k_6043)), self.f_hs_829_0(((((a_6039 + 1) as f64) + (((b_6040 + 1) as f64) * 71.7)) + k_6043)), u_2_9070), v_2_9071);
    }

    fn f_sm_828_3(&self, p_5967: i64, a_5968: i64, b_5969: i64) -> f64 {
        let mut t_5970: f64 = f64::NAN;
        t_5970 = self.f_clamp_826_0((((p_5967 - a_5968) as f64) / ((b_5969 - a_5968) as f64)), 0, 1);
        return ((t_5970 * t_5970) * (3.0 - (2.0 * t_5970)));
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

    fn f_make_595(&self, c_3777: &R<S27>) -> R<S19> {
        let mut f_3778: R<S19> = <R<S19>>::u();
        f_3778 = R::new(S19 { m_: JC::new(<R<S28>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(151)) { 1.0 } else { (if (c_3777.size_.get() == Sym(152)) { 0.66 } else { (if (c_3777.size_.get() == Sym(149)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8030: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8030 = (K_3783 - 1);;
        'l2: while (i_2_8030 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8030) * ((i_2_8030 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8030);;
            o_3795.set(i_2_8030, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8030 = i_2_8030 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(153) } };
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
        let mut j_2_8014: i64 = 0;
        let mut f_2_8015: f64 = f64::NAN;
        let mut g_2_8016: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8015 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8016 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8014 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8015)) + (l_g_NZ_3703.get((a_3745 + j_2_8014)) * f_2_8015)) * (1.0 - g_2_8016)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8015)) + (l_g_NZ_3703.get((b_3746 + j_2_8014)) * f_2_8015)) * g_2_8016));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S19>) {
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
        let mut m_3824: R<S28> = <R<S28>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8033: i64 = 0;
        let mut y_3_8034: i64 = 0;
        let mut y_4_8035: i64 = 0;
        let mut y_5_8036: i64 = 0;
        let mut y_6_8037: i64 = 0;
        let mut x_3_8039: i64 = 0;
        let mut x_4_8040: i64 = 0;
        let mut x_5_8041: i64 = 0;
        let mut d_3_8043: f64 = f64::NAN;
        let mut c_3_8045: i64 = 0;
        let mut c_4_8046: i64 = 0;
        let mut c_5_8047: i64 = 0;
        let mut b_3_8049: f64 = f64::NAN;
        let mut a_3_8051: f64 = f64::NAN;
        let mut a_4_8052: f64 = f64::NAN;
        let mut i_3_8054: i64 = 0;
        let mut i_4_8055: i64 = 0;
        let mut i_5_8056: i64 = 0;
        let mut p_3_8058: i64 = 0;
        let mut p_4_8059: f64 = f64::NAN;
        let mut j_3_8061: i64 = 0;
        let mut j_4_8062: i64 = 0;
        let mut q_3_8064: i64 = 0;
        let mut q_4_8065: f64 = f64::NAN;
        let mut g_3_8067: i64 = 0;
        let mut g_4_8068: f64 = f64::NAN;
        let mut g_5_8069: f64 = f64::NAN;
        let mut g_6_8070: f64 = f64::NAN;
        let mut g_7_8071: f64 = f64::NAN;
        let mut g_8_8072: f64 = f64::NAN;
        let mut e_3_8074: f64 = f64::NAN;
        let mut e_4_8075: R<S29> = <R<S29>>::u();
        let mut hi_3_8078: f64 = f64::NAN;
        let mut lo_3_8080: f64 = f64::NAN;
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
                g_3_8067 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8067, (a_3813 / d_3816));;
                    H_3822.set(g_3_8067, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8067, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8074 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8074 > 1.01) {
            i_3_8054 = 0;;
            'l5: while (i_3_8054 < A_3821.len()) {
                { let t0 = i_3_8054; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8054) - 0.45) * e_3_8074)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8054; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8054) - 0.4) * e_3_8074)), 0, 1); U_3823.set(t2, t3); };
                i_3_8054 = i_3_8054 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S28 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8039 = 0;;
        'l6: while (x_3_8039 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8039; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8039; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8033 = 0;;
            'l7: while (y_2_8033 < h_3806) {
                if (A_3821.get(((((y_2_8033 + 1) * s_3807) + x_3_8039) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8039) < 0) {
                        m_3824.ty_.r().seti(x_3_8039, y_2_8033);;
                    }
                    m_3824.by_.r().seti(x_3_8039, y_2_8033);;
                }
                y_2_8033 = y_2_8033 + 1;
            }
            x_3_8039 = x_3_8039 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_8055 = 0;;
        'l8: while (i_4_8055 < 2) {
            c_3_8045 = 0;; y_3_8034 = 1;;
            'l9: while (y_3_8034 <= h_3806) {
                if (A_3821.get(((y_3_8034 * s_3807) + (if (i_4_8055 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8045 = c_3_8045 + 1;
                }
                y_3_8034 = y_3_8034 + 1;
            }
            q_3_8064 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8055; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8045 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8045 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8075 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_8064 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8064 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8064 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8064 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8075.clone());
            d_3_8043 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8055 * 40) as f64));;
            x_4_8040 = 0;;
            'l10: while (x_4_8040 < q_3_8064) {
                u_3802 = (((x_4_8040 as f64) + 0.5) / (q_3_8064 as f64));;
                j_3_8061 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8040 as f64) * 1.35)))));;
                if (i_4_8055 != 0) {
                    j_3_8061 = ((w_3805 - 1) - j_3_8061);;
                }
                g_4_8068 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8051 = self.f_cl_590_2((m::pow(g_4_8068, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8040 as f64) * 0.17) / sx_3803) + d_3_8043), 3.0) * 2.0) + self.f_nz_591(((((x_4_8040 as f64) * 0.45) / sx_3803) + d_3_8043), 9.0))))), 0.05, 1);;
                a_4_8052 = (1.0 - ((1.0 - a_3_8051) * m::min(1.0, ((x_4_8040 as f64) / 3.0))));;
                b_3_8049 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8040 as f64) * 0.09) / sx_3803) + d_3_8043), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8035 = (h_3806 - 1);;
                'l11: while (y_4_8035 >= 0) {
                    if (A_3821.get(((((y_4_8035 + 1) * s_3807) + j_3_8061) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8035 as f64);;
                        }
                        lo_3826 = (y_4_8035 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8035 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8035 = y_4_8035 - 1;
                }
                if ((x_4_8040 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8040 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8075.m_.r().set(x_4_8040, (0.85 * m::min(1.0, (((x_4_8040 + 1) as f64) / 4.0))));;
                y_5_8036 = 0;;
                'l12: while (y_5_8036 < h_3806) {
                    'c12: {
                        g_5_8069 = (b_3_8049 + ((((y_5_8036 as f64) + 0.5) - b_3_8049) / (if ((y_5_8036 as f64) < b_3_8049) { a_4_8052 } else { (0.2 + (0.8 * a_4_8052)) })));;
                        p_3_8058 = i64f(m::floor(g_5_8069));;
                        if (((p_3_8058 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8058 > (-5))) {
                            p_3_8058 = 0;;
                        }
                        c_4_8046 = ((y_5_8036 * q_3_8064) + x_4_8040);;
                        if ((p_3_8058 < 0) || (p_3_8058 >= h_3806)) {
                            e_4_8075.k_.r().seti(c_4_8046, 0);;
                            break 'c12;
                        }
                        e_4_8075.p_.r().seti(c_4_8046, ((p_3_8058 * w_3805) + j_3_8061));;
                        g_6_8070 = ((0.5 + (self.f_nz_591((((((x_4_8040 as f64) * 0.1) / sx_3803) + ((y_5_8036 as f64) * 0.05)) + d_3_8043), ((((y_5_8036 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8040 as f64) * 0.31) / sx_3803) + d_3_8043), ((((y_5_8036 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8075.k_.get(); let t15 = c_4_8046; let t16 = self.f_cl_590_1((((g_6_8070 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8058 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8075.k_.get(); let t18 = c_4_8046; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8040 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8071 = self.f_cl_590_1((((p_3_8058 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8075.v_.get(); let t22 = c_4_8046; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8071)) + (0.4 * self.f_nz_591(((((x_4_8040 as f64) * 0.13) / sx_3803) + d_3_8043), ((((y_5_8036 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8055 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8036 = y_5_8036 + 1;
                }
                x_4_8040 = x_4_8040 + 1;
            }
            i_4_8055 = i_4_8055 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8056 = 0;;
        'l13: while (i_5_8056 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8056)) {
                y_6_8037 = 0;;
                'l14: while (y_6_8037 < h_3806) {
                    'c14: {
                        x_5_8041 = 0;;
                        'l15: while ((x_5_8041 < w_3805) && (A_3821.get((((y_6_8037 + 1) * s_3807) + (if (i_5_8056 != 0) { (w_3805 - x_5_8041) } else { (x_5_8041 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8037 * w_3805) + (if (i_5_8056 != 0) { ((w_3805 - 1) - x_5_8041) } else { x_5_8041 })), 1);;
                            x_5_8041 = x_5_8041 + 1;
                        }
                        if (x_5_8041 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8062 = 0;;
                        'l16: while ((j_4_8062 < 26) && ((x_5_8041 + j_4_8062) < w_3805)) {
                            c_5_8047 = (if (i_5_8056 != 0) { (((w_3805 - 1) - x_5_8041) - j_4_8062) } else { (x_5_8041 + j_4_8062) });;
                            g_8_8072 = ((0.45 + (self.f_nz_591(((((c_5_8047 as f64) * 0.09) / sx_3803) + ((i_5_8056 * 40) as f64)), ((((y_6_8037 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8047 as f64) * 0.3) / sx_3803), ((((y_6_8037 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8037 * w_3805) + c_5_8047); let t26 = m::max(m_3824.F_.r().get(((y_6_8037 * w_3805) + c_5_8047)), (1.0 - self.f_cl_590_1((((j_4_8062 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8072, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8037 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8047 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8037 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8062 = j_4_8062 + 1;
                        }
                    }
                    y_6_8037 = y_6_8037 + 1;
                }
            }
            i_5_8056 = i_5_8056 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8059 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8065 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8059) + (((v3_3801 - 0.5) * q_4_8065) * 0.4)));;
        lo_3_8080 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8078 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8080 = { let a_ = f_3796.rest_.get(); hi_3_8078 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8080, hi_3_8078))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S19>, w_3831: f64, t_3832: f64) -> R<S19> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S28> = <R<S28>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8081: f64 = f64::NAN;
        let mut p_2_8082: i64 = 0;
        let mut p_3_8083: f64 = f64::NAN;
        let mut p_4_8084: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8085: i64 = 0;
        let mut a_3_8086: f64 = f64::NAN;
        let mut u_2_8087: f64 = f64::NAN;
        let mut u_3_8088: f64 = f64::NAN;
        let mut u_4_8089: f64 = f64::NAN;
        let mut i_3_8091: i64 = 0;
        let mut k_3_8093: f64 = f64::NAN;
        let mut k_4_8094: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8081 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8081 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8081) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8081);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8081);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8081 < 0.004)) {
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
        if ((w_2_8081 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8081 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8085 = 0;;
            'l1: while (a_2_8085 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8085 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8082 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8082 > 0) && ((p_2_8082 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8082) - m_3838.ty_.r().geti(p_2_8082)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8085 = a_2_8085 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8083 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8083) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8083) as f64)) + (((m_3838.by_.r().getif(p_3_8083) - m_3838.ty_.r().getif(p_3_8083)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8086 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8084 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8084 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8091 = 0;;
            'l2: while (i_3_8091 < p_4_8084.len()) {
                'c2: {
                    u_2_8087 = (f_3830.ub_.get() - p_4_8084.at(i_3_8091)[0]);;
                    if (u_2_8087 < 0.0) {
                        break 'c2;
                    }
                    u_3_8088 = ((if (u_2_8087 < 0.07) { (u_2_8087 / 0.07) } else { m::exp(((-(u_2_8087 - 0.07)) * 4.2)) }) * p_4_8084.at(i_3_8091)[1]);;
                    if (u_3_8088 >= a_3_8086) {
                        a_3_8086 = u_3_8088;;
                        {  let t16 = ((if (((i_3_8091 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8091) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8091 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8091 = i_3_8091 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8089 = ((f_3830.ub_.get() - p_4_8084.at(1)[0]) - 0.03);;
                k_3_8093 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8089 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8089 < k_3_8093) { 1.0 } else { m::exp(((-(u_4_8089 - k_3_8093)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8094 = (self.f_cl_590_1(((w_2_8081 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8086 < 0.02) { 1e-9 } else { (a_3_8086 * k_4_8094) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8094)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S19>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8111: f64 = f64::NAN;
        let mut u_4_8113: f64 = f64::NAN;
        let mut n_2_8115: i64 = 0;
        let mut n_3_8116: i64 = 0;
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
                n_2_8115 = 0;;
                'l3: while (n_2_8115 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8115), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8115) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8115) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8115) * hw_3877[2])));;
                    n_2_8115 = n_2_8115 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8111 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8111)) + (self.f_lum_601(&b_3886) * u_2_8111)));;
                    n_3_8116 = 0;;
                    'l4: while (n_3_8116 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8116) * (1.0 - u_2_8111)) + (b_3886.get(n_3_8116) * u_2_8111)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8116); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8116))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8116 = n_3_8116 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8113 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8113)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8113)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8113)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S19>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S28> = <R<S28>>::u();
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
        let mut q_2_8098: f64 = f64::NAN;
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
                    q_2_8098 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8098) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8098 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8098 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8098 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8098) * a_3862) + (H_3849.getf((q_2_8098 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8098 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8098 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8098) * a_3862) + (U_3850.getf((q_2_8098 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8098 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8098 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S19>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S19>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S28> = <R<S28>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S19>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S19>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S28> = <R<S28>>::u();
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
        let mut lean_2_8134: f64 = f64::NAN;
        let mut run_2_8135: i64 = 0;
        let mut x_3_8137: i64 = 0;
        let mut k_3_8139: i64 = 0;
        let mut k_4_8140: f64 = f64::NAN;
        let mut k_5_8141: i64 = 0;
        let mut k_6_8142: i64 = 0;
        let mut k_7_8143: i64 = 0;
        let mut y0_3_8145: f64 = f64::NAN;
        let mut g_3_8147: f64 = f64::NAN;
        let mut n_3_8149: f64 = f64::NAN;
        let mut y_3_8152: f64 = f64::NAN;
        let mut y_4_8153: i64 = 0;
        let mut v_3_8155: f64 = f64::NAN;
        let mut v_4_8156: f64 = f64::NAN;
        let mut xx_2_8157: f64 = f64::NAN;
        let mut d_2_8158: i64 = 0;
        let mut i_3_8160: i64 = 0;
        let mut bn_3_8162: i64 = 0;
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
        x_3_8137 = best_3939;;
        k_3_8139 = (x_3_8137 - X_3915);;
        y0_3_8145 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8139) as f64));;
        g_3_8147 = self.f_gnd_603_0(&f_3914, x_3_8137);;
        f_3914.bx_.set((x_3_8137 as f64));;
        f_3914.by_.set(y0_3_8145);;
        n_3_8149 = (g_3_8147 - y0_3_8145);;
        lean_2_8134 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8155 = 0.0;;
        run_2_8135 = 0;;
        xx_3941 = (x_3_8137 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8152 = (y0_3_8145 - 3.0);;
        'l3: while (y_3_8152 < g_3_8147) {
            if ({ let o_ = run_2_8135; run_2_8135 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8137 as f64))) > (3.0 + (n_3_8149 * 0.2))) { (if (xx_3941 > (x_3_8137 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8140 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8155 = (((d_3928 as f64) * (if (k_4_8140 < 0.3) { 0.2 } else { (if (k_4_8140 < 0.65) { 0.5 } else { (if (k_4_8140 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8134);;
                run_2_8135 = (if ((v_3_8155 * v_3_8155) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8155), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8141 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8152, (if (y_3_8152 < y0_3_8145) { (0.35 + (0.2 * ((y_3_8152 - y0_3_8145) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8141 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8141 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8141) {
                    self.f_put_606(bn_3932, y_3_8152, (if (y_3_8152 < y0_3_8145) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8141 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8152, v_3_8155]);
            y_3_8152 = y_3_8152 + 1.0;
        }
        bn_3_8162 = (if (n_3_8149 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8160 = 0;;
        'l5: while (i_3_8160 < bn_3_8162) {
            'c5: {
                k_6_8142 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8160 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8162 as f64))) * n_3_8149))));;
                if (k_6_8142 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8142)[0];;
                by_3934 = S_3937.at(k_6_8142)[1];;
                d_2_8158 = (if ((i_3_8160 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8158 = (-d_2_8158);;
                }
                len_3935 = m::min(((g_3_8147 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8149)))) as f64));;
                v_4_8156 = ((d_2_8158 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8157 = (bx_3933 + (d_2_8158 as f64));;
                y_4_8153 = 1;;
                'l6: while ((y_4_8153 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8157)), (by_3934 + (y_4_8153 as f64)), (0.72 - ((0.5 * (y_4_8153 as f64)) / len_3935)), &f_3914);
                    k_7_8143 = i64f(m::round(xx_2_8157));;
                    xx_2_8157 = (xx_2_8157 + (v_4_8156 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8157)) - k_7_8143)).abs() > 1) && ((y_4_8153 as f64) < len_3935)) {
                        self.f_put_606((k_7_8143 + d_2_8158), (by_3934 + (y_4_8153 as f64)), (0.66 - ((0.5 * (y_4_8153 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8153 = y_4_8153 + 1;
                }
            }
            i_3_8160 = i_3_8160 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S19>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6862: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_6862 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6862; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6862) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6862 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6862 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6862 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6862 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S19>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8170: f64 = f64::NAN;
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
                    q_2_8170 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8170)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8170)), (hb_3965 + ((246.0 - hb_3965) * q_2_8170)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S19>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S28> = <R<S28>>::u();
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
        let mut E_4005: R<S29> = <R<S29>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8172: f64 = f64::NAN;
        let mut R_2_8173: f64 = f64::NAN;
        let mut x_3_8176: f64 = f64::NAN;
        let mut x_4_8177: f64 = f64::NAN;
        let mut v_3_8179: f64 = f64::NAN;
        let mut v_4_8180: f64 = f64::NAN;
        let mut v_5_8181: f64 = f64::NAN;
        let mut v_6_8182: f64 = f64::NAN;
        let mut v_7_8183: f64 = f64::NAN;
        let mut v_8_8184: f64 = f64::NAN;
        let mut y_3_8186: f64 = f64::NAN;
        let mut y_4_8187: f64 = f64::NAN;
        let mut E_2_8189: R<S29> = <R<S29>>::u();
        let mut q_2_8190: f64 = f64::NAN;
        let mut p_3_8192: f64 = f64::NAN;
        let mut j_3_8195: f64 = f64::NAN;
        let mut i_3_8199: f64 = f64::NAN;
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
            R_2_8173 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8179 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8173);;
                if (v_3_8179 > 0.0) {
                    v_3_8179 = (v_3_8179 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8179) * v_3_8179)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8186 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8186 < h_3985) && ((y_3_8186 + Y_3987) < f_3974.y1_.get())) && ((y_3_8186 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8186 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8176 = xa_4000;;
            'l4: while (x_3_8176 < xb_4001) {
                'c4: {
                    e_2_8172 = 0.0;;
                    if ((x_3_8176 < 0.0) || (x_3_8176 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8176 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8176 < 0.0) { (((y_3_8186 * L_4006) - 1.0) - x_3_8176) } else { (((y_3_8186 * M_4007) + x_3_8176) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8172 = E_4005.m_.r().getf((if (x_3_8176 < 0.0) { (-1.0 - x_3_8176) } else { (x_3_8176 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8186 * w_3984) + x_3_8176);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8176 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8176));;
                            } else {
                                if (x_3_8176 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8176 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8186 + Y_3987) * bw_3976) + x_3_8176) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8180 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8172 != 0.0) {
                        v_4_8180 = (v_4_8180 + ((E_4005.v_.r().getf(q_3997) - v_4_8180) * e_2_8172));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8176 + 50.0)) * m_3982.gy_.r().getf(y_3_8186));;
                        v_4_8180 = (v_4_8180 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8180))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8181 = ((((i64f(m::floor(((v_4_8180 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8181 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8181 = 7.99;;
                        }
                        k_3996 = (v_5_8181 - ((i32f(v_5_8181) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8181) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8180) | i32i(0));;
                        v_4_8180 = (v_4_8180 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8180 } else { (if (v_4_8180 > 0.68) { ((v_4_8180 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8182 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8182 = (v_6_8182 + ((hz_4010.get(0) - v_6_8182) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8182 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8183 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8183 = (v_7_8183 + ((hz_4010.get(1) - v_7_8183) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8183 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8184 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8184 = (v_8_8184 + ((hz_4010.get(2) - v_8_8184) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8184 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8176 = x_3_8176 + 1.0;
            }
            y_3_8186 = y_3_8186 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8187 = f_3974.y0_.get();;
            'l5: while (y_4_8187 < Y_3987) {
                x_4_8177 = f_3974.x0_.get();;
                'l6: while (x_4_8177 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8192 = (x_4_8177 - (X_3986 as f64));;
                        if ((p_3_8192 < (-L_4006)) || (p_3_8192 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8192 < 0.0) || (p_3_8192 >= w_3984)) {
                            E_2_8189 = m_3982.en_.r().get((if (p_3_8192 < 0.0) { 0 } else { 1 }));;
                            q_2_8190 = (if (p_3_8192 < 0.0) { (-1.0 - p_3_8192) } else { (p_3_8192 - w_3984) });;
                            if ((E_2_8189.k_.r().getf(q_2_8190) * m_3982.a_.r().get(E_2_8189.p_.r().getif(q_2_8190))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8192) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8195 = (((y_4_8187 * bw_3976) + x_4_8177) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8195 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8199 = (((Y_3987 * bw_3976) + x_4_8177) * 3.0);;
                        buf_3975.setif(j_3_8195, buf_3975.getif(i_3_8199));;
                        buf_3975.setif((j_3_8195 + 1.0), buf_3975.getif((i_3_8199 + 1.0)));;
                        buf_3975.setif((j_3_8195 + 2.0), buf_3975.getif((i_3_8199 + 2.0)));;
                    }
                    x_4_8177 = x_4_8177 + 1.0;
                }
                y_4_8187 = y_4_8187 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_thunder_876(&self) {
        let mut sf_6191: R<S19> = <R<S19>>::u();
        let mut A_6192: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        sf_6191 = { let t0 = self.g_S_5801.r().sfr_.get(); if t0.some() { t0 } else { { let t1 = self.g_S_5801.get(); let t2 = self.f_make_595(&R::new(S27 { id_: Cell::new(Sym(148)), x0_: Cell::new(18.0), x1_: Cell::new(68.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(24.0), top_: Cell::new(1.0), base_: Cell::new(15.0), ground_: Cell::new(21.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(150)), free_: Cell::new([24.0, 60.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(149)) })); t1.sfr_.set(t2.clone()); t2 } } };
        let _ = self.f_step_599(&sf_6191, self.g_w_5803.r().get(10), self.g_t_5805.get());
        self.g_FL_5820.set(sf_6191.flash_.get());;
        if !tr(sf_6191.on_.get()) {
            return;
        }
        A_6192 = self.f_tones_870(&Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.4), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.55), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 1.0), self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.6), &Arr::<f64>::of(vec![226.0, 140.0, 190.0]), 0.22), self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[2].get(), 0.3), &Arr::<f64>::of(vec![250.0, 170.0, 206.0]), 0.3)]), &self.g_THY_5837.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6193: Arr<f64> = b0_;         return self.f_mx_830(&c_6193, &self.g_P_5802.r().d[7].get(), 0.14);
 }));
        self.f_draw_610(&self.g_S_5801.r().sfr_.get(), &self.g_F_5763.get(), 128.0, 64.0, [self.g_wd_5809.get(), self.g_wu_5810.get(), self.g_wn_5811.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5802.r().d[6].get(), self.g_P_5802.r().d[4].get()]), &A_6192.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6194: Arr<f64> = b0_; let mut i_6195: i64 = b1_;         return self.f_mx_830(&c_6194, &self.g_THD_5839.get(i_6195), self.g_wu_5810.get());
 }), &<Arr<f64>>::u());
    }

    fn f_q_832_2(&self, x_5977: i64, y_5978: i64, c_5979: [f64; 3], a_5980: f64) {
        let mut i_5981: i64 = 0;
        let mut x_2_9042: i64 = 0;
        let mut y_2_9043: i64 = 0;
        x_2_9042 = x_5977;;
        y_2_9043 = y_5978;;
        if ((((x_2_9042 < 0) || (y_2_9043 < 0)) || (x_2_9042 >= 128)) || (y_2_9043 >= 64)) {
            return;
        }
        i_5981 = (((y_2_9043 * 128) + x_2_9042) * 3);
        if (a_5980.is_nan() || (a_5980 >= 1.0)) {
            self.g_F_5763.r().set(i_5981, c_5979[0]);;
            self.g_F_5763.r().set((i_5981 + 1), c_5979[1]);;
            self.g_F_5763.r().set((i_5981 + 2), c_5979[2]);;
        } else {
            if (a_5980 > 0.0) {
                { let t0 = self.g_F_5763.get(); let t1 = i_5981; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5979[0] - (self.g_F_5763.r().geti(i_5981) as f64)) * a_5980)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_5981 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5979[1] - (self.g_F_5763.r().geti((i_5981 + 1)) as f64)) * a_5980)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_5981 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5979[2] - (self.g_F_5763.r().geti((i_5981 + 2)) as f64)) * a_5980)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_bow_879(&self) {
        let mut a_6196: i64 = 0;
        let mut x_6197: i64 = 0;
        let mut y_6198: i64 = 0;
        let mut u_6199: f64 = f64::NAN;
        a_6196 = (if ((((tr(self.g_S_5801.r().d[29].get()) && (self.g_T3_5808.get() == 0.0)) && (self.g_pg_5807.get() < 2.0)) && (self.g_S_5801.r().d[2].get() > 14.0)) && (self.g_S_5801.r().d[2].get() < 95.0)) { 1 } else { 0 });
        { let t0 = self.g_S_5801.get(); let t1 = self.f_clamp_826_1((self.g_S_5801.r().d[28].get() + (if (a_6196 != 0) { (self.g_dt_5806.get() / 6.0) } else { ((-self.g_dt_5806.get()) / 10.0) })), 0.0, 1.0); t0.d[28].set(t1); };
        if (self.g_S_5801.r().d[28].get() <= 0.0) {
            return;
        }
        y_6198 = 1;;
        'l1: while (y_6198 < 23) {
            x_6197 = 14;;
            'l2: while (x_6197 < 92) {
                u_6199 = (34.0 - m::sqrt(((((x_6197 - 52) * (x_6197 - 52)) + ((y_6198 - 36) * (y_6198 - 36))) as f64)));;
                if ((u_6199 > 0.0) && (u_6199 < 6.0)) {
                    self.f_q_832_2(x_6197, y_6198, self.g_RB_5842.get(i64f(m::floor(u_6199))), (0.5 * self.f_sm_828_0(self.g_S_5801.r().d[28].get(), 0, 1)));
                }
                x_6197 = x_6197 + 1;
            }
            y_6198 = y_6198 + 1;
        }
    }

    fn f_clouds_875(&self) {
        let mut k0_6182: f64 = f64::NAN;
        let mut X_6183: f64 = f64::NAN;
        let mut i_6184: i64 = 0;
        let mut a_6185: Arr<f64> = <Arr<f64>>::u();
        let mut D_6186: f64 = f64::NAN;
        let mut wt_6187: Arr<f64> = <Arr<f64>>::u();
        let mut warm_6188: Arr<f64> = <Arr<f64>>::u();
        let mut A_6189: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6190: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k0_2_9104: f64 = f64::NAN;
        let mut k0_3_9105: f64 = f64::NAN;
        let mut k0_4_9106: f64 = f64::NAN;
        let mut k0_5_9107: f64 = f64::NAN;
        let mut k0_6_9108: f64 = f64::NAN;
        let mut k0_7_9109: f64 = f64::NAN;
        let mut k0_8_9110: f64 = f64::NAN;
        let mut k0_9_9111: f64 = f64::NAN;
        let mut A_3_9113: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_4_9114: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_5_9115: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_6_9116: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_7_9117: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_8_9118: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_9_9119: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut A_10_9120: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_3_9122: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_4_9123: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_5_9124: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6_9125: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_7_9126: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_2_9127: f64 = f64::NAN;
        let mut X_4_9129: f64 = f64::NAN;
        let mut X_5_9130: i64 = 0;
        let mut i_3_9132: i64 = 0;
        D_6186 = (40.0 + (40.0 * m::sin((self.g_S_5801.r().d[30].get() * 0.011))));
        wt_6187 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.6 * self.g_wd_5809.get()));
        warm_6188 = self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 124.0, 84.0]), 0.38);
        k0_6182 = self.f_sm_828_2(self.g_w_5803.r().get(1), 0.02, 0.85);;
        if (k0_6182 > 0.01) {
            A_6189 = self.f_tones_870(&Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.7), self.g_P_5802.r().d[7].get(), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.6), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.5), self.f_mx_830(&self.g_P_5802.r().d[5].get(), &self.g_P_5802.r().d[2].get(), 0.4)]), &Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[9].get(), 0.55), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &wt_6187, 0.38), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &wt_6187, 0.6), self.f_mx_830(&wt_6187, &self.g_P_5802.r().d[5].get(), 0.2), wt_6187.clone()]));;
            B_6190 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.35), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &warm_6188, 0.35), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &warm_6188, 0.6), self.f_mx_830(&warm_6188, &self.g_P_5802.r().d[8].get(), 0.5), self.f_mx_830(&self.g_P_5802.r().d[8].get(), &wt_6187, 0.45)]);;
            X_6183 = (self.f_mod_831(((self.g_S_5801.r().d[30].get() * 0.4) + 84.0), 204.0) - 72.0);;
            self.f_cld_865(&self.g_CM_5800.par_.get(), (X_6183 + ((1.0 - k0_6182) * 150.0)), 0.0, &A_6189, &B_6190, self.g_wu_5810.get(), 1.0, f64::NAN);
            X_2_9127 = (self.f_mod_831(((self.g_S_5801.r().d[30].get() * 0.32) + 172.0), 204.0) - 60.0);;
            self.f_cld_865(&self.g_CM_5800.par2_.get(), (X_2_9127 - ((1.0 - k0_6182) * 190.0)), 6.0, &A_6189, &B_6190, self.g_wu_5810.get(), 1.0, f64::NAN);
        }
        k0_2_9104 = self.f_sm_828_2(self.g_w_5803.r().get(2), 0.02, 0.8);;
        if (k0_2_9104 > 0.01) {
            A_3_9113 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[7].get(), &wt_6187, 0.2), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &wt_6187, 0.4), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &wt_6187, 0.5), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &wt_6187, 0.75), self.f_mx_830(&self.g_P_5802.r().d[5].get(), &wt_6187, 0.8)]);;
            B_3_9122 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.35), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.75), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &warm_6188, 0.3), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &warm_6188, 0.6), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &warm_6188, 0.7)]);;
            i_6184 = 0;;
            'l1: while (i_6184 < 3) {
                X_4_9129 = (150.0 - self.f_mod_831((((self.g_S_5801.r().d[30].get() * (2.6 + ((i_6184 as f64) * 0.4))) + ((i_6184 * 83) as f64)) + 60.0), 250.0));;
                self.f_cld_865(&self.g_CM_5800.win_.get(), (X_4_9129 + ((1.0 - k0_2_9104) * 190.0)), vg(&([0.0, 6.0, -5.0]), i_6184), &A_3_9113, &B_3_9122, self.g_wu_5810.get(), (0.9 - (0.3 * self.g_wn_5811.get())), f64::NAN);
                i_6184 = i_6184 + 1;
            }
        }
        k0_3_9105 = self.g_w_5803.r().get(3);;
        if (k0_3_9105 > 0.02) {
            A_4_9114 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.2), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.8), self.g_P_5802.r().d[7].get(), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.8), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.8)]);;
            B_4_9123 = Arr::<Arr<f64>>::of(vec![self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.7), self.g_P_5802.r().d[7].get(), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[8].get(), 0.12), self.f_mx_830(&self.g_P_5802.r().d[5].get(), &self.g_P_5802.r().d[8].get(), 0.3)]);;
            self.f_cld_865(&self.g_CM_5800.clo_.get(), (-D_6186), 0.0, &A_4_9114, &B_4_9123, self.g_wu_5810.get(), (0.85 * k0_3_9105), f64::NAN);
            if (self.g_wu_5810.get() > 0.02) {
                i_3_9132 = 13;;
                'l2: while (i_3_9132 < 19) {
                    X_5_9130 = 34;;
                    'l3: while (X_5_9130 < 74) {
                        self.f_q_832_1(X_5_9130, i_3_9132, &self.g_P_5802.r().d[8].get(), ((((k0_3_9105 * self.g_wu_5810.get()) * 0.95) * self.f_sm_828_2(((self.f_vn_841_0(((X_5_9130 as f64) * 0.08), ((i_3_9132 as f64) * 0.6), 71) + 0.35) - (((i_3_9132 - 16).abs() as f64) * 0.12)), 0.42, 0.62)) * self.f_sm_828_3(X_5_9130, 34, 46)));
                        X_5_9130 = X_5_9130 + 1;
                    }
                    i_3_9132 = i_3_9132 + 1;
                }
            }
        }
        k0_4_9106 = self.f_sm_828_2(self.g_w_5803.r().get(5), 0.02, 0.85);;
        if (k0_4_9106 > 0.01) {
            A_5_9115 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.22), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.08), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.5), self.g_P_5802.r().d[7].get()]);;
            self.f_cld_865(&self.g_CM_5800.rai_.get(), (-D_6186), (-20.0 * (1.0 - k0_4_9106)), &A_5_9115, &A_5_9115, self.g_wu_5810.get(), 1.0, f64::NAN);
        }
        k0_5_9107 = self.g_w_5803.r().get(6);;
        if (k0_5_9107 > 0.02) {
            A_6_9116 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.16), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.7), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.6), self.g_P_5802.r().d[5].get()]);;
            self.f_cld_865(&self.g_CM_5800.pou_.get(), (-D_6186), 0.0, &A_6_9116, &A_6_9116, self.g_wu_5810.get(), (0.75 * k0_5_9107), f64::NAN);
        }
        k0_6_9108 = self.f_sm_828_2(self.g_w_5803.r().get(7), 0.02, 0.85);;
        if (k0_6_9108 > 0.01) {
            a_6185 = self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[0].get(), 0.3);;
            A_7_9117 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&a_6185, &self.g_ik_5815.get(), 0.12), a_6185.clone(), self.f_mx_830(&a_6185, &self.g_P_5802.r().d[7].get(), 0.4), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &wt_6187, 0.4), wt_6187.clone()]);;
            B_5_9124 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.3), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[6].get(), 0.4), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &warm_6188, 0.22), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &warm_6188, 0.3)]);;
            self.f_cld_865(&self.g_CM_5800.hai_.get(), (-40.0 + (6.0 * m::sin((self.g_S_5801.r().d[30].get() * 0.02)))), (-23.0 * (1.0 - k0_6_9108)), &A_7_9117, &B_5_9124, self.g_wu_5810.get(), 1.0, f64::NAN);
        }
        k0_7_9109 = self.g_w_5803.r().get(8);;
        if (k0_7_9109 > 0.02) {
            A_8_9118 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.12), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.7), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.6), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.5)]);;
            self.f_cld_865(&self.g_CM_5800.sle_.get(), (-D_6186), 0.0, &A_8_9118, &A_8_9118, self.g_wu_5810.get(), (0.75 * k0_7_9109), f64::NAN);
        }
        k0_8_9110 = self.g_w_5803.r().get(9);;
        if (k0_8_9110 > 0.02) {
            A_9_9119 = Arr::<Arr<f64>>::of(vec![self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.5), self.g_P_5802.r().d[7].get(), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.7), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.5)]);;
            B_6_9125 = Arr::<Arr<f64>>::of(vec![self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.6), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.4), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.5), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.8)]);;
            self.f_cld_865(&self.g_CM_5800.sno_.get(), (-D_6186), 0.0, &A_9_9119, &B_6_9125, self.g_wu_5810.get(), (0.85 * k0_8_9110), f64::NAN);
        }
        self.f_thunder_876();
        k0_9_9111 = self.f_sm_828_2(self.g_w_5803.r().get(11), 0.02, 0.9);;
        if (k0_9_9111 > 0.01) {
            A_10_9120 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.3), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.12), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.8), self.f_mx_830(&self.g_P_5802.r().d[7].get(), &self.g_P_5802.r().d[4].get(), 0.8)]);;
            B_7_9126 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_ik_5815.get(), 0.3), self.g_P_5802.r().d[6].get(), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.5), self.f_mx_830(&self.g_P_5802.r().d[6].get(), &self.g_P_5802.r().d[7].get(), 0.9), self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[8].get(), 0.3)]);;
            self.f_cld_865(&self.g_CM_5800.sto_.get(), (-44.0 + (8.0 * m::sin((self.g_S_5801.r().d[30].get() * 0.012)))), (-26.0 * (1.0 - k0_9_9111)), &A_10_9120, &B_7_9126, self.g_wu_5810.get(), 1.0, f64::NAN);
        }
        self.f_bow_879();
    }

    fn f_sky_872(&self) {
        let mut bg_6167: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6168: i64 = 0;
        let mut x_6169: i64 = 0;
        let mut y_6170: i64 = 0;
        let mut u_6171: Arr<f64> = <Arr<f64>>::u();
        let mut i3_6172: i64 = 0;
        let mut a_6173: f64 = f64::NAN;
        let mut s_6174: [f64; 3] = <[f64; 3]>::u();
        let mut ST_6175: Arr<R<S24>> = <Arr<R<S24>>>::u();
        let mut i_2_9095: i64 = 0;
        let mut y_2_9096: i64 = 0;
        let mut a_2_9100: f64 = f64::NAN;
        bg_6167 = self.g_S_5801.r().bg_.get();
        i_6168 = 0;
        ST_6175 = Arr::<R<S24>>::of(vec![R::new(S24 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5802.r().d[6].get()) }), R::new(S24 { _0_: Cell::new(8.0), _1_: JC::new(self.g_P_5802.r().d[7].get()) }), R::new(S24 { _0_: Cell::new(15.0), _1_: JC::new(self.g_P_5802.r().d[4].get()) }), R::new(S24 { _0_: Cell::new(22.0), _1_: JC::new(self.g_P_5802.r().d[5].get()) })]);
        y_6170 = 0;;
        'l1: while (y_6170 < 34) {
            'l2: while ((i_6168 < 2) && ((y_6170 as f64) >= ST_6175.at((i_6168 + 1))._0_.get())) {
                i_6168 = i_6168 + 1;
            }
            { let t0 = y_6170; let t1 = self.f_mx_830(&ST_6175.at(i_6168)._1_.get(), &ST_6175.at((i_6168 + 1))._1_.get(), m::min(1.0, (((y_6170 as f64) - ST_6175.at(i_6168)._0_.get()) / (ST_6175.at((i_6168 + 1))._0_.get() - ST_6175.at(i_6168)._0_.get())))); bg_6167.set(t0, t1); };
            y_6170 = y_6170 + 1;
        }
        y_2_9096 = 0;;
        'l3: while (y_2_9096 < 34) {
            u_6171 = bg_6167.get(y_2_9096);; i3_6172 = ((y_2_9096 * 128) * 3);; x_6169 = (i3_6172 + (128 * 3));;
            'l4: while (i3_6172 < x_6169) {
                self.g_F_5763.r().set(i3_6172, u_6171.get(0));;
                self.g_F_5763.r().set((i3_6172 + 1), u_6171.get(1));;
                self.g_F_5763.r().set((i3_6172 + 2), u_6171.get(2));;
                i3_6172 = (i3_6172 + 3);;
            }
            y_2_9096 = y_2_9096 + 1;
        }
        a_6173 = (self.g_wn_5811.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.8, 0.9, 0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.6, 0.0])));;
        if (a_6173 > 0.03) {
            i_2_9095 = 0;;
            'l5: while (i_2_9095 < self.g_STARS_5783.len()) {
                s_6174 = self.g_STARS_5783.get(i_2_9095);;
                if ((((s_6174[0] - 56.0) * (s_6174[0] - 56.0)) + ((s_6174[1] - 8.0) * (s_6174[1] - 8.0))) > 90.0) {
                    self.f_q_832_0(s_6174[0], s_6174[1], &self.g_P_5802.r().d[2].get(), ((a_6173 * (0.3 + (0.5 * s_6174[2]))) * (0.85 + (0.15 * m::sin(((self.g_t_5805.get() * 0.7) + ((i_2_9095 * 2) as f64)))))));
                }
                i_2_9095 = i_2_9095 + 1;
            }
        }
        { let t2 = self.g_S_5801.get(); let t3 = t2.d[10].get(); let t4 = (t3 + (self.f_clamp_826_0(((vgf(&([-14.0, 15.0, 34.0]), self.g_T3_5808.get()) - self.g_S_5801.r().d[10].get()) * 0.5), (-3), 3) * self.g_dt_5806.get())); t2.d[10].set(t4);  };
        if ((self.g_T3_5808.get() == 0.0) && (self.g_wu_5810.get() < 0.05)) {
            self.g_S_5801.r().d[10].set(-14.0);;
        }
        { let t5 = self.g_S_5801.get(); let t6 = t5.d[11].get(); let t7 = (t6 + (self.f_clamp_826_0(((vgf(&([36.0, 36.0, 8.0]), self.g_T3_5808.get()) - self.g_S_5801.r().d[11].get()) * 0.5), (-4), 4) * self.g_dt_5806.get())); t5.d[11].set(t7);  };
        if ((((self.g_sunV_5812.get() * (1.0 - self.f_sm_828_1(self.g_w_5803.r().get(10), 0, 0.5))) > 0.02) && (self.g_S_5801.r().d[10].get() < 28.0)) && (self.g_S_5801.r().d[10].get() > -12.0)) {
            a_2_9100 = m::min(1.0, ((self.g_sunV_5812.get() * (1.0 - self.f_sm_828_1(self.g_w_5803.r().get(10), 0, 0.5))) * 1.3));;
            self.f_glo_839_0(55, self.g_S_5801.r().d[10].get(), 34, &self.g_P_5802.r().d[8].get(), (0.42 * a_2_9100));
            self.f_disc_840(55, self.g_S_5801.r().d[10].get(), 5.2, &self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 252.0, 232.0]), 0.6), a_2_9100);
        }
        if (((self.g_moonV_5813.get() * (1.0 - self.f_sm_828_1(self.g_w_5803.r().get(10), 0, 0.5))) > 0.02) && (self.g_S_5801.r().d[11].get() < 30.0)) {
            self.f_moon_874(self.g_S_5801.r().d[11].get(), m::min(1.0, ((self.g_moonV_5813.get() * (1.0 - self.f_sm_828_1(self.g_w_5803.r().get(10), 0, 0.5))) * 1.5)));
        }
        self.f_clouds_875();
    }

    fn f_clamp_826_2(&self, v_5961: f64, a_5962: i64, b_5963: f64) -> f64 {
        return (if (v_5961 < (a_5962 as f64)) { (a_5962 as f64) } else { (if (v_5961 > b_5963) { b_5963 } else { v_5961 }) });
    }

    fn f_tone_869(&self, c_6159: &Arr<f64>, L_6160: f64) -> Arr<f64> {
        let mut A_6161: f64 = f64::NAN;
        let mut z9_6162: i64 = 0;
        A_6161 = self.f_clamp_826_2((self.g_dark_5814.get() - { let t0 = L_6160; if tr(t0) { t0 } else { 0.0 } }), 0, 0.8);
        z9_6162 = 0;
        return self.f_mx_830(&c_6159, &self.g_ik_5815.get(), ((i64f(m::round((A_6161 * 24.0))) as f64) / 24.0));
    }

    fn f_land_880(&self) {
        let l_g_RG_5787 = self.g_RG_5787.sl();
        let l_g_SNW_5788 = self.g_SNW_5788.sl();
        let l_g_TX_5789 = self.g_TX_5789.sl();
        let mut hz_6200: f64 = f64::NAN;
        let mut i_6201: i64 = 0;
        let mut id_6202: i64 = 0;
        let mut c_6203: f64 = f64::NAN;
        let mut i3_6204: i64 = 0;
        let mut n_6205: i64 = 0;
        let mut sn_6206: f64 = f64::NAN;
        let mut sl_6207: f64 = f64::NAN;
        let mut pl_6208: f64 = f64::NAN;
        let mut wet_6209: f64 = f64::NAN;
        let mut sh_6210: Arr<f64> = <Arr<f64>>::u();
        let mut slu_6211: Arr<f64> = <Arr<f64>>::u();
        let mut rl_6212: Arr<f64> = <Arr<f64>>::u();
        let mut rk_6213: f64 = f64::NAN;
        let mut c_2_9136: Arr<f64> = <Arr<f64>>::u();
        hz_6200 = self.f_by_866(&Arr::<f64>::of(vec![0.1, 0.03, 0.05, 0.12, 0.72, 0.3, 0.5, 0.03, 0.35, 0.12, 0.42, 0.2]));
        n_6205 = (34 * 128);
        sn_6206 = self.g_S_5801.r().d[13].get();
        sl_6207 = (self.g_S_5801.r().d[14].get() * 0.62);
        pl_6208 = (self.g_S_5801.r().d[16].get() * 0.16);
        wet_6209 = self.g_S_5801.r().d[17].get();
        sh_6210 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[7].get(), 0.24);
        slu_6211 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[1].get(), 0.34);
        rl_6212 = self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.2 * self.g_wd_5809.get()));
        rk_6213 = m::max(m::max((0.5 * self.g_sunV_5812.get()), (0.35 * self.g_moonV_5813.get())), (0.6 * self.g_FL_5820.get()));
        {  let t0 = self.f_mx_830(&self.g_P_5802.r().d[9].get(), &self.g_S_5801.r().bg_.r().get(18), hz_6200); self.g_COL_5847.set(1, t0); };
        {  let t1 = self.f_mx_830(&self.g_P_5802.r().d[0].get(), &self.g_S_5801.r().bg_.r().get(20), (hz_6200 * 0.8)); self.g_COL_5847.set(2, t1); };
        {  let t2 = self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[0].get(), &self.g_P_5802.r().d[10].get(), 0.5), &self.g_S_5801.r().bg_.r().get(21), (hz_6200 * 0.7)); self.g_COL_5847.set(11, t2); };
        {  let t3 = self.f_mx_830(&self.g_P_5802.r().d[11].get(), &self.g_P_5802.r().d[8].get(), ((0.12 * self.g_sunV_5812.get()) + (0.2 * self.g_FL_5820.get()))); self.g_COL_5847.set(3, t3); };
        self.g_COL_5847.set(4, self.g_P_5802.r().d[10].get());;
        c_6203 = (0.16 * wet_6209);;
        {  let t4 = self.f_mx_830(&self.f_mx_830(&self.f_mx_830(&self.f_tone_869(&self.g_STL_5844, f64::NAN), &self.g_P_5802.r().d[11].get(), 0.12), &self.g_P_5802.r().d[1].get(), c_6203), &rl_6212, (rk_6213 * 0.6)); self.g_COL_5847.set(6, t4); };
        {  let t5 = self.f_mx_830(&self.f_mx_830(&self.f_tone_869(&self.g_STM_5845, f64::NAN), &self.g_P_5802.r().d[10].get(), 0.14), &self.g_P_5802.r().d[1].get(), c_6203); self.g_COL_5847.set(7, t5); };
        {  let t6 = self.f_mx_830(&self.f_mx_830(&self.f_tone_869(&self.g_STD_5846, f64::NAN), &self.g_P_5802.r().d[1].get(), 0.12), &self.g_P_5802.r().d[1].get(), c_6203); self.g_COL_5847.set(8, t6); };
        {  let t7 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![72.0, 80.0, 116.0]), f64::NAN), &self.g_P_5802.r().d[1].get(), 0.3); self.g_COL_5847.set(9, t7); };
        {  let t8 = self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[11].get(), &self.g_P_5802.r().d[10].get(), 0.25), &rl_6212, (rk_6213 * 0.4)); self.g_COL_5847.set(10, t8); };
        if (sn_6206 > 0.02) {
            {  let t9 = self.f_mx_830(&self.g_COL_5847.get(1), &self.g_P_5802.r().d[2].get(), (sn_6206 * 0.75)); self.g_COL_5847.set(1, t9); };
            {  let t10 = self.f_mx_830(&self.g_COL_5847.get(2), &self.g_P_5802.r().d[2].get(), (sn_6206 * 0.25)); self.g_COL_5847.set(2, t10); };
        }
        i_6201 = 0;; i3_6204 = 0;;
        'l1: while (i_6201 < n_6205) {
            'c1: {
                id_6202 = l_g_RG_5787.geti(i_6201);;
                if !(id_6202 != 0) {
                    break 'c1;
                }
                c_2_9136 = self.g_COL_5847.get(id_6202);;
                if ((sn_6206 > 0.01) && (l_g_SNW_5788.get(i_6201) < sn_6206)) {
                    c_2_9136 = (if ((l_g_SNW_5788.get(i_6201) > (sn_6206 - 0.07)) || (((id_6202 > 2) && (id_6202 < 6)) && (l_g_TX_5789.get(i_6201) > 0.66))) { sh_6210.clone() } else { self.g_P_5802.r().d[2].get() });;
                } else {
                    if ((sl_6207 > 0.01) && (l_g_SNW_5788.get(i_6201) < sl_6207)) {
                        c_2_9136 = (if (l_g_SNW_5788.get(i_6201) > (sl_6207 - 0.12)) { sh_6210.clone() } else { slu_6211.clone() });;
                    } else {
                        if ((((pl_6208 > 0.002) && (l_g_SNW_5788.get(i_6201) < 1.0)) && (id_6202 != 2)) && (self.f_hs_829_0(((i_6201 as f64) * 1.37)) < pl_6208)) {
                            c_2_9136 = self.g_P_5802.r().d[2].get();;
                        }
                    }
                }
                self.g_F_5763.r().set(i3_6204, c_2_9136.get(0));;
                self.g_F_5763.r().set((i3_6204 + 1), c_2_9136.get(1));;
                self.g_F_5763.r().set((i3_6204 + 2), c_2_9136.get(2));;
            }
            i_6201 = i_6201 + 1; i3_6204 = (i3_6204 + 3);;
        }
    }

    fn f_fall0_882(&self) {
        let mut fw_6215: f64 = f64::NAN;
        let mut x_6216: i64 = 0;
        let mut y_6217: i64 = 0;
        let mut u_6218: f64 = f64::NAN;
        let mut c1_6219: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6220: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6221: Arr<f64> = <Arr<f64>>::u();
        let mut hw_6222: f64 = f64::NAN;
        let mut cx_6223: f64 = f64::NAN;
        let mut ice_6224: f64 = f64::NAN;
        let mut v_6225: f64 = f64::NAN;
        let mut k_6226: f64 = f64::NAN;
        let mut x_2_9140: i64 = 0;
        fw_6215 = self.g_S_5801.r().d[24].get();
        c1_6219 = self.f_mx_830(&self.g_foam_5816.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5809.get()));
        c2_6220 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_foam_5816.get(), 0.35);
        c3_6221 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_P_5802.r().d[1].get(), 0.5);
        ice_6224 = self.g_S_5801.r().d[13].get();
        k_6226 = self.g_S_5801.r().d[25].get();
        y_6217 = 13;;
        'l1: while (y_6217 < 32) {
            cx_6223 = (if (y_6217 < 21) { 16.6 } else { 17.0 });;
            hw_6222 = ((if (y_6217 < 21) { 2.4 } else { (3.4 + (((y_6217 - 21) as f64) * 0.08)) }) * (0.55 + (0.45 * fw_6215)));;
            if (y_6217 == 21) {
                hw_6222 = (hw_6222 + 0.8);;
            }
            x_6216 = i64f(m::floor((cx_6223 - hw_6222)));;
            'l2: while ((x_6216 as f64) <= (cx_6223 + hw_6222)) {
                'c2: {
                    if (m::abs((((x_6216 as f64) + 0.5) - cx_6223)) > hw_6222) {
                        break 'c2;
                    }
                    u_6218 = self.f_vn_841_0((((x_6216 as f64) * 1.3) + 3.0), ((((y_6217 as f64) - k_6226) * 0.2) + (((x_6216 % 2) * 3) as f64)), 17);;
                    v_6225 = (if (m::abs((((x_6216 as f64) + 0.5) - cx_6223)) > (hw_6222 - 1.0)) { 0.12 } else { 0.0 });;
                    self.f_q_832_1(x_6216, y_6217, &(if ((u_6218 - v_6225) > (0.52 + (0.04 * fw_6215))) { c1_6219.clone() } else { (if ((u_6218 - v_6225) > (0.26 + (0.04 * fw_6215))) { c2_6220.clone() } else { c3_6221.clone() }) }), f64::NAN);
                }
                x_6216 = x_6216 + 1;
            }
            if (ice_6224 > 0.1) {
                x_2_9140 = 11;;
                'l3: while (x_2_9140 < 23) {
                    if (((y_6217 as f64) < (13.0 + (ice_6224 * (6.0 + (10.0 * self.f_hs_829_0(((x_2_9140 as f64) * 3.3))))))) && ((x_2_9140 < 15) || (x_2_9140 > 18))) {
                        self.f_q_832_1(x_2_9140, y_6217, &(if (((x_2_9140 + y_6217) % 5) != 0) { self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.4) } else { self.g_P_5802.r().d[2].get() }), f64::NAN);
                    }
                    x_2_9140 = x_2_9140 + 1;
                }
            }
            y_6217 = y_6217 + 1;
        }
    }

    fn f_bar_833_0(&self, x_5982: f64, y_5983: i64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_9044: i64 = 0;
        let mut y_2_9045: i64 = 0;
        x_2_9044 = i64f(m::round(x_5982));;
        y_2_9045 = y_5983;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_5984) {
                self.f_q_832_1((x_2_9044 + i_5989), (y_2_9045 + j_5988), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_q_832_3(&self, x_5977: f64, y_5978: i64, c_5979: &Arr<f64>, a_5980: f64) {
        let mut i_5981: i64 = 0;
        let mut x_2_9042: i64 = 0;
        let mut y_2_9043: i64 = 0;
        x_2_9042 = i64f(m::floor(x_5977));;
        y_2_9043 = y_5978;;
        if ((((x_2_9042 < 0) || (y_2_9043 < 0)) || (x_2_9042 >= 128)) || (y_2_9043 >= 64)) {
            return;
        }
        i_5981 = (((y_2_9043 * 128) + x_2_9042) * 3);
        if (a_5980.is_nan() || (a_5980 >= 1.0)) {
            self.g_F_5763.r().set(i_5981, c_5979.get(0));;
            self.g_F_5763.r().set((i_5981 + 1), c_5979.get(1));;
            self.g_F_5763.r().set((i_5981 + 2), c_5979.get(2));;
        } else {
            if (a_5980 > 0.0) {
                { let t0 = self.g_F_5763.get(); let t1 = i_5981; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5979.get(0) - (self.g_F_5763.r().geti(i_5981) as f64)) * a_5980)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_5981 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5979.get(1) - (self.g_F_5763.r().geti((i_5981 + 1)) as f64)) * a_5980)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_5981 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5979.get(2) - (self.g_F_5763.r().geti((i_5981 + 2)) as f64)) * a_5980)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_lerp_827_1(&self, a_5964: i64, b_5965: i64, t_5966: f64) -> f64 {
        return ((a_5964 as f64) + (((b_5965 - a_5964) as f64) * t_5966));
    }

    fn f_ln_834(&self, x0_5990: f64, y0_5991: f64, x1_5992: f64, y1_5993: f64, c_5994: &Arr<f64>, a_5995: f64) {
        let mut n_5996: i64 = 0;
        let mut i_5997: i64 = 0;
        let mut x0_2_9047: i64 = 0;
        let mut y0_2_9048: i64 = 0;
        let mut x1_2_9049: i64 = 0;
        let mut y1_2_9050: i64 = 0;
        x0_2_9047 = i64f(m::round(x0_5990));;
        y0_2_9048 = i64f(m::round(y0_5991));;
        x1_2_9049 = i64f(m::round(x1_5992));;
        y1_2_9050 = i64f(m::round(y1_5993));;
        n_5996 = ((x1_2_9049 - x0_2_9047).abs()).max((y1_2_9050 - y0_2_9048).abs());
        i_5997 = 0;;
        'l1: while (i_5997 <= n_5996) {
            self.f_q_832_1(i64f(m::round(self.f_lerp_827_1(x0_2_9047, x1_2_9049, (if (n_5996 != 0) { ((i_5997 as f64) / (n_5996 as f64)) } else { 0.0 })))), i64f(m::round(self.f_lerp_827_1(y0_2_9048, y1_2_9050, (if (n_5996 != 0) { ((i_5997 as f64) / (n_5996 as f64)) } else { 0.0 })))), &c_5994, a_5995);
            i_5997 = i_5997 + 1;
        }
    }

    fn f_trunk_887(&self) {
        let mut c_6243: Arr<f64> = <Arr<f64>>::u();
        let mut d_6244: Arr<f64> = <Arr<f64>>::u();
        let mut l_6245: Arr<f64> = <Arr<f64>>::u();
        let mut y_6246: i64 = 0;
        let mut x_6247: f64 = f64::NAN;
        let mut k_6248: f64 = f64::NAN;
        c_6243 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![156.0, 124.0, 140.0]), f64::NAN), &self.g_P_5802.r().d[12].get(), 0.15);
        d_6244 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![100.0, 84.0, 120.0]), f64::NAN), &self.g_P_5802.r().d[12].get(), 0.12);
        l_6245 = self.f_mx_830(&c_6243, &self.g_P_5802.r().d[8].get(), (0.3 + (0.3 * self.g_FL_5820.get())));
        y_6246 = 5;;
        'l1: while (y_6246 < 29) {
            k_6248 = (((y_6246 - 5) as f64) / 24.0);;
            x_6247 = ((118.0 - (3.0 * m::sin((k_6248 * 2.4)))) + (2.5 * k_6248));;
            self.f_bar_833_0(x_6247, y_6246, (if (y_6246 > 23) { 5 } else { 4 }), 1, &c_6243, f64::NAN);
            self.f_bar_833_0((x_6247 + ((if (y_6246 > 23) { 3 } else { 2 }) as f64)), y_6246, 2, 1, &d_6244, f64::NAN);
            if ((y_6246 % 5) != 0) {
                self.f_q_832_3(x_6247, y_6246, &l_6245, f64::NAN);
            }
            y_6246 = y_6246 + 1;
        }
        self.f_ln_834(117.0, 9.0, 110.0, 5.0, &c_6243, f64::NAN);
        self.f_ln_834(117.0, 10.0, 110.0, 6.0, &d_6244, f64::NAN);
        self.f_ln_834(110.0, 5.0, 104.0, 9.0, &c_6243, f64::NAN);
        self.f_ln_834(121.0, 8.0, 127.0, 5.0, &d_6244, f64::NAN);
        if (self.g_S_5801.r().d[13].get() > 0.4) {
            self.f_ln_834(117.0, 8.0, 110.0, 4.0, &self.g_P_5802.r().d[2].get(), f64::NAN);
        }
    }

    fn f_gust_881(&self, x_6214: f64) -> f64 {
        return self.f_clamp_826_0(((m::sin(((x_6214 * 0.06) + self.g_S_5801.r().d[31].get())) * 0.7) + (0.3 * m::sin(((x_6214 * 0.13) + (self.g_S_5801.r().d[31].get() * 1.6))))), 0, 1);
    }

    fn f_clamp_826_3(&self, v_5961: i64, a_5962: i64, b_5963: i64) -> i64 {
        return (if (v_5961 < a_5962) { a_5962 } else { (if (v_5961 > b_5963) { b_5963 } else { v_5961 }) });
    }

    fn f_willow_888(&self, part_6249: i64) {
        let l_g_SHO_5792 = self.g_SHO_5792.sl();
        let mut i_6250: i64 = 0;
        let mut j_6251: i64 = 0;
        let mut e_6252: [f64; 5] = <[f64; 5]>::u();
        let mut n_6253: f64 = f64::NAN;
        let mut g_6254: f64 = f64::NAN;
        let mut x_6255: f64 = f64::NAN;
        let mut y_6256: f64 = f64::NAN;
        let mut c1_6257: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6258: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6259: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6260: f64 = f64::NAN;
        let mut ic_6261: f64 = f64::NAN;
        let mut c_6262: Arr<f64> = <Arr<f64>>::u();
        let mut L_6263: f64 = f64::NAN;
        let mut l0_6264: f64 = f64::NAN;
        let mut big_6265: Arr<f64> = <Arr<f64>>::u();
        let mut tip_6266: Arr<f64> = <Arr<f64>>::u();
        let mut cut_6267: f64 = f64::NAN;
        c1_6257 = self.g_P_5802.r().d[13].get();
        c2_6258 = self.g_P_5802.r().d[12].get();
        c3_6259 = self.f_mx_830(&self.g_P_5802.r().d[13].get(), &self.g_P_5802.r().d[12].get(), 0.5);
        sn_6260 = self.g_S_5801.r().d[13].get();
        ic_6261 = self.g_S_5801.r().d[14].get();
        big_6265 = self.f_mx_830(&self.g_P_5802.r().d[13].get(), &self.g_P_5802.r().d[8].get(), (0.4 * ((self.g_sunV_5812.get() + (self.g_moonV_5813.get() * 0.6)) + self.g_FL_5820.get())));
        tip_6266 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.25);
        i_6250 = 0;;
        'l1: while (i_6250 < self.g_WLW_5852.len()) {
            e_6252 = self.g_WLW_5852.get(i_6250);;
            g_6254 = self.f_gust_881(((e_6252[0] * 1.2) + 40.0));;
            L_6263 = ((self.g_S_5801.r().d[22].get() + (self.g_S_5801.r().d[23].get() * g_6254)) + ((0.05 * m::sin(((self.g_t_5805.get() * (0.9 + (e_6252[3] * 0.1))) + e_6252[3]))) * (1.0 - (self.g_w_5803.r().get(10) * 0.85))));;
            n_6253 = (e_6252[2] * ((1.0 - ((0.2 * L_6263) * L_6263)) + (0.08 * (sn_6260 + ic_6261))));;
            c_6262 = (if (e_6252[4] == 0.0) { c1_6257.clone() } else { (if (e_6252[4] == 1.0) { c2_6258.clone() } else { c3_6259.clone() }) });;
            j_6251 = 0;;
            'l2: while ((j_6251 as f64) < n_6253) {
                'c2: {
                    l0_6264 = ((j_6251 as f64) / n_6253);;
                    x_6255 = ((e_6252[0] - ((((17.0 * L_6263) * l0_6264) * m::sqrt(l0_6264)) * (e_6252[2] / 22.0))) + ((0.8 * m::sin(((((j_6251 as f64) * 0.4) + (self.g_S_5801.r().d[31].get() * 1.7)) + e_6252[3]))) * L_6263));;
                    y_6256 = (e_6252[1] + ((j_6251 as f64) * (1.0 - ((0.5 * L_6263) * l0_6264))));;
                    cut_6267 = (l_g_SHO_5792.get(self.f_clamp_826_3(i64f(m::round(x_6255)), 0, 127)) - 2.0);;
                    if (part_6249 != 0) {
                        if (y_6256 < cut_6267) {
                            break 'c2;
                        }
                    } else {
                        if (y_6256 >= cut_6267) {
                            break 'l2;
                        }
                    }
                    self.f_q_832_0(x_6255, y_6256, &(if ((sn_6260 > 0.3) && ((((j_6251 + i_6250) % 6) as f64) < ((sn_6260 * 3.0) - 0.4))) { self.g_P_5802.r().d[2].get() } else { (if ((ic_6261 > 0.4) && (((j_6251 + i_6250) % 4) == 1)) { tip_6266.clone() } else { (if ((e_6252[4] == 0.0) && ((j_6251 as f64) < (n_6253 * 0.5))) { big_6265.clone() } else { c_6262.clone() }) }) }), f64::NAN);
                    if ((((j_6251 + i_6250) % 3) == 0) && (j_6251 > 6)) {
                        self.f_q_832_0((x_6255 + ((if ((i_6250 % 2) != 0) { 1 } else { (-1) }) as f64)), y_6256, &(if (e_6252[4] == 1.0) { c3_6259.clone() } else { c_6262.clone() }), f64::NAN);
                    }
                }
                j_6251 = j_6251 + 1;
            }
            i_6250 = i_6250 + 1;
        }
    }

    fn f_veil_936(&self, y0_6718: i64, y1_6719: i64, a_6720: f64, c_6721: &Arr<f64>) {
        let mut y_6722: i64 = 0;
        let mut x_6723: i64 = 0;
        let mut i_6724: i64 = 0;
        let mut v_6725: f64 = f64::NAN;
        if (a_6720 < 0.02) {
            return;
        }
        y_6722 = y0_6718;
        'l1: while (y_6722 < y1_6719) {
            x_6723 = 0;
            i_6724 = ((y_6722 * 128) * 3);
            v_6725 = ((a_6720 * m::min(1.0, ((((y_6722 - y0_6718) + 1) as f64) / 5.0))) * m::min(1.0, (((y1_6719 - y_6722) as f64) / 5.0)));
            'l2: while (x_6723 < 128) {
                { let t0 = self.g_F_5763.get(); let t1 = i_6724; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6721.get(0) - (self.g_F_5763.r().geti(i_6724) as f64)) * v_6725)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_6724 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6721.get(1) - (self.g_F_5763.r().geti((i_6724 + 1)) as f64)) * v_6725)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_6724 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6721.get(2) - (self.g_F_5763.r().geti((i_6724 + 2)) as f64)) * v_6725)); t8.set(t9, t11);  };
                x_6723 = x_6723 + 1; i_6724 = (i_6724 + 3);;
            }
            y_6722 = y_6722 + 1;
        }
    }

    fn f_lerp_827_2(&self, a_5964: f64, b_5965: f64, t_5966: i64) -> f64 {
        return (a_5964 + ((b_5965 - a_5964) * (t_5966 as f64)));
    }

    fn f_vn_841_1(&self, x_6036: f64, y_6037: i64, s_6038: i64) -> f64 {
        let mut a_6039: i64 = 0;
        let mut b_6040: i64 = 0;
        let mut u_6041: f64 = f64::NAN;
        let mut v_6042: i64 = 0;
        let mut k_6043: f64 = f64::NAN;
        let mut u_2_9070: f64 = f64::NAN;
        let mut v_2_9071: i64 = 0;
        a_6039 = i64f(m::floor(x_6036));
        b_6040 = y_6037;
        u_6041 = (x_6036 - (a_6039 as f64));
        v_6042 = (y_6037 - b_6040);
        k_6043 = ((s_6038 as f64) * 57.3);
        u_2_9070 = ((u_6041 * u_6041) * (3.0 - (2.0 * u_6041)));;
        v_2_9071 = ((v_6042 * v_6042) * (3 - (2 * v_6042)));;
        return self.f_lerp_827_2(self.f_lerp_827_0(self.f_hs_829_0((((a_6039 as f64) + ((b_6040 as f64) * 71.7)) + k_6043)), self.f_hs_829_0(((((a_6039 + 1) as f64) + ((b_6040 as f64) * 71.7)) + k_6043)), u_2_9070), self.f_lerp_827_0(self.f_hs_829_0((((a_6039 as f64) + (((b_6040 + 1) as f64) * 71.7)) + k_6043)), self.f_hs_829_0(((((a_6039 + 1) as f64) + (((b_6040 + 1) as f64) * 71.7)) + k_6043)), u_2_9070), v_2_9071);
    }

    fn f_q_832_4(&self, x_5977: i64, y_5978: f64, c_5979: &Arr<f64>, a_5980: f64) {
        let mut i_5981: i64 = 0;
        let mut x_2_9042: i64 = 0;
        let mut y_2_9043: i64 = 0;
        x_2_9042 = x_5977;;
        y_2_9043 = i64f(m::floor(y_5978));;
        if ((((x_2_9042 < 0) || (y_2_9043 < 0)) || (x_2_9042 >= 128)) || (y_2_9043 >= 64)) {
            return;
        }
        i_5981 = (((y_2_9043 * 128) + x_2_9042) * 3);
        if (a_5980.is_nan() || (a_5980 >= 1.0)) {
            self.g_F_5763.r().set(i_5981, c_5979.get(0));;
            self.g_F_5763.r().set((i_5981 + 1), c_5979.get(1));;
            self.g_F_5763.r().set((i_5981 + 2), c_5979.get(2));;
        } else {
            if (a_5980 > 0.0) {
                { let t0 = self.g_F_5763.get(); let t1 = i_5981; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_5979.get(0) - (self.g_F_5763.r().geti(i_5981) as f64)) * a_5980)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i_5981 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_5979.get(1) - (self.g_F_5763.r().geti((i_5981 + 1)) as f64)) * a_5980)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i_5981 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_5979.get(2) - (self.g_F_5763.r().geti((i_5981 + 2)) as f64)) * a_5980)); t8.set(t9, t11);  };
            }
        }
    }

    fn f_mist_932(&self, k0_6620: i64, k1_6621: i64) {
        let mut a_6622: f64 = f64::NAN;
        let mut c_6623: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6624: Arr<f64> = <Arr<f64>>::u();
        let mut i_6625: i64 = 0;
        let mut b_6626: [f64; 6] = <[f64; 6]>::u();
        let mut X_6627: f64 = f64::NAN;
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut h_6630: f64 = f64::NAN;
        let mut e_6631: f64 = f64::NAN;
        let mut u_6632: f64 = f64::NAN;
        a_6622 = self.g_w_5803.r().get(4);
        c_6623 = self.f_mx_830(&self.g_P_5802.r().d[5].get(), &self.g_P_5802.r().d[4].get(), 0.15);
        hi_6624 = self.f_mx_830(&c_6623, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), ((0.24 * self.g_wd_5809.get()) + 0.08));
        if (a_6622 < 0.02) {
            return;
        }
        i_6625 = k0_6620;;
        'l1: while (i_6625 < k1_6621) {
            b_6626 = self.g_MB_5923.get(i_6625);;
            X_6627 = (self.f_mod_831(((b_6626[0] + (self.g_t_5805.get() * b_6626[4])) + 130.0), 262.0) - 130.0);;
            x_6628 = 0.max(i64f(m::floor(X_6627)));;
            'l2: while ((x_6628 as f64) < m::min(128.0, (X_6627 + b_6626[2]))) {
                u_6632 = (((x_6628 as f64) - X_6627) / b_6626[2]);;
                e_6631 = m::min(1.0, (m::min(u_6632, (1.0 - u_6632)) * 5.0));;
                h_6630 = (((b_6626[3] * e_6631) + (1.6 * m::sin(((((x_6628 as f64) * 0.11) + ((i_6625 * 2) as f64)) + (self.g_t_5805.get() * 0.12))))) + (1.6 * (self.f_vn_841_1(((x_6628 as f64) * 0.3), i_6625, 50) - 0.5)));;
                y_6629 = 0;;
                'l3: while ((y_6629 as f64) < h_6630) {
                    self.f_q_832_4(x_6628, ((b_6626[1] + (y_6629 as f64)) - (h_6630 * 0.5)), &(if (y_6629 < 2) { hi_6624.clone() } else { c_6623.clone() }), (((b_6626[5] * a_6622) * e_6631) * (if ((y_6629 as f64) > (h_6630 - 3.0)) { 0.55 } else { 1.0 })));
                    y_6629 = y_6629 + 1;
                }
                x_6628 = x_6628 + 1;
            }
            i_6625 = i_6625 + 1;
        }
    }

    fn f_paper_889(&self, lk_6268: f64) -> Arr<f64> {
        return self.f_mx_830(&self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![250.0, 240.0, 214.0]), 0.05), &self.g_P_5802.r().d[5].get(), 0.12), &Arr::<f64>::of(vec![255.0, 214.0, 124.0]), lk_6268);
    }

    fn f_bar_833_1(&self, x_5982: i64, y_5983: i64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_9044: i64 = 0;
        let mut y_2_9045: i64 = 0;
        x_2_9044 = x_5982;;
        y_2_9045 = y_5983;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_5984) {
                self.f_q_832_1((x_2_9044 + i_5989), (y_2_9045 + j_5988), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_bar_833_2(&self, x_5982: i64, y_5983: i64, w_5984: i64, h_5985: f64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_9044: i64 = 0;
        let mut y_2_9045: i64 = 0;
        x_2_9044 = x_5982;;
        y_2_9045 = y_5983;;
        j_5988 = 0;
        'l1: while ((j_5988 as f64) < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_5984) {
                self.f_q_832_1((x_2_9044 + i_5989), (y_2_9045 + j_5988), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_lamp_891(&self) {
        let mut x_6289: i64 = 0;
        let mut l_6290: f64 = f64::NAN;
        let mut c_6291: Arr<f64> = <Arr<f64>>::u();
        let mut k_6292: Arr<f64> = <Arr<f64>>::u();
        x_6289 = (67 + i64f(m::round(((1.6 * self.g_WIND_5819.get()) * m::sin((self.g_t_5805.get() * 2.1))))));
        l_6290 = self.g_S_5801.r().d[26].get();
        c_6291 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![240.0, 232.0, 216.0]), 0.1), &Arr::<f64>::of(vec![255.0, 214.0, 120.0]), l_6290);
        k_6292 = self.f_tone_869(&Arr::<f64>::of(vec![92.0, 64.0, 92.0]), f64::NAN);
        self.f_bar_833_1(67, 9, 1, 2, &k_6292, f64::NAN);
        self.f_bar_833_1((x_6289 - 1), 11, 3, 1, &k_6292, f64::NAN);
        self.f_bar_833_1((x_6289 - 1), 12, 3, 4, &c_6291, f64::NAN);
        self.f_bar_833_1((x_6289 + 1), 12, 1, 4, &self.f_mx_830(&c_6291, &Arr::<f64>::of(vec![255.0, 150.0, 70.0]), 0.3), f64::NAN);
        self.f_bar_833_1((x_6289 - 1), 16, 3, 1, &k_6292, f64::NAN);
        if (l_6290 > 0.02) {
            let _ = self.g_GL_5817.push(R::new(S30 { _0_: Cell::new((x_6289 as f64)), _1_: Cell::new(14.0), _2_: Cell::new(15.0), _3_: Cell::new([255.0, 170.0, 80.0]), _4_: Cell::new(((0.36 * l_6290) * (1.0 - (0.5 * self.g_wd_5809.get())))) }));
            let _ = self.g_GL_5817.push(R::new(S30 { _0_: Cell::new(86.0), _1_: Cell::new(14.0), _2_: Cell::new(22.0), _3_: Cell::new([255.0, 160.0, 80.0]), _4_: Cell::new(((0.26 * l_6290) * (1.0 - (0.6 * self.g_wd_5809.get())))) }));
            let _ = self.g_GL_5817.push(R::new(S30 { _0_: Cell::new(82.0), _1_: Cell::new(32.0), _2_: Cell::new(16.0), _3_: Cell::new([255.0, 160.0, 80.0]), _4_: Cell::new(((0.2 * l_6290) * (1.0 - (0.7 * self.g_wd_5809.get())))) }));
        }
    }

    fn f_pavilion_890(&self) {
        let mut y_6269: i64 = 0;
        let mut x_6270: f64 = f64::NAN;
        let mut e_6271: [f64; 2] = <[f64; 2]>::u();
        let mut c_6272: Arr<f64> = <Arr<f64>>::u();
        let mut i_6273: i64 = 0;
        let mut t1_6274: Arr<f64> = <Arr<f64>>::u();
        let mut t2_6275: Arr<f64> = <Arr<f64>>::u();
        let mut t3_6276: Arr<f64> = <Arr<f64>>::u();
        let mut hl_6277: Arr<f64> = <Arr<f64>>::u();
        let mut wdc_6278: Arr<f64> = <Arr<f64>>::u();
        let mut wd2_6279: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6280: f64 = f64::NAN;
        let mut th_6281: f64 = f64::NAN;
        let mut sl_6282: f64 = f64::NAN;
        let mut lk_6283: f64 = f64::NAN;
        let mut pa_6284: Arr<f64> = <Arr<f64>>::u();
        let mut pb_6285: Arr<f64> = <Arr<f64>>::u();
        let mut wal_6286: Arr<f64> = <Arr<f64>>::u();
        let mut b_6287: i64 = 0;
        let mut bare_6288: bool = false;
        let mut i_2_9158: i64 = 0;
        let mut i_3_9159: i64 = 0;
        let mut x_3_9163: i64 = 0;
        let mut x_4_9164: i64 = 0;
        t1_6274 = self.f_tone_869(&Arr::<f64>::of(vec![136.0, 104.0, 172.0]), 0.04);
        t2_6275 = self.f_tone_869(&Arr::<f64>::of(vec![104.0, 80.0, 148.0]), 0.04);
        t3_6276 = self.f_tone_869(&Arr::<f64>::of(vec![76.0, 60.0, 116.0]), f64::NAN);
        hl_6277 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![176.0, 148.0, 204.0]), 0.05), &self.g_P_5802.r().d[8].get(), (0.35 * ((((self.g_wd_5809.get() * 0.5) + self.g_sunV_5812.get()) + (self.g_moonV_5813.get() * 0.6)) + self.g_FL_5820.get())));
        wdc_6278 = self.f_tone_869(&Arr::<f64>::of(vec![184.0, 116.0, 112.0]), 0.1);
        wd2_6279 = self.f_tone_869(&Arr::<f64>::of(vec![120.0, 76.0, 100.0]), 0.06);
        sn_6280 = self.g_S_5801.r().d[13].get();
        sl_6282 = self.g_S_5801.r().d[14].get();
        lk_6283 = (self.g_S_5801.r().d[26].get() * (0.97 + (0.03 * m::sin((self.g_t_5805.get() * 1.3)))));
        pa_6284 = self.f_paper_889(lk_6283);
        pb_6285 = self.f_mx_830(&pa_6284, &Arr::<f64>::of(vec![255.0, 164.0, 84.0]), (0.12 + (0.2 * lk_6283)));
        wal_6286 = self.f_mx_830(&wd2_6279, &Arr::<f64>::of(vec![255.0, 180.0, 96.0]), (0.12 * lk_6283));
        self.f_bar_833_1(70, 9, 32, 9, &wal_6286, f64::NAN);
        i_6273 = 0;;
        'l1: while (i_6273 < 3) {
            b_6287 = (72 + (i_6273 * 10));;
            self.f_bar_833_1(b_6287, 10, 8, 7, &pa_6284, f64::NAN);
            self.f_bar_833_1(b_6287, 15, 8, 2, &pb_6285, f64::NAN);
            self.f_bar_833_1(b_6287, 12, 8, 1, &self.f_mx_830(&wdc_6278, &pa_6284, 0.35), f64::NAN);
            self.f_bar_833_1((b_6287 + 2), 10, 1, 7, &self.f_mx_830(&wdc_6278, &pa_6284, 0.35), f64::NAN);
            self.f_bar_833_1((b_6287 + 5), 10, 1, 7, &self.f_mx_830(&wdc_6278, &pa_6284, 0.35), f64::NAN);
            i_6273 = i_6273 + 1;
        }
        i_2_9158 = 0;;
        'l2: while (i_2_9158 < 4) {
            self.f_bar_833_1((70 + (i_2_9158 * 10)), 9, 2, 9, &wdc_6278, f64::NAN);
            self.f_q_832_1((71 + (i_2_9158 * 10)), 17, &wd2_6279, f64::NAN);
            i_2_9158 = i_2_9158 + 1;
        }
        self.f_bar_833_1(70, 9, 32, 1, &wd2_6279, f64::NAN);
        self.f_bar_833_1(66, 18, 40, 2, &self.f_tone_869(&Arr::<f64>::of(vec![228.0, 184.0, 152.0]), 0.12), f64::NAN);
        self.f_bar_833_1(66, 18, 40, 1, &self.f_tone_869(&Arr::<f64>::of(vec![248.0, 212.0, 176.0]), 0.12), f64::NAN);
        self.f_bar_833_1(66, 20, 40, 1, &wd2_6279, f64::NAN);
        if (sn_6280 > 0.5) {
            self.f_bar_833_1(66, 17, 4, 1, &self.g_P_5802.r().d[2].get(), f64::NAN);
            self.f_bar_833_1(102, 17, 4, 1, &self.g_P_5802.r().d[2].get(), f64::NAN);
        }
        self.f_bar_833_1(67, 21, 38, 4, &self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![60.0, 52.0, 96.0]), f64::NAN), &self.g_P_5802.r().d[1].get(), 0.35), f64::NAN);
        i_3_9159 = 0;;
        'l3: while (i_3_9159 < 4) {
            self.f_bar_833_0((68.0 + ((i_3_9159 as f64) * 11.6)), 21, 2, 4, &wd2_6279, f64::NAN);
            i_3_9159 = i_3_9159 + 1;
        }
        y_6269 = 0;;
        'l4: while (y_6269 < 7) {
            e_6271 = self.g_ROOF_5856.get(y_6269);;
            x_6270 = e_6271[0];;
            'l5: while (x_6270 <= e_6271[1]) {
                c_6272 = (if (y_6269 == 6) { t3_6276.clone() } else { (if ((((x_6270 + ((y_6269 * (if (x_6270 < 86.0) { 1 } else { (-1) })) as f64)) + 40.0) % 4.0) == 0.0) { t2_6275.clone() } else { t1_6274.clone() }) });;
                if (((y_6269 == 0) || ((x_6270 > (e_6271[1] - 2.0)) && (y_6269 < 6))) || ((y_6269 == 5) && ((x_6270 % 4.0) == 1.0))) {
                    c_6272 = hl_6277.clone();;
                }
                th_6281 = ((0.12 + (0.11 * (y_6269 as f64))) + (0.35 * self.f_vn_841_1((x_6270 * 0.35), y_6269, 33)));;
                bare_6288 = (((((self.g_S_5801.r().d[39].get() < 40.0) && (if (self.g_S_5801.r().d[40].get() > 0.0) { (x_6270 > ((84.0 + (5.0 * self.f_hs_829_0(((y_6269 as f64) * 3.7)))) + ((y_6269 as f64) * 0.6))) } else { (x_6270 < ((87.0 - (5.0 * self.f_hs_829_0(((y_6269 as f64) * 2.9)))) - ((y_6269 as f64) * 0.6))) })) && (y_6269 > 1)) && (self.f_hs_829_0(((x_6270 * 3.1) + ((y_6269 * 7) as f64))) > ((self.g_S_5801.r().d[39].get() - 14.0) / 26.0))) && (((y_6269 as f64) * 0.16) > (0.9 - (self.g_S_5801.r().d[39].get() * 1.6))));;
                if (((sn_6280 > th_6281) || ((sl_6282 * 0.62) > (th_6281 + (0.08 * ((y_6269 % 2) as f64))))) && !bare_6288) {
                    c_6272 = (if (((y_6269 > 4) && (sn_6280 < 0.9)) && (sl_6282 < 0.5)) { c_6272.clone() } else { self.g_P_5802.r().d[2].get() });;
                } else {
                    if ((self.g_S_5801.r().d[16].get() > 0.05) && (self.f_hs_829_0(((x_6270 * 3.7) + ((y_6269 * 11) as f64))) < (self.g_S_5801.r().d[16].get() * 0.2))) {
                        c_6272 = self.g_P_5802.r().d[2].get();;
                    }
                }
                self.f_q_832_3(x_6270, (2 + y_6269), &c_6272, f64::NAN);
                x_6270 = x_6270 + 1.0;
            }
            y_6269 = y_6269 + 1;
        }
        self.f_q_832_1(63, (2 + 5), &t3_6276, f64::NAN);
        self.f_q_832_1(109, (2 + 5), &t3_6276, f64::NAN);
        self.f_bar_833_1(80, (2 - 1), 2, 1, &t2_6275, f64::NAN);
        self.f_bar_833_1(91, (2 - 1), 2, 1, &t2_6275, f64::NAN);
        if (sn_6280 > 0.5) {
            self.f_bar_833_1(80, (2 - 1), 13, 1, &self.g_P_5802.r().d[2].get(), f64::NAN);
        }
        if (sn_6280 > 0.6) {
            x_3_9163 = 65;;
            'l6: while (x_3_9163 < 108) {
                if !((self.g_S_5801.r().d[39].get() < 14.0) && (if (self.g_S_5801.r().d[40].get() > 0.0) { (x_3_9163 > 86) } else { (x_3_9163 < 86) })) {
                    self.f_q_832_1(x_3_9163, (2 + 6), &self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[7].get(), 0.3), f64::NAN);
                }
                x_3_9163 = x_3_9163 + 1;
            }
        }
        if ((sl_6282 > 0.3) || (sn_6280 > 0.7)) {
            x_4_9164 = 65;;
            'l7: while (x_4_9164 < 108) {
                self.f_bar_833_2(x_4_9164, (2 + 7), 1, (m::max(sl_6282, (sn_6280 * 0.6)) * (1.0 + (3.0 * self.f_hs_829_0(((x_4_9164 as f64) * 1.9))))), &self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.35), f64::NAN);
                x_4_9164 = (x_4_9164 + 4);;
            }
        }
        self.f_lamp_891();
    }

    fn f_spouts_892(&self) {
        let mut a_6293: f64 = f64::NAN;
        let mut i_6294: i64 = 0;
        let mut x_6295: f64 = f64::NAN;
        let mut y_6296: i64 = 0;
        let mut l_6297: f64 = f64::NAN;
        a_6293 = m::max(m::max(self.g_r_5804.r().get(6), (0.45 * self.g_r_5804.r().get(5))), (0.7 * self.g_r_5804.r().get(11)));
        if (a_6293 < 0.02) {
            return;
        }
        i_6294 = 0;;
        'l1: while (i_6294 < 7) {
            x_6295 = vg(&self.g_SPX_5861, i_6294);;
            y_6296 = 9;;
            'l2: while (y_6296 < 22) {
                l_6297 = self.f_mod_831((((y_6296 as f64) - (self.g_t_5805.get() * 40.0)) + ((i_6294 * 5) as f64)), 9.0);;
                if (l_6297 < (5.5 * a_6293)) {
                    self.f_q_832_3((x_6295 - ((if (self.g_r_5804.r().get(11) > 0.3) { i64f(m::floor((((y_6296 - 9) as f64) * 0.3))) } else { 0 }) as f64)), y_6296, &self.g_foam_5816.get(), (if ((i_6294 < 2) || (i_6294 > 4)) { 0.85 } else { 0.6 }));
                }
                y_6296 = y_6296 + 1;
            }
            i_6294 = i_6294 + 1;
        }
    }

    fn f_bar_833_3(&self, x_5982: f64, y_5983: f64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_9044: i64 = 0;
        let mut y_2_9045: i64 = 0;
        x_2_9044 = i64f(m::round(x_5982));;
        y_2_9045 = i64f(m::round(y_5983));;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_5984) {
                self.f_q_832_1((x_2_9044 + i_5989), (y_2_9045 + j_5988), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_slide_893(&self) {
        let mut a_6298: f64 = f64::NAN;
        let mut i_6299: i64 = 0;
        let mut u_6300: f64 = f64::NAN;
        let mut x_6301: f64 = f64::NAN;
        let mut y_6302: f64 = f64::NAN;
        { let t0 = self.g_S_5801.get(); let t1 = t0.d[38].get(); let t2 = (t1 - self.g_dt_5806.get()); t0.d[38].set(t2);  };
        { let t3 = self.g_S_5801.get(); let t4 = t3.d[39].get(); let t5 = (t4 + self.g_dt_5806.get()); t3.d[39].set(t5);  };
        if (self.g_S_5801.r().d[38].get() <= 0.0) {
            self.g_S_5801.r().d[38].set(21.0);;
            self.g_S_5801.r().d[40].set((-(self.g_S_5801.r().d[40].get())));;
            if (self.g_S_5801.r().d[13].get() > 0.85) {
                self.g_S_5801.r().d[39].set(1e-9);;
            }
        }
        a_6298 = (self.g_S_5801.r().d[39].get() - 0.35);
        if ((a_6298 < 0.0) || (a_6298 > 1.9)) {
            return;
        }
        i_6299 = 0;;
        'l1: while (i_6299 < 34) {
            'c1: {
                u_6300 = (a_6298 - (self.f_hs_829_0(((i_6299 as f64) * 2.7)) * 0.6));;
                if (u_6300 < 0.0) {
                    break 'c1;
                }
                x_6301 = (((if (self.g_S_5801.r().d[40].get() > 0.0) { 87 } else { 64 }) as f64) + (self.f_hs_829_0(((i_6299 as f64) * 1.9)) * 21.0));;
                y_6302 = (9.0 + ((22.0 * u_6300) * u_6300));;
                if (y_6302 < 24.0) {
                    self.f_bar_833_3(x_6301, y_6302, (2 + (i_6299 % 2)), (1 + (i_6299 % 2)), &(if ((i_6299 % 4) != 0) { self.g_P_5802.r().d[2].get() } else { self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[7].get(), 0.3) }), f64::NAN);
                }
            }
            i_6299 = i_6299 + 1;
        }
    }

    fn f_simulate_899(&self) {
        let mut n_6334: i64 = 0;
        { let t0 = self.g_S_5801.get(); let t1 = t0.d[5].get(); let t2 = (t1 + self.g_dt_5806.get()); t0.d[5].set(t2);  };
        n_6334 = 0;
        'l1: while ((self.g_S_5801.r().d[5].get() > 0.0499) && (n_6334 < 3)) {
            { let t3 = self.g_S_5801.get(); let t4 = t3.d[5].get(); let t5 = (t4 - 0.05); t3.d[5].set(t5);  };
            self.f_ripple_898();
            n_6334 = n_6334 + 1;
        }
        if (self.g_S_5801.r().d[5].get() > 0.1) {
            self.g_S_5801.r().d[5].set(0.0);;
        }
    }

    fn f_koiAll_923(&self) {
        let mut i_6563: i64 = 0;
        { let t0 = self.g_S_5801.get(); let t1 = t0.d[46].get(); let t2 = (t1 - self.g_dt_5806.get()); t0.d[46].set(t2);  };
        self.f_ringTick_919();
        i_6563 = 0;;
        'l1: while (i_6563 < 5) {
            self.f_swim_920(&self.g_S_5801.r().K_.r().get(i_6563), i_6563);
            i_6563 = i_6563 + 1;
        }
    }

    fn f_breakers_928(&self) {
        let mut z_6596: [f64; 4] = <[f64; 4]>::u();
        { let t0 = self.g_S_5801.get(); let t1 = t0.d[41].get(); let t2 = (t1 - self.g_dt_5806.get()); t0.d[41].set(t2);  };
        if (self.g_S_5801.r().d[41].get() < 0.0) {
            { let t3 = self.g_S_5801.get(); let t4 = t3.d[42].get(); let n_ = t4 + 1.0; t3.d[42].set(n_);  };
            { let t5 = self.g_S_5801.get(); let t6 = (1.7 + (1.6 * self.f_hs_829_0((self.g_S_5801.r().d[42].get() * 2.7)))); t5.d[41].set(t6); };
            if (self.g_w_5803.r().get(11) > 0.6) {
                z_6596 = self.g_STN_5799.getf((2.0 + (self.g_S_5801.r().d[42].get() % 4.0)));
                self.f_splash_926((z_6596[0] + (z_6596[2] * 0.7)), (z_6596[1] + 1.0), (0.55 + (0.12 * (self.g_S_5801.r().d[42].get() % 4.0))));
            }
        }
    }

    fn f_bottom_900(&self) {
        let l_g_SHO_5792 = self.g_SHO_5792.sl();
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let l_g_PEB_5793 = self.g_PEB_5793.sl();
        let mut y9_6335: i64 = 0;
        let mut x9_6336: i64 = 0;
        let mut a9_6337: f64 = f64::NAN;
        let mut k9_6338: i64 = 0;
        let mut p9_6339: f64 = f64::NAN;
        let mut q9_6340: f64 = f64::NAN;
        let mut r9_6341: f64 = f64::NAN;
        let mut s9_6342: f64 = f64::NAN;
        let mut n9_6343: i64 = 0;
        let mut x_6344: i64 = 0;
        let mut y_6345: i64 = 0;
        let mut i_6346: i64 = 0;
        let mut i3_6347: i64 = 0;
        let mut d_6348: f64 = f64::NAN;
        let mut c_6349: Arr<f64> = <Arr<f64>>::u();
        let mut k_6350: f64 = f64::NAN;
        let mut cs_6351: f64 = f64::NAN;
        let mut st_6352: Arr<f64> = <Arr<f64>>::u();
        let mut m_6353: f64 = f64::NAN;
        let mut z_6354: f64 = f64::NAN;
        let mut v_6355: f64 = f64::NAN;
        let mut sx_6356: f64 = f64::NAN;
        let mut lt_6357: Arr<f64> = <Arr<f64>>::u();
        let mut row_6358: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut T_6359: f64 = f64::NAN;
        let mut da_6360: f64 = f64::NAN;
        let mut x_2_9199: i64 = 0;
        let mut c_2_9201: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9214: f64 = f64::NAN;
        if !self.g_SB9_5876.get().some() {
            self.g_SB9_5876.set(Ta::<f64>::new((((64 * 128) * 4) as f64)));;
            y9_6335 = 21;
            'l1: while (y9_6335 < 64) {
                x9_6336 = 0;
                'l2: while (x9_6336 < 128) {
                    a9_6337 = ((x9_6336 as f64) * (0.23 - ((((y9_6335 - 22) as f64) / 41.0) * 0.1)));
                    k9_6338 = (((y9_6335 * 128) + x9_6336) * 4);
                    self.g_SB9_5876.r().set(k9_6338, m::sin(a9_6337));;
                    self.g_SB9_5876.r().set((k9_6338 + 1), m::cos(a9_6337));;
                    self.g_SB9_5876.r().set((k9_6338 + 2), m::sin((a9_6337 * 0.63)));;
                    self.g_SB9_5876.r().set((k9_6338 + 3), m::cos((a9_6337 * 0.63)));;
                    x9_6336 = x9_6336 + 1;
                }
                y9_6335 = y9_6335 + 1;
            }
        }
        k_6350 = self.f_by_866(&self.g_CLR_5875);
        cs_6351 = (self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.8, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.25, 0.0])) * (self.g_wd_5809.get() + (0.35 * self.g_wu_5810.get())));
        st_6352 = self.f_mx_830(&self.f_tone_869(&Arr::<f64>::of(vec![214.0, 178.0, 150.0]), 0.1), &self.g_P_5802.r().d[3].get(), (0.45 * self.g_wu_5810.get()));
        lt_6357 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &Arr::<f64>::of(vec![255.0, 255.0, 236.0]), 0.4);
        T_6359 = (self.g_t_5805.get() * 0.5);
        da_6360 = (1.0 - (0.55 * self.g_wu_5810.get()));
        x_6344 = 0;;
        'l3: while (x_6344 < 128) {
            l_g_LV_5864.set(x_6344, (l_g_SHO_5792.get(x_6344) - self.g_S_5801.r().d[12].get()));;
            x_6344 = x_6344 + 1;
        }
        y_6345 = 21;;
        'l4: while (y_6345 < 64) {
            d_6348 = (((y_6345 - 22) as f64) / 41.0);;
            c_6349 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_P_5802.r().d[1].get(), m::min(0.94, ((0.3 + (0.22 * self.g_wu_5810.get())) + (0.52 * self.f_sm_828_1(d_6348, 0, 0.75)))));;
            m_6353 = (k_6350 * (0.35 + (0.65 * d_6348)));;
            row_6358 = Arr::<Arr<f64>>::of(vec![self.f_mx_830(&c_6349, &self.g_ik_5815.get(), (0.3 * m_6353)), self.f_mx_830(&c_6349, &self.g_P_5802.r().d[1].get(), (0.12 * m_6353)), self.f_mx_830(&c_6349, &self.g_P_5802.r().d[3].get(), ((0.16 * m_6353) * da_6360)), self.f_mx_830(&c_6349, &st_6352, ((0.2 * m_6353) * da_6360)), self.f_mx_830(&c_6349, &self.g_P_5802.r().d[3].get(), ((0.3 * m_6353) * da_6360))]);;
            z_6354 = (0.23 - (d_6348 * 0.1));;
            sx_6356 = (1.5 * m::sin(((((y_6345 as f64) * 0.33) * (1.3 - (d_6348 * 0.5))) + T_6359)));;
            p9_6339 = m::sin((sx_6356 + (T_6359 * 0.6)));;
            q9_6340 = m::cos((sx_6356 + (T_6359 * 0.6)));;
            r9_6341 = m::sin(((((y_6345 as f64) * 0.21) - (sx_6356 * 0.8)) - T_6359));;
            s9_6342 = m::cos(((((y_6345 as f64) * 0.21) - (sx_6356 * 0.8)) - T_6359));;
            x_2_9199 = 0;; i_6346 = (y_6345 * 128);; i3_6347 = (i_6346 * 3);;
            'l5: while (x_2_9199 < 128) {
                'c5: {
                    if ((y_6345 as f64) < l_g_LV_5864.get(x_2_9199)) {
                        break 'c5;
                    }
                    c_2_9201 = row_6358.get(l_g_PEB_5793.geti(i_6346));;
                    self.g_F_5763.r().set(i3_6347, c_2_9201.get(0));;
                    self.g_F_5763.r().set((i3_6347 + 1), c_2_9201.get(1));;
                    self.g_F_5763.r().set((i3_6347 + 2), c_2_9201.get(2));;
                    if (cs_6351 > 0.03) {
                        n9_6343 = (i_6346 * 4);;
                        v_6355 = m::abs(((((self.g_SB9_5876.r().get(n9_6343) * q9_6340) + (self.g_SB9_5876.r().get((n9_6343 + 1)) * p9_6339)) + (self.g_SB9_5876.r().get((n9_6343 + 2)) * s9_6342)) + (self.g_SB9_5876.r().get((n9_6343 + 3)) * r9_6341)));;
                        if (v_6355 < 0.2) {
                            v_2_9214 = (cs_6351 * (if (v_6355 < 0.1) { 0.34 } else { 0.18 }));;
                            { let t0 = self.g_F_5763.get(); let t1 = i3_6347; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((lt_6357.get(0) - (self.g_F_5763.r().geti(i3_6347) as f64)) * v_2_9214)); t0.set(t1, t3);  };
                            { let t4 = self.g_F_5763.get(); let t5 = (i3_6347 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((lt_6357.get(1) - (self.g_F_5763.r().geti((i3_6347 + 1)) as f64)) * v_2_9214)); t4.set(t5, t7);  };
                            { let t8 = self.g_F_5763.get(); let t9 = (i3_6347 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((lt_6357.get(2) - (self.g_F_5763.r().geti((i3_6347 + 2)) as f64)) * v_2_9214)); t8.set(t9, t11);  };
                        }
                    }
                }
                x_2_9199 = x_2_9199 + 1; i_6346 = i_6346 + 1; i3_6347 = (i3_6347 + 3);;
            }
            y_6345 = y_6345 + 1;
        }
    }

    fn f_wq_895_0(&self, x_6305: i64, y_6306: i64, c_6307: &Arr<f64>, a_6308: f64) {
        if self.f_wet1_894((x_6305 as f64), (y_6306 as f64)) {
            self.f_q_832_1(x_6305, y_6306, &c_6307, a_6308);
        }
    }

    fn f_great_931(&self) {
        let mut a_6610: f64 = f64::NAN;
        let mut u_6611: f64 = f64::NAN;
        let mut y_6612: i64 = 0;
        let mut i_6613: i64 = 0;
        let mut h_6614: f64 = f64::NAN;
        let mut c_6615: Arr<f64> = <Arr<f64>>::u();
        let mut dx_6616: f64 = f64::NAN;
        let mut wv_6617: f64 = f64::NAN;
        let mut v_6618: f64 = f64::NAN;
        let mut k_6619: f64 = f64::NAN;
        a_6610 = self.g_S_5801.r().d[19].get();
        c_6615 = self.f_mx_830(&self.g_P_5802.r().d[1].get(), &self.g_ik_5815.get(), 0.5);
        if (a_6610 < 0.02) {
            return;
        }
        u_6611 = self.f_mod_831(self.g_S_5801.r().d[20].get(), 1.0);;
        dx_6616 = (140.0 - (u_6611 * 230.0));;
        y_6612 = 34;;
        'l1: while (y_6612 < 62) {
            wv_6617 = (1.2 * m::sin((((y_6612 as f64) * 1.27) + (self.g_t_5805.get() * 1.6))));;
            i_6613 = 0;;
            'l2: while (i_6613 < 66) {
                'c2: {
                    h_6614 = (if (i_6613 < 46) { ((7.5 * m::sqrt(m::sin((3.141592653589793 * self.f_clamp_826_0((((i_6613 + 2) as f64) / 62.0), 0, 1))))) * (if (i_6613 < 8) { (0.6 + ((i_6613 as f64) * 0.05)) } else { 1.0 })) } else { (1.4 + (((i_6613 - 46) as f64) * 0.42)) });;
                    v_6618 = m::abs(((((y_6612 - 48) as f64) - (3.0 * m::sin(((u_6611 * 7.0) + ((i_6613 as f64) * 0.05))))) - (((i_6613 as f64) * 0.06) * m::sin(((self.g_t_5805.get() * 0.9) - ((i_6613 as f64) * 0.07))))));;
                    if ((v_6618 > (h_6614 + 0.6)) || ((i_6613 > 50) && (v_6618 < (((i_6613 - 50) as f64) * 0.55)))) {
                        break 'c2;
                    }
                    k_6619 = (((a_6610 * (if (v_6618 > (h_6614 - 0.8)) { 0.5 } else { 1.0 })) * (1.0 - (0.85 * self.f_sm_828_0(((i_6613 as f64) + (3.0 * self.f_hs_829_0(((y_6612 as f64) * 3.7)))), 50, 66)))) * (0.35 + (0.65 * self.f_sm_828_3(i_6613, 0, 6))));;
                    self.f_wq_895_0(i64f(m::round(((dx_6616 + (i_6613 as f64)) + wv_6617))), y_6612, &c_6615, k_6619);
                }
                i_6613 = i_6613 + 1;
            }
            y_6612 = y_6612 + 1;
        }
    }

    fn f_shadowOf_925(&self, f_6574: &R<S18>, K_6575: &R<S21>) {
        let l_g_SHM_5865 = self.g_SHM_5865.sl();
        let mut j_6576: i64 = 0;
        let mut x_6577: f64 = f64::NAN;
        let mut y_6578: f64 = f64::NAN;
        let mut b_6579: i64 = 0;
        let mut a_6580: i64 = 0;
        let mut w0_6581: f64 = f64::NAN;
        let mut z_6582: f64 = f64::NAN;
        let mut off_6583: f64 = f64::NAN;
        let mut n_6584: Ta<f64> = <Ta<f64>>::u();
        let mut m_6585: i64 = 0;
        if (f_6574.lp_.get() >= 0.0) {
            return;
        }
        z_6582 = self.f_sizeAt_913(f_6574.y_.get());
        off_6583 = ((6.0 - (f_6574.d_.get() * 7.0)) * z_6582);
        n_6584 = f_6574.n_.get();
        j_6576 = 0;;
        'l1: while (j_6576 < 10) {
            m_6585 = 0;;
            'l2: while (m_6585 < 2) {
                x_6577 = ((n_6584.get((j_6576 * 2)) + (((n_6584.get(((j_6576 * 2) + 2)) - n_6584.get((j_6576 * 2))) * (m_6585 as f64)) * 0.5)) + (off_6583 * 0.55));;
                y_6578 = ((n_6584.get(((j_6576 * 2) + 1)) + (((n_6584.get(((j_6576 * 2) + 3)) - n_6584.get(((j_6576 * 2) + 1))) * (m_6585 as f64)) * 0.5)) + off_6583);;
                w0_6581 = (((K_6575.w_.get() * z_6582) * self.g_BW_5890.get(((j_6576 * 2) + m_6585))) * 0.95);;
                b_6579 = i64f(m::floor((y_6578 - (w0_6581 * 0.7))));;
                'l3: while ((b_6579 as f64) <= (y_6578 + (w0_6581 * 0.7))) {
                    a_6580 = i64f(m::floor((x_6577 - w0_6581)));;
                    'l4: while ((a_6580 as f64) <= (x_6577 + w0_6581)) {
                        if ((((b_6579 > 24) && (b_6579 < 64)) && (a_6580 >= 0)) && (a_6580 < 128)) {
                            l_g_SHM_5865.seti(((b_6579 * 128) + a_6580), 1);;
                        }
                        a_6580 = a_6580 + 1;
                    }
                    b_6579 = b_6579 + 1;
                }
                m_6585 = m_6585 + 1;
            }
            j_6576 = j_6576 + 1;
        }
    }

    fn f_shadows_924(&self) {
        let l_g_SHM_5865 = self.g_SHM_5865.sl();
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let mut i_6564: i64 = 0;
        let mut i3_6565: i64 = 0;
        let mut c_6566: Arr<f64> = <Arr<f64>>::u();
        let mut a_6567: f64 = f64::NAN;
        let mut x_6568: i64 = 0;
        let mut y_6569: i64 = 0;
        let mut u_6570: f64 = f64::NAN;
        let mut v_6571: f64 = f64::NAN;
        let mut p_6572: [f64; 6] = <[f64; 6]>::u();
        let mut k_6573: i64 = 0;
        let mut i_2_9340: i64 = 0;
        c_6566 = self.f_mx_830(&self.g_P_5802.r().d[1].get(), &self.g_ik_5815.get(), 0.5);
        a_6567 = ((0.5 * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.95, 0.8, 0.6, 0.4, 0.55, 0.4, 0.8, 0.5, 0.6, 0.8, 0.4]))) + 0.1);
        let _ = self.g_SHM_5865.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_FSH_5866.fill(0.0, f64::NAN, f64::NAN);
        i_6564 = 0;;
        'l1: while (i_6564 < 5) {
            self.f_shadowOf_925(&self.g_S_5801.r().K_.r().get(i_6564), &self.g_KOI_5889.get(i_6564));
            i_6564 = i_6564 + 1;
        }
        k_6573 = 0;;
        'l2: while (k_6573 < self.g_PADS_5884.len()) {
            p_6572 = self.g_PADS_5884.get(k_6573);;
            y_6569 = (-3);;
            'l3: while (y_6569 <= 3) {
                x_6568 = (-8);;
                'l4: while (x_6568 <= 8) {
                    u_6570 = ((x_6568 as f64) / p_6572[2]);;
                    v_6571 = ((y_6569 as f64) / p_6572[3]);;
                    if ((((((u_6570 * u_6570) + (v_6571 * v_6571)) < 1.0) && (((i64f(m::round(self.g_S_5801.r().pd_.r().at(k_6573).get(1))) + y_6569) + 4) < 64)) && (((self.g_S_5801.r().pd_.r().at(k_6573).get(0) + (x_6568 as f64)) + 3.0) >= 0.0)) && (((self.g_S_5801.r().pd_.r().at(k_6573).get(0) + (x_6568 as f64)) + 3.0) < 128.0)) {
                        l_g_SHM_5865.seti(((((((i64f(m::round(self.g_S_5801.r().pd_.r().at(k_6573).get(1))) + y_6569) + 4) * 128) + i64f(m::round(self.g_S_5801.r().pd_.r().at(k_6573).get(0)))) + x_6568) + 3), 1);;
                    }
                    x_6568 = x_6568 + 1;
                }
                y_6569 = y_6569 + 1;
            }
            k_6573 = k_6573 + 1;
        }
        i_2_9340 = (24 * 128);; i3_6565 = (i_2_9340 * 3);;
        'l5: while (i_2_9340 < 8192) {
            if ((l_g_SHM_5865.geti(i_2_9340) != 0) && (((i_2_9340 as f64) / 128.0) >= l_g_LV_5864.get((i_2_9340 % 128)))) {
                { let t0 = self.g_F_5763.get(); let t1 = i3_6565; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6566.get(0) - (self.g_F_5763.r().geti(i3_6565) as f64)) * a_6567)); t0.set(t1, t3);  };
                { let t4 = self.g_F_5763.get(); let t5 = (i3_6565 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6566.get(1) - (self.g_F_5763.r().geti((i3_6565 + 1)) as f64)) * a_6567)); t4.set(t5, t7);  };
                { let t8 = self.g_F_5763.get(); let t9 = (i3_6565 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6566.get(2) - (self.g_F_5763.r().geti((i3_6565 + 2)) as f64)) * a_6567)); t8.set(t9, t11);  };
            }
            i_2_9340 = i_2_9340 + 1; i3_6565 = (i3_6565 + 3);;
        }
    }

    fn f_amb_868(&self, x_6155: f64) -> f64 {
        let mut a_6156: f64 = f64::NAN;
        let mut i_6157: i64 = 0;
        let mut d_6158: f64 = f64::NAN;
        a_6156 = 0.0;
        i_6157 = 0;;
        'l1: while (i_6157 < self.g_LIT_5821.len()) {
            d_6158 = m::abs((x_6155 - self.g_LIT_5821.at(i_6157).get(0)));;
            if (d_6158 < 18.0) {
                a_6156 = (a_6156 + (self.g_LIT_5821.at(i_6157).get(1) * (1.0 - (d_6158 / 18.0))));;
            }
            i_6157 = i_6157 + 1;
        }
        return m::min(0.5, a_6156);
    }

    fn f_fin_934(&self, x_6673: f64, y_6674: f64, ux_6675: f64, uy_6676: f64, r0_6677: f64, len_6678: f64, ax_6679: f64, ay_6680: f64, c_6681: &Arr<f64>) {
        let mut ux_6675 = ux_6675;
        let mut uy_6676 = uy_6676;
        let mut i_6682: f64 = f64::NAN;
        let mut d_6683: f64 = f64::NAN;
        let mut k_6684: f64 = f64::NAN;
        d_6683 = { let t0 = m::sqrt(((ux_6675 * ux_6675) + (uy_6676 * uy_6676))); if tr(t0) { t0 } else { 1.0 } };
        ux_6675 = (ux_6675 / d_6683);;
        uy_6676 = (uy_6676 / d_6683);;
        i_6682 = 0.0;;
        'l1: while (i_6682 <= len_6678) {
            k_6684 = (i_6682 / len_6678);;
            self.f_q_832_0((x_6673 + (ux_6675 * (r0_6677 + i_6682))), (y_6674 + (uy_6676 * (r0_6677 + i_6682))), &c_6681, 0.9);
            if (k_6684 < 0.95) {
                self.f_q_832_0(((x_6673 + (ux_6675 * (r0_6677 + i_6682))) - (ax_6679 * (0.8 + k_6684))), ((y_6674 + (uy_6676 * (r0_6677 + i_6682))) - (ay_6680 * (0.8 + k_6684))), &c_6681, 0.8);
            }
            if (((len_6678 > 3.0) && (k_6684 > 0.2)) && (k_6684 < 0.8)) {
                self.f_q_832_0(((x_6673 + (ux_6675 * (r0_6677 + i_6682))) - (ax_6679 * (1.6 + k_6684))), ((y_6674 + (uy_6676 * (r0_6677 + i_6682))) - (ay_6680 * (1.6 + k_6684))), &c_6681, 0.65);
            }
            i_6682 = (i_6682 + 0.6);;
        }
    }

    fn f_pat_910(&self, k_6470: f64, s_6471: f64, v_6472: f64, L_6473: f64) -> i64 {
        let mut e_6474: f64 = f64::NAN;
        let mut e_2_9301: f64 = f64::NAN;
        e_6474 = (0.03 * m::sin(((v_6472 * 5.0) + (k_6470 * 2.0))));
        'l1: {
            let t0 = k_6470;
            let t1 = if t0 == 0.0 { 0 } else if t0 == 1.0 { 1 } else if t0 == 2.0 { 2 } else if t0 == 3.0 { 3 } else { 4 };
            if t1 <= 0 {
                return (if ((((((s_6471 > (0.07 + e_6474)) && (s_6471 < (0.19 - e_6474))) && (v_6472 > (-0.8))) && (v_6472 < 0.8)) || (((s_6471 > (0.29 + e_6474)) && (s_6471 < (0.5 + (2.0 * e_6474)))) && (v_6472 > (-0.75)))) || (((s_6471 > (0.6 - e_6474)) && (s_6471 < (0.73 + e_6474))) && (v_6472 < 0.7))) { 2 } else { 0 });
            }
            if t1 <= 1 {
                return (if (((v_6472 > 0.52) || (v_6472 < (-0.52))) && (s_6471 < 0.6)) { 2 } else { (if (s_6471 < 0.15) { 4 } else { (if (((s_6471 > 0.2) && (s_6471 < 0.78)) && (((i64f(m::floor(((s_6471 * L_6473) * 0.8))) + i64f(m::floor(((v_6472 * 2.2) + 9.0)))) % 2) != 0)) { 4 } else { 0 }) }) });
            }
            if t1 <= 2 {
                e_2_9301 = ((s_6471 - 0.4) - (v_6472 * 0.09));;
                return (if ((e_2_9301 > (-0.035)) && (e_2_9301 < 0.045)) { 2 } else { (if ((e_2_9301 >= 0.045) && (e_2_9301 < 0.075)) { 3 } else { 0 }) });
            }
            if t1 <= 3 {
                return (if ((((((s_6471 > 0.05) && (s_6471 < 0.17)) && (v_6472 > (-0.4))) && (v_6472 < 0.5)) || (((s_6471 > (0.33 + e_6474)) && (s_6471 < (0.44 - e_6474))) && (v_6472 < 0.6))) || (((s_6471 > 0.66) && (s_6471 < (0.76 + e_6474))) && (v_6472 > (-0.5)))) { 2 } else { (if ((((s_6471 > (0.19 + e_6474)) && (s_6471 < 0.29)) && (v_6472 > (-0.3))) || (((s_6471 > (0.5 + e_6474)) && (s_6471 < 0.61)) && (v_6472 < 0.5))) { 3 } else { 0 }) });
            }
        }
        return (if ((((s_6471 > 0.09) && (s_6471 < 0.33)) && (v_6472 > (-0.75))) && (v_6472 < 0.75)) { 2 } else { 0 });
    }

    fn f_body_935(&self, f_6685: &R<S18>, i_6686: f64, K_6687: &R<S21>, x0_6688: i64, x1_6689: i64, y0_6690: i64, y1_6691: i64, m_6692: i64, wd0_6693: f64, lit_6694: f64, ra_6695: f64, rim_6696: &Arr<f64>, L_6697: f64, air_6698: bool, wc_6699: &Arr<f64>) {
        let l_g_QX_5925 = self.g_QX_5925.sl();
        let l_g_QY_5926 = self.g_QY_5926.sl();
        let l_g_QB_5928 = self.g_QB_5928.sl();
        let l_g_QA_5927 = self.g_QA_5927.sl();
        let l_g_FSH_5866 = self.g_FSH_5866.sl();
        let mut x_6700: i64 = 0;
        let mut y_6701: i64 = 0;
        let mut j_6702: i64 = 0;
        let mut dx_6703: f64 = f64::NAN;
        let mut dy_6704: f64 = f64::NAN;
        let mut d_6705: f64 = f64::NAN;
        let mut best_6706: f64 = f64::NAN;
        let mut bi_6707: i64 = 0;
        let mut s_6708: f64 = f64::NAN;
        let mut v_6709: f64 = f64::NAN;
        let mut hw_6710: f64 = f64::NAN;
        let mut c_6711: Arr<f64> = <Arr<f64>>::u();
        let mut k_6712: i64 = 0;
        let mut i3_6713: i64 = 0;
        let mut e_6714: i64 = 0;
        let mut a_6715: f64 = f64::NAN;
        let mut up_6716: f64 = f64::NAN;
        let mut far_6717: f64 = f64::NAN;
        let mut best_2_9406: f64 = f64::NAN;
        let mut bi_2_9408: i64 = 0;
        let mut j_2_9410: i64 = 0;
        let mut k_3_9413: f64 = f64::NAN;
        let mut k_4_9414: i64 = 0;
        let mut dx_3_9416: f64 = f64::NAN;
        let mut dx_4_9417: f64 = f64::NAN;
        let mut dy_3_9419: f64 = f64::NAN;
        let mut dy_4_9420: f64 = f64::NAN;
        let mut d_3_9422: f64 = f64::NAN;
        let mut d_4_9423: f64 = f64::NAN;
        let mut e_3_9425: f64 = f64::NAN;
        let mut hw_2_9429: f64 = f64::NAN;
        far_6717 = ((wd0_6693 + 4.0) * (wd0_6693 + 4.0));
        y_6701 = y0_6690;;
        'l1: while (y_6701 <= y1_6691) {
            x_6700 = x0_6688;;
            'l2: while (x_6700 <= x1_6689) {
                'c2: {
                    best_6706 = far_6717;;
                    bi_6707 = (-1);;
                    j_6702 = 2;;
                    'l3: while (j_6702 < (m_6692 + 2)) {
                        k_6712 = (if (j_6702 < m_6692) { j_6702 } else { (m_6692 - 1) });;
                        dx_6703 = (((x_6700 as f64) + 0.5) - l_g_QX_5925.get(k_6712));;
                        dy_6704 = (((y_6701 as f64) + 0.5) - l_g_QY_5926.get(k_6712));;
                        d_6705 = ((dx_6703 * dx_6703) + (dy_6704 * dy_6704));;
                        if (d_6705 < best_6706) {
                            best_6706 = d_6705;;
                            bi_6707 = k_6712;;
                        }
                        j_6702 = (j_6702 + 4);;
                    }
                    if (bi_6707 < 0) {
                        break 'c2;
                    }
                    j_2_9410 = (if (bi_6707 > 2) { (bi_6707 - 3) } else { 0 });;
                    e_6714 = (if ((bi_6707 + 3) < m_6692) { (bi_6707 + 3) } else { (m_6692 - 1) });;
                    best_2_9406 = lit_6694;;
                    bi_2_9408 = (-1);;
                    'l4: while (j_2_9410 <= e_6714) {
                        dx_3_9416 = (((x_6700 as f64) + 0.5) - l_g_QX_5925.get(j_2_9410));;
                        dy_3_9419 = (((y_6701 as f64) + 0.5) - l_g_QY_5926.get(j_2_9410));;
                        d_3_9422 = ((dx_3_9416 * dx_3_9416) + (dy_3_9419 * dy_3_9419));;
                        if (d_3_9422 < best_2_9406) {
                            best_2_9406 = d_3_9422;;
                            bi_2_9408 = j_2_9410;;
                        }
                        j_2_9410 = j_2_9410 + 1;
                    }
                    if (bi_2_9408 < 0) {
                        break 'c2;
                    }
                    dx_4_9417 = (((x_6700 as f64) + 0.5) - l_g_QX_5925.get(bi_2_9408));;
                    dy_4_9420 = (((y_6701 as f64) + 0.5) - l_g_QY_5926.get(bi_2_9408));;
                    v_6709 = (((-dx_4_9417) * l_g_QB_5928.get(bi_2_9408)) + (dy_4_9420 * l_g_QA_5927.get(bi_2_9408)));;
                    e_3_9425 = ((dx_4_9417 * l_g_QA_5927.get(bi_2_9408)) + (dy_4_9420 * l_g_QB_5928.get(bi_2_9408)));;
                    if (((bi_2_9408 == 0) && (e_3_9425 > 0.6)) || ((bi_2_9408 == (m_6692 - 1)) && (e_3_9425 < (-0.6)))) {
                        break 'c2;
                    }
                    s_6708 = ((bi_2_9408 as f64) / ((m_6692 - 1) as f64));;
                    up_6716 = ((-l_g_QA_5927.get(bi_2_9408)) * ((if (v_6709 < 0.0) { (-1) } else { 1 }) as f64));;
                    k_3_9413 = (s_6708 * 20.0);;
                    hw_6710 = ((self.g_BW_5890.get(i64f(m::floor(k_3_9413))) + ((self.g_BW_5890.get(20.min((i64f(m::floor(k_3_9413)) + 1))) - self.g_BW_5890.get(i64f(m::floor(k_3_9413)))) * (k_3_9413 - (i64f(m::floor(k_3_9413)) as f64)))) * wd0_6693);;
                    a_6715 = 1.0;;
                    d_4_9423 = (if (v_6709 < 0.0) { (-v_6709) } else { v_6709 });;
                    if (s_6708 > 0.83) {
                        hw_2_9429 = (wd0_6693 * (0.26 + (((s_6708 - 0.83) * 5.2) * (if (i_6686 == 4.0) { 0.8 } else { 1.0 }))));;
                        if (hw_2_9429 > (wd0_6693 * 0.98)) {
                            hw_2_9429 = (wd0_6693 * 0.98);;
                        }
                        if ((d_4_9423 > hw_2_9429) || ((s_6708 > 0.93) && (d_4_9423 < (((s_6708 - 0.93) * wd0_6693) * 7.0)))) {
                            break 'c2;
                        }
                        if ((((i_6686 == 2.0) && (v_6709 > 0.0)) && (s_6708 > 0.9)) && (d_4_9423 > (wd0_6693 * 0.35))) {
                            break 'c2;
                        }
                        c_6711 = (if ((d_4_9423 < 0.7) && (s_6708 < 0.9)) { self.g_CP_5929.get(0) } else { self.g_CP_5929.get(7) });;
                    } else {
                        if (d_4_9423 <= hw_6710) {
                            k_4_9414 = self.f_pat_910(i_6686, s_6708, (v_6709 / hw_6710), L_6697);;
                            c_6711 = self.g_CP_5929.get(k_4_9414);;
                            if ((d_4_9423 > (hw_6710 - 1.05)) && (up_6716 <= 0.0)) {
                                c_6711 = (if (k_4_9414 == 2) { (if (i_6686 == 3.0) { self.g_CP_5929.get(4) } else { self.g_CP_5929.get(3) }) } else { (if (k_4_9414 == 3) { self.g_CP_5929.get(3) } else { self.g_CP_5929.get(1) }) });;
                            }
                            if ((i_6686 == 1.0) && (k_4_9414 == 4)) {
                                c_6711 = self.g_CP_5929.get(4);;
                            }
                            if ((((d_4_9423 < 0.55) && (s_6708 > 0.34)) && (s_6708 < 0.66)) && (i_6686 != 1.0)) {
                                c_6711 = self.f_mx_830(&c_6711, &self.g_CP_5929.get(6), 0.3);;
                            }
                            if (((ra_6695 > 0.02) && (up_6716 > 0.0)) && (d_4_9423 > (hw_6710 - 1.1))) {
                                c_6711 = self.f_mx_830(&c_6711, &rim_6696, ra_6695);;
                            }
                        } else {
                            if (d_4_9423 <= (hw_6710 + 0.75)) {
                                c_6711 = self.g_CP_5929.get(6);;
                                a_6715 = (if air_6698 { 0.9 } else { 0.62 });;
                            } else {
                                break 'c2;
                            }
                        }
                    }
                    if (air_6698 && ((y_6701 as f64) > f_6685.jy_.get())) {
                        c_6711 = self.f_mx_830(&c_6711, &wc_6699, 0.5);;
                    }
                    i3_6713 = ((y_6701 * 128) + x_6700);;
                    l_g_FSH_5866.seti(i3_6713, 1);;
                    i3_6713 = (i3_6713 * 3);;
                    { let t0 = self.g_F_5763.get(); let t1 = i3_6713; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((c_6711.get(0) - (self.g_F_5763.r().geti(i3_6713) as f64)) * a_6715)); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5763.get(); let t5 = (i3_6713 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((c_6711.get(1) - (self.g_F_5763.r().geti((i3_6713 + 1)) as f64)) * a_6715)); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5763.get(); let t9 = (i3_6713 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((c_6711.get(2) - (self.g_F_5763.r().geti((i3_6713 + 2)) as f64)) * a_6715)); t8.set(t9, t11);  };
                }
                x_6700 = x_6700 + 1;
            }
            y_6701 = y_6701 + 1;
        }
    }

    fn f_drawKoi_933(&self, f_6633: &R<S18>, i_6634: f64) {
        let l_g_QX_5925 = self.g_QX_5925.sl();
        let l_g_QY_5926 = self.g_QY_5926.sl();
        let l_g_QA_5927 = self.g_QA_5927.sl();
        let l_g_QB_5928 = self.g_QB_5928.sl();
        let mut K_6635: R<S21> = <R<S21>>::u();
        let mut z_6636: f64 = f64::NAN;
        let mut L_6637: f64 = f64::NAN;
        let mut wd0_6638: f64 = f64::NAN;
        let mut m_6639: i64 = 0;
        let mut n_6640: Ta<f64> = <Ta<f64>>::u();
        let mut j_6641: i64 = 0;
        let mut s_6642: f64 = f64::NAN;
        let mut u_6643: f64 = f64::NAN;
        let mut a_6644: i64 = 0;
        let mut x_6645: f64 = f64::NAN;
        let mut y_6646: f64 = f64::NAN;
        let mut dx_6647: f64 = f64::NAN;
        let mut dy_6648: f64 = f64::NAN;
        let mut d_6649: f64 = f64::NAN;
        let mut bi_6651: i64 = 0;
        let mut x0_6652: f64 = f64::NAN;
        let mut x1_6653: f64 = f64::NAN;
        let mut y0_6654: f64 = f64::NAN;
        let mut y1_6655: f64 = f64::NAN;
        let mut wv_6656: f64 = f64::NAN;
        let mut dp_6657: f64 = f64::NAN;
        let mut wc_6658: Arr<f64> = <Arr<f64>>::u();
        let mut air_6662: bool = false;
        let mut A_6664: f64 = f64::NAN;
        let mut lit_6665: f64 = f64::NAN;
        let mut rim_6669: Arr<f64> = <Arr<f64>>::u();
        let mut ra_6670: f64 = f64::NAN;
        let mut old_6671: bool = false;
        let mut L0_6672: f64 = f64::NAN;
        let mut x0_2_9379: i64 = 0;
        let mut x1_2_9380: i64 = 0;
        let mut y0_2_9381: i64 = 0;
        let mut y1_2_9382: i64 = 0;
        let mut j_2_9383: i64 = 0;
        let mut j_3_9384: i64 = 0;
        let mut j_4_9385: i64 = 0;
        let mut s_3_9387: f64 = f64::NAN;
        let mut u_3_9390: i64 = 0;
        let mut u_4_9391: f64 = f64::NAN;
        let mut dx_3_9393: f64 = f64::NAN;
        let mut dy_3_9395: f64 = f64::NAN;
        let mut x_3_9399: f64 = f64::NAN;
        let mut y_3_9401: f64 = f64::NAN;
        let mut bi_2_9402: i64 = 0;
        K_6635 = self.g_KOI_5889.getf(i_6634);
        z_6636 = self.f_sizeAt_913(f_6633.y_.get());
        L_6637 = (K_6635.L_.get() * z_6636);
        wd0_6638 = (K_6635.w_.get() * z_6636);
        m_6639 = 54.min(i64f(m::round((L_6637 * 1.35))));
        n_6640 = f_6633.n_.get();
        x0_6652 = 999.0;
        x1_6653 = -999.0;
        y0_6654 = 999.0;
        y1_6655 = -999.0;
        dp_6657 = (if (f_6633.lp_.get() >= 0.0) { 0.0 } else { self.f_clamp_826_2(f_6633.d_.get(), 0, 0.9) });
        wc_6658 = self.f_mx_830(&self.g_P_5802.r().d[1].get(), &self.g_P_5802.r().d[3].get(), 0.35);
        air_6662 = (f_6633.lp_.get() >= 0.0);
        A_6664 = (0.24 + (self.f_amb_868(f_6633.x_.get()) * 0.8));
        rim_6669 = self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3);
        ra_6670 = (m::min(0.75, (((0.6 * self.g_sunV_5812.get()) + (0.45 * self.g_moonV_5813.get())) + (0.7 * self.g_FL_5820.get()))) * (1.0 - dp_6657));
        old_6671 = (i_6634 == 1.0);
        L0_6672 = L_6637;
        j_6641 = 0;;
        'l1: while (j_6641 < 6) {
            { let t0 = j_6641; let t1 = self.f_mx_830(&self.f_tone_869(&K_6635.c_.r().get(j_6641), A_6664), &wc_6658, (dp_6657 * 0.9)); self.g_CP_5929.set(t0, t1); };
            j_6641 = j_6641 + 1;
        }
        if (i_6634 == 3.0) {
            {  let t2 = self.f_mx_830(&self.g_CP_5929.get(0), &self.g_CP_5929.get(4), (0.3 - (0.2 * self.g_wd_5809.get()))); self.g_CP_5929.set(0, t2); };
        }
        {  let t3 = self.f_mx_830(&self.g_CP_5929.get(5), &wc_6658, 0.25); self.g_CP_5929.set(6, t3); };
        {  let t4 = self.f_mx_830(&self.g_CP_5929.get(4), &wc_6658, 0.22); self.g_CP_5929.set(7, t4); };
        j_2_9383 = 0;;
        'l2: while (j_2_9383 < m_6639) {
            s_6642 = (((j_2_9383 as f64) / ((m_6639 - 1) as f64)) * 10.0);;
            a_6644 = 9.min(i64f(m::floor(s_6642)));;
            u_6643 = (s_6642 - (a_6644 as f64));;
            dx_6647 = (n_6640.get((a_6644 * 2)) - n_6640.get(((a_6644 * 2) + 2)));;
            dy_6648 = (n_6640.get(((a_6644 * 2) + 1)) - n_6640.get(((a_6644 * 2) + 3)));;
            d_6649 = { let t5 = m::sqrt(((dx_6647 * dx_6647) + (dy_6648 * dy_6648))); if tr(t5) { t5 } else { 1.0 } };;
            dx_6647 = (dx_6647 / d_6649);;
            dy_6648 = (dy_6648 / d_6649);;
            s_6642 = (s_6642 / 10.0);;
            wv_6656 = (((((0.08 + ((s_6642 * s_6642) * 2.1)) * f_6633.am_.get()) * z_6636) * m::sin((f_6633.ph_.get() - (s_6642 * 4.6)))) * (if (K_6635.L_.get() > 20.0) { 1.0 } else { 0.7 }));;
            x_6645 = (n_6640.get((a_6644 * 2)) - ((n_6640.get((a_6644 * 2)) - n_6640.get(((a_6644 * 2) + 2))) * u_6643));;
            y_6646 = (n_6640.get(((a_6644 * 2) + 1)) - ((n_6640.get(((a_6644 * 2) + 1)) - n_6640.get(((a_6644 * 2) + 3))) * u_6643));;
            x_6645 = (x_6645 + ((-dy_6648) * wv_6656));;
            y_6646 = (y_6646 + (dx_6647 * wv_6656));;
            l_g_QX_5925.set(j_2_9383, x_6645);;
            l_g_QY_5926.set(j_2_9383, y_6646);;
            l_g_QA_5927.set(j_2_9383, dx_6647);;
            l_g_QB_5928.set(j_2_9383, dy_6648);;
            if (x_6645 < x0_6652) {
                x0_6652 = x_6645;;
            }
            if (x_6645 > x1_6653) {
                x1_6653 = x_6645;;
            }
            if (y_6646 < y0_6654) {
                y0_6654 = y_6646;;
            }
            if (y_6646 > y1_6655) {
                y1_6655 = y_6646;;
            }
            j_2_9383 = j_2_9383 + 1;
        }
        j_3_9384 = 0;;
        'l3: while (j_3_9384 < 2) {
            bi_6651 = i64f(m::round(((m_6639 as f64) * 0.25)));;
            u_3_9390 = (if (j_3_9384 != 0) { 1 } else { (-1) });;
            s_3_9387 = (1.0 + (0.35 * m::sin(((f_6633.ph_.get() * 0.6) + ((j_3_9384 * 2) as f64)))));;
            self.f_fin_934(l_g_QX_5925.get(bi_6651), l_g_QY_5926.get(bi_6651), (((-l_g_QA_5927.get(bi_6651)) * s_3_9387) - (l_g_QB_5928.get(bi_6651) * (u_3_9390 as f64))), (((-l_g_QB_5928.get(bi_6651)) * s_3_9387) + (l_g_QA_5927.get(bi_6651) * (u_3_9390 as f64))), (wd0_6638 * 0.8), ((wd0_6638 * (if old_6671 { 1.35 } else { 1.15 })) + 0.4), l_g_QA_5927.get(bi_6651), l_g_QB_5928.get(bi_6651), &self.g_CP_5929.get(7));
            bi_2_9402 = i64f(m::round(((m_6639 as f64) * 0.55)));;
            self.f_fin_934(l_g_QX_5925.get(bi_2_9402), l_g_QY_5926.get(bi_2_9402), (((-l_g_QA_5927.get(bi_2_9402)) * 1.7) - (l_g_QB_5928.get(bi_2_9402) * (u_3_9390 as f64))), (((-l_g_QB_5928.get(bi_2_9402)) * 1.7) + (l_g_QA_5927.get(bi_2_9402) * (u_3_9390 as f64))), (wd0_6638 * 0.5), (wd0_6638 * 0.6), l_g_QA_5927.get(bi_2_9402), l_g_QB_5928.get(bi_2_9402), &self.g_CP_5929.get(7));
            j_3_9384 = j_3_9384 + 1;
        }
        x0_2_9379 = 0.max(i64f(m::floor(((x0_6652 - wd0_6638) - 2.0))));;
        x1_2_9380 = (128 - 1).min(i64f(m::ceil(((x1_6653 + wd0_6638) + 2.0))));;
        y0_2_9381 = 0.max(i64f(m::floor(((y0_6654 - wd0_6638) - 2.0))));;
        y1_2_9382 = (64 - 1).min(i64f(m::ceil(((y1_6655 + wd0_6638) + 2.0))));;
        lit_6665 = ((wd0_6638 + 1.2) * (wd0_6638 + 1.2));;
        self.f_body_935(&f_6633, i_6634, &K_6635, x0_2_9379, x1_2_9380, y0_2_9381, y1_2_9382, m_6639, wd0_6638, lit_6665, ra_6670, &rim_6669, L0_6672, air_6662, &wc_6658);
        dx_3_9393 = l_g_QA_5927.get(0);;
        dy_3_9395 = l_g_QB_5928.get(0);;
        if ((f_6633.mo_.get() > 0.4) && (wd0_6638 > 2.8)) {
            x_3_9399 = (l_g_QX_5925.get(0) + (dx_3_9393 * 0.4));;
            y_3_9401 = (l_g_QY_5926.get(0) + (dy_3_9395 * 0.4));;
            self.f_bar_833_3((x_3_9399 - 1.0), (y_3_9401 - 1.0), 3, 2, &self.g_CP_5929.get(4), f64::NAN);
            self.f_bar_833_3(x_3_9399, (y_3_9401 - 1.0), 1, 1, &self.g_CP_5929.get(5), f64::NAN);
            self.f_bar_833_3((x_3_9399 - 0.0), y_3_9401, 1, 1, &self.g_CP_5929.get(5), f64::NAN);
        }
        j_4_9385 = i64f(m::round(((m_6639 as f64) * 0.12)));;
        u_4_9391 = (wd0_6638 * 0.72);;
        if (wd0_6638 > 2.0) {
            self.f_q_832_0((l_g_QX_5925.get(j_4_9385) - (l_g_QB_5928.get(j_4_9385) * u_4_9391)), (l_g_QY_5926.get(j_4_9385) + (l_g_QA_5927.get(j_4_9385) * u_4_9391)), &self.g_CP_5929.get(5), f64::NAN);
            self.f_q_832_0((l_g_QX_5925.get(j_4_9385) + (l_g_QB_5928.get(j_4_9385) * u_4_9391)), (l_g_QY_5926.get(j_4_9385) - (l_g_QA_5927.get(j_4_9385) * u_4_9391)), &self.g_CP_5929.get(5), f64::NAN);
        }
    }

    fn f_surface_901(&self) {
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let l_g_IC_5791 = self.g_IC_5791.sl();
        let l_g_BUF_5867 = self.g_BUF_5867.sl();
        let l_g_SHO_5792 = self.g_SHO_5792.sl();
        let l_g_FSH_5866 = self.g_FSH_5866.sl();
        let mut fz_6361: bool = false;
        let mut k_6362: f64 = f64::NAN;
        let mut y_6363: i64 = 0;
        let mut x_6364: i64 = 0;
        let mut i_6365: i64 = 0;
        let mut i3_6366: i64 = 0;
        let mut j_6367: i64 = 0;
        let mut a_6368: f64 = f64::NAN;
        let mut s0_6369: f64 = f64::NAN;
        let mut s1_6370: f64 = f64::NAN;
        let mut bs_6371: f64 = f64::NAN;
        let mut h_6372: Ta<f32> = <Ta<f32>>::u();
        let mut chop_6373: f64 = f64::NAN;
        let mut hi_6374: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6375: Arr<f64> = <Arr<f64>>::u();
        let mut z0_6376: Arr<f64> = <Arr<f64>>::u();
        let mut dx_6377: i64 = 0;
        let mut sy_6378: i64 = 0;
        let mut sx_6379: i64 = 0;
        let mut g_6380: f64 = f64::NAN;
        let mut d_6381: f64 = f64::NAN;
        let mut y2_6382: i64 = 0;
        let mut gu_6383: f64 = f64::NAN;
        let mut r0_6384: f64 = f64::NAN;
        let mut r1_6385: f64 = f64::NAN;
        let mut r2_6386: f64 = f64::NAN;
        let mut wr_6387: f64 = f64::NAN;
        let mut lim_6388: f64 = f64::NAN;
        let mut A_6389: f64 = f64::NAN;
        let mut g_2_9227: f64 = f64::NAN;
        let mut g_3_9228: f64 = f64::NAN;
        let mut j_3_9233: i64 = 0;
        bs_6371 = (self.f_by_866(&self.g_BSS_5878) * (1.0 + (0.1 * self.g_wn_5811.get())));
        h_6372 = self.g_S_5801.r().h_.get();
        chop_6373 = self.g_S_5801.r().d[21].get();
        hi_6374 = self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_foam_5816.get(), 0.72), &self.g_P_5802.r().d[8].get(), (0.45 * (self.g_sunV_5812.get() + (self.g_moonV_5813.get() * 0.5))));
        lo_6375 = self.f_mx_830(&self.g_P_5802.r().d[1].get(), &self.g_ik_5815.get(), 0.35);
        z0_6376 = self.g_S_5801.r().bg_.r().get(0);
        A_6389 = self.f_by_866(&Arr::<f64>::of(vec![1.0, 1.0, 0.8, 1.0, 0.8, 1.0, 0.8, 0.9, 1.0, 1.0, 0.7, 0.7]));
        self.g_BUF_5867.put(&(self.g_F_5763.r().slice((((20 * 128) * 3) as f64), (((64 * 128) * 3) as f64))), (((20 * 128) * 3) as f64));
        y_6363 = 21;;
        'l1: while (y_6363 < 64) {
            d_6381 = (((y_6363 - 22) as f64) / 41.0);;
            a_6368 = (bs_6371 * (0.78 - (0.63 * self.f_sm_828_1(d_6381, 0, 0.72))));;
            wr_6387 = ((m::sin((((y_6363 as f64) * (0.95 - (0.4 * d_6381))) - (self.g_t_5805.get() * 1.4))) * (0.3 + (chop_6373 * 2.6))) + ((m::sin((((y_6363 as f64) * 1.7) + (self.g_t_5805.get() * 2.1))) * chop_6373) * 1.4));;
            gu_6383 = ((chop_6373 * m::sin((((y_6363 as f64) * 0.9) + (self.g_t_5805.get() * 2.3)))) * 1.6);;
            lim_6388 = (0.1 + (0.05 * d_6381));;
            x_6364 = 0;; i_6365 = (y_6363 * 128);; i3_6366 = (i_6365 * 3);;
            'l2: while (x_6364 < 128) {
                'c2: {
                    if ((y_6363 as f64) < l_g_LV_5864.get(x_6364)) {
                        break 'c2;
                    }
                    fz_6361 = (self.g_S_5801.r().d[15].get() > l_g_IC_5791.get(i_6365));;
                    s0_6369 = (if ((!fz_6361 && (x_6364 > 0)) && (x_6364 < 127)) { (h_6372.get((i_6365 + 1)) - h_6372.get((i_6365 - 1))) } else { 0.0 });;
                    s1_6370 = (if (!fz_6361 && (y_6363 < 63)) { (h_6372.get((i_6365 + 128)) - h_6372.get((i_6365 - 128))) } else { 0.0 });;
                    g_6380 = (s1_6370 + (s0_6369 * 0.45));;
                    if ((((s0_6369 > 0.09) || (s0_6369 < (-0.09))) || (s1_6370 > 0.09)) || (s1_6370 < (-0.09))) {
                        sx_6379 = self.f_clamp_826_3(i64f(m::round((s0_6369 * 5.0))), (-3), 3);;
                        sy_6378 = self.f_clamp_826_3(i64f(m::round((s1_6370 * 4.0))), (-2), 2);;
                        j_6367 = ((i_6365 + sx_6379) + (if ((y_6363 + sy_6378) < 64) { (sy_6378 * 128) } else { 0 }));;
                        if ((((x_6364 + sx_6379) >= 0) && ((x_6364 + sx_6379) < 128)) && (((y_6363 + sy_6378) as f64) >= l_g_LV_5864.get((x_6364 + sx_6379)))) {
                            j_6367 = (j_6367 * 3);;
                            self.g_F_5763.r().set(i3_6366, l_g_BUF_5867.get(j_6367));;
                            self.g_F_5763.r().set((i3_6366 + 1), l_g_BUF_5867.get((j_6367 + 1)));;
                            self.g_F_5763.r().set((i3_6366 + 2), l_g_BUF_5867.get((j_6367 + 2)));;
                        }
                    } else {
                        sx_6379 = { let a_ = 0; sy_6378 = a_; a_ };;
                    }
                    y2_6382 = i64f(m::round(((((((2.0 * l_g_SHO_5792.get(x_6364)) - (self.g_S_5801.r().d[12].get() * 2.0)) - 1.0) - (y_6363 as f64)) + gu_6383) + ((sy_6378 as f64) * 1.5))));;
                    dx_6377 = ((x_6364 + i64f(m::round(wr_6387))) + (sx_6379 * 2));;
                    if (dx_6377 < 0) {
                        dx_6377 = 0;;
                    } else {
                        if (dx_6377 > 127) {
                            dx_6377 = 127;;
                        }
                    }
                    if (y2_6382 > 0) {
                        if (y2_6382 > 31) {
                            y2_6382 = 31;;
                        }
                        j_3_9233 = (((y2_6382 * 128) + dx_6377) * 3);;
                        r0_6384 = (self.g_F_5763.r().geti(j_3_9233) as f64);;
                        r1_6385 = (self.g_F_5763.r().geti((j_3_9233 + 1)) as f64);;
                        r2_6386 = (self.g_F_5763.r().geti((j_3_9233 + 2)) as f64);;
                    } else {
                        r0_6384 = z0_6376.get(0);;
                        r1_6385 = z0_6376.get(1);;
                        r2_6386 = z0_6376.get(2);;
                    }
                    k_6362 = (if (l_g_FSH_5866.geti(i_6365) != 0) { (a_6368 * 0.3) } else { (if fz_6361 { (a_6368 * 0.75) } else { a_6368 }) });;
                    { let t0 = self.g_F_5763.get(); let t1 = i3_6366; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((r0_6384 - (self.g_F_5763.r().geti(i3_6366) as f64)) * k_6362)); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5763.get(); let t5 = (i3_6366 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((r1_6385 - (self.g_F_5763.r().geti((i3_6366 + 1)) as f64)) * k_6362)); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5763.get(); let t9 = (i3_6366 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((r2_6386 - (self.g_F_5763.r().geti((i3_6366 + 2)) as f64)) * k_6362)); t8.set(t9, t11);  };
                    if (g_6380 > lim_6388) {
                        g_2_9227 = (A_6389 * (if (g_6380 > (lim_6388 * 2.6)) { 0.8 } else { 0.42 }));;
                        { let t12 = self.g_F_5763.get(); let t13 = i3_6366; let t14 = t12.geti(t13); let t15 = ((t14 as f64) + ((hi_6374.get(0) - (self.g_F_5763.r().geti(i3_6366) as f64)) * g_2_9227)); t12.set(t13, t15);  };
                        { let t16 = self.g_F_5763.get(); let t17 = (i3_6366 + 1); let t18 = t16.geti(t17); let t19 = ((t18 as f64) + ((hi_6374.get(1) - (self.g_F_5763.r().geti((i3_6366 + 1)) as f64)) * g_2_9227)); t16.set(t17, t19);  };
                        { let t20 = self.g_F_5763.get(); let t21 = (i3_6366 + 2); let t22 = t20.geti(t21); let t23 = ((t22 as f64) + ((hi_6374.get(2) - (self.g_F_5763.r().geti((i3_6366 + 2)) as f64)) * g_2_9227)); t20.set(t21, t23);  };
                    } else {
                        if (g_6380 < (-lim_6388)) {
                            g_3_9228 = (A_6389 * (if (g_6380 < ((-lim_6388) * 2.6)) { 0.42 } else { 0.2 }));;
                            { let t24 = self.g_F_5763.get(); let t25 = i3_6366; let t26 = t24.geti(t25); let t27 = ((t26 as f64) + ((lo_6375.get(0) - (self.g_F_5763.r().geti(i3_6366) as f64)) * g_3_9228)); t24.set(t25, t27);  };
                            { let t28 = self.g_F_5763.get(); let t29 = (i3_6366 + 1); let t30 = t28.geti(t29); let t31 = ((t30 as f64) + ((lo_6375.get(1) - (self.g_F_5763.r().geti((i3_6366 + 1)) as f64)) * g_3_9228)); t28.set(t29, t31);  };
                            { let t32 = self.g_F_5763.get(); let t33 = (i3_6366 + 2); let t34 = t32.geti(t33); let t35 = ((t34 as f64) + ((lo_6375.get(2) - (self.g_F_5763.r().geti((i3_6366 + 2)) as f64)) * g_3_9228)); t32.set(t33, t35);  };
                        }
                    }
                }
                x_6364 = x_6364 + 1; i_6365 = i_6365 + 1; i3_6366 = (i3_6366 + 3);;
            }
            y_6363 = y_6363 + 1;
        }
    }

    fn f_lightOn_902(&self) {
        let mut x_6390: i64 = 0;
        let mut y_6391: i64 = 0;
        let mut i_6392: i64 = 0;
        let mut l_6393: f64 = f64::NAN;
        let mut c_6394: Arr<f64> = <Arr<f64>>::u();
        let mut u_6395: f64 = f64::NAN;
        let mut v_6396: f64 = f64::NAN;
        let mut a_6397: f64 = f64::NAN;
        let mut h_6398: Ta<f32> = <Ta<f32>>::u();
        let mut cy_6399: f64 = f64::NAN;
        let mut c_3_9241: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9243: i64 = 0;
        let mut x_3_9247: i64 = 0;
        let mut i_3_9249: i64 = 0;
        let mut u_3_9251: f64 = f64::NAN;
        h_6398 = self.g_S_5801.r().h_.get();
        cy_6399 = ((45.0 - self.g_S_5801.r().d[11].get()) - (2.0 * self.g_S_5801.r().d[12].get()));
        if (self.g_sunV_5812.get() > 0.03) {
            c_6394 = self.f_mx_830(&self.g_P_5802.r().d[8].get(), &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), 0.4);;
            y_6391 = 24;;
            'l1: while (y_6391 < 63) {
                'c1: {
                    l_6393 = ((3.0 + (((y_6391 - 24) as f64) * 0.17)) + (1.6 * m::sin((((y_6391 as f64) * 2.3) + (self.g_t_5805.get() * 1.1)))));;
                    a_6397 = ((0.8 * self.g_sunV_5812.get()) * (1.0 - ((0.5 * ((y_6391 - 24) as f64)) / 40.0)));;
                    if (m::sin((((y_6391 as f64) * 1.9) - (self.g_t_5805.get() * 0.9))) < (-0.55)) {
                        break 'c1;
                    }
                    x_6390 = (-12);;
                    'l2: while (x_6390 <= 12) {
                        i_6392 = (((y_6391 * 128) + 55) + x_6390);;
                        u_6395 = (((x_6390 as f64) + (8.0 * (h_6398.get((i_6392 + 1)) - h_6398.get((i_6392 - 1))))) + ((1.0 + (2.0 * self.g_S_5801.r().d[21].get())) * m::sin((((y_6391 as f64) * 1.27) + (self.g_t_5805.get() * 1.6)))));;
                        if (m::abs(u_6395) < l_6393) {
                            self.f_wq_895_0((55 + x_6390), y_6391, &c_6394, (if (m::abs(u_6395) > (l_6393 - 1.4)) { (a_6397 * 0.5) } else { a_6397 }));
                        }
                        x_6390 = x_6390 + 1;
                    }
                }
                y_6391 = y_6391 + 1;
            }
        }
        if ((self.g_moonV_5813.get() > 0.03) && (cy_6399 < 60.0)) {
            c_3_9241 = self.f_moonC_873();;
            y_3_9243 = (-8);;
            'l3: while (y_3_9243 <= 8) {
                x_3_9247 = (-10);;
                'l4: while (x_3_9247 <= 10) {
                    'c4: {
                        i_3_9249 = ((((i64f(m::round(cy_6399)) + y_3_9243) * 128) + 56) + x_3_9247);;
                        if ((i_3_9249 > (62 * 128)) || (i_3_9249 < (28 * 128))) {
                            break 'c4;
                        }
                        u_3_9251 = (((x_3_9247 as f64) + (9.0 * (h_6398.get((i_3_9249 + 1)) - h_6398.get((i_3_9249 - 1))))) + ((0.4 + (2.4 * self.g_S_5801.r().d[21].get())) * m::sin(((((y_3_9243 as f64) + cy_6399) * 1.27) + (self.g_t_5805.get() * 1.6)))));;
                        v_6396 = ((y_3_9243 as f64) + (5.0 * (h_6398.get((i_3_9249 + 128)) - h_6398.get((i_3_9249 - 128)))));;
                        if (((u_3_9251 * u_3_9251) + (v_6396 * v_6396)) <= (((5 * 5) + 2) as f64)) {
                            self.f_wq_895_0((56 + x_3_9247), (i64f(m::round(cy_6399)) + y_3_9243), &c_3_9241, (0.74 * m::min(1.0, (self.g_moonV_5813.get() * 1.4))));
                        }
                    }
                    x_3_9247 = x_3_9247 + 1;
                }
                y_3_9243 = y_3_9243 + 1;
            }
        }
    }

    fn f_hs_829_1(&self, n_5971: i64) -> f64 {
        let mut n_2_9041: f64 = f64::NAN;
        n_2_9041 = (m::sin((((n_5971 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9041 - (i64f(m::floor(n_2_9041)) as f64));
    }

    fn f_wbar_896_0(&self, x_6309: f64, y_6310: f64, l_6311: f64, c_6312: &Arr<f64>, a_6313: f64) {
        let mut i_6314: i64 = 0;
        let mut x_2_9176: i64 = 0;
        let mut y_2_9177: i64 = 0;
        x_2_9176 = i64f(m::round(x_6309));;
        y_2_9177 = i64f(m::round(y_6310));;
        i_6314 = 0;
        'l1: while ((i_6314 as f64) < l_6311) {
            self.f_wq_895_0((x_2_9176 + i_6314), y_2_9177, &c_6312, a_6313);
            i_6314 = i_6314 + 1;
        }
    }

    fn f_wbar_896_1(&self, x_6309: f64, y_6310: f64, l_6311: i64, c_6312: &Arr<f64>, a_6313: f64) {
        let mut i_6314: i64 = 0;
        let mut x_2_9176: i64 = 0;
        let mut y_2_9177: i64 = 0;
        x_2_9176 = i64f(m::round(x_6309));;
        y_2_9177 = i64f(m::round(y_6310));;
        i_6314 = 0;
        'l1: while (i_6314 < l_6311) {
            self.f_wq_895_0((x_2_9176 + i_6314), y_2_9177, &c_6312, a_6313);
            i_6314 = i_6314 + 1;
        }
    }

    fn f_chopLines_903(&self) {
        let mut a_6400: f64 = f64::NAN;
        let mut i_6401: i64 = 0;
        let mut x_6402: f64 = f64::NAN;
        let mut y_6403: f64 = f64::NAN;
        let mut l_6404: f64 = f64::NAN;
        let mut k_6405: f64 = f64::NAN;
        let mut st_6406: f64 = f64::NAN;
        let mut c_6407: Arr<f64> = <Arr<f64>>::u();
        let mut d_6408: Arr<f64> = <Arr<f64>>::u();
        let mut u_6409: f64 = f64::NAN;
        let mut k_2_9257: f64 = f64::NAN;
        a_6400 = m::max(self.g_w_5803.r().get(2), self.g_w_5803.r().get(11));
        st_6406 = self.g_w_5803.r().get(11);
        c_6407 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_foam_5816.get(), 0.6);
        d_6408 = self.f_mx_830(&self.g_P_5802.r().d[1].get(), &self.g_ik_5815.get(), 0.3);
        if (a_6400 < 0.03) {
            return;
        }
        i_6401 = 0;;
        'l1: while (i_6401 < 46) {
            'c1: {
                if (self.f_hs_829_0(((i_6401 as f64) * 7.1)) > a_6400) {
                    break 'c1;
                }
                u_6409 = self.f_hs_829_0(((i_6401 as f64) * 1.7));;
                y_6403 = (25.0 + (37.0 * u_6409));;
                l_6404 = ((4.0 + (u_6409 * 7.0)) + ((st_6406 * 4.0) * self.f_hs_829_1((i_6401 * 3))));;
                x_6402 = (140.0 - self.f_mod_831(((self.f_hs_829_0(((i_6401 as f64) * 5.3)) * 160.0) + (self.g_S_5801.r().d[32].get() * (1.0 + (u_6409 * 1.5)))), 160.0));;
                k_6405 = self.f_sm_828_2(self.f_gust_881(x_6402), 0.2, 0.6);;
                k_2_9257 = (m::max(k_6405, (st_6406 * 0.7)) * (if ((x_6402 < 52.0) && (y_6403 > 53.0)) { 0.5 } else { 1.0 }));;
                if (k_2_9257 < 0.05) {
                    break 'c1;
                }
                y_6403 = (y_6403 + (m::sin(((self.g_S_5801.r().d[32].get() * 0.3) + (i_6401 as f64))) * (0.6 + st_6406)));;
                self.f_wbar_896_0(x_6402, y_6403, l_6404, &c_6407, (0.75 * k_2_9257));
                self.f_wbar_896_0((x_6402 + 1.0), (y_6403 + 1.0), l_6404, &d_6408, (0.35 * k_2_9257));
                if ((st_6406 > 0.2) && ((i_6401 % 2) != 0)) {
                    self.f_wbar_896_0((x_6402 + 1.0), (y_6403 - 1.0), (l_6404 * 0.6), &self.g_foam_5816.get(), (0.9 * st_6406));
                    self.f_wbar_896_1((x_6402 + 2.0), (y_6403 - 2.0), 2, &self.g_foam_5816.get(), (0.8 * st_6406));
                    self.f_wbar_896_0((x_6402 + 3.0), (y_6403 + 1.0), (l_6404 * 0.8), &d_6408, (0.4 * st_6406));
                }
            }
            i_6401 = i_6401 + 1;
        }
    }

    fn f_iceLayer_904(&self) {
        let l_g_LV_5864 = self.g_LV_5864.sl();
        let l_g_IC_5791 = self.g_IC_5791.sl();
        let l_g_CRK_5796 = self.g_CRK_5796.sl();
        let l_g_SC_5790 = self.g_SC_5790.sl();
        let mut x_6410: i64 = 0;
        let mut y_6411: i64 = 0;
        let mut i_6412: i64 = 0;
        let mut i3_6413: i64 = 0;
        let mut c_6414: Arr<f64> = <Arr<f64>>::u();
        let mut e_6415: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6416: f64 = f64::NAN;
        let mut a_6417: f64 = f64::NAN;
        let mut k_6418: Arr<f64> = <Arr<f64>>::u();
        let mut d_6419: f64 = f64::NAN;
        let mut cr_6420: Arr<f64> = <Arr<f64>>::u();
        let mut s_6421: Arr<f64> = <Arr<f64>>::u();
        if (self.g_S_5801.r().d[15].get() < 0.04) {
            return;
        }
        c_6414 = self.f_mx_830(&self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.45), &self.g_P_5802.r().d[7].get(), 0.2);
        e_6415 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.12);
        sn_6416 = self.g_S_5801.r().d[13].get();
        cr_6420 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.05);
        s_6421 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[7].get(), 0.1);
        y_6411 = 21;;
        'l1: while (y_6411 < 64) {
            x_6410 = 0;; i_6412 = (y_6411 * 128);; i3_6413 = (i_6412 * 3);;
            'l2: while (x_6410 < 128) {
                'c2: {
                    if (((y_6411 as f64) < l_g_LV_5864.get(x_6410)) || (l_g_IC_5791.get(i_6412) >= self.g_S_5801.r().d[15].get())) {
                        break 'c2;
                    }
                    d_6419 = (self.g_S_5801.r().d[15].get() - l_g_IC_5791.get(i_6412));;
                    k_6418 = c_6414.clone();;
                    a_6417 = (if (self.g_S_5801.r().d[14].get() > 0.3) { 0.55 } else { (0.4 - ((0.1 * ((y_6411 - 22) as f64)) / 41.0)) });;
                    if ((d_6419 < 0.045) && (l_g_IC_5791.get(i_6412) < 0.86)) {
                        k_6418 = e_6415.clone();;
                        a_6417 = 0.95;;
                    } else {
                        if ((l_g_CRK_5796.geti(i_6412) != 0) && (sn_6416 > 0.4)) {
                            k_6418 = cr_6420.clone();;
                            a_6417 = 0.75;;
                        } else {
                            if ((sn_6416 > 0.3) && (((l_g_SC_5790.get(i_6412) + (((y_6411 - 22) as f64) * 0.004)) + (if (((x_6410 > 30) && (x_6410 < 90)) && (y_6411 > 33)) { 0.14 } else { 0.0 })) < (sn_6416 * 0.44))) {
                                k_6418 = s_6421.clone();;
                                a_6417 = 0.92;;
                            }
                        }
                    }
                    { let t0 = self.g_F_5763.get(); let t1 = i3_6413; let t2 = t0.geti(t1); let t3 = ((t2 as f64) + ((k_6418.get(0) - (self.g_F_5763.r().geti(i3_6413) as f64)) * a_6417)); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5763.get(); let t5 = (i3_6413 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) + ((k_6418.get(1) - (self.g_F_5763.r().geti((i3_6413 + 1)) as f64)) * a_6417)); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5763.get(); let t9 = (i3_6413 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) + ((k_6418.get(2) - (self.g_F_5763.r().geti((i3_6413 + 2)) as f64)) * a_6417)); t8.set(t9, t11);  };
                }
                x_6410 = x_6410 + 1; i_6412 = i_6412 + 1; i3_6413 = (i3_6413 + 3);;
            }
            y_6411 = y_6411 + 1;
        }
    }

    fn f_fallFoot_883(&self) {
        let mut x_6227: i64 = 0;
        let mut y_6228: i64 = 0;
        let mut u_6229: f64 = f64::NAN;
        let mut fw_6230: f64 = f64::NAN;
        let mut c1_6231: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6232: Arr<f64> = <Arr<f64>>::u();
        let mut b_6233: i64 = 0;
        fw_6230 = self.g_S_5801.r().d[24].get();
        c1_6231 = self.f_mx_830(&self.g_foam_5816.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5809.get()));
        c2_6232 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_foam_5816.get(), 0.45);
        b_6233 = (31 - i64f(m::round((self.g_S_5801.r().d[12].get() * 0.4))));
        x_6227 = 7;;
        'l1: while (x_6227 < 28) {
            u_6229 = (((3.4 * (0.5 + (0.5 * fw_6230))) * (1.0 - (((x_6227 - 17).abs() as f64) / 10.5))) * (0.5 + self.f_vn_841_0(((x_6227 as f64) * 0.8), (self.g_t_5805.get() * 3.0), 23)));;
            y_6228 = 0;;
            'l2: while ((y_6228 as f64) < u_6229) {
                self.f_q_832_1(x_6227, (b_6233 - y_6228), &(if ((y_6228 as f64) > (u_6229 - 1.0)) { c2_6232.clone() } else { c1_6231.clone() }), f64::NAN);
                y_6228 = y_6228 + 1;
            }
            if (u_6229 > (0.5 + self.f_vn_841_0(((x_6227 as f64) * 0.7), (self.g_t_5805.get() * 2.0), 29))) {
                self.f_q_832_1(x_6227, (b_6233 + 1), &c2_6232, f64::NAN);
            }
            x_6227 = x_6227 + 1;
        }
    }

    fn f_stones_905(&self) {
        let l_g_SC_5790 = self.g_SC_5790.sl();
        let mut i_6422: i64 = 0;
        let mut z_6423: [f64; 4] = <[f64; 4]>::u();
        let mut x_6424: i64 = 0;
        let mut y_6425: i64 = 0;
        let mut u_6426: f64 = f64::NAN;
        let mut v_6427: f64 = f64::NAN;
        let mut c_6428: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6429: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6430: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6431: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6432: f64 = f64::NAN;
        let mut sl_6433: f64 = f64::NAN;
        let mut cov_6434: f64 = f64::NAN;
        let mut ov_6435: Arr<f64> = <Arr<f64>>::u();
        let mut n_6436: i64 = 0;
        let mut s2_6437: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6438: f64 = f64::NAN;
        let mut cl_2_9265: Arr<f64> = <Arr<f64>>::u();
        let mut cm_2_9266: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9269: i64 = 0;
        let mut x_3_9272: f64 = f64::NAN;
        let mut u_2_9273: f64 = f64::NAN;
        let mut v_2_9275: f64 = f64::NAN;
        cl_6429 = self.f_mx_830(&self.f_mx_830(&self.f_tone_869(&self.g_STL_5844, 0.05), &self.g_P_5802.r().d[11].get(), 0.08), &self.g_P_5802.r().d[8].get(), ((0.3 * (self.g_sunV_5812.get() + self.g_FL_5820.get())) + (0.15 * self.g_moonV_5813.get())));
        cm_6430 = self.f_mx_830(&self.f_tone_869(&self.g_STM_5845, 0.05), &self.g_P_5802.r().d[10].get(), 0.12);
        cd_6431 = self.f_mx_830(&self.f_tone_869(&self.g_STD_5846, f64::NAN), &self.g_P_5802.r().d[1].get(), 0.3);
        sn_6432 = self.g_S_5801.r().d[13].get();
        sl_6433 = self.g_S_5801.r().d[14].get();
        cov_6434 = self.f_sm_828_1(self.g_S_5801.r().d[12].get(), 1, 2.3);
        ov_6435 = self.f_mx_830(&self.g_P_5802.r().d[3].get(), &self.g_P_5802.r().d[1].get(), 0.35);
        s2_6437 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[7].get(), 0.3);
        wt_6438 = (0.14 * self.g_S_5801.r().d[17].get());
        cl_2_9265 = self.f_mx_830(&cl_6429, &self.g_P_5802.r().d[1].get(), wt_6438);;
        cm_2_9266 = self.f_mx_830(&cm_6430, &self.g_P_5802.r().d[1].get(), wt_6438);;
        i_6422 = 0;;
        'l1: while (i_6422 < self.g_STN_5799.len()) {
            z_6423 = self.g_STN_5799.get(i_6422);;
            n_6436 = (1 + (if (i_6422 > 2) { 1 } else { 0 }));;
            y_6425 = i64f(m::floor((z_6423[1] - z_6423[3])));;
            'l2: while ((y_6425 as f64) <= ((z_6423[1] + z_6423[3]) + (n_6436 as f64))) {
                x_6424 = i64f(m::floor((z_6423[0] - z_6423[2])));;
                'l3: while ((x_6424 as f64) <= (z_6423[0] + z_6423[2])) {
                    u_6426 = ((((x_6424 as f64) + 0.5) - z_6423[0]) / z_6423[2]);;
                    v_6427 = ((((y_6425 as f64) + 0.5) - z_6423[1]) / z_6423[3]);;
                    u_2_9273 = ((u_6426 * (1.0 + (0.1 * m::sin(((v_6427 * 3.0) + ((i_6422 * 2) as f64)))))) + (0.06 * m::sin((((i_6422 * 3) as f64) + (v_6427 * 4.0)))));;
                    c_6428 = <Arr<f64>>::u();;
                    if (((u_2_9273 * u_2_9273) + (v_6427 * v_6427)) < 1.0) {
                        c_6428 = (if (((v_6427 < (-0.45)) && (u_2_9273 < 0.55)) || (u_2_9273 < (-0.62))) { cl_2_9265.clone() } else { (if (self.f_vn_841_0(((x_6424 as f64) * 0.4), ((y_6425 as f64) * 0.7), (40 + i_6422)) > 0.62) { self.f_mx_830(&cm_2_9266, &self.g_P_5802.r().d[11].get(), 0.35) } else { self.f_mx_830(&cl_2_9265, &cm_2_9266, 0.6) }) });;
                        if ((sn_6432 > 0.05) && ((((u_2_9273 * u_2_9273) + (v_6427 * v_6427)) + (0.4 * l_g_SC_5790.get(((y_6425 * 128) + 127.min(x_6424))))) < (sn_6432 * 1.25))) {
                            c_6428 = (if (v_6427 > 0.55) { s2_6437.clone() } else { self.g_P_5802.r().d[2].get() });;
                        } else {
                            if ((sl_6433 > 0.05) && (l_g_SC_5790.get(((y_6425 * 128) + 127.min(x_6424))) < (sl_6433 * 0.62))) {
                                c_6428 = s2_6437.clone();;
                            } else {
                                if ((self.g_S_5801.r().d[16].get() > 0.05) && (self.f_hs_829_0((((x_6424 as f64) * 3.1) + ((y_6425 as f64) * 7.7))) < (self.g_S_5801.r().d[16].get() * 0.28))) {
                                    c_6428 = self.g_P_5802.r().d[2].get();;
                                }
                            }
                        }
                    } else {
                        v_2_9275 = (((((y_6425 as f64) + 0.5) - z_6423[1]) - (n_6436 as f64)) / z_6423[3]);;
                        if (((u_2_9273 * u_2_9273) + (v_2_9275 * v_2_9275)) < 1.0) {
                            c_6428 = cd_6431.clone();;
                        }
                    }
                    if c_6428.clone().some() {
                        if (cov_6434 > 0.02) {
                            c_6428 = self.f_mx_830(&c_6428, &ov_6435, (cov_6434 * 0.62));;
                        }
                        self.f_q_832_1(x_6424, y_6425, &c_6428, f64::NAN);
                    }
                    x_6424 = x_6424 + 1;
                }
                y_6425 = y_6425 + 1;
            }
            if (cov_6434 > 0.05) {
                y_2_9269 = 0;;
                'l4: while (y_2_9269 < 3) {
                    x_3_9272 = ((-(z_6423[2])) - 2.0);;
                    'l5: while (x_3_9272 < (z_6423[2] + 2.0)) {
                        if (self.f_mod_831(((((x_3_9272 * 0.7) + ((y_2_9269 * 5) as f64)) + (self.g_t_5805.get() * ((6 + y_2_9269) as f64))) + ((i_6422 * 3) as f64)), 9.0) < (3.4 * cov_6434)) {
                            self.f_q_832_0((z_6423[0] + x_3_9272), ((z_6423[1] - (z_6423[3] * 0.6)) + (((y_2_9269 as f64) * z_6423[3]) * 0.8)), &self.g_foam_5816.get(), 0.75);
                        }
                        x_3_9272 = x_3_9272 + 1.0;
                    }
                    y_2_9269 = y_2_9269 + 1;
                }
            }
            i_6422 = i_6422 + 1;
        }
    }

    fn f_lotus_906(&self) {
        let mut i_6439: i64 = 0;
        let mut z_6440: [f64; 4] = <[f64; 4]>::u();
        let mut p_6441: Arr<f64> = <Arr<f64>>::u();
        let mut k_6442: i64 = 0;
        let mut R_6443: Arr<Sym> = <Arr<Sym>>::u();
        let mut y_6444: i64 = 0;
        let mut x_6445: i64 = 0;
        let mut ch_6446: Sym = Sym(0);
        let mut K_6447: R<S31> = <R<S31>>::u();
        let mut X_6448: f64 = f64::NAN;
        let mut Y_6449: i64 = 0;
        let mut sn_6450: f64 = f64::NAN;
        let mut stm_6451: Arr<f64> = <Arr<f64>>::u();
        K_6447 = { let t0: Arr<f64> = self.f_tone_869(&Arr::<f64>::of(vec![255.0, 232.0, 236.0]), 0.22); let t1: Arr<f64> = self.f_tone_869(&Arr::<f64>::of(vec![250.0, 168.0, 192.0]), 0.18); let t2: Arr<f64> = self.f_tone_869(&Arr::<f64>::of(vec![232.0, 100.0, 144.0]), 0.14); let t3: Arr<f64> = self.f_tone_869(&Arr::<f64>::of(vec![255.0, 208.0, 96.0]), 0.2); R::new(S31 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };
        sn_6450 = self.g_S_5801.r().d[13].get();
        stm_6451 = self.f_mx_830(&self.g_P_5802.r().d[10].get(), &self.g_P_5802.r().d[11].get(), 0.4);
        if ((self.g_sunV_5812.get() + self.g_FL_5820.get()) > 0.02) {
            {  let t4 = self.f_mx_830(&K_6447.d[0].get(), &self.g_P_5802.r().d[8].get(), (0.4 * (self.g_sunV_5812.get() + self.g_FL_5820.get()))); K_6447.d[0].set(t4); };
        }
        i_6439 = 0;;
        'l1: while (i_6439 < 4) {
            z_6440 = self.g_LOT_5885.get(i_6439);;
            p_6441 = self.g_S_5801.r().pd_.r().getf(z_6440[0]);;
            k_6442 = (if ((self.g_S_5801.r().d[27].get() - z_6440[3]) > 1.4) { 2 } else { (if ((self.g_S_5801.r().d[27].get() - z_6440[3]) > 0.45) { 1 } else { 0 }) });;
            R_6443 = self.g_LSP_5886.atf(z_6440[2]).get(k_6442);;
            X_6448 = (((i64f(m::round(p_6441.get(0))) as f64) + z_6440[1]) - ((i32i(self.st.len(R_6443.get(0))) >> (1 & 31)) as f64));;
            Y_6449 = ((i64f(m::round(p_6441.get(1))) - R_6443.len()) - (if tr(z_6440[2]) { 1 } else { 0 }));;
            if (self.g_WIND_5819.get() > 0.5) {
                X_6448 = (X_6448 - (i64f(m::round((0.6 + (0.6 * m::sin(((self.g_t_5805.get() * 2.0) + (i_6439 as f64))))))) as f64));;
            }
            self.f_bar_833_0(((i64f(m::round(p_6441.get(0))) as f64) + z_6440[1]), (i64f(m::round(p_6441.get(1))) - 2), 1, 2, &stm_6451, f64::NAN);
            y_6444 = 0;;
            'l2: while (y_6444 < R_6443.len()) {
                x_6445 = 0;;
                'l3: while (x_6445 < self.st.len(R_6443.get(y_6444))) {
                    ch_6446 = self.st.char_at(R_6443.get(y_6444), (x_6445 as f64));;
                    if (ch_6446 != Sym(48)) {
                        self.f_q_832_3((X_6448 + (x_6445 as f64)), (Y_6449 + y_6444), &(if ((sn_6450 > 0.4) && (y_6444 < 2)) { self.g_P_5802.r().d[2].get() } else { K_6447.dg(ch_6446) }), f64::NAN);
                    }
                    x_6445 = x_6445 + 1;
                }
                y_6444 = y_6444 + 1;
            }
            i_6439 = i_6439 + 1;
        }
    }

    fn f_pads_907(&self) {
        let l_g_SOL_5794 = self.g_SOL_5794.sl();
        let l_g_SC_5790 = self.g_SC_5790.sl();
        let mut i_6452: i64 = 0;
        let mut p_6453: [f64; 6] = <[f64; 6]>::u();
        let mut x_6454: f64 = f64::NAN;
        let mut y_6455: f64 = f64::NAN;
        let mut a_6456: i64 = 0;
        let mut b_6457: i64 = 0;
        let mut u_6458: f64 = f64::NAN;
        let mut v_6459: f64 = f64::NAN;
        let mut g1_6460: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6461: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6462: Arr<f64> = <Arr<f64>>::u();
        let mut c_6463: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6464: f64 = f64::NAN;
        let mut k_6465: f64 = f64::NAN;
        let mut n_6466: f64 = f64::NAN;
        let mut d_6467: Arr<f64> = <Arr<f64>>::u();
        let mut g1_2_9287: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9290: f64 = f64::NAN;
        let mut x_2_9292: i64 = 0;
        let mut y_2_9294: i64 = 0;
        let mut v_2_9298: f64 = f64::NAN;
        g1_6460 = self.f_mx_830(&self.g_P_5802.r().d[11].get(), &Arr::<f64>::of(vec![110.0, 214.0, 150.0]), 0.3);
        sn_6464 = self.g_S_5801.r().d[13].get();
        k_6465 = (1.0 - m::min(1.0, (self.g_S_5801.r().d[15].get() * 1.4)));
        g1_2_9287 = self.f_mx_830(&self.f_tone_869(&g1_6460, 0.3), &self.g_P_5802.r().d[8].get(), (0.16 * self.g_sunV_5812.get()));;
        g2_6461 = self.f_mx_830(&self.g_P_5802.r().d[10].get(), &self.g_P_5802.r().d[1].get(), 0.25);;
        g3_6462 = self.f_mx_830(&g1_2_9287, &g2_6461, 0.45);;
        d_6467 = self.f_mx_830(&g2_6461, &self.g_ik_5815.get(), 0.35);;
        i_6452 = 0;;
        'l1: while (i_6452 < self.g_PADS_5884.len()) {
            p_6453 = self.g_PADS_5884.get(i_6452);;
            n_6466 = (((i64f(m::round(p_6453[1])) * 128) as f64) + p_6453[0]);;
            u_6458 = (if (l_g_SOL_5794.getif(n_6466) != 0) { 0.0 } else { self.g_S_5801.r().h_.r().getf(n_6466) });;
            x_6454 = (p_6453[0] + (((m::sin(((self.g_t_5805.get() * 0.35) + p_6453[4])) * (0.6 + (2.0 * self.g_S_5801.r().d[21].get()))) - (1.5 * self.g_S_5801.r().d[22].get())) * k_6465));;
            y_6455 = ((p_6453[1] - (self.g_S_5801.r().d[12].get() * 0.5)) + ((self.f_clamp_826_0((u_6458 * 1.6), (-1), 1) + ((m::sin(((self.g_t_5805.get() * 0.8) + p_6453[4])) * self.g_S_5801.r().d[21].get()) * 0.9)) * k_6465));;
            self.g_S_5801.r().pd_.r().at(i_6452).set(0, x_6454);;
            self.g_S_5801.r().pd_.r().at(i_6452).set(1, y_6455);;
            x_2_9292 = i64f(m::round(x_6454));;
            y_2_9294 = i64f(m::round(y_6455));;
            b_6457 = (-3);;
            'l2: while (b_6457 <= 4) {
                a_6456 = (-9);;
                'l3: while (a_6456 <= 9) {
                    'c3: {
                        u_2_9290 = (((a_6456 as f64) + 0.01) / p_6453[2]);;
                        v_6459 = ((b_6457 as f64) / p_6453[3]);;
                        if (((u_2_9290 * u_2_9290) + (v_6459 * v_6459)) > 1.0) {
                            v_2_9298 = (((b_6457 - 1) as f64) / p_6453[3]);;
                            if ((b_6457 > 0) && (((u_2_9290 * u_2_9290) + (v_2_9298 * v_2_9298)) <= 1.0)) {
                                self.f_wq_895_0((x_2_9292 + a_6456), (y_2_9294 + b_6457), &d_6467, (0.6 * k_6465));
                            }
                            break 'c3;
                        }
                        u_2_9290 = (u_2_9290 * p_6453[5]);;
                        if ((u_2_9290 > 0.05) && (m::abs((v_6459 - 0.1)) < (u_2_9290 * 0.55))) {
                            break 'c3;
                        }
                        c_6463 = (if (v_6459 > 0.6) { g2_6461.clone() } else { (if ((m::abs((m::abs(u_2_9290) - (m::abs(v_6459) * 1.1))) < 0.12) && (b_6457 != 0)) { g3_6462.clone() } else { g1_2_9287.clone() }) });;
                        if ((sn_6464 > 0.05) && (l_g_SC_5790.get((((y_2_9294 + b_6457) * 128) + self.f_clamp_826_3((x_2_9292 + a_6456), 0, 127))) < (sn_6464 * 0.95))) {
                            c_6463 = self.g_P_5802.r().d[2].get();;
                        } else {
                            if ((self.g_S_5801.r().d[14].get() > 0.05) && (self.f_hs_829_0(((((a_6456 as f64) * 3.1) + ((b_6457 * 7) as f64)) + (i_6452 as f64))) < (self.g_S_5801.r().d[14].get() * 0.5))) {
                                c_6463 = self.f_mx_830(&self.g_P_5802.r().d[2].get(), &self.g_P_5802.r().d[3].get(), 0.25);;
                            } else {
                                if ((self.g_S_5801.r().d[16].get() > 0.05) && (self.f_hs_829_0(((((a_6456 as f64) * 5.1) + ((b_6457 * 3) as f64)) + (i_6452 as f64))) < (self.g_S_5801.r().d[16].get() * 0.3))) {
                                    c_6463 = self.g_P_5802.r().d[2].get();;
                                }
                            }
                        }
                        if (((self.g_S_5801.r().d[14].get() > 0.5) && (((u_2_9290 * u_2_9290) + (v_6459 * v_6459)) > 0.66)) && (v_6459 < 0.3)) {
                            c_6463 = self.g_P_5802.r().d[2].get();;
                        }
                        if ((y_2_9294 + b_6457) < 64) {
                            self.f_q_832_1((x_2_9292 + a_6456), (y_2_9294 + b_6457), &c_6463, f64::NAN);
                        }
                    }
                    a_6456 = a_6456 + 1;
                }
                b_6457 = b_6457 + 1;
            }
            i_6452 = i_6452 + 1;
        }
        self.f_lotus_906();
    }

    fn f_live_940(&self, id_6739: Sym, qn_6740: f64) -> bool {
        return ((qn_6740 > 0.01) || (self.g_S_5801.r().LV_.r().get((id_6739.0 as f64)) >= (self.g_S_5801.r().d[4].get() - 1.0)));
    }

    fn f_drops_939_0(&self, id_6733: Sym, i_6734: i64, lap_6735: f64, qn_6736: f64) -> f64 {
        let mut a_6737: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6738: Arr<f64> = <Arr<f64>>::u();
        a_6737 = { let t0 = self.g_S_5801.r().DF_.r().get((id_6733.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_S_5801.r().DF_.get()); let t2 = id_6733; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6738 = a_6737.get(i_6734);
        if !e_6738.clone().some() {
            e_6738 = { let t4 = i_6734; let t5 = Arr::<f64>::of(vec![lap_6735, { let t6 = self.g_S_5801.r().d[48].get(); if tr(t6) { ((self.f_hs_829_0((((i_6734 as f64) * 5.3) + 2.0)) < qn_6736) as i64 as f64) } else { t6 } }]); a_6737.set(t4, t5.clone()); t5 };;
        } else {
            if !same(e_6738.get(0), lap_6735) {
                e_6738.set(0, lap_6735);;
                {  let t7 = ((self.f_hs_829_0(((((i_6734 as f64) * 5.3) + 2.0) + (lap_6735 * 0.7))) < qn_6736) as i64 as f64); e_6738.set(1, t7); };
            }
        }
        if tr(e_6738.get(1)) {
            self.g_S_5801.r().LV_.r().set((id_6733.0 as f64), self.g_S_5801.r().d[4].get());;
        }
        return e_6738.get(1);
    }

    fn f_leaf_929(&self, x_6597: f64, y_6598: f64, i_6599: i64, a_6600: f64) {
        let mut c_6601: Arr<f64> = <Arr<f64>>::u();
        let mut f_6602: i64 = 0;
        c_6601 = self.f_tone_869(&(if ((i_6599 % 4) == 1) { Arr::<f64>::of(vec![250.0, 176.0, 196.0]) } else { (if ((i_6599 % 3) != 0) { Arr::<f64>::of(vec![250.0, 206.0, 92.0]) } else { Arr::<f64>::of(vec![240.0, 148.0, 76.0]) }) }), 0.12);
        f_6602 = (i32i(i64f(m::floor(a_6600))) & i32i(3));
        if (f_6602 == 0) {
            self.f_bar_833_3(x_6597, y_6598, 3, 1, &c_6601, f64::NAN);
        } else {
            if (f_6602 == 1) {
                self.f_q_832_0(x_6597, y_6598, &c_6601, f64::NAN);
                self.f_q_832_0((x_6597 + 1.0), (y_6598 + 1.0), &c_6601, f64::NAN);
                self.f_q_832_0((x_6597 + 1.0), y_6598, &c_6601, f64::NAN);
            } else {
                if (f_6602 == 2) {
                    self.f_bar_833_3(x_6597, y_6598, 1, 2, &c_6601, f64::NAN);
                } else {
                    self.f_q_832_0((x_6597 + 1.0), y_6598, &c_6601, f64::NAN);
                    self.f_q_832_0(x_6597, (y_6598 + 1.0), &c_6601, f64::NAN);
                    self.f_q_832_0(x_6597, y_6598, &c_6601, f64::NAN);
                }
            }
        }
    }

    fn f_leaves_930(&self) {
        let mut a_6603: f64 = f64::NAN;
        let mut i_6604: i64 = 0;
        let mut x_6605: f64 = f64::NAN;
        let mut y_6606: f64 = f64::NAN;
        let mut u_6607: f64 = f64::NAN;
        let mut l_6608: i64 = 0;
        let mut qn_6609: f64 = f64::NAN;
        let mut i_3_9360: i64 = 0;
        let mut x_3_9362: f64 = f64::NAN;
        let mut y_3_9364: f64 = f64::NAN;
        a_6603 = self.g_S_5801.r().d[18].get();
        if (a_6603 > 0.05) {
            i_6604 = 0;;
            'l1: while (i_6604 < 11) {
                'c1: {
                    if (self.f_hs_829_0(((i_6604 as f64) * 4.7)) > a_6603) {
                        break 'c1;
                    }
                    x_6605 = (134.0 - self.f_mod_831(((self.f_hs_829_0(((i_6604 as f64) * 2.9)) * 144.0) + (self.g_S_5801.r().d[33].get() * (0.8 + (0.5 * self.f_hs_829_1(i_6604))))), 144.0));;
                    y_6606 = (33.0 + (((i_6604 as f64) * 5.7) % 26.0));;
                    if !self.f_wet1_894(x_6605, y_6606) {
                        break 'c1;
                    }
                    self.f_bar_833_3(x_6605, y_6606, 3, 1, &self.f_tone_869(&(if ((i_6604 % 3) != 0) { Arr::<f64>::of(vec![250.0, 206.0, 92.0]) } else { Arr::<f64>::of(vec![240.0, 148.0, 76.0]) }), 0.12), f64::NAN);
                    self.f_q_832_0((x_6605 + 1.0), (y_6606 - 1.0), &self.f_tone_869(&(if ((i_6604 % 3) != 0) { Arr::<f64>::of(vec![220.0, 164.0, 80.0]) } else { Arr::<f64>::of(vec![212.0, 112.0, 72.0]) }), 0.1), f64::NAN);
                }
                i_6604 = i_6604 + 1;
            }
        }
        qn_6609 = (if (self.g_pg_5807.get() == 2.0) { 1.0 } else { (if (self.g_pg_5807.get() == 11.0) { 0.7 } else { (if (self.g_pg_5807.get() == 3.0) { 0.25 } else { 0.0 }) }) });;
        if (self.g_S_5801.r().d[2].get() < 1.5) {
            qn_6609 = 0.0;;
        }
        if !self.f_live_940(Sym(154), qn_6609) {
            return;
        }
        i_3_9360 = 0;;
        'l2: while (i_3_9360 < 26) {
            'c2: {
                u_6607 = ((self.g_S_5801.r().d[34].get() * (0.3 + (0.03 * ((i_3_9360 % 5) as f64)))) + ((i_3_9360 as f64) * 0.618));;
                l_6608 = i64f(m::floor(u_6607));;
                if !tr(self.f_drops_939_0(Sym(154), i_3_9360, (l_6608 as f64), qn_6609)) {
                    break 'c2;
                }
                u_6607 = (u_6607 - (l_6608 as f64));;
                x_3_9362 = (134.0 - (u_6607 * 150.0));;
                y_3_9364 = (((6.0 + (self.f_hs_829_0((((i_3_9360 * 3) as f64) + ((l_6608 as f64) * 1.7))) * 30.0)) + ((16.0 * u_6607) * u_6607)) + (3.0 * m::sin(((u_6607 * 14.0) + (i_3_9360 as f64)))));;
                if (y_3_9364 < 60.0) {
                    self.f_leaf_929(x_3_9362, y_3_9364, i_3_9360, ((u_6607 * 22.0) + (i_3_9360 as f64)));
                }
            }
            i_3_9360 = i_3_9360 + 1;
        }
    }

    fn f_splashes_927(&self) {
        let mut i_6589: i64 = 0;
        let mut p_6590: Arr<f64> = <Arr<f64>>::u();
        let mut j_6591: i64 = 0;
        let mut u_6592: f64 = f64::NAN;
        let mut h_6593: f64 = f64::NAN;
        let mut x_6594: f64 = f64::NAN;
        let mut k_6595: f64 = f64::NAN;
        i_6589 = 0;;
        'l1: while (i_6589 < self.g_S_5801.r().sp_.r().len()) {
            'c1: {
                p_6590 = self.g_S_5801.r().sp_.r().get(i_6589);;
                {  let t0 = p_6590.get(2); let t1 = (t0 + self.g_dt_5806.get()); p_6590.set(2, t1);  };
                if (p_6590.get(2) > 0.95) {
                    let _ = self.g_S_5801.r().sp_.r().splice(({ let o_ = i_6589; i_6589 = o_ - 1; o_ } as f64), 1.0, vec![]);
                    break 'c1;
                }
                u_6592 = p_6590.get(2);;
                j_6591 = (-4);;
                'l2: while (j_6591 <= 4) {
                    k_6595 = p_6590.get(3);;
                    h_6593 = ((((k_6595 * ((9.0 - ((j_6591.abs() as f64) * 1.3)) + (5.0 * (self.f_hs_829_0((((j_6591 as f64) * 3.1) + (i64f(m::floor(p_6590.get(0))) as f64))) - 0.5)))) * 3.4) * u_6592) * (1.02 - u_6592));;
                    x_6594 = (p_6590.get(0) + (((j_6591 as f64) * k_6595) * (0.8 + (u_6592 * 1.9))));;
                    if (h_6593 > 1.5) {
                        self.f_ln_834((x_6594 - ((j_6591 as f64) * 0.3)), (p_6590.get(1) - (h_6593 * 0.35)), x_6594, (p_6590.get(1) - h_6593), &self.g_foam_5816.get(), f64::NAN);
                        if ((j_6591 % 2) == 0) {
                            self.f_q_832_0((x_6594 + ((if (j_6591 > 0) { 1 } else { (-1) }) as f64)), ((p_6590.get(1) - h_6593) - 2.0), &self.g_foam_5816.get(), 0.8);
                        }
                    }
                    j_6591 = j_6591 + 1;
                }
                if (u_6592 < 0.5) {
                    self.f_wbar_896_1((p_6590.get(0) - (5.0 * p_6590.get(3))), p_6590.get(1), i64f(m::round((10.0 * p_6590.get(3)))), &self.g_foam_5816.get(), 0.9);
                }
            }
            i_6589 = i_6589 + 1;
        }
    }

    fn f_shade_937(&self, x_6726: i64, y_6727: i64) -> f64 {
        return self.f_sm_828_0(((m::abs((self.f_mod_831(((((x_6726 as f64) + (((y_6727 - 32) as f64) * 0.7)) - self.g_S_5801.r().d[49].get()) + 70.0), 140.0) - 70.0)) + (5.0 * m::sin((((y_6727 as f64) * 0.3) + ((x_6726 as f64) * 0.05))))) - 30.0), 0, 7);
    }

    fn f_cloudShade_938(&self) {
        let mut a_6728: f64 = f64::NAN;
        let mut x_6729: i64 = 0;
        let mut y_6730: i64 = 0;
        let mut v_6731: f64 = f64::NAN;
        let mut n_6732: i64 = 0;
        a_6728 = (self.g_w_5803.r().get(1) * (((0.27 * self.g_wd_5809.get()) + (0.3 * self.g_wn_5811.get())) + (0.26 * self.g_wu_5810.get())));
        if (a_6728 < 0.02) {
            return;
        }
        y_6730 = 21;;
        'l1: while (y_6730 < 64) {
            x_6729 = 0;;
            'l2: while (x_6729 < 128) {
                'c2: {
                    v_6731 = (self.f_shade_937(x_6729, y_6730) * a_6728);;
                    if (v_6731 < 0.01) {
                        break 'c2;
                    }
                    n_6732 = (((y_6730 * 128) + x_6729) * 3);;
                    { let t0 = self.g_F_5763.get(); let t1 = n_6732; let t2 = t0.geti(t1); let t3 = ((t2 as f64) * (1.0 - (v_6731 * 1.1))); t0.set(t1, t3);  };
                    { let t4 = self.g_F_5763.get(); let t5 = (n_6732 + 1); let t6 = t4.geti(t5); let t7 = ((t6 as f64) * (1.0 - v_6731)); t4.set(t5, t7);  };
                    { let t8 = self.g_F_5763.get(); let t9 = (n_6732 + 2); let t10 = t8.geti(t9); let t11 = ((t10 as f64) * (1.0 - (v_6731 * 0.66))); t8.set(t9, t11);  };
                    { let t12 = self.g_F_5763.get(); let t13 = (n_6732 + 3); let t14 = t12.geti(t13); let t15 = ((t14 as f64) * (1.0 - (v_6731 * 1.1))); t12.set(t13, t15);  };
                    { let t16 = self.g_F_5763.get(); let t17 = (n_6732 + 4); let t18 = t16.geti(t17); let t19 = ((t18 as f64) * (1.0 - v_6731)); t16.set(t17, t19);  };
                    { let t20 = self.g_F_5763.get(); let t21 = (n_6732 + 5); let t22 = t20.geti(t21); let t23 = ((t22 as f64) * (1.0 - (v_6731 * 0.66))); t20.set(t21, t23);  };
                }
                x_6729 = (x_6729 + 2);;
            }
            y_6730 = y_6730 + 1;
        }
    }

    fn f_glo_839_2(&self, cx_6017: f64, cy_6018: f64, r_6019: f64, c_6020: [f64; 3], a_6021: f64) {
        let mut g_6022: Ta<f32> = <Ta<f32>>::u();
        let mut n_6023: f64 = f64::NAN;
        let mut x_6024: f64 = f64::NAN;
        let mut y_6025: f64 = f64::NAN;
        let mut d_6026: f64 = f64::NAN;
        let mut i_6027: f64 = f64::NAN;
        let mut cx_2_9059: i64 = 0;
        let mut cy_2_9060: i64 = 0;
        let mut y_3_9062: f64 = f64::NAN;
        let mut x_3_9064: f64 = f64::NAN;
        let mut d_3_9066: f64 = f64::NAN;
        cx_2_9059 = i64f(m::round(cx_6017));;
        cy_2_9060 = i64f(m::round(cy_6018));;
        g_6022 = self.g_GM_5775.get(r_6019);
        n_6023 = ((2.0 * r_6019) + 1.0);
        if (a_6021 <= 0.01) {
            return;
        }
        if !g_6022.clone().some() {
            g_6022 = { let t0 = r_6019; let t1 = Ta::<f32>::new((n_6023 * n_6023)); self.g_GM_5775.set(t0, t1.clone()); t1 };;
            y_6025 = (-r_6019);;
            'l1: while (y_6025 <= r_6019) {
                x_6024 = (-r_6019);;
                'l2: while (x_6024 <= r_6019) {
                    d_6026 = m::max(0.0, (1.0 - (m::sqrt(((x_6024 * x_6024) + (y_6025 * y_6025))) / r_6019)));;
                    g_6022.setf(((((y_6025 + r_6019) * n_6023) + x_6024) + r_6019), ((d_6026 * d_6026) * (1.6 - (0.6 * d_6026))));;
                    x_6024 = x_6024 + 1.0;
                }
                y_6025 = y_6025 + 1.0;
            }
        }
        y_3_9062 = m::max(0.0, ((cy_2_9060 as f64) - r_6019));;
        'l3: while (y_3_9062 <= m::min(((64 - 1) as f64), ((cy_2_9060 as f64) + r_6019))) {
            x_3_9064 = m::max(0.0, ((cx_2_9059 as f64) - r_6019));;
            'l4: while (x_3_9064 <= m::min(((128 - 1) as f64), ((cx_2_9059 as f64) + r_6019))) {
                'c4: {
                    d_3_9066 = (g_6022.getf(((((((y_3_9062 - (cy_2_9060 as f64)) + r_6019) * n_6023) + x_3_9064) - (cx_2_9059 as f64)) + r_6019)) * a_6021);;
                    if !tr(d_3_9066) {
                        break 'c4;
                    }
                    i_6027 = (((y_3_9062 * 128.0) + x_3_9064) * 3.0);;
                    { let t2 = self.g_F_5763.get(); let t3 = i_6027; let t4 = t2.getif(t3); let t5 = ((t4 as f64) + ((c_6020[0] * d_3_9066) * (1.0 - ((self.g_F_5763.r().getif(i_6027) as f64) / 255.0)))); t2.setf(t3, t5);  };
                    { let t6 = self.g_F_5763.get(); let t7 = (i_6027 + 1.0); let t8 = t6.getif(t7); let t9 = ((t8 as f64) + ((c_6020[1] * d_3_9066) * (1.0 - ((self.g_F_5763.r().getif((i_6027 + 1.0)) as f64) / 255.0)))); t6.setf(t7, t9);  };
                    { let t10 = self.g_F_5763.get(); let t11 = (i_6027 + 2.0); let t12 = t10.getif(t11); let t13 = ((t12 as f64) + ((c_6020[2] * d_3_9066) * (1.0 - ((self.g_F_5763.r().getif((i_6027 + 2.0)) as f64) / 255.0)))); t10.setf(t11, t13);  };
                }
                x_3_9064 = x_3_9064 + 1.0;
            }
            y_3_9062 = y_3_9062 + 1.0;
        }
    }

    fn f_streaks_941(&self, id_6741: Sym, n_6742: i64, qn_6743: f64, v0_6744: i64, v1_6745: i64, sl_6746: f64, len_6747: i64, pale_6748: &Arr<f64>, dk_6749: &Arr<f64>, a0_6750: f64, a1_6751: f64) {
        let mut i_6752: i64 = 0;
        let mut v_6753: i64 = 0;
        let mut u_6754: f64 = f64::NAN;
        let mut l_6755: i64 = 0;
        let mut y_6756: i64 = 0;
        let mut x_6757: i64 = 0;
        let mut j_6758: i64 = 0;
        if !self.f_live_940(id_6741, qn_6743) {
            return;
        }
        i_6752 = 0;;
        'l1: while (i_6752 < n_6742) {
            'c1: {
                v_6753 = (if ((i_6752 % 3) != 0) { v0_6744 } else { v1_6745 });;
                u_6754 = (((self.g_t_5805.get() * (v_6753 as f64)) / 90.0) + (((i_6752 as f64) * 0.618034) % 1.0));;
                l_6755 = i64f(m::floor(u_6754));;
                if !tr(self.f_drops_939_0(id_6741, i_6752, (l_6755 as f64), qn_6743)) {
                    break 'c1;
                }
                y_6756 = (i64f(m::floor(((u_6754 - (l_6755 as f64)) * 90.0))) - 15);;
                x_6757 = i64f(m::floor(((self.f_hs_829_0((((i_6752 as f64) * 1.9) + ((l_6755 as f64) * 3.7))) * (128.0 + (sl_6746 * 78.0))) - (((y_6756 + 15) as f64) * sl_6746))));;
                if (y_6756 > (60 - ((i_6752 * 7) % 18))) {
                    break 'c1;
                }
                j_6758 = 0;;
                'l2: while (j_6758 < (len_6747 - (if ((i_6752 % 3) != 0) { 0 } else { 3 }))) {
                    self.f_q_832_1((x_6757 - i64f(m::floor(((j_6758 as f64) * sl_6746)))), (y_6756 + j_6758), &(if ((i_6752 % 3) != 0) { pale_6748.clone() } else { dk_6749.clone() }), (if ((i_6752 % 3) != 0) { a0_6750 } else { a1_6751 }));
                    j_6758 = j_6758 + 1;
                }
            }
            i_6752 = i_6752 + 1;
        }
    }

    fn f_roofY_943(&self, x_6761: f64) -> i64 {
        return (if ((x_6761 > 63.0) && (x_6761 < 109.0)) { (if ((x_6761 < 71.0) || (x_6761 > 101.0)) { 7 } else { 4 }) } else { 0 });
    }

    fn f_hail_944(&self, pale_6762: &Arr<f64>) {
        let mut i_6763: i64 = 0;
        let mut u_6764: f64 = f64::NAN;
        let mut l_6765: i64 = 0;
        let mut x_6766: f64 = f64::NAN;
        let mut v_6768: f64 = f64::NAN;
        let mut a_6769: f64 = f64::NAN;
        let mut j_6770: [f64; 4] = <[f64; 4]>::u();
        let mut gy_6771: f64 = f64::NAN;
        let mut u_2_9446: f64 = f64::NAN;
        let mut j_3_9452: f64 = f64::NAN;
        i_6763 = 0;;
        'l1: while (i_6763 < 50) {
            'c1: {
                u_6764 = ((self.g_t_5805.get() * (0.95 + (((i_6763 % 5) as f64) * 0.06))) + (((i_6763 as f64) * 0.618034) % 1.0));;
                l_6765 = i64f(m::floor(u_6764));;
                if !tr(self.f_drops_939_0(Sym(157), i_6763, (l_6765 as f64), self.g_r_5804.r().get(7))) {
                    break 'c1;
                }
                u_6764 = (u_6764 - (l_6765 as f64));;
                x_6766 = (self.f_hs_829_0((((i_6763 as f64) * 1.9) + ((l_6765 as f64) * 3.7))) * 134.0);;
                gy_6771 = { let t0 = ({ let t1 = (i_6763 % 2); if (t1 != 0) { self.f_roofY_943((x_6766 - 5.0)) } else { t1 } } as f64); if tr(t0) { t0 } else { (27.0 + (self.f_hs_829_0((((i_6763 as f64) * 2.3) + (l_6765 as f64))) * 34.0)) } };;
                if ((i_6763 % 5) == 0) {
                    j_6770 = self.g_STN_5799.get((2 + ((i_6763 + l_6765) % 4)));;
                    x_6766 = (j_6770[0] + 5.0);;
                    gy_6771 = j_6770[1];;
                }
                v_6768 = 0.62;;
                if (u_6764 < v_6768) {
                    a_6769 = (-4.0 + (((gy_6771 + 4.0) * u_6764) / v_6768));;
                    j_3_9452 = (x_6766 - ((5.0 * u_6764) / v_6768));;
                } else {
                    if (((gy_6771 > 26.0) && ((i_6763 % 5) != 0)) && self.f_wet1_894((x_6766 - 5.0), gy_6771)) {
                        if (u_6764 < 0.76) {
                            self.f_wbar_896_1((x_6766 - 6.0), gy_6771, 3, &self.g_foam_5816.get(), 0.8);
                            self.f_q_832_0((x_6766 - 5.0), (gy_6771 - 2.0), &self.g_foam_5816.get(), f64::NAN);
                            self.f_q_832_0((x_6766 - 7.0), (gy_6771 - 1.0), &self.g_foam_5816.get(), f64::NAN);
                            self.f_q_832_0((x_6766 - 3.0), (gy_6771 - 1.0), &self.g_foam_5816.get(), f64::NAN);
                        }
                        break 'c1;
                    }
                    u_2_9446 = ((u_6764 - v_6768) / (1.0 - v_6768));;
                    a_6769 = (gy_6771 - (((24.0 * u_2_9446) * (1.0 - u_2_9446)) * (0.6 + (0.6 * self.f_hs_829_1(i_6763)))));;
                    j_3_9452 = ((x_6766 - 5.0) + (((self.f_hs_829_1(((i_6763 * 3) + l_6765)) - 0.6) * 9.0) * u_2_9446));;
                }
                self.f_bar_833_3(j_3_9452, a_6769, 2, 2, &pale_6762, f64::NAN);
            }
            i_6763 = i_6763 + 1;
        }
    }

    fn f_sleet_945(&self, pale_6772: &Arr<f64>) {
        let mut i_6773: i64 = 0;
        let mut u_6774: f64 = f64::NAN;
        let mut l_6775: i64 = 0;
        let mut x_6776: i64 = 0;
        let mut y_6777: i64 = 0;
        let mut v_6778: i64 = 0;
        let mut j_6779: i64 = 0;
        i_6773 = 0;;
        'l1: while (i_6773 < 72) {
            'c1: {
                v_6778 = (if ((i_6773 % 2) != 0) { 40 } else { 54 });;
                u_6774 = (((self.g_t_5805.get() * (v_6778 as f64)) / 84.0) + (((i_6773 as f64) * 0.618034) % 1.0));;
                l_6775 = i64f(m::floor(u_6774));;
                if !tr(self.f_drops_939_0(Sym(158), i_6773, (l_6775 as f64), self.g_r_5804.r().get(8))) {
                    break 'c1;
                }
                y_6777 = (i64f(m::floor(((u_6774 - (l_6775 as f64)) * 84.0))) - 10);;
                x_6776 = i64f(m::floor(((self.f_hs_829_0((((i_6773 as f64) * 1.9) + ((l_6775 as f64) * 3.7))) * 160.0) - (((y_6777 + 10) as f64) * 0.42))));;
                if (y_6777 > (60 - ((i_6773 * 7) % 18))) {
                    break 'c1;
                }
                if ((i_6773 % 2) != 0) {
                    self.f_q_832_1(x_6776, y_6777, &pale_6772, 0.9);
                    self.f_q_832_1((x_6776 + 1), y_6777, &pale_6772, 0.9);
                    self.f_q_832_1(x_6776, (y_6777 + 1), &pale_6772, 0.7);
                } else {
                    j_6779 = 0;;
                    'l2: while (j_6779 < 4) {
                        self.f_q_832_1((x_6776 - i64f(m::floor(((j_6779 as f64) * 0.5)))), (y_6777 + j_6779), &pale_6772, 0.55);
                        j_6779 = j_6779 + 1;
                    }
                }
            }
            i_6773 = i_6773 + 1;
        }
    }

    fn f_flakes_946(&self, pale_6780: &Arr<f64>) {
        let mut i_6781: i64 = 0;
        let mut u_6782: f64 = f64::NAN;
        let mut l_6783: i64 = 0;
        let mut x_6784: f64 = f64::NAN;
        let mut y_6785: f64 = f64::NAN;
        let mut v_6786: f64 = f64::NAN;
        i_6781 = 0;;
        'l1: while (i_6781 < 74) {
            'c1: {
                v_6786 = (6.5 + ((i_6781 % 6) as f64));;
                u_6782 = (((self.g_t_5805.get() * v_6786) / 74.0) + (((i_6781 as f64) * 0.7549) % 1.0));;
                l_6783 = i64f(m::floor(u_6782));;
                if !tr(self.f_drops_939_0(Sym(135), i_6781, (l_6783 as f64), self.g_r_5804.r().get(9))) {
                    break 'c1;
                }
                y_6785 = (((u_6782 - (l_6783 as f64)) * 74.0) - 4.0);;
                x_6784 = ((((self.f_hs_829_0((((i_6781 as f64) * 1.9) + ((l_6783 as f64) * 3.7))) * 134.0) - 2.0) + (m::sin(((self.g_t_5805.get() * 0.7) + (i_6781 as f64))) * 2.4)) - (y_6785 * 0.08));;
                if (y_6785 > ((60 - ((i_6781 * 7) % 18)) as f64)) {
                    break 'c1;
                }
                if ((i_6781 % 5) < 2) {
                    self.f_bar_833_3(x_6784, y_6785, 2, 2, &pale_6780, f64::NAN);
                } else {
                    self.f_q_832_0(x_6784, y_6785, &pale_6780, 0.95);
                }
            }
            i_6781 = i_6781 + 1;
        }
    }

    fn f_weather_942(&self) {
        let mut pale_6759: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6760: Arr<f64> = <Arr<f64>>::u();
        pale_6759 = self.f_mx_830(&self.g_foam_5816.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5809.get()));
        dk_6760 = self.f_mx_830(&self.g_P_5802.r().d[0].get(), &self.g_ik_5815.get(), 0.35);
        self.f_streaks_941(Sym(133), 66, self.g_r_5804.r().get(5), 66, 56, 0.28, 8, &pale_6759, &dk_6760, 0.6, 0.45);
        self.f_streaks_941(Sym(155), 124, self.g_r_5804.r().get(6), 108, 88, 0.0, 14, &pale_6759, &dk_6760, 0.5, 0.3);
        self.f_streaks_941(Sym(156), 104, self.g_r_5804.r().get(11), 96, 80, 0.92, 9, &pale_6759, &dk_6760, 0.56, 0.42);
        if self.f_live_940(Sym(157), self.g_r_5804.r().get(7)) {
            self.f_hail_944(&pale_6759);
        }
        if self.f_live_940(Sym(158), self.g_r_5804.r().get(8)) {
            self.f_sleet_945(&pale_6759);
        }
        if self.f_live_940(Sym(135), self.g_r_5804.r().get(9)) {
            self.f_flakes_946(&pale_6759);
        }
    }

    fn f_anon_955(&self, c_6822: &R<S9>, o_6823: &R<S0>) {
        let mut ff_6824: f64 = f64::NAN;
        let mut fc_6825: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6826: f64 = f64::NAN;
        let mut i_6827: f64 = f64::NAN;
        let mut k_6828: i64 = 0;
        let mut i_3_9486: i64 = 0;
        let mut i_4_9487: i64 = 0;
        self.f_begin_952(&c_6822, &o_6823);
        ff_6824 = self.g_w_5803.r().get(4);
        fc_6825 = self.f_mx_830(&self.g_P_5802.r().d[4].get(), &self.g_P_5802.r().d[5].get(), 0.5);
        hz_6826 = ((self.g_r_5804.r().get(6) * 0.24) + (self.g_r_5804.r().get(5) * 0.05));
        self.f_sky_872();
        self.f_land_880();
        self.f_fall0_882();
        self.f_trunk_887();
        self.f_willow_888(0);
        self.f_veil_936(6, 34, ((0.42 * ff_6824) + hz_6826), &fc_6825);
        self.f_mist_932(0, 1);
        self.f_pavilion_890();
        self.f_veil_936(10, 34, (0.16 * ff_6824), &fc_6825);
        self.f_spouts_892();
        self.f_slide_893();
        self.f_simulate_899();
        self.f_koiAll_923();
        self.f_breakers_928();
        self.f_bottom_900();
        self.f_great_931();
        self.f_shadows_924();
        k_6828 = 0;;
        'l1: while (k_6828 < 5) {
            i_6827 = vg(&([1.0, 4.0, 3.0, 2.0, 0.0]), k_6828);;
            if (self.g_S_5801.r().K_.r().atf(i_6827).lp_.get() < 0.0) {
                self.f_drawKoi_933(&self.g_S_5801.r().K_.r().getf(i_6827), i_6827);
            }
            k_6828 = k_6828 + 1;
        }
        self.f_surface_901();
        self.f_lightOn_902();
        self.f_chopLines_903();
        self.f_iceLayer_904();
        self.f_fallFoot_883();
        self.f_stones_905();
        self.f_pads_907();
        self.f_leaves_930();
        i_3_9486 = 0;;
        'l2: while (i_3_9486 < 4) {
            if (self.g_S_5801.r().K_.r().at(i_3_9486).lp_.get() >= 0.0) {
                self.f_drawKoi_933(&self.g_S_5801.r().K_.r().get(i_3_9486), (i_3_9486 as f64));
            }
            i_3_9486 = i_3_9486 + 1;
        }
        self.f_splashes_927();
        self.f_willow_888(1);
        self.f_mist_932(1, 4);
        self.f_cloudShade_938();
        i_4_9487 = 0;;
        'l3: while (i_4_9487 < self.g_GL_5817.len()) {
            self.f_glo_839_2(self.g_GL_5817.at(i_4_9487)._0_.get(), self.g_GL_5817.at(i_4_9487)._1_.get(), self.g_GL_5817.at(i_4_9487)._2_.get(), self.g_GL_5817.at(i_4_9487)._3_.get(), self.g_GL_5817.at(i_4_9487)._4_.get());
            i_4_9487 = i_4_9487 + 1;
        }
        self.f_weather_942();
    }

    fn f___frame_957(&self, op_6830: f64, t_6831: f64, dt_6832: f64, tod_6833: Sym, wx_6834: Sym, wind_6835: f64, page_6836: Sym, haze_6837: f64, lights_6838: bool, k_6839: f64, tt_6840: f64, p_6841: f64) {
        let mut o_6842: R<S0> = <R<S0>>::u();
        let mut a_6843: R<S1> = <R<S1>>::u();
        let mut q_6844: R<S2> = <R<S2>>::u();
        let mut q_2_9488: R<S2> = <R<S2>>::u();
        let mut q_4_9490: R<S2> = <R<S2>>::u();
        let mut a_2_9491: R<S1> = <R<S1>>::u();
        let mut a_3_9492: R<S1> = <R<S1>>::u();
        let mut a_4_9493: R<S1> = <R<S1>>::u();
        if (op_6830 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), kpd_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6842 = R::new(S0 { tod_: Cell::new(tod_6833), wx_: Cell::new(wx_6834), wind_: Cell::new(wind_6835), haze_: Cell::new(haze_6837), lights_: Cell::new(lights_6838), future_: Cell::new(wx_6834), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6836) });
        self.g___c_308.t_.set(t_6831);;
        self.g___c_308.dt_.set(dt_6832);;
        if (op_6830 == 1.0) {
            q_6844 = self.f_evCtx_154(&o_6842, &self.g___c_308);;
            a_6843 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6839)), t0_: Cell::new(t_6831), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6840), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6843.clone());;
            if (a_6843.d_.r().start_.get()).some() {
                self.call0((a_6843.d_.r().start_.get()), &a_6843.clone(), &q_6844.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6843.skip_.get());;
            self.g___dur_311.set(a_6843.dur_.get());;
            if a_6843.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6830 == 2.0) {
            a_2_9491 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9491.clone().some() {
                a_2_9491.tt_.set(tt_6840);;
                a_2_9491.p_.set(p_6841);;
                if (a_2_9491.d_.r().draw_.get()).some() {
                    q_2_9488 = self.f_evCtx_154(&o_6842, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9491.d_.r().draw_.get()), &a_2_9491.clone(), &q_2_9488.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6830 == 3.0) {
            a_3_9492 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9492.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9492.d_.r().end_.get()).some() {
                    q_4_9490 = self.f_evCtx_154(&o_6842, &self.g___c_308);;
                    self.call2((a_3_9492.d_.r().end_.get()), &a_3_9492.clone(), &q_4_9490.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9493 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9493.clone().some() {
            a_4_9493.tt_.set(tt_6840);;
            a_4_9493.p_.set(p_6841);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_955(&self.g___c_308, &o_6842);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6876: i64 = 0;
        let mut y_2_6877: i64 = 0;
        let mut c_2_6878: [f64; 3] = <[f64; 3]>::u();
        x_2_6876 = x_367;;
        y_2_6877 = y_368;;
        if (((((x_2_6876 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6876 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6877 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6877 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6878 = self.f_C_1(c_369);;
        i_371 = (((y_2_6877 * 128) + x_2_6876) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6878[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6878[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6878[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6878[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6878[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6878[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: [f64; 3], a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7273: i64 = 0;
        let mut y_2_7274: i64 = 0;
        x_2_7273 = i64f(m::floor(x_1316));;
        y_2_7274 = i64f(m::floor(y_1317));;
        if ((((x_2_7273 < 0) || (y_2_7274 < 0)) || (x_2_7273 >= 128)) || (y_2_7274 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7274 * 128) + x_2_7273)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7273, y_2_7274, col_1318, a_1319);
    }

    fn f_ering_146(&self, cx_1357: i64, cy_1358: i64, rx_1359: f64, ry_1360: f64, col_1361: [f64; 3], a_1362: f64) {
        let mut n_1363: i64 = 0;
        let mut i_1364: i64 = 0;
        let mut an_1365: f64 = f64::NAN;
        n_1363 = 8.max(i64f(m::ceil((rx_1359 * 4.0))));
        i_1364 = 0;
        'l1: while (i_1364 < n_1363) {
            an_1365 = (((i_1364 as f64) / (n_1363 as f64)) * 6.283185307179586);
            self.f_ep_141(((cx_1357 as f64) + (m::cos(an_1365) * rx_1359)), ((cy_1358 as f64) + (m::sin(an_1365) * ry_1360)), col_1361, a_1362);
            i_1364 = i_1364 + 1;
        }
    }

    fn f_anon_954(&self, e_6819: &R<S1>) {
        let mut i_6820: i64 = 0;
        let mut g_6821: f64 = f64::NAN;
        i_6820 = 0;
        'l1: while (i_6820 < 3) {
            g_6821 = self.f_clamp_826_0(((e_6819.p_.get() * 1.4) - ((i_6820 as f64) * 0.18)), 0, 1);
            if ((g_6821 > 0.0) && (g_6821 < 1.0)) {
                self.f_ering_146(48, 45, (2.0 + (g_6821 * 11.0)), (1.0 + (g_6821 * 3.0)), [232.0, 240.0, 255.0], (0.55 * (1.0 - g_6821)));
            }
            i_6820 = i_6820 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            954 => { self.f_anon_954(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
