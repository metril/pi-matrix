// Converted from the JS world "asteroidbelt" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("asteroidbelt.bin");
static BLOBS: [&[u8]; 2] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin")];
static EVENTS: [EvDef; 0] = [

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
    ev_: JC<R<S2>>,
    wk_: JC<R<S3>>,
    sp_abelt_: JC<R<S4>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_abelt_: Ld::ld(r) } } }
pub struct S2 {
    act_: Cell<f64>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { act_: Ld::ld(r) } } }
pub struct S3 {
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
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S4 {
    /// sc since el ck dr sw ev dp drill dy belt wk shut lit reel snow slu hail gr ici big brk berg com dc hx hy dx dyy dl dth dd dcut cs co ft fk rx ry sfl evw evh
    d: [Cell<f64>; 42],
    x: Extra<f64>,
    g_: JC<R<S8>>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    vv_: JC<Ta<f64>>,
    bx_: JC<Ta<f64>>,
    ra_: JC<Ta<u8>>,
    rd_: JC<Ta<f32>>,
    rb_: JC<Ta<f64>>,
    rv_: JC<Ta<f64>>,
    sky_: JC<Ta<f32>>,
    pr_: JC<R<S18>>,
    pd_: JC<R<S18>>,
    ph_: JC<R<S18>>,
    ps_: JC<R<S18>>,
    pl_: JC<R<S18>>,
    psw_: JC<R<S18>>,
    LU_: JC<NMap<Ta<f64>>>,
    Q_: JC<R<S9>>,
    K_: JC<R<S10>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), g_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), vv_: Ld::ld(r), bx_: Ld::ld(r), ra_: Ld::ld(r), rd_: Ld::ld(r), rb_: Ld::ld(r), rv_: Ld::ld(r), sky_: Ld::ld(r), pr_: Ld::ld(r), pd_: Ld::ld(r), ph_: Ld::ld(r), ps_: Ld::ld(r), pl_: Ld::ld(r), psw_: Ld::ld(r), LU_: Ld::ld(r), Q_: Ld::ld(r), K_: Ld::ld(r) } } }
static K_S4: [Sym; 42] = [Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(147), Sym(139), Sym(141), Sym(140), Sym(131), Sym(135), Sym(136), Sym(137), Sym(138), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(194), Sym(195), Sym(162), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(148), Sym(208)];
#[inline] fn K_S4_(k: Sym) -> Option<usize> { match k.0 { 183 => Some(0), 184 => Some(1), 185 => Some(2), 186 => Some(3), 187 => Some(4), 188 => Some(5), 189 => Some(6), 190 => Some(7), 191 => Some(8), 192 => Some(9), 193 => Some(10), 147 => Some(11), 139 => Some(12), 141 => Some(13), 140 => Some(14), 131 => Some(15), 135 => Some(16), 136 => Some(17), 137 => Some(18), 138 => Some(19), 142 => Some(20), 143 => Some(21), 144 => Some(22), 145 => Some(23), 146 => Some(24), 194 => Some(25), 195 => Some(26), 162 => Some(27), 196 => Some(28), 197 => Some(29), 198 => Some(30), 199 => Some(31), 200 => Some(32), 201 => Some(33), 202 => Some(34), 203 => Some(35), 204 => Some(36), 205 => Some(37), 206 => Some(38), 207 => Some(39), 148 => Some(40), 208 => Some(41), _ => None } }
impl S4 {
    fn dg(&self, k: Sym) -> f64 { match K_S4_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S4_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S5 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S24>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S6 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S3>>,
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
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S8 {
    R_: JC<NMap<R<S17>>>,
    nz_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    fi_: JC<Ta<f32>>,
    lt_: JC<Ta<f32>>,
    star_: JC<Arr<R<S11>>>,
    top_: JC<Ta<f32>>,
    n_: Cell<f64>,
    i_: JC<Ta<u16>>,
    k_: JC<Ta<u8>>,
    d_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
    up_: JC<Ta<f32>>,
    al_: JC<Ta<f32>>,
    la_: JC<Ta<f32>>,
    dep_: JC<Ta<f32>>,
    so_: JC<Ta<f32>>,
    cry_: JC<Arr<[f64; 3]>>,
    ld_: JC<Ta<f32>>,
    pl_: JC<Arr<[f64; 6]>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { R_: Ld::ld(r), nz_: Ld::ld(r), st_: Ld::ld(r), fi_: Ld::ld(r), lt_: Ld::ld(r), star_: Ld::ld(r), top_: Ld::ld(r), n_: Ld::ld(r), i_: Ld::ld(r), k_: Ld::ld(r), d_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), up_: Ld::ld(r), al_: Ld::ld(r), la_: Ld::ld(r), dep_: Ld::ld(r), so_: Ld::ld(r), cry_: Ld::ld(r), ld_: Ld::ld(r), pl_: Ld::ld(r) } } }
pub struct S9 {
    D_: Cell<f64>,
    U_: Cell<f64>,
    N_: Cell<f64>,
    A_: JC<Arr<f64>>,
    M_: JC<Arr<f64>>,
    snow_: Cell<f64>,
    slu_: Cell<f64>,
    hail_: Cell<f64>,
    gr_: Cell<f64>,
    sh_: Cell<f64>,
    sx_: Cell<f64>,
    sy_: Cell<f64>,
    la_: Cell<f64>,
    lc_: Cell<[f64; 3]>,
    w0_: Cell<[f64; 3]>,
    w1_: Cell<[f64; 3]>,
    g0_: Cell<[f64; 3]>,
    g1_: Cell<[f64; 3]>,
    s0_: Cell<[f64; 3]>,
    s1_: Cell<[f64; 3]>,
    flat_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { D_: Ld::ld(r), U_: Ld::ld(r), N_: Ld::ld(r), A_: Ld::ld(r), M_: Ld::ld(r), snow_: Ld::ld(r), slu_: Ld::ld(r), hail_: Ld::ld(r), gr_: Ld::ld(r), sh_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), la_: Ld::ld(r), lc_: Ld::ld(r), w0_: Ld::ld(r), w1_: Ld::ld(r), g0_: Ld::ld(r), g1_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), flat_: Ld::ld(r) } } }
pub struct S10 {
    ord: Ord_,
    /// w0 w1 w2 w3 m1 m2 m3 o1 o2 o3 y1 y2 sh gl gm gd wn ll cr c2 c3
    d: [Cell<[f64; 3]>; 21],
    x: Extra<[f64; 3]>,
    dx_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), dx_: Ld::ld(r) } } }
static K_S10: [Sym; 21] = [Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(160), Sym(161), Sym(179), Sym(180), Sym(181)];
#[inline] fn K_S10_(k: Sym) -> Option<usize> { match k.0 { 163 => Some(0), 164 => Some(1), 165 => Some(2), 166 => Some(3), 167 => Some(4), 168 => Some(5), 169 => Some(6), 170 => Some(7), 171 => Some(8), 172 => Some(9), 173 => Some(10), 174 => Some(11), 175 => Some(12), 176 => Some(13), 177 => Some(14), 178 => Some(15), 160 => Some(16), 161 => Some(17), 179 => Some(18), 180 => Some(19), 181 => Some(20), _ => None } }
impl S10 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S10_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S10_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S11 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S12 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<f64>,
    _6_: Cell<f64>,
    _7_: Cell<[f64; 3]>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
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
static K_S14: [Sym; 3] = [Sym(209), Sym(210), Sym(211)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 209 => Some(0), 210 => Some(1), 211 => Some(2), _ => None } }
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
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<[f64; 3]>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S17 {
    F_: JC<Ta<u8>>,
    ok_: JC<Ta<u8>>,
    T_: JC<Ta<f32>>,
    M_: JC<Ta<u8>>,
    rm_: Cell<f64>,
    a0_: Cell<f64>,
    ax_: Cell<[f64; 3]>,
    n_: Cell<f64>,
    w_: Cell<f64>,
    h_: Cell<f64>,
    r_: Cell<f64>,
    arc_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { F_: Ld::ld(r), ok_: Ld::ld(r), T_: Ld::ld(r), M_: Ld::ld(r), rm_: Ld::ld(r), a0_: Ld::ld(r), ax_: Ld::ld(r), n_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r), r_: Ld::ld(r), arc_: Ld::ld(r) } } }
pub struct S18 {
    on_: JC<Ta<u8>>,
    q_: JC<Ta<f64>>,
    j_: JC<Ta<f64>>,
    n_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { on_: Ld::ld(r), q_: Ld::ld(r), j_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S19 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 12] = [Sym(133), Sym(212), Sym(213), Sym(134), Sym(214), Sym(132), Sym(215), Sym(136), Sym(216), Sym(131), Sym(217), Sym(130)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 212 => Some(1), 213 => Some(2), 134 => Some(3), 214 => Some(4), 132 => Some(5), 215 => Some(6), 136 => Some(7), 216 => Some(8), 131 => Some(9), 217 => Some(10), 130 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// hero och ice rose mal rust slate berg near loom hulk s1 s2
    d: [JC<R<S21>>; 13],
    x: Extra<R<S21>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 13] = [Sym(159), Sym(156), Sym(151), Sym(150), Sym(155), Sym(152), Sym(158), Sym(144), Sym(182), Sym(149), Sym(157), Sym(153), Sym(154)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 159 => Some(0), 156 => Some(1), 151 => Some(2), 150 => Some(3), 155 => Some(4), 152 => Some(5), 158 => Some(6), 144 => Some(7), 182 => Some(8), 149 => Some(9), 157 => Some(10), 153 => Some(11), 154 => Some(12), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> R<S21> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S21>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    r_: Cell<f64>,
    n_: Cell<f64>,
    seed_: Cell<f64>,
    pl_: Cell<f64>,
    s_: Cell<[f64; 3]>,
    ax_: Cell<[f64; 3]>,
    cr_: JC<Arr<[f64; 5]>>,
    arc_: Cell<f64>,
    a0_: Cell<f64>,
    vein_: JC<Arr<[f64; 4]>>,
    vw_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { r_: Ld::ld(r), n_: Ld::ld(r), seed_: Ld::ld(r), pl_: Ld::ld(r), s_: Ld::ld(r), ax_: Ld::ld(r), cr_: Ld::ld(r), arc_: Ld::ld(r), a0_: Ld::ld(r), vein_: Ld::ld(r), vw_: Ld::ld(r) } } }
pub struct S22 {
    /// hero och ice rose mal rust slate berg near loom hulk giant
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(159), Sym(156), Sym(151), Sym(150), Sym(155), Sym(152), Sym(158), Sym(144), Sym(182), Sym(149), Sym(157), Sym(218)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 159 => Some(0), 156 => Some(1), 151 => Some(2), 150 => Some(3), 155 => Some(4), 152 => Some(5), 158 => Some(6), 144 => Some(7), 182 => Some(8), 149 => Some(9), 157 => Some(10), 218 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    w_: Cell<f64>,
    h_: Cell<f64>,
    sd_: Cell<f64>,
    fx_: JC<Arr<[f64; 2]>>,
    gi_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r), sd_: Ld::ld(r), fx_: Ld::ld(r), gi_: Ld::ld(r) } } }
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S6>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S5>,
    g_IX_6134: R<S19>,
    g_PAL_6141: Arr<Arr<Arr<[f64; 3]>>>,
    g_VEIL_6142: Arr<f64>,
    g_SUNV_6143: Arr<f64>,
    g_RAYV_6144: Arr<f64>,
    g_LANE_6145: Arr<f64>,
    g_FLAT_6146: Arr<f64>,
    g_PLV_6147: Arr<f64>,
    g_STAR_6148: Arr<f64>,
    g_MEET_6149: Arr<f64>,
    g_PARK_6150: Arr<f64>,
    g_REEL_6151: Arr<f64>,
    g_SHUT_6152: Arr<f64>,
    g_OU_6156: Cell<f64>,
    g_OV_6157: Cell<f64>,
    g_LDIR_6160: Arr<[f64; 3]>,
    g_SPEC_6164: R<S20>,
    g_KIN_6165: R<S22>,
    g_GEO_6166: JC<R<S8>>,
    g_RIDGE_6168: Arr<[f64; 2]>,
    g_LAMP_6169: Arr<[f64; 2]>,
    g_CLOUDS_6172: Arr<R<S23>>,
    g_CLC_6173: Arr<Arr<[f64; 3]>>,
    g_TONE_6175: [f64; 7],
    g_q0_6199: Cell<f64>,
    g_MIDS_6209: Arr<R<S12>>,
}
impl Core for W {
    const ID: &'static str = "asteroidbelt";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_IX_6134: Ld::ld(r), g_PAL_6141: Ld::ld(r), g_VEIL_6142: Ld::ld(r), g_SUNV_6143: Ld::ld(r), g_RAYV_6144: Ld::ld(r), g_LANE_6145: Ld::ld(r), g_FLAT_6146: Ld::ld(r), g_PLV_6147: Ld::ld(r), g_STAR_6148: Ld::ld(r), g_MEET_6149: Ld::ld(r), g_PARK_6150: Ld::ld(r), g_REEL_6151: Ld::ld(r), g_SHUT_6152: Ld::ld(r), g_OU_6156: Ld::ld(r), g_OV_6157: Ld::ld(r), g_LDIR_6160: Ld::ld(r), g_SPEC_6164: Ld::ld(r), g_KIN_6165: Ld::ld(r), g_GEO_6166: Ld::ld(r), g_RIDGE_6168: Ld::ld(r), g_LAMP_6169: Ld::ld(r), g_CLOUDS_6172: Ld::ld(r), g_CLC_6173: Ld::ld(r), g_TONE_6175: Ld::ld(r), g_q0_6199: Ld::ld(r), g_MIDS_6209: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_981(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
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
        let mut c_2_7036: [f64; 3] = <[f64; 3]>::u();
        c_2_7036 = self.f_C_1(c_339);;
        r_340 = self.f_lin_9(c_2_7036[0]);
        g_341 = self.f_lin_9(c_2_7036[1]);
        b_342 = self.f_lin_9(c_2_7036[2]);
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
        let mut l_2_7037: f64 = f64::NAN;
        let mut m_2_7038: f64 = f64::NAN;
        let mut s_2_7039: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7037 = ((l_347 * l_347) * l_347);;
        m_2_7038 = ((m_348 * m_348) * m_348);;
        s_2_7039 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7037) - (3.3077115913 * m_2_7038)) + (0.2309699292 * s_2_7039))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7037) + (2.6097574011 * m_2_7038)) - (0.3413193965 * s_2_7039))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7037) - (0.7034186147 * m_2_7038)) + (1.707614701 * s_2_7039))) as f64)];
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

    fn f_wk_88(&self, c_813: &R<S5>, o_814: &R<S0>) -> R<S7> {
        let mut s_815: R<S3> = <R<S3>>::u();
        let mut T_816: R<S13> = <R<S13>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S3 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t2 = self.g_TOD_84.dg(o_814.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t3 = c_813.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(130));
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
        {  let t16 = self.f_clamp_2_0((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S3> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S7 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7182: f64 = f64::NAN;
        n_2_7182 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7182 - (i64f(m::floor(n_2_7182)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7182: f64 = f64::NAN;
        n_2_7182 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7182 - (i64f(m::floor(n_2_7182)) as f64));
    }

    fn f_tile_617(&self, seed_4098: i64, sx_4099: i64, sy_4100: i64) -> Ta<f32> {
        let mut m_4101: Ta<f32> = <Ta<f32>>::u();
        let mut x_4102: i64 = 0;
        let mut y_4103: i64 = 0;
        let mut o_4104: i64 = 0;
        let mut lo_4105: f64 = f64::NAN;
        let mut hi_4106: f64 = f64::NAN;
        let mut i_4107: i64 = 0;
        let mut v_4108: f64 = f64::NAN;
        let mut am_4109: f64 = f64::NAN;
        let mut fx_4110: i64 = 0;
        let mut fy_4111: i64 = 0;
        let mut u_4112: f64 = f64::NAN;
        let mut w_4113: f64 = f64::NAN;
        let mut xi_4114: i64 = 0;
        let mut yi_4115: i64 = 0;
        let mut xf_4116: f64 = f64::NAN;
        let mut yf_4117: f64 = f64::NAN;
        let mut x2_4118: f64 = f64::NAN;
        let mut y2_4119: f64 = f64::NAN;
        let mut a_4120: f64 = f64::NAN;
        let mut b_4121: f64 = f64::NAN;
        let mut c_4122: f64 = f64::NAN;
        let mut d_4123: f64 = f64::NAN;
        let mut xf_2_8376: f64 = f64::NAN;
        let mut yf_2_8378: f64 = f64::NAN;
        m_4101 = Ta::<f32>::new(((256 * 64) as f64));
        lo_4105 = 9.0;
        hi_4106 = -9.0;
        y_4103 = 0;;
        'l1: while (y_4103 < 64) {
            x_4102 = 0;;
            'l2: while (x_4102 < 256) {
                v_4108 = 0.0;
                am_4109 = 0.58;
                fx_4110 = sx_4099;
                fy_4111 = sy_4100;
                o_4104 = 0;;
                'l3: while (o_4104 < 3) {
                    u_4112 = (((x_4102 as f64) / 256.0) * (fx_4110 as f64));
                    w_4113 = (((y_4103 as f64) / 64.0) * (fy_4111 as f64));
                    xi_4114 = i64f(m::floor(u_4112));
                    yi_4115 = i64f(m::floor(w_4113));
                    xf_4116 = (u_4112 - (xi_4114 as f64));
                    yf_4117 = (w_4113 - (yi_4115 as f64));
                    x2_4118 = (((xi_4114 + 1) as f64) % (fx_4110 as f64));
                    y2_4119 = (((yi_4115 + 1) as f64) % (fy_4111 as f64));
                    xf_2_8376 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8378 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8376)) + ((c_4122 - a_4120) * yf_2_8378)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8376) * yf_2_8378))));;
                    am_4109 = (am_4109 * 0.5);;
                    fx_4110 = (fx_4110 * 2);;
                    fy_4111 = (fy_4111 * 2);;
                    o_4104 = o_4104 + 1;
                }
                m_4101.set(((y_4103 * 256) + x_4102), v_4108);;
                if (v_4108 < lo_4105) {
                    lo_4105 = v_4108;;
                }
                if (v_4108 > hi_4106) {
                    hi_4106 = v_4108;;
                }
                x_4102 = x_4102 + 1;
            }
            y_4103 = y_4103 + 1;
        }
        i_4107 = 0;;
        'l4: while (i_4107 < m_4101.len()) {
            m_4101.set(i_4107, ((m_4101.get(i_4107) - lo_4105) / (hi_4106 - lo_4105)));;
            i_4107 = i_4107 + 1;
        }
        return m_4101.clone();
    }

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S11>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S11>> = <Arr<R<S11>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S11>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S11 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_unit_904(&self, x_6213: f64, y_6214: f64, z_6215: f64) -> [f64; 3] {
        let mut l_6216: f64 = f64::NAN;
        l_6216 = { let t0 = m::sqrt((((x_6213 * x_6213) + (y_6214 * y_6214)) + (z_6215 * z_6215))); if tr(t0) { t0 } else { 1.0 } };
        return [(x_6213 / l_6216), (y_6214 / l_6216), (z_6215 / l_6216)];
    }

    fn f_ellq_912_0(&self, x_6327: i64, y_6328: i64, cy_6329: i64, rx_6330: i64, ry_6331: i64) -> f64 {
        let mut x_2_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        x_2_9379 = (((x_6327 - 90) as f64) / (rx_6330 as f64));;
        y_2_9380 = (((y_6328 - cy_6329) as f64) / (ry_6331 as f64));;
        return ((x_2_9379 * x_2_9379) + (y_2_9380 * y_2_9380));
    }

    fn f_ellq_912_1(&self, x_6327: i64, y_6328: i64, cy_6329: f64, rx_6330: i64, ry_6331: f64) -> f64 {
        let mut x_2_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        x_2_9379 = (((x_6327 - 90) as f64) / (rx_6330 as f64));;
        y_2_9380 = (((y_6328 as f64) - cy_6329) / ry_6331);;
        return ((x_2_9379 * x_2_9379) + (y_2_9380 * y_2_9380));
    }

    fn f_ellq_912_2(&self, x_6327: i64, y_6328: i64, cy_6329: i64, rx_6330: f64, ry_6331: f64) -> f64 {
        let mut x_2_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        x_2_9379 = (((x_6327 - 90) as f64) / rx_6330);;
        y_2_9380 = (((y_6328 - cy_6329) as f64) / ry_6331);;
        return ((x_2_9379 * x_2_9379) + (y_2_9380 * y_2_9380));
    }

    fn f_ellq_912_3(&self, x_6327: i64, y_6328: i64, cy_6329: f64, rx_6330: f64, ry_6331: f64) -> f64 {
        let mut x_2_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        x_2_9379 = (((x_6327 - 90) as f64) / rx_6330);;
        y_2_9380 = (((y_6328 as f64) - cy_6329) / ry_6331);;
        return ((x_2_9379 * x_2_9379) + (y_2_9380 * y_2_9380));
    }

    fn f_anon_914(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.d_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_915(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.u_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_916(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.m_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_917(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.up_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_918(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.al_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_919(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.la_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_920(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.dep_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_anon_921(&self, g_6332: &R<S8>, n_6342: i64) {
        g_6332.so_.set(Ta::<f32>::new((n_6342 as f64)));;
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_geo_913(&self) -> R<S8> {
        let mut g_6332: R<S8> = <R<S8>>::u();
        let mut i_6333: i64 = 0;
        let mut j_6334: i64 = 0;
        let mut k_6335: i64 = 0;
        let mut x_6336: i64 = 0;
        let mut y_6337: f64 = f64::NAN;
        let mut q_6338: [f64; 3] = <[f64; 3]>::u();
        let mut d_6339: f64 = f64::NAN;
        let mut a_6340: f64 = f64::NAN;
        let mut b_6341: f64 = f64::NAN;
        let mut n_6342: i64 = 0;
        let mut s_6343: i64 = 0;
        let mut l_6344: f64 = f64::NAN;
        let mut P_6345: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut seeds_6346: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut pits_6347: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut kind_6348: i64 = 0;
        let mut nn_6349: [f64; 3] = <[f64; 3]>::u();
        let mut up_6350: i64 = 0;
        let mut dep_6351: f64 = f64::NAN;
        let mut al_6352: i64 = 0;
        let mut x_2_9381: f64 = f64::NAN;
        let mut x_3_9382: i64 = 0;
        let mut x_4_9383: i64 = 0;
        let mut x_5_9384: i64 = 0;
        let mut i_3_9386: i64 = 0;
        let mut i_4_9387: i64 = 0;
        let mut i_5_9388: i64 = 0;
        let mut i_6_9389: i64 = 0;
        let mut i_7_9390: i64 = 0;
        let mut y_3_9392: i64 = 0;
        let mut y_4_9393: i64 = 0;
        let mut y_5_9394: i64 = 0;
        let mut q_3_9396: f64 = f64::NAN;
        let mut q_4_9397: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9398: f64 = f64::NAN;
        let mut up_2_9400: f64 = f64::NAN;
        let mut al_2_9403: f64 = f64::NAN;
        let mut a_2_9405: f64 = f64::NAN;
        let mut a_4_9407: f64 = f64::NAN;
        let mut s_2_9408: f64 = f64::NAN;
        let mut b_2_9411: f64 = f64::NAN;
        let mut d_3_9415: [f64; 4] = <[f64; 4]>::u();
        let mut d_4_9416: f64 = f64::NAN;
        let mut d_5_9417: f64 = f64::NAN;
        let mut d_6_9418: f64 = f64::NAN;
        let mut l_2_9419: f64 = f64::NAN;
        if self.g_GEO_6166.get().some() {
            return self.g_GEO_6166.get();
        }
        g_6332 = { let a_ = R::new(S8 { R_: JC::new(<NMap<R<S17>>>::u()), nz_: JC::new(<Ta<f32>>::u()), st_: JC::new(<Ta<f32>>::u()), fi_: JC::new(<Ta<f32>>::u()), lt_: JC::new(<Ta<f32>>::u()), star_: JC::new(<Arr<R<S11>>>::u()), top_: JC::new(<Ta<f32>>::u()), n_: Cell::new(f64::NAN), i_: JC::new(<Ta<u16>>::u()), k_: JC::new(<Ta<u8>>::u()), d_: JC::new(<Ta<f32>>::u()), u_: JC::new(<Ta<f32>>::u()), m_: JC::new(<Ta<f32>>::u()), up_: JC::new(<Ta<f32>>::u()), al_: JC::new(<Ta<f32>>::u()), la_: JC::new(<Ta<f32>>::u()), dep_: JC::new(<Ta<f32>>::u()), so_: JC::new(<Ta<f32>>::u()), cry_: JC::new(<Arr<[f64; 3]>>::u()), ld_: JC::new(<Ta<f32>>::u()), pl_: JC::new(<Arr<[f64; 6]>>::u()) }); self.g_GEO_6166.set(a_.clone()); a_ };
        g_6332.R_.set(<NMap<R<S17>>>::of());;
        {  let t0 = self.f_tile_617(47, 9, 8); g_6332.nz_.set(t0); };
        {  let t1 = self.f_tile_617(29, 2, 8); g_6332.st_.set(t1); };
        {  let t2 = self.f_tile_617(58, 7, 11); g_6332.fi_.set(t2); };
        {  let t3 = self.f_tile_617(71, 3, 6); g_6332.lt_.set(t3); };
        {  let t4 = self.f_mkStars_623(70, 60, 31); g_6332.star_.set(t4); };
        g_6332.top_.set(Ta::<f32>::new(128.0));;
        x_6336 = 0;;
        'l1: while (x_6336 < 128) {
            g_6332.top_.r().seti(x_6336, 99);;
            i_6333 = 1;;
            'l2: while (i_6333 < self.g_RIDGE_6168.len()) {
                if (((x_6336 as f64) >= self.g_RIDGE_6168.at((i_6333 - 1))[0]) && ((x_6336 as f64) < self.g_RIDGE_6168.at(i_6333)[0])) {
                    { let t5 = g_6332.top_.get(); let t6 = x_6336; let t7 = self.f_lerp_3_0(self.g_RIDGE_6168.at((i_6333 - 1))[1], self.g_RIDGE_6168.at(i_6333)[1], (((x_6336 as f64) - self.g_RIDGE_6168.at((i_6333 - 1))[0]) / (self.g_RIDGE_6168.at(i_6333)[0] - self.g_RIDGE_6168.at((i_6333 - 1))[0]))); t5.set(t6, t7); };
                }
                i_6333 = i_6333 + 1;
            }
            x_6336 = x_6336 + 1;
        }
        P_6345 = Arr::<Arr<f64>>::of(vec![]);
        seeds_6346 = Arr::<R<S16>>::of(vec![]);
        j_6334 = 0;;
        'l3: while (j_6334 < 7) {
            i_3_9386 = 0;;
            'l4: while (i_3_9386 < 14) {
                x_2_9381 = ((((40 + (i_3_9386 * 7)) as f64) + (((i32i(j_6334) & i32i(1)) as f64) * 3.5)) + ((self.f_hsh_84_1((((i_3_9386 as f64) * 3.1) + ((j_6334 as f64) * 7.7))) - 0.5) * 6.0));;
                y_6337 = (((24 + (j_6334 * 7)) as f64) + ((self.f_hsh_84_1((((i_3_9386 as f64) * 5.3) + ((j_6334 as f64) * 3.9))) - 0.5) * 5.0));;
                q_6338 = self.f_unit_904((((x_2_9381 - 92.0) / 46.0) + ((self.f_hsh_84_1((((i_3_9386 as f64) * 9.1) + (j_6334 as f64))) - 0.5) * 0.7)), (((y_6337 - 47.0) / 28.0) + ((self.f_hsh_84_1((((i_3_9386 as f64) * 2.3) + ((j_6334 * 5) as f64))) - 0.5) * 0.6)), 0.62);;
                let _ = seeds_6346.push(R::new(S16 { _0_: Cell::new(x_2_9381), _1_: Cell::new(y_6337), _2_: Cell::new(q_6338) }));
                i_3_9386 = i_3_9386 + 1;
            }
            j_6334 = j_6334 + 1;
        }
        pits_6347 = Arr::<[f64; 4]>::of(vec![[62.0, 41.5, 2.6, 1.7], [54.5, 53.0, 3.2, 2.2], [77.0, 31.0, 2.4, 1.2], [103.0, 28.5, 3.6, 1.6], [121.0, 36.0, 2.4, 2.0], [66.0, 61.5, 3.6, 1.5], [104.0, 62.0, 3.0, 1.2]]);
        y_3_9392 = 22;;
        'l5: while (y_3_9392 < 64) {
            x_3_9382 = 40;;
            'l6: while (x_3_9382 < 128) {
                'c6: {
                    if ((y_3_9392 as f64) < g_6332.top_.r().get(x_3_9382)) {
                        break 'c6;
                    }
                    kind_6348 = 0;
                    up_6350 = 0;
                    dep_6351 = 0.0;
                    al_6352 = 1;
                    q_3_9396 = self.f_ellq_912_0(x_3_9382, y_3_9392, 46, 33, 13);;
                    if (q_3_9396 < 1.0) {
                        a_6340 = m::atan2((((y_3_9392 - 46) as f64) / 13.0), (((x_3_9382 - 90) as f64) / 33.0));;
                        s_6343 = i64f(m::floor((((a_6340 + 3.141592653589793) * 3.2) + (0.4 * self.f_hsh_84_0(i64f(m::floor(((y_3_9392 as f64) / 4.0))))))));;
                        s_2_9408 = (((((s_6343 as f64) + 0.5) / 3.2) - 3.141592653589793) + ((self.f_hsh_84_1(((s_6343 as f64) * 2.7)) - 0.5) * 0.5));;
                        if (self.f_ellq_912_1(x_3_9382, y_3_9392, 48.4, 31, 11.2) >= 1.0) {
                            kind_6348 = 1;;
                            dep_6351 = 0.2;;
                        } else {
                            if (self.f_ellq_912_2(x_3_9382, y_3_9392, 49, 27.5, 9.6) >= 1.0) {
                                kind_6348 = 2;;
                                dep_6351 = 0.45;;
                            } else {
                                if (self.f_ellq_912_3(x_3_9382, y_3_9392, 51.4, 25.5, 7.8) >= 1.0) {
                                    kind_6348 = 1;;
                                    dep_6351 = 0.65;;
                                } else {
                                    kind_6348 = 3;;
                                    dep_6351 = 1.0;;
                                }
                            }
                        }
                        if (kind_6348 == 1) {
                            nn_6349 = self.f_unit_904((-m::cos(s_2_9408)), (0.12 - (0.3 * m::sin(s_2_9408))), 0.55);;
                            up_2_9400 = 0.1;;
                            al_2_9403 = 0.94;;
                        } else {
                            nn_6349 = self.f_unit_904((0.05 * (self.f_hsh_84_0((i64f(m::floor(((x_3_9382 as f64) / 5.0))) + (i64f(m::floor(((y_3_9392 as f64) / 2.0))) * 7))) - 0.5)), (-0.8), 0.6);;
                            up_2_9400 = 0.95;;
                            al_2_9403 = (if (kind_6348 == 3) { (0.94 + (0.1 * ((if (g_6332.nz_.r().get((i32i(i32i((i32i((y_3_9392 * 4)) & i32i(63))) << (8 & 31)) + (i32i((x_3_9382 * 3)) & i32i(255)))) > 0.55) { 1 } else { 0 }) as f64))) } else { 1.04 });;
                        }
                    } else {
                        b_6341 = 1000000000.0;;
                        k_6335 = 0;;
                        i_4_9387 = 0;;
                        'l7: while (i_4_9387 < seeds_6346.len()) {
                            d_6339 = (((seeds_6346.at(i_4_9387)._0_.get() - (x_3_9382 as f64)) * (seeds_6346.at(i_4_9387)._0_.get() - (x_3_9382 as f64))) + (((seeds_6346.at(i_4_9387)._1_.get() - (y_3_9392 as f64)) * (seeds_6346.at(i_4_9387)._1_.get() - (y_3_9392 as f64))) * 1.7));;
                            if (d_6339 < b_6341) {
                                b_6341 = d_6339;;
                                k_6335 = i_4_9387;;
                            }
                            i_4_9387 = i_4_9387 + 1;
                        }
                        nn_6349 = seeds_6346.at(k_6335)._2_.get();;
                        up_2_9400 = self.f_clamp_2_0((((-(nn_6349[1])) * 1.1) + 0.1), 0, 1);;
                        al_2_9403 = (0.94 + (0.12 * self.f_hsh_84_1(((k_6335 as f64) * 3.7))));;
                        if ((q_3_9396 < 1.13) && (y_3_9392 < 60)) {
                            nn_6349 = self.f_unit_904((nn_6349[0] * 0.5), (-0.8), 0.5);;
                            up_2_9400 = 0.9;;
                            al_2_9403 = 1.06;;
                        }
                        if (((y_3_9392 as f64) - g_6332.top_.r().get(x_3_9382)) < 1.4) {
                            up_2_9400 = m::max(up_2_9400, 0.9);;
                            nn_6349 = self.f_unit_904(nn_6349[0], (nn_6349[1] - 0.5), nn_6349[2]);;
                        }
                        i_5_9388 = 0;;
                        'l8: while (i_5_9388 < pits_6347.len()) {
                            d_3_9415 = pits_6347.get(i_5_9388);;
                            a_2_9405 = (((x_3_9382 as f64) - d_3_9415[0]) / d_3_9415[2]);;
                            b_2_9411 = (((y_3_9392 as f64) - d_3_9415[1]) / d_3_9415[3]);;
                            if (((a_2_9405 * a_2_9405) + (b_2_9411 * b_2_9411)) < 1.0) {
                                nn_6349 = self.f_unit_904(((-a_2_9405) * 1.1), (((-b_2_9411) * 1.1) - 0.1), 0.45);;
                                al_2_9403 = 0.9;;
                                up_2_9400 = (if (b_2_9411 > 0.0) { 0.6 } else { 0.0 });;
                            }
                            i_5_9388 = i_5_9388 + 1;
                        }
                    }
                    l_6344 = 0.0;;
                    if (x_3_9382 > 60) {
                        i_6_9389 = 0;;
                        'l9: while (i_6_9389 < self.g_LAMP_6169.len()) {
                            d_4_9416 = m::sqrt(((((x_3_9382 as f64) - self.g_LAMP_6169.at(i_6_9389)[0]) * ((x_3_9382 as f64) - self.g_LAMP_6169.at(i_6_9389)[0])) + (((((y_3_9392 as f64) - self.g_LAMP_6169.at(i_6_9389)[1]) - 6.0) * (((y_3_9392 as f64) - self.g_LAMP_6169.at(i_6_9389)[1]) - 6.0)) * 3.0)));;
                            l_6344 = m::max(l_6344, self.f_clamp_2_0((1.15 - (d_4_9416 / 13.0)), 0, 1));;
                            i_6_9389 = i_6_9389 + 1;
                        }
                    }
                    if !(kind_6348 != 0) {
                        l_6344 = (l_6344 * 0.45);;
                    }
                    l_2_9419 = m::min(1.0, ((i64f(m::floor(((l_6344 * 5.0) + 0.5))) as f64) / 5.0));;
                    let _ = P_6345.clone().push(Arr::<f64>::of(vec![(x_3_9382 as f64), (y_3_9392 as f64), (kind_6348 as f64), self.f_clamp_2_0((((nn_6349[0] * self.g_LDIR_6160.at(0)[0]) + (nn_6349[1] * self.g_LDIR_6160.at(0)[1])) + (nn_6349[2] * self.g_LDIR_6160.at(0)[2])), 0, 1), self.f_clamp_2_0(((((nn_6349[0] * self.g_LDIR_6160.at(1)[0]) + (nn_6349[1] * self.g_LDIR_6160.at(1)[1])) + (nn_6349[2] * 0.3)) * 1.15), 0, 1), self.f_clamp_2_0((((nn_6349[0] * self.g_LDIR_6160.at(2)[0]) + (nn_6349[1] * self.g_LDIR_6160.at(2)[1])) + (nn_6349[2] * self.g_LDIR_6160.at(2)[2])), 0, 1), up_2_9400, al_2_9403, l_2_9419, dep_6351]));
                }
                x_3_9382 = x_3_9382 + 1;
            }
            y_3_9392 = y_3_9392 + 1;
        }
        n_6342 = P_6345.len();;
        g_6332.n_.set((n_6342 as f64));;
        g_6332.i_.set(Ta::<u16>::new((n_6342 as f64)));;
        g_6332.k_.set(Ta::<u8>::new((n_6342 as f64)));;
        self.f_anon_914(&g_6332, n_6342); self.f_anon_915(&g_6332, n_6342); self.f_anon_916(&g_6332, n_6342); self.f_anon_917(&g_6332, n_6342); self.f_anon_918(&g_6332, n_6342); self.f_anon_919(&g_6332, n_6342); self.f_anon_920(&g_6332, n_6342); self.f_anon_921(&g_6332, n_6342);
        i_7_9390 = 0;;
        'l10: while (i_7_9390 < n_6342) {
            q_4_9397 = P_6345.get(i_7_9390);;
            g_6332.i_.r().set(i_7_9390, ((q_4_9397.get(1) * 128.0) + q_4_9397.get(0)));;
            g_6332.k_.r().set(i_7_9390, q_4_9397.get(2));;
            g_6332.d_.r().set(i_7_9390, q_4_9397.get(3));;
            g_6332.u_.r().set(i_7_9390, q_4_9397.get(4));;
            g_6332.m_.r().set(i_7_9390, q_4_9397.get(5));;
            g_6332.up_.r().set(i_7_9390, q_4_9397.get(6));;
            g_6332.al_.r().set(i_7_9390, q_4_9397.get(7));;
            g_6332.la_.r().set(i_7_9390, q_4_9397.get(8));;
            g_6332.dep_.r().set(i_7_9390, q_4_9397.get(9));;
            { let t8 = g_6332.so_.get(); let t9 = i_7_9390; let t10 = ((g_6332.nz_.r().get((i32i(i32i((i32f((q_4_9397.get(1) * 5.0)) & i32i(63))) << (8 & 31)) + (i32f((q_4_9397.get(0) * 2.0)) & i32i(255)))) * 0.92) + (0.08 * self.f_hsh_84_1(((q_4_9397.get(0) * 1.3) + (q_4_9397.get(1) * 7.7))))); t8.set(t9, t10); };
            i_7_9390 = i_7_9390 + 1;
        }
        g_6332.cry_.set(Arr::<[f64; 3]>::of(vec![]));;
        (Arr::<[f64; 3]>::of(vec![[70.0, 40.0, 2.0], [73.0, 42.0, 3.0], [77.0, 42.0, 2.0], [113.0, 40.0, 3.0], [116.0, 42.0, 2.0], [110.0, 41.0, 2.0], [96.0, 56.0, 1.0], [103.0, 56.0, 1.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6353: [f64; 3] = b0_;         let _ = g_6332.cry_.r().push(q_6353);
 });
        g_6332.ld_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_4_9393 = 0;;
        'l11: while (y_4_9393 < 64) {
            x_4_9383 = 0;;
            'l12: while (x_4_9383 < 128) {
                d_5_9417 = (((((y_4_9393 - 34) as f64) + (((x_4_9383 - 64) as f64) * 0.2)) + (3.0 * m::sin(((x_4_9383 as f64) * 0.045)))) / 15.0);;
                { let t11 = g_6332.ld_.get(); let t12 = ((y_4_9393 * 128) + x_4_9383); let t13 = (m::max(0.0, (1.0 - (d_5_9417 * d_5_9417))) * (1.0 - ((0.5 * self.f_clamp_2_0((((62 - x_4_9383) as f64) / 20.0), 0, 1)) * self.f_clamp_2_0((((22 - y_4_9393) as f64) / 9.0), 0, 1)))); t11.set(t12, t13); };
                x_4_9383 = x_4_9383 + 1;
            }
            y_4_9393 = y_4_9393 + 1;
        }
        g_6332.pl_.set(Arr::<[f64; 6]>::of(vec![]));;
        y_5_9394 = (-7);;
        'l13: while (y_5_9394 <= 7) {
            x_5_9384 = (-7);;
            'l14: while (x_5_9384 <= 7) {
                d_6_9418 = m::sqrt((((x_5_9384 * x_5_9384) + (y_5_9394 * y_5_9394)) as f64));;
                if (d_6_9418 < 6.7) {
                    a_4_9407 = (m::sqrt((0.max(((45 - (x_5_9384 * x_5_9384)) - (y_5_9394 * y_5_9394))) as f64)) / 6.7);;
                    q_5_9398 = (((y_5_9394 as f64) * 0.97) + ((x_5_9384 as f64) * 0.24));;
                    let _ = g_6332.pl_.get().push([(x_5_9384 as f64), (y_5_9394 as f64), (Arr::<f64>::of(vec![0.0, 1.0, 2.0, 1.0, 3.0, 1.0, 0.0, 2.0, 3.0, 1.0])).get(self.f_clamp_2_1(i64f(m::floor(((q_5_9398 + 6.7) / 1.35))), 0, 9)), (((((-0.55) * (x_5_9384 as f64)) / 6.7) - ((0.45 * (y_5_9394 as f64)) / 6.7)) + (0.5 * a_4_9407)), ((((-0.9) * (x_5_9384 as f64)) / 6.7) + (0.1 * a_4_9407)), m::min(1.0, (6.9 - d_6_9418))]);
                }
                x_5_9384 = x_5_9384 + 1;
            }
            y_5_9394 = y_5_9394 + 1;
        }
        return g_6332.clone();
    }

    fn f_pool_940(&self, n_6605: i64) -> R<S18> {
        return R::new(S18 { on_: JC::new(Ta::<u8>::new((n_6605 as f64))), q_: JC::new(Ta::<f64>::new((n_6605 as f64))), j_: JC::new(Ta::<f64>::new((n_6605 as f64))), n_: Cell::new((n_6605 as f64)) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S7>, d_4094: i64, u_4095: i64, n_4096: i64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3_1(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3_1(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_col_960(&self, n_6875: i64, w_6798: &Ta<f64>, dw_6804: [f64; 3]) -> [f64; 3] {
        let mut r_6876: f64 = f64::NAN;
        let mut g_6877: f64 = f64::NAN;
        let mut b_6878: f64 = f64::NAN;
        let mut i_6879: i64 = 0;
        let mut j_6880: i64 = 0;
        let mut c_6881: [f64; 3] = <[f64; 3]>::u();
        let mut m_6882: f64 = f64::NAN;
        r_6876 = 1e-7;
        g_6877 = 1e-7;
        b_6878 = 1e-7;
        i_6879 = 0;;
        'l1: while (i_6879 < 12) {
            if (w_6798.get(i_6879) > 0.001) {
                j_6880 = 0;;
                'l2: while (j_6880 < 3) {
                    if (vg(&dw_6804, j_6880) > 0.001) {
                        c_6881 = self.g_PAL_6141.at(i_6879).at(j_6880).get(n_6875);;
                        m_6882 = (w_6798.get(i_6879) * vg(&dw_6804, j_6880));;
                        r_6876 = (r_6876 + (c_6881[0] * m_6882));;
                        g_6877 = (g_6877 + (c_6881[1] * m_6882));;
                        b_6878 = (b_6878 + (c_6881[2] * m_6882));;
                    }
                    j_6880 = j_6880 + 1;
                }
            }
            i_6879 = i_6879 + 1;
        }
        return [r_6876, g_6877, b_6878];
    }

    fn f_sm_963(&self, T_6890: &Arr<f64>, w_6798: &Ta<f64>) -> f64 {
        let mut r_6891: f64 = f64::NAN;
        let mut i_6892: i64 = 0;
        r_6891 = 1e-7;
        i_6892 = 0;;
        'l1: while (i_6892 < 12) {
            r_6891 = (r_6891 + (T_6890.get(i_6892) * w_6798.get(i_6892)));;
            i_6892 = i_6892 + 1;
        }
        return r_6891;
    }

    fn f_on_964(&self, n_6893: i64, sc_6797: f64, late_6805: bool) -> i64 {
        return (if ((sc_6797 == (n_6893 as f64)) && late_6805) { 1 } else { 0 });
    }

    fn f_eas_962(&self, key_6886: Sym, to_6887: f64, up_6888: f64, dn_6889: i64, S_6786: &R<S4>, first_6796: bool, dt_6795: f64) -> f64 {
        { let t0 = key_6886; let t1 = (if first_6796 { (to_6887 + 1e-9) } else { (S_6786.dg(key_6886) + self.f_clamp_2_2((to_6887 - S_6786.dg(key_6886)), ((-dt_6795) / (dn_6889 as f64)), (dt_6795 / up_6888))) }); S_6786.ds(t0, t1); };
        return S_6786.dg(key_6886);
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_droneAt_956(&self, S_6752: &R<S4>, p_6753: f64) {
        let mut u_6754: f64 = f64::NAN;
        let mut a_6755: f64 = f64::NAN;
        let mut b_6756: f64 = f64::NAN;
        let mut ph_6757: f64 = f64::NAN;
        let mut py_6758: f64 = f64::NAN;
        ph_6757 = S_6752.d[25].get();
        py_6758 = S_6752.d[26].get();
        S_6752.d[29].set(1.0);;
        S_6752.d[30].set(0.0);;
        S_6752.d[31].set(1.0);;
        S_6752.d[32].set(0.0);;
        if (p_6753 < 4.0) {
            S_6752.d[27].set((ph_6757 + 18.0));;
            S_6752.d[28].set(((py_6758 - 1.0) + (0.6 * m::sin((p_6753 * 1.7)))));;
            S_6752.d[32].set(((if ((p_6753 > 0.6) && (p_6753 < 3.6)) { 1 } else { 0 }) as f64));;
            S_6752.d[29].set(((if (p_6753 > 3.6) { 1 } else { 0 }) as f64));;
            return;
        }
        if (p_6753 < 14.0) {
            u_6754 = self.f_smooth01_150_0(p_6753, 4, 14);;
            S_6752.d[30].set((if (p_6753 < 12.0) { 1.0 } else { 0.3 }));;
        } else {
            if (p_6753 < 17.0) {
                S_6752.d[27].set(113.0);;
                S_6752.d[28].set(51.0);;
                S_6752.d[29].set(((if (p_6753 < 15.5) { 1 } else { 0 }) as f64));;
                if (p_6753 < 15.5) {
                    S_6752.d[28].set(47.0);;
                } else {
                    {  let t0 = (47.0 + (4.0 * self.f_smooth01_150_1(p_6753, 15.5, 17))); S_6752.d[28].set(t0); };
                }
                return;
            } else {
                if (p_6753 < 26.0) {
                    u_6754 = (1.0 - self.f_smooth01_150_0(p_6753, 17, 26));;
                    S_6752.d[29].set(0.0);;
                    S_6752.d[30].set((if (p_6753 > 18.0) { 1.0 } else { 0.3 }));;
                    S_6752.d[31].set(-1.0);;
                }
            }
        }
        a_6755 = (ph_6757 + 18.0);;
        b_6756 = (py_6758 - 1.0);;
        self.g_q0_6199.set(((if tr(S_6752.d[29].get()) { 47 } else { 51 }) as f64));;
        S_6752.d[27].set((a_6755 + ((113.0 - a_6755) * u_6754)));;
        S_6752.d[28].set(((b_6756 + ((self.g_q0_6199.get() - b_6756) * u_6754)) - (((((4 * 21) as f64) * u_6754) * (1.0 - u_6754)) * (0.75 + (0.25 * (1.0 - u_6754))))));;
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mix_4(&self, a_324: [f64; 3], b_325: [f64; 3], t_326: f64) -> [f64; 3] {
        let mut a_2_7032: [f64; 3] = <[f64; 3]>::u();
        let mut b_2_7033: [f64; 3] = <[f64; 3]>::u();
        a_2_7032 = self.f_C_1(a_324);;
        b_2_7033 = self.f_C_1(b_325);;
        return [(i64f(m::round((a_2_7032[0] + ((b_2_7033[0] - a_2_7032[0]) * t_326)))) as f64), (i64f(m::round((a_2_7032[1] + ((b_2_7033[1] - a_2_7032[1]) * t_326)))) as f64), (i64f(m::round((a_2_7032[2] + ((b_2_7033[2] - a_2_7032[2]) * t_326)))) as f64)];
    }

    fn f_k3_961(&self, d_6883: [f64; 3], u_6884: [f64; 3], n_6885: [f64; 3], D_6801: f64, U_6802: f64, N_6803: f64) -> [f64; 3] {
        let mut d_2_9679: [f64; 3] = <[f64; 3]>::u();
        let mut u_2_9680: [f64; 3] = <[f64; 3]>::u();
        let mut n_2_9681: [f64; 3] = <[f64; 3]>::u();
        d_2_9679 = self.f_C_1(d_6883);;
        u_2_9680 = self.f_C_1(u_6884);;
        n_2_9681 = self.f_C_1(n_6885);;
        return [(((d_2_9679[0] * D_6801) + (u_2_9680[0] * U_6802)) + (n_2_9681[0] * N_6803)), (((d_2_9679[1] * D_6801) + (u_2_9680[1] * U_6802)) + (n_2_9681[1] * N_6803)), (((d_2_9679[2] * D_6801) + (u_2_9680[2] * U_6802)) + (n_2_9681[2] * N_6803))];
    }

    fn f_skyPx_925(&self, R_6356: &Ta<f32>) {
        let mut y_6357: i64 = 0;
        let mut x_6358: i64 = 0;
        let mut p_6359: i64 = 0;
        let mut r_6360: f64 = f64::NAN;
        let mut g_6361: f64 = f64::NAN;
        let mut b_6362: f64 = f64::NAN;
        let mut F_6363: Ta<u8> = <Ta<u8>>::u();
        p_6359 = 0;
        F_6363 = self.g_fb_5.clone();
        y_6357 = 0;;
        'l1: while (y_6357 < 64) {
            r_6360 = R_6356.get((y_6357 * 3));;
            g_6361 = R_6356.get(((y_6357 * 3) + 1));;
            b_6362 = R_6356.get(((y_6357 * 3) + 2));;
            x_6358 = 0;;
            'l2: while (x_6358 < 128) {
                F_6363.set(p_6359, r_6360);;
                F_6363.set((p_6359 + 1), g_6361);;
                F_6363.set((p_6359 + 2), b_6362);;
                x_6358 = x_6358 + 1; p_6359 = (p_6359 + 3);;
            }
            y_6357 = y_6357 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7041: i64 = 0;
        let mut y_2_7042: i64 = 0;
        let mut c_2_7043: [f64; 3] = <[f64; 3]>::u();
        x_2_7041 = i64f(m::floor(x_367));;
        y_2_7042 = i64f(m::floor(y_368));;
        if (((((x_2_7041 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7041 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7042 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7042 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7043 = self.f_C_1(c_369);;
        i_371 = (((y_2_7042 * 128) + x_2_7041) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7043[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7043[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7043[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7043[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7043[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7043[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_lanePx_926(&self, g_6364: &R<S8>, off_6365: f64, c_6366: [f64; 3], c2_6367: [f64; 3], a_6368: f64) {
        let mut x_6369: i64 = 0;
        let mut y_6370: i64 = 0;
        let mut p_6371: i64 = 0;
        let mut q_6372: f64 = f64::NAN;
        let mut v_6373: f64 = f64::NAN;
        let mut F_6374: Ta<u8> = <Ta<u8>>::u();
        let mut T_6375: Ta<f32> = <Ta<f32>>::u();
        let mut L_6376: Ta<f32> = <Ta<f32>>::u();
        let mut o_6377: i64 = 0;
        let mut f_6378: f64 = f64::NAN;
        let mut j_6379: i64 = 0;
        let mut k_6380: [f64; 3] = <[f64; 3]>::u();
        let mut i_6381: i64 = 0;
        p_6371 = 0;
        F_6374 = self.g_fb_5.clone();
        T_6375 = g_6364.st_.get();
        L_6376 = g_6364.ld_.get();
        o_6377 = (i32f(off_6365) | i32i(0));
        f_6378 = (off_6365 - (o_6377 as f64));
        if (a_6368 < 0.02) {
            return;
        }
        y_6370 = 0;;
        'l1: while (y_6370 < 64) {
            x_6369 = 0;;
            'l2: while (x_6369 < 128) {
                'c2: {
                    v_6373 = L_6376.get(p_6371);;
                    if (v_6373 <= 0.0) {
                        break 'c2;
                    }
                    j_6379 = i32i(i32i((i32i(((y_6370 + (i32i(x_6369) >> (2 & 31))) * 2)) & i32i(63))) << (8 & 31));;
                    v_6373 = (v_6373 * ((T_6375.get((j_6379 + (i32i((x_6369 + o_6377)) & i32i(255)))) * (1.0 - f_6378)) + (T_6375.get((j_6379 + (i32i(((x_6369 + o_6377) + 1)) & i32i(255)))) * f_6378)));;
                    q_6372 = (if (v_6373 > 0.52) { 0.62 } else { (if (v_6373 > 0.4) { 0.44 } else { (if (v_6373 > 0.3) { 0.27 } else { (if (v_6373 > 0.2) { 0.12 } else { 0.0 }) }) }) });;
                    if !tr(q_6372) {
                        break 'c2;
                    }
                    q_6372 = (q_6372 * a_6368);;
                    k_6380 = (if ((v_6373 > 0.46) && (v_6373 < 0.5)) { c2_6367 } else { c_6366 });
                    i_6381 = (p_6371 * 3);
                    { let t0 = i_6381; let t1 = F_6374.geti(t0); let t2 = ((t1 as f64) + ((k_6380[0] - (F_6374.geti(i_6381) as f64)) * q_6372)); F_6374.set(t0, t2);  };
                    { let t3 = (i_6381 + 1); let t4 = F_6374.geti(t3); let t5 = ((t4 as f64) + ((k_6380[1] - (F_6374.geti((i_6381 + 1)) as f64)) * q_6372)); F_6374.set(t3, t5);  };
                    { let t6 = (i_6381 + 2); let t7 = F_6374.geti(t6); let t8 = ((t7 as f64) + ((k_6380[2] - (F_6374.geti((i_6381 + 2)) as f64)) * q_6372)); F_6374.set(t6, t8);  };
                }
                x_6369 = x_6369 + 1; p_6371 = p_6371 + 1;
            }
            y_6370 = y_6370 + 1;
        }
    }

    fn f_rayMap_927(&self, S_6382: &R<S4>, sx_6383: i64, sy_6384: i64) {
        let mut x_6385: i64 = 0;
        let mut y_6386: i64 = 0;
        let mut p_6387: i64 = 0;
        let mut A_6388: Ta<u8> = <Ta<u8>>::u();
        let mut D_6389: Ta<f32> = <Ta<f32>>::u();
        p_6387 = 0;
        A_6388 = S_6382.ra_.get();
        D_6389 = S_6382.rd_.get();
        y_6386 = 0;;
        'l1: while (y_6386 < 64) {
            x_6385 = 0;;
            'l2: while (x_6385 < 128) {
                A_6388.seti(p_6387, (i32f((((m::atan2(((y_6386 - sy_6384) as f64), ((x_6385 - sx_6383) as f64)) / 6.283185307179586) + 1.0) * 256.0)) & i32i(255)));;
                D_6389.set(p_6387, m::sqrt(((((x_6385 - sx_6383) * (x_6385 - sx_6383)) + ((y_6386 - sy_6384) * (y_6386 - sy_6384))) as f64)));;
                x_6385 = x_6385 + 1; p_6387 = p_6387 + 1;
            }
            y_6386 = y_6386 + 1;
        }
        S_6382.d[37].set((sx_6383 as f64));;
        S_6382.d[38].set((sy_6384 as f64));;
    }

    fn f_block_928(&self, S_6390: &R<S4>, x_6391: f64, y_6392: f64, r_6393: f64) {
        let mut dx_6394: f64 = f64::NAN;
        let mut dy_6395: f64 = f64::NAN;
        let mut d_6396: f64 = f64::NAN;
        let mut a_6397: f64 = f64::NAN;
        let mut w_6398: f64 = f64::NAN;
        let mut i_6399: i64 = 0;
        dx_6394 = (x_6391 - S_6390.d[37].get());
        dy_6395 = (y_6392 - S_6390.d[38].get());
        d_6396 = m::sqrt(((dx_6394 * dx_6394) + (dy_6395 * dy_6395)));
        if (d_6396 < (r_6393 * 0.7)) {
            return;
        }
        a_6397 = (((m::atan2(dy_6395, dx_6394) / 6.283185307179586) * 256.0) + 512.0);
        w_6398 = ((m::asin(m::min(1.0, (r_6393 / d_6396))) / 6.283185307179586) * 256.0);
        i_6399 = i64f(m::ceil((a_6397 - w_6398)));;
        'l1: while ((i_6399 as f64) <= (a_6397 + w_6398)) {
            if (S_6390.rb_.r().get((i32i(i_6399) & i32i(255))) > d_6396) {
                S_6390.rb_.r().set((i32i(i_6399) & i32i(255)), d_6396);;
            }
            i_6399 = i_6399 + 1;
        }
    }

    fn f_pasY_968(&self, x_6920: f64, i_6921: i64, v_6799: &Ta<f64>) -> f64 {
        return ((vg(&([9.0, 7.0, 10.0]), i_6921) + (if (x_6920 > 77.0) { ((x_6920 - 77.0) * 0.1) } else { (((-(77.0 - x_6920)) * (77.0 - x_6920)) * 0.018) })) - ((1.0 - v_6799.get(1)) * 40.0));
    }

    fn f_rayPx_929(&self, S_6400: &R<S4>, c_6401: [f64; 3], a_6402: f64, t_6403: f64, len_6404: f64) {
        let mut p_6405: i64 = 0;
        let mut i_6406: i64 = 0;
        let mut k_6407: i64 = 0;
        let mut d_6408: f64 = f64::NAN;
        let mut q_6409: f64 = f64::NAN;
        let mut F_6410: Ta<u8> = <Ta<u8>>::u();
        let mut A_6411: Ta<u8> = <Ta<u8>>::u();
        let mut D_6412: Ta<f32> = <Ta<f32>>::u();
        let mut B_6413: Ta<f64> = <Ta<f64>>::u();
        let mut V_6414: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9432: i64 = 0;
        let mut q_3_9434: f64 = f64::NAN;
        let mut q_4_9435: f64 = f64::NAN;
        if (a_6402 < 0.02) {
            return;
        }
        F_6410 = self.g_fb_5.clone();
        A_6411 = S_6400.ra_.get();
        D_6412 = S_6400.rd_.get();
        B_6413 = S_6400.rb_.get();
        V_6414 = S_6400.rv_.get();
        i_6406 = 0;;
        'l1: while (i_6406 < 256) {
            q_6409 = ((m::sin((((((i_6406 as f64) * 6.283185307179586) / 256.0) * 7.0) + (t_6403 * 0.05))) + (0.8 * m::sin(((((((i_6406 as f64) * 6.283185307179586) / 256.0) * 13.0) - (t_6403 * 0.07)) + 1.0)))) + (0.6 * m::sin((((((i_6406 as f64) * 6.283185307179586) / 256.0) * 5.0) + (t_6403 * 0.03)))));;
            V_6414.set(i_6406, (if (q_6409 > 0.9) { 1.0 } else { (if (q_6409 > 0.1) { 0.62 } else { (if (q_6409 > (-0.7)) { 0.3 } else { 0.1 }) }) }));;
            i_6406 = i_6406 + 1;
        }
        p_6405 = 0;;
        'l2: while (p_6405 < 8192) {
            'c2: {
                d_6408 = D_6412.get(p_6405);;
                if (d_6408 > len_6404) {
                    break 'c2;
                }
                k_6407 = A_6411.geti(p_6405);;
                if (d_6408 > B_6413.get(k_6407)) {
                    break 'c2;
                }
                q_3_9434 = (1.0 - (d_6408 / len_6404));;
                q_4_9435 = (((if (d_6408 < 16.0) { (V_6414.get(k_6407) + ((1.0 - V_6414.get(k_6407)) * (1.0 - (d_6408 / 16.0)))) } else { V_6414.get(k_6407) }) * q_3_9434) * a_6402);;
                if (q_4_9435 > 0.95) {
                    q_4_9435 = 0.95;;
                }
                i_2_9432 = (p_6405 * 3);;
                { let t0 = i_2_9432; let t1 = F_6410.geti(t0); let t2 = ((t1 as f64) + ((c_6401[0] - (F_6410.geti(i_2_9432) as f64)) * q_4_9435)); F_6410.set(t0, t2);  };
                { let t3 = (i_2_9432 + 1); let t4 = F_6410.geti(t3); let t5 = ((t4 as f64) + ((c_6401[1] - (F_6410.geti((i_2_9432 + 1)) as f64)) * q_4_9435)); F_6410.set(t3, t5);  };
                { let t6 = (i_2_9432 + 2); let t7 = F_6410.geti(t6); let t8 = ((t7 as f64) + ((c_6401[2] - (F_6410.geti((i_2_9432 + 2)) as f64)) * q_4_9435)); F_6410.set(t6, t8);  };
            }
            p_6405 = p_6405 + 1;
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7041: i64 = 0;
        let mut y_2_7042: i64 = 0;
        let mut c_2_7043: [f64; 3] = <[f64; 3]>::u();
        x_2_7041 = x_367;;
        y_2_7042 = y_368;;
        if (((((x_2_7041 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7041 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7042 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7042 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7043 = self.f_C_1(c_369);;
        i_371 = (((y_2_7042 * 128) + x_2_7041) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7043[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7043[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7043[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7043[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7043[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7043[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_aaDisc_622_0(&self, cx_4161: i64, cy_4162: i64, r_4163: f64, c_4164: [f64; 3], a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8398: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_8399: f64 = f64::NAN;
        c_2_8398 = self.f_C_1(c_4164);;
        a_2_8399 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = cx_4161;
        Y_4168 = cy_4162;
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) - cx_4161) * ((X_4167 + i_4170) - cx_4161)) + (((Y_4168 + j_4169) - cy_4162) * ((Y_4168 + j_4169) - cy_4162))) as f64)));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), c_2_8398, (a_2_8399 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_planetPx_934(&self, g_6518: &R<S8>, C4_6519: &Arr<[f64; 3]>, dk_6520: [f64; 3], D_6521: f64, N_6522: f64, al_6523: f64) {
        let mut i_6524: i64 = 0;
        let mut q_6525: [f64; 6] = <[f64; 6]>::u();
        let mut l_6526: f64 = f64::NAN;
        let mut c_6527: [f64; 3] = <[f64; 3]>::u();
        i_6524 = 0;;
        'l1: while (i_6524 < g_6518.pl_.r().len()) {
            q_6525 = g_6518.pl_.r().get(i_6524);;
            l_6526 = ((q_6525[3] * (D_6521 + N_6522)) + (q_6525[4] * ((1.0 - D_6521) - N_6522)));;
            c_6527 = C4_6519.getf(q_6525[2]);;
            self.f_px_20_0((50.0 + q_6525[0]), (25.0 + q_6525[1]), (if (l_6526 > 0.28) { c_6527 } else { (if (l_6526 > 0.08) { self.f_mix_4(c_6527, dk_6520, 0.35) } else { (if (l_6526 > (-0.12)) { self.f_mix_4(c_6527, dk_6520, 0.65) } else { self.f_mix_4(c_6527, dk_6520, 0.86) }) }) }), (q_6525[5] * al_6523));
            i_6524 = i_6524 + 1;
        }
    }

    fn f_veilPx_930(&self, g_6415: &R<S8>, off_6416: f64, a_6417: f64, c_6418: &Arr<[f64; 3]>, y1_6419: i64, kd_6420: i64) {
        let mut x_6421: i64 = 0;
        let mut y_6422: i64 = 0;
        let mut p_6423: i64 = 0;
        let mut i_6424: i64 = 0;
        let mut q_6425: f64 = f64::NAN;
        let mut k_6426: [f64; 3] = <[f64; 3]>::u();
        let mut F_6427: Ta<u8> = <Ta<u8>>::u();
        let mut T_6428: Ta<f32> = <Ta<f32>>::u();
        let mut o_6429: i64 = 0;
        let mut f_6430: f64 = f64::NAN;
        let mut j_6431: i64 = 0;
        if (a_6417 < 0.02) {
            return;
        }
        p_6423 = 0;
        F_6427 = self.g_fb_5.clone();
        T_6428 = g_6415.lt_.get();
        o_6429 = (i32f(off_6416) | i32i(0));
        f_6430 = (off_6416 - (o_6429 as f64));
        y_6422 = 0;;
        'l1: while (y_6422 < y1_6419) {
            x_6421 = 0;;
            'l2: while (x_6421 < 128) {
                j_6431 = i32i(i32i((if (kd_6420 != 0) { (if (kd_6420 > 1) { (i32i(((y_6422 + (i32i(x_6421) >> (4 & 31))) * 2)) & i32i(63)) } else { (i32i(((y_6422 * 2) + (i32i(x_6421) >> (1 & 31)))) & i32i(63)) }) } else { (i32i(((i32i(((y_6422 * 5) - (x_6421 * 2))) >> (2 & 31)) + 128)) & i32i(63)) })) << (8 & 31));;
                q_6425 = ((T_6428.get((j_6431 + (i32i((x_6421 + o_6429)) & i32i(255)))) * (1.0 - f_6430)) + (T_6428.get((j_6431 + (i32i(((x_6421 + o_6429) + 1)) & i32i(255)))) * f_6430));;
                k_6426 = c_6418.get((if (q_6425 < 0.3) { 0 } else { (if (q_6425 < 0.43) { 1 } else { (if (q_6425 < 0.56) { 2 } else { (if (q_6425 < 0.7) { 3 } else { 4 }) }) }) }));;
                i_6424 = (p_6423 * 3);;
                { let t0 = i_6424; let t1 = F_6427.geti(t0); let t2 = ((t1 as f64) + ((k_6426[0] - (F_6427.geti(i_6424) as f64)) * a_6417)); F_6427.set(t0, t2);  };
                { let t3 = (i_6424 + 1); let t4 = F_6427.geti(t3); let t5 = ((t4 as f64) + ((k_6426[1] - (F_6427.geti((i_6424 + 1)) as f64)) * a_6417)); F_6427.set(t3, t5);  };
                { let t6 = (i_6424 + 2); let t7 = F_6427.geti(t6); let t8 = ((t7 as f64) + ((k_6426[2] - (F_6427.geti((i_6424 + 2)) as f64)) * a_6417)); F_6427.set(t6, t8);  };
                x_6421 = x_6421 + 1; p_6423 = p_6423 + 1;
            }
            y_6422 = y_6422 + 1;
        }
    }

    fn f_bake_908(&self, o_6242: &R<S21>) -> R<S17> {
        let mut P_6243: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_6244: i64 = 0;
        let mut j_6245: i64 = 0;
        let mut k_6246: i64 = 0;
        let mut n_6247: f64 = f64::NAN;
        let mut T_6248: Ta<f32> = <Ta<f32>>::u();
        let mut M_6249: Ta<u8> = <Ta<u8>>::u();
        let mut sd_6250: f64 = f64::NAN;
        let mut u_6251: f64 = f64::NAN;
        let mut v_6252: f64 = f64::NAN;
        let mut x_6254: f64 = f64::NAN;
        let mut y_6255: f64 = f64::NAN;
        let mut z_6256: f64 = f64::NAN;
        let mut d_6257: [f64; 3] = <[f64; 3]>::u();
        let mut r_6258: f64 = f64::NAN;
        let mut a_6259: f64 = f64::NAN;
        let mut b_6260: [f64; 4] = <[f64; 4]>::u();
        let mut best_6261: i64 = 0;
        let mut c_6262: i64 = 0;
        let mut rm_6263: f64 = f64::NAN;
        let mut cr_6264: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut h_6265: i64 = 0;
        let mut w_6266: i64 = 0;
        let mut i_2_9328: i64 = 0;
        let mut z_3_9330: f64 = f64::NAN;
        let mut z_4_9331: f64 = f64::NAN;
        let mut r_3_9333: f64 = f64::NAN;
        let mut r_4_9334: f64 = f64::NAN;
        let mut a_3_9336: f64 = f64::NAN;
        let mut a_4_9337: f64 = f64::NAN;
        let mut a_5_9338: f64 = f64::NAN;
        let mut d_3_9340: [f64; 3] = <[f64; 3]>::u();
        let mut x_2_9343: f64 = f64::NAN;
        let mut y_2_9345: f64 = f64::NAN;
        let mut k_2_9348: i64 = 0;
        let mut k_3_9349: i64 = 0;
        P_6243 = Arr::<[f64; 4]>::of(vec![]);
        n_6247 = { let t0 = o_6242.pl_.get(); if tr(t0) { t0 } else { 17.0 } };
        T_6248 = Ta::<f32>::new(((80 * 80) as f64));
        M_6249 = Ta::<u8>::new(((80 * 80) as f64));
        sd_6250 = o_6242.seed_.get();
        rm_6263 = 0.0;
        i_6244 = 0;;
        'l1: while ((i_6244 as f64) < n_6247) {
            z_6256 = (1.0 - ((2.0 * ((i_6244 as f64) + 0.5)) / n_6247));;
            r_6258 = m::sqrt((1.0 - (z_6256 * z_6256)));;
            a_6259 = (((i_6244 as f64) * 2.39996) + (self.f_hsh_84_1((sd_6250 + ((i_6244 as f64) * 1.7))) * 0.9));;
            d_6257 = self.f_unit_904((r_6258 * m::cos(a_6259)), (r_6258 * m::sin(a_6259)), (z_6256 + ((self.f_hsh_84_1((sd_6250 + ((i_6244 as f64) * 5.1))) - 0.5) * 0.3)));;
            let _ = P_6243.clone().push([d_6257[0], d_6257[1], d_6257[2], ((0.8 + (0.2 * self.f_hsh_84_1(((sd_6250 * 3.0) + ((i_6244 as f64) * 2.9))))) * m::sqrt((((((d_6257[0] * d_6257[0]) * o_6242.s_.get()[0]) * o_6242.s_.get()[0]) + (((d_6257[1] * d_6257[1]) * o_6242.s_.get()[1]) * o_6242.s_.get()[1])) + (((d_6257[2] * d_6257[2]) * o_6242.s_.get()[2]) * o_6242.s_.get()[2]))))]);
            i_6244 = i_6244 + 1;
        }
        cr_6264 = o_6242.cr_.get().map(|b0_: [f64; 5], b1_: i64| -> [f64; 5] { let mut q_6267: [f64; 5] = b0_;         let mut e_6268: [f64; 3] = <[f64; 3]>::u();
        e_6268 = self.f_unit_904(q_6267[0], q_6267[1], q_6267[2]);
        return [e_6268[0], e_6268[1], e_6268[2], q_6267[3], q_6267[4]];
 });
        j_6245 = 0;;
        'l2: while (j_6245 < 80) {
            i_2_9328 = 0;;
            'l3: while (i_2_9328 < 80) {
                u_6251 = ((((i_2_9328 as f64) / ((80 - 1) as f64)) * 2.0) - 1.0);;
                v_6252 = ((((j_6245 as f64) / ((80 - 1) as f64)) * 2.0) - 1.0);;
                z_3_9330 = ((1.0 - m::abs(u_6251)) - m::abs(v_6252));;
                if (z_3_9330 < 0.0) {
                    x_6254 = ((1.0 - m::abs(v_6252)) * ((if (u_6251 < 0.0) { (-1) } else { 1 }) as f64));;
                    y_6255 = ((1.0 - m::abs(u_6251)) * ((if (v_6252 < 0.0) { (-1) } else { 1 }) as f64));;
                } else {
                    x_6254 = u_6251;;
                    y_6255 = v_6252;;
                }
                d_3_9340 = self.f_unit_904(x_6254, y_6255, z_3_9330);;
                x_2_9343 = d_3_9340[0];;
                y_2_9345 = d_3_9340[1];;
                z_4_9331 = d_3_9340[2];;
                r_3_9333 = 9.0;;
                best_6261 = 0;;
                k_6246 = 0;;
                'l4: while ((k_6246 as f64) < n_6247) {
                    a_3_9336 = (((P_6243.at(k_6246)[0] * x_2_9343) + (P_6243.at(k_6246)[1] * y_2_9345)) + (P_6243.at(k_6246)[2] * z_4_9331));;
                    if ((a_3_9336 > 0.05) && ((P_6243.at(k_6246)[3] / a_3_9336) < r_3_9333)) {
                        r_3_9333 = (P_6243.at(k_6246)[3] / a_3_9336);;
                        best_6261 = k_6246;;
                    }
                    k_6246 = k_6246 + 1;
                }
                r_4_9334 = m::min(r_3_9333, (1.25 * m::max(m::max(o_6242.s_.get()[0], o_6242.s_.get()[1]), o_6242.s_.get()[2])));;
                c_6262 = (if (self.f_hsh_84_1((((best_6261 as f64) * 3.3) + sd_6250)) > 0.6) { 2 } else { 1 });;
                k_2_9348 = 0;;
                'l5: while (k_2_9348 < cr_6264.len()) {
                    a_4_9337 = (m::acos(self.f_clamp_2_0((((cr_6264.at(k_2_9348)[0] * x_2_9343) + (cr_6264.at(k_2_9348)[1] * y_2_9345)) + (cr_6264.at(k_2_9348)[2] * z_4_9331)), (-1), 1)) / cr_6264.at(k_2_9348)[3]);;
                    if (a_4_9337 < 1.0) {
                        r_4_9334 = (r_4_9334 - (cr_6264.at(k_2_9348)[4] * m::min(1.0, ((1.0 - (a_4_9337 * a_4_9337)) * 1.7))));;
                        if (a_4_9337 < 0.62) {
                            c_6262 = 4;;
                        }
                    } else {
                        if (a_4_9337 < 1.3) {
                            r_4_9334 = (r_4_9334 + (((cr_6264.at(k_2_9348)[4] * 0.22) * (1.3 - a_4_9337)) / 0.3));;
                        }
                    }
                    k_2_9348 = k_2_9348 + 1;
                }
                if o_6242.vein_.get().some() {
                    k_3_9349 = 0;;
                    'l6: while (k_3_9349 < o_6242.vein_.r().len()) {
                        b_6260 = o_6242.vein_.r().get(k_3_9349);;
                        a_5_9338 = ((((((b_6260[0] * x_2_9343) + (b_6260[1] * y_2_9345)) + (b_6260[2] * z_4_9331)) - b_6260[3]) + (0.05 * m::sin(((x_2_9343 * 6.0) + (k_3_9349 as f64))))) + (0.05 * m::sin(((y_2_9345 * 8.0) + (z_4_9331 * 3.0)))));;
                        if (m::abs(a_5_9338) < { let t1 = o_6242.vw_.get(); if tr(t1) { t1 } else { 0.07 } }) {
                            c_6262 = 3;;
                        }
                        k_3_9349 = k_3_9349 + 1;
                    }
                }
                T_6248.set(((j_6245 * 80) + i_2_9328), r_4_9334);;
                M_6249.seti(((j_6245 * 80) + i_2_9328), c_6262);;
                if (r_4_9334 > rm_6263) {
                    rm_6263 = r_4_9334;;
                }
                i_2_9328 = i_2_9328 + 1;
            }
            j_6245 = j_6245 + 1;
        }
        h_6265 = i64f(m::ceil(((o_6242.r_.get() * rm_6263) + 0.5)));
        w_6266 = ((h_6265 * 2) + 1);
        return R::new(S17 { F_: JC::new(Ta::<u8>::new((((o_6242.n_.get() * (w_6266 as f64)) * (w_6266 as f64)) * 5.0))), ok_: JC::new(Ta::<u8>::new(o_6242.n_.get())), T_: JC::new(T_6248.clone()), M_: JC::new(M_6249.clone()), rm_: Cell::new(rm_6263), a0_: Cell::new({ let t2 = o_6242.a0_.get(); if tr(t2) { t2 } else { 0.0 } }), ax_: Cell::new(self.f_unit_904(o_6242.ax_.get()[0], o_6242.ax_.get()[1], o_6242.ax_.get()[2])), n_: Cell::new(o_6242.n_.get()), w_: Cell::new((w_6266 as f64)), h_: Cell::new((h_6265 as f64)), r_: Cell::new(o_6242.r_.get()), arc_: Cell::new({ let t3 = o_6242.arc_.get(); if tr(t3) { t3 } else { 6.283185307179586 } }) });
    }

    fn f_lut_966(&self, key_6895: Sym, hex_6896: [f64; 3], hz_6897: f64, dim_6898: f64, flt_6899: f64, flat_6817: f64, S_6786: &R<S4>, amb_6830: [f64; 3], N_6803: f64, lgt_6831: [f64; 3], vg_6834: [f64; 3], sS_6832: [f64; 3], sS2_6833: [f64; 3], sb_6811: [f64; 3], sl_6812: [f64; 3]) -> Ta<f64> {
        let mut flt_6899 = flt_6899;
        let mut L_6900: Ta<f64> = <Ta<f64>>::u();
        let mut A_6901: [f64; 3] = <[f64; 3]>::u();
        let mut m_6902: i64 = 0;
        let mut u_6903: i64 = 0;
        let mut i_6904: i64 = 0;
        let mut s_6905: f64 = f64::NAN;
        let mut l_6906: f64 = f64::NAN;
        let mut z_6907: f64 = f64::NAN;
        let mut f_6908: f64 = f64::NAN;
        let mut z_2_9687: f64 = f64::NAN;
        if flt_6899.is_nan() {
            flt_6899 = flat_6817;;
        }
        L_6900 = { let t0 = S_6786.LU_.r().get((key_6895.0 as f64)); if t0.some() { t0 } else { { let t1 = S_6786.LU_.get(); let t2 = key_6895; let t3 = Ta::<f64>::new(105.0); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        A_6901 = self.f_C_1(hex_6896);
        m_6902 = 0;;
        'l1: while (m_6902 < 5) {
            u_6903 = 0;;
            'l2: while (u_6903 < 7) {
                i_6904 = 0;;
                'l3: while (i_6904 < 3) {
                    f_6908 = ((vg(&self.g_TONE_6175, u_6903) * (1.0 - flt_6899)) + (0.48 * flt_6899));;
                    s_6905 = ((vg(&amb_6830, i_6904) * (0.42 + ((0.58 * vg(&A_6901, i_6904)) / 255.0))) * (0.74 - (0.05 * N_6803)));;
                    l_6906 = ((vg(&lgt_6831, i_6904) * (0.14 + ((0.98 * vg(&A_6901, i_6904)) / 255.0))) * (1.0 - (0.1 * N_6803)));;
                    if (m_6902 == 1) {
                        l_6906 = (l_6906 * 0.9);;
                        s_6905 = (s_6905 * 0.94);;
                    }
                    if (m_6902 == 3) {
                        l_6906 = (l_6906 * 0.84);;
                        s_6905 = (s_6905 * 0.9);;
                    }
                    z_6907 = (s_6905 + ((l_6906 - s_6905) * f_6908));;
                    if (m_6902 == 2) {
                        z_6907 = ((z_6907 * 0.15) + ((if (u_6903 > 4) { ((vg(&vg_6834, i_6904) * 0.45) + 140.0) } else { vg(&vg_6834, i_6904) }) * 0.85));;
                    }
                    if (m_6902 == 4) {
                        z_6907 = (if (u_6903 > 2) { vg(&sS_6832, i_6904) } else { vg(&sS2_6833, i_6904) });;
                    }
                    z_6907 = (z_6907 * dim_6898);;
                    z_6907 = (z_6907 + ((((vg(&sb_6811, i_6904) * 0.5) + (vg(&sl_6812, i_6904) * 0.5)) - z_6907) * hz_6897));;
                    z_2_9687 = (if (z_6907 > 255.0) { 255.0 } else { z_6907 });;
                    L_6900.set(((((m_6902 * 7) + u_6903) * 3) + i_6904), z_2_9687);;
                    i_6904 = i_6904 + 1;
                }
                u_6903 = u_6903 + 1;
            }
            m_6902 = m_6902 + 1;
        }
        return L_6900.clone();
    }

    fn f_nearAt_907(&self, x_6235: f64, y_6236: f64, z_6237: f64) -> i64 {
        let mut s_6238: f64 = f64::NAN;
        let mut u_6239: f64 = f64::NAN;
        let mut v_6240: f64 = f64::NAN;
        let mut t_6241: f64 = f64::NAN;
        s_6238 = (1.0 / (((if (x_6235 < 0.0) { (-x_6235) } else { x_6235 }) + (if (y_6236 < 0.0) { (-y_6236) } else { y_6236 })) + (if (z_6237 < 0.0) { (-z_6237) } else { z_6237 })));
        u_6239 = (x_6235 * s_6238);
        v_6240 = (y_6236 * s_6238);
        if (z_6237 < 0.0) {
            t_6241 = ((1.0 - (if (v_6240 < 0.0) { (-v_6240) } else { v_6240 })) * ((if (u_6239 < 0.0) { (-1) } else { 1 }) as f64));;
            v_6240 = ((1.0 - (if (u_6239 < 0.0) { (-u_6239) } else { u_6239 })) * ((if (v_6240 < 0.0) { (-1) } else { 1 }) as f64));;
            u_6239 = t_6241;;
        }
        return (((i32f(((((v_6240 + 1.0) * 0.5) * ((80 - 1) as f64)) + 0.5)) | i32i(0)) * 80) + (i32f(((((u_6239 + 1.0) * 0.5) * ((80 - 1) as f64)) + 0.5)) | i32i(0)));
    }

    fn f_octa_905(&self, x_6217: f64, y_6218: f64, z_6219: f64) {
        let mut s_6220: f64 = f64::NAN;
        let mut u_6221: f64 = f64::NAN;
        let mut v_6222: f64 = f64::NAN;
        let mut t_6223: f64 = f64::NAN;
        s_6220 = ((m::abs(x_6217) + m::abs(y_6218)) + m::abs(z_6219));
        u_6221 = (x_6217 / s_6220);
        v_6222 = (y_6218 / s_6220);
        if (z_6219 < 0.0) {
            t_6223 = ((1.0 - m::abs(v_6222)) * ((if (u_6221 < 0.0) { (-1) } else { 1 }) as f64));;
            v_6222 = ((1.0 - m::abs(u_6221)) * ((if (v_6222 < 0.0) { (-1) } else { 1 }) as f64));;
            u_6221 = t_6223;;
        }
        self.g_OU_6156.set((((u_6221 + 1.0) * 0.5) * ((80 - 1) as f64)));;
        self.g_OV_6157.set((((v_6222 + 1.0) * 0.5) * ((80 - 1) as f64)));;
    }

    fn f_radAt_906(&self, T_6224: &Ta<f32>, x_6225: f64, y_6226: f64, z_6227: f64) -> f64 {
        let mut i_6228: i64 = 0;
        let mut j_6229: i64 = 0;
        let mut a_6230: f64 = f64::NAN;
        let mut b_6231: f64 = f64::NAN;
        let mut p_6232: i64 = 0;
        let mut q_6233: i64 = 0;
        let mut r_6234: i64 = 0;
        self.f_octa_905(x_6225, y_6226, z_6227);
        i_6228 = (i32f(self.g_OU_6156.get()) | i32i(0));
        j_6229 = (i32f(self.g_OV_6157.get()) | i32i(0));
        a_6230 = (self.g_OU_6156.get() - (i_6228 as f64));
        b_6231 = (self.g_OV_6157.get() - (j_6229 as f64));
        p_6232 = ((j_6229 * 80) + i_6228);
        q_6233 = (if (i_6228 < (80 - 1)) { 1 } else { 0 });
        r_6234 = (if (j_6229 < (80 - 1)) { 80 } else { 0 });
        return ((((T_6224.get(p_6232) * (1.0 - a_6230)) + (T_6224.get((p_6232 + q_6233)) * a_6230)) * (1.0 - b_6231)) + (((T_6224.get((p_6232 + r_6234)) * (1.0 - a_6230)) + (T_6224.get(((p_6232 + r_6234) + q_6233)) * a_6230)) * b_6231));
    }

    fn f_nrm_911(&self, T_6323: &Ta<f32>, x_6324: f64, y_6325: f64, z_6326: f64) -> f64 {
        return (m::sqrt((((x_6324 * x_6324) + (y_6325 * y_6325)) + (z_6326 * z_6326))) - self.f_radAt_906(&T_6323, x_6324, y_6325, z_6326));
    }

    fn f_step_910(&self, o_6269: &R<S17>, f_6270: f64) {
        let mut a_6271: f64 = f64::NAN;
        let mut T_6272: Ta<f32> = <Ta<f32>>::u();
        let mut M_6273: Ta<u8> = <Ta<u8>>::u();
        let mut R_6274: f64 = f64::NAN;
        let mut rm_6275: f64 = f64::NAN;
        let mut h_6276: f64 = f64::NAN;
        let mut w_6277: f64 = f64::NAN;
        let mut F_6278: Ta<u8> = <Ta<u8>>::u();
        let mut L_6279: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut e_6280: f64 = f64::NAN;
        let mut st_6281: f64 = f64::NAN;
        let mut i_6282: f64 = f64::NAN;
        let mut j_6283: f64 = f64::NAN;
        let mut k_6284: i64 = 0;
        let mut u_6285: f64 = f64::NAN;
        let mut v_6286: f64 = f64::NAN;
        let mut b_6287: f64 = f64::NAN;
        let mut x_6288: f64 = f64::NAN;
        let mut y_6289: f64 = f64::NAN;
        let mut z_6290: f64 = f64::NAN;
        let mut q_6291: f64 = f64::NAN;
        let mut d_6292: f64 = f64::NAN;
        let mut t_6293: f64 = f64::NAN;
        let mut g_6294: [f64; 3] = <[f64; 3]>::u();
        let mut l_6295: f64 = f64::NAN;
        let mut ok_6296: bool = false;
        let mut s2_6297: f64 = f64::NAN;
        let mut ca_6298: f64 = f64::NAN;
        let mut sa_6299: f64 = f64::NAN;
        let mut ic_6300: f64 = f64::NAN;
        let mut X_6301: f64 = f64::NAN;
        let mut Y_6302: f64 = f64::NAN;
        let mut Z_6303: f64 = f64::NAN;
        let mut m0_6304: f64 = f64::NAN;
        let mut m1_6305: f64 = f64::NAN;
        let mut m2_6306: f64 = f64::NAN;
        let mut m3_6307: f64 = f64::NAN;
        let mut m4_6308: f64 = f64::NAN;
        let mut m5_6309: f64 = f64::NAN;
        let mut m6_6310: f64 = f64::NAN;
        let mut m7_6311: f64 = f64::NAN;
        let mut m8_6312: f64 = f64::NAN;
        let mut B_6313: Ta<f64> = <Ta<f64>>::u();
        let mut bx_6314: f64 = f64::NAN;
        let mut by_6315: f64 = f64::NAN;
        let mut bz_6316: f64 = f64::NAN;
        let mut gx_6317: f64 = f64::NAN;
        let mut gy_6318: f64 = f64::NAN;
        let mut gz_6319: f64 = f64::NAN;
        let mut xx_6320: f64 = f64::NAN;
        let mut yy_6321: f64 = f64::NAN;
        let mut zz_6322: f64 = f64::NAN;
        let mut k_2_9353: i64 = 0;
        let mut k_3_9354: i64 = 0;
        let mut g_3_9356: f64 = f64::NAN;
        let mut g_4_9357: f64 = f64::NAN;
        let mut b_2_9361: f64 = f64::NAN;
        let mut d_3_9370: f64 = f64::NAN;
        a_6271 = (o_6269.a0_.get() + ((f_6270 / o_6269.n_.get()) * o_6269.arc_.get()));
        T_6272 = o_6269.T_.get();
        M_6273 = o_6269.M_.get();
        R_6274 = o_6269.r_.get();
        rm_6275 = o_6269.rm_.get();
        h_6276 = o_6269.h_.get();
        w_6277 = o_6269.w_.get();
        F_6278 = o_6269.F_.get();
        L_6279 = self.g_LDIR_6160.clone();
        e_6280 = 0.05;
        st_6281 = m::max(0.07, (0.6 / R_6274));
        ca_6298 = m::cos(a_6271);
        sa_6299 = m::sin(a_6271);
        ic_6300 = (1.0 - ca_6298);
        X_6301 = o_6269.ax_.get()[0];
        Y_6302 = o_6269.ax_.get()[1];
        Z_6303 = o_6269.ax_.get()[2];
        m0_6304 = (ca_6298 + ((X_6301 * X_6301) * ic_6300));
        m1_6305 = (((X_6301 * Y_6302) * ic_6300) - (Z_6303 * sa_6299));
        m2_6306 = (((X_6301 * Z_6303) * ic_6300) + (Y_6302 * sa_6299));
        m3_6307 = (((Y_6302 * X_6301) * ic_6300) + (Z_6303 * sa_6299));
        m4_6308 = (ca_6298 + ((Y_6302 * Y_6302) * ic_6300));
        m5_6309 = (((Y_6302 * Z_6303) * ic_6300) - (X_6301 * sa_6299));
        m6_6310 = (((Z_6303 * X_6301) * ic_6300) - (Y_6302 * sa_6299));
        m7_6311 = (((Z_6303 * Y_6302) * ic_6300) + (X_6301 * sa_6299));
        m8_6312 = (ca_6298 + ((Z_6303 * Z_6303) * ic_6300));
        B_6313 = Ta::<f64>::new(9.0);
        k_6284 = 0;;
        'l1: while (k_6284 < 3) {
            g_6294 = L_6279.get(k_6284);;
            B_6313.set((k_6284 * 3), (((m0_6304 * g_6294[0]) + (m1_6305 * g_6294[1])) + (m2_6306 * g_6294[2])));;
            B_6313.set(((k_6284 * 3) + 1), (((m3_6307 * g_6294[0]) + (m4_6308 * g_6294[1])) + (m5_6309 * g_6294[2])));;
            B_6313.set(((k_6284 * 3) + 2), (((m6_6310 * g_6294[0]) + (m7_6311 * g_6294[1])) + (m8_6312 * g_6294[2])));;
            k_6284 = k_6284 + 1;
        }
        o_6269.ok_.r().setif(f_6270, 1);;
        j_6283 = (-h_6276);;
        'l2: while (j_6283 <= h_6276) {
            i_6282 = (-h_6276);;
            'l3: while (i_6282 <= h_6276) {
                'c3: {
                    u_6285 = (i_6282 / R_6274);;
                    v_6286 = (j_6283 / R_6274);;
                    b_6287 = (((rm_6275 * rm_6275) - (u_6285 * u_6285)) - (v_6286 * v_6286));;
                    if (b_6287 <= 0.0) {
                        break 'c3;
                    }
                    z_6290 = m::sqrt(b_6287);;
                    ok_6296 = false;;
                    bx_6314 = ((m0_6304 * u_6285) + (m1_6305 * v_6286));
                    by_6315 = ((m3_6307 * u_6285) + (m4_6308 * v_6286));
                    bz_6316 = ((m6_6310 * u_6285) + (m7_6311 * v_6286));
                    t_6293 = z_6290;;
                    'l4: while (t_6293 > (-z_6290)) {
                        x_6288 = (bx_6314 + (m2_6306 * t_6293));;
                        y_6289 = (by_6315 + (m5_6309 * t_6293));;
                        q_6291 = (bz_6316 + (m8_6312 * t_6293));;
                        d_6292 = T_6272.get(self.f_nearAt_907(x_6288, y_6289, q_6291));;
                        if ((((x_6288 * x_6288) + (y_6289 * y_6289)) + (q_6291 * q_6291)) < (d_6292 * d_6292)) {
                            ok_6296 = true;;
                            break 'l4;
                        }
                        t_6293 = (t_6293 - st_6281);;
                    }
                    if !ok_6296 {
                        break 'c3;
                    }
                    g_3_9356 = (st_6281 / 2.0);;
                    k_2_9353 = 0;;
                    'l5: while (k_2_9353 < 4) {
                        t_6293 = (t_6293 + (if (self.f_nrm_911(&T_6272, x_6288, y_6289, q_6291) < 0.0) { g_3_9356 } else { (-g_3_9356) }));;
                        g_3_9356 = (g_3_9356 / 2.0);;
                        x_6288 = (bx_6314 + (m2_6306 * t_6293));;
                        y_6289 = (by_6315 + (m5_6309 * t_6293));;
                        q_6291 = (bz_6316 + (m8_6312 * t_6293));;
                        k_2_9353 = k_2_9353 + 1;
                    }
                    gx_6317 = (self.f_nrm_911(&T_6272, (x_6288 + e_6280), y_6289, q_6291) - self.f_nrm_911(&T_6272, (x_6288 - e_6280), y_6289, q_6291));
                    gy_6318 = (self.f_nrm_911(&T_6272, x_6288, (y_6289 + e_6280), q_6291) - self.f_nrm_911(&T_6272, x_6288, (y_6289 - e_6280), q_6291));
                    gz_6319 = (self.f_nrm_911(&T_6272, x_6288, y_6289, (q_6291 + e_6280)) - self.f_nrm_911(&T_6272, x_6288, y_6289, (q_6291 - e_6280)));
                    g_4_9357 = { let t0 = m::sqrt((((gx_6317 * gx_6317) + (gy_6318 * gy_6318)) + (gz_6319 * gz_6319))); if tr(t0) { t0 } else { 1.0 } };;
                    gx_6317 = (gx_6317 / g_4_9357);;
                    gy_6318 = (gy_6318 / g_4_9357);;
                    gz_6319 = (gz_6319 / g_4_9357);;
                    l_6295 = (((((((f_6270 * w_6277) + j_6283) + h_6276) * w_6277) + i_6282) + h_6276) * 5.0);;
                    { let t1 = (l_6295 + 3.0); let t2 = M_6273.geti(self.f_nearAt_907(x_6288, y_6289, q_6291)); F_6278.setif(t1, t2); };
                    { let t3 = (l_6295 + 4.0); let t4 = self.f_clamp_2_1(i64f(m::round((128.0 - (127.0 * (((m1_6305 * gx_6317) + (m4_6308 * gy_6318)) + (m7_6311 * gz_6319)))))), 1, 255); F_6278.setif(t3, t4); };
                    k_3_9354 = 0;;
                    'l6: while (k_3_9354 < 9) {
                        b_2_9361 = (((gx_6317 * B_6313.get(k_3_9354)) + (gy_6318 * B_6313.get((k_3_9354 + 1)))) + (gz_6319 * B_6313.get((k_3_9354 + 2))));;
                        if (b_2_9361 > 0.02) {
                            s2_6297 = 0.12;;
                            'l7: while (s2_6297 < 0.42) {
                                xx_6320 = ((x_6288 + (gx_6317 * 0.03)) + (B_6313.get(k_3_9354) * s2_6297));
                                yy_6321 = ((y_6289 + (gy_6318 * 0.03)) + (B_6313.get((k_3_9354 + 1)) * s2_6297));
                                zz_6322 = ((q_6291 + (gz_6319 * 0.03)) + (B_6313.get((k_3_9354 + 2)) * s2_6297));
                                d_3_9370 = T_6272.get(self.f_nearAt_907(xx_6320, yy_6321, zz_6322));;
                                if ((((xx_6320 * xx_6320) + (yy_6321 * yy_6321)) + (zz_6322 * zz_6322)) < (d_3_9370 * d_3_9370)) {
                                    b_2_9361 = 0.0;;
                                    break 'l7;
                                }
                                s2_6297 = (s2_6297 + 0.09);;
                            }
                        }
                        { let t5 = (l_6295 + ((k_3_9354 as f64) / 3.0)); let t6 = self.f_clamp_2_1(i64f(m::round((b_2_9361 * 255.0))), 0, 255); F_6278.setif(t5, t6); };
                        k_3_9354 = (k_3_9354 + 3);;
                    }
                }
                i_6282 = i_6282 + 1.0;
            }
            j_6283 = j_6283 + 1.0;
        }
    }

    fn f_rockPx_932(&self, R_6452: &R<S17>, an_6453: f64, cx_6454: f64, cy_6455: f64, LU_6456: &Ta<f64>, D_6457: f64, U_6458: f64, N_6459: f64, sn_6460: f64, sh_6461: f64) {
        let mut f_6462: f64 = f64::NAN;
        let mut w_6463: f64 = f64::NAN;
        let mut x0_6464: f64 = f64::NAN;
        let mut y0_6465: f64 = f64::NAN;
        let mut i_6466: i64 = 0;
        let mut j_6467: i64 = 0;
        let mut p_6468: f64 = f64::NAN;
        let mut q_6469: i64 = 0;
        let mut l_6470: f64 = f64::NAN;
        let mut m_6471: i64 = 0;
        let mut F_6472: Ta<u8> = <Ta<u8>>::u();
        let mut A_6473: Ta<u8> = <Ta<u8>>::u();
        let mut X_6474: f64 = f64::NAN;
        let mut Y_6475: f64 = f64::NAN;
        let mut u_6476: i64 = 0;
        let mut th_6477: f64 = f64::NAN;
        let mut X_3_9454: f64 = f64::NAN;
        f_6462 = ((i64f(m::floor((((an_6453 / R_6452.arc_.get()) - (i64f(m::floor((an_6453 / R_6452.arc_.get()))) as f64)) * R_6452.n_.get()))) as f64) % R_6452.n_.get());
        w_6463 = R_6452.w_.get();
        x0_6464 = ((i64f(m::round(cx_6454)) as f64) - R_6452.h_.get());
        y0_6465 = ((i64f(m::round(cy_6455)) as f64) - R_6452.h_.get());
        F_6472 = self.g_fb_5.clone();
        A_6473 = R_6452.F_.get();
        th_6477 = (262.0 - (120.0 * sn_6460));
        if !(R_6452.ok_.r().getif(f_6462) != 0) {
            self.f_step_910(&R_6452, f_6462);
        }
        j_6467 = 0;;
        'l1: while ((j_6467 as f64) < w_6463) {
            'c1: {
                Y_6475 = (y0_6465 + (j_6467 as f64));;
                if ((Y_6475 < 0.0) || (Y_6475 > 63.0)) {
                    break 'c1;
                }
                p_6468 = ((((f_6462 * w_6463) + (j_6467 as f64)) * w_6463) * 5.0);;
                i_6466 = 0;;
                'l2: while ((i_6466 as f64) < w_6463) {
                    'c2: {
                        m_6471 = A_6473.getif((p_6468 + 3.0));;
                        if !(m_6471 != 0) {
                            break 'c2;
                        }
                        X_6474 = (x0_6464 + (i_6466 as f64));;
                        if ((X_6474 < 0.0) || (X_6474 > 127.0)) {
                            break 'c2;
                        }
                        l_6470 = (((((A_6473.getif(p_6468) as f64) * D_6457) + ((A_6473.getif((p_6468 + 1.0)) as f64) * U_6458)) + ((A_6473.getif((p_6468 + 2.0)) as f64) * N_6459)) * sh_6461);;
                        u_6476 = (if (l_6470 < 14.0) { 0 } else { (if (l_6470 < 50.0) { 1 } else { (if (l_6470 < 90.0) { 2 } else { (if (l_6470 < 130.0) { 3 } else { (if (l_6470 < 172.0) { 4 } else { (if (l_6470 < 216.0) { 5 } else { 6 }) }) }) }) }) });;
                        q_6469 = ((((if ((A_6473.getif((p_6468 + 4.0)) as f64) > th_6477) { 4 } else { (m_6471 - 1) }) * 7) + u_6476) * 3);;
                        X_3_9454 = (((Y_6475 * 128.0) + X_6474) * 3.0);;
                        F_6472.setf(X_3_9454, LU_6456.get(q_6469));;
                        F_6472.setf((X_3_9454 + 1.0), LU_6456.get((q_6469 + 1)));;
                        F_6472.setf((X_3_9454 + 2.0), LU_6456.get((q_6469 + 2)));;
                    }
                    i_6466 = i_6466 + 1; p_6468 = (p_6468 + 5.0);;
                }
            }
            j_6467 = j_6467 + 1;
        }
    }

    fn f_rock_967(&self, key_6910: Sym, an_6911: f64, x_6912: f64, y_6913: f64, hex_6914: [f64; 3], hz_6915: f64, dim_6916: f64, sh_6917: f64, flt_6918: f64, g_6787: &R<S8>, flat_6817: f64, S_6786: &R<S4>, amb_6830: [f64; 3], N_6803: f64, lgt_6831: [f64; 3], vg_6834: [f64; 3], sS_6832: [f64; 3], sS2_6833: [f64; 3], sb_6811: [f64; 3], sl_6812: [f64; 3], D_6801: f64, U_6802: f64) {
        let mut R_6919: R<S17> = <R<S17>>::u();
        R_6919 = { let t0 = g_6787.R_.r().get((key_6910.0 as f64)); if t0.some() { t0 } else { { let t1 = g_6787.R_.get(); let t2 = key_6910; let t3 = self.f_bake_908(&self.g_SPEC_6164.dg(key_6910)); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        if ((((x_6912 < (-R_6919.h_.get())) || (x_6912 > (127.0 + R_6919.h_.get()))) || (y_6913 < (-R_6919.h_.get()))) || (y_6913 > (63.0 + R_6919.h_.get()))) {
            return;
        }
        self.f_rockPx_932(&R_6919, an_6911, x_6912, y_6913, &self.f_lut_966(key_6910, { let t4 = hex_6914; if t4.some() { t4 } else { self.g_KIN_6165.dg(key_6910) } }, hz_6915, { let t5 = dim_6916; if tr(t5) { t5 } else { 1.0 } }, flt_6918, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812), D_6801, U_6802, N_6803, m::max(S_6786.d[15].get(), (S_6786.d[16].get() * 0.7)), { let t6 = sh_6917; if tr(t6) { t6 } else { 1.0 } });
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_wallPx_936(&self, g_6554: &R<S8>, off_6555: f64, v_6556: f64, c_6557: &Arr<[f64; 3]>) {
        let mut x_6558: i64 = 0;
        let mut y_6559: i64 = 0;
        let mut e_6560: f64 = f64::NAN;
        let mut q_6561: i64 = 0;
        let mut i_6562: i64 = 0;
        let mut k_6563: f64 = f64::NAN;
        let mut F_6564: Ta<u8> = <Ta<u8>>::u();
        let mut N_6565: Ta<f32> = <Ta<f32>>::u();
        let mut T_6566: Ta<f32> = <Ta<f32>>::u();
        let mut o_6567: i64 = 0;
        let mut k_2_9507: [f64; 3] = <[f64; 3]>::u();
        if (v_6556 < 0.02) {
            return;
        }
        F_6564 = self.g_fb_5.clone();
        N_6565 = g_6554.nz_.get();
        T_6566 = g_6554.st_.get();
        o_6567 = (i32f(off_6555) | i32i(0));
        x_6558 = 0;;
        'l1: while (x_6558 < 128) {
            q_6561 = (x_6558 + o_6567);;
            e_6560 = ((((15.0 + (13.0 * self.f_smooth01_150_4(x_6558, 30, 100))) + ((T_6566.get((i32i(i32i(20) << (8 & 31)) + (i32i(q_6561) & i32i(255)))) - 0.5) * 10.0)) + ((N_6565.get((i32i(i32i(9) << (8 & 31)) + (i32i((q_6561 * 2)) & i32i(255)))) - 0.5) * 7.0)) - (44.0 * (1.0 - self.f_smooth01_150_0(((v_6556 * 1.6) - (((127 - x_6558) as f64) * 0.0045)), 0, 1))));;
            y_6559 = 0;;
            'l2: while (((y_6559 as f64) < e_6560) && (y_6559 < 64)) {
                k_6563 = (T_6566.get((i32i(i32i((i32i((y_6559 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6558 + o_6567) + (i32i(y_6559) >> (1 & 31)))) & i32i(255)))) + (if ((e_6560 - (y_6559 as f64)) < 3.0) { (-0.3) } else { 0.0 }));;
                k_2_9507 = c_6557.get((if (k_6563 < 0.3) { 0 } else { (if (k_6563 < 0.46) { 1 } else { (if (k_6563 < 0.62) { 2 } else { 3 }) }) }));;
                i_6562 = (((y_6559 * 128) + x_6558) * 3);;
                F_6564.set(i_6562, k_2_9507[0]);;
                F_6564.set((i_6562 + 1), k_2_9507[1]);;
                F_6564.set((i_6562 + 2), k_2_9507[2]);;
                y_6559 = y_6559 + 1;
            }
            x_6558 = x_6558 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_cloudPx_935(&self, N_6528: &Ta<f32>, c_6529: &R<S23>, dx_6530: i64, a_6531: f64, T_6532: &Arr<[f64; 3]>, gl_6533: f64, wc_6534: [f64; 3], rx_6535: f64, rg_6536: f64) {
        let mut x_6537: i64 = 0;
        let mut y_6538: i64 = 0;
        let mut u_6539: f64 = f64::NAN;
        let mut v_6540: f64 = f64::NAN;
        let mut n_6541: f64 = f64::NAN;
        let mut m_6542: f64 = f64::NAN;
        let mut e_6543: f64 = f64::NAN;
        let mut k_6544: i64 = 0;
        let mut t_6545: f64 = f64::NAN;
        let mut i_6546: f64 = f64::NAN;
        let mut j_6547: f64 = f64::NAN;
        let mut z_6548: f64 = f64::NAN;
        let mut q_6549: f64 = f64::NAN;
        let mut p_6550: [f64; 2] = <[f64; 2]>::u();
        let mut F_6551: Ta<u8> = <Ta<u8>>::u();
        let mut r2_6552: f64 = f64::NAN;
        let mut col_6553: f64 = f64::NAN;
        let mut i_2_9489: f64 = f64::NAN;
        let mut z_3_9502: i64 = 0;
        p_6550 = { let t0 = c_6529.fx_.r().getf(c_6529.gi_.get()); if t0.some() { t0 } else { c_6529.fx_.r().get(0) } };
        F_6551 = self.g_fb_5.clone();
        y_6538 = 0;;
        'l1: while ((y_6538 as f64) < c_6529.h_.get()) {
            x_6537 = 0;;
            'l2: while ((x_6537 as f64) < c_6529.w_.get()) {
                'c2: {
                    i_6546 = ((c_6529.x_.get() + (dx_6530 as f64)) + (x_6537 as f64));;
                    j_6547 = (c_6529.y_.get() + (y_6538 as f64));;
                    if (((i_6546 < 0.0) || (i_6546 >= 128.0)) || (j_6547 < 0.0)) {
                        break 'c2;
                    }
                    u_6539 = ((((x_6537 as f64) / c_6529.w_.get()) * 2.0) - 1.0);;
                    v_6540 = ((((((y_6538 as f64) / c_6529.h_.get()) * 2.0) - 1.0) + (0.45 * u_6539)) + ((N_6528.get((i32i(i32i((i32f(c_6529.sd_.get()) & i32i(63))) << (8 & 31)) + (i32f((((x_6537 * 2) as f64) + c_6529.sd_.get())) & i32i(255)))) - 0.5) * 0.7));;
                    e_6543 = ((1.0 - (u_6539 * u_6539)) * (1.0 - (v_6540 * v_6540)));;
                    if (((u_6539 * u_6539) >= 1.0) || ((v_6540 * v_6540) >= 1.0)) {
                        break 'c2;
                    }
                    n_6541 = N_6528.get((i32i(i32i((i32f(((((y_6538 * 3) + (i32i(x_6537) >> (2 & 31))) as f64) + c_6529.sd_.get())) & i32i(63))) << (8 & 31)) + (i32f((((x_6537 + y_6538) as f64) + (c_6529.sd_.get() * 7.0))) & i32i(255))));;
                    m_6542 = (a_6531 * m::min(0.72, (e_6543 * (0.25 + (1.15 * n_6541)))));;
                    if (m_6542 < 0.03) {
                        break 'c2;
                    }
                    t_6545 = self.f_clamp_2_3((((2.9 - (v_6540 * 1.3)) - (u_6539 * 0.6)) + ((n_6541 - 0.5) * 2.4)), 1, 4.99);;
                    k_6544 = (i32f(t_6545) | i32i(0));;
                    t_6545 = (t_6545 - (k_6544 as f64));;
                    i_2_9489 = (((j_6547 * 128.0) + i_6546) * 3.0);;
                    q_6549 = (if (gl_6533 > 0.02) { (self.f_clamp_2_0((1.0 - (m::sqrt((((((x_6537 as f64) - p_6550[0]) * ((x_6537 as f64) - p_6550[0])) * 0.5) + ((((y_6538 as f64) - p_6550[1]) * ((y_6538 as f64) - p_6550[1])) * 1.6))) / 14.0)), 0, 1) * gl_6533) } else { 0.0 });;
                    r2_6552 = 1e-9;
                    if (rg_6536 > 0.01) {
                        z_6548 = (1.0 - (m::abs(((i_2_9489 - rx_6535) - (((y_6538 - 12) as f64) * 0.5))) / 11.0));;
                        if (z_6548 > 0.0) {
                            r2_6552 = ((((rg_6536 * z_6548) * z_6548) * (3.0 - (2.0 * z_6548))) * self.f_clamp_2_0(((n_6541 * 2.4) - 0.5), 0, 1));;
                            q_6549 = m::min(1.0, (q_6549 + r2_6552));;
                        }
                    }
                    z_3_9502 = 0;;
                    'l3: while (z_3_9502 < 3) {
                        col_6553 = (vg(&T_6532.at(k_6544), z_3_9502) + ((vg(&T_6532.at((k_6544 + 1)), z_3_9502) - vg(&T_6532.at(k_6544), z_3_9502)) * t_6545));
                        col_6553 = (col_6553 + ((vg(&wc_6534, z_3_9502) - col_6553) * q_6549));;
                        { let t1 = (i_2_9489 + (z_3_9502 as f64)); let t2 = F_6551.getif(t1); let t3 = ((t2 as f64) + ((col_6553 - (F_6551.getif((i_2_9489 + (z_3_9502 as f64))) as f64)) * m::min(0.9, ((m_6542 + ((q_6549 * e_6543) * 0.3)) + ((r2_6552 * m::min(1.0, (e_6543 * 2.0))) * 0.4))))); F_6551.setf(t1, t3);  };
                        z_3_9502 = z_3_9502 + 1;
                    }
                }
                x_6537 = x_6537 + 1;
            }
            y_6538 = y_6538 + 1;
        }
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7041: i64 = 0;
        let mut y_2_7042: i64 = 0;
        let mut c_2_7043: [f64; 3] = <[f64; 3]>::u();
        x_2_7041 = i64f(m::floor(x_367));;
        y_2_7042 = y_368;;
        if (((((x_2_7041 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7041 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7042 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7042 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7043 = self.f_C_1(c_369);;
        i_371 = (((y_2_7042 * 128) + x_2_7041) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7043[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7043[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7043[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7043[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7043[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7043[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23_0(&self, x_380: f64, y_381: f64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_cometPx_957(&self, g_6759: &R<S8>, t_6760: f64, x_6761: f64, y_6762: f64, len_6763: i64, sp_6764: f64, c_6765: [f64; 3], c2_6766: [f64; 3], a_6767: f64) {
        let mut i_6768: i64 = 0;
        let mut j_6769: f64 = f64::NAN;
        let mut h_6770: f64 = f64::NAN;
        let mut q_6771: f64 = f64::NAN;
        let mut q_2_9599: f64 = f64::NAN;
        if (((a_6767 < 0.02) || (x_6761 < ((-len_6763) as f64))) || (x_6761 > ((128 + 8) as f64))) {
            return;
        }
        i_6768 = 1;;
        'l1: while (i_6768 < len_6763) {
            h_6770 = (1.0 + ((i_6768 as f64) * sp_6764));;
            j_6769 = (-h_6770);;
            'l2: while (j_6769 <= h_6770) {
                q_6771 = g_6759.nz_.r().get((i32i(i32i((i32f(((((j_6769 / h_6770) * 9.0) + 20.0) * 2.0)) & i32i(63))) << (8 & 31)) + (i32f((((i_6768 * 2) as f64) - (t_6760 * 26.0))) & i32i(255))));;
                q_2_9599 = (((1.0 - ((i_6768 as f64) / (len_6763 as f64))) * (1.0 - ((m::abs(j_6769) / (h_6770 + 1.0)) * 0.6))) * (if (q_6771 > 0.55) { 1.0 } else { (if (q_6771 > 0.4) { 0.7 } else { 0.42 }) }));;
                self.f_px_20_0((x_6761 + (i_6768 as f64)), ((y_6762 - ((i_6768 as f64) * 0.34)) + j_6769), (if (i_6768 < 9) { c2_6766 } else { c_6765 }), ((a_6767 * q_2_9599) * 0.9));
                j_6769 = j_6769 + 1.0;
            }
            i_6768 = i_6768 + 1;
        }
        self.f_rect_23_0((x_6761 - 1.0), (y_6762 - 1.0), 3, 3, c2_6766, a_6767);
        self.f_px_20_0((x_6761 - 2.0), y_6762, c2_6766, a_6767);
        self.f_px_20_0(x_6761, (y_6762 - 2.0), c2_6766, (a_6767 * 0.7));
        self.f_px_20_0(x_6761, (y_6762 + 2.0), c2_6766, (a_6767 * 0.7));
    }

    fn f_rect_23_1(&self, x_380: f64, y_381: f64, w_382: i64, h_383: f64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while ((j_386 as f64) < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_rect_23_2(&self, x_380: f64, y_381: f64, w_382: f64, h_383: f64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while ((j_386 as f64) < h_383) {
            i_387 = 0;
            'l2: while ((i_387 as f64) < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_rect_23_3(&self, x_380: f64, y_381: f64, w_382: f64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while ((i_387 as f64) < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_dirty_969(&self, sl_6812: [f64; 3], WH_6816: [f64; 3], sa_6810: [f64; 3], am_6814: [f64; 3], S_6786: &R<S4>) {
        let mut i_6922: i64 = 0;
        let mut x_6923: f64 = f64::NAN;
        let mut y_6924: f64 = f64::NAN;
        let mut j_6925: i64 = 0;
        let mut P_6926: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c1_6927: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6928: [f64; 3] = <[f64; 3]>::u();
        let mut e_6929: f64 = f64::NAN;
        P_6926 = Arr::<[f64; 3]>::of(vec![[60.0, 6.0, 2.0], [73.0, 10.0, 3.0], [88.0, 7.0, 2.0], [99.0, 13.0, 2.0], [116.0, 12.0, 2.0]]);
        c1_6927 = self.f_mix_4(sl_6812, WH_6816, 0.4);
        c2_6928 = self.f_mix_4(sa_6810, am_6814, 0.4);
        e_6929 = ((1.0 - S_6786.d[24].get()) * 80.0);
        i_6922 = 0;;
        'l1: while (i_6922 < 5) {
            x_6923 = ((P_6926.at(i_6922)[0] + e_6929) + (2.0 * m::sin(((S_6786.d[3].get() * 0.13) + (i_6922 as f64)))));;
            y_6924 = P_6926.at(i_6922)[1];;
            j_6925 = 1;;
            'l2: while (j_6925 < (22 - i_6922)) {
                self.f_rect_23_1((x_6923 + (j_6925 as f64)), ((y_6924 - ((j_6925 as f64) * 0.36)) - ((if (j_6925 > 8) { 1 } else { 0 }) as f64)), 1, (1.0 + ((P_6926.at(i_6922)[2] * (j_6925 as f64)) / 11.0)), c1_6927, ((1.0 - ((j_6925 as f64) / 23.0)) * 0.72));
                j_6925 = j_6925 + 1;
            }
            self.f_rect_23_2((x_6923 - 1.0), (y_6924 - 1.0), (P_6926.at(i_6922)[2] + 1.0), P_6926.at(i_6922)[2], c1_6927, f64::NAN);
            self.f_rect_23_3(x_6923, ((y_6924 + P_6926.at(i_6922)[2]) - 1.0), P_6926.at(i_6922)[2], 1, c2_6928, f64::NAN);
            self.f_px_20_0((x_6923 - 2.0), y_6924, c1_6927, f64::NAN);
            i_6922 = i_6922 + 1;
        }
    }

    fn f_smash_970(&self, u_6930: f64, g_6787: &R<S8>, flat_6817: f64, S_6786: &R<S4>, amb_6830: [f64; 3], N_6803: f64, lgt_6831: [f64; 3], vg_6834: [f64; 3], sS_6832: [f64; 3], sS2_6833: [f64; 3], sb_6811: [f64; 3], sl_6812: [f64; 3], D_6801: f64, U_6802: f64) {
        let mut i_6931: i64 = 0;
        let mut a_6932: f64 = f64::NAN;
        let mut r_6933: f64 = f64::NAN;
        let mut x_6934: f64 = f64::NAN;
        let mut y_6935: f64 = f64::NAN;
        let mut d_6936: f64 = f64::NAN;
        let mut q_7024: [f64; 3] = <[f64; 3]>::u();
        let mut i_3_9694: i64 = 0;
        let mut i_4_9695: i64 = 0;
        let mut a_3_9697: f64 = f64::NAN;
        let mut a_4_9698: f64 = f64::NAN;
        let mut r_3_9700: f64 = f64::NAN;
        let mut r_4_9701: f64 = f64::NAN;
        if (u_6930 < 0.7) {
            d_6936 = (2.0 + (u_6930 * 14.0));;
            i_6931 = 0;;
            'l1: while (i_6931 < 26) {
                a_6932 = (((i_6931 as f64) / 26.0) * 6.283185307179586);;
                r_6933 = (d_6936 * (0.6 + (0.5 * self.f_hsh_84_1(((i_6931 as f64) * 3.1)))));;
                self.f_px_20_0((76.0 + (r_6933 * m::cos(a_6932))), (15.0 + ((r_6933 * 0.7) * m::sin(a_6932))), [255.0, 248.0, 224.0], (1.0 - u_6930));
                self.f_px_20_0((76.0 + ((r_6933 * 0.6) * m::cos(a_6932))), (15.0 + ((r_6933 * 0.45) * m::sin(a_6932))), [255.0, 255.0, 255.0], (1.0 - u_6930));
                i_6931 = i_6931 + 1;
            }
        }
        self.f_rock_967(Sym(152), (S_6786.d[3].get() * 0.7), (74.0 - (u_6930 * 5.5)), (16.0 + (u_6930 * 1.2)), [240.0, 160.0, 96.0], 0.05, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        i_3_9694 = 0;;
        'l2: while (i_3_9694 < 9) {
            a_3_9697 = (((i_3_9694 as f64) * 2.4) + (1.6 * self.f_hsh_84_1(((i_3_9694 as f64) * 1.3))));;
            r_3_9700 = (1.0 + (u_6930 * (2.5 + (11.0 * self.f_hsh_84_1((((i_3_9694 as f64) * 3.7) + 0.4))))));;
            x_6934 = ((76.0 - (u_6930 * 2.2)) + ((r_3_9700 * m::cos(a_3_9697)) * 1.3));;
            y_6935 = (15.0 + ((r_3_9700 * m::sin(a_3_9697)) * 0.75));;
            self.f_rock_967((if ((i32i(i_3_9694) & i32i(1)) != 0) { Sym(153) } else { Sym(154) }), (((S_6786.d[3].get() * (0.8 + self.f_hsh_84_0(i_3_9694))) * ((if ((i32i(i_3_9694) & i32i(2)) != 0) { 1 } else { (-1) }) as f64)) + (i_3_9694 as f64)), x_6934, y_6935, (if ((i_3_9694 % 3) != 0) { [240.0, 160.0, 96.0] } else { [192.0, 160.0, 240.0] }), 0.05, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
            i_3_9694 = i_3_9694 + 1;
        }
        i_4_9695 = 0;;
        'l3: while (i_4_9695 < 26) {
            a_4_9698 = ((i_4_9695 as f64) * 2.4);;
            r_4_9701 = (1.0 + (u_6930 * (4.0 + (14.0 * self.f_hsh_84_1(((i_4_9695 as f64) * 1.7))))));;
            q_7024 = (if (m::sin(((S_6786.d[3].get() * 3.0) + ((i_4_9695 * 2) as f64))) > 0.0) { [255.0, 255.0, 255.0] } else { (if ((i32i(i_4_9695) & i32i(1)) != 0) { [255.0, 224.0, 160.0] } else { [200.0, 244.0, 255.0] }) });;
            self.f_px_20_0((76.0 + ((r_4_9701 * m::cos(a_4_9698)) * 1.3)), (15.0 + (r_4_9701 * m::sin(a_4_9698))), q_7024, 0.95);
            i_4_9695 = i_4_9695 + 1;
        }
    }

    fn f_tailPx_939(&self, g_6593: &R<S8>, t_6594: f64, x_6595: f64, y_6596: f64, r_6597: f64, v_6598: f64, c_6599: [f64; 3]) {
        let mut i_6600: i64 = 0;
        let mut j_6601: f64 = f64::NAN;
        let mut n_6602: f64 = f64::NAN;
        let mut s_6603: f64 = f64::NAN;
        let mut yy_6604: f64 = f64::NAN;
        if (v_6598 < 0.03) {
            return;
        }
        j_6601 = (-r_6597);;
        'l1: while (j_6601 <= r_6597) {
            n_6602 = ((16.0 + (14.0 * g_6593.nz_.r().get((i32i(i32i((i32f(((j_6601 * 5.0) + 40.0)) & i32i(63))) << (8 & 31)) + (i32f((t_6594 * 14.0)) & i32i(255)))))) * v_6598);;
            s_6603 = m::sqrt(m::max(0.0, ((r_6597 * r_6597) - (j_6601 * j_6601))));;
            i_6600 = 0;;
            'l2: while ((i_6600 as f64) < n_6602) {
                'c2: {
                    if (g_6593.nz_.r().get((i32i(i32i((i32f(((j_6601 * 6.0) + 90.0)) & i32i(63))) << (8 & 31)) + (i32f((((i_6600 * 4) as f64) - (t_6594 * 60.0))) & i32i(255)))) < (0.36 + ((0.4 * (i_6600 as f64)) / n_6602))) {
                        break 'c2;
                    }
                    yy_6604 = ((y_6596 + (j_6601 * (1.0 + ((i_6600 as f64) * 0.012)))) - ((i_6600 as f64) * 0.12));;
                    self.f_px_20_0((((x_6595 + s_6603) + (i_6600 as f64)) - 1.0), yy_6604, c_6599, (((1.0 - ((i_6600 as f64) / n_6602)) * 0.75) * v_6598));
                }
                i_6600 = i_6600 + 1;
            }
            j_6601 = j_6601 + 1.0;
        }
    }

    fn f_ghost_971(&self, x_6937: f64, f_6938: f64, g_6787: &R<S8>, flat_6817: f64, S_6786: &R<S4>, amb_6830: [f64; 3], N_6803: f64, lgt_6831: [f64; 3], vg_6834: [f64; 3], sS_6832: [f64; 3], sS2_6833: [f64; 3], sb_6811: [f64; 3], sl_6812: [f64; 3], D_6801: f64, U_6802: f64) {
        let mut c_6939: [f64; 3] = <[f64; 3]>::u();
        self.f_rock_967(Sym(157), (self.f_clamp_2_0(((150.0 - x_6937) / 200.0), 0, 1) * 0.4), x_6937, (14.0 - ((1.0 - f_6938) * 50.0)), <[f64; 3]>::u(), 0.24, 0.95, 1.0, 0.1, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        c_6939 = self.f_k3_961([255.0, 240.0, 176.0], [255.0, 232.0, 160.0], [255.0, 236.0, 176.0], D_6801, U_6802, N_6803);
        (Arr::<[f64; 2]>::of(vec![[3.0, 15.0], [8.0, 17.0], [11.0, 14.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6940: [f64; 2] = b0_;         self.f_px_20_0((x_6937 + q_6940[0]), ((q_6940[1] + ((150.0 - x_6937) / 50.0)) - ((1.0 - f_6938) * 50.0)), c_6939, f_6938);
        self.f_px_20_0(((x_6937 + q_6940[0]) + 1.0), ((q_6940[1] + ((150.0 - x_6937) / 50.0)) - ((1.0 - f_6938) * 50.0)), c_6939, (f_6938 * 0.6));
 });
    }

    fn f_hazePx_931(&self, g_6432: &R<S8>, x0_6433: i64, x1_6434: i64, y0_6435: i64, y1_6436: i64, a_6437: f64, off_6438: f64, c_6439: [f64; 3], sd_6440: i64, lo_6441: f64) {
        let mut x_6442: i64 = 0;
        let mut y_6443: i64 = 0;
        let mut i_6444: i64 = 0;
        let mut q_6445: f64 = f64::NAN;
        let mut F_6446: Ta<u8> = <Ta<u8>>::u();
        let mut T_6447: Ta<f32> = <Ta<f32>>::u();
        let mut o_6448: i64 = 0;
        let mut f_6449: f64 = f64::NAN;
        let mut j_6450: i64 = 0;
        let mut e_6451: f64 = f64::NAN;
        let mut q_2_9446: f64 = f64::NAN;
        if (a_6437 < 0.02) {
            return;
        }
        F_6446 = self.g_fb_5.clone();
        T_6447 = g_6432.lt_.get();
        o_6448 = (i32f(off_6438) | i32i(0));
        f_6449 = (off_6438 - (o_6448 as f64));
        y_6443 = y0_6435;;
        'l1: while (y_6443 < y1_6436) {
            j_6450 = i32i(i32i((i32i(((y_6443 * 2) + sd_6440)) & i32i(63))) << (8 & 31));;
            e_6451 = m::min(1.0, ((((y_6443 - y0_6435) + 1) as f64) / 8.0));;
            x_6442 = x0_6433;;
            'l2: while (x_6442 < x1_6434) {
                q_6445 = ((T_6447.get((j_6450 + (i32i((x_6442 + o_6448)) & i32i(255)))) * (1.0 - f_6449)) + (T_6447.get((j_6450 + (i32i(((x_6442 + o_6448) + 1)) & i32i(255)))) * f_6449));;
                q_2_9446 = (((if (q_6445 > 0.62) { 1.0 } else { (if (q_6445 > 0.5) { 0.82 } else { (if (q_6445 > 0.38) { 0.62 } else { lo_6441 }) }) }) * a_6437) * e_6451);;
                i_6444 = (((y_6443 * 128) + x_6442) * 3);;
                { let t0 = i_6444; let t1 = F_6446.geti(t0); let t2 = ((t1 as f64) + ((c_6439[0] - (F_6446.geti(i_6444) as f64)) * q_2_9446)); F_6446.set(t0, t2);  };
                { let t3 = (i_6444 + 1); let t4 = F_6446.geti(t3); let t5 = ((t4 as f64) + ((c_6439[1] - (F_6446.geti((i_6444 + 1)) as f64)) * q_2_9446)); F_6446.set(t3, t5);  };
                { let t6 = (i_6444 + 2); let t7 = F_6446.geti(t6); let t8 = ((t7 as f64) + ((c_6439[2] - (F_6446.geti((i_6444 + 2)) as f64)) * q_2_9446)); F_6446.set(t6, t8);  };
                x_6442 = x_6442 + 1;
            }
            y_6443 = y_6443 + 1;
        }
    }

    fn f_tick_941(&self, P_6606: &R<S18>, i_6607: i64, rate_6608: f64, dt_6609: f64, want_6610: bool, first_6611: bool) -> i64 {
        if first_6611 {
            { let t0 = P_6606.q_.get(); let t1 = i_6607; let t2 = self.f_hsh_84_1((((i_6607 as f64) * 7.13) + 0.3)); t0.set(t1, t2); };
            { let t3 = P_6606.j_.get(); let t4 = i_6607; let t5 = i64f(m::floor((self.f_hsh_84_1(((i_6607 as f64) * 3.3)) * 900.0))); t3.seti(t4, t5); };
            P_6606.on_.r().seti(i_6607, (if want_6610 { 1 } else { 0 }));;
        }
        { let t6 = P_6606.q_.get(); let t7 = i_6607; let t8 = t6.get(t7); let t9 = (t8 + (rate_6608 * dt_6609)); t6.set(t7, t9);  };
        if (P_6606.q_.r().get(i_6607) >= 1.0) {
            { let t10 = P_6606.q_.get(); let t11 = i_6607; let t12 = t10.get(t11); let t13 = (t12 - (i64f(m::floor(P_6606.q_.r().get(i_6607))) as f64)); t10.set(t11, t13);  };
            P_6606.j_.r().set(i_6607, ((P_6606.j_.r().get(i_6607) + 1.0) % 997.0));;
            P_6606.on_.r().seti(i_6607, (if want_6610 { 1 } else { 0 }));;
        }
        return P_6606.on_.r().geti(i_6607);
    }

    fn f_land_942(&self, g_6612: &R<S8>, x_6613: f64, h_6614: f64) -> f64 {
        let mut x_2_9525: i64 = 0;
        x_2_9525 = self.f_clamp_2_1(i64f(m::round(x_6613)), 0, 127);;
        return (if (x_2_9525 < 44) { 70.0 } else { (m::max(g_6612.top_.r().get(x_2_9525), 0.0) + (if (h_6614 < 0.35) { (h_6614 * 6.0) } else { (h_6614 * (60.0 - g_6612.top_.r().get(x_2_9525))) })) });
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: [f64; 3], a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7041: i64 = 0;
        let mut y_2_7042: i64 = 0;
        let mut c_2_7043: [f64; 3] = <[f64; 3]>::u();
        x_2_7041 = i64f(m::floor(x_367));;
        y_2_7042 = i64f(m::floor(y_368));;
        if (((((x_2_7041 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7041 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7042 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7042 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7043 = self.f_C_1(c_369);;
        i_371 = (((y_2_7042 * 128) + x_2_7041) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7043[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7043[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7043[2]);;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7043[0] - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7043[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7043[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_gritPx_943(&self, S_6615: &R<S4>, dt_6616: f64, amt_6617: f64, kind_6618: i64, c_6619: [f64; 3], c2_6620: [f64; 3], first_6621: bool, front_6622: bool) {
        let mut P_6623: R<S18> = <R<S18>>::u();
        let mut i_6624: i64 = 0;
        let mut x_6625: f64 = f64::NAN;
        let mut y_6626: f64 = f64::NAN;
        let mut y1_6627: f64 = f64::NAN;
        let mut q_6628: f64 = f64::NAN;
        let mut x0_6629: f64 = f64::NAN;
        let mut g_6630: R<S8> = <R<S8>>::u();
        let mut n_6631: f64 = f64::NAN;
        let mut h_6632: f64 = f64::NAN;
        let mut l_6633: i64 = 0;
        let mut xx_6634: f64 = f64::NAN;
        let mut k_6635: f64 = f64::NAN;
        let mut xs_6636: f64 = f64::NAN;
        let mut ys_6637: f64 = f64::NAN;
        let mut j_6638: i64 = 0;
        let mut q_2_9529: f64 = f64::NAN;
        let mut y_2_9535: f64 = f64::NAN;
        P_6623 = (if (kind_6618 != 0) { S_6615.pd_.get() } else { S_6615.pr_.get() });
        g_6630 = S_6615.g_.get();
        n_6631 = P_6623.n_.get();
        i_6624 = 0;;
        'l1: while ((i_6624 as f64) < n_6631) {
            'c1: {
                if front_6622 {
                    if !(P_6623.on_.r().geti(i_6624) != 0) {
                        break 'c1;
                    }
                } else {
                    if !(self.f_tick_941(&P_6623, i_6624, ((if (kind_6618 != 0) { 1.05 } else { 0.5 }) * (0.85 + (0.3 * self.f_hsh_84_0(i_6624)))), dt_6616, ((i_6624 as f64) < (amt_6617 * n_6631)), first_6621) != 0) {
                        break 'c1;
                    }
                }
                h_6632 = self.f_hsh_84_1((((i_6624 as f64) * 3.1) + (P_6623.j_.r().get(i_6624) * 0.77)));;
                if ((h_6632 > 0.35) != front_6622) {
                    break 'c1;
                }
                x0_6629 = (if (kind_6618 != 0) { (48.0 + (78.0 * self.f_hsh_84_1((((i_6624 as f64) * 1.9) + (P_6623.j_.r().get(i_6624) * 1.31))))) } else { (46.0 + (78.0 * self.f_hsh_84_1((((i_6624 as f64) * 1.9) + (P_6623.j_.r().get(i_6624) * 1.31))))) });;
                y1_6627 = m::min(62.0, self.f_land_942(&g_6630, x0_6629, h_6632));;
                q_6628 = P_6623.q_.r().get(i_6624);;
                k_6635 = 0.8;;
                x_6625 = x0_6629;;
                xs_6636 = (if (kind_6618 != 0) { (if (x0_6629 < 98.0) { (58.0 + ((x0_6629 - 48.0) * 0.78)) } else { (100.0 + ((x0_6629 - 98.0) * 0.95)) }) } else { (66.0 + ((x0_6629 - 46.0) * 0.5)) });
                ys_6637 = (5.0 + (8.0 * self.f_hsh_84_1((((i_6624 as f64) * 4.7) + P_6623.j_.r().get(i_6624)))));
                if (q_6628 < k_6635) {
                    x_6625 = (xs_6636 + ((x0_6629 - xs_6636) * m::min(1.0, ((q_6628 / k_6635) * 1.25))));;
                }
                if (q_6628 < k_6635) {
                    y_6626 = (ys_6637 + (((y1_6627 - ys_6637) * (q_6628 / k_6635)) * (0.6 + ((0.4 * q_6628) / k_6635))));;
                    l_6633 = (if (kind_6618 != 0) { 5 } else { 3 });;
                    j_6638 = 0;
                    'l2: while (j_6638 < l_6633) {
                        if ((y_6626 - (j_6638 as f64)) > (ys_6637 - 1.0)) {
                            self.f_px_20_0((x_6625 + (if (kind_6618 != 0) { 0.0 } else { ((j_6638 as f64) * 0.3) })), (y_6626 - (j_6638 as f64)), (if (j_6638 != 0) { c_6619 } else { c2_6620 }), (if (kind_6618 != 0) { (0.92 - ((j_6638 as f64) * 0.12)) } else { (1.0 - ((j_6638 as f64) * 0.3)) }));
                        }
                        j_6638 = j_6638 + 1;
                    }
                } else {
                    q_2_9529 = ((q_6628 - k_6635) / (1.0 - k_6635));;
                    xx_6634 = (3.0 * q_2_9529);;
                    y_2_9535 = (y1_6627 - (((5.0 * q_2_9529) * (1.0 - q_2_9529)) * 2.0));;
                    self.f_px_20_3((x_6625 - xx_6634), y_2_9535, c2_6620, 1);
                    if (kind_6618 != 0) {
                        self.f_px_20_3(((x_6625 + xx_6634) + 1.0), (y_2_9535 + 0.5), c_6619, 1);
                    }
                }
            }
            i_6624 = i_6624 + 1;
        }
    }

    fn f_hailPx_944(&self, S_6639: &R<S4>, dt_6640: f64, amt_6641: f64, c_6642: [f64; 3], c2_6643: [f64; 3], first_6644: bool) {
        let mut P_6645: R<S18> = <R<S18>>::u();
        let mut i_6646: i64 = 0;
        let mut q_6647: f64 = f64::NAN;
        let mut x_6648: f64 = f64::NAN;
        let mut y_6649: f64 = f64::NAN;
        let mut y1_6650: f64 = f64::NAN;
        let mut h_6651: f64 = f64::NAN;
        let mut b_6652: f64 = f64::NAN;
        let mut g_6653: R<S8> = <R<S8>>::u();
        let mut s_6654: i64 = 0;
        let mut vx_6655: f64 = f64::NAN;
        let mut b_2_9547: f64 = f64::NAN;
        P_6645 = S_6639.ph_.get();
        g_6653 = S_6639.g_.get();
        i_6646 = 0;;
        'l1: while ((i_6646 as f64) < P_6645.n_.get()) {
            'c1: {
                if !(self.f_tick_941(&P_6645, i_6646, (0.22 + (0.08 * self.f_hsh_84_0(i_6646))), dt_6640, ((i_6646 as f64) < (amt_6641 * P_6645.n_.get())), first_6644) != 0) {
                    break 'c1;
                }
                h_6651 = self.f_hsh_84_1((((i_6646 as f64) * 3.1) + (P_6645.j_.r().get(i_6646) * 0.77)));;
                s_6654 = (if ((i_6646 % 3) != 0) { 2 } else { 1 });;
                vx_6655 = (-6.0 + (12.0 * self.f_hsh_84_1((((i_6646 * 5) as f64) + P_6645.j_.r().get(i_6646)))));;
                x_6648 = (52.0 + (70.0 * self.f_hsh_84_1((((i_6646 as f64) * 1.9) + (P_6645.j_.r().get(i_6646) * 1.31)))));;
                y1_6650 = m::min(61.0, self.f_land_942(&g_6653, x_6648, h_6651));;
                q_6647 = (P_6645.q_.r().get(i_6646) * 4.2);;
                if (q_6647 < 1.0) {
                    y_6649 = (8.0 + (((y1_6650 - 8.0) * q_6647) * (0.5 + (0.5 * q_6647))));;
                } else {
                    if (q_6647 < 2.5) {
                        b_6652 = ((q_6647 - 1.0) / 1.5);;
                        y_6649 = (y1_6650 - (((((15 * 4) as f64) * b_6652) * (1.0 - b_6652)) * 0.8));;
                        x_6648 = (x_6648 + (vx_6655 * b_6652));;
                    } else {
                        if (q_6647 < 3.5) {
                            b_2_9547 = (q_6647 - 2.5);;
                            y_6649 = (y1_6650 - ((((5 * 4) as f64) * b_2_9547) * (1.0 - b_2_9547)));;
                            x_6648 = (x_6648 + (vx_6655 * (1.0 + (b_2_9547 * 0.4))));;
                        } else {
                            y_6649 = y1_6650;;
                            x_6648 = (x_6648 + (vx_6655 * 1.4));;
                        }
                    }
                }
                self.f_rect_23_0(x_6648, ((y_6649 - (s_6654 as f64)) + 1.0), s_6654, s_6654, c_6642, f64::NAN);
                if (s_6654 > 1) {
                    self.f_px_20_0((x_6648 + 1.0), y_6649, c2_6643, f64::NAN);
                }
            }
            i_6646 = i_6646 + 1;
        }
    }

    fn f_flakePx_945(&self, S_6656: &R<S4>, dt_6657: f64, amt_6658: f64, kind_6659: i64, c_6660: [f64; 3], c2_6661: [f64; 3], first_6662: bool, front_6663: bool) {
        let mut P_6664: R<S18> = <R<S18>>::u();
        let mut i_6665: i64 = 0;
        let mut q_6666: f64 = f64::NAN;
        let mut x_6667: f64 = f64::NAN;
        let mut y_6668: f64 = f64::NAN;
        let mut z_6669: i64 = 0;
        let mut a_6670: f64 = f64::NAN;
        P_6664 = (if (kind_6659 != 0) { S_6656.pl_.get() } else { S_6656.ps_.get() });
        i_6665 = 0;;
        'l1: while ((i_6665 as f64) < P_6664.n_.get()) {
            'c1: {
                if front_6663 {
                    if !(P_6664.on_.r().geti(i_6665) != 0) {
                        break 'c1;
                    }
                } else {
                    if !(self.f_tick_941(&P_6664, i_6665, ((if (kind_6659 != 0) { 0.24 } else { 0.085 }) * (0.8 + ((0.5 * ((i_6665 % 3) as f64)) / 2.0))), dt_6657, ((i_6665 as f64) < (amt_6658 * P_6664.n_.get())), first_6662) != 0) {
                        break 'c1;
                    }
                }
                z_6669 = (i_6665 % 3);;
                if ((z_6669 > 0) != front_6663) {
                    break 'c1;
                }
                q_6666 = P_6664.q_.r().get(i_6665);;
                x_6667 = ((((150.0 * self.f_hsh_84_1((((i_6665 as f64) * 1.9) + (P_6664.j_.r().get(i_6665) * 1.31)))) - 6.0) - (q_6666 * ((if (kind_6659 != 0) { 14 } else { 22 }) as f64))) + (2.0 * m::sin(((S_6656.d[3].get() * 0.6) + (i_6665 as f64)))));;
                y_6668 = (-3.0 + (q_6666 * 70.0));;
                a_6670 = (if ((x_6667 < 62.0) && (y_6668 < 18.0)) { 0.5 } else { 0.95 });;
                if (kind_6659 != 0) {
                    if ((i32i(i_6665) & i32i(1)) != 0) {
                        self.f_px_20_0(x_6667, y_6668, c2_6661, a_6670);
                        self.f_px_20_0((x_6667 + 0.4), (y_6668 - 1.0), c_6660, (a_6670 * 0.7));
                        self.f_px_20_0((x_6667 + 0.8), (y_6668 - 2.0), c_6660, (a_6670 * 0.4));
                    } else {
                        self.f_rect_23_0(x_6667, y_6668, (1 + (if (z_6669 > 1) { 1 } else { 0 })), 1, c_6660, a_6670);
                    }
                } else {
                    self.f_rect_23_0(x_6667, y_6668, (if (z_6669 > 1) { 2 } else { 1 }), (if (z_6669 > 1) { 2 } else { 1 }), c_6660, a_6670);
                }
            }
            i_6665 = i_6665 + 1;
        }
    }

    fn f_tn_973(&self, h_6941: [f64; 3], f_6942: f64, amb_6830: [f64; 3], lgt_6831: [f64; 3], flat_6817: f64, fl_6829: f64) -> [f64; 3] {
        let mut r_6943: [f64; 3] = <[f64; 3]>::u();
        let mut i_6944: i64 = 0;
        let mut s_6945: f64 = f64::NAN;
        let mut l_6946: f64 = f64::NAN;
        let mut h_2_9705: [f64; 3] = <[f64; 3]>::u();
        h_2_9705 = self.f_C_1(h_6941);;
        r_6943 = [0.0, 0.0, 0.0];
        i_6944 = 0;;
        'l1: while (i_6944 < 3) {
            s_6945 = ((vg(&amb_6830, i_6944) * (0.35 + ((0.65 * vg(&h_2_9705, i_6944)) / 255.0))) * 0.86);;
            l_6946 = ((vg(&lgt_6831, i_6944) * vg(&h_2_9705, i_6944)) / 250.0);;
            r_6943[i_6944 as usize] = m::min(255.0, ((s_6945 + ((l_6946 - s_6945) * ((f_6942 * (1.0 - (flat_6817 * 0.5))) + (0.2 * flat_6817)))) + (50.0 * fl_6829)));;
            i_6944 = i_6944 + 1;
        }
        return r_6943;
    }

    fn f_px_20_4(&self, x_367: i64, y_368: f64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7041: i64 = 0;
        let mut y_2_7042: i64 = 0;
        let mut c_2_7043: [f64; 3] = <[f64; 3]>::u();
        x_2_7041 = x_367;;
        y_2_7042 = i64f(m::floor(y_368));;
        if (((((x_2_7041 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7041 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7042 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7042 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7043 = self.f_C_1(c_369);;
        i_371 = (((y_2_7042 * 128) + x_2_7041) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7043[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7043[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7043[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7043[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7043[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7043[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_plasmaPx_938(&self, g_6579: &R<S8>, t_6580: f64, v_6581: f64, c_6582: [f64; 3], c2_6583: [f64; 3], dark_6584: f64) {
        let mut x_6585: i64 = 0;
        let mut y_6586: i64 = 0;
        let mut h_6587: f64 = f64::NAN;
        let mut b_6588: f64 = f64::NAN;
        let mut a_6589: f64 = f64::NAN;
        let mut k_6590: f64 = f64::NAN;
        let mut N_6591: Ta<f32> = <Ta<f32>>::u();
        let mut q_6592: f64 = f64::NAN;
        if (v_6581 < 0.02) {
            return;
        }
        N_6591 = g_6579.st_.get();
        x_6585 = 44;;
        'l1: while (x_6585 < 128) {
            b_6588 = ((if (x_6585 < 66) { (34.0 - (((66 - x_6585) as f64) * 0.1)) } else { g_6579.top_.r().get(x_6585) }) - 2.0);;
            q_6592 = N_6591.get((i32i(i32i(12) << (8 & 31)) + (i32f(((x_6585 as f64) + (t_6580 * 5.0))) & i32i(255))));;
            h_6587 = ((7.0 + (12.0 * q_6592)) + (3.0 * m::sin((((x_6585 as f64) * 0.21) - (t_6580 * 1.3)))));;
            a_6589 = (((0.35 + (0.65 * N_6591.get((i32i(i32i(40) << (8 & 31)) + (i32f((((x_6585 * 3) as f64) - (t_6580 * 9.0))) & i32i(255)))))) * v_6581) * self.f_smooth01_150_4(x_6585, 44, 62));;
            y_6586 = 0;;
            'l2: while ((y_6586 as f64) < h_6587) {
                k_6590 = (1.0 - ((y_6586 as f64) / h_6587));;
                self.f_px_20_4(x_6585, ((b_6588 - (y_6586 as f64)) - (1.5 * m::sin((((x_6585 as f64) * 0.12) + (t_6580 * 0.5))))), (if ((y_6586 as f64) > (h_6587 * 0.55)) { c2_6583 } else { c_6582 }), ((a_6589 * (if (k_6590 > 0.6) { 0.8 } else { (if (k_6590 > 0.3) { 0.55 } else { 0.28 }) })) * dark_6584));
                y_6586 = y_6586 + 1;
            }
            x_6585 = x_6585 + 1;
        }
    }

    fn f_rect_23_4(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + i_387), (y_381 + j_386), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_bargePx_953(&self, S_6726: &R<S4>, g_6727: &R<S8>, K_6728: &R<S10>, x_6729: f64, y_6730: f64, sw_6731: f64) {
        let mut i_6732: i64 = 0;
        let mut u_6733: f64 = f64::NAN;
        let mut bx_6734: i64 = 0;
        let mut by_6735: i64 = 0;
        let mut n_6736: i64 = 0;
        let mut ax_6737: i64 = 0;
        let mut ay_6738: f64 = f64::NAN;
        bx_6734 = i64f(m::round(x_6729));
        by_6735 = i64f(m::round(y_6730));
        n_6736 = 14;
        ax_6737 = 113;
        ay_6738 = (g_6727.top_.r().get(113) + 0.5);
        i_6732 = 0;;
        'l1: while (i_6732 <= n_6736) {
            u_6733 = ((i_6732 as f64) / (n_6736 as f64));;
            self.f_px_20_0((((bx_6734 as f64) + (((ax_6737 - bx_6734) as f64) * u_6733)) + ((m::sin((u_6733 * 3.141592653589793)) * sw_6731) * 2.0)), (((by_6735 + 4) as f64) + (((ay_6738 - (by_6735 as f64)) - 4.0) * u_6733)), (if ((i32i(i_6732) & i32i(1)) != 0) { K_6728.d[2].get() } else { K_6728.d[6].get() }), f64::NAN);
            i_6732 = i_6732 + 1;
        }
        self.f_rect_23_4((bx_6734 - 8), by_6735, 17, 1, K_6728.d[7].get(), f64::NAN);
        self.f_rect_23_4((bx_6734 - 8), (by_6735 + 1), 17, 2, K_6728.d[1].get(), f64::NAN);
        self.f_rect_23_4((bx_6734 - 7), (by_6735 + 3), 15, 1, K_6728.d[3].get(), f64::NAN);
        self.f_rect_23_4((bx_6734 - 8), (by_6735 + 1), 2, 2, K_6728.d[8].get(), f64::NAN);
        self.f_rect_23_4((bx_6734 + 6), (by_6735 + 1), 3, 2, K_6728.d[5].get(), f64::NAN);
        self.f_px_20_1((bx_6734 - 3), (by_6735 + 2), K_6728.d[6].get(), f64::NAN);
        self.f_px_20_1((bx_6734 + 1), (by_6735 + 2), K_6728.d[6].get(), f64::NAN);
        self.f_px_20_1((bx_6734 + 4), (by_6735 + 2), K_6728.d[6].get(), f64::NAN);
        (Arr::<[f64; 2]>::of(vec![[-6.0, 1.0], [-5.0, 2.0], [-4.0, 2.0], [-3.0, 3.0], [-2.0, 2.0], [0.0, 1.0], [1.0, 2.0], [2.0, 3.0], [3.0, 2.0], [4.0, 1.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6739: [f64; 2] = b0_; let mut i_6740: i64 = b1_;         let mut j_6741: i64 = 0;
        j_6741 = 1;
        'l2: while ((j_6741 as f64) <= q_6739[1]) {
            self.f_px_20_2(((bx_6734 as f64) + q_6739[0]), (by_6735 - j_6741), (if ((i_6740 % 3) == 1) { K_6728.d[19].get() } else { (if ((i_6740 % 3) != 0) { K_6728.d[18].get() } else { K_6728.d[20].get() }) }), f64::NAN);
            j_6741 = j_6741 + 1;
        }
 });
        self.f_rect_23_4((bx_6734 + 6), (by_6735 - 2), 2, 2, K_6728.d[1].get(), f64::NAN);
        self.f_px_20_1((bx_6734 - 9), (by_6735 + 1), (if ((S_6726.d[3].get() % 2.0) < 1.0) { [255.0, 80.0, 72.0] } else { K_6728.d[9].get() }), f64::NAN);
        self.f_px_20_1((bx_6734 + 9), (by_6735 + 1), (if (((S_6726.d[3].get() + 1.0) % 2.0) < 1.0) { [80.0, 255.0, 156.0] } else { K_6728.d[6].get() }), f64::NAN);
    }

    fn f_giantPx_933(&self, g_6478: &R<S8>, S_6479: &R<S4>, c_6480: &R<S9>) {
        let mut n_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut p_6483: i64 = 0;
        let mut x_6484: i64 = 0;
        let mut y_6485: i64 = 0;
        let mut l_6486: f64 = f64::NAN;
        let mut q_6487: f64 = f64::NAN;
        let mut k_6488: i64 = 0;
        let mut r_6489: f64 = f64::NAN;
        let mut v_6490: f64 = f64::NAN;
        let mut b_6491: i64 = 0;
        let mut F_6492: Ta<u8> = <Ta<u8>>::u();
        let mut D_6493: f64 = f64::NAN;
        let mut U_6494: f64 = f64::NAN;
        let mut N_6495: f64 = f64::NAN;
        let mut A_6496: Arr<f64> = <Arr<f64>>::u();
        let mut M_6497: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6498: f64 = f64::NAN;
        let mut sl_6499: f64 = f64::NAN;
        let mut hl_6500: f64 = f64::NAN;
        let mut gr_6501: f64 = f64::NAN;
        let mut sh_6502: f64 = f64::NAN;
        let mut dx_6503: f64 = f64::NAN;
        let mut dy_6504: f64 = f64::NAN;
        let mut B_6505: Ta<f64> = <Ta<f64>>::u();
        let mut la_6506: f64 = f64::NAN;
        let mut LC_6507: [f64; 3] = <[f64; 3]>::u();
        let mut W0_6508: [f64; 3] = <[f64; 3]>::u();
        let mut W1_6509: [f64; 3] = <[f64; 3]>::u();
        let mut G0_6510: [f64; 3] = <[f64; 3]>::u();
        let mut G1_6511: [f64; 3] = <[f64; 3]>::u();
        let mut S0_6512: [f64; 3] = <[f64; 3]>::u();
        let mut S1_6513: [f64; 3] = <[f64; 3]>::u();
        let mut so_6514: f64 = f64::NAN;
        let mut up_6515: f64 = f64::NAN;
        let mut fl_6516: f64 = f64::NAN;
        let mut a_6517: f64 = f64::NAN;
        let mut l_2_9462: f64 = f64::NAN;
        let mut l_3_9463: f64 = f64::NAN;
        let mut q_3_9466: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_9467: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_9468: [f64; 3] = <[f64; 3]>::u();
        let mut q_6_9469: [f64; 3] = <[f64; 3]>::u();
        let mut q_7_9470: f64 = f64::NAN;
        let mut q_8_9471: i64 = 0;
        let mut r_2_9472: f64 = f64::NAN;
        let mut r_4_9474: f64 = f64::NAN;
        let mut r_5_9475: f64 = f64::NAN;
        let mut r_6_9476: f64 = f64::NAN;
        let mut v_3_9478: f64 = f64::NAN;
        let mut v_4_9479: f64 = f64::NAN;
        let mut b_3_9481: f64 = f64::NAN;
        n_6481 = g_6478.n_.get();
        F_6492 = self.g_fb_5.clone();
        D_6493 = c_6480.D_.get();
        U_6494 = c_6480.U_.get();
        N_6495 = c_6480.N_.get();
        A_6496 = c_6480.A_.get();
        M_6497 = c_6480.M_.get();
        sn_6498 = c_6480.snow_.get();
        sl_6499 = c_6480.slu_.get();
        hl_6500 = c_6480.hail_.get();
        gr_6501 = c_6480.gr_.get();
        sh_6502 = c_6480.sh_.get();
        dx_6503 = c_6480.sx_.get();
        dy_6504 = c_6480.sy_.get();
        B_6505 = S_6479.bx_.get();
        la_6506 = c_6480.la_.get();
        LC_6507 = c_6480.lc_.get();
        W0_6508 = c_6480.w0_.get();
        W1_6509 = c_6480.w1_.get();
        G0_6510 = c_6480.g0_.get();
        G1_6511 = c_6480.g1_.get();
        S0_6512 = c_6480.s0_.get();
        S1_6513 = c_6480.s1_.get();
        fl_6516 = c_6480.flat_.get();
        i_6482 = 0;;
        'l1: while ((i_6482 as f64) < n_6481) {
            p_6483 = g_6478.i_.r().geti(i_6482);;
            x_6484 = (i32i(p_6483) & i32i(127));;
            y_6485 = (i32i(p_6483) >> (7 & 31));;
            k_6488 = g_6478.k_.r().geti(i_6482);;
            l_6486 = (((g_6478.d_.r().get(i_6482) * D_6493) + (g_6478.u_.r().get(i_6482) * U_6494)) + (g_6478.m_.r().get(i_6482) * N_6495));;
            if (k_6488 != 0) {
                q_6487 = g_6478.dep_.r().get(i_6482);;
                r_6489 = ((((x_6484 - 90) as f64) + (dx_6503 * q_6487)) / 33.0);;
                v_6490 = ((((y_6485 - 46) as f64) + (dy_6504 * q_6487)) / 13.0);;
                r_2_9472 = ((r_6489 * r_6489) + (v_6490 * v_6490));;
                if (r_2_9472 > 1.0) {
                    l_6486 = (l_6486 * (if (r_2_9472 > 1.06) { 0.12 } else { 0.5 }));;
                }
            }
            if (sh_6502 > 0.01) {
                b_6491 = 0;;
                'l2: while (b_6491 < 3) {
                    r_4_9474 = (((x_6484 as f64) - B_6505.get(b_6491)) / 15.0);;
                    v_3_9478 = (((y_6485 - 45) as f64) / 26.0);;
                    r_5_9475 = ((r_4_9474 * r_4_9474) + (v_3_9478 * v_3_9478));;
                    if (r_5_9475 < 1.0) {
                        l_6486 = (l_6486 * (1.0 - (sh_6502 * (if (r_5_9475 < 0.85) { 0.85 } else { 0.45 }))));;
                    }
                    b_6491 = b_6491 + 1;
                }
            }
            l_2_9462 = ((l_6486 * (1.0 - fl_6516)) + ((0.4 + (0.2 * g_6478.up_.r().get(i_6482))) * fl_6516));;
            l_3_9463 = (if (l_2_9462 < 0.05) { 0.02 } else { (if (l_2_9462 < 0.2) { 0.16 } else { (if (l_2_9462 < 0.36) { 0.33 } else { (if (l_2_9462 < 0.52) { 0.5 } else { (if (l_2_9462 < 0.68) { 0.68 } else { (if (l_2_9462 < 0.84) { 0.86 } else { 1.0 }) }) }) }) }) });;
            a_6517 = g_6478.al_.r().get(i_6482);;
            r_6_9476 = ((A_6496.get(0) + (M_6497.get(0) * l_3_9463)) * a_6517);;
            v_4_9479 = ((A_6496.get(1) + (M_6497.get(1) * l_3_9463)) * a_6517);;
            b_3_9481 = ((A_6496.get(2) + (M_6497.get(2) * l_3_9463)) * a_6517);;
            up_6515 = g_6478.up_.r().get(i_6482);;
            so_6514 = g_6478.so_.r().get(i_6482);;
            if (((gr_6501 > 0.02) && (k_6488 == 3)) && (so_6514 < ((gr_6501 * 1.25) - 0.15))) {
                q_3_9466 = (if (so_6514 < ((gr_6501 * 0.7) - 0.15)) { G0_6510 } else { G1_6511 });;
                r_6_9476 = q_3_9466[0];;
                v_4_9479 = q_3_9466[1];;
                b_3_9481 = q_3_9466[2];;
            }
            if (((sl_6499 > 0.02) && (up_6515 > 0.35)) && (so_6514 < (sl_6499 * 0.72))) {
                q_4_9467 = (if (so_6514 < (sl_6499 * 0.5)) { S0_6512 } else { S1_6513 });;
                r_6_9476 = q_4_9467[0];;
                v_4_9479 = q_4_9467[1];;
                b_3_9481 = q_4_9467[2];;
            }
            if (((hl_6500 > 0.02) && (up_6515 > 0.3)) && (so_6514 < (hl_6500 * 0.55))) {
                q_5_9468 = (if (l_3_9463 > 0.4) { W0_6508 } else { W1_6509 });;
                r_6_9476 = q_5_9468[0];;
                v_4_9479 = q_5_9468[1];;
                b_3_9481 = q_5_9468[2];;
            }
            if ((sn_6498 > 0.02) && ((up_6515 + (so_6514 * 0.35)) > (1.3 - (sn_6498 * 0.95)))) {
                q_6_9469 = (if (l_3_9463 < 0.4) { W1_6509 } else { W0_6508 });;
                r_6_9476 = q_6_9469[0];;
                v_4_9479 = q_6_9469[1];;
                b_3_9481 = q_6_9469[2];;
            }
            q_7_9470 = (g_6478.la_.r().get(i_6482) * la_6506);;
            if (q_7_9470 > 0.01) {
                r_6_9476 = (r_6_9476 + ((LC_6507[0] - r_6_9476) * q_7_9470));;
                v_4_9479 = (v_4_9479 + ((LC_6507[1] - v_4_9479) * q_7_9470));;
                b_3_9481 = (b_3_9481 + ((LC_6507[2] - b_3_9481) * q_7_9470));;
            }
            q_8_9471 = (p_6483 * 3);;
            F_6492.set(q_8_9471, (if (r_6_9476 > 255.0) { 255.0 } else { r_6_9476 }));;
            F_6492.set((q_8_9471 + 1), (if (v_4_9479 > 255.0) { 255.0 } else { v_4_9479 }));;
            F_6492.set((q_8_9471 + 2), (if (b_3_9481 > 255.0) { 255.0 } else { b_3_9481 }));;
            i_6482 = i_6482 + 1;
        }
    }

    fn f_crystals_952(&self, g_6715: &R<S8>, t_6716: f64, K_6717: &R<S10>, a_6718: f64) {
        let mut i_6719: i64 = 0;
        let mut q_6720: [f64; 3] = <[f64; 3]>::u();
        let mut h_6721: f64 = f64::NAN;
        let mut x_6722: i64 = 0;
        let mut y_6723: i64 = 0;
        let mut j_6724: i64 = 0;
        let mut p_6725: f64 = f64::NAN;
        let mut j_2_9591: f64 = f64::NAN;
        i_6719 = 0;;
        'l1: while (i_6719 < g_6715.cry_.r().len()) {
            q_6720 = g_6715.cry_.r().get(i_6719);;
            h_6721 = q_6720[2];;
            p_6725 = (0.5 + (0.5 * m::sin(((t_6716 * 0.8) + ((i_6719 as f64) * 1.9)))));;
            j_6724 = 0;;
            'l2: while ((j_6724 as f64) <= h_6721) {
                self.f_px_20_0(q_6720[0], (q_6720[1] - (j_6724 as f64)), (if ((j_6724 as f64) == h_6721) { K_6717.d[19].get() } else { K_6717.d[18].get() }), f64::NAN);
                if ((j_6724 as f64) < h_6721) {
                    self.f_px_20_0((q_6720[0] + 1.0), (q_6720[1] - (j_6724 as f64)), K_6717.d[20].get(), f64::NAN);
                }
                j_6724 = j_6724 + 1;
            }
            self.f_px_20_0((q_6720[0] - 1.0), q_6720[1], K_6717.d[20].get(), f64::NAN);
            if (a_6718 > 0.05) {
                y_6723 = (-4);;
                'l3: while (y_6723 <= 4) {
                    x_6722 = (-5);;
                    'l4: while (x_6722 <= 5) {
                        j_2_9591 = (1.0 - (m::sqrt((((x_6722 * x_6722) as f64) + (((y_6723 * y_6723) as f64) * 1.7))) / 5.5));;
                        if (j_2_9591 > 0.0) {
                            self.f_px_20_0((q_6720[0] + (x_6722 as f64)), ((q_6720[1] - 1.0) + (y_6723 as f64)), K_6717.d[18].get(), (((((i64f(m::ceil((j_2_9591 * 3.0))) as f64) / 3.0) * 0.34) * a_6718) * (0.55 + (0.45 * p_6725))));
                        }
                        x_6722 = x_6722 + 1;
                    }
                    y_6723 = y_6723 + 1;
                }
            }
            i_6719 = i_6719 + 1;
        }
    }

    fn f_hl_24_0(&self, x_388: i64, y_389: i64, w_390: i64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_1((x_388 + i_393), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_iciPx_947(&self, g_6680: &R<S8>, v_6681: f64, c_6682: [f64; 3], c2_6683: [f64; 3]) {
        let mut i_6684: i64 = 0;
        let mut x_6685: f64 = f64::NAN;
        let mut y_6686: f64 = f64::NAN;
        let mut n_6687: i64 = 0;
        let mut j_6688: i64 = 0;
        if (v_6681 < 0.04) {
            return;
        }
        i_6684 = 0;;
        'l1: while (i_6684 < 17) {
            x_6685 = ((60.0 + ((i_6684 as f64) * 3.7)) + (self.f_hsh_84_0(i_6684) * 1.5));;
            self.g_q0_6199.set(((x_6685 - 90.0) / 33.0));;
            y_6686 = ((46.0 - (13.0 * m::sqrt(m::max(0.0, (1.0 - (self.g_q0_6199.get() * self.g_q0_6199.get())))))) + 0.6);;
            n_6687 = i64f(m::round(((1.4 + (4.0 * self.f_hsh_84_1(((i_6684 as f64) * 3.7)))) * v_6681)));;
            j_6688 = 0;;
            'l2: while (j_6688 < n_6687) {
                self.f_px_20_0(x_6685, (y_6686 + (j_6688 as f64)), (if (j_6688 < (n_6687 - 1)) { c_6682 } else { c2_6683 }), f64::NAN);
                if (j_6688 < (n_6687 - 2)) {
                    self.f_px_20_0((x_6685 + 1.0), (y_6686 + (j_6688 as f64)), c2_6683, f64::NAN);
                }
                j_6688 = j_6688 + 1;
            }
            i_6684 = i_6684 + 1;
        }
    }

    fn f_spillPx_946(&self, t_6671: f64, v_6672: f64, c_6673: [f64; 3], c2_6674: [f64; 3]) {
        let mut i_6675: i64 = 0;
        let mut y_6676: i64 = 0;
        let mut x_6677: f64 = f64::NAN;
        let mut q_6678: [f64; 3] = <[f64; 3]>::u();
        let mut L_6679: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        if (v_6672 < 0.05) {
            return;
        }
        L_6679 = Arr::<[f64; 3]>::of(vec![[70.0, 36.5, 7.0], [71.0, 36.5, 7.0], [97.0, 34.0, 9.0], [98.0, 34.0, 9.0], [99.0, 34.0, 8.0], [114.0, 38.0, 7.0], [57.0, 47.0, 17.0], [55.0, 50.0, 14.0], [60.0, 46.0, 9.0], [52.0, 55.0, 9.0], [82.0, 59.0, 5.0], [83.0, 59.0, 5.0], [85.0, 59.0, 5.0]]);
        i_6675 = 0;;
        'l1: while (i_6675 < L_6679.len()) {
            q_6678 = L_6679.get(i_6675);;
            y_6676 = 0;;
            'l2: while ((y_6676 as f64) < (q_6678[2] * v_6672)) {
                'c2: {
                    x_6677 = self.f_hsh_84_1((((i64f(m::floor(((((y_6676 as f64) * 0.7) - (t_6671 * 9.0)) - ((i_6675 * 5) as f64)))) as f64) * 1.3) + ((i_6675 * 31) as f64)));;
                    if (x_6677 < 0.45) {
                        break 'c2;
                    }
                    self.f_px_20_0((q_6678[0] - (if ((i_6675 > 5) && (i_6675 < 10)) { ((y_6676 as f64) * 0.45) } else { 0.0 })), (q_6678[1] + (y_6676 as f64)), (if (x_6677 > 0.68) { c2_6674 } else { c_6673 }), f64::NAN);
                }
                y_6676 = y_6676 + 1;
            }
            i_6675 = i_6675 + 1;
        }
    }

    fn f_hl_24_1(&self, x_388: i64, y_389: f64, w_390: i64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_4((x_388 + i_393), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_rect_23_5(&self, x_380: i64, y_381: f64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_4((x_380 + i_387), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_arcX_948(&self, r_6689: i64, j_6690: f64) -> f64 {
        return m::sqrt(m::max(0.0, (((r_6689 * r_6689) as f64) - (j_6690 * j_6690))));
    }

    fn f_domePx_949(&self, cx_6691: i64, by_6692: i64, r_6693: i64, K_6694: &R<S10>, sh_6695: f64, wi_6696: f64) {
        let mut j_6697: i64 = 0;
        let mut x_6698: i64 = 0;
        let mut w_6699: i64 = 0;
        let mut l_6700: f64 = f64::NAN;
        let mut c_6701: [f64; 3] = <[f64; 3]>::u();
        let mut h_6702: i64 = 0;
        h_6702 = (r_6693 - 1);
        j_6697 = 0;;
        'l1: while (j_6697 < h_6702) {
            w_6699 = i64f(m::round(self.f_arcX_948(r_6693, ((((j_6697 as f64) + 0.2) * (r_6693 as f64)) / (h_6702 as f64)))));;
            x_6698 = (-w_6699);;
            'l2: while (x_6698 <= w_6699) {
                l_6700 = (((((-x_6698) as f64) / ((r_6693 as f64) + 0.5)) * K_6694.dx_.get()) + (((j_6697 as f64) / (h_6702 as f64)) * 0.45));;
                if ((((j_6697 > (h_6702 - 2)) || (x_6698.abs() == w_6699)) || (x_6698 == 0)) || (((r_6693 > 5) && (x_6698.abs() == 4)) && (j_6697 < (h_6702 - 2)))) {
                    c_6701 = (if (l_6700 > 0.1) { K_6694.d[0].get() } else { K_6694.d[2].get() });;
                } else {
                    c_6701 = (if (wi_6696 > 0.02) { self.f_mix_4((if (l_6700 > 0.3) { K_6694.d[13].get() } else { K_6694.d[15].get() }), K_6694.d[16].get(), (wi_6696 * 0.85)) } else { (if (l_6700 > 0.34) { K_6694.d[13].get() } else { (if (l_6700 > 0.0) { K_6694.d[14].get() } else { K_6694.d[15].get() }) }) });;
                }
                if ((j_6697 as f64) < (sh_6695 * ((h_6702 - 1) as f64))) {
                    c_6701 = (if ((x_6698 == 0) || (x_6698.abs() == 4)) { K_6694.d[6].get() } else { (if (l_6700 > 0.1) { K_6694.d[4].get() } else { K_6694.d[5].get() }) });;
                }
                self.f_px_20_1((cx_6691 + x_6698), ((by_6692 - 2) - j_6697), c_6701, f64::NAN);
                x_6698 = x_6698 + 1;
            }
            j_6697 = j_6697 + 1;
        }
        self.f_hl_24_0(((cx_6691 - r_6693) - 1), (by_6692 - 1), ((r_6693 * 2) + 3), K_6694.d[7].get(), f64::NAN);
        self.f_hl_24_0(((cx_6691 - r_6693) - 1), by_6692, ((r_6693 * 2) + 3), K_6694.d[8].get(), f64::NAN);
    }

    fn f_vl_25_0(&self, x_394: i64, y_395: i64, h_396: i64, c_397: [f64; 3], a_398: f64) {
        let mut j_399: i64 = 0;
        j_399 = 0;
        'l1: while (j_399 < h_396) {
            self.f_px_20_1(x_394, (y_395 + j_399), c_397, a_398);
            j_399 = j_399 + 1;
        }
    }

    fn f_minePx_950(&self, S_6703: &R<S4>, g_6704: &R<S8>, K_6705: &R<S10>, t_6706: f64) {
        let mut i_6707: i64 = 0;
        let mut j_6708: f64 = f64::NAN;
        let mut x_6709: i64 = 0;
        let mut y_6710: i64 = 0;
        let mut a_6711: i64 = 0;
        let mut q_6712: f64 = f64::NAN;
        let mut wk_6713: f64 = f64::NAN;
        let mut x_2_9565: i64 = 0;
        let mut x_3_9566: i64 = 0;
        let mut x_4_9567: f64 = f64::NAN;
        let mut x_5_9568: i64 = 0;
        let mut x_6_9569: i64 = 0;
        let mut x_7_9570: f64 = f64::NAN;
        let mut y_3_9572: i64 = 0;
        let mut y_4_9573: f64 = f64::NAN;
        let mut y_5_9574: f64 = f64::NAN;
        let mut y_6_9575: i64 = 0;
        let mut y_7_9576: i64 = 0;
        let mut y_8_9577: f64 = f64::NAN;
        let mut a_3_9579: i64 = 0;
        let mut a_4_9580: f64 = f64::NAN;
        let mut a_5_9581: f64 = f64::NAN;
        let mut a_6_9582: f64 = f64::NAN;
        let mut a_7_9583: f64 = f64::NAN;
        let mut i_2_9584: i64 = 0;
        let mut i_3_9585: i64 = 0;
        let mut i_4_9586: i64 = 0;
        let mut i_5_9587: i64 = 0;
        q_6712 = S_6703.d[8].get();
        wk_6713 = S_6703.d[11].get();
        x_6709 = 84;;
        'l1: while (x_6709 < 116) {
            self.f_px_20_4(x_6709, (55.0 + (1.4 * m::sin(((x_6709 as f64) * 0.2)))), K_6705.d[12].get(), 0.5);
            x_6709 = x_6709 + 1;
        }
        x_2_9565 = 0;;
        'l2: while (x_2_9565 < 6) {
            y_6710 = 0;;
            'l3: while (y_6710 < 12) {
                self.f_px_20_1((86 + x_2_9565), (43 + y_6710), (if (x_2_9565 < 2) { K_6705.d[0].get() } else { (if (x_2_9565 < 5) { K_6705.d[1].get() } else { K_6705.d[3].get() }) }), f64::NAN);
                y_6710 = y_6710 + 1;
            }
            x_2_9565 = x_2_9565 + 1;
        }
        self.f_hl_24_0(85, 42, 8, K_6705.d[7].get(), f64::NAN);
        self.f_hl_24_0(86, 49, 6, K_6705.d[8].get(), f64::NAN);
        self.f_rect_23_4(88, 45, 1, 3, K_6705.d[18].get(), f64::NAN);
        y_3_9572 = 0;;
        'l4: while (y_3_9572 < 23) {
            a_6711 = i64f(m::round((5.0 * ((y_3_9572 as f64) / 22.0))));;
            self.f_px_20_1((101 - a_6711), (31 + y_3_9572), K_6705.d[7].get(), f64::NAN);
            self.f_px_20_1((103 + a_6711), (31 + y_3_9572), K_6705.d[7].get(), f64::NAN);
            y_3_9572 = y_3_9572 + 1;
        }
        Arr::of([5.0, 20.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut y_6714: f64 = b0_;         a_3_9579 = i64f(m::round(((5.0 * y_6714) / 22.0)));;
        self.f_hl_24_1((102 - a_3_9579), (31.0 + y_6714), ((a_3_9579 * 2) + 1), K_6705.d[8].get(), f64::NAN);
 });
        self.f_rect_23_4(100, 29, 5, 2, K_6705.d[7].get(), f64::NAN);
        self.f_rect_23_4(100, 31, 5, 1, K_6705.d[9].get(), f64::NAN);
        y_4_9573 = (34.0 + (8.0 * S_6703.d[9].get()));;
        self.f_rect_23_5(101, y_4_9573, 3, 4, K_6705.d[0].get(), f64::NAN);
        self.f_rect_23_5(103, y_4_9573, 1, 4, K_6705.d[2].get(), f64::NAN);
        j_6708 = (y_4_9573 + 4.0);;
        'l5: while (j_6708 < 53.0) {
            self.f_px_20_4(102, j_6708, (if tr(((j_6708 + (i64f(m::floor((q_6712 * 6.0))) as f64)) % 3.0)) { K_6705.d[3].get() } else { K_6705.d[0].get() }), f64::NAN);
            j_6708 = j_6708 + 1.0;
        }
        self.f_rect_23_4(101, 53, 3, 1, K_6705.d[2].get(), f64::NAN);
        i_6707 = 0;;
        'l6: while (i_6707 <= 8) {
            x_3_9566 = (99 - i_6707);;
            y_5_9574 = (52.0 - ((i_6707 as f64) * 1.4));;
            self.f_px_20_4(x_3_9566, (y_5_9574 + 1.0), K_6705.d[3].get(), f64::NAN);
            self.f_px_20_4(x_3_9566, (y_5_9574 + 2.0), K_6705.d[5].get(), f64::NAN);
            self.f_px_20_4(x_3_9566, (y_5_9574 + 3.0), K_6705.d[6].get(), f64::NAN);
            i_6707 = i_6707 + 1;
        }
        i_2_9584 = 0;;
        'l7: while (i_2_9584 < 3) {
            a_4_9580 = ((S_6703.d[10].get() + ((i_2_9584 as f64) / 3.0)) % 1.0);;
            x_4_9567 = (98.0 - (a_4_9580 * 8.0));;
            self.f_rect_23_0(x_4_9567, (52.0 - (a_4_9580 * 11.2)), 2, 1, K_6705.d[18].get(), f64::NAN);
            self.f_px_20_0(x_4_9567, (51.0 - (a_4_9580 * 11.2)), K_6705.d[19].get(), f64::NAN);
            i_2_9584 = i_2_9584 + 1;
        }
        self.f_domePx_949(76, 55, 7, &K_6705, S_6703.d[12].get(), S_6703.d[13].get());
        self.f_domePx_949(65, 52, 3, &K_6705, S_6703.d[12].get(), S_6703.d[13].get());
        x_5_9568 = (-6);;
        'l8: while (x_5_9568 <= 6) {
            y_6_9575 = (-1);;
            'l9: while (y_6_9575 <= 1) {
                if (((((x_5_9568 * x_5_9568) as f64) / 42.0) + (((y_6_9575 * y_6_9575) as f64) / 2.4)) < 1.0) {
                    self.f_px_20_1((113 + x_5_9568), (54 + y_6_9575), (if (y_6_9575 < 0) { K_6705.d[1].get() } else { (if (y_6_9575 != 0) { K_6705.d[5].get() } else { K_6705.d[4].get() }) }), f64::NAN);
                }
                y_6_9575 = y_6_9575 + 1;
            }
            x_5_9568 = x_5_9568 + 1;
        }
        self.f_hl_24_0(109, 55, 9, K_6705.d[6].get(), f64::NAN);
        i_3_9585 = 0;;
        'l10: while (i_3_9585 < 5) {
            a_5_9581 = (((S_6703.d[3].get() * 0.5) - ((i_3_9585 as f64) * 0.16)) % 1.0);;
            a_6_9582 = (if (a_5_9581 < 0.0) { (a_5_9581 + 1.0) } else { a_5_9581 });;
            self.f_px_20_1((107 + (i_3_9585 * 3)), (55 + (if ((i_3_9585 % 4) != 0) { 1 } else { 0 })), self.f_mix_4(K_6705.d[7].get(), [255.0, 244.0, 192.0], (if (a_6_9582 < 0.3) { 1.0 } else { 0.25 })), f64::NAN);
            i_3_9585 = i_3_9585 + 1;
        }
        i_4_9586 = 1;;
        'l11: while (i_4_9586 < 2) {
            x_6_9569 = 120;;
            y_7_9576 = 41;;
            self.f_vl_25_0(x_6_9569, (y_7_9576 + 1), 10, K_6705.d[6].get(), f64::NAN);
            self.f_rect_23_4((x_6_9569 - 1), y_7_9576, 3, 1, (if (S_6703.d[13].get() > 0.5) { K_6705.d[17].get() } else { K_6705.d[1].get() }), f64::NAN);
            i_4_9586 = i_4_9586 + 1;
        }
        if (wk_6713 > 0.05) {
            i_5_9587 = 0;;
            'l12: while (i_5_9587 < 9) {
                a_7_9583 = (((S_6703.d[3].get() * (1.5 + self.f_hsh_84_0(i_5_9587))) + self.f_hsh_84_0((i_5_9587 * 5))) % 1.0);;
                if ((i_5_9587 as f64) > (9.0 * wk_6713)) {
                    break 'l12;
                }
                x_7_9570 = (102.0 + (((self.f_hsh_84_1((((i_5_9587 * 3) as f64) + ((i64f(m::floor(((S_6703.d[3].get() * (1.5 + self.f_hsh_84_0(i_5_9587))) + self.f_hsh_84_0((i_5_9587 * 5))))) as f64) * 1.7))) - 0.5) * 15.0) * a_7_9583));;
                y_8_9577 = (54.0 - ((9.0 * a_7_9583) * (1.3 - a_7_9583)));;
                self.f_px_20_0(x_7_9570, y_8_9577, (if (a_7_9583 < 0.4) { [255.0, 251.0, 224.0] } else { (if (a_7_9583 < 0.75) { [255.0, 216.0, 96.0] } else { [255.0, 144.0, 64.0] }) }), f64::NAN);
                i_5_9587 = i_5_9587 + 1;
            }
        }
        if (wk_6713 > 0.3) {
            self.f_px_20_1(101, 54, [255.0, 244.0, 176.0], f64::NAN);
            self.f_px_20_1(103, 54, [255.0, 244.0, 176.0], f64::NAN);
            self.f_px_20_1(102, 54, [255.0, 255.0, 255.0], f64::NAN);
        }
    }

    fn f_hl_24_2(&self, x_388: f64, y_389: i64, w_390: f64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while ((i_393 as f64) < w_390) {
            self.f_px_20_2((x_388 + (i_393 as f64)), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_vl_25_1(&self, x_394: f64, y_395: i64, h_396: i64, c_397: [f64; 3], a_398: f64) {
        let mut j_399: i64 = 0;
        j_399 = 0;
        'l1: while (j_399 < h_396) {
            self.f_px_20_2(x_394, (y_395 + j_399), c_397, a_398);
            j_399 = j_399 + 1;
        }
    }

    fn f_caps_974(&self, S_6786: &R<S4>, sS2_6833: [f64; 3], sS_6832: [f64; 3], slc_6865: [f64; 3], g_6787: &R<S8>, pc_6856: [f64; 3], pd_6857: [f64; 3], Q_6868: &R<S9>) {
        let mut q_7025: i64 = 0;
        let mut a_7026: f64 = f64::NAN;
        let mut j_7028: i64 = 0;
        let mut i_7029: i64 = 0;
        let mut x_7030: i64 = 0;
        let mut q_3_9710: i64 = 0;
        let mut q_4_9711: i64 = 0;
        let mut j_3_9713: i64 = 0;
        let mut j_4_9714: i64 = 0;
        let mut x_3_9717: i64 = 0;
        if (S_6786.d[15].get() > 0.05) {
            a_7026 = S_6786.d[15].get();;
            q_7025 = i64f(m::ceil((a_7026 * 6.4)));;
            j_7028 = 0;;
            'l1: while ((j_7028 < q_7025) && (j_7028 < 5)) {
                if (j_7028 < 4) {
                    self.f_hl_24_2((76.0 - vg(&([3.0, 5.0, 6.0, 6.0]), j_7028)), (47 + j_7028), vg(&([7.0, 11.0, 9.0, 4.0]), j_7028), (if (j_7028 > 2) { sS2_6833 } else { sS_6832 }), f64::NAN);
                }
                j_7028 = j_7028 + 1;
            }
            self.f_hl_24_0(64, 48, 3, sS_6832, f64::NAN);
            self.f_hl_24_0(63, 49, 4, sS_6832, f64::NAN);
            self.f_hl_24_0(85, 41, 8, sS_6832, f64::NAN);
            if (a_7026 > 0.6) {
                self.f_hl_24_0(86, 40, 6, sS_6832, f64::NAN);
            }
            self.f_hl_24_0(100, 28, 5, sS_6832, f64::NAN);
            self.f_hl_24_0(119, 40, 3, sS_6832, f64::NAN);
        }
        if (S_6786.d[16].get() > 0.1) {
            self.f_hl_24_0(85, 41, 8, slc_6865, f64::NAN);
            self.f_hl_24_0(100, 28, 5, slc_6865, f64::NAN);
            i_7029 = 0;;
            'l2: while (i_7029 < 6) {
                self.f_vl_25_0((86 + i_7029), 43, (1 + ((i_7029 * 7) % 3)), slc_6865, S_6786.d[16].get());
                i_7029 = i_7029 + 1;
            }
            self.f_hl_24_0(72, 48, 9, slc_6865, f64::NAN);
            Arr::of([70.0, 73.0, 77.0, 80.0, 82.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6947: f64 = b0_; let mut i_6948: i64 = b1_;         self.f_vl_25_1(x_6947, (49 + (i32i(i_6948) & i32i(1))), (1 + (i_6948 % 3)), slc_6865, S_6786.d[16].get());
 });
        }
        if (S_6786.d[18].get() > 0.1) {
            x_7030 = 66;;
            'l3: while (x_7030 < 118) {
                q_3_9710 = i64f(m::round((S_6786.d[18].get() * (1.0 + (2.4 * g_6787.nz_.r().get((i32i(i32i(7) << (8 & 31)) + (i32i((x_7030 * 5)) & i32i(255)))))))));;
                j_3_9713 = 0;;
                'l4: while (j_3_9713 < q_3_9710) {
                    self.f_px_20_1(x_7030, (56 - j_3_9713), (if (j_3_9713 == (q_3_9710 - 1)) { pc_6856 } else { (if (self.f_hsh_84_1((((x_7030 as f64) * 2.3) + ((j_3_9713 * 7) as f64))) > 0.4) { pd_6857 } else { Q_6868.g0_.get() }) }), f64::NAN);
                    j_3_9713 = j_3_9713 + 1;
                }
                x_7030 = x_7030 + 1;
            }
        }
        if (S_6786.d[17].get() > 0.1) {
            x_3_9717 = 66;;
            'l5: while (x_3_9717 < 118) {
                q_4_9711 = i64f(m::round(((S_6786.d[17].get() * 2.6) * g_6787.nz_.r().get((i32i(i32i(27) << (8 & 31)) + (i32i((x_3_9717 * 7)) & i32i(255)))))));;
                j_4_9714 = 0;;
                'l6: while (j_4_9714 < q_4_9711) {
                    self.f_px_20_1(x_3_9717, (57 - j_4_9714), (if ((j_4_9714 < (q_4_9711 - 1)) && (self.f_hsh_84_1((((x_3_9717 as f64) * 3.7) + (j_4_9714 as f64))) > 0.6)) { sS2_6833 } else { sS_6832 }), f64::NAN);
                    j_4_9714 = j_4_9714 + 1;
                }
                x_3_9717 = x_3_9717 + 1;
            }
        }
    }

    fn f_dronePx_955(&self, x_6742: f64, y_6743: f64, K_6744: &R<S10>, load_6745: f64, th_6746: f64, dir_6747: f64, lit_6748: f64) {
        let mut bx_6749: i64 = 0;
        let mut by_6750: i64 = 0;
        let mut i_6751: i64 = 0;
        bx_6749 = i64f(m::round(x_6742));
        by_6750 = i64f(m::round(y_6743));
        self.f_rect_23_4((bx_6749 - 4), (by_6750 - 1), 9, 3, K_6744.d[10].get(), f64::NAN);
        self.f_rect_23_4((bx_6749 - 4), (by_6750 + 1), 9, 1, K_6744.d[11].get(), f64::NAN);
        self.f_rect_23_4((bx_6749 - 2), (by_6750 - 2), 5, 1, K_6744.d[1].get(), f64::NAN);
        self.f_rect_23_4((bx_6749 - 1), by_6750, 3, 1, K_6744.d[6].get(), f64::NAN);
        self.f_rect_23_4((bx_6749 - 5), (by_6750 - 1), 1, 3, K_6744.d[5].get(), f64::NAN);
        self.f_rect_23_4((bx_6749 + 5), (by_6750 - 1), 1, 3, K_6744.d[5].get(), f64::NAN);
        self.f_px_20_1((bx_6749 + (if (dir_6747 > 0.0) { 4 } else { (-4) })), by_6750, (if (lit_6748 > 0.3) { [255.0, 252.0, 224.0] } else { K_6744.d[0].get() }), f64::NAN);
        if (th_6746 > 0.05) {
            i_6751 = 0;;
            'l1: while (i_6751 < 5) {
                self.f_px_20_2(((bx_6749 as f64) - (dir_6747 * ((6 + i_6751) as f64))), (by_6750 + (if (((i32i(i_6751) & i32i(1)) != 0) && ((i32i(i64f(m::floor(x_6742))) & i32i(1)) != 0)) { 1 } else { 0 })), (if (i_6751 < 2) { [232.0, 255.0, 255.0] } else { [96.0, 200.0, 255.0] }), ((1.0 - ((i_6751 as f64) / 6.0)) * th_6746));
                i_6751 = i_6751 + 1;
            }
        }
        if tr(load_6745) {
            self.f_px_20_1(bx_6749, (by_6750 + 2), K_6744.d[6].get(), f64::NAN);
            self.f_px_20_1(bx_6749, (by_6750 + 3), K_6744.d[6].get(), f64::NAN);
            self.f_rect_23_4((bx_6749 - 1), (by_6750 + 4), 3, 3, K_6744.d[18].get(), f64::NAN);
            self.f_px_20_1(bx_6749, (by_6750 + 4), K_6744.d[19].get(), f64::NAN);
            self.f_px_20_1(bx_6749, (by_6750 + 5), K_6744.d[19].get(), f64::NAN);
            self.f_px_20_1(bx_6749, (by_6750 + 7), K_6744.d[20].get(), f64::NAN);
            self.f_px_20_1((bx_6749 + 1), (by_6750 + 6), K_6744.d[20].get(), f64::NAN);
        }
    }

    fn f_beamPx_958(&self, ca_6772: f64, sa_6773: f64, a_6774: f64, c_6775: [f64; 3]) {
        let mut x_6776: i64 = 0;
        let mut y_6777: i64 = 0;
        let mut u_6778: f64 = f64::NAN;
        let mut d_6779: f64 = f64::NAN;
        let mut w_6780: f64 = f64::NAN;
        let mut i_6781: i64 = 0;
        let mut F_6782: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9603: f64 = f64::NAN;
        let mut w_3_9606: f64 = f64::NAN;
        F_6782 = self.g_fb_5.clone();
        y_6777 = 0;;
        'l1: while (y_6777 < 34) {
            x_6776 = 0;;
            'l2: while (x_6776 < 100) {
                'c2: {
                    u_6778 = ((((x_6776 - 81) as f64) * ca_6772) + (((y_6777 - 20) as f64) * sa_6773));;
                    if ((u_6778 < 2.0) || (u_6778 > 78.0)) {
                        break 'c2;
                    }
                    d_6779 = m::abs(((((x_6776 - 81) as f64) * sa_6773) - (((y_6777 - 20) as f64) * ca_6772)));;
                    w_6780 = (0.7 + (u_6778 * 0.075));;
                    d_2_9603 = ((w_6780 + 0.5) - d_6779);;
                    if (d_2_9603 <= 0.0) {
                        break 'c2;
                    }
                    if (d_2_9603 > 1.0) {
                        d_2_9603 = 1.0;;
                    }
                    w_3_9606 = ((((((i64f(m::ceil(((1.0 - (u_6778 / 78.0)) * 6.0))) as f64) / 6.0) * 0.5) * a_6774) * d_2_9603) * (if ((x_6776 < 60) && (y_6777 < 18)) { 0.6 } else { 1.0 }));;
                    i_6781 = (((y_6777 * 128) + x_6776) * 3);;
                    { let t0 = i_6781; let t1 = F_6782.geti(t0); let t2 = ((t1 as f64) + ((c_6775[0] - (F_6782.geti(i_6781) as f64)) * w_3_9606)); F_6782.set(t0, t2);  };
                    { let t3 = (i_6781 + 1); let t4 = F_6782.geti(t3); let t5 = ((t4 as f64) + ((c_6775[1] - (F_6782.geti((i_6781 + 1)) as f64)) * w_3_9606)); F_6782.set(t3, t5);  };
                    { let t6 = (i_6781 + 2); let t7 = F_6782.geti(t6); let t8 = ((t7 as f64) + ((c_6775[2] - (F_6782.geti((i_6781 + 2)) as f64)) * w_3_9606)); F_6782.set(t6, t8);  };
                }
                x_6776 = x_6776 + 1;
            }
            y_6777 = y_6777 + 1;
        }
    }

    fn f_beam_977(&self, a_6950: f64, S_6786: &R<S4>, D_6801: f64, U_6802: f64, N_6803: f64) {
        let mut an_6951: f64 = f64::NAN;
        an_6951 = ((-2.2) + (0.6 * m::sin((S_6786.d[3].get() * 0.19))));
        self.f_beamPx_958(m::cos(an_6951), m::sin(an_6951), a_6950, self.f_k3_961([255.0, 253.0, 240.0], [255.0, 244.0, 208.0], [216.0, 240.0, 255.0], D_6801, U_6802, N_6803));
        self.f_px_20_1(81, 20, [255.0, 255.0, 255.0], a_6950);
    }

    fn f_ellq_912_4(&self, x_6327: f64, y_6328: f64, cy_6329: i64, rx_6330: i64, ry_6331: i64) -> f64 {
        let mut x_2_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        x_2_9379 = ((x_6327 - 90.0) / (rx_6330 as f64));;
        y_2_9380 = ((y_6328 - (cy_6329 as f64)) / (ry_6331 as f64));;
        return ((x_2_9379 * x_2_9379) + (y_2_9380 * y_2_9380));
    }

    fn f_streamPx_937(&self, g_6568: &R<S8>, t_6569: f64, v_6570: f64, c_6571: [f64; 3], c2_6572: [f64; 3]) {
        let mut i_6573: i64 = 0;
        let mut x_6574: f64 = f64::NAN;
        let mut y_6575: f64 = f64::NAN;
        let mut n_6576: f64 = f64::NAN;
        let mut j_6577: i64 = 0;
        let mut a_6578: f64 = f64::NAN;
        if (v_6570 < 0.03) {
            return;
        }
        i_6573 = 0;;
        'l1: while (i_6573 < 26) {
            if ((i_6573 as f64) > (v_6570 * 26.0)) {
                break 'l1;
            }
            n_6576 = (8.0 + (self.f_hsh_84_1(((i_6573 as f64) * 3.7)) * 22.0));;
            x_6574 = ((((self.f_hsh_84_1(((i_6573 as f64) * 9.1)) * 200.0) + (t_6569 * (22.0 + (16.0 * self.f_hsh_84_1(((i_6573 as f64) * 2.3)))))) % 200.0) - 36.0);;
            y_6575 = ((4.0 + (((i_6573 as f64) * 2.37) % 59.0)) + (1.6 * m::sin(((x_6574 * 0.03) + (i_6573 as f64)))));;
            a_6578 = ((if ((y_6575 < 18.0) && (x_6574 < 62.0)) { 0.3 } else { 0.72 }) * v_6570);;
            j_6577 = 0;;
            'l2: while ((j_6577 as f64) < n_6576) {
                if (((y_6575 < 27.0) || (y_6575 > 62.0)) || (self.f_ellq_912_4((x_6574 - (j_6577 as f64)), y_6575, 45, 34, 17) > 1.0)) {
                    self.f_px_20_0((x_6574 - (j_6577 as f64)), ((y_6575 - ((j_6577 as f64) * 0.12)) + 0.5), (if (j_6577 < 3) { c2_6572 } else { c_6571 }), (a_6578 * (1.0 - ((j_6577 as f64) / n_6576))));
                }
                j_6577 = j_6577 + 1;
            }
            i_6573 = i_6573 + 1;
        }
    }

    fn f_swarm_978(&self, S_6786: &R<S4>, D_6801: f64, U_6802: f64, N_6803: f64, dt_6795: f64, sc_6797: f64, ramp_6863: f64, g_6787: &R<S8>, flat_6817: f64, amb_6830: [f64; 3], lgt_6831: [f64; 3], vg_6834: [f64; 3], sS_6832: [f64; 3], sS2_6833: [f64; 3], sb_6811: [f64; 3], sl_6812: [f64; 3]) {
        let mut i_6952: i64 = 0;
        let mut P_6953: R<S18> = <R<S18>>::u();
        let mut q_6954: f64 = f64::NAN;
        let mut x_6955: f64 = f64::NAN;
        let mut y_6956: f64 = f64::NAN;
        let mut n_6957: i64 = 0;
        let mut u_6958: f64 = f64::NAN;
        let mut x0_6959: f64 = f64::NAN;
        let mut y1_6960: f64 = f64::NAN;
        let mut z_6961: i64 = 0;
        let mut c1_6962: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6963: [f64; 3] = <[f64; 3]>::u();
        let mut a_7027: f64 = f64::NAN;
        let mut x_3_9723: f64 = f64::NAN;
        let mut n_2_9725: i64 = 0;
        P_6953 = S_6786.psw_.get();
        c1_6962 = self.f_k3_961([255.0, 200.0, 144.0], [255.0, 144.0, 80.0], [224.0, 160.0, 200.0], D_6801, U_6802, N_6803);
        c2_6963 = self.f_k3_961([248.0, 176.0, 120.0], [240.0, 112.0, 72.0], [168.0, 96.0, 152.0], D_6801, U_6802, N_6803);
        i_6952 = 0;;
        'l1: while (i_6952 < 26) {
            'c1: {
                if !(self.f_tick_941(&P_6953, i_6952, (0.3 + (0.14 * self.f_hsh_84_0((i_6952 * 3)))), dt_6795, ((sc_6797 == 11.0) && ((i_6952 as f64) < (ramp_6863 * 26.0))), false) != 0) {
                    break 'c1;
                }
                q_6954 = P_6953.q_.r().get(i_6952);;
                z_6961 = (i_6952 % 4);;
                x0_6959 = (40.0 + (150.0 * self.f_hsh_84_1((((i_6952 as f64) * 1.7) + (P_6953.j_.r().get(i_6952) * 0.91)))));;
                y1_6960 = (40.0 + (22.0 * self.f_hsh_84_1((((i_6952 as f64) * 2.9) + P_6953.j_.r().get(i_6952)))));;
                x_6955 = (x0_6959 - ((74.0 * q_6954) * 1.25));;
                y_6956 = (-8.0 + (((y1_6960 + 8.0) * q_6954) * 1.25));;
                if (q_6954 < 0.8) {
                    if (((x_6955 < 66.0) && (y_6956 < 18.0)) && (z_6961 != 0)) {
                        break 'c1;
                    }
                    n_6957 = 3;;
                    'l2: while (n_6957 < (if (z_6961 != 0) { 8 } else { 16 })) {
                        self.f_px_20_0((x_6955 + ((n_6957 as f64) * 0.86)), (y_6956 - ((n_6957 as f64) * 0.78)), (if (n_6957 < 7) { c1_6962 } else { c2_6963 }), ((1.0 - ((n_6957 as f64) / 17.0)) * 0.6));
                        if !(z_6961 != 0) {
                            self.f_px_20_0(((x_6955 + ((n_6957 as f64) * 0.86)) + 1.0), ((y_6956 - ((n_6957 as f64) * 0.78)) + 1.0), c2_6963, ((1.0 - ((n_6957 as f64) / 17.0)) * 0.45));
                        }
                        n_6957 = n_6957 + 1;
                    }
                    if (z_6961 == 0) {
                        self.f_rock_967((if ((i_6952 % 8) != 0) { Sym(150) } else { Sym(152) }), ((S_6786.d[3].get() * 1.4) + (i_6952 as f64)), x_6955, y_6956, (Arr::<[f64; 3]>::of(vec![[208.0, 128.0, 104.0], [176.0, 136.0, 168.0], [224.0, 160.0, 96.0]])).get((i_6952 % 3)), 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                    } else {
                        self.f_rock_967((if (z_6961 == 1) { Sym(153) } else { Sym(154) }), ((S_6786.d[3].get() * 2.0) + (i_6952 as f64)), x_6955, y_6956, (if (z_6961 == 2) { [224.0, 160.0, 96.0] } else { [192.0, 120.0, 120.0] }), 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                    }
                } else {
                    u_6958 = ((q_6954 - 0.8) / 0.2);;
                    x_3_9723 = (x0_6959 - 74.0);;
                    if ((x_3_9723 > 48.0) && (x_3_9723 < 128.0)) {
                        n_2_9725 = 0;;
                        'l3: while (n_2_9725 < 9) {
                            a_7027 = ((-2.9) + ((n_2_9725 as f64) * 0.32));;
                            self.f_px_20_0((x_3_9723 + ((m::cos(a_7027) * u_6958) * (5.0 + (8.0 * self.f_hsh_84_0(((n_2_9725 * 3) + i_6952)))))), ((y1_6960 + ((m::sin(a_7027) * u_6958) * (4.0 + (9.0 * self.f_hsh_84_0((n_2_9725 + i_6952)))))) + ((6.0 * u_6958) * u_6958)), (if ((n_2_9725 % 3) != 0) { c1_6962 } else { [255.0, 240.0, 208.0] }), f64::NAN);
                            n_2_9725 = n_2_9725 + 1;
                        }
                    }
                }
            }
            i_6952 = i_6952 + 1;
        }
    }

    fn f_dim_979(&self, f_6964: f64) {
        let mut p_6965: i64 = 0;
        let mut F_6966: Ta<u8> = <Ta<u8>>::u();
        if (f_6964 > 0.995) {
            return;
        }
        F_6966 = self.g_fb_5.clone();
        p_6965 = 0;;
        'l1: while (p_6965 < 24576) {
            F_6966.set(p_6965, ((F_6966.geti(p_6965) as f64) * (if ((p_6965 % 3) > 1) { (0.5 + (f_6964 * 0.5)) } else { f_6964 })));;
            p_6965 = p_6965 + 1;
        }
    }

    fn f_anon_959(&self, c_6783: &R<S5>, o_6784: &R<S0>) {
        let mut k_6785: R<S7> = <R<S7>>::u();
        let mut S_6786: R<S4> = <R<S4>>::u();
        let mut g_6787: R<S8> = <R<S8>>::u();
        let mut x_6788: f64 = f64::NAN;
        let mut y_6789: i64 = 0;
        let mut i_6790: i64 = 0;
        let mut j_6791: f64 = f64::NAN;
        let mut q_6792: f64 = f64::NAN;
        let mut a_6793: f64 = f64::NAN;
        let mut t_6794: f64 = f64::NAN;
        let mut dt_6795: f64 = f64::NAN;
        let mut first_6796: bool = false;
        let mut sc_6797: f64 = f64::NAN;
        let mut w_6798: Ta<f64> = <Ta<f64>>::u();
        let mut v_6799: Ta<f64> = <Ta<f64>>::u();
        let mut sum_6800: f64 = f64::NAN;
        let mut D_6801: f64 = f64::NAN;
        let mut U_6802: f64 = f64::NAN;
        let mut N_6803: f64 = f64::NAN;
        let mut dw_6804: [f64; 3] = <[f64; 3]>::u();
        let mut late_6805: bool = false;
        let mut sa_6810: [f64; 3] = <[f64; 3]>::u();
        let mut sb_6811: [f64; 3] = <[f64; 3]>::u();
        let mut sl_6812: [f64; 3] = <[f64; 3]>::u();
        let mut lg_6813: [f64; 3] = <[f64; 3]>::u();
        let mut am_6814: [f64; 3] = <[f64; 3]>::u();
        let mut la_6815: [f64; 3] = <[f64; 3]>::u();
        let mut WH_6816: [f64; 3] = <[f64; 3]>::u();
        let mut flat_6817: f64 = f64::NAN;
        let mut fog_6818: f64 = f64::NAN;
        let mut dark_6819: f64 = f64::NAN;
        let mut rn_6821: f64 = f64::NAN;
        let mut I_6822: f64 = f64::NAN;
        let mut fla_6823: f64 = f64::NAN;
        let mut ru_6824: f64 = f64::NAN;
        let mut ra_6825: f64 = f64::NAN;
        let mut rux_6826: f64 = f64::NAN;
        let mut nq_6827: f64 = f64::NAN;
        let mut near_6828: f64 = f64::NAN;
        let mut fl_6829: f64 = f64::NAN;
        let mut amb_6830: [f64; 3] = <[f64; 3]>::u();
        let mut lgt_6831: [f64; 3] = <[f64; 3]>::u();
        let mut sS_6832: [f64; 3] = <[f64; 3]>::u();
        let mut sS2_6833: [f64; 3] = <[f64; 3]>::u();
        let mut vg_6834: [f64; 3] = <[f64; 3]>::u();
        let mut sx_6835: i64 = 0;
        let mut sy_6836: i64 = 0;
        let mut sv_6837: f64 = f64::NAN;
        let mut sr_6838: f64 = f64::NAN;
        let mut mx_6839: Arr<f64> = <Arr<f64>>::u();
        let mut co_6840: f64 = f64::NAN;
        let mut ca_6841: f64 = f64::NAN;
        let mut cA_6842: [f64; 2] = <[f64; 2]>::u();
        let mut cB_6843: [f64; 2] = <[f64; 2]>::u();
        let mut ve_6844: f64 = f64::NAN;
        let mut v5_6845: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut T5_6846: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut cr_6847: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut gc_6854: [f64; 3] = <[f64; 3]>::u();
        let mut gd_6855: [f64; 3] = <[f64; 3]>::u();
        let mut pc_6856: [f64; 3] = <[f64; 3]>::u();
        let mut pd_6857: [f64; 3] = <[f64; 3]>::u();
        let mut wr_6858: bool = false;
        let mut wd_6859: bool = false;
        let mut wh_6860: bool = false;
        let mut ws_6861: bool = false;
        let mut wl_6862: bool = false;
        let mut ramp_6863: f64 = f64::NAN;
        let mut sno_6864: [f64; 3] = <[f64; 3]>::u();
        let mut slc_6865: [f64; 3] = <[f64; 3]>::u();
        let mut sld_6866: [f64; 3] = <[f64; 3]>::u();
        let mut A_6867: [f64; 3] = <[f64; 3]>::u();
        let mut Q_6868: R<S9> = <R<S9>>::u();
        let mut K_6869: R<S10> = <R<S10>>::u();
        let mut i_2_9608: i64 = 0;
        let mut i_3_9609: i64 = 0;
        let mut i_4_9610: i64 = 0;
        let mut i_5_9611: i64 = 0;
        let mut i_6_9612: i64 = 0;
        let mut i_7_9613: i64 = 0;
        let mut i_8_9614: i64 = 0;
        let mut i_9_9615: i64 = 0;
        let mut i_10_9616: i64 = 0;
        let mut i_11_9617: i64 = 0;
        let mut i_12_9618: i64 = 0;
        let mut i_13_9619: i64 = 0;
        let mut i_14_9620: i64 = 0;
        let mut i_15_9621: i64 = 0;
        let mut i_16_9622: Sym = Sym(0);
        let mut i_17_9623: i64 = 0;
        let mut i_18_9624: i64 = 0;
        let mut q_2_9625: Ta<f32> = <Ta<f32>>::u();
        let mut q_3_9626: R<S11> = <R<S11>>::u();
        let mut q_4_9627: R<S12> = <R<S12>>::u();
        let mut q_5_9628: f64 = f64::NAN;
        let mut q_6_9629: f64 = f64::NAN;
        let mut q_7_9630: f64 = f64::NAN;
        let mut q_8_9631: f64 = f64::NAN;
        let mut q_9_9632: [f64; 3] = <[f64; 3]>::u();
        let mut q_10_9633: f64 = f64::NAN;
        let mut q_11_9634: R<S12> = <R<S12>>::u();
        let mut q_12_9635: f64 = f64::NAN;
        let mut q_13_9636: f64 = f64::NAN;
        let mut q_14_9637: f64 = f64::NAN;
        let mut q_15_9638: f64 = f64::NAN;
        let mut q_16_9639: f64 = f64::NAN;
        let mut q_17_9640: f64 = f64::NAN;
        let mut q_18_9641: [f64; 3] = <[f64; 3]>::u();
        let mut q_19_9642: f64 = f64::NAN;
        let mut q_20_9643: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_9645: i64 = 0;
        let mut x_4_9646: f64 = f64::NAN;
        let mut x_5_9647: f64 = f64::NAN;
        let mut x_6_9648: i64 = 0;
        let mut x_7_9649: f64 = f64::NAN;
        let mut x_8_9650: i64 = 0;
        let mut x_9_9651: f64 = f64::NAN;
        let mut x_10_9652: f64 = f64::NAN;
        let mut nq_2_9653: f64 = f64::NAN;
        let mut y_2_9654: i64 = 0;
        let mut y_3_9655: f64 = f64::NAN;
        let mut y_4_9656: f64 = f64::NAN;
        let mut y_5_9657: i64 = 0;
        let mut y_6_9658: f64 = f64::NAN;
        let mut y_7_9659: i64 = 0;
        let mut y_8_9660: f64 = f64::NAN;
        let mut y_9_9661: f64 = f64::NAN;
        let mut a_3_9663: f64 = f64::NAN;
        let mut a_4_9664: f64 = f64::NAN;
        let mut a_5_9665: f64 = f64::NAN;
        let mut a_6_9666: f64 = f64::NAN;
        let mut a_7_9667: f64 = f64::NAN;
        let mut a_8_9668: f64 = f64::NAN;
        let mut a_9_9669: f64 = f64::NAN;
        let mut a_10_9670: f64 = f64::NAN;
        let mut a_11_9671: f64 = f64::NAN;
        let mut a_12_9672: f64 = f64::NAN;
        let mut j_3_9674: i64 = 0;
        k_6785 = self.f_wk_88(&c_6783, &o_6784);
        S_6786 = c_6783.st_.r().sp_abelt_.get();
        g_6787 = self.f_geo_913();
        t_6794 = k_6785.t_.get();
        dt_6795 = k_6785.dt_.get();
        first_6796 = !S_6786.clone().some();
        if !S_6786.clone().some() {
            S_6786 = { let t0 = c_6783.st_.get(); let t1 = { let t2: R<S8> = g_6787.clone(); let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: Ta<f64> = Ta::<f64>::new(12.0); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: f64 = 0.0; let t8: f64 = 1e-9; let t9: f64 = (k_6785.el_.get() + 1e-9); let t10: f64 = 1e-9; let t11: f64 = (20.0 + 1e-9); let t12: f64 = 1e-9; let t13: f64 = 0.5; let t14: f64 = (4.5 + 1e-9); let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 1e-9; let t31: f64 = 1e-9; let t32: f64 = (25.0 + 1e-9); let t33: f64 = (37.0 + 1e-9); let t34: f64 = 1e-9; let t35: f64 = 1e-9; let t36: f64 = 1.0; let t37: f64 = 1e-9; let t38: f64 = 1.0; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: f64 = 99.5; let t42: f64 = 1.5; let t43: f64 = 0.0; let t44: Ta<u8> = Ta::<u8>::new(((128 * 64) as f64)); let t45: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t46: Ta<f64> = Ta::<f64>::new(256.0); let t47: Ta<f64> = Ta::<f64>::new(256.0); let t48: f64 = -99.0; let t49: f64 = -99.0; let t50: Ta<f32> = Ta::<f32>::new(((64 * 3) as f64)); let t51: R<S18> = self.f_pool_940(150); let t52: R<S18> = self.f_pool_940(120); let t53: R<S18> = self.f_pool_940(46); let t54: R<S18> = self.f_pool_940(110); let t55: R<S18> = self.f_pool_940(80); let t56: R<S18> = self.f_pool_940(26); let t57: NMap<Ta<f64>> = <NMap<Ta<f64>>>::of(); let t58: f64 = 1e-9; let t59: f64 = 1e-9; let t60: f64 = 0.0; R::new(S4 { d: [Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t48), Cell::new(t49), Cell::new(t58), Cell::new(t59), Cell::new(t60)], x: Default::default(), g_: JC::new(t2), v_: JC::new(t3), w_: JC::new(t4), vv_: JC::new(t5), bx_: JC::new(t6), ra_: JC::new(t44), rd_: JC::new(t45), rb_: JC::new(t46), rv_: JC::new(t47), sky_: JC::new(t50), pr_: JC::new(t51), pd_: JC::new(t52), ph_: JC::new(t53), ps_: JC::new(t54), pl_: JC::new(t55), psw_: JC::new(t56), LU_: JC::new(t57), Q_: JC::new(<R<S9>>::u()), K_: JC::new(<R<S10>>::u()) }) }; t0.sp_abelt_.set(t1.clone()); t1 };;
        }
        sc_6797 = (if (o_6784.page_.get().some() && !((self.g_IX_6134.dg(o_6784.page_.get())).is_nan())) { self.g_IX_6134.dg(o_6784.page_.get()) } else { ((if (k_6785.wx_.get() == Sym(133)) { (if (k_6785.wind_.get() > ((if (S_6786.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6785.wx_.get() == Sym(134)) { 3 } else { (if (k_6785.wx_.get() == Sym(132)) { 5 } else { (if (k_6785.wx_.get() == Sym(131)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6796 {
            S_6786.v_.r().setif(sc_6797, 1);;
            S_6786.d[0].set(sc_6797);;
        }
        if !same(S_6786.d[0].get(), sc_6797) {
            S_6786.d[1].set(1e-9);;
            S_6786.d[0].set(sc_6797);;
        }
        {  let t61 = S_6786.d[1].get(); let t62 = (t61 + dt_6795); S_6786.d[1].set(t62);  };
        {  let t63 = S_6786.d[2].get(); let t64 = (t63 + self.f_clamp_2_2((k_6785.el_.get() - S_6786.d[2].get()), ((-0.06) * dt_6795), (0.06 * dt_6795))); S_6786.d[2].set(t64);  };
        k_6785.el_.set(S_6786.d[2].get());;
        {  let t65 = S_6786.d[3].get(); let t66 = (t65 + dt_6795); S_6786.d[3].set(t66);  };
        w_6798 = S_6786.w_.get();
        v_6799 = S_6786.vv_.get();
        sum_6800 = 1e-7;
        i_6790 = 0;;
        'l1: while (i_6790 < 12) {
            { let t67 = S_6786.v_.get(); let t68 = i_6790; let t69 = self.f_clamp_2_0((S_6786.v_.r().get(i_6790) + ((((if ((i_6790 as f64) == sc_6797) { 1 } else { (-1) }) as f64) * dt_6795) / 10.0)), 0, 1); t67.set(t68, t69); };
            v_6799.set(i_6790, ((S_6786.v_.r().get(i_6790) * S_6786.v_.r().get(i_6790)) * (3.0 - (2.0 * S_6786.v_.r().get(i_6790)))));;
            sum_6800 = (sum_6800 + v_6799.get(i_6790));;
            i_6790 = i_6790 + 1;
        }
        i_2_9608 = 0;;
        'l2: while (i_2_9608 < 12) {
            w_6798.set(i_2_9608, (v_6799.get(i_2_9608) / sum_6800));;
            i_2_9608 = i_2_9608 + 1;
        }
        D_6801 = self.f_num3_616(&k_6785, 1, 0, 0);
        U_6802 = self.f_num3_616(&k_6785, 0, 1, 0);
        N_6803 = self.f_num3_616(&k_6785, 0, 0, 1);
        dw_6804 = [D_6801, U_6802, N_6803];
        late_6805 = ((S_6786.d[1].get() > 4.0) || first_6796);
        sa_6810 = self.f_col_960(0, &w_6798, dw_6804);
        sb_6811 = self.f_col_960(1, &w_6798, dw_6804);
        sl_6812 = self.f_col_960(2, &w_6798, dw_6804);
        lg_6813 = self.f_col_960(3, &w_6798, dw_6804);
        am_6814 = self.f_col_960(4, &w_6798, dw_6804);
        la_6815 = self.f_col_960(5, &w_6798, dw_6804);
        WH_6816 = [255.0, 252.0, 255.0];
        flat_6817 = self.f_sm_963(&self.g_FLAT_6146, &w_6798);
        fog_6818 = v_6799.get(4);
        dark_6819 = ((U_6802 * 0.8) + N_6803);
        let _ = self.f_eas_962(Sym(131), (self.f_on_964(9, sc_6797, late_6805) as f64), 11.0, 12, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(135), (self.f_on_964(8, sc_6797, late_6805) as f64), 11.0, 11, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(136), (self.f_on_964(7, sc_6797, late_6805) as f64), 12.0, 10, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(137), (self.f_on_964(6, sc_6797, late_6805) as f64), 14.0, 14, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(138), (self.f_on_964(8, sc_6797, late_6805) as f64), 14.0, 9, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(139), self.g_SHUT_6152.getf(sc_6797), 3.0, 4, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(140), self.g_REEL_6151.getf(sc_6797), 7.0, 9, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(141), self.f_clamp_2_0(((dark_6819 * 1.4) + (if ((((sc_6797 == 4.0) || (sc_6797 == 6.0)) || (sc_6797 == 11.0)) || ((sc_6797 == 3.0) && (0 != 0))) { 0.8 } else { 0.0 })), 0, 1), 2.5, 3, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(142), ((if ((sc_6797 == 5.0) || (sc_6797 == 6.0)) { 1 } else { 0 }) as f64), 9.0, 9, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(143), ((if (sc_6797 == 6.0) { 1 } else { 0 }) as f64), 9.0, 7, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(144), ((if (sc_6797 == 7.0) { 1 } else { 0 }) as f64), 9.0, 8, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(145), ((if (sc_6797 == 9.0) { 1 } else { 0 }) as f64), 14.0, 10, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(146), ((if (sc_6797 == 8.0) { 1 } else { 0 }) as f64), 10.0, 9, &S_6786, first_6796, dt_6795);
        let _ = self.f_eas_962(Sym(147), ((if (((sc_6797 == 11.0) || (sc_6797 == 10.0)) || (sc_6797 == 6.0)) { 0 } else { 1 }) as f64), 3.0, 3, &S_6786, first_6796, dt_6795);
        rn_6821 = self.f_eas_962(Sym(148), 1.0, 1.0, 1, &S_6786, first_6796, dt_6795);
        I_6822 = self.f_sm_963(&Arr::<f64>::of(vec![1.0, 1.0, 1.5, 1.0, 0.8, 1.0, 1.0, 1.0, 1.0, 0.8, 0.8, 2.6]), &w_6798);
        {  let t70 = S_6786.d[4].get(); let t71 = (t70 + (dt_6795 * I_6822)); S_6786.d[4].set(t71);  };
        {  let t72 = S_6786.d[5].get(); let t73 = (t72 + (dt_6795 * ((1.0 + (2.0 * v_6799.get(2))) + (2.0 * v_6799.get(11))))); S_6786.d[5].set(t73);  };
        {  let t74 = S_6786.d[8].get(); let t75 = (t74 + (dt_6795 * S_6786.d[11].get())); S_6786.d[8].set(t75);  };
        S_6786.d[9].set((0.5 - (0.5 * m::cos((S_6786.d[8].get() * 0.5)))));;
        S_6786.d[10].set(((S_6786.d[10].get() + ((dt_6795 * 0.16) * S_6786.d[11].get())) % 1.0));;
        S_6786.d[25].set((25.0 + (2.4 * m::sin((S_6786.d[3].get() * 0.11)))));;
        S_6786.d[26].set((37.0 + (1.4 * m::sin(((S_6786.d[3].get() * 0.16) + 1.0)))));;
        if (first_6796 && tr(self.g_PARK_6150.getf(sc_6797))) {
            S_6786.d[7].set(17.0);;
        }
        if !((tr(self.g_PARK_6150.getf(sc_6797)) && (S_6786.d[7].get() >= 17.0)) && (S_6786.d[7].get() < 17.2)) {
            {  let t76 = S_6786.d[7].get(); let t77 = (t76 + dt_6795); S_6786.d[7].set(t77);  };
        }
        if (S_6786.d[7].get() >= 26.0) {
            {  let t78 = S_6786.d[7].get(); let t79 = (t78 - 26.0); S_6786.d[7].set(t79);  };
        }
        self.f_droneAt_956(&S_6786, S_6786.d[7].get());
        {  let t80 = S_6786.d[35].get(); let t81 = (t80 + dt_6795); S_6786.d[35].set(t81);  };
        if (S_6786.d[35].get() >= 6.2) {
            {  let t82 = S_6786.d[35].get(); let t83 = (t82 - 6.2); S_6786.d[35].set(t83);  };
            S_6786.d[36].set(((S_6786.d[36].get() + 1.0) % 12.0));;
        }
        q_6792 = S_6786.d[35].get();;
        fla_6823 = (if (v_6799.get(10) < 0.05) { 0.0 } else { (((self.f_smooth01_150_2(q_6792, 0, 0.35) * (1.0 - self.f_smooth01_150_3(q_6792, 0.6, 1.9))) + ((0.45 * self.f_smooth01_150_3(q_6792, 2.2, 2.5)) * (1.0 - self.f_smooth01_150_3(q_6792, 2.6, 3.6)))) * v_6799.get(10)) });
        ru_6824 = ((self.f_smooth01_150_3(q_6792, 0.5, 0.9) * (1.0 - self.f_smooth01_150_3(q_6792, 1.7, 2.3))) * v_6799.get(10));
        ra_6825 = (60.0 + (26.0 * self.f_hsh_84_1((S_6786.d[36].get() * 3.7))));
        rux_6826 = (if ((i32f(S_6786.d[36].get()) & i32i(1)) != 0) { (ra_6825 + (17.0 * (q_6792 - 0.5))) } else { ((172.0 - ra_6825) - (17.0 * (q_6792 - 0.5))) });
        i_3_9609 = 0;;
        'l3: while (i_3_9609 < 3) {
            x_6788 = (166.0 - ((((S_6786.d[3].get() * 5.2) + ((i_3_9609 * 57) as f64)) + 34.0) % 171.0));;
            S_6786.bx_.r().set(i_3_9609, x_6788);;
            i_3_9609 = i_3_9609 + 1;
        }
        {  let t84 = S_6786.d[6].get(); let t85 = (t84 + dt_6795); S_6786.d[6].set(t85);  };
        nq_6827 = (S_6786.d[6].get() % 47.0);
        nq_2_9653 = (if ((nq_6827 > 25.0) && (nq_6827 < 38.0)) { ((nq_6827 - 25.0) / 13.0) } else { -1.0 });;
        if ((nq_2_9653 >= 0.0) && (nq_2_9653 < 0.02)) {
            S_6786.d[41].set(((if ((sc_6797 == 11.0) || (sc_6797 == 6.0)) { 0 } else { 1 }) as f64));;
        }
        if (nq_2_9653 < 0.0) {
            S_6786.d[41].set((if first_6796 { 0.0 } else { S_6786.d[41].get() }));;
        }
        near_6828 = (if ((nq_2_9653 >= 0.0) && tr(S_6786.d[41].get())) { (self.f_smooth01_150_2(nq_2_9653, 0, 0.3) * (1.0 - self.f_smooth01_150_1(nq_2_9653, 0.6, 1))) } else { 0.0 });
        fl_6829 = (fla_6823 * 0.35);
        amb_6830 = [am_6814[0], am_6814[1], am_6814[2]];
        lgt_6831 = [lg_6813[0], lg_6813[1], lg_6813[2]];
        sS_6832 = self.f_mix_4(sl_6812, WH_6816, (((0.75 * D_6801) + (0.35 * U_6802)) + (0.4 * N_6803)));
        sS2_6833 = self.f_mix_4(am_6814, WH_6816, (((0.42 * D_6801) + (0.2 * U_6802)) + (0.22 * N_6803)));
        vg_6834 = self.f_k3_961([88.0, 240.0, 224.0], [96.0, 255.0, 224.0], [96.0, 255.0, 240.0], D_6801, U_6802, N_6803);
        q_2_9625 = S_6786.sky_.get();;
        y_6789 = 0;;
        'l4: while (y_6789 < 64) {
            a_6793 = ((((i64f(m::floor(((y_6789 as f64) / 4.0))) * 4) + 2) as f64) / 64.0);;
            j_6791 = (if (a_6793 < 0.5) { (a_6793 * 2.0) } else { ((a_6793 - 0.5) * 2.0) });;
            i_4_9610 = 0;;
            'l5: while (i_4_9610 < 3) {
                q_2_9625.set(((y_6789 * 3) + i_4_9610), (if (a_6793 < 0.5) { (vg(&sa_6810, i_4_9610) + ((vg(&sb_6811, i_4_9610) - vg(&sa_6810, i_4_9610)) * j_6791)) } else { (vg(&sb_6811, i_4_9610) + ((vg(&sl_6812, i_4_9610) - vg(&sb_6811, i_4_9610)) * j_6791)) }));;
                i_4_9610 = i_4_9610 + 1;
            }
            y_6789 = y_6789 + 1;
        }
        self.f_skyPx_925(&q_2_9625);
        a_3_9663 = ((N_6803 + (0.4 * U_6802)) * self.f_sm_963(&self.g_STAR_6148, &w_6798));;
        if (a_3_9663 > 0.03) {
            i_5_9611 = 0;;
            'l6: while (i_5_9611 < g_6787.star_.r().len()) {
                q_3_9626 = g_6787.star_.r().get(i_5_9611);;
                self.f_px_20_0(q_3_9626.x_.get(), q_3_9626.y_.get(), (if (q_3_9626.c_.get() > 0.7) { [255.0, 224.0, 184.0] } else { [232.0, 240.0, 255.0] }), (((a_3_9663 * q_3_9626.b_.get()) * (0.8 + (0.2 * m::sin(((t_6794 * 0.8) + q_3_9626.p_.get()))))) * (if ((q_3_9626.x_.get() < 62.0) && (q_3_9626.y_.get() < 18.0)) { 0.5 } else { 1.0 })));
                i_5_9611 = i_5_9611 + 1;
            }
        }
        self.f_lanePx_926(&g_6787, (S_6786.d[4].get() * 0.8), la_6815, self.f_mix_4(la_6815, sb_6811, 0.4), (self.f_sm_963(&self.g_LANE_6145, &w_6798) * (((0.85 * D_6801) + (0.9 * U_6802)) + (0.8 * N_6803))));
        sx_6835 = i64f(m::round((((77.0 * D_6801) + (12.0 * U_6802)) + (4.0 * N_6803))));
        sy_6836 = i64f(m::round((((9.0 * D_6801) + (27.0 * U_6802)) + (88.0 * N_6803))));
        sv_6837 = self.f_sm_963(&self.g_SUNV_6143, &w_6798);
        sr_6838 = (self.f_sm_963(&self.g_RAYV_6144, &w_6798) * (D_6801 + U_6802));
        if (((sv_6837 * (D_6801 + U_6802)) > 0.02) && ((S_6786.d[37].get() != (sx_6835 as f64)) || (S_6786.d[38].get() != (sy_6836 as f64)))) {
            self.f_rayMap_927(&S_6786, sx_6835, sy_6836);
        }
        mx_6839 = Arr::<f64>::of(vec![]);
        i_6_9612 = 0;;
        'l7: while (i_6_9612 < 9) {
            q_4_9627 = self.g_MIDS_6209.get(i_6_9612);;
            let _ = mx_6839.push((170.0 - ((q_4_9627._1_.get() + (S_6786.d[4].get() * q_4_9627._3_.get())) % 200.0)));
            i_6_9612 = i_6_9612 + 1;
        }
        co_6840 = ((S_6786.d[6].get() + 3.0) % 33.0);
        ca_6841 = (if (co_6840 < 7.0) { (co_6840 / 7.0) } else { 1.0 });
        cA_6842 = [((57.0 + (18.0 * ca_6841)) - 2.0), (-12.0 + (26.0 * ca_6841))];
        cB_6843 = [(139.0 - (58.0 * ca_6841)), (26.0 - (10.0 * ca_6841))];
        if (first_6796 || (co_6840 < S_6786.d[34].get())) {
            S_6786.d[33].set(self.g_MEET_6149.getf(sc_6797));;
        }
        S_6786.d[34].set(co_6840);;
        if (sr_6838 > 0.02) {
            let _ = S_6786.rb_.r().fill(999.0, f64::NAN, f64::NAN);
            self.f_block_928(&S_6786, S_6786.d[25].get(), S_6786.d[26].get(), 11.5);
            i_7_9613 = 0;;
            'l8: while (i_7_9613 < 9) {
                self.f_block_928(&S_6786, mx_6839.get(i_7_9613), self.g_MIDS_6209.at(i_7_9613)._2_.get(), (self.g_SPEC_6164.dg(self.g_MIDS_6209.at(i_7_9613)._0_.get())).r_.get());
                i_7_9613 = i_7_9613 + 1;
            }
            if (v_6799.get(1) > 0.3) {
                i_8_9614 = 0;;
                'l9: while (i_8_9614 < 3) {
                    self.f_block_928(&S_6786, S_6786.bx_.r().get(i_8_9614), self.f_pasY_968(S_6786.bx_.r().get(i_8_9614), i_8_9614, &v_6799), 7.0);
                    i_8_9614 = i_8_9614 + 1;
                }
            }
            if ((co_6840 < 7.0) && tr(S_6786.d[33].get())) {
                self.f_block_928(&S_6786, cA_6842[0], cA_6842[1], 5.0);
                self.f_block_928(&S_6786, cB_6843[0], cB_6843[1], 5.0);
            }
            self.f_rayPx_929(&S_6786, self.f_mix_4(lg_6813, self.f_k3_961([255.0, 244.0, 200.0], [255.0, 200.0, 80.0], [255.0, 255.0, 255.0], D_6801, U_6802, N_6803), 0.5), (sr_6838 * ((0.5 * D_6801) + (0.72 * U_6802))), t_6794, (((100.0 * D_6801) + (122.0 * U_6802)) + 60.0));
        }
        if ((sv_6837 * (D_6801 + U_6802)) > 0.02) {
            self.f_aaDisc_622_0(sx_6835, sy_6836, ((6.0 * D_6801) + (7.0 * U_6802)), self.f_k3_961([255.0, 244.0, 192.0], [255.0, 208.0, 96.0], [255.0, 255.0, 255.0], D_6801, U_6802, N_6803), ((0.5 * sv_6837) * (D_6801 + U_6802)));
            self.f_aaDisc_622_0(sx_6835, sy_6836, ((3.4 * D_6801) + (4.4 * U_6802)), self.f_k3_961([255.0, 254.0, 240.0], [255.0, 242.0, 184.0], [255.0, 255.0, 255.0], D_6801, U_6802, N_6803), (sv_6837 * (D_6801 + U_6802)));
        }
        self.f_planetPx_934(&g_6787, &Arr::<[f64; 3]>::of(vec![self.f_k3_961([248.0, 216.0, 168.0], [232.0, 160.0, 112.0], [200.0, 192.0, 240.0], D_6801, U_6802, N_6803), self.f_k3_961([232.0, 168.0, 120.0], [208.0, 112.0, 104.0], [160.0, 152.0, 224.0], D_6801, U_6802, N_6803), self.f_k3_961([255.0, 240.0, 208.0], [255.0, 208.0, 144.0], [232.0, 236.0, 255.0], D_6801, U_6802, N_6803), self.f_k3_961([200.0, 120.0, 104.0], [160.0, 72.0, 104.0], [124.0, 116.0, 200.0], D_6801, U_6802, N_6803)]), self.f_mix_4(sa_6810, am_6814, 0.35), D_6801, N_6803, self.f_sm_963(&self.g_PLV_6147, &w_6798));
        ve_6844 = self.f_sm_963(&self.g_VEIL_6142, &w_6798);
        v5_6845 = Arr::<[f64; 3]>::of(vec![self.f_mix_4(sa_6810, am_6814, 0.3), self.f_mix_4(sa_6810, sb_6811, 0.5), sb_6811, self.f_mix_4(sb_6811, sl_6812, 0.5), self.f_mix_4(sl_6812, WH_6816, (0.15 * D_6801))]);
        q_5_9628 = (w_6798.get(3) + w_6798.get(4));;
        if (q_5_9628 > 0.01) {
            self.f_veilPx_930(&g_6787, (S_6786.d[4].get() * 1.6), (m::min(1.0, (q_5_9628 * 1.3)) * 0.95), &Arr::<[f64; 3]>::of(vec![self.f_mix_4(sa_6810, sb_6811, 0.2), self.f_mix_4(sa_6810, sb_6811, 0.6), sb_6811, self.f_mix_4(sb_6811, sl_6812, 0.4), self.f_mix_4(sb_6811, sl_6812, 0.8)]), 64, 0);
        }
        q_6_9629 = (w_6798.get(5) + w_6798.get(6));;
        if (q_6_9629 > 0.01) {
            self.f_veilPx_930(&g_6787, (S_6786.d[4].get() * 2.2), (m::min(1.0, (q_6_9629 * 1.3)) * 0.92), &Arr::<[f64; 3]>::of(vec![self.f_mix_4(sa_6810, sb_6811, 0.12), self.f_mix_4(sa_6810, sb_6811, 0.36), self.f_mix_4(sa_6810, sb_6811, 0.7), sb_6811, self.f_mix_4(sb_6811, sl_6812, 0.4)]), 64, 1);
        }
        q_7_9630 = ((w_6798.get(8) + (w_6798.get(9) * 0.6)) + (w_6798.get(11) * 0.3));;
        if (q_7_9630 > 0.01) {
            self.f_veilPx_930(&g_6787, (S_6786.d[4].get() * 2.2), (m::min(1.0, (q_7_9630 * 1.3)) * 0.92), &v5_6845, 64, 2);
        }
        if (v_6799.get(3) > 0.02) {
            q_8_9631 = (((S_6786.d[3].get() * 2.4) + 64.0) % 176.0);;
            self.f_rock_967(Sym(149), ((q_8_9631 / 176.0) * 2.55), (156.0 - q_8_9631), (14.0 - ((1.0 - v_6799.get(3)) * 60.0)), <[f64; 3]>::u(), 0.26, 1.0, 1.0, 0.1, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        }
        if (v_6799.get(11) > 0.01) {
            self.f_wallPx_936(&g_6787, (S_6786.d[4].get() * 2.4), v_6799.get(11), &Arr::<[f64; 3]>::of(vec![self.f_mix_4(sa_6810, [32.0, 16.0, 40.0], 0.42), self.f_mix_4(sa_6810, [32.0, 16.0, 40.0], 0.18), self.f_mix_4(sa_6810, sb_6811, 0.35), self.f_mix_4(sb_6811, sl_6812, 0.22)]));
        }
        if (v_6799.get(10) > 0.01) {
            T5_6846 = self.g_CLC_6173.clone().map(|b0_: Arr<[f64; 3]>, b1_: i64| -> [f64; 3] { let mut r_6894: Arr<[f64; 3]> = b0_;         return (if r_6894.clone().some() { self.f_k3_961(r_6894.get(0), r_6894.get(1), r_6894.get(2), D_6801, U_6802, N_6803) } else { <[f64; 3]>::u() });
 });
            q_9_9632 = self.f_k3_961([255.0, 253.0, 240.0], [255.0, 240.0, 200.0], [232.0, 236.0, 255.0], D_6801, U_6802, N_6803);;
            i_9_9615 = 0;;
            'l10: while (i_9_9615 < 2) {
                self.g_CLOUDS_6172.at(i_9_9615).gi_.set((if (i_9_9615 != 0) { 0.0 } else { (S_6786.d[36].get() % 4.0) }));;
                self.f_cloudPx_935(&g_6787.nz_.get(), &self.g_CLOUDS_6172.get(i_9_9615), i64f(m::round(((1.0 - v_6799.get(10)) * ((if (i_9_9615 != 0) { 42 } else { 74 }) as f64)))), v_6799.get(10), &T5_6846, (fla_6823 * (if (i_9_9615 != 0) { 0.7 } else { 1.0 })), q_9_9632, rux_6826, (ru_6824 * 0.9));
                i_9_9615 = i_9_9615 + 1;
            }
            x_3_9645 = 0;;
            'l11: while (x_3_9645 < 26) {
                y_2_9654 = 0;;
                'l12: while (y_2_9654 < 9) {
                    if (g_6787.nz_.r().get((i32i(i32i(((i32i(y_2_9654) >> (1 & 31)) + 9)) << (8 & 31)) + (i32i((((x_3_9645 * 5) + (y_2_9654 * 3)) + (i32f((S_6786.d[3].get() * 4.0)) | i32i(0)))) & i32i(255)))) > 0.42) {
                        self.f_px_20_2((((68 + x_3_9645) as f64) - ((y_2_9654 as f64) * 0.8)), (25 + y_2_9654), T5_6846.get(2), (((v_6799.get(10) * v_6799.get(10)) * 0.42) * (1.0 - ((y_2_9654 as f64) / 9.0))));
                    }
                    y_2_9654 = y_2_9654 + 1;
                }
                x_3_9645 = x_3_9645 + 1;
            }
        }
        if (S_6786.d[23].get() > 0.005) {
            self.f_cometPx_957(&g_6787, S_6786.d[3].get(), ((74.0 + ((1.0 - S_6786.d[23].get()) * 74.0)) - (3.0 * m::sin((S_6786.d[3].get() * 0.07)))), 15.0, 58, 0.3, self.f_mix_4(la_6815, WH_6816, 0.6), WH_6816, 0.95);
        }
        if (S_6786.d[24].get() > 0.005) {
            self.f_dirty_969(sl_6812, WH_6816, sa_6810, am_6814, &S_6786);
        }
        q_10_9633 = ((S_6786.d[6].get() + 27.0) % 41.0);;
        if (q_10_9633 < 15.0) {
            self.f_cometPx_957(&g_6787, S_6786.d[3].get(), (134.0 - (q_10_9633 * 13.0)), (4.0 + (q_10_9633 * 1.5)), 26, 0.13, self.f_mix_4(lg_6813, self.f_k3_961([224.0, 248.0, 255.0], [255.0, 232.0, 192.0], [176.0, 240.0, 255.0], D_6801, U_6802, N_6803), 0.7), WH_6816, ((self.f_sm_963(&Arr::<f64>::of(vec![1.0, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.0]), &w_6798) * (((0.7 * D_6801) + U_6802) + N_6803)) * 0.95));
        }
        cr_6847 = Arr::<[f64; 3]>::of(vec![self.f_mix_4(am_6814, la_6815, 0.2), self.f_mix_4(lg_6813, la_6815, 0.4)]);
        i_10_9616 = 0;;
        'l13: while (i_10_9616 < 44) {
            'c13: {
                x_4_9646 = (((((self.f_hsh_84_1(((i_10_9616 as f64) * 3.3)) * 190.0) + 190.0) - ((S_6786.d[4].get() * (0.5 + (0.9 * self.f_hsh_84_1(((i_10_9616 as f64) * 1.9))))) % 190.0)) % 190.0) - 20.0);;
                y_3_9655 = (((34.0 - ((x_4_9646 - 64.0) * 0.2)) - (3.0 * m::sin((x_4_9646 * 0.045)))) + ((self.f_hsh_84_1(((i_10_9616 as f64) * 7.7)) - 0.5) * 26.0));;
                if ((x_4_9646 < 62.0) && (y_3_9655 < 19.0)) {
                    break 'c13;
                }
                a_4_9664 = ((1.0 - (0.8 * fog_6818)) * (if ((i_10_9616 % 4) != 0) { 0.75 } else { 1.0 }));;
                self.f_px_20_0(x_4_9646, y_3_9655, cr_6847.get(0), a_4_9664);
                if ((i_10_9616 % 4) == 0) {
                    self.f_rect_23_0(x_4_9646, y_3_9655, 2, 2, cr_6847.get(0), a_4_9664);
                    self.f_px_20_0(x_4_9646, y_3_9655, cr_6847.get(1), a_4_9664);
                    self.f_px_20_0((x_4_9646 + 1.0), (y_3_9655 - 0.2), cr_6847.get(1), a_4_9664);
                }
            }
            i_10_9616 = i_10_9616 + 1;
        }
        if tr(S_6786.d[33].get()) {
            if (co_6840 < 7.0) {
                self.f_rock_967(Sym(150), (S_6786.d[3].get() * 0.5), cA_6842[0], cA_6842[1], [240.0, 160.0, 96.0], 0.12, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                self.f_rock_967(Sym(151), (S_6786.d[3].get() * (-0.6)), cB_6843[0], cB_6843[1], [192.0, 160.0, 240.0], 0.12, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
            } else {
                if (co_6840 < 19.0) {
                    self.f_smash_970((co_6840 - 7.0), &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                }
            }
        }
        i_11_9617 = 8;;
        'l14: while (i_11_9617 >= 0) {
            q_11_9634 = self.g_MIDS_6209.get(i_11_9617);;
            y_4_9656 = (q_11_9634._2_.get() + (1.5 * m::sin(((S_6786.d[3].get() * 0.1) + ((i_11_9617 * 2) as f64)))));;
            if (v_6799.get(2) > 0.03) {
                self.f_tailPx_939(&g_6787, (S_6786.d[3].get() + ((i_11_9617 * 9) as f64)), mx_6839.get(i_11_9617), y_4_9656, ((self.g_SPEC_6164.dg(q_11_9634._0_.get())).r_.get() * 0.8), v_6799.get(2), self.f_mix_4(la_6815, WH_6816, 0.3));
            }
            self.f_rock_967(q_11_9634._0_.get(), ((S_6786.d[3].get() * q_11_9634._4_.get()) * (1.0 + v_6799.get(11))), mx_6839.get(i_11_9617), y_4_9656, { let t87 = q_11_9634._7_.get(); if t87.some() { t87 } else { <[f64; 3]>::u() } }, self.f_clamp_2_3(((((1.0 - q_11_9634._5_.get()) * 0.5) + (fog_6818 * (0.62 - (0.3 * q_11_9634._5_.get())))) + (0.12 * ve_6844)), 0, 0.96), (1.0 - (0.18 * fog_6818)), 1.0, (flat_6817 * (1.0 - (0.85 * fog_6818))), &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
            i_11_9617 = i_11_9617 - 1;
        }
        if (v_6799.get(1) > 0.02) {
            i_12_9618 = 0;;
            'l15: while (i_12_9618 < 3) {
                self.f_rock_967((Arr::<Sym>::of(vec![Sym(155), Sym(156), Sym(152)])).get(i_12_9618), ((S_6786.d[3].get() * vg(&([0.13, (-0.17), 0.2]), i_12_9618)) + (i_12_9618 as f64)), S_6786.bx_.r().get(i_12_9618), self.f_pasY_968(S_6786.bx_.r().get(i_12_9618), i_12_9618, &v_6799), (Arr::<[f64; 3]>::of(vec![[184.0, 136.0, 192.0], [224.0, 152.0, 104.0], [128.0, 168.0, 200.0]])).get(i_12_9618), 0.05, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                i_12_9618 = i_12_9618 + 1;
            }
        }
        if (fog_6818 > 0.02) {
            q_12_9635 = ((S_6786.d[3].get() + 16.0) % 60.0);;
            x_5_9647 = (142.0 - (q_12_9635 * 2.9));;
            if (x_5_9647 > -44.0) {
                self.f_ghost_971(x_5_9647, fog_6818, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
            }
            self.f_hazePx_931(&g_6787, 0, 128, 0, 64, (fog_6818 * ((0.62 - (0.12 * U_6802)) - (0.2 * N_6803))), (S_6786.d[4].get() * 3.0), self.f_mix_4(sl_6812, WH_6816, (0.15 * D_6801)), 11, 0.35);
        }
        if (S_6786.d[20].get() > 0.005) {
            q_13_9636 = self.f_smooth01_150_0(S_6786.d[20].get(), 0, 1);;
            a_5_9665 = self.f_smooth01_150_0(S_6786.d[21].get(), 0, 1);;
            if (a_5_9665 > 0.01) {
                self.f_rock_967(Sym(144), ((S_6786.d[3].get() * 0.02) + 0.5), (100.0 + (11.0 * a_5_9665)), ((4.0 - ((1.0 - q_13_9636) * 30.0)) - ((1.0 - a_5_9665) * 4.0)), [192.0, 140.0, 148.0], 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
            }
            self.f_rock_967(Sym(158), (S_6786.d[3].get() * 0.022), (86.0 - (11.0 * a_5_9665)), (3.0 - ((1.0 - q_13_9636) * 30.0)), [164.0, 140.0, 184.0], 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        }
        if (S_6786.d[22].get() > 0.005) {
            q_14_9637 = self.f_smooth01_150_0(S_6786.d[22].get(), 0, 1);;
            i_13_9619 = 0;;
            'l16: while (i_13_9619 < 7) {
                a_6_9666 = vg(&([58.0, 66.0, 71.0, 98.0, 104.0, 112.0, 120.0]), i_13_9619);;
                self.f_rock_967((if ((i32i(i_13_9619) & i32i(1)) != 0) { Sym(153) } else { Sym(154) }), ((S_6786.d[3].get() * (0.3 + (0.2 * self.f_hsh_84_0(i_13_9619)))) + (i_13_9619 as f64)), (a_6_9666 + (1.5 * m::sin(((S_6786.d[3].get() * 0.2) + (i_13_9619 as f64))))), (vg(&([6.0, 11.0, 4.0, 5.0, 12.0, 6.0, 11.0]), i_13_9619) - ((1.0 - q_14_9637) * 30.0)), [216.0, 244.0, 255.0], 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
                i_13_9619 = i_13_9619 + 1;
            }
            self.f_rock_967(Sym(144), (S_6786.d[3].get() * 0.03), 85.0, (4.0 - ((1.0 - q_14_9637) * 30.0)), <[f64; 3]>::u(), 0.0, f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        }
        gc_6854 = self.f_k3_961([244.0, 240.0, 232.0], [248.0, 216.0, 200.0], [200.0, 220.0, 255.0], D_6801, U_6802, N_6803);
        gd_6855 = self.f_k3_961([156.0, 176.0, 204.0], [160.0, 140.0, 180.0], [120.0, 148.0, 204.0], D_6801, U_6802, N_6803);
        pc_6856 = self.f_k3_961([232.0, 240.0, 220.0], [232.0, 220.0, 160.0], [168.0, 232.0, 212.0], D_6801, U_6802, N_6803);
        pd_6857 = self.f_k3_961([136.0, 172.0, 160.0], [140.0, 156.0, 128.0], [92.0, 156.0, 152.0], D_6801, U_6802, N_6803);
        wr_6858 = ((v_6799.get(5) > 0.01) || (sc_6797 == 5.0));
        wd_6859 = ((v_6799.get(6) > 0.01) || (sc_6797 == 6.0));
        wh_6860 = ((v_6799.get(7) > 0.01) || (sc_6797 == 7.0));
        ws_6861 = ((v_6799.get(9) > 0.01) || (sc_6797 == 9.0));
        wl_6862 = ((v_6799.get(8) > 0.01) || (sc_6797 == 8.0));
        ramp_6863 = (if first_6796 { 1.0 } else { self.f_smooth01_150_0(S_6786.d[1].get(), 3, 12) });
        sno_6864 = self.f_k3_961([255.0, 255.0, 255.0], [255.0, 244.0, 240.0], [232.0, 244.0, 255.0], D_6801, U_6802, N_6803);
        slc_6865 = self.f_k3_961([238.0, 244.0, 244.0], [236.0, 216.0, 208.0], [192.0, 204.0, 220.0], D_6801, U_6802, N_6803);
        sld_6866 = self.f_k3_961([140.0, 156.0, 172.0], [132.0, 120.0, 144.0], [104.0, 120.0, 160.0], D_6801, U_6802, N_6803);
        if first_6796 {
            i_14_9620 = 0;;
            'l17: while (i_14_9620 < 1) {
                self.f_gritPx_943(&S_6786, 0.0, ((if (sc_6797 == 5.0) { 1 } else { 0 }) as f64), 0, gd_6855, gc_6854, true, false);
                self.f_gritPx_943(&S_6786, 0.0, ((if (sc_6797 == 6.0) { 1 } else { 0 }) as f64), 1, pd_6857, pc_6856, true, false);
                self.f_hailPx_944(&S_6786, 0.0, ((if (sc_6797 == 7.0) { 1 } else { 0 }) as f64), sno_6864, gd_6855, true);
                self.f_flakePx_945(&S_6786, 0.0, ((if (sc_6797 == 9.0) { 1 } else { 0 }) as f64), 0, sno_6864, sno_6864, true, false);
                self.f_flakePx_945(&S_6786, 0.0, ((if (sc_6797 == 8.0) { 1 } else { 0 }) as f64), 1, slc_6865, sld_6866, true, false);
                j_3_9674 = 0;;
                'l18: while (j_3_9674 < 26) {
                    let _ = self.f_tick_941(&S_6786.psw_.get(), j_3_9674, 0.0, 0.0, (sc_6797 == 11.0), true);
                    j_3_9674 = j_3_9674 + 1;
                }
                i_14_9620 = i_14_9620 + 1;
            }
        }
        if wr_6858 {
            self.f_gritPx_943(&S_6786, dt_6795, (if (sc_6797 == 5.0) { ramp_6863 } else { 0.0 }), 0, gd_6855, gc_6854, false, false);
        }
        if wd_6859 {
            self.f_gritPx_943(&S_6786, dt_6795, (if (sc_6797 == 6.0) { ramp_6863 } else { 0.0 }), 1, pd_6857, pc_6856, false, false);
        }
        if ws_6861 {
            self.f_flakePx_945(&S_6786, dt_6795, (if (sc_6797 == 9.0) { ramp_6863 } else { 0.0 }), 0, sno_6864, sno_6864, false, false);
        }
        if wl_6862 {
            self.f_flakePx_945(&S_6786, dt_6795, (if (sc_6797 == 8.0) { ramp_6863 } else { 0.0 }), 1, slc_6865, sld_6866, false, false);
        }
        if (v_6799.get(2) > 0.03) {
            self.f_tailPx_939(&g_6787, S_6786.d[3].get(), S_6786.d[25].get(), S_6786.d[26].get(), 11.0, v_6799.get(2), self.f_mix_4(la_6815, WH_6816, 0.35));
        }
        self.f_rock_967(Sym(159), ((S_6786.d[3].get() * 0.17) + 0.25), S_6786.d[25].get(), S_6786.d[26].get(), <[f64; 3]>::u(), ((fog_6818 * 0.36) + (0.08 * ve_6844)), f64::NAN, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        if (dark_6819 > 0.05) {
            a_7_9667 = ((dark_6819 * (1.0 - (fog_6818 * 0.5))) * (0.24 + (0.05 * m::sin((S_6786.d[3].get() * 0.9)))));;
            y_5_9657 = (-17);;
            'l19: while (y_5_9657 <= 17) {
                x_6_9648 = (-17);;
                'l20: while (x_6_9648 <= 17) {
                    q_15_9638 = m::sqrt((((x_6_9648 * x_6_9648) + (y_5_9657 * y_5_9657)) as f64));;
                    if ((q_15_9638 > 12.5) && (q_15_9638 < 17.0)) {
                        self.f_px_20_0((S_6786.d[25].get() + (x_6_9648 as f64)), (S_6786.d[26].get() + (y_5_9657 as f64)), vg_6834, (a_7_9667 * (1.0 - ((q_15_9638 - 12.0) / 5.0))));
                    }
                    x_6_9648 = x_6_9648 + 1;
                }
                y_5_9657 = y_5_9657 + 1;
            }
        }
        q_16_9639 = ((((w_6798.get(6) * 0.8) + (w_6798.get(4) * 0.5)) + (w_6798.get(2) * 0.35)) * (1.0 - (0.3 * U_6802)));;
        A_6867 = self.f_mix_4(self.f_k3_961(self.g_KIN_6165.d[11].get(), [244.0, 140.0, 112.0], [196.0, 156.0, 244.0], D_6801, U_6802, N_6803), self.f_k3_961([244.0, 156.0, 172.0], [240.0, 140.0, 148.0], [216.0, 164.0, 248.0], D_6801, U_6802, N_6803), m::min(1.0, q_16_9639));
        Q_6868 = { let t88 = S_6786.Q_.get(); if t88.some() { t88 } else { {  let t89 = R::new(S9 { D_: Cell::new(f64::NAN), U_: Cell::new(f64::NAN), N_: Cell::new(f64::NAN), A_: JC::new(<Arr<f64>>::u()), M_: JC::new(<Arr<f64>>::u()), snow_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), hail_: Cell::new(f64::NAN), gr_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), la_: Cell::new(f64::NAN), lc_: Cell::new(<[f64; 3]>::u()), w0_: Cell::new(<[f64; 3]>::u()), w1_: Cell::new(<[f64; 3]>::u()), g0_: Cell::new(<[f64; 3]>::u()), g1_: Cell::new(<[f64; 3]>::u()), s0_: Cell::new(<[f64; 3]>::u()), s1_: Cell::new(<[f64; 3]>::u()), flat_: Cell::new(f64::NAN) }); S_6786.Q_.set(t89.clone()); t89 } } };
        Q_6868.D_.set(D_6801);;
        Q_6868.U_.set(U_6802);;
        Q_6868.N_.set(N_6803);;
        Q_6868.A_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));;
        Q_6868.M_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));;
        i_15_9621 = 0;;
        'l21: while (i_15_9621 < 3) {
            a_8_9668 = ((vg(&amb_6830, i_15_9621) * (0.42 + ((0.58 * vg(&A_6867, i_15_9621)) / 255.0))) * (0.8 - (0.1 * N_6803)));;
            q_17_9640 = (((vg(&lgt_6831, i_15_9621) * (0.1 + ((0.95 * vg(&A_6867, i_15_9621)) / 255.0))) * (1.0 - (0.08 * N_6803))) + (fl_6829 * 60.0));;
            Q_6868.A_.r().set(i_15_9621, a_8_9668);;
            Q_6868.M_.r().set(i_15_9621, (q_17_9640 - a_8_9668));;
            if (fog_6818 > 0.01) {
                { let t90 = Q_6868.A_.get(); let t91 = i_15_9621; let t92 = t90.get(t91); let t93 = (t92 + ((((vg(&sl_6812, i_15_9621) * 0.8) - Q_6868.A_.r().get(i_15_9621)) * fog_6818) * (0.45 - (0.2 * N_6803)))); t90.set(t91, t93);  };
                { let t94 = Q_6868.M_.get(); let t95 = i_15_9621; let t96 = t94.get(t95); let t97 = (t96 * (1.0 - ((0.5 - (0.35 * N_6803)) * fog_6818))); t94.set(t95, t97);  };
            }
            i_15_9621 = i_15_9621 + 1;
        }
        Q_6868.snow_.set(S_6786.d[15].get());;
        Q_6868.slu_.set(S_6786.d[16].get());;
        Q_6868.hail_.set(S_6786.d[17].get());;
        Q_6868.gr_.set(S_6786.d[18].get());;
        Q_6868.sh_.set((v_6799.get(1) * 0.95));;
        Q_6868.sx_.set(((((-((13.0 + (6.0 * m::sin((S_6786.d[3].get() * 0.09)))))) * D_6801) - (24.0 * U_6802)) + (9.0 * N_6803)));;
        Q_6868.sy_.set(((((-((3.0 + (1.5 * m::cos((S_6786.d[3].get() * 0.09)))))) * D_6801) - (2.0 * U_6802)) - (3.0 * N_6803)));;
        Q_6868.la_.set((S_6786.d[13].get() * ((((0.12 * D_6801) + (0.42 * U_6802)) + (0.62 * N_6803)) + (0.1 * fog_6818))));;
        Q_6868.lc_.set([255.0, 214.0, 140.0]);;
        Q_6868.w0_.set(sS_6832);;
        Q_6868.w1_.set(sS2_6833);;
        {  let t98 = self.f_mix_4(pc_6856, am_6814, 0.2); Q_6868.g0_.set(t98); };
        Q_6868.g1_.set(pd_6857);;
        {  let t99 = self.f_mix_4(slc_6865, am_6814, 0.1); Q_6868.s0_.set(t99); };
        Q_6868.s1_.set(sld_6866);;
        Q_6868.flat_.set(flat_6817);;
        K_6869 = { let t100 = S_6786.K_.get(); if t100.some() { t100 } else { {  let t101 = R::new(S10 { d: [Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u())], x: Default::default(), ord: Ord_::of(vec![]), dx_: Cell::new(f64::NAN) }); S_6786.K_.set(t101.clone()); t101 } } };
        K_6869.dx_.set((((0.7 * D_6801) + (0.95 * U_6802)) - (0.6 * N_6803)));;
        {  let t102 = self.f_tn_973([255.0, 255.0, 255.0], 1.0, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[0].set(t102); };
        {  let t103 = self.f_tn_973([240.0, 236.0, 244.0], 0.75, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[1].set(t103); };
        {  let t104 = self.f_tn_973([220.0, 216.0, 236.0], 0.4, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[2].set(t104); };
        {  let t105 = self.f_tn_973([176.0, 168.0, 204.0], 0.15, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[3].set(t105); };
        {  let t106 = self.f_tn_973([168.0, 176.0, 200.0], 0.7, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[4].set(t106); };
        {  let t107 = self.f_tn_973([120.0, 132.0, 168.0], 0.4, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[5].set(t107); };
        {  let t108 = self.f_tn_973([72.0, 80.0, 120.0], 0.2, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[6].set(t108); };
        {  let t109 = self.f_tn_973([255.0, 160.0, 48.0], 1.0, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[7].set(t109); };
        {  let t110 = self.f_tn_973([240.0, 112.0, 40.0], 0.6, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[8].set(t110); };
        {  let t111 = self.f_tn_973([168.0, 72.0, 64.0], 0.3, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[9].set(t111); };
        {  let t112 = self.f_tn_973([255.0, 224.0, 80.0], 1.0, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[10].set(t112); };
        {  let t113 = self.f_tn_973([232.0, 160.0, 48.0], 0.5, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[11].set(t113); };
        {  let t114 = self.f_tn_973([96.0, 72.0, 104.0], 0.1, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[12].set(t114); };
        {  let t115 = self.f_tn_973([200.0, 248.0, 255.0], 1.0, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[13].set(t115); };
        {  let t116 = self.f_tn_973([136.0, 220.0, 236.0], 0.8, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[14].set(t116); };
        {  let t117 = self.f_tn_973([88.0, 184.0, 216.0], 0.5, amb_6830, lgt_6831, flat_6817, fl_6829); K_6869.d[15].set(t117); };
        {  let t118 = self.f_C_1([255.0, 216.0, 128.0]); K_6869.d[16].set(t118); };
        {  let t119 = self.f_C_1([255.0, 248.0, 208.0]); K_6869.d[17].set(t119); };
        {  let t120 = self.f_mix_4(self.f_tn_973([64.0, 216.0, 208.0], 1.0, amb_6830, lgt_6831, flat_6817, fl_6829), vg_6834, 0.7); K_6869.d[18].set(t120); };
        {  let t121 = self.f_mix_4(K_6869.d[18].get(), WH_6816, 0.7); K_6869.d[19].set(t121); };
        {  let t122 = self.f_mix_4(K_6869.d[18].get(), am_6814, 0.45); K_6869.d[20].set(t122); };
        if (v_6799.get(2) > 0.02) {
            self.f_plasmaPx_938(&g_6787, S_6786.d[3].get(), v_6799.get(2), self.f_k3_961([80.0, 232.0, 176.0], [160.0, 255.0, 144.0], [80.0, 255.0, 184.0], D_6801, U_6802, N_6803), self.f_k3_961([232.0, 160.0, 240.0], [255.0, 144.0, 176.0], [176.0, 112.0, 255.0], D_6801, U_6802, N_6803), (((0.62 * D_6801) + (0.8 * U_6802)) + (0.8 * N_6803)));
        }
        if (fog_6818 > 0.02) {
            q_18_9641 = self.f_mix_4(sb_6811, sl_6812, 0.6);;
            let t123 = K_6869.clone();
            'l22: for k_ in t123.ord.keys(&[Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(160), Sym(161), Sym(179), Sym(180), Sym(181)]) {
                let on_ = match k_ { Sym(162) => !t123.dx_.get().is_nan(), _ => t123.dg(k_).some() };
                if !on_ { continue; }
                i_16_9622 = k_;
                    if (3 != 0) {
                        { let t124 = i_16_9622; let t125 = self.f_mix_4(K_6869.dg(i_16_9622), q_18_9641, (fog_6818 * (if ((i_16_9622 == Sym(160)) || (i_16_9622 == Sym(161))) { 0.1 } else { 0.3 }))); K_6869.ds(t124, t125); };
                    }
            }
        }
        q_19_9642 = self.f_smooth01_150_0(S_6786.d[14].get(), 0, 1);;
        a_9_9669 = m::sin((S_6786.d[5].get() * 0.45));;
        x_7_9649 = ((112.0 + (a_9_9669 * (1.5 + (2.0 * v_6799.get(2))))) + (v_6799.get(2) * 4.0));;
        y_6_9658 = (((16.0 + (0.9 * m::sin((S_6786.d[5].get() * 0.6)))) + (q_19_9642 * 19.0)) - (v_6799.get(2) * 1.5));;
        if (q_19_9642 < 0.99) {
            self.f_bargePx_953(&S_6786, &g_6787, &K_6869, x_7_9649, y_6_9658, (a_9_9669 + (v_6799.get(2) * 0.5)));
        }
        self.f_giantPx_933(&g_6787, &S_6786, &Q_6868);
        self.f_crystals_952(&g_6787, S_6786.d[3].get(), &K_6869, (((0.35 * D_6801) + (0.8 * U_6802)) + N_6803));
        self.f_rect_23_4(81, 24, 1, 5, K_6869.d[3].get(), f64::NAN);
        self.f_hl_24_0(79, 28, 5, K_6869.d[5].get(), f64::NAN);
        self.f_hl_24_0(80, 23, 4, K_6869.d[2].get(), f64::NAN);
        self.f_hl_24_0(79, 22, 5, K_6869.d[1].get(), f64::NAN);
        self.f_px_20_1(78, 21, K_6869.d[0].get(), f64::NAN);
        self.f_px_20_1(79, 21, K_6869.d[0].get(), f64::NAN);
        self.f_px_20_1(83, 21, K_6869.d[0].get(), f64::NAN);
        self.f_px_20_1(84, 21, K_6869.d[1].get(), f64::NAN);
        self.f_px_20_1(81, 20, (if ((S_6786.d[3].get() % 2.4) < 1.2) { [255.0, 96.0, 80.0] } else { K_6869.d[9].get() }), f64::NAN);
        self.f_px_20_1(81, 21, K_6869.d[5].get(), f64::NAN);
        if (S_6786.d[19].get() > 0.03) {
            self.f_iciPx_947(&g_6787, S_6786.d[19].get(), slc_6865, self.f_mix_4(slc_6865, sld_6866, 0.5));
        }
        if ((S_6786.d[18].get() > 0.04) || (v_6799.get(6) > 0.3)) {
            self.f_spillPx_946(S_6786.d[3].get(), m::min(1.0, (v_6799.get(6) * 1.2)), pd_6857, pc_6856);
        }
        self.f_minePx_950(&S_6786, &g_6787, &K_6869, t_6794);
        self.f_caps_974(&S_6786, sS2_6833, sS_6832, slc_6865, &g_6787, pc_6856, pd_6857, &Q_6868);
        if (v_6799.get(10) > 0.05) {
            a_10_9670 = (v_6799.get(10) * (0.5 + (0.3 * m::sin((S_6786.d[3].get() * 2.2)))));;
            (Arr::<[f64; 2]>::of(vec![[102.0, 28.0], [81.0, 19.0], [120.0, 40.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6949: [f64; 2] = b0_;         y_7_9659 = (-2);;
        'l23: while (y_7_9659 <= 2) {
            x_8_9650 = (-2);;
            'l24: while (x_8_9650 <= 2) {
                if (((x_8_9650 * x_8_9650) + (y_7_9659 * y_7_9659)) < 6) {
                    self.f_px_20_0((q_6949[0] + (x_8_9650 as f64)), (q_6949[1] + (y_7_9659 as f64)), [200.0, 184.0, 255.0], (a_10_9670 * (if ((x_8_9650 != 0) || (y_7_9659 != 0)) { (0.45 * (1.0 - ((((x_8_9650 * x_8_9650) + (y_7_9659 * y_7_9659)) as f64) / 6.5))) } else { 1.0 })));
                }
                x_8_9650 = x_8_9650 + 1;
            }
            y_7_9659 = y_7_9659 + 1;
        }
 });
        }
        if tr(S_6786.d[32].get()) {
            i_17_9623 = 0;;
            'l25: while (i_17_9623 < 5) {
                a_11_9671 = (((S_6786.d[3].get() * 2.0) + ((i_17_9623 as f64) * 0.21)) % 1.0);;
                self.f_px_20_0(((S_6786.d[25].get() + 12.0) + ((a_11_9671 * 4.0) * m::sin(((i_17_9623 as f64) * 2.2)))), ((S_6786.d[26].get() - 1.0) + ((a_11_9671 * 6.0) * m::cos(((i_17_9623 as f64) * 1.7)))), (if (a_11_9671 < 0.5) { [255.0, 255.0, 255.0] } else { [160.0, 255.0, 240.0] }), f64::NAN);
                i_17_9623 = i_17_9623 + 1;
            }
        }
        self.f_dronePx_955(S_6786.d[27].get(), S_6786.d[28].get(), &K_6869, { let t126 = S_6786.d[29].get(); if tr(t126) { ((S_6786.d[7].get() > 3.6) as i64 as f64) } else { t126 } }, S_6786.d[30].get(), S_6786.d[31].get(), dark_6819);
        a_12_9672 = m::max(((N_6803 * 0.8) * (1.0 - ve_6844)), (fog_6818 * 0.9));;
        if (a_12_9672 > 0.03) {
            self.f_beam_977(a_12_9672, &S_6786, D_6801, U_6802, N_6803);
        }
        if wr_6858 {
            self.f_gritPx_943(&S_6786, dt_6795, 0.0, 0, gd_6855, gc_6854, false, true);
        }
        if wd_6859 {
            self.f_gritPx_943(&S_6786, dt_6795, 0.0, 1, pd_6857, pc_6856, false, true);
        }
        if wh_6860 {
            self.f_hailPx_944(&S_6786, dt_6795, (if (sc_6797 == 7.0) { ramp_6863 } else { 0.0 }), sno_6864, gd_6855, false);
        }
        if ws_6861 {
            self.f_flakePx_945(&S_6786, dt_6795, 0.0, 0, sno_6864, sno_6864, false, true);
        }
        if wl_6862 {
            self.f_flakePx_945(&S_6786, dt_6795, 0.0, 1, slc_6865, sld_6866, false, true);
        }
        if (v_6799.get(2) > 0.03) {
            self.f_streamPx_937(&g_6787, (S_6786.d[3].get() * 1.5), v_6799.get(2), self.f_mix_4(la_6815, WH_6816, 0.35), WH_6816);
        }
        if ((v_6799.get(11) > 0.01) || (sc_6797 == 11.0)) {
            self.f_swarm_978(&S_6786, D_6801, U_6802, N_6803, dt_6795, sc_6797, ramp_6863, &g_6787, flat_6817, amb_6830, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812);
        }
        if (fog_6818 > 0.02) {
            self.f_hazePx_931(&g_6787, 0, 128, 22, 64, (fog_6818 * ((0.42 - (0.1 * U_6802)) - (0.16 * N_6803))), ((S_6786.d[4].get() * 6.0) + 70.0), self.f_mix_4(sl_6812, WH_6816, (0.2 * D_6801)), 37, 0.15);
        }
        q_20_9643 = self.f_mix_4(la_6815, WH_6816, 0.4);;
        i_18_9624 = 0;;
        'l26: while (i_18_9624 < 16) {
            'c26: {
                x_9_9651 = (((((self.f_hsh_84_1(((i_18_9624 as f64) * 5.9)) * 150.0) + 150.0) - ((S_6786.d[4].get() * (5.0 + (4.0 * self.f_hsh_84_0(i_18_9624)))) % 150.0)) % 150.0) - 10.0);;
                y_8_9660 = ((20.0 + (42.0 * self.f_hsh_84_1(((i_18_9624 as f64) * 2.7)))) + (2.0 * m::sin(((S_6786.d[3].get() * 0.3) + (i_18_9624 as f64)))));;
                if ((y_8_9660 > 52.0) && (x_9_9651 < 54.0)) {
                    break 'c26;
                }
                self.f_px_20_0(x_9_9651, y_8_9660, q_20_9643, 0.7);
            }
            i_18_9624 = i_18_9624 + 1;
        }
        if ((nq_2_9653 >= 0.0) && tr(S_6786.d[41].get())) {
            self.f_dim_979((1.0 - (0.2 * near_6828)));
            x_10_9652 = (-36.0 + (78.0 * nq_2_9653));;
            y_9_9661 = (46.0 + ((60.0 * nq_2_9653) * nq_2_9653));;
            self.f_rock_967(Sym(182), (nq_2_9653 * 1.45), x_10_9652, y_9_9661, <[f64; 3]>::u(), 0.0, 0.78, f64::NAN, f64::NAN, &g_6787, flat_6817, &S_6786, amb_6830, N_6803, lgt_6831, vg_6834, sS_6832, sS2_6833, sb_6811, sl_6812, D_6801, U_6802);
        }
    }

    fn f___frame_981(&self, op_6968: f64, t_6969: f64, dt_6970: f64, tod_6971: Sym, wx_6972: Sym, wind_6973: f64, page_6974: Sym, haze_6975: f64, lights_6976: bool, k_6977: f64, tt_6978: f64, p_6979: f64) {
        let mut o_6980: R<S0> = <R<S0>>::u();
        if (op_6968 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), sp_abelt_: JC::new(<R<S4>>::u()) }));;
            return;
        }
        o_6980 = R::new(S0 { tod_: Cell::new(tod_6971), wx_: Cell::new(wx_6972), wind_: Cell::new(wind_6973), haze_: Cell::new(haze_6975), lights_: Cell::new(lights_6976), future_: Cell::new(wx_6972), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6974) });
        self.g___c_308.t_.set(t_6969);;
        self.g___c_308.dt_.set(dt_6970);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_959(&self.g___c_308, &o_6980);
        self.f_noClip_19();
    }
}
