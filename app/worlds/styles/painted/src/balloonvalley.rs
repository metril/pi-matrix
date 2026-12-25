// Converted from the JS world "balloonvalley" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("balloonvalley.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/349ffcc82a.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("goose", 420.0, 16.0).ok(|q| !q.night && (!q.rain && !q.snow)),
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
    b_: Cell<[f64; 5]>,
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
    bv9_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), bv9_: Ld::ld(r) } } }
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
    /// alt av bt bt9 burn br bw blamp ca cap cov ct cw cy cy2 dr el fl9 fp fr fw gA gs gt gw gx hmy hp hsh hx ice inf lash lean let9 lfl li lift lnx lt lx ly my nite on px roll rs rz smk tarp td top up wet wet9 win wn wp wr ws
    d: [Cell<f64>; 61],
    x: Extra<f64>,
    ck_: JC<Arr<Arr<f64>>>,
    dp_: JC<Arr<R<S18>>>,
    fA_: JC<R<S19>>,
    fB_: JC<R<S19>>,
    fN_: JC<R<S19>>,
    gb_: JC<Ta<f64>>,
    I_: JC<Ta<f64>>,
    Io_: JC<Ta<f64>>,
    kb_: JC<Ta<f32>>,
    pt_: JC<Arr<Arr<f64>>>,
    sb_: JC<Ta<f64>>,
    sfr_: JC<R<S20>>,
    sp_: JC<Arr<Arr<f64>>>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), ck_: Ld::ld(r), dp_: Ld::ld(r), fA_: Ld::ld(r), fB_: Ld::ld(r), fN_: Ld::ld(r), gb_: Ld::ld(r), I_: Ld::ld(r), Io_: Ld::ld(r), kb_: Ld::ld(r), pt_: Ld::ld(r), sb_: Ld::ld(r), sfr_: Ld::ld(r), sp_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r) } } }
static K_S8: [Sym; 61] = [Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(150), Sym(184), Sym(151), Sym(141), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(142), Sym(148), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(144), Sym(199), Sym(200), Sym(145), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(146), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(147), Sym(149), Sym(143), Sym(224), Sym(225), Sym(226)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 177 => Some(0), 178 => Some(1), 179 => Some(2), 180 => Some(3), 181 => Some(4), 182 => Some(5), 183 => Some(6), 150 => Some(7), 184 => Some(8), 151 => Some(9), 141 => Some(10), 185 => Some(11), 186 => Some(12), 187 => Some(13), 188 => Some(14), 189 => Some(15), 190 => Some(16), 191 => Some(17), 192 => Some(18), 193 => Some(19), 142 => Some(20), 148 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 198 => Some(26), 144 => Some(27), 199 => Some(28), 200 => Some(29), 145 => Some(30), 201 => Some(31), 202 => Some(32), 203 => Some(33), 204 => Some(34), 205 => Some(35), 206 => Some(36), 207 => Some(37), 208 => Some(38), 209 => Some(39), 210 => Some(40), 211 => Some(41), 212 => Some(42), 213 => Some(43), 214 => Some(44), 215 => Some(45), 216 => Some(46), 217 => Some(47), 218 => Some(48), 146 => Some(49), 219 => Some(50), 220 => Some(51), 221 => Some(52), 222 => Some(53), 223 => Some(54), 147 => Some(55), 149 => Some(56), 143 => Some(57), 224 => Some(58), 225 => Some(59), 226 => Some(60), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S26>>,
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
    k1_: Cell<f64>,
    k2_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    dw_: Cell<f64>,
    wl_: Cell<f64>,
    b1_: Cell<f64>,
    b2_: Cell<f64>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    tc_: JC<NMap<Arr<f64>>>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    sunv_: Cell<f64>,
    moov_: Cell<f64>,
    vd_: Cell<f64>,
    Qq_: JC<Arr<Arr<f64>>>,
    gold_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sq_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    Q_: JC<Arr<R<S13>>>,
    md_: JC<Arr<f64>>,
    BT_: JC<Arr<Arr<Arr<f64>>>>,
    shq_: JC<Arr<f64>>,
    g1_: JC<Arr<f64>>,
    g2_: JC<Arr<f64>>,
    g3_: JC<Arr<f64>>,
    lf1_: JC<Arr<f64>>,
    lf2_: JC<Arr<f64>>,
    bsk_: JC<Arr<f64>>,
    gq_: JC<Arr<f64>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), dw_: Ld::ld(r), wl_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), tc_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sunv_: Ld::ld(r), moov_: Ld::ld(r), vd_: Ld::ld(r), Qq_: Ld::ld(r), gold_: Ld::ld(r), sc_: Ld::ld(r), sq_: Ld::ld(r), wt_: Ld::ld(r), Q_: Ld::ld(r), md_: Ld::ld(r), BT_: Ld::ld(r), shq_: Ld::ld(r), g1_: Ld::ld(r), g2_: Ld::ld(r), g3_: Ld::ld(r), lf1_: Ld::ld(r), lf2_: Ld::ld(r), bsk_: Ld::ld(r), gq_: Ld::ld(r) } } }
pub struct S13 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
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
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(227), Sym(228), Sym(229), Sym(230), Sym(133), Sym(231), Sym(232), Sym(233), Sym(135), Sym(234), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 227 => Some(1), 228 => Some(2), 229 => Some(3), 230 => Some(4), 133 => Some(5), 231 => Some(6), 232 => Some(7), 233 => Some(8), 135 => Some(9), 234 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S19 {
    h_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    L_: JC<Ta<f32>>,
    p_: JC<Ta<f32>>,
    up_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), L_: Ld::ld(r), p_: Ld::ld(r), up_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r) } } }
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
    mask_: Cell<bool>,
    snow_: Cell<f64>,
    sh_: Cell<f64>,
    cloud_: Cell<f64>,
    flut_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { mask_: Ld::ld(r), snow_: Ld::ld(r), sh_: Ld::ld(r), cloud_: Ld::ld(r), flut_: Ld::ld(r) } } }
pub struct S25 {
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
    t1_: JC<Arr<f64>>,
    t2_: JC<Arr<f64>>,
    t3_: JC<Arr<f64>>,
    gl_: JC<Arr<f64>>,
    wm_: JC<Arr<f64>>,
    ft_: JC<Arr<f64>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w1_: Ld::ld(r), w2_: Ld::ld(r), t1_: Ld::ld(r), t2_: Ld::ld(r), t3_: Ld::ld(r), gl_: Ld::ld(r), wm_: Ld::ld(r), ft_: Ld::ld(r) } } }
pub struct S26 {
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S15>,
    g_SKY_KEYS_85: Arr<R<S16>>,
    g_WFLOOR_300: Cell<f64>,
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
    g_IX_6461: R<S17>,
    g_PD_6463: Arr<Arr<Arr<f64>>>,
    g_PU_6464: Arr<Arr<Arr<f64>>>,
    g_PN_6465: Arr<Arr<Arr<f64>>>,
    g_LB0_6468: Arr<Arr<f64>>,
    g_CP_6469: Arr<[f64; 6]>,
    g_NV_6470: Ta<f32>,
    g_HT_6479: NMap<Ta<f32>>,
    g_GT_6482: JC<Ta<u8>>,
    g_GP_6483: JC<Ta<u8>>,
    g_GR_6484: JC<Ta<f32>>,
    g_GS_6485: JC<Ta<f32>>,
    g_GW_6486: JC<Ta<f32>>,
    g_GU_6487: JC<Ta<i16>>,
    g_GX_6488: JC<Ta<f32>>,
    g_SPILL_6494: JC<Arr<[f64; 3]>>,
    g_RCX_6495: Arr<[f64; 3]>,
    g_WL_6502: Ta<f32>,
    g_WB_6503: Ta<f32>,
    g_HS_6510: Arr<[f64; 7]>,
    g_CSK_6519: Arr<f64>,
    g_ASN_6525: Ta<f32>,
    g_WARM_6526: Arr<[f64; 3]>,
    g_BCO_6527: Arr<Arr<f64>>,
    g_SB_6530: Arr<[f64; 5]>,
    g_FLY_6531: Arr<[f64; 4]>,
    g_EX_6532: R<S24>,
    g_RI_6538: R<S24>,
    g_TH_6540: Arr<f64>,
    g_GE_6542: Arr<[f64; 2]>,
    g_RATE_6547: [f64; 6],
    g_VEL_6548: [f64; 6],
    g_LN_6549: [f64; 6],
    g_SUN9_6553: Arr<f64>,
    g_MOO9_6554: Arr<f64>,
    g_SUNV_6555: Arr<f64>,
    g_MOOV_6556: Arr<f64>,
    g_FWS_6557: Arr<f64>,
    g_WIN_6558: Arr<f64>,
    g_GUS_6559: Arr<f64>,
    g_GAP_6560: Arr<f64>,
    g_COV_6561: Arr<f64>,
    g_ICE_6562: Arr<f64>,
    g_SMK_6563: Arr<f64>,
    g_CAP_6564: Arr<f64>,
    g_INF_6565: Arr<f64>,
    g_ALT_6566: Arr<f64>,
    g_ALB_6567: Arr<f64>,
    g_ROL_6568: Arr<f64>,
    g_TRP_6569: Arr<f64>,
    g_MIL_6570: Arr<f64>,
    g_FS_6577: Arr<[f64; 2]>,
    g_RBQ_6579: Arr<[f64; 3]>,
    g_PW_6583: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "balloonvalley";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_NT_4054: Ld::ld(r), g_IX_6461: Ld::ld(r), g_PD_6463: Ld::ld(r), g_PU_6464: Ld::ld(r), g_PN_6465: Ld::ld(r), g_LB0_6468: Ld::ld(r), g_CP_6469: Ld::ld(r), g_NV_6470: Ld::ld(r), g_HT_6479: Ld::ld(r), g_GT_6482: Ld::ld(r), g_GP_6483: Ld::ld(r), g_GR_6484: Ld::ld(r), g_GS_6485: Ld::ld(r), g_GW_6486: Ld::ld(r), g_GU_6487: Ld::ld(r), g_GX_6488: Ld::ld(r), g_SPILL_6494: Ld::ld(r), g_RCX_6495: Ld::ld(r), g_WL_6502: Ld::ld(r), g_WB_6503: Ld::ld(r), g_HS_6510: Ld::ld(r), g_CSK_6519: Ld::ld(r), g_ASN_6525: Ld::ld(r), g_WARM_6526: Ld::ld(r), g_BCO_6527: Ld::ld(r), g_SB_6530: Ld::ld(r), g_FLY_6531: Ld::ld(r), g_EX_6532: Ld::ld(r), g_RI_6538: Ld::ld(r), g_TH_6540: Ld::ld(r), g_GE_6542: Ld::ld(r), g_RATE_6547: Ld::ld(r), g_VEL_6548: Ld::ld(r), g_LN_6549: Ld::ld(r), g_SUN9_6553: Ld::ld(r), g_MOO9_6554: Ld::ld(r), g_SUNV_6555: Ld::ld(r), g_MOOV_6556: Ld::ld(r), g_FWS_6557: Ld::ld(r), g_WIN_6558: Ld::ld(r), g_GUS_6559: Ld::ld(r), g_GAP_6560: Ld::ld(r), g_COV_6561: Ld::ld(r), g_ICE_6562: Ld::ld(r), g_SMK_6563: Ld::ld(r), g_CAP_6564: Ld::ld(r), g_INF_6565: Ld::ld(r), g_ALT_6566: Ld::ld(r), g_ALB_6567: Ld::ld(r), g_ROL_6568: Ld::ld(r), g_TRP_6569: Ld::ld(r), g_MIL_6570: Ld::ld(r), g_FS_6577: Ld::ld(r), g_RBQ_6579: Ld::ld(r), g_PW_6583: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1017(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8517: i64 = 0;
        let mut k_3_8518: i64 = 0;
        let mut k_4_8519: i64 = 0;
        let mut i_2_8520: i64 = 0;
        let mut i_3_8521: i64 = 0;
        let mut i_4_8522: i64 = 0;
        let mut p_2_8527: i64 = 0;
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
        i_2_8520 = 0;;
        'l2: while (i_2_8520 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8520 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8520 = i_2_8520 + 1;
        }
        i_3_8521 = 0;;
        'l3: while (i_3_8521 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8521 = i_3_8521 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8522 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8522 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8522 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8522; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8522, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8522, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8517 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8522; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8517) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8518 = (H_3761.geti(i_4_8522) - p_3765);;
                    k_4_8519 = (if (k_3_8518 < (-1)) { 0 } else { (if (k_3_8518 < 0) { 1 } else { (if (k_3_8518 == 0) { 2 } else { (if (k_3_8518 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8527 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8522; let t6 = self.f_sym_594((4096 + (((p_2_8527 * 5) + k_4_8519) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7371: Arr<f64> = <Arr<f64>>::u();
        c_2_7371 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7371.get(0));
        g_341 = self.f_lin_9(c_2_7371.get(1));
        b_342 = self.f_lin_9(c_2_7371.get(2));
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
        let mut l_2_7372: f64 = f64::NAN;
        let mut m_2_7373: f64 = f64::NAN;
        let mut s_2_7374: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7372 = ((l_347 * l_347) * l_347);;
        m_2_7373 = ((m_348 * m_348) * m_348);;
        s_2_7374 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7372) - (3.3077115913 * m_2_7373)) + (0.2309699292 * s_2_7374))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7372) + (2.6097574011 * m_2_7373)) - (0.3413193965 * s_2_7374))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7372) - (0.7034186147 * m_2_7373)) + (1.707614701 * s_2_7374))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S16>> = <Arr<R<S16>>>::u();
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
        let mut T_816: R<S14> = <R<S14>>::u();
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), dw_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), tc_: JC::new(<NMap<Arr<f64>>>::u()), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), sunv_: Cell::new(f64::NAN), moov_: Cell::new(f64::NAN), vd_: Cell::new(f64::NAN), Qq_: JC::new(<Arr<Arr<f64>>>::u()), gold_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sq_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), Q_: JC::new(<Arr<R<S13>>>::u()), md_: JC::new(<Arr<f64>>::u()), BT_: JC::new(<Arr<Arr<Arr<f64>>>>::u()), shq_: JC::new(<Arr<f64>>::u()), g1_: JC::new(<Arr<f64>>::u()), g2_: JC::new(<Arr<f64>>::u()), g3_: JC::new(<Arr<f64>>::u()), lf1_: JC::new(<Arr<f64>>::u()), lf2_: JC::new(<Arr<f64>>::u()), bsk_: JC::new(<Arr<f64>>::u()), gq_: JC::new(<Arr<f64>>::u()) }) };
    }

    fn f_figures_997(&self, k_7193: &R<S12>) {
        k_7193.fl_.set(0.5);;
        k_7193.k1_.set(0.5);;
        k_7193.k2_.set(0.5);;
        k_7193.nW_.set(0.5);;
        k_7193.uW_.set(0.5);;
        k_7193.dw_.set(0.5);;
        k_7193.wl_.set(0.0);;
        k_7193.b1_.set(0.5);;
        k_7193.b2_.set(0.5);;
        k_7193.A1_.set(<Arr<f64>>::u());;
        k_7193.A2_.set(<Arr<f64>>::u());;
        k_7193.tc_.set(<NMap<Arr<f64>>>::u());;
        k_7193.lx_.set(0.5);;
        k_7193.ly_.set(0.5);;
        k_7193.sunv_.set(0.5);;
        k_7193.moov_.set(0.5);;
        k_7193.vd_.set(0.5);;
        k_7193.Qq_.set(<Arr<Arr<f64>>>::u());;
        k_7193.gold_.set(<Arr<f64>>::u());;
        k_7193.sc_.set(<Arr<f64>>::u());;
        k_7193.sq_.set(<Arr<f64>>::u());;
        k_7193.wt_.set(<Arr<f64>>::u());;
        k_7193.Q_.set(<Arr<R<S13>>>::u());;
        k_7193.md_.set(<Arr<f64>>::u());;
        k_7193.BT_.set(<Arr<Arr<Arr<f64>>>>::u());;
        k_7193.shq_.set(<Arr<f64>>::u());;
        k_7193.g1_.set(<Arr<f64>>::u());;
        k_7193.g2_.set(<Arr<f64>>::u());;
        k_7193.g3_.set(<Arr<f64>>::u());;
        k_7193.lf1_.set(<Arr<f64>>::u());;
        k_7193.lf2_.set(<Arr<f64>>::u());;
        k_7193.bsk_.set(<Arr<f64>>::u());;
        k_7193.gq_.set(<Arr<f64>>::u());;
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

    fn f_lslope_956(&self, x_6725: i64) -> f64 {
        return ((28.5 + (1.2 * m::sin((((x_6725 as f64) * 0.16) + 1.0)))) + (17.0 * m::pow(((0.max((x_6725 - 6)) as f64) / 52.0), 1.7)));
    }

    fn f_rslope_957(&self, x_6726: i64) -> f64 {
        return (if (x_6726 > 108) { (32.5 + (((x_6726 - 108) as f64) * 0.02)) } else { (32.5 + (15.0 * m::pow((((108 - x_6726) as f64) / 28.0), 1.25))) });
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_windex_958(&self, x_6727: i64, y_6728: i64) -> i64 {
        return self.f_clamp_2_1((i32f((((x_6727 as f64) - (((y_6728 - 34) as f64) * 1.1)) + 50.0)) | i32i(0)), 0, (330 - 1));
    }

    fn f_n2_944_0(&self, x_6590: f64, y_6591: f64) -> f64 {
        let l_g_NV_6470 = self.g_NV_6470.sl();
        let mut i_6592: i64 = 0;
        let mut j_6593: i64 = 0;
        let mut f_6594: f64 = f64::NAN;
        let mut g_6595: f64 = f64::NAN;
        let mut a_6596: i64 = 0;
        let mut b_6597: i64 = 0;
        let mut c_6598: i64 = 0;
        let mut d_6599: i64 = 0;
        let mut p_6600: f64 = f64::NAN;
        let mut q_6601: f64 = f64::NAN;
        let mut f_2_9477: f64 = f64::NAN;
        let mut g_2_9478: f64 = f64::NAN;
        i_6592 = i64f(m::floor(x_6590));
        j_6593 = i64f(m::floor(y_6591));
        f_6594 = (x_6590 - (i_6592 as f64));
        g_6595 = (y_6591 - (j_6593 as f64));
        f_2_9477 = ((f_6594 * f_6594) * (3.0 - (2.0 * f_6594)));;
        g_2_9478 = ((g_6595 * g_6595) * (3.0 - (2.0 * g_6595)));;
        a_6596 = i32i(i32i((i32i(j_6593) & i32i(31))) << (5 & 31));
        b_6597 = i32i(i32i((i32i((j_6593 + 1)) & i32i(31))) << (5 & 31));
        c_6598 = (i32i(i_6592) & i32i(31));
        d_6599 = (i32i((i_6592 + 1)) & i32i(31));
        p_6600 = l_g_NV_6470.get((a_6596 + c_6598));
        q_6601 = l_g_NV_6470.get((b_6597 + c_6598));
        p_6600 = (p_6600 + ((l_g_NV_6470.get((a_6596 + d_6599)) - p_6600) * f_2_9477));;
        q_6601 = (q_6601 + ((l_g_NV_6470.get((b_6597 + d_6599)) - q_6601) * f_2_9477));;
        return (p_6600 + ((q_6601 - p_6600) * g_2_9478));
    }

    fn f_rv_955(&self, y_6719: f64, n_6720: i64) -> f64 {
        let mut i_6721: i64 = 0;
        let mut a_6722: [f64; 3] = <[f64; 3]>::u();
        let mut b_6723: [f64; 3] = <[f64; 3]>::u();
        let mut t_6724: f64 = f64::NAN;
        i_6721 = 0;
        'l1: while ((i_6721 < 6) && (y_6719 > self.g_RCX_6495.at((i_6721 + 1))[0])) {
            i_6721 = i_6721 + 1;
        }
        a_6722 = self.g_RCX_6495.get(i_6721);;
        b_6723 = self.g_RCX_6495.get((i_6721 + 1));;
        t_6724 = self.f_clamp_2_0(((y_6719 - a_6722[0]) / (b_6723[0] - a_6722[0])), 0, 1);;
        if (n_6720 == 1) {
            t_6724 = ((((t_6724 * t_6724) * (3.0 - (2.0 * t_6724))) * 0.5) + (t_6724 * 0.5));;
        }
        return (vg(&a_6722, n_6720) + ((vg(&b_6723, n_6720) - vg(&a_6722, n_6720)) * t_6724));
    }

    fn f_terrace_959(&self, i_6729: i64, x_6730: i64, y_6731: i64, b_6732: f64) {
        let mut z_6733: f64 = f64::NAN;
        let mut n_6734: f64 = f64::NAN;
        let mut m_6735: i64 = 0;
        let mut f_6736: f64 = f64::NAN;
        let mut u_6737: f64 = f64::NAN;
        z_6733 = ((y_6731 as f64) - (0.5 * (b_6732 - 28.0)));
        n_6734 = (m::log(((z_6733 + 13.0) / 40.0)) / 0.079);
        m_6735 = i64f(m::floor(n_6734));
        f_6736 = (n_6734 - (m_6735 as f64));
        u_6737 = m::sin((((x_6730 as f64) * (2.3 - m::min(1.2, (((y_6731 - 28) as f64) * 0.036)))) + ((m_6735 as f64) * 2.1)));
        self.g_GP_6483.r().seti(i_6729, (if (f_6736 < 0.26) { (if (u_6737 > 0.1) { 0 } else { 1 }) } else { (if (f_6736 < 0.5) { (if ((u_6737 < (-0.55)) && (y_6731 < 48)) { 2 } else { 1 }) } else { (if (f_6736 < 0.68) { 2 } else { (if (f_6736 < 0.86) { 3 } else { 4 }) }) }) }));;
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7517: f64 = f64::NAN;
        n_2_7517 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7517 - (i64f(m::floor(n_2_7517)) as f64));
    }

    fn f_lerp_3_0(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_lerp_3_1(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_place_960(&self) {
        let mut x_6738: i64 = 0;
        let mut y_6739: i64 = 0;
        let mut i_6740: i64 = 0;
        let mut h1_6741: i64 = 0;
        let mut h2_6742: i64 = 0;
        let mut l_6743: f64 = f64::NAN;
        let mut r_6744: f64 = f64::NAN;
        let mut c_6745: f64 = f64::NAN;
        let mut w_6746: f64 = f64::NAN;
        let mut t_6747: i64 = 0;
        let mut d_6748: i64 = 0;
        let mut x_2_9535: f64 = f64::NAN;
        let mut y_3_9541: f64 = f64::NAN;
        let mut y_4_9542: i64 = 0;
        let mut i_3_9544: i64 = 0;
        let mut i_4_9545: f64 = f64::NAN;
        let mut c_3_9547: i64 = 0;
        let mut t_2_9549: f64 = f64::NAN;
        let mut t_4_9551: f64 = f64::NAN;
        let mut d_3_9553: i64 = 0;
        if self.g_GT_6482.get().some() {
            return;
        }
        self.g_GT_6482.set(Ta::<u8>::new(8192.0));;
        self.g_GP_6483.set(Ta::<u8>::new(8192.0));;
        self.g_GR_6484.set(Ta::<f32>::new(8192.0));;
        self.g_GS_6485.set(Ta::<f32>::new(8192.0));;
        self.g_GW_6486.set(Ta::<f32>::new(8192.0));;
        self.g_GX_6488.set(Ta::<f32>::new(8192.0));;
        self.g_GU_6487.set(Ta::<i16>::new(8192.0));;
        self.g_SPILL_6494.set(Arr::<[f64; 3]>::of(vec![]));;
        x_6738 = 0;;
        'l1: while (x_6738 < 128) {
            h1_6741 = i64f(m::round(((((31.5 - (5.4 * m::exp((-(m::sq((((x_6738 - 74) as f64) / 15.0))))))) - (3.0 * m::exp((-(m::sq((((x_6738 - 98) as f64) / 10.0))))))) - (6.0 * m::exp((-(m::sq((((x_6738 - 26) as f64) / 14.0))))))) - (self.f_N1_667((((x_6738 as f64) * 0.02) + 7.0)) * 1.6))));;
            h2_6742 = i64f(m::round((((35.6 - (3.6 * m::exp((-(m::sq((((x_6738 - 88) as f64) / 13.0))))))) - (2.6 * m::exp((-(m::sq((((x_6738 - 38) as f64) / 11.0))))))) - (self.f_N1_667((((x_6738 as f64) * 0.03) + 21.0)) * 1.2))));;
            l_6743 = self.f_lslope_956(x_6738);;
            r_6744 = self.f_rslope_957(x_6738);;
            y_6739 = (h1_6741.min(h2_6742).min(i64f(m::round(l_6743)))).min(i64f(m::round(r_6744)));;
            'l2: while (y_6739 < 64) {
                'c2: {
                    i_6740 = ((y_6739 * 128) + x_6738);;
                    { let t0 = self.g_GU_6487.get(); let t1 = i_6740; let t2 = self.f_windex_958(x_6738, y_6739); t0.seti(t1, t2); };
                    { let t3 = self.g_GS_6485.get(); let t4 = i_6740; let t5 = ((self.f_n2_944_0(((x_6738 as f64) * 0.11), ((y_6739 as f64) * 0.27)) * 0.6) + (self.f_n2_944_0((((x_6738 as f64) * 0.33) + 9.0), ((y_6739 as f64) * 0.6)) * 0.3)); t3.set(t4, t5); };
                    { let t6 = self.g_GW_6486.get(); let t7 = i_6740; let t8 = self.f_n2_944_0((((x_6738 as f64) * 0.09) + 4.0), (((y_6739 as f64) * 0.3) + 8.0)); t6.set(t7, t8); };
                    c_6745 = self.f_rv_955(((y_6739 as f64) + 0.5), 1);;
                    w_6746 = self.f_rv_955(((y_6739 as f64) + 0.5), 2);;
                    self.g_GR_6484.r().set(i_6740, (if (y_6739 > 36) { (m::abs((((x_6738 as f64) + 0.5) - c_6745)) - w_6746) } else { 99.0 }));;
                    if (((y_6739 as f64) >= l_6743) && ((x_6738 as f64) < ((c_6745 - w_6746) - 1.5))) {
                        self.g_GT_6482.r().seti(i_6740, 3);;
                        self.f_terrace_959(i_6740, x_6738, y_6739, l_6743);
                        break 'c2;
                    }
                    if ((((y_6739 as f64) >= r_6744) && ((y_6739 as f64) < (52.0 + (((x_6738 - 90) as f64) * 0.05)))) && (((y_6739 as f64) < 47.5) || (x_6738 > 86))) {
                        self.g_GT_6482.r().seti(i_6740, 4);;
                        self.f_terrace_959(i_6740, x_6738, y_6739, r_6744);
                        break 'c2;
                    }
                    if (y_6739 < 37) {
                        if (y_6739 >= h2_6742) {
                            self.g_GT_6482.r().seti(i_6740, 2);;
                        } else {
                            if (y_6739 >= h1_6741) {
                                self.g_GT_6482.r().seti(i_6740, 1);;
                            }
                        }
                        break 'c2;
                    }
                    self.g_GT_6482.r().seti(i_6740, 5);;
                    { let t9 = self.g_GX_6488.get(); let t10 = i_6740; let t11 = self.f_n2_944_0((((x_6738 as f64) * 0.06) + ((y_6739 as f64) * 0.09)), (((y_6739 as f64) * 0.55) + 3.0)); t9.set(t10, t11); };
                    if ((y_6739 < 46) && (x_6738 < 100)) {
                        t_6747 = i64f(m::floor((((((x_6738 - 60) as f64) / ((y_6739 - 24) as f64)) * 1.5) + 40.0)));;
                        d_6748 = (if (y_6739 > 41) { 1 } else { 0 });;
                        t_2_9549 = self.f_hsh_84_0((((t_6747 as f64) * 3.1) + ((d_6748 * 7) as f64)));;
                        self.g_GT_6482.r().seti(i_6740, (if (t_2_9549 < 0.34) { 7 } else { (if (t_2_9549 < 0.55) { 8 } else { 5 }) }));;
                        if (((y_6739 == 41) && ((x_6738 % 7) != 3)) || ((y_6739 == 37) && ((x_6738 % 5) != 2))) {
                            self.g_GT_6482.r().seti(i_6740, 9);;
                        }
                    }
                }
                y_6739 = y_6739 + 1;
            }
            x_6738 = x_6738 + 1;
        }
        t_4_9551 = 0.0;;
        'l3: while (t_4_9551 <= 1.0) {
            x_2_9535 = self.f_lerp_3_1(self.f_lerp_3_0(98, 84, t_4_9551), self.f_lerp_3_0(84, 71, t_4_9551), t_4_9551);;
            y_3_9541 = self.f_lerp_3_1(self.f_lerp_3_0(57, 52, t_4_9551), self.f_lerp_3_2(52, 43.6, t_4_9551), t_4_9551);;
            d_3_9553 = (if (t_4_9551 < 0.5) { 2 } else { 1 });;
            c_3_9547 = 0;;
            'l4: while (c_3_9547 < d_3_9553) {
                i_3_9544 = ((i64f(m::round((y_3_9541 + (c_3_9547 as f64)))) * 128) + i64f(m::round(x_2_9535)));;
                self.g_GT_6482.r().seti(i_3_9544, 6);;
                c_3_9547 = c_3_9547 + 1;
            }
            t_4_9551 = (t_4_9551 + 0.004);;
        }
        Arr::of([22.0, 37.0, 90.0, 101.0, 122.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut X_6749: f64 = b0_; let mut n_6750: i64 = b1_;         y_4_9542 = 32;;
        'l5: while (y_4_9542 < 56) {
            i_4_9545 = (((y_4_9542 * 128) as f64) + X_6749);;
            if (((self.g_GT_6482.r().getif(i_4_9545) == 3) || (self.g_GT_6482.r().getif(i_4_9545) == 4)) && (self.g_GP_6483.r().getif(i_4_9545) > 2)) {
                let _ = self.g_SPILL_6494.r().push([X_6749, (y_4_9542 as f64), (n_6750 as f64)]);
            }
            y_4_9542 = y_4_9542 + 1;
        }
 });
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

    fn f_make_595(&self, c_3777: &R<S21>) -> R<S20> {
        let mut f_3778: R<S20> = <R<S20>>::u();
        f_3778 = R::new(S20 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(138)) { 1.0 } else { (if (c_3777.size_.get() == Sym(139)) { 0.66 } else { (if (c_3777.size_.get() == Sym(140)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_begin_1010(&self, c_7299: &R<S9>, k_7300: &R<S12>, on_7301: f64) -> R<S8> {
        let mut S_7302: R<S8> = <R<S8>>::u();
        S_7302 = { let t0: f64 = 1e-9; let t1: f64 = 1e-9; let t2: f64 = (-1.01); let t3: f64 = 0.3; let t4: f64 = 1e-9; let t5: f64 = (if (on_7301 == 6.0) { 4.01 } else { 19.01 }); let t6: f64 = 1e-9; let t7: f64 = 1e-9; let t8: f64 = 99.5; let t9: f64 = (self.g_CAP_6564.getf(on_7301) + 1e-9); let t10: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t11: f64 = (self.g_COV_6561.getf(on_7301) + 1e-9); let t12: f64 = 99.5; let t13: f64 = 8.5; let t14: f64 = 0.0; let t15: f64 = 0.5; let t16: Arr<R<S18>> = <Arr<R<S18>>>::u(); let t17: f64 = 1e-9; let t18: f64 = (k_7300.el_.get() + 1e-9); let t19: R<S19> = <R<S19>>::u(); let t20: R<S19> = <R<S19>>::u(); let t21: R<S19> = <R<S19>>::u(); let t22: f64 = 1e-9; let t23: f64 = 0.21; let t24: f64 = 0.0; let t25: f64 = (self.g_FWS_6557.getf(on_7301) + 1e-9); let t26: f64 = (self.g_GUS_6559.getf(on_7301) + 1e-9); let t27: Ta<f64> = Ta::<f64>::new(6.0); let t28: f64 = 28.01; let t29: f64 = (32.01 + ((on_7301 * 7.0) % 15.0)); let t30: f64 = 1.5; let t31: f64 = 300.5; let t32: f64 = 48.5; let t33: f64 = (if (on_7301 == 7.0) { 0.6 } else { 1e-9 }); let t34: f64 = 1e-9; let t35: f64 = 80.01; let t36: Ta<f64> = Ta::<f64>::new(6.0); let t37: Ta<f64> = Ta::<f64>::new(6.0); let t38: f64 = (self.g_ICE_6562.getf(on_7301) + 1e-9); let t39: f64 = 0.5; let t40: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); let t41: f64 = 1e-9; let t42: f64 = 1e-9; let t43: f64 = 1e-9; let t44: f64 = 1e-9; let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: f64 = 2.6; let t48: f64 = 1e-9; let t49: f64 = 59.5; let t50: f64 = 12.5; let t51: f64 = 8.01; let t52: f64 = 1e-9; let t53: f64 = on_7301; let t54: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t55: f64 = 52.5; let t56: f64 = 1e-9; let t57: f64 = 1e-9; let t58: f64 = 52.01; let t59: Ta<f64> = Ta::<f64>::new(4.0); let t60: R<S20> = <R<S20>>::u(); let t61: f64 = self.g_SMK_6563.getf(on_7301); let t62: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t63: f64 = 1e-9; let t64: f64 = 0.0; let t65: f64 = 20.5; let t66: f64 = 0.01; let t67: Ta<f64> = Ta::<f64>::new(12.0); let t68: Ta<f64> = Ta::<f64>::new(12.0); let t69: f64 = 1e-9; let t70: f64 = (if (((on_7301 == 5.0) || (on_7301 == 6.0)) || (on_7301 == 11.0)) { 1.0 } else { 1e-9 }); let t71: f64 = 1e-9; let t72: f64 = (self.g_WIN_6558.getf(on_7301) + 1e-9); let t73: f64 = 0.01; let t74: f64 = 0.2; let t75: f64 = (self.g_MIL_6570.getf(on_7301) + 1e-9); R::new(S8 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t17), Cell::new(t18), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t38), Cell::new(t39), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(t53), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t58), Cell::new(t61), Cell::new(t63), Cell::new(t64), Cell::new(t65), Cell::new(t66), Cell::new(t69), Cell::new(t70), Cell::new(t71), Cell::new(t72), Cell::new(t73), Cell::new(t74), Cell::new(t75)], x: Default::default(), ck_: JC::new(t10), dp_: JC::new(t16), fA_: JC::new(t19), fB_: JC::new(t20), fN_: JC::new(t21), gb_: JC::new(t27), I_: JC::new(t36), Io_: JC::new(t37), kb_: JC::new(t40), pt_: JC::new(t54), sb_: JC::new(t59), sfr_: JC::new(t60), sp_: JC::new(t62), v_: JC::new(t67), w_: JC::new(t68) }) };
        c_7299.st_.r().bv9_.set(S_7302.clone());;
        { let t79 = S_7302.w_.get(); let t80 = on_7301; let t81 = { let t76 = S_7302.v_.get(); let t77 = on_7301; let t78 = 1; t76.setif(t77, t78); t78 }; t79.setif(t80, t81); };
        S_7302.d[51].set(((if (k_7300.el_.get() > 0.36) { 0 } else { (if (k_7300.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64));;
        if (S_7302.d[51].get() == 2.0) {
            S_7302.d[23].set(40.01);;
        }
        {  let t82 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(137)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(((37 + 1) as f64)), top_: Cell::new(1.0), base_: Cell::new(24.0), ground_: Cell::new(33.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([34.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); S_7302.sfr_.set(t82); };
        return S_7302.clone();
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_go9_999_0(&self, S_7201: &R<S8>, k_7202: &R<S12>, n_7203: Sym, to_7204: f64, r_7205: f64, d_7206: f64) {
        if (S_7201.d[11].get() > d_7206) {
            { let t0 = n_7203; let t1 = S_7201.dg(t0); let t2 = (t1 + self.f_clamp_2_2((to_7204 - S_7201.dg(n_7203)), ((-r_7205) * k_7202.dt_.get()), (r_7205 * k_7202.dt_.get()))); S_7201.ds(t0, t2);  };
        }
    }

    fn f_go9_999_1(&self, S_7201: &R<S8>, k_7202: &R<S12>, n_7203: Sym, to_7204: f64, r_7205: f64, d_7206: i64) {
        if (S_7201.d[11].get() > (d_7206 as f64)) {
            { let t0 = n_7203; let t1 = S_7201.dg(t0); let t2 = (t1 + self.f_clamp_2_2((to_7204 - S_7201.dg(n_7203)), ((-r_7205) * k_7202.dt_.get()), (r_7205 * k_7202.dt_.get()))); S_7201.ds(t0, t2);  };
        }
    }

    fn f_go9_999_2(&self, S_7201: &R<S8>, k_7202: &R<S12>, n_7203: Sym, to_7204: i64, r_7205: f64, d_7206: i64) {
        if (S_7201.d[11].get() > (d_7206 as f64)) {
            { let t0 = n_7203; let t1 = S_7201.dg(t0); let t2 = (t1 + self.f_clamp_2_2(((to_7204 as f64) - S_7201.dg(n_7203)), ((-r_7205) * k_7202.dt_.get()), (r_7205 * k_7202.dt_.get()))); S_7201.ds(t0, t2);  };
        }
    }

    fn f_clock_1001(&self, k_7221: &R<S12>, S_7222: &R<S8>, on_7223: f64, fresh_7224: bool) {
        let mut t_7225: f64 = f64::NAN;
        let mut i_7226: i64 = 0;
        let mut v_7227: f64 = f64::NAN;
        let mut td_7228: i64 = 0;
        let mut need_7229: bool = false;
        let mut e_7230: f64 = f64::NAN;
        let mut w_7231: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9762: i64 = 0;
        let mut v_2_9763: f64 = f64::NAN;
        let mut v_3_9764: bool = false;
        let mut v_4_9765: f64 = f64::NAN;
        t_7225 = k_7221.t_.get();
        e_7230 = (1.0 - m::exp(((-k_7221.dt_.get()) * 0.5)));
        w_7231 = S_7222.w_.get();
        i_7226 = 0;;
        'l1: while (i_7226 < 12) {
            { let t0 = S_7222.v_.get(); let t1 = i_7226; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7226 as f64) == on_7223) { 1 } else { 0 }) as f64) - S_7222.v_.r().get(i_7226)) * e_7230)); t0.set(t1, t3);  };
            { let t4 = i_7226; let t5 = w_7231.get(t4); let t6 = (t5 + ((S_7222.v_.r().get(i_7226) - w_7231.get(i_7226)) * e_7230)); w_7231.set(t4, t6);  };
            i_7226 = i_7226 + 1;
        }
        {  let t7 = S_7222.d[16].get(); let t8 = (t7 + ((k_7221.el_.get() - S_7222.d[16].get()) * (1.0 - m::exp(((-k_7221.dt_.get()) * 0.35))))); S_7222.d[16].set(t8);  };
        k_7221.el_.set(S_7222.d[16].get());;
        td_7228 = (if (k_7221.el_.get() > (if (S_7222.d[51].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7221.el_.get() > (if (S_7222.d[51].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7228 as f64) != S_7222.d[51].get()) {
            S_7222.d[51].set((td_7228 as f64));;
            S_7222.d[8].set(0.0);;
        }
        {  let t9 = self.f_clamp_2_0(((k_7221.el_.get() - 0.12) / 0.5), 0, 1); k_7221.dw_.set(t9); };
        if (k_7221.dw_.get() > 0.996) {
            k_7221.dw_.set(1.0);;
        }
        if (k_7221.dw_.get() < 0.004) {
            k_7221.dw_.set(0.0);;
        }
        {  let t10 = (if (k_7221.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7221.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7221.nW_.set(t10); };
        if (k_7221.nW_.get() > 0.996) {
            k_7221.nW_.set(1.0);;
        }
        k_7221.uW_.set(((1.0 - k_7221.dw_.get()) - k_7221.nW_.get()));;
        S_7222.d[43].set((k_7221.nW_.get() + (k_7221.uW_.get() * 0.55)));;
        k_7221.lx_.set(((((-0.72) * k_7221.dw_.get()) - (0.9 * k_7221.uW_.get())) - (0.7 * k_7221.nW_.get())));;
        k_7221.ly_.set(((((-0.7) * k_7221.dw_.get()) + (0.25 * k_7221.uW_.get())) - (0.3 * k_7221.nW_.get())));;
        {  let t11 = S_7222.d[53].get(); let t12 = (t11 + (k_7221.dt_.get() * ((0.03 + (w_7231.get(2) * 0.05)) + (w_7231.get(11) * 0.06)))); S_7222.d[53].set(t12);  };
        self.f_go9_999_0(&S_7222, &k_7221, Sym(141), self.g_COV_6561.getf(on_7223), 0.075, (if ((on_7223 > 7.0) && (on_7223 < 10.0)) { 6.0 } else { 2.5 }));
        self.f_go9_999_0(&S_7222, &k_7221, Sym(142), self.g_FWS_6557.getf(on_7223), 0.075, (if (self.g_FWS_6557.getf(on_7223) > 0.2) { 4.5 } else { 3.0 }));
        self.f_go9_999_1(&S_7222, &k_7221, Sym(143), self.g_WIN_6558.getf(on_7223), 0.16, 0);
        self.f_go9_999_1(&S_7222, &k_7221, Sym(144), (if (on_7223 == 7.0) { 0.6 } else { 0.0 }), (if (on_7223 == 7.0) { 0.05 } else { 0.09 }), (if (on_7223 == 7.0) { 4 } else { 2 }));
        self.f_go9_999_1(&S_7222, &k_7221, Sym(145), self.g_ICE_6562.getf(on_7223), 0.09, 5);
        self.f_go9_999_1(&S_7222, &k_7221, Sym(146), self.g_SMK_6563.getf(on_7223), 0.1, 1);
        self.f_go9_999_2(&S_7222, &k_7221, Sym(147), (if (((on_7223 == 5.0) || (on_7223 == 6.0)) || (on_7223 == 11.0)) { 1 } else { 0 }), 0.09, 3);
        v_7227 = (0.72 + (0.4 * m::sin((t_7225 * 0.55))));;
        {  let t13 = S_7222.d[58].get(); let t14 = (t13 + (k_7221.dt_.get() * (0.55 + (S_7222.d[57].get() * 1.6)))); S_7222.d[58].set(t14);  };
        {  let t15 = S_7222.d[25].get(); let t16 = (t15 + (k_7221.dt_.get() * (34.0 + (30.0 * S_7222.d[57].get())))); S_7222.d[25].set(t16);  };
        if (S_7222.d[25].get() > 420.0) {
            {  let t17 = S_7222.d[24].get(); let t18 = (t17 - k_7221.dt_.get()); S_7222.d[24].set(t18);  };
            if (S_7222.d[24].get() < 0.0) {
                S_7222.d[25].set(-30.0);;
                S_7222.d[24].set((self.g_GAP_6560.getf(on_7223) - 5.0));;
            }
        }
        self.f_go9_999_1(&S_7222, &k_7221, Sym(148), self.g_GUS_6559.getf(on_7223), 0.3, 0);
        {  let t19 = S_7222.d[60].get(); let t20 = (t19 + self.f_clamp_2_2(((self.g_MIL_6570.getf(on_7223) * (1.0 + (0.12 * m::sin((t_7225 * 0.4))))) - S_7222.d[60].get()), ((-k_7221.dt_.get()) * 0.3), (k_7221.dt_.get() * 0.35))); S_7222.d[60].set(t20);  };
        if (S_7222.d[60].get() < 0.004) {
            S_7222.d[60].set(0.0);;
        }
        {  let t21 = S_7222.d[59].get(); let t22 = (t21 + m::min(0.15, (k_7221.dt_.get() * m::min(2.85, S_7222.d[60].get())))); S_7222.d[59].set(t22);  };
        if (S_7222.d[59].get() > 6.283185307179586) {
            {  let t23 = S_7222.d[59].get(); let t24 = (t23 - 6.283185307179586); S_7222.d[59].set(t24);  };
        }
        {  let t25 = S_7222.d[17].get(); let t26 = (t25 + (k_7221.dt_.get() * (0.9 + (S_7222.d[20].get() * 2.6)))); S_7222.d[17].set(t26);  };
        {  let t27 = S_7222.d[45].get(); let t28 = (t27 + (k_7221.dt_.get() * 7.0)); S_7222.d[45].set(t28);  };
        if (S_7222.d[45].get() > 118.0) {
            {  let t29 = S_7222.d[45].get(); let t30 = (t29 - 104.0); S_7222.d[45].set(t30);  };
        }
        {  let t31 = S_7222.d[15].get(); let t32 = (t31 + (k_7221.dt_.get() * 0.3)); S_7222.d[15].set(t32);  };
        if (S_7222.d[15].get() > 1650.0) {
            {  let t33 = S_7222.d[15].get(); let t34 = (t33 - 1650.0); S_7222.d[15].set(t34);  };
        }
        i_2_9762 = 0;;
        'l2: while (i_2_9762 < 4) {
            v_2_9763 = vg(&self.g_FLY_6531.atf(on_7223), i_2_9762);;
            if fresh_7224 {
                S_7222.sb_.r().set(i_2_9762, v_2_9763);;
            } else {
                if (S_7222.d[11].get() > ((i_2_9762 as f64) * 1.1)) {
                    { let t35 = S_7222.sb_.get(); let t36 = i_2_9762; let t37 = self.f_clamp_2_0((S_7222.sb_.r().get(i_2_9762) + ((if tr(v_2_9763) { k_7221.dt_.get() } else { (-k_7221.dt_.get()) }) / 11.0)), 0, 1); t35.set(t36, t37); };
                }
            }
            i_2_9762 = i_2_9762 + 1;
        }
        {  let t38 = S_7222.d[48].get(); let t39 = (t38 + (k_7221.dt_.get() * (if (((on_7223 < 2.0) || (on_7223 == 3.0)) || (S_7222.d[48].get() > 30.0)) { 1.0 } else { 1.8 }))); S_7222.d[48].set(t39);  };
        if (S_7222.d[48].get() > 78.0) {
            v_3_9764 = (((self.g_SB_6530.at(2)[0] + S_7222.d[15].get()) % 75.0) < 37.0);;
            S_7222.d[48].set(((if v_3_9764 { 74 } else { (if ((on_7223 < 2.0) || (on_7223 == 3.0)) { 0 } else { 60 }) }) as f64));;
        }
        {  let t40 = S_7222.d[23].get(); let t41 = (t40 + k_7221.dt_.get()); S_7222.d[23].set(t41);  };
        if (S_7222.d[23].get() > 47.0) {
            S_7222.d[23].set(((if ((S_7222.d[51].get() < 2.0) && (((on_7223 < 2.0) || (on_7223 == 3.0)) || (on_7223 == 9.0))) { 0 } else { 38 }) as f64));;
        }
        {  let t42 = S_7222.d[5].get(); let t43 = (t42 + k_7221.dt_.get()); S_7222.d[5].set(t43);  };
        if (S_7222.d[5].get() > 21.0) {
            S_7222.d[5].set(((if ((on_7223 == 6.0) && (S_7222.d[20].get() > 0.7)) { 0 } else { 19 }) as f64));;
        }
        need_7229 = (((((S_7222.d[51].get() > 0.0) || (on_7223 == 5.0)) || (on_7223 == 6.0)) || (on_7223 == 11.0)) || (on_7223 == 8.0));;
        if fresh_7224 {
            S_7222.d[56].set(((if need_7229 { 1 } else { 0 }) as f64));;
        }
        if (S_7222.d[8].get() > 2.0) {
            self.f_go9_999_2(&S_7222, &k_7221, Sym(149), (if need_7229 { 1 } else { 0 }), 0.22, 0);
        }
        v_4_9765 = (if ((((S_7222.d[51].get() > 0.0) || (on_7223 == 6.0)) || (on_7223 == 11.0)) || (on_7223 == 7.0)) { (if (S_7222.d[51].get() > 0.0) { 1.0 } else { 0.6 }) } else { 0.0 });;
        if fresh_7224 {
            S_7222.d[7].set(v_4_9765);;
        }
        self.f_go9_999_1(&S_7222, &k_7221, Sym(150), v_4_9765, 0.5, 2);
    }

    fn f_winds_962(&self, k_6751: &R<S12>, S_6752: &R<S8>) {
        let l_g_WL_6502 = self.g_WL_6502.sl();
        let l_g_WB_6503 = self.g_WB_6503.sl();
        let mut i_6753: i64 = 0;
        let mut a_6754: f64 = f64::NAN;
        let mut s_6755: f64 = f64::NAN;
        let mut u_6756: f64 = f64::NAN;
        let mut g_6757: f64 = f64::NAN;
        let mut A_6758: f64 = f64::NAN;
        let mut a_2_9554: f64 = f64::NAN;
        g_6757 = (0.12 + (S_6752.d[57].get() * 0.5));
        A_6758 = S_6752.d[21].get();
        i_6753 = 0;;
        'l1: while (i_6753 < 330) {
            a_6754 = (((i_6753 as f64) - S_6752.d[25].get()) / ((if ((i_6753 as f64) > S_6752.d[25].get()) { 9 } else { 30 }) as f64));;
            a_2_9554 = (m::exp(((-a_6754) * a_6754)) * A_6758);;
            s_6755 = ((m::sin(((S_6752.d[58].get() * 1.9) - ((i_6753 as f64) * 0.085))) * 0.6) + (m::sin((((S_6752.d[58].get() * 1.25) - ((i_6753 as f64) * 0.043)) + 2.0)) * 0.4));;
            l_g_WL_6502.set(i_6753, (((s_6755 * g_6757) + (S_6752.d[57].get() * 0.4)) + a_2_9554));;
            u_6756 = ((self.f_clamp_2_0(((s_6755 - 0.35) * 1.9), 0, 1) * (0.1 + (0.6 * m::min(1.0, (S_6752.d[57].get() * 1.2))))) + (a_2_9554 * 0.7));;
            l_g_WB_6503.set(i_6753, (m::min(0.75, u_6756) * (1.0 - (0.8 * S_6752.d[10].get()))));;
            i_6753 = i_6753 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_pilot_1000(&self, k_7207: &R<S12>, S_7208: &R<S8>, on_7209: f64, fresh_7210: bool) {
        let l_g_WL_6502 = self.g_WL_6502.sl();
        let mut d_7211: f64 = f64::NAN;
        let mut t_7212: f64 = f64::NAN;
        let mut w_7213: Ta<f64> = <Ta<f64>>::u();
        let mut ti_7214: f64 = f64::NAN;
        let mut ta_7215: f64 = f64::NAN;
        let mut tt_7216: f64 = f64::NAN;
        let mut tr_7217: f64 = f64::NAN;
        let mut v_7218: i64 = 0;
        let mut r_7219: f64 = f64::NAN;
        let mut off_7220: f64 = f64::NAN;
        let mut v_2_9752: i64 = 0;
        let mut v_3_9753: i64 = 0;
        let mut v_4_9754: f64 = f64::NAN;
        let mut v_5_9755: f64 = f64::NAN;
        let mut v_6_9756: f64 = f64::NAN;
        let mut v_7_9757: f64 = f64::NAN;
        let mut v_8_9758: f64 = f64::NAN;
        let mut r_2_9759: f64 = f64::NAN;
        let mut r_3_9760: i64 = 0;
        let mut r_4_9761: i64 = 0;
        d_7211 = k_7207.dt_.get();
        t_7212 = k_7207.t_.get();
        w_7213 = S_7208.w_.get();
        ti_7214 = self.g_INF_6565.getf(on_7209);
        ta_7215 = (self.g_ALT_6566.getf(on_7209) + (self.g_ALB_6567.getf(on_7209) * m::sin(S_7208.d[18].get())));
        tt_7216 = self.g_TRP_6569.getf(on_7209);
        tr_7217 = self.g_ROL_6568.getf(on_7209);
        if (on_7209 == 10.0) {
            {  let t0 = S_7208.d[34].get(); let t1 = (t0 + d_7211); S_7208.d[34].set(t1);  };
            ti_7214 = (m::max(0.36, (0.76 - (S_7208.d[34].get() * 0.0055))) + (0.012 * m::sin((t_7212 * 0.8))));;
        } else {
            S_7208.d[34].set(m::max(0.0, (S_7208.d[34].get() - (d_7211 * 9.0))));;
        }
        if (on_7209 == 8.0) {
            ti_7214 = (ti_7214 + (0.015 * m::sin((t_7212 * 0.7))));;
        }
        if tr(self.g_ALT_6566.getf(on_7209)) {
            {  let t2 = S_7208.d[18].get(); let t3 = (t2 + (d_7211 * 0.17)); S_7208.d[18].set(t3);  };
        }
        if fresh_7210 {
            S_7208.d[31].set(ti_7214);;
            S_7208.d[0].set(ta_7215);;
            S_7208.d[50].set(tt_7216);;
            S_7208.d[46].set(tr_7217);;
            S_7208.d[32].set(((if (on_7209 == 11.0) { 1 } else { 0 }) as f64));;
            S_7208.d[37].set(((if (ta_7215 > 0.1) { 1 } else { 0 }) as f64));;
        }
        v_7218 = (if ((on_7209 == 11.0) && (S_7208.d[50].get() > 0.999)) { 1 } else { 0 });;
        {  let t4 = S_7208.d[32].get(); let t5 = (t4 + self.f_clamp_2_2(((v_7218 as f64) - S_7208.d[32].get()), ((-d_7211) * 0.6), (d_7211 * 0.4))); S_7208.d[32].set(t5);  };
        v_2_9752 = (if ((tr(tt_7216) && (S_7208.d[31].get() < 0.005)) && (S_7208.d[46].get() < 0.001)) { 1 } else { 0 });;
        if ((S_7208.d[32].get() < 0.01) || (v_2_9752 != 0)) {
            {  let t6 = S_7208.d[50].get(); let t7 = (t6 + self.f_clamp_2_2(((v_2_9752 as f64) - S_7208.d[50].get()), ((-d_7211) * 0.4), (d_7211 * 0.4))); S_7208.d[50].set(t7);  };
        }
        v_3_9753 = (if ((tr(tr_7217) && (S_7208.d[31].get() < 0.005)) && (S_7208.d[50].get() < 0.005)) { 1 } else { 0 });;
        r_7219 = self.f_clamp_2_0(((((v_3_9753 as f64) - S_7208.d[46].get()) * 9.0) + (if ((v_3_9753 as f64) > S_7208.d[46].get()) { 0.4 } else { (-0.4) })), (-1), 1);;
        if ((v_3_9753 as f64) == S_7208.d[46].get()) {
            r_7219 = 0.0;;
        }
        {  let t8 = S_7208.d[47].get(); let t9 = (t8 + self.f_clamp_2_2((r_7219 - S_7208.d[47].get()), ((-d_7211) * 1.4), (d_7211 * 1.4))); S_7208.d[47].set(t9);  };
        {  let t10 = self.f_clamp_2_0((S_7208.d[46].get() + ((S_7208.d[47].get() * d_7211) * 0.21)), 0, 1); S_7208.d[46].set(t10); };
        if ((v_3_9753 == 0) && (S_7208.d[46].get() < 0.0015)) {
            S_7208.d[46].set(0.0);;
            S_7208.d[47].set(0.0);;
        }
        if ((v_3_9753 == 1) && (S_7208.d[46].get() > 0.9985)) {
            S_7208.d[46].set(1.0);;
            S_7208.d[47].set(0.0);;
        }
        v_4_9754 = ti_7214;;
        if ((v_4_9754 > S_7208.d[31].get()) && ((S_7208.d[46].get() > 0.0) || (S_7208.d[50].get() > 0.005))) {
            v_4_9754 = S_7208.d[31].get();;
        }
        if ((v_4_9754 < S_7208.d[31].get()) && (S_7208.d[0].get() > 0.05)) {
            v_4_9754 = S_7208.d[31].get();;
        }
        {  let t11 = S_7208.d[31].get(); let t12 = (t11 + self.f_clamp_2_2((v_4_9754 - S_7208.d[31].get()), ((-d_7211) * 0.125), (d_7211 * 0.125))); S_7208.d[31].set(t12);  };
        v_5_9755 = (if ((ta_7215 > 0.1) && (S_7208.d[31].get() > 0.995)) { ta_7215 } else { 0.0 });;
        r_2_9759 = self.f_clamp_2_3(((v_5_9755 - S_7208.d[0].get()) * 0.6), (-3.4), 3);;
        {  let t13 = S_7208.d[1].get(); let t14 = (t13 + self.f_clamp_2_2((r_2_9759 - S_7208.d[1].get()), ((-d_7211) * 2.2), (d_7211 * 2.2))); S_7208.d[1].set(t14);  };
        {  let t15 = S_7208.d[0].get(); let t16 = (t15 + (S_7208.d[1].get() * d_7211)); S_7208.d[0].set(t16);  };
        if (S_7208.d[0].get() < 0.02) {
            S_7208.d[0].set(0.0);;
            if (S_7208.d[1].get() < 0.0) {
                S_7208.d[1].set(0.0);;
            }
        }
        if fresh_7210 {
            S_7208.d[1].set(0.0);;
            S_7208.d[0].set(ta_7215);;
        }
        off_7220 = (6.0 * m::sin(((S_7208.d[18].get() * 0.53) + 0.4)));;
        {  let t17 = (80.0 + (off_7220 * self.f_smooth01_150(S_7208.d[0].get(), 0.0, 9.0))); S_7208.d[29].set(t17); };
        v_6_9756 = ((((0.8 + (S_7208.d[57].get() * 7.0)) + (4.6 * self.f_clamp_2_0((l_g_WL_6502.get(self.f_windex_958(80, 34)) - 0.3), 0, 1))) * m::min(1.0, (S_7208.d[57].get() * 1.6))) * (if (S_7208.d[0].get() > 1.0) { 0.3 } else { 1.0 }));;
        if (S_7208.d[31].get() < 0.7) {
            v_6_9756 = (v_6_9756 * S_7208.d[31].get());;
        }
        {  let t18 = S_7208.d[33].get(); let t19 = (t18 + ((v_6_9756 - S_7208.d[33].get()) * (1.0 - m::exp(((-d_7211) * 1.6))))); S_7208.d[33].set(t19);  };
        {  let t20 = self.f_clamp_2_0(S_7208.d[31].get(), 0, 1); S_7208.d[31].set(t20); };
        if ((ti_7214 == 1.0) && (S_7208.d[31].get() > 0.9995)) {
            S_7208.d[31].set(1.0);;
        }
        {  let t21 = S_7208.d[3].get(); let t22 = (t21 + d_7211); S_7208.d[3].set(t22);  };
        r_3_9760 = (if ((((S_7208.d[31].get() < 0.97) && (ti_7214 > (S_7208.d[31].get() + 0.05))) && (S_7208.d[46].get() == 0.0)) && (S_7208.d[50].get() < 0.01)) { 1 } else { (if tr(self.g_ALT_6566.getf(on_7209)) { (if ((S_7208.d[1].get() > 0.35) || ((S_7208.d[3].get() % 7.0) < 1.7)) { 1 } else { 0 }) } else { (if (ti_7214 == 1.0) { (if ((S_7208.d[3].get() % 9.0) < 1.6) { 1 } else { 0 }) } else { 0 }) }) });;
        if (S_7208.d[31].get() < 0.3) {
            r_3_9760 = 0;;
        }
        {  let t23 = S_7208.d[4].get(); let t24 = (t23 + self.f_clamp_2_2(((r_3_9760 as f64) - S_7208.d[4].get()), ((-d_7211) * 1.6), (d_7211 * 2.6))); S_7208.d[4].set(t24);  };
        self.f_go9_999_1(&S_7208, &k_7207, Sym(151), self.g_CAP_6564.getf(on_7209), (if (S_7208.d[9].get() < self.g_CAP_6564.getf(on_7209)) { 0.07 } else { 0.13 }), (if ((on_7209 > 7.0) && (on_7209 < 10.0)) { 4 } else { 1 }));
        if ((on_7209 == 9.0) && (S_7208.d[9].get() > 0.97)) {
            {  let t25 = S_7208.d[12].get(); let t26 = (t25 - d_7211); S_7208.d[12].set(t26);  };
            if (S_7208.d[12].get() < 0.0) {
                S_7208.d[12].set(26.0);;
                S_7208.d[9].set(0.45);;
                let _ = S_7208.ck_.r().push(Arr::<f64>::of(vec![(S_7208.d[29].get() + 5.0), (S_7208.d[52].get() + 3.0), 2.01, 8.01, 0.01, 5.01]));
            }
        }
        {  let t27 = S_7208.d[22].get(); let t28 = (t27 + d_7211); S_7208.d[22].set(t28);  };
        if (S_7208.d[22].get() > 34.0) {
            S_7208.d[22].set(0.0);;
        }
        r_4_9761 = 0;;
        'l1: while (r_4_9761 < 6) {
            v_7_9757 = (S_7208.d[22].get() - ((r_4_9761 as f64) * 1.3));;
            v_8_9758 = (if ((v_7_9757 > 0.0) && (v_7_9757 < 2.6)) { m::sin(((v_7_9757 / 2.6) * 3.141592653589793)) } else { 0.0 });;
            S_7208.gb_.r().set(r_4_9761, v_8_9758);;
            r_4_9761 = r_4_9761 + 1;
        }
    }

    fn f_tints_998(&self, k_7194: &R<S12>, w_7195: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7196: i64 = 0;
        let mut j_7197: i64 = 0;
        let mut n_7198: i64 = 0;
        let mut q_7199: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7200: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        Q_7200 = Arr::<Arr<f64>>::of(vec![]);
        j_7197 = 0;;
        'l1: while (j_7197 < 18) {
            q_7199 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 1e-7; q_7199.set(2, t2); t2 }; q_7199.set(1, t1); t1 }; q_7199.set(0, t0); };
            i_7196 = 0;;
            'l2: while (i_7196 < 12) {
                if (w_7195.get(i_7196) > 0.002) {
                    n_7198 = 0;;
                    'l3: while (n_7198 < 3) {
                        { let t3 = n_7198; let t4 = q_7199.get(t3); let t5 = (t4 + (w_7195.get(i_7196) * (((self.g_PD_6463.at(i_7196).at(j_7197).get(n_7198) * k_7194.dw_.get()) + (self.g_PU_6464.at(i_7196).at(j_7197).get(n_7198) * k_7194.uW_.get())) + (self.g_PN_6465.at(i_7196).at(j_7197).get(n_7198) * k_7194.nW_.get())))); q_7199.set(t3, t5);  };
                        n_7198 = n_7198 + 1;
                    }
                }
                i_7196 = i_7196 + 1;
            }
            Q_7200.set(j_7197, q_7199.clone());;
            j_7197 = j_7197 + 1;
        }
        return Q_7200.clone();
    }

    fn f_mix_615(&self, a_4136: &Arr<f64>, b_4137: &Arr<f64>, t_4138: f64) -> Arr<f64> {
        let mut a_4136 = a_4136.clone();
        let mut b_4137 = b_4137.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4136.get(0) + ((b_4137.get(0) - a_4136.get(0)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(1) + ((b_4137.get(1) - a_4136.get(1)) * t_4138)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4136.get(2) + ((b_4137.get(2) - a_4136.get(2)) * t_4138)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4196: &R<S12>, d_4197: &Arr<f64>, u_4198: &Arr<f64>, n_4199: &Arr<f64>) -> Arr<f64> {
        return (if (k_4196.el_.get() >= 0.12) { self.f_mix_615(&u_4198, &d_4197, self.f_clamp_2_0(((k_4196.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4199, &u_4198, self.f_clamp_2_0(((k_4196.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7369: Arr<f64> = <Arr<f64>>::u();
        c_2_7369 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7369.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7369.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7369.get(2) * k_328))), 0, 255) as f64)]);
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

    fn f_hue_968(&self, k_6849: &R<S12>, Q_6850: &Arr<Arr<f64>>, c_6851: &Arr<f64>) -> Arr<f64> {
        let mut z_6852: Arr<f64> = <Arr<f64>>::u();
        z_6852 = self.f_nq_750(&k_6849, &c_6851);
        return (if (k_6849.vd_.get() > 0.01) { self.f_mix_615(&z_6852, &Q_6850.get(17), k_6849.vd_.get()) } else { z_6852.clone() });
    }

    fn f_tones_981(&self, k_6974: &R<S12>, S_6975: &R<S8>, Q_6976: &Arr<Arr<f64>>, n_6977: i64) -> Arr<Arr<f64>> {
        let mut c_6978: Arr<f64> = <Arr<f64>>::u();
        let mut d_6979: Arr<f64> = <Arr<f64>>::u();
        let mut g_6980: Arr<f64> = <Arr<f64>>::u();
        let mut a_6981: f64 = f64::NAN;
        let mut w_6982: i64 = 0;
        c_6978 = self.f_nq_750(&k_6974, &self.g_BCO_6527.get(n_6977));
        d_6979 = Q_6976.get(17);
        g_6980 = (if (k_6974.k1_.get() > 0.05) { k_6974.gold_.get() } else { self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])) });
        a_6981 = ((k_6974.vd_.get() * 0.6) + (S_6975.d[55].get() * 0.12));
        w_6982 = (i32i(n_6977) & i32i(1));
        if (a_6981 > 0.01) {
            c_6978 = self.f_mix_615(&c_6978, &d_6979, a_6981);;
        }
        return Arr::<Arr<f64>>::of(vec![self.f_mix_615(&c_6978, &d_6979, (if (w_6982 != 0) { 0.6 } else { 0.62 })), self.f_mix_615(&c_6978, &d_6979, (if (w_6982 != 0) { 0.42 } else { 0.42 })), self.f_mix_615(&c_6978, &d_6979, (if (w_6982 != 0) { 0.24 } else { 0.2 })), self.f_mix_615(&c_6978, &d_6979, 0.07), self.f_mix_615(&c_6978, &g_6980, (0.12 + (0.12 * k_6974.k1_.get()))), self.f_mix_615(&c_6978, &g_6980, (if (w_6982 != 0) { 0.6 } else { 0.3 }))]);
    }

    fn f_hues_1002(&self, k_7232: &R<S12>, S_7233: &R<S8>, w_7234: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7235: i64 = 0;
        let mut v_7236: f64 = f64::NAN;
        let mut Q_7237: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_9766: i64 = 0;
        Q_7237 = {  let t0 = self.f_tints_998(&k_7232, &w_7234); k_7232.Qq_.set(t0.clone()); t0 };
        {  let t1 = {  let t2 = {  let t3 = {  let t4 = 1e-7; k_7232.moov_.set(t4); t4 }; k_7232.sunv_.set(t3); t3 }; k_7232.k2_.set(t2); t2 }; k_7232.k1_.set(t1); };
        i_7235 = 0;;
        'l1: while (i_7235 < 12) {
            {  let t5 = k_7232.k1_.get(); let t6 = (t5 + ((w_7234.get(i_7235) * self.g_SUN9_6553.get(i_7235)) * k_7232.uW_.get())); k_7232.k1_.set(t6);  };
            {  let t7 = k_7232.k2_.get(); let t8 = (t7 + ((w_7234.get(i_7235) * self.g_MOO9_6554.get(i_7235)) * k_7232.nW_.get())); k_7232.k2_.set(t8);  };
            {  let t9 = k_7232.sunv_.get(); let t10 = (t9 + (w_7234.get(i_7235) * self.g_SUNV_6555.get(i_7235))); k_7232.sunv_.set(t10);  };
            {  let t11 = k_7232.moov_.get(); let t12 = (t11 + (w_7234.get(i_7235) * self.g_MOOV_6556.get(i_7235))); k_7232.moov_.set(t12);  };
            i_7235 = i_7235 + 1;
        }
        {  let t13 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 204.0, 112.0]), &Q_7237.get(2), 0.4), &Q_7237.get(6), 0.2); k_7232.gold_.set(t13); };
        {  let t14 = self.f_mix_615(&Q_7237.get(17), &Q_7237.get(4), 0.35); k_7232.A1_.set(t14); };
        {  let t15 = self.f_mix_615(&self.f_mix_615(&Q_7237.get(17), &Q_7237.get(5), 0.42), &Arr::of(vec![76.0, 100.0, 176.0]), 0.25); k_7232.A2_.set(t15); };
        k_7232.b1_.set(1.0);;
        k_7232.b2_.set((((0.84 + (0.1 * w_7234.get(9))) + (0.12 * w_7234.get(10))) + (0.06 * w_7234.get(11))));;
        k_7232.tc_.set(<NMap<Arr<f64>>>::of());;
        k_7232.wl_.set(0.0);;
        {  let t16 = self.f_T3_624(&k_7232, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7232.wt_.set(t16); };
        {  let t17 = self.f_mix_615(&self.f_T3_624(&k_7232, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 228.0, 228.0]), &Arr::of(vec![204.0, 220.0, 255.0])), &Q_7237.get(5), 0.16); k_7232.sc_.set(t17); };
        {  let t18 = self.f_mix_615(&k_7232.sc_.get(), &Q_7237.get(17), 0.33); k_7232.sq_.set(t18); };
        k_7232.Q_.set(Arr::<R<S13>>::of(vec![]));;
        {  let t19 = self.f_mix_615(&Q_7237.get(14), &Q_7237.get(15), 0.5); k_7232.md_.set(t19); };
        v_7236 = ((k_7232.dw_.get() * (((((0.06 * w_7234.get(3)) + (0.12 * w_7234.get(5))) + (0.26 * w_7234.get(6))) + (0.12 * w_7234.get(8))) + (0.28 * w_7234.get(11)))) + (k_7232.uW_.get() * ((0.14 * w_7234.get(6)) + (0.1 * w_7234.get(11)))));;
        k_7232.vd_.set((if (v_7236 > 0.004) { v_7236 } else { 0.0 }));;
        k_7232.shq_.set(Q_7237.get(17));;
        {  let t20 = self.f_C_1(&(if (k_7232.nW_.get() > 0.5) { Arr::of(vec![255.0, 232.0, 240.0]) } else { Arr::of(vec![255.0, 244.0, 204.0]) })); k_7232.gq_.set(t20); };
        {  let t21 = self.f_mix_615(&Q_7237.get(10), &Q_7237.get(9), 0.25); k_7232.g1_.set(t21); };
        {  let t22 = self.f_mix_615(&Q_7237.get(11), &Q_7237.get(10), 0.3); k_7232.g2_.set(t22); };
        {  let t23 = self.f_mix_615(&Q_7237.get(11), &Q_7237.get(17), 0.35); k_7232.g3_.set(t23); };
        {  let t24 = self.f_hue_968(&k_7232, &Q_7237, &Arr::of(vec![255.0, 200.0, 60.0])); k_7232.lf1_.set(t24); };
        {  let t25 = self.f_hue_968(&k_7232, &Q_7237, &Arr::of(vec![240.0, 112.0, 60.0])); k_7232.lf2_.set(t25); };
        {  let t26 = self.f_hue_968(&k_7232, &Q_7237, &Arr::of(vec![168.0, 100.0, 80.0])); k_7232.bsk_.set(t26); };
        k_7232.BT_.set(Arr::<Arr<Arr<f64>>>::of(vec![]));;
        i_2_9766 = 0;;
        'l2: while (i_2_9766 < 12) {
            let _ = k_7232.BT_.get().push(self.f_tones_981(&k_7232, &S_7233, &Q_7237, i_2_9766));
            i_2_9766 = i_2_9766 + 1;
        }
        return Q_7237.clone();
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
        let mut i_2_8530: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8530 = (K_3783 - 1);;
        'l2: while (i_2_8530 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8530) * ((i_2_8530 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8530);;
            o_3795.set(i_2_8530, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8530 = i_2_8530 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(152) } };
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
        let mut j_2_8514: i64 = 0;
        let mut f_2_8515: f64 = f64::NAN;
        let mut g_2_8516: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8515 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8516 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8514 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8515)) + (l_g_NZ_3703.get((a_3745 + j_2_8514)) * f_2_8515)) * (1.0 - g_2_8516)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8515)) + (l_g_NZ_3703.get((b_3746 + j_2_8514)) * f_2_8515)) * g_2_8516));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S20>) {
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
        let mut m_3824: R<S22> = <R<S22>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8533: i64 = 0;
        let mut y_3_8534: i64 = 0;
        let mut y_4_8535: i64 = 0;
        let mut y_5_8536: i64 = 0;
        let mut y_6_8537: i64 = 0;
        let mut x_3_8539: i64 = 0;
        let mut x_4_8540: i64 = 0;
        let mut x_5_8541: i64 = 0;
        let mut d_3_8543: f64 = f64::NAN;
        let mut c_3_8545: i64 = 0;
        let mut c_4_8546: i64 = 0;
        let mut c_5_8547: i64 = 0;
        let mut b_3_8549: f64 = f64::NAN;
        let mut a_3_8551: f64 = f64::NAN;
        let mut a_4_8552: f64 = f64::NAN;
        let mut i_3_8554: i64 = 0;
        let mut i_4_8555: i64 = 0;
        let mut i_5_8556: i64 = 0;
        let mut p_3_8558: i64 = 0;
        let mut p_4_8559: f64 = f64::NAN;
        let mut j_3_8561: i64 = 0;
        let mut j_4_8562: i64 = 0;
        let mut q_3_8564: i64 = 0;
        let mut q_4_8565: f64 = f64::NAN;
        let mut g_3_8567: i64 = 0;
        let mut g_4_8568: f64 = f64::NAN;
        let mut g_5_8569: f64 = f64::NAN;
        let mut g_6_8570: f64 = f64::NAN;
        let mut g_7_8571: f64 = f64::NAN;
        let mut g_8_8572: f64 = f64::NAN;
        let mut e_3_8574: f64 = f64::NAN;
        let mut e_4_8575: R<S23> = <R<S23>>::u();
        let mut hi_3_8578: f64 = f64::NAN;
        let mut lo_3_8580: f64 = f64::NAN;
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
                g_3_8567 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8567, (a_3813 / d_3816));;
                    H_3822.set(g_3_8567, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8567, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8574 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8574 > 1.01) {
            i_3_8554 = 0;;
            'l5: while (i_3_8554 < A_3821.len()) {
                { let t0 = i_3_8554; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8554) - 0.45) * e_3_8574)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8554; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8554) - 0.4) * e_3_8574)), 0, 1); U_3823.set(t2, t3); };
                i_3_8554 = i_3_8554 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S22 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8539 = 0;;
        'l6: while (x_3_8539 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8539; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8539; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8533 = 0;;
            'l7: while (y_2_8533 < h_3806) {
                if (A_3821.get(((((y_2_8533 + 1) * s_3807) + x_3_8539) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8539) < 0) {
                        m_3824.ty_.r().seti(x_3_8539, y_2_8533);;
                    }
                    m_3824.by_.r().seti(x_3_8539, y_2_8533);;
                }
                y_2_8533 = y_2_8533 + 1;
            }
            x_3_8539 = x_3_8539 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8555 = 0;;
        'l8: while (i_4_8555 < 2) {
            c_3_8545 = 0;; y_3_8534 = 1;;
            'l9: while (y_3_8534 <= h_3806) {
                if (A_3821.get(((y_3_8534 * s_3807) + (if (i_4_8555 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8545 = c_3_8545 + 1;
                }
                y_3_8534 = y_3_8534 + 1;
            }
            q_3_8564 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8555; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8545 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8545 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8575 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8564 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8564 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8564 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8564 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8575.clone());
            d_3_8543 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8555 * 40) as f64));;
            x_4_8540 = 0;;
            'l10: while (x_4_8540 < q_3_8564) {
                u_3802 = (((x_4_8540 as f64) + 0.5) / (q_3_8564 as f64));;
                j_3_8561 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8540 as f64) * 1.35)))));;
                if (i_4_8555 != 0) {
                    j_3_8561 = ((w_3805 - 1) - j_3_8561);;
                }
                g_4_8568 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8551 = self.f_cl_590_1((m::pow(g_4_8568, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8540 as f64) * 0.17) / sx_3803) + d_3_8543), 3.0) * 2.0) + self.f_nz_591(((((x_4_8540 as f64) * 0.45) / sx_3803) + d_3_8543), 9.0))))), 0.05, 1);;
                a_4_8552 = (1.0 - ((1.0 - a_3_8551) * m::min(1.0, ((x_4_8540 as f64) / 3.0))));;
                b_3_8549 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8540 as f64) * 0.09) / sx_3803) + d_3_8543), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8535 = (h_3806 - 1);;
                'l11: while (y_4_8535 >= 0) {
                    if (A_3821.get(((((y_4_8535 + 1) * s_3807) + j_3_8561) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8535 as f64);;
                        }
                        lo_3826 = (y_4_8535 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8535 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8535 = y_4_8535 - 1;
                }
                if ((x_4_8540 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8540 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8575.m_.r().set(x_4_8540, (0.85 * m::min(1.0, (((x_4_8540 + 1) as f64) / 4.0))));;
                y_5_8536 = 0;;
                'l12: while (y_5_8536 < h_3806) {
                    'c12: {
                        g_5_8569 = (b_3_8549 + ((((y_5_8536 as f64) + 0.5) - b_3_8549) / (if ((y_5_8536 as f64) < b_3_8549) { a_4_8552 } else { (0.2 + (0.8 * a_4_8552)) })));;
                        p_3_8558 = i64f(m::floor(g_5_8569));;
                        if (((p_3_8558 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8558 > (-5))) {
                            p_3_8558 = 0;;
                        }
                        c_4_8546 = ((y_5_8536 * q_3_8564) + x_4_8540);;
                        if ((p_3_8558 < 0) || (p_3_8558 >= h_3806)) {
                            e_4_8575.k_.r().seti(c_4_8546, 0);;
                            break 'c12;
                        }
                        e_4_8575.p_.r().seti(c_4_8546, ((p_3_8558 * w_3805) + j_3_8561));;
                        g_6_8570 = ((0.5 + (self.f_nz_591((((((x_4_8540 as f64) * 0.1) / sx_3803) + ((y_5_8536 as f64) * 0.05)) + d_3_8543), ((((y_5_8536 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8540 as f64) * 0.31) / sx_3803) + d_3_8543), ((((y_5_8536 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8575.k_.get(); let t15 = c_4_8546; let t16 = self.f_cl_590_0((((g_6_8570 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8558 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8575.k_.get(); let t18 = c_4_8546; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8540 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8571 = self.f_cl_590_0((((p_3_8558 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8575.v_.get(); let t22 = c_4_8546; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8571)) + (0.4 * self.f_nz_591(((((x_4_8540 as f64) * 0.13) / sx_3803) + d_3_8543), ((((y_5_8536 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8555 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8536 = y_5_8536 + 1;
                }
                x_4_8540 = x_4_8540 + 1;
            }
            i_4_8555 = i_4_8555 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8556 = 0;;
        'l13: while (i_5_8556 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8556)) {
                y_6_8537 = 0;;
                'l14: while (y_6_8537 < h_3806) {
                    'c14: {
                        x_5_8541 = 0;;
                        'l15: while ((x_5_8541 < w_3805) && (A_3821.get((((y_6_8537 + 1) * s_3807) + (if (i_5_8556 != 0) { (w_3805 - x_5_8541) } else { (x_5_8541 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8537 * w_3805) + (if (i_5_8556 != 0) { ((w_3805 - 1) - x_5_8541) } else { x_5_8541 })), 1);;
                            x_5_8541 = x_5_8541 + 1;
                        }
                        if (x_5_8541 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8562 = 0;;
                        'l16: while ((j_4_8562 < 26) && ((x_5_8541 + j_4_8562) < w_3805)) {
                            c_5_8547 = (if (i_5_8556 != 0) { (((w_3805 - 1) - x_5_8541) - j_4_8562) } else { (x_5_8541 + j_4_8562) });;
                            g_8_8572 = ((0.45 + (self.f_nz_591(((((c_5_8547 as f64) * 0.09) / sx_3803) + ((i_5_8556 * 40) as f64)), ((((y_6_8537 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8547 as f64) * 0.3) / sx_3803), ((((y_6_8537 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8537 * w_3805) + c_5_8547); let t26 = m::max(m_3824.F_.r().get(((y_6_8537 * w_3805) + c_5_8547)), (1.0 - self.f_cl_590_0((((j_4_8562 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8572, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8537 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8547 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8537 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8562 = j_4_8562 + 1;
                        }
                    }
                    y_6_8537 = y_6_8537 + 1;
                }
            }
            i_5_8556 = i_5_8556 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8559 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8565 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8559) + (((v3_3801 - 0.5) * q_4_8565) * 0.4)));;
        lo_3_8580 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8578 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8580 = { let a_ = f_3796.rest_.get(); hi_3_8578 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8580, hi_3_8578))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S20>, w_3831: f64, t_3832: f64) -> R<S20> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S22> = <R<S22>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8581: f64 = f64::NAN;
        let mut p_2_8582: i64 = 0;
        let mut p_3_8583: f64 = f64::NAN;
        let mut p_4_8584: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8585: i64 = 0;
        let mut a_3_8586: f64 = f64::NAN;
        let mut u_2_8587: f64 = f64::NAN;
        let mut u_3_8588: f64 = f64::NAN;
        let mut u_4_8589: f64 = f64::NAN;
        let mut i_3_8591: i64 = 0;
        let mut k_3_8593: f64 = f64::NAN;
        let mut k_4_8594: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8581 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8581 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8581) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8581);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8581);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8581 < 0.004)) {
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
        if ((w_2_8581 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8581 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8585 = 0;;
            'l1: while (a_2_8585 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8585 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8582 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8582 > 0) && ((p_2_8582 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8582) - m_3838.ty_.r().geti(p_2_8582)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8585 = a_2_8585 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8583 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8583) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8583) as f64)) + (((m_3838.by_.r().getif(p_3_8583) - m_3838.ty_.r().getif(p_3_8583)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8586 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8584 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8584 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8591 = 0;;
            'l2: while (i_3_8591 < p_4_8584.len()) {
                'c2: {
                    u_2_8587 = (f_3830.ub_.get() - p_4_8584.at(i_3_8591)[0]);;
                    if (u_2_8587 < 0.0) {
                        break 'c2;
                    }
                    u_3_8588 = ((if (u_2_8587 < 0.07) { (u_2_8587 / 0.07) } else { m::exp(((-(u_2_8587 - 0.07)) * 4.2)) }) * p_4_8584.at(i_3_8591)[1]);;
                    if (u_3_8588 >= a_3_8586) {
                        a_3_8586 = u_3_8588;;
                        {  let t16 = ((if (((i_3_8591 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8591) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8591 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8591 = i_3_8591 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8589 = ((f_3830.ub_.get() - p_4_8584.at(1)[0]) - 0.03);;
                k_3_8593 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8589 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8589 < k_3_8593) { 1.0 } else { m::exp(((-(u_4_8589 - k_3_8593)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8594 = (self.f_cl_590_0(((w_2_8581 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8586 < 0.02) { 1e-9 } else { (a_3_8586 * k_4_8594) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8594)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_flash_1003(&self, k_7238: &R<S12>, S_7239: &R<S8>, on_7240: f64) -> f64 {
        let mut w_7241: Ta<f64> = <Ta<f64>>::u();
        let mut p_7242: [f64; 2] = <[f64; 2]>::u();
        let mut lf_7243: f64 = f64::NAN;
        w_7241 = S_7239.w_.get();
        {  let t0 = S_7239.d[38].get(); let t1 = (t0 - k_7238.dt_.get()); S_7239.d[38].set(t1);  };
        if (((S_7239.d[38].get() < 0.0) && (on_7240 == 11.0)) && (w_7241.get(11) > 0.8)) {
            {  let t2 = S_7239.d[36].get(); let n_ = t2 + 1.0; S_7239.d[36].set(n_);  };
            p_7242 = self.g_FS_6577.getf((S_7239.d[36].get() % 6.0));;
            S_7239.d[39].set(1.0);;
            S_7239.d[38].set((6.0 + (S_7239.d[36].get() % 3.0)));;
            S_7239.d[40].set(p_7242[0]);;
            S_7239.d[41].set(p_7242[1]);;
        }
        S_7239.d[39].set(m::max(0.0, (S_7239.d[39].get() - (k_7238.dt_.get() * 0.62))));;
        lf_7243 = ((m::sq(m::sin((S_7239.d[39].get() * 3.141592653589793))) * (0.78 + (0.22 * m::sin(((S_7239.d[39].get() * 10.0) + S_7239.d[36].get()))))) * (w_7241.get(11) * 0.6));;
        let _ = self.f_step_599(&S_7239.sfr_.get(), w_7241.get(10), k_7238.t_.get());
        S_7239.d[35].set((lf_7243 * 0.95));;
        if ((on_7240 == 5.0) || (on_7240 == 6.0)) {
            S_7239.d[54].set(m::min(10.0, (S_7239.d[54].get() + k_7238.dt_.get())));;
            S_7239.d[2].set(-1.0);;
        } else {
            if (((on_7240 > 1.0) || (k_7238.nW_.get() > 0.05)) || (k_7238.uW_.get() > 0.6)) {
                S_7239.d[54].set(0.0);;
                S_7239.d[2].set(-1.0);;
            } else {
                if (S_7239.d[54].get() >= 9.0) {
                    S_7239.d[2].set(0.0);;
                }
                S_7239.d[54].set(0.0);;
            }
        }
        if (S_7239.d[2].get() >= 0.0) {
            {  let t3 = S_7239.d[2].get(); let t4 = (t3 + k_7238.dt_.get()); S_7239.d[2].set(t4);  };
            if (S_7239.d[2].get() > 81.0) {
                S_7239.d[2].set(-1.0);;
            }
        }
        {  let t5 = self.f_clamp_2_0((S_7239.d[6].get() + (k_7238.dt_.get() * (if (S_7239.d[2].get() > 4.0) { 0.17 } else { (if (on_7240 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0, 1); S_7239.d[6].set(t5); };
        return lf_7243;
    }

    fn f_cinit_947(&self) -> R<S19> {
        return R::new(S19 { h_: JC::new(Ta::<f32>::new(8192.0)), d_: JC::new(Ta::<f32>::new(8192.0)), v_: JC::new(Ta::<f32>::new(8192.0)), a_: JC::new(Ta::<f32>::new(8192.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Ta<f32>>::u()), up_: Cell::new(0.5), lx_: Cell::new(0.5), ly_: Cell::new(0.5) });
    }

    fn f_cset_948(&self, S_6649: &R<S8>, k_6650: &R<S12>, J_6651: &R<S19>) {
        let mut i_6652: i64 = 0;
        let mut n_6653: i64 = 0;
        let mut dx_6654: f64 = f64::NAN;
        let mut i_2_9504: i64 = 0;
        let mut i_4_9506: i64 = 0;
        let mut dx_2_9507: f64 = f64::NAN;
        J_6651.L_.set(Ta::<f32>::new(48.0));;
        J_6651.p_.set(Ta::<f32>::new(6.0));;
        n_6653 = 0;;
        'l1: while (n_6653 < 12) {
            if (S_6649.w_.r().get(n_6653) > 0.002) {
                i_6652 = 0;;
                'l2: while (i_6652 < 48) {
                    { let t0 = J_6651.L_.get(); let t1 = i_6652; let t2 = t0.get(t1); let t3 = (t2 + (self.g_LB0_6468.at(n_6653).get(i_6652) * S_6649.w_.r().get(n_6653))); t0.set(t1, t3);  };
                    i_6652 = i_6652 + 1;
                }
                i_2_9504 = 0;;
                'l3: while (i_2_9504 < 6) {
                    { let t4 = J_6651.p_.get(); let t5 = i_2_9504; let t6 = t4.get(t5); let t7 = (t6 + (vg(&self.g_CP_6469.at(n_6653), i_2_9504) * S_6649.w_.r().get(n_6653))); t4.set(t5, t7);  };
                    i_2_9504 = i_2_9504 + 1;
                }
            }
            n_6653 = n_6653 + 1;
        }
        dx_6654 = (((S_6649.w_.r().get(1) * m::sin((k_6650.t_.get() * 0.05))) * 5.0) + ((S_6649.w_.r().get(2) * m::sin((k_6650.t_.get() * 0.08))) * 11.0));;
        i_4_9506 = 0;;
        'l4: while (i_4_9506 < 48) {
            { let t8 = J_6651.L_.get(); let t9 = i_4_9506; let t10 = t8.get(t9); let t11 = (t10 + ((dx_6654 * (if (i_4_9506 < 20) { 1.0 } else { 0.6 })) + (m::sin(((k_6650.t_.get() * 0.11) + (i_4_9506 as f64))) * 0.7))); t8.set(t9, t11);  };
            { let t12 = J_6651.L_.get(); let t13 = (i_4_9506 + 1); let t14 = t12.get(t13); let t15 = (t14 + (m::sin(((k_6650.t_.get() * 0.16) + ((i_4_9506 as f64) * 1.7))) * 0.5)); t12.set(t13, t15);  };
            i_4_9506 = (i_4_9506 + 4);;
        }
        dx_2_9507 = (S_6649.w_.r().get(7) * k_6650.nW_.get());;
        if (dx_2_9507 > 0.01) {
            { let t16 = J_6651.L_.get(); let t17 = t16.get(1); let t18 = (t17 - (8.0 * dx_2_9507)); t16.set(1, t18);  };
            { let t19 = J_6651.L_.get(); let t20 = t19.get(5); let t21 = (t20 - (9.0 * dx_2_9507)); t19.set(5, t21);  };
            { let t22 = J_6651.L_.get(); let t23 = t22.get(21); let t24 = (t23 - (24.0 * dx_2_9507)); t22.set(21, t24);  };
            { let t25 = J_6651.L_.get(); let t26 = t25.get(25); let t27 = (t26 - (24.0 * dx_2_9507)); t25.set(25, t27);  };
            { let t28 = J_6651.L_.get(); let t29 = t28.get(17); let t30 = (t29 - (5.0 * dx_2_9507)); t28.set(17, t30);  };
        }
        J_6651.up_.set(S_6649.d[53].get());;
        J_6651.lx_.set(k_6650.lx_.get());;
        J_6651.ly_.set(k_6650.ly_.get());;
    }

    fn f_crow_945(&self, J_6602: &R<S19>, y_6603: f64) {
        let mut L_6604: Ta<f32> = <Ta<f32>>::u();
        let mut p_6605: Ta<f32> = <Ta<f32>>::u();
        let mut A_6606: f64 = f64::NAN;
        let mut sx_6607: f64 = f64::NAN;
        let mut x_6608: i64 = 0;
        let mut i_6609: i64 = 0;
        let mut o_6610: f64 = f64::NAN;
        let mut up_6611: f64 = f64::NAN;
        let mut H0_6612: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6613: Ta<f32> = <Ta<f32>>::u();
        let mut fl_6614: f64 = f64::NAN;
        let mut yy_6615: f64 = f64::NAN;
        let mut u_6616: f64 = f64::NAN;
        let mut wa_6617: f64 = f64::NAN;
        let mut wb_6618: f64 = f64::NAN;
        let mut wc_6619: f64 = f64::NAN;
        let mut X_6620: f64 = f64::NAN;
        let mut Y_6621: f64 = f64::NAN;
        let mut d_6622: f64 = f64::NAN;
        let mut s_6623: f64 = f64::NAN;
        let mut a_6624: f64 = f64::NAN;
        let mut b_6625: f64 = f64::NAN;
        let mut q_6626: f64 = f64::NAN;
        let mut b1_6627: f64 = f64::NAN;
        let mut b2_6628: f64 = f64::NAN;
        let mut q_2_9491: f64 = f64::NAN;
        let mut b1_2_9493: f64 = f64::NAN;
        let mut b2_2_9495: f64 = f64::NAN;
        L_6604 = J_6602.L_.get();
        p_6605 = J_6602.p_.get();
        A_6606 = p_6605.get(0);
        sx_6607 = (1.0 / p_6605.get(1));
        o_6610 = (y_6603 * 128.0);
        up_6611 = J_6602.up_.get();
        H0_6612 = J_6602.h_.get();
        D0_6613 = J_6602.d_.get();
        fl_6614 = (1.0 + (p_6605.get(4) * 1.9));
        x_6608 = 0;;
        'l1: while (x_6608 < 128) {
            yy_6615 = (y_6603 - (((x_6608 - 62) as f64) * p_6605.get(5)));
            u_6616 = (((x_6608 as f64) * sx_6607) + (up_6611 * 2.0));
            wa_6617 = (self.f_n2_944_0(((u_6616 * 0.16) + 5.0), ((yy_6615 * 0.18) + (up_6611 * 0.5))) - 0.5);
            wb_6618 = (self.f_n2_944_0(((u_6616 * 0.16) + 37.0), (((yy_6615 * 0.18) + 6.0) + (up_6611 * 0.5))) - 0.5);
            wc_6619 = (self.f_n2_944_0(((u_6616 * 0.45) + 15.0), ((yy_6615 * 0.48) + up_6611)) - 0.5);
            X_6620 = ((x_6608 as f64) + ((((wa_6617 * 5.4) + (wc_6619 * 2.2)) * A_6606) * (if (p_6605.get(1) > 2.0) { 2.4 } else { 1.0 })));
            Y_6621 = (yy_6615 + (((wb_6618 * 4.0) + (wc_6619 * 1.6)) * (0.3 + (0.7 * A_6606))));
            d_6622 = -9.0;
            s_6623 = 0.0;
            i_6609 = 0;;
            'l2: while (i_6609 < 48) {
                'c2: {
                    a_6624 = ((X_6620 - L_6604.get(i_6609)) / L_6604.get((i_6609 + 2)));
                    b_6625 = ((Y_6621 - L_6604.get((i_6609 + 1))) / L_6604.get((i_6609 + 3)));
                    if (b_6625 > 0.0) {
                        b_6625 = (b_6625 * fl_6614);;
                    }
                    q_6626 = ((a_6624 * a_6624) + (b_6625 * b_6625));;
                    if (q_6626 > 2.2) {
                        break 'c2;
                    }
                    q_2_9491 = ((1.0 - m::sqrt(q_6626)) * m::min(L_6604.get((i_6609 + 2)), (L_6604.get((i_6609 + 3)) * 1.3)));;
                    if (q_2_9491 > d_6622) {
                        s_6623 = d_6622;;
                        d_6622 = q_2_9491;;
                    } else {
                        if (q_2_9491 > s_6623) {
                            s_6623 = q_2_9491;;
                        }
                    }
                }
                i_6609 = (i_6609 + 4);;
            }
            if ((s_6623 > 0.0) && (d_6622 > 0.0)) {
                d_6622 = (d_6622 + (m::min(d_6622, s_6623) * 0.3));;
            }
            b1_6627 = (self.f_n2_944_0((((u_6616 * 0.18) + 23.0) + (wc_6619 * 0.5)), ((yy_6615 * 0.21) + (up_6611 * 0.8))) - 0.5);
            b2_6628 = (self.f_n2_944_0(((u_6616 * 0.42) + 7.0), ((yy_6615 * 0.46) + (up_6611 * 1.2))) - 0.5);
            b1_2_9493 = m::sqrt((((b1_6627 * b1_6627) * 4.0) + 0.02));;
            b2_2_9495 = m::sqrt((((b2_6628 * b2_6628) * 4.0) + 0.03));;
            D0_6613.setf((o_6610 + (x_6608 as f64)), (d_6622 + ((((b1_2_9493 * 1.5) + (b2_2_9495 * 1.4)) - 1.0) * A_6606)));;
            H0_6612.setf((o_6610 + (x_6608 as f64)), ((m::sqrt((m::max(0.0, d_6622) * 14.0)) + ((b1_2_9493 * 4.4) * A_6606)) + ((b2_2_9495 * 1.7) * A_6606)));;
            x_6608 = x_6608 + 1;
        }
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ctone_946_0(&self, J_6629: &R<S19>, y_6630: i64) {
        let mut o_6631: i64 = 0;
        let mut x_6632: i64 = 0;
        let mut H0_6633: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6634: Ta<f32> = <Ta<f32>>::u();
        let mut p_6635: Ta<f32> = <Ta<f32>>::u();
        let mut V_6636: Ta<f32> = <Ta<f32>>::u();
        let mut M_6637: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6638: f64 = f64::NAN;
        let mut ly_6639: f64 = f64::NAN;
        let mut e_6640: i64 = 0;
        let mut u_6641: i64 = 0;
        let mut dn_6642: i64 = 0;
        let mut j_6643: i64 = 0;
        let mut l_6644: i64 = 0;
        let mut r_6645: i64 = 0;
        let mut gx_6646: f64 = f64::NAN;
        let mut gy_6647: f64 = f64::NAN;
        let mut t_6648: f64 = f64::NAN;
        let mut t_2_9502: f64 = f64::NAN;
        o_6631 = (y_6630 * 128);
        H0_6633 = J_6629.h_.get();
        D0_6634 = J_6629.d_.get();
        p_6635 = J_6629.p_.get();
        V_6636 = J_6629.v_.get();
        M_6637 = J_6629.a_.get();
        lx_6638 = J_6629.lx_.get();
        ly_6639 = J_6629.ly_.get();
        e_6640 = (37 - 1);
        u_6641 = (if (y_6630 > 1) { (128 * 2) } else { (y_6630 * 128) });
        dn_6642 = (if ((e_6640 - y_6630) > 1) { (128 * 2) } else { ((e_6640 - y_6630) * 128) });
        x_6632 = 0;;
        'l1: while (x_6632 < 128) {
            j_6643 = (o_6631 + x_6632);
            l_6644 = (if (x_6632 > 1) { 2 } else { x_6632 });
            r_6645 = (if (x_6632 < (128 - 2)) { 2 } else { ((128 - 1) - x_6632) });
            gx_6646 = ((H0_6633.get((j_6643 + r_6645)) - H0_6633.get((j_6643 - l_6644))) * 0.15);
            gy_6647 = ((H0_6633.get((j_6643 + dn_6642)) - H0_6633.get((j_6643 - u_6641))) * 0.15);
            t_6648 = ((gx_6646 * (-lx_6638)) + (gy_6647 * (-ly_6639)));
            t_2_9502 = (t_6648 / m::sqrt(((1.0 + (gx_6646 * gx_6646)) + (gy_6647 * gy_6647))));;
            { let t0 = j_6643; let t1 = self.f_clamp_2_4((((0.58 + (t_2_9502 * 0.64)) + (((0.5 - ((y_6630 as f64) / 30.0)) * p_6635.get(3)) * 0.62)) + ((((x_6632 - 60) as f64) * lx_6638) * 0.003)), 0, 0.999); V_6636.set(t0, t1); };
            { let t2 = j_6643; let t3 = self.f_clamp_2_0(((D0_6634.get(j_6643) * p_6635.get(2)) + 0.35), 0, 1); M_6637.set(t2, t3); };
            x_6632 = x_6632 + 1;
        }
    }

    fn f_ctone_946_1(&self, J_6629: &R<S19>, y_6630: f64) {
        let mut o_6631: f64 = f64::NAN;
        let mut x_6632: i64 = 0;
        let mut H0_6633: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6634: Ta<f32> = <Ta<f32>>::u();
        let mut p_6635: Ta<f32> = <Ta<f32>>::u();
        let mut V_6636: Ta<f32> = <Ta<f32>>::u();
        let mut M_6637: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6638: f64 = f64::NAN;
        let mut ly_6639: f64 = f64::NAN;
        let mut e_6640: i64 = 0;
        let mut u_6641: f64 = f64::NAN;
        let mut dn_6642: f64 = f64::NAN;
        let mut j_6643: f64 = f64::NAN;
        let mut l_6644: i64 = 0;
        let mut r_6645: i64 = 0;
        let mut gx_6646: f64 = f64::NAN;
        let mut gy_6647: f64 = f64::NAN;
        let mut t_6648: f64 = f64::NAN;
        let mut t_2_9502: f64 = f64::NAN;
        o_6631 = (y_6630 * 128.0);
        H0_6633 = J_6629.h_.get();
        D0_6634 = J_6629.d_.get();
        p_6635 = J_6629.p_.get();
        V_6636 = J_6629.v_.get();
        M_6637 = J_6629.a_.get();
        lx_6638 = J_6629.lx_.get();
        ly_6639 = J_6629.ly_.get();
        e_6640 = (37 - 1);
        u_6641 = (if (y_6630 > 1.0) { ((128 * 2) as f64) } else { (y_6630 * 128.0) });
        dn_6642 = (if (((e_6640 as f64) - y_6630) > 1.0) { ((128 * 2) as f64) } else { (((e_6640 as f64) - y_6630) * 128.0) });
        x_6632 = 0;;
        'l1: while (x_6632 < 128) {
            j_6643 = (o_6631 + (x_6632 as f64));
            l_6644 = (if (x_6632 > 1) { 2 } else { x_6632 });
            r_6645 = (if (x_6632 < (128 - 2)) { 2 } else { ((128 - 1) - x_6632) });
            gx_6646 = ((H0_6633.getf((j_6643 + (r_6645 as f64))) - H0_6633.getf((j_6643 - (l_6644 as f64)))) * 0.15);
            gy_6647 = ((H0_6633.getf((j_6643 + dn_6642)) - H0_6633.getf((j_6643 - u_6641))) * 0.15);
            t_6648 = ((gx_6646 * (-lx_6638)) + (gy_6647 * (-ly_6639)));
            t_2_9502 = (t_6648 / m::sqrt(((1.0 + (gx_6646 * gx_6646)) + (gy_6647 * gy_6647))));;
            { let t0 = j_6643; let t1 = self.f_clamp_2_4((((0.58 + (t_2_9502 * 0.64)) + (((0.5 - (y_6630 / 30.0)) * p_6635.get(3)) * 0.62)) + ((((x_6632 - 60) as f64) * lx_6638) * 0.003)), 0, 0.999); V_6636.setf(t0, t1); };
            { let t2 = j_6643; let t3 = self.f_clamp_2_0(((D0_6634.getf(j_6643) * p_6635.get(2)) + 0.35), 0, 1); M_6637.setf(t2, t3); };
            x_6632 = x_6632 + 1;
        }
    }

    fn f_cfield_949(&self, S_6655: &R<S8>, k_6656: &R<S12>) {
        let mut y_6657: i64 = 0;
        let mut a_6658: R<S19> = <R<S19>>::u();
        let mut m_6659: f64 = f64::NAN;
        let mut y_2_9508: i64 = 0;
        m_6659 = (if (S_6655.d[11].get() < 22.0) { 4.0 } else { 2.2 });
        if !S_6655.fA_.get().some() {
            {  let t0 = self.f_cinit_947(); S_6655.fA_.set(t0); };
            {  let t1 = self.f_cinit_947(); S_6655.fB_.set(t1); };
            {  let t2 = self.f_cinit_947(); S_6655.fN_.set(t2); };
            (Arr::<R<S19>>::of(vec![S_6655.fA_.get(), S_6655.fB_.get()])).for_each(|b0_: R<S19>, b1_: i64| { let mut J_6660: R<S19> = b0_; let mut i_6661: i64 = b1_;         if (i_6661 != 0) {
            {  let t3 = S_6655.d[53].get(); let t4 = (t3 + 0.03); S_6655.d[53].set(t4);  };
        }
        self.f_cset_948(&S_6655, &k_6656, &J_6660);
        y_6657 = 0;;
        'l1: while (y_6657 < 37) {
            self.f_crow_945(&J_6660, (y_6657 as f64));
            y_6657 = y_6657 + 1;
        }
        y_2_9508 = 0;;
        'l2: while (y_2_9508 < 37) {
            self.f_ctone_946_0(&J_6660, y_2_9508);
            y_2_9508 = y_2_9508 + 1;
        }
 });
            self.f_cset_948(&S_6655, &k_6656, &S_6655.fN_.get());
            S_6655.d[13].set(0.0);;
            S_6655.d[14].set(0.5);;
        }
        {  let t5 = S_6655.d[14].get(); let t6 = (t5 + m_6659); S_6655.d[14].set(t6);  };
        'l3: while ((S_6655.d[13].get() < S_6655.d[14].get()) && (S_6655.d[13].get() < ((37 + 2) as f64))) {
            if (S_6655.d[13].get() < 37.0) {
                self.f_crow_945(&S_6655.fN_.get(), S_6655.d[13].get());
            }
            if (S_6655.d[13].get() > 1.0) {
                self.f_ctone_946_1(&S_6655.fN_.get(), (S_6655.d[13].get() - 2.0));
            }
            {  let t7 = S_6655.d[13].get(); let n_ = t7 + 1.0; S_6655.d[13].set(n_);  };
        }
        if (S_6655.d[14].get() >= ((37 + 4) as f64)) {
            a_6658 = S_6655.fA_.get();;
            S_6655.fA_.set(S_6655.fB_.get());;
            S_6655.fB_.set(S_6655.fN_.get());;
            S_6655.fN_.set(a_6658.clone());;
            S_6655.d[13].set(0.0);;
            S_6655.d[14].set(0.01);;
            self.f_cset_948(&S_6655, &k_6656, &S_6655.fN_.get());
        }
    }

    fn f_ramp24_952(&self, st_6690: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        let mut o_6691: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6692: i64 = 0;
        let mut t_6693: f64 = f64::NAN;
        let mut j_6694: i64 = 0;
        o_6691 = Arr::<Arr<f64>>::of(vec![]);
        i_6692 = 0;;
        'l1: while (i_6692 < 24) {
            t_6693 = (((i_6692 as f64) / 23.0) * ((st_6690.len() - 1) as f64));
            j_6694 = (st_6690.len() - 2).min(i64f(m::floor(t_6693)));
            let _ = o_6691.clone().push(self.f_mix_615(&st_6690.get(j_6694), &st_6690.get((j_6694 + 1)), (t_6693 - (j_6694 as f64))));
            i_6692 = i_6692 + 1;
        }
        return o_6691.clone();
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
        let mut x_2_7376: i64 = 0;
        let mut y_2_7377: i64 = 0;
        let mut c_2_7378: Arr<f64> = <Arr<f64>>::u();
        x_2_7376 = x_367;;
        y_2_7377 = y_368;;
        if (((((x_2_7376 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7376 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7377 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7377 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7378 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7377 * 128) + x_2_7376) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7378.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7378.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7378.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7378.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7378.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7378.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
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

    fn f_halo_953(&self, cx_6695: f64, cy_6696: f64, r_6697: f64, q_6698: &Arr<f64>, a_6699: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6695 = cx_6695;
        let mut cy_6696 = cy_6696;
        let mut n_6700: f64 = f64::NAN;
        let mut T_6701: Ta<f32> = <Ta<f32>>::u();
        let mut i_6702: i64 = 0;
        let mut j_6703: i64 = 0;
        let mut v_6704: i64 = 0;
        let mut p_6705: f64 = f64::NAN;
        let mut x0_6706: f64 = f64::NAN;
        let mut x1_6707: f64 = f64::NAN;
        let mut y1_6708: f64 = f64::NAN;
        let mut q0_6709: f64 = f64::NAN;
        let mut q1_6710: f64 = f64::NAN;
        let mut q2_6711: f64 = f64::NAN;
        let mut o_6712: f64 = f64::NAN;
        let mut q_2_9525: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9527: f64 = f64::NAN;
        let mut i_3_9529: f64 = f64::NAN;
        let mut v_2_9530: f64 = f64::NAN;
        let mut v_4_9532: f64 = f64::NAN;
        n_6700 = (r_6697 + 1.0);
        T_6701 = self.g_HT_6479.get(r_6697);
        if !T_6701.clone().some() {
            T_6701 = { let t0 = r_6697; let t1 = Ta::<f32>::new((n_6700 * n_6700)); self.g_HT_6479.set(t0, t1.clone()); t1 };;
            j_6703 = 0;;
            'l1: while ((j_6703 as f64) < n_6700) {
                i_6702 = 0;;
                'l2: while ((i_6702 as f64) < n_6700) {
                    'c2: {
                        v_6704 = ((i_6702 * i_6702) + (j_6703 * j_6703));;
                        if ((v_6704 as f64) >= (r_6697 * r_6697)) {
                            break 'c2;
                        }
                        v_2_9530 = (1.0 - (m::sqrt((v_6704 as f64)) / r_6697));;
                        T_6701.setf((((j_6703 as f64) * n_6700) + (i_6702 as f64)), (((v_2_9530 * (0.5 + (0.5 * v_2_9530))) * 1.5) / 255.0));;
                    }
                    i_6702 = i_6702 + 1;
                }
                j_6703 = j_6703 + 1;
            }
        }
        q_2_9525 = self.f_C_1(&q_6698);;
        cx_6695 = ((i32f(cx_6695) | i32i(0)) as f64);;
        cy_6696 = ((i32f(cy_6696) | i32i(0)) as f64);;
        q0_6709 = (q_2_9525.get(0) * a_6699);
        q1_6710 = (q_2_9525.get(1) * a_6699);
        q2_6711 = (q_2_9525.get(2) * a_6699);
        x0_6706 = m::max((-r_6697), (-cx_6695));;
        x1_6707 = m::min(r_6697, (((128 - 1) as f64) - cx_6695));;
        y1_6708 = m::min(r_6697, (((64 - 1) as f64) - cy_6696));;
        j_3_9527 = m::max((-r_6697), (-cy_6696));;
        'l3: while (j_3_9527 <= y1_6708) {
            o_6712 = ((if (j_3_9527 < 0.0) { (-j_3_9527) } else { j_3_9527 }) * n_6700);
            p_6705 = (((((cy_6696 + j_3_9527) * 128.0) + cx_6695) + x0_6706) * 3.0);;
            i_3_9529 = x0_6706;;
            'l4: while (i_3_9529 <= x1_6707) {
                'c4: {
                    v_4_9532 = T_6701.getf((o_6712 + (if (i_3_9529 < 0.0) { (-i_3_9529) } else { i_3_9529 })));;
                    if (v_4_9532 == 0.0) {
                        break 'c4;
                    }
                    { let t2 = p_6705; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((((255 - l_g_fb_5.getif(p_6705)) as f64) * q0_6709) * v_4_9532)); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (p_6705 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((((255 - l_g_fb_5.getif((p_6705 + 1.0))) as f64) * q1_6710) * v_4_9532)); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (p_6705 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((((255 - l_g_fb_5.getif((p_6705 + 2.0))) as f64) * q2_6711) * v_4_9532)); l_g_fb_5.setf(t8, t10);  };
                }
                i_3_9529 = i_3_9529 + 1.0; p_6705 = (p_6705 + 3.0);;
            }
            j_3_9527 = j_3_9527 + 1.0;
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
        let mut q_2_8703: Arr<f64> = <Arr<f64>>::u();
        rr_4171 = (((r_4168 * r_4168) as f64) + ((r_4168 as f64) * 0.6));
        q_2_8703 = self.f_C_1(&q_4169);;
        j_4173 = (-r_4168);;
        'l1: while (j_4173 <= r_4168) {
            i_4172 = (-r_4168);;
            'l2: while (i_4172 <= r_4168) {
                if ((((i_4172 * i_4172) + (j_4173 * j_4173)) as f64) <= rr_4171) {
                    self.f_px_616_0((cx_4166 + i_4172), (cy_4167 + j_4173), &q_2_8703, a_4170);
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
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_0(&self, x_4156: i64, y_4157: i64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_0(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_cshade_951(&self, S_6662: &R<S8>, R_6663: &Arr<Arr<f64>>, lf_6664: f64, g_6665: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6666: f64 = f64::NAN;
        let mut a_6667: R<S19> = <R<S19>>::u();
        let mut b_6668: R<S19> = <R<S19>>::u();
        let mut av_6669: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6670: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6671: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6672: Ta<f32> = <Ta<f32>>::u();
        let mut i_6673: i64 = 0;
        let mut n_6674: i64 = 0;
        let mut j_6675: i64 = 0;
        let mut v_6676: f64 = f64::NAN;
        let mut z_6677: f64 = f64::NAN;
        let mut q_6678: Arr<f64> = <Arr<f64>>::u();
        let mut h_6679: f64 = f64::NAN;
        let mut x_6680: i64 = 0;
        let mut y_6681: i64 = 0;
        let mut dx_6682: f64 = f64::NAN;
        let mut dy_6683: f64 = f64::NAN;
        let mut a0_6684: f64 = f64::NAN;
        let mut a1_6685: f64 = f64::NAN;
        let mut a2_6686: f64 = f64::NAN;
        let mut fl_6687: bool = false;
        let mut lx_6688: f64 = f64::NAN;
        let mut ly_6689: f64 = f64::NAN;
        let mut h_2_9521: f64 = f64::NAN;
        f_6666 = m::min(1.0, (S_6662.d[14].get() / ((37 + 4) as f64)));
        a_6667 = S_6662.fA_.get();
        b_6668 = S_6662.fB_.get();
        av_6669 = a_6667.v_.get();
        bv_6670 = b_6668.v_.get();
        aa_6671 = a_6667.a_.get();
        ba_6672 = b_6668.a_.get();
        i_6673 = 0;
        n_6674 = (37 * 128);
        j_6675 = 0;
        fl_6687 = (lf_6664 > 0.01);
        lx_6688 = S_6662.d[40].get();
        ly_6689 = S_6662.d[41].get();
        'l1: while (i_6673 < n_6674) {
            'c1: {
                v_6676 = (aa_6671.get(i_6673) + ((ba_6672.get(i_6673) - aa_6671.get(i_6673)) * f_6666));;
                if (v_6676 < 0.03) {
                    break 'c1;
                }
                z_6677 = (av_6669.get(i_6673) + ((bv_6670.get(i_6673) - av_6669.get(i_6673)) * f_6666));;
                q_6678 = R_6663.get((i32f((z_6677 * 24.0)) | i32i(0)));;
                a0_6684 = q_6678.get(0);;
                a1_6685 = q_6678.get(1);;
                a2_6686 = q_6678.get(2);;
                if fl_6687 {
                    x_6680 = (i32i(i_6673) & i32i(127));;
                    y_6681 = (i32i(i_6673) >> (7 & 31));;
                    dx_6682 = ((x_6680 as f64) - lx_6688);;
                    dy_6683 = ((y_6681 as f64) - ly_6689);;
                    h_6679 = (1.0 - (((dx_6682 * dx_6682) + ((dy_6683 * dy_6683) * 1.6)) / 560.0));;
                    h_2_9521 = (if (h_6679 > 0.0) { (((h_6679 * h_6679) * lf_6664) * (0.3 + (0.95 * z_6677))) } else { 0.0 });;
                    if (h_2_9521 > 0.94) {
                        h_2_9521 = 0.94;;
                    }
                    a0_6684 = (a0_6684 + ((g_6665.get(0) - a0_6684) * h_2_9521));;
                    a1_6685 = (a1_6685 + ((g_6665.get(1) - a1_6685) * h_2_9521));;
                    a2_6686 = (a2_6686 + ((g_6665.get(2) - a2_6686) * h_2_9521));;
                }
                { let t0 = j_6675; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6684 - (l_g_fb_5.geti(j_6675) as f64)) * v_6676)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6675 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6685 - (l_g_fb_5.geti((j_6675 + 1)) as f64)) * v_6676)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6675 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6686 - (l_g_fb_5.geti((j_6675 + 2)) as f64)) * v_6676)); l_g_fb_5.set(t6, t8);  };
            }
            i_6673 = i_6673 + 1; j_6675 = (j_6675 + 3);;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S20>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8611: f64 = f64::NAN;
        let mut u_4_8613: f64 = f64::NAN;
        let mut n_2_8615: i64 = 0;
        let mut n_3_8616: i64 = 0;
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
                n_2_8615 = 0;;
                'l3: while (n_2_8615 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8615), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8615) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8615) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8615) * hw_3877[2])));;
                    n_2_8615 = n_2_8615 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8611 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8611)) + (self.f_lum_601(&b_3886) * u_2_8611)));;
                    n_3_8616 = 0;;
                    'l4: while (n_3_8616 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8616) * (1.0 - u_2_8611)) + (b_3886.get(n_3_8616) * u_2_8611)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8616); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8616))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8616 = n_3_8616 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8613 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8613)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8613)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8613)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S20>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S22> = <R<S22>>::u();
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
        let mut q_2_8598: f64 = f64::NAN;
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
                    q_2_8598 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8598) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8598 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8598 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8598 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8598) * a_3862) + (H_3849.getf((q_2_8598 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8598 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8598 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8598) * a_3862) + (U_3850.getf((q_2_8598 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8598 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8598 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S20>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S20>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S22> = <R<S22>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S20>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S20>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S22> = <R<S22>>::u();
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
        let mut lean_2_8634: f64 = f64::NAN;
        let mut run_2_8635: i64 = 0;
        let mut x_3_8637: i64 = 0;
        let mut k_3_8639: i64 = 0;
        let mut k_4_8640: f64 = f64::NAN;
        let mut k_5_8641: i64 = 0;
        let mut k_6_8642: i64 = 0;
        let mut k_7_8643: i64 = 0;
        let mut y0_3_8645: f64 = f64::NAN;
        let mut g_3_8647: f64 = f64::NAN;
        let mut n_3_8649: f64 = f64::NAN;
        let mut y_3_8652: f64 = f64::NAN;
        let mut y_4_8653: i64 = 0;
        let mut v_3_8655: f64 = f64::NAN;
        let mut v_4_8656: f64 = f64::NAN;
        let mut xx_2_8657: f64 = f64::NAN;
        let mut d_2_8658: i64 = 0;
        let mut i_3_8660: i64 = 0;
        let mut bn_3_8662: i64 = 0;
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
        x_3_8637 = best_3939;;
        k_3_8639 = (x_3_8637 - X_3915);;
        y0_3_8645 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8639) as f64));;
        g_3_8647 = self.f_gnd_603_0(&f_3914, x_3_8637);;
        f_3914.bx_.set((x_3_8637 as f64));;
        f_3914.by_.set(y0_3_8645);;
        n_3_8649 = (g_3_8647 - y0_3_8645);;
        lean_2_8634 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8655 = 0.0;;
        run_2_8635 = 0;;
        xx_3941 = (x_3_8637 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8652 = (y0_3_8645 - 3.0);;
        'l3: while (y_3_8652 < g_3_8647) {
            if ({ let o_ = run_2_8635; run_2_8635 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8637 as f64))) > (3.0 + (n_3_8649 * 0.2))) { (if (xx_3941 > (x_3_8637 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8640 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8655 = (((d_3928 as f64) * (if (k_4_8640 < 0.3) { 0.2 } else { (if (k_4_8640 < 0.65) { 0.5 } else { (if (k_4_8640 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8634);;
                run_2_8635 = (if ((v_3_8655 * v_3_8655) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8655), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8641 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8652, (if (y_3_8652 < y0_3_8645) { (0.35 + (0.2 * ((y_3_8652 - y0_3_8645) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8641 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8641 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8641) {
                    self.f_put_606(bn_3932, y_3_8652, (if (y_3_8652 < y0_3_8645) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8641 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8652, v_3_8655]);
            y_3_8652 = y_3_8652 + 1.0;
        }
        bn_3_8662 = (if (n_3_8649 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8660 = 0;;
        'l5: while (i_3_8660 < bn_3_8662) {
            'c5: {
                k_6_8642 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8660 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8662 as f64))) * n_3_8649))));;
                if (k_6_8642 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8642)[0];;
                by_3934 = S_3937.at(k_6_8642)[1];;
                d_2_8658 = (if ((i_3_8660 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8658 = (-d_2_8658);;
                }
                len_3935 = m::min(((g_3_8647 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8649)))) as f64));;
                v_4_8656 = ((d_2_8658 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8657 = (bx_3933 + (d_2_8658 as f64));;
                y_4_8653 = 1;;
                'l6: while ((y_4_8653 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8657)), (by_3934 + (y_4_8653 as f64)), (0.72 - ((0.5 * (y_4_8653 as f64)) / len_3935)), &f_3914);
                    k_7_8643 = i64f(m::round(xx_2_8657));;
                    xx_2_8657 = (xx_2_8657 + (v_4_8656 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8657)) - k_7_8643)).abs() > 1) && ((y_4_8653 as f64) < len_3935)) {
                        self.f_put_606((k_7_8643 + d_2_8658), (by_3934 + (y_4_8653 as f64)), (0.66 - ((0.5 * (y_4_8653 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8653 = y_4_8653 + 1;
                }
            }
            i_3_8660 = i_3_8660 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S20>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7361: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7361 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7361; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7361) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7361 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7361 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7361 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7361 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S20>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8670: f64 = f64::NAN;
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
                    q_2_8670 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8670)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8670)), (hb_3965 + ((246.0 - hb_3965) * q_2_8670)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S20>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S22> = <R<S22>>::u();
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
        let mut E_4005: R<S23> = <R<S23>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8672: f64 = f64::NAN;
        let mut R_2_8673: f64 = f64::NAN;
        let mut x_3_8676: f64 = f64::NAN;
        let mut x_4_8677: f64 = f64::NAN;
        let mut v_3_8679: f64 = f64::NAN;
        let mut v_4_8680: f64 = f64::NAN;
        let mut v_5_8681: f64 = f64::NAN;
        let mut v_6_8682: f64 = f64::NAN;
        let mut v_7_8683: f64 = f64::NAN;
        let mut v_8_8684: f64 = f64::NAN;
        let mut y_3_8686: f64 = f64::NAN;
        let mut y_4_8687: f64 = f64::NAN;
        let mut E_2_8689: R<S23> = <R<S23>>::u();
        let mut q_2_8690: f64 = f64::NAN;
        let mut p_3_8692: f64 = f64::NAN;
        let mut j_3_8695: f64 = f64::NAN;
        let mut i_3_8699: f64 = f64::NAN;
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
            R_2_8673 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8679 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8673);;
                if (v_3_8679 > 0.0) {
                    v_3_8679 = (v_3_8679 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8679) * v_3_8679)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8686 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8686 < h_3985) && ((y_3_8686 + Y_3987) < f_3974.y1_.get())) && ((y_3_8686 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8686 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8676 = xa_4000;;
            'l4: while (x_3_8676 < xb_4001) {
                'c4: {
                    e_2_8672 = 0.0;;
                    if ((x_3_8676 < 0.0) || (x_3_8676 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8676 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8676 < 0.0) { (((y_3_8686 * L_4006) - 1.0) - x_3_8676) } else { (((y_3_8686 * M_4007) + x_3_8676) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8672 = E_4005.m_.r().getf((if (x_3_8676 < 0.0) { (-1.0 - x_3_8676) } else { (x_3_8676 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8686 * w_3984) + x_3_8676);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8676 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8676));;
                            } else {
                                if (x_3_8676 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8676 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8686 + Y_3987) * bw_3976) + x_3_8676) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8680 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8672 != 0.0) {
                        v_4_8680 = (v_4_8680 + ((E_4005.v_.r().getf(q_3997) - v_4_8680) * e_2_8672));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8676 + 50.0)) * m_3982.gy_.r().getf(y_3_8686));;
                        v_4_8680 = (v_4_8680 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8680))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8681 = ((((i64f(m::floor(((v_4_8680 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8681 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8681 = 7.99;;
                        }
                        k_3996 = (v_5_8681 - ((i32f(v_5_8681) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8681) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8680) | i32i(0));;
                        v_4_8680 = (v_4_8680 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8680 } else { (if (v_4_8680 > 0.68) { ((v_4_8680 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8682 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8682 = (v_6_8682 + ((hz_4010.get(0) - v_6_8682) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8682 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8683 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8683 = (v_7_8683 + ((hz_4010.get(1) - v_7_8683) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8683 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8684 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8684 = (v_8_8684 + ((hz_4010.get(2) - v_8_8684) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8684 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8676 = x_3_8676 + 1.0;
            }
            y_3_8686 = y_3_8686 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8687 = f_3974.y0_.get();;
            'l5: while (y_4_8687 < Y_3987) {
                x_4_8677 = f_3974.x0_.get();;
                'l6: while (x_4_8677 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8692 = (x_4_8677 - (X_3986 as f64));;
                        if ((p_3_8692 < (-L_4006)) || (p_3_8692 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8692 < 0.0) || (p_3_8692 >= w_3984)) {
                            E_2_8689 = m_3982.en_.r().get((if (p_3_8692 < 0.0) { 0 } else { 1 }));;
                            q_2_8690 = (if (p_3_8692 < 0.0) { (-1.0 - p_3_8692) } else { (p_3_8692 - w_3984) });;
                            if ((E_2_8689.k_.r().getf(q_2_8690) * m_3982.a_.r().get(E_2_8689.p_.r().getif(q_2_8690))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8692) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8695 = (((y_4_8687 * bw_3976) + x_4_8677) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8695 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8699 = (((Y_3987 * bw_3976) + x_4_8677) * 3.0);;
                        buf_3975.setif(j_3_8695, buf_3975.getif(i_3_8699));;
                        buf_3975.setif((j_3_8695 + 1.0), buf_3975.getif((i_3_8699 + 1.0)));;
                        buf_3975.setif((j_3_8695 + 2.0), buf_3975.getif((i_3_8699 + 2.0)));;
                    }
                    x_4_8677 = x_4_8677 + 1.0;
                }
                y_4_8687 = y_4_8687 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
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

    fn f_bow_1004(&self, S_7244: &R<S8>, k_7245: &R<S12>, v_7246: f64) {
        let mut x_7247: i64 = 0;
        let mut y_7248: i64 = 0;
        let mut r_7249: f64 = f64::NAN;
        y_7248 = 0;;
        'l1: while (y_7248 < 38) {
            x_7247 = 30;;
            'l2: while (x_7247 < 128) {
                r_7249 = m::sqrt(((((x_7247 - 92) * (x_7247 - 92)) + ((y_7248 - 56) * (y_7248 - 56))) as f64));;
                if ((r_7249 < 52.0) && (r_7249 >= 45.0)) {
                    self.f_px_616_1(x_7247, y_7248, self.g_RBQ_6579.get(5.min((i32f((((52.0 - r_7249) / 7.0) * 6.0)) | i32i(0)))), ((0.5 * v_7246) * m::min(m::min(1.0, ((52.0 - r_7249) * 1.2)), ((r_7249 - 44.4) * 1.2))));
                }
                x_7247 = x_7247 + 1;
            }
            y_7248 = y_7248 + 1;
        }
    }

    fn f_heavens_1005(&self, k_7250: &R<S12>, S_7251: &R<S8>, Q_7252: &Arr<Arr<f64>>, lf_7253: f64) {
        let mut w_7254: Ta<f64> = <Ta<f64>>::u();
        let mut y_7255: i64 = 0;
        let mut q_7256: Arr<f64> = <Arr<f64>>::u();
        let mut v_7257: f64 = f64::NAN;
        let mut R_7258: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s3_7259: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut st_7260: f64 = f64::NAN;
        let mut y_2_9770: i64 = 0;
        let mut v_2_9771: f64 = f64::NAN;
        let mut v_3_9772: f64 = f64::NAN;
        let mut q_3_9774: Arr<f64> = <Arr<f64>>::u();
        w_7254 = S_7251.w_.get();
        R_7258 = self.f_ramp24_952(&Arr::<Arr<f64>>::of(vec![Q_7252.get(3), Q_7252.get(4), Q_7252.get(5), Q_7252.get(6)]));
        s3_7259 = Arr::<Arr<f64>>::of(vec![Q_7252.get(0), Q_7252.get(1), Q_7252.get(2)]);
        st_7260 = (1.0 - self.f_smooth01_150(w_7254.get(10), 0.0, 0.5));
        y_7255 = 0;;
        'l1: while (y_7255 < (37 + 1)) {
            self.f_row_645(y_7255, &self.f_g3_646(&s3_7259, m::pow(((y_7255 as f64) / 37.0), 1.15)));
            y_7255 = y_7255 + 1;
        }
        if (k_7250.nW_.get() > 0.02) {
            {  let t0 = {  let t1 = {  let t2 = {  let t3 = false; k_7250.cloudy_.set(t3); t3 }; k_7250.snow_.set(t2); t2 }; k_7250.rain_.set(t1); t1 }; k_7250.storm_.set(t0); };
            self.f_wStars_91(&k_7250, 0, 28, 50, 31, (((((w_7254.get(0) + w_7254.get(1)) + w_7254.get(2)) + (w_7254.get(7) * 0.6)) + (w_7254.get(10) * 0.5)) * k_7250.nW_.get()));
        }
        v_7257 = ((k_7250.k1_.get() + ((w_7254.get(4) * 0.4) * k_7250.uW_.get())) * (1.0 - (0.5 * w_7254.get(10))));;
        if (v_7257 > 0.02) {
            q_7256 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_7252.get(6), 0.35);;
            self.f_halo_953(49.0, 31.0, 46.0, &q_7256, (0.42 * v_7257));
            self.f_halo_953(49.0, 31.0, 18.0, &q_7256, (0.5 * v_7257));
            v_2_9771 = ((k_7250.uW_.get() * k_7250.sunv_.get()) * st_7260);;
            if (v_2_9771 > 0.03) {
                self.f_disc_620_0(49, i64f(m::round((31.0 + (14.0 * k_7250.nW_.get())))), 5, &Arr::of(vec![255.0, 242.0, 192.0]), m::min(1.0, (v_2_9771 * 1.3)));
            }
        }
        v_3_9772 = ((k_7250.moov_.get() * k_7250.nW_.get()) * st_7260);;
        if (v_3_9772 > 0.02) {
            y_2_9770 = i64f(m::round(S_7251.d[42].get()));;
            self.f_halo_953(((49 + 3) as f64), (y_2_9770 as f64), 34.0, &Arr::of(vec![140.0, 164.0, 232.0]), (0.55 * v_3_9772));
            self.f_disc_620_0((49 + 3), y_2_9770, 5, &Arr::of(vec![251.0, 240.0, 208.0]), v_3_9772);
            q_3_9774 = Arr::of(vec![220.0, 208.0, 184.0]);;
            self.f_hl_618_0(49, (y_2_9770 - 2), 3, &q_3_9774, v_3_9772);
            self.f_hl_618_0(49, (y_2_9770 - 1), 2, &q_3_9774, v_3_9772);
            self.f_hl_618_0((49 + 3), (y_2_9770 + 2), 3, &q_3_9774, v_3_9772);
            self.f_px_616_0((49 + 5), (y_2_9770 - 3), &q_3_9774, v_3_9772);
        }
        self.f_cshade_951(&S_7251, &R_7258, ((lf_7253 * w_7254.get(11)) * 0.7), &k_7250.gq_.get());
        if tr(S_7251.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7251.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7250.dw_.get(), k_7250.uW_.get(), k_7250.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7252.get(0), Q_7252.get(1), Q_7252.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (S_7251.d[6].get() > 0.01) {
            self.f_bow_1004(&S_7251, &k_7250, self.f_smooth01_150(S_7251.d[6].get(), 0.0, 1.0));
        }
    }

    fn f_paint_963(&self, k_6759: &R<S12>, S_6760: &R<S8>, Q_6761: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_WB_6503 = self.g_WB_6503.sl();
        let mut i_6762: i64 = 0;
        let mut j_6763: i64 = 0;
        let mut m_6764: i64 = 0;
        let mut q_6765: Arr<f64> = <Arr<f64>>::u();
        let mut x_6766: i64 = 0;
        let mut y_6767: i64 = 0;
        let mut a_6768: f64 = f64::NAN;
        let mut r_6769: f64 = f64::NAN;
        let mut g_6770: f64 = f64::NAN;
        let mut b_6771: f64 = f64::NAN;
        let mut z_6772: f64 = f64::NAN;
        let mut sc_6773: Arr<f64> = <Arr<f64>>::u();
        let mut sq_6774: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6775: f64 = f64::NAN;
        let mut hp_6776: f64 = f64::NAN;
        let mut hz_6777: Arr<f64> = <Arr<f64>>::u();
        let mut T3L_6778: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut T4L_6779: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut w11_6780: f64 = f64::NAN;
        let mut hi_6781: Arr<f64> = <Arr<f64>>::u();
        let mut fg1_6782: Arr<f64> = <Arr<f64>>::u();
        let mut fg2_6783: Arr<f64> = <Arr<f64>>::u();
        let mut fg3_6784: Arr<f64> = <Arr<f64>>::u();
        let mut pal_6785: Arr<f64> = <Arr<f64>>::u();
        let mut L1_6786: Arr<f64> = <Arr<f64>>::u();
        let mut L2_6787: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6788: Arr<f64> = <Arr<f64>>::u();
        let mut pth_6789: Arr<f64> = <Arr<f64>>::u();
        let mut pud_6790: Arr<f64> = <Arr<f64>>::u();
        let mut pal_2_9558: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_3_9565: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9566: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9567: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9568: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9569: Arr<f64> = <Arr<f64>>::u();
        let mut q_8_9570: Arr<f64> = <Arr<f64>>::u();
        let mut z_3_9575: i64 = 0;
        let mut z_4_9576: f64 = f64::NAN;
        let mut z_5_9577: f64 = f64::NAN;
        sc_6773 = k_6759.sc_.get();
        sq_6774 = k_6759.sq_.get();
        cv_6775 = S_6760.d[10].get();
        hp_6776 = S_6760.d[27].get();
        hz_6777 = Q_6761.get(2);
        w11_6780 = S_6760.w_.r().get(11);
        hi_6781 = self.f_mix_615(&self.f_mix_615(&Q_6761.get(9), &Arr::of(vec![255.0, 252.0, 208.0]), ((0.35 * k_6759.dw_.get()) + 0.12)), &Arr::of(vec![216.0, 236.0, 216.0]), (0.5 * m::min(1.0, (w11_6780 + (S_6760.w_.r().get(2) * 0.4)))));
        fg1_6782 = self.f_mix_615(&Q_6761.get(14), &Q_6761.get(12), 0.42);
        fg2_6783 = self.f_mix_615(&Q_6761.get(15), &Q_6761.get(10), 0.6);
        fg3_6784 = self.f_mix_615(&Q_6761.get(11), &Q_6761.get(10), 0.4);
        pal_6785 = Arr::<f64>::of(vec![]);
        L1_6786 = self.f_mix_615(&Q_6761.get(7), &hz_6777, 0.3);
        L2_6787 = self.f_mix_615(&Q_6761.get(8), &hz_6777, 0.08);
        s2_6788 = self.f_mix_615(&sc_6773, &sq_6774, 0.6);
        pth_6789 = self.f_mix_615(&Q_6761.get(12), &Q_6761.get(14), 0.25);
        pud_6790 = self.f_mix_615(&self.f_mix_615(&Q_6761.get(2), &Q_6761.get(1), 0.5), &Q_6761.get(16), 0.4);
        T3L_6778 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_6761.get(9), &Q_6761.get(10), 0.4), self.f_mix_615(&Q_6761.get(10), &Q_6761.get(11), 0.15), Q_6761.get(11), self.f_mix_615(&Q_6761.get(12), &Q_6761.get(13), 0.3), Q_6761.get(13)]);;
        T4L_6779 = Arr::<Arr<f64>>::of(vec![Q_6761.get(9), self.f_mix_615(&Q_6761.get(10), &Q_6761.get(9), 0.2), self.f_mix_615(&Q_6761.get(11), &Q_6761.get(10), 0.25), Q_6761.get(12), self.f_mix_615(&Q_6761.get(13), &Q_6761.get(12), 0.25)]);;
        if (cv_6775 > 0.02) {
            L1_6786 = self.f_mix_615(&L1_6786, &self.f_mix_615(&sc_6773, &L1_6786, 0.45), cv_6775);;
            L2_6787 = self.f_mix_615(&L2_6787, &self.f_mix_615(&sc_6773, &L2_6787, 0.35), cv_6775);;
        }
        y_6767 = 24;;
        'l1: while (y_6767 < 64) {
            a_6768 = (if ((y_6767 > 34) && (y_6767 < 48)) { ((((48 - y_6767) as f64) / 14.0) * 0.2) } else { 0.0 });;
            x_6766 = 0;; i_6762 = (y_6767 * 128);;
            'l2: while (x_6766 < 128) {
                'c2: {
                    m_6764 = self.g_GT_6482.r().geti(i_6762);;
                    if !(m_6764 != 0) {
                        break 'c2;
                    }
                    j_6763 = (i_6762 * 3);;
                    if ((m_6764 == 1) || (m_6764 == 2)) {
                        q_6765 = (if (m_6764 == 1) { L1_6786.clone() } else { L2_6787.clone() });;
                        l_g_fb_5.set(j_6763, q_6765.get(0));;
                        l_g_fb_5.set((j_6763 + 1), q_6765.get(1));;
                        l_g_fb_5.set((j_6763 + 2), q_6765.get(2));;
                        break 'c2;
                    }
                    if (m_6764 < 5) {
                        pal_2_9558 = (if (m_6764 == 3) { T3L_6778.clone() } else { T4L_6779.clone() });;
                        q_3_9565 = pal_2_9558.get(self.g_GP_6483.r().geti(i_6762));;
                        r_6769 = q_3_9565.get(0);;
                        g_6770 = q_3_9565.get(1);;
                        b_6771 = q_3_9565.get(2);;
                        if (self.g_GP_6483.r().geti(i_6762) < 2) {
                            z_6772 = l_g_WB_6503.get(self.g_GU_6487.r().geti(i_6762));;
                            if (z_6772 > 0.02) {
                                r_6769 = (r_6769 + ((hi_6781.get(0) - r_6769) * z_6772));;
                                g_6770 = (g_6770 + ((hi_6781.get(1) - g_6770) * z_6772));;
                                b_6771 = (b_6771 + ((hi_6781.get(2) - b_6771) * z_6772));;
                            }
                        }
                        z_3_9575 = self.g_GP_6483.r().geti(i_6762);;
                        if ((cv_6775 > 0.02) && ((cv_6775 * 1.25) > ((self.g_GS_6485.r().get(i_6762) * 0.9) + (if (z_3_9575 == 2) { 0.86 } else { (if (z_3_9575 == 4) { 0.4 } else { 0.02 }) })))) {
                            q_4_9566 = (if (z_3_9575 > 2) { (if (z_3_9575 == 3) { sc_6773.clone() } else { sq_6774.clone() }) } else { (if (m_6764 == 4) { sc_6773.clone() } else { s2_6788.clone() }) });;
                            r_6769 = q_4_9566.get(0);;
                            g_6770 = q_4_9566.get(1);;
                            b_6771 = q_4_9566.get(2);;
                        } else {
                            if (((hp_6776 > 0.02) && (z_3_9575 != 2)) && ((hp_6776 * 0.62) > self.g_GS_6485.r().get(i_6762))) {
                                r_6769 = sc_6773.get(0);;
                                g_6770 = sc_6773.get(1);;
                                b_6771 = sc_6773.get(2);;
                            }
                        }
                    } else {
                        if (m_6764 > 6) {
                            q_5_9567 = (if (m_6764 == 7) { fg1_6782.clone() } else { (if (m_6764 == 8) { fg2_6783.clone() } else { fg3_6784.clone() }) });;
                            r_6769 = q_5_9567.get(0);;
                            g_6770 = q_5_9567.get(1);;
                            b_6771 = q_5_9567.get(2);;
                            if ((cv_6775 > 0.02) && (cv_6775 > (self.g_GS_6485.r().get(i_6762) + (if (m_6764 == 9) { 0.6 } else { 0.1 })))) {
                                q_6_9568 = (if (m_6764 == 8) { sq_6774.clone() } else { sc_6773.clone() });;
                                r_6769 = q_6_9568.get(0);;
                                g_6770 = q_6_9568.get(1);;
                                b_6771 = q_6_9568.get(2);;
                            } else {
                                if ((hp_6776 > 0.02) && ((hp_6776 * 0.7) > self.g_GS_6485.r().get(i_6762))) {
                                    r_6769 = sc_6773.get(0);;
                                    g_6770 = sc_6773.get(1);;
                                    b_6771 = sc_6773.get(2);;
                                }
                            }
                        } else {
                            if (m_6764 == 6) {
                                r_6769 = pth_6789.get(0);;
                                g_6770 = pth_6789.get(1);;
                                b_6771 = pth_6789.get(2);;
                                if ((cv_6775 > 0.02) && (cv_6775 > ((self.g_GS_6485.r().get(i_6762) * 0.7) + 0.2))) {
                                    r_6769 = sq_6774.get(0);;
                                    g_6770 = sq_6774.get(1);;
                                    b_6771 = sq_6774.get(2);;
                                }
                            } else {
                                z_4_9576 = self.g_GX_6488.r().get(i_6762);;
                                q_7_9569 = (if (z_4_9576 > 0.56) { Q_6761.get(14) } else { (if (z_4_9576 > 0.36) { k_6759.md_.get() } else { Q_6761.get(15) }) });;
                                r_6769 = q_7_9569.get(0);;
                                g_6770 = q_7_9569.get(1);;
                                b_6771 = q_7_9569.get(2);;
                                z_5_9577 = (l_g_WB_6503.get(self.g_GU_6487.r().geti(i_6762)) * 0.8);;
                                if (z_5_9577 > 0.02) {
                                    r_6769 = (r_6769 + ((hi_6781.get(0) - r_6769) * z_5_9577));;
                                    g_6770 = (g_6770 + ((hi_6781.get(1) - g_6770) * z_5_9577));;
                                    b_6771 = (b_6771 + ((hi_6781.get(2) - b_6771) * z_5_9577));;
                                }
                                if (((S_6760.d[55].get() > 0.1) && (y_6767 > 46)) && (self.g_GW_6486.r().get(i_6762) < (0.12 + (0.2 * S_6760.d[55].get())))) {
                                    r_6769 = (r_6769 + ((pud_6790.get(0) - r_6769) * 0.8));;
                                    g_6770 = (g_6770 + ((pud_6790.get(1) - g_6770) * 0.8));;
                                    b_6771 = (b_6771 + ((pud_6790.get(2) - b_6771) * 0.8));;
                                }
                                if ((cv_6775 > 0.02) && ((cv_6775 * 1.25) > (self.g_GS_6485.r().get(i_6762) + 0.08))) {
                                    q_8_9570 = (if (self.g_GX_6488.r().get(i_6762) < 0.3) { sq_6774.clone() } else { sc_6773.clone() });;
                                    r_6769 = q_8_9570.get(0);;
                                    g_6770 = q_8_9570.get(1);;
                                    b_6771 = q_8_9570.get(2);;
                                } else {
                                    if ((hp_6776 > 0.02) && ((hp_6776 * 0.85) > self.g_GS_6485.r().get(i_6762))) {
                                        r_6769 = sc_6773.get(0);;
                                        g_6770 = sc_6773.get(1);;
                                        b_6771 = sc_6773.get(2);;
                                    }
                                }
                            }
                        }
                    }
                    if (a_6768 > 0.0) {
                        r_6769 = (r_6769 + ((hz_6777.get(0) - r_6769) * a_6768));;
                        g_6770 = (g_6770 + ((hz_6777.get(1) - g_6770) * a_6768));;
                        b_6771 = (b_6771 + ((hz_6777.get(2) - b_6771) * a_6768));;
                    }
                    l_g_fb_5.set(j_6763, r_6769);;
                    l_g_fb_5.set((j_6763 + 1), g_6770);;
                    l_g_fb_5.set((j_6763 + 2), b_6771);;
                }
                x_6766 = x_6766 + 1; i_6762 = i_6762 + 1;
            }
            y_6767 = y_6767 + 1;
        }
    }

    fn f_river_964(&self, k_6791: &R<S12>, S_6792: &R<S8>, Q_6793: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6794: i64 = 0;
        let mut y_6795: i64 = 0;
        let mut i_6796: i64 = 0;
        let mut j_6797: i64 = 0;
        let mut z_6798: f64 = f64::NAN;
        let mut s_6799: f64 = f64::NAN;
        let mut q_6800: Arr<f64> = <Arr<f64>>::u();
        let mut r_6801: f64 = f64::NAN;
        let mut g_6802: f64 = f64::NAN;
        let mut b_6803: f64 = f64::NAN;
        let mut lv_6804: f64 = f64::NAN;
        let mut dp_6805: f64 = f64::NAN;
        let mut c_6806: f64 = f64::NAN;
        let mut w_6807: f64 = f64::NAN;
        let mut u_6808: f64 = f64::NAN;
        let mut lt_6809: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6810: Arr<f64> = <Arr<f64>>::u();
        let mut bk0_6811: Arr<f64> = <Arr<f64>>::u();
        let mut pth_6812: f64 = f64::NAN;
        let mut pc_6813: Arr<f64> = <Arr<f64>>::u();
        let mut ice_6814: f64 = f64::NAN;
        let mut fw_6815: f64 = f64::NAN;
        let mut t_6816: f64 = f64::NAN;
        let mut fm_6817: Arr<f64> = <Arr<f64>>::u();
        let mut s_2_9587: f64 = f64::NAN;
        let mut s_3_9588: f64 = f64::NAN;
        let mut s_4_9589: f64 = f64::NAN;
        let mut s_5_9590: f64 = f64::NAN;
        let mut s_6_9591: f64 = f64::NAN;
        let mut q_2_9596: Arr<f64> = <Arr<f64>>::u();
        lt_6809 = self.f_mix_615(&Q_6793.get(16), &Q_6793.get(2), 0.55);
        dk_6810 = self.f_mix_615(&Q_6793.get(16), &Q_6793.get(17), 0.42);
        bk0_6811 = self.f_mix_615(&Q_6793.get(15), &Q_6793.get(17), 0.45);
        pth_6812 = m::max(k_6791.k1_.get(), (k_6791.k2_.get() * 0.9));
        pc_6813 = (if (k_6791.k1_.get() > k_6791.k2_.get()) { k_6791.gold_.get() } else { self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])) });
        ice_6814 = S_6792.d[10].get();
        fw_6815 = S_6792.d[20].get();
        t_6816 = S_6792.d[17].get();
        fm_6817 = self.f_mix_615(&Q_6793.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 + (0.2 * k_6791.dw_.get())));
        y_6795 = 37;;
        'l1: while (y_6795 < 64) {
            lv_6804 = (fw_6815 * (0.6 + (((y_6795 - 37) as f64) * 0.8)));;
            c_6806 = self.f_rv_955(((y_6795 as f64) + 0.5), 1);;
            w_6807 = (self.f_rv_955(((y_6795 as f64) + 0.5), 2) + lv_6804);;
            dp_6805 = (60.0 / ((y_6795 - 30) as f64));;
            x_6794 = 0.max(i64f(m::floor(((c_6806 - w_6807) - 2.0))));;
            'l2: while ((x_6794 as f64) < m::min(128.0, ((c_6806 + w_6807) + 2.0))) {
                'c2: {
                    i_6796 = ((y_6795 * 128) + x_6794);;
                    if (self.g_GT_6482.r().geti(i_6796) == 4) {
                        break 'c2;
                    }
                    z_6798 = (self.g_GR_6484.r().get(i_6796) + (((self.g_GW_6486.r().get(i_6796) - 0.5) * 2.0) * fw_6815));;
                    j_6797 = (i_6796 * 3);;
                    if (z_6798 >= lv_6804) {
                        if ((z_6798 < (lv_6804 + 1.0)) && (y_6795 > 44)) {
                            { let t0 = j_6797; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((bk0_6811.get(0) - (l_g_fb_5.geti(j_6797) as f64)) * 0.6)); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (j_6797 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((bk0_6811.get(1) - (l_g_fb_5.geti((j_6797 + 1)) as f64)) * 0.6)); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (j_6797 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((bk0_6811.get(2) - (l_g_fb_5.geti((j_6797 + 2)) as f64)) * 0.6)); l_g_fb_5.set(t6, t8);  };
                        }
                        break 'c2;
                    }
                    u_6808 = ((((x_6794 as f64) + 0.5) - c_6806) / w_6807);;
                    s_6799 = (self.f_n2_944_0(((u_6808 * 2.2) + 9.0), ((dp_6805 * 3.4) + t_6816)) + (0.12 * m::sin((((dp_6805 * 9.0) + (t_6816 * 3.0)) + (u_6808 * 3.0)))));;
                    r_6801 = Q_6793.at(16).get(0);;
                    g_6802 = Q_6793.at(16).get(1);;
                    b_6803 = Q_6793.at(16).get(2);;
                    q_6800 = (if (s_6799 > 0.62) { lt_6809.clone() } else { (if (s_6799 < 0.34) { dk_6810.clone() } else { <Arr<f64>>::u() }) });;
                    if q_6800.clone().some() {
                        s_2_9587 = (if (s_6799 > 0.62) { m::min(0.8, ((s_6799 - 0.62) * 6.0)) } else { m::min(0.7, ((0.34 - s_6799) * 5.0)) });;
                        r_6801 = (r_6801 + ((q_6800.get(0) - r_6801) * s_2_9587));;
                        g_6802 = (g_6802 + ((q_6800.get(1) - g_6802) * s_2_9587));;
                        b_6803 = (b_6803 + ((q_6800.get(2) - b_6803) * s_2_9587));;
                    }
                    if (fw_6815 > 0.4) {
                        s_3_9588 = self.f_n2_944_0(((u_6808 * 5.0) + 3.0), ((dp_6805 * 4.6) + (t_6816 * 1.5)));;
                        if (s_3_9588 > 0.72) {
                            s_4_9589 = ((fw_6815 - 0.4) * 1.3);;
                            r_6801 = (r_6801 + ((fm_6817.get(0) - r_6801) * s_4_9589));;
                            g_6802 = (g_6802 + ((fm_6817.get(1) - g_6802) * s_4_9589));;
                            b_6803 = (b_6803 + ((fm_6817.get(2) - b_6803) * s_4_9589));;
                        }
                    }
                    if (pth_6812 > 0.03) {
                        s_5_9590 = m::abs((((x_6794 - 49) as f64) - (((y_6795 - 48) as f64) * 0.1)));;
                        if (s_5_9590 < (9.0 + (((y_6795 - 44) as f64) * 0.2))) {
                            s_6_9591 = (if (self.f_n2_944_0(((x_6794 as f64) * 0.12), (((y_6795 as f64) * 0.9) - (t_6816 * 0.8))) > (0.4 + (s_5_9590 * 0.022))) { (pth_6812 * 0.75) } else { 0.0 });;
                            r_6801 = (r_6801 + ((pc_6813.get(0) - r_6801) * s_6_9591));;
                            g_6802 = (g_6802 + ((pc_6813.get(1) - g_6802) * s_6_9591));;
                            b_6803 = (b_6803 + ((pc_6813.get(2) - b_6803) * s_6_9591));;
                        }
                    }
                    if ((ice_6814 > 0.1) && (z_6798 > ((lv_6804 - (ice_6814 * (0.8 + (((y_6795 - 37) as f64) * 0.1)))) - ((self.g_GW_6486.r().get(i_6796) * ice_6814) * 2.0)))) {
                        q_2_9596 = (if (z_6798 > (lv_6804 - 1.2)) { k_6791.sc_.get() } else { k_6791.sq_.get() });;
                        r_6801 = q_2_9596.get(0);;
                        g_6802 = q_2_9596.get(1);;
                        b_6803 = q_2_9596.get(2);;
                    }
                    l_g_fb_5.set(j_6797, r_6801);;
                    l_g_fb_5.set((j_6797 + 1), g_6802);;
                    l_g_fb_5.set((j_6797 + 2), b_6803);;
                }
                x_6794 = x_6794 + 1;
            }
            y_6795 = y_6795 + 1;
        }
    }

    fn f_evelight_965(&self, k_6818: &R<S12>, S_6819: &R<S8>, Q_6820: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6821: f64 = f64::NAN;
        let mut b_6822: f64 = f64::NAN;
        let mut g_6823: Arr<f64> = <Arr<f64>>::u();
        let mut d_6824: Arr<f64> = <Arr<f64>>::u();
        let mut x_6825: i64 = 0;
        let mut y_6826: i64 = 0;
        let mut i_6827: i64 = 0;
        let mut j_6828: i64 = 0;
        let mut m_6829: i64 = 0;
        let mut v_6830: f64 = f64::NAN;
        let mut al_6831: f64 = f64::NAN;
        let mut f_6832: f64 = f64::NAN;
        let mut v_2_9601: f64 = f64::NAN;
        let mut v_3_9602: f64 = f64::NAN;
        a_6821 = (k_6818.k1_.get() * 0.62);
        b_6822 = (k_6818.k2_.get() * 0.36);
        g_6823 = (if (a_6821 > b_6822) { k_6818.gold_.get() } else { self.f_C_1(&Arr::of(vec![184.0, 208.0, 255.0])) });
        d_6824 = Q_6820.get(17);
        al_6831 = m::max(a_6821, b_6822);
        f_6832 = ((S_6819.sfr_.r().flash_.get() * 0.4) + (S_6819.d[35].get() * 0.3));
        if (f_6832 > al_6831) {
            al_6831 = f_6832;;
            g_6823 = k_6818.gq_.get();;
        }
        if (al_6831 < 0.02) {
            return;
        }
        y_6826 = 28;;
        'l1: while (y_6826 < 64) {
            x_6825 = 0;; i_6827 = (y_6826 * 128);;
            'l2: while (x_6825 < 128) {
                'c2: {
                    m_6829 = self.g_GT_6482.r().geti(i_6827);;
                    if (m_6829 < 2) {
                        break 'c2;
                    }
                    if (m_6829 == 2) {
                        v_6830 = (0.5 * m::exp((-(m::sq((((x_6825 - 49) as f64) / 12.0))))));;
                    } else {
                        if (m_6829 == 4) {
                            v_6830 = ((if ((self.g_GP_6483.r().geti(i_6827) == 0) || (self.g_GP_6483.r().geti(i_6827) == 3)) { 0.85 } else { 0.35 }) * (1.15 - (((y_6826 - 30) as f64) * 0.02)));;
                        } else {
                            if (m_6829 == 3) {
                                v_6830 = ((if (self.g_GP_6483.r().geti(i_6827) == 3) { 0.3 } else { (-0.5) }) + (if (x_6825 > 34) { (((x_6825 - 34) as f64) * 0.02) } else { 0.0 }));;
                            } else {
                                v_6830 = (0.7 - (m::abs((((x_6825 - 49) as f64) - (((y_6826 - 37) as f64) * 0.6))) * 0.02));;
                            }
                        }
                    }
                    j_6828 = (i_6827 * 3);;
                    if (v_6830 > 0.0) {
                        v_2_9601 = (m::min(0.9, v_6830) * al_6831);;
                        { let t0 = j_6828; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((g_6823.get(0) - (l_g_fb_5.geti(j_6828) as f64)) * v_2_9601)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6828 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6823.get(1) - (l_g_fb_5.geti((j_6828 + 1)) as f64)) * v_2_9601)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6828 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((g_6823.get(2) - (l_g_fb_5.geti((j_6828 + 2)) as f64)) * v_2_9601)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        v_3_9602 = ((-v_6830) * al_6831);;
                        { let t9 = j_6828; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((d_6824.get(0) - (l_g_fb_5.geti(j_6828) as f64)) * v_3_9602)); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (j_6828 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((d_6824.get(1) - (l_g_fb_5.geti((j_6828 + 1)) as f64)) * v_3_9602)); l_g_fb_5.set(t12, t14);  };
                        { let t15 = (j_6828 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((d_6824.get(2) - (l_g_fb_5.geti((j_6828 + 2)) as f64)) * v_3_9602)); l_g_fb_5.set(t15, t17);  };
                    }
                }
                x_6825 = x_6825 + 1; i_6827 = i_6827 + 1;
            }
            y_6826 = y_6826 + 1;
        }
    }

    fn f_geese_990(&self, k_7124: &R<S12>, S_7125: &R<S8>) {
        let mut i_7126: i64 = 0;
        let mut x_7127: i64 = 0;
        let mut y_7128: i64 = 0;
        let mut f_7129: f64 = f64::NAN;
        let mut q_7130: Arr<f64> = <Arr<f64>>::u();
        let mut p_7131: f64 = f64::NAN;
        p_7131 = (S_7125.d[23].get() / 15.0);
        if (p_7131 > 1.0) {
            return;
        }
        q_7130 = self.f_mix_615(&self.f_nq_750(&k_7124, &Arr::of(vec![76.0, 76.0, 120.0])), &k_7124.Qq_.r().get(17), 0.2);;
        i_7126 = 0;;
        'l1: while (i_7126 < 7) {
            'c1: {
                x_7127 = i64f(m::round(((134.0 - (p_7131 * 176.0)) + self.g_GE_6542.at(i_7126)[0])));;
                y_7128 = i64f(m::round((((19.0 + self.g_GE_6542.at(i_7126)[1]) - (p_7131 * 5.0)) + (m::sin((p_7131 * 9.0)) * 1.5))));;
                if ((x_7127 < (-3)) || (x_7127 > 130)) {
                    break 'c1;
                }
                f_7129 = m::sin(((k_7124.t_.get() * 9.0) + ((i_7126 as f64) * 1.7)));;
                self.f_hl_618_0((x_7127 - 1), y_7128, 3, &q_7130, f64::NAN);
                if (f_7129 > 0.3) {
                    self.f_px_616_0(x_7127, (y_7128 - 1), &q_7130, f64::NAN);
                } else {
                    if (f_7129 < (-0.3)) {
                        self.f_px_616_0(x_7127, (y_7128 + 1), &q_7130, f64::NAN);
                    }
                }
            }
            i_7126 = i_7126 + 1;
        }
    }

    fn f_lerp_3_3(&self, a_321: f64, b_322: i64, t_323: f64) -> f64 {
        return (a_321 + (((b_322 as f64) - a_321) * t_323));
    }

    fn f_envelope_982(&self, k_6983: &R<S12>, S_6984: &R<S8>, cx_6985: f64, my_6986: f64, R_6987: f64, inf_6988: f64, lean_6989: f64, pat_6990: f64, rot_6991: f64, glow_6992: f64, X_6993: &R<S24>) -> f64 {
        let l_g_ASN_6525 = self.g_ASN_6525.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut ful_6994: bool = false;
        let mut i1_6995: f64 = f64::NAN;
        let mut hh_6996: f64 = f64::NAN;
        let mut b_6997: f64 = f64::NAN;
        let mut wm_6998: f64 = f64::NAN;
        let mut y0_6999: i64 = 0;
        let mut y1_7000: i64 = 0;
        let mut y_7001: i64 = 0;
        let mut x_7002: i64 = 0;
        let mut s_7003: f64 = f64::NAN;
        let mut w_7004: f64 = f64::NAN;
        let mut c_7005: f64 = f64::NAN;
        let mut u_7006: f64 = f64::NAN;
        let mut th_7007: f64 = f64::NAN;
        let mut t_7008: f64 = f64::NAN;
        let mut q_7009: Arr<f64> = <Arr<f64>>::u();
        let mut z_7010: f64 = f64::NAN;
        let mut j_7011: i64 = 0;
        let mut A_7012: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_7013: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut WA_7014: [f64; 3] = <[f64; 3]>::u();
        let mut WBB_7015: [f64; 3] = <[f64; 3]>::u();
        let mut ny_7016: f64 = f64::NAN;
        let mut g_7017: f64 = f64::NAN;
        let mut f_7018: f64 = f64::NAN;
        let mut lx_7019: f64 = f64::NAN;
        let mut ly_7020: f64 = f64::NAN;
        let mut T_7021: i64 = 0;
        let mut big_7022: bool = false;
        let mut N_7023: f64 = f64::NAN;
        let mut sh_7024: f64 = f64::NAN;
        let mut d_7025: Arr<f64> = <Arr<f64>>::u();
        let mut kb_7026: Ta<f32> = <Ta<f32>>::u();
        let mut cap_7027: f64 = f64::NAN;
        let mut wt_7028: f64 = f64::NAN;
        let mut cl_7029: f64 = f64::NAN;
        let mut a_7030: f64 = f64::NAN;
        let mut wob_7031: f64 = f64::NAN;
        let mut sel_7032: i64 = 0;
        let mut t_2_9651: f64 = f64::NAN;
        let mut t_3_9652: f64 = f64::NAN;
        let mut z_2_9662: f64 = f64::NAN;
        let mut z_3_9663: f64 = f64::NAN;
        let mut z_5_9665: f64 = f64::NAN;
        let mut z_6_9666: f64 = f64::NAN;
        let mut z_7_9667: f64 = f64::NAN;
        let mut z_8_9668: f64 = f64::NAN;
        let mut z_9_9669: f64 = f64::NAN;
        let mut q_2_9671: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9672: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_9673: i64 = 0;
        let mut q_5_9674: i64 = 0;
        ful_6994 = (inf_6988 > 0.999);
        i1_6995 = (1.0 - inf_6988);
        hh_6996 = ((R_6987 * 2.5) * self.f_lerp_3_3(0.23, 1, m::pow(inf_6988, 0.9)));
        b_6997 = (if ful_6994 { 1.0 } else { self.f_smooth01_150(inf_6988, 0.08, 0.6) });
        wm_6998 = (R_6987 * (if ful_6994 { 1.0 } else { (self.f_lerp_3_3(0.72, 1, self.f_smooth01_150(inf_6988, 0.0, 0.3)) + (0.17 * m::sin((3.141592653589793 * inf_6988)))) }));
        y0_6999 = 0.max(i64f(m::round((my_6986 - hh_6996))));
        y1_7000 = 63.min(i64f(m::round(my_6986)));
        A_7012 = k_6983.BT_.r().getf((pat_6990 * 2.0));
        B_7013 = k_6983.BT_.r().getf(((pat_6990 * 2.0) + 1.0));
        WA_7014 = self.g_WARM_6526.getf((pat_6990 * 2.0));
        WBB_7015 = self.g_WARM_6526.getf(((pat_6990 * 2.0) + 1.0));
        lx_7019 = k_6983.lx_.get();
        ly_7020 = k_6983.ly_.get();
        big_7022 = (R_6987 > 9.0);
        N_7023 = (if big_7022 { 2.25 } else { 1.6 });
        sh_7024 = { let t0 = X_6993.sh_.get(); if tr(t0) { t0 } else { 0.0 } };
        d_7025 = k_6983.shq_.get();
        kb_7026 = S_6984.kb_.get();
        cap_7027 = { let t1 = X_6993.snow_.get(); if tr(t1) { t1 } else { 0.0 } };
        wt_7028 = S_6984.d[55].get();
        cl_7029 = { let t2 = X_6993.cloud_.get(); if tr(t2) { t2 } else { 0.0 } };
        wob_7031 = (k_6983.t_.get() * 1.7);
        y_7001 = y0_6999;;
        'l1: while (y_7001 <= y1_7000) {
            s_7003 = self.f_clamp_2_0(((my_6986 - (y_7001 as f64)) / hh_6996), 0, 1);;
            if (s_7003 > 0.6) {
                t_7008 = ((s_7003 - 0.6) / 0.4);;
                w_7004 = m::sqrt(m::max(0.0, (1.0 - ((t_7008 * t_7008) * 0.97))));;
                ny_7016 = t_7008;;
            } else {
                t_2_9651 = (s_7003 / 0.6);;
                w_7004 = (0.2 + (0.8 * m::sin(((3.141592653589793 / 2.0) * m::pow(t_2_9651, 0.85)))));;
                ny_7016 = ((-0.45) * (1.0 - t_2_9651));;
            }
            if (b_6997 < 1.0) {
                w_7004 = self.f_lerp_3_1(m::sqrt(m::max(0.04, (1.0 - ((s_7003 * s_7003) * 0.97)))), w_7004, b_6997);;
            }
            w_7004 = (w_7004 * wm_6998);;
            c_7005 = (cx_6985 + (lean_6989 * m::pow(s_7003, 1.5)));;
            if !ful_6994 {
                c_7005 = (c_7005 + ((i1_6995 * inf_6988) * (((12.0 * s_7003) * s_7003) + (1.6 * m::sin(((wob_7031 * 0.7) + (s_7003 * 5.0)))))));;
            }
            if tr(X_6993.flut_.get()) {
                c_7005 = (c_7005 + ((X_6993.flut_.get() * m::sin(((wob_7031 * 3.2) - (s_7003 * 5.0)))) * s_7003));;
            }
            x_7002 = i64f(m::ceil(((c_7005 - w_7004) - 0.5)));;
            'l2: while ((x_7002 as f64) < ((c_7005 + w_7004) - 0.5)) {
                'c2: {
                    if ((x_7002 < 0) || (x_7002 > 127)) {
                        break 'c2;
                    }
                    j_7011 = ((y_7001 * 128) + x_7002);;
                    if (X_6993.mask_.get() && (self.g_GT_6482.r().geti(j_7011) > 1)) {
                        break 'c2;
                    }
                    u_7006 = ((((x_7002 as f64) + 0.5) - c_7005) / w_7004);;
                    if ((u_7006 < -1.0) || (u_7006 > 1.0)) {
                        break 'c2;
                    }
                    th_7007 = l_g_ASN_6525.get((i32f(((u_7006 + 1.0) * 128.0)) | i32i(0)));;
                    if !ful_6994 {
                        th_7007 = (th_7007 + ((i1_6995 * 0.32) * m::sin(((s_7003 * 6.0) + 1.0))));;
                    }
                    if (pat_6990 == 0.0) {
                        sel_7032 = (i32i(i64f(m::floor((((th_7007 + rot_6991) * N_7023) + 40.0)))) & i32i(1));;
                    } else {
                        if (pat_6990 == 1.0) {
                            z_7010 = ((th_7007 + rot_6991) * 1.6);;
                            z_7010 = (z_7010 - (i64f(m::floor(z_7010)) as f64));;
                            sel_7032 = (i32i(i64f(m::floor(((s_7003 * 5.0) + ((if (z_7010 < 0.5) { z_7010 } else { (1.0 - z_7010) }) * 1.6))))) & i32i(1));;
                        } else {
                            if (pat_6990 == 2.0) {
                                sel_7032 = (i32i(i64f(m::floor(((((th_7007 + rot_6991) * 0.7) + (s_7003 * 2.4)) + 20.0)))) & i32i(1));;
                            } else {
                                if (pat_6990 == 3.0) {
                                    sel_7032 = (if ((s_7003 > 0.5) && (s_7003 < 0.74)) { 1 } else { 0 });;
                                } else {
                                    if (pat_6990 == 4.0) {
                                        sel_7032 = { let t3 = ((s_7003 > 0.68) as i64); if (t3 != 0) { t3 } else { (i32i(i64f(m::floor((((th_7007 + rot_6991) * 1.4) + 40.0)))) & i32i(1)) } };;
                                    } else {
                                        z_2_9662 = ((th_7007 + rot_6991) * 1.5);;
                                        z_2_9662 = (z_2_9662 - (i64f(m::floor(z_2_9662)) as f64));;
                                        z_3_9663 = (s_7003 + ((if (z_2_9662 < 0.5) { z_2_9662 } else { (1.0 - z_2_9662) }) * 0.16));;
                                        sel_7032 = (if (((z_3_9663 > 0.52) && (z_3_9663 < 0.72)) || (z_3_9663 > 0.95)) { 1 } else { 0 });;
                                    }
                                }
                            }
                        }
                    }
                    t_3_9652 = ((0.5 + (0.44 * ((u_7006 * lx_7019) - (ny_7016 * ly_7020)))) + (if big_7022 { 0.0 } else { 0.06 }));;
                    if !ful_6994 {
                        t_3_9652 = (t_3_9652 + ((i1_6995 * 0.34) * m::sin((((th_7007 * 6.0) + (s_7003 * 7.0)) + 1.3))));;
                    }
                    if ((wt_7028 > 0.1) && big_7022) {
                        z_5_9665 = m::sin(((th_7007 * 9.0) + 2.0));;
                        if (z_5_9665 > 0.86) {
                            t_3_9652 = (t_3_9652 + (0.24 * wt_7028));;
                        }
                    }
                    if (sh_7024 > 0.0) {
                        t_3_9652 = (t_3_9652 - (sh_7024 * 0.3));;
                    }
                    T_7021 = (if (t_3_9652 < 0.12) { 0 } else { (if (t_3_9652 < 0.3) { 1 } else { (if (t_3_9652 < 0.5) { 2 } else { (if (t_3_9652 < 0.7) { 3 } else { (if (t_3_9652 < 0.88) { 4 } else { 5 }) }) }) }) });;
                    q_7009 = (if (sel_7032 != 0) { B_7013.clone() } else { A_7012.clone() }).get(T_7021);;
                    f_7018 = q_7009.get(0);;
                    g_7017 = q_7009.get(1);;
                    a_7030 = q_7009.get(2);;
                    if ((cap_7027 > 0.02) && big_7022) {
                        z_6_9666 = (1.0 - (cap_7027 * ((0.6 + (0.1 * m::sin(((th_7007 * 5.0) + 1.0)))) + (0.07 * m::sin((th_7007 * 11.0))))));;
                        if (if (b_6997 > 0.5) { (ny_7016 > z_6_9666) } else { (s_7003 > (1.0 - (cap_7027 * 0.4))) }) {
                            q_2_9671 = (if ((t_3_9652 < 0.42) || ((b_6997 > 0.5) && (ny_7016 < (z_6_9666 + 0.09)))) { k_6983.sq_.get() } else { k_6983.sc_.get() });;
                            f_7018 = q_2_9671.get(0);;
                            g_7017 = q_2_9671.get(1);;
                            a_7030 = q_2_9671.get(2);;
                        }
                    } else {
                        if ((cap_7027 > 0.3) && (ny_7016 > 0.55)) {
                            f_7018 = k_6983.sc_.r().get(0);;
                            g_7017 = k_6983.sc_.r().get(1);;
                            a_7030 = k_6983.sc_.r().get(2);;
                        }
                    }
                    if (glow_6992 > 0.01) {
                        z_7_9667 = ((glow_6992 * (1.1 - (s_7003 * 0.6))) * (1.0 - (m::abs(u_7006) * 0.35)));;
                        if (z_7_9667 > 0.92) {
                            z_7_9667 = 0.92;;
                        }
                        q_3_9672 = (if (sel_7032 != 0) { WBB_7015 } else { WA_7014 });;
                        f_7018 = (f_7018 + ((q_3_9672[0] - f_7018) * z_7_9667));;
                        g_7017 = (g_7017 + ((q_3_9672[1] - g_7017) * z_7_9667));;
                        a_7030 = (a_7030 + ((q_3_9672[2] - a_7030) * z_7_9667));;
                    }
                    if (cl_7029 > 0.02) {
                        z_8_9668 = (cl_7029 * self.f_clamp_2_4(((((12.0 + (1.6 * m::sin((((x_7002 as f64) * 0.11) + (k_6983.t_.get() * 0.16))))) + (0.8 * m::sin((((x_7002 as f64) * 0.37) - (k_6983.t_.get() * 0.2))))) - (y_7001 as f64)) / 6.0), 0, 0.97));;
                        if (z_8_9668 > 0.0) {
                            z_9_9669 = ((i64f(m::floor(((z_8_9668 * 4.0) + 0.5))) as f64) / 4.0);;
                            q_4_9673 = (j_7011 * 3);;
                            f_7018 = (f_7018 + ((kb_7026.get(q_4_9673) - f_7018) * z_9_9669));;
                            g_7017 = (g_7017 + ((kb_7026.get((q_4_9673 + 1)) - g_7017) * z_9_9669));;
                            a_7030 = (a_7030 + ((kb_7026.get((q_4_9673 + 2)) - a_7030) * z_9_9669));;
                        }
                    }
                    q_5_9674 = (j_7011 * 3);;
                    l_g_fb_5.set(q_5_9674, f_7018);;
                    l_g_fb_5.set((q_5_9674 + 1), g_7017);;
                    l_g_fb_5.set((q_5_9674 + 2), a_7030);;
                }
                x_7002 = x_7002 + 1;
            }
            y_7001 = y_7001 + 1;
        }
        return (my_6986 - hh_6996);
    }

    fn f_gl9_954_0(&self, k_6713: &R<S12>, x_6714: i64, y_6715: i64, r_6716: i64, q_6717: &Arr<f64>, a_6718: f64) {
        if k_6713.Q_.get().some() {
            let _ = k_6713.Q_.r().push(R::new(S13 { _0_: Cell::new((x_6714 as f64)), _1_: Cell::new((y_6715 as f64)), _2_: Cell::new((r_6716 as f64)), _3_: JC::new(q_6717.clone()), _4_: Cell::new(a_6718) }));
        } else {
            self.f_halo_953((x_6714 as f64), (y_6715 as f64), (r_6716 as f64), &q_6717, a_6718);
        }
    }

    fn f_small_983(&self, k_7033: &R<S12>, S_7034: &R<S8>, x_7035: f64, y_7036: f64, R_7037: f64, pat_7038: f64, rot_7039: f64, n_7040: i64, mask_7041: bool) {
        let mut g_7042: f64 = f64::NAN;
        let mut m_7043: f64 = f64::NAN;
        let mut bx_7044: i64 = 0;
        let mut by_7045: i64 = 0;
        let mut q_7046: Arr<f64> = <Arr<f64>>::u();
        let mut i_7047: i64 = 0;
        g_7042 = (S_7034.d[43].get() * (0.55 + (0.6 * S_7034.gb_.r().get(n_7040))));
        m_7043 = (y_7036 + (R_7037 * 1.5));
        bx_7044 = i64f(m::round(x_7035));
        by_7045 = (i64f(m::round(m_7043)) + 1);
        q_7046 = k_7033.bsk_.get();
        if (k_7033.dw_.get() >= 1.0) {
            g_7042 = 0.0;;
        }
        self.g_EX_6532.mask_.set(mask_7041);;
        self.g_EX_6532.snow_.set(S_7034.d[10].get());;
        self.g_EX_6532.sh_.set(0.01);;
        self.g_EX_6532.cloud_.set(S_7034.w_.r().get(3));;
        if (R_7037 > 7.0) {
            let _ = self.f_envelope_982(&k_7033, &S_7034, x_7035, m_7043, R_7037, 1.0, 0.0, pat_7038, rot_7039, g_7042, &self.g_EX_6532);
        } else {
            let _ = self.f_envelope_982(&k_7033, &S_7034, x_7035, m_7043, R_7037, 1.0, 0.0, pat_7038, rot_7039, g_7042, &self.g_EX_6532);
        }
        i_7047 = 0;;
        'l1: while (i_7047 < (if (R_7037 > 4.0) { 2 } else { 1 })) {
            if ((((by_7045 + 1) + i_7047) < 64) && (!mask_7041 || (self.g_GT_6482.r().geti(((((by_7045 + 1) + i_7047) * 128) + bx_7044)) < 2))) {
                self.f_hl_618_0((bx_7044 - 1), ((by_7045 + 1) + i_7047), (if (R_7037 > 5.0) { 3 } else { 2 }), &q_7046, f64::NAN);
            }
            i_7047 = i_7047 + 1;
        }
        if (g_7042 > 0.05) {
            self.f_gl9_954_0(&k_7033, bx_7044, i64f(m::round(y_7036)), i64f(m::round((R_7037 * 2.6))), &Arr::of(vec![255.0, 176.0, 80.0]), ((0.3 * g_7042) * self.f_clamp_2_0(((36.0 - y_7036) / 6.0), 0, 1)));
        }
    }

    fn f_smalls_984(&self, k_7048: &R<S12>, S_7049: &R<S8>) {
        let mut i_7050: i64 = 0;
        let mut b_7051: f64 = f64::NAN;
        let mut u_7052: f64 = f64::NAN;
        let mut x_7053: f64 = f64::NAN;
        let mut y_7054: f64 = f64::NAN;
        let mut u_3_9681: f64 = f64::NAN;
        i_7050 = 0;;
        'l1: while (i_7050 < 4) {
            'c1: {
                b_7051 = S_7049.sb_.r().get(i_7050);;
                if (b_7051 < 0.01) {
                    break 'c1;
                }
                u_7052 = ((b_7051 * b_7051) * (3.0 - (2.0 * b_7051)));;
                x_7053 = ((self.g_SB_6530.at(i_7050)[0] + S_7049.d[15].get()) % ((if (i_7050 == 2) { 75 } else { 66 }) as f64));;
                if (i_7050 == 2) {
                    if (x_7053 > 36.0) {
                        break 'c1;
                    }
                    u_7052 = (u_7052 * self.f_smooth01_150(x_7053, 0.0, 7.0));;
                    x_7053 = (x_7053 + 104.0);;
                } else {
                    if (x_7053 > 60.5) {
                        break 'c1;
                    }
                    u_7052 = (u_7052 * (1.0 - self.f_smooth01_150(x_7053, 53.0, 60.5)));;
                    x_7053 = (x_7053 - 8.0);;
                }
                y_7054 = self.f_lerp_3_2(47, ((self.g_SB_6530.at(i_7050)[1] + (1.6 * m::sin(((k_7048.t_.get() * 0.21) + self.g_SB_6530.at(i_7050)[3])))) + (S_7049.w_.r().get(3) * 2.0)), u_7052);;
                self.f_small_983(&k_7048, &S_7049, x_7053, y_7054, self.g_SB_6530.at(i_7050)[2], self.g_SB_6530.at(i_7050)[4], ((k_7048.t_.get() * 0.05) + (i_7050 as f64)), (i_7050 + 1), true);
            }
            i_7050 = i_7050 + 1;
        }
        if (S_7049.d[48].get() < 30.0) {
            u_3_9681 = (S_7049.d[48].get() / 30.0);;
            self.f_small_983(&k_7048, &S_7049, (108.0 + ((u_3_9681 * u_3_9681) * 18.0)), (46.0 - ((68.0 * u_3_9681) * (0.6 + (0.4 * u_3_9681)))), 7.4, 5.0, (k_7048.t_.get() * 0.06), 5, true);
        }
    }

    fn f_lit_969(&self, S_6853: &R<S8>, n_6854: f64) -> f64 {
        return self.f_clamp_2_0((((S_6853.d[56].get() * 1.6) - (self.f_hsh_84_0((n_6854 * 3.7)) * 0.6)) * 3.0), 0, 1);
    }

    fn f_snowed_967_0(&self, k_6840: &R<S12>, S_6841: &R<S8>, x0_6842: i64, x1_6843: i64, y_6844: i64, n_6845: i64, sd_6846: i64) {
        let mut x_6847: i64 = 0;
        let mut d_6848: f64 = f64::NAN;
        x_6847 = x0_6842;;
        'l1: while (x_6847 <= x1_6843) {
            d_6848 = (((S_6841.d[10].get() * 1.25) - (0.25 * self.f_hsh_84_0((((x_6847 as f64) * 1.3) + (sd_6846 as f64))))) - ((n_6845 as f64) * 0.13));;
            if ((S_6841.d[27].get() > 0.05) && (d_6848 <= 0.0)) {
                d_6848 = ((S_6841.d[27].get() * 0.8) - self.f_hsh_84_0((((((i32i((x_6847 + y_6844)) >> (1 & 31)) as f64) * 2.1) + (sd_6846 as f64)) + (((i32i(y_6844) >> (1 & 31)) * 5) as f64))));;
            }
            if (d_6848 > 0.0) {
                self.f_px_616_0(x_6847, y_6844, &(if ((d_6848 < 0.16) || (((x1_6843 - x0_6842) < 14) && ((x_6847 as f64) > ((x0_6842 as f64) + (((x1_6843 - x0_6842) as f64) * 0.66))))) { k_6840.sq_.get() } else { k_6840.sc_.get() }), f64::NAN);
            }
            x_6847 = x_6847 + 1;
        }
    }

    fn f_mill_973(&self, k_6894: &R<S12>, S_6895: &R<S8>, Q_6896: &Arr<Arr<f64>>) {
        let mut y_6897: i64 = 0;
        let mut i_6898: i64 = 0;
        let mut w_6899: i64 = 0;
        let mut x_6900: i64 = 0;
        let mut d_6901: f64 = f64::NAN;
        let mut a_6902: f64 = f64::NAN;
        let mut r_6903: f64 = f64::NAN;
        let mut p_6904: f64 = f64::NAN;
        let mut c_6905: Arr<f64> = <Arr<f64>>::u();
        let mut s_6906: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6907: Arr<f64> = <Arr<f64>>::u();
        let mut t1_6908: Arr<f64> = <Arr<f64>>::u();
        let mut t2_6909: Arr<f64> = <Arr<f64>>::u();
        let mut sp0_6910: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6911: Arr<f64> = <Arr<f64>>::u();
        let mut l_6912: f64 = f64::NAN;
        let mut wm_6913: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6914: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9622: i64 = 0;
        let mut x_3_9625: i64 = 0;
        r_6903 = 8.4;
        c_6905 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![255.0, 250.0, 240.0]));
        s_6906 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![200.0, 204.0, 228.0]));
        s2_6907 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![160.0, 164.0, 204.0]));
        t1_6908 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![240.0, 120.0, 88.0]));
        t2_6909 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![192.0, 76.0, 80.0]));
        sp0_6910 = self.f_mix_615(&self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![132.0, 88.0, 108.0])), &Q_6896.get(17), 0.1);
        sl_6911 = self.f_mix_615(&self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![255.0, 240.0, 212.0])), &Arr::of(vec![255.0, 255.0, 255.0]), 0.1);
        l_6912 = self.f_lit_969(&S_6895, 21.0);
        wm_6913 = self.f_C_1(&Arr::of(vec![255.0, 216.0, 104.0]));
        gl_6914 = self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![100.0, 120.0, 172.0]));
        y_6897 = 18;;
        'l1: while (y_6897 < 34) {
            w_6899 = (6 + (i32f((((y_6897 - 18) as f64) * 0.26)) | i32i(0)));;
            x_6900 = (115 - (i32i(w_6899) >> (1 & 31)));;
            self.f_hl_618_0(x_6900, y_6897, w_6899, &c_6905, f64::NAN);
            self.f_hl_618_0(((x_6900 + w_6899) - 2), y_6897, 2, &s_6906, f64::NAN);
            self.f_px_616_0(((x_6900 + w_6899) - 1), y_6897, &s2_6907, f64::NAN);
            if (k_6894.k1_.get() > 0.03) {
                self.f_px_616_0(x_6900, y_6897, &k_6894.gold_.get(), k_6894.k1_.get());
            }
            if (k_6894.k2_.get() > 0.03) {
                self.f_px_616_1(x_6900, y_6897, [212.0, 228.0, 255.0], (k_6894.k2_.get() * 0.5));
            }
            y_6897 = y_6897 + 1;
        }
        i_6898 = 0;;
        'l2: while (i_6898 < 4) {
            self.f_hl_618_0(((115 - 4) + i_6898), (17 - i_6898), (8 - (i_6898 * 2)), &(if (i_6898 != 0) { t1_6908.clone() } else { t2_6909.clone() }), f64::NAN);
            self.f_snowed_967_0(&k_6894, &S_6895, ((115 - 4) + i_6898), ((115 + 3) - i_6898), (17 - i_6898), (if (i_6898 != 0) { 0 } else { 1 }), (i_6898 + 40));
            i_6898 = i_6898 + 1;
        }
        self.f_rect_617_0(114, 30, 3, 4, &self.f_hue_968(&k_6894, &Q_6896, &Arr::of(vec![140.0, 92.0, 92.0])), f64::NAN);
        self.f_rect_617_0(114, 26, 2, 2, &(if (l_6912 > 0.0) { self.f_mix_615(&gl_6914, &wm_6913, l_6912) } else { gl_6914.clone() }), f64::NAN);
        if ((l_6912 > 0.02) && (k_6894.dw_.get() < 1.0)) {
            self.f_gl9_954_0(&k_6894, 115, 27, 9, &Arr::of(vec![255.0, 172.0, 76.0]), ((0.4 * l_6912) * (1.0 - k_6894.dw_.get())));
        }
        if (S_6895.d[10].get() > 0.3) {
            self.f_hl_618_0(110, 34, 11, &k_6894.sc_.get(), f64::NAN);
        }
        y_2_9622 = (-9);;
        'l3: while (y_2_9622 <= 9) {
            x_3_9625 = (-9);;
            'l4: while (x_3_9625 <= 9) {
                'c4: {
                    d_6901 = m::sqrt((((x_3_9625 * x_3_9625) + (y_2_9622 * y_2_9622)) as f64));;
                    if (d_6901 > r_6903) {
                        break 'c4;
                    }
                    if (d_6901 < 1.3) {
                        self.f_px_616_0((115 + x_3_9625), (18 + y_2_9622), &t2_6909, f64::NAN);
                        break 'c4;
                    }
                    a_6902 = (((m::atan2((y_2_9622 as f64), (x_3_9625 as f64)) - S_6895.d[59].get()) / 6.283185307179586) * 6.0);;
                    a_6902 = (a_6902 - (i64f(m::round(a_6902)) as f64));;
                    p_6904 = (m::sin(((a_6902 * 6.283185307179586) / 6.0)) * d_6901);;
                    if ((p_6904 > (-0.62)) && (p_6904 < 0.62)) {
                        self.f_px_616_0((115 + x_3_9625), (18 + y_2_9622), &sp0_6910, f64::NAN);
                    } else {
                        if (((d_6901 > 2.6) && (p_6904 >= 0.62)) && (p_6904 < 2.1)) {
                            self.f_px_616_0((115 + x_3_9625), (18 + y_2_9622), &(if ((S_6895.d[10].get() > 0.6) && (d_6901 > 5.0)) { k_6894.sc_.get() } else { sl_6911.clone() }), f64::NAN);
                        }
                    }
                }
                x_3_9625 = x_3_9625 + 1;
            }
            y_2_9622 = y_2_9622 + 1;
        }
    }

    fn f_cypress_972(&self, k_6881: &R<S12>, S_6882: &R<S8>, x_6883: i64, y_6884: i64, n_6885: i64) {
        let l_g_WL_6502 = self.g_WL_6502.sl();
        let mut j_6886: i64 = 0;
        let mut u_6887: f64 = f64::NAN;
        let mut e_6888: f64 = f64::NAN;
        let mut g1_6889: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6890: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6891: Arr<f64> = <Arr<f64>>::u();
        let mut X_6892: i64 = 0;
        let mut w_6893: i64 = 0;
        e_6888 = (l_g_WL_6502.get(self.f_windex_958(x_6883, (y_6884 - n_6885))) * 1.6);
        g1_6889 = k_6881.g1_.get();
        g2_6890 = k_6881.g2_.get();
        g3_6891 = k_6881.g3_.get();
        j_6886 = 0;;
        'l1: while (j_6886 < n_6885) {
            u_6887 = ((j_6886 as f64) / (n_6885 as f64));;
            X_6892 = (x_6883 + i64f(m::round((((e_6888 * u_6887) * u_6887) + 0.1))));;
            w_6893 = (if (j_6886 == (n_6885 - 1)) { 1 } else { (if (((j_6886 as f64) > ((n_6885 as f64) * 0.7)) || (j_6886 == 0)) { 2 } else { 3 }) });;
            self.f_hl_618_0((X_6892 - (if (w_6893 > 2) { 1 } else { 0 })), (y_6884 - j_6886), w_6893, &g2_6890, f64::NAN);
            self.f_px_616_0((X_6892 - (if (w_6893 > 2) { 1 } else { 0 })), (y_6884 - j_6886), &g1_6889, f64::NAN);
            if (w_6893 > 2) {
                self.f_px_616_0((X_6892 + 1), (y_6884 - j_6886), &g3_6891, f64::NAN);
            }
            if ((S_6882.d[10].get() > 0.35) && (((j_6886 % 3) == 1) || (j_6886 == (n_6885 - 1)))) {
                self.f_hl_618_0((X_6892 - (if (w_6893 > 2) { 1 } else { 0 })), (y_6884 - j_6886), (if (w_6893 > 2) { 2 } else { 1 }), &k_6881.sc_.get(), f64::NAN);
            }
            j_6886 = j_6886 + 1;
        }
    }

    fn f_rect_617_1(&self, x_4144: f64, y_4145: f64, w_4146: f64, h_4147: f64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: f64 = f64::NAN;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = m::min(128.0, ((i64f(m::floor(x_4144)) as f64) + w_4146));
        y1_4155 = m::min(64.0, ((i64f(m::floor(y_4145)) as f64) + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while ((j_4151 as f64) < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_rect_617_2(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: f64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: f64 = f64::NAN;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = m::min(64.0, ((i64f(m::floor(y_4145)) as f64) + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while ((j_4151 as f64) < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_rect_617_3(&self, x_4144: f64, y_4145: f64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = m::min(128.0, ((i64f(m::floor(x_4144)) as f64) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4156: f64, y_4157: f64, w_4158: f64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_3(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_px_616_2(&self, x_4139: f64, y_4140: f64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_snowed_967_1(&self, k_6840: &R<S12>, S_6841: &R<S8>, x0_6842: f64, x1_6843: f64, y_6844: f64, n_6845: f64, sd_6846: f64) {
        let mut x_6847: f64 = f64::NAN;
        let mut d_6848: f64 = f64::NAN;
        x_6847 = x0_6842;;
        'l1: while (x_6847 <= x1_6843) {
            d_6848 = (((S_6841.d[10].get() * 1.25) - (0.25 * self.f_hsh_84_0(((x_6847 * 1.3) + sd_6846)))) - (n_6845 * 0.13));;
            if ((S_6841.d[27].get() > 0.05) && (d_6848 <= 0.0)) {
                d_6848 = ((S_6841.d[27].get() * 0.8) - self.f_hsh_84_0((((((i32f((x_6847 + y_6844)) >> (1 & 31)) as f64) * 2.1) + sd_6846) + (((i32f(y_6844) >> (1 & 31)) * 5) as f64))));;
            }
            if (d_6848 > 0.0) {
                self.f_px_616_2(x_6847, y_6844, &(if ((d_6848 < 0.16) || (((x1_6843 - x0_6842) < 14.0) && (x_6847 > (x0_6842 + ((x1_6843 - x0_6842) * 0.66))))) { k_6840.sq_.get() } else { k_6840.sc_.get() }), f64::NAN);
            }
            x_6847 = x_6847 + 1.0;
        }
    }

    fn f_vl_619_0(&self, x_4161: f64, y_4162: f64, h_4163: f64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_2(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_rect_617_4(&self, x_4144: f64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_gl9_954_1(&self, k_6713: &R<S12>, x_6714: f64, y_6715: f64, r_6716: i64, q_6717: &Arr<f64>, a_6718: f64) {
        if k_6713.Q_.get().some() {
            let _ = k_6713.Q_.r().push(R::new(S13 { _0_: Cell::new(x_6714), _1_: Cell::new(y_6715), _2_: Cell::new((r_6716 as f64)), _3_: JC::new(q_6717.clone()), _4_: Cell::new(a_6718) }));
        } else {
            self.f_halo_953(x_6714, y_6715, (r_6716 as f64), &q_6717, a_6718);
        }
    }

    fn f_snowed_967_2(&self, k_6840: &R<S12>, S_6841: &R<S8>, x0_6842: f64, x1_6843: f64, y_6844: f64, n_6845: i64, sd_6846: i64) {
        let mut x_6847: f64 = f64::NAN;
        let mut d_6848: f64 = f64::NAN;
        x_6847 = x0_6842;;
        'l1: while (x_6847 <= x1_6843) {
            d_6848 = (((S_6841.d[10].get() * 1.25) - (0.25 * self.f_hsh_84_0(((x_6847 * 1.3) + (sd_6846 as f64))))) - ((n_6845 as f64) * 0.13));;
            if ((S_6841.d[27].get() > 0.05) && (d_6848 <= 0.0)) {
                d_6848 = ((S_6841.d[27].get() * 0.8) - self.f_hsh_84_0((((((i32f((x_6847 + y_6844)) >> (1 & 31)) as f64) * 2.1) + (sd_6846 as f64)) + (((i32f(y_6844) >> (1 & 31)) * 5) as f64))));;
            }
            if (d_6848 > 0.0) {
                self.f_px_616_2(x_6847, y_6844, &(if ((d_6848 < 0.16) || (((x1_6843 - x0_6842) < 14.0) && (x_6847 > (x0_6842 + ((x1_6843 - x0_6842) * 0.66))))) { k_6840.sq_.get() } else { k_6840.sc_.get() }), f64::NAN);
            }
            x_6847 = x_6847 + 1.0;
        }
    }

    fn f_house_970(&self, k_6855: &R<S12>, S_6856: &R<S8>, Q_6857: &Arr<Arr<f64>>, h_6858: [f64; 7], K_6859: &R<S25>) {
        let mut x_6860: f64 = f64::NAN;
        let mut y_6861: f64 = f64::NAN;
        let mut w_6862: f64 = f64::NAN;
        let mut a_6863: f64 = f64::NAN;
        let mut r_6864: f64 = f64::NAN;
        let mut i_6865: i64 = 0;
        let mut n_6866: f64 = f64::NAN;
        let mut sd_6867: f64 = f64::NAN;
        let mut q_6868: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6869: i64 = 0;
        let mut t_6870: f64 = f64::NAN;
        let mut W0_6871: Arr<f64> = <Arr<f64>>::u();
        let mut W1_6872: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9607: i64 = 0;
        let mut i_3_9608: f64 = f64::NAN;
        let mut q_3_9611: f64 = f64::NAN;
        let mut q_4_9612: Arr<f64> = <Arr<f64>>::u();
        x_6860 = h_6858[0];
        y_6861 = h_6858[1];
        w_6862 = h_6858[2];
        a_6863 = h_6858[3];
        r_6864 = h_6858[4];
        n_6866 = h_6858[5];
        sd_6867 = h_6858[6];
        sh_6869 = 2.max((i32f((w_6862 * 0.3)) | i32i(0)));
        W0_6871 = K_6859.w1_.get();
        W1_6872 = K_6859.w2_.get();
        self.f_rect_617_1(x_6860, (y_6861 - a_6863), w_6862, a_6863, &W0_6871, f64::NAN);
        self.f_rect_617_2(((x_6860 + w_6862) - (sh_6869 as f64)), (y_6861 - a_6863), sh_6869, a_6863, &W1_6872, f64::NAN);
        self.f_hl_618_1(x_6860, (y_6861 - a_6863), w_6862, &W1_6872, f64::NAN);
        self.f_hl_618_1(x_6860, y_6861, w_6862, &K_6859.ft_.get(), f64::NAN);
        i_6865 = 0;;
        'l1: while ((i_6865 as f64) < r_6864) {
            t_6870 = ((r_6864 - 1.0) - (i_6865 as f64));;
            self.f_hl_618_1(((x_6860 - 1.0) + t_6870), (((y_6861 - a_6863) - 1.0) - t_6870), ((w_6862 + 2.0) - (t_6870 * 2.0)), &(if (i_6865 == 0) { K_6859.t1_.get() } else { (if ((i_6865 as f64) == (r_6864 - 1.0)) { K_6859.t3_.get() } else { K_6859.t2_.get() }) }), f64::NAN);
            self.f_px_616_2(((x_6860 - 1.0) + t_6870), (((y_6861 - a_6863) - 1.0) - t_6870), &K_6859.t1_.get(), f64::NAN);
            self.f_snowed_967_1(&k_6855, &S_6856, ((x_6860 - 1.0) + t_6870), ((x_6860 + w_6862) - t_6870), (((y_6861 - a_6863) - 1.0) - t_6870), (if (t_6870 < (r_6864 - 1.0)) { 0.7 } else { 0.0 }), (sd_6867 + (i_6865 as f64)));
            i_6865 = i_6865 + 1;
        }
        if ((k_6855.k1_.get() > 0.04) || (k_6855.k2_.get() > 0.04)) {
            q_6868 = (if (k_6855.k1_.get() > k_6855.k2_.get()) { k_6855.gold_.get() } else { self.f_C_1(&Arr::of(vec![196.0, 216.0, 255.0])) });;
            self.f_vl_619_0(((x_6860 + w_6862) - 1.0), ((y_6861 - a_6863) + 1.0), (a_6863 - 1.0), &q_6868, m::max((k_6855.k1_.get() * 0.75), (k_6855.k2_.get() * 0.4)));
        }
        i_2_9607 = 0;;
        'l2: while ((i_2_9607 as f64) < n_6866) {
            q_3_9611 = self.f_lit_969(&S_6856, (sd_6867 + ((i_2_9607 * 5) as f64)));;
            q_4_9612 = (if (q_3_9611 > 0.0) { self.f_mix_615(&K_6859.gl_.get(), &K_6859.wm_.get(), q_3_9611) } else { K_6859.gl_.get() });;
            self.f_rect_617_4((((x_6860 + 1.0) + ((i_2_9607 * 3) as f64)) + ((if (n_6866 < 2.0) { 1 } else { 0 }) as f64)), ((y_6861 - a_6863) + 2.0), (if ((w_6862 > 8.0) && (n_6866 < 3.0)) { 2 } else { 2 }), 2, &q_4_9612, f64::NAN);
            if (!(q_4_9612.clone().same(&K_6859.gl_.get())) && (k_6855.dw_.get() < 1.0)) {
                self.f_gl9_954_1(&k_6855, ((x_6860 + 2.0) + ((i_2_9607 * 3) as f64)), ((y_6861 - a_6863) + 3.0), 7, &Arr::of(vec![255.0, 172.0, 76.0]), ((0.3 * self.f_lit_969(&S_6856, (sd_6867 + ((i_2_9607 * 5) as f64)))) * (1.0 - k_6855.dw_.get())));
            }
            i_2_9607 = i_2_9607 + 1;
        }
        if (((sd_6867 == 1.0) || (sd_6867 == 6.0)) || (sd_6867 == 5.0)) {
            i_3_9608 = (if (sd_6867 == 6.0) { (x_6860 + 8.0) } else { (x_6860 + 6.0) });;
            self.f_rect_617_4(i_3_9608, (((y_6861 - a_6863) - r_6864) - 1.0), 2, 3, &W1_6872, f64::NAN);
            self.f_px_616_2(i_3_9608, (((y_6861 - a_6863) - r_6864) - 1.0), &W0_6871, f64::NAN);
            self.f_snowed_967_2(&k_6855, &S_6856, i_3_9608, (i_3_9608 + 1.0), (((y_6861 - a_6863) - r_6864) - 2.0), 0, 3);
        }
    }

    fn f_vl_619_1(&self, x_4161: i64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_0(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_village_971(&self, k_6873: &R<S12>, S_6874: &R<S8>, Q_6875: &Arr<Arr<f64>>) {
        let mut K_6876: R<S25> = <R<S25>>::u();
        let mut y_6877: i64 = 0;
        let mut i_6878: i64 = 0;
        let mut q_6879: Arr<f64> = <Arr<f64>>::u();
        let mut l_6880: f64 = f64::NAN;
        let mut l_2_9613: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9614: i64 = 0;
        let mut i_3_9615: i64 = 0;
        let mut i_4_9616: i64 = 0;
        let mut q_2_9617: Arr<f64> = <Arr<f64>>::u();
        K_6876 = { let t0: Arr<f64> = self.f_mix_615(&self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![255.0, 250.0, 240.0])), &self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![244.0, 216.0, 184.0])), (S_6874.d[10].get() * 0.85)); let t1: Arr<f64> = self.f_mix_615(&self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![204.0, 208.0, 232.0])), &self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![184.0, 160.0, 180.0])), (S_6874.d[10].get() * 0.85)); let t2: Arr<f64> = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![255.0, 140.0, 100.0])); let t3: Arr<f64> = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![232.0, 92.0, 72.0])); let t4: Arr<f64> = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![180.0, 68.0, 80.0])); let t5: Arr<f64> = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![100.0, 120.0, 172.0])); let t6: Arr<f64> = self.f_C_1(&Arr::of(vec![255.0, 216.0, 104.0])); let t7: Arr<f64> = self.f_mix_615(&Q_6875.get(11), &Q_6875.get(17), 0.4); R::new(S25 { w1_: JC::new(t0), w2_: JC::new(t1), t1_: JC::new(t2), t2_: JC::new(t3), t3_: JC::new(t4), gl_: JC::new(t5), wm_: JC::new(t6), ft_: JC::new(t7) }) };
        self.f_cypress_972(&k_6873, &S_6874, 41, 39, 8);
        self.f_house_970(&k_6873, &S_6874, &Q_6875, self.g_HS_6510.get(0), &K_6876);
        self.f_house_970(&k_6873, &S_6874, &Q_6875, self.g_HS_6510.get(1), &K_6876);
        self.f_rect_617_0(13, 21, 6, 17, &K_6876.w1_.get(), f64::NAN);
        self.f_rect_617_0(17, 21, 2, 17, &K_6876.w2_.get(), f64::NAN);
        self.f_hl_618_0(12, 26, 8, &K_6876.w2_.get(), f64::NAN);
        self.f_hl_618_0(12, 21, 8, &K_6876.w2_.get(), f64::NAN);
        if (k_6873.k1_.get() > 0.03) {
            self.f_vl_619_1(18, 22, 16, &k_6873.gold_.get(), (k_6873.k1_.get() * 0.75));
        }
        if (k_6873.k2_.get() > 0.03) {
            self.f_vl_619_1(18, 22, 16, &Arr::of(vec![196.0, 216.0, 255.0]), (k_6873.k2_.get() * 0.4));
        }
        l_6880 = self.f_lit_969(&S_6874, 9.0);;
        self.f_rect_617_0(15, 23, 2, 3, &self.f_mix_615(&K_6876.gl_.get(), &K_6876.wm_.get(), l_6880), f64::NAN);
        if ((l_6880 > 0.02) && (k_6873.dw_.get() < 1.0)) {
            self.f_gl9_954_0(&k_6873, 16, 24, 9, &Arr::of(vec![255.0, 172.0, 76.0]), ((0.4 * l_6880) * (1.0 - k_6873.dw_.get())));
        }
        self.f_rect_617_0(15, 30, 2, 2, &self.f_mix_615(&K_6876.gl_.get(), &K_6876.wm_.get(), self.f_lit_969(&S_6874, 14.0)), f64::NAN);
        i_6878 = 0;;
        'l1: while (i_6878 < 6) {
            self.f_hl_618_0((12 + (i32f(((i_6878 as f64) * 0.7)) | i32i(0))), (20 - i_6878), (8 - (2 * (i32f(((i_6878 as f64) * 0.7)) | i32i(0)))), &(if (i_6878 == 0) { K_6876.t3_.get() } else { K_6876.t2_.get() }), f64::NAN);
            self.f_px_616_0((12 + (i32f(((i_6878 as f64) * 0.7)) | i32i(0))), (20 - i_6878), &K_6876.t1_.get(), f64::NAN);
            self.f_px_616_0((13 + (i32f(((i_6878 as f64) * 0.7)) | i32i(0))), (20 - i_6878), &K_6876.t1_.get(), f64::NAN);
            self.f_snowed_967_0(&k_6873, &S_6874, (12 + (i32f(((i_6878 as f64) * 0.7)) | i32i(0))), (19 - (i32f(((i_6878 as f64) * 0.7)) | i32i(0))), (20 - i_6878), (if (i_6878 < 2) { 2 } else { 0 }), i_6878);
            i_6878 = i_6878 + 1;
        }
        i_2_9614 = 2;;
        'l2: while (i_2_9614 < 6) {
            self.f_house_970(&k_6873, &S_6874, &Q_6875, self.g_HS_6510.get(i_2_9614), &K_6876);
            i_2_9614 = i_2_9614 + 1;
        }
        self.f_cypress_972(&k_6873, &S_6874, 32, 46, 9);
        self.f_cypress_972(&k_6873, &S_6874, 2, 46, 8);
        q_6879 = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![240.0, 220.0, 200.0]));;
        l_2_9613 = self.f_hue_968(&k_6873, &Q_6875, &Arr::of(vec![184.0, 164.0, 176.0]));;
        i_3_9615 = 0;;
        'l3: while (i_3_9615 < 15) {
            y_6877 = (42 - i64f(m::round((m::sin(((((i_3_9615 as f64) + 0.5) / 15.0) * 3.141592653589793)) * 1.6))));;
            self.f_vl_619_1((61 + i_3_9615), y_6877, 4, &l_2_9613, f64::NAN);
            self.f_px_616_0((61 + i_3_9615), y_6877, &q_6879, f64::NAN);
            self.f_px_616_0((61 + i_3_9615), (y_6877 + 1), &q_6879, f64::NAN);
            if (S_6874.d[10].get() > 0.4) {
                self.f_px_616_0((61 + i_3_9615), y_6877, &k_6873.sc_.get(), f64::NAN);
            }
            i_3_9615 = i_3_9615 + 1;
        }
        i_4_9616 = (if (S_6874.d[20].get() > 0.5) { 1 } else { 0 });;
        q_2_9617 = self.f_mix_615(&Q_6875.get(16), &Q_6875.get(17), 0.35);;
        self.f_rect_617_0(64, 43, 3, (3 - i_4_9616), &q_2_9617, f64::NAN);
        self.f_rect_617_0(69, 43, 3, (3 - i_4_9616), &q_2_9617, f64::NAN);
        self.f_px_616_0(64, 43, &l_2_9613, f64::NAN);
        self.f_px_616_0(71, 43, &l_2_9613, f64::NAN);
    }

    fn f_smoke_979(&self, k_6959: &R<S12>, S_6960: &R<S8>, Q_6961: &Arr<Arr<f64>>) {
        let mut i_6962: i64 = 0;
        let mut p_6963: f64 = f64::NAN;
        let mut x_6964: f64 = f64::NAN;
        let mut y_6965: f64 = f64::NAN;
        let mut h_6966: i64 = 0;
        let mut n_6967: i64 = 0;
        let mut q_6968: Arr<f64> = <Arr<f64>>::u();
        let mut a_6969: f64 = f64::NAN;
        let mut v_6970: f64 = f64::NAN;
        let mut wn_6971: f64 = f64::NAN;
        q_6968 = self.f_mix_615(&self.f_mix_615(&Q_6961.get(2), &Q_6961.get(5), 0.35), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 + (0.4 * k_6959.dw_.get())));
        v_6970 = S_6960.d[49].get();
        wn_6971 = m::min(1.0, S_6960.d[57].get());
        if (v_6970 < 0.05) {
            return;
        }
        n_6967 = 0;;
        'l1: while (n_6967 < 2) {
            i_6962 = 0;;
            'l2: while (i_6962 < 11) {
                p_6963 = ((((k_6959.t_.get() * 0.05) + ((i_6962 as f64) / 11.0)) + ((n_6967 as f64) * 0.4)) % 1.0);;
                y_6965 = (((if (n_6967 != 0) { 32 } else { 21 }) as f64) - ((p_6963 * 12.0) * (1.0 - (wn_6971 * 0.7))));;
                x_6964 = (((((if (n_6967 != 0) { 15 } else { 34 }) as f64) + (m::sin(((p_6963 * 6.0) + (i_6962 as f64))) * 1.2)) + ((p_6963 * p_6963) * (4.0 + (wn_6971 * 26.0)))) + ((p_6963 * wn_6971) * 8.0));;
                a_6969 = (((v_6970 * 0.42) * (1.0 - p_6963)) * m::min(1.0, (p_6963 * 6.0)));;
                h_6966 = (if (p_6963 < 0.3) { 2 } else { 3 });;
                self.f_hl_618_0(i64f(m::round(x_6964)), i64f(m::round(y_6965)), h_6966, &q_6968, a_6969);
                self.f_hl_618_0((i64f(m::round(x_6964)) + 1), (i64f(m::round(y_6965)) - 1), h_6966, &q_6968, a_6969);
                i_6962 = i_6962 + 1;
            }
            n_6967 = n_6967 + 1;
        }
    }

    fn f_spills_966(&self, k_6833: &R<S12>, S_6834: &R<S8>, Q_6835: &Arr<Arr<f64>>) {
        let mut v_6836: f64 = f64::NAN;
        let mut i_6837: i64 = 0;
        let mut q_6838: [f64; 3] = <[f64; 3]>::u();
        let mut c_6839: Arr<f64> = <Arr<f64>>::u();
        v_6836 = self.f_clamp_2_0(((S_6834.d[20].get() * 1.6) - 0.55), 0, 1);
        c_6839 = self.f_mix_615(&Q_6835.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 + (0.2 * k_6833.dw_.get())));
        if (v_6836 < 0.03) {
            return;
        }
        i_6837 = 0;;
        'l1: while (i_6837 < self.g_SPILL_6494.r().len()) {
            q_6838 = self.g_SPILL_6494.r().get(i_6837);;
            if ((((((k_6833.t_.get() * 2.2) - (q_6838[1] * 0.23)) + (q_6838[2] * 0.37)) + 90.0) % 1.0) < 0.72) {
                self.f_px_616_2(q_6838[0], q_6838[1], &c_6839, (v_6836 * 0.9));
                self.f_px_616_2((q_6838[0] + 1.0), q_6838[1], &c_6839, (v_6836 * 0.5));
                self.f_px_616_2(q_6838[0], (q_6838[1] + 1.0), &c_6839, (v_6836 * 0.45));
            }
            i_6837 = i_6837 + 1;
        }
    }

    fn f_rect_617_5(&self, x_4144: f64, y_4145: i64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(y_4145);
        x1_4154 = 128.min((i64f(m::floor(x_4144)) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_vl_619_2(&self, x_4161: f64, y_4162: i64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_5(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
    }

    fn f_px_616_3(&self, x_4139: f64, y_4140: i64, q_4141: &Arr<f64>, a_4142: f64) {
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

    fn f_rect_617_6(&self, x_4144: f64, y_4145: i64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(i64f(m::floor(x_4144)));
        y0_4153 = 0.max(y_4145);
        x1_4154 = m::min(128.0, ((i64f(m::floor(x_4144)) as f64) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4156: f64, y_4157: i64, w_4158: f64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_6(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_barrel_991(&self, k_7132: &R<S12>, S_7133: &R<S8>, Q_7134: &Arr<Arr<f64>>) {
        let mut v_7135: f64 = f64::NAN;
        let mut p_7136: f64 = f64::NAN;
        let mut y_7137: f64 = f64::NAN;
        let mut x_7138: f64 = f64::NAN;
        let mut r_7139: f64 = f64::NAN;
        let mut a_7140: Arr<f64> = <Arr<f64>>::u();
        let mut b_7141: Arr<f64> = <Arr<f64>>::u();
        let mut c_7142: Arr<f64> = <Arr<f64>>::u();
        let mut i_7143: i64 = 0;
        let mut h_7144: i64 = 0;
        let mut n_7145: i64 = 0;
        let mut p_2_9724: i64 = 0;
        let mut y_2_9725: i64 = 0;
        let mut x_2_9726: f64 = f64::NAN;
        v_7135 = S_7133.w_.r().get(6);
        if ((v_7135 < 0.3) && (S_7133.d[5].get() > 16.0)) {
            return;
        }
        if (S_7133.d[5].get() > 16.0) {
            return;
        }
        p_7136 = (S_7133.d[5].get() / 16.0);
        y_7137 = (41.0 + ((p_7136 * p_7136) * 28.0));
        x_7138 = (self.f_rv_955(y_7137, 1) + (2.0 * m::sin((p_7136 * 11.0))));
        r_7139 = (1.4 + (p_7136 * 3.4));
        a_7140 = self.f_hue_968(&k_7132, &Q_7134, &Arr::of(vec![216.0, 144.0, 88.0]));
        b_7141 = self.f_hue_968(&k_7132, &Q_7134, &Arr::of(vec![140.0, 84.0, 80.0]));
        c_7142 = self.f_hue_968(&k_7132, &Q_7134, &Arr::of(vec![232.0, 220.0, 208.0]));
        h_7144 = i64f(m::round(r_7139));
        y_7137 = (y_7137 + (m::sin((k_7132.t_.get() * 3.0)) * 0.5));;
        if (p_7136 < 0.12) {
            return;
        }
        n_7145 = 2.max(i64f(m::round((r_7139 * 2.4))));
        x_2_9726 = (i64f(m::round((x_7138 - ((n_7145 as f64) / 2.0)))) as f64);;
        y_2_9725 = i64f(m::round(y_7137));;
        i_7143 = 0;;
        'l1: while (i_7143 < n_7145) {
            p_2_9724 = (if ((h_7144 > 2) && ((i_7143 == 0) || (i_7143 == (n_7145 - 1)))) { 1 } else { 0 });;
            self.f_vl_619_2((x_2_9726 + (i_7143 as f64)), (((y_2_9725 - h_7144) + 1) + p_2_9724), (h_7144 - p_2_9724), &(if ((n_7145 > 5) && ((i_7143 == 2) || (i_7143 == (n_7145 - 3)))) { self.f_hue_968(&k_7132, &Q_7134, &Arr::of(vec![60.0, 48.0, 68.0])) } else { b_7141.clone() }), f64::NAN);
            if ((n_7145 < 6) || ((i_7143 != 2) && (i_7143 != (n_7145 - 3)))) {
                self.f_px_616_3((x_2_9726 + (i_7143 as f64)), (((y_2_9725 - h_7144) + 1) + p_2_9724), &a_7140, f64::NAN);
            }
            i_7143 = i_7143 + 1;
        }
        x_2_9726 = (x_2_9726 + ((n_7145 as f64) / 2.0));;
        self.f_hl_618_2((x_2_9726 - (r_7139 * 1.5)), (y_2_9725 + 1), (r_7139 * 3.0), &c_7142, 0.6);
    }

    fn f_pools_1008(&self, k_7281: &R<S12>, S_7282: &R<S8>, Q_7283: &Arr<Arr<f64>>, v_7284: f64) {
        let l_g_PW_6583 = self.g_PW_6583.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7285: i64 = 0;
        let mut j_7286: i64 = 0;
        let mut sq_7287: Arr<f64> = <Arr<f64>>::u();
        let mut h_7288: f64 = f64::NAN;
        let mut y_7289: i64 = 0;
        let mut lv_7290: f64 = f64::NAN;
        let mut gw_7291: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_9789: f64 = f64::NAN;
        let mut h_3_9790: f64 = f64::NAN;
        let mut h_5_9792: f64 = f64::NAN;
        i_7285 = (24 * 128);
        j_7286 = (i_7285 * 3);
        sq_7287 = Q_7283.get(17);
        lv_7290 = ((0.26 * v_7284) * (k_7281.dw_.get() + (0.4 * k_7281.uW_.get())));
        gw_7291 = self.f_mix_615(&Arr::of(vec![255.0, 246.0, 200.0]), &Q_7283.get(2), 0.3);
        'l1: while (i_7285 < 8192) {
            'c1: {
                if !(self.g_GT_6482.r().geti(i_7285) != 0) {
                    break 'c1;
                }
                y_7289 = (i32i(i_7285) >> (7 & 31));;
                h_7288 = (((((i32i(i_7285) & i32i(127)) as f64) + (((y_7289 - 36) as f64) * 0.9)) - S_7282.d[45].get()) + l_g_PW_6583.get(y_7289));;
                h_7288 = (h_7288 - ((i64f(m::round((h_7288 / 104.0))) * 104) as f64));;
                h_2_9789 = (m::abs(h_7288) / 24.0);;
                if (h_2_9789 < 0.95) {
                    h_3_9790 = (self.f_clamp_2_0(((0.95 - h_2_9789) * 5.0), 0, 1) * lv_7290);;
                    { let t0 = j_7286; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((gw_7291.get(0) - (l_g_fb_5.geti(j_7286) as f64)) * h_3_9790)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7286 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((gw_7291.get(1) - (l_g_fb_5.geti((j_7286 + 1)) as f64)) * h_3_9790)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7286 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((gw_7291.get(2) - (l_g_fb_5.geti((j_7286 + 2)) as f64)) * h_3_9790)); l_g_fb_5.set(t6, t8);  };
                    break 'c1;
                }
                h_5_9792 = ((self.f_smooth01_150(h_2_9789, 0.95, 1.25) * 0.4) * v_7284);;
                { let t9 = j_7286; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((sq_7287.get(0) - (l_g_fb_5.geti(j_7286) as f64)) * h_5_9792)); l_g_fb_5.set(t9, t11);  };
                { let t12 = (j_7286 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((sq_7287.get(1) - (l_g_fb_5.geti((j_7286 + 1)) as f64)) * h_5_9792)); l_g_fb_5.set(t12, t14);  };
                { let t15 = (j_7286 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((sq_7287.get(2) - (l_g_fb_5.geti((j_7286 + 2)) as f64)) * h_5_9792)); l_g_fb_5.set(t15, t17);  };
            }
            i_7285 = i_7285 + 1; j_7286 = (j_7286 + 3);;
        }
    }

    fn f_shadow_1009(&self, k_7292: &R<S12>, S_7293: &R<S8>, Q_7294: &Arr<Arr<f64>>) {
        let mut v_7295: f64 = f64::NAN;
        let mut x_7296: i64 = 0;
        let mut y_7297: i64 = 0;
        let mut d_7298: f64 = f64::NAN;
        let mut d_2_9794: f64 = f64::NAN;
        v_7295 = (((k_7292.dw_.get() * ((((S_7293.w_.r().get(0) + (S_7293.w_.r().get(1) * 0.6)) + S_7293.w_.r().get(2)) + S_7293.w_.r().get(10)) + (S_7293.w_.r().get(9) * 0.4))) * S_7293.d[31].get()) * 0.42);
        if (v_7295 < 0.03) {
            return;
        }
        y_7297 = 54;;
        'l1: while (y_7297 < 62) {
            x_7296 = 60;;
            'l2: while (x_7296 < 128) {
                d_7298 = (((((x_7296 as f64) - S_7293.d[29].get()) - 7.0) - (S_7293.d[0].get() * 0.5)) / 13.0);;
                d_2_9794 = ((d_7298 * d_7298) + ((((y_7297 - 58) * (y_7297 - 58)) as f64) / 7.0));;
                if ((d_2_9794 < 1.0) && (self.g_GT_6482.r().geti(((y_7297 * 128) + x_7296)) > 4)) {
                    self.f_px_616_0(x_7296, y_7297, &Q_7294.get(17), v_7295);
                }
                x_7296 = x_7296 + 1;
            }
            y_7297 = y_7297 + 1;
        }
    }

    fn f_n2_944_1(&self, x_6590: f64, y_6591: i64) -> f64 {
        let l_g_NV_6470 = self.g_NV_6470.sl();
        let mut i_6592: i64 = 0;
        let mut j_6593: i64 = 0;
        let mut f_6594: f64 = f64::NAN;
        let mut g_6595: i64 = 0;
        let mut a_6596: i64 = 0;
        let mut b_6597: i64 = 0;
        let mut c_6598: i64 = 0;
        let mut d_6599: i64 = 0;
        let mut p_6600: f64 = f64::NAN;
        let mut q_6601: f64 = f64::NAN;
        let mut f_2_9477: f64 = f64::NAN;
        let mut g_2_9478: i64 = 0;
        i_6592 = i64f(m::floor(x_6590));
        j_6593 = y_6591;
        f_6594 = (x_6590 - (i_6592 as f64));
        g_6595 = (y_6591 - j_6593);
        f_2_9477 = ((f_6594 * f_6594) * (3.0 - (2.0 * f_6594)));;
        g_2_9478 = ((g_6595 * g_6595) * (3 - (2 * g_6595)));;
        a_6596 = i32i(i32i((i32i(j_6593) & i32i(31))) << (5 & 31));
        b_6597 = i32i(i32i((i32i((j_6593 + 1)) & i32i(31))) << (5 & 31));
        c_6598 = (i32i(i_6592) & i32i(31));
        d_6599 = (i32i((i_6592 + 1)) & i32i(31));
        p_6600 = l_g_NV_6470.get((a_6596 + c_6598));
        q_6601 = l_g_NV_6470.get((b_6597 + c_6598));
        p_6600 = (p_6600 + ((l_g_NV_6470.get((a_6596 + d_6599)) - p_6600) * f_2_9477));;
        q_6601 = (q_6601 + ((l_g_NV_6470.get((b_6597 + d_6599)) - q_6601) * f_2_9477));;
        return (p_6600 + ((q_6601 - p_6600) * (g_2_9478 as f64)));
    }

    fn f_fogsea_1006(&self, k_7261: &R<S12>, S_7262: &R<S8>, q_7263: &Arr<f64>, wf_7264: f64, m_7265: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7266: i64 = 0;
        let mut y_7267: i64 = 0;
        let mut v_7268: f64 = f64::NAN;
        let mut j_7269: i64 = 0;
        let mut L_7270: f64 = f64::NAN;
        let mut n_7271: f64 = f64::NAN;
        let mut e_7272: f64 = f64::NAN;
        let mut c_7273: Arr<f64> = <Arr<f64>>::u();
        let mut a_7274: f64 = f64::NAN;
        let mut d_7276: Arr<f64> = <Arr<f64>>::u();
        let mut top_7277: Arr<f64> = <Arr<f64>>::u();
        let mut h_7278: f64 = f64::NAN;
        let mut y_3_9776: i64 = 0;
        let mut x_3_9779: i64 = 0;
        let mut j_3_9781: i64 = 0;
        d_7276 = self.f_mix_615(&q_7263, &k_7261.Qq_.r().get(17), 0.16);
        top_7277 = self.f_mix_615(&q_7263, &Arr::of(vec![255.0, 255.0, 255.0]), (0.16 + (0.3 * k_7261.dw_.get())));
        if (wf_7264 < 0.02) {
            return;
        }
        if (m_7265 == 1) {
            y_7267 = 20;;
            'l1: while (y_7267 < 38) {
                a_7274 = ((0.42 * wf_7264) * self.f_clamp_2_0((((y_7267 - 18) as f64) / 14.0), 0, 1));;
                x_7266 = 0;; j_7269 = ((y_7267 * 128) * 3);;
                'l2: while (x_7266 < 128) {
                    { let t0 = j_7269; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7263.get(0) - (l_g_fb_5.geti(j_7269) as f64)) * a_7274)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7269 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7263.get(1) - (l_g_fb_5.geti((j_7269 + 1)) as f64)) * a_7274)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7269 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7263.get(2) - (l_g_fb_5.geti((j_7269 + 2)) as f64)) * a_7274)); l_g_fb_5.set(t6, t8);  };
                    x_7266 = x_7266 + 1; j_7269 = (j_7269 + 3);;
                }
                y_7267 = y_7267 + 1;
            }
        }
        x_3_9779 = 0;;
        'l3: while (x_3_9779 < 128) {
            n_7271 = (self.f_n2_944_0(((((x_3_9779 as f64) * 0.045) - (k_7261.t_.get() * (if (m_7265 == 1) { 0.09 } else { 0.14 }))) + ((m_7265 * 7) as f64)), ((k_7261.t_.get() * 0.05) + (m_7265 as f64))) + (0.35 * self.f_n2_944_1((((x_3_9779 as f64) * 0.13) - (k_7261.t_.get() * 0.16)), (9 + m_7265))));;
            L_7270 = ((((if (m_7265 == 1) { 33 } else { 46 }) as f64) + (n_7271 * 7.0)) + (16.0 * (1.0 - wf_7264)));;
            if ((m_7265 == 1) && (x_3_9779 > 96)) {
                L_7270 = m::max(L_7270, (35.5 + (n_7271 * 2.0)));;
            }
            y_3_9776 = i64f(m::floor(L_7270));;
            'l4: while (y_3_9776 < 64) {
                'c4: {
                    e_7272 = ((y_3_9776 as f64) - L_7270);;
                    v_7268 = ((wf_7264 * self.f_clamp_2_0(((e_7272 + 0.5) / 3.0), 0, 1)) * (if (m_7265 == 1) { 0.93 } else { 0.96 }));;
                    if (v_7268 <= 0.0) {
                        break 'c4;
                    }
                    h_7278 = self.f_n2_944_0(((((x_3_9779 as f64) * 0.03) - (k_7261.t_.get() * 0.07)) + ((m_7265 * 3) as f64)), (((y_3_9776 as f64) * 0.16) + (m_7265 as f64)));;
                    c_7273 = (if (e_7272 < 3.0) { top_7277.clone() } else { (if (h_7278 > 0.56) { top_7277.clone() } else { (if (h_7278 < 0.36) { d_7276.clone() } else { q_7263.clone() }) }) });;
                    j_3_9781 = (((y_3_9776 * 128) + x_3_9779) * 3);;
                    { let t9 = j_3_9781; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_7273.get(0) - (l_g_fb_5.geti(j_3_9781) as f64)) * v_7268)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (j_3_9781 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_7273.get(1) - (l_g_fb_5.geti((j_3_9781 + 1)) as f64)) * v_7268)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (j_3_9781 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_7273.get(2) - (l_g_fb_5.geti((j_3_9781 + 2)) as f64)) * v_7268)); l_g_fb_5.set(t15, t17);  };
                }
                y_3_9776 = y_3_9776 + 1;
            }
            x_3_9779 = x_3_9779 + 1;
        }
    }

    fn f_m_975(&self, a_6928: &Arr<f64>, k_6915: &R<S12>, Q_6917: &Arr<Arr<f64>>, l_6918: f64) -> Arr<f64> {
        return self.f_mix_615(&self.f_hue_968(&k_6915, &Q_6917, &a_6928), &Arr::of(vec![255.0, 160.0, 80.0]), (0.16 * l_6918));
    }

    fn f_rect_617_7(&self, x_4144: i64, y_4145: i64, w_4146: f64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: f64 = f64::NAN;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(y_4145);
        x1_4154 = m::min(128.0, ((x_4144 as f64) + w_4146));
        y1_4155 = 64.min((y_4145 + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while ((i_4150 as f64) < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_hl_618_3(&self, x_4156: i64, y_4157: i64, w_4158: f64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_7(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_casks_974(&self, k_6915: &R<S12>, S_6916: &R<S8>, Q_6917: &Arr<Arr<f64>>) {
        let mut l_6918: f64 = f64::NAN;
        let mut o1_6920: Arr<f64> = <Arr<f64>>::u();
        let mut o2_6921: Arr<f64> = <Arr<f64>>::u();
        let mut o3_6922: Arr<f64> = <Arr<f64>>::u();
        let mut ir_6923: Arr<f64> = <Arr<f64>>::u();
        let mut i_6924: i64 = 0;
        let mut w_6925: f64 = f64::NAN;
        let mut x_6926: i64 = 0;
        let mut n_6927: i64 = 0;
        let mut i_2_9629: i64 = 0;
        let mut w_3_9631: i64 = 0;
        let mut x_3_9633: i64 = 0;
        l_6918 = S_6916.d[7].get();
        o1_6920 = self.f_m_975(&Arr::of(vec![180.0, 120.0, 80.0]), &k_6915, &Q_6917, l_6918);
        o2_6921 = self.f_m_975(&Arr::of(vec![140.0, 84.0, 64.0]), &k_6915, &Q_6917, l_6918);
        o3_6922 = self.f_m_975(&Arr::of(vec![100.0, 60.0, 60.0]), &k_6915, &Q_6917, l_6918);
        ir_6923 = self.f_m_975(&Arr::of(vec![48.0, 40.0, 60.0]), &k_6915, &Q_6917, l_6918);
        i_6924 = 0;;
        'l1: while (i_6924 < 10) {
            w_6925 = self.g_CSK_6519.get(i_6924);;
            x_6926 = (104 - (i32f(w_6925) >> (1 & 31)));;
            self.f_hl_618_3(x_6926, (49 + i_6924), w_6925, &o2_6921, f64::NAN);
            self.f_hl_618_0((x_6926 + 1), (49 + i_6924), 2, &o1_6920, f64::NAN);
            self.f_px_616_0((x_6926 + 4), (49 + i_6924), &o3_6922, f64::NAN);
            self.f_px_616_3((((x_6926 as f64) + w_6925) - 1.0), (49 + i_6924), &o3_6922, f64::NAN);
            if ((i_6924 == 2) || (i_6924 == 7)) {
                self.f_hl_618_3(x_6926, (49 + i_6924), w_6925, &ir_6923, f64::NAN);
            }
            i_6924 = i_6924 + 1;
        }
        self.f_hl_618_0(102, 49, 4, &o3_6922, f64::NAN);
        i_2_9629 = 0;;
        'l2: while (i_2_9629 < 11) {
            n_6927 = (if ((i_2_9629 == 0) || (i_2_9629 == 10)) { 5 } else { (if ((i_2_9629 < 3) || (i_2_9629 > 7)) { 7 } else { 9 }) });;
            x_3_9633 = (109 + i_2_9629);;
            w_3_9631 = (54 - (i32i(n_6927) >> (1 & 31)));;
            self.f_vl_619_1(x_3_9633, w_3_9631, n_6927, &o2_6921, f64::NAN);
            self.f_vl_619_1(x_3_9633, (w_3_9631 + 1), 2, &o1_6920, f64::NAN);
            self.f_px_616_0(x_3_9633, 54, &o3_6922, f64::NAN);
            self.f_vl_619_1(x_3_9633, ((w_3_9631 + n_6927) - 2), 2, &o3_6922, f64::NAN);
            if ((i_2_9629 == 2) || (i_2_9629 == 8)) {
                self.f_vl_619_1(x_3_9633, w_3_9631, n_6927, &ir_6923, f64::NAN);
            }
            i_2_9629 = i_2_9629 + 1;
        }
        self.f_rect_617_0(114, 51, 1, 1, &ir_6923, f64::NAN);
        self.f_hl_618_0(108, 58, 3, &o3_6922, f64::NAN);
        self.f_hl_618_0(118, 58, 3, &o3_6922, f64::NAN);
    }

    fn f_barnback_976(&self, k_6929: &R<S12>, S_6930: &R<S8>, Q_6931: &Arr<Arr<f64>>) {
        let mut i_6932: i64 = 0;
        let mut a_6933: Arr<f64> = <Arr<f64>>::u();
        let mut b_6934: Arr<f64> = <Arr<f64>>::u();
        let mut be_6935: Arr<f64> = <Arr<f64>>::u();
        let mut h1_6936: Arr<f64> = <Arr<f64>>::u();
        let mut h2_6937: Arr<f64> = <Arr<f64>>::u();
        let mut l_6938: f64 = f64::NAN;
        let mut n_6939: i64 = 0;
        let mut y_6940: i64 = 0;
        let mut i_2_9635: i64 = 0;
        let mut i_3_9636: i64 = 0;
        a_6933 = self.f_mix_615(&self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![20.0, 12.0, 36.0])), &Q_6931.get(17), 0.06);
        b_6934 = self.f_mix_615(&self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![40.0, 28.0, 56.0])), &Q_6931.get(17), 0.06);
        be_6935 = self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![140.0, 92.0, 84.0]));
        h1_6936 = self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![200.0, 164.0, 88.0]));
        h2_6937 = self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![148.0, 116.0, 76.0]));
        l_6938 = S_6930.d[7].get();
        self.f_rect_617_0(96, 42, 26, 18, &a_6933, f64::NAN);
        i_6932 = 0;;
        'l1: while (i_6932 < 5) {
            self.f_vl_619_1((99 + (i_6932 * 5)), 48, 11, &b_6934, f64::NAN);
            i_6932 = i_6932 + 1;
        }
        i_2_9635 = 97;;
        'l2: while (i_2_9635 < 121) {
            n_6939 = i64f(m::round(((1.6 + (1.5 * m::sin((((i_2_9635 as f64) * 0.33) + 1.0)))) + self.f_hsh_84_0(((i_2_9635 as f64) * 1.7)))));
            if (n_6939 > 3) {
                n_6939 = 3;;
            }
            y_6940 = 0;
            'l3: while (y_6940 < n_6939) {
                self.f_px_616_0(i_2_9635, (46 - y_6940), &(if ((((i_2_9635 * 3) + (y_6940 * 5)) % 7) < 3) { h2_6937.clone() } else { h1_6936.clone() }), f64::NAN);
                y_6940 = y_6940 + 1;
            }
            i_2_9635 = i_2_9635 + 1;
        }
        self.f_hl_618_0(97, 47, 24, &be_6935, f64::NAN);
        self.f_px_616_0(103, 48, &be_6935, f64::NAN);
        self.f_px_616_0(115, 48, &be_6935, f64::NAN);
        self.f_hl_618_0(96, 59, 26, &self.f_hue_968(&k_6929, &Q_6931, &Arr::of(vec![140.0, 108.0, 112.0])), f64::NAN);
        self.f_casks_974(&k_6929, &S_6930, &Q_6931);
        if (l_6938 > 0.02) {
            i_3_9636 = 0;;
            'l4: while (i_3_9636 < 12) {
                self.f_hl_618_0(97, (48 + i_3_9636), (16 - (i32i(i_3_9636) >> (1 & 31))), &Arr::of(vec![255.0, 168.0, 96.0]), (0.12 * l_6938));
                i_3_9636 = i_3_9636 + 1;
            }
        }
    }

    fn f_track_978(&self, k_6953: &R<S12>, S_6954: &R<S8>, Q_6955: &Arr<Arr<f64>>) {
        let mut x_6956: i64 = 0;
        let mut a_6957: Arr<f64> = <Arr<f64>>::u();
        let mut b_6958: Arr<f64> = <Arr<f64>>::u();
        a_6957 = self.f_hue_968(&k_6953, &Q_6955, &Arr::of(vec![140.0, 116.0, 132.0]));
        b_6958 = self.f_hue_968(&k_6953, &Q_6955, &Arr::of(vec![220.0, 216.0, 228.0]));
        x_6956 = 69;;
        'l1: while (x_6956 < 123) {
            if ((x_6956 % 4) < 2) {
                self.f_px_616_0(x_6956, 61, &a_6957, f64::NAN);
            }
            self.f_px_616_0(x_6956, 60, &b_6958, (if (S_6954.d[10].get() > 0.6) { 0.35 } else { 0.9 }));
            x_6956 = x_6956 + 1;
        }
    }

    fn f_cart_986(&self, k_7063: &R<S12>, S_7064: &R<S8>, Q_7065: &Arr<Arr<f64>>, x_7066: f64) {
        let mut a_7067: Arr<f64> = <Arr<f64>>::u();
        let mut b_7068: Arr<f64> = <Arr<f64>>::u();
        let mut c_7069: Arr<f64> = <Arr<f64>>::u();
        let mut i_7070: i64 = 0;
        let mut X_7071: i64 = 0;
        let mut x_2_9684: i64 = 0;
        a_7067 = self.f_hue_968(&k_7063, &Q_7065, &Arr::of(vec![200.0, 132.0, 88.0]));
        b_7068 = self.f_hue_968(&k_7063, &Q_7065, &Arr::of(vec![140.0, 84.0, 88.0]));
        c_7069 = self.f_hue_968(&k_7063, &Q_7065, &Arr::of(vec![84.0, 60.0, 88.0]));
        x_2_9684 = i64f(m::round(x_7066));;
        self.f_hl_618_0((x_2_9684 - 10), 56, 21, &a_7067, f64::NAN);
        self.f_hl_618_0((x_2_9684 - 10), 57, 21, &b_7068, f64::NAN);
        i_7070 = (-1);;
        'l1: while (i_7070 < 2) {
            X_7071 = (x_2_9684 + (i_7070 * 6));;
            self.f_hl_618_0((X_7071 - 1), 57, 3, &c_7069, f64::NAN);
            self.f_hl_618_0((X_7071 - 2), 58, 5, &c_7069, f64::NAN);
            self.f_hl_618_0((X_7071 - 1), 59, 3, &c_7069, f64::NAN);
            self.f_px_616_0(X_7071, 58, &a_7067, f64::NAN);
            i_7070 = (i_7070 + 2);;
        }
    }

    fn f_basket_987(&self, k_7072: &R<S12>, S_7073: &R<S8>, Q_7074: &Arr<Arr<f64>>, x_7075: f64, y_7076: f64) {
        let mut a_7077: Arr<f64> = <Arr<f64>>::u();
        let mut b_7078: Arr<f64> = <Arr<f64>>::u();
        let mut c_7079: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9686: i64 = 0;
        let mut y_2_9687: i64 = 0;
        a_7077 = self.f_hue_968(&k_7072, &Q_7074, &Arr::of(vec![224.0, 160.0, 96.0]));
        b_7078 = self.f_hue_968(&k_7072, &Q_7074, &Arr::of(vec![168.0, 104.0, 80.0]));
        c_7079 = self.f_hue_968(&k_7072, &Q_7074, &Arr::of(vec![124.0, 76.0, 80.0]));
        x_2_9686 = i64f(m::round(x_7075));;
        y_2_9687 = i64f(m::round(y_7076));;
        self.f_rect_617_0((x_2_9686 - 3), (y_2_9687 - 4), 7, 4, &a_7077, f64::NAN);
        self.f_rect_617_0((x_2_9686 + 1), (y_2_9687 - 4), 3, 4, &b_7078, f64::NAN);
        self.f_hl_618_0((x_2_9686 - 3), (y_2_9687 - 4), 7, &c_7079, f64::NAN);
        self.f_hl_618_0((x_2_9686 - 3), (y_2_9687 - 2), 7, &b_7078, f64::NAN);
    }

    fn f_lineto_985_0(&self, x0_7055: f64, y0_7056: f64, x1_7057: f64, y1_7058: f64, q_7059: &Arr<f64>, a_7060: f64) {
        let mut n_7061: i64 = 0;
        let mut i_7062: i64 = 0;
        n_7061 = 1.max(i64f(m::ceil(m::max(m::abs((x1_7057 - x0_7055)), m::abs((y1_7058 - y0_7056))))));
        i_7062 = 0;;
        'l1: while (i_7062 <= n_7061) {
            self.f_px_616_0(i64f(m::round(self.f_lerp_3_1(x0_7055, x1_7057, ((i_7062 as f64) / (n_7061 as f64))))), i64f(m::round(self.f_lerp_3_1(y0_7056, y1_7058, ((i_7062 as f64) / (n_7061 as f64))))), &q_7059, a_7060);
            i_7062 = i_7062 + 1;
        }
    }

    fn f_px_616_4(&self, x_4139: f64, y_4140: f64, q_4141: [f64; 3], a_4142: f64) {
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

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7517: f64 = f64::NAN;
        n_2_7517 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7517 - (i64f(m::floor(n_2_7517)) as f64));
    }

    fn f_vl_619_3(&self, x_4161: f64, y_4162: f64, h_4163: i64, q_4164: &Arr<f64>, a_4165: f64) {
        self.f_rect_617_4(x_4161, y_4162, 1, h_4163, &q_4164, a_4165);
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

    fn f_rect_617_8(&self, x_4144: i64, y_4145: f64, w_4146: i64, h_4147: i64, q_4148: &Arr<f64>, a_4149: f64) {
        let mut i_4150: i64 = 0;
        let mut j_4151: i64 = 0;
        let mut x0_4152: i64 = 0;
        let mut y0_4153: i64 = 0;
        let mut x1_4154: i64 = 0;
        let mut y1_4155: i64 = 0;
        let mut q_2_8701: Arr<f64> = <Arr<f64>>::u();
        x0_4152 = 0.max(x_4144);
        y0_4153 = 0.max(i64f(m::floor(y_4145)));
        x1_4154 = 128.min((x_4144 + w_4146));
        y1_4155 = 64.min((i64f(m::floor(y_4145)) + h_4147));
        q_2_8701 = self.f_C_1(&q_4148);;
        j_4151 = y0_4153;;
        'l1: while (j_4151 < y1_4155) {
            i_4150 = x0_4152;;
            'l2: while (i_4150 < x1_4154) {
                self.f_px_616_0(i_4150, j_4151, &q_2_8701, a_4149);
                i_4150 = i_4150 + 1;
            }
            j_4151 = j_4151 + 1;
        }
    }

    fn f_lineto_985_1(&self, x0_7055: i64, y0_7056: i64, x1_7057: f64, y1_7058: f64, q_7059: &Arr<f64>, a_7060: f64) {
        let mut n_7061: i64 = 0;
        let mut i_7062: i64 = 0;
        n_7061 = 1.max(i64f(m::ceil(m::max(m::abs((x1_7057 - (x0_7055 as f64))), m::abs((y1_7058 - (y0_7056 as f64)))))));
        i_7062 = 0;;
        'l1: while (i_7062 <= n_7061) {
            self.f_px_616_0(i64f(m::round(self.f_lerp_3_2(x0_7055, x1_7057, ((i_7062 as f64) / (n_7061 as f64))))), i64f(m::round(self.f_lerp_3_2(y0_7056, y1_7058, ((i_7062 as f64) / (n_7061 as f64))))), &q_7059, a_7060);
            i_7062 = i_7062 + 1;
        }
    }

    fn f_tarp_989(&self, k_7102: &R<S12>, S_7103: &R<S8>, Q_7104: &Arr<Arr<f64>>, cx_7105: f64) {
        let mut v_7106: f64 = f64::NAN;
        let mut i_7107: i64 = 0;
        let mut j_7108: i64 = 0;
        let mut h_7109: f64 = f64::NAN;
        let mut x_7110: i64 = 0;
        let mut y_7111: f64 = f64::NAN;
        let mut n_7112: i64 = 0;
        let mut a_7113: Arr<f64> = <Arr<f64>>::u();
        let mut b_7114: Arr<f64> = <Arr<f64>>::u();
        let mut c_7115: Arr<f64> = <Arr<f64>>::u();
        let mut d_7116: Arr<f64> = <Arr<f64>>::u();
        let mut q_7117: Arr<f64> = <Arr<f64>>::u();
        let mut fl_7118: f64 = f64::NAN;
        let mut on_7119: i64 = 0;
        let mut e_7120: f64 = f64::NAN;
        let mut r1_7121: Arr<f64> = <Arr<f64>>::u();
        let mut w1_7122: Arr<f64> = <Arr<f64>>::u();
        let mut u_7123: f64 = f64::NAN;
        let mut cx_2_9705: i64 = 0;
        let mut n_2_9706: i64 = 0;
        let mut i_2_9707: i64 = 0;
        let mut i_3_9708: i64 = 0;
        let mut h_3_9710: f64 = f64::NAN;
        let mut x_3_9712: i64 = 0;
        let mut j_3_9716: i64 = 0;
        let mut q_3_9718: Arr<f64> = <Arr<f64>>::u();
        let mut u_3_9720: f64 = f64::NAN;
        v_7106 = S_7103.d[50].get();
        n_7112 = 23;
        fl_7118 = (S_7103.d[32].get() * S_7103.d[57].get());
        if (v_7106 < 0.01) {
            return;
        }
        a_7113 = self.f_mix_615(&self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![124.0, 164.0, 236.0])), &self.f_C_1(&Arr::of(vec![140.0, 176.0, 232.0])), (0.35 * k_7102.dw_.get()));;
        b_7114 = self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![72.0, 104.0, 184.0]));;
        c_7115 = self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![48.0, 64.0, 124.0]));;
        d_7116 = self.f_mix_615(&a_7113, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);;
        r1_7121 = self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![255.0, 60.0, 56.0]));;
        w1_7122 = self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![255.0, 248.0, 236.0]));;
        cx_2_9705 = i64f(m::round(cx_7105));;
        on_7119 = i64f(m::round(((n_7112 as f64) * v_7106)));;
        i_7107 = 0;;
        'l1: while (i_7107 < on_7119) {
            h_7109 = (self.g_TH_6540.get(i_7107) + ((if ((fl_7118 > 0.05) && (i_7107 > 12)) { i64f(m::round(((m::sin(((k_7102.t_.get() * 5.0) - ((i_7107 as f64) * 0.5))) * 0.7) * fl_7118))) } else { 0 }) as f64));;
            x_7110 = ((cx_2_9705 - 11) + i_7107);;
            y_7111 = (56.0 - h_7109);;
            e_7120 = (if (i_7107 > 13) { m::max(1.0, (h_7109 - (i64f(m::round((((i_7107 - 12) as f64) * 0.8))) as f64))) } else { h_7109 });;
            j_7108 = 0;;
            'l2: while ((j_7108 as f64) <= h_7109) {
                if ((j_7108 as f64) > e_7120) {
                    q_7117 = (if (((i_7107 + (i32i(j_7108) >> (1 & 31))) % 5) < 3) { r1_7121.clone() } else { w1_7122.clone() });;
                } else {
                    if (((j_7108 as f64) == e_7120) && (i_7107 > 13)) {
                        q_7117 = c_7115.clone();;
                    } else {
                        if (j_7108 == 0) {
                            q_7117 = d_7116.clone();;
                        } else {
                            if ((i_7107 < 6) && (j_7108 > (i_7107 - 2))) {
                                q_7117 = a_7113.clone();;
                            } else {
                                if ((j_7108 as f64) < (4.0 - (if (i_7107 > 12) { (((i_7107 - 12) as f64) * 0.4) } else { 0.0 }))) {
                                    q_7117 = a_7113.clone();;
                                } else {
                                    q_7117 = (if ((i_7107 > 13) || ((i_7107 - j_7108) > 9)) { c_7115.clone() } else { b_7114.clone() });;
                                }
                            }
                        }
                    }
                }
                self.f_px_616_5(x_7110, (y_7111 + (j_7108 as f64)), &q_7117, f64::NAN);
                j_7108 = j_7108 + 1;
            }
            if ((S_7103.d[10].get() > 0.2) || (S_7103.d[27].get() > 0.2)) {
                self.f_px_616_5(x_7110, y_7111, &k_7102.sc_.get(), f64::NAN);
            }
            i_7107 = i_7107 + 1;
        }
        if (v_7106 < 0.999) {
            x_3_9712 = ((cx_2_9705 - 11) + on_7119);;
            self.f_vl_619_1(x_3_9712, 47, 9, &d_7116, f64::NAN);
            self.f_vl_619_1((x_3_9712 + 1), 47, 9, &c_7115, f64::NAN);
            return;
        }
        q_3_9718 = self.f_hue_968(&k_7102, &Q_7104, &Arr::of(vec![255.0, 240.0, 196.0]));;
        i_2_9707 = 0;;
        'l3: while (i_2_9707 < 3) {
            'c3: {
                if ((i_2_9707 == 1) && (S_7103.d[32].get() < 0.02)) {
                    break 'c3;
                }
                n_2_9706 = (if (i_2_9707 == 0) { 4 } else { (if (i_2_9707 == 1) { 10 } else { 15 }) });;
                h_3_9710 = self.g_TH_6540.get(n_2_9706);;
                j_3_9716 = 0;;
                'l4: while ((j_3_9716 as f64) <= (if (i_2_9707 == 1) { (h_3_9710 * S_7103.d[32].get()) } else { h_3_9710 })) {
                    self.f_px_616_5((((cx_2_9705 - 11) + n_2_9706) + (if (j_3_9716 > 4) { 1 } else { 0 })), ((56.0 - h_3_9710) + (j_3_9716 as f64)), &q_3_9718, f64::NAN);
                    j_3_9716 = j_3_9716 + 1;
                }
            }
            i_2_9707 = i_2_9707 + 1;
        }
        if ((S_7103.d[55].get() > 0.1) && (S_7103.d[32].get() < 0.5)) {
            i_3_9708 = 0;;
            'l5: while (i_3_9708 < 4) {
                u_7123 = (((k_7102.t_.get() * 2.0) + ((i_3_9708 as f64) * 0.31)) % 1.0);;
                self.f_rect_617_8(((cx_2_9705 - 10) + (i_3_9708 * 5)), (57.0 + (u_7123 * 3.0)), 1, 2, &k_7102.wt_.get(), (S_7103.d[55].get() * 0.7));
                i_3_9708 = i_3_9708 + 1;
            }
        }
        if (S_7103.d[32].get() > 0.02) {
            u_3_9720 = S_7103.d[32].get();;
            self.f_lineto_985_1((cx_2_9705 - 10), 51, (((cx_2_9705 - 10) as f64) - (9.0 * u_3_9720)), (51.0 + (9.0 * u_3_9720)), &q_3_9718, f64::NAN);
            self.f_lineto_985_1((cx_2_9705 + 6), 50, (((cx_2_9705 + 6) as f64) + (8.0 * u_3_9720)), (50.0 + (10.0 * u_3_9720)), &q_3_9718, f64::NAN);
            self.f_lineto_985_1((cx_2_9705 - 6), 47, (((cx_2_9705 - 6) as f64) + (9.0 * u_3_9720)), (47.0 + (9.0 * u_3_9720)), &q_3_9718, 0.8);
        }
    }

    fn f_hero_988(&self, k_7080: &R<S12>, S_7081: &R<S8>, Q_7082: &Arr<Arr<f64>>) {
        let mut x_7083: f64 = f64::NAN;
        let mut al_7084: f64 = f64::NAN;
        let mut inf_7085: f64 = f64::NAN;
        let mut w_7086: Ta<f64> = <Ta<f64>>::u();
        let mut by_7087: f64 = f64::NAN;
        let mut my_7088: f64 = f64::NAN;
        let mut g_7089: f64 = f64::NAN;
        let mut q_7090: Arr<f64> = <Arr<f64>>::u();
        let mut i_7091: i64 = 0;
        let mut u_7092: f64 = f64::NAN;
        let mut v_7093: f64 = f64::NAN;
        let mut y_7094: f64 = f64::NAN;
        let mut lean_7095: f64 = f64::NAN;
        let mut top_7096: i64 = 0;
        let mut on_7097: f64 = f64::NAN;
        let mut cx_7098: f64 = f64::NAN;
        let mut hz_7099: i64 = 0;
        let mut sway_7100: f64 = f64::NAN;
        let mut n_7101: i64 = 0;
        let mut u_2_9688: f64 = f64::NAN;
        let mut q_3_9690: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9691: f64 = f64::NAN;
        let mut q_5_9692: [f64; 3] = <[f64; 3]>::u();
        let mut i_3_9695: i64 = 0;
        let mut i_4_9696: f64 = f64::NAN;
        let mut top_3_9698: f64 = f64::NAN;
        let mut y_3_9700: f64 = f64::NAN;
        let mut y_4_9701: f64 = f64::NAN;
        let mut hz_3_9703: f64 = f64::NAN;
        x_7083 = S_7081.d[29].get();
        al_7084 = S_7081.d[0].get();
        inf_7085 = S_7081.d[31].get();
        w_7086 = S_7081.w_.get();
        by_7087 = (56.0 - al_7084);
        my_7088 = ((by_7087 - 8.0) + (7.5 * (1.0 - self.f_smooth01_150(inf_7085, 0.25, 0.86))));
        on_7097 = (if (inf_7085 > 0.5) { self.f_smooth01_150(inf_7085, 0.5, 0.75) } else { 0.0 });
        cx_7098 = (80.0 + (((109 - 80) as f64) * S_7081.d[46].get()));
        if (S_7081.d[46].get() < 0.001) {
            self.f_track_978(&k_7080, &S_7081, &Q_7082);
        }
        self.f_cart_986(&k_7080, &S_7081, &Q_7082, cx_7098);
        if (S_7081.d[46].get() > 0.0) {
            x_7083 = cx_7098;;
        }
        self.f_basket_987(&k_7080, &S_7081, &Q_7082, x_7083, by_7087);
        lean_7095 = (S_7081.d[33].get() + ((m::sin((k_7080.t_.get() * 0.5)) * 0.7) * inf_7085));;
        g_7089 = (if (inf_7085 > 0.3) { (S_7081.d[4].get() * on_7097) } else { 0.0 });;
        u_7092 = self.f_clamp_2_0((1.0 - (al_7084 * 0.7)), 0, 1);;
        v_7093 = self.f_clamp_2_0(((inf_7085 - 0.3) * 5.0), 0, 1);;
        if ((u_7092 > 0.02) && (v_7093 > 0.02)) {
            q_7090 = self.f_mix_615(&self.f_hue_968(&k_7080, &Q_7082, &Arr::of(vec![255.0, 240.0, 220.0])), &Q_7082.get(17), 0.25);;
            sway_7100 = (lean_7095 * 0.5);;
            i_7091 = (-1);;
            'l1: while (i_7091 < 2) {
                top_7096 = (80 + (if (i_7091 < 0) { (-16) } else { 14 }));;
                y_7094 = self.f_lerp_3_2(60, (my_7088 - 7.0), v_7093);;
                self.f_lineto_985_0(self.f_lerp_3_2(top_7096, ((x_7083 + ((i_7091 * 7) as f64)) + sway_7100), v_7093), y_7094, self.f_lerp_3_3(((x_7083 + ((i_7091 * 7) as f64)) + sway_7100), top_7096, u_7092), self.f_lerp_3_3(y_7094, 60, u_7092), &q_7090, 0.85);
                i_7091 = (i_7091 + 2);;
            }
        }
        if (inf_7085 > 0.45) {
            q_3_9690 = self.f_hue_968(&k_7080, &Q_7082, &Arr::of(vec![116.0, 80.0, 104.0]));;
            self.f_lineto_985_0((x_7083 - 3.0), (by_7087 - 5.0), ((x_7083 - 3.0) + (lean_7095 * 0.05)), my_7088, &q_3_9690, on_7097);
            self.f_lineto_985_0((x_7083 + 3.0), (by_7087 - 5.0), ((x_7083 + 3.0) + (lean_7095 * 0.05)), my_7088, &q_3_9690, on_7097);
        }
        self.g_RI_6538.snow_.set(S_7081.d[9].get());;
        self.g_RI_6538.sh_.set(S_7081.d[28].get());;
        {  let t0 = (w_7086.get(3) * self.f_clamp_2_0((al_7084 / 8.0), 0, 1)); self.g_RI_6538.cloud_.set(t0); };
        self.g_RI_6538.flut_.set((((if (S_7081.d[57].get() > 0.4) { (S_7081.d[57].get() - 0.4) } else { 0.0 }) * 2.0) * on_7097));;
        q_4_9691 = (((S_7081.d[43].get() * (0.64 + (0.36 * m::max(S_7081.d[4].get(), S_7081.gb_.r().get(0))))) * on_7097) + (((k_7080.dw_.get() * 0.2) * S_7081.d[4].get()) * on_7097));;
        if (inf_7085 < 0.02) {
            q_4_9691 = ((S_7081.d[7].get() * S_7081.d[46].get()) * 0.35);;
        }
        top_3_9698 = self.f_envelope_982(&k_7080, &S_7081, x_7083, my_7088, 12.5, inf_7085, lean_7095, 0.0, ((0.35 * m::sin((k_7080.t_.get() * 0.06))) + 0.2), q_4_9691, &self.g_RI_6538);;
        S_7081.d[52].set(top_3_9698);;
        S_7081.d[26].set(my_7088);;
        if (g_7089 > 0.03) {
            q_5_9692 = [255.0, 224.0, 112.0];;
            self.f_rect_617_4(x_7083, ((my_7088 + 1.0) - (i64f(m::round((g_7089 * 2.0))) as f64)), 1, i64f(m::round((2.0 + (g_7089 * 2.0)))), &Arr::of(vec![255.0, 248.0, 208.0]), m::min(1.0, (g_7089 * 1.4)));
            self.f_px_616_4((x_7083 - 1.0), (my_7088 + 1.0), q_5_9692, g_7089);
            self.f_px_616_4((x_7083 + 1.0), (my_7088 + 1.0), q_5_9692, g_7089);
            self.f_px_616_4((x_7083 - 1.0), my_7088, [255.0, 160.0, 64.0], g_7089);
            self.f_px_616_4((x_7083 + 1.0), my_7088, [255.0, 160.0, 64.0], g_7089);
            self.f_gl9_954_1(&k_7080, x_7083, (my_7088 - 2.0), 11, &Arr::of(vec![255.0, 176.0, 80.0]), ((0.3 + (0.35 * S_7081.d[43].get())) * g_7089));
        }
        if ((S_7081.d[43].get() > 0.05) && (inf_7085 > 0.3)) {
            self.f_gl9_954_1(&k_7080, (x_7083 + (lean_7095 * 0.5)), (my_7088 - (17.0 * inf_7085)), 25, &Arr::of(vec![255.0, 156.0, 80.0]), ((((0.28 * S_7081.d[43].get()) * (0.5 + (0.5 * m::max(S_7081.d[4].get(), S_7081.gb_.r().get(0))))) * on_7097) * (1.0 - (0.6 * w_7086.get(3)))));
        }
        if (((S_7081.d[30].get() > 0.1) && (inf_7085 > 0.3)) && (w_7086.get(8) > 0.1)) {
            i_3_9695 = (-4);;
            'l2: while (i_3_9695 < 5) {
                hz_7099 = i64f(m::round((((1.4 + (3.0 * self.f_hsh_84_1((i_3_9695 + 9)))) * S_7081.d[30].get()) * w_7086.get(8))));;
                y_3_9700 = (((my_7088 - ((30.0 * inf_7085) * 0.4)) + ((i_3_9695.abs() as f64) * (-0.4))) + 3.0);;
                self.f_vl_619_3((((x_7083 + ((i_3_9695 as f64) * 2.7)) + (lean_7095 * 0.3)) + 1.5), y_3_9700, hz_7099, &k_7080.sc_.get(), f64::NAN);
                i_3_9695 = i_3_9695 + 1;
            }
        }
        i_4_9696 = m::max(S_7081.d[55].get(), (w_7086.get(8) * 0.7));;
        if ((i_4_9696 > 0.12) && (inf_7085 > 0.3)) {
            n_7101 = 0;
            'l3: while (n_7101 < 8) {
                u_2_9688 = (((k_7080.t_.get() * 0.8) + self.f_hsh_84_1(((n_7101 * 5) + 1))) % 1.0);;
                hz_3_9703 = (((n_7101 as f64) - 3.5) * 3.3);;
                y_4_9701 = ((my_7088 - 11.0) + ((m::abs(hz_3_9703) * (-0.7)) * inf_7085));;
                if (m::abs(hz_3_9703) < 4.0) {
                    y_4_9701 = my_7088;;
                }
                if ((y_4_9701 + ((u_2_9688 * u_2_9688) * 30.0)) < 61.0) {
                    self.f_rect_617_4(((x_7083 + hz_3_9703) + (lean_7095 * 0.3)), (y_4_9701 + ((u_2_9688 * u_2_9688) * 30.0)), 1, 2, &k_7080.wt_.get(), i_4_9696);
                }
                n_7101 = n_7101 + 1;
            }
        }
        self.f_tarp_989(&k_7080, &S_7081, &Q_7082, cx_7098);
    }

    fn f_snowed_967_3(&self, k_6840: &R<S12>, S_6841: &R<S8>, x0_6842: i64, x1_6843: i64, y_6844: i64, n_6845: f64, sd_6846: i64) {
        let mut x_6847: i64 = 0;
        let mut d_6848: f64 = f64::NAN;
        x_6847 = x0_6842;;
        'l1: while (x_6847 <= x1_6843) {
            d_6848 = (((S_6841.d[10].get() * 1.25) - (0.25 * self.f_hsh_84_0((((x_6847 as f64) * 1.3) + (sd_6846 as f64))))) - (n_6845 * 0.13));;
            if ((S_6841.d[27].get() > 0.05) && (d_6848 <= 0.0)) {
                d_6848 = ((S_6841.d[27].get() * 0.8) - self.f_hsh_84_0((((((i32i((x_6847 + y_6844)) >> (1 & 31)) as f64) * 2.1) + (sd_6846 as f64)) + (((i32i(y_6844) >> (1 & 31)) * 5) as f64))));;
            }
            if (d_6848 > 0.0) {
                self.f_px_616_0(x_6847, y_6844, &(if ((d_6848 < 0.16) || (((x1_6843 - x0_6842) < 14) && ((x_6847 as f64) > ((x0_6842 as f64) + (((x1_6843 - x0_6842) as f64) * 0.66))))) { k_6840.sq_.get() } else { k_6840.sc_.get() }), f64::NAN);
            }
            x_6847 = x_6847 + 1;
        }
    }

    fn f_barnfront_977(&self, k_6941: &R<S12>, S_6942: &R<S8>, Q_6943: &Arr<Arr<f64>>) {
        let mut i_6944: i64 = 0;
        let mut w1_6945: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6946: Arr<f64> = <Arr<f64>>::u();
        let mut r1_6947: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6948: Arr<f64> = <Arr<f64>>::u();
        let mut r3_6949: Arr<f64> = <Arr<f64>>::u();
        let mut l_6950: f64 = f64::NAN;
        let mut n_6951: i64 = 0;
        let mut u_6952: f64 = f64::NAN;
        let mut i_2_9639: i64 = 0;
        let mut i_3_9640: i64 = 0;
        let mut i_4_9641: f64 = f64::NAN;
        w1_6945 = self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![240.0, 168.0, 120.0]));
        w2_6946 = self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![184.0, 116.0, 104.0]));
        r1_6947 = self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![140.0, 176.0, 208.0]));
        r2_6948 = self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![100.0, 132.0, 180.0]));
        r3_6949 = self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![76.0, 100.0, 152.0]));
        l_6950 = S_6942.d[7].get();
        self.f_rect_617_0(94, 42, 3, 18, &w1_6945, f64::NAN);
        self.f_vl_619_1(96, 42, 18, &w2_6946, f64::NAN);
        self.f_rect_617_0(121, 43, 7, 17, &w1_6945, f64::NAN);
        i_6944 = 0;;
        'l1: while (i_6944 < 17) {
            self.f_px_616_0(123, (43 + i_6944), &w2_6946, f64::NAN);
            self.f_px_616_0(126, (43 + i_6944), &w2_6946, f64::NAN);
            self.f_px_616_0((121 + i64f(m::round(((i_6944 as f64) * 0.38)))), (43 + i_6944), &w2_6946, f64::NAN);
            i_6944 = i_6944 + 1;
        }
        self.f_hl_618_0(121, 44, 7, &w2_6946, f64::NAN);
        self.f_hl_618_0(121, 58, 7, &w2_6946, f64::NAN);
        self.f_vl_619_1(121, 43, 17, &w2_6946, f64::NAN);
        self.f_hl_618_0(94, 42, 34, &w2_6946, f64::NAN);
        i_2_9639 = 0;;
        'l2: while (i_2_9639 < 6) {
            self.f_hl_618_0((96 - (i32f(((i_2_9639 as f64) * 0.6)) | i32i(0))), (36 + i_2_9639), (28 + (2 * (i32f(((i_2_9639 as f64) * 0.6)) | i32i(0)))), &(if (i_2_9639 == 0) { r1_6947.clone() } else { (if (i_2_9639 == 5) { r3_6949.clone() } else { (if ((i_2_9639 % 2) != 0) { r2_6948.clone() } else { self.f_mix_615(&r2_6948, &r1_6947, 0.45) }) }) }), f64::NAN);
            self.f_snowed_967_3(&k_6941, &S_6942, (96 - (i32f(((i_2_9639 as f64) * 0.6)) | i32i(0))), (123 + (i32f(((i_2_9639 as f64) * 0.6)) | i32i(0))), (36 + i_2_9639), ((i_2_9639 as f64) * 0.35), (i_2_9639 + 60));
            i_2_9639 = i_2_9639 + 1;
        }
        if (k_6941.k1_.get() > 0.03) {
            self.f_hl_618_0(96, 36, 28, &k_6941.gold_.get(), k_6941.k1_.get());
            self.f_vl_619_1(94, 43, 17, &k_6941.gold_.get(), (k_6941.k1_.get() * 0.7));
        }
        if (k_6941.k2_.get() > 0.03) {
            self.f_hl_618_0(96, 36, 28, &Arr::of(vec![196.0, 216.0, 255.0]), (k_6941.k2_.get() * 0.5));
        }
        self.f_px_616_0(98, 43, &w2_6946, f64::NAN);
        self.f_rect_617_0(98, 44, 2, 2, &(if (l_6950 > 0.02) { self.f_mix_615(&self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![124.0, 132.0, 160.0])), &Arr::of(vec![255.0, 224.0, 140.0]), l_6950) } else { self.f_hue_968(&k_6941, &Q_6943, &Arr::of(vec![124.0, 132.0, 160.0])) }), f64::NAN);
        if (l_6950 > 0.02) {
            self.f_gl9_954_0(&k_6941, 99, 47, 11, &Arr::of(vec![255.0, 172.0, 76.0]), (0.5 * l_6950));
        }
        if (S_6942.d[30].get() > 0.1) {
            i_3_9640 = 0;;
            'l3: while (i_3_9640 < 9) {
                self.f_vl_619_2((95.0 + ((i_3_9640 as f64) * 3.3)), 42, i64f(m::round(((1.0 + (3.0 * self.f_hsh_84_1((i_3_9640 + 4)))) * S_6942.d[30].get()))), &k_6941.sc_.get(), f64::NAN);
                i_3_9640 = i_3_9640 + 1;
            }
        }
        i_4_9641 = m::max(S_6942.d[55].get(), (S_6942.w_.r().get(8) * 0.6));;
        if (i_4_9641 > 0.1) {
            n_6951 = 0;
            'l4: while (n_6951 < 7) {
                u_6952 = (((k_6941.t_.get() * 1.3) + self.f_hsh_84_1((n_6951 * 3))) % 1.0);
                self.f_rect_617_4((95.0 + ((n_6951 as f64) * 4.5)), (44.0 + ((u_6952 * u_6952) * 16.0)), 1, (if (S_6942.w_.r().get(6) > 0.4) { 3 } else { 2 }), &k_6941.wt_.get(), (i_4_9641 * 0.8));
                n_6951 = n_6951 + 1;
            }
        }
    }

    fn f_hl_618_4(&self, x_4156: f64, y_4157: f64, w_4158: i64, q_4159: &Arr<f64>, a_4160: f64) {
        self.f_rect_617_4(x_4156, y_4157, w_4158, 1, &q_4159, a_4160);
    }

    fn f_chunks_996(&self, k_7187: &R<S12>, S_7188: &R<S8>) {
        let mut L_7189: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7190: i64 = 0;
        let mut q_7191: Arr<f64> = <Arr<f64>>::u();
        let mut w_7192: i64 = 0;
        L_7189 = S_7188.ck_.get();
        i_7190 = (L_7189.len() - 1);;
        'l1: while (i_7190 >= 0) {
            'c1: {
                q_7191 = L_7189.get(i_7190);;
                {  let t0 = q_7191.get(2); let t1 = (t0 + (34.0 * k_7187.dt_.get())); q_7191.set(2, t1);  };
                {  let t2 = q_7191.get(1); let t3 = (t2 + (q_7191.get(2) * k_7187.dt_.get())); q_7191.set(1, t3);  };
                {  let t4 = q_7191.get(0); let t5 = (t4 + (q_7191.get(5) * k_7187.dt_.get())); q_7191.set(0, t5);  };
                {  let t6 = q_7191.get(4); let t7 = (t6 + k_7187.dt_.get()); q_7191.set(4, t7);  };
                if (q_7191.get(1) > 60.0) {
                    let _ = L_7189.splice((i_7190 as f64), 1.0, vec![]);
                    break 'c1;
                }
                w_7192 = 2.max(i64f(m::round((q_7191.get(3) * (1.0 - (q_7191.get(4) * 0.3))))));;
                self.f_hl_618_4(q_7191.get(0), q_7191.get(1), w_7192, &k_7187.sc_.get(), f64::NAN);
                self.f_hl_618_4((q_7191.get(0) + 1.0), (q_7191.get(1) + 1.0), (w_7192 - 1), &k_7187.sc_.get(), f64::NAN);
                self.f_hl_618_4((q_7191.get(0) + 2.0), (q_7191.get(1) + 2.0), 1.max((w_7192 - 3)), &k_7187.sq_.get(), f64::NAN);
                if (q_7191.get(4) > 0.3) {
                    self.f_px_616_2((q_7191.get(0) - 2.0), (q_7191.get(1) - 3.0), &k_7187.sc_.get(), f64::NAN);
                    self.f_px_616_2(((q_7191.get(0) + (w_7192 as f64)) + 1.0), (q_7191.get(1) - 2.0), &k_7187.sc_.get(), f64::NAN);
                }
            }
            i_7190 = i_7190 - 1;
        }
    }

    fn f_leaves_992(&self, k_7146: &R<S12>, S_7147: &R<S8>, Q_7148: &Arr<Arr<f64>>) {
        let mut L_7149: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7150: i64 = 0;
        let mut q_7151: Arr<f64> = <Arr<f64>>::u();
        let mut w_7152: Ta<f64> = <Ta<f64>>::u();
        let mut r_7153: f64 = f64::NAN;
        let mut wn_7154: f64 = f64::NAN;
        let mut y_7155: bool = false;
        let mut CC_7156: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        L_7149 = S_7147.pt_.get();
        w_7152 = S_7147.w_.get();
        r_7153 = (((9.0 * w_7152.get(2)) + (10.0 * w_7152.get(11))) + (0.3 * w_7152.get(3)));
        wn_7154 = S_7147.d[57].get();
        CC_7156 = Arr::<Arr<f64>>::of(vec![k_7146.lf1_.get(), k_7146.lf2_.get(), Q_7148.get(9)]);
        if ((self.rng.next() < (r_7153 * k_7146.dt_.get())) && (L_7149.len() < 60)) {
            let _ = L_7149.push((if (self.rng.next() < 0.5) { Arr::<f64>::of(vec![-3.0, (14.0 + (self.rng.next() * 44.0)), (self.rng.next() * 6.0), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), self.rng.next()]) } else { Arr::<f64>::of(vec![(self.rng.next() * 90.0), (36.0 + (self.rng.next() * 20.0)), (self.rng.next() * 6.0), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), self.rng.next()]) }));
        }
        i_7150 = (L_7149.len() - 1);;
        'l1: while (i_7150 >= 0) {
            'c1: {
                q_7151 = L_7149.get(i_7150);;
                {  let t0 = q_7151.get(0); let t1 = (t0 + ((k_7146.dt_.get() * (3.0 + (wn_7154 * 40.0))) * (0.7 + (q_7151.get(4) * 0.5)))); q_7151.set(0, t1);  };
                {  let t2 = q_7151.get(1); let t3 = (t2 + (k_7146.dt_.get() * (((6.0 - m::min(7.0, (wn_7154 * 9.0))) + (m::sin(((k_7146.t_.get() * 2.0) + q_7151.get(2))) * 4.0)) + ((wn_7154 * 6.0) * m::sin(((k_7146.t_.get() * 1.3) + q_7151.get(2))))))); q_7151.set(1, t3);  };
                if ((q_7151.get(0) > 130.0) || (q_7151.get(1) > 65.0)) {
                    let _ = L_7149.splice((i_7150 as f64), 1.0, vec![]);
                    break 'c1;
                }
                y_7155 = (m::sin(((k_7146.t_.get() * 5.0) + q_7151.get(2))) > 0.0);;
                self.f_rect_617_4(q_7151.get(0), q_7151.get(1), (if y_7155 { 2 } else { 1 }), (if y_7155 { 1 } else { 2 }), &CC_7156.getf(q_7151.get(3)), f64::NAN);
            }
            i_7150 = i_7150 - 1;
        }
    }

    fn f_land_993(&self, S_7157: &R<S8>, x_7158: f64) -> [f64; 2] {
        let mut r_7159: f64 = f64::NAN;
        let mut d_7160: f64 = f64::NAN;
        r_7159 = self.rng.next();
        d_7160 = ((x_7158 - S_7157.d[29].get()) / 12.5);
        if ((((m::abs(d_7160) < 0.9) && (r_7159 < 0.6)) && (S_7157.d[31].get() > 0.3)) && (S_7157.d[0].get() < 1.0)) {
            return [(S_7157.d[52].get() + (12.0 * (1.0 - m::sqrt((1.0 - (d_7160 * d_7160)))))), 1.0];
        }
        if (((x_7158 > 95.0) && (x_7158 < 123.0)) && (r_7159 < 0.6)) {
            return [(36.5 + self.rng.next()), 1.0];
        }
        if ((x_7158 < 40.0) && (r_7159 < 0.3)) {
            return [(30.0 + (self.rng.next() * 6.0)), 1.0];
        }
        return [(38.0 + (m::pow(self.rng.next(), 0.7) * 27.0)), 0.0];
    }

    fn f_pick_994(&self, S_7161: &R<S8>, q_7162: &R<S18>, warm_7163: i64) {
        let mut r_7164: f64 = f64::NAN;
        let mut z_7165: f64 = f64::NAN;
        let mut m_7166: i64 = 0;
        let mut L_7167: [f64; 2] = <[f64; 2]>::u();
        let mut X_7168: f64 = f64::NAN;
        let mut I_7169: Ta<f64> = <Ta<f64>>::u();
        r_7164 = self.rng.next();
        z_7165 = 0.0;
        I_7169 = S_7161.I_.get();
        q_7162.k_.set(-1.0);;
        m_7166 = 0;;
        'l1: while (m_7166 < 6) {
            z_7165 = (z_7165 + I_7169.get(m_7166));;
            if (r_7164 < z_7165) {
                q_7162.k_.set((m_7166 as f64));;
                break 'l1;
            }
            m_7166 = m_7166 + 1;
        }
        q_7162.w_.set((self.rng.next() * 0.9));;
        if (q_7162.k_.get() < 0.0) {
            return;
        }
        q_7162.y_.set((if (warm_7163 != 0) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7162.s_.set(vgf(&self.g_RATE_6547, q_7162.k_.get()));;
        X_7168 = (self.rng.next() * 128.0);;
        L_7167 = self.f_land_993(&S_7161, X_7168);;
        q_7162.l_.set(L_7167[0]);;
        q_7162.g_.set(L_7167[1]);;
        q_7162.x_.set((X_7168 - (q_7162.s_.get() * (q_7162.l_.get() - q_7162.y_.get()))));;
        q_7162.b_.set(0.0);;
        q_7162.h_.set((self.rng.next() * 6.0));;
        q_7162.v_.set(((vgf(&self.g_VEL_6548, q_7162.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7162.k_.get() == 4.0) { (0.8 + (q_7162.f_.get() * 0.3)) } else { 1.0 })));;
        if (q_7162.y_.get() > q_7162.l_.get()) {
            q_7162.y_.set((q_7162.l_.get() - 1.0));;
        }
    }

    fn f_fall_995(&self, k_7170: &R<S12>, S_7171: &R<S8>) {
        let mut I_7172: Ta<f64> = <Ta<f64>>::u();
        let mut i_7173: i64 = 0;
        let mut q_7174: R<S18> = <R<S18>>::u();
        let mut n_7175: i64 = 0;
        let mut x_7176: f64 = f64::NAN;
        let mut y_7177: f64 = f64::NAN;
        let mut j_7178: i64 = 0;
        let mut A_7179: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut to_7180: Ta<f64> = <Ta<f64>>::u();
        let mut sum_7181: f64 = f64::NAN;
        let mut f_7182: f64 = f64::NAN;
        let mut L_7183: f64 = f64::NAN;
        let mut c1_7184: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7185: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7186: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9729: i64 = 0;
        let mut i_3_9730: i64 = 0;
        let mut i_4_9731: i64 = 0;
        let mut i_5_9732: i64 = 0;
        let mut i_6_9733: i64 = 0;
        let mut i_7_9734: i64 = 0;
        let mut i_8_9735: i64 = 0;
        let mut q_3_9737: Arr<f64> = <Arr<f64>>::u();
        let mut L_3_9739: f64 = f64::NAN;
        let mut x_3_9741: i64 = 0;
        let mut y_3_9743: i64 = 0;
        let mut j_3_9745: i64 = 0;
        I_7172 = S_7171.I_.get();
        n_7175 = 190;
        A_7179 = S_7171.dp_.get();
        to_7180 = S_7171.Io_.get();
        sum_7181 = 0.0;
        i_7173 = 0;;
        'l1: while (i_7173 < 6) {
            to_7180.seti(i_7173, 0);;
            i_7173 = i_7173 + 1;
        }
        if (S_7171.d[11].get() > 2.6) {
            if (S_7171.d[44].get() == 5.0) {
                to_7180.set(0, 0.3);;
            }
            if (S_7171.d[44].get() == 6.0) {
                to_7180.set(1, 0.72);;
            }
            if (S_7171.d[44].get() == 7.0) {
                to_7180.set(2, 0.22);;
            }
            if (S_7171.d[44].get() == 8.0) {
                to_7180.set(3, 0.32);;
            }
            if (S_7171.d[44].get() == 9.0) {
                to_7180.set(4, 0.46);;
            }
            if (S_7171.d[44].get() == 11.0) {
                to_7180.set(5, 0.5);;
            }
        }
        i_2_9729 = 0;;
        'l2: while (i_2_9729 < 6) {
            I_7172.set(i_2_9729, (if (to_7180.get(i_2_9729) > I_7172.get(i_2_9729)) { m::min(to_7180.get(i_2_9729), (I_7172.get(i_2_9729) + (k_7170.dt_.get() * (0.012 + (I_7172.get(i_2_9729) * 0.45))))) } else { m::max(to_7180.get(i_2_9729), (I_7172.get(i_2_9729) - (k_7170.dt_.get() * (0.02 + (I_7172.get(i_2_9729) * 0.4))))) }));;
            sum_7181 = (sum_7181 + I_7172.get(i_2_9729));;
            i_2_9729 = i_2_9729 + 1;
        }
        if !A_7179.clone().some() {
            A_7179 = {  let t0 = Arr::<R<S18>>::of(vec![]); S_7171.dp_.set(t0.clone()); t0 };;
            i_3_9730 = 0;;
            'l3: while (i_3_9730 < n_7175) {
                let _ = A_7179.push(R::new(S18 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_9730 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.5), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                i_3_9730 = i_3_9730 + 1;
            }
            S_7171.sp_.set(Arr::<Arr<f64>>::of(vec![]));;
            if (S_7171.d[11].get() > 90.0) {
                i_4_9731 = 0;;
                'l4: while (i_4_9731 < 6) {
                    I_7172.set(i_4_9731, to_7180.get(i_4_9731));;
                    i_4_9731 = i_4_9731 + 1;
                }
                i_5_9732 = 0;;
                'l5: while (i_5_9732 < n_7175) {
                    self.f_pick_994(&S_7171, &A_7179.get(i_5_9732), 1);
                    i_5_9732 = i_5_9732 + 1;
                }
            }
        }
        if (sum_7181 < 0.002) {
            i_6_9733 = 0;;
            'l6: while (i_6_9733 < n_7175) {
                if (A_7179.at(i_6_9733).k_.get() >= 0.0) {
                    break 'l6;
                }
                i_6_9733 = i_6_9733 + 1;
            }
            if ((i_6_9733 == n_7175) && !(S_7171.sp_.r().len() != 0)) {
                return;
            }
        }
        c1_7184 = self.f_nq_750(&k_7170, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7185 = self.f_nq_750(&k_7170, &Arr::of(vec![188.0, 204.0, 240.0]));
        cs_7186 = k_7170.wt_.get();
        if (k_7170.dw_.get() < 1.0) {
            c1_7184 = self.f_mix_615(&c1_7184, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7170.dw_.get())));;
        }
        i_7_9734 = 0;;
        'l7: while (i_7_9734 < n_7175) {
            'c7: {
                q_7174 = A_7179.get(i_7_9734);;
                if (q_7174.k_.get() < 0.0) {
                    {  let t1 = q_7174.w_.get(); let t2 = (t1 - k_7170.dt_.get()); q_7174.w_.set(t2);  };
                    if ((q_7174.w_.get() < 0.0) && (sum_7181 > 0.004)) {
                        self.f_pick_994(&S_7171, &q_7174, 0);
                    }
                    break 'c7;
                }
                if tr(q_7174.b_.get()) {
                    {  let t3 = q_7174.vy_.get(); let t4 = (t3 + (95.0 * k_7170.dt_.get())); q_7174.vy_.set(t4);  };
                    {  let t5 = q_7174.y_.get(); let t6 = (t5 + (q_7174.vy_.get() * k_7170.dt_.get())); q_7174.y_.set(t6);  };
                    {  let t7 = q_7174.x_.get(); let t8 = (t7 + (q_7174.s_.get() * k_7170.dt_.get())); q_7174.x_.set(t8);  };
                    if (q_7174.y_.get() > q_7174.l_.get()) {
                        q_7174.y_.set(q_7174.l_.get());;
                        {  let t9 = q_7174.b_.get(); let n_ = t9 + 1.0; q_7174.b_.set(n_);  };
                        q_7174.vy_.set(-14.0);;
                        if (q_7174.b_.get() > 4.0) {
                            q_7174.k_.set(-1.0);;
                            break 'c7;
                        }
                    }
                    if (q_7174.y_.get() > 66.0) {
                        q_7174.k_.set(-1.0);;
                        break 'c7;
                    }
                    self.f_rect_617_4(q_7174.x_.get(), (q_7174.y_.get() - 1.0), 2, 2, &cs_7186, f64::NAN);
                    break 'c7;
                }
                {  let t10 = q_7174.y_.get(); let t11 = (t10 + (q_7174.v_.get() * k_7170.dt_.get())); q_7174.y_.set(t11);  };
                {  let t12 = q_7174.x_.get(); let t13 = (t12 + ((q_7174.v_.get() * q_7174.s_.get()) * k_7170.dt_.get())); q_7174.x_.set(t13);  };
                if (q_7174.y_.get() >= q_7174.l_.get()) {
                    if (q_7174.k_.get() == 2.0) {
                        q_7174.b_.set(1.0);;
                        q_7174.vy_.set((-18.0 - (self.rng.next() * 12.0)));;
                        q_7174.s_.set(((self.rng.next() * 18.0) - 9.0));;
                        if tr(q_7174.g_.get()) {
                            q_7174.l_.set((50.0 + (self.rng.next() * 13.0)));;
                            q_7174.b_.set(2.0);;
                        }
                        break 'c7;
                    }
                    if ((q_7174.k_.get() != 4.0) && (S_7171.sp_.r().len() < 46)) {
                        let _ = S_7171.sp_.r().push(Arr::<f64>::of(vec![q_7174.x_.get(), q_7174.l_.get(), 0.001]));
                    }
                    self.f_pick_994(&S_7171, &q_7174, 0);
                    if (q_7174.k_.get() >= 0.0) {
                        L_7183 = (-2.0 - (self.rng.next() * 20.0));;
                        {  let t14 = q_7174.x_.get(); let t15 = (t14 + (q_7174.s_.get() * (L_7183 - q_7174.y_.get()))); q_7174.x_.set(t15);  };
                        q_7174.y_.set(L_7183);;
                    }
                    break 'c7;
                }
                x_7176 = q_7174.x_.get();;
                y_7177 = q_7174.y_.get();;
                if ((((x_7176 > 94.0) && (x_7176 < 124.0)) && (y_7177 > 37.0)) && (y_7177 < 60.0)) {
                    break 'c7;
                }
                if (q_7174.k_.get() == 4.0) {
                    x_3_9741 = i64f(m::round((x_7176 + (m::sin(((k_7170.t_.get() * 0.9) + q_7174.h_.get())) * 1.8))));;
                    y_3_9743 = i64f(m::round(y_7177));;
                    if (q_7174.f_.get() == 1.0) {
                        self.f_rect_617_0(x_3_9741, y_3_9743, 2, 2, &cs_7186, f64::NAN);
                    } else {
                        self.f_px_616_0(x_3_9741, y_3_9743, &cs_7186, f64::NAN);
                    }
                    break 'c7;
                }
                if (q_7174.k_.get() == 2.0) {
                    self.f_rect_617_4(x_7176, y_7177, 2, 2, &cs_7186, f64::NAN);
                    break 'c7;
                }
                if (q_7174.k_.get() == 3.0) {
                    if ((i32i(i_7_9734) & i32i(1)) != 0) {
                        self.f_px_616_2(x_7176, y_7177, &cs_7186, f64::NAN);
                        self.f_px_616_2((x_7176 + 1.0), y_7177, &cs_7186, f64::NAN);
                        self.f_px_616_2(x_7176, (y_7177 + 1.0), &c2_7185, f64::NAN);
                    } else {
                        j_7178 = 0;;
                        'l8: while (j_7178 < 3) {
                            self.f_px_616_2((x_7176 - ((j_7178 as f64) * q_7174.s_.get())), (y_7177 - (j_7178 as f64)), &c2_7185, (0.9 - ((j_7178 as f64) * 0.2)));
                            j_7178 = j_7178 + 1;
                        }
                    }
                    break 'c7;
                }
                L_3_9739 = (vgf(&self.g_LN_6549, q_7174.k_.get()) - ((if (q_7174.f_.get() < 1.0) { 2 } else { 0 }) as f64));;
                j_3_9745 = 0;;
                'l9: while ((j_3_9745 as f64) < L_3_9739) {
                    self.f_px_616_2((x_7176 - ((j_3_9745 as f64) * q_7174.s_.get())), (y_7177 - (j_3_9745 as f64)), &(if ((j_3_9745 < 2) && (q_7174.f_.get() == 1.0)) { c1_7184.clone() } else { c2_7185.clone() }), ((if (q_7174.f_.get() < 1.0) { 0.42 } else { 0.74 }) * (1.0 - (((j_3_9745 as f64) / L_3_9739) * 0.6))));
                    j_3_9745 = j_3_9745 + 1;
                }
            }
            i_7_9734 = i_7_9734 + 1;
        }
        i_8_9735 = (S_7171.sp_.r().len() - 1);;
        'l10: while (i_8_9735 >= 0) {
            'c10: {
                q_3_9737 = S_7171.sp_.r().get(i_8_9735);;
                {  let t16 = q_3_9737.get(2); let t17 = (t16 + (k_7170.dt_.get() * 3.6)); q_3_9737.set(2, t17);  };
                if (q_3_9737.get(2) > 1.0) {
                    let _ = S_7171.sp_.r().splice((i_8_9735 as f64), 1.0, vec![]);
                    break 'c10;
                }
                f_7182 = q_3_9737.get(2);;
                self.f_px_616_2(((q_3_9737.get(0) - 1.0) - (f_7182 * 2.0)), ((q_3_9737.get(1) - 1.0) - f_7182), &c1_7184, (0.75 * (1.0 - f_7182)));
                self.f_px_616_2(((q_3_9737.get(0) + 1.0) + (f_7182 * 2.0)), ((q_3_9737.get(1) - 1.0) - f_7182), &c1_7184, (0.75 * (1.0 - f_7182)));
            }
            i_8_9735 = i_8_9735 - 1;
        }
    }

    fn f_anon_1015(&self, c_7313: &R<S9>, o_7314: &R<S0>) {
        let mut k_7315: R<S12> = <R<S12>>::u();
        let mut S_7316: R<S8> = <R<S8>>::u();
        let mut i_7317: i64 = 0;
        let mut q_7318: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut v_7319: f64 = f64::NAN;
        let mut w_7320: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7321: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7322: f64 = f64::NAN;
        let mut fq_7323: Arr<f64> = <Arr<f64>>::u();
        let mut fg_7324: f64 = f64::NAN;
        let mut h_7325: f64 = f64::NAN;
        let mut on_7326: f64 = f64::NAN;
        let mut fresh_7327: bool = false;
        k_7315 = self.f_wk_88(&c_7313, &o_7314);
        S_7316 = c_7313.st_.r().bv9_.get();
        on_7326 = (if (o_7314.page_.get().some() && !((self.g_IX_6461.dg(o_7314.page_.get())).is_nan())) { self.g_IX_6461.dg(o_7314.page_.get()) } else { ((if k_7315.storm_.get() { 11 } else { (if k_7315.snow_.get() { 9 } else { (if k_7315.rain_.get() { 5 } else { (if k_7315.cloudy_.get() { 3 } else { (if (o_7314.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7327 = !S_7316.clone().some();
        self.f_figures_997(&k_7315);
        k_7315.fl_.set(0.0);;
        self.g_WFLOOR_300.set(0.36);;
        self.f_place_960();
        if fresh_7327 {
            S_7316 = self.f_begin_1010(&c_7313, &k_7315, on_7326);;
        }
        if !same(S_7316.d[44].get(), on_7326) {
            S_7316.d[44].set(on_7326);;
            S_7316.d[11].set(0.0);;
            S_7316.d[8].set(0.0);;
        }
        {  let t0 = S_7316.d[11].get(); let t1 = (t0 + k_7315.dt_.get()); S_7316.d[11].set(t1);  };
        {  let t2 = S_7316.d[8].get(); let t3 = (t2 + k_7315.dt_.get()); S_7316.d[8].set(t3);  };
        {  let t4 = S_7316.d[19].get(); let n_ = t4 + 1.0; S_7316.d[19].set(n_);  };
        self.f_clock_1001(&k_7315, &S_7316, on_7326, fresh_7327);
        self.f_winds_962(&k_7315, &S_7316);
        w_7320 = S_7316.w_.get();;
        self.f_pilot_1000(&k_7315, &S_7316, on_7326, fresh_7327);
        Q_7321 = self.f_hues_1002(&k_7315, &S_7316, &w_7320);;
        lf_7322 = self.f_flash_1003(&k_7315, &S_7316, on_7326);;
        if (fresh_7327 || ((i32f(S_7316.d[19].get()) & i32i(1)) != 0)) {
            self.f_cfield_949(&S_7316, &k_7315);
        }
        if (fresh_7327 || !((i32f(S_7316.d[19].get()) & i32i(1)) != 0)) {
            self.f_heavens_1005(&k_7315, &S_7316, &Q_7321, lf_7322);
            self.f_paint_963(&k_7315, &S_7316, &Q_7321);
            self.f_river_964(&k_7315, &S_7316, &Q_7321);
            self.f_evelight_965(&k_7315, &S_7316, &Q_7321);
            S_7316.kb_.r().put(&self.g_fb_5, f64::NAN);
        } else {
            self.g_fb_5.put(&S_7316.kb_.r(), f64::NAN);
        }
        fg_7324 = w_7320.get(4);;
        fq_7323 = self.f_mix_615(&self.f_mix_615(&Q_7321.get(2), &Q_7321.get(5), 0.4), &Arr::of(vec![255.0, 255.0, 255.0]), (0.1 * k_7315.dw_.get()));;
        h_7325 = ((85.0 + (((24 - 36) as f64) * 0.9)) - S_7316.d[45].get());;
        h_7325 = (h_7325 - ((i64f(m::round((h_7325 / 104.0))) * 104) as f64));;
        {  let t5 = (w_7320.get(1) * self.f_smooth01_150((m::abs(h_7325) / 24.0), 0.95, 1.25)); S_7316.d[28].set(t5); };
        if (S_7316.d[23].get() < 15.0) {
            self.f_geese_990(&k_7315, &S_7316);
        }
        self.f_smalls_984(&k_7315, &S_7316);
        self.f_mill_973(&k_7315, &S_7316, &Q_7321);
        self.f_village_971(&k_7315, &S_7316, &Q_7321);
        self.f_smoke_979(&k_7315, &S_7316, &Q_7321);
        self.f_spills_966(&k_7315, &S_7316, &Q_7321);
        if (S_7316.d[5].get() < 16.0) {
            self.f_barrel_991(&k_7315, &S_7316, &Q_7321);
        }
        self.f_cypress_972(&k_7315, &S_7316, 92, 45, 9);
        self.f_cypress_972(&k_7315, &S_7316, 125, 41, 9);
        v_7319 = (w_7320.get(1) * (1.0 - (0.4 * k_7315.nW_.get())));;
        if (v_7319 > 0.03) {
            self.f_pools_1008(&k_7315, &S_7316, &Q_7321, v_7319);
        }
        self.f_shadow_1009(&k_7315, &S_7316, &Q_7321);
        if (fg_7324 > 0.02) {
            self.f_fogsea_1006(&k_7315, &S_7316, &fq_7323, fg_7324, 1);
        }
        self.f_barnback_976(&k_7315, &S_7316, &Q_7321);
        if (S_7316.d[46].get() > 0.0) {
            self.f_track_978(&k_7315, &S_7316, &Q_7321);
            self.f_hero_988(&k_7315, &S_7316, &Q_7321);
            self.f_barnfront_977(&k_7315, &S_7316, &Q_7321);
        } else {
            self.f_barnfront_977(&k_7315, &S_7316, &Q_7321);
            self.f_hero_988(&k_7315, &S_7316, &Q_7321);
        }
        if (fg_7324 > 0.02) {
            self.f_fogsea_1006(&k_7315, &S_7316, &fq_7323, fg_7324, 2);
        }
        q_7318 = k_7315.Q_.get();;
        k_7315.Q_.set(<Arr<R<S13>>>::u());;
        i_7317 = 0;;
        'l1: while (i_7317 < q_7318.len()) {
            self.f_halo_953(q_7318.at(i_7317)._0_.get(), q_7318.at(i_7317)._1_.get(), q_7318.at(i_7317)._2_.get(), &q_7318.at(i_7317)._3_.get(), (q_7318.at(i_7317)._4_.get() * (1.0 - (0.5 * fg_7324))));
            i_7317 = i_7317 + 1;
        }
        self.f_chunks_996(&k_7315, &S_7316);
        self.f_leaves_992(&k_7315, &S_7316, &Q_7321);
        self.f_fall_995(&k_7315, &S_7316);
    }

    fn f___frame_1017(&self, op_7329: f64, t_7330: f64, dt_7331: f64, tod_7332: Sym, wx_7333: Sym, wind_7334: f64, page_7335: Sym, haze_7336: f64, lights_7337: bool, k_7338: f64, tt_7339: f64, p_7340: f64) {
        let mut o_7341: R<S0> = <R<S0>>::u();
        let mut a_7342: R<S1> = <R<S1>>::u();
        let mut q_7343: R<S2> = <R<S2>>::u();
        let mut q_2_9796: R<S2> = <R<S2>>::u();
        let mut q_4_9798: R<S2> = <R<S2>>::u();
        let mut a_2_9799: R<S1> = <R<S1>>::u();
        let mut a_3_9800: R<S1> = <R<S1>>::u();
        let mut a_4_9801: R<S1> = <R<S1>>::u();
        if (op_7329 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), bv9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7341 = R::new(S0 { tod_: Cell::new(tod_7332), wx_: Cell::new(wx_7333), wind_: Cell::new(wind_7334), haze_: Cell::new(haze_7336), lights_: Cell::new(lights_7337), future_: Cell::new(wx_7333), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7335) });
        self.g___c_308.t_.set(t_7330);;
        self.g___c_308.dt_.set(dt_7331);;
        if (op_7329 == 1.0) {
            q_7343 = self.f_evCtx_154(&o_7341, &self.g___c_308);;
            a_7342 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7338)), t0_: Cell::new(t_7330), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7339), skip_: Cell::new(false), b_: Cell::new(<[f64; 5]>::u()) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7342.clone());;
            if (a_7342.d_.r().start_.get()).some() {
                self.call0((a_7342.d_.r().start_.get()), &a_7342.clone(), &q_7343.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7342.skip_.get());;
            self.g___dur_311.set(a_7342.dur_.get());;
            if a_7342.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7329 == 2.0) {
            a_2_9799 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9799.clone().some() {
                a_2_9799.tt_.set(tt_7339);;
                a_2_9799.p_.set(p_7340);;
                if (a_2_9799.d_.r().draw_.get()).some() {
                    q_2_9796 = self.f_evCtx_154(&o_7341, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9799.d_.r().draw_.get()), &a_2_9799.clone(), &q_2_9796.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7329 == 3.0) {
            a_3_9800 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9800.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9800.d_.r().end_.get()).some() {
                    q_4_9798 = self.f_evCtx_154(&o_7341, &self.g___c_308);;
                    self.call2((a_3_9800.d_.r().end_.get()), &a_3_9800.clone(), &q_4_9798.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9801 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9801.clone().some() {
            a_4_9801.tt_.set(tt_7339);;
            a_4_9801.p_.set(p_7340);;
        }
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_1015(&self.g___c_308, &o_7341);
        self.f_noClip_19();
    }

    fn f_anon_1012(&self, e_7304: &R<S1>) {
        e_7304.b_.set([0.0, 1.0, 2.0, 3.0, 4.0]);;
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1012 => { self.f_anon_1012(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_1013(&self, e_7305: &R<S1>, q_7306: &R<S2>) {
        let mut c_7307: Arr<f64> = <Arr<f64>>::u();
        let mut d_7308: Arr<f64> = <Arr<f64>>::u();
        c_7307 = (if q_7306.dusk_.get() { Arr::of(vec![84.0, 60.0, 104.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) });
        d_7308 = (if q_7306.dusk_.get() { Arr::of(vec![60.0, 44.0, 84.0]) } else { Arr::of(vec![92.0, 104.0, 144.0]) });
        Arr::of(e_7305.b_.get().to_vec()).for_each(|b0_: f64, b1_: i64| { let mut n_7309: f64 = b0_;         let mut x_7310: i64 = 0;
        let mut y_7311: i64 = 0;
        let mut f_7312: f64 = f64::NAN;
        x_7310 = i64f(m::round(((-20.0 + (e_7305.p_.get() * 170.0)) - (n_7309 * 6.0))));
        y_7311 = i64f(m::round(((17.0 + (if ((i32f(n_7309) & i32i(1)) != 0) { (n_7309 * 1.8) } else { ((-n_7309) * 1.4) })) + (m::sin((e_7305.p_.get() * 14.0)) * 1.5))));
        f_7312 = m::sin(((e_7305.tt_.get() * 8.0) + (n_7309 * 1.9)));
        self.f_hl_618_0((x_7310 - 1), y_7311, 4, &c_7307, f64::NAN);
        self.f_px_616_0((x_7310 + 3), y_7311, &d_7308, f64::NAN);
        if (f_7312 > 0.2) {
            self.f_px_616_0(x_7310, (y_7311 - 1), &d_7308, f64::NAN);
            self.f_px_616_0((x_7310 + 1), (y_7311 - 2), &d_7308, f64::NAN);
        } else {
            if (f_7312 < (-0.2)) {
                self.f_px_616_0(x_7310, (y_7311 + 1), &d_7308, f64::NAN);
            } else {
                self.f_hl_618_0(x_7310, (y_7311 - 1), 2, &d_7308, f64::NAN);
            }
        }
 });
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1013 => { self.f_anon_1013(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
