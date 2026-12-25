// Converted from the JS world "pinecliff" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("pinecliff.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/1075c2f492.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("geese", 900.0, 12.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    pnc_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), pnc_: Ld::ld(r) } } }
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
    /// kd th tk ck t bt wr bow nos sun moon lamp lit smk sh wet sn ice pile load A W fw fz1 td q wn sx bq bn cx cs fa tl tf glw shw shn now pp
    d: [Cell<f64>; 40],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    g_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    mv_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    B_: JC<R<S17>>,
    ps_: JC<Ta<f64>>,
    pd_: JC<Ta<f64>>,
    pv_: JC<Ta<f64>>,
    fallS_: JC<R<S18>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    pk_: Cell<Sym>,
    sfr_: JC<R<S19>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), mv_: Ld::ld(r), hv_: Ld::ld(r), B_: Ld::ld(r), ps_: Ld::ld(r), pd_: Ld::ld(r), pv_: Ld::ld(r), fallS_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), pk_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 40] = [Sym(220), Sym(221), Sym(222), Sym(223), Sym(118), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(146), Sym(147), Sym(148), Sym(149), Sym(138), Sym(139), Sym(140), Sym(141), Sym(143), Sym(67), Sym(89), Sym(144), Sym(142), Sym(145), Sym(115), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 220 => Some(0), 221 => Some(1), 222 => Some(2), 223 => Some(3), 118 => Some(4), 224 => Some(5), 225 => Some(6), 226 => Some(7), 227 => Some(8), 228 => Some(9), 229 => Some(10), 146 => Some(11), 147 => Some(12), 148 => Some(13), 149 => Some(14), 138 => Some(15), 139 => Some(16), 140 => Some(17), 141 => Some(18), 143 => Some(19), 67 => Some(20), 89 => Some(21), 144 => Some(22), 142 => Some(23), 145 => Some(24), 115 => Some(25), 230 => Some(26), 231 => Some(27), 232 => Some(28), 233 => Some(29), 234 => Some(30), 235 => Some(31), 236 => Some(32), 237 => Some(33), 238 => Some(34), 239 => Some(35), 240 => Some(36), 241 => Some(37), 242 => Some(38), 243 => Some(39), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S30>>,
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
static K_S16: [Sym; 12] = [Sym(136), Sym(244), Sym(245), Sym(137), Sym(246), Sym(133), Sym(247), Sym(157), Sym(158), Sym(135), Sym(248), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 244 => Some(1), 245 => Some(2), 137 => Some(3), 246 => Some(4), 133 => Some(5), 247 => Some(6), 157 => Some(7), 158 => Some(8), 135 => Some(9), 248 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    on_: Cell<f64>,
    k_: Cell<Sym>,
    w_: Cell<f64>,
    x_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { on_: Ld::ld(r), k_: Ld::ld(r), w_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S19 {
    m_: JC<R<S23>>,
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
    /// ik lo sn fo fs s0 s1 s2 s3 w0 w1 w2 wl wk r0 r1 r2 g0 ss pa g1 b0 b1 n0 n1 n2 n3 t1 t0
    d: [JC<Arr<f64>>; 29],
    x: Extra<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 29] = [Sym(208), Sym(209), Sym(139), Sym(206), Sym(207), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(199), Sym(210), Sym(201), Sym(200), Sym(202), Sym(203), Sym(195), Sym(196), Sym(197), Sym(198), Sym(205), Sym(204)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 208 => Some(0), 209 => Some(1), 139 => Some(2), 206 => Some(3), 207 => Some(4), 183 => Some(5), 184 => Some(6), 185 => Some(7), 186 => Some(8), 187 => Some(9), 188 => Some(10), 189 => Some(11), 190 => Some(12), 191 => Some(13), 192 => Some(14), 193 => Some(15), 194 => Some(16), 199 => Some(17), 210 => Some(18), 201 => Some(19), 200 => Some(20), 202 => Some(21), 203 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 198 => Some(26), 205 => Some(27), 204 => Some(28), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S22 {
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S23 {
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
    en_: JC<Arr<R<S24>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S24 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S25 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S26 {
    w_: JC<Arr<f64>>,
    k_: JC<Arr<f64>>,
    t_: Cell<[f64; 3]>,
    T_: JC<Arr<f64>>,
    p_: JC<Arr<f64>>,
    o_: Cell<[f64; 3]>,
    r_: JC<Arr<f64>>,
    R_: JC<Arr<f64>>,
    b_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { w_: Ld::ld(r), k_: Ld::ld(r), t_: Ld::ld(r), T_: Ld::ld(r), p_: Ld::ld(r), o_: Ld::ld(r), r_: Ld::ld(r), R_: Ld::ld(r), b_: Ld::ld(r), G_: Ld::ld(r) } } }
pub struct S27 {
    L_: JC<Arr<[f64; 6]>>,
    w_: JC<Arr<[f64; 2]>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { L_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S28 {
    /// wd pa fr po fl t0 t1 t2 rd
    d: [JC<Arr<f64>>; 9],
    x: Extra<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 9] = [Sym(211), Sym(201), Sym(212), Sym(213), Sym(214), Sym(204), Sym(205), Sym(216), Sym(215)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 211 => Some(0), 201 => Some(1), 212 => Some(2), 213 => Some(3), 214 => Some(4), 204 => Some(5), 205 => Some(6), 216 => Some(7), 215 => Some(8), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S30 {
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 {  } } }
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
    g_HL_5777: NMap<f64>,
    g_TB_5780: Ta<f32>,
    g_TM_5781: Ta<u8>,
    g_ton_5782: Cell<i64>,
    g_bx0_5783: Cell<f64>,
    g_bx1_5784: Cell<f64>,
    g_by0_5785: Cell<f64>,
    g_by1_5786: Cell<f64>,
    g_GM_5793: NMap<Ta<f32>>,
    g_PN_5798: Arr<Sym>,
    g_PAL_5799: Arr<Arr<Arr<[f64; 3]>>>,
    g_CL_5812: Arr<[f64; 4]>,
    g_RK_5813: Ta<u8>,
    g_NZ_5814: Ta<f32>,
    g_GR_5815: Ta<f32>,
    g_ST_5816: Arr<[f64; 3]>,
    g_HB_5817: Arr<R<S29>>,
    g_HR_5818: Arr<R<S29>>,
    g_PH_5819: Ta<u8>,
    g_AM_5820: Ta<f32>,
    g_WOB_5821: Ta<f32>,
    g_FT_5822: Ta<f32>,
    g_LV_5823: Ta<f32>,
    g_ISL_5824: Arr<[f64; 3]>,
    g_LIMB_5825: Arr<Arr<[f64; 3]>>,
    g_PAD_5826: Arr<[f64; 5]>,
    g_PX__5827: Arr<R<S27>>,
    g_MAT_5830: R<S26>,
    g_FIRE_5831: Arr<f64>,
    g_LAMP_5832: Arr<f64>,
    g_WHITE_5833: Arr<f64>,
    g_s_5834: JC<R<S8>>,
    g_P_5835: JC<R<S20>>,
    g_t_5836: Cell<f64>,
    g_dt_5837: Cell<f64>,
    g_w_5838: JC<Ta<f64>>,
    g_r_5839: JC<Ta<f64>>,
    g_wd_5840: Cell<f64>,
    g_wu_5841: Cell<f64>,
    g_wn_5842: Cell<f64>,
    g_T3_5843: Cell<f64>,
    g_pg_5844: Cell<f64>,
    g_ik_5845: JC<Arr<f64>>,
    g_low_5846: JC<Arr<f64>>,
    g_snow_5847: JC<Arr<f64>>,
    g_GL_5848: JC<Arr<R<S21>>>,
    g_bg_5849: JC<Arr<Arr<f64>>>,
    g_sea_5850: JC<Arr<Arr<f64>>>,
    g_stp_5851: Cell<i64>,
    g_toneInk_5852: JC<Arr<f64>>,
    g_toneA_5853: Cell<f64>,
    g_sunV_5854: Cell<f64>,
    g_moonV_5855: Cell<f64>,
    g_dark_5856: Cell<f64>,
    g_Q0_5860: Cell<f64>,
    g_fo_5861: JC<Arr<f64>>,
    g_fs_5862: JC<Arr<f64>>,
    g_AMP_5863: Arr<f64>,
    g_PER_5864: Arr<f64>,
    g_WIND_5865: Arr<f64>,
    g_WETS_5866: Arr<f64>,
    g_FALL_5867: Arr<f64>,
    g_TIDE_5868: Arr<f64>,
    g_BW_5869: Arr<f64>,
    g_BH_5870: Arr<f64>,
    g_SHIP_5871: Arr<Sym>,
    g_HP1_5882: Arr<f64>,
    g_HP2_5883: Arr<f64>,
    g_HP3_5884: Arr<f64>,
    g_RB_5886: Arr<Arr<f64>>,
    g_SHW_5888: Arr<f64>,
    g_RW_5895: Arr<Arr<Arr<f64>>>,
    g_SV_5921: Ta<f32>,
    g_SMK_5926: Arr<f64>,
    g_PGS_5927: R<S16>,
    g_x_6024: Cell<i64>,
    g_y_6025: Cell<i64>,
    g_v_6028: Cell<f64>,
    g_n_6035: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "pinecliff";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___L3_308: Ld::ld(r), g___c_313: Ld::ld(r), g___skip_315: Ld::ld(r), g___dur_316: Ld::ld(r), g___evd_317: Ld::ld(r), g_DATA_3703: Ld::ld(r), g_MAPS_3708: Ld::ld(r), g_NZ_3709: Ld::ld(r), g_C64_3710: Ld::ld(r), g_RAMP_3712: Ld::ld(r), g_GAP_3713: Ld::ld(r), g_BLT_3714: Ld::ld(r), g_PUL_3715: Ld::ld(r), g_PH_4948: Ld::ld(r), g_AM_4949: Ld::ld(r), g_BEND_4951: Ld::ld(r), g_NZ_4952: Ld::ld(r), g_x_5142: Ld::ld(r), g_y_5143: Ld::ld(r), g_i_5144: Ld::ld(r), g_v_5146: Ld::ld(r), g_HL_5777: Ld::ld(r), g_TB_5780: Ld::ld(r), g_TM_5781: Ld::ld(r), g_ton_5782: Ld::ld(r), g_bx0_5783: Ld::ld(r), g_bx1_5784: Ld::ld(r), g_by0_5785: Ld::ld(r), g_by1_5786: Ld::ld(r), g_GM_5793: Ld::ld(r), g_PN_5798: Ld::ld(r), g_PAL_5799: Ld::ld(r), g_CL_5812: Ld::ld(r), g_RK_5813: Ld::ld(r), g_NZ_5814: Ld::ld(r), g_GR_5815: Ld::ld(r), g_ST_5816: Ld::ld(r), g_HB_5817: Ld::ld(r), g_HR_5818: Ld::ld(r), g_PH_5819: Ld::ld(r), g_AM_5820: Ld::ld(r), g_WOB_5821: Ld::ld(r), g_FT_5822: Ld::ld(r), g_LV_5823: Ld::ld(r), g_ISL_5824: Ld::ld(r), g_LIMB_5825: Ld::ld(r), g_PAD_5826: Ld::ld(r), g_PX__5827: Ld::ld(r), g_MAT_5830: Ld::ld(r), g_FIRE_5831: Ld::ld(r), g_LAMP_5832: Ld::ld(r), g_WHITE_5833: Ld::ld(r), g_s_5834: Ld::ld(r), g_P_5835: Ld::ld(r), g_t_5836: Ld::ld(r), g_dt_5837: Ld::ld(r), g_w_5838: Ld::ld(r), g_r_5839: Ld::ld(r), g_wd_5840: Ld::ld(r), g_wu_5841: Ld::ld(r), g_wn_5842: Ld::ld(r), g_T3_5843: Ld::ld(r), g_pg_5844: Ld::ld(r), g_ik_5845: Ld::ld(r), g_low_5846: Ld::ld(r), g_snow_5847: Ld::ld(r), g_GL_5848: Ld::ld(r), g_bg_5849: Ld::ld(r), g_sea_5850: Ld::ld(r), g_stp_5851: Ld::ld(r), g_toneInk_5852: Ld::ld(r), g_toneA_5853: Ld::ld(r), g_sunV_5854: Ld::ld(r), g_moonV_5855: Ld::ld(r), g_dark_5856: Ld::ld(r), g_Q0_5860: Ld::ld(r), g_fo_5861: Ld::ld(r), g_fs_5862: Ld::ld(r), g_AMP_5863: Ld::ld(r), g_PER_5864: Ld::ld(r), g_WIND_5865: Ld::ld(r), g_WETS_5866: Ld::ld(r), g_FALL_5867: Ld::ld(r), g_TIDE_5868: Ld::ld(r), g_BW_5869: Ld::ld(r), g_BH_5870: Ld::ld(r), g_SHIP_5871: Ld::ld(r), g_HP1_5882: Ld::ld(r), g_HP2_5883: Ld::ld(r), g_HP3_5884: Ld::ld(r), g_RB_5886: Ld::ld(r), g_SHW_5888: Ld::ld(r), g_RW_5895: Ld::ld(r), g_SV_5921: Ld::ld(r), g_SMK_5926: Ld::ld(r), g_PGS_5927: Ld::ld(r), g_x_6024: Ld::ld(r), g_y_6025: Ld::ld(r), g_v_6028: Ld::ld(r), g_n_6035: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_315.get(), self.g___dur_316.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_926(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_925(&self) {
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
        let mut k_2_7664: i64 = 0;
        let mut k_3_7665: i64 = 0;
        let mut k_4_7666: i64 = 0;
        let mut i_2_7667: i64 = 0;
        let mut i_3_7668: i64 = 0;
        let mut i_4_7669: i64 = 0;
        let mut p_2_7674: i64 = 0;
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
        i_2_7667 = 0;;
        'l2: while (i_2_7667 < self.st.len(s_3754)) {
            v_3760 = (i32i(i32i(i32i(v_3760) << (6 & 31))) | i32f(L_3755.get((self.st.char_at(s_3754, (i_2_7667 as f64)).0 as f64))));;
            k_3761 = (k_3761 + 6);;
            if (k_3761 >= 8) {
                k_3761 = (k_3761 - 8);;
                let _ = B_3759.push(((i32i((i32i(v_3760) >> (k_3761 & 31))) & i32i(255)) as f64));
                v_3760 = (i32i(v_3760) & i32i((i32i(i32i(1) << (k_3761 & 31)) - 1)));;
            }
            i_2_7667 = i_2_7667 + 1;
        }
        i_3_7668 = 0;;
        'l3: while (i_3_7668 < 4) {
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7668 = i_3_7668 + 1;
        }
        y_3758 = 0;;
        'l4: while (y_3758 < 40) {
            x_3757 = 0;;
            'l5: while (x_3757 < 148) {
                'c5: {
                    i_4_7669 = ((y_3758 * 148) + x_3757);;
                    l_3769 = (if (x_3757 != 0) { (i_4_7669 - 1) } else { (-1) });;
                    u_3770 = (if (y_3758 != 0) { (i_4_7669 - 148) } else { (-1) });;
                    a_3772 = { let t1 = i_4_7669; let t2 = self.f_sym_594((((((if (l_3769 < 0) { 0 } else { A_3766.geti(l_3769) }) * 16) + ((if (u_3770 < 0) { 0 } else { A_3766.geti(u_3770) }) * 4)) + (if ((u_3770 < 0) || (x_3757 == (148 - 1))) { 0 } else { A_3766.geti((u_3770 + 1)) })) * 4), 2, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); A_3766.seti(t1, t2); t2 };;
                    if !(a_3772 != 0) {
                        if (l_3769 >= 0) {
                            H_3767.seti(i_4_7669, H_3767.geti(l_3769));;
                            U_3768.seti(i_4_7669, U_3768.geti(l_3769));;
                        }
                        break 'c5;
                    }
                    p_3771 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { H_3767.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { H_3767.geti(l_3769) } else { (i32i(((H_3767.geti(l_3769) + H_3767.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    k_2_7664 = (if ((l_3769 < 0) || (u_3770 < 0)) { 0 } else { 3.min((H_3767.geti(l_3769) - H_3767.geti(u_3770)).abs()) });;
                    { let t3 = i_4_7669; let t4 = self.f_sym_594((1024 + (((p_3771 * 4) + k_2_7664) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); H_3767.seti(t3, t4); };
                    k_3_7665 = (H_3767.geti(i_4_7669) - p_3771);;
                    k_4_7666 = (if (k_3_7665 < (-1)) { 0 } else { (if (k_3_7665 < 0) { 1 } else { (if (k_3_7665 == 0) { 2 } else { (if (k_3_7665 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7674 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { U_3768.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { U_3768.geti(l_3769) } else { (i32i(((U_3768.geti(l_3769) + U_3768.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7669; let t6 = self.f_sym_594((4096 + (((p_2_7674 * 5) + k_4_7666) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); U_3768.seti(t5, t6); };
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
        let mut c_2_6518: [f64; 3] = <[f64; 3]>::u();
        c_2_6518 = self.f_C_1(c_345);;
        r_346 = self.f_lin_9(c_2_6518[0]);
        g_347 = self.f_lin_9(c_2_6518[1]);
        b_348 = self.f_lin_9(c_2_6518[2]);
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
        let mut l_2_6519: f64 = f64::NAN;
        let mut m_2_6520: f64 = f64::NAN;
        let mut s_2_6521: f64 = f64::NAN;
        l_353 = ((L_352[0] + (0.3963377774 * L_352[1])) + (0.2158037573 * L_352[2]));
        m_354 = ((L_352[0] - (0.1055613458 * L_352[1])) - (0.0638541728 * L_352[2]));
        s_355 = ((L_352[0] - (0.0894841775 * L_352[1])) - (1.291485548 * L_352[2]));
        l_2_6519 = ((l_353 * l_353) * l_353);;
        m_2_6520 = ((m_354 * m_354) * m_354);;
        s_2_6521 = ((s_355 * s_355) * s_355);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6519) - (3.3077115913 * m_2_6520)) + (0.2309699292 * s_2_6521))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6519) + (2.6097574011 * m_2_6520)) - (0.3413193965 * s_2_6521))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6519) - (0.7034186147 * m_2_6520)) + (1.707614701 * s_2_6521))) as f64)];
    }

    fn f_mixLab_14(&self, a_357: [f64; 3], b_358: [f64; 3], t_359: f64) -> [f64; 3] {
        let mut A_360: [f64; 3] = <[f64; 3]>::u();
        let mut B_361: [f64; 3] = <[f64; 3]>::u();
        A_360 = self.f_labOf_13(a_357);
        B_361 = self.f_labOf_13(b_358);
        return self.f_fromLab_12([(A_360[0] + ((B_361[0] - A_360[0]) * t_359)), (A_360[1] + ((B_361[1] - A_360[1]) * t_359)), (A_360[2] + ((B_361[2] - A_360[2]) * t_359))]);
    }

    fn f_skyAt_75(&self, el_721: f64) -> Arr<[f64; 3]> {
        let mut k_722: Arr<R<S15>> = <Arr<R<S15>>>::u();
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

    fn f_wk_88(&self, c_819: &R<S9>, o_820: &R<S0>) -> R<S12> {
        let mut s_821: R<S7> = <R<S7>>::u();
        let mut T_822: R<S13> = <R<S13>>::u();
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
        return { let t17: f64 = t_824; let t18: f64 = dt_823; let t19: R<S7> = s_821.clone(); let t20: f64 = el_828; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_828); let t22: f64 = self.f_clamp_2(((el_828 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_821.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_821.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_828 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_828) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_828 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_821.wind_.get(); let t29: f64 = wf_827; let t30: f64 = s_821.dr_.get(); let t31: f64 = s_821.sw_.get(); let t32: f64 = s_821.fl_.get(); let t33: Sym = o_820.wx_.get(); let t34: bool = ((o_820.wx_.get() == Sym(133)) || storm_825); let t35: bool = (o_820.wx_.get() == Sym(135)); let t36: bool = storm_825; let t37: bool = (o_820.wx_.get() != Sym(136)); let t38: bool = o_820.lights_.get(); let t39: f64 = o_820.haze_.get(); let t40: Sym = o_820.future_.get(); let t41: f64 = s_821.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_917(&self, n_6445: f64) -> Ta<f64> {
        let mut r_6446: Ta<f64> = <Ta<f64>>::u();
        r_6446 = Ta::<f64>::new(12.0);
        r_6446.setif(n_6445, 1);;
        return r_6446.clone();
    }

    fn f_setup_918(&self, c_6447: &R<S9>, lampOn_6448: i64) {
        let mut i_6449: i64 = 0;
        let mut k_6450: Sym = Sym(0);
        let mut n_6451: i64 = 0;
        k_6450 = self.st.char_at(self.g_SHIP_5871.getf(self.g_T3_5843.get()), self.g_pg_5844.get());
        n_6451 = self.g_PAD_5826.len();
        self.g_s_5834.set({ let t0 = c_6447.st_.get(); let t1 = { let t2: Ta<f64> = self.f_one_917(self.g_pg_5844.get()); let t3: Ta<f64> = self.f_one_917(self.g_pg_5844.get()); let t4: Ta<f64> = self.f_one_917(self.g_pg_5844.get()); let t5: Ta<f64> = self.f_one_917(self.g_pg_5844.get()); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: f64 = self.g_pg_5844.get(); let t8: f64 = self.g_T3_5843.get(); let t9: f64 = (99.0 + 1e-9); let t10: f64 = (99.0 + 1e-9); let t11: f64 = 1e-9; let t12: f64 = 1e-9; let t13: f64 = 0.0; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = (((if (self.g_T3_5843.get() == 0.0) { 24 } else { (if (self.g_T3_5843.get() == 1.0) { 35 } else { 54 }) }) as f64) + 1e-9); let t17: f64 = (((if (self.g_T3_5843.get() == 2.0) { 21 } else { (-14) }) as f64) + 1e-9); let t18: f64 = ((lampOn_6448 as f64) + 1e-9); let t19: f64 = (((if (tr(self.g_T3_5843.get()) || ((self.g_pg_5844.get() > 3.0) && (self.g_pg_5844.get() < 7.0))) { 1 } else { 0 }) as f64) + 1e-9); let t20: f64 = (((if (tr(self.g_SMK_5926.getf(self.g_pg_5844.get())) || tr(self.g_T3_5843.get())) { 1 } else { 0 }) as f64) + 1e-9); let t21: f64 = (((if (self.g_pg_5844.get() == 11.0) { 1 } else { 0 }) as f64) + 1e-9); let t22: f64 = (self.g_WETS_5866.getf(self.g_pg_5844.get()) + 1e-9); let t23: f64 = (((if (self.g_pg_5844.get() == 9.0) { 1 } else { 0 }) as f64) + 1e-9); let t24: f64 = (((if (self.g_pg_5844.get() == 8.0) { 1 } else { 0 }) as f64) + 1e-9); let t25: f64 = ((if (self.g_pg_5844.get() == 7.0) { 0.9 } else { 0.0 }) + 1e-9); let t26: f64 = ((if (self.g_pg_5844.get() == 9.0) { 1.0 } else { (if (self.g_pg_5844.get() == 8.0) { 0.7 } else { 0.0 }) }) + 1e-9); let t27: f64 = (self.g_AMP_5863.getf(self.g_pg_5844.get()) + 1e-9); let t28: f64 = (self.g_WIND_5865.getf(self.g_pg_5844.get()) + 1e-9); let t29: f64 = (self.g_FALL_5867.getf(self.g_pg_5844.get()) + 1e-9); let t30: f64 = ((if (self.g_pg_5844.get() == 9.0) { 1.0 } else { (if (self.g_pg_5844.get() == 8.0) { 0.4 } else { 0.0 }) }) + 1e-9); let t31: f64 = (self.g_TIDE_5868.getf(self.g_pg_5844.get()) + 1e-9); let t32: f64 = (0.2 + 1e-9); let t33: f64 = 3.0; let t34: f64 = (12.8 + 1e-9); let t35: f64 = (3.0 + 1e-9); let t36: f64 = 0.0; let t37: f64 = (8.0 + 1e-9); let t38: f64 = (60.0 + 1e-9); let t39: f64 = 1e-9; let t40: f64 = (0.6 + 1e-9); let t41: f64 = (0.9 + 1e-9); let t42: f64 = 1e-9; let t43: R<S17> = R::new(S17 { on_: Cell::new(((if (k_6450 == Sym(48)) { 0 } else { 1 }) as f64)), k_: Cell::new(k_6450), w_: Cell::new(1e-9), x_: Cell::new((14.0 + 1e-9)) }); let t44: Ta<f64> = Ta::<f64>::new((n_6451 as f64)); let t45: Ta<f64> = Ta::<f64>::new((n_6451 as f64)); let t46: Ta<f64> = Ta::<f64>::new((n_6451 as f64)); let t47: f64 = (5.0 + 1e-9); let t48: f64 = 0.0; let t49: R<S18> = <R<S18>>::u(); let t50: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t51: NMap<f64> = <NMap<f64>>::of(); let t52: f64 = 0.0; let t53: Sym = Sym(1); let t54: f64 = f64::NAN; R::new(S8 { d: [Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t47), Cell::new(t48), Cell::new(t52), Cell::new(t54)], x: Default::default(), v_: JC::new(t2), g_: JC::new(t3), r_: JC::new(t4), mv_: JC::new(t5), hv_: JC::new(t6), B_: JC::new(t43), ps_: JC::new(t44), pd_: JC::new(t45), pv_: JC::new(t46), fallS_: JC::new(t49), DF_: JC::new(t50), LV_: JC::new(t51), pk_: Cell::new(t53), sfr_: JC::new(<R<S19>>::u()) }) }; t0.pnc_.set(t1.clone()); t1 });;
        self.g_s_5834.r().hv_.r().setif(self.g_T3_5843.get(), 1);;
        i_6449 = 0;;
        'l1: while (i_6449 < n_6451) {
            self.g_s_5834.r().ps_.r().set(i_6449, (if (self.g_pg_5844.get() == 9.0) { 1.0 } else { 1e-9 }));;
            i_6449 = i_6449 + 1;
        }
    }

    fn f_clamp_828_0(&self, v_5930: f64, a_5931: i64, b_5932: i64) -> f64 {
        return (if (v_5930 < (a_5931 as f64)) { (a_5931 as f64) } else { (if (v_5930 > (b_5932 as f64)) { (b_5932 as f64) } else { v_5930 }) });
    }

    fn f_share_870(&self, v_6105: &Ta<f64>) -> Ta<f64> {
        let mut z_6106: f64 = f64::NAN;
        let mut w_6107: Ta<f64> = <Ta<f64>>::u();
        z_6106 = 0.0;
        w_6107 = v_6105.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6108: f64 = b0_;         let mut q_2_8739: f64 = f64::NAN;
        q_2_8739 = (if (q_6108 < 0.005) { 0.0 } else { ((q_6108 * q_6108) * (3.0 - (2.0 * q_6108))) });;
        z_6106 = (z_6106 + q_2_8739);;
        return q_2_8739;
 });
        return w_6107.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6109: f64 = b0_;         return (q_6109 / z_6106);
 });
    }

    fn f_mixing_919(&self, h_6452: &Ta<f64>) {
        let mut ua_6453: Arr<f64> = <Arr<f64>>::u();
        let mut u_6454: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut id_6455: Sym = Sym(0);
        let mut z_6456: i64 = 0;
        let mut i_6457: i64 = 0;
        let mut j_6458: i64 = 0;
        let mut a_6459: f64 = f64::NAN;
        let mut e_6460: [f64; 3] = <[f64; 3]>::u();
        let mut c0_6461: f64 = f64::NAN;
        let mut c1_6462: f64 = f64::NAN;
        let mut c2_6463: f64 = f64::NAN;
        let mut i_3_9031: i64 = 0;
        let mut a_3_9033: f64 = f64::NAN;
        ua_6453 = Arr::<f64>::of(vec![]);
        u_6454 = Arr::<Arr<[f64; 3]>>::of(vec![]);
        id_6455 = Sym(1);
        z_6456 = 0;;
        'l1: while (z_6456 < 3) {
            if (h_6452.get(z_6456) > 0.0) {
                i_6457 = 0;;
                'l2: while (i_6457 < 12) {
                    if (self.g_w_5838.r().get(i_6457) > 0.0) {
                        a_6459 = (h_6452.get(z_6456) * self.g_w_5838.r().get(i_6457));;
                        let _ = u_6454.push(self.g_PAL_5799.at(z_6456).get(i_6457));
                        let _ = ua_6453.push(a_6459);
                    }
                    i_6457 = i_6457 + 1;
                }
            }
            z_6456 = z_6456 + 1;
        }
        self.g_P_5835.set(R::new(S20 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6458 = 0;;
        'l3: while (j_6458 < self.g_PN_5798.len()) {
            c0_6461 = { let a_ = { let a_ = 1e-7; c2_6463 = a_; a_ }; c1_6462 = a_; a_ };;
            i_3_9031 = 0;;
            'l4: while (i_3_9031 < u_6454.len()) {
                a_3_9033 = ua_6453.get(i_3_9031);;
                e_6460 = u_6454.at(i_3_9031).get(j_6458);;
                c0_6461 = (c0_6461 + (e_6460[0] * a_3_9033));;
                c1_6462 = (c1_6462 + (e_6460[1] * a_3_9033));;
                c2_6463 = (c2_6463 + (e_6460[2] * a_3_9033));;
                i_3_9031 = i_3_9031 + 1;
            }
            self.g_P_5835.r().ds(self.g_PN_5798.get(j_6458), Arr::<f64>::of(vec![c0_6461, c1_6462, c2_6463]));;
            j_6458 = j_6458 + 1;
        }
    }

    fn f_by_868(&self, A_6099: &Arr<f64>) -> f64 {
        let mut z_6100: f64 = f64::NAN;
        let mut i_6101: i64 = 0;
        z_6100 = 0.0;
        i_6101 = 0;
        'l1: while (i_6101 < 12) {
            z_6100 = (z_6100 + (A_6099.get(i_6101) * self.g_w_5838.r().get(i_6101)));;
            i_6101 = i_6101 + 1;
        }
        return z_6100;
    }

    fn f_clamp_828_1(&self, v_5930: f64, a_5931: f64, b_5932: f64) -> f64 {
        return (if (v_5930 < a_5931) { a_5931 } else { (if (v_5930 > b_5932) { b_5932 } else { v_5930 }) });
    }

    fn f_go_869_0(&self, key_6102: Sym, to_6103: f64, sp_6104: f64) -> f64 {
        { let t0 = self.g_s_5834.get(); let t1 = key_6102; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1((to_6103 - self.g_s_5834.r().dg(key_6102)), ((-sp_6104) * self.g_dt_5837.get()), (sp_6104 * self.g_dt_5837.get()))); t0.ds(t1, t3);  };
        return self.g_s_5834.r().dg(key_6102);
    }

    fn f_go_869_1(&self, key_6102: Sym, to_6103: i64, sp_6104: f64) -> f64 {
        { let t0 = self.g_s_5834.get(); let t1 = key_6102; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1(((to_6103 as f64) - self.g_s_5834.r().dg(key_6102)), ((-sp_6104) * self.g_dt_5837.get()), (sp_6104 * self.g_dt_5837.get()))); t0.ds(t1, t3);  };
        return self.g_s_5834.r().dg(key_6102);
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

    fn f_make_595(&self, c_3783: &R<S22>) -> R<S19> {
        let mut f_3784: R<S19> = <R<S19>>::u();
        f_3784 = R::new(S19 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3783.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3783.tint_.get().is_nan()) { 0.45 } else { c_3783.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3783.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3783.rain_.get().is_nan()) { 1.0 } else { c_3783.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3783.ground_.get(); if tr(t7) { t7 } else { c_3783.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3783.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3783.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3783.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3783.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3783.haze_.get().is_nan()) { 0.2 } else { c_3783.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3783.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3783.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3783.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3783.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3783.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3783.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3783.flash_.get().is_nan()) { 1.0 } else { c_3783.flash_.get() })), top_: Cell::new((if (c_3783.top_.get().is_nan()) { 1.0 } else { c_3783.top_.get() })), pt_: Cell::new(0.0) });
        f_3784.sy_.set(((f_3784.base_.get() - f_3784.top_.get()) / 29.0));;
        f_3784.sa_.set(m::min((f_3784.sy_.get() * 1.08), 1.0));;
        if !f_3784.free_.get().some() {
            f_3784.free_.set([f_3784.x0_.get(), f_3784.x1_.get()]);;
        }
        f_3784.sx_.set((if (c_3783.size_.get() == Sym(151)) { 1.0 } else { (if (c_3783.size_.get() == Sym(152)) { 0.66 } else { (if (c_3783.size_.get() == Sym(153)) { 0.42 } else { ((c_3783.size_.get().some() || tr(m::min(1.0, (f_3784.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3784.sx_.set(m::max(f_3784.sx_.get(), (((f_3784.x1_.get() - f_3784.x0_.get()) + 12.0) / 148.0)));;
        return f_3784.clone();
    }

    fn f_sm_830_0(&self, p_5936: f64, a_5937: i64, b_5938: i64) -> f64 {
        let mut t_5939: f64 = f64::NAN;
        t_5939 = self.f_clamp_828_0(((p_5936 - (a_5937 as f64)) / ((b_5938 - a_5937) as f64)), 0, 1);
        return ((t_5939 * t_5939) * (3.0 - (2.0 * t_5939)));
    }

    fn f_sl_873(&self, i_6110: i64) -> f64 {
        return (1.0 - self.f_sm_830_0(self.g_s_5834.r().mv_.r().get(i_6110), 0, 1));
    }

    fn f_cl_590_0(&self, v_3742: f64, a_3743: f64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { a_3743 } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_hs_588_0(&self, a_3736: f64, b_3737: i64) -> f64 {
        let mut n_3738: f64 = f64::NAN;
        n_3738 = (m::sin((((a_3736 * 127.1) + ((b_3737 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3738 - (i64f(m::floor(n_3738)) as f64));
    }

    fn f_deal_597(&self, b_3797: i64, K_3789: i64, id_3785: f64) -> Arr<f64> {
        let mut i_3798: i64 = 0;
        let mut j_3799: i64 = 0;
        let mut v_3800: f64 = f64::NAN;
        let mut o_3801: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7677: i64 = 0;
        o_3801 = Arr::<f64>::of(vec![]);
        i_3798 = 0;;
        'l1: while (i_3798 < K_3789) {
            let _ = o_3801.push((i_3798 as f64));
            i_3798 = i_3798 + 1;
        }
        i_2_7677 = (K_3789 - 1);;
        'l2: while (i_2_7677 > 0) {
            j_3799 = i64f(m::floor((self.f_hs_588_0((id_3785 + ((b_3797 * 17) as f64)), i_2_7677) * ((i_2_7677 + 1) as f64))));;
            v_3800 = o_3801.get(i_2_7677);;
            o_3801.set(i_2_7677, o_3801.get(j_3799));;
            o_3801.set(j_3799, v_3800);;
            i_2_7677 = i_2_7677 - 1;
        }
        return o_3801.clone();
    }

    fn f_hs_588_1(&self, a_3736: f64, b_3737: f64) -> f64 {
        let mut n_3738: f64 = f64::NAN;
        n_3738 = (m::sin((((a_3736 * 127.1) + (b_3737 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3738 - (i64f(m::floor(n_3738)) as f64));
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
        L_3788 = { let t0 = only_3787; if t0.some() { t0 } else { Sym(154) } };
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
        return V_3795.clone().getf((((b_3790 + i64f(m::floor((self.f_hs_588_1(id_3785, self.st.code_at(v_3794, 0.0)) * (V_3795.len() as f64))))) as f64) % (V_3795.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3742: f64, a_3743: i64, b_3744: i64) -> f64 {
        return (if (v_3742 < (a_3743 as f64)) { (a_3743 as f64) } else { (if (v_3742 > (b_3744 as f64)) { (b_3744 as f64) } else { v_3742 }) });
    }

    fn f_cl_590_2(&self, v_3742: f64, a_3743: f64, b_3744: i64) -> f64 {
        return (if (v_3742 < a_3743) { a_3743 } else { (if (v_3742 > (b_3744 as f64)) { (b_3744 as f64) } else { v_3742 }) });
    }

    fn f_nz_591(&self, x_3745: f64, y_3746: f64) -> f64 {
        let l_g_NZ_3709 = self.g_NZ_3709.sl();
        let mut i_3747: i64 = 0;
        let mut j_3748: i64 = 0;
        let mut f_3749: f64 = f64::NAN;
        let mut g_3750: f64 = f64::NAN;
        let mut a_3751: i64 = 0;
        let mut b_3752: i64 = 0;
        let mut j_2_7661: i64 = 0;
        let mut f_2_7662: f64 = f64::NAN;
        let mut g_2_7663: f64 = f64::NAN;
        i_3747 = i64f(m::floor(x_3745));
        j_3748 = i64f(m::floor(y_3746));
        f_3749 = (x_3745 - (i_3747 as f64));
        g_3750 = (y_3746 - (j_3748 as f64));
        f_2_7662 = ((f_3749 * f_3749) * (3.0 - (2.0 * f_3749)));;
        g_2_7663 = ((g_3750 * g_3750) * (3.0 - (2.0 * g_3750)));;
        a_3751 = i32i(i32i((i32i(j_3748) & i32i(63))) << (6 & 31));;
        b_3752 = i32i(i32i((i32i((j_3748 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7661 = (i32i((i_3747 + 1)) & i32i(63));;
        i_3747 = (i32i(i_3747) & i32i(63));;
        return ((((l_g_NZ_3709.get((a_3751 + i_3747)) * (1.0 - f_2_7662)) + (l_g_NZ_3709.get((a_3751 + j_2_7661)) * f_2_7662)) * (1.0 - g_2_7663)) + (((l_g_NZ_3709.get((b_3752 + i_3747)) * (1.0 - f_2_7662)) + (l_g_NZ_3709.get((b_3752 + j_2_7661)) * f_2_7662)) * g_2_7663));
    }

    fn f_cl_590_3(&self, v_3742: f64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < (a_3743 as f64)) { (a_3743 as f64) } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_fit_598(&self, f_3802: &R<S19>) {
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
        let mut m_3830: R<S23> = <R<S23>>::u();
        let mut cw_3831: f64 = f64::NAN;
        let mut lo_3832: f64 = f64::NAN;
        let mut hi_3833: f64 = f64::NAN;
        let mut ma_3834: f64 = f64::NAN;
        let mut mb_3835: f64 = f64::NAN;
        let mut y_2_7680: i64 = 0;
        let mut y_3_7681: i64 = 0;
        let mut y_4_7682: i64 = 0;
        let mut y_5_7683: i64 = 0;
        let mut y_6_7684: i64 = 0;
        let mut x_3_7686: i64 = 0;
        let mut x_4_7687: i64 = 0;
        let mut x_5_7688: i64 = 0;
        let mut d_3_7690: f64 = f64::NAN;
        let mut c_3_7692: i64 = 0;
        let mut c_4_7693: i64 = 0;
        let mut c_5_7694: i64 = 0;
        let mut b_3_7696: f64 = f64::NAN;
        let mut a_3_7698: f64 = f64::NAN;
        let mut a_4_7699: f64 = f64::NAN;
        let mut i_3_7701: i64 = 0;
        let mut i_4_7702: i64 = 0;
        let mut i_5_7703: i64 = 0;
        let mut p_3_7705: i64 = 0;
        let mut p_4_7706: f64 = f64::NAN;
        let mut j_3_7708: i64 = 0;
        let mut j_4_7709: i64 = 0;
        let mut q_3_7711: i64 = 0;
        let mut q_4_7712: f64 = f64::NAN;
        let mut g_3_7714: i64 = 0;
        let mut g_4_7715: f64 = f64::NAN;
        let mut g_5_7716: f64 = f64::NAN;
        let mut g_6_7717: f64 = f64::NAN;
        let mut g_7_7718: f64 = f64::NAN;
        let mut g_8_7719: f64 = f64::NAN;
        let mut e_3_7721: f64 = f64::NAN;
        let mut e_4_7722: R<S24> = <R<S24>>::u();
        let mut hi_3_7725: f64 = f64::NAN;
        let mut lo_3_7727: f64 = f64::NAN;
        k_3803 = self.g_DATA_3703.getf(f_3802.kind_.get());
        M_3804 = self.f_open_592(f_3802.kind_.get());
        v1_3805 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 1);
        v2_3806 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 2);
        v3_3807 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 4);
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
                g_3_7714 = ((((y_3816 + 1) * s_3813) + x_3815) + 1);;
                if (a_3819 > 0.0) {
                    A_3827.set(g_3_7714, (a_3819 / d_3822));;
                    H_3828.set(g_3_7714, ((b_3820 / a_3819) / 15.0));;
                    U_3829.set(g_3_7714, ((c_3821 / a_3819) / 15.0));;
                }
                x_3815 = x_3815 + 1;
            }
            y_3816 = y_3816 + 1;
        }
        e_3_7721 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3809))));;
        if (e_3_7721 > 1.01) {
            i_3_7701 = 0;;
            'l5: while (i_3_7701 < A_3827.len()) {
                { let t0 = i_3_7701; let t1 = self.f_cl_590_1((0.45 + ((H_3828.get(i_3_7701) - 0.45) * e_3_7721)), 0, 1); H_3828.set(t0, t1); };
                { let t2 = i_3_7701; let t3 = self.f_cl_590_1((0.4 + ((U_3829.get(i_3_7701) - 0.4) * e_3_7721)), 0, 1); U_3829.set(t2, t3); };
                i_3_7701 = i_3_7701 + 1;
            }
        }
        m_3830 = {  let t4 = R::new(S23 { w_: Cell::new((w_3811 as f64)), h_: Cell::new((h_3812 as f64)), sx_: Cell::new(sx_3809), sy_: Cell::new(sy_3810), A_: JC::new(A_3827.clone()), H_: JC::new(H_3828.clone()), U_: JC::new(U_3829.clone()), a_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), t_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), by_: JC::new(Ta::<i16>::new((w_3811 as f64))), ty_: JC::new(Ta::<i16>::new((w_3811 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3811 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3812 as f64))), rn_: JC::new(k_3803.r_.get()), fl_: Cell::new(fl_3814), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3802.m_.set(t4.clone()); t4 };;
        x_3_7686 = 0;;
        'l6: while (x_3_7686 < w_3811) {
            { let t8 = m_3830.by_.get(); let t9 = x_3_7686; let t10 = { let t5 = m_3830.ty_.get(); let t6 = x_3_7686; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7680 = 0;;
            'l7: while (y_2_7680 < h_3812) {
                if (A_3827.get(((((y_2_7680 + 1) * s_3813) + x_3_7686) + 1)) > 0.6) {
                    if (m_3830.ty_.r().geti(x_3_7686) < 0) {
                        m_3830.ty_.r().seti(x_3_7686, y_2_7680);;
                    }
                    m_3830.by_.r().seti(x_3_7686, y_2_7680);;
                }
                y_2_7680 = y_2_7680 + 1;
            }
            x_3_7686 = x_3_7686 + 1;
        }
        ma_3834 = 0.0;
        mb_3835 = 0.0;
        m_3830.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3830.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_7702 = 0;;
        'l8: while (i_4_7702 < 2) {
            c_3_7692 = 0;; y_3_7681 = 1;;
            'l9: while (y_3_7681 <= h_3812) {
                if (A_3827.get(((y_3_7681 * s_3813) + (if (i_4_7702 != 0) { (w_3811 - 1) } else { 2 }))) > 0.5) {
                    c_3_7692 = c_3_7692 + 1;
                }
                y_3_7681 = y_3_7681 + 1;
            }
            q_3_7711 = i64f({ let t11 = m_3830.L_.get(); let t12 = i_4_7702; let t13 = ((if (tr(k_3803.c_.get()) && ((c_3_7692 as f64) > (3.0 * sy_3810))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3809 * 1.1))) * self.f_cl_590_2((((c_3_7692 as f64) / 17.0) / sy_3810), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7722 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_7711 * h_3812) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7711 * h_3812) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7711 * h_3812) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7711 as f64))) });;
            let _ = m_3830.en_.r().push(e_4_7722.clone());
            d_3_7690 = (((f_3802.storm_.get() * 5.0) + (f_3802.id_.get() % 97.0)) + ((i_4_7702 * 40) as f64));;
            x_4_7687 = 0;;
            'l10: while (x_4_7687 < q_3_7711) {
                u_3808 = (((x_4_7687 as f64) + 0.5) / (q_3_7711 as f64));;
                j_3_7708 = (w_3811 - 1).min((3 + i64f(m::round(((x_4_7687 as f64) * 1.35)))));;
                if (i_4_7702 != 0) {
                    j_3_7708 = ((w_3811 - 1) - j_3_7708);;
                }
                g_4_7715 = m::max(0.0, (1.0 - (1.12 * u_3808)));;
                a_3_7698 = self.f_cl_590_2((m::pow(g_4_7715, 0.95) * (1.0 + ((0.55 * u_3808) * ((self.f_nz_591(((((x_4_7687 as f64) * 0.17) / sx_3809) + d_3_7690), 3.0) * 2.0) + self.f_nz_591(((((x_4_7687 as f64) * 0.45) / sx_3809) + d_3_7690), 9.0))))), 0.05, 1);;
                a_4_7699 = (1.0 - ((1.0 - a_3_7698) * m::min(1.0, ((x_4_7687 as f64) / 3.0))));;
                b_3_7696 = (((25.5 - (4.0 * u_3808)) + (3.0 * self.f_nz_591(((((x_4_7687 as f64) * 0.09) / sx_3809) + d_3_7690), 20.0))) * sy_3810);;
                lo_3832 = { let a_ = -1.0; hi_3833 = a_; a_ };;
                y_4_7682 = (h_3812 - 1);;
                'l11: while (y_4_7682 >= 0) {
                    if (A_3827.get(((((y_4_7682 + 1) * s_3813) + j_3_7708) + 1)) > 0.5) {
                        if (hi_3833 < 0.0) {
                            hi_3833 = (y_4_7682 as f64);;
                        }
                        lo_3832 = (y_4_7682 as f64);;
                    } else {
                        if ((hi_3833 >= 0.0) && ((lo_3832 - (y_4_7682 as f64)) > (1.5 * sy_3810))) {
                            break 'l11;
                        }
                    }
                    y_4_7682 = y_4_7682 - 1;
                }
                if ((x_4_7687 != 0) && (hi_3833 >= 0.0)) {
                    lo_3832 = (ma_3834 + ((lo_3832 - ma_3834) * 0.25));;
                    hi_3833 = (mb_3835 + ((hi_3833 - mb_3835) * 0.25));;
                } else {
                    if (x_4_7687 != 0) {
                        lo_3832 = ma_3834;;
                        hi_3833 = mb_3835;;
                    }
                }
                ma_3834 = lo_3832;;
                mb_3835 = hi_3833;;
                e_4_7722.m_.r().set(x_4_7687, (0.85 * m::min(1.0, (((x_4_7687 + 1) as f64) / 4.0))));;
                y_5_7683 = 0;;
                'l12: while (y_5_7683 < h_3812) {
                    'c12: {
                        g_5_7716 = (b_3_7696 + ((((y_5_7683 as f64) + 0.5) - b_3_7696) / (if ((y_5_7683 as f64) < b_3_7696) { a_4_7699 } else { (0.2 + (0.8 * a_4_7699)) })));;
                        p_3_7705 = i64f(m::floor(g_5_7716));;
                        if (((p_3_7705 < 0) && (k_3803.c_.get() == 2.0)) && (p_3_7705 > (-5))) {
                            p_3_7705 = 0;;
                        }
                        c_4_7693 = ((y_5_7683 * q_3_7711) + x_4_7687);;
                        if ((p_3_7705 < 0) || (p_3_7705 >= h_3812)) {
                            e_4_7722.k_.r().seti(c_4_7693, 0);;
                            break 'c12;
                        }
                        e_4_7722.p_.r().seti(c_4_7693, ((p_3_7705 * w_3811) + j_3_7708));;
                        g_6_7717 = ((0.5 + (self.f_nz_591((((((x_4_7687 as f64) * 0.1) / sx_3809) + ((y_5_7683 as f64) * 0.05)) + d_3_7690), ((((y_5_7683 as f64) * 0.62) / sy_3810) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7687 as f64) * 0.31) / sx_3809) + d_3_7690), ((((y_5_7683 as f64) * 0.9) / sy_3810) + 31.0)) * 0.45));;
                        { let t14 = e_4_7722.k_.get(); let t15 = c_4_7693; let t16 = self.f_cl_590_1((((g_6_7717 + 0.62) - ((1.25 * u_3808) * m::sqrt(u_3808))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7705 as f64) < (lo_3832 - 1.0)) {
                            { let t17 = e_4_7722.k_.get(); let t18 = c_4_7693; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7687 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7718 = self.f_cl_590_1((((p_3_7705 as f64) - lo_3832) / m::max(1.0, (hi_3833 - lo_3832))), 0, 1);;
                        { let t21 = e_4_7722.v_.get(); let t22 = c_4_7693; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7718)) + (0.4 * self.f_nz_591(((((x_4_7687 as f64) * 0.13) / sx_3809) + d_3_7690), ((((y_5_7683 as f64) * 0.3) / sy_3810) + 50.0)))) + ((if ((((if (i_4_7702 != 0) { 1 } else { (-1) }) as f64) * f_3802.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3808 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7683 = y_5_7683 + 1;
                }
                x_4_7687 = x_4_7687 + 1;
            }
            i_4_7702 = i_4_7702 + 1;
        }
        m_3830.F_.set(Ta::<f32>::new(((w_3811 * h_3812) as f64)));;
        i_5_7703 = 0;;
        'l13: while (i_5_7703 < 2) {
            if !tr(m_3830.L_.r().get(i_5_7703)) {
                y_6_7684 = 0;;
                'l14: while (y_6_7684 < h_3812) {
                    'c14: {
                        x_5_7688 = 0;;
                        'l15: while ((x_5_7688 < w_3811) && (A_3827.get((((y_6_7684 + 1) * s_3813) + (if (i_5_7703 != 0) { (w_3811 - x_5_7688) } else { (x_5_7688 + 1) }))) < 0.3)) {
                            m_3830.F_.r().seti(((y_6_7684 * w_3811) + (if (i_5_7703 != 0) { ((w_3811 - 1) - x_5_7688) } else { x_5_7688 })), 1);;
                            x_5_7688 = x_5_7688 + 1;
                        }
                        if (x_5_7688 >= w_3811) {
                            break 'c14;
                        }
                        j_4_7709 = 0;;
                        'l16: while ((j_4_7709 < 26) && ((x_5_7688 + j_4_7709) < w_3811)) {
                            c_5_7694 = (if (i_5_7703 != 0) { (((w_3811 - 1) - x_5_7688) - j_4_7709) } else { (x_5_7688 + j_4_7709) });;
                            g_8_7719 = ((0.45 + (self.f_nz_591(((((c_5_7694 as f64) * 0.09) / sx_3809) + ((i_5_7703 * 40) as f64)), ((((y_6_7684 as f64) * 0.34) / sy_3810) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7694 as f64) * 0.3) / sx_3809), ((((y_6_7684 as f64) * 0.8) / sy_3810) + 90.0)) * 0.35));;
                            { let t24 = m_3830.F_.get(); let t25 = ((y_6_7684 * w_3811) + c_5_7694); let t26 = m::max(m_3830.F_.r().get(((y_6_7684 * w_3811) + c_5_7694)), (1.0 - self.f_cl_590_1((((j_4_7709 as f64) - (sx_3809 * ((6.5 * self.f_cl_590_3(g_8_7719, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7684 as f64) / sy_3810) - 25.5) - (2.0 * self.f_nz_591((((c_5_7694 as f64) * 0.1) / sx_3809), 7.0)))))) * self.f_cl_590_1(((((y_6_7684 as f64) / sy_3810) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7709 = j_4_7709 + 1;
                        }
                    }
                    y_6_7684 = y_6_7684 + 1;
                }
            }
            i_5_7703 = i_5_7703 + 1;
        }
        m_3830.c_.set(k_3803.c_.get());;
        p_4_7706 = ((if fl_3814 { (148.0 - (k_3803.f_.get() + 10.0)) } else { (k_3803.f_.get() + 10.0) }) * sx_3809);;
        q_4_7712 = (f_3802.free_.get()[1] - f_3802.free_.get()[0]);;
        f_3802.rest_.set(((((f_3802.free_.get()[0] + f_3802.free_.get()[1]) / 2.0) - p_4_7706) + (((v3_3807 - 0.5) * q_4_7712) * 0.4)));;
        lo_3_7727 = ((f_3802.x1_.get() - (w_3811 as f64)) + 4.0);;
        hi_3_7725 = (f_3802.x0_.get() - 4.0);;
        if !tr(k_3803.c_.get()) {
            lo_3_7727 = { let a_ = f_3802.rest_.get(); hi_3_7725 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3802.rest_.get(), lo_3_7727, hi_3_7725))) as f64); f_3802.rest_.set(t27); };
        m_3830.Y_.set((i64f(m::round(((f_3802.base_.get() - (30.0 * sy_3810)) + ((v2_3806 - 0.5) * 1.6)))) as f64));;
        f_3802.row_.set(0.0);;
        f_3802.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3742: i64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { (a_3743 as f64) } else { (if ((v_3742 as f64) > b_3744) { b_3744 } else { (v_3742 as f64) }) });
    }

    fn f_step_599(&self, f_3836: &R<S19>, w_3837: f64, t_3838: f64) -> R<S19> {
        let mut dt_3839: f64 = f64::NAN;
        let mut u_3840: f64 = f64::NAN;
        let mut i_3841: f64 = f64::NAN;
        let mut p_3842: f64 = f64::NAN;
        let mut a_3843: f64 = f64::NAN;
        let mut m_3844: R<S23> = <R<S23>>::u();
        let mut k_3845: f64 = f64::NAN;
        let mut x_3846: f64 = f64::NAN;
        let mut n_3847: f64 = f64::NAN;
        let mut w_2_7728: f64 = f64::NAN;
        let mut p_2_7729: i64 = 0;
        let mut p_3_7730: f64 = f64::NAN;
        let mut p_4_7731: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7732: i64 = 0;
        let mut a_3_7733: f64 = f64::NAN;
        let mut u_2_7734: f64 = f64::NAN;
        let mut u_3_7735: f64 = f64::NAN;
        let mut u_4_7736: f64 = f64::NAN;
        let mut i_3_7738: i64 = 0;
        let mut k_3_7740: f64 = f64::NAN;
        let mut k_4_7741: f64 = f64::NAN;
        dt_3839 = (t_3838 - f_3836.t_.get());
        f_3836.t_.set(t_3838);;
        if !((dt_3839 > 0.0) && (dt_3839 < 0.3)) {
            dt_3839 = (if (dt_3839 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7728 = self.f_cl_590_0(w_3837, 0.0, 1.0);;
        if !tr(f_3836.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3836.w_.set(t2); t2 }; f_3836.bolt_.set(t1); t1 }; f_3836.flash_.set(t0); };
            if (w_2_7728 < 0.004) {
                f_3836.born_.set(1.0);;
                return f_3836.clone();
            }
            f_3836.on_.set(1.0);;
            {  let t3 = f_3836.storm_.get(); let n_ = t3 + 1.0; f_3836.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3836.id_.get(), f_3836.storm_.get(), f_3836.only_.get()); f_3836.kind_.set(t4); };
            f_3836.side_.set(1.0);;
            f_3836.clk_.set(1e-9);;
            f_3836.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3836.id_.get(), f_3836.storm_.get()) * 1.6)); f_3836.tb_.set(t5); };
            f_3836.ub_.set(9.01);;
            f_3836.bid_.set(-1.0);;
            f_3836.u_.set((if tr(f_3836.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7728) + 1e-9) }));;
            self.f_fit_598(&f_3836);
        }
        m_3844 = f_3836.m_.get();;
        f_3836.born_.set(1.0);;
        p_3842 = (1.0 - w_2_7728);;
        a_3843 = (dt_3839 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3842 - f_3836.u_.get()))))), ((0.03 + (0.7 * (if (f_3836.side_.get() > 0.0) { (1.03 - f_3836.u_.get()) } else { (f_3836.u_.get() + 0.02) }))) + (if (f_3836.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3836.u_.set((if (p_3842 > f_3836.u_.get()) { m::min(p_3842, (f_3836.u_.get() + a_3843)) } else { m::max(p_3842, (f_3836.u_.get() - a_3843)) }));;
        f_3836.w_.set(w_2_7728);;
        u_3840 = self.f_cl_590_1(((f_3836.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3840 >= 0.999) && (w_2_7728 < 0.004)) {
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
        if ((w_2_7728 > 0.8) && (u_3840 < 0.2)) {
            {  let t8 = f_3836.clk_.get(); let t9 = (t8 + dt_3839); f_3836.clk_.set(t9);  };
        }
        {  let t10 = f_3836.ub_.get(); let t11 = (t10 + dt_3839); f_3836.ub_.set(t11);  };
        if (((f_3836.clk_.get() >= f_3836.tb_.get()) && (w_2_7728 > 0.8)) && (u_3840 < 0.2)) {
            i_3841 = ((f_3836.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3836.id_.get() + 5.0), f_3836.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3836.tb_.get(); let t13 = (t12 + self.g_GAP_3713.getf(i_3841)); f_3836.tb_.set(t13);  };
            f_3836.bs_.set(i_3841);;
            f_3836.ub_.set(0.0);;
            k_3845 = f_3836.last_.get();;
            a_2_7732 = 0;;
            'l1: while (a_2_7732 < 6) {
                x_3846 = (0.08 + (0.84 * self.f_hs_588_1(((f_3836.id_.get() + (f_3836.storm_.get() * 7.0)) + ((a_2_7732 * 3) as f64)), f_3836.nb_.get())));;
                if (m::abs((x_3846 - k_3845)) > 0.2) {
                    p_2_7729 = i64f(m::round(((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))) - f_3836.X_.get())));;
                    if (((p_2_7729 > 0) && ((p_2_7729 as f64) < m_3844.w_.get())) && (((m_3844.by_.r().geti(p_2_7729) - m_3844.ty_.r().geti(p_2_7729)) as f64) > (5.0 * m_3844.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7732 = a_2_7732 + 1;
            }
            f_3836.last_.set(x_3846);;
            f_3836.px_.set((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))));;
            p_3_7730 = self.f_cl_590_4(i64f(m::round((f_3836.px_.get() - f_3836.X_.get()))), 0, (m_3844.w_.get() - 1.0));;
            {  let t14 = (if (m_3844.by_.r().getif(p_3_7730) < 0) { (f_3836.base_.get() - (8.0 * m_3844.sy_.get())) } else { ((m_3844.Y_.get() + (m_3844.ty_.r().getif(p_3_7730) as f64)) + (((m_3844.by_.r().getif(p_3_7730) - m_3844.ty_.r().getif(p_3_7730)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3836.nb_.get(), f_3836.id_.get()))))) }); f_3836.py_.set(t14); };
            {  let t15 = f_3836.nb_.get(); let n_ = t15 + 1.0; f_3836.nb_.set(n_);  };
        }
        a_3_7733 = 0.0;;
        f_3836.bolt_.set(1e-9);;
        if (f_3836.ub_.get() < 2.4) {
            p_4_7731 = self.g_PUL_3715.getf(((((f_3836.nb_.get() * 2.0) + f_3836.id_.get()) + f_3836.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                p_4_7731 = self.g_PUL_3715.get(((i32f(f_3836.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7738 = 0;;
            'l2: while (i_3_7738 < p_4_7731.len()) {
                'c2: {
                    u_2_7734 = (f_3836.ub_.get() - p_4_7731.at(i_3_7738)[0]);;
                    if (u_2_7734 < 0.0) {
                        break 'c2;
                    }
                    u_3_7735 = ((if (u_2_7734 < 0.07) { (u_2_7734 / 0.07) } else { m::exp(((-(u_2_7734 - 0.07)) * 4.2)) }) * p_4_7731.at(i_3_7738)[1]);;
                    if (u_3_7735 >= a_3_7733) {
                        a_3_7733 = u_3_7735;;
                        {  let t16 = ((if (((i_3_7738 != 0) && same(f_3836.bid_.get(), f_3836.nb_.get())) && tr(f_3836.pn_.get())) { f_3836.bx_.get() } else { f_3836.px_.get() }) + (((self.f_hs_588_0(f_3836.nb_.get(), i_3_7738) - 0.5) * 17.0) * m_3844.sx_.get())); f_3836.fx_.set(t16); };
                        {  let t17 = (f_3836.py_.get() + (((self.f_hs_588_0(f_3836.nb_.get(), (i_3_7738 + 5)) - 0.5) * 6.0) * m_3844.sy_.get())); f_3836.fy_.set(t17); };
                    }
                }
                i_3_7738 = i_3_7738 + 1;
            }
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                u_4_7736 = ((f_3836.ub_.get() - p_4_7731.at(1)[0]) - 0.03);;
                k_3_7740 = (0.11 + (0.09 * self.f_hs_588_0(f_3836.nb_.get(), 9)));;
                if (u_4_7736 >= 0.0) {
                    f_3836.bolt_.set((if (u_4_7736 < k_3_7740) { 1.0 } else { m::exp(((-(u_4_7736 - k_3_7740)) * 6.0)) }));;
                }
                if (f_3836.bolt_.get() < 0.03) {
                    f_3836.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7741 = (self.f_cl_590_1(((w_2_7728 - 0.7) * 5.0), 0, 1) * f_3836.gain_.get());;
        f_3836.flash_.set((if (a_3_7733 < 0.02) { 1e-9 } else { (a_3_7733 * k_4_7741) }));;
        {  let t18 = f_3836.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7741)); f_3836.bolt_.set(t19);  };
        return f_3836.clone();
    }

    fn f_ease_920(&self, lampOn_6464: i64) {
        let mut late_6465: f64 = f64::NAN;
        late_6465 = (if (self.g_s_5834.r().d[2].get() > 5.0) { 0.09 } else { 0.0 });
        let _ = self.f_go_869_0(Sym(138), self.g_WETS_5866.getf(self.g_pg_5844.get()), late_6465);
        let _ = self.f_go_869_1(Sym(139), (if (self.g_pg_5844.get() == 9.0) { 1 } else { 0 }), late_6465);
        let _ = self.f_go_869_1(Sym(140), (if (self.g_pg_5844.get() == 8.0) { 1 } else { 0 }), late_6465);
        let _ = self.f_go_869_1(Sym(141), (if (self.g_pg_5844.get() == 7.0) { 1 } else { 0 }), late_6465);
        let _ = self.f_go_869_0(Sym(142), (if (self.g_pg_5844.get() == 9.0) { 1.0 } else { (if (self.g_pg_5844.get() == 8.0) { 0.4 } else { 0.0 }) }), (late_6465 * 0.8));
        let _ = self.f_go_869_0(Sym(143), (if (self.g_pg_5844.get() == 9.0) { 1.0 } else { (if (self.g_pg_5844.get() == 8.0) { 0.7 } else { (if (self.g_pg_5844.get() == 6.0) { 0.4 } else { (if (self.g_pg_5844.get() == 5.0) { 0.2 } else { 0.0 }) }) }) }), 0.08);
        let _ = self.f_go_869_0(Sym(89), self.g_WIND_5865.getf(self.g_pg_5844.get()), 0.1);
        let _ = self.f_go_869_0(Sym(67), self.g_AMP_5863.getf(self.g_pg_5844.get()), 1.2);
        let _ = self.f_go_869_0(Sym(144), self.g_FALL_5867.getf(self.g_pg_5844.get()), (if (self.g_s_5834.r().d[2].get() > 4.0) { 0.45 } else { 0.0 }));
        let _ = self.f_go_869_0(Sym(145), self.g_TIDE_5868.getf(self.g_pg_5844.get()), 0.25);
        let _ = self.f_go_869_1(Sym(146), lampOn_6464, 0.4);
        let _ = self.f_go_869_1(Sym(147), (if (tr(self.g_T3_5843.get()) || ((self.g_pg_5844.get() > 3.0) && (self.g_pg_5844.get() < 7.0))) { 1 } else { 0 }), 0.25);
        let _ = self.f_go_869_1(Sym(148), (if (tr(self.g_SMK_5926.getf(self.g_pg_5844.get())) || (tr(self.g_T3_5843.get()) && (self.g_pg_5844.get() != 11.0))) { 1 } else { 0 }), 0.12);
        let _ = self.f_go_869_1(Sym(149), (if (self.g_pg_5844.get() == 11.0) { 1 } else { 0 }), 0.3);
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[30].get(); let t2 = (t1 + (self.g_dt_5837.get() * (0.7 + ((5.0 * self.g_s_5834.r().d[21].get()) * self.g_s_5834.r().d[21].get())))); t0.d[30].set(t2);  };
        { let t3 = self.g_s_5834.get(); let t4 = t3.d[31].get(); let t5 = (t4 + (self.g_dt_5837.get() * 6.5)); t3.d[31].set(t5);  };
        self.g_Q0_5860.set(self.f_by_868(&self.g_PER_5864));;
        self.g_s_5834.r().d[33].set((0.66 - (0.012 * self.g_s_5834.r().d[20].get())));;
        self.g_s_5834.r().d[34].set(((1.12 - (0.034 * self.g_s_5834.r().d[20].get())) - (0.12 * self.g_w_5838.r().get(2))));;
        { let t6 = self.g_s_5834.get(); let t7 = t6.d[9].get(); let t8 = (t7 + (self.f_clamp_828_0(((((if (self.g_T3_5843.get() == 0.0) { 24 } else { (if (self.g_T3_5843.get() == 1.0) { 35 } else { 54 }) }) as f64) - self.g_s_5834.r().d[9].get()) * 0.5), (-3), 3) * self.g_dt_5837.get())); t6.d[9].set(t8);  };
        { let t9 = self.g_s_5834.get(); let t10 = t9.d[10].get(); let t11 = (t10 + (self.f_clamp_828_0(((((if (self.g_T3_5843.get() == 2.0) { 21 } else { (-14) }) as f64) - self.g_s_5834.r().d[10].get()) * 0.5), (-5), 5) * self.g_dt_5837.get())); t9.d[10].set(t11);  };
        if !(self.g_s_5834.r().sfr_.get()).some() {
            { let t12 = self.g_s_5834.get(); let t13 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(150)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(36.0), top_: Cell::new(2.0), base_: Cell::new(27.0), ground_: Cell::new(36.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([6.0, 44.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(151)) })); t12.sfr_.set(t13); };
        }
        let _ = self.f_step_599(&self.g_s_5834.r().sfr_.get(), (1.0 - self.f_sl_873(10)), self.g_t_5836.get());
        self.g_s_5834.r().d[32].set((if tr(self.g_s_5834.r().sfr_.r().on_.get()) { self.g_s_5834.r().sfr_.r().flash_.get() } else { 1e-9 }));;
    }

    fn f_clock_894(&self) {
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[25].get(); let t2 = (t1 + (self.g_dt_5837.get() / self.g_Q0_5860.get())); t0.d[25].set(t2);  };
        { let t3 = self.g_s_5834.get(); let t4 = t3.d[27].get(); let t5 = (t4 + ((self.g_dt_5837.get() * 64.0) / self.g_Q0_5860.get())); t3.d[27].set(t5);  };
        if (self.g_s_5834.r().d[27].get() > 6400.0) {
            { let t6 = self.g_s_5834.get(); let t7 = t6.d[27].get(); let t8 = (t7 - 6400.0); t6.d[27].set(t8);  };
        }
        if (self.g_s_5834.r().d[25].get() >= 1.0) {
            { let t9 = self.g_s_5834.get(); let t10 = t9.d[25].get(); let t11 = (t10 - 1.0); t9.d[25].set(t11);  };
            { let t12 = self.g_s_5834.get(); let t13 = t12.d[26].get(); let n_ = t13 + 1.0; t12.d[26].set(n_);  };
        }
    }

    fn f_mx_832(&self, a_5941: &Arr<f64>, b_5942: &Arr<f64>, t_5943: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5941.get(0) + ((b_5942.get(0) - a_5941.get(0)) * t_5943)), (a_5941.get(1) + ((b_5942.get(1) - a_5941.get(1)) * t_5943)), (a_5941.get(2) + ((b_5942.get(2) - a_5941.get(2)) * t_5943))]);
    }

    fn f_rows_844(&self, st_6012: &Arr<R<S25>>) -> Arr<Arr<f64>> {
        let mut o_6013: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6014: i64 = 0;
        let mut y_6015: i64 = 0;
        o_6013 = Arr::<Arr<f64>>::of(vec![]);
        i_6014 = 0;
        y_6015 = 0;;
        'l1: while (y_6015 < 64) {
            'l2: while ((i_6014 < (st_6012.len() - 2)) && ((y_6015 as f64) >= st_6012.at((i_6014 + 1))._0_.get())) {
                i_6014 = i_6014 + 1;
            }
            let _ = o_6013.clone().push(self.f_mx_832(&st_6012.at(i_6014)._1_.get(), &st_6012.at((i_6014 + 1))._1_.get(), self.f_clamp_828_1((((y_6015 as f64) - st_6012.at(i_6014)._0_.get()) / (st_6012.at((i_6014 + 1))._0_.get() - st_6012.at(i_6014)._0_.get())), 0.0, 1.0)));
            y_6015 = y_6015 + 1;
        }
        return o_6013.clone();
    }

    fn f_sm_830_1(&self, p_5936: i64, a_5937: i64, b_5938: i64) -> f64 {
        let mut t_5939: f64 = f64::NAN;
        t_5939 = self.f_clamp_828_0((((p_5936 - a_5937) as f64) / ((b_5938 - a_5937) as f64)), 0, 1);
        return ((t_5939 * t_5939) * (3.0 - (2.0 * t_5939)));
    }

    fn f_tones_889(&self) {
        let mut y_6215: i64 = 0;
        let mut a_6216: f64 = f64::NAN;
        let mut d_6217: f64 = f64::NAN;
        d_6217 = self.f_by_868(&Arr::<f64>::of(vec![0.5, 0.55, 0.6, 0.4, 0.3, 0.45, 0.4, 0.55, 0.45, 0.5, 0.45, 0.6]));
        y_6215 = 36;;
        'l1: while (y_6215 < 64) {
            a_6216 = (d_6217 * (0.5 + (0.5 * self.f_sm_830_1(y_6215, 36, 50))));;
            { let t0 = y_6215; let t1 = Arr::<Arr<f64>>::of(vec![self.g_sea_5850.r().get(y_6215), self.f_mx_832(&self.g_sea_5850.r().get(y_6215), &self.g_P_5835.r().d[12].get(), a_6216), self.f_mx_832(&self.g_sea_5850.r().get(y_6215), &self.g_P_5835.r().d[13].get(), (a_6216 * 0.9)), (if (y_6215 < 44) { self.f_mx_832(&self.g_sea_5850.r().get(y_6215), &self.g_fo_5861.get(), 0.7) } else { self.g_fo_5861.get() })]); self.g_RW_5895.set(t0, t1); };
            y_6215 = y_6215 + 1;
        }
    }

    fn f_skyFill_876(&self) {
        let l_g_GR_5815 = self.g_GR_5815.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6115: i64 = 0;
        let mut x_6116: i64 = 0;
        let mut u_6117: Arr<f64> = <Arr<f64>>::u();
        let mut i_6118: i64 = 0;
        let mut e_6119: i64 = 0;
        let mut g_6120: f64 = f64::NAN;
        y_6115 = 0;;
        'l1: while (y_6115 < 36) {
            u_6117 = self.g_bg_5849.r().get(y_6115);; i_6118 = ((y_6115 * 128) * 3);; e_6119 = (i_6118 + (128 * 3));; x_6116 = (y_6115 * 128);;
            'l2: while (i_6118 < e_6119) {
                g_6120 = (1.0 + l_g_GR_5815.get(x_6116));;
                l_g_fb_5.set(i_6118, m::min(255.0, (u_6117.get(0) * g_6120)));;
                l_g_fb_5.set((i_6118 + 1), m::min(255.0, (u_6117.get(1) * g_6120)));;
                l_g_fb_5.set((i_6118 + 2), m::min(255.0, (u_6117.get(2) * g_6120)));;
                i_6118 = (i_6118 + 3);; x_6116 = x_6116 + 1;
            }
            y_6115 = y_6115 + 1;
        }
    }

    fn f_hs_831_0(&self, n_5940: f64) -> f64 {
        let mut n_2_8688: f64 = f64::NAN;
        n_2_8688 = (m::sin(((n_5940 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8688 - (i64f(m::floor(n_2_8688)) as f64));
    }

    fn f_hs_831_1(&self, n_5940: i64) -> f64 {
        let mut n_2_8688: f64 = f64::NAN;
        n_2_8688 = (m::sin((((n_5940 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8688 - (i64f(m::floor(n_2_8688)) as f64));
    }

    fn f_q_837(&self, x_5957: f64, y_5958: f64, c_5959: &Arr<f64>, a_5960: f64) {
        let l_g_TM_5781 = self.g_TM_5781.sl();
        let l_g_TB_5780 = self.g_TB_5780.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_5961: i64 = 0;
        let mut i_5962: i64 = 0;
        let mut x_2_8692: i64 = 0;
        let mut y_2_8693: i64 = 0;
        x_2_8692 = i64f(m::floor(x_5957));;
        y_2_8693 = i64f(m::floor(y_5958));;
        if ((((x_2_8692 < 0) || (y_2_8693 < 0)) || (x_2_8692 >= 128)) || (y_2_8693 >= 64)) {
            return;
        }
        n_5961 = ((y_2_8693 * 128) + x_2_8692);
        i_5962 = (n_5961 * 3);
        if (self.g_ton_5782.get() != 0) {
            if !(l_g_TM_5781.geti(n_5961) != 0) {
                if (a_5960 < 1.0) {
                    return;
                }
                l_g_TM_5781.seti(n_5961, 1);;
                if ((x_2_8692 as f64) < self.g_bx0_5783.get()) {
                    self.g_bx0_5783.set((x_2_8692 as f64));;
                }
                if ((x_2_8692 as f64) > self.g_bx1_5784.get()) {
                    self.g_bx1_5784.set((x_2_8692 as f64));;
                }
                if ((y_2_8693 as f64) < self.g_by0_5785.get()) {
                    self.g_by0_5785.set((y_2_8693 as f64));;
                }
                if ((y_2_8693 as f64) > self.g_by1_5786.get()) {
                    self.g_by1_5786.set((y_2_8693 as f64));;
                }
            }
            if (a_5960.is_nan() || (a_5960 >= 1.0)) {
                l_g_TB_5780.set(i_5962, c_5959.get(0));;
                l_g_TB_5780.set((i_5962 + 1), c_5959.get(1));;
                l_g_TB_5780.set((i_5962 + 2), c_5959.get(2));;
            } else {
                if (a_5960 > 0.0) {
                    { let t0 = i_5962; let t1 = l_g_TB_5780.get(t0); let t2 = (t1 + ((c_5959.get(0) - l_g_TB_5780.get(i_5962)) * a_5960)); l_g_TB_5780.set(t0, t2);  };
                    { let t3 = (i_5962 + 1); let t4 = l_g_TB_5780.get(t3); let t5 = (t4 + ((c_5959.get(1) - l_g_TB_5780.get((i_5962 + 1))) * a_5960)); l_g_TB_5780.set(t3, t5);  };
                    { let t6 = (i_5962 + 2); let t7 = l_g_TB_5780.get(t6); let t8 = (t7 + ((c_5959.get(2) - l_g_TB_5780.get((i_5962 + 2))) * a_5960)); l_g_TB_5780.set(t6, t8);  };
                }
            }
        } else {
            if (a_5960.is_nan() || (a_5960 >= 1.0)) {
                l_g_fb_5.set(i_5962, c_5959.get(0));;
                l_g_fb_5.set((i_5962 + 1), c_5959.get(1));;
                l_g_fb_5.set((i_5962 + 2), c_5959.get(2));;
            } else {
                if (a_5960 > 0.0) {
                    { let t9 = i_5962; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_5959.get(0) - (l_g_fb_5.geti(i_5962) as f64)) * a_5960)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (i_5962 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_5959.get(1) - (l_g_fb_5.geti((i_5962 + 1)) as f64)) * a_5960)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (i_5962 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_5959.get(2) - (l_g_fb_5.geti((i_5962 + 2)) as f64)) * a_5960)); l_g_fb_5.set(t15, t17);  };
                }
            }
        }
    }

    fn f_glo_843_0(&self, cx_6001: i64, cy_6002: f64, r_6003: i64, c_6004: &Arr<f64>, a_6005: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6006: Ta<f32> = <Ta<f32>>::u();
        let mut n_6007: i64 = 0;
        let mut x_6008: i64 = 0;
        let mut y_6009: i64 = 0;
        let mut d_6010: f64 = f64::NAN;
        let mut i_6011: i64 = 0;
        let mut cx_2_8709: i64 = 0;
        let mut cy_2_8710: i64 = 0;
        let mut y_3_8712: i64 = 0;
        let mut x_3_8714: i64 = 0;
        let mut d_3_8716: f64 = f64::NAN;
        cx_2_8709 = cx_6001;;
        cy_2_8710 = i64f(m::round(cy_6002));;
        g_6006 = self.g_GM_5793.get((r_6003 as f64));
        n_6007 = ((2 * r_6003) + 1);
        if (a_6005 <= 0.01) {
            return;
        }
        if !g_6006.clone().some() {
            g_6006 = { let t0 = r_6003; let t1 = Ta::<f32>::new(((n_6007 * n_6007) as f64)); self.g_GM_5793.set((t0 as f64), t1.clone()); t1 };;
            y_6009 = (-r_6003);;
            'l1: while (y_6009 <= r_6003) {
                x_6008 = (-r_6003);;
                'l2: while (x_6008 <= r_6003) {
                    d_6010 = m::max(0.0, (1.0 - (m::sqrt((((x_6008 * x_6008) + (y_6009 * y_6009)) as f64)) / (r_6003 as f64))));;
                    g_6006.set(((((y_6009 + r_6003) * n_6007) + x_6008) + r_6003), ((d_6010 * d_6010) * (1.6 - (0.6 * d_6010))));;
                    x_6008 = x_6008 + 1;
                }
                y_6009 = y_6009 + 1;
            }
        }
        y_3_8712 = 0.max((cy_2_8710 - r_6003));;
        'l3: while (y_3_8712 <= (64 - 1).min((cy_2_8710 + r_6003))) {
            x_3_8714 = 0.max((cx_2_8709 - r_6003));;
            'l4: while (x_3_8714 <= (128 - 1).min((cx_2_8709 + r_6003))) {
                'c4: {
                    d_3_8716 = (g_6006.get(((((((y_3_8712 - cy_2_8710) + r_6003) * n_6007) + x_3_8714) - cx_2_8709) + r_6003)) * a_6005);;
                    if !tr(d_3_8716) {
                        break 'c4;
                    }
                    i_6011 = (((y_3_8712 * 128) + x_3_8714) * 3);;
                    { let t2 = i_6011; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6004.get(0) * d_3_8716) * (1.0 - ((l_g_fb_5.geti(i_6011) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6011 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6004.get(1) * d_3_8716) * (1.0 - ((l_g_fb_5.geti((i_6011 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6011 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6004.get(2) * d_3_8716) * (1.0 - ((l_g_fb_5.geti((i_6011 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8714 = x_3_8714 + 1;
            }
            y_3_8712 = y_3_8712 + 1;
        }
    }

    fn f_dsc_840(&self, cx_5979: i64, cy_5980: i64, r_5981: f64, c_5982: &Arr<f64>, a_5983: f64, ymax_5984: i64) {
        let mut y_5985: i64 = 0;
        let mut h_5986: f64 = f64::NAN;
        let mut x_5987: i64 = 0;
        y_5985 = i64f(m::ceil(((cy_5980 as f64) - r_5981)));
        'l1: while ((y_5985 as f64) <= ((cy_5980 as f64) + r_5981)) {
            if (y_5985 > ymax_5984) {
                return;
            }
            h_5986 = m::sqrt(m::max(0.0, ((r_5981 * r_5981) - (((y_5985 - cy_5980) * (y_5985 - cy_5980)) as f64))));
            x_5987 = i64f(m::ceil(((cx_5979 as f64) - h_5986)));
            'l2: while ((x_5987 as f64) <= ((cx_5979 as f64) + h_5986)) {
                self.f_q_837((x_5987 as f64), (y_5985 as f64), &c_5982, a_5983);
                x_5987 = x_5987 + 1;
            }
            y_5985 = y_5985 + 1;
        }
    }

    fn f_bow_881(&self) {
        let mut x_6153: i64 = 0;
        let mut y_6154: i64 = 0;
        let mut u_6155: f64 = f64::NAN;
        y_6154 = 2;;
        'l1: while (y_6154 < 36) {
            x_6153 = 4;;
            'l2: while (x_6153 < 100) {
                u_6155 = (m::sqrt(((((x_6153 - 54) * (x_6153 - 54)) + ((y_6154 - 46) * (y_6154 - 46))) as f64)) - 35.0);;
                if ((u_6155 >= 0.0) && (u_6155 < 6.0)) {
                    self.f_q_837((x_6153 as f64), (y_6154 as f64), &self.g_RB_5886.get(i64f(m::floor(u_6155))), (0.6 * self.f_sm_830_0(self.g_s_5834.r().d[7].get(), 0, 1)));
                }
                x_6153 = x_6153 + 1;
            }
            y_6154 = y_6154 + 1;
        }
    }

    fn f_lights_880(&self) {
        let mut a_6146: f64 = f64::NAN;
        let mut i_6147: i64 = 0;
        let mut x_6148: i64 = 0;
        let mut y_6149: i64 = 0;
        let mut u_6150: f64 = f64::NAN;
        let mut X_6151: i64 = 0;
        let mut c1_6152: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8753: f64 = f64::NAN;
        let mut a_3_8754: i64 = 0;
        let mut x_3_8757: i64 = 0;
        let mut y_3_8759: i64 = 0;
        a_6146 = (self.g_wn_5842.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.7, 0.9, 0.0, 0.3, 0.0, 0.0, 0.7, 0.0, 0.0, 0.3, 0.0])));;
        if (a_6146 > 0.03) {
            i_6147 = 0;;
            'l1: while (i_6147 < 34) {
                x_6148 = i64f(m::floor((self.f_hs_831_0(((i_6147 as f64) * 3.1)) * 128.0)));;
                y_6149 = i64f(m::floor((self.f_hs_831_0(((i_6147 as f64) * 7.7)) * 29.0)));;
                if ((((x_6148 - 21) * (x_6148 - 21)) + ((y_6149 - 21) * (y_6149 - 21))) > 110) {
                    self.f_q_837((x_6148 as f64), (y_6149 as f64), &self.g_snow_5847.get(), ((a_6146 * (0.35 + (0.4 * self.f_hs_831_1(i_6147)))) * (0.85 + (0.15 * m::sin(((self.g_t_5836.get() * 0.7) + ((i_6147 * 2) as f64)))))));
                }
                i_6147 = i_6147 + 1;
            }
        }
        a_2_8753 = ((self.g_wd_5840.get() * self.g_w_5838.r().get(0)) * (1.0 - self.g_s_5834.r().d[8].get()));;
        u_6150 = m::min(1.0, (self.g_sunV_5854.get() * 1.4));;
        if (((a_2_8753 + u_6150) > 0.02) && (self.g_s_5834.r().d[9].get() < 46.0)) {
            self.f_glo_843_0(33, self.g_s_5834.r().d[9].get(), 30, &self.g_low_5846.get(), (0.45 * u_6150));
            c1_6152 = self.f_mx_832(&Arr::<f64>::of(vec![240.0, 84.0, 60.0]), &Arr::<f64>::of(vec![255.0, 236.0, 160.0]), (self.g_wu_5841.get() * self.g_wu_5841.get()));;
            self.f_dsc_840(33, i64f(m::round(self.g_s_5834.r().d[9].get())), 7.4, &self.f_mx_832(&Arr::<f64>::of(vec![240.0, 84.0, 60.0]), &Arr::<f64>::of(vec![255.0, 166.0, 74.0]), self.g_wu_5841.get()), m::min(1.0, (a_2_8753 + u_6150)), (36 - 1));
            self.f_dsc_840(33, i64f(m::round(self.g_s_5834.r().d[9].get())), 6.0, &c1_6152, m::min(1.0, (a_2_8753 + u_6150)), (36 - 1));
        }
        if ((self.g_moonV_5855.get() > 0.02) && (self.g_s_5834.r().d[10].get() > -8.0)) {
            self.f_glo_843_0(21, self.g_s_5834.r().d[10].get(), 24, &self.g_P_5835.r().d[8].get(), (0.5 * self.g_moonV_5855.get()));
            X_6151 = i64f(m::round(self.g_s_5834.r().d[10].get()));;
            y_3_8759 = (-7);;
            'l2: while (y_3_8759 <= 7) {
                x_3_8757 = (-7);;
                'l3: while (x_3_8757 <= 7) {
                    if (((x_3_8757 * x_3_8757) + (y_3_8759 * y_3_8759)) <= 50) {
                        if (((((x_3_8757 as f64) - 3.4) * ((x_3_8757 as f64) - 3.4)) + (((y_3_8759 as f64) + 2.6) * ((y_3_8759 as f64) + 2.6))) > 27.0) {
                            self.f_q_837(((21 + x_3_8757) as f64), ((X_6151 + y_3_8759) as f64), &Arr::<f64>::of(vec![252.0, 246.0, 222.0]), m::min(1.0, (self.g_moonV_5855.get() * 1.7)));
                        }
                    }
                    x_3_8757 = x_3_8757 + 1;
                }
                y_3_8759 = y_3_8759 + 1;
            }
        }
        a_3_8754 = (if ((((tr(self.g_s_5834.r().d[6].get()) && (self.g_T3_5843.get() == 0.0)) && (self.g_pg_5844.get() < 2.0)) && (self.g_s_5834.r().d[5].get() > 14.0)) && (self.g_s_5834.r().d[5].get() < 95.0)) { 1 } else { 0 });;
        { let t0 = self.g_s_5834.get(); let t1 = self.f_clamp_828_1((self.g_s_5834.r().d[7].get() + (if (a_3_8754 != 0) { (self.g_dt_5837.get() / 6.0) } else { ((-self.g_dt_5837.get()) / 10.0) })), 0.0, 1.0); t0.d[7].set(t1); };
        { let t2 = self.g_s_5834.get(); let t3 = self.f_clamp_828_1((self.g_s_5834.r().d[8].get() + (if ((tr(self.g_s_5834.r().d[6].get()) && (self.g_T3_5843.get() == 0.0)) && (self.g_s_5834.r().d[5].get() < 105.0)) { (self.g_dt_5837.get() / 3.0) } else { ((-self.g_dt_5837.get()) / 8.0) })), 0.0, 1.0); t2.d[8].set(t3); };
        if (self.g_s_5834.r().d[7].get() > 0.0) {
            self.f_bow_881();
        }
    }

    fn f_mod_833(&self, a_5944: f64, b_5945: i64) -> f64 {
        return (((a_5944 % (b_5945 as f64)) + (b_5945 as f64)) % (b_5945 as f64));
    }

    fn f_streak_877(&self, X_6121: f64, y_6122: i64, L_6123: i64, c_6124: &Arr<f64>, a_6125: f64, h_6126: i64) {
        let mut x_6127: i64 = 0;
        let mut u_6128: f64 = f64::NAN;
        let mut th_6129: f64 = f64::NAN;
        let mut j_6130: i64 = 0;
        x_6127 = 0.max(i64f(m::floor(X_6121)));;
        'l1: while ((x_6127 as f64) < m::min(128.0, (X_6121 + (L_6123 as f64)))) {
            u_6128 = (((x_6127 as f64) - X_6121) / (L_6123 as f64));;
            th_6129 = ((({ let t0 = h_6126; if (t0 != 0) { t0 } else { 2 } } as f64) * m::pow(m::sin((u_6128 * 3.141592653589793)), 0.5)) + (0.5 * m::sin(((u_6128 * 9.0) + (y_6122 as f64)))));;
            j_6130 = 0;;
            'l2: while ((j_6130 as f64) < th_6129) {
                self.f_q_837((x_6127 as f64), ((y_6122 + j_6130) as f64), &c_6124, a_6125);
                j_6130 = j_6130 + 1;
            }
            x_6127 = x_6127 + 1;
        }
    }

    fn f_heap_878(&self, H0_6131: &Arr<f64>, X_6132: f64, yb_6133: i64, c1_6134: &Arr<f64>, c2_6135: &Arr<f64>, c3_6136: &Arr<f64>) {
        let mut i_6137: i64 = 0;
        let mut x_6138: i64 = 0;
        let mut h_6139: f64 = f64::NAN;
        let mut y_6140: i64 = 0;
        let mut n_6141: i64 = 0;
        let mut k_6142: i64 = 0;
        let mut X_2_8748: i64 = 0;
        n_6141 = 0;
        X_2_8748 = i64f(m::round(X_6132));;
        i_6137 = 0;;
        'l1: while (i_6137 < H0_6131.len()) {
            k_6142 = 0;
            'l2: while ((k_6142 as f64) < H0_6131.get(i_6137)) {
                x_6138 = (X_2_8748 + n_6141);;
                h_6139 = (H0_6131.get((i_6137 + 1)) - ((if ((((k_6142 == 0) && (i_6137 != 0)) && (H0_6131.get((i_6137 - 1)) < H0_6131.get((i_6137 + 1)))) || ((((k_6142 as f64) == (H0_6131.get(i_6137) - 1.0)) && (i_6137 < (H0_6131.len() - 2))) && (H0_6131.get((i_6137 + 3)) < H0_6131.get((i_6137 + 1))))) { 1 } else { 0 }) as f64));;
                y_6140 = 0;;
                'l3: while ((y_6140 as f64) < h_6139) {
                    self.f_q_837((x_6138 as f64), ((yb_6133 - y_6140) as f64), &(if (y_6140 < (2 + i64f(m::floor((self.f_hs_831_0(((i64f(m::floor(((n_6141 as f64) / 6.0))) as f64) * 2.3)) * 2.2))))) { c3_6136.clone() } else { (if (((y_6140 as f64) > ((h_6139 * 0.62) - (self.f_hs_831_1(i64f(m::floor(((n_6141 as f64) / 4.0)))) * 2.0))) || (h_6139 < 3.0)) { c1_6134.clone() } else { (if ((((n_6141 + y_6140) % 13) < 5) && ((y_6140 as f64) > (h_6139 * 0.4))) { c1_6134.clone() } else { c2_6135.clone() }) }) }), f64::NAN);
                    y_6140 = y_6140 + 1;
                }
                k_6142 = k_6142 + 1; n_6141 = n_6141 + 1;
            }
            i_6137 = (i_6137 + 2);;
        }
    }

    fn f_bar_838_0(&self, x_5963: i64, y_5964: i64, w_5965: i64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = x_5963;;
        y_2_8695 = y_5964;;
        w_2_8696 = w_5965;;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_shaft_883(&self, X_6167: f64, c1_6168: &Arr<f64>, c3_6169: &Arr<f64>) {
        let mut i_6170: i64 = 0;
        let mut y_6171: i64 = 0;
        let mut x_6172: i64 = 0;
        let mut h_6173: f64 = f64::NAN;
        let mut n_6174: f64 = f64::NAN;
        let mut y_2_8792: i64 = 0;
        let mut x_3_8794: f64 = f64::NAN;
        y_6171 = 26;;
        'l1: while (y_6171 < 36) {
            x_6172 = 0;;
            'l2: while (x_6172 < 25) {
                self.f_q_837((((x_6172 as f64) + X_6167) + (((y_6171 - 26) as f64) * 0.5)), (y_6171 as f64), &c3_6169, (0.26 * (1.0 - (((y_6171 - 26) as f64) / 12.0))));
                x_6172 = x_6172 + 1;
            }
            y_6171 = y_6171 + 1;
        }
        i_6170 = 0;;
        'l3: while (i_6170 < 9) {
            h_6173 = self.f_hs_831_0((((i_6170 as f64) * 5.7) + 1.0));;
            n_6174 = (4.0 + (6.0 * self.f_hs_831_0(((i_6170 as f64) * 2.9))));;
            x_3_8794 = ((((i_6170 as f64) * 2.8) - 2.0) + (h_6173 * 1.6));;
            y_2_8792 = 26;;
            'l4: while ((y_2_8792 as f64) < (26.0 + n_6174)) {
                if (self.f_mod_833((((y_2_8792 as f64) - (self.g_t_5836.get() * 9.0)) + (h_6173 * 31.0)), (7 + (i_6170 % 3))) < (4.4 + h_6173)) {
                    self.f_q_837((i64f(m::round(((x_3_8794 + X_6167) + (((y_2_8792 - 26) as f64) * 0.5)))) as f64), (y_2_8792 as f64), &c1_6168, (0.8 * (1.0 - ((0.6 * ((y_2_8792 - 26) as f64)) / n_6174))));
                }
                y_2_8792 = y_2_8792 + 1;
            }
            i_6170 = i_6170 + 1;
        }
    }

    fn f_lum_601(&self, c_3881: &Arr<f64>) -> f64 {
        return ((((c_3881.get(0) * 0.3) + (c_3881.get(1) * 0.59)) + (c_3881.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3882: &R<S19>, hw_3883: &Arr<f64>, sky_3884: &Arr<Arr<f64>>, tones_3885: &Arr<Arr<f64>>) {
        let mut c_3886: Ta<f64> = <Ta<f64>>::u();
        let mut i_3887: i64 = 0;
        let mut n_3888: i64 = 0;
        let mut u_3889: f64 = f64::NAN;
        let mut k_3890: i64 = 0;
        let mut a_3891: Arr<f64> = <Arr<f64>>::u();
        let mut b_3892: Arr<f64> = <Arr<f64>>::u();
        let mut s_3893: f64 = f64::NAN;
        let mut g_3894: f64 = f64::NAN;
        let mut u_2_7758: f64 = f64::NAN;
        let mut u_4_7760: f64 = f64::NAN;
        let mut n_2_7762: i64 = 0;
        let mut n_3_7763: i64 = 0;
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
                n_2_7762 = 0;;
                'l3: while (n_2_7762 < 3) {
                    c_3886.set(((i_3887 * 3) + n_2_7762), (((vg(&self.g_RAMP_3712.at(0).at(i_3887), n_2_7762) * hw_3883.get(0)) + (vg(&self.g_RAMP_3712.at(1).at(i_3887), n_2_7762) * hw_3883.get(1))) + (vg(&self.g_RAMP_3712.at(2).at(i_3887), n_2_7762) * hw_3883.get(2))));;
                    n_2_7762 = n_2_7762 + 1;
                }
                if sky_3884.clone().some() {
                    a_3891 = sky_3884.get(0);;
                    b_3892 = sky_3884.get((sky_3884.len() - 1));;
                    f_3882.q_.r().set(0, c_3886.get((i_3887 * 3)));;
                    f_3882.q_.r().set(1, c_3886.get(((i_3887 * 3) + 1)));;
                    f_3882.q_.r().set(2, c_3886.get(((i_3887 * 3) + 2)));;
                    u_2_7758 = ((i_3887 as f64) / 7.0);;
                    g_3894 = (self.f_lum_601(&f_3882.q_.get()) / ((self.f_lum_601(&a_3891) * (1.0 - u_2_7758)) + (self.f_lum_601(&b_3892) * u_2_7758)));;
                    n_3_7763 = 0;;
                    'l4: while (n_3_7763 < 3) {
                        s_3893 = m::min(255.0, (((a_3891.get(n_3_7763) * (1.0 - u_2_7758)) + (b_3892.get(n_3_7763) * u_2_7758)) * g_3894));;
                        { let t0 = ((i_3887 * 3) + n_3_7763); let t1 = c_3886.get(t0); let t2 = (t1 + ((s_3893 - c_3886.get(((i_3887 * 3) + n_3_7763))) * f_3882.tint_.get())); c_3886.set(t0, t2);  };
                        n_3_7763 = n_3_7763 + 1;
                    }
                }
            }
            i_3887 = i_3887 + 1;
        }
        'l5: while (i_3887 < 11) {
            u_4_7760 = vg(&([0.5, 0.85, 1.0]), (i_3887 - 8));;
            c_3886.set((i_3887 * 3), (c_3886.get(21) + ((255.0 - c_3886.get(21)) * u_4_7760)));;
            c_3886.set(((i_3887 * 3) + 1), (c_3886.get(22) + ((251.0 - c_3886.get(22)) * u_4_7760)));;
            c_3886.set(((i_3887 * 3) + 2), (c_3886.get(23) + (((240.0 + (14.0 * hw_3883.get(2))) - c_3886.get(23)) * u_4_7760)));;
            i_3887 = i_3887 + 1;
        }
    }

    fn f_boil_600(&self, f_3848: &R<S19>, hw_3849: &Arr<f64>) {
        let mut m_3850: R<S23> = <R<S23>>::u();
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
        let mut q_2_7745: f64 = f64::NAN;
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
        hu_3878 = hw_3849.get(1);
        hd_3879 = (hw_3849.get(0) + hw_3849.get(2));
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
                    q_2_7745 = (((j_3865 as f64) * s_3853) + (i_3864 as f64));;
                    a_3868 = ((A_3854.getf(q_2_7745) * (1.0 - u_3866)) * (1.0 - v_3867));;
                    b_3869 = ((A_3854.getf((q_2_7745 + 1.0)) * u_3866) * (1.0 - v_3867));;
                    c_3870 = ((A_3854.getf((q_2_7745 + s_3853)) * (1.0 - u_3866)) * v_3867);;
                    d_3871 = ((A_3854.getf(((q_2_7745 + s_3853) + 1.0)) * u_3866) * v_3867);;
                    e_3872 = (((a_3868 + b_3869) + c_3870) + d_3871);;
                    if (e_3872 < 0.05) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    m_3850.a_.r().setf(p_3860, (if (e_3872 > 0.72) { 1.0 } else { ((e_3872 - 0.05) * 1.49) }));;
                    m_3850.t_.r().setf(p_3860, (((((((H_3855.getf(q_2_7745) * a_3868) + (H_3855.getf((q_2_7745 + 1.0)) * b_3869)) + (H_3855.getf((q_2_7745 + s_3853)) * c_3870)) + (H_3855.getf(((q_2_7745 + s_3853) + 1.0)) * d_3871)) * hd_3879) + (((((U_3856.getf(q_2_7745) * a_3868) + (U_3856.getf((q_2_7745 + 1.0)) * b_3869)) + (U_3856.getf((q_2_7745 + s_3853)) * c_3870)) + (U_3856.getf(((q_2_7745 + s_3853) + 1.0)) * d_3871)) * hu_3878)) / e_3872));;
                }
                x_3858 = x_3858 + 1;
            }
            y_3859 = (y_3859 + ((if tr(f_3848.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3848.row_.set(((r_3857 + 1.0) % 3.0));;
        f_3848.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3895: &R<S19>, x_3896: i64) -> f64 {
        return f_3895.ground_.get();
    }

    fn f_rain_604(&self, f_3897: &R<S19>, buf_3898: &Ta<u8>, bw_3899: f64, bh_3900: f64, X_3901: i64, mask_3902: &Arr<f64>) {
        let mut m_3903: R<S23> = <R<S23>>::u();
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
                    n_3917 = m::min((r_3908[2] * m_3903.sy_.get()), ((self.f_gnd_603_0(&f_3897, (x_3906 + X_3901)) - y_3907) + 1.0));;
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
        return self.f_hs_588_0(sd_3926, (50 + { let o_ = r_3937.get(); r_3937.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3951: i64, y_3952: f64, a_3953: f64, f_3920: &R<S19>) {
        if (f_3920.pn_.get() < 200.0) {
            f_3920.pp_.r().setif((f_3920.pn_.get() * 2.0), x_3951);;
            f_3920.pp_.r().setf(((f_3920.pn_.get() * 2.0) + 1.0), y_3952);;
            { let t0 = f_3920.pa_.get(); let t2 = {  let t1 = f_3920.pn_.get(); let n_ = t1 + 1.0; f_3920.pn_.set(n_); t1 }; let t3 = a_3953; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3920: &R<S19>, X_3921: i64, bw_3922: f64, bh_3923: f64, mask_3924: &Arr<f64>) {
        let mut m_3925: R<S23> = <R<S23>>::u();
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
        let mut lean_2_7781: f64 = f64::NAN;
        let mut run_2_7782: i64 = 0;
        let mut x_3_7784: i64 = 0;
        let mut k_3_7786: i64 = 0;
        let mut k_4_7787: f64 = f64::NAN;
        let mut k_5_7788: i64 = 0;
        let mut k_6_7789: i64 = 0;
        let mut k_7_7790: i64 = 0;
        let mut y0_3_7792: f64 = f64::NAN;
        let mut g_3_7794: f64 = f64::NAN;
        let mut n_3_7796: f64 = f64::NAN;
        let mut y_3_7799: f64 = f64::NAN;
        let mut y_4_7800: i64 = 0;
        let mut v_3_7802: f64 = f64::NAN;
        let mut v_4_7803: f64 = f64::NAN;
        let mut xx_2_7804: f64 = f64::NAN;
        let mut d_2_7805: i64 = 0;
        let mut i_3_7807: i64 = 0;
        let mut bn_3_7809: i64 = 0;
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
                g_3932 = self.f_gnd_603_0(&f_3920, x_3929);;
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
        x_3_7784 = best_3945;;
        k_3_7786 = (x_3_7784 - X_3921);;
        y0_3_7792 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3_7786) as f64));;
        g_3_7794 = self.f_gnd_603_0(&f_3920, x_3_7784);;
        f_3920.bx_.set((x_3_7784 as f64));;
        f_3920.by_.set(y0_3_7792);;
        n_3_7796 = (g_3_7794 - y0_3_7792);;
        lean_2_7781 = ((self.f_R_607(sd_3926, &r_3937) - 0.5) * 0.7);;
        v_3_7802 = 0.0;;
        run_2_7782 = 0;;
        xx_3947 = (x_3_7784 as f64);;
        d_3934 = (if (self.f_R_607(sd_3926, &r_3937) < 0.5) { (-1) } else { 1 });;
        y_3_7799 = (y0_3_7792 - 3.0);;
        'l3: while (y_3_7799 < g_3_7794) {
            if ({ let o_ = run_2_7782; run_2_7782 = o_ - 1; o_ } <= 0) {
                d_3934 = (if (m::abs((xx_3947 - (x_3_7784 as f64))) > (3.0 + (n_3_7796 * 0.2))) { (if (xx_3947 > (x_3_7784 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3926, &r_3937) < 0.72) { (-d_3934) } else { d_3934 }) });;
                k_4_7787 = self.f_R_607(sd_3926, &r_3937);;
                v_3_7802 = (((d_3934 as f64) * (if (k_4_7787 < 0.3) { 0.2 } else { (if (k_4_7787 < 0.65) { 0.5 } else { (if (k_4_7787 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7781);;
                run_2_7782 = (if ((v_3_7802 * v_3_7802) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 3.6)))) });;
            }
            i_3927 = i64f(m::round(xx_3947));;
            xx_3947 = self.f_cl_590_0((xx_3947 + v_3_7802), (f_3920.x0_.get() + 1.0), (f_3920.x1_.get() - 2.0));;
            k_5_7788 = i64f(m::round(xx_3947));;
            self.f_put_606(i_3927, y_3_7799, (if (y_3_7799 < y0_3_7792) { (0.35 + (0.2 * ((y_3_7799 - y0_3_7792) + 3.0))) } else { 1.0 }), &f_3920);
            if ((k_5_7788 - i_3927).abs() > 1) {
                bn_3938 = (i_3927 + (if (k_5_7788 > i_3927) { 1 } else { (-1) }));;
                'l4: while (bn_3938 != k_5_7788) {
                    self.f_put_606(bn_3938, y_3_7799, (if (y_3_7799 < y0_3_7792) { 0.4 } else { 1.0 }), &f_3920);
                    bn_3938 = (bn_3938 + (if (k_5_7788 > i_3927) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3943.push([(i_3927 as f64), y_3_7799, v_3_7802]);
            y_3_7799 = y_3_7799 + 1.0;
        }
        bn_3_7809 = (if (n_3_7796 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 2.99)))) });;
        i_3_7807 = 0;;
        'l5: while (i_3_7807 < bn_3_7809) {
            'c5: {
                k_6_7789 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7807 as f64) + (self.f_R_607(sd_3926, &r_3937) * 0.8))) / (bn_3_7809 as f64))) * n_3_7796))));;
                if (k_6_7789 >= (S_3943.len() - 2)) {
                    break 'c5;
                }
                bx_3939 = S_3943.at(k_6_7789)[0];;
                by_3940 = S_3943.at(k_6_7789)[1];;
                d_2_7805 = (if ((i_3_7807 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3926, 3) < 0.5) {
                    d_2_7805 = (-d_2_7805);;
                }
                len_3941 = m::min(((g_3_7794 - 1.0) - by_3940), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3926, &r_3937))) * n_3_7796)))) as f64));;
                v_4_7803 = ((d_2_7805 as f64) * (0.8 + (self.f_R_607(sd_3926, &r_3937) * 0.7)));;
                xx_2_7804 = (bx_3939 + (d_2_7805 as f64));;
                y_4_7800 = 1;;
                'l6: while ((y_4_7800 as f64) <= len_3941) {
                    self.f_put_606(i64f(m::round(xx_2_7804)), (by_3940 + (y_4_7800 as f64)), (0.72 - ((0.5 * (y_4_7800 as f64)) / len_3941)), &f_3920);
                    k_7_7790 = i64f(m::round(xx_2_7804));;
                    xx_2_7804 = (xx_2_7804 + (v_4_7803 * (0.45 + (1.0 * self.f_R_607(sd_3926, &r_3937)))));;
                    if ((((i64f(m::round(xx_2_7804)) - k_7_7790)).abs() > 1) && ((y_4_7800 as f64) < len_3941)) {
                        self.f_put_606((k_7_7790 + d_2_7805), (by_3940 + (y_4_7800 as f64)), (0.66 - ((0.5 * (y_4_7800 as f64)) / len_3941)), &f_3920);
                    }
                    y_4_7800 = y_4_7800 + 1;
                }
            }
            i_3_7807 = i_3_7807 + 1;
        }
    }

    fn f_dot_609(&self, x_3974: i64, y_3975: i64, r_3976: f64, g_3977: f64, bl_3978: f64, a_3979: f64, f_3954: &R<S19>, bh_3957: f64, mask_3960: &Arr<f64>, bw_3956: f64, buf_3955: &Ta<u8>) {
        let mut j_6509: f64 = f64::NAN;
        if ((((((x_3974 as f64) < f_3954.x0_.get()) || ((x_3974 as f64) >= f_3954.x1_.get())) || ((y_3975 as f64) < f_3954.y0_.get())) || ((y_3975 as f64) >= bh_3957)) || (mask_3960.clone().some() && !tr(mask_3960.getf((((y_3975 as f64) * bw_3956) + (x_3974 as f64)))))) {
            return;
        }
        j_6509 = ((((y_3975 as f64) * bw_3956) + (x_3974 as f64)) * 3.0);;
        { let t0 = j_6509; let t1 = buf_3955.getif(t0); let t2 = ((t1 as f64) + ((r_3976 - (buf_3955.getif(j_6509) as f64)) * a_3979)); buf_3955.setf(t0, t2);  };
        { let t3 = (j_6509 + 1.0); let t4 = buf_3955.getif(t3); let t5 = ((t4 as f64) + ((g_3977 - (buf_3955.getif((j_6509 + 1.0)) as f64)) * a_3979)); buf_3955.setf(t3, t5);  };
        { let t6 = (j_6509 + 2.0); let t7 = buf_3955.getif(t6); let t8 = ((t7 as f64) + ((bl_3978 - (buf_3955.getif((j_6509 + 2.0)) as f64)) * a_3979)); buf_3955.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3954: &R<S19>, buf_3955: &Ta<u8>, bw_3956: f64, bh_3957: f64, X_3958: i64, hw_3959: &Arr<f64>, mask_3960: &Arr<f64>) {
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
        let mut q_2_7817: f64 = f64::NAN;
        b_3967 = f_3954.bolt_.get();
        core_3968 = m::min(1.0, (b_3967 * 1.25));
        hr_3969 = (210.0 + (45.0 * hw_3959.get(1)));
        hg_3970 = 200;
        hb_3971 = (255.0 - (40.0 * hw_3959.get(1)));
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
                    q_2_7817 = self.f_cl_590_1(((b_3967 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3962, y_3963, (hr_3969 + ((255.0 - hr_3969) * q_2_7817)), ((hg_3970 as f64) + (((254 - hg_3970) as f64) * q_2_7817)), (hb_3971 + ((246.0 - hb_3971) * q_2_7817)), (core_3968 * a_3964), &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                }
                i_3961 = i_3961 + 1;
            }
            k_3966 = k_3966 + 1;
        }
    }

    fn f_draw_610(&self, f_3980: &R<S19>, buf_3981: &Ta<u8>, bw_3982: f64, bh_3983: f64, hw_3984: &Arr<f64>, sky_3985: &Arr<Arr<f64>>, tones_3986: &Arr<Arr<f64>>, mask_3987: &Arr<f64>) {
        let mut m_3988: R<S23> = <R<S23>>::u();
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
        let mut E_4011: R<S24> = <R<S24>>::u();
        let mut L_4012: f64 = f64::NAN;
        let mut M_4013: f64 = f64::NAN;
        let mut R_4014: f64 = f64::NAN;
        let mut lv_4015: f64 = f64::NAN;
        let mut hz_4016: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7819: f64 = f64::NAN;
        let mut R_2_7820: f64 = f64::NAN;
        let mut x_3_7823: f64 = f64::NAN;
        let mut x_4_7824: f64 = f64::NAN;
        let mut v_3_7826: f64 = f64::NAN;
        let mut v_4_7827: f64 = f64::NAN;
        let mut v_5_7828: f64 = f64::NAN;
        let mut v_6_7829: f64 = f64::NAN;
        let mut v_7_7830: f64 = f64::NAN;
        let mut v_8_7831: f64 = f64::NAN;
        let mut y_3_7833: f64 = f64::NAN;
        let mut y_4_7834: f64 = f64::NAN;
        let mut E_2_7836: R<S24> = <R<S24>>::u();
        let mut q_2_7837: f64 = f64::NAN;
        let mut p_3_7839: f64 = f64::NAN;
        let mut j_3_7842: f64 = f64::NAN;
        let mut i_3_7846: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3980, &hw_3984, &sky_3985, &tones_3986);
        self.f_boil_600(&f_3980, &hw_3984);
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
            R_2_7820 = ((10.0 * m_3988.sy_.get()) + 1.5);;
            y_3995 = 0;;
            'l2: while ((y_3995 as f64) < h_3991) {
                v_3_7826 = ((((y_3995 as f64) + Y_3993) - f_3980.fy_.get()) / R_2_7820);;
                if (v_3_7826 > 0.0) {
                    v_3_7826 = (v_3_7826 * 1.15);;
                }
                m_3988.gy_.r().set(y_3995, m::exp(((-v_3_7826) * v_3_7826)));;
                y_3995 = y_3995 + 1;
            }
        } else {
            F_4008 = 0.0;;
        }
        xa_4006 = m::max((-L_4012), (f_3980.x0_.get() - (X_3992 as f64)));;
        xb_4007 = m::min((w_3990 + M_4013), (f_3980.x1_.get() - (X_3992 as f64)));;
        y_3_7833 = m::max(0.0, (f_3980.y0_.get() - Y_3993));;
        'l3: while (((y_3_7833 < h_3991) && ((y_3_7833 + Y_3993) < f_3980.y1_.get())) && ((y_3_7833 + Y_3993) < bh_3983)) {
            H_4005 = (if hz_4016.clone().some() { (f_3980.haze_.get() * self.f_cl_590_1(((y_3_7833 - (20.0 * m_3988.sy_.get())) / (14.0 * m_3988.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7823 = xa_4006;;
            'l4: while (x_3_7823 < xb_4007) {
                'c4: {
                    e_2_7819 = 0.0;;
                    if ((x_3_7823 < 0.0) || (x_3_7823 >= w_3990)) {
                        E_4011 = m_3988.en_.r().get((if (x_3_7823 < 0.0) { 0 } else { 1 }));;
                        q_4003 = (if (x_3_7823 < 0.0) { (((y_3_7833 * L_4012) - 1.0) - x_3_7823) } else { (((y_3_7833 * M_4013) + x_3_7823) - w_3990) });;
                        if (E_4011.k_.r().getf(q_4003) == 0.0) {
                            break 'c4;
                        }
                        p_3996 = (E_4011.p_.r().getif(q_4003) as f64);;
                        a_3997 = (m_3988.a_.r().getf(p_3996) * E_4011.k_.r().getf(q_4003));;
                        e_2_7819 = E_4011.m_.r().getf((if (x_3_7823 < 0.0) { (-1.0 - x_3_7823) } else { (x_3_7823 - w_3990) }));;
                    } else {
                        p_3996 = ((y_3_7833 * w_3990) + x_3_7823);;
                        a_3997 = m_3988.a_.r().getf(p_3996);;
                        if (Z_4010 > 0.0) {
                            a_3997 = (a_3997 * (1.0 - (Z_4010 * m_3988.F_.r().getf(p_3996))));;
                            if (x_3_7823 < 3.0) {
                                p_3996 = (p_3996 + (3.0 - x_3_7823));;
                            } else {
                                if (x_3_7823 > (w_3990 - 4.0)) {
                                    p_3996 = (p_3996 - ((x_3_7823 - w_3990) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3997 == 0.0) {
                        break 'c4;
                    }
                    j_4001 = ((((y_3_7833 + Y_3993) * bw_3982) + x_3_7823) + (X_3992 as f64));;
                    if (mask_3987.clone().some() && !tr(mask_3987.getf(j_4001))) {
                        break 'c4;
                    }
                    v_4_7827 = (m_3988.t_.r().getf(p_3996) * 7.4);;
                    if (e_2_7819 != 0.0) {
                        v_4_7827 = (v_4_7827 + ((E_4011.v_.r().getf(q_4003) - v_4_7827) * e_2_7819));;
                    }
                    g_3999 = 0.0;;
                    if (F_4008 > 0.0) {
                        g_3999 = (m_3988.gx_.r().getf((x_3_7823 + 50.0)) * m_3988.gy_.r().getf(y_3_7833));;
                        v_4_7827 = (v_4_7827 + ((F_4008 * ((g_3999 * (2.1 + (0.5 * v_4_7827))) + 0.45)) * (if tr(lv_4015) { 0.55 } else { 1.0 })));;
                        g_3999 = (g_3999 * (F_4008 * 0.35));;
                    }
                    if tr(lv_4015) {
                        if (a_3997 < 0.5) {
                            break 'c4;
                        }
                        a_3997 = 1.0;;
                        v_5_7828 = ((((i64f(m::floor(((v_4_7827 / 8.0) * lv_4015))) as f64) + 0.5) / lv_4015) * 7.99);;
                        if ((v_5_7828 > 7.99) && (F_4008 == 0.0)) {
                            v_5_7828 = 7.99;;
                        }
                        k_4002 = (v_5_7828 - ((i32f(v_5_7828) | i32i(0)) as f64));;
                        i_4000 = (i32f(v_5_7828) | i32i(0));;
                    } else {
                        i_4000 = (i32f(v_4_7827) | i32i(0));;
                        v_4_7827 = (v_4_7827 - (i_4000 as f64));;
                        k_4002 = (if (i_4000 > 6) { v_4_7827 } else { (if (v_4_7827 > 0.68) { ((v_4_7827 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7829 = (c_3989.getf(q_4003) + ((c_3989.getf((q_4003 + 3.0)) - c_3989.getf(q_4003)) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_6_7829 = (v_6_7829 + ((hz_4016.get(0) - v_6_7829) * n_4004));;
                    }
                    { let t0 = j_4001; let t1 = buf_3981.getif(t0); let t2 = ((t1 as f64) + ((v_6_7829 - (buf_3981.getif(j_4001) as f64)) * a_3997)); buf_3981.setf(t0, t2);  };
                    v_7_7830 = (c_3989.getf((q_4003 + 1.0)) + ((c_3989.getf((q_4003 + 4.0)) - c_3989.getf((q_4003 + 1.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_7_7830 = (v_7_7830 + ((hz_4016.get(1) - v_7_7830) * n_4004));;
                    }
                    { let t3 = (j_4001 + 1.0); let t4 = buf_3981.getif(t3); let t5 = ((t4 as f64) + ((v_7_7830 - (buf_3981.getif((j_4001 + 1.0)) as f64)) * a_3997)); buf_3981.setf(t3, t5);  };
                    v_8_7831 = (c_3989.getf((q_4003 + 2.0)) + ((c_3989.getf((q_4003 + 5.0)) - c_3989.getf((q_4003 + 2.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_8_7831 = (v_8_7831 + ((hz_4016.get(2) - v_8_7831) * n_4004));;
                    }
                    { let t6 = (j_4001 + 2.0); let t7 = buf_3981.getif(t6); let t8 = ((t7 as f64) + ((v_8_7831 - (buf_3981.getif((j_4001 + 2.0)) as f64)) * a_3997)); buf_3981.setf(t6, t8);  };
                }
                x_3_7823 = x_3_7823 + 1.0;
            }
            y_3_7833 = y_3_7833 + 1.0;
        }
        if ((m_3988.c_.get() == 2.0) && (Y_3993 > f_3980.y0_.get())) {
            y_4_7834 = f_3980.y0_.get();;
            'l5: while (y_4_7834 < Y_3993) {
                x_4_7824 = f_3980.x0_.get();;
                'l6: while (x_4_7824 < f_3980.x1_.get()) {
                    'c6: {
                        p_3_7839 = (x_4_7824 - (X_3992 as f64));;
                        if ((p_3_7839 < (-L_4012)) || (p_3_7839 >= (w_3990 + M_4013))) {
                            break 'c6;
                        }
                        if ((p_3_7839 < 0.0) || (p_3_7839 >= w_3990)) {
                            E_2_7836 = m_3988.en_.r().get((if (p_3_7839 < 0.0) { 0 } else { 1 }));;
                            q_2_7837 = (if (p_3_7839 < 0.0) { (-1.0 - p_3_7839) } else { (p_3_7839 - w_3990) });;
                            if ((E_2_7836.k_.r().getf(q_2_7837) * m_3988.a_.r().get(E_2_7836.p_.r().getif(q_2_7837))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3988.a_.r().getf(p_3_7839) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7842 = (((y_4_7834 * bw_3982) + x_4_7824) * 3.0);;
                        if (mask_3987.clone().some() && !tr(mask_3987.getf((j_3_7842 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7846 = (((Y_3993 * bw_3982) + x_4_7824) * 3.0);;
                        buf_3981.setif(j_3_7842, buf_3981.getif(i_3_7846));;
                        buf_3981.setif((j_3_7842 + 1.0), buf_3981.getif((i_3_7846 + 1.0)));;
                        buf_3981.setif((j_3_7842 + 2.0), buf_3981.getif((i_3_7846 + 2.0)));;
                    }
                    x_4_7824 = x_4_7824 + 1.0;
                }
                y_4_7834 = y_4_7834 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3714.getf(f_3980.bs_.get())) && (f_3980.ub_.get() < 0.3)) && !same(f_3980.bid_.get(), f_3980.nb_.get())) {
            self.f_forge_605(&f_3980, X_3992, bw_3982, bh_3983, &mask_3987);
        }
        if (f_3980.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, &hw_3984, &mask_3987);
        }
    }

    fn f_hl_835_0(&self, n_5949: i64) -> f64 {
        let mut v_5950: f64 = f64::NAN;
        v_5950 = self.g_HL_5777.get((n_5949 as f64));
        return (if v_5950.is_nan() { { let t0 = n_5949; let t1 = self.f_hs_831_1(n_5949); self.g_HL_5777.set((t0 as f64), t1); t1 } } else { v_5950 });
    }

    fn f_lerp_829(&self, a_5933: f64, b_5934: f64, t_5935: f64) -> f64 {
        return (a_5933 + ((b_5934 - a_5933) * t_5935));
    }

    fn f_noise_836(&self, x_5951: f64, y_5952: f64) -> f64 {
        let mut i_5953: i64 = 0;
        let mut j_5954: i64 = 0;
        let mut u_5955: f64 = f64::NAN;
        let mut v_5956: f64 = f64::NAN;
        let mut u_2_8690: f64 = f64::NAN;
        let mut v_2_8691: f64 = f64::NAN;
        i_5953 = i64f(m::floor(x_5951));
        j_5954 = i64f(m::floor(y_5952));
        u_5955 = (x_5951 - (i_5953 as f64));
        v_5956 = (y_5952 - (j_5954 as f64));
        u_2_8690 = ((u_5955 * u_5955) * (3.0 - (2.0 * u_5955)));;
        v_2_8691 = ((v_5956 * v_5956) * (3.0 - (2.0 * v_5956)));;
        return self.f_lerp_829(self.f_lerp_829(self.f_hl_835_0((i_5953 + (j_5954 * 57))), self.f_hl_835_0(((i_5953 + 1) + (j_5954 * 57))), u_2_8690), self.f_lerp_829(self.f_hl_835_0(((i_5953 + (j_5954 * 57)) + 57)), self.f_hl_835_0(((i_5953 + 58) + (j_5954 * 57))), u_2_8690), v_2_8691);
    }

    fn f_blackMass_884(&self, a_6175: f64) {
        let mut VN_6176: Arr<f64> = <Arr<f64>>::u();
        let mut x_6177: i64 = 0;
        let mut y_6178: i64 = 0;
        let mut b_6179: f64 = f64::NAN;
        let mut up_6180: f64 = f64::NAN;
        let mut c1_6181: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6182: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6183: Arr<f64> = <Arr<f64>>::u();
        let mut gap_6184: Arr<f64> = <Arr<f64>>::u();
        let mut d_6185: i64 = 0;
        let mut v_6186: f64 = f64::NAN;
        let mut x_2_8797: i64 = 0;
        let mut b_3_8799: f64 = f64::NAN;
        let mut y_3_8801: i64 = 0;
        let mut v_2_8802: f64 = f64::NAN;
        let mut d_2_8804: f64 = f64::NAN;
        VN_6176 = Arr::<f64>::of(vec![]);
        up_6180 = (a_6175 * 46.0);
        c1_6181 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_ik_5845.get(), 0.25);
        c2_6182 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[6].get(), 0.8);
        c3_6183 = self.g_P_5835.r().d[7].get();
        gap_6184 = self.f_mx_832(&self.g_P_5835.r().d[8].get(), &(if (self.g_wd_5840.get() > 0.5) { Arr::<f64>::of(vec![240.0, 206.0, 120.0]) } else { self.g_low_5846.get() }), (((self.g_wd_5840.get() * 0.8) + (self.g_wu_5841.get() * 0.4)) + (self.g_wn_5842.get() * 0.05)));
        x_6177 = 0;;
        'l1: while (x_6177 < 72) {
            b_6179 = (32.0 + ((self.f_hs_831_0(((i64f(m::floor(((x_6177 as f64) / 5.0))) as f64) * 3.1)) - 0.5) * 2.4));;
            y_6178 = 28;;
            'l2: while (y_6178 < 36) {
                self.f_q_837((x_6177 as f64), (y_6178 as f64), &gap_6184, (((1.0 - a_6175) * (if ((y_6178 as f64) < (b_6179 - 1.0)) { 0.55 } else { 1.0 })) * self.f_sm_830_1((72 - x_6177), 0, 26)));
                y_6178 = y_6178 + 1;
            }
            x_6177 = x_6177 + 1;
        }
        x_2_8797 = 0;;
        'l3: while (x_2_8797 < 128) {
            v_6186 = (((x_2_8797 as f64) + (self.g_s_5834.r().d[30].get() * 0.5)) / 5.0);;
            d_6185 = i64f(m::floor(v_6186));;
            b_3_8799 = (((((30.0 + ((self.f_hs_831_0(((d_6185 as f64) * 1.9)) - 0.5) * 3.4)) + (if (self.f_mod_833(v_6186, 1) < 0.4) { 0.8 } else { 0.0 })) - (1.6 * self.f_sm_830_1(x_2_8797, 6, 26))) + (5.0 * self.f_sm_830_1(x_2_8797, 48, 74))) - up_6180);;
            y_3_8801 = 0;;
            'l4: while (((y_3_8801 as f64) < b_3_8799) && (y_3_8801 < 36)) {
                d_2_8804 = (b_3_8799 - (y_3_8801 as f64));;
                if (((x_2_8797 % 2) == 0) || (VN_6176.get(y_3_8801).is_nan())) {
                    { let t0 = y_3_8801; let t1 = (self.f_noise_836(((((x_2_8797 as f64) + ((y_3_8801 as f64) * 2.6)) - (self.g_s_5834.r().d[30].get() * 0.9)) / 36.0), ((((y_3_8801 as f64) - ((x_2_8797 as f64) * 0.13)) / 5.2) + 7.0)) + (0.1 * (1.0 - ((x_2_8797 as f64) / 128.0)))); VN_6176.set(t0, t1); };
                }
                v_2_8802 = VN_6176.get(y_3_8801);;
                self.f_q_837((x_2_8797 as f64), (y_3_8801 as f64), &(if (d_2_8804 < 2.6) { c1_6181.clone() } else { (if (v_2_8802 < 0.45) { c1_6181.clone() } else { (if (v_2_8802 < 0.62) { c2_6182.clone() } else { c3_6183.clone() }) }) }), f64::NAN);
                y_3_8801 = y_3_8801 + 1;
            }
            x_2_8797 = x_2_8797 + 1;
        }
    }

    fn f_heavens_882(&self) {
        let mut a_6156: f64 = f64::NAN;
        let mut i_6157: i64 = 0;
        let mut x_6158: i64 = 0;
        let mut y_6159: f64 = f64::NAN;
        let mut u_6160: Arr<f64> = <Arr<f64>>::u();
        let mut X_6161: f64 = f64::NAN;
        let mut c1_6162: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6163: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6164: Arr<f64> = <Arr<f64>>::u();
        let mut h_6165: f64 = f64::NAN;
        let mut j_6166: i64 = 0;
        let mut c1_2_8764: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8765: f64 = f64::NAN;
        let mut a_3_8766: f64 = f64::NAN;
        let mut a_4_8767: f64 = f64::NAN;
        let mut a_5_8768: f64 = f64::NAN;
        let mut a_6_8769: f64 = f64::NAN;
        let mut a_7_8770: f64 = f64::NAN;
        let mut a_8_8771: Arr<f64> = <Arr<f64>>::u();
        let mut a_9_8772: f64 = f64::NAN;
        let mut u_3_8774: f64 = f64::NAN;
        let mut u_4_8775: Arr<f64> = <Arr<f64>>::u();
        let mut u_5_8776: Arr<f64> = <Arr<f64>>::u();
        let mut u_6_8777: Arr<f64> = <Arr<f64>>::u();
        let mut X_3_8779: f64 = f64::NAN;
        let mut x_3_8782: i64 = 0;
        let mut x_4_8783: i64 = 0;
        let mut y_3_8785: i64 = 0;
        let mut y_4_8786: i64 = 0;
        let mut y_5_8787: i64 = 0;
        let mut h_3_8789: f64 = f64::NAN;
        let mut h_4_8790: f64 = f64::NAN;
        self.f_lights_880();
        c1_6162 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[8].get(), 0.12), &self.g_low_5846.get(), (0.4 * self.g_wu_5841.get()));;
        c2_6163 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[6].get(), 0.38), &self.g_low_5846.get(), (0.25 * self.g_wu_5841.get()));;
        c3_6164 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[6].get(), 0.7), &self.g_low_5846.get(), (0.22 * self.g_wu_5841.get()));;
        a_6156 = self.g_w_5838.r().get(0);;
        if (a_6156 > 0.02) {
            u_6160 = self.f_mx_832(&self.g_P_5835.r().d[8].get(), &self.g_snow_5847.get(), 0.5);;
            self.f_streak_877((self.f_mod_833((40.0 + (self.g_s_5834.r().d[30].get() * 0.7)), 190) - 50.0), 29, 40, &u_6160, (0.6 * a_6156), 2);
            self.f_streak_877((self.f_mod_833((130.0 + (self.g_s_5834.r().d[30].get() * 0.6)), 190) - 50.0), 25, 30, &u_6160, (0.5 * a_6156), 1);
            self.f_streak_877((self.f_mod_833((100.0 + (self.g_s_5834.r().d[30].get() * 0.5)), 190) - 50.0), 20, 44, &u_6160, (0.4 * a_6156), 2);
        }
        a_2_8765 = self.f_sl_873(1);;
        if (a_2_8765 < 0.99) {
            X_6161 = (self.g_s_5834.r().d[30].get() * 0.35);;
            self.f_heap_878(&self.g_HP1_5882, ((self.f_mod_833((X_6161 + 52.0), 240) - 72.0) - (a_2_8765 * 90.0)), 31, &c1_6162, &c2_6163, &c3_6164);
            self.f_heap_878(&self.g_HP2_5883, ((self.f_mod_833(((X_6161 * 0.7) + 118.0), 200) - 40.0) + (a_2_8765 * 140.0)), 33, &c2_6163, &c2_6163, &c3_6164);
        }
        a_3_8766 = self.g_w_5838.r().get(2);;
        if (a_3_8766 > 0.02) {
            i_6157 = 0;;
            'l1: while (i_6157 < 4) {
                u_3_8774 = (self.f_mod_833((((i_6157 * 61) as f64) + (self.g_s_5834.r().d[30].get() * (1.5 + ((i_6157 as f64) * 0.2)))), 210) - 60.0);;
                x_6158 = 0;;
                'l2: while (x_6158 < (34 + (i_6157 * 5))) {
                    y_6159 = (vg(&([27.0, 21.0, 32.0, 17.0]), i_6157) - ((x_6158 as f64) * 0.07));;
                    h_6165 = ((3.4 * m::pow(((x_6158 as f64) / ((34 + (i_6157 * 5)) as f64)), 0.7)) - (if (self.f_hs_831_1((i64f(m::floor(((x_6158 as f64) / 3.0))) + (i_6157 * 9))) < 0.35) { 1.4 } else { 0.0 }));;
                    if (x_6158 > (30 + (i_6157 * 5))) {
                        h_6165 = (h_6165 - (((x_6158 - 30) - (i_6157 * 5)) as f64));;
                    }
                    j_6166 = 0;;
                    'l3: while ((j_6166 as f64) < h_6165) {
                        self.f_q_837((u_3_8774 + (x_6158 as f64)), (y_6159 - (j_6166 as f64)), &(if (j_6166 > 1) { c1_6162.clone() } else { c2_6163.clone() }), (0.9 * a_3_8766));
                        j_6166 = j_6166 + 1;
                    }
                    x_6158 = x_6158 + 1;
                }
                i_6157 = i_6157 + 1;
            }
        }
        a_4_8767 = self.g_w_5838.r().get(3);;
        if (a_4_8767 > 0.02) {
            u_4_8775 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[6].get(), 0.4);;
            x_3_8782 = 0;;
            'l4: while (x_3_8782 < 128) {
                h_3_8789 = ((5.0 + (1.6 * m::sin((((x_3_8782 as f64) * 0.031) + (self.g_s_5834.r().d[30].get() * 0.06))))) + (0.8 * m::sin(((x_3_8782 as f64) * 0.083))));;
                y_3_8785 = 0;;
                'l5: while ((y_3_8785 as f64) < h_3_8789) {
                    self.f_q_837((x_3_8782 as f64), (y_3_8785 as f64), &self.g_P_5835.r().d[5].get(), (0.7 * a_4_8767));
                    y_3_8785 = y_3_8785 + 1;
                }
                x_3_8782 = x_3_8782 + 1;
            }
            self.f_streak_877((self.f_mod_833((150.0 + (self.g_s_5834.r().d[30].get() * 0.5)), 230) - 90.0), 12, 80, &u_4_8775, (0.6 * a_4_8767), 2);
            self.f_streak_877((self.f_mod_833((60.0 + (self.g_s_5834.r().d[30].get() * 0.6)), 230) - 90.0), 23, 66, &u_4_8775, (0.5 * a_4_8767), 3);
            self.f_streak_877((self.f_mod_833((190.0 + (self.g_s_5834.r().d[30].get() * 0.4)), 230) - 90.0), 29, 84, &u_4_8775, (0.4 * a_4_8767), 2);
            if (self.g_wu_5841.get() > 0.02) {
                y_4_8786 = 0;;
                'l6: while (y_4_8786 < 3) {
                    self.f_bar_838_0((6 + (y_4_8786 * 5)), (32 + y_4_8786), (46 - (y_4_8786 * 6)), 1, &self.f_mx_832(&self.g_low_5846.get(), &Arr::<f64>::of(vec![255.0, 110.0, 60.0]), 0.3), ((0.85 * a_4_8767) * self.g_wu_5841.get()));
                    y_4_8786 = y_4_8786 + 1;
                }
            }
        }
        a_5_8768 = self.g_w_5838.r().get(9);;
        if (a_5_8768 > 0.02) {
            u_5_8776 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_WHITE_5833, (0.3 * self.g_wd_5840.get()));;
            self.f_streak_877((self.f_mod_833((20.0 + (self.g_s_5834.r().d[30].get() * 0.4)), 250) - 100.0), 19, 90, &u_5_8776, (0.5 * a_5_8768), 3);
            self.f_streak_877((self.f_mod_833((150.0 + (self.g_s_5834.r().d[30].get() * 0.4)), 250) - 100.0), 28, 74, &u_5_8776, (0.4 * a_5_8768), 2);
            self.f_streak_877((self.f_mod_833((90.0 + (self.g_s_5834.r().d[30].get() * 0.3)), 250) - 100.0), 5, 96, &self.g_P_5835.r().d[5].get(), (0.35 * a_5_8768), 3);
        }
        a_6_8769 = m::max(m::max(self.g_w_5838.r().get(5), (0.5 * self.g_w_5838.r().get(6))), (0.6 * self.g_w_5838.r().get(8)));;
        u_6_8777 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_ik_5845.get(), 0.22);;
        if (a_6_8769 > 0.02) {
            x_4_8783 = 0;;
            'l7: while (x_4_8783 < 128) {
                h_4_8790 = (((6.0 + (2.0 * m::sin((((x_4_8783 as f64) * 0.041) + (self.g_s_5834.r().d[30].get() * 0.05))))) + (if (self.g_w_5838.r().get(8) > 0.3) { (2.0 * m::sin(((x_4_8783 as f64) * 0.09))) } else { 0.0 })) * a_6_8769);;
                y_5_8787 = 0;;
                'l8: while ((y_5_8787 as f64) < (h_4_8790 + 7.0)) {
                    self.f_q_837((x_4_8783 as f64), (y_5_8787 as f64), &u_6_8777, ((if ((y_5_8787 as f64) < h_4_8790) { 0.66 } else { (if ((y_5_8787 as f64) < (h_4_8790 + 3.0)) { 0.36 } else { 0.16 }) }) * a_6_8769));
                    y_5_8787 = y_5_8787 + 1;
                }
                x_4_8783 = x_4_8783 + 1;
            }
        }
        a_7_8770 = self.f_sl_873(7);;
        if (a_7_8770 < 0.99) {
            X_3_8779 = (-30.0 - (a_7_8770 * 60.0));;
            self.f_shaft_883(((-a_7_8770) * 60.0), &c1_6162, &c3_6164);
            self.f_heap_878(&self.g_HP3_5884, X_3_8779, 26, &c1_6162, &self.f_mx_832(&c2_6163, &self.g_P_5835.r().d[6].get(), 0.35), &self.f_mx_832(&c3_6164, &self.g_P_5835.r().d[5].get(), 0.6));
        }
        if tr(self.g_s_5834.r().sfr_.r().on_.get()) {
            self.g_SHW_5888.set(0, self.g_wd_5840.get());;
            self.g_SHW_5888.set(1, self.g_wu_5841.get());;
            self.g_SHW_5888.set(2, self.g_wn_5842.get());;
            a_8_8771 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &Arr::<f64>::of(vec![(70.0 + (22.0 * self.g_wd_5840.get())), (50.0 + (56.0 * self.g_wd_5840.get())), (116.0 + (68.0 * self.g_wd_5840.get()))]), 0.82);;
            if (self.g_wn_5842.get() > 0.3) {
                a_8_8771 = self.f_mx_832(&a_8_8771, &self.g_ik_5845.get(), (0.3 * self.g_wn_5842.get()));;
            }
            c1_2_8764 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[7].get(), (0.04 + (0.26 * self.g_wn_5842.get()))), &self.g_low_5846.get(), (0.42 * self.g_wu_5841.get()));;
            self.f_draw_610(&self.g_s_5834.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_SHW_5888, &Arr::<Arr<f64>>::of(vec![self.g_P_5835.r().d[5].get(), self.g_P_5835.r().d[7].get()]), &Arr::<Arr<f64>>::of(vec![self.f_mx_832(&a_8_8771, &self.g_ik_5845.get(), 0.16), a_8_8771.clone(), self.f_mx_832(&a_8_8771, &c1_2_8764, 0.4), self.f_mx_832(&a_8_8771, &c1_2_8764, 0.72), c1_2_8764.clone()]), &<Arr<f64>>::u());
        }
        a_9_8772 = self.f_sl_873(11);;
        if (a_9_8772 < 0.99) {
            self.f_blackMass_884(a_9_8772);
        }
    }

    fn f_banks_914(&self, near_6418: i64) {
        let mut a_6419: f64 = f64::NAN;
        let mut c_6420: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6421: Arr<f64> = <Arr<f64>>::u();
        let mut B_6422: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut i_6423: i64 = 0;
        let mut b_6424: [f64; 5] = <[f64; 5]>::u();
        let mut X_6425: f64 = f64::NAN;
        let mut x_6426: i64 = 0;
        let mut y_6427: i64 = 0;
        let mut u_6428: f64 = f64::NAN;
        let mut h_6429: f64 = f64::NAN;
        a_6419 = self.g_w_5838.r().get(4);
        c_6420 = self.f_mx_832(&self.g_P_5835.r().d[8].get(), &self.g_P_5835.r().d[7].get(), (if (near_6418 != 0) { 0.25 } else { 0.1 }));
        hi_6421 = self.f_mx_832(&c_6420, &self.g_WHITE_5833, ((0.25 * self.g_wd_5840.get()) + 0.08));
        B_6422 = (if (near_6418 != 0) { Arr::<[f64; 5]>::of(vec![[20.0, 45.0, 84.0, 4.0, 2.4], [120.0, 53.0, 104.0, 5.0, 1.7], [70.0, 38.0, 46.0, 3.0, 2.9]]) } else { Arr::<[f64; 5]>::of(vec![[10.0, 27.0, 80.0, 4.0, 0.9], [96.0, 31.0, 90.0, 5.0, 0.7], [150.0, 20.0, 60.0, 3.0, 1.1]]) });
        if (a_6419 < 0.02) {
            return;
        }
        i_6423 = 0;;
        'l1: while (i_6423 < 3) {
            b_6424 = B_6422.get(i_6423);;
            X_6425 = (self.f_mod_833(((b_6424[0] + (self.g_t_5836.get() * b_6424[4])) + 110.0), 250) - 110.0);;
            x_6426 = 0.max(i64f(m::floor(X_6425)));;
            'l2: while ((x_6426 as f64) < m::min(128.0, (X_6425 + b_6424[2]))) {
                u_6428 = (((x_6426 as f64) - X_6425) / b_6424[2]);;
                h_6429 = ((b_6424[3] * m::min(1.0, (m::min(u_6428, (1.0 - u_6428)) * 5.0))) + (0.8 * m::sin((((x_6426 as f64) * 0.11) + ((i_6423 * 2) as f64)))));;
                y_6427 = 0;;
                'l3: while ((y_6427 as f64) < h_6429) {
                    self.f_q_837((x_6426 as f64), ((b_6424[1] + (y_6427 as f64)) - (h_6429 * 0.4)), &(if (y_6427 < 1) { hi_6421.clone() } else { c_6420.clone() }), ((if ((near_6418 != 0) && (x_6426 > 74)) { 0.5 } else { 0.74 }) * a_6419));
                    y_6427 = y_6427 + 1;
                }
                x_6426 = x_6426 + 1;
            }
            i_6423 = i_6423 + 1;
        }
    }

    fn f_islands_885(&self) {
        let mut az_6187: f64 = f64::NAN;
        let mut i_6188: i64 = 0;
        let mut m_6189: [f64; 3] = <[f64; 3]>::u();
        let mut c_6190: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sc_6191: Arr<f64> = <Arr<f64>>::u();
        let mut y_6192: i64 = 0;
        let mut u_6193: f64 = f64::NAN;
        let mut i_2_8806: i64 = 0;
        let mut m_3_8808: f64 = f64::NAN;
        az_6187 = self.f_by_868(&Arr::<f64>::of(vec![0.5, 0.42, 0.36, 0.5, 0.97, 0.75, 0.85, 0.4, 0.7, 0.5, 0.42, 0.55]));
        c_6190 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[11].get(), &self.g_P_5835.r().d[13].get(), 0.3), &self.g_bg_5849.r().get(34), (az_6187 * 0.8)), self.f_mx_832(&self.g_P_5835.r().d[10].get(), &self.g_bg_5849.r().get(32), m::min(1.0, ((az_6187 * 0.6) + 0.4)))]);
        sc_6191 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_bg_5849.r().get(34), (az_6187 * 0.5));
        i_6188 = (self.g_ISL_5824.len() - 1);;
        'l1: while (i_6188 >= 0) {
            m_6189 = self.g_ISL_5824.get(i_6188);;
            y_6192 = 0;;
            'l2: while ((y_6192 as f64) < m_6189[1]) {
                self.f_q_837(m_6189[0], (((36 - 1) - y_6192) as f64), &(if ((((self.g_s_5834.r().d[16].get() > 0.4) && ((y_6192 as f64) == (m_6189[1] - 1.0))) && (m_6189[1] > 2.0)) && !tr(m_6189[2])) { sc_6191.clone() } else { c_6190.getf(m_6189[2]) }), f64::NAN);
                y_6192 = y_6192 + 1;
            }
            i_6188 = i_6188 - 1;
        }
        self.f_bar_838_0(4, (36 - 6), 1, 4, &self.f_mx_832(&self.g_snow_5847.get(), &self.g_bg_5849.r().get(34), (0.3 + (0.6 * self.g_w_5838.r().get(4)))), f64::NAN);
        u_6193 = (self.g_s_5834.r().d[12].get() * (1.0 - (0.6 * self.g_w_5838.r().get(4))));;
        if (u_6193 > 0.02) {
            m_3_8808 = (0.25 + (0.75 * m::sq((0.5 + (0.5 * m::sin((self.g_t_5836.get() * 0.8)))))));;
            self.f_q_837(4.0, ((36 - 6) as f64), &self.g_LAMP_5832, u_6193);
            let _ = self.g_GL_5848.r().push(R::new(S21 { _0_: Cell::new(4.0), _1_: Cell::new(((36 - 6) as f64)), _2_: Cell::new(7.0), _3_: JC::new(self.g_LAMP_5832.clone()), _4_: Cell::new(((0.75 * u_6193) * m_3_8808)) }));
            i_2_8806 = 0;;
            'l3: while (i_2_8806 < 4) {
                self.f_bar_838_0((3 + (i_2_8806 % 2)), ((36 + 2) + (i_2_8806 * 2)), 2, 1, &self.g_LAMP_5832, (((0.45 * u_6193) * m_3_8808) * (1.0 - ((i_2_8806 as f64) * 0.2))));
                i_2_8806 = i_2_8806 + 1;
            }
        }
    }

    fn f_px_890(&self, n_6218: i64, T_6219: i64) {
        let l_g_PH_5819 = self.g_PH_5819.sl();
        let l_g_LV_5823 = self.g_LV_5823.sl();
        let l_g_AM_5820 = self.g_AM_5820.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6218 = n_6218;
        let mut y_6220: i64 = 0;
        let mut v_6221: f64 = f64::NAN;
        let mut c_6222: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_2_8822: Arr<f64> = <Arr<f64>>::u();
        y_6220 = (i32i(n_6218) >> (7 & 31));
        v_6221 = (l_g_LV_5823.get((i32i((l_g_PH_5819.geti(n_6218) - T_6219)) & i32i(63))) * l_g_AM_5820.get(n_6218));
        c_6222 = self.g_RW_5895.get(y_6220);
        c_2_8822 = (if (v_6221 > self.g_s_5834.r().d[34].get()) { c_6222.get(3) } else { (if (v_6221 > self.g_s_5834.r().d[33].get()) { c_6222.get(1) } else { (if (v_6221 < (-0.42)) { c_6222.get(2) } else { c_6222.get(0) }) }) });;
        n_6218 = (n_6218 * 3);;
        l_g_fb_5.set(n_6218, c_2_8822.get(0));;
        l_g_fb_5.set((n_6218 + 1), c_2_8822.get(1));;
        l_g_fb_5.set((n_6218 + 2), c_2_8822.get(2));;
    }

    fn f_bar_838_1(&self, x_5963: f64, y_5964: i64, w_5965: f64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = i64f(m::round(x_5963));;
        y_2_8695 = y_5964;;
        w_2_8696 = i64f(m::round(w_5965));;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_road_892(&self) {
        let mut a_6225: f64 = f64::NAN;
        let mut c_6226: Arr<f64> = <Arr<f64>>::u();
        let mut X_6227: i64 = 0;
        let mut y_6228: i64 = 0;
        let mut u_6229: f64 = f64::NAN;
        let mut L_6230: f64 = f64::NAN;
        a_6225 = m::max(m::max((self.g_sunV_5854.get() * 0.95), (self.g_moonV_5855.get() * 0.8)), (((0.5 * self.g_w_5838.r().get(0)) * self.g_wd_5840.get()) * (1.0 - self.g_s_5834.r().d[8].get())));;
        if (a_6225 > 0.03) {
            c_6226 = (if (self.g_moonV_5855.get() > self.g_sunV_5854.get()) { self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[8].get(), 0.15) } else { self.f_mx_832(&self.g_low_5846.get(), &Arr::<f64>::of(vec![250.0, 130.0, 80.0]), (self.g_wd_5840.get() * 0.7)) });;
            X_6227 = (if (self.g_moonV_5855.get() > self.g_sunV_5854.get()) { 21 } else { 33 });;
            y_6228 = (36 + 1);;
            'l1: while (y_6228 < 61) {
                u_6229 = (((y_6228 - 36) as f64) / 25.0);;
                L_6230 = (((4.0 + (7.0 * u_6229)) + (3.0 * m::sin((((y_6228 as f64) * 2.3) + (self.g_t_5836.get() * 1.3))))) + (2.0 * m::sin((((y_6228 as f64) * 1.1) - (self.g_t_5836.get() * 0.8)))));;
                if (((y_6228 % 2) != 0) && (y_6228 > 42)) {
                    L_6230 = (L_6230 * 0.45);;
                }
                self.f_bar_838_1((((X_6227 as f64) - (L_6230 / 2.0)) + m::sin((((y_6228 as f64) * 1.7) + (self.g_t_5836.get() * 0.6)))), y_6228, m::max(1.0, L_6230), 1, &c_6226, (a_6225 * (0.85 - (0.5 * u_6229))));
                if ((y_6228 > 45) && ((y_6228 % 3) != 0)) {
                    self.f_bar_838_1((80.0 + (m::sin((((y_6228 as f64) * 1.7) + (self.g_t_5836.get() * 0.6))) * 1.5)), y_6228, (5.0 + (2.0 * m::sin((((y_6228 as f64) * 2.3) + self.g_t_5836.get())))), 1, &c_6226, (a_6225 * 0.5));
                }
                y_6228 = y_6228 + 1;
            }
        }
    }

    fn f_water_891(&self) {
        let mut n_6223: i64 = 0;
        let mut T_6224: i64 = 0;
        T_6224 = (i32i(i64f(m::floor(self.g_s_5834.r().d[27].get()))) & i32i(63));
        n_6223 = (36 * 128);;
        'l1: while (n_6223 < 8192) {
            self.f_px_890(n_6223, T_6224);
            n_6223 = n_6223 + 1;
        }
        self.f_bar_838_0(0, 36, 128, 1, &self.f_mx_832(&self.g_P_5835.r().d[9].get(), &self.g_P_5835.r().d[13].get(), 0.3), f64::NAN);
        self.f_road_892();
    }

    fn f_cutOn_841(&self) {
        self.g_ton_5782.set(1);;
        self.g_bx0_5783.set(999.0);;
        self.g_by0_5785.set(999.0);;
        self.g_bx1_5784.set(-1.0);;
        self.g_by1_5786.set(-1.0);;
    }

    fn f_tn_867(&self, c_6098: &Arr<f64>) -> Arr<f64> {
        return self.f_mx_832(&c_6098, &self.g_toneInk_5852.get(), self.g_toneA_5853.get());
    }

    fn f_cutOff_842(&self, ink_5988: &Arr<f64>, ia_5989: f64, rim_5990: &Arr<f64>, ra_5991: f64, side_5992: i64) {
        let l_g_TM_5781 = self.g_TM_5781.sl();
        let l_g_TB_5780 = self.g_TB_5780.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_5993: f64 = f64::NAN;
        let mut y_5994: f64 = f64::NAN;
        let mut n_5995: f64 = f64::NAN;
        let mut i_5996: f64 = f64::NAN;
        let mut x0_5997: f64 = f64::NAN;
        let mut x1_5998: f64 = f64::NAN;
        let mut y0_5999: f64 = f64::NAN;
        let mut y1_6000: f64 = f64::NAN;
        let mut y_2_8704: f64 = f64::NAN;
        let mut x_3_8706: f64 = f64::NAN;
        self.g_ton_5782.set(0);;
        if (self.g_bx1_5784.get() < 0.0) {
            return;
        }
        x0_5997 = m::max(0.0, (self.g_bx0_5783.get() - 1.0));
        x1_5998 = m::min(((128 - 1) as f64), (self.g_bx1_5784.get() + 1.0));
        y0_5999 = m::max(0.0, (self.g_by0_5785.get() - 1.0));
        y1_6000 = m::min(((64 - 1) as f64), (self.g_by1_5786.get() + 1.0));
        y_5994 = y0_5999;;
        'l1: while (y_5994 <= y1_6000) {
            x_5993 = x0_5997;;
            'l2: while (x_5993 <= x1_5998) {
                n_5995 = ((y_5994 * 128.0) + x_5993);;
                i_5996 = (n_5995 * 3.0);;
                if (l_g_TM_5781.getif(n_5995) != 0) {
                    l_g_fb_5.setf(i_5996, l_g_TB_5780.getf(i_5996));;
                    l_g_fb_5.setf((i_5996 + 1.0), l_g_TB_5780.getf((i_5996 + 1.0)));;
                    l_g_fb_5.setf((i_5996 + 2.0), l_g_TB_5780.getf((i_5996 + 2.0)));;
                    if ((ra_5991 > 0.03) && ((((x_5993 + (side_5992 as f64)) < 0.0) || ((x_5993 + (side_5992 as f64)) >= 128.0)) || !(l_g_TM_5781.getif((n_5995 + (side_5992 as f64))) != 0))) {
                        { let t0 = i_5996; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((rim_5990.get(0) - (l_g_fb_5.getif(i_5996) as f64)) * ra_5991)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (i_5996 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((rim_5990.get(1) - (l_g_fb_5.getif((i_5996 + 1.0)) as f64)) * ra_5991)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (i_5996 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((rim_5990.get(2) - (l_g_fb_5.getif((i_5996 + 2.0)) as f64)) * ra_5991)); l_g_fb_5.setf(t6, t8);  };
                    }
                } else {
                    if (((((x_5993 > 0.0) && (l_g_TM_5781.getif((n_5995 - 1.0)) != 0)) || ((x_5993 < ((128 - 1) as f64)) && (l_g_TM_5781.getif((n_5995 + 1.0)) != 0))) || ((y_5994 > 0.0) && (l_g_TM_5781.getif((n_5995 - 128.0)) != 0))) || ((y_5994 < ((64 - 1) as f64)) && (l_g_TM_5781.getif((n_5995 + 128.0)) != 0))) {
                        { let t9 = i_5996; let t10 = l_g_fb_5.getif(t9); let t11 = ((t10 as f64) + ((ink_5988.get(0) - (l_g_fb_5.getif(i_5996) as f64)) * ia_5989)); l_g_fb_5.setf(t9, t11);  };
                        { let t12 = (i_5996 + 1.0); let t13 = l_g_fb_5.getif(t12); let t14 = ((t13 as f64) + ((ink_5988.get(1) - (l_g_fb_5.getif((i_5996 + 1.0)) as f64)) * ia_5989)); l_g_fb_5.setf(t12, t14);  };
                        { let t15 = (i_5996 + 2.0); let t16 = l_g_fb_5.getif(t15); let t17 = ((t16 as f64) + ((ink_5988.get(2) - (l_g_fb_5.getif((i_5996 + 2.0)) as f64)) * ia_5989)); l_g_fb_5.setf(t15, t17);  };
                    }
                }
                x_5993 = x_5993 + 1.0;
            }
            y_5994 = y_5994 + 1.0;
        }
        y_2_8704 = self.g_by0_5785.get();;
        'l3: while (y_2_8704 <= self.g_by1_5786.get()) {
            x_3_8706 = self.g_bx0_5783.get();;
            'l4: while (x_3_8706 <= self.g_bx1_5784.get()) {
                l_g_TM_5781.setif(((y_2_8704 * 128.0) + x_3_8706), 0);;
                x_3_8706 = x_3_8706 + 1.0;
            }
            y_2_8704 = y_2_8704 + 1.0;
        }
    }

    fn f_bar_838_2(&self, x_5963: f64, y_5964: f64, w_5965: f64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = i64f(m::round(x_5963));;
        y_2_8695 = i64f(m::round(y_5964));;
        w_2_8696 = i64f(m::round(w_5965));;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_glo_843_1(&self, cx_6001: i64, cy_6002: i64, r_6003: i64, c_6004: &Arr<f64>, a_6005: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6006: Ta<f32> = <Ta<f32>>::u();
        let mut n_6007: i64 = 0;
        let mut x_6008: i64 = 0;
        let mut y_6009: i64 = 0;
        let mut d_6010: f64 = f64::NAN;
        let mut i_6011: i64 = 0;
        let mut cx_2_8709: i64 = 0;
        let mut cy_2_8710: i64 = 0;
        let mut y_3_8712: i64 = 0;
        let mut x_3_8714: i64 = 0;
        let mut d_3_8716: f64 = f64::NAN;
        cx_2_8709 = cx_6001;;
        cy_2_8710 = cy_6002;;
        g_6006 = self.g_GM_5793.get((r_6003 as f64));
        n_6007 = ((2 * r_6003) + 1);
        if (a_6005 <= 0.01) {
            return;
        }
        if !g_6006.clone().some() {
            g_6006 = { let t0 = r_6003; let t1 = Ta::<f32>::new(((n_6007 * n_6007) as f64)); self.g_GM_5793.set((t0 as f64), t1.clone()); t1 };;
            y_6009 = (-r_6003);;
            'l1: while (y_6009 <= r_6003) {
                x_6008 = (-r_6003);;
                'l2: while (x_6008 <= r_6003) {
                    d_6010 = m::max(0.0, (1.0 - (m::sqrt((((x_6008 * x_6008) + (y_6009 * y_6009)) as f64)) / (r_6003 as f64))));;
                    g_6006.set(((((y_6009 + r_6003) * n_6007) + x_6008) + r_6003), ((d_6010 * d_6010) * (1.6 - (0.6 * d_6010))));;
                    x_6008 = x_6008 + 1;
                }
                y_6009 = y_6009 + 1;
            }
        }
        y_3_8712 = 0.max((cy_2_8710 - r_6003));;
        'l3: while (y_3_8712 <= (64 - 1).min((cy_2_8710 + r_6003))) {
            x_3_8714 = 0.max((cx_2_8709 - r_6003));;
            'l4: while (x_3_8714 <= (128 - 1).min((cx_2_8709 + r_6003))) {
                'c4: {
                    d_3_8716 = (g_6006.get(((((((y_3_8712 - cy_2_8710) + r_6003) * n_6007) + x_3_8714) - cx_2_8709) + r_6003)) * a_6005);;
                    if !tr(d_3_8716) {
                        break 'c4;
                    }
                    i_6011 = (((y_3_8712 * 128) + x_3_8714) * 3);;
                    { let t2 = i_6011; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6004.get(0) * d_3_8716) * (1.0 - ((l_g_fb_5.geti(i_6011) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6011 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6004.get(1) * d_3_8716) * (1.0 - ((l_g_fb_5.geti((i_6011 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6011 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6004.get(2) * d_3_8716) * (1.0 - ((l_g_fb_5.geti((i_6011 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8714 = x_3_8714 + 1;
            }
            y_3_8712 = y_3_8712 + 1;
        }
    }

    fn f_bar_838_3(&self, x_5963: f64, y_5964: i64, w_5965: i64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = i64f(m::round(x_5963));;
        y_2_8695 = y_5964;;
        w_2_8696 = w_5965;;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_ship_887(&self) {
        let mut b_6203: R<S17> = <R<S17>>::u();
        let mut k_6204: Sym = Sym(0);
        let mut x_6205: i64 = 0;
        let mut y_6206: i64 = 0;
        let mut j_6207: i64 = 0;
        let mut X_6208: f64 = f64::NAN;
        let mut az_6209: f64 = f64::NAN;
        let mut lk_6210: f64 = f64::NAN;
        let mut c_6211: Arr<f64> = <Arr<f64>>::u();
        let mut sa_6212: Arr<f64> = <Arr<f64>>::u();
        let mut on_6213: bool = false;
        let mut sa_2_8814: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_8815: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_8816: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_8817: i64 = 0;
        let mut j_3_8818: i64 = 0;
        let mut j_4_8819: i64 = 0;
        b_6203 = self.g_s_5834.r().B_.get();
        k_6204 = self.st.char_at(self.g_SHIP_5871.getf(self.g_T3_5843.get()), self.g_pg_5844.get());
        on_6213 = (k_6204 != Sym(48));
        if !tr(b_6203.on_.get()) {
            {  let t0 = b_6203.w_.get(); let t1 = (t0 - self.g_dt_5837.get()); b_6203.w_.set(t1);  };
            if (!on_6213 || (b_6203.w_.get() > 0.0)) {
                return;
            }
            b_6203.on_.set(1.0);;
            b_6203.k_.set(k_6204);;
            b_6203.x_.set((-12.0 + 1e-9));;
        }
        {  let t2 = b_6203.x_.get(); let t3 = (t2 + (self.g_dt_5837.get() * (if (on_6213 && (k_6204 == b_6203.k_.get())) { (if (self.g_pg_5844.get() == 2.0) { 4.4 } else { 2.5 }) } else { 7.0 }))); b_6203.x_.set(t3);  };
        if (b_6203.x_.get() > 101.0) {
            b_6203.on_.set(0.0);;
            b_6203.w_.set(((if (on_6213 && (k_6204 == b_6203.k_.get())) { 5 } else { 1 }) as f64));;
            return;
        }
        lk_6210 = self.g_s_5834.r().d[12].get();;
        x_6205 = i64f(m::round(b_6203.x_.get()));;
        y_6206 = (42 + (if (m::sin((self.g_t_5836.get() * 0.9)) > 0.2) { 1 } else { 0 }));;
        az_6209 = self.f_by_868(&Arr::<f64>::of(vec![0.1, 0.08, 0.08, 0.2, 0.5, 0.36, 0.5, 0.08, 0.4, 0.15, 0.08, 0.4]));;
        self.g_stp_5851.set(self.g_stp_5851.get() + 1);
        self.g_toneInk_5852.set(self.f_mx_832(&self.g_bg_5849.r().get(34), &self.g_ik_5845.get(), 0.12));;
        self.g_toneA_5853.set(self.f_clamp_828_1((az_6209 + (self.g_dark_5856.get() * 0.6)), 0.0, 0.8));;
        self.f_cutOn_841();
        if (b_6203.k_.get() == Sym(76)) {
            sa_6212 = self.f_tn_867(&self.g_MAT_5830.r_.get());;
            c_6211 = self.f_tn_867(&self.g_MAT_5830.R_.get());;
            j_6207 = 0;;
            'l1: while (j_6207 < 11) {
                self.f_bar_838_0((x_6205 + (-2).max((1 - j_6207))), ((y_6206 - 13) + j_6207), (4 + 4.min(i64f(m::floor(((j_6207 as f64) * 0.7))))), 1, &(if ((j_6207 % 3) == 2) { c_6211.clone() } else { sa_6212.clone() }), f64::NAN);
                if ((j_6207 > 3) && (j_6207 < 10)) {
                    self.f_bar_838_0(((x_6205 - 4) - 4.min((j_6207 - 2))), ((y_6206 - 13) + j_6207), 4.min((j_6207 - 2)), 1, &(if ((j_6207 % 3) == 2) { c_6211.clone() } else { sa_6212.clone() }), f64::NAN);
                }
                j_6207 = j_6207 + 1;
            }
            self.f_bar_838_0((x_6205 - 8), (y_6206 - 2), 16, 1, &self.f_tn_867(&self.g_MAT_5830.T_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 9), (y_6206 - 3), 3, 1, &self.f_tn_867(&self.g_MAT_5830.T_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 + 7), (y_6206 - 3), 2, 1, &self.f_tn_867(&self.g_MAT_5830.T_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 7), (y_6206 - 1), 14, 1, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 6), y_6206, 12, 1, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
        } else {
            c_2_8815 = self.f_mx_832(&self.f_tn_867(&self.g_MAT_5830.w_.get()), &self.g_LAMP_5832, 0.0);;
            self.f_bar_838_0((x_6205 - 11), (y_6206 - 3), 22, 1, &self.f_tn_867(&self.g_MAT_5830.w_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 + 8), (y_6206 - 4), 4, 1, &self.f_tn_867(&self.g_MAT_5830.w_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 10), (y_6206 - 2), 20, 1, &self.f_tn_867(&self.g_MAT_5830.b_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 9), (y_6206 - 1), 18, 2, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 8), (y_6206 - 6), 14, 3, &c_2_8815, f64::NAN);
            self.f_bar_838_0((x_6205 + 2), (y_6206 - 8), 4, 2, &c_2_8815, f64::NAN);
            self.f_bar_838_0((x_6205 - 4), (y_6206 - 10), 3, 4, &self.f_tn_867(&self.g_MAT_5830.r_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 4), (y_6206 - 10), 3, 1, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
            self.f_bar_838_0((x_6205 - 9), (y_6206 - 9), 1, 6, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
            sa_2_8814 = self.f_mx_832(&self.f_tn_867(&self.g_MAT_5830.G_.get()), &self.g_LAMP_5832, lk_6210);;
            j_2_8817 = 0;;
            'l2: while (j_2_8817 < 4) {
                self.f_bar_838_0(((x_6205 - 7) + (j_2_8817 * 3)), (y_6206 - 5), 2, 1, &sa_2_8814, f64::NAN);
                j_2_8817 = j_2_8817 + 1;
            }
            self.f_bar_838_0((x_6205 + 4), (y_6206 - 8), 2, 1, &sa_2_8814, f64::NAN);
        }
        self.f_cutOff_842(&self.f_mx_832(&self.g_ik_5845.get(), &self.g_bg_5849.r().get(34), az_6209), 0.6, &self.g_low_5846.get(), (self.g_sunV_5854.get() * 0.4), (-1));
        self.f_bar_838_0((x_6205 - 11), (y_6206 + 1), 19, 1, &self.g_fo_5861.get(), (0.7 * (1.0 - az_6209)));
        self.f_bar_838_0((x_6205 - 20), (y_6206 + 2), 12, 1, &self.g_fo_5861.get(), (0.35 * (1.0 - az_6209)));
        if (b_6203.k_.get() == Sym(72)) {
            c_3_8816 = self.f_mx_832(&self.g_P_5835.r().d[7].get(), &self.g_ik_5845.get(), 0.3);;
            j_3_8818 = 0;;
            'l3: while (j_3_8818 < 9) {
                X_6208 = self.f_mod_833(((self.g_t_5836.get() * 0.5) + (j_3_8818 as f64)), 9);;
                self.f_bar_838_2((((x_6205 - 4) as f64) - (X_6208 * (2.2 - (1.4 * self.g_s_5834.r().d[21].get())))), ((((y_6206 - 12) as f64) - (X_6208 * 0.7)) - (m::sin((X_6208 + self.g_t_5836.get())) * 0.4)), (2.0 + (X_6208 * 0.4)), (if (X_6208 > 3.0) { 2 } else { 1 }), &c_3_8816, ((0.6 * (1.0 - (X_6208 / 9.0))) * (1.0 - (az_6209 * 0.5))));
                j_3_8818 = j_3_8818 + 1;
            }
        }
        if (lk_6210 > 0.05) {
            if (b_6203.k_.get() == Sym(76)) {
                self.f_bar_838_0((x_6205 + 6), (y_6206 - 4), 2, 2, &self.g_LAMP_5832, lk_6210);
            }
            self.f_glo_843_1((if (b_6203.k_.get() == Sym(76)) { (x_6205 + 6) } else { x_6205 }), (y_6206 - 4), (if (b_6203.k_.get() == Sym(76)) { 9 } else { 14 }), &self.g_FIRE_5831, (0.55 * lk_6210));
            j_4_8819 = 0;;
            'l4: while (j_4_8819 < 5) {
                self.f_bar_838_3((((if (b_6203.k_.get() == Sym(76)) { (x_6205 + 5) } else { ((x_6205 - 4) + ((j_4_8819 * 5) % 8)) }) as f64) + m::sin((((j_4_8819 * 2) as f64) + self.g_t_5836.get()))), ((y_6206 + 3) + (j_4_8819 * 2)), 3, 1, &self.g_LAMP_5832, ((0.42 * lk_6210) * (1.0 - ((j_4_8819 as f64) * 0.15))));
                j_4_8819 = j_4_8819 + 1;
            }
        }
    }

    fn f_bell_834(&self, u_5946: f64, c_5947: f64, r_5948: f64) -> f64 {
        let mut u_2_8689: f64 = f64::NAN;
        u_2_8689 = ((u_5946 - c_5947) / r_5948);;
        return m::exp(((-u_2_8689) * u_2_8689));
    }

    fn f_bar_838_4(&self, x_5963: f64, y_5964: f64, w_5965: i64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = i64f(m::round(x_5963));;
        y_2_8695 = i64f(m::round(y_5964));;
        w_2_8696 = w_5965;;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_plume_893(&self, tb_6231: f64, hg_6232: f64, sd_6233: f64, X_6234: i64, Y_6235: i64, sp_6236: f64, le0_6237: f64) {
        let mut Tr_6238: f64 = f64::NAN;
        let mut tt_6239: f64 = f64::NAN;
        let mut n_6240: i64 = 0;
        let mut i_6241: i64 = 0;
        let mut l_6242: i64 = 0;
        let mut u_6243: f64 = f64::NAN;
        let mut a_6244: f64 = f64::NAN;
        let mut b_6245: f64 = f64::NAN;
        let mut bx_6246: f64 = f64::NAN;
        let mut Hh_6247: f64 = f64::NAN;
        let mut le_6248: f64 = f64::NAN;
        let mut wd0_6249: f64 = f64::NAN;
        let mut r0_6250: f64 = f64::NAN;
        let mut k_6251: i64 = 0;
        let mut hw_6252: f64 = f64::NAN;
        let mut cx_6253: f64 = f64::NAN;
        let mut v_6254: f64 = f64::NAN;
        let mut pk_6255: f64 = f64::NAN;
        let mut wi_6256: f64 = f64::NAN;
        let mut i_3_8829: i64 = 0;
        let mut a_3_8831: f64 = f64::NAN;
        let mut b_3_8833: f64 = f64::NAN;
        let mut v_2_8834: f64 = f64::NAN;
        let mut u_3_8837: f64 = f64::NAN;
        let mut Hh_3_8840: f64 = f64::NAN;
        Tr_6238 = (0.46 + (0.034 * hg_6232));
        tt_6239 = (tb_6231 / Tr_6238);
        n_6240 = (3 + i64f(m::floor((sp_6236 / 2.6))));
        pk_6255 = (0.3 + (0.4 * self.f_hs_831_0((sd_6233 * 2.3))));
        wi_6256 = (self.g_s_5834.r().d[21].get() * 0.4);
        if (((tt_6239 > 2.2) || (tb_6231 < 0.0)) || (hg_6232 < 1.0)) {
            return;
        }
        l_6242 = 0;;
        'l1: while (l_6242 < 2) {
            i_6241 = 0;;
            'l2: while (i_6241 < n_6240) {
                'c2: {
                    a_6244 = self.f_hs_831_0((((sd_6233 * 7.1) + ((i_6241 as f64) * 3.3)) + ((l_6242 * 50) as f64)));;
                    b_6245 = self.f_hs_831_0((((sd_6233 * 3.7) + ((i_6241 as f64) * 9.1)) + ((l_6242 * 31) as f64)));;
                    v_6254 = ((((i_6241 as f64) + 0.3) + (0.4 * b_6245)) / (n_6240 as f64));;
                    u_6243 = ((tt_6239 - (b_6245 * 0.3)) - (if (l_6242 != 0) { 0.0 } else { 0.06 }));;
                    if ((u_6243 <= 0.0) || (u_6243 >= 2.0)) {
                        break 'c2;
                    }
                    bx_6246 = ((X_6234 as f64) + ((v_6254 - 0.5) * sp_6236));;
                    Hh_6247 = (((((hg_6232 * (if (l_6242 != 0) { 0.86 } else { 1.06 })) * (0.2 + (0.95 * a_6244))) * (0.28 + (0.9 * self.f_bell_834(v_6254, pk_6255, 0.28)))) * ((2.0 * u_6243) - (u_6243 * u_6243))) + 1.0);;
                    le_6248 = (((((v_6254 - 0.55) * 0.9) + ((b_6245 - 0.5) * 0.25)) * le0_6237) + ((wi_6256 * 0.5) * u_6243));;
                    wd0_6249 = ((0.8 + (sp_6236 * 0.085)) + (hg_6232 * 0.035));;
                    r0_6250 = (if (u_6243 > 1.0) { ((Hh_6247 * (u_6243 - 1.0)) * 0.65) } else { 0.0 });;
                    k_6251 = i64f(m::floor(r0_6250));;
                    'l3: while ((k_6251 as f64) <= Hh_6247) {
                        'c3: {
                            v_2_8834 = ((k_6251 as f64) / (Hh_6247 + 1.0));;
                            if (((u_6243 > 0.9) && (v_2_8834 > 0.45)) && (self.f_hs_831_0(((((i64f(m::floor(((k_6251 as f64) / 2.0))) as f64) * 1.31) + ((i_6241 * 7) as f64)) + (l_6242 as f64))) < ((u_6243 - 0.9) * 0.6))) {
                                break 'c3;
                            }
                            hw_6252 = (((wd0_6249 * (1.0 - (0.5 * self.f_clamp_828_0((u_6243 - 1.0), 0, 1)))) * m::pow((1.0 - v_2_8834), 0.7)) * (1.0 + (0.22 * m::sin((((k_6251 as f64) * 1.1) + (i_6241 as f64))))));;
                            cx_6253 = (bx_6246 + ((le_6248 * (k_6251 as f64)) * (0.6 + (0.8 * v_2_8834))));;
                            self.f_bar_838_1(((cx_6253 - hw_6252) + (if (((k_6251 % 2) != 0) && (u_6243 > 1.1)) { 0.6 } else { 0.0 })), (Y_6235 - k_6251), m::max(1.0, (hw_6252 * 2.0)), 1, &(if (l_6242 != 0) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), f64::NAN);
                            if ((l_6242 != 0) && (hw_6252 > 1.6)) {
                                self.f_q_837(((cx_6253 + hw_6252) - 1.0), ((Y_6235 - k_6251) as f64), &self.g_fs_5862.get(), f64::NAN);
                            }
                        }
                        k_6251 = k_6251 + 1;
                    }
                }
                i_6241 = i_6241 + 1;
            }
            l_6242 = l_6242 + 1;
        }
        i_3_8829 = 0;;
        'l4: while ((i_3_8829 as f64) < (2.0 + (hg_6232 * 0.26))) {
            a_3_8831 = self.f_hs_831_0(((sd_6233 * 5.0) + ((i_3_8829 as f64) * 2.9)));;
            b_3_8833 = self.f_hs_831_0((sd_6233 + ((i_3_8829 as f64) * 7.3)));;
            u_3_8837 = ((tb_6231 - 0.12) / Tr_6238);;
            Hh_3_8840 = (((Y_6235 - 1) as f64) - (((hg_6232 * 1.12) * (0.55 + (0.55 * a_3_8831))) * ((2.0 * u_3_8837) - (u_3_8837 * u_3_8837))));;
            if ((u_3_8837 > 0.35) && (Hh_3_8840 < ((Y_6235 - 1) as f64))) {
                self.f_bar_838_4((((X_6234 as f64) + ((b_3_8833 - 0.5) * (sp_6236 + (((hg_6232 * 0.8) * u_3_8837) * le0_6237)))) + (((wi_6256 * hg_6232) * 0.4) * u_3_8837)), Hh_3_8840, (1 + (i_3_8829 % 2)), 1, &self.g_fo_5861.get(), f64::NAN);
            }
            i_3_8829 = i_3_8829 + 1;
        }
    }

    fn f_stacks_886(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut az_6194: f64 = f64::NAN;
        let mut h_6195: Arr<f64> = <Arr<f64>>::u();
        let mut C0_6196: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6197: i64 = 0;
        let mut m_6198: Arr<f64> = <Arr<f64>>::u();
        let mut c_6199: Arr<f64> = <Arr<f64>>::u();
        let mut n_6200: f64 = f64::NAN;
        let mut u_6201: f64 = f64::NAN;
        let mut f_6202: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8810: i64 = 0;
        let mut c_3_8813: f64 = f64::NAN;
        az_6194 = self.f_by_868(&Arr::<f64>::of(vec![0.1, 0.1, 0.1, 0.2, 0.6, 0.34, 0.42, 0.06, 0.3, 0.14, 0.1, 0.28]));
        h_6195 = self.g_bg_5849.r().get(34);
        C0_6196 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[14].get(), &self.g_low_5846.get(), (0.4 * self.g_sunV_5854.get())), &h_6195, az_6194), self.f_mx_832(&self.g_P_5835.r().d[15].get(), &h_6195, az_6194), self.f_mx_832(&self.g_P_5835.r().d[16].get(), &h_6195, (az_6194 * 0.9)), self.f_mx_832(&self.g_P_5835.r().d[17].get(), &h_6195, az_6194)]);
        f_6202 = self.f_mx_832(&self.g_fo_5861.get(), &h_6195, (az_6194 * 0.6));
        if (self.g_s_5834.r().d[16].get() > 0.02) {
            m_6198 = self.f_mx_832(&self.g_snow_5847.get(), &h_6195, (az_6194 * 0.5));;
        }
        i_6197 = 0;;
        'l1: while (i_6197 < self.g_ST_5816.len()) {
            n_6200 = self.g_ST_5816.at(i_6197)[0];;
            c_6199 = C0_6196.getf(self.g_ST_5816.at(i_6197)[1]);;
            if ((self.g_s_5834.r().d[16].get() > 0.1) && (((self.g_ST_5816.at(i_6197)[2] < 39.0) && (l_g_NZ_5814.getf(n_6200) < (self.g_s_5834.r().d[16].get() * 1.1))) || (l_g_NZ_5814.getf(n_6200) < (self.g_s_5834.r().d[16].get() * 0.36)))) {
                c_6199 = m_6198.clone();;
            }
            n_6200 = (n_6200 * 3.0);;
            l_g_fb_5.setf(n_6200, c_6199.get(0));;
            l_g_fb_5.setf((n_6200 + 1.0), c_6199.get(1));;
            l_g_fb_5.setf((n_6200 + 2.0), c_6199.get(2));;
            i_6197 = i_6197 + 1;
        }
        u_6201 = (0.5 - (0.5 * m::cos(((self.g_s_5834.r().d[25].get() + 0.35) * 6.283185307179586))));;
        i_2_8810 = i64f(m::round((u_6201 * (1.6 + (self.g_s_5834.r().d[20].get() * 0.12)))));;
        self.f_bar_838_0((41 - i_2_8810), 48, (15 + i_2_8810), 1, &f_6202, f64::NAN);
        self.f_bar_838_0((43 - i_2_8810), 49, (11 + (i_2_8810 * 2)), 1, &self.g_fs_5862.get(), 0.6);
        self.f_bar_838_0(31, 46, (6 + i_2_8810), 1, &f_6202, 0.9);
        c_3_8813 = (self.g_s_5834.r().d[25].get() + 0.35);;
        self.f_plume_893((self.f_mod_833(c_3_8813, 1) * self.g_Q0_5860.get()), (1.6 + (self.g_s_5834.r().d[20].get() * 0.8)), ((i64f(m::floor((c_3_8813 + self.g_s_5834.r().d[26].get()))) as f64) + 0.4), 43, 48, (3.4 + (self.g_s_5834.r().d[20].get() * 0.2)), 0.7);
    }

    fn f_bar_838_5(&self, x_5963: i64, y_5964: i64, w_5965: i64, h_5966: f64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = x_5963;;
        y_2_8695 = y_5964;;
        w_2_8696 = w_5965;;
        j_5969 = 0;
        'l1: while ((j_5969 as f64) < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_cliff_902(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6309: i64 = 0;
        let mut m_6310: [f64; 4] = <[f64; 4]>::u();
        let mut n_6311: f64 = f64::NAN;
        let mut c_6312: Arr<f64> = <Arr<f64>>::u();
        let mut k_6313: f64 = f64::NAN;
        let mut a_6314: f64 = f64::NAN;
        let mut Sg_6315: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6316: Arr<f64> = <Arr<f64>>::u();
        let mut f_6317: f64 = f64::NAN;
        let mut L0_6318: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6319: Arr<f64> = <Arr<f64>>::u();
        let mut sl2_6320: Arr<f64> = <Arr<f64>>::u();
        let mut shi_6321: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6322: f64 = f64::NAN;
        let mut L_6323: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut LW_6324: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_8896: i64 = 0;
        let mut i_3_8897: i64 = 0;
        let mut i_4_8898: i64 = 0;
        let mut a_3_8903: f64 = f64::NAN;
        let mut a_4_8904: f64 = f64::NAN;
        Sg_6315 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[18].get(), 0.5);
        rd_6316 = Arr::<f64>::of(vec![220.0, 84.0, 60.0]);
        f_6317 = (0.3 * (1.0 - (0.6 * self.g_wn_5842.get())));
        L0_6318 = self.f_mx_832(&self.g_P_5835.r().d[14].get(), &self.g_low_5846.get(), (0.45 * self.g_sunV_5854.get()));
        wt_6319 = self.f_mx_832(&self.g_P_5835.r().d[16].get(), &self.g_P_5835.r().d[13].get(), 0.4);
        sl2_6320 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[19].get(), 0.35);
        shi_6321 = self.f_mx_832(&self.g_P_5835.r().d[7].get(), &self.g_P_5835.r().d[19].get(), 0.35);
        wl_6322 = (57.0 - (self.g_s_5834.r().d[20].get() * 0.8));
        if (self.g_moonV_5855.get() > 0.02) {
            L0_6318 = self.f_mx_832(&L0_6318, &self.g_snow_5847.get(), (0.18 * self.g_moonV_5855.get()));;
        }
        if (self.g_s_5834.r().d[32].get() > 0.02) {
            L0_6318 = self.f_mx_832(&L0_6318, &self.g_low_5846.get(), (0.45 * self.g_s_5834.r().d[32].get()));;
        }
        L_6323 = Arr::<Arr<f64>>::of(vec![self.g_ik_5845.get(), L0_6318.clone(), self.g_P_5835.r().d[15].get(), self.g_P_5835.r().d[16].get(), self.f_mx_832(&self.g_P_5835.r().d[16].get(), &self.g_ik_5845.get(), 0.35), self.f_mx_832(&self.g_P_5835.r().d[17].get(), &self.g_low_5846.get(), (0.3 * self.g_sunV_5854.get())), self.g_P_5835.r().d[20].get(), self.g_P_5835.r().d[19].get(), self.f_mx_832(&L0_6318, &self.g_snow_5847.get(), 0.2), self.f_mx_832(&L0_6318, &rd_6316, f_6317), self.f_mx_832(&self.g_P_5835.r().d[15].get(), &rd_6316, f_6317), self.g_P_5835.r().d[16].get(), self.f_mx_832(&self.g_P_5835.r().d[16].get(), &self.g_ik_5845.get(), 0.62)]);
        LW_6324 = L_6323.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_6325: Arr<f64> = b0_;         return self.f_mx_832(&c_6325, &wt_6319, 0.42);
 });
        i_6309 = 0;;
        'l1: while (i_6309 < self.g_CL_5812.len()) {
            m_6310 = self.g_CL_5812.get(i_6309);;
            n_6311 = m_6310[0];;
            k_6313 = m_6310[1];;
            a_6314 = l_g_NZ_5814.getf(n_6311);;
            c_6312 = (if (((m_6310[3] > (wl_6322 + (4.0 * a_6314))) || (((self.g_s_5834.r().d[15].get() > 0.02) && (k_6313 < 5.0)) && (a_6314 < (self.g_s_5834.r().d[15].get() * 0.5)))) && ((k_6313 < 5.0) || (k_6313 > 7.0))) { LW_6324.getf(k_6313) } else { L_6323.getf(k_6313) });;
            if ((k_6313 > 4.0) && (k_6313 < 9.0)) {
                if (((self.g_s_5834.r().d[16].get() > 0.01) && (a_6314 < (self.g_s_5834.r().d[16].get() * 1.15))) && ((k_6313 != 8.0) || (m_6310[3] < 58.0))) {
                    c_6312 = (if (k_6313 == 6.0) { Sg_6315.clone() } else { self.g_snow_5847.get() });;
                } else {
                    if ((self.g_s_5834.r().d[17].get() > 0.01) && (a_6314 < (self.g_s_5834.r().d[17].get() * 0.5))) {
                        c_6312 = sl2_6320.clone();;
                    } else {
                        if (((self.g_s_5834.r().d[15].get() > 0.01) && (k_6313 == 7.0)) && (a_6314 < (self.g_s_5834.r().d[15].get() * 0.7))) {
                            c_6312 = shi_6321.clone();;
                        }
                    }
                }
            } else {
                if (((k_6313 < 3.0) && (self.g_s_5834.r().d[16].get() > 0.3)) && (a_6314 < (0.3 * self.g_s_5834.r().d[16].get()))) {
                    c_6312 = Sg_6315.clone();;
                }
            }
            n_6311 = (n_6311 * 3.0);;
            l_g_fb_5.setf(n_6311, c_6312.get(0));;
            l_g_fb_5.setf((n_6311 + 1.0), c_6312.get(1));;
            l_g_fb_5.setf((n_6311 + 2.0), c_6312.get(2));;
            i_6309 = i_6309 + 1;
        }
        if (self.g_s_5834.r().d[18].get() > 0.02) {
            i_2_8896 = 0;;
            'l2: while (i_2_8896 < 40) {
                if (self.f_hs_831_0(((i_2_8896 as f64) * 2.7)) < self.g_s_5834.r().d[18].get()) {
                    self.f_bar_838_3((65.0 + (self.f_hs_831_0(((i_2_8896 as f64) * 7.1)) * 63.0)), (if ((i_2_8896 % 4) != 0) { (26 - 1) } else { 26 }), (1 + (i_2_8896 % 2)), 1, &self.g_snow_5847.get(), f64::NAN);
                }
                i_2_8896 = i_2_8896 + 1;
            }
        }
        if ((self.g_s_5834.r().d[17].get() > 0.05) || (self.g_s_5834.r().d[16].get() > 0.5)) {
            i_3_8897 = 66;;
            'l3: while (i_3_8897 < 128) {
                a_3_8903 = (m::max(self.g_s_5834.r().d[17].get(), (0.6 * self.g_s_5834.r().d[16].get())) * (1.0 + (4.0 * self.f_hs_831_0(((i_3_8897 as f64) * 1.7)))));;
                if ((i_3_8897 - 99).abs() > 3) {
                    self.f_bar_838_5(i_3_8897, (26 + 2), 1, a_3_8903, &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[7].get(), 0.2), f64::NAN);
                }
                i_3_8897 = (i_3_8897 + 3);;
            }
        }
        a_4_8904 = m::max(m::max((0.4 * self.g_sunV_5854.get()), (0.3 * self.g_moonV_5855.get())), (self.g_wd_5840.get() * self.f_by_868(&Arr::<f64>::of(vec![0.26, 0.22, 0.26, 0.05, 0.0, 0.0, 0.0, 0.24, 0.0, 0.16, 0.12, 0.0]))));;
        if (a_4_8904 > 0.03) {
            i_4_8898 = 0;;
            'l4: while (i_4_8898 < 18) {
                self.f_q_837((((91 + i_4_8898) + i64f(m::round((m::sin(((self.g_t_5836.get() * (0.8 + self.g_s_5834.r().d[21].get())) + (i_4_8898 as f64))) * 0.4)))) as f64), ((26 + (if ((i_4_8898 % 5) == 3) { 1 } else { 0 })) as f64), &self.g_ik_5845.get(), (a_4_8904 * (1.0 - ((i_4_8898 as f64) / 20.0))));
                i_4_8898 = i_4_8898 + 1;
            }
        }
    }

    fn f_clamp_828_2(&self, v_5930: i64, a_5931: i64, b_5932: i64) -> i64 {
        return (if (v_5930 < a_5931) { a_5931 } else { (if (v_5930 > b_5932) { b_5932 } else { v_5930 }) });
    }

    fn f_high_895_0(&self, x_6257: f64) -> f64 {
        let l_g_FT_5822 = self.g_FT_5822.sl();
        return ((l_g_FT_5822.get(self.f_clamp_828_2(i64f(m::round(x_6257)), 0, 127)) - self.g_s_5834.r().d[24].get()) - (0.8 * m::sin((self.g_t_5836.get() * 0.1))));
    }

    fn f_pours_900(&self) {
        let mut a_6299: f64 = f64::NAN;
        a_6299 = m::max(self.g_r_5839.r().get(6), (0.5 * self.g_r_5839.r().get(11)));
        if (a_6299 < 0.02) {
            return;
        }
        (Arr::<[f64; 2]>::of(vec![[69.0, 2.0], [90.0, 3.0], [107.0, 3.0], [122.0, 4.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut z_6300: [f64; 2] = b0_; let mut i_6301: i64 = b1_;         let mut y_6302: i64 = 0;
        let mut j_6303: i64 = 0;
        let mut x_6304: f64 = f64::NAN;
        let mut v_6305: f64 = f64::NAN;
        let mut fe_6306: i64 = 0;
        let mut n_6307: f64 = f64::NAN;
        let mut g_6308: i64 = 0;
        let mut j_3_8892: i64 = 0;
        let mut v_3_8894: f64 = f64::NAN;
        fe_6306 = i64f(m::round(self.f_high_895_0(z_6300[0])));
        n_6307 = (m::min(1.0, (a_6299 * 1.8)) * 36.0);
        g_6308 = (if ((self.g_r_5839.r().get(6) > 0.02) || ((i_6301 % 2) != 0)) { 1 } else { 0 });
        if !(g_6308 != 0) {
            return;
        }
        y_6302 = (26 + 1);;
        'l1: while ((y_6302 < fe_6306) && (((y_6302 - 26) as f64) < n_6307)) {
            j_6303 = 0;;
            'l2: while ((j_6303 as f64) < (z_6300[1] + ((if (y_6302 > 46) { 1 } else { 0 }) as f64))) {
                v_6305 = self.f_mod_833(((((y_6302 as f64) - (self.g_t_5836.get() * 17.0)) + ((((j_6303 * 5) % 3) * 3) as f64)) + ((i_6301 * 5) as f64)), 14);;
                x_6304 = ((z_6300[0] + (j_6303 as f64)) + ((if (y_6302 > 38) { i64f(m::floor((self.f_hs_831_1((i64f(m::floor(((y_6302 as f64) / 7.0))) + i_6301)) * 2.0))) } else { 0 }) as f64));;
                if (v_6305 < 12.0) {
                    self.f_q_837(x_6304, (y_6302 as f64), &(if (v_6305 < 6.0) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), 0.92);
                }
                j_6303 = j_6303 + 1;
            }
            y_6302 = y_6302 + 1;
        }
        if (n_6307 > 30.0) {
            j_3_8892 = 0;;
            'l3: while (j_3_8892 < 4) {
                v_3_8894 = self.f_mod_833((((self.g_t_5836.get() * 1.7) + ((j_3_8892 as f64) * 0.27)) + ((i_6301 as f64) * 0.4)), 1);;
                self.f_bar_838_4(((z_6300[0] + (z_6300[1] / 2.0)) + (((j_3_8892 as f64) - 1.5) * (1.0 + (v_3_8894 * 2.4)))), ((fe_6306 as f64) - (3.0 * m::sin((v_3_8894 * 3.141592653589793)))), 2, (1 + (j_3_8892 % 2)), &self.g_fo_5861.get(), f64::NAN);
                j_3_8892 = j_3_8892 + 1;
            }
        }
 });
    }

    fn f_high_895_1(&self, x_6257: i64) -> f64 {
        let l_g_FT_5822 = self.g_FT_5822.sl();
        return ((l_g_FT_5822.get(self.f_clamp_828_2(x_6257, 0, 127)) - self.g_s_5834.r().d[24].get()) - (0.8 * m::sin((self.g_t_5836.get() * 0.1))));
    }

    fn f_sm_830_2(&self, p_5936: f64, a_5937: f64, b_5938: f64) -> f64 {
        let mut t_5939: f64 = f64::NAN;
        t_5939 = self.f_clamp_828_0(((p_5936 - a_5937) / (b_5938 - a_5937)), 0, 1);
        return ((t_5939 * t_5939) * (3.0 - (2.0 * t_5939)));
    }

    fn f_clamp_828_3(&self, v_5930: f64, a_5931: f64, b_5932: i64) -> f64 {
        return (if (v_5930 < a_5931) { a_5931 } else { (if (v_5930 > (b_5932 as f64)) { (b_5932 as f64) } else { v_5930 }) });
    }

    fn f_stream_899(&self) {
        let mut y_6284: i64 = 0;
        let mut x_6285: i64 = 0;
        let mut i_6286: i64 = 0;
        let mut u_6287: f64 = f64::NAN;
        let mut v_6288: i64 = 0;
        let mut wv_6289: f64 = f64::NAN;
        let mut g_6290: f64 = f64::NAN;
        let mut L_6291: i64 = 0;
        let mut f0_6292: Arr<f64> = <Arr<f64>>::u();
        let mut f1_6293: Arr<f64> = <Arr<f64>>::u();
        let mut tear_6294: f64 = f64::NAN;
        let mut o_6295: f64 = f64::NAN;
        let mut h_6296: f64 = f64::NAN;
        let mut c_6297: f64 = f64::NAN;
        let mut c2_6298: Arr<f64> = <Arr<f64>>::u();
        let mut h_3_8871: f64 = f64::NAN;
        let mut h_4_8872: f64 = f64::NAN;
        let mut h_5_8873: f64 = f64::NAN;
        let mut y_3_8875: i64 = 0;
        let mut y_4_8876: f64 = f64::NAN;
        let mut u_3_8878: f64 = f64::NAN;
        let mut u_4_8879: f64 = f64::NAN;
        let mut x_3_8881: f64 = f64::NAN;
        let mut x_4_8882: f64 = f64::NAN;
        let mut v_3_8884: f64 = f64::NAN;
        let mut v_4_8885: f64 = f64::NAN;
        let mut i_3_8888: i64 = 0;
        let mut i_4_8889: i64 = 0;
        wv_6289 = self.g_s_5834.r().d[22].get();
        g_6290 = self.g_s_5834.r().d[21].get();
        L_6291 = i64f(m::round(self.f_high_895_1(99)));
        f0_6292 = self.f_mx_832(&self.g_fo_5861.get(), &self.g_P_5835.r().d[18].get(), self.g_s_5834.r().d[35].get());
        f1_6293 = self.f_mx_832(&self.g_fs_5862.get(), &self.g_P_5835.r().d[15].get(), self.g_s_5834.r().d[35].get());
        tear_6294 = self.f_lerp_829(70.0, 37.0, self.f_sm_830_2(g_6290, 0.36, 0.95));
        c2_6298 = self.f_mx_832(&f1_6293, &self.g_P_5835.r().d[16].get(), 0.4);
        if (self.g_s_5834.r().d[23].get() > 0.02) {
            h_6296 = (33.0 * self.g_s_5834.r().d[23].get());;
            y_6284 = 26;;
            'l1: while (((y_6284 as f64) < (26.0 + h_6296)) && (y_6284 < L_6291)) {
                u_6287 = ((2.6 + ((1.2 * m::sin(((y_6284 as f64) * 0.7))) * self.f_hs_831_1(i64f(m::floor(((y_6284 as f64) / 4.0)))))) + (((y_6284 - 26) as f64) * 0.05));;
                u_6287 = (u_6287 * self.f_clamp_828_3((((26.0 + h_6296) - (y_6284 as f64)) / 6.0), 0.25, 1));;
                x_6285 = i64f(m::round((99.0 - u_6287)));;
                'l2: while ((x_6285 as f64) <= (99.0 + u_6287)) {
                    self.f_q_837((x_6285 as f64), (y_6284 as f64), &(if (self.f_hs_831_0((((x_6285 as f64) * 3.3) + (i64f(m::floor(((y_6284 as f64) / 5.0))) as f64))) < 0.3) { self.f_mx_832(&self.g_P_5835.r().d[18].get(), &self.g_P_5835.r().d[6].get(), 0.5) } else { (if ((x_6285 as f64) < (99.0 + (u_6287 * 0.3))) { self.g_snow_5847.get() } else { self.g_P_5835.r().d[18].get() }) }), f64::NAN);
                    x_6285 = x_6285 + 1;
                }
                y_6284 = y_6284 + 1;
            }
        }
        y_3_8875 = 26;;
        'l3: while (y_3_8875 < L_6291) {
            v_6288 = (y_3_8875 - 26);;
            o_6295 = (if (g_6290 > 0.3) { ((((g_6290 - 0.3) * m::pow(((v_6288 as f64) / 33.0), 1.6)) * 13.0) * (0.75 + (0.25 * m::sin(((self.g_t_5836.get() * 1.7) - ((v_6288 as f64) * 0.12)))))) } else { 0.0 });;
            h_3_8871 = (wv_6289 * (0.8 + ((v_6288 as f64) * 0.014)));;
            u_3_8878 = (if ((y_3_8875 as f64) > tear_6294) { self.f_clamp_828_0((1.0 - (((y_3_8875 as f64) - tear_6294) / 16.0)), 0, 1) } else { 1.0 });;
            if ((y_3_8875 as f64) > tear_6294) {
                h_3_8871 = (h_3_8871 + (((y_3_8875 as f64) - tear_6294) * 0.34));;
            }
            i_6286 = 0;;
            'l4: while ((i_6286 as f64) < h_3_8871) {
                'c4: {
                    x_3_8881 = (((99.0 - (h_3_8871 / 2.0)) + (i_6286 as f64)) + o_6295);;
                    c_6297 = self.f_mod_833((((y_3_8875 as f64) - (self.g_t_5836.get() * 15.0)) + ((((i_6286 * 5) % 3) * 4) as f64)), 13);;
                    if ((u_3_8878 < 1.0) && (self.f_hs_831_0((((i64f(m::floor((((y_3_8875 as f64) - (self.g_t_5836.get() * 11.0)) / 2.0))) as f64) * 1.3) + ((i_6286 as f64) * 5.1))) > (u_3_8878 * 0.9))) {
                        break 'c4;
                    }
                    self.f_q_837(x_3_8881, (y_3_8875 as f64), &(if (c_6297 < 7.0) { f0_6292.clone() } else { (if (c_6297 < 11.0) { f1_6293.clone() } else { c2_6298.clone() }) }), 0.95);
                }
                i_6286 = i_6286 + 1;
            }
            y_3_8875 = y_3_8875 + 1;
        }
        if (g_6290 > 0.6) {
            i_3_8888 = 0;;
            'l5: while (i_3_8888 < 12) {
                'c5: {
                    u_4_8879 = self.f_mod_833(((self.g_t_5836.get() * 0.42) + ((i_3_8888 as f64) * 0.381)), 1);;
                    v_3_8884 = self.f_hs_831_0(((i_3_8888 as f64) * 3.7));;
                    y_4_8876 = ((42.0 + (v_3_8884 * 8.0)) - ((u_4_8879 * (12.0 + (16.0 * v_3_8884))) * m::min(1.3, g_6290)));;
                    x_4_8882 = (((99 + 4) as f64) + (u_4_8879 * (13.0 + (14.0 * v_3_8884))));;
                    if ((u_4_8879 > 0.92) || (y_4_8876 < ((26 - 1) as f64))) {
                        break 'c5;
                    }
                    h_4_8872 = (((g_6290 - 0.6) * 9.0) * m::sin((u_4_8879 * 3.141592653589793)));;
                    self.f_bar_838_2(x_4_8882, y_4_8876, h_4_8872, 1, &(if ((i_3_8888 % 3) != 0) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), 0.9);
                    self.f_bar_838_2((x_4_8882 - (h_4_8872 * 0.6)), (y_4_8876 + 1.0), (h_4_8872 * 0.7), 1, &self.g_fs_5862.get(), 0.8);
                }
                i_3_8888 = i_3_8888 + 1;
            }
        }
        h_5_8873 = (((1.2 + (wv_6289 * 0.55)) * (if (tear_6294 > 60.0) { 1.0 } else { 0.3 })) * (1.0 - (0.6 * self.g_s_5834.r().d[23].get())));;
        i_4_8889 = 0;;
        'l6: while (i_4_8889 < 5) {
            v_4_8885 = self.f_mod_833(((self.g_t_5836.get() * 1.3) + ((i_4_8889 as f64) * 0.37)), 1);;
            self.f_bar_838_4((99.0 + (((i_4_8889 - 2) as f64) * (0.8 + ((v_4_8885 * h_5_8873) * 0.55)))), (((L_6291 - 1) as f64) - ((h_5_8873 * m::sin((v_4_8885 * 3.141592653589793))) * (0.5 + (0.7 * self.f_hs_831_1((i_4_8889 * 3)))))), 2, (1 + (i_4_8889 % 2)), &(if ((i_4_8889 % 2) != 0) { self.g_fs_5862.get() } else { self.g_fo_5861.get() }), f64::NAN);
            i_4_8889 = i_4_8889 + 1;
        }
        self.f_bar_838_1((((99 - 2) as f64) - h_5_8873), L_6291, (4.0 + (h_5_8873 * 2.0)), 1, &self.g_fo_5861.get(), f64::NAN);
    }

    fn f_bursts_897(&self, tb_6274: f64, z_6275: i64, k_6276: f64) {
        let mut A_6277: f64 = f64::NAN;
        let mut g_6278: f64 = f64::NAN;
        A_6277 = self.g_s_5834.r().d[20].get();
        g_6278 = (0.8 + (0.4 * self.f_hs_831_0((k_6276 * 1.7))));
        self.f_plume_893(tb_6274, ((2.0 + (A_6277 * 1.1)) * g_6278), k_6276, 49, i64f(m::round(self.f_high_895_1(49))), (5.0 + (A_6277 * 0.4)), 1.1);
        self.f_plume_893((tb_6274 - 0.55), ((1.0 + (A_6277 * 1.35)) * (0.8 + (0.4 * self.f_hs_831_0((k_6276 * 2.9))))), (k_6276 + 0.3), 64, (i64f(m::round(self.f_high_895_1(64))) - 1), (4.0 + (A_6277 * 0.5)), 1.0);
        self.f_plume_893((tb_6274 - 1.25), ((A_6277 * 1.2) * (0.8 + (0.4 * self.f_hs_831_0((k_6276 * 4.1))))), (k_6276 + 0.6), 103, i64f(m::round(self.f_high_895_1(103))), (5.0 + (A_6277 * 0.5)), 0.8);
        self.f_plume_893((tb_6274 - 1.8), ((A_6277 * 1.05) * (0.7 + (0.5 * self.f_hs_831_0((k_6276 * 5.3))))), (k_6276 + 0.8), 124, i64f(m::round(self.f_high_895_1(124))), (5.0 + (A_6277 * 0.4)), 0.8);
    }

    fn f_wash_896(&self) {
        let l_g_RK_5813 = self.g_RK_5813.sl();
        let mut x_6258: i64 = 0;
        let mut y_6259: i64 = 0;
        let mut n_6260: i64 = 0;
        let mut tb_6261: f64 = f64::NAN;
        let mut k_6262: f64 = f64::NAN;
        let mut u_6263: f64 = f64::NAN;
        let mut h_6264: f64 = f64::NAN;
        let mut hh_6265: f64 = f64::NAN;
        let mut L_6266: i64 = 0;
        let mut e_6267: f64 = f64::NAN;
        let mut T_6268: i64 = 0;
        let mut v_6269: f64 = f64::NAN;
        let mut y0_6270: f64 = f64::NAN;
        let mut y1_6271: f64 = f64::NAN;
        let mut nz_6272: f64 = f64::NAN;
        let mut Tr_6273: f64 = f64::NAN;
        let mut y_2_8848: i64 = 0;
        let mut y_3_8849: i64 = 0;
        let mut tb_3_8852: f64 = f64::NAN;
        let mut y0_2_8859: f64 = f64::NAN;
        let mut n_3_8862: i64 = 0;
        let mut e_2_8865: i64 = 0;
        T_6268 = (i32i(i64f(m::floor(self.g_s_5834.r().d[27].get()))) & i32i(63));
        x_6258 = 44;;
        'l1: while (x_6258 < 128) {
            'c1: {
                L_6266 = i64f(m::round(self.f_high_895_1(x_6258)));;
                y_6259 = 55.max(L_6266);;
                'l2: while (y_6259 < 64) {
                    self.f_px_890(((y_6259 * 128) + x_6258), T_6268);
                    y_6259 = y_6259 + 1;
                }
                if ((x_6258 < 50) && !(l_g_RK_5813.geti(((59 * 128) + x_6258)) != 0)) {
                    break 'c1;
                }
                tb_6261 = ((self.g_s_5834.r().d[25].get() * self.g_Q0_5860.get()) - ((0.max((x_6258 - 49)) as f64) * 0.026));;
                k_6262 = self.g_s_5834.r().d[26].get();;
                if (tb_6261 < 0.0) {
                    tb_6261 = (tb_6261 + self.g_Q0_5860.get());;
                    k_6262 = k_6262 - 1.0;
                }
                nz_6272 = self.f_noise_836((((x_6258 as f64) / 5.0) + (k_6262 * 7.3)), (k_6262 * 1.9));;
                h_6264 = (((1.4 + (self.g_s_5834.r().d[20].get() * 0.95)) * (0.3 + (0.95 * nz_6272))) * (if (x_6258 < 74) { 0.8 } else { 1.0 }));;
                Tr_6273 = (0.5 + (0.03 * h_6264));;
                u_6263 = (tb_6261 / Tr_6273);;
                hh_6265 = (if (u_6263 < 1.0) { (h_6264 * ((2.0 * u_6263) - (u_6263 * u_6263))) } else { (h_6264 * m::max(0.0, (1.0 - ((u_6263 - 1.0) * 0.42)))) });;
                y0_6270 = ((L_6266 as f64) - hh_6265);;
                y_2_8848 = (26 + 2).max(i64f(m::floor(y0_6270)));;
                'l3: while (y_2_8848 < L_6266) {
                    n_6260 = ((y_2_8848 * 128) + x_6258);;
                    if ((l_g_RK_5813.geti(n_6260) != 0) && (l_g_RK_5813.geti(n_6260) != 12)) {
                        self.f_q_837((x_6258 as f64), (y_2_8848 as f64), &(if (((y_2_8848 as f64) < (y0_6270 + 2.0)) || ((((x_6258 * 3) + y_2_8848) % 5) > (if (u_6263 < 1.2) { 0 } else { 2 }))) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), f64::NAN);
                    }
                    y_2_8848 = y_2_8848 + 1;
                }
                if (((u_6263 > 1.0) && (h_6264 > 2.0)) && (self.f_hs_831_0((((x_6258 as f64) * 3.1) + k_6262)) < 0.42)) {
                    v_6269 = (tb_6261 - Tr_6273);;
                    y1_6271 = ((((((L_6266 as f64) - h_6264) + ((v_6269 * v_6269) * 5.0)) + (v_6269 * 3.0)) + 3.0) + (h_6264 * 0.3));;
                    y0_2_8859 = (((L_6266 as f64) - h_6264) + (m::max(0.0, (v_6269 - 0.7)) * (5.0 + (3.0 * self.f_hs_831_1(x_6258)))));;
                    y_3_8849 = (26 + 2).max(i64f(m::floor(y0_2_8859)));;
                    'l4: while ((y_3_8849 as f64) < m::min((L_6266 as f64), y1_6271)) {
                        n_3_8862 = ((y_3_8849 * 128) + x_6258);;
                        if ((l_g_RK_5813.geti(n_3_8862) != 0) && (l_g_RK_5813.geti(n_3_8862) != 12)) {
                            self.f_q_837((x_6258 as f64), (y_3_8849 as f64), &(if (((y_3_8849 + x_6258) % 4) != 0) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), f64::NAN);
                        }
                        y_3_8849 = y_3_8849 + 1;
                    }
                }
                e_6267 = (0.3 + (0.7 * (if (u_6263 < 1.0) { self.f_sm_830_0(u_6263, 0, 1) } else { (1.0 - self.f_sm_830_0(tb_6261, 1, 5)) })));;
                e_2_8865 = (1 + i64f(m::round(((e_6267 * (1.6 + (self.g_s_5834.r().d[20].get() * 0.16))) * (self.f_noise_836(((((x_6258 + 40) as f64) - (self.g_t_5836.get() * 2.2)) / 7.0), 3.3) + 0.15)))));;
                if ((l_g_RK_5813.geti((((L_6266 - 1) * 128) + x_6258)) != 0) || ((x_6258 > 74) && (x_6258 < 93))) {
                    self.f_bar_838_0(x_6258, L_6266, 1, e_2_8865, &self.g_fo_5861.get(), f64::NAN);
                    self.f_q_837((x_6258 as f64), ((L_6266 + e_2_8865) as f64), &self.g_fs_5862.get(), 0.8);
                }
            }
            x_6258 = x_6258 + 1;
        }
        tb_3_8852 = (self.g_s_5834.r().d[25].get() * self.g_Q0_5860.get());;
        self.f_bursts_897(tb_3_8852, 0, self.g_s_5834.r().d[26].get());
        self.f_bursts_897((tb_3_8852 + self.g_Q0_5860.get()), 0, (self.g_s_5834.r().d[26].get() - 1.0));
    }

    fn f_bar_838_6(&self, x_5963: i64, y_5964: f64, w_5965: i64, h_5966: i64, c_5967: &Arr<f64>, a_5968: f64) {
        let mut j_5969: i64 = 0;
        let mut i_5970: i64 = 0;
        let mut x_2_8694: i64 = 0;
        let mut y_2_8695: i64 = 0;
        let mut w_2_8696: i64 = 0;
        x_2_8694 = x_5963;;
        y_2_8695 = i64f(m::round(y_5964));;
        w_2_8696 = w_5965;;
        j_5969 = 0;
        'l1: while (j_5969 < h_5966) {
            i_5970 = 0;
            'l2: while (i_5970 < w_2_8696) {
                self.f_q_837(((x_2_8694 + i_5970) as f64), ((y_2_8695 + j_5969) as f64), &c_5967, a_5968);
                i_5970 = i_5970 + 1;
            }
            j_5969 = j_5969 + 1;
        }
    }

    fn f_spout_898(&self) {
        let mut W0_6279: f64 = f64::NAN;
        let mut h_6280: f64 = f64::NAN;
        let mut i_6281: i64 = 0;
        let mut u_6282: f64 = f64::NAN;
        let mut y_6283: f64 = f64::NAN;
        let mut i_3_8868: f64 = f64::NAN;
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[28].get(); let t2 = (t1 + self.g_dt_5837.get()); t0.d[28].set(t2);  };
        W0_6279 = self.f_by_868(&self.g_BW_5869);
        h_6280 = self.f_by_868(&self.g_BH_5870);
        if (self.g_s_5834.r().d[28].get() > W0_6279) {
            self.g_s_5834.r().d[28].set(0.0);;
            { let t3 = self.g_s_5834.get(); let t4 = t3.d[29].get(); let n_ = t4 + 1.0; t3.d[29].set(n_);  };
        }
        h_6280 = (h_6280 * (0.85 + (0.3 * self.f_hs_831_0((self.g_s_5834.r().d[29].get() * 1.3)))));;
        u_6282 = self.g_s_5834.r().d[28].get();;
        self.f_plume_893(u_6282, h_6280, (self.g_s_5834.r().d[29].get() + 0.2), 56, 55, (2.6 + (h_6280 * 0.13)), 0.5);
        self.f_plume_893((u_6282 - 0.3), (h_6280 * 0.6), (self.g_s_5834.r().d[29].get() + 0.7), 56, 55, (3.0 + (h_6280 * 0.16)), 0.8);
        if ((u_6282 > 0.8) && (u_6282 < 4.0)) {
            i_6281 = 0;;
            'l1: while (i_6281 < 5) {
                y_6283 = ((55.0 + ((u_6282 - 0.8) * 3.0)) - ((i_6281 as f64) * 0.6));;
                if ((y_6283 < self.f_high_895_1(56)) && (y_6283 > 54.0)) {
                    self.f_bar_838_6((51 + (i_6281 * 3)), y_6283, 2, 2, &(if ((i_6281 % 2) != 0) { self.g_fo_5861.get() } else { self.g_fs_5862.get() }), f64::NAN);
                }
                i_6281 = i_6281 + 1;
            }
        }
        if (u_6282 > (W0_6279 - 1.6)) {
            i_3_8868 = (((u_6282 - W0_6279) + 1.6) / 1.6);;
            self.f_bar_838_1((55.0 - i_3_8868), 54, (3.0 + (2.0 * i_3_8868)), 1, &self.g_fs_5862.get(), 0.7);
            self.f_bar_838_0(56, 53, 2, 1, &self.g_fs_5862.get(), (0.7 * i_3_8868));
        }
    }

    fn f_fogsea_915(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6430: f64 = f64::NAN;
        let mut x_6431: i64 = 0;
        let mut y_6432: i64 = 0;
        let mut v_6433: f64 = f64::NAN;
        let mut n_6434: i64 = 0;
        let mut yl_6435: f64 = f64::NAN;
        let mut c_6436: Arr<f64> = <Arr<f64>>::u();
        let mut d_6437: Arr<f64> = <Arr<f64>>::u();
        let mut e_6438: Arr<f64> = <Arr<f64>>::u();
        a_6430 = self.g_w_5838.r().get(4);
        c_6436 = self.f_mx_832(&self.g_P_5835.r().d[8].get(), &self.g_P_5835.r().d[7].get(), 0.2);
        d_6437 = self.f_mx_832(&c_6436, &self.g_WHITE_5833, ((0.22 * self.g_wd_5840.get()) + 0.06));
        if (a_6430 < 0.02) {
            return;
        }
        x_6431 = 0;;
        'l1: while (x_6431 < 128) {
            yl_6435 = (((45.0 + (9.0 * (self.f_noise_836((((x_6431 as f64) - (self.g_t_5836.get() * 1.6)) / 24.0), (self.g_t_5836.get() * 0.03)) - 0.5))) + (5.0 * (self.f_noise_836((((x_6431 as f64) - (self.g_t_5836.get() * 2.6)) / 9.0), 4.0) - 0.5))) + (2.4 * m::sin((self.g_t_5836.get() * 0.23))));;
            y_6432 = 36;;
            'l2: while (y_6432 < 64) {
                v_6433 = (if ((y_6432 as f64) < (yl_6435 - 3.0)) { 0.28 } else { (if ((y_6432 as f64) < yl_6435) { 0.55 } else { (if ((y_6432 as f64) < (yl_6435 + 2.0)) { 0.8 } else { 0.9 }) }) });;
                v_6433 = (v_6433 * a_6430);;
                e_6438 = (if (((y_6432 as f64) >= yl_6435) && ((y_6432 as f64) < (yl_6435 + 1.6))) { d_6437.clone() } else { c_6436.clone() });;
                n_6434 = (((y_6432 * 128) + x_6431) * 3);;
                { let t0 = n_6434; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((e_6438.get(0) - (l_g_fb_5.geti(n_6434) as f64)) * v_6433)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (n_6434 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((e_6438.get(1) - (l_g_fb_5.geti((n_6434 + 1)) as f64)) * v_6433)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (n_6434 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((e_6438.get(2) - (l_g_fb_5.geti((n_6434 + 2)) as f64)) * v_6433)); l_g_fb_5.set(t6, t8);  };
                y_6432 = y_6432 + 1;
            }
            x_6431 = x_6431 + 1;
        }
    }

    fn f_bend_904(&self, x_6326: f64, y_6327: f64) -> [f64; 2] {
        let mut d_6328: f64 = f64::NAN;
        let mut g_6329: f64 = f64::NAN;
        let mut o_6330: f64 = f64::NAN;
        let mut l_6331: f64 = f64::NAN;
        let mut ph_6332: f64 = f64::NAN;
        if ((x_6326 > 105.0) && (y_6327 > 30.0)) {
            return [(((((0.35 * self.g_s_5834.r().d[21].get()) * m::sin((self.g_t_5836.get() * 1.9))) * (119.0 - x_6326)) * 0.15) + ((self.g_s_5834.r().d[21].get() * (119.0 - x_6326)) * 0.1)), ((0.12 * self.g_s_5834.r().d[21].get()) * m::sin((self.g_t_5836.get() * 2.3)))];
        }
        d_6328 = (m::sqrt((((x_6326 - 87.0) * (x_6326 - 87.0)) + ((y_6327 - 27.0) * (y_6327 - 27.0)))) / 46.0);
        g_6329 = self.g_s_5834.r().d[21].get();
        l_6331 = self.f_clamp_828_3(((86.0 - x_6326) / 40.0), (-0.4), 1);
        ph_6332 = ((self.g_t_5836.get() * (0.8 + (1.9 * g_6329))) - (x_6326 * 0.045));
        if ((y_6327 > 26.0) && (x_6326 > 75.0)) {
            return [0.0, 0.0];
        }
        o_6330 = (((((g_6329 * g_6329) * 4.6) + (g_6329 * 1.6)) * (0.72 + (0.28 * m::sin((ph_6332 * 0.7))))) + (0.45 * m::sin(ph_6332)));;
        return [(o_6330 * m::pow(d_6328, 1.5)), (if (l_6331 > 0.0) { (l_6331 * (((self.g_s_5834.r().d[19].get() * 3.0) + ((0.5 + (1.5 * g_6329)) * m::sin(ph_6332))) - (2.0 * g_6329))) } else { ((d_6328 * 0.5) * m::sin((ph_6332 + 1.0))) })];
    }

    fn f_shed_906(&self) {
        let mut i_6361: i64 = 0;
        let mut p_6362: [f64; 5] = <[f64; 5]>::u();
        let mut o_6363: [f64; 2] = <[f64; 2]>::u();
        let mut tg_6364: f64 = f64::NAN;
        let mut z_6365: f64 = f64::NAN;
        let mut i_2_8942: f64 = f64::NAN;
        let mut i_3_8943: i64 = 0;
        let mut z_3_8945: i64 = 0;
        let mut p_3_8947: R<S18> = <R<S18>>::u();
        let mut o_3_8949: f64 = f64::NAN;
        tg_6364 = self.g_s_5834.r().d[16].get();
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[36].get(); let t2 = (t1 - self.g_dt_5837.get()); t0.d[36].set(t2);  };
        i_6361 = 0;;
        'l1: while (i_6361 < self.g_PAD_5826.len()) {
            { let t3 = (self.g_s_5834.r().ps_.get()); let t4 = i_6361; let t5 = t3.get(t4); let t6 = (t5 + self.f_clamp_828_1((tg_6364 - self.g_s_5834.r().ps_.r().get(i_6361)), ((-0.16) * self.g_dt_5837.get()), (0.11 * self.g_dt_5837.get()))); t3.set(t4, t6);  };
            z_6365 = { let t7 = self.g_s_5834.r().pv_.r().get(i_6361); if tr(t7) { t7 } else { 0.0 } };;
            z_6365 = (z_6365 + ((((-(self.g_s_5834.r().pd_.r().get(i_6361))) * 60.0) - (z_6365 * 5.0)) * self.g_dt_5837.get()));;
            self.g_s_5834.r().pv_.r().set(i_6361, z_6365);;
            { let t8 = (self.g_s_5834.r().pd_.get()); let t9 = i_6361; let t10 = t8.get(t9); let t11 = (t10 + (z_6365 * self.g_dt_5837.get())); t8.set(t9, t11);  };
            i_6361 = i_6361 + 1;
        }
        if ((self.g_s_5834.r().d[16].get() > 0.8) && (self.g_s_5834.r().d[36].get() <= 0.0)) {
            i_2_8942 = vgf(&([2.0, 0.0, 4.0, 1.0, 3.0]), (self.g_s_5834.r().d[37].get() % 5.0));;
            { let t12 = self.g_s_5834.get(); let t13 = t12.d[37].get(); let n_ = t13 + 1.0; t12.d[37].set(n_);  };
            self.g_s_5834.r().d[36].set(7.0);;
            p_6362 = self.g_PAD_5826.getf(i_2_8942);;
            o_6363 = self.f_bend_904(p_6362[0], p_6362[1]);;
            self.g_s_5834.r().fallS_.set(R::new(S18 { x_: Cell::new(((p_6362[0] + o_6363[0]) - 2.0)), y_: Cell::new((p_6362[1] + 1.0)), v_: Cell::new(4.0), w_: Cell::new((p_6362[2] * 0.8)), a_: Cell::new(0.0) }));;
            self.g_s_5834.r().ps_.r().setf(i_2_8942, 0.35);;
            self.g_s_5834.r().pd_.r().setf(i_2_8942, 1.4);;
            self.g_s_5834.r().pv_.r().setif(i_2_8942, (-26));;
        }
        p_3_8947 = self.g_s_5834.r().fallS_.get();;
        if p_3_8947.clone().some() {
            {  let t14 = p_3_8947.v_.get(); let t15 = (t14 + (46.0 * self.g_dt_5837.get())); p_3_8947.v_.set(t15);  };
            {  let t16 = p_3_8947.y_.get(); let t17 = (t16 + (p_3_8947.v_.get() * self.g_dt_5837.get())); p_3_8947.y_.set(t17);  };
            {  let t18 = p_3_8947.a_.get(); let t19 = (t18 + self.g_dt_5837.get()); p_3_8947.a_.set(t19);  };
            z_3_8945 = (if (p_3_8947.x_.get() > 71.0) { (26 - 1) } else { 59 });;
            i_3_8943 = 0;;
            'l2: while (i_3_8943 < 20) {
                o_3_8949 = (p_3_8947.y_.get() + ((self.f_hs_831_0(((i_3_8943 as f64) * 3.1)) - 0.5) * (3.0 + (p_3_8947.a_.get() * 14.0))));;
                if ((o_3_8949 < ((z_3_8945 + 1) as f64)) && (o_3_8949 > 4.0)) {
                    self.f_bar_838_4((p_3_8947.x_.get() + (((self.f_hs_831_0(((i_3_8943 as f64) * 7.7)) - 0.5) * p_3_8947.w_.get()) * (1.0 + (p_3_8947.a_.get() * 0.7)))), o_3_8949, (if (self.f_hs_831_1(i_3_8943) < 0.5) { 3 } else { 2 }), (if (self.f_hs_831_1((i_3_8943 * 2)) < 0.4) { 2 } else { 1 }), &(if ((i_3_8943 % 4) == 3) { self.g_P_5835.r().d[18].get() } else { self.g_snow_5847.get() }), f64::NAN);
                }
                i_3_8943 = i_3_8943 + 1;
            }
            if (p_3_8947.y_.get() > ((z_3_8945 + 12) as f64)) {
                self.g_s_5834.r().fallS_.set(<R<S18>>::u());;
            }
        }
    }

    fn f_cr_866(&self, a_6093: f64, b_6094: f64, c_6095: f64, d_6096: f64, t_6097: f64) -> f64 {
        return (0.5 * ((((2.0 * b_6094) + ((c_6095 - a_6093) * t_6097)) + ((((((2.0 * a_6093) - (5.0 * b_6094)) + (4.0 * c_6095)) - d_6096) * t_6097) * t_6097)) + (((((((3.0 * b_6094) - a_6093) - (3.0 * c_6095)) + d_6096) * t_6097) * t_6097) * t_6097)));
    }

    fn f_limbs_865(&self, o_6079: i64, f_6080: u16) -> Arr<[f64; 6]> {
        let mut i_6081: i64 = 0;
        let mut j_6082: i64 = 0;
        let mut n_6083: i64 = 0;
        let mut a_6084: [f64; 2] = <[f64; 2]>::u();
        let mut b_6085: [f64; 3] = <[f64; 3]>::u();
        let mut c_6086: [f64; 3] = <[f64; 3]>::u();
        let mut d_6087: [f64; 3] = <[f64; 3]>::u();
        let mut u_6088: i64 = 0;
        let mut v_6089: f64 = f64::NAN;
        let mut A_6090: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut out_6091: Arr<[f64; 6]> = <Arr<[f64; 6]>>::u();
        let mut Q_6092: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut j_2_8729: i64 = 0;
        let mut a_3_8732: [f64; 3] = <[f64; 3]>::u();
        out_6091 = Arr::<[f64; 6]>::of(vec![]);
        i_6081 = 0;;
        'l1: while (i_6081 < self.g_LIMB_5825.len()) {
            A_6090 = self.g_LIMB_5825.get(i_6081);;
            Q_6092 = Arr::<[f64; 3]>::of(vec![]);
            j_6082 = 0;;
            'l2: while (j_6082 < A_6090.len()) {
                a_6084 = self.call7(f_6080, A_6090.at(j_6082)[0], A_6090.at(j_6082)[1]);;
                let _ = Q_6092.push([(A_6090.at(j_6082)[0] + a_6084[0]), (A_6090.at(j_6082)[1] + a_6084[1]), A_6090.at(j_6082)[2]]);
                j_6082 = j_6082 + 1;
            }
            j_2_8729 = 0;;
            'l3: while (j_2_8729 < (Q_6092.len() - 1)) {
                a_3_8732 = Q_6092.get(0.max((j_2_8729 - 1)));;
                b_6085 = Q_6092.get(j_2_8729);;
                c_6086 = Q_6092.get((j_2_8729 + 1));;
                d_6087 = Q_6092.get((Q_6092.len() - 1).min((j_2_8729 + 2)));;
                n_6083 = i64f(m::ceil((m::max(m::abs((c_6086[0] - b_6085[0])), m::abs((c_6086[1] - b_6085[1]))) * 1.5)));;
                u_6088 = 0;;
                'l4: while (u_6088 < n_6083) {
                    v_6089 = ((u_6088 as f64) / (n_6083 as f64));;
                    let _ = out_6091.clone().push([self.f_cr_866(a_3_8732[0], b_6085[0], c_6086[0], d_6087[0], v_6089), self.f_cr_866(a_3_8732[1], b_6085[1], c_6086[1], d_6087[1], v_6089), self.f_lerp_829(b_6085[2], c_6086[2], v_6089), self.f_cr_866(a_3_8732[0], b_6085[0], c_6086[0], d_6087[0], (v_6089 + 0.1)), self.f_cr_866(a_3_8732[1], b_6085[1], c_6086[1], d_6087[1], (v_6089 + 0.1)), (i_6081 as f64)]);
                    u_6088 = u_6088 + 1;
                }
                j_2_8729 = j_2_8729 + 1;
            }
            i_6081 = i_6081 + 1;
        }
        return out_6091.clone();
    }

    fn f_done_875(&self, ia_6113: f64) {
        let mut L_6114: f64 = f64::NAN;
        L_6114 = m::max((self.g_sunV_5854.get() * 0.6), (self.g_s_5834.r().d[32].get() * 0.5));
        if (L_6114 > (self.g_moonV_5855.get() * 0.5)) {
            self.f_cutOff_842(&self.g_ik_5845.get(), ia_6113, &self.g_low_5846.get(), L_6114, (-1));
        } else {
            self.f_cutOff_842(&self.g_ik_5845.get(), ia_6113, &self.g_snow_5847.get(), (self.g_moonV_5855.get() * 0.5), (-1));
        }
    }

    fn f_tree_905(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let mut S_6333: Arr<[f64; 6]> = <Arr<[f64; 6]>>::u();
        let mut i_6334: i64 = 0;
        let mut k_6335: f64 = f64::NAN;
        let mut m_6336: [f64; 6] = <[f64; 6]>::u();
        let mut h_6337: f64 = f64::NAN;
        let mut x_6338: f64 = f64::NAN;
        let mut y_6339: f64 = f64::NAN;
        let mut nx_6340: f64 = f64::NAN;
        let mut ny_6341: f64 = f64::NAN;
        let mut L_6342: f64 = f64::NAN;
        let mut a_6343: f64 = f64::NAN;
        let mut c_6344: Arr<f64> = <Arr<f64>>::u();
        let mut p_6345: [f64; 5] = <[f64; 5]>::u();
        let mut o_6346: [f64; 2] = <[f64; 2]>::u();
        let mut u_6347: f64 = f64::NAN;
        let mut v_6348: f64 = f64::NAN;
        let mut C0_6349: Arr<f64> = <Arr<f64>>::u();
        let mut C1_6350: Arr<f64> = <Arr<f64>>::u();
        let mut C2_6351: Arr<f64> = <Arr<f64>>::u();
        let mut C3_6352: Arr<f64> = <Arr<f64>>::u();
        let mut N0_6353: Arr<f64> = <Arr<f64>>::u();
        let mut K_6354: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sc_6355: f64 = f64::NAN;
        let mut wet_6356: f64 = f64::NAN;
        let mut side_6357: f64 = f64::NAN;
        let mut Sg_6358: Arr<f64> = <Arr<f64>>::u();
        let mut G_6359: f64 = f64::NAN;
        let mut wv_6360: f64 = f64::NAN;
        let mut i_2_8906: i64 = 0;
        let mut i_3_8907: i64 = 0;
        let mut m_3_8909: [f64; 6] = <[f64; 6]>::u();
        let mut m_4_8910: [f64; 6] = <[f64; 6]>::u();
        let mut m_5_8911: [f64; 2] = <[f64; 2]>::u();
        let mut m_6_8912: [f64; 2] = <[f64; 2]>::u();
        let mut L_3_8916: Arr<[f64; 6]> = <Arr<[f64; 6]>>::u();
        let mut h_3_8918: f64 = f64::NAN;
        let mut a_3_8920: f64 = f64::NAN;
        let mut a_4_8921: f64 = f64::NAN;
        let mut k_3_8923: i64 = 0;
        let mut k_4_8924: i64 = 0;
        let mut k_5_8925: i64 = 0;
        let mut u_3_8927: i64 = 0;
        let mut u_4_8928: f64 = f64::NAN;
        let mut v_3_8930: i64 = 0;
        let mut v_4_8931: f64 = f64::NAN;
        let mut x_3_8933: i64 = 0;
        let mut y_3_8935: i64 = 0;
        let mut c_3_8938: Arr<f64> = <Arr<f64>>::u();
        S_6333 = self.f_limbs_865(0, 904);
        C0_6349 = self.f_mx_832(&self.g_P_5835.r().d[21].get(), &self.g_low_5846.get(), (0.35 * self.g_sunV_5854.get()));
        C1_6350 = self.f_mx_832(&self.g_P_5835.r().d[21].get(), &self.g_P_5835.r().d[22].get(), 0.5);
        C2_6351 = self.g_P_5835.r().d[22].get();
        C3_6352 = self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_ik_5845.get(), 0.3);
        wet_6356 = (0.12 * self.g_s_5834.r().d[15].get());
        if (self.g_moonV_5855.get() > 0.02) {
            C0_6349 = self.f_mx_832(&C0_6349, &self.g_snow_5847.get(), (0.25 * self.g_moonV_5855.get()));;
        }
        if (self.g_s_5834.r().d[32].get() > 0.02) {
            C0_6349 = self.f_mx_832(&C0_6349, &self.g_low_5846.get(), (0.4 * self.g_s_5834.r().d[32].get()));;
        }
        self.f_cutOn_841();
        i_6334 = 0;;
        'l1: while (i_6334 < S_6333.len()) {
            m_6336 = S_6333.get(i_6334);;
            nx_6340 = (m_6336[3] - m_6336[0]);;
            ny_6341 = (m_6336[4] - m_6336[1]);;
            L_6342 = { let t0 = m::sqrt(((nx_6340 * nx_6340) + (ny_6341 * ny_6341))); if tr(t0) { t0 } else { 1.0 } };;
            h_6337 = (m_6336[2] / 2.0);;
            a_6343 = ((-ny_6341) / L_6342);;
            k_6335 = (nx_6340 / L_6342);;
            u_6347 = (-h_6337);;
            'l2: while (u_6347 <= h_6337) {
                'c2: {
                    v_6348 = (u_6347 / h_6337);;
                    x_6338 = (m_6336[0] - (a_6343 * u_6347));;
                    y_6339 = (m_6336[1] - (k_6335 * u_6347));;
                    if ((m_6336[5] == 0.0) && (y_6339 > (26.0 + 1.4))) {
                        break 'c2;
                    }
                    side_6357 = (if ((m_6336[5] < 1.0) && (i_6334 < 26)) { v_6348 } else { v_6348 });
                    c_6344 = (if (side_6357 > 0.5) { C0_6349.clone() } else { (if (side_6357 > (-0.1)) { C1_6350.clone() } else { C2_6351.clone() }) });;
                    if ((((i_6334 + (i64f(m::round(u_6347)) * 4)) % 9) == 0) && (h_6337 > 1.4)) {
                        c_6344 = (if (c_6344.clone().same(&C0_6349.clone())) { C1_6350.clone() } else { C3_6352.clone() });;
                    }
                    if ((v_6348 < (-0.8)) && (h_6337 > 1.6)) {
                        c_6344 = C3_6352.clone();;
                    }
                    self.f_q_837((i64f(m::round(x_6338)) as f64), (i64f(m::round(y_6339)) as f64), &c_6344, f64::NAN);
                }
                u_6347 = (u_6347 + 0.8);;
            }
            i_6334 = i_6334 + 1;
        }
        self.f_done_875(0.75);
        a_3_8920 = m::max(m::max(self.g_s_5834.r().d[16].get(), (0.55 * self.g_s_5834.r().d[17].get())), (0.4 * self.g_s_5834.r().d[18].get()));;
        if (a_3_8920 > 0.05) {
            i_2_8906 = 0;;
            'l3: while (i_2_8906 < S_6333.len()) {
                m_3_8909 = S_6333.get(i_2_8906);;
                if ((m::abs((m_3_8909[4] - m_3_8909[1])) < (m::abs((m_3_8909[3] - m_3_8909[0])) * 0.9)) && (self.f_hs_831_0((((i64f(m::floor(m_3_8909[0])) as f64) * 1.7) + m_3_8909[5])) < a_3_8920)) {
                    self.f_q_837((i64f(m::round(m_3_8909[0])) as f64), (i64f(m::round((m_3_8909[1] - (m_3_8909[2] / 2.0)))) as f64), &self.g_snow_5847.get(), f64::NAN);
                }
                i_2_8906 = i_2_8906 + 1;
            }
        }
        N0_6353 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[23].get(), &self.g_low_5846.get(), (0.32 * self.g_sunV_5854.get())), &self.g_snow_5847.get(), (0.16 * self.g_moonV_5855.get()));;
        K_6354 = Arr::<Arr<f64>>::of(vec![N0_6353.clone(), self.g_P_5835.r().d[24].get(), self.g_P_5835.r().d[25].get(), self.g_P_5835.r().d[26].get()]);;
        if (self.g_s_5834.r().d[32].get() > 0.02) {
            {  let t1 = self.f_mx_832(&N0_6353, &self.g_low_5846.get(), (0.5 * self.g_s_5834.r().d[32].get())); K_6354.set(0, t1); };
        }
        Sg_6358 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[18].get(), 0.6);
        G_6359 = self.g_s_5834.r().d[21].get();
        wv_6360 = (self.g_t_5836.get() * (2.0 + (3.4 * G_6359)));
        i_3_8907 = 0;;
        'l4: while (i_3_8907 < self.g_PAD_5826.len()) {
            p_6345 = self.g_PAD_5826.get(i_3_8907);;
            o_6346 = self.f_bend_904(p_6345[0], p_6345[1]);;
            x_3_8933 = i64f(m::round((p_6345[0] + o_6346[0])));;
            y_3_8935 = i64f(m::round(((p_6345[1] + o_6346[1]) + { let t2 = self.g_s_5834.r().pd_.r().get(i_3_8907); if tr(t2) { t2 } else { 0.0 } })));;
            a_4_8921 = self.g_s_5834.r().ps_.r().get(i_3_8907);;
            sc_6355 = (p_6345[3] * 0.62);;
            L_3_8916 = self.g_PX__5827.at(i_3_8907).L_.get();;
            self.f_cutOn_841();
            h_3_8918 = f64::NAN;;
            u_3_8927 = 0;;
            k_3_8923 = 0;;
            'l5: while (k_3_8923 < L_3_8916.len()) {
                m_4_8910 = L_3_8916.get(k_3_8923);;
                if ((G_6359 > 0.3) && !same(m_4_8910[0], h_3_8918)) {
                    h_3_8918 = m_4_8910[0];;
                    u_3_8927 = i64f(m::round(((0.4 + (0.5 * G_6359)) * m::sin(((wv_6360 - (h_3_8918 * 0.33)) - (i_3_8907 as f64))))));;
                }
                v_3_8930 = (if (G_6359 > 0.5) { i64f(m::round((((-(m_4_8910[1])) * 0.35) * (G_6359 - 0.4)))) } else { 0 });;
                c_3_8938 = K_6354.getf(m_4_8910[2]);;
                if (((a_4_8921 > 0.02) && (m_4_8910[3] < ((a_4_8921 * sc_6355) + m_4_8910[5]))) && (m_4_8910[1] < 1.0)) {
                    c_3_8938 = (if ((m_4_8910[3] < ((a_4_8921 * sc_6355) - 1.6)) || (m_4_8910[2] == 0.0)) { self.g_snow_5847.get() } else { Sg_6358.clone() });;
                } else {
                    if ((self.g_s_5834.r().d[17].get() > 0.02) && (l_g_NZ_5814.getf((((((m_4_8910[1] + 20.0) * 128.0) + m_4_8910[0]) + 60.0) + ((i_3_8907 * 5) as f64))) < (self.g_s_5834.r().d[17].get() * 0.36))) {
                        c_3_8938 = Sg_6358.clone();;
                    }
                }
                if (tr(m_4_8910[4]) && (G_6359 > 0.4)) {
                    self.f_q_837(((((x_3_8933 as f64) + m_4_8910[0]) + (v_3_8930 as f64)) + 1.0), ((((y_3_8935 as f64) + m_4_8910[1]) + (u_3_8927 as f64)) - 1.0), &K_6354.get(0), f64::NAN);
                }
                self.f_q_837((((x_3_8933 as f64) + m_4_8910[0]) + (v_3_8930 as f64)), (((y_3_8935 as f64) + m_4_8910[1]) + (u_3_8927 as f64)), &c_3_8938, f64::NAN);
                k_3_8923 = k_3_8923 + 1;
            }
            self.f_cutOff_842(&self.f_mx_832(&self.g_P_5835.r().d[26].get(), &self.g_ik_5845.get(), 0.45), 0.8, &(if (self.g_sunV_5854.get() > self.g_moonV_5855.get()) { self.g_low_5846.get() } else { self.g_snow_5847.get() }), m::max(m::max((self.g_sunV_5854.get() * 0.45), (self.g_moonV_5855.get() * 0.3)), (self.g_s_5834.r().d[32].get() * 0.4)), (-1));
            if (self.g_s_5834.r().d[17].get() > 0.05) {
                k_4_8924 = 0;;
                'l6: while (k_4_8924 < self.g_PX__5827.at(i_3_8907).w_.r().len()) {
                    m_5_8911 = self.g_PX__5827.at(i_3_8907).w_.r().get(k_4_8924);;
                    self.f_bar_838_4(((x_3_8933 as f64) + m_5_8911[0]), (((y_3_8935 as f64) + m_5_8911[1]) + 1.0), 1, (1 + i64f(m::round(((2.0 * self.f_hs_831_1(((k_4_8924 * 3) + i_3_8907))) * self.g_s_5834.r().d[17].get())))), &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[7].get(), 0.25), f64::NAN);
                    k_4_8924 = (k_4_8924 + 2);;
                }
            }
            u_4_8928 = m::max(m::max(m::max(self.g_r_5839.r().get(5), self.g_r_5839.r().get(6)), (0.8 * self.g_r_5839.r().get(8))), (0.6 * self.g_r_5839.r().get(11)));;
            if ((u_4_8928 > 0.05) && (G_6359 < 0.8)) {
                k_5_8925 = 1;;
                'l7: while (k_5_8925 < self.g_PX__5827.at(i_3_8907).w_.r().len()) {
                    'c7: {
                        m_6_8912 = self.g_PX__5827.at(i_3_8907).w_.r().get(k_5_8925);;
                        v_4_8931 = self.f_mod_833(((self.g_t_5836.get() * (0.8 + (self.f_hs_831_1((k_5_8925 + (i_3_8907 * 5))) * 0.5))) + self.f_hs_831_1(((k_5_8925 * 3) + i_3_8907))), 1);;
                        if (self.f_hs_831_1(((k_5_8925 * 7) + i_3_8907)) > u_4_8928) {
                            break 'c7;
                        }
                        self.f_q_837(((x_3_8933 as f64) + m_6_8912[0]), ((((y_3_8935 as f64) + m_6_8912[1]) + 1.0) + (if (v_4_8931 < 0.4) { 0.0 } else { (((v_4_8931 - 0.4) * (v_4_8931 - 0.4)) * 46.0) })), &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[7].get(), 0.2), 0.95);
                    }
                    k_5_8925 = (k_5_8925 + 3);;
                }
            }
            i_3_8907 = i_3_8907 + 1;
        }
    }

    fn f_cells_908(&self, l_6374: &Arr<R<S29>>, K_6375: &R<S28>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6376: i64 = 0;
        let mut m_6377: R<S29> = <R<S29>>::u();
        let mut c_6378: Arr<f64> = <Arr<f64>>::u();
        let mut i_6379: f64 = f64::NAN;
        n_6376 = 0;
        'l1: while (n_6376 < l_6374.len()) {
            m_6377 = l_6374.get(n_6376);;
            c_6378 = K_6375.dg(m_6377._1_.get());;
            i_6379 = (m_6377._0_.get() * 3.0);;
            l_g_fb_5.setf(i_6379, c_6378.get(0));;
            l_g_fb_5.setf((i_6379 + 1.0), c_6378.get(1));;
            l_g_fb_5.setf((i_6379 + 2.0), c_6378.get(2));;
            n_6376 = n_6376 + 1;
        }
    }

    fn f_set_874(&self, x_6111: i64, L_6112: i64) {
        self.g_stp_5851.set(self.g_stp_5851.get() + 1);
        self.g_toneInk_5852.set(self.f_mx_832(&self.g_ik_5845.get(), &self.g_P_5835.r().d[16].get(), 0.35));;
        self.g_toneA_5853.set(self.f_clamp_828_1(((self.g_dark_5856.get() - ((0.55 * self.g_s_5834.r().d[11].get()) * m::max(0.0, (1.0 - (((x_6111 - 114).abs() as f64) / 26.0))))) - ({ let t0 = L_6112; if (t0 != 0) { t0 } else { 0 } } as f64)), 0.0, 0.8));;
    }

    fn f_smoke_910(&self) {
        let mut a_6393: f64 = f64::NAN;
        let mut i_6394: i64 = 0;
        let mut u_6395: f64 = f64::NAN;
        let mut x_6396: f64 = f64::NAN;
        let mut y_6397: f64 = f64::NAN;
        let mut c_6398: Arr<f64> = <Arr<f64>>::u();
        let mut g_6399: f64 = f64::NAN;
        a_6393 = (self.g_s_5834.r().d[13].get() * (1.0 - (0.5 * self.g_s_5834.r().d[21].get())));
        c_6398 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_snow_5847.get(), 0.34);
        g_6399 = self.g_s_5834.r().d[21].get();
        if (a_6393 < 0.03) {
            return;
        }
        i_6394 = 0;;
        'l1: while (i_6394 < 12) {
            u_6395 = self.f_mod_833(((self.g_t_5836.get() * 0.09) + ((i_6394 as f64) / 12.0)), 1);;
            y_6397 = (10.0 - ((u_6395 * 16.0) * (1.0 - (0.6 * g_6399))));;
            x_6396 = ((119.0 + (m::sin(((u_6395 * 7.0) - (self.g_t_5836.get() * 0.5))) * (0.6 + (2.4 * u_6395)))) + ((g_6399 * u_6395) * 26.0));;
            self.f_bar_838_2(x_6396, y_6397, (1.0 + (2.6 * u_6395)), (if (u_6395 > 0.3) { 2 } else { 1 }), &c_6398, ((a_6393 * 0.62) * (1.0 - u_6395)));
            if ((i_6394 % 2) != 0) {
                self.f_q_837((x_6396 - 1.0), (y_6397 + 1.0), &c_6398, ((a_6393 * 0.4) * (1.0 - u_6395)));
            }
            i_6394 = i_6394 + 1;
        }
    }

    fn f_house_909(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let mut g_6380: f64 = f64::NAN;
        let mut li_6381: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6382: f64 = f64::NAN;
        let mut wa_6383: Arr<f64> = <Arr<f64>>::u();
        let mut K_6384: R<S28> = <R<S28>>::u();
        let mut i_6385: i64 = 0;
        let mut m_6386: R<S29> = <R<S29>>::u();
        let mut x_6387: f64 = f64::NAN;
        let mut n_6388: f64 = f64::NAN;
        let mut u_6389: i64 = 0;
        let mut Sg_6391: Arr<f64> = <Arr<f64>>::u();
        let mut sb_6392: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_8957: f64 = f64::NAN;
        let mut u_3_8958: f64 = f64::NAN;
        let mut i_3_8960: i64 = 0;
        let mut i_4_8961: i64 = 0;
        let mut i_5_8962: i64 = 0;
        let mut i_6_8963: i64 = 0;
        let mut x_3_8965: i64 = 0;
        let mut x_4_8966: i64 = 0;
        let mut m_3_8968: f64 = f64::NAN;
        g_6380 = self.g_s_5834.r().d[11].get();
        li_6381 = Arr::<f64>::of(vec![255.0, 190.0, 104.0]);
        wt_6382 = (0.2 * self.g_s_5834.r().d[15].get());
        wa_6383 = self.f_mx_832(&self.g_P_5835.r().d[21].get(), &self.g_P_5835.r().d[27].get(), 0.35);
        K_6384 = { let t0: Arr<f64> = self.f_mx_832(&wa_6383, &li_6381, ((0.18 * g_6380) * (1.0 - self.g_wd_5840.get()))); let t1: Arr<f64> = self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&self.g_MAT_5830.p_.get(), &self.g_ik_5845.get(), self.f_clamp_828_1((self.g_dark_5856.get() * 1.3), 0.0, 0.5)), &self.g_P_5835.r().d[6].get(), 0.18), &Arr::<f64>::of(vec![255.0, 214.0, 128.0]), ((0.55 + (0.4 * (1.0 - self.g_wd_5840.get()))) * g_6380)); let t2: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[22].get(), &li_6381, (0.25 * g_6380)); let t3: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_ik_5845.get(), 0.35); let t4: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[21].get(), &self.g_P_5835.r().d[22].get(), 0.3); let t5: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[28].get(), &self.g_P_5835.r().d[6].get(), wt_6382); let t6: Arr<f64> = self.g_P_5835.r().d[27].get(); let t7: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[28].get(), &self.g_P_5835.r().d[27].get(), 0.5); let t8: Arr<f64> = self.f_mx_832(&self.g_P_5835.r().d[27].get(), &self.g_ik_5845.get(), 0.3); R::new(S28 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8)], x: Default::default() }) };
        Sg_6391 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[18].get(), 0.5);
        sb_6392 = self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_P_5835.r().d[27].get(), 0.4);
        if (self.g_sunV_5854.get() > 0.05) {
            {  let t9 = self.f_mx_832(&K_6384.d[7].get(), &self.g_low_5846.get(), (0.3 * self.g_sunV_5854.get())); K_6384.d[7].set(t9); };
        }
        self.f_cells_908(&self.g_HB_5817, &K_6384);
        u_6389 = i64f(m::round((6.0 * self.g_s_5834.r().d[14].get())));;
        if (u_6389 > 0) {
            self.f_bar_838_0(109, 20, u_6389.min(5), 4, &sb_6392, f64::NAN);
            self.f_bar_838_0((124 - u_6389.min(5)), 20, u_6389.min(5), 4, &sb_6392, f64::NAN);
            i_6385 = 1;;
            'l1: while (i_6385 < u_6389) {
                self.f_bar_838_0((109 + i_6385), 20, 1, 4, &K_6384.d[3].get(), f64::NAN);
                self.f_bar_838_0((123 - i_6385), 20, 1, 4, &K_6384.d[3].get(), f64::NAN);
                i_6385 = (i_6385 + 2);;
            }
        }
        if (g_6380 > 0.02) {
            let _ = self.g_GL_5848.r().push(R::new(S21 { _0_: Cell::new(112.0), _1_: Cell::new(22.0), _2_: Cell::new(11.0), _3_: JC::new(self.g_FIRE_5831.clone()), _4_: Cell::new((((0.42 * g_6380) * (1.0 - (0.7 * self.g_wd_5840.get()))) * (1.0 - (0.6 * self.g_s_5834.r().d[14].get())))) }));
            let _ = self.g_GL_5848.r().push(R::new(S21 { _0_: Cell::new(121.0), _1_: Cell::new(22.0), _2_: Cell::new(11.0), _3_: JC::new(self.g_FIRE_5831.clone()), _4_: Cell::new((((0.42 * g_6380) * (1.0 - (0.7 * self.g_wd_5840.get()))) * (1.0 - (0.6 * self.g_s_5834.r().d[14].get())))) }));
            i_3_8960 = 0;;
            'l2: while (i_3_8960 < 12) {
                self.f_q_837((108.0 + ((i_3_8960 as f64) * 1.5)), ((26 + (if ((i_3_8960 % 3) == 1) { 1 } else { 0 })) as f64), &self.g_LAMP_5832, ((0.3 * g_6380) * (1.0 - self.g_wd_5840.get())));
                i_3_8960 = i_3_8960 + 1;
            }
        }
        self.f_cells_908(&self.g_HR_5818, &K_6384);
        i_4_8961 = 0;;
        'l3: while (i_4_8961 < 7) {
            x_6387 = vg(&([111.0, 110.0, 109.0, 107.0, 105.0, 102.0, 102.0]), i_4_8961);;
            self.f_q_837(x_6387, (((12 + i_4_8961) - (if (i_4_8961 > 4) { 1 } else { 0 })) as f64), &self.g_ik_5845.get(), 0.6);
            if (self.g_sunV_5854.get() > 0.05) {
                self.f_q_837((x_6387 + 1.0), ((12 + i_4_8961) as f64), &self.g_low_5846.get(), (0.75 * self.g_sunV_5854.get()));
            } else {
                if (self.g_moonV_5855.get() > 0.05) {
                    self.f_q_837((x_6387 + 1.0), ((12 + i_4_8961) as f64), &self.g_snow_5847.get(), (0.5 * self.g_moonV_5855.get()));
                }
            }
            i_4_8961 = i_4_8961 + 1;
        }
        if ((self.g_s_5834.r().d[16].get() > 0.02) || (self.g_s_5834.r().d[17].get() > 0.02)) {
            i_5_8962 = 0;;
            'l4: while (i_5_8962 < self.g_HR_5818.len()) {
                'c4: {
                    m_6386 = self.g_HR_5818.get(i_5_8962);;
                    if (m_6386._3_.get() > 17.0) {
                        break 'c4;
                    }
                    n_6388 = ((l_g_NZ_5814.getf((((m_6386._3_.get() * 128.0) + m_6386._2_.get()) - 40.0)) * 0.75) + ((m_6386._3_.get() - 11.0) * 0.03));;
                    if (n_6388 < (self.g_s_5834.r().d[16].get() * 1.05)) {
                        self.f_q_837(m_6386._2_.get(), m_6386._3_.get(), &(if (m_6386._3_.get() == 17.0) { Sg_6391.clone() } else { self.g_snow_5847.get() }), f64::NAN);
                    } else {
                        if (n_6388 < (0.4 * self.g_s_5834.r().d[17].get())) {
                            self.f_q_837(m_6386._2_.get(), m_6386._3_.get(), &Sg_6391, f64::NAN);
                        }
                    }
                }
                i_5_8962 = i_5_8962 + 1;
            }
        }
        if (self.g_s_5834.r().d[18].get() > 0.02) {
            i_6_8963 = 0;;
            'l5: while (i_6_8963 < 22) {
                if (self.f_hs_831_0(((i_6_8963 as f64) * 3.3)) < self.g_s_5834.r().d[18].get()) {
                    self.f_bar_838_3((107.0 + (self.f_hs_831_1((i_6_8963 * 5)) * 19.0)), (13 + i64f(m::floor((self.f_hs_831_1((i_6_8963 * 9)) * 5.0)))), (1 + (i_6_8963 % 2)), 1, &self.g_snow_5847.get(), f64::NAN);
                }
                i_6_8963 = i_6_8963 + 1;
            }
        }
        u_2_8957 = m::max(m::max(m::max(self.g_r_5839.r().get(5), self.g_r_5839.r().get(6)), self.g_s_5834.r().d[17].get()), (0.7 * self.g_r_5839.r().get(11)));;
        if (u_2_8957 > 0.05) {
            x_3_8965 = 104;;
            'l6: while (x_3_8965 < 128) {
                m_3_8968 = self.f_mod_833(((self.g_t_5836.get() * (if (self.g_r_5839.r().get(6) > 0.3) { 1.9 } else { 0.8 })) + self.f_hs_831_1(x_3_8965)), 1);;
                self.f_bar_838_6(x_3_8965, (19.0 + (if (m_3_8968 < 0.2) { 0.0 } else { ((m_3_8968 - 0.2) * 8.0) })), 1, (if (self.g_r_5839.r().get(6) > 0.3) { 3 } else { 1 }), &self.g_fs_5862.get(), (0.9 * u_2_8957));
                x_3_8965 = (x_3_8965 + (if (self.g_r_5839.r().get(6) > 0.3) { 3 } else { 5 }));;
            }
        }
        u_3_8958 = ((self.g_s_5834.r().d[21].get() * 0.8) + (m::sin((self.g_t_5836.get() * (1.1 + (1.6 * self.g_s_5834.r().d[21].get())))) * (0.2 + (self.g_s_5834.r().d[21].get() * 0.9))));;
        self.f_set_874(104, 0);
        x_4_8966 = (102 + i64f(m::round((u_3_8958 * 0.7))));;
        self.f_q_837(103.0, 19.0, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
        self.f_bar_838_0(x_4_8966, 20, 3, 1, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
        self.f_bar_838_0(x_4_8966, 21, 3, 3, &self.f_mx_832(&self.f_tn_867(&self.g_MAT_5830.p_.get()), &self.g_LAMP_5832, g_6380), f64::NAN);
        self.f_bar_838_0(x_4_8966, 24, 3, 1, &self.f_tn_867(&self.g_MAT_5830.k_.get()), f64::NAN);
        if (g_6380 > 0.02) {
            let _ = self.g_GL_5848.r().push(R::new(S21 { _0_: Cell::new(((x_4_8966 + 1) as f64)), _1_: Cell::new(22.0), _2_: Cell::new(17.0), _3_: JC::new(self.g_FIRE_5831.clone()), _4_: Cell::new((((0.42 + (0.3 * self.g_wn_5842.get())) * g_6380) * (1.0 - (self.g_wd_5840.get() * 0.6)))) }));
        }
        self.f_smoke_910();
    }

    fn f_needles_907(&self) {
        let mut i_6366: i64 = 0;
        let mut a_6367: f64 = f64::NAN;
        let mut u_6368: f64 = f64::NAN;
        let mut l_6369: i64 = 0;
        let mut x_6370: f64 = f64::NAN;
        let mut y_6371: f64 = f64::NAN;
        let mut c_6372: Arr<f64> = <Arr<f64>>::u();
        let mut n_6373: i64 = 0;
        a_6367 = (m::max(0.0, (self.g_s_5834.r().d[21].get() - 0.55)) * 1.6);
        c_6372 = self.f_mx_832(&self.g_P_5835.r().d[24].get(), &self.g_P_5835.r().d[23].get(), 0.5);
        n_6373 = (if (self.g_s_5834.r().d[21].get() > 0.55) { 20 } else { 5 });
        i_6366 = 0;;
        'l1: while (i_6366 < n_6373) {
            'c1: {
                u_6368 = ((self.g_t_5836.get() * (if (i_6366 < 5) { (0.1 + (0.3 * self.g_s_5834.r().d[21].get())) } else { 0.56 })) + ((i_6366 as f64) * 0.618));;
                l_6369 = i64f(m::floor(u_6368));;
                u_6368 = (u_6368 - (l_6369 as f64));;
                if ((self.f_hs_831_0((((i_6366 * 3) as f64) + ((l_6369 as f64) * 1.7))) > (if (i_6366 < 5) { 0.75 } else { a_6367 })) || (self.g_s_5834.r().d[16].get() > 0.5)) {
                    break 'c1;
                }
                x_6370 = ((40.0 + (self.f_hs_831_1(((i_6366 * 5) + l_6369)) * 50.0)) + (u_6368 * (6.0 + (84.0 * a_6367))));;
                y_6371 = (((12.0 + (self.f_hs_831_1((i_6366 + (l_6369 * 3))) * 16.0)) + (if (a_6367 > 0.1) { ((8.0 * m::sin(((u_6368 * 5.0) + (i_6366 as f64)))) * u_6368) } else { 0.0 })) + (u_6368 * ((if (a_6367 > 0.1) { 2 } else { 36 }) as f64)));;
                if ((y_6371 > ((if (x_6370 > 71.0) { 24 } else { 61 }) as f64)) || (y_6371 < 12.0)) {
                    break 'c1;
                }
                if (m::sin(((self.g_t_5836.get() * (2.0 + (3.0 * a_6367))) + ((i_6366 * 2) as f64))) > 0.0) {
                    self.f_q_837(x_6370, y_6371, &c_6372, f64::NAN);
                    self.f_q_837((x_6370 + 1.0), y_6371, &c_6372, f64::NAN);
                } else {
                    self.f_q_837(x_6370, y_6371, &c_6372, f64::NAN);
                    self.f_q_837((x_6370 + 1.0), (y_6371 + 1.0), &c_6372, f64::NAN);
                }
            }
            i_6366 = i_6366 + 1;
        }
    }

    fn f_shade_916(&self, a_6439: f64) {
        let l_g_SV_5921 = self.g_SV_5921.sl();
        let l_g_WOB_5821 = self.g_WOB_5821.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6440: i64 = 0;
        let mut y_6441: i64 = 0;
        let mut v_6442: f64 = f64::NAN;
        let mut n_6443: i64 = 0;
        let mut k_6444: i64 = 0;
        k_6444 = 0;;
        'l1: while (k_6444 < 2048) {
            { let t0 = k_6444; let t1 = (self.f_sm_830_2(m::sin(((((((k_6444 as f64) / 10.0) - 20.0) - self.g_s_5834.r().d[31].get()) * 6.283185307179586) / 112.0)), (-0.05), 0.25) * a_6439); l_g_SV_5921.set(t0, t1); };
            k_6444 = k_6444 + 1;
        }
        y_6441 = 26;;
        'l2: while (y_6441 < 64) {
            x_6440 = 0;;
            'l3: while (x_6440 < 128) {
                'c3: {
                    if ((y_6441 < 36) && (x_6440 < 72)) {
                        break 'c3;
                    }
                    n_6443 = ((y_6441 * 128) + x_6440);;
                    v_6442 = l_g_SV_5921.get(i64f(m::floor(((((200 + (10 * x_6440)) + (14 * (y_6441 - 30))) as f64) + l_g_WOB_5821.get(n_6443)))));;
                    if (v_6442 < 0.01) {
                        break 'c3;
                    }
                    n_6443 = (n_6443 * 3);;
                    { let t2 = n_6443; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * (1.0 - (v_6442 * 1.05))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (n_6443 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_6442 * 0.95))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (n_6443 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (1.0 - (v_6442 * 0.7))); l_g_fb_5.set(t8, t10);  };
                }
                x_6440 = x_6440 + 1;
            }
            y_6441 = y_6441 + 1;
        }
    }

    fn f_glo_843_2(&self, cx_6001: f64, cy_6002: f64, r_6003: f64, c_6004: &Arr<f64>, a_6005: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6006: Ta<f32> = <Ta<f32>>::u();
        let mut n_6007: f64 = f64::NAN;
        let mut x_6008: f64 = f64::NAN;
        let mut y_6009: f64 = f64::NAN;
        let mut d_6010: f64 = f64::NAN;
        let mut i_6011: f64 = f64::NAN;
        let mut cx_2_8709: i64 = 0;
        let mut cy_2_8710: i64 = 0;
        let mut y_3_8712: f64 = f64::NAN;
        let mut x_3_8714: f64 = f64::NAN;
        let mut d_3_8716: f64 = f64::NAN;
        cx_2_8709 = i64f(m::round(cx_6001));;
        cy_2_8710 = i64f(m::round(cy_6002));;
        g_6006 = self.g_GM_5793.get(r_6003);
        n_6007 = ((2.0 * r_6003) + 1.0);
        if (a_6005 <= 0.01) {
            return;
        }
        if !g_6006.clone().some() {
            g_6006 = { let t0 = r_6003; let t1 = Ta::<f32>::new((n_6007 * n_6007)); self.g_GM_5793.set(t0, t1.clone()); t1 };;
            y_6009 = (-r_6003);;
            'l1: while (y_6009 <= r_6003) {
                x_6008 = (-r_6003);;
                'l2: while (x_6008 <= r_6003) {
                    d_6010 = m::max(0.0, (1.0 - (m::sqrt(((x_6008 * x_6008) + (y_6009 * y_6009))) / r_6003)));;
                    g_6006.setf(((((y_6009 + r_6003) * n_6007) + x_6008) + r_6003), ((d_6010 * d_6010) * (1.6 - (0.6 * d_6010))));;
                    x_6008 = x_6008 + 1.0;
                }
                y_6009 = y_6009 + 1.0;
            }
        }
        y_3_8712 = m::max(0.0, ((cy_2_8710 as f64) - r_6003));;
        'l3: while (y_3_8712 <= m::min(((64 - 1) as f64), ((cy_2_8710 as f64) + r_6003))) {
            x_3_8714 = m::max(0.0, ((cx_2_8709 as f64) - r_6003));;
            'l4: while (x_3_8714 <= m::min(((128 - 1) as f64), ((cx_2_8709 as f64) + r_6003))) {
                'c4: {
                    d_3_8716 = (g_6006.getf(((((((y_3_8712 - (cy_2_8710 as f64)) + r_6003) * n_6007) + x_3_8714) - (cx_2_8709 as f64)) + r_6003)) * a_6005);;
                    if !tr(d_3_8716) {
                        break 'c4;
                    }
                    i_6011 = (((y_3_8712 * 128.0) + x_3_8714) * 3.0);;
                    { let t2 = i_6011; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_6004.get(0) * d_3_8716) * (1.0 - ((l_g_fb_5.getif(i_6011) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_6011 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_6004.get(1) * d_3_8716) * (1.0 - ((l_g_fb_5.getif((i_6011 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_6011 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_6004.get(2) * d_3_8716) * (1.0 - ((l_g_fb_5.getif((i_6011 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8714 = x_3_8714 + 1.0;
            }
            y_3_8712 = y_3_8712 + 1.0;
        }
    }

    fn f_live_912(&self, id_6406: Sym, qn_6407: f64) -> bool {
        return ((qn_6407 > 0.01) || (self.g_s_5834.r().LV_.r().get((id_6406.0 as f64)) >= (self.g_s_5834.r().d[38].get() - 1.0)));
    }

    fn f_drops_911_0(&self, id_6400: Sym, i_6401: i64, lap_6402: i64, qn_6403: f64) -> f64 {
        let mut a_6404: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6405: Arr<f64> = <Arr<f64>>::u();
        a_6404 = { let t0 = self.g_s_5834.r().DF_.r().get((id_6400.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_s_5834.r().DF_.get()); let t2 = id_6400; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6405 = a_6404.get(i_6401);
        if !e_6405.clone().some() {
            e_6405 = { let t4 = i_6401; let t5 = Arr::<f64>::of(vec![(lap_6402 as f64), ({ let t6 = (self.g_s_5834.r().d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6401 as f64) * 5.3) + 2.0)) < qn_6403) } else { t6 } } as i64 as f64)]); a_6404.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6405.get(0) != (lap_6402 as f64)) {
                e_6405.set(0, (lap_6402 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6401 as f64) * 5.3) + 2.0) + ((lap_6402 as f64) * 0.7))) < qn_6403) as i64 as f64); e_6405.set(1, t7); };
            }
        }
        if tr(e_6405.get(1)) {
            self.g_s_5834.r().LV_.r().set((id_6400.0 as f64), self.g_s_5834.r().d[38].get());;
        }
        return e_6405.get(1);
    }

    fn f_fall_913(&self) {
        let mut pale_6408: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6409: Arr<f64> = <Arr<f64>>::u();
        let mut i_6410: i64 = 0;
        let mut j_6411: i64 = 0;
        let mut u_6412: f64 = f64::NAN;
        let mut l_6413: i64 = 0;
        let mut x_6414: i64 = 0;
        let mut y_6415: i64 = 0;
        let mut v_6416: i64 = 0;
        let mut a_6417: f64 = f64::NAN;
        let mut i_3_8974: i64 = 0;
        let mut i_4_8975: i64 = 0;
        let mut i_5_8976: i64 = 0;
        let mut i_6_8977: i64 = 0;
        let mut i_7_8978: i64 = 0;
        let mut v_3_8980: i64 = 0;
        let mut v_4_8981: i64 = 0;
        let mut v_5_8982: f64 = f64::NAN;
        let mut v_6_8983: i64 = 0;
        let mut v_7_8984: i64 = 0;
        let mut u_3_8986: f64 = f64::NAN;
        let mut u_4_8987: f64 = f64::NAN;
        let mut u_5_8988: f64 = f64::NAN;
        let mut u_6_8989: f64 = f64::NAN;
        let mut u_7_8990: f64 = f64::NAN;
        let mut u_8_8991: f64 = f64::NAN;
        let mut l_3_8993: i64 = 0;
        let mut l_4_8994: i64 = 0;
        let mut l_5_8995: i64 = 0;
        let mut l_6_8996: i64 = 0;
        let mut l_7_8997: i64 = 0;
        let mut y_3_8999: i64 = 0;
        let mut y_4_9000: i64 = 0;
        let mut y_5_9001: f64 = f64::NAN;
        let mut y_6_9002: i64 = 0;
        let mut y_7_9003: f64 = f64::NAN;
        let mut x_3_9005: i64 = 0;
        let mut x_4_9006: i64 = 0;
        let mut x_5_9007: f64 = f64::NAN;
        let mut x_6_9008: i64 = 0;
        let mut x_7_9009: f64 = f64::NAN;
        let mut j_3_9011: i64 = 0;
        let mut j_4_9012: i64 = 0;
        let mut j_5_9013: f64 = f64::NAN;
        let mut j_6_9014: i64 = 0;
        pale_6408 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_WHITE_5833, (0.4 * self.g_wd_5840.get()));
        dk_6409 = self.f_mx_832(&self.g_ik_5845.get(), &self.g_P_5835.r().d[5].get(), 0.4);
        if self.f_live_912(Sym(133), self.g_r_5839.r().get(5)) {
            i_6410 = 0;;
            'l1: while (i_6410 < 80) {
                'c1: {
                    v_6416 = (if ((i_6410 % 2) != 0) { 70 } else { 58 });;
                    u_6412 = (((self.g_t_5836.get() * (v_6416 as f64)) / 86.0) + (((i_6410 as f64) * 0.618034) % 1.0));;
                    l_6413 = i64f(m::floor(u_6412));;
                    if !tr(self.f_drops_911_0(Sym(133), i_6410, l_6413, self.g_r_5839.r().get(5))) {
                        break 'c1;
                    }
                    y_6415 = (i64f(m::floor(((u_6412 - (l_6413 as f64)) * 86.0))) - 14);;
                    x_6414 = i64f(m::floor((((self.f_hs_831_0((((i_6410 as f64) * 1.9) + ((l_6413 as f64) * 3.7))) * 150.0) - 22.0) + (((y_6415 + 14) as f64) * 0.26))));;
                    if (y_6415 > (62 - ((i_6410 * 7) % 16))) {
                        break 'c1;
                    }
                    j_6411 = 0;;
                    'l2: while (j_6411 < 9) {
                        self.f_q_837(((x_6414 + i64f(m::floor(((j_6411 as f64) * 0.26)))) as f64), ((y_6415 + j_6411) as f64), &(if ((i_6410 % 2) != 0) { pale_6408.clone() } else { dk_6409.clone() }), (if ((i_6410 % 2) != 0) { 0.6 } else { 0.45 }));
                        j_6411 = j_6411 + 1;
                    }
                }
                i_6410 = i_6410 + 1;
            }
        }
        if self.f_live_912(Sym(155), self.g_r_5839.r().get(6)) {
            i_3_8974 = 0;;
            'l3: while (i_3_8974 < 118) {
                'c3: {
                    v_3_8980 = (if ((i_3_8974 % 3) != 0) { 104 } else { 84 });;
                    u_3_8986 = (((self.g_t_5836.get() * (v_3_8980 as f64)) / 90.0) + (((i_3_8974 as f64) * 0.618034) % 1.0));;
                    l_3_8993 = i64f(m::floor(u_3_8986));;
                    if !tr(self.f_drops_911_0(Sym(155), i_3_8974, l_3_8993, self.g_r_5839.r().get(6))) {
                        break 'c3;
                    }
                    y_3_8999 = (i64f(m::floor(((u_3_8986 - (l_3_8993 as f64)) * 90.0))) - 14);;
                    x_3_9005 = i64f(m::floor((self.f_hs_831_0((((i_3_8974 as f64) * 1.9) + ((l_3_8993 as f64) * 3.7))) * 128.0)));;
                    j_3_9011 = 0;;
                    'l4: while (j_3_9011 < (if ((i_3_8974 % 3) != 0) { 12 } else { 8 })) {
                        if ((y_3_8999 + j_3_9011) < (63 - ((i_3_8974 * 5) % 17))) {
                            self.f_q_837((x_3_9005 as f64), ((y_3_8999 + j_3_9011) as f64), &(if ((i_3_8974 % 3) != 0) { pale_6408.clone() } else { dk_6409.clone() }), (if ((i_3_8974 % 3) != 0) { 0.5 } else { 0.3 }));
                        }
                        j_3_9011 = j_3_9011 + 1;
                    }
                }
                i_3_8974 = i_3_8974 + 1;
            }
        }
        if self.f_live_912(Sym(156), self.g_r_5839.r().get(11)) {
            i_4_8975 = 0;;
            'l5: while (i_4_8975 < 100) {
                'c5: {
                    v_4_8981 = (if ((i_4_8975 % 3) != 0) { 92 } else { 76 });;
                    u_4_8987 = (((self.g_t_5836.get() * (v_4_8981 as f64)) / 88.0) + (((i_4_8975 as f64) * 0.618034) % 1.0));;
                    l_4_8994 = i64f(m::floor(u_4_8987));;
                    if !tr(self.f_drops_911_0(Sym(156), i_4_8975, l_4_8994, self.g_r_5839.r().get(11))) {
                        break 'c5;
                    }
                    y_4_9000 = (i64f(m::floor(((u_4_8987 - (l_4_8994 as f64)) * 88.0))) - 14);;
                    x_4_9006 = i64f(m::floor((((self.f_hs_831_0((((i_4_8975 as f64) * 1.9) + ((l_4_8994 as f64) * 3.7))) * 210.0) - 82.0) + ((y_4_9000 + 14) as f64))));;
                    if (y_4_9000 > (62 - ((i_4_8975 * 7) % 16))) {
                        break 'c5;
                    }
                    j_4_9012 = 0;;
                    'l6: while (j_4_9012 < 8) {
                        self.f_q_837(((x_4_9006 + j_4_9012) as f64), ((y_4_9000 + j_4_9012) as f64), &(if ((i_4_8975 % 3) != 0) { pale_6408.clone() } else { dk_6409.clone() }), (if ((i_4_8975 % 3) != 0) { 0.55 } else { 0.4 }));
                        j_4_9012 = j_4_9012 + 1;
                    }
                }
                i_4_8975 = i_4_8975 + 1;
            }
        }
        if self.f_live_912(Sym(157), self.g_r_5839.r().get(7)) {
            i_5_8976 = 0;;
            'l7: while (i_5_8976 < 54) {
                'c7: {
                    u_5_8988 = ((self.g_t_5836.get() * (0.95 + (((i_5_8976 % 5) as f64) * 0.06))) + (((i_5_8976 as f64) * 0.618034) % 1.0));;
                    l_5_8995 = i64f(m::floor(u_5_8988));;
                    if !tr(self.f_drops_911_0(Sym(157), i_5_8976, l_5_8995, self.g_r_5839.r().get(7))) {
                        break 'c7;
                    }
                    u_5_8988 = (u_5_8988 - (l_5_8995 as f64));;
                    x_5_9007 = ((self.f_hs_831_0((((i_5_8976 as f64) * 1.9) + ((l_5_8995 as f64) * 3.7))) * 134.0) - 6.0);;
                    y_5_9001 = (if ((x_5_9007 + 5.0) > 106.0) { (13.0 + (self.f_hs_831_0((((i_5_8976 as f64) * 2.3) + (l_5_8995 as f64))) * 5.0)) } else { (if ((x_5_9007 + 5.0) > 71.0) { ((26 - 1) as f64) } else { (40.0 + (self.f_hs_831_0((((i_5_8976 as f64) * 2.3) + (l_5_8995 as f64))) * 20.0)) }) });;
                    v_5_8982 = 0.62;;
                    if (u_5_8988 < v_5_8982) {
                        a_6417 = (-4.0 + (((y_5_9001 + 3.0) * u_5_8988) / v_5_8982));;
                        j_5_9013 = (x_5_9007 + ((5.0 * u_5_8988) / v_5_8982));;
                    } else {
                        if ((x_5_9007 + 5.0) < 71.0) {
                            self.f_bar_838_4((x_5_9007 + 4.0), y_5_9001, 3, 1, &self.g_P_5835.r().d[3].get(), (1.0 - ((u_5_8988 - v_5_8982) / 0.38)));
                            break 'c7;
                        } else {
                            u_6_8989 = ((u_5_8988 - v_5_8982) / (1.0 - v_5_8982));;
                            a_6417 = ((y_5_9001 - 1.0) - (((((7 * 4) as f64) * u_6_8989) * (1.0 - u_6_8989)) * (0.6 + (0.6 * self.f_hs_831_1(i_5_8976)))));;
                            j_5_9013 = ((x_5_9007 + 5.0) + (((self.f_hs_831_1(((i_5_8976 * 3) + l_5_8995)) - 0.4) * 9.0) * u_6_8989));;
                        }
                    }
                    self.f_bar_838_4(j_5_9013, a_6417, 2, 2, &pale_6408, f64::NAN);
                }
                i_5_8976 = i_5_8976 + 1;
            }
        }
        if self.f_live_912(Sym(158), self.g_r_5839.r().get(8)) {
            i_6_8977 = 0;;
            'l8: while (i_6_8977 < 74) {
                'c8: {
                    v_6_8983 = (if ((i_6_8977 % 2) != 0) { 40 } else { 54 });;
                    u_7_8990 = (((self.g_t_5836.get() * (v_6_8983 as f64)) / 84.0) + (((i_6_8977 as f64) * 0.618034) % 1.0));;
                    l_6_8996 = i64f(m::floor(u_7_8990));;
                    if !tr(self.f_drops_911_0(Sym(158), i_6_8977, l_6_8996, self.g_r_5839.r().get(8))) {
                        break 'c8;
                    }
                    y_6_9002 = (i64f(m::floor(((u_7_8990 - (l_6_8996 as f64)) * 84.0))) - 10);;
                    x_6_9008 = i64f(m::floor((((self.f_hs_831_0((((i_6_8977 as f64) * 1.9) + ((l_6_8996 as f64) * 3.7))) * 160.0) - 32.0) + (((y_6_9002 + 10) as f64) * 0.4))));;
                    if (y_6_9002 > (61 - ((i_6_8977 * 7) % 16))) {
                        break 'c8;
                    }
                    if ((i_6_8977 % 2) != 0) {
                        self.f_q_837((x_6_9008 as f64), (y_6_9002 as f64), &pale_6408, 0.9);
                        self.f_q_837(((x_6_9008 + 1) as f64), (y_6_9002 as f64), &pale_6408, 0.9);
                        self.f_q_837(((x_6_9008 + 1) as f64), ((y_6_9002 + 1) as f64), &pale_6408, 0.7);
                    } else {
                        j_6_9014 = 0;;
                        'l9: while (j_6_9014 < 4) {
                            self.f_q_837(((x_6_9008 + i64f(m::floor(((j_6_9014 as f64) * 0.5)))) as f64), ((y_6_9002 + j_6_9014) as f64), &pale_6408, 0.55);
                            j_6_9014 = j_6_9014 + 1;
                        }
                    }
                }
                i_6_8977 = i_6_8977 + 1;
            }
        }
        if self.f_live_912(Sym(135), self.g_r_5839.r().get(9)) {
            i_7_8978 = 0;;
            'l10: while (i_7_8978 < 80) {
                'c10: {
                    v_7_8984 = (7 + (i_7_8978 % 6));;
                    u_8_8991 = (((self.g_t_5836.get() * (v_7_8984 as f64)) / 74.0) + (((i_7_8978 as f64) * 0.7549) % 1.0));;
                    l_7_8997 = i64f(m::floor(u_8_8991));;
                    if !tr(self.f_drops_911_0(Sym(135), i_7_8978, l_7_8997, self.g_r_5839.r().get(9))) {
                        break 'c10;
                    }
                    y_7_9003 = (((u_8_8991 - (l_7_8997 as f64)) * 74.0) - 4.0);;
                    x_7_9009 = ((((self.f_hs_831_0((((i_7_8978 as f64) * 1.9) + ((l_7_8997 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((self.g_t_5836.get() * 0.7) + (i_7_8978 as f64))) * 2.4)) + (y_7_9003 * 0.06));;
                    if (y_7_9003 > ((62 - ((i_7_8978 * 7) % 16)) as f64)) {
                        break 'c10;
                    }
                    if ((i_7_8978 % 5) < 2) {
                        self.f_bar_838_4(x_7_9009, y_7_9003, 2, 2, &pale_6408, f64::NAN);
                    } else {
                        self.f_q_837(x_7_9009, y_7_9003, &pale_6408, 0.95);
                    }
                }
                i_7_8978 = i_7_8978 + 1;
            }
        }
    }

    fn f_anon_923(&self, c_6469: &R<S9>, o_6470: &R<S0>) {
        let mut k_6471: R<S12> = <R<S12>>::u();
        let mut i_6472: i64 = 0;
        let mut a_6473: f64 = f64::NAN;
        let mut h_6474: Ta<f64> = <Ta<f64>>::u();
        let mut lampOn_6475: i64 = 0;
        let mut i_2_9038: i64 = 0;
        let mut i_3_9039: i64 = 0;
        k_6471 = self.f_wk_88(&c_6469, &o_6470);
        self.g_pg_5844.set(self.g_PGS_5927.dg(o_6470.page_.get()));;
        self.g_s_5834.set(c_6469.st_.r().pnc_.get());;
        self.g_dt_5837.set(k_6471.dt_.get());;
        if (self.g_pg_5844.get().is_nan()) {
            self.g_pg_5844.set(((if (o_6470.wx_.get() == Sym(134)) { 11 } else { (if (o_6470.wx_.get() == Sym(133)) { 5 } else { (if (o_6470.wx_.get() == Sym(135)) { 9 } else { (if (o_6470.wind_.get() >= ((if (self.g_s_5834.get().some() && (self.g_s_5834.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6470.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5843.set(((if (o_6470.tod_.get() == Sym(132)) { 2 } else { (if (o_6470.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        lampOn_6475 = (if (tr(self.g_T3_5843.get()) || ((((self.g_pg_5844.get() > 3.0) && (self.g_pg_5844.get() != 7.0)) && (self.g_pg_5844.get() != 9.0)) && (self.g_pg_5844.get() != 10.0))) { 1 } else { 0 });;
        if !self.g_s_5834.get().some() {
            self.f_setup_918(&c_6469, lampOn_6475);
        }
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[4].get(); let t2 = (t1 + self.g_dt_5837.get()); t0.d[4].set(t2);  };
        { let t3 = self.g_s_5834.get(); let t4 = t3.d[38].get(); let n_ = t4 + 1.0; t3.d[38].set(n_);  };
        self.g_t_5836.set(self.g_s_5834.r().d[4].get());;
        if !same(self.g_s_5834.r().d[0].get(), self.g_pg_5844.get()) {
            self.g_s_5834.r().d[6].set(((if ((self.g_pg_5844.get() < 2.0) && (((self.g_s_5834.r().d[0].get() >= 5.0) && (self.g_s_5834.r().d[0].get() <= 8.0)) || tr(self.g_s_5834.r().d[6].get()))) { 1 } else { 0 }) as f64));;
            self.g_s_5834.r().d[2].set(1e-9);;
            if ((self.g_s_5834.r().d[0].get() > 1.0) || (self.g_pg_5844.get() > 1.0)) {
                self.g_s_5834.r().d[5].set(1e-9);;
            }
        }
        if (!same(self.g_s_5834.r().d[0].get(), self.g_pg_5844.get()) || !same(self.g_s_5834.r().d[1].get(), self.g_T3_5843.get())) {
            self.g_s_5834.r().d[3].set(1e-9);;
        }
        { let t5 = self.g_s_5834.get(); let t6 = t5.d[2].get(); let t7 = (t6 + self.g_dt_5837.get()); t5.d[2].set(t7);  };
        { let t8 = self.g_s_5834.get(); let t9 = t8.d[3].get(); let t10 = (t9 + self.g_dt_5837.get()); t8.d[3].set(t10);  };
        { let t11 = self.g_s_5834.get(); let t12 = t11.d[5].get(); let t13 = (t12 + self.g_dt_5837.get()); t11.d[5].set(t13);  };
        self.g_s_5834.r().d[0].set(self.g_pg_5844.get());;
        self.g_s_5834.r().d[1].set(self.g_T3_5843.get());;
        i_6472 = 0;;
        'l1: while (i_6472 < 12) {
            { let t14 = (self.g_s_5834.r().v_.get()); let t15 = i_6472; let t16 = t14.get(t15); let t17 = (t16 + ((((if ((i_6472 as f64) == self.g_pg_5844.get()) { 1 } else { 0 }) as f64) - self.g_s_5834.r().v_.r().get(i_6472)) * (1.0 - m::exp(((-self.g_dt_5837.get()) * 0.27))))); t14.set(t15, t17);  };
            { let t18 = (self.g_s_5834.r().g_.get()); let t19 = i_6472; let t20 = t18.get(t19); let t21 = (t20 + ((self.g_s_5834.r().v_.r().get(i_6472) - self.g_s_5834.r().g_.r().get(i_6472)) * (1.0 - m::exp(((-self.g_dt_5837.get()) * 0.4))))); t18.set(t19, t21);  };
            { let t22 = (self.g_s_5834.r().mv_.get()); let t23 = i_6472; let t24 = self.f_clamp_828_0((self.g_s_5834.r().mv_.r().get(i_6472) + ((if ((i_6472 as f64) == self.g_pg_5844.get()) { self.g_dt_5837.get() } else { (-self.g_dt_5837.get()) }) / 9.0)), 0, 1); t22.set(t23, t24); };
            { let t25 = (self.g_s_5834.r().r_.get()); let t26 = i_6472; let t27 = self.f_clamp_828_0((self.g_s_5834.r().r_.r().get(i_6472) + (if ((i_6472 as f64) == self.g_pg_5844.get()) { (if (self.g_s_5834.r().d[2].get() > 3.0) { (self.g_dt_5837.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5837.get()) / 8.0) })), 0, 1); t25.set(t26, t27); };
            i_6472 = i_6472 + 1;
        }
        self.g_w_5838.set(self.f_share_870(&self.g_s_5834.r().v_.get()));;
        self.g_r_5839.set(self.g_s_5834.r().r_.get());;
        i_2_9038 = 0;;
        'l2: while (i_2_9038 < 3) {
            { let t28 = (self.g_s_5834.r().hv_.get()); let t29 = i_2_9038; let t30 = self.f_clamp_828_0((self.g_s_5834.r().hv_.r().get(i_2_9038) + ((if ((i_2_9038 as f64) == self.g_T3_5843.get()) { self.g_dt_5837.get() } else { (-self.g_dt_5837.get()) }) / 10.0)), 0, 1); t28.set(t29, t30); };
            i_2_9038 = i_2_9038 + 1;
        }
        h_6474 = self.f_share_870(&self.g_s_5834.r().hv_.get());;
        self.g_wd_5840.set(h_6474.get(0));;
        self.g_wu_5841.set(h_6474.get(1));;
        self.g_wn_5842.set(h_6474.get(2));;
        self.f_mixing_919(&h_6474);
        self.g_ik_5845.set(self.g_P_5835.r().d[0].get());;
        self.g_low_5846.set(self.g_P_5835.r().d[1].get());;
        self.g_snow_5847.set(self.g_P_5835.r().d[2].get());;
        self.g_fo_5861.set(self.g_P_5835.r().d[3].get());;
        self.g_fs_5862.set(self.g_P_5835.r().d[4].get());;
        self.g_GL_5848.set(Arr::<R<S21>>::of(vec![]));;
        self.g_sunV_5854.set((self.g_wu_5841.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.8, 1.0, 0.12, 0.5, 0.03, 0.0, 1.0, 0.0, 0.55, 0.5, 0.2]))));;
        self.g_moonV_5855.set((self.g_wn_5842.get() * self.f_by_868(&Arr::<f64>::of(vec![1.0, 0.9, 0.95, 0.0, 0.35, 0.0, 0.0, 1.0, 0.0, 0.4, 0.15, 0.0]))));;
        self.g_dark_5856.set((((self.g_wu_5841.get() * self.f_by_868(&Arr::<f64>::of(vec![0.3, 0.28, 0.3, 0.28, 0.2, 0.26, 0.26, 0.26, 0.24, 0.16, 0.26, 0.34]))) + (self.g_wn_5842.get() * self.f_by_868(&Arr::<f64>::of(vec![0.3, 0.3, 0.3, 0.32, 0.28, 0.3, 0.3, 0.24, 0.3, 0.22, 0.17, 0.34])))) + (self.g_wd_5840.get() * self.f_by_868(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.04, 0.12, 0.05, 0.06, 0.0, 0.06, 0.0, 0.0, 0.1])))));;
        self.g_s_5834.r().d[35].set((self.g_wn_5842.get() * self.g_w_5838.r().get(3)));;
        self.f_ease_920(lampOn_6475);
        self.f_clock_894();
        self.g_bg_5849.set(self.f_rows_844(&Arr::<R<S25>>::of(vec![R::new(S25 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5835.r().d[5].get()) }), R::new(S25 { _0_: Cell::new(12.0), _1_: JC::new(self.g_P_5835.r().d[6].get()) }), R::new(S25 { _0_: Cell::new(24.0), _1_: JC::new(self.g_P_5835.r().d[7].get()) }), R::new(S25 { _0_: Cell::new(36.0), _1_: JC::new(self.g_P_5835.r().d[8].get()) })])));;
        self.g_sea_5850.set(self.f_rows_844(&Arr::<R<S25>>::of(vec![R::new(S25 { _0_: Cell::new(36.0), _1_: JC::new(self.g_P_5835.r().d[9].get()) }), R::new(S25 { _0_: Cell::new(47.0), _1_: JC::new(self.g_P_5835.r().d[10].get()) }), R::new(S25 { _0_: Cell::new(62.0), _1_: JC::new(self.g_P_5835.r().d[11].get()) })])));;
        self.f_tones_889();
        self.f_skyFill_876();
        self.f_heavens_882();
        self.f_banks_914(0);
        self.f_islands_885();
        self.f_water_891();
        self.f_ship_887();
        self.f_stacks_886();
        self.f_cliff_902();
        self.f_pours_900();
        self.f_stream_899();
        self.f_wash_896();
        self.f_spout_898();
        self.f_fogsea_915();
        self.f_banks_914(1);
        self.f_shed_906();
        self.f_tree_905();
        self.f_house_909();
        self.f_needles_907();
        a_6473 = (self.g_w_5838.r().get(1) * (((0.4 * self.g_wd_5840.get()) + (0.36 * self.g_wn_5842.get())) + (0.3 * self.g_wu_5841.get())));;
        if (a_6473 > 0.02) {
            self.f_shade_916(a_6473);
        }
        i_3_9039 = 0;;
        'l3: while (i_3_9039 < self.g_GL_5848.r().len()) {
            self.f_glo_843_2(self.g_GL_5848.r().at(i_3_9039)._0_.get(), self.g_GL_5848.r().at(i_3_9039)._1_.get(), self.g_GL_5848.r().at(i_3_9039)._2_.get(), &self.g_GL_5848.r().at(i_3_9039)._3_.get(), self.g_GL_5848.r().at(i_3_9039)._4_.get());
            i_3_9039 = i_3_9039 + 1;
        }
        self.f_fall_913();
    }

    fn f___frame_926(&self, op_6477: f64, t_6478: f64, dt_6479: f64, tod_6480: Sym, wx_6481: Sym, wind_6482: f64, page_6483: Sym, haze_6484: f64, lights_6485: bool, k_6486: f64, tt_6487: f64, p_6488: f64) {
        let mut o_6489: R<S0> = <R<S0>>::u();
        let mut a_6490: R<S1> = <R<S1>>::u();
        let mut q_6491: R<S2> = <R<S2>>::u();
        let mut q_2_9040: R<S2> = <R<S2>>::u();
        let mut q_4_9042: R<S2> = <R<S2>>::u();
        let mut a_2_9043: R<S1> = <R<S1>>::u();
        let mut a_3_9044: R<S1> = <R<S1>>::u();
        let mut a_4_9045: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_925();
        }
        if (op_6477 == 9.0) {
            self.f_anon_611();
            self.g___c_313.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pnc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6489 = R::new(S0 { tod_: Cell::new(tod_6480), wx_: Cell::new(wx_6481), wind_: Cell::new(wind_6482), haze_: Cell::new(haze_6484), lights_: Cell::new(lights_6485), future_: Cell::new(wx_6481), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6483) });
        self.g___c_313.t_.set(t_6478);;
        self.g___c_313.dt_.set(dt_6479);;
        if (op_6477 == 1.0) {
            q_6491 = self.f_evCtx_154(&o_6489, &self.g___c_313);;
            a_6490 = R::new(S1 { d_: JC::new(self.g___evd_317.getf(k_6486)), t0_: Cell::new(t_6478), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6487), skip_: Cell::new(false) });;
            self.g___c_313.st_.r().ev_.r().act_.set(a_6490.clone());;
            if (a_6490.d_.r().start_.get()).some() {
                self.call4((a_6490.d_.r().start_.get()), &a_6490.clone(), &q_6491.clone(), &self.g___c_313.clone());
            }
            self.g___skip_315.set(a_6490.skip_.get());;
            self.g___dur_316.set(a_6490.dur_.get());;
            if a_6490.skip_.get() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6477 == 2.0) {
            a_2_9043 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_2_9043.clone().some() {
                a_2_9043.tt_.set(tt_6487);;
                a_2_9043.p_.set(p_6488);;
                if (a_2_9043.d_.r().draw_.get()).some() {
                    q_2_9040 = self.f_evCtx_154(&o_6489, &self.g___c_313);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call5((a_2_9043.d_.r().draw_.get()), &a_2_9043.clone(), &q_2_9040.clone(), &self.g___c_313.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6477 == 3.0) {
            a_3_9044 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_3_9044.clone().some() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9044.d_.r().end_.get()).some() {
                    q_4_9042 = self.f_evCtx_154(&o_6489, &self.g___c_313);;
                    self.call6((a_3_9044.d_.r().end_.get()), &a_3_9044.clone(), &q_4_9042.clone(), &self.g___c_313.clone());
                }
            }
            return;
        }
        a_4_9045 = self.g___c_313.st_.r().ev_.r().act_.get();;
        if a_4_9045.clone().some() {
            a_4_9045.tt_.set(tt_6487);;
            a_4_9045.p_.set(p_6488);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_923(&self.g___c_313, &o_6489);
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
        let mut n_2_8244: f64 = f64::NAN;
        n_2_8244 = (m::sin(((n_5076 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8244 - (i64f(m::floor(n_2_8244)) as f64));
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

    fn f_anon_851(&self) {
        let l_g_NZ_5814 = self.g_NZ_5814.sl();
        let l_g_GR_5815 = self.g_GR_5815.sl();
        let l_g_WOB_5821 = self.g_WOB_5821.sl();
        self.g_y_6025.set(0);;
        'l1: while (self.g_y_6025.get() < 64) {
            self.g_x_6024.set(0);;
            'l2: while (self.g_x_6024.get() < 128) {
                self.g_n_6035.set(((self.g_y_6025.get() * 128) + self.g_x_6024.get()));;
                { let t0 = self.g_n_6035.get(); let t1 = self.f_clamp_828_1((0.5 + ((self.f_noise_836(((self.g_x_6024.get() as f64) / 7.0), ((self.g_y_6025.get() as f64) / 1.7)) - 0.5) * 1.15)), 0.02, 0.98); l_g_NZ_5814.set(t0, t1); };
                { let t2 = self.g_n_6035.get(); let t3 = (0.014 * m::sin((((self.g_y_6025.get() as f64) + (4.0 * self.f_noise_836(((self.g_x_6024.get() as f64) / 40.0), ((self.g_y_6025.get() as f64) / 13.0)))) * 2.1))); l_g_GR_5815.set(t2, t3); };
                { let t4 = self.g_n_6035.get(); let t5 = (260.0 * (self.f_noise_836((((self.g_x_6024.get() as f64) / 15.0) + 4.0), ((self.g_y_6025.get() as f64) / 7.0)) - 0.5)); l_g_WOB_5821.set(t4, t5); };
                self.g_x_6024.set(self.g_x_6024.get() + 1);
            }
            self.g_y_6025.set(self.g_y_6025.get() + 1);
        }
    }

    fn call2(&self, f_: u16) {
        match f_ {
            851 => { self.f_anon_851(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_852(&self) {
        let l_g_PH_5819 = self.g_PH_5819.sl();
        let l_g_AM_5820 = self.g_AM_5820.sl();
        self.g_y_6025.set(36);;
        'l1: while (self.g_y_6025.get() < 64) {
            self.g_x_6024.set(0);;
            'l2: while (self.g_x_6024.get() < 128) {
                self.g_n_6035.set(((self.g_y_6025.get() * 128) + self.g_x_6024.get()));;
                self.g_v_6028.set(m::log(((((self.g_y_6025.get() - 36) + 3) as f64) / 3.0)));;
                { let t0 = self.g_n_6035.get(); let t1 = i64f(m::floor(self.f_mod_833((((self.g_v_6028.get() * 118.0) + ((self.g_x_6024.get() as f64) * 0.3)) + ((self.f_noise_836(((self.g_x_6024.get() as f64) / 17.0), (self.g_v_6028.get() * 2.6)) - 0.5) * 46.0)), 64))); l_g_PH_5819.seti(t0, t1); };
                { let t2 = self.g_n_6035.get(); let t3 = ((0.3 + (0.95 * self.f_noise_836((((self.g_x_6024.get() as f64) / 10.0) + 9.0), ((self.g_v_6028.get() * 7.0) + 5.0)))) * self.f_sm_830_1(self.g_y_6025.get(), 36, (36 + 8))); l_g_AM_5820.set(t2, t3); };
                self.g_x_6024.set(self.g_x_6024.get() + 1);
            }
            self.g_y_6025.set(self.g_y_6025.get() + 1);
        }
    }

    fn call3(&self, f_: u16) {
        match f_ {
            852 => { self.f_anon_852(); },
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
        let mut x_2_6523: i64 = 0;
        let mut y_2_6524: i64 = 0;
        let mut c_2_6525: [f64; 3] = <[f64; 3]>::u();
        x_2_6523 = x_373;;
        y_2_6524 = y_374;;
        if (((((x_2_6523 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6523 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6524 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6524 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6525 = self.f_C_1(c_375);;
        i_377 = (((y_2_6524 * 128) + x_2_6523) * 3);
        if (a_376.is_nan() || (a_376 >= 1.0)) {
            l_g_fb_5.set(i_377, c_2_6525[0]);;
            l_g_fb_5.set((i_377 + 1), c_2_6525[1]);;
            l_g_fb_5.set((i_377 + 2), c_2_6525[2]);;
        } else {
            if (a_376 > 0.0) {
                l_g_fb_5.seti(i_377, (i32f((((l_g_fb_5.geti(i_377) as f64) + ((c_2_6525[0] - (l_g_fb_5.geti(i_377) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 1), (i32f((((l_g_fb_5.geti((i_377 + 1)) as f64) + ((c_2_6525[1] - (l_g_fb_5.geti((i_377 + 1)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 2), (i32f((((l_g_fb_5.geti((i_377 + 2)) as f64) + ((c_2_6525[2] - (l_g_fb_5.geti((i_377 + 2)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1322: i64, y_1323: i64, col_1324: [f64; 3], a_1325: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1325 = a_1325;
        let mut x_2_6920: i64 = 0;
        let mut y_2_6921: i64 = 0;
        x_2_6920 = x_1322;;
        y_2_6921 = y_1323;;
        if ((((x_2_6920 < 0) || (y_2_6921 < 0)) || (x_2_6920 >= 128)) || (y_2_6921 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_6921 * 128) + x_2_6920)) != 0) {
            a_1325 = ((if a_1325.is_nan() { 1.0 } else { a_1325 }) * 0.5);;
        }
        self.f_px_20(x_2_6920, y_2_6921, col_1324, a_1325);
    }

    fn f_ebird_148(&self, x_1384: i64, y_1385: i64, up_1386: i64, col_1387: [f64; 3], a_1388: i64) {
        let mut d_1389: i64 = 0;
        d_1389 = (if (up_1386 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1384 - 2), (y_1385 + d_1389), col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 - 1), y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0(x_1384, y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 + 1), y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 + 2), (y_1385 + d_1389), col_1387, (a_1388 as f64));
    }

    fn f_anon_922(&self, e_6467: &R<S1>) {
        let mut i_6468: i64 = 0;
        i_6468 = 0;
        'l1: while (i_6468 < 5) {
            self.f_ebird_148(i64f(m::round(((-6.0 + (e_6467.p_.get() * 150.0)) - (((i_6468 - 2).abs() * 6) as f64)))), i64f(m::round(((24.0 - (e_6467.p_.get() * 6.0)) + (((i_6468 - 2) * 3) as f64)))), (i64f(m::floor(((e_6467.tt_.get() * 2.0) + ((i_6468 as f64) * 0.6)))) % 2), [56.0, 80.0, 140.0], 1);
            i_6468 = i_6468 + 1;
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            922 => { self.f_anon_922(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call6(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call7(&self, f_: u16, a0_: f64, a1_: f64) -> [f64; 2] {
        match f_ {
            904 => self.f_bend_904(a0_, a1_),
            _ => undef_fn(f_),
        }
    }
}
