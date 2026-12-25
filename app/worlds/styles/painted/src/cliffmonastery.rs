// Converted from the JS world "cliffmonastery" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("cliffmonastery.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("cranes", 520.0, 20.0).ok(|q| (!q.storm && !q.rain)),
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
    b_: JC<Arr<[f64; 3]>>,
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
    /// on td ct el cov fw wet9 wn smk drp stn fg fd fl9 lpl lpv plm lamp sl9 ice shut wp px dsea lt lnx li lx ly wet bt bw hold fr live wa fp rp flow ba bp av aw sq sr si sw
    d: [Cell<f64>; 47],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    I_: JC<Ta<f64>>,
    dp_: JC<Arr<R<S19>>>,
    sp_: JC<Arr<Arr<f64>>>,
    cx_: JC<Ta<f64>>,
    fnb_: JC<Ta<f32>>,
    fnl_: JC<Ta<f32>>,
    bare_: JC<Ta<f64>>,
    lump_: JC<Arr<Arr<f64>>>,
    sfr_: JC<R<S20>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), I_: Ld::ld(r), dp_: Ld::ld(r), sp_: Ld::ld(r), cx_: Ld::ld(r), fnb_: Ld::ld(r), fnl_: Ld::ld(r), bare_: Ld::ld(r), lump_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 47] = [Sym(182), Sym(183), Sym(184), Sym(185), Sym(137), Sym(138), Sym(139), Sym(140), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(186), Sym(187), Sym(148), Sym(149), Sym(150), Sym(151), Sym(141), Sym(147), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 182 => Some(0), 183 => Some(1), 184 => Some(2), 185 => Some(3), 137 => Some(4), 138 => Some(5), 139 => Some(6), 140 => Some(7), 142 => Some(8), 143 => Some(9), 144 => Some(10), 145 => Some(11), 146 => Some(12), 186 => Some(13), 187 => Some(14), 148 => Some(15), 149 => Some(16), 150 => Some(17), 151 => Some(18), 141 => Some(19), 147 => Some(20), 188 => Some(21), 189 => Some(22), 190 => Some(23), 191 => Some(24), 192 => Some(25), 193 => Some(26), 194 => Some(27), 195 => Some(28), 196 => Some(29), 197 => Some(30), 198 => Some(31), 199 => Some(32), 200 => Some(33), 201 => Some(34), 202 => Some(35), 203 => Some(36), 204 => Some(37), 205 => Some(38), 206 => Some(39), 207 => Some(40), 208 => Some(41), 209 => Some(42), 210 => Some(43), 211 => Some(44), 212 => Some(45), 213 => Some(46), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S24>>,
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
    clr_: Cell<f64>,
    shade_: Cell<f64>,
    sheen_: Cell<f64>,
    sun_: Cell<f64>,
    moon_: Cell<f64>,
    tc_: JC<NMap<Arr<f64>>>,
    wl_: Cell<f64>,
    G_: JC<Arr<R<S16>>>,
    M_: JC<Arr<f64>>,
    A_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sc2_: JC<Arr<f64>>,
    shq_: JC<Arr<f64>>,
    gq_: JC<Arr<f64>>,
    glow_: Cell<f64>,
    r1_: JC<Arr<f64>>,
    r2_: JC<Arr<f64>>,
    ashq_: JC<Arr<f64>>,
    icq_: JC<Arr<f64>>,
    goose_: JC<Arr<f64>>,
    lfs_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), clr_: Ld::ld(r), shade_: Ld::ld(r), sheen_: Ld::ld(r), sun_: Ld::ld(r), moon_: Ld::ld(r), tc_: Ld::ld(r), wl_: Ld::ld(r), G_: Ld::ld(r), M_: Ld::ld(r), A_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), sc2_: Ld::ld(r), shq_: Ld::ld(r), gq_: Ld::ld(r), glow_: Ld::ld(r), r1_: Ld::ld(r), r2_: Ld::ld(r), ashq_: Ld::ld(r), icq_: Ld::ld(r), goose_: Ld::ld(r), lfs_: Ld::ld(r) } } }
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
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(214), Sym(215), Sym(216), Sym(217), Sym(133), Sym(218), Sym(219), Sym(220), Sym(135), Sym(221), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 214 => Some(1), 215 => Some(2), 216 => Some(3), 217 => Some(4), 133 => Some(5), 218 => Some(6), 219 => Some(7), 220 => Some(8), 135 => Some(9), 221 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    d_: JC<Ta<f32>>,
    v_: JC<Arr<Ta<f32>>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S19 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<R<S22>>,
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S22 {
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
    en_: JC<Arr<R<S23>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S23 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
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
    g___c_310: R<S9>,
    g___skip_312: Cell<bool>,
    g___dur_313: Cell<f64>,
    g___evd_314: Arr<R<S10>>,
    g_DATA_3700: Arr<R<S4>>,
    g_MAPS_3705: Arr<R<S3>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_IX_6464: R<S17>,
    g_PD_6466: Arr<Arr<[f64; 3]>>,
    g_PU_6467: Arr<Arr<[f64; 3]>>,
    g_PN_6468: Arr<Arr<[f64; 3]>>,
    g_NV_6473: JC<Ta<f32>>,
    g_GT_6478: JC<Ta<u8>>,
    g_GA_6479: JC<Ta<f32>>,
    g_GB_6480: JC<Ta<f32>>,
    g_GN_6481: JC<Ta<f32>>,
    g_GC_6482: JC<Ta<f32>>,
    g_GD_6483: JC<Ta<f32>>,
    g_GR_6484: JC<Ta<f32>>,
    g_MT_6485: JC<Ta<u8>>,
    g_SN_6486: JC<Ta<f32>>,
    g_RF_6487: JC<Ta<u8>>,
    g_RV_6488: JC<Ta<f32>>,
    g_RIM_6489: JC<Ta<u8>>,
    g_TOPS_6490: JC<Arr<Arr<f64>>>,
    g_EDG_6491: Arr<[f64; 2]>,
    g_SPL_6492: Arr<[f64; 2]>,
    g_SPR_6493: Arr<[f64; 2]>,
    g_STR_6495: Arr<[f64; 4]>,
    g_MC_6496: Arr<Arr<f64>>,
    g_RFX_6497: Arr<[f64; 3]>,
    g_PKS_6498: Arr<[f64; 5]>,
    g_CM_6505: Arr<R<S18>>,
    g_LD_6507: Arr<[f64; 3]>,
    g_WARM_6514: [f64; 3],
    g_CDF_6522: Arr<f64>,
    g_SO_6523: Arr<f64>,
    g_DR9_6526: Ta<f64>,
    g_VR9_6527: Ta<f64>,
    g_AR9_6528: Ta<f64>,
    g_PR9_6529: Ta<i16>,
    g_PS9_6530: Ta<i16>,
    g_FR9_6531: Ta<f64>,
    g_RQ_6538: JC<Arr<Arr<f64>>>,
    g_WNS_6542: Arr<[f64; 4]>,
    g_WBS_6545: Arr<[f64; 2]>,
    g_SLP_6552: Arr<[f64; 2]>,
    g_FLL_6557: Arr<[f64; 4]>,
    g_EAV_6559: Arr<[f64; 3]>,
    g_RATE_6568: Arr<f64>,
    g_KIND_6569: Arr<f64>,
    g_SLN_6570: [f64; 6],
    g_VEL_6571: [f64; 6],
    g_LG_6579: JC<Ta<f32>>,
    g_COV_6581: Arr<f64>,
    g_FWS_6582: Arr<f64>,
    g_WET_6583: Arr<f64>,
    g_WIN_6584: Arr<f64>,
    g_LMP_6585: Arr<f64>,
    g_SMK_6586: Arr<f64>,
    g_DRP_6587: Arr<f64>,
    g_ICE_6588: Arr<f64>,
    g_CLR_6589: Arr<f64>,
    g_SHD_6590: Arr<f64>,
    g_FLV_6591: Arr<f64>,
    g_FAM_6592: Arr<f64>,
    g_FDN_6593: Arr<f64>,
    g_LPL_6594: Arr<f64>,
    g_LPV_6595: Arr<f64>,
    g_LAM_6596: Arr<f64>,
    g_SHV_6597: Arr<f64>,
    g_FP_6600: Arr<Arr<f64>>,
    g_FS_6601: Arr<Arr<f64>>,
    g_GLW_6604: Arr<[f64; 4]>,
    g_SKM_6606: JC<Ta<u8>>,
}
impl Core for W {
    const ID: &'static str = "cliffmonastery";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g___skip_312: Ld::ld(r), g___dur_313: Ld::ld(r), g___evd_314: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_IX_6464: Ld::ld(r), g_PD_6466: Ld::ld(r), g_PU_6467: Ld::ld(r), g_PN_6468: Ld::ld(r), g_NV_6473: Ld::ld(r), g_GT_6478: Ld::ld(r), g_GA_6479: Ld::ld(r), g_GB_6480: Ld::ld(r), g_GN_6481: Ld::ld(r), g_GC_6482: Ld::ld(r), g_GD_6483: Ld::ld(r), g_GR_6484: Ld::ld(r), g_MT_6485: Ld::ld(r), g_SN_6486: Ld::ld(r), g_RF_6487: Ld::ld(r), g_RV_6488: Ld::ld(r), g_RIM_6489: Ld::ld(r), g_TOPS_6490: Ld::ld(r), g_EDG_6491: Ld::ld(r), g_SPL_6492: Ld::ld(r), g_SPR_6493: Ld::ld(r), g_STR_6495: Ld::ld(r), g_MC_6496: Ld::ld(r), g_RFX_6497: Ld::ld(r), g_PKS_6498: Ld::ld(r), g_CM_6505: Ld::ld(r), g_LD_6507: Ld::ld(r), g_WARM_6514: Ld::ld(r), g_CDF_6522: Ld::ld(r), g_SO_6523: Ld::ld(r), g_DR9_6526: Ld::ld(r), g_VR9_6527: Ld::ld(r), g_AR9_6528: Ld::ld(r), g_PR9_6529: Ld::ld(r), g_PS9_6530: Ld::ld(r), g_FR9_6531: Ld::ld(r), g_RQ_6538: Ld::ld(r), g_WNS_6542: Ld::ld(r), g_WBS_6545: Ld::ld(r), g_SLP_6552: Ld::ld(r), g_FLL_6557: Ld::ld(r), g_EAV_6559: Ld::ld(r), g_RATE_6568: Ld::ld(r), g_KIND_6569: Ld::ld(r), g_SLN_6570: Ld::ld(r), g_VEL_6571: Ld::ld(r), g_LG_6579: Ld::ld(r), g_COV_6581: Ld::ld(r), g_FWS_6582: Ld::ld(r), g_WET_6583: Ld::ld(r), g_WIN_6584: Ld::ld(r), g_LMP_6585: Ld::ld(r), g_SMK_6586: Ld::ld(r), g_DRP_6587: Ld::ld(r), g_ICE_6588: Ld::ld(r), g_CLR_6589: Ld::ld(r), g_SHD_6590: Ld::ld(r), g_FLV_6591: Ld::ld(r), g_FAM_6592: Ld::ld(r), g_FDN_6593: Ld::ld(r), g_LPL_6594: Ld::ld(r), g_LPV_6595: Ld::ld(r), g_LAM_6596: Ld::ld(r), g_SHV_6597: Ld::ld(r), g_FP_6600: Ld::ld(r), g_FS_6601: Ld::ld(r), g_GLW_6604: Ld::ld(r), g_SKM_6606: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_312.get(), self.g___dur_313.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1028(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_1027(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
    }

    fn f_bit_593(&self, c_3772: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut q_3773: i64 = 0;
        let mut b_3774: i64 = 0;
        let mut r_3775: i64 = 0;
        q_3773 = P_3762.geti(c_3772);
        b_3774 = (i64f(m::floor(((rng_3759.get() as f64) / 2048.0))) * q_3773);
        if (code_3760.get() < (b_3774 as f64)) {
            rng_3759.set(b_3774);;
            P_3762.seti(c_3772, (q_3773 + (i32i((2048 - q_3773)) >> (4 & 31))));;
            r_3775 = 0;;
        } else {
            code_3760.set((code_3760.get() - (b_3774 as f64)));;
            rng_3759.set((rng_3759.get() - b_3774));;
            P_3762.seti(c_3772, (q_3773 - (i32i(q_3773) >> (4 & 31))));;
            r_3775 = 1;;
        }
        'l1: while (rng_3759.get() < 16777216) {
            rng_3759.set((rng_3759.get() * 256));;
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3775;
    }

    fn f_sym_594(&self, c_3776: i64, n_3777: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut m_3778: i64 = 0;
        let mut i_3779: i64 = 0;
        m_3778 = 1;
        i_3779 = 0;;
        'l1: while (i_3779 < n_3777) {
            m_3778 = (i32i(i32i(i32i(m_3778) << (1 & 31))) | i32i(self.f_bit_593((c_3776 + m_3778), &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761)));;
            i_3779 = i_3779 + 1;
        }
        return (m_3778 - i32i(i32i(1) << (n_3777 & 31)));
    }

    fn f_open_592(&self, n_3750: f64) -> R<S3> {
        let mut s_3751: Sym = Sym(0);
        let mut L_3752: NMap<f64> = <NMap<f64>>::u();
        let mut i_3753: i64 = 0;
        let mut x_3754: i64 = 0;
        let mut y_3755: i64 = 0;
        let mut B_3756: Arr<f64> = <Arr<f64>>::u();
        let mut v_3757: i64 = 0;
        let mut k_3758: i64 = 0;
        let rng_3759 = Cell::new(0);
        let code_3760 = Cell::new(f64::NAN);
        let at_3761 = Cell::new(0);
        let mut P_3762: Ta<u16> = <Ta<u16>>::u();
        let mut A_3763: Ta<u8> = <Ta<u8>>::u();
        let mut H_3764: Ta<u8> = <Ta<u8>>::u();
        let mut U_3765: Ta<u8> = <Ta<u8>>::u();
        let mut l_3766: i64 = 0;
        let mut u_3767: i64 = 0;
        let mut p_3768: i64 = 0;
        let mut a_3769: i64 = 0;
        let mut k_2_8503: i64 = 0;
        let mut k_3_8504: i64 = 0;
        let mut k_4_8505: i64 = 0;
        let mut i_2_8506: i64 = 0;
        let mut i_3_8507: i64 = 0;
        let mut i_4_8508: i64 = 0;
        let mut p_2_8513: i64 = 0;
        if self.g_MAPS_3705.getf(n_3750).some() {
            return self.g_MAPS_3705.getf(n_3750);
        }
        s_3751 = self.g_DATA_3700.atf(n_3750).b_.get();
        L_3752 = <NMap<f64>>::of();
        B_3756 = Arr::<f64>::of(vec![]);
        v_3757 = 0;
        k_3758 = 0;
        rng_3759.set(4294967295);
        code_3760.set(0.0);
        at_3761.set(1);
        P_3762 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3763 = Ta::<u8>::new(((148 * 40) as f64));
        H_3764 = Ta::<u8>::new(((148 * 40) as f64));
        U_3765 = Ta::<u8>::new(((148 * 40) as f64));
        i_3753 = 0;;
        'l1: while (i_3753 < 64) {
            L_3752.set((self.st.char_at(self.g_C64_3707, (i_3753 as f64)).0 as f64), (i_3753 as f64));;
            i_3753 = i_3753 + 1;
        }
        i_2_8506 = 0;;
        'l2: while (i_2_8506 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8506 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8506 = i_2_8506 + 1;
        }
        i_3_8507 = 0;;
        'l3: while (i_3_8507 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8507 = i_3_8507 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8508 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8508 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8508 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8508; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8508, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8508, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8503 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8508; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8503) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8504 = (H_3764.geti(i_4_8508) - p_3768);;
                    k_4_8505 = (if (k_3_8504 < (-1)) { 0 } else { (if (k_3_8504 < 0) { 1 } else { (if (k_3_8504 == 0) { 2 } else { (if (k_3_8504 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8513 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8508; let t6 = self.f_sym_594((4096 + (((p_2_8513 * 5) + k_4_8505) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S3 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1424: &R<S0>, c_1425: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1424.clone()), tod_: Cell::new(o_1424.tod_.get()), day_: Cell::new((o_1424.tod_.get() == Sym(130))), dusk_: Cell::new((o_1424.tod_.get() == Sym(131))), night_: Cell::new((o_1424.tod_.get() == Sym(132))), wx_: Cell::new(o_1424.wx_.get()), wind_: Cell::new(o_1424.wind_.get()), haze_: Cell::new(o_1424.haze_.get()), lights_: Cell::new(o_1424.lights_.get()), rain_: Cell::new(((o_1424.wx_.get() == Sym(133)) || (o_1424.wx_.get() == Sym(134)))), snow_: Cell::new((o_1424.wx_.get() == Sym(135))), storm_: Cell::new((o_1424.wx_.get() == Sym(134))), clear_: Cell::new((o_1424.wx_.get() == Sym(136))), t_: Cell::new(c_1425.t_.get()), dt_: Cell::new({ let t0 = c_1425.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1424.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_366: i64, y_367: i64, w_368: i64, h_369: i64) {
        self.g_clip_6.x0_.set((0.max(x_366) as f64));;
        self.g_clip_6.y0_.set((0.max(y_367) as f64));;
        self.g_clip_6.x1_.set((128.min((x_366 + w_368)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_367 + h_369)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_C_1(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
    }

    fn f_lin9_6(&self, v_332: f64) -> f64 {
        let mut v_332 = v_332;
        v_332 = (v_332 / 255.0);;
        return (if (v_332 <= 0.04045) { (v_332 / 12.92) } else { m::pow(((v_332 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_338: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_338 >= 0.0) && (v_338 <= 255.0)) && (v_338 == (i64f(m::floor(v_338)) as f64))) { l_g_LIN9_17.getf(v_338) } else { self.f_lin9_6(v_338) });
    }

    fn f_toLab_11(&self, c_342: &Arr<f64>) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_7357: Arr<f64> = <Arr<f64>>::u();
        c_2_7357 = self.f_C_1(&c_342);;
        r_343 = self.f_lin_9(c_2_7357.get(0));
        g_344 = self.f_lin_9(c_2_7357.get(1));
        b_345 = self.f_lin_9(c_2_7357.get(2));
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_353);
    }

    fn f_dlin_10(&self, v_339: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_340: i64 = 0;
        let mut i_341: i64 = 0;
        a_340 = 0;
        i_341 = 128;;
        'l1: while (i_341 >= 1) {
            if (v_339 >= l_g_DLI9_18.get(((a_340 + i_341) - 1))) {
                a_340 = (a_340 + i_341);;
            }
            i_341 = (i32i(i_341) >> (1 & 31));;
        }
        return a_340;
    }

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> Arr<f64> {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_7358: f64 = f64::NAN;
        let mut m_2_7359: f64 = f64::NAN;
        let mut s_2_7360: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7358 = ((l_350 * l_350) * l_350);;
        m_2_7359 = ((m_351 * m_351) * m_351);;
        s_2_7360 = ((s_352 * s_352) * s_352);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7358) - (3.3077115913 * m_2_7359)) + (0.2309699292 * s_2_7360))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7358) + (2.6097574011 * m_2_7359)) - (0.3413193965 * s_2_7360))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7358) - (0.7034186147 * m_2_7359)) + (1.707614701 * s_2_7360))) as f64)]);
    }

    fn f_mixLab_14(&self, a_354: &Arr<f64>, b_355: &Arr<f64>, t_356: f64) -> Arr<f64> {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(&a_354);
        B_358 = self.f_labOf_13(&b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<Arr<f64>> {
        let mut k_719: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_720: i64 = 0;
        let mut t_721: f64 = f64::NAN;
        k_719 = self.g_SKY_KEYS_85.clone();
        if (el_718 <= k_719.at(0).e_.get()) {
            return k_719.at(0).c_.get();
        }
        if (el_718 >= k_719.at((k_719.len() - 1)).e_.get()) {
            return k_719.at((k_719.len() - 1)).c_.get();
        }
        i_720 = 1;;
        'l1: while (i_720 < k_719.len()) {
            if (el_718 <= k_719.at(i_720).e_.get()) {
                t_721 = ((el_718 - k_719.at((i_720 - 1)).e_.get()) / (k_719.at(i_720).e_.get() - k_719.at((i_720 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_722: f64 = b0_;         return self.f_mixLab_14(&k_719.at((i_720 - 1)).c_.r().getf(n_722), &k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S9>, o_817: &R<S0>) -> R<S12> {
        let mut s_818: R<S7> = <R<S7>>::u();
        let mut T_819: R<S13> = <R<S13>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(134));
        if (s_818.el_.get().is_nan()) {
            s_818.el_.set(T_819.el_.get());;
            s_818.bx_.set(T_819.bx_.get());;
            s_818.by_.set(T_819.by_.get());;
        }
        kk_823 = (1.0 - m::exp(((-dt_820) * 1.3)));
        {  let t4 = s_818.el_.get(); let t5 = (t4 + ((T_819.el_.get() - s_818.el_.get()) * kk_823)); s_818.el_.set(t5);  };
        {  let t6 = s_818.bx_.get(); let t7 = (t6 + ((T_819.bx_.get() - s_818.bx_.get()) * kk_823)); s_818.bx_.set(t7);  };
        {  let t8 = s_818.by_.get(); let t9 = (t8 + ((T_819.by_.get() - s_818.by_.get()) * kk_823)); s_818.by_.set(t9);  };
        {  let t10 = s_818.wind_.get(); let t11 = (t10 + ((o_817.wind_.get() - s_818.wind_.get()) * (1.0 - m::exp(((-dt_820) * 0.8))))); s_818.wind_.set(t11);  };
        wf_824 = (s_818.wind_.get() / 40.0);
        {  let t12 = s_818.dr_.get(); let t13 = (t12 + (dt_820 * (0.9 + (s_818.wind_.get() * 0.35)))); s_818.dr_.set(t13);  };
        {  let t14 = s_818.sw_.get(); let t15 = (t14 + (dt_820 * (0.7 + (wf_824 * 3.0)))); s_818.sw_.set(t15);  };
        if (storm_822 && (self.rng.next() < (dt_820 * 0.45))) {
            s_818.fl_.set(1.0);;
            s_818.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_818.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_818.fl_.set(m::max(0.0, (s_818.fl_.get() - (dt_820 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(133)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S7> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(133)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(135)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(136)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), clr_: Cell::new(f64::NAN), shade_: Cell::new(f64::NAN), sheen_: Cell::new(f64::NAN), sun_: Cell::new(f64::NAN), moon_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), wl_: Cell::new(f64::NAN), G_: JC::new(<Arr<R<S16>>>::u()), M_: JC::new(<Arr<f64>>::u()), A_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sc2_: JC::new(<Arr<f64>>::u()), shq_: JC::new(<Arr<f64>>::u()), gq_: JC::new(<Arr<f64>>::u()), glow_: Cell::new(f64::NAN), r1_: JC::new(<Arr<f64>>::u()), r2_: JC::new(<Arr<f64>>::u()), ashq_: JC::new(<Arr<f64>>::u()), icq_: JC::new(<Arr<f64>>::u()), goose_: JC::new(<Arr<f64>>::u()), lfs_: Cell::new(f64::NAN) }) };
    }

    fn f_hsh_84_0(&self, n_795: f64) -> f64 {
        let mut n_2_7503: f64 = f64::NAN;
        n_2_7503 = (m::sin(((n_795 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7503 - (i64f(m::floor(n_2_7503)) as f64));
    }

    fn f_along_949(&self, E_6631: &Arr<[f64; 2]>, y_6632: i64) -> f64 {
        let mut i_6633: i64 = 0;
        let mut a_6634: [f64; 2] = <[f64; 2]>::u();
        let mut b_6635: [f64; 2] = <[f64; 2]>::u();
        i_6633 = 0;
        'l1: while ((i_6633 < (E_6631.len() - 2)) && ((y_6632 as f64) > E_6631.at((i_6633 + 1))[0])) {
            i_6633 = i_6633 + 1;
        }
        a_6634 = E_6631.get(i_6633);;
        b_6635 = E_6631.get((i_6633 + 1));;
        return ((a_6634[1] + ((b_6635[1] - a_6634[1]) * self.f_clamp_2_0((((y_6632 as f64) - a_6634[0]) / (b_6635[0] - a_6634[0])), 0, 1))) + ((self.f_hsh_84_0((((y_6632 as f64) * 3.3) + E_6631.at(0)[1])) - 0.5) * 1.5));
    }

    fn f_pn_945_0(&self, x_6612: f64, y_6613: f64, p_6614: i64) -> f64 {
        let mut i_6615: i64 = 0;
        let mut j_6616: i64 = 0;
        let mut f_6617: f64 = f64::NAN;
        let mut g_6618: f64 = f64::NAN;
        let mut a_6619: f64 = f64::NAN;
        let mut b_6620: i64 = 0;
        let mut u_6621: f64 = f64::NAN;
        let mut v_6622: f64 = f64::NAN;
        let mut i_2_9463: f64 = f64::NAN;
        let mut j_2_9464: i64 = 0;
        let mut f_2_9465: f64 = f64::NAN;
        let mut g_2_9466: f64 = f64::NAN;
        i_6615 = i64f(m::floor(x_6612));
        j_6616 = i64f(m::floor(y_6613));
        f_6617 = (x_6612 - (i_6615 as f64));
        g_6618 = (y_6613 - (j_6616 as f64));
        f_2_9465 = ((f_6617 * f_6617) * (3.0 - (2.0 * f_6617)));;
        g_2_9466 = ((g_6618 * g_6618) * (3.0 - (2.0 * g_6618)));;
        i_2_9463 = ((((i_6615 as f64) % (p_6614 as f64)) + (p_6614 as f64)) % (p_6614 as f64));;
        a_6619 = ((i_2_9463 + 1.0) % (p_6614 as f64));;
        b_6620 = i32i(i32i((i32i((j_6616 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9464 = i32i(i32i((i32i(j_6616) & i32i(63))) << (6 & 31));;
        u_6621 = self.g_NV_6473.r().getf(((j_2_9464 as f64) + i_2_9463));
        v_6622 = self.g_NV_6473.r().getf(((b_6620 as f64) + i_2_9463));
        u_6621 = (u_6621 + ((self.g_NV_6473.r().getf(((j_2_9464 as f64) + a_6619)) - u_6621) * f_2_9465));;
        v_6622 = (v_6622 + ((self.g_NV_6473.r().getf(((b_6620 as f64) + a_6619)) - v_6622) * f_2_9465));;
        return (u_6621 + ((v_6622 - u_6621) * g_2_9466));
    }

    fn f_n2_946(&self, x_6623: f64, y_6624: f64) -> f64 {
        return self.f_pn_945_0(x_6623, y_6624, 64);
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_hsh_84_1(&self, n_795: i64) -> f64 {
        let mut n_2_7503: f64 = f64::NAN;
        n_2_7503 = (m::sin((((n_795 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7503 - (i64f(m::floor(n_2_7503)) as f64));
    }

    fn f_river9_950(&self, y_6636: i64) -> f64 {
        let mut u_6637: f64 = f64::NAN;
        u_6637 = (((y_6636 - 47) as f64) / 17.0);
        return ((26.0 + (m::sin(((u_6637 * 5.2) + 0.4)) * (3.0 + (u_6637 * 8.0)))) - (u_6637 * 4.0));
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_put_951_0(&self, x_6638: i64, y_6639: i64, w_6640: i64, h_6641: i64, m_6642: i64, s_6643: f64) {
        let mut i_6644: i64 = 0;
        let mut j_6645: i64 = 0;
        let mut n_6646: i64 = 0;
        j_6645 = y_6639;;
        'l1: while (j_6645 < (y_6639 + h_6641)) {
            i_6644 = x_6638;;
            'l2: while (i_6644 < (x_6638 + w_6640)) {
                'c2: {
                    if ((((i_6644 < 0) || (i_6644 >= 128)) || (j_6645 < 0)) || (j_6645 >= 64)) {
                        break 'c2;
                    }
                    n_6646 = ((j_6645 * 128) + i_6644);
                    self.g_GT_6478.r().seti(n_6646, 9);;
                    self.g_MT_6485.r().seti(n_6646, m_6642);;
                    self.g_SN_6486.r().set(n_6646, (if s_6643.is_nan() { 9.0 } else { s_6643 }));;
                    self.g_RF_6487.r().seti(n_6646, 0);;
                }
                i_6644 = i_6644 + 1;
            }
            j_6645 = j_6645 + 1;
        }
    }

    fn f_put_951_1(&self, x_6638: f64, y_6639: f64, w_6640: i64, h_6641: i64, m_6642: i64, s_6643: f64) {
        let mut i_6644: f64 = f64::NAN;
        let mut j_6645: f64 = f64::NAN;
        let mut n_6646: f64 = f64::NAN;
        j_6645 = y_6639;;
        'l1: while (j_6645 < (y_6639 + (h_6641 as f64))) {
            i_6644 = x_6638;;
            'l2: while (i_6644 < (x_6638 + (w_6640 as f64))) {
                'c2: {
                    if ((((i_6644 < 0.0) || (i_6644 >= 128.0)) || (j_6645 < 0.0)) || (j_6645 >= 64.0)) {
                        break 'c2;
                    }
                    n_6646 = ((j_6645 * 128.0) + i_6644);
                    self.g_GT_6478.r().setif(n_6646, 9);;
                    self.g_MT_6485.r().setif(n_6646, m_6642);;
                    self.g_SN_6486.r().setf(n_6646, (if s_6643.is_nan() { 9.0 } else { s_6643 }));;
                    self.g_RF_6487.r().setif(n_6646, 0);;
                }
                i_6644 = i_6644 + 1.0;
            }
            j_6645 = j_6645 + 1.0;
        }
    }

    fn f_roof_952(&self, id_6647: i64, L_6648: &Arr<Arr<f64>>, c_6649: i64) {
        let mut n_6650: i64 = 0;
        let mut i_6651: i64 = 0;
        let mut r_6652: Arr<f64> = <Arr<f64>>::u();
        let mut x_6653: f64 = f64::NAN;
        let mut m_6654: i64 = 0;
        n_6650 = L_6648.len();
        i_6651 = 0;;
        'l1: while (i_6651 < n_6650) {
            r_6652 = L_6648.get(i_6651);;
            x_6653 = r_6652.get(0);;
            'l2: while (x_6653 <= r_6652.get(1)) {
                m_6654 = (if (i_6651 == 0) { c_6649 } else { (if (i_6651 == (n_6650 - 1)) { (c_6649 + 3) } else { (if ((((x_6653 - r_6652.get(0)) + (i_6651 as f64)) % 3.0) == 1.0) { (c_6649 + 2) } else { (c_6649 + 1) }) }) });;
                if (((i_6651 > 0) && (i_6651 < (n_6650 - 1))) && (x_6653 < (r_6652.get(0) + 2.0))) {
                    m_6654 = c_6649;;
                }
                self.f_put_951_1(x_6653, r_6652.get(2), 1, 1, m_6654, ((0.12 + (((i_6651 as f64) / (n_6650 as f64)) * 0.3)) + (self.f_hsh_84_0(((x_6653 * 5.4) + (r_6652.get(2) * 23.0))) * 0.35)));
                self.g_RF_6487.r().setif(((r_6652.get(2) * 128.0) + x_6653), id_6647);;
                self.g_RV_6488.r().setf(((r_6652.get(2) * 128.0) + x_6653), ((i_6651 as f64) / (1.max((n_6650 - 1)) as f64)));;
                x_6653 = x_6653 + 1.0;
            }
            if tr(r_6652.get(3)) {
                self.f_put_951_1((r_6652.get(0) - 1.0), (r_6652.get(2) - 1.0), 1, 1, c_6649, f64::NAN);
                self.f_put_951_1((r_6652.get(1) + 1.0), (r_6652.get(2) - 1.0), 1, 1, (c_6649 + 1), f64::NAN);
            }
            i_6651 = i_6651 + 1;
        }
    }

    fn f_prop_953(&self, x0_6655: i64, y0_6656: i64, x1_6657: i64, y1_6658: i64) {
        let mut n_6659: i64 = 0;
        let mut i_6660: i64 = 0;
        n_6659 = ((x1_6657 - x0_6655).abs()).max((y1_6658 - y0_6656).abs());
        i_6660 = 0;;
        'l1: while (i_6660 <= n_6659) {
            self.f_put_951_0(i64f(m::round(((x0_6655 as f64) + ((((x1_6657 - x0_6655) * i_6660) as f64) / (n_6659 as f64))))), i64f(m::round(((y0_6656 as f64) + ((((y1_6658 - y0_6656) * i_6660) as f64) / (n_6659 as f64))))), 1, 1, 20, f64::NAN);
            self.f_put_951_0((i64f(m::round(((x0_6655 as f64) + ((((x1_6657 - x0_6655) * i_6660) as f64) / (n_6659 as f64))))) + 1), i64f(m::round(((y0_6656 as f64) + ((((y1_6658 - y0_6656) * i_6660) as f64) / (n_6659 as f64))))), 1, 1, 19, f64::NAN);
            i_6660 = i_6660 + 1;
        }
    }

    fn f_build_954(&self) {
        let mut x_6661: i64 = 0;
        let mut i_6662: i64 = 0;
        let mut x_3_9473: i64 = 0;
        let mut x_4_9474: i64 = 0;
        let mut x_5_9475: i64 = 0;
        self.f_put_951_0(93, 9, 11, 6, 4, f64::NAN);
        self.f_put_951_0(93, 9, 2, 6, 6, f64::NAN);
        self.f_put_951_0(102, 9, 2, 6, 5, f64::NAN);
        self.f_put_951_0(93, 9, 11, 1, 5, f64::NAN);
        self.f_put_951_0(93, 14, 11, 1, 21, f64::NAN);
        self.f_roof_952(1, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![95.0, 101.0, 5.0]), Arr::<f64>::of(vec![93.0, 103.0, 6.0]), Arr::<f64>::of(vec![92.0, 104.0, 7.0]), Arr::<f64>::of(vec![90.0, 106.0, 8.0, 1.0])]), 10);
        self.f_put_951_0(98, 2, 1, 3, 11, f64::NAN);
        self.f_put_951_0(97, 4, 3, 1, 10, f64::NAN);
        self.f_put_951_0(74, 39, 27, 1, 20, 0.5);
        self.f_put_951_0(72, 39, 2, 1, 20, 0.5);
        self.f_put_951_0(72, 40, 29, 1, 19, f64::NAN);
        i_6662 = 0;;
        'l1: while (i_6662 < 6) {
            x_6661 = (77 - (if (i_6662 > 3) { 1 } else { 0 }));;
            self.f_put_951_0(x_6661, (33 + i_6662), (99 - x_6661), 1, 1, f64::NAN);
            self.f_put_951_0(95, (33 + i_6662), 4, 1, 2, f64::NAN);
            i_6662 = i_6662 + 1;
        }
        self.f_put_951_0(77, 33, 22, 1, 4, f64::NAN);
        x_3_9473 = 78;;
        'l2: while (x_3_9473 < 98) {
            self.f_put_951_0(x_3_9473, 33, 1, 1, 11, f64::NAN);
            x_3_9473 = (x_3_9473 + 3);;
        }
        self.f_put_951_0(76, 38, 23, 1, 3, f64::NAN);
        self.f_put_951_0(80, 24, 15, 5, 1, f64::NAN);
        self.f_put_951_0(92, 24, 3, 5, 2, f64::NAN);
        self.f_put_951_0(80, 24, 15, 1, 4, f64::NAN);
        x_4_9474 = 81;;
        'l3: while (x_4_9474 < 94) {
            self.f_put_951_0(x_4_9474, 24, 1, 1, 11, f64::NAN);
            x_4_9474 = (x_4_9474 + 3);;
        }
        self.f_roof_952(3, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![80.0, 95.0, 28.0]), Arr::<f64>::of(vec![78.0, 97.0, 29.0]), Arr::<f64>::of(vec![76.0, 99.0, 30.0]), Arr::<f64>::of(vec![75.0, 100.0, 31.0]), Arr::<f64>::of(vec![74.0, 101.0, 32.0, 1.0])]), 10);
        self.f_roof_952(2, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![84.0, 91.0, 19.0]), Arr::<f64>::of(vec![82.0, 93.0, 20.0]), Arr::<f64>::of(vec![80.0, 95.0, 21.0]), Arr::<f64>::of(vec![79.0, 96.0, 22.0]), Arr::<f64>::of(vec![77.0, 97.0, 23.0, 1.0])]), 10);
        self.f_put_951_0(87, 16, 2, 3, 11, f64::NAN);
        self.f_put_951_0(87, 15, 1, 3, 10, f64::NAN);
        self.f_prop_953(74, 41, 79, 46);
        self.f_prop_953(78, 41, 80, 43);
        self.f_prop_953(74, 54, 83, 63);
        self.f_prop_953(80, 54, 85, 59);
        self.f_prop_953(86, 54, 88, 56);
        self.f_put_951_0(74, 54, 1, 5, 18, f64::NAN);
        self.f_put_951_0(72, 47, 17, 6, 7, f64::NAN);
        self.f_put_951_0(85, 47, 4, 6, 8, f64::NAN);
        self.f_put_951_0(72, 46, 17, 1, 4, f64::NAN);
        x_5_9475 = 73;;
        'l4: while (x_5_9475 < 88) {
            self.f_put_951_0(x_5_9475, 46, 1, 1, 11, f64::NAN);
            x_5_9475 = (x_5_9475 + 3);;
        }
        self.f_put_951_0(72, 52, 17, 1, 9, f64::NAN);
        self.f_put_951_0(70, 53, 21, 1, 20, 0.5);
        self.f_put_951_0(70, 54, 21, 1, 19, f64::NAN);
        self.f_roof_952(4, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![76.0, 84.0, 41.0]), Arr::<f64>::of(vec![74.0, 86.0, 42.0]), Arr::<f64>::of(vec![72.0, 88.0, 43.0]), Arr::<f64>::of(vec![71.0, 89.0, 44.0]), Arr::<f64>::of(vec![69.0, 91.0, 45.0, 1.0])]), 10);
        self.f_put_951_0(109, 26, 9, 6, 1, f64::NAN);
        self.f_put_951_0(115, 26, 3, 6, 2, f64::NAN);
        self.f_put_951_0(109, 26, 9, 1, 4, f64::NAN);
        self.f_put_951_0(109, 31, 9, 1, 3, f64::NAN);
        self.f_roof_952(5, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![111.0, 115.0, 22.0]), Arr::<f64>::of(vec![109.0, 117.0, 23.0]), Arr::<f64>::of(vec![108.0, 118.0, 24.0]), Arr::<f64>::of(vec![107.0, 119.0, 25.0, 1.0])]), 14);
        self.f_put_951_0(108, 32, 11, 1, 20, 0.5);
        self.f_prop_953(110, 33, 113, 36);
        self.f_prop_953(115, 33, 117, 35);
        self.f_put_951_0(100, 45, 7, 7, 1, f64::NAN);
        self.f_put_951_0(104, 45, 3, 7, 2, f64::NAN);
        self.f_put_951_0(100, 51, 7, 1, 22, f64::NAN);
        self.f_roof_952(6, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![101.0, 105.0, 41.0]), Arr::<f64>::of(vec![100.0, 106.0, 42.0]), Arr::<f64>::of(vec![99.0, 107.0, 43.0]), Arr::<f64>::of(vec![98.0, 108.0, 44.0])]), 14);
        self.f_put_951_0(101, 48, 2, 4, 23, f64::NAN);
        self.f_put_951_0(113, 40, 8, 1, 19, f64::NAN);
        self.f_put_951_0(117, 41, 1, 10, 18, f64::NAN);
        self.f_put_951_0(118, 41, 1, 10, 19, f64::NAN);
        self.f_put_951_0(102, 16, 6, 1, 20, 0.6);
        self.f_put_951_0(102, 17, 6, 1, 19, f64::NAN);
        self.f_put_951_0(51, 39, 9, 1, 21, 0.5);
        self.f_put_951_0(51, 40, 9, 1, 22, f64::NAN);
        self.f_put_951_0(52, 32, 1, 7, 4, f64::NAN);
        self.f_put_951_0(58, 32, 1, 7, 5, f64::NAN);
        self.f_put_951_0(52, 32, 7, 1, 5, f64::NAN);
        self.f_roof_952(7, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![54.0, 56.0, 27.0]), Arr::<f64>::of(vec![53.0, 57.0, 28.0]), Arr::<f64>::of(vec![52.0, 58.0, 29.0]), Arr::<f64>::of(vec![51.0, 59.0, 30.0]), Arr::<f64>::of(vec![50.0, 60.0, 31.0, 1.0])]), 10);
        self.f_put_951_0(55, 25, 1, 2, 11, f64::NAN);
        self.f_put_951_0(46, 36, 4, 4, 1, f64::NAN);
        self.f_put_951_0(48, 36, 2, 4, 2, f64::NAN);
        self.f_put_951_0(46, 39, 4, 1, 22, f64::NAN);
        self.f_put_951_0(47, 34, 2, 2, 1, 0.4);
        self.f_put_951_0(47, 37, 1, 2, 23, f64::NAN);
        self.f_put_951_0(115, 6, 3, 4, 23, f64::NAN);
        self.f_put_951_0(116, 5, 1, 1, 23, f64::NAN);
    }

    fn f_place_955(&self) {
        let mut x_6663: i64 = 0;
        let mut y_6664: i64 = 0;
        let mut i_6665: i64 = 0;
        let mut j_6666: i64 = 0;
        let mut u_6667: f64 = f64::NAN;
        let mut v_6668: f64 = f64::NAN;
        let mut a_6669: f64 = f64::NAN;
        let mut b_6670: f64 = f64::NAN;
        let mut h_6671: f64 = f64::NAN;
        let mut p_6672: [f64; 4] = <[f64; 4]>::u();
        let mut best_6673: f64 = f64::NAN;
        let mut r1_6674: f64 = f64::NAN;
        let mut r2_6675: f64 = f64::NAN;
        let mut sx_6676: f64 = f64::NAN;
        let mut ex_6677: f64 = f64::NAN;
        let mut on_6678: bool = false;
        let mut s_6679: f64 = f64::NAN;
        let mut FC_6680: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut n_6681: i64 = 0;
        let mut e_6682: f64 = f64::NAN;
        let mut wd_6683: f64 = f64::NAN;
        let mut q_6684: [f64; 5] = <[f64; 5]>::u();
        let mut z_6685: f64 = f64::NAN;
        let mut y_2_9476: i64 = 0;
        let mut y_3_9477: i64 = 0;
        let mut x_3_9479: i64 = 0;
        let mut x_4_9480: f64 = f64::NAN;
        let mut x_5_9481: i64 = 0;
        let mut i_3_9486: f64 = f64::NAN;
        let mut i_4_9487: f64 = f64::NAN;
        let mut i_5_9488: i64 = 0;
        let mut p_2_9493: [f64; 5] = <[f64; 5]>::u();
        let mut j_2_9495: i64 = 0;
        let mut j_4_9497: i64 = 0;
        let mut u_3_9499: f64 = f64::NAN;
        let mut u_4_9500: f64 = f64::NAN;
        let mut u_5_9501: f64 = f64::NAN;
        let mut u_6_9502: f64 = f64::NAN;
        let mut u_7_9503: f64 = f64::NAN;
        let mut u_8_9504: f64 = f64::NAN;
        let mut v_3_9506: f64 = f64::NAN;
        let mut h_3_9508: f64 = f64::NAN;
        let mut h_4_9509: f64 = f64::NAN;
        let mut s_2_9510: i64 = 0;
        let mut s_3_9511: f64 = f64::NAN;
        let mut z_3_9515: i64 = 0;
        let mut z_4_9516: f64 = f64::NAN;
        if self.g_GT_6478.get().some() {
            return;
        }
        self.g_GT_6478.set(Ta::<u8>::new(8192.0));;
        self.g_GA_6479.set(Ta::<f32>::new(8192.0));;
        self.g_GB_6480.set(Ta::<f32>::new(8192.0));;
        self.g_GN_6481.set(Ta::<f32>::new(8192.0));;
        self.g_GC_6482.set(Ta::<f32>::new(8192.0));;
        self.g_GD_6483.set(Ta::<f32>::new(8192.0));;
        self.g_GR_6484.set(Ta::<f32>::new(8192.0));;
        self.g_MT_6485.set(Ta::<u8>::new(8192.0));;
        self.g_SN_6486.set((Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN));;
        self.g_RF_6487.set(Ta::<u8>::new(8192.0));;
        self.g_RV_6488.set(Ta::<f32>::new(8192.0));;
        FC_6680 = Arr::<[f64; 4]>::of(vec![]);
        n_6681 = 0;
        y_6664 = (-1);;
        'l1: while (y_6664 < 6) {
            x_6663 = 5;;
            'l2: while (x_6663 < 20) {
                let _ = FC_6680.clone().push([((((x_6663 * 7) as f64) + ((self.f_hsh_84_0(((n_6681 as f64) * 3.1)) - 0.5) * 6.0)) + (((i32i(y_6664) & i32i(1)) as f64) * 3.5)), (((y_6664 * 14) as f64) + ((self.f_hsh_84_0(((n_6681 as f64) * 5.7)) - 0.5) * 11.0)), self.f_hsh_84_0(((n_6681 as f64) * 7.9)), self.f_hsh_84_0(((n_6681 as f64) * 2.3))]);
                n_6681 = n_6681 + 1;
                x_6663 = x_6663 + 1;
            }
            y_6664 = y_6664 + 1;
        }
        y_2_9476 = 0;;
        'l3: while (y_2_9476 < 64) {
            ex_6677 = self.f_along_949(&self.g_EDG_6491, y_2_9476);;
            a_6669 = (if (y_2_9476 >= 40) { self.f_along_949(&self.g_SPL_6492, y_2_9476) } else { 999.0 });;
            b_6670 = (if (y_2_9476 >= 40) { self.f_along_949(&self.g_SPR_6493, y_2_9476) } else { 0.0 });;
            if ((y_2_9476 == 15) || (y_2_9476 == 16)) {
                ex_6677 = m::min(ex_6677, 88.0);;
            }
            if ((y_2_9476 > 51) && (y_2_9476 < 55)) {
                ex_6677 = m::min(ex_6677, 92.0);;
            }
            x_3_9479 = 0;;
            'l4: while (x_3_9479 < 128) {
                'c4: {
                    i_6665 = ((y_2_9476 * 128) + x_3_9479);;
                    { let t0 = self.g_GC_6482.get(); let t1 = i_6665; let t2 = self.f_clamp_2_0((0.5 + ((((self.f_pn_945_0(((x_3_9479 as f64) * 0.085), (((y_2_9476 as f64) * 0.2) + 3.0), 64) * 0.7) + (self.f_pn_945_0((((x_3_9479 as f64) * 0.23) + 5.0), ((y_2_9476 as f64) * 0.4), 64) * 0.3)) - 0.5) * 1.4)), 0, 1); t0.set(t1, t2); };
                    on_6678 = (((x_3_9479 as f64) >= a_6669) && ((x_3_9479 as f64) <= b_6670));;
                    if (((x_3_9479 as f64) >= ex_6677) || on_6678) {
                        e_6682 = (if on_6678 { a_6669 } else { ex_6677 });
                        wd_6683 = (if on_6678 { ((b_6670 - a_6669) * 0.62) } else { 40.0 });
                        self.g_GT_6478.r().seti(i_6665, 4);;
                        best_6673 = 1000000000.0;;
                        p_6672 = <[f64; 4]>::u();;
                        j_6666 = 0;;
                        'l5: while (j_6666 < FC_6680.len()) {
                            u_6667 = (((x_3_9479 as f64) + ((y_2_9476 as f64) * 0.16)) - FC_6680.at(j_6666)[0]);;
                            v_6668 = (((y_2_9476.min(49) as f64) - FC_6680.at(j_6666)[1]) * 0.42);;
                            h_6671 = ((m::abs(u_6667) * 1.1) + m::sqrt(((u_6667 * u_6667) + ((v_6668 * v_6668) * 0.5))));;
                            if (h_6671 < best_6673) {
                                best_6673 = h_6671;;
                                p_6672 = FC_6680.get(j_6666);;
                            }
                            j_6666 = j_6666 + 1;
                        }
                        u_3_9499 = (((x_3_9479 as f64) + ((y_2_9476 as f64) * 0.16)) - p_6672[0]);;
                        h_3_9508 = ((y_2_9476.min(52) as f64) - p_6672[1]);;
                        u_4_9500 = ((((0.3 + (p_6672[2] * 0.46)) - (u_3_9499 * (0.03 + (p_6672[3] * 0.024)))) - (h_3_9508 * 0.012)) + ((self.f_n2_946(((x_3_9479 as f64) * 0.4), ((y_2_9476 as f64) * 0.2)) - 0.5) * 0.14));;
                        v_3_9506 = self.f_clamp_2_0((((x_3_9479 as f64) - e_6682) / wd_6683), 0, 1);;
                        s_6679 = (if (((x_3_9479 as f64) - e_6682) < 2.0) { 0.22 } else { 0.0 });;
                        if on_6678 {
                            u_4_9500 = (u_4_9500 - (v_3_9506 * 0.26));;
                        }
                        if ((!on_6678 && (y_2_9476 > 54)) && (x_3_9479 > 90)) {
                            u_4_9500 = (u_4_9500 - ((0.16 * self.f_clamp_2_0((1.0 - (((y_2_9476 - 54) as f64) / 9.0)), 0, 1)) + 0.05));;
                        }
                        { let t3 = self.g_GA_6479.get(); let t4 = i_6665; let t5 = self.f_clamp_2_1((((u_4_9500 + 0.24) - (v_3_9506 * 0.14)) + s_6679), 0.06, 1); t3.set(t4, t5); };
                        { let t6 = self.g_GB_6480.get(); let t7 = i_6665; let t8 = self.f_clamp_2_1((((u_4_9500 + 0.3) - (v_3_9506 * 0.3)) + s_6679), 0.05, 1); t6.set(t7, t8); };
                        { let t9 = self.g_GN_6481.get(); let t10 = i_6665; let t11 = self.f_clamp_2_1((((u_4_9500 + 0.16) - (v_3_9506 * 0.3)) + (s_6679 * 1.4)), 0.04, 1); t9.set(t10, t11); };
                        u_5_9501 = m::sqrt(((((x_3_9479 - 112) * (x_3_9479 - 112)) + ((y_2_9476 - 46) * (y_2_9476 - 46))) as f64));;
                        if (u_5_9501 < 9.0) {
                            u_6_9502 = (self.f_clamp_2_0(((9.0 - u_5_9501) * 0.5), 0, 1) * 0.4);;
                            self.g_GA_6479.r().set(i_6665, m::max(0.05, (self.g_GA_6479.r().get(i_6665) - u_6_9502)));;
                            self.g_GB_6480.r().set(i_6665, m::max(0.05, (self.g_GB_6480.r().get(i_6665) - u_6_9502)));;
                            self.g_GN_6481.r().set(i_6665, m::max(0.05, (self.g_GN_6481.r().get(i_6665) - u_6_9502)));;
                        }
                        { let t12 = self.g_GD_6483.get(); let t13 = i_6665; let t14 = (self.f_clamp_2_0((((y_2_9476 - 48) as f64) / 16.0), 0, 1) * (if on_6678 { 0.34 } else { 0.26 })); t12.set(t13, t14); };
                        break 'c4;
                    }
                    h_4_9509 = 99.0;;
                    p_2_9493 = <[f64; 5]>::u();;
                    j_2_9495 = 0;;
                    'l6: while (j_2_9495 < self.g_PKS_6498.len()) {
                        a_6669 = a_6669;;
                        q_6684 = self.g_PKS_6498.get(j_2_9495);
                        z_6685 = ((q_6684[1] + (if ((x_3_9479 as f64) < q_6684[0]) { ((q_6684[0] - (x_3_9479 as f64)) * q_6684[2]) } else { (((x_3_9479 as f64) - q_6684[0]) * q_6684[3]) })) + (((self.f_n2_946((((x_3_9479 as f64) * 0.45) + ((j_2_9495 * 7) as f64)), 3.0) - 0.5) * 2.6) * self.f_clamp_2_1((m::abs(((x_3_9479 as f64) - q_6684[0])) / 5.0), 0.15, 1)));
                        if (z_6685 < h_4_9509) {
                            h_4_9509 = z_6685;;
                            p_2_9493 = q_6684;;
                        }
                        j_2_9495 = j_2_9495 + 1;
                    }
                    r1_6674 = (((40.5 + ((x_3_9479 as f64) * 0.15)) + (2.4 * m::sin((((x_3_9479 as f64) * 0.2) + 1.0)))) + ((self.f_hsh_84_1((x_3_9479 * 3)) - 0.5) * 1.1));;
                    r2_6675 = (((53.0 - (((x_3_9479 - 18) as f64) * 0.24)) + (1.6 * m::sin(((x_3_9479 as f64) * 0.23)))) + ((self.f_hsh_84_1((x_3_9479 * 5)) - 0.5) * 1.1));;
                    if (x_3_9479 < 12) {
                        r2_6675 = 70.0;;
                    }
                    if (((y_2_9476 >= 47) && ((y_2_9476 as f64) > ((r1_6674 + 7.0) + (if (x_3_9479 < 30) { 0.0 } else { (((x_3_9479 - 30) as f64) * 0.1) })))) && ((y_2_9476 as f64) > (r2_6675 + 5.0))) {
                        self.g_GT_6478.r().seti(i_6665, 3);;
                        u_7_9503 = (((y_2_9476 - 47) as f64) / 17.0);;
                        s_2_9510 = i64f(m::floor((m::log((1.0 + (u_7_9503 * 5.0))) * 5.0)));;
                        z_3_9515 = i64f(m::floor(((((x_3_9479 - 30) as f64) / (4.0 + (u_7_9503 * 9.0))) + ((s_2_9510 as f64) * 0.4))));;
                        { let t15 = self.g_GA_6479.get(); let t16 = i_6665; let t17 = (0.15 + (self.f_hsh_84_1(((s_2_9510 * 13) + (z_3_9515 * 7))) * 0.5)); t15.set(t16, t17); };
                        { let t18 = self.g_GR_6484.get(); let t19 = i_6665; let t20 = (m::abs(((x_3_9479 as f64) - self.f_river9_950(y_2_9476))) / (0.7 + (u_7_9503 * 1.6))); t18.set(t19, t20); };
                    } else {
                        if (((y_2_9476 as f64) >= r2_6675) && ((y_2_9476 as f64) >= (r1_6674 - 2.0))) {
                            self.g_GT_6478.r().seti(i_6665, 2);;
                            { let t21 = self.g_GA_6479.get(); let t22 = i_6665; let t23 = (self.f_clamp_2_2((0.7 - (((y_2_9476 as f64) - r2_6675) * 0.05)), 0.2, 0.8) + ((self.f_hsh_84_1((((i32i(x_3_9479) >> (1 & 31)) * 5) + (y_2_9476 * 11))) - 0.5) * 0.16)); t21.set(t22, t23); };
                            self.g_GD_6483.r().set(i_6665, 0.12);;
                        } else {
                            if ((y_2_9476 as f64) >= r1_6674) {
                                self.g_GT_6478.r().seti(i_6665, 2);;
                                { let t24 = self.g_GA_6479.get(); let t25 = i_6665; let t26 = (self.f_clamp_2_2((0.5 - (((y_2_9476 as f64) - r1_6674) * 0.045)), 0.1, 0.6) + ((self.f_hsh_84_1((((i32i(x_3_9479) >> (1 & 31)) * 7) + (y_2_9476 * 3))) - 0.5) * 0.14)); t24.set(t25, t26); };
                                self.g_GD_6483.r().set(i_6665, 0.34);;
                            } else {
                                if ((y_2_9476 as f64) >= h_4_9509) {
                                    self.g_GT_6478.r().seti(i_6665, 1);;
                                    z_4_9516 = ((y_2_9476 as f64) - p_2_9493[1]);;
                                    sx_6676 = ((p_2_9493[0] + (p_2_9493[4] * z_4_9516)) + ((self.f_n2_946((((y_2_9476 as f64) * 0.5) + p_2_9493[0]), 9.0) - 0.5) * (1.4 + (z_4_9516 * 0.16))));;
                                    s_3_9511 = self.f_pn_945_0((((((x_3_9479 as f64) - p_2_9493[0]) / ((z_4_9516 * 1.25) + 4.0)) * 5.5) + p_2_9493[0]), ((z_4_9516 * 0.07) + 5.0), 64);;
                                    u_8_9504 = (if ((x_3_9479 as f64) < sx_6676) { (if (s_3_9511 > 0.63) { 0.42 } else { (if (s_3_9511 > 0.56) { 0.76 } else { 1.0 }) }) } else { (if (s_3_9511 > 0.6) { 0.62 } else { (if (s_3_9511 > 0.5) { 0.3 } else { 0.08 }) }) });;
                                    u_8_9504 = (u_8_9504 - (self.f_clamp_2_0(((z_4_9516 - 9.0) / 22.0), 0, 1) * 0.3));;
                                    { let t27 = self.g_GA_6479.get(); let t28 = i_6665; let t29 = self.f_clamp_2_0(u_8_9504, 0, 1); t27.set(t28, t29); };
                                    { let t30 = self.g_GB_6480.get(); let t31 = i_6665; let t32 = self.f_clamp_2_0((u_8_9504 + (if ((x_3_9479 as f64) < sx_6676) { 0.14 } else { (-0.14) })), 0, 1); t30.set(t31, t32); };
                                    { let t33 = self.g_GD_6483.get(); let t34 = i_6665; let t35 = self.f_clamp_2_3((((y_2_9476 - 34) as f64) / 16.0), 0, 0.6); t33.set(t34, t35); };
                                }
                            }
                        }
                    }
                }
                x_3_9479 = x_3_9479 + 1;
            }
            y_2_9476 = y_2_9476 + 1;
        }
        self.g_STR_6495.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut f_6686: [f64; 4] = b0_;         let mut m_6687: f64 = f64::NAN;
        let mut d_6688: i64 = 0;
        let mut t_6689: i64 = 0;
        let mut X_6690: f64 = f64::NAN;
        let mut Y_6691: i64 = 0;
        m_6687 = m::abs((f_6686[2] - f_6686[0]));
        d_6688 = (if (f_6686[2] > f_6686[0]) { 1 } else { (-1) });
        t_6689 = 0;;
        'l7: while ((t_6689 as f64) <= m_6687) {
            X_6690 = (f_6686[0] + ((t_6689 * d_6688) as f64));;
            Y_6691 = i64f(m::round((f_6686[1] + (((f_6686[3] - f_6686[1]) * (t_6689 as f64)) / m_6687))));;
            j_4_9497 = 0;;
            'l8: while (j_4_9497 < 4) {
                'c8: {
                    i_3_9486 = ((((Y_6691 + j_4_9497) * 128) as f64) + X_6690);;
                    if (self.g_GT_6478.r().getif(i_3_9486) < 4) {
                        break 'c8;
                    }
                    self.g_GT_6478.r().setif(i_3_9486, (if (j_4_9497 < 2) { 8 } else { 4 }));;
                    self.g_GA_6479.r().setf(i_3_9486, (if (j_4_9497 == 0) { 1.0 } else { (if (j_4_9497 == 1) { (if ((i32i(t_6689) & i32i(1)) != 0) { 0.62 } else { 0.78 }) } else { (0.14 + ((j_4_9497 as f64) * 0.03)) }) }));;
                    self.g_GB_6480.r().setf(i_3_9486, self.g_GA_6479.r().getf(i_3_9486));;
                    self.g_GN_6481.r().setf(i_3_9486, self.g_GA_6479.r().getf(i_3_9486));;
                    if (j_4_9497 == 0) {
                        { let t36 = self.g_SN_6486.get(); let t37 = i_3_9486; let t38 = (0.55 + (self.f_hsh_84_0((X_6690 * 3.0)) * 0.4)); t36.setf(t37, t38); };
                    }
                }
                j_4_9497 = j_4_9497 + 1;
            }
            t_6689 = t_6689 + 1;
        }
 });
        (Arr::<[f64; 3]>::of(vec![[88.0, 110.0, 15.0], [92.0, 128.0, 52.0], [45.0, 61.0, 40.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut l_6692: [f64; 3] = b0_;         x_4_9480 = l_6692[0];;
        'l9: while (x_4_9480 < l_6692[1]) {
            'c9: {
                i_4_9487 = ((l_6692[2] * 128.0) + x_4_9480);;
                if (self.g_GT_6478.r().getif(i_4_9487) != 4) {
                    break 'c9;
                }
                self.g_GT_6478.r().setif(i_4_9487, 5);;
                self.g_GA_6479.r().setf(i_4_9487, 0.96);;
                self.g_GB_6480.r().setf(i_4_9487, 0.9);;
                self.g_GN_6481.r().setf(i_4_9487, (0.94 - ((x_4_9480 - l_6692[0]) * 0.004)));;
                { let t39 = self.g_SN_6486.get(); let t40 = i_4_9487; let t41 = (0.2 + (self.f_hsh_84_0((x_4_9480 * 7.7)) * 0.4)); t39.setf(t40, t41); };
                i_4_9487 = (i_4_9487 + 128.0);;
                self.g_GT_6478.r().setif(i_4_9487, 5);;
                self.g_GA_6479.r().setf(i_4_9487, 0.72);;
                self.g_GB_6480.r().setf(i_4_9487, 0.7);;
                self.g_GN_6481.r().setf(i_4_9487, 0.7);;
                { let t42 = self.g_SN_6486.get(); let t43 = i_4_9487; let t44 = (0.7 + (self.f_hsh_84_0((x_4_9480 * 3.7)) * 0.6)); t42.setf(t43, t44); };
                i_4_9487 = (i_4_9487 + 128.0);;
                { let t45 = self.g_GA_6479.get(); let t46 = i_4_9487; let t47 = t45.getf(t46); let t48 = (t47 * 0.6); t45.setf(t46, t48);  };
                { let t49 = self.g_GB_6480.get(); let t50 = i_4_9487; let t51 = t49.getf(t50); let t52 = (t51 * 0.6); t49.setf(t50, t52);  };
                { let t53 = self.g_GN_6481.get(); let t54 = i_4_9487; let t55 = t53.getf(t54); let t56 = (t55 * 0.6); t53.setf(t54, t56);  };
            }
            x_4_9480 = x_4_9480 + 1.0;
        }
 });
        self.f_build_954();
        self.g_RIM_6489.set(Ta::<u8>::new(8192.0));;
        self.g_TOPS_6490.set(Arr::<Arr<f64>>::of(vec![]));;
        x_5_9481 = 0;;
        'l10: while (x_5_9481 < 128) {
            let _ = self.g_TOPS_6490.r().push(Arr::<f64>::of(vec![]));
            y_3_9477 = 1;;
            'l11: while (y_3_9477 < 64) {
                'c11: {
                    i_5_9488 = ((y_3_9477 * 128) + x_5_9481);;
                    if (self.g_GT_6478.r().geti(i_5_9488) < 4) {
                        break 'c11;
                    }
                    if (((x_5_9481 != 0) && (y_3_9477 > 3)) && (self.g_GT_6478.r().geti((i_5_9488 - 1)) < 4)) {
                        self.g_RIM_6489.r().seti(i_5_9488, 2);;
                    } else {
                        if (((self.g_MT_6485.r().geti(i_5_9488) != 0) && ((self.g_MT_6485.r().geti(i_5_9488) == 10) || (self.g_MT_6485.r().geti(i_5_9488) == 14))) && !(self.g_MT_6485.r().geti((i_5_9488 - 128)) != 0)) {
                            self.g_RIM_6489.r().seti(i_5_9488, 1);;
                        }
                    }
                    if ((self.g_SN_6486.r().get(i_5_9488) < 1.2) && (self.g_SN_6486.r().get((i_5_9488 - 128)) > 1.2)) {
                        let _ = self.g_TOPS_6490.r().at(x_5_9481).push((y_3_9477 as f64));
                    }
                }
                y_3_9477 = y_3_9477 + 1;
            }
            x_5_9481 = x_5_9481 + 1;
        }
    }

    fn f_fbm_947(&self, x_6625: f64, y_6626: f64, p_6627: i64) -> f64 {
        return (((self.f_pn_945_0(x_6625, y_6626, p_6627) * 0.56) + (self.f_pn_945_0(((x_6625 * 2.0) + 7.0), ((y_6626 * 2.0) + 3.0), (p_6627 * 2)) * 0.29)) + (self.f_pn_945_0(((x_6625 * 4.0) + 3.0), ((y_6626 * 4.0) + 9.0), (if ((p_6627 * 4) > 64) { 64 } else { (p_6627 * 4) })) * 0.15));
    }

    fn f_cmap_958(&self) -> R<S18> {
        return R::new(S18 { d_: JC::new((Ta::<f32>::new(((192 * 40) as f64))).fill(-1.0, f64::NAN, f64::NAN)), v_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(((192 * 40) as f64)), Ta::<f32>::new(((192 * 40) as f64)), Ta::<f32>::new(((192 * 40) as f64))])) });
    }

    fn f_sheet9_960(&self, f_6717: &FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + '_>) -> R<S18> {
        let mut m_6718: R<S18> = <R<S18>>::u();
        let mut x_6719: i64 = 0;
        let mut y_6720: i64 = 0;
        let mut i_6721: i64 = 0;
        let mut q_6722: [f64; 2] = <[f64; 2]>::u();
        let mut j_6723: i64 = 0;
        m_6718 = self.f_cmap_958();
        y_6720 = 0;;
        'l1: while (y_6720 < 40) {
            x_6719 = 0;;
            'l2: while (x_6719 < 192) {
                i_6721 = ((y_6720 * 192) + x_6719);;
                q_6722 = (f_6717.f())(self, (x_6719 as f64), (y_6720 as f64));;
                { let t0 = m_6718.d_.get(); let t1 = i_6721; let t2 = self.f_clamp_2_0(q_6722[0], (-1), 1); t0.set(t1, t2); };
                j_6723 = 0;;
                'l3: while (j_6723 < 3) {
                    { let t3 = (m_6718.v_.r().get(j_6723)); let t4 = i_6721; let t5 = self.f_clamp_2_2((q_6722[1] + (if (j_6723 == 1) { ((((y_6720 as f64) / 40.0) - 0.45) * 0.34) } else { 0.0 })), 0.02, 0.99); t3.set(t4, t5); };
                    j_6723 = j_6723 + 1;
                }
                x_6719 = x_6719 + 1;
            }
            y_6720 = y_6720 + 1;
        }
        return m_6718.clone();
    }

    fn f_smooth01_150_0(&self, p_1388: i64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0((((p_1388 as f64) - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_heap9_959(&self, m_6693: &R<S18>, E_6694: &Arr<[f64; 4]>, base_6695: f64, sd_6696: i64, wr_6697: f64, soft9_6698: f64, wv_6699: f64) -> R<S18> {
        let mut w_6700: i64 = 0;
        let mut n_6701: i64 = 0;
        let mut z_6702: Ta<f32> = <Ta<f32>>::u();
        let mut e_6703: Ta<f32> = <Ta<f32>>::u();
        let mut x_6704: i64 = 0;
        let mut y_6705: i64 = 0;
        let mut i_6706: i64 = 0;
        let mut j_6707: i64 = 0;
        let mut k9_6708: i64 = 0;
        let mut p_6709: [f64; 4] = <[f64; 4]>::u();
        let mut u_6710: f64 = f64::NAN;
        let mut v_6711: f64 = f64::NAN;
        let mut r_6712: f64 = f64::NAN;
        let mut a_6713: f64 = f64::NAN;
        let mut b_6714: f64 = f64::NAN;
        let mut q_6715: f64 = f64::NAN;
        let mut z2_6716: Ta<f32> = <Ta<f32>>::u();
        let mut y_2_9522: i64 = 0;
        let mut y_3_9523: i64 = 0;
        let mut x_3_9525: i64 = 0;
        let mut x_4_9526: i64 = 0;
        let mut a_3_9528: f64 = f64::NAN;
        let mut b_3_9530: f64 = f64::NAN;
        let mut i_3_9532: i64 = 0;
        let mut i_4_9533: i64 = 0;
        let mut j_3_9535: i64 = 0;
        let mut u_3_9538: f64 = f64::NAN;
        let mut v_3_9540: f64 = f64::NAN;
        let mut r_2_9541: f64 = f64::NAN;
        let mut r_4_9543: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9545: f64 = f64::NAN;
        let mut q_4_9546: f64 = f64::NAN;
        w_6700 = 192;
        n_6701 = (192 * 40);
        z_6702 = Ta::<f32>::new((n_6701 as f64));
        e_6703 = Ta::<f32>::new((n_6701 as f64));
        y_6705 = 0;;
        'l1: while (y_6705 < 40) {
            x_6704 = 0;;
            'l2: while (x_6704 < w_6700) {
                a_6713 = (((x_6704 as f64) + ((self.f_fbm_947((((x_6704 as f64) * 0.17) + (sd_6696 as f64)), (((y_6705 as f64) * 0.19) + (sd_6696 as f64)), 64) - 0.5) * wr_6697)) + (((self.f_n2_946((((x_6704 as f64) * 0.42) + (sd_6696 as f64)), ((y_6705 as f64) * 0.46)) - 0.5) * wr_6697) * 0.42));;
                b_6714 = ((y_6705 as f64) + (((self.f_fbm_947(((((x_6704 as f64) * 0.15) + 9.0) + (sd_6696 as f64)), (((y_6705 as f64) * 0.2) + 5.0), 64) - 0.5) * wr_6697) * 0.8));;
                i_6706 = ((y_6705 * w_6700) + x_6704);;
                e_6703.seti(i_6706, (-1));;
                j_6707 = 0;;
                'l3: while (j_6707 < E_6694.len()) {
                    p_6709 = E_6694.get(j_6707);;
                    u_6710 = (a_6713 - p_6709[0]);;
                    if (u_6710 > ((w_6700 as f64) / 2.0)) {
                        u_6710 = (u_6710 - (w_6700 as f64));;
                    }
                    if (u_6710 < (((-w_6700) as f64) / 2.0)) {
                        u_6710 = (u_6710 + (w_6700 as f64));;
                    }
                    u_6710 = (u_6710 / p_6709[2]);;
                    v_6711 = ((b_6714 - p_6709[1]) / p_6709[3]);;
                    r_6712 = ((u_6710 * u_6710) + (v_6711 * v_6711));;
                    if (r_6712 < 1.0) {
                        q_6715 = (m::sqrt((1.0 - r_6712)) * m::min(p_6709[2], p_6709[3]));;
                        if (q_6715 > z_6702.get(i_6706)) {
                            z_6702.set(i_6706, q_6715);;
                        }
                    }
                    r_2_9541 = (((1.0 - m::sqrt(r_6712)) * m::min(p_6709[2], p_6709[3])) * soft9_6698);;
                    if (r_2_9541 > e_6703.get(i_6706)) {
                        e_6703.set(i_6706, r_2_9541);;
                    }
                    j_6707 = j_6707 + 1;
                }
                q_3_9545 = (((base_6695 - (y_6705 as f64)) + ((self.f_n2_946((((x_6704 as f64) * 0.12) + (sd_6696 as f64)), 3.0) - 0.5) * 1.6)) * 0.9);;
                if (q_3_9545 < e_6703.get(i_6706)) {
                    e_6703.set(i_6706, q_3_9545);;
                }
                x_6704 = x_6704 + 1;
            }
            y_6705 = y_6705 + 1;
        }
        k9_6708 = 0;;
        'l4: while (k9_6708 < 2) {
            z2_6716 = Ta::<f32>::new((n_6701 as f64));
            y_2_9522 = 0;;
            'l5: while (y_2_9522 < 40) {
                x_3_9525 = 0;;
                'l6: while (x_3_9525 < w_6700) {
                    i_3_9532 = ((y_2_9522 * w_6700) + x_3_9525);;
                    z2_6716.set(i_3_9532, ((((((z_6702.get(i_3_9532) * 2.0) + z_6702.getf((((y_2_9522 * w_6700) as f64) + (((x_3_9525 + 1) as f64) % (w_6700 as f64))))) + z_6702.getf((((y_2_9522 * w_6700) as f64) + ((((x_3_9525 + w_6700) - 1) as f64) % (w_6700 as f64))))) + z_6702.get((((40 - 1).min((y_2_9522 + 1)) * w_6700) + x_3_9525))) + z_6702.get(((0.max((y_2_9522 - 1)) * w_6700) + x_3_9525))) / 6.0));;
                    x_3_9525 = x_3_9525 + 1;
                }
                y_2_9522 = y_2_9522 + 1;
            }
            z_6702 = z2_6716.clone();;
            k9_6708 = k9_6708 + 1;
        }
        y_3_9523 = 0;;
        'l7: while (y_3_9523 < 40) {
            x_4_9526 = 0;;
            'l8: while (x_4_9526 < w_6700) {
                'c8: {
                    i_4_9533 = ((y_3_9523 * w_6700) + x_4_9526);;
                    if (e_6703.get(i_4_9533) <= m_6693.d_.r().get(i_4_9533)) {
                        break 'c8;
                    }
                    m_6693.d_.r().set(i_4_9533, m::min(1.0, e_6703.get(i_4_9533)));;
                    u_3_9538 = (z_6702.getf((((y_3_9523 * w_6700) as f64) + ((((x_4_9526 + w_6700) - 1) as f64) % (w_6700 as f64)))) - z_6702.getf((((y_3_9523 * w_6700) as f64) + (((x_4_9526 + 1) as f64) % (w_6700 as f64)))));;
                    v_3_9540 = (z_6702.get(((0.max((y_3_9523 - 1)) * w_6700) + x_4_9526)) - z_6702.get((((40 - 1).min((y_3_9523 + 1)) * w_6700) + x_4_9526)));;
                    q_4_9546 = m::sqrt((((u_3_9538 * u_3_9538) + (v_3_9540 * v_3_9540)) + 1.7));;
                    u_3_9538 = (u_3_9538 / q_4_9546);;
                    v_3_9540 = (v_3_9540 / q_4_9546);;
                    a_3_9528 = (1.3 / q_4_9546);;
                    j_3_9535 = 0;;
                    'l9: while (j_3_9535 < 3) {
                        r_4_9543 = self.g_LD_6507.get(j_3_9535);;
                        b_3_9530 = ((0.36 + (0.62 * (((u_3_9538 * r_4_9543[0]) + (v_3_9540 * r_4_9543[1])) + ((a_3_9528 * r_4_9543[2]) * 0.7)))) + ((self.f_fbm_947((((x_4_9526 as f64) * 0.09) + (sd_6696 as f64)), ((y_3_9523 as f64) * 0.12), 64) - 0.5) * 0.16));;
                        if (j_3_9535 != 1) {
                            b_3_9530 = (b_3_9530 - (0.42 * self.f_smooth01_150_0(y_3_9523, (base_6695 - { let t0 = wv_6699; if tr(t0) { t0 } else { 7.0 } }), base_6695)));;
                        } else {
                            b_3_9530 = (b_3_9530 - (0.1 * self.f_smooth01_150_0(y_3_9523, (base_6695 - 5.0), base_6695)));;
                        }
                        { let t1 = (m_6693.v_.r().get(j_3_9535)); let t2 = i_4_9533; let t3 = self.f_clamp_2_2(b_3_9530, 0.02, 0.99); t1.set(t2, t3); };
                        j_3_9535 = j_3_9535 + 1;
                    }
                    m_6693.v_.r().at(1).set(i_4_9533, ((m_6693.v_.r().at(1).get(i_4_9533) * 0.2) + (m_6693.v_.r().at(0).get(i_4_9533) * 0.8)));;
                }
                x_4_9526 = x_4_9526 + 1;
            }
            y_3_9523 = y_3_9523 + 1;
        }
        return m_6693.clone();
    }

    fn f_deck_962(&self, sx_6725: i64, sy_6726: f64, sl_6727: f64, lo_6728: f64, k9_6729: f64, sd_6730: i64) -> FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + 'static> {
        return { let sl_6727 = sl_6727.clone(); let sx_6725 = sx_6725.clone(); let sd_6730 = sd_6730.clone(); let sy_6726 = sy_6726.clone(); let lo_6728 = lo_6728.clone(); let k9_6729 = k9_6729.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6731: f64 = a0_; let mut y_6732: f64 = a1_;         let mut a_6733: f64 = f64::NAN;
        a_6733 = ((w_.f_pn_945_0(((((x_6731 + (y_6732 * sl_6727)) * (sx_6725 as f64)) / 192.0) + (sd_6730 as f64)), ((y_6732 * sy_6726) + (sd_6730 as f64)), sx_6725) * 0.62) + (w_.f_pn_945_0((((((x_6731 + (y_6732 * sl_6727)) * (sx_6725 as f64)) * 3.0) / 192.0) + 5.0), (((y_6732 * sy_6726) * 2.1) + (sd_6730 as f64)), (sx_6725 * 3)) * 0.38));
        return [1.0, ((lo_6728 + ((a_6733 - 0.5) * k9_6729)) + ((y_6732 / 40.0) * 0.16))];
 } }); FnV::of(r_) };
    }

    fn f_smooth01_150_1(&self, p_1388: f64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_pn_945_1(&self, x_6612: f64, y_6613: i64, p_6614: i64) -> f64 {
        let mut i_6615: i64 = 0;
        let mut j_6616: i64 = 0;
        let mut f_6617: f64 = f64::NAN;
        let mut g_6618: i64 = 0;
        let mut a_6619: f64 = f64::NAN;
        let mut b_6620: i64 = 0;
        let mut u_6621: f64 = f64::NAN;
        let mut v_6622: f64 = f64::NAN;
        let mut i_2_9463: f64 = f64::NAN;
        let mut j_2_9464: i64 = 0;
        let mut f_2_9465: f64 = f64::NAN;
        let mut g_2_9466: i64 = 0;
        i_6615 = i64f(m::floor(x_6612));
        j_6616 = y_6613;
        f_6617 = (x_6612 - (i_6615 as f64));
        g_6618 = (y_6613 - j_6616);
        f_2_9465 = ((f_6617 * f_6617) * (3.0 - (2.0 * f_6617)));;
        g_2_9466 = ((g_6618 * g_6618) * (3 - (2 * g_6618)));;
        i_2_9463 = ((((i_6615 as f64) % (p_6614 as f64)) + (p_6614 as f64)) % (p_6614 as f64));;
        a_6619 = ((i_2_9463 + 1.0) % (p_6614 as f64));;
        b_6620 = i32i(i32i((i32i((j_6616 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9464 = i32i(i32i((i32i(j_6616) & i32i(63))) << (6 & 31));;
        u_6621 = self.g_NV_6473.r().getf(((j_2_9464 as f64) + i_2_9463));
        v_6622 = self.g_NV_6473.r().getf(((b_6620 as f64) + i_2_9463));
        u_6621 = (u_6621 + ((self.g_NV_6473.r().getf(((j_2_9464 as f64) + a_6619)) - u_6621) * f_2_9465));;
        v_6622 = (v_6622 + ((self.g_NV_6473.r().getf(((b_6620 as f64) + a_6619)) - v_6622) * f_2_9465));;
        return (u_6621 + ((v_6622 - u_6621) * (g_2_9466 as f64)));
    }

    fn f_smooth01_150_2(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_skies9_961(&self) {
        if (self.g_CM_6505.len() != 0) {
            return;
        }
        {  let t0 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6734: f64 = a0_; let mut y_6735: f64 = a1_;         let mut a_6736: f64 = f64::NAN;
        let mut e_6737: f64 = f64::NAN;
        a_6736 = w_.f_fbm_947((((x_6734 + (y_6735 * 2.2)) * 6.0) / 192.0), ((y_6735 * 0.3) + 12.0), 6);
        e_6737 = m::min(m::min(1.0, (y_6735 / 3.0)), ((17.0 - y_6735) / 6.0));
        return [((((a_6736 - 0.62) * 3.0) * e_6737) - (1.0 - e_6737)), 0.8];
 } }); FnV::of(r_) }); self.g_CM_6505.set(0, t0); };
        {  let t1 = self.f_heap9_959(&self.f_heap9_959(&self.f_cmap_958(), &Arr::<[f64; 4]>::of(vec![[30.0, 17.0, 19.0, 5.0], [22.0, 12.0, 9.0, 6.4], [36.0, 9.6, 8.0, 6.0], [44.0, 14.6, 9.0, 4.0], [12.0, 18.0, 7.0, 3.0]]), 20.6, 41, 5.0, 0.8, f64::NAN), &Arr::<[f64; 4]>::of(vec![[104.0, 10.0, 13.0, 3.6], [98.0, 7.4, 6.0, 3.6], [112.0, 9.0, 6.0, 3.0]]), 12.6, 57, 4.4, 0.8, f64::NAN); self.g_CM_6505.set(1, t1); };
        {  let t2 = self.f_heap9_959(&self.g_CM_6505.get(1), &Arr::<[f64; 4]>::of(vec![[152.0, 21.0, 16.0, 4.0], [146.0, 17.4, 7.0, 5.0], [161.0, 18.6, 8.0, 3.8]]), 24.0, 63, 5.0, 0.8, f64::NAN); self.g_CM_6505.set(1, t2); };
        {  let t3 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6738: f64 = a0_; let mut y_6739: f64 = a1_;         let mut q_6740: f64 = f64::NAN;
        let mut a_6741: f64 = f64::NAN;
        let mut e_6742: f64 = f64::NAN;
        q_6740 = (x_6738 - (y_6739 * 1.9));
        a_6741 = ((w_.f_pn_945_0(((q_6740 * 4.0) / 192.0), ((y_6739 * 0.3) + 17.0), 4) * 0.62) + (w_.f_pn_945_0((((q_6740 * 12.0) / 192.0) + 3.0), (y_6739 * 0.7), 12) * 0.38));
        e_6742 = m::min(1.0, ((22.0 - y_6739) / 7.0));
        return [((((a_6741 - 0.57) * 4.2) * e_6742) - (1.0 - e_6742)), (0.6 + ((a_6741 - 0.5) * 1.2))];
 } }); FnV::of(r_) }); self.g_CM_6505.set(2, t3); };
        {  let t4 = self.f_sheet9_960(&self.f_deck_962(3, 0.17, 1.2, 0.56, 0.9, 15)); self.g_CM_6505.set(3, t4); };
        {  let t5 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { {          return [0.5, 0.7];
 } }); FnV::of(r_) }); self.g_CM_6505.set(4, t5); };
        {  let t6 = self.f_sheet9_960(&self.f_deck_962(4, 0.2, (-1.6), 0.42, 1.0, 27)); self.g_CM_6505.set(5, t6); };
        {  let t7 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6743: f64 = a0_; let mut y_6744: f64 = a1_;         let mut a_6745: f64 = f64::NAN;
        let mut b_6746: f64 = f64::NAN;
        a_6745 = w_.f_pn_945_0(((x_6743 * 5.0) / 192.0), ((y_6744 * 0.06) + 13.0), 5);
        b_6746 = w_.f_pn_945_0((((x_6743 * 19.0) / 192.0) + 2.0), ((y_6744 * 0.05) + 8.0), 19);
        return [1.0, (((0.34 + ((a_6745 - 0.5) * 0.7)) + (((b_6746 - 0.5) * 0.26) * w_.f_smooth01_150_1(y_6744, 6, 24))) + (0.24 * w_.f_smooth01_150_1(y_6744, 18, 36)))];
 } }); FnV::of(r_) }); self.g_CM_6505.set(6, t7); };
        {  let t8 = self.f_heap9_959(&self.f_cmap_958(), &Arr::<[f64; 4]>::of(vec![[88.0, 8.0, 34.0, 8.0], [72.0, 3.0, 14.0, 8.0], [104.0, 2.0, 20.0, 9.0], [58.0, 10.0, 12.0, 4.0], [128.0, 8.0, 16.0, 7.0]]), 15.4, 71, 6.0, 0.7, 8.0); self.g_CM_6505.set(7, t8); };
        {  let t9 = self.f_sheet9_960(&self.f_deck_962(4, 0.28, 2.4, 0.44, 0.85, 39)); self.g_CM_6505.set(8, t9); };
        {  let t10 = self.f_sheet9_960(&self.f_deck_962(3, 0.12, (-1.4), 0.6, 0.7, 53)); self.g_CM_6505.set(9, t10); };
        {  let t11 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6747: f64 = a0_; let mut y_6748: f64 = a1_;         let mut a_6749: f64 = f64::NAN;
        let mut e_6750: f64 = f64::NAN;
        a_6749 = ((w_.f_pn_945_0((((x_6747 * 4.0) / 192.0) + 1.0), ((y_6748 * 0.5) + 23.0), 4) * 0.7) + (w_.f_pn_945_0(((x_6747 * 12.0) / 192.0), (y_6748 * 0.9), 12) * 0.3));
        e_6750 = (1.0 - (m::abs((y_6748 - 27.0)) / 3.4));
        return [((((a_6749 - 0.58) * 4.0) * e_6750) - m::max(0.0, (1.0 - (e_6750 * 2.0)))), 0.5];
 } }); FnV::of(r_) }); self.g_CM_6505.set(10, t11); };
        {  let t12 = self.f_sheet9_960(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6751: f64 = a0_; let mut y_6752: f64 = a1_;         let mut hem_6753: f64 = f64::NAN;
        let mut wv_6754: f64 = f64::NAN;
        let mut u2_6755: f64 = f64::NAN;
        let mut a_6756: f64 = f64::NAN;
        hem_6753 = ((((24.5 + (3.4 * m::sin((((x_6751 + 20.0) * 6.283185307179586) / 192.0)))) + ((w_.f_pn_945_1(((x_6751 * 12.0) / 192.0), 12, 12) - 0.5) * 5.0)) + ((w_.f_hsh_84_0(((i64f(m::floor((x_6751 / 3.0))) as f64) * 3.7)) - 0.5) * 3.4)) + ((w_.f_hsh_84_0((x_6751 * 1.9)) - 0.5) * 1.8));
        wv_6754 = ((w_.f_pn_945_0(((x_6751 * 4.0) / 192.0), ((y_6752 * 0.1) + 7.0), 4) - 0.5) * 12.0);
        u2_6755 = ((y_6752 + (10.0 * m::sin((((x_6751 * 6.283185307179586) / 192.0) + 2.0)))) + wv_6754);
        a_6756 = ((w_.f_pn_945_0((((x_6751 * 4.0) / 192.0) + 13.0), (u2_6755 * 0.15), 4) * 0.7) + (w_.f_pn_945_0((((x_6751 * 12.0) / 192.0) + 3.0), ((u2_6755 * 0.3) + 15.0), 12) * 0.3));
        return [((hem_6753 - y_6752) * 0.9), ((0.46 + ((a_6756 - 0.5) * 1.3)) - (0.18 * w_.f_smooth01_150_2(y_6752, (hem_6753 - 7.0), (hem_6753 - 1.0))))];
 } }); FnV::of(r_) }); self.g_CM_6505.set(11, t12); };
    }

    fn f_near_948(&self, a_6628: f64, b_6629: f64, r_6630: f64) -> f64 {
        return (a_6628 + self.f_clamp_2_2((b_6629 - a_6628), (-r_6630), r_6630));
    }

    fn f_go_1014(&self, n_7242: Sym, to_7243: f64, r_7244: f64, d_7245: f64, fresh_7233: bool, S_7231: &R<S8>, dt_7237: f64) {
        if fresh_7233 {
            S_7231.ds(n_7242, to_7243);;
        } else {
            if (S_7231.d[2].get() > d_7245) {
                { let t0 = n_7242; let t1 = self.f_near_948(S_7231.dg(n_7242), to_7243, (r_7244 * dt_7237)); S_7231.ds(t0, t1); };
            }
        }
    }

    fn f_clock_1013(&self, k_7230: &R<S12>, S_7231: &R<S8>, on_7232: f64, fresh_7233: bool) {
        let mut i_7234: i64 = 0;
        let mut e_7235: f64 = f64::NAN;
        let mut w_7236: Ta<f64> = <Ta<f64>>::u();
        let mut dt_7237: f64 = f64::NAN;
        let mut v_7238: f64 = f64::NAN;
        let mut td_7239: i64 = 0;
        let mut z_7240: f64 = f64::NAN;
        let mut z_2_9791: bool = false;
        let mut i_2_9792: i64 = 0;
        let mut i_3_9793: i64 = 0;
        let mut i_4_9794: i64 = 0;
        let mut v_2_9795: f64 = f64::NAN;
        e_7235 = (1.0 - m::exp(((-k_7230.dt_.get()) * 0.5)));
        w_7236 = S_7231.w_.get();
        dt_7237 = k_7230.dt_.get();
        z_7240 = 0.0;
        i_7234 = 0;;
        'l1: while (i_7234 < 12) {
            { let t0 = S_7231.v_.get(); let t1 = i_7234; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7234 as f64) == on_7232) { 1 } else { 0 }) as f64) - S_7231.v_.r().get(i_7234)) * e_7235)); t0.set(t1, t3);  };
            { let t4 = i_7234; let t5 = w_7236.get(t4); let t6 = (t5 + ((S_7231.v_.r().get(i_7234) - w_7236.get(i_7234)) * e_7235)); w_7236.set(t4, t6);  };
            if ((w_7236.get(i_7234) < 0.0015) && ((i_7234 as f64) != on_7232)) {
                w_7236.seti(i_7234, 0);;
            }
            z_7240 = (z_7240 + w_7236.get(i_7234));;
            i_7234 = i_7234 + 1;
        }
        i_2_9792 = 0;;
        'l2: while (i_2_9792 < 12) {
            { let t7 = i_2_9792; let t8 = w_7236.get(t7); let t9 = (t8 / z_7240); w_7236.set(t7, t9);  };
            i_2_9792 = i_2_9792 + 1;
        }
        {  let t10 = S_7231.d[3].get(); let t11 = (t10 + ((k_7230.el_.get() - S_7231.d[3].get()) * (1.0 - m::exp(((-dt_7237) * 0.35))))); S_7231.d[3].set(t11);  };
        k_7230.el_.set(S_7231.d[3].get());;
        td_7239 = (if (k_7230.el_.get() > (if (S_7231.d[1].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7230.el_.get() > (if (S_7231.d[1].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        S_7231.d[1].set((td_7239 as f64));;
        {  let t12 = self.f_clamp_2_0(((k_7230.el_.get() - 0.12) / 0.5), 0, 1); k_7230.dw_.set(t12); };
        if (k_7230.dw_.get() > 0.996) {
            k_7230.dw_.set(1.0);;
        }
        if (k_7230.dw_.get() < 0.004) {
            k_7230.dw_.set(0.0);;
        }
        {  let t13 = (if (k_7230.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7230.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7230.nW_.set(t13); };
        if (k_7230.nW_.get() > 0.996) {
            k_7230.nW_.set(1.0);;
        }
        k_7230.uW_.set(((1.0 - k_7230.dw_.get()) - k_7230.nW_.get()));;
        self.f_go_1014(Sym(137), self.g_COV_6581.getf(on_7232), 0.085, (if ((on_7232 > 6.0) && (on_7232 < 10.0)) { 5.0 } else { 2.5 }), fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(138), self.g_FWS_6582.getf(on_7232), 0.09, 4.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(139), self.g_WET_6583.getf(on_7232), 0.1, 4.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(140), self.g_WIN_6584.getf(on_7232), 0.15, 0.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(141), self.g_ICE_6588.getf(on_7232), 0.08, 4.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(142), self.g_SMK_6586.getf(on_7232), 0.12, 0.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(143), self.g_DRP_6587.getf(on_7232), 0.12, 4.0, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(144), ((if (on_7232 == 7.0) { 1 } else { 0 }) as f64), (if (on_7232 == 7.0) { 0.12 } else { 0.09 }), (if (on_7232 == 7.0) { 5.0 } else { 1.5 }), fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(145), ((if (on_7232 == 4.0) { 1 } else { 0 }) as f64), 0.13, 0.5, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(146), self.g_FDN_6593.getf(on_7232), 0.1, 0.5, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(147), ((if (on_7232 == 11.0) { 1 } else { 0 }) as f64), 0.7, 2.5, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(148), self.g_LPV_6595.getf(on_7232), 0.12, 0.5, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(149), ((if (on_7232 == 2.0) { 1 } else { 0 }) as f64), 0.15, 0.5, fresh_7233, &S_7231, dt_7237);
        v_7238 = (self.g_FLV_6591.getf(on_7232) + (m::sin(((k_7230.t_.get() * 0.26) + 1.0)) * self.g_FAM_6592.getf(on_7232)));;
        if fresh_7233 {
            S_7231.d[13].set(v_7238);;
        }
        {  let t14 = self.f_near_948(S_7231.d[13].get(), v_7238, (dt_7237 * 2.4)); S_7231.d[13].set(t14); };
        v_2_9795 = (self.g_LPL_6594.getf(on_7232) + (m::sin(((k_7230.t_.get() * 0.3) + 2.0)) * self.g_LAM_6596.getf(on_7232)));;
        if fresh_7233 {
            S_7231.d[14].set(v_2_9795);;
        }
        {  let t15 = self.f_near_948(S_7231.d[14].get(), v_2_9795, (dt_7237 * 3.0)); S_7231.d[14].set(t15); };
        self.f_go_1014(Sym(150), (if (td_7239 > 0) { 1.0 } else { self.g_LMP_6585.getf(on_7232) }), 0.13, 1.5, fresh_7233, &S_7231, dt_7237);
        self.f_go_1014(Sym(151), (if (td_7239 == 2) { 1.0 } else { (if (td_7239 == 1) { (if (((on_7232 > 2.0) && (on_7232 != 7.0)) && (on_7232 != 10.0)) { 1.0 } else { 0.6 }) } else { (if ((on_7232 == 11.0) || (on_7232 == 6.0)) { 0.5 } else { 0.0 }) }) }), 0.16, 1.0, fresh_7233, &S_7231, dt_7237);
        {  let t16 = S_7231.d[21].get(); let t17 = (t16 + (dt_7237 * (0.55 + (S_7231.d[7].get() * 1.5)))); S_7231.d[21].set(t17);  };
        {  let t18 = S_7231.d[22].get(); let t19 = (t18 - (dt_7237 * (4.6 + (S_7231.d[7].get() * 7.0)))); S_7231.d[22].set(t19);  };
        if (S_7231.d[22].get() < -400.0) {
            {  let t20 = S_7231.d[22].get(); let t21 = (t20 + 400.0); S_7231.d[22].set(t21);  };
        }
        {  let t22 = S_7231.d[23].get(); let t23 = (t22 + (dt_7237 * (0.07 + (S_7231.d[7].get() * 0.2)))); S_7231.d[23].set(t23);  };
        i_3_9793 = 0;;
        'l3: while (i_3_9793 < 12) {
            { let t24 = S_7231.cx_.get(); let t25 = i_3_9793; let t26 = t24.get(t25); let t27 = (t26 + (dt_7237 * self.g_CDF_6522.get(i_3_9793))); t24.set(t25, t27);  };
            i_3_9793 = i_3_9793 + 1;
        }
        {  let t28 = ((1.0 - self.f_smooth01_150_2(S_7231.d[19].get(), 0.3, 0.95)) * (0.8 + (S_7231.d[5].get() * 1.5))); S_7231.d[38].set(t28); };
        {  let t29 = S_7231.d[36].get(); let t30 = (t29 + (((dt_7237 * 4.2) * (1.0 - self.f_smooth01_150_2(S_7231.d[19].get(), 0.3, 0.95))) * (1.0 + (S_7231.d[5].get() * 0.5)))); S_7231.d[36].set(t30);  };
        {  let t31 = S_7231.d[35].get(); let t32 = (t31 - ((dt_7237 * S_7231.d[38].get()) * 1.05)); S_7231.d[35].set(t32);  };
        if (S_7231.d[35].get() < (-6.283185307179586)) {
            {  let t33 = S_7231.d[35].get(); let t34 = (t33 + 6.283185307179586); S_7231.d[35].set(t34);  };
        }
        {  let t35 = S_7231.d[37].get(); let t36 = (t35 + ((dt_7237 * S_7231.d[38].get()) * 2.6)); S_7231.d[37].set(t36);  };
        if (S_7231.d[37].get() > 48.0) {
            {  let t37 = S_7231.d[37].get(); let t38 = (t37 - 48.0); S_7231.d[37].set(t38);  };
        }
        {  let t39 = S_7231.d[40].get(); let t40 = (t39 + (dt_7237 * 2.5)); S_7231.d[40].set(t40);  };
        S_7231.d[39].set((((-(m::max(0.0, (S_7231.d[7].get() - 0.35)))) * 0.16) + ((m::sin(S_7231.d[40].get()) * m::max(0.0, (S_7231.d[7].get() - 0.3))) * 0.46)));;
        z_2_9791 = ((((((on_7232 == 0.0) || (on_7232 == 1.0)) || (on_7232 == 3.0)) || (on_7232 == 7.0)) || (on_7232 == 10.0)) || (on_7232 == 9.0));;
        if (S_7231.d[41].get() > 0.0) {
            {  let t41 = S_7231.d[41].get(); let t42 = (t41 + (dt_7237 / 9.0)); S_7231.d[41].set(t42);  };
            if (S_7231.d[41].get() >= 1.0) {
                S_7231.d[41].set(0.0);;
                S_7231.d[42].set(15.0);;
            }
        } else {
            if z_2_9791 {
                {  let t43 = S_7231.d[42].get(); let t44 = (t43 - dt_7237); S_7231.d[42].set(t44);  };
                if (S_7231.d[42].get() < 0.0) {
                    S_7231.d[41].set(0.001);;
                }
            }
        }
        k_7230.clr_.set(0.0);;
        k_7230.shade_.set(0.0);;
        k_7230.sheen_.set(0.0);;
        i_4_9794 = 0;;
        'l4: while (i_4_9794 < 12) {
            {  let t45 = k_7230.clr_.get(); let t46 = (t45 + (w_7236.get(i_4_9794) * self.g_CLR_6589.get(i_4_9794))); k_7230.clr_.set(t46);  };
            {  let t47 = k_7230.shade_.get(); let t48 = (t47 + (w_7236.get(i_4_9794) * self.g_SHD_6590.get(i_4_9794))); k_7230.shade_.set(t48);  };
            {  let t49 = k_7230.sheen_.get(); let t50 = (t49 + (w_7236.get(i_4_9794) * self.g_SHV_6597.get(i_4_9794))); k_7230.sheen_.set(t50);  };
            i_4_9794 = i_4_9794 + 1;
        }
        {  let t51 = k_7230.shade_.get(); let t52 = (t51 * (1.0 - (0.4 * k_7230.nW_.get()))); k_7230.shade_.set(t52);  };
        {  let t53 = k_7230.sheen_.get(); let t54 = (t53 * (0.95 - (0.45 * k_7230.nW_.get()))); k_7230.sheen_.set(t54);  };
        k_7230.sun_.set((k_7230.uW_.get() * k_7230.clr_.get()));;
        k_7230.moon_.set((k_7230.nW_.get() * m::max(0.0, (k_7230.clr_.get() - (w_7236.get(10) * 0.7)))));;
    }

    fn f_tints_970(&self, k_6757: &R<S12>, w_6758: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_6759: i64 = 0;
        let mut j_6760: i64 = 0;
        let mut n_6761: i64 = 0;
        let mut q_6762: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6763: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6764: [f64; 3] = <[f64; 3]>::u();
        let mut b_6765: [f64; 3] = <[f64; 3]>::u();
        let mut c_6766: [f64; 3] = <[f64; 3]>::u();
        Q_6763 = Arr::<Arr<f64>>::of(vec![]);
        j_6760 = 0;;
        'l1: while (j_6760 < 16) {
            q_6762 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 1e-7; q_6762.set(2, t2); t2 }; q_6762.set(1, t1); t1 }; q_6762.set(0, t0); };
            i_6759 = 0;;
            'l2: while (i_6759 < 12) {
                if (w_6758.get(i_6759) > 0.002) {
                    a_6764 = self.g_PD_6466.at(i_6759).get(j_6760);;
                    b_6765 = self.g_PU_6467.at(i_6759).get(j_6760);;
                    c_6766 = self.g_PN_6468.at(i_6759).get(j_6760);;
                    n_6761 = 0;;
                    'l3: while (n_6761 < 3) {
                        { let t3 = n_6761; let t4 = q_6762.get(t3); let t5 = (t4 + (w_6758.get(i_6759) * (((vg(&a_6764, n_6761) * k_6757.dw_.get()) + (vg(&b_6765, n_6761) * k_6757.uW_.get())) + (vg(&c_6766, n_6761) * k_6757.nW_.get())))); q_6762.set(t3, t5);  };
                        n_6761 = n_6761 + 1;
                    }
                }
                i_6759 = i_6759 + 1;
            }
            Q_6763.set(j_6760, q_6762.clone());;
            j_6760 = j_6760 + 1;
        }
        return Q_6763.clone();
    }

    fn f_mix_615(&self, a_4139: &Arr<f64>, b_4140: &Arr<f64>, t_4141: f64) -> Arr<f64> {
        let mut a_4139 = a_4139.clone();
        let mut b_4140 = b_4140.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4139.get(0) + ((b_4140.get(0) - a_4139.get(0)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(1) + ((b_4140.get(1) - a_4139.get(1)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(2) + ((b_4140.get(2) - a_4139.get(2)) * t_4141)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4199: &R<S12>, d_4200: &Arr<f64>, u_4201: &Arr<f64>, n_4202: &Arr<f64>) -> Arr<f64> {
        return (if (k_4199.el_.get() >= 0.12) { self.f_mix_615(&u_4201, &d_4200, self.f_clamp_2_0(((k_4199.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4202, &u_4201, self.f_clamp_2_0(((k_4199.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_nq_972(&self, k_6774: &R<S12>, h_6775: &Arr<f64>) -> Arr<f64> {
        let mut q_6776: Arr<f64> = <Arr<f64>>::u();
        let mut c_6777: Arr<f64> = <Arr<f64>>::u();
        let mut v_6778: i64 = 0;
        let mut l_6779: f64 = f64::NAN;
        let mut q_2_9561: Arr<f64> = <Arr<f64>>::u();
        q_6776 = k_6774.tc_.r().get(ckey(&h_6775.clone().slice(f64::NAN, f64::NAN).arr3()));
        l_6779 = k_6774.wl_.get();
        if (q_6776.clone().some() && (l_6779 == 0.0)) {
            return q_6776.clone();
        }
        c_6777 = self.f_C_1(&h_6775);;
        q_2_9561 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        v_6778 = 0;;
        'l1: while (v_6778 < 3) {
            q_2_9561.set(v_6778, ((c_6777.get(v_6778) * k_6774.M_.r().get(v_6778)) + k_6774.A_.r().get(v_6778)));;
            if (l_6779 > 0.0) {
                { let t0 = v_6778; let t1 = q_2_9561.get(t0); let t2 = (t1 + ((((c_6777.get(v_6778) * vg(&self.g_WARM_6514, v_6778)) + 8.0) - q_2_9561.get(v_6778)) * l_6779)); q_2_9561.set(t0, t2);  };
            }
            q_2_9561.set(v_6778, ((if (q_2_9561.get(v_6778) > 255.0) { 255 } else { (i32f(q_2_9561.get(v_6778)) | i32i(0)) }) as f64));;
            v_6778 = v_6778 + 1;
        }
        if (l_6779 == 0.0) {
            k_6774.tc_.r().set(ckey(&h_6775.clone().slice(f64::NAN, f64::NAN).arr3()), q_2_9561.clone());;
        }
        return q_2_9561.clone();
    }

    fn f_palette9_1015(&self, k_7246: &R<S12>, S_7247: &R<S8>, Q_7248: &Arr<Arr<f64>>) {
        let mut i_7249: i64 = 0;
        let mut w_7250: Ta<f64> = <Ta<f64>>::u();
        let mut dull_7251: f64 = f64::NAN;
        let mut d_7252: f64 = f64::NAN;
        let mut u_7253: f64 = f64::NAN;
        let mut n_7254: f64 = f64::NAN;
        let mut g_7255: f64 = f64::NAN;
        let mut MD_7256: [f64; 3] = <[f64; 3]>::u();
        let mut MU_7257: [f64; 3] = <[f64; 3]>::u();
        let mut MN_7258: [f64; 3] = <[f64; 3]>::u();
        let mut AD_7259: [f64; 3] = <[f64; 3]>::u();
        let mut AU_7260: [f64; 3] = <[f64; 3]>::u();
        let mut AN_7261: [f64; 3] = <[f64; 3]>::u();
        let mut hz_7262: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9796: i64 = 0;
        w_7250 = S_7247.w_.get();
        dull_7251 = 0.0;
        d_7252 = k_7246.dw_.get();
        u_7253 = k_7246.uW_.get();
        n_7254 = k_7246.nW_.get();
        g_7255 = ((((w_7250.get(6) * 0.5) + (w_7250.get(11) * 0.6)) + (w_7250.get(5) * 0.3)) + (w_7250.get(8) * 0.2));
        i_7249 = 3;;
        'l1: while (i_7249 < 12) {
            dull_7251 = (dull_7251 + (w_7250.get(i_7249) * (Arr::<f64>::of(vec![0.1, 0.36, 0.2, 0.28, 0.0, 0.24, 0.06, 0.02, 0.26])).get((i_7249 - 3))));;
            i_7249 = i_7249 + 1;
        }
        k_7246.tc_.set(<NMap<Arr<f64>>>::of());;
        k_7246.wl_.set(0.0);;
        k_7246.G_.set(Arr::<R<S16>>::of(vec![]));;
        k_7246.M_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        k_7246.A_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        MD_7256 = [1.0, 1.0, 1.0];
        MU_7257 = [0.96, 0.8, 0.76];
        MN_7258 = [0.52, 0.6, 0.84];
        AD_7259 = [0.0, 0.0, 0.0];
        AU_7260 = [8.0, 6.0, 18.0];
        AN_7261 = [14.0, 20.0, 38.0];
        hz_7262 = Q_7248.get(2);
        i_2_9796 = 0;;
        'l2: while (i_2_9796 < 3) {
            k_7246.M_.r().set(i_2_9796, (((((vg(&MD_7256, i_2_9796) * d_7252) + (vg(&MU_7257, i_2_9796) * u_7253)) + (vg(&MN_7258, i_2_9796) * n_7254)) * (1.0 - dull_7251)) * (1.0 - (0.12 * g_7255))));;
            k_7246.A_.r().set(i_2_9796, ((((vg(&AD_7259, i_2_9796) * d_7252) + (vg(&AU_7260, i_2_9796) * u_7253)) + (vg(&AN_7261, i_2_9796) * n_7254)) + (((Q_7248.at(4).get(i_2_9796) * 0.5) + (hz_7262.get(i_2_9796) * 0.42)) * dull_7251)));;
            i_2_9796 = i_2_9796 + 1;
        }
        {  let t0 = self.f_T3_624(&k_7246, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7246.wt_.set(t0); };
        {  let t1 = self.f_mix_615(&self.f_T3_624(&k_7246, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 230.0, 224.0]), &Arr::of(vec![204.0, 220.0, 250.0])), &Q_7248.get(2), (w_7250.get(8) * 0.4)); k_7246.sc_.set(t1); };
        {  let t2 = self.f_mix_615(&self.f_T3_624(&k_7246, &Arr::of(vec![220.0, 230.0, 250.0]), &Arr::of(vec![204.0, 176.0, 208.0]), &Arr::of(vec![148.0, 168.0, 220.0])), &Q_7248.get(4), (w_7250.get(8) * 0.35)); k_7246.sc2_.set(t2); };
        {  let t3 = self.f_mix_615(&self.f_T3_624(&k_7246, &Arr::of(vec![84.0, 104.0, 168.0]), &Arr::of(vec![68.0, 60.0, 128.0]), &Arr::of(vec![24.0, 36.0, 88.0])), &Q_7248.get(9), 0.35); k_7246.shq_.set(t3); };
        {  let t4 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 244.0, 208.0]), &Arr::of(vec![255.0, 228.0, 208.0]), u_7253), &Arr::of(vec![232.0, 228.0, 255.0]), n_7254); k_7246.gq_.set(t4); };
        k_7246.glow_.set(m::max(0.0, (1.0 - (d_7252 * 1.5))));;
        {  let t5 = self.f_mix_615(&self.f_nq_972(&k_7246, &Arr::of(vec![244.0, 250.0, 255.0])), &k_7246.wt_.get(), 0.4); k_7246.r1_.set(t5); };
        {  let t6 = self.f_mix_615(&self.f_nq_972(&k_7246, &Arr::of(vec![188.0, 208.0, 240.0])), &Q_7248.get(5), 0.3); k_7246.r2_.set(t6); };
        {  let t7 = self.f_nq_972(&k_7246, &Arr::of(vec![168.0, 120.0, 88.0])); k_7246.ashq_.set(t7); };
        {  let t8 = self.f_T3_624(&k_7246, &Arr::of(vec![184.0, 228.0, 248.0]), &Arr::of(vec![184.0, 180.0, 224.0]), &Arr::of(vec![140.0, 176.0, 232.0])); k_7246.icq_.set(t8); };
        {  let t9 = self.f_mix_615(&Q_7248.get(9), &self.f_T3_624(&k_7246, &Arr::of(vec![80.0, 96.0, 140.0]), &Arr::of(vec![76.0, 60.0, 112.0]), &Arr::of(vec![28.0, 40.0, 80.0])), 0.6); k_7246.goose_.set(t9); };
    }

    fn f_idn_589(&self, s_3736: Sym) -> f64 {
        let mut i_3737: i64 = 0;
        let mut h_3738: f64 = f64::NAN;
        h_3738 = 7.0;
        i_3737 = 0;;
        'l1: while (i_3737 < self.st.len(s_3736)) {
            h_3738 = (((h_3738 * 31.0) + self.st.code_at(s_3736, (i_3737 as f64))) % 9973.0);;
            i_3737 = i_3737 + 1;
        }
        return h_3738;
    }

    fn f_make_595(&self, c_3780: &R<S21>) -> R<S20> {
        let mut f_3781: R<S20> = <R<S20>>::u();
        f_3781 = R::new(S20 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(155)) { 1.0 } else { (if (c_3780.size_.get() == Sym(153)) { 0.66 } else { (if (c_3780.size_.get() == Sym(156)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_hs_588_0(&self, a_3733: f64, b_3734: i64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + ((b_3734 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_deal_597(&self, b_3794: i64, K_3786: i64, id_3782: f64) -> Arr<f64> {
        let mut i_3795: i64 = 0;
        let mut j_3796: i64 = 0;
        let mut v_3797: f64 = f64::NAN;
        let mut o_3798: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8516: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8516 = (K_3786 - 1);;
        'l2: while (i_2_8516 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8516) * ((i_2_8516 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8516);;
            o_3798.set(i_2_8516, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8516 = i_2_8516 - 1;
        }
        return o_3798.clone();
    }

    fn f_hs_588_1(&self, a_3733: f64, b_3734: f64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + (b_3734 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_pick_596(&self, id_3782: f64, n_3783: f64, only_3784: Sym) -> f64 {
        let mut L_3785: Sym = Sym(0);
        let mut K_3786: i64 = 0;
        let mut b_3787: i64 = 0;
        let mut i_3788: i64 = 0;
        let mut o_3789: Arr<f64> = <Arr<f64>>::u();
        let mut p_3790: f64 = f64::NAN;
        let mut v_3791: Sym = Sym(0);
        let mut V_3792: Arr<f64> = <Arr<f64>>::u();
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(157) } };
        K_3786 = self.st.len(L_3785);
        b_3787 = i64f(m::floor((n_3783 / (K_3786 as f64))));
        V_3792 = Arr::<f64>::of(vec![]);
        o_3789 = (if (K_3786 == 2) { Arr::<f64>::of(vec![(id_3782 % 2.0), (1.0 - (id_3782 % 2.0))]) } else { self.f_deal_597(b_3787, K_3786, id_3782) });;
        if ((K_3786 > 2) && (b_3787 > 0)) {
            p_3790 = (self.f_deal_597((b_3787 - 1), K_3786, id_3782)).get((K_3786 - 1));;
            if same(o_3789.get(0), p_3790) {
                o_3789.set(0, o_3789.get(1));;
                o_3789.set(1, p_3790);;
            }
        }
        v_3791 = self.st.char_at(L_3785, o_3789.getf((n_3783 - ((b_3787 * K_3786) as f64))));;
        i_3788 = 0;;
        'l1: while (i_3788 < 11) {
            if (self.st.char_at(self.g_DATA_3700.at(i_3788).n_.get(), 0.0) == v_3791) {
                let _ = V_3792.push((i_3788 as f64));
            }
            i_3788 = i_3788 + 1;
        }
        return V_3792.clone().getf((((b_3787 + i64f(m::floor((self.f_hs_588_1(id_3782, self.st.code_at(v_3791, 0.0)) * (V_3792.len() as f64))))) as f64) % (V_3792.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_nz_591(&self, x_3742: f64, y_3743: f64) -> f64 {
        let l_g_NZ_3706 = self.g_NZ_3706.sl();
        let mut i_3744: i64 = 0;
        let mut j_3745: i64 = 0;
        let mut f_3746: f64 = f64::NAN;
        let mut g_3747: f64 = f64::NAN;
        let mut a_3748: i64 = 0;
        let mut b_3749: i64 = 0;
        let mut j_2_8500: i64 = 0;
        let mut f_2_8501: f64 = f64::NAN;
        let mut g_2_8502: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8501 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8502 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8500 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8501)) + (l_g_NZ_3706.get((a_3748 + j_2_8500)) * f_2_8501)) * (1.0 - g_2_8502)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8501)) + (l_g_NZ_3706.get((b_3749 + j_2_8500)) * f_2_8501)) * g_2_8502));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S20>) {
        let mut k_3800: R<S4> = <R<S4>>::u();
        let mut M_3801: R<S3> = <R<S3>>::u();
        let mut v1_3802: f64 = f64::NAN;
        let mut v2_3803: f64 = f64::NAN;
        let mut v3_3804: f64 = f64::NAN;
        let mut u_3805: f64 = f64::NAN;
        let mut sx_3806: f64 = f64::NAN;
        let mut sy_3807: f64 = f64::NAN;
        let mut w_3808: i64 = 0;
        let mut h_3809: i64 = 0;
        let mut s_3810: i64 = 0;
        let mut fl_3811: bool = false;
        let mut x_3812: i64 = 0;
        let mut y_3813: i64 = 0;
        let mut i_3814: i64 = 0;
        let mut j_3815: i64 = 0;
        let mut a_3816: f64 = f64::NAN;
        let mut b_3817: f64 = f64::NAN;
        let mut c_3818: f64 = f64::NAN;
        let mut d_3819: f64 = f64::NAN;
        let mut e_3820: f64 = f64::NAN;
        let mut g_3821: i64 = 0;
        let mut p_3822: f64 = f64::NAN;
        let mut q_3823: f64 = f64::NAN;
        let mut A_3824: Ta<f32> = <Ta<f32>>::u();
        let mut H_3825: Ta<f32> = <Ta<f32>>::u();
        let mut U_3826: Ta<f32> = <Ta<f32>>::u();
        let mut m_3827: R<S22> = <R<S22>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8519: i64 = 0;
        let mut y_3_8520: i64 = 0;
        let mut y_4_8521: i64 = 0;
        let mut y_5_8522: i64 = 0;
        let mut y_6_8523: i64 = 0;
        let mut x_3_8525: i64 = 0;
        let mut x_4_8526: i64 = 0;
        let mut x_5_8527: i64 = 0;
        let mut d_3_8529: f64 = f64::NAN;
        let mut c_3_8531: i64 = 0;
        let mut c_4_8532: i64 = 0;
        let mut c_5_8533: i64 = 0;
        let mut b_3_8535: f64 = f64::NAN;
        let mut a_3_8537: f64 = f64::NAN;
        let mut a_4_8538: f64 = f64::NAN;
        let mut i_3_8540: i64 = 0;
        let mut i_4_8541: i64 = 0;
        let mut i_5_8542: i64 = 0;
        let mut p_3_8544: i64 = 0;
        let mut p_4_8545: f64 = f64::NAN;
        let mut j_3_8547: i64 = 0;
        let mut j_4_8548: i64 = 0;
        let mut q_3_8550: i64 = 0;
        let mut q_4_8551: f64 = f64::NAN;
        let mut g_3_8553: i64 = 0;
        let mut g_4_8554: f64 = f64::NAN;
        let mut g_5_8555: f64 = f64::NAN;
        let mut g_6_8556: f64 = f64::NAN;
        let mut g_7_8557: f64 = f64::NAN;
        let mut g_8_8558: f64 = f64::NAN;
        let mut e_3_8560: f64 = f64::NAN;
        let mut e_4_8561: R<S23> = <R<S23>>::u();
        let mut hi_3_8564: f64 = f64::NAN;
        let mut lo_3_8566: f64 = f64::NAN;
        k_3800 = self.g_DATA_3700.getf(f_3799.kind_.get());
        M_3801 = self.f_open_592(f_3799.kind_.get());
        v1_3802 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 1);
        v2_3803 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 2);
        v3_3804 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 4);
        sx_3806 = ((if tr(k_3800.c_.get()) { f_3799.sx_.get() } else { f_3799.sa_.get() }) * (1.0 + (0.07 * v1_3802)));
        sy_3807 = (f_3799.sy_.get() * (0.95 + (0.07 * v2_3803)));
        w_3808 = i64f(m::ceil((148.0 * sx_3806)));
        h_3809 = i64f(m::ceil((40.0 * sy_3807)));
        s_3810 = (w_3808 + 2);
        fl_3811 = (f_3799.light_.get() > 0.0);
        A_3824 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        H_3825 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        U_3826 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        cw_3828 = (f_3799.x1_.get() - f_3799.x0_.get());
        y_3813 = 0;;
        'l1: while (y_3813 < h_3809) {
            x_3812 = 0;;
            'l2: while (x_3812 < w_3808) {
                a_3816 = { let a_ = { let a_ = { let a_ = 0.0; d_3819 = a_; a_ }; c_3818 = a_; a_ }; b_3817 = a_; a_ };;
                i_3814 = i64f(m::floor(((y_3813 as f64) / sy_3807)));;
                'l3: loop {
                    p_3822 = (m::min(((i_3814 + 1) as f64), (((y_3813 + 1) as f64) / sy_3807)) - m::max((i_3814 as f64), ((y_3813 as f64) / sy_3807)));;
                    if ((i_3814 < 40) && (p_3822 > 0.0)) {
                        j_3815 = i64f(m::floor(((x_3812 as f64) / sx_3806)));;
                        'l4: loop {
                            q_3823 = (m::min(((j_3815 + 1) as f64), (((x_3812 + 1) as f64) / sx_3806)) - m::max((j_3815 as f64), ((x_3812 as f64) / sx_3806)));;
                            if ((j_3815 < 148) && (q_3823 > 0.0)) {
                                g_3821 = ((i_3814 * 148) + (if fl_3811 { ((148 - 1) - j_3815) } else { j_3815 }));;
                                e_3820 = (((p_3822 * q_3823) * (M_3801.A_.r().geti(g_3821) as f64)) / 3.0);;
                                a_3816 = (a_3816 + e_3820);;
                                b_3817 = (b_3817 + (e_3820 * (M_3801.H_.r().geti(g_3821) as f64)));;
                                c_3818 = (c_3818 + (e_3820 * (M_3801.U_.r().geti(g_3821) as f64)));;
                                d_3819 = (d_3819 + (p_3822 * q_3823));;
                            }
                            j_3815 = j_3815 + 1;
                            if !(((j_3815 as f64) < (((x_3812 + 1) as f64) / sx_3806))) { break; }
                        }
                    }
                    i_3814 = i_3814 + 1;
                    if !(((i_3814 as f64) < (((y_3813 + 1) as f64) / sy_3807))) { break; }
                }
                g_3_8553 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8553, (a_3816 / d_3819));;
                    H_3825.set(g_3_8553, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8553, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8560 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8560 > 1.01) {
            i_3_8540 = 0;;
            'l5: while (i_3_8540 < A_3824.len()) {
                { let t0 = i_3_8540; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8540) - 0.45) * e_3_8560)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8540; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8540) - 0.4) * e_3_8560)), 0, 1); U_3826.set(t2, t3); };
                i_3_8540 = i_3_8540 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S22 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8525 = 0;;
        'l6: while (x_3_8525 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8525; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8525; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8519 = 0;;
            'l7: while (y_2_8519 < h_3809) {
                if (A_3824.get(((((y_2_8519 + 1) * s_3810) + x_3_8525) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8525) < 0) {
                        m_3827.ty_.r().seti(x_3_8525, y_2_8519);;
                    }
                    m_3827.by_.r().seti(x_3_8525, y_2_8519);;
                }
                y_2_8519 = y_2_8519 + 1;
            }
            x_3_8525 = x_3_8525 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8541 = 0;;
        'l8: while (i_4_8541 < 2) {
            c_3_8531 = 0;; y_3_8520 = 1;;
            'l9: while (y_3_8520 <= h_3809) {
                if (A_3824.get(((y_3_8520 * s_3810) + (if (i_4_8541 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8531 = c_3_8531 + 1;
                }
                y_3_8520 = y_3_8520 + 1;
            }
            q_3_8550 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8541; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8531 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8531 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8561 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8550 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8550 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8550 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8550 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8561.clone());
            d_3_8529 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8541 * 40) as f64));;
            x_4_8526 = 0;;
            'l10: while (x_4_8526 < q_3_8550) {
                u_3805 = (((x_4_8526 as f64) + 0.5) / (q_3_8550 as f64));;
                j_3_8547 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8526 as f64) * 1.35)))));;
                if (i_4_8541 != 0) {
                    j_3_8547 = ((w_3808 - 1) - j_3_8547);;
                }
                g_4_8554 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8537 = self.f_cl_590_1((m::pow(g_4_8554, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8526 as f64) * 0.17) / sx_3806) + d_3_8529), 3.0) * 2.0) + self.f_nz_591(((((x_4_8526 as f64) * 0.45) / sx_3806) + d_3_8529), 9.0))))), 0.05, 1);;
                a_4_8538 = (1.0 - ((1.0 - a_3_8537) * m::min(1.0, ((x_4_8526 as f64) / 3.0))));;
                b_3_8535 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8526 as f64) * 0.09) / sx_3806) + d_3_8529), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8521 = (h_3809 - 1);;
                'l11: while (y_4_8521 >= 0) {
                    if (A_3824.get(((((y_4_8521 + 1) * s_3810) + j_3_8547) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8521 as f64);;
                        }
                        lo_3829 = (y_4_8521 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8521 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8521 = y_4_8521 - 1;
                }
                if ((x_4_8526 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8526 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8561.m_.r().set(x_4_8526, (0.85 * m::min(1.0, (((x_4_8526 + 1) as f64) / 4.0))));;
                y_5_8522 = 0;;
                'l12: while (y_5_8522 < h_3809) {
                    'c12: {
                        g_5_8555 = (b_3_8535 + ((((y_5_8522 as f64) + 0.5) - b_3_8535) / (if ((y_5_8522 as f64) < b_3_8535) { a_4_8538 } else { (0.2 + (0.8 * a_4_8538)) })));;
                        p_3_8544 = i64f(m::floor(g_5_8555));;
                        if (((p_3_8544 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8544 > (-5))) {
                            p_3_8544 = 0;;
                        }
                        c_4_8532 = ((y_5_8522 * q_3_8550) + x_4_8526);;
                        if ((p_3_8544 < 0) || (p_3_8544 >= h_3809)) {
                            e_4_8561.k_.r().seti(c_4_8532, 0);;
                            break 'c12;
                        }
                        e_4_8561.p_.r().seti(c_4_8532, ((p_3_8544 * w_3808) + j_3_8547));;
                        g_6_8556 = ((0.5 + (self.f_nz_591((((((x_4_8526 as f64) * 0.1) / sx_3806) + ((y_5_8522 as f64) * 0.05)) + d_3_8529), ((((y_5_8522 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8526 as f64) * 0.31) / sx_3806) + d_3_8529), ((((y_5_8522 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8561.k_.get(); let t15 = c_4_8532; let t16 = self.f_cl_590_0((((g_6_8556 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8544 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8561.k_.get(); let t18 = c_4_8532; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8526 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8557 = self.f_cl_590_0((((p_3_8544 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8561.v_.get(); let t22 = c_4_8532; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8557)) + (0.4 * self.f_nz_591(((((x_4_8526 as f64) * 0.13) / sx_3806) + d_3_8529), ((((y_5_8522 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8541 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8522 = y_5_8522 + 1;
                }
                x_4_8526 = x_4_8526 + 1;
            }
            i_4_8541 = i_4_8541 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8542 = 0;;
        'l13: while (i_5_8542 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8542)) {
                y_6_8523 = 0;;
                'l14: while (y_6_8523 < h_3809) {
                    'c14: {
                        x_5_8527 = 0;;
                        'l15: while ((x_5_8527 < w_3808) && (A_3824.get((((y_6_8523 + 1) * s_3810) + (if (i_5_8542 != 0) { (w_3808 - x_5_8527) } else { (x_5_8527 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8523 * w_3808) + (if (i_5_8542 != 0) { ((w_3808 - 1) - x_5_8527) } else { x_5_8527 })), 1);;
                            x_5_8527 = x_5_8527 + 1;
                        }
                        if (x_5_8527 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8548 = 0;;
                        'l16: while ((j_4_8548 < 26) && ((x_5_8527 + j_4_8548) < w_3808)) {
                            c_5_8533 = (if (i_5_8542 != 0) { (((w_3808 - 1) - x_5_8527) - j_4_8548) } else { (x_5_8527 + j_4_8548) });;
                            g_8_8558 = ((0.45 + (self.f_nz_591(((((c_5_8533 as f64) * 0.09) / sx_3806) + ((i_5_8542 * 40) as f64)), ((((y_6_8523 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8533 as f64) * 0.3) / sx_3806), ((((y_6_8523 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8523 * w_3808) + c_5_8533); let t26 = m::max(m_3827.F_.r().get(((y_6_8523 * w_3808) + c_5_8533)), (1.0 - self.f_cl_590_0((((j_4_8548 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8558, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8523 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8533 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8523 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8548 = j_4_8548 + 1;
                        }
                    }
                    y_6_8523 = y_6_8523 + 1;
                }
            }
            i_5_8542 = i_5_8542 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8545 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8551 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8545) + (((v3_3804 - 0.5) * q_4_8551) * 0.4)));;
        lo_3_8566 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8564 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8566 = { let a_ = f_3799.rest_.get(); hi_3_8564 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8566, hi_3_8564))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S20>, w_3834: f64, t_3835: f64) -> R<S20> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S22> = <R<S22>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8567: f64 = f64::NAN;
        let mut p_2_8568: i64 = 0;
        let mut p_3_8569: f64 = f64::NAN;
        let mut p_4_8570: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8571: i64 = 0;
        let mut a_3_8572: f64 = f64::NAN;
        let mut u_2_8573: f64 = f64::NAN;
        let mut u_3_8574: f64 = f64::NAN;
        let mut u_4_8575: f64 = f64::NAN;
        let mut i_3_8577: i64 = 0;
        let mut k_3_8579: f64 = f64::NAN;
        let mut k_4_8580: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8567 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8567 < 0.004) {
                f_3833.born_.set(1.0);;
                return f_3833.clone();
            }
            f_3833.on_.set(1.0);;
            {  let t3 = f_3833.storm_.get(); let n_ = t3 + 1.0; f_3833.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3833.id_.get(), f_3833.storm_.get(), f_3833.only_.get()); f_3833.kind_.set(t4); };
            f_3833.side_.set(1.0);;
            f_3833.clk_.set(1e-9);;
            f_3833.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3833.id_.get(), f_3833.storm_.get()) * 1.6)); f_3833.tb_.set(t5); };
            f_3833.ub_.set(9.01);;
            f_3833.bid_.set(-1.0);;
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8567) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8567);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8567);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8567 < 0.004)) {
            f_3833.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3833.bolt_.set(t7); t7 }; f_3833.flash_.set(t6); };
            return f_3833.clone();
        }
        f_3833.sl_.set(u_3837);;
        if (u_3837 == 0.0) {
            f_3833.side_.set(-1.0);;
        }
        n_3844 = (f_3833.from_.get() * f_3833.side_.get());;
        f_3833.X_.set(((f_3833.rest_.get() + (if (n_3844 < 0.0) { ((-u_3837) * ((((f_3833.rest_.get() + m_3841.w_.get()) + m_3841.L_.r().get(1)) - f_3833.x0_.get()) + 1.0)) } else { (u_3837 * (((f_3833.x1_.get() - f_3833.rest_.get()) + m_3841.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3837) * 1.8) * m::sin(((t_3835 * 0.045) + f_3833.id_.get())))));;
        if ((w_2_8567 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8567 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8571 = 0;;
            'l1: while (a_2_8571 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8571 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8568 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8568 > 0) && ((p_2_8568 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8568) - m_3841.ty_.r().geti(p_2_8568)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8571 = a_2_8571 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8569 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8569) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8569) as f64)) + (((m_3841.by_.r().getif(p_3_8569) - m_3841.ty_.r().getif(p_3_8569)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8572 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8570 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8570 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8577 = 0;;
            'l2: while (i_3_8577 < p_4_8570.len()) {
                'c2: {
                    u_2_8573 = (f_3833.ub_.get() - p_4_8570.at(i_3_8577)[0]);;
                    if (u_2_8573 < 0.0) {
                        break 'c2;
                    }
                    u_3_8574 = ((if (u_2_8573 < 0.07) { (u_2_8573 / 0.07) } else { m::exp(((-(u_2_8573 - 0.07)) * 4.2)) }) * p_4_8570.at(i_3_8577)[1]);;
                    if (u_3_8574 >= a_3_8572) {
                        a_3_8572 = u_3_8574;;
                        {  let t16 = ((if (((i_3_8577 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8577) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8577 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8577 = i_3_8577 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8575 = ((f_3833.ub_.get() - p_4_8570.at(1)[0]) - 0.03);;
                k_3_8579 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8575 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8575 < k_3_8579) { 1.0 } else { m::exp(((-(u_4_8575 - k_3_8579)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8580 = (self.f_cl_590_0(((w_2_8567 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8572 < 0.02) { 1e-9 } else { (a_3_8572 * k_4_8580) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8580)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_flash_1016(&self, k_7263: &R<S12>, S_7264: &R<S8>, on_7265: f64) -> f64 {
        let mut w_7266: Ta<f64> = <Ta<f64>>::u();
        let mut p_7267: Arr<f64> = <Arr<f64>>::u();
        let mut lf_7268: f64 = f64::NAN;
        let mut sf_7269: R<S20> = <R<S20>>::u();
        w_7266 = S_7264.w_.get();
        {  let t0 = S_7264.d[25].get(); let t1 = (t0 - k_7263.dt_.get()); S_7264.d[25].set(t1);  };
        if ((S_7264.d[25].get() < 0.0) && ((on_7265 == 11.0) && (w_7266.get(11) > 0.8))) {
            {  let t2 = S_7264.d[26].get(); let n_ = t2 + 1.0; S_7264.d[26].set(n_);  };
            p_7267 = self.g_FP_6600.getf((S_7264.d[26].get() % 7.0));;
            S_7264.d[24].set(1.0);;
            S_7264.d[25].set(p_7267.get(2));;
            if (on_7265 == 11.0) {
                p_7267 = self.g_FS_6601.getf((S_7264.d[26].get() % 7.0));;
            }
            S_7264.d[27].set(p_7267.get(0));;
            S_7264.d[28].set(p_7267.get(1));;
        }
        S_7264.d[24].set(m::max(0.0, (S_7264.d[24].get() - (k_7263.dt_.get() * 0.6))));;
        lf_7268 = ((m::sq(m::sin((S_7264.d[24].get() * 3.141592653589793))) * (0.76 + (0.24 * m::sin(((S_7264.d[24].get() * 11.0) + S_7264.d[26].get()))))) * (w_7266.get(11) * 0.6));;
        if (lf_7268 < 0.004) {
            lf_7268 = 0.0;;
        }
        sf_7269 = { let t3 = S_7264.sfr_.get(); if t3.some() { t3 } else { {  let t4 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(152)), x0_: Cell::new(0.0), x1_: Cell::new(100.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(1.0), base_: Cell::new(21.0), ground_: Cell::new(36.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(154)), free_: Cell::new([2.0, 50.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(153)) })); S_7264.sfr_.set(t4.clone()); t4 } } };
        let _ = self.f_step_599(&sf_7269, w_7266.get(10), k_7263.t_.get());
        if (sf_7269.flash_.get() > lf_7268) {
            lf_7268 = sf_7269.flash_.get();;
        }
        if ((((on_7265 == 5.0) || (on_7265 == 6.0)) || (on_7265 == 7.0)) || (on_7265 == 8.0)) {
            S_7264.d[29].set(m::min(10.0, (S_7264.d[29].get() + k_7263.dt_.get())));;
            S_7264.d[30].set(-1.0);;
        } else {
            if ((on_7265 > 1.0) || (k_7263.dw_.get() < 0.6)) {
                S_7264.d[29].set(0.0);;
                S_7264.d[30].set(-1.0);;
            } else {
                if (S_7264.d[29].get() >= 6.0) {
                    S_7264.d[30].set(0.0);;
                    S_7264.d[32].set(74.0);;
                }
                S_7264.d[29].set(0.0);;
            }
        }
        if (S_7264.d[30].get() >= 0.0) {
            {  let t5 = S_7264.d[30].get(); let t6 = (t5 + k_7263.dt_.get()); S_7264.d[30].set(t6);  };
            if (S_7264.d[30].get() > S_7264.d[32].get()) {
                S_7264.d[30].set(-1.0);;
            }
        }
        {  let t7 = self.f_clamp_2_0((S_7264.d[31].get() + (k_7263.dt_.get() * (if (S_7264.d[30].get() > 5.0) { 0.17 } else { (if ((on_7265 < 2.0) && (k_7263.dw_.get() > 0.6)) { (-0.1) } else { (-0.3) }) }))), 0, 1); S_7264.d[31].set(t7); };
        return lf_7268;
    }

    fn f_skyrow_975(&self, Q_6797: &Arr<Arr<f64>>, y_6798: i64, o_6799: &Arr<f64>) {
        let mut t_6800: f64 = f64::NAN;
        let mut a_6801: Arr<f64> = <Arr<f64>>::u();
        let mut b_6802: Arr<f64> = <Arr<f64>>::u();
        let mut c_6803: i64 = 0;
        let mut t_2_9566: f64 = f64::NAN;
        t_6800 = self.f_clamp_2_0(((y_6798 as f64) / 36.0), 0, 1);
        t_2_9566 = m::pow(t_6800, 0.92);;
        if (t_2_9566 < 0.55) {
            a_6801 = Q_6797.get(0);;
            b_6802 = Q_6797.get(1);;
            t_2_9566 = (t_2_9566 / 0.55);;
        } else {
            a_6801 = Q_6797.get(1);;
            b_6802 = Q_6797.get(2);;
            t_2_9566 = ((t_2_9566 - 0.55) / 0.45);;
        }
        c_6803 = 0;;
        'l1: while (c_6803 < 3) {
            o_6799.set(c_6803, (a_6801.get(c_6803) + ((b_6802.get(c_6803) - a_6801.get(c_6803)) * t_2_9566)));;
            c_6803 = c_6803 + 1;
        }
    }

    fn f_skyfill_976(&self, k_6804: &R<S12>, S_6805: &R<S8>, Q_6806: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6807: i64 = 0;
        let mut x_6808: i64 = 0;
        let mut j_6809: i64 = 0;
        y_6807 = 0;;
        'l1: while (y_6807 < 47) {
            self.f_skyrow_975(&Q_6806, y_6807, &self.g_SO_6523);
            x_6808 = 0;; j_6809 = ((y_6807 * 128) * 3);;
            'l2: while (x_6808 < 100) {
                'c2: {
                    if (self.g_GT_6478.r().geti(((y_6807 * 128) + x_6808)) > 3) {
                        break 'c2;
                    }
                    l_g_fb_5.set(j_6809, self.g_SO_6523.get(0));;
                    l_g_fb_5.set((j_6809 + 1), self.g_SO_6523.get(1));;
                    l_g_fb_5.set((j_6809 + 2), self.g_SO_6523.get(2));;
                }
                x_6808 = x_6808 + 1; j_6809 = (j_6809 + 3);;
            }
            y_6807 = y_6807 + 1;
        }
    }

    fn f_dot9_974_0(&self, x_6792: i64, y_6793: i64, q_6794: &Arr<f64>, a_6795: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6795 = a_6795;
        let mut n_6796: i64 = 0;
        let mut x_2_9564: i64 = 0;
        let mut y_2_9565: i64 = 0;
        x_2_9564 = x_6792;;
        y_2_9565 = y_6793;;
        if ((((x_2_9564 < 0) || (x_2_9564 >= 128)) || (y_2_9565 < 0)) || (y_2_9565 >= 64)) {
            return;
        }
        n_6796 = (((y_2_9565 * 128) + x_2_9564) * 3);
        if a_6795.is_nan() {
            a_6795 = 1.0;;
        }
        { let t0 = n_6796; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6794.get(0) - (l_g_fb_5.geti(n_6796) as f64)) * a_6795)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6796 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6794.get(1) - (l_g_fb_5.geti((n_6796 + 1)) as f64)) * a_6795)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6796 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6794.get(2) - (l_g_fb_5.geti((n_6796 + 2)) as f64)) * a_6795)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_starry_980(&self, k_6859: &R<S12>, S_6860: &R<S8>) {
        let mut i_6861: i64 = 0;
        let mut v_6862: f64 = f64::NAN;
        let mut x_6863: i64 = 0;
        let mut y_6864: i64 = 0;
        v_6862 = (k_6859.nW_.get() * k_6859.clr_.get());
        if (v_6862 < 0.05) {
            return;
        }
        i_6861 = 0;;
        'l1: while (i_6861 < 40) {
            'c1: {
                x_6863 = (i32f((self.f_hsh_84_1(((i_6861 * 7) + 3)) * 92.0)) | i32i(0));;
                y_6864 = (i32f((self.f_hsh_84_1(((i_6861 * 5) + 4)) * 29.0)) | i32i(0));;
                if (((x_6863 - 52).abs() < 8) && ((y_6864 - 11).abs() < 8)) {
                    break 'c1;
                }
                self.f_dot9_974_0(x_6863, y_6864, &self.f_C_1(&(if ((i_6861 % 5) != 0) { Arr::of(vec![196.0, 212.0, 252.0]) } else { Arr::of(vec![255.0, 244.0, 216.0]) })), ((v_6862 * (0.4 + (0.35 * self.f_hsh_84_1(i_6861)))) * (0.85 + (0.15 * m::sin(((k_6859.t_.get() * 0.7) + (i_6861 as f64)))))));
            }
            i_6861 = i_6861 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1388: f64, a_1389: i64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / (b_1390 - (a_1389 as f64))), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_sunglow_979(&self, k_6851: &R<S12>, Q_6852: &Arr<Arr<f64>>, S_6853: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6854: f64 = f64::NAN;
        let mut x_6855: i64 = 0;
        let mut y_6856: i64 = 0;
        let mut d_6857: f64 = f64::NAN;
        let mut j_6858: i64 = 0;
        let mut d_2_9599: f64 = f64::NAN;
        v_6854 = (k_6851.sun_.get() * (1.0 - self.f_smooth01_150_3(S_6853.w_.r().get(10), 0, 0.5)));
        if (v_6854 < 0.03) {
            return;
        }
        y_6856 = 8;;
        'l1: while (y_6856 < 44) {
            x_6855 = 0;;
            'l2: while (x_6855 < 60) {
                d_6857 = (1.0 - (m::sqrt(((((x_6855 * x_6855) as f64) * 0.6) + ((((y_6856 - 31) * (y_6856 - 31)) as f64) * 2.4))) / 44.0));;
                if (d_6857 > 0.0) {
                    j_6858 = (((y_6856 * 128) + x_6855) * 3);;
                    d_2_9599 = (((d_6857 * d_6857) * 0.8) * v_6854);;
                    { let t0 = j_6858; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(j_6858)) as f64) * d_2_9599)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6858 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((226 - l_g_fb_5.geti((j_6858 + 1))) as f64) * d_2_9599)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6858 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((((150 - l_g_fb_5.geti((j_6858 + 2))) as f64) * d_2_9599) * 0.7)); l_g_fb_5.set(t6, t8);  };
                }
                x_6855 = x_6855 + 1;
            }
            y_6856 = y_6856 + 1;
        }
    }

    fn f_halo_621_0(&self, cx_4177: i64, cy_4178: i64, r_4179: i64, q_4180: &Arr<f64>, a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: i64 = 0;
        let mut j_4183: i64 = 0;
        let mut rr_4184: i64 = 0;
        let mut v_4185: i64 = 0;
        let mut n_4186: i64 = 0;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8691: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8693: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8691 = self.f_C_1(&q_4180);;
        cx_4177 = (i32i(cx_4177) | i32i(0));;
        cy_4178 = (i32i(cy_4178) | i32i(0));;
        j_4183 = (-r_4179).max((-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64)) {
            i_4182 = (-r_4179).max((-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8693 = (1.0 - (m::sqrt((v_4185 as f64)) / (r_4179 as f64)));;
                    v_2_8693 = (v_2_8693 * ((a_4181 * (0.5 + (0.5 * v_2_8693))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128) + cx_4177) + i_4182) * 3);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4186)) as f64) * q_2_8691.get(0)) * f_4187) * v_2_8693)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4186 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 1))) as f64) * q_2_8691.get(1)) * f_4187) * v_2_8693)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4186 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 2))) as f64) * q_2_8691.get(2)) * f_4187) * v_2_8693)); l_g_fb_5.set(t6, t8);  };
                }
                i_4182 = i_4182 + 1;
            }
            j_4183 = j_4183 + 1;
        }
    }

    fn f_moon9_978(&self, k_6844: &R<S12>, S_6845: &R<S8>) {
        let mut v_6846: f64 = f64::NAN;
        let mut x_6847: i64 = 0;
        let mut y_6848: i64 = 0;
        let mut d_6849: f64 = f64::NAN;
        let mut q_6850: Arr<f64> = <Arr<f64>>::u();
        v_6846 = (k_6844.moon_.get() * (1.0 - self.f_smooth01_150_3(S_6845.w_.r().get(10), 0, 0.5)));
        if (v_6846 < 0.03) {
            return;
        }
        self.f_halo_621_0(52, 11, 17, &Arr::of(vec![108.0, 136.0, 208.0]), (0.32 * v_6846));
        y_6848 = (-5);;
        'l1: while (y_6848 <= 5) {
            x_6847 = (-5);;
            'l2: while (x_6847 <= 5) {
                d_6849 = (4.3 - m::sqrt((((x_6847 * x_6847) + (y_6848 * y_6848)) as f64)));;
                if (d_6849 > 0.0) {
                    self.f_dot9_974_0((52 + x_6847), (11 + y_6848), &self.f_C_1(&Arr::of(vec![255.0, 248.0, 224.0])), (m::min(1.0, d_6849) * v_6846));
                }
                x_6847 = x_6847 + 1;
            }
            y_6848 = y_6848 + 1;
        }
        q_6850 = self.f_C_1(&Arr::of(vec![216.0, 216.0, 220.0]));;
        self.f_dot9_974_0((52 - 1), (11 - 1), &q_6850, v_6846);
        self.f_dot9_974_0((52 - 2), 11, &q_6850, v_6846);
        self.f_dot9_974_0((52 + 1), (11 + 1), &q_6850, v_6846);
        self.f_dot9_974_0((52 + 2), (11 + 1), &q_6850, (v_6846 * 0.8));
    }

    fn f_rampF_971(&self, st_6767: &Arr<Arr<f64>>, n_6768: i64) -> Ta<f32> {
        let mut o_6769: Ta<f32> = <Ta<f32>>::u();
        let mut i_6770: i64 = 0;
        let mut j_6771: i64 = 0;
        let mut t_6772: f64 = f64::NAN;
        let mut c_6773: i64 = 0;
        o_6769 = Ta::<f32>::new(((n_6768 * 3) as f64));
        i_6770 = 0;;
        'l1: while (i_6770 < n_6768) {
            t_6772 = (((i_6770 as f64) / ((n_6768 - 1) as f64)) * ((st_6767.len() - 1) as f64));;
            j_6771 = (st_6767.len() - 2).min(i64f(m::floor(t_6772)));;
            t_6772 = (t_6772 - (j_6771 as f64));;
            c_6773 = 0;;
            'l2: while (c_6773 < 3) {
                o_6769.set(((i_6770 * 3) + c_6773), (st_6767.at(j_6771).get(c_6773) + ((st_6767.at((j_6771 + 1)).get(c_6773) - st_6767.at(j_6771).get(c_6773)) * t_6772)));;
                c_6773 = c_6773 + 1;
            }
            i_6770 = i_6770 + 1;
        }
        return o_6769.clone();
    }

    fn f_smooth01_150_4(&self, p_1388: i64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0((((p_1388 - a_1389) as f64) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_clouds_977(&self, k_6810: &R<S12>, S_6811: &R<S8>, Q_6812: &Arr<Arr<f64>>, lf_6813: i64) {
        let l_g_PR9_6529 = self.g_PR9_6529.sl();
        let l_g_PS9_6530 = self.g_PS9_6530.sl();
        let l_g_FR9_6531 = self.g_FR9_6531.sl();
        let l_g_DR9_6526 = self.g_DR9_6526.sl();
        let l_g_VR9_6527 = self.g_VR9_6527.sl();
        let l_g_AR9_6528 = self.g_AR9_6528.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6814: Ta<f64> = <Ta<f64>>::u();
        let mut act_6815: Arr<f64> = <Arr<f64>>::u();
        let mut i_6816: i64 = 0;
        let mut x_6817: i64 = 0;
        let mut y_6818: i64 = 0;
        let mut n_6819: i64 = 0;
        let mut m_6820: R<S18> = <R<S18>>::u();
        let mut R_6821: Ta<f32> = <Ta<f32>>::u();
        let mut d_6822: f64 = f64::NAN;
        let mut v_6823: f64 = f64::NAN;
        let mut a_6824: f64 = f64::NAN;
        let mut j_6825: i64 = 0;
        let mut p_6826: i64 = 0;
        let mut q_6827: i64 = 0;
        let mut f_6828: f64 = f64::NAN;
        let mut ox_6829: f64 = f64::NAN;
        let mut dv_6830: f64 = f64::NAN;
        let mut uv_6831: f64 = f64::NAN;
        let mut nv_6832: f64 = f64::NAN;
        let mut L_6833: f64 = f64::NAN;
        let mut M_6834: f64 = f64::NAN;
        let mut g_6835: i64 = 0;
        let mut e_6836: f64 = f64::NAN;
        let mut u_6837: f64 = f64::NAN;
        let mut wi_6838: f64 = f64::NAN;
        let mut md_6839: Ta<f32> = <Ta<f32>>::u();
        let mut m0_6840: Ta<f32> = <Ta<f32>>::u();
        let mut m1_6841: Ta<f32> = <Ta<f32>>::u();
        let mut m2_6842: Ta<f32> = <Ta<f32>>::u();
        let mut p2_6843: i64 = 0;
        let mut i_2_9569: f64 = f64::NAN;
        let mut n_2_9570: i64 = 0;
        let mut n_3_9571: i64 = 0;
        let mut n_4_9572: i64 = 0;
        let mut x_3_9575: i64 = 0;
        let mut x_4_9576: i64 = 0;
        let mut p_3_9578: i64 = 0;
        let mut f_3_9588: f64 = f64::NAN;
        w_6814 = S_6811.w_.get();
        act_6815 = Arr::<f64>::of(vec![]);
        R_6821 = self.f_rampF_971(&Arr::<Arr<f64>>::of(vec![Q_6812.get(3), Q_6812.get(4), Q_6812.get(4), Q_6812.get(5), Q_6812.get(5), Q_6812.get(6)]), 24);
        dv_6830 = k_6810.dw_.get();
        uv_6831 = k_6810.uW_.get();
        nv_6832 = k_6810.nW_.get();
        L_6833 = S_6811.d[27].get();
        M_6834 = S_6811.d[28].get();
        i_6816 = 0;;
        'l1: while (i_6816 < 12) {
            if (w_6814.get(i_6816) > 0.01) {
                let _ = act_6815.push((i_6816 as f64));
            }
            i_6816 = i_6816 + 1;
        }
        n_6819 = 0;;
        'l2: while (n_6819 < act_6815.len()) {
            ox_6829 = S_6811.cx_.r().getf(act_6815.get(n_6819));;
            x_6817 = 0;;
            'l3: while (x_6817 < 97) {
                p_6826 = (i32i((i64f(m::floor(((x_6817 as f64) + ox_6829))) % 192)) | i32i(0));;
                if (p_6826 < 0) {
                    p_6826 = (p_6826 + 192);;
                }
                l_g_PR9_6529.seti(((n_6819 * 128) + x_6817), p_6826);;
                l_g_PS9_6530.seti(((n_6819 * 128) + x_6817), (if ((p_6826 + 1) == 192) { 0 } else { (p_6826 + 1) }));;
                l_g_FR9_6531.set(((n_6819 * 128) + x_6817), (((x_6817 as f64) + ox_6829) - (i64f(m::floor(((x_6817 as f64) + ox_6829))) as f64)));;
                x_6817 = x_6817 + 1;
            }
            n_6819 = n_6819 + 1;
        }
        y_6818 = 0;;
        'l4: while (y_6818 < 34) {
            let _ = self.g_DR9_6526.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_VR9_6527.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_AR9_6528.fill(1e-7, f64::NAN, f64::NAN);
            n_2_9570 = 0;;
            'l5: while (n_2_9570 < act_6815.len()) {
                i_2_9569 = act_6815.get(n_2_9570);;
                m_6820 = self.g_CM_6505.getf(i_2_9569);;
                wi_6838 = w_6814.getf(i_2_9569);;
                md_6839 = m_6820.d_.get();;
                m0_6840 = m_6820.v_.r().get(0);;
                m1_6841 = m_6820.v_.r().get(1);;
                m2_6842 = m_6820.v_.r().get(2);;
                x_3_9575 = 0;;
                'l6: while (x_3_9575 < 97) {
                    g_6835 = ((n_2_9570 * 128) + x_3_9575);;
                    p_3_9578 = ((y_6818 * 192) + l_g_PR9_6529.geti(g_6835));;
                    p2_6843 = ((y_6818 * 192) + l_g_PS9_6530.geti(g_6835));;
                    f_6828 = l_g_FR9_6531.get(g_6835);;
                    e_6836 = (md_6839.get(p_3_9578) + ((md_6839.get(p2_6843) - md_6839.get(p_3_9578)) * f_6828));;
                    { let t0 = x_3_9575; let t1 = l_g_DR9_6526.get(t0); let t2 = (t1 + (wi_6838 * e_6836)); l_g_DR9_6526.set(t0, t2);  };
                    if (e_6836 > (-0.95)) {
                        q_6827 = (if (f_6828 < 0.5) { p_3_9578 } else { p2_6843 });;
                        u_6837 = (wi_6838 * (e_6836 + 1.0));;
                        { let t3 = x_3_9575; let t4 = l_g_VR9_6527.get(t3); let t5 = (t4 + (u_6837 * (((m0_6840.get(q_6827) * dv_6830) + (m1_6841.get(q_6827) * uv_6831)) + (m2_6842.get(q_6827) * nv_6832)))); l_g_VR9_6527.set(t3, t5);  };
                        { let t6 = x_3_9575; let t7 = l_g_AR9_6528.get(t6); let t8 = (t7 + u_6837); l_g_AR9_6528.set(t6, t8);  };
                    }
                    x_3_9575 = x_3_9575 + 1;
                }
                n_2_9570 = n_2_9570 + 1;
            }
            x_4_9576 = 0;; j_6825 = ((y_6818 * 128) * 3);;
            'l7: while (x_4_9576 < 97) {
                'c7: {
                    if (self.g_GT_6478.r().geti(((y_6818 * 128) + x_4_9576)) > 3) {
                        break 'c7;
                    }
                    d_6822 = l_g_DR9_6526.get(x_4_9576);;
                    v_6823 = l_g_VR9_6527.get(x_4_9576);;
                    a_6824 = l_g_AR9_6528.get(x_4_9576);;
                    d_6822 = (d_6822 * 1.5);;
                    if (d_6822 <= 0.02) {
                        break 'c7;
                    }
                    if (d_6822 > 1.0) {
                        d_6822 = 1.0;;
                    }
                    if (y_6818 > 23) {
                        d_6822 = (d_6822 * (1.0 - self.f_smooth01_150_4(y_6818, 23, 34)));;
                    }
                    v_6823 = (v_6823 / a_6824);;
                    if (lf_6813 > 0) {
                        f_3_9588 = (1.0 - (m::sqrt(((((x_4_9576 as f64) - L_6833) * ((x_4_9576 as f64) - L_6833)) + ((((y_6818 as f64) - M_6834) * ((y_6818 as f64) - M_6834)) * 2.4))) / 34.0));;
                        if (f_3_9588 > 0.0) {
                            v_6823 = (v_6823 + ((f_3_9588 * (lf_6813 as f64)) * 0.8));;
                        }
                    }
                    n_3_9571 = (i32f((v_6823 * 24.0)) | i32i(0));;
                    n_4_9572 = (if (n_3_9571 < 0) { 0 } else { (if (n_3_9571 > 23) { 23 } else { n_3_9571 }) });;
                    n_4_9572 = (n_4_9572 * 3);;
                    { let t9 = j_6825; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((R_6821.get(n_4_9572) - (l_g_fb_5.geti(j_6825) as f64)) * d_6822)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (j_6825 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((R_6821.get((n_4_9572 + 1)) - (l_g_fb_5.geti((j_6825 + 1)) as f64)) * d_6822)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (j_6825 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((R_6821.get((n_4_9572 + 2)) - (l_g_fb_5.geti((j_6825 + 2)) as f64)) * d_6822)); l_g_fb_5.set(t15, t17);  };
                }
                x_4_9576 = x_4_9576 + 1; j_6825 = (j_6825 + 3);;
            }
            y_6818 = y_6818 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S20>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8597: f64 = f64::NAN;
        let mut u_4_8599: f64 = f64::NAN;
        let mut n_2_8601: i64 = 0;
        let mut n_3_8602: i64 = 0;
        c_3883 = f_3879.c_.get();
        i_3884 = 0;;
        'l1: while (i_3884 < 8) {
            if tones_3882.clone().some() {
                u_3886 = (((i_3884 as f64) / 7.0) * ((tones_3882.len() - 1) as f64));;
                k_3887 = (tones_3882.len() - 2).min(i64f(m::floor(u_3886)));;
                u_3886 = (u_3886 - (k_3887 as f64));;
                n_3885 = 0;;
                'l2: while (n_3885 < 3) {
                    c_3883.set(((i_3884 * 3) + n_3885), (tones_3882.at(k_3887).get(n_3885) + ((tones_3882.at((k_3887 + 1)).get(n_3885) - tones_3882.at(k_3887).get(n_3885)) * u_3886)));;
                    n_3885 = n_3885 + 1;
                }
            } else {
                n_2_8601 = 0;;
                'l3: while (n_2_8601 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8601), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8601) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8601) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8601) * hw_3880[2])));;
                    n_2_8601 = n_2_8601 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8597 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8597)) + (self.f_lum_601(&b_3889) * u_2_8597)));;
                    n_3_8602 = 0;;
                    'l4: while (n_3_8602 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8602) * (1.0 - u_2_8597)) + (b_3889.get(n_3_8602) * u_2_8597)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8602); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8602))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8602 = n_3_8602 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8599 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8599)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8599)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_8599)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S20>, hw_3846: [f64; 3]) {
        let mut m_3847: R<S22> = <R<S22>>::u();
        let mut w_3848: f64 = f64::NAN;
        let mut h_3849: f64 = f64::NAN;
        let mut s_3850: f64 = f64::NAN;
        let mut A_3851: Ta<f32> = <Ta<f32>>::u();
        let mut H_3852: Ta<f32> = <Ta<f32>>::u();
        let mut U_3853: Ta<f32> = <Ta<f32>>::u();
        let mut r_3854: f64 = f64::NAN;
        let mut x_3855: i64 = 0;
        let mut y_3856: f64 = f64::NAN;
        let mut p_3857: f64 = f64::NAN;
        let mut q_3858: f64 = f64::NAN;
        let mut X_3859: f64 = f64::NAN;
        let mut Y_3860: f64 = f64::NAN;
        let mut i_3861: i64 = 0;
        let mut j_3862: i64 = 0;
        let mut u_3863: f64 = f64::NAN;
        let mut v_3864: f64 = f64::NAN;
        let mut a_3865: f64 = f64::NAN;
        let mut b_3866: f64 = f64::NAN;
        let mut c_3867: f64 = f64::NAN;
        let mut d_3868: f64 = f64::NAN;
        let mut e_3869: f64 = f64::NAN;
        let mut t_3870: f64 = f64::NAN;
        let mut fx_3871: f64 = f64::NAN;
        let mut fy_3872: f64 = f64::NAN;
        let mut ax_3873: f64 = f64::NAN;
        let mut ay_3874: f64 = f64::NAN;
        let mut hu_3875: f64 = f64::NAN;
        let mut hd_3876: f64 = f64::NAN;
        let mut g_3877: f64 = f64::NAN;
        let mut q_2_8584: f64 = f64::NAN;
        m_3847 = f_3845.m_.get();
        w_3848 = m_3847.w_.get();
        h_3849 = m_3847.h_.get();
        s_3850 = (w_3848 + 2.0);
        A_3851 = m_3847.A_.get();
        H_3852 = m_3847.H_.get();
        U_3853 = m_3847.U_.get();
        r_3854 = f_3845.row_.get();
        t_3870 = (f_3845.t_.get() + f_3845.id_.get());
        fx_3871 = (0.17 / m_3847.sx_.get());
        fy_3872 = (0.17 / m_3847.sy_.get());
        ax_3873 = (2.5 * m_3847.sx_.get());
        ay_3874 = (2.1 * m_3847.sy_.get());
        hu_3875 = hw_3846[1];
        hd_3876 = (hw_3846[0] + hw_3846[2]);
        y_3856 = (if tr(f_3845.fresh_.get()) { 0.0 } else { r_3854 });;
        'l1: while (y_3856 < h_3849) {
            g_3877 = (1.0 - ((0.6 * y_3856) / h_3849));;
            x_3855 = 0;;
            'l2: while ((x_3855 as f64) < w_3848) {
                'c2: {
                    p_3857 = ((y_3856 * w_3848) + (x_3855 as f64));;
                    q_3858 = ((((y_3856 + 1.0) * s_3850) + (x_3855 as f64)) + 1.0);;
                    if (((((A_3851.getf(q_3858) + A_3851.getf((q_3858 - 1.0))) + A_3851.getf((q_3858 + 1.0))) + A_3851.getf((q_3858 - s_3850))) + A_3851.getf((q_3858 + s_3850))) == 0.0) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    X_3859 = (((x_3855 + 1) as f64) + ((self.f_nz_591(((x_3855 as f64) * fx_3871), ((y_3856 * fy_3872) + (t_3870 * 0.1))) * ax_3873) * g_3877));;
                    Y_3860 = ((y_3856 + 1.0) + ((self.f_nz_591((((x_3855 as f64) * fx_3871) + 31.0), (((y_3856 * fy_3872) + (t_3870 * 0.13)) + 9.0)) * ay_3874) * g_3877));;
                    if (X_3859 < 1.0) {
                        X_3859 = 1.0;;
                    } else {
                        if (X_3859 > w_3848) {
                            X_3859 = w_3848;;
                        }
                    }
                    if (Y_3860 < 1.0) {
                        Y_3860 = 1.0;;
                    } else {
                        if (Y_3860 > h_3849) {
                            Y_3860 = h_3849;;
                        }
                    }
                    i_3861 = (i32f(X_3859) | i32i(0));;
                    j_3862 = (i32f(Y_3860) | i32i(0));;
                    u_3863 = (X_3859 - (i_3861 as f64));;
                    v_3864 = (Y_3860 - (j_3862 as f64));;
                    q_2_8584 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8584) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8584 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8584 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8584 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8584) * a_3865) + (H_3852.getf((q_2_8584 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8584 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8584 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8584) * a_3865) + (U_3853.getf((q_2_8584 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8584 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8584 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3892: &R<S20>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S20>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Ta<u8>) {
        let mut m_3900: R<S22> = <R<S22>>::u();
        let mut R_3901: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3902: i64 = 0;
        let mut x_3903: i64 = 0;
        let mut y_3904: f64 = f64::NAN;
        let mut r_3905: [f64; 4] = <[f64; 4]>::u();
        let mut a_3906: f64 = f64::NAN;
        let mut e_3907: f64 = f64::NAN;
        let mut j_3908: f64 = f64::NAN;
        let mut d_3909: i64 = 0;
        let mut xs_3910: i64 = 0;
        let mut x0_3911: f64 = f64::NAN;
        let mut x1_3912: f64 = f64::NAN;
        let mut sl_3913: f64 = f64::NAN;
        let mut n_3914: f64 = f64::NAN;
        let mut c_3915: Ta<f64> = <Ta<f64>>::u();
        let mut K_3916: f64 = f64::NAN;
        m_3900 = f_3894.m_.get();
        R_3901 = m_3900.rn_.get();
        c_3915 = f_3894.c_.get();
        K_3916 = (148.0 * m_3900.sx_.get());
        i_3902 = 0;;
        'l1: while (i_3902 < R_3901.len()) {
            r_3905 = R_3901.get(i_3902);;
            x0_3911 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[1]) } else { (r_3905[0] + 10.0) }) * m_3900.sx_.get());;
            x1_3912 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[0]) } else { (r_3905[1] + 10.0) }) * m_3900.sx_.get());;
            sl_3913 = (((if m_3900.fl_.get() { (-1) } else { 1 }) as f64) * r_3905[3]);;
            x_3903 = i64f(m::ceil(x0_3911));;
            'l2: while (((x_3903 as f64) < x1_3912) && ((x_3903 as f64) < K_3916)) {
                'c2: {
                    if (m_3900.by_.r().geti(x_3903) < 0) {
                        break 'c2;
                    }
                    e_3907 = ((m::min(m::min(1.0, ((((x_3903 as f64) - x0_3911) + 1.0) / (7.0 * m_3900.sx_.get()))), ((x1_3912 - (x_3903 as f64)) / (7.0 * m_3900.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3903 as f64) * 0.23) / m_3900.sx_.get()) + 7.0), ((f_3894.t_.get() * 0.14) + ((i_3902 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3903 as f64) * 0.7), ((f_3894.t_.get() * 0.3) + 20.0))))) * f_3894.rain_.get());;
                    if (e_3907 <= 0.02) {
                        break 'c2;
                    }
                    y_3904 = (m_3900.Y_.get() + (m_3900.by_.r().geti(x_3903) as f64));;
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603_0(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
                    d_3909 = 0;;
                    'l3: while ((d_3909 as f64) < n_3914) {
                        'c3: {
                            xs_3910 = ((X_3898 + x_3903) - i64f(m::round(((((y_3904 + (d_3909 as f64)) - m_3900.Y_.get()) - (26.0 * m_3900.sy_.get())) * sl_3913))));;
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !(mask_3899.getif((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64))) != 0))) {
                                break 'c3;
                            }
                            a_3906 = (e_3907 * (1.0 - ((d_3909 as f64) / n_3914)));;
                            j_3908 = ((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)) * 3.0);;
                            { let t0 = j_3908; let t1 = buf_3895.getif(t0); let t2 = ((t1 as f64) + ((c_3915.get(6) - (buf_3895.getif(j_3908) as f64)) * a_3906)); buf_3895.setf(t0, t2);  };
                            { let t3 = (j_3908 + 1.0); let t4 = buf_3895.getif(t3); let t5 = ((t4 as f64) + ((c_3915.get(7) - (buf_3895.getif((j_3908 + 1.0)) as f64)) * a_3906)); buf_3895.setf(t3, t5);  };
                            { let t6 = (j_3908 + 2.0); let t7 = buf_3895.getif(t6); let t8 = ((t7 as f64) + ((c_3915.get(8) - (buf_3895.getif((j_3908 + 2.0)) as f64)) * a_3906)); buf_3895.setf(t6, t8);  };
                        }
                        d_3909 = d_3909 + 1;
                    }
                }
                x_3903 = x_3903 + 1;
            }
            i_3902 = i_3902 + 1;
        }
    }

    fn f_R_607(&self, sd_3923: f64, r_3934: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3923, (50 + { let o_ = r_3934.get(); r_3934.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S20>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S20>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Ta<u8>) {
        let mut m_3922: R<S22> = <R<S22>>::u();
        let mut sd_3923: f64 = f64::NAN;
        let mut i_3924: i64 = 0;
        let mut k_3925: i64 = 0;
        let mut x_3926: i64 = 0;
        let mut y_3927: f64 = f64::NAN;
        let mut y0_3928: f64 = f64::NAN;
        let mut g_3929: f64 = f64::NAN;
        let mut n_3930: i64 = 0;
        let mut d_3931: i64 = 0;
        let mut v_3932: f64 = f64::NAN;
        let mut run_3933: f64 = f64::NAN;
        let r_3934 = Cell::new(0);
        let mut bn_3935: i64 = 0;
        let mut bx_3936: f64 = f64::NAN;
        let mut by_3937: f64 = f64::NAN;
        let mut len_3938: f64 = f64::NAN;
        let mut ok_3939: i64 = 0;
        let mut S_3940: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3941: i64 = 0;
        let mut best_3942: i64 = 0;
        let mut bo_3943: f64 = f64::NAN;
        let mut xx_3944: f64 = f64::NAN;
        let mut lean_3945: f64 = f64::NAN;
        let mut lean_2_8620: f64 = f64::NAN;
        let mut run_2_8621: i64 = 0;
        let mut x_3_8623: i64 = 0;
        let mut k_3_8625: i64 = 0;
        let mut k_4_8626: f64 = f64::NAN;
        let mut k_5_8627: i64 = 0;
        let mut k_6_8628: i64 = 0;
        let mut k_7_8629: i64 = 0;
        let mut y0_3_8631: f64 = f64::NAN;
        let mut g_3_8633: f64 = f64::NAN;
        let mut n_3_8635: f64 = f64::NAN;
        let mut y_3_8638: f64 = f64::NAN;
        let mut y_4_8639: i64 = 0;
        let mut v_3_8641: f64 = f64::NAN;
        let mut v_4_8642: f64 = f64::NAN;
        let mut xx_2_8643: f64 = f64::NAN;
        let mut d_2_8644: i64 = 0;
        let mut i_3_8646: i64 = 0;
        let mut bn_3_8648: i64 = 0;
        m_3922 = f_3917.m_.get();
        sd_3923 = ((f_3917.id_.get() + (f_3917.storm_.get() * 31.0)) + (f_3917.nb_.get() * 7.0));
        r_3934.set(0);
        S_3940 = Arr::<[f64; 3]>::of(vec![]);
        best_3942 = (-1);
        bo_3943 = -1.0;
        f_3917.pn_.set(0.0);;
        f_3917.bid_.set(f_3917.nb_.get());;
        lean_3945 = ((f_3917.free_.get()[0] + f_3917.free_.get()[1]) / 2.0);;
        run_3933 = (((f_3917.free_.get()[1] - f_3917.free_.get()[0]) * 0.5) + 6.0);;
        tr_3941 = 0;;
        'l1: while (tr_3941 < 18) {
            'c1: {
                x_3926 = i64f(m::round((lean_3945 + (((self.f_R_607(sd_3923, &r_3934) * 2.0) - 1.0) * run_3933))));;
                if (((x_3926 as f64) < (f_3917.x0_.get() + 4.0)) || ((x_3926 as f64) > (f_3917.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3925 = (x_3926 - X_3918);;
                if (((k_3925 < 0) || ((k_3925 as f64) >= m_3922.w_.get())) || (m_3922.by_.r().geti(k_3925) < 0)) {
                    break 'c1;
                }
                y0_3928 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3925) as f64));;
                g_3929 = self.f_gnd_603_0(&f_3917, x_3926);;
                ok_3939 = { let a_ = 0; n_3930 = a_; a_ };;
                y_3927 = y0_3928;;
                'l2: while (y_3927 < g_3929) {
                    n_3930 = n_3930 + 1;
                    if (!mask_3921.clone().some() || (((mask_3921.getif(((y_3927 * bw_3919) + (x_3926 as f64))) != 0) && (mask_3921.getif((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)) != 0)) && (mask_3921.getif((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0)) != 0))) {
                        ok_3939 = ok_3939 + 1;
                    }
                    y_3927 = y_3927 + 1.0;
                }
                if (n_3930 < 4) {
                    break 'c1;
                }
                v_3932 = (((((ok_3939 as f64) / (n_3930 as f64)) + (0.35 * m::min(1.0, (((m_3922.by_.r().geti(k_3925) - m_3922.ty_.r().geti(k_3925)) as f64) / (17.0 * m_3922.sy_.get()))))) - ((0.25 * m::abs(((x_3926 as f64) - f_3917.px_.get()))) / (f_3917.x1_.get() - f_3917.x0_.get()))) + (0.1 * self.f_R_607(sd_3923, &r_3934)));;
                if ((((ok_3939 as f64) / (n_3930 as f64)) > 0.6) && (v_3932 > bo_3943)) {
                    bo_3943 = v_3932;;
                    best_3942 = x_3926;;
                }
            }
            tr_3941 = tr_3941 + 1;
        }
        if (best_3942 < 0) {
            return;
        }
        x_3_8623 = best_3942;;
        k_3_8625 = (x_3_8623 - X_3918);;
        y0_3_8631 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8625) as f64));;
        g_3_8633 = self.f_gnd_603_0(&f_3917, x_3_8623);;
        f_3917.bx_.set((x_3_8623 as f64));;
        f_3917.by_.set(y0_3_8631);;
        n_3_8635 = (g_3_8633 - y0_3_8631);;
        lean_2_8620 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8641 = 0.0;;
        run_2_8621 = 0;;
        xx_3944 = (x_3_8623 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8638 = (y0_3_8631 - 3.0);;
        'l3: while (y_3_8638 < g_3_8633) {
            if ({ let o_ = run_2_8621; run_2_8621 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8623 as f64))) > (3.0 + (n_3_8635 * 0.2))) { (if (xx_3944 > (x_3_8623 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8626 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8641 = (((d_3931 as f64) * (if (k_4_8626 < 0.3) { 0.2 } else { (if (k_4_8626 < 0.65) { 0.5 } else { (if (k_4_8626 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8620);;
                run_2_8621 = (if ((v_3_8641 * v_3_8641) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8641), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8627 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8638, (if (y_3_8638 < y0_3_8631) { (0.35 + (0.2 * ((y_3_8638 - y0_3_8631) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8627 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8627 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8627) {
                    self.f_put_606(bn_3935, y_3_8638, (if (y_3_8638 < y0_3_8631) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8627 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8638, v_3_8641]);
            y_3_8638 = y_3_8638 + 1.0;
        }
        bn_3_8648 = (if (n_3_8635 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8646 = 0;;
        'l5: while (i_3_8646 < bn_3_8648) {
            'c5: {
                k_6_8628 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8646 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8648 as f64))) * n_3_8635))));;
                if (k_6_8628 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8628)[0];;
                by_3937 = S_3940.at(k_6_8628)[1];;
                d_2_8644 = (if ((i_3_8646 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8644 = (-d_2_8644);;
                }
                len_3938 = m::min(((g_3_8633 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8635)))) as f64));;
                v_4_8642 = ((d_2_8644 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8643 = (bx_3936 + (d_2_8644 as f64));;
                y_4_8639 = 1;;
                'l6: while ((y_4_8639 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8643)), (by_3937 + (y_4_8639 as f64)), (0.72 - ((0.5 * (y_4_8639 as f64)) / len_3938)), &f_3917);
                    k_7_8629 = i64f(m::round(xx_2_8643));;
                    xx_2_8643 = (xx_2_8643 + (v_4_8642 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8643)) - k_7_8629)).abs() > 1) && ((y_4_8639 as f64) < len_3938)) {
                        self.f_put_606((k_7_8629 + d_2_8644), (by_3937 + (y_4_8639 as f64)), (0.66 - ((0.5 * (y_4_8639 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8639 = y_4_8639 + 1;
                }
            }
            i_3_8646 = i_3_8646 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S20>, bh_3954: f64, mask_3957: &Ta<u8>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7347: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !(mask_3957.getif((((y_3972 as f64) * bw_3953) + (x_3971 as f64))) != 0))) {
            return;
        }
        j_7347 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7347; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7347) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7347 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7347 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7347 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7347 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S20>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Ta<u8>) {
        let mut i_3958: i64 = 0;
        let mut x_3959: i64 = 0;
        let mut y_3960: i64 = 0;
        let mut a_3961: f64 = f64::NAN;
        let mut k_3963: i64 = 0;
        let mut b_3964: f64 = f64::NAN;
        let mut core_3965: f64 = f64::NAN;
        let mut hr_3966: f64 = f64::NAN;
        let mut hg_3967: i64 = 0;
        let mut hb_3968: f64 = f64::NAN;
        let mut q_3969: f64 = f64::NAN;
        let mut q_2_8656: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956[1]));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956[1]));
        if !same(f_3951.bid_.get(), f_3951.nb_.get()) {
            self.f_forge_605(&f_3951, X_3955, bw_3953, bh_3954, &mask_3957);
        }
        k_3963 = 0;;
        'l1: while (k_3963 < 2) {
            i_3958 = 0;;
            'l2: while ((i_3958 as f64) < f_3951.pn_.get()) {
                x_3959 = f_3951.pp_.r().geti((i_3958 * 2));;
                y_3960 = f_3951.pp_.r().geti(((i_3958 * 2) + 1));;
                a_3961 = f_3951.pa_.r().get(i_3958);;
                if !(k_3963 != 0) {
                    q_3969 = (((0.3 * b_3964) * a_3961) * a_3961);;
                    if (q_3969 > 0.02) {
                        self.f_dot_609((x_3959 - 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                        self.f_dot_609((x_3959 + 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                    }
                } else {
                    q_2_8656 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8656)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8656)), (hb_3968 + ((246.0 - hb_3968) * q_2_8656)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S20>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Ta<u8>) {
        let mut m_3985: R<S22> = <R<S22>>::u();
        let mut c_3986: Ta<f64> = <Ta<f64>>::u();
        let mut w_3987: f64 = f64::NAN;
        let mut h_3988: f64 = f64::NAN;
        let mut X_3989: i64 = 0;
        let mut Y_3990: f64 = f64::NAN;
        let mut x_3991: f64 = f64::NAN;
        let mut y_3992: i64 = 0;
        let mut p_3993: f64 = f64::NAN;
        let mut a_3994: f64 = f64::NAN;
        let mut v_3995: f64 = f64::NAN;
        let mut g_3996: f64 = f64::NAN;
        let mut i_3997: i64 = 0;
        let mut j_3998: f64 = f64::NAN;
        let mut k_3999: f64 = f64::NAN;
        let mut q_4000: f64 = f64::NAN;
        let mut n_4001: f64 = f64::NAN;
        let mut H_4002: f64 = f64::NAN;
        let mut xa_4003: f64 = f64::NAN;
        let mut xb_4004: f64 = f64::NAN;
        let mut F_4005: f64 = f64::NAN;
        let mut e_4006: i64 = 0;
        let mut Z_4007: f64 = f64::NAN;
        let mut E_4008: R<S23> = <R<S23>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8658: f64 = f64::NAN;
        let mut R_2_8659: f64 = f64::NAN;
        let mut x_3_8662: f64 = f64::NAN;
        let mut x_4_8663: f64 = f64::NAN;
        let mut v_3_8665: f64 = f64::NAN;
        let mut v_4_8666: f64 = f64::NAN;
        let mut v_5_8667: f64 = f64::NAN;
        let mut v_6_8668: f64 = f64::NAN;
        let mut v_7_8669: f64 = f64::NAN;
        let mut v_8_8670: f64 = f64::NAN;
        let mut y_3_8672: f64 = f64::NAN;
        let mut y_4_8673: f64 = f64::NAN;
        let mut E_2_8675: R<S23> = <R<S23>>::u();
        let mut q_2_8676: f64 = f64::NAN;
        let mut p_3_8678: f64 = f64::NAN;
        let mut j_3_8681: f64 = f64::NAN;
        let mut i_3_8685: f64 = f64::NAN;
        m_3985 = f_3977.m_.get();
        c_3986 = f_3977.c_.get();
        e_4006 = 0;
        Z_4007 = m::min(1.0, (f_3977.sl_.get() * 7.0));
        lv_4012 = f_3977.levels_.get();
        if (!tr(f_3977.on_.get()) || !m_3985.clone().some()) {
            return;
        }
        w_3987 = m_3985.w_.get();;
        h_3988 = m_3985.h_.get();;
        L_4009 = m_3985.L_.r().get(0);;
        M_4010 = m_3985.L_.r().get(1);;
        X_3989 = i64f(m::round(f_3977.X_.get()));;
        Y_3990 = m_3985.Y_.get();;
        self.f_ramp_602(&f_3977, hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, hw_3981);
        hz_4013 = (if sky_3982.clone().some() { sky_3982.get((sky_3982.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3977.rain_.get() > 0.0) {
            self.f_rain_604(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &mask_3984);
        }
        F_4005 = f_3977.flash_.get();;
        if (F_4005 > 0.01) {
            R_4011 = ((15.0 * m_3985.sx_.get()) + 2.0);;
            x_3991 = (-L_4009);;
            'l1: while (x_3991 < (w_3987 + M_4010)) {
                v_3995 = (((x_3991 + (X_3989 as f64)) - f_3977.fx_.get()) / R_4011);;
                m_3985.gx_.r().setf((x_3991 + 50.0), m::exp(((-v_3995) * v_3995)));;
                x_3991 = x_3991 + 1.0;
            }
            R_2_8659 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8665 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8659);;
                if (v_3_8665 > 0.0) {
                    v_3_8665 = (v_3_8665 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8665) * v_3_8665)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8672 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8672 < h_3988) && ((y_3_8672 + Y_3990) < f_3977.y1_.get())) && ((y_3_8672 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8672 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8662 = xa_4003;;
            'l4: while (x_3_8662 < xb_4004) {
                'c4: {
                    e_2_8658 = 0.0;;
                    if ((x_3_8662 < 0.0) || (x_3_8662 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8662 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8662 < 0.0) { (((y_3_8672 * L_4009) - 1.0) - x_3_8662) } else { (((y_3_8672 * M_4010) + x_3_8662) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8658 = E_4008.m_.r().getf((if (x_3_8662 < 0.0) { (-1.0 - x_3_8662) } else { (x_3_8662 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8672 * w_3987) + x_3_8662);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8662 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8662));;
                            } else {
                                if (x_3_8662 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8662 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8672 + Y_3990) * bw_3979) + x_3_8662) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !(mask_3984.getif(j_3998) != 0)) {
                        break 'c4;
                    }
                    v_4_8666 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8658 != 0.0) {
                        v_4_8666 = (v_4_8666 + ((E_4008.v_.r().getf(q_4000) - v_4_8666) * e_2_8658));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8662 + 50.0)) * m_3985.gy_.r().getf(y_3_8672));;
                        v_4_8666 = (v_4_8666 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8666))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8667 = ((((i64f(m::floor(((v_4_8666 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8667 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8667 = 7.99;;
                        }
                        k_3999 = (v_5_8667 - ((i32f(v_5_8667) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8667) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8666) | i32i(0));;
                        v_4_8666 = (v_4_8666 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8666 } else { (if (v_4_8666 > 0.68) { ((v_4_8666 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3997 > 7) && (F_4005 == 0.0)) {
                        i_3997 = 7;;
                        k_3999 = 0.0;;
                    } else {
                        if (i_3997 > 8) {
                            i_3997 = 9;;
                            k_3999 = 0.0;;
                        }
                    }
                    q_4000 = ((i_3997 * 3) as f64);;
                    j_3998 = (j_3998 * 3.0);;
                    n_4001 = (H_4002 * (1.0 - g_3996));;
                    v_6_8668 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8668 = (v_6_8668 + ((hz_4013.get(0) - v_6_8668) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8668 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8669 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8669 = (v_7_8669 + ((hz_4013.get(1) - v_7_8669) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8669 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8670 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8670 = (v_8_8670 + ((hz_4013.get(2) - v_8_8670) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8670 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8662 = x_3_8662 + 1.0;
            }
            y_3_8672 = y_3_8672 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8673 = f_3977.y0_.get();;
            'l5: while (y_4_8673 < Y_3990) {
                x_4_8663 = f_3977.x0_.get();;
                'l6: while (x_4_8663 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8678 = (x_4_8663 - (X_3989 as f64));;
                        if ((p_3_8678 < (-L_4009)) || (p_3_8678 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8678 < 0.0) || (p_3_8678 >= w_3987)) {
                            E_2_8675 = m_3985.en_.r().get((if (p_3_8678 < 0.0) { 0 } else { 1 }));;
                            q_2_8676 = (if (p_3_8678 < 0.0) { (-1.0 - p_3_8678) } else { (p_3_8678 - w_3987) });;
                            if ((E_2_8675.k_.r().getf(q_2_8676) * m_3985.a_.r().get(E_2_8675.p_.r().getif(q_2_8676))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8678) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8681 = (((y_4_8673 * bw_3979) + x_4_8663) * 3.0);;
                        if (mask_3984.clone().some() && !(mask_3984.getif((j_3_8681 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8685 = (((Y_3990 * bw_3979) + x_4_8663) * 3.0);;
                        buf_3978.setif(j_3_8681, buf_3978.getif(i_3_8685));;
                        buf_3978.setif((j_3_8681 + 1.0), buf_3978.getif((i_3_8685 + 1.0)));;
                        buf_3978.setif((j_3_8681 + 2.0), buf_3978.getif((i_3_8685 + 2.0)));;
                    }
                    x_4_8663 = x_4_8663 + 1.0;
                }
                y_4_8673 = y_4_8673 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_storm9_1019(&self, k_7282: &R<S12>, S_7283: &R<S8>, Q_7284: &Arr<Arr<f64>>) {
        let mut i_7285: i64 = 0;
        if !self.g_SKM_6606.get().some() {
            self.g_SKM_6606.set(Ta::<u8>::new(((128 * 64) as f64)));;
            i_7285 = 0;;
            'l1: while (i_7285 < (128 * 64)) {
                self.g_SKM_6606.r().seti(i_7285, (if (self.g_GT_6478.r().geti(i_7285) > 3) { 0 } else { 1 }));;
                i_7285 = i_7285 + 1;
            }
        }
        self.f_draw_610(&S_7283.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7282.dw_.get(), k_7282.uW_.get(), k_7282.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7284.get(0), Q_7284.get(1), Q_7284.get(2)]), &<Arr<Arr<f64>>>::u(), &self.g_SKM_6606.get());
    }

    fn f_rainbow_981(&self, k_6865: &R<S12>, S_6866: &R<S8>) {
        let mut a_6867: f64 = f64::NAN;
        let mut x_6868: i64 = 0;
        let mut y_6869: i64 = 0;
        let mut d_6870: f64 = f64::NAN;
        a_6867 = S_6866.d[31].get();
        if (a_6867 < 0.02) {
            return;
        }
        if !self.g_RQ_6538.get().some() {
            self.g_RQ_6538.set((Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) }));;
        }
        y_6869 = 4;;
        'l1: while (y_6869 < 50) {
            x_6868 = 0;;
            'l2: while (x_6868 < 78) {
                d_6870 = m::sqrt(((((x_6868 - 34) * (x_6868 - 34)) + ((y_6869 - 52) * (y_6869 - 52))) as f64));;
                if ((d_6870 < 43.0) && (d_6870 >= 37.0)) {
                    self.f_dot9_974_0(x_6868, y_6869, &self.g_RQ_6538.r().get(5.min((i32f((43.0 - d_6870)) | i32i(0)))), ((0.5 * a_6867) * m::min(m::min(1.0, ((43.0 - d_6870) * 1.2)), ((d_6870 - 36.4) * 1.2))));
                }
                x_6868 = x_6868 + 1;
            }
            y_6869 = y_6869 + 1;
        }
    }

    fn f_bandAt_982(&self, S_6871: &R<S8>, x_6872: i64, y_6873: i64) -> f64 {
        let mut a_6874: f64 = f64::NAN;
        a_6874 = (((x_6872 as f64) + ((y_6873 as f64) * 0.7)) - S_6871.d[22].get());
        a_6874 = (a_6874 - ((i64f(m::floor((a_6874 / 80.0))) * 80) as f64));;
        return a_6874;
    }

    fn f_farland_1002(&self, k_7096: &R<S12>, S_7097: &R<S8>, Q_7098: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7099: i64 = 0;
        let mut y_7100: i64 = 0;
        let mut x_7101: i64 = 0;
        let mut j_7102: i64 = 0;
        let mut t_7103: i64 = 0;
        let mut a_7104: f64 = f64::NAN;
        let mut q0_7105: f64 = f64::NAN;
        let mut q1_7106: f64 = f64::NAN;
        let mut q2_7107: f64 = f64::NAN;
        let mut PS_7108: Arr<f64> = <Arr<f64>>::u();
        let mut PL_7109: Arr<f64> = <Arr<f64>>::u();
        let mut FO_7110: Arr<f64> = <Arr<f64>>::u();
        let mut VA_7111: Arr<f64> = <Arr<f64>>::u();
        let mut RI_7112: Arr<f64> = <Arr<f64>>::u();
        let mut HZQ_7113: Arr<f64> = <Arr<f64>>::u();
        let mut sc_7114: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7115: Arr<f64> = <Arr<f64>>::u();
        let mut cov_7116: f64 = f64::NAN;
        let mut sh_7117: f64 = f64::NAN;
        let mut D_7118: Arr<f64> = <Arr<f64>>::u();
        let mut u_7119: f64 = f64::NAN;
        let mut wide_7120: f64 = f64::NAN;
        let mut gl_7121: f64 = f64::NAN;
        let mut v_7122: f64 = f64::NAN;
        let mut a_2_9727: f64 = f64::NAN;
        let mut a_3_9728: f64 = f64::NAN;
        let mut a_4_9729: f64 = f64::NAN;
        let mut a_5_9730: f64 = f64::NAN;
        let mut a_6_9731: f64 = f64::NAN;
        let mut a_7_9732: f64 = f64::NAN;
        PS_7108 = Q_7098.get(7);
        PL_7109 = Q_7098.get(8);
        FO_7110 = Q_7098.get(9);
        VA_7111 = Q_7098.get(10);
        RI_7112 = Q_7098.get(11);
        HZQ_7113 = Q_7098.get(2);
        sc_7114 = k_7096.sc_.get();
        s2_7115 = k_7096.sc2_.get();
        cov_7116 = S_7097.d[4].get();
        sh_7117 = (m::max(0.0, (k_7096.shade_.get() - 0.36)) * 1.5);
        D_7118 = k_7096.shq_.get();
        u_7119 = k_7096.uW_.get();
        wide_7120 = (1.0 + (S_7097.d[5].get() * 1.1));
        y_7100 = 18;;
        'l1: while (y_7100 < 64) {
            x_7101 = 0;; i_7099 = (y_7100 * 128);; j_7102 = (i_7099 * 3);;
            'l2: while (x_7101 < 90) {
                'c2: {
                    t_7103 = self.g_GT_6478.r().geti(i_7099);;
                    if (t_7103 == 0) {
                        break 'c2;
                    }
                    if (t_7103 > 3) {
                        break 'c2;
                    }
                    a_7104 = self.g_GA_6479.r().get(i_7099);;
                    if (t_7103 == 1) {
                        a_7104 = (a_7104 + ((self.g_GB_6480.r().get(i_7099) - a_7104) * u_7119));;
                        q0_7105 = (PS_7108.get(0) + ((PL_7109.get(0) - PS_7108.get(0)) * a_7104));;
                        q1_7106 = (PS_7108.get(1) + ((PL_7109.get(1) - PS_7108.get(1)) * a_7104));;
                        q2_7107 = (PS_7108.get(2) + ((PL_7109.get(2) - PS_7108.get(2)) * a_7104));;
                        a_2_9727 = self.g_GD_6483.r().get(i_7099);;
                        q0_7105 = (q0_7105 + ((PS_7108.get(0) - q0_7105) * a_2_9727));;
                        q1_7106 = (q1_7106 + ((PS_7108.get(1) - q1_7106) * a_2_9727));;
                        q2_7107 = (q2_7107 + ((PS_7108.get(2) - q2_7107) * a_2_9727));;
                    } else {
                        if (t_7103 == 2) {
                            gl_7121 = (a_7104 * 0.5);;
                            q0_7105 = (FO_7110.get(0) + ((VA_7111.get(0) - FO_7110.get(0)) * gl_7121));;
                            q1_7106 = (FO_7110.get(1) + ((VA_7111.get(1) - FO_7110.get(1)) * gl_7121));;
                            q2_7107 = (FO_7110.get(2) + ((VA_7111.get(2) - FO_7110.get(2)) * gl_7121));;
                            if (cov_7116 > 0.02) {
                                a_3_9728 = ((self.f_clamp_2_0((((cov_7116 * 1.4) - self.g_GC_6482.r().get(i_7099)) * 4.0), 0, 1) * 0.55) * (0.5 + a_7104));;
                                q0_7105 = (q0_7105 + ((sc_7114.get(0) - q0_7105) * a_3_9728));;
                                q1_7106 = (q1_7106 + ((sc_7114.get(1) - q1_7106) * a_3_9728));;
                                q2_7107 = (q2_7107 + ((sc_7114.get(2) - q2_7107) * a_3_9728));;
                            }
                            a_4_9729 = self.g_GD_6483.r().get(i_7099);;
                            q0_7105 = (q0_7105 + ((PS_7108.get(0) - q0_7105) * a_4_9729));;
                            q1_7106 = (q1_7106 + ((PS_7108.get(1) - q1_7106) * a_4_9729));;
                            q2_7107 = (q2_7107 + ((PS_7108.get(2) - q2_7107) * a_4_9729));;
                        } else {
                            if (self.g_GR_6484.r().get(i_7099) < wide_7120) {
                                q0_7105 = RI_7112.get(0);;
                                q1_7106 = RI_7112.get(1);;
                                q2_7107 = RI_7112.get(2);;
                            } else {
                                q0_7105 = (VA_7111.get(0) + ((FO_7110.get(0) - VA_7111.get(0)) * a_7104));;
                                q1_7106 = (VA_7111.get(1) + ((FO_7110.get(1) - VA_7111.get(1)) * a_7104));;
                                q2_7107 = (VA_7111.get(2) + ((FO_7110.get(2) - VA_7111.get(2)) * a_7104));;
                                if (cov_7116 > 0.02) {
                                    a_5_9730 = (self.f_clamp_2_0((((cov_7116 * 1.4) - self.g_GC_6482.r().get(i_7099)) * 4.0), 0, 1) * 0.75);;
                                    q0_7105 = (q0_7105 + ((s2_7115.get(0) - q0_7105) * a_5_9730));;
                                    q1_7106 = (q1_7106 + ((s2_7115.get(1) - q1_7106) * a_5_9730));;
                                    q2_7107 = (q2_7107 + ((s2_7115.get(2) - q2_7107) * a_5_9730));;
                                }
                            }
                        }
                    }
                    if (sh_7117 > 0.02) {
                        a_6_9731 = self.f_bandAt_982(&S_7097, x_7101, y_7100);;
                        v_7122 = (if (a_6_9731 < 40.0) { (m::min(a_6_9731, (40.0 - a_6_9731)) * 0.1) } else { 0.0 });;
                        if (v_7122 > 1.0) {
                            v_7122 = 1.0;;
                        }
                        a_7_9732 = (((1.0 - v_7122) * sh_7117) * 0.44);;
                        q0_7105 = (q0_7105 + ((D_7118.get(0) - q0_7105) * a_7_9732));;
                        q1_7106 = (q1_7106 + ((D_7118.get(1) - q1_7106) * a_7_9732));;
                        q2_7107 = (q2_7107 + ((D_7118.get(2) - q2_7107) * a_7_9732));;
                    }
                    l_g_fb_5.set(j_7102, q0_7105);;
                    l_g_fb_5.set((j_7102 + 1), q1_7106);;
                    l_g_fb_5.set((j_7102 + 2), q2_7107);;
                }
                x_7101 = x_7101 + 1; i_7099 = i_7099 + 1; j_7102 = (j_7102 + 3);;
            }
            y_7100 = y_7100 + 1;
        }
    }

    fn f_R9_973_0(&self, x_6780: f64, y_6781: f64, w_6782: i64, h_6783: i64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: f64 = f64::NAN;
        let mut b_6786: f64 = f64::NAN;
        let mut c_6787: f64 = f64::NAN;
        let mut d_6788: f64 = f64::NAN;
        let mut i_6789: f64 = f64::NAN;
        let mut j_6790: f64 = f64::NAN;
        let mut n_6791: f64 = f64::NAN;
        a_6785 = m::max(0.0, x_6780);
        b_6786 = m::min(128.0, (x_6780 + (w_6782 as f64)));
        c_6787 = m::max(0.0, y_6781);
        d_6788 = m::min(64.0, (y_6781 + (h_6783 as f64)));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128.0) + i_6789) * 3.0);
                l_g_fb_5.setf(n_6791, q_6784.get(0));;
                l_g_fb_5.setf((n_6791 + 1.0), q_6784.get(1));;
                l_g_fb_5.setf((n_6791 + 2.0), q_6784.get(2));;
                i_6789 = i_6789 + 1.0;
            }
            j_6790 = j_6790 + 1.0;
        }
    }

    fn f_dot9_974_1(&self, x_6792: f64, y_6793: f64, q_6794: &Arr<f64>, a_6795: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6795 = a_6795;
        let mut n_6796: i64 = 0;
        let mut x_2_9564: i64 = 0;
        let mut y_2_9565: i64 = 0;
        x_2_9564 = i64f(m::round(x_6792));;
        y_2_9565 = i64f(m::round(y_6793));;
        if ((((x_2_9564 < 0) || (x_2_9564 >= 128)) || (y_2_9565 < 0)) || (y_2_9565 >= 64)) {
            return;
        }
        n_6796 = (((y_2_9565 * 128) + x_2_9564) * 3);
        if a_6795.is_nan() {
            a_6795 = 1.0;;
        }
        { let t0 = n_6796; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6794.get(0) - (l_g_fb_5.geti(n_6796) as f64)) * a_6795)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6796 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6794.get(1) - (l_g_fb_5.geti((n_6796 + 1)) as f64)) * a_6795)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6796 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6794.get(2) - (l_g_fb_5.geti((n_6796 + 2)) as f64)) * a_6795)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_hamlet_1003(&self, k_7123: &R<S12>, S_7124: &R<S8>, Q_7125: &Arr<Arr<f64>>) {
        let mut a_7126: Arr<f64> = <Arr<f64>>::u();
        let mut r_7127: Arr<f64> = <Arr<f64>>::u();
        let mut a2_7128: Arr<f64> = <Arr<f64>>::u();
        let mut i_7129: i64 = 0;
        let mut lit_7130: f64 = f64::NAN;
        let mut p_7131: f64 = f64::NAN;
        let mut y_7132: i64 = 0;
        let mut q_7134: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7135: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9740: i64 = 0;
        a_7126 = self.f_mix_615(&self.f_nq_972(&k_7123, &Arr::of(vec![255.0, 240.0, 220.0])), &Q_7125.get(10), 0.35);
        r_7127 = self.f_mix_615(&self.f_nq_972(&k_7123, &Arr::of(vec![232.0, 124.0, 100.0])), &Q_7125.get(10), 0.35);
        a2_7128 = self.f_mix_615(&a_7126, &Q_7125.get(9), 0.4);
        lit_7130 = (1.0 - k_7123.dw_.get());
        q_7134 = self.f_mix_615(&k_7123.wt_.get(), &Q_7125.get(9), 0.12);
        if (S_7124.d[4].get() > 0.5) {
            r_7127 = k_7123.sc2_.get();;
        }
        (Arr::<[f64; 2]>::of(vec![[33.0, 51.0], [37.0, 53.0], [30.0, 54.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut h_7136: [f64; 2] = b0_; let mut n_7137: i64 = b1_;         self.f_R9_973_0(h_7136[0], h_7136[1], 3, 2, &a_7126);
        self.f_R9_973_0((h_7136[0] + 2.0), h_7136[1], 1, 2, &a2_7128);
        self.f_R9_973_0(h_7136[0], (h_7136[1] - 1.0), 3, 1, &r_7127);
        self.f_R9_973_0((h_7136[0] + 1.0), (h_7136[1] - 2.0), 1, 1, &r_7127);
        if (lit_7130 > 0.2) {
            self.f_dot9_974_1((h_7136[0] + ((i32i(n_7137) & i32i(1)) as f64)), (h_7136[1] + 1.0), &self.f_C_1(&Arr::of(vec![255.0, 208.0, 112.0])), (lit_7130 * 0.9));
        }
 });
        dk_7135 = self.f_mix_615(&Q_7125.get(9), &Q_7125.get(7), 0.25);
        y_7132 = 41;;
        'l1: while (y_7132 < 55) {
            i_7129 = ((15 + (if (y_7132 > 45) { 1 } else { 0 })) + (if (y_7132 > 50) { 1 } else { 0 }));;
            self.f_dot9_974_0((i_7129 - 2), y_7132, &dk_7135, 0.5);
            self.f_dot9_974_0((i_7129 - 1), y_7132, &dk_7135, 0.8);
            self.f_dot9_974_0((i_7129 + 2), y_7132, &dk_7135, 0.8);
            self.f_dot9_974_0((i_7129 + 3), y_7132, &dk_7135, 0.4);
            p_7131 = self.f_pn_945_1((((y_7132 as f64) * 0.5) - (S_7124.d[36].get() * 0.62)), 5, 64);;
            self.f_dot9_974_0(i_7129, y_7132, &q_7134, (0.7 + (0.3 * p_7131)));
            self.f_dot9_974_0((i_7129 + 1), y_7132, &q_7134, (0.42 + (0.4 * p_7131)));
            if (S_7124.d[5].get() > 0.3) {
                self.f_dot9_974_0((i_7129 + 2), y_7132, &q_7134, (S_7124.d[5].get() * p_7131));
            }
            y_7132 = y_7132 + 1;
        }
        i_3_9740 = 0;;
        'l2: while (i_3_9740 < 6) {
            self.f_dot9_974_0((15 + i_3_9740), (55 + (i32i(i_3_9740) & i32i(1))), &q_7134, (0.4 + (0.2 * m::sin(((k_7123.t_.get() * 3.0) + ((i_3_9740 * 2) as f64))))));
            i_3_9740 = i_3_9740 + 1;
        }
    }

    fn f_avalanche_998(&self, k_7063: &R<S12>, S_7064: &R<S8>) {
        let mut p_7065: f64 = f64::NAN;
        let mut x_7066: i64 = 0;
        let mut y_7067: i64 = 0;
        let mut s_7068: f64 = f64::NAN;
        let mut u_7069: f64 = f64::NAN;
        let mut d_7070: f64 = f64::NAN;
        let mut n_7071: f64 = f64::NAN;
        let mut q_7072: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7073: Arr<f64> = <Arr<f64>>::u();
        let mut w_7074: f64 = f64::NAN;
        let mut fr_7075: f64 = f64::NAN;
        let mut i_7076: i64 = 0;
        p_7065 = S_7064.d[41].get();
        q_7072 = self.f_mix_615(&k_7063.wt_.get(), &k_7063.sc_.get(), 0.5);
        q2_7073 = k_7063.sc2_.get();
        if ((p_7065 <= 0.0) || (p_7065 >= 1.0)) {
            return;
        }
        fr_7075 = m::min(1.1, (p_7065 * 2.0));;
        y_7067 = 21;;
        'l1: while (y_7067 < 47) {
            x_7066 = 6;;
            'l2: while (x_7066 < 40) {
                'c2: {
                    i_7076 = ((y_7067 * 128) + x_7066);;
                    if ((self.g_GT_6478.r().geti(i_7076) != 1) && (self.g_GT_6478.r().geti(i_7076) != 2)) {
                        break 'c2;
                    }
                    s_7068 = (((y_7067 - 21) as f64) / 25.0);;
                    w_7074 = (1.2 + ((s_7068 * 8.0) * (0.6 + (0.4 * fr_7075))));;
                    u_7069 = (((x_7066 as f64) - (11.5 + (s_7068 * 14.0))) / w_7074);;
                    if ((u_7069 < (-1.6)) || (u_7069 > 1.6)) {
                        break 'c2;
                    }
                    n_7071 = ((self.f_pn_945_0(((x_7066 as f64) * 0.42), (((y_7067 as f64) * 0.42) - (p_7065 * 9.0)), 64) * 0.6) + (self.f_pn_945_0((((x_7066 as f64) * 0.9) + 9.0), (((y_7067 as f64) * 0.9) - (p_7065 * 14.0)), 64) * 0.4));;
                    d_7070 = ((self.f_clamp_2_0(((fr_7075 - s_7068) * 9.0), 0, 1) * (1.0 - self.f_smooth01_150_2(p_7065, (0.42 + (s_7068 * 0.24)), (0.66 + (s_7068 * 0.34))))) * self.f_clamp_2_0((((1.25 - m::abs(u_7069)) - ((n_7071 - 0.4) * 1.5)) * 2.4), 0, 1));;
                    if (d_7070 > 0.05) {
                        self.f_dot9_974_0(x_7066, y_7067, &(if ((n_7071 + (u_7069 * 0.24)) < 0.52) { q_7072.clone() } else { q2_7073.clone() }), (d_7070 * 0.95));
                    }
                }
                x_7066 = x_7066 + 1;
            }
            y_7067 = y_7067 + 1;
        }
    }

    fn f_plumes_999(&self, k_7077: &R<S12>, S_7078: &R<S8>) {
        let mut v_7079: f64 = f64::NAN;
        let mut x_7081: i64 = 0;
        let mut y_7082: i64 = 0;
        let mut a_7083: f64 = f64::NAN;
        let mut P_7084: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n_7085: f64 = f64::NAN;
        let mut q_7086: Arr<f64> = <Arr<f64>>::u();
        v_7079 = (self.f_smooth01_150_2(S_7078.d[7].get(), 0.35, 0.9) * S_7078.d[16].get());
        P_7084 = Arr::<[f64; 3]>::of(vec![[67.0, 21.0, 27.0], [24.0, 26.0, 22.0], [38.0, 30.0, 13.0]]);
        q_7086 = k_7077.wt_.get();
        if (v_7079 < 0.03) {
            return;
        }
        P_7084.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut p_7087: [f64; 3] = b0_;         x_7081 = 0;;
        'l1: while ((x_7081 as f64) < p_7087[2]) {
            y_7082 = (-5);;
            'l2: while (y_7082 < 6) {
                'c2: {
                    if ((p_7087[0] - (x_7081 as f64)) < 0.0) {
                        break 'c2;
                    }
                    n_7085 = self.f_pn_945_0(((((x_7081 as f64) * 0.17) - (k_7077.t_.get() * 1.5)) + p_7087[0]), (((y_7082 as f64) * 0.5) + ((x_7081 as f64) * 0.05)), 64);;
                    a_7083 = ((((v_7079 * (1.0 - ((x_7081 as f64) / p_7087[2]))) * m::min(1.0, (0.35 + ((x_7081 as f64) * 0.12)))) * 0.8) * self.f_clamp_2_0((((n_7085 - 0.24) - (m::abs(((y_7082 as f64) - 0.5)) * (0.2 - ((x_7081 as f64) * 0.0055)))) * 2.4), 0, 1));;
                    if (a_7083 > 0.04) {
                        self.f_dot9_974_1((p_7087[0] - (x_7081 as f64)), ((p_7087[1] + (y_7082 as f64)) - ((x_7081 as f64) * 0.14)), &q_7086, a_7083);
                    }
                }
                y_7082 = y_7082 + 1;
            }
            x_7081 = x_7081 + 1;
        }
 });
    }

    fn f_glowIn_1009(&self, k_7170: &R<S12>, S_7171: &R<S8>, x_7172: i64, y_7173: i64) -> f64 {
        let mut a_7174: f64 = f64::NAN;
        a_7174 = (1.0 - (m::sqrt(((((x_7172 as f64) - S_7171.d[27].get()) * ((x_7172 as f64) - S_7171.d[27].get())) + ((((y_7173 as f64) - S_7171.d[28].get()) * ((y_7173 as f64) - S_7171.d[28].get())) * 2.2))) / 27.0));
        a_7174 = (a_7174 * (k_7170.lfs_.get() * 1.5));;
        return (if (a_7174 > 0.0) { (if (a_7174 > 0.95) { 0.95 } else { a_7174 }) } else { 0.0 });
    }

    fn f_sea_1010(&self, k_7175: &R<S12>, S_7176: &R<S8>, Q_7177: &Arr<Arr<f64>>, all_7178: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7179: f64 = f64::NAN;
        let mut x_7180: i64 = 0;
        let mut y_7181: i64 = 0;
        let mut z_7182: f64 = f64::NAN;
        let mut b_7183: f64 = f64::NAN;
        let mut a_7184: f64 = f64::NAN;
        let mut j_7185: i64 = 0;
        let mut q_7186: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7187: Arr<f64> = <Arr<f64>>::u();
        let mut t_7188: f64 = f64::NAN;
        let mut lv_7189: f64 = f64::NAN;
        let mut i_7190: i64 = 0;
        let mut ds_7191: f64 = f64::NAN;
        let mut FNB_7192: Ta<f32> = <Ta<f32>>::u();
        let mut g_7193: Arr<f64> = <Arr<f64>>::u();
        let mut fl_7194: bool = false;
        let mut r0_7195: f64 = f64::NAN;
        let mut r1_7196: f64 = f64::NAN;
        let mut r2_7197: f64 = f64::NAN;
        let mut y_2_9757: i64 = 0;
        let mut x_3_9759: i64 = 0;
        let mut z_3_9764: f64 = f64::NAN;
        let mut z_4_9765: f64 = f64::NAN;
        v_7179 = S_7176.d[12].get();
        t_7188 = k_7175.t_.get();
        lv_7189 = S_7176.d[13].get();
        ds_7191 = S_7176.d[23].get();
        FNB_7192 = S_7176.fnb_.get();
        g_7193 = k_7175.gq_.get();
        fl_7194 = (k_7175.lfs_.get() > 0.02);
        if (v_7179 < 0.02) {
            return;
        }
        q_7186 = self.f_mix_615(&Q_7177.get(5), &Q_7177.get(6), 0.75);;
        q2_7187 = self.f_mix_615(&Q_7177.get(4), &Q_7177.get(5), 0.25);;
        y_7181 = (28 + (if all_7178 { 0 } else { (i32f(S_7176.d[33].get()) & i32i(1)) }));;
        'l1: while (y_7181 < 64) {
            x_7180 = 0;;
            'l2: while (x_7180 < 84) {
                { let t0 = ((y_7181 * 128) + x_7180); let t1 = ((self.f_pn_945_0((((x_7180 as f64) * 0.055) + ds_7191), (((y_7181 as f64) * 0.15) - (t_7188 * 0.05)), 64) * 0.62) + (self.f_pn_945_0((((x_7180 as f64) * 0.15) + (ds_7191 * 1.6)), (((y_7181 as f64) * 0.36) - (t_7188 * 0.09)), 64) * 0.38)); FNB_7192.set(t0, t1); };
                x_7180 = x_7180 + 1;
            }
            y_7181 = (y_7181 + (if all_7178 { 1 } else { 2 }));;
        }
        y_2_9757 = 28;;
        'l3: while (y_2_9757 < 64) {
            x_3_9759 = 0;; i_7190 = (y_2_9757 * 128);; j_7185 = (i_7190 * 3);;
            'l4: while (x_3_9759 < 84) {
                'c4: {
                    if (self.g_GT_6478.r().geti(i_7190) > 3) {
                        break 'c4;
                    }
                    b_7183 = FNB_7192.get(i_7190);;
                    z_7182 = (((y_2_9757 as f64) - lv_7189) + ((b_7183 - 0.5) * 15.0));;
                    a_7184 = ((self.f_clamp_2_0((z_7182 / 2.6), 0, 1) * 0.96) * v_7179);;
                    if (S_7176.d[11].get() > 0.02) {
                        a_7184 = m::max(a_7184, ((0.34 * S_7176.d[11].get()) * self.f_clamp_2_0((((y_2_9757 - 28) as f64) / 8.0), 0, 1)));;
                    }
                    if (a_7184 < 0.02) {
                        break 'c4;
                    }
                    z_3_9764 = self.f_clamp_2_0((((b_7183 - 0.36) * 3.1) - (z_7182 * 0.012)), 0, 1);;
                    r0_7195 = (q2_7187.get(0) + ((q_7186.get(0) - q2_7187.get(0)) * z_3_9764));
                    r1_7196 = (q2_7187.get(1) + ((q_7186.get(1) - q2_7187.get(1)) * z_3_9764));
                    r2_7197 = (q2_7187.get(2) + ((q_7186.get(2) - q2_7187.get(2)) * z_3_9764));
                    if fl_7194 {
                        z_4_9765 = (self.f_glowIn_1009(&k_7175, &S_7176, x_3_9759, y_2_9757) * (0.45 + (z_3_9764 * 0.55)));;
                        r0_7195 = (r0_7195 + ((g_7193.get(0) - r0_7195) * z_4_9765));;
                        r1_7196 = (r1_7196 + ((g_7193.get(1) - r1_7196) * z_4_9765));;
                        r2_7197 = (r2_7197 + ((g_7193.get(2) - r2_7197) * z_4_9765));;
                    }
                    { let t2 = j_7185; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((r0_7195 - (l_g_fb_5.geti(j_7185) as f64)) * a_7184)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (j_7185 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((r1_7196 - (l_g_fb_5.geti((j_7185 + 1)) as f64)) * a_7184)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (j_7185 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((r2_7197 - (l_g_fb_5.geti((j_7185 + 2)) as f64)) * a_7184)); l_g_fb_5.set(t8, t10);  };
                }
                x_3_9759 = x_3_9759 + 1; i_7190 = i_7190 + 1; j_7185 = (j_7185 + 3);;
            }
            y_2_9757 = y_2_9757 + 1;
        }
    }

    fn f_background_1020(&self, k_7286: &R<S12>, S_7287: &R<S8>, Q_7288: &Arr<Arr<f64>>, lf_7289: f64, w_7290: &Ta<f64>, on_7291: f64, all_7292: bool) {
        self.f_skyfill_976(&k_7286, &S_7287, &Q_7288);
        self.f_starry_980(&k_7286, &S_7287);
        self.f_sunglow_979(&k_7286, &Q_7288, &S_7287);
        self.f_moon9_978(&k_7286, &S_7287);
        self.f_clouds_977(&k_7286, &S_7287, &Q_7288, 0);
        if tr(S_7287.sfr_.r().on_.get()) {
            self.f_storm9_1019(&k_7286, &S_7287, &Q_7288);
        }
        self.f_rainbow_981(&k_7286, &S_7287);
        self.f_farland_1002(&k_7286, &S_7287, &Q_7288);
        self.f_hamlet_1003(&k_7286, &S_7287, &Q_7288);
        self.f_avalanche_998(&k_7286, &S_7287);
        self.f_plumes_999(&k_7286, &S_7287);
        self.f_sea_1010(&k_7286, &S_7287, &Q_7288, all_7292);
    }

    fn f_solids_983(&self, k_6875: &R<S12>, S_6876: &R<S8>, Q_6877: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut R_6878: Ta<f32> = <Ta<f32>>::u();
        let mut i_6879: i64 = 0;
        let mut j_6880: i64 = 0;
        let mut x_6881: i64 = 0;
        let mut y_6882: i64 = 0;
        let mut n_6883: i64 = 0;
        let mut a_6884: f64 = f64::NAN;
        let mut v_6885: f64 = f64::NAN;
        let mut dw_6886: f64 = f64::NAN;
        let mut uw_6887: f64 = f64::NAN;
        let mut nw_6888: f64 = f64::NAN;
        let mut sc_6889: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6890: Arr<f64> = <Arr<f64>>::u();
        let mut cov_6891: f64 = f64::NAN;
        let mut sh_6892: f64 = f64::NAN;
        let mut D_6893: Arr<f64> = <Arr<f64>>::u();
        let mut wet_6894: f64 = f64::NAN;
        let mut q0_6895: f64 = f64::NAN;
        let mut q1_6896: f64 = f64::NAN;
        let mut q2_6897: f64 = f64::NAN;
        let mut t_6898: i64 = 0;
        let mut m_6899: i64 = 0;
        let mut M_6900: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut hz_6901: Arr<f64> = <Arr<f64>>::u();
        let mut ice_6902: f64 = f64::NAN;
        let mut IQ_6903: Arr<f64> = <Arr<f64>>::u();
        let mut B_6904: Ta<f64> = <Ta<f64>>::u();
        let mut c_6905: Arr<f64> = <Arr<f64>>::u();
        let mut sheen_6906: f64 = f64::NAN;
        let mut SHN_6907: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9606: i64 = 0;
        let mut c_3_9608: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9609: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9617: i64 = 0;
        let mut a_2_9619: f64 = f64::NAN;
        let mut a_3_9620: f64 = f64::NAN;
        let mut a_5_9622: f64 = f64::NAN;
        let mut a_6_9623: f64 = f64::NAN;
        let mut a_7_9624: f64 = f64::NAN;
        let mut a_8_9625: f64 = f64::NAN;
        let mut a_9_9626: f64 = f64::NAN;
        let mut a_10_9627: f64 = f64::NAN;
        R_6878 = self.f_rampF_971(&Arr::<Arr<f64>>::of(vec![Q_6877.get(14), Q_6877.get(14), Q_6877.get(13), Q_6877.get(13), Q_6877.get(12), self.f_mix_615(&Q_6877.get(12), &k_6875.wt_.get(), 0.3)]), 24);
        dw_6886 = k_6875.dw_.get();
        uw_6887 = k_6875.uW_.get();
        nw_6888 = k_6875.nW_.get();
        sc_6889 = k_6875.sc_.get();
        s2_6890 = k_6875.sc2_.get();
        cov_6891 = S_6876.d[4].get();
        sh_6892 = (k_6875.shade_.get() * 0.6);
        D_6893 = k_6875.shq_.get();
        wet_6894 = (S_6876.d[6].get() * 0.16);
        M_6900 = Arr::<Arr<f64>>::of(vec![]);
        hz_6901 = self.f_mix_615(&Q_6877.get(2), &Q_6877.get(10), 0.5);
        ice_6902 = S_6876.d[19].get();
        IQ_6903 = k_6875.icq_.get();
        B_6904 = S_6876.bare_.get();
        sheen_6906 = k_6875.sheen_.get();
        SHN_6907 = k_6875.gq_.get();
        i_6879 = 1;;
        'l1: while (i_6879 < self.g_MC_6496.len()) {
            c_6905 = self.f_nq_972(&k_6875, &self.g_MC_6496.get(i_6879));;
            let _ = M_6900.clone().push((if (((i_6879 > 9) && (i_6879 < 13)) && (wet_6894 > 0.0)) { self.f_mix_615(&c_6905, &D_6893, (wet_6894 * 0.8)) } else { (if (wet_6894 > 0.0) { self.f_mix_615(&c_6905, &D_6893, (wet_6894 * 1.2)) } else { c_6905.clone() }) }));
            i_6879 = i_6879 + 1;
        }
        let _ = M_6900.unshift(M_6900.get(0));
        y_6882 = 0;;
        'l2: while (y_6882 < 64) {
            x_6881 = 39;; i_2_9606 = ((y_6882 * 128) + 39);; j_6880 = (i_2_9606 * 3);;
            'l3: while (x_6881 < 128) {
                'c3: {
                    t_6898 = self.g_GT_6478.r().geti(i_2_9606);;
                    if (t_6898 < 4) {
                        break 'c3;
                    }
                    m_6899 = self.g_MT_6485.r().geti(i_2_9606);;
                    if (m_6899 != 0) {
                        c_3_9608 = M_6900.get(m_6899);;
                        q0_6895 = c_3_9608.get(0);;
                        q1_6896 = c_3_9608.get(1);;
                        q2_6897 = c_3_9608.get(2);;
                    } else {
                        v_6885 = ((((self.g_GA_6479.r().get(i_2_9606) * dw_6886) + (self.g_GB_6480.r().get(i_2_9606) * uw_6887)) + (self.g_GN_6481.r().get(i_2_9606) * nw_6888)) - wet_6894);;
                        n_6883 = (i32f((v_6885 * 23.0)) | i32i(0));;
                        n_2_9617 = (if (n_6883 < 0) { 0 } else { (if (n_6883 > 23) { 23 } else { n_6883 }) });;
                        n_2_9617 = (n_2_9617 * 3);;
                        q0_6895 = R_6878.get(n_2_9617);;
                        q1_6896 = R_6878.get((n_2_9617 + 1));;
                        q2_6897 = R_6878.get((n_2_9617 + 2));;
                    }
                    if (cov_6891 > 0.02) {
                        a_6884 = self.g_SN_6486.r().get(i_2_9606);;
                        if (a_6884 < 9.0) {
                            a_2_9619 = (((cov_6891 * 1.35) - a_6884) * 5.0);;
                            if (self.g_RF_6487.r().geti(i_2_9606) != 0) {
                                a_2_9619 = (a_2_9619 - self.f_clamp_2_0((((B_6904.get(self.g_RF_6487.r().geti(i_2_9606)) * 1.3) - (self.g_RV_6488.r().get(i_2_9606) * 0.3)) * 8.0), 0, 9));;
                            }
                            a_3_9620 = (if (a_2_9619 > 1.0) { 1.0 } else { a_2_9619 });;
                        } else {
                            if (t_6898 == 4) {
                                a_3_9620 = self.f_clamp_2_3((((((cov_6891 * 0.92) - 0.3) - (self.g_GC_6482.r().get(i_2_9606) * 0.62)) - (if (v_6885 < 0.55) { 0.22 } else { 0.0 })) * 7.0), 0, 0.9);;
                            } else {
                                a_3_9620 = 0.0;;
                            }
                        }
                        if (a_3_9620 > 0.0) {
                            c_4_9609 = (if (((t_6898 == 4) && (v_6885 < 0.6)) || ((m_6899 != 0) && (self.g_RV_6488.r().get(i_2_9606) > 0.7))) { s2_6890.clone() } else { sc_6889.clone() });;
                            q0_6895 = (q0_6895 + ((c_4_9609.get(0) - q0_6895) * a_3_9620));;
                            q1_6896 = (q1_6896 + ((c_4_9609.get(1) - q1_6896) * a_3_9620));;
                            q2_6897 = (q2_6897 + ((c_4_9609.get(2) - q2_6897) * a_3_9620));;
                        }
                    }
                    if ((t_6898 == 8) && (ice_6902 > 0.02)) {
                        a_5_9622 = (ice_6902 * 0.6);;
                        q0_6895 = (q0_6895 + ((IQ_6903.get(0) - q0_6895) * a_5_9622));;
                        q1_6896 = (q1_6896 + ((IQ_6903.get(1) - q1_6896) * a_5_9622));;
                        q2_6897 = (q2_6897 + ((IQ_6903.get(2) - q2_6897) * a_5_9622));;
                    }
                    if (!(m_6899 != 0) && (self.g_GD_6483.r().get(i_2_9606) > 0.0)) {
                        a_6_9623 = self.g_GD_6483.r().get(i_2_9606);;
                        q0_6895 = (q0_6895 + ((hz_6901.get(0) - q0_6895) * a_6_9623));;
                        q1_6896 = (q1_6896 + ((hz_6901.get(1) - q1_6896) * a_6_9623));;
                        q2_6897 = (q2_6897 + ((hz_6901.get(2) - q2_6897) * a_6_9623));;
                    }
                    if (sh_6892 > 0.02) {
                        a_7_9624 = self.f_bandAt_982(&S_6876, x_6881, y_6882);;
                        v_6885 = (if (a_7_9624 < 40.0) { (m::min(a_7_9624, (40.0 - a_7_9624)) * 0.16) } else { 0.0 });;
                        if (v_6885 > 1.0) {
                            v_6885 = 1.0;;
                        }
                        a_8_9625 = ((1.0 - v_6885) * sh_6892);;
                        q0_6895 = (q0_6895 * (1.0 - (0.46 * a_8_9625)));;
                        q1_6896 = (q1_6896 * (1.0 - (0.46 * a_8_9625)));;
                        q2_6897 = ((q2_6897 * (1.0 - (0.3 * a_8_9625))) + (8.0 * a_8_9625));;
                    }
                    if (((sheen_6906 > 0.02) && (m_6899 > 9)) && (m_6899 < 13)) {
                        a_9_9626 = (self.f_bandAt_982(&S_6876, x_6881, y_6882) - 8.0);;
                        if ((a_9_9626 > 0.0) && (a_9_9626 < 7.0)) {
                            a_10_9627 = (((1.0 - (m::abs((a_9_9626 - 3.5)) / 3.5)) * sheen_6906) * (if (m_6899 == 10) { 1.0 } else { 0.7 }));;
                            q0_6895 = (q0_6895 + ((SHN_6907.get(0) - q0_6895) * a_10_9627));;
                            q1_6896 = (q1_6896 + ((SHN_6907.get(1) - q1_6896) * a_10_9627));;
                            q2_6897 = (q2_6897 + ((SHN_6907.get(2) - q2_6897) * a_10_9627));;
                        }
                    }
                    l_g_fb_5.set(j_6880, q0_6895);;
                    l_g_fb_5.set((j_6880 + 1), q1_6896);;
                    l_g_fb_5.set((j_6880 + 2), q2_6897);;
                }
                x_6881 = x_6881 + 1; i_2_9606 = i_2_9606 + 1; j_6880 = (j_6880 + 3);;
            }
            y_6882 = y_6882 + 1;
        }
    }

    fn f_R9_973_1(&self, x_6780: f64, y_6781: f64, w_6782: f64, h_6783: f64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: f64 = f64::NAN;
        let mut b_6786: f64 = f64::NAN;
        let mut c_6787: f64 = f64::NAN;
        let mut d_6788: f64 = f64::NAN;
        let mut i_6789: f64 = f64::NAN;
        let mut j_6790: f64 = f64::NAN;
        let mut n_6791: f64 = f64::NAN;
        a_6785 = m::max(0.0, x_6780);
        b_6786 = m::min(128.0, (x_6780 + w_6782));
        c_6787 = m::max(0.0, y_6781);
        d_6788 = m::min(64.0, (y_6781 + h_6783));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128.0) + i_6789) * 3.0);
                l_g_fb_5.setf(n_6791, q_6784.get(0));;
                l_g_fb_5.setf((n_6791 + 1.0), q_6784.get(1));;
                l_g_fb_5.setf((n_6791 + 2.0), q_6784.get(2));;
                i_6789 = i_6789 + 1.0;
            }
            j_6790 = j_6790 + 1.0;
        }
    }

    fn f_R9_973_2(&self, x_6780: f64, y_6781: f64, w_6782: f64, h_6783: i64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: f64 = f64::NAN;
        let mut b_6786: f64 = f64::NAN;
        let mut c_6787: f64 = f64::NAN;
        let mut d_6788: f64 = f64::NAN;
        let mut i_6789: f64 = f64::NAN;
        let mut j_6790: f64 = f64::NAN;
        let mut n_6791: f64 = f64::NAN;
        a_6785 = m::max(0.0, x_6780);
        b_6786 = m::min(128.0, (x_6780 + w_6782));
        c_6787 = m::max(0.0, y_6781);
        d_6788 = m::min(64.0, (y_6781 + (h_6783 as f64)));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128.0) + i_6789) * 3.0);
                l_g_fb_5.setf(n_6791, q_6784.get(0));;
                l_g_fb_5.setf((n_6791 + 1.0), q_6784.get(1));;
                l_g_fb_5.setf((n_6791 + 2.0), q_6784.get(2));;
                i_6789 = i_6789 + 1.0;
            }
            j_6790 = j_6790 + 1.0;
        }
    }

    fn f_R9_973_3(&self, x_6780: f64, y_6781: f64, w_6782: i64, h_6783: f64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: f64 = f64::NAN;
        let mut b_6786: f64 = f64::NAN;
        let mut c_6787: f64 = f64::NAN;
        let mut d_6788: f64 = f64::NAN;
        let mut i_6789: f64 = f64::NAN;
        let mut j_6790: f64 = f64::NAN;
        let mut n_6791: f64 = f64::NAN;
        a_6785 = m::max(0.0, x_6780);
        b_6786 = m::min(128.0, (x_6780 + (w_6782 as f64)));
        c_6787 = m::max(0.0, y_6781);
        d_6788 = m::min(64.0, (y_6781 + h_6783));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128.0) + i_6789) * 3.0);
                l_g_fb_5.setf(n_6791, q_6784.get(0));;
                l_g_fb_5.setf((n_6791 + 1.0), q_6784.get(1));;
                l_g_fb_5.setf((n_6791 + 2.0), q_6784.get(2));;
                i_6789 = i_6789 + 1.0;
            }
            j_6790 = j_6790 + 1.0;
        }
    }

    fn f_R9_973_4(&self, x_6780: i64, y_6781: i64, w_6782: i64, h_6783: i64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: i64 = 0;
        let mut b_6786: i64 = 0;
        let mut c_6787: i64 = 0;
        let mut d_6788: i64 = 0;
        let mut i_6789: i64 = 0;
        let mut j_6790: i64 = 0;
        let mut n_6791: i64 = 0;
        a_6785 = 0.max(x_6780);
        b_6786 = 128.min((x_6780 + w_6782));
        c_6787 = 0.max(y_6781);
        d_6788 = 64.min((y_6781 + h_6783));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128) + i_6789) * 3);
                l_g_fb_5.set(n_6791, q_6784.get(0));;
                l_g_fb_5.set((n_6791 + 1), q_6784.get(1));;
                l_g_fb_5.set((n_6791 + 2), q_6784.get(2));;
                i_6789 = i_6789 + 1;
            }
            j_6790 = j_6790 + 1;
        }
    }

    fn f_smooth01_150_5(&self, p_1388: f64, a_1389: f64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / ((b_1390 as f64) - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_windows9_984(&self, k_6908: &R<S12>, S_6909: &R<S8>) {
        let mut i_6910: i64 = 0;
        let mut w_6911: [f64; 4] = <[f64; 4]>::u();
        let mut v_6912: f64 = f64::NAN;
        let mut on_6913: f64 = f64::NAN;
        let mut dk_6914: Arr<f64> = <Arr<f64>>::u();
        let mut fr_6915: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6916: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6917: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6918: f64 = f64::NAN;
        let mut q_6919: Arr<f64> = <Arr<f64>>::u();
        let mut s_6920: f64 = f64::NAN;
        let mut v_3_9632: f64 = f64::NAN;
        dk_6914 = self.f_nq_972(&k_6908, &Arr::of(vec![124.0, 132.0, 168.0]));
        fr_6915 = self.f_nq_972(&k_6908, &Arr::of(vec![108.0, 64.0, 88.0]));
        rd_6916 = self.f_nq_972(&k_6908, &Arr::of(vec![176.0, 64.0, 88.0]));
        r2_6917 = self.f_nq_972(&k_6908, &Arr::of(vec![224.0, 120.0, 112.0]));
        s_6920 = S_6909.d[20].get();
        i_6910 = 0;;
        'l1: while (i_6910 < self.g_WNS_6542.len()) {
            w_6911 = self.g_WNS_6542.get(i_6910);;
            on_6913 = self.f_clamp_2_0(((S_6909.d[17].get() * 2.6) - (self.f_hsh_84_1(((i_6910 * 7) + 2)) * 1.5)), 0, 1);;
            lt_6918 = self.f_pn_945_0(((k_6908.t_.get() * 0.045) + ((i_6910 as f64) * 5.3)), ((i_6910 as f64) * 1.7), 64);;
            on_6913 = (on_6913 * (if ((i_6910 % 5) == 2) { (0.25 + (0.75 * self.f_smooth01_150_2(lt_6918, 0.34, 0.42))) } else { 1.0 }));;
            v_6912 = (on_6913 * (0.9 + (0.1 * m::sin(((k_6908.t_.get() * 1.7) + ((i_6910 as f64) * 2.3))))));;
            q_6919 = (if (v_6912 > 0.02) { self.f_mix_615(&dk_6914, &Arr::of(vec![255.0, 208.0, 112.0]), v_6912) } else { dk_6914.clone() });;
            self.f_R9_973_1(w_6911[0], w_6911[1], w_6911[2], w_6911[3], &q_6919);
            if (v_6912 > 0.1) {
                self.f_R9_973_2(w_6911[0], ((w_6911[1] + w_6911[3]) - 1.0), w_6911[2], 1, &self.f_mix_615(&q_6919, &Arr::of(vec![255.0, 242.0, 184.0]), (0.7 * v_6912)));
            }
            if ((i_6910 > 2) && (i_6910 != 7)) {
                self.f_R9_973_2(w_6911[0], (w_6911[1] - 1.0), w_6911[2], 1, &fr_6915);
            }
            if (s_6920 > 0.05) {
                if (s_6920 > 0.6) {
                    self.f_R9_973_1(w_6911[0], w_6911[1], w_6911[2], w_6911[3], &rd_6916);
                    self.f_R9_973_2(w_6911[0], (w_6911[1] + ((i32f(w_6911[3]) >> (1 & 31)) as f64)), w_6911[2], 1, &(if (on_6913 > 0.2) { self.f_mix_615(&rd_6916, &Arr::of(vec![255.0, 192.0, 96.0]), (0.75 * on_6913)) } else { r2_6917.clone() }));
                } else {
                    self.f_R9_973_3(w_6911[0], w_6911[1], 1, w_6911[3], &rd_6916);
                }
            }
            i_6910 = i_6910 + 1;
        }
        self.f_R9_973_4(85, 34, 5, 5, &rd_6916);
        self.f_R9_973_4(87, 34, 1, 5, &fr_6915);
        self.f_R9_973_4(86, 36, 1, 1, &self.f_nq_972(&k_6908, &Arr::of(vec![255.0, 216.0, 104.0])));
        self.f_R9_973_4(88, 36, 1, 1, &self.f_nq_972(&k_6908, &Arr::of(vec![255.0, 216.0, 104.0])));
        self.f_R9_973_4(85, 34, 5, 1, &(if (S_6909.d[17].get() > 0.1) { self.f_mix_615(&rd_6916, &Arr::of(vec![255.0, 216.0, 128.0]), S_6909.d[17].get()) } else { r2_6917.clone() }));
        if (S_6909.d[17].get() > 0.3) {
            v_3_9632 = self.f_smooth01_150_5(S_6909.d[17].get(), 0.3, 1);;
            self.f_R9_973_4(116, 8, 1, 2, &self.f_mix_615(&fr_6915, &Arr::of(vec![255.0, 200.0, 96.0]), v_3_9632));
        }
    }

    fn f_R9_973_5(&self, x_6780: i64, y_6781: f64, w_6782: i64, h_6783: i64, q_6784: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6785: i64 = 0;
        let mut b_6786: i64 = 0;
        let mut c_6787: f64 = f64::NAN;
        let mut d_6788: f64 = f64::NAN;
        let mut i_6789: i64 = 0;
        let mut j_6790: f64 = f64::NAN;
        let mut n_6791: f64 = f64::NAN;
        a_6785 = 0.max(x_6780);
        b_6786 = 128.min((x_6780 + w_6782));
        c_6787 = m::max(0.0, y_6781);
        d_6788 = m::min(64.0, (y_6781 + (h_6783 as f64)));
        j_6790 = c_6787;;
        'l1: while (j_6790 < d_6788) {
            i_6789 = a_6785;;
            'l2: while (i_6789 < b_6786) {
                n_6791 = (((j_6790 * 128.0) + (i_6789 as f64)) * 3.0);
                l_g_fb_5.setf(n_6791, q_6784.get(0));;
                l_g_fb_5.setf((n_6791 + 1.0), q_6784.get(1));;
                l_g_fb_5.setf((n_6791 + 2.0), q_6784.get(2));;
                i_6789 = i_6789 + 1;
            }
            j_6790 = j_6790 + 1.0;
        }
    }

    fn f_stones_997(&self, k_7056: &R<S12>, S_7057: &R<S8>) {
        let mut i_7058: i64 = 0;
        let mut v_7059: f64 = f64::NAN;
        let mut x_7060: i64 = 0;
        let mut y_7061: f64 = f64::NAN;
        let mut T_7062: Arr<f64> = <Arr<f64>>::u();
        v_7059 = S_7057.d[10].get();
        if (v_7059 < 0.03) {
            return;
        }
        i_7058 = 0;;
        'l1: while (i_7058 < 90) {
            'c1: {
                if (self.f_hsh_84_1(((i_7058 * 3) + 9)) > v_7059) {
                    break 'c1;
                }
                x_7060 = (i32f((45.0 + (self.f_hsh_84_1(((i_7058 * 7) + 2)) * 82.0))) | i32i(0));;
                T_7062 = self.g_TOPS_6490.r().get(x_7060);;
                if !(T_7062.len() != 0) {
                    break 'c1;
                }
                y_7061 = T_7062.clone().get((i32f((self.f_hsh_84_1((i_7058 * 11)) * (T_7062.len() as f64))) | i32i(0)));;
                self.f_R9_973_5(x_7060, y_7061, (1 + (i32i(i_7058) & i32i(1))), 1, &k_7056.wt_.get());
                if ((i_7058 % 3) == 0) {
                    self.f_R9_973_5((x_7060 + 1), (y_7061 - 1.0), 1, 1, &k_7056.sc2_.get());
                }
            }
            i_7058 = i_7058 + 1;
        }
    }

    fn f_smoke_991(&self, k_6982: &R<S12>, S_6983: &R<S8>, Q_6984: &Arr<Arr<f64>>) {
        let mut i_6985: i64 = 0;
        let mut v_6986: f64 = f64::NAN;
        let mut p_6987: f64 = f64::NAN;
        let mut x_6988: f64 = f64::NAN;
        let mut y_6989: f64 = f64::NAN;
        let mut n_6990: i64 = 0;
        let mut q_6991: Arr<f64> = <Arr<f64>>::u();
        let mut a_6992: f64 = f64::NAN;
        let mut h_6993: i64 = 0;
        let mut m_6994: f64 = f64::NAN;
        let mut q2_6995: Arr<f64> = <Arr<f64>>::u();
        let mut j_6996: i64 = 0;
        v_6986 = S_6983.d[8].get();
        n_6990 = 30;
        q_6991 = self.f_mix_615(&k_6982.wt_.get(), &Q_6984.get(2), 0.2);
        m_6994 = m::min(1.0, S_6983.d[7].get());
        q2_6995 = self.f_mix_615(&q_6991, &Q_6984.get(4), 0.5);
        if (v_6986 < 0.04) {
            return;
        }
        i_6985 = 0;;
        'l1: while (i_6985 < n_6990) {
            p_6987 = (((k_6982.t_.get() * (0.045 + (m_6994 * 0.07))) + ((i_6985 as f64) / (n_6990 as f64))) % 1.0);;
            x_6988 = ((47.5 - ((p_6987 * m_6994) * 46.0)) + ((m::sin(((p_6987 * 8.5) - (k_6982.t_.get() * 0.55))) * (0.4 + (p_6987 * 3.4))) * (1.0 - (m_6994 * 0.6))));;
            y_6989 = ((33.0 - (p_6987 * ((18.0 - (m_6994 * 12.0)) - (S_6983.w_.r().get(10) * 8.0)))) + (((m::sin(((p_6987 * 11.0) - k_6982.t_.get())) * p_6987) * m_6994) * 2.6));;
            a_6992 = ((((v_6986 * 0.95) * m::min(1.0, (p_6987 * 9.0))) * (1.0 - p_6987)) * (0.7 + (0.5 * self.f_hsh_84_1((i_6985 * 3)))));;
            h_6993 = (if (p_6987 < 0.16) { 1 } else { (2 + (i32i(i_6985) & i32i(1))) });;
            j_6996 = 0;;
            'l2: while (j_6996 < h_6993) {
                self.f_dot9_974_1((x_6988 + (j_6996 as f64)), y_6989, &q_6991, a_6992);
                if (self.f_hsh_84_1(((i_6985 * 7) + j_6996)) > 0.35) {
                    self.f_dot9_974_1(((x_6988 + (j_6996 as f64)) + ((i32i(i_6985) & i32i(1)) as f64)), (y_6989 + 1.0), &q2_6995, (a_6992 * 0.8));
                }
                j_6996 = j_6996 + 1;
            }
            i_6985 = i_6985 + 1;
        }
        if ((S_6983.d[17].get() > 0.2) || (v_6986 > 0.3)) {
            self.f_dot9_974_0(47, 38, &self.f_C_1(&Arr::of(vec![255.0, 152.0, 80.0])), ((0.5 + (0.3 * m::sin((k_6982.t_.get() * 2.1)))) * v_6986));
        }
    }

    fn f_bell_985(&self, k_6921: &R<S12>, S_6922: &R<S8>) {
        let mut a_6923: f64 = f64::NAN;
        let mut c_6924: f64 = f64::NAN;
        let mut s_6925: f64 = f64::NAN;
        let mut x_6926: i64 = 0;
        let mut y_6927: i64 = 0;
        let mut u_6928: i64 = 0;
        let mut v_6929: i64 = 0;
        let mut w_6930: f64 = f64::NAN;
        let mut q_6931: f64 = f64::NAN;
        let mut b1_6932: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6933: Arr<f64> = <Arr<f64>>::u();
        let mut b3_6934: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9635: f64 = f64::NAN;
        a_6923 = S_6922.d[39].get();
        c_6924 = m::cos(a_6923);
        s_6925 = m::sin(a_6923);
        b1_6932 = self.f_nq_972(&k_6921, &Arr::of(vec![240.0, 180.0, 80.0]));
        b2_6933 = self.f_nq_972(&k_6921, &Arr::of(vec![196.0, 120.0, 72.0]));
        b3_6934 = self.f_nq_972(&k_6921, &Arr::of(vec![255.0, 240.0, 168.0]));
        y_6927 = 33;;
        'l1: while (y_6927 < 39) {
            x_6926 = 52;;
            'l2: while (x_6926 < 59) {
                'c2: {
                    u_6928 = (x_6926 - 55);;
                    v_6929 = (y_6927 - 32);;
                    w_6930 = (((u_6928 as f64) * c_6924) + ((v_6929 as f64) * s_6925));;
                    q_6931 = ((((-u_6928) as f64) * s_6925) + ((v_6929 as f64) * c_6924));;
                    if ((q_6931 < 0.2) || (q_6931 > 6.2)) {
                        break 'c2;
                    }
                    u_2_9635 = (if (q_6931 < 1.6) { 0.9 } else { (if (q_6931 < 4.6) { 1.6 } else { 2.4 }) });;
                    if (m::abs(w_6930) > u_2_9635) {
                        break 'c2;
                    }
                    self.f_dot9_974_0(x_6926, y_6927, &(if (q_6931 > 5.3) { b2_6933.clone() } else { (if (w_6930 < (-0.4)) { b3_6934.clone() } else { (if (w_6930 < 1.2) { b1_6932.clone() } else { b2_6933.clone() }) }) }), f64::NAN);
                }
                x_6926 = x_6926 + 1;
            }
            y_6927 = y_6927 + 1;
        }
    }

    fn f_windbells_986(&self, k_6935: &R<S12>, S_6936: &R<S8>) {
        let mut i_6937: i64 = 0;
        let mut b_6938: [f64; 2] = <[f64; 2]>::u();
        let mut s_6939: f64 = f64::NAN;
        let mut q_6940: Arr<f64> = <Arr<f64>>::u();
        let mut g_6941: Arr<f64> = <Arr<f64>>::u();
        q_6940 = self.f_nq_972(&k_6935, &Arr::of(vec![255.0, 224.0, 140.0]));
        g_6941 = self.f_nq_972(&k_6935, &Arr::of(vec![168.0, 104.0, 88.0]));
        i_6937 = 0;;
        'l1: while (i_6937 < 8) {
            b_6938 = self.g_WBS_6545.get(i_6937);;
            s_6939 = ((-(S_6936.d[7].get())) * (0.7 + (0.8 * m::sin(((S_6936.d[21].get() * 3.0) + ((i_6937 as f64) * 1.7))))));;
            self.f_dot9_974_1(b_6938[0], (b_6938[1] - 1.0), &g_6941, f64::NAN);
            self.f_dot9_974_1((b_6938[0] + ((if (s_6939 < (-0.55)) { (-1) } else { (if (s_6939 > 0.4) { 1 } else { 0 }) }) as f64)), b_6938[1], &q_6940, f64::NAN);
            i_6937 = i_6937 + 1;
        }
    }

    fn f_dot9_974_2(&self, x_6792: i64, y_6793: f64, q_6794: &Arr<f64>, a_6795: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6795 = a_6795;
        let mut n_6796: i64 = 0;
        let mut x_2_9564: i64 = 0;
        let mut y_2_9565: i64 = 0;
        x_2_9564 = x_6792;;
        y_2_9565 = i64f(m::round(y_6793));;
        if ((((x_2_9564 < 0) || (x_2_9564 >= 128)) || (y_2_9565 < 0)) || (y_2_9565 >= 64)) {
            return;
        }
        n_6796 = (((y_2_9565 * 128) + x_2_9564) * 3);
        if a_6795.is_nan() {
            a_6795 = 1.0;;
        }
        { let t0 = n_6796; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6794.get(0) - (l_g_fb_5.geti(n_6796) as f64)) * a_6795)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6796 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6794.get(1) - (l_g_fb_5.geti((n_6796 + 1)) as f64)) * a_6795)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6796 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6794.get(2) - (l_g_fb_5.geti((n_6796 + 2)) as f64)) * a_6795)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_bridge_987(&self, k_6942: &R<S12>, S_6943: &R<S8>) {
        let mut x_6944: i64 = 0;
        let mut u_6945: f64 = f64::NAN;
        let mut y_6946: f64 = f64::NAN;
        let mut m_6947: f64 = f64::NAN;
        let mut sc_6948: Arr<f64> = <Arr<f64>>::u();
        let mut a_6949: Arr<f64> = <Arr<f64>>::u();
        let mut b_6950: Arr<f64> = <Arr<f64>>::u();
        let mut r_6951: Arr<f64> = <Arr<f64>>::u();
        m_6947 = m::min(1.3, S_6943.d[7].get());
        sc_6948 = k_6942.sc_.get();
        a_6949 = self.f_nq_972(&k_6942, &Arr::of(vec![220.0, 164.0, 120.0]));
        b_6950 = self.f_nq_972(&k_6942, &Arr::of(vec![140.0, 84.0, 100.0]));
        r_6951 = self.f_nq_972(&k_6942, &Arr::of(vec![255.0, 240.0, 212.0]));
        x_6944 = 60;;
        'l1: while (x_6944 < 73) {
            u_6945 = (((x_6944 as f64) - 59.5) / 13.0);;
            y_6946 = (39.4 + (m::sin((u_6945 * 3.141592653589793)) * ((2.4 + ((m_6947 * 1.7) * m::sin(((S_6943.d[21].get() * 2.6) + (u_6945 * 4.0))))) + (0.3 * m::sin((k_6942.t_.get() * 0.8))))));;
            self.f_dot9_974_2(x_6944, y_6946, &(if (S_6943.d[4].get() > 0.6) { sc_6948.clone() } else { (if ((i32i(x_6944) & i32i(1)) != 0) { a_6949.clone() } else { b_6950.clone() }) }), f64::NAN);
            self.f_dot9_974_2(x_6944, (y_6946 + 1.0), &b_6950, 0.6);
            self.f_dot9_974_2(x_6944, ((y_6946 - 3.0) + (m::sin((u_6945 * 3.141592653589793)) * 0.6)), &r_6951, 0.9);
            if ((x_6944 % 4) == 2) {
                self.f_dot9_974_2(x_6944, (y_6946 - 1.0), &r_6951, 0.55);
                self.f_dot9_974_2(x_6944, (y_6946 - 2.0), &r_6951, 0.55);
            }
            x_6944 = x_6944 + 1;
        }
    }

    fn f_falls_994(&self, k_7027: &R<S12>, S_7028: &R<S8>) {
        let mut v_7029: f64 = f64::NAN;
        let mut n_7030: i64 = 0;
        let mut f_7031: [f64; 4] = <[f64; 4]>::u();
        let mut y_7032: f64 = f64::NAN;
        let mut x_7033: i64 = 0;
        let mut w_7034: f64 = f64::NAN;
        let mut p_7035: f64 = f64::NAN;
        let mut i_7036: i64 = 0;
        let mut t_7037: f64 = f64::NAN;
        let mut c1_7038: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7039: Arr<f64> = <Arr<f64>>::u();
        let mut h_7040: f64 = f64::NAN;
        let mut p_3_9692: f64 = f64::NAN;
        v_7029 = S_7028.d[5].get();
        t_7037 = (S_7028.d[36].get() * 1.15);
        c1_7038 = k_7027.r1_.get();
        c2_7039 = k_7027.r2_.get();
        if (v_7029 < 0.03) {
            return;
        }
        n_7030 = 0;;
        'l1: while (n_7030 < self.g_FLL_6557.len()) {
            f_7031 = self.g_FLL_6557.get(n_7030);;
            h_7040 = m::min(f_7031[2], (f_7031[1] + ((f_7031[2] - f_7031[1]) * self.f_clamp_2_0(((v_7029 * 9.0) - ((n_7030 as f64) * 0.12)), 0, 1))));;
            w_7034 = (if (v_7029 < 0.45) { 1.0 } else { f_7031[3] });;
            y_7032 = f_7031[1];;
            'l2: while (y_7032 < h_7040) {
                x_7033 = 0;;
                'l3: while ((x_7033 as f64) < w_7034) {
                    'c3: {
                        p_7035 = self.f_pn_945_0((((x_7033 as f64) * 2.3) + ((n_7030 * 7) as f64)), ((y_7032 * 0.21) - t_7037), 64);;
                        if ((v_7029 < 0.3) && (p_7035 < 0.34)) {
                            break 'c3;
                        }
                        self.f_dot9_974_1(((f_7031[0] - ((i32f(w_7034) >> (1 & 31)) as f64)) + (x_7033 as f64)), y_7032, &(if (p_7035 > 0.52) { c1_7038.clone() } else { c2_7039.clone() }), (if (p_7035 > 0.36) { (0.55 + m::min(0.4, (v_7029 * 0.6))) } else { 0.4 }));
                    }
                    x_7033 = x_7033 + 1;
                }
                y_7032 = y_7032 + 1.0;
            }
            if ((v_7029 > 0.5) && (h_7040 < 60.0)) {
                i_7036 = 0;;
                'l4: while (i_7036 < 5) {
                    p_3_9692 = (((k_7027.t_.get() * 1.7) + ((i_7036 as f64) / 5.0)) % 1.0);;
                    self.f_dot9_974_1((f_7031[0] + (((i_7036 - 2) as f64) * (0.6 + (p_3_9692 * 1.5)))), (h_7040 - (m::sin((p_3_9692 * 3.141592653589793)) * ((2 + (i_7036 % 3)) as f64))), &c1_7038, ((1.0 - p_3_9692) * 0.85));
                    i_7036 = i_7036 + 1;
                }
            }
            n_7030 = n_7030 + 1;
        }
    }

    fn f_dot9_974_3(&self, x_6792: f64, y_6793: i64, q_6794: &Arr<f64>, a_6795: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6795 = a_6795;
        let mut n_6796: i64 = 0;
        let mut x_2_9564: i64 = 0;
        let mut y_2_9565: i64 = 0;
        x_2_9564 = i64f(m::round(x_6792));;
        y_2_9565 = y_6793;;
        if ((((x_2_9564 < 0) || (x_2_9564 >= 128)) || (y_2_9565 < 0)) || (y_2_9565 >= 64)) {
            return;
        }
        n_6796 = (((y_2_9565 * 128) + x_2_9564) * 3);
        if a_6795.is_nan() {
            a_6795 = 1.0;;
        }
        { let t0 = n_6796; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6794.get(0) - (l_g_fb_5.geti(n_6796) as f64)) * a_6795)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6796 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6794.get(1) - (l_g_fb_5.geti((n_6796 + 1)) as f64)) * a_6795)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6796 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6794.get(2) - (l_g_fb_5.geti((n_6796 + 2)) as f64)) * a_6795)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_longfall_992(&self, k_6997: &R<S12>, S_6998: &R<S8>) {
        let mut y_6999: i64 = 0;
        let mut x_7000: i64 = 0;
        let mut w_7001: f64 = f64::NAN;
        let mut p_7002: f64 = f64::NAN;
        let mut a_7003: f64 = f64::NAN;
        let mut o_7004: f64 = f64::NAN;
        let mut ice_7005: f64 = f64::NAN;
        let mut c_7006: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7007: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7008: Arr<f64> = <Arr<f64>>::u();
        let mut i1_7009: Arr<f64> = <Arr<f64>>::u();
        let mut i2_7010: Arr<f64> = <Arr<f64>>::u();
        let mut m_7011: f64 = f64::NAN;
        let mut fw_7012: f64 = f64::NAN;
        let mut T_7013: f64 = f64::NAN;
        let mut n_7014: i64 = 0;
        let mut g_7015: f64 = f64::NAN;
        let mut y_2_9671: i64 = 0;
        let mut n_3_9675: i64 = 0;
        let mut n_4_9676: i64 = 0;
        let mut x_3_9678: i64 = 0;
        let mut p_3_9680: f64 = f64::NAN;
        ice_7005 = S_6998.d[19].get();
        c1_7007 = k_6997.r1_.get();
        c2_7008 = k_6997.r2_.get();
        i1_7009 = self.f_mix_615(&k_6997.wt_.get(), &k_6997.icq_.get(), 0.35);
        i2_7010 = k_6997.icq_.get();
        m_7011 = S_6998.d[7].get();
        fw_7012 = S_6998.d[5].get();
        T_7013 = S_6998.d[36].get();
        g_7015 = (0.72 + (0.28 * m::sin((k_6997.t_.get() * 0.7))));
        y_6999 = 0;;
        'l1: while (y_6999 < 52) {
            o_7004 = (if (m_7011 > 0.3) { (((-(m_7011 - 0.2)) * m::pow(((y_6999 as f64) / 50.0), 1.7)) * ((8.4 * g_7015) + (2.2 * m::sin(((k_6997.t_.get() * 1.1) - ((y_6999 as f64) * 0.09)))))) } else { 0.0 });;
            w_7001 = (((2 + (if (y_6999 > 14) { 1 } else { 0 })) as f64) + ((fw_7012 * 1.6) * (0.6 + ((y_6999 as f64) / 100.0))));;
            n_7014 = i64f(m::round((w_7001 + (if (m_7011 > 0.5) { (((y_6999 as f64) * 0.05) * m_7011) } else { 0.0 }))));;
            x_7000 = 0;;
            'l2: while (x_7000 < n_7014) {
                p_7002 = self.f_pn_945_0(((((x_7000 as f64) * 2.1) + 7.0) + (ice_7005 * 3.0)), (((y_6999 as f64) * 0.17) - T_7013), 64);;
                a_7003 = (if (p_7002 > (0.3 + (if (m_7011 > 0.4) { (((y_6999 as f64) * 0.004) * m_7011) } else { 0.0 }))) { 0.95 } else { (0.55 - (m_7011 * 0.3)) });;
                c_7006 = (if (ice_7005 > 0.7) { (if ((x_7000 == 0) || (p_7002 > 0.6)) { i1_7009.clone() } else { i2_7010.clone() }) } else { (if ((p_7002 > 0.52) || (x_7000 == 0)) { c1_7007.clone() } else { c2_7008.clone() }) });;
                self.f_dot9_974_3((((((120 + x_7000) - (i32i(n_7014) >> (1 & 31))) + 1) as f64) + o_7004), y_6999, &c_7006, a_7003);
                x_7000 = x_7000 + 1;
            }
            if ((fw_7012 > 0.05) || (m_7011 < 0.4)) {
                self.f_dot9_974_3((((119.0 + o_7004) - ((i32i(n_7014) >> (1 & 31)) as f64)) + 1.0), y_6999, &c2_7008, 0.22);
            }
            y_6999 = y_6999 + 1;
        }
        if (ice_7005 > 0.2) {
            x_3_9678 = 117;;
            'l3: while (x_3_9678 < 126) {
                n_3_9675 = i64f(m::round((ice_7005 * (3.0 + (7.0 * self.f_hsh_84_0(((x_3_9678 as f64) * 3.1)))))));;
                y_2_9671 = 0;;
                'l4: while (y_2_9671 < n_3_9675) {
                    self.f_dot9_974_0(x_3_9678, (51 - y_2_9671), &(if (y_2_9671 > (n_3_9675 - 2)) { i1_7009.clone() } else { i2_7010.clone() }), 0.9);
                    y_2_9671 = y_2_9671 + 1;
                }
                x_3_9678 = x_3_9678 + 1;
            }
        }
        if (ice_7005 < 0.7) {
            n_4_9676 = 0;;
            'l5: while (n_4_9676 < 9) {
                p_3_9680 = (((T_7013 * 0.16) + ((n_4_9676 as f64) / 9.0)) % 1.0);;
                self.f_dot9_974_1(((121.0 + (((n_4_9676 - 4) as f64) * (0.5 + (p_3_9680 * 1.2)))) - (m_7011 * 3.0)), (51.0 - (m::sin((p_3_9680 * 3.141592653589793)) * (((2 + (n_4_9676 % 3)) as f64) + (fw_7012 * 2.0)))), &c1_7007, (((1.0 - p_3_9680) * 0.85) * (1.0 - ice_7005)));
                n_4_9676 = n_4_9676 + 1;
            }
        }
    }

    fn f_wheel_988(&self, k_6952: &R<S12>, S_6953: &R<S8>) {
        let mut x_6954: i64 = 0;
        let mut y_6955: i64 = 0;
        let mut r_6956: f64 = f64::NAN;
        let mut a_6957: f64 = f64::NAN;
        let mut q1_6958: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6959: Arr<f64> = <Arr<f64>>::u();
        let mut q3_6960: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6961: Arr<f64> = <Arr<f64>>::u();
        let mut p_6962: f64 = f64::NAN;
        let mut i_6963: i64 = 0;
        let mut w1_6964: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6965: Arr<f64> = <Arr<f64>>::u();
        let mut fl_6966: f64 = f64::NAN;
        let mut st_6967: f64 = f64::NAN;
        let mut r_3_9646: i64 = 0;
        let mut a_2_9647: f64 = f64::NAN;
        let mut a_4_9649: f64 = f64::NAN;
        let mut a_5_9650: f64 = f64::NAN;
        let mut p_3_9652: f64 = f64::NAN;
        let mut p_4_9653: f64 = f64::NAN;
        let mut p_5_9654: f64 = f64::NAN;
        let mut i_2_9655: i64 = 0;
        let mut i_3_9656: i64 = 0;
        let mut i_4_9657: i64 = 0;
        let mut i_5_9658: i64 = 0;
        q1_6958 = self.f_nq_972(&k_6952, &Arr::of(vec![234.0, 184.0, 132.0]));
        q2_6959 = self.f_nq_972(&k_6952, &Arr::of(vec![168.0, 108.0, 92.0]));
        q3_6960 = self.f_nq_972(&k_6952, &Arr::of(vec![255.0, 240.0, 200.0]));
        dk_6961 = self.f_nq_972(&k_6952, &Arr::of(vec![84.0, 64.0, 108.0]));
        w1_6964 = k_6952.r1_.get();
        w2_6965 = k_6952.r2_.get();
        fl_6966 = S_6953.d[38].get();
        st_6967 = (6.283185307179586 / 6.0);
        y_6955 = (-5);;
        'l1: while (y_6955 <= 5) {
            x_6954 = (-5);;
            'l2: while (x_6954 <= 5) {
                'c2: {
                    r_6956 = m::sqrt((((x_6954 * x_6954) + (y_6955 * y_6955)) as f64));;
                    if (r_6956 > 5.5) {
                        break 'c2;
                    }
                    if (r_6956 > 4.4) {
                        self.f_dot9_974_0((112 + x_6954), (46 + y_6955), &(if ((S_6953.d[4].get() > 0.7) && (y_6955 < (-3))) { k_6952.sc_.get() } else { (if ((x_6954 + y_6955) < (-2)) { q3_6960.clone() } else { (if ((x_6954 + y_6955) < 4) { q1_6958.clone() } else { q2_6959.clone() }) }) }), f64::NAN);
                        break 'c2;
                    }
                    self.f_dot9_974_0((112 + x_6954), (46 + y_6955), &dk_6961, 0.8);
                    a_6957 = ((m::atan2((y_6955 as f64), (x_6954 as f64)) - S_6953.d[35].get()) / st_6967);;
                    a_2_9647 = ((a_6957 - (i64f(m::round(a_6957)) as f64)) * st_6967);;
                    if (r_6956 < 1.2) {
                        self.f_dot9_974_0((112 + x_6954), (46 + y_6955), &(if (r_6956 < 0.5) { q3_6960.clone() } else { q1_6958.clone() }), f64::NAN);
                    } else {
                        p_6962 = (1.05 - m::abs((m::sin(a_2_9647) * r_6956)));;
                        if (p_6962 > 0.1) {
                            self.f_dot9_974_0((112 + x_6954), (46 + y_6955), &q1_6958, m::min(1.0, (p_6962 * 1.2)));
                        }
                    }
                }
                x_6954 = x_6954 + 1;
            }
            y_6955 = y_6955 + 1;
        }
        i_6963 = 0;;
        'l3: while (i_6963 < 12) {
            a_4_9649 = (S_6953.d[35].get() + (((i_6963 as f64) * 6.283185307179586) / 12.0));;
            self.f_dot9_974_1((112.0 + (m::cos(a_4_9649) * 6.2)), (46.0 + (m::sin(a_4_9649) * 6.2)), &q2_6959, f64::NAN);
            i_6963 = i_6963 + 1;
        }
        if (fl_6966 > 0.05) {
            i_2_9655 = 0;;
            'l4: while (i_2_9655 < 7) {
                p_3_9652 = self.f_pn_945_1((((i_2_9655 as f64) * 0.8) - (S_6953.d[36].get() * 0.9)), 3, 64);;
                self.f_dot9_974_0((114 + i_2_9655), 39, &(if (p_3_9652 > 0.5) { w1_6964.clone() } else { w2_6965.clone() }), m::min(1.0, (fl_6966 * 1.5)));
                i_2_9655 = i_2_9655 + 1;
            }
            i_3_9656 = 0;;
            'l5: while (i_3_9656 < 9) {
                a_5_9650 = ((-1.4) - ((i_3_9656 as f64) * 0.24));;
                p_4_9653 = self.f_pn_945_1((((i_3_9656 as f64) * 0.9) - (S_6953.d[36].get() * 0.8)), 9, 64);;
                if (p_4_9653 > 0.34) {
                    self.f_dot9_974_1((112.0 + (m::cos(a_5_9650) * 6.6)), (46.0 + (m::sin(a_5_9650) * 6.4)), &(if (p_4_9653 > 0.55) { w1_6964.clone() } else { w2_6965.clone() }), (m::min(1.0, (fl_6966 * 1.3)) * 0.9));
                }
                i_3_9656 = i_3_9656 + 1;
            }
            i_4_9657 = 0;;
            'l6: while (i_4_9657 < 8) {
                p_5_9654 = (((S_6953.d[36].get() * 0.32) + ((i_4_9657 as f64) / 8.0)) % 1.0);;
                self.f_dot9_974_1(((105.6 + ((self.f_hsh_84_1((i_4_9657 * 3)) - 0.7) * 2.0)) - ((p_5_9654 * fl_6966) * 2.0)), (45.0 + ((p_5_9654 * p_5_9654) * 6.0)), &w1_6964, ((1.0 - (p_5_9654 * 0.4)) * m::min(1.0, fl_6966)));
                i_4_9657 = i_4_9657 + 1;
            }
        }
        if (S_6953.d[19].get() > 0.1) {
            i_5_9658 = 0;;
            'l7: while (i_5_9658 < 6) {
                r_3_9646 = i64f(m::round((S_6953.d[19].get() * (1.0 + (self.f_hsh_84_1((i_5_9658 * 5)) * 3.0)))));;
                self.f_R9_973_4((if (i_5_9658 < 3) { (114 + (i_5_9658 * 2)) } else { (105 + (i_5_9658 * 2)) }), (if (i_5_9658 < 3) { 41 } else { 50 }), 1, (if (i_5_9658 < 3) { r_3_9646 } else { 2.min(r_3_9646) }), &(if ((i32i(i_5_9658) & i32i(1)) != 0) { k_6952.icq_.get() } else { k_6952.wt_.get() }));
                i_5_9658 = i_5_9658 + 1;
            }
        }
    }

    fn f_stream_993(&self, k_7016: &R<S12>, S_7017: &R<S8>) {
        let mut x_7018: i64 = 0;
        let mut y_7019: i64 = 0;
        let mut p_7020: f64 = f64::NAN;
        let mut ice_7021: f64 = f64::NAN;
        let mut c1_7022: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7023: Arr<f64> = <Arr<f64>>::u();
        let mut T_7024: f64 = f64::NAN;
        let mut w_7025: i64 = 0;
        let mut m_7026: f64 = f64::NAN;
        let mut x_2_9683: i64 = 0;
        let mut p_3_9685: f64 = f64::NAN;
        ice_7021 = S_7017.d[19].get();
        c1_7022 = (if (ice_7021 > 0.6) { k_7016.wt_.get() } else { k_7016.r1_.get() });
        c2_7023 = (if (ice_7021 > 0.6) { k_7016.icq_.get() } else { k_7016.r2_.get() });
        T_7024 = S_7017.d[36].get();
        w_7025 = (2 + i64f(m::round((S_7017.d[5].get() * 2.0))));
        m_7026 = m::min(1.0, S_7017.d[7].get());
        x_7018 = 95;;
        'l1: while (x_7018 < 127) {
            p_7020 = self.f_pn_945_1((((x_7018 as f64) * 0.4) + (T_7024 * 0.55)), 2, 64);;
            self.f_dot9_974_0(x_7018, 52, &(if (p_7020 > 0.56) { c1_7022.clone() } else { c2_7023.clone() }), 0.92);
            if ((S_7017.d[5].get() > 0.3) && (p_7020 > 0.45)) {
                self.f_dot9_974_0(x_7018, 51, &c1_7022, S_7017.d[5].get());
            }
            x_7018 = x_7018 + 1;
        }
        y_7019 = 53;;
        'l2: while (y_7019 < 64) {
            x_2_9683 = 0;;
            'l3: while (x_2_9683 < w_7025) {
                p_3_9685 = self.f_pn_945_0((((x_2_9683 as f64) * 2.3) + 3.0), (((y_7019 as f64) * 0.2) - (T_7024 * 1.1)), 64);;
                self.f_dot9_974_3((((95 - x_2_9683) as f64) - ((((y_7019 - 53) as f64) * m_7026) * 0.25)), y_7019, &(if ((p_3_9685 > 0.5) || !(x_2_9683 != 0)) { c1_7022.clone() } else { c2_7023.clone() }), (if (p_3_9685 > 0.26) { 0.92 } else { 0.5 }));
                x_2_9683 = x_2_9683 + 1;
            }
            y_7019 = y_7019 + 1;
        }
    }

    fn f_hoist_989(&self, k_6968: &R<S12>, S_6969: &R<S8>) {
        let mut y_6970: i64 = 0;
        let mut q_6971: Arr<f64> = <Arr<f64>>::u();
        let mut b_6972: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6973: Arr<f64> = <Arr<f64>>::u();
        let mut i_6974: i64 = 0;
        let mut p_6975: f64 = f64::NAN;
        let mut x_6976: i64 = 0;
        let mut y_2_9659: f64 = f64::NAN;
        let mut y_3_9660: i64 = 0;
        q_6971 = self.f_nq_972(&k_6968, &Arr::of(vec![255.0, 240.0, 212.0]));
        b_6972 = self.f_nq_972(&k_6968, &Arr::of(vec![240.0, 188.0, 108.0]));
        b2_6973 = self.f_nq_972(&k_6968, &Arr::of(vec![168.0, 108.0, 80.0]));
        y_6970 = 18;;
        'l1: while (y_6970 < 41) {
            self.f_dot9_974_0(103, y_6970, &q_6971, 0.85);
            self.f_dot9_974_0(106, y_6970, &q_6971, 0.6);
            y_6970 = y_6970 + 1;
        }
        self.f_R9_973_4(103, 17, 4, 1, &self.f_nq_972(&k_6968, &Arr::of(vec![255.0, 240.0, 200.0])));
        i_6974 = 0;;
        'l2: while (i_6974 < 3) {
            'c2: {
                p_6975 = ((S_6969.d[37].get() + ((i_6974 * 16) as f64)) % 48.0);;
                if (p_6975 < 22.0) {
                    x_6976 = 103;;
                    y_2_9659 = (40.0 - p_6975);;
                } else {
                    if (p_6975 < 24.0) {
                        break 'c2;
                    } else {
                        if (p_6975 < 46.0) {
                            x_6976 = 106;;
                            y_2_9659 = ((18.0 + p_6975) - 24.0);;
                        } else {
                            break 'c2;
                        }
                    }
                }
                y_3_9660 = i64f(m::round(y_2_9659));;
                self.f_R9_973_4((x_6976 - 1), (y_3_9660 - 1), 3, 1, &b_6972);
                self.f_R9_973_4((x_6976 - 1), y_3_9660, 3, 1, &b2_6973);
                if (S_6969.d[4].get() > 0.6) {
                    self.f_R9_973_4((x_6976 - 1), (y_3_9660 - 2), 3, 1, &k_6968.sc_.get());
                } else {
                    if (x_6976 == 103) {
                        self.f_R9_973_4((x_6976 - 1), (y_3_9660 - 2), 3, 1, &self.f_nq_972(&k_6968, &(if (i_6974 != 0) { Arr::of(vec![255.0, 244.0, 228.0]) } else { Arr::of(vec![128.0, 208.0, 120.0]) })));
                    }
                }
            }
            i_6974 = i_6974 + 1;
        }
    }

    fn f_stairlamps_990(&self, k_6977: &R<S12>, S_6978: &R<S8>) {
        let mut i_6979: i64 = 0;
        let mut p_6980: [f64; 2] = <[f64; 2]>::u();
        let mut a_6981: f64 = f64::NAN;
        i_6979 = 0;;
        'l1: while (i_6979 < 7) {
            p_6980 = self.g_SLP_6552.get(i_6979);;
            a_6981 = self.f_clamp_2_0(((S_6978.d[18].get() * 7.0) - (i_6979 as f64)), 0, 1);;
            self.f_R9_973_0(p_6980[0], p_6980[1], 1, 2, &self.f_nq_972(&k_6977, &Arr::of(vec![108.0, 84.0, 104.0])));
            self.f_dot9_974_1(p_6980[0], p_6980[1], &(if (a_6981 > 0.05) { self.f_mix_615(&self.f_nq_972(&k_6977, &Arr::of(vec![200.0, 168.0, 160.0])), &Arr::of(vec![255.0, 224.0, 140.0]), a_6981) } else { self.f_nq_972(&k_6977, &Arr::of(vec![200.0, 168.0, 160.0])) }), f64::NAN);
            if (a_6981 > 0.05) {
                let _ = k_6977.G_.r().push(R::new(S16 { _0_: Cell::new(p_6980[0]), _1_: Cell::new(p_6980[1]), _2_: Cell::new(5.0), _3_: JC::new(Arr::of(vec![255.0, 160.0, 64.0])), _4_: Cell::new(((0.34 * a_6981) * (1.0 - (0.8 * k_6977.dw_.get())))) }));
            }
            i_6979 = i_6979 + 1;
        }
    }

    fn f_icicles_996(&self, k_7048: &R<S12>, S_7049: &R<S8>) {
        let mut i_7050: i64 = 0;
        let mut r_7051: [f64; 3] = <[f64; 3]>::u();
        let mut x_7052: f64 = f64::NAN;
        let mut l_7053: i64 = 0;
        let mut j_7054: i64 = 0;
        let mut v_7055: f64 = f64::NAN;
        let mut x_3_9699: i64 = 0;
        let mut l_3_9701: i64 = 0;
        let mut j_3_9703: i64 = 0;
        v_7055 = S_7049.d[19].get();
        if (v_7055 < 0.05) {
            return;
        }
        i_7050 = 0;;
        'l1: while (i_7050 < 7) {
            r_7051 = self.g_RFX_6497.get(i_7050);;
            x_7052 = r_7051[0];;
            'l2: while (x_7052 <= r_7051[1]) {
                l_7053 = i64f(m::round((v_7055 * (0.6 + (self.f_hsh_84_0(((x_7052 * 5.0) + (i_7050 as f64))) * 2.6)))));;
                j_7054 = 0;;
                'l3: while (j_7054 < l_7053) {
                    self.f_dot9_974_1(x_7052, (r_7051[2] + (j_7054 as f64)), &(if (j_7054 != 0) { k_7048.icq_.get() } else { k_7048.wt_.get() }), 0.95);
                    j_7054 = j_7054 + 1;
                }
                x_7052 = (x_7052 + ((2 + (i32f((self.f_hsh_84_0((x_7052 * 3.3)) * 2.0)) | i32i(0))) as f64));;
            }
            i_7050 = i_7050 + 1;
        }
        x_3_9699 = 70;;
        'l4: while (x_3_9699 < 91) {
            l_3_9701 = i64f(m::round((v_7055 * (1.0 + (self.f_hsh_84_1((x_3_9699 * 9)) * 4.0)))));;
            j_3_9703 = 0;;
            'l5: while (j_3_9703 < l_3_9701) {
                self.f_dot9_974_0(x_3_9699, (55 + j_3_9703), &(if (j_3_9703 != 0) { k_7048.icq_.get() } else { k_7048.wt_.get() }), f64::NAN);
                j_3_9703 = j_3_9703 + 1;
            }
            x_3_9699 = (x_3_9699 + 3);;
        }
    }

    fn f_slide_1001(&self, k_7088: &R<S12>, S_7089: &R<S8>) {
        let mut i_7090: i64 = 0;
        let mut q_7091: f64 = f64::NAN;
        let mut B_7092: Ta<f64> = <Ta<f64>>::u();
        let mut r_7093: [f64; 3] = <[f64; 3]>::u();
        let mut d_7094: f64 = f64::NAN;
        let mut L_7095: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_9718: i64 = 0;
        let mut i_3_9719: i64 = 0;
        let mut q_3_9722: Arr<f64> = <Arr<f64>>::u();
        B_7092 = S_7089.bare_.get();
        d_7094 = k_7088.dt_.get();
        L_7095 = S_7089.lump_.get();
        i_7090 = 1;;
        'l1: while (i_7090 < 8) {
            if (((i_7090 as f64) != S_7089.d[44].get()) || (S_7089.d[43].get() <= 0.0)) {
                B_7092.set(i_7090, m::max(0.0, (B_7092.get(i_7090) - (d_7094 * 0.045))));;
            }
            i_7090 = i_7090 + 1;
        }
        if (S_7089.d[43].get() > 0.001) {
            B_7092.setf(S_7089.d[44].get(), m::min(1.0, (B_7092.getf(S_7089.d[44].get()) + (d_7094 * 0.95))));;
            {  let t0 = S_7089.d[43].get(); let t1 = (t0 - d_7094); S_7089.d[43].set(t1);  };
            r_7093 = self.g_RFX_6497.getf((S_7089.d[44].get() - 1.0));;
            i_2_9718 = 0;;
            'l2: while (i_2_9718 < 2) {
                if (L_7095.len() < 46) {
                    q_7091 = self.rng.next();;
                    let _ = L_7095.push(Arr::<f64>::of(vec![(r_7093[0] + (q_7091 * (r_7093[1] - r_7093[0]))), ((r_7093[2] - 1.0) - 1e-9), (4.0 + (self.rng.next() * 6.0)), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), (-2.0 - (self.rng.next() * 2.0))]));
                }
                i_2_9718 = i_2_9718 + 1;
            }
            if (S_7089.d[43].get() <= 0.001) {
                S_7089.d[46].set((7.0 + (self.rng.next() * 4.0)));;
            }
        } else {
            if ((S_7089.d[4].get() > 0.34) && (S_7089.d[2].get() > 4.0)) {
                {  let t2 = S_7089.d[46].get(); let t3 = (t2 - d_7094); S_7089.d[46].set(t3);  };
                if (S_7089.d[46].get() <= 0.0) {
                    S_7089.d[45].set(((S_7089.d[45].get() + 1.0) % 6.0));;
                    S_7089.d[44].set(vgf(&([4.0, 2.0, 5.0, 3.0, 1.0, 7.0]), S_7089.d[45].get()));;
                    S_7089.d[43].set(1.1);;
                }
            }
        }
        i_3_9719 = (L_7095.len() - 1);;
        'l3: while (i_3_9719 >= 0) {
            'c3: {
                q_3_9722 = L_7095.get(i_3_9719);;
                {  let t4 = q_3_9722.get(2); let t5 = (t4 + (46.0 * d_7094)); q_3_9722.set(2, t5);  };
                {  let t6 = q_3_9722.get(1); let t7 = (t6 + (q_3_9722.get(2) * d_7094)); q_3_9722.set(1, t7);  };
                {  let t8 = q_3_9722.get(0); let t9 = (t8 + (q_3_9722.get(4) * d_7094)); q_3_9722.set(0, t9);  };
                if (q_3_9722.get(1) > 68.0) {
                    let _ = L_7095.splice((i_3_9719 as f64), 1.0, vec![]);
                    break 'c3;
                }
                self.f_R9_973_4(i64f(m::round(q_3_9722.get(0))), i64f(m::round(q_3_9722.get(1))), (2 + (i32f(q_3_9722.get(3)) & i32i(1))), 2, &k_7088.sc_.get());
                self.f_dot9_974_1((q_3_9722.get(0) + ((if tr(q_3_9722.get(3)) { 1 } else { 0 }) as f64)), (q_3_9722.get(1) + 2.0), &k_7088.sc2_.get(), f64::NAN);
                self.f_dot9_974_1(q_3_9722.get(0), (q_3_9722.get(1) - 2.0), &k_7088.wt_.get(), 0.6);
                self.f_dot9_974_1((q_3_9722.get(0) + 1.0), (q_3_9722.get(1) - 4.0), &k_7088.wt_.get(), 0.35);
            }
            i_3_9719 = i_3_9719 - 1;
        }
    }

    fn f_lastlight_1012(&self, k_7222: &R<S12>, S_7223: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7224: f64 = f64::NAN;
        let mut i_7225: i64 = 0;
        let mut j_7226: i64 = 0;
        let mut x_7227: i64 = 0;
        let mut y_7228: i64 = 0;
        let mut a_7229: f64 = f64::NAN;
        let mut y_3_9784: i64 = 0;
        let mut x_3_9786: i64 = 0;
        let mut a_2_9789: f64 = f64::NAN;
        v_7224 = k_7222.sun_.get();
        if (v_7224 < 0.03) {
            return;
        }
        if !self.g_LG_6579.get().some() {
            self.g_LG_6579.set(Ta::<f32>::new(8192.0));;
            y_7228 = 0;;
            'l1: while (y_7228 < 64) {
                x_7227 = 0;;
                'l2: while (x_7227 < 128) {
                    { let t0 = self.g_LG_6579.get(); let t1 = ((y_7228 * 128) + x_7227); let t2 = self.f_clamp_2_0((((((37 - y_7228) as f64) - (((x_7227 - 80) as f64) * 0.1)) + ((self.f_n2_946(((x_7227 as f64) * 0.12), 5.0) - 0.5) * 5.0)) / 7.0), (-1), 1); t0.set(t1, t2); };
                    x_7227 = x_7227 + 1;
                }
                y_7228 = y_7228 + 1;
            }
        }
        y_3_9784 = 0;;
        'l3: while (y_3_9784 < 64) {
            x_3_9786 = 39;; i_7225 = ((y_3_9784 * 128) + 39);; j_7226 = (i_7225 * 3);;
            'l4: while (x_3_9786 < 128) {
                'c4: {
                    if (self.g_GT_6478.r().geti(i_7225) < 4) {
                        break 'c4;
                    }
                    a_7229 = (self.g_LG_6579.r().get(i_7225) * v_7224);;
                    if (a_7229 > 0.0) {
                        l_g_fb_5.set(j_7226, m::min(255.0, (((l_g_fb_5.geti(j_7226) as f64) * (1.0 + (0.24 * a_7229))) + (14.0 * a_7229))));;
                        { let t3 = (j_7226 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 + (0.08 * a_7229))); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_7226 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (0.3 * a_7229))); l_g_fb_5.set(t6, t8);  };
                    } else {
                        a_2_9789 = (-a_7229);;
                        { let t9 = j_7226; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) * (1.0 - (0.34 * a_2_9789))); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (j_7226 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) * (1.0 - (0.22 * a_2_9789))); l_g_fb_5.set(t12, t14);  };
                        l_g_fb_5.set((j_7226 + 2), (((l_g_fb_5.geti((j_7226 + 2)) as f64) * (1.0 - (0.02 * a_2_9789))) + (12.0 * a_2_9789)));;
                    }
                }
                x_3_9786 = x_3_9786 + 1; i_7225 = i_7225 + 1; j_7226 = (j_7226 + 3);;
            }
            y_3_9784 = y_3_9784 + 1;
        }
    }

    fn f_rimlight_1017(&self, q_7270: &Arr<f64>, r_7271: f64, all_7272: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7273: i64 = 0;
        let mut y_7274: i64 = 0;
        let mut i_7275: i64 = 0;
        let mut j_7276: i64 = 0;
        y_7274 = 3;;
        'l1: while (y_7274 < 64) {
            x_7273 = 39;;
            'l2: while (x_7273 < 128) {
                'c2: {
                    i_7275 = ((y_7274 * 128) + x_7273);;
                    if (!(self.g_RIM_6489.r().geti(i_7275) != 0) || (!all_7272 && (self.g_RIM_6489.r().geti(i_7275) < 2))) {
                        break 'c2;
                    }
                    j_7276 = (i_7275 * 3);;
                    { let t0 = j_7276; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7270.get(0) - (l_g_fb_5.geti(j_7276) as f64)) * r_7271)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7276 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7270.get(1) - (l_g_fb_5.geti((j_7276 + 1)) as f64)) * r_7271)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7276 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7270.get(2) - (l_g_fb_5.geti((j_7276 + 2)) as f64)) * r_7271)); l_g_fb_5.set(t6, t8);  };
                }
                x_7273 = x_7273 + 1;
            }
            y_7274 = y_7274 + 1;
        }
    }

    fn f_eaves_995(&self, k_7041: &R<S12>, S_7042: &R<S8>) {
        let mut v_7043: f64 = f64::NAN;
        let mut i_7044: i64 = 0;
        let mut p_7045: f64 = f64::NAN;
        let mut y_7046: i64 = 0;
        let mut e_7047: [f64; 3] = <[f64; 3]>::u();
        v_7043 = S_7042.d[9].get();
        if (v_7043 < 0.04) {
            return;
        }
        i_7044 = 0;;
        'l1: while (i_7044 < 13) {
            'c1: {
                e_7047 = self.g_EAV_6559.get(i_7044);;
                if (self.f_hsh_84_1(((i_7044 * 3) + 1)) > (v_7043 * 1.3)) {
                    break 'c1;
                }
                y_7046 = 0;;
                'l2: while ((y_7046 as f64) < e_7047[2]) {
                    p_7045 = self.f_pn_945_1(((((y_7046 as f64) * 0.42) - (k_7041.t_.get() * 5.0)) + ((i_7044 * 9) as f64)), i_7044, 64);;
                    if (p_7045 > (0.48 - (v_7043 * 0.1))) {
                        self.f_dot9_974_1(e_7047[0], (e_7047[1] + (y_7046 as f64)), &(if (p_7045 > 0.7) { k_7041.r1_.get() } else { k_7041.r2_.get() }), 0.8);
                    }
                    y_7046 = y_7046 + 1;
                }
            }
            i_7044 = i_7044 + 1;
        }
    }

    fn f_halo_621_1(&self, cx_4177: f64, cy_4178: f64, r_4179: f64, q_4180: &Arr<f64>, a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: f64 = f64::NAN;
        let mut j_4183: f64 = f64::NAN;
        let mut rr_4184: f64 = f64::NAN;
        let mut v_4185: f64 = f64::NAN;
        let mut n_4186: f64 = f64::NAN;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8691: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8693: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8691 = self.f_C_1(&q_4180);;
        cx_4177 = ((i32f(cx_4177) | i32i(0)) as f64);;
        cy_4178 = ((i32f(cy_4178) | i32i(0)) as f64);;
        j_4183 = m::max((-r_4179), (-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64.0)) {
            i_4182 = m::max((-r_4179), (-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128.0)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8693 = (1.0 - (m::sqrt(v_4185) / r_4179));;
                    v_2_8693 = (v_2_8693 * ((a_4181 * (0.5 + (0.5 * v_2_8693))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128.0) + cx_4177) + i_4182) * 3.0);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4186)) as f64) * q_2_8691.get(0)) * f_4187) * v_2_8693)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4186 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 1.0))) as f64) * q_2_8691.get(1)) * f_4187) * v_2_8693)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4186 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 2.0))) as f64) * q_2_8691.get(2)) * f_4187) * v_2_8693)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4182 = i_4182 + 1.0;
            }
            j_4183 = j_4183 + 1.0;
        }
    }

    fn f_lamplight_1018(&self, k_7277: &R<S12>, S_7278: &R<S8>) {
        let mut i_7279: i64 = 0;
        let mut g_7280: [f64; 4] = <[f64; 4]>::u();
        let mut v_7281: f64 = f64::NAN;
        let mut i_3_9802: i64 = 0;
        let mut g_3_9804: R<S16> = <R<S16>>::u();
        v_7281 = ((S_7278.d[17].get() * (1.0 - (k_7277.dw_.get() * 0.85))) * (1.0 - (S_7278.d[20].get() * 0.45)));
        if (v_7281 > 0.03) {
            i_7279 = 0;;
            'l1: while (i_7279 < 8) {
                g_7280 = self.g_GLW_6604.get(i_7279);;
                self.f_halo_621_1(g_7280[0], g_7280[1], g_7280[2], &Arr::of(vec![255.0, 168.0, 72.0]), (g_7280[3] * v_7281));
                i_7279 = i_7279 + 1;
            }
        }
        i_3_9802 = 0;;
        'l2: while (i_3_9802 < k_7277.G_.r().len()) {
            g_3_9804 = k_7277.G_.r().get(i_3_9802);;
            if (g_3_9804._4_.get() > 0.02) {
                self.f_halo_621_1(g_3_9804._0_.get(), g_3_9804._1_.get(), g_3_9804._2_.get(), &g_3_9804._3_.get(), g_3_9804._4_.get());
            }
            i_3_9802 = i_3_9802 + 1;
        }
    }

    fn f_lap_1011(&self, k_7198: &R<S12>, S_7199: &R<S8>, Q_7200: &Arr<Arr<f64>>, all_7201: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7202: f64 = f64::NAN;
        let mut x_7203: i64 = 0;
        let mut y_7204: i64 = 0;
        let mut a_7205: f64 = f64::NAN;
        let mut b_7206: f64 = f64::NAN;
        let mut i_7207: i64 = 0;
        let mut j_7208: i64 = 0;
        let mut z_7209: f64 = f64::NAN;
        let mut q_7210: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7211: Arr<f64> = <Arr<f64>>::u();
        let mut lv_7212: f64 = f64::NAN;
        let mut F_7213: Ta<f32> = <Ta<f32>>::u();
        let mut t_7214: f64 = f64::NAN;
        let mut ds_7215: f64 = f64::NAN;
        let mut y0_7216: i64 = 0;
        let mut g_7217: Arr<f64> = <Arr<f64>>::u();
        let mut fl_7218: bool = false;
        let mut r0_7219: f64 = f64::NAN;
        let mut r1_7220: f64 = f64::NAN;
        let mut r2_7221: f64 = f64::NAN;
        let mut y_2_9770: i64 = 0;
        let mut x_3_9772: i64 = 0;
        let mut z_2_9776: f64 = f64::NAN;
        let mut z_3_9777: f64 = f64::NAN;
        v_7202 = S_7199.d[15].get();
        lv_7212 = S_7199.d[14].get();
        F_7213 = S_7199.fnl_.get();
        t_7214 = k_7198.t_.get();
        ds_7215 = S_7199.d[23].get();
        g_7217 = k_7198.gq_.get();
        fl_7218 = (k_7198.lfs_.get() > 0.02);
        if ((v_7202 < 0.02) || (lv_7212 > 71.0)) {
            return;
        }
        q_7210 = self.f_mix_615(&Q_7200.get(5), &Q_7200.get(6), 0.75);;
        q2_7211 = self.f_mix_615(&Q_7200.get(4), &Q_7200.get(5), 0.25);;
        y0_7216 = 30.max(i64f(m::floor((lv_7212 - 17.0))));;
        y_7204 = (30 + (if all_7201 { 0 } else { (i32f(S_7199.d[33].get()) & i32i(1)) }));;
        'l1: while (y_7204 < 64) {
            if (y_7204 >= (y0_7216 - 2)) {
                x_7203 = 38;;
                'l2: while (x_7203 < 128) {
                    { let t0 = ((y_7204 * 128) + x_7203); let t1 = ((self.f_pn_945_0(((((x_7203 as f64) * 0.05) + (ds_7215 * 1.3)) + 9.0), (((y_7204 as f64) * 0.1) - (t_7214 * 0.06)), 64) * 0.66) + (self.f_pn_945_0((((x_7203 as f64) * 0.14) + (ds_7215 * 2.0)), (((y_7204 as f64) * 0.26) + 5.0), 64) * 0.34)); F_7213.set(t0, t1); };
                    x_7203 = x_7203 + 1;
                }
            }
            y_7204 = (y_7204 + (if all_7201 { 1 } else { 2 }));;
        }
        y_2_9770 = y0_7216;;
        'l3: while (y_2_9770 < 64) {
            x_3_9772 = 39;; i_7207 = ((y_2_9770 * 128) + 39);; j_7208 = (i_7207 * 3);;
            'l4: while (x_3_9772 < 128) {
                'c4: {
                    b_7206 = F_7213.get(i_7207);;
                    z_7209 = ((((y_2_9770 as f64) - lv_7212) + ((b_7206 - 0.5) * 24.0)) - (self.f_clamp_2_0((((x_3_9772 - 76) as f64) / 50.0), 0, 1) * 3.0));;
                    if (x_3_9772 < 62) {
                        z_7209 = (z_7209 - (((62 - x_3_9772) as f64) * 0.55));;
                    }
                    a_7205 = ((self.f_clamp_2_0((z_7209 / 4.0), 0, 1) * 0.94) * v_7202);;
                    if (a_7205 < 0.02) {
                        break 'c4;
                    }
                    z_2_9776 = self.f_clamp_2_0(((b_7206 - 0.36) * 3.1), 0, 1);;
                    r0_7219 = (q2_7211.get(0) + ((q_7210.get(0) - q2_7211.get(0)) * z_2_9776));;
                    r1_7220 = (q2_7211.get(1) + ((q_7210.get(1) - q2_7211.get(1)) * z_2_9776));;
                    r2_7221 = (q2_7211.get(2) + ((q_7210.get(2) - q2_7211.get(2)) * z_2_9776));;
                    if fl_7218 {
                        z_3_9777 = (self.f_glowIn_1009(&k_7198, &S_7199, x_3_9772, y_2_9770) * (0.45 + (z_2_9776 * 0.55)));;
                        r0_7219 = (r0_7219 + ((g_7217.get(0) - r0_7219) * z_3_9777));;
                        r1_7220 = (r1_7220 + ((g_7217.get(1) - r1_7220) * z_3_9777));;
                        r2_7221 = (r2_7221 + ((g_7217.get(2) - r2_7221) * z_3_9777));;
                    }
                    { let t2 = j_7208; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((r0_7219 - (l_g_fb_5.geti(j_7208) as f64)) * a_7205)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (j_7208 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((r1_7220 - (l_g_fb_5.geti((j_7208 + 1)) as f64)) * a_7205)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (j_7208 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((r2_7221 - (l_g_fb_5.geti((j_7208 + 2)) as f64)) * a_7205)); l_g_fb_5.set(t8, t10);  };
                }
                x_3_9772 = x_3_9772 + 1; i_7207 = i_7207 + 1; j_7208 = (j_7208 + 3);;
            }
            y_2_9770 = y_2_9770 + 1;
        }
    }

    fn f_land9_1006(&self, X_7142: f64) -> [f64; 2] {
        let mut T_7143: Arr<f64> = <Arr<f64>>::u();
        T_7143 = self.g_TOPS_6490.r().get((i32f(X_7142) | i32i(0)));
        if ((T_7143.len() != 0) && (self.rng.next() < 0.8)) {
            return [T_7143.get((i32f((self.rng.next() * (T_7143.len() as f64))) | i32i(0))), 1.0];
        }
        return (if (X_7142 < 45.0) { [(48.0 + (self.rng.next() * 18.0)), 0.0] } else { [72.0, 0.0] });
    }

    fn f_pick9_1007(&self, S_7144: &R<S8>, q_7145: &R<S19>, warm_7146: i64) {
        let mut r_7147: f64 = f64::NAN;
        let mut z_7148: f64 = f64::NAN;
        let mut m_7149: i64 = 0;
        let mut L_7150: [f64; 2] = <[f64; 2]>::u();
        let mut X_7151: f64 = f64::NAN;
        r_7147 = self.rng.next();
        z_7148 = 0.0;
        q_7145.k_.set(-1.0);;
        m_7149 = 0;;
        'l1: while (m_7149 < 6) {
            z_7148 = (z_7148 + S_7144.I_.r().get(m_7149));;
            if (r_7147 < z_7148) {
                q_7145.k_.set((m_7149 as f64));;
                break 'l1;
            }
            m_7149 = m_7149 + 1;
        }
        q_7145.w_.set((self.rng.next() * 0.8));;
        if (q_7145.k_.get() < 0.0) {
            return;
        }
        q_7145.y_.set((if (warm_7146 != 0) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7145.s_.set(vgf(&self.g_SLN_6570, q_7145.k_.get()));;
        X_7151 = (if ((q_7145.k_.get() == 2.0) && (self.rng.next() < 0.4)) { (46.0 + (self.rng.next() * 80.0)) } else { (self.rng.next() * 128.0) });;
        L_7150 = self.f_land9_1006(X_7151);;
        q_7145.l_.set(L_7150[0]);;
        q_7145.g_.set(L_7150[1]);;
        q_7145.x_.set((X_7151 - (q_7145.s_.get() * (q_7145.l_.get() - q_7145.y_.get()))));;
        q_7145.b_.set(0.0);;
        q_7145.h_.set((self.rng.next() * 6.0));;
        q_7145.v_.set((vgf(&self.g_VEL_6571, q_7145.k_.get()) * (0.85 + (self.rng.next() * 0.3))));;
        if (q_7145.y_.get() > q_7145.l_.get()) {
            q_7145.y_.set((q_7145.l_.get() - 1.0));;
        }
    }

    fn f_clamp_2_4(&self, v_321: i64, a_322: i64, b_323: i64) -> i64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_under_1005(&self, X_7138: f64, y_7139: f64) -> f64 {
        let mut T_7140: Arr<f64> = <Arr<f64>>::u();
        let mut i_7141: i64 = 0;
        T_7140 = self.g_TOPS_6490.get().get(self.f_clamp_2_4((i32f(X_7138) | i32i(0)), 0, 127));
        i_7141 = 0;;
        'l1: while (i_7141 < T_7140.len()) {
            if (T_7140.get(i_7141) > (y_7139 + 0.5)) {
                return T_7140.get(i_7141);
            }
            i_7141 = i_7141 + 1;
        }
        return 72.0;
    }

    fn f_fall_1008(&self, k_7152: &R<S12>, S_7153: &R<S8>, fresh_7154: bool) {
        let mut i_7155: i64 = 0;
        let mut j_7156: i64 = 0;
        let mut q_7157: R<S19> = <R<S19>>::u();
        let mut n_7158: i64 = 0;
        let mut A_7159: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut I_7160: Ta<f64> = <Ta<f64>>::u();
        let mut to_7161: f64 = f64::NAN;
        let mut L_7162: i64 = 0;
        let mut x_7163: f64 = f64::NAN;
        let mut y_7164: f64 = f64::NAN;
        let mut c1_7165: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7166: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7167: Arr<f64> = <Arr<f64>>::u();
        let mut f_7168: f64 = f64::NAN;
        let mut sum_7169: f64 = f64::NAN;
        let mut i_2_9742: i64 = 0;
        let mut i_3_9743: i64 = 0;
        let mut i_4_9744: i64 = 0;
        let mut i_5_9745: i64 = 0;
        let mut q_3_9748: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9749: i64 = 0;
        let mut y_2_9751: i64 = 0;
        let mut j_3_9754: i64 = 0;
        n_7158 = 170;
        A_7159 = S_7153.dp_.get();
        I_7160 = S_7153.I_.get();
        c1_7165 = k_7152.r1_.get();
        c2_7166 = k_7152.r2_.get();
        cs_7167 = k_7152.wt_.get();
        sum_7169 = 0.0;
        i_7155 = 0;;
        'l1: while (i_7155 < 6) {
            to_7161 = (if ((self.g_KIND_6569.getf(S_7153.d[0].get()) == (i_7155 as f64)) && (S_7153.d[2].get() > 2.8)) { self.g_RATE_6568.getf(S_7153.d[0].get()) } else { 0.0 });;
            I_7160.set(i_7155, (if (to_7161 > I_7160.get(i_7155)) { m::min(to_7161, (I_7160.get(i_7155) + (k_7152.dt_.get() * (0.012 + (I_7160.get(i_7155) * 0.45))))) } else { m::max(to_7161, (I_7160.get(i_7155) - (k_7152.dt_.get() * (0.02 + (I_7160.get(i_7155) * 0.4))))) }));;
            sum_7169 = (sum_7169 + I_7160.get(i_7155));;
            i_7155 = i_7155 + 1;
        }
        if fresh_7154 {
            i_2_9742 = 0;;
            'l2: while (i_2_9742 < 6) {
                I_7160.set(i_2_9742, (if (self.g_KIND_6569.getf(S_7153.d[0].get()) == (i_2_9742 as f64)) { self.g_RATE_6568.getf(S_7153.d[0].get()) } else { 0.0 }));;
                i_2_9742 = i_2_9742 + 1;
            }
            i_3_9743 = 0;;
            'l3: while (i_3_9743 < n_7158) {
                let _ = A_7159.push(R::new(S19 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_9743 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.1), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                self.f_pick9_1007(&S_7153, &A_7159.get(i_3_9743), 1);
                i_3_9743 = i_3_9743 + 1;
            }
        }
        if ((sum_7169 < 0.003) && !tr(S_7153.d[34].get())) {
            return;
        }
        S_7153.d[34].set((false as i64 as f64));;
        i_4_9744 = 0;;
        'l4: while (i_4_9744 < n_7158) {
            'c4: {
                q_7157 = A_7159.get(i_4_9744);;
                if (q_7157.k_.get() < 0.0) {
                    {  let t0 = q_7157.w_.get(); let t1 = (t0 - k_7152.dt_.get()); q_7157.w_.set(t1);  };
                    if ((q_7157.w_.get() < 0.0) && (sum_7169 > 0.004)) {
                        self.f_pick9_1007(&S_7153, &q_7157, 0);
                    }
                    break 'c4;
                }
                S_7153.d[34].set((true as i64 as f64));;
                if tr(q_7157.b_.get()) {
                    {  let t2 = q_7157.vy_.get(); let t3 = (t2 + (95.0 * k_7152.dt_.get())); q_7157.vy_.set(t3);  };
                    {  let t4 = q_7157.y_.get(); let t5 = (t4 + (q_7157.vy_.get() * k_7152.dt_.get())); q_7157.y_.set(t5);  };
                    {  let t6 = q_7157.x_.get(); let t7 = (t6 + (q_7157.s_.get() * k_7152.dt_.get())); q_7157.x_.set(t7);  };
                    if ((q_7157.x_.get() < 0.0) || (q_7157.y_.get() > 66.0)) {
                        q_7157.k_.set(-1.0);;
                        break 'c4;
                    }
                    if ((q_7157.vy_.get() > 0.0) && (q_7157.y_.get() >= self.f_under_1005(q_7157.x_.get(), ((q_7157.y_.get() - (q_7157.vy_.get() * k_7152.dt_.get())) - 1.2)))) {
                        {  let t8 = self.f_under_1005(q_7157.x_.get(), ((q_7157.y_.get() - (q_7157.vy_.get() * k_7152.dt_.get())) - 1.2)); q_7157.y_.set(t8); };
                        {  let t9 = q_7157.b_.get(); let n_ = t9 + 1.0; q_7157.b_.set(n_);  };
                        q_7157.vy_.set((-13.0 - (self.rng.next() * 7.0)));;
                        {  let t10 = q_7157.s_.get(); let t11 = (t10 - (self.rng.next() * 3.0)); q_7157.s_.set(t11);  };
                        if (q_7157.b_.get() > 5.0) {
                            q_7157.k_.set(-1.0);;
                            break 'c4;
                        }
                    }
                    self.f_dot9_974_1(q_7157.x_.get(), (q_7157.y_.get() - 1.0), &cs_7167, f64::NAN);
                    self.f_dot9_974_1((q_7157.x_.get() + 1.0), (q_7157.y_.get() - 1.0), &cs_7167, f64::NAN);
                    self.f_dot9_974_1(q_7157.x_.get(), q_7157.y_.get(), &cs_7167, f64::NAN);
                    self.f_dot9_974_1((q_7157.x_.get() + 1.0), q_7157.y_.get(), &c2_7166, f64::NAN);
                    break 'c4;
                }
                {  let t12 = q_7157.y_.get(); let t13 = (t12 + (q_7157.v_.get() * k_7152.dt_.get())); q_7157.y_.set(t13);  };
                {  let t14 = q_7157.x_.get(); let t15 = (t14 + ((q_7157.v_.get() * q_7157.s_.get()) * k_7152.dt_.get())); q_7157.x_.set(t15);  };
                if (q_7157.y_.get() >= q_7157.l_.get()) {
                    if ((q_7157.k_.get() == 2.0) && tr(q_7157.g_.get())) {
                        q_7157.b_.set(1.0);;
                        q_7157.vy_.set((-14.0 - (self.rng.next() * 10.0)));;
                        q_7157.s_.set(((self.rng.next() * 10.0) - 9.0));;
                        break 'c4;
                    }
                    if (((q_7157.k_.get() != 4.0) && tr(q_7157.g_.get())) && (S_7153.sp_.r().len() < 40)) {
                        let _ = S_7153.sp_.r().push(Arr::<f64>::of(vec![q_7157.x_.get(), q_7157.l_.get(), 0.01]));
                    }
                    self.f_pick9_1007(&S_7153, &q_7157, 0);
                    break 'c4;
                }
                x_7163 = q_7157.x_.get();;
                y_7164 = q_7157.y_.get();;
                if (q_7157.k_.get() == 4.0) {
                    x_2_9749 = i64f(m::round((x_7163 + (m::sin(((k_7152.t_.get() * 0.9) + q_7157.h_.get())) * 1.8))));;
                    y_2_9751 = i64f(m::round(y_7164));;
                    self.f_dot9_974_0(x_2_9749, y_2_9751, &cs_7167, f64::NAN);
                    if (q_7157.f_.get() == 1.0) {
                        self.f_dot9_974_0((x_2_9749 + 1), y_2_9751, &cs_7167, f64::NAN);
                        self.f_dot9_974_0(x_2_9749, (y_2_9751 + 1), &cs_7167, f64::NAN);
                        self.f_dot9_974_0((x_2_9749 + 1), (y_2_9751 + 1), &c2_7166, f64::NAN);
                    }
                    break 'c4;
                }
                if (q_7157.k_.get() == 2.0) {
                    self.f_dot9_974_1(x_7163, y_7164, &cs_7167, f64::NAN);
                    self.f_dot9_974_1((x_7163 + 1.0), y_7164, &cs_7167, f64::NAN);
                    self.f_dot9_974_1(x_7163, (y_7164 + 1.0), &cs_7167, f64::NAN);
                    self.f_dot9_974_1((x_7163 + 1.0), (y_7164 + 1.0), &c2_7166, f64::NAN);
                    break 'c4;
                }
                if (q_7157.k_.get() == 3.0) {
                    if ((i32i(i_4_9744) & i32i(1)) != 0) {
                        self.f_dot9_974_1(x_7163, y_7164, &cs_7167, f64::NAN);
                        self.f_dot9_974_1((x_7163 + 1.0), y_7164, &cs_7167, f64::NAN);
                        self.f_dot9_974_1(x_7163, (y_7164 + 1.0), &c2_7166, f64::NAN);
                    } else {
                        j_7156 = 0;;
                        'l5: while (j_7156 < 3) {
                            self.f_dot9_974_1((x_7163 - ((j_7156 as f64) * q_7157.s_.get())), (y_7164 - (j_7156 as f64)), &c2_7166, (0.9 - ((j_7156 as f64) * 0.2)));
                            j_7156 = j_7156 + 1;
                        }
                    }
                    break 'c4;
                }
                L_7162 = ((if (q_7157.k_.get() == 1.0) { 9 } else { (if (q_7157.k_.get() == 5.0) { 6 } else { 4 }) }) - (if (q_7157.f_.get() < 1.0) { 2 } else { 0 }));;
                j_3_9754 = 0;;
                'l6: while (j_3_9754 < L_7162) {
                    self.f_dot9_974_1((x_7163 - ((j_3_9754 as f64) * q_7157.s_.get())), (y_7164 - (j_3_9754 as f64)), &(if ((j_3_9754 < 2) && (q_7157.f_.get() == 1.0)) { c1_7165.clone() } else { c2_7166.clone() }), ((if (q_7157.f_.get() < 1.0) { 0.5 } else { 0.85 }) * (1.0 - (((j_3_9754 as f64) / (L_7162 as f64)) * 0.6))));
                    j_3_9754 = j_3_9754 + 1;
                }
            }
            i_4_9744 = i_4_9744 + 1;
        }
        i_5_9745 = (S_7153.sp_.r().len() - 1);;
        'l7: while (i_5_9745 >= 0) {
            'c7: {
                q_3_9748 = S_7153.sp_.r().get(i_5_9745);;
                {  let t16 = q_3_9748.get(2); let t17 = (t16 + (k_7152.dt_.get() * 3.6)); q_3_9748.set(2, t17);  };
                f_7168 = q_3_9748.get(2);;
                if (f_7168 > 1.0) {
                    let _ = S_7153.sp_.r().splice((i_5_9745 as f64), 1.0, vec![]);
                    break 'c7;
                }
                self.f_dot9_974_1(((q_3_9748.get(0) - 1.0) - (f_7168 * 2.0)), ((q_3_9748.get(1) - 1.0) - f_7168), &c1_7165, (0.75 * (1.0 - f_7168)));
                self.f_dot9_974_1(((q_3_9748.get(0) + 1.0) + (f_7168 * 2.0)), ((q_3_9748.get(1) - 1.0) - f_7168), &c1_7165, (0.75 * (1.0 - f_7168)));
            }
            i_5_9745 = i_5_9745 - 1;
        }
    }

    fn f_anon_1025(&self, c_7304: &R<S9>, o_7305: &R<S0>) {
        let mut k_7306: R<S12> = <R<S12>>::u();
        let mut S_7307: R<S8> = <R<S8>>::u();
        let mut on_7308: f64 = f64::NAN;
        let mut fresh_7309: bool = false;
        let mut w_7310: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7311: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7312: f64 = f64::NAN;
        k_7306 = self.f_wk_88(&c_7304, &o_7305);
        S_7307 = c_7304.st_.r().cm9_.get();
        on_7308 = (if (o_7305.page_.get().some() && !((self.g_IX_6464.dg(o_7305.page_.get())).is_nan())) { self.g_IX_6464.dg(o_7305.page_.get()) } else { ((if k_7306.storm_.get() { 11 } else { (if k_7306.snow_.get() { 9 } else { (if k_7306.rain_.get() { 5 } else { (if k_7306.cloudy_.get() { 3 } else { (if (o_7305.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7309 = !S_7307.clone().some();
        self.f_place_955();
        self.f_skies9_961();
        if fresh_7309 {
            S_7307 = { let t0 = c_7304.st_.get(); let t1 = { let t2: f64 = on_7308; let t3: f64 = ((if (k_7306.el_.get() > 0.36) { 0 } else { (if (k_7306.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: Ta<f64> = Ta::<f64>::new(12.0); let t6: f64 = 99.0; let t7: f64 = k_7306.el_.get(); let t8: Ta<f64> = Ta::<f64>::new(6.0); let t9: Arr<R<S19>> = Arr::<R<S19>>::of(vec![]); let t10: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t11: Ta<f64> = Ta::<f64>::new(12.0); let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 60.5; let t22: f64 = 60.5; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: f64 = 1e-9; let t29: f64 = 0.5; let t30: f64 = 40.5; let t31: f64 = 0.5; let t32: f64 = 1e-9; let t33: f64 = 2.5; let t34: f64 = 0.0; let t35: f64 = 24.5; let t36: f64 = 6.5; let t37: f64 = 1e-9; let t38: f64 = (-1.0 - 1e-9); let t39: f64 = 1e-9; let t40: f64 = 74.0; let t41: f64 = 0.0; let t42: f64 = (true as i64 as f64); let t43: Ta<f32> = Ta::<f32>::new(8192.0); let t44: Ta<f32> = Ta::<f32>::new(8192.0); let t45: f64 = 0.1; let t46: f64 = 0.5; let t47: f64 = 3.5; let t48: f64 = 0.5; let t49: f64 = 1e-9; let t50: f64 = 1e-9; let t51: f64 = 1e-9; let t52: f64 = 3.5; let t53: Ta<f64> = Ta::<f64>::new(9.0); let t54: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t55: f64 = 1e-9; let t56: f64 = 1.0; let t57: f64 = 5.0; let t58: f64 = 3.5; R::new(S8 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t6), Cell::new(t7), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t58)], x: Default::default(), w_: JC::new(t4), v_: JC::new(t5), I_: JC::new(t8), dp_: JC::new(t9), sp_: JC::new(t10), cx_: JC::new(t11), fnb_: JC::new(t43), fnl_: JC::new(t44), bare_: JC::new(t53), lump_: JC::new(t54), sfr_: JC::new(<R<S20>>::u()) }) }; t0.cm9_.set(t1.clone()); t1 };;
            S_7307.d[41].set(0.0);;
            { let t62 = S_7307.w_.get(); let t63 = on_7308; let t64 = { let t59 = S_7307.v_.get(); let t60 = on_7308; let t61 = 1; t59.setif(t60, t61); t61 }; t62.setif(t63, t64); };
        }
        if !same(S_7307.d[0].get(), on_7308) {
            S_7307.d[0].set(on_7308);;
            S_7307.d[2].set(0.0);;
        }
        {  let t65 = S_7307.d[2].get(); let t66 = (t65 + k_7306.dt_.get()); S_7307.d[2].set(t66);  };
        {  let t67 = S_7307.d[33].get(); let n_ = t67 + 1.0; S_7307.d[33].set(n_);  };
        self.f_clock_1013(&k_7306, &S_7307, on_7308, fresh_7309);
        w_7310 = S_7307.w_.get();;
        Q_7311 = self.f_tints_970(&k_7306, &w_7310);;
        self.f_palette9_1015(&k_7306, &S_7307, &Q_7311);
        lf_7312 = self.f_flash_1016(&k_7306, &S_7307, on_7308);;
        {  let t68 = ((lf_7312 * self.f_smooth01_150_2(w_7310.get(11), 0.3, 0.9)) * 1.5); k_7306.lfs_.set(t68); };
        self.f_background_1020(&k_7306, &S_7307, &Q_7311, lf_7312, &w_7310, on_7308, (fresh_7309 || (S_7307.d[33].get() < 3.0)));
        self.f_solids_983(&k_7306, &S_7307, &Q_7311);
        self.f_windows9_984(&k_7306, &S_7307);
        if (S_7307.d[10].get() > 0.02) {
            self.f_stones_997(&k_7306, &S_7307);
        }
        self.f_smoke_991(&k_7306, &S_7307, &Q_7311);
        self.f_bell_985(&k_7306, &S_7307);
        self.f_windbells_986(&k_7306, &S_7307);
        self.f_bridge_987(&k_7306, &S_7307);
        self.f_falls_994(&k_7306, &S_7307);
        self.f_longfall_992(&k_7306, &S_7307);
        self.f_wheel_988(&k_7306, &S_7307);
        self.f_stream_993(&k_7306, &S_7307);
        self.f_hoist_989(&k_7306, &S_7307);
        self.f_stairlamps_990(&k_7306, &S_7307);
        self.f_icicles_996(&k_7306, &S_7307);
        self.f_slide_1001(&k_7306, &S_7307);
        if (k_7306.sun_.get() > 0.03) {
            self.f_lastlight_1012(&k_7306, &S_7307);
        }
        if (k_7306.moon_.get() > 0.03) {
            self.f_rimlight_1017(&self.f_C_1(&Arr::of(vec![200.0, 220.0, 255.0])), (0.5 * k_7306.moon_.get()), true);
        }
        if (k_7306.sun_.get() > 0.03) {
            self.f_rimlight_1017(&self.f_C_1(&Arr::of(vec![255.0, 192.0, 120.0])), (0.45 * k_7306.sun_.get()), true);
        }
        if (lf_7312 > 0.03) {
            self.f_rimlight_1017(&k_7306.gq_.get(), m::min(0.9, (0.85 * lf_7312)), true);
        }
        self.f_eaves_995(&k_7306, &S_7307);
        self.f_lamplight_1018(&k_7306, &S_7307);
        self.f_lap_1011(&k_7306, &S_7307, &Q_7311, (fresh_7309 || (S_7307.d[33].get() < 3.0)));
        self.f_fall_1008(&k_7306, &S_7307, fresh_7309);
    }

    fn f___frame_1028(&self, op_7315: f64, t_7316: f64, dt_7317: f64, tod_7318: Sym, wx_7319: Sym, wind_7320: f64, page_7321: Sym, haze_7322: f64, lights_7323: bool, k_7324: f64, tt_7325: f64, p_7326: f64) {
        let mut o_7327: R<S0> = <R<S0>>::u();
        let mut a_7328: R<S1> = <R<S1>>::u();
        let mut q_7329: R<S2> = <R<S2>>::u();
        let mut q_2_9806: R<S2> = <R<S2>>::u();
        let mut q_4_9808: R<S2> = <R<S2>>::u();
        let mut a_2_9809: R<S1> = <R<S1>>::u();
        let mut a_3_9810: R<S1> = <R<S1>>::u();
        let mut a_4_9811: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_1027();
        }
        if (op_7315 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), cm9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7327 = R::new(S0 { tod_: Cell::new(tod_7318), wx_: Cell::new(wx_7319), wind_: Cell::new(wind_7320), haze_: Cell::new(haze_7322), lights_: Cell::new(lights_7323), future_: Cell::new(wx_7319), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7321) });
        self.g___c_310.t_.set(t_7316);;
        self.g___c_310.dt_.set(dt_7317);;
        if (op_7315 == 1.0) {
            q_7329 = self.f_evCtx_154(&o_7327, &self.g___c_310);;
            a_7328 = R::new(S1 { d_: JC::new(self.g___evd_314.getf(k_7324)), t0_: Cell::new(t_7316), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7325), skip_: Cell::new(false), b_: JC::new(<Arr<[f64; 3]>>::u()) });;
            self.g___c_310.st_.r().ev_.r().act_.set(a_7328.clone());;
            if (a_7328.d_.r().start_.get()).some() {
                self.call1((a_7328.d_.r().start_.get()), &a_7328.clone(), &q_7329.clone(), &self.g___c_310.clone());
            }
            self.g___skip_312.set(a_7328.skip_.get());;
            self.g___dur_313.set(a_7328.dur_.get());;
            if a_7328.skip_.get() {
                self.g___c_310.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7315 == 2.0) {
            a_2_9809 = self.g___c_310.st_.r().ev_.r().act_.get();;
            if a_2_9809.clone().some() {
                a_2_9809.tt_.set(tt_7325);;
                a_2_9809.p_.set(p_7326);;
                if (a_2_9809.d_.r().draw_.get()).some() {
                    q_2_9806 = self.f_evCtx_154(&o_7327, &self.g___c_310);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call2((a_2_9809.d_.r().draw_.get()), &a_2_9809.clone(), &q_2_9806.clone(), &self.g___c_310.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7315 == 3.0) {
            a_3_9810 = self.g___c_310.st_.r().ev_.r().act_.get();;
            if a_3_9810.clone().some() {
                self.g___c_310.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9810.d_.r().end_.get()).some() {
                    q_4_9808 = self.f_evCtx_154(&o_7327, &self.g___c_310);;
                    self.call3((a_3_9810.d_.r().end_.get()), &a_3_9810.clone(), &q_4_9808.clone(), &self.g___c_310.clone());
                }
            }
            return;
        }
        a_4_9811 = self.g___c_310.st_.r().ev_.r().act_.get();;
        if a_4_9811.clone().some() {
            a_4_9811.tt_.set(tt_7325);;
            a_4_9811.p_.set(p_7326);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1025(&self.g___c_310, &o_7327);
        self.f_noClip_19();
    }

    fn f_anon_944(&self) -> Ta<f32> {
        let mut a_6610: Ta<f32> = <Ta<f32>>::u();
        let mut i_6611: i64 = 0;
        a_6610 = Ta::<f32>::new(4096.0);
        i_6611 = 0;;
        'l1: while (i_6611 < 4096) {
            { let t0 = i_6611; let t1 = self.f_hsh_84_0((((i_6611 as f64) * 4.37) + 31.0)); a_6610.set(t0, t1); };
            i_6611 = i_6611 + 1;
        }
        return a_6610.clone();
    }

    fn f_anon_943(&self) {
        self.g_NV_6473.set(self.f_anon_944());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            943 => { self.f_anon_943(); },
            _ => undef_fn(f_),
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135_0(&self, a_1310: i64, b_1311: i64) -> f64 {
        return ((a_1310 as f64) + (self.f_rU_134() * ((b_1311 - a_1310) as f64)));
    }

    fn f_rR_135_1(&self, a_1310: f64, b_1311: f64) -> f64 {
        return (a_1310 + (self.f_rU_134() * (b_1311 - a_1310)));
    }

    fn f_anon_1022(&self, e_7294: &R<S1>) {
        let mut i_7295: i64 = 0;
        e_7294.b_.set(Arr::<[f64; 3]>::of(vec![]));;
        i_7295 = 0;
        'l1: while (i_7295 < 6) {
            let _ = e_7294.b_.get().push([((((i_7295 - 2).abs() * 6) as f64) + self.f_rR_135_0((-1), 1)), ((((i_7295 - 2) as f64) * 2.2) + self.f_rR_135_1((-0.5), 0.5)), self.f_rR_135_0(0, 6)]);
            i_7295 = i_7295 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1022 => { self.f_anon_1022(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_370: i64, y_371: i64, c_372: &Arr<f64>, a_373: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_374: i64 = 0;
        let mut x_2_7362: i64 = 0;
        let mut y_2_7363: i64 = 0;
        let mut c_2_7364: Arr<f64> = <Arr<f64>>::u();
        x_2_7362 = x_370;;
        y_2_7363 = y_371;;
        if (((((x_2_7362 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7362 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7363 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7363 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7364 = self.f_C_1(&c_372);;
        i_374 = (((y_2_7363 * 128) + x_2_7362) * 3);
        if (a_373.is_nan() || (a_373 >= 1.0)) {
            l_g_fb_5.set(i_374, c_2_7364.get(0));;
            l_g_fb_5.set((i_374 + 1), c_2_7364.get(1));;
            l_g_fb_5.set((i_374 + 2), c_2_7364.get(2));;
        } else {
            if (a_373 > 0.0) {
                l_g_fb_5.seti(i_374, (i32f((((l_g_fb_5.geti(i_374) as f64) + ((c_2_7364.get(0) - (l_g_fb_5.geti(i_374) as f64)) * a_373)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_374 + 1), (i32f((((l_g_fb_5.geti((i_374 + 1)) as f64) + ((c_2_7364.get(1) - (l_g_fb_5.geti((i_374 + 1)) as f64)) * a_373)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_374 + 2), (i32f((((l_g_fb_5.geti((i_374 + 2)) as f64) + ((c_2_7364.get(2) - (l_g_fb_5.geti((i_374 + 2)) as f64)) * a_373)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1319: i64, y_1320: i64, col_1321: &Arr<f64>, a_1322: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1322 = a_1322;
        let mut x_2_7759: i64 = 0;
        let mut y_2_7760: i64 = 0;
        x_2_7759 = x_1319;;
        y_2_7760 = y_1320;;
        if ((((x_2_7759 < 0) || (y_2_7760 < 0)) || (x_2_7759 >= 128)) || (y_2_7760 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7760 * 128) + x_2_7759)) != 0) {
            a_1322 = ((if a_1322.is_nan() { 1.0 } else { a_1322 }) * 0.5);;
        }
        self.f_px_20(x_2_7759, y_2_7760, &col_1321, a_1322);
    }

    fn f_er_142(&self, x_1323: i64, y_1324: i64, w_1325: i64, h_1326: i64, col_1327: &Arr<f64>, a_1328: f64) {
        let mut j_1329: i64 = 0;
        let mut i_1330: i64 = 0;
        j_1329 = 0;
        'l1: while (j_1329 < h_1326) {
            i_1330 = 0;
            'l2: while (i_1330 < w_1325) {
                self.f_ep_141((x_1323 + i_1330), (y_1324 + j_1329), &col_1327, a_1328);
                i_1330 = i_1330 + 1;
            }
            j_1329 = j_1329 + 1;
        }
    }

    fn f_anon_1023(&self, e_7296: &R<S1>, q_7297: &R<S2>) {
        e_7296.b_.get().for_each(|b0_: [f64; 3], b1_: i64| { let mut b_7298: [f64; 3] = b0_;         let mut x_7299: i64 = 0;
        let mut y_7300: i64 = 0;
        let mut s_7301: f64 = f64::NAN;
        let mut c_7302: Arr<f64> = <Arr<f64>>::u();
        let mut d_7303: i64 = 0;
        x_7299 = i64f(m::round(((82.0 - (e_7296.p_.get() * 130.0)) + b_7298[0])));
        y_7300 = i64f(m::round(((20.0 + b_7298[1]) - (e_7296.p_.get() * 6.0))));
        s_7301 = m::sin(((e_7296.tt_.get() * 4.0) + b_7298[2]));
        c_7302 = (if q_7297.night_.get() { Arr::of(vec![196.0, 208.0, 248.0]) } else { (if q_7297.dusk_.get() { Arr::of(vec![92.0, 68.0, 112.0]) } else { Arr::of(vec![92.0, 108.0, 156.0]) }) });
        d_7303 = (if (s_7301 > 0.3) { (-1) } else { (if (s_7301 < (-0.3)) { 1 } else { 0 }) });
        if (x_7299 > 78) {
            return;
        }
        self.f_er_142((x_7299 - 1), y_7300, 4, 1, &c_7302, f64::NAN);
        self.f_er_142((x_7299 + 1), (y_7300 + d_7303), 2, 1, &c_7302, f64::NAN);
        self.f_er_142((x_7299 - 3), y_7300, 2, 1, &c_7302, f64::NAN);
 });
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1023 => { self.f_anon_1023(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
