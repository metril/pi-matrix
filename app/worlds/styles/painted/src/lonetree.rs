// Converted from the JS world "lonetree" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lonetree.bin");
static BLOBS: [&[u8]; 16] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/d2466a9f9c.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("birds", 500.0, 12.0).ok(|q| !q.night && !q.storm),
    EvDef::new("geese", 700.0, 16.0).ok(|q| !q.night && !q.storm),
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
    b_: JC<Arr<[f64; 4]>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r), b_: Ld::ld(r) } } }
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
    lt10_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), lt10_: Ld::ld(r) } } }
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
    /// on ct ca up el cov fw den wn gu wp wf0 fx fa gust cx sag wet bt bw hold lt lnx ln9 lx ly win sm wt ct0 px ice am ln lfl dto need bs fr cy cy2 td fresh
    d: [Cell<f64>; 43],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    I_: JC<Arr<f64>>,
    lv_: JC<Arr<Arr<f64>>>,
    kb_: JC<Ta<f32>>,
    fl_: JC<Arr<R<S20>>>,
    A_: JC<R<S21>>,
    B_: JC<R<S21>>,
    N_: JC<R<S21>>,
    dp_: JC<Arr<R<S22>>>,
    sp_: JC<Arr<Arr<f64>>>,
    owl_: JC<R<S23>>,
    rel_: JC<R<S24>>,
    sfr_: JC<R<S13>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), I_: Ld::ld(r), lv_: Ld::ld(r), kb_: Ld::ld(r), fl_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), N_: Ld::ld(r), dp_: Ld::ld(r), sp_: Ld::ld(r), owl_: Ld::ld(r), rel_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 43] = [Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(137), Sym(138), Sym(139), Sym(140), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(141), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 137 => Some(5), 138 => Some(6), 139 => Some(7), 140 => Some(8), 177 => Some(9), 178 => Some(10), 179 => Some(11), 180 => Some(12), 181 => Some(13), 182 => Some(14), 183 => Some(15), 184 => Some(16), 185 => Some(17), 186 => Some(18), 187 => Some(19), 188 => Some(20), 189 => Some(21), 190 => Some(22), 191 => Some(23), 192 => Some(24), 193 => Some(25), 194 => Some(26), 195 => Some(27), 196 => Some(28), 197 => Some(29), 198 => Some(30), 141 => Some(31), 199 => Some(32), 200 => Some(33), 201 => Some(34), 202 => Some(35), 203 => Some(36), 204 => Some(37), 205 => Some(38), 206 => Some(39), 207 => Some(40), 208 => Some(41), 209 => Some(42), _ => None } }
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
    gu_: Cell<f64>,
    Qq_: JC<Arr<Arr<f64>>>,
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
    sc_: JC<Arr<f64>>,
    Q_: JC<Arr<R<S14>>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), gu_: Ld::ld(r), Qq_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), gold_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), wl_: Ld::ld(r), tc_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), Q_: Ld::ld(r) } } }
pub struct S13 {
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
static K_S18: [Sym; 12] = [Sym(136), Sym(210), Sym(211), Sym(212), Sym(213), Sym(133), Sym(214), Sym(215), Sym(216), Sym(135), Sym(217), Sym(134)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 210 => Some(1), 211 => Some(2), 212 => Some(3), 213 => Some(4), 133 => Some(5), 214 => Some(6), 215 => Some(7), 216 => Some(8), 135 => Some(9), 217 => Some(10), 134 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    nx_: Cell<f64>,
    ny_: Cell<f64>,
    m_: Cell<f64>,
    bk_: Cell<bool>,
    r_: Cell<f64>,
    th_: Cell<f64>,
    e_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), nx_: Ld::ld(r), ny_: Ld::ld(r), m_: Ld::ld(r), bk_: Ld::ld(r), r_: Ld::ld(r), th_: Ld::ld(r), e_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    l_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), l_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S21 {
    h_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    L_: JC<Ta<f32>>,
    p_: JC<Arr<f64>>,
    up_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), L_: Ld::ld(r), p_: Ld::ld(r), up_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r) } } }
pub struct S22 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    x_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
    st_: Cell<bool>,
    of_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), x_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r), st_: Ld::ld(r), of_: Ld::ld(r) } } }
pub struct S23 {
    p_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { p_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    a_: Cell<f64>,
    o_: Cell<f64>,
    g_: Cell<f64>,
    t_: Cell<f64>,
    n_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), a_: Ld::ld(r), o_: Ld::ld(r), g_: Ld::ld(r), t_: Ld::ld(r), n_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r) } } }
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
    _3_: Cell<f64>,
    _4_: JC<Arr<f64>>,
    _5_: JC<Arr<f64>>,
    _6_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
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
    g_NT_4054: Ta<f32>,
    g_IX_6461: R<S18>,
    g_PD_6463: Arr<Arr<[f64; 3]>>,
    g_PU_6464: Arr<Arr<[f64; 3]>>,
    g_PN_6465: Arr<Arr<[f64; 3]>>,
    g_LB0_6466: Arr<Arr<f64>>,
    g_CP_6467: Arr<[f64; 6]>,
    g_NV_6468: Ta<f32>,
    g_HT_6479: NMap<Ta<f32>>,
    g_TM_6485: JC<Ta<u8>>,
    g_SM_6486: JC<Ta<f32>>,
    g_HX_6487: JC<Ta<f32>>,
    g_BD_6488: JC<Ta<f32>>,
    g_BP_6489: JC<Ta<f32>>,
    g_BI_6490: JC<Arr<f64>>,
    g_LR_6493: Arr<Arr<f64>>,
    g_SHW_6498: Arr<f64>,
    g_BM_6508: JC<Ta<i16>>,
    g_BL_6509: JC<Ta<u8>>,
    g_BS_6510: JC<Ta<f32>>,
    g_BU_6511: JC<Ta<i8>>,
    g_BZ_6512: JC<Ta<f32>>,
    g_CE_6513: JC<Arr<R<S19>>>,
    g_TOP_6514: JC<Ta<f32>>,
    g_BOT_6515: JC<Ta<f32>>,
    g_IC_6516: JC<Arr<[f64; 2]>>,
    g_MS_6517: Arr<[f64; 4]>,
    g_WO_6518: Arr<Arr<Arr<f64>>>,
    g_WK_6520: JC<Ta<u8>>,
    g_WD_6521: JC<Ta<f32>>,
    g_CT_6524: Ta<i16>,
    g_TX9_6525: Cell<f64>,
    g_snx_6528: Ta<f32>,
    g_sny_6529: Ta<f32>,
    g_SG_6530: Ta<f32>,
    g_CV_6531: Ta<f32>,
    g_sx2_6532: Ta<f32>,
    g_SHF_6537: Arr<[f64; 4]>,
    g_TU_6539: JC<Arr<[f64; 4]>>,
    g_FLK_6543: Arr<R<S28>>,
    g_OWN_6545: Arr<f64>,
    g_SUN9_6551: Arr<f64>,
    g_MOO9_6552: Arr<f64>,
    g_FWS_6553: Arr<f64>,
    g_WIN_6554: Arr<f64>,
    g_DEN_6555: Arr<f64>,
    g_COV_6556: Arr<f64>,
    g_RLX_6558: [f64; 6],
    g_PUD_6561: Arr<[f64; 3]>,
    g_RUN_6562: Arr<[f64; 3]>,
    g_FRO_6566: Arr<f64>,
    g_VLB_6567: Arr<[f64; 2]>,
}
impl Core for W {
    const ID: &'static str = "lonetree";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_NT_4054: Ld::ld(r), g_IX_6461: Ld::ld(r), g_PD_6463: Ld::ld(r), g_PU_6464: Ld::ld(r), g_PN_6465: Ld::ld(r), g_LB0_6466: Ld::ld(r), g_CP_6467: Ld::ld(r), g_NV_6468: Ld::ld(r), g_HT_6479: Ld::ld(r), g_TM_6485: Ld::ld(r), g_SM_6486: Ld::ld(r), g_HX_6487: Ld::ld(r), g_BD_6488: Ld::ld(r), g_BP_6489: Ld::ld(r), g_BI_6490: Ld::ld(r), g_LR_6493: Ld::ld(r), g_SHW_6498: Ld::ld(r), g_BM_6508: Ld::ld(r), g_BL_6509: Ld::ld(r), g_BS_6510: Ld::ld(r), g_BU_6511: Ld::ld(r), g_BZ_6512: Ld::ld(r), g_CE_6513: Ld::ld(r), g_TOP_6514: Ld::ld(r), g_BOT_6515: Ld::ld(r), g_IC_6516: Ld::ld(r), g_MS_6517: Ld::ld(r), g_WO_6518: Ld::ld(r), g_WK_6520: Ld::ld(r), g_WD_6521: Ld::ld(r), g_CT_6524: Ld::ld(r), g_TX9_6525: Ld::ld(r), g_snx_6528: Ld::ld(r), g_sny_6529: Ld::ld(r), g_SG_6530: Ld::ld(r), g_CV_6531: Ld::ld(r), g_sx2_6532: Ld::ld(r), g_SHF_6537: Ld::ld(r), g_TU_6539: Ld::ld(r), g_FLK_6543: Ld::ld(r), g_OWN_6545: Ld::ld(r), g_SUN9_6551: Ld::ld(r), g_MOO9_6552: Ld::ld(r), g_FWS_6553: Ld::ld(r), g_WIN_6554: Ld::ld(r), g_DEN_6555: Ld::ld(r), g_COV_6556: Ld::ld(r), g_RLX_6558: Ld::ld(r), g_PUD_6561: Ld::ld(r), g_RUN_6562: Ld::ld(r), g_FRO_6566: Ld::ld(r), g_VLB_6567: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1011(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8440: i64 = 0;
        let mut k_3_8441: i64 = 0;
        let mut k_4_8442: i64 = 0;
        let mut i_2_8443: i64 = 0;
        let mut i_3_8444: i64 = 0;
        let mut i_4_8445: i64 = 0;
        let mut p_2_8450: i64 = 0;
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
        i_2_8443 = 0;;
        'l2: while (i_2_8443 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8443 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8443 = i_2_8443 + 1;
        }
        i_3_8444 = 0;;
        'l3: while (i_3_8444 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8444 = i_3_8444 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8445 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8445 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8445 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8445; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8445, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8445, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8440 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8445; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8440) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8441 = (H_3761.geti(i_4_8445) - p_3765);;
                    k_4_8442 = (if (k_3_8441 < (-1)) { 0 } else { (if (k_3_8441 < 0) { 1 } else { (if (k_3_8441 == 0) { 2 } else { (if (k_3_8441 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8450 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8445; let t6 = self.f_sym_594((4096 + (((p_2_8450 * 5) + k_4_8442) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7294: Arr<f64> = <Arr<f64>>::u();
        c_2_7294 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7294.get(0));
        g_341 = self.f_lin_9(c_2_7294.get(1));
        b_342 = self.f_lin_9(c_2_7294.get(2));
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
        let mut l_2_7295: f64 = f64::NAN;
        let mut m_2_7296: f64 = f64::NAN;
        let mut s_2_7297: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7295 = ((l_347 * l_347) * l_347);;
        m_2_7296 = ((m_348 * m_348) * m_348);;
        s_2_7297 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7295) - (3.3077115913 * m_2_7296)) + (0.2309699292 * s_2_7297))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7295) + (2.6097574011 * m_2_7296)) - (0.3413193965 * s_2_7297))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7295) - (0.7034186147 * m_2_7296)) + (1.707614701 * s_2_7297))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), gu_: Cell::new(f64::NAN), Qq_: JC::new(<Arr<Arr<f64>>>::u()), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), gold_: JC::new(<Arr<f64>>::u()), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), Q_: JC::new(<Arr<R<S14>>>::u()) }) };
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

    fn f_HY_955_0(&self, x_6697: i64) -> f64 {
        let mut d_6698: f64 = f64::NAN;
        d_6698 = (((x_6697 - 90) as f64) / 40.0);
        return (63.0 - (12.0 * m::exp(((-d_6698) * d_6698))));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7440: f64 = f64::NAN;
        n_2_7440 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7440 - (i64f(m::floor(n_2_7440)) as f64));
    }

    fn f_curve_956(&self, P_6699: &Arr<Arr<f64>>, n_6700: i64) -> Arr<Arr<f64>> {
        let mut o_6701: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6702: i64 = 0;
        let mut s_6703: i64 = 0;
        let mut m_6704: i64 = 0;
        let mut k_6705: i64 = 0;
        let mut a_6706: Arr<f64> = <Arr<f64>>::u();
        let mut b_6707: Arr<f64> = <Arr<f64>>::u();
        let mut c_6708: Arr<f64> = <Arr<f64>>::u();
        let mut d_6709: Arr<f64> = <Arr<f64>>::u();
        let mut t_6710: f64 = f64::NAN;
        let mut q_6711: Arr<f64> = <Arr<f64>>::u();
        o_6701 = Arr::<Arr<f64>>::of(vec![]);
        m_6704 = P_6699.at(0).len();
        i_6702 = 0;;
        'l1: while (i_6702 < (P_6699.len() - 1)) {
            a_6706 = P_6699.get(0.max((i_6702 - 1)));
            b_6707 = P_6699.get(i_6702);
            c_6708 = P_6699.get((i_6702 + 1));
            d_6709 = P_6699.get((P_6699.len() - 1).min((i_6702 + 2)));
            s_6703 = 0;;
            'l2: while (s_6703 < n_6700) {
                t_6710 = ((s_6703 as f64) / (n_6700 as f64));
                q_6711 = Arr::<f64>::of(vec![]);
                k_6705 = 0;;
                'l3: while (k_6705 < m_6704) {
                    let _ = q_6711.push((0.5 * ((((2.0 * b_6707.get(k_6705)) + ((c_6708.get(k_6705) - a_6706.get(k_6705)) * t_6710)) + ((((((2.0 * a_6706.get(k_6705)) - (5.0 * b_6707.get(k_6705))) + (4.0 * c_6708.get(k_6705))) - d_6709.get(k_6705)) * t_6710) * t_6710)) + (((((((3.0 * b_6707.get(k_6705)) - a_6706.get(k_6705)) - (3.0 * c_6708.get(k_6705))) + d_6709.get(k_6705)) * t_6710) * t_6710) * t_6710))));
                    k_6705 = k_6705 + 1;
                }
                let _ = o_6701.push(q_6711.clone());
                s_6703 = s_6703 + 1;
            }
            i_6702 = i_6702 + 1;
        }
        let _ = o_6701.push(P_6699.get((P_6699.len() - 1)));
        return o_6701.clone();
    }

    fn f_country_957(&self) {
        let mut x_6712: i64 = 0;
        let mut y_6713: i64 = 0;
        let mut i_6714: i64 = 0;
        let mut m_6715: i64 = 0;
        let mut s_6716: i64 = 0;
        let mut h_6717: i64 = 0;
        let mut F_6718: [f64; 6] = <[f64; 6]>::u();
        let mut v_6719: f64 = f64::NAN;
        let mut n_6720: i64 = 0;
        let mut r1_6721: i64 = 0;
        let mut r2_6722: i64 = 0;
        let mut C9_6723: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut len_6724: f64 = f64::NAN;
        let mut x_2_9466: i64 = 0;
        let mut x_3_9467: i64 = 0;
        let mut h_3_9472: i64 = 0;
        let mut y_3_9474: i64 = 0;
        let mut y_4_9475: i64 = 0;
        let mut i_3_9477: f64 = f64::NAN;
        let mut i_4_9478: i64 = 0;
        let mut i_5_9479: i64 = 0;
        let mut s_2_9480: f64 = f64::NAN;
        let mut v_2_9482: f64 = f64::NAN;
        if self.g_TM_6485.get().some() {
            return;
        }
        self.g_TM_6485.set(Ta::<u8>::new(((128 * 64) as f64)));;
        self.g_SM_6486.set(Ta::<f32>::new(((128 * 64) as f64)));;
        self.g_HX_6487.set(Ta::<f32>::new(128.0));;
        self.g_BD_6488.set((Ta::<f32>::new(((128 * 64) as f64))).fill(99.0, f64::NAN, f64::NAN));;
        self.g_BP_6489.set(Ta::<f32>::new(((128 * 64) as f64)));;
        x_6712 = 0;;
        'l1: while (x_6712 < 128) {
            r1_6721 = i64f(m::round((((36.5 - (4.6 * m::exp((-(m::sq((((x_6712 - 14) as f64) / 22.0))))))) - (4.0 * m::exp((-(m::sq((((x_6712 - 116) as f64) / 18.0))))))) - (self.f_N1_667((((x_6712 as f64) * 0.03) + 5.0)) * 1.6))));
            r2_6722 = i64f(m::round((((38.8 - (2.6 * m::exp((-(m::sq((((x_6712 - 52) as f64) / 18.0))))))) - (1.4 * m::exp((-(m::sq((((x_6712 - 128) as f64) / 14.0))))))) - (self.f_N1_667((((x_6712 as f64) * 0.05) + 31.0)) * 1.2))));
            F_6718 = [40.0, (42.6 + (m::sin((((x_6712 as f64) * 0.055) + 1.0)) * 1.1)), (46.4 + (m::sin((((x_6712 as f64) * 0.047) + 3.6)) * 1.7)), (51.6 + (m::sin((((x_6712 as f64) * 0.04) + 0.4)) * 2.0)), (57.0 + (m::sin((((x_6712 as f64) * 0.05) + 2.4)) * 1.6)), 68.0];;
            h_6717 = { let t0 = self.g_HX_6487.get(); let t1 = x_6712; let t2 = i64f(m::round(self.f_HY_955_0(x_6712))); t0.seti(t1, t2); t2 };;
            y_6713 = r1_6721;;
            'l2: while (y_6713 < 64) {
                i_6714 = ((y_6713 * 128) + x_6712);;
                s_6716 = 0;;
                if (y_6713 >= h_6717) {
                    v_6719 = ((((y_6713 - h_6717) as f64) / 11.0) + ((self.f_N1_667(((((x_6712 as f64) * 0.02) + ((y_6713 as f64) * 0.03)) + 3.0)) - 0.5) * 0.7));;
                    m_6715 = 7;;
                    s_2_9480 = self.f_clamp_2_0((v_6719 * 7.0), 0, 7);;
                } else {
                    if (y_6713 < r2_6722) {
                        m_6715 = 1;;
                        s_2_9480 = (((y_6713 - r1_6721) as f64) * 0.7);;
                    } else {
                        if (y_6713 < 40) {
                            m_6715 = 2;;
                            s_2_9480 = (((y_6713 - r2_6722) as f64) * 1.2);;
                        } else {
                            n_6720 = 0;;
                            'l3: while ((n_6720 < 4) && (y_6713 >= i64f(m::round(vg(&F_6718, (n_6720 + 1)))))) {
                                n_6720 = n_6720 + 1;
                            }
                            v_2_9482 = (((y_6713 as f64) - vg(&F_6718, n_6720)) / (vg(&F_6718, (n_6720 + 1)) - vg(&F_6718, n_6720)));;
                            m_6715 = (if (n_6720 == 0) { 3 } else { (if (n_6720 == 1) { 4 } else { (if (n_6720 == 2) { 4 } else { 5 }) }) });;
                            s_2_9480 = (((v_2_9482 * 6.0) + ((self.f_N1_667((((x_6712 as f64) * 0.045) + ((n_6720 * 9) as f64))) - 0.5) * 2.6)) + ((if (n_6720 == 1) { 1 } else { 0 }) as f64));;
                        }
                    }
                }
                { let t3 = self.g_TM_6485.get(); let t4 = i_6714; let t5 = ((m_6715 * 8) + self.f_clamp_2_1(i64f(m::round(s_2_9480)), 0, 7)); t3.seti(t4, t5); };
                { let t6 = self.g_SM_6486.get(); let t7 = i_6714; let t8 = (((if (y_6713 < 40) { 0.55 } else { 0.18 }) + (self.f_hsh_84_0(((((i32i(x_6712) >> (1 & 31)) as f64) * 1.7) + ((y_6713 as f64) * 5.3))) * 0.12)) + (self.f_N1_667((((x_6712 as f64) * 0.05) + ((y_6713 as f64) * 0.13))) * 0.42)); t6.set(t7, t8); };
                y_6713 = y_6713 + 1;
            }
            x_6712 = x_6712 + 1;
        }
        (Arr::<[f64; 4]>::of(vec![[2.0, 40.0, 9.0, 2.0], [60.0, 40.0, 12.0, 2.0], [112.0, 41.0, 8.0, 2.0], [30.0, 42.0, 5.0, 2.0], [4.0, 46.0, 5.0, 3.0], [66.0, 46.0, 7.0, 3.0], [120.0, 47.0, 6.0, 3.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut w_6725: [f64; 4] = b0_; let mut j_6726: i64 = b1_;         x_2_9466 = 0;;
        'l4: while ((x_2_9466 as f64) < w_6725[2]) {
            h_3_9472 = i64f(m::round(((w_6725[3] * (0.55 + (0.45 * m::sin(((((x_2_9466 as f64) + 0.5) / w_6725[2]) * 3.141592653589793))))) + (if (self.f_hsh_84_0((((x_2_9466 as f64) * 2.3) + ((j_6726 * 7) as f64))) > 0.6) { 0.6 } else { 0.0 }))));;
            y_3_9474 = 0;;
            'l5: while (y_3_9474 < h_3_9472) {
                i_3_9477 = ((((w_6725[1] - (y_3_9474 as f64)) * 128.0) + w_6725[0]) + (x_2_9466 as f64));;
                if (((w_6725[0] + (x_2_9466 as f64)) < 128.0) && ((w_6725[1] - (y_3_9474 as f64)) < self.g_HX_6487.r().getf((w_6725[0] + (x_2_9466 as f64))))) {
                    self.g_TM_6485.r().setif(i_3_9477, (48 + (if ((y_3_9474 == (h_3_9472 - 1)) && ((x_2_9466 as f64) < (w_6725[2] * 0.6))) { 2 } else { 5 })));;
                }
                y_3_9474 = y_3_9474 + 1;
            }
            x_2_9466 = x_2_9466 + 1;
        }
 });
        C9_6723 = self.f_curve_956(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![66.0, 40.2]), Arr::<f64>::of(vec![57.0, 41.2]), Arr::<f64>::of(vec![49.0, 42.2]), Arr::<f64>::of(vec![49.0, 43.6]), Arr::<f64>::of(vec![55.0, 45.0]), Arr::<f64>::of(vec![56.0, 46.8]), Arr::<f64>::of(vec![48.0, 48.8]), Arr::<f64>::of(vec![38.0, 50.6]), Arr::<f64>::of(vec![35.0, 52.8]), Arr::<f64>::of(vec![40.0, 55.0]), Arr::<f64>::of(vec![39.0, 57.4]), Arr::<f64>::of(vec![26.0, 59.8]), Arr::<f64>::of(vec![8.0, 62.0]), Arr::<f64>::of(vec![-8.0, 63.6])]), 14);
        len_6724 = 0.0;
        C9_6723.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut p_6727: Arr<f64> = b0_; let mut j_6728: i64 = b1_;         let mut d_6729: f64 = f64::NAN;
        let mut rx_6730: f64 = f64::NAN;
        let mut ry_6731: f64 = f64::NAN;
        let mut a_6732: f64 = f64::NAN;
        let mut b_6733: f64 = f64::NAN;
        let mut q_6734: f64 = f64::NAN;
        if (j_6728 != 0) {
            len_6724 = (len_6724 + (m::abs((p_6727.get(0) - C9_6723.at((j_6728 - 1)).get(0))) + (2.0 * m::abs((p_6727.get(1) - C9_6723.at((j_6728 - 1)).get(1))))));;
        }
        d_6729 = ((p_6727.get(1) - 40.0) / 22.0);
        rx_6730 = (1.5 + (d_6729 * 6.6));
        ry_6731 = (0.55 + (d_6729 * 1.5));
        y_4_9475 = 40.max(i64f(m::floor((p_6727.get(1) - (ry_6731 * 4.0)))));;
        'l6: while ((y_4_9475 as f64) <= m::min(((64 - 1) as f64), (p_6727.get(1) + (ry_6731 * 4.0)))) {
            x_3_9467 = 0.max(i64f(m::floor((p_6727.get(0) - (rx_6730 * 4.0)))));;
            'l7: while ((x_3_9467 as f64) <= m::min(((128 - 1) as f64), (p_6727.get(0) + (rx_6730 * 4.0)))) {
                a_6732 = (((x_3_9467 as f64) - p_6727.get(0)) / rx_6730);
                b_6733 = (((y_4_9475 as f64) - p_6727.get(1)) / ry_6731);
                q_6734 = m::sqrt(((a_6732 * a_6732) + (b_6733 * b_6733)));
                i_4_9478 = ((y_4_9475 * 128) + x_3_9467);;
                if ((q_6734 < self.g_BD_6488.r().get(i_4_9478)) && ((y_4_9475 as f64) < (self.g_HX_6487.r().get(x_3_9467) + 1.0))) {
                    self.g_BD_6488.r().set(i_4_9478, q_6734);;
                    self.g_BP_6489.r().set(i_4_9478, len_6724);;
                }
                x_3_9467 = x_3_9467 + 1;
            }
            y_4_9475 = y_4_9475 + 1;
        }
 });
        self.g_BI_6490.set(Arr::<f64>::of(vec![]));;
        i_5_9479 = 0;;
        'l8: while (i_5_9479 < (128 * 64)) {
            if (self.g_BD_6488.r().get(i_5_9479) < 3.4) {
                let _ = self.g_BI_6490.r().push((i_5_9479 as f64));
            }
            i_5_9479 = i_5_9479 + 1;
        }
    }

    fn f_cell_971(&self, x_6887: i64, y_6888: i64) -> i64 {
        return (if ((((x_6887 < 0) || (y_6888 < 0)) || (x_6887 >= 124)) || (y_6888 >= 64)) { (-1) } else { self.g_BM_6508.r().geti(((y_6888 * 124) + x_6887)) });
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_n2_944(&self, x_6571: f64, y_6572: f64) -> f64 {
        let l_g_NV_6468 = self.g_NV_6468.sl();
        let mut i_6573: i64 = 0;
        let mut j_6574: i64 = 0;
        let mut f_6575: f64 = f64::NAN;
        let mut g_6576: f64 = f64::NAN;
        let mut a_6577: i64 = 0;
        let mut b_6578: i64 = 0;
        let mut c_6579: i64 = 0;
        let mut d_6580: i64 = 0;
        let mut p_6581: f64 = f64::NAN;
        let mut q_6582: f64 = f64::NAN;
        let mut f_2_9400: f64 = f64::NAN;
        let mut g_2_9401: f64 = f64::NAN;
        i_6573 = i64f(m::floor(x_6571));
        j_6574 = i64f(m::floor(y_6572));
        f_6575 = (x_6571 - (i_6573 as f64));
        g_6576 = (y_6572 - (j_6574 as f64));
        f_2_9400 = ((f_6575 * f_6575) * (3.0 - (2.0 * f_6575)));;
        g_2_9401 = ((g_6576 * g_6576) * (3.0 - (2.0 * g_6576)));;
        a_6577 = i32i(i32i((i32i(j_6574) & i32i(31))) << (5 & 31));
        b_6578 = i32i(i32i((i32i((j_6574 + 1)) & i32i(31))) << (5 & 31));
        c_6579 = (i32i(i_6573) & i32i(31));
        d_6580 = (i32i((i_6573 + 1)) & i32i(31));
        p_6581 = l_g_NV_6468.get((a_6577 + c_6579));
        q_6582 = l_g_NV_6468.get((b_6578 + c_6579));
        p_6581 = (p_6581 + ((l_g_NV_6468.get((a_6577 + d_6580)) - p_6581) * f_2_9400));;
        q_6582 = (q_6582 + ((l_g_NV_6468.get((b_6578 + d_6580)) - q_6582) * f_2_9400));;
        return (p_6581 + ((q_6582 - p_6581) * g_2_9401));
    }

    fn f_wood_969(&self, P_6841: &Arr<Arr<f64>>, n_6842: i64) {
        let mut C9_6843: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut j_6844: i64 = 0;
        let mut x_6845: i64 = 0;
        let mut y_6846: i64 = 0;
        let mut s_6847: f64 = f64::NAN;
        let mut a_6848: Arr<f64> = <Arr<f64>>::u();
        let mut b_6849: Arr<f64> = <Arr<f64>>::u();
        let mut dx_6850: f64 = f64::NAN;
        let mut dy_6851: f64 = f64::NAN;
        let mut L2_6852: f64 = f64::NAN;
        let mut L_6853: f64 = f64::NAN;
        let mut R_6854: f64 = f64::NAN;
        let mut t_6855: f64 = f64::NAN;
        let mut ex_6856: f64 = f64::NAN;
        let mut ey_6857: f64 = f64::NAN;
        let mut w_6858: f64 = f64::NAN;
        let mut d_6859: f64 = f64::NAN;
        let mut i_6860: i64 = 0;
        let mut u_6861: f64 = f64::NAN;
        let mut nx_6862: f64 = f64::NAN;
        let mut ny_6863: f64 = f64::NAN;
        let mut v_6864: f64 = f64::NAN;
        let mut g_6865: f64 = f64::NAN;
        let mut g_2_9552: f64 = f64::NAN;
        C9_6843 = self.f_curve_956(&P_6841, 9);
        s_6847 = 0.0;
        j_6844 = 0;;
        'l1: while (j_6844 < (C9_6843.len() - 1)) {
            a_6848 = C9_6843.get(j_6844);
            b_6849 = C9_6843.get((j_6844 + 1));
            dx_6850 = (b_6849.get(0) - a_6848.get(0));
            dy_6851 = (b_6849.get(1) - a_6848.get(1));
            L2_6852 = ((dx_6850 * dx_6850) + (dy_6851 * dy_6851));
            L_6853 = m::sqrt(L2_6852);
            R_6854 = ((m::max(a_6848.get(2), b_6849.get(2)) / 2.0) + 1.0);
            y_6846 = 0.max(i64f(m::floor((m::min(a_6848.get(1), b_6849.get(1)) - R_6854))));;
            'l2: while ((y_6846 as f64) <= m::min(((64 - 1) as f64), (m::max(a_6848.get(1), b_6849.get(1)) + R_6854))) {
                x_6845 = 24.max(i64f(m::floor((m::min(a_6848.get(0), b_6849.get(0)) - R_6854))));;
                'l3: while ((x_6845 as f64) <= m::min((((24 + 124) - 1) as f64), (m::max(a_6848.get(0), b_6849.get(0)) + R_6854))) {
                    'c3: {
                        t_6855 = self.f_clamp_2_0((((((x_6845 as f64) - a_6848.get(0)) * dx_6850) + (((y_6846 as f64) - a_6848.get(1)) * dy_6851)) / L2_6852), 0, 1);
                        ex_6856 = (((x_6845 as f64) - a_6848.get(0)) - (dx_6850 * t_6855));
                        ey_6857 = (((y_6846 as f64) - a_6848.get(1)) - (dy_6851 * t_6855));
                        w_6858 = m::max(0.55, (self.f_lerp_3(a_6848.get(2), b_6849.get(2), t_6855) / 2.0));
                        d_6859 = m::sqrt(((ex_6856 * ex_6856) + (ey_6857 * ey_6857)));
                        if (d_6859 > w_6858) {
                            break 'c3;
                        }
                        i_6860 = (((y_6846 * 124) + x_6845) - 24);
                        if ((self.g_WK_6520.r().geti(i_6860) == (n_6842 + 1)) && (self.g_WD_6521.r().get(i_6860) <= d_6859)) {
                            break 'c3;
                        }
                        self.g_WK_6520.r().seti(i_6860, (n_6842 + 1));;
                        self.g_WD_6521.r().set(i_6860, d_6859);;
                        u_6861 = ((((ex_6856 * (-dy_6851)) + (ey_6857 * dx_6850)) / L_6853) / w_6858);
                        nx_6862 = (((-dy_6851) / L_6853) * u_6861);
                        ny_6863 = ((dx_6850 / L_6853) * u_6861);
                        v_6864 = (0.5 + (0.5 * ((nx_6862 * (-0.78)) + (ny_6863 * (-0.6)))));
                        if (w_6858 > 1.4) {
                            g_6865 = self.f_n2_944(((((u_6861 * w_6858) * 0.62) + ((n_6842 * 5) as f64)) + 3.0), ((((s_6847 + (L_6853 * t_6855)) * 0.075) + ((n_6842 * 3) as f64)) + (m::abs(u_6861) * 0.8)));
                            g_2_9552 = (m::abs((g_6865 - 0.5)) * 2.0);;
                            if (g_2_9552 < 0.16) {
                                v_6864 = (v_6864 - 0.3);;
                            } else {
                                v_6864 = (v_6864 + ((g_2_9552 - 0.4) * 0.24));;
                            }
                        }
                        if ((n_6842 > 9) && ((u_6861 * (-dy_6851)) > 0.0)) {
                            v_6864 = (v_6864 + 0.06);;
                        }
                        { let t0 = self.g_BL_6509.get(); let t1 = i_6860; let t2 = (1 + self.f_clamp_2_1(i64f(m::round(((1.0 - v_6864) * 7.0))), 0, 7)); t0.seti(t1, t2); };
                    }
                    x_6845 = x_6845 + 1;
                }
                y_6846 = y_6846 + 1;
            }
            s_6847 = (s_6847 + L_6853);;
            j_6844 = j_6844 + 1;
        }
    }

    fn f_plant_970(&self) {
        let mut n_6866: i64 = 0;
        let mut x_6867: f64 = f64::NAN;
        let mut y_6868: f64 = f64::NAN;
        let mut i_6869: i64 = 0;
        let mut j_6870: i64 = 0;
        let mut m_6871: i64 = 0;
        let mut a_6872: f64 = f64::NAN;
        let mut b_6873: f64 = f64::NAN;
        let mut q_6874: [f64; 3] = <[f64; 3]>::u();
        let mut d_6875: [f64; 4] = <[f64; 4]>::u();
        let mut G_6876: NMap<f64> = <NMap<f64>>::u();
        let mut NI_6877: i64 = 0;
        let mut GP_6878: NMap<[f64; 2]> = <NMap<[f64; 2]>>::u();
        let mut X_6879: i64 = 0;
        let mut bi_6880: i64 = 0;
        let mut bj_6881: i64 = 0;
        let mut bd_6882: f64 = f64::NAN;
        let mut bc_6883: f64 = f64::NAN;
        let mut lm_6885: f64 = f64::NAN;
        let mut dp_6886: i64 = 0;
        let mut j_2_9554: i64 = 0;
        let mut i_3_9556: i64 = 0;
        let mut i_4_9557: i64 = 0;
        let mut i_5_9558: i64 = 0;
        let mut i_6_9559: i64 = 0;
        let mut i_7_9560: i64 = 0;
        let mut i_8_9561: i64 = 0;
        let mut x_3_9563: i64 = 0;
        let mut x_4_9564: i64 = 0;
        let mut x_5_9565: i64 = 0;
        let mut x_6_9566: f64 = f64::NAN;
        let mut x_7_9567: i64 = 0;
        let mut x_8_9568: i64 = 0;
        let mut x_9_9569: i64 = 0;
        let mut y_3_9571: i64 = 0;
        let mut y_4_9572: i64 = 0;
        let mut y_5_9573: i64 = 0;
        let mut y_6_9574: i64 = 0;
        let mut y_7_9575: i64 = 0;
        let mut y_8_9576: i64 = 0;
        let mut y_9_9577: i64 = 0;
        let mut q_3_9579: [f64; 2] = <[f64; 2]>::u();
        let mut q_4_9580: R<S19> = <R<S19>>::u();
        let mut m_3_9582: i64 = 0;
        let mut m_4_9583: i64 = 0;
        let mut d_3_9585: f64 = f64::NAN;
        let mut a_3_9587: f64 = f64::NAN;
        let mut b_3_9589: f64 = f64::NAN;
        if self.g_BM_6508.get().some() {
            return;
        }
        n_6866 = (124 * 64);
        G_6876 = <NMap<f64>>::of();
        NI_6877 = (i64f(m::ceil((124.0 / 3.1))) + 1);
        self.g_BM_6508.set((Ta::<i16>::new((n_6866 as f64))).fill(-1.0, f64::NAN, f64::NAN));;
        self.g_BL_6509.set(Ta::<u8>::new((n_6866 as f64)));;
        self.g_BS_6510.set(Ta::<f32>::new((n_6866 as f64)));;
        self.g_BU_6511.set(Ta::<i8>::new((n_6866 as f64)));;
        GP_6878 = <NMap<[f64; 2]>>::of();
        self.g_BZ_6512.set(Ta::<f32>::new((n_6866 as f64)));;
        self.g_CE_6513.set(Arr::<R<S19>>::of(vec![]));;
        self.g_TOP_6514.set(Ta::<f32>::new(128.0));;
        self.g_BOT_6515.set(Ta::<f32>::new(128.0));;
        self.g_WK_6520.set(Ta::<u8>::new((n_6866 as f64)));;
        self.g_WD_6521.set(Ta::<f32>::new((n_6866 as f64)));;
        j_6870 = (-1);;
        'l1: while (j_6870 < 20) {
            i_6869 = (-1);;
            'l2: while (i_6869 <= NI_6877) {
                x_6867 = (((24.0 + ((i_6869 as f64) * 3.1)) + (((i32i(j_6870) & i32i(1)) as f64) * 1.5)) + ((self.f_hsh_84_0((((i_6869 as f64) * 3.7) + ((j_6870 as f64) * 11.3))) - 0.5) * 2.0));;
                y_6868 = (((j_6870 as f64) * 2.5) + ((self.f_hsh_84_0((((i_6869 as f64) * 7.1) + ((j_6870 as f64) * 5.9))) - 0.5) * 1.6));;
                q_6874 = <[f64; 3]>::u();;
                m_6871 = 0;;
                'l3: while (m_6871 < self.g_MS_6517.len()) {
                    d_6875 = self.g_MS_6517.get(m_6871);;
                    a_6872 = ((x_6867 - d_6875[0]) / d_6875[2]);;
                    b_6873 = ((y_6868 - d_6875[1]) / d_6875[3]);;
                    if (((((a_6872 * a_6872) + (b_6873 * b_6873)) + ((self.f_hsh_84_0(((((i_6869 as f64) * 1.9) + ((j_6870 as f64) * 4.3)) + ((m_6871 as f64) * 2.2))) - 0.5) * 0.5)) + (if (b_6873 > 0.3) { 0.1 } else { 0.0 })) < 1.0) {
                        q_6874 = [a_6872, b_6873, (m_6871 as f64)];;
                    }
                    m_6871 = m_6871 + 1;
                }
                if ((q_6874.some() && (q_6874[2] < 3.0)) && (self.f_hsh_84_0((((i_6869 as f64) * 5.3) + ((j_6870 as f64) * 2.1))) > 0.7)) {
                    q_6874 = <[f64; 3]>::u();;
                }
                if q_6874.some() {
                    G_6876.set((self.st.cat(self.st.cat(self.st.num((i_6869 as f64)), Sym(97)), self.st.num((j_6870 as f64))).0 as f64), (self.g_CE_6513.r().len() as f64));;
                    let _ = self.g_CE_6513.get().push({ let t0: f64 = x_6867; let t1: f64 = y_6868; let t2: f64 = q_6874[0]; let t3: f64 = q_6874[1]; let t4: f64 = q_6874[2]; let t5: bool = (q_6874[2] < 3.0); let t6: f64 = (self.f_hsh_84_0((((i_6869 as f64) * 2.3) + ((j_6870 as f64) * 8.7))) - 0.5); let t7: f64 = self.f_hsh_84_0((((i_6869 as f64) * 9.1) + ((j_6870 as f64) * 3.3))); let t8: f64 = 0.0; let t9: f64 = 0.0; R::new(S19 { x_: Cell::new(t0), y_: Cell::new(t1), nx_: Cell::new(t2), ny_: Cell::new(t3), m_: Cell::new(t4), bk_: Cell::new(t5), r_: Cell::new(t6), th_: Cell::new(t7), e_: Cell::new(t8), s_: Cell::new(t9) }) });
                } else {
                    G_6876.set((self.st.cat(self.st.cat(self.st.num((i_6869 as f64)), Sym(97)), self.st.num((j_6870 as f64))).0 as f64), -1.0);;
                }
                GP_6878.set((self.st.cat(self.st.cat(self.st.num((i_6869 as f64)), Sym(97)), self.st.num((j_6870 as f64))).0 as f64), [x_6867, y_6868]);;
                i_6869 = i_6869 + 1;
            }
            j_6870 = j_6870 + 1;
        }
        y_3_9571 = 0;;
        'l4: while (y_3_9571 < 64) {
            x_3_9563 = 0;;
            'l5: while (x_3_9563 < 124) {
                X_6879 = (24 + x_3_9563);
                bi_6880 = i64f(m::floor(((x_3_9563 as f64) / 3.1)));
                bj_6881 = i64f(m::floor(((y_3_9571 as f64) / 2.5)));
                bd_6882 = 99.0;
                bc_6883 = -1.0;
                j_2_9554 = (bj_6881 - 1);;
                'l6: while (j_2_9554 <= (bj_6881 + 2)) {
                    i_3_9556 = (bi_6880 - 2);;
                    'l7: while (i_3_9556 <= (bi_6880 + 2)) {
                        'c7: {
                            q_3_9579 = GP_6878.get((self.st.cat(self.st.cat(self.st.num((i_3_9556 as f64)), Sym(97)), self.st.num((j_2_9554 as f64))).0 as f64));;
                            if !q_3_9579.some() {
                                break 'c7;
                            }
                            a_3_9587 = ((X_6879 as f64) - q_3_9579[0]);;
                            b_3_9589 = (((y_3_9571 as f64) - q_3_9579[1]) * 1.3);;
                            d_3_9585 = (((a_3_9587 * a_3_9587) + (b_3_9589 * b_3_9589)) + (m::abs((a_3_9587 - (b_3_9589 * 0.6))) * 0.5));;
                            if (d_3_9585 < bd_6882) {
                                bd_6882 = d_3_9585;;
                                bc_6883 = G_6876.get((self.st.cat(self.st.cat(self.st.num((i_3_9556 as f64)), Sym(97)), self.st.num((j_2_9554 as f64))).0 as f64));;
                            }
                        }
                        i_3_9556 = i_3_9556 + 1;
                    }
                    j_2_9554 = j_2_9554 + 1;
                }
                self.g_BM_6508.r().set(((y_3_9571 * 124) + x_3_9563), (if (bd_6882 > 7.0) { -1.0 } else { bc_6883 }));;
                x_3_9563 = x_3_9563 + 1;
            }
            y_3_9571 = y_3_9571 + 1;
        }
        y_4_9572 = 0;;
        'l8: while (y_4_9572 < 64) {
            x_4_9564 = 0;;
            'l9: while (x_4_9564 < 124) {
                'c9: {
                    m_3_9582 = self.f_cell_971(x_4_9564, y_4_9572);;
                    i_4_9557 = ((y_4_9572 * 124) + x_4_9564);;
                    if (m_3_9582 < 0) {
                        break 'c9;
                    }
                    if (((((x_4_9564 > 0) && (x_4_9564 < (124 - 1))) && ((self.f_cell_971((x_4_9564 - 1), y_4_9572) < 0) || (self.f_cell_971((x_4_9564 + 1), y_4_9572) < 0))) || (self.f_cell_971(x_4_9564, (y_4_9572 + 1)) < 0)) || ((y_4_9572 > 0) && (self.f_cell_971(x_4_9564, (y_4_9572 - 1)) < 0))) {
                        self.g_CE_6513.r().at(m_3_9582).e_.set(1.0);;
                    }
                    { let t10 = self.g_BU_6511.get(); let t11 = i_4_9557; let t12 = (if (self.f_cell_971(x_4_9564, (y_4_9572 + 1)) != m_3_9582) { (-2) } else { (if ((self.f_cell_971(x_4_9564, (y_4_9572 - 1)) != m_3_9582) && (self.f_cell_971((x_4_9564 - 1), y_4_9572) != m_3_9582)) { 2 } else { (if (self.f_cell_971((x_4_9564 - 1), y_4_9572) != m_3_9582) { 1 } else { 0 }) }) }); t10.seti(t11, t12); };
                }
                x_4_9564 = x_4_9564 + 1;
            }
            y_4_9572 = y_4_9572 + 1;
        }
        x_5_9565 = 0;;
        'l10: while (x_5_9565 < 124) {
            lm_6885 = -1.0;
            dp_6886 = 99;
            y_5_9573 = 0;;
            'l11: while (y_5_9573 < 64) {
                'c11: {
                    m_4_9583 = self.f_cell_971(x_5_9565, y_5_9573);;
                    i_5_9558 = ((y_5_9573 * 124) + x_5_9565);;
                    if (m_4_9583 < 0) {
                        lm_6885 = -1.0;;
                        dp_6886 = 99;;
                        break 'c11;
                    }
                    q_4_9580 = self.g_CE_6513.r().get(m_4_9583);;
                    if ((!same(q_4_9580.m_.get(), lm_6885) && !q_4_9580.bk_.get()) && ((lm_6885 < 0.0) || (q_4_9580.ny_.get() < 0.1))) {
                        dp_6886 = 0;;
                        lm_6885 = q_4_9580.m_.get();;
                    } else {
                        dp_6886 = dp_6886 + 1;
                    }
                    { let t13 = self.g_BS_6510.get(); let t14 = i_5_9558; let t15 = (if ((dp_6886 < 3) && !q_4_9580.bk_.get()) { ((0.08 + ((dp_6886 as f64) * 0.22)) + (self.f_hsh_84_0(((((i32i(x_5_9565) >> (1 & 31)) as f64) * 3.1) + q_4_9580.m_.get())) * 0.3)) } else { 0.0 }); t13.set(t14, t15); };
                }
                y_5_9573 = y_5_9573 + 1;
            }
            x_5_9565 = x_5_9565 + 1;
        }
        self.g_WO_6518.clone().for_each(|b0_: Arr<Arr<f64>>, b1_: i64| { self.f_wood_969(&b0_, b1_); });
        i_6_9559 = 0;;
        'l12: while (i_6_9559 < n_6866) {
            x_6_9566 = (((i_6_9559 % 124) + 24) as f64);;
            y_6_9574 = (i32f(((i_6_9559 as f64) / 124.0)) | i32i(0));;
            if (((((self.g_WK_6520.r().geti(i_6_9559) == 2) || (self.g_WK_6520.r().geti(i_6_9559) == 3)) && (self.f_n2_944(((x_6_9566 * 0.16) + 5.0), (((y_6_9574 as f64) * 0.12) + 1.0)) > 0.36)) || ((self.g_WK_6520.r().geti(i_6_9559) != 0) && ((y_6_9574 as f64) > (24.0 + (self.f_n2_944(((x_6_9566 * 0.24) + 2.0), 3.0) * 8.0))))) || ((((self.g_WK_6520.r().geti(i_6_9559) != 0) && (self.g_WK_6520.r().geti(i_6_9559) < 6)) && (y_6_9574 > 22)) && (self.f_n2_944(((x_6_9566 * 0.2) + 1.0), (((y_6_9574 as f64) * 0.2) + 8.0)) > 0.45))) {
                self.g_BM_6508.r().seti(i_6_9559, (-1));;
            }
            i_6_9559 = i_6_9559 + 1;
        }
        y_7_9575 = 1;;
        'l13: while (y_7_9575 < 28) {
            x_7_9567 = 1;;
            'l14: while (x_7_9567 < (124 - 1)) {
                i_7_9560 = ((y_7_9575 * 124) + x_7_9567);;
                if ((self.g_BM_6508.r().geti(i_7_9560) < 0) && ((((((self.g_BM_6508.r().geti((i_7_9560 - 1)) >= 0) as i64) + ((self.g_BM_6508.r().geti((i_7_9560 + 1)) >= 0) as i64)) + ((self.g_BM_6508.r().geti((i_7_9560 - 124)) >= 0) as i64)) + ((self.g_BM_6508.r().geti((i_7_9560 + 124)) >= 0) as i64)) > 2)) {
                    self.g_BM_6508.r().seti(i_7_9560, (if (self.g_BM_6508.r().geti((i_7_9560 - 1)) >= 0) { self.g_BM_6508.r().geti((i_7_9560 - 1)) } else { self.g_BM_6508.r().geti((i_7_9560 + 1)) }));;
                }
                x_7_9567 = x_7_9567 + 1;
            }
            y_7_9575 = y_7_9575 + 1;
        }
        y_8_9576 = 1;;
        'l15: while (y_8_9576 < 64) {
            x_8_9568 = 0;;
            'l16: while (x_8_9568 < 124) {
                'c16: {
                    i_8_9561 = ((y_8_9576 * 124) + x_8_9568);;
                    if !(self.g_BL_6509.r().geti(i_8_9561) != 0) {
                        break 'c16;
                    }
                    if (!(self.g_BL_6509.r().geti((i_8_9561 - 124)) != 0) && (self.g_WK_6520.r().geti(i_8_9561) != 1)) {
                        { let t16 = self.g_BZ_6512.get(); let t17 = i_8_9561; let t18 = (0.1 + (self.f_hsh_84_0((((x_8_9568 as f64) * 0.9) + (y_8_9576 as f64))) * 0.4)); t16.set(t17, t18); };
                    } else {
                        if (((self.g_BZ_6512.r().get((i_8_9561 - 124)) > 0.0) && (self.g_BZ_6512.r().get((i_8_9561 - 124)) < 0.55)) && (self.g_BL_6509.r().geti((i_8_9561 + 124)) != 0)) {
                            self.g_BZ_6512.r().set(i_8_9561, 0.62);;
                        }
                    }
                }
                x_8_9568 = x_8_9568 + 1;
            }
            y_8_9576 = y_8_9576 + 1;
        }
        self.g_IC_6516.set(Arr::<[f64; 2]>::of(vec![]));;
        x_9_9569 = 0;;
        'l17: while (x_9_9569 < 128) {
            self.g_TOP_6514.r().seti(x_9_9569, 99);;
            self.g_BOT_6515.r().seti(x_9_9569, (-1));;
            if (x_9_9569 >= 24) {
                y_9_9577 = 0;;
                'l18: while (y_9_9577 < 40) {
                    if ((self.f_cell_971((x_9_9569 - 24), y_9_9577) >= 0) || ((self.g_BL_6509.r().geti((((y_9_9577 * 124) + x_9_9569) - 24)) != 0) && ((x_9_9569 - 88).abs() > 12))) {
                        if (self.g_TOP_6514.r().get(x_9_9569) > 90.0) {
                            self.g_TOP_6514.r().seti(x_9_9569, y_9_9577);;
                        }
                        self.g_BOT_6515.r().seti(x_9_9569, y_9_9577);;
                    }
                    y_9_9577 = y_9_9577 + 1;
                }
            }
            if (((self.g_BOT_6515.r().get(x_9_9569) > 20.0) && (self.f_hsh_84_0((((x_9_9569 as f64) * 7.7) + 2.0)) > 0.55)) && ((x_9_9569 - 88).abs() > 9)) {
                let _ = self.g_IC_6516.get().push([(x_9_9569 as f64), ((1 + i64f(m::round((self.f_hsh_84_0(((x_9_9569 as f64) * 3.1)) * 3.0)))) as f64)]);
            }
            x_9_9569 = x_9_9569 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_go_1009(&self, n_7247: Sym, to_7248: f64, r_7249: f64, d_7250: f64, S_7227: &R<S8>, k_7225: &R<S12>) {
        if (S_7227.d[1].get() > { let t0 = d_7250; if tr(t0) { t0 } else { 0.0 } }) {
            { let t1 = n_7247; let t2 = S_7227.dg(t1); let t3 = (t2 + self.f_clamp_2_2((to_7248 - S_7227.dg(n_7247)), ((-r_7249) * k_7225.dt_.get()), (r_7249 * k_7225.dt_.get()))); S_7227.ds(t1, t3);  };
        }
    }

    fn f_front_965(&self, k_6802: &R<S12>, S_6803: &R<S8>) -> f64 {
        let mut p_6804: f64 = f64::NAN;
        p_6804 = ((S_6803.d[11].get() % 15.0) / 15.0);
        return (150.0 - (p_6804 * 230.0));
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_release_997(&self, k_7155: &R<S12>, S_7156: &R<S8>) {
        let mut r_7157: R<S24> = <R<S24>>::u();
        let mut on_7158: f64 = f64::NAN;
        let mut kd_7159: i64 = 0;
        let mut i_7160: i64 = 0;
        let mut x_7161: f64 = f64::NAN;
        r_7157 = S_7156.rel_.get();
        on_7158 = S_7156.d[0].get();
        kd_7159 = (if (S_7156.d[5].get() > 0.35) { (if (on_7158 == 8.0) { 2 } else { 3 }) } else { (if (((on_7158 == 5.0) || (on_7158 == 6.0)) || ((S_7156.d[28].get() > 0.3) && (on_7158 != 11.0))) { 1 } else { 0 }) });
        {  let t0 = r_7157.t_.get(); let t1 = (t0 - k_7155.dt_.get()); r_7157.t_.set(t1);  };
        if ((r_7157.t_.get() < 0.0) && (r_7157.a_.get() <= 0.12)) {
            r_7157.n_.set(((r_7157.n_.get() + 1.0) % 6.0));;
            r_7157.x_.set(vgf(&self.g_RLX_6558, r_7157.n_.get()));;
            r_7157.t_.set((9.0 + ((r_7157.n_.get() % 3.0) * 1.5)));;
            r_7157.g_.set(0.0);;
            r_7157.k_.set((kd_7159 as f64));;
            r_7157.on_.set((kd_7159 > 0));;
            if !(kd_7159 != 0) {
                r_7157.t_.set(2.0);;
            }
        }
        if r_7157.on_.get() {
            {  let t2 = r_7157.g_.get(); let t3 = (t2 + k_7155.dt_.get()); r_7157.g_.set(t3);  };
            if (r_7157.g_.get() < 0.7) {
                if (r_7157.k_.get() > 1.0) {
                    {  let t4 = m::max(r_7157.a_.get(), self.f_smooth01_150((r_7157.g_.get() / 0.7), 0.0, 1.0)); r_7157.a_.set(t4); };
                }
                i_7160 = 0;;
                'l1: while (i_7160 < (if (r_7157.k_.get() == 1.0) { 2 } else { 3 })) {
                    if (S_7156.lv_.r().len() < 90) {
                        x_7161 = self.f_clamp_2_0((r_7157.x_.get() + (((self.rng.next() + self.rng.next()) - 1.0) * 13.0)), 28, 126);;
                        let _ = S_7156.lv_.r().push(Arr::<f64>::of(vec![x_7161, (self.g_BOT_6515.r().get((i32f(x_7161) | i32i(0))) - (if (r_7157.k_.get() > 1.0) { (self.rng.next() * 7.0) } else { 0.0 })), r_7157.k_.get(), 0.0, 0.0, 0.0]));
                    }
                    i_7160 = i_7160 + 1;
                }
            }
            r_7157.o_.set((if (r_7157.k_.get() == 1.0) { 0.0 } else { (((-1.6) * m::exp(((-r_7157.g_.get()) * 0.9))) * m::sin((r_7157.g_.get() * 4.2))) }));;
            if (r_7157.g_.get() > 5.0) {
                r_7157.on_.set(false);;
                r_7157.o_.set(0.0);;
            }
        }
        if (!r_7157.on_.get() || (r_7157.g_.get() > 0.7)) {
            r_7157.a_.set(m::max(0.0, (r_7157.a_.get() - (k_7155.dt_.get() / 8.0))));;
        }
    }

    fn f_mix_615(&self, a_4136: &Arr<f64>, b_4137: &Arr<f64>, t_4138: f64) -> Arr<f64> {
        let mut a_4136 = a_4136.clone();
        let mut b_4137 = b_4137.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4136.get(0) + ((b_4137.get(0) - a_4136.get(0)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(1) + ((b_4137.get(1) - a_4136.get(1)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(2) + ((b_4137.get(2) - a_4136.get(2)) * t_4138)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4196: &R<S12>, d_4197: &Arr<f64>, u_4198: &Arr<f64>, n_4199: &Arr<f64>) -> Arr<f64> {
        return (if (k_4196.el_.get() >= 0.12) { self.f_mix_615(&u_4198, &d_4197, self.f_clamp_2_0(((k_4196.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4199, &u_4198, self.f_clamp_2_0(((k_4196.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_cinit_947(&self) -> R<S21> {
        return R::new(S21 { h_: JC::new(Ta::<f32>::new(5504.0)), d_: JC::new(Ta::<f32>::new(5504.0)), v_: JC::new(Ta::<f32>::new(5504.0)), a_: JC::new(Ta::<f32>::new(5504.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Arr<f64>>::u()), up_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN) });
    }

    fn f_cset_948(&self, S_6629: &R<S8>, k_6630: &R<S12>, J_6631: &R<S21>) {
        let mut i_6632: i64 = 0;
        let mut n_6633: i64 = 0;
        let mut dx_6634: f64 = f64::NAN;
        let mut i_2_9427: i64 = 0;
        let mut i_4_9429: i64 = 0;
        J_6631.L_.set(Ta::<f32>::new(48.0));;
        J_6631.p_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
        n_6633 = 0;;
        'l1: while (n_6633 < 12) {
            if (S_6629.w_.r().get(n_6633) > 0.002) {
                i_6632 = 0;;
                'l2: while (i_6632 < 48) {
                    { let t0 = J_6631.L_.get(); let t1 = i_6632; let t2 = t0.get(t1); let t3 = (t2 + (self.g_LB0_6466.at(n_6633).get(i_6632) * S_6629.w_.r().get(n_6633))); t0.set(t1, t3);  };
                    i_6632 = i_6632 + 1;
                }
                i_2_9427 = 0;;
                'l3: while (i_2_9427 < 6) {
                    { let t4 = J_6631.p_.get(); let t5 = i_2_9427; let t6 = t4.get(t5); let t7 = (t6 + (vg(&self.g_CP_6467.at(n_6633), i_2_9427) * S_6629.w_.r().get(n_6633))); t4.set(t5, t7);  };
                    i_2_9427 = i_2_9427 + 1;
                }
            }
            n_6633 = n_6633 + 1;
        }
        dx_6634 = (((S_6629.w_.r().get(1) * m::sin((k_6630.t_.get() * 0.05))) * 9.0) - ((S_6629.w_.r().get(2) * m::sin((k_6630.t_.get() * 0.09))) * 12.0));;
        i_4_9429 = 0;;
        'l4: while (i_4_9429 < 48) {
            { let t8 = J_6631.L_.get(); let t9 = i_4_9429; let t10 = t8.get(t9); let t11 = (t10 + ((dx_6634 * (if (i_4_9429 < 16) { 1.0 } else { 0.6 })) + (m::sin(((k_6630.t_.get() * 0.11) + (i_4_9429 as f64))) * 0.7))); t8.set(t9, t11);  };
            { let t12 = J_6631.L_.get(); let t13 = (i_4_9429 + 1); let t14 = t12.get(t13); let t15 = (t14 + (m::sin(((k_6630.t_.get() * 0.16) + ((i_4_9429 as f64) * 1.7))) * 0.6)); t12.set(t13, t15);  };
            i_4_9429 = (i_4_9429 + 4);;
        }
        J_6631.up_.set(S_6629.d[3].get());;
        J_6631.lx_.set(k_6630.lx_.get());;
        J_6631.ly_.set(k_6630.ly_.get());;
    }

    fn f_crow_945(&self, J_6583: &R<S21>, y_6584: f64) {
        let mut L_6585: Ta<f32> = <Ta<f32>>::u();
        let mut p_6586: Arr<f64> = <Arr<f64>>::u();
        let mut A_6587: f64 = f64::NAN;
        let mut sx_6588: f64 = f64::NAN;
        let mut x_6589: i64 = 0;
        let mut i_6590: i64 = 0;
        let mut o_6591: f64 = f64::NAN;
        let mut up_6592: f64 = f64::NAN;
        let mut H0_6593: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6594: Ta<f32> = <Ta<f32>>::u();
        let mut yy_6595: f64 = f64::NAN;
        let mut u_6596: f64 = f64::NAN;
        let mut wa_6597: f64 = f64::NAN;
        let mut wb_6598: f64 = f64::NAN;
        let mut wc_6599: f64 = f64::NAN;
        let mut X_6600: f64 = f64::NAN;
        let mut Y_6601: f64 = f64::NAN;
        let mut d_6602: f64 = f64::NAN;
        let mut s_6603: f64 = f64::NAN;
        let mut a_6604: f64 = f64::NAN;
        let mut b_6605: f64 = f64::NAN;
        let mut q_6606: f64 = f64::NAN;
        let mut b1_6607: f64 = f64::NAN;
        let mut b2_6608: f64 = f64::NAN;
        let mut q_2_9414: f64 = f64::NAN;
        let mut b1_2_9416: f64 = f64::NAN;
        let mut b2_2_9418: f64 = f64::NAN;
        L_6585 = J_6583.L_.get();
        p_6586 = J_6583.p_.get();
        A_6587 = p_6586.get(0);
        sx_6588 = (1.0 / p_6586.get(1));
        o_6591 = (y_6584 * 128.0);
        up_6592 = J_6583.up_.get();
        H0_6593 = J_6583.h_.get();
        D0_6594 = J_6583.d_.get();
        x_6589 = 0;;
        'l1: while (x_6589 < 128) {
            yy_6595 = (y_6584 - (((x_6589 - 40) as f64) * p_6586.get(5)));
            u_6596 = (((x_6589 as f64) * sx_6588) + (up_6592 * 2.0));
            wa_6597 = (self.f_n2_944(((u_6596 * 0.13) + 7.0), ((yy_6595 * 0.15) + (up_6592 * 0.5))) - 0.5);
            wb_6598 = (self.f_n2_944(((u_6596 * 0.13) + 50.0), (((yy_6595 * 0.15) + 4.0) + (up_6592 * 0.5))) - 0.5);
            wc_6599 = (self.f_n2_944(((u_6596 * 0.38) + 19.0), ((yy_6595 * 0.42) + up_6592)) - 0.5);
            X_6600 = ((x_6589 as f64) + ((((wa_6597 * 5.4) + (wc_6599 * 1.8)) * A_6587) * (if (p_6586.get(1) > 2.0) { 2.4 } else { 1.0 })));
            Y_6601 = (yy_6595 + (((wb_6598 * 3.6) + (wc_6599 * 1.2)) * (0.3 + (0.7 * A_6587))));
            d_6602 = -9.0;
            s_6603 = 0.0;
            i_6590 = 0;;
            'l2: while (i_6590 < 48) {
                'c2: {
                    a_6604 = ((X_6600 - L_6585.get(i_6590)) / L_6585.get((i_6590 + 2)));
                    b_6605 = ((Y_6601 - L_6585.get((i_6590 + 1))) / L_6585.get((i_6590 + 3)));
                    q_6606 = ((a_6604 * a_6604) + (b_6605 * b_6605));
                    if (q_6606 > 2.2) {
                        break 'c2;
                    }
                    q_2_9414 = ((1.0 - m::sqrt(q_6606)) * m::min(L_6585.get((i_6590 + 2)), (L_6585.get((i_6590 + 3)) * 1.3)));;
                    if (q_2_9414 > d_6602) {
                        s_6603 = d_6602;;
                        d_6602 = q_2_9414;;
                    } else {
                        if (q_2_9414 > s_6603) {
                            s_6603 = q_2_9414;;
                        }
                    }
                }
                i_6590 = (i_6590 + 4);;
            }
            if ((s_6603 > 0.0) && (d_6602 > 0.0)) {
                d_6602 = (d_6602 + (m::min(d_6602, s_6603) * 0.25));;
            }
            if (y_6584 > p_6586.get(4)) {
                d_6602 = (d_6602 - ((y_6584 - p_6586.get(4)) * 2.0));;
            }
            b1_6607 = (self.f_n2_944((((u_6596 * 0.15) + 33.0) + (wc_6599 * 0.5)), ((yy_6595 * 0.18) + (up_6592 * 0.8))) - 0.5);
            b2_6608 = (self.f_n2_944(((u_6596 * 0.34) + 2.0), ((yy_6595 * 0.38) + (up_6592 * 1.2))) - 0.5);
            b1_2_9416 = m::sqrt((((b1_6607 * b1_6607) * 4.0) + 0.02));;
            b2_2_9418 = m::sqrt((((b2_6608 * b2_6608) * 4.0) + 0.03));;
            D0_6594.setf((o_6591 + (x_6589 as f64)), (d_6602 + ((((b1_2_9416 * 1.4) + (b2_2_9418 * 1.1)) - 0.9) * A_6587)));;
            H0_6593.setf((o_6591 + (x_6589 as f64)), ((m::sqrt((m::max(0.0, d_6602) * 14.0)) + ((b1_2_9416 * 4.2) * A_6587)) + ((b2_2_9418 * 1.4) * A_6587)));;
            x_6589 = x_6589 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ctone_946_0(&self, J_6609: &R<S21>, y_6610: i64) {
        let mut o_6611: i64 = 0;
        let mut x_6612: i64 = 0;
        let mut H0_6613: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6614: Ta<f32> = <Ta<f32>>::u();
        let mut p_6615: Arr<f64> = <Arr<f64>>::u();
        let mut V_6616: Ta<f32> = <Ta<f32>>::u();
        let mut M_6617: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6618: f64 = f64::NAN;
        let mut ly_6619: f64 = f64::NAN;
        let mut u_6620: i64 = 0;
        let mut dn_6621: i64 = 0;
        let mut bs_6622: f64 = f64::NAN;
        let mut j_6623: i64 = 0;
        let mut l_6624: i64 = 0;
        let mut r_6625: i64 = 0;
        let mut gx_6626: f64 = f64::NAN;
        let mut gy_6627: f64 = f64::NAN;
        let mut t_6628: f64 = f64::NAN;
        let mut t_2_9425: f64 = f64::NAN;
        o_6611 = (y_6610 * 128);
        H0_6613 = J_6609.h_.get();
        D0_6614 = J_6609.d_.get();
        p_6615 = J_6609.p_.get();
        V_6616 = J_6609.v_.get();
        M_6617 = J_6609.a_.get();
        lx_6618 = J_6609.lx_.get();
        ly_6619 = J_6609.ly_.get();
        u_6620 = (if (y_6610 > 1) { (128 * 2) } else { (y_6610 * 128) });
        dn_6621 = (if (y_6610 < (43 - 2)) { (128 * 2) } else { (((43 - 1) - y_6610) * 128) });
        bs_6622 = m::min(38.0, p_6615.get(4));
        x_6612 = 0;;
        'l1: while (x_6612 < 128) {
            j_6623 = (o_6611 + x_6612);
            l_6624 = (if (x_6612 > 1) { 2 } else { x_6612 });
            r_6625 = (if (x_6612 < (128 - 2)) { 2 } else { ((128 - 1) - x_6612) });
            gx_6626 = ((H0_6613.get((j_6623 + r_6625)) - H0_6613.get((j_6623 - l_6624))) * 0.14);
            gy_6627 = ((H0_6613.get((j_6623 + dn_6621)) - H0_6613.get((j_6623 - u_6620))) * 0.14);
            t_6628 = ((gx_6626 * (-lx_6618)) + (gy_6627 * (-ly_6619)));
            t_2_9425 = (t_6628 / m::sqrt(((1.0 + (gx_6626 * gx_6626)) + (gy_6627 * gy_6627))));;
            { let t0 = j_6623; let t1 = self.f_clamp_2_3((((0.58 + (t_2_9425 * 0.62)) + (((0.5 - ((y_6610 as f64) / bs_6622)) * p_6615.get(3)) * 0.62)) + ((((x_6612 - 50) as f64) * lx_6618) * 0.004)), 0, 0.999); V_6616.set(t0, t1); };
            { let t2 = j_6623; let t3 = self.f_clamp_2_0(((D0_6614.get(j_6623) * p_6615.get(2)) + 0.35), 0, 1); M_6617.set(t2, t3); };
            x_6612 = x_6612 + 1;
        }
    }

    fn f_ctone_946_1(&self, J_6609: &R<S21>, y_6610: f64) {
        let mut o_6611: f64 = f64::NAN;
        let mut x_6612: i64 = 0;
        let mut H0_6613: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6614: Ta<f32> = <Ta<f32>>::u();
        let mut p_6615: Arr<f64> = <Arr<f64>>::u();
        let mut V_6616: Ta<f32> = <Ta<f32>>::u();
        let mut M_6617: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6618: f64 = f64::NAN;
        let mut ly_6619: f64 = f64::NAN;
        let mut u_6620: f64 = f64::NAN;
        let mut dn_6621: f64 = f64::NAN;
        let mut bs_6622: f64 = f64::NAN;
        let mut j_6623: f64 = f64::NAN;
        let mut l_6624: i64 = 0;
        let mut r_6625: i64 = 0;
        let mut gx_6626: f64 = f64::NAN;
        let mut gy_6627: f64 = f64::NAN;
        let mut t_6628: f64 = f64::NAN;
        let mut t_2_9425: f64 = f64::NAN;
        o_6611 = (y_6610 * 128.0);
        H0_6613 = J_6609.h_.get();
        D0_6614 = J_6609.d_.get();
        p_6615 = J_6609.p_.get();
        V_6616 = J_6609.v_.get();
        M_6617 = J_6609.a_.get();
        lx_6618 = J_6609.lx_.get();
        ly_6619 = J_6609.ly_.get();
        u_6620 = (if (y_6610 > 1.0) { ((128 * 2) as f64) } else { (y_6610 * 128.0) });
        dn_6621 = (if (y_6610 < ((43 - 2) as f64)) { ((128 * 2) as f64) } else { ((((43 - 1) as f64) - y_6610) * 128.0) });
        bs_6622 = m::min(38.0, p_6615.get(4));
        x_6612 = 0;;
        'l1: while (x_6612 < 128) {
            j_6623 = (o_6611 + (x_6612 as f64));
            l_6624 = (if (x_6612 > 1) { 2 } else { x_6612 });
            r_6625 = (if (x_6612 < (128 - 2)) { 2 } else { ((128 - 1) - x_6612) });
            gx_6626 = ((H0_6613.getf((j_6623 + (r_6625 as f64))) - H0_6613.getf((j_6623 - (l_6624 as f64)))) * 0.14);
            gy_6627 = ((H0_6613.getf((j_6623 + dn_6621)) - H0_6613.getf((j_6623 - u_6620))) * 0.14);
            t_6628 = ((gx_6626 * (-lx_6618)) + (gy_6627 * (-ly_6619)));
            t_2_9425 = (t_6628 / m::sqrt(((1.0 + (gx_6626 * gx_6626)) + (gy_6627 * gy_6627))));;
            { let t0 = j_6623; let t1 = self.f_clamp_2_3((((0.58 + (t_2_9425 * 0.62)) + (((0.5 - (y_6610 / bs_6622)) * p_6615.get(3)) * 0.62)) + ((((x_6612 - 50) as f64) * lx_6618) * 0.004)), 0, 0.999); V_6616.setf(t0, t1); };
            { let t2 = j_6623; let t3 = self.f_clamp_2_0(((D0_6614.getf(j_6623) * p_6615.get(2)) + 0.35), 0, 1); M_6617.setf(t2, t3); };
            x_6612 = x_6612 + 1;
        }
    }

    fn f_cfield_949(&self, S_6635: &R<S8>, k_6636: &R<S12>) {
        let mut y_6637: i64 = 0;
        let mut m_6638: f64 = f64::NAN;
        let mut a_6639: R<S21> = <R<S21>>::u();
        let mut y_2_9430: i64 = 0;
        m_6638 = (if (S_6635.d[1].get() < 9.0) { 4.4 } else { (if (S_6635.d[1].get() < 22.0) { 3.6 } else { 2.4 }) });
        if !S_6635.A_.get().some() {
            {  let t0 = self.f_cinit_947(); S_6635.A_.set(t0); };
            {  let t1 = self.f_cinit_947(); S_6635.B_.set(t1); };
            {  let t2 = self.f_cinit_947(); S_6635.N_.set(t2); };
            (Arr::<R<S21>>::of(vec![S_6635.A_.get(), S_6635.B_.get()])).for_each(|b0_: R<S21>, b1_: i64| { let mut J_6640: R<S21> = b0_; let mut i_6641: i64 = b1_;         if (i_6641 != 0) {
            {  let t3 = S_6635.d[3].get(); let t4 = (t3 + 0.04); S_6635.d[3].set(t4);  };
        }
        self.f_cset_948(&S_6635, &k_6636, &J_6640);
        y_6637 = 0;;
        'l1: while (y_6637 < 43) {
            self.f_crow_945(&J_6640, (y_6637 as f64));
            y_6637 = y_6637 + 1;
        }
        y_2_9430 = 0;;
        'l2: while (y_2_9430 < 43) {
            self.f_ctone_946_0(&J_6640, y_2_9430);
            y_2_9430 = y_2_9430 + 1;
        }
 });
            self.f_cset_948(&S_6635, &k_6636, &S_6635.N_.get());
            S_6635.d[39].set(0.0);;
            S_6635.d[40].set(0.0);;
        }
        {  let t5 = S_6635.d[40].get(); let t6 = (t5 + m_6638); S_6635.d[40].set(t6);  };
        'l3: while ((S_6635.d[39].get() < S_6635.d[40].get()) && (S_6635.d[39].get() < ((43 + 1) as f64))) {
            if (S_6635.d[39].get() < 43.0) {
                self.f_crow_945(&S_6635.N_.get(), S_6635.d[39].get());
            }
            if (S_6635.d[39].get() > 1.0) {
                self.f_ctone_946_1(&S_6635.N_.get(), (S_6635.d[39].get() - 2.0));
            }
            if (S_6635.d[39].get() == 43.0) {
                self.f_ctone_946_0(&S_6635.N_.get(), (43 - 1));
            }
            {  let t7 = S_6635.d[39].get(); let n_ = t7 + 1.0; S_6635.d[39].set(n_);  };
        }
        if (S_6635.d[40].get() >= ((43 + 3) as f64)) {
            a_6639 = S_6635.A_.get();
            S_6635.A_.set(S_6635.B_.get());;
            S_6635.B_.set(S_6635.N_.get());;
            S_6635.N_.set(a_6639.clone());;
            S_6635.d[39].set(0.0);;
            S_6635.d[40].set(0.0);;
            self.f_cset_948(&S_6635, &k_6636, &S_6635.N_.get());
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

    fn f_make_595(&self, c_3777: &R<S25>) -> R<S13> {
        let mut f_3778: R<S13> = <R<S13>>::u();
        f_3778 = R::new(S13 { m_: JC::new(<R<S26>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(144)) { 1.0 } else { (if (c_3777.size_.get() == Sym(143)) { 0.66 } else { (if (c_3777.size_.get() == Sym(145)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8453: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8453 = (K_3783 - 1);;
        'l2: while (i_2_8453 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8453) * ((i_2_8453 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8453);;
            o_3795.set(i_2_8453, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8453 = i_2_8453 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(146) } };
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
        let mut j_2_8437: i64 = 0;
        let mut f_2_8438: f64 = f64::NAN;
        let mut g_2_8439: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8438 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8439 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8437 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8438)) + (l_g_NZ_3703.get((a_3745 + j_2_8437)) * f_2_8438)) * (1.0 - g_2_8439)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8438)) + (l_g_NZ_3703.get((b_3746 + j_2_8437)) * f_2_8438)) * g_2_8439));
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
        let mut m_3824: R<S26> = <R<S26>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8456: i64 = 0;
        let mut y_3_8457: i64 = 0;
        let mut y_4_8458: i64 = 0;
        let mut y_5_8459: i64 = 0;
        let mut y_6_8460: i64 = 0;
        let mut x_3_8462: i64 = 0;
        let mut x_4_8463: i64 = 0;
        let mut x_5_8464: i64 = 0;
        let mut d_3_8466: f64 = f64::NAN;
        let mut c_3_8468: i64 = 0;
        let mut c_4_8469: i64 = 0;
        let mut c_5_8470: i64 = 0;
        let mut b_3_8472: f64 = f64::NAN;
        let mut a_3_8474: f64 = f64::NAN;
        let mut a_4_8475: f64 = f64::NAN;
        let mut i_3_8477: i64 = 0;
        let mut i_4_8478: i64 = 0;
        let mut i_5_8479: i64 = 0;
        let mut p_3_8481: i64 = 0;
        let mut p_4_8482: f64 = f64::NAN;
        let mut j_3_8484: i64 = 0;
        let mut j_4_8485: i64 = 0;
        let mut q_3_8487: i64 = 0;
        let mut q_4_8488: f64 = f64::NAN;
        let mut g_3_8490: i64 = 0;
        let mut g_4_8491: f64 = f64::NAN;
        let mut g_5_8492: f64 = f64::NAN;
        let mut g_6_8493: f64 = f64::NAN;
        let mut g_7_8494: f64 = f64::NAN;
        let mut g_8_8495: f64 = f64::NAN;
        let mut e_3_8497: f64 = f64::NAN;
        let mut e_4_8498: R<S27> = <R<S27>>::u();
        let mut hi_3_8501: f64 = f64::NAN;
        let mut lo_3_8503: f64 = f64::NAN;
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
                g_3_8490 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8490, (a_3813 / d_3816));;
                    H_3822.set(g_3_8490, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8490, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8497 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8497 > 1.01) {
            i_3_8477 = 0;;
            'l5: while (i_3_8477 < A_3821.len()) {
                { let t0 = i_3_8477; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8477) - 0.45) * e_3_8497)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8477; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8477) - 0.4) * e_3_8497)), 0, 1); U_3823.set(t2, t3); };
                i_3_8477 = i_3_8477 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S26 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S27>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8462 = 0;;
        'l6: while (x_3_8462 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8462; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8462; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8456 = 0;;
            'l7: while (y_2_8456 < h_3806) {
                if (A_3821.get(((((y_2_8456 + 1) * s_3807) + x_3_8462) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8462) < 0) {
                        m_3824.ty_.r().seti(x_3_8462, y_2_8456);;
                    }
                    m_3824.by_.r().seti(x_3_8462, y_2_8456);;
                }
                y_2_8456 = y_2_8456 + 1;
            }
            x_3_8462 = x_3_8462 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S27>>::of(vec![]));;
        i_4_8478 = 0;;
        'l8: while (i_4_8478 < 2) {
            c_3_8468 = 0;; y_3_8457 = 1;;
            'l9: while (y_3_8457 <= h_3806) {
                if (A_3821.get(((y_3_8457 * s_3807) + (if (i_4_8478 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8468 = c_3_8468 + 1;
                }
                y_3_8457 = y_3_8457 + 1;
            }
            q_3_8487 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8478; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8468 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8468 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8498 = R::new(S27 { p_: JC::new(Ta::<i32>::new(((q_3_8487 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8487 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8487 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8487 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8498.clone());
            d_3_8466 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8478 * 40) as f64));;
            x_4_8463 = 0;;
            'l10: while (x_4_8463 < q_3_8487) {
                u_3802 = (((x_4_8463 as f64) + 0.5) / (q_3_8487 as f64));;
                j_3_8484 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8463 as f64) * 1.35)))));;
                if (i_4_8478 != 0) {
                    j_3_8484 = ((w_3805 - 1) - j_3_8484);;
                }
                g_4_8491 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8474 = self.f_cl_590_1((m::pow(g_4_8491, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8463 as f64) * 0.17) / sx_3803) + d_3_8466), 3.0) * 2.0) + self.f_nz_591(((((x_4_8463 as f64) * 0.45) / sx_3803) + d_3_8466), 9.0))))), 0.05, 1);;
                a_4_8475 = (1.0 - ((1.0 - a_3_8474) * m::min(1.0, ((x_4_8463 as f64) / 3.0))));;
                b_3_8472 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8463 as f64) * 0.09) / sx_3803) + d_3_8466), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8458 = (h_3806 - 1);;
                'l11: while (y_4_8458 >= 0) {
                    if (A_3821.get(((((y_4_8458 + 1) * s_3807) + j_3_8484) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8458 as f64);;
                        }
                        lo_3826 = (y_4_8458 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8458 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8458 = y_4_8458 - 1;
                }
                if ((x_4_8463 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8463 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8498.m_.r().set(x_4_8463, (0.85 * m::min(1.0, (((x_4_8463 + 1) as f64) / 4.0))));;
                y_5_8459 = 0;;
                'l12: while (y_5_8459 < h_3806) {
                    'c12: {
                        g_5_8492 = (b_3_8472 + ((((y_5_8459 as f64) + 0.5) - b_3_8472) / (if ((y_5_8459 as f64) < b_3_8472) { a_4_8475 } else { (0.2 + (0.8 * a_4_8475)) })));;
                        p_3_8481 = i64f(m::floor(g_5_8492));;
                        if (((p_3_8481 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8481 > (-5))) {
                            p_3_8481 = 0;;
                        }
                        c_4_8469 = ((y_5_8459 * q_3_8487) + x_4_8463);;
                        if ((p_3_8481 < 0) || (p_3_8481 >= h_3806)) {
                            e_4_8498.k_.r().seti(c_4_8469, 0);;
                            break 'c12;
                        }
                        e_4_8498.p_.r().seti(c_4_8469, ((p_3_8481 * w_3805) + j_3_8484));;
                        g_6_8493 = ((0.5 + (self.f_nz_591((((((x_4_8463 as f64) * 0.1) / sx_3803) + ((y_5_8459 as f64) * 0.05)) + d_3_8466), ((((y_5_8459 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8463 as f64) * 0.31) / sx_3803) + d_3_8466), ((((y_5_8459 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8498.k_.get(); let t15 = c_4_8469; let t16 = self.f_cl_590_0((((g_6_8493 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8481 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8498.k_.get(); let t18 = c_4_8469; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8463 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8494 = self.f_cl_590_0((((p_3_8481 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8498.v_.get(); let t22 = c_4_8469; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8494)) + (0.4 * self.f_nz_591(((((x_4_8463 as f64) * 0.13) / sx_3803) + d_3_8466), ((((y_5_8459 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8478 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8459 = y_5_8459 + 1;
                }
                x_4_8463 = x_4_8463 + 1;
            }
            i_4_8478 = i_4_8478 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8479 = 0;;
        'l13: while (i_5_8479 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8479)) {
                y_6_8460 = 0;;
                'l14: while (y_6_8460 < h_3806) {
                    'c14: {
                        x_5_8464 = 0;;
                        'l15: while ((x_5_8464 < w_3805) && (A_3821.get((((y_6_8460 + 1) * s_3807) + (if (i_5_8479 != 0) { (w_3805 - x_5_8464) } else { (x_5_8464 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8460 * w_3805) + (if (i_5_8479 != 0) { ((w_3805 - 1) - x_5_8464) } else { x_5_8464 })), 1);;
                            x_5_8464 = x_5_8464 + 1;
                        }
                        if (x_5_8464 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8485 = 0;;
                        'l16: while ((j_4_8485 < 26) && ((x_5_8464 + j_4_8485) < w_3805)) {
                            c_5_8470 = (if (i_5_8479 != 0) { (((w_3805 - 1) - x_5_8464) - j_4_8485) } else { (x_5_8464 + j_4_8485) });;
                            g_8_8495 = ((0.45 + (self.f_nz_591(((((c_5_8470 as f64) * 0.09) / sx_3803) + ((i_5_8479 * 40) as f64)), ((((y_6_8460 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8470 as f64) * 0.3) / sx_3803), ((((y_6_8460 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8460 * w_3805) + c_5_8470); let t26 = m::max(m_3824.F_.r().get(((y_6_8460 * w_3805) + c_5_8470)), (1.0 - self.f_cl_590_0((((j_4_8485 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8495, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8460 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8470 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8460 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8485 = j_4_8485 + 1;
                        }
                    }
                    y_6_8460 = y_6_8460 + 1;
                }
            }
            i_5_8479 = i_5_8479 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8482 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8488 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8482) + (((v3_3801 - 0.5) * q_4_8488) * 0.4)));;
        lo_3_8503 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8501 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8503 = { let a_ = f_3796.rest_.get(); hi_3_8501 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8503, hi_3_8501))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S26> = <R<S26>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8504: f64 = f64::NAN;
        let mut p_2_8505: i64 = 0;
        let mut p_3_8506: f64 = f64::NAN;
        let mut p_4_8507: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8508: i64 = 0;
        let mut a_3_8509: f64 = f64::NAN;
        let mut u_2_8510: f64 = f64::NAN;
        let mut u_3_8511: f64 = f64::NAN;
        let mut u_4_8512: f64 = f64::NAN;
        let mut i_3_8514: i64 = 0;
        let mut k_3_8516: f64 = f64::NAN;
        let mut k_4_8517: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8504 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8504 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8504) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8504);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8504);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8504 < 0.004)) {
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
        if ((w_2_8504 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8504 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8508 = 0;;
            'l1: while (a_2_8508 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8508 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8505 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8505 > 0) && ((p_2_8505 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8505) - m_3838.ty_.r().geti(p_2_8505)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8508 = a_2_8508 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8506 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8506) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8506) as f64)) + (((m_3838.by_.r().getif(p_3_8506) - m_3838.ty_.r().getif(p_3_8506)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8509 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8507 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8507 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8514 = 0;;
            'l2: while (i_3_8514 < p_4_8507.len()) {
                'c2: {
                    u_2_8510 = (f_3830.ub_.get() - p_4_8507.at(i_3_8514)[0]);;
                    if (u_2_8510 < 0.0) {
                        break 'c2;
                    }
                    u_3_8511 = ((if (u_2_8510 < 0.07) { (u_2_8510 / 0.07) } else { m::exp(((-(u_2_8510 - 0.07)) * 4.2)) }) * p_4_8507.at(i_3_8514)[1]);;
                    if (u_3_8511 >= a_3_8509) {
                        a_3_8509 = u_3_8511;;
                        {  let t16 = ((if (((i_3_8514 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8514) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8514 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8514 = i_3_8514 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8512 = ((f_3830.ub_.get() - p_4_8507.at(1)[0]) - 0.03);;
                k_3_8516 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8512 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8512 < k_3_8516) { 1.0 } else { m::exp(((-(u_4_8512 - k_3_8516)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8517 = (self.f_cl_590_0(((w_2_8504 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8509 < 0.02) { 1e-9 } else { (a_3_8509 * k_4_8517) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8517)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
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

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7299: i64 = 0;
        let mut y_2_7300: i64 = 0;
        let mut c_2_7301: Arr<f64> = <Arr<f64>>::u();
        x_2_7299 = x_367;;
        y_2_7300 = y_368;;
        if (((((x_2_7299 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7299 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7300 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7300 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7301 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7300 * 128) + x_2_7299) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7301.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7301.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7301.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7301.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7301.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7301.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_wStars_91(&self, k_838: &R<S12>, y0_839: i64, y1_840: i64, n_841: i64, seed_842: i64, dim_843: f64) {
        let mut a_844: f64 = f64::NAN;
        let mut i_845: i64 = 0;
        let mut r_846: RngF = <RngF>::u();
        let mut sx_847: i64 = 0;
        let mut sy_848: i64 = 0;
        let mut ph_849: f64 = f64::NAN;
        let mut br_850: f64 = f64::NAN;
        a_844 = (self.f_clamp_2_0(((0.08 - k_838.el_.get()) * 3.0), 0, 1) * (if dim_843.is_nan() { 1.0 } else { dim_843 }));
        a_844 = (a_844 * (if k_838.storm_.get() { 0.1 } else { (if k_838.rain_.get() { 0.2 } else { (if k_838.snow_.get() { 0.25 } else { (if k_838.cloudy_.get() { 0.45 } else { 1.0 }) }) }) }));;
        if (a_844 < 0.03) {
            return;
        }
        r_846 = RngF::of((seed_842 as f64));
        i_845 = 0;;
        'l1: while (i_845 < n_841) {
            sx_847 = i64f(m::floor((r_846.clone().next() * 128.0)));
            sy_848 = (y0_839 + i64f(m::floor((r_846.clone().next() * ((y1_840 - y0_839) as f64)))));
            ph_849 = r_846.clone().next();
            br_850 = (0.5 + (r_846.clone().next() * 0.5));
            self.f_px_20(sx_847, sy_848, &(if (br_850 > 0.85) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![200.0, 208.0, 255.0]) }), ((a_844 * br_850) * (0.65 + (0.35 * m::sin(((k_838.t_.get() * 0.8) + (ph_849 * 9.0)))))));
            i_845 = i_845 + 1;
        }
    }

    fn f_halo_952(&self, cx_6670: f64, cy_6671: f64, r_6672: f64, q_6673: &Arr<f64>, a_6674: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6670 = cx_6670;
        let mut cy_6671 = cy_6671;
        let mut n_6675: f64 = f64::NAN;
        let mut T_6676: Ta<f32> = <Ta<f32>>::u();
        let mut i_6677: i64 = 0;
        let mut j_6678: i64 = 0;
        let mut v_6679: i64 = 0;
        let mut p_6680: f64 = f64::NAN;
        let mut x0_6681: f64 = f64::NAN;
        let mut x1_6682: f64 = f64::NAN;
        let mut y1_6683: f64 = f64::NAN;
        let mut q0_6684: f64 = f64::NAN;
        let mut q1_6685: f64 = f64::NAN;
        let mut q2_6686: f64 = f64::NAN;
        let mut o_6687: f64 = f64::NAN;
        let mut q_2_9448: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9450: f64 = f64::NAN;
        let mut i_3_9452: f64 = f64::NAN;
        let mut v_2_9453: f64 = f64::NAN;
        let mut v_4_9455: f64 = f64::NAN;
        n_6675 = (r_6672 + 1.0);
        T_6676 = self.g_HT_6479.get(r_6672);
        if !T_6676.clone().some() {
            T_6676 = { let t0 = r_6672; let t1 = Ta::<f32>::new((n_6675 * n_6675)); self.g_HT_6479.set(t0, t1.clone()); t1 };;
            j_6678 = 0;;
            'l1: while ((j_6678 as f64) < n_6675) {
                i_6677 = 0;;
                'l2: while ((i_6677 as f64) < n_6675) {
                    'c2: {
                        v_6679 = ((i_6677 * i_6677) + (j_6678 * j_6678));;
                        if ((v_6679 as f64) >= (r_6672 * r_6672)) {
                            break 'c2;
                        }
                        v_2_9453 = (1.0 - (m::sqrt((v_6679 as f64)) / r_6672));;
                        T_6676.setf((((j_6678 as f64) * n_6675) + (i_6677 as f64)), (((v_2_9453 * (0.5 + (0.5 * v_2_9453))) * 1.5) / 255.0));;
                    }
                    i_6677 = i_6677 + 1;
                }
                j_6678 = j_6678 + 1;
            }
        }
        q_2_9448 = self.f_C_1(&q_6673);;
        cx_6670 = ((i32f(cx_6670) | i32i(0)) as f64);;
        cy_6671 = ((i32f(cy_6671) | i32i(0)) as f64);;
        q0_6684 = (q_2_9448.get(0) * a_6674);
        q1_6685 = (q_2_9448.get(1) * a_6674);
        q2_6686 = (q_2_9448.get(2) * a_6674);
        x0_6681 = m::max((-r_6672), (-cx_6670));;
        x1_6682 = m::min(r_6672, (((128 - 1) as f64) - cx_6670));;
        y1_6683 = m::min(r_6672, (((64 - 1) as f64) - cy_6671));;
        j_3_9450 = m::max((-r_6672), (-cy_6671));;
        'l3: while (j_3_9450 <= y1_6683) {
            o_6687 = ((if (j_3_9450 < 0.0) { (-j_3_9450) } else { j_3_9450 }) * n_6675);
            p_6680 = (((((cy_6671 + j_3_9450) * 128.0) + cx_6670) + x0_6681) * 3.0);;
            i_3_9452 = x0_6681;;
            'l4: while (i_3_9452 <= x1_6682) {
                'c4: {
                    v_4_9455 = T_6676.getf((o_6687 + (if (i_3_9452 < 0.0) { (-i_3_9452) } else { i_3_9452 })));;
                    if (v_4_9455 == 0.0) {
                        break 'c4;
                    }
                    { let t2 = p_6680; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((((255 - l_g_fb_5.getif(p_6680)) as f64) * q0_6684) * v_4_9455)); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (p_6680 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((((255 - l_g_fb_5.getif((p_6680 + 1.0))) as f64) * q1_6685) * v_4_9455)); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (p_6680 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((((255 - l_g_fb_5.getif((p_6680 + 2.0))) as f64) * q2_6686) * v_4_9455)); l_g_fb_5.setf(t8, t10);  };
                }
                i_3_9452 = i_3_9452 + 1.0; p_6680 = (p_6680 + 3.0);;
            }
            j_3_9450 = j_3_9450 + 1.0;
        }
    }

    fn f_px_616_0(&self, x_4139: i64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_disc_620_0(&self, cx_4166: i64, cy_4167: i64, r_4168: i64, q_4169: &Arr<f64>, a_4170: f64) {
        let mut rr_4171: f64 = f64::NAN;
        let mut i_4172: i64 = 0;
        let mut j_4173: i64 = 0;
        let mut q_2_8626: Arr<f64> = <Arr<f64>>::u();
        rr_4171 = (((r_4168 * r_4168) as f64) + ((r_4168 as f64) * 0.6));
        q_2_8626 = self.f_C_1(&q_4169);;
        j_4173 = (-r_4168);;
        'l1: while (j_4173 <= r_4168) {
            i_4172 = (-r_4168);;
            'l2: while (i_4172 <= r_4168) {
                if ((((i_4172 * i_4172) + (j_4173 * j_4173)) as f64) <= rr_4171) {
                    self.f_px_616_0((cx_4166 + i_4172), (cy_4167 + j_4173), &q_2_8626, a_4170);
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
        let mut q_2_8624: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8624 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8624, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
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

    fn f_ramp_642(&self, st_4297: &Arr<Arr<f64>>, n_4298: f64) -> Arr<Arr<f64>> {
        let mut o_4299: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4300: i64 = 0;
        let mut t_4301: f64 = f64::NAN;
        let mut j_4302: i64 = 0;
        o_4299 = Arr::<Arr<f64>>::of(vec![]);
        i_4300 = 0;;
        'l1: while (i_4300 < 16) {
            t_4301 = (((i_4300 as f64) / 15.0) * ((st_4297.len() - 1) as f64));
            j_4302 = (st_4297.len() - 2).min(i64f(m::floor(t_4301)));
            let _ = o_4299.clone().push(self.f_mix_615(&st_4297.get(j_4302), &st_4297.get((j_4302 + 1)), (t_4301 - (j_4302 as f64))));
            i_4300 = i_4300 + 1;
        }
        return o_4299.clone();
    }

    fn f_cshade_951(&self, S_6642: &R<S8>, R_6643: &Arr<Arr<f64>>, lf_6644: f64, am_6645: i64, g_6646: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6647: f64 = f64::NAN;
        let mut a_6648: R<S21> = <R<S21>>::u();
        let mut b_6649: R<S21> = <R<S21>>::u();
        let mut av_6650: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6651: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6652: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6653: Ta<f32> = <Ta<f32>>::u();
        let mut i_6654: i64 = 0;
        let mut j_6655: i64 = 0;
        let mut v_6656: f64 = f64::NAN;
        let mut z_6657: f64 = f64::NAN;
        let mut q_6658: Arr<f64> = <Arr<f64>>::u();
        let mut h_6659: f64 = f64::NAN;
        let mut x_6660: i64 = 0;
        let mut y_6661: i64 = 0;
        let mut dx_6662: f64 = f64::NAN;
        let mut dy_6663: f64 = f64::NAN;
        let mut a0_6664: f64 = f64::NAN;
        let mut a1_6665: f64 = f64::NAN;
        let mut a2_6666: f64 = f64::NAN;
        let mut fl_6667: bool = false;
        let mut lx_6668: f64 = f64::NAN;
        let mut ly_6669: f64 = f64::NAN;
        let mut dx_2_9441: f64 = f64::NAN;
        let mut dx_3_9442: f64 = f64::NAN;
        let mut dy_2_9444: f64 = f64::NAN;
        let mut h_2_9446: f64 = f64::NAN;
        f_6647 = m::min(1.0, (S_6642.d[40].get() / ((43 + 3) as f64)));
        a_6648 = S_6642.A_.get();
        b_6649 = S_6642.B_.get();
        av_6650 = a_6648.v_.get();
        bv_6651 = b_6649.v_.get();
        aa_6652 = a_6648.a_.get();
        ba_6653 = b_6649.a_.get();
        j_6655 = 0;
        fl_6667 = ((lf_6644 + (am_6645 as f64)) > 0.01);
        lx_6668 = S_6642.d[24].get();
        ly_6669 = S_6642.d[25].get();
        i_6654 = 0;;
        'l1: while (i_6654 < 5504) {
            'c1: {
                v_6656 = (aa_6652.get(i_6654) + ((ba_6653.get(i_6654) - aa_6652.get(i_6654)) * f_6647));;
                if (v_6656 < 0.03) {
                    break 'c1;
                }
                z_6657 = (av_6650.get(i_6654) + ((bv_6651.get(i_6654) - av_6650.get(i_6654)) * f_6647));;
                q_6658 = R_6643.get((i32f((z_6657 * 16.0)) | i32i(0)));;
                a0_6664 = q_6658.get(0);;
                a1_6665 = q_6658.get(1);;
                a2_6666 = q_6658.get(2);;
                if fl_6667 {
                    x_6660 = (i32i(i_6654) & i32i(127));;
                    y_6661 = (i32i(i_6654) >> (7 & 31));;
                    dx_6662 = ((x_6660 as f64) - lx_6668);;
                    dy_6663 = ((y_6661 as f64) - ly_6669);;
                    h_6659 = (1.0 - (((dx_6662 * dx_6662) + ((dy_6663 * dy_6663) * 1.6)) / 520.0));;
                    h_2_9446 = (if (h_6659 > 0.0) { (((h_6659 * h_6659) * lf_6644) * (0.4 + (0.95 * z_6657))) } else { 0.0 });;
                    dx_2_9441 = (((x_6660 - 19) as f64) / 14.0);;
                    dy_2_9444 = (((y_6661 - 22) as f64) / 11.0);;
                    dx_3_9442 = ((1.0 - (dx_2_9441 * dx_2_9441)) - (dy_2_9444 * dy_2_9444));;
                    if (dx_3_9442 > 0.0) {
                        h_2_9446 = (h_2_9446 + ((am_6645 as f64) * dx_3_9442));;
                    }
                    if (h_2_9446 > 0.94) {
                        h_2_9446 = 0.94;;
                    }
                    a0_6664 = (a0_6664 + ((g_6646.get(0) - a0_6664) * h_2_9446));;
                    a1_6665 = (a1_6665 + ((g_6646.get(1) - a1_6665) * h_2_9446));;
                    a2_6666 = (a2_6666 + ((g_6646.get(2) - a2_6666) * h_2_9446));;
                }
                { let t0 = j_6655; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6664 - (l_g_fb_5.geti(j_6655) as f64)) * v_6656)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6655 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6665 - (l_g_fb_5.geti((j_6655 + 1)) as f64)) * v_6656)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6655 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6666 - (l_g_fb_5.geti((j_6655 + 2)) as f64)) * v_6656)); l_g_fb_5.set(t6, t8);  };
            }
            i_6654 = i_6654 + 1; j_6655 = (j_6655 + 3);;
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
        let mut u_2_8534: f64 = f64::NAN;
        let mut u_4_8536: f64 = f64::NAN;
        let mut n_2_8538: i64 = 0;
        let mut n_3_8539: i64 = 0;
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
                n_2_8538 = 0;;
                'l3: while (n_2_8538 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8538), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8538) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8538) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8538) * hw_3877[2])));;
                    n_2_8538 = n_2_8538 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8534 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8534)) + (self.f_lum_601(&b_3886) * u_2_8534)));;
                    n_3_8539 = 0;;
                    'l4: while (n_3_8539 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8539) * (1.0 - u_2_8534)) + (b_3886.get(n_3_8539) * u_2_8534)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8539); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8539))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8539 = n_3_8539 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8536 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8536)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8536)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8536)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S13>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S26> = <R<S26>>::u();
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
        let mut q_2_8521: f64 = f64::NAN;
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
                    q_2_8521 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8521) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8521 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8521 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8521 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8521) * a_3862) + (H_3849.getf((q_2_8521 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8521 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8521 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8521) * a_3862) + (U_3850.getf((q_2_8521 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8521 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8521 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S26> = <R<S26>>::u();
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
        let mut m_3919: R<S26> = <R<S26>>::u();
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
        let mut lean_2_8557: f64 = f64::NAN;
        let mut run_2_8558: i64 = 0;
        let mut x_3_8560: i64 = 0;
        let mut k_3_8562: i64 = 0;
        let mut k_4_8563: f64 = f64::NAN;
        let mut k_5_8564: i64 = 0;
        let mut k_6_8565: i64 = 0;
        let mut k_7_8566: i64 = 0;
        let mut y0_3_8568: f64 = f64::NAN;
        let mut g_3_8570: f64 = f64::NAN;
        let mut n_3_8572: f64 = f64::NAN;
        let mut y_3_8575: f64 = f64::NAN;
        let mut y_4_8576: i64 = 0;
        let mut v_3_8578: f64 = f64::NAN;
        let mut v_4_8579: f64 = f64::NAN;
        let mut xx_2_8580: f64 = f64::NAN;
        let mut d_2_8581: i64 = 0;
        let mut i_3_8583: i64 = 0;
        let mut bn_3_8585: i64 = 0;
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
        x_3_8560 = best_3939;;
        k_3_8562 = (x_3_8560 - X_3915);;
        y0_3_8568 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8562) as f64));;
        g_3_8570 = self.f_gnd_603_0(&f_3914, x_3_8560);;
        f_3914.bx_.set((x_3_8560 as f64));;
        f_3914.by_.set(y0_3_8568);;
        n_3_8572 = (g_3_8570 - y0_3_8568);;
        lean_2_8557 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8578 = 0.0;;
        run_2_8558 = 0;;
        xx_3941 = (x_3_8560 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8575 = (y0_3_8568 - 3.0);;
        'l3: while (y_3_8575 < g_3_8570) {
            if ({ let o_ = run_2_8558; run_2_8558 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8560 as f64))) > (3.0 + (n_3_8572 * 0.2))) { (if (xx_3941 > (x_3_8560 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8563 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8578 = (((d_3928 as f64) * (if (k_4_8563 < 0.3) { 0.2 } else { (if (k_4_8563 < 0.65) { 0.5 } else { (if (k_4_8563 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8557);;
                run_2_8558 = (if ((v_3_8578 * v_3_8578) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8578), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8564 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8575, (if (y_3_8575 < y0_3_8568) { (0.35 + (0.2 * ((y_3_8575 - y0_3_8568) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8564 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8564 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8564) {
                    self.f_put_606(bn_3932, y_3_8575, (if (y_3_8575 < y0_3_8568) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8564 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8575, v_3_8578]);
            y_3_8575 = y_3_8575 + 1.0;
        }
        bn_3_8585 = (if (n_3_8572 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8583 = 0;;
        'l5: while (i_3_8583 < bn_3_8585) {
            'c5: {
                k_6_8565 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8583 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8585 as f64))) * n_3_8572))));;
                if (k_6_8565 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8565)[0];;
                by_3934 = S_3937.at(k_6_8565)[1];;
                d_2_8581 = (if ((i_3_8583 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8581 = (-d_2_8581);;
                }
                len_3935 = m::min(((g_3_8570 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8572)))) as f64));;
                v_4_8579 = ((d_2_8581 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8580 = (bx_3933 + (d_2_8581 as f64));;
                y_4_8576 = 1;;
                'l6: while ((y_4_8576 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8580)), (by_3934 + (y_4_8576 as f64)), (0.72 - ((0.5 * (y_4_8576 as f64)) / len_3935)), &f_3914);
                    k_7_8566 = i64f(m::round(xx_2_8580));;
                    xx_2_8580 = (xx_2_8580 + (v_4_8579 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8580)) - k_7_8566)).abs() > 1) && ((y_4_8576 as f64) < len_3935)) {
                        self.f_put_606((k_7_8566 + d_2_8581), (by_3934 + (y_4_8576 as f64)), (0.66 - ((0.5 * (y_4_8576 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8576 = y_4_8576 + 1;
                }
            }
            i_3_8583 = i_3_8583 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S13>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7284: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7284 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7284; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7284) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7284 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7284 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7284 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7284 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8593: f64 = f64::NAN;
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
                    q_2_8593 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8593)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8593)), (hb_3965 + ((246.0 - hb_3965) * q_2_8593)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S13>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S26> = <R<S26>>::u();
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
        let mut E_4005: R<S27> = <R<S27>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8595: f64 = f64::NAN;
        let mut R_2_8596: f64 = f64::NAN;
        let mut x_3_8599: f64 = f64::NAN;
        let mut x_4_8600: f64 = f64::NAN;
        let mut v_3_8602: f64 = f64::NAN;
        let mut v_4_8603: f64 = f64::NAN;
        let mut v_5_8604: f64 = f64::NAN;
        let mut v_6_8605: f64 = f64::NAN;
        let mut v_7_8606: f64 = f64::NAN;
        let mut v_8_8607: f64 = f64::NAN;
        let mut y_3_8609: f64 = f64::NAN;
        let mut y_4_8610: f64 = f64::NAN;
        let mut E_2_8612: R<S27> = <R<S27>>::u();
        let mut q_2_8613: f64 = f64::NAN;
        let mut p_3_8615: f64 = f64::NAN;
        let mut j_3_8618: f64 = f64::NAN;
        let mut i_3_8622: f64 = f64::NAN;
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
            R_2_8596 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8602 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8596);;
                if (v_3_8602 > 0.0) {
                    v_3_8602 = (v_3_8602 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8602) * v_3_8602)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8609 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8609 < h_3985) && ((y_3_8609 + Y_3987) < f_3974.y1_.get())) && ((y_3_8609 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8609 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8599 = xa_4000;;
            'l4: while (x_3_8599 < xb_4001) {
                'c4: {
                    e_2_8595 = 0.0;;
                    if ((x_3_8599 < 0.0) || (x_3_8599 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8599 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8599 < 0.0) { (((y_3_8609 * L_4006) - 1.0) - x_3_8599) } else { (((y_3_8609 * M_4007) + x_3_8599) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8595 = E_4005.m_.r().getf((if (x_3_8599 < 0.0) { (-1.0 - x_3_8599) } else { (x_3_8599 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8609 * w_3984) + x_3_8599);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8599 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8599));;
                            } else {
                                if (x_3_8599 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8599 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8609 + Y_3987) * bw_3976) + x_3_8599) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8603 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8595 != 0.0) {
                        v_4_8603 = (v_4_8603 + ((E_4005.v_.r().getf(q_3997) - v_4_8603) * e_2_8595));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8599 + 50.0)) * m_3982.gy_.r().getf(y_3_8609));;
                        v_4_8603 = (v_4_8603 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8603))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8604 = ((((i64f(m::floor(((v_4_8603 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8604 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8604 = 7.99;;
                        }
                        k_3996 = (v_5_8604 - ((i32f(v_5_8604) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8604) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8603) | i32i(0));;
                        v_4_8603 = (v_4_8603 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8603 } else { (if (v_4_8603 > 0.68) { ((v_4_8603 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8605 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8605 = (v_6_8605 + ((hz_4010.get(0) - v_6_8605) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8605 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8606 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8606 = (v_7_8606 + ((hz_4010.get(1) - v_7_8606) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8606 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8607 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8607 = (v_8_8607 + ((hz_4010.get(2) - v_8_8607) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8607 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8599 = x_3_8599 + 1.0;
            }
            y_3_8609 = y_3_8609 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8610 = f_3974.y0_.get();;
            'l5: while (y_4_8610 < Y_3987) {
                x_4_8600 = f_3974.x0_.get();;
                'l6: while (x_4_8600 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8615 = (x_4_8600 - (X_3986 as f64));;
                        if ((p_3_8615 < (-L_4006)) || (p_3_8615 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8615 < 0.0) || (p_3_8615 >= w_3984)) {
                            E_2_8612 = m_3982.en_.r().get((if (p_3_8615 < 0.0) { 0 } else { 1 }));;
                            q_2_8613 = (if (p_3_8615 < 0.0) { (-1.0 - p_3_8615) } else { (p_3_8615 - w_3984) });;
                            if ((E_2_8612.k_.r().getf(q_2_8613) * m_3982.a_.r().get(E_2_8612.p_.r().getif(q_2_8613))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8615) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8618 = (((y_4_8610 * bw_3976) + x_4_8600) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8618 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8622 = (((Y_3987 * bw_3976) + x_4_8600) * 3.0);;
                        buf_3975.setif(j_3_8618, buf_3975.getif(i_3_8622));;
                        buf_3975.setif((j_3_8618 + 1.0), buf_3975.getif((i_3_8622 + 1.0)));;
                        buf_3975.setif((j_3_8618 + 2.0), buf_3975.getif((i_3_8622 + 2.0)));;
                    }
                    x_4_8600 = x_4_8600 + 1.0;
                }
                y_4_8610 = y_4_8610 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_heavens_994(&self, k_7125: &R<S12>, S_7126: &R<S8>, Q_7127: &Arr<Arr<f64>>, lf_7128: f64, gq_7129: &Arr<f64>, am_7130: i64) {
        let mut w_7131: Ta<f64> = <Ta<f64>>::u();
        let mut x_7132: i64 = 0;
        let mut y_7133: i64 = 0;
        let mut q_7135: Arr<f64> = <Arr<f64>>::u();
        let mut v_7136: f64 = f64::NAN;
        let mut bow_7137: f64 = f64::NAN;
        let mut clr_7138: f64 = f64::NAN;
        let mut RQ_7139: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_7140: f64 = f64::NAN;
        let mut y_2_9705: i64 = 0;
        let mut y_3_9706: i64 = 0;
        let mut v_2_9707: f64 = f64::NAN;
        let mut v_3_9708: f64 = f64::NAN;
        let mut v_4_9709: f64 = f64::NAN;
        let mut x_3_9712: i64 = 0;
        w_7131 = S_7126.w_.get();
        bow_7137 = (self.f_smooth01_150(S_7126.d[19].get(), 0.0, 1.0) * self.f_clamp_2_0((1.0 - (k_7125.nW_.get() * 4.0)), 0, 1));
        y_7133 = 0;;
        'l1: while (y_7133 < (43 + 1)) {
            self.f_row_645(y_7133, &self.f_g3_646(&Arr::<Arr<f64>>::of(vec![Q_7127.get(0), Q_7127.get(1), Q_7127.get(2)]), m::pow(((y_7133 as f64) / 43.0), 1.1)));
            y_7133 = y_7133 + 1;
        }
        clr_7138 = ((((w_7131.get(0) + w_7131.get(1)) + w_7131.get(2)) + (w_7131.get(7) * 0.7)) + (w_7131.get(10) * 0.5));
        if (k_7125.nW_.get() > 0.02) {
            {  let t0 = {  let t1 = {  let t2 = {  let t3 = false; k_7125.cloudy_.set(t3); t3 }; k_7125.snow_.set(t2); t2 }; k_7125.rain_.set(t1); t1 }; k_7125.storm_.set(t0); };
            self.f_wStars_91(&k_7125, 0, 34, 44, 61, (clr_7138 * k_7125.nW_.get()));
        }
        v_7136 = ((k_7125.k1_.get() + ((w_7131.get(4) * 0.7) * k_7125.uW_.get())) * (1.0 - self.f_smooth01_150(S_7126.w_.r().get(10), 0.0, 0.5)));;
        if (v_7136 > 0.02) {
            q_7135 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_7127.get(6), 0.3);;
            self.f_halo_952(44.0, 37.0, 50.0, &q_7135, (0.42 * v_7136));
            self.f_halo_952(44.0, 37.0, 20.0, &q_7135, (0.55 * v_7136));
            v_2_9707 = (k_7125.uW_.get() * (((((w_7131.get(0) + w_7131.get(1)) + w_7131.get(2)) + w_7131.get(7)) + w_7131.get(10)) + ((w_7131.get(9) + w_7131.get(4)) * 0.7)));;
            if (v_2_9707 > 0.03) {
                self.f_disc_620_0(44, i64f(m::round((36.0 + (14.0 * k_7125.nW_.get())))), 6, &Arr::of(vec![255.0, 242.0, 192.0]), m::min(1.0, (v_2_9707 * 1.3)));
            }
        }
        v_3_9708 = (w_7131.get(4) * k_7125.dw_.get());;
        if (v_3_9708 > 0.02) {
            self.f_halo_952(17.0, 24.0, 24.0, &Arr::of(vec![255.0, 244.0, 208.0]), (0.5 * v_3_9708));
            self.f_disc_620_0(17, 24, 4, &Arr::of(vec![255.0, 252.0, 238.0]), (0.7 * v_3_9708));
        }
        v_4_9709 = ((((((((w_7131.get(0) + w_7131.get(1)) + w_7131.get(2)) + (w_7131.get(4) * 0.7)) + (w_7131.get(7) * 0.8)) + (w_7131.get(10) * 0.0)) + (w_7131.get(9) * 0.3)) * k_7125.nW_.get()) * (1.0 - self.f_smooth01_150(S_7126.w_.r().get(10), 0.0, 0.5)));;
        if (v_4_9709 > 0.02) {
            x_7132 = 20;;
            y_2_9705 = i64f(m::round((24.0 + (20.0 * (1.0 - k_7125.nW_.get())))));;
            self.f_halo_952((x_7132 as f64), (y_2_9705 as f64), 30.0, &Arr::of(vec![140.0, 164.0, 232.0]), (0.55 * v_4_9709));
            if (w_7131.get(4) > 0.05) {
                self.f_halo_952((x_7132 as f64), (y_2_9705 as f64), 44.0, &Arr::of(vec![168.0, 188.0, 232.0]), ((0.4 * w_7131.get(4)) * k_7125.nW_.get()));
            }
            self.f_disc_620_0(x_7132, y_2_9705, 5, &Arr::of(vec![251.0, 244.0, 220.0]), v_4_9709);
            self.f_rect_617_0((x_7132 - 3), (y_2_9705 - 2), 2, 3, &Arr::of(vec![216.0, 212.0, 204.0]), v_4_9709);
            self.f_rect_617_0((x_7132 + 1), (y_2_9705 + 1), 2, 2, &Arr::of(vec![216.0, 212.0, 204.0]), v_4_9709);
            self.f_px_616_1(x_7132, (y_2_9705 - 3), [228.0, 224.0, 212.0], v_4_9709);
        }
        self.f_cshade_951(&S_7126, &self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![Q_7127.get(3), Q_7127.get(4), Q_7127.get(5), Q_7127.get(6)]), f64::NAN), lf_7128, am_7130, &self.f_C_1(&gq_7129));
        if tr(S_7126.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7126.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7125.dw_.get(), k_7125.uW_.get(), k_7125.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7127.get(0), Q_7127.get(1), Q_7127.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (bow_7137 > 0.02) {
            RQ_7139 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) });
            y_3_9706 = 0;;
            'l2: while (y_3_9706 < 43) {
                x_3_9712 = 0;;
                'l3: while (x_3_9712 < 128) {
                    rd_7140 = m::sqrt(((((x_3_9712 - 70) * (x_3_9712 - 70)) + ((y_3_9706 - 60) * (y_3_9706 - 60))) as f64));
                    if ((rd_7140 < 72.0) && (rd_7140 >= 64.0)) {
                        self.f_px_616_0(x_3_9712, y_3_9706, &RQ_7139.get(5.min((i32f((((72.0 - rd_7140) / 8.0) * 6.0)) | i32i(0)))), ((0.56 * bow_7137) * m::min(m::min(1.0, ((72.0 - rd_7140) * 1.2)), ((rd_7140 - 63.4) * 1.2))));
                    }
                    x_3_9712 = x_3_9712 + 1;
                }
                y_3_9706 = y_3_9706 + 1;
            }
        }
    }

    fn f_keep_954(&self, B_6694: &Ta<f32>, h_6695: i64, back_6696: f64) {
        if tr(back_6696) {
            self.g_fb_5.put(&B_6694, 0.0);
        } else {
            B_6694.put(&(self.g_fb_5.slice(0.0, (((128 * h_6695) * 3) as f64))), f64::NAN);
        }
    }

    fn f_two_960(&self, m_6735: i64, a_6736: &Arr<f64>, b_6737: &Arr<f64>, c_6738: &Arr<f64>) {
        let mut i_6739: i64 = 0;
        let mut t_6740: f64 = f64::NAN;
        let mut q_6741: Arr<f64> = <Arr<f64>>::u();
        i_6739 = 0;;
        'l1: while (i_6739 < 8) {
            t_6740 = (((i_6739 as f64) / 7.0) * 2.0);;
            q_6741 = (if (t_6740 < 1.0) { self.f_mix_615(&a_6736, &b_6737, t_6740) } else { self.f_mix_615(&b_6737, &c_6738, (t_6740 - 1.0)) });;
            self.g_LR_6493.set(((m_6735 * 8) + i_6739), q_6741.clone());;
            i_6739 = i_6739 + 1;
        }
    }

    fn f_lands_961(&self, Q_6742: &Arr<Arr<f64>>) {
        let mut bl_6743: Arr<f64> = <Arr<f64>>::u();
        let mut a_6744: Arr<f64> = <Arr<f64>>::u();
        let mut b_6745: Arr<f64> = <Arr<f64>>::u();
        bl_6743 = self.f_mix_615(&Q_6742.get(2), &Q_6742.get(1), 0.45);
        a_6744 = self.f_mix_615(&bl_6743, &Q_6742.get(9), 0.3);
        b_6745 = self.f_mix_615(&bl_6743, &Q_6742.get(9), 0.62);
        self.f_two_960(1, &self.f_mix_615(&a_6744, &Q_6742.get(2), 0.16), &a_6744, &self.f_mix_615(&a_6744, &Q_6742.get(2), 0.3));
        self.f_two_960(2, &self.f_mix_615(&b_6745, &Q_6742.get(8), 0.3), &b_6745, &self.f_mix_615(&b_6745, &Q_6742.get(2), 0.2));
        self.f_two_960(3, &self.f_mix_615(&Q_6742.get(7), &Q_6742.get(8), 0.35), &Q_6742.get(8), &self.f_mix_615(&Q_6742.get(8), &Q_6742.get(9), 0.5));
        self.f_two_960(4, &self.f_mix_615(&Q_6742.get(7), &Q_6742.get(10), 0.45), &self.f_mix_615(&Q_6742.get(8), &Q_6742.get(11), 0.55), &self.f_mix_615(&Q_6742.get(12), &Q_6742.get(9), 0.45));
        self.f_two_960(5, &Q_6742.get(10), &Q_6742.get(11), &self.f_mix_615(&Q_6742.get(12), &Q_6742.get(11), 0.35));
        self.f_two_960(6, &self.f_mix_615(&Q_6742.get(9), &Q_6742.get(15), 0.4), &self.f_mix_615(&Q_6742.get(9), &Q_6742.get(14), 0.45), &self.f_mix_615(&Q_6742.get(9), &Q_6742.get(13), 0.45));
        self.f_two_960(7, &Q_6742.get(10), &Q_6742.get(11), &Q_6742.get(12));
    }

    fn f_paint_962(&self, k_6746: &R<S12>, S_6747: &R<S8>, y0_6748: i64, y1_6749: i64, hill_6750: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6751: i64 = 0;
        let mut j_6752: i64 = 0;
        let mut m_6753: i64 = 0;
        let mut q_6754: Arr<f64> = <Arr<f64>>::u();
        let mut a_6755: f64 = f64::NAN;
        let mut x_6756: i64 = 0;
        let mut y_6757: i64 = 0;
        let mut sc_6758: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6759: f64 = f64::NAN;
        let mut z_6760: f64 = f64::NAN;
        let mut r_6761: f64 = f64::NAN;
        let mut g_6762: f64 = f64::NAN;
        let mut b_6763: f64 = f64::NAN;
        let mut f_6764: f64 = f64::NAN;
        sc_6758 = k_6746.sc_.get();
        cv_6759 = (S_6747.d[5].get() * 1.3);
        y_6757 = y0_6748;;
        'l1: while (y_6757 < y1_6749) {
            x_6756 = 0;; i_6751 = (y_6757 * 128);;
            'l2: while (x_6756 < 128) {
                'c2: {
                    m_6753 = self.g_TM_6485.r().geti(i_6751);;
                    if ((m_6753 == 0) || (hill_6750 != (m_6753 > 55))) {
                        break 'c2;
                    }
                    q_6754 = self.g_LR_6493.get(m_6753);;
                    j_6752 = (i_6751 * 3);;
                    r_6761 = q_6754.get(0);
                    g_6762 = q_6754.get(1);
                    b_6763 = q_6754.get(2);
                    z_6760 = self.g_SM_6486.r().get(i_6751);;
                    if (cv_6759 > z_6760) {
                        a_6755 = ((cv_6759 - z_6760) * 6.0);;
                        if (a_6755 > 1.0) {
                            a_6755 = 1.0;;
                        }
                        if ((m_6753 >= 48) && (m_6753 < 56)) {
                            a_6755 = (a_6755 * 0.55);;
                        }
                        f_6764 = ((1.0 - (((i32i(m_6753) & i32i(7)) as f64) * 0.032)) - (if (m_6753 < 24) { 0.16 } else { 0.0 }));
                        r_6761 = (r_6761 + (((sc_6758.get(0) * f_6764) - r_6761) * a_6755));;
                        g_6762 = (g_6762 + (((sc_6758.get(1) * ((f_6764 * 0.9) + 0.1)) - g_6762) * a_6755));;
                        b_6763 = (b_6763 + (((sc_6758.get(2) * ((f_6764 * 0.5) + 0.5)) - b_6763) * a_6755));;
                    }
                    l_g_fb_5.set(j_6752, r_6761);;
                    l_g_fb_5.set((j_6752 + 1), g_6762);;
                    l_g_fb_5.set((j_6752 + 2), b_6763);;
                }
                x_6756 = x_6756 + 1; i_6751 = i_6751 + 1;
            }
            y_6757 = y_6757 + 1;
        }
    }

    fn f_shadows_963(&self, k_6765: &R<S12>, S_6766: &R<S8>, Q_6767: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6768: i64 = 0;
        let mut v_6769: f64 = f64::NAN;
        let mut x_6770: i64 = 0;
        let mut y_6771: i64 = 0;
        let mut j_6772: i64 = 0;
        let mut a_6773: f64 = f64::NAN;
        let mut d_6774: f64 = f64::NAN;
        let mut q_6775: Arr<f64> = <Arr<f64>>::u();
        let mut g_6776: Arr<f64> = <Arr<f64>>::u();
        let mut u_6777: f64 = f64::NAN;
        let mut a_2_9505: f64 = f64::NAN;
        let mut a_3_9506: f64 = f64::NAN;
        v_6769 = 0.0;
        q_6775 = self.f_mix_615(&Q_6767.get(12), &Q_6767.get(3), 0.4);
        g_6776 = self.f_mix_615(&Q_6767.get(7), &Q_6767.get(10), 0.4);
        i_6768 = 0;;
        'l1: while (i_6768 < 12) {
            v_6769 = (v_6769 + (S_6766.w_.r().get(i_6768) * self.g_SHW_6498.get(i_6768)));;
            i_6768 = i_6768 + 1;
        }
        if (v_6769 < 0.03) {
            return;
        }
        v_6769 = (v_6769 * (1.0 - (0.3 * k_6765.nW_.get())));;
        if (S_6766.d[5].get() > 0.4) {
            q_6775 = self.f_mix_615(&q_6775, &Q_6767.get(12), 0.5);;
            g_6776 = self.f_mix_615(&k_6765.sc_.get(), &Q_6767.get(2), 0.2);;
        }
        y_6771 = 40;;
        'l2: while (y_6771 < 61) {
            d_6774 = (1.0 / (0.5 + (((y_6771 - 38) as f64) * 0.085)));;
            u_6777 = ((y_6771 as f64) * 0.13);;
            x_6770 = 0;;
            'l3: while (x_6770 < 128) {
                'c3: {
                    if ((y_6771 as f64) >= self.g_HX_6487.r().get(x_6770)) {
                        break 'c3;
                    }
                    a_6773 = (((self.f_n2_944((((((x_6770 as f64) * 0.052) * d_6774) + ((S_6766.d[15].get() * d_6774) * 0.6)) + 9.0), (u_6777 + 3.0)) * 1.25) + (0.25 * m::sin((((((x_6770 as f64) * 0.07) * d_6774) + ((S_6766.d[15].get() * d_6774) * 0.8)) + u_6777)))) - 0.56);;
                    j_6772 = (((y_6771 * 128) + x_6770) * 3);;
                    if (a_6773 > 0.0) {
                        a_2_9505 = ((m::min(1.0, (a_6773 * 5.0)) * 0.56) * v_6769);;
                        { let t0 = j_6772; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6775.get(0) - (l_g_fb_5.geti(j_6772) as f64)) * a_2_9505)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6772 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6775.get(1) - (l_g_fb_5.geti((j_6772 + 1)) as f64)) * a_2_9505)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6772 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6775.get(2) - (l_g_fb_5.geti((j_6772 + 2)) as f64)) * a_2_9505)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        if (a_6773 < (-0.16)) {
                            a_3_9506 = ((m::min(1.0, (((-0.16) - a_6773) * 5.0)) * 0.42) * v_6769);;
                            { let t9 = j_6772; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((g_6776.get(0) - (l_g_fb_5.geti(j_6772) as f64)) * a_3_9506)); l_g_fb_5.set(t9, t11);  };
                            { let t12 = (j_6772 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((g_6776.get(1) - (l_g_fb_5.geti((j_6772 + 1)) as f64)) * a_3_9506)); l_g_fb_5.set(t12, t14);  };
                            { let t15 = (j_6772 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((g_6776.get(2) - (l_g_fb_5.geti((j_6772 + 2)) as f64)) * a_3_9506)); l_g_fb_5.set(t15, t17);  };
                        }
                    }
                }
                x_6770 = x_6770 + 1;
            }
            y_6771 = y_6771 + 1;
        }
    }

    fn f_veil_968(&self, k_6829: &R<S12>, q_6830: &Arr<f64>, xc_6831: f64, wd_6832: i64, y0_6833: i64, v_6834: f64, sl_6835: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6836: i64 = 0;
        let mut y_6837: i64 = 0;
        let mut a_6838: f64 = f64::NAN;
        let mut b_6839: f64 = f64::NAN;
        let mut j_6840: i64 = 0;
        let mut a_2_9529: f64 = f64::NAN;
        if (v_6834 < 0.02) {
            return;
        }
        y_6837 = y0_6833;;
        'l1: while (y_6837 < 46) {
            x_6836 = 0.max(i64f(m::floor(((xc_6831 - (wd_6832 as f64)) - 12.0))));;
            'l2: while ((x_6836 as f64) < m::min(128.0, ((xc_6831 + (wd_6832 as f64)) + 12.0))) {
                'c2: {
                    a_6838 = ((((x_6836 as f64) - xc_6831) + (((y_6837 - 40) as f64) * sl_6835)) / (wd_6832 as f64));;
                    a_2_9529 = (1.0 - (a_6838 * a_6838));;
                    if ((a_2_9529 <= 0.0) || ((y_6837 as f64) >= self.g_HX_6487.r().get(x_6836))) {
                        break 'c2;
                    }
                    b_6839 = (0.45 + (0.75 * self.f_n2_944((((((x_6836 as f64) + ((y_6837 as f64) * sl_6835)) * 0.42) + (k_6829.t_.get() * 0.25)) + 60.0), (((y_6837 as f64) * 0.05) + 2.0))));;
                    b_6839 = (b_6839 * (((m::min(1.0, (a_2_9529 * 2.0)) * m::min(1.0, ((((y_6837 - y0_6833) + 1) as f64) / 7.0))) * m::min(1.0, (((46 - y_6837) as f64) / 4.0))) * v_6834));;
                    j_6840 = (((y_6837 * 128) + x_6836) * 3);;
                    { let t0 = j_6840; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6830.get(0) - (l_g_fb_5.geti(j_6840) as f64)) * b_6839)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6840 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6830.get(1) - (l_g_fb_5.geti((j_6840 + 1)) as f64)) * b_6839)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6840 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6830.get(2) - (l_g_fb_5.geti((j_6840 + 2)) as f64)) * b_6839)); l_g_fb_5.set(t6, t8);  };
                }
                x_6836 = x_6836 + 1;
            }
            y_6837 = y_6837 + 1;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7440: f64 = f64::NAN;
        n_2_7440 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7440 - (i64f(m::floor(n_2_7440)) as f64));
    }

    fn f_brook_964(&self, k_6778: &R<S12>, S_6779: &R<S8>, Q_6780: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6781: i64 = 0;
        let mut i_6782: i64 = 0;
        let mut p_6783: f64 = f64::NAN;
        let mut j_6784: f64 = f64::NAN;
        let mut d_6785: f64 = f64::NAN;
        let mut fl_6786: f64 = f64::NAN;
        let mut ice_6787: f64 = f64::NAN;
        let mut t_6788: f64 = f64::NAN;
        let mut q0_6789: Arr<f64> = <Arr<f64>>::u();
        let mut q1_6790: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6791: Arr<f64> = <Arr<f64>>::u();
        let mut bk_6792: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6793: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6794: f64 = f64::NAN;
        let mut sx_6795: i64 = 0;
        let mut q_6796: Arr<f64> = <Arr<f64>>::u();
        let mut a_6797: f64 = f64::NAN;
        let mut x_6798: i64 = 0;
        let mut y_6799: i64 = 0;
        let mut z_6800: f64 = f64::NAN;
        let mut sp_6801: f64 = f64::NAN;
        let mut q0_2_9509: Arr<f64> = <Arr<f64>>::u();
        n_6781 = self.g_BI_6490.r().len();
        fl_6786 = (1.0 + (S_6779.d[6].get() * 1.9));
        ice_6787 = self.f_clamp_2_0(((S_6779.d[5].get() * 1.5) - 0.2), 0, 1);
        t_6788 = k_6778.t_.get();
        q0_6789 = self.f_mix_615(&self.f_mix_615(&Q_6780.get(1), &Q_6780.get(0), 0.55), &Q_6780.get(9), (0.12 + (0.3 * S_6779.d[5].get())));
        q1_6790 = self.f_mix_615(&self.f_mix_615(&Q_6780.get(1), &Q_6780.get(2), (0.12 + (0.3 * (1.0 - k_6778.dw_.get())))), &Arr::of(vec![255.0, 255.0, 255.0]), (0.1 * k_6778.dw_.get()));
        q2_6791 = self.f_mix_615(&Q_6780.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        bk_6792 = self.f_mix_615(&Q_6780.get(12), &Q_6780.get(13), (0.3 * k_6778.dw_.get()));
        gl_6793 = self.f_mix_615(&(if (k_6778.k1_.get() >= k_6778.k2_.get()) { Arr::of(vec![255.0, 240.0, 176.0]) } else { Arr::of(vec![228.0, 238.0, 255.0]) }), &Q_6780.get(2), 0.2);
        lo_6794 = m::max(k_6778.k1_.get(), (k_6778.k2_.get() * 0.85));
        sx_6795 = (if (k_6778.k1_.get() >= k_6778.k2_.get()) { 44 } else { 20 });
        sp_6801 = (1.6 + (S_6779.d[6].get() * 3.0));
        S_6779.d[37].set(({ let t0 = S_6779.d[37].get(); if tr(t0) { t0 } else { 0.0 } } + (k_6778.dt_.get() * sp_6801)));;
        q0_2_9509 = self.f_mix_615(&q0_6789, &q1_6790, (0.55 * (1.0 - k_6778.dw_.get())));;
        if (S_6779.d[5].get() > 0.3) {
            q1_6790 = self.f_mix_615(&q1_6790, &q0_2_9509, (0.75 * S_6779.d[5].get()));;
        }
        if (S_6779.d[6].get() > 0.05) {
            q0_2_9509 = self.f_mix_615(&q0_2_9509, &Q_6780.get(4), (0.4 * S_6779.d[6].get()));;
        }
        i_6782 = 0;;
        'l1: while (i_6782 < n_6781) {
            'c1: {
                p_6783 = self.g_BI_6490.r().get(i_6782);;
                d_6785 = self.g_BD_6488.r().getf(p_6783);;
                if (d_6785 > fl_6786) {
                    break 'c1;
                }
                j_6784 = (p_6783 * 3.0);;
                x_6798 = (i32f(p_6783) & i32i(127));;
                y_6799 = (i32f(p_6783) >> (7 & 31));;
                z_6800 = (m::sin((((self.g_BP_6489.r().getf(p_6783) * 0.34) - (S_6779.d[37].get() * 1.5)) + (d_6785 * 1.2))) + (0.5 * m::sin((((self.g_BP_6489.r().getf(p_6783) * 0.13) - (S_6779.d[37].get() * 0.7)) + (y_6799 as f64)))));;
                q_6796 = (if (z_6800 > 1.12) { q2_6791.clone() } else { (if ((d_6785 > (0.72 * fl_6786)) && (z_6800 < 0.6)) { q0_2_9509.clone() } else { q1_6790.clone() }) });;
                if (lo_6794 > 0.05) {
                    a_6797 = (1.25 - (((x_6798 - sx_6795).abs() as f64) / 34.0));;
                    if (a_6797 > 0.0) {
                        q_6796 = self.f_mix_615(&q_6796, &gl_6793, ((m::min(0.9, (a_6797 * 1.3)) * lo_6794) * (if (z_6800 > (-0.6)) { 1.0 } else { 0.7 })));;
                    }
                }
                if ((ice_6787 > 0.02) && (d_6785 > ((1.1 - (ice_6787 * 0.5)) * (0.85 + (0.3 * self.f_hsh_84_1((((i32i(x_6798) >> (1 & 31)) * 3) + y_6799))))))) {
                    q_6796 = (if (d_6785 > 0.9) { k_6778.sc_.get() } else { self.f_mix_615(&k_6778.sc_.get(), &q1_6790, 0.35) });;
                } else {
                    if (((p_6783 > 127.0) && (self.g_BD_6488.r().getf((p_6783 - 128.0)) > fl_6786)) && (y_6799 > 47)) {
                        q_6796 = bk_6792.clone();;
                    }
                }
                l_g_fb_5.setf(j_6784, q_6796.get(0));;
                l_g_fb_5.setf((j_6784 + 1.0), q_6796.get(1));;
                l_g_fb_5.setf((j_6784 + 2.0), q_6796.get(2));;
            }
            i_6782 = i_6782 + 1;
        }
    }

    fn f_rect_617_1(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8624: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8624 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8624, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_0(&self, x_4156: f64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_1(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_waves_966(&self, k_6805: &R<S12>, S_6806: &R<S8>, Q_6807: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6808: f64 = f64::NAN;
        let mut x_6809: i64 = 0;
        let mut y_6810: i64 = 0;
        let mut z_6811: f64 = f64::NAN;
        let mut q_6812: Arr<f64> = <Arr<f64>>::u();
        let mut j_6813: i64 = 0;
        let mut fx_6814: f64 = f64::NAN;
        let mut fa_6815: f64 = f64::NAN;
        let mut a_6816: f64 = f64::NAN;
        let mut z_3_9521: f64 = f64::NAN;
        v_6808 = self.f_clamp_2_3(((k_6805.gu_.get() - 0.3) * 0.62), 0, 0.55);
        q_6812 = self.f_mix_615(&Q_6807.get(10), &Q_6807.get(17), 0.5);
        fx_6814 = S_6806.d[12].get();
        fa_6815 = (S_6806.d[13].get() * 0.5);
        if ((v_6808 < 0.03) && (fa_6815 < 0.03)) {
            return;
        }
        v_6808 = (v_6808 * (1.0 - S_6806.d[5].get()));;
        fa_6815 = (fa_6815 * (1.0 - (S_6806.d[5].get() * 0.8)));;
        y_6810 = 41;;
        'l1: while (y_6810 < 62) {
            x_6809 = 0;;
            'l2: while (x_6809 < 128) {
                'c2: {
                    if ((y_6810 as f64) >= self.g_HX_6487.r().get(x_6809)) {
                        break 'c2;
                    }
                    a_6816 = 0.0;;
                    if (v_6808 > 0.03) {
                        z_6811 = m::sin((((((x_6809 as f64) * 0.085) + ((y_6810 as f64) * 0.19)) + (S_6806.d[10].get() * 1.5)) + (m::sin((((y_6810 as f64) * 0.4) + ((x_6809 as f64) * 0.03))) * 0.8)));;
                        if (z_6811 > 0.45) {
                            a_6816 = (((z_6811 - 0.45) * 1.8) * v_6808);;
                        }
                    }
                    z_3_9521 = (((x_6809 as f64) - fx_6814) - (((y_6810 - 40) as f64) * 0.8));;
                    if ((z_3_9521 > -4.0) && (z_3_9521 < 16.0)) {
                        a_6816 = (a_6816 + ((fa_6815 * (if (z_3_9521 < 0.0) { (1.0 + (z_3_9521 / 4.0)) } else { (1.0 - (z_3_9521 / 16.0)) })) * (0.75 + (0.25 * m::sin((((y_6810 as f64) * 0.8) + ((x_6809 as f64) * 0.2)))))));;
                    }
                    if ((a_6816 < 0.02) || (self.g_BD_6488.r().get(((y_6810 * 128) + x_6809)) < (1.0 + (S_6806.d[6].get() * 1.9)))) {
                        break 'c2;
                    }
                    if (a_6816 > 0.7) {
                        a_6816 = 0.7;;
                    }
                    j_6813 = (((y_6810 * 128) + x_6809) * 3);;
                    { let t0 = j_6813; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6812.get(0) - (l_g_fb_5.geti(j_6813) as f64)) * a_6816)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6813 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6812.get(1) - (l_g_fb_5.geti((j_6813 + 1)) as f64)) * a_6816)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6813 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6812.get(2) - (l_g_fb_5.geti((j_6813 + 2)) as f64)) * a_6816)); l_g_fb_5.set(t6, t8);  };
                }
                x_6809 = x_6809 + 1;
            }
            y_6810 = y_6810 + 1;
        }
    }

    fn f_smoke_986(&self, k_7043: &R<S12>, S_7044: &R<S8>) {
        let mut i_7045: i64 = 0;
        let mut v_7046: f64 = f64::NAN;
        let mut p_7047: f64 = f64::NAN;
        let mut x_7048: f64 = f64::NAN;
        let mut y_7049: f64 = f64::NAN;
        let mut n_7050: i64 = 0;
        let mut h_7051: i64 = 0;
        let mut q_7052: Arr<f64> = <Arr<f64>>::u();
        v_7046 = S_7044.d[27].get();
        n_7050 = 11;
        if (v_7046 < 0.05) {
            return;
        }
        q_7052 = self.f_mix_615(&k_7043.Qq_.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.25 + (0.4 * k_7043.dw_.get())));
        i_7045 = 0;;
        'l1: while (i_7045 < n_7050) {
            p_7047 = (((k_7043.t_.get() * 0.05) + ((i_7045 as f64) / (n_7050 as f64))) % 1.0);;
            y_7049 = (38.0 - ((p_7047 * 11.0) * (1.0 - (0.75 * m::min(1.0, S_7044.d[8].get())))));;
            x_7048 = ((21.0 - (p_7047 * (6.0 + (18.0 * S_7044.d[8].get())))) + (m::sin(((p_7047 * 6.0) + (k_7043.t_.get() * 0.3))) * 1.2));;
            h_7051 = (1 + i64f(m::round((p_7047 * 1.4))));;
            self.f_rect_617_1(x_7048, (y_7049 - ((i32i(h_7051) >> (1 & 31)) as f64)), 2, h_7051, &q_7052, ((v_7046 * 0.7) * (1.0 - p_7047)));
            self.f_rect_617_1((x_7048 - 1.0), ((y_7049 + 1.0) - ((i32i(h_7051) >> (1 & 31)) as f64)), 2, 1, &q_7052, ((v_7046 * 0.4) * (1.0 - p_7047)));
            i_7045 = i_7045 + 1;
        }
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7292: Arr<f64> = <Arr<f64>>::u();
        c_2_7292 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7292.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7292.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7292.get(2) * k_328))), 0, 255) as f64)]);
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

    fn f_hl_618_1(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_0(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_vl_619_0(&self, x_4161: i64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_0(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_gl9_953_0(&self, k_6688: &R<S12>, x_6689: i64, y_6690: i64, r_6691: i64, q_6692: &Arr<f64>, a_6693: f64) {
        if k_6688.Q_.get().some() {
            let _ = k_6688.Q_.r().push(R::new(S14 { _0_: Cell::new((x_6689 as f64)), _1_: Cell::new((y_6690 as f64)), _2_: Cell::new((r_6691 as f64)), _3_: JC::new(q_6692.clone()), _4_: Cell::new(a_6693) }));
        } else {
            self.f_halo_952((x_6689 as f64), (y_6690 as f64), (r_6691 as f64), &q_6692, a_6693);
        }
    }

    fn f_hut_985(&self, k_7031: &R<S12>, S_7032: &R<S8>) {
        let mut L_7033: f64 = f64::NAN;
        let mut w_7034: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7035: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7036: Arr<f64> = <Arr<f64>>::u();
        let mut rd_7037: Arr<f64> = <Arr<f64>>::u();
        let mut rl_7038: Arr<f64> = <Arr<f64>>::u();
        let mut ir_7039: Arr<f64> = <Arr<f64>>::u();
        let mut cv_7040: f64 = f64::NAN;
        let mut X_7041: i64 = 0;
        let mut Y_7042: i64 = 0;
        L_7033 = S_7032.d[26].get();
        w_7034 = self.f_nq_750(&k_7031, &Arr::of(vec![140.0, 196.0, 196.0]));
        wd_7035 = self.f_nq_750(&k_7031, &Arr::of(vec![92.0, 148.0, 160.0]));
        rf_7036 = self.f_nq_750(&k_7031, &Arr::of(vec![224.0, 120.0, 104.0]));
        rd_7037 = self.f_nq_750(&k_7031, &Arr::of(vec![180.0, 88.0, 108.0]));
        rl_7038 = self.f_nq_750(&k_7031, &Arr::of(vec![255.0, 164.0, 136.0]));
        ir_7039 = self.f_nq_750(&k_7031, &Arr::of(vec![84.0, 80.0, 108.0]));
        cv_7040 = S_7032.d[5].get();
        X_7041 = 13;
        Y_7042 = 50;
        if (k_7031.k1_.get() > 0.05) {
            wd_7035 = self.f_mix_615(&wd_7035, &k_7031.gold_.get(), (0.5 * k_7031.k1_.get()));;
        }
        self.f_rect_617_0((X_7041 + 8), (Y_7042 - 11), 2, 3, &ir_7039, f64::NAN);
        self.f_hl_618_1((X_7041 + 2), (Y_7042 - 9), 8, &(if (cv_7040 > 0.25) { k_7031.sc_.get() } else { rl_7038.clone() }), f64::NAN);
        self.f_hl_618_1((X_7041 + 1), (Y_7042 - 8), 10, &(if (cv_7040 > 0.45) { k_7031.sc_.get() } else { rf_7036.clone() }), f64::NAN);
        self.f_hl_618_1(X_7041, (Y_7042 - 7), 12, &(if (cv_7040 > 0.8) { k_7031.sc_.get() } else { rd_7037.clone() }), f64::NAN);
        if (cv_7040 > 0.7) {
            self.f_hl_618_1((X_7041 + 3), (Y_7042 - 10), 5, &k_7031.sc_.get(), f64::NAN);
        }
        self.f_rect_617_0((X_7041 + 1), (Y_7042 - 6), 10, 6, &w_7034, f64::NAN);
        self.f_vl_619_0((X_7041 + 10), (Y_7042 - 6), 6, &wd_7035, f64::NAN);
        self.f_hl_618_1((X_7041 + 1), (Y_7042 - 6), 10, &wd_7035, f64::NAN);
        self.f_rect_617_0((X_7041 + 7), (Y_7042 - 5), 2, 5, &self.f_nq_750(&k_7031, &Arr::of(vec![232.0, 180.0, 92.0])), f64::NAN);
        self.f_rect_617_0((X_7041 + 2), (Y_7042 - 5), 3, 3, &self.f_mix_615(&self.f_nq_750(&k_7031, &Arr::of(vec![76.0, 108.0, 144.0])), &Arr::of(vec![255.0, 204.0, 88.0]), L_7033), f64::NAN);
        self.f_hl_618_1(X_7041, Y_7042, 12, &self.f_mix_615(&k_7031.Qq_.r().get(12), &k_7031.Qq_.r().get(13), 0.3), (0.8 * (1.0 - cv_7040)));
        if (L_7033 > 0.03) {
            self.f_gl9_953_0(&k_7031, (X_7041 + 4), (Y_7042 - 4), 13, &Arr::of(vec![255.0, 160.0, 64.0]), (L_7033 * ((0.08 + (0.16 * k_7031.uW_.get())) + (0.4 * k_7031.nW_.get()))));
            self.f_gl9_953_0(&k_7031, (X_7041 + 5), (Y_7042 + 3), 9, &Arr::of(vec![255.0, 152.0, 56.0]), (L_7033 * ((0.12 * k_7031.uW_.get()) + (0.3 * k_7031.nW_.get()))));
        }
    }

    fn f_rect_617_2(&self, x_4144: i64, y_4145: f64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8624: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = m::min(128.0, ((x_4144 as f64) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8624 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8624, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_px_616_2(&self, x_4139: i64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_px_616_3(&self, x_4139: f64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_flock_987(&self, k_7053: &R<S12>, S_7054: &R<S8>) {
        let mut i_7055: i64 = 0;
        let mut f_7056: R<S28> = <R<S28>>::u();
        let mut c_7057: R<S20> = <R<S20>>::u();
        let mut to_7058: f64 = f64::NAN;
        let mut bad_7059: bool = false;
        let mut d_7060: f64 = f64::NAN;
        let mut x_7061: i64 = 0;
        let mut y_7062: f64 = f64::NAN;
        let mut dn_7063: i64 = 0;
        bad_7059 = (((S_7054.d[0].get() > 4.0) && (S_7054.d[0].get() != 10.0)) || (S_7054.d[41].get() == 2.0));
        if !S_7054.fl_.get().some() {
            {  let t0 = self.g_FLK_6543.clone().map(|b0_: R<S28>, b1_: i64| -> R<S20> { let mut f_7064: R<S28> = b0_;         return R::new(S20 { x_: Cell::new(((if bad_7059 { f_7064._1_.get() } else { f_7064._0_.get() }) + 1e-9)), l_: Cell::new(-1.0), w_: Cell::new(0.0) });
 }); S_7054.fl_.set(t0); };
        }
        i_7055 = 0;;
        'l1: while (i_7055 < 3) {
            f_7056 = self.g_FLK_6543.get(i_7055);;
            c_7057 = S_7054.fl_.r().get(i_7055);;
            to_7058 = (if bad_7059 { f_7056._1_.get() } else { (f_7056._0_.get() + (i64f(m::round((m::sin((((k_7053.t_.get() * f_7056._6_.get()) * 0.35) + ((i_7055 * 2) as f64))) * 1.6))) as f64)) });;
            d_7060 = (to_7058 - c_7057.x_.get());;
            if (m::abs(d_7060) > 0.6) {
                c_7057.w_.set(1.0);;
            }
            if (m::abs(d_7060) < 0.08) {
                c_7057.w_.set(0.0);;
            }
            if tr(c_7057.w_.get()) {
                c_7057.l_.set(((if (d_7060 > 0.0) { 1 } else { (-1) }) as f64));;
                {  let t1 = c_7057.x_.get(); let t2 = (t1 + self.f_clamp_2_2(d_7060, ((-k_7053.dt_.get()) * 1.1), (k_7053.dt_.get() * 1.1))); c_7057.x_.set(t2);  };
            }
            x_7061 = i64f(m::round(c_7057.x_.get()));;
            y_7062 = f_7056._2_.get();;
            dn_7063 = (if ((!bad_7059 && !tr(c_7057.w_.get())) && (m::sin(((k_7053.t_.get() * f_7056._6_.get()) + (i_7055 as f64))) > (-0.3))) { 1 } else { 0 });;
            self.f_rect_617_2((x_7061 - 1), (y_7062 - 3.0), f_7056._3_.get(), 2, &self.f_nq_750(&k_7053, &f_7056._4_.get()), f64::NAN);
            self.f_px_616_2((x_7061 - 1), (y_7062 - 1.0), &self.f_nq_750(&k_7053, &f_7056._5_.get()), f64::NAN);
            self.f_px_616_3((((x_7061 as f64) + f_7056._3_.get()) - 2.0), (y_7062 - 1.0), &self.f_nq_750(&k_7053, &f_7056._5_.get()), f64::NAN);
            self.f_px_616_3((if (c_7057.l_.get() > 0.0) { (((x_7061 as f64) + f_7056._3_.get()) - 1.0) } else { ((x_7061 - 2) as f64) }), ((y_7062 - 3.0) + (dn_7063 as f64)), &self.f_nq_750(&k_7053, &f_7056._5_.get()), f64::NAN);
            i_7055 = i_7055 + 1;
        }
    }

    fn f_mist_1000(&self, k_7189: &R<S12>, S_7190: &R<S8>, q_7191: &Arr<f64>, v_7192: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7193: i64 = 0;
        let mut y_7194: i64 = 0;
        let mut a_7195: f64 = f64::NAN;
        let mut j_7196: i64 = 0;
        let mut a_3_9738: f64 = f64::NAN;
        if (v_7192 < 0.03) {
            return;
        }
        y_7194 = 42;;
        'l1: while (y_7194 < 56) {
            x_7193 = 0;;
            'l2: while (x_7193 < 128) {
                'c2: {
                    if ((y_7194 as f64) >= self.g_HX_6487.r().get(x_7193)) {
                        break 'c2;
                    }
                    a_7195 = ((self.f_n2_944(((((x_7193 as f64) * 0.05) - (k_7189.t_.get() * 0.05)) + ((y_7194 as f64) * 0.03)), (((y_7194 as f64) * 0.3) + 14.0)) * 1.5) - 0.42);;
                    if (a_7195 <= 0.0) {
                        break 'c2;
                    }
                    a_3_9738 = (((m::min(1.0, a_7195) * v_7192) * m::min(1.0, (((y_7194 - 41) as f64) / 3.0))) * m::min(1.0, (((56 - y_7194) as f64) / 4.0)));;
                    j_7196 = (((y_7194 * 128) + x_7193) * 3);;
                    { let t0 = j_7196; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7191.get(0) - (l_g_fb_5.geti(j_7196) as f64)) * a_3_9738)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7196 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7191.get(1) - (l_g_fb_5.geti((j_7196 + 1)) as f64)) * a_3_9738)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7196 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7191.get(2) - (l_g_fb_5.geti((j_7196 + 2)) as f64)) * a_3_9738)); l_g_fb_5.set(t6, t8);  };
                }
                x_7193 = x_7193 + 1;
            }
            y_7194 = y_7194 + 1;
        }
    }

    fn f_fogs_990(&self, k_7085: &R<S12>, q_7086: &Arr<f64>, wf_7087: f64, m_7088: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7089: i64 = 0;
        let mut y_7090: i64 = 0;
        let mut t_7091: f64 = f64::NAN;
        let mut b_7092: f64 = f64::NAN;
        let mut c_7093: f64 = f64::NAN;
        let mut v_7094: f64 = f64::NAN;
        let mut j_7095: i64 = 0;
        let mut z_7096: f64 = f64::NAN;
        t_7091 = k_7085.t_.get();
        if (wf_7087 < 0.02) {
            return;
        }
        x_7089 = 0;;
        'l1: while (x_7089 < 128) {
            b_7092 = ((self.f_N1_667(((((x_7089 as f64) * 0.02) - (t_7091 * 0.02)) + ((m_7088 * 5) as f64))) - 0.5) * 9.0);;
            c_7093 = ((0.74 + (0.5 * self.f_N1_667(((((x_7089 as f64) * 0.03) + ((m_7088 * 3) as f64)) + (t_7091 * 0.03))))) * wf_7087);;
            y_7090 = (if (m_7088 == 1) { 26 } else { (if (m_7088 == 2) { 20 } else { 44 }) });;
            'l2: while (y_7090 < 64) {
                'c2: {
                    z_7096 = ((y_7090 as f64) + b_7092);;
                    if (m_7088 == 1) {
                        v_7094 = ((self.f_clamp_2_0(((z_7096 - 28.0) / 12.0), 0, 1) * 0.9) * (1.0 - (0.4 * self.f_clamp_2_0((((y_7090 - 45) as f64) / 13.0), 0, 1))));;
                    } else {
                        if (m_7088 == 2) {
                            v_7094 = (0.2 + (((0.34 * self.f_clamp_2_0(((z_7096 - 22.0) / 18.0), 0, 1)) * (if (x_7089 < 40) { 1.4 } else { 1.0 })) * self.f_clamp_2_0(((62.0 - z_7096) / 10.0), 0, 1)));;
                        } else {
                            v_7094 = (self.f_clamp_2_0(((z_7096 - 48.0) / 10.0), 0, 1) * 0.42);;
                        }
                    }
                    v_7094 = (v_7094 * c_7093);;
                    if (v_7094 > 0.95) {
                        v_7094 = 0.95;;
                    }
                    if (v_7094 < 0.02) {
                        break 'c2;
                    }
                    j_7095 = (((y_7090 * 128) + x_7089) * 3);;
                    { let t0 = j_7095; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7086.get(0) - (l_g_fb_5.geti(j_7095) as f64)) * v_7094)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7095 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7086.get(1) - (l_g_fb_5.geti((j_7095 + 1)) as f64)) * v_7094)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7095 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7086.get(2) - (l_g_fb_5.geti((j_7095 + 2)) as f64)) * v_7094)); l_g_fb_5.set(t6, t8);  };
                }
                y_7090 = y_7090 + 1;
            }
            x_7089 = x_7089 + 1;
        }
    }

    fn f_wavesHill_967(&self, k_6817: &R<S12>, S_6818: &R<S8>, Q_6819: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6820: f64 = f64::NAN;
        let mut x_6821: i64 = 0;
        let mut y_6822: i64 = 0;
        let mut z_6823: f64 = f64::NAN;
        let mut q_6824: Arr<f64> = <Arr<f64>>::u();
        let mut j_6825: i64 = 0;
        let mut fx_6826: f64 = f64::NAN;
        let mut fa_6827: f64 = f64::NAN;
        let mut a_6828: f64 = f64::NAN;
        let mut z_3_9526: f64 = f64::NAN;
        v_6820 = self.f_clamp_2_3(((k_6817.gu_.get() - 0.3) * 0.62), 0, 0.55);
        q_6824 = self.f_mix_615(&Q_6819.get(10), &Q_6819.get(17), 0.5);
        fx_6826 = S_6818.d[12].get();
        fa_6827 = (S_6818.d[13].get() * 0.5);
        if ((v_6820 < 0.03) && (fa_6827 < 0.03)) {
            return;
        }
        v_6820 = (v_6820 * (1.0 - S_6818.d[5].get()));;
        fa_6827 = (fa_6827 * (1.0 - (S_6818.d[5].get() * 0.8)));;
        y_6822 = 50;;
        'l1: while (y_6822 < 64) {
            x_6821 = 0;;
            'l2: while (x_6821 < 128) {
                'c2: {
                    if ((y_6822 as f64) < self.g_HX_6487.r().get(x_6821)) {
                        break 'c2;
                    }
                    a_6828 = 0.0;;
                    if (v_6820 > 0.03) {
                        z_6823 = m::sin((((((x_6821 as f64) * 0.085) + ((y_6822 as f64) * 0.19)) + (S_6818.d[10].get() * 1.5)) + (m::sin((((y_6822 as f64) * 0.4) + ((x_6821 as f64) * 0.03))) * 0.8)));;
                        if (z_6823 > 0.45) {
                            a_6828 = (((z_6823 - 0.45) * 1.8) * v_6820);;
                        }
                    }
                    z_3_9526 = (((x_6821 as f64) - fx_6826) - (((y_6822 - 40) as f64) * 0.8));;
                    if ((z_3_9526 > -4.0) && (z_3_9526 < 16.0)) {
                        a_6828 = (a_6828 + ((fa_6827 * (if (z_3_9526 < 0.0) { (1.0 + (z_3_9526 / 4.0)) } else { (1.0 - (z_3_9526 / 16.0)) })) * (0.75 + (0.25 * m::sin((((y_6822 as f64) * 0.8) + ((x_6821 as f64) * 0.2)))))));;
                    }
                    if (a_6828 < 0.02) {
                        break 'c2;
                    }
                    if (a_6828 > 0.7) {
                        a_6828 = 0.7;;
                    }
                    j_6825 = (((y_6822 * 128) + x_6821) * 3);;
                    { let t0 = j_6825; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6824.get(0) - (l_g_fb_5.geti(j_6825) as f64)) * a_6828)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6825 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6824.get(1) - (l_g_fb_5.geti((j_6825 + 1)) as f64)) * a_6828)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6825 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6824.get(2) - (l_g_fb_5.geti((j_6825 + 2)) as f64)) * a_6828)); l_g_fb_5.set(t6, t8);  };
                }
                x_6821 = x_6821 + 1;
            }
            y_6822 = y_6822 + 1;
        }
    }

    fn f_changing_1001(&self, k_7197: &R<S12>, S_7198: &R<S8>, Q_7199: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7200: f64 = f64::NAN;
        let mut q_7201: Arr<f64> = <Arr<f64>>::u();
        let mut x_7202: i64 = 0;
        let mut y_7203: i64 = 0;
        let mut h_7204: f64 = f64::NAN;
        let mut j_7205: i64 = 0;
        let mut h_2_9741: f64 = f64::NAN;
        v_7200 = (S_7198.w_.r().get(1) * (1.0 - (0.45 * k_7197.nW_.get())));
        if (v_7200 < 0.03) {
            return;
        }
        q_7201 = self.f_mix_615(&Q_7199.get(12), &Q_7199.get(3), 0.45);;
        y_7203 = 50;;
        'l1: while (y_7203 < 64) {
            x_7202 = 0;;
            'l2: while (x_7202 < 128) {
                'c2: {
                    if ((y_7203 as f64) < self.g_HX_6487.r().get(x_7202)) {
                        break 'c2;
                    }
                    h_7204 = (((x_7202 as f64) + (((y_7203 - 54) as f64) * 0.7)) - S_7198.d[30].get());;
                    h_7204 = (h_7204 - ((i64f(m::round((h_7204 / 104.0))) * 104) as f64));;
                    h_2_9741 = ((self.f_smooth01_150((m::abs(h_7204) / 26.0), 0.75, 1.15) * 0.52) * v_7200);;
                    j_7205 = (((y_7203 * 128) + x_7202) * 3);;
                    { let t0 = j_7205; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7201.get(0) - (l_g_fb_5.geti(j_7205) as f64)) * h_2_9741)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7205 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7201.get(1) - (l_g_fb_5.geti((j_7205 + 1)) as f64)) * h_2_9741)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7205 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7201.get(2) - (l_g_fb_5.geti((j_7205 + 2)) as f64)) * h_2_9741)); l_g_fb_5.set(t6, t8);  };
                }
                x_7202 = x_7202 + 1;
            }
            y_7203 = y_7203 + 1;
        }
    }

    fn f_shade_982(&self, k_6981: &R<S12>, S_6982: &R<S8>, Q_6983: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6984: Ta<f64> = <Ta<f64>>::u();
        let mut v_6985: f64 = f64::NAN;
        let mut mn_6986: f64 = f64::NAN;
        let mut q_6987: Arr<f64> = <Arr<f64>>::u();
        let mut g_6988: Arr<f64> = <Arr<f64>>::u();
        let mut x_6989: i64 = 0;
        let mut y_6990: i64 = 0;
        let mut a_6991: f64 = f64::NAN;
        let mut b_6992: f64 = f64::NAN;
        let mut j_6993: i64 = 0;
        let mut fl_6994: f64 = f64::NAN;
        let mut sx_6995: f64 = f64::NAN;
        let mut q0_6998: f64 = f64::NAN;
        let mut q1_6999: f64 = f64::NAN;
        let mut q2_7000: f64 = f64::NAN;
        let mut g0_7001: f64 = f64::NAN;
        let mut g1_7002: f64 = f64::NAN;
        let mut g2_7003: f64 = f64::NAN;
        let mut b0_7004: f64 = f64::NAN;
        let mut b1_7005: f64 = f64::NAN;
        let mut b2_7006: f64 = f64::NAN;
        let mut v_2_9635: f64 = f64::NAN;
        let mut q_2_9636: Arr<f64> = <Arr<f64>>::u();
        let mut b0_2_9637: f64 = f64::NAN;
        let mut b1_2_9638: f64 = f64::NAN;
        let mut b2_2_9639: f64 = f64::NAN;
        let mut y_3_9641: i64 = 0;
        let mut y_4_9642: i64 = 0;
        let mut x_3_9644: i64 = 0;
        let mut x_4_9645: i64 = 0;
        let mut a_2_9646: f64 = f64::NAN;
        let mut a_4_9648: f64 = f64::NAN;
        let mut a_5_9649: i64 = 0;
        w_6984 = S_6982.w_.get();
        v_6985 = (((((((((w_6984.get(0) * 0.9) + (w_6984.get(1) * 0.8)) + (w_6984.get(2) * 0.85)) + (w_6984.get(7) * 0.7)) + (w_6984.get(9) * 0.4)) + (w_6984.get(10) * 0.3)) + (((((w_6984.get(3) + w_6984.get(8)) + w_6984.get(5)) + w_6984.get(6)) + w_6984.get(11)) * 0.45)) + (w_6984.get(4) * 0.15)) * k_6981.dw_.get());
        mn_6986 = ((k_6981.k2_.get() * ((((w_6984.get(0) + w_6984.get(1)) + w_6984.get(2)) + w_6984.get(7)) + (w_6984.get(9) * 0.6))) * 0.8);
        q_6987 = self.f_mix_615(&Q_6983.get(12), &Q_6983.get(13), 0.28);
        g_6988 = (if (k_6981.dw_.get() > 0.2) { self.f_mix_615(&Q_6983.get(10), &Arr::of(vec![255.0, 248.0, 192.0]), 0.45) } else { self.f_mix_615(&Q_6983.get(10), &Arr::of(vec![232.0, 244.0, 255.0]), 0.4) });
        sx_6995 = ((m::sin((S_6982.d[10].get() * 1.1)) * (1.0 + S_6982.d[32].get())) + (S_6982.d[10].get() * 0.25));
        if (S_6982.d[5].get() > 0.5) {
            q_6987 = self.f_mix_615(&q_6987, &k_6981.sc_.get(), 0.5);;
        }
        fl_6994 = ((v_6985 * self.f_clamp_2_0(((((w_6984.get(0) + w_6984.get(1)) + w_6984.get(2)) + w_6984.get(7)) * 1.2), 0, 1)) + mn_6986);;
        v_6985 = (v_6985 + mn_6986);;
        q0_6998 = (q_6987.get(0) + 1e-7);
        q1_6999 = (q_6987.get(1) + 1e-7);
        q2_7000 = (q_6987.get(2) + 1e-7);
        g0_7001 = (g_6988.get(0) + 1e-7);
        g1_7002 = (g_6988.get(1) + 1e-7);
        g2_7003 = (g_6988.get(2) + 1e-7);
        b0_7004 = q0_6998;
        b1_7005 = q1_6999;
        b2_7006 = q2_7000;
        if (v_6985 > 0.02) {
            y_6990 = 50;;
            'l1: while (y_6990 < 64) {
                x_6989 = 40;;
                'l2: while (x_6989 < 128) {
                    'c2: {
                        if ((y_6990 as f64) < self.g_HX_6487.r().get(x_6989)) {
                            break 'c2;
                        }
                        a_6991 = ((((x_6989 - 96) as f64) - (((y_6990 - 56) as f64) * 1.4)) / 46.0);;
                        b_6992 = (((y_6990 - 58) as f64) / 6.6);;
                        a_2_9646 = (((1.0 - (a_6991 * a_6991)) - (b_6992 * b_6992)) + ((self.f_N1_667((((x_6989 as f64) * 0.06) + ((y_6990 as f64) * 0.21))) - 0.5) * 0.5));;
                        if (a_2_9646 <= 0.0) {
                            break 'c2;
                        }
                        a_4_9648 = ((m::min(1.0, (a_2_9646 * 5.0)) * 0.64) * m::min(1.0, v_6985));;
                        j_6993 = (((y_6990 * 128) + x_6989) * 3);;
                        b0_2_9637 = q0_6998;;
                        b1_2_9638 = q1_6999;;
                        b2_2_9639 = q2_7000;;
                        if ((fl_6994 > 0.05) && (self.f_n2_944(((((x_6989 as f64) * 0.3) + (sx_6995 * 0.5)) + 3.0), (((y_6990 as f64) * 0.62) + (sx_6995 * 0.14))) > (0.63 - (0.05 * k_6981.gu_.get())))) {
                            b0_2_9637 = g0_7001;;
                            b1_2_9638 = g1_7002;;
                            b2_2_9639 = g2_7003;;
                            a_4_9648 = m::min(0.72, (0.72 * fl_6994));;
                        }
                        { let t0 = j_6993; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((b0_2_9637 - (l_g_fb_5.geti(j_6993) as f64)) * a_4_9648)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6993 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((b1_2_9638 - (l_g_fb_5.geti((j_6993 + 1)) as f64)) * a_4_9648)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6993 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b2_2_9639 - (l_g_fb_5.geti((j_6993 + 2)) as f64)) * a_4_9648)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6989 = x_6989 + 1;
                }
                y_6990 = y_6990 + 1;
            }
        }
        v_2_9635 = ((k_6981.k1_.get() * 0.62) + (k_6981.k2_.get() * 0.4));;
        if (v_2_9635 > 0.02) {
            q_2_9636 = self.f_mix_615(&Q_6983.get(13), &Q_6983.get(12), 0.35);;
            y_3_9641 = 54;;
            'l3: while (y_3_9641 < 64) {
                a_5_9649 = (y_3_9641 - 54);;
                x_3_9644 = i64f(m::round((88.0 + ((a_5_9649 as f64) * 3.2))));;
                'l4: while (x_3_9644 < (99 + (a_5_9649 * 5))) {
                    self.f_px_616_0(x_3_9644, y_3_9641, &q_2_9636, (v_2_9635 * (1.0 - ((a_5_9649 as f64) * 0.03))));
                    x_3_9644 = x_3_9644 + 1;
                }
                y_3_9641 = y_3_9641 + 1;
            }
            y_4_9642 = 52;;
            'l5: while (y_4_9642 < 64) {
                x_4_9645 = 102;;
                'l6: while (x_4_9645 < 128) {
                    if (((y_4_9642 as f64) >= self.g_HX_6487.r().get(x_4_9645)) && (((((x_4_9645 - 102) as f64) * 0.3) + 52.0) > (y_4_9642 as f64))) {
                        self.f_px_616_0(x_4_9645, y_4_9642, &q_2_9636, (v_2_9635 * 0.5));
                    }
                    x_4_9645 = x_4_9645 + 1;
                }
                y_4_9642 = y_4_9642 + 1;
            }
        }
    }

    fn f_HY_955_1(&self, x_6697: f64) -> f64 {
        let mut d_6698: f64 = f64::NAN;
        d_6698 = ((x_6697 - 90.0) / 40.0);
        return (63.0 - (12.0 * m::exp(((-d_6698) * d_6698))));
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

    fn f_water_999(&self, k_7175: &R<S12>, S_7176: &R<S8>, Q_7177: &Arr<Arr<f64>>) {
        let mut v_7178: f64 = f64::NAN;
        let mut q_7179: Arr<f64> = <Arr<f64>>::u();
        let mut ice_7180: f64 = f64::NAN;
        let mut i_7181: i64 = 0;
        let mut h_7182: i64 = 0;
        let mut x_7183: f64 = f64::NAN;
        let mut y_7184: i64 = 0;
        let mut a_7185: Arr<f64> = <Arr<f64>>::u();
        let mut n_7186: i64 = 0;
        let mut p_7187: [f64; 3] = <[f64; 3]>::u();
        let mut d_7188: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9724: f64 = f64::NAN;
        let mut d_2_9725: f64 = f64::NAN;
        let mut n_3_9727: i64 = 0;
        let mut p_3_9729: [f64; 3] = <[f64; 3]>::u();
        let mut h_3_9731: f64 = f64::NAN;
        v_7178 = self.f_clamp_2_0((S_7176.d[6].get() * 1.5), 0, 1);
        q_7179 = self.f_mix_615(&Q_7177.get(2), &Q_7177.get(1), 0.4);
        ice_7180 = S_7176.w_.r().get(8);
        d_7188 = self.f_mix_615(&q_7179, &Q_7177.get(0), 0.4);
        if (v_7178 > 0.04) {
            n_7186 = 0;;
            'l1: while (n_7186 < 4) {
                p_7187 = self.g_PUD_6561.get(n_7186);;
                h_7182 = i64f(m::round((p_7187[2] * self.f_clamp_2_0(((v_7178 * 1.4) - ((n_7186 as f64) * 0.12)), 0, 1))));;
                if (h_7182 > 1) {
                    self.f_hl_618_0((p_7187[0] - (h_7182 as f64)), p_7187[1], (h_7182 * 2), &q_7179, f64::NAN);
                    self.f_hl_618_0(((p_7187[0] - (h_7182 as f64)) + 2.0), (p_7187[1] - 1.0), ((h_7182 * 2) - 5), &q_7179, f64::NAN);
                    self.f_hl_618_0(((p_7187[0] - (h_7182 as f64)) + 3.0), (p_7187[1] + 1.0), ((h_7182 * 2) - 5), &d_7188, f64::NAN);
                    if (ice_7180 > 0.3) {
                        self.f_hl_618_0(((p_7187[0] - (h_7182 as f64)) - 1.0), p_7187[1], 3, &k_7175.sc_.get(), ice_7180);
                        self.f_hl_618_0(((p_7187[0] + (h_7182 as f64)) - 3.0), (p_7187[1] - 1.0), 4, &k_7175.sc_.get(), ice_7180);
                        self.f_hl_618_0(((p_7187[0] - (h_7182 as f64)) + 2.0), (p_7187[1] + 1.0), 4, &k_7175.sc_.get(), ice_7180);
                    }
                }
                n_7186 = n_7186 + 1;
            }
        }
        v_2_9724 = self.f_clamp_2_0(((S_7176.d[6].get() - 0.6) * 2.6), 0, 1);;
        if (v_2_9724 > 0.05) {
            a_7185 = self.f_mix_615(&q_7179, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);;
            n_3_9727 = 0;;
            'l2: while (n_3_9727 < 4) {
                p_3_9729 = self.g_RUN_6562.get(n_3_9727);;
                h_3_9731 = (46.0 * v_2_9724);;
                i_7181 = 0;;
                'l3: while ((i_7181 as f64) < h_3_9731) {
                    x_7183 = (p_3_9729[0] + (p_3_9729[1] * (i_7181 as f64)));;
                    if ((x_7183 < 0.0) || (x_7183 > 127.0)) {
                        break 'l3;
                    }
                    y_7184 = i64f(m::round(((self.f_HY_955_1(x_7183) + (p_3_9729[2] * (0.5 + (0.5 * m::min(1.0, ((i_7181 as f64) / 20.0)))))) + (m::sin((((i_7181 as f64) * 0.22) + (n_3_9727 as f64))) * 0.9))));;
                    d_2_9725 = m::sin(((((i_7181 as f64) * 0.5) - (k_7175.t_.get() * 9.0)) + ((n_3_9727 * 2) as f64)));;
                    self.f_px_616_4(x_7183, y_7184, &(if (d_2_9725 > 0.35) { a_7185.clone() } else { q_7179.clone() }), 0.9);
                    if ((i32i(n_3_9727) & i32i(1)) != 0) {
                        self.f_px_616_4(x_7183, (y_7184 + 1), &q_7179, 0.6);
                    }
                    i_7181 = i_7181 + 1;
                }
                n_3_9727 = n_3_9727 + 1;
            }
        }
    }

    fn f_tufts_984(&self, k_7019: &R<S12>, S_7020: &R<S8>, Q_7021: &Arr<Arr<f64>>) {
        let mut i_7022: i64 = 0;
        let mut q_7023: [f64; 4] = <[f64; 4]>::u();
        let mut l_7024: f64 = f64::NAN;
        let mut x_7025: f64 = f64::NAN;
        let mut y_7026: f64 = f64::NAN;
        let mut n_7027: f64 = f64::NAN;
        let mut a_7028: Arr<f64> = <Arr<f64>>::u();
        let mut b_7029: Arr<f64> = <Arr<f64>>::u();
        let mut j_7030: i64 = 0;
        let mut i_3_9659: i64 = 0;
        a_7028 = self.f_mix_615(&Q_7021.get(10), &Q_7021.get(17), 0.35);
        b_7029 = self.f_mix_615(&Q_7021.get(12), &Q_7021.get(13), 0.2);
        if !self.g_TU_6539.get().some() {
            self.g_TU_6539.set(Arr::<[f64; 4]>::of(vec![]));;
            i_7022 = 0;;
            'l1: while (i_7022 < 44) {
                'c1: {
                    x_7025 = ((2.0 + ((i_7022 as f64) * 2.9)) + (self.f_hsh_84_0(((i_7022 as f64) * 3.3)) * 2.0));;
                    y_7026 = ((self.f_HY_955_1(x_7025) + 1.0) + (self.f_hsh_84_0(((i_7022 as f64) * 5.1)) * (62.0 - self.f_HY_955_1(x_7025))));;
                    if (((((x_7025 > 52.0) && (y_7026 > 53.0)) && (x_7025 < 124.0)) && (m::abs((x_7025 - 88.0)) < 26.0)) && ((i_7022 % 3) != 0)) {
                        break 'c1;
                    }
                    if (x_7025 < 50.0) {
                        break 'c1;
                    }
                    let _ = self.g_TU_6539.get().push([((i32f(x_7025) | i32i(0)) as f64), ((i32f(y_7026) | i32i(0)) as f64), ((2 + (i32f((self.f_hsh_84_0(((i_7022 as f64) * 1.7)) * 2.0)) | i32i(0))) as f64), (self.f_hsh_84_1((i_7022 * 9)) * 6.0)]);
                }
                i_7022 = i_7022 + 1;
            }
        }
        i_3_9659 = 0;;
        'l2: while (i_3_9659 < self.g_TU_6539.r().len()) {
            'c2: {
                q_7023 = self.g_TU_6539.r().get(i_3_9659);;
                n_7027 = (q_7023[2] - (i64f(m::round((S_7020.d[5].get() * 2.4))) as f64));;
                if (n_7027 < 1.0) {
                    break 'c2;
                }
                l_7024 = ((((-(S_7020.d[14].get())) * 2.2) - 0.35) - (0.5 * m::sin((((S_7020.d[10].get() * 2.0) + (q_7023[0] * 0.12)) + (q_7023[3] * 0.1)))));;
                j_7030 = 0;;
                'l3: while ((j_7030 as f64) < n_7027) {
                    self.f_px_616_2(i64f(m::round((q_7023[0] + (((l_7024 * (j_7030 as f64)) * (j_7030 as f64)) * 0.28)))), (q_7023[1] - (j_7030 as f64)), &(if ((j_7030 as f64) == (n_7027 - 1.0)) { a_7028.clone() } else { b_7029.clone() }), f64::NAN);
                    self.f_px_616_2(i64f(m::round(((q_7023[0] + 2.0) + (((l_7024 * (j_7030 as f64)) * (j_7030 as f64)) * 0.24)))), ((q_7023[1] - (j_7030 as f64)) + 1.0), &(if ((j_7030 as f64) == (n_7027 - 1.0)) { a_7028.clone() } else { b_7029.clone() }), f64::NAN);
                    j_7030 = j_7030 + 1;
                }
            }
            i_3_9659 = i_3_9659 + 1;
        }
    }

    fn f_R_996(&self, b_7151: i64, c_7152: i64, w_7153: i64, h_7154: i64, x_7145: i64, y_7146: i64, q_7147: &Arr<f64>, a_7144: f64) {
        self.f_rect_617_0((((x_7145 - b_7151) - w_7153) + 1), (y_7146 + c_7152), w_7153, h_7154, &q_7147, a_7144);
    }

    fn f_stag_995(&self, k_7141: &R<S12>, S_7142: &R<S8>) {
        let mut v_7143: f64 = f64::NAN;
        let mut a_7144: f64 = f64::NAN;
        let mut x_7145: i64 = 0;
        let mut y_7146: i64 = 0;
        let mut q_7147: Arr<f64> = <Arr<f64>>::u();
        let mut hd_7148: f64 = f64::NAN;
        let mut n_7150: i64 = 0;
        v_7143 = self.f_smooth01_150(S_7142.w_.r().get(4), 0.74, 0.96);
        a_7144 = (v_7143 * self.f_clamp_2_0((0.62 + (0.36 * m::sin(((k_7141.t_.get() * 0.3) + 0.6)))), 0, 1));
        x_7145 = 52;
        y_7146 = (i64f(m::round(self.f_HY_955_0(52))) + 1);
        hd_7148 = m::sin((k_7141.t_.get() * 0.21));
        if (a_7144 < 0.03) {
            return;
        }
        q_7147 = self.f_mix_615(&k_7141.Qq_.r().get(13), &k_7141.Qq_.r().get(9), 0.1);;
        self.f_R_996((-4), (-8), 8, 3, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996((-4), (-5), 7, 1, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996((-4), (-5), 1, 5, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996((-2), (-4), 1, 4, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(2, (-4), 1, 4, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(3, (-5), 1, 5, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996((-5), (-8), 1, 2, x_7145, y_7146, &q_7147, a_7144);
        n_7150 = (if (hd_7148 > (-0.3)) { 0 } else { 1 });
        self.f_R_996(3, ((-11) + n_7150), 2, (4 - n_7150), x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(3, ((-13) + n_7150), 3, 2, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(6, ((-12) + n_7150), 1, 1, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(3, ((-15) + n_7150), 1, 2, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(2, ((-17) + n_7150), 1, 2, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(1, ((-16) + n_7150), 1, 1, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(5, ((-15) + n_7150), 1, 2, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(6, ((-17) + n_7150), 1, 2, x_7145, y_7146, &q_7147, a_7144);
        self.f_R_996(7, ((-16) + n_7150), 1, 1, x_7145, y_7146, &q_7147, a_7144);
    }

    fn f_pool_973(&self, S_6895: &R<S8>, x_6896: f64) -> f64 {
        let mut h_6897: f64 = f64::NAN;
        h_6897 = (x_6896 - S_6895.d[30].get());
        h_6897 = (h_6897 - ((i64f(m::round((h_6897 / 104.0))) * 104) as f64));;
        return (1.0 - self.f_smooth01_150((m::abs(h_6897) / 26.0), 0.7, 1.2));
    }

    fn f_trow_978(&self, y_6945: i64, h_6946: f64, l0_6947: f64, a0_6948: f64, B_6949: &Arr<Arr<f64>>, R_6950: &Arr<Arr<f64>>, s1_6951: &Arr<f64>, s2_6952: &Arr<f64>) {
        let l_g_sx2_6532 = self.g_sx2_6532.sl();
        let l_g_snx_6528 = self.g_snx_6528.sl();
        let l_g_sny_6529 = self.g_sny_6529.sl();
        let l_g_SG_6530 = self.g_SG_6530.sl();
        let l_g_CV_6531 = self.g_CV_6531.sl();
        let l_g_CT_6524 = self.g_CT_6524.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6953: i64 = 0;
        let mut s_6954: f64 = f64::NAN;
        let mut m_6955: i64 = 0;
        let mut z_6956: i64 = 0;
        let mut i_6957: i64 = 0;
        let mut a_6958: i64 = 0;
        let mut q_6959: f64 = f64::NAN;
        let mut cv_6960: f64 = f64::NAN;
        let mut j_6961: i64 = 0;
        let mut q_2_9617: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9618: i64 = 0;
        j_6961 = ((((y_6945 * 128) + 24) - 8) * 3);
        x_6953 = (24 - 8);;
        'l1: while (x_6953 < 128) {
            'c1: {
                s_6954 = l_g_sx2_6532.get(x_6953);;
                m_6955 = ((i32f(((((x_6953 as f64) - l0_6947) + ((a0_6948 * (0.7 + (s_6954 * 1.3))) * l_g_snx_6528.get(((x_6953 - y_6945) + 60)))) + 0.5)) | i32i(0)) - 24);;
                z_6956 = ((i32f(((((y_6945 as f64) - ((a0_6948 * s_6954) * l_g_sny_6529.get(x_6953))) - (l_g_SG_6530.get(x_6953) * h_6946)) + 64.5)) | i32i(0)) - 64);;
                if (m_6955 >= 124) {
                    m_6955 = (124 - 1);;
                }
                if (z_6956 < 0) {
                    z_6956 = 0;;
                }
                if ((m_6955 < 0) || (z_6956 >= 64)) {
                    break 'c1;
                }
                i_6957 = ((z_6956 * 124) + m_6955);;
                a_6958 = self.g_BM_6508.r().geti(i_6957);;
                cv_6960 = l_g_CV_6531.get(x_6953);;
                if ((a_6958 >= 0) && (l_g_CT_6524.geti(a_6958) >= 0)) {
                    q_6959 = self.g_BS_6510.r().get(i_6957);;
                    if ((q_6959 > 0.0) && (cv_6960 > q_6959)) {
                        q_2_9617 = (if (cv_6960 > (q_6959 + 0.12)) { s1_6951.clone() } else { s2_6952.clone() });;
                    } else {
                        q_3_9618 = (i32f((((l_g_CT_6524.geti(a_6958) as f64) + ((self.g_BU_6511.r().geti(i_6957) as f64) * self.g_TX9_6525.get())) + 0.5)) | i32i(0));;
                        q_2_9617 = R_6950.get((if (q_3_9618 < 0) { 0 } else { (if (q_3_9618 > 15) { 15 } else { q_3_9618 }) }));;
                    }
                } else {
                    if (self.g_BL_6509.r().geti(i_6957) > 0) {
                        q_2_9617 = (if ((self.g_BZ_6512.r().get(i_6957) > 0.0) && (cv_6960 > self.g_BZ_6512.r().get(i_6957))) { s1_6951.clone() } else { B_6949.get(self.g_BL_6509.r().geti(i_6957)) });;
                    } else {
                        break 'c1;
                    }
                }
                l_g_fb_5.set(j_6961, q_2_9617.get(0));;
                l_g_fb_5.set((j_6961 + 1), q_2_9617.get(1));;
                l_g_fb_5.set((j_6961 + 2), q_2_9617.get(2));;
            }
            x_6953 = x_6953 + 1; j_6961 = (j_6961 + 3);;
        }
    }

    fn f_tdraw_975(&self, k_6922: &R<S12>, S_6923: &R<S8>, Q_6924: &Arr<Arr<f64>>, R_6925: &Arr<Arr<f64>>) {
        let l_g_sny_6529 = self.g_sny_6529.sl();
        let l_g_sx2_6532 = self.g_sx2_6532.sl();
        let l_g_CV_6531 = self.g_CV_6531.sl();
        let l_g_SG_6530 = self.g_SG_6530.sl();
        let l_g_snx_6528 = self.g_snx_6528.sl();
        let mut x_6926: i64 = 0;
        let mut y_6927: i64 = 0;
        let mut sc_6928: Arr<f64> = <Arr<f64>>::u();
        let mut w_6929: Ta<f64> = <Ta<f64>>::u();
        let mut lo_6930: f64 = f64::NAN;
        let mut mo_6931: f64 = f64::NAN;
        let mut we_6932: f64 = f64::NAN;
        let mut T_6933: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut am_6934: f64 = f64::NAN;
        let mut ln_6935: f64 = f64::NAN;
        let mut fk_6936: f64 = f64::NAN;
        let mut B_6937: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wp_6938: f64 = f64::NAN;
        let mut r_6939: R<S24> = <R<S24>>::u();
        let mut d_6940: f64 = f64::NAN;
        let mut s2_6941: Arr<f64> = <Arr<f64>>::u();
        let mut h_6942: f64 = f64::NAN;
        let mut x_3_9604: i64 = 0;
        let mut x_4_9605: i64 = 0;
        let mut x_5_9606: i64 = 0;
        let mut B_2_9607: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut d_2_9608: f64 = f64::NAN;
        sc_6928 = k_6922.sc_.get();
        w_6929 = S_6923.w_.get();
        lo_6930 = k_6922.k1_.get();
        mo_6931 = k_6922.k2_.get();
        we_6932 = self.f_clamp_2_3(((S_6923.d[28].get() * 0.7) * ((((w_6929.get(5) + w_6929.get(6)) + w_6929.get(11)) + (w_6929.get(8) * 0.5)) + 0.25)), 0, 0.6);
        T_6933 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![58.0, 48.0, 84.0]), Arr::of(vec![88.0, 70.0, 104.0]), Arr::of(vec![138.0, 108.0, 130.0]), Arr::of(vec![184.0, 148.0, 154.0]), Arr::of(vec![220.0, 192.0, 176.0])])).map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q_6943: Arr<f64> = b0_;         return self.f_nq_750(&k_6922, &q_6943);
 });
        am_6934 = S_6923.d[32].get();
        ln_6935 = S_6923.d[33].get();
        fk_6936 = S_6923.d[34].get();
        wp_6938 = S_6923.d[10].get();
        r_6939 = S_6923.rel_.get();
        if (lo_6930 > 0.02) {
            {  let t0 = self.f_mix_615(&T_6933.get(4), &k_6922.gold_.get(), (0.85 * lo_6930)); T_6933.set(4, t0); };
            {  let t1 = self.f_mix_615(&T_6933.get(3), &k_6922.gold_.get(), (0.5 * lo_6930)); T_6933.set(3, t1); };
            {  let t2 = self.f_mix_615(&T_6933.get(1), &Q_6924.get(13), (0.3 * lo_6930)); T_6933.set(1, t2); };
        }
        if (mo_6931 > 0.02) {
            {  let t3 = self.f_mix_615(&T_6933.get(4), &Arr::of(vec![200.0, 220.0, 255.0]), (0.75 * mo_6931)); T_6933.set(4, t3); };
            {  let t4 = self.f_mix_615(&T_6933.get(3), &Arr::of(vec![148.0, 172.0, 236.0]), (0.45 * mo_6931)); T_6933.set(3, t4); };
        }
        if (we_6932 > 0.02) {
            x_6926 = 0;;
            'l1: while (x_6926 < 5) {
                { let t5 = x_6926; let t6 = self.f_mix_615(&T_6933.get(x_6926), &Q_6924.get(13), (we_6932 * (if (x_6926 < 4) { 0.42 } else { 0.1 }))); T_6933.set(t5, t6); };
                x_6926 = x_6926 + 1;
            }
        }
        if (w_6929.get(4) > 0.02) {
            x_3_9604 = 0;;
            'l2: while (x_3_9604 < 5) {
                { let t7 = x_3_9604; let t8 = self.f_mix_615(&T_6933.get(x_3_9604), &Q_6924.get(14), (0.4 * w_6929.get(4))); T_6933.set(t7, t8); };
                x_3_9604 = x_3_9604 + 1;
            }
        }
        if (fk_6936 > 0.02) {
            {  let t9 = self.f_mix_615(&T_6933.get(4), &Arr::of(vec![255.0, 240.0, 220.0]), (0.8 * fk_6936)); T_6933.set(4, t9); };
            {  let t10 = self.f_mix_615(&T_6933.get(3), &Arr::of(vec![255.0, 240.0, 220.0]), (0.35 * fk_6936)); T_6933.set(3, t10); };
        }
        B_6937 = self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![T_6933.get(4), T_6933.get(3), T_6933.get(2), T_6933.get(1), T_6933.get(0)]), f64::NAN);;
        B_2_9607 = (Arr::<f64>::of(vec![0.0, 0.0, 2.0, 4.0, 6.0, 8.0, 11.0, 13.0, 15.0])).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut i_6944: f64 = b0_;         return B_6937.getf(i_6944);
 });;
        x_4_9605 = 0;;
        'l3: while (x_4_9605 < 128) {
            l_g_sny_6529.set(x_4_9605, (m::sin(((wp_6938 * 1.5) + ((x_4_9605.max(24) as f64) * 0.07))) * 0.8));;
            l_g_sx2_6532.set(x_4_9605, (((x_4_9605 - 88).abs() as f64) / 48.0));;
            d_6940 = (((x_4_9605 as f64) - r_6939.x_.get()) / 11.0);;
            d_2_9608 = (if (r_6939.a_.get() > 0.0) { (r_6939.a_.get() * m::exp(((-d_6940) * d_6940))) } else { 0.0 });;
            l_g_CV_6531.set(x_4_9605, ((S_6923.d[5].get() * 1.15) * (1.0 - (0.95 * d_2_9608))));;
            l_g_SG_6530.set(x_4_9605, ((((((3.0 * S_6923.d[5].get()) * S_6923.d[5].get()) + (0.9 * S_6923.d[6].get())) * m::min(1.5, ((l_g_sx2_6532.get(x_4_9605) * l_g_sx2_6532.get(x_4_9605)) * 1.6))) * (1.0 - (0.7 * d_2_9608))) + (r_6939.o_.get() * m::exp((-(m::sq((((x_4_9605 as f64) - r_6939.x_.get()) / 14.0))))))));;
            x_4_9605 = x_4_9605 + 1;
        }
        x_5_9606 = 0;;
        'l4: while (x_5_9606 < 200) {
            l_g_snx_6528.set(x_5_9606, (0.55 + (if (am_6934 > 0.05) { m::sin(((wp_6938 * 1.9) + (((x_5_9606 - 60) as f64) * 0.05))) } else { 0.0 })));;
            x_5_9606 = x_5_9606 + 1;
        }
        s2_6941 = self.f_mix_615(&sc_6928, &Q_6924.get(1), 0.22);
        y_6927 = 0;;
        'l5: while (y_6927 < 64) {
            h_6942 = (if (y_6927 > 40) { 0.0 } else { (((40 - y_6927) as f64) / 36.0) });
            self.f_trow_978(y_6927, h_6942, (((-ln_6935) * h_6942) * (0.5 + h_6942)), (am_6934 * h_6942), &B_2_9607, &R_6925, &sc_6928, &s2_6941);
            y_6927 = y_6927 + 1;
        }
    }

    fn f_crown_974(&self, k_6898: &R<S12>, S_6899: &R<S8>, Q_6900: &Arr<Arr<f64>>) {
        let l_g_CT_6524 = self.g_CT_6524.sl();
        let mut i_6901: i64 = 0;
        let mut n_6902: i64 = 0;
        let mut c_6903: R<S19> = <R<S19>>::u();
        let mut t_6904: f64 = f64::NAN;
        let mut w_6905: Ta<f64> = <Ta<f64>>::u();
        let mut lx_6906: f64 = f64::NAN;
        let mut ly_6907: f64 = f64::NAN;
        let mut R_6908: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut den_6909: f64 = f64::NAN;
        let mut up_6910: f64 = f64::NAN;
        let mut mo_6911: f64 = f64::NAN;
        let mut lf_6912: f64 = f64::NAN;
        let mut rp_6913: f64 = f64::NAN;
        let mut amb_6914: f64 = f64::NAN;
        let mut tw_6915: f64 = f64::NAN;
        let mut fx_6916: f64 = f64::NAN;
        let mut fa_6917: f64 = f64::NAN;
        let mut po_6918: f64 = f64::NAN;
        let mut dx_6919: f64 = f64::NAN;
        let mut dy_6920: f64 = f64::NAN;
        let mut g_6921: f64 = f64::NAN;
        let mut dx_3_9600: f64 = f64::NAN;
        n_6902 = self.g_CE_6513.r().len();
        w_6905 = S_6899.w_.get();
        lx_6906 = k_6898.lx_.get();
        ly_6907 = k_6898.ly_.get();
        R_6908 = self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![Q_6900.get(13), Q_6900.get(14), Q_6900.get(15), Q_6900.get(16), Q_6900.get(17)]), f64::NAN);
        den_6909 = S_6899.d[7].get();
        up_6910 = k_6898.k1_.get();
        mo_6911 = k_6898.k2_.get();
        lf_6912 = S_6899.d[34].get();
        rp_6913 = self.f_clamp_2_3(k_6898.gu_.get(), 0, 1.4);
        amb_6914 = (((((w_6905.get(3) + w_6905.get(4)) + w_6905.get(5)) + w_6905.get(6)) + w_6905.get(8)) + (w_6905.get(11) * 0.7));
        tw_6915 = (0.05 + (0.12 * rp_6913));
        fx_6916 = S_6899.d[12].get();
        fa_6917 = S_6899.d[13].get();
        po_6918 = (w_6905.get(1) * (0.7 + (0.3 * k_6898.dw_.get())));
        i_6901 = 0;;
        'l1: while (i_6901 < n_6902) {
            'c1: {
                c_6903 = self.g_CE_6513.r().get(i_6901);;
                if (c_6903.th_.get() > den_6909) {
                    l_g_CT_6524.seti(i_6901, (-1));;
                    break 'c1;
                }
                t_6904 = ((((0.49 + ((0.38 * ((c_6903.nx_.get() * lx_6906) + (c_6903.ny_.get() * ly_6907))) * (1.0 - (0.45 * amb_6914)))) - ((0.16 * amb_6914) * c_6903.ny_.get())) + (0.13 * ((((c_6903.x_.get() - 88.0) / 50.0) * lx_6906) + (((c_6903.y_.get() - 16.0) / 16.0) * ly_6907)))) + ((c_6903.r_.get() * 0.17) * (1.0 - (0.7 * w_6905.get(11)))));;
                if c_6903.bk_.get() {
                    t_6904 = ((t_6904 * 0.4) - 0.02);;
                }
                t_6904 = (t_6904 + ((m::sin(((((c_6903.x_.get() * 0.13) + (c_6903.y_.get() * 0.1)) + (S_6899.d[10].get() * 2.1)) + c_6903.r_.get())) * tw_6915) * (if c_6903.bk_.get() { 0.3 } else { 1.0 })));;
                if (fa_6917 > 0.02) {
                    dx_6919 = ((c_6903.x_.get() - fx_6916) + ((c_6903.y_.get() - 20.0) * 0.5));;
                    if ((dx_6919 > -6.0) && (dx_6919 < 20.0)) {
                        t_6904 = (t_6904 + (((fa_6917 * 0.3) * (if (dx_6919 < 0.0) { (1.0 + (dx_6919 / 6.0)) } else { (1.0 - (dx_6919 / 20.0)) })) * (if c_6903.bk_.get() { 0.3 } else { 1.0 })));;
                    }
                }
                if (po_6918 > 0.02) {
                    t_6904 = (t_6904 + (po_6918 * ((self.f_pool_973(&S_6899, (c_6903.x_.get() + 8.0)) * 0.24) - 0.14)));;
                }
                if (up_6910 > 0.02) {
                    dx_3_9600 = (c_6903.x_.get() - 44.0);;
                    dy_6920 = (c_6903.y_.get() - 38.0);;
                    g_6921 = (1.0 / (1.0 + (((dx_3_9600 * dx_3_9600) + (dy_6920 * dy_6920)) / 420.0)));;
                    t_6904 = (t_6904 + (up_6910 * ((((g_6921 * 0.62) * (if tr(c_6903.e_.get()) { 1.15 } else { 0.55 })) - 0.2) + (if (tr(c_6903.e_.get()) && (c_6903.nx_.get() < 0.0)) { 0.16 } else { 0.0 }))));;
                }
                if (mo_6911 > 0.02) {
                    t_6904 = (t_6904 + (mo_6911 * (if ((tr(c_6903.e_.get()) && (c_6903.nx_.get() < 0.1)) && (c_6903.ny_.get() < 0.5)) { 0.17 } else { (-0.06) })));;
                }
                if (lf_6912 > 0.01) {
                    t_6904 = (t_6904 + (lf_6912 * (if tr(c_6903.e_.get()) { 0.62 } else { (if (c_6903.nx_.get() < 0.0) { 0.24 } else { 0.02 }) })));;
                }
                { let t0 = i_6901; let t1 = (i32f(self.f_clamp_2_0((t_6904 * 16.0), 1, 14)) | i32i(0)); l_g_CT_6524.seti(t0, t1); };
            }
            i_6901 = i_6901 + 1;
        }
        self.g_TX9_6525.set((1.0 - (0.55 * w_6905.get(11))));;
        self.f_tdraw_975(&k_6898, &S_6899, &Q_6900, &R_6908);
    }

    fn f_bend_972(&self, k_6889: &R<S12>, S_6890: &R<S8>, x_6891: f64, y_6892: f64) -> [f64; 2] {
        let l_g_SG_6530 = self.g_SG_6530.sl();
        let mut h_6893: f64 = f64::NAN;
        let mut s_6894: f64 = f64::NAN;
        h_6893 = (if (y_6892 > 40.0) { 0.0 } else { ((40.0 - y_6892) / 36.0) });
        s_6894 = (m::abs((x_6891 - 88.0)) / 48.0);
        return [((((-(S_6890.d[33].get())) * h_6893) * (0.5 + h_6893)) - ((S_6890.d[32].get() * ((h_6893 * 0.7) + ((s_6894 * h_6893) * 1.3))) * (0.55 + m::sin((((S_6890.d[10].get() * 1.9) + (x_6891 * 0.05)) - (y_6892 * 0.05)))))), (((((S_6890.d[32].get() * s_6894) * h_6893) * 0.8) * m::sin(((S_6890.d[10].get() * 1.5) + (x_6891 * 0.07)))) + (l_g_SG_6530.get(self.f_clamp_2_1((i32f(x_6891) | i32i(0)), 0, 127)) * h_6893))];
    }

    fn f_onbark_979(&self, k_6962: &R<S12>, S_6963: &R<S8>, Q_6964: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6965: Ta<f64> = <Ta<f64>>::u();
        let mut v_6966: f64 = f64::NAN;
        let mut x_6967: i64 = 0;
        let mut y_6968: i64 = 0;
        let mut i_6969: i64 = 0;
        let mut a_6970: f64 = f64::NAN;
        let mut j_6971: i64 = 0;
        let mut q_6972: Arr<f64> = <Arr<f64>>::u();
        let mut sx_6973: f64 = f64::NAN;
        let mut q2_6974: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9620: f64 = f64::NAN;
        let mut q_2_9621: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9622: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9624: f64 = f64::NAN;
        let mut y_4_9625: i64 = 0;
        let mut x_3_9627: i64 = 0;
        let mut x_4_9628: i64 = 0;
        let mut a_3_9631: f64 = f64::NAN;
        let mut a_4_9632: f64 = f64::NAN;
        w_6965 = S_6963.w_.get();
        v_6966 = (((((w_6965.get(0) + (w_6965.get(1) * 0.8)) + w_6965.get(2)) + (w_6965.get(7) * 0.8)) + (w_6965.get(9) * 0.35)) * (k_6962.dw_.get() + (0.45 * k_6962.k2_.get())));
        q_6972 = (if (k_6962.dw_.get() > 0.3) { self.f_C_1(&Arr::of(vec![255.0, 220.0, 152.0])) } else { self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])) });
        sx_6973 = (S_6963.d[10].get() * 0.55);
        if (v_6966 > 0.03) {
            y_6968 = 29;;
            'l1: while (y_6968 < 64) {
                x_6967 = 56;;
                'l2: while (x_6967 < 122) {
                    'c2: {
                        i_6969 = (((y_6968 * 124) + x_6967) - 24);;
                        if (!(self.g_BL_6509.r().geti(i_6969) != 0) || (self.g_BM_6508.r().geti(i_6969) >= 0)) {
                            break 'c2;
                        }
                        a_6970 = self.f_n2_944((((((x_6967 as f64) * 0.3) + (sx_6973 * 0.5)) + 11.0) + ((y_6968 as f64) * 0.12)), ((((y_6968 as f64) * 0.21) - (sx_6973 * 0.22)) + 4.0));;
                        if (a_6970 < 0.6) {
                            break 'c2;
                        }
                        a_3_9631 = (((m::min(1.0, ((a_6970 - 0.6) * 9.0)) * 0.58) * v_6966) * (1.0 - ((self.g_BL_6509.r().geti(i_6969) as f64) * 0.05)));;
                        j_6971 = (((y_6968 * 128) + x_6967) * 3);;
                        { let t0 = j_6971; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6972.get(0) - (l_g_fb_5.geti(j_6971) as f64)) * a_3_9631)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6971 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6972.get(1) - (l_g_fb_5.geti((j_6971 + 1)) as f64)) * a_3_9631)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6971 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6972.get(2) - (l_g_fb_5.geti((j_6971 + 2)) as f64)) * a_3_9631)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6967 = x_6967 + 1;
                }
                y_6968 = y_6968 + 1;
            }
        }
        v_2_9620 = (S_6963.d[28].get() * self.f_clamp_2_0((S_6963.d[6].get() * 1.6), 0, 1));;
        if (v_2_9620 > 0.1) {
            q_2_9621 = self.f_mix_615(&Q_6964.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
            (Arr::<[f64; 3]>::of(vec![[83.0, 38.0, 0.0], [86.0, 34.0, 1.3], [90.0, 40.0, 2.1], [93.0, 36.0, 4.0], [79.0, 35.0, 3.1]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut p_6975: [f64; 3] = b0_; let mut n_6976: i64 = b1_;         if ((n_6976 as f64) > (v_2_9620 * 6.0)) {
            return;
        }
        y_3_9624 = p_6975[1];;
        'l3: while (y_3_9624 < 60.0) {
            'c3: {
                a_4_9632 = m::sin((((y_3_9624 * 0.55) - (k_6962.t_.get() * 8.0)) + (p_6975[2] * 2.0)));;
                if (a_4_9632 < 0.1) {
                    break 'c3;
                }
                x_3_9627 = i64f(m::round(((p_6975[0] + (m::sin(((y_3_9624 * 0.2) + p_6975[2])) * 1.2)) + (if (y_3_9624 > 50.0) { (((p_6975[0] - 88.0) * (y_3_9624 - 50.0)) * 0.09) } else { 0.0 }))));;
                if (self.g_BL_6509.r().getif((((y_3_9624 * 124.0) + (x_3_9627 as f64)) - 24.0)) != 0) {
                    self.f_px_616_2(x_3_9627, y_3_9624, &q_2_9621, ((0.35 + (0.45 * a_4_9632)) * v_2_9620));
                }
            }
            y_3_9624 = y_3_9624 + 1.0;
        }
 });
        }
        if (S_6963.d[31].get() > 0.03) {
            q_3_9622 = self.f_mix_615(&k_6962.wt_.get(), &Q_6964.get(1), 0.12);;
            q2_6974 = self.f_mix_615(&k_6962.wt_.get(), &Q_6964.get(0), 0.4);
            self.g_IC_6516.get().for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6977: [f64; 2] = b0_; let mut n_6978: i64 = b1_;         let mut b_6979: [f64; 2] = <[f64; 2]>::u();
        let mut l_6980: i64 = 0;
        b_6979 = self.f_bend_972(&k_6962, &S_6963, p_6977[0], self.g_BOT_6515.r().getf(p_6977[0]));
        l_6980 = i64f(m::round((p_6977[1] * S_6963.d[31].get())));
        x_4_9628 = i64f(m::round((p_6977[0] + b_6979[0])));;
        y_4_9625 = (i64f(m::round((self.g_BOT_6515.r().getf(p_6977[0]) + b_6979[1]))) + 1);;
        if (l_6980 > 0) {
            self.f_vl_619_0(x_4_9628, (y_4_9625 - 1), (l_6980 + 1), &q2_6974, f64::NAN);
            self.f_px_616_0(x_4_9628, (y_4_9625 - 1), &q_3_9622, f64::NAN);
        }
        if (m::sin(((k_6962.t_.get() * 0.9) + (p_6977[0] * 0.4))) > 0.9) {
            self.f_px_616_0(x_4_9628, (y_4_9625 - 1), &k_6962.wt_.get(), f64::NAN);
        }
 });
        }
    }

    fn f_shafts_983(&self, k_7007: &R<S12>, S_7008: &R<S8>) {
        let mut w_7009: Ta<f64> = <Ta<f64>>::u();
        let mut v_7010: f64 = f64::NAN;
        let mut q_7011: Arr<f64> = <Arr<f64>>::u();
        let mut n_7012: i64 = 0;
        let mut p_7013: [f64; 4] = <[f64; 4]>::u();
        let mut al_7014: f64 = f64::NAN;
        let mut y_7015: f64 = f64::NAN;
        let mut a_7016: f64 = f64::NAN;
        let mut h_7017: f64 = f64::NAN;
        let mut x_7018: i64 = 0;
        w_7009 = S_7008.w_.get();
        v_7010 = (((w_7009.get(0) + (w_7009.get(1) * 0.9)) + (w_7009.get(2) * 0.7)) * (k_7007.dw_.get() + (0.62 * k_7007.k2_.get())));
        q_7011 = self.f_C_1(&(if (k_7007.dw_.get() > 0.2) { Arr::of(vec![255.0, 251.0, 208.0]) } else { Arr::of(vec![196.0, 216.0, 255.0]) }));
        if (v_7010 < 0.03) {
            return;
        }
        n_7012 = 0;;
        'l1: while (n_7012 < 4) {
            'c1: {
                p_7013 = self.g_SHF_6537.get(n_7012);;
                al_7014 = ((v_7010 * (0.17 + (0.1 * m::sin(((S_7008.d[10].get() * 0.8) + p_7013[3]))))) * ((1.0 - w_7009.get(1)) + ((w_7009.get(1) * self.f_pool_973(&S_7008, (p_7013[0] + 8.0))) * 1.4)));;
                if (al_7014 < 0.02) {
                    break 'c1;
                }
                y_7015 = p_7013[1];;
                'l2: while (y_7015 < 60.0) {
                    a_7016 = (p_7013[0] + ((y_7015 - p_7013[1]) * 0.5));;
                    h_7017 = (p_7013[2] * (0.6 + ((y_7015 - p_7013[1]) * 0.024)));;
                    x_7018 = i64f(m::round(a_7016));;
                    'l3: while ((x_7018 as f64) < (a_7016 + h_7017)) {
                        self.f_px_616_2(x_7018, y_7015, &q_7011, ((al_7014 * m::min(1.0, ((y_7015 - p_7013[1]) / 5.0))) * m::min(1.0, ((60.0 - y_7015) / 6.0))));
                        x_7018 = x_7018 + 1;
                    }
                    y_7015 = y_7015 + 1.0;
                }
            }
            n_7012 = n_7012 + 1;
        }
    }

    fn f_owl_989(&self, k_7065: &R<S12>, S_7066: &R<S8>) {
        let mut on_7067: f64 = f64::NAN;
        let mut T_7068: R<S23> = <R<S23>>::u();
        let mut b_7069: [f64; 2] = <[f64; 2]>::u();
        let mut x0_7070: f64 = f64::NAN;
        let mut y0_7071: f64 = f64::NAN;
        let mut a_7072: Arr<f64> = <Arr<f64>>::u();
        let mut d_7073: Arr<f64> = <Arr<f64>>::u();
        let mut w_7074: Arr<f64> = <Arr<f64>>::u();
        let mut e_7075: [f64; 3] = <[f64; 3]>::u();
        let mut x_7076: i64 = 0;
        let mut y_7077: i64 = 0;
        let mut u_7078: f64 = f64::NAN;
        let mut f_7079: bool = false;
        let mut dr_7080: i64 = 0;
        let mut tn_7081: f64 = f64::NAN;
        let mut hx_7082: i64 = 0;
        let mut bl_7083: bool = false;
        let mut pu_7084: i64 = 0;
        let mut a_2_9677: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9678: i64 = 0;
        let mut y_2_9679: i64 = 0;
        on_7067 = { let t0 = { let t1 = ((S_7066.d[41].get() == 2.0) as i64 as f64); if tr(t1) { self.g_OWN_6545.getf(S_7066.d[0].get()) } else { t1 } }; if tr(t0) { ({ let t2 = (S_7066.d[41].get() != 2.0); if t2 { t2 } else { ((k_7065.t_.get() % 52.0) < 44.0) } } as i64 as f64) } else { t0 } };
        T_7068 = S_7066.owl_.get();
        b_7069 = self.f_bend_972(&k_7065, &S_7066, 66.0, 29.0);
        x0_7070 = (66.0 + b_7069[0]);
        y0_7071 = (27.0 + b_7069[1]);
        if ((S_7066.d[2].get() > (if tr(on_7067) { 4.0 } else { 0.6 })) || ((T_7068.p_.get() > 0.0) && (T_7068.p_.get() < 1.0))) {
            {  let t3 = self.f_clamp_2_0((T_7068.p_.get() + (k_7065.dt_.get() * (if tr(on_7067) { 0.4 } else { (-0.45) }))), 0, 1); T_7068.p_.set(t3); };
        }
        if (T_7068.p_.get() <= 0.0) {
            return;
        }
        {  let t4 = T_7068.t_.get(); let t5 = (t4 + k_7065.dt_.get()); T_7068.t_.set(t5);  };
        a_7072 = self.f_nq_750(&k_7065, &Arr::of(vec![208.0, 140.0, 88.0]));;
        d_7073 = self.f_nq_750(&k_7065, &Arr::of(vec![116.0, 70.0, 92.0]));;
        w_7074 = self.f_nq_750(&k_7065, &Arr::of(vec![255.0, 240.0, 212.0]));;
        e_7075 = [48.0, 36.0, 60.0];;
        a_2_9677 = self.f_mix_615(&a_7072, &Arr::of(vec![184.0, 196.0, 240.0]), (0.14 * k_7065.nW_.get()));;
        if (T_7068.p_.get() < 1.0) {
            u_7078 = (1.0 - self.f_smooth01_150(T_7068.p_.get(), 0.0, 1.0));;
            x_7076 = i64f(m::round((x0_7070 - (u_7078 * 90.0))));;
            y_7077 = i64f(m::round((((y0_7071 - 4.0) - (m::sin((u_7078 * 3.141592653589793)) * 5.0)) + (u_7078 * 6.0))));;
            f_7079 = (m::sin((T_7068.t_.get() * 11.0)) > 0.0);
            dr_7080 = (if tr(on_7067) { 1 } else { (-1) });
            self.f_rect_617_0((x_7076 - 2), y_7077, 5, 3, &a_2_9677, f64::NAN);
            self.f_rect_617_0((if (dr_7080 > 0) { (x_7076 + 2) } else { (x_7076 - 3) }), (y_7077 - 1), 2, 3, &w_7074, f64::NAN);
            self.f_px_616_1((if (dr_7080 > 0) { (x_7076 + 3) } else { (x_7076 - 3) }), y_7077, e_7075, f64::NAN);
            if f_7079 {
                self.f_rect_617_0((x_7076 - 2), (y_7077 - 4), 2, 4, &d_7073, f64::NAN);
                self.f_rect_617_0((x_7076 + 1), (y_7077 - 3), 2, 3, &a_2_9677, f64::NAN);
                self.f_hl_618_1((x_7076 - 3), (y_7077 - 4), 3, &w_7074, f64::NAN);
            } else {
                self.f_rect_617_0((x_7076 - 2), (y_7077 + 3), 2, 3, &d_7073, f64::NAN);
                self.f_rect_617_0((x_7076 + 1), (y_7077 + 3), 2, 2, &a_2_9677, f64::NAN);
            }
            self.f_rect_617_0((if (dr_7080 > 0) { (x_7076 - 4) } else { (x_7076 + 3) }), (y_7077 + 1), 2, 2, &d_7073, f64::NAN);
            return;
        }
        x_2_9678 = i64f(m::round(x0_7070));;
        y_2_9679 = i64f(m::round(y0_7071));;
        tn_7081 = m::sin((k_7065.t_.get() * 0.5));
        hx_7082 = (if (tn_7081 > 0.5) { 1 } else { (if (tn_7081 < (-0.5)) { (-1) } else { 0 }) });
        bl_7083 = (((k_7065.t_.get() * 0.23) % 1.0) > 0.95);
        pu_7084 = (if (((S_7066.d[0].get() == 5.0) || (S_7066.d[0].get() == 7.0)) || (S_7066.d[0].get() == 8.0)) { 1 } else { 0 });
        self.f_rect_617_0((x_2_9678 - 2), (y_2_9679 - 4), 5, 3, &a_2_9677, f64::NAN);
        self.f_rect_617_0((x_2_9678 - 1), (y_2_9679 - 1), 3, 1, &a_2_9677, f64::NAN);
        self.f_vl_619_0((x_2_9678 - 2), (y_2_9679 - 4), 3, &d_7073, f64::NAN);
        self.f_vl_619_0((x_2_9678 + 2), (y_2_9679 - 4), 3, &d_7073, f64::NAN);
        self.f_rect_617_0((x_2_9678 - 1), (y_2_9679 - 4), 3, 3, &w_7074, f64::NAN);
        self.f_px_616_0(x_2_9678, (y_2_9679 - 3), &a_2_9677, f64::NAN);
        self.f_px_616_0((x_2_9678 - 1), (y_2_9679 - 2), &a_2_9677, f64::NAN);
        self.f_px_616_0((x_2_9678 + 1), (y_2_9679 - 2), &a_2_9677, f64::NAN);
        self.f_px_616_1((x_2_9678 - 1), y_2_9679, [240.0, 184.0, 80.0], f64::NAN);
        self.f_px_616_1((x_2_9678 + 1), y_2_9679, [240.0, 184.0, 80.0], f64::NAN);
        y_2_9679 = (y_2_9679 + pu_7084);;
        self.f_rect_617_0((x_2_9678 - 2), (y_2_9679 - 7), 5, 3, &a_2_9677, f64::NAN);
        self.f_px_616_0((x_2_9678 - 2), (y_2_9679 - 8), &d_7073, f64::NAN);
        self.f_px_616_0((x_2_9678 + 2), (y_2_9679 - 8), &d_7073, f64::NAN);
        self.f_rect_617_0(((x_2_9678 - 1) + (if (hx_7082 > 0) { 1 } else { (if (hx_7082 < 0) { (-1) } else { 0 }) })), (y_2_9679 - 6), 3, 2, &w_7074, f64::NAN);
        if !bl_7083 {
            self.f_px_616_1(((x_2_9678 - 1) + hx_7082), (y_2_9679 - 6), [255.0, 200.0, 40.0], f64::NAN);
            self.f_px_616_1(((x_2_9678 + 1) + hx_7082), (y_2_9679 - 6), [255.0, 200.0, 40.0], f64::NAN);
        } else {
            self.f_px_616_0(((x_2_9678 - 1) + hx_7082), (y_2_9679 - 6), &d_7073, f64::NAN);
            self.f_px_616_0(((x_2_9678 + 1) + hx_7082), (y_2_9679 - 6), &d_7073, f64::NAN);
        }
        self.f_px_616_1((x_2_9678 + hx_7082), (y_2_9679 - 5), [232.0, 128.0, 48.0], f64::NAN);
    }

    fn f_shed_998(&self, k_7162: &R<S12>, S_7163: &R<S8>) {
        let mut L_7164: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7165: i64 = 0;
        let mut q_7166: Arr<f64> = <Arr<f64>>::u();
        let mut w_7167: Ta<f64> = <Ta<f64>>::u();
        let mut r_7168: f64 = f64::NAN;
        let mut x_7169: f64 = f64::NAN;
        let mut wn_7170: f64 = f64::NAN;
        let mut LC_7171: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut v_7172: f64 = f64::NAN;
        let mut a_7173: Arr<f64> = <Arr<f64>>::u();
        let mut b_7174: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9718: f64 = f64::NAN;
        let mut x_4_9719: f64 = f64::NAN;
        let mut x_5_9720: i64 = 0;
        let mut i_2_9721: i64 = 0;
        L_7164 = S_7163.lv_.get();
        w_7167 = S_7163.w_.get();
        wn_7170 = S_7163.d[8].get();
        LC_7171 = Arr::<Arr<f64>>::of(vec![k_7162.Qq_.r().get(16), k_7162.Qq_.r().get(17), self.f_nq_750(&k_7162, &Arr::of(vec![255.0, 188.0, 80.0])), k_7162.Qq_.r().get(15)]);
        r_7168 = (((((((((0.5 * (1.0 - S_7163.d[5].get())) + (0.9 * w_7167.get(0))) + (0.8 * w_7167.get(1))) + (8.0 * w_7167.get(2))) + (16.0 * w_7167.get(11))) + (2.0 * w_7167.get(3))) + (2.4 * w_7167.get(7))) + ((if (S_7163.d[7].get() > (S_7163.d[35].get() + 0.01)) { 7 } else { 0 }) as f64)) + (((3.4 * (1.0 - S_7163.d[5].get())) * S_7163.d[13].get()) * ((if ((S_7163.d[12].get() > 20.0) && (S_7163.d[12].get() < 130.0)) { 1 } else { 0 }) as f64)));;
        if ((self.rng.next() < (r_7168 * k_7162.dt_.get())) && (L_7164.len() < 60)) {
            x_7169 = (32.0 + (self.rng.next() * 92.0));;
            let _ = L_7164.push(Arr::<f64>::of(vec![x_7169, (m::min(32.0, self.g_BOT_6515.r().get((i32f(x_7169) | i32i(0)))) * (0.4 + (self.rng.next() * 0.6))), 0.0, (self.rng.next() * 6.0), ((i32f((self.rng.next() * 4.0)) | i32i(0)) as f64), 0.0]));
        }
        i_7165 = 0;;
        'l1: while (i_7165 < 2) {
            if ((self.rng.next() < ((((((w_7167.get(5) * 5.0) + (w_7167.get(6) * 14.0)) + (w_7167.get(8) * 3.0)) + (w_7167.get(11) * 3.0)) + (S_7163.d[28].get() * 1.5)) * k_7162.dt_.get())) && (L_7164.len() < 80)) {
                x_3_9718 = (if (i_7165 != 0) { self.g_IC_6516.r().at((i32f((self.rng.next() * (self.g_IC_6516.r().len() as f64))) | i32i(0)))[0] } else { (30.0 + (self.rng.next() * 96.0)) });;
                let _ = L_7164.push(Arr::<f64>::of(vec![x_3_9718, self.g_BOT_6515.r().get((i32f(x_3_9718) | i32i(0))), 1.0, 0.0, 0.0, 0.0]));
            }
            i_7165 = i_7165 + 1;
        }
        if ((self.rng.next() < ((((w_7167.get(8) * 0.9) + (if ((S_7163.d[5].get() > 0.15) && (S_7163.d[0].get() < 7.0)) { 3.4 } else { 0.0 })) + (w_7167.get(9) * 0.2)) * k_7162.dt_.get())) && (L_7164.len() < 80)) {
            x_4_9719 = (32.0 + (self.rng.next() * 92.0));;
            let _ = L_7164.push(Arr::<f64>::of(vec![x_4_9719, (self.g_BOT_6515.r().get((i32f(x_4_9719) | i32i(0))) - 2.0), ((if (S_7163.d[0].get() == 9.0) { 3 } else { 2 }) as f64), 0.0, 0.0, 0.0]));
        }
        a_7173 = k_7162.wt_.get();;
        b_7174 = self.f_mix_615(&k_7162.wt_.get(), &k_7162.Qq_.r().get(1), 0.2);;
        i_2_9721 = (L_7164.len() - 1);;
        'l2: while (i_2_9721 >= 0) {
            'c2: {
                q_7166 = L_7164.get(i_2_9721);;
                x_5_9720 = self.f_clamp_2_1((i32f(q_7166.get(0)) | i32i(0)), 0, 127);;
                if (q_7166.get(2) == 0.0) {
                    if (q_7166.get(1) >= ((self.g_HX_6487.r().get(x_5_9720) + 2.0) + (q_7166.get(3) * 0.9))) {
                        if (wn_7170 > 0.3) {
                            {  let t0 = q_7166.get(0); let t1 = (t0 - ((k_7162.dt_.get() * 26.0) * wn_7170)); q_7166.set(0, t1);  };
                        }
                        {  let t2 = q_7166.get(5); let t3 = (t2 + k_7162.dt_.get()); q_7166.set(5, t3);  };
                        if (q_7166.get(5) > 3.4) {
                            let _ = L_7164.splice((i_2_9721 as f64), 1.0, vec![]);
                            break 'c2;
                        }
                    } else {
                        {  let t4 = q_7166.get(0); let t5 = (t4 - ((k_7162.dt_.get() * (3.0 + (wn_7170 * 40.0))) * (0.7 + (q_7166.get(4) * 0.14)))); q_7166.set(0, t5);  };
                        {  let t6 = q_7166.get(1); let t7 = (t6 + (k_7162.dt_.get() * ((4.6 + (m::sin(((k_7162.t_.get() * 2.0) + q_7166.get(3))) * 3.0)) - (wn_7170 * 2.0)))); q_7166.set(1, t7);  };
                    }
                    if (q_7166.get(0) < -2.0) {
                        let _ = L_7164.splice((i_2_9721 as f64), 1.0, vec![]);
                        break 'c2;
                    }
                    self.f_rect_617_1((q_7166.get(0) + (m::sin(((k_7162.t_.get() * 1.7) + q_7166.get(3))) * 1.4)), q_7166.get(1), 2, (if (tr(q_7166.get(5)) || (m::sin(((k_7162.t_.get() * 5.0) + q_7166.get(3))) > 0.0)) { 1 } else { 2 }), &LC_7171.getf(q_7166.get(4)), f64::NAN);
                    break 'c2;
                }
                {  let t8 = q_7166.get(3); let t9 = (t8 + (k_7162.dt_.get() * ((if (q_7166.get(2) == 3.0) { 30 } else { 80 }) as f64))); q_7166.set(3, t9);  };
                {  let t10 = q_7166.get(1); let t11 = (t10 + (q_7166.get(3) * k_7162.dt_.get())); q_7166.set(1, t11);  };
                v_7172 = m::min(62.0, ((self.g_HX_6487.r().get(x_5_9720) + 1.0) + (((x_5_9720 * 7) % 6) as f64)));;
                if (q_7166.get(1) > v_7172) {
                    if (q_7166.get(4) > 0.5) {
                        let _ = L_7164.splice((i_2_9721 as f64), 1.0, vec![]);
                        break 'c2;
                    }
                    {  let t12 = q_7166.get(4); let t13 = (t12 + (k_7162.dt_.get() * 2.0)); q_7166.set(4, t13);  };
                    q_7166.set(1, v_7172);;
                    q_7166.set(3, 0.0);;
                    if (q_7166.get(2) == 1.0) {
                        self.f_px_616_3((q_7166.get(0) - 1.0), (v_7172 - 1.0), &a_7173, 0.7);
                        self.f_px_616_3((q_7166.get(0) + 1.0), (v_7172 - 1.0), &a_7173, 0.7);
                    } else {
                        self.f_hl_618_0((q_7166.get(0) - 1.0), v_7172, 4, &k_7162.sc_.get(), f64::NAN);
                    }
                    break 'c2;
                }
                if (q_7166.get(2) == 1.0) {
                    self.f_rect_617_1(q_7166.get(0), q_7166.get(1), 1, 2, &b_7174, f64::NAN);
                } else {
                    if (q_7166.get(2) == 2.0) {
                        self.f_rect_617_1(q_7166.get(0), q_7166.get(1), 2, 2, &k_7162.sc_.get(), f64::NAN);
                        self.f_px_616_3((q_7166.get(0) + 1.0), (q_7166.get(1) - 1.0), &k_7162.sc_.get(), f64::NAN);
                    } else {
                        self.f_rect_617_1(q_7166.get(0), q_7166.get(1), 2, 2, &k_7162.sc_.get(), f64::NAN);
                        self.f_px_616_3((q_7166.get(0) - 1.0), (q_7166.get(1) - 2.0), &k_7162.sc_.get(), 0.7);
                        self.f_px_616_3((q_7166.get(0) + 2.0), (q_7166.get(1) - 3.0), &k_7162.sc_.get(), 0.6);
                    }
                }
            }
            i_2_9721 = i_2_9721 - 1;
        }
    }

    fn f_land_991(&self, x_7097: f64) -> f64 {
        let mut r_7098: f64 = f64::NAN;
        let mut x_2_9686: i64 = 0;
        r_7098 = self.rng.next();
        if ((((x_7097 > ((24 + 6) as f64)) && (x_7097 < 128.0)) && (self.g_TOP_6514.r().get((i32f(x_7097) | i32i(0))) < 40.0)) && (r_7098 < 0.66)) {
            return ((self.g_TOP_6514.r().get((i32f(x_7097) | i32i(0))) + 1.0) + (self.rng.next() * 12.0));
        }
        x_2_9686 = self.f_clamp_2_1((i32f(x_7097) | i32i(0)), 0, (128 - 1));;
        if (r_7098 > 0.86) {
            return (42.0 + (self.rng.next() * (self.g_HX_6487.r().get(x_2_9686) - 42.0)));
        }
        return ((self.g_HX_6487.r().get(x_2_9686) + 1.0) + (self.rng.next() * (62.0 - self.g_HX_6487.r().get(x_2_9686))));
    }

    fn f_pick_993(&self, q_7119: &R<S22>, warm_7120: f64, I_7101: &Arr<f64>) {
        let mut r_7121: f64 = f64::NAN;
        let mut z_7122: f64 = f64::NAN;
        let mut m_7123: i64 = 0;
        let mut X_7124: f64 = f64::NAN;
        r_7121 = self.rng.next();
        z_7122 = 0.0;
        q_7119.k_.set(-1.0);;
        m_7123 = 0;;
        'l1: while (m_7123 < 6) {
            z_7122 = (z_7122 + I_7101.get(m_7123));;
            if (r_7121 < z_7122) {
                q_7119.k_.set((m_7123 as f64));;
                break 'l1;
            }
            m_7123 = m_7123 + 1;
        }
        q_7119.w_.set((self.rng.next() * 0.9));;
        if (q_7119.k_.get() < 0.0) {
            return;
        }
        q_7119.y_.set((if tr(warm_7120) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7119.s_.set((-(vgf(&([0.16, 0.02, 0.1, 0.26, 0.3, 0.68]), q_7119.k_.get()))));;
        X_7124 = (self.rng.next() * 128.0);
        {  let t0 = self.f_land_991(X_7124); q_7119.l_.set(t0); };
        q_7119.x_.set((X_7124 - (q_7119.s_.get() * (q_7119.l_.get() - q_7119.y_.get()))));;
        q_7119.b_.set(0.0);;
        q_7119.h_.set((self.rng.next() * 6.0));;
        q_7119.v_.set(((vgf(&([66.0, 104.0, 74.0, 52.0, 6.5, 92.0]), q_7119.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7119.k_.get() == 4.0) { (0.8 + (q_7119.f_.get() * 0.3)) } else { 1.0 })));;
        if (q_7119.y_.get() > q_7119.l_.get()) {
            q_7119.y_.set((q_7119.l_.get() - 1.0));;
        }
    }

    fn f_fall_992(&self, k_7099: &R<S12>, S_7100: &R<S8>) {
        let mut I_7101: Arr<f64> = <Arr<f64>>::u();
        let mut i_7102: i64 = 0;
        let mut q_7103: R<S22> = <R<S22>>::u();
        let mut n_7104: i64 = 0;
        let mut x_7105: i64 = 0;
        let mut y_7106: f64 = f64::NAN;
        let mut j_7107: i64 = 0;
        let mut A_7108: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut to_7109: [f64; 6] = <[f64; 6]>::u();
        let mut g_7110: f64 = f64::NAN;
        let mut sum_7111: f64 = f64::NAN;
        let mut c1_7113: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7114: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7115: Arr<f64> = <Arr<f64>>::u();
        let mut ny_7116: f64 = f64::NAN;
        let mut L_7117: f64 = f64::NAN;
        let mut f_7118: f64 = f64::NAN;
        let mut i_2_9687: i64 = 0;
        let mut i_3_9688: i64 = 0;
        let mut i_4_9689: i64 = 0;
        let mut i_5_9690: i64 = 0;
        let mut i_6_9691: i64 = 0;
        let mut q_3_9693: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9696: f64 = f64::NAN;
        let mut x_4_9697: i64 = 0;
        let mut y_2_9699: i64 = 0;
        let mut j_3_9702: i64 = 0;
        I_7101 = S_7100.I_.get();
        n_7104 = 180;
        A_7108 = S_7100.dp_.get();
        to_7109 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        if (S_7100.d[1].get() > 2.6) {
            if (S_7100.d[0].get() == 5.0) {
                to_7109[0] = 0.42;;
            }
            if (S_7100.d[0].get() == 6.0) {
                to_7109[1] = 0.95;;
            }
            if (S_7100.d[0].get() == 7.0) {
                to_7109[2] = 0.34;;
            }
            if (S_7100.d[0].get() == 8.0) {
                to_7109[3] = 0.42;;
            }
            if (S_7100.d[0].get() == 9.0) {
                to_7109[4] = 0.42;;
            }
            if (S_7100.d[0].get() == 11.0) {
                to_7109[5] = 0.7;;
            }
        }
        i_7102 = 0;;
        'l1: while (i_7102 < 6) {
            I_7101.set(i_7102, (if (vg(&to_7109, i_7102) > I_7101.get(i_7102)) { m::min(vg(&to_7109, i_7102), (I_7101.get(i_7102) + (k_7099.dt_.get() * (0.012 + (I_7101.get(i_7102) * 0.45))))) } else { m::max(vg(&to_7109, i_7102), (I_7101.get(i_7102) - (k_7099.dt_.get() * (0.02 + (I_7101.get(i_7102) * 0.4))))) }));;
            i_7102 = i_7102 + 1;
        }
        sum_7111 = m::min(1.0, (((((I_7101.get(0) + I_7101.get(1)) + I_7101.get(2)) + I_7101.get(3)) + I_7101.get(4)) + I_7101.get(5)));
        if !A_7108.clone().some() {
            A_7108 = {  let t0 = Arr::<R<S22>>::of(vec![]); S_7100.dp_.set(t0.clone()); t0 };;
            i_2_9687 = 0;;
            'l2: while (i_2_9687 < n_7104) {
                let _ = A_7108.push(R::new(S22 { k_: Cell::new(-1.0), w_: Cell::new(0.0), f_: Cell::new((if ((i_2_9687 % 3) != 0) { 1.0 } else { 0.7 })), y_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), l_: Cell::new(f64::NAN), x_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), vy_: Cell::new(f64::NAN), st_: Cell::new(false), of_: Cell::new(f64::NAN) }));
                i_2_9687 = i_2_9687 + 1;
            }
            S_7100.sp_.set(Arr::<Arr<f64>>::of(vec![]));;
            if (S_7100.d[1].get() > 90.0) {
                i_3_9688 = 0;;
                'l3: while (i_3_9688 < 6) {
                    I_7101.set(i_3_9688, vg(&to_7109, i_3_9688));;
                    i_3_9688 = i_3_9688 + 1;
                }
                i_4_9689 = 0;;
                'l4: while (i_4_9689 < n_7104) {
                    self.f_pick_993(&A_7108.get(i_4_9689), 1.0, &I_7101);
                    i_4_9689 = i_4_9689 + 1;
                }
            }
        }
        c1_7113 = self.f_nq_750(&k_7099, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7114 = self.f_nq_750(&k_7099, &Arr::of(vec![180.0, 204.0, 236.0]));
        cs_7115 = k_7099.wt_.get();
        if (k_7099.dw_.get() < 1.0) {
            c1_7113 = self.f_mix_615(&c1_7113, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7099.dw_.get())));;
        }
        i_5_9690 = 0;;
        'l5: while (i_5_9690 < n_7104) {
            'c5: {
                q_7103 = A_7108.get(i_5_9690);;
                if (q_7103.k_.get() < 0.0) {
                    {  let t1 = q_7103.w_.get(); let t2 = (t1 - k_7099.dt_.get()); q_7103.w_.set(t2);  };
                    if ((q_7103.w_.get() < 0.0) && (sum_7111 > 0.004)) {
                        self.f_pick_993(&q_7103, f64::NAN, &I_7101);
                    }
                    break 'c5;
                }
                if tr(q_7103.b_.get()) {
                    {  let t3 = q_7103.vy_.get(); let t4 = (t3 + (95.0 * k_7099.dt_.get())); q_7103.vy_.set(t4);  };
                    {  let t5 = q_7103.y_.get(); let t6 = (t5 + (q_7103.vy_.get() * k_7099.dt_.get())); q_7103.y_.set(t6);  };
                    {  let t7 = q_7103.x_.get(); let t8 = (t7 + (q_7103.s_.get() * k_7099.dt_.get())); q_7103.x_.set(t8);  };
                    g_7110 = (if q_7103.st_.get() { (self.g_HX_6487.r().get(self.f_clamp_2_1((i32f(q_7103.x_.get()) | i32i(0)), 0, 127)) + q_7103.of_.get()) } else { q_7103.l_.get() });;
                    if (q_7103.y_.get() > g_7110) {
                        q_7103.y_.set(g_7110);;
                        {  let t9 = q_7103.b_.get(); let n_ = t9 + 1.0; q_7103.b_.set(n_);  };
                        q_7103.vy_.set(((if q_7103.st_.get() { (-13) } else { (-9) }) as f64));;
                        if q_7103.st_.get() {
                            {  let t10 = q_7103.s_.get(); let t11 = (t10 * 1.12); q_7103.s_.set(t11);  };
                        }
                        if (q_7103.b_.get() > ((if q_7103.st_.get() { 7 } else { 2 }) as f64)) {
                            q_7103.k_.set(-1.0);;
                            break 'c5;
                        }
                    }
                    self.f_rect_617_1(q_7103.x_.get(), (q_7103.y_.get() - 1.0), 2, 2, &cs_7115, f64::NAN);
                    break 'c5;
                }
                {  let t12 = q_7103.y_.get(); let t13 = (t12 + (q_7103.v_.get() * k_7099.dt_.get())); q_7103.y_.set(t13);  };
                {  let t14 = q_7103.x_.get(); let t15 = (t14 + ((q_7103.v_.get() * q_7103.s_.get()) * k_7099.dt_.get())); q_7103.x_.set(t15);  };
                if (q_7103.y_.get() >= q_7103.l_.get()) {
                    x_7105 = self.f_clamp_2_1((i32f(q_7103.x_.get()) | i32i(0)), 0, 127);;
                    if (q_7103.k_.get() == 2.0) {
                        q_7103.st_.set((q_7103.l_.get() > self.g_HX_6487.r().get(x_7105)));;
                        q_7103.of_.set((q_7103.l_.get() - self.g_HX_6487.r().get(x_7105)));;
                        q_7103.b_.set(1.0);;
                        q_7103.y_.set(q_7103.l_.get());;
                        q_7103.vy_.set((-18.0 - (self.rng.next() * 12.0)));;
                        q_7103.s_.set((if q_7103.st_.get() { (((if (x_7105 < 88) { (-1) } else { 1 }) as f64) * (6.0 + (self.rng.next() * 8.0))) } else { ((self.rng.next() * 16.0) - 8.0) }));;
                        break 'c5;
                    }
                    if ((q_7103.k_.get() != 4.0) && (S_7100.sp_.r().len() < 46)) {
                        let _ = S_7100.sp_.r().push(Arr::<f64>::of(vec![q_7103.x_.get(), q_7103.l_.get(), 0.0, q_7103.k_.get()]));
                    }
                    self.f_pick_993(&q_7103, f64::NAN, &I_7101);
                    if (q_7103.k_.get() >= 0.0) {
                        ny_7116 = (-2.0 - (self.rng.next() * 20.0));
                        {  let t16 = q_7103.x_.get(); let t17 = (t16 + (q_7103.s_.get() * (ny_7116 - q_7103.y_.get()))); q_7103.x_.set(t17);  };
                        q_7103.y_.set(ny_7116);;
                    }
                    break 'c5;
                }
                x_3_9696 = q_7103.x_.get();;
                y_7106 = q_7103.y_.get();;
                if (q_7103.k_.get() == 4.0) {
                    x_4_9697 = i64f(m::round((x_3_9696 + (m::sin(((k_7099.t_.get() * 0.9) + q_7103.h_.get())) * 1.8))));;
                    y_2_9699 = i64f(m::round(y_7106));;
                    if (q_7103.f_.get() == 1.0) {
                        self.f_rect_617_0(x_4_9697, y_2_9699, 2, 2, &cs_7115, f64::NAN);
                    } else {
                        self.f_px_616_0(x_4_9697, y_2_9699, &cs_7115, f64::NAN);
                    }
                    break 'c5;
                }
                if (q_7103.k_.get() == 2.0) {
                    self.f_rect_617_1(x_3_9696, y_7106, 2, 2, &cs_7115, f64::NAN);
                    break 'c5;
                }
                if (q_7103.k_.get() == 3.0) {
                    if ((i32i(i_5_9690) & i32i(1)) != 0) {
                        self.f_px_616_3(x_3_9696, y_7106, &cs_7115, f64::NAN);
                        self.f_px_616_3((x_3_9696 + 1.0), y_7106, &cs_7115, f64::NAN);
                        self.f_px_616_3(x_3_9696, (y_7106 + 1.0), &c2_7114, f64::NAN);
                    } else {
                        j_7107 = 0;;
                        'l6: while (j_7107 < 3) {
                            self.f_px_616_3((x_3_9696 - ((j_7107 as f64) * q_7103.s_.get())), (y_7106 - (j_7107 as f64)), &c2_7114, (0.9 - ((j_7107 as f64) * 0.2)));
                            j_7107 = j_7107 + 1;
                        }
                    }
                    break 'c5;
                }
                L_7117 = (vgf(&([4.0, 9.0, 0.0, 0.0, 0.0, 6.0]), q_7103.k_.get()) - ((if (q_7103.f_.get() < 1.0) { 2 } else { 0 }) as f64));
                j_3_9702 = 0;;
                'l7: while ((j_3_9702 as f64) < L_7117) {
                    self.f_px_616_3((x_3_9696 - ((j_3_9702 as f64) * q_7103.s_.get())), (y_7106 - (j_3_9702 as f64)), &(if ((j_3_9702 < 2) && (q_7103.f_.get() == 1.0)) { c1_7113.clone() } else { c2_7114.clone() }), ((if (q_7103.f_.get() < 1.0) { 0.55 } else { 0.9 }) * (1.0 - (((j_3_9702 as f64) / L_7117) * 0.6))));
                    j_3_9702 = j_3_9702 + 1;
                }
            }
            i_5_9690 = i_5_9690 + 1;
        }
        i_6_9691 = (S_7100.sp_.r().len() - 1);;
        'l8: while (i_6_9691 >= 0) {
            'c8: {
                q_3_9693 = S_7100.sp_.r().get(i_6_9691);;
                {  let t18 = q_3_9693.get(2); let t19 = (t18 + (k_7099.dt_.get() * 3.6)); q_3_9693.set(2, t19);  };
                if (q_3_9693.get(2) > 1.0) {
                    let _ = S_7100.sp_.r().splice((i_6_9691 as f64), 1.0, vec![]);
                    break 'c8;
                }
                f_7118 = q_3_9693.get(2);
                self.f_px_616_3(((q_3_9693.get(0) - 1.0) - (f_7118 * 2.0)), ((q_3_9693.get(1) - 1.0) - f_7118), &c1_7113, (0.75 * (1.0 - f_7118)));
                self.f_px_616_3(((q_3_9693.get(0) + 1.0) + (f_7118 * 2.0)), ((q_3_9693.get(1) - 1.0) - f_7118), &c1_7113, (0.75 * (1.0 - f_7118)));
            }
            i_6_9691 = i_6_9691 - 1;
        }
    }

    fn f_anon_1008(&self, c_7223: &R<S9>, o_7224: &R<S0>) {
        let mut k_7225: R<S12> = <R<S12>>::u();
        let mut t_7226: f64 = f64::NAN;
        let mut S_7227: R<S8> = <R<S8>>::u();
        let mut i_7230: i64 = 0;
        let mut j_7231: i64 = 0;
        let mut n_7232: i64 = 0;
        let mut q_7233: Arr<f64> = <Arr<f64>>::u();
        let mut v_7234: f64 = f64::NAN;
        let mut on_7235: f64 = f64::NAN;
        let mut td_7236: i64 = 0;
        let mut fresh_7237: i64 = 0;
        let mut e_7238: f64 = f64::NAN;
        let mut w_7239: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7241: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7242: f64 = f64::NAN;
        let mut gq_7243: Arr<f64> = <Arr<f64>>::u();
        let mut am_7244: i64 = 0;
        let mut sf_7245: R<S13> = <R<S13>>::u();
        let mut fq_7246: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9749: i64 = 0;
        let mut i_4_9750: i64 = 0;
        let mut i_5_9751: i64 = 0;
        let mut i_6_9752: i64 = 0;
        let mut i_7_9753: i64 = 0;
        let mut v_2_9754: f64 = f64::NAN;
        let mut q_3_9756: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9757: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut n_3_9759: i64 = 0;
        k_7225 = self.f_wk_88(&c_7223, &o_7224);
        t_7226 = k_7225.t_.get();
        S_7227 = c_7223.st_.r().lt10_.get();
        on_7235 = (if (o_7224.page_.get().some() && !((self.g_IX_6461.dg(o_7224.page_.get())).is_nan())) { self.g_IX_6461.dg(o_7224.page_.get()) } else { ((if k_7225.storm_.get() { 11 } else { (if k_7225.snow_.get() { 9 } else { (if k_7225.rain_.get() { 5 } else { (if k_7225.cloudy_.get() { 3 } else { (if (o_7224.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7237 = (!S_7227.clone().some() as i64);
        k_7225.fl_.set(0.0);;
        self.f_country_957();
        self.f_plant_970();
        if !S_7227.clone().some() {
            S_7227 = { let t0 = c_7223.st_.get(); let t1 = { let t2: f64 = on_7235; let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: f64 = 99.0; let t6: f64 = 99.0; let t7: f64 = 1e-9; let t8: f64 = k_7225.el_.get(); let t9: f64 = (self.g_COV_6556.getf(on_7235) + 1e-9); let t10: f64 = (self.g_FWS_6553.getf(on_7235) + 1e-9); let t11: f64 = (self.g_DEN_6555.getf(on_7235) - 1e-9); let t12: f64 = (self.g_WIN_6554.getf(on_7235) + 1e-9); let t13: f64 = (self.g_WIN_6554.getf(on_7235) + 1e-9); let t14: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]); let t15: f64 = 1e-9; let t16: f64 = (2.0 + 1e-9); let t17: f64 = 99.5; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 0.0; let t22: f64 = 1e-9; let t23: f64 = -1.0; let t24: f64 = 1e-9; let t25: f64 = 75.0; let t26: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t27: f64 = 1e-9; let t28: f64 = (3.0 + 1e-9); let t29: f64 = 0.0; let t30: f64 = 14.0; let t31: f64 = 20.0; let t32: f64 = 1e-9; let t33: f64 = (1.0 - 1e-9); let t34: f64 = 1e-9; let t35: Ta<f32> = Ta::<f32>::new((((128 * 44) * 3) as f64)); let t36: Arr<R<S20>> = <Arr<R<S20>>>::u(); let t37: R<S21> = <R<S21>>::u(); let t38: R<S21> = <R<S21>>::u(); let t39: R<S21> = <R<S21>>::u(); let t40: Arr<R<S22>> = <Arr<R<S22>>>::u(); let t41: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t42: f64 = 0.0; let t43: f64 = 84.5; let t44: f64 = (if (on_7235 == 8.0) { 1.0 } else { 1e-9 }); let t45: R<S23> = R::new(S23 { p_: Cell::new(0.0), t_: Cell::new(0.0) }); let t46: f64 = 1e-9; let t47: f64 = 1e-9; let t48: f64 = 1e-9; let t49: R<S24> = R::new(S24 { x_: Cell::new(50.0), a_: Cell::new(1e-9), o_: Cell::new(1e-9), g_: Cell::new(9.0), t_: Cell::new(4.0), n_: Cell::new(0.0), k_: Cell::new(0.0), on_: Cell::new(false) }); let t50: f64 = 1.0; let t51: f64 = (false as i64 as f64); let t52: f64 = 1e-9; let t53: f64 = 0.0; let t54: f64 = 0.0; let t55: f64 = 1e-9; let t56: f64 = 0.0; let t57: f64 = (true as i64 as f64); R::new(S8 { d: [Cell::new(t2), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t54), Cell::new(t55), Cell::new(t56), Cell::new(t57)], x: Default::default(), w_: JC::new(t3), v_: JC::new(t4), I_: JC::new(t14), lv_: JC::new(t26), kb_: JC::new(t35), fl_: JC::new(t36), A_: JC::new(t37), B_: JC::new(t38), N_: JC::new(t39), dp_: JC::new(t40), sp_: JC::new(t41), owl_: JC::new(t45), rel_: JC::new(t49), sfr_: JC::new(<R<S13>>::u()) }) }; t0.lt10_.set(t1.clone()); t1 };;
            i_7230 = 0;;
            'l1: while (i_7230 < 12) {
                { let t61 = S_7227.w_.get(); let t62 = i_7230; let t63 = { let t58 = S_7227.v_.get(); let t59 = i_7230; let t60 = (if ((i_7230 as f64) == on_7235) { 1 } else { 0 }); t58.seti(t59, t60); t60 }; t61.seti(t62, t63); };
                i_7230 = i_7230 + 1;
            }
            S_7227.d[41].set(((if (k_7225.el_.get() > 0.36) { 0 } else { (if (k_7225.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64));;
        }
        S_7227.d[42].set((fresh_7237 as f64));;
        if !same(S_7227.d[0].get(), on_7235) {
            S_7227.d[0].set(on_7235);;
            S_7227.d[1].set(0.0);;
            S_7227.d[2].set(0.0);;
        }
        {  let t64 = S_7227.d[1].get(); let t65 = (t64 + k_7225.dt_.get()); S_7227.d[1].set(t65);  };
        {  let t66 = S_7227.d[2].get(); let t67 = (t66 + k_7225.dt_.get()); S_7227.d[2].set(t67);  };
        e_7238 = (1.0 - m::exp(((-k_7225.dt_.get()) * 0.5)));
        w_7239 = S_7227.w_.get();
        i_3_9749 = 0;;
        'l2: while (i_3_9749 < 12) {
            { let t68 = S_7227.v_.get(); let t69 = i_3_9749; let t70 = t68.get(t69); let t71 = (t70 + ((((if ((i_3_9749 as f64) == on_7235) { 1 } else { 0 }) as f64) - S_7227.v_.r().get(i_3_9749)) * e_7238)); t68.set(t69, t71);  };
            { let t72 = i_3_9749; let t73 = w_7239.get(t72); let t74 = (t73 + ((S_7227.v_.r().get(i_3_9749) - w_7239.get(i_3_9749)) * e_7238)); w_7239.set(t72, t74);  };
            i_3_9749 = i_3_9749 + 1;
        }
        {  let t75 = S_7227.d[4].get(); let t76 = (t75 + ((k_7225.el_.get() - S_7227.d[4].get()) * (1.0 - m::exp(((-k_7225.dt_.get()) * 0.35))))); S_7227.d[4].set(t76);  };
        k_7225.el_.set(S_7227.d[4].get());;
        td_7236 = (if (k_7225.el_.get() > (if (S_7227.d[41].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7225.el_.get() > (if (S_7227.d[41].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7236 as f64) != S_7227.d[41].get()) {
            S_7227.d[41].set((td_7236 as f64));;
            S_7227.d[2].set(0.0);;
        }
        {  let t77 = self.f_clamp_2_0(((k_7225.el_.get() - 0.12) / 0.5), 0, 1); k_7225.dw_.set(t77); };
        if (k_7225.dw_.get() > 0.996) {
            k_7225.dw_.set(1.0);;
        }
        if (k_7225.dw_.get() < 0.004) {
            k_7225.dw_.set(0.0);;
        }
        {  let t78 = (if (k_7225.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7225.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7225.nW_.set(t78); };
        if (k_7225.nW_.get() > 0.996) {
            k_7225.nW_.set(1.0);;
        }
        k_7225.uW_.set(((1.0 - k_7225.dw_.get()) - k_7225.nW_.get()));;
        k_7225.lx_.set(((((-0.72) * k_7225.dw_.get()) - (0.8 * k_7225.uW_.get())) - (0.9 * k_7225.nW_.get())));;
        k_7225.ly_.set(((((-0.72) * k_7225.dw_.get()) + (0.42 * k_7225.uW_.get())) - (0.3 * k_7225.nW_.get())));;
        {  let t79 = S_7227.d[3].get(); let t80 = (t79 + (k_7225.dt_.get() * ((0.03 + (w_7239.get(2) * 0.05)) + (w_7239.get(11) * 0.05)))); S_7227.d[3].set(t80);  };
        S_7227.d[35].set(self.g_DEN_6555.getf(on_7235));;
        self.f_go_1009(Sym(137), self.g_COV_6556.getf(on_7235), 0.075, (if ((on_7235 > 6.0) && (on_7235 < 10.0)) { 5.0 } else { 2.5 }), &S_7227, &k_7225);
        self.f_go_1009(Sym(138), self.g_FWS_6553.getf(on_7235), 0.09, (if ((((on_7235 == 5.0) || (on_7235 == 6.0)) || (on_7235 == 11.0)) || (on_7235 == 8.0)) { 4.5 } else { 3.0 }), &S_7227, &k_7225);
        self.f_go_1009(Sym(139), self.g_DEN_6555.getf(on_7235), 0.03, 3.0, &S_7227, &k_7225);
        self.f_go_1009(Sym(140), self.g_WIN_6554.getf(on_7235), 0.16, f64::NAN, &S_7227, &k_7225);
        self.f_go_1009(Sym(141), ((if (on_7235 == 8.0) { 1 } else { 0 }) as f64), (if (on_7235 == 8.0) { 0.12 } else { 0.2 }), ((if (on_7235 == 8.0) { 5 } else { 1 }) as f64), &S_7227, &k_7225);
        v_7234 = ((0.72 + (0.4 * m::sin((t_7226 * 0.55)))) + (0.16 * m::sin(((t_7226 * 1.27) + 1.0))));;
        k_7225.gu_.set((S_7227.d[8].get() * v_7234));;
        S_7227.d[14].set(m::min(1.5, k_7225.gu_.get()));;
        {  let t81 = S_7227.d[10].get(); let t82 = (t81 + (k_7225.dt_.get() * (0.55 + (S_7227.d[8].get() * 1.5)))); S_7227.d[10].set(t82);  };
        S_7227.d[32].set(((0.18 * m::min(1.0, (S_7227.d[8].get() * 6.0))) + ((S_7227.d[8].get() * 1.5) * v_7234)));;
        S_7227.d[33].set((((S_7227.d[8].get() * S_7227.d[8].get()) * 2.6) * (0.7 + (0.4 * v_7234))));;
        {  let t83 = S_7227.d[11].get(); let t84 = (t83 + (k_7225.dt_.get() * ((1.0 + (0.5 * w_7239.get(2))) + (0.7 * w_7239.get(11))))); S_7227.d[11].set(t84);  };
        {  let t85 = self.f_front_965(&k_7225, &S_7227); S_7227.d[12].set(t85); };
        S_7227.d[13].set(0.0);;
        i_4_9750 = 0;;
        'l3: while (i_4_9750 < 12) {
            {  let t86 = S_7227.d[13].get(); let t87 = (t86 + (w_7239.get(i_4_9750) * self.g_FRO_6566.get(i_4_9750))); S_7227.d[13].set(t87);  };
            i_4_9750 = i_4_9750 + 1;
        }
        {  let t88 = S_7227.d[15].get(); let t89 = (t88 + (k_7225.dt_.get() * (((0.11 + (0.3 * w_7239.get(2))) + (0.22 * w_7239.get(11))) + (0.06 * w_7239.get(1))))); S_7227.d[15].set(t89);  };
        if (((on_7235 == 5.0) || (on_7235 == 6.0)) || (on_7235 == 11.0)) {
            S_7227.d[28].set((if (fresh_7237 != 0) { 1.0 } else { m::min(1.0, (S_7227.d[28].get() + (k_7225.dt_.get() * (if (S_7227.d[1].get() > 3.0) { 0.14 } else { 0.0 })))) }));;
        } else {
            S_7227.d[28].set(m::max(0.0, (S_7227.d[28].get() - (k_7225.dt_.get() / 30.0))));;
        }
        S_7227.d[36].set(({ let t90 = { let t91 = { let t92 = { let t93 = (td_7236 > 0); if t93 { t93 } else { (on_7235 == 5.0) } }; if t92 { t92 } else { (on_7235 == 6.0) } }; if t91 { t91 } else { (on_7235 == 11.0) } }; if t90 { t90 } else { (on_7235 == 8.0) } } as i64 as f64));;
        if (fresh_7237 != 0) {
            S_7227.d[26].set(((if tr(S_7227.d[36].get()) { 1 } else { 0 }) as f64));;
        }
        {  let t94 = self.f_clamp_2_0((S_7227.d[26].get() + (k_7225.dt_.get() * (if (tr(S_7227.d[36].get()) && (S_7227.d[2].get() > 2.0)) { 0.5 } else { (if tr(S_7227.d[36].get()) { 0.0 } else { (-0.4) }) }))), 0, 1); S_7227.d[26].set(t94); };
        {  let t95 = S_7227.d[30].get(); let t96 = (t95 - (k_7225.dt_.get() * 7.0)); S_7227.d[30].set(t96);  };
        if (S_7227.d[30].get() < 14.0) {
            {  let t97 = S_7227.d[30].get(); let t98 = (t97 + 104.0); S_7227.d[30].set(t98);  };
        }
        if (((fresh_7237 != 0) && (td_7236 == 2)) && tr(self.g_OWN_6545.getf(on_7235))) {
            S_7227.owl_.r().p_.set(1.0);;
        }
        self.f_release_997(&k_7225, &S_7227);
        Q_7241 = Arr::<Arr<f64>>::of(vec![]);
        j_7231 = 0;;
        'l4: while (j_7231 < 18) {
            q_7233 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
            i_5_9751 = 0;;
            'l5: while (i_5_9751 < 12) {
                if (w_7239.get(i_5_9751) > 0.002) {
                    n_7232 = 0;;
                    'l6: while (n_7232 < 3) {
                        { let t99 = n_7232; let t100 = q_7233.get(t99); let t101 = (t100 + (w_7239.get(i_5_9751) * (((vg(&self.g_PD_6463.at(i_5_9751).at(j_7231), n_7232) * k_7225.dw_.get()) + (vg(&self.g_PU_6464.at(i_5_9751).at(j_7231), n_7232) * k_7225.uW_.get())) + (vg(&self.g_PN_6465.at(i_5_9751).at(j_7231), n_7232) * k_7225.nW_.get())))); q_7233.set(t99, t101);  };
                        n_7232 = n_7232 + 1;
                    }
                }
                i_5_9751 = i_5_9751 + 1;
            }
            Q_7241.set(j_7231, q_7233.clone());;
            j_7231 = j_7231 + 1;
        }
        k_7225.Qq_.set(Q_7241.clone());;
        {  let t102 = {  let t103 = 0.0; k_7225.k2_.set(t103); t103 }; k_7225.k1_.set(t102); };
        i_6_9752 = 0;;
        'l7: while (i_6_9752 < 12) {
            {  let t104 = k_7225.k1_.get(); let t105 = (t104 + ((w_7239.get(i_6_9752) * self.g_SUN9_6551.get(i_6_9752)) * k_7225.uW_.get())); k_7225.k1_.set(t105);  };
            {  let t106 = k_7225.k2_.get(); let t107 = (t106 + ((w_7239.get(i_6_9752) * self.g_MOO9_6552.get(i_6_9752)) * k_7225.nW_.get())); k_7225.k2_.set(t107);  };
            i_6_9752 = i_6_9752 + 1;
        }
        {  let t108 = self.f_mix_615(&Arr::of(vec![255.0, 208.0, 112.0]), &Q_7241.get(6), 0.35); k_7225.gold_.set(t108); };
        {  let t109 = self.f_mix_615(&self.f_mix_615(&Q_7241.get(12), &Q_7241.get(3), 0.4), &Arr::of(vec![28.0, 32.0, 56.0]), 0.15); k_7225.A1_.set(t109); };
        {  let t110 = self.f_mix_615(&self.f_mix_615(&Q_7241.get(11), &Q_7241.get(5), 0.4), &Arr::of(vec![76.0, 100.0, 176.0]), 0.4); k_7225.A2_.set(t110); };
        k_7225.b1_.set(1.02);;
        k_7225.b2_.set((((0.78 + (0.1 * w_7239.get(9))) + (0.2 * w_7239.get(10))) + (0.1 * w_7239.get(11))));;
        k_7225.wl_.set(0.0);;
        k_7225.tc_.set(<NMap<Arr<f64>>>::of());;
        {  let t111 = self.f_T3_624(&k_7225, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7225.wt_.set(t111); };
        {  let t112 = self.f_mix_615(&self.f_T3_624(&k_7225, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 232.0, 224.0]), &Arr::of(vec![212.0, 228.0, 255.0])), &(if (w_7239.get(9) > 0.01) { Q_7241.get(10) } else { Q_7241.get(5) }), 0.2); k_7225.sc_.set(t112); };
        k_7225.Q_.set(Arr::<R<S14>>::of(vec![]));;
        if ((fresh_7237 != 0) || ((i32f(S_7227.d[38].get()) & i32i(1)) != 0)) {
            self.f_cfield_949(&S_7227, &k_7225);
        }
        {  let t113 = S_7227.d[22].get(); let t114 = (t113 - k_7225.dt_.get()); S_7227.d[22].set(t114);  };
        if ((S_7227.d[22].get() < 0.0) && ((on_7235 == 11.0) && (w_7239.get(11) > 0.8))) {
            S_7227.d[21].set(1.0);;
            S_7227.d[22].set((5.6 + (self.rng.next() * 3.0)));;
            S_7227.d[23].set(((S_7227.d[23].get() + 1.0) % 4.0));;
            S_7227.d[24].set((if (on_7235 == 10.0) { vgf(&([14.0, 22.0, 10.0, 20.0]), S_7227.d[23].get()) } else { vgf(&([22.0, 60.0, 12.0, 40.0]), S_7227.d[23].get()) }));;
            S_7227.d[25].set((if (on_7235 == 10.0) { vgf(&([20.0, 13.0, 24.0, 22.0]), S_7227.d[23].get()) } else { vgf(&([8.0, 12.0, 16.0, 7.0]), S_7227.d[23].get()) }));;
        }
        S_7227.d[21].set(m::max(0.0, (S_7227.d[21].get() - (k_7225.dt_.get() * 0.62))));;
        lf_7242 = (m::sq(m::sin((S_7227.d[21].get() * 3.141592653589793))) * (w_7239.get(11) * 0.6));
        gq_7243 = self.f_mix_615(&Arr::of(vec![255.0, 224.0, 212.0]), &Arr::of(vec![255.0, 224.0, 240.0]), k_7225.nW_.get());
        am_7244 = 0;
        sf_7245 = { let t115 = S_7227.sfr_.get(); if t115.some() { t115 } else { {  let t116 = self.f_make_595(&R::new(S25 { id_: Cell::new(Sym(142)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(36.0), top_: Cell::new(1.0), base_: Cell::new(24.0), ground_: Cell::new(33.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([0.0, 42.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(143)) })); S_7227.sfr_.set(t116.clone()); t116 } } };
        let _ = self.f_step_599(&sf_7245, w_7239.get(10), k_7225.t_.get());
        S_7227.d[34].set((m::max(lf_7242, sf_7245.flash_.get()) * 0.9));;
        if ((on_7235 == 5.0) || (on_7235 == 6.0)) {
            S_7227.d[17].set(m::min(10.0, (S_7227.d[17].get() + k_7225.dt_.get())));;
            S_7227.d[18].set(-1.0);;
        } else {
            if ((on_7235 > 1.0) || (k_7225.nW_.get() > 0.05)) {
                S_7227.d[17].set(0.0);;
                S_7227.d[18].set(-1.0);;
            } else {
                if (S_7227.d[17].get() >= 9.0) {
                    S_7227.d[18].set(0.0);;
                    S_7227.d[20].set((65.0 + (self.rng.next() * 20.0)));;
                }
                S_7227.d[17].set(0.0);;
            }
        }
        if (S_7227.d[18].get() >= 0.0) {
            {  let t117 = S_7227.d[18].get(); let t118 = (t117 + k_7225.dt_.get()); S_7227.d[18].set(t118);  };
            if (S_7227.d[18].get() > (S_7227.d[20].get() + 9.0)) {
                S_7227.d[18].set(-1.0);;
            }
        }
        {  let t119 = self.f_clamp_2_0((S_7227.d[19].get() + (k_7225.dt_.get() * (if (S_7227.d[18].get() > 4.0) { 0.17 } else { (if (on_7235 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0, 1); S_7227.d[19].set(t119); };
        {  let t120 = S_7227.d[38].get(); let n_ = t120 + 1.0; S_7227.d[38].set(n_);  };
        if ((fresh_7237 != 0) || ((i32f(S_7227.d[38].get()) & i32i(1)) != 0)) {
            self.f_heavens_994(&k_7225, &S_7227, &Q_7241, lf_7242, &gq_7243, am_7244);
            self.f_keep_954(&S_7227.kb_.get(), 44, f64::NAN);
        } else {
            self.f_keep_954(&S_7227.kb_.get(), 44, 1.0);
        }
        self.f_lands_961(&Q_7241);
        self.f_paint_962(&k_7225, &S_7227, 28, 62, false);
        self.f_shadows_963(&k_7225, &S_7227, &Q_7241);
        q_3_9756 = self.f_mix_615(&Q_7241.get(4), &Q_7241.get(5), 0.4);;
        v_2_9754 = ((((((w_7239.get(5) * 0.75) + (w_7239.get(6) * 0.55)) + (w_7239.get(7) * 0.6)) + (w_7239.get(8) * 0.5)) + (w_7239.get(11) * 0.8)) + (w_7239.get(3) * 0.45));;
        self.f_veil_968(&k_7225, &q_3_9756, (150.0 - (((t_7226 * 2.6) + 95.0) % 190.0)), 17, 20, v_2_9754, 0.45);
        self.f_veil_968(&k_7225, &q_3_9756, (150.0 - ((t_7226 * 2.6) % 190.0)), 12, 20, (v_2_9754 * 0.8), 0.45);
        self.f_veil_968(&k_7225, &self.f_mix_615(&Q_7241.get(3), &Q_7241.get(4), 0.6), 14.0, 12, 31, (w_7239.get(1) * 0.4), 0.4);
        self.f_brook_964(&k_7225, &S_7227, &Q_7241);
        if (k_7225.dw_.get() < 0.9) {
            n_3_9759 = 0;;
            'l8: while (n_3_9759 < 7) {
                if ((S_7227.d[26].get() * 7.0) > ((n_3_9759 as f64) + 0.5)) {
                    self.f_hl_618_0(self.g_VLB_6567.at(n_3_9759)[0], self.g_VLB_6567.at(n_3_9759)[1], 2, &Arr::of(vec![255.0, 208.0, 112.0]), ((1.0 - k_7225.dw_.get()) * (1.0 - (w_7239.get(4) * 0.85))));
                }
                n_3_9759 = n_3_9759 + 1;
            }
        }
        self.f_waves_966(&k_7225, &S_7227, &Q_7241);
        {  let t121 = self.f_clamp_2_0(((1.0 - (w_7239.get(10) * 1.4)) - (w_7239.get(11) * 1.2)), 0, 1); S_7227.d[27].set(t121); };
        self.f_smoke_986(&k_7225, &S_7227);
        self.f_hut_985(&k_7225, &S_7227);
        self.f_flock_987(&k_7225, &S_7227);
        self.f_mist_1000(&k_7225, &S_7227, &self.f_mix_615(&Q_7241.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12), (((((w_7239.get(0) * 0.6) + (w_7239.get(1) * 0.3)) + (w_7239.get(10) * 0.2)) + (w_7239.get(9) * 0.3)) * ((k_7225.uW_.get() * 0.7) + k_7225.nW_.get())));
        fq_7246 = self.f_mix_615(&Q_7241.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.08 * k_7225.dw_.get()));
        self.f_fogs_990(&k_7225, &fq_7246, w_7239.get(4), 1);
        self.f_paint_962(&k_7225, &S_7227, 50, 64, true);
        self.f_wavesHill_967(&k_7225, &S_7227, &Q_7241);
        self.f_changing_1001(&k_7225, &S_7227, &Q_7241);
        self.f_shade_982(&k_7225, &S_7227, &Q_7241);
        self.f_water_999(&k_7225, &S_7227, &Q_7241);
        self.f_tufts_984(&k_7225, &S_7227, &Q_7241);
        if (w_7239.get(4) > 0.02) {
            self.f_fogs_990(&k_7225, &fq_7246, (w_7239.get(4) * 0.8), 2);
            self.f_stag_995(&k_7225, &S_7227);
        }
        self.f_crown_974(&k_7225, &S_7227, &Q_7241);
        self.f_onbark_979(&k_7225, &S_7227, &Q_7241);
        self.f_shafts_983(&k_7225, &S_7227);
        self.f_owl_989(&k_7225, &S_7227);
        if (w_7239.get(4) > 0.02) {
            self.f_fogs_990(&k_7225, &fq_7246, w_7239.get(4), 3);
        }
        q_4_9757 = k_7225.Q_.get();;
        k_7225.Q_.set(<Arr<R<S14>>>::u());;
        i_7_9753 = 0;;
        'l9: while (i_7_9753 < q_4_9757.len()) {
            self.f_halo_952(q_4_9757.at(i_7_9753)._0_.get(), q_4_9757.at(i_7_9753)._1_.get(), q_4_9757.at(i_7_9753)._2_.get(), &q_4_9757.at(i_7_9753)._3_.get(), q_4_9757.at(i_7_9753)._4_.get());
            i_7_9753 = i_7_9753 + 1;
        }
        self.f_shed_998(&k_7225, &S_7227);
        self.f_fall_992(&k_7225, &S_7227);
    }

    fn f___frame_1011(&self, op_7252: f64, t_7253: f64, dt_7254: f64, tod_7255: Sym, wx_7256: Sym, wind_7257: f64, page_7258: Sym, haze_7259: f64, lights_7260: bool, k_7261: f64, tt_7262: f64, p_7263: f64) {
        let mut o_7264: R<S0> = <R<S0>>::u();
        let mut a_7265: R<S1> = <R<S1>>::u();
        let mut q_7266: R<S2> = <R<S2>>::u();
        let mut q_2_9760: R<S2> = <R<S2>>::u();
        let mut q_4_9762: R<S2> = <R<S2>>::u();
        let mut a_2_9763: R<S1> = <R<S1>>::u();
        let mut a_3_9764: R<S1> = <R<S1>>::u();
        let mut a_4_9765: R<S1> = <R<S1>>::u();
        if (op_7252 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), lt10_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7264 = R::new(S0 { tod_: Cell::new(tod_7255), wx_: Cell::new(wx_7256), wind_: Cell::new(wind_7257), haze_: Cell::new(haze_7259), lights_: Cell::new(lights_7260), future_: Cell::new(wx_7256), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7258) });
        self.g___c_308.t_.set(t_7253);;
        self.g___c_308.dt_.set(dt_7254);;
        if (op_7252 == 1.0) {
            q_7266 = self.f_evCtx_154(&o_7264, &self.g___c_308);;
            a_7265 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7261)), t0_: Cell::new(t_7253), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7262), skip_: Cell::new(false), b_: JC::new(<Arr<[f64; 4]>>::u()) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7265.clone());;
            if (a_7265.d_.r().start_.get()).some() {
                self.call0((a_7265.d_.r().start_.get()), &a_7265.clone(), &q_7266.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7265.skip_.get());;
            self.g___dur_311.set(a_7265.dur_.get());;
            if a_7265.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7252 == 2.0) {
            a_2_9763 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9763.clone().some() {
                a_2_9763.tt_.set(tt_7262);;
                a_2_9763.p_.set(p_7263);;
                if (a_2_9763.d_.r().draw_.get()).some() {
                    q_2_9760 = self.f_evCtx_154(&o_7264, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9763.d_.r().draw_.get()), &a_2_9763.clone(), &q_2_9760.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7252 == 3.0) {
            a_3_9764 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9764.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9764.d_.r().end_.get()).some() {
                    q_4_9762 = self.f_evCtx_154(&o_7264, &self.g___c_308);;
                    self.call2((a_3_9764.d_.r().end_.get()), &a_3_9764.clone(), &q_4_9762.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9765 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9765.clone().some() {
            a_4_9765.tt_.set(tt_7262);;
            a_4_9765.p_.set(p_7263);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1008(&self.g___c_308, &o_7264);
        self.f_noClip_19();
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135_0(&self, a_1307: i64, b_1308: i64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * ((b_1308 - a_1307) as f64)));
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_1003(&self, e_7207: &R<S1>) {
        let mut i_7208: i64 = 0;
        e_7207.b_.set(Arr::<[f64; 4]>::of(vec![]));;
        i_7208 = 0;
        'l1: while (i_7208 < 9) {
            let _ = e_7207.b_.get().push([self.f_rR_135_0((-9), 9), self.f_rR_135_0((-8), 6), self.f_rR_135_1(0.8, 1.3), self.f_rR_135_0(0, 6)]);
            i_7208 = i_7208 + 1;
        }
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1003 => { self.f_anon_1003(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_sil_149(&self, q_1384: &R<S2>) -> Arr<f64> {
        return (if q_1384.day_.get() { Arr::of(vec![42.0, 53.0, 80.0]) } else { (if q_1384.dusk_.get() { Arr::of(vec![58.0, 42.0, 88.0]) } else { Arr::of(vec![28.0, 36.0, 72.0]) }) });
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7696: i64 = 0;
        let mut y_2_7697: i64 = 0;
        x_2_7696 = x_1316;;
        y_2_7697 = y_1317;;
        if ((((x_2_7696 < 0) || (y_2_7697 < 0)) || (x_2_7696 >= 128)) || (y_2_7697 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7697 * 128) + x_2_7696)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7696, y_2_7697, &col_1318, a_1319);
    }

    fn f_er_142(&self, x_1320: i64, y_1321: i64, w_1322: i64, h_1323: i64, col_1324: &Arr<f64>, a_1325: f64) {
        let mut j_1326: i64 = 0;
        let mut i_1327: i64 = 0;
        j_1326 = 0;
        'l1: while (j_1326 < h_1323) {
            i_1327 = 0;
            'l2: while (i_1327 < w_1322) {
                self.f_ep_141((x_1320 + i_1327), (y_1321 + j_1326), &col_1324, a_1325);
                i_1327 = i_1327 + 1;
            }
            j_1326 = j_1326 + 1;
        }
    }

    fn f_anon_1007(&self, e_7216: &R<S1>, q_7217: &R<S2>) {
        let mut i_7218: i64 = 0;
        let mut X_7219: i64 = 0;
        let mut Y_7220: i64 = 0;
        let mut d_7221: i64 = 0;
        let mut sc_7222: Arr<f64> = <Arr<f64>>::u();
        i_7218 = (-3);
        'l1: while (i_7218 <= 3) {
            'c1: {
                X_7219 = i64f(m::round(((-14.0 + (e_7216.p_.get() * 74.0)) - ((i_7218.abs() * 4) as f64))));
                Y_7220 = i64f(m::round(((28.0 + ((i_7218 as f64) * 1.6)) - (e_7216.p_.get() * 3.0))));
                d_7221 = (if (m::sin(((e_7216.tt_.get() * 5.0) + (i_7218 as f64))) > 0.0) { (-1) } else { 1 });
                sc_7222 = self.f_sil_149(&q_7217);
                if (X_7219 > 40) {
                    break 'c1;
                }
                self.f_er_142((X_7219 - 1), Y_7220, 2, 1, &sc_7222, 0.8);
                self.f_ep_141((X_7219 - 2), (Y_7220 + d_7221), &sc_7222, 0.8);
                self.f_ep_141((X_7219 + 1), (Y_7220 + d_7221), &sc_7222, 0.8);
            }
            i_7218 = i_7218 + 1;
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_ebird_148(&self, x_1378: i64, y_1379: i64, up_1380: bool, col_1381: &Arr<f64>, a_1382: f64) {
        let mut d_1383: i64 = 0;
        d_1383 = (if up_1380 { (-1) } else { 1 });
        self.f_ep_141((x_1378 - 2), (y_1379 + d_1383), &col_1381, a_1382);
        self.f_ep_141((x_1378 - 1), y_1379, &col_1381, a_1382);
        self.f_ep_141(x_1378, y_1379, &col_1381, a_1382);
        self.f_ep_141((x_1378 + 1), y_1379, &col_1381, a_1382);
        self.f_ep_141((x_1378 + 2), (y_1379 + d_1383), &col_1381, a_1382);
    }

    fn f_anon_1004(&self, e_7209: &R<S1>, q_7210: &R<S2>) {
        e_7209.b_.get().for_each(|b0_: [f64; 4], b1_: i64| { let mut b_7211: [f64; 4] = b0_;         let mut p_7212: f64 = f64::NAN;
        let mut x_7213: f64 = f64::NAN;
        let mut y_7214: f64 = f64::NAN;
        p_7212 = self.f_clamp_2_0(((e_7209.p_.get() * 1.2) - ((0.05 * m::abs(b_7211[0])) / 9.0)), 0, 1);
        x_7213 = ((60.0 + b_7211[0]) - ((p_7212 * 80.0) * b_7211[2]));
        y_7214 = ((33.0 + (b_7211[1] * 0.4)) + ((m::sin((p_7212 * 2.2)) * -9.0) * b_7211[2]));
        self.f_ebird_148(i64f(m::round(x_7213)), i64f(m::round(y_7214)), (m::sin(((e_7209.tt_.get() * 7.0) + b_7211[3])) > 0.0), &self.f_sil_149(&q_7210), self.f_env_151(p_7212, 0.04, 0.8));
 });
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1007 => { self.f_anon_1007(a0_, a1_); },
            1004 => { self.f_anon_1004(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
