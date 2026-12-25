// Converted from the JS world "cumulusmeadow" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("cumulusmeadow.bin");
static BLOBS: [&[u8]; 16] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/e5ef0c39e4.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("plane", 700.0, 16.0).ok(|q| !q.night && ((!q.storm && !q.rain) && !q.snow)),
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
    cm9_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), cm9_: Ld::ld(r) } } }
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
    /// on ct up el sn slu hl pu live rn shx slx sh po gp am wd gu wa wv fl ph tx sr ln n9 lt lx ly lfl wet stm bt bl hold gold cl9 dr lp fr off cdir cy cy2 TL TR ty
    d: [Cell<f64>; 47],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    gw_: JC<Ta<f64>>,
    I_: JC<Ta<f64>>,
    sp_: JC<Arr<Arr<f64>>>,
    dp_: JC<Arr<R<S19>>>,
    hit_: JC<Ta<f64>>,
    lf_: JC<Arr<R<S20>>>,
    G_: JC<Arr<Arr<f64>>>,
    NL_: JC<Arr<Arr<f64>>>,
    kb_: JC<Ta<f32>>,
    sfr_: JC<R<S13>>,
    A_: JC<R<S21>>,
    B_: JC<R<S21>>,
    N_: JC<R<S21>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), gw_: Ld::ld(r), I_: Ld::ld(r), sp_: Ld::ld(r), dp_: Ld::ld(r), hit_: Ld::ld(r), lf_: Ld::ld(r), G_: Ld::ld(r), NL_: Ld::ld(r), kb_: Ld::ld(r), sfr_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), N_: Ld::ld(r) } } }
static K_S8: [Sym; 47] = [Sym(192), Sym(193), Sym(194), Sym(195), Sym(137), Sym(138), Sym(139), Sym(140), Sym(196), Sym(197), Sym(198), Sym(199), Sym(142), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(143), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(141), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 192 => Some(0), 193 => Some(1), 194 => Some(2), 195 => Some(3), 137 => Some(4), 138 => Some(5), 139 => Some(6), 140 => Some(7), 196 => Some(8), 197 => Some(9), 198 => Some(10), 199 => Some(11), 142 => Some(12), 200 => Some(13), 201 => Some(14), 202 => Some(15), 203 => Some(16), 204 => Some(17), 205 => Some(18), 143 => Some(19), 206 => Some(20), 207 => Some(21), 208 => Some(22), 209 => Some(23), 210 => Some(24), 211 => Some(25), 212 => Some(26), 213 => Some(27), 214 => Some(28), 215 => Some(29), 216 => Some(30), 217 => Some(31), 218 => Some(32), 219 => Some(33), 220 => Some(34), 221 => Some(35), 222 => Some(36), 141 => Some(37), 223 => Some(38), 224 => Some(39), 225 => Some(40), 226 => Some(41), 227 => Some(42), 228 => Some(43), 229 => Some(44), 230 => Some(45), 231 => Some(46), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S28>>,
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
    dw_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    k1_: Cell<f64>,
    k2_: Cell<f64>,
    gold_: JC<Arr<f64>>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    b1_: Cell<f64>,
    b2_: Cell<f64>,
    wl_: Cell<f64>,
    tc_: JC<NMap<Arr<f64>>>,
    wt_: JC<Arr<f64>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), gold_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), wl_: Ld::ld(r), tc_: Ld::ld(r), wt_: Ld::ld(r) } } }
pub struct S13 {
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
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S14 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S15 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S16 {
    /// day dusk night
    d: [JC<R<S15>>; 3],
    x: Extra<R<S15>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> R<S15> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S15>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S18 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(136), Sym(232), Sym(233), Sym(234), Sym(235), Sym(133), Sym(236), Sym(237), Sym(238), Sym(135), Sym(239), Sym(134)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 232 => Some(1), 233 => Some(2), 234 => Some(3), 235 => Some(4), 133 => Some(5), 236 => Some(6), 237 => Some(7), 238 => Some(8), 135 => Some(9), 239 => Some(10), 134 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    f_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), f_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S21 {
    h_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    L_: JC<Ta<f32>>,
    p_: JC<Arr<f64>>,
    cx_: Cell<f64>,
    up_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), L_: Ld::ld(r), p_: Ld::ld(r), cx_: Ld::ld(r), up_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r) } } }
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
    a_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    ngt_: JC<Ta<f32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { a_: Ld::ld(r), v_: Ld::ld(r), u_: Ld::ld(r), ngt_: Ld::ld(r) } } }
pub struct S26 {
    ord: Ord_,
    /// H R D K W S Y O G
    d: [JC<Arr<f64>>; 9],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 9] = [Sym(74), Sym(84), Sym(70), Sym(77), Sym(89), Sym(85), Sym(91), Sym(81), Sym(73)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 74 => Some(0), 84 => Some(1), 70 => Some(2), 77 => Some(3), 89 => Some(4), 85 => Some(5), 91 => Some(6), 81 => Some(7), 73 => Some(8), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S27 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S28 {
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S16>,
    g_SKY_KEYS_85: Arr<R<S17>>,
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
    g_BK_4023: NMap<R<S25>>,
    g_NT_4054: Ta<f32>,
    g_IX_6461: R<S18>,
    g_PD_6462: Arr<Arr<[f64; 3]>>,
    g_PU_6463: Arr<Arr<[f64; 3]>>,
    g_PN_6464: Arr<Arr<[f64; 3]>>,
    g_LB0_6466: Arr<Arr<f64>>,
    g_CP_6467: Arr<[f64; 5]>,
    g_NV_6468: Ta<f32>,
    g_TM_6479: JC<Ta<u8>>,
    g_SM_6480: JC<Ta<f32>>,
    g_HX_6481: JC<Ta<f32>>,
    g_BD_6482: JC<Ta<f32>>,
    g_BP_6483: JC<Ta<f32>>,
    g_BI_6484: JC<Arr<f64>>,
    g_S9_6498: Arr<R<S14>>,
    g_FL_6501: Arr<[f64; 4]>,
    g_HD_6502: Arr<Arr<Arr<Sym>>>,
    g_BLD_6504: JC<Arr<[f64; 4]>>,
    g_LAY_6513: JC<Arr<[f64; 2]>>,
    g_SLO_6516: [f64; 6],
    g_VEL_6517: [f64; 6],
    g_AMT_6518: [f64; 6],
    g_KND_6519: [f64; 6],
    g_PUL_6524: Arr<f64>,
    g_SUN9_6525: Arr<f64>,
    g_MOO9_6526: Arr<f64>,
    g_WSP_6527: Arr<f64>,
    g_CLO_6528: Arr<f64>,
    g_DRO_6529: Arr<f64>,
    g_SHD_6530: Arr<f64>,
    g_POO_6531: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "cumulusmeadow";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_BK_4023: Ld::ld(r), g_NT_4054: Ld::ld(r), g_IX_6461: Ld::ld(r), g_PD_6462: Ld::ld(r), g_PU_6463: Ld::ld(r), g_PN_6464: Ld::ld(r), g_LB0_6466: Ld::ld(r), g_CP_6467: Ld::ld(r), g_NV_6468: Ld::ld(r), g_TM_6479: Ld::ld(r), g_SM_6480: Ld::ld(r), g_HX_6481: Ld::ld(r), g_BD_6482: Ld::ld(r), g_BP_6483: Ld::ld(r), g_BI_6484: Ld::ld(r), g_S9_6498: Ld::ld(r), g_FL_6501: Ld::ld(r), g_HD_6502: Ld::ld(r), g_BLD_6504: Ld::ld(r), g_LAY_6513: Ld::ld(r), g_SLO_6516: Ld::ld(r), g_VEL_6517: Ld::ld(r), g_AMT_6518: Ld::ld(r), g_KND_6519: Ld::ld(r), g_PUL_6524: Ld::ld(r), g_SUN9_6525: Ld::ld(r), g_MOO9_6526: Ld::ld(r), g_WSP_6527: Ld::ld(r), g_CLO_6528: Ld::ld(r), g_DRO_6529: Ld::ld(r), g_SHD_6530: Ld::ld(r), g_POO_6531: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1000(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8315: i64 = 0;
        let mut k_3_8316: i64 = 0;
        let mut k_4_8317: i64 = 0;
        let mut i_2_8318: i64 = 0;
        let mut i_3_8319: i64 = 0;
        let mut i_4_8320: i64 = 0;
        let mut p_2_8325: i64 = 0;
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
        i_2_8318 = 0;;
        'l2: while (i_2_8318 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8318 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8318 = i_2_8318 + 1;
        }
        i_3_8319 = 0;;
        'l3: while (i_3_8319 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8319 = i_3_8319 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8320 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8320 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8320 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8320; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8320, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8320, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8315 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8320; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8315) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8316 = (H_3761.geti(i_4_8320) - p_3765);;
                    k_4_8317 = (if (k_3_8316 < (-1)) { 0 } else { (if (k_3_8316 < 0) { 1 } else { (if (k_3_8316 == 0) { 2 } else { (if (k_3_8316 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8325 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8320; let t6 = self.f_sym_594((4096 + (((p_2_8325 * 5) + k_4_8317) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7169: Arr<f64> = <Arr<f64>>::u();
        c_2_7169 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7169.get(0));
        g_341 = self.f_lin_9(c_2_7169.get(1));
        b_342 = self.f_lin_9(c_2_7169.get(2));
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
        let mut l_2_7170: f64 = f64::NAN;
        let mut m_2_7171: f64 = f64::NAN;
        let mut s_2_7172: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7170 = ((l_347 * l_347) * l_347);;
        m_2_7171 = ((m_348 * m_348) * m_348);;
        s_2_7172 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7170) - (3.3077115913 * m_2_7171)) + (0.2309699292 * s_2_7172))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7170) + (2.6097574011 * m_2_7171)) - (0.3413193965 * s_2_7172))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7170) - (0.7034186147 * m_2_7171)) + (1.707614701 * s_2_7172))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S17>> = <Arr<R<S17>>>::u();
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
        let mut T_816: R<S15> = <R<S15>>::u();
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), gold_: JC::new(<Arr<f64>>::u()), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), wt_: JC::new(<Arr<f64>>::u()) }) };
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

    fn f_smooth01_150_0(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7315: f64 = f64::NAN;
        n_2_7315 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7315 - (i64f(m::floor(n_2_7315)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7315: f64 = f64::NAN;
        n_2_7315 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7315 - (i64f(m::floor(n_2_7315)) as f64));
    }

    fn f_wall_957(&self, xa_6674: i64, xb_6675: i64, f_6676: u16) {
        let mut x_7158: i64 = 0;
        let mut h_7159: f64 = f64::NAN;
        let mut y_7160: i64 = 0;
        let mut i_7161: f64 = f64::NAN;
        let mut n_7162: i64 = 0;
        let mut s_7163: f64 = f64::NAN;
        x_7158 = xa_6674;;
        'l1: while (x_7158 < xb_6675) {
            h_7159 = self.call3(f_6676, (x_7158 as f64));;
            y_7160 = 0;;
            'l2: while (y_7160 < 4) {
                i_7161 = (((h_7159 - (y_7160 as f64)) * 128.0) + (x_7158 as f64));;
                n_7162 = (if (y_7160 == 3) { i64f(m::floor(((x_7158 as f64) / 4.0))) } else { i64f(m::floor((((x_7158 + (y_7160 * 2)) as f64) / 3.0))) });;
                s_7163 = (if (y_7160 == 3) { 0.0 } else { ((self.f_hsh_84_0((((n_7162 as f64) * 3.3) + ((y_7160 * 7) as f64))) * 3.0) + 2.0) });;
                if ((y_7160 < 3) && (((x_7158 + (y_7160 * 2)) % 3) == 0)) {
                    s_7163 = 6.0;;
                }
                if (y_7160 == 0) {
                    s_7163 = m::max(s_7163, 5.0);;
                }
                self.g_TM_6479.r().setif(i_7161, (64 + 7.min(i64f(m::round(s_7163)))));;
                { let t0 = self.g_SM_6480.get(); let t1 = i_7161; let t2 = (if (y_7160 == 3) { 0.12 } else { (if (y_7160 == 2) { (0.75 + (self.f_hsh_84_1(x_7158) * 0.5)) } else { 3.0 }) }); t0.setf(t1, t2); };
                y_7160 = y_7160 + 1;
            }
            x_7158 = x_7158 + 1;
        }
    }

    fn f_curve_953(&self, P_6644: &Arr<[f64; 2]>, n_6645: i64) -> Arr<Arr<f64>> {
        let mut o_6646: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6647: i64 = 0;
        let mut s_6648: i64 = 0;
        let mut j_6649: i64 = 0;
        let mut a_6650: [f64; 2] = <[f64; 2]>::u();
        let mut b_6651: [f64; 2] = <[f64; 2]>::u();
        let mut c_6652: [f64; 2] = <[f64; 2]>::u();
        let mut d_6653: [f64; 2] = <[f64; 2]>::u();
        let mut t_6654: f64 = f64::NAN;
        let mut q_6655: Arr<f64> = <Arr<f64>>::u();
        o_6646 = Arr::<Arr<f64>>::of(vec![]);
        i_6647 = 0;;
        'l1: while (i_6647 < (P_6644.len() - 1)) {
            a_6650 = P_6644.get(0.max((i_6647 - 1)));
            b_6651 = P_6644.get(i_6647);
            c_6652 = P_6644.get((i_6647 + 1));
            d_6653 = P_6644.get((P_6644.len() - 1).min((i_6647 + 2)));
            s_6648 = 0;;
            'l2: while (s_6648 < n_6645) {
                t_6654 = ((s_6648 as f64) / (n_6645 as f64));
                q_6655 = Arr::<f64>::of(vec![]);
                j_6649 = 0;;
                'l3: while (j_6649 < 2) {
                    let _ = q_6655.push((0.5 * ((((2.0 * vg(&b_6651, j_6649)) + ((vg(&c_6652, j_6649) - vg(&a_6650, j_6649)) * t_6654)) + ((((((2.0 * vg(&a_6650, j_6649)) - (5.0 * vg(&b_6651, j_6649))) + (4.0 * vg(&c_6652, j_6649))) - vg(&d_6653, j_6649)) * t_6654) * t_6654)) + (((((((3.0 * vg(&b_6651, j_6649)) - vg(&a_6650, j_6649)) - (3.0 * vg(&c_6652, j_6649))) + vg(&d_6653, j_6649)) * t_6654) * t_6654) * t_6654))));
                    j_6649 = j_6649 + 1;
                }
                let _ = o_6646.push(q_6655.clone());
                s_6648 = s_6648 + 1;
            }
            i_6647 = i_6647 + 1;
        }
        return o_6646.clone();
    }

    fn f_country_954(&self) {
        let mut x_6656: i64 = 0;
        let mut y_6657: i64 = 0;
        let mut i_6658: i64 = 0;
        let mut m_6659: i64 = 0;
        let mut s_6660: f64 = f64::NAN;
        let mut h_6661: i64 = 0;
        let mut n_6663: f64 = f64::NAN;
        let mut r1_6664: i64 = 0;
        let mut r2_6665: i64 = 0;
        let mut F_6666: [f64; 4] = <[f64; 4]>::u();
        let mut C9_6668: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut len_6669: f64 = f64::NAN;
        let mut x_2_9327: i64 = 0;
        let mut x_3_9328: f64 = f64::NAN;
        let mut x_4_9329: i64 = 0;
        let mut h_3_9334: i64 = 0;
        let mut y_3_9336: i64 = 0;
        let mut y_4_9337: i64 = 0;
        let mut y_5_9338: i64 = 0;
        let mut i_3_9340: f64 = f64::NAN;
        let mut i_4_9341: i64 = 0;
        let mut i_5_9342: i64 = 0;
        if self.g_TM_6479.get().some() {
            return;
        }
        self.g_TM_6479.set(Ta::<u8>::new(((128 * 64) as f64)));;
        self.g_SM_6480.set(Ta::<f32>::new(((128 * 64) as f64)));;
        self.g_HX_6481.set(Ta::<f32>::new(128.0));;
        self.g_BD_6482.set((Ta::<f32>::new(((128 * 64) as f64))).fill(99.0, f64::NAN, f64::NAN));;
        self.g_BP_6483.set(Ta::<f32>::new(((128 * 64) as f64)));;
        x_6656 = 0;;
        'l1: while (x_6656 < 128) {
            r1_6664 = i64f(m::round((((37.4 - (4.4 * m::exp((-(m::sq((((x_6656 - 40) as f64) / 24.0))))))) - (3.0 * m::exp((-(m::sq((((x_6656 - 112) as f64) / 20.0))))))) - (self.f_N1_667((((x_6656 as f64) * 0.03) + 5.0)) * 1.4))));
            r2_6665 = i64f(m::round((((40.2 - (2.4 * m::exp((-(m::sq((((x_6656 - 74) as f64) / 20.0))))))) - (1.8 * m::exp((-(m::sq((((x_6656 - 2) as f64) / 16.0))))))) - self.f_N1_667((((x_6656 as f64) * 0.05) + 31.0)))));
            F_6666 = [41.0, (44.6 + (m::sin((((x_6656 as f64) * 0.05) + 0.6)) * 1.5)), (49.2 + (m::sin((((x_6656 as f64) * 0.043) + 3.4)) * 1.9)), 70.0];
            h_6661 = { let t0 = self.g_HX_6481.get(); let t1 = x_6656; let t2 = i64f(m::round((64.5 - (17.0 * self.f_smooth01_150_0(x_6656, 60, 126))))); t0.seti(t1, t2); t2 };;
            y_6657 = r1_6664;;
            'l2: while (y_6657 < 64) {
                i_6658 = ((y_6657 * 128) + x_6656);;
                n_6663 = ((self.f_N1_667(((((x_6656 as f64) * 0.035) + ((y_6657 as f64) * 0.05)) + 11.0)) - 0.5) * 2.4);;
                if (y_6657 >= h_6661) {
                    m_6659 = 6;;
                    s_6660 = ((((y_6657 - h_6661) as f64) * 0.55) + n_6663);;
                } else {
                    if (y_6657 < r2_6665) {
                        m_6659 = 1;;
                        s_6660 = (((y_6657 - r1_6664) as f64) * 0.9);;
                    } else {
                        if (y_6657 < 41) {
                            m_6659 = 2;;
                            s_6660 = (((y_6657 - r2_6665) as f64) * 1.6);;
                        } else {
                            if ((y_6657 as f64) < F_6666[1]) {
                                m_6659 = 3;;
                                s_6660 = ((((y_6657 - 41) as f64) * 1.5) + n_6663);;
                            } else {
                                if ((y_6657 as f64) < F_6666[2]) {
                                    m_6659 = 4;;
                                    s_6660 = ((((y_6657 as f64) - F_6666[1]) * 1.4) + n_6663);;
                                } else {
                                    m_6659 = 5;;
                                    s_6660 = ((((y_6657 as f64) - F_6666[2]) * 0.5) + n_6663);;
                                }
                            }
                        }
                    }
                }
                { let t3 = self.g_TM_6479.get(); let t4 = i_6658; let t5 = ((m_6659 * 8) + self.f_clamp_2_1(i64f(m::round(s_6660)), 0, 7)); t3.seti(t4, t5); };
                { let t6 = self.g_SM_6480.get(); let t7 = i_6658; let t8 = (((if (y_6657 < 41) { 0.5 } else { 0.2 }) + (self.f_N1_667((((x_6656 as f64) * 0.05) + ((y_6657 as f64) * 0.13))) * 0.5)) + (self.f_hsh_84_0((((x_6656 as f64) * 1.7) + ((y_6657 as f64) * 5.3))) * 0.08)); t6.set(t7, t8); };
                y_6657 = y_6657 + 1;
            }
            x_6656 = x_6656 + 1;
        }
        (Arr::<[f64; 4]>::of(vec![[56.0, 43.0, 13.0, 3.0], [84.0, 42.0, 8.0, 2.0], [104.0, 43.0, 12.0, 3.0], [120.0, 44.0, 8.0, 3.0], [48.0, 44.0, 5.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut w_6670: [f64; 4] = b0_; let mut j_6671: i64 = b1_;         x_2_9327 = 0;;
        'l3: while ((x_2_9327 as f64) < w_6670[2]) {
            h_3_9334 = i64f(m::round(((w_6670[3] * (0.5 + (0.5 * m::sin(((((x_2_9327 as f64) + 0.5) / w_6670[2]) * 3.141592653589793))))) + (if (self.f_hsh_84_0((((x_2_9327 as f64) * 2.3) + ((j_6671 * 7) as f64))) > 0.55) { 0.7 } else { 0.0 }))));;
            y_3_9336 = 0;;
            'l4: while (y_3_9336 < h_3_9334) {
                i_3_9340 = ((((w_6670[1] - (y_3_9336 as f64)) * 128.0) + w_6670[0]) + (x_2_9327 as f64));;
                if ((w_6670[0] + (x_2_9327 as f64)) < 128.0) {
                    self.g_TM_6479.r().setif(i_3_9340, ((56 + (if (y_3_9336 == (h_3_9334 - 1)) { 1 } else { 4 })) + (if ((x_2_9327 as f64) > (w_6670[2] * 0.6)) { 2 } else { 0 })));;
                }
                y_3_9336 = y_3_9336 + 1;
            }
            x_2_9327 = x_2_9327 + 1;
        }
 });
        (Arr::<[f64; 3]>::of(vec![[63.0, 6.0, 1.0], [66.0, 8.0, 1.0], [73.0, 7.0, 1.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut w_6672: [f64; 3] = b0_; let mut j_6673: i64 = b1_;         y_4_9337 = 0;;
        'l5: while ((y_4_9337 as f64) < w_6672[1]) {
            x_3_9328 = (-(w_6672[2]));;
            'l6: while (x_3_9328 <= w_6672[2]) {
                'c6: {
                    if (((m::abs(x_3_9328) + ((if ((y_4_9337 as f64) > (w_6672[1] - 3.0)) { 1 } else { 0 }) as f64)) + ((if (self.f_hsh_84_0(((((y_4_9337 as f64) * 3.1) + x_3_9328) + (j_6673 as f64))) > 0.75) { 1 } else { 0 }) as f64)) > w_6672[2]) {
                        break 'c6;
                    }
                    self.g_TM_6479.r().setif((((((43 - y_4_9337) * 128) as f64) + w_6672[0]) + x_3_9328), (56 + (if (x_3_9328 < 0.0) { 1 } else { (if tr(x_3_9328) { 5 } else { 3 }) })));;
                }
                x_3_9328 = x_3_9328 + 1.0;
            }
            y_4_9337 = y_4_9337 + 1;
        }
 });
        self.f_wall_957(80, 128, 958);
        self.f_wall_957(0, 22, 959);
        C9_6668 = self.f_curve_953(&Arr::<[f64; 2]>::of(vec![[126.0, 42.6], [112.0, 43.6], [98.0, 44.6], [92.0, 46.0], [96.0, 47.6], [86.0, 49.4], [70.0, 50.4], [56.0, 51.6], [45.0, 53.4], [43.0, 55.6], [53.0, 57.6], [66.0, 59.4], [71.0, 61.6], [68.0, 65.0]]), 16);
        len_6669 = 0.0;
        C9_6668.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut p_6679: Arr<f64> = b0_; let mut j_6680: i64 = b1_;         let mut d_6681: f64 = f64::NAN;
        let mut rx_6682: f64 = f64::NAN;
        let mut ry_6683: f64 = f64::NAN;
        let mut a_6684: f64 = f64::NAN;
        let mut b_6685: f64 = f64::NAN;
        let mut q_6686: f64 = f64::NAN;
        if (j_6680 != 0) {
            len_6669 = (len_6669 + (m::abs((p_6679.get(0) - C9_6668.at((j_6680 - 1)).get(0))) + (2.0 * m::abs((p_6679.get(1) - C9_6668.at((j_6680 - 1)).get(1))))));;
        }
        d_6681 = (m::max(0.0, (p_6679.get(1) - 42.4)) / 21.0);
        rx_6682 = (1.6 + (d_6681 * 7.6));
        ry_6683 = (0.5 + (d_6681 * 1.7));
        y_5_9338 = 41.max(i64f(m::floor((p_6679.get(1) - (ry_6683 * 4.0)))));;
        'l7: while ((y_5_9338 as f64) <= m::min(((64 - 1) as f64), (p_6679.get(1) + (ry_6683 * 4.0)))) {
            x_4_9329 = 0.max(i64f(m::floor((p_6679.get(0) - (rx_6682 * 4.0)))));;
            'l8: while ((x_4_9329 as f64) <= m::min(((128 - 1) as f64), (p_6679.get(0) + (rx_6682 * 4.0)))) {
                a_6684 = (((x_4_9329 as f64) - p_6679.get(0)) / rx_6682);
                b_6685 = (((y_5_9338 as f64) - p_6679.get(1)) / ry_6683);
                q_6686 = m::sqrt(((a_6684 * a_6684) + (b_6685 * b_6685)));
                i_4_9341 = ((y_5_9338 * 128) + x_4_9329);;
                if ((q_6686 < self.g_BD_6482.r().get(i_4_9341)) && (self.g_TM_6479.r().geti(i_4_9341) < 48)) {
                    self.g_BD_6482.r().set(i_4_9341, q_6686);;
                    self.g_BP_6483.r().set(i_4_9341, len_6669);;
                }
                x_4_9329 = x_4_9329 + 1;
            }
            y_5_9338 = y_5_9338 + 1;
        }
 });
        self.g_BI_6484.set(Arr::<f64>::of(vec![]));;
        i_5_9342 = 0;;
        'l9: while (i_5_9342 < (128 * 64)) {
            if (self.g_BD_6482.r().get(i_5_9342) < 3.4) {
                let _ = self.g_BI_6484.r().push((i_5_9342 as f64));
            }
            i_5_9342 = i_5_9342 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_go_995(&self, n_7108: Sym, to_7109: f64, r_7110: f64, d_7111: f64, S_7086: &R<S8>, dt_7096: f64) {
        if (S_7086.d[1].get() > { let t0 = d_7111; if tr(t0) { t0 } else { 0.0 } }) {
            { let t1 = n_7108; let t2 = S_7086.dg(t1); let t3 = (t2 + self.f_clamp_2_2((to_7109 - S_7086.dg(n_7108)), ((-r_7110) * dt_7096), (r_7110 * dt_7096))); S_7086.ds(t1, t3);  };
        }
    }

    fn f_gust_964_0(&self, S_6725: &R<S8>, x_6726: i64, y_6727: i64) -> f64 {
        let mut f_6728: f64 = f64::NAN;
        f_6728 = (((y_6727 - 41) as f64) / 22.0);
        return self.f_N1_667(((((((((x_6726 - 64) as f64) / (0.3 + f_6728)) * 0.045) + 90.0) - S_6725.d[14].get()) + (f_6728 * 1.9)) + (m::sin((((x_6726 as f64) * 0.05) + ((y_6727 as f64) * 0.7))) * 0.05)));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mix_615(&self, a_4136: &Arr<f64>, b_4137: &Arr<f64>, t_4138: f64) -> Arr<f64> {
        let mut a_4136 = a_4136.clone();
        let mut b_4137 = b_4137.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4136.get(0) + ((b_4137.get(0) - a_4136.get(0)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(1) + ((b_4137.get(1) - a_4136.get(1)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(2) + ((b_4137.get(2) - a_4136.get(2)) * t_4138)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4196: &R<S12>, d_4197: &Arr<f64>, u_4198: &Arr<f64>, n_4199: &Arr<f64>) -> Arr<f64> {
        return (if (k_4196.el_.get() >= 0.12) { self.f_mix_615(&u_4198, &d_4197, self.f_clamp_2_0(((k_4196.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4199, &u_4198, self.f_clamp_2_0(((k_4196.el_.get() + 0.4) / 0.5), 0, 1)) });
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

    fn f_make_595(&self, c_3777: &R<S22>) -> R<S13> {
        let mut f_3778: R<S13> = <R<S13>>::u();
        f_3778 = R::new(S13 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(145)) { 1.0 } else { (if (c_3777.size_.get() == Sym(146)) { 0.66 } else { (if (c_3777.size_.get() == Sym(147)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8328: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8328 = (K_3783 - 1);;
        'l2: while (i_2_8328 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8328) * ((i_2_8328 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8328);;
            o_3795.set(i_2_8328, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8328 = i_2_8328 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(148) } };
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
        let mut j_2_8312: i64 = 0;
        let mut f_2_8313: f64 = f64::NAN;
        let mut g_2_8314: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8313 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8314 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8312 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8313)) + (l_g_NZ_3703.get((a_3745 + j_2_8312)) * f_2_8313)) * (1.0 - g_2_8314)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8313)) + (l_g_NZ_3703.get((b_3746 + j_2_8312)) * f_2_8313)) * g_2_8314));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S13>) {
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
        let mut m_3824: R<S23> = <R<S23>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8331: i64 = 0;
        let mut y_3_8332: i64 = 0;
        let mut y_4_8333: i64 = 0;
        let mut y_5_8334: i64 = 0;
        let mut y_6_8335: i64 = 0;
        let mut x_3_8337: i64 = 0;
        let mut x_4_8338: i64 = 0;
        let mut x_5_8339: i64 = 0;
        let mut d_3_8341: f64 = f64::NAN;
        let mut c_3_8343: i64 = 0;
        let mut c_4_8344: i64 = 0;
        let mut c_5_8345: i64 = 0;
        let mut b_3_8347: f64 = f64::NAN;
        let mut a_3_8349: f64 = f64::NAN;
        let mut a_4_8350: f64 = f64::NAN;
        let mut i_3_8352: i64 = 0;
        let mut i_4_8353: i64 = 0;
        let mut i_5_8354: i64 = 0;
        let mut p_3_8356: i64 = 0;
        let mut p_4_8357: f64 = f64::NAN;
        let mut j_3_8359: i64 = 0;
        let mut j_4_8360: i64 = 0;
        let mut q_3_8362: i64 = 0;
        let mut q_4_8363: f64 = f64::NAN;
        let mut g_3_8365: i64 = 0;
        let mut g_4_8366: f64 = f64::NAN;
        let mut g_5_8367: f64 = f64::NAN;
        let mut g_6_8368: f64 = f64::NAN;
        let mut g_7_8369: f64 = f64::NAN;
        let mut g_8_8370: f64 = f64::NAN;
        let mut e_3_8372: f64 = f64::NAN;
        let mut e_4_8373: R<S24> = <R<S24>>::u();
        let mut hi_3_8376: f64 = f64::NAN;
        let mut lo_3_8378: f64 = f64::NAN;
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
                g_3_8365 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8365, (a_3813 / d_3816));;
                    H_3822.set(g_3_8365, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8365, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8372 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8372 > 1.01) {
            i_3_8352 = 0;;
            'l5: while (i_3_8352 < A_3821.len()) {
                { let t0 = i_3_8352; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8352) - 0.45) * e_3_8372)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8352; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8352) - 0.4) * e_3_8372)), 0, 1); U_3823.set(t2, t3); };
                i_3_8352 = i_3_8352 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S23 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8337 = 0;;
        'l6: while (x_3_8337 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8337; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8337; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8331 = 0;;
            'l7: while (y_2_8331 < h_3806) {
                if (A_3821.get(((((y_2_8331 + 1) * s_3807) + x_3_8337) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8337) < 0) {
                        m_3824.ty_.r().seti(x_3_8337, y_2_8331);;
                    }
                    m_3824.by_.r().seti(x_3_8337, y_2_8331);;
                }
                y_2_8331 = y_2_8331 + 1;
            }
            x_3_8337 = x_3_8337 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_8353 = 0;;
        'l8: while (i_4_8353 < 2) {
            c_3_8343 = 0;; y_3_8332 = 1;;
            'l9: while (y_3_8332 <= h_3806) {
                if (A_3821.get(((y_3_8332 * s_3807) + (if (i_4_8353 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8343 = c_3_8343 + 1;
                }
                y_3_8332 = y_3_8332 + 1;
            }
            q_3_8362 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8353; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8343 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8343 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8373 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_8362 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8362 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8362 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8362 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8373.clone());
            d_3_8341 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8353 * 40) as f64));;
            x_4_8338 = 0;;
            'l10: while (x_4_8338 < q_3_8362) {
                u_3802 = (((x_4_8338 as f64) + 0.5) / (q_3_8362 as f64));;
                j_3_8359 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8338 as f64) * 1.35)))));;
                if (i_4_8353 != 0) {
                    j_3_8359 = ((w_3805 - 1) - j_3_8359);;
                }
                g_4_8366 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8349 = self.f_cl_590_1((m::pow(g_4_8366, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8338 as f64) * 0.17) / sx_3803) + d_3_8341), 3.0) * 2.0) + self.f_nz_591(((((x_4_8338 as f64) * 0.45) / sx_3803) + d_3_8341), 9.0))))), 0.05, 1);;
                a_4_8350 = (1.0 - ((1.0 - a_3_8349) * m::min(1.0, ((x_4_8338 as f64) / 3.0))));;
                b_3_8347 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8338 as f64) * 0.09) / sx_3803) + d_3_8341), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8333 = (h_3806 - 1);;
                'l11: while (y_4_8333 >= 0) {
                    if (A_3821.get(((((y_4_8333 + 1) * s_3807) + j_3_8359) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8333 as f64);;
                        }
                        lo_3826 = (y_4_8333 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8333 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8333 = y_4_8333 - 1;
                }
                if ((x_4_8338 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8338 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8373.m_.r().set(x_4_8338, (0.85 * m::min(1.0, (((x_4_8338 + 1) as f64) / 4.0))));;
                y_5_8334 = 0;;
                'l12: while (y_5_8334 < h_3806) {
                    'c12: {
                        g_5_8367 = (b_3_8347 + ((((y_5_8334 as f64) + 0.5) - b_3_8347) / (if ((y_5_8334 as f64) < b_3_8347) { a_4_8350 } else { (0.2 + (0.8 * a_4_8350)) })));;
                        p_3_8356 = i64f(m::floor(g_5_8367));;
                        if (((p_3_8356 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8356 > (-5))) {
                            p_3_8356 = 0;;
                        }
                        c_4_8344 = ((y_5_8334 * q_3_8362) + x_4_8338);;
                        if ((p_3_8356 < 0) || (p_3_8356 >= h_3806)) {
                            e_4_8373.k_.r().seti(c_4_8344, 0);;
                            break 'c12;
                        }
                        e_4_8373.p_.r().seti(c_4_8344, ((p_3_8356 * w_3805) + j_3_8359));;
                        g_6_8368 = ((0.5 + (self.f_nz_591((((((x_4_8338 as f64) * 0.1) / sx_3803) + ((y_5_8334 as f64) * 0.05)) + d_3_8341), ((((y_5_8334 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8338 as f64) * 0.31) / sx_3803) + d_3_8341), ((((y_5_8334 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8373.k_.get(); let t15 = c_4_8344; let t16 = self.f_cl_590_0((((g_6_8368 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8356 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8373.k_.get(); let t18 = c_4_8344; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8338 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8369 = self.f_cl_590_0((((p_3_8356 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8373.v_.get(); let t22 = c_4_8344; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8369)) + (0.4 * self.f_nz_591(((((x_4_8338 as f64) * 0.13) / sx_3803) + d_3_8341), ((((y_5_8334 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8353 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8334 = y_5_8334 + 1;
                }
                x_4_8338 = x_4_8338 + 1;
            }
            i_4_8353 = i_4_8353 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8354 = 0;;
        'l13: while (i_5_8354 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8354)) {
                y_6_8335 = 0;;
                'l14: while (y_6_8335 < h_3806) {
                    'c14: {
                        x_5_8339 = 0;;
                        'l15: while ((x_5_8339 < w_3805) && (A_3821.get((((y_6_8335 + 1) * s_3807) + (if (i_5_8354 != 0) { (w_3805 - x_5_8339) } else { (x_5_8339 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8335 * w_3805) + (if (i_5_8354 != 0) { ((w_3805 - 1) - x_5_8339) } else { x_5_8339 })), 1);;
                            x_5_8339 = x_5_8339 + 1;
                        }
                        if (x_5_8339 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8360 = 0;;
                        'l16: while ((j_4_8360 < 26) && ((x_5_8339 + j_4_8360) < w_3805)) {
                            c_5_8345 = (if (i_5_8354 != 0) { (((w_3805 - 1) - x_5_8339) - j_4_8360) } else { (x_5_8339 + j_4_8360) });;
                            g_8_8370 = ((0.45 + (self.f_nz_591(((((c_5_8345 as f64) * 0.09) / sx_3803) + ((i_5_8354 * 40) as f64)), ((((y_6_8335 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8345 as f64) * 0.3) / sx_3803), ((((y_6_8335 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8335 * w_3805) + c_5_8345); let t26 = m::max(m_3824.F_.r().get(((y_6_8335 * w_3805) + c_5_8345)), (1.0 - self.f_cl_590_0((((j_4_8360 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8370, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8335 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8345 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8335 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8360 = j_4_8360 + 1;
                        }
                    }
                    y_6_8335 = y_6_8335 + 1;
                }
            }
            i_5_8354 = i_5_8354 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8357 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8363 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8357) + (((v3_3801 - 0.5) * q_4_8363) * 0.4)));;
        lo_3_8378 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8376 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8378 = { let a_ = f_3796.rest_.get(); hi_3_8376 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8378, hi_3_8376))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S13>, w_3831: f64, t_3832: f64) -> R<S13> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S23> = <R<S23>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8379: f64 = f64::NAN;
        let mut p_2_8380: i64 = 0;
        let mut p_3_8381: f64 = f64::NAN;
        let mut p_4_8382: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8383: i64 = 0;
        let mut a_3_8384: f64 = f64::NAN;
        let mut u_2_8385: f64 = f64::NAN;
        let mut u_3_8386: f64 = f64::NAN;
        let mut u_4_8387: f64 = f64::NAN;
        let mut i_3_8389: i64 = 0;
        let mut k_3_8391: f64 = f64::NAN;
        let mut k_4_8392: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8379 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8379 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8379) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8379);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8379);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8379 < 0.004)) {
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
        if ((w_2_8379 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8379 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8383 = 0;;
            'l1: while (a_2_8383 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8383 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8380 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8380 > 0) && ((p_2_8380 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8380) - m_3838.ty_.r().geti(p_2_8380)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8383 = a_2_8383 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8381 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8381) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8381) as f64)) + (((m_3838.by_.r().getif(p_3_8381) - m_3838.ty_.r().getif(p_3_8381)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8384 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8382 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8382 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8389 = 0;;
            'l2: while (i_3_8389 < p_4_8382.len()) {
                'c2: {
                    u_2_8385 = (f_3830.ub_.get() - p_4_8382.at(i_3_8389)[0]);;
                    if (u_2_8385 < 0.0) {
                        break 'c2;
                    }
                    u_3_8386 = ((if (u_2_8385 < 0.07) { (u_2_8385 / 0.07) } else { m::exp(((-(u_2_8385 - 0.07)) * 4.2)) }) * p_4_8382.at(i_3_8389)[1]);;
                    if (u_3_8386 >= a_3_8384) {
                        a_3_8384 = u_3_8386;;
                        {  let t16 = ((if (((i_3_8389 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8389) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8389 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8389 = i_3_8389 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8387 = ((f_3830.ub_.get() - p_4_8382.at(1)[0]) - 0.03);;
                k_3_8391 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8387 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8387 < k_3_8391) { 1.0 } else { m::exp(((-(u_4_8387 - k_3_8391)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8392 = (self.f_cl_590_0(((w_2_8379 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8384 < 0.02) { 1e-9 } else { (a_3_8384 * k_4_8392) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8392)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_cinit_947(&self) -> R<S21> {
        return R::new(S21 { h_: JC::new(Ta::<f32>::new(5632.0)), d_: JC::new(Ta::<f32>::new(5632.0)), v_: JC::new(Ta::<f32>::new(5632.0)), a_: JC::new(Ta::<f32>::new(5632.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Arr<f64>>::u()), cx_: Cell::new(f64::NAN), up_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN) });
    }

    fn f_cset_948(&self, S_6600: &R<S8>, k_6601: &R<S12>, J_6602: &R<S21>) {
        let mut i_6603: i64 = 0;
        let mut n_6604: i64 = 0;
        let mut a_6605: f64 = f64::NAN;
        let mut u_6606: f64 = f64::NAN;
        let mut l_6607: f64 = f64::NAN;
        let mut n_2_9301: f64 = f64::NAN;
        let mut i_2_9302: i64 = 0;
        let mut i_4_9304: i64 = 0;
        J_6602.L_.set(Ta::<f32>::new(48.0));;
        J_6602.p_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0]));;
        n_6604 = 0;;
        'l1: while (n_6604 < 12) {
            if (S_6600.w_.r().get(n_6604) > 0.002) {
                i_6603 = 0;;
                'l2: while (i_6603 < 48) {
                    { let t0 = J_6602.L_.get(); let t1 = i_6603; let t2 = t0.get(t1); let t3 = (t2 + (self.g_LB0_6466.at(n_6604).get(i_6603) * S_6600.w_.r().get(n_6604))); t0.set(t1, t3);  };
                    i_6603 = i_6603 + 1;
                }
                i_2_9302 = 0;;
                'l3: while (i_2_9302 < 5) {
                    { let t4 = J_6602.p_.get(); let t5 = i_2_9302; let t6 = t4.get(t5); let t7 = (t6 + (vg(&self.g_CP_6467.at(n_6604), i_2_9302) * S_6600.w_.r().get(n_6604))); t4.set(t5, t7);  };
                    i_2_9302 = i_2_9302 + 1;
                }
            }
            n_6604 = n_6604 + 1;
        }
        a_6605 = ((S_6600.w_.r().get(0) + (S_6600.w_.r().get(1) * 0.7)) + (S_6600.w_.r().get(7) * 0.4));;
        u_6606 = m::sin((k_6601.t_.get() * 0.13));
        l_6607 = m::sin(((k_6601.t_.get() * 0.083) + 1.0));
        i_4_9304 = 0;;
        'l4: while (i_4_9304 < 48) {
            n_2_9301 = self.f_clamp_2_0(((34.0 - J_6602.L_.r().get((i_4_9304 + 1))) / 24.0), 0, 1);;
            { let t8 = J_6602.L_.get(); let t9 = i_4_9304; let t10 = t8.get(t9); let t11 = (t10 + ((m::sin(((k_6601.t_.get() * 0.13) + (i_4_9304 as f64))) * 1.1) + (((a_6605 * n_2_9301) * l_6607) * 5.0))); t8.set(t9, t11);  };
            { let t12 = J_6602.L_.get(); let t13 = (i_4_9304 + 1); let t14 = t12.get(t13); let t15 = (t14 + ((m::sin(((k_6601.t_.get() * 0.19) + ((i_4_9304 as f64) * 1.7))) * 1.2) - (((a_6605 * n_2_9301) * u_6606) * 2.5))); t12.set(t13, t15);  };
            { let t16 = J_6602.L_.get(); let t17 = (i_4_9304 + 2); let t18 = t16.get(t17); let t19 = (t18 * (1.0 + (((a_6605 * (1.0 - n_2_9301)) * 0.12) * (-u_6606)))); t16.set(t17, t19);  };
            i_4_9304 = (i_4_9304 + 4);;
        }
        J_6602.cx_.set(84.0);;
        J_6602.up_.set(S_6600.d[2].get());;
        J_6602.lx_.set(k_6601.lx_.get());;
        J_6602.ly_.set(k_6601.ly_.get());;
    }

    fn f_n2_944(&self, x_6536: f64, y_6537: f64) -> f64 {
        let l_g_NV_6468 = self.g_NV_6468.sl();
        let mut i_6538: i64 = 0;
        let mut j_6539: i64 = 0;
        let mut f_6540: f64 = f64::NAN;
        let mut g_6541: f64 = f64::NAN;
        let mut a_6542: i64 = 0;
        let mut b_6543: i64 = 0;
        let mut c_6544: i64 = 0;
        let mut d_6545: i64 = 0;
        let mut p_6546: f64 = f64::NAN;
        let mut q_6547: f64 = f64::NAN;
        let mut f_2_9275: f64 = f64::NAN;
        let mut g_2_9276: f64 = f64::NAN;
        i_6538 = i64f(m::floor(x_6536));
        j_6539 = i64f(m::floor(y_6537));
        f_6540 = (x_6536 - (i_6538 as f64));
        g_6541 = (y_6537 - (j_6539 as f64));
        f_2_9275 = ((f_6540 * f_6540) * (3.0 - (2.0 * f_6540)));;
        g_2_9276 = ((g_6541 * g_6541) * (3.0 - (2.0 * g_6541)));;
        a_6542 = i32i(i32i((i32i(j_6539) & i32i(31))) << (5 & 31));
        b_6543 = i32i(i32i((i32i((j_6539 + 1)) & i32i(31))) << (5 & 31));
        c_6544 = (i32i(i_6538) & i32i(31));
        d_6545 = (i32i((i_6538 + 1)) & i32i(31));
        p_6546 = l_g_NV_6468.get((a_6542 + c_6544));
        q_6547 = l_g_NV_6468.get((b_6543 + c_6544));
        p_6546 = (p_6546 + ((l_g_NV_6468.get((a_6542 + d_6545)) - p_6546) * f_2_9275));;
        q_6547 = (q_6547 + ((l_g_NV_6468.get((b_6543 + d_6545)) - q_6547) * f_2_9275));;
        return (p_6546 + ((q_6547 - p_6546) * g_2_9276));
    }

    fn f_crow_945(&self, J_6548: &R<S21>, y_6549: f64) {
        let mut L_6550: Ta<f32> = <Ta<f32>>::u();
        let mut p_6551: Arr<f64> = <Arr<f64>>::u();
        let mut A_6552: f64 = f64::NAN;
        let mut sx_6553: f64 = f64::NAN;
        let mut x_6554: i64 = 0;
        let mut i_6555: i64 = 0;
        let mut o_6556: f64 = f64::NAN;
        let mut up_6557: f64 = f64::NAN;
        let mut H0_6558: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6559: Ta<f32> = <Ta<f32>>::u();
        let mut fb0_6560: f64 = f64::NAN;
        let mut u_6561: f64 = f64::NAN;
        let mut wa_6562: f64 = f64::NAN;
        let mut wb_6563: f64 = f64::NAN;
        let mut wc_6564: f64 = f64::NAN;
        let mut X_6565: f64 = f64::NAN;
        let mut Y_6566: f64 = f64::NAN;
        let mut d_6567: f64 = f64::NAN;
        let mut s_6568: f64 = f64::NAN;
        let mut a_6569: f64 = f64::NAN;
        let mut b_6570: f64 = f64::NAN;
        let mut q_6571: f64 = f64::NAN;
        let mut b1_6572: f64 = f64::NAN;
        let mut b2_6573: f64 = f64::NAN;
        let mut q_2_9288: f64 = f64::NAN;
        let mut b1_2_9290: f64 = f64::NAN;
        let mut b2_2_9292: f64 = f64::NAN;
        L_6550 = J_6548.L_.get();
        p_6551 = J_6548.p_.get();
        A_6552 = p_6551.get(0);
        sx_6553 = (1.0 / p_6551.get(1));
        o_6556 = (y_6549 * 128.0);
        up_6557 = J_6548.up_.get();
        H0_6558 = J_6548.h_.get();
        D0_6559 = J_6548.d_.get();
        fb0_6560 = p_6551.get(4);
        x_6554 = 0;;
        'l1: while (x_6554 < 128) {
            u_6561 = ((x_6554 as f64) * sx_6553);
            wa_6562 = (self.f_n2_944(((u_6561 * 0.12) + 3.0), ((y_6549 * 0.13) + (up_6557 * 0.5))) - 0.5);
            wb_6563 = (self.f_n2_944(((u_6561 * 0.12) + 40.0), (((y_6549 * 0.13) + 9.0) + (up_6557 * 0.5))) - 0.5);
            wc_6564 = (self.f_n2_944(((u_6561 * 0.34) + 11.0), ((y_6549 * 0.36) + up_6557)) - 0.5);
            X_6565 = ((x_6554 as f64) + ((((wa_6562 * 6.4) + (wc_6564 * 2.0)) * A_6552) * ((if (p_6551.get(1) > 2.0) { 2 } else { 1 }) as f64)));
            Y_6566 = (y_6549 + (((wb_6563 * 4.6) + (wc_6564 * 1.4)) * (0.35 + (0.65 * A_6552))));
            d_6567 = -9.0;
            s_6568 = 0.0;
            i_6555 = 0;;
            'l2: while (i_6555 < 48) {
                'c2: {
                    a_6569 = ((X_6565 - L_6550.get(i_6555)) / L_6550.get((i_6555 + 2)));
                    b_6570 = ((Y_6566 - L_6550.get((i_6555 + 1))) / L_6550.get((i_6555 + 3)));
                    q_6571 = ((a_6569 * a_6569) + (b_6570 * b_6570));
                    if (q_6571 > 2.2) {
                        break 'c2;
                    }
                    q_2_9288 = ((1.0 - m::sqrt(q_6571)) * m::min(L_6550.get((i_6555 + 2)), (L_6550.get((i_6555 + 3)) * 1.3)));;
                    if (q_2_9288 > d_6567) {
                        s_6568 = d_6567;;
                        d_6567 = q_2_9288;;
                    } else {
                        if (q_2_9288 > s_6568) {
                            s_6568 = q_2_9288;;
                        }
                    }
                }
                i_6555 = (i_6555 + 4);;
            }
            if ((s_6568 > 0.0) && (d_6567 > 0.0)) {
                d_6567 = (d_6567 + (m::min(d_6567, s_6568) * 0.25));;
            }
            if (y_6549 > fb0_6560) {
                d_6567 = (d_6567 - ((y_6549 - fb0_6560) * 2.0));;
            }
            b1_6572 = (self.f_n2_944((((u_6561 * 0.2) + 21.0) + (wc_6564 * 0.5)), ((y_6549 * 0.21) + (up_6557 * 0.9))) - 0.5);
            b2_6573 = (self.f_n2_944(((u_6561 * 0.4) + 5.0), ((y_6549 * 0.42) + (up_6557 * 1.6))) - 0.5);
            b1_2_9290 = m::sqrt((((b1_6572 * b1_6572) * 4.0) + 0.02));;
            b2_2_9292 = m::sqrt((((b2_6573 * b2_6573) * 4.0) + 0.03));;
            D0_6559.setf((o_6556 + (x_6554 as f64)), (d_6567 + ((((b1_2_9290 * 2.8) + (b2_2_9292 * 1.5)) - 1.5) * A_6552)));;
            H0_6558.setf((o_6556 + (x_6554 as f64)), m::sqrt((m::max(0.0, d_6567) * 16.0)));;
            x_6554 = x_6554 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ctone_946(&self, J_6574: &R<S21>, y_6575: f64) {
        let mut o_6576: f64 = f64::NAN;
        let mut x_6577: i64 = 0;
        let mut H0_6578: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6579: Ta<f32> = <Ta<f32>>::u();
        let mut p_6580: Arr<f64> = <Arr<f64>>::u();
        let mut A_6581: f64 = f64::NAN;
        let mut V_6582: Ta<f32> = <Ta<f32>>::u();
        let mut M_6583: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6584: f64 = f64::NAN;
        let mut ly_6585: f64 = f64::NAN;
        let mut u_6586: f64 = f64::NAN;
        let mut dn_6587: f64 = f64::NAN;
        let mut sx_6588: f64 = f64::NAN;
        let mut up_6589: f64 = f64::NAN;
        let mut side_6590: f64 = f64::NAN;
        let mut wn_6591: f64 = f64::NAN;
        let mut ed_6592: f64 = f64::NAN;
        let mut base_6593: f64 = f64::NAN;
        let mut j_6594: f64 = f64::NAN;
        let mut l_6595: i64 = 0;
        let mut r_6596: i64 = 0;
        let mut gx_6597: f64 = f64::NAN;
        let mut gy_6598: f64 = f64::NAN;
        let mut t_6599: f64 = f64::NAN;
        let mut t_2_9299: f64 = f64::NAN;
        o_6576 = (y_6575 * 128.0);
        H0_6578 = J_6574.h_.get();
        D0_6579 = J_6574.d_.get();
        p_6580 = J_6574.p_.get();
        A_6581 = p_6580.get(0);
        V_6582 = J_6574.v_.get();
        M_6583 = J_6574.a_.get();
        lx_6584 = J_6574.lx_.get();
        ly_6585 = J_6574.ly_.get();
        u_6586 = (if (y_6575 > 2.0) { ((128 * 3) as f64) } else { (y_6575 * 128.0) });
        dn_6587 = (if (y_6575 < ((44 - 3) as f64)) { ((128 * 3) as f64) } else { ((((44 - 1) as f64) - y_6575) * 128.0) });
        sx_6588 = (1.0 / p_6580.get(1));
        up_6589 = J_6574.up_.get();
        side_6590 = (lx_6584 * (0.004 + (0.0125 * A_6581)));
        wn_6591 = (0.2 + (0.06 * A_6581));
        ed_6592 = (p_6580.get(2) * (1.0 + (A_6581 * 1.6)));
        base_6593 = (0.56 + (((0.5 - (y_6575 / m::min(46.0, p_6580.get(4)))) * p_6580.get(3)) * 0.62));
        x_6577 = 0;;
        'l1: while (x_6577 < 128) {
            j_6594 = (o_6576 + (x_6577 as f64));
            l_6595 = (if (x_6577 > 2) { 3 } else { x_6577 });
            r_6596 = (if (x_6577 < (128 - 3)) { 3 } else { ((128 - 1) - x_6577) });
            gx_6597 = ((H0_6578.getf((j_6594 + (r_6596 as f64))) - H0_6578.getf((j_6594 - (l_6595 as f64)))) * 0.1);
            gy_6598 = ((H0_6578.getf((j_6594 + dn_6587)) - H0_6578.getf((j_6594 - u_6586))) * 0.1);
            t_6599 = ((gx_6597 * (-lx_6584)) + (gy_6598 * (-ly_6585)));
            t_2_9299 = (t_6599 / m::sqrt(((1.0 + (gx_6597 * gx_6597)) + (gy_6598 * gy_6598))));;
            { let t0 = j_6594; let t1 = self.f_clamp_2_3(((((base_6593 + (t_2_9299 * 0.29)) + ((((x_6577 as f64) - J_6574.cx_.get()) + (((y_6575 - 24.0) * 0.5) * ((if (lx_6584 < 0.0) { 1 } else { (-1) }) as f64))) * side_6590)) + ((self.f_n2_944(((((x_6577 as f64) * sx_6588) * 0.13) + 50.0), ((y_6575 * 0.16) + (up_6589 * 0.7))) - 0.5) * wn_6591)) + (((self.f_n2_944(((((x_6577 as f64) * sx_6588) * 0.34) + 20.0), ((y_6575 * 0.36) + (up_6589 * 1.4))) - 0.5) * wn_6591) * 0.35)), 0, 0.999); V_6582.setf(t0, t1); };
            { let t2 = j_6594; let t3 = self.f_clamp_2_0(((D0_6579.getf(j_6594) * ed_6592) + 0.4), 0, 1); M_6583.setf(t2, t3); };
            x_6577 = x_6577 + 1;
        }
    }

    fn f_cfield_949(&self, S_6608: &R<S8>, k_6609: &R<S12>) {
        let mut y_6610: i64 = 0;
        let mut m_6611: f64 = f64::NAN;
        let mut a_6612: R<S21> = <R<S21>>::u();
        let mut y_2_9305: i64 = 0;
        m_6611 = (if (S_6608.d[1].get() < 9.0) { 8.0 } else { (if (S_6608.d[1].get() < 22.0) { 6.0 } else { 4.4 }) });
        if !S_6608.A_.get().some() {
            {  let t0 = self.f_cinit_947(); S_6608.A_.set(t0); };
            {  let t1 = self.f_cinit_947(); S_6608.B_.set(t1); };
            {  let t2 = self.f_cinit_947(); S_6608.N_.set(t2); };
            (Arr::<R<S21>>::of(vec![S_6608.A_.get(), S_6608.B_.get()])).for_each(|b0_: R<S21>, b1_: i64| { let mut J_6613: R<S21> = b0_; let mut i_6614: i64 = b1_;         if (i_6614 != 0) {
            {  let t3 = S_6608.d[2].get(); let t4 = (t3 + 0.04); S_6608.d[2].set(t4);  };
        }
        self.f_cset_948(&S_6608, &k_6609, &J_6613);
        y_6610 = 0;;
        'l1: while (y_6610 < 44) {
            self.f_crow_945(&J_6613, (y_6610 as f64));
            y_6610 = y_6610 + 1;
        }
        y_2_9305 = 0;;
        'l2: while (y_2_9305 < 44) {
            self.f_ctone_946(&J_6613, (y_2_9305 as f64));
            y_2_9305 = y_2_9305 + 1;
        }
 });
            self.f_cset_948(&S_6608, &k_6609, &S_6608.N_.get());
            S_6608.d[42].set(0.0);;
            S_6608.d[43].set(0.0);;
        }
        {  let t5 = S_6608.d[43].get(); let t6 = (t5 + m_6611); S_6608.d[43].set(t6);  };
        'l3: while ((S_6608.d[42].get() < S_6608.d[43].get()) && (S_6608.d[42].get() < ((44 + 1) as f64))) {
            if (S_6608.d[42].get() < 44.0) {
                self.f_crow_945(&S_6608.N_.get(), S_6608.d[42].get());
            }
            if (S_6608.d[42].get() > 1.0) {
                self.f_ctone_946(&S_6608.N_.get(), (S_6608.d[42].get() - 2.0));
            }
            if (S_6608.d[42].get() == 44.0) {
                self.f_ctone_946(&S_6608.N_.get(), ((44 - 1) as f64));
            }
            {  let t7 = S_6608.d[42].get(); let n_ = t7 + 1.0; S_6608.d[42].set(n_);  };
        }
        if (S_6608.d[43].get() >= ((44 + 3) as f64)) {
            a_6612 = S_6608.A_.get();
            S_6608.A_.set(S_6608.B_.get());;
            S_6608.B_.set(S_6608.N_.get());;
            S_6608.N_.set(a_6612.clone());;
            S_6608.d[42].set(0.0);;
            S_6608.d[43].set(0.0);;
            self.f_cset_948(&S_6608, &k_6609, &S_6608.N_.get());
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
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

    fn f_px_616_0(&self, x_4139: f64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_px_616_2(&self, x_4139: f64, y_4140: f64, q_4141: [f64; 3], a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141;
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0.0) && (y_4140 >= 0.0)) && (x_4139 < 128.0)) && (y_4140 < 64.0)) {
            return;
        }
        i_4143 = ((((i32f(y_4140) | i32i(0)) * 128) + (i32f(x_4139) | i32i(0))) * 3);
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

    fn f_stars_978(&self, k_6951: &R<S12>, S_6952: &R<S8>, v_6953: f64) {
        let mut i_6954: i64 = 0;
        let mut a_6955: f64 = f64::NAN;
        let mut r_6956: f64 = f64::NAN;
        let mut x_6957: f64 = f64::NAN;
        let mut y_6958: f64 = f64::NAN;
        let mut b_6959: f64 = f64::NAN;
        let mut q_6960: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9467: i64 = 0;
        let mut b_3_9473: f64 = f64::NAN;
        q_6960 = self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0]));
        if (v_6953 < 0.03) {
            return;
        }
        i_6954 = 0;;
        'l1: while (i_6954 < 230) {
            'c1: {
                r_6956 = (6.0 + (m::sqrt(self.f_hsh_84_0(((i_6954 as f64) * 2.9))) * 116.0));;
                a_6955 = ((self.f_hsh_84_0(((i_6954 as f64) * 5.3)) * 6.283185307179586) + S_6952.d[23].get());;
                x_6957 = (26.0 + (m::cos(a_6955) * r_6956));;
                y_6958 = (6.0 + (m::sin(a_6955) * r_6956));;
                if ((((x_6957 < 0.0) || (x_6957 > 127.0)) || (y_6958 < 0.0)) || (y_6958 > 36.0)) {
                    break 'c1;
                }
                b_6959 = (if ((i_6954 % 7) == 0) { 1.0 } else { (0.42 + (self.f_hsh_84_1(i_6954) * 0.4)) });;
                self.f_px_616_0(x_6957, y_6958, &q_6960, (b_6959 * v_6953));
                if ((i_6954 % 21) == 0) {
                    self.f_px_616_0((x_6957 + 1.0), y_6958, &q_6960, (0.4 * v_6953));
                    self.f_px_616_0(x_6957, (y_6958 + 1.0), &q_6960, (0.4 * v_6953));
                }
            }
            i_6954 = i_6954 + 1;
        }
        self.f_px_616_1(26, 6, [255.0, 255.0, 255.0], v_6953);
        b_3_9473 = ((k_6951.t_.get() % 17.0) / 0.9);;
        if (b_3_9473 < 1.0) {
            i_2_9467 = 0;;
            'l2: while (i_2_9467 < 10) {
                self.f_px_616_2(((8.0 + (b_3_9473 * 46.0)) - ((i_2_9467 as f64) * 1.6)), ((19.0 + (b_3_9473 * 8.0)) - ((i_2_9467 as f64) * 0.28)), [255.0, 255.0, 255.0], ((v_6953 * (1.0 - ((i_2_9467 as f64) / 10.0))) * m::sin((b_3_9473 * 3.141592653589793))));
                i_2_9467 = i_2_9467 + 1;
            }
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_halo_621_0(&self, cx_4174: i64, cy_4175: i64, r_4176: i64, q_4177: &Arr<f64>, a_4178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4174 = cx_4174;
        let mut cy_4175 = cy_4175;
        let mut i_4179: i64 = 0;
        let mut j_4180: i64 = 0;
        let mut rr_4181: i64 = 0;
        let mut v_4182: i64 = 0;
        let mut n_4183: i64 = 0;
        let mut f_4184: f64 = f64::NAN;
        let mut q_2_8503: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8505: f64 = f64::NAN;
        rr_4181 = (r_4176 * r_4176);
        q_2_8503 = self.f_C_1(&q_4177);;
        cx_4174 = (i32i(cx_4174) | i32i(0));;
        cy_4175 = (i32i(cy_4175) | i32i(0));;
        j_4180 = (-r_4176).max((-cy_4175));;
        'l1: while ((j_4180 <= r_4176) && ((cy_4175 + j_4180) < 64)) {
            i_4179 = (-r_4176).max((-cx_4174));;
            'l2: while ((i_4179 <= r_4176) && ((cx_4174 + i_4179) < 128)) {
                'c2: {
                    v_4182 = ((i_4179 * i_4179) + (j_4180 * j_4180));;
                    if (v_4182 >= rr_4181) {
                        break 'c2;
                    }
                    v_2_8505 = (1.0 - (m::sqrt((v_4182 as f64)) / (r_4176 as f64)));;
                    v_2_8505 = (v_2_8505 * ((a_4178 * (0.5 + (0.5 * v_2_8505))) * 1.5));;
                    n_4183 = (((((cy_4175 + j_4180) * 128) + cx_4174) + i_4179) * 3);
                    f_4184 = (1.0 / 255.0);
                    { let t0 = n_4183; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4183)) as f64) * q_2_8503.get(0)) * f_4184) * v_2_8505)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4183 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4183 + 1))) as f64) * q_2_8503.get(1)) * f_4184) * v_2_8505)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4183 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4183 + 2))) as f64) * q_2_8503.get(2)) * f_4184) * v_2_8505)); l_g_fb_5.set(t6, t8);  };
                }
                i_4179 = i_4179 + 1;
            }
            j_4180 = j_4180 + 1;
        }
    }

    fn f_px_616_3(&self, x_4139: i64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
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
        let mut q_2_8501: Arr<f64> = <Arr<f64>>::u();
        rr_4171 = (((r_4168 * r_4168) as f64) + ((r_4168 as f64) * 0.6));
        q_2_8501 = self.f_C_1(&q_4169);;
        j_4173 = (-r_4168);;
        'l1: while (j_4173 <= r_4168) {
            i_4172 = (-r_4168);;
            'l2: while (i_4172 <= r_4168) {
                if ((((i_4172 * i_4172) + (j_4173 * j_4173)) as f64) <= rr_4171) {
                    self.f_px_616_3((cx_4166 + i_4172), (cy_4167 + j_4173), &q_2_8501, a_4170);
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
        let mut q_2_8499: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8499 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_3(i_4150, j_4151, &q_2_8499, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S13>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8409: f64 = f64::NAN;
        let mut u_4_8411: f64 = f64::NAN;
        let mut n_2_8413: i64 = 0;
        let mut n_3_8414: i64 = 0;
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
                n_2_8413 = 0;;
                'l3: while (n_2_8413 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8413), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8413) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8413) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8413) * hw_3877[2])));;
                    n_2_8413 = n_2_8413 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8409 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8409)) + (self.f_lum_601(&b_3886) * u_2_8409)));;
                    n_3_8414 = 0;;
                    'l4: while (n_3_8414 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8414) * (1.0 - u_2_8409)) + (b_3886.get(n_3_8414) * u_2_8409)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8414); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8414))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8414 = n_3_8414 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8411 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8411)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8411)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8411)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S13>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S23> = <R<S23>>::u();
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
        let mut q_2_8396: f64 = f64::NAN;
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
                    q_2_8396 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8396) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8396 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8396 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8396 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8396) * a_3862) + (H_3849.getf((q_2_8396 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8396 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8396 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8396) * a_3862) + (U_3850.getf((q_2_8396 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8396 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8396 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S13>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S13>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S23> = <R<S23>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S13>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S13>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S23> = <R<S23>>::u();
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
        let mut lean_2_8432: f64 = f64::NAN;
        let mut run_2_8433: i64 = 0;
        let mut x_3_8435: i64 = 0;
        let mut k_3_8437: i64 = 0;
        let mut k_4_8438: f64 = f64::NAN;
        let mut k_5_8439: i64 = 0;
        let mut k_6_8440: i64 = 0;
        let mut k_7_8441: i64 = 0;
        let mut y0_3_8443: f64 = f64::NAN;
        let mut g_3_8445: f64 = f64::NAN;
        let mut n_3_8447: f64 = f64::NAN;
        let mut y_3_8450: f64 = f64::NAN;
        let mut y_4_8451: i64 = 0;
        let mut v_3_8453: f64 = f64::NAN;
        let mut v_4_8454: f64 = f64::NAN;
        let mut xx_2_8455: f64 = f64::NAN;
        let mut d_2_8456: i64 = 0;
        let mut i_3_8458: i64 = 0;
        let mut bn_3_8460: i64 = 0;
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
        x_3_8435 = best_3939;;
        k_3_8437 = (x_3_8435 - X_3915);;
        y0_3_8443 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8437) as f64));;
        g_3_8445 = self.f_gnd_603_0(&f_3914, x_3_8435);;
        f_3914.bx_.set((x_3_8435 as f64));;
        f_3914.by_.set(y0_3_8443);;
        n_3_8447 = (g_3_8445 - y0_3_8443);;
        lean_2_8432 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8453 = 0.0;;
        run_2_8433 = 0;;
        xx_3941 = (x_3_8435 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8450 = (y0_3_8443 - 3.0);;
        'l3: while (y_3_8450 < g_3_8445) {
            if ({ let o_ = run_2_8433; run_2_8433 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8435 as f64))) > (3.0 + (n_3_8447 * 0.2))) { (if (xx_3941 > (x_3_8435 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8438 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8453 = (((d_3928 as f64) * (if (k_4_8438 < 0.3) { 0.2 } else { (if (k_4_8438 < 0.65) { 0.5 } else { (if (k_4_8438 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8432);;
                run_2_8433 = (if ((v_3_8453 * v_3_8453) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8453), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8439 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8450, (if (y_3_8450 < y0_3_8443) { (0.35 + (0.2 * ((y_3_8450 - y0_3_8443) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8439 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8439 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8439) {
                    self.f_put_606(bn_3932, y_3_8450, (if (y_3_8450 < y0_3_8443) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8439 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8450, v_3_8453]);
            y_3_8450 = y_3_8450 + 1.0;
        }
        bn_3_8460 = (if (n_3_8447 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8458 = 0;;
        'l5: while (i_3_8458 < bn_3_8460) {
            'c5: {
                k_6_8440 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8458 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8460 as f64))) * n_3_8447))));;
                if (k_6_8440 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8440)[0];;
                by_3934 = S_3937.at(k_6_8440)[1];;
                d_2_8456 = (if ((i_3_8458 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8456 = (-d_2_8456);;
                }
                len_3935 = m::min(((g_3_8445 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8447)))) as f64));;
                v_4_8454 = ((d_2_8456 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8455 = (bx_3933 + (d_2_8456 as f64));;
                y_4_8451 = 1;;
                'l6: while ((y_4_8451 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8455)), (by_3934 + (y_4_8451 as f64)), (0.72 - ((0.5 * (y_4_8451 as f64)) / len_3935)), &f_3914);
                    k_7_8441 = i64f(m::round(xx_2_8455));;
                    xx_2_8455 = (xx_2_8455 + (v_4_8454 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8455)) - k_7_8441)).abs() > 1) && ((y_4_8451 as f64) < len_3935)) {
                        self.f_put_606((k_7_8441 + d_2_8456), (by_3934 + (y_4_8451 as f64)), (0.66 - ((0.5 * (y_4_8451 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8451 = y_4_8451 + 1;
                }
            }
            i_3_8458 = i_3_8458 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S13>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7153: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7153 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7153; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7153) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7153 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7153 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7153 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7153 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S13>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8468: f64 = f64::NAN;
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
                    q_2_8468 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8468)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8468)), (hb_3965 + ((246.0 - hb_3965) * q_2_8468)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S13>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S23> = <R<S23>>::u();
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
        let mut E_4005: R<S24> = <R<S24>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8470: f64 = f64::NAN;
        let mut R_2_8471: f64 = f64::NAN;
        let mut x_3_8474: f64 = f64::NAN;
        let mut x_4_8475: f64 = f64::NAN;
        let mut v_3_8477: f64 = f64::NAN;
        let mut v_4_8478: f64 = f64::NAN;
        let mut v_5_8479: f64 = f64::NAN;
        let mut v_6_8480: f64 = f64::NAN;
        let mut v_7_8481: f64 = f64::NAN;
        let mut v_8_8482: f64 = f64::NAN;
        let mut y_3_8484: f64 = f64::NAN;
        let mut y_4_8485: f64 = f64::NAN;
        let mut E_2_8487: R<S24> = <R<S24>>::u();
        let mut q_2_8488: f64 = f64::NAN;
        let mut p_3_8490: f64 = f64::NAN;
        let mut j_3_8493: f64 = f64::NAN;
        let mut i_3_8497: f64 = f64::NAN;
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
            R_2_8471 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8477 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8471);;
                if (v_3_8477 > 0.0) {
                    v_3_8477 = (v_3_8477 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8477) * v_3_8477)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8484 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8484 < h_3985) && ((y_3_8484 + Y_3987) < f_3974.y1_.get())) && ((y_3_8484 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8484 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8474 = xa_4000;;
            'l4: while (x_3_8474 < xb_4001) {
                'c4: {
                    e_2_8470 = 0.0;;
                    if ((x_3_8474 < 0.0) || (x_3_8474 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8474 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8474 < 0.0) { (((y_3_8484 * L_4006) - 1.0) - x_3_8474) } else { (((y_3_8484 * M_4007) + x_3_8474) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8470 = E_4005.m_.r().getf((if (x_3_8474 < 0.0) { (-1.0 - x_3_8474) } else { (x_3_8474 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8484 * w_3984) + x_3_8474);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8474 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8474));;
                            } else {
                                if (x_3_8474 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8474 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8484 + Y_3987) * bw_3976) + x_3_8474) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8478 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8470 != 0.0) {
                        v_4_8478 = (v_4_8478 + ((E_4005.v_.r().getf(q_3997) - v_4_8478) * e_2_8470));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8474 + 50.0)) * m_3982.gy_.r().getf(y_3_8484));;
                        v_4_8478 = (v_4_8478 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8478))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8479 = ((((i64f(m::floor(((v_4_8478 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8479 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8479 = 7.99;;
                        }
                        k_3996 = (v_5_8479 - ((i32f(v_5_8479) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8479) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8478) | i32i(0));;
                        v_4_8478 = (v_4_8478 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8478 } else { (if (v_4_8478 > 0.68) { ((v_4_8478 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8480 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8480 = (v_6_8480 + ((hz_4010.get(0) - v_6_8480) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8480 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8481 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8481 = (v_7_8481 + ((hz_4010.get(1) - v_7_8481) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8481 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8482 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8482 = (v_8_8482 + ((hz_4010.get(2) - v_8_8482) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8482 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8474 = x_3_8474 + 1.0;
            }
            y_3_8484 = y_3_8484 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8485 = f_3974.y0_.get();;
            'l5: while (y_4_8485 < Y_3987) {
                x_4_8475 = f_3974.x0_.get();;
                'l6: while (x_4_8475 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8490 = (x_4_8475 - (X_3986 as f64));;
                        if ((p_3_8490 < (-L_4006)) || (p_3_8490 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8490 < 0.0) || (p_3_8490 >= w_3984)) {
                            E_2_8487 = m_3982.en_.r().get((if (p_3_8490 < 0.0) { 0 } else { 1 }));;
                            q_2_8488 = (if (p_3_8490 < 0.0) { (-1.0 - p_3_8490) } else { (p_3_8490 - w_3984) });;
                            if ((E_2_8487.k_.r().getf(q_2_8488) * m_3982.a_.r().get(E_2_8487.p_.r().getif(q_2_8488))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8490) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8493 = (((y_4_8485 * bw_3976) + x_4_8475) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8493 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8497 = (((Y_3987 * bw_3976) + x_4_8475) * 3.0);;
                        buf_3975.setif(j_3_8493, buf_3975.getif(i_3_8497));;
                        buf_3975.setif((j_3_8493 + 1.0), buf_3975.getif((i_3_8497 + 1.0)));;
                        buf_3975.setif((j_3_8493 + 2.0), buf_3975.getif((i_3_8497 + 2.0)));;
                    }
                    x_4_8475 = x_4_8475 + 1.0;
                }
                y_4_8485 = y_4_8485 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_flat5_982(&self, Q_6968: &Arr<Arr<f64>>, k_6969: &R<S12>) -> Arr<Arr<f64>> {
        let mut a_6970: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut o_6971: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6972: i64 = 0;
        a_6970 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_6968.get(3), &Q_6968.get(4), 0.25), self.f_mix_615(&Q_6968.get(4), &Q_6968.get(3), 0.1), self.f_mix_615(&Q_6968.get(4), &Q_6968.get(5), 0.52), Q_6968.get(5), self.f_mix_615(&Q_6968.get(5), &Q_6968.get(6), (0.8 - (0.25 * (if k_6969.clone().some() { k_6969.dw_.get() } else { 1.0 }))))]);
        o_6971 = Arr::<Arr<f64>>::of(vec![]);
        i_6972 = 0;;
        'l1: while (i_6972 < 16) {
            let _ = o_6971.push(a_6970.get((if (i_6972 < 4) { 0 } else { (if (i_6972 < 7) { 1 } else { (if (i_6972 < 9) { 2 } else { (if (i_6972 < 12) { 3 } else { 4 }) }) }) })));
            i_6972 = i_6972 + 1;
        }
        return o_6971.clone();
    }

    fn f_cshade_951(&self, S_6615: &R<S8>, R_6616: &Arr<Arr<f64>>, lf_6617: f64, g_6618: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6619: f64 = f64::NAN;
        let mut a_6620: R<S21> = <R<S21>>::u();
        let mut b_6621: R<S21> = <R<S21>>::u();
        let mut av_6622: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6623: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6624: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6625: Ta<f32> = <Ta<f32>>::u();
        let mut i_6626: i64 = 0;
        let mut j_6627: i64 = 0;
        let mut m_6628: i64 = 0;
        let mut v_6629: f64 = f64::NAN;
        let mut z_6630: f64 = f64::NAN;
        let mut q_6631: Arr<f64> = <Arr<f64>>::u();
        let mut h_6632: f64 = f64::NAN;
        let mut dx_6633: f64 = f64::NAN;
        let mut dy_6634: f64 = f64::NAN;
        let mut a0_6635: f64 = f64::NAN;
        let mut a1_6636: f64 = f64::NAN;
        let mut a2_6637: f64 = f64::NAN;
        let mut fl_6638: bool = false;
        let mut lx_6639: f64 = f64::NAN;
        let mut ly_6640: f64 = f64::NAN;
        let mut off_6641: i64 = 0;
        let mut h_2_9317: f64 = f64::NAN;
        f_6619 = m::min(1.0, (S_6615.d[43].get() / ((44 + 3) as f64)));
        a_6620 = S_6615.A_.get();
        b_6621 = S_6615.B_.get();
        av_6622 = a_6620.v_.get();
        bv_6623 = b_6621.v_.get();
        aa_6624 = a_6620.a_.get();
        ba_6625 = b_6621.a_.get();
        j_6627 = 0;
        fl_6638 = (lf_6617 > 0.01);
        lx_6639 = S_6615.d[27].get();
        ly_6640 = S_6615.d[28].get();
        off_6641 = (i32f(S_6615.d[40].get()) | i32i(0));
        i_6626 = 0;;
        'l1: while (i_6626 < 5632) {
            'c1: {
                m_6628 = (i_6626 - off_6641);;
                if ((off_6641 != 0) && ((((i32i(i_6626) & i32i(127)) - off_6641) < 0) || (((i32i(i_6626) & i32i(127)) - off_6641) > 127))) {
                    break 'c1;
                }
                v_6629 = (aa_6624.get(m_6628) + ((ba_6625.get(m_6628) - aa_6624.get(m_6628)) * f_6619));;
                if (v_6629 < 0.03) {
                    break 'c1;
                }
                z_6630 = (av_6622.get(m_6628) + ((bv_6623.get(m_6628) - av_6622.get(m_6628)) * f_6619));;
                q_6631 = R_6616.get((i32f((z_6630 * 16.0)) | i32i(0)));;
                a0_6635 = q_6631.get(0);;
                a1_6636 = q_6631.get(1);;
                a2_6637 = q_6631.get(2);;
                if fl_6638 {
                    dx_6633 = (((i32i(i_6626) & i32i(127)) as f64) - lx_6639);;
                    dy_6634 = (((i32i(i_6626) >> (7 & 31)) as f64) - ly_6640);;
                    h_6632 = (1.0 - (((dx_6633 * dx_6633) + ((dy_6634 * dy_6634) * 1.6)) / 900.0));;
                    if (h_6632 > 0.0) {
                        h_2_9317 = (((h_6632 * h_6632) * lf_6617) * (0.4 + (0.9 * z_6630)));;
                        if (h_2_9317 > 0.9) {
                            h_2_9317 = 0.9;;
                        }
                        a0_6635 = (a0_6635 + ((g_6618.get(0) - a0_6635) * h_2_9317));;
                        a1_6636 = (a1_6636 + ((g_6618.get(1) - a1_6636) * h_2_9317));;
                        a2_6637 = (a2_6637 + ((g_6618.get(2) - a2_6637) * h_2_9317));;
                    }
                }
                { let t0 = j_6627; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6635 - (l_g_fb_5.geti(j_6627) as f64)) * v_6629)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6627 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6636 - (l_g_fb_5.geti((j_6627 + 1)) as f64)) * v_6629)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6627 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6637 - (l_g_fb_5.geti((j_6627 + 2)) as f64)) * v_6629)); l_g_fb_5.set(t6, t8);  };
            }
            i_6626 = i_6626 + 1; j_6627 = (j_6627 + 3);;
        }
    }

    fn f_bk_623(&self, id_4194: Sym, fn_4195: u16) -> R<S25> {
        return { let t0 = self.g_BK_4023.get((id_4194.0 as f64)); if t0.some() { t0 } else { { let t1 = id_4194; let t2 = self.call4(fn_4195); self.g_BK_4023.set((t1.0 as f64), t2.clone()); t2 } } };
    }

    fn f_sail_979(&self) -> R<S25> {
        return self.f_bk_623(Sym(149), 980);
    }

    fn f_heavens_983(&self, k_6973: &R<S12>, S_6974: &R<S8>, Q_6975: &Arr<Arr<f64>>, lf_6976: f64, gq_6977: &Arr<f64>) {
        let mut w_6978: Ta<f64> = <Ta<f64>>::u();
        let mut x_6979: i64 = 0;
        let mut y_6980: i64 = 0;
        let mut q_6981: Arr<f64> = <Arr<f64>>::u();
        let mut v_6982: f64 = f64::NAN;
        let mut bow_6983: f64 = f64::NAN;
        let mut sc_6984: R<S25> = <R<S25>>::u();
        let mut X_6985: i64 = 0;
        let mut i_6986: i64 = 0;
        let mut da_6987: f64 = f64::NAN;
        let mut SR_6988: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sv_6989: Ta<f32> = <Ta<f32>>::u();
        let mut RQ_6990: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_6991: f64 = f64::NAN;
        let mut y_2_9474: i64 = 0;
        let mut y_3_9475: i64 = 0;
        let mut y_4_9476: i64 = 0;
        let mut v_2_9477: f64 = f64::NAN;
        let mut v_3_9478: f64 = f64::NAN;
        let mut v_4_9479: f64 = f64::NAN;
        let mut v_5_9480: f64 = f64::NAN;
        let mut x_3_9483: i64 = 0;
        let mut x_4_9484: i64 = 0;
        w_6978 = S_6974.w_.get();
        bow_6983 = (self.f_smooth01_150_2(S_6974.d[33].get(), 0, 1) * self.f_clamp_2_0((1.0 - (k_6973.nW_.get() * 4.0)), 0, 1));
        y_6980 = 0;;
        'l1: while (y_6980 < 44) {
            self.f_row_645(y_6980, &self.f_g3_646(&Arr::<Arr<f64>>::of(vec![Q_6975.get(0), Q_6975.get(1), Q_6975.get(2)]), ((y_6980 as f64) / 42.0)));
            y_6980 = y_6980 + 1;
        }
        if (k_6973.nW_.get() > 0.02) {
            self.f_stars_978(&k_6973, &S_6974, ((((((w_6978.get(0) + w_6978.get(1)) + w_6978.get(2)) + (w_6978.get(7) * 0.7)) + (w_6978.get(10) * 0.6)) + (w_6978.get(9) * 0.3)) * k_6973.nW_.get()));
        }
        v_6982 = ((k_6973.k1_.get() + ((w_6978.get(4) * 0.7) * k_6973.uW_.get())) * (1.0 - bow_6983));;
        v_6982 = (v_6982 * (1.0 - self.f_smooth01_150_3(w_6978.get(10), 0, 0.5)));;
        if (v_6982 > 0.02) {
            q_6981 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_6975.get(6), 0.3);;
            self.f_halo_621_0(11, 34, 48, &q_6981, (0.42 * v_6982));
            self.f_halo_621_0(11, 34, 18, &q_6981, (0.6 * v_6982));
            v_2_9477 = ((k_6973.uW_.get() * (((((w_6978.get(0) + w_6978.get(1)) + w_6978.get(2)) + w_6978.get(7)) + w_6978.get(10)) + (w_6978.get(4) * 0.7))) * (1.0 - bow_6983));;
            self.f_disc_620(11, i64f(m::round((33.0 + (14.0 * k_6973.nW_.get())))), 5, &Arr::of(vec![255.0, 242.0, 192.0]), m::min(1.0, (v_2_9477 * 1.4)));
        }
        v_3_9478 = (w_6978.get(4) * k_6973.dw_.get());;
        if (v_3_9478 > 0.02) {
            self.f_halo_621_0(52, 24, 28, &Arr::of(vec![255.0, 244.0, 208.0]), (0.5 * v_3_9478));
            self.f_disc_620(52, 24, 5, &Arr::of(vec![255.0, 252.0, 238.0]), (0.75 * v_3_9478));
        }
        v_4_9479 = (((((((w_6978.get(0) + w_6978.get(1)) + w_6978.get(2)) + (w_6978.get(4) * 0.7)) + (w_6978.get(7) * 0.8)) + w_6978.get(10)) * k_6973.nW_.get()) * (1.0 - self.f_smooth01_150_3(w_6978.get(10), 0, 0.5)));;
        if (v_4_9479 > 0.02) {
            x_6979 = 118;;
            y_2_9474 = i64f(m::round((15.0 + (26.0 * (1.0 - k_6973.nW_.get())))));;
            self.f_halo_621_0(x_6979, y_2_9474, 28, &Arr::of(vec![140.0, 164.0, 232.0]), (0.5 * v_4_9479));
            if (w_6978.get(4) > 0.05) {
                self.f_halo_621_0(x_6979, y_2_9474, 44, &Arr::of(vec![168.0, 188.0, 232.0]), ((0.4 * w_6978.get(4)) * k_6973.nW_.get()));
            }
            self.f_disc_620(x_6979, y_2_9474, 4, &Arr::of(vec![251.0, 244.0, 220.0]), v_4_9479);
            self.f_rect_617_0((x_6979 - 2), (y_2_9474 - 1), 2, 2, &Arr::of(vec![216.0, 212.0, 204.0]), v_4_9479);
            self.f_px_616_1((x_6979 + 1), (y_2_9474 + 2), [216.0, 212.0, 204.0], v_4_9479);
        }
        if tr(S_6974.sfr_.r().on_.get()) {
            self.f_draw_610(&S_6974.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_6973.dw_.get(), k_6973.uW_.get(), k_6973.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_6975.get(0), Q_6975.get(1), Q_6975.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        self.f_cshade_951(&S_6974, &self.f_flat5_982(&Q_6975, &k_6973), lf_6976, &gq_6977);
        if (w_6978.get(1) > 0.03) {
            sc_6984 = self.f_sail_979();
            X_6985 = i64f(m::round(S_6974.d[11].get()));
            da_6987 = ((1.0 - w_6978.get(1)) * 1.3);
            SR_6988 = self.f_flat5_982(&Q_6975, &k_6973);
            sv_6989 = (if (k_6973.nW_.get() > 0.5) { sc_6984.ngt_.get() } else { (if (k_6973.uW_.get() > 0.5) { sc_6984.u_.get() } else { sc_6984.v_.get() }) });
            y_3_9475 = 0;;
            'l2: while (y_3_9475 < 24) {
                x_3_9483 = 0.max(X_6985);;
                'l3: while ((x_3_9483 < (X_6985 + 74)) && (x_3_9483 < 128)) {
                    i_6986 = (((y_3_9475 * 74) + x_3_9483) - X_6985);;
                    v_5_9480 = self.f_clamp_2_0((sc_6984.a_.r().get(i_6986) - da_6987), 0, 1);;
                    if (v_5_9480 > 0.03) {
                        self.f_px_616_3(x_3_9483, (y_3_9475 + 8), &SR_6988.get((i32f((sv_6989.get(i_6986) * 16.0)) | i32i(0))), v_5_9480);
                    }
                    x_3_9483 = x_3_9483 + 1;
                }
                y_3_9475 = y_3_9475 + 1;
            }
        }
        if (bow_6983 > 0.02) {
            RQ_6990 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) });
            y_4_9476 = 2;;
            'l4: while (y_4_9476 < 44) {
                x_4_9484 = 30;;
                'l5: while (x_4_9484 < 128) {
                    rd_6991 = m::sqrt(((((x_4_9484 - 96) * (x_4_9484 - 96)) + ((y_4_9476 - 66) * (y_4_9476 - 66))) as f64));
                    if ((rd_6991 < 60.0) && (rd_6991 >= 52.0)) {
                        self.f_px_616_3(x_4_9484, y_4_9476, &RQ_6990.get(5.min((i32f((((60.0 - rd_6991) / 8.0) * 6.0)) | i32i(0)))), ((0.6 * bow_6983) * m::min(m::min(1.0, ((60.0 - rd_6991) * 1.2)), ((rd_6991 - 51.4) * 1.2))));
                    }
                    x_4_9484 = x_4_9484 + 1;
                }
                y_4_9476 = y_4_9476 + 1;
            }
        }
    }

    fn f_keep_991(&self, B_7072: &Ta<f32>, h_7073: i64, back_7074: f64) {
        if tr(back_7074) {
            self.g_fb_5.put(&B_7072, 0.0);
        } else {
            B_7072.put(&(self.g_fb_5.slice(0.0, (((128 * h_7073) * 3) as f64))), f64::NAN);
        }
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7167: Arr<f64> = <Arr<f64>>::u();
        c_2_7167 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7167.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7167.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7167.get(2) * k_328))), 0, 255) as f64)]);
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

    fn f_two_961(&self, L_6687: &Arr<Arr<f64>>, m_6688: i64, a_6689: &Arr<f64>, b_6690: &Arr<f64>, c_6691: &Arr<f64>) {
        let mut i_6692: i64 = 0;
        let mut t_6693: f64 = f64::NAN;
        i_6692 = 0;;
        'l1: while (i_6692 < 8) {
            t_6693 = (((i_6692 as f64) / 7.0) * 2.0);;
            { let t0 = ((m_6688 * 8) + i_6692); let t1 = (if (t_6693 < 1.0) { self.f_mix_615(&a_6689, &b_6690, t_6693) } else { self.f_mix_615(&b_6690, &c_6691, (t_6693 - 1.0)) }); L_6687.set(t0, t1); };
            i_6692 = i_6692 + 1;
        }
    }

    fn f_lands_962(&self, k_6694: &R<S12>, S_6695: &R<S8>, Q_6696: &Arr<Arr<f64>>, SQ_6697: &Arr<Arr<f64>>) {
        let mut hz_6698: Arr<f64> = <Arr<f64>>::u();
        let mut G_6699: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut N_6700: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut gA_6701: Arr<f64> = <Arr<f64>>::u();
        let mut gB_6702: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6703: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6704: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6705: Arr<f64> = <Arr<f64>>::u();
        let mut s0_6706: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6707: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6708: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6709: Arr<f64> = <Arr<f64>>::u();
        let mut st_6710: Arr<f64> = <Arr<f64>>::u();
        let mut sm_6711: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6712: Arr<f64> = <Arr<f64>>::u();
        hz_6698 = Q_6696.get(2);
        G_6699 = S_6695.G_.get();
        N_6700 = S_6695.NL_.get();
        gA_6701 = Q_6696.get(8);
        gB_6702 = Q_6696.get(9);
        hi_6703 = Q_6696.get(10);
        wd_6704 = Q_6696.get(7);
        dk_6705 = self.f_mix_615(&gB_6702, &wd_6704, 0.4);
        s0_6706 = SQ_6697.get(2);
        s1_6707 = SQ_6697.get(1);
        s2_6708 = self.f_mix_615(&SQ_6697.get(1), &SQ_6697.get(3), 0.35);
        s3_6709 = self.f_mix_615(&SQ_6697.get(1), &SQ_6697.get(3), 0.75);
        st_6710 = self.f_nq_750(&k_6694, &Arr::of(vec![232.0, 220.0, 212.0]));
        sm_6711 = self.f_nq_750(&k_6694, &Arr::of(vec![184.0, 172.0, 188.0]));
        sd_6712 = self.f_nq_750(&k_6694, &Arr::of(vec![124.0, 116.0, 148.0]));
        self.f_two_961(&G_6699, 1, &self.f_mix_615(&wd_6704, &hz_6698, 0.62), &self.f_mix_615(&wd_6704, &hz_6698, 0.68), &self.f_mix_615(&wd_6704, &hz_6698, 0.78));
        self.f_two_961(&G_6699, 2, &self.f_mix_615(&self.f_mix_615(&wd_6704, &gB_6702, 0.3), &hz_6698, 0.32), &self.f_mix_615(&wd_6704, &hz_6698, 0.4), &self.f_mix_615(&wd_6704, &hz_6698, 0.55));
        self.f_two_961(&G_6699, 3, &self.f_mix_615(&hi_6703, &hz_6698, 0.2), &self.f_mix_615(&gA_6701, &hz_6698, 0.22), &self.f_mix_615(&self.f_mix_615(&gA_6701, &gB_6702, 0.6), &hz_6698, 0.15));
        self.f_two_961(&G_6699, 4, &self.f_mix_615(&hi_6703, &gA_6701, 0.35), &self.f_mix_615(&gA_6701, &gB_6702, 0.25), &self.f_mix_615(&gB_6702, &wd_6704, 0.2));
        self.f_two_961(&G_6699, 5, &self.f_mix_615(&hi_6703, &gA_6701, 0.55), &self.f_mix_615(&gA_6701, &gB_6702, 0.6), &self.f_mix_615(&gB_6702, &dk_6705, 0.4));
        self.f_two_961(&G_6699, 6, &hi_6703, &self.f_mix_615(&gA_6701, &gB_6702, 0.45), &self.f_mix_615(&gB_6702, &dk_6705, 0.75));
        self.f_two_961(&G_6699, 7, &self.f_mix_615(&wd_6704, &gA_6701, 0.4), &wd_6704, &self.f_mix_615(&wd_6704, &dk_6705, 0.5));
        self.f_two_961(&G_6699, 8, &st_6710, &sm_6711, &sd_6712);
        self.f_two_961(&N_6700, 1, &self.f_mix_615(&s3_6709, &Q_6696.get(3), 0.35), &self.f_mix_615(&s3_6709, &Q_6696.get(3), 0.45), &self.f_mix_615(&s3_6709, &Q_6696.get(3), 0.3));
        self.f_two_961(&N_6700, 2, &self.f_mix_615(&s0_6706, &s3_6709, 0.7), &s3_6709, &self.f_mix_615(&s3_6709, &Q_6696.get(3), 0.3));
        self.f_two_961(&N_6700, 3, &s0_6706, &self.f_mix_615(&s0_6706, &s1_6707, 0.7), &s2_6708);
        self.f_two_961(&N_6700, 4, &s0_6706, &self.f_mix_615(&s0_6706, &s1_6707, 0.8), &s3_6709);
        self.f_two_961(&N_6700, 5, &s0_6706, &self.f_mix_615(&s0_6706, &s1_6707, 0.7), &s2_6708);
        self.f_two_961(&N_6700, 6, &s0_6706, &self.f_mix_615(&s0_6706, &s1_6707, 0.6), &s3_6709);
        self.f_two_961(&N_6700, 7, &s0_6706, &self.f_mix_615(&wd_6704, &s1_6707, 0.4), &wd_6704);
        self.f_two_961(&N_6700, 8, &k_6694.wt_.get(), &self.f_mix_615(&sm_6711, &k_6694.wt_.get(), 0.4), &sd_6712);
    }

    fn f_paint_963(&self, S_6713: &R<S8>, y0_6714: i64, y1_6715: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6716: i64 = 0;
        let mut j_6717: i64 = 0;
        let mut q_6718: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6719: f64 = f64::NAN;
        let mut G_6720: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut N_6721: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut m_6722: i64 = 0;
        let mut z_6723: f64 = f64::NAN;
        let mut p_6724: Arr<f64> = <Arr<f64>>::u();
        sn_6719 = (S_6713.d[4].get() * 1.35);
        G_6720 = S_6713.G_.get();
        N_6721 = S_6713.NL_.get();
        i_6716 = (y0_6714 * 128);; j_6717 = (i_6716 * 3);;
        'l1: while (i_6716 < (y1_6715 * 128)) {
            'c1: {
                m_6722 = self.g_TM_6479.r().geti(i_6716);;
                if !(m_6722 != 0) {
                    break 'c1;
                }
                q_6718 = G_6720.get(m_6722);;
                z_6723 = ((sn_6719 - self.g_SM_6480.r().get(i_6716)) * 5.0);;
                if (z_6723 > 0.0) {
                    p_6724 = N_6721.get(m_6722);;
                    if (z_6723 >= 1.0) {
                        q_6718 = p_6724.clone();;
                    } else {
                        l_g_fb_5.set(j_6717, (q_6718.get(0) + ((p_6724.get(0) - q_6718.get(0)) * z_6723)));;
                        l_g_fb_5.set((j_6717 + 1), (q_6718.get(1) + ((p_6724.get(1) - q_6718.get(1)) * z_6723)));;
                        l_g_fb_5.set((j_6717 + 2), (q_6718.get(2) + ((p_6724.get(2) - q_6718.get(2)) * z_6723)));;
                        break 'c1;
                    }
                }
                l_g_fb_5.set(j_6717, q_6718.get(0));;
                l_g_fb_5.set((j_6717 + 1), q_6718.get(1));;
                l_g_fb_5.set((j_6717 + 2), q_6718.get(2));;
            }
            i_6716 = i_6716 + 1; j_6717 = (j_6717 + 3);;
        }
    }

    fn f_veil_984(&self, k_6992: &R<S12>, q_6993: &Arr<f64>, xc_6994: f64, wd_6995: i64, y0_6996: i64, y1_6997: i64, v_6998: f64, sl_6999: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7000: i64 = 0;
        let mut y_7001: i64 = 0;
        let mut a_7002: f64 = f64::NAN;
        let mut b_7003: f64 = f64::NAN;
        let mut j_7004: i64 = 0;
        let mut a_2_9494: f64 = f64::NAN;
        if (v_6998 < 0.02) {
            return;
        }
        y_7001 = y0_6996;;
        'l1: while (y_7001 < y1_6997) {
            x_7000 = 0.max(i64f(m::floor(((xc_6994 - (wd_6995 as f64)) - 14.0))));;
            'l2: while ((x_7000 as f64) < m::min(128.0, ((xc_6994 + (wd_6995 as f64)) + 14.0))) {
                'c2: {
                    a_7002 = ((((x_7000 as f64) - xc_6994) + (((y_7001 - 40) as f64) * sl_6999)) / (wd_6995 as f64));;
                    a_2_9494 = (1.0 - (a_7002 * a_7002));;
                    if (a_2_9494 <= 0.0) {
                        break 'c2;
                    }
                    b_7003 = (0.4 + (0.8 * self.f_n2_944((((((x_7000 as f64) + ((y_7001 as f64) * sl_6999)) * 0.4) - (k_6992.t_.get() * 0.25)) + 400.0), (((y_7001 as f64) * 0.05) + 2.0))));;
                    b_7003 = (b_7003 * (((m::min(1.0, (a_2_9494 * 2.0)) * m::min(1.0, ((((y_7001 - y0_6996) + 1) as f64) / 7.0))) * m::min(1.0, (((y1_6997 - y_7001) as f64) / 4.0))) * v_6998));;
                    j_7004 = (((y_7001 * 128) + x_7000) * 3);;
                    { let t0 = j_7004; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6993.get(0) - (l_g_fb_5.geti(j_7004) as f64)) * b_7003)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7004 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6993.get(1) - (l_g_fb_5.geti((j_7004 + 1)) as f64)) * b_7003)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7004 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6993.get(2) - (l_g_fb_5.geti((j_7004 + 2)) as f64)) * b_7003)); l_g_fb_5.set(t6, t8);  };
                }
                x_7000 = x_7000 + 1;
            }
            y_7001 = y_7001 + 1;
        }
    }

    fn f_rect_617_1(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8499: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8499 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_3(i_4150, j_4151, &q_2_8499, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_rect_617_2(&self, x_4144: f64, y_4145: i64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8499: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8499 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_3(i_4150, j_4151, &q_2_8499, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_px_616_4(&self, x_4139: f64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_hl_618_0(&self, x_4156: f64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_2(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_train_968(&self, k_6786: &R<S12>, S_6787: &R<S8>, Q_6788: &Arr<Arr<f64>>) {
        let mut x_6789: f64 = f64::NAN;
        let mut i_6790: i64 = 0;
        let mut y_6792: i64 = 0;
        let mut hz_6793: Arr<f64> = <Arr<f64>>::u();
        let mut f_6794: f64 = f64::NAN;
        let mut r_6795: Arr<f64> = <Arr<f64>>::u();
        let mut c_6796: Arr<f64> = <Arr<f64>>::u();
        let mut d_6797: Arr<f64> = <Arr<f64>>::u();
        let mut st_6798: Arr<f64> = <Arr<f64>>::u();
        let mut li_6799: Arr<f64> = <Arr<f64>>::u();
        let mut p_6800: f64 = f64::NAN;
        let mut X_6801: f64 = f64::NAN;
        let mut Y_6802: f64 = f64::NAN;
        let mut i_2_9390: i64 = 0;
        let mut X_3_9393: f64 = f64::NAN;
        x_6789 = S_6787.d[22].get();
        y_6792 = 40;
        hz_6793 = Q_6788.get(2);
        f_6794 = (1.0 - (S_6787.w_.r().get(4) * 0.9));
        r_6795 = self.f_mix_615(&self.f_nq_750(&k_6786, &Arr::of(vec![224.0, 80.0, 60.0])), &hz_6793, 0.15);
        c_6796 = self.f_mix_615(&self.f_nq_750(&k_6786, &Arr::of(vec![255.0, 240.0, 216.0])), &hz_6793, 0.12);
        d_6797 = self.f_mix_615(&self.f_nq_750(&k_6786, &Arr::of(vec![76.0, 72.0, 104.0])), &hz_6793, 0.2);
        st_6798 = self.f_mix_615(&hz_6793, &Arr::of(vec![255.0, 255.0, 255.0]), (0.55 - (0.25 * k_6786.nW_.get())));
        li_6799 = self.f_mix_615(&self.f_nq_750(&k_6786, &Arr::of(vec![116.0, 136.0, 176.0])), &Arr::of(vec![255.0, 216.0, 120.0]), (1.0 - k_6786.dw_.get()));
        if ((x_6789 < -40.0) || (x_6789 > 190.0)) {
            return;
        }
        i_6790 = 0;;
        'l1: while (i_6790 < 9) {
            p_6800 = (((k_6786.t_.get() * 0.35) + ((i_6790 as f64) / 9.0)) % 1.0);
            X_6801 = (((x_6789 + 2.0) - (p_6800 * 26.0)) + ((p_6800 * p_6800) * (6.0 + (S_6787.d[16].get() * 22.0))));
            Y_6802 = (37.5 - ((p_6800 * 5.0) * (1.0 - (S_6787.d[16].get() * 0.6))));
            self.f_rect_617_1(X_6801, Y_6802, (if (p_6800 > 0.3) { 3 } else { 2 }), (if (p_6800 > 0.5) { 2 } else { 1 }), &st_6798, (0.8 * (1.0 - p_6800)));
            if (p_6800 > 0.25) {
                self.f_px_616_0((X_6801 + 1.0), (Y_6802 - 1.0), &st_6798, (0.6 * (1.0 - p_6800)));
            }
            i_6790 = i_6790 + 1;
        }
        if (f_6794 < 0.12) {
            return;
        }
        self.f_rect_617_2(x_6789, (y_6792 - 1), 5, 2, &r_6795, f_6794);
        self.f_rect_617_2(x_6789, (y_6792 - 2), 2, 1, &r_6795, f_6794);
        self.f_px_616_4((x_6789 + 3.0), (y_6792 - 2), &d_6797, f_6794);
        self.f_hl_618_0(x_6789, (y_6792 + 1), 5, &d_6797, f_6794);
        i_2_9390 = 1;;
        'l2: while (i_2_9390 < 4) {
            X_3_9393 = (x_6789 - ((i_2_9390 * 6) as f64));;
            self.f_rect_617_2(X_3_9393, (y_6792 - 1), 5, 2, &c_6796, f_6794);
            self.f_hl_618_0(X_3_9393, (y_6792 - 2), 5, &r_6795, f_6794);
            self.f_px_616_4((X_3_9393 + 1.0), (y_6792 - 1), &li_6799, f_6794);
            self.f_px_616_4((X_3_9393 + 3.0), (y_6792 - 1), &li_6799, f_6794);
            self.f_hl_618_0(X_3_9393, (y_6792 + 1), 5, &d_6797, f_6794);
            self.f_hl_618_0((X_3_9393 + 5.0), (y_6792 + 1), 1, &d_6797, f_6794);
            i_2_9390 = i_2_9390 + 1;
        }
    }

    fn f_waves_965(&self, k_6729: &R<S12>, S_6730: &R<S8>, Q_6731: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6732: i64 = 0;
        let mut y_6733: i64 = 0;
        let mut i_6734: i64 = 0;
        let mut j_6735: i64 = 0;
        let mut v_6736: f64 = f64::NAN;
        let mut a_6737: f64 = f64::NAN;
        let mut u_6738: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6739: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6740: Arr<f64> = <Arr<f64>>::u();
        let mut am_6741: f64 = f64::NAN;
        let mut m_6743: i64 = 0;
        hi_6739 = self.f_mix_615(&Q_6731.get(10), &Arr::of(vec![255.0, 255.0, 255.0]), (0.12 * k_6729.dw_.get()));
        dk_6740 = self.f_mix_615(&Q_6731.get(9), &Q_6731.get(7), 0.35);
        am_6741 = (S_6730.d[15].get() * (1.0 - (0.8 * S_6730.d[4].get())));
        if (am_6741 < 0.03) {
            return;
        }
        y_6733 = 42;;
        'l1: while (y_6733 < 64) {
            i_6734 = (y_6733 * 128);;
            j_6735 = (i_6734 * 3);;
            x_6732 = 0;;
            'l2: while (x_6732 < 128) {
                'c2: {
                    m_6743 = (i32i(self.g_TM_6479.r().geti(i_6734)) >> (3 & 31));;
                    if ((m_6743 < 3) || (m_6743 > 6)) {
                        break 'c2;
                    }
                    v_6736 = self.f_gust_964_0(&S_6730, x_6732, y_6733);;
                    if (v_6736 > 0.56) {
                        a_6737 = (((v_6736 - 0.56) * 6.0) * am_6741);;
                        if (a_6737 > 0.85) {
                            a_6737 = 0.85;;
                        }
                        u_6738 = hi_6739.clone();;
                    } else {
                        if (v_6736 < 0.4) {
                            a_6737 = (((0.4 - v_6736) * 5.0) * am_6741);;
                            if (a_6737 > 0.6) {
                                a_6737 = 0.6;;
                            }
                            u_6738 = dk_6740.clone();;
                        } else {
                            break 'c2;
                        }
                    }
                    { let t0 = j_6735; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((u_6738.get(0) - (l_g_fb_5.geti(j_6735) as f64)) * a_6737)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6735 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((u_6738.get(1) - (l_g_fb_5.geti((j_6735 + 1)) as f64)) * a_6737)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6735 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((u_6738.get(2) - (l_g_fb_5.geti((j_6735 + 2)) as f64)) * a_6737)); l_g_fb_5.set(t6, t8);  };
                }
                x_6732 = x_6732 + 1; i_6734 = i_6734 + 1; j_6735 = (j_6735 + 3);;
            }
            y_6733 = y_6733 + 1;
        }
    }

    fn f_stream_967(&self, k_6762: &R<S12>, S_6763: &R<S8>, Q_6764: &Arr<Arr<f64>>, SQ_6765: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6766: i64 = 0;
        let mut i_6767: f64 = f64::NAN;
        let mut j_6768: f64 = f64::NAN;
        let mut x_6769: i64 = 0;
        let mut y_6770: i64 = 0;
        let mut d_6771: f64 = f64::NAN;
        let mut th_6772: f64 = f64::NAN;
        let mut wq_6773: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6774: f64 = f64::NAN;
        let mut ed_6775: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6776: Arr<f64> = <Arr<f64>>::u();
        let mut ice_6777: Arr<f64> = <Arr<f64>>::u();
        let mut sp_6778: f64 = f64::NAN;
        let mut jj_6779: i64 = 0;
        let mut r_6780: f64 = f64::NAN;
        let mut a_6781: f64 = f64::NAN;
        let mut q0_6782: f64 = f64::NAN;
        let mut q1_6783: f64 = f64::NAN;
        let mut q2_6784: f64 = f64::NAN;
        let mut bank_6785: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_9381: f64 = f64::NAN;
        let mut a_4_9382: f64 = f64::NAN;
        th_6772 = (1.0 + (S_6763.d[7].get() * 1.25));
        wq_6773 = self.f_mix_615(&Q_6764.get(11), &self.f_mix_615(&SQ_6765.get(3), &Q_6764.get(7), 0.45), (S_6763.d[4].get() * 0.9));
        rf_6774 = (0.62 - (0.4 * S_6763.d[4].get()));
        ed_6775 = self.f_mix_615(&Q_6764.get(9), &Q_6764.get(7), 0.45);
        gl_6776 = self.f_mix_615(&wq_6773, &Arr::of(vec![255.0, 255.0, 255.0]), (0.62 - (0.2 * k_6762.nW_.get())));
        ice_6777 = self.f_mix_615(&SQ_6765.get(0), &SQ_6765.get(3), 0.35);
        sp_6778 = S_6763.d[20].get();
        bank_6785 = self.f_mix_615(&ed_6775, &SQ_6765.get(1), S_6763.d[4].get());
        n_6766 = 0;;
        'l1: while (n_6766 < self.g_BI_6484.r().len()) {
            'c1: {
                i_6767 = self.g_BI_6484.r().get(n_6766);;
                d_6771 = self.g_BD_6482.r().getf(i_6767);;
                if (d_6771 >= (th_6772 + 0.32)) {
                    break 'c1;
                }
                j_6768 = (i_6767 * 3.0);;
                if (d_6771 >= th_6772) {
                    a_6781 = 0.75;;
                    { let t0 = j_6768; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((bank_6785.get(0) - (l_g_fb_5.getif(j_6768) as f64)) * a_6781)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (j_6768 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((bank_6785.get(1) - (l_g_fb_5.getif((j_6768 + 1.0)) as f64)) * a_6781)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (j_6768 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((bank_6785.get(2) - (l_g_fb_5.getif((j_6768 + 2.0)) as f64)) * a_6781)); l_g_fb_5.setf(t6, t8);  };
                    break 'c1;
                }
                x_6769 = (i32f(i_6767) & i32i(127));;
                y_6770 = (i32f(i_6767) >> (7 & 31));;
                jj_6779 = (((self.f_clamp_2_1(i64f(m::round((35.0 - (((y_6770 - 43) as f64) * 1.35)))), 2, 35) * 128) + self.f_clamp_2_1((x_6769 + i64f(m::round((m::sin((((y_6770 as f64) * 1.7) + (k_6762.t_.get() * 1.1))) * 1.3)))), 0, 127)) * 3);;
                q0_6782 = (wq_6773.get(0) + ((S_6763.kb_.r().get(jj_6779) - wq_6773.get(0)) * rf_6774));;
                q1_6783 = (wq_6773.get(1) + ((S_6763.kb_.r().get((jj_6779 + 1)) - wq_6773.get(1)) * rf_6774));;
                q2_6784 = (wq_6773.get(2) + ((S_6763.kb_.r().get((jj_6779 + 2)) - wq_6773.get(2)) * rf_6774));;
                r_6780 = self.f_n2_944((((self.g_BP_6483.r().getf(i_6767) * 0.2) - sp_6778) + 900.0), ((((d_6771 / th_6772) * 2.4) + (((i32i(y_6770) & i32i(1)) * 5) as f64)) + 3.0));;
                if (r_6780 > 0.66) {
                    a_3_9381 = m::min(0.8, ((r_6780 - 0.66) * 6.0));;
                    q0_6782 = (q0_6782 + ((gl_6776.get(0) - q0_6782) * a_3_9381));;
                    q1_6783 = (q1_6783 + ((gl_6776.get(1) - q1_6783) * a_3_9381));;
                    q2_6784 = (q2_6784 + ((gl_6776.get(2) - q2_6784) * a_3_9381));;
                }
                if (S_6763.d[4].get() > 0.3) {
                    a_4_9382 = (self.f_clamp_2_0((((S_6763.d[4].get() - 0.3) * 1.43) - ((1.0 - (d_6771 / th_6772)) * 2.4)), 0, 1) * 3.0);;
                    if (a_4_9382 > 1.0) {
                        a_4_9382 = 1.0;;
                    }
                    q0_6782 = (q0_6782 + ((ice_6777.get(0) - q0_6782) * a_4_9382));;
                    q1_6783 = (q1_6783 + ((ice_6777.get(1) - q1_6783) * a_4_9382));;
                    q2_6784 = (q2_6784 + ((ice_6777.get(2) - q2_6784) * a_4_9382));;
                }
                l_g_fb_5.setf(j_6768, q0_6782);;
                l_g_fb_5.setf((j_6768 + 1.0), q1_6783);;
                l_g_fb_5.setf((j_6768 + 2.0), q2_6784);;
            }
            n_6766 = n_6766 + 1;
        }
    }

    fn f_px_616_5(&self, x_4139: i64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_hl_618_1(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_0(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_hl_618_2(&self, x_4156: f64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_1(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_lying_986(&self, k_7019: &R<S12>, S_7020: &R<S8>, Q_7021: &Arr<Arr<f64>>) {
        let mut i_7022: i64 = 0;
        let mut x_7023: i64 = 0;
        let mut y_7024: i64 = 0;
        let mut n_7025: i64 = 0;
        let mut q_7026: Arr<f64> = <Arr<f64>>::u();
        let mut v_7027: f64 = f64::NAN;
        let mut d_7028: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9504: i64 = 0;
        let mut i_4_9505: i64 = 0;
        let mut x_3_9507: i64 = 0;
        let mut x_4_9508: i64 = 0;
        let mut x_5_9509: f64 = f64::NAN;
        let mut x_6_9510: i64 = 0;
        let mut y_3_9512: f64 = f64::NAN;
        let mut q_3_9514: Arr<f64> = <Arr<f64>>::u();
        let mut v_3_9516: f64 = f64::NAN;
        if !self.g_LAY_6513.get().some() {
            self.g_LAY_6513.set(Arr::<[f64; 2]>::of(vec![]));;
            i_7022 = 0;;
            'l1: while (i_7022 < 150) {
                x_7023 = i64f(m::floor((self.f_hsh_84_0(((i_7022 as f64) * 3.3)) * 128.0)));;
                y_7024 = (44 + i64f(m::floor((m::pow(self.f_hsh_84_0((((i_7022 as f64) * 2.3) + 1.0)), 0.8) * 20.0))));;
                if (((x_7023 > 20) && (x_7023 < 44)) && (y_7024 < 51)) {
                    y_7024 = (y_7024 + 8);;
                }
                if ((self.g_BD_6482.r().get(((y_7024 * 128) + x_7023)) > 1.4) && (self.g_TM_6479.r().geti(((y_7024 * 128) + x_7023)) < 64)) {
                    let _ = self.g_LAY_6513.r().push([(x_7023 as f64), (y_7024 as f64)]);
                }
                i_7022 = i_7022 + 1;
            }
        }
        if (S_7020.d[6].get() > 0.02) {
            q_7026 = k_7019.wt_.get();;
            i_3_9504 = 0;;
            'l2: while ((i_3_9504 as f64) < ((self.g_LAY_6513.r().len() as f64) * S_7020.d[6].get())) {
                self.f_rect_617_1(self.g_LAY_6513.r().at(i_3_9504)[0], self.g_LAY_6513.r().at(i_3_9504)[1], (if (self.g_LAY_6513.r().at(i_3_9504)[1] > 52.0) { 2 } else { 1 }), (if (self.g_LAY_6513.r().at(i_3_9504)[1] > 58.0) { 2 } else { 1 }), &q_7026, f64::NAN);
                i_3_9504 = i_3_9504 + 1;
            }
            v_7027 = self.f_clamp_2_0(((S_7020.d[6].get() * 2.0) - 0.7), 0, 1);;
            x_3_9507 = 80;;
            'l3: while (x_3_9507 < 128) {
                if ((x_3_9507 % 5) != 1) {
                    self.f_px_616_5(x_3_9507, (self.g_HX_6481.r().get(x_3_9507) - 3.0), &q_7026, v_7027);
                }
                x_3_9507 = x_3_9507 + 1;
            }
            x_4_9508 = 0;;
            'l4: while (x_4_9508 < 20) {
                if ((x_4_9508 % 4) != 0) {
                    self.f_px_616_3(x_4_9508, (47 + (if (x_4_9508 < 9) { 1 } else { 0 })), &q_7026, v_7027);
                }
                x_4_9508 = x_4_9508 + 1;
            }
            self.f_hl_618_1(24, 42, 18, &q_7026, (v_7027 * 0.9));
        }
        if (S_7020.d[5].get() > 0.03) {
            q_3_9514 = self.f_mix_615(&self.f_mix_615(&Q_7021.get(9), &self.f_nq_750(&k_7019, &Arr::of(vec![238.0, 242.0, 250.0])), 0.68), &Q_7021.get(2), 0.15);;
            d_7028 = self.f_mix_615(&Q_7021.get(11), &Q_7021.get(3), 0.3);
            i_4_9505 = 0;;
            'l5: while (i_4_9505 < 34) {
                'c5: {
                    x_5_9509 = self.g_LAY_6513.r().at(i_4_9505)[0];;
                    y_3_9512 = self.g_LAY_6513.r().at(i_4_9505)[1];;
                    n_7025 = i64f(m::round((((3.0 + ((y_3_9512 - 42.0) * 0.42)) + ((i_4_9505 % 4) as f64)) * self.f_clamp_2_0(((S_7020.d[5].get() * 1.7) - (((i_4_9505 % 7) as f64) * 0.1)), 0, 1))));;
                    if (n_7025 < 2) {
                        break 'c5;
                    }
                    if ((i_4_9505 % 3) == 0) {
                        self.f_hl_618_2((x_5_9509 - ((i32i(n_7025) >> (1 & 31)) as f64)), y_3_9512, n_7025, &d_7028, f64::NAN);
                        self.f_hl_618_2(((x_5_9509 - ((i32i(n_7025) >> (1 & 31)) as f64)) - 1.0), (y_3_9512 - 1.0), (n_7025 - 1), &q_3_9514, f64::NAN);
                    } else {
                        self.f_hl_618_2((x_5_9509 - ((i32i(n_7025) >> (1 & 31)) as f64)), y_3_9512, n_7025, &q_3_9514, f64::NAN);
                        if (y_3_9512 > 52.0) {
                            self.f_hl_618_2(((x_5_9509 - ((i32i(n_7025) >> (1 & 31)) as f64)) + 2.0), (y_3_9512 + 1.0), (n_7025 - 3), &q_3_9514, f64::NAN);
                        }
                    }
                }
                i_4_9505 = i_4_9505 + 1;
            }
            v_3_9516 = self.f_clamp_2_0(((S_7020.d[5].get() * 2.0) - 0.8), 0, 1);;
            x_6_9510 = 80;;
            'l6: while (x_6_9510 < 128) {
                if ((x_6_9510 % 7) > 1) {
                    self.f_px_616_5(x_6_9510, (self.g_HX_6481.r().get(x_6_9510) - 2.0), &q_3_9514, v_3_9516);
                }
                x_6_9510 = x_6_9510 + 1;
            }
            self.f_hl_618_1(24, 40, 8, &q_3_9514, v_3_9516);
            self.f_hl_618_1(35, 41, 7, &q_3_9514, v_3_9516);
        }
    }

    fn f_rect_617_3(&self, x_4144: i64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8499: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8499 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_3(i_4150, j_4151, &q_2_8499, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_vl_619_0(&self, x_4161: i64, y_4162: f64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_3(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_spill_987(&self, k_7029: &R<S12>, S_7030: &R<S8>, Q_7031: &Arr<Arr<f64>>) {
        let mut v_7032: f64 = f64::NAN;
        let mut i_7033: i64 = 0;
        let mut j_7034: f64 = f64::NAN;
        let mut y_7035: i64 = 0;
        let mut n_7036: i64 = 0;
        let mut q_7037: Arr<f64> = <Arr<f64>>::u();
        let mut w_7038: Arr<f64> = <Arr<f64>>::u();
        let mut f_7039: f64 = f64::NAN;
        let mut x_7040: i64 = 0;
        let mut i_3_9520: i64 = 0;
        let mut y_3_9522: f64 = f64::NAN;
        let mut j_3_9525: i64 = 0;
        v_7032 = (self.f_clamp_2_0(((S_7030.d[7].get() * 1.5) - 0.35), 0, 1) * self.f_clamp_2_0(S_7030.d[9].get(), 0, 1));
        q_7037 = self.f_mix_615(&Q_7031.get(11), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        w_7038 = self.f_mix_615(&Q_7031.get(11), &Q_7031.get(2), 0.3);
        f_7039 = self.f_clamp_2_0(((S_7030.d[7].get() * 2.4) - 1.35), 0, 1);
        if (f_7039 > 0.02) {
            i_7033 = 0;;
            'l1: while (i_7033 < 40) {
                y_7035 = (53 + ((i_7033 * 7) % 11));;
                n_7036 = i64f(m::round((((7 + ((i_7033 * 5) % 13)) as f64) * f_7039)));;
                j_7034 = (((((i_7033 * 29) as f64) + (k_7029.t_.get() * ((3 + (i_7033 % 3)) as f64))) % 150.0) - 14.0);;
                if (n_7036 > 1) {
                    x_7040 = 0.max(i64f(m::round(j_7034)));
                    'l2: while ((x_7040 as f64) < m::min(128.0, (j_7034 + (n_7036 as f64)))) {
                        if ((self.g_TM_6479.r().geti(((y_7035 * 128) + x_7040)) < 48) && (self.g_BD_6482.r().get(((y_7035 * 128) + x_7040)) > 1.0)) {
                            self.f_px_616_3(x_7040, y_7035, &(if ((i_7033 % 4) != 0) { w_7038.clone() } else { q_7037.clone() }), 0.75);
                        }
                        x_7040 = x_7040 + 1;
                    }
                }
                i_7033 = i_7033 + 1;
            }
        }
        if (v_7032 > 0.03) {
            i_3_9520 = 0;;
            'l3: while (i_3_9520 < 14) {
                j_3_9525 = (if ((i32i(i_3_9520) & i32i(1)) != 0) { 21 } else { 43 });;
                y_3_9522 = (43.0 + (((k_7029.t_.get() * 26.0) + ((i_3_9520 as f64) * 5.3)) % 9.0));;
                if ((i_3_9520 as f64) < (14.0 * v_7032)) {
                    self.f_vl_619_0((j_3_9525 + (if ((i_3_9520 % 3) == 0) { (if ((i32i(i_3_9520) & i32i(1)) != 0) { (-1) } else { 1 }) } else { 0 })), y_3_9522, 2, &q_7037, 0.85);
                }
                i_3_9520 = i_3_9520 + 1;
            }
        }
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_fog_985(&self, k_7005: &R<S12>, q_7006: &Arr<f64>, v_7007: f64, tp0_7008: f64, y1_7009: i64, sd_7010: i64, sp_7011: f64, amp_7012: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7013: i64 = 0;
        let mut y_7014: i64 = 0;
        let mut tp_7015: f64 = f64::NAN;
        let mut d_7016: f64 = f64::NAN;
        let mut a_7017: f64 = f64::NAN;
        let mut j_7018: i64 = 0;
        if (v_7007 < 0.02) {
            return;
        }
        x_7013 = 0;;
        'l1: while (x_7013 < 128) {
            tp_7015 = ((tp0_7008 + ((self.f_N1_667(((((x_7013 as f64) * 0.014) - (k_7005.t_.get() * sp_7011)) + (sd_7010 as f64))) - 0.5) * (amp_7012 as f64))) + (((self.f_N1_667(((((x_7013 as f64) * 0.05) - ((k_7005.t_.get() * sp_7011) * 2.0)) + ((sd_7010 * 3) as f64))) - 0.5) * (amp_7012 as f64)) * 0.3));;
            d_7016 = (v_7007 * self.f_clamp_2_4((0.45 + ((self.f_N1_667(((((x_7013 as f64) * 0.02) + ((sd_7010 * 5) as f64)) + ((k_7005.t_.get() * sp_7011) * 0.7))) - 0.2) * 1.3)), 0.35, 1));;
            y_7014 = 0.max(i64f(m::round(tp_7015)));;
            'l2: while (y_7014 < y1_7009) {
                a_7017 = ((d_7016 * m::min(1.0, ((((y_7014 as f64) - tp_7015) + 0.5) / 5.0))) * m::min(1.0, (((y1_7009 - y_7014) as f64) / 5.0)));;
                j_7018 = (((y_7014 * 128) + x_7013) * 3);;
                { let t0 = j_7018; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7006.get(0) - (l_g_fb_5.geti(j_7018) as f64)) * a_7017)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_7018 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7006.get(1) - (l_g_fb_5.geti((j_7018 + 1)) as f64)) * a_7017)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_7018 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7006.get(2) - (l_g_fb_5.geti((j_7018 + 2)) as f64)) * a_7017)); l_g_fb_5.set(t6, t8);  };
                y_7014 = y_7014 + 1;
            }
            x_7013 = x_7013 + 1;
        }
    }

    fn f_longs_990(&self, k_7065: &R<S12>, S_7066: &R<S8>, Q_7067: &Arr<Arr<f64>>) {
        let mut v_7068: f64 = f64::NAN;
        let mut i_7069: i64 = 0;
        let mut y_7070: i64 = 0;
        let mut q_7071: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9546: f64 = f64::NAN;
        let mut i_2_9547: i64 = 0;
        let mut y_2_9549: f64 = f64::NAN;
        let mut y_4_9551: i64 = 0;
        v_7068 = (k_7065.k1_.get() * 0.5);
        q_7071 = self.f_mix_615(&Q_7067.get(7), &Arr::of(vec![20.0, 28.0, 64.0]), 0.45);
        if (v_7068 > 0.03) {
            i_7069 = 0;;
            'l1: while (i_7069 < 26) {
                self.f_hl_618_0((5.0 + ((i_7069 as f64) * 0.5)), (52 + (i32i(i_7069) >> (2 & 31))), (3 + (i32i(i_7069) >> (3 & 31))), &q_7071, ((v_7068 * 0.5) * (1.0 - ((i_7069 as f64) / 30.0))));
                i_7069 = i_7069 + 1;
            }
            y_7070 = 0;;
            'l2: while (y_7070 < 4) {
                self.f_hl_618_1((22 + (y_7070 * 3)), (51 + y_7070), (18 - y_7070), &q_7071, v_7068);
                y_7070 = y_7070 + 1;
            }
            i_2_9547 = 82;;
            'l3: while (i_2_9547 < 128) {
                y_2_9549 = (self.g_HX_6481.r().get(i_2_9547) + 2.0);;
                self.f_vl_619_0(i_2_9547, y_2_9549, 3, &q_7071, v_7068);
                i_2_9547 = i_2_9547 + 1;
            }
        }
        v_2_9546 = (k_7065.k2_.get() * 0.35);;
        if (v_2_9546 > 0.03) {
            y_4_9551 = 0;;
            'l4: while (y_4_9551 < 3) {
                self.f_hl_618_1((16 - (y_4_9551 * 3)), (51 + y_4_9551), 22, &q_7071, (v_2_9546 * (1.0 - ((y_4_9551 as f64) * 0.25))));
                y_4_9551 = y_4_9551 + 1;
            }
        }
    }

    fn f_vl_619_1(&self, x_4161: i64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_0(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_poplar_969(&self, k_6803: &R<S12>, S_6804: &R<S8>, Q_6805: &Arr<Arr<f64>>, X_6806: i64, top_6807: i64, w_6808: f64, ph_6809: f64) {
        let mut y_6810: i64 = 0;
        let mut x_6811: i64 = 0;
        let mut h_6812: i64 = 0;
        let mut f_6813: f64 = f64::NAN;
        let mut hw_6814: f64 = f64::NAN;
        let mut L_6815: Arr<f64> = <Arr<f64>>::u();
        let mut D_6816: Arr<f64> = <Arr<f64>>::u();
        let mut M_6817: Arr<f64> = <Arr<f64>>::u();
        let mut Hh_6818: Arr<f64> = <Arr<f64>>::u();
        let mut s_6819: f64 = f64::NAN;
        let mut sw_6820: f64 = f64::NAN;
        let mut sn_6821: f64 = f64::NAN;
        let mut l_6822: f64 = f64::NAN;
        let mut u_6823: f64 = f64::NAN;
        let mut q_6824: Arr<f64> = <Arr<f64>>::u();
        h_6812 = (50 - top_6807);
        sw_6820 = (((m::sin(((k_6803.t_.get() * (1.1 + S_6804.d[16].get())) + ph_6809)) * (0.5 + (S_6804.d[16].get() * 1.1))) + (S_6804.d[16].get() * 3.4)) + ((S_6804.d[17].get() * S_6804.d[16].get()) * 2.0));
        sn_6821 = S_6804.d[4].get();
        M_6817 = self.f_mix_615(&Q_6805.get(7), &Q_6805.get(9), 0.5);;
        D_6816 = self.f_mix_615(&self.f_mix_615(&Q_6805.get(7), &Q_6805.get(3), 0.2), &Arr::of(vec![20.0, 36.0, 64.0]), 0.22);;
        L_6815 = self.f_mix_615(&Q_6805.get(9), &Q_6805.get(10), 0.45);;
        Hh_6818 = self.f_mix_615(&L_6815, &Q_6805.get(10), 0.7);;
        self.f_vl_619_1(X_6806, 49, 3, &self.f_nq_750(&k_6803, &Arr::of(vec![140.0, 108.0, 112.0])), f64::NAN);
        self.f_vl_619_1((X_6806 + 1), 49, 3, &self.f_nq_750(&k_6803, &Arr::of(vec![108.0, 80.0, 96.0])), f64::NAN);
        y_6810 = 0;;
        'l1: while (y_6810 < h_6812) {
            f_6813 = ((y_6810 as f64) / (h_6812 as f64));;
            hw_6814 = ((w_6808 * m::pow(m::sin(((m::min(1.0, ((f_6813 * 1.15) + 0.06)) * 3.141592653589793) * 0.62)), 0.8)) * (if (f_6813 > 0.88) { ((1.0 - f_6813) * 8.0) } else { 1.0 }));;
            s_6819 = ((sw_6820 * (1.0 - f_6813)) * (1.0 - f_6813));;
            x_6811 = (-(i64f(m::ceil((hw_6814 + 1.0)))));;
            'l2: while ((x_6811 as f64) <= (hw_6814 + 1.0)) {
                'c2: {
                    l_6822 = self.f_hsh_84_0(((((x_6811 as f64) * 3.7) + ((y_6810 as f64) * 1.3)) + ph_6809));;
                    if ((x_6811.abs() as f64) > (hw_6814 + ((l_6822 - 0.5) * 1.3))) {
                        break 'c2;
                    }
                    u_6823 = ((((x_6811 as f64) / (hw_6814 + 0.5)) * (-k_6803.lx_.get())) + ((self.f_hsh_84_0((((((i32i(x_6811) >> (1 & 31)) as f64) * 2.1) + (((i32i((y_6810 + x_6811)) >> (1 & 31)) as f64) * 5.9)) + ph_6809)) - 0.5) * 1.1));
                    q_6824 = (if (u_6823 > 0.75) { Hh_6818.clone() } else { (if (u_6823 > 0.2) { L_6815.clone() } else { (if (u_6823 > (-0.5)) { M_6817.clone() } else { D_6816.clone() }) }) });
                    if (((sn_6821 > 0.1) && (self.f_hsh_84_0((((x_6811 as f64) * 9.1) + ((y_6810 as f64) * 2.7))) < (sn_6821 * 0.5))) && (u_6823 > (-0.4))) {
                        q_6824 = k_6803.wt_.get();;
                    }
                    self.f_px_616_3(((X_6806 + i64f(m::round(s_6819))) + x_6811), (top_6807 + y_6810), &q_6824, f64::NAN);
                }
                x_6811 = x_6811 + 1;
            }
            y_6810 = y_6810 + 1;
        }
    }

    fn f_smoke_973(&self, k_6871: &R<S12>, S_6872: &R<S8>, Q_6873: &Arr<Arr<f64>>) {
        let mut i_6874: i64 = 0;
        let mut v_6875: f64 = f64::NAN;
        let mut p_6876: f64 = f64::NAN;
        let mut x_6877: f64 = f64::NAN;
        let mut y_6878: f64 = f64::NAN;
        let mut q_6879: Arr<f64> = <Arr<f64>>::u();
        let mut n_6880: i64 = 0;
        let mut wd_6881: f64 = f64::NAN;
        let mut h_6882: i64 = 0;
        v_6875 = ((1.0 - (S_6872.w_.r().get(6) * 0.5)) - (S_6872.w_.r().get(10) * 0.3));
        q_6879 = self.f_mix_615(&self.f_mix_615(&Q_6873.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 + (0.35 * k_6871.dw_.get()))), &Q_6873.get(4), 0.25);
        n_6880 = 22;
        wd_6881 = S_6872.d[16].get();
        i_6874 = 0;;
        'l1: while (i_6874 < n_6880) {
            p_6876 = (((S_6872.d[21].get() * 0.07) + ((i_6874 as f64) / (n_6880 as f64))) % 1.0);;
            y_6878 = (30.0 - (p_6876 * (17.0 - (wd_6881 * 11.0))));;
            x_6877 = (((29.0 + ((p_6876 * p_6876) * (9.0 + (wd_6881 * 34.0)))) + ((p_6876 * wd_6881) * 12.0)) + (m::sin((((p_6876 * 7.0) + ((i_6874 as f64) * 0.3)) + (k_6871.t_.get() * 0.5))) * (0.4 + (p_6876 * 1.6))));;
            h_6882 = ((if (p_6876 > 0.55) { 3 } else { 2 }) + i64f(m::round(((wd_6881 * p_6876) * 3.0))));
            self.f_rect_617_1(x_6877, y_6878, h_6882, (if (p_6876 > 0.3) { 2 } else { 1 }), &q_6879, ((0.8 * v_6875) * (1.0 - p_6876)));
            if (p_6876 > 0.4) {
                self.f_px_616_0((x_6877 + 1.0), (y_6878 - 1.0), &q_6879, ((0.6 * v_6875) * (1.0 - p_6876)));
            }
            i_6874 = i_6874 + 1;
        }
    }

    fn f_gl9_971(&self, k_6843: &R<S12>, x_6844: i64, y_6845: i64, r_6846: i64, q_6847: &Arr<f64>, a_6848: f64) {
        let _ = self.g_S9_6498.push(R::new(S14 { _0_: Cell::new((x_6844 as f64)), _1_: Cell::new((y_6845 as f64)), _2_: Cell::new((r_6846 as f64)), _3_: JC::new(q_6847.clone()), _4_: Cell::new(a_6848) }));
    }

    fn f_house_970(&self, k_6825: &R<S12>, S_6826: &R<S8>, Q_6827: &Arr<Arr<f64>>) {
        let mut i_6828: i64 = 0;
        let mut w_6829: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6830: Arr<f64> = <Arr<f64>>::u();
        let mut r_6831: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6832: Arr<f64> = <Arr<f64>>::u();
        let mut r3_6833: Arr<f64> = <Arr<f64>>::u();
        let mut d_6834: Arr<f64> = <Arr<f64>>::u();
        let mut b_6835: Arr<f64> = <Arr<f64>>::u();
        let mut g_6836: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6837: f64 = f64::NAN;
        let mut lit_6838: f64 = f64::NAN;
        let mut y_6839: i64 = 0;
        let mut a_6840: i64 = 0;
        let mut li_6841: Arr<f64> = <Arr<f64>>::u();
        let mut lft_6842: bool = false;
        let mut y_2_9402: i64 = 0;
        let mut a_3_9404: f64 = f64::NAN;
        let mut a_4_9405: f64 = f64::NAN;
        let mut a_5_9406: f64 = f64::NAN;
        let mut i_3_9408: i64 = 0;
        let mut i_4_9409: i64 = 0;
        w_6829 = self.f_nq_750(&k_6825, &Arr::of(vec![255.0, 244.0, 228.0]));
        w2_6830 = self.f_nq_750(&k_6825, &Arr::of(vec![212.0, 196.0, 212.0]));
        r_6831 = self.f_nq_750(&k_6825, &Arr::of(vec![236.0, 84.0, 64.0]));
        r2_6832 = self.f_nq_750(&k_6825, &Arr::of(vec![196.0, 60.0, 68.0]));
        r3_6833 = self.f_nq_750(&k_6825, &Arr::of(vec![255.0, 136.0, 96.0]));
        d_6834 = self.f_nq_750(&k_6825, &Arr::of(vec![108.0, 76.0, 96.0]));
        b_6835 = self.f_nq_750(&k_6825, &Arr::of(vec![168.0, 112.0, 100.0]));
        g_6836 = self.f_nq_750(&k_6825, &Arr::of(vec![76.0, 140.0, 164.0]));
        sn_6837 = S_6826.d[4].get();
        lit_6838 = S_6826.d[38].get();
        li_6841 = self.f_mix_615(&self.f_nq_750(&k_6825, &Arr::of(vec![92.0, 124.0, 164.0])), &Arr::of(vec![255.0, 212.0, 108.0]), lit_6838);
        lft_6842 = (k_6825.nW_.get() > 0.5);
        self.f_rect_617_0(22, 43, 21, 8, &w_6829, f64::NAN);
        self.f_rect_617_0((if lft_6842 { 22 } else { 36 }), 43, 7, 8, &w2_6830, f64::NAN);
        self.f_hl_618_1(22, 50, 21, &self.f_nq_750(&k_6825, &Arr::of(vec![164.0, 156.0, 176.0])), f64::NAN);
        self.f_hl_618_1(22, 43, 21, &self.f_mix_615(&w2_6830, &d_6834, 0.35), f64::NAN);
        y_6839 = 0;;
        'l1: while (y_6839 < 8) {
            a_6840 = i64f(m::floor(((y_6839 as f64) * 0.6)));;
            i_6828 = (25 - a_6840);;
            self.f_hl_618_1(i_6828, (35 + y_6839), ((((33 - (2 * 6)) + (a_6840 * 2)) - (if (y_6839 > 6) { 0 } else { 1 })) - 1), &(if (y_6839 == 0) { r3_6833.clone() } else { (if (y_6839 < 3) { self.f_mix_615(&r3_6833, &r_6831, 0.6) } else { (if ((i32i(y_6839) & i32i(1)) != 0) { r_6831.clone() } else { r2_6832.clone() }) }) }), f64::NAN);
            y_6839 = y_6839 + 1;
        }
        i_3_9408 = 0;;
        'l2: while (i_3_9408 < 6) {
            self.f_hl_618_1((26 + ((i_3_9408 * 7) % 15)), (37 + i_3_9408), 3, &(if ((i32i(i_3_9408) & i32i(1)) != 0) { r3_6833.clone() } else { r2_6832.clone() }), 0.7);
            i_3_9408 = i_3_9408 + 1;
        }
        if (sn_6837 > 0.05) {
            y_2_9402 = 0;;
            'l3: while (y_2_9402 < 7) {
                a_3_9404 = self.f_clamp_2_0(((sn_6837 * 9.0) - ((y_2_9402 as f64) * 0.8)), 0, 1);;
                if (a_3_9404 > 0.0) {
                    self.f_hl_618_1((25 - i64f(m::floor(((y_2_9402 as f64) * 0.6)))), (35 + y_2_9402), (20 + (i64f(m::floor(((y_2_9402 as f64) * 0.6))) * 2)), &(if (y_2_9402 > 4) { self.f_mix_615(&k_6825.wt_.get(), &Q_6827.get(3), 0.35) } else { self.f_mix_615(&k_6825.wt_.get(), &Q_6827.get(3), 0.08) }), a_3_9404);
                }
                y_2_9402 = y_2_9402 + 1;
            }
            self.f_hl_618_1(24, 34, 20, &k_6825.wt_.get(), self.f_clamp_2_0(((sn_6837 * 3.0) - 1.5), 0, 1));
        }
        self.f_rect_617_0(28, 31, 4, 6, &self.f_nq_750(&k_6825, &Arr::of(vec![200.0, 124.0, 104.0])), f64::NAN);
        self.f_hl_618_1(27, 31, 6, &self.f_nq_750(&k_6825, &Arr::of(vec![232.0, 176.0, 152.0])), f64::NAN);
        self.f_vl_619_1(31, 32, 5, &self.f_nq_750(&k_6825, &Arr::of(vec![148.0, 88.0, 108.0])), f64::NAN);
        if (sn_6837 > 0.4) {
            self.f_hl_618_1(27, 30, 6, &k_6825.wt_.get(), self.f_clamp_2_0(((sn_6837 * 3.0) - 1.2), 0, 1));
        }
        self.f_rect_617_0(24, 45, 3, 3, &li_6841, f64::NAN);
        self.f_rect_617_0(34, 45, 3, 3, &li_6841, f64::NAN);
        self.f_px_616_3(25, 46, &self.f_mix_615(&li_6841, &d_6834, 0.35), f64::NAN);
        self.f_vl_619_1(23, 45, 3, &g_6836, f64::NAN);
        self.f_vl_619_1(27, 45, 3, &g_6836, f64::NAN);
        self.f_vl_619_1(33, 45, 3, &g_6836, f64::NAN);
        self.f_vl_619_1(37, 45, 3, &g_6836, f64::NAN);
        self.f_rect_617_0(29, 46, 3, 5, &b_6835, f64::NAN);
        self.f_vl_619_1(31, 46, 5, &d_6834, f64::NAN);
        self.f_hl_618_1(28, 45, 5, &d_6834, f64::NAN);
        if (sn_6837 > 0.5) {
            self.f_hl_618_1(24, 48, 3, &k_6825.wt_.get(), f64::NAN);
            self.f_hl_618_1(34, 48, 3, &k_6825.wt_.get(), f64::NAN);
        }
        a_4_9405 = m::max(S_6826.d[4].get(), (S_6826.d[5].get() * 0.8));;
        if (a_4_9405 > 0.4) {
            i_4_9409 = 0;;
            'l4: while (i_4_9409 < 6) {
                self.f_vl_619_1(((24 + (i_4_9409 * 3)) + (i32i(i_4_9409) & i32i(1))), 43, i64f(m::round(((a_4_9405 - 0.3) * ((2 + (i_4_9409 % 2)) as f64)))), &k_6825.wt_.get(), 0.9);
                i_4_9409 = i_4_9409 + 1;
            }
        }
        if (lit_6838 > 0.03) {
            a_5_9406 = ((0.42 * lit_6838) * (1.0 - (0.75 * k_6825.dw_.get())));;
            self.f_gl9_971(&k_6825, 25, 46, 10, &Arr::of(vec![255.0, 176.0, 80.0]), a_5_9406);
            self.f_gl9_971(&k_6825, 35, 46, 11, &Arr::of(vec![255.0, 176.0, 80.0]), a_5_9406);
        }
    }

    fn f_px_616_6(&self, x_4139: i64, y_4140: i64, q_4141: &Arr<f64>, a_4142: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141.clone();
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0) && (y_4140 >= 0)) && (x_4139 < 128)) && (y_4140 < 64)) {
            return;
        }
        i_4143 = ((((i32i(y_4140) | i32i(0)) * 128) + (i32i(x_4139) | i32i(0))) * 3);
        if (false || (a_4142 >= 1)) {
            l_g_fb_5.set(i_4143, q_4141.get(0));;
            l_g_fb_5.set((i_4143 + 1), q_4141.get(1));;
            l_g_fb_5.set((i_4143 + 2), q_4141.get(2));;
        } else {
            if (a_4142 > 0) {
                { let t0 = i_4143; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4141.get(0) - (l_g_fb_5.geti(i_4143) as f64)) * (a_4142 as f64))); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4143 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4141.get(1) - (l_g_fb_5.geti((i_4143 + 1)) as f64)) * (a_4142 as f64))); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4143 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4141.get(2) - (l_g_fb_5.geti((i_4143 + 2)) as f64)) * (a_4142 as f64))); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_617_4(&self, x_4144: i64, y_4145: i64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: i64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8499: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8499 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_6(i_4150, j_4151, &q_2_8499, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_3(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: i64) {
        self.f_rect_617_4(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_mill_972(&self, k_6849: &R<S12>, S_6850: &R<S8>, Q_6851: &Arr<Arr<f64>>) {
        let mut x_6852: i64 = 0;
        let mut y_6853: i64 = 0;
        let mut r_6854: f64 = f64::NAN;
        let mut a_6855: i64 = 0;
        let mut p_6856: f64 = f64::NAN;
        let mut i_6857: i64 = 0;
        let mut X_6858: i64 = 0;
        let mut Y_6859: i64 = 0;
        let mut q1_6860: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6861: Arr<f64> = <Arr<f64>>::u();
        let mut q3_6862: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6863: Arr<f64> = <Arr<f64>>::u();
        let mut st_6864: f64 = f64::NAN;
        let mut an_6865: f64 = f64::NAN;
        let mut wt_6866: Arr<f64> = <Arr<f64>>::u();
        let mut wq_6867: Arr<f64> = <Arr<f64>>::u();
        let mut sg_6868: i64 = 0;
        let mut sn_6869: f64 = f64::NAN;
        let mut n_6870: f64 = f64::NAN;
        let mut y_2_9410: f64 = f64::NAN;
        let mut x_3_9412: f64 = f64::NAN;
        let mut a_3_9415: f64 = f64::NAN;
        let mut a_4_9416: f64 = f64::NAN;
        let mut a_5_9417: f64 = f64::NAN;
        let mut a_6_9418: f64 = f64::NAN;
        let mut a_7_9419: f64 = f64::NAN;
        let mut p_3_9421: f64 = f64::NAN;
        let mut p_4_9422: f64 = f64::NAN;
        let mut i_2_9423: i64 = 0;
        let mut i_3_9424: i64 = 0;
        X_6858 = 48;
        Y_6859 = 46;
        q1_6860 = self.f_nq_750(&k_6849, &Arr::of(vec![240.0, 184.0, 124.0]));
        q2_6861 = self.f_nq_750(&k_6849, &Arr::of(vec![140.0, 88.0, 80.0]));
        q3_6862 = self.f_nq_750(&k_6849, &Arr::of(vec![255.0, 228.0, 176.0]));
        dk_6863 = self.f_nq_750(&k_6849, &Arr::of(vec![76.0, 68.0, 104.0]));
        st_6864 = (6.283185307179586 / 8.0);
        an_6865 = S_6850.d[18].get();
        wt_6866 = self.f_mix_615(&Q_6851.get(11), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        wq_6867 = self.f_mix_615(&Q_6851.get(11), &Q_6851.get(2), 0.2);
        sg_6868 = (if (k_6849.nW_.get() > 0.5) { (-1) } else { 1 });
        sn_6869 = S_6850.d[4].get();
        y_6853 = (-8);;
        'l1: while (y_6853 <= 8) {
            x_6852 = (-8);;
            'l2: while (x_6852 <= 8) {
                'c2: {
                    r_6854 = m::sqrt((((x_6852 * x_6852) + (y_6853 * y_6853)) as f64));;
                    if (r_6854 > 7.45) {
                        break 'c2;
                    }
                    if (r_6854 > 6.2) {
                        a_6855 = ((x_6852 * sg_6868) + y_6853);;
                        self.f_px_616_3((X_6858 + x_6852), (Y_6859 + y_6853), &(if (a_6855 < (-3)) { q3_6862.clone() } else { (if (a_6855 < 6) { q1_6860.clone() } else { self.f_mix_615(&q1_6860, &q2_6861, 0.5) }) }), f64::NAN);
                        break 'c2;
                    }
                    self.f_px_616_3((X_6858 + x_6852), (Y_6859 + y_6853), &dk_6863, 0.72);
                    a_3_9415 = ((m::atan2((y_6853 as f64), (x_6852 as f64)) - an_6865) / st_6864);;
                    a_4_9416 = ((a_3_9415 - (i64f(m::round(a_3_9415)) as f64)) * st_6864);;
                    if (r_6854 < 1.5) {
                        self.f_px_616_3((X_6858 + x_6852), (Y_6859 + y_6853), &q3_6862, f64::NAN);
                    } else {
                        p_6856 = (1.08 - m::abs((m::sin(a_4_9416) * r_6854)));;
                        if (p_6856 > 0.08) {
                            self.f_px_616_3((X_6858 + x_6852), (Y_6859 + y_6853), &q1_6860, m::min(1.0, (p_6856 * 1.25)));
                        }
                    }
                }
                x_6852 = x_6852 + 1;
            }
            y_6853 = y_6853 + 1;
        }
        i_6857 = 0;;
        'l3: while (i_6857 < 16) {
            a_5_9417 = (an_6865 + (((i_6857 as f64) * 6.283185307179586) / 16.0));;
            self.f_px_616_3((X_6858 + i64f(m::round((m::cos(a_5_9417) * 8.1)))), (Y_6859 + i64f(m::round((m::sin(a_5_9417) * 8.1)))), &q2_6861, f64::NAN);
            i_6857 = i_6857 + 1;
        }
        if (sn_6869 > 0.4) {
            a_6_9418 = self.f_clamp_2_0(((sn_6869 * 2.0) - 0.8), 0, 1);;
            self.f_hl_618_1((X_6858 - 3), (Y_6859 - 8), 7, &k_6849.wt_.get(), a_6_9418);
            self.f_hl_618_1((X_6858 - 5), (Y_6859 - 7), 3, &k_6849.wt_.get(), a_6_9418);
            self.f_hl_618_1((X_6858 + 3), (Y_6859 - 7), 3, &k_6849.wt_.get(), a_6_9418);
            self.f_vl_619_1((X_6858 - 7), (Y_6859 + 3), 3, &k_6849.wt_.get(), a_6_9418);
            self.f_vl_619_1((X_6858 + 6), (Y_6859 + 3), 2, &k_6849.wt_.get(), a_6_9418);
        }
        self.f_hl_618_1((X_6858 - 6), (Y_6859 + 6), 13, &wq_6867, 0.62);
        self.f_hl_618_1((X_6858 - 7), (Y_6859 + 7), 15, &wq_6867, 0.85);
        self.f_hl_618_3((X_6858 - 7), (Y_6859 + 8), 15, &wq_6867, 1);
        n_6870 = (self.f_clamp_2_0((S_6850.d[19].get() * 1.3), 0, 1) * (1.0 - sn_6869));;
        if (n_6870 < 0.05) {
            return;
        }
        i_2_9423 = 0;;
        'l4: while (i_2_9423 < 9) {
            p_3_9421 = (((k_6849.t_.get() * (0.9 + (((i_2_9423 % 3) as f64) * 0.13))) + ((i_2_9423 as f64) * 0.29)) % 1.0);;
            a_7_9419 = ((std::f64::consts::PI - 0.75) + (((i_2_9423 % 5) as f64) * 0.3));;
            x_3_9412 = (((X_6858 as f64) + (m::cos(a_7_9419) * 8.4)) - (p_3_9421 * 1.2));;
            y_2_9410 = ((Y_6859 as f64) + (m::sin(a_7_9419) * 8.0));;
            y_2_9410 = (y_2_9410 + (((53.0 - y_2_9410) * p_3_9421) * p_3_9421));;
            self.f_px_616_3(i64f(m::round(x_3_9412)), i64f(m::round(y_2_9410)), &wt_6866, (0.95 * n_6870));
            if (p_3_9421 > 0.3) {
                self.f_px_616_3(i64f(m::round(x_3_9412)), (i64f(m::round(y_2_9410)) - 1), &wt_6866, (0.5 * n_6870));
            }
            i_2_9423 = i_2_9423 + 1;
        }
        i_3_9424 = 0;;
        'l5: while (i_3_9424 < 8) {
            p_4_9422 = (((k_6849.t_.get() * (1.3 + ((i_3_9424 as f64) * 0.11))) + ((i_3_9424 as f64) * 0.37)) % 1.0);;
            self.f_px_616_3(i64f(m::round((((X_6858 - 6) as f64) - (p_4_9422 * 5.0)))), i64f(m::round((((Y_6859 + 7) as f64) - ((m::sin((p_4_9422 * 3.141592653589793)) * (1.4 + (S_6850.d[7].get() * 2.6))) * (0.5 + (((i_3_9424 % 3) as f64) * 0.4)))))), &wt_6866, (0.95 * n_6870));
            i_3_9424 = i_3_9424 + 1;
        }
        self.f_hl_618_1(((X_6858 - 10) + i64f(m::round(m::sin((k_6849.t_.get() * 2.0))))), (Y_6859 + 7), 5, &wt_6866, (0.8 * n_6870));
        self.f_hl_618_1((X_6858 - 8), (Y_6859 + 8), 6, &wt_6866, (0.6 * n_6870));
    }

    fn f_wallfront_998(&self, k_7114: &R<S12>, S_7115: &R<S8>) {
        let mut x_7116: i64 = 0;
        let mut y_7117: i64 = 0;
        let mut i_7118: i64 = 0;
        let mut q_7119: Arr<f64> = <Arr<f64>>::u();
        y_7117 = 47;;
        'l1: while (y_7117 < 53) {
            x_7116 = 0;;
            'l2: while (x_7116 < 22) {
                'c2: {
                    i_7118 = ((y_7117 * 128) + x_7116);;
                    if (self.g_TM_6479.r().geti(i_7118) < 64) {
                        break 'c2;
                    }
                    q_7119 = (if ((S_7115.d[4].get() * 1.35) > self.g_SM_6480.r().get(i_7118)) { S_7115.NL_.r().get(self.g_TM_6479.r().geti(i_7118)) } else { S_7115.G_.r().get(self.g_TM_6479.r().geti(i_7118)) });;
                    self.f_px_616_3(x_7116, y_7117, &q_7119, f64::NAN);
                }
                x_7116 = x_7116 + 1;
            }
            y_7117 = y_7117 + 1;
        }
    }

    fn f_shades_966(&self, k_6744: &R<S12>, S_6745: &R<S8>, Q_6746: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6747: f64 = f64::NAN;
        let mut g_6748: f64 = f64::NAN;
        let mut x_6749: i64 = 0;
        let mut y_6750: i64 = 0;
        let mut j_6751: i64 = 0;
        let mut a_6752: f64 = f64::NAN;
        let mut b_6753: f64 = f64::NAN;
        let mut f_6754: f64 = f64::NAN;
        let mut w_6755: f64 = f64::NAN;
        let mut q_6756: Arr<f64> = <Arr<f64>>::u();
        let mut p_6757: Arr<f64> = <Arr<f64>>::u();
        let mut X_6758: f64 = f64::NAN;
        let mut X2_6759: f64 = f64::NAN;
        let mut fd_6760: f64 = f64::NAN;
        let mut e_6761: f64 = f64::NAN;
        let mut f_2_9366: f64 = f64::NAN;
        let mut a_2_9373: f64 = f64::NAN;
        let mut b_3_9376: f64 = f64::NAN;
        v_6747 = S_6745.d[12].get();
        g_6748 = S_6745.d[13].get();
        q_6756 = self.f_mix_615(&Q_6746.get(3), &Q_6746.get(7), 0.5);
        p_6757 = self.f_mix_615(&Q_6746.get(6), &Arr::of(vec![255.0, 216.0, 128.0]), 0.4);
        X_6758 = S_6745.d[10].get();
        X2_6759 = (X_6758 + ((if (X_6758 > 66.0) { (-130) } else { 130 }) as f64));
        if ((v_6747 < 0.02) && (g_6748 < 0.02)) {
            return;
        }
        y_6750 = 38;;
        'l1: while (y_6750 < 64) {
            f_6754 = (((y_6750 - 38) as f64) / 26.0);;
            w_6755 = (1.0 / (17.0 + (f_6754 * 17.0)));;
            j_6751 = ((y_6750 * 128) * 3);;
            fd_6760 = m::min(1.0, (((y_6750 - 36) as f64) / 7.0));;
            e_6761 = (((self.f_N1_667((((y_6750 as f64) * 0.23) + 3.0)) - 0.5) * 7.0) + (((y_6750 - 50) as f64) * 0.9));
            x_6749 = 0;;
            'l2: while (x_6749 < 128) {
                'c2: {
                    a_6752 = (m::abs((((x_6749 as f64) - e_6761) - X_6758)) * w_6755);;
                    if (a_6752 > 1.2) {
                        a_6752 = ((m::abs((((x_6749 as f64) - e_6761) - X2_6759)) * w_6755) * 1.3);;
                        if (a_6752 > 1.2) {
                            break 'c2;
                        }
                    }
                    a_2_9373 = ((if (a_6752 < 0.8) { 1.0 } else { ((1.2 - a_6752) * 2.5) }) * fd_6760);;
                    if (v_6747 > 0.02) {
                        b_6753 = (a_2_9373 * v_6747);;
                        f_2_9366 = (1.0 - (b_6753 * 0.9));;
                        b_6753 = (b_6753 * 0.42);;
                        l_g_fb_5.set(j_6751, (((l_g_fb_5.geti(j_6751) as f64) * f_2_9366) + (q_6756.get(0) * b_6753)));;
                        l_g_fb_5.set((j_6751 + 1), (((l_g_fb_5.geti((j_6751 + 1)) as f64) * f_2_9366) + (q_6756.get(1) * b_6753)));;
                        l_g_fb_5.set((j_6751 + 2), (((l_g_fb_5.geti((j_6751 + 2)) as f64) * f_2_9366) + (q_6756.get(2) * b_6753)));;
                    }
                    if (g_6748 > 0.02) {
                        b_3_9376 = (a_2_9373 * g_6748);;
                        { let t0 = j_6751; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((p_6757.get(0) - (l_g_fb_5.geti(j_6751) as f64)) * b_3_9376)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6751 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((p_6757.get(1) - (l_g_fb_5.geti((j_6751 + 1)) as f64)) * b_3_9376)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6751 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((p_6757.get(2) - (l_g_fb_5.geti((j_6751 + 2)) as f64)) * b_3_9376)); l_g_fb_5.set(t6, t8);  };
                    }
                }
                x_6749 = x_6749 + 1; j_6751 = (j_6751 + 3);;
            }
            y_6750 = y_6750 + 1;
        }
    }

    fn f_halo_621_1(&self, cx_4174: f64, cy_4175: f64, r_4176: f64, q_4177: &Arr<f64>, a_4178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4174 = cx_4174;
        let mut cy_4175 = cy_4175;
        let mut i_4179: f64 = f64::NAN;
        let mut j_4180: f64 = f64::NAN;
        let mut rr_4181: f64 = f64::NAN;
        let mut v_4182: f64 = f64::NAN;
        let mut n_4183: f64 = f64::NAN;
        let mut f_4184: f64 = f64::NAN;
        let mut q_2_8503: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8505: f64 = f64::NAN;
        rr_4181 = (r_4176 * r_4176);
        q_2_8503 = self.f_C_1(&q_4177);;
        cx_4174 = ((i32f(cx_4174) | i32i(0)) as f64);;
        cy_4175 = ((i32f(cy_4175) | i32i(0)) as f64);;
        j_4180 = m::max((-r_4176), (-cy_4175));;
        'l1: while ((j_4180 <= r_4176) && ((cy_4175 + j_4180) < 64.0)) {
            i_4179 = m::max((-r_4176), (-cx_4174));;
            'l2: while ((i_4179 <= r_4176) && ((cx_4174 + i_4179) < 128.0)) {
                'c2: {
                    v_4182 = ((i_4179 * i_4179) + (j_4180 * j_4180));;
                    if (v_4182 >= rr_4181) {
                        break 'c2;
                    }
                    v_2_8505 = (1.0 - (m::sqrt(v_4182) / r_4176));;
                    v_2_8505 = (v_2_8505 * ((a_4178 * (0.5 + (0.5 * v_2_8505))) * 1.5));;
                    n_4183 = (((((cy_4175 + j_4180) * 128.0) + cx_4174) + i_4179) * 3.0);
                    f_4184 = (1.0 / 255.0);
                    { let t0 = n_4183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4183)) as f64) * q_2_8503.get(0)) * f_4184) * v_2_8505)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 1.0))) as f64) * q_2_8503.get(1)) * f_4184) * v_2_8505)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 2.0))) as f64) * q_2_8503.get(2)) * f_4184) * v_2_8505)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4179 = i_4179 + 1.0;
            }
            j_4180 = j_4180 + 1.0;
        }
    }

    fn f_gust_964_1(&self, S_6725: &R<S8>, x_6726: f64, y_6727: i64) -> f64 {
        let mut f_6728: f64 = f64::NAN;
        f_6728 = (((y_6727 - 41) as f64) / 22.0);
        return self.f_N1_667((((((((x_6726 - 64.0) / (0.3 + f_6728)) * 0.045) + 90.0) - S_6725.d[14].get()) + (f_6728 * 1.9)) + (m::sin(((x_6726 * 0.05) + ((y_6727 as f64) * 0.7))) * 0.05)));
    }

    fn f_grass_975(&self, k_6923: &R<S12>, S_6924: &R<S8>, Q_6925: &Arr<Arr<f64>>) {
        let mut i_6926: i64 = 0;
        let mut j_6927: i64 = 0;
        let mut b_6928: [f64; 4] = <[f64; 4]>::u();
        let mut h_6929: f64 = f64::NAN;
        let mut B_6930: f64 = f64::NAN;
        let mut v_6931: f64 = f64::NAN;
        let mut q_6932: Arr<f64> = <Arr<f64>>::u();
        let mut f_6933: f64 = f64::NAN;
        let mut x_6934: f64 = f64::NAN;
        let mut A_6935: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wt_6936: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6937: f64 = f64::NAN;
        let mut sn_6938: f64 = f64::NAN;
        let mut i_3_9455: i64 = 0;
        let mut i_4_9456: i64 = 0;
        if !self.g_BLD_6504.get().some() {
            self.g_BLD_6504.set(Arr::<[f64; 4]>::of(vec![]));;
            i_6926 = 0;;
            'l1: while (i_6926 < 104) {
                x_6934 = (54.0 + (m::pow(self.f_hsh_84_0(((i_6926 as f64) * 3.7)), 0.75) * 74.0));
                let _ = self.g_BLD_6504.get().push([x_6934, (2.5 + ((((x_6934 - 50.0) / 78.0) * 7.0) * (0.5 + (self.f_hsh_84_0(((i_6926 as f64) * 7.9)) * 0.8)))), ((i_6926 % 4) as f64), (self.f_hsh_84_0(((i_6926 as f64) * 1.9)) * 6.0)]);
                i_6926 = i_6926 + 1;
            }
            let _ = self.g_BLD_6504.get().sort(|b0_: [f64; 4], b1_: [f64; 4]| -> f64 { let mut a_6939: [f64; 4] = b0_; let mut c_6940: [f64; 4] = b1_;         return (c_6940[1] - a_6939[1]);
 });
        }
        A_6935 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_6925.get(9), &Q_6925.get(7), 0.55), self.f_mix_615(&Q_6925.get(9), &Q_6925.get(7), 0.15), self.f_mix_615(&Q_6925.get(9), &Q_6925.get(8), 0.4), self.f_mix_615(&Q_6925.get(8), &Q_6925.get(10), 0.5)]);
        wt_6936 = k_6923.wt_.get();
        wd_6937 = S_6924.d[16].get();
        sn_6938 = S_6924.d[4].get();
        if (sn_6938 > 0.02) {
            i_3_9455 = 0;;
            'l2: while (i_3_9455 < 4) {
                { let t0 = i_3_9455; let t1 = self.f_mix_615(&A_6935.get(i_3_9455), &self.f_mix_615(&Q_6925.get(7), &wt_6936, (0.25 + ((i_3_9455 as f64) * 0.12))), (sn_6938 * 0.7)); A_6935.set(t0, t1); };
                i_3_9455 = i_3_9455 + 1;
            }
        }
        i_4_9456 = 0;;
        'l3: while (i_4_9456 < self.g_BLD_6504.r().len()) {
            b_6928 = self.g_BLD_6504.r().get(i_4_9456);;
            h_6929 = (b_6928[1] * (1.0 - (0.25 * sn_6938)));;
            v_6931 = self.f_smooth01_150_1(self.f_gust_964_1(&S_6924, b_6928[0], 61), 0.36, 0.7);;
            B_6930 = ((h_6929 * (((0.1 + (wd_6937 * 0.35)) + (v_6931 * (0.2 + (wd_6937 * 0.6)))) + ((if (b_6928[2] == 1.0) { (-0.25) } else { 0.0 }) * (1.0 - wd_6937)))) + (m::sin(((k_6923.t_.get() * 1.7) + b_6928[3])) * 0.6));;
            q_6932 = A_6935.getf(b_6928[2]);;
            j_6927 = 0;;
            'l4: while ((j_6927 as f64) < h_6929) {
                f_6933 = ((j_6927 as f64) / h_6929);;
                self.f_px_616_3(i64f(m::round((b_6928[0] + ((B_6930 * f_6933) * f_6933)))), (63 - i64f(m::round(((j_6927 as f64) * (1.0 - m::min(0.4, ((m::abs(B_6930) / h_6929) * 0.3))))))), &(if ((f_6933 > 0.7) && (b_6928[2] > 0.0)) { A_6935.getf(m::min(3.0, (b_6928[2] + 1.0))) } else { q_6932.clone() }), f64::NAN);
                j_6927 = j_6927 + 1;
            }
            if ((sn_6938 > 0.4) && ((i32i(i_4_9456) & i32i(1)) != 0)) {
                self.f_px_616_0((b_6928[0] + B_6930), (63.0 - (h_6929 * 0.85)), &wt_6936, f64::NAN);
            }
            i_4_9456 = i_4_9456 + 1;
        }
    }

    fn f_flowers_974(&self, k_6883: &R<S12>, S_6884: &R<S8>, Q_6885: &Arr<Arr<f64>>) {
        let mut i_6886: i64 = 0;
        let mut j_6887: i64 = 0;
        let mut n_6888: i64 = 0;
        let mut F_6889: [f64; 4] = <[f64; 4]>::u();
        let mut x_6890: f64 = f64::NAN;
        let mut h_6891: f64 = f64::NAN;
        let mut f_6892: f64 = f64::NAN;
        let mut B_6893: f64 = f64::NAN;
        let mut X_6894: i64 = 0;
        let mut Y_6895: i64 = 0;
        let mut q_6896: Arr<f64> = <Arr<f64>>::u();
        let mut v_6897: f64 = f64::NAN;
        let mut cl_6898: f64 = f64::NAN;
        let mut hd_6899: Arr<Sym> = <Arr<Sym>>::u();
        let mut s_6900: Sym = Sym(0);
        let mut r_6901: i64 = 0;
        let mut c_6902: Sym = Sym(0);
        let mut L_6903: Arr<f64> = <Arr<f64>>::u();
        let mut Ld_6904: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6905: f64 = f64::NAN;
        let mut wet_6906: f64 = f64::NAN;
        let mut col_6907: R<S26> = <R<S26>>::u();
        let mut bl_6908: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6909: Arr<f64> = <Arr<f64>>::u();
        let mut b3_6910: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6911: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6912: Arr<f64> = <Arr<f64>>::u();
        let mut hl9_6913: Arr<f64> = <Arr<f64>>::u();
        let mut rl_6914: f64 = f64::NAN;
        let mut rm_6915: f64 = f64::NAN;
        let mut rq_6916: Arr<f64> = <Arr<f64>>::u();
        let mut rn_6917: Arr<f64> = <Arr<f64>>::u();
        let mut dh_6918: f64 = f64::NAN;
        let mut w_6919: f64 = f64::NAN;
        let mut px0_6920: i64 = 0;
        let mut py0_6921: i64 = 0;
        let mut ta_6922: i64 = 0;
        let mut v_3_9431: f64 = f64::NAN;
        let mut n_2_9437: i64 = 0;
        let mut j_2_9443: i64 = 0;
        let mut X_3_9447: i64 = 0;
        let mut Y_3_9449: i64 = 0;
        cl_6898 = S_6884.d[36].get();
        L_6903 = self.f_nq_750(&k_6883, &Arr::of(vec![88.0, 168.0, 80.0]));
        Ld_6904 = self.f_nq_750(&k_6883, &Arr::of(vec![44.0, 112.0, 88.0]));
        sn_6905 = S_6884.d[4].get();
        wet_6906 = S_6884.d[37].get();
        col_6907 = { let t0: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![255.0, 140.0, 96.0])); let t1: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![240.0, 64.0, 44.0])); let t2: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![184.0, 40.0, 68.0])); let t3: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![76.0, 40.0, 72.0])); let t4: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![255.0, 250.0, 240.0])); let t5: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![196.0, 200.0, 232.0])); let t6: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![255.0, 208.0, 64.0])); let t7: Arr<f64> = self.f_nq_750(&k_6883, &Arr::of(vec![232.0, 148.0, 60.0])); let t8: Arr<f64> = L_6903.clone(); R::new(S26 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8)], x: Default::default(), ord: Ord_::of(vec![Sym(74), Sym(84), Sym(70), Sym(77), Sym(89), Sym(85), Sym(91), Sym(81), Sym(73)]) }) };
        bl_6908 = self.f_nq_750(&k_6883, &Arr::of(vec![92.0, 116.0, 232.0]));
        b2_6909 = self.f_nq_750(&k_6883, &Arr::of(vec![148.0, 168.0, 255.0]));
        b3_6910 = self.f_nq_750(&k_6883, &Arr::of(vec![64.0, 72.0, 176.0]));
        gd_6911 = self.f_nq_750(&k_6883, &Arr::of(vec![244.0, 216.0, 144.0]));
        g2_6912 = self.f_nq_750(&k_6883, &Arr::of(vec![200.0, 156.0, 116.0]));
        hl9_6913 = self.f_mix_615(&col_6907.d[0].get(), &col_6907.d[0].get(), 0.0);
        if (sn_6905 > 0.02) {
            q_6896 = self.f_nq_750(&k_6883, &Arr::of(vec![160.0, 136.0, 152.0]));;
            v_6897 = (sn_6905 * 0.45);;
            let t9 = col_6907.clone();
            'l1: for k_ in t9.ord.keys(&[Sym(74), Sym(84), Sym(70), Sym(77), Sym(89), Sym(85), Sym(91), Sym(81), Sym(73)]) {
                let on_ = match k_ { _ => t9.dg(k_).some() };
                if !on_ { continue; }
                c_6902 = k_;
                    { let t10 = c_6902; let t11 = self.f_mix_615(&col_6907.dg(c_6902), &q_6896, v_6897); col_6907.ds(t10, t11); };
            }
            L_6903 = self.f_mix_615(&L_6903, &q_6896, (sn_6905 * 0.6));;
            Ld_6904 = self.f_mix_615(&Ld_6904, &q_6896, (sn_6905 * 0.5));;
            bl_6908 = self.f_mix_615(&bl_6908, &q_6896, v_6897);;
            b2_6909 = self.f_mix_615(&b2_6909, &q_6896, v_6897);;
            b3_6910 = self.f_mix_615(&b3_6910, &q_6896, v_6897);;
        }
        rl_6914 = ((k_6883.k1_.get() * 0.75) + (S_6884.d[29].get() * 0.7));
        rm_6915 = (k_6883.k2_.get() * 0.55);
        rq_6916 = self.f_mix_615(&k_6883.gold_.get(), &Arr::of(vec![255.0, 240.0, 224.0]), (S_6884.d[29].get() * 0.6));
        rn_6917 = self.f_C_1(&Arr::of(vec![212.0, 228.0, 255.0]));
        i_6886 = 0;;
        'l2: while (i_6886 < self.g_FL_6501.len()) {
            F_6889 = self.g_FL_6501.get(i_6886);;
            x_6890 = F_6889[0];;
            h_6891 = (F_6889[1] * ((1.0 - (0.14 * wet_6906)) - (0.2 * sn_6905)));;
            v_3_9431 = self.f_smooth01_150_1(self.f_gust_964_1(&S_6884, x_6890, 60), 0.36, 0.7);;
            B_6893 = (((h_6891 * (((0.05 + (S_6884.d[16].get() * 0.3)) + (v_3_9431 * (0.12 + (S_6884.d[16].get() * 0.42)))) + (((wet_6906 * 0.22) + (sn_6905 * 0.42)) * ((if ((i_6886 % 3) == 1) { (-1) } else { 1 }) as f64)))) + (((m::sin(((k_6883.t_.get() * (1.4 + (F_6889[3] * 0.1))) + F_6889[3])) * (0.5 + (S_6884.d[16].get() * 0.7))) * h_6891) / 20.0)) - (S_6884.hit_.r().get(i_6886) * 2.0));;
            n_6888 = i64f(m::ceil(h_6891));;
            dh_6918 = (m::min((h_6891 * 0.4), (((B_6893 * B_6893) / h_6891) * 0.5)) + (S_6884.hit_.r().get(i_6886) * 1.5));
            w_6919 = F_6889[2];
            px0_6920 = 0;
            py0_6921 = 0;
            j_6887 = 0;;
            'l3: while (j_6887 <= n_6888) {
                f_6892 = ((j_6887 as f64) / (n_6888 as f64));;
                X_6894 = i64f(m::round((x_6890 + (B_6893 * m::pow(f_6892, 1.7)))));;
                Y_6895 = i64f(m::round((64.0 - ((h_6891 - (dh_6918 * f_6892)) * f_6892))));;
                self.f_px_616_3(X_6894, Y_6895, &(if ((j_6887 as f64) < ((n_6888 as f64) * 0.45)) { Ld_6904.clone() } else { L_6903.clone() }), f64::NAN);
                if (((w_6919 != 3.0) && (j_6887 == (i32f(((n_6888 as f64) * 0.35)) | i32i(0)))) && (h_6891 > 9.0)) {
                    self.f_px_616_3((X_6894 - 1), Y_6895, &L_6903, f64::NAN);
                    self.f_px_616_3((X_6894 - 2), (Y_6895 - 1), &L_6903, f64::NAN);
                    self.f_px_616_3((X_6894 + 1), (Y_6895 - 1), &Ld_6904, f64::NAN);
                    self.f_px_616_3((X_6894 + 2), (Y_6895 - 2), &L_6903, f64::NAN);
                }
                if ((w_6919 == 2.0) && (f_6892 > 0.42)) {
                    ta_6922 = (if (f_6892 > 0.86) { 0 } else { 1 });
                    if (ta_6922 != 0) {
                        self.f_px_616_3((X_6894 - 1), Y_6895, &(if ((i32i(j_6887) & i32i(1)) != 0) { bl_6908.clone() } else { b2_6909.clone() }), f64::NAN);
                        self.f_px_616_3((X_6894 + 1), Y_6895, &b3_6910, f64::NAN);
                        if (((j_6887 % 3) == 0) && (f_6892 < 0.7)) {
                            self.f_px_616_3((X_6894 - 2), Y_6895, &bl_6908, f64::NAN);
                            self.f_px_616_3((X_6894 + 2), Y_6895, &b3_6910, f64::NAN);
                        }
                    }
                    self.f_px_616_3(X_6894, Y_6895, &(if ((i32i(j_6887) & i32i(1)) != 0) { b2_6909.clone() } else { bl_6908.clone() }), f64::NAN);
                    if (rl_6914 > 0.03) {
                        self.f_px_616_3((X_6894 - ta_6922), Y_6895, &rq_6916, rl_6914);
                    }
                    if (rm_6915 > 0.03) {
                        self.f_px_616_3((X_6894 + ta_6922), Y_6895, &rn_6917, rm_6915);
                    }
                    if ((sn_6905 > 0.35) && ((j_6887 % 3) == 0)) {
                        self.f_px_616_3((X_6894 - 1), Y_6895, &k_6883.wt_.get(), f64::NAN);
                    }
                }
                if ((w_6919 == 3.0) && (f_6892 > 0.6)) {
                    self.f_px_616_3(X_6894, Y_6895, &gd_6911, f64::NAN);
                    if (f_6892 < 0.93) {
                        self.f_px_616_3((X_6894 + 1), Y_6895, &(if ((i32i(j_6887) & i32i(1)) != 0) { gd_6911.clone() } else { g2_6912.clone() }), f64::NAN);
                        if ((i32i(j_6887) & i32i(1)) != 0) {
                            self.f_px_616_3((X_6894 - 1), Y_6895, &gd_6911, f64::NAN);
                        }
                    }
                    if (rl_6914 > 0.03) {
                        self.f_px_616_3((X_6894 - 1), Y_6895, &rq_6916, (rl_6914 * 0.7));
                    }
                    if ((sn_6905 > 0.35) && ((i32i(j_6887) & i32i(1)) != 0)) {
                        self.f_px_616_3(X_6894, Y_6895, &k_6883.wt_.get(), f64::NAN);
                    }
                }
                px0_6920 = X_6894;;
                py0_6921 = Y_6895;;
                j_6887 = j_6887 + 1;
            }
            if self.g_HD_6502.getf(w_6919).some() {
                hd_6899 = self.g_HD_6502.atf(w_6919).get((if ((w_6919 != 4.0) && (cl_6898 > ((0.5 + (((i_6886 % 4) as f64) * 0.1)) - 0.15))) { 1 } else { (if ((w_6919 == 4.0) && (cl_6898 > 0.9)) { 1 } else { 0 }) }));;
                r_6901 = (i32i(self.st.len(hd_6899.get(0))) >> (1 & 31));;
                j_2_9443 = 0;;
                'l4: while (j_2_9443 < hd_6899.len()) {
                    s_6900 = hd_6899.get(j_2_9443);;
                    n_2_9437 = 0;;
                    'l5: while (n_2_9437 < self.st.len(s_6900)) {
                        if (self.st.char_at(s_6900, (n_2_9437 as f64)) != Sym(48)) {
                            X_3_9447 = ((px0_6920 - r_6901) + n_2_9437);;
                            Y_3_9449 = (((py0_6921 - hd_6899.len()) + 1) + j_2_9443);;
                            self.f_px_616_3(X_3_9447, Y_3_9449, &col_6907.dg(self.st.char_at(s_6900, (n_2_9437 as f64))), f64::NAN);
                            if ((rl_6914 > 0.03) && ((n_2_9437 == 0) || (self.st.char_at(s_6900, ((n_2_9437 - 1) as f64)) == Sym(48)))) {
                                self.f_px_616_3(X_3_9447, Y_3_9449, &rq_6916, rl_6914);
                            }
                            if ((rm_6915 > 0.03) && ((n_2_9437 == (self.st.len(s_6900) - 1)) || (self.st.char_at(s_6900, ((n_2_9437 + 1) as f64)) == Sym(48)))) {
                                self.f_px_616_3(X_3_9447, Y_3_9449, &rn_6917, rm_6915);
                            }
                        }
                        n_2_9437 = n_2_9437 + 1;
                    }
                    j_2_9443 = j_2_9443 + 1;
                }
                if (sn_6905 > 0.3) {
                    self.f_hl_618_1(((px0_6920 - r_6901) + 1), (py0_6921 - hd_6899.len()), 2.max(((r_6901 * 2) - 1)), &k_6883.wt_.get(), self.f_clamp_2_0(((sn_6905 * 3.0) - 1.0), 0, 1));
                    self.f_hl_618_1((px0_6920 - r_6901), ((py0_6921 - hd_6899.len()) + 1), 2.max((r_6901 * 2)), &k_6883.wt_.get(), self.f_clamp_2_0(((sn_6905 * 3.0) - 1.4), 0, 1));
                }
            }
            i_6886 = i_6886 + 1;
        }
    }

    fn f_drift_977(&self, k_6941: &R<S12>, S_6942: &R<S8>) {
        let mut P_6943: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut i_6944: i64 = 0;
        let mut p_6945: R<S20> = <R<S20>>::u();
        let mut want_6946: f64 = f64::NAN;
        let mut q_6947: Arr<f64> = <Arr<f64>>::u();
        let mut v_6948: f64 = f64::NAN;
        let mut cs_6949: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_6950: Arr<f64> = <Arr<f64>>::u();
        P_6943 = S_6942.lf_.get();
        want_6946 = (((((((S_6942.w_.r().get(2) * 24.0) + (S_6942.w_.r().get(11) * 20.0)) + (S_6942.w_.r().get(0) * 9.0)) + (S_6942.w_.r().get(1) * 7.0)) + (S_6942.w_.r().get(3) * 4.0)) + (S_6942.w_.r().get(10) * 3.0)) + (S_6942.w_.r().get(7) * 4.0));
        v_6948 = (5.0 + (S_6942.d[16].get() * 34.0));
        cs_6949 = Arr::<Arr<f64>>::of(vec![self.f_nq_750(&k_6941, &Arr::of(vec![255.0, 255.0, 255.0])), self.f_nq_750(&k_6941, &Arr::of(vec![255.0, 96.0, 72.0])), self.f_nq_750(&k_6941, &Arr::of(vec![255.0, 255.0, 255.0])), self.f_nq_750(&k_6941, &Arr::of(vec![255.0, 196.0, 212.0])), self.f_nq_750(&k_6941, &Arr::of(vec![128.0, 152.0, 255.0])), self.f_nq_750(&k_6941, &Arr::of(vec![255.0, 240.0, 160.0]))]);
        lf_6950 = self.f_nq_750(&k_6941, &Arr::of(vec![120.0, 176.0, 96.0]));
        i_6944 = 0;;
        'l1: while (i_6944 < 26) {
            'c1: {
                p_6945 = P_6943.get(i_6944);;
                if !p_6945.clone().some() {
                    p_6945 = { let t0 = i_6944; let t1 = { let t2: f64 = (if ((S_6942.d[1].get() > 90.0) && ((i_6944 as f64) < want_6946)) { (self.rng.next() * 128.0) } else { 140.0 }); let t3: f64 = (20.0 + (self.rng.next() * 40.0)); let t4: f64 = (self.rng.next() * 6.0); let t5: f64 = (0.7 + (self.rng.next() * 0.6)); let t6: f64 = ((i_6944 % 6) as f64); R::new(S20 { x_: Cell::new(t2), y_: Cell::new(t3), f_: Cell::new(t4), s_: Cell::new(t5), c_: Cell::new(t6) }) }; P_6943.set(t0, t1.clone()); t1 };;
                }
                if (p_6945.x_.get() > 134.0) {
                    if ((i_6944 as f64) >= want_6946) {
                        break 'c1;
                    }
                    p_6945.x_.set((-3.0 - (self.rng.next() * 30.0)));;
                    p_6945.y_.set((26.0 + (self.rng.next() * 36.0)));;
                    p_6945.s_.set((0.7 + (self.rng.next() * 0.6)));;
                }
                {  let t7 = p_6945.x_.get(); let t8 = (t7 + ((v_6948 * p_6945.s_.get()) * k_6941.dt_.get())); p_6945.x_.set(t8);  };
                {  let t9 = p_6945.y_.get(); let t10 = (t9 + ((((m::sin(((k_6941.t_.get() * 1.3) + p_6945.f_.get())) * 5.0) - 0.6) - (S_6942.d[16].get() * 1.5)) * k_6941.dt_.get())); p_6945.y_.set(t10);  };
                q_6947 = (if ((S_6942.w_.r().get(11) > 0.5) && ((i32i(i_6944) & i32i(1)) != 0)) { lf_6950.clone() } else { cs_6949.getf(p_6945.c_.get()) });;
                if (p_6945.x_.get() < 0.0) {
                    break 'c1;
                }
                if (((i32f(p_6945.c_.get()) & i32i(1)) != 0) || ((S_6942.d[16].get() > 0.3) && (p_6945.c_.get() != 2.0))) {
                    if (m::sin(((k_6941.t_.get() * 5.0) + p_6945.f_.get())) > 0.0) {
                        self.f_rect_617_1(p_6945.x_.get(), p_6945.y_.get(), 2, 1, &q_6947, f64::NAN);
                    } else {
                        self.f_px_616_0(p_6945.x_.get(), p_6945.y_.get(), &q_6947, f64::NAN);
                        self.f_px_616_0((p_6945.x_.get() + 1.0), (p_6945.y_.get() - 1.0), &q_6947, f64::NAN);
                    }
                } else {
                    self.f_px_616_0(p_6945.x_.get(), p_6945.y_.get(), &q_6947, f64::NAN);
                }
            }
            i_6944 = i_6944 + 1;
        }
    }

    fn f_pick_988(&self, S_7041: &R<S8>, q_7042: &R<S19>, warm_7043: f64) {
        let mut I_7044: Ta<f64> = <Ta<f64>>::u();
        let mut r_7045: f64 = f64::NAN;
        let mut z_7046: f64 = f64::NAN;
        let mut m_7047: i64 = 0;
        I_7044 = S_7041.I_.get();
        r_7045 = self.rng.next();
        z_7046 = 0.0;
        q_7042.k_.set(-1.0);;
        m_7047 = 0;;
        'l1: while (m_7047 < 6) {
            z_7046 = (z_7046 + I_7044.get(m_7047));;
            if (r_7045 < z_7046) {
                q_7042.k_.set((m_7047 as f64));;
                break 'l1;
            }
            m_7047 = m_7047 + 1;
        }
        q_7042.w_.set((self.rng.next() * 0.9));;
        if (q_7042.k_.get() < 0.0) {
            return;
        }
        q_7042.y_.set((if tr(warm_7043) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7042.s_.set(vgf(&self.g_SLO_6516, q_7042.k_.get()));;
        q_7042.l_.set((45.0 + (self.rng.next() * 18.0)));;
        q_7042.x_.set(((self.rng.next() * 128.0) - (q_7042.s_.get() * (q_7042.l_.get() - q_7042.y_.get()))));;
        q_7042.b_.set(0.0);;
        q_7042.h_.set((self.rng.next() * 6.0));;
        q_7042.v_.set(((vgf(&self.g_VEL_6517, q_7042.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7042.k_.get() == 4.0) { (0.8 + (q_7042.f_.get() * 0.3)) } else { 1.0 })));;
        if (q_7042.y_.get() > q_7042.l_.get()) {
            q_7042.y_.set((q_7042.l_.get() - 1.0));;
        }
    }

    fn f_fall_989(&self, k_7048: &R<S12>, S_7049: &R<S8>) {
        let mut I_7050: Ta<f64> = <Ta<f64>>::u();
        let mut i_7051: i64 = 0;
        let mut q_7052: R<S19> = <R<S19>>::u();
        let mut n_7053: i64 = 0;
        let mut x_7054: f64 = f64::NAN;
        let mut y_7055: f64 = f64::NAN;
        let mut j_7056: i64 = 0;
        let mut A_7057: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut to_7058: f64 = f64::NAN;
        let mut sum_7059: f64 = f64::NAN;
        let mut L_7060: f64 = f64::NAN;
        let mut f_7061: f64 = f64::NAN;
        let mut c1_7062: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7063: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7064: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9527: i64 = 0;
        let mut i_3_9528: i64 = 0;
        let mut i_4_9529: i64 = 0;
        let mut i_5_9530: i64 = 0;
        let mut i_6_9531: i64 = 0;
        let mut q_3_9534: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9536: i64 = 0;
        let mut j_4_9537: i64 = 0;
        let mut j_5_9538: i64 = 0;
        let mut y_3_9540: f64 = f64::NAN;
        let mut y_4_9541: i64 = 0;
        let mut x_2_9542: i64 = 0;
        I_7050 = S_7049.I_.get();
        n_7053 = 175;
        A_7057 = S_7049.dp_.get();
        sum_7059 = 0.0;
        i_7051 = 0;;
        'l1: while (i_7051 < 6) {
            to_7058 = (if (same(S_7049.d[0].get(), vg(&self.g_KND_6519, i_7051)) && (S_7049.d[1].get() > 3.0)) { vg(&self.g_AMT_6518, i_7051) } else { 0.0 });;
            I_7050.set(i_7051, (if (to_7058 > I_7050.get(i_7051)) { m::min(to_7058, (I_7050.get(i_7051) + (k_7048.dt_.get() * (0.012 + (I_7050.get(i_7051) * 0.45))))) } else { m::max(to_7058, (I_7050.get(i_7051) - (k_7048.dt_.get() * (0.02 + (I_7050.get(i_7051) * 0.4))))) }));;
            sum_7059 = (sum_7059 + I_7050.get(i_7051));;
            i_7051 = i_7051 + 1;
        }
        if !A_7057.clone().some() {
            A_7057 = {  let t0 = Arr::<R<S19>>::of(vec![]); S_7049.dp_.set(t0.clone()); t0 };;
            i_2_9527 = 0;;
            'l2: while (i_2_9527 < n_7053) {
                let _ = A_7057.push(R::new(S19 { k_: Cell::new(-1.0), w_: Cell::new(1e-9), f_: Cell::new((if ((i_2_9527 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(1e-9), y_: Cell::new(1e-9), s_: Cell::new(1e-9), l_: Cell::new(1e-9), v_: Cell::new(1e-9), b_: Cell::new(0.0), h_: Cell::new(1e-9), vy_: Cell::new(1e-9) }));
                i_2_9527 = i_2_9527 + 1;
            }
            if (S_7049.d[1].get() > 90.0) {
                sum_7059 = 0.0;;
                i_3_9528 = 0;;
                'l3: while (i_3_9528 < 6) {
                    sum_7059 = (sum_7059 + { let t1 = i_3_9528; let t2 = (if same(S_7049.d[0].get(), vg(&self.g_KND_6519, i_3_9528)) { vg(&self.g_AMT_6518, i_3_9528) } else { 0.0 }); I_7050.set(t1, t2); t2 });;
                    i_3_9528 = i_3_9528 + 1;
                }
                i_4_9529 = 0;;
                'l4: while (i_4_9529 < n_7053) {
                    self.f_pick_988(&S_7049, &A_7057.get(i_4_9529), 1.0);
                    i_4_9529 = i_4_9529 + 1;
                }
            }
        }
        S_7049.d[9].set(((I_7050.get(0) + I_7050.get(1)) + I_7050.get(5)));;
        if (((sum_7059 < 0.002) && !tr(S_7049.d[8].get())) && !(S_7049.sp_.r().len() != 0)) {
            return;
        }
        c1_7062 = self.f_nq_750(&k_7048, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7063 = self.f_nq_750(&k_7048, &Arr::of(vec![180.0, 204.0, 236.0]));
        cs_7064 = k_7048.wt_.get();
        if (k_7048.dw_.get() < 1.0) {
            c1_7062 = self.f_mix_615(&c1_7062, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7048.dw_.get())));;
        }
        S_7049.d[8].set(0.0);;
        i_5_9530 = 0;;
        'l5: while (i_5_9530 < n_7053) {
            'c5: {
                q_7052 = A_7057.get(i_5_9530);;
                if (q_7052.k_.get() < 0.0) {
                    {  let t3 = q_7052.w_.get(); let t4 = (t3 - k_7048.dt_.get()); q_7052.w_.set(t4);  };
                    if ((q_7052.w_.get() < 0.0) && (sum_7059 > 0.004)) {
                        self.f_pick_988(&S_7049, &q_7052, f64::NAN);
                    }
                    break 'c5;
                }
                S_7049.d[8].set(1.0);;
                if tr(q_7052.b_.get()) {
                    {  let t5 = q_7052.vy_.get(); let t6 = (t5 + (95.0 * k_7048.dt_.get())); q_7052.vy_.set(t6);  };
                    {  let t7 = q_7052.y_.get(); let t8 = (t7 + (q_7052.vy_.get() * k_7048.dt_.get())); q_7052.y_.set(t8);  };
                    {  let t9 = q_7052.x_.get(); let t10 = (t9 + (q_7052.s_.get() * k_7048.dt_.get())); q_7052.x_.set(t10);  };
                    if (q_7052.y_.get() > q_7052.l_.get()) {
                        q_7052.y_.set(q_7052.l_.get());;
                        {  let t11 = q_7052.b_.get(); let n_ = t11 + 1.0; q_7052.b_.set(n_);  };
                        q_7052.vy_.set((-15.0 / q_7052.b_.get()));;
                        if (q_7052.b_.get() > 3.0) {
                            q_7052.k_.set(-1.0);;
                            break 'c5;
                        }
                    }
                    self.f_rect_617_1(q_7052.x_.get(), (q_7052.y_.get() - 1.0), 2, 2, &cs_7064, f64::NAN);
                    break 'c5;
                }
                {  let t12 = q_7052.y_.get(); let t13 = (t12 + (q_7052.v_.get() * k_7048.dt_.get())); q_7052.y_.set(t13);  };
                {  let t14 = q_7052.x_.get(); let t15 = (t14 + ((q_7052.v_.get() * q_7052.s_.get()) * k_7048.dt_.get())); q_7052.x_.set(t15);  };
                if (q_7052.y_.get() >= q_7052.l_.get()) {
                    if (q_7052.k_.get() == 2.0) {
                        if (q_7052.x_.get() > 74.0) {
                            j_7056 = 0;;
                            'l6: while (j_7056 < 12) {
                                if (m::abs((self.g_FL_6501.at(j_7056)[0] - q_7052.x_.get())) < 2.0) {
                                    S_7049.hit_.r().seti(j_7056, 1);;
                                }
                                j_7056 = j_7056 + 1;
                            }
                        }
                        q_7052.b_.set(1.0);;
                        q_7052.y_.set(q_7052.l_.get());;
                        q_7052.vy_.set((-20.0 - (self.rng.next() * 14.0)));;
                        q_7052.s_.set(((self.rng.next() * 18.0) - 8.0));;
                        break 'c5;
                    }
                    if ((q_7052.k_.get() != 4.0) && (S_7049.sp_.r().len() < 46)) {
                        let _ = S_7049.sp_.r().push(Arr::<f64>::of(vec![q_7052.x_.get(), q_7052.l_.get(), 1e-9, q_7052.k_.get()]));
                    }
                    self.f_pick_988(&S_7049, &q_7052, f64::NAN);
                    if (q_7052.k_.get() >= 0.0) {
                        y_7055 = (-2.0 - (self.rng.next() * 20.0));;
                        {  let t16 = q_7052.x_.get(); let t17 = (t16 + (q_7052.s_.get() * (y_7055 - q_7052.y_.get()))); q_7052.x_.set(t17);  };
                        q_7052.y_.set(y_7055);;
                    }
                    break 'c5;
                }
                x_7054 = q_7052.x_.get();;
                y_3_9540 = q_7052.y_.get();;
                if (q_7052.k_.get() == 4.0) {
                    x_2_9542 = i64f(m::round((x_7054 + (m::sin(((k_7048.t_.get() * 0.9) + q_7052.h_.get())) * 1.8))));;
                    y_4_9541 = i64f(m::round(y_3_9540));;
                    if (q_7052.f_.get() == 1.0) {
                        self.f_rect_617_0(x_2_9542, y_4_9541, 2, 2, &cs_7064, f64::NAN);
                    } else {
                        self.f_px_616_3(x_2_9542, y_4_9541, &cs_7064, f64::NAN);
                    }
                    break 'c5;
                }
                if (q_7052.k_.get() == 2.0) {
                    self.f_rect_617_1(x_7054, y_3_9540, 2, 2, &cs_7064, f64::NAN);
                    break 'c5;
                }
                if (q_7052.k_.get() == 3.0) {
                    if ((i32i(i_5_9530) & i32i(1)) != 0) {
                        self.f_px_616_0(x_7054, y_3_9540, &cs_7064, f64::NAN);
                        self.f_px_616_0((x_7054 + 1.0), y_3_9540, &cs_7064, f64::NAN);
                        self.f_px_616_0(x_7054, (y_3_9540 + 1.0), &c2_7063, f64::NAN);
                    } else {
                        j_3_9536 = 0;;
                        'l7: while (j_3_9536 < 3) {
                            self.f_px_616_0((x_7054 - ((j_3_9536 as f64) * q_7052.s_.get())), (y_3_9540 - (j_3_9536 as f64)), &c2_7063, (0.9 - ((j_3_9536 as f64) * 0.2)));
                            j_3_9536 = j_3_9536 + 1;
                        }
                    }
                    break 'c5;
                }
                L_7060 = (vgf(&([4.0, 9.0, 0.0, 0.0, 0.0, 6.0]), q_7052.k_.get()) - ((if (q_7052.f_.get() < 1.0) { 2 } else { 0 }) as f64));;
                j_4_9537 = 0;;
                'l8: while ((j_4_9537 as f64) < L_7060) {
                    self.f_px_616_0((x_7054 - ((j_4_9537 as f64) * q_7052.s_.get())), (y_3_9540 - (j_4_9537 as f64)), &(if ((j_4_9537 < 2) && (q_7052.f_.get() == 1.0)) { c1_7062.clone() } else { c2_7063.clone() }), ((if (q_7052.f_.get() < 1.0) { 0.55 } else { 0.9 }) * (1.0 - (((j_4_9537 as f64) / L_7060) * 0.6))));
                    j_4_9537 = j_4_9537 + 1;
                }
            }
            i_5_9530 = i_5_9530 + 1;
        }
        i_6_9531 = (S_7049.sp_.r().len() - 1);;
        'l9: while (i_6_9531 >= 0) {
            'c9: {
                q_3_9534 = S_7049.sp_.r().get(i_6_9531);;
                {  let t18 = q_3_9534.get(2); let t19 = (t18 + (k_7048.dt_.get() * 3.6)); q_3_9534.set(2, t19);  };
                f_7061 = q_3_9534.get(2);;
                if (f_7061 > 1.0) {
                    let _ = S_7049.sp_.r().splice((i_6_9531 as f64), 1.0, vec![]);
                    break 'c9;
                }
                j_5_9538 = ((self.f_clamp_2_1((i32f(q_3_9534.get(1)) | i32i(0)), 0, 63) * 128) + self.f_clamp_2_1((i32f(q_3_9534.get(0)) | i32i(0)), 0, 127));;
                if (self.g_BD_6482.r().get(j_5_9538) < (1.0 + (S_7049.d[7].get() * 1.25))) {
                    self.f_hl_618_2(((q_3_9534.get(0) - 1.0) - (f_7061 * 3.0)), q_3_9534.get(1), 2, &c1_7062, (0.8 * (1.0 - f_7061)));
                    self.f_hl_618_2((q_3_9534.get(0) + (f_7061 * 3.0)), q_3_9534.get(1), 2, &c1_7062, (0.8 * (1.0 - f_7061)));
                } else {
                    self.f_px_616_0(((q_3_9534.get(0) - 1.0) - (f_7061 * 2.0)), ((q_3_9534.get(1) - 1.0) - f_7061), &c1_7062, (0.75 * (1.0 - f_7061)));
                    self.f_px_616_0(((q_3_9534.get(0) + 1.0) + (f_7061 * 2.0)), ((q_3_9534.get(1) - 1.0) - f_7061), &c1_7062, (0.75 * (1.0 - f_7061)));
                    if (q_3_9534.get(3) == 1.0) {
                        self.f_px_616_0(q_3_9534.get(0), ((q_3_9534.get(1) - 2.0) - (f_7061 * 2.0)), &c1_7062, (0.8 * (1.0 - f_7061)));
                    }
                }
            }
            i_6_9531 = i_6_9531 - 1;
        }
    }

    fn f_anon_994(&self, c_7082: &R<S9>, o_7083: &R<S0>) {
        let mut k_7084: R<S12> = <R<S12>>::u();
        let mut t_7085: f64 = f64::NAN;
        let mut S_7086: R<S8> = <R<S8>>::u();
        let mut i_7087: i64 = 0;
        let mut j_7088: i64 = 0;
        let mut n_7089: f64 = f64::NAN;
        let mut q_7090: [f64; 3] = <[f64; 3]>::u();
        let mut v_7091: f64 = f64::NAN;
        let mut on_7092: f64 = f64::NAN;
        let mut fresh_7093: bool = false;
        let mut w_7094: Ta<f64> = <Ta<f64>>::u();
        let mut e_7095: f64 = f64::NAN;
        let mut dt_7096: f64 = f64::NAN;
        let mut Q_7098: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ww_7099: Ta<f64> = <Ta<f64>>::u();
        let mut a0_7100: f64 = f64::NAN;
        let mut a1_7101: f64 = f64::NAN;
        let mut a2_7102: f64 = f64::NAN;
        let mut SQ_7103: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7104: f64 = f64::NAN;
        let mut gq_7105: Arr<f64> = <Arr<f64>>::u();
        let mut sf_7106: R<S13> = <R<S13>>::u();
        let mut fq_7107: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9552: i64 = 0;
        let mut i_3_9553: i64 = 0;
        let mut i_4_9554: i64 = 0;
        let mut i_5_9555: i64 = 0;
        let mut i_6_9556: i64 = 0;
        let mut v_2_9557: i64 = 0;
        let mut v_3_9558: f64 = f64::NAN;
        let mut v_4_9559: f64 = f64::NAN;
        let mut v_5_9560: f64 = f64::NAN;
        let mut v_6_9561: f64 = f64::NAN;
        let mut v_7_9562: f64 = f64::NAN;
        let mut v_8_9563: f64 = f64::NAN;
        let mut v_9_9564: f64 = f64::NAN;
        let mut q_2_9570: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9571: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_9573: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9574: R<S14> = <R<S14>>::u();
        k_7084 = self.f_wk_88(&c_7082, &o_7083);
        t_7085 = k_7084.t_.get();
        S_7086 = c_7082.st_.r().cm9_.get();
        on_7092 = (if (o_7083.page_.get().some() && !((self.g_IX_6461.dg(o_7083.page_.get())).is_nan())) { self.g_IX_6461.dg(o_7083.page_.get()) } else { ((if k_7084.storm_.get() { 11 } else { (if k_7084.snow_.get() { 9 } else { (if k_7084.rain_.get() { 5 } else { (if k_7084.cloudy_.get() { 3 } else { (if (o_7083.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7093 = !S_7086.clone().some();
        k_7084.fl_.set(0.0);;
        self.f_country_954();
        if !S_7086.clone().some() {
            S_7086 = { let t0 = c_7082.st_.get(); let t1 = { let t2: f64 = on_7092; let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: Ta<f64> = Ta::<f64>::new(12.0); let t6: f64 = 99.0; let t7: f64 = 1e-9; let t8: f64 = k_7084.el_.get(); let t9: f64 = (if (on_7092 == 9.0) { 1.0 } else { 1e-9 }); let t10: f64 = (if (on_7092 == 8.0) { 1.0 } else { 1e-9 }); let t11: f64 = (if (on_7092 == 7.0) { 1.0 } else { 1e-9 }); let t12: f64 = (self.g_PUL_6524.getf(on_7092) + 1e-9); let t13: Ta<f64> = Ta::<f64>::new(6.0); let t14: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t15: Arr<R<S19>> = <Arr<R<S19>>>::u(); let t16: f64 = 0.0; let t17: f64 = 1e-9; let t18: Ta<f64> = Ta::<f64>::new((self.g_FL_6501.len() as f64)); let t19: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t20: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t21: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t22: f64 = 18.5; let t23: f64 = (-30.5); let t24: f64 = (self.g_SHD_6530.getf(on_7092) + 1e-9); let t25: f64 = (self.g_POO_6531.getf(on_7092) + 1e-9); let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 1e-9; let t31: f64 = self.g_WSP_6527.getf(on_7092); let t32: f64 = 1e-9; let t33: f64 = 1e-9; let t34: f64 = 24.5; let t35: f64 = 1e-9; let t36: f64 = 2.5; let t37: f64 = 0.0; let t38: f64 = 1e-9; let t39: f64 = 80.0; let t40: f64 = 20.0; let t41: f64 = 1e-9; let t42: f64 = 0.0; let t43: f64 = 0.0; let t44: f64 = -1.0; let t45: f64 = 0.0; let t46: f64 = 75.0; let t47: f64 = 1e-9; let t48: f64 = 1e-9; let t49: f64 = (self.g_DRO_6529.getf(on_7092) + 1e-9); let t50: f64 = 1e-9; let t51: f64 = 0.0; let t52: Ta<f32> = Ta::<f32>::new((((128 * 44) * 3) as f64)); let t53: R<S13> = <R<S13>>::u(); let t54: f64 = 0.0; let t55: f64 = 1.0; let t56: R<S21> = <R<S21>>::u(); let t57: R<S21> = <R<S21>>::u(); let t58: R<S21> = <R<S21>>::u(); let t59: f64 = 0.0; let t60: f64 = 0.0; let t61: f64 = f64::NAN; let t62: f64 = f64::NAN; let t63: f64 = 1.0; R::new(S8 { d: [Cell::new(t2), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t16), Cell::new(t17), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t54), Cell::new(t55), Cell::new(t59), Cell::new(t60), Cell::new(t61), Cell::new(t62), Cell::new(t63)], x: Default::default(), w_: JC::new(t3), v_: JC::new(t4), gw_: JC::new(t5), I_: JC::new(t13), sp_: JC::new(t14), dp_: JC::new(t15), hit_: JC::new(t18), lf_: JC::new(t19), G_: JC::new(t20), NL_: JC::new(t21), kb_: JC::new(t52), sfr_: JC::new(t53), A_: JC::new(t56), B_: JC::new(t57), N_: JC::new(t58) }) }; t0.cm9_.set(t1.clone()); t1 };;
            { let t67 = S_7086.w_.get(); let t68 = on_7092; let t69 = { let t64 = S_7086.v_.get(); let t65 = on_7092; let t66 = 1; t64.setif(t65, t66); t66 }; t67.setif(t68, t69); };
            S_7086.gw_.r().setif((if (on_7092 == 9.0) { 3.0 } else { on_7092 }), 1);;
            S_7086.d[16].set((if (on_7092 == 2.0) { 1.0 } else { (if (on_7092 == 11.0) { 1.15 } else { 0.0 }) }));;
        }
        if !same(S_7086.d[0].get(), on_7092) {
            S_7086.d[0].set(on_7092);;
            S_7086.d[1].set(0.0);;
        }
        {  let t70 = S_7086.d[1].get(); let t71 = (t70 + k_7084.dt_.get()); S_7086.d[1].set(t71);  };
        w_7094 = S_7086.w_.get();
        e_7095 = (1.0 - m::exp(((-k_7084.dt_.get()) * 0.5)));
        dt_7096 = k_7084.dt_.get();
        i_7087 = 0;;
        'l1: while (i_7087 < 12) {
            { let t72 = S_7086.v_.get(); let t73 = i_7087; let t74 = t72.get(t73); let t75 = (t74 + ((((if ((i_7087 as f64) == on_7092) { 1 } else { 0 }) as f64) - S_7086.v_.r().get(i_7087)) * e_7095)); t72.set(t73, t75);  };
            { let t76 = i_7087; let t77 = w_7094.get(t76); let t78 = (t77 + ((S_7086.v_.r().get(i_7087) - w_7094.get(i_7087)) * e_7095)); w_7094.set(t76, t78);  };
            if ((on_7092 != 9.0) && (S_7086.d[1].get() > 3.0)) {
                { let t79 = S_7086.gw_.get(); let t80 = i_7087; let t81 = t79.get(t80); let t82 = (t81 + ((((if ((i_7087 as f64) == on_7092) { 1 } else { 0 }) as f64) - S_7086.gw_.r().get(i_7087)) * (1.0 - m::exp(((-dt_7096) * 0.28))))); t79.set(t80, t82);  };
            }
            i_7087 = i_7087 + 1;
        }
        {  let t83 = S_7086.d[3].get(); let t84 = (t83 + ((k_7084.el_.get() - S_7086.d[3].get()) * (1.0 - m::exp(((-dt_7096) * 0.35))))); S_7086.d[3].set(t84);  };
        k_7084.el_.set(S_7086.d[3].get());;
        {  let t85 = self.f_clamp_2_0(((k_7084.el_.get() - 0.12) / 0.5), 0, 1); k_7084.dw_.set(t85); };
        if (k_7084.dw_.get() > 0.996) {
            k_7084.dw_.set(1.0);;
        }
        if (k_7084.dw_.get() < 0.004) {
            k_7084.dw_.set(0.0);;
        }
        {  let t86 = (if (k_7084.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7084.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7084.nW_.set(t86); };
        if (k_7084.nW_.get() > 0.996) {
            k_7084.nW_.set(1.0);;
        }
        k_7084.uW_.set(((1.0 - k_7084.dw_.get()) - k_7084.nW_.get()));;
        k_7084.lx_.set(((((-0.72) * k_7084.dw_.get()) - (0.95 * k_7084.uW_.get())) + (0.8 * k_7084.nW_.get())));;
        k_7084.ly_.set(((((-0.7) * k_7084.dw_.get()) + (0.12 * k_7084.uW_.get())) - (0.6 * k_7084.nW_.get())));;
        self.f_go_995(Sym(137), ((if (on_7092 == 9.0) { 1 } else { 0 }) as f64), 0.075, (if (on_7092 == 9.0) { 5.0 } else { 2.5 }), &S_7086, dt_7096);
        self.f_go_995(Sym(138), ((if (on_7092 == 8.0) { 1 } else { 0 }) as f64), 0.08, (if (on_7092 == 8.0) { 5.0 } else { 2.5 }), &S_7086, dt_7096);
        self.f_go_995(Sym(139), ((if (on_7092 == 7.0) { 1 } else { 0 }) as f64), 0.09, (if (on_7092 == 7.0) { 4.5 } else { 2.5 }), &S_7086, dt_7096);
        self.f_go_995(Sym(140), self.g_PUL_6524.getf(on_7092), (if (on_7092 == 6.0) { 0.08 } else { 0.05 }), 4.0, &S_7086, dt_7096);
        self.f_go_995(Sym(141), self.g_DRO_6529.getf(on_7092), 0.08, 3.0, &S_7086, dt_7096);
        self.f_go_995(Sym(142), self.g_SHD_6530.getf(on_7092), 0.06, f64::NAN, &S_7086, dt_7096);
        self.f_go_995(Sym(143), self.g_WSP_6527.getf(on_7092), 0.12, 2.0, &S_7086, dt_7096);
        v_7091 = self.g_CLO_6528.getf(on_7092);;
        if (k_7084.nW_.get() > 0.4) {
            v_7091 = 1.0;;
        } else {
            if (k_7084.uW_.get() > 0.5) {
                v_7091 = m::max(v_7091, 0.62);;
            }
        }
        if (S_7086.d[4].get() > 0.25) {
            v_7091 = 1.0;;
        }
        if fresh_7093 {
            S_7086.d[36].set(v_7091);;
        }
        {  let t87 = S_7086.d[36].get(); let t88 = (t87 + self.f_clamp_2_2((v_7091 - S_7086.d[36].get()), ((-0.09) * dt_7096), (0.09 * dt_7096))); S_7086.d[36].set(t88);  };
        v_2_9557 = (if ((((k_7084.dw_.get() < 0.7) || (on_7092 == 6.0)) || (on_7092 == 11.0)) || (on_7092 == 5.0)) { 1 } else { 0 });;
        if fresh_7093 {
            S_7086.d[38].set((v_2_9557 as f64));;
        }
        {  let t89 = S_7086.d[38].get(); let t90 = (t89 + self.f_clamp_2_2(((v_2_9557 as f64) - S_7086.d[38].get()), ((-0.4) * dt_7096), (0.4 * dt_7096))); S_7086.d[38].set(t90);  };
        {  let t91 = S_7086.d[16].get(); let t92 = (t91 + ((((w_7094.get(2) + (w_7094.get(11) * 1.15)) + (w_7094.get(7) * 0.15)) - S_7086.d[16].get()) * m::min(1.0, dt_7096))); S_7086.d[16].set(t92);  };
        {  let t93 = S_7086.d[14].get(); let t94 = (t93 + (dt_7096 * (0.16 + (S_7086.d[16].get() * 0.75)))); S_7086.d[14].set(t94);  };
        v_3_9558 = ((((0.55 + (0.45 * S_7086.d[16].get())) - (0.3 * (((w_7094.get(3) + w_7094.get(5)) + w_7094.get(8)) + w_7094.get(4)))) - (0.2 * w_7094.get(6))) + (0.1 * w_7094.get(0)));;
        S_7086.d[15].set(v_3_9558);;
        {  let t95 = self.f_smooth01_150_1(self.f_gust_964_0(&S_7086, 14, 50), 0.36, 0.7); S_7086.d[17].set(t95); };
        {  let t96 = S_7086.d[2].get(); let t97 = (t96 + (dt_7096 * (((0.085 + (w_7094.get(0) * 0.05)) + (w_7094.get(2) * 0.04)) + (w_7094.get(11) * 0.06)))); S_7086.d[2].set(t97);  };
        {  let t98 = S_7086.d[10].get(); let t99 = (t98 + (dt_7096 * (5.5 + (S_7086.d[16].get() * 9.0)))); S_7086.d[10].set(t99);  };
        if (S_7086.d[10].get() > 196.0) {
            {  let t100 = S_7086.d[10].get(); let t101 = (t100 - 260.0); S_7086.d[10].set(t101);  };
        }
        {  let t102 = S_7086.d[11].get(); let t103 = (t102 + (dt_7096 * (5.5 + (S_7086.d[16].get() * 9.0)))); S_7086.d[11].set(t103);  };
        if (S_7086.d[11].get() > 138.0) {
            {  let t104 = S_7086.d[11].get(); let t105 = (t104 - 212.0); S_7086.d[11].set(t105);  };
        }
        {  let t106 = S_7086.d[18].get(); let t107 = (t106 + (dt_7096 * S_7086.d[19].get())); S_7086.d[18].set(t107);  };
        {  let t108 = S_7086.d[20].get(); let t109 = (t108 + (dt_7096 * (0.7 + (S_7086.d[19].get() * 0.9)))); S_7086.d[20].set(t109);  };
        {  let t110 = S_7086.d[21].get(); let t111 = (t110 + (dt_7096 * (1.0 + S_7086.d[16].get()))); S_7086.d[21].set(t111);  };
        {  let t112 = S_7086.d[23].get(); let t113 = (t112 + (dt_7096 * 0.007)); S_7086.d[23].set(t113);  };
        {  let t114 = S_7086.d[22].get(); let t115 = (t114 + (dt_7096 * 7.0)); S_7086.d[22].set(t115);  };
        if (S_7086.d[22].get() > 200.0) {
            S_7086.d[22].set(-30.0);;
        }
        i_2_9552 = 0;;
        'l2: while (i_2_9552 < self.g_FL_6501.len()) {
            { let t116 = S_7086.hit_.get(); let t117 = i_2_9552; let t118 = t116.get(t117); let t119 = (t118 * m::exp(((-dt_7096) * 5.0))); t116.set(t117, t119);  };
            i_2_9552 = i_2_9552 + 1;
        }
        if (((on_7092 == 5.0) || (on_7092 == 6.0)) || (on_7092 == 11.0)) {
            S_7086.d[30].set(m::min(10.0, (S_7086.d[30].get() + dt_7096)));;
            S_7086.d[32].set(-1.0);;
            S_7086.d[35].set(m::min(1.0, (S_7086.d[30].get() / 10.0)));;
        } else {
            if ((on_7092 > 1.0) || (k_7084.nW_.get() > 0.05)) {
                S_7086.d[30].set(0.0);;
                S_7086.d[32].set(-1.0);;
            } else {
                if (S_7086.d[30].get() >= 9.0) {
                    S_7086.d[32].set(0.0);;
                    S_7086.d[34].set((if tr(S_7086.d[31].get()) { 34.0 } else { (65.0 + (self.rng.next() * 20.0)) }));;
                }
                S_7086.d[30].set(0.0);;
            }
        }
        if (on_7092 == 11.0) {
            S_7086.d[31].set(1.0);;
        } else {
            if ((on_7092 == 5.0) || (on_7092 == 6.0)) {
                S_7086.d[31].set(0.0);;
            }
        }
        if (S_7086.d[32].get() >= 0.0) {
            {  let t120 = S_7086.d[32].get(); let t121 = (t120 + dt_7096); S_7086.d[32].set(t121);  };
            if (S_7086.d[32].get() > (S_7086.d[34].get() + 9.0)) {
                S_7086.d[32].set(-1.0);;
            }
        }
        {  let t122 = self.f_clamp_2_0((S_7086.d[33].get() + (dt_7096 * (if ((S_7086.d[32].get() > 6.0) && !tr(S_7086.d[31].get())) { 0.17 } else { (if (on_7092 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0, 1); S_7086.d[33].set(t122); };
        v_4_9559 = (if ((S_7086.d[32].get() >= 0.0) && (S_7086.d[32].get() < 34.0)) { (0.38 * (1.0 - k_7084.nW_.get())) } else { self.g_POO_6531.getf(on_7092) });;
        {  let t123 = S_7086.d[13].get(); let t124 = (t123 + self.f_clamp_2_2((v_4_9559 - S_7086.d[13].get()), ((-0.05) * dt_7096), (0.05 * dt_7096))); S_7086.d[13].set(t124);  };
        Q_7098 = Arr::<Arr<f64>>::of(vec![]);
        j_7088 = 0;;
        'l3: while (j_7088 < 12) {
            a0_7100 = { let a_ = { let a_ = 1e-7; a2_7102 = a_; a_ }; a1_7101 = a_; a_ };;
            ww_7099 = (if (j_7088 > 7) { S_7086.gw_.get() } else { w_7094.clone() });;
            i_3_9553 = 0;;
            'l4: while (i_3_9553 < 12) {
                if (ww_7099.get(i_3_9553) > 0.002) {
                    n_7089 = ww_7099.get(i_3_9553);;
                    q_7090 = self.g_PD_6462.at(i_3_9553).get(j_7088);;
                    v_5_9560 = (n_7089 * k_7084.dw_.get());;
                    a0_7100 = (a0_7100 + (q_7090[0] * v_5_9560));;
                    a1_7101 = (a1_7101 + (q_7090[1] * v_5_9560));;
                    a2_7102 = (a2_7102 + (q_7090[2] * v_5_9560));;
                    q_2_9570 = self.g_PU_6463.at(i_3_9553).get(j_7088);;
                    v_6_9561 = (n_7089 * k_7084.uW_.get());;
                    a0_7100 = (a0_7100 + (q_2_9570[0] * v_6_9561));;
                    a1_7101 = (a1_7101 + (q_2_9570[1] * v_6_9561));;
                    a2_7102 = (a2_7102 + (q_2_9570[2] * v_6_9561));;
                    q_3_9571 = self.g_PN_6464.at(i_3_9553).get(j_7088);;
                    v_7_9562 = (n_7089 * k_7084.nW_.get());;
                    a0_7100 = (a0_7100 + (q_3_9571[0] * v_7_9562));;
                    a1_7101 = (a1_7101 + (q_3_9571[1] * v_7_9562));;
                    a2_7102 = (a2_7102 + (q_3_9571[2] * v_7_9562));;
                }
                i_3_9553 = i_3_9553 + 1;
            }
            let _ = Q_7098.push(Arr::<f64>::of(vec![a0_7100, a1_7101, a2_7102]));
            j_7088 = j_7088 + 1;
        }
        SQ_7103 = Arr::of([8.0, 9.0, 10.0, 11.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut j_7112: f64 = b0_;         return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut n_7113: f64 = b0_;         return (((vgf(&self.g_PD_6462.at(9).atf(j_7112), n_7113) * k_7084.dw_.get()) + (vgf(&self.g_PU_6463.at(9).atf(j_7112), n_7113) * k_7084.uW_.get())) + (vgf(&self.g_PN_6464.at(9).atf(j_7112), n_7113) * k_7084.nW_.get()));
 });
 });
        {  let t125 = {  let t126 = 0.0; k_7084.k2_.set(t126); t126 }; k_7084.k1_.set(t125); };
        i_4_9554 = 0;;
        'l5: while (i_4_9554 < 12) {
            {  let t127 = k_7084.k1_.get(); let t128 = (t127 + ((w_7094.get(i_4_9554) * self.g_SUN9_6525.get(i_4_9554)) * k_7084.uW_.get())); k_7084.k1_.set(t128);  };
            {  let t129 = k_7084.k2_.get(); let t130 = (t129 + ((w_7094.get(i_4_9554) * self.g_MOO9_6526.get(i_4_9554)) * k_7084.nW_.get())); k_7084.k2_.set(t130);  };
            i_4_9554 = i_4_9554 + 1;
        }
        {  let t131 = self.f_mix_615(&Arr::of(vec![255.0, 212.0, 136.0]), &Q_7098.get(6), 0.4); k_7084.gold_.set(t131); };
        {  let t132 = self.f_mix_615(&self.f_mix_615(&Q_7098.get(9), &Q_7098.get(3), 0.5), &Arr::of(vec![28.0, 32.0, 56.0]), 0.2); k_7084.A1_.set(t132); };
        {  let t133 = self.f_mix_615(&self.f_mix_615(&Q_7098.get(10), &Q_7098.get(5), 0.5), &Arr::of(vec![76.0, 100.0, 176.0]), 0.4); k_7084.A2_.set(t133); };
        k_7084.b1_.set(1.04);;
        k_7084.b2_.set((0.74 + (0.1 * w_7094.get(9))));;
        k_7084.wl_.set(0.0);;
        k_7084.tc_.set(<NMap<Arr<f64>>>::of());;
        {  let t134 = self.f_T3_624(&k_7084, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7084.wt_.set(t134); };
        self.g_S9_6498.set_len(0.0);
        {  let t135 = S_7086.d[24].get(); let t136 = (t135 - dt_7096); S_7086.d[24].set(t136);  };
        if ((S_7086.d[24].get() < 0.0) && ((on_7092 == 11.0) && (w_7094.get(11) > 0.8))) {
            S_7086.d[26].set(1.0);;
            S_7086.d[24].set((6.0 + ((S_7086.d[25].get() % 3.0) * 1.3)));;
            S_7086.d[25].set(((S_7086.d[25].get() + 1.0) % 5.0));;
            S_7086.d[27].set((if (on_7092 == 10.0) { vgf(&([84.0, 74.0, 92.0, 78.0, 88.0]), S_7086.d[25].get()) } else { vgf(&([100.0, 70.0, 114.0, 88.0, 60.0]), S_7086.d[25].get()) }));;
            S_7086.d[28].set((if (on_7092 == 10.0) { vgf(&([12.0, 24.0, 9.0, 20.0, 14.0]), S_7086.d[25].get()) } else { vgf(&([10.0, 14.0, 18.0, 8.0, 12.0]), S_7086.d[25].get()) }));;
        }
        S_7086.d[26].set(m::max(0.0, (S_7086.d[26].get() - (dt_7096 * 0.62))));;
        lf_7104 = (m::sq(m::sin((S_7086.d[26].get() * 3.141592653589793))) * (w_7094.get(11) * 0.7));
        gq_7105 = self.f_C_1(&self.f_mix_615(&Arr::of(vec![255.0, 232.0, 200.0]), &Arr::of(vec![244.0, 220.0, 255.0]), k_7084.nW_.get()));
        sf_7106 = { let t137 = S_7086.sfr_.get(); if t137.some() { t137 } else { {  let t138 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(144)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(42.0), top_: Cell::new(1.0), base_: Cell::new(29.0), ground_: Cell::new(40.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([48.0, 112.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(145)) })); S_7086.sfr_.set(t138.clone()); t138 } } };
        let _ = self.f_step_599(&sf_7106, w_7094.get(10), k_7084.t_.get());
        S_7086.d[29].set((m::max(lf_7104, sf_7106.flash_.get()) * 0.8));;
        v_8_9563 = self.f_smooth01_150_1(w_7094.get(10), 0.02, 0.85);;
        if (on_7092 == 10.0) {
            S_7086.d[41].set(1.0);;
        } else {
            if (v_8_9563 > 0.995) {
                S_7086.d[41].set(-1.0);;
            }
        }
        S_7086.d[40].set(((if (v_8_9563 < 0.005) { 0 } else { i64f(m::round((v_8_9563 * ((if (S_7086.d[41].get() < 0.0) { (-130) } else { 96 }) as f64)))) }) as f64));;
        if (fresh_7093 || ((i32f(S_7086.d[39].get()) & i32i(1)) != 0)) {
            self.f_cfield_949(&S_7086, &k_7084);
        }
        if (fresh_7093 || !((i32f(S_7086.d[39].get()) & i32i(1)) != 0)) {
            self.f_heavens_983(&k_7084, &S_7086, &Q_7098, lf_7104, &gq_7105);
            self.f_keep_991(&S_7086.kb_.get(), 44, f64::NAN);
        } else {
            self.f_keep_991(&S_7086.kb_.get(), 44, 1.0);
        }
        {  let t139 = S_7086.d[39].get(); let n_ = t139 + 1.0; S_7086.d[39].set(n_);  };
        self.f_lands_962(&k_7084, &S_7086, &Q_7098, &SQ_7103);
        q_5_9573 = self.f_mix_615(&Q_7098.get(4), &Q_7098.get(5), 0.35);;
        self.f_paint_963(&S_7086, 30, 64);
        v_9_9564 = ((((w_7094.get(5) * 0.8) + (w_7094.get(6) * 0.6)) + (w_7094.get(8) * 0.5)) + (w_7094.get(11) * 0.8));;
        self.f_veil_984(&k_7084, &q_5_9573, (96.0 + (m::sin((t_7085 * 0.1)) * 16.0)), 24, 32, 47, (w_7094.get(7) * 0.7), (-0.35));
        self.f_veil_984(&k_7084, &q_5_9573, ((((t_7085 * 3.4) + 30.0) % 190.0) - 30.0), 17, 16, 47, v_9_9564, (-0.35));
        self.f_veil_984(&k_7084, &q_5_9573, ((((t_7085 * 3.4) + 125.0) % 190.0) - 30.0), 13, 16, 47, (v_9_9564 * 0.85), (-0.35));
        self.f_train_968(&k_7084, &S_7086, &Q_7098);
        self.f_waves_965(&k_7084, &S_7086, &Q_7098);
        self.f_stream_967(&k_7084, &S_7086, &Q_7098, &SQ_7103);
        self.f_lying_986(&k_7084, &S_7086, &Q_7098);
        if (S_7086.d[7].get() > 0.2) {
            self.f_spill_987(&k_7084, &S_7086, &Q_7098);
        }
        fq_7107 = self.f_mix_615(&Q_7098.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.1 * k_7084.dw_.get()));
        self.f_fog_985(&k_7084, &fq_7107, (w_7094.get(4) * 0.9), 38.0, 52, 3, 0.012, 7);
        if (k_7084.dw_.get() < 0.9) {
            self.f_fog_985(&k_7084, &self.f_mix_615(&Q_7098.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12), (((((w_7094.get(0) * 0.5) + (w_7094.get(1) * 0.35)) + (w_7094.get(9) * 0.3)) + (w_7094.get(3) * 0.3)) * (1.0 - k_7084.dw_.get())), 42.5, 50, 9, 0.01, 4);
        }
        self.f_longs_990(&k_7084, &S_7086, &Q_7098);
        self.f_poplar_969(&k_7084, &S_7086, &Q_7098, 17, 25, 2.6, 1.3);
        self.f_poplar_969(&k_7084, &S_7086, &Q_7098, 4, 21, 3.0, 4.1);
        self.f_smoke_973(&k_7084, &S_7086, &Q_7098);
        self.f_house_970(&k_7084, &S_7086, &Q_7098);
        self.f_mill_972(&k_7084, &S_7086, &Q_7098);
        self.f_wallfront_998(&k_7084, &S_7086);
        self.f_fog_985(&k_7084, &fq_7107, (w_7094.get(4) * 0.95), 43.0, 63, 17, 0.016, 7);
        self.f_shades_966(&k_7084, &S_7086, &Q_7098);
        i_5_9555 = 0;;
        'l6: while (i_5_9555 < self.g_S9_6498.len()) {
            q_6_9574 = self.g_S9_6498.get(i_5_9555);;
            self.f_halo_621_1(q_6_9574._0_.get(), q_6_9574._1_.get(), q_6_9574._2_.get(), &q_6_9574._3_.get(), q_6_9574._4_.get());
            i_5_9555 = i_5_9555 + 1;
        }
        if ((S_7086.d[38].get() > 0.05) && (k_7084.dw_.get() < 0.8)) {
            i_6_9556 = 0;;
            'l7: while (i_6_9556 < 5) {
                self.f_hl_618_0(((39.0 + (m::sin(((t_7085 * 1.4) + ((i_6_9556 as f64) * 1.9))) * 1.6)) + ((i32i(i_6_9556) & i32i(1)) as f64)), (54 + i_6_9556), (5 - (i_6_9556 % 3)), &Arr::of(vec![255.0, 200.0, 104.0]), ((((0.55 * S_7086.d[38].get()) * (1.0 - k_7084.dw_.get())) * (1.0 - (w_7094.get(4) * 0.7))) * ((if (self.g_BD_6482.r().get((((54 + i_6_9556) * 128) + 42)) < (1.0 + S_7086.d[7].get())) { 1 } else { 0 }) as f64)));
                i_6_9556 = i_6_9556 + 1;
            }
        }
        self.f_grass_975(&k_7084, &S_7086, &Q_7098);
        self.f_flowers_974(&k_7084, &S_7086, &Q_7098);
        self.f_drift_977(&k_7084, &S_7086);
        self.f_fall_989(&k_7084, &S_7086);
    }

    fn f___frame_1000(&self, op_7121: f64, t_7122: f64, dt_7123: f64, tod_7124: Sym, wx_7125: Sym, wind_7126: f64, page_7127: Sym, haze_7128: f64, lights_7129: bool, k_7130: f64, tt_7131: f64, p_7132: f64) {
        let mut o_7133: R<S0> = <R<S0>>::u();
        let mut a_7134: R<S1> = <R<S1>>::u();
        let mut q_7135: R<S2> = <R<S2>>::u();
        let mut q_2_9578: R<S2> = <R<S2>>::u();
        let mut q_4_9580: R<S2> = <R<S2>>::u();
        let mut a_2_9581: R<S1> = <R<S1>>::u();
        let mut a_3_9582: R<S1> = <R<S1>>::u();
        let mut a_4_9583: R<S1> = <R<S1>>::u();
        if (op_7121 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), cm9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7133 = R::new(S0 { tod_: Cell::new(tod_7124), wx_: Cell::new(wx_7125), wind_: Cell::new(wind_7126), haze_: Cell::new(haze_7128), lights_: Cell::new(lights_7129), future_: Cell::new(wx_7125), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7127) });
        self.g___c_308.t_.set(t_7122);;
        self.g___c_308.dt_.set(dt_7123);;
        if (op_7121 == 1.0) {
            q_7135 = self.f_evCtx_154(&o_7133, &self.g___c_308);;
            a_7134 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7130)), t0_: Cell::new(t_7122), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7131), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7134.clone());;
            if (a_7134.d_.r().start_.get()).some() {
                self.call0((a_7134.d_.r().start_.get()), &a_7134.clone(), &q_7135.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7134.skip_.get());;
            self.g___dur_311.set(a_7134.dur_.get());;
            if a_7134.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7121 == 2.0) {
            a_2_9581 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9581.clone().some() {
                a_2_9581.tt_.set(tt_7131);;
                a_2_9581.p_.set(p_7132);;
                if (a_2_9581.d_.r().draw_.get()).some() {
                    q_2_9578 = self.f_evCtx_154(&o_7133, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9581.d_.r().draw_.get()), &a_2_9581.clone(), &q_2_9578.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7121 == 3.0) {
            a_3_9582 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9582.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9582.d_.r().end_.get()).some() {
                    q_4_9580 = self.f_evCtx_154(&o_7133, &self.g___c_308);;
                    self.call2((a_3_9582.d_.r().end_.get()), &a_3_9582.clone(), &q_4_9580.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9583 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9583.clone().some() {
            a_4_9583.tt_.set(tt_7131);;
            a_4_9583.p_.set(p_7132);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_994(&self.g___c_308, &o_7133);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_3(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_4(p_1389, b_1391, 1)));
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7174: i64 = 0;
        let mut y_2_7175: i64 = 0;
        let mut c_2_7176: Arr<f64> = <Arr<f64>>::u();
        x_2_7174 = x_367;;
        y_2_7175 = y_368;;
        if (((((x_2_7174 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7174 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7175 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7175 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7176 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7175 * 128) + x_2_7174) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7176.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7176.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7176.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7176.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7176.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7176.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7571: i64 = 0;
        let mut y_2_7572: i64 = 0;
        x_2_7571 = i64f(m::floor(x_1316));;
        y_2_7572 = i64f(m::floor(y_1317));;
        if ((((x_2_7571 < 0) || (y_2_7572 < 0)) || (x_2_7571 >= 128)) || (y_2_7572 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7572 * 128) + x_2_7571)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7571, y_2_7572, &col_1318, a_1319);
    }

    fn f_er_142(&self, x_1320: f64, y_1321: f64, w_1322: i64, h_1323: i64, col_1324: &Arr<f64>, a_1325: f64) {
        let mut j_1326: i64 = 0;
        let mut i_1327: i64 = 0;
        j_1326 = 0;
        'l1: while (j_1326 < h_1323) {
            i_1327 = 0;
            'l2: while (i_1327 < w_1322) {
                self.f_ep_141((x_1320 + (i_1327 as f64)), (y_1321 + (j_1326 as f64)), &col_1324, a_1325);
                i_1327 = i_1327 + 1;
            }
            j_1326 = j_1326 + 1;
        }
    }

    fn f_anon_993(&self, e_7076: &R<S1>, q_7077: &R<S2>) {
        let mut x_7078: f64 = f64::NAN;
        let mut y_7079: f64 = f64::NAN;
        let mut i_7080: i64 = 0;
        let mut a_7081: f64 = f64::NAN;
        x_7078 = (-8.0 + (e_7076.p_.get() * 70.0));
        y_7079 = (26.0 - (e_7076.p_.get() * 13.0));
        a_7081 = self.f_env_151(e_7076.p_.get(), 0.05, 0.85);
        i_7080 = 3;;
        'l1: while (i_7080 < 26) {
            self.f_ep_141((x_7078 - (i_7080 as f64)), (y_7079 + ((i_7080 as f64) * 0.186)), &Arr::of(vec![255.0, 255.0, 255.0]), ((a_7081 * 0.7) * (1.0 - ((i_7080 as f64) / 26.0))));
            i_7080 = i_7080 + 1;
        }
        self.f_er_142((x_7078 - 2.0), y_7079, 4, 1, &Arr::of(vec![255.0, 255.0, 255.0]), a_7081);
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            993 => { self.f_anon_993(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_958(&self, x_6677: f64) -> f64 {
        return (self.g_HX_6481.r().getf(x_6677) + 1.0);
    }

    fn f_anon_959(&self, x_6678: f64) -> f64 {
        return ((51 + (if (x_6678 < 9.0) { 1 } else { 0 })) as f64);
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            958 => self.f_anon_958(a0_),
            959 => self.f_anon_959(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_anon_980(&self) -> R<S25> {
        let mut J_6961: R<S21> = <R<S21>>::u();
        let mut y_6962: i64 = 0;
        let mut x_6963: i64 = 0;
        let mut m_6964: R<S25> = <R<S25>>::u();
        let mut L_6965: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        J_6961 = self.f_cinit_947();
        m_6964 = R::new(S25 { a_: JC::new(Ta::<f32>::new(((74 * 24) as f64))), v_: JC::new(<Ta<f32>>::u()), u_: JC::new(<Ta<f32>>::u()), ngt_: JC::new(<Ta<f32>>::u()) });
        L_6965 = Arr::<[f64; 4]>::of(vec![[34.0, 13.0, 13.0, 7.0], [44.0, 11.0, 10.0, 7.0], [24.0, 17.0, 12.0, 5.0], [54.0, 16.0, 12.0, 6.0], [40.0, 19.0, 20.0, 5.0], [62.0, 19.0, 9.0, 3.0], [14.0, 20.0, 10.0, 2.5], [30.0, 9.0, 6.0, 4.0]]);
        {  let t0 = (Ta::<f32>::new(48.0)).fill(-99.0, f64::NAN, f64::NAN); J_6961.L_.set(t0); };
        y_6962 = 0;;
        'l1: while (y_6962 < 8) {
            J_6961.L_.r().put_arr(&Arr::of(L_6965.get(y_6962).to_vec()), ((y_6962 * 4) as f64));
            y_6962 = y_6962 + 1;
        }
        y_6962 = 8;;
        'l2: while (y_6962 < 12) {
            J_6961.L_.r().put_arr(&Arr::of([-99.0, -99.0, 1.0, 1.0].to_vec()), ((y_6962 * 4) as f64));
            y_6962 = y_6962 + 1;
        }
        J_6961.p_.set(Arr::<f64>::of(vec![0.85, 1.3, 0.8, 0.5, 22.0]));;
        J_6961.up_.set(3.0);;
        J_6961.cx_.set(36.0);;
        (Arr::<R<S27>>::of(vec![R::new(S27 { _0_: Cell::new(Sym(120)), _1_: Cell::new((-0.72)), _2_: Cell::new((-0.7)) }), R::new(S27 { _0_: Cell::new(Sym(119)), _1_: Cell::new((-0.9)), _2_: Cell::new(0.3) }), R::new(S27 { _0_: Cell::new(Sym(150)), _1_: Cell::new(0.8), _2_: Cell::new((-0.6)) })])).for_each(|b0_: R<S27>, b1_: i64| { let mut q_6966: R<S27> = b0_;         let mut T__6967: Ta<f32> = <Ta<f32>>::u();
        J_6961.lx_.set(q_6966._1_.get());;
        J_6961.ly_.set(q_6966._2_.get());;
        y_6962 = 0;;
        'l3: while (y_6962 < 44) {
            self.f_crow_945(&J_6961, (y_6962 as f64));
            y_6962 = y_6962 + 1;
        }
        y_6962 = 0;;
        'l4: while (y_6962 < 44) {
            self.f_ctone_946(&J_6961, (y_6962 as f64));
            y_6962 = y_6962 + 1;
        }
        T__6967 = Ta::<f32>::new(((74 * 24) as f64));
        if (q_6966._0_.get() == Sym(120)) {
            m_6964.v_.set(T__6967.clone());;
        } else {
            if (q_6966._0_.get() == Sym(119)) {
                m_6964.u_.set(T__6967.clone());;
            } else {
                m_6964.ngt_.set(T__6967.clone());;
            }
        }
        y_6962 = 0;;
        'l5: while (y_6962 < 24) {
            x_6963 = 0;;
            'l6: while (x_6963 < 74) {
                { let t1 = ((y_6962 * 74) + x_6963); let t2 = self.f_clamp_2_3(((J_6961.v_.r().get(((y_6962 * 128) + x_6963)) + 0.12) - ((0.max((y_6962 - 14)) as f64) * 0.03)), 0, 0.99); T__6967.set(t1, t2); };
                { let t3 = m_6964.a_.get(); let t4 = ((y_6962 * 74) + x_6963); let t5 = (J_6961.a_.r().get(((y_6962 * 128) + x_6963)) * self.f_clamp_2_0((((24 - y_6962) as f64) / 3.0), 0, 1)); t3.set(t4, t5); };
                x_6963 = x_6963 + 1;
            }
            y_6962 = y_6962 + 1;
        }
 });
        return m_6964.clone();
    }

    fn call4(&self, f_: u16) -> R<S25> {
        match f_ {
            980 => self.f_anon_980(),
            _ => undef_fn(f_),
        }
    }
}
