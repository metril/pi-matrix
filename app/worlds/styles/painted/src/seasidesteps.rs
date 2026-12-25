// Converted from the JS world "seasidesteps" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("seasidesteps.bin");
static BLOBS: [&[u8]; 16] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/c4319f01de.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("dolphins", 700.0, 9.0).night().ok(|q| !q.storm),
    EvDef::new("geese", 600.0, 16.0).ok(|q| !q.night && !q.storm),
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
    ss10_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), ss10_: Ld::ld(r) } } }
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
    /// on ct ca up el cov fw sea ff q wd shx bt bw hold wet ln lt lx ly bl fx fd wt wake shut smk ice slab slt ba sway pt puff pu lift fr td need fresh cy cy2 sx br run bv
    d: [Cell<f64>; 46],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    I_: JC<Arr<f64>>,
    b_: JC<Arr<R<S19>>>,
    leaf_: JC<Arr<R<S20>>>,
    win_: JC<Arr<f64>>,
    lp_: JC<Arr<f64>>,
    gu_: JC<Arr<f64>>,
    kb_: JC<Ta<u8>>,
    sb_: JC<Ta<u8>>,
    A_: JC<R<S21>>,
    B_: JC<R<S21>>,
    N_: JC<R<S21>>,
    V_: JC<Ta<f32>>,
    M_: JC<Ta<f32>>,
    sfr_: JC<R<S14>>,
    dp_: JC<Arr<R<S22>>>,
    sp_: JC<Arr<Arr<f64>>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), I_: Ld::ld(r), b_: Ld::ld(r), leaf_: Ld::ld(r), win_: Ld::ld(r), lp_: Ld::ld(r), gu_: Ld::ld(r), kb_: Ld::ld(r), sb_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), N_: Ld::ld(r), V_: Ld::ld(r), M_: Ld::ld(r), sfr_: Ld::ld(r), dp_: Ld::ld(r), sp_: Ld::ld(r) } } }
static K_S8: [Sym; 46] = [Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(137), Sym(138), Sym(139), Sym(140), Sym(115), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(142), Sym(141), Sym(143), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 174 => Some(0), 175 => Some(1), 176 => Some(2), 177 => Some(3), 178 => Some(4), 137 => Some(5), 138 => Some(6), 139 => Some(7), 140 => Some(8), 115 => Some(9), 179 => Some(10), 180 => Some(11), 181 => Some(12), 182 => Some(13), 183 => Some(14), 184 => Some(15), 185 => Some(16), 186 => Some(17), 187 => Some(18), 188 => Some(19), 189 => Some(20), 190 => Some(21), 191 => Some(22), 192 => Some(23), 193 => Some(24), 142 => Some(25), 141 => Some(26), 143 => Some(27), 194 => Some(28), 195 => Some(29), 196 => Some(30), 197 => Some(31), 198 => Some(32), 199 => Some(33), 200 => Some(34), 201 => Some(35), 202 => Some(36), 203 => Some(37), 204 => Some(38), 205 => Some(39), 206 => Some(40), 207 => Some(41), 208 => Some(42), 209 => Some(43), 210 => Some(44), 211 => Some(45), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S27>>,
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
    sc_: JC<Arr<f64>>,
    hz_: JC<Arr<f64>>,
    sq_: JC<Arr<f64>>,
    foam_: JC<Arr<f64>>,
    shq_: JC<Arr<f64>>,
    Q_: JC<Arr<R<S13>>>,
    L_: JC<Arr<Arr<f64>>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), gold_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), wl_: Ld::ld(r), tc_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), hz_: Ld::ld(r), sq_: Ld::ld(r), foam_: Ld::ld(r), shq_: Ld::ld(r), Q_: Ld::ld(r), L_: Ld::ld(r) } } }
pub struct S13 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S14 {
    m_: JC<R<S24>>,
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
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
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
static K_S18: [Sym; 12] = [Sym(136), Sym(212), Sym(213), Sym(214), Sym(215), Sym(133), Sym(216), Sym(217), Sym(218), Sym(135), Sym(219), Sym(134)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 212 => Some(1), 213 => Some(2), 214 => Some(3), 215 => Some(4), 133 => Some(5), 216 => Some(6), 217 => Some(7), 218 => Some(8), 135 => Some(9), 219 => Some(10), 134 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    x_: Cell<f64>,
    g_: Cell<f64>,
    f_: Cell<f64>,
    v_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), g_: Ld::ld(r), f_: Ld::ld(r), v_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    c_: Cell<f64>,
    m_: Cell<f64>,
    n_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), c_: Ld::ld(r), m_: Ld::ld(r), n_: Ld::ld(r), v_: Ld::ld(r) } } }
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
    n_: Cell<f64>,
    x_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
    st_: Cell<bool>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r), st_: Ld::ld(r) } } }
pub struct S23 {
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
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S24 {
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
    en_: JC<Arr<R<S25>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S25 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S26 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<f64>>,
    _3_: JC<Arr<f64>>,
    _4_: JC<Arr<f64>>,
    _5_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S27 {
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 {  } } }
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
    g_PD_6462: Arr<Arr<[f64; 3]>>,
    g_PU_6463: Arr<Arr<[f64; 3]>>,
    g_PN_6464: Arr<Arr<[f64; 3]>>,
    g_LB0_6466: Arr<Arr<f64>>,
    g_CP_6467: Arr<[f64; 5]>,
    g_NV_6468: Ta<f32>,
    g_HT_6479: NMap<Ta<f32>>,
    g_ST_6483: Arr<[f64; 5]>,
    g_SR_6485: JC<Ta<i8>>,
    g_TM_6486: JC<Ta<u8>>,
    g_SM_6487: JC<Ta<f32>>,
    g_TT_6488: JC<Arr<f64>>,
    g_WT_6489: JC<Arr<f64>>,
    g_NETY_6494: Ta<f64>,
    g_NETX_6495: Ta<f64>,
    g_BG_6504: JC<Ta<u8>>,
    g_TE_6510: Arr<[f64; 4]>,
    g_LP_6513: Arr<[f64; 2]>,
    g_BT_6516: Arr<R<S26>>,
    g_BA_6517: Arr<Arr<Arr<Arr<f64>>>>,
    g_FE_6521: Arr<f64>,
    g_RI_6527: Arr<[f64; 6]>,
    g_MX_6530: Cell<i64>,
    g_MY_6531: Cell<i64>,
    g_PL_6541: Arr<Arr<[f64; 5]>>,
    g_LN_6544: Cell<i64>,
    g_SUN9_6549: Arr<f64>,
    g_MOO9_6550: Arr<f64>,
    g_SEA_6551: Arr<f64>,
    g_FF_6552: Arr<f64>,
    g_FWS_6553: Arr<f64>,
    g_PC_6554: Arr<Arr<f64>>,
    g_PUD_6558: Arr<[f64; 3]>,
    g_CV_6561: Arr<f64>,
    g_SMK_6562: Arr<f64>,
    g_SHU_6563: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "seasidesteps";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_NT_4054: Ld::ld(r), g_IX_6461: Ld::ld(r), g_PD_6462: Ld::ld(r), g_PU_6463: Ld::ld(r), g_PN_6464: Ld::ld(r), g_LB0_6466: Ld::ld(r), g_CP_6467: Ld::ld(r), g_NV_6468: Ld::ld(r), g_HT_6479: Ld::ld(r), g_ST_6483: Ld::ld(r), g_SR_6485: Ld::ld(r), g_TM_6486: Ld::ld(r), g_SM_6487: Ld::ld(r), g_TT_6488: Ld::ld(r), g_WT_6489: Ld::ld(r), g_NETY_6494: Ld::ld(r), g_NETX_6495: Ld::ld(r), g_BG_6504: Ld::ld(r), g_TE_6510: Ld::ld(r), g_LP_6513: Ld::ld(r), g_BT_6516: Ld::ld(r), g_BA_6517: Ld::ld(r), g_FE_6521: Ld::ld(r), g_RI_6527: Ld::ld(r), g_MX_6530: Ld::ld(r), g_MY_6531: Ld::ld(r), g_PL_6541: Ld::ld(r), g_LN_6544: Ld::ld(r), g_SUN9_6549: Ld::ld(r), g_MOO9_6550: Ld::ld(r), g_SEA_6551: Ld::ld(r), g_FF_6552: Ld::ld(r), g_FWS_6553: Ld::ld(r), g_PC_6554: Ld::ld(r), g_PUD_6558: Ld::ld(r), g_CV_6561: Ld::ld(r), g_SMK_6562: Ld::ld(r), g_SHU_6563: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1032(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8576: i64 = 0;
        let mut k_3_8577: i64 = 0;
        let mut k_4_8578: i64 = 0;
        let mut i_2_8579: i64 = 0;
        let mut i_3_8580: i64 = 0;
        let mut i_4_8581: i64 = 0;
        let mut p_2_8586: i64 = 0;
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
        i_2_8579 = 0;;
        'l2: while (i_2_8579 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8579 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8579 = i_2_8579 + 1;
        }
        i_3_8580 = 0;;
        'l3: while (i_3_8580 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8580 = i_3_8580 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8581 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8581 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8581 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8581; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8581, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8581, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8576 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8581; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8576) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8577 = (H_3761.geti(i_4_8581) - p_3765);;
                    k_4_8578 = (if (k_3_8577 < (-1)) { 0 } else { (if (k_3_8577 < 0) { 1 } else { (if (k_3_8577 == 0) { 2 } else { (if (k_3_8577 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8586 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8581; let t6 = self.f_sym_594((4096 + (((p_2_8586 * 5) + k_4_8578) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7430: Arr<f64> = <Arr<f64>>::u();
        c_2_7430 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7430.get(0));
        g_341 = self.f_lin_9(c_2_7430.get(1));
        b_342 = self.f_lin_9(c_2_7430.get(2));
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
        let mut l_2_7431: f64 = f64::NAN;
        let mut m_2_7432: f64 = f64::NAN;
        let mut s_2_7433: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7431 = ((l_347 * l_347) * l_347);;
        m_2_7432 = ((m_348 * m_348) * m_348);;
        s_2_7433 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7431) - (3.3077115913 * m_2_7432)) + (0.2309699292 * s_2_7433))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7431) + (2.6097574011 * m_2_7432)) - (0.3413193965 * s_2_7433))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7431) - (0.7034186147 * m_2_7432)) + (1.707614701 * s_2_7433))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), gold_: JC::new(<Arr<f64>>::u()), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), hz_: JC::new(<Arr<f64>>::u()), sq_: JC::new(<Arr<f64>>::u()), foam_: JC::new(<Arr<f64>>::u()), shq_: JC::new(<Arr<f64>>::u()), Q_: JC::new(<Arr<R<S13>>>::u()), L_: JC::new(<Arr<Arr<f64>>>::u()) }) };
    }

    fn f_R_956(&self, x0_6720: f64, y0_6721: f64, w_6722: f64, h_6723: i64, m_6724: i64) {
        let mut j_6725: f64 = f64::NAN;
        let mut i_6726: f64 = f64::NAN;
        j_6725 = m::max(0.0, y0_6721);
        'l1: while (j_6725 < m::min(64.0, (y0_6721 + (h_6723 as f64)))) {
            i_6726 = m::max(0.0, x0_6720);
            'l2: while (i_6726 < m::min(128.0, (x0_6720 + w_6722))) {
                self.g_TM_6486.r().setif(((j_6725 * 128.0) + i_6726), m_6724);;
                i_6726 = i_6726 + 1.0;
            }
            j_6725 = j_6725 + 1.0;
        }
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

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7576: f64 = f64::NAN;
        n_2_7576 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7576 - (i64f(m::floor(n_2_7576)) as f64));
    }

    fn f_town_955(&self) {
        let mut x_6713: i64 = 0;
        let mut y_6714: i64 = 0;
        let mut a_6715: i64 = 0;
        let mut i_6716: i64 = 0;
        let mut q_6717: [f64; 5] = <[f64; 5]>::u();
        let mut r_6718: bool = false;
        let mut y_2_9605: f64 = f64::NAN;
        let mut y_3_9606: i64 = 0;
        let mut y_4_9607: i64 = 0;
        let mut i_2_9608: i64 = 0;
        let mut i_3_9609: i64 = 0;
        let mut q_3_9611: [f64; 5] = <[f64; 5]>::u();
        let mut r_3_9613: f64 = f64::NAN;
        let mut a_3_9615: i64 = 0;
        let mut a_4_9616: i64 = 0;
        let mut x_3_9618: f64 = f64::NAN;
        if self.g_TM_6486.get().some() {
            return;
        }
        self.g_TM_6486.set(Ta::<u8>::new(((128 * 64) as f64)));;
        self.g_SM_6487.set(Ta::<f32>::new(((128 * 64) as f64)));;
        self.f_R_956(0.0, 33.0, 34.0, 14, 1);
        self.f_R_956(34.0, 33.0, 3.0, 13, 9);
        self.f_R_956(0.0, 31.0, 37.0, 2, 2);
        self.f_R_956(0.0, 33.0, 34.0, 1, 3);
        self.f_R_956(37.0, 20.0, 12.0, 27, 1);
        self.f_R_956(49.0, 20.0, 3.0, 27, 9);
        self.f_R_956(37.0, 18.0, 15.0, 2, 2);
        self.f_R_956(39.0, 16.0, 11.0, 2, 2);
        self.f_R_956(42.0, 14.0, 5.0, 2, 2);
        self.f_R_956(38.0, 30.0, 14.0, 1, 2);
        self.f_R_956(37.0, 31.0, 12.0, 1, 3);
        self.f_R_956(40.0, 21.0, 8.0, 9, 0);
        (Arr::<[f64; 2]>::of(vec![[40.0, 21.0], [40.0, 22.0], [41.0, 21.0], [47.0, 21.0], [47.0, 22.0], [46.0, 21.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6727: [f64; 2] = b0_;         self.g_TM_6486.r().setif(((p_6727[1] * 128.0) + p_6727[0]), 1);;
 });
        self.f_R_956(41.0, 33.0, 7.0, 6, 6);
        self.f_R_956(41.0, 33.0, 1.0, 6, 7);
        self.f_R_956(42.0, 32.0, 5.0, 1, 7);
        self.f_R_956(54.0, 38.0, 15.0, 20, 12);
        self.f_R_956(69.0, 38.0, 4.0, 20, 9);
        self.f_R_956(53.0, 36.0, 21.0, 2, 2);
        self.f_R_956(54.0, 38.0, 15.0, 1, 3);
        self.f_R_956(64.0, 32.0, 4.0, 4, 1);
        self.f_R_956(67.0, 32.0, 1.0, 4, 9);
        self.f_R_956(63.0, 31.0, 6.0, 1, 2);
        self.f_R_956(73.0, 57.0, ((128 - 73) as f64), 7, 4);
        self.f_R_956(73.0, 56.0, ((128 - 73) as f64), 1, 2);
        self.f_R_956(73.0, 58.0, ((128 - 73) as f64), 1, 5);
        (Arr::<[f64; 3]>::of(vec![[82.0, 61.0, 9.0], [97.0, 62.0, 7.0], [108.0, 60.0, 6.0], [120.0, 62.0, 8.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6728: [f64; 3] = b0_;         self.f_R_956(q_6728[0], q_6728[1], q_6728[2], 1, 5);
 });
        self.f_R_956(0.0, 47.0, 44.0, 17, 1);
        self.f_R_956(0.0, 45.0, 42.0, 2, 2);
        self.f_R_956(0.0, 47.0, 41.0, 1, 3);
        self.g_SR_6485.set(Ta::<i8>::new(64.0));;
        y_6714 = 0;;
        'l1: while (y_6714 < 64) {
            self.g_SR_6485.r().seti(y_6714, (-1));;
            y_6714 = y_6714 + 1;
        }
        i_6716 = 0;;
        'l2: while (i_6716 < 9) {
            q_6717 = self.g_ST_6483.get(i_6716);;
            y_2_9605 = q_6717[0];;
            'l3: while (y_2_9605 < m::min(64.0, ((q_6717[0] + q_6717[1]) + q_6717[2]))) {
                self.g_SR_6485.r().setif(y_2_9605, i_6716);;
                r_6718 = (y_2_9605 < (q_6717[0] + q_6717[1]));;
                a_6715 = (if (i_6716 > 3) { 1 } else { 0 });;
                self.f_R_956(38.0, y_2_9605, (q_6717[3] - 38.0), 1, 1);
                self.f_R_956(q_6717[3], y_2_9605, ((q_6717[4] - q_6717[3]) + 1.0), 1, (if r_6718 { 2 } else { 8 }));
                self.f_R_956(((q_6717[3] - 2.0) - (a_6715 as f64)), y_2_9605, ((2 + a_6715) as f64), 1, 10);
                self.f_R_956((q_6717[4] + 1.0), y_2_9605, ((2 + a_6715) as f64), 1, 10);
                y_2_9605 = y_2_9605 + 1.0;
            }
            i_6716 = i_6716 + 1;
        }
        y_3_9606 = 0;;
        'l4: while (y_3_9606 < 64) {
            x_6713 = 0;;
            'l5: while (x_6713 < 128) {
                i_2_9608 = ((y_3_9606 * 128) + x_6713);;
                a_3_9615 = self.g_TM_6486.r().geti(i_2_9608);;
                r_3_9613 = (self.f_N1_667((((x_6713 as f64) * 0.17) + ((y_3_9606 as f64) * 0.3))) * 0.5);;
                if (a_3_9615 == 2) {
                    self.g_SM_6487.r().set(i_2_9608, (0.16 + r_3_9613));;
                } else {
                    if (a_3_9615 == 10) {
                        self.g_SM_6487.r().set(i_2_9608, (0.3 + r_3_9613));;
                    } else {
                        if ((a_3_9615 == 4) || (a_3_9615 == 5)) {
                            { let t0 = self.g_SM_6487.get(); let t1 = i_2_9608; let t2 = (0.3 + (self.f_N1_667((((x_6713 as f64) * 0.07) + ((y_3_9606 as f64) * 2.7))) * 0.75)); t0.set(t1, t2); };
                        } else {
                            if ((a_3_9615 == 8) && (self.g_SR_6485.r().geti(y_3_9606) > 0)) {
                                q_3_9611 = self.g_ST_6483.get(self.g_SR_6485.r().geti(y_3_9606));;
                                if (((x_6713 as f64) < ((q_3_9611[3] + 2.0) + (self.f_hsh_84_0(y_3_9606) * 3.0))) || ((x_6713 as f64) > ((q_3_9611[4] - 2.0) - (self.f_hsh_84_0((y_3_9606 * 3)) * 3.0)))) {
                                    self.g_SM_6487.r().set(i_2_9608, (0.5 + (r_3_9613 * 0.6)));;
                                }
                            }
                        }
                    }
                }
                if ((((!(a_3_9615 != 0) && (y_3_9606 > 14)) && (self.g_TM_6486.r().geti((i_2_9608 + 128)) == 2)) && (x_6713 < 74)) && (y_3_9606 != 29)) {
                    self.g_SM_6487.r().set(i_2_9608, (0.4 + r_3_9613));;
                }
                x_6713 = x_6713 + 1;
            }
            y_3_9606 = y_3_9606 + 1;
        }
        self.g_TT_6488.set(Arr::<f64>::of(vec![]));;
        self.g_WT_6489.set(Arr::<f64>::of(vec![]));;
        i_3_9609 = 0;;
        'l6: while (i_3_9609 < (128 * 64)) {
            a_4_9616 = self.g_TM_6486.r().geti(i_3_9609);;
            if ((a_4_9616 != 0) || (self.g_SM_6487.r().get(i_3_9609) > 0.0)) {
                let _ = self.g_TT_6488.r().push((i_3_9609 as f64));
            }
            x_3_9618 = ((i_3_9609 % 128) as f64);;
            y_4_9607 = (i32f(((i_3_9609 as f64) / 128.0)) | i32i(0));;
            if ((((a_4_9616 == 9) || (a_4_9616 == 12)) || (((a_4_9616 == 1) && (x_3_9618 > 36.0)) && (y_4_9607 < 45))) && (y_4_9607 > 18)) {
                let _ = self.g_WT_6489.r().push((i_3_9609 as f64));
            }
            i_3_9609 = i_3_9609 + 1;
        }
        self.g_TT_6488.set(self.g_TT_6488.r().conv::<i32>());;
        self.g_WT_6489.set(self.g_WT_6489.r().conv::<i32>());;
    }

    fn f_start_1022(&self, k_7320: &R<S12>, c_7321: &R<S9>, on_7322: f64) -> R<S8> {
        let mut S_7323: R<S8> = <R<S8>>::u();
        let mut i_7324: i64 = 0;
        let mut v_7325: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9905: i64 = 0;
        S_7323 = { let t0 = c_7321.st_.get(); let t1 = { let t2: f64 = on_7322; let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: f64 = 99.0; let t6: f64 = 99.0; let t7: f64 = 1e-9; let t8: f64 = k_7320.el_.get(); let t9: f64 = (self.g_CV_6561.getf(on_7322) + 1e-9); let t10: f64 = (self.g_FWS_6553.getf(on_7322) + 1e-9); let t11: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]); let t12: Arr<R<S19>> = Arr::<R<S19>>::of(vec![]); let t13: f64 = self.g_SEA_6551.getf(on_7322); let t14: f64 = self.g_FF_6552.getf(on_7322); let t15: f64 = (3.0 + 1e-9); let t16: f64 = 1e-9; let t17: f64 = 60.5; let t18: f64 = -1.0; let t19: f64 = 1e-9; let t20: f64 = 75.0; let t21: f64 = 1e-9; let t22: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t23: f64 = 3.0; let t24: f64 = 1e-9; let t25: f64 = 86.0; let t26: f64 = 20.0; let t27: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0]); let t28: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0]); let t29: f64 = 1e-9; let t30: Arr<f64> = Arr::<f64>::of(vec![]); let t31: f64 = 104.5; let t32: f64 = 1e-9; let t33: f64 = 1e-9; let t34: f64 = 1e-9; let t35: f64 = (self.g_SHU_6563.getf(on_7322) + 1e-9); let t36: f64 = (self.g_SMK_6562.getf(on_7322) + 1e-9); let t37: f64 = (if (on_7322 == 8.0) { 1.0 } else { 1e-9 }); let t38: f64 = 1e-9; let t39: f64 = 5.0; let t40: f64 = 1e-9; let t41: f64 = 1e-9; let t42: f64 = 2.0; let t43: f64 = 1e-9; let t44: f64 = (self.g_FWS_6553.getf(on_7322) + 1e-9); let t45: f64 = 1e-9; let t46: f64 = 0.0; R::new(S8 { d: [Cell::new(t2), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t29), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t3), v_: JC::new(t4), I_: JC::new(t11), b_: JC::new(t12), leaf_: JC::new(t22), win_: JC::new(t27), lp_: JC::new(t28), gu_: JC::new(t30), kb_: JC::new(<Ta<u8>>::u()), sb_: JC::new(<Ta<u8>>::u()), A_: JC::new(<R<S21>>::u()), B_: JC::new(<R<S21>>::u()), N_: JC::new(<R<S21>>::u()), V_: JC::new(<Ta<f32>>::u()), M_: JC::new(<Ta<f32>>::u()), sfr_: JC::new(<R<S14>>::u()), dp_: JC::new(<Arr<R<S22>>>::u()), sp_: JC::new(<Arr<Arr<f64>>>::u()) }) }; t0.ss10_.set(t1.clone()); t1 };
        S_7323.d[28].set(0.0);;
        i_7324 = 0;;
        'l1: while (i_7324 < 12) {
            { let t50 = S_7323.w_.get(); let t51 = i_7324; let t52 = { let t47 = S_7323.v_.get(); let t48 = i_7324; let t49 = (if ((i_7324 as f64) == on_7322) { 1 } else { 0 }); t47.seti(t48, t49); t49 }; t50.seti(t51, t52); };
            i_7324 = i_7324 + 1;
        }
        S_7323.d[10].set((S_7323.w_.r().get(2) - (S_7323.w_.r().get(11) * 1.1)));;
        S_7323.d[30].set(m::max((S_7323.w_.r().get(2) * 0.34), (S_7323.w_.r().get(11) * 0.62)));;
        if !tr(self.g_FE_6521.getf(on_7322)) {
            S_7323.d[21].set(999.0);;
        }
        S_7323.d[37].set(((if (k_7320.el_.get() > 0.36) { 0 } else { (if (k_7320.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64));;
        S_7323.d[38].set(({ let t53 = { let t54 = { let t55 = { let t56 = (S_7323.d[37].get() > 0.0); if t56 { t56 } else { (on_7322 == 5.0) } }; if t55 { t55 } else { (on_7322 == 6.0) } }; if t54 { t54 } else { (on_7322 == 11.0) } }; if t53 { t53 } else { (on_7322 == 8.0) } } as i64 as f64));;
        if tr(S_7323.d[38].get()) {
            S_7323.win_.set(Arr::<f64>::of(vec![1.0, 1.0]));;
            S_7323.lp_.set(Arr::<f64>::of(vec![1.0, 1.0, 1.0, 1.0]));;
        }
        S_7323.d[20].set(((if tr(S_7323.d[37].get()) { 1 } else { 0 }) as f64));;
        i_2_9905 = 0;;
        'l2: while (i_2_9905 < 3) {
            v_7325 = self.g_BA_6517.atf(on_7322).atf(S_7323.d[37].get()).get(i_2_9905);;
            S_7323.b_.r().set(i_2_9905, R::new(S19 { x_: Cell::new(((if (!v_7325.clone().some()) { 44.0 } else { (if (v_7325.len() == 1) { v_7325.get(0) } else { (((v_7325.get(0) + v_7325.get(1)) / 2.0) + vg(&([6.0, -6.0, 0.0]), i_2_9905)) }) }) + 1e-9)), g_: Cell::new(((if (i_2_9905 == 1) { (-1) } else { 1 }) as f64)), f_: Cell::new(((if (i_2_9905 == 1) { (-1) } else { 1 }) as f64)), v_: Cell::new(1e-9), s_: Cell::new((if ((!v_7325.clone().some()) || (v_7325.len() == 1)) { 1e-9 } else { v_7325.get(3) })) }));;
            i_2_9905 = i_2_9905 + 1;
        }
        S_7323.kb_.set(Ta::<u8>::new((((128 * 31) * 3) as f64)));;
        S_7323.sb_.set(Ta::<u8>::new(((((128 - 50) * 26) * 3) as f64)));;
        return S_7323.clone();
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_go_1024(&self, n_7336: Sym, to_7337: f64, r_7338: f64, d_7339: f64, S_7327: &R<S8>, dt_7334: f64) {
        if (S_7327.d[1].get() > { let t0 = d_7339; if tr(t0) { t0 } else { 0.0 } }) {
            { let t1 = n_7336; let t2 = S_7327.dg(t1); let t3 = (t2 + self.f_clamp_2_1((to_7337 - S_7327.dg(n_7336)), ((-r_7338) * dt_7334), (r_7338 * dt_7334))); S_7327.ds(t1, t3);  };
        }
    }

    fn f_advance_1023(&self, k_7326: &R<S12>, S_7327: &R<S8>, on_7328: f64) {
        let mut i_7329: i64 = 0;
        let mut v_7330: f64 = f64::NAN;
        let mut w_7331: Ta<f64> = <Ta<f64>>::u();
        let mut e_7332: f64 = f64::NAN;
        let mut td_7333: i64 = 0;
        let mut dt_7334: f64 = f64::NAN;
        let mut i_2_9907: i64 = 0;
        let mut i_3_9908: i64 = 0;
        w_7331 = S_7327.w_.get();
        e_7332 = (1.0 - m::exp(((-k_7326.dt_.get()) * 0.5)));
        dt_7334 = k_7326.dt_.get();
        if !same(S_7327.d[0].get(), on_7328) {
            S_7327.d[0].set(on_7328);;
            S_7327.d[1].set(0.0);;
            S_7327.d[2].set(0.0);;
        }
        {  let t0 = S_7327.d[1].get(); let t1 = (t0 + dt_7334); S_7327.d[1].set(t1);  };
        {  let t2 = S_7327.d[2].get(); let t3 = (t2 + dt_7334); S_7327.d[2].set(t3);  };
        i_7329 = 0;;
        'l1: while (i_7329 < 12) {
            { let t4 = S_7327.v_.get(); let t5 = i_7329; let t6 = t4.get(t5); let t7 = (t6 + ((((if ((i_7329 as f64) == on_7328) { 1 } else { 0 }) as f64) - S_7327.v_.r().get(i_7329)) * e_7332)); t4.set(t5, t7);  };
            { let t8 = i_7329; let t9 = w_7331.get(t8); let t10 = (t9 + ((S_7327.v_.r().get(i_7329) - w_7331.get(i_7329)) * e_7332)); w_7331.set(t8, t10);  };
            i_7329 = i_7329 + 1;
        }
        {  let t11 = S_7327.d[4].get(); let t12 = (t11 + ((k_7326.el_.get() - S_7327.d[4].get()) * (1.0 - m::exp(((-dt_7334) * 0.35))))); S_7327.d[4].set(t12);  };
        k_7326.el_.set(S_7327.d[4].get());;
        td_7333 = (if (k_7326.el_.get() > (if (S_7327.d[37].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7326.el_.get() > (if (S_7327.d[37].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7333 as f64) != S_7327.d[37].get()) {
            S_7327.d[37].set((td_7333 as f64));;
            S_7327.d[2].set(0.0);;
        }
        {  let t13 = self.f_clamp_2_0(((k_7326.el_.get() - 0.12) / 0.5), 0, 1); k_7326.dw_.set(t13); };
        if (k_7326.dw_.get() > 0.996) {
            k_7326.dw_.set(1.0);;
        }
        if (k_7326.dw_.get() < 0.004) {
            k_7326.dw_.set(0.0);;
        }
        {  let t14 = (if (k_7326.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7326.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7326.nW_.set(t14); };
        if (k_7326.nW_.get() > 0.996) {
            k_7326.nW_.set(1.0);;
        }
        k_7326.uW_.set(((1.0 - k_7326.dw_.get()) - k_7326.nW_.get()));;
        k_7326.lx_.set(((((-0.72) * k_7326.dw_.get()) + (0.6 * k_7326.uW_.get())) - (0.7 * k_7326.nW_.get())));;
        k_7326.ly_.set(((((-0.7) * k_7326.dw_.get()) + (0.2 * k_7326.uW_.get())) - (0.35 * k_7326.nW_.get())));;
        {  let t15 = S_7327.d[3].get(); let t16 = (t15 + (dt_7334 * ((0.035 + (w_7331.get(2) * 0.05)) + (w_7331.get(11) * 0.05)))); S_7327.d[3].set(t16);  };
        self.f_go_1024(Sym(137), self.g_CV_6561.getf(on_7328), 0.075, (if ((on_7328 > 6.0) && (on_7328 < 10.0)) { 5.0 } else { 2.5 }), &S_7327, dt_7334);
        self.f_go_1024(Sym(138), self.g_FWS_6553.getf(on_7328), 0.09, (if ((((on_7328 == 5.0) || (on_7328 == 6.0)) || (on_7328 == 11.0)) || (on_7328 == 8.0)) { 4.5 } else { 3.0 }), &S_7327, dt_7334);
        self.f_go_1024(Sym(139), self.g_SEA_6551.getf(on_7328), 0.16, f64::NAN, &S_7327, dt_7334);
        self.f_go_1024(Sym(140), self.g_FF_6552.getf(on_7328), 0.1, f64::NAN, &S_7327, dt_7334);
        self.f_go_1024(Sym(141), self.g_SMK_6562.getf(on_7328), 0.12, 3.0, &S_7327, dt_7334);
        self.f_go_1024(Sym(142), self.g_SHU_6563.getf(on_7328), 0.45, 3.5, &S_7327, dt_7334);
        self.f_go_1024(Sym(143), ((if (on_7328 == 8.0) { 1 } else { 0 }) as f64), 0.07, 5.0, &S_7327, dt_7334);
        {  let t17 = S_7327.d[10].get(); let t18 = (t17 + (((w_7331.get(2) - (w_7331.get(11) * 1.1)) - S_7327.d[10].get()) * m::min(1.0, dt_7334))); S_7327.d[10].set(t18);  };
        {  let t19 = S_7327.d[31].get(); let t20 = (t19 + (dt_7334 * ((1.2 + (2.4 * m::abs(S_7327.d[10].get()))) + (S_7327.d[33].get() * 1.4)))); S_7327.d[31].set(t20);  };
        S_7327.d[38].set(({ let t21 = { let t22 = { let t23 = { let t24 = (td_7333 > 0); if t24 { t24 } else { (on_7328 == 5.0) } }; if t23 { t23 } else { (on_7328 == 6.0) } }; if t22 { t22 } else { (on_7328 == 11.0) } }; if t21 { t21 } else { (on_7328 == 8.0) } } as i64 as f64));;
        i_2_9907 = 0;;
        'l2: while (i_2_9907 < 4) {
            v_7330 = { let t25 = S_7327.d[38].get(); if tr(t25) { ((S_7327.d[2].get() > (3.0 + ((i_2_9907 as f64) * 2.2))) as i64 as f64) } else { t25 } };;
            { let t26 = S_7327.lp_.get(); let t27 = i_2_9907; let t28 = self.f_clamp_2_0((S_7327.lp_.r().get(i_2_9907) + (dt_7334 * (if tr(v_7330) { 0.8 } else { (if tr(S_7327.d[38].get()) { 0.0 } else { (-0.5) }) }))), 0, 1); t26.set(t27, t28); };
            i_2_9907 = i_2_9907 + 1;
        }
        i_3_9908 = 0;;
        'l3: while (i_3_9908 < 2) {
            { let t29 = S_7327.win_.get(); let t30 = i_3_9908; let t31 = self.f_clamp_2_0((S_7327.win_.r().get(i_3_9908) + (dt_7334 * (if (tr(S_7327.d[38].get()) && (S_7327.d[2].get() > ((5 + (i_3_9908 * 3)) as f64))) { 0.5 } else { (if tr(S_7327.d[38].get()) { 0.0 } else { (-0.4) }) }))), 0, 1); t29.set(t30, t31); };
            i_3_9908 = i_3_9908 + 1;
        }
        {  let t32 = self.f_clamp_2_0((S_7327.d[20].get() + (dt_7334 * (if ((td_7333 != 0) || (w_7331.get(11) > 0.5)) { (if (S_7327.d[2].get() > 8.0) { 0.4 } else { 0.0 }) } else { (-0.3) }))), 0, 1); S_7327.d[20].set(t32); };
        {  let t33 = S_7327.d[11].get(); let t34 = (t33 + (dt_7334 * 5.4)); S_7327.d[11].set(t34);  };
        if (S_7327.d[11].get() > 176.0) {
            S_7327.d[11].set(-40.0);;
        }
        if ((w_7331.get(1) < 0.02) && !tr(S_7327.d[39].get())) {
            S_7327.d[11].set(-40.0);;
        }
    }

    fn f_colours_1021(&self, k_7304: &R<S12>, w_7305: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut Q_7306: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7307: i64 = 0;
        let mut j_7308: i64 = 0;
        let mut q0_7310: f64 = f64::NAN;
        let mut q1_7311: f64 = f64::NAN;
        let mut q2_7312: f64 = f64::NAN;
        let mut a_7313: f64 = f64::NAN;
        let mut d_7314: f64 = f64::NAN;
        let mut u_7315: f64 = f64::NAN;
        let mut m_7316: f64 = f64::NAN;
        let mut A_7317: [f64; 3] = <[f64; 3]>::u();
        let mut B_7318: [f64; 3] = <[f64; 3]>::u();
        let mut D_7319: [f64; 3] = <[f64; 3]>::u();
        Q_7306 = Arr::<Arr<f64>>::of(vec![]);
        d_7314 = k_7304.dw_.get();
        u_7315 = k_7304.uW_.get();
        m_7316 = k_7304.nW_.get();
        j_7308 = 0;;
        'l1: while (j_7308 < 16) {
            q0_7310 = { let a_ = { let a_ = 1e-7; q2_7312 = a_; a_ }; q1_7311 = a_; a_ };;
            i_7307 = 0;;
            'l2: while (i_7307 < 12) {
                if ({ let a_ = w_7305.get(i_7307); a_7313 = a_; a_ } > 0.002) {
                    A_7317 = self.g_PD_6462.at(i_7307).get(j_7308);
                    B_7318 = self.g_PU_6463.at(i_7307).get(j_7308);
                    D_7319 = self.g_PN_6464.at(i_7307).get(j_7308);
                    q0_7310 = (q0_7310 + (a_7313 * (((A_7317[0] * d_7314) + (B_7318[0] * u_7315)) + (D_7319[0] * m_7316))));;
                    q1_7311 = (q1_7311 + (a_7313 * (((A_7317[1] * d_7314) + (B_7318[1] * u_7315)) + (D_7319[1] * m_7316))));;
                    q2_7312 = (q2_7312 + (a_7313 * (((A_7317[2] * d_7314) + (B_7318[2] * u_7315)) + (D_7319[2] * m_7316))));;
                }
                i_7307 = i_7307 + 1;
            }
            Q_7306.set(j_7308, Arr::<f64>::of(vec![q0_7310, q1_7311, q2_7312]));;
            j_7308 = j_7308 + 1;
        }
        return Q_7306.clone();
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
        return R::new(S21 { h_: JC::new(Ta::<f32>::new(3968.0)), d_: JC::new(Ta::<f32>::new(3968.0)), v_: JC::new(Ta::<f32>::new(3968.0)), a_: JC::new(Ta::<f32>::new(3968.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Arr<f64>>::u()), up_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN) });
    }

    fn f_cset_948(&self, S_6627: &R<S8>, k_6628: &R<S12>, J_6629: &R<S21>) {
        let mut i_6630: i64 = 0;
        let mut n_6631: i64 = 0;
        let mut dx_6632: f64 = f64::NAN;
        let mut i_2_9562: i64 = 0;
        let mut i_4_9564: i64 = 0;
        J_6629.L_.set(Ta::<f32>::new(48.0));;
        J_6629.p_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0]));;
        n_6631 = 0;;
        'l1: while (n_6631 < 12) {
            if (S_6627.w_.r().get(n_6631) > 0.002) {
                i_6630 = 0;;
                'l2: while (i_6630 < 48) {
                    { let t0 = J_6629.L_.get(); let t1 = i_6630; let t2 = t0.get(t1); let t3 = (t2 + ((self.g_LB0_6466.at(n_6631).get(i_6630) + ((if (((i32i(i_6630) & i32i(3)) != 0) || ((n_6631 > 1) && (n_6631 != 10))) { 0 } else { 9 }) as f64)) * S_6627.w_.r().get(n_6631))); t0.set(t1, t3);  };
                    i_6630 = i_6630 + 1;
                }
                i_2_9562 = 0;;
                'l3: while (i_2_9562 < 5) {
                    { let t4 = J_6629.p_.get(); let t5 = i_2_9562; let t6 = t4.get(t5); let t7 = (t6 + (vg(&self.g_CP_6467.at(n_6631), i_2_9562) * S_6627.w_.r().get(n_6631))); t4.set(t5, t7);  };
                    i_2_9562 = i_2_9562 + 1;
                }
            }
            n_6631 = n_6631 + 1;
        }
        dx_6632 = (((S_6627.w_.r().get(1) * m::sin((k_6628.t_.get() * 0.06))) * 12.0) + ((S_6627.w_.r().get(2) * m::sin((k_6628.t_.get() * 0.09))) * 14.0));;
        i_4_9564 = 0;;
        'l4: while (i_4_9564 < 48) {
            { let t8 = J_6629.L_.get(); let t9 = i_4_9564; let t10 = t8.get(t9); let t11 = (t10 + ((dx_6632 * (if (i_4_9564 < 16) { 1.0 } else { 0.6 })) + (m::sin(((k_6628.t_.get() * 0.11) + (i_4_9564 as f64))) * 0.7))); t8.set(t9, t11);  };
            { let t12 = J_6629.L_.get(); let t13 = (i_4_9564 + 1); let t14 = t12.get(t13); let t15 = (t14 + (m::sin(((k_6628.t_.get() * 0.16) + ((i_4_9564 as f64) * 1.7))) * 0.6)); t12.set(t13, t15);  };
            i_4_9564 = (i_4_9564 + 4);;
        }
        J_6629.up_.set(S_6627.d[3].get());;
        J_6629.lx_.set(k_6628.lx_.get());;
        J_6629.ly_.set(k_6628.ly_.get());;
    }

    fn f_n2_944(&self, x_6570: f64, y_6571: f64) -> f64 {
        let l_g_NV_6468 = self.g_NV_6468.sl();
        let mut i_6572: i64 = 0;
        let mut j_6573: i64 = 0;
        let mut f_6574: f64 = f64::NAN;
        let mut g_6575: f64 = f64::NAN;
        let mut a_6576: i64 = 0;
        let mut b_6577: i64 = 0;
        let mut c_6578: i64 = 0;
        let mut d_6579: i64 = 0;
        let mut p_6580: f64 = f64::NAN;
        let mut q_6581: f64 = f64::NAN;
        let mut f_2_9536: f64 = f64::NAN;
        let mut g_2_9537: f64 = f64::NAN;
        i_6572 = i64f(m::floor(x_6570));
        j_6573 = i64f(m::floor(y_6571));
        f_6574 = (x_6570 - (i_6572 as f64));
        g_6575 = (y_6571 - (j_6573 as f64));
        f_2_9536 = ((f_6574 * f_6574) * (3.0 - (2.0 * f_6574)));;
        g_2_9537 = ((g_6575 * g_6575) * (3.0 - (2.0 * g_6575)));;
        a_6576 = i32i(i32i((i32i(j_6573) & i32i(31))) << (5 & 31));
        b_6577 = i32i(i32i((i32i((j_6573 + 1)) & i32i(31))) << (5 & 31));
        c_6578 = (i32i(i_6572) & i32i(31));
        d_6579 = (i32i((i_6572 + 1)) & i32i(31));
        p_6580 = l_g_NV_6468.get((a_6576 + c_6578));
        q_6581 = l_g_NV_6468.get((b_6577 + c_6578));
        p_6580 = (p_6580 + ((l_g_NV_6468.get((a_6576 + d_6579)) - p_6580) * f_2_9536));;
        q_6581 = (q_6581 + ((l_g_NV_6468.get((b_6577 + d_6579)) - q_6581) * f_2_9536));;
        return (p_6580 + ((q_6581 - p_6580) * g_2_9537));
    }

    fn f_crow_945(&self, J_6582: &R<S21>, y_6583: f64) {
        let mut L_6584: Ta<f32> = <Ta<f32>>::u();
        let mut p_6585: Arr<f64> = <Arr<f64>>::u();
        let mut A_6586: f64 = f64::NAN;
        let mut sx_6587: f64 = f64::NAN;
        let mut x_6588: i64 = 0;
        let mut i_6589: i64 = 0;
        let mut o_6590: f64 = f64::NAN;
        let mut up_6591: f64 = f64::NAN;
        let mut H0_6592: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6593: Ta<f32> = <Ta<f32>>::u();
        let mut u_6594: f64 = f64::NAN;
        let mut wa_6595: f64 = f64::NAN;
        let mut wb_6596: f64 = f64::NAN;
        let mut wc_6597: f64 = f64::NAN;
        let mut X_6598: f64 = f64::NAN;
        let mut Y_6599: f64 = f64::NAN;
        let mut d_6600: f64 = f64::NAN;
        let mut s_6601: f64 = f64::NAN;
        let mut a_6602: f64 = f64::NAN;
        let mut b_6603: f64 = f64::NAN;
        let mut q_6604: f64 = f64::NAN;
        let mut b1_6605: f64 = f64::NAN;
        let mut b2_6606: f64 = f64::NAN;
        let mut q_2_9549: f64 = f64::NAN;
        let mut b1_2_9551: f64 = f64::NAN;
        let mut b2_2_9553: f64 = f64::NAN;
        L_6584 = J_6582.L_.get();
        p_6585 = J_6582.p_.get();
        A_6586 = p_6585.get(0);
        sx_6587 = (1.0 / p_6585.get(1));
        o_6590 = (y_6583 * 128.0);
        up_6591 = J_6582.up_.get();
        H0_6592 = J_6582.h_.get();
        D0_6593 = J_6582.d_.get();
        x_6588 = 0;;
        'l1: while (x_6588 < 128) {
            u_6594 = ((x_6588 as f64) * sx_6587);
            wa_6595 = (self.f_n2_944(((u_6594 * 0.13) + 7.0), ((y_6583 * 0.15) + (up_6591 * 0.5))) - 0.5);
            wb_6596 = (self.f_n2_944(((u_6594 * 0.13) + 50.0), (((y_6583 * 0.15) + 4.0) + (up_6591 * 0.5))) - 0.5);
            wc_6597 = (self.f_n2_944(((u_6594 * 0.38) + 19.0), ((y_6583 * 0.42) + up_6591)) - 0.5);
            X_6598 = ((x_6588 as f64) + ((((wa_6595 * 5.4) + (wc_6597 * 1.8)) * A_6586) * (if (p_6585.get(1) > 2.0) { 2.4 } else { 1.0 })));
            Y_6599 = (y_6583 + (((wb_6596 * 3.6) + (wc_6597 * 1.2)) * (0.3 + (0.7 * A_6586))));
            d_6600 = -9.0;
            s_6601 = 0.0;
            i_6589 = 0;;
            'l2: while (i_6589 < 48) {
                'c2: {
                    a_6602 = ((X_6598 - L_6584.get(i_6589)) / L_6584.get((i_6589 + 2)));
                    b_6603 = ((Y_6599 - L_6584.get((i_6589 + 1))) / L_6584.get((i_6589 + 3)));
                    q_6604 = ((a_6602 * a_6602) + (b_6603 * b_6603));
                    if (q_6604 > 2.2) {
                        break 'c2;
                    }
                    q_2_9549 = ((1.0 - m::sqrt(q_6604)) * m::min(L_6584.get((i_6589 + 2)), (L_6584.get((i_6589 + 3)) * 1.3)));;
                    if (q_2_9549 > d_6600) {
                        s_6601 = d_6600;;
                        d_6600 = q_2_9549;;
                    } else {
                        if (q_2_9549 > s_6601) {
                            s_6601 = q_2_9549;;
                        }
                    }
                }
                i_6589 = (i_6589 + 4);;
            }
            if ((s_6601 > 0.0) && (d_6600 > 0.0)) {
                d_6600 = (d_6600 + (m::min(d_6600, s_6601) * 0.25));;
            }
            if (y_6583 > p_6585.get(4)) {
                d_6600 = (d_6600 - ((y_6583 - p_6585.get(4)) * 2.0));;
            }
            b1_6605 = (self.f_n2_944((((u_6594 * 0.15) + 33.0) + (wc_6597 * 0.5)), ((y_6583 * 0.18) + (up_6591 * 0.8))) - 0.5);
            b2_6606 = (self.f_n2_944(((u_6594 * 0.34) + 2.0), ((y_6583 * 0.38) + (up_6591 * 1.2))) - 0.5);
            b1_2_9551 = m::sqrt((((b1_6605 * b1_6605) * 4.0) + 0.02));;
            b2_2_9553 = m::sqrt((((b2_6606 * b2_6606) * 4.0) + 0.03));;
            D0_6593.setf((o_6590 + (x_6588 as f64)), (d_6600 + ((((b1_2_9551 * 1.4) + (b2_2_9553 * 1.1)) - 0.9) * A_6586)));;
            H0_6592.setf((o_6590 + (x_6588 as f64)), ((m::sqrt((m::max(0.0, d_6600) * 14.0)) + ((b1_2_9551 * 4.2) * A_6586)) + ((b2_2_9553 * 1.4) * A_6586)));;
            x_6588 = x_6588 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ctone_946_0(&self, J_6607: &R<S21>, y_6608: i64) {
        let mut o_6609: i64 = 0;
        let mut x_6610: i64 = 0;
        let mut H0_6611: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6612: Ta<f32> = <Ta<f32>>::u();
        let mut p_6613: Arr<f64> = <Arr<f64>>::u();
        let mut V_6614: Ta<f32> = <Ta<f32>>::u();
        let mut M_6615: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6616: f64 = f64::NAN;
        let mut ly_6617: f64 = f64::NAN;
        let mut u_6618: i64 = 0;
        let mut dn_6619: i64 = 0;
        let mut bs_6620: f64 = f64::NAN;
        let mut j_6621: i64 = 0;
        let mut l_6622: i64 = 0;
        let mut r_6623: i64 = 0;
        let mut gx_6624: f64 = f64::NAN;
        let mut gy_6625: f64 = f64::NAN;
        let mut t_6626: f64 = f64::NAN;
        let mut t_2_9560: f64 = f64::NAN;
        o_6609 = (y_6608 * 128);
        H0_6611 = J_6607.h_.get();
        D0_6612 = J_6607.d_.get();
        p_6613 = J_6607.p_.get();
        V_6614 = J_6607.v_.get();
        M_6615 = J_6607.a_.get();
        lx_6616 = J_6607.lx_.get();
        ly_6617 = J_6607.ly_.get();
        u_6618 = (if (y_6608 > 1) { (128 * 2) } else { (y_6608 * 128) });
        dn_6619 = (if (y_6608 < (31 - 2)) { (128 * 2) } else { (((31 - 1) - y_6608) * 128) });
        bs_6620 = m::min(30.0, p_6613.get(4));
        x_6610 = 0;;
        'l1: while (x_6610 < 128) {
            j_6621 = (o_6609 + x_6610);
            l_6622 = (if (x_6610 > 1) { 2 } else { x_6610 });
            r_6623 = (if (x_6610 < (128 - 2)) { 2 } else { ((128 - 1) - x_6610) });
            gx_6624 = ((H0_6611.get((j_6621 + r_6623)) - H0_6611.get((j_6621 - l_6622))) * 0.14);
            gy_6625 = ((H0_6611.get((j_6621 + dn_6619)) - H0_6611.get((j_6621 - u_6618))) * 0.14);
            t_6626 = ((gx_6624 * (-lx_6616)) + (gy_6625 * (-ly_6617)));
            t_2_9560 = (t_6626 / m::sqrt(((1.0 + (gx_6624 * gx_6624)) + (gy_6625 * gy_6625))));;
            { let t0 = j_6621; let t1 = self.f_clamp_2_2((((0.56 + (t_2_9560 * 0.62)) + (((0.5 - ((y_6608 as f64) / bs_6620)) * p_6613.get(3)) * 0.62)) + ((((x_6610 - 76) as f64) * lx_6616) * 0.004)), 0, 0.999); V_6614.set(t0, t1); };
            { let t2 = j_6621; let t3 = self.f_clamp_2_0(((D0_6612.get(j_6621) * p_6613.get(2)) + 0.35), 0, 1); M_6615.set(t2, t3); };
            x_6610 = x_6610 + 1;
        }
    }

    fn f_ctone_946_1(&self, J_6607: &R<S21>, y_6608: f64) {
        let mut o_6609: f64 = f64::NAN;
        let mut x_6610: i64 = 0;
        let mut H0_6611: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6612: Ta<f32> = <Ta<f32>>::u();
        let mut p_6613: Arr<f64> = <Arr<f64>>::u();
        let mut V_6614: Ta<f32> = <Ta<f32>>::u();
        let mut M_6615: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6616: f64 = f64::NAN;
        let mut ly_6617: f64 = f64::NAN;
        let mut u_6618: f64 = f64::NAN;
        let mut dn_6619: f64 = f64::NAN;
        let mut bs_6620: f64 = f64::NAN;
        let mut j_6621: f64 = f64::NAN;
        let mut l_6622: i64 = 0;
        let mut r_6623: i64 = 0;
        let mut gx_6624: f64 = f64::NAN;
        let mut gy_6625: f64 = f64::NAN;
        let mut t_6626: f64 = f64::NAN;
        let mut t_2_9560: f64 = f64::NAN;
        o_6609 = (y_6608 * 128.0);
        H0_6611 = J_6607.h_.get();
        D0_6612 = J_6607.d_.get();
        p_6613 = J_6607.p_.get();
        V_6614 = J_6607.v_.get();
        M_6615 = J_6607.a_.get();
        lx_6616 = J_6607.lx_.get();
        ly_6617 = J_6607.ly_.get();
        u_6618 = (if (y_6608 > 1.0) { ((128 * 2) as f64) } else { (y_6608 * 128.0) });
        dn_6619 = (if (y_6608 < ((31 - 2) as f64)) { ((128 * 2) as f64) } else { ((((31 - 1) as f64) - y_6608) * 128.0) });
        bs_6620 = m::min(30.0, p_6613.get(4));
        x_6610 = 0;;
        'l1: while (x_6610 < 128) {
            j_6621 = (o_6609 + (x_6610 as f64));
            l_6622 = (if (x_6610 > 1) { 2 } else { x_6610 });
            r_6623 = (if (x_6610 < (128 - 2)) { 2 } else { ((128 - 1) - x_6610) });
            gx_6624 = ((H0_6611.getf((j_6621 + (r_6623 as f64))) - H0_6611.getf((j_6621 - (l_6622 as f64)))) * 0.14);
            gy_6625 = ((H0_6611.getf((j_6621 + dn_6619)) - H0_6611.getf((j_6621 - u_6618))) * 0.14);
            t_6626 = ((gx_6624 * (-lx_6616)) + (gy_6625 * (-ly_6617)));
            t_2_9560 = (t_6626 / m::sqrt(((1.0 + (gx_6624 * gx_6624)) + (gy_6625 * gy_6625))));;
            { let t0 = j_6621; let t1 = self.f_clamp_2_2((((0.56 + (t_2_9560 * 0.62)) + (((0.5 - (y_6608 / bs_6620)) * p_6613.get(3)) * 0.62)) + ((((x_6610 - 76) as f64) * lx_6616) * 0.004)), 0, 0.999); V_6614.setf(t0, t1); };
            { let t2 = j_6621; let t3 = self.f_clamp_2_0(((D0_6612.getf(j_6621) * p_6613.get(2)) + 0.35), 0, 1); M_6615.setf(t2, t3); };
            x_6610 = x_6610 + 1;
        }
    }

    fn f_cfield_949(&self, S_6633: &R<S8>, k_6634: &R<S12>) {
        let mut y_6635: i64 = 0;
        let mut m_6636: f64 = f64::NAN;
        let mut a_6637: R<S21> = <R<S21>>::u();
        let mut y_2_9565: i64 = 0;
        m_6636 = (if (S_6633.d[1].get() < 4.5) { 4.0 } else { (if (S_6633.d[1].get() < 9.0) { 3.0 } else { (if (S_6633.d[1].get() < 22.0) { 2.0 } else { 1.2 }) }) });
        if !S_6633.A_.get().some() {
            {  let t0 = self.f_cinit_947(); S_6633.A_.set(t0); };
            {  let t1 = self.f_cinit_947(); S_6633.B_.set(t1); };
            {  let t2 = self.f_cinit_947(); S_6633.N_.set(t2); };
            S_6633.V_.set(Ta::<f32>::new(3968.0));;
            S_6633.M_.set(Ta::<f32>::new(3968.0));;
            (Arr::<R<S21>>::of(vec![S_6633.A_.get(), S_6633.B_.get()])).for_each(|b0_: R<S21>, b1_: i64| { let mut J_6638: R<S21> = b0_; let mut i_6639: i64 = b1_;         if (i_6639 != 0) {
            {  let t3 = S_6633.d[3].get(); let t4 = (t3 + 0.04); S_6633.d[3].set(t4);  };
        }
        self.f_cset_948(&S_6633, &k_6634, &J_6638);
        y_6635 = 0;;
        'l1: while (y_6635 < 31) {
            self.f_crow_945(&J_6638, (y_6635 as f64));
            y_6635 = y_6635 + 1;
        }
        y_2_9565 = 0;;
        'l2: while (y_2_9565 < 31) {
            self.f_ctone_946_0(&J_6638, y_2_9565);
            y_2_9565 = y_2_9565 + 1;
        }
 });
            self.f_cset_948(&S_6633, &k_6634, &S_6633.N_.get());
            S_6633.d[40].set(0.0);;
            S_6633.d[41].set(0.0);;
        }
        {  let t5 = S_6633.d[41].get(); let t6 = (t5 + m_6636); S_6633.d[41].set(t6);  };
        'l3: while ((S_6633.d[40].get() < S_6633.d[41].get()) && (S_6633.d[40].get() < ((31 + 1) as f64))) {
            if (S_6633.d[40].get() < 31.0) {
                self.f_crow_945(&S_6633.N_.get(), S_6633.d[40].get());
            }
            if (S_6633.d[40].get() > 1.0) {
                self.f_ctone_946_1(&S_6633.N_.get(), (S_6633.d[40].get() - 2.0));
            }
            if (S_6633.d[40].get() == 31.0) {
                self.f_ctone_946_0(&S_6633.N_.get(), (31 - 1));
            }
            {  let t7 = S_6633.d[40].get(); let n_ = t7 + 1.0; S_6633.d[40].set(n_);  };
        }
        if (S_6633.d[41].get() >= ((31 + 3) as f64)) {
            a_6637 = S_6633.A_.get();
            S_6633.A_.set(S_6633.B_.get());;
            S_6633.B_.set(S_6633.N_.get());;
            S_6633.N_.set(a_6637.clone());;
            S_6633.d[40].set(0.0);;
            S_6633.d[41].set(0.0);;
            self.f_cset_948(&S_6633, &k_6634, &S_6633.N_.get());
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

    fn f_make_595(&self, c_3777: &R<S23>) -> R<S14> {
        let mut f_3778: R<S14> = <R<S14>>::u();
        f_3778 = R::new(S14 { m_: JC::new(<R<S24>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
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
        let mut i_2_8589: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8589 = (K_3783 - 1);;
        'l2: while (i_2_8589 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8589) * ((i_2_8589 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8589);;
            o_3795.set(i_2_8589, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8589 = i_2_8589 - 1;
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
        let mut j_2_8573: i64 = 0;
        let mut f_2_8574: f64 = f64::NAN;
        let mut g_2_8575: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8574 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8575 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8573 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8574)) + (l_g_NZ_3703.get((a_3745 + j_2_8573)) * f_2_8574)) * (1.0 - g_2_8575)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8574)) + (l_g_NZ_3703.get((b_3746 + j_2_8573)) * f_2_8574)) * g_2_8575));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S14>) {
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
        let mut m_3824: R<S24> = <R<S24>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8592: i64 = 0;
        let mut y_3_8593: i64 = 0;
        let mut y_4_8594: i64 = 0;
        let mut y_5_8595: i64 = 0;
        let mut y_6_8596: i64 = 0;
        let mut x_3_8598: i64 = 0;
        let mut x_4_8599: i64 = 0;
        let mut x_5_8600: i64 = 0;
        let mut d_3_8602: f64 = f64::NAN;
        let mut c_3_8604: i64 = 0;
        let mut c_4_8605: i64 = 0;
        let mut c_5_8606: i64 = 0;
        let mut b_3_8608: f64 = f64::NAN;
        let mut a_3_8610: f64 = f64::NAN;
        let mut a_4_8611: f64 = f64::NAN;
        let mut i_3_8613: i64 = 0;
        let mut i_4_8614: i64 = 0;
        let mut i_5_8615: i64 = 0;
        let mut p_3_8617: i64 = 0;
        let mut p_4_8618: f64 = f64::NAN;
        let mut j_3_8620: i64 = 0;
        let mut j_4_8621: i64 = 0;
        let mut q_3_8623: i64 = 0;
        let mut q_4_8624: f64 = f64::NAN;
        let mut g_3_8626: i64 = 0;
        let mut g_4_8627: f64 = f64::NAN;
        let mut g_5_8628: f64 = f64::NAN;
        let mut g_6_8629: f64 = f64::NAN;
        let mut g_7_8630: f64 = f64::NAN;
        let mut g_8_8631: f64 = f64::NAN;
        let mut e_3_8633: f64 = f64::NAN;
        let mut e_4_8634: R<S25> = <R<S25>>::u();
        let mut hi_3_8637: f64 = f64::NAN;
        let mut lo_3_8639: f64 = f64::NAN;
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
                g_3_8626 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8626, (a_3813 / d_3816));;
                    H_3822.set(g_3_8626, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8626, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8633 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8633 > 1.01) {
            i_3_8613 = 0;;
            'l5: while (i_3_8613 < A_3821.len()) {
                { let t0 = i_3_8613; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8613) - 0.45) * e_3_8633)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8613; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8613) - 0.4) * e_3_8633)), 0, 1); U_3823.set(t2, t3); };
                i_3_8613 = i_3_8613 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S24 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S25>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8598 = 0;;
        'l6: while (x_3_8598 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8598; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8598; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8592 = 0;;
            'l7: while (y_2_8592 < h_3806) {
                if (A_3821.get(((((y_2_8592 + 1) * s_3807) + x_3_8598) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8598) < 0) {
                        m_3824.ty_.r().seti(x_3_8598, y_2_8592);;
                    }
                    m_3824.by_.r().seti(x_3_8598, y_2_8592);;
                }
                y_2_8592 = y_2_8592 + 1;
            }
            x_3_8598 = x_3_8598 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S25>>::of(vec![]));;
        i_4_8614 = 0;;
        'l8: while (i_4_8614 < 2) {
            c_3_8604 = 0;; y_3_8593 = 1;;
            'l9: while (y_3_8593 <= h_3806) {
                if (A_3821.get(((y_3_8593 * s_3807) + (if (i_4_8614 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8604 = c_3_8604 + 1;
                }
                y_3_8593 = y_3_8593 + 1;
            }
            q_3_8623 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8614; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8604 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8604 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8634 = R::new(S25 { p_: JC::new(Ta::<i32>::new(((q_3_8623 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8623 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8623 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8623 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8634.clone());
            d_3_8602 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8614 * 40) as f64));;
            x_4_8599 = 0;;
            'l10: while (x_4_8599 < q_3_8623) {
                u_3802 = (((x_4_8599 as f64) + 0.5) / (q_3_8623 as f64));;
                j_3_8620 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8599 as f64) * 1.35)))));;
                if (i_4_8614 != 0) {
                    j_3_8620 = ((w_3805 - 1) - j_3_8620);;
                }
                g_4_8627 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8610 = self.f_cl_590_1((m::pow(g_4_8627, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8599 as f64) * 0.17) / sx_3803) + d_3_8602), 3.0) * 2.0) + self.f_nz_591(((((x_4_8599 as f64) * 0.45) / sx_3803) + d_3_8602), 9.0))))), 0.05, 1);;
                a_4_8611 = (1.0 - ((1.0 - a_3_8610) * m::min(1.0, ((x_4_8599 as f64) / 3.0))));;
                b_3_8608 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8599 as f64) * 0.09) / sx_3803) + d_3_8602), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8594 = (h_3806 - 1);;
                'l11: while (y_4_8594 >= 0) {
                    if (A_3821.get(((((y_4_8594 + 1) * s_3807) + j_3_8620) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8594 as f64);;
                        }
                        lo_3826 = (y_4_8594 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8594 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8594 = y_4_8594 - 1;
                }
                if ((x_4_8599 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8599 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8634.m_.r().set(x_4_8599, (0.85 * m::min(1.0, (((x_4_8599 + 1) as f64) / 4.0))));;
                y_5_8595 = 0;;
                'l12: while (y_5_8595 < h_3806) {
                    'c12: {
                        g_5_8628 = (b_3_8608 + ((((y_5_8595 as f64) + 0.5) - b_3_8608) / (if ((y_5_8595 as f64) < b_3_8608) { a_4_8611 } else { (0.2 + (0.8 * a_4_8611)) })));;
                        p_3_8617 = i64f(m::floor(g_5_8628));;
                        if (((p_3_8617 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8617 > (-5))) {
                            p_3_8617 = 0;;
                        }
                        c_4_8605 = ((y_5_8595 * q_3_8623) + x_4_8599);;
                        if ((p_3_8617 < 0) || (p_3_8617 >= h_3806)) {
                            e_4_8634.k_.r().seti(c_4_8605, 0);;
                            break 'c12;
                        }
                        e_4_8634.p_.r().seti(c_4_8605, ((p_3_8617 * w_3805) + j_3_8620));;
                        g_6_8629 = ((0.5 + (self.f_nz_591((((((x_4_8599 as f64) * 0.1) / sx_3803) + ((y_5_8595 as f64) * 0.05)) + d_3_8602), ((((y_5_8595 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8599 as f64) * 0.31) / sx_3803) + d_3_8602), ((((y_5_8595 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8634.k_.get(); let t15 = c_4_8605; let t16 = self.f_cl_590_0((((g_6_8629 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8617 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8634.k_.get(); let t18 = c_4_8605; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8599 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8630 = self.f_cl_590_0((((p_3_8617 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8634.v_.get(); let t22 = c_4_8605; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8630)) + (0.4 * self.f_nz_591(((((x_4_8599 as f64) * 0.13) / sx_3803) + d_3_8602), ((((y_5_8595 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8614 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8595 = y_5_8595 + 1;
                }
                x_4_8599 = x_4_8599 + 1;
            }
            i_4_8614 = i_4_8614 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8615 = 0;;
        'l13: while (i_5_8615 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8615)) {
                y_6_8596 = 0;;
                'l14: while (y_6_8596 < h_3806) {
                    'c14: {
                        x_5_8600 = 0;;
                        'l15: while ((x_5_8600 < w_3805) && (A_3821.get((((y_6_8596 + 1) * s_3807) + (if (i_5_8615 != 0) { (w_3805 - x_5_8600) } else { (x_5_8600 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8596 * w_3805) + (if (i_5_8615 != 0) { ((w_3805 - 1) - x_5_8600) } else { x_5_8600 })), 1);;
                            x_5_8600 = x_5_8600 + 1;
                        }
                        if (x_5_8600 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8621 = 0;;
                        'l16: while ((j_4_8621 < 26) && ((x_5_8600 + j_4_8621) < w_3805)) {
                            c_5_8606 = (if (i_5_8615 != 0) { (((w_3805 - 1) - x_5_8600) - j_4_8621) } else { (x_5_8600 + j_4_8621) });;
                            g_8_8631 = ((0.45 + (self.f_nz_591(((((c_5_8606 as f64) * 0.09) / sx_3803) + ((i_5_8615 * 40) as f64)), ((((y_6_8596 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8606 as f64) * 0.3) / sx_3803), ((((y_6_8596 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8596 * w_3805) + c_5_8606); let t26 = m::max(m_3824.F_.r().get(((y_6_8596 * w_3805) + c_5_8606)), (1.0 - self.f_cl_590_0((((j_4_8621 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8631, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8596 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8606 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8596 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8621 = j_4_8621 + 1;
                        }
                    }
                    y_6_8596 = y_6_8596 + 1;
                }
            }
            i_5_8615 = i_5_8615 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8618 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8624 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8618) + (((v3_3801 - 0.5) * q_4_8624) * 0.4)));;
        lo_3_8639 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8637 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8639 = { let a_ = f_3796.rest_.get(); hi_3_8637 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8639, hi_3_8637))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S14>, w_3831: f64, t_3832: f64) -> R<S14> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S24> = <R<S24>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8640: f64 = f64::NAN;
        let mut p_2_8641: i64 = 0;
        let mut p_3_8642: f64 = f64::NAN;
        let mut p_4_8643: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8644: i64 = 0;
        let mut a_3_8645: f64 = f64::NAN;
        let mut u_2_8646: f64 = f64::NAN;
        let mut u_3_8647: f64 = f64::NAN;
        let mut u_4_8648: f64 = f64::NAN;
        let mut i_3_8650: i64 = 0;
        let mut k_3_8652: f64 = f64::NAN;
        let mut k_4_8653: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8640 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8640 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8640) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8640);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8640);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8640 < 0.004)) {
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
        if ((w_2_8640 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8640 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8644 = 0;;
            'l1: while (a_2_8644 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8644 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8641 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8641 > 0) && ((p_2_8641 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8641) - m_3838.ty_.r().geti(p_2_8641)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8644 = a_2_8644 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8642 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8642) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8642) as f64)) + (((m_3838.by_.r().getif(p_3_8642) - m_3838.ty_.r().getif(p_3_8642)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8645 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8643 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8643 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8650 = 0;;
            'l2: while (i_3_8650 < p_4_8643.len()) {
                'c2: {
                    u_2_8646 = (f_3830.ub_.get() - p_4_8643.at(i_3_8650)[0]);;
                    if (u_2_8646 < 0.0) {
                        break 'c2;
                    }
                    u_3_8647 = ((if (u_2_8646 < 0.07) { (u_2_8646 / 0.07) } else { m::exp(((-(u_2_8646 - 0.07)) * 4.2)) }) * p_4_8643.at(i_3_8650)[1]);;
                    if (u_3_8647 >= a_3_8645) {
                        a_3_8645 = u_3_8647;;
                        {  let t16 = ((if (((i_3_8650 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8650) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8650 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8650 = i_3_8650 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8648 = ((f_3830.ub_.get() - p_4_8643.at(1)[0]) - 0.03);;
                k_3_8652 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8648 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8648 < k_3_8652) { 1.0 } else { m::exp(((-(u_4_8648 - k_3_8652)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8653 = (self.f_cl_590_0(((w_2_8640 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8645 < 0.02) { 1e-9 } else { (a_3_8645 * k_4_8653) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8653)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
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

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7435: i64 = 0;
        let mut y_2_7436: i64 = 0;
        let mut c_2_7437: Arr<f64> = <Arr<f64>>::u();
        x_2_7435 = x_367;;
        y_2_7436 = y_368;;
        if (((((x_2_7435 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7435 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7436 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7436 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7437 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7436 * 128) + x_2_7435) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7437.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7437.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7437.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7437.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7437.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7437.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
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

    fn f_halo_952(&self, cx_6668: f64, cy_6669: f64, r_6670: f64, q_6671: &Arr<f64>, a_6672: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6668 = cx_6668;
        let mut cy_6669 = cy_6669;
        let mut a_6672 = a_6672;
        let mut n_6673: f64 = f64::NAN;
        let mut T_6674: Ta<f32> = <Ta<f32>>::u();
        let mut i_6675: i64 = 0;
        let mut j_6676: i64 = 0;
        let mut v_6677: i64 = 0;
        let mut p_6678: f64 = f64::NAN;
        let mut x0_6679: f64 = f64::NAN;
        let mut x1_6680: f64 = f64::NAN;
        let mut y1_6681: f64 = f64::NAN;
        let mut q0_6682: f64 = f64::NAN;
        let mut q1_6683: f64 = f64::NAN;
        let mut q2_6684: f64 = f64::NAN;
        let mut o_6685: f64 = f64::NAN;
        let mut q_2_9583: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9585: f64 = f64::NAN;
        let mut i_3_9587: f64 = f64::NAN;
        let mut v_2_9588: f64 = f64::NAN;
        let mut v_4_9590: f64 = f64::NAN;
        n_6673 = (r_6670 + 1.0);
        T_6674 = self.g_HT_6479.get(r_6670);
        if !T_6674.clone().some() {
            T_6674 = { let t0 = r_6670; let t1 = Ta::<f32>::new((n_6673 * n_6673)); self.g_HT_6479.set(t0, t1.clone()); t1 };;
            j_6676 = 0;;
            'l1: while ((j_6676 as f64) < n_6673) {
                i_6675 = 0;;
                'l2: while ((i_6675 as f64) < n_6673) {
                    'c2: {
                        v_6677 = ((i_6675 * i_6675) + (j_6676 * j_6676));;
                        if ((v_6677 as f64) >= (r_6670 * r_6670)) {
                            break 'c2;
                        }
                        v_2_9588 = (1.0 - (m::sqrt((v_6677 as f64)) / r_6670));;
                        T_6674.setf((((j_6676 as f64) * n_6673) + (i_6675 as f64)), (((v_2_9588 * (0.5 + (0.5 * v_2_9588))) * 1.5) / 255.0));;
                    }
                    i_6675 = i_6675 + 1;
                }
                j_6676 = j_6676 + 1;
            }
        }
        q_2_9583 = self.f_C_1(&q_6671);;
        if (a_6672 > 0.6) {
            a_6672 = 0.6;;
        }
        cx_6668 = ((i32f(cx_6668) | i32i(0)) as f64);;
        cy_6669 = ((i32f(cy_6669) | i32i(0)) as f64);;
        q0_6682 = (q_2_9583.get(0) * a_6672);
        q1_6683 = (q_2_9583.get(1) * a_6672);
        q2_6684 = (q_2_9583.get(2) * a_6672);
        x0_6679 = m::max((-r_6670), (-cx_6668));;
        x1_6680 = m::min(r_6670, (((128 - 1) as f64) - cx_6668));;
        y1_6681 = m::min(r_6670, (((64 - 1) as f64) - cy_6669));;
        j_3_9585 = m::max((-r_6670), (-cy_6669));;
        'l3: while (j_3_9585 <= y1_6681) {
            o_6685 = ((if (j_3_9585 < 0.0) { (-j_3_9585) } else { j_3_9585 }) * n_6673);
            p_6678 = (((((cy_6669 + j_3_9585) * 128.0) + cx_6668) + x0_6679) * 3.0);;
            i_3_9587 = x0_6679;;
            'l4: while (i_3_9587 <= x1_6680) {
                'c4: {
                    v_4_9590 = T_6674.getf((o_6685 + (if (i_3_9587 < 0.0) { (-i_3_9587) } else { i_3_9587 })));;
                    if (v_4_9590 == 0.0) {
                        break 'c4;
                    }
                    { let t2 = p_6678; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((((255 - l_g_fb_5.getif(p_6678)) as f64) * q0_6682) * v_4_9590)); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (p_6678 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((((255 - l_g_fb_5.getif((p_6678 + 1.0))) as f64) * q1_6683) * v_4_9590)); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (p_6678 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((((255 - l_g_fb_5.getif((p_6678 + 2.0))) as f64) * q2_6684) * v_4_9590)); l_g_fb_5.setf(t8, t10);  };
                }
                i_3_9587 = i_3_9587 + 1.0; p_6678 = (p_6678 + 3.0);;
            }
            j_3_9585 = j_3_9585 + 1.0;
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

    fn f_disc_620(&self, cx_4166: i64, cy_4167: i64, r_4168: i64, q_4169: &Arr<f64>, a_4170: f64) {
        let mut rr_4171: f64 = f64::NAN;
        let mut i_4172: i64 = 0;
        let mut j_4173: i64 = 0;
        let mut q_2_8762: Arr<f64> = <Arr<f64>>::u();
        rr_4171 = (((r_4168 * r_4168) as f64) + ((r_4168 as f64) * 0.6));
        q_2_8762 = self.f_C_1(&q_4169);;
        j_4173 = (-r_4168);;
        'l1: while (j_4173 <= r_4168) {
            i_4172 = (-r_4168);;
            'l2: while (i_4172 <= r_4168) {
                if ((((i_4172 * i_4172) + (j_4173 * j_4173)) as f64) <= rr_4171) {
                    self.f_px_616_0((cx_4166 + i_4172), (cy_4167 + j_4173), &q_2_8762, a_4170);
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
        let mut q_2_8760: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8760 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8760, a_4149);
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

    fn f_cshade_951(&self, S_6640: &R<S8>, R_6641: &Arr<Arr<f64>>, lf_6642: f64, am_6643: i64, g_6644: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6645: f64 = f64::NAN;
        let mut a_6646: R<S21> = <R<S21>>::u();
        let mut b_6647: R<S21> = <R<S21>>::u();
        let mut av_6648: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6649: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6650: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6651: Ta<f32> = <Ta<f32>>::u();
        let mut i_6652: i64 = 0;
        let mut j_6653: i64 = 0;
        let mut v_6654: f64 = f64::NAN;
        let mut z_6655: f64 = f64::NAN;
        let mut q_6656: Arr<f64> = <Arr<f64>>::u();
        let mut h_6657: f64 = f64::NAN;
        let mut x_6658: i64 = 0;
        let mut y_6659: i64 = 0;
        let mut dx_6660: f64 = f64::NAN;
        let mut dy_6661: f64 = f64::NAN;
        let mut a0_6662: f64 = f64::NAN;
        let mut a1_6663: f64 = f64::NAN;
        let mut a2_6664: f64 = f64::NAN;
        let mut fl_6665: bool = false;
        let mut lx_6666: f64 = f64::NAN;
        let mut ly_6667: f64 = f64::NAN;
        let mut dx_2_9576: f64 = f64::NAN;
        let mut dx_3_9577: f64 = f64::NAN;
        let mut dy_2_9579: f64 = f64::NAN;
        let mut h_2_9581: f64 = f64::NAN;
        f_6645 = m::min(1.0, (S_6640.d[41].get() / ((31 + 3) as f64)));
        a_6646 = S_6640.A_.get();
        b_6647 = S_6640.B_.get();
        av_6648 = a_6646.v_.get();
        bv_6649 = b_6647.v_.get();
        aa_6650 = a_6646.a_.get();
        ba_6651 = b_6647.a_.get();
        j_6653 = 0;
        fl_6665 = ((lf_6642 + (am_6643 as f64)) > 0.01);
        lx_6666 = S_6640.d[18].get();
        ly_6667 = S_6640.d[19].get();
        i_6652 = 0;;
        'l1: while (i_6652 < 3968) {
            'c1: {
                v_6654 = (aa_6650.get(i_6652) + ((ba_6651.get(i_6652) - aa_6650.get(i_6652)) * f_6645));;
                if (v_6654 < 0.03) {
                    break 'c1;
                }
                z_6655 = (av_6648.get(i_6652) + ((bv_6649.get(i_6652) - av_6648.get(i_6652)) * f_6645));;
                q_6656 = R_6641.get((i32f((z_6655 * 16.0)) | i32i(0)));;
                a0_6662 = q_6656.get(0);;
                a1_6663 = q_6656.get(1);;
                a2_6664 = q_6656.get(2);;
                if fl_6665 {
                    x_6658 = (i32i(i_6652) & i32i(127));;
                    y_6659 = (i32i(i_6652) >> (7 & 31));;
                    dx_6660 = ((x_6658 as f64) - lx_6666);;
                    dy_6661 = ((y_6659 as f64) - ly_6667);;
                    h_6657 = (1.0 - (((dx_6660 * dx_6660) + ((dy_6661 * dy_6661) * 1.6)) / 620.0));;
                    h_2_9581 = (if (h_6657 > 0.0) { (((h_6657 * h_6657) * lf_6642) * (0.4 + (0.95 * z_6655))) } else { 0.0 });;
                    dx_2_9576 = (((x_6658 - 86) as f64) / 15.0);;
                    dy_2_9579 = (((y_6659 - 22) as f64) / 9.0);;
                    dx_3_9577 = ((1.0 - (dx_2_9576 * dx_2_9576)) - (dy_2_9579 * dy_2_9579));;
                    if (dx_3_9577 > 0.0) {
                        h_2_9581 = (h_2_9581 + ((am_6643 as f64) * dx_3_9577));;
                    }
                    if (h_2_9581 > 0.94) {
                        h_2_9581 = 0.94;;
                    }
                    a0_6662 = (a0_6662 + ((g_6644.get(0) - a0_6662) * h_2_9581));;
                    a1_6663 = (a1_6663 + ((g_6644.get(1) - a1_6663) * h_2_9581));;
                    a2_6664 = (a2_6664 + ((g_6644.get(2) - a2_6664) * h_2_9581));;
                }
                { let t0 = j_6653; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6662 - (l_g_fb_5.geti(j_6653) as f64)) * v_6654)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6653 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6663 - (l_g_fb_5.geti((j_6653 + 1)) as f64)) * v_6654)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6653 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6664 - (l_g_fb_5.geti((j_6653 + 2)) as f64)) * v_6654)); l_g_fb_5.set(t6, t8);  };
            }
            i_6652 = i_6652 + 1; j_6653 = (j_6653 + 3);;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S14>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8670: f64 = f64::NAN;
        let mut u_4_8672: f64 = f64::NAN;
        let mut n_2_8674: i64 = 0;
        let mut n_3_8675: i64 = 0;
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
                n_2_8674 = 0;;
                'l3: while (n_2_8674 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8674), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8674) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8674) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8674) * hw_3877[2])));;
                    n_2_8674 = n_2_8674 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8670 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8670)) + (self.f_lum_601(&b_3886) * u_2_8670)));;
                    n_3_8675 = 0;;
                    'l4: while (n_3_8675 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8675) * (1.0 - u_2_8670)) + (b_3886.get(n_3_8675) * u_2_8670)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8675); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8675))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8675 = n_3_8675 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8672 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8672)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8672)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8672)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S14>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S24> = <R<S24>>::u();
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
        let mut q_2_8657: f64 = f64::NAN;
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
                    q_2_8657 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8657) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8657 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8657 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8657 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8657) * a_3862) + (H_3849.getf((q_2_8657 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8657 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8657 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8657) * a_3862) + (U_3850.getf((q_2_8657 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8657 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8657 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S14>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S14>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S24> = <R<S24>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S14>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S14>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S24> = <R<S24>>::u();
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
        let mut lean_2_8693: f64 = f64::NAN;
        let mut run_2_8694: i64 = 0;
        let mut x_3_8696: i64 = 0;
        let mut k_3_8698: i64 = 0;
        let mut k_4_8699: f64 = f64::NAN;
        let mut k_5_8700: i64 = 0;
        let mut k_6_8701: i64 = 0;
        let mut k_7_8702: i64 = 0;
        let mut y0_3_8704: f64 = f64::NAN;
        let mut g_3_8706: f64 = f64::NAN;
        let mut n_3_8708: f64 = f64::NAN;
        let mut y_3_8711: f64 = f64::NAN;
        let mut y_4_8712: i64 = 0;
        let mut v_3_8714: f64 = f64::NAN;
        let mut v_4_8715: f64 = f64::NAN;
        let mut xx_2_8716: f64 = f64::NAN;
        let mut d_2_8717: i64 = 0;
        let mut i_3_8719: i64 = 0;
        let mut bn_3_8721: i64 = 0;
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
        x_3_8696 = best_3939;;
        k_3_8698 = (x_3_8696 - X_3915);;
        y0_3_8704 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8698) as f64));;
        g_3_8706 = self.f_gnd_603_0(&f_3914, x_3_8696);;
        f_3914.bx_.set((x_3_8696 as f64));;
        f_3914.by_.set(y0_3_8704);;
        n_3_8708 = (g_3_8706 - y0_3_8704);;
        lean_2_8693 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8714 = 0.0;;
        run_2_8694 = 0;;
        xx_3941 = (x_3_8696 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8711 = (y0_3_8704 - 3.0);;
        'l3: while (y_3_8711 < g_3_8706) {
            if ({ let o_ = run_2_8694; run_2_8694 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8696 as f64))) > (3.0 + (n_3_8708 * 0.2))) { (if (xx_3941 > (x_3_8696 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8699 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8714 = (((d_3928 as f64) * (if (k_4_8699 < 0.3) { 0.2 } else { (if (k_4_8699 < 0.65) { 0.5 } else { (if (k_4_8699 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8693);;
                run_2_8694 = (if ((v_3_8714 * v_3_8714) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8714), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8700 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8711, (if (y_3_8711 < y0_3_8704) { (0.35 + (0.2 * ((y_3_8711 - y0_3_8704) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8700 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8700 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8700) {
                    self.f_put_606(bn_3932, y_3_8711, (if (y_3_8711 < y0_3_8704) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8700 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8711, v_3_8714]);
            y_3_8711 = y_3_8711 + 1.0;
        }
        bn_3_8721 = (if (n_3_8708 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8719 = 0;;
        'l5: while (i_3_8719 < bn_3_8721) {
            'c5: {
                k_6_8701 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8719 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8721 as f64))) * n_3_8708))));;
                if (k_6_8701 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8701)[0];;
                by_3934 = S_3937.at(k_6_8701)[1];;
                d_2_8717 = (if ((i_3_8719 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8717 = (-d_2_8717);;
                }
                len_3935 = m::min(((g_3_8706 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8708)))) as f64));;
                v_4_8715 = ((d_2_8717 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8716 = (bx_3933 + (d_2_8717 as f64));;
                y_4_8712 = 1;;
                'l6: while ((y_4_8712 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8716)), (by_3934 + (y_4_8712 as f64)), (0.72 - ((0.5 * (y_4_8712 as f64)) / len_3935)), &f_3914);
                    k_7_8702 = i64f(m::round(xx_2_8716));;
                    xx_2_8716 = (xx_2_8716 + (v_4_8715 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8716)) - k_7_8702)).abs() > 1) && ((y_4_8712 as f64) < len_3935)) {
                        self.f_put_606((k_7_8702 + d_2_8717), (by_3934 + (y_4_8712 as f64)), (0.66 - ((0.5 * (y_4_8712 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8712 = y_4_8712 + 1;
                }
            }
            i_3_8719 = i_3_8719 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S14>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7418: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7418 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7418; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7418) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7418 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7418 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7418 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7418 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S14>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8729: f64 = f64::NAN;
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
                    q_2_8729 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8729)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8729)), (hb_3965 + ((246.0 - hb_3965) * q_2_8729)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S14>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S24> = <R<S24>>::u();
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
        let mut E_4005: R<S25> = <R<S25>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8731: f64 = f64::NAN;
        let mut R_2_8732: f64 = f64::NAN;
        let mut x_3_8735: f64 = f64::NAN;
        let mut x_4_8736: f64 = f64::NAN;
        let mut v_3_8738: f64 = f64::NAN;
        let mut v_4_8739: f64 = f64::NAN;
        let mut v_5_8740: f64 = f64::NAN;
        let mut v_6_8741: f64 = f64::NAN;
        let mut v_7_8742: f64 = f64::NAN;
        let mut v_8_8743: f64 = f64::NAN;
        let mut y_3_8745: f64 = f64::NAN;
        let mut y_4_8746: f64 = f64::NAN;
        let mut E_2_8748: R<S25> = <R<S25>>::u();
        let mut q_2_8749: f64 = f64::NAN;
        let mut p_3_8751: f64 = f64::NAN;
        let mut j_3_8754: f64 = f64::NAN;
        let mut i_3_8758: f64 = f64::NAN;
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
            R_2_8732 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8738 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8732);;
                if (v_3_8738 > 0.0) {
                    v_3_8738 = (v_3_8738 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8738) * v_3_8738)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8745 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8745 < h_3985) && ((y_3_8745 + Y_3987) < f_3974.y1_.get())) && ((y_3_8745 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8745 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8735 = xa_4000;;
            'l4: while (x_3_8735 < xb_4001) {
                'c4: {
                    e_2_8731 = 0.0;;
                    if ((x_3_8735 < 0.0) || (x_3_8735 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8735 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8735 < 0.0) { (((y_3_8745 * L_4006) - 1.0) - x_3_8735) } else { (((y_3_8745 * M_4007) + x_3_8735) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8731 = E_4005.m_.r().getf((if (x_3_8735 < 0.0) { (-1.0 - x_3_8735) } else { (x_3_8735 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8745 * w_3984) + x_3_8735);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8735 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8735));;
                            } else {
                                if (x_3_8735 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8735 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8745 + Y_3987) * bw_3976) + x_3_8735) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8739 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8731 != 0.0) {
                        v_4_8739 = (v_4_8739 + ((E_4005.v_.r().getf(q_3997) - v_4_8739) * e_2_8731));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8735 + 50.0)) * m_3982.gy_.r().getf(y_3_8745));;
                        v_4_8739 = (v_4_8739 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8739))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8740 = ((((i64f(m::floor(((v_4_8739 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8740 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8740 = 7.99;;
                        }
                        k_3996 = (v_5_8740 - ((i32f(v_5_8740) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8740) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8739) | i32i(0));;
                        v_4_8739 = (v_4_8739 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8739 } else { (if (v_4_8739 > 0.68) { ((v_4_8739 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8741 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8741 = (v_6_8741 + ((hz_4010.get(0) - v_6_8741) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8741 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8742 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8742 = (v_7_8742 + ((hz_4010.get(1) - v_7_8742) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8742 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8743 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8743 = (v_8_8743 + ((hz_4010.get(2) - v_8_8743) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8743 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8735 = x_3_8735 + 1.0;
            }
            y_3_8745 = y_3_8745 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8746 = f_3974.y0_.get();;
            'l5: while (y_4_8746 < Y_3987) {
                x_4_8736 = f_3974.x0_.get();;
                'l6: while (x_4_8736 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8751 = (x_4_8736 - (X_3986 as f64));;
                        if ((p_3_8751 < (-L_4006)) || (p_3_8751 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8751 < 0.0) || (p_3_8751 >= w_3984)) {
                            E_2_8748 = m_3982.en_.r().get((if (p_3_8751 < 0.0) { 0 } else { 1 }));;
                            q_2_8749 = (if (p_3_8751 < 0.0) { (-1.0 - p_3_8751) } else { (p_3_8751 - w_3984) });;
                            if ((E_2_8748.k_.r().getf(q_2_8749) * m_3982.a_.r().get(E_2_8748.p_.r().getif(q_2_8749))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8751) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8754 = (((y_4_8746 * bw_3976) + x_4_8736) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8754 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8758 = (((Y_3987 * bw_3976) + x_4_8736) * 3.0);;
                        buf_3975.setif(j_3_8754, buf_3975.getif(i_3_8758));;
                        buf_3975.setif((j_3_8754 + 1.0), buf_3975.getif((i_3_8758 + 1.0)));;
                        buf_3975.setif((j_3_8754 + 2.0), buf_3975.getif((i_3_8758 + 2.0)));;
                    }
                    x_4_8736 = x_4_8736 + 1.0;
                }
                y_4_8746 = y_4_8746 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_vl_619_0(&self, x_4161: i64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_0(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7428: Arr<f64> = <Arr<f64>>::u();
        c_2_7428 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_3(i64f(m::round((c_2_7428.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_7428.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_7428.get(2) * k_328))), 0, 255) as f64)]);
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

    fn f_rect_617_1(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8760: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8760 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8760, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_0(&self, x_4156: f64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_1(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_heavens_1014(&self, k_7240: &R<S12>, S_7241: &R<S8>, Q_7242: &Arr<Arr<f64>>, lf_7243: f64, gq_7244: &Arr<f64>, am_7245: i64) {
        let mut w_7246: Ta<f64> = <Ta<f64>>::u();
        let mut t_7247: f64 = f64::NAN;
        let mut x_7248: i64 = 0;
        let mut y_7249: i64 = 0;
        let mut h_7251: f64 = f64::NAN;
        let mut q_7252: Arr<f64> = <Arr<f64>>::u();
        let mut v_7253: f64 = f64::NAN;
        let mut hz_7254: Arr<f64> = <Arr<f64>>::u();
        let mut bow_7255: f64 = f64::NAN;
        let mut clr_7256: f64 = f64::NAN;
        let mut RQ_7257: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_7258: f64 = f64::NAN;
        let mut y_2_9862: i64 = 0;
        let mut y_3_9863: i64 = 0;
        let mut y_4_9864: i64 = 0;
        let mut v_2_9865: f64 = f64::NAN;
        let mut v_3_9866: f64 = f64::NAN;
        let mut v_4_9867: f64 = f64::NAN;
        let mut v_5_9868: f64 = f64::NAN;
        let mut q_3_9870: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9872: i64 = 0;
        let mut x_4_9873: i64 = 0;
        let mut x_5_9874: i64 = 0;
        let mut h_3_9876: i64 = 0;
        w_7246 = S_7241.w_.get();
        t_7247 = k_7240.t_.get();
        hz_7254 = Q_7242.get(2);
        bow_7255 = (self.f_smooth01_150(S_7241.d[13].get(), 0.0, 1.0) * self.f_clamp_2_0(((k_7240.dw_.get() * 2.0) - 0.8), 0, 1));
        y_7249 = 0;;
        'l1: while (y_7249 < 31) {
            self.f_row_645(y_7249, &self.f_g3_646(&Arr::<Arr<f64>>::of(vec![Q_7242.get(0), Q_7242.get(1), Q_7242.get(2)]), ((y_7249 as f64) / 30.0)));
            y_7249 = y_7249 + 1;
        }
        clr_7256 = ((((w_7246.get(0) + w_7246.get(1)) + w_7246.get(2)) + (w_7246.get(7) * 0.7)) + (w_7246.get(10) * 0.5));
        if (k_7240.nW_.get() > 0.02) {
            {  let t0 = {  let t1 = {  let t2 = {  let t3 = false; k_7240.cloudy_.set(t3); t3 }; k_7240.snow_.set(t2); t2 }; k_7240.rain_.set(t1); t1 }; k_7240.storm_.set(t0); };
            self.f_wStars_91(&k_7240, 0, 28, 40, 23, (clr_7256 * k_7240.nW_.get()));
        }
        v_7253 = ((k_7240.k1_.get() + ((w_7246.get(4) * 0.7) * k_7240.uW_.get())) * (1.0 - self.f_smooth01_150(S_7241.w_.r().get(10), 0.0, 0.5)));;
        if (v_7253 > 0.02) {
            q_7252 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_7242.get(6), 0.3);;
            self.f_halo_952(82.0, 28.0, 46.0, &q_7252, (0.4 * v_7253));
            self.f_halo_952(82.0, 28.0, 16.0, &q_7252, (0.6 * v_7253));
            self.f_disc_620(82, i64f(m::round((27.0 + (12.0 * k_7240.nW_.get())))), 5, &Arr::of(vec![255.0, 242.0, 192.0]), self.f_clamp_2_0(((v_7253 - 0.52) * 3.0), 0, 1));
        }
        v_2_9865 = (w_7246.get(4) * k_7240.dw_.get());;
        if (v_2_9865 > 0.02) {
            self.f_halo_952(88.0, 14.0, 26.0, &Arr::of(vec![255.0, 244.0, 208.0]), (0.5 * v_2_9865));
            self.f_disc_620(88, 14, 5, &Arr::of(vec![255.0, 252.0, 238.0]), (0.75 * v_2_9865));
        }
        v_3_9866 = ((((((((w_7246.get(0) + w_7246.get(1)) + w_7246.get(2)) + (w_7246.get(4) * 0.7)) + (w_7246.get(7) * 0.8)) + w_7246.get(10)) + (w_7246.get(9) * 0.25)) * k_7240.nW_.get()) * (1.0 - self.f_smooth01_150(S_7241.w_.r().get(10), 0.0, 0.5)));;
        if (v_3_9866 > 0.02) {
            x_7248 = 77;;
            y_2_9862 = i64f(m::round((9.0 + (26.0 * (1.0 - k_7240.nW_.get())))));;
            self.f_halo_952((x_7248 as f64), (y_2_9862 as f64), 26.0, &Arr::of(vec![140.0, 164.0, 232.0]), (0.5 * v_3_9866));
            if (w_7246.get(4) > 0.05) {
                self.f_halo_952((x_7248 as f64), (y_2_9862 as f64), 40.0, &Arr::of(vec![168.0, 188.0, 232.0]), ((0.4 * w_7246.get(4)) * k_7240.nW_.get()));
            }
            self.f_disc_620(x_7248, y_2_9862, 4, &Arr::of(vec![251.0, 244.0, 220.0]), v_3_9866);
            self.f_rect_617_0((x_7248 - 2), (y_2_9862 - 1), 2, 2, &Arr::of(vec![216.0, 212.0, 204.0]), v_3_9866);
            self.f_px_616_1((x_7248 + 1), (y_2_9862 + 2), [216.0, 212.0, 204.0], v_3_9866);
        }
        self.f_cshade_951(&S_7241, &self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![Q_7242.get(3), Q_7242.get(4), Q_7242.get(5), Q_7242.get(6)]), f64::NAN), lf_7243, am_7245, &self.f_C_1(&gq_7244));
        v_4_9867 = w_7246.get(7);;
        if (v_4_9867 > 0.03) {
            x_3_9872 = 44;;
            'l2: while (x_3_9872 < 104) {
                h_7251 = ((self.f_clamp_2_0(((self.f_N1_667((((x_3_9872 as f64) * 0.09) + (t_7247 * 0.03))) - 0.25) * 1.6), 0, 1) * self.f_clamp_2_0((((x_3_9872 - 44) as f64) / 8.0), 0, 1)) * self.f_clamp_2_0((((104 - x_3_9872) as f64) / 8.0), 0, 1));;
                y_3_9863 = 17;;
                'l3: while (y_3_9863 < 31) {
                    self.f_px_616_0((x_3_9872 - (i32i((y_3_9863 - 17)) >> (2 & 31))), y_3_9863, &k_7240.wt_.get(), ((v_4_9867 * h_7251) * 0.5));
                    y_3_9863 = y_3_9863 + 1;
                }
                x_3_9872 = x_3_9872 + 1;
            }
        }
        if (bow_7255 > 0.02) {
            RQ_7257 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) });
            y_4_9864 = 3;;
            'l4: while (y_4_9864 < 30) {
                x_4_9873 = 50;;
                'l5: while (x_4_9873 < 112) {
                    rd_7258 = m::sqrt(((((x_4_9873 - 100) * (x_4_9873 - 100)) + ((y_4_9864 - 44) * (y_4_9864 - 44))) as f64));
                    if ((rd_7258 < 40.0) && (rd_7258 >= 32.0)) {
                        self.f_px_616_0(x_4_9873, y_4_9864, &RQ_7257.get(5.min((i32f((((40.0 - rd_7258) / 8.0) * 6.0)) | i32i(0)))), (((0.62 * bow_7255) * self.f_clamp_2_0((((112 - x_4_9873) as f64) / 12.0), 0, 1)) * m::min(m::min(1.0, ((40.0 - rd_7258) * 1.2)), ((rd_7258 - 31.4) * 1.2))));
                    }
                    x_4_9873 = x_4_9873 + 1;
                }
                y_4_9864 = y_4_9864 + 1;
            }
        }
        if tr(S_7241.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7241.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7240.dw_.get(), k_7240.uW_.get(), k_7240.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7242.get(0), Q_7242.get(1), Q_7242.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        q_3_9870 = self.f_mix_615(&Q_7242.get(14), &hz_7254, (0.25 + (0.6 * w_7246.get(4))));;
        x_5_9874 = 88;;
        'l6: while (x_5_9874 < 128) {
            v_5_9868 = (((x_5_9874 - 88) as f64) / 56.0);;
            h_3_9876 = i64f(m::round((((m::sin((v_5_9868 * 3.141592653589793)) * 3.0) + ((self.f_N1_667((((x_5_9874 as f64) * 0.13) + 4.0)) * 3.4) * m::sin((v_5_9868 * 3.141592653589793)))) + 0.4)));;
            if (h_3_9876 > 0) {
                self.f_vl_619_0(x_5_9874, (30 - h_3_9876), h_3_9876, &q_3_9870, f64::NAN);
                if ((S_7241.d[5].get() > 0.6) && (h_3_9876 > 3)) {
                    self.f_px_616_0(x_5_9874, (30 - h_3_9876), &self.f_mix_615(&q_3_9870, &k_7240.sc_.get(), 0.7), f64::NAN);
                }
            }
            x_5_9874 = x_5_9874 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[113.0, 28.0], [117.0, 28.0], [119.0, 29.0], [123.0, 29.0], [100.0, 29.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_7259: [f64; 2] = b0_; let mut n_7260: i64 = b1_;         self.f_hl_618_0(p_7259[0], p_7259[1], 2, &self.f_mix_615(&self.f_mix_615(&q_3_9870, &self.f_nq_750(&k_7240, &Arr::of(vec![255.0, 255.0, 255.0])), (0.7 * (1.0 - w_7246.get(4)))), &Arr::of(vec![255.0, 208.0, 112.0]), ((S_7241.win_.r().get(1) * (1.0 - k_7240.dw_.get())) * (1.0 - (w_7246.get(4) * 0.8)))), f64::NAN);
 });
    }

    fn f_keep_953(&self, B_6686: &Ta<u8>, x0_6687: i64, y0_6688: i64, w_6689: i64, h_6690: i64, back_6691: f64) {
        let mut y_6692: i64 = 0;
        let mut n_6693: i64 = 0;
        let mut o_6694: i64 = 0;
        n_6693 = (w_6689 * 3);
        y_6692 = 0;;
        'l1: while (y_6692 < h_6690) {
            o_6694 = ((((y0_6688 + y_6692) * 128) + x0_6687) * 3);;
            if tr(back_6691) {
                self.g_fb_5.put(&(B_6686.slice(((y_6692 * n_6693) as f64), (((y_6692 * n_6693) + n_6693) as f64))), (o_6694 as f64));
            } else {
                B_6686.put(&(self.g_fb_5.slice((o_6694 as f64), ((o_6694 + n_6693) as f64))), ((y_6692 * n_6693) as f64));
            }
            y_6692 = y_6692 + 1;
        }
    }

    fn f_px_616_2(&self, x_4139: f64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_rp_1001_0(&self, x_7082: f64, y_7083: i64, q_7084: &Arr<f64>, a_7085: f64) {
        self.f_px_616_2((156.0 - x_7082), y_7083, &q_7084, a_7085);
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7576: f64 = f64::NAN;
        n_2_7576 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7576 - (i64f(m::floor(n_2_7576)) as f64));
    }

    fn f_rp_1001_1(&self, x_7082: i64, y_7083: i64, q_7084: &Arr<f64>, a_7085: f64) {
        self.f_px_616_0((156 - x_7082), y_7083, &q_7084, a_7085);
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

    fn f_rp_1001_2(&self, x_7082: f64, y_7083: f64, q_7084: &Arr<f64>, a_7085: f64) {
        self.f_px_616_3((156.0 - x_7082), y_7083, &q_7084, a_7085);
    }

    fn f_ridges_996(&self, k_7008: &R<S12>, S_7009: &R<S8>, Q_7010: &Arr<Arr<f64>>, st_7011: f64, lt_7012: &Arr<f64>, F_7013: &Arr<f64>) {
        let mut n_7014: i64 = 0;
        let mut i_7015: f64 = f64::NAN;
        let mut y_7016: i64 = 0;
        let mut R_7017: [f64; 6] = <[f64; 6]>::u();
        let mut X_7018: i64 = 0;
        let mut h_7019: f64 = f64::NAN;
        let mut H1_7020: f64 = f64::NAN;
        let mut B_7021: f64 = f64::NAN;
        let mut f_7022: f64 = f64::NAN;
        let mut top_7023: i64 = 0;
        let mut ft_7024: f64 = f64::NAN;
        let mut z_7025: f64 = f64::NAN;
        let mut q_7026: f64 = f64::NAN;
        let mut C1_7027: Arr<f64> = <Arr<f64>>::u();
        let mut C2_7028: Arr<f64> = <Arr<f64>>::u();
        let mut C3_7029: Arr<f64> = <Arr<f64>>::u();
        let mut C4_7030: Arr<f64> = <Arr<f64>>::u();
        let mut G_7031: Arr<f64> = <Arr<f64>>::u();
        let mut fw_7032: i64 = 0;
        let mut i_2_9719: i64 = 0;
        let mut z_3_9723: i64 = 0;
        let mut z_4_9724: f64 = f64::NAN;
        let mut top_3_9727: i64 = 0;
        let mut q_3_9730: f64 = f64::NAN;
        C1_7027 = self.f_mix_615(&Q_7010.get(7), &Q_7010.get(8), 0.3);
        C2_7028 = self.f_mix_615(&Q_7010.get(8), &Q_7010.get(9), 0.25);
        C3_7029 = self.f_mix_615(&Q_7010.get(9), &Arr::of(vec![10.0, 42.0, 64.0]), 0.2);
        C4_7030 = self.f_mix_615(&Q_7010.get(9), &Arr::of(vec![6.0, 36.0, 56.0]), 0.28);
        G_7031 = self.f_mix_615(&F_7013, &Q_7010.get(8), 0.45);
        n_7014 = 0;;
        'l1: while (n_7014 < 12) {
            R_7017 = self.g_RI_6527.get(n_7014);;
            H1_7020 = ((R_7017[1] * st_7011) * (0.88 + (0.12 * m::sin(((k_7008.t_.get() * 0.7) + ((n_7014 * 2) as f64))))));;
            B_7021 = R_7017[2];;
            X_7018 = i64f(m::round((22.0 + ((R_7017[4] + (k_7008.t_.get() * R_7017[3])) % (96.0 + B_7021)))));;
            fw_7032 = 2.max(i64f(m::round((H1_7020 * 0.95))));;
            f_7022 = ((n_7014 as f64) / 11.0);;
            i_7015 = (-B_7021);;
            'l2: while (i_7015 <= (fw_7032 as f64)) {
                'c2: {
                    if ((((X_7018 as f64) + i_7015) < 28.0) || (((X_7018 as f64) + i_7015) > 109.0)) {
                        break 'c2;
                    }
                    ft_7024 = (R_7017[0] + (i_7015 * R_7017[5]));;
                    if (i_7015 <= 0.0) {
                        z_7025 = (1.0 + (i_7015 / B_7021));;
                        h_7019 = (((H1_7020 * m::pow(z_7025, 1.35)) * 0.9) + (if (z_7025 > 0.3) { (((((((i_7015 * 0.13) + ((n_7014 as f64) * 0.37)) + 40.0) % 1.0) * 0.15) * H1_7020) * z_7025) } else { 0.0 }));;
                    } else {
                        h_7019 = (H1_7020 * m::pow((1.0 - (i_7015 / ((fw_7032 + 1) as f64))), 1.6));;
                    }
                    top_7023 = i64f(m::round((ft_7024 - h_7019)));;
                    z_3_9723 = i64f(m::round(((ft_7024 + 1.0) + (f_7022 * 2.0))));;
                    y_7016 = 31.max(top_7023);;
                    'l3: while ((y_7016 < z_3_9723) && (y_7016 < 56)) {
                        q_7026 = (((y_7016 - top_7023) as f64) / ((z_3_9723 - top_7023) as f64));;
                        if (i_7015 > 0.0) {
                            self.f_rp_1001_0(((X_7018 as f64) + i_7015), y_7016, &(if ((y_7016 == (z_3_9723 - 1)) || (n_7014 < 2)) { C3_7029.clone() } else { C4_7030.clone() }), ((if (n_7014 < 2) { 0.5 } else { 0.95 }) * st_7011));
                        } else {
                            self.f_rp_1001_0(((X_7018 as f64) + i_7015), y_7016, &(if (q_7026 < 0.3) { C1_7027.clone() } else { (if (q_7026 < 0.65) { C2_7028.clone() } else { C3_7029.clone() }) }), ((st_7011 * m::min(1.0, ((i_7015 + B_7021) / 9.0))) * (if (q_7026 > 0.8) { 0.6 } else { 0.95 })));
                        }
                        y_7016 = y_7016 + 1;
                    }
                    if ((i_7015 <= 0.0) && (top_7023 > 30)) {
                        q_3_9730 = self.f_hsh_84_1(((i_7015 + ((n_7014 * 31) as f64)) * 0.77));;
                        if (i_7015 > (-3.0 - (R_7017[1] * 1.1))) {
                            self.f_rp_1001_0(((X_7018 as f64) + i_7015), top_7023, &(if (n_7014 < 2) { lt_7012.clone() } else { F_7013.clone() }), st_7011);
                            if (((n_7014 > 3) && (i_7015 > -4.0)) && (q_3_9730 > 0.3)) {
                                self.f_rp_1001_0(((X_7018 as f64) + i_7015), (top_7023 + 1), &G_7031, st_7011);
                            }
                        } else {
                            if (i_7015 > ((-B_7021) * 0.8)) {
                                self.f_rp_1001_0(((X_7018 as f64) + i_7015), top_7023, &(if ((q_3_9730 > 0.72) && (i_7015 > ((-B_7021) * 0.5))) { G_7031.clone() } else { lt_7012.clone() }), ((if (q_3_9730 < 0.2) { 0.45 } else { 0.85 }) * st_7011));
                            }
                        }
                    }
                }
                i_7015 = i_7015 + 1.0;
            }
            top_3_9727 = i64f(m::round((R_7017[0] - (H1_7020 * 1.05))));;
            if (((n_7014 > 1) && (X_7018 < 108)) && (X_7018 > 28)) {
                self.f_rp_1001_1((X_7018 + 1), top_3_9727, &F_7013, st_7011);
                if (n_7014 > 3) {
                    self.f_rp_1001_1((X_7018 + 2), (top_3_9727 + 1), &F_7013, st_7011);
                    self.f_rp_1001_1((X_7018 + 1), (top_3_9727 - 1), &F_7013, st_7011);
                }
                if (n_7014 > 3) {
                    i_2_9719 = 0;;
                    'l4: while (i_2_9719 < 4) {
                        z_4_9724 = ((((k_7008.t_.get() * 1.5) + ((i_2_9719 as f64) * 0.27)) + ((n_7014 as f64) * 0.41)) % 1.0);;
                        if (z_4_9724 < 0.85) {
                            self.f_rp_1001_2((((X_7018 + 2) as f64) + (z_4_9724 * 9.0)), (((((top_3_9727 - 1) as f64) - (((i_2_9719 as f64) * 0.6) * z_4_9724)) - (z_4_9724 * 1.5)) + ((z_4_9724 * z_4_9724) * 3.0)), &(if ((i32i(i_2_9719) & i32i(1)) != 0) { G_7031.clone() } else { F_7013.clone() }), (st_7011 * (if (z_4_9724 > 0.6) { 0.6 } else { 0.9 })));
                        }
                        i_2_9719 = i_2_9719 + 1;
                    }
                }
            }
            n_7014 = n_7014 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_0(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_path_998(&self, X_7065: i64, v_7066: f64, q_7067: &Arr<f64>, k_7033: &R<S12>) {
        let mut z_7068: f64 = f64::NAN;
        let mut n_7069: f64 = f64::NAN;
        let mut g_7070: f64 = f64::NAN;
        let mut m_7071: f64 = f64::NAN;
        let mut ph_7072: f64 = f64::NAN;
        let mut y_7423: i64 = 0;
        let mut i_7424: i64 = 0;
        if (v_7066 < 0.03) {
            return;
        }
        y_7423 = 31;;
        'l1: while (y_7423 < 55) {
            z_7068 = (((y_7423 - 30) as f64) / 24.0);
            ph_7072 = ((k_7033.t_.get() * (0.5 + (self.f_hsh_84_0(y_7423) * 0.35))) + (self.f_hsh_84_1(((y_7423 as f64) * 1.7)) * 9.0));
            i_7424 = 0;;
            'l2: while (i_7424 < 3) {
                'c2: {
                    g_7070 = m::sin((ph_7072 + ((i_7424 as f64) * 2.3)));;
                    m_7071 = ((3.0 + (5.0 * self.f_hsh_84_1((((y_7423 as f64) * 3.1) + (i_7424 as f64))))) * (0.6 + (z_7068 * 0.5)));;
                    if (g_7070 < (-0.35)) {
                        break 'c2;
                    }
                    n_7069 = (((X_7065 as f64) + ((self.f_hsh_84_1((((y_7423 as f64) * 5.3) + ((i_7424 * 7) as f64))) - 0.5) * (7.0 + (z_7068 * 5.0)))) + (m::sin(((ph_7072 * 0.7) + (i_7424 as f64))) * 1.2));;
                    self.f_hl_618_1(i64f(m::round((n_7069 - (m_7071 / 2.0)))), y_7423, 2.max(i64f(m::round(m_7071))), &q_7067, (v_7066 * m::min(0.95, ((0.45 + (g_7070 * 0.6)) * (if (i_7424 != 0) { 0.75 } else { 1.0 })))));
                }
                i_7424 = i_7424 + 1;
            }
            y_7423 = y_7423 + 1;
        }
    }

    fn f_sea_997(&self, k_7033: &R<S12>, S_7034: &R<S8>, Q_7035: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7036: i64 = 0;
        let mut x_7037: i64 = 0;
        let mut i_7038: i64 = 0;
        let mut f_7039: f64 = f64::NAN;
        let mut n_7040: f64 = f64::NAN;
        let mut a_7041: f64 = f64::NAN;
        let mut am_7042: f64 = f64::NAN;
        let mut Fo_7043: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7044: Arr<f64> = <Arr<f64>>::u();
        let mut x1_7045: i64 = 0;
        let mut w_7046: Ta<f64> = <Ta<f64>>::u();
        let mut q_7047: Arr<f64> = <Arr<f64>>::u();
        let mut N_7048: i64 = 0;
        let mut b_7049: i64 = 0;
        let mut r_7050: f64 = f64::NAN;
        let mut ff_7051: f64 = f64::NAN;
        let mut dk_7052: Arr<f64> = <Arr<f64>>::u();
        let mut lt_7053: Arr<f64> = <Arr<f64>>::u();
        let mut st_7054: f64 = f64::NAN;
        let mut FC_7055: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_7056: f64 = f64::NAN;
        let mut id_7057: i64 = 0;
        let mut cy_7058: f64 = f64::NAN;
        let mut A_7059: f64 = f64::NAN;
        let mut fx_7060: f64 = f64::NAN;
        let mut h_7061: f64 = f64::NAN;
        let mut yy_7062: i64 = 0;
        let mut th_7063: i64 = 0;
        let mut y_2_9731: i64 = 0;
        let mut y_3_9732: i64 = 0;
        let mut y_4_9733: i64 = 0;
        let mut x_3_9737: i64 = 0;
        let mut x_4_9738: f64 = f64::NAN;
        let mut i_3_9740: i64 = 0;
        let mut i_4_9741: i64 = 0;
        let mut i_5_9742: i64 = 0;
        let mut a_3_9751: f64 = f64::NAN;
        let mut n_2_9753: i64 = 0;
        am_7042 = S_7034.d[7].get();
        Fo_7043 = k_7033.foam_.get();
        gl_7044 = Q_7035.get(10);
        x1_7045 = 128;
        w_7046 = S_7034.w_.get();
        y_7036 = 30;;
        'l1: while (y_7036 < 56) {
            f_7039 = (((y_7036 - 30) as f64) / 23.0);;
            q_7047 = (if (f_7039 < 0.35) { self.f_mix_615(&Q_7035.get(7), &Q_7035.get(8), (f_7039 / 0.35)) } else { self.f_mix_615(&Q_7035.get(8), &Q_7035.get(9), m::min(1.0, ((f_7039 - 0.35) / 0.65))) });
            x_7037 = 50;; i_7038 = (((y_7036 * 128) + 50) * 3);;
            'l2: while (x_7037 < x1_7045) {
                l_g_fb_5.set(i_7038, q_7047.get(0));;
                l_g_fb_5.set((i_7038 + 1), q_7047.get(1));;
                l_g_fb_5.set((i_7038 + 2), q_7047.get(2));;
                x_7037 = x_7037 + 1; i_7038 = (i_7038 + 3);;
            }
            y_7036 = y_7036 + 1;
        }
        N_7048 = 7;
        b_7049 = i64f(m::floor((S_7034.d[9].get() * (N_7048 as f64))));
        r_7050 = ((S_7034.d[9].get() * (N_7048 as f64)) - (b_7049 as f64));
        ff_7051 = S_7034.d[8].get();
        dk_7052 = self.f_mix_615(&Q_7035.get(9), &Arr::of(vec![12.0, 48.0, 96.0]), 0.22);
        lt_7053 = self.f_mix_615(&Q_7035.get(8), &Q_7035.get(7), 0.65);
        st_7054 = self.f_clamp_2_0((am_7042 - 1.1), 0, 1);
        FC_7055 = Arr::<Arr<f64>>::of(vec![]);
        i_3_9740 = 0;;
        'l3: while (i_3_9740 < 8) {
            { let t0 = i_3_9740; let t1 = (if (i_3_9740 < 2) { self.f_mix_615(&Fo_7043, &lt_7053, (0.62 + ((i_3_9740 as f64) * 0.3))) } else { self.f_mix_615(&self.f_mix_615(&lt_7053, &Q_7035.get(8), 0.5), &dk_7052, (((i_3_9740 - 2) as f64) / 5.0)) }); FC_7055.set(t0, t1); };
            i_3_9740 = i_3_9740 + 1;
        }
        if (st_7054 < 1.0) {
            i_4_9741 = 0;;
            'l4: while (i_4_9741 < N_7048) {
                u_7056 = (((i_4_9741 as f64) + r_7050) / (N_7048 as f64));
                id_7057 = (i_4_9741 - b_7049);
                cy_7058 = (30.5 + (m::pow(u_7056, 1.45) * 25.0));
                A_7059 = (am_7042 * (0.3 + (u_7056 * 2.6)));
                fx_7060 = ((0.17 - (u_7056 * 0.09)) * (1.0 - (0.34 * self.f_clamp_2_0((am_7042 - 1.2), 0, 1))));
                x_3_9737 = 50;;
                'l5: while (x_3_9737 < x1_7045) {
                    'c5: {
                        h_7061 = self.f_N1_667(((((x_3_9737 as f64) * fx_7060) + ((id_7057 as f64) * 13.7)) + (S_7034.d[9].get() * 1.5)));
                        yy_7062 = i64f(m::round((cy_7058 - (((h_7061 - 0.35) * A_7059) * 2.2))));
                        a_7041 = ((self.f_clamp_2_0(((h_7061 - 0.3) * 4.0), 0, 1) * m::min(1.0, (u_7056 * 4.0))) * (1.0 - st_7054));
                        if ((a_7041 < 0.05) || (yy_7062 < 31)) {
                            break 'c5;
                        }
                        th_7063 = 1.max(i64f(m::round(((A_7059 * h_7061) * 1.9))));
                        self.f_px_616_0(x_3_9737, yy_7062, &lt_7053, ((a_7041 * (0.4 + (0.3 * m::min(1.0, am_7042)))) * (1.0 - (0.5 * st_7054))));
                        if (st_7054 < 1.0) {
                            y_2_9731 = 1;;
                            'l6: while ((y_2_9731 <= th_7063) && ((yy_7062 + y_2_9731) < 56)) {
                                self.f_px_616_0(x_3_9737, (yy_7062 + y_2_9731), &dk_7052, ((a_7041 * 0.62) * (1.0 - ((y_2_9731 as f64) / ((th_7063 + 2) as f64)))));
                                y_2_9731 = y_2_9731 + 1;
                            }
                        }
                        n_7040 = (((h_7061 - (0.9 - (ff_7051 * (0.32 - (0.2 * st_7054))))) * 9.0) * m::min(1.0, (ff_7051 * 1.5)));;
                        if (((n_7040 > 0.0) && (u_7056 > 0.1)) && (st_7054 < 0.5)) {
                            n_2_9753 = (if (u_7056 < 0.35) { 1 } else { 2 }).min(i64f(m::ceil((n_7040 * (0.3 + u_7056)))));;
                            y_3_9732 = 0;;
                            'l7: while (y_3_9732 < n_2_9753) {
                                self.f_px_616_0(x_3_9737, (yy_7062 + y_3_9732), &(if ((y_3_9732 != 0) && (y_3_9732 == (n_2_9753 - 1))) { FC_7055.get(0) } else { Fo_7043.clone() }), ((if (u_7056 < 0.35) { 0.7 } else { 0.95 }) * (1.0 - (0.35 * st_7054))));
                                y_3_9732 = y_3_9732 + 1;
                            }
                        }
                    }
                    x_3_9737 = x_3_9737 + 1;
                }
                i_4_9741 = i_4_9741 + 1;
            }
        }
        if (st_7054 > 0.1) {
            self.f_ridges_996(&k_7033, &S_7034, &Q_7035, st_7054, &lt_7053, &Fo_7043);
        }
        a_3_9751 = ((self.f_clamp_2_0((1.0 - am_7042), 0, 1) * (1.0 - w_7046.get(4))) * 0.5);;
        if (a_3_9751 > 0.03) {
            i_5_9742 = 0;;
            'l8: while (i_5_9742 < 9) {
                y_4_9733 = ((33 + (i_5_9742 * 2)) + (i32i(i_5_9742) >> (2 & 31)));;
                x_4_9738 = (52.0 + (((self.f_hsh_84_1(((i_5_9742 as f64) * 3.7)) * 90.0) + (k_7033.t_.get() * (0.5 + ((i_5_9742 as f64) * 0.12)))) % 78.0));;
                self.f_hl_618_1(i64f(m::round(x_4_9738)), y_4_9733, (5 + i_5_9742), &lt_7053, a_3_9751);
                i_5_9742 = i_5_9742 + 1;
            }
        }
        self.f_path_998(82, (k_7033.k1_.get() * 0.95), &self.f_mix_615(&k_7033.gold_.get(), &gl_7044, 0.35), &k_7033);
        self.f_path_998(77, (k_7033.k2_.get() * 0.8), &gl_7044, &k_7033);
    }

    fn f_rect_617_2(&self, x_4144: f64, y_4145: i64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8760: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8760 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8760, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4156: f64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_2(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_R_986(&self, u_6942: f64, v_6943: f64, X_6930: f64, c_6928: f64, s_6929: f64, y_6926: f64) -> [f64; 2] {
        return [((X_6930 + (u_6942 * c_6928)) - (v_6943 * s_6929)), ((y_6926 + ((u_6942 * s_6929) * 0.5)) + (v_6943 * c_6928))];
    }

    fn f_poly_980(&self, P_6884: &Arr<f64>, q_6885: &Arr<f64>) {
        let mut y0_6886: f64 = f64::NAN;
        let mut y1_6887: f64 = f64::NAN;
        let mut i_6888: i64 = 0;
        let mut j_6889: f64 = f64::NAN;
        let mut y_6890: i64 = 0;
        let mut n_6891: i64 = 0;
        let mut a_6892: f64 = f64::NAN;
        let mut b_6893: f64 = f64::NAN;
        let mut x0_6894: f64 = f64::NAN;
        let mut x1_6895: f64 = f64::NAN;
        let mut x_6896: f64 = f64::NAN;
        let mut i_2_9684: i64 = 0;
        let mut x0_2_9685: i64 = 0;
        y0_6886 = 99.0;
        y1_6887 = -9.0;
        n_6891 = P_6884.len();
        i_6888 = 1;;
        'l1: while (i_6888 < n_6891) {
            if (P_6884.get(i_6888) < y0_6886) {
                y0_6886 = P_6884.get(i_6888);;
            }
            if (P_6884.get(i_6888) > y1_6887) {
                y1_6887 = P_6884.get(i_6888);;
            }
            i_6888 = (i_6888 + 2);;
        }
        y_6890 = i64f(m::ceil((y0_6886 - 0.5)));;
        'l2: while (((y_6890 as f64) + 0.5) <= (y1_6887 + 0.01)) {
            x0_6894 = 999.0;;
            x1_6895 = -999.0;;
            i_2_9684 = 0;;
            'l3: while (i_2_9684 < n_6891) {
                'c3: {
                    j_6889 = (((i_2_9684 + 2) as f64) % (n_6891 as f64));;
                    a_6892 = P_6884.get((i_2_9684 + 1));;
                    b_6893 = P_6884.getf((j_6889 + 1.0));;
                    if (((a_6892 == b_6893) || (((y_6890 as f64) + 0.5) < m::min(a_6892, b_6893))) || (((y_6890 as f64) + 0.5) > m::max(a_6892, b_6893))) {
                        break 'c3;
                    }
                    x_6896 = (P_6884.get(i_2_9684) + (((P_6884.getf(j_6889) - P_6884.get(i_2_9684)) * (((y_6890 as f64) + 0.5) - a_6892)) / (b_6893 - a_6892)));
                    if (x_6896 < x0_6894) {
                        x0_6894 = x_6896;;
                    }
                    if (x_6896 > x1_6895) {
                        x1_6895 = x_6896;;
                    }
                }
                i_2_9684 = (i_2_9684 + 2);;
            }
            if (x1_6895 >= x0_6894) {
                x0_2_9685 = i64f(m::round(x0_6894));;
                self.f_rect_617_0(x0_2_9685, y_6890, 1.max((i64f(m::round(x1_6895)) - x0_2_9685)), 1, &q_6885, f64::NAN);
            }
            y_6890 = y_6890 + 1;
        }
    }

    fn f_pg_987(&self, A_6944: &Arr<f64>, q_6945: &Arr<f64>, X_6930: f64, c_6928: f64, s_6929: f64, y_6926: f64, f_6931: f64) {
        let mut P_6946: Arr<f64> = <Arr<f64>>::u();
        let mut j_6947: i64 = 0;
        let mut r_6948: [f64; 2] = <[f64; 2]>::u();
        P_6946 = Arr::<f64>::of(vec![]);
        j_6947 = 0;;
        'l1: while (j_6947 < A_6944.len()) {
            r_6948 = self.f_R_986((A_6944.get(j_6947) * f_6931), A_6944.get((j_6947 + 1)), X_6930, c_6928, s_6929, y_6926);;
            let _ = { let t0 = P_6946.clone(); t0.push(r_6948[0]); t0.push(r_6948[1]); t0.len() };
            j_6947 = (j_6947 + 2);;
        }
        self.f_poly_980(&P_6946, &q_6945);
    }

    fn f_rect_617_3(&self, x_4144: f64, y_4145: i64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8760: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(y_4145);
        x1_4154 = m::min(128.0, ((i64f(m::floor(x_4144)) as f64) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8760 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8760, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_3(&self, x_4156: f64, y_4157: i64, w_4158: f64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_3(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_halo_621_0(&self, cx_4174: f64, cy_4175: f64, r_4176: i64, q_4177: &Arr<f64>, a_4178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4174 = cx_4174;
        let mut cy_4175 = cy_4175;
        let mut i_4179: f64 = f64::NAN;
        let mut j_4180: f64 = f64::NAN;
        let mut rr_4181: i64 = 0;
        let mut v_4182: f64 = f64::NAN;
        let mut n_4183: f64 = f64::NAN;
        let mut f_4184: f64 = f64::NAN;
        let mut q_2_8764: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8766: f64 = f64::NAN;
        rr_4181 = (r_4176 * r_4176);
        q_2_8764 = self.f_C_1(&q_4177);;
        cx_4174 = ((i32f(cx_4174) | i32i(0)) as f64);;
        cy_4175 = ((i32f(cy_4175) | i32i(0)) as f64);;
        j_4180 = m::max(((-r_4176) as f64), (-cy_4175));;
        'l1: while ((j_4180 <= (r_4176 as f64)) && ((cy_4175 + j_4180) < 64.0)) {
            i_4179 = m::max(((-r_4176) as f64), (-cx_4174));;
            'l2: while ((i_4179 <= (r_4176 as f64)) && ((cx_4174 + i_4179) < 128.0)) {
                'c2: {
                    v_4182 = ((i_4179 * i_4179) + (j_4180 * j_4180));;
                    if (v_4182 >= (rr_4181 as f64)) {
                        break 'c2;
                    }
                    v_2_8766 = (1.0 - (m::sqrt(v_4182) / (r_4176 as f64)));;
                    v_2_8766 = (v_2_8766 * ((a_4178 * (0.5 + (0.5 * v_2_8766))) * 1.5));;
                    n_4183 = (((((cy_4175 + j_4180) * 128.0) + cx_4174) + i_4179) * 3.0);
                    f_4184 = (1.0 / 255.0);
                    { let t0 = n_4183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4183)) as f64) * q_2_8764.get(0)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 1.0))) as f64) * q_2_8764.get(1)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 2.0))) as f64) * q_2_8764.get(2)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4179 = i_4179 + 1.0;
            }
            j_4180 = j_4180 + 1.0;
        }
    }

    fn f_glo_731_0(&self, k_4798: &R<S12>, x_4799: f64, y_4800: f64, r_4801: i64, q_4802: &Arr<f64>, a_4803: f64) {
        if k_4798.Q_.get().some() {
            let _ = k_4798.Q_.r().push(R::new(S13 { _0_: Cell::new(x_4799), _1_: Cell::new(y_4800), _2_: Cell::new((r_4801 as f64)), _3_: JC::new(q_4802.clone()), _4_: Cell::new(a_4803) }));
        } else {
            self.f_halo_621_0(x_4799, y_4800, r_4801, &q_4802, a_4803);
        }
    }

    fn f_hull_985(&self, k_6917: &R<S12>, S_6918: &R<S8>, i_6919: i64, B_6920: &R<S19>, T_6921: &R<S26>) {
        let mut a_6922: f64 = f64::NAN;
        let mut n_6923: f64 = f64::NAN;
        let mut L_6924: f64 = f64::NAN;
        let mut am_6925: f64 = f64::NAN;
        let mut y_6926: f64 = f64::NAN;
        let mut he_6927: f64 = f64::NAN;
        let mut c_6928: f64 = f64::NAN;
        let mut s_6929: f64 = f64::NAN;
        let mut X_6930: f64 = f64::NAN;
        let mut f_6931: f64 = f64::NAN;
        let mut hu_6934: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6935: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6936: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6937: Arr<f64> = <Arr<f64>>::u();
        let mut h_6938: f64 = f64::NAN;
        let mut rx_6939: [f64; 2] = <[f64; 2]>::u();
        let mut j_6940: i64 = 0;
        let mut m_6941: [f64; 2] = <[f64; 2]>::u();
        let mut hu_2_9692: Arr<f64> = <Arr<f64>>::u();
        let mut w1_2_9693: Arr<f64> = <Arr<f64>>::u();
        let mut w2_2_9694: Arr<f64> = <Arr<f64>>::u();
        let mut wd_2_9695: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9696: f64 = f64::NAN;
        let mut m_2_9697: [f64; 2] = <[f64; 2]>::u();
        let mut m_3_9698: [f64; 2] = <[f64; 2]>::u();
        let mut j_2_9699: i64 = 0;
        n_6923 = T_6921._0_.get();
        L_6924 = T_6921._1_.get();
        am_6925 = (S_6918.d[7].get() * (0.4 + ((i_6919 as f64) * 0.75)));
        y_6926 = (((T_6921._5_.get() + ((m::sin(((k_6917.t_.get() * (1.1 - ((i_6919 as f64) * 0.15))) + ((i_6919 * 2) as f64))) * am_6925) * 0.55)) + (if (i_6919 != 0) { (0.3 * m::sin(((k_6917.t_.get() * 0.8) + (i_6919 as f64)))) } else { 0.0 })) - ((S_6918.d[24].get() * ((if (i_6919 > 1) { 1 } else { 0 }) as f64)) * m::sin((k_6917.t_.get() * 2.2))));
        he_6927 = (((self.f_clamp_2_0((k_6917.wf_.get() - 0.22), 0, 1) * 0.75) * B_6920.s_.get()) + ((m::sin(((k_6917.t_.get() * 1.3) + (i_6919 as f64))) * S_6918.d[7].get()) * 0.05));
        c_6928 = m::cos(he_6927);
        s_6929 = m::sin(he_6927);
        X_6930 = B_6920.x_.get();
        f_6931 = B_6920.f_.get();
        hu_6934 = self.f_nq_750(&k_6917, &T_6921._2_.get());
        w1_6935 = self.f_nq_750(&k_6917, &T_6921._3_.get());
        w2_6936 = self.f_nq_750(&k_6917, &T_6921._4_.get());
        wd_6937 = self.f_nq_750(&k_6917, &Arr::of(vec![168.0, 120.0, 104.0]));
        h_6938 = B_6920.s_.get();
        rx_6939 = self.f_R_986(0.0, (-n_6923), X_6930, c_6928, s_6929, y_6926);
        a_6922 = (if (i_6919 > 1) { 0.06 } else { (if (i_6919 != 0) { 0.16 } else { 0.3 }) });;
        hu_2_9692 = self.f_mix_615(&hu_6934, &k_6917.sq_.get(), a_6922);;
        w1_2_9693 = self.f_mix_615(&w1_6935, &k_6917.sq_.get(), a_6922);;
        w2_2_9694 = self.f_mix_615(&w2_6936, &k_6917.sq_.get(), a_6922);;
        wd_2_9695 = self.f_mix_615(&wd_6937, &k_6917.sq_.get(), (a_6922 + 0.1));;
        if (k_6917.k1_.get() > 0.1) {
            w1_2_9693 = self.f_mix_615(&w1_2_9693, &k_6917.gold_.get(), (0.5 * k_6917.k1_.get()));;
            w2_2_9694 = self.f_mix_615(&w2_2_9694, &Arr::of(vec![255.0, 156.0, 96.0]), (0.3 * k_6917.k1_.get()));;
        }
        if (S_6918.d[7].get() < 0.8) {
            self.f_rect_617_1((X_6930 - (L_6924 * 0.4)), (y_6926 + ((if (i_6919 != 0) { 2 } else { 1 }) as f64)), i64f(m::round((L_6924 * 0.8))), i_6919, &hu_2_9692, 0.35);
            if ((h_6938 > 0.5) && (i_6919 != 0)) {
                self.f_rect_617_1((X_6930 - (L_6924 * 0.25)), ((y_6926 + 2.0) + (i_6919 as f64)), i64f(m::round((L_6924 * 0.5))), (i_6919 + 1), &w1_2_9693, 0.3);
            }
        }
        m_6941 = self.f_R_986(0.0, -1.0, X_6930, c_6928, s_6929, y_6926);
        j_6940 = 0;;
        'l1: while ((j_6940 as f64) <= n_6923) {
            self.f_px_616_3((m_6941[0] + (((rx_6939[0] - m_6941[0]) * (j_6940 as f64)) / n_6923)), (m_6941[1] + (((rx_6939[1] - m_6941[1]) * (j_6940 as f64)) / n_6923)), &wd_2_9695, f64::NAN);
            j_6940 = j_6940 + 1;
        }
        if (h_6938 > 0.08) {
            self.f_pg_987(&Arr::<f64>::of(vec![(-0.6), (((-n_6923) * h_6938) - 1.0), (-0.6), -2.0, ((-L_6924) * 0.5), -2.0]), &w1_2_9693, X_6930, c_6928, s_6929, y_6926, f_6931);
            self.f_pg_987(&Arr::<f64>::of(vec![0.8, ((((-n_6923) * h_6938) * 0.86) - 1.0), 0.8, -2.0, (L_6924 * 0.55), (-1.4)]), &w2_2_9694, X_6930, c_6928, s_6929, y_6926, f_6931);
        }
        if ((h_6938 < 0.5) && (i_6919 != 0)) {
            m_2_9697 = self.f_R_986((((-L_6924) * 0.42) * f_6931), -2.0, X_6930, c_6928, s_6929, y_6926);;
            self.f_hl_618_2(m::min(m_2_9697[0], X_6930), (i64f(m::round(m_2_9697[1])) - 1), 2.max(i64f(m::round(((L_6924 * 0.42) * m::abs(f_6931))))), &w1_2_9693, f64::NAN);
        }
        f_6931 = (if (f_6931 < 0.0) { m::min(f_6931, (-0.5)) } else { m::max(f_6931, 0.5) });;
        self.f_pg_987(&Arr::<f64>::of(vec![((-L_6924) * 0.5), -1.0, (L_6924 * 0.56), (-1.4), (L_6924 * 0.4), (if (i_6919 != 0) { 1.6 } else { 0.6 }), ((-L_6924) * 0.42), (if (i_6919 != 0) { 1.6 } else { 0.6 })]), &hu_2_9692, X_6930, c_6928, s_6929, y_6926, f_6931);
        if (i_6919 != 0) {
            self.f_hl_618_2((X_6930 - (L_6924 * 0.42)), (i64f(m::round(y_6926)) - 1), i64f(m::round((L_6924 * 0.86))), &self.f_mix_615(&hu_2_9692, &w1_2_9693, 0.5), f64::NAN);
        }
        if ((S_6918.d[7].get() > 0.8) || (k_6917.wf_.get() > 0.4)) {
            self.f_hl_618_3((X_6930 - (L_6924 * 0.5)), (i64f(m::round(y_6926)) + (if (i_6919 != 0) { 2 } else { 1 })), L_6924, &k_6917.foam_.get(), 0.8);
        }
        a_2_9696 = S_6918.d[20].get();;
        if (a_2_9696 > 0.05) {
            m_3_9698 = self.f_R_986(0.0, ((-n_6923) - 1.0), X_6930, c_6928, s_6929, y_6926);;
            self.f_rect_617_1(m_3_9698[0], m_3_9698[1], (if (i_6919 > 1) { 2 } else { 1 }), (if (i_6919 > 1) { 2 } else { 1 }), &Arr::of(vec![255.0, 232.0, 160.0]), a_2_9696);
            self.f_glo_731_0(&k_6917, m_3_9698[0], m_3_9698[1], (5 + (i_6919 * 3)), &Arr::of(vec![255.0, 176.0, 80.0]), ((0.5 * a_2_9696) * self.f_clamp_2_0(((X_6930 - ((if (i_6919 != 0) { 74 } else { 53 }) as f64)) / 6.0), 0, 1)));
            j_2_9699 = 0;;
            'l2: while (j_2_9699 < 4) {
                self.f_hl_618_0(((X_6930 - 1.0) + (i64f(m::round(m::sin(((k_6917.t_.get() * 1.3) + ((j_2_9699 * 2) as f64))))) as f64)), ((y_6926 + 3.0) + ((j_2_9699 * 2) as f64)), 2, &Arr::of(vec![255.0, 196.0, 104.0]), (((0.5 * a_2_9696) * (1.0 - ((j_2_9699 as f64) / 5.0))) * (1.0 - k_6917.dw_.get())));
                j_2_9699 = j_2_9699 + 1;
            }
        }
    }

    fn f_boats_984(&self, k_6901: &R<S12>, S_6902: &R<S8>, i_6903: i64) {
        let mut B_6904: R<S19> = <R<S19>>::u();
        let mut T_6905: R<S26> = <R<S26>>::u();
        let mut g_6906: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6907: f64 = f64::NAN;
        let mut a_6908: f64 = f64::NAN;
        let mut b_6909: f64 = f64::NAN;
        let mut sp_6910: f64 = f64::NAN;
        let mut sl_6911: f64 = f64::NAN;
        let mut moor_6912: bool = false;
        let mut tx_6913: f64 = f64::NAN;
        let mut go_6914: f64 = f64::NAN;
        let mut v_6915: f64 = f64::NAN;
        let mut bb_6916: f64 = f64::NAN;
        B_6904 = S_6902.b_.r().get(i_6903);
        T_6905 = self.g_BT_6516.get(i_6903);
        g_6906 = self.g_BA_6517.atf(S_6902.d[0].get()).atf(S_6902.d[37].get()).get(i_6903);
        dt_6907 = k_6901.dt_.get();
        moor_6912 = false;
        if (!g_6906.clone().some()) {
            a_6908 = { let a_ = 44.0; b_6909 = a_; a_ };;
            sp_6910 = vg(&([7.0, 10.0, 13.0]), i_6903);;
            sl_6911 = (if (B_6904.x_.get() < 62.0) { B_6904.s_.get() } else { 0.6 });;
        } else {
            if (g_6906.len() == 1) {
                a_6908 = { let a_ = g_6906.get(0); b_6909 = a_; a_ };;
                sp_6910 = vg(&([4.0, 6.0, 8.0]), i_6903);;
                sl_6911 = (if (m::abs((B_6904.x_.get() - g_6906.get(0))) < 3.0) { 0.0 } else { 0.8 });;
                moor_6912 = true;;
            } else {
                a_6908 = g_6906.get(0);;
                b_6909 = g_6906.get(1);;
                sp_6910 = g_6906.get(2);;
                sl_6911 = g_6906.get(3);;
            }
        }
        if (B_6904.x_.get() < a_6908) {
            B_6904.g_.set(1.0);;
        } else {
            if (B_6904.x_.get() > b_6909) {
                B_6904.g_.set(-1.0);;
            }
        }
        tx_6913 = (if (B_6904.g_.get() > 0.0) { b_6909 } else { a_6908 });;
        if ((a_6908 != b_6909) && (m::abs((B_6904.x_.get() - tx_6913)) < 1.0)) {
            B_6904.g_.set((-B_6904.g_.get()));;
        }
        go_6914 = (if ((a_6908 == b_6909) && (m::abs((B_6904.x_.get() - a_6908)) < 0.6)) { 0.0 } else { B_6904.g_.get() });
        {  let t0 = B_6904.s_.get(); let t1 = (t0 + self.f_clamp_2_1((sl_6911 - B_6904.s_.get()), ((-dt_6907) * 0.3), (dt_6907 * 0.3))); B_6904.s_.set(t1);  };
        if tr(go_6914) {
            {  let t2 = self.f_clamp_2_0((B_6904.f_.get() + ((go_6914 * dt_6907) * 0.9)), (-1), 1); B_6904.f_.set(t2); };
        }
        v_6915 = (((go_6914 * sp_6910) * self.f_clamp_2_0((B_6904.f_.get() * go_6914), 0, 1)) * (if (B_6904.s_.get() > 0.1) { 1.0 } else { 0.25 }));
        if moor_6912 {
            v_6915 = (v_6915 * self.f_clamp_2_4((m::abs((B_6904.x_.get() - a_6908)) / 6.0), 0.25, 1));;
        }
        {  let t3 = B_6904.v_.get(); let t4 = (t3 + ((v_6915 - B_6904.v_.get()) * m::min(1.0, (dt_6907 * 1.5)))); B_6904.v_.set(t4);  };
        {  let t5 = B_6904.x_.get(); let t6 = (t5 + (B_6904.v_.get() * dt_6907)); B_6904.x_.set(t6);  };
        if tr(S_6902.d[39].get()) {
            B_6904.f_.set({ let t7 = B_6904.g_.get(); if tr(t7) { t7 } else { 1.0 } });;
        }
        if (B_6904.x_.get() < 48.0) {
            return;
        }
        bb_6916 = B_6904.f_.get();
        if (m::abs(bb_6916) < 0.16) {
            B_6904.f_.set((if (bb_6916 < 0.0) { (-0.16) } else { 0.16 }));;
        }
        self.f_hull_985(&k_6901, &S_6902, i_6903, &B_6904, &T_6905);
        B_6904.f_.set(bb_6916);;
    }

    fn f_halo_621_1(&self, cx_4174: i64, cy_4175: i64, r_4176: i64, q_4177: &Arr<f64>, a_4178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4174 = cx_4174;
        let mut cy_4175 = cy_4175;
        let mut i_4179: i64 = 0;
        let mut j_4180: i64 = 0;
        let mut rr_4181: i64 = 0;
        let mut v_4182: i64 = 0;
        let mut n_4183: i64 = 0;
        let mut f_4184: f64 = f64::NAN;
        let mut q_2_8764: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8766: f64 = f64::NAN;
        rr_4181 = (r_4176 * r_4176);
        q_2_8764 = self.f_C_1(&q_4177);;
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
                    v_2_8766 = (1.0 - (m::sqrt((v_4182 as f64)) / (r_4176 as f64)));;
                    v_2_8766 = (v_2_8766 * ((a_4178 * (0.5 + (0.5 * v_2_8766))) * 1.5));;
                    n_4183 = (((((cy_4175 + j_4180) * 128) + cx_4174) + i_4179) * 3);
                    f_4184 = (1.0 / 255.0);
                    { let t0 = n_4183; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4183)) as f64) * q_2_8764.get(0)) * f_4184) * v_2_8766)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4183 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4183 + 1))) as f64) * q_2_8764.get(1)) * f_4184) * v_2_8766)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4183 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4183 + 2))) as f64) * q_2_8764.get(2)) * f_4184) * v_2_8766)); l_g_fb_5.set(t6, t8);  };
                }
                i_4179 = i_4179 + 1;
            }
            j_4180 = j_4180 + 1;
        }
    }

    fn f_glo_731_1(&self, k_4798: &R<S12>, x_4799: i64, y_4800: i64, r_4801: i64, q_4802: &Arr<f64>, a_4803: f64) {
        if k_4798.Q_.get().some() {
            let _ = k_4798.Q_.r().push(R::new(S13 { _0_: Cell::new((x_4799 as f64)), _1_: Cell::new((y_4800 as f64)), _2_: Cell::new((r_4801 as f64)), _3_: JC::new(q_4802.clone()), _4_: Cell::new(a_4803) }));
        } else {
            self.f_halo_621_1(x_4799, y_4800, r_4801, &q_4802, a_4803);
        }
    }

    fn f_ferry_988(&self, k_6949: &R<S12>, S_6950: &R<S8>) {
        let mut on_6951: f64 = f64::NAN;
        let mut x_6952: i64 = 0;
        let mut a_6953: f64 = f64::NAN;
        let mut i_6954: i64 = 0;
        let mut y_6955: i64 = 0;
        let mut w_6956: Arr<f64> = <Arr<f64>>::u();
        let mut b_6957: Arr<f64> = <Arr<f64>>::u();
        let mut d_6958: Arr<f64> = <Arr<f64>>::u();
        let mut r_6959: Arr<f64> = <Arr<f64>>::u();
        let mut l_6960: f64 = f64::NAN;
        let mut a_2_9701: f64 = f64::NAN;
        let mut i_2_9702: i64 = 0;
        let mut i_3_9703: i64 = 0;
        on_6951 = self.g_FE_6521.getf(S_6950.d[0].get());
        y_6955 = 33;
        l_6960 = (1.0 - k_6949.dw_.get());
        {  let t0 = S_6950.d[23].get(); let t1 = (t0 - k_6949.dt_.get()); S_6950.d[23].set(t1);  };
        {  let t2 = S_6950.d[24].get(); let t3 = (t2 + (((if ((S_6950.d[23].get() > 0.0) && (S_6950.d[23].get() < 11.0)) { 1.1 } else { 0.0 }) - S_6950.d[24].get()) * m::min(1.0, (k_6949.dt_.get() * 0.5)))); S_6950.d[24].set(t3);  };
        if (S_6950.d[21].get() > 146.0) {
            {  let t4 = S_6950.d[22].get(); let t5 = (t4 - k_6949.dt_.get()); S_6950.d[22].set(t5);  };
            if (tr(on_6951) && (S_6950.d[22].get() < 0.0)) {
                S_6950.d[21].set(145.9);;
                S_6950.d[22].set(9.0);;
            }
            return;
        }
        if (S_6950.d[21].get() < 36.0) {
            S_6950.d[21].set(999.0);;
            return;
        }
        a_6953 = S_6950.d[21].get();;
        {  let t6 = S_6950.d[21].get(); let t7 = (t6 - (k_6949.dt_.get() * (if tr(on_6951) { 3.1 } else { 7.0 }))); S_6950.d[21].set(t7);  };
        if ((a_6953 > 84.0) && (S_6950.d[21].get() <= 84.0)) {
            S_6950.d[23].set(15.0);;
        }
        x_6952 = i64f(m::round(S_6950.d[21].get()));;
        w_6956 = self.f_mix_615(&self.f_nq_750(&k_6949, &Arr::of(vec![255.0, 255.0, 255.0])), &k_6949.sq_.get(), 0.16);;
        b_6957 = self.f_mix_615(&self.f_nq_750(&k_6949, &Arr::of(vec![44.0, 104.0, 192.0])), &k_6949.sq_.get(), 0.2);;
        d_6958 = self.f_mix_615(&self.f_nq_750(&k_6949, &Arr::of(vec![76.0, 112.0, 168.0])), &k_6949.sq_.get(), 0.2);;
        r_6959 = self.f_mix_615(&self.f_nq_750(&k_6949, &Arr::of(vec![240.0, 120.0, 88.0])), &k_6949.sq_.get(), 0.15);;
        if (k_6949.k1_.get() > 0.1) {
            w_6956 = self.f_mix_615(&w_6956, &k_6949.gold_.get(), (0.35 * k_6949.k1_.get()));;
        }
        self.f_hl_618_1((x_6952 - 11), (y_6955 - 1), 21, &w_6956, f64::NAN);
        self.f_hl_618_1((x_6952 - 10), y_6955, 20, &b_6957, f64::NAN);
        self.f_hl_618_1((x_6952 - 9), (y_6955 + 1), 18, &b_6957, f64::NAN);
        self.f_hl_618_1((x_6952 - 6), (y_6955 - 3), 14, &w_6956, f64::NAN);
        self.f_hl_618_1((x_6952 - 6), (y_6955 - 2), 14, &self.f_mix_615(&d_6958, &Arr::of(vec![255.0, 216.0, 128.0]), l_6960), f64::NAN);
        self.f_hl_618_1((x_6952 - 4), (y_6955 - 5), 10, &w_6956, f64::NAN);
        self.f_hl_618_1((x_6952 - 4), (y_6955 - 4), 10, &w_6956, f64::NAN);
        i_6954 = 0;;
        'l1: while (i_6954 < 4) {
            self.f_px_616_0(((x_6952 - 3) + (i_6954 * 2)), (y_6955 - 4), &self.f_mix_615(&d_6958, &Arr::of(vec![255.0, 216.0, 128.0]), l_6960), f64::NAN);
            i_6954 = i_6954 + 1;
        }
        self.f_rect_617_0((x_6952 + 2), (y_6955 - 8), 3, 3, &r_6959, f64::NAN);
        self.f_hl_618_1((x_6952 + 2), (y_6955 - 8), 3, &b_6957, f64::NAN);
        i_2_9702 = 0;;
        'l2: while (i_2_9702 < 6) {
            a_2_9701 = (((k_6949.t_.get() * 0.28) + ((i_2_9702 as f64) / 6.0)) % 1.0);;
            self.f_hl_618_0((((x_6952 + 4) as f64) + (a_2_9701 * 13.0)), (((y_6955 - 9) as f64) - (a_2_9701 * 3.0)), (2 + (i32f((a_2_9701 * 3.0)) | i32i(0))), &self.f_mix_615(&k_6949.hz_.get(), &Arr::of(vec![140.0, 152.0, 180.0]), 0.45), (0.55 * (1.0 - a_2_9701)));
            i_2_9702 = i_2_9702 + 1;
        }
        self.f_hl_618_1((x_6952 + 10), (y_6955 + 1), 9, &k_6949.foam_.get(), 0.8);
        self.f_hl_618_1((x_6952 + 14), (y_6955 + 2), 14, &k_6949.foam_.get(), 0.4);
        self.f_hl_618_1((x_6952 - 13), (y_6955 + 1), 3, &k_6949.foam_.get(), 0.8);
        if (l_6960 > 0.1) {
            self.f_glo_731_1(&k_6949, x_6952, (y_6955 - 3), 11, &Arr::of(vec![255.0, 192.0, 96.0]), ((0.34 * l_6960) * self.f_clamp_2_0((((x_6952 - 58) as f64) / 8.0), 0, 1)));
            i_3_9703 = 0;;
            'l3: while (i_3_9703 < 3) {
                self.f_hl_618_1((((x_6952 - 5) + (i_3_9703 * 5)) + i64f(m::round(m::sin(((k_6949.t_.get() * 1.4) + (i_3_9703 as f64)))))), ((y_6955 + 3) + (i32i(i_3_9703) & i32i(1))), 3, &Arr::of(vec![255.0, 204.0, 120.0]), (0.45 * l_6960));
                i_3_9703 = i_3_9703 + 1;
            }
        }
    }

    fn f_shades_959(&self, k_6729: &R<S12>, S_6730: &R<S8>, Q_6731: &Arr<Arr<f64>>, lf_6732: f64, gq_6733: &Arr<f64>) {
        let mut L_6735: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_6736: f64 = f64::NAN;
        let mut n_6737: f64 = f64::NAN;
        L_6735 = {  let t0 = Arr::<Arr<f64>>::of(vec![]); k_6729.L_.set(t0.clone()); t0 };
        u_6736 = k_6729.uW_.get();
        n_6737 = k_6729.nW_.get();
        L_6735.set(1, Q_6731.get(11));;
        {  let t1 = self.f_mix_615(&Q_6731.get(12), &Q_6731.get(11), (0.4 * u_6736)); L_6735.set(2, t1); };
        L_6735.set(3, Q_6731.get(13));;
        L_6735.set(4, Q_6731.get(15));;
        {  let t2 = self.f_mix_615(&Q_6731.get(15), &Q_6731.get(13), 0.4); L_6735.set(5, t2); };
        {  let t3 = self.f_mix_615(&Q_6731.get(13), &Arr::of(vec![76.0, 88.0, 144.0]), ((0.4 * k_6729.dw_.get()) + 0.15)); L_6735.set(6, t3); };
        {  let t4 = self.f_mix_615(&L_6735.get(6), &Arr::of(vec![44.0, 52.0, 104.0]), 0.35); L_6735.set(7, t4); };
        {  let t5 = self.f_mix_615(&Q_6731.get(13), &Q_6731.get(11), (0.42 + (0.1 * u_6736))); L_6735.set(8, t5); };
        {  let t6 = self.f_mix_615(&self.f_mix_615(&Q_6731.get(13), &Q_6731.get(11), 0.3), &Q_6731.get(12), (m::min(1.0, (1.3 * k_6729.k1_.get())) + (0.5 * k_6729.k2_.get()))); L_6735.set(9, t6); };
        {  let t7 = self.f_mix_615(&Q_6731.get(12), &Q_6731.get(11), (0.22 + (0.2 * n_6737))); L_6735.set(10, t7); };
        L_6735.set(11, Q_6731.get(13));;
        {  let t8 = self.f_mix_615(&Q_6731.get(11), &Q_6731.get(13), 0.16); L_6735.set(12, t8); };
        if (lf_6732 > 0.02) {
            {  let t9 = self.f_mix_615(&L_6735.get(2), &gq_6733, (lf_6732 * 0.6)); L_6735.set(2, t9); };
            {  let t10 = self.f_mix_615(&L_6735.get(9), &gq_6733, (lf_6732 * 0.75)); L_6735.set(9, t10); };
            {  let t11 = self.f_mix_615(&L_6735.get(1), &gq_6733, (lf_6732 * 0.2)); L_6735.set(1, t11); };
            {  let t12 = self.f_mix_615(&L_6735.get(12), &gq_6733, (lf_6732 * 0.25)); L_6735.set(12, t12); };
            {  let t13 = self.f_mix_615(&L_6735.get(10), &gq_6733, (lf_6732 * 0.45)); L_6735.set(10, t13); };
            {  let t14 = self.f_mix_615(&L_6735.get(4), &gq_6733, (lf_6732 * 0.25)); L_6735.set(4, t14); };
        }
    }

    fn f_smoke_1005(&self, k_7128: &R<S12>, S_7129: &R<S8>) {
        let mut v_7130: f64 = f64::NAN;
        let mut i_7131: i64 = 0;
        let mut a_7132: f64 = f64::NAN;
        let mut x_7133: f64 = f64::NAN;
        let mut y_7134: f64 = f64::NAN;
        let mut q_7135: Arr<f64> = <Arr<f64>>::u();
        let mut w_7136: f64 = f64::NAN;
        v_7130 = S_7129.d[26].get();
        if (v_7130 < 0.03) {
            return;
        }
        q_7135 = self.f_mix_615(&k_7128.hz_.get(), &(if (k_7128.dw_.get() > 0.4) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![168.0, 176.0, 200.0]) }), 0.4);;
        i_7131 = 0;;
        'l1: while (i_7131 < 9) {
            a_7132 = (((k_7128.t_.get() * 0.13) + ((i_7131 as f64) / 9.0)) % 1.0);;
            x_7133 = ((65.0 + ((a_7132 * a_7132) * 15.0)) + ((m::sin(((a_7132 * 5.0) + (k_7128.t_.get() * 0.5))) * 1.6) * a_7132));;
            y_7134 = (30.0 - (a_7132 * 17.0));;
            w_7136 = (2.0 + (a_7132 * 5.0));;
            self.f_hl_618_0((x_7133 - (w_7136 * 0.4)), y_7134, (i32f(w_7136) | i32i(0)), &q_7135, ((v_7130 * 0.75) * (1.0 - a_7132)));
            self.f_hl_618_0(((x_7133 - (w_7136 * 0.2)) + 1.0), (y_7134 - 1.0), (i32f((w_7136 * 0.7)) | i32i(0)), &q_7135, ((v_7130 * 0.6) * (1.0 - a_7132)));
            if (a_7132 > 0.25) {
                self.f_hl_618_0(((x_7133 - (w_7136 * 0.5)) + (self.f_hsh_84_0(i_7131) * 3.0)), (y_7134 + 1.0), (i32f((w_7136 * 0.45)) | i32i(0)), &q_7135, ((v_7130 * 0.45) * (1.0 - a_7132)));
            }
            i_7131 = i_7131 + 1;
        }
    }

    fn f_fog_954(&self, k_6695: &R<S12>, q_6696: &Arr<f64>, wf_6697: f64, m_6698: i64, x0_6699: i64, x1_6700: i64, y0_6701: i64, y1_6702: i64, sd_6703: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6704: i64 = 0;
        let mut y_6705: i64 = 0;
        let mut t_6706: f64 = f64::NAN;
        let mut b_6707: f64 = f64::NAN;
        let mut c_6708: f64 = f64::NAN;
        let mut v_6709: f64 = f64::NAN;
        let mut z_6710: f64 = f64::NAN;
        let mut e_6711: f64 = f64::NAN;
        let mut j_6712: i64 = 0;
        let mut z_2_9599: f64 = f64::NAN;
        let mut v_2_9601: f64 = f64::NAN;
        let mut v_3_9602: f64 = f64::NAN;
        let mut v_4_9603: f64 = f64::NAN;
        t_6706 = k_6695.t_.get();
        x_6704 = x0_6699;;
        'l1: while (x_6704 < x1_6700) {
            'c1: {
                b_6707 = ((self.f_N1_667(((((x_6704 as f64) * 0.022) - (t_6706 * 0.02)) + (sd_6703 as f64))) - 0.5) * 7.0);;
                c_6708 = ((0.72 + (0.4 * self.f_N1_667(((((x_6704 as f64) * 0.04) + ((sd_6703 * 3) as f64)) + (t_6706 * 0.03))))) * wf_6697);;
                e_6711 = (if (m_6698 == 2) { (self.f_clamp_2_0((((x_6704 - 34) as f64) / 24.0), 0, 1) * c_6708) } else { c_6708 });;
                if (e_6711 < 0.02) {
                    break 'c1;
                }
                j_6712 = (((y0_6701 * 128) + x_6704) * 3);;
                y_6705 = y0_6701;;
                'l2: while (y_6705 < y1_6702) {
                    'c2: {
                        z_6710 = ((y_6705 as f64) + b_6707);;
                        if (m_6698 == 1) {
                            v_6709 = ((z_6710 - 22.0) / 10.0);;
                            v_2_9601 = (if (v_6709 < 0.0) { 0.0 } else { (if (v_6709 > 1.0) { 1.0 } else { v_6709 }) });;
                            z_2_9599 = (1.5 - ((if (z_6710 > 42.0) { (z_6710 - 42.0) } else { (42.0 - z_6710) }) / 30.0));;
                            v_2_9601 = (v_2_9601 * (if (z_2_9599 > 0.8) { 0.8 } else { (if (z_2_9599 < 0.0) { 0.0 } else { z_2_9599 }) }));;
                        } else {
                            if (m_6698 == 2) {
                                v_3_9602 = (((z_6710 - 43.0) + (if (x_6704 > 62) { 4.0 } else { (((x_6704 - 46) as f64) * 0.25) })) / 12.0);;
                                v_2_9601 = (if (v_3_9602 < 0.0) { 0.0 } else { (if (v_3_9602 > 0.9) { 0.9 } else { v_3_9602 }) });;
                            } else {
                                v_4_9603 = ((z_6710 - 52.0) / 12.0);;
                                v_2_9601 = ((if (v_4_9603 < 0.0) { 0.0 } else { (if (v_4_9603 > 1.0) { 1.0 } else { v_4_9603 }) }) * 0.42);;
                            }
                        }
                        v_2_9601 = (v_2_9601 * e_6711);;
                        if (v_2_9601 < 0.02) {
                            break 'c2;
                        }
                        if (v_2_9601 > 0.97) {
                            v_2_9601 = 0.97;;
                        }
                        { let t0 = j_6712; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6696.get(0) - (l_g_fb_5.geti(j_6712) as f64)) * v_2_9601)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6712 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6696.get(1) - (l_g_fb_5.geti((j_6712 + 1)) as f64)) * v_2_9601)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6712 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6696.get(2) - (l_g_fb_5.geti((j_6712 + 2)) as f64)) * v_2_9601)); l_g_fb_5.set(t6, t8);  };
                    }
                    y_6705 = y_6705 + 1; j_6712 = (j_6712 + (128 * 3));;
                }
            }
            x_6704 = x_6704 + 1;
        }
    }

    fn f_rect_617_4(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: f64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: f64 = f64::NAN;
        let mut q_2_8760: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = m::min(64.0, ((i64f(m::floor(y_4145)) as f64) + h_4147));
        q_2_8760 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while ((j_4151 as f64) < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8760, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_vl_619_1(&self, x_4161: f64, y_4162: f64, h_4163: f64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_4(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_px_616_4(&self, x_4139: f64, y_4140: i64, q_4141: [f64; 3], a_4142: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4141 = q_4141;
        let mut i_4143: i64 = 0;
        if !((((x_4139 >= 0.0) && (y_4140 >= 0)) && (x_4139 < 128.0)) && (y_4140 < 64)) {
            return;
        }
        i_4143 = ((((i32i(y_4140) | i32i(0)) * 128) + (i32f(x_4139) | i32i(0))) * 3);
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

    fn f_halo_621_2(&self, cx_4174: f64, cy_4175: i64, r_4176: i64, q_4177: &Arr<f64>, a_4178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4174 = cx_4174;
        let mut cy_4175 = cy_4175;
        let mut i_4179: f64 = f64::NAN;
        let mut j_4180: i64 = 0;
        let mut rr_4181: i64 = 0;
        let mut v_4182: f64 = f64::NAN;
        let mut n_4183: f64 = f64::NAN;
        let mut f_4184: f64 = f64::NAN;
        let mut q_2_8764: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8766: f64 = f64::NAN;
        rr_4181 = (r_4176 * r_4176);
        q_2_8764 = self.f_C_1(&q_4177);;
        cx_4174 = ((i32f(cx_4174) | i32i(0)) as f64);;
        cy_4175 = (i32i(cy_4175) | i32i(0));;
        j_4180 = (-r_4176).max((-cy_4175));;
        'l1: while ((j_4180 <= r_4176) && ((cy_4175 + j_4180) < 64)) {
            i_4179 = m::max(((-r_4176) as f64), (-cx_4174));;
            'l2: while ((i_4179 <= (r_4176 as f64)) && ((cx_4174 + i_4179) < 128.0)) {
                'c2: {
                    v_4182 = ((i_4179 * i_4179) + ((j_4180 * j_4180) as f64));;
                    if (v_4182 >= (rr_4181 as f64)) {
                        break 'c2;
                    }
                    v_2_8766 = (1.0 - (m::sqrt(v_4182) / (r_4176 as f64)));;
                    v_2_8766 = (v_2_8766 * ((a_4178 * (0.5 + (0.5 * v_2_8766))) * 1.5));;
                    n_4183 = ((((((cy_4175 + j_4180) * 128) as f64) + cx_4174) + i_4179) * 3.0);
                    f_4184 = (1.0 / 255.0);
                    { let t0 = n_4183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4183)) as f64) * q_2_8764.get(0)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 1.0))) as f64) * q_2_8764.get(1)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4183 + 2.0))) as f64) * q_2_8764.get(2)) * f_4184) * v_2_8766)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4179 = i_4179 + 1.0;
            }
            j_4180 = j_4180 + 1;
        }
    }

    fn f_glo_731_2(&self, k_4798: &R<S12>, x_4799: f64, y_4800: i64, r_4801: i64, q_4802: &Arr<f64>, a_4803: f64) {
        if k_4798.Q_.get().some() {
            let _ = k_4798.Q_.r().push(R::new(S13 { _0_: Cell::new(x_4799), _1_: Cell::new((y_4800 as f64)), _2_: Cell::new((r_4801 as f64)), _3_: JC::new(q_4802.clone()), _4_: Cell::new(a_4803) }));
        } else {
            self.f_halo_621_2(x_4799, y_4800, r_4801, &q_4802, a_4803);
        }
    }

    fn f_ship_993(&self, k_6994: &R<S12>, S_6995: &R<S8>, a_6996: f64) {
        let mut on_6997: bool = false;
        let mut x_6998: i64 = 0;
        let mut y_6999: i64 = 0;
        let mut q_7000: Arr<f64> = <Arr<f64>>::u();
        let mut p_7001: Arr<f64> = <Arr<f64>>::u();
        let mut i_7002: i64 = 0;
        on_6997 = (S_6995.d[0].get() == 4.0);
        if ((S_6995.d[42].get()).is_nan()) {
            S_6995.d[42].set(((if on_6997 { 64 } else { 999 }) as f64));;
        }
        if (S_6995.d[42].get() > 147.0) {
            if (!on_6997 || (a_6996 < 0.8)) {
                return;
            }
            S_6995.d[42].set(37.0);;
        }
        {  let t0 = S_6995.d[42].get(); let t1 = (t0 + (k_6994.dt_.get() * (if on_6997 { 1.5 } else { 13.0 }))); S_6995.d[42].set(t1);  };
        x_6998 = i64f(m::round(S_6995.d[42].get()));
        y_6999 = 42;
        q_7000 = self.f_mix_615(&k_6994.shq_.get(), &k_6994.hz_.get(), (0.25 * a_6996));
        p_7001 = self.f_mix_615(&self.f_mix_615(&k_6994.shq_.get(), &k_6994.wt_.get(), 0.5), &k_6994.hz_.get(), (0.4 * a_6996));
        self.f_rect_617_0((x_6998 - 17), (y_6999 - 3), 34, 4, &q_7000, f64::NAN);
        self.f_hl_618_1((x_6998 - 15), (y_6999 + 1), 30, &q_7000, f64::NAN);
        self.f_rect_617_0((x_6998 - 17), (y_6999 - 5), 6, 2, &q_7000, f64::NAN);
        i_7002 = 0;;
        'l1: while (i_7002 < 8) {
            self.f_px_616_0(((x_6998 + 17) + i_7002), ((y_6999 - 4) - (i32i(i_7002) >> (1 & 31))), &q_7000, f64::NAN);
            i_7002 = i_7002 + 1;
        }
        Arr::of([-10.0, 0.0, 10.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut d_7003: f64 = b0_; let mut n_7004: i64 = b1_;         let mut h_7005: f64 = f64::NAN;
        h_7005 = vg(&([20.0, 24.0, 19.0]), n_7004);
        self.f_vl_619_1(((x_6998 as f64) + d_7003), ((y_6999 as f64) - h_7005), h_7005, &q_7000, f64::NAN);
        self.f_rect_617_2((((x_6998 as f64) + d_7003) - 4.0), (y_6999 - 8), 9, 4, &p_7001, f64::NAN);
        self.f_rect_617_2((((x_6998 as f64) + d_7003) - 4.0), (y_6999 - 13), 8, 4, &p_7001, f64::NAN);
        self.f_rect_617_2((((x_6998 as f64) + d_7003) - 3.0), (y_6999 - 17), 7, 3, &p_7001, f64::NAN);
 });
        if (k_6994.dw_.get() < 0.9) {
            Arr::of([-14.0, 0.0, 18.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut d_7006: f64 = b0_; let mut n_7007: i64 = b1_;         self.f_px_616_4(((x_6998 as f64) + d_7006), ((y_6999 - 5) - (if (n_7007 == 1) { 20 } else { 1 })), [255.0, 216.0, 144.0], f64::NAN);
        self.f_glo_731_2(&k_6994, ((x_6998 as f64) + d_7006), ((y_6999 - 6) - (if (n_7007 == 1) { 19 } else { 0 })), 7, &Arr::of(vec![255.0, 184.0, 96.0]), ((0.4 * (1.0 - k_6994.dw_.get())) * self.f_clamp_2_0(((((x_6998 as f64) + d_7006) - 74.0) / 4.0), 0, 1)));
 });
        }
    }

    fn f_mole_990(&self, k_6977: &R<S12>, S_6978: &R<S8>) {
        let mut L_6979: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6980: i64 = 0;
        let mut v_6981: f64 = f64::NAN;
        let mut f_6982: f64 = f64::NAN;
        let mut a_6983: f64 = f64::NAN;
        let mut w_6984: Arr<f64> = <Arr<f64>>::u();
        let mut s_6985: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9710: i64 = 0;
        L_6979 = k_6977.L_.get();
        f_6982 = S_6978.lp_.r().get(3);
        w_6984 = self.f_mix_615(&L_6979.get(2), &k_6977.sq_.get(), 0.08);
        s_6985 = self.f_mix_615(&L_6979.get(9), &L_6979.get(2), 0.3);
        self.f_rect_617_0(104, 42, 24, 1, &w_6984, f64::NAN);
        self.f_rect_617_0(103, 43, 25, 2, &L_6979.get(3), f64::NAN);
        self.f_hl_618_1(105, 43, 23, &L_6979.get(8), f64::NAN);
        i_6980 = 0;;
        'l1: while (i_6980 < 5) {
            self.f_hl_618_2((((103 + (i_6980 * 5)) as f64) + (((k_6977.t_.get() * 0.7) + ((i_6980 as f64) * 2.3)) % 3.0)), 45, 3, &k_6977.foam_.get(), 0.5);
            i_6980 = i_6980 + 1;
        }
        self.f_rect_617_0(109, 34, 5, 8, &w_6984, f64::NAN);
        self.f_vl_619_0(113, 34, 8, &L_6979.get(8), f64::NAN);
        self.f_vl_619_0(109, 34, 8, &self.f_mix_615(&w_6984, &(if (k_6977.k1_.get() > 0.1) { k_6977.gold_.get() } else { w_6984.clone() }), 0.7), f64::NAN);
        self.f_hl_618_1(108, 41, 7, &L_6979.get(8), f64::NAN);
        self.f_hl_618_1(108, 33, 7, &w_6984, f64::NAN);
        self.f_rect_617_0(110, 30, 3, 3, &self.f_mix_615(&self.f_nq_750(&k_6977, &Arr::of(vec![124.0, 148.0, 192.0])), &Arr::of(vec![255.0, 224.0, 144.0]), f_6982), f64::NAN);
        self.f_hl_618_1(109, 29, 5, &self.f_nq_750(&k_6977, &Arr::of(vec![232.0, 88.0, 76.0])), f64::NAN);
        self.f_hl_618_1(110, 28, 3, &self.f_nq_750(&k_6977, &Arr::of(vec![232.0, 88.0, 76.0])), f64::NAN);
        self.f_hl_618_1(109, 37, 5, &self.f_nq_750(&k_6977, &Arr::of(vec![232.0, 88.0, 76.0])), f64::NAN);
        if (S_6978.d[5].get() > 0.2) {
            self.f_hl_618_1(104, 41, 4, &k_6977.sc_.get(), S_6978.d[5].get());
            self.f_hl_618_1(115, 41, 13, &k_6977.sc_.get(), S_6978.d[5].get());
            self.f_hl_618_1(110, 27, 3, &k_6977.sc_.get(), S_6978.d[5].get());
            self.f_hl_618_1(109, 28, 1, &k_6977.sc_.get(), S_6978.d[5].get());
            self.f_hl_618_1(113, 28, 1, &k_6977.sc_.get(), S_6978.d[5].get());
        }
        if (f_6982 > 0.03) {
            a_6983 = (0.6 + (0.4 * m::sin((k_6977.t_.get() * 0.8))));;
            self.f_px_616_1(111, 31, [255.0, 251.0, 228.0], f_6982);
            v_6981 = (f_6982 * ((1.0 - (0.5 * k_6977.dw_.get())) - (0.35 * k_6977.uW_.get())));;
            self.f_glo_731_1(&k_6977, 111, 31, 10, &Arr::of(vec![255.0, 200.0, 104.0]), (v_6981 * (0.3 + (0.25 * a_6983))));
            self.f_glo_731_1(&k_6977, 111, 31, 26, &Arr::of(vec![255.0, 200.0, 104.0]), (v_6981 * (0.08 + (0.16 * a_6983))));
            i_2_9710 = 0;;
            'l2: while (i_2_9710 < 4) {
                self.f_hl_618_1((110 + i64f(m::round(m::sin(((k_6977.t_.get() * 1.2) + ((i_2_9710 as f64) * 1.9)))))), (46 + (i_2_9710 * 2)), 3, &Arr::of(vec![255.0, 208.0, 128.0]), (((0.55 * f_6982) * (1.0 - k_6977.dw_.get())) * (1.0 - ((i_2_9710 as f64) / 5.0))));
                i_2_9710 = i_2_9710 + 1;
            }
        }
    }

    fn f_mp_999_0(&self, x_7073: i64, y_7074: i64, q_7075: &Arr<f64>, a_7076: f64) {
        self.f_px_616_0((self.g_MX_6530.get() - x_7073), (y_7074 + self.g_MY_6531.get()), &q_7075, a_7076);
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

    fn f_mp_999_1(&self, x_7073: f64, y_7074: f64, q_7075: &Arr<f64>, a_7076: f64) {
        self.f_px_616_5((self.g_MX_6530.get() - i64f(m::floor(x_7073))), (y_7074 + (self.g_MY_6531.get() as f64)), &q_7075, a_7076);
    }

    fn f_burst_1008(&self, tt_7169: f64, v_7170: f64, b_7171: i64, F_7172: &Arr<f64>, G_7173: &Arr<f64>, E_7174: &Arr<f64>) {
        let mut A_7175: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut i_7176: i64 = 0;
        let mut j_7177: i64 = 0;
        let mut y_7178: i64 = 0;
        let mut x_7179: i64 = 0;
        let mut p_7180: [f64; 5] = <[f64; 5]>::u();
        let mut T_7181: f64 = f64::NAN;
        let mut h_7182: f64 = f64::NAN;
        let mut s_7183: f64 = f64::NAN;
        let mut c_7184: f64 = f64::NAN;
        let mut w0_7185: f64 = f64::NAN;
        let mut a_7186: f64 = f64::NAN;
        let mut z_7187: f64 = f64::NAN;
        let mut H0_7188: f64 = f64::NAN;
        let mut th_7189: f64 = f64::NAN;
        let mut n_7190: f64 = f64::NAN;
        let mut e_7191: f64 = f64::NAN;
        let mut l_7192: i64 = 0;
        let mut r_7193: i64 = 0;
        let mut i_2_9806: i64 = 0;
        let mut p_3_9808: [f64; 5] = <[f64; 5]>::u();
        let mut T_3_9810: f64 = f64::NAN;
        let mut a_2_9812: f64 = f64::NAN;
        let mut h_3_9815: f64 = f64::NAN;
        let mut y_2_9817: f64 = f64::NAN;
        let mut y_4_9819: f64 = f64::NAN;
        let mut y_5_9820: i64 = 0;
        let mut s_3_9822: f64 = f64::NAN;
        let mut n_3_9826: i64 = 0;
        let mut x_3_9831: f64 = f64::NAN;
        let mut x_4_9832: f64 = f64::NAN;
        let mut x_5_9833: i64 = 0;
        let mut z_3_9835: f64 = f64::NAN;
        let mut z_4_9836: f64 = f64::NAN;
        let mut j_3_9838: i64 = 0;
        A_7175 = self.g_PL_6541.get((((b_7171 % 3) + 3) % 3));
        i_7176 = 0;;
        'l1: while (i_7176 < A_7175.len()) {
            'c1: {
                p_7180 = A_7175.get(i_7176);;
                T_7181 = (tt_7169 - p_7180[4]);;
                if ((T_7181 <= 0.0) || (T_7181 > 1.5)) {
                    break 'c1;
                }
                H0_7188 = ((p_7180[1] * v_7170) * (0.92 + (0.16 * self.f_hsh_84_1((((b_7171 as f64) * 3.7) + (i_7176 as f64))))));;
                a_7186 = m::min(1.0, (T_7181 / 0.42));;
                h_7182 = (H0_7188 * (1.0 - ((1.0 - a_7186) * (1.0 - a_7186))));;
                if (T_7181 > 0.6) {
                    h_7182 = (h_7182 * (1.0 - (m::sq(((T_7181 - 0.6) / 0.9)) * 0.8)));;
                }
                th_7189 = self.f_clamp_2_0(((T_7181 - 0.42) / 0.85), 0, 1);;
                y_7178 = 0;;
                'l2: while ((y_7178 as f64) < h_7182) {
                    s_7183 = ((y_7178 as f64) / h_7182);;
                    c_7184 = ((53.0 + (p_7180[0] * 1.16)) + ((p_7180[3] * m::pow(((y_7178 as f64) / H0_7188), 1.5)) * (0.8 + (0.5 * th_7189))));;
                    w0_7185 = ((((p_7180[2] * 0.86) * m::pow((1.0 - s_7183), 0.7)) * (1.0 - (0.3 * th_7189))) + 0.35);;
                    n_7190 = self.f_hsh_84_1(((((y_7178 as f64) * 1.7) + ((i_7176 as f64) * 9.1)) + ((b_7171 as f64) * 5.3)));;
                    e_7191 = self.f_hsh_84_1(((((y_7178 as f64) * 2.9) + ((i_7176 as f64) * 4.3)) + (b_7171 as f64)));;
                    l_7192 = i64f(m::round((((c_7184 - w0_7185) - ((if (n_7190 > 0.6) { 1 } else { 0 }) as f64)) - ((if (s_7183 < 0.4) { i64f(m::round((((0.4 - s_7183) * 9.0) * n_7190))) } else { 0 }) as f64))));
                    r_7193 = i64f(m::round(((c_7184 + (w0_7185 * 0.8)) + ((if ((e_7191 > 0.76) && (s_7183 > 0.4)) { 1 } else { 0 }) as f64))));
                    x_7179 = l_7192;;
                    'l3: while (x_7179 <= r_7193) {
                        'c3: {
                            z_7187 = self.f_N1_667((((((x_7179 as f64) + ((y_7178 as f64) * 0.5)) * 0.41) + ((i_7176 as f64) * 3.3)) + (b_7171 as f64)));;
                            if (((s_7183 > 0.62) && (n_7190 > 0.8)) && (x_7179 > l_7192)) {
                                break 'c3;
                            }
                            if ((th_7189 > 0.0) && (z_7187 < ((th_7189 * (0.35 + (0.85 * s_7183))) + (((self.f_hsh_84_1((((x_7179 as f64) * 3.1) + ((i64f(m::floor((((y_7178 as f64) + (tt_7169 * 26.0)) / 3.0))) as f64) * 1.9))) - 0.5) * 0.3) * th_7189)))) {
                                break 'c3;
                            }
                            a_2_9812 = ((((x_7179 - l_7192) as f64) + 0.5) / (((r_7193 - l_7192) + 1) as f64));;
                            self.f_mp_999_0(x_7179, (55 - y_7178), &(if ((a_2_9812 > 0.78) && ((r_7193 - l_7192) > 1)) { E_7174.clone() } else { (if ((a_2_9812 > 0.56) && ((r_7193 - l_7192) > 2)) { G_7173.clone() } else { F_7172.clone() }) }), f64::NAN);
                        }
                        x_7179 = x_7179 + 1;
                    }
                    y_7178 = y_7178 + 1;
                }
                j_7177 = 0;;
                'l4: while (j_7177 < 4) {
                    'c4: {
                        z_3_9835 = ((T_7181 - 0.16) - ((j_7177 as f64) * 0.07));;
                        if ((z_3_9835 < 0.0) || (z_3_9835 > 1.1)) {
                            break 'c4;
                        }
                        x_3_9831 = ((((53.0 + (p_7180[0] * 1.16)) + (p_7180[3] * 0.7)) + ((self.f_hsh_84_1(((((i_7176 * 5) as f64) + ((j_7177 as f64) * 2.3)) + (b_7171 as f64))) - 0.35) * 5.0)) + (z_3_9835 * (7.0 + (7.0 * self.f_hsh_84_1((((i_7176 as f64) + ((j_7177 as f64) * 7.7)) + (b_7171 as f64)))))));;
                        y_2_9817 = (((55.0 - (H0_7188 * (0.72 + (0.12 * (j_7177 as f64))))) - (z_3_9835 * 24.0)) + ((z_3_9835 * z_3_9835) * 48.0));;
                        if (y_2_9817 > 55.0) {
                            break 'c4;
                        }
                        self.f_mp_999_1(x_3_9831, y_2_9817, &F_7172, f64::NAN);
                        if ((i32i(j_7177) & i32i(1)) != 0) {
                            self.f_mp_999_1((x_3_9831 - 1.0), (y_2_9817 - ((if (z_3_9835 > 0.4) { 1 } else { 0 }) as f64)), &G_7173, f64::NAN);
                        }
                    }
                    j_7177 = j_7177 + 1;
                }
            }
            i_7176 = i_7176 + 1;
        }
        i_2_9806 = 0;;
        'l5: while (i_2_9806 < 24) {
            'c5: {
                T_3_9810 = ((tt_7169 - 0.55) - (0.65 * self.f_hsh_84_1((((i_2_9806 as f64) * 3.9) + (b_7171 as f64)))));;
                if ((T_3_9810 < 0.0) || (T_3_9810 > 0.85)) {
                    break 'c5;
                }
                p_3_9808 = A_7175.getf(((i_2_9806 as f64) % (A_7175.len() as f64)));;
                s_3_9822 = (0.35 + (0.6 * self.f_hsh_84_1((((i_2_9806 as f64) * 6.1) + (b_7171 as f64)))));;
                x_4_9832 = ((((53.0 + (p_3_9808[0] * 1.16)) + (p_3_9808[3] * s_3_9822)) + ((self.f_hsh_84_1(((i_2_9806 as f64) * 2.7)) - 0.4) * 6.0)) + (T_3_9810 * 11.0));;
                y_4_9819 = (((55.0 - ((p_3_9808[1] * v_7170) * s_3_9822)) + (T_3_9810 * 5.0)) + ((T_3_9810 * T_3_9810) * 34.0));;
                j_3_9838 = 0;;
                'l6: while (j_3_9838 < 4) {
                    if ((y_4_9819 - (j_3_9838 as f64)) < 56.0) {
                        self.f_mp_999_1((x_4_9832 - ((j_3_9838 as f64) * 0.45)), (y_4_9819 - (j_3_9838 as f64)), &(if (j_3_9838 < 2) { F_7172.clone() } else { G_7173.clone() }), (1.0 - ((j_3_9838 as f64) * 0.16)));
                    }
                    j_3_9838 = j_3_9838 + 1;
                }
            }
            i_2_9806 = i_2_9806 + 1;
        }
        h_3_9815 = ((self.f_smooth01_150(tt_7169, 0.0, 0.18) * (1.0 - self.f_smooth01_150(tt_7169, 0.75, 1.7))) * v_7170);;
        if (h_3_9815 > 0.03) {
            x_5_9833 = 37;;
            'l7: while (x_5_9833 < 71) {
                z_4_9836 = (1.0 - m::sq((((x_5_9833 - 54) as f64) / 17.5)));;
                n_3_9826 = i64f(m::round((h_3_9815 * ((1.3 + ((3.4 * m::max(0.0, z_4_9836)) * (0.45 + (0.75 * self.f_hsh_84_1(((((i32i(x_5_9833) >> (1 & 31)) as f64) * 1.37) + (b_7171 as f64))))))) + (if (self.f_hsh_84_1((((x_5_9833 as f64) * 2.3) + ((b_7171 * 7) as f64))) > 0.7) { 1.4 } else { 0.0 })))));;
                y_5_9820 = 0;;
                'l8: while (y_5_9820 < n_3_9826) {
                    self.f_mp_999_0((x_5_9833 + (i32i(y_5_9820) >> (2 & 31))), (55 - y_5_9820), &(if ((y_5_9820 > 0) || (n_3_9826 < 3)) { F_7172.clone() } else { G_7173.clone() }), f64::NAN);
                    y_5_9820 = y_5_9820 + 1;
                }
                x_5_9833 = x_5_9833 + 1;
            }
        }
    }

    fn f_molewave_1030(&self, k_7377: &R<S12>, S_7378: &R<S8>, Q_7379: &Arr<Arr<f64>>) {
        let mut v_7380: f64 = f64::NAN;
        let mut z_7381: f64 = f64::NAN;
        let mut b_7382: i64 = 0;
        let mut u_7383: f64 = f64::NAN;
        let mut F_7384: Arr<f64> = <Arr<f64>>::u();
        v_7380 = self.f_clamp_2_0(((S_7378.d[7].get() - 1.3) * 1.6), 0, 1);
        z_7381 = ({ let t0 = S_7378.d[43].get(); if tr(t0) { t0 } else { 0.0 } } + 0.5);
        b_7382 = i64f(m::floor(z_7381));
        u_7383 = (z_7381 - (b_7382 as f64));
        F_7384 = self.f_mix_615(&k_7377.foam_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        if (((v_7380 < 0.05) || (u_7383 < 0.36)) || (u_7383 > 0.7)) {
            return;
        }
        self.g_MX_6530.set(164);;
        self.g_MY_6531.set((-11));;
        self.f_burst_1008(((u_7383 - 0.36) * 5.8), (v_7380 * 0.72), b_7382, &F_7384, &self.f_mix_615(&F_7384, &Q_7379.get(8), 0.36), &self.f_mix_615(&F_7384, &Q_7379.get(8), 0.68));
        self.g_MX_6530.set(138);;
        self.g_MY_6531.set(0);;
    }

    fn f_swell_1007(&self, u_7147: f64, v_7148: f64, b_7149: i64, F_7150: &Arr<f64>, sw_7151: &Arr<f64>, sm_7152: &Arr<f64>, sd_7153: &Arr<f64>, S_7154: &R<S8>) {
        let mut p_7155: f64 = f64::NAN;
        let mut X_7156: i64 = 0;
        let mut z_7157: f64 = f64::NAN;
        let mut HH_7158: f64 = f64::NAN;
        let mut B_7159: f64 = f64::NAN;
        let mut rc_7160: f64 = f64::NAN;
        let mut y_7161: i64 = 0;
        let mut x_7162: i64 = 0;
        let mut s_7163: f64 = f64::NAN;
        let mut l_7164: i64 = 0;
        let mut r_7165: i64 = 0;
        let mut c_7166: i64 = 0;
        let mut n_7167: i64 = 0;
        let mut q_7168: i64 = 0;
        let mut y_2_9795: i64 = 0;
        let mut s_3_9797: f64 = f64::NAN;
        let mut x_3_9802: i64 = 0;
        let mut x_4_9803: i64 = 0;
        let mut q_3_9805: i64 = 0;
        p_7155 = self.f_clamp_2_0((u_7147 / 0.4), 0, 1);
        X_7156 = i64f(m::round((6.0 + (42.0 * p_7155))));
        z_7157 = (if (u_7147 < 0.4) { self.f_smooth01_150(p_7155, 0.0, 0.4) } else { (1.0 - self.f_smooth01_150(u_7147, 0.4, 0.5)) });
        HH_7158 = ((((10.0 + (9.0 * p_7155)) + (((i32i(b_7149) & i32i(1)) as f64) * 1.5)) * z_7157) * v_7148);
        B_7159 = (34.0 - (6.0 * p_7155));
        rc_7160 = (2.0 + ((8.0 * p_7155) * p_7155));
        n_7167 = i64f(m::round(HH_7158));
        if (HH_7158 < 1.0) {
            return;
        }
        y_7161 = 0;;
        'l1: while (y_7161 < n_7167) {
            s_7163 = (((y_7161 as f64) + 0.5) / (n_7167 as f64));;
            l_7164 = i64f(m::round(((((X_7156 as f64) - ((B_7159 * m::pow((1.0 - s_7163), 0.62)) * (1.0 - (0.35 * s_7163)))) + ((rc_7160 * m::pow(s_7163, 5.0)) * 0.75)) + ((if ((s_7163 > 0.4) && (self.f_hsh_84_1((((y_7161 as f64) * 2.7) + (b_7149 as f64))) > 0.6)) { 1 } else { 0 }) as f64))));;
            r_7165 = i64f(m::round(((((X_7156 + 4) as f64) - (5.5 * m::sin((m::min(1.0, (s_7163 * 1.25)) * 3.141592653589793)))) + (rc_7160 * m::pow(s_7163, 2.6)))));;
            c_7166 = i64f(m::round((3.0 + ((3.5 * p_7155) * (1.0 - (s_7163 * 0.6))))));;
            x_7162 = 4.max(l_7164);;
            'l2: while ((x_7162 <= r_7165) && (x_7162 < 68)) {
                q_7168 = (x_7162 - l_7164);;
                self.f_mp_999_0(x_7162, (55 - y_7161), &(if (((s_7163 > 0.86) && (((r_7165 - x_7162) < 5) || (q_7168 < 3))) || (q_7168 < (if (s_7163 > 0.6) { 2 } else { (if (s_7163 > 0.2) { 1 } else { 0 }) }))) { F_7150.clone() } else { (if ((r_7165 - x_7162) < c_7166) { (if (((r_7165 - x_7162) == 0) && (s_7163 < 0.6)) { sm_7152.clone() } else { sd_7153.clone() }) } else { (if (s_7163 > 0.62) { sw_7151.clone() } else { (if (s_7163 > 0.3) { sm_7152.clone() } else { (if (((i32i((x_7162 + y_7161)) & i32i(3)) != 0) || (s_7163 > 0.2)) { sm_7152.clone() } else { sd_7153.clone() }) }) }) }) }), f64::NAN);
                x_7162 = x_7162 + 1;
            }
            y_7161 = y_7161 + 1;
        }
        if ((p_7155 > 0.5) && (n_7167 > 6)) {
            x_3_9802 = i64f(m::round(((X_7156 as f64) + rc_7160)));;
            y_2_9795 = (55 - n_7167);;
            self.f_mp_999_0((x_3_9802 + 1), (y_2_9795 + 2), &F_7150, f64::NAN);
            self.f_mp_999_0((x_3_9802 + 2), (y_2_9795 + 3), &F_7150, f64::NAN);
            if (p_7155 > 0.8) {
                self.f_mp_999_0((x_3_9802 + 1), (y_2_9795 + 3), &F_7150, f64::NAN);
                self.f_mp_999_0((x_3_9802 + 2), (y_2_9795 + 4), &F_7150, f64::NAN);
                self.f_mp_999_0((x_3_9802 + 3), (y_2_9795 + 5), &F_7150, f64::NAN);
            }
            q_3_9805 = 0;;
            'l3: while (q_3_9805 < 6) {
                s_3_9797 = (((u_7147 * 14.0) + ((q_3_9805 as f64) * 0.19)) % 1.0);;
                self.f_mp_999_1(((((x_3_9802 - 3) as f64) + ((q_3_9805 as f64) * 0.6)) + (s_3_9797 * 9.0)), (((y_2_9795 as f64) - (s_3_9797 * 3.0)) - ((i32i(q_3_9805) & i32i(1)) as f64)), &F_7150, (0.95 - (s_3_9797 * 0.5)));
                q_3_9805 = q_3_9805 + 1;
            }
        }
        x_4_9803 = (-3);;
        'l4: while (x_4_9803 < 9) {
            self.f_mp_999_0((X_7156 + x_4_9803), 54, &F_7150, f64::NAN);
            x_4_9803 = x_4_9803 + 1;
        }
        {  let t0 = ((self.f_clamp_2_0((1.0 - (((X_7156 - 42).abs() as f64) / 20.0)), 0, 1) * HH_7158) * 0.62); S_7154.d[35].set(t0); };
    }

    fn f_breaker_1006(&self, k_7137: &R<S12>, S_7138: &R<S8>, Q_7139: &Arr<Arr<f64>>) {
        let mut v_7140: f64 = f64::NAN;
        let mut b_7141: i64 = 0;
        let mut u_7142: f64 = f64::NAN;
        let mut F_7143: Arr<f64> = <Arr<f64>>::u();
        let mut sw_7144: Arr<f64> = <Arr<f64>>::u();
        let mut sm_7145: Arr<f64> = <Arr<f64>>::u();
        let mut sd_7146: Arr<f64> = <Arr<f64>>::u();
        v_7140 = self.f_clamp_2_0(((S_7138.d[7].get() - 1.3) * 1.6), 0, 1);
        S_7138.d[43].set(((if ((S_7138.d[43].get()).is_nan()) { 0.1 } else { S_7138.d[43].get() }) + (k_7137.dt_.get() / 5.8)));;
        S_7138.d[35].set(0.0);;
        if (v_7140 < 0.03) {
            S_7138.d[44].set(0.0);;
            return;
        }
        b_7141 = i64f(m::floor(S_7138.d[43].get()));
        u_7142 = (S_7138.d[43].get() - (b_7141 as f64));
        F_7143 = self.f_mix_615(&k_7137.foam_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sw_7144 = self.f_mix_615(&self.f_mix_615(&Q_7139.get(8), &Q_7139.get(7), 0.3), &Arr::of(vec![56.0, 180.0, 176.0]), (0.3 + (0.22 * k_7137.dw_.get())));
        sm_7145 = self.f_mix_615(&sw_7144, &Q_7139.get(9), 0.55);
        sd_7146 = self.f_mix_615(&Q_7139.get(9), &Arr::of(vec![6.0, 36.0, 56.0]), 0.6);
        S_7138.d[45].set(v_7140);;
        self.g_MX_6530.set(138);;
        self.g_MY_6531.set(0);;
        if (u_7142 < 0.5) {
            self.f_swell_1007(u_7142, v_7140, b_7141, &F_7143, &sw_7144, &sm_7145, &sd_7146, &S_7138);
        }
        if ((u_7142 > 0.36) && (u_7142 < 0.76)) {
            self.f_burst_1008(((u_7142 - 0.36) * 5.8), v_7140, b_7141, &F_7143, &self.f_mix_615(&F_7143, &Q_7139.get(8), 0.36), &self.f_mix_615(&F_7143, &Q_7139.get(8), 0.68));
        }
    }

    fn f_lerp_3_0(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_moored_989(&self, k_6961: &R<S12>, S_6962: &R<S8>) {
        let mut r_6963: f64 = f64::NAN;
        let mut wk9_6964: f64 = f64::NAN;
        let mut y_6965: i64 = 0;
        let mut x_6966: i64 = 0;
        let mut w_6967: Arr<f64> = <Arr<f64>>::u();
        let mut h_6968: Arr<f64> = <Arr<f64>>::u();
        let mut d_6969: Arr<f64> = <Arr<f64>>::u();
        let mut o_6970: Arr<f64> = <Arr<f64>>::u();
        let mut i_6971: i64 = 0;
        let mut m_6972: f64 = f64::NAN;
        let mut tl_6973: i64 = 0;
        let mut ro_6974: Arr<f64> = <Arr<f64>>::u();
        let mut s_6975: i64 = 0;
        let mut a_6976: f64 = f64::NAN;
        let mut y_2_9704: i64 = 0;
        let mut i_2_9705: i64 = 0;
        let mut i_3_9706: i64 = 0;
        let mut i_4_9707: i64 = 0;
        let mut a_3_9709: Arr<f64> = <Arr<f64>>::u();
        r_6963 = S_6962.d[7].get();
        wk9_6964 = S_6962.d[24].get();
        y_6965 = ((53 - i64f(m::round(({ let t0 = S_6962.d[35].get(); if tr(t0) { t0 } else { 0.0 } } * 0.4)))) + i64f(m::round((((m::sin((k_6961.t_.get() * 0.95)) * (0.45 + (r_6963 * 0.8))) + (m::sin((k_6961.t_.get() * 2.1)) * wk9_6964)) - (r_6963 * 0.3)))));
        x_6966 = 108;
        w_6967 = self.f_nq_750(&k_6961, &Arr::of(vec![255.0, 250.0, 240.0]));
        h_6968 = self.f_nq_750(&k_6961, &Arr::of(vec![236.0, 96.0, 72.0]));
        d_6969 = self.f_nq_750(&k_6961, &Arr::of(vec![44.0, 92.0, 148.0]));
        o_6970 = self.f_nq_750(&k_6961, &Arr::of(vec![255.0, 184.0, 88.0]));
        m_6972 = ((m::sin(((k_6961.t_.get() * 0.95) + 1.0)) * (0.4 + (r_6963 * 0.7))) + (m::sin(((k_6961.t_.get() * 2.1) + 0.8)) * wk9_6964));
        tl_6973 = i64f(m::round((m_6972 * 0.55)));
        ro_6974 = self.f_nq_750(&k_6961, &Arr::of(vec![232.0, 216.0, 184.0]));
        i_6971 = 0;;
        'l1: while (i_6971 < 14) {
            self.f_px_616_2((((x_6966 - 4) as f64) - ((m_6972 * 0.12) * (i_6971 as f64))), ((y_6965 - 4) - i_6971), &self.f_nq_750(&k_6961, &Arr::of(vec![168.0, 120.0, 104.0])), f64::NAN);
            i_6971 = i_6971 + 1;
        }
        i_2_9705 = 0;;
        'l2: while (i_2_9705 < 11) {
            self.f_px_616_3((((x_6966 - 4) as f64) - ((i_2_9705 as f64) * 0.9)), (((y_6965 - 14) as f64) + ((i_2_9705 as f64) * 0.95)), &ro_6974, 0.55);
            i_2_9705 = i_2_9705 + 1;
        }
        i_3_9706 = 0;;
        'l3: while (i_3_9706 < 12) {
            self.f_px_616_3((((x_6966 - 4) as f64) + ((i_3_9706 as f64) * 1.15)), (((y_6965 - 15) as f64) + ((i_3_9706 as f64) * 0.95)), &ro_6974, 0.55);
            i_3_9706 = i_3_9706 + 1;
        }
        self.f_vl_619_0((x_6966 - 12), ((y_6965 - 4) - tl_6973), 3, &w_6967, f64::NAN);
        self.f_vl_619_0((x_6966 - 11), ((y_6965 - 3) - tl_6973), 2, &w_6967, f64::NAN);
        self.f_vl_619_0((x_6966 + 12), ((y_6965 - 5) + tl_6973), 4, &w_6967, f64::NAN);
        self.f_vl_619_0((x_6966 + 11), ((y_6965 - 3) + tl_6973), 2, &w_6967, f64::NAN);
        self.f_hl_618_1((x_6966 - 11), (y_6965 - 2), 23, &w_6967, f64::NAN);
        self.f_hl_618_1((x_6966 - 11), (y_6965 - 1), 22, &h_6968, f64::NAN);
        self.f_hl_618_1((x_6966 - 10), y_6965, 20, &h_6968, f64::NAN);
        self.f_hl_618_1((x_6966 - 8), (y_6965 + 1), 17, &d_6969, f64::NAN);
        self.f_hl_618_1((x_6966 - 6), (y_6965 + 2), 13, &d_6969, f64::NAN);
        self.f_rect_617_0((x_6966 + 1), (y_6965 - 7), 7, 5, &w_6967, f64::NAN);
        self.f_hl_618_1(x_6966, (y_6965 - 8), 9, &o_6970, f64::NAN);
        self.f_rect_617_0((x_6966 + 2), (y_6965 - 6), 2, 2, &self.f_mix_615(&d_6969, &Arr::of(vec![255.0, 208.0, 112.0]), S_6962.d[20].get()), f64::NAN);
        self.f_rect_617_0((x_6966 + 5), (y_6965 - 6), 2, 2, &self.f_mix_615(&d_6969, &Arr::of(vec![255.0, 208.0, 112.0]), S_6962.d[20].get()), f64::NAN);
        if (S_6962.d[5].get() > 0.3) {
            self.f_hl_618_1(x_6966, (y_6965 - 9), 9, &k_6961.sc_.get(), m::min(1.0, (S_6962.d[5].get() * 1.6)));
            self.f_hl_618_1((x_6966 - 9), (y_6965 - 3), 6, &k_6961.sc_.get(), S_6962.d[5].get());
        }
        if (S_6962.d[20].get() > 0.05) {
            a_6976 = (((x_6966 - 4) as f64) - ((m_6972 * 0.12) * 14.0));;
            self.f_rect_617_2(a_6976, (y_6965 - 19), 2, 2, &Arr::of(vec![255.0, 232.0, 160.0]), S_6962.d[20].get());
            self.f_glo_731_2(&k_6961, a_6976, (y_6965 - 18), 11, &Arr::of(vec![255.0, 176.0, 80.0]), (0.42 * S_6962.d[20].get()));
        }
        i_4_9707 = 0;;
        'l4: while (i_4_9707 <= 8) {
            self.f_px_616_3(self.f_lerp_3_0((x_6966 - 12), 92, ((i_4_9707 as f64) / 8.0)), (self.f_lerp_3_0(((y_6965 - 3) - tl_6973), 57, ((i_4_9707 as f64) / 8.0)) + (m::sin((((i_4_9707 as f64) / 8.0) * 3.141592653589793)) * 1.6)), &ro_6974, f64::NAN);
            i_4_9707 = i_4_9707 + 1;
        }
        y_2_9704 = ((53 - i64f(m::round(({ let t1 = S_6962.d[35].get(); if tr(t1) { t1 } else { 0.0 } } * 0.62)))) + i64f(m::round((((m::sin(((k_6961.t_.get() * 1.15) + 2.0)) * (0.4 + (r_6963 * 0.9))) + (m::sin(((k_6961.t_.get() * 2.4) + 1.0)) * wk9_6964)) - (r_6963 * 0.4)))));;
        s_6975 = (if ((m::sin(((k_6961.t_.get() * 1.15) + 3.0)) * (0.5 + r_6963)) > 1.1) { 1 } else { 0 });;
        a_3_9709 = self.f_nq_750(&k_6961, &Arr::of(vec![76.0, 156.0, 216.0]));;
        self.f_hl_618_1(76, ((y_2_9704 - 2) - s_6975), 3, &w_6967, f64::NAN);
        self.f_hl_618_1(86, ((y_2_9704 - 2) + s_6975), 4, &w_6967, f64::NAN);
        self.f_hl_618_1(77, (y_2_9704 - 1), 12, &w_6967, f64::NAN);
        self.f_hl_618_1(77, y_2_9704, 12, &a_3_9709, f64::NAN);
        self.f_hl_618_1(78, (y_2_9704 + 1), 10, &a_3_9709, f64::NAN);
        self.f_hl_618_1(79, (y_2_9704 + 2), 8, &d_6969, f64::NAN);
        self.f_hl_618_1(80, (y_2_9704 - 1), 6, &self.f_nq_750(&k_6961, &Arr::of(vec![240.0, 192.0, 120.0])), f64::NAN);
        if (S_6962.d[5].get() > 0.3) {
            self.f_hl_618_1(78, (y_2_9704 - 2), 8, &k_6961.sc_.get(), S_6962.d[5].get());
        }
    }

    fn f_lay_960(&self, A_6738: &Arr<f64>, L_6739: &Arr<Arr<f64>>, cv_6740: f64, sc_6741: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6742: i64 = 0;
        let mut i_6743: f64 = f64::NAN;
        let mut j_6744: f64 = f64::NAN;
        let mut m_6745: i64 = 0;
        let mut q_6746: Arr<f64> = <Arr<f64>>::u();
        let mut a_6747: f64 = f64::NAN;
        let mut z_6748: f64 = f64::NAN;
        let mut N_6749: i64 = 0;
        let mut s0_6750: f64 = f64::NAN;
        let mut s1_6751: f64 = f64::NAN;
        let mut s2_6752: f64 = f64::NAN;
        N_6749 = A_6738.len();
        s0_6750 = sc_6741.get(0);
        s1_6751 = sc_6741.get(1);
        s2_6752 = sc_6741.get(2);
        n_6742 = 0;;
        'l1: while (n_6742 < N_6749) {
            i_6743 = A_6738.get(n_6742);;
            m_6745 = self.g_TM_6486.r().getif(i_6743);;
            j_6744 = (i_6743 * 3.0);;
            if (m_6745 != 0) {
                q_6746 = L_6739.get(m_6745);;
                l_g_fb_5.setf(j_6744, q_6746.get(0));;
                l_g_fb_5.setf((j_6744 + 1.0), q_6746.get(1));;
                l_g_fb_5.setf((j_6744 + 2.0), q_6746.get(2));;
            }
            z_6748 = self.g_SM_6487.r().getf(i_6743);;
            if ((cv_6740 > z_6748) && (z_6748 > 0.0)) {
                a_6747 = ((cv_6740 - z_6748) * 6.0);;
                if (a_6747 > 1.0) {
                    a_6747 = 1.0;;
                }
                { let t0 = j_6744; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((s0_6750 - (l_g_fb_5.getif(j_6744) as f64)) * a_6747)); l_g_fb_5.setf(t0, t2);  };
                { let t3 = (j_6744 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((s1_6751 - (l_g_fb_5.getif((j_6744 + 1.0)) as f64)) * a_6747)); l_g_fb_5.setf(t3, t5);  };
                { let t6 = (j_6744 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((s2_6752 - (l_g_fb_5.getif((j_6744 + 2.0)) as f64)) * a_6747)); l_g_fb_5.setf(t6, t8);  };
            }
            n_6742 = n_6742 + 1;
        }
    }

    fn f_nets_961(&self, k_6753: &R<S12>, q_6754: &Arr<f64>, am_6755: f64, sp_6756: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6757: i64 = 0;
        let mut i_6758: f64 = f64::NAN;
        let mut j_6759: f64 = f64::NAN;
        let mut x_6760: i64 = 0;
        let mut y_6761: i64 = 0;
        let mut v_6762: f64 = f64::NAN;
        let mut N_6763: i64 = 0;
        let mut t_6764: f64 = f64::NAN;
        let mut q0_6765: f64 = f64::NAN;
        let mut q1_6766: f64 = f64::NAN;
        let mut q2_6767: f64 = f64::NAN;
        let mut A_6768: Ta<f64> = <Ta<f64>>::u();
        let mut B_6769: Ta<f64> = <Ta<f64>>::u();
        let mut y_2_9626: i64 = 0;
        let mut x_2_9627: i64 = 0;
        N_6763 = self.g_WT_6489.r().len();
        t_6764 = (k_6753.t_.get() * sp_6756);
        q0_6765 = q_6754.get(0);
        q1_6766 = q_6754.get(1);
        q2_6767 = q_6754.get(2);
        A_6768 = self.g_NETY_6494.clone();
        B_6769 = self.g_NETX_6495.clone();
        y_6761 = 18;;
        'l1: while (y_6761 < 58) {
            A_6768.set(y_6761, ((((y_6761 as f64) * 0.62) + (t_6764 * 0.9)) + (m::sin((((y_6761 as f64) * 0.21) - (t_6764 * 0.3))) * 0.8)));;
            y_6761 = y_6761 + 1;
        }
        x_6760 = 34;;
        'l2: while (x_6760 < 74) {
            B_6769.set(x_6760, ((m::sin((((x_6760 as f64) * 0.34) + (t_6764 * 0.55))) * 1.5) + (m::sin((((x_6760 as f64) * 0.17) - (t_6764 * 0.4))) * 1.1)));;
            x_6760 = x_6760 + 1;
        }
        n_6757 = 0;;
        'l3: while (n_6757 < N_6763) {
            'c3: {
                i_6758 = self.g_WT_6489.r().get(n_6757);;
                x_2_9627 = (i32f(i_6758) & i32i(127));;
                y_2_9626 = (i32f(i_6758) >> (7 & 31));;
                v_6762 = ((m::sin((A_6768.get(y_2_9626) + B_6769.get(x_2_9627))) * 1.7) - 0.75);;
                if (v_6762 <= 0.0) {
                    break 'c3;
                }
                if (v_6762 > 0.8) {
                    v_6762 = 0.8;;
                }
                v_6762 = (v_6762 * (am_6755 * (if (x_2_9627 > 52) { 1.1 } else { 0.7 })));;
                j_6759 = (i_6758 * 3.0);;
                { let t0 = j_6759; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((q0_6765 - (l_g_fb_5.getif(j_6759) as f64)) * v_6762)); l_g_fb_5.setf(t0, t2);  };
                { let t3 = (j_6759 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((q1_6766 - (l_g_fb_5.getif((j_6759 + 1.0)) as f64)) * v_6762)); l_g_fb_5.setf(t3, t5);  };
                { let t6 = (j_6759 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((q2_6767 - (l_g_fb_5.getif((j_6759 + 2.0)) as f64)) * v_6762)); l_g_fb_5.setf(t6, t8);  };
            }
            n_6757 = n_6757 + 1;
        }
    }

    fn f_dw9_962(&self, y_6770: i64) -> i64 {
        return i64f(m::round(m::sqrt(((((15 * 15) + 6) as f64) - ((14.3 - (y_6770 as f64)) * (14.3 - (y_6770 as f64)))))));
    }

    fn f_dome_963(&self, k_6771: &R<S12>, S_6772: &R<S8>, lf_6773: f64, gq_6774: &Arr<f64>) {
        let mut x_6775: i64 = 0;
        let mut y_6776: i64 = 0;
        let mut a_6777: f64 = f64::NAN;
        let mut v_6778: f64 = f64::NAN;
        let mut hw_6779: i64 = 0;
        let mut q_6780: Arr<f64> = <Arr<f64>>::u();
        let mut D_6781: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_6782: f64 = f64::NAN;
        let mut n_6783: f64 = f64::NAN;
        let mut hi_6784: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6785: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6786: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6787: f64 = f64::NAN;
        let mut dep_6788: f64 = f64::NAN;
        let mut hi_2_9631: Arr<f64> = <Arr<f64>>::u();
        D_6781 = Arr::<Arr<f64>>::of(vec![self.f_nq_750(&k_6771, &Arr::of(vec![28.0, 86.0, 180.0])), self.f_nq_750(&k_6771, &Arr::of(vec![42.0, 112.0, 216.0])), self.f_nq_750(&k_6771, &Arr::of(vec![68.0, 144.0, 236.0])), self.f_nq_750(&k_6771, &Arr::of(vec![132.0, 192.0, 255.0]))]);
        u_6782 = k_6771.uW_.get();
        n_6783 = k_6771.nW_.get();
        hi_6784 = self.f_mix_615(&D_6781.get(3), &k_6771.gold_.get(), ((0.8 * u_6782) * self.f_clamp_2_0((k_6771.k1_.get() * 1.4), 0, 1)));
        sc_6785 = k_6771.sc_.get();
        sd_6786 = self.f_mix_615(&k_6771.sc_.get(), &self.f_nq_750(&k_6771, &Arr::of(vec![140.0, 164.0, 224.0])), 0.4);
        sl_6787 = S_6772.d[28].get();
        hi_2_9631 = self.f_mix_615(&hi_6784, &Arr::of(vec![200.0, 220.0, 255.0]), ((0.4 * n_6783) * self.f_clamp_2_0((k_6771.k2_.get() * 1.4), 0, 1)));;
        if (lf_6773 > 0.02) {
            hi_2_9631 = self.f_mix_615(&hi_2_9631, &gq_6774, (lf_6773 * 0.8));;
        }
        y_6776 = 0;;
        'l1: while (y_6776 < 14) {
            hw_6779 = self.f_dw9_962(y_6776);;
            x_6775 = (-hw_6779);;
            'l2: while (x_6775 <= hw_6779) {
                a_6777 = ((x_6775 as f64) / 15.0);;
                v_6778 = ((a_6777 * ((((-0.75) * k_6771.dw_.get()) + (0.72 * u_6782)) + (0.6 * n_6783))) + ((((13 - y_6776) as f64) / 14.0) * (((0.55 * k_6771.dw_.get()) + (0.35 * n_6783)) + (0.45 * u_6782))));;
                q_6780 = (if (v_6778 > 0.62) { hi_2_9631.clone() } else { (if (v_6778 > 0.25) { D_6781.get(2) } else { (if (v_6778 > (-0.3)) { D_6781.get(1) } else { D_6781.get(0) }) }) });;
                if (S_6772.d[5].get() > 0.05) {
                    dep_6788 = ((((S_6772.d[5].get() * 9.5) - 1.6) + ((self.f_N1_667((((x_6775 as f64) * 0.12) + 3.0)) - 0.5) * 2.4)) - ((x_6775.abs() as f64) * 0.1));;
                    if (((sl_6787 > 0.0) && ((x_6775 as f64) > ((3.0 + ((y_6776 as f64) * 0.35)) + ((self.f_hsh_84_1(((y_6776 as f64) * 1.7)) - 0.5) * 3.0)))) && (x_6775 < 14)) {
                        dep_6788 = m::min(dep_6788, (((if ((y_6776 as f64) < ((sl_6787 * 16.0) - 3.0)) { 0 } else { 99 }) as f64) + (if (sl_6787 > 1.0) { ((sl_6787 - 1.0) * 12.0) } else { 0.0 })));;
                    }
                    if ((y_6776 as f64) < dep_6788) {
                        q_6780 = (if (v_6778 < 0.0) { sd_6786.clone() } else { sc_6785.clone() });;
                    }
                }
                self.f_px_616_0((19 + x_6775), (17 + y_6776), &q_6780, f64::NAN);
                x_6775 = x_6775 + 1;
            }
            y_6776 = y_6776 + 1;
        }
        self.f_rect_617_0((19 - 1), 14, 3, 3, &k_6771.L_.r().get(2), f64::NAN);
        self.f_vl_619_0(19, 9, 5, &k_6771.L_.r().get(2), f64::NAN);
        self.f_hl_618_1((19 - 1), 11, 3, &k_6771.L_.r().get(2), f64::NAN);
    }

    fn f_slab_964(&self, k_6789: &R<S12>, S_6790: &R<S8>) {
        let mut s_6791: f64 = f64::NAN;
        let mut y_6792: i64 = 0;
        let mut i_6793: i64 = 0;
        let mut x_6794: i64 = 0;
        let mut y_2_9638: i64 = 0;
        let mut i_2_9640: f64 = f64::NAN;
        let mut i_3_9641: f64 = f64::NAN;
        let mut x_3_9644: i64 = 0;
        s_6791 = S_6790.d[28].get();
        {  let t0 = S_6790.d[29].get(); let t1 = (t0 - k_6789.dt_.get()); S_6790.d[29].set(t1);  };
        if (s_6791 <= 0.0) {
            if (((S_6790.d[5].get() > 0.36) && ((S_6790.d[0].get() == 9.0) || (S_6790.d[0].get() == 8.0))) && (S_6790.d[29].get() < 0.0)) {
                S_6790.d[28].set(0.001);;
            }
            return;
        }
        if (s_6791 < 1.25) {
            {  let t2 = S_6790.d[28].get(); let t3 = (t2 + (k_6789.dt_.get() * (if (s_6791 < 0.12) { 0.1 } else { 0.62 }))); S_6790.d[28].set(t3);  };
        } else {
            {  let t4 = S_6790.d[28].get(); let t5 = (t4 + (k_6789.dt_.get() * 0.12)); S_6790.d[28].set(t5);  };
        }
        if (S_6790.d[28].get() > 2.1) {
            S_6790.d[28].set(0.0);;
            {  let t6 = (9.0 + (self.f_hsh_84_1(k_6789.t_.get()) * 5.0)); S_6790.d[29].set(t6); };
            return;
        }
        if (s_6791 < 0.95) {
            y_6792 = i64f(m::round((((17 - 1) as f64) + (s_6791 * 15.0))));;
            i_6793 = 0;;
            'l1: while (i_6793 < 3) {
                x_6794 = (3 + i64f(m::round((s_6791 * 5.0))));;
                self.f_hl_618_1((((19 + x_6794) - 1) + (i32i(i_6793) & i32i(1))), (y_6792 + i_6793), (9 - i_6793), &k_6789.sc_.get(), f64::NAN);
                i_6793 = i_6793 + 1;
            }
        } else {
            if (s_6791 < 1.25) {
                i_2_9640 = ((s_6791 - 0.95) / 0.3);;
                y_2_9638 = i64f(m::round((31.0 + ((i_2_9640 * i_2_9640) * 14.0))));;
                self.f_rect_617_0((19 + 9), y_2_9638, 6, 2, &k_6789.sc_.get(), f64::NAN);
                self.f_rect_617_0((19 + 11), (y_2_9638 - 2), 3, 2, &k_6789.sc_.get(), f64::NAN);
            } else {
                if (s_6791 < 1.42) {
                    i_3_9641 = ((s_6791 - 1.25) / 0.17);;
                    x_3_9644 = (-5);;
                    'l2: while (x_3_9644 < 6) {
                        self.f_px_616_3((((19 + 12) as f64) + ((x_3_9644 as f64) * (0.8 + i_3_9641))), (45.0 - ((((1.0 - ((x_3_9644.abs() as f64) / 6.0)) * 5.0) * m::sin((i_3_9641 * 3.141592653589793))) * self.f_hsh_84_1((((x_3_9644 as f64) * 2.3) + 1.0)))), &k_6789.sc_.get(), (1.0 - (i_3_9641 * 0.6)));
                        x_3_9644 = x_3_9644 + 1;
                    }
                }
            }
        }
    }

    fn f_g_966(&self, A_6804: &Arr<f64>, z_6805: &Arr<f64>, c_6799: f64, s_6800: f64) {
        let mut P_6806: Arr<f64> = <Arr<f64>>::u();
        let mut i_6807: i64 = 0;
        P_6806 = Arr::<f64>::of(vec![]);
        i_6807 = 0;;
        'l1: while (i_6807 < A_6804.len()) {
            let _ = { let t0 = P_6806.clone(); t0.push(((44.0 + (A_6804.get(i_6807) * c_6799)) - (A_6804.get((i_6807 + 1)) * s_6800))); t0.push(((22.5 + (A_6804.get(i_6807) * s_6800)) + (A_6804.get((i_6807 + 1)) * c_6799))); t0.len() };
            i_6807 = (i_6807 + 2);;
        }
        self.f_poly_980(&P_6806, &z_6805);
    }

    fn f_bell_965(&self, k_6795: &R<S12>, S_6796: &R<S8>) {
        let mut v_6797: f64 = f64::NAN;
        let mut a_6798: f64 = f64::NAN;
        let mut c_6799: f64 = f64::NAN;
        let mut s_6800: f64 = f64::NAN;
        let mut q_6801: Arr<f64> = <Arr<f64>>::u();
        let mut d_6802: Arr<f64> = <Arr<f64>>::u();
        v_6797 = m::max((S_6796.w_.r().get(2) * 0.34), (S_6796.w_.r().get(11) * 0.62));
        q_6801 = self.f_nq_750(&k_6795, &Arr::of(vec![224.0, 168.0, 72.0]));
        d_6802 = self.f_nq_750(&k_6795, &Arr::of(vec![168.0, 120.0, 72.0]));
        {  let t0 = S_6796.d[30].get(); let t1 = (t0 + ((v_6797 - S_6796.d[30].get()) * m::min(1.0, (k_6795.dt_.get() * 0.6)))); S_6796.d[30].set(t1);  };
        a_6798 = (m::sin((k_6795.t_.get() * 2.7)) * S_6796.d[30].get());;
        c_6799 = m::cos(a_6798);;
        s_6800 = m::sin(a_6798);;
        self.f_hl_618_1(41, 22, 6, &self.f_nq_750(&k_6795, &Arr::of(vec![108.0, 96.0, 120.0])), f64::NAN);
        self.f_g_966(&Arr::<f64>::of(vec![(-0.6), 4.4, 0.6, 4.4, 0.6, 6.6, (-0.6), 6.6]), &d_6802, c_6799, s_6800);
        self.f_g_966(&Arr::<f64>::of(vec![(-1.3), 0.4, 1.3, 0.4, 1.8, 3.4, 2.9, 5.0, (-2.9), 5.0, (-1.8), 3.4]), &q_6801, c_6799, s_6800);
        self.f_g_966(&Arr::<f64>::of(vec![(-1.1), 0.8, (-0.1), 0.8, (-0.5), 3.6, (-1.5), 3.6]), &self.f_nq_750(&k_6795, &Arr::of(vec![255.0, 220.0, 144.0])), c_6799, s_6800);
        self.f_g_966(&Arr::<f64>::of(vec![0.6, 1.0, 1.3, 0.8, 2.6, 5.0, 1.2, 5.0]), &d_6802, c_6799, s_6800);
    }

    fn f_vl_619_2(&self, x_4161: f64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_2(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_windows_967(&self, k_6808: &R<S12>, S_6809: &R<S8>) {
        let mut f_6810: f64 = f64::NAN;
        let mut b_6811: Arr<f64> = <Arr<f64>>::u();
        let mut d_6812: Arr<f64> = <Arr<f64>>::u();
        let mut x_6813: i64 = 0;
        let mut y_6814: i64 = 0;
        let mut n_6815: i64 = 0;
        let mut s_6816: f64 = f64::NAN;
        let mut g_6817: f64 = f64::NAN;
        let mut f_2_9645: f64 = f64::NAN;
        let mut n_2_9646: i64 = 0;
        let mut n_3_9647: i64 = 0;
        b_6811 = self.f_nq_750(&k_6808, &Arr::of(vec![47.0, 124.0, 224.0]));
        d_6812 = self.f_nq_750(&k_6808, &Arr::of(vec![28.0, 86.0, 180.0]));
        s_6816 = S_6809.d[25].get();
        f_6810 = S_6809.win_.r().get(0);;
        Arr::of([23.0, 29.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6818: f64 = b0_;         self.f_rect_617_2(x_6818, 36, 3, 5, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 208.0, 112.0]), f_6810), f64::NAN);
        self.f_px_616_2((x_6818 + 1.0), 35, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 208.0, 112.0]), f_6810), f64::NAN);
        if (f_6810 > 0.3) {
            self.f_vl_619_2((x_6818 + 1.0), 36, 4, &Arr::of(vec![255.0, 232.0, 160.0]), (f_6810 - 0.3));
        }
        if (f_6810 > 0.02) {
            self.f_glo_731_2(&k_6808, (x_6818 + 1.0), 38, 8, &Arr::of(vec![255.0, 156.0, 72.0]), ((0.35 * f_6810) * (1.0 - (0.7 * k_6808.dw_.get()))));
        }
 });
        f_2_9645 = S_6809.win_.r().get(1);;
        x_6813 = 59;;
        y_6814 = 42;;
        g_6817 = (f_2_9645 * (1.0 - (s_6816 * 0.62)));;
        self.f_rect_617_0(x_6813, y_6814, 5, 7, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 208.0, 112.0]), f_2_9645), f64::NAN);
        if (f_2_9645 > 0.5) {
            self.f_rect_617_0((x_6813 + 1), (y_6814 + 1), 3, 3, &Arr::of(vec![255.0, 232.0, 160.0]), ((f_2_9645 - 0.5) * 2.0));
        }
        self.f_vl_619_0((x_6813 + 2), y_6814, 7, &self.f_mix_615(&d_6812, &Arr::of(vec![192.0, 120.0, 64.0]), f_2_9645), f64::NAN);
        self.f_hl_618_1(x_6813, (y_6814 + 3), 5, &self.f_mix_615(&d_6812, &Arr::of(vec![192.0, 120.0, 64.0]), f_2_9645), f64::NAN);
        n_6815 = (if (s_6816 < 0.35) { 2 } else { (if (s_6816 < 0.5) { 1 } else { 0 }) });;
        if (n_6815 != 0) {
            self.f_rect_617_0((x_6813 - n_6815), y_6814, n_6815, 7, &b_6811, f64::NAN);
            self.f_rect_617_0((x_6813 + 5), y_6814, n_6815, 7, &b_6811, f64::NAN);
        } else {
            n_2_9646 = (if (s_6816 < 0.65) { 1 } else { 2 });;
            self.f_rect_617_0((x_6813 - 1), y_6814, (n_2_9646 + 1), 7, &b_6811, f64::NAN);
            self.f_rect_617_0(((x_6813 + 5) - n_2_9646), y_6814, (n_2_9646 + 1), 7, &b_6811, f64::NAN);
            if (s_6816 > 0.8) {
                self.f_rect_617_0((x_6813 + 1), y_6814, 3, 7, &b_6811, f64::NAN);
                self.f_vl_619_0((x_6813 + 2), y_6814, 7, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 200.0, 104.0]), f_2_9645), f64::NAN);
                n_3_9647 = 1;;
                'l1: while (n_3_9647 < 7) {
                    self.f_hl_618_1(x_6813, (y_6814 + n_3_9647), 2, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 184.0, 88.0]), (f_2_9645 * 0.6)), f64::NAN);
                    self.f_hl_618_1((x_6813 + 3), (y_6814 + n_3_9647), 2, &self.f_mix_615(&d_6812, &Arr::of(vec![255.0, 184.0, 88.0]), (f_2_9645 * 0.6)), f64::NAN);
                    n_3_9647 = (n_3_9647 + 2);;
                }
            }
        }
        self.f_hl_618_1((x_6813 - 1), (y_6814 + 7), 7, &k_6808.L_.r().get(2), f64::NAN);
        if (S_6809.d[5].get() > 0.5) {
            self.f_hl_618_1((x_6813 - 1), (y_6814 + 6), 7, &k_6808.sc_.get(), S_6809.d[5].get());
        }
        if (f_2_9645 > 0.02) {
            self.f_glo_731_1(&k_6808, (x_6813 + 2), (y_6814 + 3), 12, &Arr::of(vec![255.0, 156.0, 72.0]), ((0.45 * g_6817) * (1.0 - (0.7 * k_6808.dw_.get()))));
        }
    }

    fn f_ml_1000(&self, x_7077: f64, y_7078: i64, w_7079: i64, q_7080: &Arr<f64>, a_7081: f64) {
        self.f_hl_618_1((((self.g_MX_6530.get() - i64f(m::floor(x_7077))) - w_7079) + 1), y_7078, w_7079, &q_7080, a_7081);
    }

    fn f_sheet_1009(&self, k_7194: &R<S12>, S_7195: &R<S8>, Q_7196: &Arr<Arr<f64>>) {
        let mut v_7197: f64 = f64::NAN;
        let mut b_7198: i64 = 0;
        let mut u_7199: f64 = f64::NAN;
        let mut F_7200: Arr<f64> = <Arr<f64>>::u();
        let mut G_7201: Arr<f64> = <Arr<f64>>::u();
        let mut y_7202: i64 = 0;
        let mut z_7203: f64 = f64::NAN;
        let mut a_7204: f64 = f64::NAN;
        let mut x1_7205: f64 = f64::NAN;
        let mut W0_7206: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_9839: f64 = f64::NAN;
        let mut u_2_9840: f64 = f64::NAN;
        v_7197 = { let t0 = S_7195.d[45].get(); if tr(t0) { t0 } else { 0.0 } };
        if ((S_7195.d[7].get() < 1.32) || ((S_7195.d[43].get()).is_nan())) {
            return;
        }
        b_7198 = i64f(m::floor(S_7195.d[43].get()));;
        u_7199 = (S_7195.d[43].get() - (b_7198 as f64));;
        u_2_9840 = (if (u_7199 < 0.3) { (u_7199 + 1.0) } else { u_7199 });;
        if (u_2_9840 < 0.44) {
            return;
        }
        z_7203 = (if (u_2_9840 < 0.62) { self.f_smooth01_150(u_2_9840, 0.44, 0.62) } else { (1.0 - self.f_smooth01_150(u_2_9840, 0.72, 1.28)) });;
        if (z_7203 < 0.03) {
            return;
        }
        z_7203 = (z_7203 * v_7197);;
        F_7200 = self.f_mix_615(&k_7194.foam_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
        G_7201 = self.f_mix_615(&F_7200, &Q_7196.get(8), 0.42);;
        W0_7206 = self.f_mix_615(&Q_7196.get(15), &Q_7196.get(8), 0.55);
        y_7202 = 0;;
        'l1: while (y_7202 < 8) {
            'c1: {
                a_7204 = (((z_7203 * (1.0 - (((y_7202 * y_7202) as f64) / 90.0))) * 8.6) - (y_7202 as f64));;
                if (a_7204 <= 0.0) {
                    break 'c1;
                }
                x1_7205 = ((34.0 + ((26.0 + (7.0 * (1.0 - ((y_7202 as f64) / 8.0)))) * m::min(1.0, (z_7203 * 1.15)))) + ((self.f_N1_667((((y_7202 as f64) * 0.83) + (b_7198 as f64))) - 0.5) * 13.0));;
                b_2_9839 = (((31.0 + ((y_7202 as f64) * 0.6)) + ((1.0 - z_7203) * 7.0)) + (self.f_N1_667((((y_7202 as f64) * 0.71) + 3.0)) * 7.0));;
                self.f_ml_1000(b_2_9839, (55 + y_7202), 0.max(i64f(m::round((x1_7205 - b_2_9839)))), &(if (u_2_9840 < 0.78) { (if (a_7204 < 1.6) { F_7200.clone() } else { (if (y_7202 < 3) { F_7200.clone() } else { G_7201.clone() }) }) } else { (if (a_7204 < 1.4) { F_7200.clone() } else { W0_7206.clone() }) }), f64::NAN);
                b_7198 = i64f(m::floor(S_7195.d[43].get()));;
            }
            y_7202 = y_7202 + 1;
        }
    }

    fn f_puddles_1018(&self, k_7284: &R<S12>, S_7285: &R<S8>, Q_7286: &Arr<Arr<f64>>) {
        let mut v_7287: f64 = f64::NAN;
        let mut q_7288: Arr<f64> = <Arr<f64>>::u();
        let mut h_7289: i64 = 0;
        {  let t0 = S_7285.d[34].get(); let t1 = (t0 + ((S_7285.d[6].get() - S_7285.d[34].get()) * m::min(1.0, (k_7284.dt_.get() * 0.2)))); S_7285.d[34].set(t1);  };
        v_7287 = self.f_clamp_2_0((S_7285.d[34].get() * 3.0), 0, 1);;
        if (v_7287 < 0.05) {
            return;
        }
        q_7288 = self.f_mix_615(&Q_7286.get(2), &Q_7286.get(8), 0.6);;
        self.g_PUD_6558.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut p_7290: [f64; 3] = b0_; let mut n_7291: i64 = b1_;         h_7289 = i64f(m::round((p_7290[2] * self.f_clamp_2_0(((v_7287 * 1.5) - ((n_7291 as f64) * 0.1)), 0, 1))));;
        if (h_7289 > 1) {
            self.f_hl_618_0((p_7290[0] - (h_7289 as f64)), p_7290[1], (h_7289 * 2), &q_7288, 0.85);
            self.f_hl_618_0(((p_7290[0] - (h_7289 as f64)) + 2.0), (p_7290[1] + 1.0), ((h_7289 * 2) - 4), &q_7288, 0.7);
            if (S_7285.w_.r().get(8) > 0.3) {
                self.f_hl_618_0(((p_7290[0] - (h_7289 as f64)) - 1.0), p_7290[1], 3, &k_7284.sc_.get(), S_7285.w_.r().get(8));
                self.f_hl_618_0(((p_7290[0] + (h_7289 as f64)) - 2.0), (p_7290[1] + 1.0), 3, &k_7284.sc_.get(), S_7285.w_.r().get(8));
            }
        }
 });
    }

    fn f_quay_991(&self, k_6986: &R<S12>, S_6987: &R<S8>) {
        let mut a_6988: Arr<f64> = <Arr<f64>>::u();
        let mut b_6989: Arr<f64> = <Arr<f64>>::u();
        let mut w_6990: Arr<f64> = <Arr<f64>>::u();
        let mut g_6991: Arr<f64> = <Arr<f64>>::u();
        a_6988 = self.f_nq_750(&k_6986, &Arr::of(vec![60.0, 156.0, 208.0]));
        b_6989 = self.f_nq_750(&k_6986, &Arr::of(vec![40.0, 112.0, 172.0]));
        w_6990 = self.f_nq_750(&k_6986, &Arr::of(vec![255.0, 246.0, 228.0]));
        g_6991 = self.f_nq_750(&k_6986, &Arr::of(vec![92.0, 100.0, 140.0]));
        Arr::of([93.0, 126.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6993: f64 = b0_;         self.f_rect_617_2((x_6993 - 1.0), 56, 3, 3, &g_6991, f64::NAN);
        self.f_hl_618_2((x_6993 - 1.0), 55, 3, &k_6986.L_.r().get(2), f64::NAN);
 });
        self.f_hl_618_1(98, 62, 26, &k_6986.L_.r().get(3), f64::NAN);
        self.f_hl_618_1(105, 57, 12, &a_6988, f64::NAN);
        self.f_hl_618_1(102, 58, 18, &a_6988, f64::NAN);
        self.f_hl_618_1(100, 59, 22, &b_6989, f64::NAN);
        self.f_hl_618_1(99, 60, 24, &a_6988, f64::NAN);
        self.f_hl_618_1(98, 61, 26, &w_6990, f64::NAN);
        self.f_hl_618_1(107, 56, 8, &w_6990, f64::NAN);
        self.f_hl_618_1(103, 58, 15, &self.f_mix_615(&a_6988, &w_6990, 0.35), f64::NAN);
        if (S_6987.d[5].get() > 0.15) {
            self.f_hl_618_1(105, 56, 12, &k_6986.sc_.get(), (if ((S_6987.d[5].get() * 1.4) > 1.0) { 1.0 } else { (S_6987.d[5].get() * 1.4) }));
            if (S_6987.d[5].get() > 0.5) {
                self.f_hl_618_1(104, 57, 14, &k_6986.sc_.get(), f64::NAN);
                self.f_hl_618_1(102, 58, 7, &k_6986.sc_.get(), f64::NAN);
                self.f_hl_618_1(112, 58, 8, &k_6986.sc_.get(), f64::NAN);
            }
        }
    }

    fn f_cascade_1002(&self, k_7086: &R<S12>, S_7087: &R<S8>, Q_7088: &Arr<Arr<f64>>) {
        let mut v_7089: f64 = f64::NAN;
        let mut i_7090: i64 = 0;
        let mut q_7091: [f64; 5] = <[f64; 5]>::u();
        let mut x_7092: i64 = 0;
        let mut y_7093: f64 = f64::NAN;
        let mut e_7094: i64 = 0;
        let mut p_7095: f64 = f64::NAN;
        let mut w1_7096: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7097: Arr<f64> = <Arr<f64>>::u();
        let mut w3_7098: Arr<f64> = <Arr<f64>>::u();
        let mut l_7099: i64 = 0;
        let mut r_7100: i64 = 0;
        let mut c_7101: f64 = f64::NAN;
        let mut hw_7102: f64 = f64::NAN;
        let mut hv_7103: f64 = f64::NAN;
        let mut t_7104: f64 = f64::NAN;
        let mut n_7105: f64 = f64::NAN;
        let mut ts_7106: f64 = f64::NAN;
        let mut l_3_9765: i64 = 0;
        let mut e_3_9769: i64 = 0;
        let mut y_3_9771: i64 = 0;
        let mut x_3_9773: i64 = 0;
        let mut x_4_9774: i64 = 0;
        let mut x_5_9775: i64 = 0;
        let mut p_2_9777: f64 = f64::NAN;
        let mut p_4_9779: f64 = f64::NAN;
        let mut p_5_9780: f64 = f64::NAN;
        v_7089 = S_7087.d[6].get();
        hv_7103 = self.f_clamp_2_0(((v_7089 - 0.45) * 2.0), 0, 1);
        t_7104 = k_7086.t_.get();
        if (v_7089 < 0.03) {
            return;
        }
        w1_7096 = self.f_mix_615(&Q_7088.get(8), &Q_7088.get(10), 0.42);;
        w2_7097 = self.f_mix_615(&Q_7088.get(10), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * k_7086.dw_.get()));;
        w3_7098 = self.f_mix_615(&Q_7088.get(8), &Q_7088.get(10), 0.12);;
        i_7090 = 0;;
        'l1: while (i_7090 < 9) {
            q_7091 = self.g_ST_6483.get(i_7090);;
            c_7101 = (((q_7091[3] + q_7091[4]) / 2.0) + (if (i_7090 < 5) { 0.6 } else { 0.0 }));;
            hw_7102 = ((((q_7091[4] - q_7091[3]) + 1.0) / 2.0) * m::min(1.0, (0.22 + (v_7089 * 1.0))));;
            l_7099 = i64f(m::round((c_7101 - hw_7102)));;
            r_7100 = i64f(m::round((c_7101 + hw_7102)));;
            ts_7106 = (q_7091[1] + q_7091[2]);;
            e_7094 = 0;;
            'l2: while (((e_7094 as f64) < ts_7106) && ((q_7091[0] + (e_7094 as f64)) < 64.0)) {
                y_7093 = (q_7091[0] + (e_7094 as f64));;
                x_7092 = l_7099;;
                'l3: while (x_7092 <= r_7100) {
                    'c3: {
                        if (v_7089 < 0.75) {
                            n_7105 = self.f_N1_667((((x_7092 as f64) * 0.09) + ((i_7090 as f64) * 1.3)));;
                            if (n_7105 > (0.3 + (v_7089 * 0.9))) {
                                break 'c3;
                            }
                        }
                        if ((e_7094 as f64) < q_7091[1]) {
                            p_7095 = (self.f_N1_667(((((x_7092 as f64) * 0.06) + ((i_7090 as f64) * 2.7)) + (t_7104 * 0.35))) + (if (e_7094 == 0) { (0.28 * hv_7103) } else { (-0.12) }));;
                            self.f_px_616_5(x_7092, y_7093, &(if (p_7095 > 0.62) { w2_7097.clone() } else { (if (p_7095 > 0.36) { w1_7096.clone() } else { w3_7098.clone() }) }), m::min(1.0, (0.4 + (v_7089 * 0.7))));
                        } else {
                            p_2_9777 = (self.f_N1_667((((x_7092 as f64) * 0.11) + ((i_7090 as f64) * 5.1))) + (0.3 * m::sin((((t_7104 * 5.0) - (y_7093 * 1.1)) + (((i32i(x_7092) >> (1 & 31)) as f64) * 1.7)))));;
                            self.f_px_616_5(x_7092, y_7093, &(if (p_2_9777 > 0.6) { w2_7097.clone() } else { (if (p_2_9777 > 0.3) { w1_7096.clone() } else { w3_7098.clone() }) }), m::min(1.0, (0.35 + (v_7089 * 0.75))));
                        }
                    }
                    x_7092 = x_7092 + 1;
                }
                e_7094 = e_7094 + 1;
            }
            if ((hv_7103 > 0.1) && (i_7090 != 0)) {
                x_3_9773 = l_7099;;
                'l4: while (x_3_9773 <= r_7100) {
                    p_4_9779 = m::sin((((t_7104 * 9.0) + ((x_3_9773 as f64) * 2.7)) + ((i_7090 as f64) * 1.9)));;
                    if (p_4_9779 > 0.15) {
                        self.f_px_616_5((x_3_9773 + (if (p_4_9779 > 0.7) { 1 } else { 0 })), (q_7091[0] - ((if ((p_4_9779 > 0.75) && (i_7090 > 3)) { 1 } else { 0 }) as f64)), &w2_7097, hv_7103);
                    }
                    x_3_9773 = (x_3_9773 + 2);;
                }
            }
            i_7090 = i_7090 + 1;
        }
        if ((S_7087.d[7].get() > 1.4) || (v_7089 < 0.2)) {
            return;
        }
        e_3_9769 = i64f(m::round((26.0 * m::min(1.0, (v_7089 * 1.4)))));;
        y_3_9771 = 58;;
        'l5: while (y_3_9771 < 63) {
            l_3_9765 = (i32f((74.0 + (((y_3_9771 - 58) as f64) * 1.4))) | i32i(0));;
            x_4_9774 = l_3_9765;;
            'l6: while (x_4_9774 < ((l_3_9765 + e_3_9769) - ((y_3_9771 - 60).abs() * 3))) {
                p_5_9780 = ((((x_4_9774 as f64) - (t_7104 * 9.0)) + ((y_3_9771 * 5) as f64)) % 11.0);;
                if (p_5_9780 < 0.0) {
                    p_5_9780 = (p_5_9780 + 11.0);;
                }
                self.f_px_616_0(x_4_9774, y_3_9771, &(if (p_5_9780 < 2.4) { w2_7097.clone() } else { w1_7096.clone() }), ((0.25 + (0.5 * v_7089)) * (if (p_5_9780 < 2.4) { 0.8 } else { 1.0 })));
                x_4_9774 = x_4_9774 + 1;
            }
            y_3_9771 = y_3_9771 + 1;
        }
        if (v_7089 > 0.5) {
            x_5_9775 = 91;;
            'l7: while (x_5_9775 < 98) {
                self.f_vl_619_0(x_5_9775, 56, 2, &(if (((x_5_9775 + i64f(m::floor((t_7104 * 8.0)))) % 3) != 0) { w1_7096.clone() } else { w2_7097.clone() }), v_7089);
                x_5_9775 = x_5_9775 + 1;
            }
        }
    }

    fn f_vl_619_3(&self, x_4161: f64, y_4162: f64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_1(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_pots_977(&self, k_6864: &R<S12>, S_6865: &R<S8>) {
        let mut a_6866: Arr<f64> = <Arr<f64>>::u();
        let mut b_6867: Arr<f64> = <Arr<f64>>::u();
        let mut g_6868: Arr<f64> = <Arr<f64>>::u();
        let mut p_6869: Arr<f64> = <Arr<f64>>::u();
        let mut l_6870: Arr<f64> = <Arr<f64>>::u();
        let mut d_6871: Arr<f64> = <Arr<f64>>::u();
        let mut s_6872: i64 = 0;
        a_6866 = self.f_nq_750(&k_6864, &Arr::of(vec![60.0, 140.0, 228.0]));
        b_6867 = self.f_nq_750(&k_6864, &Arr::of(vec![36.0, 96.0, 180.0]));
        g_6868 = self.f_nq_750(&k_6864, &Arr::of(vec![60.0, 148.0, 104.0]));
        p_6869 = self.f_nq_750(&k_6864, &Arr::of(vec![240.0, 80.0, 156.0]));
        l_6870 = self.f_nq_750(&k_6864, &Arr::of(vec![255.0, 152.0, 200.0]));
        d_6871 = self.f_nq_750(&k_6864, &Arr::of(vec![192.0, 40.0, 120.0]));
        s_6872 = i64f(m::round(((m::sin((S_6865.d[31].get() * 1.2)) * m::min(1.0, (m::abs(S_6865.d[10].get()) * 1.6))) + (S_6865.d[10].get() * 0.4))));
        (Arr::<[f64; 3]>::of(vec![[67.0, 57.0, 0.0], [79.0, 61.0, 1.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6873: [f64; 3] = b0_;         let mut x_6874: f64 = f64::NAN;
        let mut y_6875: f64 = f64::NAN;
        x_6874 = q_6873[0];
        y_6875 = q_6873[1];
        self.f_hl_618_0((x_6874 - 2.0), (y_6875 - 3.0), 5, &a_6866, f64::NAN);
        self.f_rect_617_1((x_6874 - 2.0), (y_6875 - 2.0), 4, 2, &a_6866, f64::NAN);
        self.f_vl_619_3((x_6874 + 1.0), (y_6875 - 2.0), 2, &b_6867, f64::NAN);
        self.f_hl_618_0((x_6874 - 1.0), y_6875, 3, &b_6867, f64::NAN);
        if tr(q_6873[2]) {
            self.f_hl_618_0((x_6874 - 3.0), (y_6875 - 4.0), 7, &g_6868, f64::NAN);
            self.f_hl_618_0(((x_6874 - 2.0) + (s_6872 as f64)), (y_6875 - 5.0), 6, &p_6869, f64::NAN);
            self.f_hl_618_0(((x_6874 - 3.0) + (s_6872 as f64)), (y_6875 - 6.0), 4, &p_6869, f64::NAN);
            self.f_px_616_3(((x_6874 + 2.0) + (s_6872 as f64)), (y_6875 - 6.0), &g_6868, f64::NAN);
            self.f_hl_618_0(((x_6874 - 1.0) + (s_6872 as f64)), (y_6875 - 7.0), 3, &l_6870, f64::NAN);
            self.f_px_616_3(((x_6874 - 3.0) + (s_6872 as f64)), (y_6875 - 5.0), &g_6868, f64::NAN);
            self.f_px_616_3((x_6874 + (s_6872 as f64)), (y_6875 - 5.0), &d_6871, f64::NAN);
            self.f_px_616_3(((x_6874 + 3.0) + (s_6872 as f64)), (y_6875 - 4.0), &d_6871, f64::NAN);
            self.f_px_616_3(((x_6874 + 1.0) + ((s_6872 * 2) as f64)), (y_6875 - 8.0), &p_6869, f64::NAN);
            if (S_6865.d[5].get() > 0.4) {
                self.f_hl_618_0(((x_6874 - 1.0) + (s_6872 as f64)), (y_6875 - 8.0), 3, &k_6864.sc_.get(), f64::NAN);
                self.f_px_616_3(((x_6874 - 3.0) + (s_6872 as f64)), (y_6875 - 7.0), &k_6864.sc_.get(), f64::NAN);
                self.f_px_616_3(((x_6874 + 2.0) + (s_6872 as f64)), (y_6875 - 7.0), &k_6864.sc_.get(), f64::NAN);
            }
        } else {
            self.f_hl_618_0((x_6874 - 2.0), (y_6875 - 4.0), 5, &g_6868, f64::NAN);
            self.f_hl_618_0(((x_6874 - 1.0) + (s_6872 as f64)), (y_6875 - 5.0), 4, &p_6869, f64::NAN);
            self.f_hl_618_0((x_6874 + (s_6872 as f64)), (y_6875 - 6.0), 2, &l_6870, f64::NAN);
            self.f_px_616_3(((x_6874 - 2.0) + (s_6872 as f64)), (y_6875 - 5.0), &d_6871, f64::NAN);
            self.f_px_616_3(((x_6874 + 2.0) + (s_6872 as f64)), (y_6875 - 6.0), &g_6868, f64::NAN);
            if (S_6865.d[5].get() > 0.4) {
                self.f_hl_618_0(((x_6874 - 1.0) + (s_6872 as f64)), (y_6875 - 6.0), 3, &k_6864.sc_.get(), f64::NAN);
            }
        }
 });
    }

    fn f_lerp_3_1(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_at_970(&self, A_6832: &Arr<[f64; 2]>, x_6833: i64) -> f64 {
        let mut i_6834: i64 = 0;
        i_6834 = 1;
        'l1: while ((i_6834 < (A_6832.len() - 1)) && (A_6832.at(i_6834)[0] < (x_6833 as f64))) {
            i_6834 = i_6834 + 1;
        }
        return self.f_lerp_3_1(A_6832.at((i_6834 - 1))[1], A_6832.at(i_6834)[1], (((x_6833 as f64) - A_6832.at((i_6834 - 1))[0]) / (A_6832.at(i_6834)[0] - A_6832.at((i_6834 - 1))[0])));
    }

    fn f_in9_971(&self, x_6835: f64, y_6836: f64) -> bool {
        return ((((x_6835 >= 0.0) && (x_6835 < ((0 + 44) as f64))) && (y_6836 >= 32.0)) && (y_6836 < ((32 + 24) as f64)));
    }

    fn f_pk_975(&self, x_6844: i64, y_6845: i64) -> bool {
        return (self.f_in9_971((x_6844 as f64), (y_6845 as f64)) && (self.g_BG_6504.r().geti(((((y_6845 - 32) * 44) + x_6844) - 0)) > 3));
    }

    fn f_grow_969(&self) {
        let mut x_6819: i64 = 0;
        let mut y_6820: i64 = 0;
        let mut i_6821: i64 = 0;
        let mut n_6822: f64 = f64::NAN;
        let mut X_6823: f64 = f64::NAN;
        let mut Y_6824: f64 = f64::NAN;
        let mut tp_6825: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut bt_6826: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_6829: i64 = 0;
        let mut b_6830: i64 = 0;
        let mut x_2_9648: i64 = 0;
        let mut y_3_9652: i64 = 0;
        let mut n_3_9654: f64 = f64::NAN;
        self.g_BG_6504.set(Ta::<u8>::new(((44 * 24) as f64)));;
        tp_6825 = Arr::<[f64; 2]>::of(vec![[0.0, 35.0], [4.0, 33.4], [8.0, 36.0], [12.0, 34.6], [16.0, 38.0], [20.0, 37.0], [24.0, 41.0], [28.0, 40.4], [32.0, 43.6], [36.0, 43.0], [40.0, 46.0], [44.0, 48.0]]);
        bt_6826 = Arr::<[f64; 2]>::of(vec![[0.0, 51.0], [4.0, 53.0], [8.0, 50.0], [12.0, 53.0], [16.0, 50.5], [21.0, 53.0], [25.0, 49.5], [30.0, 51.5], [34.0, 49.0], [38.0, 51.5], [41.0, 49.0], [44.0, 48.0]]);
        x_6819 = 0;;
        'l1: while (x_6819 < (0 + 44)) {
            a_6829 = i64f(m::round((self.f_at_970(&tp_6825, x_6819) + (if (self.f_hsh_84_1(((x_6819 as f64) * 1.9)) > 0.62) { (-1.4) } else { ((if (self.f_hsh_84_1(((x_6819 as f64) * 1.9)) < 0.3) { 1 } else { 0 }) as f64) }))));
            b_6830 = i64f(m::round((self.f_at_970(&bt_6826, x_6819) + ((self.f_hsh_84_1((((x_6819 as f64) * 2.7) + 4.0)) - 0.5) * 2.6))));
            y_6820 = a_6829;;
            'l2: while (y_6820 <= b_6830) {
                'c2: {
                    if !self.f_in9_971((x_6819 as f64), (y_6820 as f64)) {
                        break 'c2;
                    }
                    n_6822 = self.f_hsh_84_1((((x_6819 as f64) * 1.31) + ((y_6820 as f64) * 7.7)));;
                    self.g_BG_6504.r().seti(((((y_6820 - 32) * 44) + x_6819) - 0), (if (y_6820 > (b_6830 - 2)) { 1 } else { (if ((y_6820 < (a_6829 + 2)) && (n_6822 > 0.35)) { 3 } else { (if (n_6822 > 0.72) { 3 } else { (if (n_6822 > 0.3) { 2 } else { 1 }) }) }) }));;
                }
                y_6820 = y_6820 + 1;
            }
            x_6819 = x_6819 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[2.0, 37.0, 14.0], [6.0, 41.0, 24.0], [1.0, 45.0, 10.0], [10.0, 37.0, 12.0], [12.0, 43.0, 20.0], [7.0, 48.0, 12.0], [15.0, 41.0, 8.0], [18.0, 46.0, 22.0], [14.0, 50.0, 6.0], [22.0, 41.0, 9.0], [24.0, 46.0, 15.0], [20.0, 51.0, 4.0], [29.0, 44.0, 16.0], [27.0, 49.0, 5.0], [33.0, 47.0, 14.0], [38.0, 47.0, 9.0], [36.0, 50.0, 4.0], [3.0, 51.0, 5.0], [4.0, 34.0, 3.0], [30.0, 41.0, 3.0], [41.0, 48.0, 3.0], [10.0, 51.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut c_6837: [f64; 3] = b0_; let mut m_6838: i64 = b1_;         let mut P_6839: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut q_6840: [f64; 2] = <[f64; 2]>::u();
        let mut d_6841: i64 = 0;
        P_6839 = Arr::<[f64; 2]>::of(vec![[c_6837[0], c_6837[1]]]);
        i_6821 = 0;;
        'l3: while (((i_6821 as f64) < (c_6837[2] * 3.0)) && ((P_6839.len() as f64) < c_6837[2])) {
            'c3: {
                q_6840 = P_6839.clone().get(i64f(m::floor((self.f_hsh_84_1((((i_6821 as f64) * 3.3) + ((m_6838 as f64) * 7.1))) * (P_6839.len() as f64)))));
                d_6841 = i64f(m::floor((self.f_hsh_84_1((((i_6821 as f64) * 5.9) + ((m_6838 as f64) * 2.7))) * 4.0)));
                X_6823 = (q_6840[0] + vg(&([1.0, -1.0, 0.0, 0.0]), d_6841));;
                Y_6824 = (q_6840[1] + vg(&([0.0, 0.0, 1.0, -1.0]), d_6841));;
                if (!self.f_in9_971(X_6823, Y_6824) || P_6839.clone().any(|b0_: [f64; 2], b1_: i64| -> bool { let mut z_6842: [f64; 2] = b0_;         return (same(z_6842[0], X_6823) && same(z_6842[1], Y_6824));
 })) {
                    break 'c3;
                }
                let _ = P_6839.push([X_6823, Y_6824]);
            }
            i_6821 = i_6821 + 1;
        }
        P_6839.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut z_6843: [f64; 2] = b0_;         if self.f_in9_971(z_6843[0], z_6843[1]) {
            self.g_BG_6504.r().setif(((((z_6843[1] - 32.0) * 44.0) + z_6843[0]) - 0.0), 7);;
        }
 });
 });
        y_3_9652 = ((32 + 24) - 1);;
        'l4: while (y_3_9652 >= 32) {
            x_2_9648 = ((0 + 44) - 1);;
            'l5: while (x_2_9648 >= 0) {
                if self.f_pk_975(x_2_9648, y_3_9652) {
                    n_3_9654 = self.f_hsh_84_1((((x_2_9648 as f64) * 4.7) + ((y_3_9652 as f64) * 1.9)));;
                    { let t0 = self.g_BG_6504.get(); let t1 = ((((y_3_9652 - 32) * 44) + x_2_9648) - 0); let t2 = (if (!self.f_pk_975(x_2_9648, (y_3_9652 + 1)) || (!self.f_pk_975((x_2_9648 - 1), y_3_9652) && (n_3_9654 > 0.4))) { 4 } else { (if ((!self.f_pk_975(x_2_9648, (y_3_9652 - 1)) || !self.f_pk_975((x_2_9648 + 1), y_3_9652)) && (n_3_9654 > 0.35)) { 6 } else { 5 }) }); t0.seti(t1, t2); };
                }
                x_2_9648 = x_2_9648 - 1;
            }
            y_3_9652 = y_3_9652 - 1;
        }
    }

    fn f_bloom_976(&self, k_6846: &R<S12>, S_6847: &R<S8>) {
        let mut L_6848: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut w_6849: f64 = f64::NAN;
        let mut aw_6850: f64 = f64::NAN;
        let mut t_6851: f64 = f64::NAN;
        let mut x_6852: i64 = 0;
        let mut y_6853: i64 = 0;
        let mut i_6854: i64 = 0;
        let mut j_6855: i64 = 0;
        let mut n_6856: f64 = f64::NAN;
        let mut d_6857: i64 = 0;
        let mut q_6858: i64 = 0;
        let mut f_6859: f64 = f64::NAN;
        let mut X_6860: i64 = 0;
        let mut sn_6861: f64 = f64::NAN;
        let mut v_6862: f64 = f64::NAN;
        let mut e_6863: [f64; 4] = <[f64; 4]>::u();
        let mut y_3_9661: f64 = f64::NAN;
        let mut y_4_9662: i64 = 0;
        let mut y_5_9663: i64 = 0;
        let mut d_3_9665: i64 = 0;
        let mut x_3_9667: i64 = 0;
        let mut x_4_9668: i64 = 0;
        let mut X_3_9670: i64 = 0;
        let mut q_3_9672: i64 = 0;
        let mut j_3_9675: i64 = 0;
        let mut n_3_9678: i64 = 0;
        let mut n_4_9679: i64 = 0;
        if !self.g_BG_6504.get().some() {
            self.f_grow_969();
        }
        L_6848 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_nq_750(&k_6846, &Arr::of(vec![44.0, 112.0, 88.0])), self.f_nq_750(&k_6846, &Arr::of(vec![60.0, 148.0, 104.0])), self.f_nq_750(&k_6846, &Arr::of(vec![104.0, 180.0, 120.0])), self.f_nq_750(&k_6846, &Arr::of(vec![192.0, 40.0, 120.0])), self.f_nq_750(&k_6846, &Arr::of(vec![240.0, 80.0, 156.0])), self.f_nq_750(&k_6846, &Arr::of(vec![255.0, 152.0, 200.0]))]);
        w_6849 = S_6847.d[10].get();
        aw_6850 = m::abs(w_6849);
        t_6851 = S_6847.d[31].get();
        sn_6861 = (S_6847.d[5].get() * 2.6);
        if (k_6846.k1_.get() > 0.1) {
            {  let t0 = self.f_mix_615(&L_6848.get(6), &k_6846.gold_.get(), (0.5 * k_6846.k1_.get())); L_6848.set(6, t0); };
            {  let t1 = self.f_mix_615(&L_6848.get(3), &k_6846.gold_.get(), (0.35 * k_6846.k1_.get())); L_6848.set(3, t1); };
        }
        v_6862 = (k_6846.dw_.get() * self.f_clamp_2_0(((((S_6847.w_.r().get(0) + S_6847.w_.r().get(1)) + S_6847.w_.r().get(2)) + (S_6847.w_.r().get(7) * 0.7)) + (S_6847.w_.r().get(9) * 0.4)), 0, 1));;
        if (v_6862 > 0.05) {
            y_6853 = 50;;
            'l1: while (y_6853 < 60) {
                d_6857 = i64f(m::round((m::sin(((t_6851 * 0.9) + ((y_6853 as f64) * 0.25))) * (0.7 + (aw_6850 * 1.6)))));;
                x_6852 = 0;;
                'l2: while (x_6852 < 44) {
                    'c2: {
                        X_6860 = ((x_6852 - 3) - d_6857);;
                        if ((X_6860 < 0) || (((y_6853 - 6) - 32) >= 24)) {
                            break 'c2;
                        }
                        q_6858 = self.g_BG_6504.r().geti(((((y_6853 - 6) - 32) * 44) + X_6860));;
                        if ((((q_6858 != 0) && (q_6858 != 6)) && (q_6858 != 3)) && (self.g_TM_6486.r().geti(((y_6853 * 128) + x_6852)) == 1)) {
                            self.f_px_616_0(x_6852, y_6853, &k_6846.L_.r().get(3), ((0.42 * v_6862) * (1.0 - (((y_6853 - 50) as f64) / 13.0))));
                        }
                    }
                    x_6852 = x_6852 + 1;
                }
                y_6853 = y_6853 + 1;
            }
        }
        i_6854 = 0;;
        'l3: while (i_6854 < 5) {
            e_6863 = self.g_TE_6510.get(i_6854);
            j_6855 = 0;;
            'l4: while ((j_6855 as f64) < e_6863[2]) {
                f_6859 = ((j_6855 as f64) / e_6863[2]);;
                X_3_9670 = i64f(m::round(((e_6863[0] + ((m::sin((((t_6851 * 0.9) + e_6863[3]) - (f_6859 * 1.5))) * f_6859) * (0.6 + (aw_6850 * 2.6)))) + (((w_6849 * 3.6) * f_6859) * f_6859))));;
                y_3_9661 = ((e_6863[1] + (j_6855 as f64)) - (i64f(m::round(((aw_6850 * f_6859) * 1.5))) as f64));;
                n_6856 = self.f_hsh_84_1((((j_6855 as f64) * 2.3) + ((i_6854 as f64) * 5.7)));;
                self.f_px_616_5(X_3_9670, y_3_9661, &L_6848.get((if (n_6856 > 0.5) { 2 } else { 1 })), f64::NAN);
                if (n_6856 > 0.55) {
                    self.f_px_616_5((X_3_9670 + 1), y_3_9661, &L_6848.get(5), f64::NAN);
                    self.f_px_616_5(X_3_9670, y_3_9661, &L_6848.get((if (n_6856 > 0.8) { 6 } else { 5 })), f64::NAN);
                    if (n_6856 > 0.72) {
                        self.f_px_616_5((X_3_9670 - 1), y_3_9661, &L_6848.get(4), f64::NAN);
                    }
                } else {
                    if (n_6856 < 0.22) {
                        self.f_px_616_5((X_3_9670 - 1), y_3_9661, &L_6848.get(3), f64::NAN);
                    } else {
                        if (n_6856 > 0.4) {
                            self.f_px_616_5((X_3_9670 + 1), y_3_9661, &L_6848.get(2), f64::NAN);
                        }
                    }
                }
                j_6855 = j_6855 + 1;
            }
            i_6854 = i_6854 + 1;
        }
        y_4_9662 = 0;;
        'l5: while (y_4_9662 < 24) {
            d_3_9665 = (if (aw_6850 > 0.2) { i64f(m::round(((m::sin(((t_6851 * 1.1) + ((y_4_9662 as f64) * 0.32))) * (aw_6850 - 0.1)) * 1.4))) } else { i64f(m::round(((m::sin(((t_6851 * 0.5) + ((y_4_9662 as f64) * 0.2))) * 0.6) * (1.0 - ((y_4_9662 as f64) / 24.0))))) });;
            x_3_9667 = 0;;
            'l6: while (x_3_9667 < 44) {
                if ({ let a_ = self.g_BG_6504.r().geti(((y_4_9662 * 44) + x_3_9667)); q_3_9672 = a_; a_ } != 0) {
                    self.f_px_616_0(((0 + x_3_9667) + d_3_9665), (32 + y_4_9662), &L_6848.get(q_3_9672), f64::NAN);
                    if ((d_3_9665 > 0) && (x_3_9667 == 0)) {
                        n_3_9678 = 0;;
                        'l7: while (n_3_9678 < d_3_9665) {
                            self.f_px_616_0(n_3_9678, (32 + y_4_9662), &L_6848.get(q_3_9672), f64::NAN);
                            n_3_9678 = n_3_9678 + 1;
                        }
                    }
                }
                x_3_9667 = x_3_9667 + 1;
            }
            y_4_9662 = y_4_9662 + 1;
        }
        if (sn_6861 > 0.1) {
            x_4_9668 = 0;;
            'l8: while (x_4_9668 < 44) {
                y_5_9663 = 0;;
                'l9: while ((y_5_9663 < 24) && !(self.g_BG_6504.r().geti(((y_5_9663 * 44) + x_4_9668)) != 0)) {
                    y_5_9663 = y_5_9663 + 1;
                }
                n_4_9679 = i64f(m::round(((sn_6861 * (0.55 + (0.6 * self.f_hsh_84_1((((x_4_9668 as f64) * 0.83) + 2.0))))) - 0.35)));;
                j_3_9675 = 0;;
                'l10: while (j_3_9675 < n_4_9679) {
                    self.f_px_616_0((0 + x_4_9668), ((32 + y_5_9663) + j_3_9675), &k_6846.sc_.get(), f64::NAN);
                    j_3_9675 = j_3_9675 + 1;
                }
                if ((sn_6861 > 1.4) && (self.f_hsh_84_1(((x_4_9668 as f64) * 1.7)) > 0.45)) {
                    y_5_9663 = (y_5_9663 + (5 + i64f(m::floor((self.f_hsh_84_1(((x_4_9668 as f64) * 0.61)) * 5.0)))));;
                    if ((y_5_9663 < 24) && (self.g_BG_6504.r().geti(((y_5_9663 * 44) + x_4_9668)) != 0)) {
                        self.f_px_616_0((0 + x_4_9668), (32 + y_5_9663), &k_6846.sc_.get(), f64::NAN);
                        if (self.f_hsh_84_1(((x_4_9668 as f64) * 3.1)) > 0.5) {
                            self.f_px_616_0(((0 + x_4_9668) + 1), (32 + y_5_9663), &k_6846.sc_.get(), f64::NAN);
                        }
                    }
                }
                x_4_9668 = x_4_9668 + 1;
            }
        }
    }

    fn f_spouts_1003(&self, k_7107: &R<S12>, S_7108: &R<S8>, Q_7109: &Arr<Arr<f64>>) {
        let mut v_7110: f64 = f64::NAN;
        let mut y_7111: i64 = 0;
        let mut q_7112: Arr<f64> = <Arr<f64>>::u();
        let mut b_7113: Arr<f64> = <Arr<f64>>::u();
        let mut g_7114: Arr<f64> = <Arr<f64>>::u();
        let mut o_7115: i64 = 0;
        let mut n_7116: i64 = 0;
        v_7110 = self.f_clamp_2_0(((S_7108.d[6].get() - 0.5) * 2.5), 0, 1);
        q_7112 = Q_7109.get(10);
        b_7113 = self.f_mix_615(&Q_7109.get(8), &q_7112, 0.5);
        g_7114 = self.f_nq_750(&k_7107, &Arr::of(vec![108.0, 132.0, 168.0]));
        if (v_7110 < 0.05) {
            return;
        }
        self.f_hl_618_1(73, 38, 3, &g_7114, f64::NAN);
        self.f_hl_618_1(36, 34, 2, &g_7114, f64::NAN);
        n_7116 = i64f(m::round((16.0 * v_7110)));;
        y_7111 = 0;;
        'l1: while (y_7111 < n_7116) {
            o_7115 = i64f(m::round((m::sqrt((y_7111 as f64)) * 1.1)));;
            self.f_rect_617_0((76 + o_7115), (38 + y_7111), 2, 1, &(if ((i32i((y_7111 - i64f(m::floor((k_7107.t_.get() * 22.0))))) & i32i(3)) != 0) { q_7112.clone() } else { b_7113.clone() }), f64::NAN);
            if ((y_7111 > 5) && ((i32i((y_7111 - i64f(m::floor((k_7107.t_.get() * 17.0))))) & i32i(3)) == 0)) {
                self.f_px_616_0((78 + o_7115), (38 + y_7111), &b_7113, 0.8);
            }
            y_7111 = y_7111 + 1;
        }
        if (v_7110 > 0.9) {
            self.f_hl_618_1(77, 54, 8, &q_7112, 0.85);
            self.f_px_616_0((78 + (i32f((k_7107.t_.get() * 7.0)) & i32i(3))), 52, &q_7112, f64::NAN);
            self.f_px_616_0((83 - (i32f((k_7107.t_.get() * 6.0)) & i32i(1))), 51, &q_7112, f64::NAN);
            self.f_hl_618_1(75, 55, 12, &b_7113, 0.7);
        }
    }

    fn f_eaves_1004(&self, k_7117: &R<S12>, S_7118: &R<S8>, Q_7119: &Arr<Arr<f64>>) {
        let mut v_7120: f64 = f64::NAN;
        let mut ic_7121: f64 = f64::NAN;
        let mut i_7122: i64 = 0;
        let mut h_7123: i64 = 0;
        let mut x_7124: f64 = f64::NAN;
        let mut y_7125: i64 = 0;
        let mut l_7126: i64 = 0;
        let mut a_7127: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9783: i64 = 0;
        let mut x_3_9785: f64 = f64::NAN;
        let mut y_3_9787: i64 = 0;
        let mut h_3_9790: f64 = f64::NAN;
        v_7120 = m::max((S_7118.d[6].get() * 1.2), S_7118.w_.r().get(8));
        ic_7121 = S_7118.d[27].get();
        a_7127 = self.f_mix_615(&k_7117.sc_.get(), &Q_7119.get(8), 0.25);
        if (ic_7121 > 0.05) {
            i_7122 = 0;;
            'l1: while (i_7122 < 12) {
                x_7124 = (Arr::<f64>::of(vec![4.0, 8.0, 11.0, 16.0, 20.0, 26.0, 31.0, 34.0, 55.0, 58.0, 65.0, 68.0])).get(i_7122);;
                y_7125 = (if (i_7122 < 8) { 33 } else { 38 });;
                l_7126 = i64f(m::round((ic_7121 * (1.4 + (2.8 * self.f_hsh_84_1(((i_7122 as f64) * 3.7)))))));;
                h_7123 = 0;;
                'l2: while (h_7123 < l_7126) {
                    self.f_px_616_2(x_7124, (y_7125 + h_7123), &(if (h_7123 == (l_7126 - 1)) { k_7117.sc_.get() } else { a_7127.clone() }), f64::NAN);
                    h_7123 = h_7123 + 1;
                }
                i_7122 = i_7122 + 1;
            }
        }
        if (v_7120 > 0.15) {
            i_3_9783 = 0;;
            'l3: while (i_3_9783 < 6) {
                h_3_9790 = ((((k_7117.t_.get() * 0.5) + ((i_3_9783 as f64) * 0.37)) % 1.0) * 1.5);;
                x_3_9785 = vg(&([26.0, 34.0, 55.0, 58.0, 65.0, 68.0]), i_3_9783);;
                y_3_9787 = (if (i_3_9783 < 2) { 35 } else { 40 });;
                if (h_3_9790 < 1.0) {
                    self.f_px_616_3(x_3_9785, ((y_3_9787 as f64) + ((h_3_9790 * h_3_9790) * 9.0)), &Q_7119.get(10), 0.9);
                    if (h_3_9790 > 0.5) {
                        self.f_px_616_3(x_3_9785, (((y_3_9787 - 1) as f64) + ((h_3_9790 * h_3_9790) * 9.0)), &Q_7119.get(10), 0.5);
                    }
                }
                i_3_9783 = i_3_9783 + 1;
            }
        }
    }

    fn f_px_616_6(&self, x_4139: f64, y_4140: f64, q_4141: [f64; 3], a_4142: f64) {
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

    fn f_lamps_979(&self, k_6876: &R<S12>, S_6877: &R<S8>) {
        let mut ir_6878: Arr<f64> = <Arr<f64>>::u();
        let mut n_6879: i64 = 0;
        let mut q_6880: [f64; 2] = <[f64; 2]>::u();
        let mut f_6881: f64 = f64::NAN;
        let mut x_6882: f64 = f64::NAN;
        let mut y_6883: f64 = f64::NAN;
        ir_6878 = self.f_nq_750(&k_6876, &Arr::of(vec![76.0, 80.0, 120.0]));
        n_6879 = 0;;
        'l1: while (n_6879 < 3) {
            q_6880 = self.g_LP_6513.get(n_6879);;
            f_6881 = S_6877.lp_.r().get(n_6879);;
            x_6882 = q_6880[0];;
            y_6883 = q_6880[1];;
            if (n_6879 == 2) {
                self.f_px_616_3(x_6882, (y_6883 - 1.0), &ir_6878, f64::NAN);
            } else {
                self.f_hl_618_0((x_6882 - 2.0), (y_6883 - 2.0), 3, &ir_6878, f64::NAN);
                self.f_px_616_3(x_6882, (y_6883 - 1.0), &ir_6878, f64::NAN);
            }
            self.f_rect_617_1((x_6882 - 1.0), y_6883, 3, 3, &self.f_mix_615(&self.f_nq_750(&k_6876, &Arr::of(vec![140.0, 148.0, 180.0])), &Arr::of(vec![255.0, 204.0, 96.0]), f_6881), f64::NAN);
            if (f_6881 > 0.03) {
                self.f_px_616_6(x_6882, (y_6883 + 1.0), [255.0, 248.0, 220.0], f_6881);
                self.f_glo_731_0(&k_6876, x_6882, (y_6883 + 2.0), (if (n_6879 == 2) { 14 } else { 20 }), &Arr::of(vec![255.0, 166.0, 72.0]), (f_6881 * (0.24 + (0.26 * (1.0 - k_6876.dw_.get())))));
                self.f_glo_731_0(&k_6876, (x_6882 + 3.0), (y_6883 + 9.0), 14, &Arr::of(vec![255.0, 156.0, 64.0]), ((f_6881 * 0.26) * (1.0 - k_6876.dw_.get())));
            }
            n_6879 = n_6879 + 1;
        }
    }

    fn f_passing_1020(&self, k_7292: &R<S12>, S_7293: &R<S8>, q_7294: &Arr<f64>, v_7295: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7296: i64 = 0;
        let mut y_7297: i64 = 0;
        let mut h_7298: f64 = f64::NAN;
        let mut i_7299: i64 = 0;
        let mut j_7300: i64 = 0;
        let mut q0_7301: f64 = f64::NAN;
        let mut q1_7302: f64 = f64::NAN;
        let mut q2_7303: f64 = f64::NAN;
        let mut h_2_9893: f64 = f64::NAN;
        q0_7301 = q_7294.get(0);
        q1_7302 = q_7294.get(1);
        q2_7303 = q_7294.get(2);
        y_7297 = 17;;
        'l1: while (y_7297 < 64) {
            x_7296 = 0;;
            'l2: while (x_7296 < 128) {
                'c2: {
                    h_7298 = (m::abs((((x_7296 as f64) + (((y_7297 - 48) as f64) * 0.5)) - S_7293.d[11].get())) / 30.0);;
                    if (h_7298 > 1.12) {
                        if (((x_7296 as f64) + (((y_7297 - 48) as f64) * 0.5)) > S_7293.d[11].get()) {
                            break 'l2;
                        }
                        break 'c2;
                    }
                    i_7299 = ((y_7297 * 128) + x_7296);;
                    if (((y_7297 < 31) && !(self.g_TM_6486.r().geti(i_7299) != 0)) && ((x_7296 - 19).abs() > self.f_dw9_962(13.min((y_7297 - 17))))) {
                        break 'c2;
                    }
                    j_7300 = (i_7299 * 3);;
                    h_2_9893 = (((1.0 - self.f_smooth01_150(h_7298, 0.84, 1.12)) * 0.5) * v_7295);;
                    { let t0 = j_7300; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q0_7301 - (l_g_fb_5.geti(j_7300) as f64)) * h_2_9893)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7300 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q1_7302 - (l_g_fb_5.geti((j_7300 + 1)) as f64)) * h_2_9893)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7300 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q2_7303 - (l_g_fb_5.geti((j_7300 + 2)) as f64)) * h_2_9893)); l_g_fb_5.set(t6, t8);  };
                }
                x_7296 = x_7296 + 1;
            }
            y_7297 = y_7297 + 1;
        }
    }

    fn f_petals_1016(&self, k_7261: &R<S12>, S_7262: &R<S8>) {
        let mut P_7263: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut w_7264: Ta<f64> = <Ta<f64>>::u();
        let mut i_7265: i64 = 0;
        let mut q_7266: R<S20> = <R<S20>>::u();
        let mut v_7267: f64 = f64::NAN;
        let mut g_7268: f64 = f64::NAN;
        let mut x_7269: i64 = 0;
        let mut y_7270: i64 = 0;
        let mut s_7271: f64 = f64::NAN;
        P_7263 = S_7262.leaf_.get();
        w_7264 = S_7262.w_.get();
        v_7267 = m::max(w_7264.get(2), w_7264.get(11));
        s_7271 = S_7262.d[10].get();
        {  let t0 = S_7262.d[32].get(); let t1 = (t0 - k_7261.dt_.get()); S_7262.d[32].set(t1);  };
        {  let t2 = S_7262.d[33].get(); let t3 = (t2 + ((((if (((S_7262.d[32].get() < 0.0) && (S_7262.d[32].get() > -4.0)) && (S_7262.d[0].get() < 4.0)) { 1 } else { 0 }) as f64) - S_7262.d[33].get()) * m::min(1.0, (k_7261.dt_.get() * 1.5)))); S_7262.d[33].set(t3);  };
        if (S_7262.d[32].get() < -4.0) {
            {  let t4 = (9.0 + (self.f_hsh_84_1((k_7261.t_.get() * 1.3)) * 5.0)); S_7262.d[32].set(t4); };
        }
        if (((v_7267 > 0.4) && (P_7263.len() < 15)) && (self.rng.next() < (k_7261.dt_.get() * 4.0))) {
            let _ = P_7263.push({ let t5: f64 = ((self.rng.next() * 40.0) + 1e-9); let t6: f64 = (38.0 + (self.rng.next() * 10.0)); let t7: f64 = (self.rng.next() * 6.0); let t8: f64 = ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64); let t9: f64 = 0.0; let t10: f64 = -1.0; let t11: f64 = (0.8 + (self.rng.next() * 0.5)); R::new(S20 { x_: Cell::new(t5), y_: Cell::new(t6), h_: Cell::new(t7), c_: Cell::new(t8), m_: Cell::new(t9), n_: Cell::new(t10), v_: Cell::new(t11) }) });
        }
        if (((((v_7267 < 0.4) && (w_7264.get(4) < 0.5)) && (S_7262.d[6].get() < 0.3)) && (P_7263.len() < 13)) && (self.rng.next() < ((k_7261.dt_.get() * (0.55 + (3.4 * S_7262.d[33].get()))) * ((if ((S_7262.d[0].get() < 4.0) || (S_7262.d[0].get() == 10.0)) { 1 } else { 0 }) as f64)))) {
            let _ = P_7263.push({ let t12: f64 = ((26.0 + (self.rng.next() * 14.0)) + 1e-9); let t13: f64 = (40.0 + (self.rng.next() * 4.0)); let t14: f64 = (self.rng.next() * 6.0); let t15: f64 = ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64); let t16: f64 = 1.0; let t17: f64 = -1.0; let t18: f64 = (0.8 + (self.rng.next() * 0.5)); R::new(S20 { x_: Cell::new(t12), y_: Cell::new(t13), h_: Cell::new(t14), c_: Cell::new(t15), m_: Cell::new(t16), n_: Cell::new(t17), v_: Cell::new(t18) }) });
        }
        i_7265 = (P_7263.len() - 1);;
        'l1: while (i_7265 >= 0) {
            'c1: {
                q_7266 = P_7263.get(i_7265);;
                {  let t19 = q_7266.h_.get(); let t20 = (t19 + k_7261.dt_.get()); q_7266.h_.set(t20);  };
                if (q_7266.m_.get() == 0.0) {
                    {  let t21 = q_7266.x_.get(); let t22 = (t21 + (((k_7261.dt_.get() * 36.0) * s_7271) * q_7266.v_.get())); q_7266.x_.set(t22);  };
                    {  let t23 = q_7266.y_.get(); let t24 = (t23 + (k_7261.dt_.get() * ((m::sin((q_7266.h_.get() * 2.1)) * 7.0) - (3.4 * m::abs(s_7271))))); q_7266.y_.set(t24);  };
                    if (((q_7266.x_.get() > 131.0) || (q_7266.x_.get() < -3.0)) || (m::abs(s_7271) < 0.12)) {
                        if (m::abs(s_7271) < 0.12) {
                            q_7266.m_.set(2.0);;
                        } else {
                            let _ = P_7263.splice((i_7265 as f64), 1.0, vec![]);
                            break 'c1;
                        }
                    }
                } else {
                    if (q_7266.m_.get() == 2.0) {
                        {  let t25 = q_7266.x_.get(); let t26 = (t25 + (k_7261.dt_.get() * 3.0)); q_7266.x_.set(t26);  };
                        {  let t27 = q_7266.y_.get(); let t28 = (t27 + (k_7261.dt_.get() * 9.0)); q_7266.y_.set(t28);  };
                        if (q_7266.y_.get() > 63.0) {
                            let _ = P_7263.splice((i_7265 as f64), 1.0, vec![]);
                            break 'c1;
                        }
                    } else {
                        g_7268 = self.f_clamp_2_0(((q_7266.y_.get() - 40.0) / 22.0), 0, 1);;
                        {  let t29 = q_7266.x_.get(); let t30 = (t29 + (((k_7261.dt_.get() * q_7266.v_.get()) * (if (g_7268 < 0.08) { 9.0 } else { (5.0 + (7.0 * g_7268)) })) * (0.75 + (0.5 * m::sin((q_7266.h_.get() * 1.7)))))); q_7266.x_.set(t30);  };
                        {  let t31 = q_7266.y_.get(); let t32 = (t31 + ((k_7261.dt_.get() * q_7266.v_.get()) * ((3.2 + (m::sin((q_7266.h_.get() * 3.1)) * 2.6)) + (g_7268 * 2.0)))); q_7266.y_.set(t32);  };
                        if (q_7266.y_.get() > 63.5) {
                            let _ = P_7263.splice((i_7265 as f64), 1.0, vec![]);
                            break 'c1;
                        }
                    }
                }
                x_7269 = i64f(m::round(q_7266.x_.get()));;
                y_7270 = i64f(m::round((q_7266.y_.get() + (if tr(q_7266.m_.get()) { 0.0 } else { (m::sin(((q_7266.x_.get() * 0.09) + q_7266.h_.get())) * 2.0) }))));;
                self.f_rect_617_0(x_7269, y_7270, 2, (if (m::sin(((k_7261.t_.get() * 4.0) + (q_7266.h_.get() * 2.0))) > 0.0) { 1 } else { 2 }), &self.f_nq_750(&k_7261, &self.g_PC_6554.getf(q_7266.c_.get())), f64::NAN);
            }
            i_7265 = i_7265 - 1;
        }
    }

    fn f_gulls_1017(&self, k_7272: &R<S12>, S_7273: &R<S8>) {
        let mut i_7274: i64 = 0;
        let mut v_7275: f64 = f64::NAN;
        let mut n_7276: i64 = 0;
        let mut on_7277: f64 = f64::NAN;
        let mut h_7278: f64 = f64::NAN;
        let mut x_7279: i64 = 0;
        let mut y_7280: i64 = 0;
        let mut q_7281: Arr<f64> = <Arr<f64>>::u();
        let mut w_7282: Ta<f64> = <Ta<f64>>::u();
        let mut t_7283: f64 = f64::NAN;
        let mut v_2_9883: f64 = f64::NAN;
        let mut n_2_9885: i64 = 0;
        on_7277 = S_7273.d[0].get();
        w_7282 = S_7273.w_.get();
        t_7283 = k_7272.t_.get();
        i_7274 = 0;;
        'l1: while (i_7274 < 2) {
            'c1: {
                v_7275 = S_7273.gu_.r().get(i_7274);;
                n_7276 = (if ((S_7273.d[37].get() < 2.0) && (((on_7277 < 4.0) || (on_7277 == 9.0)) || (on_7277 == 7.0))) { 1 } else { 0 });;
                if v_7275.is_nan() {
                    v_7275 = (n_7276 as f64);;
                }
                { let t0 = S_7273.gu_.get(); let t1 = i_7274; let t2 = { let a_ = self.f_clamp_2_0((v_7275 + (k_7272.dt_.get() * (if (n_7276 != 0) { (if ((S_7273.d[2].get() > 4.0) || (v_7275 > 0.5)) { 0.12 } else { 0.0 }) } else { (-0.16) }))), 0, 1); v_2_9883 = a_; a_ }; t0.set(t1, t2); };
                if (v_2_9883 <= 0.0) {
                    break 'c1;
                }
                h_7278 = ((t_7283 * (0.3 + ((i_7274 as f64) * 0.07))) + ((i_7274 as f64) * 2.6));;
                x_7279 = i64f(m::round(((90.0 + (m::cos(h_7278) * ((24 - (i_7274 * 6)) as f64))) + ((1.0 - self.f_smooth01_150(v_2_9883, 0.0, 1.0)) * ((if (i_7274 != 0) { 70 } else { 90 }) as f64)))));;
                y_7280 = i64f(m::round(((24.0 + (m::sin((h_7278 * 2.0)) * 3.0)) - ((i_7274 * 4) as f64))));;
                n_2_9885 = (if ((m::sin(((t_7283 * 5.0) + ((i_7274 * 2) as f64))) > 0.0) || (m::sin((h_7278 * 2.0)) > 0.4)) { (-1) } else { 1 });;
                q_7281 = self.f_nq_750(&k_7272, &(if (k_7272.dw_.get() > 0.5) { Arr::of(vec![84.0, 104.0, 156.0]) } else { Arr::of(vec![80.0, 88.0, 140.0]) }));;
                self.f_hl_618_1((x_7279 - 1), y_7280, 3, &q_7281, f64::NAN);
                self.f_hl_618_1((x_7279 - 3), (y_7280 + n_2_9885), 2, &q_7281, f64::NAN);
                self.f_hl_618_1((x_7279 + 2), (y_7280 + n_2_9885), 2, &q_7281, f64::NAN);
            }
            i_7274 = i_7274 + 1;
        }
    }

    fn f_land_1011(&self, x_7209: f64) -> f64 {
        let mut r_7210: f64 = f64::NAN;
        let mut i_7211: i64 = 0;
        r_7210 = self.rng.next();
        self.g_LN_6544.set((-1));;
        if (x_7209 > 73.0) {
            return (if (r_7210 < 0.72) { (33.0 + (self.rng.next() * 22.0)) } else { (57.0 + (self.rng.next() * 6.0)) });
        }
        if ((x_7209 > 40.0) && (r_7210 < 0.62)) {
            i_7211 = i64f(m::floor((self.rng.next() * 9.0)));; r_7210 = 0.0;;
            'l1: while (r_7210 < 9.0) {
                if ((x_7209 >= self.g_ST_6483.at(i_7211)[3]) && (x_7209 <= self.g_ST_6483.at(i_7211)[4])) {
                    self.g_LN_6544.set(i_7211);;
                    return self.g_ST_6483.at(i_7211)[0];
                }
                r_7210 = r_7210 + 1.0; i_7211 = ((i_7211 + 1) % 9);;
            }
        }
        if (x_7209 > 52.0) {
            return 35.0;
        }
        if (x_7209 > 36.0) {
            return ((if ((x_7209 > 41.0) && (x_7209 < 47.0)) { 13 } else { 17 }) as f64);
        }
        if ((r_7210 < 0.62) && (m::abs((x_7209 - 19.0)) < 15.0)) {
            return (((17.0 + 14.3) - m::sqrt(m::max(0.0, (((15 * 15) as f64) - ((x_7209 - 19.0) * (x_7209 - 19.0)))))) - 1.0);
        }
        return ((36.0 + (x_7209 * 0.24)) + (self.rng.next() * 6.0));
    }

    fn f_pick_1013(&self, q_7234: &R<S22>, warm_7235: f64, I_7214: &Arr<f64>) {
        let mut r_7236: f64 = f64::NAN;
        let mut z_7237: f64 = f64::NAN;
        let mut m_7238: i64 = 0;
        let mut X_7239: f64 = f64::NAN;
        r_7236 = self.rng.next();
        z_7237 = 0.0;
        q_7234.k_.set(-1.0);;
        m_7238 = 0;;
        'l1: while (m_7238 < 6) {
            z_7237 = (z_7237 + I_7214.get(m_7238));;
            if (r_7236 < z_7237) {
                q_7234.k_.set((m_7238 as f64));;
                break 'l1;
            }
            m_7238 = m_7238 + 1;
        }
        q_7234.w_.set((self.rng.next() * 0.9));;
        if (q_7234.k_.get() < 0.0) {
            return;
        }
        q_7234.y_.set((if tr(warm_7235) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7234.s_.set(vgf(&([0.16, 0.02, 0.1, 0.24, 0.3, (-0.62)]), q_7234.k_.get()));;
        X_7239 = (self.rng.next() * 128.0);
        {  let t0 = self.f_land_1011(X_7239); q_7234.l_.set(t0); };
        q_7234.n_.set((self.g_LN_6544.get() as f64));;
        q_7234.x_.set((X_7239 - (q_7234.s_.get() * (q_7234.l_.get() - q_7234.y_.get()))));;
        q_7234.b_.set(0.0);;
        q_7234.h_.set((self.rng.next() * 6.0));;
        q_7234.v_.set(((vgf(&([66.0, 104.0, 74.0, 52.0, 6.5, 92.0]), q_7234.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7234.k_.get() == 4.0) { (0.8 + (q_7234.f_.get() * 0.3)) } else { 1.0 })));;
    }

    fn f_wet_1010(&self, x_7207: f64, y_7208: f64) -> bool {
        return ((x_7207 > 73.0) && (y_7208 < 56.0));
    }

    fn f_fall_1012(&self, k_7212: &R<S12>, S_7213: &R<S8>) {
        let mut I_7214: Arr<f64> = <Arr<f64>>::u();
        let mut i_7215: i64 = 0;
        let mut q_7216: R<S22> = <R<S22>>::u();
        let mut n_7217: i64 = 0;
        let mut sl_7218: f64 = f64::NAN;
        let mut x_7219: f64 = f64::NAN;
        let mut y_7220: f64 = f64::NAN;
        let mut j_7221: i64 = 0;
        let mut A_7222: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut to_7223: [f64; 6] = <[f64; 6]>::u();
        let mut g_7224: f64 = f64::NAN;
        let mut sum_7225: f64 = f64::NAN;
        let mut c1_7227: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7228: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7229: Arr<f64> = <Arr<f64>>::u();
        let mut hs_7230: Arr<f64> = <Arr<f64>>::u();
        let mut ny_7231: f64 = f64::NAN;
        let mut L_7232: f64 = f64::NAN;
        let mut f_7233: f64 = f64::NAN;
        let mut i_2_9844: i64 = 0;
        let mut i_3_9845: i64 = 0;
        let mut i_4_9846: i64 = 0;
        let mut i_5_9847: i64 = 0;
        let mut i_6_9848: i64 = 0;
        let mut q_3_9850: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9854: i64 = 0;
        let mut y_2_9856: i64 = 0;
        let mut j_3_9859: i64 = 0;
        I_7214 = S_7213.I_.get();
        n_7217 = 170;
        A_7222 = S_7213.dp_.get();
        to_7223 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        if (S_7213.d[1].get() > 2.6) {
            if (S_7213.d[0].get() == 5.0) {
                to_7223[0] = 0.4;;
            }
            if (S_7213.d[0].get() == 6.0) {
                to_7223[1] = 0.95;;
            }
            if (S_7213.d[0].get() == 7.0) {
                to_7223[2] = 0.36;;
            }
            if (S_7213.d[0].get() == 8.0) {
                to_7223[3] = 0.42;;
            }
            if (S_7213.d[0].get() == 9.0) {
                to_7223[4] = 0.4;;
            }
            if (S_7213.d[0].get() == 11.0) {
                to_7223[5] = 0.7;;
            }
        }
        i_7215 = 0;;
        'l1: while (i_7215 < 6) {
            I_7214.set(i_7215, (if (vg(&to_7223, i_7215) > I_7214.get(i_7215)) { m::min(vg(&to_7223, i_7215), (I_7214.get(i_7215) + (k_7212.dt_.get() * (0.012 + (I_7214.get(i_7215) * 0.45))))) } else { m::max(vg(&to_7223, i_7215), (I_7214.get(i_7215) - (k_7212.dt_.get() * (0.02 + (I_7214.get(i_7215) * 0.4))))) }));;
            i_7215 = i_7215 + 1;
        }
        sum_7225 = m::min(1.0, (((((I_7214.get(0) + I_7214.get(1)) + I_7214.get(2)) + I_7214.get(3)) + I_7214.get(4)) + I_7214.get(5)));
        if !A_7222.clone().some() {
            A_7222 = {  let t0 = Arr::<R<S22>>::of(vec![]); S_7213.dp_.set(t0.clone()); t0 };;
            i_2_9844 = 0;;
            'l2: while (i_2_9844 < n_7217) {
                let _ = A_7222.push(R::new(S22 { k_: Cell::new(-1.0), w_: Cell::new(0.0), f_: Cell::new((if ((i_2_9844 % 3) != 0) { 1.0 } else { 0.7 })), y_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), l_: Cell::new(f64::NAN), n_: Cell::new(f64::NAN), x_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), vy_: Cell::new(f64::NAN), st_: Cell::new(false) }));
                i_2_9844 = i_2_9844 + 1;
            }
            S_7213.sp_.set(Arr::<Arr<f64>>::of(vec![]));;
            if (S_7213.d[1].get() > 90.0) {
                i_3_9845 = 0;;
                'l3: while (i_3_9845 < 6) {
                    I_7214.set(i_3_9845, vg(&to_7223, i_3_9845));;
                    i_3_9845 = i_3_9845 + 1;
                }
                i_4_9846 = 0;;
                'l4: while (i_4_9846 < n_7217) {
                    self.f_pick_1013(&A_7222.get(i_4_9846), 1.0, &I_7214);
                    i_4_9846 = i_4_9846 + 1;
                }
            }
        }
        c1_7227 = self.f_nq_750(&k_7212, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7228 = self.f_nq_750(&k_7212, &Arr::of(vec![180.0, 204.0, 236.0]));
        cs_7229 = k_7212.wt_.get();
        hs_7230 = self.f_mix_615(&k_7212.wt_.get(), &self.f_nq_750(&k_7212, &Arr::of(vec![92.0, 132.0, 204.0])), 0.55);
        if (k_7212.dw_.get() < 1.0) {
            c1_7227 = self.f_mix_615(&c1_7227, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7212.dw_.get())));;
        }
        i_5_9847 = 0;;
        'l5: while (i_5_9847 < n_7217) {
            'c5: {
                q_7216 = A_7222.get(i_5_9847);;
                if (q_7216.k_.get() < 0.0) {
                    {  let t1 = q_7216.w_.get(); let t2 = (t1 - k_7212.dt_.get()); q_7216.w_.set(t2);  };
                    if ((q_7216.w_.get() < 0.0) && (sum_7225 > 0.004)) {
                        self.f_pick_1013(&q_7216, f64::NAN, &I_7214);
                    }
                    break 'c5;
                }
                if tr(q_7216.b_.get()) {
                    {  let t3 = q_7216.vy_.get(); let t4 = (t3 + (95.0 * k_7212.dt_.get())); q_7216.vy_.set(t4);  };
                    {  let t5 = q_7216.y_.get(); let t6 = (t5 + (q_7216.vy_.get() * k_7212.dt_.get())); q_7216.y_.set(t6);  };
                    {  let t7 = q_7216.x_.get(); let t8 = (t7 + (q_7216.s_.get() * k_7212.dt_.get())); q_7216.x_.set(t8);  };
                    g_7224 = (if q_7216.st_.get() { self.g_ST_6483.atf(m::min(8.0, q_7216.n_.get()))[0] } else { q_7216.l_.get() });;
                    if (q_7216.y_.get() > g_7224) {
                        q_7216.y_.set(g_7224);;
                        {  let t9 = q_7216.b_.get(); let n_ = t9 + 1.0; q_7216.b_.set(n_);  };
                        if (q_7216.st_.get() && ({  let t10 = q_7216.n_.get(); let n_ = t10 + 1.0; q_7216.n_.set(n_); n_ } > 8.0)) {
                            q_7216.st_.set(false);;
                        }
                        q_7216.vy_.set((if q_7216.st_.get() { -19.0 } else { (-14.0 / m::min(3.0, q_7216.b_.get())) }));;
                        if (q_7216.b_.get() > ((if (q_7216.n_.get() > 0.0) { 9 } else { 3 }) as f64)) {
                            q_7216.k_.set(-1.0);;
                            break 'c5;
                        }
                    }
                    self.f_rect_617_1(q_7216.x_.get(), (q_7216.y_.get() - 1.0), 2, 2, &cs_7229, f64::NAN);
                    self.f_hl_618_0(q_7216.x_.get(), q_7216.y_.get(), 2, &hs_7230, f64::NAN);
                    break 'c5;
                }
                {  let t11 = q_7216.y_.get(); let t12 = (t11 + (q_7216.v_.get() * k_7212.dt_.get())); q_7216.y_.set(t12);  };
                sl_7218 = q_7216.s_.get();;
                {  let t13 = q_7216.x_.get(); let t14 = (t13 + ((q_7216.v_.get() * sl_7218) * k_7212.dt_.get())); q_7216.x_.set(t14);  };
                if (q_7216.y_.get() >= q_7216.l_.get()) {
                    if (q_7216.k_.get() == 2.0) {
                        if self.f_wet_1010(q_7216.x_.get(), q_7216.l_.get()) {
                            let _ = S_7213.sp_.r().push(Arr::<f64>::of(vec![q_7216.x_.get(), q_7216.l_.get(), 0.0, 0.0]));
                            self.f_pick_1013(&q_7216, f64::NAN, &I_7214);
                            if (q_7216.k_.get() >= 0.0) {
                                q_7216.y_.set((-2.0 - (self.rng.next() * 20.0)));;
                            }
                            break 'c5;
                        }
                        q_7216.st_.set((q_7216.n_.get() >= 0.0));;
                        q_7216.b_.set(1.0);;
                        q_7216.y_.set(q_7216.l_.get());;
                        q_7216.vy_.set((-20.0 - (self.rng.next() * 12.0)));;
                        q_7216.s_.set((if q_7216.st_.get() { (1.5 + (self.rng.next() * 3.0)) } else { ((self.rng.next() * 24.0) - 12.0) }));;
                        break 'c5;
                    }
                    if (((q_7216.k_.get() != 4.0) && (S_7213.sp_.r().len() < 46)) && !((q_7216.k_.get() == 5.0) && self.f_wet_1010(q_7216.x_.get(), q_7216.l_.get()))) {
                        let _ = S_7213.sp_.r().push(Arr::<f64>::of(vec![q_7216.x_.get(), q_7216.l_.get(), 0.0, q_7216.k_.get()]));
                    }
                    self.f_pick_1013(&q_7216, f64::NAN, &I_7214);
                    if (q_7216.k_.get() >= 0.0) {
                        ny_7231 = (-2.0 - (self.rng.next() * 20.0));
                        {  let t15 = q_7216.x_.get(); let t16 = (t15 - ((q_7216.s_.get() * (q_7216.y_.get() - ny_7231)) * 0.0)); q_7216.x_.set(t16);  };
                        q_7216.x_.set((q_7216.x_.get() + (q_7216.s_.get() * (ny_7231 - q_7216.y_.get()))));;
                        q_7216.y_.set(ny_7231);;
                    }
                    break 'c5;
                }
                x_7219 = q_7216.x_.get();;
                y_7220 = q_7216.y_.get();;
                if (q_7216.k_.get() == 4.0) {
                    x_2_9854 = i64f(m::round((x_7219 + (m::sin(((k_7212.t_.get() * 0.9) + q_7216.h_.get())) * 1.8))));;
                    y_2_9856 = i64f(m::round(y_7220));;
                    if (q_7216.f_.get() == 1.0) {
                        self.f_rect_617_0(x_2_9854, y_2_9856, 2, 2, &cs_7229, f64::NAN);
                    } else {
                        self.f_px_616_0(x_2_9854, y_2_9856, &cs_7229, f64::NAN);
                    }
                    break 'c5;
                }
                if (q_7216.k_.get() == 2.0) {
                    self.f_rect_617_1(x_7219, y_7220, 2, 2, &cs_7229, f64::NAN);
                    break 'c5;
                }
                if (q_7216.k_.get() == 3.0) {
                    if ((i32i(i_5_9847) & i32i(1)) != 0) {
                        self.f_px_616_3(x_7219, y_7220, &cs_7229, f64::NAN);
                        self.f_px_616_3((x_7219 + 1.0), y_7220, &cs_7229, f64::NAN);
                        self.f_px_616_3(x_7219, (y_7220 + 1.0), &c2_7228, f64::NAN);
                    } else {
                        j_7221 = 0;;
                        'l6: while (j_7221 < 3) {
                            self.f_px_616_3((x_7219 - ((j_7221 as f64) * sl_7218)), (y_7220 - (j_7221 as f64)), &c2_7228, (0.9 - ((j_7221 as f64) * 0.2)));
                            j_7221 = j_7221 + 1;
                        }
                    }
                    break 'c5;
                }
                L_7232 = (vgf(&([4.0, 9.0, 0.0, 0.0, 0.0, 6.0]), q_7216.k_.get()) - ((if (q_7216.f_.get() < 1.0) { 2 } else { 0 }) as f64));
                j_3_9859 = 0;;
                'l7: while ((j_3_9859 as f64) < L_7232) {
                    self.f_px_616_3((x_7219 - ((j_3_9859 as f64) * sl_7218)), (y_7220 - (j_3_9859 as f64)), &(if ((j_3_9859 < 2) && (q_7216.f_.get() == 1.0)) { c1_7227.clone() } else { c2_7228.clone() }), ((if (q_7216.f_.get() < 1.0) { 0.55 } else { 0.9 }) * (1.0 - (((j_3_9859 as f64) / L_7232) * 0.6))));
                    j_3_9859 = j_3_9859 + 1;
                }
            }
            i_5_9847 = i_5_9847 + 1;
        }
        i_6_9848 = (S_7213.sp_.r().len() - 1);;
        'l8: while (i_6_9848 >= 0) {
            'c8: {
                q_3_9850 = S_7213.sp_.r().get(i_6_9848);;
                {  let t17 = q_3_9850.get(2); let t18 = (t17 + (k_7212.dt_.get() * 3.6)); q_3_9850.set(2, t18);  };
                if (q_3_9850.get(2) > 1.0) {
                    let _ = S_7213.sp_.r().splice((i_6_9848 as f64), 1.0, vec![]);
                    break 'c8;
                }
                f_7233 = q_3_9850.get(2);
                if self.f_wet_1010(q_3_9850.get(0), q_3_9850.get(1)) {
                    self.f_hl_618_0(((q_3_9850.get(0) - 1.0) - (f_7233 * 2.0)), q_3_9850.get(1), 2, &c1_7227, (0.7 * (1.0 - f_7233)));
                    self.f_hl_618_0((q_3_9850.get(0) + (f_7233 * 2.0)), q_3_9850.get(1), 2, &c1_7227, (0.7 * (1.0 - f_7233)));
                } else {
                    self.f_px_616_3(((q_3_9850.get(0) - 1.0) - (f_7233 * 2.0)), ((q_3_9850.get(1) - 1.0) - f_7233), &c1_7227, (0.75 * (1.0 - f_7233)));
                    self.f_px_616_3(((q_3_9850.get(0) + 1.0) + (f_7233 * 2.0)), ((q_3_9850.get(1) - 1.0) - f_7233), &c1_7227, (0.75 * (1.0 - f_7233)));
                }
            }
            i_6_9848 = i_6_9848 - 1;
        }
    }

    fn f_anon_1029(&self, c_7359: &R<S9>, o_7360: &R<S0>) {
        let mut k_7361: R<S12> = <R<S12>>::u();
        let mut t_7362: f64 = f64::NAN;
        let mut S_7363: R<S8> = <R<S8>>::u();
        let mut y_7364: i64 = 0;
        let mut i_7365: i64 = 0;
        let mut q_7366: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut v_7367: f64 = f64::NAN;
        let mut on_7368: f64 = f64::NAN;
        let mut fresh_7369: i64 = 0;
        let mut w_7370: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7371: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7372: f64 = f64::NAN;
        let mut gq_7373: Arr<f64> = <Arr<f64>>::u();
        let mut am_7374: i64 = 0;
        let mut sf_7375: R<S14> = <R<S14>>::u();
        let mut fq_7376: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9921: i64 = 0;
        let mut v_2_9923: f64 = f64::NAN;
        k_7361 = self.f_wk_88(&c_7359, &o_7360);
        t_7362 = k_7361.t_.get();
        S_7363 = c_7359.st_.r().ss10_.get();
        on_7368 = (if (o_7360.page_.get().some() && !((self.g_IX_6461.dg(o_7360.page_.get())).is_nan())) { self.g_IX_6461.dg(o_7360.page_.get()) } else { ((if k_7361.storm_.get() { 11 } else { (if k_7361.snow_.get() { 9 } else { (if k_7361.rain_.get() { 5 } else { (if k_7361.cloudy_.get() { 3 } else { (if (o_7360.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7369 = (!S_7363.clone().some() as i64);
        k_7361.fl_.set(0.0);;
        self.f_town_955();
        if !S_7363.clone().some() {
            S_7363 = self.f_start_1022(&k_7361, &c_7359, on_7368);;
        }
        S_7363.d[39].set((fresh_7369 as f64));;
        self.f_advance_1023(&k_7361, &S_7363, on_7368);
        w_7370 = S_7363.w_.get();;
        Q_7371 = self.f_colours_1021(&k_7361, &w_7370);
        {  let t0 = {  let t1 = 1e-9; k_7361.k2_.set(t1); t1 }; k_7361.k1_.set(t0); };
        i_7365 = 0;;
        'l1: while (i_7365 < 12) {
            {  let t2 = k_7361.k1_.get(); let t3 = (t2 + ((w_7370.get(i_7365) * self.g_SUN9_6549.get(i_7365)) * k_7361.uW_.get())); k_7361.k1_.set(t3);  };
            {  let t4 = k_7361.k2_.get(); let t5 = (t4 + ((w_7370.get(i_7365) * self.g_MOO9_6550.get(i_7365)) * k_7361.nW_.get())); k_7361.k2_.set(t5);  };
            i_7365 = i_7365 + 1;
        }
        {  let t6 = self.f_mix_615(&Arr::of(vec![255.0, 212.0, 136.0]), &Q_7371.get(6), 0.4); k_7361.gold_.set(t6); };
        {  let t7 = self.f_mix_615(&self.f_mix_615(&Q_7371.get(13), &Q_7371.get(3), 0.4), &Arr::of(vec![28.0, 32.0, 56.0]), 0.15); k_7361.A1_.set(t7); };
        {  let t8 = self.f_mix_615(&self.f_mix_615(&Q_7371.get(11), &Q_7371.get(5), 0.4), &Arr::of(vec![76.0, 100.0, 176.0]), 0.4); k_7361.A2_.set(t8); };
        k_7361.b1_.set(1.04);;
        k_7361.b2_.set((0.76 + (0.1 * w_7370.get(9))));;
        k_7361.wl_.set(0.0);;
        k_7361.tc_.set(<NMap<Arr<f64>>>::of());;
        {  let t9 = self.f_T3_624(&k_7361, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7361.wt_.set(t9); };
        {  let t10 = self.f_T3_624(&k_7361, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 232.0, 224.0]), &Arr::of(vec![212.0, 228.0, 255.0])); k_7361.sc_.set(t10); };
        {  let t11 = self.f_mix_615(&k_7361.sc_.get(), &Q_7371.get(12), 0.25); k_7361.sc_.set(t11); };
        k_7361.hz_.set(Q_7371.get(2));;
        k_7361.sq_.set(Q_7371.get(7));;
        {  let t12 = self.f_mix_615(&Q_7371.get(10), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * k_7361.dw_.get())); k_7361.foam_.set(t12); };
        {  let t13 = self.f_mix_615(&Q_7371.get(13), &Arr::of(vec![64.0, 76.0, 116.0]), ((0.5 * k_7361.dw_.get()) + 0.3)); k_7361.shq_.set(t13); };
        k_7361.Q_.set(Arr::<R<S13>>::of(vec![]));;
        self.f_cfield_949(&S_7363, &k_7361);
        {  let t14 = S_7363.d[16].get(); let t15 = (t14 - k_7361.dt_.get()); S_7363.d[16].set(t15);  };
        if ((S_7363.d[16].get() < 0.0) && ((on_7368 == 11.0) && (w_7370.get(11) > 0.8))) {
            S_7363.d[17].set(1.0);;
            S_7363.d[16].set((5.6 + (self.rng.next() * 3.0)));;
            S_7363.d[18].set((if (on_7368 == 10.0) { (74.0 + (self.rng.next() * 24.0)) } else { (70.0 + (self.rng.next() * 40.0)) }));;
            S_7363.d[19].set((if (on_7368 == 10.0) { (14.0 + (self.rng.next() * 11.0)) } else { (6.0 + (self.rng.next() * 12.0)) }));;
        }
        S_7363.d[17].set(m::max(0.0, (S_7363.d[17].get() - (k_7361.dt_.get() * 0.62))));;
        lf_7372 = (m::sq(m::sin((S_7363.d[17].get() * 3.141592653589793))) * (w_7370.get(11) * 0.7));
        gq_7373 = self.f_mix_615(&Arr::of(vec![255.0, 240.0, 200.0]), &Arr::of(vec![244.0, 220.0, 255.0]), k_7361.nW_.get());
        am_7374 = 0;
        sf_7375 = { let t16 = S_7363.sfr_.get(); if t16.some() { t16 } else { {  let t17 = self.f_make_595(&R::new(S23 { id_: Cell::new(Sym(144)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(31.0), top_: Cell::new(1.0), base_: Cell::new(23.0), ground_: Cell::new(30.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([62.0, 122.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(145)) })); S_7363.sfr_.set(t17.clone()); t17 } } };
        let _ = self.f_step_599(&sf_7375, w_7370.get(10), k_7361.t_.get());
        if (sf_7375.flash_.get() > lf_7372) {
            lf_7372 = sf_7375.flash_.get();;
            S_7363.d[18].set(sf_7375.fx_.get());;
        }
        if ((on_7368 == 5.0) || (on_7368 == 6.0)) {
            S_7363.d[15].set(m::min(10.0, (S_7363.d[15].get() + k_7361.dt_.get())));;
            S_7363.d[12].set(-1.0);;
        } else {
            if ((on_7368 > 1.0) || (k_7361.nW_.get() > 0.05)) {
                S_7363.d[15].set(0.0);;
                S_7363.d[12].set(-1.0);;
            } else {
                if (S_7363.d[15].get() >= 9.0) {
                    S_7363.d[12].set(0.0);;
                    S_7363.d[14].set((65.0 + (self.rng.next() * 20.0)));;
                }
                S_7363.d[15].set(0.0);;
            }
        }
        if (S_7363.d[12].get() >= 0.0) {
            {  let t18 = S_7363.d[12].get(); let t19 = (t18 + k_7361.dt_.get()); S_7363.d[12].set(t19);  };
            if (S_7363.d[12].get() > (S_7363.d[14].get() + 9.0)) {
                S_7363.d[12].set(-1.0);;
            }
        }
        {  let t20 = self.f_clamp_2_0((S_7363.d[13].get() + (k_7361.dt_.get() * (if (S_7363.d[12].get() > 4.0) { 0.17 } else { (if (on_7368 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0, 1); S_7363.d[13].set(t20); };
        {  let t21 = S_7363.d[36].get(); let n_ = t21 + 1.0; S_7363.d[36].set(n_);  };
        if ((fresh_7369 != 0) || ((i32f(S_7363.d[36].get()) & i32i(1)) != 0)) {
            self.f_heavens_1014(&k_7361, &S_7363, &Q_7371, lf_7372, &gq_7373, am_7374);
            self.f_keep_953(&S_7363.kb_.get(), 0, 0, 128, 31, f64::NAN);
        } else {
            self.f_keep_953(&S_7363.kb_.get(), 0, 0, 128, 31, 1.0);
        }
        {  let t22 = S_7363.d[9].get(); let t23 = (t22 + (k_7361.dt_.get() * ((0.05 + (0.07 * k_7361.wf_.get())) + (0.02 * S_7363.d[7].get())))); S_7363.d[9].set(t23);  };
        if ((fresh_7369 != 0) || !((i32f(S_7363.d[36].get()) & i32i(1)) != 0)) {
            self.f_sea_997(&k_7361, &S_7363, &Q_7371);
            self.f_keep_953(&S_7363.sb_.get(), 50, 30, (128 - 50), 26, f64::NAN);
        } else {
            self.f_keep_953(&S_7363.sb_.get(), 50, 30, (128 - 50), 26, 1.0);
        }
        if ((w_7370.get(10) > 0.05) && (lf_7372 > 0.02)) {
            y_7364 = 31;;
            'l2: while (y_7364 < 44) {
                self.f_hl_618_2(((S_7363.d[18].get() - 5.0) + (i64f(m::round((m::sin(((y_7364 as f64) * 2.1)) * 2.0))) as f64)), y_7364, 10, &gq_7373, ((lf_7372 * 0.4) * (1.0 - (((y_7364 - 31) as f64) / 14.0))));
                y_7364 = y_7364 + 1;
            }
        }
        self.f_boats_984(&k_7361, &S_7363, 0);
        self.f_ferry_988(&k_7361, &S_7363);
        self.f_boats_984(&k_7361, &S_7363, 1);
        self.f_shades_959(&k_7361, &S_7363, &Q_7371, lf_7372, &gq_7373);
        fq_7376 = self.f_mix_615(&Q_7371.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.1 * k_7361.dw_.get()));
        self.f_smoke_1005(&k_7361, &S_7363);
        if (w_7370.get(4) > 0.02) {
            self.f_fog_954(&k_7361, &fq_7376, w_7370.get(4), 1, 50, 128, 24, 56, 3);
        }
        self.f_ship_993(&k_7361, &S_7363, w_7370.get(4));
        self.f_mole_990(&k_7361, &S_7363);
        if (w_7370.get(4) > 0.02) {
            self.f_fog_954(&k_7361, &fq_7376, (w_7370.get(4) * 0.5), 1, 74, 128, 24, 56, 5);
        }
        self.f_boats_984(&k_7361, &S_7363, 2);
        if (S_7363.d[7].get() > 1.31) {
            self.f_molewave_1030(&k_7361, &S_7363, &Q_7371);
        }
        self.f_breaker_1006(&k_7361, &S_7363, &Q_7371);
        self.f_moored_989(&k_7361, &S_7363);
        self.f_lay_960(&self.g_TT_6488.get(), &k_7361.L_.get(), (S_7363.d[5].get() * 1.35), &k_7361.sc_.get());
        v_7367 = (((((w_7370.get(0) + (w_7370.get(1) * 0.8)) + (w_7370.get(2) * 0.7)) + (w_7370.get(7) * 0.6)) + (w_7370.get(9) * 0.35)) + (w_7370.get(10) * 0.3));;
        if (v_7367 > 0.03) {
            self.f_nets_961(&k_7361, &self.f_C_1(&(if (k_7361.dw_.get() > 0.0) { self.f_mix_615(&Arr::of(vec![255.0, 255.0, 255.0]), &k_7361.gold_.get(), (k_7361.uW_.get() * 0.8)) } else { self.f_mix_615(&k_7361.gold_.get(), &Arr::of(vec![224.0, 236.0, 255.0]), k_7361.nW_.get()) })), ((v_7367 * (((0.75 * k_7361.dw_.get()) + (0.6 * k_7361.uW_.get())) + (0.34 * k_7361.nW_.get()))) * (1.0 + (S_7363.d[24].get() * 0.2))), (1.0 + (w_7370.get(2) * 0.6)));
        }
        self.f_dome_963(&k_7361, &S_7363, lf_7372, &gq_7373);
        self.f_slab_964(&k_7361, &S_7363);
        self.f_bell_965(&k_7361, &S_7363);
        self.f_windows_967(&k_7361, &S_7363);
        self.f_sheet_1009(&k_7361, &S_7363, &Q_7371);
        self.f_puddles_1018(&k_7361, &S_7363, &Q_7371);
        self.f_quay_991(&k_7361, &S_7363);
        self.f_cascade_1002(&k_7361, &S_7363, &Q_7371);
        self.f_pots_977(&k_7361, &S_7363);
        self.f_bloom_976(&k_7361, &S_7363);
        self.f_spouts_1003(&k_7361, &S_7363, &Q_7371);
        self.f_eaves_1004(&k_7361, &S_7363, &Q_7371);
        self.f_lamps_979(&k_7361, &S_7363);
        v_2_9923 = (w_7370.get(1) * (1.0 - (0.5 * k_7361.nW_.get())));;
        if (v_2_9923 > 0.03) {
            self.f_passing_1020(&k_7361, &S_7363, &self.f_mix_615(&Q_7371.get(3), &Q_7371.get(13), 0.5), v_2_9923);
        }
        if (w_7370.get(4) > 0.02) {
            self.f_fog_954(&k_7361, &fq_7376, w_7370.get(4), 2, 34, 128, 38, 64, 11);
            self.f_fog_954(&k_7361, &fq_7376, w_7370.get(4), 3, 0, 128, 50, 64, 23);
        }
        q_7366 = k_7361.Q_.get();;
        k_7361.Q_.set(<Arr<R<S13>>>::u());;
        i_2_9921 = 0;;
        'l3: while (i_2_9921 < q_7366.len()) {
            self.f_halo_952(q_7366.at(i_2_9921)._0_.get(), q_7366.at(i_2_9921)._1_.get(), q_7366.at(i_2_9921)._2_.get(), &q_7366.at(i_2_9921)._3_.get(), q_7366.at(i_2_9921)._4_.get());
            i_2_9921 = i_2_9921 + 1;
        }
        self.f_petals_1016(&k_7361, &S_7363);
        self.f_gulls_1017(&k_7361, &S_7363);
        self.f_fall_1012(&k_7361, &S_7363);
    }

    fn f___frame_1032(&self, op_7386: f64, t_7387: f64, dt_7388: f64, tod_7389: Sym, wx_7390: Sym, wind_7391: f64, page_7392: Sym, haze_7393: f64, lights_7394: bool, k_7395: f64, tt_7396: f64, p_7397: f64) {
        let mut o_7398: R<S0> = <R<S0>>::u();
        let mut a_7399: R<S1> = <R<S1>>::u();
        let mut q_7400: R<S2> = <R<S2>>::u();
        let mut q_2_9924: R<S2> = <R<S2>>::u();
        let mut q_4_9926: R<S2> = <R<S2>>::u();
        let mut a_2_9927: R<S1> = <R<S1>>::u();
        let mut a_3_9928: R<S1> = <R<S1>>::u();
        let mut a_4_9929: R<S1> = <R<S1>>::u();
        if (op_7386 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), ss10_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7398 = R::new(S0 { tod_: Cell::new(tod_7389), wx_: Cell::new(wx_7390), wind_: Cell::new(wind_7391), haze_: Cell::new(haze_7393), lights_: Cell::new(lights_7394), future_: Cell::new(wx_7390), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7392) });
        self.g___c_308.t_.set(t_7387);;
        self.g___c_308.dt_.set(dt_7388);;
        if (op_7386 == 1.0) {
            q_7400 = self.f_evCtx_154(&o_7398, &self.g___c_308);;
            a_7399 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7395)), t0_: Cell::new(t_7387), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7396), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7399.clone());;
            if (a_7399.d_.r().start_.get()).some() {
                self.call0((a_7399.d_.r().start_.get()), &a_7399.clone(), &q_7400.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7399.skip_.get());;
            self.g___dur_311.set(a_7399.dur_.get());;
            if a_7399.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7386 == 2.0) {
            a_2_9927 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9927.clone().some() {
                a_2_9927.tt_.set(tt_7396);;
                a_2_9927.p_.set(p_7397);;
                if (a_2_9927.d_.r().draw_.get()).some() {
                    q_2_9924 = self.f_evCtx_154(&o_7398, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9927.d_.r().draw_.get()), &a_2_9927.clone(), &q_2_9924.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7386 == 3.0) {
            a_3_9928 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9928.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9928.d_.r().end_.get()).some() {
                    q_4_9926 = self.f_evCtx_154(&o_7398, &self.g___c_308);;
                    self.call2((a_3_9928.d_.r().end_.get()), &a_3_9928.clone(), &q_4_9926.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9929 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9929.clone().some() {
            a_4_9929.tt_.set(tt_7396);;
            a_4_9929.p_.set(p_7397);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1029(&self.g___c_308, &o_7398);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_sil_149(&self, q_1384: &R<S2>) -> Arr<f64> {
        return (if q_1384.day_.get() { Arr::of(vec![42.0, 53.0, 80.0]) } else { (if q_1384.dusk_.get() { Arr::of(vec![58.0, 42.0, 88.0]) } else { Arr::of(vec![28.0, 36.0, 72.0]) }) });
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7832: i64 = 0;
        let mut y_2_7833: i64 = 0;
        x_2_7832 = x_1316;;
        y_2_7833 = y_1317;;
        if ((((x_2_7832 < 0) || (y_2_7833 < 0)) || (x_2_7832 >= 128)) || (y_2_7833 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7833 * 128) + x_2_7832)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7832, y_2_7833, &col_1318, a_1319);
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

    fn f_anon_1028(&self, e_7352: &R<S1>, q_7353: &R<S2>) {
        let mut i_7354: i64 = 0;
        let mut X_7355: i64 = 0;
        let mut Y_7356: i64 = 0;
        let mut d_7357: i64 = 0;
        let mut sc_7358: Arr<f64> = <Arr<f64>>::u();
        i_7354 = (-3);
        'l1: while (i_7354 <= 3) {
            X_7355 = i64f(m::round(((136.0 - (e_7352.p_.get() * 72.0)) + ((i_7354.abs() * 4) as f64))));
            Y_7356 = i64f(m::round(((21.0 + ((i_7354 as f64) * 1.6)) - (e_7352.p_.get() * 3.0))));
            d_7357 = (if (m::sin(((e_7352.tt_.get() * 5.0) + (i_7354 as f64))) > 0.0) { (-1) } else { 1 });
            sc_7358 = self.f_sil_149(&q_7353);
            self.f_er_142((X_7355 - 1), Y_7356, 2, 1, &sc_7358, 0.8);
            self.f_ep_141((X_7355 - 2), (Y_7356 + d_7357), &sc_7358, 0.8);
            self.f_ep_141((X_7355 + 1), (Y_7356 + d_7357), &sc_7358, 0.8);
            i_7354 = i_7354 + 1;
        }
    }

    fn f_anon_1026(&self, e_7341: &R<S1>, q_7342: &R<S2>) {
        let mut n_7343: i64 = 0;
        let mut p_7344: f64 = f64::NAN;
        let mut h_7345: f64 = f64::NAN;
        let mut x_7346: f64 = f64::NAN;
        let mut y_7347: f64 = f64::NAN;
        let mut i_7348: i64 = 0;
        let mut sl_7349: f64 = f64::NAN;
        let mut w_7350: Arr<f64> = <Arr<f64>>::u();
        n_7343 = 0;
        'l1: while (n_7343 < 2) {
            'c1: {
                p_7344 = (((e_7341.p_.get() * 1.25) - ((n_7343 as f64) * 0.14)) * 2.0);
                h_7345 = (p_7344 - (i64f(m::floor(p_7344)) as f64));
                if ((p_7344 < 0.0) || (p_7344 > 2.0)) {
                    break 'c1;
                }
                x_7346 = (79.0 + ((p_7344 + ((n_7343 as f64) * 0.1)) * 8.0));
                y_7347 = (((41 + (n_7343 * 2)) as f64) - (m::sin((h_7345 * 3.141592653589793)) * 6.0));
                sl_7349 = m::cos((h_7345 * 3.141592653589793));
                w_7350 = (if q_7342.night_.get() { Arr::of(vec![154.0, 168.0, 236.0]) } else { (if q_7342.dusk_.get() { Arr::of(vec![84.0, 72.0, 140.0]) } else { Arr::of(vec![42.0, 90.0, 156.0]) }) });
                if ((h_7345 < 0.1) || (h_7345 > 0.9)) {
                    self.f_er_142((i64f(m::round(x_7346)) - 2), (41 + (n_7343 * 2)), 5, 1, &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
                    break 'c1;
                }
                i_7348 = (-4);;
                'l2: while (i_7348 <= 4) {
                    self.f_er_142(i64f(m::round((x_7346 + (i_7348 as f64)))), i64f(m::round(((y_7347 - (((i_7348 as f64) * sl_7349) * 0.8)) + (((i_7348 * i_7348) as f64) * 0.12)))), 1, (if (i_7348.abs() > 2) { 1 } else { 2 }), &w_7350, f64::NAN);
                    i_7348 = i_7348 + 1;
                }
                self.f_ep_141((i64f(m::round(x_7346)) - 1), (i64f(m::round(y_7347)) - 1), &w_7350, f64::NAN);
            }
            n_7343 = n_7343 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1028 => { self.f_anon_1028(a0_, a1_); },
            1026 => { self.f_anon_1026(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
