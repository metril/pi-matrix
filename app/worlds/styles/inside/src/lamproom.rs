// Converted from the JS world "lamproom" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lamproom.bin");
static BLOBS: [&[u8]; 11] = [include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    A_: JC<Ta<u8>>,
    H_: JC<Ta<u8>>,
    U_: JC<Ta<u8>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r) } } }
pub struct S2 {
    n_: Cell<Sym>,
    f_: Cell<f64>,
    c_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
    b_: Cell<Sym>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { n_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r), r_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S3 {
    ev_: JC<R<S4>>,
    lamp2_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), lamp2_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// tw cl sw wv th ge wg rw gu gt fq fa fn cv sl ha wt be sheet fz ms tc nd bl shd bs bx bt bk rf stw dfa
    d: [Cell<f64>; 32],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<Arr<f64>>,
    sh_: JC<Arr<f64>>,
    fr_: JC<Ta<f64>>,
    rn_: JC<Arr<R<S13>>>,
    bu_: JC<Arr<R<S14>>>,
    sfr_: JC<R<S15>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), sh_: Ld::ld(r), fr_: Ld::ld(r), rn_: Ld::ld(r), bu_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S5: [Sym; 32] = [Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(138), Sym(139), Sym(141), Sym(143), Sym(144), Sym(146), Sym(147), Sym(148), Sym(149), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307), Sym(308), Sym(309), Sym(310)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 288 => Some(0), 289 => Some(1), 290 => Some(2), 291 => Some(3), 292 => Some(4), 293 => Some(5), 294 => Some(6), 295 => Some(7), 296 => Some(8), 297 => Some(9), 298 => Some(10), 299 => Some(11), 300 => Some(12), 138 => Some(13), 139 => Some(14), 141 => Some(15), 143 => Some(16), 144 => Some(17), 146 => Some(18), 147 => Some(19), 148 => Some(20), 149 => Some(21), 301 => Some(22), 302 => Some(23), 303 => Some(24), 304 => Some(25), 305 => Some(26), 306 => Some(27), 307 => Some(28), 308 => Some(29), 309 => Some(30), 310 => Some(31), _ => None } }
impl S5 {
    fn dg(&self, k: Sym) -> f64 { match K_S5_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S5_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S29>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S7 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S8 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S8: [Sym; 3] = [Sym(311), Sym(312), Sym(313)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 311 => Some(0), 312 => Some(1), 313 => Some(2), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S9: [Sym; 12] = [Sym(135), Sym(156), Sym(133), Sym(134), Sym(137), Sym(132), Sym(145), Sym(142), Sym(140), Sym(131), Sym(150), Sym(130)];
#[inline] fn K_S9_(k: Sym) -> Option<usize> { match k.0 { 135 => Some(0), 156 => Some(1), 133 => Some(2), 134 => Some(3), 137 => Some(4), 132 => Some(5), 145 => Some(6), 142 => Some(7), 140 => Some(8), 131 => Some(9), 150 => Some(10), 130 => Some(11), _ => None } }
impl S9 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S9_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S9_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S10 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<[f64; 3]>,
    _6_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
pub struct S11 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S12 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 12] = [Sym(135), Sym(156), Sym(133), Sym(134), Sym(137), Sym(132), Sym(145), Sym(142), Sym(140), Sym(131), Sym(150), Sym(130)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 135 => Some(0), 156 => Some(1), 133 => Some(2), 134 => Some(3), 137 => Some(4), 132 => Some(5), 145 => Some(6), 142 => Some(7), 140 => Some(8), 131 => Some(9), 150 => Some(10), 130 => Some(11), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> f64 { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    on_: Cell<bool>,
    n_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), on_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S14 {
    a_: Cell<f64>,
    k_: Cell<f64>,
    n_: Cell<f64>,
    x_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { a_: Ld::ld(r), k_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S15 {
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
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(135), Sym(156), Sym(133), Sym(134), Sym(137), Sym(132), Sym(145), Sym(142), Sym(140), Sym(131), Sym(150), Sym(130)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 135 => Some(0), 156 => Some(1), 133 => Some(2), 134 => Some(3), 137 => Some(4), 132 => Some(5), 145 => Some(6), 142 => Some(7), 140 => Some(8), 131 => Some(9), 150 => Some(10), 130 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S18 {
    s_: JC<Arr<Sym>>,
    q_: Cell<Sym>,
    r_: Cell<Sym>,
    l_: Cell<[f64; 3]>,
    w_: Cell<f64>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    sk_: JC<Arr<Arr<[f64; 3]>>>,
    sq_: JC<Arr<[f64; 3]>>,
    sr_: JC<Arr<[f64; 3]>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { s_: Ld::ld(r), q_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), w_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), sk_: Ld::ld(r), sq_: Ld::ld(r), sr_: Ld::ld(r) } } }
pub struct S19 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 5] = [Sym(132), Sym(145), Sym(130), Sym(140), Sym(142)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 132 => Some(0), 145 => Some(1), 130 => Some(2), 140 => Some(3), 142 => Some(4), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// fog rain downpour sleet snow
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 5] = [Sym(137), Sym(132), Sym(145), Sym(140), Sym(131)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 137 => Some(0), 132 => Some(1), 145 => Some(2), 140 => Some(3), 131 => Some(4), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> f64 { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    r_: JC<Arr<Sym>>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    st_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { r_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), st_: Ld::ld(r) } } }
pub struct S25 {
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 7] = [Sym(134), Sym(132), Sym(145), Sym(142), Sym(140), Sym(131), Sym(130)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 132 => Some(1), 145 => Some(2), 142 => Some(3), 140 => Some(4), 131 => Some(5), 130 => Some(6), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// h s m r b w k g
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 8] = [Sym(106), Sym(117), Sym(111), Sym(116), Sym(100), Sym(121), Sym(109), Sym(105)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 117 => Some(1), 111 => Some(2), 116 => Some(3), 100 => Some(4), 121 => Some(5), 109 => Some(6), 105 => Some(7), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: JC<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S28 {
    /// a b c
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 3] = [Sym(99), Sym(100), Sym(101)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), 101 => Some(2), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S6>,
    g_DATA_3700: Arr<R<S2>>,
    g_MAPS_3705: Arr<R<S1>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_SC_6288: R<S9>,
    g_PN_6289: Arr<Sym>,
    g_HOUR_6290: R<S8>,
    g_S_6291: JC<R<S5>>,
    g_t_6292: Cell<f64>,
    g_dt_6293: Cell<f64>,
    g_D_6294: Cell<f64>,
    g_U_6295: Cell<f64>,
    g_N_6296: Cell<f64>,
    g_WT_6297: Ta<f64>,
    g_HW_6298: Ta<f64>,
    g_SK_6299: Arr<Arr<f64>>,
    g_WQ_6300: Arr<f64>,
    g_RM_6301: Arr<f64>,
    g_LMP_6302: Cell<f64>,
    g_WD_6303: Cell<f64>,
    g_HZE_6304: Cell<f64>,
    g_SUN_6305: Cell<f64>,
    g_MOON_6306: Cell<f64>,
    g_HZC_6307: JC<Arr<f64>>,
    g_LC_6308: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6309: JC<NMap<NMap<Arr<f64>>>>,
    g_TH_6310: Cell<f64>,
    g_fl_6311: Cell<f64>,
    g_chop_6312: Cell<f64>,
    g_RIM_6313: JC<Arr<f64>>,
    g_WHT_6314: JC<Arr<f64>>,
    g_iW_6315: R<S16>,
    g_YT_6317: Ta<i16>,
    g_YB_6318: Ta<i16>,
    g_POST_6319: Arr<f64>,
    g_PO_6320: Ta<u8>,
    g_RN_6321: Cell<i64>,
    g_RP_6322: JC<Ta<u16>>,
    g_RCO_6323: JC<Ta<f32>>,
    g_RA_6324: JC<Ta<f32>>,
    g_RL_6325: JC<Ta<f32>>,
    g_RB_6326: JC<Ta<f32>>,
    g_RS_6327: JC<Ta<f32>>,
    g_RF_6328: JC<Ta<f32>>,
    g_LN_6329: Cell<i64>,
    g_LPp_6330: JC<Ta<u16>>,
    g_LPk_6331: JC<Ta<u8>>,
    g_LPt_6332: JC<Ta<f32>>,
    g_LPf_6333: JC<Ta<f32>>,
    g_LPr_6334: JC<Ta<f32>>,
    g_LPc_6335: JC<Ta<u8>>,
    g_LPu_6336: JC<Ta<f32>>,
    g_PANES_6338: Arr<Arr<f64>>,
    g_LENS_6342: Arr<R<S11>>,
    g_CL__6351: Arr<R<S17>>,
    g_EDGE_6354: R<S25>,
    g_SHP_6366: Arr<R<S24>>,
    g_HTOP_6368: Arr<[f64; 2]>,
    g_HBOT_6369: Arr<[f64; 2]>,
    g_TWT_6370: Arr<[f64; 2]>,
    g_HOU_6372: Arr<R<S27>>,
    g_NLT_6373: Cell<f64>,
    g_REEF_6376: Arr<Sym>,
    g_BH_6378: Ta<f32>,
    g_BK_6382: Ta<f32>,
    g_BH__6383: Ta<f32>,
    g_GULL_6388: Arr<[f64; 2]>,
    g_ROW_6395: Ta<u8>,
    g_NA_6396: Ta<f32>,
    g_NB_6397: Ta<f32>,
    g_BT_6399: Ta<f32>,
    g_BG_6400: Ta<f32>,
    g_BB__6401: Ta<f32>,
    g_BAND_6402: [f64; 3],
    g_HUE_6403: Arr<[f64; 3]>,
    g_GL_6406: Arr<Arr<f64>>,
    g_BR_6407: Arr<Arr<f64>>,
    g_LA_6408: [f64; 6],
    g_LCO_6409: Arr<Arr<f64>>,
    g_RG_6410: Arr<Arr<f64>>,
    g_RBc_6411: Arr<Arr<f64>>,
    g_LCc_6412: Arr<Arr<f64>>,
    g_NEED_6417: R<S12>,
    g_MIST_6420: R<S20>,
    g_WETS_6421: R<S19>,
    g_FALLS_6422: Arr<Sym>,
}
impl Core for W {
    const ID: &'static str = "lamproom";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_SC_6288: Ld::ld(r), g_PN_6289: Ld::ld(r), g_HOUR_6290: Ld::ld(r), g_S_6291: Ld::ld(r), g_t_6292: Ld::ld(r), g_dt_6293: Ld::ld(r), g_D_6294: Ld::ld(r), g_U_6295: Ld::ld(r), g_N_6296: Ld::ld(r), g_WT_6297: Ld::ld(r), g_HW_6298: Ld::ld(r), g_SK_6299: Ld::ld(r), g_WQ_6300: Ld::ld(r), g_RM_6301: Ld::ld(r), g_LMP_6302: Ld::ld(r), g_WD_6303: Ld::ld(r), g_HZE_6304: Ld::ld(r), g_SUN_6305: Ld::ld(r), g_MOON_6306: Ld::ld(r), g_HZC_6307: Ld::ld(r), g_LC_6308: Ld::ld(r), g_RC_6309: Ld::ld(r), g_TH_6310: Ld::ld(r), g_fl_6311: Ld::ld(r), g_chop_6312: Ld::ld(r), g_RIM_6313: Ld::ld(r), g_WHT_6314: Ld::ld(r), g_iW_6315: Ld::ld(r), g_YT_6317: Ld::ld(r), g_YB_6318: Ld::ld(r), g_POST_6319: Ld::ld(r), g_PO_6320: Ld::ld(r), g_RN_6321: Ld::ld(r), g_RP_6322: Ld::ld(r), g_RCO_6323: Ld::ld(r), g_RA_6324: Ld::ld(r), g_RL_6325: Ld::ld(r), g_RB_6326: Ld::ld(r), g_RS_6327: Ld::ld(r), g_RF_6328: Ld::ld(r), g_LN_6329: Ld::ld(r), g_LPp_6330: Ld::ld(r), g_LPk_6331: Ld::ld(r), g_LPt_6332: Ld::ld(r), g_LPf_6333: Ld::ld(r), g_LPr_6334: Ld::ld(r), g_LPc_6335: Ld::ld(r), g_LPu_6336: Ld::ld(r), g_PANES_6338: Ld::ld(r), g_LENS_6342: Ld::ld(r), g_CL__6351: Ld::ld(r), g_EDGE_6354: Ld::ld(r), g_SHP_6366: Ld::ld(r), g_HTOP_6368: Ld::ld(r), g_HBOT_6369: Ld::ld(r), g_TWT_6370: Ld::ld(r), g_HOU_6372: Ld::ld(r), g_NLT_6373: Ld::ld(r), g_REEF_6376: Ld::ld(r), g_BH_6378: Ld::ld(r), g_BK_6382: Ld::ld(r), g_BH__6383: Ld::ld(r), g_GULL_6388: Ld::ld(r), g_ROW_6395: Ld::ld(r), g_NA_6396: Ld::ld(r), g_NB_6397: Ld::ld(r), g_BT_6399: Ld::ld(r), g_BG_6400: Ld::ld(r), g_BB__6401: Ld::ld(r), g_BAND_6402: Ld::ld(r), g_HUE_6403: Ld::ld(r), g_GL_6406: Ld::ld(r), g_BR_6407: Ld::ld(r), g_LA_6408: Ld::ld(r), g_LCO_6409: Ld::ld(r), g_RG_6410: Ld::ld(r), g_RBc_6411: Ld::ld(r), g_LCc_6412: Ld::ld(r), g_NEED_6417: Ld::ld(r), g_MIST_6420: Ld::ld(r), g_WETS_6421: Ld::ld(r), g_FALLS_6422: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_978(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_977(&self) {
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

    fn f_open_592(&self, n_3750: f64) -> R<S1> {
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
        let mut k_2_8170: i64 = 0;
        let mut k_3_8171: i64 = 0;
        let mut k_4_8172: i64 = 0;
        let mut i_2_8173: i64 = 0;
        let mut i_3_8174: i64 = 0;
        let mut i_4_8175: i64 = 0;
        let mut p_2_8180: i64 = 0;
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
        i_2_8173 = 0;;
        'l2: while (i_2_8173 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8173 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8173 = i_2_8173 + 1;
        }
        i_3_8174 = 0;;
        'l3: while (i_3_8174 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8174 = i_3_8174 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8175 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8175 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8175 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8175; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8175, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8175, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8170 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8175; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8170) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8171 = (H_3764.geti(i_4_8175) - p_3768);;
                    k_4_8172 = (if (k_3_8171 < (-1)) { 0 } else { (if (k_3_8171 < 0) { 1 } else { (if (k_3_8171 == 0) { 2 } else { (if (k_3_8171 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8180 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8175; let t6 = self.f_sym_594((4096 + (((p_2_8180 * 5) + k_4_8172) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S1 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_lerp_3(&self, a_324: f64, b_325: f64, t_326: f64) -> f64 {
        return (a_324 + ((b_325 - a_324) * t_326));
    }

    fn f_line__915(&self, K_6485: i64, x_6486: i64, pts_6474: &Arr<[f64; 2]>) -> f64 {
        let mut j_6487: i64 = 0;
        let mut q_6488: f64 = f64::NAN;
        j_6487 = 1;
        'l1: while (j_6487 < pts_6474.len()) {
            if ((x_6486 as f64) <= pts_6474.at(j_6487)[0]) {
                q_6488 = (((x_6486 as f64) - pts_6474.at((j_6487 - 1))[0]) / (pts_6474.at(j_6487)[0] - pts_6474.at((j_6487 - 1))[0]));
                return (27.0 + ((K_6485 as f64) * self.f_lerp_3((1.0 / pts_6474.at((j_6487 - 1))[1]), (1.0 / pts_6474.at(j_6487)[1]), q_6488)));
            }
            j_6487 = j_6487 + 1;
        }
        return (27.0 + ((K_6485 as f64) / pts_6474.at((pts_6474.len() - 1))[1]));
    }

    fn f_wallAng_913(&self, x_6460: i64) -> f64 {
        let mut u_6461: f64 = f64::NAN;
        let mut a_6462: f64 = f64::NAN;
        let mut d_6463: f64 = f64::NAN;
        u_6461 = ((((x_6460 as f64) + 0.5) - 84.0) / 124.0);
        a_6462 = (1.0 + (u_6461 * u_6461));
        d_6463 = ((1.6 + m::sqrt(((1.6 * 1.6) - (a_6462 * ((1.6 * 1.6) - 1.0))))) / a_6462);
        if !(d_6463 > 0.0) {
            return 0.0;
        }
        return m::atan2((u_6461 * d_6463), (d_6463 - 1.6));
    }

    fn f_wr_905(&self, v_6443: f64, n_6444: f64) -> f64 {
        return (((v_6443 % n_6444) + n_6444) % n_6444);
    }

    fn f_cell_918(&self, x_6502: i64, y_6503: i64) -> i64 {
        let mut d_6504: f64 = f64::NAN;
        let mut X_6505: f64 = f64::NAN;
        let mut Z_6506: f64 = f64::NAN;
        let mut r_6507: f64 = f64::NAN;
        let mut a_6508: f64 = f64::NAN;
        d_6504 = (48.0 / (((y_6503 as f64) + 0.5) - 27.0));
        X_6505 = (((((x_6502 as f64) + 0.5) - 84.0) / 124.0) * d_6504);
        Z_6506 = (d_6504 - 1.6);
        r_6507 = m::sqrt(((X_6505 * X_6505) + (Z_6506 * Z_6506)));
        a_6508 = m::atan2(X_6505, Z_6506);
        return (if (r_6507 < 0.34) { 1 } else { (if (r_6507 < 0.385) { 2 } else { (if (r_6507 < 0.72) { (10 + (i64f(m::floor((((self.f_wr_905(a_6508, (2.0 * 3.141592653589793)) / 0.6283185307179586) * 1.0) + 0.5))) % 10)) } else { (30 + (i64f(m::floor(((self.f_wr_905(a_6508, (2.0 * 3.141592653589793)) / 0.6283185307179586) + 0.0))) % 10)) }) }) });
    }

    fn f_hypot_920(&self, a_6512: f64, b_6513: f64) -> f64 {
        return m::sqrt(((a_6512 * a_6512) + (b_6513 * b_6513)));
    }

    fn f_clamp_2(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_patch_917(&self, X_6491: f64, Z_6492: f64, az_6493: f64, el_6494: f64) -> i64 {
        let mut sx_6495: f64 = f64::NAN;
        let mut sz_6496: f64 = f64::NAN;
        let mut b_6497: f64 = f64::NAN;
        let mut q_6498: f64 = f64::NAN;
        let mut h_6499: f64 = f64::NAN;
        let mut an_6500: f64 = f64::NAN;
        let mut m_6501: f64 = f64::NAN;
        sx_6495 = m::sin(az_6493);
        sz_6496 = m::cos(az_6493);
        b_6497 = ((X_6491 * sx_6495) + (Z_6492 * sz_6496));
        q_6498 = ((-b_6497) + m::sqrt(m::max(0.0, (((b_6497 * b_6497) - ((X_6491 * X_6491) + (Z_6492 * Z_6492))) + 1.0))));
        h_6499 = (q_6498 * m::tan(el_6494));
        an_6500 = m::atan2((X_6491 + (q_6498 * sx_6495)), (Z_6492 + (q_6498 * sz_6496)));
        m_6501 = m::abs((self.f_wr_905((an_6500 + (0.6283185307179586 / 2.0)), 0.6283185307179586) - (0.6283185307179586 / 2.0)));
        return (if (((h_6499 > 0.15) && (h_6499 < 0.8)) && (m_6501 > 0.05)) { 1 } else { 0 });
    }

    fn f_C_1(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
    }

    fn f_buildLens_923(&self) {
        let mut P_6520: Arr<[f64; 7]> = <Arr<[f64; 7]>>::u();
        let mut y_6521: i64 = 0;
        let mut dx_6522: f64 = f64::NAN;
        let mut e_6523: R<S11> = <R<S11>>::u();
        let mut R_6524: f64 = f64::NAN;
        let mut u_6525: f64 = f64::NAN;
        let mut n_6526: i64 = 0;
        let mut q_6527: f64 = f64::NAN;
        P_6520 = Arr::<[f64; 7]>::of(vec![]);
        y_6521 = 2;;
        'l1: while (y_6521 < 46) {
            e_6523 = self.g_LENS_6342.get(y_6521);;
            R_6524 = e_6523._0_.get();;
            dx_6522 = (-R_6524);;
            'l2: while (dx_6522 <= R_6524) {
                u_6525 = (dx_6522 / (R_6524 + 0.5));;
                q_6527 = (self.f_hypot_920(dx_6522, (((y_6521 - 26) as f64) * 0.72)) + (if (e_6523._1_.get() == Sym(110)) { 0.9 } else { (if (e_6523._1_.get() == Sym(105)) { 1.6 } else { 0.0 }) }));;
                let _ = P_6520.push([(((((y_6521 * 128) + 84) as f64) + dx_6522) * 3.0), (self.st.index_of(Sym(136), e_6523._1_.get()) as f64), (e_6523._2_.get() + (if ((u_6525 > (-0.6)) && (u_6525 < (-0.25))) { 0.25 } else { (if (u_6525 > 0.55) { (-0.25) } else { 0.0 }) })), m::asin(u_6525), R_6524, ((if (q_6527 < 2.1) { 5 } else { (if (q_6527 < 3.6) { 4 } else { (if (q_6527 < 5.4) { 3 } else { (if (q_6527 < 7.4) { 2 } else { (if (q_6527 < 9.4) { 1 } else { 0 }) }) }) }) }) as f64), u_6525]);
                dx_6522 = dx_6522 + 1.0;
            }
            y_6521 = y_6521 + 1;
        }
        self.g_LN_6329.set({ let a_ = P_6520.len(); n_6526 = a_; a_ });;
        self.g_LPp_6330.set(Ta::<u16>::new((n_6526 as f64)));;
        self.g_LPk_6331.set(Ta::<u8>::new((n_6526 as f64)));;
        self.g_LPt_6332.set(Ta::<f32>::new((n_6526 as f64)));;
        self.g_LPf_6333.set(Ta::<f32>::new((n_6526 as f64)));;
        self.g_LPr_6334.set(Ta::<f32>::new((n_6526 as f64)));;
        self.g_LPc_6335.set(Ta::<u8>::new((n_6526 as f64)));;
        self.g_LPu_6336.set(Ta::<f32>::new((n_6526 as f64)));;
        P_6520.clone().for_each(|b0_: [f64; 7], b1_: i64| { let mut p_6528: [f64; 7] = b0_; let mut i_6529: i64 = b1_;         self.g_LPp_6330.r().set(i_6529, p_6528[0]);;
        self.g_LPk_6331.r().set(i_6529, p_6528[1]);;
        self.g_LPt_6332.r().set(i_6529, p_6528[2]);;
        self.g_LPf_6333.r().set(i_6529, p_6528[3]);;
        self.g_LPr_6334.r().set(i_6529, p_6528[4]);;
        self.g_LPc_6335.r().set(i_6529, p_6528[5]);;
        self.g_LPu_6336.r().set(i_6529, p_6528[6]);;
 });
    }

    fn f_build_914(&self) {
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut i_6464: i64 = 0;
        let mut x_6465: i64 = 0;
        let mut y_6466: i64 = 0;
        let mut a_6467: f64 = f64::NAN;
        let mut d_6468: f64 = f64::NAN;
        let mut X_6469: f64 = f64::NAN;
        let mut Z_6470: f64 = f64::NAN;
        let mut r_6471: f64 = f64::NAN;
        let mut col_6472: Arr<f64> = <Arr<f64>>::u();
        let mut an_6473: f64 = f64::NAN;
        let mut pts_6474: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut lev_6475: f64 = f64::NAN;
        let mut bar_6476: f64 = f64::NAN;
        let mut s0_6477: bool = false;
        let mut id_6478: i64 = 0;
        let mut sun_6479: [f64; 3] = <[f64; 3]>::u();
        let mut P_6480: Arr<R<S10>> = <Arr<R<S10>>>::u();
        let mut wb_6484: i64 = 0;
        let mut d_3_9369: i64 = 0;
        let mut d_4_9370: f64 = f64::NAN;
        let mut x_2_9371: i64 = 0;
        let mut x_3_9372: i64 = 0;
        pts_6474 = Arr::<[f64; 2]>::of(vec![]);
        P_6480 = Arr::<R<S10>>::of(vec![]);
        i_6464 = (-4);;
        'l1: while (i_6464 <= 4) {
            a_6467 = ((i_6464 as f64) * 0.6283185307179586);;
            d_6468 = (1.6 + m::cos(a_6467));;
            let _ = pts_6474.push([(84.0 + ((124.0 * m::sin(a_6467)) / d_6468)), d_6468]);
            i_6464 = i_6464 + 1;
        }
        pts_6474 = pts_6474.slice(1.0, 8.0);;
        pts_6474.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6489: [f64; 2] = b0_;         let mut q_6490: i64 = 0;
        q_6490 = i64f(m::round(p_6489[0]));
        if (((q_6490 > (-2)) && (q_6490 < 128)) && ((q_6490 - 84).abs() > 2)) {
            let _ = self.g_POST_6319.push((q_6490 as f64));
            l_g_PO_6320.seti(q_6490, 1);;
            if ((q_6490 + 1) < 128) {
                l_g_PO_6320.seti((q_6490 + 1), 2);;
            }
        }
 });
        x_6465 = 0;;
        'l2: while (x_6465 < 128) {
            { let t0 = x_6465; let t1 = i64f(m::round(self.f_line__915((-52), x_6465, &pts_6474))); l_g_YT_6317.seti(t0, t1); };
            { let t2 = x_6465; let t3 = i64f(m::round(self.f_line__915(30, x_6465, &pts_6474))); l_g_YB_6318.seti(t2, t3); };
            x_6465 = x_6465 + 1;
        }
        x_2_9371 = 0;;
        'l3: while (x_2_9371 < 128) {
            if !(l_g_PO_6320.geti(x_2_9371) != 0) {
                if (!(self.g_PANES_6338.len() != 0) || (self.g_PANES_6338.at((self.g_PANES_6338.len() - 1)).get(1) != ((x_2_9371 - 1) as f64))) {
                    let _ = self.g_PANES_6338.push(Arr::<f64>::of(vec![(x_2_9371 as f64), (x_2_9371 as f64)]));
                } else {
                    self.g_PANES_6338.at((self.g_PANES_6338.len() - 1)).set(1, (x_2_9371 as f64));;
                }
            }
            x_2_9371 = x_2_9371 + 1;
        }
        y_6466 = 0;;
        'l4: while (y_6466 < 64) {
            x_3_9372 = 0;;
            'l5: while (x_3_9372 < 128) {
                wb_6484 = i64f(m::round(self.f_line__915(48, x_3_9372, &pts_6474)));
                an_6473 = self.f_wallAng_913(x_3_9372);;
                sun_6479 = [0.0, 0.0, 0.0];;
                col_6472 = <Arr<f64>>::u();;
                lev_6475 = 0.5;;
                bar_6476 = 0.0;;
                if (y_6466 < l_g_YT_6317.geti(x_3_9372)) {
                    col_6472 = (if (y_6466 == (l_g_YT_6317.geti(x_3_9372) - 1)) { Arr::of(vec![248.0, 248.0, 240.0]) } else { (if (y_6466 == (l_g_YT_6317.geti(x_3_9372) - 2)) { Arr::of(vec![184.0, 200.0, 204.0]) } else { Arr::of(vec![216.0, 230.0, 230.0]) }) });;
                    lev_6475 = 0.55;;
                    bar_6476 = 0.8;;
                } else {
                    if (y_6466 < l_g_YB_6318.geti(x_3_9372)) {
                        if (l_g_PO_6320.geti(x_3_9372) != 0) {
                            col_6472 = (if (l_g_PO_6320.geti(x_3_9372) == 1) { Arr::of(vec![251.0, 250.0, 242.0]) } else { Arr::of(vec![188.0, 202.0, 202.0]) });;
                            lev_6475 = 0.5;;
                            bar_6476 = 0.6;;
                        }
                    } else {
                        if (y_6466 < wb_6484) {
                            d_3_9369 = (y_6466 - l_g_YB_6318.geti(x_3_9372));;
                            col_6472 = (if (d_3_9369 == 0) { Arr::of(vec![255.0, 252.0, 240.0]) } else { (if (d_3_9369 == 1) { Arr::of(vec![207.0, 220.0, 212.0]) } else { (if (y_6466 == (wb_6484 - 1)) { Arr::of(vec![92.0, 168.0, 156.0]) } else { (if (l_g_PO_6320.geti(x_3_9372) != 0) { Arr::of(vec![124.0, 192.0, 176.0]) } else { (if (d_3_9369 == 2) { Arr::of(vec![140.0, 204.0, 188.0]) } else { Arr::of(vec![160.0, 220.0, 204.0]) }) }) }) }) });;
                            lev_6475 = 0.55;;
                            bar_6476 = (if (d_3_9369 < 2) { 0.8 } else { 0.45 });;
                        } else {
                            id_6478 = self.f_cell_918(x_3_9372, y_6466);;
                            s0_6477 = ((self.f_cell_918((x_3_9372 + 1), y_6466) != id_6478) || (self.f_cell_918(x_3_9372, (y_6466 - 1)) != id_6478));;
                            col_6472 = (if (id_6478 == 2) { Arr::of(vec![220.0, 182.0, 124.0]) } else { (if (id_6478 == 1) { Arr::of(vec![204.0, 212.0, 208.0]) } else { (if s0_6477 { Arr::of(vec![192.0, 176.0, 156.0]) } else { (if ((id_6478 % 2) != 0) { Arr::of(vec![240.0, 228.0, 204.0]) } else { Arr::of(vec![226.0, 212.0, 186.0]) }) }) }) });;
                            if (y_6466 == wb_6484) {
                                col_6472 = Arr::of(vec![176.0, 166.0, 152.0]);;
                            }
                            d_4_9370 = (48.0 / (((y_6466 as f64) + 0.5) - 27.0));;
                            X_6469 = (((((x_3_9372 as f64) + 0.5) - 84.0) / 124.0) * d_4_9370);;
                            Z_6470 = (d_4_9370 - 1.6);;
                            an_6473 = m::atan2(X_6469, Z_6470);;
                            r_6471 = self.f_hypot_920(X_6469, Z_6470);;
                            lev_6475 = self.f_clamp_2((1.1 - (r_6471 * 0.55)), 0.3, 1.0);;
                            bar_6476 = (if (r_6471 < 0.24) { 0.0 } else { self.f_clamp_2((1.15 - (r_6471 * 0.35)), 0.0, 1.0) });;
                            sun_6479 = [(self.f_patch_917(X_6469, Z_6470, -1.0, 0.72) as f64), (self.f_patch_917(X_6469, Z_6470, (-0.4), 0.3) as f64), (self.f_patch_917(X_6469, Z_6470, (-0.3), 0.5) as f64)];;
                        }
                    }
                }
                if col_6472.clone().some() {
                    let _ = P_6480.clone().push(R::new(S10 { _0_: Cell::new(((((y_6466 * 128) + x_3_9372) * 3) as f64)), _1_: JC::new(self.f_C_1(&col_6472)), _2_: Cell::new(an_6473), _3_: Cell::new(lev_6475), _4_: Cell::new(bar_6476), _5_: Cell::new(sun_6479), _6_: Cell::new(((if (y_6466 >= wb_6484) { 1 } else { 0 }) as f64)) }));
                }
                x_3_9372 = x_3_9372 + 1;
            }
            y_6466 = y_6466 + 1;
        }
        self.g_RN_6321.set(P_6480.len());;
        self.g_RP_6322.set(Ta::<u16>::new((self.g_RN_6321.get() as f64)));;
        self.g_RCO_6323.set(Ta::<f32>::new(((self.g_RN_6321.get() * 3) as f64)));;
        self.g_RA_6324.set(Ta::<f32>::new((self.g_RN_6321.get() as f64)));;
        self.g_RL_6325.set(Ta::<f32>::new((self.g_RN_6321.get() as f64)));;
        self.g_RB_6326.set(Ta::<f32>::new((self.g_RN_6321.get() as f64)));;
        self.g_RS_6327.set(Ta::<f32>::new(((self.g_RN_6321.get() * 3) as f64)));;
        self.g_RF_6328.set(Ta::<f32>::new((self.g_RN_6321.get() as f64)));;
        P_6480.clone().for_each(|b0_: R<S10>, b1_: i64| { let mut p_6509: R<S10> = b0_; let mut i_6510: i64 = b1_;         let mut j_6511: i64 = 0;
        self.g_RP_6322.r().set(i_6510, p_6509._0_.get());;
        self.g_RA_6324.r().set(i_6510, p_6509._2_.get());;
        self.g_RL_6325.r().set(i_6510, p_6509._3_.get());;
        self.g_RB_6326.r().set(i_6510, p_6509._4_.get());;
        self.g_RF_6328.r().set(i_6510, p_6509._6_.get());;
        j_6511 = 0;
        'l6: while (j_6511 < 3) {
            self.g_RCO_6323.r().set(((i_6510 * 3) + j_6511), p_6509._1_.r().get(j_6511));;
            self.g_RS_6327.r().set(((i_6510 * 3) + j_6511), vg(&p_6509._5_.get(), j_6511));;
            j_6511 = j_6511 + 1;
        }
 });
        self.f_buildLens_923();
    }

    fn f_hs_900_0(&self, n_6431: i64) -> f64 {
        let mut n_2_9362: f64 = f64::NAN;
        n_2_9362 = (m::sin((((n_6431 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9362 - (i64f(m::floor(n_2_9362)) as f64));
    }

    fn f_fresh_965(&self, pg_6908: Sym, hr_6909: f64) -> R<S5> {
        let mut s_6910: R<S5> = <R<S5>>::u();
        let mut i_6911: i64 = 0;
        let mut i_2_9655: i64 = 0;
        let mut i_3_9656: i64 = 0;
        let mut i_4_9657: i64 = 0;
        s_6910 = { let t0: Ta<f64> = Ta::<f64>::new(12.0); let t1: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9]); let t2: Sym = pg_6908; let t3: f64 = 99.1; let t4: f64 = 1e-9; let t5: f64 = 2.3; let t6: f64 = 1e-9; let t7: f64 = (0.3 + 1e-9); let t8: f64 = 1e-9; let t9: f64 = (0.2 + 1e-9); let t10: f64 = 0.0; let t11: Arr<f64> = Arr::<f64>::of(vec![]); let t12: Arr<f64> = Arr::<f64>::of(vec![54.01, (-20.01), 118.01]); let t13: f64 = (-60.01); let t14: f64 = 9.1; let t15: f64 = 2.5; let t16: f64 = 1e-9; let t17: f64 = 0.0; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = (self.g_NEED_6417.dg(pg_6908) + 1e-9); let t28: f64 = 1e-9; let t29: f64 = (1.0 - 1e-9); let t30: f64 = 1e-9; let t31: f64 = (-99.1); let t32: Ta<f64> = Ta::<f64>::new(5.0); let t33: Arr<R<S13>> = Arr::<R<S13>>::of(vec![]); let t34: Arr<R<S14>> = Arr::<R<S14>>::of(vec![]); let t35: f64 = 0.41; let t36: f64 = 0.0; let t37: f64 = 1.1; R::new(S5 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t0), h_: JC::new(t1), pg_: Cell::new(t2), m_: JC::new(t11), sh_: JC::new(t12), fr_: JC::new(t32), rn_: JC::new(t33), bu_: JC::new(t34), sfr_: JC::new(<R<S15>>::u()) }) };
        i_6911 = 0;;
        'l1: while (i_6911 < 12) {
            s_6910.w_.r().seti(i_6911, (if ((i_6911 as f64) == self.g_iW_6315.dg(pg_6908)) { 1 } else { 0 }));;
            i_6911 = i_6911 + 1;
        }
        s_6910.h_.r().setf(hr_6909, 1.0);;
        i_2_9655 = 0;;
        'l2: while (i_2_9655 < self.g_CL__6351.len()) {
            let _ = s_6910.m_.r().push((if (self.g_CL__6351.at(i_2_9655)._1_.get() == pg_6908) { (self.g_CL__6351.at(i_2_9655)._2_.get() + 0.000001) } else { 131.01 }));
            i_2_9655 = i_2_9655 + 1;
        }
        i_3_9656 = 0;;
        'l3: while (i_3_9656 < 7) {
            let _ = s_6910.rn_.get().push({ let t38: f64 = ((self.f_hs_900_0((i_3_9656 * 7)) * 126.0) + 0.01); let t39: f64 = ((self.f_hs_900_0((i_3_9656 * 5)) * 40.0) + 0.01); let t40: f64 = 8.01; let t41: bool = false; let t42: f64 = (i_3_9656 as f64); R::new(S13 { x_: Cell::new(t38), y_: Cell::new(t39), v_: Cell::new(t40), on_: Cell::new(t41), n_: Cell::new(t42) }) });
            i_3_9656 = i_3_9656 + 1;
        }
        i_4_9657 = 0;;
        'l4: while (i_4_9657 < 3) {
            let _ = s_6910.bu_.r().push(R::new(S14 { a_: Cell::new(9.01), k_: Cell::new(0.0), n_: Cell::new((i_4_9657 as f64)), x_: Cell::new(40.01) }));
            i_4_9657 = i_4_9657 + 1;
        }
        if re_test("cloudy|rain|downpour|sleet|snow", &self.st.str(pg_6908)) {
            s_6910.sh_.r().set(1, 34.01);;
            s_6910.sh_.r().set(0, (-30.01));;
        }
        if (pg_6908 == Sym(137)) {
            s_6910.sh_.r().set(1, 26.01);;
            s_6910.sh_.r().set(0, 160.01);;
            s_6910.sh_.r().set(2, 160.01);;
        }
        if (pg_6908 == Sym(130)) {
            s_6910.sh_.r().set(0, (-30.01));;
            s_6910.sh_.r().set(2, 160.01);;
            s_6910.sh_.r().set(1, 40.01);;
        }
        return s_6910.clone();
    }

    fn f_sm_902(&self, q_6436: f64) -> f64 {
        let mut q_2_9364: f64 = f64::NAN;
        q_2_9364 = (if (q_6436 < 0.0) { 0.0 } else { (if (q_6436 > 1.0) { 1.0 } else { q_6436 }) });;
        return ((q_2_9364 * q_2_9364) * (3.0 - (2.0 * q_2_9364)));
    }

    fn f_go_966_0(&self, k_6912: Sym, to_6913: i64, up_6914: i64, dn_6915: i64, dly_6916: i64, first_6917: bool) {
        if first_6917 {
            self.g_S_6291.r().ds(k_6912, ((to_6913 as f64) + 1e-9));;
        } else {
            if (self.g_S_6291.r().dg(k_6912) < (to_6913 as f64)) {
                if (self.g_S_6291.r().d[0].get() > (dly_6916 as f64)) {
                    self.g_S_6291.r().ds(k_6912, m::min((to_6913 as f64), (self.g_S_6291.r().dg(k_6912) + (self.g_dt_6293.get() / (up_6914 as f64)))));;
                }
            } else {
                self.g_S_6291.r().ds(k_6912, m::max((to_6913 as f64), (self.g_S_6291.r().dg(k_6912) - (self.g_dt_6293.get() / (dn_6915 as f64)))));;
            }
        }
    }

    fn f_go_966_1(&self, k_6912: Sym, to_6913: f64, up_6914: i64, dn_6915: i64, dly_6916: i64, first_6917: bool) {
        if first_6917 {
            self.g_S_6291.r().ds(k_6912, (to_6913 + 1e-9));;
        } else {
            if (self.g_S_6291.r().dg(k_6912) < to_6913) {
                if (self.g_S_6291.r().d[0].get() > (dly_6916 as f64)) {
                    self.g_S_6291.r().ds(k_6912, m::min(to_6913, (self.g_S_6291.r().dg(k_6912) + (self.g_dt_6293.get() / (up_6914 as f64)))));;
                }
            } else {
                self.g_S_6291.r().ds(k_6912, m::max(to_6913, (self.g_S_6291.r().dg(k_6912) - (self.g_dt_6293.get() / (dn_6915 as f64)))));;
            }
        }
    }

    fn f_blend_967(&self, o_6918: &Arr<f64>, f_6919: u16) {
        let l_g_WT_6297 = self.g_WT_6297.sl();
        let l_g_HW_6298 = self.g_HW_6298.sl();
        let mut i_6920: i64 = 0;
        let mut j_6921: i64 = 0;
        let mut v_6922: f64 = f64::NAN;
        let mut e_6923: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut r_6924: f64 = f64::NAN;
        let mut g_6925: f64 = f64::NAN;
        let mut b_6926: f64 = f64::NAN;
        let mut q_6927: f64 = f64::NAN;
        r_6924 = 1e-7;
        g_6925 = 1e-7;
        b_6926 = 1e-7;
        i_6920 = 0;;
        'l1: while (i_6920 < 12) {
            if tr({ let a_ = l_g_WT_6297.get(i_6920); v_6922 = a_; a_ }) {
                e_6923 = self.call1(f_6919, &(self.g_SC_6288.dg(self.g_PN_6289.get(i_6920))));;
                j_6921 = 0;;
                'l2: while (j_6921 < 3) {
                    if tr({ let a_ = (l_g_HW_6298.get(j_6921) * v_6922); q_6927 = a_; a_ }) {
                        r_6924 = (r_6924 + (e_6923.at(j_6921)[0] * q_6927));;
                        g_6925 = (g_6925 + (e_6923.at(j_6921)[1] * q_6927));;
                        b_6926 = (b_6926 + (e_6923.at(j_6921)[2] * q_6927));;
                    }
                    j_6921 = j_6921 + 1;
                }
            }
            i_6920 = i_6920 + 1;
        }
        o_6918.set(0, r_6924);;
        o_6918.set(1, g_6925);;
        o_6918.set(2, b_6926);;
    }

    fn f_mx_903(&self, a_6437: &Arr<f64>, b_6438: &Arr<f64>, t_6439: f64) -> Arr<f64> {
        let mut a_6437 = a_6437.clone();
        let mut b_6438 = b_6438.clone();
        return Arr::<f64>::of(vec![(a_6437.get(0) + ((b_6438.get(0) - a_6437.get(0)) * t_6439)), (a_6437.get(1) + ((b_6438.get(1) - a_6437.get(1)) * t_6439)), (a_6437.get(2) + ((b_6438.get(2) - a_6437.get(2)) * t_6439))]);
    }

    fn f_hs_900_1(&self, n_6431: f64) -> f64 {
        let mut n_2_9362: f64 = f64::NAN;
        n_2_9362 = (m::sin(((n_6431 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9362 - (i64f(m::floor(n_2_9362)) as f64));
    }

    fn f_w_912(&self, n_6459: Sym) -> f64 {
        let l_g_WT_6297 = self.g_WT_6297.sl();
        return l_g_WT_6297.getf(self.g_iW_6315.dg(n_6459));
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

    fn f_make_595(&self, c_3780: &R<S21>) -> R<S15> {
        let mut f_3781: R<S15> = <R<S15>>::u();
        f_3781 = R::new(S15 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(152)) { 1.0 } else { (if (c_3780.size_.get() == Sym(153)) { 0.66 } else { (if (c_3780.size_.get() == Sym(154)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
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
        let mut i_2_8183: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8183 = (K_3786 - 1);;
        'l2: while (i_2_8183 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8183) * ((i_2_8183 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8183);;
            o_3798.set(i_2_8183, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8183 = i_2_8183 - 1;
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
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(155) } };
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

    fn f_cl_590_1(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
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
        let mut j_2_8167: i64 = 0;
        let mut f_2_8168: f64 = f64::NAN;
        let mut g_2_8169: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8168 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8169 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8167 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8168)) + (l_g_NZ_3706.get((a_3748 + j_2_8167)) * f_2_8168)) * (1.0 - g_2_8169)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8168)) + (l_g_NZ_3706.get((b_3749 + j_2_8167)) * f_2_8168)) * g_2_8169));
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S15>) {
        let mut k_3800: R<S2> = <R<S2>>::u();
        let mut M_3801: R<S1> = <R<S1>>::u();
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
        let mut y_2_8186: i64 = 0;
        let mut y_3_8187: i64 = 0;
        let mut y_4_8188: i64 = 0;
        let mut y_5_8189: i64 = 0;
        let mut y_6_8190: i64 = 0;
        let mut x_3_8192: i64 = 0;
        let mut x_4_8193: i64 = 0;
        let mut x_5_8194: i64 = 0;
        let mut d_3_8196: f64 = f64::NAN;
        let mut c_3_8198: i64 = 0;
        let mut c_4_8199: i64 = 0;
        let mut c_5_8200: i64 = 0;
        let mut b_3_8202: f64 = f64::NAN;
        let mut a_3_8204: f64 = f64::NAN;
        let mut a_4_8205: f64 = f64::NAN;
        let mut i_3_8207: i64 = 0;
        let mut i_4_8208: i64 = 0;
        let mut i_5_8209: i64 = 0;
        let mut p_3_8211: i64 = 0;
        let mut p_4_8212: f64 = f64::NAN;
        let mut j_3_8214: i64 = 0;
        let mut j_4_8215: i64 = 0;
        let mut q_3_8217: i64 = 0;
        let mut q_4_8218: f64 = f64::NAN;
        let mut g_3_8220: i64 = 0;
        let mut g_4_8221: f64 = f64::NAN;
        let mut g_5_8222: f64 = f64::NAN;
        let mut g_6_8223: f64 = f64::NAN;
        let mut g_7_8224: f64 = f64::NAN;
        let mut g_8_8225: f64 = f64::NAN;
        let mut e_3_8227: f64 = f64::NAN;
        let mut e_4_8228: R<S23> = <R<S23>>::u();
        let mut hi_3_8231: f64 = f64::NAN;
        let mut lo_3_8233: f64 = f64::NAN;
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
                g_3_8220 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8220, (a_3816 / d_3819));;
                    H_3825.set(g_3_8220, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8220, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8227 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8227 > 1.01) {
            i_3_8207 = 0;;
            'l5: while (i_3_8207 < A_3824.len()) {
                { let t0 = i_3_8207; let t1 = self.f_cl_590_1((0.45 + ((H_3825.get(i_3_8207) - 0.45) * e_3_8227)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8207; let t3 = self.f_cl_590_1((0.4 + ((U_3826.get(i_3_8207) - 0.4) * e_3_8227)), 0, 1); U_3826.set(t2, t3); };
                i_3_8207 = i_3_8207 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S22 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8192 = 0;;
        'l6: while (x_3_8192 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8192; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8192; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8186 = 0;;
            'l7: while (y_2_8186 < h_3809) {
                if (A_3824.get(((((y_2_8186 + 1) * s_3810) + x_3_8192) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8192) < 0) {
                        m_3827.ty_.r().seti(x_3_8192, y_2_8186);;
                    }
                    m_3827.by_.r().seti(x_3_8192, y_2_8186);;
                }
                y_2_8186 = y_2_8186 + 1;
            }
            x_3_8192 = x_3_8192 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8208 = 0;;
        'l8: while (i_4_8208 < 2) {
            c_3_8198 = 0;; y_3_8187 = 1;;
            'l9: while (y_3_8187 <= h_3809) {
                if (A_3824.get(((y_3_8187 * s_3810) + (if (i_4_8208 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8198 = c_3_8198 + 1;
                }
                y_3_8187 = y_3_8187 + 1;
            }
            q_3_8217 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8208; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8198 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_2((((c_3_8198 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8228 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8217 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8217 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8217 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8217 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8228.clone());
            d_3_8196 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8208 * 40) as f64));;
            x_4_8193 = 0;;
            'l10: while (x_4_8193 < q_3_8217) {
                u_3805 = (((x_4_8193 as f64) + 0.5) / (q_3_8217 as f64));;
                j_3_8214 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8193 as f64) * 1.35)))));;
                if (i_4_8208 != 0) {
                    j_3_8214 = ((w_3808 - 1) - j_3_8214);;
                }
                g_4_8221 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8204 = self.f_cl_590_2((m::pow(g_4_8221, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8193 as f64) * 0.17) / sx_3806) + d_3_8196), 3.0) * 2.0) + self.f_nz_591(((((x_4_8193 as f64) * 0.45) / sx_3806) + d_3_8196), 9.0))))), 0.05, 1);;
                a_4_8205 = (1.0 - ((1.0 - a_3_8204) * m::min(1.0, ((x_4_8193 as f64) / 3.0))));;
                b_3_8202 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8193 as f64) * 0.09) / sx_3806) + d_3_8196), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8188 = (h_3809 - 1);;
                'l11: while (y_4_8188 >= 0) {
                    if (A_3824.get(((((y_4_8188 + 1) * s_3810) + j_3_8214) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8188 as f64);;
                        }
                        lo_3829 = (y_4_8188 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8188 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8188 = y_4_8188 - 1;
                }
                if ((x_4_8193 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8193 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8228.m_.r().set(x_4_8193, (0.85 * m::min(1.0, (((x_4_8193 + 1) as f64) / 4.0))));;
                y_5_8189 = 0;;
                'l12: while (y_5_8189 < h_3809) {
                    'c12: {
                        g_5_8222 = (b_3_8202 + ((((y_5_8189 as f64) + 0.5) - b_3_8202) / (if ((y_5_8189 as f64) < b_3_8202) { a_4_8205 } else { (0.2 + (0.8 * a_4_8205)) })));;
                        p_3_8211 = i64f(m::floor(g_5_8222));;
                        if (((p_3_8211 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8211 > (-5))) {
                            p_3_8211 = 0;;
                        }
                        c_4_8199 = ((y_5_8189 * q_3_8217) + x_4_8193);;
                        if ((p_3_8211 < 0) || (p_3_8211 >= h_3809)) {
                            e_4_8228.k_.r().seti(c_4_8199, 0);;
                            break 'c12;
                        }
                        e_4_8228.p_.r().seti(c_4_8199, ((p_3_8211 * w_3808) + j_3_8214));;
                        g_6_8223 = ((0.5 + (self.f_nz_591((((((x_4_8193 as f64) * 0.1) / sx_3806) + ((y_5_8189 as f64) * 0.05)) + d_3_8196), ((((y_5_8189 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8193 as f64) * 0.31) / sx_3806) + d_3_8196), ((((y_5_8189 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8228.k_.get(); let t15 = c_4_8199; let t16 = self.f_cl_590_1((((g_6_8223 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8211 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8228.k_.get(); let t18 = c_4_8199; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8193 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8224 = self.f_cl_590_1((((p_3_8211 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8228.v_.get(); let t22 = c_4_8199; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8224)) + (0.4 * self.f_nz_591(((((x_4_8193 as f64) * 0.13) / sx_3806) + d_3_8196), ((((y_5_8189 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8208 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8189 = y_5_8189 + 1;
                }
                x_4_8193 = x_4_8193 + 1;
            }
            i_4_8208 = i_4_8208 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8209 = 0;;
        'l13: while (i_5_8209 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8209)) {
                y_6_8190 = 0;;
                'l14: while (y_6_8190 < h_3809) {
                    'c14: {
                        x_5_8194 = 0;;
                        'l15: while ((x_5_8194 < w_3808) && (A_3824.get((((y_6_8190 + 1) * s_3810) + (if (i_5_8209 != 0) { (w_3808 - x_5_8194) } else { (x_5_8194 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8190 * w_3808) + (if (i_5_8209 != 0) { ((w_3808 - 1) - x_5_8194) } else { x_5_8194 })), 1);;
                            x_5_8194 = x_5_8194 + 1;
                        }
                        if (x_5_8194 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8215 = 0;;
                        'l16: while ((j_4_8215 < 26) && ((x_5_8194 + j_4_8215) < w_3808)) {
                            c_5_8200 = (if (i_5_8209 != 0) { (((w_3808 - 1) - x_5_8194) - j_4_8215) } else { (x_5_8194 + j_4_8215) });;
                            g_8_8225 = ((0.45 + (self.f_nz_591(((((c_5_8200 as f64) * 0.09) / sx_3806) + ((i_5_8209 * 40) as f64)), ((((y_6_8190 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8200 as f64) * 0.3) / sx_3806), ((((y_6_8190 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8190 * w_3808) + c_5_8200); let t26 = m::max(m_3827.F_.r().get(((y_6_8190 * w_3808) + c_5_8200)), (1.0 - self.f_cl_590_1((((j_4_8215 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_3(g_8_8225, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8190 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8200 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_1(((((y_6_8190 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8215 = j_4_8215 + 1;
                        }
                    }
                    y_6_8190 = y_6_8190 + 1;
                }
            }
            i_5_8209 = i_5_8209 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8212 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8218 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8212) + (((v3_3804 - 0.5) * q_4_8218) * 0.4)));;
        lo_3_8233 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8231 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8233 = { let a_ = f_3799.rest_.get(); hi_3_8231 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3799.rest_.get(), lo_3_8233, hi_3_8231))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S15>, w_3834: f64, t_3835: f64) -> R<S15> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S22> = <R<S22>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8234: f64 = f64::NAN;
        let mut p_2_8235: i64 = 0;
        let mut p_3_8236: f64 = f64::NAN;
        let mut p_4_8237: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8238: i64 = 0;
        let mut a_3_8239: f64 = f64::NAN;
        let mut u_2_8240: f64 = f64::NAN;
        let mut u_3_8241: f64 = f64::NAN;
        let mut u_4_8242: f64 = f64::NAN;
        let mut i_3_8244: i64 = 0;
        let mut k_3_8246: f64 = f64::NAN;
        let mut k_4_8247: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8234 = self.f_cl_590_0(w_3834, 0.0, 1.0);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8234 < 0.004) {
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
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8234) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8234);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8234);;
        u_3837 = self.f_cl_590_1(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8234 < 0.004)) {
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
        if ((w_2_8234 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8234 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8238 = 0;;
            'l1: while (a_2_8238 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8238 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8235 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8235 > 0) && ((p_2_8235 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8235) - m_3841.ty_.r().geti(p_2_8235)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8238 = a_2_8238 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8236 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8236) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8236) as f64)) + (((m_3841.by_.r().getif(p_3_8236) - m_3841.ty_.r().getif(p_3_8236)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8239 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8237 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8237 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8244 = 0;;
            'l2: while (i_3_8244 < p_4_8237.len()) {
                'c2: {
                    u_2_8240 = (f_3833.ub_.get() - p_4_8237.at(i_3_8244)[0]);;
                    if (u_2_8240 < 0.0) {
                        break 'c2;
                    }
                    u_3_8241 = ((if (u_2_8240 < 0.07) { (u_2_8240 / 0.07) } else { m::exp(((-(u_2_8240 - 0.07)) * 4.2)) }) * p_4_8237.at(i_3_8244)[1]);;
                    if (u_3_8241 >= a_3_8239) {
                        a_3_8239 = u_3_8241;;
                        {  let t16 = ((if (((i_3_8244 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8244) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8244 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8244 = i_3_8244 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8242 = ((f_3833.ub_.get() - p_4_8237.at(1)[0]) - 0.03);;
                k_3_8246 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8242 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8242 < k_3_8246) { 1.0 } else { m::exp(((-(u_4_8242 - k_3_8246)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8247 = (self.f_cl_590_1(((w_2_8234 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8239 < 0.02) { 1e-9 } else { (a_3_8239 * k_4_8247) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8247)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_storm__930(&self, st_6572: &R<S5>, on_6573: bool, dt_6574: f64, t_6575: f64) -> R<S15> {
        let mut f_6576: R<S15> = <R<S15>>::u();
        f_6576 = { let t0 = st_6572.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(151)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((27 + 1) as f64)), top_: Cell::new(2.0), base_: Cell::new(18.0), ground_: Cell::new(27.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([18.0, 68.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(152)) })); st_6572.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if ((st_6572.d[30].get()).is_nan()) { ((if on_6573 { 1 } else { 0 }) as f64) } else { self.f_clamp_2((st_6572.d[30].get() + (if on_6573 { (dt_6574 / 4.0) } else { ((-dt_6574) / 6.0) })), 0.0, 1.0) }); st_6572.d[30].set(t2); };
        let _ = self.f_step_599(&f_6576, ((st_6572.d[30].get() * st_6572.d[30].get()) * (3.0 - (2.0 * st_6572.d[30].get()))), t_6575);
        {  let t3 = (if ((st_6572.d[31].get()).is_nan()) { ((if tr(f_6576.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2((st_6572.d[31].get() + ((if tr(f_6576.on_.get()) { (-dt_6574) } else { dt_6574 }) / 1.5)), 0.0, 1.0) }); st_6572.d[31].set(t3); };
        return f_6576.clone();
    }

    fn f_weather_973(&self, pg_6933: Sym, hr_6934: f64, first_6935: bool) {
        let l_g_WT_6297 = self.g_WT_6297.sl();
        let l_g_HW_6298 = self.g_HW_6298.sl();
        let mut i_6936: i64 = 0;
        let mut q_6938: f64 = f64::NAN;
        let mut sum_6939: f64 = f64::NAN;
        let mut e_6940: R<S18> = <R<S18>>::u();
        let mut sf_6941: R<S15> = <R<S15>>::u();
        let mut q_2_9662: f64 = f64::NAN;
        let mut q_3_9663: f64 = f64::NAN;
        let mut q_4_9664: f64 = f64::NAN;
        let mut q_5_9665: f64 = f64::NAN;
        let mut q_6_9666: f64 = f64::NAN;
        let mut i_2_9667: i64 = 0;
        let mut i_3_9668: i64 = 0;
        let mut i_4_9669: i64 = 0;
        let mut i_5_9670: i64 = 0;
        sum_6939 = 1e-9;
        if (self.g_S_6291.r().pg_.get() != pg_6933) {
            self.g_S_6291.r().pg_.set(pg_6933);;
            self.g_S_6291.r().d[0].set(0.0);;
        }
        { let t0 = self.g_S_6291.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6293.get()); t0.d[0].set(t2);  };
        q_6938 = (self.g_dt_6293.get() / 10.0);;
        i_6936 = 0;;
        'l1: while (i_6936 < 12) {
            self.g_S_6291.r().w_.r().set(i_6936, (if (self.g_PN_6289.get(i_6936) == pg_6933) { m::min(1.0, (self.g_S_6291.r().w_.r().get(i_6936) + q_6938)) } else { m::max(0.0, (self.g_S_6291.r().w_.r().get(i_6936) - q_6938)) }));;
            sum_6939 = (sum_6939 + self.g_S_6291.r().w_.r().get(i_6936));;
            i_6936 = i_6936 + 1;
        }
        i_2_9667 = 0;;
        'l2: while (i_2_9667 < 12) {
            l_g_WT_6297.set(i_2_9667, (self.g_S_6291.r().w_.r().get(i_2_9667) / sum_6939));;
            i_2_9667 = i_2_9667 + 1;
        }
        i_3_9668 = 0;;
        'l3: while (i_3_9668 < 3) {
            { let t3 = (self.g_S_6291.r().h_.get()); let t4 = i_3_9668; let t5 = self.f_clamp_2((self.g_S_6291.r().h_.r().get(i_3_9668) + ((if ((i_3_9668 as f64) == hr_6934) { self.g_dt_6293.get() } else { (-self.g_dt_6293.get()) }) / 9.0)), 0.0, 1.0); t3.set(t4, t5); };
            i_3_9668 = i_3_9668 + 1;
        }
        q_2_9662 = ((self.g_S_6291.r().h_.r().get(0) + self.g_S_6291.r().h_.r().get(1)) + self.g_S_6291.r().h_.r().get(2));;
        self.g_D_6294.set(self.f_sm_902((self.g_S_6291.r().h_.r().get(0) / q_2_9662)));;
        self.g_U_6295.set(self.f_sm_902((self.g_S_6291.r().h_.r().get(1) / q_2_9662)));;
        self.g_N_6296.set(self.f_sm_902((self.g_S_6291.r().h_.r().get(2) / q_2_9662)));;
        q_3_9663 = ((self.g_D_6294.get() + self.g_U_6295.get()) + self.g_N_6296.get());;
        self.g_D_6294.set((self.g_D_6294.get() / q_3_9663));;
        self.g_U_6295.set((self.g_U_6295.get() / q_3_9663));;
        self.g_N_6296.set((self.g_N_6296.get() / q_3_9663));;
        l_g_HW_6298.set(0, self.g_D_6294.get());;
        l_g_HW_6298.set(1, self.g_U_6295.get());;
        l_g_HW_6298.set(2, self.g_N_6296.get());;
        self.f_go_966_0(Sym(138), (if (pg_6933 == Sym(131)) { 1 } else { 0 }), 14, 13, 5, first_6935);
        self.f_go_966_0(Sym(139), (if (pg_6933 == Sym(140)) { 1 } else { 0 }), 12, 12, 5, first_6935);
        self.f_go_966_0(Sym(141), (if (pg_6933 == Sym(142)) { 1 } else { 0 }), 12, 12, 5, first_6935);
        self.f_go_966_1(Sym(143), { let t6 = self.g_WETS_6421.dg(pg_6933); if tr(t6) { t6 } else { 0.0 } }, 10, 15, 4, first_6935);
        self.f_go_966_1(Sym(144), (if (pg_6933 == Sym(145)) { 0.0 } else { { let t7 = self.g_WETS_6421.dg(pg_6933); if tr(t7) { t7 } else { 0.0 } } }), 11, 15, 4, first_6935);
        self.f_go_966_1(Sym(146), (if (pg_6933 == Sym(145)) { 1.0 } else { (if (pg_6933 == Sym(130)) { 0.3 } else { 0.0 }) }), 10, 9, 5, first_6935);
        self.f_go_966_0(Sym(147), (if (pg_6933 == Sym(131)) { 1 } else { 0 }), 14, 12, 6, first_6935);
        self.f_go_966_1(Sym(148), { let t8 = self.g_MIST_6420.dg(pg_6933); if tr(t8) { t8 } else { 0.0 } }, 12, 14, 4, first_6935);
        self.f_go_966_0(Sym(149), (if (pg_6933 == Sym(150)) { 1 } else { 0 }), 10, 9, 1, first_6935);
        i_4_9669 = 0;;
        'l4: while (i_4_9669 < 5) {
            q_4_9664 = (if (pg_6933 == self.g_FALLS_6422.get(i_4_9669)) { 1.0 } else { (if ((pg_6933 == Sym(130)) && (i_4_9669 == 0)) { 0.8 } else { 0.0 }) });;
            if first_6935 {
                self.g_S_6291.r().fr_.r().set(i_4_9669, q_4_9664);;
            } else {
                if (self.g_S_6291.r().fr_.r().get(i_4_9669) < q_4_9664) {
                    if (self.g_S_6291.r().d[0].get() > 3.0) {
                        self.g_S_6291.r().fr_.r().set(i_4_9669, m::min(q_4_9664, (self.g_S_6291.r().fr_.r().get(i_4_9669) + (self.g_dt_6293.get() / 9.0))));;
                    }
                } else {
                    self.g_S_6291.r().fr_.r().set(i_4_9669, m::max(q_4_9664, (self.g_S_6291.r().fr_.r().get(i_4_9669) - (self.g_dt_6293.get() / 7.0))));;
                }
            }
            i_4_9669 = i_4_9669 + 1;
        }
        self.g_LMP_6302.set({ let a_ = { let a_ = { let a_ = { let a_ = 0.0; self.g_MOON_6306.set(a_); a_ }; self.g_SUN_6305.set(a_); a_ }; self.g_HZE_6304.set(a_); a_ }; self.g_WD_6303.set(a_); a_ });;
        i_5_9670 = 0;;
        'l5: while (i_5_9670 < 12) {
            if tr({ let a_ = l_g_WT_6297.get(i_5_9670); q_5_9665 = a_; a_ }) {
                e_6940 = self.g_SC_6288.dg(self.g_PN_6289.get(i_5_9670));;
                self.g_LMP_6302.set((self.g_LMP_6302.get() + (q_5_9665 * (((e_6940.l_.get()[0] * self.g_D_6294.get()) + (e_6940.l_.get()[1] * self.g_U_6295.get())) + (e_6940.l_.get()[2] * self.g_N_6296.get())))));;
                self.g_WD_6303.set((self.g_WD_6303.get() + (q_5_9665 * e_6940.w_.get())));;
                self.g_HZE_6304.set((self.g_HZE_6304.get() + (q_5_9665 * e_6940.z_.get())));;
                self.g_SUN_6305.set((self.g_SUN_6305.get() + (q_5_9665 * e_6940.u_.get())));;
                self.g_MOON_6306.set((self.g_MOON_6306.get() + (q_5_9665 * e_6940.m_.get())));;
            }
            i_5_9670 = i_5_9670 + 1;
        }
        self.g_chop_6312.set(self.f_clamp_2(((self.g_WD_6303.get() - 0.34) * 1.45), 0.0, 1.0));;
        self.f_blend_967(&self.g_SK_6299.get(0), 968);
        self.f_blend_967(&self.g_SK_6299.get(1), 969);
        self.f_blend_967(&self.g_SK_6299.get(2), 970);
        self.f_blend_967(&self.g_WQ_6300, 971);
        self.f_blend_967(&self.g_RM_6301, 972);
        self.g_NLT_6373.set(self.f_clamp_2((((self.g_U_6295.get() * 0.9) + self.g_N_6296.get()) + (self.g_D_6294.get() * (self.g_LMP_6302.get() - 0.1))), 0.0, 1.0));;
        self.g_HZC_6307.set(self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), 0.55));;
        self.g_LC_6308.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6309.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6313.set((if (self.g_N_6296.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_WHT_6314.set(self.f_mx_903(&self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.82), &self.g_WQ_6300, (0.22 * self.g_N_6296.get())));;
        if ((pg_6933 == Sym(130)) || (pg_6933 == Sym(150))) {
            { let t9 = self.g_S_6291.get(); let t10 = t9.d[10].get(); let t11 = (t10 - self.g_dt_6293.get()); t9.d[10].set(t11);  };
            if (self.g_S_6291.r().d[10].get() <= 0.0) {
                { let t12 = self.g_S_6291.get(); let t13 = t12.d[12].get(); let n_ = t13 + 1.0; t12.d[12].set(n_);  };
                { let t14 = self.g_S_6291.get(); let t15 = (5.1 + (self.f_hs_900_1((self.g_S_6291.r().d[12].get() * 7.0)) * 2.0)); t14.d[10].set(t15); };
                self.g_S_6291.r().d[11].set(0.95);;
            }
        }
        self.g_S_6291.r().d[11].set(m::max(0.0, (self.g_S_6291.r().d[11].get() - self.g_dt_6293.get())));;
        q_6_9666 = (if (self.g_S_6291.r().d[11].get() > 0.6) { ((0.95 - self.g_S_6291.r().d[11].get()) / 0.35) } else { (self.g_S_6291.r().d[11].get() / 0.6) });;
        self.g_fl_6311.set((self.f_sm_902(q_6_9666) * (self.f_w_912(Sym(150)) + (self.f_w_912(Sym(130)) * 0.35))));;
        sf_6941 = self.f_storm__930(&self.g_S_6291.get(), (pg_6933 == Sym(150)), self.g_dt_6293.get(), self.g_t_6292.get());
        if (tr(sf_6941.on_.get()) && (pg_6933 != Sym(130))) {
            self.g_fl_6311.set(sf_6941.flash_.get());;
        }
        if (self.g_fl_6311.get() > 0.02) {
            {  let t16 = self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6311.get() * 0.4)); self.g_SK_6299.set(2, t16); };
            {  let t17 = self.f_mx_903(&self.g_SK_6299.get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6311.get() * 0.16)); self.g_SK_6299.set(1, t17); };
        }
    }

    fn f_n1_901_0(&self, x_6432: f64, s_6433: i64) -> f64 {
        let mut i_6434: i64 = 0;
        let mut f_6435: f64 = f64::NAN;
        let mut f_2_9363: f64 = f64::NAN;
        i_6434 = i64f(m::floor(x_6432));
        f_6435 = (x_6432 - (i_6434 as f64));
        f_2_9363 = ((f_6435 * f_6435) * (3.0 - (2.0 * f_6435)));;
        return ((self.f_hs_900_0((i_6434 + (s_6433 * 131))) * (1.0 - f_2_9363)) + (self.f_hs_900_0(((i_6434 + 1) + (s_6433 * 131))) * f_2_9363));
    }

    fn f_n1_901_1(&self, x_6432: f64, s_6433: f64) -> f64 {
        let mut i_6434: i64 = 0;
        let mut f_6435: f64 = f64::NAN;
        let mut f_2_9363: f64 = f64::NAN;
        i_6434 = i64f(m::floor(x_6432));
        f_6435 = (x_6432 - (i_6434 as f64));
        f_2_9363 = ((f_6435 * f_6435) * (3.0 - (2.0 * f_6435)));;
        return ((self.f_hs_900_1(((i_6434 as f64) + (s_6433 * 131.0))) * (1.0 - f_2_9363)) + (self.f_hs_900_1((((i_6434 + 1) as f64) + (s_6433 * 131.0))) * f_2_9363));
    }

    fn f_run_974(&self, pg_6942: Sym, hr_6943: f64, first_6944: bool) {
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let mut i_6945: i64 = 0;
        let mut q_6946: f64 = f64::NAN;
        let mut b_6947: R<S17> = <R<S17>>::u();
        let mut a_6948: bool = false;
        let mut i_2_9672: i64 = 0;
        let mut i_3_9673: i64 = 0;
        let mut i_4_9674: i64 = 0;
        let mut b_3_9676: f64 = f64::NAN;
        let mut b_4_9677: i64 = 0;
        let mut b_5_9678: R<S13> = <R<S13>>::u();
        let mut b_6_9679: R<S14> = <R<S14>>::u();
        let mut q_3_9681: f64 = f64::NAN;
        let mut q_4_9682: f64 = f64::NAN;
        let mut q_5_9683: f64 = f64::NAN;
        { let t0 = self.g_S_6291.get(); let t1 = t0.d[1].get(); let t2 = (t1 + (self.g_dt_6293.get() * (0.5 + (self.g_WD_6303.get() * 3.0)))); t0.d[1].set(t2);  };
        { let t3 = self.g_S_6291.get(); let t4 = t3.d[2].get(); let t5 = (t4 + (self.g_dt_6293.get() * (0.85 + (0.5 * self.g_chop_6312.get())))); t3.d[2].set(t5);  };
        { let t6 = self.g_S_6291.get(); let t7 = t6.d[3].get(); let t8 = (t7 + (self.g_dt_6293.get() * (0.8 + self.g_chop_6312.get()))); t6.d[3].set(t8);  };
        self.g_TH_6310.set({ let t9 = self.g_S_6291.get(); let t10 = self.f_wr_905((self.g_S_6291.r().d[4].get() + (self.g_dt_6293.get() * ((2.0 * 3.141592653589793) / 24.0))), (2.0 * 3.141592653589793)); t9.d[4].set(t10); t10 });;
        if tr(self.g_S_6291.r().d[7].get()) {
            { let t11 = self.g_S_6291.get(); let t12 = t11.d[6].get(); let t13 = (t12 - (self.g_dt_6293.get() / 5.0)); t11.d[6].set(t13);  };
            { let t14 = self.g_S_6291.get(); let t15 = t14.d[5].get(); let t16 = (t15 - (self.g_dt_6293.get() * 3.4)); t14.d[5].set(t16);  };
            if (self.g_S_6291.r().d[6].get() <= 0.0) {
                self.g_S_6291.r().d[6].set(0.0);;
                self.g_S_6291.r().d[7].set(0.0);;
            }
        } else {
            { let t17 = self.g_S_6291.get(); let t18 = t17.d[6].get(); let t19 = (t18 + (self.g_dt_6293.get() / 38.0)); t17.d[6].set(t19);  };
            { let t20 = self.g_S_6291.get(); let t21 = t20.d[5].get(); let t22 = (t21 + (self.g_dt_6293.get() * 0.55)); t20.d[5].set(t22);  };
            if (self.g_S_6291.r().d[6].get() >= 1.0) {
                self.g_S_6291.r().d[7].set(1.0);;
            }
        }
        i_6945 = 0;;
        'l1: while (i_6945 < self.g_CL__6351.len()) {
            b_6947 = self.g_CL__6351.get(i_6945);;
            q_6946 = self.g_S_6291.r().m_.r().get(i_6945);;
            if (b_6947._1_.get() == pg_6942) {
                if (q_6946 > 130.0) {
                    q_6946 = -38.0;;
                }
                { let t23 = (self.g_S_6291.r().m_.get()); let t24 = i_6945; let t25 = (q_6946 + self.f_clamp_2((b_6947._2_.get() - q_6946), (-9.0 * self.g_dt_6293.get()), (9.0 * self.g_dt_6293.get()))); t23.set(t24, t25); };
            } else {
                if (q_6946 < 131.0) {
                    self.g_S_6291.r().m_.r().set(i_6945, (q_6946 + (11.0 * self.g_dt_6293.get())));;
                }
            }
            i_6945 = i_6945 + 1;
        }
        i_2_9672 = 0;;
        'l2: while (i_2_9672 < 3) {
            q_3_9681 = (self.g_SHP_6366.at(i_2_9672).v_.get() * (1.0 + (self.g_WD_6303.get() * 0.4)));;
            a_6948 = ((pg_6942 == Sym(150)) || ((i_2_9672 != 1) && re_test("fog|storm|downpour|sleet", &self.st.str(pg_6942))));;
            b_3_9676 = self.g_S_6291.r().sh_.r().get(i_2_9672);;
            if ((b_3_9676 > -20.0) && (b_3_9676 < 130.0)) {
                self.g_S_6291.r().sh_.r().set(i_2_9672, (b_3_9676 + ((q_3_9681 * self.g_dt_6293.get()) * ((if a_6948 { 2 } else { 1 }) as f64))));;
            } else {
                if !a_6948 {
                    b_4_9677 = i64f({ let t26 = (self.g_S_6291.r().sh_.get()); let t27 = i_2_9672; let t28 = ((if (q_3_9681 > 0.0) { (-18) } else { 128 }) as f64); t26.set(t27, t28); t28 });;
                }
            }
            if (self.g_S_6291.r().sh_.r().get(i_2_9672) < (-20.5)) {
                self.g_S_6291.r().sh_.r().set(i_2_9672, -21.0);;
            }
            i_2_9672 = i_2_9672 + 1;
        }
        if ((re_test("clear|partly|windy|cloudy", &self.st.str(pg_6942)) && (hr_6943 < 2.0)) || ((self.g_S_6291.r().d[8].get() > -47.0) && (self.g_S_6291.r().d[8].get() < 140.0))) {
            if (self.g_S_6291.r().d[8].get() > 139.0) {
                self.g_S_6291.r().d[8].set(-60.0);;
                self.g_S_6291.r().d[9].set(11.0);;
            }
            if (self.g_S_6291.r().d[8].get() <= -47.0) {
                { let t29 = self.g_S_6291.get(); let t30 = t29.d[9].get(); let t31 = (t30 - self.g_dt_6293.get()); t29.d[9].set(t31);  };
                if (self.g_S_6291.r().d[9].get() < 0.0) {
                    self.g_S_6291.r().d[8].set(-46.0);;
                }
            } else {
                { let t32 = self.g_S_6291.get(); let t33 = t32.d[8].get(); let t34 = (t33 + (self.g_dt_6293.get() * (8.0 + (self.g_WD_6303.get() * 5.0)))); t32.d[8].set(t34);  };
            }
        }
        q_4_9682 = self.g_NEED_6417.dg(pg_6942);;
        { let t35 = self.g_S_6291.get(); let t36 = t35.d[22].get(); let t37 = (t36 + ((q_4_9682 - self.g_S_6291.r().d[22].get()) * m::min(1.0, (self.g_dt_6293.get() * 0.25)))); t35.d[22].set(t37);  };
        { let t38 = self.g_S_6291.get(); let t39 = ((m::sin((self.g_t_6292.get() * 2.1)) * self.f_clamp_2(((self.g_WD_6303.get() * 1.1) - 0.2), 0.0, 1.0)) * (0.55 + (0.45 * m::sin((self.g_t_6292.get() * 0.37))))); t38.d[23].set(t39); };
        q_5_9683 = self.f_w_912(Sym(156));;
        { let t40 = self.g_S_6291.get(); let t41 = (1.0 - ((q_5_9683 * 0.75) * self.f_sm_902(((self.f_n1_901_0((self.g_t_6292.get() / 6.5), 77) * 2.4) - 0.75)))); t40.d[24].set(t41); };
        if (self.g_S_6291.r().d[17].get() > 0.05) {
            i_3_9673 = 0;;
            'l3: while (i_3_9673 < 7) {
                b_5_9678 = self.g_S_6291.r().rn_.r().get(i_3_9673);;
                if b_5_9678.on_.get() {
                    {  let t42 = b_5_9678.y_.get(); let t43 = (t42 + ((self.g_dt_6293.get() * b_5_9678.v_.get()) * (0.45 + self.f_n1_901_1((b_5_9678.y_.get() / 5.0), b_5_9678.n_.get())))); b_5_9678.y_.set(t43);  };
                    if (b_5_9678.y_.get() > ((l_g_YB_6318.geti(127.min((i32f(b_5_9678.x_.get()) | i32i(0)))) + 12) as f64)) {
                        b_5_9678.on_.set(false);;
                    }
                } else {
                    if (self.f_hs_900_1(((b_5_9678.n_.get() * 1.7) + (i64f(m::floor(self.g_t_6292.get())) as f64))) < (self.g_S_6291.r().d[17].get() * 0.5)) {
                        b_5_9678.on_.set(true);;
                        {  let t44 = b_5_9678.n_.get(); let t45 = (t44 + 7.0); b_5_9678.n_.set(t45);  };
                        {  let t46 = (self.f_hs_900_1((b_5_9678.n_.get() * 3.1)) * 126.0); b_5_9678.x_.set(t46); };
                        {  let t47 = ((1.max(l_g_YT_6317.geti((i32f(b_5_9678.x_.get()) | i32i(0)))) as f64) + (self.f_hs_900_1(b_5_9678.n_.get()) * 12.0)); b_5_9678.y_.set(t47); };
                        {  let t48 = (9.0 + (11.0 * self.f_hs_900_1((b_5_9678.n_.get() * 5.0)))); b_5_9678.v_.set(t48); };
                    }
                }
                i_3_9673 = i_3_9673 + 1;
            }
        }
        if ((pg_6942 == Sym(130)) || (pg_6942 == Sym(133))) {
            { let t49 = self.g_S_6291.get(); let t50 = t49.d[27].get(); let t51 = (t50 - self.g_dt_6293.get()); t49.d[27].set(t51);  };
            if (self.g_S_6291.r().d[27].get() <= 0.0) {
                { let t52 = self.g_S_6291.get(); let t53 = (if (pg_6942 == Sym(130)) { (1.5 + (0.8 * self.f_hs_900_0(i64f(m::floor(self.g_t_6292.get()))))) } else { (4.5 + (3.0 * self.f_hs_900_0(i64f(m::floor(self.g_t_6292.get()))))) }); t52.d[27].set(t53); };
                b_6_9679 = self.g_S_6291.r().bu_.r().getf((self.g_S_6291.r().d[28].get() % 3.0));;
                b_6_9679.a_.set(0.0);;
                b_6_9679.k_.set((self.g_S_6291.r().d[28].get() % 2.0));;
                b_6_9679.n_.set(((self.g_S_6291.r().d[28].get() * 1.37) % 50.0));;
                b_6_9679.x_.set(vg(&([40.0, 60.0, 34.0]), ((i32f(self.g_S_6291.r().d[28].get()) >> (1 & 31)) % 3)));;
                { let t54 = self.g_S_6291.get(); let t55 = t54.d[28].get(); let n_ = t55 + 1.0; t54.d[28].set(n_);  };
            }
        }
        i_4_9674 = 0;;
        'l4: while (i_4_9674 < 3) {
            { let t56 = (self.g_S_6291.r().bu_.r().get(i_4_9674)); let t57 = t56.a_.get(); let t58 = (t57 + self.g_dt_6293.get()); t56.a_.set(t58);  };
            i_4_9674 = i_4_9674 + 1;
        }
    }

    fn f_fl__615(&self, v_4083: f64) -> i64 {
        let mut n_4084: i64 = 0;
        n_4084 = (i32f(v_4083) | i32i(0));
        return (if (v_4083 < (n_4084 as f64)) { (n_4084 - 1) } else { n_4084 });
    }

    fn f_rect_617(&self, x_4090: f64, y_4091: f64, w_4092: f64, h_4093: f64, c_4094: &Arr<f64>, a_4095: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4094 = c_4094.clone();
        let mut xa_4096: f64 = f64::NAN;
        let mut xb_4097: f64 = f64::NAN;
        let mut ya_4098: f64 = f64::NAN;
        let mut yb_4099: f64 = f64::NAN;
        let mut i_4100: f64 = f64::NAN;
        let mut j_4101: f64 = f64::NAN;
        let mut n_4102: f64 = f64::NAN;
        let mut r_4103: f64 = f64::NAN;
        let mut g_4104: f64 = f64::NAN;
        let mut b_4105: f64 = f64::NAN;
        let mut f_4106: bool = false;
        let mut x_2_8356: i64 = 0;
        let mut y_2_8357: i64 = 0;
        let mut w_2_8358: i64 = 0;
        let mut h_2_8359: i64 = 0;
        x_2_8356 = self.f_fl__615(x_4090);;
        y_2_8357 = self.f_fl__615(y_4091);;
        w_2_8358 = i64f(m::ceil(w_4092));;
        h_2_8359 = i64f(m::ceil(h_4093));;
        xa_4096 = (if ((x_2_8356 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8356 as f64) });
        xb_4097 = (if (((x_2_8356 + w_2_8358) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8356 + w_2_8358) as f64) });
        ya_4098 = (if ((y_2_8357 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8357 as f64) });
        yb_4099 = (if (((y_2_8357 + h_2_8359) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8357 + h_2_8359) as f64) });
        r_4103 = c_4094.get(0);
        g_4104 = c_4094.get(1);
        b_4105 = c_4094.get(2);
        f_4106 = (a_4095.is_nan() || (a_4095 >= 1.0));
        if (!f_4106 && !(a_4095 > 0.0)) {
            return;
        }
        j_4101 = ya_4098;;
        'l1: while (j_4101 < yb_4099) {
            n_4102 = xa_4096;; i_4100 = (((j_4101 * 128.0) + xa_4096) * 3.0);;
            'l2: while (n_4102 < xb_4097) {
                if f_4106 {
                    l_g_fb_5.setf(i_4100, r_4103);;
                    l_g_fb_5.setf((i_4100 + 1.0), g_4104);;
                    l_g_fb_5.setf((i_4100 + 2.0), b_4105);;
                } else {
                    l_g_fb_5.setif(i_4100, (i32f((((l_g_fb_5.getif(i_4100) as f64) + ((r_4103 - (l_g_fb_5.getif(i_4100) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 1.0), (i32f((((l_g_fb_5.getif((i_4100 + 1.0)) as f64) + ((g_4104 - (l_g_fb_5.getif((i_4100 + 1.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 2.0), (i32f((((l_g_fb_5.getif((i_4100 + 2.0)) as f64) + ((b_4105 - (l_g_fb_5.getif((i_4100 + 2.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                }
                n_4102 = n_4102 + 1.0; i_4100 = (i_4100 + 3.0);;
            }
            j_4101 = j_4101 + 1.0;
        }
    }

    fn f_hl_618_0(&self, x_4107: f64, y_4108: f64, w_4109: i64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, y_4108, (w_4109 as f64), 1.0, &c_4110, a_4111);
    }

    fn f_px_616_0(&self, x_4085: f64, y_4086: f64, c_4087: [f64; 3], a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087;
        let mut i_4089: i64 = 0;
        let mut x_2_8354: i64 = 0;
        let mut y_2_8355: i64 = 0;
        x_2_8354 = self.f_fl__615(x_4085);;
        y_2_8355 = self.f_fl__615(y_4086);;
        if (((((x_2_8354 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8354 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8355 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8355 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8355 * 128) + x_2_8354) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087[0]);;
            l_g_fb_5.set((i_4089 + 1), c_4087[1]);;
            l_g_fb_5.set((i_4089 + 2), c_4087[2]);;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087[0] - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087[1] - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087[2] - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_lite_964_0(&self, cx_6889: i64, cy_6890: i64, rx_6891: i64, ry_6892: i64, g_6893: f64, r1_6894: i64, g1_6895: f64, b1_6896: f64) {
        let mut ya_6897: i64 = 0;
        let mut yb_6898: i64 = 0;
        let mut xa_6899: i64 = 0;
        let mut xb_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut y_6902: i64 = 0;
        let mut d_6903: f64 = f64::NAN;
        let mut v_6904: f64 = f64::NAN;
        let mut i_6905: i64 = 0;
        let mut q_6906: f64 = f64::NAN;
        let mut f_6907: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9650: f64 = f64::NAN;
        let mut q_2_9652: f64 = f64::NAN;
        let mut q_3_9653: f64 = f64::NAN;
        if (g_6893 < 0.02) {
            return;
        }
        ya_6897 = 0.max((cy_6890 - ry_6892));
        yb_6898 = (64 - 1).min((cy_6890 + ry_6892));
        xa_6899 = 0.max((cx_6889 - rx_6891));
        xb_6900 = (128 - 1).min((cx_6889 + rx_6891));
        f_6907 = self.g_fb_5.clone();
        y_6902 = ya_6897;;
        'l1: while (y_6902 <= yb_6898) {
            v_6904 = (((y_6902 - cy_6890) as f64) / (ry_6892 as f64));;
            v_6904 = (v_6904 * v_6904);;
            x_6901 = xa_6899;; i_6905 = (((y_6902 * 128) + xa_6899) * 3);;
            'l2: while (x_6901 <= xb_6900) {
                'c2: {
                    d_6903 = (((x_6901 - cx_6889) as f64) / (rx_6891 as f64));;
                    d_2_9650 = ((1.0 - (d_6903 * d_6903)) - v_6904);;
                    if (d_2_9650 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9650 = (d_2_9650 * ((d_2_9650 * g_6893) * 255.0));;
                    q_6906 = ((f_6907.geti(i_6905) as f64) + (d_2_9650 * (r1_6894 as f64)));;
                    f_6907.set(i_6905, (if (q_6906 > 255.0) { 255.0 } else { q_6906 }));;
                    q_2_9652 = ((f_6907.geti((i_6905 + 1)) as f64) + (d_2_9650 * g1_6895));;
                    f_6907.set((i_6905 + 1), (if (q_2_9652 > 255.0) { 255.0 } else { q_2_9652 }));;
                    q_3_9653 = ((f_6907.geti((i_6905 + 2)) as f64) + (d_2_9650 * b1_6896));;
                    f_6907.set((i_6905 + 2), (if (q_3_9653 > 255.0) { 255.0 } else { q_3_9653 }));;
                }
                x_6901 = x_6901 + 1; i_6905 = (i_6905 + 3);;
            }
            y_6902 = y_6902 + 1;
        }
    }

    fn f_disc_620(&self, cx_4117: f64, cy_4118: i64, r_4119: i64, c_4120: &Arr<f64>, a_4121: f64) {
        let mut rr_4122: f64 = f64::NAN;
        let mut i_4123: i64 = 0;
        let mut j_4124: i64 = 0;
        let mut i_2_8362: i64 = 0;
        rr_4122 = (((r_4119 * r_4119) as f64) + ((r_4119 as f64) * 0.6));
        i_4123 = r_4119;
        j_4124 = (-r_4119);;
        'l1: while (j_4124 <= r_4119) {
            i_2_8362 = r_4119;;
            'l2: while ((i_2_8362 > 0) && ((((i_2_8362 * i_2_8362) + (j_4124 * j_4124)) as f64) > rr_4122)) {
                i_2_8362 = i_2_8362 - 1;
            }
            self.f_rect_617((cx_4117 - (i_2_8362 as f64)), ((cy_4118 + j_4124) as f64), (((2 * i_2_8362) + 1) as f64), 1.0, &c_4120, a_4121);
            j_4124 = j_4124 + 1;
        }
    }

    fn f_lite_964_1(&self, cx_6889: i64, cy_6890: i64, rx_6891: i64, ry_6892: i64, g_6893: f64, r1_6894: f64, g1_6895: f64, b1_6896: i64) {
        let mut ya_6897: i64 = 0;
        let mut yb_6898: i64 = 0;
        let mut xa_6899: i64 = 0;
        let mut xb_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut y_6902: i64 = 0;
        let mut d_6903: f64 = f64::NAN;
        let mut v_6904: f64 = f64::NAN;
        let mut i_6905: i64 = 0;
        let mut q_6906: f64 = f64::NAN;
        let mut f_6907: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9650: f64 = f64::NAN;
        let mut q_2_9652: f64 = f64::NAN;
        let mut q_3_9653: f64 = f64::NAN;
        if (g_6893 < 0.02) {
            return;
        }
        ya_6897 = 0.max((cy_6890 - ry_6892));
        yb_6898 = (64 - 1).min((cy_6890 + ry_6892));
        xa_6899 = 0.max((cx_6889 - rx_6891));
        xb_6900 = (128 - 1).min((cx_6889 + rx_6891));
        f_6907 = self.g_fb_5.clone();
        y_6902 = ya_6897;;
        'l1: while (y_6902 <= yb_6898) {
            v_6904 = (((y_6902 - cy_6890) as f64) / (ry_6892 as f64));;
            v_6904 = (v_6904 * v_6904);;
            x_6901 = xa_6899;; i_6905 = (((y_6902 * 128) + xa_6899) * 3);;
            'l2: while (x_6901 <= xb_6900) {
                'c2: {
                    d_6903 = (((x_6901 - cx_6889) as f64) / (rx_6891 as f64));;
                    d_2_9650 = ((1.0 - (d_6903 * d_6903)) - v_6904);;
                    if (d_2_9650 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9650 = (d_2_9650 * ((d_2_9650 * g_6893) * 255.0));;
                    q_6906 = ((f_6907.geti(i_6905) as f64) + (d_2_9650 * r1_6894));;
                    f_6907.set(i_6905, (if (q_6906 > 255.0) { 255.0 } else { q_6906 }));;
                    q_2_9652 = ((f_6907.geti((i_6905 + 1)) as f64) + (d_2_9650 * g1_6895));;
                    f_6907.set((i_6905 + 1), (if (q_2_9652 > 255.0) { 255.0 } else { q_2_9652 }));;
                    q_3_9653 = ((f_6907.geti((i_6905 + 2)) as f64) + (d_2_9650 * (b1_6896 as f64)));;
                    f_6907.set((i_6905 + 2), (if (q_3_9653 > 255.0) { 255.0 } else { q_3_9653 }));;
                }
                x_6901 = x_6901 + 1; i_6905 = (i_6905 + 3);;
            }
            y_6902 = y_6902 + 1;
        }
    }

    fn f_vl_619_0(&self, x_4112: f64, y_4113: f64, h_4114: i64, c_4115: &Arr<f64>, a_4116: f64) {
        self.f_rect_617(x_4112, y_4113, 1.0, (h_4114 as f64), &c_4115, a_4116);
    }

    fn f_streaks_929(&self, n_6559: i64, a_6560: f64, col_6561: &Arr<f64>, y0_6562: i64, y1_6563: i64, th_6564: f64, sd_6565: i64) {
        let mut i_6566: i64 = 0;
        let mut L_6567: f64 = f64::NAN;
        let mut x_6568: f64 = f64::NAN;
        let mut y_6569: f64 = f64::NAN;
        let mut b_6570: i64 = 0;
        let mut c_6571: f64 = f64::NAN;
        i_6566 = 0;
        'l1: while (i_6566 < n_6559) {
            L_6567 = (40.0 + (self.f_hs_900_0(((i_6566 * 3) + sd_6565)) * 46.0));
            x_6568 = (self.f_wr_905(((((i_6566 * 57) as f64) + (self.f_hs_900_0((i_6566 + sd_6565)) * 40.0)) + (self.g_S_6291.r().d[1].get() * (1.2 + self.f_hs_900_0((i_6566 * 7))))), 214.0) - 84.0);
            y_6569 = ((y0_6562 as f64) + (((y1_6563 - y0_6562) as f64) * self.f_hs_900_1((((i_6566 as f64) * 5.3) + (sd_6565 as f64)))));
            b_6570 = 0;;
            'l2: while ((b_6570 as f64) < L_6567) {
                c_6571 = ((th_6564 * m::pow(m::sin((((b_6570 as f64) / L_6567) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_901_0(((b_6570 as f64) / 9.0), (i_6566 + sd_6565))));;
                if (c_6571 > 0.4) {
                    self.f_vl_619_0((i64f(m::round((x_6568 + (b_6570 as f64)))) as f64), (i64f(m::round(y_6569)) as f64), i64f(m::round(c_6571)), &col_6561, a_6560);
                }
                b_6570 = b_6570 + 1;
            }
            i_6566 = i_6566 + 1;
        }
    }

    fn f_stamp_927(&self, M__6541: &Arr<Sym>, x0_6542: i64, y0_6543: f64, T_6544: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6545: i64 = 0;
        let mut x_6546: i64 = 0;
        let mut r_6547: Sym = Sym(0);
        let mut v_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut c_6550: Arr<f64> = <Arr<f64>>::u();
        y_6545 = 0;;
        'l1: while (y_6545 < M__6541.len()) {
            'c1: {
                r_6547 = M__6541.get(y_6545);;
                if (((y0_6543 + (y_6545 as f64)) < 0.0) || ((y0_6543 + (y_6545 as f64)) > 27.0)) {
                    break 'c1;
                }
                x_6546 = 0;;
                'l2: while (x_6546 < self.st.len(r_6547)) {
                    v_6548 = (self.st.code_at(r_6547, (x_6546 as f64)) - 48.0);;
                    if ((tr(v_6548) && ((x0_6542 + x_6546) >= 0)) && ((x0_6542 + x_6546) < 128)) {
                        p_6549 = (((((y0_6543 + (y_6545 as f64)) * 128.0) + (x0_6542 as f64)) + (x_6546 as f64)) * 3.0);
                        c_6550 = T_6544.getf((v_6548 - 1.0));
                        l_g_fb_5.setf(p_6549, c_6550.get(0));;
                        l_g_fb_5.setf((p_6549 + 1.0), c_6550.get(1));;
                        l_g_fb_5.setf((p_6549 + 2.0), c_6550.get(2));;
                    }
                    x_6546 = x_6546 + 1;
                }
            }
            y_6545 = y_6545 + 1;
        }
    }

    fn f_poly_904_0(&self, p_6440: &Arr<[f64; 2]>, x_6441: f64) -> f64 {
        let mut i_6442: i64 = 0;
        i_6442 = 1;
        'l1: while (i_6442 < p_6440.len()) {
            if (x_6441 <= p_6440.at(i_6442)[0]) {
                return (p_6440.at((i_6442 - 1))[1] + (((p_6440.at(i_6442)[1] - p_6440.at((i_6442 - 1))[1]) * (x_6441 - p_6440.at((i_6442 - 1))[0])) / (p_6440.at(i_6442)[0] - p_6440.at((i_6442 - 1))[0])));
            }
            i_6442 = i_6442 + 1;
        }
        return p_6440.at((p_6440.len() - 1))[1];
    }

    fn f_sheet_928(&self, n_6551: Sym, c_6552: &Arr<f64>, c2_6553: &Arr<f64>) {
        let mut a_6554: f64 = f64::NAN;
        let mut p_6555: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6556: i64 = 0;
        let mut y_6557: i64 = 0;
        let mut u_6558: i64 = 0;
        a_6554 = self.f_w_912(n_6551);
        if (a_6554 < 0.02) {
            return;
        }
        p_6555 = self.g_EDGE_6354.dg(n_6551);;
        x_6556 = 0;;
        'l1: while (x_6556 < 128) {
            'c1: {
                y_6557 = i64f(m::round(((self.f_poly_904_0(&p_6555, (x_6556 as f64)) + (5.0 * (self.f_n1_901_0((((x_6556 as f64) + (self.g_S_6291.r().d[1].get() * 1.5)) / 15.0), 31) - 0.5))) - ((1.0 - self.f_sm_902(a_6554)) * 32.0))));;
                if (y_6557 < 1) {
                    break 'c1;
                }
                self.f_vl_619_0((x_6556 as f64), 0.0, y_6557, &c_6552, f64::NAN);
                u_6558 = i64f(m::round((2.0 + (3.0 * self.f_n1_901_0((((x_6556 as f64) + self.g_S_6291.r().d[1].get()) / 21.0), 9)))));;
                self.f_vl_619_0((x_6556 as f64), ((y_6557 - u_6558) as f64), u_6558, &c2_6553, f64::NAN);
            }
            x_6556 = x_6556 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S15>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8264: f64 = f64::NAN;
        let mut u_4_8266: f64 = f64::NAN;
        let mut n_2_8268: i64 = 0;
        let mut n_3_8269: i64 = 0;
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
                n_2_8268 = 0;;
                'l3: while (n_2_8268 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8268), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8268) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8268) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8268) * hw_3880[2])));;
                    n_2_8268 = n_2_8268 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8264 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8264)) + (self.f_lum_601(&b_3889) * u_2_8264)));;
                    n_3_8269 = 0;;
                    'l4: while (n_3_8269 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8269) * (1.0 - u_2_8264)) + (b_3889.get(n_3_8269) * u_2_8264)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8269); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8269))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8269 = n_3_8269 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8266 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8266)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8266)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_8266)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S15>, hw_3846: [f64; 3]) {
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
        let mut q_2_8251: f64 = f64::NAN;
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
                    q_2_8251 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8251) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8251 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8251 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8251 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8251) * a_3865) + (H_3852.getf((q_2_8251 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8251 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8251 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8251) * a_3865) + (U_3853.getf((q_2_8251 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8251 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8251 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3892: &R<S15>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S15>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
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
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !tr(mask_3899.getf((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)))))) {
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

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S15>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S15>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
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
        let mut lean_2_8287: f64 = f64::NAN;
        let mut run_2_8288: i64 = 0;
        let mut x_3_8290: i64 = 0;
        let mut k_3_8292: i64 = 0;
        let mut k_4_8293: f64 = f64::NAN;
        let mut k_5_8294: i64 = 0;
        let mut k_6_8295: i64 = 0;
        let mut k_7_8296: i64 = 0;
        let mut y0_3_8298: f64 = f64::NAN;
        let mut g_3_8300: f64 = f64::NAN;
        let mut n_3_8302: f64 = f64::NAN;
        let mut y_3_8305: f64 = f64::NAN;
        let mut y_4_8306: i64 = 0;
        let mut v_3_8308: f64 = f64::NAN;
        let mut v_4_8309: f64 = f64::NAN;
        let mut xx_2_8310: f64 = f64::NAN;
        let mut d_2_8311: i64 = 0;
        let mut i_3_8313: i64 = 0;
        let mut bn_3_8315: i64 = 0;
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
                    if (!mask_3921.clone().some() || ((tr(mask_3921.getf(((y_3927 * bw_3919) + (x_3926 as f64)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0))))) {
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
        x_3_8290 = best_3942;;
        k_3_8292 = (x_3_8290 - X_3918);;
        y0_3_8298 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8292) as f64));;
        g_3_8300 = self.f_gnd_603_0(&f_3917, x_3_8290);;
        f_3917.bx_.set((x_3_8290 as f64));;
        f_3917.by_.set(y0_3_8298);;
        n_3_8302 = (g_3_8300 - y0_3_8298);;
        lean_2_8287 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8308 = 0.0;;
        run_2_8288 = 0;;
        xx_3944 = (x_3_8290 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8305 = (y0_3_8298 - 3.0);;
        'l3: while (y_3_8305 < g_3_8300) {
            if ({ let o_ = run_2_8288; run_2_8288 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8290 as f64))) > (3.0 + (n_3_8302 * 0.2))) { (if (xx_3944 > (x_3_8290 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8293 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8308 = (((d_3931 as f64) * (if (k_4_8293 < 0.3) { 0.2 } else { (if (k_4_8293 < 0.65) { 0.5 } else { (if (k_4_8293 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8287);;
                run_2_8288 = (if ((v_3_8308 * v_3_8308) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_0((xx_3944 + v_3_8308), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8294 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8305, (if (y_3_8305 < y0_3_8298) { (0.35 + (0.2 * ((y_3_8305 - y0_3_8298) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8294 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8294 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8294) {
                    self.f_put_606(bn_3935, y_3_8305, (if (y_3_8305 < y0_3_8298) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8294 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8305, v_3_8308]);
            y_3_8305 = y_3_8305 + 1.0;
        }
        bn_3_8315 = (if (n_3_8302 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8313 = 0;;
        'l5: while (i_3_8313 < bn_3_8315) {
            'c5: {
                k_6_8295 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8313 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8315 as f64))) * n_3_8302))));;
                if (k_6_8295 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8295)[0];;
                by_3937 = S_3940.at(k_6_8295)[1];;
                d_2_8311 = (if ((i_3_8313 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8311 = (-d_2_8311);;
                }
                len_3938 = m::min(((g_3_8300 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8302)))) as f64));;
                v_4_8309 = ((d_2_8311 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8310 = (bx_3936 + (d_2_8311 as f64));;
                y_4_8306 = 1;;
                'l6: while ((y_4_8306 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8310)), (by_3937 + (y_4_8306 as f64)), (0.72 - ((0.5 * (y_4_8306 as f64)) / len_3938)), &f_3917);
                    k_7_8296 = i64f(m::round(xx_2_8310));;
                    xx_2_8310 = (xx_2_8310 + (v_4_8309 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8310)) - k_7_8296)).abs() > 1) && ((y_4_8306 as f64) < len_3938)) {
                        self.f_put_606((k_7_8296 + d_2_8311), (by_3937 + (y_4_8306 as f64)), (0.66 - ((0.5 * (y_4_8306 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8306 = y_4_8306 + 1;
                }
            }
            i_3_8313 = i_3_8313 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S15>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_6986: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_6986 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_6986; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_6986) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_6986 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_6986 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_6986 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_6986 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S15>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Arr<f64>) {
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
        let mut q_2_8323: f64 = f64::NAN;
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
                    q_2_8323 = self.f_cl_590_1(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8323)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8323)), (hb_3968 + ((246.0 - hb_3968) * q_2_8323)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S15>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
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
        let mut e_2_8325: f64 = f64::NAN;
        let mut R_2_8326: f64 = f64::NAN;
        let mut x_3_8329: f64 = f64::NAN;
        let mut x_4_8330: f64 = f64::NAN;
        let mut v_3_8332: f64 = f64::NAN;
        let mut v_4_8333: f64 = f64::NAN;
        let mut v_5_8334: f64 = f64::NAN;
        let mut v_6_8335: f64 = f64::NAN;
        let mut v_7_8336: f64 = f64::NAN;
        let mut v_8_8337: f64 = f64::NAN;
        let mut y_3_8339: f64 = f64::NAN;
        let mut y_4_8340: f64 = f64::NAN;
        let mut E_2_8342: R<S23> = <R<S23>>::u();
        let mut q_2_8343: f64 = f64::NAN;
        let mut p_3_8345: f64 = f64::NAN;
        let mut j_3_8348: f64 = f64::NAN;
        let mut i_3_8352: f64 = f64::NAN;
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
            R_2_8326 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8332 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8326);;
                if (v_3_8332 > 0.0) {
                    v_3_8332 = (v_3_8332 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8332) * v_3_8332)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8339 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8339 < h_3988) && ((y_3_8339 + Y_3990) < f_3977.y1_.get())) && ((y_3_8339 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_1(((y_3_8339 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8329 = xa_4003;;
            'l4: while (x_3_8329 < xb_4004) {
                'c4: {
                    e_2_8325 = 0.0;;
                    if ((x_3_8329 < 0.0) || (x_3_8329 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8329 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8329 < 0.0) { (((y_3_8339 * L_4009) - 1.0) - x_3_8329) } else { (((y_3_8339 * M_4010) + x_3_8329) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8325 = E_4008.m_.r().getf((if (x_3_8329 < 0.0) { (-1.0 - x_3_8329) } else { (x_3_8329 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8339 * w_3987) + x_3_8329);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8329 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8329));;
                            } else {
                                if (x_3_8329 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8329 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8339 + Y_3990) * bw_3979) + x_3_8329) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8333 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8325 != 0.0) {
                        v_4_8333 = (v_4_8333 + ((E_4008.v_.r().getf(q_4000) - v_4_8333) * e_2_8325));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8329 + 50.0)) * m_3985.gy_.r().getf(y_3_8339));;
                        v_4_8333 = (v_4_8333 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8333))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8334 = ((((i64f(m::floor(((v_4_8333 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8334 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8334 = 7.99;;
                        }
                        k_3999 = (v_5_8334 - ((i32f(v_5_8334) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8334) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8333) | i32i(0));;
                        v_4_8333 = (v_4_8333 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8333 } else { (if (v_4_8333 > 0.68) { ((v_4_8333 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8335 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8335 = (v_6_8335 + ((hz_4013.get(0) - v_6_8335) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8335 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8336 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8336 = (v_7_8336 + ((hz_4013.get(1) - v_7_8336) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8336 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8337 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8337 = (v_8_8337 + ((hz_4013.get(2) - v_8_8337) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8337 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8329 = x_3_8329 + 1.0;
            }
            y_3_8339 = y_3_8339 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8340 = f_3977.y0_.get();;
            'l5: while (y_4_8340 < Y_3990) {
                x_4_8330 = f_3977.x0_.get();;
                'l6: while (x_4_8330 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8345 = (x_4_8330 - (X_3989 as f64));;
                        if ((p_3_8345 < (-L_4009)) || (p_3_8345 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8345 < 0.0) || (p_3_8345 >= w_3987)) {
                            E_2_8342 = m_3985.en_.r().get((if (p_3_8345 < 0.0) { 0 } else { 1 }));;
                            q_2_8343 = (if (p_3_8345 < 0.0) { (-1.0 - p_3_8345) } else { (p_3_8345 - w_3987) });;
                            if ((E_2_8342.k_.r().getf(q_2_8343) * m_3985.a_.r().get(E_2_8342.p_.r().getif(q_2_8343))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8345) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8348 = (((y_4_8340 * bw_3979) + x_4_8330) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8348 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8352 = (((Y_3990 * bw_3979) + x_4_8330) * 3.0);;
                        buf_3978.setif(j_3_8348, buf_3978.getif(i_3_8352));;
                        buf_3978.setif((j_3_8348 + 1.0), buf_3978.getif((i_3_8352 + 1.0)));;
                        buf_3978.setif((j_3_8348 + 2.0), buf_3978.getif((i_3_8352 + 2.0)));;
                    }
                    x_4_8330 = x_4_8330 + 1.0;
                }
                y_4_8340 = y_4_8340 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_sky_931(&self) {
        let mut y_6577: i64 = 0;
        let mut q_6578: f64 = f64::NAN;
        let mut c_6579: Arr<f64> = <Arr<f64>>::u();
        let mut i_6580: i64 = 0;
        let mut a_6581: f64 = f64::NAN;
        let mut x_6582: f64 = f64::NAN;
        let mut e_6583: R<S17> = <R<S17>>::u();
        let mut hi_6584: Arr<f64> = <Arr<f64>>::u();
        let mut md_6585: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6586: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6587: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_2_9403: i64 = 0;
        let mut y_3_9404: i64 = 0;
        let mut a_2_9407: f64 = f64::NAN;
        let mut a_3_9408: f64 = f64::NAN;
        let mut a_4_9409: f64 = f64::NAN;
        let mut a_5_9410: f64 = f64::NAN;
        let mut a_6_9411: f64 = f64::NAN;
        let mut i_3_9413: i64 = 0;
        y_6577 = 0;;
        'l1: while (y_6577 <= 27) {
            q_6578 = (((i64f(m::floor((((y_6577 as f64) / 27.0) * 13.0))) as f64) / 12.4) * 2.0);;
            c_6579 = (if (q_6578 < 1.0) { self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), q_6578) } else { self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), m::min(1.0, (q_6578 - 1.0))) });;
            self.f_hl_618_0(0.0, (y_6577 as f64), 128, &c_6579, f64::NAN);
            y_6577 = y_6577 + 1;
        }
        a_6581 = (self.g_N_6296.get() * self.f_clamp_2((((self.f_w_912(Sym(135)) + (self.f_w_912(Sym(156)) * 0.7)) + (self.f_w_912(Sym(133)) * 0.9)) + (self.f_w_912(Sym(142)) * 0.4)), 0.0, 1.0));;
        if (a_6581 > 0.05) {
            i_6580 = 0;;
            'l2: while (i_6580 < 34) {
                self.f_px_616_0((i64f(m::floor((self.f_hs_900_1((((i_6580 as f64) * 17.3) + 4.0)) * 128.0))) as f64), (i64f(m::floor((self.f_hs_900_1((((i_6580 as f64) * 29.7) + 8.0)) * 20.0))) as f64), (if ((i_6580 % 6) != 0) { [184.0, 200.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6581 * ((0.35 + (0.4 * self.f_hs_900_0(i_6580))) + (0.12 * m::sin(((self.g_t_6292.get() * 0.8) + (i_6580 as f64)))))));
                i_6580 = i_6580 + 1;
            }
        }
        a_2_9407 = (self.g_SUN_6305.get() * self.g_U_6295.get());;
        if (a_2_9407 > 0.02) {
            y_2_9403 = i64f(m::round(((24.0 + ((1.0 - a_2_9407) * 12.0)) + ((1.0 - self.g_S_6291.r().d[31].get()) * 14.0))));;
            self.f_lite_964_0(35, y_2_9403, 34, 17, (0.4 * a_2_9407), 1, 0.62, 0.25);
            self.f_disc_620(35.0, y_2_9403, 5, &self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 251.0, 216.0]), m::min(1.0, (a_2_9407 * 1.3))), f64::NAN);
        }
        a_3_9408 = (self.g_SUN_6305.get() * self.g_D_6294.get());;
        if (a_3_9408 > 0.02) {
            self.f_lite_964_0(6, 0, 44, 20, (0.28 * a_3_9408), 1, 0.95, 0.7);
        }
        a_4_9409 = ((self.g_MOON_6306.get() * self.g_N_6296.get()) * self.g_S_6291.r().d[31].get());;
        if (a_4_9409 > 0.03) {
            y_3_9404 = i64f(m::round((19.0 + ((1.0 - a_4_9409) * 14.0))));;
            self.f_lite_964_1(45, y_3_9404, 17, 14, (0.4 * a_4_9409), 0.6, 0.75, 1);
            self.f_disc_620(45.0, y_3_9404, 4, &self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 250.0, 228.0]), m::min(1.0, (a_4_9409 * 1.2))), f64::NAN);
            if (a_4_9409 > 0.7) {
                self.f_rect_617(43.0, ((y_3_9404 - 2) as f64), 2.0, 2.0, &Arr::of(vec![228.0, 220.0, 200.0]), f64::NAN);
                self.f_px_616_0(47.0, ((y_3_9404 + 1) as f64), [236.0, 228.0, 208.0], f64::NAN);
            }
        }
        hi_6584 = self.f_mx_903(&self.f_mx_903(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 180.0, 140.0]), 0.5), self.g_U_6295.get()), &self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25), self.g_N_6296.get());;
        md_6585 = self.f_mx_903(&self.f_mx_903(&Arr::of(vec![220.0, 235.0, 246.0]), &self.f_mx_903(&self.g_SK_6299.get(1), &Arr::of(vec![224.0, 128.0, 112.0]), 0.45), self.g_U_6295.get()), &self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), 0.6), self.g_N_6296.get());;
        lo_6586 = self.f_mx_903(&self.f_mx_903(&Arr::of(vec![168.0, 200.0, 228.0]), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.5), self.g_U_6295.get()), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.8), self.g_N_6296.get());;
        dk_6587 = Arr::<Arr<f64>>::of(vec![hi_6584.clone(), md_6585.clone(), lo_6586.clone()]);;
        a_5_9410 = self.f_w_912(Sym(135));;
        if (a_5_9410 > 0.03) {
            self.f_streaks_929(2, (a_5_9410 * 0.6), &self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), 0.6), 20, 23, 1.6, 3);
        }
        i_3_9413 = 0;;
        'l3: while (i_3_9413 < self.g_CL__6351.len()) {
            e_6583 = self.g_CL__6351.get(i_3_9413);;
            x_6582 = self.g_S_6291.r().m_.r().get(i_3_9413);;
            if ((x_6582 < 129.0) && (x_6582 > -40.0)) {
                self.f_stamp_927(&e_6583._0_.get(), i64f(m::round((x_6582 + (5.0 * m::sin(((self.g_t_6292.get() * 0.03) + ((i_3_9413 * 2) as f64))))))), e_6583._3_.get(), &dk_6587);
            }
            i_3_9413 = i_3_9413 + 1;
        }
        self.f_sheet_928(Sym(134), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.2), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.75));
        a_6_9411 = self.f_w_912(Sym(134));;
        if (a_6_9411 > 0.03) {
            self.f_streaks_929(4, (0.6 * a_6_9411), &self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), 0.35), 14, 21, 2.0, 5);
        }
        self.f_sheet_928(Sym(140), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.15), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.55));
        self.f_sheet_928(Sym(132), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.2), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.65));
        self.f_sheet_928(Sym(145), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.25), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.6));
        self.f_sheet_928(Sym(142), &self.f_mx_903(&self.g_SK_6299.get(0), &Arr::of(vec![80.0, 104.0, 140.0]), 0.4), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.5));
        self.f_sheet_928(Sym(131), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.4), &self.f_mx_903(&self.g_SK_6299.get(1), &self.g_SK_6299.get(2), 0.3));
        self.f_sheet_928(Sym(130), &self.f_mx_903(&self.g_SK_6299.get(0), &Arr::of(vec![20.0, 36.0, 48.0]), 0.16), &self.f_mx_903(&self.g_SK_6299.get(0), &self.g_SK_6299.get(1), 0.45));
        if tr(self.g_S_6291.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6291.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6294.get(), self.g_U_6295.get(), self.g_N_6296.get()], &Arr::<Arr<f64>>::of(vec![self.g_SK_6299.get(0), self.g_SK_6299.get(1), self.g_SK_6299.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_path_933(&self, x0_6597: i64, a_6598: f64, col_6599: &Arr<f64>) {
        let mut y_6600: i64 = 0;
        let mut q_6601: i64 = 0;
        let mut n_6602: f64 = f64::NAN;
        let mut m_6603: f64 = f64::NAN;
        let mut wd_6604: i64 = 0;
        y_6600 = (27 + 1);
        'l1: while (y_6600 < 51) {
            q_6601 = (y_6600 - 27);
            n_6602 = m::sin(((self.g_t_6292.get() * 1.2) + ((y_6600 as f64) * 1.7)));
            m_6603 = m::sin((((self.g_t_6292.get() * 0.9) + ((y_6600 as f64) * 2.9)) + 1.0));
            wd_6604 = (6 + i64f(m::round((((q_6601 as f64) * 0.35) + (2.4 * n_6602)))));
            self.f_hl_618_0((i64f(m::round((((x0_6597 as f64) - ((wd_6604 as f64) / 2.0)) + (m_6603 * (0.4 + ((q_6601 as f64) * 0.09)))))) as f64), (y_6600 as f64), wd_6604, &col_6599, (a_6598 * 0.85));
            if (((i32i(y_6600) & i32i(1)) != 0) && (m_6603 > 0.0)) {
                self.f_hl_618_0((i64f(m::round((((x0_6597 + (if (n_6602 > 0.0) { 7 } else { (-11) })) as f64) + ((q_6601 as f64) * 0.1)))) as f64), (y_6600 as f64), 4, &col_6599, (a_6598 * 0.5));
            }
            y_6600 = y_6600 + 1;
        }
    }

    fn f_px_616_1(&self, x_4085: f64, y_4086: f64, c_4087: &Arr<f64>, a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087.clone();
        let mut i_4089: i64 = 0;
        let mut x_2_8354: i64 = 0;
        let mut y_2_8355: i64 = 0;
        x_2_8354 = self.f_fl__615(x_4085);;
        y_2_8355 = self.f_fl__615(y_4086);;
        if (((((x_2_8354 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8354 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8355 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8355 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8355 * 128) + x_2_8354) * 3);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.set(i_4089, c_4087.get(0));;
            l_g_fb_5.set((i_4089 + 1), c_4087.get(1));;
            l_g_fb_5.set((i_4089 + 2), c_4087.get(2));;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.seti(i_4089, (i32f((((l_g_fb_5.geti(i_4089) as f64) + ((c_4087.get(0) - (l_g_fb_5.geti(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 1), (i32f((((l_g_fb_5.geti((i_4089 + 1)) as f64) + ((c_4087.get(1) - (l_g_fb_5.geti((i_4089 + 1)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4089 + 2), (i32f((((l_g_fb_5.geti((i_4089 + 2)) as f64) + ((c_4087.get(2) - (l_g_fb_5.geti((i_4089 + 2)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_q2_935(&self, x_6614: f64, y_6615: f64, lt_6616: &Arr<f64>, deep_6617: &Arr<f64>, a_6618: f64, p_6619: f64) {
        let mut a_6618 = a_6618;
        if (y_6615 > 51.0) {
            return;
        }
        if ((x_6614 < 27.0) && (y_6615 < 39.0)) {
            a_6618 = (a_6618 * (if (x_6614 < 23.0) { 0.3 } else { (0.3 + ((x_6614 - 22.0) * 0.14)) }));;
        }
        self.f_px_616_1(x_6614, y_6615, &lt_6616, a_6618);
        self.f_px_616_1(x_6614, (y_6615 + 1.0), &deep_6617, (a_6618 * 0.9));
        if (p_6619 > 0.5) {
            self.f_px_616_1(x_6614, (y_6615 + 2.0), &deep_6617, (a_6618 * 0.55));
        }
    }

    fn f_swells_934(&self, lt_6605: &Arr<f64>, deep_6606: &Arr<f64>) {
        let mut i_6607: i64 = 0;
        let mut p_6608: f64 = f64::NAN;
        let mut y_6609: f64 = f64::NAN;
        let mut x_6610: i64 = 0;
        let mut k_6611: i64 = 0;
        let mut n_6612: f64 = f64::NAN;
        let mut a_6613: f64 = f64::NAN;
        let mut a_2_9435: f64 = f64::NAN;
        a_6613 = ((0.55 - (0.2 * self.f_w_912(Sym(137)))) - (0.25 * self.f_w_912(Sym(150))));
        i_6607 = 0;;
        'l1: while (i_6607 < 4) {
            p_6608 = ((self.g_S_6291.r().d[2].get() / 14.0) + ((i_6607 as f64) / 4.0));;
            k_6611 = i64f(m::floor(p_6608));;
            p_6608 = (p_6608 - (k_6611 as f64));;
            y_6609 = (((27 + 2) as f64) + (23.0 * m::pow(p_6608, 1.7)));;
            a_2_9435 = (((0.48 - (0.2 * self.f_w_912(Sym(137)))) - (0.25 * self.f_w_912(Sym(150)))) * m::min(1.0, (p_6608 * 6.0)));;
            x_6610 = 0;;
            'l2: while (x_6610 < 128) {
                'c2: {
                    n_6612 = self.f_n1_901_0(((((x_6610 as f64) / 26.0) + ((k_6611 as f64) * 3.3)) + ((i_6607 * 9) as f64)), 6);;
                    if (n_6612 < 0.34) {
                        break 'c2;
                    }
                    self.f_q2_935((x_6610 as f64), (i64f(m::round((y_6609 + (1.8 * self.f_n1_901_0(((x_6610 as f64) / 21.0), (i_6607 + k_6611)))))) as f64), &lt_6605, &deep_6606, (a_2_9435 * m::min(1.0, ((n_6612 - 0.34) * 6.0))), p_6608);
                }
                x_6610 = x_6610 + 1;
            }
            i_6607 = i_6607 + 1;
        }
    }

    fn f_crest_936(&self, i_6620: i64) {
        let mut q_6621: f64 = f64::NAN;
        let mut y_6622: i64 = 0;
        let mut z_6623: f64 = f64::NAN;
        let mut u_6624: f64 = f64::NAN;
        let mut x_6625: i64 = 0;
        let mut wd_6626: i64 = 0;
        let mut g_6627: f64 = f64::NAN;
        let mut h_6628: f64 = f64::NAN;
        let mut j_6629: i64 = 0;
        let mut f_6630: f64 = f64::NAN;
        let mut e_6631: i64 = 0;
        let mut cx_6632: i64 = 0;
        let mut bd_6633: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6634: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6635: Arr<f64> = <Arr<f64>>::u();
        q_6621 = (((i_6620 as f64) + self.f_hs_900_1(((i_6620 as f64) * 3.7))) / 16.0);
        y_6622 = i64f(m::round((((27 + 4) as f64) + ((q_6621 * q_6621) * 21.0))));
        z_6623 = (0.4 + (q_6621 * 1.1));
        u_6624 = (0.5 + (0.5 * m::sin(((self.g_t_6292.get() * 0.9) + ((i_6620 as f64) * 2.1)))));
        wd_6626 = i64f(m::round((8.0 + (15.0 * z_6623))));
        g_6627 = self.f_w_912(Sym(130));
        h_6628 = ((self.g_chop_6312.get() * (0.35 + (0.65 * u_6624))) * (1.2 + ((2.0 + (3.4 * g_6627)) * z_6623)));
        if ((self.f_hs_900_1(((i_6620 as f64) * 9.1)) > (self.g_chop_6312.get() * 1.1)) || (h_6628 < 0.8)) {
            return;
        }
        x_6625 = i64f(m::round((self.f_wr_905(((self.f_hs_900_1(((i_6620 as f64) * 5.1)) * 190.0) + (self.g_S_6291.r().d[3].get() * (6.0 + (6.0 * z_6623)))), 190.0) - 34.0)));;
        bd_6633 = self.f_mx_903(&self.g_WQ_6300, &self.g_SK_6299.get(1), 0.4);;
        dk_6634 = self.f_mx_903(&self.g_WQ_6300, &Arr::of(vec![12.0, 36.0, 68.0]), 0.16);;
        cr_6635 = self.f_mx_903(&self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75), &self.g_WQ_6300, 0.08);;
        cx_6632 = i64f(m::round(((wd_6626 as f64) * 0.7)));;
        j_6629 = 0;;
        'l1: while (j_6629 < wd_6626) {
            'c1: {
                f_6630 = (if (j_6629 < cx_6632) { m::pow(((j_6629 as f64) / (cx_6632 as f64)), 1.7) } else { (1.0 - (((j_6629 - cx_6632) as f64) / ((wd_6626 - cx_6632) as f64))) });;
                e_6631 = i64f(m::round((h_6628 * f_6630)));;
                if (e_6631 < 1) {
                    break 'c1;
                }
                self.f_vl_619_0(((x_6625 + j_6629) as f64), ((y_6622 - e_6631) as f64), (e_6631 + 1), &(if (j_6629 < cx_6632) { bd_6633.clone() } else { dk_6634.clone() }), f64::NAN);
                if (((j_6629 as f64) > ((cx_6632 as f64) * 0.6)) && (j_6629 <= (cx_6632 + 1))) {
                    self.f_px_616_1(((x_6625 + j_6629) as f64), ((y_6622 - e_6631) as f64), &cr_6635, f64::NAN);
                }
                if ((e_6631 > 2) && (((j_6629 + i_6620) % 4) < 2)) {
                    self.f_px_616_1(((x_6625 + j_6629) as f64), ((y_6622 - (i32i(e_6631) >> (1 & 31))) as f64), &cr_6635, 0.55);
                }
            }
            j_6629 = j_6629 + 1;
        }
        self.f_hl_618_0((((x_6625 + cx_6632) - 3) as f64), ((y_6622 - i64f(m::round(h_6628))) as f64), 5, &cr_6635, f64::NAN);
        self.f_hl_618_0(((x_6625 + 1) as f64), ((y_6622 + 1) as f64), (i32i(wd_6626) >> (1 & 31)), &cr_6635, 0.4);
        if ((h_6628 > 4.0) && (u_6624 > 0.6)) {
            self.f_px_616_1((((x_6625 + cx_6632) - 2) as f64), (((y_6622 - i64f(m::round(h_6628))) - 1) as f64), &cr_6635, f64::NAN);
            self.f_px_616_1((((x_6625 + cx_6632) - 5) as f64), (((y_6622 - i64f(m::round(h_6628))) - 2) as f64), &cr_6635, 0.7);
        }
    }

    fn f_sea_932(&self) {
        let mut y_6588: i64 = 0;
        let mut q_6589: f64 = f64::NAN;
        let mut c_6590: Arr<f64> = <Arr<f64>>::u();
        let mut i_6591: i64 = 0;
        let mut x_6592: f64 = f64::NAN;
        let mut a_6593: f64 = f64::NAN;
        let mut top_6594: Arr<f64> = <Arr<f64>>::u();
        let mut deep_6595: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6596: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9416: i64 = 0;
        let mut y_3_9417: i64 = 0;
        let mut q_3_9419: f64 = f64::NAN;
        let mut q_4_9420: f64 = f64::NAN;
        let mut a_3_9423: f64 = f64::NAN;
        let mut a_4_9424: f64 = f64::NAN;
        let mut a_5_9425: f64 = f64::NAN;
        let mut i_3_9427: i64 = 0;
        let mut i_4_9428: i64 = 0;
        let mut x_3_9430: i64 = 0;
        top_6594 = self.f_mx_903(&self.g_SK_6299.get(2), &self.g_WQ_6300, 0.55);
        deep_6595 = self.f_mx_903(&self.g_WQ_6300, &Arr::of(vec![12.0, 48.0, 104.0]), (0.16 + (0.1 * self.g_D_6294.get())));
        lt_6596 = self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        y_6588 = (27 + 1);;
        'l1: while (y_6588 < 52) {
            q_6589 = ((i64f(m::floor((m::pow((((y_6588 - 27) as f64) / 23.0), 0.7) * 8.0))) as f64) / 8.0);;
            c_6590 = (if (q_6589 < 0.4) { self.f_mx_903(&top_6594, &self.g_WQ_6300, (q_6589 / 0.4)) } else { self.f_mx_903(&self.g_WQ_6300, &deep_6595, ((q_6589 - 0.4) / 0.6)) });;
            self.f_hl_618_0(0.0, (y_6588 as f64), 128, &c_6590, f64::NAN);
            y_6588 = y_6588 + 1;
        }
        self.f_hl_618_0(0.0, ((27 + 1) as f64), 128, &self.f_mx_903(&top_6594, &deep_6595, 0.4), f64::NAN);
        if (self.f_w_912(Sym(156)) > 0.04) {
            a_6593 = (self.f_w_912(Sym(156)) * (0.3 - (0.1 * self.g_N_6296.get())));;
            y_2_9416 = (27 + 2);;
            'l2: while (y_2_9416 < 51) {
                i_6591 = 0;;
                'l3: while (i_6591 < 2) {
                    x_6592 = (self.f_wr_905(((self.g_S_6291.r().d[1].get() * 3.4) + ((i_6591 * 88) as f64)), 176.0) - 44.0);;
                    q_3_9419 = (((y_2_9416 - 36) as f64) / 11.0);;
                    if ((q_3_9419 * q_3_9419) < 1.0) {
                        self.f_hl_618_0((i64f(m::round(((x_6592 - (((22 + (i_6591 * 6)) as f64) * m::sqrt((1.0 - (q_3_9419 * q_3_9419))))) + (3.0 * self.f_n1_901_0(((y_2_9416 as f64) / 2.0), i_6591))))) as f64), (y_2_9416 as f64), (40 + (i_6591 * 8)), &deep_6595, a_6593);
                    }
                    i_6591 = i_6591 + 1;
                }
                y_2_9416 = y_2_9416 + 1;
            }
        }
        a_3_9423 = (self.g_SUN_6305.get() * self.g_U_6295.get());;
        if (a_3_9423 > 0.05) {
            self.f_path_933(35, a_3_9423, &self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 240.0, 176.0]), 0.5));
        }
        a_4_9424 = (self.g_MOON_6306.get() * self.g_N_6296.get());;
        if (a_4_9424 > 0.05) {
            self.f_path_933(45, (a_4_9424 * 0.9), &self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])));
        }
        a_5_9425 = ((self.g_SUN_6305.get() * self.g_D_6294.get()) * (1.0 - (self.g_chop_6312.get() * 0.6)));;
        if (a_5_9425 > 0.05) {
            i_3_9427 = 0;;
            'l4: while (i_3_9427 < 44) {
                y_3_9417 = ((27 + 2) + i64f(m::floor((self.f_hs_900_1(((i_3_9427 as f64) * 7.7)) * 20.0))));;
                x_3_9430 = i64f(m::floor((self.f_hs_900_1(((i_3_9427 as f64) * 3.3)) * 128.0)));;
                q_4_9420 = m::sin(((self.g_t_6292.get() * (0.9 + self.f_hs_900_0(i_3_9427))) + ((i_3_9427 as f64) * 2.4)));;
                if (q_4_9420 > 0.1) {
                    self.f_hl_618_0((x_3_9430 as f64), (y_3_9417 as f64), (2 + (i32i((y_3_9417 - 27)) >> (3 & 31))), &Arr::of(vec![255.0, 255.0, 255.0]), ((q_4_9420 * 0.8) * a_5_9425));
                }
                i_3_9427 = i_3_9427 + 1;
            }
        }
        self.f_swells_934(&lt_6596, &deep_6595);
        if (self.g_chop_6312.get() > 0.04) {
            i_4_9428 = 0;;
            'l5: while (i_4_9428 < 16) {
                self.f_crest_936(i_4_9428);
                i_4_9428 = i_4_9428 + 1;
            }
        }
    }

    fn f_A_925(&self, col_6530: &Arr<f64>, z_6531: f64) -> Arr<f64> {
        let mut k_6532: f64 = f64::NAN;
        let mut m_6533: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6534: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9389: Arr<f64> = <Arr<f64>>::u();
        k_6532 = { let t0 = z_6531; if tr(t0) { t0 } else { 0.0 } };
        m_6533 = { let t1 = self.g_LC_6308.r().get(k_6532); if t1.some() { t1 } else { { let t2 = self.g_LC_6308.get(); let t3 = k_6532; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6534 = m_6533.get(ckey(&col_6530.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6534.clone().some() {
            return e_6534.clone();
        }
        e_2_9389 = self.f_C_1(&col_6530);;
        return { let t5 = col_6530.clone(); let t6 = self.f_mx_903(&Arr::<f64>::of(vec![((e_2_9389.get(0) * ((self.g_RM_6301.get(0) * 0.8) + 14.0)) / 224.0), ((e_2_9389.get(1) * ((self.g_RM_6301.get(1) * 0.8) + 14.0)) / 224.0), ((e_2_9389.get(2) * ((self.g_RM_6301.get(2) * 0.8) + 20.0)) / 224.0)]), &self.g_HZC_6307.get(), self.f_clamp_2((((self.g_HZE_6304.get() * (0.45 + (0.55 * k_6532))) * 1.1) + (k_6532 * 0.3)), 0.0, 0.95)); m_6533.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_sprite_623_0(&self, rows_4139: &Arr<Sym>, pal_4140: &R<S26>, x_4141: i64, y_4142: f64, flip_4143: bool, a_4144: f64) {
        let mut j_4145: i64 = 0;
        let mut i_4146: i64 = 0;
        let mut w_4147: Sym = Sym(0);
        let mut n_4148: i64 = 0;
        let mut col_4149: Arr<f64> = <Arr<f64>>::u();
        j_4145 = 0;
        'l1: while (j_4145 < rows_4139.len()) {
            i_4146 = 0;
            w_4147 = rows_4139.get(j_4145);
            n_4148 = self.st.len(w_4147);
            'l2: while (i_4146 < n_4148) {
                col_4149 = pal_4140.dg(self.st.char_at(w_4147, ((if flip_4143 { ((n_4148 - 1) - i_4146) } else { i_4146 }) as f64)));
                if col_4149.clone().some() {
                    self.f_px_616_1(((x_4141 + i_4146) as f64), (y_4142 + (j_4145 as f64)), &col_4149, a_4144);
                }
                i_4146 = i_4146 + 1;
            }
            j_4145 = j_4145 + 1;
        }
    }

    fn f_ship_937(&self, i_6636: i64) {
        let mut s_6637: R<S24> = <R<S24>>::u();
        let mut x_6638: i64 = 0;
        let mut y_6639: f64 = f64::NAN;
        let mut L_6640: f64 = f64::NAN;
        let mut c_6641: Arr<f64> = <Arr<f64>>::u();
        let mut P_6642: R<S26> = <R<S26>>::u();
        let mut k_6643: i64 = 0;
        let mut q_6644: f64 = f64::NAN;
        let mut fr_6645: bool = false;
        let mut z_6646: f64 = f64::NAN;
        let mut q_2_9443: f64 = f64::NAN;
        s_6637 = self.g_SHP_6366.get(i_6636);
        x_6638 = i64f(m::round(self.g_S_6291.r().sh_.r().get(i_6636)));
        L_6640 = self.f_clamp_2((((self.g_U_6295.get() * 0.8) + self.g_N_6296.get()) + (self.f_w_912(Sym(137)) * 0.5)), 0.0, 1.0);
        z_6646 = (if (i_6636 == 0) { 0.15 } else { 0.4 });
        if ((x_6638 < (-18)) || (x_6638 > 128)) {
            return;
        }
        y_6639 = ((s_6637.y_.get() - (s_6637.r_.r().len() as f64)) + ((if (m::sin(((self.g_t_6292.get() * 0.8) + ((i_6636 * 2) as f64))) > 0.5) { 1 } else { 0 }) as f64));;
        q_6644 = (self.f_clamp_2((1.0 - (m::abs((((x_6638 + 4) as f64) - self.g_S_6291.r().d[26].get())) / 9.0)), 0.0, 1.0) * self.g_S_6291.r().d[25].get());;
        fr_6645 = (i_6636 != 1);;
        P_6642 = { let t0: Arr<f64> = self.f_mx_903(&self.f_A_925(&Arr::of(vec![255.0, 255.0, 255.0]), z_6646), &Arr::of(vec![255.0, 248.0, 220.0]), q_6644); let t1: Arr<f64> = self.f_mx_903(&self.f_A_925(&Arr::of(vec![212.0, 220.0, 228.0]), z_6646), &Arr::of(vec![255.0, 232.0, 176.0]), (q_6644 * 0.8)); let t2: Arr<f64> = self.f_A_925(&Arr::of(vec![140.0, 108.0, 92.0]), z_6646); let t3: Arr<f64> = self.f_A_925(&(if (i_6636 != 0) { Arr::of(vec![216.0, 92.0, 76.0]) } else { Arr::of(vec![224.0, 100.0, 80.0]) }), z_6646); let t4: Arr<f64> = self.f_A_925(&Arr::of(vec![60.0, 92.0, 132.0]), z_6646); let t5: Arr<f64> = self.f_mx_903(&self.f_A_925(&Arr::of(vec![248.0, 248.0, 244.0]), z_6646), &Arr::of(vec![255.0, 248.0, 220.0]), q_6644); let t6: Arr<f64> = self.f_A_925(&Arr::of(vec![76.0, 84.0, 104.0]), z_6646); let t7: Arr<f64> = (if (i_6636 == 1) { self.f_mx_903(&self.f_A_925(&Arr::of(vec![108.0, 156.0, 188.0]), z_6646), &Arr::of(vec![255.0, 216.0, 120.0]), L_6640) } else { self.f_A_925(&Arr::of(vec![76.0, 152.0, 132.0]), z_6646) }); R::new(S26 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7)], x: Default::default() }) };;
        self.f_sprite_623_0(&s_6637.r_.get(), &P_6642, x_6638, y_6639, false, f64::NAN);
        if (L_6640 > 0.3) {
            self.f_px_616_0(((x_6638 + (if (i_6636 == 1) { 3 } else { 3 })) as f64), (y_6639 + ((if (i_6636 == 1) { 0 } else { (-1) }) as f64)), [255.0, 240.0, 168.0], L_6640);
            self.f_hl_618_0(((x_6638 + 2) as f64), (s_6637.y_.get() + 1.0), 3, &Arr::of(vec![255.0, 216.0, 128.0]), (L_6640 * 0.4));
        }
        if tr(s_6637.st_.get()) {
            c_6641 = self.f_A_925(&Arr::of(vec![200.0, 204.0, 212.0]), 0.5);;
            k_6643 = 0;;
            'l1: while (k_6643 < 5) {
                q_2_9443 = self.f_wr_905(((self.g_t_6292.get() * 0.5) + (k_6643 as f64)), 5.0);;
                self.f_px_616_1((((x_6638 + 7) as f64) - (q_2_9443 * (2.0 + (self.g_WD_6303.get() * 3.0)))), ((y_6639 - 1.0) - (q_2_9443 * (0.8 - (self.g_WD_6303.get() * 0.4)))), &c_6641, (0.7 * (1.0 - (q_2_9443 / 5.0))));
                self.f_hl_618_0((i64f(m::round((((x_6638 + 6) as f64) - (q_2_9443 * (2.0 + (self.g_WD_6303.get() * 3.0)))))) as f64), (i64f(m::round(((y_6639 - 1.0) - (q_2_9443 * (0.8 - (self.g_WD_6303.get() * 0.4)))))) as f64), 2, &c_6641, (0.5 * (1.0 - (q_2_9443 / 5.0))));
                k_6643 = k_6643 + 1;
            }
        }
        self.f_hl_618_0(((x_6638 - 4) as f64), s_6637.y_.get(), 4, &self.g_WHT_6314.get(), 0.35);
    }

    fn f_hl_618_1(&self, x_4107: f64, y_4108: f64, w_4109: f64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, y_4108, w_4109, 1.0, &c_4110, a_4111);
    }

    fn f_house_939(&self, x_6661: f64, y_6662: f64, ww_6663: f64, h_6664: f64, c_6665: &Arr<f64>, sn_6666: f64, i_6667: i64) {
        self.f_rect_617(x_6661, y_6662, ww_6663, h_6664, &c_6665, f64::NAN);
        self.f_hl_618_1(x_6661, (y_6662 - 1.0), ww_6663, &(if (sn_6666 > (0.15 + (0.6 * self.f_hs_900_1(((i_6667 as f64) * 3.7))))) { self.f_A_925(&Arr::of(vec![248.0, 251.0, 255.0]), 0.2) } else { self.f_A_925(&Arr::of(vec![220.0, 120.0, 100.0]), 0.35) }), f64::NAN);
        self.f_px_616_1((x_6661 + 1.0), (y_6662 + 1.0), &self.f_mx_903(&self.f_A_925(&Arr::of(vec![108.0, 136.0, 164.0]), 0.35), &Arr::of(vec![255.0, 228.0, 144.0]), (self.g_NLT_6373.get() * (if (self.f_hs_900_0(((i_6667 * 3) + 1)) > 0.2) { 1.0 } else { 0.2 }))), f64::NAN);
        if (h_6664 > 3.0) {
            self.f_px_616_1((x_6661 + ((if (ww_6663 > 3.0) { 2 } else { 1 }) as f64)), (y_6662 + 3.0), &self.f_mx_903(&self.f_A_925(&Arr::of(vec![108.0, 136.0, 164.0]), 0.35), &Arr::of(vec![255.0, 208.0, 112.0]), (self.g_NLT_6373.get() * (if (self.f_hs_900_0(((i_6667 * 5) + 2)) > 0.3) { 1.0 } else { 0.1 }))), f64::NAN);
        }
    }

    fn f_puffs_940(&self) {
        let mut a_6668: f64 = f64::NAN;
        let mut u_6669: f64 = f64::NAN;
        let mut i_6670: i64 = 0;
        let mut q_6671: f64 = f64::NAN;
        let mut x_6672: f64 = f64::NAN;
        let mut y_6673: f64 = f64::NAN;
        let mut c_6674: Arr<f64> = <Arr<f64>>::u();
        a_6668 = self.f_w_912(Sym(137));
        u_6669 = self.f_wr_905(self.g_t_6292.get(), 9.0);
        if (a_6668 < 0.3) {
            return;
        }
        c_6674 = self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);;
        i_6670 = 0;;
        'l1: while (i_6670 < 12) {
            'c1: {
                q_6671 = (u_6669 - ((i_6670 as f64) * 0.17));;
                if ((q_6671 < 0.0) || (q_6671 > 4.0)) {
                    break 'c1;
                }
                x_6672 = ((14.0 + ((q_6671 * 7.0) * (1.0 - (q_6671 * 0.09)))) + (self.f_hs_900_0(i_6670) * 2.0));;
                y_6673 = ((18.0 - (q_6671 * 1.1)) + ((self.f_hs_900_0((i_6670 * 3)) - 0.5) * (1.0 + (q_6671 * 1.8))));;
                self.f_hl_618_0((i64f(m::round(x_6672)) as f64), (i64f(m::round(y_6673)) as f64), (2 + i64f(m::round((q_6671 * 1.2)))), &c_6674, (a_6668 * (1.0 - (q_6671 / 4.0))));
                if ((i32i(i_6670) & i32i(1)) != 0) {
                    self.f_hl_618_0((i64f(m::round((x_6672 + 1.0))) as f64), (i64f(m::round((y_6673 - 1.0))) as f64), (1 + i64f(m::round(q_6671))), &c_6674, (a_6668 * (1.0 - (q_6671 / 4.0))));
                }
            }
            i_6670 = i_6670 + 1;
        }
    }

    fn f_land_938(&self) {
        let mut x_6647: i64 = 0;
        let mut y_6648: bool = false;
        let mut a_6649: i64 = 0;
        let mut b_6650: R<S27> = <R<S27>>::u();
        let mut c_6651: f64 = f64::NAN;
        let mut sn_6652: f64 = f64::NAN;
        let mut g_6653: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6654: Arr<f64> = <Arr<f64>>::u();
        let mut k1_6655: Arr<f64> = <Arr<f64>>::u();
        let mut k2_6656: Arr<f64> = <Arr<f64>>::u();
        let mut k3_6657: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6658: Arr<f64> = <Arr<f64>>::u();
        let mut li_6659: f64 = f64::NAN;
        let mut wet_6660: f64 = f64::NAN;
        let mut x_2_9446: i64 = 0;
        let mut x_3_9447: i64 = 0;
        let mut a_3_9449: i64 = 0;
        let mut y_3_9451: i64 = 0;
        let mut y_4_9452: i64 = 0;
        let mut y_5_9453: i64 = 0;
        let mut b_3_9455: i64 = 0;
        sn_6652 = self.f_sm_902(self.g_S_6291.r().d[13].get());
        g_6653 = self.f_A_925(&Arr::of(vec![124.0, 200.0, 140.0]), 0.2);
        g2_6654 = self.f_A_925(&Arr::of(vec![88.0, 168.0, 128.0]), 0.2);
        k1_6655 = self.f_A_925(&Arr::of(vec![216.0, 200.0, 192.0]), 0.15);
        k2_6656 = self.f_A_925(&Arr::of(vec![176.0, 156.0, 168.0]), 0.15);
        k3_6657 = self.f_A_925(&Arr::of(vec![140.0, 128.0, 160.0]), 0.15);
        wh_6658 = self.f_A_925(&Arr::of(vec![248.0, 251.0, 255.0]), 0.1);
        li_6659 = ((self.g_U_6295.get() * self.g_SUN_6305.get()) + (self.g_N_6296.get() * self.g_MOON_6306.get()));
        wet_6660 = self.g_S_6291.r().d[16].get();
        x_6647 = 98;;
        'l1: while (x_6647 < 128) {
            a_6649 = i64f(m::round(self.f_poly_904_0(&self.g_TWT_6370, (x_6647 as f64))));;
            y_6648 = (sn_6652 > (0.15 + (0.6 * self.f_hs_900_1(((x_6647 as f64) * 1.9)))));;
            self.f_vl_619_0((x_6647 as f64), (a_6649 as f64), (28 - a_6649), &(if y_6648 { self.f_A_925(&Arr::of(vec![228.0, 236.0, 248.0]), 0.55) } else { self.f_A_925(&Arr::of(vec![140.0, 192.0, 160.0]), 0.55) }), f64::NAN);
            if ((x_6647 % 5) < 2) {
                self.f_px_616_1((x_6647 as f64), (a_6649 as f64), &(if y_6648 { wh_6658.clone() } else { self.f_A_925(&Arr::of(vec![116.0, 172.0, 148.0]), 0.55) }), f64::NAN);
            }
            x_6647 = x_6647 + 1;
        }
        x_2_9446 = 0;;
        'l2: while (x_2_9446 < self.g_HOU_6372.len()) {
            b_6650 = self.g_HOU_6372.get(x_2_9446);;
            self.f_house_939(b_6650._0_.get(), b_6650._1_.get(), b_6650._2_.get(), b_6650._3_.get(), &self.f_A_925(&b_6650._4_.get(), 0.35), sn_6652, x_2_9446);
            x_2_9446 = x_2_9446 + 1;
        }
        self.f_hl_618_0(98.0, 28.0, 30, &self.f_A_925(&Arr::of(vec![200.0, 184.0, 180.0]), 0.4), f64::NAN);
        self.f_hl_618_0(99.0, 29.0, 7, &self.f_A_925(&Arr::of(vec![200.0, 184.0, 180.0]), 0.3), f64::NAN);
        self.f_rect_617(100.0, 26.0, 1.0, 3.0, &self.f_A_925(&Arr::of(vec![232.0, 108.0, 92.0]), 0.2), f64::NAN);
        if (self.g_NLT_6373.get() > 0.1) {
            self.f_px_616_0(100.0, 25.0, (if (m::sin((self.g_t_6292.get() * 1.4)) > 0.0) { [255.0, 144.0, 128.0] } else { [200.0, 108.0, 104.0] }), self.g_NLT_6373.get());
        }
        x_3_9447 = 0;;
        'l3: while (x_3_9447 < 26) {
            'c3: {
                a_3_9449 = i64f(m::round(((self.f_poly_904_0(&self.g_HTOP_6368, (x_3_9447 as f64)) + self.f_n1_901_0(((x_3_9447 as f64) / 2.0), 3)) - 0.5)));;
                b_3_9455 = i64f(m::round(self.f_poly_904_0(&self.g_HBOT_6369, (x_3_9447 as f64))));;
                if (b_3_9455 <= a_3_9449) {
                    break 'c3;
                }
                y_3_9451 = a_3_9449;;
                'l4: while (y_3_9451 <= b_3_9455) {
                    c_6651 = ((self.f_n1_901_0((((x_3_9447 as f64) / 2.6) + ((y_3_9451 as f64) / 9.0)), 12) + (if (x_3_9447 > 13) { 0.22 } else { 0.0 })) - (((y_3_9451 - a_3_9449) as f64) * 0.006));;
                    self.f_px_616_1((x_3_9447 as f64), (y_3_9451 as f64), &(if (c_6651 > 0.72) { k1_6655.clone() } else { (if (c_6651 > 0.4) { k2_6656.clone() } else { k3_6657.clone() }) }), f64::NAN);
                    y_3_9451 = y_3_9451 + 1;
                }
                if (x_3_9447 < 16) {
                    y_4_9452 = (if (x_3_9447 < 13) { 3 } else { 2 });;
                    self.f_vl_619_0((x_3_9447 as f64), (a_3_9449 as f64), y_4_9452, &(if (sn_6652 > (0.1 + (0.6 * self.f_hs_900_0((x_3_9447 * 3))))) { wh_6658.clone() } else { g_6653.clone() }), f64::NAN);
                    self.f_vl_619_0((x_3_9447 as f64), ((a_3_9449 + y_4_9452) as f64), (1 + (if (((x_3_9447 * 7) % 3) != 0) { 0 } else { 1 })), &(if (sn_6652 > (0.4 + (0.5 * self.f_hs_900_0((x_3_9447 * 5))))) { wh_6658.clone() } else { g2_6654.clone() }), f64::NAN);
                } else {
                    if (sn_6652 > (0.3 + (0.4 * self.f_hs_900_1((x_3_9447 as f64))))) {
                        self.f_px_616_1((x_3_9447 as f64), (a_3_9449 as f64), &wh_6658, f64::NAN);
                    }
                }
                if ((li_6659 > 0.1) && (x_3_9447 > 11)) {
                    self.f_px_616_1((x_3_9447 as f64), (a_3_9449 as f64), &self.g_RIM_6313.get(), (li_6659 * 0.8));
                }
            }
            x_3_9447 = x_3_9447 + 1;
        }
        self.f_rect_617(3.0, 17.0, 7.0, 5.0, &self.f_A_925(&Arr::of(vec![251.0, 248.0, 240.0]), 0.1), f64::NAN);
        self.f_vl_619_0(9.0, 17.0, 5, &self.f_A_925(&Arr::of(vec![200.0, 204.0, 212.0]), 0.1), f64::NAN);
        self.f_rect_617(2.0, 15.0, 9.0, 2.0, &self.f_A_925(&Arr::of(vec![228.0, 112.0, 92.0]), 0.1), f64::NAN);
        self.f_hl_618_0(3.0, 14.0, 7, &self.f_A_925(&Arr::of(vec![240.0, 140.0, 116.0]), 0.1), f64::NAN);
        if (sn_6652 > 0.1) {
            y_5_9453 = 0;;
            'l5: while (y_5_9453 < 27) {
                if ((sn_6652 > ((0.1 + (0.3 * ((i32f(((y_5_9453 as f64) / 9.0)) | i32i(0)) as f64))) + (0.25 * self.f_hs_900_0((y_5_9453 * 7))))) && ((y_5_9453 > 8) || ((y_5_9453 > 0) && (y_5_9453 < 8)))) {
                    self.f_px_616_1(((2 + (y_5_9453 % 9)) as f64), ((14 + (i32f(((y_5_9453 as f64) / 9.0)) | i32i(0))) as f64), &wh_6658, f64::NAN);
                }
                y_5_9453 = y_5_9453 + 1;
            }
        }
        self.f_rect_617(5.0, 18.0, 2.0, 2.0, &self.f_mx_903(&self.f_A_925(&Arr::of(vec![108.0, 148.0, 176.0]), 0.1), &Arr::of(vec![255.0, 224.0, 140.0]), self.g_NLT_6373.get()), f64::NAN);
        self.f_rect_617(11.0, 18.0, 2.0, 1.0, &self.f_A_925(&Arr::of(vec![216.0, 160.0, 80.0]), 0.1), f64::NAN);
        self.f_vl_619_0(13.0, 17.0, 3, &self.f_A_925(&Arr::of(vec![240.0, 192.0, 112.0]), 0.1), f64::NAN);
        self.f_puffs_940();
    }

    fn f_sprite_623_1(&self, rows_4139: &Arr<Sym>, pal_4140: &R<S28>, x_4141: i64, y_4142: i64, flip_4143: bool, a_4144: f64) {
        let mut j_4145: i64 = 0;
        let mut i_4146: i64 = 0;
        let mut w_4147: Sym = Sym(0);
        let mut n_4148: i64 = 0;
        let mut col_4149: Arr<f64> = <Arr<f64>>::u();
        j_4145 = 0;
        'l1: while (j_4145 < rows_4139.len()) {
            i_4146 = 0;
            w_4147 = rows_4139.get(j_4145);
            n_4148 = self.st.len(w_4147);
            'l2: while (i_4146 < n_4148) {
                col_4149 = pal_4140.dg(self.st.char_at(w_4147, ((if flip_4143 { ((n_4148 - 1) - i_4146) } else { i_4146 }) as f64)));
                if col_4149.clone().some() {
                    self.f_px_616_1(((x_4141 + i_4146) as f64), ((y_4142 + j_4145) as f64), &col_4149, a_4144);
                }
                i_4146 = i_4146 + 1;
            }
            j_4145 = j_4145 + 1;
        }
    }

    fn f_burst_942(&self, x0_6688: f64, y0_6689: i64, H0_6690: f64, q_6691: f64, n_6692: f64, wide_6693: i64) {
        let l_g_BH_6378 = self.g_BH_6378.sl();
        let mut k_6694: i64 = 0;
        let mut h_6695: f64 = f64::NAN;
        let mut y_6696: i64 = 0;
        let mut x_6697: i64 = 0;
        let mut u_6698: f64 = f64::NAN;
        let mut ln_6699: f64 = f64::NAN;
        let mut p_6700: f64 = f64::NAN;
        let mut c2_6701: Arr<f64> = <Arr<f64>>::u();
        let mut Wd_6702: i64 = 0;
        let mut top_6703: f64 = f64::NAN;
        let mut k_2_9463: i64 = 0;
        let mut k_3_9464: i64 = 0;
        let mut k_4_9465: i64 = 0;
        let mut u_3_9467: f64 = f64::NAN;
        let mut u_4_9468: f64 = f64::NAN;
        let mut p_3_9470: f64 = f64::NAN;
        let mut h_3_9472: f64 = f64::NAN;
        let mut h_4_9473: f64 = f64::NAN;
        let mut y_2_9474: f64 = f64::NAN;
        c2_6701 = self.f_mx_903(&self.g_WHT_6314.get(), &self.g_WQ_6300, 0.28);
        Wd_6702 = i64f(m::round(((wide_6693 as f64) * 1.25)));
        top_6703 = 0.0;
        if ((q_6691 <= 0.0) || (q_6691 > 2.4)) {
            return;
        }
        k_6694 = (-Wd_6702);;
        'l1: while (k_6694 <= Wd_6702) {
            u_6698 = ((k_6694 as f64) / ((Wd_6702 as f64) + 0.5));;
            p_6700 = ((0.72 + (0.24 * m::abs(u_6698))) + (0.14 * self.f_n1_901_0((((k_6694 as f64) / 1.7) + n_6692), 3)));;
            h_6695 = (((m::max(0.0, (1.0 - m::sq(((q_6691 - p_6700) / p_6700)))) * H0_6690) * (1.0 - ((0.75 * u_6698) * u_6698))) * ((0.22 + (0.3 * self.f_n1_901_0((((k_6694 as f64) / 3.1) + (n_6692 * 3.0)), 4))) + (0.72 * m::pow(self.f_n1_901_0((((k_6694 as f64) / 1.3) + (n_6692 * 5.0)), 5), 1.5))));;
            l_g_BH_6378.set((k_6694 + 40), h_6695);;
            if (h_6695 > top_6703) {
                top_6703 = h_6695;;
            }
            k_6694 = k_6694 + 1;
        }
        y_6696 = 0;;
        'l2: while ((y_6696 as f64) < top_6703) {
            ln_6699 = ((5.0 * self.g_WD_6303.get()) * m::pow(((y_6696 as f64) / H0_6690), 1.6));;
            p_3_9470 = (0.5 + ((0.75 * (y_6696 as f64)) / H0_6690));;
            x_6697 = (-(i64f(m::ceil(((Wd_6702 as f64) * p_3_9470)))));;
            'l3: while ((x_6697 as f64) <= ((Wd_6702 as f64) * p_3_9470)) {
                'c3: {
                    k_2_9463 = i64f(m::round(((x_6697 as f64) / p_3_9470)));;
                    if (((k_2_9463 < (-Wd_6702)) || (k_2_9463 > Wd_6702)) || ((y_6696 as f64) >= l_g_BH_6378.get((k_2_9463 + 40)))) {
                        break 'c3;
                    }
                    h_3_9472 = ((y_6696 as f64) / l_g_BH_6378.get((k_2_9463 + 40)));;
                    u_3_9467 = ((self.f_n1_901_0((((x_6697 as f64) / 1.6) + (n_6692 * 2.0)), 6) * 0.6) + (self.f_n1_901_0(((((y_6696 as f64) / 1.8) - (q_6691 * 6.0)) + ((k_2_9463 as f64) * 0.7)), 7) * 0.4));;
                    if ((h_3_9472 > 0.45) && (u_3_9467 < ((h_3_9472 - 0.45) * 0.75))) {
                        break 'c3;
                    }
                    self.f_px_616_1(((x0_6688 + (x_6697 as f64)) + ln_6699), ((y0_6689 - y_6696) as f64), &(if (u_3_9467 < 0.3) { c2_6701.clone() } else { self.g_WHT_6314.get() }), f64::NAN);
                }
                x_6697 = x_6697 + 1;
            }
            y_6696 = y_6696 + 1;
        }
        k_3_9464 = 0;;
        'l4: while (k_3_9464 < 9) {
            u_4_9468 = ((self.f_hs_900_1(((k_3_9464 as f64) + n_6692)) * 2.0) - 1.0);;
            y_2_9474 = ((H0_6690 * (0.5 + (0.75 * self.f_hs_900_1((((k_3_9464 * 3) as f64) + n_6692))))) * m::max(0.0, (1.0 - m::sq(((q_6691 - 0.95) / 0.95)))));;
            if (y_2_9474 > 4.0) {
                self.f_rect_617(((x0_6688 + ((u_4_9468 * (wide_6693 as f64)) * (0.8 + (q_6691 * 0.5)))) + (((5.0 * self.g_WD_6303.get()) * q_6691) * 0.7)), ((y0_6689 as f64) - y_2_9474), ((if ((k_3_9464 % 3) != 0) { 1 } else { 2 }) as f64), 1.0, &self.g_WHT_6314.get(), 0.85);
            }
            k_3_9464 = k_3_9464 + 1;
        }
        h_4_9473 = self.f_clamp_2((1.0 - (q_6691 / 2.4)), 0.0, 1.0);;
        k_4_9465 = (-(i64f(m::round(((wide_6693 as f64) * 1.6)))));;
        'l5: while ((k_4_9465 as f64) < ((wide_6693 as f64) * 1.6)) {
            if (self.f_n1_901_0((((k_4_9465 as f64) / 3.0) + n_6692), 8) > 0.3) {
                self.f_vl_619_0((i64f(m::round((x0_6688 + (k_4_9465 as f64)))) as f64), ((y0_6689 - 1) as f64), 2, &self.g_WHT_6314.get(), h_4_9473);
            }
            k_4_9465 = k_4_9465 + 1;
        }
    }

    fn f_reef_941(&self) {
        let mut P_6675: R<S28> = <R<S28>>::u();
        let mut x0_6676: i64 = 0;
        let mut y0_6677: i64 = 0;
        let mut p_6678: f64 = f64::NAN;
        let mut q_6679: f64 = f64::NAN;
        let mut i_6680: i64 = 0;
        let mut r_6683: f64 = f64::NAN;
        let mut e_6684: f64 = f64::NAN;
        let mut x_6685: i64 = 0;
        let mut k_6686: f64 = f64::NAN;
        let mut big_6687: f64 = f64::NAN;
        let mut k_3_9462: f64 = f64::NAN;
        P_6675 = { let t0: Arr<f64> = self.f_A_925(&Arr::of(vec![200.0, 184.0, 188.0]), 0.1); let t1: Arr<f64> = self.f_A_925(&Arr::of(vec![148.0, 136.0, 164.0]), 0.1); let t2: Arr<f64> = self.f_A_925(&Arr::of(vec![108.0, 100.0, 136.0]), 0.1); R::new(S28 { d: [JC::new(t0), JC::new(t1), JC::new(t2)], x: Default::default() }) };
        x0_6676 = 33;
        y0_6677 = 30;
        q_6679 = 9.0;
        big_6687 = (0.7 + (self.g_WD_6303.get() * 0.8));
        if (self.g_S_6291.r().d[13].get() > 0.02) {
            {  let t3 = self.f_mx_903(&P_6675.d[0].get(), &self.f_A_925(&Arr::of(vec![248.0, 251.0, 255.0]), 0.1), self.f_sm_902(self.g_S_6291.r().d[13].get())); P_6675.d[0].set(t3); };
        }
        i_6680 = 0;;
        'l1: while (i_6680 < 4) {
            p_6678 = self.f_wr_905(((self.g_S_6291.r().d[2].get() / 14.0) + ((i_6680 as f64) / 4.0)), 1.0);;
            k_6686 = ((p_6678 - 0.43) * 14.0);;
            if ((k_6686 >= (-0.6)) && (k_6686 < q_6679)) {
                q_6679 = k_6686;;
                self.g_S_6291.r().d[29].set(((i_6680 as f64) * 3.7));;
            }
            i_6680 = i_6680 + 1;
        }
        self.f_sprite_623_1(&self.g_REEF_6376, &P_6675, x0_6676, y0_6677, false, f64::NAN);
        r_6683 = self.f_clamp_2((q_6679 / 1.6), 0.0, 1.0);;
        e_6684 = (self.f_clamp_2((1.0 - ((q_6679 - 1.0) / 2.6)), 0.0, 1.0) * ((1.0 - (0.6 * self.f_w_912(Sym(150)))) - (0.4 * self.f_w_912(Sym(137)))));;
        if (q_6679 < 0.0) {
            e_6684 = 0.0;;
        }
        x_6685 = (-5);;
        'l2: while (x_6685 < 27) {
            k_3_9462 = self.f_n1_901_0((((x_6685 as f64) / 3.0) + 7.0), 3);;
            if (k_3_9462 > 0.25) {
                self.f_hl_618_0(((x0_6676 + x_6685) as f64), (((y0_6677 + 5) + (if (k_3_9462 > 0.7) { 1 } else { 0 })) as f64), 1, &self.g_WHT_6314.get(), (0.4 + (0.5 * e_6684)));
            }
            if ((e_6684 > 0.05) && (((x_6685 - 11).abs() as f64) < (4.0 + (r_6683 * 13.0)))) {
                self.f_px_616_1(((x0_6676 + x_6685) as f64), (((y0_6677 + 6) + (if (k_3_9462 > 0.5) { 1 } else { 0 })) as f64), &self.g_WHT_6314.get(), e_6684);
                if (k_3_9462 < 0.5) {
                    self.f_px_616_1(((x0_6676 + x_6685) as f64), ((y0_6677 + 7) as f64), &self.g_WHT_6314.get(), (e_6684 * 0.6));
                }
            }
            x_6685 = x_6685 + 1;
        }
        if ((q_6679 > 0.0) && (q_6679 < 2.2)) {
            self.f_burst_942(((x0_6676 + 9) as f64), (y0_6677 + 5), ((7.0 * big_6687) * (1.0 - (0.5 * self.f_w_912(Sym(150))))), q_6679, self.g_S_6291.r().d[29].get(), 8);
        }
    }

    fn f_gulls_950(&self) {
        let mut i_6759: i64 = 0;
        let mut x_6760: i64 = 0;
        let mut y_6761: i64 = 0;
        let mut u_6762: i64 = 0;
        let mut c_6763: Arr<f64> = <Arr<f64>>::u();
        let mut d_6764: Arr<f64> = <Arr<f64>>::u();
        c_6763 = self.f_A_925(&Arr::of(vec![255.0, 255.0, 255.0]), 0.05);
        d_6764 = self.f_A_925(&Arr::of(vec![124.0, 140.0, 168.0]), 0.05);
        if ((self.g_S_6291.r().d[8].get() < -48.0) || (self.g_S_6291.r().d[8].get() > 140.0)) {
            return;
        }
        i_6759 = 0;;
        'l1: while (i_6759 < 4) {
            x_6760 = i64f(m::round((self.g_S_6291.r().d[8].get() + self.g_GULL_6388.at(i_6759)[0])));;
            y_6761 = i64f(m::round(((20.0 + self.g_GULL_6388.at(i_6759)[1]) + (2.0 * m::sin(((self.g_t_6292.get() * 0.6) + (i_6759 as f64)))))));;
            u_6762 = i64f(m::round(((1.5 * m::sin(((self.g_t_6292.get() * (4.0 + ((i_6759 as f64) * 0.3))) + ((i_6759 as f64) * 1.9)))) * (if (m::sin(((self.g_t_6292.get() * 0.5) + (i_6759 as f64))) > (-0.3)) { 1.0 } else { 0.3 }))));;
            self.f_hl_618_0(((x_6760 - 1) as f64), (y_6761 as f64), 3, &c_6763, f64::NAN);
            self.f_px_616_1(((x_6760 + 2) as f64), (y_6761 as f64), &self.f_A_925(&Arr::of(vec![240.0, 168.0, 72.0]), f64::NAN), f64::NAN);
            self.f_px_616_1(((x_6760 - 2) as f64), ((y_6761 - (if (u_6762 > 0) { 1 } else { 0 })) as f64), &c_6763, f64::NAN);
            self.f_px_616_1(((x_6760 - 3) as f64), ((y_6761 - u_6762) as f64), &c_6763, f64::NAN);
            self.f_px_616_1(((x_6760 - 4) as f64), ((y_6761 - u_6762) as f64), &d_6764, f64::NAN);
            self.f_px_616_1(((x_6760 + 1) as f64), ((y_6761 - 1) as f64), &c_6763, f64::NAN);
            self.f_px_616_1(((x_6760 + 2) as f64), (((y_6761 - 1) - u_6762) as f64), &c_6763, f64::NAN);
            self.f_px_616_1(((x_6760 + 3) as f64), (((y_6761 - 1) - u_6762) as f64), &d_6764, f64::NAN);
            i_6759 = i_6759 + 1;
        }
    }

    fn f_fog_943(&self) {
        let mut a_6704: f64 = f64::NAN;
        let mut f_6705: f64 = f64::NAN;
        let mut y_6706: i64 = 0;
        let mut x_6707: i64 = 0;
        let mut i_6708: i64 = 0;
        let mut c_6709: Arr<f64> = <Arr<f64>>::u();
        let mut q_6710: f64 = f64::NAN;
        let mut y_2_9477: f64 = f64::NAN;
        let mut q_3_9479: f64 = f64::NAN;
        let mut q_4_9480: i64 = 0;
        a_6704 = ((((self.f_w_912(Sym(137)) + (self.f_w_912(Sym(145)) * 0.3)) + (self.f_w_912(Sym(140)) * 0.2)) + (self.f_w_912(Sym(132)) * 0.12)) + (self.f_w_912(Sym(131)) * 0.25));
        f_6705 = self.f_w_912(Sym(137));
        c_6709 = self.f_mx_903(&self.g_HZC_6307.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.12 * (1.0 - self.g_N_6296.get())));
        if (a_6704 < 0.03) {
            return;
        }
        y_6706 = 12;;
        'l1: while (y_6706 < 51) {
            q_6710 = (if (y_6706 < 27) { (((y_6706 - 12) as f64) / 15.0) } else { (1.0 - (((y_6706 - 27) as f64) / 34.0)) });;
            self.f_hl_618_0(0.0, (y_6706 as f64), 128, &c_6709, ((a_6704 * 0.72) * self.f_sm_902(q_6710)));
            y_6706 = y_6706 + 1;
        }
        if (f_6705 > 0.04) {
            i_6708 = 0;;
            'l2: while (i_6708 < 4) {
                x_6707 = 0;;
                'l3: while (x_6707 < 128) {
                    'c3: {
                        q_3_9479 = self.f_n1_901_0((((x_6707 as f64) + (self.g_t_6292.get() * (1.6 + ((i_6708 as f64) * 0.9)))) / ((19 + (i_6708 * 5)) as f64)), (20 + i_6708));;
                        if (q_3_9479 < 0.3) {
                            break 'c3;
                        }
                        y_2_9477 = vg(&([23.0, 30.0, 36.0, 43.0]), i_6708);;
                        q_4_9480 = i64f(m::round(((q_3_9479 - 0.3) * ((6 + (i_6708 * 2)) as f64))));;
                        if (q_4_9480 > 0) {
                            self.f_vl_619_0((x_6707 as f64), (y_2_9477 - (q_4_9480 as f64)), ((q_4_9480 + 1) + (i32i(q_4_9480) >> (1 & 31))), &c_6709, (f_6705 * 0.5));
                        }
                    }
                    x_6707 = x_6707 + 1;
                }
                i_6708 = i_6708 + 1;
            }
        }
    }

    fn f_falling_948(&self) {
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut i_6746: i64 = 0;
        let mut q_6747: f64 = f64::NAN;
        let mut x_6748: f64 = f64::NAN;
        let mut y_6749: f64 = f64::NAN;
        let mut a_6750: f64 = f64::NAN;
        let mut b_6751: f64 = f64::NAN;
        let mut c_6752: f64 = f64::NAN;
        let mut d_6753: f64 = f64::NAN;
        let mut e_6754: f64 = f64::NAN;
        let mut lc_6755: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9519: f64 = f64::NAN;
        let mut a_3_9520: f64 = f64::NAN;
        let mut i_2_9521: i64 = 0;
        let mut i_3_9522: i64 = 0;
        let mut i_4_9523: i64 = 0;
        let mut i_5_9524: i64 = 0;
        let mut x_3_9526: f64 = f64::NAN;
        let mut x_4_9527: f64 = f64::NAN;
        let mut x_5_9528: f64 = f64::NAN;
        let mut x_6_9529: f64 = f64::NAN;
        let mut y_3_9531: f64 = f64::NAN;
        let mut y_4_9532: f64 = f64::NAN;
        let mut y_5_9533: f64 = f64::NAN;
        let mut y_6_9534: f64 = f64::NAN;
        a_6750 = self.g_S_6291.r().fr_.r().get(0);
        b_6751 = self.g_S_6291.r().fr_.r().get(1);
        c_6752 = self.g_S_6291.r().fr_.r().get(2);
        d_6753 = self.g_S_6291.r().fr_.r().get(3);
        e_6754 = self.g_S_6291.r().fr_.r().get(4);
        lc_6755 = self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        i_6746 = 0;;
        'l1: while ((i_6746 as f64) < (46.0 * a_6750)) {
            x_6748 = self.f_wr_905(((self.f_hs_900_0(i_6746) * 128.0) + ((self.g_t_6292.get() * self.g_WD_6303.get()) * 14.0)), 128.0);;
            y_6749 = (self.f_wr_905(((self.f_hs_900_0((i_6746 * 3)) * 60.0) + (self.g_t_6292.get() * (46.0 + (20.0 * self.f_hs_900_0((i_6746 * 7)))))), 60.0) - 6.0);;
            self.f_vl_619_0(x_6748, y_6749, 3, &lc_6755, 0.38);
            i_6746 = i_6746 + 1;
        }
        i_2_9521 = 0;;
        'l2: while ((i_2_9521 as f64) < (70.0 * b_6751)) {
            x_3_9526 = (self.f_hs_900_1(((i_2_9521 as f64) * 1.3)) * 128.0);;
            y_3_9531 = (self.f_wr_905(((self.f_hs_900_0((i_2_9521 * 3)) * 66.0) + (self.g_t_6292.get() * (70.0 + (24.0 * self.f_hs_900_0((i_2_9521 * 7)))))), 66.0) - 9.0);;
            self.f_vl_619_0(x_3_9526, y_3_9531, (5 + (i32i(i_2_9521) & i32i(3))), &lc_6755, 0.42);
            i_2_9521 = i_2_9521 + 1;
        }
        i_3_9522 = 0;;
        'l3: while ((i_3_9522 as f64) < (38.0 * c_6752)) {
            x_4_9527 = (self.f_wr_905((((self.f_hs_900_1(((i_3_9522 as f64) * 1.9)) * 140.0) + (self.g_t_6292.get() * (4.0 + (5.0 * self.g_WD_6303.get())))) + (3.0 * m::sin(((self.g_t_6292.get() * 0.7) + (i_3_9522 as f64))))), 140.0) - 6.0);;
            y_4_9532 = (self.f_wr_905(((self.f_hs_900_0((i_3_9522 * 5)) * 58.0) + (self.g_t_6292.get() * (5.0 + (5.0 * self.f_hs_900_0((i_3_9522 * 2)))))), 58.0) - 4.0);;
            if ((i_3_9522 % 3) != 0) {
                self.f_px_616_1(x_4_9527, y_4_9532, &self.g_WHT_6314.get(), 0.95);
            } else {
                self.f_rect_617(x_4_9527, y_4_9532, 2.0, 2.0, &self.g_WHT_6314.get(), 0.95);
            }
            i_3_9522 = i_3_9522 + 1;
        }
        i_4_9523 = 0;;
        'l4: while ((i_4_9523 as f64) < (34.0 * d_6753)) {
            x_5_9528 = (self.f_wr_905(((self.f_hs_900_1(((i_4_9523 as f64) * 2.9)) * 140.0) + (self.g_t_6292.get() * 16.0)), 140.0) - 6.0);;
            y_5_9533 = (self.f_wr_905(((self.f_hs_900_0((i_4_9523 * 5)) * 58.0) + (self.g_t_6292.get() * (22.0 + (12.0 * self.f_hs_900_0((i_4_9523 * 2)))))), 58.0) - 4.0);;
            if ((i_4_9523 % 3) != 0) {
                self.f_vl_619_0(x_5_9528, y_5_9533, 3, &lc_6755, 0.4);
            } else {
                self.f_rect_617(x_5_9528, y_5_9533, 2.0, 1.0, &self.g_WHT_6314.get(), 0.9);
            }
            i_4_9523 = i_4_9523 + 1;
        }
        if (e_6754 > 0.02) {
            i_5_9524 = 0;;
            'l5: while ((i_5_9524 as f64) < (44.0 * e_6754)) {
                x_6_9529 = (2.0 + (self.f_hs_900_1(((i_5_9524 as f64) * 4.1)) * 124.0));;
                q_6747 = self.f_wr_905(((self.g_t_6292.get() * (0.75 + (0.3 * self.f_hs_900_0(i_5_9524)))) + self.f_hs_900_0((i_5_9524 * 7))), 1.6);;
                y_6_9534 = ((l_g_YB_6318.geti(127.min((i32f(x_6_9529) | i32i(0)))) - 4) as f64);;
                if (q_6747 < 0.6) {
                    y_6_9534 = (-4.0 + (((y_6_9534 + 4.0) * q_6747) / 0.6));;
                } else {
                    if (q_6747 < 1.2) {
                        a_2_9519 = ((q_6747 - 0.6) / 0.6);;
                        y_6_9534 = (y_6_9534 - (((((9 * 4) as f64) * a_2_9519) * (1.0 - a_2_9519)) * (0.5 + (0.5 * self.f_hs_900_0((i_5_9524 * 3))))));;
                        x_6_9529 = (x_6_9529 + ((a_2_9519 * (self.f_hs_900_0((i_5_9524 * 9)) - 0.5)) * 9.0));;
                    } else {
                        a_3_9520 = ((q_6747 - 1.2) / 0.4);;
                        x_6_9529 = (x_6_9529 + ((self.f_hs_900_0((i_5_9524 * 9)) - 0.5) * (9.0 + (5.0 * a_3_9520))));;
                        y_6_9534 = (y_6_9534 - ((((3 * 4) as f64) * a_3_9520) * (1.0 - a_3_9520)));;
                    }
                }
                self.f_rect_617(x_6_9529, y_6_9534, ((if ((i_5_9524 % 3) != 0) { 1 } else { 2 }) as f64), ((if ((i_5_9524 % 3) != 0) { 1 } else { 2 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                i_5_9524 = i_5_9524 + 1;
            }
        }
    }

    fn f_storms_949(&self) {
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut g_6756: f64 = f64::NAN;
        let mut i_6757: i64 = 0;
        let mut b_6758: R<S14> = <R<S14>>::u();
        g_6756 = (self.f_w_912(Sym(130)) + (self.f_w_912(Sym(133)) * 0.55));
        if (g_6756 < 0.1) {
            return;
        }
        i_6757 = 0;;
        'l1: while (i_6757 < 3) {
            b_6758 = self.g_S_6291.r().bu_.r().get(i_6757);;
            if ((b_6758.a_.get() < 2.4) && (b_6758.a_.get() > 0.0)) {
                if (b_6758.k_.get() == 0.0) {
                    self.f_burst_942(17.0, 41, ((25.0 + (11.0 * self.f_hs_900_1(b_6758.n_.get()))) * m::min(1.0, (g_6756 * 1.1))), b_6758.a_.get(), b_6758.n_.get(), 9);
                } else {
                    self.f_burst_942(b_6758.x_.get(), (l_g_YB_6318.geti((i32f(b_6758.x_.get()) | i32i(0))) + 2), ((15.0 + (9.0 * self.f_hs_900_1(b_6758.n_.get()))) * m::min(1.0, (g_6756 * 1.2))), b_6758.a_.get(), b_6758.n_.get(), 10);
                }
            }
            i_6757 = i_6757 + 1;
        }
    }

    fn f_R_926(&self, col_6535: &Arr<f64>, L_6536: f64) -> Arr<f64> {
        let mut k_6537: i64 = 0;
        let mut m_6538: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6539: Arr<f64> = <Arr<f64>>::u();
        let mut l_6540: f64 = f64::NAN;
        let mut e_2_9390: Arr<f64> = <Arr<f64>>::u();
        k_6537 = i64f(m::round(((if L_6536.is_nan() { 0.5 } else { L_6536 }) * 8.0)));
        m_6538 = { let t0 = self.g_RC_6309.r().get((k_6537 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6309.get(); let t2 = k_6537; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6539 = m_6538.get(ckey(&col_6535.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6539.clone().some() {
            return e_6539.clone();
        }
        e_2_9390 = self.f_C_1(&col_6535);;
        l_6540 = ((((k_6537 as f64) / 8.0) * self.g_LMP_6302.get()) * (((self.g_U_6295.get() * 0.55) + (self.g_N_6296.get() * 0.7)) + (self.g_D_6294.get() * 0.2)));;
        return { let t4 = col_6535.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, (e_2_9390.get(0) * ((self.g_RM_6301.get(0) / 255.0) + l_6540))), m::min(255.0, (e_2_9390.get(1) * ((self.g_RM_6301.get(1) / 255.0) + (l_6540 * 0.72)))), m::min(255.0, (e_2_9390.get(2) * ((self.g_RM_6301.get(2) / 255.0) + (l_6540 * 0.34))))]); m_6538.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_gallery_951(&self) {
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut x_6765: i64 = 0;
        let mut y_6766: i64 = 0;
        let mut c_6767: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6768: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6769: f64 = f64::NAN;
        let mut sl_6770: f64 = f64::NAN;
        let mut ha_6771: f64 = f64::NAN;
        let mut i_6772: i64 = 0;
        let mut p_6773: Arr<f64> = <Arr<f64>>::u();
        let mut a_6774: f64 = f64::NAN;
        let mut b_6775: f64 = f64::NAN;
        let mut x_2_9540: f64 = f64::NAN;
        let mut y_3_9542: f64 = f64::NAN;
        let mut a_3_9544: f64 = f64::NAN;
        let mut a_4_9545: i64 = 0;
        c_6767 = self.f_R_926(&Arr::of(vec![240.0, 112.0, 92.0]), 0.3);
        c2_6768 = self.f_R_926(&Arr::of(vec![200.0, 84.0, 80.0]), 0.3);
        sn_6769 = self.f_sm_902(self.g_S_6291.r().d[13].get());
        sl_6770 = self.g_S_6291.r().d[14].get();
        ha_6771 = self.g_S_6291.r().d[15].get();
        x_6765 = 0;;
        'l1: while (x_6765 < 128) {
            y_6766 = (l_g_YB_6318.geti(x_6765) - 5);;
            a_6774 = ((0.1 + (0.5 * self.f_n1_901_0(((x_6765 as f64) / 3.0), 22))) + (0.2 * self.f_hs_900_1((x_6765 as f64))));;
            self.f_px_616_1((x_6765 as f64), (y_6766 as f64), &(if (sn_6769 > a_6774) { self.g_WHT_6314.get() } else { c_6767.clone() }), f64::NAN);
            if ((sn_6769 > (a_6774 + 0.15)) && (self.f_n1_901_0(((x_6765 as f64) / 4.0), 2) > 0.3)) {
                self.f_px_616_1((x_6765 as f64), ((y_6766 - 1) as f64), &self.g_WHT_6314.get(), f64::NAN);
            }
            if ((sn_6769 > a_6774) && (sn_6769 < (a_6774 + 0.2))) {
                self.f_px_616_1((x_6765 as f64), ((y_6766 + 1) as f64), &c_6767, f64::NAN);
            }
            if ((sl_6770 > 0.4) && (self.f_n1_901_0(((x_6765 as f64) / 2.5), 4) > 0.62)) {
                self.f_px_616_1((x_6765 as f64), ((y_6766 + 1) as f64), &self.f_A_925(&Arr::of(vec![220.0, 232.0, 236.0]), f64::NAN), f64::NAN);
            }
            if ((x_6765 % 11) == 4) {
                self.f_vl_619_0((x_6765 as f64), ((y_6766 + 1) as f64), 5, &c2_6768, f64::NAN);
            }
            x_6765 = x_6765 + 1;
        }
        if (((sn_6769 > 0.02) || (sl_6770 > 0.02)) || (ha_6771 > 0.02)) {
            i_6772 = 0;;
            'l2: while (i_6772 < self.g_PANES_6338.len()) {
                p_6773 = self.g_PANES_6338.get(i_6772);;
                x_2_9540 = p_6773.get(0);;
                'l3: while (x_2_9540 <= p_6773.get(1)) {
                    'c3: {
                        a_3_9544 = (if (p_6773.get(0) == 0.0) { 99.0 } else { (x_2_9540 - p_6773.get(0)) });;
                        b_6775 = (if (p_6773.get(1) == ((128 - 1) as f64)) { 99.0 } else { (p_6773.get(1) - x_2_9540) });;
                        y_3_9542 = (sn_6769 * (((4.4 + (6.5 * m::exp(((-a_3_9544) / 4.2)))) + (5.0 * m::exp(((-b_6775) / 3.4)))) + (1.6 * self.f_n1_901_0((x_2_9540 / 5.0), 14))));;
                        a_4_9545 = i64f(m::round(m::max(m::max(y_3_9542, (ha_6771 * (0.6 + (2.4 * self.f_n1_901_0((x_2_9540 / 3.0), 15))))), (sl_6770 * (1.0 + (2.6 * self.f_n1_901_0((x_2_9540 / 3.4), 16)))))));;
                        if (a_4_9545 < 1) {
                            break 'c3;
                        }
                        self.f_vl_619_0(x_2_9540, ((l_g_YB_6318.getif(x_2_9540) - a_4_9545) as f64), a_4_9545, &self.g_WHT_6314.get(), f64::NAN);
                        if (a_4_9545 > 2) {
                            self.f_vl_619_0(x_2_9540, ((l_g_YB_6318.getif(x_2_9540) - (i32i(a_4_9545) >> (1 & 31))) as f64), (i32i(a_4_9545) >> (1 & 31)), &self.f_mx_903(&self.g_WHT_6314.get(), &self.g_SK_6299.get(0), 0.28), f64::NAN);
                        }
                    }
                    x_2_9540 = x_2_9540 + 1.0;
                }
                i_6772 = i_6772 + 1;
            }
        }
    }

    fn f_sheets_958(&self, s_6806: f64, hi_6807: &Arr<f64>, lo_6808: &Arr<f64>) {
        let l_g_ROW_6395 = self.g_ROW_6395.sl();
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_NA_6396 = self.g_NA_6396.sl();
        let l_g_NB_6397 = self.g_NB_6397.sl();
        let mut x_6809: i64 = 0;
        let mut y_6810: i64 = 0;
        let mut o_6811: i64 = 0;
        let mut p_6812: i64 = 0;
        let mut k_6813: i64 = 0;
        let mut q_6814: f64 = f64::NAN;
        let mut i_6815: i64 = 0;
        let mut wa_6816: f64 = f64::NAN;
        let mut wb_6817: f64 = f64::NAN;
        let mut ka_6819: f64 = f64::NAN;
        let mut kb_6820: f64 = f64::NAN;
        let mut y3_6821: i64 = 0;
        let mut f_6822: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9580: i64 = 0;
        let mut k_2_9586: i64 = 0;
        ka_6819 = (0.5 * s_6806);
        kb_6820 = (0.35 * s_6806);
        f_6822 = self.g_fb_5.clone();
        y_6810 = 0;;
        'l1: while (y_6810 < 51) {
            y3_6821 = ((y_6810 * 128) * 3);;
            x_6809 = 0;; i_6815 = (128 * 3);;
            'l2: while (x_6809 < i_6815) {
                l_g_ROW_6395.seti(x_6809, f_6822.geti((y3_6821 + x_6809)));;
                x_6809 = x_6809 + 1;
            }
            wa_6816 = (((0.6 * m::sin((((y_6810 as f64) * 0.13) - (self.g_t_6292.get() * 1.6)))) + 1.0) * 40.0);;
            wb_6817 = (((0.7 * m::sin((((y_6810 as f64) * 0.11) - (self.g_t_6292.get() * 1.1)))) + 1.0) * 40.0);;
            x_2_9580 = 0;;
            'l3: while (x_2_9580 < 128) {
                'c3: {
                    if (l_g_PO_6320.geti(x_2_9580) != 0) {
                        break 'c3;
                    }
                    o_6811 = i64f(m::round((((l_g_NA_6396.get((i32f((((x_2_9580 * 8) as f64) + wa_6816)) | i32i(0))) - 0.5) * 5.0) * s_6806)));;
                    k_6813 = (x_2_9580 + o_6811);;
                    k_2_9586 = ((if (k_6813 < 0) { 0 } else { (if (k_6813 > 127) { 127 } else { k_6813 }) }) * 3);;
                    p_6812 = (y3_6821 + (x_2_9580 * 3));;
                    f_6822.seti(p_6812, l_g_ROW_6395.geti(k_2_9586));;
                    f_6822.seti((p_6812 + 1), l_g_ROW_6395.geti((k_2_9586 + 1)));;
                    f_6822.seti((p_6812 + 2), l_g_ROW_6395.geti((k_2_9586 + 2)));;
                    q_6814 = l_g_NB_6397.get((i32f((((x_2_9580 as f64) * 15.4) + wb_6817)) | i32i(0)));;
                    if (q_6814 > 0.6) {
                        q_6814 = (q_6814 + (0.22 * m::sin(((((y_6810 as f64) * 0.24) - (self.g_t_6292.get() * 4.2)) + ((x_2_9580 as f64) * 0.8)))));;
                    }
                    if (q_6814 > 0.82) {
                        { let t0 = p_6812; let t1 = f_6822.geti(t0); let t2 = ((t1 as f64) + ((hi_6807.get(0) - (f_6822.geti(p_6812) as f64)) * ka_6819)); f_6822.set(t0, t2);  };
                        { let t3 = (p_6812 + 1); let t4 = f_6822.geti(t3); let t5 = ((t4 as f64) + ((hi_6807.get(1) - (f_6822.geti((p_6812 + 1)) as f64)) * ka_6819)); f_6822.set(t3, t5);  };
                        { let t6 = (p_6812 + 2); let t7 = f_6822.geti(t6); let t8 = ((t7 as f64) + ((hi_6807.get(2) - (f_6822.geti((p_6812 + 2)) as f64)) * ka_6819)); f_6822.set(t6, t8);  };
                    } else {
                        if (q_6814 < 0.12) {
                            { let t9 = p_6812; let t10 = f_6822.geti(t9); let t11 = ((t10 as f64) + ((lo_6808.get(0) - (f_6822.geti(p_6812) as f64)) * kb_6820)); f_6822.set(t9, t11);  };
                            { let t12 = (p_6812 + 1); let t13 = f_6822.geti(t12); let t14 = ((t13 as f64) + ((lo_6808.get(1) - (f_6822.geti((p_6812 + 1)) as f64)) * kb_6820)); f_6822.set(t12, t14);  };
                            { let t15 = (p_6812 + 2); let t16 = f_6822.geti(t15); let t17 = ((t16 as f64) + ((lo_6808.get(2) - (f_6822.geti((p_6812 + 2)) as f64)) * kb_6820)); f_6822.set(t15, t17);  };
                        }
                    }
                }
                x_2_9580 = x_2_9580 + 1;
            }
            y_6810 = y_6810 + 1;
        }
    }

    fn f_inPane_952_0(&self, x_6776: f64, y_6777: f64) -> bool {
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut x_6776 = x_6776;
        x_6776 = ((i32f(x_6776) | i32i(0)) as f64);;
        return (((((x_6776 >= 0.0) && (x_6776 < 128.0)) && !(l_g_PO_6320.getif(x_6776) != 0)) && (y_6777 >= (l_g_YT_6317.getif(x_6776) as f64))) && (y_6777 < (l_g_YB_6318.getif(x_6776) as f64)));
    }

    fn f_inPane_952_1(&self, x_6776: i64, y_6777: f64) -> bool {
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let mut x_6776 = x_6776;
        x_6776 = (i32i(x_6776) | i32i(0));;
        return (((((x_6776 >= 0) && (x_6776 < 128)) && !(l_g_PO_6320.geti(x_6776) != 0)) && (y_6777 >= (l_g_YT_6317.geti(x_6776) as f64))) && (y_6777 < (l_g_YB_6318.geti(x_6776) as f64)));
    }

    fn f_mist_954(&self, m_6787: f64) {
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let mut x_6788: i64 = 0;
        let mut y_6789: i64 = 0;
        let mut h_6790: f64 = f64::NAN;
        let mut d_6791: f64 = f64::NAN;
        let mut a_6792: f64 = f64::NAN;
        let mut c_6793: Arr<f64> = <Arr<f64>>::u();
        let mut g_6794: i64 = 0;
        let mut a_2_9570: f64 = f64::NAN;
        c_6793 = self.f_mx_903(&self.f_mx_903(&self.g_SK_6299.get(2), &self.g_SK_6299.get(1), 0.4), &Arr::of(vec![255.0, 255.0, 255.0]), (0.72 - (0.3 * self.g_N_6296.get())));
        x_6788 = 0;;
        'l1: while (x_6788 < 128) {
            'c1: {
                if (l_g_PO_6320.geti(x_6788) != 0) {
                    break 'c1;
                }
                h_6790 = (m_6787 * ((9.0 + (10.0 * self.f_n1_901_0(((x_6788 as f64) / 7.0), 61))) + (3.0 * self.f_n1_901_0(((x_6788 as f64) / 2.2), 62))));;
                d_6791 = (if ((self.f_hs_900_1(((x_6788 as f64) * 3.3)) > 0.9) && !(l_g_PO_6320.geti(0.max((x_6788 - 1))) != 0)) { (self.f_wr_905(((self.g_t_6292.get() * (1.4 + (2.0 * self.f_hs_900_1((x_6788 as f64))))) + (self.f_hs_900_0((x_6788 * 7)) * 26.0)), 26.0) - 3.0) } else { -99.0 });;
                y_6789 = (l_g_YB_6318.geti(x_6788) - 1);;
                'l2: while (((y_6789 as f64) > ((l_g_YB_6318.geti(x_6788) as f64) - h_6790)) && (y_6789 >= l_g_YT_6317.geti(x_6788))) {
                    'c2: {
                        g_6794 = (l_g_YB_6318.geti(x_6788) - y_6789);;
                        if ((d_6791 > -99.0) && ((g_6794 as f64) > (h_6790 - d_6791))) {
                            if ((g_6794 as f64) < ((h_6790 - d_6791) + 1.5)) {
                                self.f_px_616_0((x_6788 as f64), (y_6789 as f64), [255.0, 255.0, 255.0], (0.8 * m_6787));
                                break 'c2;
                            }
                        }
                        a_6792 = (1.0 - ((g_6794 as f64) / h_6790));;
                        a_2_9570 = (m_6787 * (if (a_6792 > 0.5) { 0.8 } else { (if (a_6792 > 0.22) { 0.55 } else { 0.3 }) }));;
                        self.f_px_616_1((x_6788 as f64), (y_6789 as f64), &c_6793, (if ((d_6791 > -99.0) && ((g_6794 as f64) > (h_6790 - d_6791))) { (a_2_9570 * 0.45) } else { a_2_9570 }));
                    }
                    y_6789 = y_6789 - 1;
                }
            }
            x_6788 = x_6788 + 1;
        }
    }

    fn f_frost_955(&self, m_6795: f64) {
        let l_g_YT_6317 = self.g_YT_6317.sl();
        let mut i_6796: i64 = 0;
        let mut p_6797: Arr<f64> = <Arr<f64>>::u();
        let mut x_6798: f64 = f64::NAN;
        let mut y_6799: i64 = 0;
        let mut a_6800: f64 = f64::NAN;
        let mut b_6801: f64 = f64::NAN;
        let mut h_6802: f64 = f64::NAN;
        let mut y0_6803: i64 = 0;
        let mut c_6804: Arr<f64> = <Arr<f64>>::u();
        c_6804 = self.f_mx_903(&self.g_WHT_6314.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        i_6796 = 0;;
        'l1: while (i_6796 < self.g_PANES_6338.len()) {
            p_6797 = self.g_PANES_6338.get(i_6796);;
            x_6798 = p_6797.get(0);;
            'l2: while (x_6798 <= p_6797.get(1)) {
                a_6800 = (if (p_6797.get(0) == 0.0) { 99.0 } else { (x_6798 - p_6797.get(0)) });;
                b_6801 = (if (p_6797.get(1) == ((128 - 1) as f64)) { 99.0 } else { (p_6797.get(1) - x_6798) });;
                y0_6803 = 0.max(l_g_YT_6317.getif(x_6798));;
                h_6802 = (m_6795 * (((1.5 + (10.0 * m::exp(((-a_6800) / 4.0)))) + (8.0 * m::exp(((-b_6801) / 3.4)))) + ((5.0 * self.f_n1_901_0((x_6798 / 1.4), 63)) * self.f_n1_901_0((x_6798 / 6.0), 64))));;
                y_6799 = 0;;
                'l3: while ((y_6799 as f64) < h_6802) {
                    self.f_px_616_1(x_6798, ((y0_6803 + y_6799) as f64), &c_6804, (if ((y_6799 as f64) < (h_6802 * 0.45)) { 0.85 } else { (if ((y_6799 as f64) < (h_6802 * 0.75)) { 0.55 } else { 0.3 }) }));
                    y_6799 = y_6799 + 1;
                }
                x_6798 = x_6798 + 1.0;
            }
            i_6796 = i_6796 + 1;
        }
    }

    fn f_glassy_953(&self) {
        let mut i_6778: i64 = 0;
        let mut b_6779: i64 = 0;
        let mut x_6780: i64 = 0;
        let mut y_6781: i64 = 0;
        let mut q_6782: i64 = 0;
        let mut a_6783: f64 = f64::NAN;
        let mut hi_6784: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6785: Arr<f64> = <Arr<f64>>::u();
        let mut s_6786: f64 = f64::NAN;
        let mut a_2_9549: i64 = 0;
        let mut i_3_9551: i64 = 0;
        let mut i_4_9552: i64 = 0;
        let mut i_5_9553: i64 = 0;
        let mut x_3_9555: i64 = 0;
        let mut x_4_9556: i64 = 0;
        let mut y_3_9558: i64 = 0;
        let mut y_4_9559: i64 = 0;
        let mut q_3_9561: i64 = 0;
        let mut q_4_9562: f64 = f64::NAN;
        let mut b_3_9564: R<S13> = <R<S13>>::u();
        let mut b_4_9565: i64 = 0;
        a_6783 = self.g_S_6291.r().d[17].get();
        hi_6784 = self.f_mx_903(&self.g_SK_6299.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        lo_6785 = self.f_mx_903(&self.g_SK_6299.get(0), &self.g_WQ_6300, 0.5);
        s_6786 = self.g_S_6291.r().d[18].get();
        if (self.g_D_6294.get() > 0.2) {
            i_6778 = 0;;
            'l1: while (i_6778 < 9) {
                self.f_px_616_0(((33 - (i32i(i_6778) >> (1 & 31))) as f64), ((8 + i_6778) as f64), [255.0, 255.0, 255.0], (0.22 * self.g_D_6294.get()));
                self.f_px_616_0(((35 - (i32i(i_6778) >> (1 & 31))) as f64), ((7 + i_6778) as f64), [255.0, 255.0, 255.0], (0.22 * self.g_D_6294.get()));
                i_6778 = i_6778 + 1;
            }
        }
        if (s_6786 > 0.02) {
            self.f_sheets_958(s_6786, &hi_6784, &lo_6785);
        }
        if (a_6783 > 0.02) {
            i_3_9551 = 0;;
            'l2: while (i_3_9551 < 74) {
                'c2: {
                    if (self.f_hs_900_1(((i_3_9551 as f64) * 6.1)) > a_6783) {
                        break 'c2;
                    }
                    x_6780 = (i32f((self.f_hs_900_1(((i_3_9551 as f64) * 2.3)) * 128.0)) | i32i(0));;
                    y_6781 = (i32f((2.0 + (self.f_hs_900_1(((i_3_9551 as f64) * 4.7)) * 46.0))) | i32i(0));;
                    if !self.f_inPane_952_0((x_6780 as f64), (y_6781 as f64)) {
                        break 'c2;
                    }
                    q_6782 = 0;;
                    b_6779 = 0;;
                    'l3: while (b_6779 < 7) {
                        if (((m::abs((self.g_S_6291.r().rn_.r().at(b_6779).x_.get() - (x_6780 as f64))) < 1.6) && (self.g_S_6291.r().rn_.r().at(b_6779).y_.get() > (y_6781 as f64))) && (self.g_S_6291.r().rn_.r().at(b_6779).y_.get() < ((y_6781 + 40) as f64))) {
                            q_6782 = 1;;
                        }
                        b_6779 = b_6779 + 1;
                    }
                    if (q_6782 != 0) {
                        break 'c2;
                    }
                    self.f_px_616_1((x_6780 as f64), (y_6781 as f64), &hi_6784, 0.85);
                    self.f_px_616_1((x_6780 as f64), ((y_6781 + 1) as f64), &(if ((i_3_9551 % 3) != 0) { lo_6785.clone() } else { hi_6784.clone() }), 0.6);
                }
                i_3_9551 = i_3_9551 + 1;
            }
            i_4_9552 = 0;;
            'l4: while (i_4_9552 < 7) {
                'c4: {
                    b_3_9564 = self.g_S_6291.r().rn_.r().get(i_4_9552);;
                    if !b_3_9564.on_.get() {
                        break 'c4;
                    }
                    q_3_9561 = i64f(m::round((b_3_9564.x_.get() + (0.8 * m::sin(((b_3_9564.y_.get() * 0.3) + (i_4_9552 as f64)))))));;
                    y_3_9558 = 0;;
                    'l5: while (y_3_9558 < 13) {
                        x_3_9555 = i64f(m::round((b_3_9564.x_.get() + (0.8 * m::sin((((b_3_9564.y_.get() - (y_3_9558 as f64)) * 0.3) + (i_4_9552 as f64)))))));;
                        if self.f_inPane_952_0((x_3_9555 as f64), (b_3_9564.y_.get() - (y_3_9558 as f64))) {
                            self.f_px_616_1((x_3_9555 as f64), (b_3_9564.y_.get() - (y_3_9558 as f64)), &hi_6784, (0.55 * (1.0 - ((y_3_9558 as f64) / 13.0))));
                        }
                        y_3_9558 = y_3_9558 + 1;
                    }
                    if self.f_inPane_952_0((q_3_9561 as f64), b_3_9564.y_.get()) {
                        self.f_rect_617((q_3_9561 as f64), b_3_9564.y_.get(), 1.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    }
                    if self.f_inPane_952_1((q_3_9561 + 1), b_3_9564.y_.get()) {
                        self.f_px_616_1(((q_3_9561 + 1) as f64), (b_3_9564.y_.get() + 1.0), &lo_6785, 0.6);
                    }
                }
                i_4_9552 = i_4_9552 + 1;
            }
        }
        if (self.g_S_6291.r().d[14].get() > 0.02) {
            i_5_9553 = 0;;
            'l6: while (i_5_9553 < 15) {
                'c6: {
                    if (self.f_hs_900_1(((i_5_9553 as f64) * 3.3)) > self.g_S_6291.r().d[14].get()) {
                        break 'c6;
                    }
                    x_4_9556 = (((i_5_9553 * 47) + 5) % 124);;
                    q_4_9562 = (self.f_wr_905(((self.f_hs_900_1(((i_5_9553 as f64) * 5.9)) * 60.0) + (self.g_t_6292.get() * (1.2 + (2.6 * self.f_hs_900_0((i_5_9553 * 2)))))), 60.0) - 5.0);;
                    a_2_9549 = (2 + (i32f((self.f_hs_900_0(i_5_9553) * 3.0)) | i32i(0)));;
                    b_4_9565 = 0;;
                    'l7: while (b_4_9565 < a_2_9549) {
                        if self.f_inPane_952_1((x_4_9556 + b_4_9565), q_4_9562) {
                            self.f_px_616_1(((x_4_9556 + b_4_9565) as f64), q_4_9562, &self.g_WHT_6314.get(), f64::NAN);
                        }
                        if (((b_4_9565 != 0) || (a_2_9549 < 3)) && self.f_inPane_952_1((x_4_9556 + b_4_9565), (q_4_9562 + 1.0))) {
                            self.f_px_616_1(((x_4_9556 + b_4_9565) as f64), (q_4_9562 + 1.0), &self.f_mx_903(&self.g_WHT_6314.get(), &self.g_SK_6299.get(0), 0.25), f64::NAN);
                        }
                        b_4_9565 = b_4_9565 + 1;
                    }
                    y_4_9559 = 1;;
                    'l8: while (y_4_9559 < 8) {
                        if self.f_inPane_952_1((x_4_9556 + 1), (q_4_9562 - (y_4_9559 as f64))) {
                            self.f_px_616_1(((x_4_9556 + 1) as f64), (q_4_9562 - (y_4_9559 as f64)), &hi_6784, (0.4 * (1.0 - ((y_4_9559 as f64) / 8.0))));
                        }
                        y_4_9559 = y_4_9559 + 1;
                    }
                }
                i_5_9553 = i_5_9553 + 1;
            }
        }
        if (self.g_S_6291.r().d[20].get() > 0.02) {
            self.f_mist_954(self.g_S_6291.r().d[20].get());
        }
        if (self.g_S_6291.r().d[19].get() > 0.02) {
            self.f_frost_955(self.f_sm_902(self.g_S_6291.r().d[19].get()));
        }
    }

    fn f_room_959(&self) {
        let l_g_BT_6399 = self.g_BT_6399.sl();
        let l_g_BG_6400 = self.g_BG_6400.sl();
        let l_g_BB__6401 = self.g_BB__6401.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6823: i64 = 0;
        let mut j_6824: f64 = f64::NAN;
        let mut p_6825: i64 = 0;
        let mut q_6826: f64 = f64::NAN;
        let mut o_6827: i64 = 0;
        let mut b_6828: f64 = f64::NAN;
        let mut l_6829: f64 = f64::NAN;
        let mut sd_6830: f64 = f64::NAN;
        let mut su_6831: f64 = f64::NAN;
        let mut sn_6832: f64 = f64::NAN;
        let mut lm_6833: f64 = f64::NAN;
        let mut g_6834: f64 = f64::NAN;
        let mut q__6835: i64 = 0;
        let mut g0_6836: f64 = f64::NAN;
        let mut e_6837: i64 = 0;
        let mut z_6838: i64 = 0;
        let mut bb_6839: f64 = f64::NAN;
        let mut a0_6840: f64 = f64::NAN;
        let mut a1_6841: f64 = f64::NAN;
        let mut a2_6842: f64 = f64::NAN;
        let mut k1_6843: f64 = f64::NAN;
        let mut d_6844: f64 = f64::NAN;
        let mut i_2_9590: i64 = 0;
        let mut d_2_9591: f64 = f64::NAN;
        let mut d_4_9593: f64 = f64::NAN;
        let mut q_3_9597: f64 = f64::NAN;
        let mut q_4_9598: f64 = f64::NAN;
        let mut q_5_9599: f64 = f64::NAN;
        let mut q_6_9600: f64 = f64::NAN;
        sd_6830 = ((self.g_SUN_6305.get() * self.g_D_6294.get()) * self.g_S_6291.r().d[24].get());
        su_6831 = (self.g_SUN_6305.get() * self.g_U_6295.get());
        sn_6832 = (self.g_MOON_6306.get() * self.g_N_6296.get());
        lm_6833 = (self.g_LMP_6302.get() * (((self.g_U_6295.get() * 0.36) + (self.g_N_6296.get() * 0.34)) + (self.g_D_6294.get() * 0.16)));
        g_6834 = (((self.g_SUN_6305.get() * self.g_D_6294.get()) * self.g_S_6291.r().d[24].get()) * (0.35 + (0.65 * self.f_w_912(Sym(135)))));
        g0_6836 = ((self.g_D_6294.get() * (1.0 - self.g_LMP_6302.get())) * (0.05 + (0.1 * self.g_SUN_6305.get())));
        bb_6839 = (self.g_LMP_6302.get() * (((self.g_N_6296.get() * 0.5) + (self.g_U_6295.get() * 0.34)) + (self.g_D_6294.get() * 0.16)));
        a0_6840 = ((self.g_RM_6301.get(0) / 255.0) + (self.g_fl_6311.get() * 0.1));
        a1_6841 = ((self.g_RM_6301.get(1) / 255.0) + (self.g_fl_6311.get() * 0.1));
        a2_6842 = ((self.g_RM_6301.get(2) / 255.0) + (self.g_fl_6311.get() * 0.14));
        i_6823 = 0;;
        'l1: while (i_6823 < 256) {
            d_6844 = (((i_6823 as f64) / 256.0) * 3.141592653589793);;
            d_2_9591 = (if (d_6844 > (3.141592653589793 / 2.0)) { (d_6844 - 3.141592653589793) } else { d_6844 });;
            { let t0 = i_6823; let t1 = ((bb_6839 * ((((self.f_sm_902((1.35 - (m::abs(d_2_9591) / 0.13))) + (0.4 * self.f_sm_902((1.4 - (m::abs((d_2_9591 - 0.4)) / 0.05))))) + (0.4 * self.f_sm_902((1.4 - (m::abs((d_2_9591 + 0.4)) / 0.05))))) + (0.3 * self.f_sm_902((1.4 - (m::abs((d_2_9591 - 0.9)) / 0.05))))) + (0.3 * self.f_sm_902((1.4 - (m::abs((d_2_9591 + 0.9)) / 0.05)))))) + (g0_6836 * (self.f_sm_902((1.4 - (m::abs((d_2_9591 + 0.1)) / 0.06))) + self.f_sm_902((1.4 - (m::abs((d_2_9591 - 0.8)) / 0.05)))))); l_g_BT_6399.set(t0, t1); };
            l_g_BG_6400.set(i_6823, (l_g_BT_6399.get(i_6823) * 0.86));;
            l_g_BB__6401.set(i_6823, (l_g_BT_6399.get(i_6823) * 0.6));;
            if (g_6834 > 0.02) {
                e_6837 = 0;;
                'l2: while (e_6837 < 3) {
                    z_6838 = 0;;
                    'l3: while (z_6838 < 4) {
                        q_6826 = ((g_6834 * self.f_sm_902((1.25 - (m::abs(((d_2_9591 - vg(&self.g_BAND_6402, e_6837)) - (((z_6838 as f64) - 1.5) * 0.11))) / 0.062)))) * (if ((i32i(e_6837) & i32i(1)) != 0) { 0.8 } else { 1.0 }));;
                        if (q_6826 > 0.0) {
                            { let t2 = i_6823; let t3 = l_g_BT_6399.get(t2); let t4 = (t3 + (self.g_HUE_6403.at(z_6838)[0] * q_6826)); l_g_BT_6399.set(t2, t4);  };
                            { let t5 = i_6823; let t6 = l_g_BG_6400.get(t5); let t7 = (t6 + (self.g_HUE_6403.at(z_6838)[1] * q_6826)); l_g_BG_6400.set(t5, t7);  };
                            { let t8 = i_6823; let t9 = l_g_BB__6401.get(t8); let t10 = (t9 + (self.g_HUE_6403.at(z_6838)[2] * q_6826)); l_g_BB__6401.set(t8, t10);  };
                        }
                        z_6838 = z_6838 + 1;
                    }
                    e_6837 = e_6837 + 1;
                }
            }
            i_6823 = i_6823 + 1;
        }
        j_6824 = (256.0 / 3.141592653589793);;
        i_2_9590 = 0;;
        'l4: while (i_2_9590 < self.g_RN_6321.get()) {
            p_6825 = self.g_RP_6322.r().geti(i_2_9590);;
            q_3_9597 = ((self.g_RA_6324.r().get(i_2_9590) - self.g_TH_6310.get()) * j_6824);;
            q__6835 = (i32i(((i32f(q_3_9597) | i32i(0)) + 65536)) & i32i(255));;
            b_6828 = self.g_RB_6326.r().get(i_2_9590);;
            l_6829 = (lm_6833 * self.g_RL_6325.r().get(i_2_9590));;
            o_6827 = (i_2_9590 * 3);;
            d_4_9593 = ((((self.g_RS_6327.r().get(o_6827) * sd_6830) * 0.26) + ((self.g_RS_6327.r().get((o_6827 + 1)) * su_6831) * 0.4)) + ((self.g_RS_6327.r().get((o_6827 + 2)) * sn_6832) * 0.12));;
            k1_6843 = (if tr(self.g_RF_6328.r().get(i_2_9590)) { (1.0 - (0.13 * sd_6830)) } else { 1.0 });;
            q_4_9598 = (self.g_RCO_6323.r().get(o_6827) * ((((a0_6840 * k1_6843) + d_4_9593) + l_6829) + (b_6828 * l_g_BT_6399.get(q__6835))));;
            l_g_fb_5.set(p_6825, (if (q_4_9598 > 255.0) { 255.0 } else { q_4_9598 }));;
            q_5_9599 = (self.g_RCO_6323.r().get((o_6827 + 1)) * ((((a1_6841 * k1_6843) + (d_4_9593 * (0.95 - (0.2 * self.g_U_6295.get())))) + (l_6829 * 0.72)) + (b_6828 * l_g_BG_6400.get(q__6835))));;
            l_g_fb_5.set((p_6825 + 1), (if (q_5_9599 > 255.0) { 255.0 } else { q_5_9599 }));;
            q_6_9600 = (self.g_RCO_6323.r().get((o_6827 + 2)) * ((((a2_6842 * k1_6843) + (d_4_9593 * ((0.85 - (0.35 * self.g_U_6295.get())) + (0.3 * self.g_N_6296.get())))) + (l_6829 * 0.36)) + (b_6828 * l_g_BB__6401.get(q__6835))));;
            l_g_fb_5.set((p_6825 + 2), (if (q_6_9600 > 255.0) { 255.0 } else { q_6_9600 }));;
            i_2_9590 = i_2_9590 + 1;
        }
    }

    fn f_pool_947(&self, x_6741: f64, s_6742: f64, c_6743: &Arr<f64>) {
        let mut y_6744: i64 = 0;
        let mut q_6745: f64 = f64::NAN;
        y_6744 = (27 + 1);;
        'l1: while (y_6744 < 41) {
            q_6745 = (11.0 - (((y_6744 - 33).abs() as f64) * 1.1));;
            if (q_6745 > 1.0) {
                self.f_hl_618_0((i64f(m::round((x_6741 - q_6745))) as f64), (y_6744 as f64), i64f(m::round((q_6745 * 2.0))), &c_6743, (s_6742 * 0.3));
                if (((y_6744 + (i32f((self.g_t_6292.get() * 2.0)) | i32i(0))) % 3) == 0) {
                    self.f_hl_618_0((i64f(m::round((x_6741 - (q_6745 * 0.6)))) as f64), (y_6744 as f64), i64f(m::round(q_6745)), &c_6743, (s_6742 * 0.5));
                }
            }
            y_6744 = y_6744 + 1;
        }
    }

    fn f_in__946(&self, x_6739: f64, y_6740: f64) -> f64 {
        let l_g_PO_6320 = self.g_PO_6320.sl();
        let l_g_YB_6318 = self.g_YB_6318.sl();
        let l_g_BH__6383 = self.g_BH__6383.sl();
        let l_g_BK_6382 = self.g_BK_6382.sl();
        let mut x_6739 = x_6739;
        x_6739 = ((i32f(x_6739) | i32i(0)) as f64);;
        return (if ((((((x_6739 >= 0.0) && (x_6739 < 128.0)) && !(l_g_PO_6320.getif(x_6739) != 0)) && (y_6740 > 1.0)) && (y_6740 < (l_g_YB_6318.getif(x_6739) as f64))) && (m::abs((y_6740 - 26.0)) <= l_g_BH__6383.getf(x_6739))) { l_g_BK_6382.getf(x_6739) } else { 0.0 });
    }

    fn f_lit_945(&self, s_6728: f64) {
        let mut i_6729: i64 = 0;
        let mut x_6730: f64 = f64::NAN;
        let mut y_6731: f64 = f64::NAN;
        let mut a_6732: f64 = f64::NAN;
        let mut b_6733: f64 = f64::NAN;
        let mut c_6734: f64 = f64::NAN;
        let mut d_6735: f64 = f64::NAN;
        let mut e_6736: f64 = f64::NAN;
        let mut g_6737: f64 = f64::NAN;
        let mut i_2_9499: i64 = 0;
        let mut i_3_9500: i64 = 0;
        let mut i_4_9501: i64 = 0;
        let mut i_5_9502: i64 = 0;
        let mut x_3_9504: f64 = f64::NAN;
        let mut x_4_9505: f64 = f64::NAN;
        let mut x_5_9506: f64 = f64::NAN;
        let mut x_6_9507: f64 = f64::NAN;
        let mut y_3_9509: f64 = f64::NAN;
        let mut y_4_9510: f64 = f64::NAN;
        let mut y_5_9511: f64 = f64::NAN;
        let mut y_6_9512: f64 = f64::NAN;
        let mut g_3_9514: f64 = f64::NAN;
        let mut g_4_9515: f64 = f64::NAN;
        let mut g_5_9516: f64 = f64::NAN;
        let mut g_6_9517: f64 = f64::NAN;
        a_6732 = self.g_S_6291.r().fr_.r().get(0);
        b_6733 = self.g_S_6291.r().fr_.r().get(1);
        c_6734 = self.g_S_6291.r().fr_.r().get(2);
        d_6735 = self.g_S_6291.r().fr_.r().get(3);
        e_6736 = self.g_S_6291.r().fr_.r().get(4);
        i_6729 = 0;;
        'l1: while ((i_6729 as f64) < (90.0 * a_6732)) {
            x_6730 = self.f_wr_905(((self.f_hs_900_1(((i_6729 as f64) * 1.7)) * 128.0) + ((self.g_t_6292.get() * self.g_WD_6303.get()) * 14.0)), 128.0);;
            y_6731 = (self.f_wr_905(((self.f_hs_900_1(((i_6729 as f64) * 3.9)) * 44.0) + (self.g_t_6292.get() * (30.0 + (12.0 * self.f_hs_900_0((i_6729 * 7)))))), 44.0) + 6.0);;
            g_6737 = self.f_in__946(x_6730, y_6731);;
            if (g_6737 > 0.06) {
                self.f_vl_619_0(x_6730, y_6731, 2, &Arr::of(vec![255.0, 255.0, 255.0]), m::min(1.0, (g_6737 * 2.4)));
            }
            i_6729 = i_6729 + 1;
        }
        i_2_9499 = 0;;
        'l2: while ((i_2_9499 as f64) < (110.0 * b_6733)) {
            x_3_9504 = (self.f_hs_900_1(((i_2_9499 as f64) * 1.9)) * 128.0);;
            y_3_9509 = (self.f_wr_905(((self.f_hs_900_1(((i_2_9499 as f64) * 3.1)) * 48.0) + (self.g_t_6292.get() * (44.0 + (14.0 * self.f_hs_900_0((i_2_9499 * 7)))))), 48.0) + 4.0);;
            g_3_9514 = self.f_in__946(x_3_9504, y_3_9509);;
            if (g_3_9514 > 0.06) {
                self.f_vl_619_0(x_3_9504, y_3_9509, 4, &Arr::of(vec![255.0, 255.0, 255.0]), m::min(1.0, (g_3_9514 * 1.9)));
            }
            i_2_9499 = i_2_9499 + 1;
        }
        i_3_9500 = 0;;
        'l3: while ((i_3_9500 as f64) < (100.0 * c_6734)) {
            x_4_9505 = (self.f_wr_905((((self.f_hs_900_1(((i_3_9500 as f64) * 2.3)) * 140.0) + (self.g_t_6292.get() * (4.0 + (5.0 * self.g_WD_6303.get())))) + (3.0 * m::sin(((self.g_t_6292.get() * 0.7) + (i_3_9500 as f64))))), 140.0) - 6.0);;
            y_4_9510 = (self.f_wr_905(((self.f_hs_900_1(((i_3_9500 as f64) * 5.7)) * 44.0) + (self.g_t_6292.get() * (4.0 + (4.0 * self.f_hs_900_0((i_3_9500 * 2)))))), 44.0) + 5.0);;
            g_4_9515 = self.f_in__946(x_4_9505, y_4_9510);;
            if (g_4_9515 > 0.06) {
                self.f_rect_617(x_4_9505, y_4_9510, ((if ((i32i(i_3_9500) & i32i(3)) != 0) { 1 } else { 2 }) as f64), ((if ((i32i(i_3_9500) & i32i(3)) != 0) { 1 } else { 2 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), m::min(1.0, (g_4_9515 * 2.6)));
            }
            i_3_9500 = i_3_9500 + 1;
        }
        i_4_9501 = 0;;
        'l4: while ((i_4_9501 as f64) < (80.0 * d_6735)) {
            x_5_9506 = (self.f_wr_905(((self.f_hs_900_1(((i_4_9501 as f64) * 2.7)) * 140.0) + (self.g_t_6292.get() * 16.0)), 140.0) - 6.0);;
            y_5_9511 = (self.f_wr_905(((self.f_hs_900_1(((i_4_9501 as f64) * 5.3)) * 46.0) + (self.g_t_6292.get() * (22.0 + (8.0 * self.f_hs_900_0((i_4_9501 * 2)))))), 46.0) + 4.0);;
            g_5_9516 = self.f_in__946(x_5_9506, y_5_9511);;
            if (g_5_9516 > 0.06) {
                self.f_rect_617(x_5_9506, y_5_9511, ((if ((i32i(i_4_9501) & i32i(1)) != 0) { 1 } else { 2 }) as f64), ((if ((i32i(i_4_9501) & i32i(1)) != 0) { 2 } else { 1 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), m::min(1.0, (g_5_9516 * 2.2)));
            }
            i_4_9501 = i_4_9501 + 1;
        }
        i_5_9502 = 0;;
        'l5: while ((i_5_9502 as f64) < (40.0 * e_6736)) {
            x_6_9507 = (self.f_hs_900_1(((i_5_9502 as f64) * 4.3)) * 128.0);;
            y_6_9512 = (self.f_wr_905(((self.f_hs_900_1(((i_5_9502 as f64) * 3.3)) * 46.0) + (self.g_t_6292.get() * 40.0)), 46.0) + 4.0);;
            g_6_9517 = self.f_in__946(x_6_9507, y_6_9512);;
            if (g_6_9517 > 0.06) {
                self.f_px_616_0(x_6_9507, y_6_9512, [255.0, 255.0, 255.0], m::min(1.0, (g_6_9517 * 2.6)));
            }
            i_5_9502 = i_5_9502 + 1;
        }
    }

    fn f_beams_944(&self) {
        let l_g_BK_6382 = self.g_BK_6382.sl();
        let l_g_BH__6383 = self.g_BH__6383.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6711: i64 = 0;
        let mut s_6712: f64 = f64::NAN;
        let mut a_6713: f64 = f64::NAN;
        let mut x_6714: i64 = 0;
        let mut u_6715: f64 = f64::NAN;
        let mut r_6716: f64 = f64::NAN;
        let mut d_6717: f64 = f64::NAN;
        let mut h_6718: f64 = f64::NAN;
        let mut y_6719: i64 = 0;
        let mut y0_6720: i64 = 0;
        let mut y1_6721: i64 = 0;
        let mut k_6722: f64 = f64::NAN;
        let mut c_6723: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6724: f64 = f64::NAN;
        let mut p_6725: i64 = 0;
        let mut v_6726: f64 = f64::NAN;
        let mut q_6727: f64 = f64::NAN;
        let mut s_2_9483: f64 = f64::NAN;
        let mut x_2_9484: f64 = f64::NAN;
        let mut x_3_9485: i64 = 0;
        let mut d_2_9488: f64 = f64::NAN;
        s_6712 = ((((self.g_LMP_6302.get() * (((self.g_N_6296.get() * 0.6) + (self.g_U_6295.get() * 0.46)) + (self.g_D_6294.get() * 0.44))) + (self.f_w_912(Sym(137)) * (0.32 - (0.08 * (self.g_N_6296.get() + self.g_U_6295.get()))))) + (self.f_w_912(Sym(130)) * 0.12)) + (self.f_w_912(Sym(131)) * ((self.g_N_6296.get() * 0.1) + (self.g_D_6294.get() * 0.28))));
        c_6723 = self.f_mx_903(&Arr::of(vec![255.0, 251.0, 230.0]), &Arr::of(vec![255.0, 222.0, 134.0]), self.g_D_6294.get());
        sh_6724 = self.f_clamp_2((self.f_w_912(Sym(145)) + self.f_w_912(Sym(140))), 0.0, 1.0);
        self.g_S_6291.r().d[25].set(0.0);;
        self.g_S_6291.r().d[26].set(-99.0);;
        if (s_6712 < 0.03) {
            return;
        }
        s_2_9483 = m::min(0.85, s_6712);;
        x_6714 = 0;;
        'l1: while (x_6714 < 128) {
            l_g_BK_6382.seti(x_6714, 0);;
            x_6714 = x_6714 + 1;
        }
        i_6711 = 0;;
        'l2: while (i_6711 < 2) {
            a_6713 = (self.f_wr_905(((self.g_TH_6310.get() + ((i_6711 as f64) * 3.141592653589793)) + 3.141592653589793), (2.0 * 3.141592653589793)) - 3.141592653589793);;
            if (m::cos(a_6713) > 0.12) {
                x_2_9484 = (84.0 + ((124.0 * m::tan(a_6713)) * 0.96));;
                if ((m::abs((x_2_9484 - 40.0)) < 70.0) || (m::abs((x_2_9484 - 112.0)) < 20.0)) {
                    self.g_S_6291.r().d[26].set((if (m::abs((x_2_9484 - 45.0)) < m::abs((self.g_S_6291.r().d[26].get() - 45.0))) { x_2_9484 } else { self.g_S_6291.r().d[26].get() }));;
                    { let t0 = self.g_S_6291.get(); let t1 = (self.f_clamp_2((s_2_9483 * 2.2), 0.0, 1.0) * (1.0 - sh_6724)); t0.d[25].set(t1); };
                    self.f_pool_947(x_2_9484, ((s_2_9483 * (1.0 - (0.55 * self.g_D_6294.get()))) * (1.0 - sh_6724)), &c_6723);
                }
            }
            x_3_9485 = 0;;
            'l3: while (x_3_9485 < 128) {
                'c3: {
                    u_6715 = ((((x_3_9485 as f64) + 0.5) - 84.0) / 124.0);;
                    d_6717 = (m::sin(a_6713) - (u_6715 * m::cos(a_6713)));;
                    if (((d_6717 * u_6715) <= 0.0) || (m::abs(d_6717) < 0.001)) {
                        break 'c3;
                    }
                    r_6716 = ((u_6715 * 1.6) / d_6717);;
                    if (((r_6716 < 0.13) || (r_6716 > 60.0)) || ((x_3_9485 - 84).abs() < 9)) {
                        break 'c3;
                    }
                    d_2_9488 = (1.6 + (r_6716 * m::cos(a_6713)));;
                    if (d_2_9488 < 0.5) {
                        break 'c3;
                    }
                    h_6718 = (((124.0 * (0.088 + (r_6716 * 0.013))) / d_2_9488) * (1.0 + (0.5 * sh_6724)));;
                    if (h_6718 > 17.0) {
                        h_6718 = 17.0;;
                    }
                    k_6722 = (((s_2_9483 * self.f_clamp_2(((m::cos(a_6713) + 0.55) * 2.0), 0.0, 1.0)) * self.f_clamp_2(((d_2_9488 - 0.7) * 2.0), 0.0, 1.0)) * self.f_lerp_3(self.f_clamp_2((1.15 - (r_6716 * 0.05)), 0.3, 1.0), self.f_clamp_2((1.75 - (r_6716 * 1.6)), 0.0, 1.3), sh_6724));;
                    if (k_6722 < 0.01) {
                        break 'c3;
                    }
                    if (k_6722 > l_g_BK_6382.get(x_3_9485)) {
                        l_g_BK_6382.set(x_3_9485, k_6722);;
                        l_g_BH__6383.set(x_3_9485, h_6718);;
                    }
                    y0_6720 = i64f(m::round((26.0 - h_6718)));;
                    y1_6721 = i64f(m::round((26.0 + h_6718)));;
                    y_6719 = y0_6720;;
                    'l4: while (y_6719 <= y1_6721) {
                        'c4: {
                            if ((y_6719 < 0) || (y_6719 > 51)) {
                                break 'c4;
                            }
                            q_6727 = (((y_6719 - 26).abs() as f64) / (h_6718 + 0.5));;
                            v_6726 = (k_6722 * (if (q_6727 < 0.5) { 1.0 } else { (if (q_6727 < 0.8) { 0.68 } else { 0.4 }) }));;
                            p_6725 = (((y_6719 * 128) + x_3_9485) * 3);;
                            { let t2 = p_6725; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6723.get(0) - (l_g_fb_5.geti(p_6725) as f64)) * v_6726)); l_g_fb_5.set(t2, t4);  };
                            { let t5 = (p_6725 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6723.get(1) - (l_g_fb_5.geti((p_6725 + 1)) as f64)) * v_6726)); l_g_fb_5.set(t5, t7);  };
                            { let t8 = (p_6725 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6723.get(2) - (l_g_fb_5.geti((p_6725 + 2)) as f64)) * v_6726)); l_g_fb_5.set(t8, t10);  };
                        }
                        y_6719 = y_6719 + 1;
                    }
                }
                x_3_9485 = x_3_9485 + 1;
            }
            i_6711 = i_6711 + 1;
        }
        self.f_lit_945(s_2_9483);
    }

    fn f_line_624(&self, x0_4150: f64, y0_4151: i64, x1_4152: i64, y1_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
        let mut c_4154 = c_4154.clone();
        let mut dx_4156: f64 = f64::NAN;
        let mut dy_4157: i64 = 0;
        let mut n_4158: i64 = 0;
        let mut i_4159: i64 = 0;
        dx_4156 = ((x1_4152 as f64) - x0_4150);
        dy_4157 = (y1_4153 - y0_4151);
        n_4158 = 1.max(i64f(m::round(m::max(m::abs(dx_4156), (dy_4157.abs() as f64)))));
        i_4159 = 0;;
        'l1: while (i_4159 <= n_4158) {
            self.f_px_616_1(((x0_4150 + ((dx_4156 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), (((y0_4151 as f64) + (((dy_4157 * i_4159) as f64) / (n_4158 as f64))) + 0.5), &c_4154, a_4155);
            i_4159 = i_4159 + 1;
        }
    }

    fn f_props_960(&self) {
        let mut i_6845: i64 = 0;
        let mut x_6846: f64 = f64::NAN;
        let mut y_6847: i64 = 0;
        let mut q_6848: f64 = f64::NAN;
        let mut c_6849: [f64; 5] = <[f64; 5]>::u();
        let mut a_6850: f64 = f64::NAN;
        let mut sw_6851: f64 = f64::NAN;
        let mut i_2_9607: i64 = 0;
        let mut q_3_9609: i64 = 0;
        let mut x_2_9610: i64 = 0;
        sw_6851 = self.g_S_6291.r().d[23].get();
        self.f_rect_617(26.0, 48.0, 25.0, 2.0, &self.f_R_926(&Arr::of(vec![255.0, 242.0, 220.0]), f64::NAN), f64::NAN);
        self.f_rect_617(27.0, 50.0, 23.0, 7.0, &self.f_R_926(&Arr::of(vec![108.0, 180.0, 204.0]), f64::NAN), f64::NAN);
        self.f_rect_617(27.0, 50.0, 23.0, 1.0, &self.f_R_926(&Arr::of(vec![76.0, 140.0, 172.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(38.0, 51.0, 6, &self.f_R_926(&Arr::of(vec![76.0, 140.0, 172.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(27.0, 51.0, 6, &self.f_R_926(&Arr::of(vec![140.0, 204.0, 224.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(39.0, 51.0, 6, &self.f_R_926(&Arr::of(vec![140.0, 204.0, 224.0]), f64::NAN), f64::NAN);
        self.f_rect_617(35.0, 53.0, 2.0, 1.0, &self.f_R_926(&Arr::of(vec![240.0, 192.0, 96.0]), f64::NAN), f64::NAN);
        self.f_rect_617(40.0, 53.0, 2.0, 1.0, &self.f_R_926(&Arr::of(vec![240.0, 192.0, 96.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(28.0, 57.0, 22, &self.f_R_926(&Arr::of(vec![164.0, 152.0, 136.0]), f64::NAN), f64::NAN);
        self.f_rect_617(29.0, 46.0, 7.0, 2.0, &self.f_R_926(&Arr::of(vec![232.0, 176.0, 72.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(30.0, 45.0, 5, &self.f_R_926(&Arr::of(vec![168.0, 116.0, 56.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(31.0, 44.0, 3, &Arr::of(vec![116.0, 200.0, 255.0]), 0.9);
        self.f_px_616_0(32.0, 44.0, [200.0, 240.0, 255.0], f64::NAN);
        self.f_rect_617(29.0, 40.0, 7.0, 4.0, &self.f_R_926(&Arr::of(vec![232.0, 100.0, 84.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(30.0, 39.0, 5, &self.f_R_926(&Arr::of(vec![240.0, 140.0, 116.0]), f64::NAN), f64::NAN);
        self.f_rect_617(30.0, 40.0, 2.0, 3.0, &self.f_R_926(&Arr::of(vec![248.0, 160.0, 136.0]), f64::NAN), f64::NAN);
        self.f_px_616_1(36.0, 41.0, &self.f_R_926(&Arr::of(vec![232.0, 100.0, 84.0]), f64::NAN), f64::NAN);
        self.f_px_616_1(37.0, 40.0, &self.f_R_926(&Arr::of(vec![232.0, 100.0, 84.0]), f64::NAN), f64::NAN);
        self.f_px_616_1(32.0, 38.0, &self.f_R_926(&Arr::of(vec![92.0, 76.0, 92.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(30.0, 37.0, 5, &self.f_R_926(&Arr::of(vec![92.0, 76.0, 92.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(29.0, 38.0, 2, &self.f_R_926(&Arr::of(vec![92.0, 76.0, 92.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(35.0, 38.0, 2, &self.f_R_926(&Arr::of(vec![92.0, 76.0, 92.0]), f64::NAN), f64::NAN);
        i_6845 = 0;;
        'l1: while (i_6845 < 9) {
            q_6848 = self.f_wr_905(((self.g_t_6292.get() * 0.5) + (((i_6845 as f64) / 9.0) * 3.0)), 3.0);;
            self.f_hl_618_0((i64f(m::round(((38.0 + (q_6848 * 1.3)) + (1.3 * m::sin(((q_6848 * 2.6) + (self.g_t_6292.get() * 0.3))))))) as f64), (i64f(m::round((39.0 - (q_6848 * 6.0)))) as f64), (if (q_6848 > 1.6) { 3 } else { (if (q_6848 > 0.6) { 2 } else { 1 }) }), &self.f_R_926(&Arr::of(vec![255.0, 255.0, 255.0]), 0.8), (0.8 * (1.0 - (q_6848 / 3.0))));
            i_6845 = i_6845 + 1;
        }
        self.f_rect_617(41.0, 46.0, 8.0, 2.0, &self.f_R_926(&Arr::of(vec![255.0, 253.0, 242.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(45.0, 46.0, 2, &self.f_R_926(&Arr::of(vec![200.0, 188.0, 168.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(41.0, 47.0, 8, &self.f_R_926(&Arr::of(vec![216.0, 84.0, 60.0]), f64::NAN), 0.35);
        self.f_hl_618_0(42.0, 46.0, 2, &self.f_R_926(&Arr::of(vec![160.0, 168.0, 184.0]), f64::NAN), f64::NAN);
        self.f_rect_617(107.0, 52.0, 7.0, 5.0, &self.f_R_926(&Arr::of(vec![232.0, 176.0, 72.0]), f64::NAN), f64::NAN);
        self.f_rect_617(108.0, 51.0, 5.0, 1.0, &self.f_R_926(&Arr::of(vec![255.0, 220.0, 136.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(108.0, 52.0, 5, &self.f_R_926(&Arr::of(vec![255.0, 232.0, 160.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(113.0, 52.0, 5, &self.f_R_926(&Arr::of(vec![176.0, 124.0, 56.0]), f64::NAN), f64::NAN);
        self.f_hl_618_0(107.0, 57.0, 7, &self.f_R_926(&Arr::of(vec![164.0, 148.0, 132.0]), f64::NAN), f64::NAN);
        self.f_line_624(114.0, 53, 118, 48, &self.f_R_926(&Arr::of(vec![232.0, 176.0, 72.0]), f64::NAN), f64::NAN);
        self.f_rect_617(110.0, 49.0, 1.0, 2.0, &self.f_R_926(&Arr::of(vec![176.0, 124.0, 56.0]), f64::NAN), f64::NAN);
        x_6846 = self.g_POST_6319.get((self.g_POST_6319.len() - 1));;
        y_6847 = 21;;
        self.f_disc_620(x_6846, y_6847, 3, &self.f_R_926(&Arr::of(vec![224.0, 164.0, 68.0]), f64::NAN), f64::NAN);
        self.f_disc_620(x_6846, y_6847, 2, &self.f_R_926(&Arr::of(vec![255.0, 253.0, 244.0]), f64::NAN), f64::NAN);
        a_6850 = self.g_S_6291.r().d[22].get();;
        self.f_line_624(x_6846, y_6847, i64f(m::round((x_6846 + (2.0 * m::sin(a_6850))))), i64f(m::round(((y_6847 as f64) - (2.0 * m::cos(a_6850))))), &self.f_R_926(&Arr::of(vec![200.0, 60.0, 56.0]), f64::NAN), f64::NAN);
        q_3_9609 = i64f(m::round((sw_6851 * 2.0)));;
        self.f_hl_618_0(116.0, 32.0, 8, &self.f_R_926(&Arr::of(vec![92.0, 132.0, 160.0]), f64::NAN), f64::NAN);
        self.f_vl_619_0(116.0, 33.0, 2, &self.f_R_926(&Arr::of(vec![92.0, 132.0, 160.0]), f64::NAN), f64::NAN);
        self.f_rect_617(121.0, 33.0, 1.0, 1.0, &self.f_R_926(&Arr::of(vec![92.0, 132.0, 160.0]), f64::NAN), f64::NAN);
        c_6849 = [2.0, 3.0, 3.0, 3.0, 4.0];;
        i_2_9607 = 0;;
        'l2: while (i_2_9607 < 5) {
            x_2_9610 = (121 + i64f(m::round((((q_3_9609 * i_2_9607) as f64) / 5.0))));;
            self.f_hl_618_1(((x_2_9610 - (i32f(vg(&c_6849, i_2_9607)) >> (1 & 31))) as f64), ((34 + i_2_9607) as f64), vg(&c_6849, i_2_9607), &self.f_R_926(&Arr::of(vec![234.0, 180.0, 76.0]), f64::NAN), f64::NAN);
            self.f_px_616_1(((x_2_9610 - (i32f(vg(&c_6849, i_2_9607)) >> (1 & 31))) as f64), ((34 + i_2_9607) as f64), &self.f_R_926(&Arr::of(vec![255.0, 228.0, 156.0]), f64::NAN), f64::NAN);
            i_2_9607 = i_2_9607 + 1;
        }
        self.f_hl_618_0(((119 + q_3_9609) as f64), 39.0, 5, &self.f_R_926(&Arr::of(vec![192.0, 136.0, 56.0]), f64::NAN), f64::NAN);
        self.f_px_616_1(((121 + i64f(m::round(((q_3_9609 as f64) * 1.4)))) as f64), 40.0, &self.f_R_926(&Arr::of(vec![140.0, 92.0, 48.0]), f64::NAN), f64::NAN);
    }

    fn f_wheel_963(&self, x_6878: i64, y_6879: i64, r_6880: i64, a_6881: f64, n_6882: i64, c_6883: &Arr<f64>, d_6884: &Arr<f64>) {
        let mut i_6885: f64 = f64::NAN;
        let mut u_6886: i64 = 0;
        let mut v_6887: i64 = 0;
        let mut q_6888: i64 = 0;
        v_6887 = (-r_6880);;
        'l1: while (v_6887 <= r_6880) {
            u_6886 = (-r_6880);;
            'l2: while (u_6886 <= r_6880) {
                'c2: {
                    q_6888 = ((u_6886 * u_6886) + (v_6887 * v_6887));;
                    if ((q_6888 as f64) > (((r_6880 * r_6880) as f64) + ((r_6880 as f64) * 0.6))) {
                        break 'c2;
                    }
                    if ((q_6888 as f64) > (((r_6880 as f64) - 0.7) * ((r_6880 as f64) - 0.7))) {
                        i_6885 = self.f_wr_905((((m::atan2((v_6887 as f64), (u_6886 as f64)) - a_6881) / (2.0 * 3.141592653589793)) * (n_6882 as f64)), 1.0);;
                        self.f_px_616_1(((x_6878 + u_6886) as f64), ((y_6879 + v_6887) as f64), &(if (i_6885 < 0.5) { c_6883.clone() } else { d_6884.clone() }), f64::NAN);
                    } else {
                        self.f_px_616_1(((x_6878 + u_6886) as f64), ((y_6879 + v_6887) as f64), &(if (q_6888 < 1) { d_6884.clone() } else { c_6883.clone() }), f64::NAN);
                    }
                }
                u_6886 = u_6886 + 1;
            }
            v_6887 = v_6887 + 1;
        }
    }

    fn f_pedestal_962(&self) {
        let mut i_6869: i64 = 0;
        let mut x_6870: i64 = 0;
        let mut a_6871: f64 = f64::NAN;
        let mut y_6872: i64 = 0;
        let mut c_6873: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6874: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6875: Arr<f64> = <Arr<f64>>::u();
        let mut g_6876: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6877: Arr<f64> = <Arr<f64>>::u();
        c_6873 = self.f_R_926(&Arr::of(vec![76.0, 148.0, 172.0]), 0.7);
        hi_6874 = self.f_R_926(&Arr::of(vec![132.0, 200.0, 216.0]), 0.7);
        lo_6875 = self.f_R_926(&Arr::of(vec![52.0, 108.0, 136.0]), 0.6);
        g_6876 = self.f_R_926(&Arr::of(vec![232.0, 180.0, 76.0]), 0.8);
        g2_6877 = self.f_R_926(&Arr::of(vec![168.0, 116.0, 52.0]), 0.7);
        self.f_rect_617(((84 - 13) as f64), 46.0, 27.0, 2.0, &self.f_R_926(&Arr::of(vec![92.0, 100.0, 120.0]), 0.7), f64::NAN);
        i_6869 = 0;;
        'l1: while (i_6869 < 12) {
            'c1: {
                a_6871 = ((((i_6869 as f64) * 3.141592653589793) / 6.0) + (self.g_TH_6310.get() * 2.2));;
                if (m::cos(a_6871) < 0.1) {
                    break 'c1;
                }
                x_6870 = i64f(m::round((84.0 - (13.0 * m::sin(a_6871)))));;
                self.f_rect_617((x_6870 as f64), 46.0, 2.0, 2.0, &self.f_R_926(&Arr::of(vec![156.0, 164.0, 176.0]), 0.9), f64::NAN);
            }
            i_6869 = i_6869 + 1;
        }
        self.f_hl_618_0(((84 - 14) as f64), 48.0, 29, &g_6876, f64::NAN);
        self.f_rect_617(((84 - 10) as f64), 49.0, 21.0, 9.0, &c_6873, f64::NAN);
        self.f_vl_619_0(((84 - 10) as f64), 49.0, 9, &hi_6874, f64::NAN);
        self.f_vl_619_0(((84 - 9) as f64), 49.0, 9, &hi_6874, f64::NAN);
        self.f_vl_619_0(((84 + 9) as f64), 49.0, 9, &lo_6875, f64::NAN);
        self.f_vl_619_0(((84 + 10) as f64), 49.0, 9, &lo_6875, f64::NAN);
        self.f_rect_617(((84 - 12) as f64), 58.0, 25.0, 2.0, &hi_6874, f64::NAN);
        self.f_rect_617(((84 - 13) as f64), 60.0, 27.0, 1.0, &lo_6875, f64::NAN);
        self.f_hl_618_0(((84 - 11) as f64), 57.0, 23, &g2_6877, f64::NAN);
        self.f_rect_617(((84 - 7) as f64), 49.0, 11.0, 8.0, &self.f_R_926(&Arr::of(vec![36.0, 80.0, 108.0]), 0.5), f64::NAN);
        self.f_wheel_963((84 - 3), 53, 3, self.g_S_6291.r().d[5].get(), 8, &g_6876, &g2_6877);
        self.f_wheel_963((84 + 2), 50, 1, ((-(self.g_S_6291.r().d[5].get())) * 2.4), 3, &self.f_R_926(&Arr::of(vec![255.0, 228.0, 156.0]), 0.8), &g2_6877);
        self.f_rect_617(((84 + 5) as f64), 49.0, 3.0, 8.0, &self.f_R_926(&Arr::of(vec![36.0, 80.0, 108.0]), 0.5), f64::NAN);
        y_6872 = (49 + i64f(m::round((self.g_S_6291.r().d[6].get() * 4.0))));;
        if (y_6872 > 49) {
            self.f_vl_619_0(((84 + 6) as f64), 49.0, (y_6872 - 49), &self.f_R_926(&Arr::of(vec![200.0, 204.0, 208.0]), 0.8), f64::NAN);
        }
        self.f_rect_617(((84 + 5) as f64), (y_6872 as f64), 3.0, 4.0, &self.f_R_926(&Arr::of(vec![240.0, 240.0, 232.0]), 0.8), f64::NAN);
        self.f_hl_618_0(((84 + 5) as f64), ((y_6872 + 3) as f64), 3, &self.f_R_926(&Arr::of(vec![152.0, 160.0, 172.0]), 0.8), f64::NAN);
    }

    fn f_lens_961(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6852: i64 = 0;
        let mut p_6853: i64 = 0;
        let mut a_6854: f64 = f64::NAN;
        let mut q_6855: f64 = f64::NAN;
        let mut v_6856: f64 = f64::NAN;
        let mut k_6857: i64 = 0;
        let mut c_6858: Arr<f64> = <Arr<f64>>::u();
        let mut n_6859: i64 = 0;
        let mut j_6860: f64 = f64::NAN;
        let mut on_6861: f64 = f64::NAN;
        let mut u_6862: f64 = f64::NAN;
        let mut u2_6863: f64 = f64::NAN;
        let mut w__6864: f64 = f64::NAN;
        let mut bk_6865: f64 = f64::NAN;
        let mut tr_6866: f64 = f64::NAN;
        let mut al_6867: f64 = f64::NAN;
        let mut y_6868: i64 = 0;
        let mut i_2_9611: i64 = 0;
        let mut i_3_9612: i64 = 0;
        let mut c_3_9614: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9615: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_9616: Arr<f64> = <Arr<f64>>::u();
        let mut c_6_9617: Arr<f64> = <Arr<f64>>::u();
        let mut c_7_9618: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9620: f64 = f64::NAN;
        let mut a_2_9626: f64 = f64::NAN;
        let mut v_2_9630: i64 = 0;
        let mut v_4_9632: f64 = f64::NAN;
        let mut v_5_9633: i64 = 0;
        let mut v_6_9634: i64 = 0;
        let mut bk_2_9635: f64 = f64::NAN;
        let mut bk_3_9636: i64 = 0;
        let mut al_2_9638: f64 = f64::NAN;
        let mut tr_2_9640: f64 = f64::NAN;
        j_6860 = (8.0 / (2.0 * 3.141592653589793));
        on_6861 = self.f_sm_902(self.g_LMP_6302.get());
        i_6852 = 0;;
        'l1: while (i_6852 < 5) {
            c_6858 = self.f_C_1(&self.g_GL_6406.get(i_6852));;
            q_6855 = (0.62 + (0.1 * self.g_N_6296.get()));;
            self.g_RG_6410.set(i_6852, Arr::<f64>::of(vec![(c_6858.get(0) * (((self.g_RM_6301.get(0) / 255.0) * (1.0 - q_6855)) + q_6855)), (c_6858.get(1) * (((self.g_RM_6301.get(1) / 255.0) * (1.0 - q_6855)) + q_6855)), (c_6858.get(2) * (((self.g_RM_6301.get(2) / 255.0) * (1.0 - q_6855)) + q_6855))]));;
            { let t0 = i_6852; let t1 = self.f_mx_903(&self.f_R_926(&self.g_BR_6407.get(i_6852), 0.8), &self.g_BR_6407.get(i_6852), (0.35 * on_6861)); self.g_RBc_6411.set(t0, t1); };
            if (self.g_fl_6311.get() > 0.02) {
                { let t2 = i_6852; let t3 = self.f_mx_903(&self.g_RG_6410.get(i_6852), &Arr::of(vec![255.0, 244.0, 220.0]), (self.g_fl_6311.get() * 0.45)); self.g_RG_6410.set(t2, t3); };
            }
            i_6852 = i_6852 + 1;
        }
        i_2_9611 = 0;;
        'l2: while (i_2_9611 < 6) {
            { let t4 = i_2_9611; let t5 = self.f_C_1(&self.g_LCO_6409.get(i_2_9611)); self.g_LCc_6412.set(t4, t5); };
            i_2_9611 = i_2_9611 + 1;
        }
        c_3_9614 = self.f_R_926(&Arr::of(vec![192.0, 136.0, 56.0]), 0.8);;
        self.f_rect_617(84.0, 30.0, 1.0, 14.0, &c_3_9614, f64::NAN);
        self.f_rect_617(((84 - 1) as f64), 29.0, 3.0, 2.0, &c_3_9614, f64::NAN);
        self.f_rect_617(((84 - 1) as f64), 24.0, 3.0, 5.0, &self.f_mx_903(&self.f_R_926(&Arr::of(vec![244.0, 244.0, 232.0]), 0.8), &Arr::of(vec![255.0, 255.0, 255.0]), on_6861), f64::NAN);
        i_3_9612 = 0;;
        'l3: while (i_3_9612 < self.g_LN_6329.get()) {
            'c3: {
                p_6853 = self.g_LPp_6330.r().geti(i_3_9612);;
                k_6857 = self.g_LPk_6331.r().geti(i_3_9612);;
                u_6862 = self.g_LPu_6336.r().get(i_3_9612);;
                u2_6863 = (u_6862 * u_6862);;
                w__6864 = (((3.141592653589793 / 4.0) * self.g_LPr_6334.r().get(i_3_9612)) * m::sqrt((1.0 - u2_6863)));;
                a_6854 = ((((3.141592653589793 - self.g_LPf_6333.r().get(i_3_9612)) - self.g_TH_6310.get()) * j_6860) + 0.5);;
                a_2_9626 = (a_6854 - ((i64f(m::floor((a_6854 / 8.0))) * 8) as f64));;
                n_6859 = (i32f(a_2_9626) | i32i(0));;
                q_3_9620 = (a_2_9626 - (n_6859 as f64));;
                if (q_3_9620 > 0.5) {
                    q_3_9620 = (1.0 - q_3_9620);;
                }
                q_3_9620 = (q_3_9620 * w__6864);;
                y_6868 = (i32f(((p_6853 as f64) / ((128 * 3) as f64))) | i32i(0));;
                if (k_6857 == 0) {
                    v_6856 = (self.g_LPt_6332.r().get(i_3_9612) * 5.0);;
                    v_2_9630 = (if (v_6856 < 0.0) { 0 } else { (if (v_6856 > 4.0) { 4 } else { (i32f(v_6856) | i32i(0)) }) });;
                    c_4_9615 = self.g_RBc_6411.get(v_2_9630);;
                    l_g_fb_5.set(p_6853, c_4_9615.get(0));;
                    l_g_fb_5.set((p_6853 + 1), c_4_9615.get(1));;
                    l_g_fb_5.set((p_6853 + 2), c_4_9615.get(2));;
                    break 'c3;
                }
                if (q_3_9620 < 0.62) {
                    c_5_9616 = self.g_RBc_6411.get(((if (u_6862 < (-0.2)) { 3 } else { (if (u_6862 > 0.6) { 1 } else { 2 }) }) - (if ((y_6868 > 14) && (y_6868 < 38)) { 0 } else { 1 })));;
                    l_g_fb_5.set(p_6853, c_5_9616.get(0));;
                    l_g_fb_5.set((p_6853 + 1), c_5_9616.get(1));;
                    l_g_fb_5.set((p_6853 + 2), c_5_9616.get(2));;
                    break 'c3;
                }
                if ((k_6857 == 4) && ((m::abs(u_6862) * (self.g_LPr_6334.r().get(i_3_9612) + 0.5)) > (self.g_LPr_6334.r().get(i_3_9612) - 1.5))) {
                    break 'c3;
                }
                bk_6865 = (((self.g_LPf_6333.r().get(i_3_9612) - self.g_TH_6310.get()) * j_6860) + 0.5);;
                bk_2_9635 = (bk_6865 - (i64f(m::floor(bk_6865)) as f64));;
                if (bk_2_9635 > 0.5) {
                    bk_2_9635 = (1.0 - bk_2_9635);;
                }
                bk_3_9636 = (if ((bk_2_9635 * w__6864) < 0.6) { 1 } else { 0 });;
                v_4_9632 = (if (k_6857 == 1) { 3.0 } else { (if (k_6857 == 2) { 0.8 } else { (if (k_6857 == 3) { 2.3 } else { 1.0 }) }) });;
                v_4_9632 = (v_4_9632 + ((((if ((i32i(n_6859) & i32i(1)) != 0) { (-0.35) } else { 0.25 }) + (if ((i32i(n_6859) & i32i(3)) != 0) { 0.0 } else { 0.8 })) + (if ((u_6862 > (-0.72)) && (u_6862 < (-0.5))) { 1.1 } else { 0.0 })) - (if (u2_6863 > 0.74) { 0.9 } else { 0.0 })));;
                v_5_9633 = (if (v_4_9632 < 0.0) { 0 } else { (if (v_4_9632 > 4.0) { 4 } else { (i32f(v_4_9632) | i32i(0)) }) });;
                c_6_9617 = self.g_RG_6410.get(v_5_9633);;
                al_6867 = (if (k_6857 == 4) { 0.3 } else { (if (k_6857 == 3) { 0.46 } else { (if (k_6857 == 1) { 0.78 } else { 0.7 }) }) });;
                if (bk_3_9636 != 0) {
                    al_6867 = ((al_6867 * 0.6) + 0.25);; c_6_9617 = self.g_RG_6410.get(0);;
                }
                tr_6866 = (1.0 - al_6867);;
                l_g_fb_5.set(p_6853, (((l_g_fb_5.geti(p_6853) as f64) * tr_6866) + (c_6_9617.get(0) * al_6867)));;
                l_g_fb_5.set((p_6853 + 1), (((l_g_fb_5.geti((p_6853 + 1)) as f64) * tr_6866) + (c_6_9617.get(1) * al_6867)));;
                l_g_fb_5.set((p_6853 + 2), (((l_g_fb_5.geti((p_6853 + 2)) as f64) * tr_6866) + (c_6_9617.get(2) * al_6867)));;
                v_6_9634 = self.g_LPc_6335.r().geti(i_3_9612);;
                if (((v_6_9634 != 0) && (v_6_9634 < 5)) && !((i32i(n_6859) & i32i(3)) != 0)) {
                    v_6_9634 = v_6_9634 + 1;
                }
                if ((v_6_9634 != 0) && (on_6861 > 0.02)) {
                    al_2_9638 = (vg(&self.g_LA_6408, v_6_9634) * on_6861);;
                    c_7_9618 = self.g_LCc_6412.get(v_6_9634);;
                    tr_2_9640 = (1.0 - al_2_9638);;
                    l_g_fb_5.set(p_6853, (((l_g_fb_5.geti(p_6853) as f64) * tr_2_9640) + (c_7_9618.get(0) * al_2_9638)));;
                    l_g_fb_5.set((p_6853 + 1), (((l_g_fb_5.geti((p_6853 + 1)) as f64) * tr_2_9640) + (c_7_9618.get(1) * al_2_9638)));;
                    l_g_fb_5.set((p_6853 + 2), (((l_g_fb_5.geti((p_6853 + 2)) as f64) * tr_2_9640) + (c_7_9618.get(2) * al_2_9638)));;
                }
            }
            i_3_9612 = i_3_9612 + 1;
        }
        self.f_pedestal_962();
    }

    fn f_lite_964_2(&self, cx_6889: f64, cy_6890: i64, rx_6891: i64, ry_6892: i64, g_6893: f64, r1_6894: i64, g1_6895: f64, b1_6896: f64) {
        let mut ya_6897: i64 = 0;
        let mut yb_6898: i64 = 0;
        let mut xa_6899: i64 = 0;
        let mut xb_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut y_6902: i64 = 0;
        let mut d_6903: f64 = f64::NAN;
        let mut v_6904: f64 = f64::NAN;
        let mut i_6905: i64 = 0;
        let mut q_6906: f64 = f64::NAN;
        let mut f_6907: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9650: f64 = f64::NAN;
        let mut q_2_9652: f64 = f64::NAN;
        let mut q_3_9653: f64 = f64::NAN;
        if (g_6893 < 0.02) {
            return;
        }
        ya_6897 = 0.max((cy_6890 - ry_6892));
        yb_6898 = (64 - 1).min((cy_6890 + ry_6892));
        xa_6899 = 0.max(i64f(m::ceil((cx_6889 - (rx_6891 as f64)))));
        xb_6900 = (128 - 1).min(i64f(m::floor((cx_6889 + (rx_6891 as f64)))));
        f_6907 = self.g_fb_5.clone();
        y_6902 = ya_6897;;
        'l1: while (y_6902 <= yb_6898) {
            v_6904 = (((y_6902 - cy_6890) as f64) / (ry_6892 as f64));;
            v_6904 = (v_6904 * v_6904);;
            x_6901 = xa_6899;; i_6905 = (((y_6902 * 128) + xa_6899) * 3);;
            'l2: while (x_6901 <= xb_6900) {
                'c2: {
                    d_6903 = (((x_6901 as f64) - cx_6889) / (rx_6891 as f64));;
                    d_2_9650 = ((1.0 - (d_6903 * d_6903)) - v_6904);;
                    if (d_2_9650 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9650 = (d_2_9650 * ((d_2_9650 * g_6893) * 255.0));;
                    q_6906 = ((f_6907.geti(i_6905) as f64) + (d_2_9650 * (r1_6894 as f64)));;
                    f_6907.set(i_6905, (if (q_6906 > 255.0) { 255.0 } else { q_6906 }));;
                    q_2_9652 = ((f_6907.geti((i_6905 + 1)) as f64) + (d_2_9650 * g1_6895));;
                    f_6907.set((i_6905 + 1), (if (q_2_9652 > 255.0) { 255.0 } else { q_2_9652 }));;
                    q_3_9653 = ((f_6907.geti((i_6905 + 2)) as f64) + (d_2_9650 * b1_6896));;
                    f_6907.set((i_6905 + 2), (if (q_3_9653 > 255.0) { 255.0 } else { q_3_9653 }));;
                }
                x_6901 = x_6901 + 1; i_6905 = (i_6905 + 3);;
            }
            y_6902 = y_6902 + 1;
        }
    }

    fn f_anon_975(&self, c_6949: &R<S6>, o_6950: &R<S0>) {
        let mut pg_6951: Sym = Sym(0);
        let mut hr_6952: f64 = f64::NAN;
        let mut first_6953: bool = false;
        let mut i_6954: i64 = 0;
        pg_6951 = { let t0 = o_6950.page_.get(); if t0.some() { t0 } else { (if (o_6950.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_6950.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_6950.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_6950.wind_.get() >= 19.0) { Sym(133) } else { (if (o_6950.wx_.get() == Sym(134)) { Sym(134) } else { Sym(135) }) }) }) }) }) } };
        hr_6952 = { let t1 = self.g_HOUR_6290.dg(o_6950.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        first_6953 = !(c_6949.st_.r().lamp2_.get()).some();
        if !self.g_SC_6288.dg(pg_6951).some() {
            pg_6951 = Sym(135);;
        }
        self.g_t_6292.set(c_6949.t_.get());;
        self.g_dt_6293.set(m::min(0.1, { let t2 = c_6949.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        if !(self.g_RN_6321.get() != 0) {
            self.f_build_914();
        }
        if first_6953 {
            { let t3 = c_6949.st_.get(); let t4 = self.f_fresh_965(pg_6951, hr_6952); t3.lamp2_.set(t4); };
        }
        self.g_S_6291.set(c_6949.st_.r().lamp2_.get());;
        self.f_weather_973(pg_6951, hr_6952, first_6953);
        self.f_run_974(pg_6951, hr_6952, first_6953);
        self.f_sky_931();
        self.f_sea_932();
        i_6954 = 1;;
        'l1: while (i_6954 < 4) {
            self.f_ship_937((i_6954 % 3));
            i_6954 = i_6954 + 1;
        }
        self.f_land_938();
        self.f_reef_941();
        self.f_gulls_950();
        self.f_fog_943();
        self.f_falling_948();
        self.f_storms_949();
        self.f_gallery_951();
        self.f_glassy_953();
        self.f_room_959();
        self.f_beams_944();
        self.f_props_960();
        self.f_lens_961();
        self.f_lite_964_2(84.0, 26, 30, 24, (self.g_LMP_6302.get() * ((((0.12 * self.g_N_6296.get()) + (0.08 * self.g_U_6295.get())) + (0.04 * self.g_D_6294.get())) + (0.05 * self.f_w_912(Sym(137))))), 1, 0.8, 0.5);
    }

    fn f___frame_978(&self, op_6956: f64, t_6957: f64, dt_6958: f64, tod_6959: Sym, wx_6960: Sym, wind_6961: f64, page_6962: Sym, haze_6963: f64, lights_6964: bool, k_6965: f64, tt_6966: f64, p_6967: f64) {
        let mut o_6968: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_977();
        }
        if (op_6956 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), lamp2_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_6968 = R::new(S0 { tod_: Cell::new(tod_6959), wx_: Cell::new(wx_6960), wind_: Cell::new(wind_6961), haze_: Cell::new(haze_6963), lights_: Cell::new(lights_6964), future_: Cell::new(wx_6960), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6962) });
        self.g___c_310.t_.set(t_6957);;
        self.g___c_310.dt_.set(dt_6958);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_975(&self.g___c_310, &o_6968);
        self.f_noClip_19();
    }

    fn f_anon_957(&self) {
        let l_g_NA_6396 = self.g_NA_6396.sl();
        let l_g_NB_6397 = self.g_NB_6397.sl();
        let mut i_6805: i64 = 0;
        i_6805 = 0;
        'l1: while (i_6805 < 2048) {
            { let t0 = i_6805; let t1 = self.f_n1_901_0(((i_6805 as f64) / 40.0), 40); l_g_NA_6396.set(t0, t1); };
            { let t2 = i_6805; let t3 = self.f_n1_901_0(((i_6805 as f64) / 40.0), 41); l_g_NB_6397.set(t2, t3); };
            i_6805 = i_6805 + 1;
        }
    }

    fn f_anon_956(&self) {
        self.f_anon_957();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            956 => { self.f_anon_956(); },
            _ => undef_fn(f_),
        }
    }

    fn f_fS0_968(&self, e_6928: &R<S18>) -> Arr<[f64; 3]> {
        return Arr::<[f64; 3]>::of(vec![e_6928.sk_.r().at(0).get(0), e_6928.sk_.r().at(1).get(0), e_6928.sk_.r().at(2).get(0)]);
    }

    fn f_fS1_969(&self, e_6929: &R<S18>) -> Arr<[f64; 3]> {
        return Arr::<[f64; 3]>::of(vec![e_6929.sk_.r().at(0).get(1), e_6929.sk_.r().at(1).get(1), e_6929.sk_.r().at(2).get(1)]);
    }

    fn f_fS2_970(&self, e_6930: &R<S18>) -> Arr<[f64; 3]> {
        return Arr::<[f64; 3]>::of(vec![e_6930.sk_.r().at(0).get(2), e_6930.sk_.r().at(1).get(2), e_6930.sk_.r().at(2).get(2)]);
    }

    fn f_fQ_971(&self, e_6931: &R<S18>) -> Arr<[f64; 3]> {
        return e_6931.sq_.get();
    }

    fn f_fR_972(&self, e_6932: &R<S18>) -> Arr<[f64; 3]> {
        return e_6932.sr_.get();
    }

    fn call1(&self, f_: u16, a0_: &R<S18>) -> Arr<[f64; 3]> {
        match f_ {
            968 => self.f_fS0_968(a0_),
            969 => self.f_fS1_969(a0_),
            970 => self.f_fS2_970(a0_),
            971 => self.f_fQ_971(a0_),
            972 => self.f_fR_972(a0_),
            _ => undef_fn(f_),
        }
    }
}
