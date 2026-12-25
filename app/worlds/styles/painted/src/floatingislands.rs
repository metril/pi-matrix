// Converted from the JS world "floatingislands" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("floatingislands.bin");
static BLOBS: [&[u8]; 16] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/bf17001e78.bin"), include_bytes!("blobs/d727493110.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("cranes", 520.0, 17.0).night().ok(|q| !q.storm),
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
    fi9_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), fi9_: Ld::ld(r) } } }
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
    /// am far bnk orb slt slk sln bB bBf bBg bBp bL bLf bLg bLp bM bMf bMg bMp bT bTf bTg bTp bt bw ca cov ct cvn cy cy2 den dock door drip dto dx el flw fr fw hold ic icp lfl li lit ln lnx look lp lt lx ly moov need on px sag sail sb shp smk st2 sunv sw9 td tie up wet win wn wp gu
    d: [Cell<f64>; 74],
    x: Extra<f64>,
    B_: JC<R<S20>>,
    I_: JC<Ta<f64>>,
    c_: JC<R<S21>>,
    dp_: JC<Arr<R<S22>>>,
    dw_: Cell<Sym>,
    fA_: JC<R<S23>>,
    fB_: JC<R<S23>>,
    fN_: JC<R<S23>>,
    kb_: JC<Ta<f32>>,
    lv_: JC<Arr<Arr<f64>>>,
    sfr_: JC<R<S24>>,
    sp_: JC<Arr<Arr<f64>>>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), B_: Ld::ld(r), I_: Ld::ld(r), c_: Ld::ld(r), dp_: Ld::ld(r), dw_: Ld::ld(r), fA_: Ld::ld(r), fB_: Ld::ld(r), fN_: Ld::ld(r), kb_: Ld::ld(r), lv_: Ld::ld(r), sfr_: Ld::ld(r), sp_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r) } } }
static K_S8: [Sym; 74] = [Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(149), Sym(195), Sym(196), Sym(197), Sym(147), Sym(198), Sym(199), Sym(200), Sym(146), Sym(201), Sym(202), Sym(203), Sym(148), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(139), Sym(210), Sym(211), Sym(212), Sym(213), Sym(142), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(141), Sym(220), Sym(140), Sym(221), Sym(145), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(144), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(143), Sym(249), Sym(250)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 188 => Some(0), 189 => Some(1), 190 => Some(2), 191 => Some(3), 192 => Some(4), 193 => Some(5), 194 => Some(6), 149 => Some(7), 195 => Some(8), 196 => Some(9), 197 => Some(10), 147 => Some(11), 198 => Some(12), 199 => Some(13), 200 => Some(14), 146 => Some(15), 201 => Some(16), 202 => Some(17), 203 => Some(18), 148 => Some(19), 204 => Some(20), 205 => Some(21), 206 => Some(22), 207 => Some(23), 208 => Some(24), 209 => Some(25), 139 => Some(26), 210 => Some(27), 211 => Some(28), 212 => Some(29), 213 => Some(30), 142 => Some(31), 214 => Some(32), 215 => Some(33), 216 => Some(34), 217 => Some(35), 218 => Some(36), 219 => Some(37), 141 => Some(38), 220 => Some(39), 140 => Some(40), 221 => Some(41), 145 => Some(42), 222 => Some(43), 223 => Some(44), 224 => Some(45), 225 => Some(46), 226 => Some(47), 227 => Some(48), 228 => Some(49), 229 => Some(50), 230 => Some(51), 231 => Some(52), 232 => Some(53), 233 => Some(54), 234 => Some(55), 235 => Some(56), 236 => Some(57), 237 => Some(58), 238 => Some(59), 239 => Some(60), 240 => Some(61), 241 => Some(62), 242 => Some(63), 243 => Some(64), 144 => Some(65), 244 => Some(66), 245 => Some(67), 246 => Some(68), 247 => Some(69), 248 => Some(70), 143 => Some(71), 249 => Some(72), 250 => Some(73), _ => None } }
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
    fr9_: Cell<f64>,
    gu_: Cell<f64>,
    k1_: Cell<f64>,
    k2_: Cell<f64>,
    kbs_: Cell<f64>,
    kd_: Cell<f64>,
    kf_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    sh_: Cell<f64>,
    wl_: Cell<f64>,
    b1_: Cell<f64>,
    b2_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    RK_: JC<Arr<Arr<f64>>>,
    Qq_: JC<Arr<Arr<f64>>>,
    gold_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    tc_: JC<NMap<Arr<f64>>>,
    Q_: JC<Arr<R<S13>>>,
    dw_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), fr9_: Ld::ld(r), gu_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), kbs_: Ld::ld(r), kd_: Ld::ld(r), kf_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), sh_: Ld::ld(r), wl_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), RK_: Ld::ld(r), Qq_: Ld::ld(r), gold_: Ld::ld(r), sc_: Ld::ld(r), wt_: Ld::ld(r), tc_: Ld::ld(r), Q_: Ld::ld(r), dw_: Ld::ld(r) } } }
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
static K_S17: [Sym; 12] = [Sym(136), Sym(251), Sym(252), Sym(253), Sym(254), Sym(133), Sym(255), Sym(256), Sym(257), Sym(135), Sym(258), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 251 => Some(1), 252 => Some(2), 253 => Some(3), 254 => Some(4), 133 => Some(5), 255 => Some(6), 256 => Some(7), 257 => Some(8), 135 => Some(9), 258 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    nx_: Cell<f64>,
    ny_: Cell<f64>,
    m_: Cell<f64>,
    bk_: Cell<bool>,
    r_: Cell<f64>,
    th_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), nx_: Ld::ld(r), ny_: Ld::ld(r), m_: Ld::ld(r), bk_: Ld::ld(r), r_: Ld::ld(r), th_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S19 {
    x0_: Cell<f64>,
    w_: Cell<f64>,
    M_: JC<Ta<u8>>,
    F_: JC<Ta<f32>>,
    T_: JC<Ta<f32>>,
    Z_: JC<Ta<f32>>,
    B_: JC<Arr<f64>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x0_: Ld::ld(r), w_: Ld::ld(r), M_: Ld::ld(r), F_: Ld::ld(r), T_: Ld::ld(r), Z_: Ld::ld(r), B_: Ld::ld(r) } } }
pub struct S20 {
    /// a dx0 l ph x y
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 6] = [Sym(99), Sym(138), Sym(110), Sym(137), Sym(122), Sym(123)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 138 => Some(1), 110 => Some(2), 137 => Some(3), 122 => Some(4), 123 => Some(5), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> f64 { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 {  } } }
pub struct S22 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    g_: Cell<f64>,
    x_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), x_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S23 {
    h_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    L_: JC<Ta<f32>>,
    p_: JC<Arr<f64>>,
    cv_: Cell<f64>,
    rg_: Cell<f64>,
    up_: Cell<f64>,
    dx_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), L_: Ld::ld(r), p_: Ld::ld(r), cv_: Ld::ld(r), rg_: Ld::ld(r), up_: Ld::ld(r), dx_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r) } } }
pub struct S24 {
    m_: JC<R<S27>>,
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S25 {
    ord: Ord_,
    /// x y ph a l dx0
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 6] = [Sym(122), Sym(123), Sym(137), Sym(99), Sym(110), Sym(138)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 122 => Some(0), 123 => Some(1), 137 => Some(2), 99 => Some(3), 110 => Some(4), 138 => Some(5), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S26 {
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
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S27 {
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
    en_: JC<Arr<R<S28>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S28 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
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
    g_FRESH9_84: u16,
    g_TOD_85: R<S15>,
    g_SKY_KEYS_86: Arr<R<S16>>,
    g_ZONE_131: Ta<u8>,
    g_WFLOOR_301: Cell<i64>,
    g___c_309: R<S9>,
    g___skip_311: Cell<bool>,
    g___dur_312: Cell<f64>,
    g___evd_313: Arr<R<S10>>,
    g_DATA_3698: Arr<R<S4>>,
    g_MAPS_3703: Arr<R<S3>>,
    g_NZ_3704: Ta<f32>,
    g_C64_3705: Sym,
    g_RAMP_3707: Arr<Arr<[f64; 3]>>,
    g_GAP_3708: Arr<f64>,
    g_BLT_3709: Arr<f64>,
    g_PUL_3710: Arr<Arr<[f64; 2]>>,
    g_NT_4055: Ta<f32>,
    g_IX_6462: R<S17>,
    g_PD_6464: Arr<Arr<[f64; 3]>>,
    g_PU_6465: Arr<Arr<[f64; 3]>>,
    g_PN_6466: Arr<Arr<[f64; 3]>>,
    g_LB0_6469: Arr<Arr<f64>>,
    g_CP_6470: Arr<[f64; 6]>,
    g_DCV_6471: Arr<f64>,
    g_DRG_6472: Arr<f64>,
    g_NV_6473: Ta<f32>,
    g_DL_6476: Arr<[f64; 3]>,
    g_HT_6485: NMap<Ta<f32>>,
    g_TM_6488: JC<Ta<u8>>,
    g_SM_6489: JC<Ta<f32>>,
    g_HW_6490: JC<Ta<f32>>,
    g_IM_6494: JC<R<S19>>,
    g_IL_6495: JC<R<S19>>,
    g_IT_6496: JC<R<S19>>,
    g_FI_6497: JC<Arr<R<S19>>>,
    g_HID_6498: Ta<u8>,
    g_FAR_6503: Arr<[f64; 5]>,
    g_RING_6506: Arr<[f64; 4]>,
    g_GEM_6508: Arr<[f64; 6]>,
    g_GP_6509: Arr<Sym>,
    g_HANG_6511: Arr<[f64; 4]>,
    g_AR_6513: JC<Ta<u8>>,
    g_BNK_6520: Arr<f64>,
    g_BM_6529: JC<Ta<i16>>,
    g_BL_6530: JC<Ta<u8>>,
    g_BS_6531: JC<Ta<f32>>,
    g_BU_6532: JC<Ta<i8>>,
    g_BZ_6533: JC<Ta<f32>>,
    g_CE_6534: JC<Arr<R<S18>>>,
    g_TOP_6535: JC<Ta<f32>>,
    g_BOT_6536: JC<Ta<f32>>,
    g_MS_6537: Arr<[f64; 5]>,
    g_BO_6538: Arr<[f64; 6]>,
    g_CT_6540: Ta<i16>,
    g_snx_6541: Ta<f32>,
    g_FL_6543: Arr<[f64; 6]>,
    g_GI_6558: JC<Arr<[f64; 2]>>,
    g_SLB_6561: Arr<[f64; 4]>,
    g_GC_6567: Ta<f32>,
    g_TDE_6571: Arr<f64>,
    g_FNB_6573: Arr<Ta<f32>>,
    g_LM_6576: Ta<u8>,
    g_LB_6577: JC<Ta<f32>>,
    g_SUN9_6586: Arr<f64>,
    g_MOO9_6587: Arr<f64>,
    g_SUNV_6588: Arr<f64>,
    g_MOOV_6589: Arr<f64>,
    g_SHD_6590: Arr<f64>,
    g_FWS_6591: Arr<f64>,
    g_FLW_6592: Arr<f64>,
    g_WIN_6593: Arr<f64>,
    g_DEN_6594: Arr<f64>,
    g_COV_6595: Arr<f64>,
    g_ICE_6596: Arr<f64>,
    g_FURL_6598: Arr<f64>,
    g_FP_6601: Arr<Arr<f64>>,
    g_FS_6602: Arr<Arr<f64>>,
}
impl Core for W {
    const ID: &'static str = "floatingislands";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_FRESH9_84: Ld::ld(r), g_TOD_85: Ld::ld(r), g_SKY_KEYS_86: Ld::ld(r), g_ZONE_131: Ld::ld(r), g_WFLOOR_301: Ld::ld(r), g___c_309: Ld::ld(r), g___skip_311: Ld::ld(r), g___dur_312: Ld::ld(r), g___evd_313: Ld::ld(r), g_DATA_3698: Ld::ld(r), g_MAPS_3703: Ld::ld(r), g_NZ_3704: Ld::ld(r), g_C64_3705: Ld::ld(r), g_RAMP_3707: Ld::ld(r), g_GAP_3708: Ld::ld(r), g_BLT_3709: Ld::ld(r), g_PUL_3710: Ld::ld(r), g_NT_4055: Ld::ld(r), g_IX_6462: Ld::ld(r), g_PD_6464: Ld::ld(r), g_PU_6465: Ld::ld(r), g_PN_6466: Ld::ld(r), g_LB0_6469: Ld::ld(r), g_CP_6470: Ld::ld(r), g_DCV_6471: Ld::ld(r), g_DRG_6472: Ld::ld(r), g_NV_6473: Ld::ld(r), g_DL_6476: Ld::ld(r), g_HT_6485: Ld::ld(r), g_TM_6488: Ld::ld(r), g_SM_6489: Ld::ld(r), g_HW_6490: Ld::ld(r), g_IM_6494: Ld::ld(r), g_IL_6495: Ld::ld(r), g_IT_6496: Ld::ld(r), g_FI_6497: Ld::ld(r), g_HID_6498: Ld::ld(r), g_FAR_6503: Ld::ld(r), g_RING_6506: Ld::ld(r), g_GEM_6508: Ld::ld(r), g_GP_6509: Ld::ld(r), g_HANG_6511: Ld::ld(r), g_AR_6513: Ld::ld(r), g_BNK_6520: Ld::ld(r), g_BM_6529: Ld::ld(r), g_BL_6530: Ld::ld(r), g_BS_6531: Ld::ld(r), g_BU_6532: Ld::ld(r), g_BZ_6533: Ld::ld(r), g_CE_6534: Ld::ld(r), g_TOP_6535: Ld::ld(r), g_BOT_6536: Ld::ld(r), g_MS_6537: Ld::ld(r), g_BO_6538: Ld::ld(r), g_CT_6540: Ld::ld(r), g_snx_6541: Ld::ld(r), g_FL_6543: Ld::ld(r), g_GI_6558: Ld::ld(r), g_SLB_6561: Ld::ld(r), g_GC_6567: Ld::ld(r), g_TDE_6571: Ld::ld(r), g_FNB_6573: Ld::ld(r), g_LM_6576: Ld::ld(r), g_LB_6577: Ld::ld(r), g_SUN9_6586: Ld::ld(r), g_MOO9_6587: Ld::ld(r), g_SUNV_6588: Ld::ld(r), g_MOOV_6589: Ld::ld(r), g_SHD_6590: Ld::ld(r), g_FWS_6591: Ld::ld(r), g_FLW_6592: Ld::ld(r), g_WIN_6593: Ld::ld(r), g_DEN_6594: Ld::ld(r), g_COV_6595: Ld::ld(r), g_ICE_6596: Ld::ld(r), g_FURL_6598: Ld::ld(r), g_FP_6601: Ld::ld(r), g_FS_6602: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_301.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_311.get(), self.g___dur_312.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1039(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f_bit_593(&self, c_3770: i64, P_3760: &Ta<u16>, rng_3757: &Cell<i64>, code_3758: &Cell<f64>, B_3754: &Arr<f64>, at_3759: &Cell<i64>) -> i64 {
        let mut q_3771: i64 = 0;
        let mut b_3772: i64 = 0;
        let mut r_3773: i64 = 0;
        q_3771 = P_3760.geti(c_3770);
        b_3772 = (i64f(m::floor(((rng_3757.get() as f64) / 2048.0))) * q_3771);
        if (code_3758.get() < (b_3772 as f64)) {
            rng_3757.set(b_3772);;
            P_3760.seti(c_3770, (q_3771 + (i32i((2048 - q_3771)) >> (4 & 31))));;
            r_3773 = 0;;
        } else {
            code_3758.set((code_3758.get() - (b_3772 as f64)));;
            rng_3757.set((rng_3757.get() - b_3772));;
            P_3760.seti(c_3770, (q_3771 - (i32i(q_3771) >> (4 & 31))));;
            r_3773 = 1;;
        }
        'l1: while (rng_3757.get() < 16777216) {
            rng_3757.set((rng_3757.get() * 256));;
            code_3758.set(((code_3758.get() * 256.0) + { let t0 = B_3754.get({ let o_ = at_3759.get(); at_3759.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3773;
    }

    fn f_sym_594(&self, c_3774: i64, n_3775: i64, P_3760: &Ta<u16>, rng_3757: &Cell<i64>, code_3758: &Cell<f64>, B_3754: &Arr<f64>, at_3759: &Cell<i64>) -> i64 {
        let mut m_3776: i64 = 0;
        let mut i_3777: i64 = 0;
        m_3776 = 1;
        i_3777 = 0;;
        'l1: while (i_3777 < n_3775) {
            m_3776 = (i32i(i32i(i32i(m_3776) << (1 & 31))) | i32i(self.f_bit_593((c_3774 + m_3776), &P_3760, &rng_3757, &code_3758, &B_3754, &at_3759)));;
            i_3777 = i_3777 + 1;
        }
        return (m_3776 - i32i(i32i(1) << (n_3775 & 31)));
    }

    fn f_open_592(&self, n_3748: f64) -> R<S3> {
        let mut s_3749: Sym = Sym(0);
        let mut L_3750: NMap<f64> = <NMap<f64>>::u();
        let mut i_3751: i64 = 0;
        let mut x_3752: i64 = 0;
        let mut y_3753: i64 = 0;
        let mut B_3754: Arr<f64> = <Arr<f64>>::u();
        let mut v_3755: i64 = 0;
        let mut k_3756: i64 = 0;
        let rng_3757 = Cell::new(0);
        let code_3758 = Cell::new(f64::NAN);
        let at_3759 = Cell::new(0);
        let mut P_3760: Ta<u16> = <Ta<u16>>::u();
        let mut A_3761: Ta<u8> = <Ta<u8>>::u();
        let mut H_3762: Ta<u8> = <Ta<u8>>::u();
        let mut U_3763: Ta<u8> = <Ta<u8>>::u();
        let mut l_3764: i64 = 0;
        let mut u_3765: i64 = 0;
        let mut p_3766: i64 = 0;
        let mut a_3767: i64 = 0;
        let mut k_2_8765: i64 = 0;
        let mut k_3_8766: i64 = 0;
        let mut k_4_8767: i64 = 0;
        let mut i_2_8768: i64 = 0;
        let mut i_3_8769: i64 = 0;
        let mut i_4_8770: i64 = 0;
        let mut p_2_8775: i64 = 0;
        if self.g_MAPS_3703.getf(n_3748).some() {
            return self.g_MAPS_3703.getf(n_3748);
        }
        s_3749 = self.g_DATA_3698.atf(n_3748).b_.get();
        L_3750 = <NMap<f64>>::of();
        B_3754 = Arr::<f64>::of(vec![]);
        v_3755 = 0;
        k_3756 = 0;
        rng_3757.set(4294967295);
        code_3758.set(0.0);
        at_3759.set(1);
        P_3760 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3761 = Ta::<u8>::new(((148 * 40) as f64));
        H_3762 = Ta::<u8>::new(((148 * 40) as f64));
        U_3763 = Ta::<u8>::new(((148 * 40) as f64));
        i_3751 = 0;;
        'l1: while (i_3751 < 64) {
            L_3750.set((self.st.char_at(self.g_C64_3705, (i_3751 as f64)).0 as f64), (i_3751 as f64));;
            i_3751 = i_3751 + 1;
        }
        i_2_8768 = 0;;
        'l2: while (i_2_8768 < self.st.len(s_3749)) {
            v_3755 = (i32i(i32i(i32i(v_3755) << (6 & 31))) | i32f(L_3750.get((self.st.char_at(s_3749, (i_2_8768 as f64)).0 as f64))));;
            k_3756 = (k_3756 + 6);;
            if (k_3756 >= 8) {
                k_3756 = (k_3756 - 8);;
                let _ = B_3754.push(((i32i((i32i(v_3755) >> (k_3756 & 31))) & i32i(255)) as f64));
                v_3755 = (i32i(v_3755) & i32i((i32i(i32i(1) << (k_3756 & 31)) - 1)));;
            }
            i_2_8768 = i_2_8768 + 1;
        }
        i_3_8769 = 0;;
        'l3: while (i_3_8769 < 4) {
            code_3758.set(((code_3758.get() * 256.0) + { let t0 = B_3754.get({ let o_ = at_3759.get(); at_3759.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8769 = i_3_8769 + 1;
        }
        y_3753 = 0;;
        'l4: while (y_3753 < 40) {
            x_3752 = 0;;
            'l5: while (x_3752 < 148) {
                'c5: {
                    i_4_8770 = ((y_3753 * 148) + x_3752);;
                    l_3764 = (if (x_3752 != 0) { (i_4_8770 - 1) } else { (-1) });;
                    u_3765 = (if (y_3753 != 0) { (i_4_8770 - 148) } else { (-1) });;
                    a_3767 = { let t1 = i_4_8770; let t2 = self.f_sym_594((((((if (l_3764 < 0) { 0 } else { A_3761.geti(l_3764) }) * 16) + ((if (u_3765 < 0) { 0 } else { A_3761.geti(u_3765) }) * 4)) + (if ((u_3765 < 0) || (x_3752 == (148 - 1))) { 0 } else { A_3761.geti((u_3765 + 1)) })) * 4), 2, &P_3760, &rng_3757, &code_3758, &B_3754, &at_3759); A_3761.seti(t1, t2); t2 };;
                    if !(a_3767 != 0) {
                        if (l_3764 >= 0) {
                            H_3762.seti(i_4_8770, H_3762.geti(l_3764));;
                            U_3763.seti(i_4_8770, U_3763.geti(l_3764));;
                        }
                        break 'c5;
                    }
                    p_3766 = (if ((l_3764 < 0) || !(A_3761.geti(l_3764) != 0)) { (if (u_3765 < 0) { 0 } else { H_3762.geti(u_3765) }) } else { (if ((u_3765 < 0) || !(A_3761.geti(u_3765) != 0)) { H_3762.geti(l_3764) } else { (i32i(((H_3762.geti(l_3764) + H_3762.geti(u_3765)) + 1)) >> (1 & 31)) }) });;
                    k_2_8765 = (if ((l_3764 < 0) || (u_3765 < 0)) { 0 } else { 3.min((H_3762.geti(l_3764) - H_3762.geti(u_3765)).abs()) });;
                    { let t3 = i_4_8770; let t4 = self.f_sym_594((1024 + (((p_3766 * 4) + k_2_8765) * 16)), 4, &P_3760, &rng_3757, &code_3758, &B_3754, &at_3759); H_3762.seti(t3, t4); };
                    k_3_8766 = (H_3762.geti(i_4_8770) - p_3766);;
                    k_4_8767 = (if (k_3_8766 < (-1)) { 0 } else { (if (k_3_8766 < 0) { 1 } else { (if (k_3_8766 == 0) { 2 } else { (if (k_3_8766 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8775 = (if ((l_3764 < 0) || !(A_3761.geti(l_3764) != 0)) { (if (u_3765 < 0) { 0 } else { U_3763.geti(u_3765) }) } else { (if ((u_3765 < 0) || !(A_3761.geti(u_3765) != 0)) { U_3763.geti(l_3764) } else { (i32i(((U_3763.geti(l_3764) + U_3763.geti(u_3765)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8770; let t6 = self.f_sym_594((4096 + (((p_2_8775 * 5) + k_4_8767) * 16)), 4, &P_3760, &rng_3757, &code_3758, &B_3754, &at_3759); U_3763.seti(t5, t6); };
                }
                x_3752 = x_3752 + 1;
            }
            y_3753 = y_3753 + 1;
        }
        return { let t7 = n_3748; let t8 = R::new(S3 { A_: JC::new(A_3761.clone()), H_: JC::new(H_3762.clone()), U_: JC::new(U_3763.clone()) }); self.g_MAPS_3703.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4012: i64 = 0;
        i_4012 = 0;
        'l1: while (i_4012 < 11) {
            let _ = self.f_open_592((i_4012 as f64));
            i_4012 = i_4012 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1422: &R<S0>, c_1423: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1422.clone()), tod_: Cell::new(o_1422.tod_.get()), day_: Cell::new((o_1422.tod_.get() == Sym(130))), dusk_: Cell::new((o_1422.tod_.get() == Sym(131))), night_: Cell::new((o_1422.tod_.get() == Sym(132))), wx_: Cell::new(o_1422.wx_.get()), wind_: Cell::new(o_1422.wind_.get()), haze_: Cell::new(o_1422.haze_.get()), lights_: Cell::new(o_1422.lights_.get()), rain_: Cell::new(((o_1422.wx_.get() == Sym(133)) || (o_1422.wx_.get() == Sym(134)))), snow_: Cell::new((o_1422.wx_.get() == Sym(135))), storm_: Cell::new((o_1422.wx_.get() == Sym(134))), clear_: Cell::new((o_1422.wx_.get() == Sym(136))), t_: Cell::new(c_1423.t_.get()), dt_: Cell::new({ let t0 = c_1423.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1422.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_364: i64, y_365: i64, w_366: i64, h_367: i64) {
        self.g_clip_6.x0_.set((0.max(x_364) as f64));;
        self.g_clip_6.y0_.set((0.max(y_365) as f64));;
        self.g_clip_6.x1_.set((128.min((x_364 + w_366)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_365 + h_367)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_319: f64, a_320: i64, b_321: i64) -> f64 {
        return (if (v_319 < (a_320 as f64)) { (a_320 as f64) } else { (if (v_319 > (b_321 as f64)) { (b_321 as f64) } else { v_319 }) });
    }

    fn f_C_1(&self, h_316: &Arr<f64>) -> Arr<f64> {
        let mut c_317: f64 = f64::NAN;
        let mut v_318: f64 = f64::NAN;
        return h_316.clone();
    }

    fn f_lin9_6(&self, v_330: f64) -> f64 {
        let mut v_330 = v_330;
        v_330 = (v_330 / 255.0);;
        return (if (v_330 <= 0.04045) { (v_330 / 12.92) } else { m::pow(((v_330 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_336: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_336 >= 0.0) && (v_336 <= 255.0)) && (v_336 == (i64f(m::floor(v_336)) as f64))) { l_g_LIN9_17.getf(v_336) } else { self.f_lin9_6(v_336) });
    }

    fn f_toLab_11(&self, c_340: &Arr<f64>) -> [f64; 3] {
        let mut r_341: f64 = f64::NAN;
        let mut g_342: f64 = f64::NAN;
        let mut b_343: f64 = f64::NAN;
        let mut l_344: f64 = f64::NAN;
        let mut m_345: f64 = f64::NAN;
        let mut s_346: f64 = f64::NAN;
        let mut c_2_7619: Arr<f64> = <Arr<f64>>::u();
        c_2_7619 = self.f_C_1(&c_340);;
        r_341 = self.f_lin_9(c_2_7619.get(0));
        g_342 = self.f_lin_9(c_2_7619.get(1));
        b_343 = self.f_lin_9(c_2_7619.get(2));
        l_344 = m::cbrt((((0.4122214708 * r_341) + (0.5363325363 * g_342)) + (0.0514459929 * b_343)));
        m_345 = m::cbrt((((0.2119034982 * r_341) + (0.6806995451 * g_342)) + (0.1073969566 * b_343)));
        s_346 = m::cbrt((((0.0883024619 * r_341) + (0.2817188376 * g_342)) + (0.6299787005 * b_343)));
        return [(((0.2104542553 * l_344) + (0.793617785 * m_345)) - (0.0040720468 * s_346)), (((1.9779984951 * l_344) - (2.428592205 * m_345)) + (0.4505937099 * s_346)), (((0.0259040371 * l_344) + (0.7827717662 * m_345)) - (0.808675766 * s_346))];
    }

    fn f_labOf_13(&self, h_351: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_351);
    }

    fn f_dlin_10(&self, v_337: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_338: i64 = 0;
        let mut i_339: i64 = 0;
        a_338 = 0;
        i_339 = 128;;
        'l1: while (i_339 >= 1) {
            if (v_337 >= l_g_DLI9_18.get(((a_338 + i_339) - 1))) {
                a_338 = (a_338 + i_339);;
            }
            i_339 = (i32i(i_339) >> (1 & 31));;
        }
        return a_338;
    }

    fn f_fromLab_12(&self, L_347: [f64; 3]) -> Arr<f64> {
        let mut l_348: f64 = f64::NAN;
        let mut m_349: f64 = f64::NAN;
        let mut s_350: f64 = f64::NAN;
        let mut l_2_7620: f64 = f64::NAN;
        let mut m_2_7621: f64 = f64::NAN;
        let mut s_2_7622: f64 = f64::NAN;
        l_348 = ((L_347[0] + (0.3963377774 * L_347[1])) + (0.2158037573 * L_347[2]));
        m_349 = ((L_347[0] - (0.1055613458 * L_347[1])) - (0.0638541728 * L_347[2]));
        s_350 = ((L_347[0] - (0.0894841775 * L_347[1])) - (1.291485548 * L_347[2]));
        l_2_7620 = ((l_348 * l_348) * l_348);;
        m_2_7621 = ((m_349 * m_349) * m_349);;
        s_2_7622 = ((s_350 * s_350) * s_350);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7620) - (3.3077115913 * m_2_7621)) + (0.2309699292 * s_2_7622))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7620) + (2.6097574011 * m_2_7621)) - (0.3413193965 * s_2_7622))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7620) - (0.7034186147 * m_2_7621)) + (1.707614701 * s_2_7622))) as f64)]);
    }

    fn f_mixLab_14(&self, a_352: &Arr<f64>, b_353: &Arr<f64>, t_354: f64) -> Arr<f64> {
        let mut A_355: [f64; 3] = <[f64; 3]>::u();
        let mut B_356: [f64; 3] = <[f64; 3]>::u();
        A_355 = self.f_labOf_13(&a_352);
        B_356 = self.f_labOf_13(&b_353);
        return self.f_fromLab_12([(A_355[0] + ((B_356[0] - A_355[0]) * t_354)), (A_355[1] + ((B_356[1] - A_355[1]) * t_354)), (A_355[2] + ((B_356[2] - A_355[2]) * t_354))]);
    }

    fn f_skyAt_75(&self, el_716: f64) -> Arr<Arr<f64>> {
        let mut k_717: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_718: i64 = 0;
        let mut t_719: f64 = f64::NAN;
        k_717 = self.g_SKY_KEYS_86.clone();
        if (el_716 <= k_717.at(0).e_.get()) {
            return k_717.at(0).c_.get();
        }
        if (el_716 >= k_717.at((k_717.len() - 1)).e_.get()) {
            return k_717.at((k_717.len() - 1)).c_.get();
        }
        i_718 = 1;;
        'l1: while (i_718 < k_717.len()) {
            if (el_716 <= k_717.at(i_718).e_.get()) {
                t_719 = ((el_716 - k_717.at((i_718 - 1)).e_.get()) / (k_717.at(i_718).e_.get() - k_717.at((i_718 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_720: f64 = b0_;         return self.f_mixLab_14(&k_717.at((i_718 - 1)).c_.r().getf(n_720), &k_717.at(i_718).c_.r().getf(n_720), t_719);
 });
            }
            i_718 = i_718 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_814: &R<S9>, o_815: &R<S0>) -> R<S12> {
        let mut s_816: R<S7> = <R<S7>>::u();
        let mut T_817: R<S14> = <R<S14>>::u();
        let mut dt_818: f64 = f64::NAN;
        let mut t_819: f64 = f64::NAN;
        let mut storm_820: bool = false;
        let mut kk_821: f64 = f64::NAN;
        let mut wf_822: f64 = f64::NAN;
        let mut el_823: f64 = f64::NAN;
        s_816 = c_814.st_.r().wk_.get();
        if !s_816.clone().some() {
            s_816 = { let t0 = c_814.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_815.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_815.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_815.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_817 = { let t2 = self.g_TOD_85.dg(o_815.tod_.get()); if t2.some() { t2 } else { self.g_TOD_85.d[0].get() } };
        dt_818 = m::min(0.1, { let t3 = c_814.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_819 = c_814.t_.get();
        storm_820 = (o_815.wx_.get() == Sym(134));
        if (s_816.el_.get().is_nan()) {
            s_816.el_.set(T_817.el_.get());;
            s_816.bx_.set(T_817.bx_.get());;
            s_816.by_.set(T_817.by_.get());;
        }
        kk_821 = (1.0 - m::exp(((-dt_818) * 1.3)));
        {  let t4 = s_816.el_.get(); let t5 = (t4 + ((T_817.el_.get() - s_816.el_.get()) * kk_821)); s_816.el_.set(t5);  };
        {  let t6 = s_816.bx_.get(); let t7 = (t6 + ((T_817.bx_.get() - s_816.bx_.get()) * kk_821)); s_816.bx_.set(t7);  };
        {  let t8 = s_816.by_.get(); let t9 = (t8 + ((T_817.by_.get() - s_816.by_.get()) * kk_821)); s_816.by_.set(t9);  };
        {  let t10 = s_816.wind_.get(); let t11 = (t10 + ((o_815.wind_.get() - s_816.wind_.get()) * (1.0 - m::exp(((-dt_818) * 0.8))))); s_816.wind_.set(t11);  };
        wf_822 = (s_816.wind_.get() / 40.0);
        {  let t12 = s_816.dr_.get(); let t13 = (t12 + (dt_818 * (0.9 + (s_816.wind_.get() * 0.35)))); s_816.dr_.set(t13);  };
        {  let t14 = s_816.sw_.get(); let t15 = (t14 + (dt_818 * (0.7 + (wf_822 * 3.0)))); s_816.sw_.set(t15);  };
        if (storm_820 && (self.rng.next() < (dt_818 * 0.45))) {
            s_816.fl_.set(1.0);;
            s_816.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_816.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_816.fl_.set(m::max(0.0, (s_816.fl_.get() - (dt_818 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_816.sa_.get() + (dt_818 * (if (o_815.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_815.wx_.get() == Sym(133)) || storm_820) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_816.sa_.set(t16); };
        el_823 = s_816.el_.get();
        return { let t17: f64 = t_819; let t18: f64 = dt_818; let t19: R<S7> = s_816.clone(); let t20: f64 = el_823; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_823); let t22: f64 = self.f_clamp_2_0(((el_823 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_816.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_816.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_823 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_823) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_823 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_816.wind_.get(); let t29: f64 = wf_822; let t30: f64 = s_816.dr_.get(); let t31: f64 = s_816.sw_.get(); let t32: f64 = s_816.fl_.get(); let t33: Sym = o_815.wx_.get(); let t34: bool = ((o_815.wx_.get() == Sym(133)) || storm_820); let t35: bool = (o_815.wx_.get() == Sym(135)); let t36: bool = storm_820; let t37: bool = (o_815.wx_.get() != Sym(136)); let t38: bool = o_815.lights_.get(); let t39: f64 = o_815.haze_.get(); let t40: Sym = o_815.future_.get(); let t41: f64 = s_816.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), fr9_: Cell::new(f64::NAN), gu_: Cell::new(f64::NAN), k1_: Cell::new(f64::NAN), k2_: Cell::new(f64::NAN), kbs_: Cell::new(f64::NAN), kd_: Cell::new(f64::NAN), kf_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), wl_: Cell::new(f64::NAN), b1_: Cell::new(f64::NAN), b2_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), A1_: JC::new(<Arr<f64>>::u()), A2_: JC::new(<Arr<f64>>::u()), RK_: JC::new(<Arr<Arr<f64>>>::u()), Qq_: JC::new(<Arr<Arr<f64>>>::u()), gold_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), tc_: JC::new(<NMap<Arr<f64>>>::u()), Q_: JC::new(<Arr<R<S13>>>::u()), dw_: Cell::new(f64::NAN) }) };
    }

    fn f_figures_1023(&self, k_7492: &R<S12>) {
        k_7492.fl_.set(0.5);;
        k_7492.fr9_.set(0.5);;
        k_7492.gu_.set(0.5);;
        k_7492.k1_.set(0.5);;
        k_7492.k2_.set(0.5);;
        k_7492.kbs_.set(0.5);;
        k_7492.kd_.set(0.5);;
        k_7492.kf_.set(0.5);;
        k_7492.nW_.set(0.5);;
        k_7492.uW_.set(0.5);;
        k_7492.sh_.set(0.5);;
        k_7492.wl_.set(0.5);;
        k_7492.b1_.set(0.5);;
        k_7492.b2_.set(0.5);;
        k_7492.lx_.set(0.5);;
        k_7492.ly_.set(0.5);;
        k_7492.A1_.set(<Arr<f64>>::u());;
        k_7492.A2_.set(<Arr<f64>>::u());;
        k_7492.RK_.set(<Arr<Arr<f64>>>::u());;
        k_7492.Qq_.set(<Arr<Arr<f64>>>::u());;
        k_7492.gold_.set(<Arr<f64>>::u());;
        k_7492.sc_.set(<Arr<f64>>::u());;
        k_7492.wt_.set(<Arr<f64>>::u());;
        k_7492.tc_.set(<NMap<Arr<f64>>>::u());;
        k_7492.Q_.set(<Arr<R<S13>>>::u());;
    }

    fn f_N1_667(&self, x_4456: f64) -> f64 {
        let l_g_NT_4055 = self.g_NT_4055.sl();
        let mut x_4456 = x_4456;
        let mut i_4457: i64 = 0;
        let mut f_4458: f64 = f64::NAN;
        let mut a_4459: f64 = f64::NAN;
        x_4456 = (x_4456 * 8.0);;
        i_4457 = i64f(m::floor(x_4456));
        f_4458 = (x_4456 - (i_4457 as f64));
        a_4459 = l_g_NT_4055.get((i32i(i_4457) & i32i(2047)));
        return (a_4459 + ((l_g_NT_4055.get((i32i((i_4457 + 1)) & i32i(2047))) - a_4459) * f_4458));
    }

    fn f_n2_944_0(&self, x_6609: f64, y_6610: f64) -> f64 {
        let l_g_NV_6473 = self.g_NV_6473.sl();
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut f_6613: f64 = f64::NAN;
        let mut g_6614: f64 = f64::NAN;
        let mut a_6615: i64 = 0;
        let mut b_6616: i64 = 0;
        let mut c_6617: i64 = 0;
        let mut d_6618: i64 = 0;
        let mut p_6619: f64 = f64::NAN;
        let mut q_6620: f64 = f64::NAN;
        let mut f_2_9725: f64 = f64::NAN;
        let mut g_2_9726: f64 = f64::NAN;
        i_6611 = i64f(m::floor(x_6609));
        j_6612 = i64f(m::floor(y_6610));
        f_6613 = (x_6609 - (i_6611 as f64));
        g_6614 = (y_6610 - (j_6612 as f64));
        f_2_9725 = ((f_6613 * f_6613) * (3.0 - (2.0 * f_6613)));;
        g_2_9726 = ((g_6614 * g_6614) * (3.0 - (2.0 * g_6614)));;
        a_6615 = i32i(i32i((i32i(j_6612) & i32i(31))) << (5 & 31));
        b_6616 = i32i(i32i((i32i((j_6612 + 1)) & i32i(31))) << (5 & 31));
        c_6617 = (i32i(i_6611) & i32i(31));
        d_6618 = (i32i((i_6611 + 1)) & i32i(31));
        p_6619 = l_g_NV_6473.get((a_6615 + c_6617));
        q_6620 = l_g_NV_6473.get((b_6616 + c_6617));
        p_6619 = (p_6619 + ((l_g_NV_6473.get((a_6615 + d_6618)) - p_6619) * f_2_9725));;
        q_6620 = (q_6620 + ((l_g_NV_6473.get((b_6616 + d_6618)) - q_6620) * f_2_9725));;
        return (p_6619 + ((q_6620 - p_6619) * g_2_9726));
    }

    fn f_hsh_84_0(&self, n_793: f64) -> f64 {
        let mut n_2_7765: f64 = f64::NAN;
        n_2_7765 = (m::sin(((n_793 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7765 - (i64f(m::floor(n_2_7765)) as f64));
    }

    fn f_country_958(&self) {
        let mut x_6767: i64 = 0;
        let mut y_6768: i64 = 0;
        let mut v_6769: i64 = 0;
        let mut r_6770: i64 = 0;
        let mut c_6771: f64 = f64::NAN;
        let mut i_6772: i64 = 0;
        let mut s_6773: f64 = f64::NAN;
        let mut rv_6774: f64 = f64::NAN;
        let mut y_2_9785: i64 = 0;
        if self.g_TM_6488.get().some() {
            return;
        }
        self.g_TM_6488.set(Ta::<u8>::new(8192.0));;
        self.g_SM_6489.set(Ta::<f32>::new(8192.0));;
        self.g_HW_6490.set(Ta::<f32>::new(64.0));;
        y_6768 = 0;;
        'l1: while (y_6768 < 64) {
            self.g_HW_6490.r().set(y_6768, (if (y_6768 < 33) { 0.5 } else { (0.74 * m::pow((1.0 - (((y_6768 - 33) as f64) / 31.0)), 1.7)) }));;
            y_6768 = y_6768 + 1;
        }
        x_6767 = 0;;
        'l2: while (x_6767 < 128) {
            r_6770 = i64f(m::round((33.0 - (self.f_clamp_2_0((((x_6767 - 50) as f64) / 30.0), 0, 1) * ((1.0 + (3.4 * m::exp((-(m::sq((((x_6767 - 108) as f64) / 11.0))))))) + (self.f_N1_667((((x_6767 as f64) * 0.07) + 4.0)) * 1.6))))));;
            y_2_9785 = r_6770;;
            'l3: while (y_2_9785 < 64) {
                i_6772 = ((y_2_9785 * 128) + x_6767);;
                v_6769 = (y_2_9785 - 33);;
                c_6771 = ((40.0 + ((v_6769 as f64) * 1.55)) + ((self.f_N1_667((((y_2_9785 as f64) * 0.19) + 7.0)) - 0.5) * (5.0 + ((v_6769 as f64) * 0.5))));;
                if (y_2_9785 < (33 + 1)) {
                    self.g_TM_6488.r().seti(i_6772, (if (x_6767 > 48) { 1 } else { (if (y_2_9785 < 33) { 0 } else { 2 }) }));;
                } else {
                    if ((x_6767 as f64) < c_6771) {
                        self.g_TM_6488.r().seti(i_6772, 2);;
                    } else {
                        if ((x_6767 as f64) < ((c_6771 + 1.0) + ((v_6769 as f64) * 0.06))) {
                            self.g_TM_6488.r().seti(i_6772, 6);;
                        } else {
                            s_6773 = self.g_DL_6476.at(y_2_9785)[0];
                            { let t0 = self.g_TM_6488.get(); let t1 = i_6772; let t2 = (if (self.f_n2_944_0((((((x_6767 - 70) as f64) * s_6773) * 0.075) + 5.0), ((self.g_DL_6476.at(y_2_9785)[1] * 1.1) + 3.0)) > 0.52) { 4 } else { 3 }); t0.seti(t1, t2); };
                            rv_6774 = ((113.0 - ((v_6769 as f64) * 0.05)) + (m::sin((((v_6769 as f64) * 0.21) + 1.0)) * (1.6 + ((v_6769 as f64) * 0.16))));
                            if (m::abs(((x_6767 as f64) - rv_6774)) < (0.5 + ((v_6769 as f64) * 0.05))) {
                                self.g_TM_6488.r().seti(i_6772, 5);;
                            }
                        }
                    }
                }
                { let t3 = self.g_SM_6489.get(); let t4 = i_6772; let t5 = ((self.f_n2_944_0(((x_6767 as f64) * 0.09), ((y_2_9785 as f64) * 0.22)) * 0.5) + (self.f_hsh_84_0(((i_6772 as f64) * 1.3)) * 0.12)); t3.set(t4, t5); };
                y_2_9785 = y_2_9785 + 1;
            }
            x_6767 = x_6767 + 1;
        }
    }

    fn f_cell_978(&self, x_7074: i64, y_7075: i64) -> i64 {
        return (if ((((x_7074 < 0) || (y_7075 < 0)) || (x_7074 >= 34)) || (y_7075 >= 40)) { (-1) } else { self.g_BM_6529.r().geti(((y_7075 * 34) + x_7074)) });
    }

    fn f_lerp_3(&self, a_322: f64, b_323: f64, t_324: f64) -> f64 {
        return (a_322 + ((b_323 - a_322) * t_324));
    }

    fn f_bark_979(&self, x_7076: i64, y_7077: i64, v_7078: i64) {
        let mut x_7076 = x_7076;
        x_7076 = (x_7076 - 51);;
        if ((((x_7076 < 0) || (x_7076 >= 34)) || (y_7077 < 0)) || (y_7077 >= 40)) {
            return;
        }
        self.g_BL_6530.r().seti(((y_7077 * 34) + x_7076), v_7078);;
    }

    fn f_plant_977(&self) {
        let mut n_7053: i64 = 0;
        let mut x_7054: f64 = f64::NAN;
        let mut y_7055: f64 = f64::NAN;
        let mut i_7056: i64 = 0;
        let mut j_7057: i64 = 0;
        let mut m_7058: i64 = 0;
        let mut a_7059: f64 = f64::NAN;
        let mut b_7060: f64 = f64::NAN;
        let mut q_7061: [f64; 3] = <[f64; 3]>::u();
        let mut d_7062: [f64; 5] = <[f64; 5]>::u();
        let mut G_7063: NMap<f64> = <NMap<f64>>::u();
        let mut GP_7064: NMap<[f64; 2]> = <NMap<[f64; 2]>>::u();
        let mut X_7065: i64 = 0;
        let mut bi_7066: i64 = 0;
        let mut bj_7067: i64 = 0;
        let mut bd_7068: f64 = f64::NAN;
        let mut bc_7069: f64 = f64::NAN;
        let mut lm_7071: f64 = f64::NAN;
        let mut dp_7072: i64 = 0;
        let mut j_2_9935: i64 = 0;
        let mut i_3_9937: i64 = 0;
        let mut i_4_9938: i64 = 0;
        let mut i_5_9939: i64 = 0;
        let mut i_6_9940: i64 = 0;
        let mut x_3_9942: i64 = 0;
        let mut x_4_9943: i64 = 0;
        let mut x_5_9944: i64 = 0;
        let mut x_6_9945: i64 = 0;
        let mut x_7_9946: i64 = 0;
        let mut x_8_9947: i64 = 0;
        let mut y_3_9949: i64 = 0;
        let mut y_4_9950: i64 = 0;
        let mut y_5_9951: i64 = 0;
        let mut y_6_9952: i64 = 0;
        let mut y_7_9953: i64 = 0;
        let mut q_3_9955: [f64; 2] = <[f64; 2]>::u();
        let mut q_4_9956: R<S18> = <R<S18>>::u();
        let mut q_5_9957: f64 = f64::NAN;
        let mut m_3_9959: i64 = 0;
        let mut m_4_9960: i64 = 0;
        let mut d_3_9962: f64 = f64::NAN;
        let mut a_3_9964: f64 = f64::NAN;
        let mut b_3_9966: f64 = f64::NAN;
        if self.g_BM_6529.get().some() {
            return;
        }
        n_7053 = (34 * 40);
        G_7063 = <NMap<f64>>::of();
        self.g_BM_6529.set((Ta::<i16>::new((n_7053 as f64))).fill(-1.0, f64::NAN, f64::NAN));;
        self.g_BL_6530.set(Ta::<u8>::new((n_7053 as f64)));;
        self.g_BS_6531.set(Ta::<f32>::new((n_7053 as f64)));;
        self.g_BU_6532.set(Ta::<i8>::new((n_7053 as f64)));;
        GP_7064 = <NMap<[f64; 2]>>::of();
        self.g_BZ_6533.set(Ta::<f32>::new((n_7053 as f64)));;
        self.g_CE_6534.set(Arr::<R<S18>>::of(vec![]));;
        self.g_TOP_6535.set(Ta::<f32>::new(128.0));;
        self.g_BOT_6536.set(Ta::<f32>::new(128.0));;
        j_7057 = (-1);;
        'l1: while (j_7057 < 16) {
            i_7056 = (-1);;
            'l2: while (i_7056 < 16) {
                x_7054 = (((51.0 + ((i_7056 as f64) * 2.5)) + (((i32i(j_7057) & i32i(1)) as f64) * 1.2)) + ((self.f_hsh_84_0((((i_7056 as f64) * 3.7) + ((j_7057 as f64) * 11.3))) - 0.5) * 1.6));;
                y_7055 = (((j_7057 as f64) * 2.1) + ((self.f_hsh_84_0((((i_7056 as f64) * 7.1) + ((j_7057 as f64) * 5.9))) - 0.5) * 1.3));;
                q_7061 = <[f64; 3]>::u();;
                m_7058 = 0;;
                'l3: while (m_7058 < self.g_MS_6537.len()) {
                    d_7062 = self.g_MS_6537.get(m_7058);;
                    a_7059 = ((x_7054 - d_7062[0]) / d_7062[2]);;
                    b_7060 = ((y_7055 - d_7062[1]) / d_7062[3]);;
                    if (((((a_7059 * a_7059) + (b_7060 * b_7060)) + ((self.f_hsh_84_0(((((i_7056 as f64) * 1.9) + ((j_7057 as f64) * 4.3)) + ((m_7058 as f64) * 2.2))) - 0.5) * 0.7)) + (if (b_7060 > 0.3) { 0.1 } else { 0.0 })) < 1.0) {
                        q_7061 = [a_7059, b_7060, (m_7058 as f64)];;
                    }
                    m_7058 = m_7058 + 1;
                }
                if (q_7061.some() && (y_7055 > 3.0)) {
                    G_7063.set((self.st.cat(self.st.cat(self.st.num((i_7056 as f64)), Sym(97)), self.st.num((j_7057 as f64))).0 as f64), (self.g_CE_6534.r().len() as f64));;
                    let _ = self.g_CE_6534.get().push({ let t0: f64 = x_7054; let t1: f64 = y_7055; let t2: f64 = q_7061[0]; let t3: f64 = q_7061[1]; let t4: f64 = q_7061[2]; let t5: bool = (q_7061[2] < 1.0); let t6: f64 = (self.f_hsh_84_0((((i_7056 as f64) * 2.3) + ((j_7057 as f64) * 8.7))) - 0.5); let t7: f64 = self.f_hsh_84_0((((i_7056 as f64) * 9.1) + ((j_7057 as f64) * 3.3))); let t8: f64 = 0.0; R::new(S18 { x_: Cell::new(t0), y_: Cell::new(t1), nx_: Cell::new(t2), ny_: Cell::new(t3), m_: Cell::new(t4), bk_: Cell::new(t5), r_: Cell::new(t6), th_: Cell::new(t7), e_: Cell::new(t8) }) });
                } else {
                    G_7063.set((self.st.cat(self.st.cat(self.st.num((i_7056 as f64)), Sym(97)), self.st.num((j_7057 as f64))).0 as f64), -1.0);;
                }
                GP_7064.set((self.st.cat(self.st.cat(self.st.num((i_7056 as f64)), Sym(97)), self.st.num((j_7057 as f64))).0 as f64), [x_7054, y_7055]);;
                i_7056 = i_7056 + 1;
            }
            j_7057 = j_7057 + 1;
        }
        y_3_9949 = 0;;
        'l4: while (y_3_9949 < 40) {
            x_3_9942 = 0;;
            'l5: while (x_3_9942 < 34) {
                X_7065 = (51 + x_3_9942);
                bi_7066 = i64f(m::floor(((x_3_9942 as f64) / 2.5)));
                bj_7067 = i64f(m::floor(((y_3_9949 as f64) / 2.1)));
                bd_7068 = 99.0;
                bc_7069 = -1.0;
                j_2_9935 = (bj_7067 - 1);;
                'l6: while (j_2_9935 <= (bj_7067 + 2)) {
                    i_3_9937 = (bi_7066 - 2);;
                    'l7: while (i_3_9937 <= (bi_7066 + 2)) {
                        'c7: {
                            q_3_9955 = GP_7064.get((self.st.cat(self.st.cat(self.st.num((i_3_9937 as f64)), Sym(97)), self.st.num((j_2_9935 as f64))).0 as f64));;
                            if !q_3_9955.some() {
                                break 'c7;
                            }
                            a_3_9964 = ((X_7065 as f64) - q_3_9955[0]);;
                            b_3_9966 = (((y_3_9949 as f64) - q_3_9955[1]) * 1.25);;
                            d_3_9962 = (((a_3_9964 * a_3_9964) + (b_3_9966 * b_3_9966)) + (m::abs((a_3_9964 + (b_3_9966 * 0.6))) * 0.5));;
                            if (d_3_9962 < bd_7068) {
                                bd_7068 = d_3_9962;;
                                bc_7069 = G_7063.get((self.st.cat(self.st.cat(self.st.num((i_3_9937 as f64)), Sym(97)), self.st.num((j_2_9935 as f64))).0 as f64));;
                            }
                        }
                        i_3_9937 = i_3_9937 + 1;
                    }
                    j_2_9935 = j_2_9935 + 1;
                }
                self.g_BM_6529.r().set(((y_3_9949 * 34) + x_3_9942), (if (bd_7068 > 6.0) { -1.0 } else { bc_7069 }));;
                x_3_9942 = x_3_9942 + 1;
            }
            y_3_9949 = y_3_9949 + 1;
        }
        y_4_9950 = 0;;
        'l8: while (y_4_9950 < 40) {
            x_4_9943 = 0;;
            'l9: while (x_4_9943 < 34) {
                'c9: {
                    m_3_9959 = self.f_cell_978(x_4_9943, y_4_9950);;
                    i_4_9938 = ((y_4_9950 * 34) + x_4_9943);;
                    if (m_3_9959 < 0) {
                        break 'c9;
                    }
                    if ((((self.f_cell_978((x_4_9943 - 1), y_4_9950) < 0) || (self.f_cell_978(x_4_9943, (y_4_9950 + 1)) < 0)) || (self.f_cell_978((x_4_9943 + 1), y_4_9950) < 0)) || (self.f_cell_978(x_4_9943, (y_4_9950 - 1)) < 0)) {
                        self.g_CE_6534.r().at(m_3_9959).e_.set(1.0);;
                    }
                    { let t9 = self.g_BU_6532.get(); let t10 = i_4_9938; let t11 = (if (self.f_cell_978(x_4_9943, (y_4_9950 + 1)) != m_3_9959) { (-2) } else { (if ((self.f_cell_978(x_4_9943, (y_4_9950 - 1)) != m_3_9959) && (self.f_cell_978((x_4_9943 - 1), y_4_9950) != m_3_9959)) { 2 } else { (if (self.f_cell_978((x_4_9943 - 1), y_4_9950) != m_3_9959) { 1 } else { 0 }) }) }); t9.seti(t10, t11); };
                }
                x_4_9943 = x_4_9943 + 1;
            }
            y_4_9950 = y_4_9950 + 1;
        }
        x_5_9944 = 0;;
        'l10: while (x_5_9944 < 34) {
            lm_7071 = -1.0;
            dp_7072 = 99;
            y_5_9951 = 0;;
            'l11: while (y_5_9951 < 40) {
                'c11: {
                    m_4_9960 = self.f_cell_978(x_5_9944, y_5_9951);;
                    i_5_9939 = ((y_5_9951 * 34) + x_5_9944);;
                    if (m_4_9960 < 0) {
                        lm_7071 = -1.0;;
                        dp_7072 = 99;;
                        break 'c11;
                    }
                    q_4_9956 = self.g_CE_6534.r().get(m_4_9960);;
                    if ((!same(q_4_9956.m_.get(), lm_7071) && !q_4_9956.bk_.get()) && ((lm_7071 < 0.0) || (q_4_9956.ny_.get() < 0.1))) {
                        dp_7072 = 0;;
                        lm_7071 = q_4_9956.m_.get();;
                    } else {
                        dp_7072 = dp_7072 + 1;
                    }
                    { let t12 = self.g_BS_6531.get(); let t13 = i_5_9939; let t14 = (if ((dp_7072 < 2) && !q_4_9956.bk_.get()) { ((0.08 + ((dp_7072 as f64) * 0.3)) + (self.f_hsh_84_0(((((i32i(x_5_9944) >> (1 & 31)) as f64) * 3.1) + q_4_9956.m_.get())) * 0.3)) } else { 0.0 }); t12.set(t13, t14); };
                }
                y_5_9951 = y_5_9951 + 1;
            }
            x_5_9944 = x_5_9944 + 1;
        }
        self.g_BO_6538.clone().for_each(|b0_: [f64; 6], b1_: i64| { let mut o_7079: [f64; 6] = b0_; let mut n_7080: i64 = b1_;         let mut st_7081: i64 = 0;
        let mut s_7082: i64 = 0;
        let mut f_7083: f64 = f64::NAN;
        let mut cx_7084: f64 = f64::NAN;
        let mut cy_7085: f64 = f64::NAN;
        let mut w_7086: f64 = f64::NAN;
        let mut k0_7087: i64 = 0;
        st_7081 = i64f(m::ceil((m::max(m::abs((o_7079[2] - o_7079[0])), m::abs((o_7079[3] - o_7079[1]))) * 2.0)));
        s_7082 = 0;;
        'l12: while (s_7082 <= st_7081) {
            f_7083 = ((s_7082 as f64) / (st_7081 as f64));
            cx_7084 = (self.f_lerp_3(o_7079[0], o_7079[2], f_7083) + (m::sin(((f_7083 * 3.1) + ((n_7080 * 2) as f64))) * 0.7));
            cy_7085 = self.f_lerp_3(o_7079[1], o_7079[3], f_7083);
            w_7086 = self.f_lerp_3(o_7079[4], o_7079[5], f_7083);
            if ((n_7080 == 0) && (cy_7085 > 35.0)) {
                w_7086 = (w_7086 + ((cy_7085 - 35.0) * 0.9));;
            }
            x_6_9945 = i64f(m::round((cx_7084 - (w_7086 * 0.6))));;
            'l13: while (x_6_9945 <= i64f(m::round(((cx_7084 + (w_7086 * 0.6)) - 0.2)))) {
                q_5_9957 = (((x_6_9945 as f64) - cx_7084) / w_7086);;
                k0_7087 = (if (q_5_9957 < (-0.2)) { 1 } else { (if (q_5_9957 > 0.25) { 3 } else { 2 }) });;
                self.f_bark_979(x_6_9945, i64f(m::round(cy_7085)), k0_7087);
                x_6_9945 = x_6_9945 + 1;
            }
            s_7082 = s_7082 + 1;
        }
 });
        y_6_9952 = 1;;
        'l14: while (y_6_9952 < 40) {
            x_7_9946 = 0;;
            'l15: while (x_7_9946 < 34) {
                i_6_9940 = ((y_6_9952 * 34) + x_7_9946);;
                if (((self.g_BL_6530.r().geti(i_6_9940) != 0) && !(self.g_BL_6530.r().geti((i_6_9940 - 34)) != 0)) && (y_6_9952 < 34)) {
                    { let t15 = self.g_BZ_6533.get(); let t16 = i_6_9940; let t17 = (0.1 + (self.f_hsh_84_0((((x_7_9946 as f64) * 0.9) + (y_6_9952 as f64))) * 0.4)); t15.set(t16, t17); };
                }
                x_7_9946 = x_7_9946 + 1;
            }
            y_6_9952 = y_6_9952 + 1;
        }
        x_8_9947 = 0;;
        'l16: while (x_8_9947 < 128) {
            self.g_TOP_6535.r().seti(x_8_9947, 99);;
            self.g_BOT_6536.r().seti(x_8_9947, (-1));;
            if (x_8_9947 >= 51) {
                y_7_9953 = 0;;
                'l17: while (y_7_9953 < 40) {
                    if (self.f_cell_978((x_8_9947 - 51), y_7_9953) >= 0) {
                        if (self.g_TOP_6535.r().get(x_8_9947) > 90.0) {
                            self.g_TOP_6535.r().seti(x_8_9947, y_7_9953);;
                        }
                        self.g_BOT_6536.r().seti(x_8_9947, y_7_9953);;
                    }
                    y_7_9953 = y_7_9953 + 1;
                }
            }
            x_8_9947 = x_8_9947 + 1;
        }
    }

    fn f_isle_960(&self, cx_6802: i64, hw_6803: f64, y0_6804: i64, bk_6805: f64, fr_6806: f64, tips_6807: &Arr<[f64; 4]>, sd_6808: i64, x0_6809: i64, x1_6810: i64) -> R<S19> {
        let mut w_6811: i64 = 0;
        let mut h_6812: i64 = 0;
        let mut M_6813: Ta<u8> = <Ta<u8>>::u();
        let mut F_6814: Ta<f32> = <Ta<f32>>::u();
        let mut T_6815: Ta<f32> = <Ta<f32>>::u();
        let mut Z_6816: Ta<f32> = <Ta<f32>>::u();
        let mut B_6817: Arr<f64> = <Arr<f64>>::u();
        let mut x_6818: i64 = 0;
        let mut y_6819: i64 = 0;
        let mut n_6820: i64 = 0;
        let mut i_6821: i64 = 0;
        let mut u_6822: f64 = f64::NAN;
        let mut e_6823: f64 = f64::NAN;
        let mut top_6824: i64 = 0;
        let mut rim_6825: i64 = 0;
        let mut lip_6826: i64 = 0;
        let mut bt_6827: f64 = f64::NAN;
        let mut bf_6828: i64 = 0;
        let mut bd_6829: i64 = 0;
        let mut tp_6830: [f64; 4] = <[f64; 4]>::u();
        let mut a_6831: f64 = f64::NAN;
        let mut dp_6832: f64 = f64::NAN;
        let mut bot_6833: i64 = 0;
        let mut bestf_6834: f64 = f64::NAN;
        let mut bestd_6835: f64 = f64::NAN;
        let mut lv_6836: i64 = 0;
        let mut fx_6837: f64 = f64::NAN;
        let mut ww_6838: f64 = f64::NAN;
        let mut fr2_6839: f64 = f64::NAN;
        let mut n_2_9818: i64 = 0;
        let mut tp_3_9821: [f64; 4] = <[f64; 4]>::u();
        let mut a_3_9823: f64 = f64::NAN;
        w_6811 = ((x1_6810 - x0_6809) + 1);
        h_6812 = 64;
        M_6813 = Ta::<u8>::new(((w_6811 * h_6812) as f64));
        F_6814 = Ta::<f32>::new(((w_6811 * h_6812) as f64));
        T_6815 = Ta::<f32>::new(((w_6811 * h_6812) as f64));
        Z_6816 = Ta::<f32>::new(((w_6811 * h_6812) as f64));
        B_6817 = Arr::<f64>::of(vec![]);
        x_6818 = x0_6809;;
        'l1: while (x_6818 <= x1_6810) {
            'c1: {
                u_6822 = (((x_6818 - cx_6802) as f64) / hw_6803);;
                if (m::abs(u_6822) > 1.0) {
                    let _ = B_6817.push(-1.0);
                    break 'c1;
                }
                e_6823 = m::pow((1.0 - m::pow(m::abs(u_6822), 2.6)), 0.6);;
                top_6824 = (y0_6804 - i64f(m::round(((bk_6805 * e_6823) + (((self.f_N1_667((((x_6818 as f64) * 0.21) + (sd_6808 as f64))) - 0.5) * 1.2) * e_6823)))));
                rim_6825 = (y0_6804 + i64f(m::round((fr_6806 * e_6823))));
                lip_6826 = ((rim_6825 + 1) + i64f(m::round(((self.f_N1_667((((x_6818 as f64) * 0.55) + ((sd_6808 * 3) as f64))) * 2.2) + ((if (self.f_hsh_84_0((((x_6818 as f64) * 1.7) + (sd_6808 as f64))) > 0.72) { 1 } else { 0 }) as f64)))));
                bt_6827 = 0.0;
                bf_6828 = 0;
                bd_6829 = 1;
                n_6820 = 0;;
                'l2: while (n_6820 < tips_6807.len()) {
                    'c2: {
                        tp_6830 = tips_6807.get(n_6820);;
                        a_6831 = (((x_6818 as f64) - tp_6830[0]) / tp_6830[1]);
                        if (m::abs(a_6831) >= 1.0) {
                            break 'c2;
                        }
                        dp_6832 = ((tp_6830[2] * m::pow((1.0 - m::abs(a_6831)), 0.74)) + ((self.f_hsh_84_0(((((x_6818 as f64) * 0.9) + ((n_6820 * 7) as f64)) + (sd_6808 as f64))) - 0.5) * 2.4));
                        if (dp_6832 > bt_6827) {
                            bt_6827 = dp_6832;;
                        }
                    }
                    n_6820 = n_6820 + 1;
                }
                bot_6833 = lip_6826.max(i64f(m::round(((y0_6804 as f64) + bt_6827))));
                let _ = B_6817.push((bot_6833 as f64));
                y_6819 = top_6824;;
                'l3: while (y_6819 <= bot_6833) {
                    'c3: {
                        if ((y_6819 < 0) || (y_6819 >= h_6812)) {
                            break 'c3;
                        }
                        i_6821 = (((y_6819 * w_6811) + x_6818) - x0_6809);;
                        if (y_6819 <= rim_6825) {
                            { let t0 = i_6821; let t1 = (if (y_6819 == top_6824) { 1 } else { (if (((((y_6819 - top_6824) as f64) / (1.max((rim_6825 - top_6824)) as f64)) + ((self.f_N1_667(((((x_6818 as f64) * 0.1) + ((y_6819 as f64) * 0.6)) + (sd_6808 as f64))) - 0.5) * 0.7)) < 0.5) { 1 } else { 2 }) }); M_6813.seti(t0, t1); };
                            { let t2 = i_6821; let t3 = (0.08 + (self.f_n2_944_0(((x_6818 as f64) * 0.22), (((y_6819 as f64) * 0.5) + (sd_6808 as f64))) * 0.55)); Z_6816.set(t2, t3); };
                        } else {
                            if (y_6819 <= lip_6826) {
                                M_6813.seti(i_6821, 3);;
                                Z_6816.set(i_6821, 0.75);;
                            } else {
                                M_6813.seti(i_6821, 4);;
                                bestf_6834 = 0.0;
                                bestd_6835 = -1.0;
                                n_2_9818 = 0;;
                                'l4: while (n_2_9818 < tips_6807.len()) {
                                    'c4: {
                                        tp_3_9821 = tips_6807.get(n_2_9818);;
                                        lv_6836 = i64f(m::floor((((((y_6819 - y0_6804) as f64) / 4.6) + ((n_2_9818 as f64) * 0.37)) + (self.f_N1_667(((((x_6818 as f64) * 0.12) + ((n_2_9818 * 5) as f64)) + (sd_6808 as f64))) * 0.8))));
                                        fx_6837 = ((self.f_hsh_84_0(((((lv_6836 as f64) * 3.1) + ((n_2_9818 * 9) as f64)) + (sd_6808 as f64))) - 0.5) * 0.36);
                                        ww_6838 = (tp_3_9821[1] * m::pow(m::max(0.0, (1.0 - (((y_6819 - y0_6804) as f64) / tp_3_9821[2]))), 0.92));
                                        a_3_9823 = (((x_6818 as f64) - tp_3_9821[0]) / m::max(1.0, ww_6838));;
                                        if (m::abs(a_3_9823) > 1.12) {
                                            break 'c4;
                                        }
                                        if (tp_3_9821[3] >= bestd_6835) {
                                            bestd_6835 = tp_3_9821[3];;
                                            bestf_6834 = (a_3_9823 + fx_6837);;
                                            bd_6829 = lv_6836;;
                                        }
                                    }
                                    n_2_9818 = n_2_9818 + 1;
                                }
                                if (bestd_6835 < 0.0) {
                                    bestf_6834 = 0.8;;
                                    bd_6829 = 0;;
                                }
                                F_6814.set(i_6821, (if (bestf_6834 < (-0.42)) { -1.0 } else { (if (bestf_6834 < 0.02) { (-0.4) } else { (if (bestf_6834 < 0.46) { 0.35 } else { 1.0 }) }) }));;
                                { let t4 = i_6821; let t5 = ((self.f_hsh_84_0(((((bd_6829 as f64) * 5.3) + ((if (F_6814.get(i_6821) > 0.0) { 2 } else { 1 }) as f64)) + (sd_6808 as f64))) - 0.5) * 0.24); T_6815.set(t4, t5); };
                                { let t6 = i_6821; let t7 = self.f_clamp_2_0((((y_6819 - y0_6804) as f64) / 22.0), 0, 1); Z_6816.set(t6, t7); };
                                fr2_6839 = (((((y_6819 - y0_6804) as f64) / 4.6) + (bestd_6835 * 0.37)) + (self.f_N1_667(((((x_6818 as f64) * 0.12) + (bestd_6835 * 5.0)) + (sd_6808 as f64))) * 0.8));
                                fr2_6839 = (fr2_6839 - (i64f(m::floor(fr2_6839)) as f64));;
                                if (fr2_6839 < 0.22) {
                                    { let t8 = i_6821; let t9 = T_6815.get(t8); let t10 = (t9 + 0.13); T_6815.set(t8, t10);  };
                                } else {
                                    if (fr2_6839 > 0.8) {
                                        { let t11 = i_6821; let t12 = T_6815.get(t11); let t13 = (t12 - 0.17); T_6815.set(t11, t13);  };
                                    }
                                }
                                if (y_6819 == (lip_6826 + 1)) {
                                    { let t14 = i_6821; let t15 = T_6815.get(t14); let t16 = (t15 - 0.22); T_6815.set(t14, t16);  };
                                }
                            }
                        }
                    }
                    y_6819 = y_6819 + 1;
                }
            }
            x_6818 = x_6818 + 1;
        }
        return R::new(S19 { x0_: Cell::new((x0_6809 as f64)), w_: Cell::new((w_6811 as f64)), M_: JC::new(M_6813.clone()), F_: JC::new(F_6814.clone()), T_: JC::new(T_6815.clone()), Z_: JC::new(Z_6816.clone()), B_: JC::new(B_6817.clone()) });
    }

    fn f_hide_961(&self, I_6840: &R<S19>) {
        let l_g_HID_6498 = self.g_HID_6498.sl();
        let mut x_6841: i64 = 0;
        let mut y_6842: i64 = 0;
        let mut i_6843: f64 = f64::NAN;
        let mut d_6844: i64 = 0;
        let mut ok_6845: i64 = 0;
        y_6842 = 26;;
        'l1: while (y_6842 < 51) {
            x_6841 = 0;;
            'l2: while (((x_6841 as f64) < I_6840.w_.get()) && (((x_6841 as f64) + I_6840.x0_.get()) < 128.0)) {
                ok_6845 = 1;;
                d_6844 = (-4);;
                'l3: while (d_6844 <= 4) {
                    i_6843 = ((((y_6842 + d_6844) as f64) * I_6840.w_.get()) + (x_6841 as f64));;
                    if !(I_6840.M_.r().getif(i_6843) != 0) {
                        ok_6845 = 0;;
                    }
                    d_6844 = d_6844 + 1;
                }
                if (ok_6845 != 0) {
                    l_g_HID_6498.setif(((((y_6842 * 128) + x_6841) as f64) + I_6840.x0_.get()), 1);;
                }
                x_6841 = x_6841 + 1;
            }
            y_6842 = y_6842 + 1;
        }
    }

    fn f_isles_962(&self) {
        if self.g_IM_6494.get().some() {
            return;
        }
        self.g_IM_6494.set(self.f_isle_960(77, 31.0, 39, 4.0, 4.0, &Arr::<[f64; 4]>::of(vec![[51.0, 6.0, 8.0, 1.0], [101.0, 8.0, 12.0, 1.0], [90.0, 14.0, 19.0, 2.0], [65.0, 12.0, 17.0, 2.0], [79.0, 18.0, 26.0, 3.0]]), 3, 45, 109));;
        self.g_IL_6495.set(self.f_isle_960(5, 21.0, 42, 2.0, 1.6, &Arr::<[f64; 4]>::of(vec![[-6.0, 11.0, 15.0, 1.0], [21.0, 6.0, 7.0, 1.0], [14.0, 9.0, 13.0, 2.0], [5.0, 12.0, 20.0, 3.0]]), 8, 0, 27));;
        self.g_IT_6496.set(self.f_isle_960(36, 9.0, 27, 1.4, 1.0, &Arr::<[f64; 4]>::of(vec![[31.0, 5.0, 7.0, 1.0], [41.0, 5.0, 6.0, 1.0], [36.0, 8.0, 13.0, 3.0]]), 5, 26, 46));;
        self.f_hide_961(&self.g_IM_6494.get());
        self.f_hide_961(&self.g_IL_6495.get());
        self.g_FI_6497.set(Arr::<R<S19>>::of(vec![self.f_isle_960(13, 12.0, 6, 1.4, 1.0, &Arr::<[f64; 4]>::of(vec![[7.0, 6.0, 8.0, 1.0], [19.0, 5.0, 7.0, 1.0], [13.0, 8.0, 15.0, 3.0]]), 21, 0, 26), self.f_isle_960(8, 7.0, 5, 1.0, 0.8, &Arr::<[f64; 4]>::of(vec![[5.0, 4.0, 6.0, 1.0], [9.0, 5.0, 10.0, 2.0]]), 33, 0, 16), self.f_isle_960(17, 16.0, 5, 1.6, 1.0, &Arr::<[f64; 4]>::of(vec![[8.0, 8.0, 8.0, 1.0], [27.0, 7.0, 9.0, 1.0], [18.0, 10.0, 15.0, 3.0]]), 47, 0, 34), self.f_isle_960(5, 4.6, 4, 0.8, 0.6, &Arr::<[f64; 4]>::of(vec![[5.0, 4.0, 7.0, 1.0]]), 52, 0, 10), self.f_isle_960(6, 5.6, 3, 0.8, 0.3, &Arr::<[f64; 4]>::of(vec![[4.0, 4.0, 7.0, 1.0], [8.0, 4.0, 10.0, 2.0]]), 61, 0, 12), self.f_isle_960(4, 3.4, 3, 0.6, 0.4, &Arr::<[f64; 4]>::of(vec![[4.0, 3.4, 5.0, 1.0]]), 72, 0, 8), self.f_isle_960(5, 5.0, 2, 0.6, 0.2, &Arr::<[f64; 4]>::of(vec![[3.0, 3.0, 5.0, 1.0], [6.0, 4.0, 9.0, 2.0]]), 83, 0, 10), self.f_isle_960(3, 2.6, 2, 0.4, 0.3, &Arr::<[f64; 4]>::of(vec![[3.0, 2.6, 4.0, 1.0]]), 94, 0, 6), self.f_isle_960(5, 4.4, 2, 0.5, 0.2, &Arr::<[f64; 4]>::of(vec![[4.0, 4.4, 9.0, 1.0]]), 15, 0, 10), self.f_isle_960(4, 3.6, 2, 0.4, 0.2, &Arr::<[f64; 4]>::of(vec![[4.0, 3.6, 7.0, 1.0]]), 5, 0, 8)]));;
    }

    fn f_state0_1021(&self) -> R<S8> {
        return { let t0: R<S20> = <R<S20>>::u(); let t1: Ta<f64> = <Ta<f64>>::u(); let t2: f64 = 0.5; let t3: f64 = 0.5; let t4: f64 = 0.5; let t5: f64 = 0.5; let t6: f64 = 0.5; let t7: f64 = 0.0; let t8: f64 = 0.0; let t9: f64 = 0.5; let t10: f64 = 0.5; let t11: f64 = 0.5; let t12: f64 = 0.5; let t13: f64 = 0.5; let t14: f64 = 0.5; let t15: f64 = 0.5; let t16: f64 = 0.5; let t17: f64 = 0.5; let t18: f64 = 0.5; let t19: f64 = 0.5; let t20: f64 = 0.5; let t21: f64 = 0.5; let t22: f64 = 0.5; let t23: f64 = 0.5; let t24: f64 = 0.5; let t25: f64 = 0.5; let t26: f64 = 0.5; let t27: R<S21> = <R<S21>>::u(); let t28: f64 = 0.5; let t29: f64 = 0.5; let t30: f64 = 0.5; let t31: f64 = 0.5; let t32: f64 = 0.5; let t33: f64 = 0.5; let t34: f64 = 0.5; let t35: f64 = (false as i64 as f64); let t36: f64 = 0.5; let t37: Arr<R<S22>> = <Arr<R<S22>>>::u(); let t38: f64 = 0.5; let t39: f64 = 0.5; let t40: Sym = Sym(1); let t41: f64 = 0.5; let t42: f64 = 0.5; let t43: R<S23> = <R<S23>>::u(); let t44: R<S23> = <R<S23>>::u(); let t45: R<S23> = <R<S23>>::u(); let t46: f64 = 0.5; let t47: f64 = 0.5; let t48: f64 = 0.5; let t49: f64 = 0.5; let t50: f64 = 0.5; let t51: f64 = 0.5; let t52: Ta<f32> = <Ta<f32>>::u(); let t53: f64 = 0.5; let t54: f64 = 0.0; let t55: f64 = (false as i64 as f64); let t56: f64 = 0.5; let t57: f64 = 0.5; let t58: f64 = 0.5; let t59: f64 = 0.5; let t60: f64 = 0.5; let t61: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t62: f64 = 0.5; let t63: f64 = 0.5; let t64: f64 = 0.5; let t65: f64 = (false as i64 as f64); let t66: f64 = 0.0; let t67: f64 = 0.5; let t68: f64 = 0.5; let t69: R<S24> = <R<S24>>::u(); let t70: f64 = 0.5; let t71: f64 = f64::NAN; let t72: f64 = 0.5; let t73: f64 = 0.5; let t74: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t75: f64 = 0.5; let t76: f64 = 0.5; let t77: f64 = 0.5; let t78: f64 = 0.0; let t79: f64 = 0.5; let t80: f64 = 0.5; let t81: Ta<f64> = <Ta<f64>>::u(); let t82: Ta<f64> = <Ta<f64>>::u(); let t83: f64 = 0.5; let t84: f64 = 0.5; let t85: f64 = 0.5; let t86: f64 = 0.5; R::new(S8 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t38), Cell::new(t39), Cell::new(t41), Cell::new(t42), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51), Cell::new(t53), Cell::new(t54), Cell::new(t55), Cell::new(t56), Cell::new(t57), Cell::new(t58), Cell::new(t59), Cell::new(t60), Cell::new(t62), Cell::new(t63), Cell::new(t64), Cell::new(t65), Cell::new(t66), Cell::new(t67), Cell::new(t68), Cell::new(t70), Cell::new(t71), Cell::new(t72), Cell::new(t73), Cell::new(t75), Cell::new(t76), Cell::new(t77), Cell::new(t78), Cell::new(t79), Cell::new(t80), Cell::new(t83), Cell::new(t84), Cell::new(t85), Cell::new(t86), Cell::new(f64::NAN)], x: Default::default(), B_: JC::new(t0), I_: JC::new(t1), c_: JC::new(t27), dp_: JC::new(t37), dw_: Cell::new(t40), fA_: JC::new(t43), fB_: JC::new(t44), fN_: JC::new(t45), kb_: JC::new(t52), lv_: JC::new(t61), sfr_: JC::new(t69), sp_: JC::new(t74), v_: JC::new(t81), w_: JC::new(t82) }) };
    }

    fn f_put_1022(&self, o_7489: &R<S20>, q_7490: &R<S25>) -> R<S20> {
        let mut n_7491: Sym = Sym(0);
        let t0 = q_7490.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(122), Sym(123), Sym(137), Sym(99), Sym(110), Sym(138)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            n_7491 = k_;
                o_7489.ds(n_7491, q_7490.dg(n_7491));;
        }
        return o_7489.clone();
    }

    fn f_clamp_2_1(&self, v_319: f64, a_320: f64, b_321: f64) -> f64 {
        return (if (v_319 < a_320) { a_320 } else { (if (v_319 > b_321) { b_321 } else { v_319 }) });
    }

    fn f_go_1025(&self, n_7504: Sym, to_7505: f64, r_7506: f64, d_7507: f64, S_7494: &R<S8>, k_7493: &R<S12>) {
        if (S_7494.d[27].get() > { let t0 = d_7507; if tr(t0) { t0 } else { 0.0 } }) {
            { let t1 = n_7504; let t2 = S_7494.dg(t1); let t3 = (t2 + self.f_clamp_2_1((to_7505 - S_7494.dg(n_7504)), ((-r_7506) * k_7493.dt_.get()), (r_7506 * k_7493.dt_.get()))); S_7494.ds(t1, t3);  };
        }
    }

    fn f_ride_1008(&self, S_7380: &R<S8>, n_7381: Sym, y_7382: f64, dt_7383: f64, fresh_7384: bool) {
        let mut p_7385: Sym = Sym(0);
        let mut g_7386: Sym = Sym(0);
        p_7385 = self.st.cat(n_7381, Sym(114));
        g_7386 = self.st.cat(n_7381, Sym(105));
        if fresh_7384 {
            { let t0 = p_7385; let t1 = { let t2 = g_7386; let t3 = (i64f(m::round(y_7382)) as f64); S_7380.ds(t2, t3); t3 }; S_7380.ds(t0, t1); };
        }
        if (m::abs((y_7382 - S_7380.dg(g_7386))) > 0.62) {
            { let t4 = g_7386; let t5 = S_7380.dg(t4); let t6 = (t5 + ((if (y_7382 > S_7380.dg(g_7386)) { 1 } else { (-1) }) as f64)); S_7380.ds(t4, t6);  };
        }
        { let t7 = p_7385; let t8 = S_7380.dg(t7); let t9 = (t8 + self.f_clamp_2_1((S_7380.dg(g_7386) - S_7380.dg(p_7385)), ((-dt_7383) * 1.5), (dt_7383 * 1.5))); S_7380.ds(t7, t9);  };
        S_7380.ds(n_7381, (i64f(m::round(S_7380.dg(p_7385))) as f64));;
        S_7380.ds(self.st.cat(n_7381, Sym(104)), (S_7380.dg(p_7385) - S_7380.dg(n_7381)));;
    }

    fn f_clock_1024(&self, k_7493: &R<S12>, S_7494: &R<S8>, on_7495: f64, fresh_7496: bool) {
        let mut t_7497: f64 = f64::NAN;
        let mut i_7498: i64 = 0;
        let mut v_7499: f64 = f64::NAN;
        let mut td_7500: i64 = 0;
        let mut e_7501: f64 = f64::NAN;
        let mut w_7502: Ta<f64> = <Ta<f64>>::u();
        let mut v_2_10158: f64 = f64::NAN;
        t_7497 = k_7493.t_.get();
        e_7501 = (1.0 - m::exp(((-k_7493.dt_.get()) * 0.5)));
        w_7502 = S_7494.w_.get();
        i_7498 = 0;;
        'l1: while (i_7498 < 12) {
            { let t0 = S_7494.v_.get(); let t1 = i_7498; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7498 as f64) == on_7495) { 1 } else { 0 }) as f64) - S_7494.v_.r().get(i_7498)) * e_7501)); t0.set(t1, t3);  };
            { let t4 = i_7498; let t5 = w_7502.get(t4); let t6 = (t5 + ((S_7494.v_.r().get(i_7498) - w_7502.get(i_7498)) * e_7501)); w_7502.set(t4, t6);  };
            i_7498 = i_7498 + 1;
        }
        {  let t7 = S_7494.d[37].get(); let t8 = (t7 + ((k_7493.el_.get() - S_7494.d[37].get()) * (1.0 - m::exp(((-k_7493.dt_.get()) * 0.35))))); S_7494.d[37].set(t8);  };
        k_7493.el_.set(S_7494.d[37].get());;
        td_7500 = (if (k_7493.el_.get() > (if (S_7494.d[66].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7493.el_.get() > (if (S_7494.d[66].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7500 as f64) != S_7494.d[66].get()) {
            S_7494.d[66].set((td_7500 as f64));;
            S_7494.d[25].set(0.0);;
        }
        {  let t9 = self.f_clamp_2_0(((k_7493.el_.get() - 0.12) / 0.5), 0, 1); k_7493.dw_.set(t9); };
        if (k_7493.dw_.get() > 0.996) {
            k_7493.dw_.set(1.0);;
        }
        if (k_7493.dw_.get() < 0.004) {
            k_7493.dw_.set(0.0);;
        }
        {  let t10 = (if (k_7493.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7493.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7493.nW_.set(t10); };
        if (k_7493.nW_.get() > 0.996) {
            k_7493.nW_.set(1.0);;
        }
        k_7493.uW_.set(((1.0 - k_7493.dw_.get()) - k_7493.nW_.get()));;
        k_7493.lx_.set(((((-0.7) * k_7493.dw_.get()) + (0.85 * k_7493.uW_.get())) - (0.85 * k_7493.nW_.get())));;
        k_7493.ly_.set(((((-0.72) * k_7493.dw_.get()) + (0.36 * k_7493.uW_.get())) - (0.35 * k_7493.nW_.get())));;
        {  let t11 = S_7494.d[68].get(); let t12 = (t11 + (k_7493.dt_.get() * ((0.03 + (w_7502.get(2) * 0.05)) + (w_7502.get(11) * 0.06)))); S_7494.d[68].set(t12);  };
        {  let t13 = S_7494.d[36].get(); let t14 = (t13 + (k_7493.dt_.get() * (0.006 + (S_7494.d[71].get() * 0.03)))); S_7494.d[36].set(t14);  };
        S_7494.d[35].set(self.g_DEN_6594.getf(on_7495));;
        self.f_go_1025(Sym(139), self.g_COV_6595.getf(on_7495), 0.075, (if ((on_7495 > 6.0) && (on_7495 < 10.0)) { 5.0 } else { 2.5 }), &S_7494, &k_7493);
        self.f_go_1025(Sym(140), self.g_FWS_6591.getf(on_7495), 0.09, (if (self.g_FWS_6591.getf(on_7495) > 0.2) { 4.5 } else { 3.0 }), &S_7494, &k_7493);
        self.f_go_1025(Sym(141), self.g_FLW_6592.getf(on_7495), 0.12, 3.5, &S_7494, &k_7493);
        self.f_go_1025(Sym(142), self.g_DEN_6594.getf(on_7495), 0.03, 3.0, &S_7494, &k_7493);
        self.f_go_1025(Sym(143), self.g_WIN_6593.getf(on_7495), 0.16, f64::NAN, &S_7494, &k_7493);
        self.f_go_1025(Sym(144), ((self.g_WIN_6593.getf(on_7495) * 1.7) + 0.12), 0.3, f64::NAN, &S_7494, &k_7493);
        self.f_go_1025(Sym(145), self.g_ICE_6596.getf(on_7495), 0.075, 5.0, &S_7494, &k_7493);
        S_7494.d[43].set(S_7494.d[42].get());;
        S_7494.d[34].set(((if ((S_7494.d[42].get() > (self.g_ICE_6596.getf(on_7495) + 0.05)) || (on_7495 == 8.0)) { 1 } else { 0 }) as f64));;
        v_7499 = ((0.72 + (0.4 * m::sin((t_7497 * 0.55)))) + (0.16 * m::sin(((t_7497 * 1.27) + 1.0))));;
        k_7493.gu_.set((S_7494.d[71].get() * v_7499));;
        {  let t15 = S_7494.d[72].get(); let t16 = (t15 + (k_7493.dt_.get() * (0.55 + (S_7494.d[71].get() * 1.5)))); S_7494.d[72].set(t16);  };
        S_7494.d[0].set(((0.18 * m::min(1.0, (S_7494.d[71].get() * 6.0))) + ((S_7494.d[71].get() * 1.6) * v_7499)));;
        S_7494.d[47].set((((S_7494.d[71].get() * S_7494.d[71].get()) * 2.6) * (0.7 + (0.4 * v_7499))));;
        S_7494.d[58].set(((1.6 * S_7494.d[26].get()) * S_7494.d[26].get()));;
        {  let t17 = S_7494.d[1].get(); let t18 = (t17 + (k_7493.dt_.get() * (1.0 + (S_7494.d[71].get() * 1.6)))); S_7494.d[1].set(t18);  };
        {  let t19 = S_7494.d[2].get(); let t20 = (t19 + (k_7493.dt_.get() * (3.4 + (S_7494.d[71].get() * 7.0)))); S_7494.d[2].set(t20);  };
        {  let t21 = S_7494.d[3].get(); let t22 = (t21 + (k_7493.dt_.get() * (0.1 + (S_7494.d[71].get() * 0.09)))); S_7494.d[3].set(t22);  };
        v_2_10158 = (1.15 + (0.45 * m::min(1.0, S_7494.d[71].get())));;
        self.f_ride_1008(&S_7494, Sym(146), (m::sin(((t_7497 * 0.4) + 0.7)) * v_2_10158), k_7493.dt_.get(), fresh_7496);
        self.f_ride_1008(&S_7494, Sym(147), ((m::sin(((t_7497 * 0.33) + 2.6)) * v_2_10158) * 1.25), k_7493.dt_.get(), fresh_7496);
        self.f_ride_1008(&S_7494, Sym(148), (m::sin(((t_7497 * 0.27) + 4.0)) * 1.6), k_7493.dt_.get(), fresh_7496);
    }

    fn f_boatstep_1026(&self, k_7508: &R<S12>, S_7509: &R<S8>, on_7510: f64, fresh_7511: bool) {
        let mut t_7512: f64 = f64::NAN;
        let mut B_7513: R<S20> = <R<S20>>::u();
        let mut g_7514: f64 = f64::NAN;
        let mut td_7515: f64 = f64::NAN;
        let mut lit_7516: bool = false;
        let mut need_7517: bool = false;
        let mut g_2_10159: i64 = 0;
        t_7512 = k_7508.t_.get();
        B_7513 = S_7509.B_.get();
        g_7514 = (m::max(0.0, m::sin((t_7512 * 0.9))) * m::max(0.0, m::sin(((t_7512 * 0.37) + 1.0))));
        B_7513.d[4].set((((118.6 + (1.1 * m::sin((t_7512 * 0.31)))) + (S_7509.d[71].get() * ((m::sin((S_7509.d[72].get() * 1.3)) * 1.5) - 0.8))) + (g_7514 * 1.2)));;
        self.f_ride_1008(&S_7509, Sym(149), (m::sin((t_7512 * 0.72)) * (1.1 + (S_7509.d[71].get() * 0.9))), k_7508.dt_.get(), fresh_7511);
        B_7513.d[5].set(S_7509.d[7].get());;
        S_7509.d[67].set(1.0);;
        g_2_10159 = (if tr(self.g_FURL_6598.getf(on_7510)) { 0 } else { 1 });;
        if fresh_7511 {
            S_7509.d[59].set((g_2_10159 as f64));;
        } else {
            if (S_7509.d[27].get() > (if (g_2_10159 != 0) { 4.0 } else { 1.5 })) {
                {  let t0 = self.f_clamp_2_0((S_7509.d[59].get() + self.f_clamp_2_1(((g_2_10159 as f64) - S_7509.d[59].get()), ((-k_7508.dt_.get()) * 0.13), (k_7508.dt_.get() * 0.11))), 0, 1); S_7509.d[59].set(t0); };
            }
        }
        td_7515 = S_7509.d[66].get();
        lit_7516 = ((td_7515 > 0.0) || (on_7510 == 11.0));
        need_7517 = (((((td_7515 > 0.0) || (on_7510 == 5.0)) || (on_7510 == 6.0)) || (on_7510 == 11.0)) || (on_7510 == 8.0));
        if fresh_7511 {
            S_7509.d[70].set(((if need_7517 { 1 } else { 0 }) as f64));;
            S_7509.d[50].set(((if lit_7516 { 1 } else { 0 }) as f64));;
            B_7513.d[2].set(((if (td_7515 > 0.0) { 1 } else { 0 }) as f64));;
        }
        {  let t1 = self.f_clamp_2_0((S_7509.d[50].get() + (k_7508.dt_.get() * (if lit_7516 { (if (S_7509.d[25].get() > 5.0) { 0.6 } else { 0.0 }) } else { (-0.4) }))), 0, 1); S_7509.d[50].set(t1); };
        {  let t2 = self.f_clamp_2_0((S_7509.d[70].get() + (k_7508.dt_.get() * (if need_7517 { (if (S_7509.d[25].get() > 2.0) { 0.5 } else { 0.0 }) } else { (-0.4) }))), 0, 1); S_7509.d[70].set(t2); };
        {  let t3 = self.f_clamp_2_0((B_7513.d[2].get() + (k_7508.dt_.get() * (if (td_7515 > 0.0) { (if (S_7509.d[25].get() > 4.0) { 0.5 } else { 0.0 }) } else { (-0.5) }))), 0, 1); B_7513.d[2].set(t3); };
        {  let t4 = S_7509.d[57].get(); let t5 = (t4 + (k_7508.dt_.get() * 5.0)); S_7509.d[57].set(t5);  };
        if (S_7509.d[57].get() > 118.0) {
            {  let t6 = S_7509.d[57].get(); let t7 = (t6 - 104.0); S_7509.d[57].set(t7);  };
        }
    }

    fn f_tints_1010(&self, k_7398: &R<S12>, w_7399: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7400: i64 = 0;
        let mut j_7401: i64 = 0;
        let mut n_7402: i64 = 0;
        let mut q_7403: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7404: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        Q_7404 = Arr::<Arr<f64>>::of(vec![]);
        j_7401 = 0;;
        'l1: while (j_7401 < 19) {
            q_7403 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 0.0; q_7403.set(2, t2); t2 }; q_7403.set(1, t1); t1 }; q_7403.set(0, t0); };
            i_7400 = 0;;
            'l2: while (i_7400 < 12) {
                if (w_7399.get(i_7400) > 0.002) {
                    n_7402 = 0;;
                    'l3: while (n_7402 < 3) {
                        { let t3 = n_7402; let t4 = q_7403.get(t3); let t5 = (t4 + (w_7399.get(i_7400) * (((vg(&self.g_PD_6464.at(i_7400).at(j_7401), n_7402) * k_7398.dw_.get()) + (vg(&self.g_PU_6465.at(i_7400).at(j_7401), n_7402) * k_7398.uW_.get())) + (vg(&self.g_PN_6466.at(i_7400).at(j_7401), n_7402) * k_7398.nW_.get())))); q_7403.set(t3, t5);  };
                        n_7402 = n_7402 + 1;
                    }
                }
                i_7400 = i_7400 + 1;
            }
            Q_7404.set(j_7401, q_7403.clone());;
            j_7401 = j_7401 + 1;
        }
        return Q_7404.clone();
    }

    fn f_mix_615(&self, a_4137: &Arr<f64>, b_4138: &Arr<f64>, t_4139: f64) -> Arr<f64> {
        let mut a_4137 = a_4137.clone();
        let mut b_4138 = b_4138.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4137.get(0) + ((b_4138.get(0) - a_4137.get(0)) * t_4139)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4137.get(1) + ((b_4138.get(1) - a_4137.get(1)) * t_4139)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4137.get(2) + ((b_4138.get(2) - a_4137.get(2)) * t_4139)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4197: &R<S12>, d_4198: &Arr<f64>, u_4199: &Arr<f64>, n_4200: &Arr<f64>) -> Arr<f64> {
        return (if (k_4197.el_.get() >= 0.12) { self.f_mix_615(&u_4199, &d_4198, self.f_clamp_2_0(((k_4197.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4200, &u_4199, self.f_clamp_2_0(((k_4197.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_ramp24_955(&self, st_6738: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        let mut o_6739: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6740: i64 = 0;
        let mut t_6741: f64 = f64::NAN;
        let mut j_6742: i64 = 0;
        o_6739 = Arr::<Arr<f64>>::of(vec![]);
        i_6740 = 0;;
        'l1: while (i_6740 < 24) {
            t_6741 = (((i_6740 as f64) / 23.0) * ((st_6738.len() - 1) as f64));
            j_6742 = (st_6738.len() - 2).min(i64f(m::floor(t_6741)));
            let _ = o_6739.clone().push(self.f_mix_615(&st_6738.get(j_6742), &st_6738.get((j_6742 + 1)), (t_6741 - (j_6742 as f64))));
            i_6740 = i_6740 + 1;
        }
        return o_6739.clone();
    }

    fn f_hues_1027(&self, k_7518: &R<S12>, S_7519: &R<S8>, w_7520: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_7521: i64 = 0;
        let mut v_7522: f64 = f64::NAN;
        let mut Q_7523: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        Q_7523 = {  let t0 = self.f_tints_1010(&k_7518, &w_7520); k_7518.Qq_.set(t0.clone()); t0 };
        {  let t1 = {  let t2 = {  let t3 = {  let t4 = {  let t5 = {  let t6 = 0.0; S_7519.d[28].set(t6); t6 }; k_7518.sh_.set(t5); t5 }; S_7519.d[54].set(t4); t4 }; S_7519.d[64].set(t3); t3 }; k_7518.k2_.set(t2); t2 }; k_7518.k1_.set(t1); };
        i_7521 = 0;;
        'l1: while (i_7521 < 12) {
            {  let t7 = k_7518.k1_.get(); let t8 = (t7 + ((w_7520.get(i_7521) * self.g_SUN9_6586.get(i_7521)) * k_7518.uW_.get())); k_7518.k1_.set(t8);  };
            {  let t9 = k_7518.k2_.get(); let t10 = (t9 + ((w_7520.get(i_7521) * self.g_MOO9_6587.get(i_7521)) * k_7518.nW_.get())); k_7518.k2_.set(t10);  };
            {  let t11 = S_7519.d[64].get(); let t12 = (t11 + (w_7520.get(i_7521) * self.g_SUNV_6588.get(i_7521))); S_7519.d[64].set(t12);  };
            {  let t13 = S_7519.d[54].get(); let t14 = (t13 + (w_7520.get(i_7521) * self.g_MOOV_6589.get(i_7521))); S_7519.d[54].set(t14);  };
            {  let t15 = k_7518.sh_.get(); let t16 = (t15 + (((w_7520.get(i_7521) * self.g_SHD_6590.get(i_7521)) * 0.5) * k_7518.dw_.get())); k_7518.sh_.set(t16);  };
            {  let t17 = S_7519.d[28].get(); let t18 = (t17 + (w_7520.get(i_7521) * self.g_DCV_6471.get(i_7521))); S_7519.d[28].set(t18);  };
            i_7521 = i_7521 + 1;
        }
        {  let t19 = self.f_mix_615(&Arr::of(vec![255.0, 208.0, 112.0]), &Q_7523.get(6), 0.35); k_7518.gold_.set(t19); };
        {  let t20 = self.f_mix_615(&self.f_mix_615(&Q_7523.get(12), &Q_7523.get(3), 0.4), &Arr::of(vec![28.0, 32.0, 56.0]), 0.12); k_7518.A1_.set(t20); };
        {  let t21 = self.f_mix_615(&self.f_mix_615(&Q_7523.get(11), &Q_7523.get(5), 0.4), &Arr::of(vec![76.0, 100.0, 176.0]), 0.35); k_7518.A2_.set(t21); };
        k_7518.b1_.set(1.04);;
        k_7518.b2_.set((((0.84 + (0.1 * w_7520.get(9))) + (0.16 * w_7520.get(10))) + (0.1 * w_7520.get(11))));;
        k_7518.wl_.set(0.0);;
        k_7518.tc_.set(<NMap<Arr<f64>>>::of());;
        {  let t22 = self.f_T3_624(&k_7518, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7518.wt_.set(t22); };
        {  let t23 = self.f_mix_615(&self.f_T3_624(&k_7518, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 232.0, 224.0]), &Arr::of(vec![212.0, 228.0, 255.0])), &(if (w_7520.get(9) > 0.01) { Q_7523.get(13) } else { Q_7523.get(5) }), 0.2); k_7518.sc_.set(t23); };
        k_7518.Q_.set(Arr::<R<S13>>::of(vec![]));;
        {  let t24 = self.f_ramp24_955(&Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_7523.get(12), &Arr::of(vec![24.0, 32.0, 72.0]), 0.28), Q_7523.get(12), self.f_mix_615(&Q_7523.get(12), &Q_7523.get(11), 0.6), Q_7523.get(11), Q_7523.get(10), self.f_mix_615(&Q_7523.get(10), &k_7518.wt_.get(), 0.3)])); k_7518.RK_.set(t24); };
        v_7522 = (0.62 + (0.38 * self.f_clamp_2_0((((((w_7520.get(0) + w_7520.get(1)) + w_7520.get(2)) + w_7520.get(7)) + w_7520.get(10)) + (w_7520.get(9) * 0.5)), 0, 1)));;
        k_7518.kf_.set((v_7522 * ((((-0.3) * k_7518.dw_.get()) + ((0.32 * m::min(1.0, (k_7518.k1_.get() * 1.3))) - (0.1 * (k_7518.uW_.get() - k_7518.k1_.get())))) - (0.3 * k_7518.nW_.get()))));;
        k_7518.kd_.set(((((-0.2) * k_7518.dw_.get()) + (0.14 * k_7518.k1_.get())) - (0.14 * k_7518.nW_.get())));;
        k_7518.kbs_.set((((0.6 * k_7518.dw_.get()) + (0.5 * k_7518.uW_.get())) + (0.6 * k_7518.nW_.get())));;
        return Q_7523.clone();
    }

    fn f_cinit_949(&self) -> R<S23> {
        return R::new(S23 { h_: JC::new(Ta::<f32>::new(8192.0)), d_: JC::new(Ta::<f32>::new(8192.0)), v_: JC::new(Ta::<f32>::new(8192.0)), a_: JC::new(Ta::<f32>::new(8192.0)), L_: JC::new(<Ta<f32>>::u()), p_: JC::new(<Arr<f64>>::u()), cv_: Cell::new(f64::NAN), rg_: Cell::new(f64::NAN), up_: Cell::new(f64::NAN), dx_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN) });
    }

    fn f_cset_950(&self, S_6693: &R<S8>, k_6694: &R<S12>, J_6695: &R<S23>) {
        let mut i_6696: i64 = 0;
        let mut n_6697: i64 = 0;
        let mut dx_6698: f64 = f64::NAN;
        let mut i_2_9755: i64 = 0;
        let mut i_4_9757: i64 = 0;
        J_6695.L_.set(Ta::<f32>::new(48.0));;
        J_6695.p_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
        {  let t0 = {  let t1 = 0.0; J_6695.rg_.set(t1); t1 }; J_6695.cv_.set(t0); };
        n_6697 = 0;;
        'l1: while (n_6697 < 12) {
            if (S_6693.w_.r().get(n_6697) > 0.002) {
                {  let t2 = J_6695.cv_.get(); let t3 = (t2 + (self.g_DCV_6471.get(n_6697) * S_6693.w_.r().get(n_6697))); J_6695.cv_.set(t3);  };
                {  let t4 = J_6695.rg_.get(); let t5 = (t4 + (self.g_DRG_6472.get(n_6697) * S_6693.w_.r().get(n_6697))); J_6695.rg_.set(t5);  };
                i_6696 = 0;;
                'l2: while (i_6696 < 48) {
                    { let t6 = J_6695.L_.get(); let t7 = i_6696; let t8 = t6.get(t7); let t9 = (t8 + (self.g_LB0_6469.at(n_6697).get(i_6696) * S_6693.w_.r().get(n_6697))); t6.set(t7, t9);  };
                    i_6696 = i_6696 + 1;
                }
                i_2_9755 = 0;;
                'l3: while (i_2_9755 < 6) {
                    { let t10 = J_6695.p_.get(); let t11 = i_2_9755; let t12 = t10.get(t11); let t13 = (t12 + (vg(&self.g_CP_6470.at(n_6697), i_2_9755) * S_6693.w_.r().get(n_6697))); t10.set(t11, t13);  };
                    i_2_9755 = i_2_9755 + 1;
                }
            }
            n_6697 = n_6697 + 1;
        }
        dx_6698 = (((S_6693.w_.r().get(1) * m::sin((k_6694.t_.get() * 0.05))) * 7.0) - ((S_6693.w_.r().get(2) * m::sin((k_6694.t_.get() * 0.08))) * 11.0));;
        i_4_9757 = 0;;
        'l4: while (i_4_9757 < 48) {
            { let t14 = J_6695.L_.get(); let t15 = i_4_9757; let t16 = t14.get(t15); let t17 = (t16 + ((dx_6698 * (if (i_4_9757 < 16) { 1.0 } else { 0.6 })) + (m::sin(((k_6694.t_.get() * 0.11) + (i_4_9757 as f64))) * 0.7))); t14.set(t15, t17);  };
            { let t18 = J_6695.L_.get(); let t19 = (i_4_9757 + 1); let t20 = t18.get(t19); let t21 = (t20 + (m::sin(((k_6694.t_.get() * 0.16) + ((i_4_9757 as f64) * 1.7))) * 0.6)); t18.set(t19, t21);  };
            i_4_9757 = (i_4_9757 + 4);;
        }
        J_6695.up_.set(S_6693.d[68].get());;
        J_6695.dx_.set(S_6693.d[36].get());;
        J_6695.lx_.set(k_6694.lx_.get());;
        J_6695.ly_.set(k_6694.ly_.get());;
    }

    fn f_crow_945(&self, J_6621: &R<S23>, y_6622: f64) {
        let mut L_6623: Ta<f32> = <Ta<f32>>::u();
        let mut p_6624: Arr<f64> = <Arr<f64>>::u();
        let mut A_6625: f64 = f64::NAN;
        let mut sx_6626: f64 = f64::NAN;
        let mut x_6627: i64 = 0;
        let mut i_6628: i64 = 0;
        let mut o_6629: f64 = f64::NAN;
        let mut up_6630: f64 = f64::NAN;
        let mut H0_6631: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6632: Ta<f32> = <Ta<f32>>::u();
        let mut yy_6633: f64 = f64::NAN;
        let mut u_6634: f64 = f64::NAN;
        let mut wa_6635: f64 = f64::NAN;
        let mut wb_6636: f64 = f64::NAN;
        let mut wc_6637: f64 = f64::NAN;
        let mut X_6638: f64 = f64::NAN;
        let mut Y_6639: f64 = f64::NAN;
        let mut d_6640: f64 = f64::NAN;
        let mut s_6641: f64 = f64::NAN;
        let mut a_6642: f64 = f64::NAN;
        let mut b_6643: f64 = f64::NAN;
        let mut q_6644: f64 = f64::NAN;
        let mut b1_6645: f64 = f64::NAN;
        let mut b2_6646: f64 = f64::NAN;
        let mut q_2_9739: f64 = f64::NAN;
        let mut b1_2_9741: f64 = f64::NAN;
        let mut b2_2_9743: f64 = f64::NAN;
        L_6623 = J_6621.L_.get();
        p_6624 = J_6621.p_.get();
        A_6625 = p_6624.get(0);
        sx_6626 = (1.0 / p_6624.get(1));
        o_6629 = (y_6622 * 128.0);
        up_6630 = J_6621.up_.get();
        H0_6631 = J_6621.h_.get();
        D0_6632 = J_6621.d_.get();
        x_6627 = 0;;
        'l1: while (x_6627 < 128) {
            yy_6633 = (y_6622 - (((x_6627 - 50) as f64) * p_6624.get(5)));
            u_6634 = (((x_6627 as f64) * sx_6626) + (up_6630 * 2.0));
            wa_6635 = (self.f_n2_944_0(((u_6634 * 0.15) + 3.0), ((yy_6633 * 0.17) + (up_6630 * 0.5))) - 0.5);
            wb_6636 = (self.f_n2_944_0(((u_6634 * 0.15) + 44.0), (((yy_6633 * 0.17) + 9.0) + (up_6630 * 0.5))) - 0.5);
            wc_6637 = (self.f_n2_944_0(((u_6634 * 0.42) + 11.0), ((yy_6633 * 0.46) + up_6630)) - 0.5);
            X_6638 = ((x_6627 as f64) + ((((wa_6635 * 5.8) + (wc_6637 * 2.2)) * A_6625) * (if (p_6624.get(1) > 2.0) { 2.4 } else { 1.0 })));
            Y_6639 = (yy_6633 + (((wb_6636 * 4.0) + (wc_6637 * 1.6)) * (0.3 + (0.7 * A_6625))));
            d_6640 = -9.0;
            s_6641 = 0.0;
            i_6628 = 0;;
            'l2: while (i_6628 < 48) {
                'c2: {
                    a_6642 = ((X_6638 - L_6623.get(i_6628)) / L_6623.get((i_6628 + 2)));
                    b_6643 = ((Y_6639 - L_6623.get((i_6628 + 1))) / L_6623.get((i_6628 + 3)));
                    q_6644 = ((a_6642 * a_6642) + (b_6643 * b_6643));
                    if (q_6644 > 2.2) {
                        break 'c2;
                    }
                    q_2_9739 = ((1.0 - m::sqrt(q_6644)) * m::min(L_6623.get((i_6628 + 2)), (L_6623.get((i_6628 + 3)) * 1.3)));;
                    if (q_2_9739 > d_6640) {
                        s_6641 = d_6640;;
                        d_6640 = q_2_9739;;
                    } else {
                        if (q_2_9739 > s_6641) {
                            s_6641 = q_2_9739;;
                        }
                    }
                }
                i_6628 = (i_6628 + 4);;
            }
            if ((s_6641 > 0.0) && (d_6640 > 0.0)) {
                d_6640 = (d_6640 + (m::min(d_6640, s_6641) * 0.3));;
            }
            if (y_6622 > p_6624.get(4)) {
                d_6640 = (d_6640 - ((y_6622 - p_6624.get(4)) * 1.4));;
            }
            b1_6645 = (self.f_n2_944_0((((u_6634 * 0.17) + 21.0) + (wc_6637 * 0.5)), ((yy_6633 * 0.2) + (up_6630 * 0.8))) - 0.5);
            b2_6646 = (self.f_n2_944_0(((u_6634 * 0.4) + 2.0), ((yy_6633 * 0.44) + (up_6630 * 1.2))) - 0.5);
            b1_2_9741 = m::sqrt((((b1_6645 * b1_6645) * 4.0) + 0.02));;
            b2_2_9743 = m::sqrt((((b2_6646 * b2_6646) * 4.0) + 0.03));;
            D0_6632.setf((o_6629 + (x_6627 as f64)), (d_6640 + ((((b1_2_9741 * 1.5) + (b2_2_9743 * 1.4)) - 1.0) * A_6625)));;
            H0_6631.setf((o_6629 + (x_6627 as f64)), ((m::sqrt((m::max(0.0, d_6640) * 14.0)) + ((b1_2_9741 * 4.4) * A_6625)) + ((b2_2_9743 * 1.7) * A_6625)));;
            x_6627 = x_6627 + 1;
        }
    }

    fn f_drow_947(&self, J_6650: &R<S23>, y_6651: f64) {
        let mut q_6652: [f64; 3] = <[f64; 3]>::u();
        let mut s_6653: f64 = f64::NAN;
        let mut z_6654: f64 = f64::NAN;
        let mut v_6655: f64 = f64::NAN;
        let mut o_6656: f64 = f64::NAN;
        let mut x_6657: i64 = 0;
        let mut H0_6658: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6659: Ta<f32> = <Ta<f32>>::u();
        let mut up_6660: f64 = f64::NAN;
        let mut dx_6661: f64 = f64::NAN;
        let mut th_6662: f64 = f64::NAN;
        let mut rg_6663: f64 = f64::NAN;
        let mut u_6664: f64 = f64::NAN;
        let mut a_6665: f64 = f64::NAN;
        let mut h_6666: f64 = f64::NAN;
        q_6652 = self.g_DL_6476.getf(y_6651);
        s_6653 = (q_6652[0] * 0.062);
        z_6654 = q_6652[1];
        v_6655 = q_6652[2];
        o_6656 = (y_6651 * 128.0);
        H0_6658 = J_6650.h_.get();
        D0_6659 = J_6650.d_.get();
        up_6660 = (J_6650.up_.get() * 1.4);
        dx_6661 = J_6650.dx_.get();
        th_6662 = (0.8 - (J_6650.cv_.get() * 0.66));
        rg_6663 = J_6650.rg_.get();
        x_6657 = 0;;
        'l1: while (x_6657 < 128) {
            u_6664 = ((((x_6657 - 60) as f64) * s_6653) + dx_6661);
            a_6665 = (self.f_n2_944_0(((u_6664 * 0.7) + 9.0), ((z_6654 * 0.6) + up_6660)) - 0.5);
            h_6666 = (((self.f_n2_944_0((u_6664 + (a_6665 * 1.6)), (((z_6654 * 1.2) + (a_6665 * 1.2)) + up_6660)) * 0.62) + (self.f_n2_944_0((((u_6664 * 2.3) + 4.0) + a_6665), ((z_6654 * 2.5) + (up_6660 * 1.3))) * 0.26)) + (self.f_n2_944_0(((u_6664 * 5.2) + 13.0), ((z_6654 * 4.4) - up_6660)) * 0.12));
            D0_6659.setf((o_6656 + (x_6657 as f64)), ((h_6666 - th_6662) * 9.0));;
            H0_6658.setf((o_6656 + (x_6657 as f64)), (((h_6666 * 26.0) * (0.35 + v_6655)) * rg_6663));;
            x_6657 = x_6657 + 1;
        }
    }

    fn f_frow_951_0(&self, J_6699: &R<S23>, y_6700: i64) {
        if (y_6700 < 33) {
            self.f_crow_945(&J_6699, (y_6700 as f64));
        } else {
            self.f_drow_947(&J_6699, (y_6700 as f64));
        }
    }

    fn f_clamp_2_2(&self, v_319: f64, a_320: i64, b_321: f64) -> f64 {
        return (if (v_319 < (a_320 as f64)) { (a_320 as f64) } else { (if (v_319 > b_321) { b_321 } else { v_319 }) });
    }

    fn f_ctone_948(&self, J_6667: &R<S23>, y_6668: f64) {
        let mut o_6669: f64 = f64::NAN;
        let mut x_6670: i64 = 0;
        let mut H0_6671: Ta<f32> = <Ta<f32>>::u();
        let mut D0_6672: Ta<f32> = <Ta<f32>>::u();
        let mut p_6673: Arr<f64> = <Arr<f64>>::u();
        let mut V_6674: Ta<f32> = <Ta<f32>>::u();
        let mut M_6675: Ta<f32> = <Ta<f32>>::u();
        let mut lx_6676: f64 = f64::NAN;
        let mut ly_6677: f64 = f64::NAN;
        let mut dk_6678: bool = false;
        let mut e_6679: i64 = 0;
        let mut b_6680: i64 = 0;
        let mut u_6681: f64 = f64::NAN;
        let mut dn_6682: f64 = f64::NAN;
        let mut bs_6683: f64 = f64::NAN;
        let mut v_6684: f64 = f64::NAN;
        let mut h0_6685: f64 = f64::NAN;
        let mut fe_6686: f64 = f64::NAN;
        let mut j_6687: f64 = f64::NAN;
        let mut l_6688: i64 = 0;
        let mut r_6689: i64 = 0;
        let mut gx_6690: f64 = f64::NAN;
        let mut gy_6691: f64 = f64::NAN;
        let mut t_6692: f64 = f64::NAN;
        let mut t_2_9753: f64 = f64::NAN;
        o_6669 = (y_6668 * 128.0);
        H0_6671 = J_6667.h_.get();
        D0_6672 = J_6667.d_.get();
        p_6673 = J_6667.p_.get();
        V_6674 = J_6667.v_.get();
        M_6675 = J_6667.a_.get();
        lx_6676 = J_6667.lx_.get();
        ly_6677 = J_6667.ly_.get();
        dk_6678 = (y_6668 >= 33.0);
        e_6679 = (if dk_6678 { (64 - 1) } else { (33 - 1) });
        b_6680 = (if dk_6678 { 33 } else { 0 });
        u_6681 = (if ((y_6668 - (b_6680 as f64)) > 1.0) { ((128 * 2) as f64) } else { ((y_6668 - (b_6680 as f64)) * 128.0) });
        dn_6682 = (if (((e_6679 as f64) - y_6668) > 1.0) { ((128 * 2) as f64) } else { (((e_6679 as f64) - y_6668) * 128.0) });
        bs_6683 = m::min(30.0, p_6673.get(4));
        v_6684 = self.g_DL_6476.atf(y_6668)[2];
        h0_6685 = ((26.0 * (0.35 + v_6684)) * J_6667.rg_.get());
        fe_6686 = (if dk_6678 { self.f_clamp_2_0((((y_6668 - 33.0) + 1.0) / 3.0), 0, 1) } else { 1.0 });
        x_6670 = 0;;
        'l1: while (x_6670 < 128) {
            j_6687 = (o_6669 + (x_6670 as f64));
            l_6688 = (if (x_6670 > 1) { 2 } else { x_6670 });
            r_6689 = (if (x_6670 < (128 - 2)) { 2 } else { ((128 - 1) - x_6670) });
            gx_6690 = ((H0_6671.getf((j_6687 + (r_6689 as f64))) - H0_6671.getf((j_6687 - (l_6688 as f64)))) * 0.15);
            gy_6691 = ((H0_6671.getf((j_6687 + dn_6682)) - H0_6671.getf((j_6687 - u_6681))) * 0.15);
            t_6692 = ((gx_6690 * (-lx_6676)) + (gy_6691 * (-ly_6677)));
            t_2_9753 = (t_6692 / m::sqrt(((1.0 + (gx_6690 * gx_6690)) + (gy_6691 * gy_6691))));;
            if dk_6678 {
                { let t0 = j_6687; let t1 = self.f_clamp_2_2((((0.5 + (t_2_9753 * 0.5)) + (((H0_6671.getf(j_6687) / h0_6685) - 0.5) * (0.45 + (0.4 * J_6667.rg_.get())))) + ((0.4 - v_6684) * 0.14)), 0, 0.999); V_6674.setf(t0, t1); };
                { let t2 = j_6687; let t3 = (self.f_clamp_2_2(((D0_6672.getf(j_6687) * 0.6) + 0.2), 0, 0.97) * fe_6686); M_6675.setf(t2, t3); };
            } else {
                { let t4 = j_6687; let t5 = self.f_clamp_2_2((((0.58 + (t_2_9753 * 0.64)) + (((0.5 - (y_6668 / bs_6683)) * p_6673.get(3)) * 0.62)) + ((((x_6670 - 60) as f64) * lx_6676) * 0.004)), 0, 0.999); V_6674.setf(t4, t5); };
                { let t6 = j_6687; let t7 = self.f_clamp_2_0(((D0_6672.getf(j_6687) * p_6673.get(2)) + 0.35), 0, 1); M_6675.setf(t6, t7); };
            }
            x_6670 = x_6670 + 1;
        }
    }

    fn f_frow_951_1(&self, J_6699: &R<S23>, y_6700: f64) {
        if (y_6700 < 33.0) {
            self.f_crow_945(&J_6699, y_6700);
        } else {
            self.f_drow_947(&J_6699, y_6700);
        }
    }

    fn f_cfield_952(&self, S_6701: &R<S8>, k_6702: &R<S12>) {
        let mut y_6703: i64 = 0;
        let mut m_6704: f64 = f64::NAN;
        let mut a_6705: R<S23> = <R<S23>>::u();
        let mut y_2_9758: i64 = 0;
        m_6704 = (if (S_6701.d[27].get() < 9.0) { 7.0 } else { (if (S_6701.d[27].get() < 22.0) { 5.6 } else { 3.6 }) });
        if !S_6701.fA_.get().some() {
            {  let t0 = self.f_cinit_949(); S_6701.fA_.set(t0); };
            {  let t1 = self.f_cinit_949(); S_6701.fB_.set(t1); };
            {  let t2 = self.f_cinit_949(); S_6701.fN_.set(t2); };
            (Arr::<R<S23>>::of(vec![S_6701.fA_.get(), S_6701.fB_.get()])).for_each(|b0_: R<S23>, b1_: i64| { let mut J_6706: R<S23> = b0_; let mut i_6707: i64 = b1_;         if (i_6707 != 0) {
            {  let t3 = S_6701.d[68].get(); let t4 = (t3 + 0.03); S_6701.d[68].set(t4);  };
        }
        self.f_cset_950(&S_6701, &k_6702, &J_6706);
        y_6703 = 0;;
        'l1: while (y_6703 < 64) {
            self.f_frow_951_0(&J_6706, y_6703);
            y_6703 = y_6703 + 1;
        }
        y_2_9758 = 0;;
        'l2: while (y_2_9758 < 64) {
            self.f_ctone_948(&J_6706, (y_2_9758 as f64));
            y_2_9758 = y_2_9758 + 1;
        }
 });
            self.f_cset_950(&S_6701, &k_6702, &S_6701.fN_.get());
            S_6701.d[29].set(0.0);;
            S_6701.d[30].set(0.0);;
        }
        {  let t5 = S_6701.d[30].get(); let t6 = (t5 + m_6704); S_6701.d[30].set(t6);  };
        'l3: while ((S_6701.d[29].get() < S_6701.d[30].get()) && (S_6701.d[29].get() < ((64 + 2) as f64))) {
            if (S_6701.d[29].get() < 64.0) {
                self.f_frow_951_1(&S_6701.fN_.get(), S_6701.d[29].get());
            }
            if (S_6701.d[29].get() > 1.0) {
                self.f_ctone_948(&S_6701.fN_.get(), (S_6701.d[29].get() - 2.0));
            }
            {  let t7 = S_6701.d[29].get(); let n_ = t7 + 1.0; S_6701.d[29].set(n_);  };
        }
        if (S_6701.d[30].get() >= ((64 + 4) as f64)) {
            a_6705 = S_6701.fA_.get();
            S_6701.fA_.set(S_6701.fB_.get());;
            S_6701.fB_.set(S_6701.fN_.get());;
            S_6701.fN_.set(a_6705.clone());;
            S_6701.d[29].set(0.0);;
            S_6701.d[30].set(0.0);;
            self.f_cset_950(&S_6701, &k_6702, &S_6701.fN_.get());
        }
    }

    fn f_idn_589(&self, s_3734: Sym) -> f64 {
        let mut i_3735: i64 = 0;
        let mut h_3736: f64 = f64::NAN;
        h_3736 = 7.0;
        i_3735 = 0;;
        'l1: while (i_3735 < self.st.len(s_3734)) {
            h_3736 = (((h_3736 * 31.0) + self.st.code_at(s_3734, (i_3735 as f64))) % 9973.0);;
            i_3735 = i_3735 + 1;
        }
        return h_3736;
    }

    fn f_make_595(&self, c_3778: &R<S26>) -> R<S24> {
        let mut f_3779: R<S24> = <R<S24>>::u();
        f_3779 = R::new(S24 { m_: JC::new(<R<S27>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3778.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3778.tint_.get().is_nan()) { 0.45 } else { c_3778.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3778.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3778.rain_.get().is_nan()) { 1.0 } else { c_3778.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3778.ground_.get(); if tr(t7) { t7 } else { c_3778.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3778.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3778.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3778.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3778.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3778.haze_.get().is_nan()) { 0.2 } else { c_3778.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3778.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3778.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3778.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3778.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3778.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3778.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3778.flash_.get().is_nan()) { 1.0 } else { c_3778.flash_.get() })), top_: Cell::new((if (c_3778.top_.get().is_nan()) { 1.0 } else { c_3778.top_.get() })), pt_: Cell::new(0.0) });
        f_3779.sy_.set(((f_3779.base_.get() - f_3779.top_.get()) / 29.0));;
        f_3779.sa_.set(m::min((f_3779.sy_.get() * 1.08), 1.0));;
        if !f_3779.free_.get().some() {
            f_3779.free_.set([f_3779.x0_.get(), f_3779.x1_.get()]);;
        }
        f_3779.sx_.set((if (c_3778.size_.get() == Sym(151)) { 1.0 } else { (if (c_3778.size_.get() == Sym(152)) { 0.66 } else { (if (c_3778.size_.get() == Sym(153)) { 0.42 } else { ((c_3778.size_.get().some() || tr(m::min(1.0, (f_3779.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3779.sx_.set(m::max(f_3779.sx_.get(), (((f_3779.x1_.get() - f_3779.x0_.get()) + 12.0) / 148.0)));;
        return f_3779.clone();
    }

    fn f_cl_590_0(&self, v_3737: f64, a_3738: i64, b_3739: i64) -> f64 {
        return (if (v_3737 < (a_3738 as f64)) { (a_3738 as f64) } else { (if (v_3737 > (b_3739 as f64)) { (b_3739 as f64) } else { v_3737 }) });
    }

    fn f_hs_588_0(&self, a_3731: f64, b_3732: i64) -> f64 {
        let mut n_3733: f64 = f64::NAN;
        n_3733 = (m::sin((((a_3731 * 127.1) + ((b_3732 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3733 - (i64f(m::floor(n_3733)) as f64));
    }

    fn f_deal_597(&self, b_3792: i64, K_3784: i64, id_3780: f64) -> Arr<f64> {
        let mut i_3793: i64 = 0;
        let mut j_3794: i64 = 0;
        let mut v_3795: f64 = f64::NAN;
        let mut o_3796: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8778: i64 = 0;
        o_3796 = Arr::<f64>::of(vec![]);
        i_3793 = 0;;
        'l1: while (i_3793 < K_3784) {
            let _ = o_3796.push((i_3793 as f64));
            i_3793 = i_3793 + 1;
        }
        i_2_8778 = (K_3784 - 1);;
        'l2: while (i_2_8778 > 0) {
            j_3794 = i64f(m::floor((self.f_hs_588_0((id_3780 + ((b_3792 * 17) as f64)), i_2_8778) * ((i_2_8778 + 1) as f64))));;
            v_3795 = o_3796.get(i_2_8778);;
            o_3796.set(i_2_8778, o_3796.get(j_3794));;
            o_3796.set(j_3794, v_3795);;
            i_2_8778 = i_2_8778 - 1;
        }
        return o_3796.clone();
    }

    fn f_hs_588_1(&self, a_3731: f64, b_3732: f64) -> f64 {
        let mut n_3733: f64 = f64::NAN;
        n_3733 = (m::sin((((a_3731 * 127.1) + (b_3732 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3733 - (i64f(m::floor(n_3733)) as f64));
    }

    fn f_pick_596(&self, id_3780: f64, n_3781: f64, only_3782: Sym) -> f64 {
        let mut L_3783: Sym = Sym(0);
        let mut K_3784: i64 = 0;
        let mut b_3785: i64 = 0;
        let mut i_3786: i64 = 0;
        let mut o_3787: Arr<f64> = <Arr<f64>>::u();
        let mut p_3788: f64 = f64::NAN;
        let mut v_3789: Sym = Sym(0);
        let mut V_3790: Arr<f64> = <Arr<f64>>::u();
        L_3783 = { let t0 = only_3782; if t0.some() { t0 } else { Sym(154) } };
        K_3784 = self.st.len(L_3783);
        b_3785 = i64f(m::floor((n_3781 / (K_3784 as f64))));
        V_3790 = Arr::<f64>::of(vec![]);
        o_3787 = (if (K_3784 == 2) { Arr::<f64>::of(vec![(id_3780 % 2.0), (1.0 - (id_3780 % 2.0))]) } else { self.f_deal_597(b_3785, K_3784, id_3780) });;
        if ((K_3784 > 2) && (b_3785 > 0)) {
            p_3788 = (self.f_deal_597((b_3785 - 1), K_3784, id_3780)).get((K_3784 - 1));;
            if same(o_3787.get(0), p_3788) {
                o_3787.set(0, o_3787.get(1));;
                o_3787.set(1, p_3788);;
            }
        }
        v_3789 = self.st.char_at(L_3783, o_3787.getf((n_3781 - ((b_3785 * K_3784) as f64))));;
        i_3786 = 0;;
        'l1: while (i_3786 < 11) {
            if (self.st.char_at(self.g_DATA_3698.at(i_3786).n_.get(), 0.0) == v_3789) {
                let _ = V_3790.push((i_3786 as f64));
            }
            i_3786 = i_3786 + 1;
        }
        return V_3790.clone().getf((((b_3785 + i64f(m::floor((self.f_hs_588_1(id_3780, self.st.code_at(v_3789, 0.0)) * (V_3790.len() as f64))))) as f64) % (V_3790.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3737: f64, a_3738: f64, b_3739: i64) -> f64 {
        return (if (v_3737 < a_3738) { a_3738 } else { (if (v_3737 > (b_3739 as f64)) { (b_3739 as f64) } else { v_3737 }) });
    }

    fn f_nz_591(&self, x_3740: f64, y_3741: f64) -> f64 {
        let l_g_NZ_3704 = self.g_NZ_3704.sl();
        let mut i_3742: i64 = 0;
        let mut j_3743: i64 = 0;
        let mut f_3744: f64 = f64::NAN;
        let mut g_3745: f64 = f64::NAN;
        let mut a_3746: i64 = 0;
        let mut b_3747: i64 = 0;
        let mut j_2_8762: i64 = 0;
        let mut f_2_8763: f64 = f64::NAN;
        let mut g_2_8764: f64 = f64::NAN;
        i_3742 = i64f(m::floor(x_3740));
        j_3743 = i64f(m::floor(y_3741));
        f_3744 = (x_3740 - (i_3742 as f64));
        g_3745 = (y_3741 - (j_3743 as f64));
        f_2_8763 = ((f_3744 * f_3744) * (3.0 - (2.0 * f_3744)));;
        g_2_8764 = ((g_3745 * g_3745) * (3.0 - (2.0 * g_3745)));;
        a_3746 = i32i(i32i((i32i(j_3743) & i32i(63))) << (6 & 31));;
        b_3747 = i32i(i32i((i32i((j_3743 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8762 = (i32i((i_3742 + 1)) & i32i(63));;
        i_3742 = (i32i(i_3742) & i32i(63));;
        return ((((l_g_NZ_3704.get((a_3746 + i_3742)) * (1.0 - f_2_8763)) + (l_g_NZ_3704.get((a_3746 + j_2_8762)) * f_2_8763)) * (1.0 - g_2_8764)) + (((l_g_NZ_3704.get((b_3747 + i_3742)) * (1.0 - f_2_8763)) + (l_g_NZ_3704.get((b_3747 + j_2_8762)) * f_2_8763)) * g_2_8764));
    }

    fn f_cl_590_2(&self, v_3737: f64, a_3738: i64, b_3739: f64) -> f64 {
        return (if (v_3737 < (a_3738 as f64)) { (a_3738 as f64) } else { (if (v_3737 > b_3739) { b_3739 } else { v_3737 }) });
    }

    fn f_cl_590_3(&self, v_3737: f64, a_3738: f64, b_3739: f64) -> f64 {
        return (if (v_3737 < a_3738) { a_3738 } else { (if (v_3737 > b_3739) { b_3739 } else { v_3737 }) });
    }

    fn f_fit_598(&self, f_3797: &R<S24>) {
        let mut k_3798: R<S4> = <R<S4>>::u();
        let mut M_3799: R<S3> = <R<S3>>::u();
        let mut v1_3800: f64 = f64::NAN;
        let mut v2_3801: f64 = f64::NAN;
        let mut v3_3802: f64 = f64::NAN;
        let mut u_3803: f64 = f64::NAN;
        let mut sx_3804: f64 = f64::NAN;
        let mut sy_3805: f64 = f64::NAN;
        let mut w_3806: i64 = 0;
        let mut h_3807: i64 = 0;
        let mut s_3808: i64 = 0;
        let mut fl_3809: bool = false;
        let mut x_3810: i64 = 0;
        let mut y_3811: i64 = 0;
        let mut i_3812: i64 = 0;
        let mut j_3813: i64 = 0;
        let mut a_3814: f64 = f64::NAN;
        let mut b_3815: f64 = f64::NAN;
        let mut c_3816: f64 = f64::NAN;
        let mut d_3817: f64 = f64::NAN;
        let mut e_3818: f64 = f64::NAN;
        let mut g_3819: i64 = 0;
        let mut p_3820: f64 = f64::NAN;
        let mut q_3821: f64 = f64::NAN;
        let mut A_3822: Ta<f32> = <Ta<f32>>::u();
        let mut H_3823: Ta<f32> = <Ta<f32>>::u();
        let mut U_3824: Ta<f32> = <Ta<f32>>::u();
        let mut m_3825: R<S27> = <R<S27>>::u();
        let mut cw_3826: f64 = f64::NAN;
        let mut lo_3827: f64 = f64::NAN;
        let mut hi_3828: f64 = f64::NAN;
        let mut ma_3829: f64 = f64::NAN;
        let mut mb_3830: f64 = f64::NAN;
        let mut y_2_8781: i64 = 0;
        let mut y_3_8782: i64 = 0;
        let mut y_4_8783: i64 = 0;
        let mut y_5_8784: i64 = 0;
        let mut y_6_8785: i64 = 0;
        let mut x_3_8787: i64 = 0;
        let mut x_4_8788: i64 = 0;
        let mut x_5_8789: i64 = 0;
        let mut d_3_8791: f64 = f64::NAN;
        let mut c_3_8793: i64 = 0;
        let mut c_4_8794: i64 = 0;
        let mut c_5_8795: i64 = 0;
        let mut b_3_8797: f64 = f64::NAN;
        let mut a_3_8799: f64 = f64::NAN;
        let mut a_4_8800: f64 = f64::NAN;
        let mut i_3_8802: i64 = 0;
        let mut i_4_8803: i64 = 0;
        let mut i_5_8804: i64 = 0;
        let mut p_3_8806: i64 = 0;
        let mut p_4_8807: f64 = f64::NAN;
        let mut j_3_8809: i64 = 0;
        let mut j_4_8810: i64 = 0;
        let mut q_3_8812: i64 = 0;
        let mut q_4_8813: f64 = f64::NAN;
        let mut g_3_8815: i64 = 0;
        let mut g_4_8816: f64 = f64::NAN;
        let mut g_5_8817: f64 = f64::NAN;
        let mut g_6_8818: f64 = f64::NAN;
        let mut g_7_8819: f64 = f64::NAN;
        let mut g_8_8820: f64 = f64::NAN;
        let mut e_3_8822: f64 = f64::NAN;
        let mut e_4_8823: R<S28> = <R<S28>>::u();
        let mut hi_3_8826: f64 = f64::NAN;
        let mut lo_3_8828: f64 = f64::NAN;
        k_3798 = self.g_DATA_3698.getf(f_3797.kind_.get());
        M_3799 = self.f_open_592(f_3797.kind_.get());
        v1_3800 = self.f_hs_588_0((f_3797.id_.get() + (f_3797.storm_.get() * 3.0)), 1);
        v2_3801 = self.f_hs_588_0((f_3797.id_.get() + (f_3797.storm_.get() * 3.0)), 2);
        v3_3802 = self.f_hs_588_0((f_3797.id_.get() + (f_3797.storm_.get() * 3.0)), 4);
        sx_3804 = ((if tr(k_3798.c_.get()) { f_3797.sx_.get() } else { f_3797.sa_.get() }) * (1.0 + (0.07 * v1_3800)));
        sy_3805 = (f_3797.sy_.get() * (0.95 + (0.07 * v2_3801)));
        w_3806 = i64f(m::ceil((148.0 * sx_3804)));
        h_3807 = i64f(m::ceil((40.0 * sy_3805)));
        s_3808 = (w_3806 + 2);
        fl_3809 = (f_3797.light_.get() > 0.0);
        A_3822 = Ta::<f32>::new(((s_3808 * (h_3807 + 2)) as f64));
        H_3823 = Ta::<f32>::new(((s_3808 * (h_3807 + 2)) as f64));
        U_3824 = Ta::<f32>::new(((s_3808 * (h_3807 + 2)) as f64));
        cw_3826 = (f_3797.x1_.get() - f_3797.x0_.get());
        y_3811 = 0;;
        'l1: while (y_3811 < h_3807) {
            x_3810 = 0;;
            'l2: while (x_3810 < w_3806) {
                a_3814 = { let a_ = { let a_ = { let a_ = 0.0; d_3817 = a_; a_ }; c_3816 = a_; a_ }; b_3815 = a_; a_ };;
                i_3812 = i64f(m::floor(((y_3811 as f64) / sy_3805)));;
                'l3: loop {
                    p_3820 = (m::min(((i_3812 + 1) as f64), (((y_3811 + 1) as f64) / sy_3805)) - m::max((i_3812 as f64), ((y_3811 as f64) / sy_3805)));;
                    if ((i_3812 < 40) && (p_3820 > 0.0)) {
                        j_3813 = i64f(m::floor(((x_3810 as f64) / sx_3804)));;
                        'l4: loop {
                            q_3821 = (m::min(((j_3813 + 1) as f64), (((x_3810 + 1) as f64) / sx_3804)) - m::max((j_3813 as f64), ((x_3810 as f64) / sx_3804)));;
                            if ((j_3813 < 148) && (q_3821 > 0.0)) {
                                g_3819 = ((i_3812 * 148) + (if fl_3809 { ((148 - 1) - j_3813) } else { j_3813 }));;
                                e_3818 = (((p_3820 * q_3821) * (M_3799.A_.r().geti(g_3819) as f64)) / 3.0);;
                                a_3814 = (a_3814 + e_3818);;
                                b_3815 = (b_3815 + (e_3818 * (M_3799.H_.r().geti(g_3819) as f64)));;
                                c_3816 = (c_3816 + (e_3818 * (M_3799.U_.r().geti(g_3819) as f64)));;
                                d_3817 = (d_3817 + (p_3820 * q_3821));;
                            }
                            j_3813 = j_3813 + 1;
                            if !(((j_3813 as f64) < (((x_3810 + 1) as f64) / sx_3804))) { break; }
                        }
                    }
                    i_3812 = i_3812 + 1;
                    if !(((i_3812 as f64) < (((y_3811 + 1) as f64) / sy_3805))) { break; }
                }
                g_3_8815 = ((((y_3811 + 1) * s_3808) + x_3810) + 1);;
                if (a_3814 > 0.0) {
                    A_3822.set(g_3_8815, (a_3814 / d_3817));;
                    H_3823.set(g_3_8815, ((b_3815 / a_3814) / 15.0));;
                    U_3824.set(g_3_8815, ((c_3816 / a_3814) / 15.0));;
                }
                x_3810 = x_3810 + 1;
            }
            y_3811 = y_3811 + 1;
        }
        e_3_8822 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3804))));;
        if (e_3_8822 > 1.01) {
            i_3_8802 = 0;;
            'l5: while (i_3_8802 < A_3822.len()) {
                { let t0 = i_3_8802; let t1 = self.f_cl_590_0((0.45 + ((H_3823.get(i_3_8802) - 0.45) * e_3_8822)), 0, 1); H_3823.set(t0, t1); };
                { let t2 = i_3_8802; let t3 = self.f_cl_590_0((0.4 + ((U_3824.get(i_3_8802) - 0.4) * e_3_8822)), 0, 1); U_3824.set(t2, t3); };
                i_3_8802 = i_3_8802 + 1;
            }
        }
        m_3825 = {  let t4 = R::new(S27 { w_: Cell::new((w_3806 as f64)), h_: Cell::new((h_3807 as f64)), sx_: Cell::new(sx_3804), sy_: Cell::new(sy_3805), A_: JC::new(A_3822.clone()), H_: JC::new(H_3823.clone()), U_: JC::new(U_3824.clone()), a_: JC::new(Ta::<f32>::new(((w_3806 * h_3807) as f64))), t_: JC::new(Ta::<f32>::new(((w_3806 * h_3807) as f64))), by_: JC::new(Ta::<i16>::new((w_3806 as f64))), ty_: JC::new(Ta::<i16>::new((w_3806 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3806 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3807 as f64))), rn_: JC::new(k_3798.r_.get()), fl_: Cell::new(fl_3809), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S28>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3797.m_.set(t4.clone()); t4 };;
        x_3_8787 = 0;;
        'l6: while (x_3_8787 < w_3806) {
            { let t8 = m_3825.by_.get(); let t9 = x_3_8787; let t10 = { let t5 = m_3825.ty_.get(); let t6 = x_3_8787; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8781 = 0;;
            'l7: while (y_2_8781 < h_3807) {
                if (A_3822.get(((((y_2_8781 + 1) * s_3808) + x_3_8787) + 1)) > 0.6) {
                    if (m_3825.ty_.r().geti(x_3_8787) < 0) {
                        m_3825.ty_.r().seti(x_3_8787, y_2_8781);;
                    }
                    m_3825.by_.r().seti(x_3_8787, y_2_8781);;
                }
                y_2_8781 = y_2_8781 + 1;
            }
            x_3_8787 = x_3_8787 + 1;
        }
        ma_3829 = 0.0;
        mb_3830 = 0.0;
        m_3825.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3825.en_.set(Arr::<R<S28>>::of(vec![]));;
        i_4_8803 = 0;;
        'l8: while (i_4_8803 < 2) {
            c_3_8793 = 0;; y_3_8782 = 1;;
            'l9: while (y_3_8782 <= h_3807) {
                if (A_3822.get(((y_3_8782 * s_3808) + (if (i_4_8803 != 0) { (w_3806 - 1) } else { 2 }))) > 0.5) {
                    c_3_8793 = c_3_8793 + 1;
                }
                y_3_8782 = y_3_8782 + 1;
            }
            q_3_8812 = i64f({ let t11 = m_3825.L_.get(); let t12 = i_4_8803; let t13 = ((if (tr(k_3798.c_.get()) && ((c_3_8793 as f64) > (3.0 * sy_3805))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3804 * 1.1))) * self.f_cl_590_1((((c_3_8793 as f64) / 17.0) / sy_3805), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8823 = R::new(S28 { p_: JC::new(Ta::<i32>::new(((q_3_8812 * h_3807) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8812 * h_3807) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8812 * h_3807) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8812 as f64))) });;
            let _ = m_3825.en_.r().push(e_4_8823.clone());
            d_3_8791 = (((f_3797.storm_.get() * 5.0) + (f_3797.id_.get() % 97.0)) + ((i_4_8803 * 40) as f64));;
            x_4_8788 = 0;;
            'l10: while (x_4_8788 < q_3_8812) {
                u_3803 = (((x_4_8788 as f64) + 0.5) / (q_3_8812 as f64));;
                j_3_8809 = (w_3806 - 1).min((3 + i64f(m::round(((x_4_8788 as f64) * 1.35)))));;
                if (i_4_8803 != 0) {
                    j_3_8809 = ((w_3806 - 1) - j_3_8809);;
                }
                g_4_8816 = m::max(0.0, (1.0 - (1.12 * u_3803)));;
                a_3_8799 = self.f_cl_590_1((m::pow(g_4_8816, 0.95) * (1.0 + ((0.55 * u_3803) * ((self.f_nz_591(((((x_4_8788 as f64) * 0.17) / sx_3804) + d_3_8791), 3.0) * 2.0) + self.f_nz_591(((((x_4_8788 as f64) * 0.45) / sx_3804) + d_3_8791), 9.0))))), 0.05, 1);;
                a_4_8800 = (1.0 - ((1.0 - a_3_8799) * m::min(1.0, ((x_4_8788 as f64) / 3.0))));;
                b_3_8797 = (((25.5 - (4.0 * u_3803)) + (3.0 * self.f_nz_591(((((x_4_8788 as f64) * 0.09) / sx_3804) + d_3_8791), 20.0))) * sy_3805);;
                lo_3827 = { let a_ = -1.0; hi_3828 = a_; a_ };;
                y_4_8783 = (h_3807 - 1);;
                'l11: while (y_4_8783 >= 0) {
                    if (A_3822.get(((((y_4_8783 + 1) * s_3808) + j_3_8809) + 1)) > 0.5) {
                        if (hi_3828 < 0.0) {
                            hi_3828 = (y_4_8783 as f64);;
                        }
                        lo_3827 = (y_4_8783 as f64);;
                    } else {
                        if ((hi_3828 >= 0.0) && ((lo_3827 - (y_4_8783 as f64)) > (1.5 * sy_3805))) {
                            break 'l11;
                        }
                    }
                    y_4_8783 = y_4_8783 - 1;
                }
                if ((x_4_8788 != 0) && (hi_3828 >= 0.0)) {
                    lo_3827 = (ma_3829 + ((lo_3827 - ma_3829) * 0.25));;
                    hi_3828 = (mb_3830 + ((hi_3828 - mb_3830) * 0.25));;
                } else {
                    if (x_4_8788 != 0) {
                        lo_3827 = ma_3829;;
                        hi_3828 = mb_3830;;
                    }
                }
                ma_3829 = lo_3827;;
                mb_3830 = hi_3828;;
                e_4_8823.m_.r().set(x_4_8788, (0.85 * m::min(1.0, (((x_4_8788 + 1) as f64) / 4.0))));;
                y_5_8784 = 0;;
                'l12: while (y_5_8784 < h_3807) {
                    'c12: {
                        g_5_8817 = (b_3_8797 + ((((y_5_8784 as f64) + 0.5) - b_3_8797) / (if ((y_5_8784 as f64) < b_3_8797) { a_4_8800 } else { (0.2 + (0.8 * a_4_8800)) })));;
                        p_3_8806 = i64f(m::floor(g_5_8817));;
                        if (((p_3_8806 < 0) && (k_3798.c_.get() == 2.0)) && (p_3_8806 > (-5))) {
                            p_3_8806 = 0;;
                        }
                        c_4_8794 = ((y_5_8784 * q_3_8812) + x_4_8788);;
                        if ((p_3_8806 < 0) || (p_3_8806 >= h_3807)) {
                            e_4_8823.k_.r().seti(c_4_8794, 0);;
                            break 'c12;
                        }
                        e_4_8823.p_.r().seti(c_4_8794, ((p_3_8806 * w_3806) + j_3_8809));;
                        g_6_8818 = ((0.5 + (self.f_nz_591((((((x_4_8788 as f64) * 0.1) / sx_3804) + ((y_5_8784 as f64) * 0.05)) + d_3_8791), ((((y_5_8784 as f64) * 0.62) / sy_3805) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8788 as f64) * 0.31) / sx_3804) + d_3_8791), ((((y_5_8784 as f64) * 0.9) / sy_3805) + 31.0)) * 0.45));;
                        { let t14 = e_4_8823.k_.get(); let t15 = c_4_8794; let t16 = self.f_cl_590_0((((g_6_8818 + 0.62) - ((1.25 * u_3803) * m::sqrt(u_3803))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8806 as f64) < (lo_3827 - 1.0)) {
                            { let t17 = e_4_8823.k_.get(); let t18 = c_4_8794; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8788 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8819 = self.f_cl_590_0((((p_3_8806 as f64) - lo_3827) / m::max(1.0, (hi_3828 - lo_3827))), 0, 1);;
                        { let t21 = e_4_8823.v_.get(); let t22 = c_4_8794; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8819)) + (0.4 * self.f_nz_591(((((x_4_8788 as f64) * 0.13) / sx_3804) + d_3_8791), ((((y_5_8784 as f64) * 0.3) / sy_3805) + 50.0)))) + ((if ((((if (i_4_8803 != 0) { 1 } else { (-1) }) as f64) * f_3797.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3803 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8784 = y_5_8784 + 1;
                }
                x_4_8788 = x_4_8788 + 1;
            }
            i_4_8803 = i_4_8803 + 1;
        }
        m_3825.F_.set(Ta::<f32>::new(((w_3806 * h_3807) as f64)));;
        i_5_8804 = 0;;
        'l13: while (i_5_8804 < 2) {
            if !tr(m_3825.L_.r().get(i_5_8804)) {
                y_6_8785 = 0;;
                'l14: while (y_6_8785 < h_3807) {
                    'c14: {
                        x_5_8789 = 0;;
                        'l15: while ((x_5_8789 < w_3806) && (A_3822.get((((y_6_8785 + 1) * s_3808) + (if (i_5_8804 != 0) { (w_3806 - x_5_8789) } else { (x_5_8789 + 1) }))) < 0.3)) {
                            m_3825.F_.r().seti(((y_6_8785 * w_3806) + (if (i_5_8804 != 0) { ((w_3806 - 1) - x_5_8789) } else { x_5_8789 })), 1);;
                            x_5_8789 = x_5_8789 + 1;
                        }
                        if (x_5_8789 >= w_3806) {
                            break 'c14;
                        }
                        j_4_8810 = 0;;
                        'l16: while ((j_4_8810 < 26) && ((x_5_8789 + j_4_8810) < w_3806)) {
                            c_5_8795 = (if (i_5_8804 != 0) { (((w_3806 - 1) - x_5_8789) - j_4_8810) } else { (x_5_8789 + j_4_8810) });;
                            g_8_8820 = ((0.45 + (self.f_nz_591(((((c_5_8795 as f64) * 0.09) / sx_3804) + ((i_5_8804 * 40) as f64)), ((((y_6_8785 as f64) * 0.34) / sy_3805) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8795 as f64) * 0.3) / sx_3804), ((((y_6_8785 as f64) * 0.8) / sy_3805) + 90.0)) * 0.35));;
                            { let t24 = m_3825.F_.get(); let t25 = ((y_6_8785 * w_3806) + c_5_8795); let t26 = m::max(m_3825.F_.r().get(((y_6_8785 * w_3806) + c_5_8795)), (1.0 - self.f_cl_590_0((((j_4_8810 as f64) - (sx_3804 * ((6.5 * self.f_cl_590_2(g_8_8820, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8785 as f64) / sy_3805) - 25.5) - (2.0 * self.f_nz_591((((c_5_8795 as f64) * 0.1) / sx_3804), 7.0)))))) * self.f_cl_590_0(((((y_6_8785 as f64) / sy_3805) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8810 = j_4_8810 + 1;
                        }
                    }
                    y_6_8785 = y_6_8785 + 1;
                }
            }
            i_5_8804 = i_5_8804 + 1;
        }
        m_3825.c_.set(k_3798.c_.get());;
        p_4_8807 = ((if fl_3809 { (148.0 - (k_3798.f_.get() + 10.0)) } else { (k_3798.f_.get() + 10.0) }) * sx_3804);;
        q_4_8813 = (f_3797.free_.get()[1] - f_3797.free_.get()[0]);;
        f_3797.rest_.set(((((f_3797.free_.get()[0] + f_3797.free_.get()[1]) / 2.0) - p_4_8807) + (((v3_3802 - 0.5) * q_4_8813) * 0.4)));;
        lo_3_8828 = ((f_3797.x1_.get() - (w_3806 as f64)) + 4.0);;
        hi_3_8826 = (f_3797.x0_.get() - 4.0);;
        if !tr(k_3798.c_.get()) {
            lo_3_8828 = { let a_ = f_3797.rest_.get(); hi_3_8826 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3797.rest_.get(), lo_3_8828, hi_3_8826))) as f64); f_3797.rest_.set(t27); };
        m_3825.Y_.set((i64f(m::round(((f_3797.base_.get() - (30.0 * sy_3805)) + ((v2_3801 - 0.5) * 1.6)))) as f64));;
        f_3797.row_.set(0.0);;
        f_3797.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3737: i64, a_3738: i64, b_3739: f64) -> f64 {
        return (if (v_3737 < a_3738) { (a_3738 as f64) } else { (if ((v_3737 as f64) > b_3739) { b_3739 } else { (v_3737 as f64) }) });
    }

    fn f_step_599(&self, f_3831: &R<S24>, w_3832: f64, t_3833: f64) -> R<S24> {
        let mut dt_3834: f64 = f64::NAN;
        let mut u_3835: f64 = f64::NAN;
        let mut i_3836: f64 = f64::NAN;
        let mut p_3837: f64 = f64::NAN;
        let mut a_3838: f64 = f64::NAN;
        let mut m_3839: R<S27> = <R<S27>>::u();
        let mut k_3840: f64 = f64::NAN;
        let mut x_3841: f64 = f64::NAN;
        let mut n_3842: f64 = f64::NAN;
        let mut w_2_8829: f64 = f64::NAN;
        let mut p_2_8830: i64 = 0;
        let mut p_3_8831: f64 = f64::NAN;
        let mut p_4_8832: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8833: i64 = 0;
        let mut a_3_8834: f64 = f64::NAN;
        let mut u_2_8835: f64 = f64::NAN;
        let mut u_3_8836: f64 = f64::NAN;
        let mut u_4_8837: f64 = f64::NAN;
        let mut i_3_8839: i64 = 0;
        let mut k_3_8841: f64 = f64::NAN;
        let mut k_4_8842: f64 = f64::NAN;
        dt_3834 = (t_3833 - f_3831.t_.get());
        f_3831.t_.set(t_3833);;
        if !((dt_3834 > 0.0) && (dt_3834 < 0.3)) {
            dt_3834 = (if (dt_3834 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8829 = self.f_cl_590_0(w_3832, 0, 1);;
        if !tr(f_3831.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3831.w_.set(t2); t2 }; f_3831.bolt_.set(t1); t1 }; f_3831.flash_.set(t0); };
            if (w_2_8829 < 0.004) {
                f_3831.born_.set(1.0);;
                return f_3831.clone();
            }
            f_3831.on_.set(1.0);;
            {  let t3 = f_3831.storm_.get(); let n_ = t3 + 1.0; f_3831.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3831.id_.get(), f_3831.storm_.get(), f_3831.only_.get()); f_3831.kind_.set(t4); };
            f_3831.side_.set(1.0);;
            f_3831.clk_.set(1e-9);;
            f_3831.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3831.id_.get(), f_3831.storm_.get()) * 1.6)); f_3831.tb_.set(t5); };
            f_3831.ub_.set(9.01);;
            f_3831.bid_.set(-1.0);;
            f_3831.u_.set((if tr(f_3831.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8829) + 1e-9) }));;
            self.f_fit_598(&f_3831);
        }
        m_3839 = f_3831.m_.get();;
        f_3831.born_.set(1.0);;
        p_3837 = (1.0 - w_2_8829);;
        a_3838 = (dt_3834 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3837 - f_3831.u_.get()))))), ((0.03 + (0.7 * (if (f_3831.side_.get() > 0.0) { (1.03 - f_3831.u_.get()) } else { (f_3831.u_.get() + 0.02) }))) + (if (f_3831.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3831.u_.set((if (p_3837 > f_3831.u_.get()) { m::min(p_3837, (f_3831.u_.get() + a_3838)) } else { m::max(p_3837, (f_3831.u_.get() - a_3838)) }));;
        f_3831.w_.set(w_2_8829);;
        u_3835 = self.f_cl_590_0(((f_3831.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3835 >= 0.999) && (w_2_8829 < 0.004)) {
            f_3831.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3831.bolt_.set(t7); t7 }; f_3831.flash_.set(t6); };
            return f_3831.clone();
        }
        f_3831.sl_.set(u_3835);;
        if (u_3835 == 0.0) {
            f_3831.side_.set(-1.0);;
        }
        n_3842 = (f_3831.from_.get() * f_3831.side_.get());;
        f_3831.X_.set(((f_3831.rest_.get() + (if (n_3842 < 0.0) { ((-u_3835) * ((((f_3831.rest_.get() + m_3839.w_.get()) + m_3839.L_.r().get(1)) - f_3831.x0_.get()) + 1.0)) } else { (u_3835 * (((f_3831.x1_.get() - f_3831.rest_.get()) + m_3839.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3835) * 1.8) * m::sin(((t_3833 * 0.045) + f_3831.id_.get())))));;
        if ((w_2_8829 > 0.8) && (u_3835 < 0.2)) {
            {  let t8 = f_3831.clk_.get(); let t9 = (t8 + dt_3834); f_3831.clk_.set(t9);  };
        }
        {  let t10 = f_3831.ub_.get(); let t11 = (t10 + dt_3834); f_3831.ub_.set(t11);  };
        if (((f_3831.clk_.get() >= f_3831.tb_.get()) && (w_2_8829 > 0.8)) && (u_3835 < 0.2)) {
            i_3836 = ((f_3831.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3831.id_.get() + 5.0), f_3831.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3831.tb_.get(); let t13 = (t12 + self.g_GAP_3708.getf(i_3836)); f_3831.tb_.set(t13);  };
            f_3831.bs_.set(i_3836);;
            f_3831.ub_.set(0.0);;
            k_3840 = f_3831.last_.get();;
            a_2_8833 = 0;;
            'l1: while (a_2_8833 < 6) {
                x_3841 = (0.08 + (0.84 * self.f_hs_588_1(((f_3831.id_.get() + (f_3831.storm_.get() * 7.0)) + ((a_2_8833 * 3) as f64)), f_3831.nb_.get())));;
                if (m::abs((x_3841 - k_3840)) > 0.2) {
                    p_2_8830 = i64f(m::round(((f_3831.x0_.get() + (x_3841 * (f_3831.x1_.get() - f_3831.x0_.get()))) - f_3831.X_.get())));;
                    if (((p_2_8830 > 0) && ((p_2_8830 as f64) < m_3839.w_.get())) && (((m_3839.by_.r().geti(p_2_8830) - m_3839.ty_.r().geti(p_2_8830)) as f64) > (5.0 * m_3839.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8833 = a_2_8833 + 1;
            }
            f_3831.last_.set(x_3841);;
            f_3831.px_.set((f_3831.x0_.get() + (x_3841 * (f_3831.x1_.get() - f_3831.x0_.get()))));;
            p_3_8831 = self.f_cl_590_4(i64f(m::round((f_3831.px_.get() - f_3831.X_.get()))), 0, (m_3839.w_.get() - 1.0));;
            {  let t14 = (if (m_3839.by_.r().getif(p_3_8831) < 0) { (f_3831.base_.get() - (8.0 * m_3839.sy_.get())) } else { ((m_3839.Y_.get() + (m_3839.ty_.r().getif(p_3_8831) as f64)) + (((m_3839.by_.r().getif(p_3_8831) - m_3839.ty_.r().getif(p_3_8831)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3831.nb_.get(), f_3831.id_.get()))))) }); f_3831.py_.set(t14); };
            {  let t15 = f_3831.nb_.get(); let n_ = t15 + 1.0; f_3831.nb_.set(n_);  };
        }
        a_3_8834 = 0.0;;
        f_3831.bolt_.set(1e-9);;
        if (f_3831.ub_.get() < 2.4) {
            p_4_8832 = self.g_PUL_3710.getf(((((f_3831.nb_.get() * 2.0) + f_3831.id_.get()) + f_3831.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3709.getf(f_3831.bs_.get())) {
                p_4_8832 = self.g_PUL_3710.get(((i32f(f_3831.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8839 = 0;;
            'l2: while (i_3_8839 < p_4_8832.len()) {
                'c2: {
                    u_2_8835 = (f_3831.ub_.get() - p_4_8832.at(i_3_8839)[0]);;
                    if (u_2_8835 < 0.0) {
                        break 'c2;
                    }
                    u_3_8836 = ((if (u_2_8835 < 0.07) { (u_2_8835 / 0.07) } else { m::exp(((-(u_2_8835 - 0.07)) * 4.2)) }) * p_4_8832.at(i_3_8839)[1]);;
                    if (u_3_8836 >= a_3_8834) {
                        a_3_8834 = u_3_8836;;
                        {  let t16 = ((if (((i_3_8839 != 0) && same(f_3831.bid_.get(), f_3831.nb_.get())) && tr(f_3831.pn_.get())) { f_3831.bx_.get() } else { f_3831.px_.get() }) + (((self.f_hs_588_0(f_3831.nb_.get(), i_3_8839) - 0.5) * 17.0) * m_3839.sx_.get())); f_3831.fx_.set(t16); };
                        {  let t17 = (f_3831.py_.get() + (((self.f_hs_588_0(f_3831.nb_.get(), (i_3_8839 + 5)) - 0.5) * 6.0) * m_3839.sy_.get())); f_3831.fy_.set(t17); };
                    }
                }
                i_3_8839 = i_3_8839 + 1;
            }
            if tr(self.g_BLT_3709.getf(f_3831.bs_.get())) {
                u_4_8837 = ((f_3831.ub_.get() - p_4_8832.at(1)[0]) - 0.03);;
                k_3_8841 = (0.11 + (0.09 * self.f_hs_588_0(f_3831.nb_.get(), 9)));;
                if (u_4_8837 >= 0.0) {
                    f_3831.bolt_.set((if (u_4_8837 < k_3_8841) { 1.0 } else { m::exp(((-(u_4_8837 - k_3_8841)) * 6.0)) }));;
                }
                if (f_3831.bolt_.get() < 0.03) {
                    f_3831.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8842 = (self.f_cl_590_0(((w_2_8829 - 0.7) * 5.0), 0, 1) * f_3831.gain_.get());;
        f_3831.flash_.set((if (a_3_8834 < 0.02) { 1e-9 } else { (a_3_8834 * k_4_8842) }));;
        {  let t18 = f_3831.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8842)); f_3831.bolt_.set(t19);  };
        return f_3831.clone();
    }

    fn f_flash_1028(&self, k_7524: &R<S12>, S_7525: &R<S8>, on_7526: f64) -> f64 {
        let mut w_7527: Ta<f64> = <Ta<f64>>::u();
        let mut p_7528: Arr<f64> = <Arr<f64>>::u();
        let mut lf_7529: f64 = f64::NAN;
        let mut sf_7530: R<S24> = <R<S24>>::u();
        w_7527 = S_7525.w_.get();
        {  let t0 = S_7525.d[48].get(); let t1 = (t0 - k_7524.dt_.get()); S_7525.d[48].set(t1);  };
        if ((S_7525.d[48].get() < 0.0) && ((on_7526 == 11.0) && (w_7527.get(11) > 0.8))) {
            {  let t2 = S_7525.d[45].get(); let n_ = t2 + 1.0; S_7525.d[45].set(n_);  };
            p_7528 = self.g_FP_6601.getf((S_7525.d[45].get() % 7.0));;
            S_7525.d[51].set(1.0);;
            S_7525.d[48].set(p_7528.get(2));;
            if (on_7526 == 11.0) {
                p_7528 = self.g_FS_6602.getf((S_7525.d[45].get() % 7.0));;
            }
            S_7525.d[52].set(p_7528.get(0));;
            S_7525.d[53].set(p_7528.get(1));;
        }
        S_7525.d[51].set(m::max(0.0, (S_7525.d[51].get() - (k_7524.dt_.get() * 0.62))));;
        lf_7529 = ((m::sq(m::sin((S_7525.d[51].get() * 3.141592653589793))) * (0.74 + (0.26 * m::sin(((S_7525.d[51].get() * 12.0) + S_7525.d[45].get()))))) * (w_7527.get(11) * 0.6));
        sf_7530 = { let t3 = S_7525.sfr_.get(); if t3.some() { t3 } else { {  let t4 = self.f_make_595(&R::new(S26 { id_: Cell::new(Sym(150)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(33.0), top_: Cell::new(1.0), base_: Cell::new(25.0), ground_: Cell::new(33.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([4.0, 52.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(151)) })); S_7525.sfr_.set(t4.clone()); t4 } } };
        let _ = self.f_step_599(&sf_7530, w_7527.get(10), k_7524.t_.get());
        if (sf_7530.flash_.get() > lf_7529) {
            lf_7529 = sf_7530.flash_.get();;
        }
        S_7525.d[44].set((lf_7529 * 0.95));;
        if ((on_7526 == 5.0) || (on_7526 == 6.0)) {
            S_7525.d[69].set(m::min(10.0, (S_7525.d[69].get() + k_7524.dt_.get())));;
            S_7525.d[23].set(-1.0);;
        } else {
            if ((on_7526 > 1.0) || (k_7524.nW_.get() > 0.05)) {
                S_7525.d[69].set(0.0);;
                S_7525.d[23].set(-1.0);;
            } else {
                if (S_7525.d[69].get() >= 9.0) {
                    S_7525.d[23].set(0.0);;
                    S_7525.d[41].set((65.0 + (self.rng.next() * 20.0)));;
                }
                S_7525.d[69].set(0.0);;
            }
        }
        if (S_7525.d[23].get() >= 0.0) {
            {  let t5 = S_7525.d[23].get(); let t6 = (t5 + k_7524.dt_.get()); S_7525.d[23].set(t6);  };
            if (S_7525.d[23].get() > (S_7525.d[41].get() + 9.0)) {
                S_7525.d[23].set(-1.0);;
            }
        }
        {  let t7 = self.f_clamp_2_0((S_7525.d[24].get() + (k_7524.dt_.get() * (if (S_7525.d[23].get() > 4.0) { 0.17 } else { (if (on_7526 < 2.0) { (-0.1) } else { (-0.35) }) }))), 0, 1); S_7525.d[24].set(t7); };
        return lf_7529;
    }

    fn f_smooth01_150(&self, p_1386: f64, a_1387: f64, b_1388: f64) -> f64 {
        let mut t_1389: f64 = f64::NAN;
        t_1389 = self.f_clamp_2_0(((p_1386 - a_1387) / (b_1388 - a_1387)), 0, 1);
        return ((t_1389 * t_1389) * (3.0 - (2.0 * t_1389)));
    }

    fn f_g3_646(&self, s_4338: &Arr<Arr<f64>>, t_4339: f64) -> Arr<f64> {
        return (if (t_4339 < 0.5) { self.f_mix_615(&s_4338.get(0), &s_4338.get(1), (t_4339 * 2.0)) } else { self.f_mix_615(&s_4338.get(1), &s_4338.get(2), ((t_4339 * 2.0) - 1.0)) });
    }

    fn f_row_645(&self, y_4334: i64, q_4335: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_4336: i64 = 0;
        let mut i_4337: i64 = 0;
        if ((y_4334 < 0) || (y_4334 >= 64)) {
            return;
        }
        x_4336 = 0;
        i_4337 = ((y_4334 * 128) * 3);
        'l1: while (x_4336 < 128) {
            l_g_fb_5.set(i_4337, q_4335.get(0));;
            l_g_fb_5.set((i_4337 + 1), q_4335.get(1));;
            l_g_fb_5.set((i_4337 + 2), q_4335.get(2));;
            x_4336 = x_4336 + 1; i_4337 = (i_4337 + 3);;
        }
    }

    fn f_px_20(&self, x_368: i64, y_369: i64, c_370: &Arr<f64>, a_371: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_372: i64 = 0;
        let mut x_2_7624: i64 = 0;
        let mut y_2_7625: i64 = 0;
        let mut c_2_7626: Arr<f64> = <Arr<f64>>::u();
        x_2_7624 = x_368;;
        y_2_7625 = y_369;;
        if (((((x_2_7624 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7624 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7625 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7625 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7626 = self.f_C_1(&c_370);;
        i_372 = (((y_2_7625 * 128) + x_2_7624) * 3);
        if (a_371.is_nan() || (a_371 >= 1.0)) {
            l_g_fb_5.set(i_372, c_2_7626.get(0));;
            l_g_fb_5.set((i_372 + 1), c_2_7626.get(1));;
            l_g_fb_5.set((i_372 + 2), c_2_7626.get(2));;
        } else {
            if (a_371 > 0.0) {
                l_g_fb_5.seti(i_372, (i32f((((l_g_fb_5.geti(i_372) as f64) + ((c_2_7626.get(0) - (l_g_fb_5.geti(i_372) as f64)) * a_371)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_372 + 1), (i32f((((l_g_fb_5.geti((i_372 + 1)) as f64) + ((c_2_7626.get(1) - (l_g_fb_5.geti((i_372 + 1)) as f64)) * a_371)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_372 + 2), (i32f((((l_g_fb_5.geti((i_372 + 2)) as f64) + ((c_2_7626.get(2) - (l_g_fb_5.geti((i_372 + 2)) as f64)) * a_371)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_wStars_91(&self, k_839: &R<S12>, y0_840: i64, y1_841: i64, n_842: i64, seed_843: i64, dim_844: f64) {
        let mut a_845: f64 = f64::NAN;
        let mut i_846: i64 = 0;
        let mut r_847: RngF = <RngF>::u();
        let mut sx_848: i64 = 0;
        let mut sy_849: i64 = 0;
        let mut ph_850: f64 = f64::NAN;
        let mut br_851: f64 = f64::NAN;
        a_845 = (self.f_clamp_2_0(((0.08 - k_839.el_.get()) * 3.0), 0, 1) * (if dim_844.is_nan() { 1.0 } else { dim_844 }));
        a_845 = (a_845 * (if k_839.storm_.get() { 0.1 } else { (if k_839.rain_.get() { 0.2 } else { (if k_839.snow_.get() { 0.25 } else { (if k_839.cloudy_.get() { 0.45 } else { 1.0 }) }) }) }));;
        if (a_845 < 0.03) {
            return;
        }
        r_847 = RngF::of((seed_843 as f64));
        i_846 = 0;;
        'l1: while (i_846 < n_842) {
            sx_848 = i64f(m::floor((r_847.clone().next() * 128.0)));
            sy_849 = (y0_840 + i64f(m::floor((r_847.clone().next() * ((y1_841 - y0_840) as f64)))));
            ph_850 = r_847.clone().next();
            br_851 = (0.5 + (r_847.clone().next() * 0.5));
            self.f_px_20(sx_848, sy_849, &(if (br_851 > 0.85) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![200.0, 208.0, 255.0]) }), ((a_845 * br_851) * (0.65 + (0.35 * m::sin(((k_839.t_.get() * 0.8) + (ph_850 * 9.0)))))));
            i_846 = i_846 + 1;
        }
    }

    fn f_halo_956(&self, cx_6743: f64, cy_6744: f64, r_6745: f64, q_6746: &Arr<f64>, a_6747: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6743 = cx_6743;
        let mut cy_6744 = cy_6744;
        let mut n_6748: f64 = f64::NAN;
        let mut T_6749: Ta<f32> = <Ta<f32>>::u();
        let mut i_6750: i64 = 0;
        let mut j_6751: i64 = 0;
        let mut v_6752: i64 = 0;
        let mut p_6753: f64 = f64::NAN;
        let mut x0_6754: f64 = f64::NAN;
        let mut x1_6755: f64 = f64::NAN;
        let mut y1_6756: f64 = f64::NAN;
        let mut q0_6757: f64 = f64::NAN;
        let mut q1_6758: f64 = f64::NAN;
        let mut q2_6759: f64 = f64::NAN;
        let mut o_6760: f64 = f64::NAN;
        let mut q_2_9775: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9777: f64 = f64::NAN;
        let mut i_3_9779: f64 = f64::NAN;
        let mut v_2_9780: f64 = f64::NAN;
        let mut v_4_9782: f64 = f64::NAN;
        n_6748 = (r_6745 + 1.0);
        T_6749 = self.g_HT_6485.get(r_6745);
        if !T_6749.clone().some() {
            T_6749 = { let t0 = r_6745; let t1 = Ta::<f32>::new((n_6748 * n_6748)); self.g_HT_6485.set(t0, t1.clone()); t1 };;
            j_6751 = 0;;
            'l1: while ((j_6751 as f64) < n_6748) {
                i_6750 = 0;;
                'l2: while ((i_6750 as f64) < n_6748) {
                    'c2: {
                        v_6752 = ((i_6750 * i_6750) + (j_6751 * j_6751));;
                        if ((v_6752 as f64) >= (r_6745 * r_6745)) {
                            break 'c2;
                        }
                        v_2_9780 = (1.0 - (m::sqrt((v_6752 as f64)) / r_6745));;
                        T_6749.setf((((j_6751 as f64) * n_6748) + (i_6750 as f64)), (((v_2_9780 * (0.5 + (0.5 * v_2_9780))) * 1.5) / 255.0));;
                    }
                    i_6750 = i_6750 + 1;
                }
                j_6751 = j_6751 + 1;
            }
        }
        q_2_9775 = self.f_C_1(&q_6746);;
        cx_6743 = ((i32f(cx_6743) | i32i(0)) as f64);;
        cy_6744 = ((i32f(cy_6744) | i32i(0)) as f64);;
        q0_6757 = (q_2_9775.get(0) * a_6747);
        q1_6758 = (q_2_9775.get(1) * a_6747);
        q2_6759 = (q_2_9775.get(2) * a_6747);
        x0_6754 = m::max((-r_6745), (-cx_6743));;
        x1_6755 = m::min(r_6745, (((128 - 1) as f64) - cx_6743));;
        y1_6756 = m::min(r_6745, (((64 - 1) as f64) - cy_6744));;
        j_3_9777 = m::max((-r_6745), (-cy_6744));;
        'l3: while (j_3_9777 <= y1_6756) {
            o_6760 = ((if (j_3_9777 < 0.0) { (-j_3_9777) } else { j_3_9777 }) * n_6748);
            p_6753 = (((((cy_6744 + j_3_9777) * 128.0) + cx_6743) + x0_6754) * 3.0);;
            i_3_9779 = x0_6754;;
            'l4: while (i_3_9779 <= x1_6755) {
                'c4: {
                    v_4_9782 = T_6749.getf((o_6760 + (if (i_3_9779 < 0.0) { (-i_3_9779) } else { i_3_9779 })));;
                    if (v_4_9782 == 0.0) {
                        break 'c4;
                    }
                    { let t2 = p_6753; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((((255 - l_g_fb_5.getif(p_6753)) as f64) * q0_6757) * v_4_9782)); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (p_6753 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((((255 - l_g_fb_5.getif((p_6753 + 1.0))) as f64) * q1_6758) * v_4_9782)); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (p_6753 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((((255 - l_g_fb_5.getif((p_6753 + 2.0))) as f64) * q2_6759) * v_4_9782)); l_g_fb_5.setf(t8, t10);  };
                }
                i_3_9779 = i_3_9779 + 1.0; p_6753 = (p_6753 + 3.0);;
            }
            j_3_9777 = j_3_9777 + 1.0;
        }
    }

    fn f_px_616_0(&self, x_4140: i64, y_4141: i64, q_4142: &Arr<f64>, a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142.clone();
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0) && (y_4141 >= 0)) && (x_4140 < 128)) && (y_4141 < 64)) {
            return;
        }
        i_4144 = ((((i32i(y_4141) | i32i(0)) * 128) + (i32i(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142.get(0));;
            l_g_fb_5.set((i_4144 + 1), q_4142.get(1));;
            l_g_fb_5.set((i_4144 + 2), q_4142.get(2));;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142.get(0) - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142.get(1) - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142.get(2) - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_disc_620(&self, cx_4167: i64, cy_4168: i64, r_4169: i64, q_4170: &Arr<f64>, a_4171: f64) {
        let mut rr_4172: f64 = f64::NAN;
        let mut i_4173: i64 = 0;
        let mut j_4174: i64 = 0;
        let mut q_2_8951: Arr<f64> = <Arr<f64>>::u();
        rr_4172 = (((r_4169 * r_4169) as f64) + ((r_4169 as f64) * 0.6));
        q_2_8951 = self.f_C_1(&q_4170);;
        j_4174 = (-r_4169);;
        'l1: while (j_4174 <= r_4169) {
            i_4173 = (-r_4169);;
            'l2: while (i_4173 <= r_4169) {
                if ((((i_4173 * i_4173) + (j_4174 * j_4174)) as f64) <= rr_4172) {
                    self.f_px_616_0((cx_4167 + i_4173), (cy_4168 + j_4174), &q_2_8951, a_4171);
                }
                i_4173 = i_4173 + 1;
            }
            j_4174 = j_4174 + 1;
        }
    }

    fn f_rect_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, q_4149: &Arr<f64>, a_4150: f64) {
        let mut i_4151: i64 = 0;
        let mut j_4152: i64 = 0;
        let mut x0_4153: i64 = 0;
        let mut y0_4154: i64 = 0;
        let mut x1_4155: i64 = 0;
        let mut y1_4156: i64 = 0;
        let mut q_2_8949: Arr<f64> = <Arr<f64>>::u();
        x0_4153 = 0.max(x_4145);
        y0_4154 = 0.max(y_4146);
        x1_4155 = 128.min((x_4145 + w_4147));
        y1_4156 = 64.min((y_4146 + h_4148));
        q_2_8949 = self.f_C_1(&q_4149);;
        j_4152 = y0_4154;;
        'l1: while (j_4152 < y1_4156) {
            i_4151 = x0_4153;;
            'l2: while (i_4151 < x1_4155) {
                self.f_px_616_0(i_4151, j_4152, &q_2_8949, a_4150);
                i_4151 = i_4151 + 1;
            }
            j_4152 = j_4152 + 1;
        }
    }

    fn f_tone6_964(&self, k_6874: &R<S12>, S_6875: &R<S8>, Q_6876: &Arr<Arr<f64>>, q_6877: &Arr<f64>, a_6878: f64, wh_6879: f64) -> Arr<Arr<f64>> {
        return Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_6876.get(13), &q_6877, a_6878), self.f_mix_615(&Q_6876.get(14), &q_6877, a_6878), self.f_mix_615(&Q_6876.get(15), &q_6877, a_6878), self.f_mix_615(&Q_6876.get(10), &q_6877, a_6878), self.f_mix_615(&Q_6876.get(12), &q_6877, a_6878), self.f_mix_615(&k_6874.sc_.get(), &q_6877, (a_6878 * wh_6879))]);
    }

    fn f_spot_966(&self, x_6897: f64, y_6898: f64, q_6899: &Arr<f64>, a_6900: f64) {
        let mut i_6901: i64 = 0;
        let mut j_6902: i64 = 0;
        let mut u_6903: f64 = f64::NAN;
        let mut v_6904: f64 = f64::NAN;
        i_6901 = i64f(m::floor(x_6897));
        j_6902 = i64f(m::floor(y_6898));
        u_6903 = (x_6897 - (i_6901 as f64));
        v_6904 = (y_6898 - (j_6902 as f64));
        self.f_px_616_0(i_6901, j_6902, &q_6899, ((a_6900 * (1.0 - u_6903)) * (1.0 - v_6904)));
        self.f_px_616_0((i_6901 + 1), j_6902, &q_6899, ((a_6900 * u_6903) * (1.0 - v_6904)));
        self.f_px_616_0(i_6901, (j_6902 + 1), &q_6899, ((a_6900 * (1.0 - u_6903)) * v_6904));
        self.f_px_616_0((i_6901 + 1), (j_6902 + 1), &q_6899, ((a_6900 * u_6903) * v_6904));
    }

    fn f_sail9_963(&self, I_6846: &R<S19>, X_6847: f64, Y_6848: f64, h_6849: i64, L_6850: &Arr<Arr<f64>>, sd_6851: i64, cv_6852: f64, al_6853: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_6854: i64 = 0;
        let mut y0_6855: i64 = 0;
        let mut fx_6856: f64 = f64::NAN;
        let mut fy_6857: f64 = f64::NAN;
        let mut w_6858: f64 = f64::NAN;
        let mut x_6859: i64 = 0;
        let mut y_6860: i64 = 0;
        let mut j_6861: i64 = 0;
        let mut a_6862: f64 = f64::NAN;
        let mut r_6863: f64 = f64::NAN;
        let mut g_6864: f64 = f64::NAN;
        let mut b_6865: f64 = f64::NAN;
        let mut n_6866: i64 = 0;
        let mut q_6867: Arr<f64> = <Arr<f64>>::u();
        let mut m_6868: i64 = 0;
        let mut i_6869: f64 = f64::NAN;
        let mut u_6870: i64 = 0;
        let mut v_6871: i64 = 0;
        let mut f_6872: f64 = f64::NAN;
        let mut A_6873: [f64; 4] = <[f64; 4]>::u();
        let mut f_3_9850: f64 = f64::NAN;
        x0_6854 = i64f(m::floor(X_6847));
        y0_6855 = i64f(m::floor(Y_6848));
        fx_6856 = (X_6847 - (x0_6854 as f64));
        fy_6857 = (Y_6848 - (y0_6855 as f64));
        w_6858 = I_6846.w_.get();
        A_6873 = [((1.0 - fx_6856) * (1.0 - fy_6857)), (fx_6856 * (1.0 - fy_6857)), ((1.0 - fx_6856) * fy_6857), (fx_6856 * fy_6857)];
        y_6860 = 0;;
        'l1: while (y_6860 <= h_6849) {
            'c1: {
                if (((y_6860 + y0_6855) < 0) || ((y_6860 + y0_6855) >= 64)) {
                    break 'c1;
                }
                x_6859 = 0;;
                'l2: while ((x_6859 as f64) <= w_6858) {
                    'c2: {
                        if (((x_6859 + x0_6854) < 0) || ((x_6859 + x0_6854) >= 128)) {
                            break 'c2;
                        }
                        a_6862 = 1e-7;;
                        r_6863 = { let a_ = { let a_ = 1e-7; b_6865 = a_; a_ }; g_6864 = a_; a_ };;
                        n_6866 = 0;;
                        'l3: while (n_6866 < 4) {
                            'c3: {
                                u_6870 = (x_6859 - (i32i(n_6866) & i32i(1)));;
                                v_6871 = (y_6860 - (i32i(n_6866) >> (1 & 31)));;
                                if ((((u_6870 < 0) || (v_6871 < 0)) || ((u_6870 as f64) >= w_6858)) || (v_6871 >= h_6849)) {
                                    break 'c3;
                                }
                                i_6869 = (((v_6871 as f64) * w_6858) + (u_6870 as f64));;
                                m_6868 = I_6846.M_.r().getif(i_6869);;
                                if !(m_6868 != 0) {
                                    break 'c3;
                                }
                                q_6867 = (if (m_6868 < 4) { (if ((m_6868 < 3) && (cv_6852 > I_6846.Z_.r().getf(i_6869))) { L_6850.get(5) } else { L_6850.get((m_6868 - 1)) }) } else { (if ((I_6846.F_.r().getf(i_6869) * (sd_6851 as f64)) > 0.1) { L_6850.get(3) } else { L_6850.get(4) }) });;
                                f_6872 = vg(&A_6873, n_6866);;
                                a_6862 = (a_6862 + f_6872);;
                                r_6863 = (r_6863 + (q_6867.get(0) * f_6872));;
                                g_6864 = (g_6864 + (q_6867.get(1) * f_6872));;
                                b_6865 = (b_6865 + (q_6867.get(2) * f_6872));;
                            }
                            n_6866 = n_6866 + 1;
                        }
                        if (a_6862 < 0.02) {
                            break 'c2;
                        }
                        f_3_9850 = (1.0 / a_6862);;
                        a_6862 = (a_6862 * al_6853);;
                        j_6861 = (((((y_6860 + y0_6855) * 128) + x_6859) + x0_6854) * 3);;
                        { let t0 = j_6861; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_6863 * f_3_9850) - (l_g_fb_5.geti(j_6861) as f64)) * a_6862)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6861 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_6864 * f_3_9850) - (l_g_fb_5.geti((j_6861 + 1)) as f64)) * a_6862)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6861 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_6865 * f_3_9850) - (l_g_fb_5.geti((j_6861 + 2)) as f64)) * a_6862)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6859 = x_6859 + 1;
                }
            }
            y_6860 = y_6860 + 1;
        }
    }

    fn f_afar_965(&self, k_6880: &R<S12>, S_6881: &R<S8>, Q_6882: &Arr<Arr<f64>>, al_6883: f64) {
        let mut n_6884: i64 = 0;
        let mut p_6885: [f64; 5] = <[f64; 5]>::u();
        let mut I_6886: R<S19> = <R<S19>>::u();
        let mut x_6887: f64 = f64::NAN;
        let mut y_6888: f64 = f64::NAN;
        let mut L_6889: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6890: i64 = 0;
        let mut q_6891: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6892: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6893: i64 = 0;
        let mut fx_6894: f64 = f64::NAN;
        let mut fh_6895: f64 = f64::NAN;
        let mut z_6896: i64 = 0;
        let mut i_3_9859: i64 = 0;
        sd_6893 = (if (k_6880.uW_.get() > 0.5) { 1 } else { (-1) });
        n_6884 = 0;;
        'l1: while (n_6884 < 4) {
            'c1: {
                p_6885 = self.g_FAR_6503.get(n_6884);;
                I_6886 = self.g_FI_6497.r().getf(p_6885[0]);;
                x_6887 = ((1.0 + ((((p_6885[3] - (S_6881.d[1].get() * p_6885[2])) % 168.0) + 168.0) % 168.0)) - 36.0);;
                y_6888 = (p_6885[1] + (m::sin(((k_6880.t_.get() * (0.21 + ((n_6884 as f64) * 0.05))) + ((n_6884 * 2) as f64))) * 1.2));;
                if (x_6887 > 127.0) {
                    break 'c1;
                }
                L_6889 = self.f_tone6_964(&k_6880, &S_6881, &Q_6882, &Q_6882.get(2), p_6885[4], 0.6);;
                q_6891 = self.f_mix_615(&k_6880.wt_.get(), &Q_6882.get(2), 0.25);;
                if (n_6884 < 3) {
                    i_6890 = 0;;
                    'l2: while (i_6890 < (9 + (n_6884 * 2))) {
                        self.f_spot_966(((x_6887 + vg(&([7.0, 24.0, 4.0]), n_6884)) - (((S_6881.d[71].get() * (i_6890 as f64)) * (i_6890 as f64)) * 0.04)), ((y_6888 + vg(&([7.0, 6.0, 5.0]), n_6884)) + (i_6890 as f64)), &q_6891, (((0.85 * (1.0 - ((i_6890 as f64) / ((11 + (n_6884 * 2)) as f64)))) * (0.75 + (0.25 * m::sin((((i_6890 as f64) * 1.4) - (k_6880.t_.get() * 5.0)))))) * al_6883));
                        i_6890 = i_6890 + 1;
                    }
                }
                wt_6892 = L_6889.get(2);;
                if (n_6884 < 3) {
                    i_3_9859 = 0;;
                    'l3: while (i_3_9859 < 3) {
                        fx_6894 = (x_6887 + vg(&(Arr::<[f64; 3]>::of(vec![[13.0, 16.0, 18.0], [6.0, 8.0, 9.0], [11.0, 14.0, 22.0]])).at(n_6884), i_3_9859));
                        fh_6895 = vg(&([5.0, 4.0, 3.0]), i_3_9859);
                        z_6896 = 0;;
                        'l4: while ((z_6896 as f64) < fh_6895) {
                            self.f_spot_966(fx_6894, ((y_6888 + vg(&([4.4, 3.8, 3.2]), n_6884)) - (z_6896 as f64)), &(if ((S_6881.d[26].get() > 0.5) && (z_6896 > 1)) { L_6889.get(5) } else { wt_6892.clone() }), al_6883);
                            if ((z_6896 as f64) < (fh_6895 - 2.0)) {
                                self.f_spot_966((fx_6894 + 1.0), ((y_6888 + vg(&([4.4, 3.8, 3.2]), n_6884)) - (z_6896 as f64)), &wt_6892, (0.9 * al_6883));
                            }
                            z_6896 = z_6896 + 1;
                        }
                        i_3_9859 = i_3_9859 + 1;
                    }
                }
                self.f_sail9_963(&I_6886, x_6887, y_6888, 22, &L_6889, sd_6893, S_6881.d[26].get(), al_6883);
                if ((n_6884 == 2) && (k_6880.dw_.get() < 0.9)) {
                    self.f_spot_966((x_6887 + 18.0), (y_6888 + 3.0), &Arr::of(vec![255.0, 208.0, 112.0]), ((1.0 - k_6880.dw_.get()) * al_6883));
                }
            }
            n_6884 = n_6884 + 1;
        }
    }

    fn f_cshade_954(&self, S_6708: &R<S8>, R_6709: &Arr<Arr<f64>>, y0_6710: i64, y1_6711: i64, lf_6712: f64, g_6713: &Arr<f64>) {
        let l_g_HID_6498 = self.g_HID_6498.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut f_6714: f64 = f64::NAN;
        let mut a_6715: R<S23> = <R<S23>>::u();
        let mut b_6716: R<S23> = <R<S23>>::u();
        let mut av_6717: Ta<f32> = <Ta<f32>>::u();
        let mut bv_6718: Ta<f32> = <Ta<f32>>::u();
        let mut aa_6719: Ta<f32> = <Ta<f32>>::u();
        let mut ba_6720: Ta<f32> = <Ta<f32>>::u();
        let mut i_6721: i64 = 0;
        let mut n_6722: i64 = 0;
        let mut j_6723: i64 = 0;
        let mut v_6724: f64 = f64::NAN;
        let mut z_6725: f64 = f64::NAN;
        let mut q_6726: Arr<f64> = <Arr<f64>>::u();
        let mut h_6727: f64 = f64::NAN;
        let mut x_6728: i64 = 0;
        let mut y_6729: i64 = 0;
        let mut dx_6730: f64 = f64::NAN;
        let mut dy_6731: f64 = f64::NAN;
        let mut a0_6732: f64 = f64::NAN;
        let mut a1_6733: f64 = f64::NAN;
        let mut a2_6734: f64 = f64::NAN;
        let mut fl_6735: bool = false;
        let mut lx_6736: f64 = f64::NAN;
        let mut ly_6737: f64 = f64::NAN;
        let mut h_2_9771: f64 = f64::NAN;
        f_6714 = m::min(1.0, (S_6708.d[30].get() / ((64 + 4) as f64)));
        a_6715 = S_6708.fA_.get();
        b_6716 = S_6708.fB_.get();
        av_6717 = a_6715.v_.get();
        bv_6718 = b_6716.v_.get();
        aa_6719 = a_6715.a_.get();
        ba_6720 = b_6716.a_.get();
        i_6721 = (y0_6710 * 128);
        n_6722 = (y1_6711 * 128);
        j_6723 = (i_6721 * 3);
        fl_6735 = (lf_6712 > 0.01);
        lx_6736 = S_6708.d[52].get();
        ly_6737 = S_6708.d[53].get();
        'l1: while (i_6721 < n_6722) {
            'c1: {
                if (l_g_HID_6498.geti(i_6721) != 0) {
                    break 'c1;
                }
                v_6724 = (aa_6719.get(i_6721) + ((ba_6720.get(i_6721) - aa_6719.get(i_6721)) * f_6714));;
                if (v_6724 < 0.03) {
                    break 'c1;
                }
                z_6725 = (av_6717.get(i_6721) + ((bv_6718.get(i_6721) - av_6717.get(i_6721)) * f_6714));;
                q_6726 = R_6709.get((i32f((z_6725 * 24.0)) | i32i(0)));;
                a0_6732 = q_6726.get(0);;
                a1_6733 = q_6726.get(1);;
                a2_6734 = q_6726.get(2);;
                if fl_6735 {
                    x_6728 = (i32i(i_6721) & i32i(127));;
                    y_6729 = (i32i(i_6721) >> (7 & 31));;
                    dx_6730 = ((x_6728 as f64) - lx_6736);;
                    dy_6731 = ((y_6729 as f64) - ly_6737);;
                    h_6727 = (1.0 - (((dx_6730 * dx_6730) + ((dy_6731 * dy_6731) * 1.6)) / 480.0));;
                    h_2_9771 = (if (h_6727 > 0.0) { (((h_6727 * h_6727) * lf_6712) * (0.35 + (0.95 * z_6725))) } else { 0.0 });;
                    if (h_2_9771 > 0.94) {
                        h_2_9771 = 0.94;;
                    }
                    a0_6732 = (a0_6732 + ((g_6713.get(0) - a0_6732) * h_2_9771));;
                    a1_6733 = (a1_6733 + ((g_6713.get(1) - a1_6733) * h_2_9771));;
                    a2_6734 = (a2_6734 + ((g_6713.get(2) - a2_6734) * h_2_9771));;
                }
                { let t0 = j_6723; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((a0_6732 - (l_g_fb_5.geti(j_6723) as f64)) * v_6724)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_6723 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((a1_6733 - (l_g_fb_5.geti((j_6723 + 1)) as f64)) * v_6724)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_6723 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((a2_6734 - (l_g_fb_5.geti((j_6723 + 2)) as f64)) * v_6724)); l_g_fb_5.set(t6, t8);  };
            }
            i_6721 = i_6721 + 1; j_6723 = (j_6723 + 3);;
        }
    }

    fn f_lum_601(&self, c_3876: &Arr<f64>) -> f64 {
        return ((((c_3876.get(0) * 0.3) + (c_3876.get(1) * 0.59)) + (c_3876.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3877: &R<S24>, hw_3878: [f64; 3], sky_3879: &Arr<Arr<f64>>, tones_3880: &Arr<Arr<f64>>) {
        let mut c_3881: Ta<f64> = <Ta<f64>>::u();
        let mut i_3882: i64 = 0;
        let mut n_3883: i64 = 0;
        let mut u_3884: f64 = f64::NAN;
        let mut k_3885: i64 = 0;
        let mut a_3886: Arr<f64> = <Arr<f64>>::u();
        let mut b_3887: Arr<f64> = <Arr<f64>>::u();
        let mut s_3888: f64 = f64::NAN;
        let mut g_3889: f64 = f64::NAN;
        let mut u_2_8859: f64 = f64::NAN;
        let mut u_4_8861: f64 = f64::NAN;
        let mut n_2_8863: i64 = 0;
        let mut n_3_8864: i64 = 0;
        c_3881 = f_3877.c_.get();
        i_3882 = 0;;
        'l1: while (i_3882 < 8) {
            if tones_3880.clone().some() {
                u_3884 = (((i_3882 as f64) / 7.0) * ((tones_3880.len() - 1) as f64));;
                k_3885 = (tones_3880.len() - 2).min(i64f(m::floor(u_3884)));;
                u_3884 = (u_3884 - (k_3885 as f64));;
                n_3883 = 0;;
                'l2: while (n_3883 < 3) {
                    c_3881.set(((i_3882 * 3) + n_3883), (tones_3880.at(k_3885).get(n_3883) + ((tones_3880.at((k_3885 + 1)).get(n_3883) - tones_3880.at(k_3885).get(n_3883)) * u_3884)));;
                    n_3883 = n_3883 + 1;
                }
            } else {
                n_2_8863 = 0;;
                'l3: while (n_2_8863 < 3) {
                    c_3881.set(((i_3882 * 3) + n_2_8863), (((vg(&self.g_RAMP_3707.at(0).at(i_3882), n_2_8863) * hw_3878[0]) + (vg(&self.g_RAMP_3707.at(1).at(i_3882), n_2_8863) * hw_3878[1])) + (vg(&self.g_RAMP_3707.at(2).at(i_3882), n_2_8863) * hw_3878[2])));;
                    n_2_8863 = n_2_8863 + 1;
                }
                if sky_3879.clone().some() {
                    a_3886 = sky_3879.get(0);;
                    b_3887 = sky_3879.get((sky_3879.len() - 1));;
                    f_3877.q_.r().set(0, c_3881.get((i_3882 * 3)));;
                    f_3877.q_.r().set(1, c_3881.get(((i_3882 * 3) + 1)));;
                    f_3877.q_.r().set(2, c_3881.get(((i_3882 * 3) + 2)));;
                    u_2_8859 = ((i_3882 as f64) / 7.0);;
                    g_3889 = (self.f_lum_601(&f_3877.q_.get()) / ((self.f_lum_601(&a_3886) * (1.0 - u_2_8859)) + (self.f_lum_601(&b_3887) * u_2_8859)));;
                    n_3_8864 = 0;;
                    'l4: while (n_3_8864 < 3) {
                        s_3888 = m::min(255.0, (((a_3886.get(n_3_8864) * (1.0 - u_2_8859)) + (b_3887.get(n_3_8864) * u_2_8859)) * g_3889));;
                        { let t0 = ((i_3882 * 3) + n_3_8864); let t1 = c_3881.get(t0); let t2 = (t1 + ((s_3888 - c_3881.get(((i_3882 * 3) + n_3_8864))) * f_3877.tint_.get())); c_3881.set(t0, t2);  };
                        n_3_8864 = n_3_8864 + 1;
                    }
                }
            }
            i_3882 = i_3882 + 1;
        }
        'l5: while (i_3882 < 11) {
            u_4_8861 = vg(&([0.5, 0.85, 1.0]), (i_3882 - 8));;
            c_3881.set((i_3882 * 3), (c_3881.get(21) + ((255.0 - c_3881.get(21)) * u_4_8861)));;
            c_3881.set(((i_3882 * 3) + 1), (c_3881.get(22) + ((251.0 - c_3881.get(22)) * u_4_8861)));;
            c_3881.set(((i_3882 * 3) + 2), (c_3881.get(23) + (((240.0 + (14.0 * hw_3878[2])) - c_3881.get(23)) * u_4_8861)));;
            i_3882 = i_3882 + 1;
        }
    }

    fn f_boil_600(&self, f_3843: &R<S24>, hw_3844: [f64; 3]) {
        let mut m_3845: R<S27> = <R<S27>>::u();
        let mut w_3846: f64 = f64::NAN;
        let mut h_3847: f64 = f64::NAN;
        let mut s_3848: f64 = f64::NAN;
        let mut A_3849: Ta<f32> = <Ta<f32>>::u();
        let mut H_3850: Ta<f32> = <Ta<f32>>::u();
        let mut U_3851: Ta<f32> = <Ta<f32>>::u();
        let mut r_3852: f64 = f64::NAN;
        let mut x_3853: i64 = 0;
        let mut y_3854: f64 = f64::NAN;
        let mut p_3855: f64 = f64::NAN;
        let mut q_3856: f64 = f64::NAN;
        let mut X_3857: f64 = f64::NAN;
        let mut Y_3858: f64 = f64::NAN;
        let mut i_3859: i64 = 0;
        let mut j_3860: i64 = 0;
        let mut u_3861: f64 = f64::NAN;
        let mut v_3862: f64 = f64::NAN;
        let mut a_3863: f64 = f64::NAN;
        let mut b_3864: f64 = f64::NAN;
        let mut c_3865: f64 = f64::NAN;
        let mut d_3866: f64 = f64::NAN;
        let mut e_3867: f64 = f64::NAN;
        let mut t_3868: f64 = f64::NAN;
        let mut fx_3869: f64 = f64::NAN;
        let mut fy_3870: f64 = f64::NAN;
        let mut ax_3871: f64 = f64::NAN;
        let mut ay_3872: f64 = f64::NAN;
        let mut hu_3873: f64 = f64::NAN;
        let mut hd_3874: f64 = f64::NAN;
        let mut g_3875: f64 = f64::NAN;
        let mut q_2_8846: f64 = f64::NAN;
        m_3845 = f_3843.m_.get();
        w_3846 = m_3845.w_.get();
        h_3847 = m_3845.h_.get();
        s_3848 = (w_3846 + 2.0);
        A_3849 = m_3845.A_.get();
        H_3850 = m_3845.H_.get();
        U_3851 = m_3845.U_.get();
        r_3852 = f_3843.row_.get();
        t_3868 = (f_3843.t_.get() + f_3843.id_.get());
        fx_3869 = (0.17 / m_3845.sx_.get());
        fy_3870 = (0.17 / m_3845.sy_.get());
        ax_3871 = (2.5 * m_3845.sx_.get());
        ay_3872 = (2.1 * m_3845.sy_.get());
        hu_3873 = hw_3844[1];
        hd_3874 = (hw_3844[0] + hw_3844[2]);
        y_3854 = (if tr(f_3843.fresh_.get()) { 0.0 } else { r_3852 });;
        'l1: while (y_3854 < h_3847) {
            g_3875 = (1.0 - ((0.6 * y_3854) / h_3847));;
            x_3853 = 0;;
            'l2: while ((x_3853 as f64) < w_3846) {
                'c2: {
                    p_3855 = ((y_3854 * w_3846) + (x_3853 as f64));;
                    q_3856 = ((((y_3854 + 1.0) * s_3848) + (x_3853 as f64)) + 1.0);;
                    if (((((A_3849.getf(q_3856) + A_3849.getf((q_3856 - 1.0))) + A_3849.getf((q_3856 + 1.0))) + A_3849.getf((q_3856 - s_3848))) + A_3849.getf((q_3856 + s_3848))) == 0.0) {
                        m_3845.a_.r().setif(p_3855, 0);;
                        break 'c2;
                    }
                    X_3857 = (((x_3853 + 1) as f64) + ((self.f_nz_591(((x_3853 as f64) * fx_3869), ((y_3854 * fy_3870) + (t_3868 * 0.1))) * ax_3871) * g_3875));;
                    Y_3858 = ((y_3854 + 1.0) + ((self.f_nz_591((((x_3853 as f64) * fx_3869) + 31.0), (((y_3854 * fy_3870) + (t_3868 * 0.13)) + 9.0)) * ay_3872) * g_3875));;
                    if (X_3857 < 1.0) {
                        X_3857 = 1.0;;
                    } else {
                        if (X_3857 > w_3846) {
                            X_3857 = w_3846;;
                        }
                    }
                    if (Y_3858 < 1.0) {
                        Y_3858 = 1.0;;
                    } else {
                        if (Y_3858 > h_3847) {
                            Y_3858 = h_3847;;
                        }
                    }
                    i_3859 = (i32f(X_3857) | i32i(0));;
                    j_3860 = (i32f(Y_3858) | i32i(0));;
                    u_3861 = (X_3857 - (i_3859 as f64));;
                    v_3862 = (Y_3858 - (j_3860 as f64));;
                    q_2_8846 = (((j_3860 as f64) * s_3848) + (i_3859 as f64));;
                    a_3863 = ((A_3849.getf(q_2_8846) * (1.0 - u_3861)) * (1.0 - v_3862));;
                    b_3864 = ((A_3849.getf((q_2_8846 + 1.0)) * u_3861) * (1.0 - v_3862));;
                    c_3865 = ((A_3849.getf((q_2_8846 + s_3848)) * (1.0 - u_3861)) * v_3862);;
                    d_3866 = ((A_3849.getf(((q_2_8846 + s_3848) + 1.0)) * u_3861) * v_3862);;
                    e_3867 = (((a_3863 + b_3864) + c_3865) + d_3866);;
                    if (e_3867 < 0.05) {
                        m_3845.a_.r().setif(p_3855, 0);;
                        break 'c2;
                    }
                    m_3845.a_.r().setf(p_3855, (if (e_3867 > 0.72) { 1.0 } else { ((e_3867 - 0.05) * 1.49) }));;
                    m_3845.t_.r().setf(p_3855, (((((((H_3850.getf(q_2_8846) * a_3863) + (H_3850.getf((q_2_8846 + 1.0)) * b_3864)) + (H_3850.getf((q_2_8846 + s_3848)) * c_3865)) + (H_3850.getf(((q_2_8846 + s_3848) + 1.0)) * d_3866)) * hd_3874) + (((((U_3851.getf(q_2_8846) * a_3863) + (U_3851.getf((q_2_8846 + 1.0)) * b_3864)) + (U_3851.getf((q_2_8846 + s_3848)) * c_3865)) + (U_3851.getf(((q_2_8846 + s_3848) + 1.0)) * d_3866)) * hu_3873)) / e_3867));;
                }
                x_3853 = x_3853 + 1;
            }
            y_3854 = (y_3854 + ((if tr(f_3843.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3843.row_.set(((r_3852 + 1.0) % 3.0));;
        f_3843.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3890: &R<S24>, x_3891: i64) -> f64 {
        return f_3890.ground_.get();
    }

    fn f_rain_604(&self, f_3892: &R<S24>, buf_3893: &Ta<u8>, bw_3894: f64, bh_3895: f64, X_3896: i64, mask_3897: &Arr<f64>) {
        let mut m_3898: R<S27> = <R<S27>>::u();
        let mut R_3899: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3900: i64 = 0;
        let mut x_3901: i64 = 0;
        let mut y_3902: f64 = f64::NAN;
        let mut r_3903: [f64; 4] = <[f64; 4]>::u();
        let mut a_3904: f64 = f64::NAN;
        let mut e_3905: f64 = f64::NAN;
        let mut j_3906: f64 = f64::NAN;
        let mut d_3907: i64 = 0;
        let mut xs_3908: i64 = 0;
        let mut x0_3909: f64 = f64::NAN;
        let mut x1_3910: f64 = f64::NAN;
        let mut sl_3911: f64 = f64::NAN;
        let mut n_3912: f64 = f64::NAN;
        let mut c_3913: Ta<f64> = <Ta<f64>>::u();
        let mut K_3914: f64 = f64::NAN;
        m_3898 = f_3892.m_.get();
        R_3899 = m_3898.rn_.get();
        c_3913 = f_3892.c_.get();
        K_3914 = (148.0 * m_3898.sx_.get());
        i_3900 = 0;;
        'l1: while (i_3900 < R_3899.len()) {
            r_3903 = R_3899.get(i_3900);;
            x0_3909 = ((if m_3898.fl_.get() { (((148 - 10) as f64) - r_3903[1]) } else { (r_3903[0] + 10.0) }) * m_3898.sx_.get());;
            x1_3910 = ((if m_3898.fl_.get() { (((148 - 10) as f64) - r_3903[0]) } else { (r_3903[1] + 10.0) }) * m_3898.sx_.get());;
            sl_3911 = (((if m_3898.fl_.get() { (-1) } else { 1 }) as f64) * r_3903[3]);;
            x_3901 = i64f(m::ceil(x0_3909));;
            'l2: while (((x_3901 as f64) < x1_3910) && ((x_3901 as f64) < K_3914)) {
                'c2: {
                    if (m_3898.by_.r().geti(x_3901) < 0) {
                        break 'c2;
                    }
                    e_3905 = ((m::min(m::min(1.0, ((((x_3901 as f64) - x0_3909) + 1.0) / (7.0 * m_3898.sx_.get()))), ((x1_3910 - (x_3901 as f64)) / (7.0 * m_3898.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3901 as f64) * 0.23) / m_3898.sx_.get()) + 7.0), ((f_3892.t_.get() * 0.14) + ((i_3900 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3901 as f64) * 0.7), ((f_3892.t_.get() * 0.3) + 20.0))))) * f_3892.rain_.get());;
                    if (e_3905 <= 0.02) {
                        break 'c2;
                    }
                    y_3902 = (m_3898.Y_.get() + (m_3898.by_.r().geti(x_3901) as f64));;
                    n_3912 = m::min((r_3903[2] * m_3898.sy_.get()), ((self.f_gnd_603_0(&f_3892, (x_3901 + X_3896)) - y_3902) + 1.0));;
                    d_3907 = 0;;
                    'l3: while ((d_3907 as f64) < n_3912) {
                        'c3: {
                            xs_3908 = ((X_3896 + x_3901) - i64f(m::round(((((y_3902 + (d_3907 as f64)) - m_3898.Y_.get()) - (26.0 * m_3898.sy_.get())) * sl_3911))));;
                            if (((((((xs_3908 as f64) < f_3892.x0_.get()) || ((xs_3908 as f64) >= f_3892.x1_.get())) || ((y_3902 + (d_3907 as f64)) < f_3892.y0_.get())) || ((y_3902 + (d_3907 as f64)) >= f_3892.y1_.get())) || ((y_3902 + (d_3907 as f64)) >= bh_3895)) || (mask_3897.clone().some() && !tr(mask_3897.getf((((y_3902 + (d_3907 as f64)) * bw_3894) + (xs_3908 as f64)))))) {
                                break 'c3;
                            }
                            a_3904 = (e_3905 * (1.0 - ((d_3907 as f64) / n_3912)));;
                            j_3906 = ((((y_3902 + (d_3907 as f64)) * bw_3894) + (xs_3908 as f64)) * 3.0);;
                            { let t0 = j_3906; let t1 = buf_3893.getif(t0); let t2 = ((t1 as f64) + ((c_3913.get(6) - (buf_3893.getif(j_3906) as f64)) * a_3904)); buf_3893.setf(t0, t2);  };
                            { let t3 = (j_3906 + 1.0); let t4 = buf_3893.getif(t3); let t5 = ((t4 as f64) + ((c_3913.get(7) - (buf_3893.getif((j_3906 + 1.0)) as f64)) * a_3904)); buf_3893.setf(t3, t5);  };
                            { let t6 = (j_3906 + 2.0); let t7 = buf_3893.getif(t6); let t8 = ((t7 as f64) + ((c_3913.get(8) - (buf_3893.getif((j_3906 + 2.0)) as f64)) * a_3904)); buf_3893.setf(t6, t8);  };
                        }
                        d_3907 = d_3907 + 1;
                    }
                }
                x_3901 = x_3901 + 1;
            }
            i_3900 = i_3900 + 1;
        }
    }

    fn f_R_607(&self, sd_3921: f64, r_3932: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3921, (50 + { let o_ = r_3932.get(); r_3932.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3946: i64, y_3947: f64, a_3948: f64, f_3915: &R<S24>) {
        if (f_3915.pn_.get() < 200.0) {
            f_3915.pp_.r().setif((f_3915.pn_.get() * 2.0), x_3946);;
            f_3915.pp_.r().setf(((f_3915.pn_.get() * 2.0) + 1.0), y_3947);;
            { let t0 = f_3915.pa_.get(); let t2 = {  let t1 = f_3915.pn_.get(); let n_ = t1 + 1.0; f_3915.pn_.set(n_); t1 }; let t3 = a_3948; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3915: &R<S24>, X_3916: i64, bw_3917: f64, bh_3918: f64, mask_3919: &Arr<f64>) {
        let mut m_3920: R<S27> = <R<S27>>::u();
        let mut sd_3921: f64 = f64::NAN;
        let mut i_3922: i64 = 0;
        let mut k_3923: i64 = 0;
        let mut x_3924: i64 = 0;
        let mut y_3925: f64 = f64::NAN;
        let mut y0_3926: f64 = f64::NAN;
        let mut g_3927: f64 = f64::NAN;
        let mut n_3928: i64 = 0;
        let mut d_3929: i64 = 0;
        let mut v_3930: f64 = f64::NAN;
        let mut run_3931: f64 = f64::NAN;
        let r_3932 = Cell::new(0);
        let mut bn_3933: i64 = 0;
        let mut bx_3934: f64 = f64::NAN;
        let mut by_3935: f64 = f64::NAN;
        let mut len_3936: f64 = f64::NAN;
        let mut ok_3937: i64 = 0;
        let mut S_3938: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3939: i64 = 0;
        let mut best_3940: i64 = 0;
        let mut bo_3941: f64 = f64::NAN;
        let mut xx_3942: f64 = f64::NAN;
        let mut lean_3943: f64 = f64::NAN;
        let mut lean_2_8882: f64 = f64::NAN;
        let mut run_2_8883: i64 = 0;
        let mut x_3_8885: i64 = 0;
        let mut k_3_8887: i64 = 0;
        let mut k_4_8888: f64 = f64::NAN;
        let mut k_5_8889: i64 = 0;
        let mut k_6_8890: i64 = 0;
        let mut k_7_8891: i64 = 0;
        let mut y0_3_8893: f64 = f64::NAN;
        let mut g_3_8895: f64 = f64::NAN;
        let mut n_3_8897: f64 = f64::NAN;
        let mut y_3_8900: f64 = f64::NAN;
        let mut y_4_8901: i64 = 0;
        let mut v_3_8903: f64 = f64::NAN;
        let mut v_4_8904: f64 = f64::NAN;
        let mut xx_2_8905: f64 = f64::NAN;
        let mut d_2_8906: i64 = 0;
        let mut i_3_8908: i64 = 0;
        let mut bn_3_8910: i64 = 0;
        m_3920 = f_3915.m_.get();
        sd_3921 = ((f_3915.id_.get() + (f_3915.storm_.get() * 31.0)) + (f_3915.nb_.get() * 7.0));
        r_3932.set(0);
        S_3938 = Arr::<[f64; 3]>::of(vec![]);
        best_3940 = (-1);
        bo_3941 = -1.0;
        f_3915.pn_.set(0.0);;
        f_3915.bid_.set(f_3915.nb_.get());;
        lean_3943 = ((f_3915.free_.get()[0] + f_3915.free_.get()[1]) / 2.0);;
        run_3931 = (((f_3915.free_.get()[1] - f_3915.free_.get()[0]) * 0.5) + 6.0);;
        tr_3939 = 0;;
        'l1: while (tr_3939 < 18) {
            'c1: {
                x_3924 = i64f(m::round((lean_3943 + (((self.f_R_607(sd_3921, &r_3932) * 2.0) - 1.0) * run_3931))));;
                if (((x_3924 as f64) < (f_3915.x0_.get() + 4.0)) || ((x_3924 as f64) > (f_3915.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3923 = (x_3924 - X_3916);;
                if (((k_3923 < 0) || ((k_3923 as f64) >= m_3920.w_.get())) || (m_3920.by_.r().geti(k_3923) < 0)) {
                    break 'c1;
                }
                y0_3926 = (m_3920.Y_.get() + (m_3920.by_.r().geti(k_3923) as f64));;
                g_3927 = self.f_gnd_603_0(&f_3915, x_3924);;
                ok_3937 = { let a_ = 0; n_3928 = a_; a_ };;
                y_3925 = y0_3926;;
                'l2: while (y_3925 < g_3927) {
                    n_3928 = n_3928 + 1;
                    if (!mask_3919.clone().some() || ((tr(mask_3919.getf(((y_3925 * bw_3917) + (x_3924 as f64)))) && tr(mask_3919.getf((((y_3925 * bw_3917) + (x_3924 as f64)) + 2.0)))) && tr(mask_3919.getf((((y_3925 * bw_3917) + (x_3924 as f64)) - 2.0))))) {
                        ok_3937 = ok_3937 + 1;
                    }
                    y_3925 = y_3925 + 1.0;
                }
                if (n_3928 < 4) {
                    break 'c1;
                }
                v_3930 = (((((ok_3937 as f64) / (n_3928 as f64)) + (0.35 * m::min(1.0, (((m_3920.by_.r().geti(k_3923) - m_3920.ty_.r().geti(k_3923)) as f64) / (17.0 * m_3920.sy_.get()))))) - ((0.25 * m::abs(((x_3924 as f64) - f_3915.px_.get()))) / (f_3915.x1_.get() - f_3915.x0_.get()))) + (0.1 * self.f_R_607(sd_3921, &r_3932)));;
                if ((((ok_3937 as f64) / (n_3928 as f64)) > 0.6) && (v_3930 > bo_3941)) {
                    bo_3941 = v_3930;;
                    best_3940 = x_3924;;
                }
            }
            tr_3939 = tr_3939 + 1;
        }
        if (best_3940 < 0) {
            return;
        }
        x_3_8885 = best_3940;;
        k_3_8887 = (x_3_8885 - X_3916);;
        y0_3_8893 = (m_3920.Y_.get() + (m_3920.by_.r().geti(k_3_8887) as f64));;
        g_3_8895 = self.f_gnd_603_0(&f_3915, x_3_8885);;
        f_3915.bx_.set((x_3_8885 as f64));;
        f_3915.by_.set(y0_3_8893);;
        n_3_8897 = (g_3_8895 - y0_3_8893);;
        lean_2_8882 = ((self.f_R_607(sd_3921, &r_3932) - 0.5) * 0.7);;
        v_3_8903 = 0.0;;
        run_2_8883 = 0;;
        xx_3942 = (x_3_8885 as f64);;
        d_3929 = (if (self.f_R_607(sd_3921, &r_3932) < 0.5) { (-1) } else { 1 });;
        y_3_8900 = (y0_3_8893 - 3.0);;
        'l3: while (y_3_8900 < g_3_8895) {
            if ({ let o_ = run_2_8883; run_2_8883 = o_ - 1; o_ } <= 0) {
                d_3929 = (if (m::abs((xx_3942 - (x_3_8885 as f64))) > (3.0 + (n_3_8897 * 0.2))) { (if (xx_3942 > (x_3_8885 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3921, &r_3932) < 0.72) { (-d_3929) } else { d_3929 }) });;
                k_4_8888 = self.f_R_607(sd_3921, &r_3932);;
                v_3_8903 = (((d_3929 as f64) * (if (k_4_8888 < 0.3) { 0.2 } else { (if (k_4_8888 < 0.65) { 0.5 } else { (if (k_4_8888 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8882);;
                run_2_8883 = (if ((v_3_8903 * v_3_8903) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3921, &r_3932) * 3.6)))) });;
            }
            i_3922 = i64f(m::round(xx_3942));;
            xx_3942 = self.f_cl_590_3((xx_3942 + v_3_8903), (f_3915.x0_.get() + 1.0), (f_3915.x1_.get() - 2.0));;
            k_5_8889 = i64f(m::round(xx_3942));;
            self.f_put_606(i_3922, y_3_8900, (if (y_3_8900 < y0_3_8893) { (0.35 + (0.2 * ((y_3_8900 - y0_3_8893) + 3.0))) } else { 1.0 }), &f_3915);
            if ((k_5_8889 - i_3922).abs() > 1) {
                bn_3933 = (i_3922 + (if (k_5_8889 > i_3922) { 1 } else { (-1) }));;
                'l4: while (bn_3933 != k_5_8889) {
                    self.f_put_606(bn_3933, y_3_8900, (if (y_3_8900 < y0_3_8893) { 0.4 } else { 1.0 }), &f_3915);
                    bn_3933 = (bn_3933 + (if (k_5_8889 > i_3922) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3938.push([(i_3922 as f64), y_3_8900, v_3_8903]);
            y_3_8900 = y_3_8900 + 1.0;
        }
        bn_3_8910 = (if (n_3_8897 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3921, &r_3932) * 2.99)))) });;
        i_3_8908 = 0;;
        'l5: while (i_3_8908 < bn_3_8910) {
            'c5: {
                k_6_8890 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8908 as f64) + (self.f_R_607(sd_3921, &r_3932) * 0.8))) / (bn_3_8910 as f64))) * n_3_8897))));;
                if (k_6_8890 >= (S_3938.len() - 2)) {
                    break 'c5;
                }
                bx_3934 = S_3938.at(k_6_8890)[0];;
                by_3935 = S_3938.at(k_6_8890)[1];;
                d_2_8906 = (if ((i_3_8908 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3921, 3) < 0.5) {
                    d_2_8906 = (-d_2_8906);;
                }
                len_3936 = m::min(((g_3_8895 - 1.0) - by_3935), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3921, &r_3932))) * n_3_8897)))) as f64));;
                v_4_8904 = ((d_2_8906 as f64) * (0.8 + (self.f_R_607(sd_3921, &r_3932) * 0.7)));;
                xx_2_8905 = (bx_3934 + (d_2_8906 as f64));;
                y_4_8901 = 1;;
                'l6: while ((y_4_8901 as f64) <= len_3936) {
                    self.f_put_606(i64f(m::round(xx_2_8905)), (by_3935 + (y_4_8901 as f64)), (0.72 - ((0.5 * (y_4_8901 as f64)) / len_3936)), &f_3915);
                    k_7_8891 = i64f(m::round(xx_2_8905));;
                    xx_2_8905 = (xx_2_8905 + (v_4_8904 * (0.45 + (1.0 * self.f_R_607(sd_3921, &r_3932)))));;
                    if ((((i64f(m::round(xx_2_8905)) - k_7_8891)).abs() > 1) && ((y_4_8901 as f64) < len_3936)) {
                        self.f_put_606((k_7_8891 + d_2_8906), (by_3935 + (y_4_8901 as f64)), (0.66 - ((0.5 * (y_4_8901 as f64)) / len_3936)), &f_3915);
                    }
                    y_4_8901 = y_4_8901 + 1;
                }
            }
            i_3_8908 = i_3_8908 + 1;
        }
    }

    fn f_dot_609(&self, x_3969: i64, y_3970: i64, r_3971: f64, g_3972: f64, bl_3973: f64, a_3974: f64, f_3949: &R<S24>, bh_3952: f64, mask_3955: &Arr<f64>, bw_3951: f64, buf_3950: &Ta<u8>) {
        let mut j_7609: f64 = f64::NAN;
        if ((((((x_3969 as f64) < f_3949.x0_.get()) || ((x_3969 as f64) >= f_3949.x1_.get())) || ((y_3970 as f64) < f_3949.y0_.get())) || ((y_3970 as f64) >= bh_3952)) || (mask_3955.clone().some() && !tr(mask_3955.getf((((y_3970 as f64) * bw_3951) + (x_3969 as f64)))))) {
            return;
        }
        j_7609 = ((((y_3970 as f64) * bw_3951) + (x_3969 as f64)) * 3.0);;
        { let t0 = j_7609; let t1 = buf_3950.getif(t0); let t2 = ((t1 as f64) + ((r_3971 - (buf_3950.getif(j_7609) as f64)) * a_3974)); buf_3950.setf(t0, t2);  };
        { let t3 = (j_7609 + 1.0); let t4 = buf_3950.getif(t3); let t5 = ((t4 as f64) + ((g_3972 - (buf_3950.getif((j_7609 + 1.0)) as f64)) * a_3974)); buf_3950.setf(t3, t5);  };
        { let t6 = (j_7609 + 2.0); let t7 = buf_3950.getif(t6); let t8 = ((t7 as f64) + ((bl_3973 - (buf_3950.getif((j_7609 + 2.0)) as f64)) * a_3974)); buf_3950.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3949: &R<S24>, buf_3950: &Ta<u8>, bw_3951: f64, bh_3952: f64, X_3953: i64, hw_3954: [f64; 3], mask_3955: &Arr<f64>) {
        let mut i_3956: i64 = 0;
        let mut x_3957: i64 = 0;
        let mut y_3958: i64 = 0;
        let mut a_3959: f64 = f64::NAN;
        let mut k_3961: i64 = 0;
        let mut b_3962: f64 = f64::NAN;
        let mut core_3963: f64 = f64::NAN;
        let mut hr_3964: f64 = f64::NAN;
        let mut hg_3965: i64 = 0;
        let mut hb_3966: f64 = f64::NAN;
        let mut q_3967: f64 = f64::NAN;
        let mut q_2_8918: f64 = f64::NAN;
        b_3962 = f_3949.bolt_.get();
        core_3963 = m::min(1.0, (b_3962 * 1.25));
        hr_3964 = (210.0 + (45.0 * hw_3954[1]));
        hg_3965 = 200;
        hb_3966 = (255.0 - (40.0 * hw_3954[1]));
        if !same(f_3949.bid_.get(), f_3949.nb_.get()) {
            self.f_forge_605(&f_3949, X_3953, bw_3951, bh_3952, &mask_3955);
        }
        k_3961 = 0;;
        'l1: while (k_3961 < 2) {
            i_3956 = 0;;
            'l2: while ((i_3956 as f64) < f_3949.pn_.get()) {
                x_3957 = f_3949.pp_.r().geti((i_3956 * 2));;
                y_3958 = f_3949.pp_.r().geti(((i_3956 * 2) + 1));;
                a_3959 = f_3949.pa_.r().get(i_3956);;
                if !(k_3961 != 0) {
                    q_3967 = (((0.3 * b_3962) * a_3959) * a_3959);;
                    if (q_3967 > 0.02) {
                        self.f_dot_609((x_3957 - 1), y_3958, hr_3964, (hg_3965 as f64), hb_3966, q_3967, &f_3949, bh_3952, &mask_3955, bw_3951, &buf_3950);
                        self.f_dot_609((x_3957 + 1), y_3958, hr_3964, (hg_3965 as f64), hb_3966, q_3967, &f_3949, bh_3952, &mask_3955, bw_3951, &buf_3950);
                    }
                } else {
                    q_2_8918 = self.f_cl_590_0(((b_3962 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3957, y_3958, (hr_3964 + ((255.0 - hr_3964) * q_2_8918)), ((hg_3965 as f64) + (((254 - hg_3965) as f64) * q_2_8918)), (hb_3966 + ((246.0 - hb_3966) * q_2_8918)), (core_3963 * a_3959), &f_3949, bh_3952, &mask_3955, bw_3951, &buf_3950);
                }
                i_3956 = i_3956 + 1;
            }
            k_3961 = k_3961 + 1;
        }
    }

    fn f_draw_610(&self, f_3975: &R<S24>, buf_3976: &Ta<u8>, bw_3977: f64, bh_3978: f64, hw_3979: [f64; 3], sky_3980: &Arr<Arr<f64>>, tones_3981: &Arr<Arr<f64>>, mask_3982: &Arr<f64>) {
        let mut m_3983: R<S27> = <R<S27>>::u();
        let mut c_3984: Ta<f64> = <Ta<f64>>::u();
        let mut w_3985: f64 = f64::NAN;
        let mut h_3986: f64 = f64::NAN;
        let mut X_3987: i64 = 0;
        let mut Y_3988: f64 = f64::NAN;
        let mut x_3989: f64 = f64::NAN;
        let mut y_3990: i64 = 0;
        let mut p_3991: f64 = f64::NAN;
        let mut a_3992: f64 = f64::NAN;
        let mut v_3993: f64 = f64::NAN;
        let mut g_3994: f64 = f64::NAN;
        let mut i_3995: i64 = 0;
        let mut j_3996: f64 = f64::NAN;
        let mut k_3997: f64 = f64::NAN;
        let mut q_3998: f64 = f64::NAN;
        let mut n_3999: f64 = f64::NAN;
        let mut H_4000: f64 = f64::NAN;
        let mut xa_4001: f64 = f64::NAN;
        let mut xb_4002: f64 = f64::NAN;
        let mut F_4003: f64 = f64::NAN;
        let mut e_4004: i64 = 0;
        let mut Z_4005: f64 = f64::NAN;
        let mut E_4006: R<S28> = <R<S28>>::u();
        let mut L_4007: f64 = f64::NAN;
        let mut M_4008: f64 = f64::NAN;
        let mut R_4009: f64 = f64::NAN;
        let mut lv_4010: f64 = f64::NAN;
        let mut hz_4011: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8920: f64 = f64::NAN;
        let mut R_2_8921: f64 = f64::NAN;
        let mut x_3_8924: f64 = f64::NAN;
        let mut x_4_8925: f64 = f64::NAN;
        let mut v_3_8927: f64 = f64::NAN;
        let mut v_4_8928: f64 = f64::NAN;
        let mut v_5_8929: f64 = f64::NAN;
        let mut v_6_8930: f64 = f64::NAN;
        let mut v_7_8931: f64 = f64::NAN;
        let mut v_8_8932: f64 = f64::NAN;
        let mut y_3_8934: f64 = f64::NAN;
        let mut y_4_8935: f64 = f64::NAN;
        let mut E_2_8937: R<S28> = <R<S28>>::u();
        let mut q_2_8938: f64 = f64::NAN;
        let mut p_3_8940: f64 = f64::NAN;
        let mut j_3_8943: f64 = f64::NAN;
        let mut i_3_8947: f64 = f64::NAN;
        m_3983 = f_3975.m_.get();
        c_3984 = f_3975.c_.get();
        e_4004 = 0;
        Z_4005 = m::min(1.0, (f_3975.sl_.get() * 7.0));
        lv_4010 = f_3975.levels_.get();
        if (!tr(f_3975.on_.get()) || !m_3983.clone().some()) {
            return;
        }
        w_3985 = m_3983.w_.get();;
        h_3986 = m_3983.h_.get();;
        L_4007 = m_3983.L_.r().get(0);;
        M_4008 = m_3983.L_.r().get(1);;
        X_3987 = i64f(m::round(f_3975.X_.get()));;
        Y_3988 = m_3983.Y_.get();;
        self.f_ramp_602(&f_3975, hw_3979, &sky_3980, &tones_3981);
        self.f_boil_600(&f_3975, hw_3979);
        hz_4011 = (if sky_3980.clone().some() { sky_3980.get((sky_3980.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3975.rain_.get() > 0.0) {
            self.f_rain_604(&f_3975, &buf_3976, bw_3977, bh_3978, X_3987, &mask_3982);
        }
        F_4003 = f_3975.flash_.get();;
        if (F_4003 > 0.01) {
            R_4009 = ((15.0 * m_3983.sx_.get()) + 2.0);;
            x_3989 = (-L_4007);;
            'l1: while (x_3989 < (w_3985 + M_4008)) {
                v_3993 = (((x_3989 + (X_3987 as f64)) - f_3975.fx_.get()) / R_4009);;
                m_3983.gx_.r().setf((x_3989 + 50.0), m::exp(((-v_3993) * v_3993)));;
                x_3989 = x_3989 + 1.0;
            }
            R_2_8921 = ((10.0 * m_3983.sy_.get()) + 1.5);;
            y_3990 = 0;;
            'l2: while ((y_3990 as f64) < h_3986) {
                v_3_8927 = ((((y_3990 as f64) + Y_3988) - f_3975.fy_.get()) / R_2_8921);;
                if (v_3_8927 > 0.0) {
                    v_3_8927 = (v_3_8927 * 1.15);;
                }
                m_3983.gy_.r().set(y_3990, m::exp(((-v_3_8927) * v_3_8927)));;
                y_3990 = y_3990 + 1;
            }
        } else {
            F_4003 = 0.0;;
        }
        xa_4001 = m::max((-L_4007), (f_3975.x0_.get() - (X_3987 as f64)));;
        xb_4002 = m::min((w_3985 + M_4008), (f_3975.x1_.get() - (X_3987 as f64)));;
        y_3_8934 = m::max(0.0, (f_3975.y0_.get() - Y_3988));;
        'l3: while (((y_3_8934 < h_3986) && ((y_3_8934 + Y_3988) < f_3975.y1_.get())) && ((y_3_8934 + Y_3988) < bh_3978)) {
            H_4000 = (if hz_4011.clone().some() { (f_3975.haze_.get() * self.f_cl_590_0(((y_3_8934 - (20.0 * m_3983.sy_.get())) / (14.0 * m_3983.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8924 = xa_4001;;
            'l4: while (x_3_8924 < xb_4002) {
                'c4: {
                    e_2_8920 = 0.0;;
                    if ((x_3_8924 < 0.0) || (x_3_8924 >= w_3985)) {
                        E_4006 = m_3983.en_.r().get((if (x_3_8924 < 0.0) { 0 } else { 1 }));;
                        q_3998 = (if (x_3_8924 < 0.0) { (((y_3_8934 * L_4007) - 1.0) - x_3_8924) } else { (((y_3_8934 * M_4008) + x_3_8924) - w_3985) });;
                        if (E_4006.k_.r().getf(q_3998) == 0.0) {
                            break 'c4;
                        }
                        p_3991 = (E_4006.p_.r().getif(q_3998) as f64);;
                        a_3992 = (m_3983.a_.r().getf(p_3991) * E_4006.k_.r().getf(q_3998));;
                        e_2_8920 = E_4006.m_.r().getf((if (x_3_8924 < 0.0) { (-1.0 - x_3_8924) } else { (x_3_8924 - w_3985) }));;
                    } else {
                        p_3991 = ((y_3_8934 * w_3985) + x_3_8924);;
                        a_3992 = m_3983.a_.r().getf(p_3991);;
                        if (Z_4005 > 0.0) {
                            a_3992 = (a_3992 * (1.0 - (Z_4005 * m_3983.F_.r().getf(p_3991))));;
                            if (x_3_8924 < 3.0) {
                                p_3991 = (p_3991 + (3.0 - x_3_8924));;
                            } else {
                                if (x_3_8924 > (w_3985 - 4.0)) {
                                    p_3991 = (p_3991 - ((x_3_8924 - w_3985) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3992 == 0.0) {
                        break 'c4;
                    }
                    j_3996 = ((((y_3_8934 + Y_3988) * bw_3977) + x_3_8924) + (X_3987 as f64));;
                    if (mask_3982.clone().some() && !tr(mask_3982.getf(j_3996))) {
                        break 'c4;
                    }
                    v_4_8928 = (m_3983.t_.r().getf(p_3991) * 7.4);;
                    if (e_2_8920 != 0.0) {
                        v_4_8928 = (v_4_8928 + ((E_4006.v_.r().getf(q_3998) - v_4_8928) * e_2_8920));;
                    }
                    g_3994 = 0.0;;
                    if (F_4003 > 0.0) {
                        g_3994 = (m_3983.gx_.r().getf((x_3_8924 + 50.0)) * m_3983.gy_.r().getf(y_3_8934));;
                        v_4_8928 = (v_4_8928 + ((F_4003 * ((g_3994 * (2.1 + (0.5 * v_4_8928))) + 0.45)) * (if tr(lv_4010) { 0.55 } else { 1.0 })));;
                        g_3994 = (g_3994 * (F_4003 * 0.35));;
                    }
                    if tr(lv_4010) {
                        if (a_3992 < 0.5) {
                            break 'c4;
                        }
                        a_3992 = 1.0;;
                        v_5_8929 = ((((i64f(m::floor(((v_4_8928 / 8.0) * lv_4010))) as f64) + 0.5) / lv_4010) * 7.99);;
                        if ((v_5_8929 > 7.99) && (F_4003 == 0.0)) {
                            v_5_8929 = 7.99;;
                        }
                        k_3997 = (v_5_8929 - ((i32f(v_5_8929) | i32i(0)) as f64));;
                        i_3995 = (i32f(v_5_8929) | i32i(0));;
                    } else {
                        i_3995 = (i32f(v_4_8928) | i32i(0));;
                        v_4_8928 = (v_4_8928 - (i_3995 as f64));;
                        k_3997 = (if (i_3995 > 6) { v_4_8928 } else { (if (v_4_8928 > 0.68) { ((v_4_8928 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3995 > 7) && (F_4003 == 0.0)) {
                        i_3995 = 7;;
                        k_3997 = 0.0;;
                    } else {
                        if (i_3995 > 8) {
                            i_3995 = 9;;
                            k_3997 = 0.0;;
                        }
                    }
                    q_3998 = ((i_3995 * 3) as f64);;
                    j_3996 = (j_3996 * 3.0);;
                    n_3999 = (H_4000 * (1.0 - g_3994));;
                    v_6_8930 = (c_3984.getf(q_3998) + ((c_3984.getf((q_3998 + 3.0)) - c_3984.getf(q_3998)) * k_3997));;
                    if (n_3999 > 0.0) {
                        v_6_8930 = (v_6_8930 + ((hz_4011.get(0) - v_6_8930) * n_3999));;
                    }
                    { let t0 = j_3996; let t1 = buf_3976.getif(t0); let t2 = ((t1 as f64) + ((v_6_8930 - (buf_3976.getif(j_3996) as f64)) * a_3992)); buf_3976.setf(t0, t2);  };
                    v_7_8931 = (c_3984.getf((q_3998 + 1.0)) + ((c_3984.getf((q_3998 + 4.0)) - c_3984.getf((q_3998 + 1.0))) * k_3997));;
                    if (n_3999 > 0.0) {
                        v_7_8931 = (v_7_8931 + ((hz_4011.get(1) - v_7_8931) * n_3999));;
                    }
                    { let t3 = (j_3996 + 1.0); let t4 = buf_3976.getif(t3); let t5 = ((t4 as f64) + ((v_7_8931 - (buf_3976.getif((j_3996 + 1.0)) as f64)) * a_3992)); buf_3976.setf(t3, t5);  };
                    v_8_8932 = (c_3984.getf((q_3998 + 2.0)) + ((c_3984.getf((q_3998 + 5.0)) - c_3984.getf((q_3998 + 2.0))) * k_3997));;
                    if (n_3999 > 0.0) {
                        v_8_8932 = (v_8_8932 + ((hz_4011.get(2) - v_8_8932) * n_3999));;
                    }
                    { let t6 = (j_3996 + 2.0); let t7 = buf_3976.getif(t6); let t8 = ((t7 as f64) + ((v_8_8932 - (buf_3976.getif((j_3996 + 2.0)) as f64)) * a_3992)); buf_3976.setf(t6, t8);  };
                }
                x_3_8924 = x_3_8924 + 1.0;
            }
            y_3_8934 = y_3_8934 + 1.0;
        }
        if ((m_3983.c_.get() == 2.0) && (Y_3988 > f_3975.y0_.get())) {
            y_4_8935 = f_3975.y0_.get();;
            'l5: while (y_4_8935 < Y_3988) {
                x_4_8925 = f_3975.x0_.get();;
                'l6: while (x_4_8925 < f_3975.x1_.get()) {
                    'c6: {
                        p_3_8940 = (x_4_8925 - (X_3987 as f64));;
                        if ((p_3_8940 < (-L_4007)) || (p_3_8940 >= (w_3985 + M_4008))) {
                            break 'c6;
                        }
                        if ((p_3_8940 < 0.0) || (p_3_8940 >= w_3985)) {
                            E_2_8937 = m_3983.en_.r().get((if (p_3_8940 < 0.0) { 0 } else { 1 }));;
                            q_2_8938 = (if (p_3_8940 < 0.0) { (-1.0 - p_3_8940) } else { (p_3_8940 - w_3985) });;
                            if ((E_2_8937.k_.r().getf(q_2_8938) * m_3983.a_.r().get(E_2_8937.p_.r().getif(q_2_8938))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3983.a_.r().getf(p_3_8940) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8943 = (((y_4_8935 * bw_3977) + x_4_8925) * 3.0);;
                        if (mask_3982.clone().some() && !tr(mask_3982.getf((j_3_8943 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8947 = (((Y_3988 * bw_3977) + x_4_8925) * 3.0);;
                        buf_3976.setif(j_3_8943, buf_3976.getif(i_3_8947));;
                        buf_3976.setif((j_3_8943 + 1.0), buf_3976.getif((i_3_8947 + 1.0)));;
                        buf_3976.setif((j_3_8943 + 2.0), buf_3976.getif((i_3_8947 + 2.0)));;
                    }
                    x_4_8925 = x_4_8925 + 1.0;
                }
                y_4_8935 = y_4_8935 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3709.getf(f_3975.bs_.get())) && (f_3975.ub_.get() < 0.3)) && !same(f_3975.bid_.get(), f_3975.nb_.get())) {
            self.f_forge_605(&f_3975, X_3987, bw_3977, bh_3978, &mask_3982);
        }
        if (f_3975.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3975, &buf_3976, bw_3977, bh_3978, X_3987, hw_3979, &mask_3982);
        }
    }

    fn f_paint_959(&self, k_6775: &R<S12>, S_6776: &R<S8>, Q_6777: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut L_6778: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6779: i64 = 0;
        let mut j_6780: i64 = 0;
        let mut m_6781: i64 = 0;
        let mut q_6782: Arr<f64> = <Arr<f64>>::u();
        let mut a_6783: f64 = f64::NAN;
        let mut x_6784: i64 = 0;
        let mut y_6785: i64 = 0;
        let mut sc_6786: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6787: f64 = f64::NAN;
        let mut hz_6788: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6789: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6790: f64 = f64::NAN;
        let mut sq_6791: Arr<f64> = <Arr<f64>>::u();
        let mut pw_6792: f64 = f64::NAN;
        let mut px0_6793: f64 = f64::NAN;
        let mut hw_6794: f64 = f64::NAN;
        let mut ff_6795: f64 = f64::NAN;
        let mut r_6796: f64 = f64::NAN;
        let mut g_6797: f64 = f64::NAN;
        let mut b_6798: f64 = f64::NAN;
        let mut u_6799: f64 = f64::NAN;
        let mut v_6800: f64 = f64::NAN;
        let mut z_6801: f64 = f64::NAN;
        let mut a_2_9802: f64 = f64::NAN;
        let mut z_2_9806: f64 = f64::NAN;
        let mut z_4_9808: f64 = f64::NAN;
        let mut z_5_9809: f64 = f64::NAN;
        L_6778 = Arr::<Arr<f64>>::of(vec![]);
        sc_6786 = k_6775.sc_.get();
        cv_6787 = (S_6776.d[26].get() * 0.75);
        hz_6788 = Q_6777.get(2);
        sh_6790 = k_6775.sh_.get();
        sq_6791 = self.f_mix_615(&Q_6777.get(9), &Q_6777.get(12), 0.55);
        pw_6792 = (S_6776.w_.r().get(1) * (1.0 - (0.4 * k_6775.nW_.get())));
        px0_6793 = S_6776.d[57].get();
        {  let t0 = self.f_mix_615(&Q_6777.get(9), &hz_6788, 0.45); L_6778.set(1, t0); };
        L_6778.set(2, Q_6777.get(7));;
        L_6778.set(3, Q_6777.get(8));;
        L_6778.set(4, Q_6777.get(9));;
        {  let t1 = self.f_mix_615(&Q_6777.get(7), &Q_6777.get(2), (0.42 - (0.2 * k_6775.uW_.get()))); L_6778.set(5, t1); };
        {  let t2 = self.f_mix_615(&Q_6777.get(8), &Q_6777.get(2), 0.55); L_6778.set(6, t2); };
        lo_6789 = self.f_mix_615(&Q_6777.get(7), &Q_6777.get(0), 0.35);;
        y_6785 = 28;;
        'l1: while (y_6785 < 64) {
            hw_6794 = self.g_HW_6490.r().get(y_6785);
            ff_6795 = (((y_6785 - 33) as f64) / 30.0);
            x_6784 = 0;; i_6779 = (y_6785 * 128);;
            'l2: while (x_6784 < 128) {
                'c2: {
                    m_6781 = self.g_TM_6488.r().geti(i_6779);;
                    if !(m_6781 != 0) {
                        break 'c2;
                    }
                    q_6782 = L_6778.get(m_6781);;
                    j_6780 = (i_6779 * 3);;
                    r_6796 = q_6782.get(0);
                    g_6797 = q_6782.get(1);
                    b_6798 = q_6782.get(2);
                    if (m_6781 == 2) {
                        a_6783 = (ff_6795 * 0.5);;
                        r_6796 = (r_6796 + ((lo_6789.get(0) - r_6796) * a_6783));;
                        g_6797 = (g_6797 + ((lo_6789.get(1) - g_6797) * a_6783));;
                        b_6798 = (b_6798 + ((lo_6789.get(2) - b_6798) * a_6783));;
                    } else {
                        if ((cv_6787 > self.g_SM_6489.r().get(i_6779)) && (m_6781 != 5)) {
                            a_2_9802 = 0.75;;
                            r_6796 = (r_6796 + ((sc_6786.get(0) - r_6796) * a_2_9802));;
                            g_6797 = (g_6797 + ((sc_6786.get(1) - g_6797) * a_2_9802));;
                            b_6798 = (b_6798 + ((sc_6786.get(2) - b_6798) * a_2_9802));;
                        }
                    }
                    if (sh_6790 > 0.02) {
                        u_6799 = (((x_6784 - 108) as f64) / 21.0);
                        v_6800 = ((((y_6785 - 57) as f64) - (((x_6784 - 108) as f64) * 0.04)) / 4.6);
                        z_6801 = ((1.0 - (u_6799 * u_6799)) - (v_6800 * v_6800));
                        if (z_6801 > 0.0) {
                            z_2_9806 = (m::min(1.0, (z_6801 * 4.0)) * sh_6790);;
                            r_6796 = (r_6796 + ((sq_6791.get(0) - r_6796) * z_2_9806));;
                            g_6797 = (g_6797 + ((sq_6791.get(1) - g_6797) * z_2_9806));;
                            b_6798 = (b_6798 + ((sq_6791.get(2) - b_6798) * z_2_9806));;
                        }
                    }
                    if (pw_6792 > 0.02) {
                        z_4_9808 = (((x_6784 as f64) + (((y_6785 - 36) as f64) * 0.9)) - px0_6793);;
                        z_4_9808 = (z_4_9808 - ((i64f(m::round((z_4_9808 / 104.0))) * 104) as f64));;
                        z_5_9809 = ((self.f_smooth01_150((m::abs(z_4_9808) / 24.0), 0.7, 1.2) * 0.36) * pw_6792);;
                        r_6796 = (r_6796 + ((sq_6791.get(0) - r_6796) * z_5_9809));;
                        g_6797 = (g_6797 + ((sq_6791.get(1) - g_6797) * z_5_9809));;
                        b_6798 = (b_6798 + ((sq_6791.get(2) - b_6798) * z_5_9809));;
                    }
                    if (m_6781 > 1) {
                        r_6796 = (r_6796 + ((hz_6788.get(0) - r_6796) * hw_6794));;
                        g_6797 = (g_6797 + ((hz_6788.get(1) - g_6797) * hw_6794));;
                        b_6798 = (b_6798 + ((hz_6788.get(2) - b_6798) * hw_6794));;
                    }
                    l_g_fb_5.set(j_6780, r_6796);;
                    l_g_fb_5.set((j_6780 + 1), g_6797);;
                    l_g_fb_5.set((j_6780 + 2), b_6798);;
                }
                x_6784 = x_6784 + 1; i_6779 = i_6779 + 1;
            }
            y_6785 = y_6785 + 1;
        }
    }

    fn f_hsh_84_1(&self, n_793: i64) -> f64 {
        let mut n_2_7765: f64 = f64::NAN;
        n_2_7765 = (m::sin((((n_793 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7765 - (i64f(m::floor(n_2_7765)) as f64));
    }

    fn f_hl_618_0(&self, x_4157: i64, y_4158: i64, w_4159: i64, q_4160: &Arr<f64>, a_4161: f64) {
        self.f_rect_617_0(x_4157, y_4158, w_4159, 1, &q_4160, a_4161);
    }

    fn f_px_616_1(&self, x_4140: i64, y_4141: i64, q_4142: [f64; 3], a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142;
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0) && (y_4141 >= 0)) && (x_4140 < 128)) && (y_4141 < 64)) {
            return;
        }
        i_4144 = ((((i32i(y_4141) | i32i(0)) * 128) + (i32i(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142[0]);;
            l_g_fb_5.set((i_4144 + 1), q_4142[1]);;
            l_g_fb_5.set((i_4144 + 2), q_4142[2]);;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142[0] - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142[1] - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142[2] - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_617_1(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, q_4149: &Arr<f64>, a_4150: f64) {
        let mut i_4151: i64 = 0;
        let mut j_4152: i64 = 0;
        let mut x0_4153: i64 = 0;
        let mut y0_4154: i64 = 0;
        let mut x1_4155: i64 = 0;
        let mut y1_4156: i64 = 0;
        let mut q_2_8949: Arr<f64> = <Arr<f64>>::u();
        x0_4153 = 0.max(i64f(m::floor(x_4145)));
        y0_4154 = 0.max(i64f(m::floor(y_4146)));
        x1_4155 = 128.min((i64f(m::floor(x_4145)) + w_4147));
        y1_4156 = 64.min((i64f(m::floor(y_4146)) + h_4148));
        q_2_8949 = self.f_C_1(&q_4149);;
        j_4152 = y0_4154;;
        'l1: while (j_4152 < y1_4156) {
            i_4151 = x0_4153;;
            'l2: while (i_4151 < x1_4155) {
                self.f_px_616_0(i_4151, j_4152, &q_2_8949, a_4150);
                i_4151 = i_4151 + 1;
            }
            j_4152 = j_4152 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4157: f64, y_4158: f64, w_4159: i64, q_4160: &Arr<f64>, a_4161: f64) {
        self.f_rect_617_1(x_4157, y_4158, w_4159, 1, &q_4160, a_4161);
    }

    fn f_heavens_1019(&self, k_7470: &R<S12>, S_7471: &R<S8>, Q_7472: &Arr<Arr<f64>>, lf_7473: f64, gq_7474: &Arr<f64>) {
        let mut w_7475: Ta<f64> = <Ta<f64>>::u();
        let mut x_7476: i64 = 0;
        let mut y_7477: i64 = 0;
        let mut q_7478: Arr<f64> = <Arr<f64>>::u();
        let mut v_7479: f64 = f64::NAN;
        let mut i_7480: i64 = 0;
        let mut bow_7481: f64 = f64::NAN;
        let mut R_7482: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut D_7483: f64 = f64::NAN;
        let mut clr_7484: f64 = f64::NAN;
        let mut RQ_7485: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_7486: f64 = f64::NAN;
        let mut y_2_10134: i64 = 0;
        let mut y_3_10135: i64 = 0;
        let mut y_4_10136: i64 = 0;
        let mut y_5_10137: i64 = 0;
        let mut y_6_10138: f64 = f64::NAN;
        let mut y_7_10139: i64 = 0;
        let mut v_2_10140: f64 = f64::NAN;
        let mut v_3_10141: f64 = f64::NAN;
        let mut v_4_10142: f64 = f64::NAN;
        let mut v_5_10143: f64 = f64::NAN;
        let mut v_6_10144: f64 = f64::NAN;
        let mut q_3_10146: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10148: i64 = 0;
        let mut x_4_10149: i64 = 0;
        let mut x_5_10150: i64 = 0;
        let mut x_6_10151: f64 = f64::NAN;
        let mut x_7_10152: i64 = 0;
        let mut i_3_10154: f64 = f64::NAN;
        w_7475 = S_7471.w_.get();
        bow_7481 = (self.f_smooth01_150(S_7471.d[24].get(), 0.0, 1.0) * self.f_clamp_2_0((1.0 - (k_7470.nW_.get() * 4.0)), 0, 1));
        R_7482 = self.f_ramp24_955(&Arr::<Arr<f64>>::of(vec![Q_7472.get(3), Q_7472.get(4), Q_7472.get(5), Q_7472.get(6)]));
        y_7477 = 0;;
        'l1: while (y_7477 < 64) {
            self.f_row_645(y_7477, &(if (y_7477 < 33) { self.f_g3_646(&Arr::<Arr<f64>>::of(vec![Q_7472.get(0), Q_7472.get(1), Q_7472.get(2)]), m::pow(((y_7477 as f64) / 33.0), 1.15)) } else { Q_7472.get(2) }));
            y_7477 = y_7477 + 1;
        }
        clr_7484 = ((((w_7475.get(0) + w_7475.get(1)) + w_7475.get(2)) + (w_7475.get(7) * 0.7)) + (w_7475.get(10) * 0.6));
        if (k_7470.nW_.get() > 0.02) {
            {  let t0 = {  let t1 = {  let t2 = {  let t3 = false; k_7470.cloudy_.set(t3); t3 }; k_7470.snow_.set(t2); t2 }; k_7470.rain_.set(t1); t1 }; k_7470.storm_.set(t0); };
            self.f_wStars_91(&k_7470, 0, 28, 46, 23, (clr_7484 * k_7470.nW_.get()));
        }
        v_7479 = ((k_7470.k1_.get() + ((w_7475.get(4) * 0.5) * k_7470.uW_.get())) * (1.0 - self.f_smooth01_150(S_7471.w_.r().get(10), 0.0, 0.5)));;
        if (v_7479 > 0.02) {
            q_7478 = self.f_mix_615(&Arr::of(vec![255.0, 176.0, 96.0]), &Q_7472.get(6), 0.3);;
            self.f_halo_956(119.0, 31.0, 46.0, &q_7478, (0.42 * v_7479));
            self.f_halo_956(119.0, 31.0, 18.0, &q_7478, (0.5 * v_7479));
            v_2_10140 = (k_7470.uW_.get() * S_7471.d[64].get());;
            if (v_2_10140 > 0.03) {
                self.f_disc_620(119, i64f(m::round((30.0 + (12.0 * k_7470.nW_.get())))), 5, &Arr::of(vec![255.0, 242.0, 192.0]), m::min(1.0, (v_2_10140 * 1.3)));
            }
        }
        v_3_10141 = (w_7475.get(4) * k_7470.dw_.get());;
        if (v_3_10141 > 0.02) {
            self.f_halo_956(40.0, 13.0, 24.0, &Arr::of(vec![255.0, 244.0, 208.0]), (0.5 * v_3_10141));
            self.f_disc_620(40, 13, 4, &Arr::of(vec![255.0, 252.0, 238.0]), (0.6 * v_3_10141));
        }
        v_4_10142 = ((S_7471.d[54].get() * k_7470.nW_.get()) * (1.0 - self.f_smooth01_150(S_7471.w_.r().get(10), 0.0, 0.5)));;
        if (v_4_10142 > 0.02) {
            x_7476 = 39;;
            y_2_10134 = i64f(m::round((21.0 + (18.0 * (1.0 - k_7470.nW_.get())))));;
            self.f_halo_956((x_7476 as f64), (y_2_10134 as f64), 32.0, &Arr::of(vec![140.0, 164.0, 232.0]), (0.5 * v_4_10142));
            self.f_disc_620(x_7476, y_2_10134, 6, &Arr::of(vec![251.0, 244.0, 220.0]), v_4_10142);
            self.f_rect_617_0((x_7476 - 3), (y_2_10134 - 4), 3, 2, &Arr::of(vec![220.0, 216.0, 208.0]), v_4_10142);
            self.f_rect_617_0((x_7476 - 4), (y_2_10134 - 3), 2, 2, &Arr::of(vec![220.0, 216.0, 208.0]), v_4_10142);
            self.f_rect_617_0((x_7476 + 2), (y_2_10134 - 2), 2, 2, &Arr::of(vec![220.0, 216.0, 208.0]), v_4_10142);
        }
        v_5_10143 = self.f_clamp_2_0((1.3 - (w_7475.get(4) * 1.9)), 0, 1);;
        if ((v_5_10143 > 0.02) && !tr(S_7471.sfr_.r().on_.get())) {
            self.f_afar_965(&k_7470, &S_7471, &Q_7472, v_5_10143);
        }
        self.f_cshade_954(&S_7471, &R_7482, 0, 33, ((lf_7473 * w_7475.get(11)) * 0.6), &self.f_C_1(&gq_7474));
        if tr(S_7471.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7471.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7470.dw_.get(), k_7470.uW_.get(), k_7470.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7472.get(0), Q_7472.get(1), Q_7472.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
            if (v_5_10143 > 0.02) {
                self.f_afar_965(&k_7470, &S_7471, &Q_7472, v_5_10143);
            }
        }
        self.f_paint_959(&k_7470, &S_7471, &Q_7472);
        v_6_10144 = k_7470.k2_.get();;
        q_3_10146 = self.f_mix_615(&Q_7472.get(6), &k_7470.wt_.get(), 0.4);;
        y_3_10135 = 34;;
        'l2: while (y_3_10135 < 62) {
            i_7480 = 0;;
            'l3: while (i_7480 < 4) {
                x_3_10148 = (i64f(m::round((((self.f_hsh_84_1(((y_3_10135 * 3) + i_7480)) * 50.0) + (k_7470.t_.get() * (0.3 + ((y_3_10135 as f64) * 0.012)))) % 54.0))) - 2);;
                if ((x_3_10148 as f64) < (36.0 + (((y_3_10135 - 33) as f64) * 1.4))) {
                    self.f_hl_618_0(x_3_10148, y_3_10135, (2 + (if (y_3_10135 > 44) { 2 } else { 0 })), &q_3_10146, (((0.16 + (0.12 * m::sin((((k_7470.t_.get() * 0.7) + ((i_7480 * 2) as f64)) + (y_3_10135 as f64))))) * (1.0 - w_7475.get(4))) * (0.4 + (clr_7484 * 0.6))));
                }
                i_7480 = i_7480 + 1;
            }
            y_3_10135 = (y_3_10135 + 2);;
        }
        if (v_6_10144 > 0.03) {
            y_4_10136 = 34;;
            'l4: while (y_4_10136 < 64) {
                i_3_10154 = (2.0 + (((y_4_10136 - 33) as f64) * 0.34));;
                x_4_10149 = i64f(m::round((39.0 - i_3_10154)));;
                'l5: while ((x_4_10149 as f64) <= (39.0 + i_3_10154)) {
                    if ((m::sin(((((x_4_10149 as f64) * 0.7) + ((y_4_10136 as f64) * 2.3)) + (k_7470.t_.get() * 1.1))) + m::sin((((y_4_10136 as f64) * 1.7) - (k_7470.t_.get() * 0.8)))) > (-0.2)) {
                        self.f_px_616_1(x_4_10149, y_4_10136, [220.0, 232.0, 255.0], ((0.62 * v_6_10144) * (1.0 - ((((x_4_10149 - 39).abs() as f64) / (i_3_10154 + 1.0)) * 0.6))));
                    }
                    x_4_10149 = x_4_10149 + 1;
                }
                y_4_10136 = y_4_10136 + 1;
            }
        }
        if (k_7470.k1_.get() > 0.03) {
            y_5_10137 = 34;;
            'l6: while (y_5_10137 < 64) {
                x_5_10150 = 100;;
                'l7: while (x_5_10150 < 128) {
                    if (self.g_TM_6488.r().geti(((y_5_10137 * 128) + x_5_10150)) == 5) {
                        self.f_px_616_0(x_5_10150, y_5_10137, &k_7470.gold_.get(), (0.16 * k_7470.k1_.get()));
                    }
                    x_5_10150 = x_5_10150 + 1;
                }
                y_5_10137 = y_5_10137 + 1;
            }
        }
        if (k_7470.dw_.get() < 0.9) {
            (Arr::<[f64; 2]>::of(vec![[96.0, 38.0], [99.0, 39.0], [121.0, 41.0], [124.0, 42.0], [117.0, 46.0], [122.0, 52.0], [114.0, 57.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_7487: [f64; 2] = b0_; let mut n_7488: i64 = b1_;         self.f_hl_618_1(p_7487[0], p_7487[1], (if (n_7488 > 3) { 2 } else { 1 }), &Arr::of(vec![255.0, 208.0, 112.0]), ((1.0 - k_7470.dw_.get()) * 0.9));
 });
        }
        D_7483 = (((lf_7473 * w_7475.get(11)) * 0.6) + (S_7471.sfr_.r().flash_.get() * 0.9));;
        x_6_10151 = S_7471.d[52].get();;
        y_6_10138 = S_7471.d[53].get();;
        S_7471.d[52].set((if (S_7471.sfr_.r().flash_.get() > 0.01) { S_7471.sfr_.r().fx_.get() } else { (24.0 + ((S_7471.d[45].get() * 37.0) % 84.0)) }));;
        S_7471.d[53].set(52.0);;
        self.f_cshade_954(&S_7471, &R_7482, 33, 64, D_7483, &self.f_C_1(&gq_7474));
        S_7471.d[52].set(x_6_10151);;
        S_7471.d[53].set(y_6_10138);;
        if (bow_7481 > 0.02) {
            RQ_7485 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) });
            y_7_10139 = 0;;
            'l8: while (y_7_10139 < 64) {
                x_7_10152 = 4;;
                'l9: while (x_7_10152 < 128) {
                    rd_7486 = m::sqrt(((((x_7_10152 - 74) * (x_7_10152 - 74)) + ((y_7_10139 - 56) * (y_7_10139 - 56))) as f64));
                    if ((rd_7486 < 52.0) && (rd_7486 >= 45.0)) {
                        self.f_px_616_0(x_7_10152, y_7_10139, &RQ_7485.get(5.min((i32f((((52.0 - rd_7486) / 7.0) * 6.0)) | i32i(0)))), (((0.5 * bow_7481) * m::min(m::min(1.0, ((52.0 - rd_7486) * 1.2)), ((rd_7486 - 44.4) * 1.2))) * (if (y_7_10139 > 44) { self.f_clamp_2_0((((60 - y_7_10139) as f64) / 16.0), 0, 1) } else { 1.0 })));
                    }
                    x_7_10152 = x_7_10152 + 1;
                }
                y_7_10139 = y_7_10139 + 1;
            }
        }
    }

    fn f_isled_974(&self, k_6991: &R<S12>, S_6992: &R<S8>, Q_6993: &Arr<Arr<f64>>, I_6994: &R<S19>, by_6995: f64, far_6996: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6997: f64 = f64::NAN;
        let mut h_6998: i64 = 0;
        let mut x_6999: i64 = 0;
        let mut y_7000: i64 = 0;
        let mut i_7001: f64 = f64::NAN;
        let mut j_7002: f64 = f64::NAN;
        let mut m_7003: i64 = 0;
        let mut q_7004: Arr<f64> = <Arr<f64>>::u();
        let mut t_7005: f64 = f64::NAN;
        let mut cv_7006: f64 = f64::NAN;
        let mut sc_7007: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7008: Arr<f64> = <Arr<f64>>::u();
        let mut G1_7009: Arr<f64> = <Arr<f64>>::u();
        let mut G2_7010: Arr<f64> = <Arr<f64>>::u();
        let mut G3_7011: Arr<f64> = <Arr<f64>>::u();
        let mut R_7012: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7013: f64 = f64::NAN;
        let mut kf_7014: f64 = f64::NAN;
        let mut kd_7015: f64 = f64::NAN;
        let mut kb_7016: f64 = f64::NAN;
        let mut hz_7017: Arr<f64> = <Arr<f64>>::u();
        let mut x0_7018: f64 = f64::NAN;
        w_6997 = I_6994.w_.get();
        h_6998 = 64;
        cv_7006 = S_6992.d[26].get();
        sc_7007 = k_6991.sc_.get();
        s2_7008 = self.f_mix_615(&sc_7007, &Q_6993.get(12), 0.25);
        G1_7009 = Q_6993.get(13);
        G2_7010 = Q_6993.get(14);
        G3_7011 = Q_6993.get(15);
        R_7012 = k_6991.RK_.get();
        lf_7013 = S_6992.d[44].get();
        kf_7014 = k_6991.kf_.get();
        kd_7015 = k_6991.kd_.get();
        kb_7016 = k_6991.kbs_.get();
        hz_7017 = Q_6993.get(2);
        x0_7018 = I_6994.x0_.get();
        y_7000 = 24;;
        'l1: while (y_7000 < h_6998) {
            if (((y_7000 as f64) + by_6995) >= 64.0) {
                break 'l1;
            }
            x_6999 = 0;;
            'l2: while ((x_6999 as f64) < w_6997) {
                'c2: {
                    i_7001 = (((y_7000 as f64) * w_6997) + (x_6999 as f64));;
                    m_7003 = I_6994.M_.r().getif(i_7001);;
                    if !(m_7003 != 0) {
                        break 'c2;
                    }
                    j_7002 = ((((((y_7000 as f64) + by_6995) * 128.0) + (x_6999 as f64)) + x0_7018) * 3.0);;
                    if (((x_6999 as f64) + x0_7018) > 127.0) {
                        break 'c2;
                    }
                    if (m_7003 < 4) {
                        q_7004 = (if (cv_7006 > I_6994.Z_.r().getf(i_7001)) { (if ((m_7003 == 3) || (cv_7006 < (I_6994.Z_.r().getf(i_7001) + 0.1))) { s2_7008.clone() } else { sc_7007.clone() }) } else { (if (m_7003 == 1) { G1_7009.clone() } else { (if (m_7003 == 2) { G2_7010.clone() } else { G3_7011.clone() }) }) });;
                    } else {
                        t_7005 = (((kb_7016 + (kf_7014 * I_6994.F_.r().getf(i_7001))) + (kd_7015 * I_6994.Z_.r().getf(i_7001))) + I_6994.T_.r().getf(i_7001));;
                        if ((lf_7013 > 0.02) && (I_6994.F_.r().getf(i_7001) < 0.0)) {
                            t_7005 = (t_7005 + (lf_7013 * 0.15));;
                        }
                        q_7004 = R_7012.get((if (t_7005 <= 0.0) { 0 } else { (if (t_7005 >= 0.999) { 23 } else { (i32f((t_7005 * 24.0)) | i32i(0)) }) }));;
                    }
                    if (far_6996 > 0.0) {
                        l_g_fb_5.setf(j_7002, (q_7004.get(0) + ((hz_7017.get(0) - q_7004.get(0)) * far_6996)));;
                        l_g_fb_5.setf((j_7002 + 1.0), (q_7004.get(1) + ((hz_7017.get(1) - q_7004.get(1)) * far_6996)));;
                        l_g_fb_5.setf((j_7002 + 2.0), (q_7004.get(2) + ((hz_7017.get(2) - q_7004.get(2)) * far_6996)));;
                    } else {
                        l_g_fb_5.setf(j_7002, q_7004.get(0));;
                        l_g_fb_5.setf((j_7002 + 1.0), q_7004.get(1));;
                        l_g_fb_5.setf((j_7002 + 2.0), q_7004.get(2));;
                    }
                }
                x_6999 = x_6999 + 1;
            }
            y_7000 = y_7000 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_319: i64, a_320: i64, b_321: i64) -> i64 {
        return (if (v_319 < a_320) { a_320 } else { (if (v_319 > b_321) { b_321 } else { v_319 }) });
    }

    fn f_scl_5(&self, c_328: &Arr<f64>, k_329: f64) -> Arr<f64> {
        let mut c_2_7617: Arr<f64> = <Arr<f64>>::u();
        c_2_7617 = self.f_C_1(&c_328);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_3(i64f(m::round((c_2_7617.get(0) * k_329))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_7617.get(1) * k_329))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_7617.get(2) * k_329))), 0, 255) as f64)]);
    }

    fn f_T6_730(&self, k_4796: &R<S12>, d_4797: &Arr<f64>) -> Arr<f64> {
        let mut q_4798: Arr<f64> = <Arr<f64>>::u();
        q_4798 = (if (k_4796.nW_.get() < 1.0) { self.f_mix_615(&self.f_scl_5(&d_4797, k_4796.b1_.get()), &k_4796.A1_.get(), 0.32) } else { d_4797.clone() });
        if (k_4796.nW_.get() > 0.0) {
            q_4798 = self.f_mix_615(&q_4798, &self.f_mix_615(&self.f_scl_5(&d_4797, k_4796.b2_.get()), &k_4796.A2_.get(), 0.38), k_4796.nW_.get());;
        }
        return (if (k_4796.dw_.get() > 0.0) { self.f_mix_615(&q_4798, &d_4797, k_4796.dw_.get()) } else { q_4798.clone() });
    }

    fn f_T5_729(&self, k_4794: &R<S12>, d_4795: &Arr<f64>) -> Arr<f64> {
        if (k_4794.dw_.get() >= 1.0) {
            return self.f_C_1(&d_4795);
        }
        if (true || !k_4794.tc_.get().some()) {
            return self.f_T6_730(&k_4794, &d_4795);
        }
        return { let t0 = k_4794.tc_.r().get(ckey(&d_4795.clone().slice(f64::NAN, f64::NAN).arr3())); if t0.some() { t0 } else { { let t1 = k_4794.tc_.get(); let t2 = d_4795.clone(); let t3 = self.f_T6_730(&k_4794, &d_4795); t1.set(ckey(&t2.slice(f64::NAN, f64::NAN).arr3()), t3.clone()); t3 } } };
    }

    fn f_nq_750(&self, k_4995: &R<S12>, q_4996: &Arr<f64>) -> Arr<f64> {
        return (if ((k_4995.wl_.get() > 0.0) && (k_4995.dw_.get() < 1.0)) { self.f_mix_615(&self.f_T5_729(&k_4995, &q_4996), &self.f_mix_615(&self.f_scl_5(&q_4996, 0.96), &Arr::of(vec![255.0, 156.0, 76.0]), 0.14), (k_4995.wl_.get() * (1.0 - k_4995.dw_.get()))) } else { self.f_T5_729(&k_4995, &q_4996) });
    }

    fn f_rect_617_2(&self, x_4145: i64, y_4146: f64, w_4147: i64, h_4148: i64, q_4149: &Arr<f64>, a_4150: f64) {
        let mut i_4151: i64 = 0;
        let mut j_4152: i64 = 0;
        let mut x0_4153: i64 = 0;
        let mut y0_4154: i64 = 0;
        let mut x1_4155: i64 = 0;
        let mut y1_4156: i64 = 0;
        let mut q_2_8949: Arr<f64> = <Arr<f64>>::u();
        x0_4153 = 0.max(x_4145);
        y0_4154 = 0.max(i64f(m::floor(y_4146)));
        x1_4155 = 128.min((x_4145 + w_4147));
        y1_4156 = 64.min((i64f(m::floor(y_4146)) + h_4148));
        q_2_8949 = self.f_C_1(&q_4149);;
        j_4152 = y0_4154;;
        'l1: while (j_4152 < y1_4156) {
            i_4151 = x0_4153;;
            'l2: while (i_4151 < x1_4155) {
                self.f_px_616_0(i_4151, j_4152, &q_2_8949, a_4150);
                i_4151 = i_4151 + 1;
            }
            j_4152 = j_4152 + 1;
        }
    }

    fn f_hl_618_2(&self, x_4157: i64, y_4158: f64, w_4159: i64, q_4160: &Arr<f64>, a_4161: f64) {
        self.f_rect_617_2(x_4157, y_4158, w_4159, 1, &q_4160, a_4161);
    }

    fn f_gl9_957_0(&self, k_6761: &R<S12>, x_6762: i64, y_6763: f64, r_6764: i64, q_6765: &Arr<f64>, a_6766: f64) {
        if k_6761.Q_.get().some() {
            let _ = k_6761.Q_.r().push(R::new(S13 { _0_: Cell::new((x_6762 as f64)), _1_: Cell::new(y_6763), _2_: Cell::new((r_6764 as f64)), _3_: JC::new(q_6765.clone()), _4_: Cell::new(a_6766) }));
        } else {
            self.f_halo_956((x_6762 as f64), y_6763, (r_6764 as f64), &q_6765, a_6766);
        }
    }

    fn f_lowland_1029(&self, k_7531: &R<S12>, S_7532: &R<S8>, Q_7533: &Arr<Arr<f64>>) {
        let mut i_7534: i64 = 0;
        let mut q_7535: Arr<f64> = <Arr<f64>>::u();
        let mut v_7536: f64 = f64::NAN;
        let mut b_7537: f64 = f64::NAN;
        let mut sn_7538: bool = false;
        let mut rf_7539: Arr<f64> = <Arr<f64>>::u();
        let mut wt_7540: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_10161: i64 = 0;
        let mut i_2_10162: i64 = 0;
        self.f_isled_974(&k_7531, &S_7532, &Q_7533, &self.g_IT_6496.get(), S_7532.d[19].get(), 0.34);
        q_7535 = self.f_nq_750(&k_7531, &Arr::of(vec![255.0, 240.0, 220.0]));;
        v_7536 = 0.24;;
        b_7537 = (S_7532.d[19].get() - 22.0);
        sn_7538 = (S_7532.d[26].get() > 0.4);
        rf_7539 = self.f_mix_615(&self.f_nq_750(&k_7531, &Arr::of(vec![240.0, 100.0, 76.0])), &Q_7533.get(2), v_7536);
        wt_7540 = self.f_mix_615(&k_7531.wt_.get(), &Q_7533.get(2), 0.15);
        i_7534 = 0;;
        'l1: while ((i_7534 as f64) < (12.0 + (6.0 * S_7532.d[40].get()))) {
            self.f_spot_966((30.0 - (((S_7532.d[71].get() * (i_7534 as f64)) * (i_7534 as f64)) * 0.05)), ((29.0 + S_7532.d[19].get()) + (i_7534 as f64)), &wt_7540, (((0.95 - (((i_7534 as f64) * 0.07) * (1.0 - (0.4 * S_7532.d[40].get())))) * (0.8 + (0.2 * m::sin((((i_7534 as f64) * 1.3) - (k_7531.t_.get() * 6.0)))))) * ((if ((S_7532.d[42].get() > 0.8) && (i_7534 > 11)) { 0 } else { 1 }) as f64)));
            i_7534 = i_7534 + 1;
        }
        self.f_rect_617_2(33, (45.0 + b_7537), 5, 4, &self.f_mix_615(&q_7535, &Q_7533.get(2), v_7536), f64::NAN);
        self.f_hl_618_2(32, (45.0 + b_7537), 7, &(if sn_7538 { k_7531.sc_.get() } else { rf_7539.clone() }), f64::NAN);
        self.f_hl_618_2(33, (44.0 + b_7537), 5, &(if sn_7538 { k_7531.sc_.get() } else { rf_7539.clone() }), f64::NAN);
        self.f_hl_618_2(34, (43.0 + b_7537), 3, &(if sn_7538 { k_7531.sc_.get() } else { rf_7539.clone() }), f64::NAN);
        self.f_rect_617_2(34, (46.0 + b_7537), 2, 2, &(if (k_7531.dw_.get() < 0.9) { self.f_mix_615(&Arr::of(vec![255.0, 208.0, 112.0]), &Q_7533.get(2), (0.1 + (0.8 * k_7531.dw_.get()))) } else { self.f_mix_615(&Q_7533.get(9), &Q_7533.get(12), 0.5) }), f64::NAN);
        if (k_7531.dw_.get() < 0.9) {
            self.f_gl9_957_0(&k_7531, 35, (47.0 + b_7537), 6, &Arr::of(vec![255.0, 168.0, 80.0]), (0.25 * (1.0 - k_7531.dw_.get())));
        }
        i_2_10162 = 0;;
        'l2: while (i_2_10162 < 8) {
            v_2_10161 = (i32i(i_2_10162) >> (1 & 31));;
            self.f_hl_618_1((41.0 - (((i32i(v_2_10161) >> (0 & 31)) as f64) * 0.6)), (((40 + i_2_10162) as f64) + b_7537), (1 + (i32f(((v_2_10161 as f64) * 1.2)) | i32i(0))), &(if (sn_7538 && (i_2_10162 < 5)) { k_7531.sc_.get() } else { self.f_mix_615(&(if ((i32i(i_2_10162) & i32i(1)) != 0) { Q_7533.get(14) } else { Q_7533.get(15) }), &Q_7533.get(2), 0.24) }), f64::NAN);
            i_2_10162 = i_2_10162 + 1;
        }
    }

    fn f_fnoise_1014(&self, k_7429: &R<S12>, m_7430: i64, y0_7431: i64) -> Ta<f32> {
        let mut F_7432: Ta<f32> = <Ta<f32>>::u();
        let mut x_7433: i64 = 0;
        let mut y_7434: i64 = 0;
        let mut t_7435: f64 = f64::NAN;
        let mut n_7436: bool = false;
        F_7432 = self.g_FNB_6573.get(m_7430);
        t_7435 = k_7429.t_.get();
        n_7436 = !F_7432.clone().some();
        if n_7436 {
            F_7432 = { let t0 = m_7430; let t1 = Ta::<f32>::new(8192.0); self.g_FNB_6573.set(t0, t1.clone()); t1 };;
        }
        y_7434 = (y0_7431 + (if n_7436 { 0 } else { (i32f((k_7429.fr9_.get() + (m_7430 as f64))) & i32i(1)) }));;
        'l1: while (y_7434 < 64) {
            x_7433 = 0;;
            'l2: while (x_7433 < 128) {
                { let t2 = ((y_7434 * 128) + x_7433); let t3 = self.f_n2_944_0(((((x_7433 as f64) * 0.045) - (t_7435 * 0.09)) + ((m_7430 * 5) as f64)), ((((y_7434 as f64) * 0.13) + (t_7435 * 0.03)) + (m_7430 as f64))); F_7432.set(t2, t3); };
                x_7433 = x_7433 + 1;
            }
            y_7434 = (y_7434 + (if n_7436 { 1 } else { 2 }));;
        }
        return F_7432.clone();
    }

    fn f_fogs_1015(&self, k_7437: &R<S12>, q_7438: &Arr<f64>, wf_7439: f64, m_7440: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7441: i64 = 0;
        let mut y_7442: i64 = 0;
        let mut t_7443: f64 = f64::NAN;
        let mut b_7444: f64 = f64::NAN;
        let mut v_7446: f64 = f64::NAN;
        let mut j_7447: i64 = 0;
        let mut z_7448: f64 = f64::NAN;
        let mut y0_7449: i64 = 0;
        let mut F_7450: Ta<f32> = <Ta<f32>>::u();
        let mut b_2_10125: f64 = f64::NAN;
        t_7443 = k_7437.t_.get();
        y0_7449 = (if (m_7440 == 1) { 14 } else { (if (m_7440 == 2) { 20 } else { 30 }) });
        if (wf_7439 < 0.02) {
            return;
        }
        F_7450 = self.f_fnoise_1014(&k_7437, m_7440, y0_7449);
        y_7442 = y0_7449;;
        'l1: while (y_7442 < 64) {
            x_7441 = 0;;
            'l2: while (x_7441 < 128) {
                'c2: {
                    b_7444 = F_7450.get(((y_7442 * 128) + x_7441));;
                    z_7448 = ((y_7442 as f64) + ((b_7444 - 0.5) * 14.0));;
                    if (m_7440 == 1) {
                        v_7446 = (0.3 + (self.f_clamp_2_0(((z_7448 - 20.0) / 12.0), 0, 1) * 0.6));;
                    } else {
                        if (m_7440 == 2) {
                            v_7446 = ((self.f_clamp_2_0(((z_7448 - 36.0) / 13.0), 0, 1) * 0.8) + (0.08 + ((0.36 * self.f_clamp_2_0(((b_7444 * 2.2) - 0.3), 0, 1)) * self.f_clamp_2_0((((66 - x_7441) as f64) / 34.0), 0, 1))));;
                        } else {
                            v_7446 = (self.f_clamp_2_0(((z_7448 - 41.0) / 9.0), 0, 1) * 0.86);;
                        }
                    }
                    v_7446 = (v_7446 * wf_7439);;
                    if (v_7446 > 0.95) {
                        v_7446 = 0.95;;
                    }
                    b_2_10125 = m::min(((b_7444 - 0.5) * 20.0), (254.0 - m::max(m::max(q_7438.get(0), q_7438.get(1)), q_7438.get(2))));;
                    if (v_7446 < 0.02) {
                        break 'c2;
                    }
                    j_7447 = (((y_7442 * 128) + x_7441) * 3);;
                    { let t0 = j_7447; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((q_7438.get(0) + b_2_10125) - (l_g_fb_5.geti(j_7447) as f64)) * v_7446)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7447 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((q_7438.get(1) + b_2_10125) - (l_g_fb_5.geti((j_7447 + 1)) as f64)) * v_7446)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7447 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((q_7438.get(2) + b_2_10125) - (l_g_fb_5.geti((j_7447 + 2)) as f64)) * v_7446)); l_g_fb_5.set(t6, t8);  };
                }
                x_7441 = x_7441 + 1;
            }
            y_7442 = y_7442 + 1;
        }
    }

    fn f_px_616_2(&self, x_4140: i64, y_4141: f64, q_4142: &Arr<f64>, a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142.clone();
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0) && (y_4141 >= 0.0)) && (x_4140 < 128)) && (y_4141 < 64.0)) {
            return;
        }
        i_4144 = ((((i32f(y_4141) | i32i(0)) * 128) + (i32i(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142.get(0));;
            l_g_fb_5.set((i_4144 + 1), q_4142.get(1));;
            l_g_fb_5.set((i_4144 + 2), q_4142.get(2));;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142.get(0) - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142.get(1) - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142.get(2) - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_spotx_1002(&self, x_7321: f64, y_7322: f64, q_7323: &Arr<f64>, a_7324: f64) {
        let mut i_7325: i64 = 0;
        let mut u_7326: f64 = f64::NAN;
        i_7325 = i64f(m::floor(x_7321));
        u_7326 = (x_7321 - (i_7325 as f64));
        self.f_px_616_2(i_7325, y_7322, &q_7323, (a_7324 * (1.0 - u_7326)));
        self.f_px_616_2((i_7325 + 1), y_7322, &q_7323, (a_7324 * u_7326));
    }

    fn f_gl9_957_1(&self, k_6761: &R<S12>, x_6762: f64, y_6763: f64, r_6764: i64, q_6765: &Arr<f64>, a_6766: f64) {
        if k_6761.Q_.get().some() {
            let _ = k_6761.Q_.r().push(R::new(S13 { _0_: Cell::new(x_6762), _1_: Cell::new(y_6763), _2_: Cell::new((r_6764 as f64)), _3_: JC::new(q_6765.clone()), _4_: Cell::new(a_6766) }));
        } else {
            self.f_halo_956(x_6762, y_6763, (r_6764 as f64), &q_6765, a_6766);
        }
    }

    fn f_stranger_999(&self, k_7300: &R<S12>, S_7301: &R<S8>, Q_7302: &Arr<Arr<f64>>) {
        let mut v_7303: f64 = f64::NAN;
        let mut q_7304: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7305: Arr<f64> = <Arr<f64>>::u();
        let mut y_7307: f64 = f64::NAN;
        let mut i_7308: i64 = 0;
        let mut j_7309: i64 = 0;
        let mut h_7310: f64 = f64::NAN;
        let mut X_7311: f64 = f64::NAN;
        let mut i_3_10054: i64 = 0;
        let mut i_4_10055: i64 = 0;
        let mut i_5_10056: i64 = 0;
        let mut j_3_10058: i64 = 0;
        let mut j_4_10059: f64 = f64::NAN;
        let mut h_3_10061: f64 = f64::NAN;
        let mut h_4_10062: i64 = 0;
        v_7303 = self.f_clamp_2_0(((S_7301.w_.r().get(4) - 0.25) * 1.5), 0, 1);
        if (v_7303 < 0.05) {
            return;
        }
        if !self.g_GI_6558.get().some() {
            self.g_GI_6558.set(Arr::<[f64; 2]>::of(vec![]));;
            i_7308 = (-17);;
            'l1: while (i_7308 < 18) {
                let _ = self.g_GI_6558.get().push([(i64f(m::round(((-1.4) * m::pow((1.0 - m::pow(((i_7308.abs() as f64) / 17.5), 2.4)), 0.6)))) as f64), (i64f(m::round(((2.0 + (12.0 * m::pow((1.0 - (((i_7308 + 2).abs() as f64) / 20.0)), 1.4))) + ((self.f_hsh_84_0(((i_7308 as f64) * 1.3)) * 3.0) * (1.0 - ((i_7308.abs() as f64) / 18.0)))))) as f64)]);
                i_7308 = i_7308 + 1;
            }
        }
        q_7304 = self.f_mix_615(&Q_7302.get(1), &self.f_T3_624(&k_7300, &Arr::of(vec![108.0, 136.0, 176.0]), &Arr::of(vec![128.0, 96.0, 124.0]), &Arr::of(vec![28.0, 52.0, 104.0])), 0.62);;
        q2_7305 = self.f_mix_615(&q_7304, &Q_7302.get(2), 0.3);;
        X_7311 = (35.0 + (m::sin(((k_7300.t_.get() * 0.12) + 0.6)) * 11.0));;
        y_7307 = (21.0 + (m::sin((k_7300.t_.get() * 0.3)) * 1.1));;
        v_7303 = (v_7303 * (0.8 + (0.14 * m::sin(((k_7300.t_.get() * 0.31) + 0.5)))));;
        i_3_10054 = 0;;
        'l2: while (i_3_10054 < 35) {
            j_7309 = (i_3_10054 - 17);;
            h_7310 = self.g_GI_6558.r().at(i_3_10054)[0];;
            'l3: while (h_7310 < self.g_GI_6558.r().at(i_3_10054)[1]) {
                self.f_spotx_1002((X_7311 + (j_7309 as f64)), ((i64f(m::round(y_7307)) as f64) + h_7310), &(if (h_7310 < 1.0) { q_7304.clone() } else { q2_7305.clone() }), (v_7303 * self.f_clamp_2_0((((self.g_GI_6558.r().at(i_3_10054)[1] - h_7310) / 6.0) + 0.25), 0, 1)));
                h_7310 = h_7310 + 1.0;
            }
            i_3_10054 = i_3_10054 + 1;
        }
        y_7307 = (i64f(m::round(y_7307)) as f64);;
        i_4_10055 = 0;;
        'l4: while (i_4_10055 < 5) {
            self.f_spotx_1002(((X_7311 + 3.0) + (i_4_10055 as f64)), 0.0, &q_7304, 0.0);
            i_4_10055 = i_4_10055 + 1;
        }
        i_5_10056 = 0;;
        'l5: while (i_5_10056 < 5) {
            h_3_10061 = (-12.0 + vg(&([0.0, 1.0, 3.0, 2.0, 4.0]), i_5_10056));;
            'l6: while (h_3_10061 < 0.0) {
                self.f_spotx_1002(((X_7311 + 2.0) + (i_5_10056 as f64)), (y_7307 + h_3_10061), &q_7304, v_7303);
                h_3_10061 = h_3_10061 + 1.0;
            }
            i_5_10056 = i_5_10056 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[-9.0, 8.0], [-6.0, 6.0], [-12.0, 5.0], [11.0, 6.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_7320: [f64; 2] = b0_;         h_4_10062 = 0;;
        'l7: while ((h_4_10062 as f64) < p_7320[1]) {
            j_3_10058 = (-(i32i(h_4_10062) >> (2 & 31)));;
            'l8: while (j_3_10058 <= (i32i(h_4_10062) >> (2 & 31))) {
                self.f_spotx_1002(((X_7311 + p_7320[0]) + (j_3_10058 as f64)), (((y_7307 - 1.0) - p_7320[1]) + (h_4_10062 as f64)), &q_7304, v_7303);
                j_3_10058 = j_3_10058 + 1;
            }
            h_4_10062 = h_4_10062 + 1;
        }
 });
        if (k_7300.dw_.get() < 0.9) {
            j_4_10059 = ((1.0 - k_7300.dw_.get()) * v_7303);;
            self.f_spotx_1002((X_7311 + 4.0), (y_7307 - 7.0), &Arr::of(vec![255.0, 208.0, 112.0]), j_4_10059);
            self.f_spotx_1002((X_7311 + 4.0), (y_7307 - 6.0), &Arr::of(vec![255.0, 208.0, 112.0]), j_4_10059);
            self.f_gl9_957_1(&k_7300, (X_7311 + 4.0), (y_7307 - 6.0), 9, &Arr::of(vec![255.0, 168.0, 80.0]), (0.3 * j_4_10059));
        }
    }

    fn f_ring_967(&self, k_6905: &R<S12>, S_6906: &R<S8>, Q_6907: &Arr<Arr<f64>>, front_6908: bool) {
        let mut n_6909: i64 = 0;
        let mut p_6910: [f64; 4] = <[f64; 4]>::u();
        let mut a_6911: f64 = f64::NAN;
        let mut x_6912: f64 = f64::NAN;
        let mut y_6913: f64 = f64::NAN;
        let mut L_6914: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s_6915: f64 = f64::NAN;
        let mut I_6916: R<S19> = <R<S19>>::u();
        let mut sd_6917: i64 = 0;
        let mut s_2_9866: f64 = f64::NAN;
        let mut s_3_9867: i64 = 0;
        sd_6917 = (if (k_6905.uW_.get() > 0.5) { 1 } else { (-1) });
        n_6909 = 0;;
        'l1: while (n_6909 < 4) {
            'c1: {
                p_6910 = self.g_RING_6506.get(n_6909);;
                a_6911 = (S_6906.d[3].get() + p_6910[1]);;
                s_6915 = m::sin(a_6911);;
                if ((s_6915 > 0.0) != front_6908) {
                    break 'c1;
                }
                I_6916 = self.g_FI_6497.r().getf(p_6910[0]);;
                x_6912 = (77.0 + ((m::cos(a_6911) * 32.0) * p_6910[2]));;
                y_6913 = ((((47.0 + p_6910[3]) + (s_6915 * 4.4)) + (S_6906.d[18].get() * 0.7)) + (m::sin(((k_6905.t_.get() * 0.8) + ((n_6909 as f64) * 2.1))) * (0.7 + (S_6906.d[71].get() * 0.8))));;
                L_6914 = self.f_tone6_964(&k_6905, &S_6906, &Q_6907, &Q_6907.get(2), (0.16 - (0.14 * s_6915)), 0.6);;
                x_6912 = (x_6912 - (I_6916.w_.get() / 2.0));;
                self.f_sail9_963(&I_6916, x_6912, y_6913, 16, &L_6914, sd_6917, (S_6906.d[26].get() * 1.1), 1.0);
                if (n_6909 == 0) {
                    self.f_spot_966((x_6912 + 4.0), (y_6913 + 1.0), &L_6914.get(2), 1.0);
                    self.f_spot_966((x_6912 + 4.0), y_6913, &L_6914.get(2), 1.0);
                    self.f_spot_966((x_6912 + 5.0), (y_6913 + 1.0), &L_6914.get(2), 1.0);
                    self.f_spot_966((x_6912 + 4.0), (y_6913 - 1.0), &(if (S_6906.d[26].get() > 0.4) { L_6914.get(5) } else { L_6914.get(2) }), 1.0);
                }
                if (n_6909 == 1) {
                    s_2_9866 = (0.5 + (0.5 * m::sin((k_6905.t_.get() * 0.9))));;
                    self.f_spot_966((x_6912 + 6.0), (y_6913 + 7.0), &self.f_mix_615(&Arr::of(vec![88.0, 216.0, 224.0]), &Arr::of(vec![224.0, 255.0, 248.0]), s_2_9866), 1.0);
                    self.f_spot_966((x_6912 + 6.0), (y_6913 + 8.0), &Arr::of(vec![88.0, 216.0, 224.0]), 1.0);
                    self.f_gl9_957_1(&k_6905, (x_6912 + 6.0), (y_6913 + 8.0), 7, &Arr::of(vec![72.0, 208.0, 232.0]), ((0.12 + (0.14 * s_2_9866)) * (1.0 - k_6905.dw_.get())));
                }
                if (S_6906.d[40].get() > 0.1) {
                    s_3_9867 = 0;;
                    'l2: while (s_3_9867 < 6) {
                        self.f_spot_966((x_6912 + 2.0), ((y_6913 + 5.0) + (s_3_9867 as f64)), &k_6905.wt_.get(), ((S_6906.d[40].get() * 0.8) * (1.0 - ((s_3_9867 as f64) / 7.0))));
                        s_3_9867 = s_3_9867 + 1;
                    }
                }
            }
            n_6909 = n_6909 + 1;
        }
    }

    fn f_px_616_3(&self, x_4140: f64, y_4141: f64, q_4142: &Arr<f64>, a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142.clone();
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0.0) && (y_4141 >= 0.0)) && (x_4140 < 128.0)) && (y_4141 < 64.0)) {
            return;
        }
        i_4144 = ((((i32f(y_4141) | i32i(0)) * 128) + (i32f(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142.get(0));;
            l_g_fb_5.set((i_4144 + 1), q_4142.get(1));;
            l_g_fb_5.set((i_4144 + 2), q_4142.get(2));;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142.get(0) - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142.get(1) - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142.get(2) - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_gems_968(&self, k_6918: &R<S12>, S_6919: &R<S8>, Q_6920: &Arr<Arr<f64>>, isl_6921: i64) {
        let mut n_6922: i64 = 0;
        let mut p_6923: [f64; 6] = <[f64; 6]>::u();
        let mut m_6924: i64 = 0;
        let mut j_6925: i64 = 0;
        let mut l_6926: f64 = f64::NAN;
        let mut by_6927: f64 = f64::NAN;
        let mut s_6928: f64 = f64::NAN;
        let mut a_6929: Arr<f64> = <Arr<f64>>::u();
        let mut b_6930: Arr<f64> = <Arr<f64>>::u();
        let mut d_6931: Arr<f64> = <Arr<f64>>::u();
        let mut y_6933: f64 = f64::NAN;
        let mut a_2_9876: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_9877: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_9879: Arr<f64> = <Arr<f64>>::u();
        let mut b_3_9880: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9882: Arr<f64> = <Arr<f64>>::u();
        n_6922 = 0;;
        'l1: while (n_6922 < 4) {
            'c1: {
                p_6923 = self.g_GEM_6508.get(n_6922);;
                if (p_6923[0] != (isl_6921 as f64)) {
                    break 'c1;
                }
                by_6927 = (if (isl_6921 != 0) { S_6919.d[11].get() } else { S_6919.d[15].get() });;
                s_6928 = m::sq((0.5 + (0.5 * m::sin(((k_6918.t_.get() * 0.8) - ((n_6922 as f64) * 1.1))))));;
                a_6929 = (if tr(p_6923[5]) { Arr::of(vec![248.0, 184.0, 244.0]) } else { Arr::of(vec![184.0, 255.0, 240.0]) });;
                b_6930 = (if tr(p_6923[5]) { Arr::of(vec![200.0, 104.0, 220.0]) } else { Arr::of(vec![60.0, 196.0, 212.0]) });;
                d_6931 = (if tr(p_6923[5]) { Arr::of(vec![124.0, 60.0, 172.0]) } else { Arr::of(vec![28.0, 120.0, 168.0]) });;
                a_2_9876 = self.f_T3_624(&k_6918, &self.f_mix_615(&b_6930, &a_6929, (0.45 + (0.55 * s_6928))), &self.f_mix_615(&b_6930, &a_6929, (0.4 + (0.6 * s_6928))), &self.f_mix_615(&b_6930, &a_6929, (0.5 + (0.5 * s_6928))));;
                b_2_9879 = self.f_C_1(&b_6930);;
                if (S_6919.d[42].get() > 0.3) {
                    a_2_9876 = self.f_mix_615(&a_2_9876, &k_6918.wt_.get(), 0.3);;
                }
                y_6933 = (((0.36 * k_6918.dw_.get()) + (0.26 * k_6918.uW_.get())) + (0.14 * k_6918.nW_.get()));;
                d_2_9882 = self.f_mix_615(&d_6931, &Q_6920.get(12), y_6933);;
                a_3_9877 = self.f_mix_615(&a_2_9876, &Q_6920.get(10), y_6933);;
                b_3_9880 = self.f_mix_615(&b_2_9879, &Q_6920.get(11), y_6933);;
                j_6925 = 0;;
                'l2: while ((j_6925 as f64) < p_6923[4]) {
                    m_6924 = 0;;
                    'l3: while (m_6924 < 12) {
                        'c3: {
                            l_6926 = self.st.to_num(self.st.char_at(self.g_GP_6509.getf((((j_6925 + 9) as f64) - p_6923[4])), ((if tr(p_6923[3]) { (11 - m_6924) } else { m_6924 }) as f64)));;
                            if !tr(l_6926) {
                                break 'c3;
                            }
                            if tr(p_6923[3]) {
                                l_6926 = (4.0 - l_6926);;
                            }
                            self.f_px_616_3((p_6923[1] + (m_6924 as f64)), ((p_6923[2] + (j_6925 as f64)) + by_6927), &(if (l_6926 < 2.0) { a_3_9877.clone() } else { (if (l_6926 < 3.0) { b_3_9880.clone() } else { d_2_9882.clone() }) }), f64::NAN);
                        }
                        m_6924 = m_6924 + 1;
                    }
                    j_6925 = j_6925 + 1;
                }
                self.f_gl9_957_1(&k_6918, (p_6923[1] + 6.0), ((p_6923[2] + 3.0) + by_6927), 12, &(if tr(p_6923[5]) { Arr::of(vec![208.0, 88.0, 240.0]) } else { Arr::of(vec![56.0, 200.0, 240.0]) }), ((0.16 + (0.2 * s_6928)) * (k_6918.nW_.get() + (0.7 * k_6918.uW_.get()))));
            }
            n_6922 = n_6922 + 1;
        }
    }

    fn f_hang_969(&self, k_6934: &R<S12>, S_6935: &R<S8>, Q_6936: &Arr<Arr<f64>>, isl_6937: i64) {
        let mut n_6938: i64 = 0;
        let mut p_6939: [f64; 4] = <[f64; 4]>::u();
        let mut y_6940: f64 = f64::NAN;
        let mut y0_6941: f64 = f64::NAN;
        let mut j_6942: i64 = 0;
        let mut o_6943: i64 = 0;
        let mut I_6944: R<S19> = <R<S19>>::u();
        let mut r_6945: Arr<f64> = <Arr<f64>>::u();
        let mut g_6946: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6947: Arr<f64> = <Arr<f64>>::u();
        let mut am_6948: f64 = f64::NAN;
        I_6944 = (if (isl_6937 != 0) { self.g_IL_6495.get() } else { self.g_IM_6494.get() });
        r_6945 = self.f_mix_615(&self.f_nq_750(&k_6934, &Arr::of(vec![196.0, 144.0, 136.0])), &Q_6936.get(11), 0.3);
        g_6946 = Q_6936.get(13);
        g2_6947 = Q_6936.get(14);
        am_6948 = (0.5 + (S_6935.d[0].get() * 0.9));
        n_6938 = 0;;
        'l1: while (n_6938 < 7) {
            'c1: {
                p_6939 = self.g_HANG_6511.get(n_6938);;
                if (p_6939[0] != (isl_6937 as f64)) {
                    break 'c1;
                }
                y0_6941 = (((if (isl_6937 != 0) { 44 } else { (43 - i64f(m::round((m::pow((m::abs((p_6939[1] - 77.0)) / 27.0), 4.0) * 2.0)))) }) as f64) + (if (isl_6937 != 0) { S_6935.d[11].get() } else { S_6935.d[15].get() }));;
                j_6942 = 0;;
                'l2: while ((j_6942 as f64) < p_6939[2]) {
                    o_6943 = i64f(m::round((((((m::sin((((S_6935.d[72].get() * 1.6) - ((j_6942 as f64) * 0.32)) + p_6939[1])) * am_6948) * 0.8) - (S_6935.d[47].get() * 1.1)) * (j_6942 as f64)) / 7.0)));;
                    y_6940 = (y0_6941 + (j_6942 as f64));;
                    if tr(p_6939[3]) {
                        self.f_px_616_3((p_6939[1] + (o_6943 as f64)), y_6940, &(if ((S_6935.d[26].get() > 0.5) && (j_6942 < 2)) { k_6934.sc_.get() } else { (if ((j_6942 % 2) != 0) { g2_6947.clone() } else { g_6946.clone() }) }), f64::NAN);
                        if ((j_6942 % 3) == 1) {
                            self.f_px_616_3(((p_6939[1] + (o_6943 as f64)) + ((if ((j_6942 % 2) != 0) { 1 } else { (-1) }) as f64)), y_6940, &(if (S_6935.d[26].get() > 0.5) { k_6934.sc_.get() } else { g2_6947.clone() }), f64::NAN);
                        }
                    } else {
                        self.f_px_616_3((p_6939[1] + (o_6943 as f64)), y_6940, &r_6945, (if ((j_6942 as f64) > (p_6939[2] - 3.0)) { 0.7 } else { 1.0 }));
                    }
                    j_6942 = j_6942 + 1;
                }
            }
            n_6938 = n_6938 + 1;
        }
    }

    fn f_icicles_975(&self, k_7019: &R<S12>, S_7020: &R<S8>, Q_7021: &Arr<Arr<f64>>, I_7022: &R<S19>, by_7023: f64, sd_7024: i64, y9_7025: i64) {
        let mut v_7026: f64 = f64::NAN;
        let mut n_7027: i64 = 0;
        let mut x_7028: f64 = f64::NAN;
        let mut b_7029: f64 = f64::NAN;
        let mut l_7030: i64 = 0;
        let mut i_7031: i64 = 0;
        let mut q_7032: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7033: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9927: i64 = 0;
        let mut i_3_9928: f64 = f64::NAN;
        v_7026 = S_7020.d[42].get();
        q_7032 = self.f_mix_615(&k_7019.wt_.get(), &Q_7021.get(1), 0.12);
        q2_7033 = self.f_mix_615(&k_7019.wt_.get(), &Q_7021.get(1), 0.5);
        if (v_7026 < 0.04) {
            return;
        }
        n_7027 = 1;;
        'l1: while ((n_7027 as f64) < (I_7022.w_.get() - 1.0)) {
            'c1: {
                if (self.f_hsh_84_0((((n_7027 as f64) * 2.3) + (sd_7024 as f64))) < 0.42) {
                    break 'c1;
                }
                b_7029 = I_7022.B_.r().get(n_7027);;
                if (b_7029 < 0.0) {
                    break 'c1;
                }
                x_7028 = (I_7022.x0_.get() + (n_7027 as f64));;
                l_7030 = i64f(m::round(((2.0 + (self.f_hsh_84_0((((n_7027 as f64) * 5.1) + (sd_7024 as f64))) * 6.4)) * v_7026)));;
                if (b_7029 > (y9_7025 as f64)) {
                    b_7029 = ((44 + i64f(m::round((self.f_hsh_84_1(((n_7027 * 3) + sd_7024)) * 8.0)))) as f64);;
                    l_7030 = i64f(m::round(((l_7030 as f64) * 0.7)));;
                }
                i_7031 = 0;;
                'l2: while (i_7031 < l_7030) {
                    self.f_px_616_3(x_7028, ((b_7029 + by_7023) + (i_7031 as f64)), &(if ((i_7031 as f64) < ((l_7030 as f64) * 0.6)) { q_7032.clone() } else { q2_7033.clone() }), 0.95);
                    i_7031 = i_7031 + 1;
                }
                if ((l_7030 > 4) && (x_7028 < 127.0)) {
                    i_2_9927 = 0;;
                    'l3: while (i_2_9927 < (i32i(l_7030) >> (1 & 31))) {
                        self.f_px_616_3((x_7028 + 1.0), ((b_7029 + by_7023) + (i_2_9927 as f64)), &q2_7033, 0.9);
                        i_2_9927 = i_2_9927 + 1;
                    }
                }
                if (S_7020.d[34].get() > 0.1) {
                    i_3_9928 = (((k_7019.t_.get() * 0.7) + self.f_hsh_84_1(n_7027)) % 1.0);;
                    if (self.f_hsh_84_1((n_7027 * 7)) > 0.6) {
                        self.f_px_616_3(x_7028, (((b_7029 + by_7023) + (l_7030 as f64)) + ((i_3_9928 * i_3_9928) * 16.0)), &k_7019.wt_.get(), (0.9 * (1.0 - i_3_9928)));
                    }
                }
            }
            n_7027 = n_7027 + 1;
        }
    }

    fn f_by9_988_0(&self, S_7190: &R<S8>, x_7191: i64) -> f64 {
        let mut u_7192: f64 = f64::NAN;
        let mut a_7193: f64 = f64::NAN;
        u_7192 = self.f_clamp_2_0((((x_7191 - 24) as f64) / 22.0), 0, 1);
        a_7193 = ((4.0 * u_7192) * (1.0 - u_7192));
        return ((self.f_lerp_3((41.0 + S_7190.d[11].get()), (38.0 + S_7190.d[15].get()), u_7192) + (a_7193 * ((2.6 + (S_7190.d[40].get() * 0.5)) + (S_7190.d[26].get() * 0.6)))) + ((a_7193 * S_7190.d[65].get()) * m::sin(((S_7190.d[72].get() * 1.45) + (u_7192 * 2.6)))));
    }

    fn f_vl_619_0(&self, x_4162: i64, y_4163: i64, h_4164: i64, q_4165: &Arr<f64>, a_4166: f64) {
        self.f_rect_617_0(x_4162, y_4163, 1, h_4164, &q_4165, a_4166);
    }

    fn f_bridge_989(&self, k_7194: &R<S12>, S_7195: &R<S8>, Q_7196: &Arr<Arr<f64>>) {
        let mut x_7197: i64 = 0;
        let mut y_7198: i64 = 0;
        let mut p_7199: Arr<f64> = <Arr<f64>>::u();
        let mut p2_7200: Arr<f64> = <Arr<f64>>::u();
        let mut r_7201: Arr<f64> = <Arr<f64>>::u();
        let mut o_7202: f64 = f64::NAN;
        let mut u_7203: f64 = f64::NAN;
        let mut a_7204: f64 = f64::NAN;
        let mut xo_7205: i64 = 0;
        p_7199 = self.f_nq_750(&k_7194, &Arr::of(vec![240.0, 204.0, 164.0]));
        p2_7200 = self.f_nq_750(&k_7194, &Arr::of(vec![168.0, 124.0, 140.0]));
        r_7201 = self.f_nq_750(&k_7194, &Arr::of(vec![255.0, 240.0, 216.0]));
        o_7202 = ((S_7195.d[65].get() * 0.9) * m::sin(((S_7195.d[72].get() * 1.45) + 0.6)));
        x_7197 = 25;;
        'l1: while (x_7197 <= 45) {
            y_7198 = i64f(m::round(self.f_by9_988_0(&S_7195, x_7197)));;
            u_7203 = (((x_7197 - 24) as f64) / 22.0);
            a_7204 = ((4.0 * u_7203) * (1.0 - u_7203));
            xo_7205 = i64f(m::round((o_7202 * a_7204)));
            self.f_px_616_0((x_7197 + xo_7205), ((y_7198 - 6) + i64f(m::round((a_7204 * 0.8)))), &r_7201, f64::NAN);
            if ((x_7197 % 4) == 1) {
                self.f_vl_619_0((x_7197 + xo_7205), (y_7198 - 5), 5, &r_7201, 0.55);
            }
            self.f_px_616_0(x_7197, y_7198, &(if ((S_7195.d[26].get() > 0.3) && (self.f_hsh_84_1(x_7197) < (S_7195.d[26].get() * 1.6))) { k_7194.sc_.get() } else { (if ((x_7197 % 3) == 2) { p2_7200.clone() } else { p_7199.clone() }) }), f64::NAN);
            self.f_px_616_0(x_7197, (y_7198 + 1), &p2_7200, f64::NAN);
            if ((S_7195.d[42].get() > 0.2) && ((x_7197 % 3) == 0)) {
                self.f_vl_619_0(x_7197, (y_7198 + 2), i64f(m::round((1.0 + ((1.3 * S_7195.d[42].get()) * self.f_hsh_84_1((x_7197 * 3)))))), &k_7194.wt_.get(), 0.9);
            }
            x_7197 = x_7197 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[24.0, (41.0 + S_7195.d[11].get())], [46.0, (38.0 + S_7195.d[15].get())]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut e_7206: [f64; 2] = b0_;         self.f_rect_617_1(e_7206[0], (e_7206[1] - 8.0), 2, 9, &self.f_nq_750(&k_7194, &Arr::of(vec![164.0, 120.0, 144.0])), f64::NAN);
        self.f_rect_617_1(e_7206[0], (e_7206[1] - 9.0), 2, 1, &(if (S_7195.d[26].get() > 0.3) { k_7194.sc_.get() } else { self.f_nq_750(&k_7194, &Arr::of(vec![255.0, 140.0, 96.0])) }), f64::NAN);
 });
    }

    fn f_n2_944_1(&self, x_6609: f64, y_6610: i64) -> f64 {
        let l_g_NV_6473 = self.g_NV_6473.sl();
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut f_6613: f64 = f64::NAN;
        let mut g_6614: i64 = 0;
        let mut a_6615: i64 = 0;
        let mut b_6616: i64 = 0;
        let mut c_6617: i64 = 0;
        let mut d_6618: i64 = 0;
        let mut p_6619: f64 = f64::NAN;
        let mut q_6620: f64 = f64::NAN;
        let mut f_2_9725: f64 = f64::NAN;
        let mut g_2_9726: i64 = 0;
        i_6611 = i64f(m::floor(x_6609));
        j_6612 = y_6610;
        f_6613 = (x_6609 - (i_6611 as f64));
        g_6614 = (y_6610 - j_6612);
        f_2_9725 = ((f_6613 * f_6613) * (3.0 - (2.0 * f_6613)));;
        g_2_9726 = ((g_6614 * g_6614) * (3 - (2 * g_6614)));;
        a_6615 = i32i(i32i((i32i(j_6612) & i32i(31))) << (5 & 31));
        b_6616 = i32i(i32i((i32i((j_6612 + 1)) & i32i(31))) << (5 & 31));
        c_6617 = (i32i(i_6611) & i32i(31));
        d_6618 = (i32i((i_6611 + 1)) & i32i(31));
        p_6619 = l_g_NV_6473.get((a_6615 + c_6617));
        q_6620 = l_g_NV_6473.get((b_6616 + c_6617));
        p_6619 = (p_6619 + ((l_g_NV_6473.get((a_6615 + d_6618)) - p_6619) * f_2_9725));;
        q_6620 = (q_6620 + ((l_g_NV_6473.get((b_6616 + d_6618)) - q_6620) * f_2_9725));;
        return (p_6619 + ((q_6620 - p_6619) * (g_2_9726 as f64)));
    }

    fn f_pond_984(&self, k_7163: &R<S12>, S_7164: &R<S8>, Q_7165: &Arr<Arr<f64>>, by_7166: f64) {
        let mut y_7167: i64 = 0;
        let mut x_7168: i64 = 0;
        let mut c_7169: f64 = f64::NAN;
        let mut a_7170: Arr<f64> = <Arr<f64>>::u();
        let mut b_7171: Arr<f64> = <Arr<f64>>::u();
        let mut d_7172: Arr<f64> = <Arr<f64>>::u();
        let mut ic_7173: f64 = f64::NAN;
        let mut h_7174: f64 = f64::NAN;
        let mut s_7175: f64 = f64::NAN;
        let mut p1_7176: Arr<f64> = <Arr<f64>>::u();
        let mut p2_7177: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_10020: f64 = f64::NAN;
        let mut x_3_10023: i64 = 0;
        c_7169 = 58.5;
        a_7170 = self.f_mix_615(&Q_7165.get(7), &Q_7165.get(1), 0.45);
        b_7171 = self.f_mix_615(&Q_7165.get(1), &k_7163.wt_.get(), 0.45);
        d_7172 = self.f_mix_615(&Q_7165.get(7), &Q_7165.get(12), 0.3);
        ic_7173 = S_7164.d[43].get();
        y_7167 = 37;;
        'l1: while (y_7167 < 44) {
            h_7174 = vg(&([3.0, 5.0, 6.0, 6.0, 6.0, 5.0, 3.0]), (y_7167 - 37));;
            if (y_7167 > 41) {
                h_7174 = ((if (y_7167 == 43) { 3 } else { 4 }) as f64);;
                c_2_10020 = 56.0;;
            } else {
                c_2_10020 = 58.5;;
            }
            x_7168 = i64f(m::round((c_2_10020 - h_7174)));;
            'l2: while ((x_7168 as f64) <= ((c_2_10020 + h_7174) - 0.4)) {
                s_7175 = self.f_n2_944_0(((x_7168 as f64) * 0.32), (((y_7167 as f64) * 0.9) - (k_7163.t_.get() * 0.8)));
                self.f_px_616_2(x_7168, ((y_7167 as f64) + by_7166), &(if (y_7167 == 37) { d_7172.clone() } else { (if (s_7175 > 0.62) { b_7171.clone() } else { a_7170.clone() }) }), f64::NAN);
                if (((ic_7173 > 0.0) && (y_7167 < 43)) && (m::abs(((x_7168 as f64) - c_2_10020)) > ((h_7174 - 1.0) - ((ic_7173 * 5.0) * self.f_n2_944_1(((x_7168 as f64) * 0.5), y_7167))))) {
                    self.f_px_616_2(x_7168, ((y_7167 as f64) + by_7166), &k_7163.sc_.get(), 0.8);
                }
                x_7168 = x_7168 + 1;
            }
            y_7167 = y_7167 + 1;
        }
        p1_7176 = self.f_nq_750(&k_7163, &Arr::of(vec![232.0, 196.0, 160.0]));
        p2_7177 = self.f_nq_750(&k_7163, &Arr::of(vec![164.0, 124.0, 144.0]));
        x_3_10023 = 51;;
        'l3: while (x_3_10023 < 67) {
            self.f_px_616_2(x_3_10023, (38.0 + by_7166), &(if (S_7164.d[26].get() > 0.4) { k_7163.sc_.get() } else { (if ((x_3_10023 % 4) == 3) { p2_7177.clone() } else { p1_7176.clone() }) }), f64::NAN);
            self.f_px_616_2(x_3_10023, (39.0 + by_7166), &p2_7177, f64::NAN);
            x_3_10023 = x_3_10023 + 1;
        }
        Arr::of([52.0, 58.0, 64.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut z_7178: f64 = b0_;         self.f_px_616_3(z_7178, (40.0 + by_7166), &p2_7177, f64::NAN);
 });
    }

    fn f_puddles_986(&self, k_7179: &R<S12>, S_7180: &R<S8>, Q_7181: &Arr<Arr<f64>>, by_7182: f64) {
        let mut v_7183: f64 = f64::NAN;
        let mut q_7184: Arr<f64> = <Arr<f64>>::u();
        let mut h_7187: i64 = 0;
        v_7183 = self.f_clamp_2_0((S_7180.d[40].get() * 1.4), 0, 1);
        q_7184 = self.f_mix_615(&Q_7181.get(2), &Q_7181.get(1), 0.35);
        if (v_7183 < 0.05) {
            return;
        }
        (Arr::<[f64; 3]>::of(vec![[79.0, 41.0, 6.0], [96.0, 40.0, 4.0], [68.0, 41.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut p_7188: [f64; 3] = b0_; let mut n_7189: i64 = b1_;         h_7187 = i64f(m::round((p_7188[2] * self.f_clamp_2_0(((v_7183 * 1.3) - ((n_7189 as f64) * 0.15)), 0, 1))));;
        if (h_7187 < 1) {
            return;
        }
        self.f_hl_618_1((p_7188[0] - (h_7187 as f64)), (p_7188[1] + by_7182), (h_7187 * 2), &q_7184, f64::NAN);
        self.f_hl_618_1(((p_7188[0] - (h_7187 as f64)) + 2.0), ((p_7188[1] + 1.0) + by_7182), 0.max(((h_7187 * 2) - 3)), &self.f_mix_615(&q_7184, &Q_7181.get(7), 0.5), f64::NAN);
        if (S_7180.w_.r().get(8) > 0.3) {
            self.f_hl_618_1(((p_7188[0] - (h_7187 as f64)) - 1.0), (p_7188[1] + by_7182), 2, &k_7179.sc_.get(), f64::NAN);
            self.f_hl_618_1(((p_7188[0] + (h_7187 as f64)) - 1.0), (p_7188[1] + by_7182), 3, &k_7179.sc_.get(), f64::NAN);
        }
 });
    }

    fn f_px_616_4(&self, x_4140: f64, y_4141: f64, q_4142: [f64; 3], a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142;
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0.0) && (y_4141 >= 0.0)) && (x_4140 < 128.0)) && (y_4141 < 64.0)) {
            return;
        }
        i_4144 = ((((i32f(y_4141) | i32i(0)) * 128) + (i32f(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142[0]);;
            l_g_fb_5.set((i_4144 + 1), q_4142[1]);;
            l_g_fb_5.set((i_4144 + 2), q_4142[2]);;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142[0] - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142[1] - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142[2] - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_frozen_982(&self, k_7123: &R<S12>, S_7124: &R<S8>, Q_7125: &Arr<Arr<f64>>, p_7126: [f64; 6], y0_7127: f64, n_7128: i64) {
        let mut i_7129: i64 = 0;
        let mut w_7130: i64 = 0;
        let mut L_7131: i64 = 0;
        let mut y_7132: i64 = 0;
        let mut x_7133: i64 = 0;
        let mut a_7134: Arr<f64> = <Arr<f64>>::u();
        let mut b_7135: Arr<f64> = <Arr<f64>>::u();
        let mut d_7136: Arr<f64> = <Arr<f64>>::u();
        let mut v_7137: f64 = f64::NAN;
        let mut q_7138: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9994: i64 = 0;
        let mut y_3_9998: f64 = f64::NAN;
        w_7130 = i64f(m::round((p_7126[3] + 2.0)));
        a_7134 = k_7123.wt_.get();
        b_7135 = self.f_mix_615(&k_7123.wt_.get(), &Q_7125.get(1), 0.5);
        d_7136 = self.f_mix_615(&k_7123.wt_.get(), &Q_7125.get(0), 0.62);
        v_7137 = self.f_clamp_2_0(((S_7124.d[42].get() * 1.15) - 0.1), 0, 1);
        i_7129 = 0;;
        'l1: while (i_7129 < w_7130) {
            L_7131 = i64f(m::round((((p_7126[2] - p_7126[1]) * ((0.5 + (0.42 * self.f_hsh_84_0((((i_7129 as f64) * 2.7) + (n_7128 as f64))))) - (0.3 * m::abs((((i_7129 as f64) / ((w_7130 - 1) as f64)) - 0.45))))) * v_7137)));;
            x_7133 = i64f(m::round(((p_7126[0] - ((w_7130 as f64) / 2.0)) + (i_7129 as f64))));;
            y_7132 = 0;;
            'l2: while (y_7132 < L_7131) {
                q_7138 = (Arr::<Arr<f64>>::of(vec![a_7134.clone(), b_7135.clone(), a_7134.clone(), d_7136.clone(), a_7134.clone(), b_7135.clone(), d_7136.clone(), a_7134.clone(), b_7135.clone()])).get(((i_7129 + n_7128) % 9));;
                if (self.f_hsh_84_1(((i_7129 * 5) + (i32i(y_7132) >> (2 & 31)))) > 0.72) {
                    q_7138 = b_7135.clone();;
                }
                self.f_px_616_2(x_7133, (y0_7127 + (y_7132 as f64)), &q_7138, (if (y_7132 > (L_7131 - 3)) { 0.8 } else { 1.0 }));
                y_7132 = y_7132 + 1;
            }
            i_7129 = i_7129 + 1;
        }
        if (v_7137 > 0.9) {
            y_3_9998 = ((k_7123.t_.get() * 5.0) % 34.0);;
            if (y_3_9998 < 18.0) {
                i_2_9994 = 0;;
                'l3: while (i_2_9994 < 3) {
                    self.f_px_616_4(((p_7126[0] - 2.0) + (i_2_9994 as f64)), ((y0_7127 + y_3_9998) - (i_2_9994 as f64)), [255.0, 255.0, 255.0], f64::NAN);
                    i_2_9994 = i_2_9994 + 1;
                }
            }
        }
    }

    fn f_falls_983(&self, k_7139: &R<S12>, S_7140: &R<S8>, Q_7141: &Arr<Arr<f64>>) {
        let mut a_7142: Arr<f64> = <Arr<f64>>::u();
        let mut b_7143: Arr<f64> = <Arr<f64>>::u();
        let mut n_7144: i64 = 0;
        let mut f_7145: f64 = f64::NAN;
        let mut y_7146: f64 = f64::NAN;
        let mut i_7147: i64 = 0;
        let mut s_7148: f64 = f64::NAN;
        let mut w_7149: f64 = f64::NAN;
        let mut xx_7150: f64 = f64::NAN;
        let mut al_7151: f64 = f64::NAN;
        let mut q_7152: Arr<f64> = <Arr<f64>>::u();
        let mut t_7153: f64 = f64::NAN;
        let mut fw_7154: f64 = f64::NAN;
        let mut wn_7155: f64 = f64::NAN;
        let mut p_7156: [f64; 6] = <[f64; 6]>::u();
        let mut y0_7157: f64 = f64::NAN;
        let mut ow_7158: f64 = f64::NAN;
        let mut br_7159: f64 = f64::NAN;
        let mut xe_7160: f64 = f64::NAN;
        let mut X0_7161: i64 = 0;
        let mut X1_7162: i64 = 0;
        let mut y_2_10005: f64 = f64::NAN;
        let mut i_3_10011: i64 = 0;
        let mut s_3_10013: f64 = f64::NAN;
        let mut al_3_10015: f64 = f64::NAN;
        a_7142 = self.f_mix_615(&k_7139.wt_.get(), &Q_7141.get(2), 0.1);
        b_7143 = self.f_mix_615(&Q_7141.get(7), &k_7139.wt_.get(), 0.45);
        t_7153 = k_7139.t_.get();
        fw_7154 = S_7140.d[38].get();
        n_7144 = 0;;
        'l1: while (n_7144 < self.g_FL_6543.len()) {
            'c1: {
                p_7156 = self.g_FL_6543.get(n_7144);;
                ow_7158 = (if (n_7144 == 5) { (0.3 + (fw_7154 * 0.45)) } else { (if (n_7144 != 0) { self.f_clamp_2_2((((fw_7154 - 0.62) - (p_7156[4] * 0.4)) * 2.4), 0, 1.2) } else { (0.55 + (fw_7154 * 0.5)) }) });;
                if (ow_7158 < 0.04) {
                    break 'c1;
                }
                y0_7157 = (p_7156[1] + (if tr(p_7156[5]) { S_7140.d[11].get() } else { S_7140.d[15].get() }));;
                br_7159 = (if ((n_7144 != 0) && (n_7144 != 5)) { 0.95 } else { 0.4 });;
                wn_7155 = (S_7140.d[71].get() * (0.75 + (0.35 * m::sin(((S_7140.d[72].get() * 1.4) - ((n_7144 as f64) * 0.7))))));;
                y_7146 = y0_7157;;
                'l2: while (y_7146 < 64.0) {
                    f_7145 = ((y_7146 - y0_7157) / (p_7156[2] - p_7156[1]));;
                    if ((f_7145 > 1.05) || (f_7145 > (ow_7158 * 3.0))) {
                        break 'l2;
                    }
                    w_7149 = ((p_7156[3] * (0.6 + (0.4 * ow_7158))) * (1.0 + (f_7145 * 0.6)));;
                    xx_7150 = (((p_7156[0] - (((wn_7155 * 11.0) * f_7145) * f_7145)) - (w_7149 / 2.0)) + (if (n_7144 != 0) { (m::sin((((n_7144 as f64) * 2.3) + (y_7146 * 0.2))) * 0.4) } else { 0.0 }));;
                    i_7147 = 0;;
                    'l3: while ((i_7147 as f64) <= w_7149) {
                        'c3: {
                            s_7148 = self.f_n2_944_0((((i_7147 as f64) * 1.3) + ((n_7144 as f64) * 7.3)), (((((y_7146 - y0_7157) * 0.3) / (0.75 + (f_7145 * 0.5))) - (t_7153 * (4.6 + (((i32i(n_7144) & i32i(1)) as f64) * 0.6)))) + ((i_7147 as f64) * 1.7)));;
                            al_7151 = ((self.f_clamp_2_0((((((s_7148 - (f_7145 * br_7159)) + (if (n_7144 != 0) { 0.02 } else { 0.24 })) + (0.16 * ow_7158)) - ((wn_7155 * f_7145) * 0.16)) * 3.6), 0, 1) * self.f_clamp_2_0(((1.05 - f_7145) * 5.0), 0, 1)) * m::min(1.0, (ow_7158 * 1.6)));;
                            if (al_7151 < 0.06) {
                                break 'c3;
                            }
                            q_7152 = (if (s_7148 > 0.46) { a_7142.clone() } else { b_7143.clone() });;
                            self.f_px_616_3((xx_7150 + (i_7147 as f64)), y_7146, &q_7152, (al_7151 * 0.97));
                        }
                        i_7147 = i_7147 + 1;
                    }
                    y_7146 = y_7146 + 1.0;
                }
                if ((S_7140.d[42].get() > 0.05) && ((n_7144 < 1) || (n_7144 == 5))) {
                    self.f_frozen_982(&k_7139, &S_7140, &Q_7141, p_7156, y0_7157, n_7144);
                }
                al_3_10015 = ((0.6 - (0.3 * m::min(1.0, S_7140.d[71].get()))) * m::min(1.0, ow_7158));;
                xe_7160 = (p_7156[0] - (wn_7155 * 11.0));;
                X0_7161 = 0.max(i64f(m::round(((xe_7160 - 8.0) - (wn_7155 * 6.0)))));;
                X1_7162 = 127.min(i64f(m::round((xe_7160 + 8.0))));;
                y_2_10005 = (p_7156[2] - 8.0);;
                'l4: while (y_2_10005 < 64.0) {
                    i_3_10011 = X0_7161;;
                    'l5: while (i_3_10011 <= X1_7162) {
                        s_3_10013 = ((((self.f_n2_944_0((((((i_3_10011 as f64) * (0.27 + (0.13 * m::min(1.0, S_7140.d[71].get())))) + ((n_7144 * 5) as f64)) + (t_7153 * 0.4)) + ((wn_7155 * t_7153) * 0.9)), ((y_2_10005 * 0.36) + (t_7153 * 0.7))) * 1.1) - ((m::abs(((i_3_10011 as f64) - xe_7160)) * 0.05) / (1.0 + (wn_7155 * 0.6)))) - (m::abs(((y_2_10005 - p_7156[2]) + 1.0)) * 0.05)) - 0.2);;
                        if (s_3_10013 > 0.0) {
                            self.f_px_616_2(i_3_10011, (y_2_10005 + (if tr(p_7156[5]) { S_7140.d[11].get() } else { S_7140.d[15].get() })), &a_7142, (m::min(1.0, (s_3_10013 * 3.4)) * al_3_10015));
                        }
                        i_3_10011 = i_3_10011 + 1;
                    }
                    y_2_10005 = y_2_10005 + 1.0;
                }
            }
            n_7144 = n_7144 + 1;
        }
    }

    fn f_smoke_993(&self, k_7230: &R<S12>, S_7231: &R<S8>, Q_7232: &Arr<Arr<f64>>) {
        let mut i_7233: i64 = 0;
        let mut v_7234: f64 = f64::NAN;
        let mut p_7235: f64 = f64::NAN;
        let mut x_7236: f64 = f64::NAN;
        let mut y_7237: f64 = f64::NAN;
        let mut n_7238: i64 = 0;
        let mut q_7240: Arr<f64> = <Arr<f64>>::u();
        let mut a_7241: f64 = f64::NAN;
        v_7234 = S_7231.d[62].get();
        n_7238 = 12;
        q_7240 = self.f_mix_615(&Q_7232.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 + (0.4 * k_7230.dw_.get())));
        if (v_7234 < 0.05) {
            return;
        }
        i_7233 = 0;;
        'l1: while (i_7233 < n_7238) {
            p_7235 = (((k_7230.t_.get() * 0.045) + ((i_7233 as f64) / (n_7238 as f64))) % 1.0);;
            y_7237 = ((10.0 + S_7231.d[15].get()) - ((p_7235 * 9.0) * (1.0 - (0.8 * m::min(1.0, S_7231.d[71].get())))));;
            x_7236 = ((94.0 + (p_7235 * (-((5.0 + (22.0 * S_7231.d[71].get())))))) + (m::sin(((p_7235 * 7.0) + (k_7230.t_.get() * 0.3))) * 1.2));;
            a_7241 = (((v_7234 * 0.6) * (1.0 - p_7235)) * (1.0 - p_7235));;
            self.f_hl_618_1((x_7236 - 1.0), y_7237, (2 + (if (p_7235 > 0.4) { 1 } else { 0 })), &q_7240, a_7241);
            self.f_hl_618_1(x_7236, (y_7237 - 1.0), 2, &q_7240, (a_7241 * 0.8));
            if (p_7235 > 0.3) {
                self.f_px_616_3((x_7236 + 2.0), (y_7237 - 1.0), &q_7240, (a_7241 * 0.6));
            }
            i_7233 = i_7233 + 1;
        }
    }

    fn f_ramp_642(&self, st_4298: &Arr<Arr<f64>>, n_4299: f64) -> Arr<Arr<f64>> {
        let mut o_4300: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4301: i64 = 0;
        let mut t_4302: f64 = f64::NAN;
        let mut j_4303: i64 = 0;
        o_4300 = Arr::<Arr<f64>>::of(vec![]);
        i_4301 = 0;;
        'l1: while (i_4301 < 16) {
            t_4302 = (((i_4301 as f64) / 15.0) * ((st_4298.len() - 1) as f64));
            j_4303 = (st_4298.len() - 2).min(i64f(m::floor(t_4302)));
            let _ = o_4300.clone().push(self.f_mix_615(&st_4298.get(j_4303), &st_4298.get((j_4303 + 1)), (t_4302 - (j_4303 as f64))));
            i_4301 = i_4301 + 1;
        }
        return o_4300.clone();
    }

    fn f_crown_981(&self, k_7088: &R<S12>, S_7089: &R<S8>, Q_7090: &Arr<Arr<f64>>, by_7091: f64) {
        let l_g_CT_6540 = self.g_CT_6540.sl();
        let l_g_snx_6541 = self.g_snx_6541.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7092: i64 = 0;
        let mut n_7093: i64 = 0;
        let mut c_7094: R<S18> = <R<S18>>::u();
        let mut t_7095: f64 = f64::NAN;
        let mut w_7096: Ta<f64> = <Ta<f64>>::u();
        let mut lx_7097: f64 = f64::NAN;
        let mut ly_7098: f64 = f64::NAN;
        let mut R_7099: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut den_7100: f64 = f64::NAN;
        let mut amb_7101: f64 = f64::NAN;
        let mut tw_7102: f64 = f64::NAN;
        let mut x_7103: i64 = 0;
        let mut y_7104: i64 = 0;
        let mut a_7105: i64 = 0;
        let mut m_7106: i64 = 0;
        let mut z_7107: i64 = 0;
        let mut q_7108: f64 = f64::NAN;
        let mut j_7109: f64 = f64::NAN;
        let mut s_7110: f64 = f64::NAN;
        let mut s1_7111: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7112: Arr<f64> = <Arr<f64>>::u();
        let mut b1_7113: Arr<f64> = <Arr<f64>>::u();
        let mut b2_7114: Arr<f64> = <Arr<f64>>::u();
        let mut b3_7115: Arr<f64> = <Arr<f64>>::u();
        let mut B_7116: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut cv_7117: f64 = f64::NAN;
        let mut ln_7118: f64 = f64::NAN;
        let mut am_7119: f64 = f64::NAN;
        let mut h_7120: f64 = f64::NAN;
        let mut l0_7121: f64 = f64::NAN;
        let mut a0_7122: f64 = f64::NAN;
        let mut i_2_9979: i64 = 0;
        let mut x_2_9982: i64 = 0;
        let mut q_2_9991: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9992: i64 = 0;
        n_7093 = self.g_CE_6534.r().len();
        w_7096 = S_7089.w_.get();
        lx_7097 = k_7088.lx_.get();
        ly_7098 = k_7088.ly_.get();
        R_7099 = self.f_ramp_642(&Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_7090.get(16), &Q_7090.get(12), 0.35), Q_7090.get(16), self.f_mix_615(&Q_7090.get(16), &Q_7090.get(17), 0.6), Q_7090.get(17), Q_7090.get(18)]), f64::NAN);
        den_7100 = S_7089.d[31].get();
        amb_7101 = (((((w_7096.get(3) + w_7096.get(4)) + w_7096.get(5)) + w_7096.get(6)) + w_7096.get(8)) + (w_7096.get(11) * 0.7));
        tw_7102 = (0.03 + (0.1 * self.f_clamp_2_2(k_7088.gu_.get(), 0, 1.4)));
        i_7092 = 0;;
        'l1: while (i_7092 < n_7093) {
            'c1: {
                c_7094 = self.g_CE_6534.r().get(i_7092);;
                if (c_7094.th_.get() > den_7100) {
                    l_g_CT_6540.seti(i_7092, (-1));;
                    break 'c1;
                }
                t_7095 = ((((0.56 + ((0.4 * ((c_7094.nx_.get() * lx_7097) + (c_7094.ny_.get() * ly_7098))) * (1.0 - (0.4 * amb_7101)))) - ((0.14 * amb_7101) * c_7094.ny_.get())) + (0.14 * ((((c_7094.x_.get() - 67.0) / 14.0) * lx_7097) + (((c_7094.y_.get() - 14.0) / 9.0) * ly_7098)))) + (c_7094.r_.get() * 0.16));;
                if c_7094.bk_.get() {
                    t_7095 = ((t_7095 * 0.42) - 0.02);;
                }
                t_7095 = (t_7095 + ((m::sin(((((c_7094.x_.get() * 0.2) + (c_7094.y_.get() * 0.14)) + (S_7089.d[72].get() * 2.1)) + c_7094.r_.get())) * tw_7102) * (if c_7094.bk_.get() { 0.3 } else { 1.0 })));;
                if (S_7089.d[44].get() > 0.01) {
                    t_7095 = (t_7095 + (S_7089.d[44].get() * (if (tr(c_7094.e_.get()) && (c_7094.nx_.get() < 0.2)) { 0.5 } else { 0.04 })));;
                }
                if ((k_7088.nW_.get() > 0.0) && (S_7089.d[70].get() > 0.0)) {
                    t_7095 = (t_7095 + (((k_7088.nW_.get() * S_7089.d[70].get()) * self.f_clamp_2_0(((c_7094.x_.get() - 66.0) / 12.0), 0, 1)) * (if (c_7094.ny_.get() > 0.0) { 0.3 } else { 0.1 })));;
                }
                { let t0 = i_7092; let t1 = (i32f(self.f_clamp_2_0((t_7095 * 16.0), 1, 14)) | i32i(0)); l_g_CT_6540.seti(t0, t1); };
            }
            i_7092 = i_7092 + 1;
        }
        s1_7111 = k_7088.sc_.get();
        s2_7112 = self.f_mix_615(&k_7088.sc_.get(), &Q_7090.get(12), 0.2);
        b1_7113 = self.f_nq_750(&k_7088, &Arr::of(vec![216.0, 176.0, 168.0]));
        b2_7114 = self.f_nq_750(&k_7088, &Arr::of(vec![160.0, 124.0, 148.0]));
        b3_7115 = self.f_nq_750(&k_7088, &Arr::of(vec![108.0, 84.0, 128.0]));
        B_7116 = (if (k_7088.uW_.get() > 0.5) { Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), b3_7115.clone(), b2_7114.clone(), self.f_mix_615(&b1_7113, &k_7088.gold_.get(), (0.6 * k_7088.k1_.get()))]) } else { Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_615(&b1_7113, &Arr::of(vec![184.0, 204.0, 255.0]), (0.4 * k_7088.k2_.get())), b2_7114.clone(), b3_7115.clone()]) });
        cv_7117 = (S_7089.d[26].get() * 1.1);
        ln_7118 = (S_7089.d[47].get() * 0.8);
        am_7119 = (S_7089.d[0].get() * 0.7);
        x_7103 = 0;;
        'l2: while (x_7103 < 120) {
            l_g_snx_6541.set(x_7103, (0.5 + (m::sin(((S_7089.d[72].get() * 1.9) + (((x_7103 - 45) as f64) * 0.08))) * ((if (am_7119 > 0.04) { 1 } else { 0 }) as f64))));;
            x_7103 = x_7103 + 1;
        }
        y_7104 = 0;;
        'l3: while (y_7104 < 40) {
            'c3: {
                h_7120 = (if (y_7104 > 34) { 0.0 } else { (((34 - y_7104) as f64) / 28.0) });
                l0_7121 = (((-ln_7118) * h_7120) * (0.5 + h_7120));
                a0_7122 = (am_7119 * h_7120);
                if (((y_7104 as f64) + by_7091) < 0.0) {
                    break 'c3;
                }
                j_7109 = ((((((y_7104 as f64) + by_7091) * 128.0) + 51.0) - 8.0) * 3.0);;
                x_2_9982 = (51 - 8);;
                'l4: while (x_2_9982 < (51 + 34)) {
                    'c4: {
                        s_7110 = (((if (x_2_9982 > 72) { (x_2_9982 - 72) } else { (72 - x_2_9982) }) as f64) / 16.0);;
                        m_7106 = ((i32f(((((x_2_9982 as f64) - l0_7121) + ((a0_7122 * (0.7 + s_7110)) * l_g_snx_6541.get((x_2_9982 - y_7104)))) + 0.5)) | i32i(0)) - 51);;
                        z_7107 = ((i32f((((y_7104 as f64) - (((S_7089.d[58].get() * s_7110) * s_7110) * h_7120)) + 64.5)) | i32i(0)) - 64);;
                        if ((((m_7106 < 0) || (m_7106 >= 34)) || (z_7107 < 0)) || (z_7107 >= 40)) {
                            break 'c4;
                        }
                        i_2_9979 = ((z_7107 * 34) + m_7106);;
                        a_7105 = self.g_BM_6529.r().geti(i_2_9979);;
                        if ((a_7105 >= 0) && (l_g_CT_6540.geti(a_7105) >= 0)) {
                            q_7108 = self.g_BS_6531.r().get(i_2_9979);;
                            if ((q_7108 > 0.0) && (cv_7117 > q_7108)) {
                                q_2_9991 = (if (cv_7117 > (q_7108 + 0.15)) { s1_7111.clone() } else { s2_7112.clone() });;
                            } else {
                                q_3_9992 = (l_g_CT_6540.geti(a_7105) + self.g_BU_6532.r().geti(i_2_9979));;
                                q_2_9991 = R_7099.get((if (q_3_9992 < 0) { 0 } else { (if (q_3_9992 > 15) { 15 } else { q_3_9992 }) }));;
                            }
                        } else {
                            if (self.g_BL_6530.r().geti(i_2_9979) > 0) {
                                q_2_9991 = (if ((self.g_BZ_6533.r().get(i_2_9979) > 0.0) && (cv_7117 > self.g_BZ_6533.r().get(i_2_9979))) { s1_7111.clone() } else { B_7116.get(self.g_BL_6530.r().geti(i_2_9979)) });;
                            } else {
                                break 'c4;
                            }
                        }
                        l_g_fb_5.setf(j_7109, q_2_9991.get(0));;
                        l_g_fb_5.setf((j_7109 + 1.0), q_2_9991.get(1));;
                        l_g_fb_5.setf((j_7109 + 2.0), q_2_9991.get(2));;
                    }
                    x_2_9982 = x_2_9982 + 1; j_7109 = (j_7109 + 3.0);;
                }
            }
            y_7104 = y_7104 + 1;
        }
    }

    fn f_arch0_970(&self) {
        let mut x_6949: i64 = 0;
        let mut y_6950: i64 = 0;
        let mut i_6951: i64 = 0;
        let mut r_6952: f64 = f64::NAN;
        let mut a_6953: f64 = f64::NAN;
        let mut v_6954: i64 = 0;
        let mut s_6955: i64 = 0;
        self.g_AR_6513.set(Ta::<u8>::new(((21 * 21) as f64)));;
        y_6950 = 0;;
        'l1: while (y_6950 < 21) {
            x_6949 = 0;;
            'l2: while (x_6949 < 21) {
                i_6951 = ((y_6950 * 21) + x_6949);;
                v_6954 = 0;;
                r_6952 = m::sqrt(((((x_6949 - 10) * (x_6949 - 10)) + ((y_6950 - 10) * (y_6950 - 10))) as f64));;
                a_6953 = m::atan2(((10 - y_6950) as f64), ((x_6949 - 10) as f64));;
                if (y_6950 > 11) {
                    if ((x_6949 > 0) && (x_6949 < 6)) {
                        v_6954 = (if (x_6949 < 3) { 1 } else { (if (x_6949 < 5) { 2 } else { 3 }) });;
                    } else {
                        if ((x_6949 > 14) && (x_6949 < 20)) {
                            v_6954 = (if (x_6949 < 17) { 1 } else { (if (x_6949 < 19) { 2 } else { 3 }) });;
                        }
                    }
                    if (((v_6954 != 0) && (v_6954 < 3)) && ((y_6950 == 14) || (y_6950 == 17))) {
                        v_6954 = v_6954 + 1;
                    }
                } else {
                    if ((((y_6950 < 10) && (r_6952 < 9.6)) && (r_6952 > 4.6)) && !((a_6953 > (0.72 + ((r_6952 - 5.0) * 0.03))) && (a_6953 < (1.32 - ((r_6952 - 5.0) * 0.05))))) {
                        s_6955 = i64f(m::floor((a_6953 / 0.4)));;
                        v_6954 = (if (r_6952 < 5.9) { 3 } else { (if (a_6953 > 1.4) { 1 } else { 2 }) });;
                        if (((r_6952 > 5.9) && (m::abs((((a_6953 / 0.42) - (s_6955 as f64)) - 0.5)) > 0.38)) && (v_6954 < 2)) {
                            v_6954 = v_6954 + 1;
                        }
                    } else {
                        if ((y_6950 > 9) && ((x_6949 < 7) || (x_6949 > 13))) {
                            v_6954 = (if (y_6950 == 10) { 1 } else { (if ((x_6949 == 6) || (x_6949 == 20)) { 0 } else { 3 }) });;
                        }
                    }
                }
                self.g_AR_6513.r().seti(i_6951, v_6954);;
                x_6949 = x_6949 + 1;
            }
            y_6950 = y_6950 + 1;
        }
    }

    fn f_vl_619_1(&self, x_4162: i64, y_4163: f64, h_4164: i64, q_4165: &Arr<f64>, a_4166: f64) {
        self.f_rect_617_2(x_4162, y_4163, 1, h_4164, &q_4165, a_4166);
    }

    fn f_arch_971(&self, k_6956: &R<S12>, S_6957: &R<S8>, Q_6958: &Arr<Arr<f64>>) {
        let mut C4_6959: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_6960: i64 = 0;
        let mut y_6961: i64 = 0;
        let mut v_6962: i64 = 0;
        let mut i_6963: i64 = 0;
        let mut b_6964: f64 = f64::NAN;
        let mut sn_6965: f64 = f64::NAN;
        let mut g_6966: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6967: Arr<f64> = <Arr<f64>>::u();
        let mut g1_6968: Arr<f64> = <Arr<f64>>::u();
        let mut j_6969: i64 = 0;
        let mut o_6970: f64 = f64::NAN;
        let mut y_2_9899: i64 = 0;
        let mut y_3_9900: i64 = 0;
        let mut x_3_9902: i64 = 0;
        let mut x_4_9903: i64 = 0;
        let mut o_3_9907: i64 = 0;
        let mut j_3_9909: i64 = 0;
        if !self.g_AR_6513.get().some() {
            self.f_arch0_970();
        }
        C4_6959 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_nq_750(&k_6956, &Arr::of(vec![251.0, 224.0, 208.0])), self.f_nq_750(&k_6956, &Arr::of(vec![200.0, 160.0, 180.0])), self.f_nq_750(&k_6956, &Arr::of(vec![128.0, 104.0, 156.0]))]);
        b_6964 = (21.0 + S_6957.d[11].get());
        sn_6965 = S_6957.d[26].get();
        g_6966 = Q_6958.get(14);
        g2_6967 = Q_6958.get(15);
        g1_6968 = Q_6958.get(13);
        if (k_6956.uW_.get() > 0.5) {
            {  let t0 = self.f_mix_615(&C4_6959.get(1), &k_6956.gold_.get(), (0.4 * k_6956.k1_.get())); C4_6959.set(3, t0); };
            {  let t1 = self.f_nq_750(&k_6956, &Arr::of(vec![164.0, 140.0, 176.0])); C4_6959.set(1, t1); };
        }
        y_6961 = 0;;
        'l1: while (y_6961 < 21) {
            x_6960 = 0;;
            'l2: while (x_6960 < 21) {
                'c2: {
                    i_6963 = ((y_6961 * 21) + x_6960);;
                    v_6962 = self.g_AR_6513.r().geti(i_6963);;
                    if !(v_6962 != 0) {
                        break 'c2;
                    }
                    self.f_px_616_2((1 + x_6960), (b_6964 + (y_6961 as f64)), &(if ((sn_6965 > (0.1 + (self.f_hsh_84_0(((x_6960 as f64) * 1.7)) * 0.4))) && ((y_6961 == 0) || !(self.g_AR_6513.r().geti((i_6963 - 21)) != 0))) { k_6956.sc_.get() } else { C4_6959.get(v_6962) }), f64::NAN);
                    if ((((sn_6965 > 0.7) && (y_6961 != 0)) && (self.g_AR_6513.r().geti((i_6963 - 21)) != 0)) && ((y_6961 < 2) || !(self.g_AR_6513.r().geti((i_6963 - (21 * 2))) != 0))) {
                        self.f_px_616_2((1 + x_6960), (b_6964 + (y_6961 as f64)), &k_6956.sc_.get(), 0.8);
                    }
                }
                x_6960 = x_6960 + 1;
            }
            y_6961 = y_6961 + 1;
        }
        if (S_6957.d[42].get() > 0.1) {
            x_3_9902 = 7;;
            'l3: while (x_3_9902 < 15) {
                y_2_9899 = 10;;
                'l4: while ((y_2_9899 > 0) && !(self.g_AR_6513.r().geti(((y_2_9899 * 21) + x_3_9902)) != 0)) {
                    y_2_9899 = y_2_9899 - 1;
                }
                if (y_2_9899 != 0) {
                    self.f_vl_619_1((1 + x_3_9902), ((b_6964 + (y_2_9899 as f64)) + 1.0), i64f(m::round(((1.0 + (4.0 * self.f_hsh_84_0(((x_3_9902 as f64) * 3.3)))) * S_6957.d[42].get()))), &k_6956.wt_.get(), 0.95);
                }
                x_3_9902 = (x_3_9902 + 2);;
            }
        }
        y_3_9900 = 3;;
        'l5: while (y_3_9900 < 17) {
            o_6970 = (Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 2.0, 3.0, 3.0, 3.0, 2.0, 2.0, 3.0, 3.0, 2.0, 3.0, 2.0, 1.0, 1.0])).get(y_3_9900);;
            j_6969 = (if (y_3_9900 < 7) { (6 - y_3_9900) } else { 0 });;
            x_4_9903 = j_6969;;
            'l6: while ((x_4_9903 as f64) < ((j_6969 as f64) + o_6970)) {
                if ((self.g_AR_6513.r().geti(((y_3_9900 * 21) + x_4_9903)) != 0) || (((x_4_9903 < 7) && (y_3_9900 > 9)) && (x_4_9903 > 0))) {
                    self.f_px_616_2((1 + x_4_9903), (b_6964 + (y_3_9900 as f64)), &(if (sn_6965 > (0.25 + (self.f_hsh_84_1(((x_4_9903 * 3) + y_3_9900)) * 0.9))) { k_6956.sc_.get() } else { (if ((x_4_9903 as f64) == (((j_6969 as f64) + o_6970) - 1.0)) { g2_6967.clone() } else { g_6966.clone() }) }), f64::NAN);
                }
                x_4_9903 = x_4_9903 + 1;
            }
            y_3_9900 = y_3_9900 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[8.0, 6.0, 6.0], [12.0, 6.0, 4.0], [10.0, 6.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut p_6971: [f64; 3] = b0_; let mut n_6972: i64 = b1_;         j_3_9909 = 0;;
        'l7: while ((j_3_9909 as f64) < p_6971[2]) {
            o_3_9907 = i64f(m::round(((((m::sin((((S_6957.d[72].get() * 1.7) + (n_6972 as f64)) - ((j_3_9909 as f64) * 0.3))) * (0.4 + (S_6957.d[0].get() * 0.7))) - (S_6957.d[47].get() * 0.9)) * (j_3_9909 as f64)) / 6.0)));;
            self.f_px_616_3(((1.0 + p_6971[0]) + (o_3_9907 as f64)), ((b_6964 + p_6971[1]) + (j_3_9909 as f64)), &(if ((sn_6965 > 0.5) && (j_3_9909 < 2)) { k_6956.sc_.get() } else { (if ((i32i(j_3_9909) & i32i(1)) != 0) { g2_6967.clone() } else { g_6966.clone() }) }), f64::NAN);
            j_3_9909 = j_3_9909 + 1;
        }
 });
    }

    fn f_house_991(&self, k_7207: &R<S12>, S_7208: &R<S8>, Q_7209: &Arr<Arr<f64>>) {
        let mut b_7210: f64 = f64::NAN;
        let mut L_7211: f64 = f64::NAN;
        let mut w_7212: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7213: Arr<f64> = <Arr<f64>>::u();
        let mut tm_7214: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7215: Arr<f64> = <Arr<f64>>::u();
        let mut rl_7216: Arr<f64> = <Arr<f64>>::u();
        let mut rd_7217: Arr<f64> = <Arr<f64>>::u();
        let mut ins_7218: Arr<f64> = <Arr<f64>>::u();
        let mut i_7219: i64 = 0;
        let mut x_7220: i64 = 0;
        let mut y_7221: f64 = f64::NAN;
        let mut lt_7222: bool = false;
        let mut sn_7223: f64 = f64::NAN;
        let mut op_7224: i64 = 0;
        let mut s_7225: f64 = f64::NAN;
        let mut x2_7226: i64 = 0;
        let mut z_7227: i64 = 0;
        let mut x_2_10030: i64 = 0;
        let mut x_3_10031: i64 = 0;
        b_7210 = S_7208.d[15].get();
        L_7211 = S_7208.d[70].get();
        w_7212 = self.f_nq_750(&k_7207, &Arr::of(vec![255.0, 242.0, 220.0]));
        wd_7213 = self.f_nq_750(&k_7207, &Arr::of(vec![216.0, 188.0, 200.0]));
        tm_7214 = self.f_nq_750(&k_7207, &Arr::of(vec![88.0, 128.0, 156.0]));
        rf_7215 = self.f_nq_750(&k_7207, &Arr::of(vec![240.0, 100.0, 76.0]));
        rl_7216 = self.f_nq_750(&k_7207, &Arr::of(vec![255.0, 156.0, 120.0]));
        rd_7217 = self.f_nq_750(&k_7207, &Arr::of(vec![180.0, 64.0, 96.0]));
        ins_7218 = self.f_mix_615(&self.f_nq_750(&k_7207, &Arr::of(vec![76.0, 72.0, 112.0])), &Arr::of(vec![255.0, 184.0, 96.0]), (0.85 * L_7211));
        lt_7222 = (k_7207.uW_.get() > 0.5);
        sn_7223 = S_7208.d[26].get();
        op_7224 = 0;
        self.f_rect_617_2(80, (24.0 + b_7210), 4, 13, &(if lt_7222 { wd_7213.clone() } else { w_7212.clone() }), f64::NAN);
        self.f_rect_617_2(90, (24.0 + b_7210), 9, 13, &w_7212, f64::NAN);
        self.f_rect_617_2(97, (24.0 + b_7210), 2, 13, &(if lt_7222 { self.f_mix_615(&w_7212, &k_7207.gold_.get(), (0.6 * k_7207.k1_.get())) } else { wd_7213.clone() }), f64::NAN);
        self.f_rect_617_2(84, (24.0 + b_7210), 6, 2, &w_7212, f64::NAN);
        self.f_vl_619_1(80, (24.0 + b_7210), 13, &tm_7214, f64::NAN);
        self.f_vl_619_1(98, (24.0 + b_7210), 13, &tm_7214, f64::NAN);
        self.f_hl_618_2(80, (36.0 + b_7210), 4, &tm_7214, f64::NAN);
        self.f_hl_618_2(90, (36.0 + b_7210), 9, &tm_7214, f64::NAN);
        self.f_vl_619_1(83, (25.0 + b_7210), 12, &tm_7214, f64::NAN);
        self.f_vl_619_1(90, (25.0 + b_7210), 12, &tm_7214, f64::NAN);
        self.f_hl_618_2(83, (25.0 + b_7210), 8, &tm_7214, f64::NAN);
        x_7220 = (6 * (1 - op_7224));;
        if (x_7220 > 0) {
            self.f_rect_617_2(84, (26.0 + b_7210), x_7220, 11, &self.f_nq_750(&k_7207, &Arr::of(vec![72.0, 176.0, 168.0])), f64::NAN);
            if (x_7220 > 4) {
                self.f_vl_619_1(86, (27.0 + b_7210), 9, &self.f_nq_750(&k_7207, &Arr::of(vec![48.0, 132.0, 148.0])), f64::NAN);
                self.f_px_616_2(88, (31.0 + b_7210), &self.f_nq_750(&k_7207, &Arr::of(vec![255.0, 224.0, 136.0])), f64::NAN);
            }
        }
        self.f_rect_617_2(92, (27.0 + b_7210), 5, 6, &tm_7214, f64::NAN);
        self.f_rect_617_2(93, (28.0 + b_7210), 3, 4, &self.f_mix_615(&self.f_nq_750(&k_7207, &Arr::of(vec![84.0, 128.0, 176.0])), &Arr::of(vec![255.0, 204.0, 104.0]), L_7211), f64::NAN);
        self.f_hl_618_2(91, (33.0 + b_7210), 7, &tm_7214, f64::NAN);
        if (sn_7223 > 0.4) {
            self.f_hl_618_2(91, (26.0 + b_7210), 7, &k_7207.sc_.get(), f64::NAN);
        }
        if (sn_7223 > 0.4) {
            self.f_hl_618_2(91, (32.0 + b_7210), 7, &k_7207.sc_.get(), f64::NAN);
        } else {
            Arr::of([92.0, 94.0, 96.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut z_7228: f64 = b0_; let mut n_7229: i64 = b1_;         self.f_px_616_3(z_7228, (32.0 + b_7210), &self.f_nq_750(&k_7207, &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 108.0, 132.0]), Arr::of(vec![255.0, 208.0, 80.0]), Arr::of(vec![255.0, 108.0, 132.0])])).get(n_7229)), f64::NAN);
 });
        }
        self.f_rect_617_2(93, (11.0 + b_7210), 3, 7, &self.f_nq_750(&k_7207, &Arr::of(vec![200.0, 160.0, 176.0])), f64::NAN);
        self.f_hl_618_2(92, (11.0 + b_7210), 5, &(if (sn_7223 > 0.3) { k_7207.sc_.get() } else { self.f_nq_750(&k_7207, &Arr::of(vec![140.0, 108.0, 148.0])) }), f64::NAN);
        i_7219 = 0;;
        'l1: while (i_7219 < 9) {
            y_7221 = (((15 + i_7219) as f64) + b_7210);;
            x_2_10030 = (85 - i64f(m::round(((i_7219 as f64) * 0.8))));;
            x2_7226 = (94 + i64f(m::round(((i_7219 as f64) * 0.8))));
            self.f_hl_618_2(x_2_10030, y_7221, ((x2_7226 - x_2_10030) + 1), &(if (i_7219 > 7) { rd_7217.clone() } else { (if ((i_7219 % 3) == 2) { self.f_mix_615(&rf_7215, &rd_7217, 0.4) } else { rf_7215.clone() }) }), f64::NAN);
            if lt_7222 {
                self.f_hl_618_2((x2_7226 - 2), y_7221, 3, &self.f_mix_615(&rl_7216, &k_7207.gold_.get(), (0.5 * k_7207.k1_.get())), f64::NAN);
            } else {
                self.f_hl_618_2(x_2_10030, y_7221, 3, &rl_7216, f64::NAN);
            }
            if (sn_7223 > 0.06) {
                s_7225 = self.f_clamp_2_0(((sn_7223 * 1.5) - ((i_7219 as f64) * 0.07)), 0, 1);;
                if (s_7225 > 0.4) {
                    z_7227 = x_2_10030;
                    'l2: while (z_7227 <= x2_7226) {
                        if (self.f_hsh_84_0((((z_7227 as f64) * 1.3) + (((i32i(i_7219) >> (1 & 31)) * 7) as f64))) < (if (i_7219 > 6) { ((s_7225 * 0.8) - 0.1) } else { ((s_7225 * 1.3) - 0.1) })) {
                            self.f_px_616_2(z_7227, y_7221, &(if (i_7219 > 6) { self.f_mix_615(&k_7207.sc_.get(), &Q_7209.get(12), 0.14) } else { k_7207.sc_.get() }), f64::NAN);
                        }
                        z_7227 = z_7227 + 1;
                    }
                }
            }
            i_7219 = i_7219 + 1;
        }
        self.f_hl_618_2(85, (15.0 + b_7210), 10, &(if (sn_7223 > 0.3) { k_7207.sc_.get() } else { rl_7216.clone() }), f64::NAN);
        self.f_rect_617_2(89, (18.0 + b_7210), 3, 3, &tm_7214, f64::NAN);
        self.f_px_616_2(90, (19.0 + b_7210), &self.f_mix_615(&self.f_nq_750(&k_7207, &Arr::of(vec![84.0, 128.0, 176.0])), &Arr::of(vec![255.0, 204.0, 104.0]), L_7211), f64::NAN);
        if (S_7208.d[42].get() > 0.1) {
            x_3_10031 = 79;;
            'l3: while (x_3_10031 < 101) {
                if (self.f_hsh_84_0(((x_3_10031 as f64) * 2.7)) > 0.3) {
                    self.f_vl_619_1(x_3_10031, (24.0 + b_7210), i64f(m::round(((1.0 + (3.0 * self.f_hsh_84_0(((x_3_10031 as f64) * 1.9)))) * S_7208.d[42].get()))), &k_7207.wt_.get(), 0.95);
                }
                x_3_10031 = (x_3_10031 + 2);;
            }
        }
        if (L_7211 > 0.03) {
            self.f_gl9_957_0(&k_7207, 94, (30.0 + b_7210), 12, &Arr::of(vec![255.0, 156.0, 72.0]), (L_7211 * ((0.12 + (0.12 * k_7207.uW_.get())) + (0.36 * k_7207.nW_.get()))));
            self.f_gl9_957_0(&k_7207, 94, (40.0 + b_7210), 11, &Arr::of(vec![255.0, 152.0, 56.0]), ((L_7211 * 0.26) * k_7207.nW_.get()));
        }
    }

    fn f_px_616_5(&self, x_4140: i64, y_4141: f64, q_4142: [f64; 3], a_4143: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4142 = q_4142;
        let mut i_4144: i64 = 0;
        if !((((x_4140 >= 0) && (y_4141 >= 0.0)) && (x_4140 < 128)) && (y_4141 < 64.0)) {
            return;
        }
        i_4144 = ((((i32f(y_4141) | i32i(0)) * 128) + (i32i(x_4140) | i32i(0))) * 3);
        if (a_4143.is_nan() || (a_4143 >= 1.0)) {
            l_g_fb_5.set(i_4144, q_4142[0]);;
            l_g_fb_5.set((i_4144 + 1), q_4142[1]);;
            l_g_fb_5.set((i_4144 + 2), q_4142[2]);;
        } else {
            if (a_4143 > 0.0) {
                { let t0 = i_4144; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4142[0] - (l_g_fb_5.geti(i_4144) as f64)) * a_4143)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4144 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4142[1] - (l_g_fb_5.geti((i_4144 + 1)) as f64)) * a_4143)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4144 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4142[2] - (l_g_fb_5.geti((i_4144 + 2)) as f64)) * a_4143)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_jetty_996(&self, k_7254: &R<S12>, S_7255: &R<S8>, Q_7256: &Arr<Arr<f64>>) {
        let mut b_7257: f64 = f64::NAN;
        let mut a_7258: Arr<f64> = <Arr<f64>>::u();
        let mut d_7259: Arr<f64> = <Arr<f64>>::u();
        let mut i_7260: i64 = 0;
        let mut f_7261: f64 = f64::NAN;
        let mut sg_7262: i64 = 0;
        let mut i_2_10041: i64 = 0;
        b_7257 = S_7255.d[15].get();
        a_7258 = self.f_nq_750(&k_7254, &Arr::of(vec![232.0, 196.0, 160.0]));
        d_7259 = self.f_nq_750(&k_7254, &Arr::of(vec![164.0, 120.0, 144.0]));
        f_7261 = S_7255.d[50].get();
        i_7260 = 103;;
        'l1: while (i_7260 < 112) {
            self.f_px_616_2(i_7260, (38.0 + b_7257), &(if (S_7255.d[26].get() > 0.4) { k_7254.sc_.get() } else { (if ((i_7260 % 3) == 0) { d_7259.clone() } else { a_7258.clone() }) }), f64::NAN);
            self.f_px_616_2(i_7260, (39.0 + b_7257), &d_7259, f64::NAN);
            i_7260 = i_7260 + 1;
        }
        i_2_10041 = 0;;
        'l2: while (i_2_10041 < 5) {
            self.f_px_616_2((109 - i_2_10041), (((40 + i_2_10041) as f64) + b_7257), &d_7259, f64::NAN);
            self.f_px_616_2((108 - i_2_10041), (((40 + i_2_10041) as f64) + b_7257), &d_7259, f64::NAN);
            i_2_10041 = i_2_10041 + 1;
        }
        self.f_rect_617_2(110, (25.0 + b_7257), 1, 13, &d_7259, f64::NAN);
        self.f_hl_618_2(106, (25.0 + b_7257), 5, &d_7259, f64::NAN);
        if (S_7255.d[26].get() > 0.4) {
            self.f_hl_618_2(106, (24.0 + b_7257), 5, &k_7254.sc_.get(), f64::NAN);
        }
        sg_7262 = i64f(m::round((((m::sin((S_7255.d[72].get() * 2.2)) * m::min(1.0, S_7255.d[71].get())) * 1.2) - (S_7255.d[71].get() * 0.7))));;
        self.f_px_616_2((106 + (if (sg_7262 > 0) { 1 } else { (if (sg_7262 < 0) { (-1) } else { 0 }) })), (26.0 + b_7257), &d_7259, f64::NAN);
        self.f_rect_617_2((105 + sg_7262), (27.0 + b_7257), 3, 3, &self.f_mix_615(&self.f_nq_750(&k_7254, &Arr::of(vec![156.0, 156.0, 184.0])), &Arr::of(vec![255.0, 204.0, 96.0]), f_7261), f64::NAN);
        if (f_7261 > 0.03) {
            self.f_px_616_5((106 + sg_7262), (28.0 + b_7257), [255.0, 248.0, 220.0], f_7261);
            self.f_gl9_957_0(&k_7254, (106 + sg_7262), (28.0 + b_7257), 13, &Arr::of(vec![255.0, 166.0, 72.0]), (f_7261 * (0.16 + (0.2 * k_7254.nW_.get()))));
            self.f_gl9_957_0(&k_7254, 105, (40.0 + b_7257), 13, &Arr::of(vec![255.0, 152.0, 56.0]), (f_7261 * (0.08 + (0.26 * k_7254.nW_.get()))));
        }
    }

    fn f_garden_994(&self, k_7242: &R<S12>, S_7243: &R<S8>, Q_7244: &Arr<Arr<f64>>, by_7245: f64) {
        let mut g_7246: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7247: Arr<f64> = <Arr<f64>>::u();
        let mut p_7248: Arr<f64> = <Arr<f64>>::u();
        let mut v_7249: f64 = f64::NAN;
        let mut x_7251: f64 = f64::NAN;
        g_7246 = self.f_nq_750(&k_7242, &Arr::of(vec![164.0, 228.0, 132.0]));
        g2_7247 = self.f_nq_750(&k_7242, &Arr::of(vec![60.0, 164.0, 136.0]));
        p_7248 = self.f_nq_750(&k_7242, &Arr::of(vec![216.0, 168.0, 144.0]));
        v_7249 = S_7243.d[26].get();
        self.f_hl_618_2(98, (42.0 + by_7245), 9, &self.f_nq_750(&k_7242, &Arr::of(vec![156.0, 112.0, 144.0])), f64::NAN);
        (Arr::<[f64; 2]>::of(vec![[99.0, 0.0], [102.0, 1.0], [105.0, 0.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_7252: [f64; 2] = b0_; let mut n_7253: i64 = b1_;         x_7251 = q_7252[0];;
        self.f_px_616_3((x_7251 - 1.0), (41.0 + by_7245), &g2_7247, f64::NAN);
        self.f_px_616_3(x_7251, (41.0 + by_7245), &g_7246, f64::NAN);
        self.f_px_616_3((x_7251 + 1.0), (41.0 + by_7245), &g2_7247, f64::NAN);
        self.f_px_616_3(x_7251, (40.0 + by_7245), &(if (v_7249 > 0.35) { k_7242.sc_.get() } else { g_7246.clone() }), f64::NAN);
        self.f_px_616_3((x_7251 + ((if ((i32i(n_7253) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)), (40.0 + by_7245), &(if (v_7249 > 0.5) { k_7242.sc_.get() } else { g2_7247.clone() }), f64::NAN);
 });
    }

    fn f_gl9_957_2(&self, k_6761: &R<S12>, x_6762: i64, y_6763: i64, r_6764: i64, q_6765: &Arr<f64>, a_6766: f64) {
        if k_6761.Q_.get().some() {
            let _ = k_6761.Q_.r().push(R::new(S13 { _0_: Cell::new((x_6762 as f64)), _1_: Cell::new((y_6763 as f64)), _2_: Cell::new((r_6764 as f64)), _3_: JC::new(q_6765.clone()), _4_: Cell::new(a_6766) }));
        } else {
            self.f_halo_956((x_6762 as f64), (y_6763 as f64), (r_6764 as f64), &q_6765, a_6766);
        }
    }

    fn f_rope_997_0(&self, k_7263: &R<S12>, x0_7264: i64, y0_7265: f64, x1_7266: i64, y1_7267: i64, sg_7268: f64) {
        let mut n_7269: i64 = 0;
        let mut i_7270: i64 = 0;
        let mut q_7271: Arr<f64> = <Arr<f64>>::u();
        n_7269 = { let t0 = i64f(m::ceil(m::max(((x1_7266 - x0_7264).abs() as f64), m::abs(((y1_7267 as f64) - y0_7265))))); if (t0 != 0) { t0 } else { 1 } };
        q_7271 = self.f_nq_750(&k_7263, &Arr::of(vec![255.0, 240.0, 216.0]));
        i_7270 = 0;;
        'l1: while (i_7270 <= n_7269) {
            self.f_px_616_0(i64f(m::round(self.f_lerp_3((x0_7264 as f64), (x1_7266 as f64), ((i_7270 as f64) / (n_7269 as f64))))), i64f(m::round((self.f_lerp_3(y0_7265, (y1_7267 as f64), ((i_7270 as f64) / (n_7269 as f64))) + ((((sg_7268 * 4.0) * (i_7270 as f64)) / (n_7269 as f64)) * (1.0 - ((i_7270 as f64) / (n_7269 as f64))))))), &q_7271, 0.9);
            i_7270 = i_7270 + 1;
        }
    }

    fn f_boat_998(&self, k_7272: &R<S12>, S_7273: &R<S8>, Q_7274: &Arr<Arr<f64>>) {
        let mut B_7275: R<S20> = <R<S20>>::u();
        let mut x_7276: i64 = 0;
        let mut y_7277: i64 = 0;
        let mut a_7278: Arr<f64> = <Arr<f64>>::u();
        let mut d_7279: Arr<f64> = <Arr<f64>>::u();
        let mut l_7280: Arr<f64> = <Arr<f64>>::u();
        let mut m_7281: Arr<f64> = <Arr<f64>>::u();
        let mut c_7282: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7283: Arr<f64> = <Arr<f64>>::u();
        let mut r_7284: i64 = 0;
        let mut i_7285: bool = false;
        let mut lt_7286: f64 = f64::NAN;
        let mut hv_7287: f64 = f64::NAN;
        let mut q_7288: Arr<f64> = <Arr<f64>>::u();
        let mut lit_7289: f64 = f64::NAN;
        let mut sh_7290: Arr<f64> = <Arr<f64>>::u();
        let mut yy_7291: i64 = 0;
        let mut bl_7292: f64 = f64::NAN;
        let mut xl_7293: i64 = 0;
        let mut xr_7294: i64 = 0;
        let mut sn_7295: bool = false;
        let mut u_7296: f64 = f64::NAN;
        let mut n_7297: i64 = 0;
        let mut z_7298: f64 = f64::NAN;
        let mut f_7299: i64 = 0;
        let mut z_3_10044: i64 = 0;
        let mut i_3_10047: i64 = 0;
        let mut xl_2_10049: i64 = 0;
        let mut xr_2_10051: i64 = 0;
        B_7275 = S_7273.B_.get();
        x_7276 = i64f(m::round(B_7275.d[4].get()));
        y_7277 = (37 + i64f(m::round(B_7275.d[5].get())));
        a_7278 = self.f_nq_750(&k_7272, &Arr::of(vec![44.0, 156.0, 176.0]));
        d_7279 = self.f_nq_750(&k_7272, &Arr::of(vec![28.0, 100.0, 132.0]));
        l_7280 = self.f_nq_750(&k_7272, &Arr::of(vec![255.0, 240.0, 212.0]));
        m_7281 = self.f_nq_750(&k_7272, &Arr::of(vec![164.0, 120.0, 144.0]));
        c_7282 = self.f_nq_750(&k_7272, &Arr::of(vec![255.0, 244.0, 224.0]));
        c2_7283 = self.f_nq_750(&k_7272, &Arr::of(vec![255.0, 140.0, 84.0]));
        lt_7286 = (k_7272.uW_.get() * S_7273.d[64].get());
        hv_7287 = self.f_clamp_2_2(S_7273.d[71].get(), 0, 1.2);
        lit_7289 = S_7273.B_.r().d[2].get();
        sh_7290 = self.f_nq_750(&k_7272, &Arr::of(vec![212.0, 188.0, 212.0]));
        sn_7295 = (S_7273.d[26].get() > 0.4);
        if (lt_7286 > 0.05) {
            c_7282 = self.f_mix_615(&c_7282, &Arr::of(vec![255.0, 208.0, 112.0]), (0.5 * lt_7286));;
            c2_7283 = self.f_mix_615(&c2_7283, &Arr::of(vec![255.0, 108.0, 48.0]), (0.5 * lt_7286));;
            sh_7290 = self.f_mix_615(&sh_7290, &Arr::of(vec![232.0, 156.0, 112.0]), (0.5 * lt_7286));;
        }
        self.f_rect_617_0(x_7276, (y_7277 - 27), 1, 27, &m_7281, f64::NAN);
        u_7296 = S_7273.d[59].get();
        n_7297 = i64f(m::round((20.0 * u_7296)));
        r_7284 = 0;;
        'l1: while (r_7284 < n_7297) {
            yy_7291 = (((y_7277 - 5) - n_7297) + r_7284);;
            z_7298 = (if (n_7297 > 1) { (((r_7284 as f64) / ((n_7297 - 1) as f64)) * 19.0) } else { 19.0 });;
            bl_7292 = ((m::sin(((z_7298 / 19.0) * 3.141592653589793)) * ((0.6 + (hv_7287 * 2.4)) + (0.5 * m::sin((S_7273.d[72].get() * 2.3))))) * u_7296);;
            i_7285 = ((z_7298 > 11.5) && (z_7298 < 13.5));;
            q_7288 = (if i_7285 { c2_7283.clone() } else { c_7282.clone() });;
            xl_7293 = i64f(m::round((((x_7276 + 1) as f64) - (bl_7292 * 0.3))));;
            xr_7294 = i64f(m::round(((((x_7276 + 1) as f64) + (z_7298 * 0.36)) - (bl_7292 * 0.6))));;
            self.f_hl_618_0(xl_7293, yy_7291, ((xr_7294 - xl_7293) + 1), &q_7288, f64::NAN);
            if (z_7298 > 5.0) {
                self.f_px_616_0(xr_7294, yy_7291, &(if i_7285 { self.f_mix_615(&c2_7283, &sh_7290, 0.5) } else { sh_7290.clone() }), f64::NAN);
            }
            if (z_7298 > 3.0) {
                xl_2_10049 = i64f(m::round(((((x_7276 - 1) as f64) - ((z_7298 - 3.0) * 0.4)) - bl_7292)));;
                xr_2_10051 = i64f(m::round(((((x_7276 - 2) as f64) - ((z_7298 - 3.0) * 0.1)) - (bl_7292 * 0.5))));;
                if (xr_2_10051 >= xl_2_10049) {
                    self.f_hl_618_0(xl_2_10049, yy_7291, ((xr_2_10051 - xl_2_10049) + 1), &(if (k_7272.dw_.get() > 0.5) { c_7282.clone() } else { sh_7290.clone() }), f64::NAN);
                    if (S_7273.d[44].get() > 0.05) {
                        self.f_px_616_1(xl_2_10049, yy_7291, [255.0, 244.0, 216.0], S_7273.d[44].get());
                    }
                }
            }
            r_7284 = r_7284 + 1;
        }
        if (u_7296 < 0.75) {
            z_3_10044 = i64f(m::round((7.0 * m::min(1.0, ((1.0 - u_7296) * 1.5)))));;
            self.f_hl_618_0((x_7276 + 1), (y_7277 - 6), z_3_10044, &c_7282, f64::NAN);
            if (u_7296 < 0.35) {
                self.f_hl_618_0((x_7276 + 1), (y_7277 - 7), (z_3_10044 - 2), &c_7282, f64::NAN);
            }
            self.f_px_616_0((x_7276 + 3), (y_7277 - 6), &c2_7283, f64::NAN);
            if (z_3_10044 > 5) {
                self.f_px_616_0((x_7276 + 6), (y_7277 - 6), &c2_7283, f64::NAN);
            }
            self.f_hl_618_0((x_7276 - 7), (y_7277 - 3), i64f(m::round(((z_3_10044 as f64) * 0.7))), &(if (k_7272.dw_.get() > 0.5) { c_7282.clone() } else { sh_7290.clone() }), f64::NAN);
        }
        self.f_hl_618_0(x_7276, (y_7277 - 5), 9, &m_7281, f64::NAN);
        if sn_7295 {
            self.f_hl_618_0((x_7276 + 1), (y_7277 - (if (u_7296 < 0.35) { 8 } else { 6 })), (if (u_7296 < 0.35) { 5 } else { 8 }), &k_7272.sc_.get(), f64::NAN);
            self.f_px_616_0(x_7276, (y_7277 - 28), &k_7272.sc_.get(), f64::NAN);
        }
        self.f_hl_618_0((x_7276 - 9), (y_7277 - 3), 2, &l_7280, f64::NAN);
        self.f_hl_618_0((x_7276 + 7), (y_7277 - 3), 2, &l_7280, f64::NAN);
        self.f_hl_618_0((x_7276 - 8), (y_7277 - 2), 17, &l_7280, f64::NAN);
        self.f_hl_618_0((x_7276 - 8), (y_7277 - 1), 16, &a_7278, f64::NAN);
        self.f_hl_618_0((x_7276 - 7), y_7277, 15, &self.f_mix_615(&a_7278, &l_7280, 0.2), f64::NAN);
        self.f_hl_618_0((x_7276 - 6), (y_7277 + 1), 13, &a_7278, f64::NAN);
        self.f_hl_618_0((x_7276 - 4), (y_7277 + 2), 9, &d_7279, f64::NAN);
        self.f_hl_618_0((x_7276 - 2), (y_7277 + 3), 5, &d_7279, f64::NAN);
        if (k_7272.uW_.get() > 0.5) {
            self.f_vl_619_0((x_7276 + 7), (y_7277 - 2), 3, &self.f_mix_615(&l_7280, &k_7272.gold_.get(), 0.6), f64::NAN);
        }
        if sn_7295 {
            self.f_hl_618_0((x_7276 - 7), (y_7277 - 3), 13, &k_7272.sc_.get(), f64::NAN);
        }
        if (lit_7289 > 0.03) {
            self.f_vl_619_0((x_7276 + 7), (y_7277 - 9), 6, &m_7281, f64::NAN);
            self.f_rect_617_0((x_7276 + 6), (y_7277 - 11), 3, 3, &self.f_mix_615(&self.f_nq_750(&k_7272, &Arr::of(vec![156.0, 156.0, 184.0])), &Arr::of(vec![255.0, 204.0, 96.0]), lit_7289), f64::NAN);
            self.f_px_616_1((x_7276 + 7), (y_7277 - 10), [255.0, 248.0, 220.0], lit_7289);
            self.f_gl9_957_2(&k_7272, (x_7276 + 7), (y_7277 - 10), 11, &Arr::of(vec![255.0, 166.0, 72.0]), (lit_7289 * (0.16 + (0.22 * k_7272.nW_.get()))));
        }
        f_7299 = i64f(m::round((m::sin(((k_7272.t_.get() * 1.5) + 1.0)) * 1.1)));
        i_3_10047 = 0;;
        'l2: while (i_3_10047 < (2 + i64f(m::round((2.0 * u_7296))))) {
            self.f_hl_618_0(((x_7276 - 6) - i_3_10047), (((y_7277 + 3) + i_3_10047) + (if (i_3_10047 > 1) { f_7299 } else { 0 })), 4, &(if ((i32i(i_3_10047) & i32i(1)) != 0) { self.f_mix_615(&c_7282, &c2_7283, 0.4) } else { c_7282.clone() }), f64::NAN);
            self.f_hl_618_0(((x_7276 + 3) + i_3_10047), (((y_7277 + 3) + i_3_10047) + (if (i_3_10047 > 1) { f_7299 } else { 0 })), 4, &(if ((i32i(i_3_10047) & i32i(1)) != 0) { self.f_mix_615(&c_7282, &c2_7283, 0.4) } else { self.f_mix_615(&c_7282, &Q_7274.get(12), 0.16) }), f64::NAN);
            i_3_10047 = i_3_10047 + 1;
        }
        self.f_rope_997_0(&k_7272, 110, (36.0 + S_7273.d[15].get()), (x_7276 - 8), (y_7277 - 2), (1.6 * (1.0 - m::min(1.0, (S_7273.d[71].get() * 1.6)))));
        self.f_rope_997_0(&k_7272, 105, (38.0 + S_7273.d[15].get()), (x_7276 - 6), (y_7277 + 1), (1.2 * (1.0 - m::min(1.0, S_7273.d[71].get()))));
    }

    fn f_lmask_1017(&self, y0_7457: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_LM_6576 = self.g_LM_6576.sl();
        let mut i_7458: i64 = 0;
        let mut j_7459: i64 = 0;
        let mut n_7460: i64 = 0;
        n_7460 = (47 * 128);
        i_7458 = (y0_7457 * 128);; j_7459 = (i_7458 * 3);;
        'l1: while (i_7458 < n_7460) {
            l_g_LM_6576.seti(i_7458, (if (((m::abs(((l_g_fb_5.geti(j_7459) as f64) - self.g_LB_6577.r().get(j_7459))) + m::abs(((l_g_fb_5.geti((j_7459 + 1)) as f64) - self.g_LB_6577.r().get((j_7459 + 1))))) + m::abs(((l_g_fb_5.geti((j_7459 + 2)) as f64) - self.g_LB_6577.r().get((j_7459 + 2))))) > 36.0) { 1 } else { 0 }));;
            i_7458 = i_7458 + 1; j_7459 = (j_7459 + 3);;
        }
    }

    fn f_ledge_1018(&self, y0_7461: i64, X0_7462: i64, q_7463: &Arr<f64>, r1_7464: f64) {
        let l_g_LM_6576 = self.g_LM_6576.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7465: i64 = 0;
        let mut y_7466: i64 = 0;
        let mut i_7467: i64 = 0;
        let mut j_7468: i64 = 0;
        let mut sg_7469: i64 = 0;
        y_7466 = y0_7461;;
        'l1: while (y_7466 < 47) {
            x_7465 = 1;;
            'l2: while (x_7465 < (128 - 1)) {
                'c2: {
                    i_7467 = ((y_7466 * 128) + x_7465);;
                    if !(l_g_LM_6576.geti(i_7467) != 0) {
                        break 'c2;
                    }
                    sg_7469 = (if (x_7465 < X0_7462) { 1 } else { (-1) });;
                    if ((l_g_LM_6576.geti((i_7467 + sg_7469)) != 0) || !(l_g_LM_6576.geti((i_7467 - sg_7469)) != 0)) {
                        break 'c2;
                    }
                    j_7468 = (i_7467 * 3);;
                    { let t0 = j_7468; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7463.get(0) - (l_g_fb_5.geti(j_7468) as f64)) * r1_7464)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7468 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7463.get(1) - (l_g_fb_5.geti((j_7468 + 1)) as f64)) * r1_7464)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7468 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7463.get(2) - (l_g_fb_5.geti((j_7468 + 2)) as f64)) * r1_7464)); l_g_fb_5.set(t6, t8);  };
                }
                x_7465 = x_7465 + 1;
            }
            y_7466 = y_7466 + 1;
        }
    }

    fn f_lit6_1016(&self, k_7451: &R<S12>, S_7452: &R<S8>, y0_7453: i64, fn_7454: &FnV<dyn Fn(&W) -> f64 + '_>) {
        let mut s_7455: f64 = f64::NAN;
        let mut f_7456: f64 = f64::NAN;
        s_7455 = m::max(k_7451.k1_.get(), k_7451.k2_.get());
        f_7456 = S_7452.d[44].get();
        if ((s_7455 < 0.03) && (f_7456 < 0.03)) {
            let _ = (fn_7454.f())(self);
            return;
        }
        if !self.g_LB_6577.get().some() {
            self.g_LB_6577.set(Ta::<f32>::new((self.g_fb_5.len() as f64)));;
        }
        self.g_LB_6577.r().put(&(self.g_fb_5.slice((((y0_7453 * 128) * 3) as f64), (((47 * 128) * 3) as f64))), (((y0_7453 * 128) * 3) as f64));
        let _ = (fn_7454.f())(self);
        self.f_lmask_1017(y0_7453);
        if (s_7455 > 0.03) {
            self.f_ledge_1018(y0_7453, (if (k_7451.k1_.get() >= k_7451.k2_.get()) { 121 } else { 38 }), &self.f_C_1(&(if (k_7451.k1_.get() >= k_7451.k2_.get()) { k_7451.gold_.get() } else { Arr::of(vec![200.0, 220.0, 255.0]) })), (((if (k_7451.k1_.get() >= k_7451.k2_.get()) { 0.66 } else { 0.36 }) * s_7455) * (1.0 - f_7456)));
        }
        if (f_7456 > 0.03) {
            self.f_ledge_1018(y0_7453, 36, &self.f_C_1(&Arr::of(vec![255.0, 240.0, 216.0])), (0.85 * f_7456));
        }
    }

    fn f_near_1030(&self, k_7541: &R<S12>, S_7542: &R<S8>, Q_7543: &Arr<Arr<f64>>) {
        self.f_lit6_1016(&k_7541, &S_7542, 6, &{ let k_7541 = k_7541.clone(); let S_7542 = S_7542.clone(); let Q_7543 = Q_7543.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          w_.f_arch_971(&k_7541, &S_7542, &Q_7543);
        w_.f_house_991(&k_7541, &S_7542, &Q_7543);
        w_.f_jetty_996(&k_7541, &S_7542, &Q_7543);
        w_.f_garden_994(&k_7541, &S_7542, &Q_7543, S_7542.d[15].get());
        w_.f_boat_998(&k_7541, &S_7542, &Q_7543);
        f64::NAN
 } }); FnV::of(r_) });
    }

    fn f_vl_619_2(&self, x_4162: f64, y_4163: f64, h_4164: i64, q_4165: &Arr<f64>, a_4166: f64) {
        self.f_rect_617_1(x_4162, y_4163, 1, h_4164, &q_4165, a_4166);
    }

    fn f_slides_1003(&self, k_7327: &R<S12>, S_7328: &R<S8>, fresh_7329: bool) {
        let mut on_7330: f64 = f64::NAN;
        let mut p_7331: [f64; 4] = <[f64; 4]>::u();
        let mut t_7332: f64 = f64::NAN;
        let mut x_7333: f64 = f64::NAN;
        let mut y_7334: f64 = f64::NAN;
        let mut i_7335: i64 = 0;
        let mut y0_7336: f64 = f64::NAN;
        let mut f_7337: i64 = 0;
        let mut T_7338: f64 = f64::NAN;
        let mut w_7339: f64 = f64::NAN;
        let mut f_2_10063: i64 = 0;
        let mut T_2_10065: f64 = f64::NAN;
        let mut T_3_10066: f64 = f64::NAN;
        let mut T_4_10067: f64 = f64::NAN;
        let mut T_6_10069: f64 = f64::NAN;
        let mut T_7_10070: f64 = f64::NAN;
        let mut i_2_10071: i64 = 0;
        let mut i_3_10072: i64 = 0;
        let mut i_4_10073: i64 = 0;
        let mut i_5_10074: i64 = 0;
        let mut x_3_10076: f64 = f64::NAN;
        let mut x_4_10077: f64 = f64::NAN;
        let mut x_5_10078: f64 = f64::NAN;
        let mut y_3_10080: f64 = f64::NAN;
        let mut y_4_10081: f64 = f64::NAN;
        let mut y_5_10082: f64 = f64::NAN;
        let mut y_6_10083: f64 = f64::NAN;
        let mut y_7_10084: f64 = f64::NAN;
        on_7330 = S_7328.d[56].get();
        {  let t0 = S_7328.d[4].get(); let t1 = (t0 + k_7327.dt_.get()); S_7328.d[4].set(t1);  };
        if (S_7328.d[5].get() == 0.0) {
            if (((((on_7330 == 9.0) || (on_7330 == 8.0)) || (on_7330 == 7.0)) && (S_7328.d[4].get() > 2.4)) && (S_7328.d[27].get() > 13.0)) {
                {  let t2 = S_7328.d[6].get(); let n_ = t2 + 1.0; S_7328.d[6].set(n_);  };
                S_7328.d[5].set(((if (on_7330 == 9.0) { 1 } else { (if (on_7330 == 8.0) { 2 } else { 3 }) }) as f64));;
                S_7328.d[4].set(0.0);;
            }
            return;
        }
        p_7331 = self.g_SLB_6561.getf((S_7328.d[6].get() % 8.0));;
        t_7332 = S_7328.d[4].get();;
        y0_7336 = (p_7331[1] + (if (p_7331[3] == 1.0) { S_7328.d[11].get() } else { S_7328.d[15].get() }));;
        w_7339 = p_7331[2];;
        if (t_7332 > 3.2) {
            S_7328.d[5].set(0.0);;
            S_7328.d[4].set(0.0);;
            return;
        }
        if (S_7328.d[5].get() == 1.0) {
            if (p_7331[3] == 2.0) {
                f_7337 = (if (p_7331[0] < 90.0) { (-1) } else { 1 });;
                T_7338 = m::min(1.0, (t_7332 / 0.9));;
                i_7335 = 0;;
                'l1: while ((i_7335 as f64) < w_7339) {
                    x_7333 = ((p_7331[0] + ((((i_7335 as f64) - ((1.0 - (T_7338 * T_7338)) * 7.0)) * ((-f_7337) as f64)) * 0.62)) - ((f_7337 * 2) as f64));;
                    y_7334 = ((y0_7336 + 1.0) - (((i_7335 as f64) + ((1.0 - (T_7338 * T_7338)) * 7.0)) * 1.0));;
                    if (t_7332 < 0.9) {
                        self.f_rect_617_1(x_7333, m::max((15.0 + S_7328.d[15].get()), y_7334), 2, 2, &k_7327.wt_.get(), f64::NAN);
                    }
                    i_7335 = i_7335 + 1;
                }
                if (t_7332 >= 0.9) {
                    T_2_10065 = (t_7332 - 0.9);;
                    y_3_10080 = (y0_7336 + ((14.0 * T_2_10065) * T_2_10065));;
                    if (y_3_10080 < (36.0 + S_7328.d[15].get())) {
                        i_2_10071 = 0;;
                        'l2: while (i_2_10071 < 3) {
                            self.f_rect_617_1((p_7331[0] + (((i_2_10071 * 2) - 2) as f64)), ((y_3_10080 - (((i32i(i_2_10071) & i32i(1)) * 2) as f64)) - 1.0), 3, (3 - (i32i(i_2_10071) & i32i(1))), &k_7327.wt_.get(), f64::NAN);
                            i_2_10071 = i_2_10071 + 1;
                        }
                    } else {
                        T_3_10066 = self.f_clamp_2_0(((3.2 - t_7332) * 1.2), 0, 1);;
                        self.f_hl_618_1((p_7331[0] - 3.0), (37.0 + S_7328.d[15].get()), 6, &k_7327.wt_.get(), T_3_10066);
                        self.f_hl_618_1((p_7331[0] - 2.0), (36.0 + S_7328.d[15].get()), 3, &k_7327.wt_.get(), T_3_10066);
                    }
                }
                return;
            }
            i_3_10072 = 0;;
            'l3: while (i_3_10072 < 4) {
                T_4_10067 = ((t_7332 - 0.5) - ((i_3_10072 as f64) * 0.13));;
                x_3_10076 = ((p_7331[0] - (w_7339 / 2.0)) + (((i_3_10072 as f64) * w_7339) / 4.0));;
                y_4_10081 = (if (T_4_10067 < 0.0) { (y0_7336 + m::min(1.6, (t_7332 * 3.0))) } else { ((y0_7336 + 1.6) + ((13.0 * T_4_10067) * T_4_10067)) });;
                if (y_4_10081 < 66.0) {
                    self.f_rect_617_1(x_3_10076, (y_4_10081 - 1.0), 3, (3 + (i32i(i_3_10072) & i32i(1))), &k_7327.wt_.get(), f64::NAN);
                    self.f_hl_618_1(x_3_10076, ((y_4_10081 + 2.0) + ((i32i(i_3_10072) & i32i(1)) as f64)), 2, &self.f_mix_615(&k_7327.wt_.get(), &k_7327.Qq_.r().get(0), 0.5), f64::NAN);
                    self.f_px_616_3((x_3_10076 + 2.0), (y_4_10081 + 1.0), &self.f_mix_615(&k_7327.wt_.get(), &k_7327.Qq_.r().get(0), 0.35), f64::NAN);
                }
                if (T_4_10067 > 0.0) {
                    f_2_10063 = 0;;
                    'l4: while (f_2_10063 < 7) {
                        y_5_10082 = ((y0_7336 + 2.0) + ((((13.0 * T_4_10067) * T_4_10067) * (0.15 + (0.12 * (f_2_10063 as f64)))) * 0.8));;
                        if (y_5_10082 < 64.0) {
                            self.f_rect_617_1((x_3_10076 + ((self.f_hsh_84_1(((f_2_10063 * 3) + i_3_10072)) - 0.5) * (3.0 + (T_4_10067 * 5.0)))), y_5_10082, (1 + (i32i(f_2_10063) & i32i(1))), 1, &k_7327.wt_.get(), self.f_clamp_2_2((1.1 - (T_4_10067 * 0.45)), 0, 0.8));
                        }
                        f_2_10063 = f_2_10063 + 1;
                    }
                }
                i_3_10072 = i_3_10072 + 1;
            }
            return;
        }
        if (S_7328.d[5].get() == 2.0) {
            if (p_7331[3] == 2.0) {
                p_7331 = self.g_SLB_6561.getf(((S_7328.d[6].get() + 1.0) % 8.0));;
            }
            i_4_10073 = 0;;
            'l5: while (i_4_10073 < 3) {
                'c5: {
                    T_6_10069 = (t_7332 - ((i_4_10073 as f64) * 0.35));;
                    if (T_6_10069 < 0.0) {
                        break 'c5;
                    }
                    y_6_10083 = ((y0_7336 + 4.0) + ((26.0 * T_6_10069) * T_6_10069));;
                    x_4_10077 = (p_7331[0] + vg(&([0.0, 4.0, -3.0]), i_4_10073));;
                    if (y_6_10083 > 66.0) {
                        break 'c5;
                    }
                    self.f_vl_619_2(x_4_10077, y_6_10083, (5 - i_4_10073), &k_7327.wt_.get(), f64::NAN);
                    self.f_vl_619_2((x_4_10077 + 1.0), y_6_10083, (3 - (i32i(i_4_10073) >> (1 & 31))), &self.f_mix_615(&k_7327.wt_.get(), &k_7327.Qq_.r().get(1), 0.45), f64::NAN);
                }
                i_4_10073 = i_4_10073 + 1;
            }
            return;
        }
        if (p_7331[3] == 2.0) {
            y0_7336 = (42.0 + S_7328.d[15].get());;
        }
        i_5_10074 = 0;;
        'l6: while (i_5_10074 < 16) {
            'c6: {
                T_7_10070 = (t_7332 - ((i_5_10074 as f64) * 0.11));;
                if (T_7_10070 < 0.0) {
                    break 'c6;
                }
                x_5_10078 = (p_7331[0] + ((self.f_hsh_84_0(((i_5_10074 as f64) * 3.1)) - 0.5) * 4.0));;
                if (T_7_10070 < 0.4) {
                    self.f_rect_617_1((x_5_10078 + ((0.4 - T_7_10070) * ((if ((i32i(i_5_10074) & i32i(1)) != 0) { 14 } else { (-14) }) as f64))), ((y0_7336 - 1.0) - ((0.4 - T_7_10070) * 4.0)), 2, 2, &k_7327.wt_.get(), f64::NAN);
                    break 'c6;
                }
                T_7_10070 = (T_7_10070 - 0.4);;
                y_7_10084 = (y0_7336 + ((24.0 * T_7_10070) * T_7_10070));;
                if (y_7_10084 < 66.0) {
                    self.f_rect_617_1((x_5_10078 + (((self.f_hsh_84_0(((i_5_10074 as f64) * 1.7)) - 0.5) * T_7_10070) * 9.0)), y_7_10084, 2, 2, &k_7327.wt_.get(), f64::NAN);
                }
            }
            i_5_10074 = i_5_10074 + 1;
        }
    }

    fn f_pools_1009(&self, k_7387: &R<S12>, S_7388: &R<S8>, Q_7389: &Arr<Arr<f64>>, v_7390: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7391: i64 = 0;
        let mut j_7392: i64 = 0;
        let mut kb_7393: Ta<f32> = <Ta<f32>>::u();
        let mut sq_7394: Arr<f64> = <Arr<f64>>::u();
        let mut h_7395: f64 = f64::NAN;
        let mut gw_7396: Arr<f64> = <Arr<f64>>::u();
        let mut lv_7397: f64 = f64::NAN;
        let mut h_2_10103: f64 = f64::NAN;
        let mut h_3_10104: f64 = f64::NAN;
        let mut h_5_10106: f64 = f64::NAN;
        kb_7393 = S_7388.kb_.get();
        sq_7394 = self.f_mix_615(&Q_7389.get(12), &Q_7389.get(3), 0.5);
        gw_7396 = self.f_mix_615(&Arr::of(vec![255.0, 246.0, 200.0]), &Q_7389.get(2), 0.3);
        lv_7397 = ((0.2 * v_7390) * (k_7387.dw_.get() + (0.4 * k_7387.uW_.get())));
        i_7391 = 0;; j_7392 = 0;;
        'l1: while (i_7391 < 8192) {
            'c1: {
                if ((i_7391 < (128 * 8)) || (((m::abs(((l_g_fb_5.geti(j_7392) as f64) - kb_7393.get(j_7392))) + m::abs(((l_g_fb_5.geti((j_7392 + 1)) as f64) - kb_7393.get((j_7392 + 1))))) + m::abs(((l_g_fb_5.geti((j_7392 + 2)) as f64) - kb_7393.get((j_7392 + 2))))) < 4.0)) {
                    break 'c1;
                }
                h_7395 = ((((i32i(i_7391) & i32i(127)) as f64) + ((((i32i(i_7391) >> (7 & 31)) - 36) as f64) * 0.9)) - S_7388.d[57].get());;
                h_7395 = (h_7395 - ((i64f(m::round((h_7395 / 104.0))) * 104) as f64));;
                h_2_10103 = (m::abs(h_7395) / 24.0);;
                if (h_2_10103 < 0.95) {
                    h_3_10104 = (self.f_clamp_2_0(((0.95 - h_2_10103) * 5.0), 0, 1) * lv_7397);;
                    { let t0 = j_7392; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((gw_7396.get(0) - (l_g_fb_5.geti(j_7392) as f64)) * h_3_10104)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7392 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((gw_7396.get(1) - (l_g_fb_5.geti((j_7392 + 1)) as f64)) * h_3_10104)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7392 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((gw_7396.get(2) - (l_g_fb_5.geti((j_7392 + 2)) as f64)) * h_3_10104)); l_g_fb_5.set(t6, t8);  };
                    break 'c1;
                }
                h_5_10106 = ((self.f_smooth01_150(h_2_10103, 0.95, 1.2) * 0.32) * v_7390);;
                if (h_5_10106 > 0.0) {
                    { let t9 = j_7392; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((sq_7394.get(0) - (l_g_fb_5.geti(j_7392) as f64)) * h_5_10106)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (j_7392 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((sq_7394.get(1) - (l_g_fb_5.geti((j_7392 + 1)) as f64)) * h_5_10106)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (j_7392 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((sq_7394.get(2) - (l_g_fb_5.geti((j_7392 + 2)) as f64)) * h_5_10106)); l_g_fb_5.set(t15, t17);  };
                }
            }
            i_7391 = i_7391 + 1; j_7392 = (j_7392 + 3);;
        }
    }

    fn f_glide_1011(&self, S_7405: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_GC_6567 = self.g_GC_6567.sl();
        let mut x_7406: i64 = 0;
        let mut y_7407: i64 = 0;
        let mut d_7408: f64 = f64::NAN;
        let mut c_7409: i64 = 0;
        let mut j_7410: i64 = 0;
        let mut f_7411: f64 = f64::NAN;
        let mut m_7412: f64 = f64::NAN;
        let mut l_7413: f64 = f64::NAN;
        let mut o_7414: f64 = f64::NAN;
        let mut b_7415: f64 = f64::NAN;
        let mut e_7416: f64 = f64::NAN;
        let mut i_7417: i64 = 0;
        let mut y_2_10111: i64 = 0;
        let mut j_2_10113: i64 = 0;
        let mut i_2_10115: i64 = 0;
        m_7412 = S_7405.d[16].get();
        l_7413 = S_7405.d[12].get();
        o_7414 = S_7405.d[20].get();
        b_7415 = S_7405.d[8].get();
        if ((((m::abs(m_7412) + m::abs(l_7413)) + m::abs(o_7414)) + m::abs(b_7415)) < 0.01) {
            return;
        }
        x_7406 = 0;;
        'l1: while (x_7406 < 128) {
            'c1: {
                d_7408 = (if (x_7406 < 25) { l_7413 } else { (if (x_7406 < 46) { self.f_lerp_3(l_7413, m_7412, (((x_7406 - 24) as f64) / 22.0)) } else { (if (x_7406 < 111) { m_7412 } else { b_7415 }) }) });;
                if ((m::abs(d_7408) < 0.01) && (((x_7406 < 28) || (x_7406 > 45)) || (m::abs(o_7414) < 0.01))) {
                    break 'c1;
                }
                y_7407 = 0;; j_7410 = (x_7406 * 3);; i_7417 = 0;;
                'l2: while (y_7407 < 64) {
                    l_g_GC_6567.seti(i_7417, l_g_fb_5.geti(j_7410));;
                    l_g_GC_6567.seti((i_7417 + 1), l_g_fb_5.geti((j_7410 + 1)));;
                    l_g_GC_6567.seti((i_7417 + 2), l_g_fb_5.geti((j_7410 + 2)));;
                    y_7407 = y_7407 + 1; j_7410 = (j_7410 + (128 * 3));; i_7417 = (i_7417 + 3);;
                }
                y_2_10111 = 3;;
                'l3: while (y_2_10111 < (64 - 1)) {
                    'c3: {
                        e_7416 = (if (((x_7406 > 27) && (x_7406 < 46)) && (y_2_10111 > 42)) { o_7414 } else { d_7408 });;
                        if (e_7416 == 0.0) {
                            break 'c3;
                        }
                        f_7411 = (if (e_7416 > 0.0) { e_7416 } else { (-e_7416) });;
                        i_2_10115 = (y_2_10111 * 3);;
                        c_7409 = (if (e_7416 > 0.0) { (i_2_10115 - 3) } else { (i_2_10115 + 3) });;
                        j_2_10113 = (((y_2_10111 * 128) + x_7406) * 3);;
                        l_g_fb_5.set(j_2_10113, (l_g_GC_6567.get(i_2_10115) + ((l_g_GC_6567.get(c_7409) - l_g_GC_6567.get(i_2_10115)) * f_7411)));;
                        l_g_fb_5.set((j_2_10113 + 1), (l_g_GC_6567.get((i_2_10115 + 1)) + ((l_g_GC_6567.get((c_7409 + 1)) - l_g_GC_6567.get((i_2_10115 + 1))) * f_7411)));;
                        l_g_fb_5.set((j_2_10113 + 2), (l_g_GC_6567.get((i_2_10115 + 2)) + ((l_g_GC_6567.get((c_7409 + 2)) - l_g_GC_6567.get((i_2_10115 + 2))) * f_7411)));;
                    }
                    y_2_10111 = y_2_10111 + 1;
                }
            }
            x_7406 = x_7406 + 1;
        }
    }

    fn f_lap_1012(&self, k_7418: &R<S12>, S_7419: &R<S8>, B_7420: &Ta<f32>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7421: i64 = 0;
        let mut y_7422: i64 = 0;
        let mut z_7423: f64 = f64::NAN;
        let mut j_7424: i64 = 0;
        let mut cv_7426: f64 = f64::NAN;
        let mut td_7427: f64 = f64::NAN;
        let mut i_7428: i64 = 0;
        cv_7426 = S_7419.d[28].get();
        td_7427 = 0.0;
        if (cv_7426 < 0.2) {
            return;
        }
        i_7428 = 0;;
        'l1: while (i_7428 < 12) {
            td_7427 = (td_7427 + (S_7419.w_.r().get(i_7428) * self.g_TDE_6571.get(i_7428)));;
            i_7428 = i_7428 + 1;
        }
        td_7427 = (td_7427 * (5.5 + (5.5 * m::sin(((k_7418.t_.get() * 0.21) + 0.3)))));;
        y_7422 = 42.max((52 - i64f(m::ceil(td_7427))));;
        'l2: while (y_7422 < 64) {
            x_7421 = 0;;
            'l3: while (x_7421 < 128) {
                'c3: {
                    z_7423 = (((((((y_7422 - 60) as f64) + td_7427) + (self.f_n2_944_0((((x_7421 as f64) * 0.09) + (S_7419.d[36].get() * 9.0)), (((y_7422 as f64) * 0.16) + (k_7418.t_.get() * 0.06))) * 8.0)) * 0.2) * cv_7426) + ((cv_7426 - 0.75) * 0.5));;
                    if (z_7423 <= 0.0) {
                        break 'c3;
                    }
                    if (z_7423 > 0.9) {
                        z_7423 = 0.9;;
                    }
                    j_7424 = (((y_7422 * 128) + x_7421) * 3);;
                    { let t0 = j_7424; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((B_7420.get(j_7424) - (l_g_fb_5.geti(j_7424) as f64)) * z_7423)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7424 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((B_7420.get((j_7424 + 1)) - (l_g_fb_5.geti((j_7424 + 1)) as f64)) * z_7423)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7424 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((B_7420.get((j_7424 + 2)) - (l_g_fb_5.geti((j_7424 + 2)) as f64)) * z_7423)); l_g_fb_5.set(t6, t8);  };
                }
                x_7421 = x_7421 + 1;
            }
            y_7422 = y_7422 + 1;
        }
    }

    fn f_bank_973(&self, k_6973: &R<S12>, S_6974: &R<S8>, Q_6975: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6976: f64 = f64::NAN;
        let mut i_6977: i64 = 0;
        let mut x_6978: i64 = 0;
        let mut y_6979: i64 = 0;
        let mut j_6980: i64 = 0;
        let mut u_6981: f64 = f64::NAN;
        let mut z_6982: f64 = f64::NAN;
        let mut v_6983: f64 = f64::NAN;
        let mut q_6984: Arr<f64> = <Arr<f64>>::u();
        let mut R_6985: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut xs_6986: f64 = f64::NAN;
        let mut w_6987: f64 = f64::NAN;
        let mut f_6988: f64 = f64::NAN;
        let mut A_6989: Ta<f32> = <Ta<f32>>::u();
        let mut B_6990: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9910: i64 = 0;
        a_6976 = 0.0;
        f_6988 = m::min(1.0, (S_6974.d[30].get() / ((64 + 4) as f64)));
        A_6989 = S_6974.fA_.r().v_.get();
        B_6990 = S_6974.fB_.r().v_.get();
        i_6977 = 0;;
        'l1: while (i_6977 < 12) {
            a_6976 = (a_6976 + (S_6974.w_.r().get(i_6977) * self.g_BNK_6520.get(i_6977)));;
            i_6977 = i_6977 + 1;
        }
        if (a_6976 < 0.03) {
            return;
        }
        R_6985 = self.f_ramp24_955(&Arr::<Arr<f64>>::of(vec![Q_6975.get(3), Q_6975.get(4), Q_6975.get(5), Q_6975.get(5), Q_6975.get(6)]));;
        xs_6986 = (176.0 - (S_6974.d[2].get() % 230.0));;
        x_6978 = 0.max(i64f(m::floor((xs_6986 - 48.0))));;
        'l2: while ((x_6978 as f64) < m::min(128.0, (xs_6986 + 48.0))) {
            u_6981 = (((x_6978 as f64) - xs_6986) / 48.0);;
            w_6987 = ((1.0 - (u_6981 * u_6981)) * a_6976);;
            y_6979 = 44;;
            'l3: while (y_6979 < 64) {
                'c3: {
                    i_2_9910 = ((y_6979 * 128) + x_6978);;
                    z_6982 = (A_6989.get(i_2_9910) + ((B_6990.get(i_2_9910) - A_6989.get(i_2_9910)) * f_6988));;
                    v_6983 = ((((z_6982 * 0.75) + (w_6987 * (0.35 + (((y_6979 - 44) as f64) * 0.055)))) - 0.98) * 3.4);;
                    if (v_6983 <= 0.0) {
                        break 'c3;
                    }
                    if (v_6983 > 0.93) {
                        v_6983 = 0.93;;
                    }
                    q_6984 = R_6985.get((i32f(((0.2 + (z_6982 * 0.8)) * 23.9)) | i32i(0)));;
                    j_6980 = (i_2_9910 * 3);;
                    { let t0 = j_6980; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6984.get(0) - (l_g_fb_5.geti(j_6980) as f64)) * v_6983)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6980 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6984.get(1) - (l_g_fb_5.geti((j_6980 + 1)) as f64)) * v_6983)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6980 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6984.get(2) - (l_g_fb_5.geti((j_6980 + 2)) as f64)) * v_6983)); l_g_fb_5.set(t6, t8);  };
                }
                y_6979 = y_6979 + 1;
            }
            x_6978 = x_6978 + 1;
        }
    }

    fn f_leaves_1007(&self, k_7370: &R<S12>, S_7371: &R<S8>) {
        let mut L_7372: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7373: i64 = 0;
        let mut q_7374: Arr<f64> = <Arr<f64>>::u();
        let mut w_7375: Ta<f64> = <Ta<f64>>::u();
        let mut r_7376: f64 = f64::NAN;
        let mut LC_7377: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wn_7378: f64 = f64::NAN;
        let mut x_7379: f64 = f64::NAN;
        L_7372 = S_7371.lv_.get();
        w_7375 = S_7371.w_.get();
        r_7376 = ((((((if ((k_7370.t_.get() % 17.0) < 2.4) { ((5.5 * (1.0 - S_7371.d[26].get())) * self.f_clamp_2_0((1.0 - S_7371.d[40].get()), 0, 1)) } else { 0.0 }) + (0.7 * (1.0 - S_7371.d[26].get()))) + (8.0 * w_7375.get(2))) + (14.0 * w_7375.get(11))) + (0.8 * w_7375.get(3))) + ((if (S_7371.d[31].get() > (S_7371.d[35].get() + 0.01)) { 5 } else { 0 }) as f64));
        LC_7377 = Arr::<Arr<f64>>::of(vec![k_7370.Qq_.r().get(17), k_7370.Qq_.r().get(18), self.f_nq_750(&k_7370, &Arr::of(vec![255.0, 148.0, 84.0]))]);
        wn_7378 = S_7371.d[71].get();
        if ((self.rng.next() < (r_7376 * k_7370.dt_.get())) && (L_7372.len() < 44)) {
            x_7379 = (56.0 + (self.rng.next() * 22.0));;
            let _ = L_7372.push(Arr::<f64>::of(vec![x_7379, ((S_7371.d[15].get() + 6.0) + (self.rng.next() * (self.g_BOT_6536.r().get((i32f(x_7379) | i32i(0))) - 6.0))), (self.rng.next() * 6.0), ((i32f((self.rng.next() * 3.0)) | i32i(0)) as f64), self.rng.next()]));
        }
        i_7373 = (L_7372.len() - 1);;
        'l1: while (i_7373 >= 0) {
            'c1: {
                q_7374 = L_7372.get(i_7373);;
                {  let t0 = q_7374.get(0); let t1 = (t0 - ((k_7370.dt_.get() * (3.0 + (wn_7378 * 38.0))) * (0.7 + (q_7374.get(4) * 0.5)))); q_7374.set(0, t1);  };
                {  let t2 = q_7374.get(1); let t3 = (t2 + (k_7370.dt_.get() * ((4.4 + (m::sin(((k_7370.t_.get() * 2.0) + q_7374.get(2))) * 3.4)) + ((wn_7378 * 2.0) * m::sin(((k_7370.t_.get() * 1.3) + q_7374.get(2))))))); q_7374.set(1, t3);  };
                if ((q_7374.get(0) < -2.0) || (q_7374.get(1) > 65.0)) {
                    let _ = L_7372.splice((i_7373 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_rect_617_1((q_7374.get(0) + (m::sin(((k_7370.t_.get() * 1.7) + q_7374.get(2))) * 1.4)), q_7374.get(1), 2, (if (m::sin(((k_7370.t_.get() * 5.0) + q_7374.get(2))) > 0.0) { 1 } else { 2 }), &LC_7377.getf(q_7374.get(3)), f64::NAN);
            }
            i_7373 = i_7373 - 1;
        }
    }

    fn f_land_1004(&self, S_7340: &R<S8>, x_7341: f64) -> [f64; 2] {
        let mut r_7342: f64 = f64::NAN;
        let mut i_7343: i64 = 0;
        r_7342 = self.rng.next();
        i_7343 = self.f_clamp_2_3((i32f(x_7341) | i32i(0)), 0, 127);
        if ((((i_7343 > 54) && (i_7343 < 80)) && (self.g_TOP_6535.r().get(i_7343) < 40.0)) && (r_7342 < 0.6)) {
            return [((self.g_TOP_6535.r().get(i_7343) + 1.0) + (self.rng.next() * 6.0)), 1.0];
        }
        if (((i_7343 > 78) && (i_7343 < 101)) && (r_7342 < 0.6)) {
            return [((16.0 + (m::abs(((i_7343 as f64) - 89.5)) * 0.7)) + (self.rng.next() * 2.0)), 1.0];
        }
        if (((i_7343 > 47) && (i_7343 < 109)) && (r_7342 < 0.86)) {
            return [((37.0 + S_7340.d[15].get()) + (self.rng.next() * 5.0)), 1.0];
        }
        if ((i_7343 < 26) && (r_7342 < 0.7)) {
            return [((41.0 + S_7340.d[11].get()) + (self.rng.next() * 2.0)), 1.0];
        }
        if (((i_7343 > 24) && (i_7343 < 48)) && (r_7342 < 0.3)) {
            return [self.f_by9_988_0(&S_7340, i_7343), 1.0];
        }
        if ((i_7343 > 111) && (r_7342 < 0.4)) {
            return [36.0, 1.0];
        }
        return [(48.0 + (self.rng.next() * 18.0)), 0.0];
    }

    fn f_pick_1006(&self, q_7363: &R<S22>, warm_7364: f64, I_7346: &Ta<f64>, S_7345: &R<S8>) {
        let mut r_7365: f64 = f64::NAN;
        let mut z_7366: f64 = f64::NAN;
        let mut m_7367: i64 = 0;
        let mut L_7368: [f64; 2] = <[f64; 2]>::u();
        let mut X_7369: f64 = f64::NAN;
        r_7365 = self.rng.next();
        z_7366 = 0.0;
        q_7363.k_.set(-1.0);;
        m_7367 = 0;;
        'l1: while (m_7367 < 6) {
            z_7366 = (z_7366 + I_7346.get(m_7367));;
            if (r_7365 < z_7366) {
                q_7363.k_.set((m_7367 as f64));;
                break 'l1;
            }
            m_7367 = m_7367 + 1;
        }
        q_7363.w_.set((self.rng.next() * 0.9));;
        if (q_7363.k_.get() < 0.0) {
            return;
        }
        q_7363.y_.set((if tr(warm_7364) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7363.s_.set((-(vgf(&([0.12, 0.02, 0.12, 0.24, 0.3, 0.8]), q_7363.k_.get()))));;
        X_7369 = (self.rng.next() * 128.0);
        L_7368 = self.f_land_1004(&S_7345, X_7369);;
        q_7363.l_.set(L_7368[0]);;
        q_7363.g_.set(L_7368[1]);;
        q_7363.x_.set((X_7369 - (q_7363.s_.get() * (q_7363.l_.get() - q_7363.y_.get()))));;
        q_7363.b_.set(0.0);;
        q_7363.h_.set((self.rng.next() * 6.0));;
        q_7363.v_.set(((vgf(&([66.0, 104.0, 74.0, 52.0, 6.5, 92.0]), q_7363.k_.get()) * (0.85 + (self.rng.next() * 0.3))) * (if (q_7363.k_.get() == 4.0) { (0.8 + (q_7363.f_.get() * 0.3)) } else { 1.0 })));;
        if (q_7363.y_.get() > q_7363.l_.get()) {
            q_7363.y_.set((q_7363.l_.get() - 1.0));;
        }
    }

    fn f_fall_1005(&self, k_7344: &R<S12>, S_7345: &R<S8>) {
        let mut I_7346: Ta<f64> = <Ta<f64>>::u();
        let mut i_7347: i64 = 0;
        let mut q_7348: R<S22> = <R<S22>>::u();
        let mut n_7349: i64 = 0;
        let mut x_7350: f64 = f64::NAN;
        let mut y_7351: f64 = f64::NAN;
        let mut j_7352: i64 = 0;
        let mut A_7353: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut to_7354: [f64; 6] = <[f64; 6]>::u();
        let mut sum_7355: f64 = f64::NAN;
        let mut c1_7357: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7358: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7359: Arr<f64> = <Arr<f64>>::u();
        let mut ny_7360: f64 = f64::NAN;
        let mut L_7361: f64 = f64::NAN;
        let mut f_7362: f64 = f64::NAN;
        let mut i_2_10085: i64 = 0;
        let mut i_3_10086: i64 = 0;
        let mut i_4_10087: i64 = 0;
        let mut i_5_10088: i64 = 0;
        let mut i_6_10089: i64 = 0;
        let mut q_3_10091: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10093: i64 = 0;
        let mut y_2_10095: i64 = 0;
        let mut j_3_10098: i64 = 0;
        I_7346 = S_7345.I_.get();
        n_7349 = 190;
        A_7353 = S_7345.dp_.get();
        to_7354 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        if (S_7345.d[27].get() > 2.6) {
            if (S_7345.d[56].get() == 5.0) {
                to_7354[0] = 0.42;;
            }
            if (S_7345.d[56].get() == 6.0) {
                to_7354[1] = 0.95;;
            }
            if (S_7345.d[56].get() == 7.0) {
                to_7354[2] = 0.32;;
            }
            if (S_7345.d[56].get() == 8.0) {
                to_7354[3] = 0.42;;
            }
            if (S_7345.d[56].get() == 9.0) {
                to_7354[4] = 0.44;;
            }
            if (S_7345.d[56].get() == 11.0) {
                to_7354[5] = 0.7;;
            }
        }
        i_7347 = 0;;
        'l1: while (i_7347 < 6) {
            I_7346.set(i_7347, (if (vg(&to_7354, i_7347) > I_7346.get(i_7347)) { m::min(vg(&to_7354, i_7347), (I_7346.get(i_7347) + (k_7344.dt_.get() * (0.012 + (I_7346.get(i_7347) * 0.45))))) } else { m::max(vg(&to_7354, i_7347), (I_7346.get(i_7347) - (k_7344.dt_.get() * (0.02 + (I_7346.get(i_7347) * 0.4))))) }));;
            i_7347 = i_7347 + 1;
        }
        sum_7355 = m::min(1.0, (((((I_7346.get(0) + I_7346.get(1)) + I_7346.get(2)) + I_7346.get(3)) + I_7346.get(4)) + I_7346.get(5)));
        if !A_7353.clone().some() {
            A_7353 = {  let t0 = Arr::<R<S22>>::of(vec![]); S_7345.dp_.set(t0.clone()); t0 };;
            i_2_10085 = 0;;
            'l2: while (i_2_10085 < n_7349) {
                let _ = A_7353.push(R::new(S22 { k_: Cell::new(-1.0), w_: Cell::new(0.0), f_: Cell::new((if ((i_2_10085 % 3) != 0) { 1.0 } else { 0.7 })), y_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), l_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), x_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), vy_: Cell::new(f64::NAN) }));
                i_2_10085 = i_2_10085 + 1;
            }
            S_7345.sp_.set(Arr::<Arr<f64>>::of(vec![]));;
            if (S_7345.d[27].get() > 90.0) {
                i_3_10086 = 0;;
                'l3: while (i_3_10086 < 6) {
                    I_7346.set(i_3_10086, vg(&to_7354, i_3_10086));;
                    i_3_10086 = i_3_10086 + 1;
                }
                i_4_10087 = 0;;
                'l4: while (i_4_10087 < n_7349) {
                    self.f_pick_1006(&A_7353.get(i_4_10087), 1.0, &I_7346, &S_7345);
                    i_4_10087 = i_4_10087 + 1;
                }
            }
        }
        c1_7357 = self.f_nq_750(&k_7344, &Arr::of(vec![244.0, 250.0, 255.0]));
        c2_7358 = self.f_nq_750(&k_7344, &Arr::of(vec![188.0, 204.0, 240.0]));
        cs_7359 = k_7344.wt_.get();
        if (k_7344.dw_.get() < 1.0) {
            c1_7357 = self.f_mix_615(&c1_7357, &Arr::of(vec![196.0, 216.0, 248.0]), (0.5 * (1.0 - k_7344.dw_.get())));;
        }
        i_5_10088 = 0;;
        'l5: while (i_5_10088 < n_7349) {
            'c5: {
                q_7348 = A_7353.get(i_5_10088);;
                if (q_7348.k_.get() < 0.0) {
                    {  let t1 = q_7348.w_.get(); let t2 = (t1 - k_7344.dt_.get()); q_7348.w_.set(t2);  };
                    if ((q_7348.w_.get() < 0.0) && (sum_7355 > 0.004)) {
                        self.f_pick_1006(&q_7348, f64::NAN, &I_7346, &S_7345);
                    }
                    break 'c5;
                }
                if tr(q_7348.b_.get()) {
                    {  let t3 = q_7348.vy_.get(); let t4 = (t3 + (95.0 * k_7344.dt_.get())); q_7348.vy_.set(t4);  };
                    {  let t5 = q_7348.y_.get(); let t6 = (t5 + (q_7348.vy_.get() * k_7344.dt_.get())); q_7348.y_.set(t6);  };
                    {  let t7 = q_7348.x_.get(); let t8 = (t7 + (q_7348.s_.get() * k_7344.dt_.get())); q_7348.x_.set(t8);  };
                    if (((q_7348.y_.get() > q_7348.l_.get()) && (q_7348.x_.get() > 47.0)) && (q_7348.x_.get() < 109.0)) {
                        q_7348.y_.set(q_7348.l_.get());;
                        {  let t9 = q_7348.b_.get(); let n_ = t9 + 1.0; q_7348.b_.set(n_);  };
                        q_7348.vy_.set(-15.0);;
                        if (q_7348.b_.get() > 5.0) {
                            q_7348.k_.set(-1.0);;
                            break 'c5;
                        }
                    }
                    if (q_7348.y_.get() > 66.0) {
                        q_7348.k_.set(-1.0);;
                        break 'c5;
                    }
                    self.f_rect_617_1(q_7348.x_.get(), (q_7348.y_.get() - 1.0), 2, 2, &cs_7359, f64::NAN);
                    break 'c5;
                }
                {  let t10 = q_7348.y_.get(); let t11 = (t10 + (q_7348.v_.get() * k_7344.dt_.get())); q_7348.y_.set(t11);  };
                {  let t12 = q_7348.x_.get(); let t13 = (t12 + ((q_7348.v_.get() * q_7348.s_.get()) * k_7344.dt_.get())); q_7348.x_.set(t13);  };
                if (q_7348.y_.get() >= q_7348.l_.get()) {
                    if ((q_7348.k_.get() == 2.0) && tr(q_7348.g_.get())) {
                        q_7348.b_.set(1.0);;
                        q_7348.vy_.set((-18.0 - (self.rng.next() * 12.0)));;
                        q_7348.s_.set(((self.rng.next() * 18.0) - 9.0));;
                        if (q_7348.l_.get() < 34.0) {
                            q_7348.l_.set(40.0);;
                        }
                        break 'c5;
                    }
                    if (((q_7348.k_.get() != 4.0) && tr(q_7348.g_.get())) && (S_7345.sp_.r().len() < 46)) {
                        let _ = S_7345.sp_.r().push(Arr::<f64>::of(vec![q_7348.x_.get(), q_7348.l_.get(), 0.0]));
                    }
                    self.f_pick_1006(&q_7348, f64::NAN, &I_7346, &S_7345);
                    if (q_7348.k_.get() >= 0.0) {
                        ny_7360 = (-2.0 - (self.rng.next() * 20.0));
                        {  let t14 = q_7348.x_.get(); let t15 = (t14 + (q_7348.s_.get() * (ny_7360 - q_7348.y_.get()))); q_7348.x_.set(t15);  };
                        q_7348.y_.set(ny_7360);;
                    }
                    break 'c5;
                }
                x_7350 = q_7348.x_.get();;
                y_7351 = q_7348.y_.get();;
                if (q_7348.k_.get() == 4.0) {
                    x_2_10093 = i64f(m::round((x_7350 + (m::sin(((k_7344.t_.get() * 0.9) + q_7348.h_.get())) * 1.8))));;
                    y_2_10095 = i64f(m::round(y_7351));;
                    if (q_7348.f_.get() == 1.0) {
                        self.f_rect_617_0(x_2_10093, y_2_10095, 2, 2, &cs_7359, f64::NAN);
                    } else {
                        self.f_px_616_0(x_2_10093, y_2_10095, &cs_7359, f64::NAN);
                    }
                    break 'c5;
                }
                if (q_7348.k_.get() == 2.0) {
                    self.f_rect_617_1(x_7350, y_7351, 2, 2, &cs_7359, f64::NAN);
                    break 'c5;
                }
                if (q_7348.k_.get() == 3.0) {
                    if ((i32i(i_5_10088) & i32i(1)) != 0) {
                        self.f_px_616_3(x_7350, y_7351, &cs_7359, f64::NAN);
                        self.f_px_616_3((x_7350 + 1.0), y_7351, &cs_7359, f64::NAN);
                        self.f_px_616_3(x_7350, (y_7351 + 1.0), &c2_7358, f64::NAN);
                    } else {
                        j_7352 = 0;;
                        'l6: while (j_7352 < 3) {
                            self.f_px_616_3((x_7350 - ((j_7352 as f64) * q_7348.s_.get())), (y_7351 - (j_7352 as f64)), &c2_7358, (0.9 - ((j_7352 as f64) * 0.2)));
                            j_7352 = j_7352 + 1;
                        }
                    }
                    break 'c5;
                }
                L_7361 = (vgf(&([4.0, 9.0, 0.0, 0.0, 0.0, 6.0]), q_7348.k_.get()) - ((if (q_7348.f_.get() < 1.0) { 2 } else { 0 }) as f64));
                j_3_10098 = 0;;
                'l7: while ((j_3_10098 as f64) < L_7361) {
                    self.f_px_616_3((x_7350 - ((j_3_10098 as f64) * q_7348.s_.get())), (y_7351 - (j_3_10098 as f64)), &(if ((j_3_10098 < 2) && (q_7348.f_.get() == 1.0)) { c1_7357.clone() } else { c2_7358.clone() }), ((if (q_7348.f_.get() < 1.0) { 0.5 } else { 0.85 }) * (1.0 - (((j_3_10098 as f64) / L_7361) * 0.6))));
                    j_3_10098 = j_3_10098 + 1;
                }
            }
            i_5_10088 = i_5_10088 + 1;
        }
        i_6_10089 = (S_7345.sp_.r().len() - 1);;
        'l8: while (i_6_10089 >= 0) {
            'c8: {
                q_3_10091 = S_7345.sp_.r().get(i_6_10089);;
                {  let t16 = q_3_10091.get(2); let t17 = (t16 + (k_7344.dt_.get() * 3.6)); q_3_10091.set(2, t17);  };
                if (q_3_10091.get(2) > 1.0) {
                    let _ = S_7345.sp_.r().splice((i_6_10089 as f64), 1.0, vec![]);
                    break 'c8;
                }
                f_7362 = q_3_10091.get(2);
                self.f_px_616_3(((q_3_10091.get(0) - 1.0) - (f_7362 * 2.0)), ((q_3_10091.get(1) - 1.0) - f_7362), &c1_7357, (0.75 * (1.0 - f_7362)));
                self.f_px_616_3(((q_3_10091.get(0) + 1.0) + (f_7362 * 2.0)), ((q_3_10091.get(1) - 1.0) - f_7362), &c1_7357, (0.75 * (1.0 - f_7362)));
            }
            i_6_10089 = i_6_10089 - 1;
        }
    }

    fn f_anon_1036(&self, c_7555: &R<S9>, o_7556: &R<S0>) {
        let mut k_7557: R<S12> = <R<S12>>::u();
        let mut t_7558: f64 = f64::NAN;
        let mut S_7559: R<S8> = <R<S8>>::u();
        let mut i_7561: i64 = 0;
        let mut q_7564: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut v_7565: f64 = f64::NAN;
        let mut on_7566: f64 = f64::NAN;
        let mut fresh_7568: bool = false;
        let mut w_7569: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7570: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7571: f64 = f64::NAN;
        let mut gq_7572: Arr<f64> = <Arr<f64>>::u();
        let mut fq_7573: Arr<f64> = <Arr<f64>>::u();
        let mut fg_7574: f64 = f64::NAN;
        let mut i_3_10164: i64 = 0;
        k_7557 = self.f_wk_88(&c_7555, &o_7556);
        t_7558 = k_7557.t_.get();
        S_7559 = c_7555.st_.r().fi9_.get();
        on_7566 = (if (o_7556.page_.get().some() && !((self.g_IX_6462.dg(o_7556.page_.get())).is_nan())) { self.g_IX_6462.dg(o_7556.page_.get()) } else { ((if k_7557.storm_.get() { 11 } else { (if k_7557.snow_.get() { 9 } else { (if k_7557.rain_.get() { 5 } else { (if k_7557.cloudy_.get() { 3 } else { (if (o_7556.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7568 = !S_7559.clone().some();
        self.f_figures_1023(&k_7557);
        k_7557.fl_.set(0.0);;
        self.f_country_958();
        self.f_plant_977();
        self.f_isles_962();
        if !S_7559.clone().some() {
            S_7559 = { let t0 = c_7555.st_.get(); let t1 = self.f_state0_1021(); t0.fi9_.set(t1.clone()); t1 };;
            S_7559.d[56].set(on_7566);;
            S_7559.w_.set(Ta::<f64>::new(12.0));;
            S_7559.v_.set(Ta::<f64>::new(12.0));;
            S_7559.d[27].set(99.0);;
            S_7559.d[25].set(99.0);;
            S_7559.d[68].set(0.0);;
            S_7559.d[36].set(3.0);;
            S_7559.d[37].set(k_7557.el_.get());;
            S_7559.d[26].set(self.g_COV_6595.getf(on_7566));;
            S_7559.d[40].set(self.g_FWS_6591.getf(on_7566));;
            S_7559.d[38].set(self.g_FLW_6592.getf(on_7566));;
            S_7559.d[31].set(self.g_DEN_6594.getf(on_7566));;
            S_7559.d[71].set(self.g_WIN_6593.getf(on_7566));;
            S_7559.d[42].set(self.g_ICE_6596.getf(on_7566));;
            S_7559.d[43].set(self.g_ICE_6596.getf(on_7566));;
            S_7559.I_.set(Ta::<f64>::new(6.0));;
            S_7559.c_.set(R::new(S21 {  }));;
            S_7559.d[72].set(0.0);;
            S_7559.d[58].set(0.0);;
            S_7559.d[69].set(0.0);;
            S_7559.d[23].set(-1.0);;
            S_7559.d[24].set(0.0);;
            S_7559.d[41].set(75.0);;
            S_7559.lv_.set(Arr::<Arr<f64>>::of(vec![]));;
            S_7559.d[51].set(0.0);;
            S_7559.d[48].set(3.0);;
            S_7559.d[45].set(0.0);;
            S_7559.d[52].set(37.0);;
            S_7559.d[53].set(10.0);;
            S_7559.d[70].set(0.0);;
            S_7559.d[50].set(0.0);;
            S_7559.d[62].set(1.0);;
            S_7559.d[57].set(58.0);;
            S_7559.d[33].set(0.0);;
            S_7559.d[49].set(0.0);;
            S_7559.d[1].set(0.0);;
            S_7559.d[2].set(95.0);;
            S_7559.d[3].set(0.6);;
            S_7559.d[4].set(0.0);;
            S_7559.d[5].set(0.0);;
            S_7559.d[6].set(0.0);;
            S_7559.d[0].set(0.0);;
            S_7559.d[47].set(0.0);;
            S_7559.d[44].set(0.0);;
            S_7559.d[65].set(self.g_WIN_6593.getf(on_7566));;
            S_7559.d[15].set(0.0);;
            S_7559.d[11].set(0.0);;
            S_7559.d[19].set(0.0);;
            {  let t2 = self.f_put_1022(&{ let t3: f64 = 0.5; let t4: f64 = 0.5; let t5: f64 = 0.5; let t6: f64 = 0.5; let t7: f64 = 0.5; let t8: f64 = 0.5; R::new(S20 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8)], x: Default::default() }) }, &{ let t9: f64 = 119.0; let t10: f64 = 0.0; let t11: f64 = 1.2; let t12: f64 = 0.0; let t13: f64 = 0.0; let t14: f64 = 119.0; R::new(S25 { d: [Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default(), ord: Ord_::of(vec![Sym(122), Sym(123), Sym(137), Sym(99), Sym(110), Sym(138)]) }) }); S_7559.B_.set(t2); };
            S_7559.d[67].set(1.0);;
            S_7559.d[63].set(0.0);;
            S_7559.d[32].set((true as i64 as f64));;
            S_7559.d[59].set(0.0);;
            S_7559.d[39].set(0.0);;
            S_7559.dp_.set(<Arr<R<S22>>>::u());;
            S_7559.d[8].set(0.0);;
            S_7559.d[29].set(0.0);;
            S_7559.d[30].set(0.0);;
            S_7559.d[73].set(0.0);;
            S_7559.d[7].set(0.0);;
            i_7561 = 0;;
            'l1: while (i_7561 < 12) {
                { let t18 = S_7559.w_.get(); let t19 = i_7561; let t20 = { let t15 = S_7559.v_.get(); let t16 = i_7561; let t17 = (if ((i_7561 as f64) == on_7566) { 1 } else { 0 }); t15.seti(t16, t17); t17 }; t18.seti(t19, t20); };
                i_7561 = i_7561 + 1;
            }
            S_7559.d[66].set(((if (k_7557.el_.get() > 0.36) { 0 } else { (if (k_7557.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64));;
        }
        if !same(S_7559.d[56].get(), on_7566) {
            S_7559.d[56].set(on_7566);;
            S_7559.d[27].set(0.0);;
            S_7559.d[25].set(0.0);;
        }
        {  let t21 = S_7559.d[27].get(); let t22 = (t21 + k_7557.dt_.get()); S_7559.d[27].set(t22);  };
        {  let t23 = S_7559.d[25].get(); let t24 = (t23 + k_7557.dt_.get()); S_7559.d[25].set(t24);  };
        self.f_clock_1024(&k_7557, &S_7559, on_7566, fresh_7568);
        self.f_boatstep_1026(&k_7557, &S_7559, on_7566, fresh_7568);
        w_7569 = S_7559.w_.get();
        Q_7570 = self.f_hues_1027(&k_7557, &S_7559, &w_7569);
        S_7559.d[39].set(({ let t25 = S_7559.d[39].get(); if tr(t25) { t25 } else { 0.0 } } + 1.0));;
        k_7557.fr9_.set(S_7559.d[39].get());;
        if (fresh_7568 || ((i32f(S_7559.d[39].get()) & i32i(1)) != 0)) {
            self.f_cfield_952(&S_7559, &k_7557);
        }
        lf_7571 = self.f_flash_1028(&k_7557, &S_7559, on_7566);
        gq_7572 = self.f_mix_615(&Arr::of(vec![255.0, 244.0, 204.0]), &Arr::of(vec![255.0, 232.0, 240.0]), k_7557.nW_.get());
        if fresh_7568 {
            S_7559.kb_.set(Ta::<f32>::new(((8192 * 3) as f64)));;
        }
        if (fresh_7568 || !((i32f(S_7559.d[39].get()) & i32i(1)) != 0)) {
            self.f_heavens_1019(&k_7557, &S_7559, &Q_7570, lf_7571, &gq_7572);
            S_7559.kb_.r().put(&self.g_fb_5, f64::NAN);
        } else {
            self.g_fb_5.put(&S_7559.kb_.r(), f64::NAN);
        }
        fq_7573 = self.f_mix_615(&Q_7570.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.08 * k_7557.dw_.get()));
        fg_7574 = w_7569.get(4);
        self.f_lowland_1029(&k_7557, &S_7559, &Q_7570);
        if (fg_7574 > 0.02) {
            self.f_fogs_1015(&k_7557, &fq_7573, fg_7574, 1);
            self.f_stranger_999(&k_7557, &S_7559, &Q_7570);
        }
        self.f_ring_967(&k_7557, &S_7559, &Q_7570, false);
        self.f_isled_974(&k_7557, &S_7559, &Q_7570, &self.g_IL_6495.get(), S_7559.d[11].get(), 0.0);
        self.f_gems_968(&k_7557, &S_7559, &Q_7570, 1);
        self.f_hang_969(&k_7557, &S_7559, &Q_7570, 1);
        self.f_icicles_975(&k_7557, &S_7559, &Q_7570, &self.g_IL_6495.get(), S_7559.d[11].get(), 7, 62);
        self.f_bridge_989(&k_7557, &S_7559, &Q_7570);
        self.f_isled_974(&k_7557, &S_7559, &Q_7570, &self.g_IM_6494.get(), S_7559.d[15].get(), 0.0);
        self.f_gems_968(&k_7557, &S_7559, &Q_7570, 0);
        self.f_hang_969(&k_7557, &S_7559, &Q_7570, 0);
        self.f_icicles_975(&k_7557, &S_7559, &Q_7570, &self.g_IM_6494.get(), S_7559.d[15].get(), 3, 60);
        self.f_pond_984(&k_7557, &S_7559, &Q_7570, S_7559.d[15].get());
        self.f_puddles_986(&k_7557, &S_7559, &Q_7570, S_7559.d[15].get());
        self.f_falls_983(&k_7557, &S_7559, &Q_7570);
        self.f_ring_967(&k_7557, &S_7559, &Q_7570, true);
        self.f_smoke_993(&k_7557, &S_7559, &Q_7570);
        if (k_7557.dw_.get() > 0.1) {
            i_3_10164 = 0;;
            'l2: while (i_3_10164 < 16) {
                self.f_hl_618_2((74 + (i32i(i_3_10164) >> (1 & 31))), ((37.0 + S_7559.d[15].get()) + ((i32i(i_3_10164) >> (2 & 31)) as f64)), (5 - (i32i(i_3_10164) >> (3 & 31))), &Q_7570.get(15), ((0.1 * k_7557.sh_.get()) * 2.0));
                i_3_10164 = i_3_10164 + 1;
            }
        }
        self.f_crown_981(&k_7557, &S_7559, &Q_7570, S_7559.d[15].get());
        self.f_near_1030(&k_7557, &S_7559, &Q_7570);
        self.f_slides_1003(&k_7557, &S_7559, fresh_7568);
        v_7565 = (w_7569.get(1) * (1.0 - (0.45 * k_7557.nW_.get())));;
        if (v_7565 > 0.03) {
            self.f_pools_1009(&k_7557, &S_7559, &Q_7570, v_7565);
        }
        self.f_glide_1011(&S_7559);
        self.f_lap_1012(&k_7557, &S_7559, &S_7559.kb_.get());
        self.f_bank_973(&k_7557, &S_7559, &Q_7570);
        if (fg_7574 > 0.02) {
            self.f_fogs_1015(&k_7557, &fq_7573, fg_7574, 2);
        }
        q_7564 = k_7557.Q_.get();;
        k_7557.Q_.set(<Arr<R<S13>>>::u());;
        q_7564.clone().for_each(|b0_: R<S13>, b1_: i64| { let mut z_7575: R<S13> = b0_;         self.f_halo_956(z_7575._0_.get(), z_7575._1_.get(), z_7575._2_.get(), &z_7575._3_.get(), z_7575._4_.get());
 });
        self.f_leaves_1007(&k_7557, &S_7559);
        self.f_fall_1005(&k_7557, &S_7559);
    }

    fn f___frame_1039(&self, op_7577: f64, t_7578: f64, dt_7579: f64, tod_7580: Sym, wx_7581: Sym, wind_7582: f64, page_7583: Sym, haze_7584: f64, lights_7585: bool, k_7586: f64, tt_7587: f64, p_7588: f64) {
        let mut o_7589: R<S0> = <R<S0>>::u();
        let mut a_7590: R<S1> = <R<S1>>::u();
        let mut q_7591: R<S2> = <R<S2>>::u();
        let mut q_2_10165: R<S2> = <R<S2>>::u();
        let mut q_4_10167: R<S2> = <R<S2>>::u();
        let mut a_2_10168: R<S1> = <R<S1>>::u();
        let mut a_3_10169: R<S1> = <R<S1>>::u();
        let mut a_4_10170: R<S1> = <R<S1>>::u();
        if (op_7577 == 9.0) {
            self.f_anon_611();
            self.call0(self.g_FRESH9_84);
            self.g___c_309.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), fi9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7589 = R::new(S0 { tod_: Cell::new(tod_7580), wx_: Cell::new(wx_7581), wind_: Cell::new(wind_7582), haze_: Cell::new(haze_7584), lights_: Cell::new(lights_7585), future_: Cell::new(wx_7581), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7583) });
        self.g___c_309.t_.set(t_7578);;
        self.g___c_309.dt_.set(dt_7579);;
        if (op_7577 == 1.0) {
            q_7591 = self.f_evCtx_154(&o_7589, &self.g___c_309);;
            a_7590 = R::new(S1 { d_: JC::new(self.g___evd_313.getf(k_7586)), t0_: Cell::new(t_7578), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7587), skip_: Cell::new(false), b_: JC::new(<Arr<[f64; 3]>>::u()) });;
            self.g___c_309.st_.r().ev_.r().act_.set(a_7590.clone());;
            if (a_7590.d_.r().start_.get()).some() {
                self.call1((a_7590.d_.r().start_.get()), &a_7590.clone(), &q_7591.clone(), &self.g___c_309.clone());
            }
            self.g___skip_311.set(a_7590.skip_.get());;
            self.g___dur_312.set(a_7590.dur_.get());;
            if a_7590.skip_.get() {
                self.g___c_309.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7577 == 2.0) {
            a_2_10168 = self.g___c_309.st_.r().ev_.r().act_.get();;
            if a_2_10168.clone().some() {
                a_2_10168.tt_.set(tt_7587);;
                a_2_10168.p_.set(p_7588);;
                if (a_2_10168.d_.r().draw_.get()).some() {
                    q_2_10165 = self.f_evCtx_154(&o_7589, &self.g___c_309);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call2((a_2_10168.d_.r().draw_.get()), &a_2_10168.clone(), &q_2_10165.clone(), &self.g___c_309.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7577 == 3.0) {
            a_3_10169 = self.g___c_309.st_.r().ev_.r().act_.get();;
            if a_3_10169.clone().some() {
                self.g___c_309.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10169.d_.r().end_.get()).some() {
                    q_4_10167 = self.f_evCtx_154(&o_7589, &self.g___c_309);;
                    self.call3((a_3_10169.d_.r().end_.get()), &a_3_10169.clone(), &q_4_10167.clone(), &self.g___c_309.clone());
                }
            }
            return;
        }
        a_4_10170 = self.g___c_309.st_.r().ev_.r().act_.get();;
        if a_4_10170.clone().some() {
            a_4_10170.tt_.set(tt_7587);;
            a_4_10170.p_.set(p_7588);;
        }
        self.g_WFLOOR_301.set(1);;
        self.f_noClip_19();
        self.f_anon_1036(&self.g___c_309, &o_7589);
        self.f_noClip_19();
    }

    fn f_anon_1013(&self) {
        self.g_FNB_6573.set_len(0.0);
    }

    fn call0(&self, f_: u16) {
        match f_ {
            1013 => { self.f_anon_1013(); },
            _ => undef_fn(f_),
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135_0(&self, a_1308: i64, b_1309: i64) -> f64 {
        return ((a_1308 as f64) + (self.f_rU_134() * ((b_1309 - a_1308) as f64)));
    }

    fn f_rR_135_1(&self, a_1308: f64, b_1309: f64) -> f64 {
        return (a_1308 + (self.f_rU_134() * (b_1309 - a_1308)));
    }

    fn f_anon_1033(&self, e_7545: &R<S1>) {
        let mut i_7546: i64 = 0;
        e_7545.b_.set(Arr::<[f64; 3]>::of(vec![]));;
        i_7546 = 0;
        'l1: while (i_7546 < 6) {
            let _ = e_7545.b_.get().push([(((i_7546 * 5) as f64) + self.f_rR_135_0((-1), 1)), (((((if ((i_7546 % 2) != 0) { 1 } else { (-1) }) * i64f(m::ceil(((i_7546 as f64) / 2.0)))) as f64) * 1.6) + self.f_rR_135_1((-0.5), 0.5)), self.f_rR_135_0(0, 6)]);
            i_7546 = i_7546 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1033 => { self.f_anon_1033(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_ep_141(&self, x_1317: i64, y_1318: i64, col_1319: &Arr<f64>, a_1320: f64) {
        let l_g_ZONE_131 = self.g_ZONE_131.sl();
        let mut a_1320 = a_1320;
        let mut x_2_8021: i64 = 0;
        let mut y_2_8022: i64 = 0;
        x_2_8021 = x_1317;;
        y_2_8022 = y_1318;;
        if ((((x_2_8021 < 0) || (y_2_8022 < 0)) || (x_2_8021 >= 128)) || (y_2_8022 >= 64)) {
            return;
        }
        if (l_g_ZONE_131.geti(((y_2_8022 * 128) + x_2_8021)) != 0) {
            a_1320 = ((if a_1320.is_nan() { 1.0 } else { a_1320 }) * 0.5);;
        }
        self.f_px_20(x_2_8021, y_2_8022, &col_1319, a_1320);
    }

    fn f_er_142(&self, x_1321: i64, y_1322: i64, w_1323: i64, h_1324: i64, col_1325: &Arr<f64>, a_1326: f64) {
        let mut j_1327: i64 = 0;
        let mut i_1328: i64 = 0;
        j_1327 = 0;
        'l1: while (j_1327 < h_1324) {
            i_1328 = 0;
            'l2: while (i_1328 < w_1323) {
                self.f_ep_141((x_1321 + i_1328), (y_1322 + j_1327), &col_1325, a_1326);
                i_1328 = i_1328 + 1;
            }
            j_1327 = j_1327 + 1;
        }
    }

    fn f_anon_1034(&self, e_7547: &R<S1>, q_7548: &R<S2>) {
        e_7547.b_.get().for_each(|b0_: [f64; 3], b1_: i64| { let mut b_7549: [f64; 3] = b0_;         let mut x_7550: i64 = 0;
        let mut y_7551: i64 = 0;
        let mut s_7552: f64 = f64::NAN;
        let mut c_7553: Arr<f64> = <Arr<f64>>::u();
        let mut d_7554: i64 = 0;
        x_7550 = i64f(m::round(((-6.0 + (e_7547.p_.get() * 170.0)) - b_7549[0])));
        y_7551 = i64f(m::round(((9.0 + b_7549[1]) - (m::sin((e_7547.p_.get() * 3.0)) * 3.0))));
        s_7552 = m::sin(((e_7547.tt_.get() * 5.0) + b_7549[2]));
        c_7553 = (if q_7548.night_.get() { Arr::of(vec![196.0, 208.0, 248.0]) } else { (if q_7548.dusk_.get() { Arr::of(vec![92.0, 68.0, 112.0]) } else { Arr::of(vec![76.0, 92.0, 144.0]) }) });
        d_7554 = (if (s_7552 > 0.3) { (-1) } else { (if (s_7552 < (-0.3)) { 1 } else { 0 }) });
        if (y_7551 < 0) {
            return;
        }
        self.f_er_142((x_7550 - 2), y_7551, 6, 1, &c_7553, f64::NAN);
        self.f_er_142((x_7550 - 1), (y_7551 + (if (d_7554 < 0) { (-2) } else { d_7554 })), 1, (if (d_7554 < 0) { 2 } else { 1 }), &c_7553, f64::NAN);
        self.f_er_142(x_7550, (y_7551 + (if (d_7554 < 0) { (-1) } else { d_7554 })), 1, 1, &c_7553, f64::NAN);
        self.f_ep_141((x_7550 - 3), y_7551, &c_7553, 0.6);
 });
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1034 => { self.f_anon_1034(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
