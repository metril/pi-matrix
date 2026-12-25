// Converted from the JS world "citytram" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("citytram.bin");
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
    ctram_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), ctram_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// tw V v left hk hl cl rb sh rw rt fq fa fn cs cap ic we sh2 bl wp wa cv slu fld wet ha fa2 wh sp sn sq sl sg o on ov sw swn wx wy
    d: [Cell<f64>; 41],
    x: Extra<f64>,
    w_: JC<R<S15>>,
    pr_: JC<R<S16>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    sfr_: JC<R<S19>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S5: [Sym; 41] = [Sym(185), Sym(88), Sym(120), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(198), Sym(138), Sym(140), Sym(142), Sym(144), Sym(145), Sym(147), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(113), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 185 => Some(0), 88 => Some(1), 120 => Some(2), 186 => Some(3), 187 => Some(4), 188 => Some(5), 189 => Some(6), 190 => Some(7), 191 => Some(8), 192 => Some(9), 193 => Some(10), 194 => Some(11), 195 => Some(12), 196 => Some(13), 197 => Some(14), 148 => Some(15), 149 => Some(16), 150 => Some(17), 151 => Some(18), 152 => Some(19), 153 => Some(20), 198 => Some(21), 138 => Some(22), 140 => Some(23), 142 => Some(24), 144 => Some(25), 145 => Some(26), 147 => Some(27), 199 => Some(28), 200 => Some(29), 201 => Some(30), 202 => Some(31), 203 => Some(32), 204 => Some(33), 113 => Some(34), 205 => Some(35), 206 => Some(36), 207 => Some(37), 208 => Some(38), 209 => Some(39), 210 => Some(40), _ => None } }
impl S5 {
    fn dg(&self, k: Sym) -> f64 { match K_S5_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S5_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S30>>,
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S8: [Sym; 12] = [Sym(130), Sym(132), Sym(131), Sym(160), Sym(184), Sym(136), Sym(137), Sym(146), Sym(141), Sym(139), Sym(135), Sym(143)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 132 => Some(1), 131 => Some(2), 160 => Some(3), 184 => Some(4), 136 => Some(5), 137 => Some(6), 146 => Some(7), 141 => Some(8), 139 => Some(9), 135 => Some(10), 143 => Some(11), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S9: [Sym; 3] = [Sym(211), Sym(212), Sym(213)];
#[inline] fn K_S9_(k: Sym) -> Option<usize> { match k.0 { 211 => Some(0), 212 => Some(1), 213 => Some(2), _ => None } }
impl S9 {
    fn dg(&self, k: Sym) -> f64 { match K_S9_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S9_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S10 {
    r_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    k_: Cell<f64>,
    p_: Cell<f64>,
    n_: JC<Arr<f64>>,
    w_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { r_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), k_: Ld::ld(r), p_: Ld::ld(r), n_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S11 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S12 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S13 {
    _0_: JC<Arr<f64>>,
    _1_: Cell<Sym>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S14 {
    /// o j J
    d: [JC<Arr<Arr<Ta<u16>>>>; 3],
    x: Extra<Arr<Arr<Ta<u16>>>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(113), Sym(108), Sym(76)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 113 => Some(0), 108 => Some(1), 76 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> Arr<Arr<Ta<u16>>> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<Ta<u16>>>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    /// storm rain downpour fog sleet lightning clear partly windy hail cloudy snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 12] = [Sym(143), Sym(136), Sym(137), Sym(184), Sym(141), Sym(135), Sym(130), Sym(132), Sym(131), Sym(146), Sym(160), Sym(139)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 143 => Some(0), 136 => Some(1), 137 => Some(2), 184 => Some(3), 141 => Some(4), 135 => Some(5), 130 => Some(6), 132 => Some(7), 131 => Some(8), 146 => Some(9), 160 => Some(10), 139 => Some(11), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// rain downpour storm sleet snow hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 6] = [Sym(136), Sym(137), Sym(143), Sym(141), Sym(139), Sym(146)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 137 => Some(1), 143 => Some(2), 141 => Some(3), 139 => Some(4), 146 => Some(5), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(130), Sym(132), Sym(131), Sym(160), Sym(184), Sym(136), Sym(137), Sym(146), Sym(141), Sym(139), Sym(135), Sym(143)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 132 => Some(1), 131 => Some(2), 160 => Some(3), 184 => Some(4), 136 => Some(5), 137 => Some(6), 146 => Some(7), 141 => Some(8), 139 => Some(9), 135 => Some(10), 143 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    s_: JC<Arr<Arr<Arr<f64>>>>,
    q_: JC<Arr<Arr<f64>>>,
    a_: JC<Arr<Arr<f64>>>,
    r_: JC<Arr<Arr<f64>>>,
    l_: Cell<[f64; 3]>,
    v_: Cell<f64>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { s_: Ld::ld(r), q_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S19 {
    m_: JC<R<S25>>,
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
    ord: Ord_,
    /// partly partly2 windy windy2
    d: [JC<R<S21>>; 4],
    x: Extra<R<S21>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 4] = [Sym(132), Sym(133), Sym(131), Sym(134)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 132 => Some(0), 133 => Some(1), 131 => Some(2), 134 => Some(3), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> R<S21> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S21>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S21 {
    x_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
    b_: JC<Arr<[f64; 2]>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { x_: Ld::ld(r), t_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S22 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 5] = [Sym(136), Sym(137), Sym(143), Sym(141), Sym(146)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 137 => Some(1), 143 => Some(2), 141 => Some(3), 146 => Some(4), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// rain downpour storm sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 4] = [Sym(136), Sym(137), Sym(143), Sym(141)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 137 => Some(1), 143 => Some(2), 141 => Some(3), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S25 {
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
    en_: JC<Arr<R<S26>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    c_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), y_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S28 {
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 7] = [Sym(160), Sym(136), Sym(137), Sym(146), Sym(141), Sym(139), Sym(143)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 160 => Some(0), 136 => Some(1), 137 => Some(2), 146 => Some(3), 141 => Some(4), 139 => Some(5), 143 => Some(6), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S30 {
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S6>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_HOUR_6379: R<S9>,
    g_SC_6380: R<S8>,
    g_PN_6381: Arr<Sym>,
    g_OPEN_6382: R<S17>,
    g_STOPS_6383: [f64; 4],
    g_G_6386: JC<Ta<f64>>,
    g_GI_6387: JC<Ta<i32>>,
    g_HM_6388: Cell<f64>,
    g_PAL_6394: Arr<R<S10>>,
    g_PIX_6395: NMap<f64>,
    g_NP_6396: Cell<i64>,
    g_S3_6402: JC<Ta<u16>>,
    g_TOP3_6403: JC<Ta<i16>>,
    g_STK_6404: Arr<[f64; 3]>,
    g_TRE_6405: Arr<R<S12>>,
    g_DRN_6406: Arr<[f64; 2]>,
    g_FRT_6407: Arr<R<S12>>,
    g_FAC_6408: Arr<Arr<f64>>,
    g_S2_6429: JC<Ta<u16>>,
    g_T2_6430: JC<Ta<i32>>,
    g_S1_6435: JC<Ta<u16>>,
    g_S0_6437: JC<Ta<u16>>,
    g_WANT_6439: Arr<[f64; 2]>,
    g_TA_6452: JC<Ta<u8>>,
    g_TB_6453: JC<Ta<u8>>,
    g_TI_6454: NMap<f64>,
    g_TL_6455: Arr<R<S13>>,
    g_PO_6456: JC<Ta<f64>>,
    g_CR_6459: R<S14>,
    g_D_6461: Cell<f64>,
    g_U_6462: Cell<f64>,
    g_N_6463: Cell<f64>,
    g_S_6464: JC<R<S5>>,
    g_t_6465: Cell<f64>,
    g_dt_6466: Cell<f64>,
    g_w1_6467: JC<R<S15>>,
    g_pr_6468: JC<R<S16>>,
    g_SK_6469: JC<Arr<Arr<f64>>>,
    g_AMB_6470: JC<Arr<f64>>,
    g_DAMB_6471: JC<Arr<f64>>,
    g_WQ_6472: JC<Arr<f64>>,
    g_LMP_6473: Cell<f64>,
    g_HZ_6474: Cell<f64>,
    g_HZC_6475: JC<Arr<f64>>,
    g_SUN_6476: Cell<f64>,
    g_MOON_6477: Cell<f64>,
    g_WD_6478: Cell<f64>,
    g_LC_6479: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6480: JC<Arr<f64>>,
    g_RIA_6481: Cell<f64>,
    g_NLIT_6482: Cell<f64>,
    g_cv_6483: Cell<f64>,
    g_slu_6484: Cell<f64>,
    g_fld_6485: Cell<f64>,
    g_wet_6486: Cell<f64>,
    g_chop_6487: Cell<f64>,
    g_fl_6488: Cell<f64>,
    g_VS_6489: Cell<f64>,
    g_CX3_6490: Cell<f64>,
    g_CY3_6491: Cell<f64>,
    g_CYF_6492: Cell<f64>,
    g_HGT_6493: Cell<f64>,
    g_BASE_6494: Cell<f64>,
    g_SLP_6495: Cell<f64>,
    g_B0_6496: Ta<u8>,
    g_B1_6497: Ta<u8>,
    g_B2_6498: Ta<u8>,
    g_B3_6499: Ta<u8>,
    g_PT_6500: Ta<u8>,
    g_CLOUD_6507: R<S20>,
    g_EDGEP_6508: R<S28>,
    g_BOAT_6525: Arr<R<S29>>,
    g_RD_6531: Ta<f64>,
    g_GS_6532: Ta<f64>,
    g_SUB_6544: [f64; 3],
    g_HF_6551: Ta<f64>,
    g_RAINY_6583: R<S22>,
}
impl Core for W {
    const ID: &'static str = "citytram";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_HOUR_6379: Ld::ld(r), g_SC_6380: Ld::ld(r), g_PN_6381: Ld::ld(r), g_OPEN_6382: Ld::ld(r), g_STOPS_6383: Ld::ld(r), g_G_6386: Ld::ld(r), g_GI_6387: Ld::ld(r), g_HM_6388: Ld::ld(r), g_PAL_6394: Ld::ld(r), g_PIX_6395: Ld::ld(r), g_NP_6396: Ld::ld(r), g_S3_6402: Ld::ld(r), g_TOP3_6403: Ld::ld(r), g_STK_6404: Ld::ld(r), g_TRE_6405: Ld::ld(r), g_DRN_6406: Ld::ld(r), g_FRT_6407: Ld::ld(r), g_FAC_6408: Ld::ld(r), g_S2_6429: Ld::ld(r), g_T2_6430: Ld::ld(r), g_S1_6435: Ld::ld(r), g_S0_6437: Ld::ld(r), g_WANT_6439: Ld::ld(r), g_TA_6452: Ld::ld(r), g_TB_6453: Ld::ld(r), g_TI_6454: Ld::ld(r), g_TL_6455: Ld::ld(r), g_PO_6456: Ld::ld(r), g_CR_6459: Ld::ld(r), g_D_6461: Ld::ld(r), g_U_6462: Ld::ld(r), g_N_6463: Ld::ld(r), g_S_6464: Ld::ld(r), g_t_6465: Ld::ld(r), g_dt_6466: Ld::ld(r), g_w1_6467: Ld::ld(r), g_pr_6468: Ld::ld(r), g_SK_6469: Ld::ld(r), g_AMB_6470: Ld::ld(r), g_DAMB_6471: Ld::ld(r), g_WQ_6472: Ld::ld(r), g_LMP_6473: Ld::ld(r), g_HZ_6474: Ld::ld(r), g_HZC_6475: Ld::ld(r), g_SUN_6476: Ld::ld(r), g_MOON_6477: Ld::ld(r), g_WD_6478: Ld::ld(r), g_LC_6479: Ld::ld(r), g_RIM_6480: Ld::ld(r), g_RIA_6481: Ld::ld(r), g_NLIT_6482: Ld::ld(r), g_cv_6483: Ld::ld(r), g_slu_6484: Ld::ld(r), g_fld_6485: Ld::ld(r), g_wet_6486: Ld::ld(r), g_chop_6487: Ld::ld(r), g_fl_6488: Ld::ld(r), g_VS_6489: Ld::ld(r), g_CX3_6490: Ld::ld(r), g_CY3_6491: Ld::ld(r), g_CYF_6492: Ld::ld(r), g_HGT_6493: Ld::ld(r), g_BASE_6494: Ld::ld(r), g_SLP_6495: Ld::ld(r), g_B0_6496: Ld::ld(r), g_B1_6497: Ld::ld(r), g_B2_6498: Ld::ld(r), g_B3_6499: Ld::ld(r), g_PT_6500: Ld::ld(r), g_CLOUD_6507: Ld::ld(r), g_EDGEP_6508: Ld::ld(r), g_BOAT_6525: Ld::ld(r), g_RD_6531: Ld::ld(r), g_GS_6532: Ld::ld(r), g_SUB_6544: Ld::ld(r), g_HF_6551: Ld::ld(r), g_RAINY_6583: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1093(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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

    fn f_open_592(&self, n_3747: f64) -> R<S1> {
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
        let mut k_2_8891: i64 = 0;
        let mut k_3_8892: i64 = 0;
        let mut k_4_8893: i64 = 0;
        let mut i_2_8894: i64 = 0;
        let mut i_3_8895: i64 = 0;
        let mut i_4_8896: i64 = 0;
        let mut p_2_8901: i64 = 0;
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
        i_2_8894 = 0;;
        'l2: while (i_2_8894 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8894 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8894 = i_2_8894 + 1;
        }
        i_3_8895 = 0;;
        'l3: while (i_3_8895 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8895 = i_3_8895 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8896 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8896 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8896 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8896; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8896, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8896, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8891 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8896; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8891) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8892 = (H_3761.geti(i_4_8896) - p_3765);;
                    k_4_8893 = (if (k_3_8892 < (-1)) { 0 } else { (if (k_3_8892 < 0) { 1 } else { (if (k_3_8892 == 0) { 2 } else { (if (k_3_8892 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8901 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8896; let t6 = self.f_sym_594((4096 + (((p_2_8901 * 5) + k_4_8893) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
                }
                x_3751 = x_3751 + 1;
            }
            y_3752 = y_3752 + 1;
        }
        return { let t7 = n_3747; let t8 = R::new(S1 { A_: JC::new(A_3760.clone()), H_: JC::new(H_3761.clone()), U_: JC::new(U_3762.clone()) }); self.g_MAPS_3702.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4011: i64 = 0;
        i_4011 = 0;
        'l1: while (i_4011 < 11) {
            let _ = self.f_open_592((i_4011 as f64));
            i_4011 = i_4011 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_936_0(&self, v_6591: f64, a_6592: f64, b_6593: f64) -> f64 {
        return (if (v_6591 < a_6592) { a_6592 } else { (if (v_6591 > b_6593) { b_6593 } else { v_6591 }) });
    }

    fn f_sm_947(&self, q_6667: f64) -> f64 {
        let mut q_2_10264: f64 = f64::NAN;
        q_2_10264 = self.f_clamp_936_0(q_6667, 0.0, 1.0);;
        return ((q_2_10264 * q_2_10264) * (3.0 - (2.0 * q_2_10264)));
    }

    fn f_lerp_937_0(&self, a_6594: f64, b_6595: f64, t_6596: f64) -> f64 {
        return (a_6594 + ((b_6595 - a_6594) * t_6596));
    }

    fn f_wrap_950_0(&self, v_6675: i64, n_6676: i64) -> f64 {
        return ((((v_6675 as f64) % (n_6676 as f64)) + (n_6676 as f64)) % (n_6676 as f64));
    }

    fn f_clamp_936_1(&self, v_6591: f64, a_6592: i64, b_6593: i64) -> f64 {
        return (if (v_6591 < (a_6592 as f64)) { (a_6592 as f64) } else { (if (v_6591 > (b_6593 as f64)) { (b_6593 as f64) } else { v_6591 }) });
    }

    fn f_m_957_0(&self, col_6694: &Arr<f64>, k_6695: f64, p_6696: f64) -> f64 {
        let mut col_6694 = col_6694.clone();
        let mut n_6697: f64 = f64::NAN;
        let mut e_6698: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_10272: f64 = f64::NAN;
        let mut p_2_10273: f64 = f64::NAN;
        k_2_10272 = { let t0 = k_6695; if tr(t0) { t0 } else { 0.0 } };;
        p_2_10273 = { let t1 = p_6696; if tr(t1) { t1 } else { 0.0 } };;
        n_6697 = (((((((col_6694.get(0) * 65536.0) + (col_6694.get(1) * 256.0)) + col_6694.get(2)) * 16.0) + k_2_10272) * 64.0) + p_2_10273);
        if tr(self.g_PIX_6395.get(n_6697)) {
            return self.g_PIX_6395.get(n_6697);
        }
        e_6698 = col_6694.clone();;
        let _ = self.g_PAL_6394.clone().push(R::new(S10 { r_: Cell::new((e_6698.get(0) + 1e-7)), g_: Cell::new((e_6698.get(1) + 1e-7)), b_: Cell::new((e_6698.get(2) + 1e-7)), k_: Cell::new(k_2_10272), p_: Cell::new(p_2_10273), n_: JC::new(col_6694.clone()), w_: Cell::new(self.f_clamp_936_1(((m::min(e_6698.get(0), e_6698.get(1)) - e_6698.get(2)) / 140.0), 0, 1)) }));
        self.g_PIX_6395.set(n_6697, (self.g_NP_6396.get() as f64));;
        return ({ let o_ = self.g_NP_6396.get(); self.g_NP_6396.set(o_ + 1); o_ } as f64);
    }

    fn f_X_955_0(&self, s_6692: i64) -> f64 {
        return self.f_wrap_950_0((2880 - s_6692), 2880);
    }

    fn f_wrap_950_1(&self, v_6675: f64, n_6676: i64) -> f64 {
        return (((v_6675 % (n_6676 as f64)) + (n_6676 as f64)) % (n_6676 as f64));
    }

    fn f_p3_960_0(&self, x_6704: f64, y_6705: i64, i_6706: f64) {
        let mut r_6707: i64 = 0;
        let mut x_2_10274: f64 = f64::NAN;
        x_2_10274 = self.f_wrap_950_1(x_6704, 2880);;
        r_6707 = ((y_6705 - self.g_GI_6387.r().getif(x_2_10274)) + 76);
        if ((r_6707 >= 0) && (r_6707 < 118)) {
            self.g_S3_6402.r().setf(((x_2_10274 * 118.0) + (r_6707 as f64)), i_6706);;
        }
    }

    fn f_b3_961_0(&self, x_6708: f64, y_6709: i64, w_6710: i64, h_6711: i64, i_6712: f64) {
        let mut a_6713: i64 = 0;
        let mut b_6714: i64 = 0;
        a_6713 = 0;
        'l1: while (a_6713 < w_6710) {
            b_6714 = 0;
            'l2: while (b_6714 < h_6711) {
                self.f_p3_960_0((x_6708 + (a_6713 as f64)), (y_6709 + b_6714), i_6712);
                b_6714 = b_6714 + 1;
            }
            a_6713 = a_6713 + 1;
        }
    }

    fn f_hsh_938_0(&self, n_6597: i64) -> f64 {
        let mut n_2_10237: f64 = f64::NAN;
        n_2_10237 = (m::sin((((n_6597 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10237 - (i64f(m::floor(n_2_10237)) as f64));
    }

    fn f_n1_948_0(&self, x_6668: f64, s_6669: i64) -> f64 {
        let mut i_6670: i64 = 0;
        let mut f_6671: f64 = f64::NAN;
        let mut f_2_10265: f64 = f64::NAN;
        i_6670 = i64f(m::floor(x_6668));
        f_6671 = (x_6668 - (i_6670 as f64));
        f_2_10265 = ((f_6671 * f_6671) * (3.0 - (2.0 * f_6671)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((i_6670 + (s_6669 * 131))), self.f_hsh_938_0(((i_6670 + 1) + (s_6669 * 131))), f_2_10265);
    }

    fn f_under_974(&self) {
        let mut x_6796: i64 = 0;
        let mut y_6797: i64 = 0;
        let mut s_6798: i64 = 0;
        let mut r_6799: i64 = 0;
        let mut v_6800: f64 = f64::NAN;
        let mut c_6801: f64 = f64::NAN;
        let mut a_6802: f64 = f64::NAN;
        let mut d_6803: i64 = 0;
        let mut via_6804: bool = false;
        let mut x_2_10317: f64 = f64::NAN;
        let mut s_3_10319: i64 = 0;
        let mut v_2_10321: f64 = f64::NAN;
        let mut v_4_10323: i64 = 0;
        let mut v_5_10324: i64 = 0;
        let mut v_6_10325: i64 = 0;
        let mut y_3_10328: i64 = 0;
        let mut y_4_10329: i64 = 0;
        let mut d_3_10331: i64 = 0;
        let mut a_3_10334: i64 = 0;
        let mut a_4_10335: i64 = 0;
        x_6796 = 0;;
        'l1: while (x_6796 < 2880) {
            s_6798 = (2880 - x_6796);;
            via_6804 = ((s_6798 > 2010) && (s_6798 < 2250));;
            v_6800 = self.f_wrap_950_0(x_6796, 64);;
            r_6799 = (76 + 6);;
            'l2: while (r_6799 < 118) {
                y_6797 = ((r_6799 - 76) + self.g_GI_6387.r().geti(x_6796));;
                d_6803 = (r_6799 - 76);;
                c_6801 = self.f_m_957_0(&(if (self.f_wrap_950_0(y_6797, 5) == 0.0) { Arr::of(vec![227.0, 193.0, 179.0]) } else { (if (self.f_wrap_950_0((x_6796 + (if tr(self.f_wrap_950_0(i64f(m::floor(((y_6797 as f64) / 5.0))), 2)) { 6 } else { 0 })), 12) == 0.0) { Arr::of(vec![229.0, 196.0, 182.0]) } else { Arr::of(vec![236.0, 204.0, 188.0]) }) }), f64::NAN, f64::NAN);;
                if via_6804 {
                    a_6802 = self.f_wrap_950_0(x_6796, 44);;
                    c_6801 = self.f_m_957_0(&(if (a_6802 < 3.0) { Arr::of(vec![252.0, 228.0, 208.0]) } else { (if ((a_6802 > 38.0) || (a_6802 < 7.0)) { Arr::of(vec![236.0, 204.0, 188.0]) } else { (if (self.f_wrap_950_0(y_6797, 5) == 0.0) { Arr::of(vec![231.0, 198.0, 184.0]) } else { Arr::of(vec![240.0, 208.0, 192.0]) }) }) }), f64::NAN, f64::NAN);;
                    if (((((a_6802 > 7.0) && (a_6802 < 38.0)) && (d_6803 > 14)) && ((((s_6798 as f64) + a_6802) - 44.0) > 2010.0)) && (((s_6798 as f64) + a_6802) < 2250.0)) {
                        v_2_10321 = ((a_6802 - 22.5) / 15.0);;
                        if ((d_6803 as f64) > (14.0 + (11.0 * (1.0 - m::sqrt(m::max(0.0, (1.0 - (v_2_10321 * v_2_10321)))))))) {
                            c_6801 = 0.0;;
                        } else {
                            if ((d_6803 as f64) > (12.0 + (11.0 * (1.0 - m::sqrt(m::max(0.0, (1.0 - (v_2_10321 * v_2_10321)))))))) {
                                c_6801 = self.f_m_957_0(&Arr::of(vec![212.0, 168.0, 164.0]), f64::NAN, f64::NAN);;
                            }
                        }
                    }
                    if (d_6803 == 12) {
                        c_6801 = self.f_m_957_0(&Arr::of(vec![255.0, 240.0, 220.0]), 2.0, 0.0);;
                    }
                }
                self.g_S3_6402.r().set(((x_6796 * 118) + r_6799), c_6801);;
                r_6799 = r_6799 + 1;
            }
            x_6796 = x_6796 + 1;
        }
        s_3_10319 = 0;;
        'l3: while (s_3_10319 < 2880) {
            'c3: {
                x_2_10317 = self.f_X_955_0(s_3_10319);;
                d_3_10331 = self.g_GI_6387.r().getif(self.f_wrap_950_1((x_2_10317 + 32.0), 2880));;
                if ((s_3_10319 > 1920) && (s_3_10319 < 2300)) {
                    break 'c3;
                }
                y_3_10328 = ((self.g_GI_6387.r().getif(self.f_wrap_950_1((x_2_10317 + 25.0), 2880))).max(self.g_GI_6387.r().getif(self.f_wrap_950_1((x_2_10317 + 41.0), 2880))) + 13);;
                a_3_10334 = (-8);;
                'l4: while (a_3_10334 < 9) {
                    v_4_10323 = i64f(m::round((8.0 - m::sqrt((0.max((72 - (a_3_10334 * a_3_10334))) as f64)))));;
                    self.f_b3_961_0(((x_2_10317 + 32.0) + (a_3_10334 as f64)), (y_3_10328 + v_4_10323), 1, 34, self.f_m_957_0(&Arr::of(vec![251.0, 224.0, 204.0]), f64::NAN, f64::NAN));
                    if (a_3_10334.abs() < 7) {
                        v_5_10324 = i64f(m::round((7.0 - m::sqrt((0.max((49 - (a_3_10334 * a_3_10334))) as f64)))));;
                        self.f_b3_961_0(((x_2_10317 + 32.0) + (a_3_10334 as f64)), ((y_3_10328 + 2) + v_5_10324), 1, 30, (if ((a_3_10334 == 0) || (a_3_10334.abs() == 6)) { self.f_m_957_0(&Arr::of(vec![76.0, 140.0, 148.0]), f64::NAN, f64::NAN) } else { self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, (((s_3_10319 as f64) / 64.0) % 5.0)) }));
                        self.f_b3_961_0(((x_2_10317 + 32.0) + (a_3_10334 as f64)), (y_3_10328 + 12), 1, 24, self.f_m_957_0(&(if (self.f_wrap_950_0(a_3_10334, 3) == 0.0) { Arr::of(vec![76.0, 140.0, 148.0]) } else { Arr::of(vec![92.0, 160.0, 164.0]) }), f64::NAN, f64::NAN));
                    }
                    a_3_10334 = a_3_10334 + 1;
                }
                if ((s_3_10319 < 1950) || (s_3_10319 > 2340)) {
                    a_4_10335 = 0;;
                    'l5: while (a_4_10335 < 26) {
                        v_6_10325 = i64f(m::round(((3.0 + (8.0 * self.f_n1_948_0(((a_4_10335 as f64) / 3.1), s_3_10319))) * m::min(m::min(1.0, ((a_4_10335 as f64) / 4.0)), (((26 - a_4_10335) as f64) / 5.0)))));;
                        self.f_b3_961_0(((x_2_10317 + 50.0) + (a_4_10335 as f64)), (self.g_GI_6387.r().getif(self.f_wrap_950_1(((x_2_10317 + 50.0) + (a_4_10335 as f64)), 2880)) + 7), 1, v_6_10325, self.f_m_957_0(&(if ((a_4_10335 % 5) < 2) { Arr::of(vec![80.0, 164.0, 124.0]) } else { Arr::of(vec![98.0, 184.0, 140.0]) }), 6.0, f64::NAN));
                        if (self.f_hsh_938_0((a_4_10335 + s_3_10319)) > 0.8) {
                            self.f_p3_960_0(((x_2_10317 + 50.0) + (a_4_10335 as f64)), ((self.g_GI_6387.r().getif(self.f_wrap_950_1(((x_2_10317 + 50.0) + (a_4_10335 as f64)), 2880)) + 6) + v_6_10325), self.f_m_957_0(&Arr::of(vec![244.0, 132.0, 180.0]), 7.0, f64::NAN));
                        }
                        a_4_10335 = a_4_10335 + 1;
                    }
                }
                y_4_10329 = (self.g_GI_6387.r().getif(self.f_wrap_950_1((x_2_10317 + 14.0), 2880)) + 12);;
                self.f_b3_961_0((x_2_10317 + 12.0), y_4_10329, 5, 3, self.f_m_957_0(&Arr::of(vec![196.0, 156.0, 160.0]), f64::NAN, f64::NAN));
                self.f_b3_961_0((x_2_10317 + 13.0), (y_4_10329 + 1), 3, 1, self.f_m_957_0(&Arr::of(vec![124.0, 108.0, 136.0]), f64::NAN, f64::NAN));
                let _ = self.g_DRN_6406.clone().push([self.f_wrap_950_1((x_2_10317 + 14.0), 2880), 0.0]);
            }
            s_3_10319 = (s_3_10319 + 64);;
        }
    }

    fn f_hsh_938_1(&self, n_6597: f64) -> f64 {
        let mut n_2_10237: f64 = f64::NAN;
        n_2_10237 = (m::sin(((n_6597 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10237 - (i64f(m::floor(n_2_10237)) as f64));
    }

    fn f_lvl_962(&self, x_6715: f64, w_6716: f64) -> i64 {
        let mut a_6717: i64 = 0;
        let mut b_6718: i64 = 0;
        b_6718 = 1000000000;
        a_6717 = 0;;
        'l1: while ((a_6717 as f64) < w_6716) {
            b_6718 = b_6718.min(self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6715 + (a_6717 as f64)), 2880)));;
            a_6717 = a_6717 + 1;
        }
        return (b_6718 - 10);
    }

    fn f_mix_939(&self, a_6598: &Arr<f64>, b_6599: &Arr<f64>, t_6600: f64) -> Arr<f64> {
        let mut a_6598 = a_6598.clone();
        let mut b_6599 = b_6599.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6598.get(0) + ((b_6599.get(0) - a_6598.get(0)) * t_6600)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6598.get(1) + ((b_6599.get(1) - a_6598.get(1)) * t_6600)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6598.get(2) + ((b_6599.get(2) - a_6598.get(2)) * t_6600)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_mx_959(&self, a_6701: &Arr<f64>, b_6702: &Arr<f64>, f_6703: f64) -> Arr<f64> {
        return self.f_mix_939(&a_6701, &b_6702, f_6703);
    }

    fn f_sc_958(&self, col_6699: &Arr<f64>, f_6700: f64) -> Arr<f64> {
        let mut col_6699 = col_6699.clone();
        return Arr::<f64>::of(vec![(i64f(m::round(self.f_clamp_936_1((col_6699.get(0) * f_6700), 0, 255))) as f64), (i64f(m::round(self.f_clamp_936_1((col_6699.get(1) * f_6700), 0, 255))) as f64), (i64f(m::round(self.f_clamp_936_1((col_6699.get(2) * f_6700), 0, 255))) as f64)]);
    }

    fn f_p3_960_1(&self, x_6704: f64, y_6705: f64, i_6706: f64) {
        let mut r_6707: f64 = f64::NAN;
        let mut x_2_10274: f64 = f64::NAN;
        x_2_10274 = self.f_wrap_950_1(x_6704, 2880);;
        r_6707 = ((y_6705 - (self.g_GI_6387.r().getif(x_2_10274) as f64)) + 76.0);
        if ((r_6707 >= 0.0) && (r_6707 < 118.0)) {
            self.g_S3_6402.r().setf(((x_2_10274 * 118.0) + r_6707), i_6706);;
        }
    }

    fn f_foot_963(&self, x_6719: f64, y_6720: i64, w_6721: f64, col_6722: &Arr<f64>) {
        let mut a_6723: i64 = 0;
        let mut b_6724: i64 = 0;
        let mut e_6725: i64 = 0;
        let mut c_6726: f64 = f64::NAN;
        let mut d_6727: f64 = f64::NAN;
        c_6726 = self.f_m_957_0(&col_6722, f64::NAN, f64::NAN);
        d_6727 = self.f_m_957_0(&self.f_sc_958(&col_6722, 0.9), f64::NAN, f64::NAN);
        a_6723 = 0;;
        'l1: while ((a_6723 as f64) < w_6721) {
            e_6725 = (self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6719 + (a_6723 as f64)), 2880)) - 8);;
            b_6724 = y_6720;;
            'l2: while (b_6724 < e_6725) {
                self.f_p3_960_0((x_6719 + (a_6723 as f64)), b_6724, (if (self.f_wrap_950_0((b_6724 - y_6720), 4) == 3.0) { d_6727 } else { c_6726 }));
                b_6724 = b_6724 + 1;
            }
            a_6723 = a_6723 + 1;
        }
    }

    fn f_b3_961_1(&self, x_6708: f64, y_6709: f64, w_6710: f64, h_6711: i64, i_6712: f64) {
        let mut a_6713: i64 = 0;
        let mut b_6714: i64 = 0;
        a_6713 = 0;
        'l1: while ((a_6713 as f64) < w_6710) {
            b_6714 = 0;
            'l2: while (b_6714 < h_6711) {
                self.f_p3_960_1((x_6708 + (a_6713 as f64)), (y_6709 + (b_6714 as f64)), i_6712);
                b_6714 = b_6714 + 1;
            }
            a_6713 = a_6713 + 1;
        }
    }

    fn f_b3_961_2(&self, x_6708: f64, y_6709: f64, w_6710: i64, h_6711: i64, i_6712: f64) {
        let mut a_6713: i64 = 0;
        let mut b_6714: i64 = 0;
        a_6713 = 0;
        'l1: while (a_6713 < w_6710) {
            b_6714 = 0;
            'l2: while (b_6714 < h_6711) {
                self.f_p3_960_1((x_6708 + (a_6713 as f64)), (y_6709 + (b_6714 as f64)), i_6712);
                b_6714 = b_6714 + 1;
            }
            a_6713 = a_6713 + 1;
        }
    }

    fn f_win_964_0(&self, x_6728: f64, y_6729: f64, w_6730: i64, h_6731: i64, fr_6732: &Arr<f64>, g_6733: f64) {
        self.f_b3_961_2((x_6728 - 1.0), (y_6729 - 1.0), (w_6730 + 2), (h_6731 + 2), self.f_m_957_0(&fr_6732, f64::NAN, f64::NAN));
        self.f_b3_961_2(x_6728, y_6729, w_6730, h_6731, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, g_6733));
        self.f_b3_961_2((x_6728 - 1.0), (y_6729 + (h_6731 as f64)), (w_6730 + 2), 1, self.f_m_957_0(&self.f_sc_958(&fr_6732, 0.86), 2.0, 0.0));
    }

    fn f_box_965(&self, x_6734: f64, y_6735: f64, w_6736: i64, s_6737: f64) {
        let mut a_6738: i64 = 0;
        let mut a_2_10278: i64 = 0;
        a_6738 = 0;;
        'l1: while (a_6738 < w_6736) {
            self.f_p3_960_1((x_6734 + (a_6738 as f64)), (y_6735 + 1.0), self.f_m_957_0(&Arr::of(vec![60.0, 100.0, 112.0]), f64::NAN, f64::NAN));
            self.f_p3_960_1((x_6734 + (a_6738 as f64)), y_6735, (if ((a_6738 % 3) == 1) { self.f_m_957_0(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![252.0, 92.0, 112.0]), Arr::of(vec![255.0, 152.0, 72.0]), Arr::of(vec![252.0, 108.0, 156.0]), Arr::of(vec![244.0, 124.0, 192.0])])).getf((s_6737 % 4.0)), 7.0, f64::NAN) } else { self.f_m_957_0(&(if ((i32i(a_6738) & i32i(1)) != 0) { Arr::of(vec![72.0, 160.0, 112.0]) } else { Arr::of(vec![88.0, 180.0, 120.0]) }), 6.0, f64::NAN) }));
            a_6738 = a_6738 + 1;
        }
        a_2_10278 = 0;;
        'l2: while (a_2_10278 < w_6736) {
            self.f_p3_960_1((x_6734 + (a_2_10278 as f64)), (y_6735 + 2.0), self.f_m_957_0(&Arr::of(vec![60.0, 100.0, 112.0]), f64::NAN, f64::NAN));
            a_2_10278 = (a_2_10278 + 2);;
        }
    }

    fn f_b3_961_3(&self, x_6708: f64, y_6709: i64, w_6710: f64, h_6711: i64, i_6712: f64) {
        let mut a_6713: i64 = 0;
        let mut b_6714: i64 = 0;
        a_6713 = 0;
        'l1: while ((a_6713 as f64) < w_6710) {
            b_6714 = 0;
            'l2: while (b_6714 < h_6711) {
                self.f_p3_960_0((x_6708 + (a_6713 as f64)), (y_6709 + b_6714), i_6712);
                b_6714 = b_6714 + 1;
            }
            a_6713 = a_6713 + 1;
        }
    }

    fn f_win_964_1(&self, x_6728: f64, y_6729: i64, w_6730: f64, h_6731: i64, fr_6732: &Arr<f64>, g_6733: f64) {
        self.f_b3_961_3((x_6728 - 1.0), (y_6729 - 1), (w_6730 + 2.0), (h_6731 + 2), self.f_m_957_0(&fr_6732, f64::NAN, f64::NAN));
        self.f_b3_961_3(x_6728, y_6729, w_6730, h_6731, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, g_6733));
        self.f_b3_961_3((x_6728 - 1.0), (y_6729 + h_6731), (w_6730 + 2.0), 1, self.f_m_957_0(&self.f_sc_958(&fr_6732, 0.86), 2.0, 0.0));
    }

    fn f_win_964_2(&self, x_6728: f64, y_6729: i64, w_6730: i64, h_6731: i64, fr_6732: &Arr<f64>, g_6733: f64) {
        self.f_b3_961_0((x_6728 - 1.0), (y_6729 - 1), (w_6730 + 2), (h_6731 + 2), self.f_m_957_0(&fr_6732, f64::NAN, f64::NAN));
        self.f_b3_961_0(x_6728, y_6729, w_6730, h_6731, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, g_6733));
        self.f_b3_961_0((x_6728 - 1.0), (y_6729 + h_6731), (w_6730 + 2), 1, self.f_m_957_0(&self.f_sc_958(&fr_6732, 0.86), 2.0, 0.0));
    }

    fn f_house_966(&self, x_6740: f64, w_6741: f64, fl_6742: f64, s_6743: f64) {
        let mut q_6744: f64 = f64::NAN;
        let mut col_6745: Arr<f64> = <Arr<f64>>::u();
        let mut til_6746: f64 = f64::NAN;
        let mut fr_6747: Arr<f64> = <Arr<f64>>::u();
        let mut FH_6748: i64 = 0;
        let mut y1_6749: i64 = 0;
        let mut y0_6750: f64 = f64::NAN;
        let mut a_6751: i64 = 0;
        let mut b_6752: f64 = f64::NAN;
        let mut i_6753: f64 = f64::NAN;
        let mut n_6754: i64 = 0;
        let mut g_6755: f64 = f64::NAN;
        let mut c1_6756: f64 = f64::NAN;
        let mut c2_6757: f64 = f64::NAN;
        let mut sh_6758: f64 = f64::NAN;
        let mut ed_6759: f64 = f64::NAN;
        let mut t0_6760: f64 = f64::NAN;
        let mut a_2_10279: i64 = 0;
        let mut a_3_10280: i64 = 0;
        let mut a_4_10281: f64 = f64::NAN;
        let mut a_5_10282: i64 = 0;
        let mut a_6_10283: i64 = 0;
        let mut a_7_10284: f64 = f64::NAN;
        let mut b_3_10286: i64 = 0;
        let mut b_4_10287: f64 = f64::NAN;
        let mut b_5_10288: i64 = 0;
        let mut i_3_10290: i64 = 0;
        let mut i_4_10291: i64 = 0;
        let mut t0_2_10292: f64 = f64::NAN;
        let mut t0_3_10293: f64 = f64::NAN;
        let mut t0_4_10294: f64 = f64::NAN;
        let mut n_3_10296: i64 = 0;
        q_6744 = self.f_hsh_938_1((s_6743 * 7.7));
        col_6745 = self.g_FAC_6408.getf((s_6743 % 10.0));
        til_6746 = (Arr::<f64>::of(vec![0.0, 1.0, 2.0, 0.0, 1.0, 2.0, 3.0, 0.0, 3.0, 1.0])).getf((s_6743 % 10.0));
        fr_6747 = (if (((s_6743 % 10.0) == 3.0) || ((s_6743 % 10.0) == 9.0)) { Arr::of(vec![156.0, 196.0, 220.0]) } else { Arr::of(vec![255.0, 248.0, 236.0]) });
        FH_6748 = 12;
        y1_6749 = self.f_lvl_962(x_6740, w_6741);
        y0_6750 = (((y1_6749 as f64) - (fl_6742 * (FH_6748 as f64))) - 3.0);
        c1_6756 = self.f_m_957_0(&col_6745, ((if tr(til_6746) { 3 } else { 0 }) as f64), f64::NAN);
        c2_6757 = self.f_m_957_0(&(if (til_6746 == 1.0) { self.f_mx_959(&col_6745, &Arr::of(vec![255.0, 255.0, 255.0]), 0.26) } else { (if (til_6746 == 2.0) { self.f_mx_959(&col_6745, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4) } else { self.f_sc_958(&col_6745, 0.93) }) }), ((if tr(til_6746) { 3 } else { 0 }) as f64), f64::NAN);
        sh_6758 = self.f_m_957_0(&self.f_sc_958(&col_6745, 0.84), ((if tr(til_6746) { 3 } else { 0 }) as f64), f64::NAN);
        ed_6759 = self.f_m_957_0(&col_6745, 4.0, f64::NAN);
        a_6751 = 0;;
        'l1: while ((a_6751 as f64) < w_6741) {
            b_6752 = y0_6750;;
            'l2: while (b_6752 < (y1_6749 as f64)) {
                i_6753 = c1_6756;;
                if ((til_6746 == 1.0) && ((((i32i(a_6751) >> (1 & 31)) + (i32f((b_6752 - y0_6750)) >> (1 & 31))) % 2) != 0)) {
                    i_6753 = c2_6757;;
                }
                if (((til_6746 == 2.0) && ((a_6751 % 4) == 1)) && (((b_6752 - y0_6750) % 4.0) == 1.0)) {
                    i_6753 = c2_6757;;
                }
                if ((til_6746 == 3.0) && (((b_6752 - y0_6750) % 3.0) == 2.0)) {
                    i_6753 = c2_6757;;
                }
                if ((a_6751 as f64) >= (w_6741 - 2.0)) {
                    i_6753 = sh_6758;;
                }
                if (a_6751 < 2) {
                    i_6753 = ed_6759;;
                }
                if ((b_6752 < (y0_6750 + 2.0)) && (a_6751 >= 2)) {
                    i_6753 = sh_6758;;
                }
                self.f_p3_960_1((x_6740 + (a_6751 as f64)), b_6752, i_6753);
                b_6752 = b_6752 + 1.0;
            }
            a_6751 = a_6751 + 1;
        }
        self.f_foot_963(x_6740, y1_6749, w_6741, &Arr::of(vec![216.0, 200.0, 188.0]));
        t0_6760 = (s_6743 % 3.0);;
        if (t0_6760 < 2.0) {
            n_6754 = (if tr(t0_6760) { 7 } else { 5 });;
            b_3_10286 = 0;;
            'l3: while (b_3_10286 < n_6754) {
                a_2_10279 = ((-1) + (i32f(((b_3_10286 as f64) * (if tr(t0_6760) { 1.7 } else { 1.0 }))) | i32i(0)));;
                'l4: while ((a_2_10279 as f64) < ((w_6741 + 1.0) - ((i32f(((b_3_10286 as f64) * (if tr(t0_6760) { 1.7 } else { 1.0 }))) | i32i(0)) as f64))) {
                    self.f_p3_960_1((x_6740 + (a_2_10279 as f64)), ((y0_6750 - 1.0) - (b_3_10286 as f64)), (if (b_3_10286 == (n_6754 - 1)) { self.f_m_957_0(&Arr::of(vec![248.0, 160.0, 120.0]), f64::NAN, f64::NAN) } else { self.f_m_957_0(&(if (((a_2_10279 + b_3_10286) % 4) == 0) { Arr::of(vec![216.0, 96.0, 76.0]) } else { Arr::of(vec![236.0, 120.0, 88.0]) }), f64::NAN, f64::NAN) }));
                    a_2_10279 = a_2_10279 + 1;
                }
                b_3_10286 = b_3_10286 + 1;
            }
        } else {
            self.f_b3_961_1((x_6740 - 1.0), (y0_6750 - 3.0), (w_6741 + 2.0), 2, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN, f64::NAN));
            self.f_b3_961_1(x_6740, (y0_6750 - 5.0), w_6741, 2, self.f_m_957_0(&self.f_sc_958(&col_6745, 0.95), f64::NAN, f64::NAN));
            a_3_10280 = 1;;
            'l5: while ((a_3_10280 as f64) < (w_6741 - 1.0)) {
                self.f_b3_961_2((x_6740 + (a_3_10280 as f64)), (y0_6750 - 7.0), 2, 2, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN, f64::NAN));
                a_3_10280 = (a_3_10280 + 5);;
            }
        }
        self.f_b3_961_1((x_6740 - 1.0), y0_6750, (w_6741 + 2.0), 1, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN, f64::NAN));
        if (q_6744 > 0.35) {
            a_4_10281 = ((x_6740 + 3.0) + (i64f(m::floor((q_6744 * (w_6741 - 9.0)))) as f64));;
            self.f_b3_961_2(a_4_10281, (y0_6750 - 12.0), 3, 8, self.f_m_957_0(&Arr::of(vec![232.0, 208.0, 192.0]), f64::NAN, f64::NAN));
            self.f_b3_961_2((a_4_10281 - 1.0), (y0_6750 - 13.0), 5, 1, self.f_m_957_0(&Arr::of(vec![200.0, 112.0, 96.0]), f64::NAN, f64::NAN));
            let _ = self.g_STK_6404.push([(a_4_10281 + 1.0), (y0_6750 - 14.0), s_6743]);
        }
        n_3_10296 = i64f(m::floor(((w_6741 - 3.0) / 9.0)));;
        g_6755 = ((w_6741 - ((n_3_10296 * 4) as f64)) / ((n_3_10296 + 1) as f64));;
        i_3_10290 = 0;;
        'l6: while ((i_3_10290 as f64) < fl_6742) {
            a_5_10282 = 0;;
            'l7: while (a_5_10282 < n_3_10296) {
                'c7: {
                    b_4_10287 = ((y0_6750 + 4.0) + ((i_3_10290 * FH_6748) as f64));;
                    t0_2_10292 = (x_6740 + (i64f(m::round((g_6755 + ((a_5_10282 as f64) * (4.0 + g_6755))))) as f64));;
                    if ((i_3_10290 as f64) == (fl_6742 - 1.0)) {
                        break 'c7;
                    }
                    self.f_win_964_0(t0_2_10292, b_4_10287, 4, 6, &fr_6747, (i64f(m::floor((self.f_hsh_938_1((((s_6743 * 3.0) + ((i_3_10290 * 5) as f64)) + ((a_5_10282 as f64) * 1.7))) * 6.0))) as f64));
                    if ((s_6743 % 4.0) == 1.0) {
                        self.f_b3_961_2((t0_2_10292 - 2.0), b_4_10287, 1, 6, self.f_m_957_0(&Arr::of(vec![72.0, 144.0, 124.0]), f64::NAN, f64::NAN));
                        self.f_b3_961_2((t0_2_10292 + 5.0), b_4_10287, 1, 6, self.f_m_957_0(&Arr::of(vec![72.0, 144.0, 124.0]), f64::NAN, f64::NAN));
                    }
                    if ((((s_6743 + (i_3_10290 as f64)) % 2.0) == 0.0) && (self.f_hsh_938_1((s_6743 + ((a_5_10282 as f64) * 2.3))) > 0.25)) {
                        self.f_box_965((t0_2_10292 - 2.0), (b_4_10287 + 5.0), 8, (s_6743 + (a_5_10282 as f64)));
                    }
                }
                a_5_10282 = a_5_10282 + 1;
            }
            i_3_10290 = i_3_10290 + 1;
        }
        b_5_10288 = (y1_6749 - 11);;
        t0_3_10293 = (if tr((s_6743 % 2.0)) { ((x_6740 + w_6741) - 9.0) } else { (x_6740 + 4.0) });;
        self.f_b3_961_0((t0_3_10293 - 1.0), (b_5_10288 + 1), 7, 10, self.f_m_957_0(&fr_6747, f64::NAN, f64::NAN));
        self.f_b3_961_0(t0_3_10293, (b_5_10288 + 2), 5, 9, self.f_m_957_0(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![72.0, 144.0, 124.0]), Arr::of(vec![76.0, 120.0, 184.0]), Arr::of(vec![200.0, 80.0, 88.0]), Arr::of(vec![88.0, 160.0, 160.0])])).getf((s_6743 % 4.0)), f64::NAN, f64::NAN));
        self.f_b3_961_0((t0_3_10293 + 1.0), (b_5_10288 + 3), 3, 2, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, 2.0));
        a_6_10283 = 0;;
        'l8: while (a_6_10283 < 3) {
            self.f_b3_961_0(((t0_3_10293 - 1.0) - (a_6_10283 as f64)), (y1_6749 + (a_6_10283 * 2)), (7 + (2 * a_6_10283)), 2, self.f_m_957_0(&(if ((i32i(a_6_10283) & i32i(1)) != 0) { Arr::of(vec![232.0, 220.0, 204.0]) } else { Arr::of(vec![252.0, 244.0, 228.0]) }), 5.0, (a_6_10283 as f64)));
            a_6_10283 = a_6_10283 + 1;
        }
        t0_4_10294 = (if tr((s_6743 % 2.0)) { (x_6740 + 4.0) } else { (x_6740 + 13.0) });;
        a_7_10284 = (w_6741 - 18.0);;
        if ((a_7_10284 > 9.0) && ((s_6743 % 3.0) != 1.0)) {
            self.f_win_964_1(t0_4_10294, (b_5_10288 + 4), a_7_10284, 5, &fr_6747, 0.0);
            i_4_10291 = (-2);;
            'l9: while ((i_4_10291 as f64) < (a_7_10284 + 2.0)) {
                self.f_p3_960_0((t0_4_10294 + (i_4_10291 as f64)), (b_5_10288 + 2), self.f_m_957_0(&(if ((i32i(i_4_10291) & i32i(3)) < 2) { Arr::of(vec![255.0, 248.0, 236.0]) } else { (Arr::<Arr<f64>>::of(vec![Arr::of(vec![232.0, 88.0, 108.0]), Arr::of(vec![60.0, 152.0, 168.0]), Arr::of(vec![240.0, 160.0, 64.0])])).getf((s_6743 % 3.0)) }), f64::NAN, f64::NAN));
                self.f_p3_960_0((t0_4_10294 + (i_4_10291 as f64)), (b_5_10288 + 3), self.f_m_957_0(&(if ((i32i(i_4_10291) & i32i(3)) < 2) { Arr::of(vec![240.0, 228.0, 216.0]) } else { (Arr::<Arr<f64>>::of(vec![Arr::of(vec![208.0, 76.0, 96.0]), Arr::of(vec![52.0, 136.0, 152.0]), Arr::of(vec![220.0, 144.0, 56.0])])).getf((s_6743 % 3.0)) }), f64::NAN, f64::NAN));
                i_4_10291 = i_4_10291 + 1;
            }
        } else {
            if (a_7_10284 > 4.0) {
                self.f_win_964_2((t0_4_10294 + ((i32f((a_7_10284 - 4.0)) >> (1 & 31)) as f64)), (b_5_10288 + 3), 4, 5, &fr_6747, 1.0);
            }
        }
    }

    fn f_n1_948_1(&self, x_6668: f64, s_6669: f64) -> f64 {
        let mut i_6670: i64 = 0;
        let mut f_6671: f64 = f64::NAN;
        let mut f_2_10265: f64 = f64::NAN;
        i_6670 = i64f(m::floor(x_6668));
        f_6671 = (x_6668 - (i_6670 as f64));
        f_2_10265 = ((f_6671 * f_6671) * (3.0 - (2.0 * f_6671)));;
        return self.f_lerp_937_0(self.f_hsh_938_1(((i_6670 as f64) + (s_6669 * 131.0))), self.f_hsh_938_1((((i_6670 + 1) as f64) + (s_6669 * 131.0))), f_2_10265);
    }

    fn f_stairs_968(&self, x_6769: f64, w_6770: f64) {
        let mut y1_6771: i64 = 0;
        let mut k_6772: i64 = 0;
        let mut j_6773: i64 = 0;
        let mut xa_6774: f64 = f64::NAN;
        let mut ww_6775: f64 = f64::NAN;
        let mut k_2_10300: i64 = 0;
        let mut j_3_10302: i64 = 0;
        y1_6771 = (self.f_lvl_962(x_6769, w_6770) + 4);
        self.f_foot_963(x_6769, (y1_6771 - 2), w_6770, &Arr::of(vec![216.0, 200.0, 188.0]));
        k_6772 = 0;;
        'l1: while (k_6772 < 17) {
            j_6773 = i64f(m::round(((k_6772 as f64) * 0.22)));;
            xa_6774 = ((x_6769 + 2.0) + (j_6773 as f64));;
            ww_6775 = ((w_6770 - 4.0) - ((2 * j_6773) as f64));;
            self.f_b3_961_3(xa_6774, (y1_6771 - (k_6772 * 2)), ww_6775, 1, self.f_m_957_0(&Arr::of(vec![252.0, 244.0, 228.0]), 5.0, ((k_6772 % 4) as f64)));
            self.f_b3_961_3(xa_6774, ((y1_6771 - (k_6772 * 2)) + 1), ww_6775, 1, self.f_m_957_0(&Arr::of(vec![208.0, 196.0, 196.0]), 5.0, (((k_6772 % 4) + 4) as f64)));
            self.f_b3_961_0((xa_6774 - 2.0), ((y1_6771 - (k_6772 * 2)) - 4), 2, 6, self.f_m_957_0(&Arr::of(vec![240.0, 200.0, 176.0]), f64::NAN, f64::NAN));
            self.f_b3_961_0((xa_6774 + ww_6775), ((y1_6771 - (k_6772 * 2)) - 4), 2, 6, self.f_m_957_0(&Arr::of(vec![216.0, 176.0, 168.0]), f64::NAN, f64::NAN));
            self.f_p3_960_0((xa_6774 - 2.0), ((y1_6771 - (k_6772 * 2)) - 5), self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), 2.0, 0.0));
            self.f_p3_960_0(((xa_6774 + ww_6775) + 1.0), ((y1_6771 - (k_6772 * 2)) - 5), self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), 2.0, 0.0));
            k_6772 = k_6772 + 1;
        }
        k_2_10300 = 0;;
        'l2: while ((k_2_10300 as f64) < (w_6770 + 2.0)) {
            j_3_10302 = i64f(m::round((3.5 + (3.0 * self.f_n1_948_1(((k_2_10300 as f64) / 2.3), x_6769)))));;
            self.f_b3_961_0(((x_6769 - 1.0) + (k_2_10300 as f64)), ((y1_6771 - 39) - j_3_10302), 1, (j_3_10302 + (if ((k_2_10300 > 3) && ((k_2_10300 as f64) < (w_6770 - 4.0))) { 0 } else { 6 })), self.f_m_957_0(&(if ((k_2_10300 % 5) < 2) { Arr::of(vec![72.0, 160.0, 120.0]) } else { Arr::of(vec![92.0, 184.0, 136.0]) }), 6.0, f64::NAN));
            k_2_10300 = k_2_10300 + 1;
        }
    }

    fn f_wallrow_967(&self, x_6761: f64, w_6762: f64, hh_6763: f64, col_6764: &Arr<f64>, cap_6765: &Arr<f64>) {
        let mut a_6766: i64 = 0;
        let mut b_6767: f64 = f64::NAN;
        let mut y_6768: i64 = 0;
        let mut y_2_10297: f64 = f64::NAN;
        a_6766 = 0;;
        'l1: while ((a_6766 as f64) < w_6762) {
            y_6768 = (self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6761 + (a_6766 as f64)), 2880)) - 9);;
            y_2_10297 = (((i64f(m::round((((self.g_GI_6387.r().getif(self.f_wrap_950_1(((x_6761 + ((i64f(m::floor(((a_6766 as f64) / 12.0))) * 12) as f64)) + 11.0), 2880)) + self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6761 + ((i64f(m::floor(((a_6766 as f64) / 12.0))) * 12) as f64)), 2880))) as f64) / 2.0))) - 9) as f64) - hh_6763);;
            b_6767 = y_2_10297;;
            'l2: while (b_6767 < ((self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6761 + (a_6766 as f64)), 2880)) - 8) as f64)) {
                self.f_p3_960_1((x_6761 + (a_6766 as f64)), b_6767, (if (b_6767 < (y_2_10297 + 2.0)) { self.f_m_957_0(&{ let t0 = cap_6765.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 244.0, 228.0]) } }, 2.0, (b_6767 - y_2_10297)) } else { self.f_m_957_0(&(if (self.f_wrap_950_1(b_6767, 4) == 0.0) { self.f_sc_958(&col_6764, 0.92) } else { col_6764.clone() }), f64::NAN, f64::NAN) }));
                b_6767 = b_6767 + 1.0;
            }
            a_6766 = a_6766 + 1;
        }
    }

    fn f_rail_969(&self, x_6776: f64, w_6777: f64) {
        let mut a_6778: i64 = 0;
        let mut y_6779: i64 = 0;
        a_6778 = 0;;
        'l1: while ((a_6778 as f64) < w_6777) {
            y_6779 = (self.g_GI_6387.r().getif(self.f_wrap_950_1((x_6776 + (a_6778 as f64)), 2880)) - 9);;
            self.f_p3_960_0((x_6776 + (a_6778 as f64)), (y_6779 - 7), self.f_m_957_0(&Arr::of(vec![255.0, 248.0, 236.0]), 2.0, 0.0));
            self.f_p3_960_0((x_6776 + (a_6778 as f64)), (y_6779 - 6), self.f_m_957_0(&Arr::of(vec![232.0, 216.0, 208.0]), 2.0, 1.0));
            if (self.f_wrap_950_1((x_6776 + (a_6778 as f64)), 16) < 3.0) {
                self.f_b3_961_0((x_6776 + (a_6778 as f64)), (y_6779 - 8), 1, 9, self.f_m_957_0(&Arr::of(vec![252.0, 240.0, 224.0]), f64::NAN, f64::NAN));
            } else {
                if (self.f_wrap_950_1((x_6776 + (a_6778 as f64)), 3) == 0.0) {
                    self.f_b3_961_0((x_6776 + (a_6778 as f64)), (y_6779 - 5), 1, 4, self.f_m_957_0(&Arr::of(vec![240.0, 220.0, 208.0]), f64::NAN, f64::NAN));
                }
            }
            self.f_b3_961_0((x_6776 + (a_6778 as f64)), (y_6779 - 1), 1, 2, self.f_m_957_0(&Arr::of(vec![220.0, 202.0, 196.0]), f64::NAN, f64::NAN));
            a_6778 = a_6778 + 1;
        }
    }

    fn f_church_970(&self, x_6780: f64) {
        let mut y_6781: i64 = 0;
        let mut a_6782: f64 = f64::NAN;
        let mut b_6783: i64 = 0;
        let mut i_6784: i64 = 0;
        let mut a_3_10307: i64 = 0;
        let mut a_4_10308: i64 = 0;
        let mut a_5_10309: i64 = 0;
        let mut b_3_10311: i64 = 0;
        let mut b_4_10312: i64 = 0;
        let mut b_5_10313: i64 = 0;
        y_6781 = self.f_lvl_962(x_6780, 58.0);
        self.f_b3_961_0(x_6780, (y_6781 - 34), 58, 34, self.f_m_957_0(&Arr::of(vec![255.0, 248.0, 236.0]), f64::NAN, f64::NAN));
        self.f_b3_961_0(x_6780, (y_6781 - 34), 2, 34, self.f_m_957_0(&Arr::of(vec![255.0, 248.0, 236.0]), 4.0, f64::NAN));
        self.f_b3_961_0((x_6780 + 55.0), (y_6781 - 34), 3, 34, self.f_m_957_0(&Arr::of(vec![228.0, 216.0, 220.0]), f64::NAN, f64::NAN));
        self.f_foot_963(x_6780, y_6781, 58.0, &Arr::of(vec![228.0, 212.0, 200.0]));
        i_6784 = 0;;
        'l1: while (i_6784 < 2) {
            a_6782 = (x_6780 + ((i_6784 * 44) as f64));;
            self.f_b3_961_0(a_6782, (y_6781 - 48), 14, 48, self.f_m_957_0(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN, f64::NAN));
            self.f_b3_961_0(a_6782, (y_6781 - 48), 2, 48, self.f_m_957_0(&Arr::of(vec![255.0, 250.0, 240.0]), 4.0, f64::NAN));
            self.f_b3_961_0((a_6782 + 11.0), (y_6781 - 48), 3, 48, self.f_m_957_0(&Arr::of(vec![228.0, 216.0, 220.0]), f64::NAN, f64::NAN));
            self.f_b3_961_0((a_6782 + 5.0), (y_6781 - 45), 4, 8, self.f_m_957_0(&Arr::of(vec![108.0, 136.0, 176.0]), f64::NAN, f64::NAN));
            self.f_b3_961_0((a_6782 + 6.0), (y_6781 - 43), 2, 3, self.f_m_957_0(&Arr::of(vec![240.0, 184.0, 72.0]), f64::NAN, f64::NAN));
            self.f_b3_961_0((a_6782 - 1.0), (y_6781 - 49), 16, 2, self.f_m_957_0(&Arr::of(vec![244.0, 196.0, 112.0]), f64::NAN, f64::NAN));
            b_6783 = 0;;
            'l2: while (b_6783 < 9) {
                self.f_b3_961_0(((a_6782 + 1.0) + (i64f(m::round((((b_6783 * b_6783) as f64) * 0.075))) as f64)), ((y_6781 - 50) - b_6783), (12 - (2 * i64f(m::round((((b_6783 * b_6783) as f64) * 0.075))))), 1, self.f_m_957_0(&Arr::of(vec![88.0, 144.0, 208.0]), 3.0, f64::NAN));
                b_6783 = b_6783 + 1;
            }
            self.f_b3_961_0((a_6782 + 5.0), (y_6781 - 30), 4, 7, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, 3.0));
            self.f_b3_961_0(a_6782, (y_6781 - 20), 14, 1, self.f_m_957_0(&Arr::of(vec![244.0, 196.0, 112.0]), f64::NAN, f64::NAN));
            i_6784 = i_6784 + 1;
        }
        b_3_10311 = 0;;
        'l3: while (b_3_10311 < 8) {
            self.f_b3_961_0(((x_6780 + 14.0) + ((b_3_10311 * 2) as f64)), ((y_6781 - 35) - b_3_10311), (30 - (b_3_10311 * 4)), 1, self.f_m_957_0(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN, f64::NAN));
            b_3_10311 = b_3_10311 + 1;
        }
        self.f_b3_961_0((x_6780 + 14.0), (y_6781 - 34), 30, 2, self.f_m_957_0(&Arr::of(vec![244.0, 196.0, 112.0]), f64::NAN, f64::NAN));
        a_3_10307 = 16;;
        'l4: while (a_3_10307 < 42) {
            b_4_10312 = 0;;
            'l5: while (b_4_10312 < 12) {
                self.f_p3_960_0((x_6780 + (a_3_10307 as f64)), ((y_6781 - 30) + b_4_10312), self.f_m_957_0(&(if ((((a_3_10307 * 3) + (b_4_10312 * 5)) % 7) < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![108.0, 160.0, 220.0]) }), 3.0, f64::NAN));
                b_4_10312 = b_4_10312 + 1;
            }
            a_3_10307 = a_3_10307 + 1;
        }
        a_4_10308 = (-5);;
        'l6: while (a_4_10308 < 5) {
            b_5_10313 = (-5);;
            'l7: while (b_5_10313 < 5) {
                if (((((a_4_10308 * a_4_10308) + (b_5_10313 * b_5_10313)) + a_4_10308) + b_5_10313) < 22) {
                    self.f_p3_960_0(((x_6780 + 29.0) + (a_4_10308 as f64)), ((y_6781 - 24) + b_5_10313), (if (((((a_4_10308 * a_4_10308) + (b_5_10313 * b_5_10313)) + a_4_10308) + b_5_10313) < 13) { self.f_m_957_0(&Arr::of(vec![252.0, 200.0, 96.0]), 1.0, 0.0) } else { self.f_m_957_0(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN, f64::NAN) }));
                }
                b_5_10313 = b_5_10313 + 1;
            }
            a_4_10308 = a_4_10308 + 1;
        }
        self.f_b3_961_0((x_6780 + 23.0), (y_6781 - 13), 12, 13, self.f_m_957_0(&Arr::of(vec![244.0, 196.0, 112.0]), f64::NAN, f64::NAN));
        self.f_b3_961_0((x_6780 + 25.0), (y_6781 - 11), 8, 11, self.f_m_957_0(&Arr::of(vec![72.0, 128.0, 140.0]), f64::NAN, f64::NAN));
        a_5_10309 = 0;;
        'l8: while (a_5_10309 < 4) {
            self.f_b3_961_0(((x_6780 + 20.0) - ((a_5_10309 * 2) as f64)), (y_6781 + a_5_10309), (18 + (a_5_10309 * 4)), 1, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), 5.0, (a_5_10309 as f64)));
            a_5_10309 = a_5_10309 + 1;
        }
    }

    fn f_panel_971(&self, x_6785: f64, w_6786: f64) {
        let mut a_6787: i64 = 0;
        let mut b_6788: i64 = 0;
        let mut y_6789: i64 = 0;
        let mut a_2_10314: i64 = 0;
        let mut b_3_10316: i64 = 0;
        y_6789 = (self.f_lvl_962(x_6785, w_6786) - 14);
        self.f_b3_961_3((x_6785 - 2.0), (y_6789 - 2), (w_6786 + 4.0), 18, self.f_m_957_0(&Arr::of(vec![244.0, 200.0, 120.0]), f64::NAN, f64::NAN));
        self.f_b3_961_3((x_6785 - 2.0), (y_6789 - 3), (w_6786 + 4.0), 1, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), 2.0, 0.0));
        a_6787 = 0;;
        'l1: while ((a_6787 as f64) < w_6786) {
            b_6788 = 0;;
            'l2: while (b_6788 < 13) {
                self.f_p3_960_0((x_6785 + (a_6787 as f64)), (y_6789 + b_6788), self.f_m_957_0(&(if (b_6788 > (8 + i64f(m::round(m::sin(((a_6787 as f64) * 0.8)))))) { Arr::of(vec![92.0, 144.0, 212.0]) } else { Arr::of(vec![248.0, 252.0, 255.0]) }), 3.0, f64::NAN));
                b_6788 = b_6788 + 1;
            }
            a_6787 = a_6787 + 1;
        }
        a_2_10314 = 8;;
        'l3: while ((a_2_10314 as f64) < (w_6786 - 8.0)) {
            self.f_b3_961_0((x_6785 + (a_2_10314 as f64)), (y_6789 + 7), 9, 2, self.f_m_957_0(&Arr::of(vec![60.0, 112.0, 192.0]), 3.0, f64::NAN));
            b_3_10316 = 0;;
            'l4: while (b_3_10316 < 6) {
                self.f_b3_961_0(((x_6785 + (a_2_10314 as f64)) + 1.0), ((y_6789 + 1) + b_3_10316), (1 + b_3_10316), 1, self.f_m_957_0(&Arr::of(vec![108.0, 160.0, 224.0]), 3.0, f64::NAN));
                b_3_10316 = b_3_10316 + 1;
            }
            self.f_b3_961_0(((x_6785 + (a_2_10314 as f64)) + 8.0), (y_6789 + 3), 1, 4, self.f_m_957_0(&Arr::of(vec![60.0, 112.0, 192.0]), 3.0, f64::NAN));
            a_2_10314 = (a_2_10314 + 26);;
        }
        self.f_foot_963((x_6785 - 2.0), (y_6789 + 15), (w_6786 + 4.0), &Arr::of(vec![216.0, 200.0, 188.0]));
    }

    fn f_kiosk_972(&self, x_6790: f64) {
        let mut y_6791: i64 = 0;
        let mut b_6792: i64 = 0;
        y_6791 = self.f_lvl_962(x_6790, 16.0);
        self.f_b3_961_0((x_6790 + 1.0), (y_6791 - 15), 14, 15, self.f_m_957_0(&Arr::of(vec![88.0, 176.0, 160.0]), f64::NAN, f64::NAN));
        self.f_b3_961_0((x_6790 + 1.0), (y_6791 - 15), 1, 15, self.f_m_957_0(&Arr::of(vec![88.0, 176.0, 160.0]), 4.0, f64::NAN));
        self.f_b3_961_0((x_6790 + 3.0), (y_6791 - 12), 4, 7, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, 1.0));
        self.f_b3_961_0((x_6790 + 9.0), (y_6791 - 12), 4, 7, self.f_m_957_0(&Arr::of(vec![108.0, 164.0, 200.0]), 1.0, 1.0));
        self.f_b3_961_0((x_6790 - 1.0), (y_6791 - 17), 18, 2, self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN, f64::NAN));
        b_6792 = 0;;
        'l1: while (b_6792 < 5) {
            self.f_b3_961_0(((x_6790 + 1.0) + (b_6792 as f64)), ((y_6791 - 18) - b_6792), (14 - (2 * b_6792)), 1, self.f_m_957_0(&Arr::of(vec![236.0, 120.0, 88.0]), f64::NAN, f64::NAN));
            b_6792 = b_6792 + 1;
        }
        self.f_foot_963(x_6790, y_6791, 16.0, &Arr::of(vec![216.0, 200.0, 188.0]));
    }

    fn f_row_976(&self, s0_6814: f64, list_6815: &Arr<R<S11>>) -> f64 {
        let mut s0_6814 = s0_6814;
        list_6815.clone().for_each(|b0_: R<S11>, b1_: i64| { let mut e_6816: R<S11> = b0_;         let mut w_6817: f64 = f64::NAN;
        let mut xx_6818: f64 = f64::NAN;
        w_6817 = e_6816._1_.get();
        xx_6818 = ((2880.0 - s0_6814) - w_6817);
        if (e_6816._0_.get() == Sym(106)) {
            self.f_house_966(xx_6818, w_6817, e_6816._2_.get(), e_6816._3_.get());
        } else {
            if (e_6816._0_.get() == Sym(117)) {
                self.f_stairs_968(xx_6818, w_6817);
            } else {
                if (e_6816._0_.get() == Sym(121)) {
                    self.f_wallrow_967(xx_6818, w_6817, { let t0 = e_6816._2_.get(); if tr(t0) { t0 } else { 7.0 } }, &(if tr(e_6816._3_.get()) { Arr::of(vec![248.0, 220.0, 180.0]) } else { Arr::of(vec![244.0, 208.0, 184.0]) }), &<Arr<f64>>::u());
                } else {
                    if (e_6816._0_.get() == Sym(116)) {
                        self.f_rail_969(xx_6818, w_6817);
                    } else {
                        if (e_6816._0_.get() == Sym(101)) {
                            self.f_church_970(xx_6818);
                        } else {
                            if (e_6816._0_.get() == Sym(114)) {
                                self.f_panel_971((xx_6818 + 2.0), (w_6817 - 4.0));
                            } else {
                                if (e_6816._0_.get() == Sym(109)) {
                                    self.f_rail_969(xx_6818, w_6817);
                                    self.f_kiosk_972((xx_6818 + 6.0));
                                }
                            }
                        }
                    }
                }
            }
        }
        s0_6814 = (s0_6814 + w_6817);;
 });
        return s0_6814;
    }

    fn f_p3_960_2(&self, x_6704: i64, y_6705: i64, i_6706: f64) {
        let mut r_6707: i64 = 0;
        let mut x_2_10274: f64 = f64::NAN;
        x_2_10274 = self.f_wrap_950_0(x_6704, 2880);;
        r_6707 = ((y_6705 - self.g_GI_6387.r().getif(x_2_10274)) + 76);
        if ((r_6707 >= 0) && (r_6707 < 118)) {
            self.g_S3_6402.r().setf(((x_2_10274 * 118.0) + (r_6707 as f64)), i_6706);;
        }
    }

    fn f_X_955_1(&self, s_6692: f64) -> f64 {
        return self.f_wrap_950_1((2880.0 - s_6692), 2880);
    }

    fn f_tree_973_0(&self, s_6793: f64, k_6794: Sym, h_6795: i64) {
        let _ = self.g_TRE_6405.clone().push({ let t0: f64 = self.f_X_955_1(s_6793); let t1: Sym = k_6794; let t2: f64 = (h_6795 as f64); let t3: f64 = self.f_hsh_938_1(s_6793); R::new(S12 { _0_: Cell::new(t0), _1_: Cell::new(t1), _2_: Cell::new(t2), _3_: Cell::new(t3) }) });
    }

    fn f_tree_973_1(&self, s_6793: f64, k_6794: Sym, h_6795: f64) {
        let _ = self.g_TRE_6405.clone().push({ let t0: f64 = self.f_X_955_1(s_6793); let t1: Sym = k_6794; let t2: f64 = h_6795; let t3: f64 = self.f_hsh_938_1(s_6793); R::new(S12 { _0_: Cell::new(t0), _1_: Cell::new(t1), _2_: Cell::new(t2), _3_: Cell::new(t3) }) });
    }

    fn f_tree_973_2(&self, s_6793: i64, k_6794: Sym, h_6795: i64) {
        let _ = self.g_TRE_6405.clone().push({ let t0: f64 = self.f_X_955_0(s_6793); let t1: Sym = k_6794; let t2: f64 = (h_6795 as f64); let t3: f64 = self.f_hsh_938_0(s_6793); R::new(S12 { _0_: Cell::new(t0), _1_: Cell::new(t1), _2_: Cell::new(t2), _3_: Cell::new(t3) }) });
    }

    fn f_bake3_975(&self) {
        let mut i_6806: i64 = 0;
        let mut x_6807: i64 = 0;
        let mut a_6808: i64 = 0;
        let mut b_6809: i64 = 0;
        let mut k_6810: i64 = 0;
        let mut r_6811: i64 = 0;
        let mut T_6812: R<S10> = <R<S10>>::u();
        let mut i_2_10336: i64 = 0;
        let mut i_3_10337: i64 = 0;
        let mut x_3_10339: i64 = 0;
        let mut k_3_10341: i64 = 0;
        let mut b_3_10343: i64 = 0;
        self.g_S3_6402.set(Ta::<u16>::new(((2880 * 118) as f64)));;
        self.f_under_974();
        let _ = self.f_row_976(-86.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(60.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(109)), _1_: Cell::new(34.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(90.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(114)), _1_: Cell::new(60.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(3.0), _3_: Cell::new(5.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(26.0), _2_: Cell::new(3.0), _3_: Cell::new(0.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(18.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(32.0), _2_: Cell::new(4.0), _3_: Cell::new(4.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(24.0), _2_: Cell::new(3.0), _3_: Cell::new(6.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(40.0), _2_: Cell::new(9.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(3.0), _3_: Cell::new(1.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(20.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(4.0), _3_: Cell::new(9.0) })]));
        let _ = self.f_row_976(536.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(214.0), _2_: Cell::new(8.0), _3_: Cell::new(f64::NAN) })]));
        let _ = self.f_row_976(750.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(20.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(101)), _1_: Cell::new(58.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(60.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(109)), _1_: Cell::new(30.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(3.0), _3_: Cell::new(2.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(24.0), _2_: Cell::new(4.0), _3_: Cell::new(7.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(18.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(34.0), _2_: Cell::new(3.0), _3_: Cell::new(5.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(46.0), _2_: Cell::new(8.0), _3_: Cell::new(1.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(26.0), _2_: Cell::new(3.0), _3_: Cell::new(14.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(4.0), _3_: Cell::new(11.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(20.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(3.0), _3_: Cell::new(8.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(24.0), _2_: Cell::new(2.0), _3_: Cell::new(10.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(50.0), _2_: Cell::new(7.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(2.0), _3_: Cell::new(16.0) })]));
        let _ = self.f_row_976(1322.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(100.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(109)), _1_: Cell::new(30.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(130.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(30.0), _2_: Cell::new(6.0), _3_: Cell::new(f64::NAN) })]));
        let _ = self.f_row_976(1612.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(2.0), _3_: Cell::new(3.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(40.0), _2_: Cell::new(6.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(24.0), _2_: Cell::new(2.0), _3_: Cell::new(15.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(3.0), _3_: Cell::new(6.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(18.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(44.0), _2_: Cell::new(7.0), _3_: Cell::new(1.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(26.0), _2_: Cell::new(2.0), _3_: Cell::new(21.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(2.0), _3_: Cell::new(10.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(36.0), _2_: Cell::new(6.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(2.0), _3_: Cell::new(9.0) })]));
        let _ = self.f_row_976(1916.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(70.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) })]));
        i_6806 = 1986;;
        'l1: while (i_6806 < 2275) {
            x_6807 = (2880 - i_6806);;
            k_6810 = (self.g_GI_6387.r().geti(x_6807) - 9);;
            b_6809 = 0;;
            'l2: while (b_6809 < 7) {
                if (((b_6809 < 2) || (b_6809 > 5)) || (self.f_wrap_950_0(x_6807, 6) == 0.0)) {
                    self.f_p3_960_2(x_6807, ((k_6810 - 6) + b_6809), (if (b_6809 == 0) { self.f_m_957_0(&Arr::of(vec![255.0, 248.0, 236.0]), 2.0, 0.0) } else { self.f_m_957_0(&Arr::of(vec![232.0, 200.0, 192.0]), f64::NAN, f64::NAN) }));
                }
                b_6809 = b_6809 + 1;
            }
            i_6806 = i_6806 + 1;
        }
        let _ = self.f_row_976(2275.0, &Arr::<R<S11>>::of(vec![R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(40.0), _2_: Cell::new(7.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(3.0), _3_: Cell::new(25.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(26.0), _2_: Cell::new(3.0), _3_: Cell::new(12.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(20.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(3.0), _3_: Cell::new(19.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(60.0), _2_: Cell::new(8.0), _3_: Cell::new(1.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(28.0), _2_: Cell::new(3.0), _3_: Cell::new(7.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(32.0), _2_: Cell::new(4.0), _3_: Cell::new(24.0) }), R::new(S11 { _0_: Cell::new(Sym(117)), _1_: Cell::new(18.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(26.0), _2_: Cell::new(3.0), _3_: Cell::new(13.0) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(3.0), _3_: Cell::new(20.0) }), R::new(S11 { _0_: Cell::new(Sym(121)), _1_: Cell::new(40.0), _2_: Cell::new(7.0), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(106)), _1_: Cell::new(30.0), _2_: Cell::new(2.0), _3_: Cell::new(18.0) }), R::new(S11 { _0_: Cell::new(Sym(114)), _1_: Cell::new(50.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) }), R::new(S11 { _0_: Cell::new(Sym(116)), _1_: Cell::new(80.0), _2_: Cell::new(f64::NAN), _3_: Cell::new(f64::NAN) })]));
        self.g_TOP3_6403.set(Ta::<i16>::new(2880.0));;
        x_3_10339 = 0;;
        'l3: while (x_3_10339 < 2880) {
            self.g_TOP3_6403.r().seti(x_3_10339, 999);;
            r_6811 = 0;;
            'l4: while (r_6811 < (76 - 9)) {
                a_6808 = self.g_S3_6402.r().geti(((x_3_10339 * 118) + r_6811));;
                if ((a_6808 != 0) && !((r_6811 != 0) && (self.g_S3_6402.r().geti((((x_3_10339 * 118) + r_6811) - 1)) != 0))) {
                    b_3_10343 = 0;;
                    'l5: while (b_3_10343 < 5) {
                        k_3_10341 = self.g_S3_6402.r().geti((((x_3_10339 * 118) + r_6811) + b_3_10343));;
                        T_6812 = self.g_PAL_6394.get(k_3_10341);;
                        if !(k_3_10341 != 0) {
                            break 'l5;
                        }
                        if (((T_6812.k_.get() != 5.0) && (T_6812.k_.get() != 1.0)) && (((b_3_10343 < 3) || (((T_6812.n_.r().get(0) == 216.0) && (T_6812.n_.r().get(1) == 96.0)) && (T_6812.n_.r().get(2) == 76.0))) || (((T_6812.n_.r().get(0) == 236.0) && (T_6812.n_.r().get(1) == 120.0)) && (T_6812.n_.r().get(2) == 88.0)))) {
                            { let t0 = self.g_S3_6402.get(); let t1 = (((x_3_10339 * 118) + r_6811) + b_3_10343); let t2 = self.f_m_957_0(&T_6812.n_.get(), 2.0, (b_3_10343 as f64)); t0.set(t1, t2); };
                        }
                        b_3_10343 = b_3_10343 + 1;
                    }
                    if (self.g_TOP3_6403.r().geti(x_3_10339) == 999) {
                        self.g_TOP3_6403.r().seti(x_3_10339, ((r_6811 - 76) + self.g_GI_6387.r().geti(x_3_10339)));;
                    }
                }
                r_6811 = r_6811 + 1;
            }
            x_3_10339 = x_3_10339 + 1;
        }
        Arr::of([48.0, -46.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut q_6819: f64 = b0_;         self.f_tree_973_0(q_6819, Sym(114), 30);
 });
        (Arr::<[f64; 2]>::of(vec![[452.0, 13.0], [474.0, 12.0], [866.0, 13.0], [898.0, 12.0], [1104.0, 13.0], [1130.0, 12.0], [1292.0, 12.0], [1336.0, 13.0], [1386.0, 12.0], [1514.0, 13.0], [1546.0, 12.0], [1592.0, 13.0], [1652.0, 12.0], [1670.0, 13.0], [1770.0, 12.0], [1798.0, 13.0], [1870.0, 12.0], [1932.0, 13.0], [1964.0, 12.0], [2288.0, 12.0], [2304.0, 13.0], [2388.0, 12.0], [2408.0, 13.0], [2430.0, 12.0], [2610.0, 13.0], [2632.0, 12.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6820: [f64; 2] = b0_;         self.f_tree_973_1(q_6820[0], Sym(113), q_6820[1]);
 });
        i_2_10336 = 0;;
        'l6: while (i_2_10336 < 6) {
            self.f_tree_973_2((552 + (i_2_10336 * 36)), Sym(108), (29 + ((i_2_10336 * 7) % 5)));
            i_2_10336 = i_2_10336 + 1;
        }
        i_3_10337 = 0;;
        'l7: while (i_3_10337 < 4) {
            let _ = self.g_FRT_6407.clone().push({ let t3: f64 = self.f_X_955_0((560 + (i_3_10337 * 57))); let t4: Sym = Sym(76); let t5: f64 = ((41 + ((i_3_10337 * 5) % 4)) as f64); let t6: f64 = self.f_hsh_938_0((i_3_10337 + 3)); R::new(S12 { _0_: Cell::new(t3), _1_: Cell::new(t4), _2_: Cell::new(t5), _3_: Cell::new(t6) }) });
            i_3_10337 = i_3_10337 + 1;
        }
    }

    fn f_poly_949_0(&self, p_6672: &Arr<[f64; 2]>, x_6673: f64) -> f64 {
        let mut i_6674: i64 = 0;
        i_6674 = 1;
        'l1: while (i_6674 < p_6672.len()) {
            if (x_6673 <= p_6672.at(i_6674)[0]) {
                return self.f_lerp_937_0(p_6672.at((i_6674 - 1))[1], p_6672.at(i_6674)[1], ((x_6673 - p_6672.at((i_6674 - 1))[0]) / (p_6672.at(i_6674)[0] - p_6672.at((i_6674 - 1))[0])));
            }
            i_6674 = i_6674 + 1;
        }
        return p_6672.at((p_6672.len() - 1))[1];
    }

    fn f_p2_980(&self, x_6821: f64, y_6822: i64, i_6823: f64) {
        let mut r_6824: i64 = 0;
        let mut x_2_10347: f64 = f64::NAN;
        x_2_10347 = self.f_wrap_950_1(x_6821, 1080);;
        r_6824 = ((y_6822 - self.g_T2_6430.r().getif(x_2_10347)) + 18);
        if ((r_6824 >= 0) && (r_6824 < 74)) {
            self.g_S2_6429.r().setf(((x_2_10347 * 74.0) + (r_6824 as f64)), i_6823);;
        }
    }

    fn f_b2_981_0(&self, x_6825: i64, y_6826: i64, w_6827: i64, h_6828: i64, i_6829: f64) {
        let mut a_6830: i64 = 0;
        let mut b_6831: i64 = 0;
        a_6830 = 0;
        'l1: while (a_6830 < w_6827) {
            b_6831 = 0;
            'l2: while (b_6831 < h_6828) {
                self.f_p2_980(((x_6825 + a_6830) as f64), (y_6826 + b_6831), i_6829);
                b_6831 = b_6831 + 1;
            }
            a_6830 = a_6830 + 1;
        }
    }

    fn f_b2_981_1(&self, x_6825: f64, y_6826: i64, w_6827: i64, h_6828: i64, i_6829: f64) {
        let mut a_6830: i64 = 0;
        let mut b_6831: i64 = 0;
        a_6830 = 0;
        'l1: while (a_6830 < w_6827) {
            b_6831 = 0;
            'l2: while (b_6831 < h_6828) {
                self.f_p2_980((x_6825 + (a_6830 as f64)), (y_6826 + b_6831), i_6829);
                b_6831 = b_6831 + 1;
            }
            a_6830 = a_6830 + 1;
        }
    }

    fn f_bake2_982(&self) {
        let mut x_6832: i64 = 0;
        let mut s_6833: f64 = f64::NAN;
        let mut r_6834: i64 = 0;
        let mut w_6835: i64 = 0;
        let mut h_6836: i64 = 0;
        let mut y_6837: i64 = 0;
        let mut n_6838: i64 = 0;
        let mut c_6839: i64 = 0;
        let mut a_6840: i64 = 0;
        let mut q_6842: f64 = f64::NAN;
        let mut cols_6843: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_2_10349: i64 = 0;
        let mut y_3_10354: i64 = 0;
        let mut a_2_10356: i64 = 0;
        let mut a_4_10358: i64 = 0;
        let mut a_5_10359: i64 = 0;
        let mut c_3_10361: Arr<f64> = <Arr<f64>>::u();
        n_6838 = 0;
        cols_6843 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![252.0, 240.0, 220.0]), Arr::of(vec![248.0, 212.0, 136.0]), Arr::of(vec![244.0, 168.0, 152.0]), Arr::of(vec![168.0, 212.0, 220.0]), Arr::of(vec![252.0, 250.0, 244.0]), Arr::of(vec![240.0, 192.0, 196.0]), Arr::of(vec![184.0, 220.0, 192.0]), Arr::of(vec![248.0, 184.0, 128.0])]);
        self.g_S2_6429.set(Ta::<u16>::new(((1080 * 74) as f64)));;
        self.g_T2_6430.set(Ta::<i32>::new(1080.0));;
        x_6832 = 0;;
        'l1: while (x_6832 < 1080) {
            s_6833 = self.f_wrap_950_1((2880.0 - (((x_6832 - 52) as f64) / 0.375)), 2880);;
            { let t0 = self.g_T2_6430.get(); let t1 = x_6832; let t2 = i64f(m::round(((self.f_poly_949_0(&self.g_WANT_6439, s_6833) + (0.3 * self.g_G_6386.r().get(i64f(m::round(self.f_wrap_950_1((2880.0 - s_6833), 2880)))))) + (5.0 * (self.f_n1_948_0(((x_6832 as f64) / 36.0), 3) - 0.5))))); t0.seti(t1, t2); };
            x_6832 = x_6832 + 1;
        }
        r_6834 = 0;;
        'l2: while (r_6834 < 7) {
            x_2_10349 = 0;;
            'l3: while (x_2_10349 < 1080) {
                'c3: {
                    n_6838 = n_6838 + 1;
                    w_6835 = (7 + i64f(m::floor((self.f_hsh_938_1(((n_6838 as f64) * 3.1)) * 7.0))));;
                    if ((x_2_10349 + w_6835) > 1080) {
                        w_6835 = (1080 - x_2_10349);;
                    }
                    h_6836 = (5 + i64f(m::floor((self.f_hsh_938_1(((n_6838 as f64) * 5.7)) * 5.0))));;
                    y_6837 = (((self.g_T2_6430.r().getif(self.f_wrap_950_0((x_2_10349 + (i32i(w_6835) >> (1 & 31))), 1080)) + 7) + (r_6834 * 8)) + i64f(m::floor((self.f_hsh_938_1(((n_6838 as f64) * 1.9)) * 3.0))));;
                    q_6842 = self.f_hsh_938_1(((n_6838 as f64) * 2.7));;
                    if (q_6842 < 0.2) {
                        a_6840 = (-1);;
                        'l4: while (a_6840 < (w_6835 + 1)) {
                            c_6839 = i64f(m::round((((h_6836 as f64) * (0.55 + (0.6 * self.f_n1_948_0(((a_6840 as f64) / 2.1), n_6838)))) * m::sqrt(m::max(0.0, (1.0 - m::sq((((a_6840 as f64) - ((w_6835 as f64) / 2.0)) / (((w_6835 as f64) / 2.0) + 1.0)))))))));;
                            self.f_b2_981_0((x_2_10349 + a_6840), (y_6837 - c_6839), 1, (c_6839 + 14), self.f_m_957_0(&Arr::of(vec![88.0, 168.0, 132.0]), 6.0, f64::NAN));
                            self.f_b2_981_0((x_2_10349 + a_6840), (y_6837 - c_6839), 1, 2, self.f_m_957_0(&Arr::of(vec![116.0, 192.0, 152.0]), 2.0, 1.0));
                            a_6840 = a_6840 + 1;
                        }
                        break 'c3;
                    }
                    c_3_10361 = cols_6843.clone().get(i64f(m::floor((self.f_hsh_938_1(((n_6838 as f64) * 4.3)) * 8.0))));;
                    self.f_b2_981_0(x_2_10349, (y_6837 - h_6836), w_6835, (h_6836 + 14), self.f_m_957_0(&c_3_10361, f64::NAN, f64::NAN));
                    self.f_b2_981_0(x_2_10349, (y_6837 - h_6836), 1, (h_6836 + 14), self.f_m_957_0(&c_3_10361, 4.0, f64::NAN));
                    self.f_b2_981_0(((x_2_10349 + w_6835) - 1), (y_6837 - h_6836), 1, (h_6836 + 14), self.f_m_957_0(&self.f_sc_958(&c_3_10361, 0.86), f64::NAN, f64::NAN));
                    a_2_10356 = 1;;
                    'l5: while (a_2_10356 < (w_6835 - 2)) {
                        self.f_b2_981_0((x_2_10349 + a_2_10356), ((y_6837 - h_6836) + 2), 2, 2, self.f_m_957_0(&Arr::of(vec![124.0, 168.0, 200.0]), 1.0, (i64f(m::floor((self.f_hsh_938_0((n_6838 + a_2_10356)) * 6.0))) as f64)));
                        a_2_10356 = (a_2_10356 + 3);;
                    }
                    self.f_b2_981_0((x_2_10349 - 1), ((y_6837 - h_6836) - 1), (w_6835 + 2), 1, self.f_m_957_0(&Arr::of(vec![220.0, 108.0, 88.0]), f64::NAN, f64::NAN));
                    self.f_b2_981_0(x_2_10349, ((y_6837 - h_6836) - 2), w_6835, 1, self.f_m_957_0(&Arr::of(vec![240.0, 136.0, 104.0]), 2.0, 1.0));
                    if (self.f_hsh_938_1(((n_6838 as f64) * 9.1)) > 0.4) {
                        self.f_b2_981_0((x_2_10349 + 1), ((y_6837 - h_6836) - 3), (w_6835 - 2), 1, self.f_m_957_0(&Arr::of(vec![240.0, 136.0, 104.0]), 2.0, 0.0));
                    }
                }
                x_2_10349 = (x_2_10349 + w_6835);;
            }
            r_6834 = r_6834 + 1;
        }
        Arr::of([90.0, 330.0, 520.0, 716.0, 905.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6844: f64 = b0_; let mut i_6845: i64 = b1_;         y_3_10354 = (self.g_T2_6430.r().getif(x_6844) + 8);;
        if ((i_6845 % 2) == 0) {
            self.f_b2_981_1((x_6844 - 9.0), (y_3_10354 - 10), 18, 20, self.f_m_957_0(&Arr::of(vec![255.0, 248.0, 236.0]), f64::NAN, f64::NAN));
            self.f_b2_981_1((x_6844 + 6.0), (y_3_10354 - 10), 3, 20, self.f_m_957_0(&Arr::of(vec![224.0, 212.0, 220.0]), f64::NAN, f64::NAN));
            self.f_b2_981_1((x_6844 - 4.0), (y_3_10354 - 14), 9, 4, self.f_m_957_0(&Arr::of(vec![252.0, 236.0, 216.0]), f64::NAN, f64::NAN));
            a_4_10358 = 0;;
            'l6: while (a_4_10358 < 6) {
                self.f_b2_981_1(((x_6844 - 4.0) + (i64f(m::round((((a_4_10358 * a_4_10358) as f64) * 0.13))) as f64)), ((y_3_10354 - 15) - a_4_10358), (9 - (2 * i64f(m::round((((a_4_10358 * a_4_10358) as f64) * 0.13))))), 1, self.f_m_957_0(&(if (a_4_10358 > 3) { Arr::of(vec![168.0, 224.0, 220.0]) } else { Arr::of(vec![128.0, 204.0, 208.0]) }), ((if (a_4_10358 > 3) { 2 } else { 0 }) as f64), 0.0));
                a_4_10358 = a_4_10358 + 1;
            }
            self.f_b2_981_1(x_6844, (y_3_10354 - 23), 1, 3, self.f_m_957_0(&Arr::of(vec![248.0, 200.0, 96.0]), f64::NAN, f64::NAN));
            self.f_b2_981_1((x_6844 - 7.0), (y_3_10354 - 6), 2, 4, self.f_m_957_0(&Arr::of(vec![124.0, 168.0, 200.0]), 1.0, 1.0));
            self.f_b2_981_1((x_6844 - 1.0), (y_3_10354 - 6), 3, 5, self.f_m_957_0(&Arr::of(vec![124.0, 168.0, 200.0]), 1.0, 2.0));
        } else {
            self.f_b2_981_1((x_6844 - 3.0), (y_3_10354 - 20), 7, 30, self.f_m_957_0(&Arr::of(vec![252.0, 236.0, 216.0]), f64::NAN, f64::NAN));
            self.f_b2_981_1((x_6844 - 3.0), (y_3_10354 - 20), 1, 30, self.f_m_957_0(&Arr::of(vec![252.0, 236.0, 216.0]), 4.0, f64::NAN));
            self.f_b2_981_1((x_6844 + 3.0), (y_3_10354 - 20), 1, 30, self.f_m_957_0(&Arr::of(vec![220.0, 204.0, 204.0]), f64::NAN, f64::NAN));
            self.f_b2_981_1((x_6844 - 1.0), (y_3_10354 - 17), 3, 4, self.f_m_957_0(&Arr::of(vec![112.0, 136.0, 172.0]), f64::NAN, f64::NAN));
            a_5_10359 = 0;;
            'l7: while (a_5_10359 < 5) {
                self.f_b2_981_1(((x_6844 - 4.0) + (a_5_10359 as f64)), ((y_3_10354 - 21) - a_5_10359), (9 - (2 * a_5_10359)), 1, self.f_m_957_0(&Arr::of(vec![236.0, 120.0, 88.0]), ((if (a_5_10359 != 0) { 2 } else { 0 }) as f64), ((if (a_5_10359 > 2) { 0 } else { 1 }) as f64)));
                a_5_10359 = a_5_10359 + 1;
            }
        }
 });
    }

    fn f_far1_986_0(&self, x_6856: i64) -> f64 {
        let mut x_2_10364: f64 = f64::NAN;
        x_2_10364 = self.f_wrap_950_0(x_6856, 360);;
        return m::max(m::max(0.0, ((30.0 * m::pow(m::max(0.0, (1.0 - m::sq(((x_2_10364 - 96.0) / 74.0)))), 0.9)) + ((2.0 * self.f_n1_948_0((x_2_10364 / 7.0), 5)) * ((if ((x_2_10364 > 24.0) && (x_2_10364 < 168.0)) { 1 } else { 0 }) as f64)))), (19.0 * m::pow(m::max(0.0, (1.0 - m::sq(((x_2_10364 - 222.0) / 58.0)))), 0.8)));
    }

    fn f_p1_984_0(&self, x_6846: i64, y_6847: i64, i_6848: f64) {
        let mut x_2_10362: f64 = f64::NAN;
        x_2_10362 = self.f_wrap_950_0(x_6846, 360);;
        if ((y_6847 >= 0) && (y_6847 < 44)) {
            self.g_S1_6435.r().setf(((x_2_10362 * 44.0) + (y_6847 as f64)), i_6848);;
        }
    }

    fn f_far1_986_1(&self, x_6856: f64) -> f64 {
        let mut x_2_10364: f64 = f64::NAN;
        x_2_10364 = self.f_wrap_950_1(x_6856, 360);;
        return m::max(m::max(0.0, ((30.0 * m::pow(m::max(0.0, (1.0 - m::sq(((x_2_10364 - 96.0) / 74.0)))), 0.9)) + ((2.0 * self.f_n1_948_0((x_2_10364 / 7.0), 5)) * ((if ((x_2_10364 > 24.0) && (x_2_10364 < 168.0)) { 1 } else { 0 }) as f64)))), (19.0 * m::pow(m::max(0.0, (1.0 - m::sq(((x_2_10364 - 222.0) / 58.0)))), 0.8)));
    }

    fn f_b1_985_0(&self, x_6849: i64, y_6850: i64, w_6851: i64, h_6852: i64, i_6853: f64) {
        let mut a_6854: i64 = 0;
        let mut b_6855: i64 = 0;
        a_6854 = 0;
        'l1: while (a_6854 < w_6851) {
            b_6855 = 0;
            'l2: while (b_6855 < h_6852) {
                self.f_p1_984_0((x_6849 + a_6854), (y_6850 + b_6855), i_6853);
                b_6855 = b_6855 + 1;
            }
            a_6854 = a_6854 + 1;
        }
    }

    fn f_p1_984_1(&self, x_6846: f64, y_6847: f64, i_6848: f64) {
        let mut x_2_10362: f64 = f64::NAN;
        x_2_10362 = self.f_wrap_950_1(x_6846, 360);;
        if ((y_6847 >= 0.0) && (y_6847 < 44.0)) {
            self.g_S1_6435.r().setf(((x_2_10362 * 44.0) + y_6847), i_6848);;
        }
    }

    fn f_b1_985_1(&self, x_6849: f64, y_6850: f64, w_6851: f64, h_6852: f64, i_6853: f64) {
        let mut a_6854: i64 = 0;
        let mut b_6855: i64 = 0;
        a_6854 = 0;
        'l1: while ((a_6854 as f64) < w_6851) {
            b_6855 = 0;
            'l2: while ((b_6855 as f64) < h_6852) {
                self.f_p1_984_1((x_6849 + (a_6854 as f64)), (y_6850 + (b_6855 as f64)), i_6853);
                b_6855 = b_6855 + 1;
            }
            a_6854 = a_6854 + 1;
        }
    }

    fn f_b1_985_2(&self, x_6849: f64, y_6850: f64, w_6851: i64, h_6852: f64, i_6853: f64) {
        let mut a_6854: i64 = 0;
        let mut b_6855: i64 = 0;
        a_6854 = 0;
        'l1: while (a_6854 < w_6851) {
            b_6855 = 0;
            'l2: while ((b_6855 as f64) < h_6852) {
                self.f_p1_984_1((x_6849 + (a_6854 as f64)), (y_6850 + (b_6855 as f64)), i_6853);
                b_6855 = b_6855 + 1;
            }
            a_6854 = a_6854 + 1;
        }
    }

    fn f_lerp_937_1(&self, a_6594: i64, b_6595: i64, t_6596: f64) -> f64 {
        return ((a_6594 as f64) + (((b_6595 - a_6594) as f64) * t_6596));
    }

    fn f_funY_989_0(&self, x_6868: i64) -> i64 {
        return i64f(m::round(self.f_lerp_937_1((40 - 22), (40 - 5), (((x_6868 - 128) as f64) / 31.0))));
    }

    fn f_bake1_987(&self) {
        let mut x_6857: i64 = 0;
        let mut y_6858: i64 = 0;
        let mut h_6859: i64 = 0;
        let mut r_6860: i64 = 0;
        let mut n_6861: i64 = 0;
        let mut w_6862: i64 = 0;
        let mut a_6863: i64 = 0;
        let mut c_6864: Arr<f64> = <Arr<f64>>::u();
        let mut q_6865: i64 = 0;
        let mut hh_6866: i64 = 0;
        let mut x_2_10365: i64 = 0;
        let mut x_3_10366: i64 = 0;
        let mut x_4_10367: i64 = 0;
        let mut h_3_10369: f64 = f64::NAN;
        let mut y_3_10371: i64 = 0;
        let mut y_4_10372: i64 = 0;
        let mut y_5_10373: i64 = 0;
        n_6861 = 0;
        self.g_S1_6435.set(Ta::<u16>::new(((360 * 44) as f64)));;
        x_6857 = 0;;
        'l1: while (x_6857 < 360) {
            'c1: {
                h_6859 = i64f(m::round(self.f_far1_986_0(x_6857)));;
                if (h_6859 < 1) {
                    break 'c1;
                }
                y_6858 = (40 - h_6859);;
                'l2: while (y_6858 < 40) {
                    self.f_p1_984_0(x_6857, y_6858, self.f_m_957_0(&(if (y_6858 < ((40 - h_6859) + 2)) { Arr::of(vec![128.0, 200.0, 152.0]) } else { Arr::of(vec![100.0, 176.0, 140.0]) }), ((if (y_6858 < ((40 - h_6859) + 2)) { 2 } else { 6 }) as f64), (((y_6858 - 40) + h_6859) as f64)));
                    y_6858 = y_6858 + 1;
                }
                self.f_p1_984_0(x_6857, (40 - 1), self.f_m_957_0(&Arr::of(vec![240.0, 220.0, 196.0]), f64::NAN, f64::NAN));
            }
            x_6857 = x_6857 + 1;
        }
        r_6860 = 0;;
        'l3: while (r_6860 < 6) {
            x_2_10365 = (22 + r_6860);;
            'l4: while (x_2_10365 < 276) {
                'c4: {
                    n_6861 = n_6861 + 1;
                    w_6862 = (3 + i64f(m::floor((self.f_hsh_938_1(((n_6861 as f64) * 3.3)) * 4.0))));;
                    h_3_10369 = self.f_far1_986_1(((x_2_10365 as f64) + ((w_6862 as f64) / 2.0)));;
                    y_3_10371 = (40 - i64f(m::round((h_3_10369 * (0.86 - ((r_6860 as f64) * 0.15))))));;
                    if (((h_3_10369 < 5.0) || (y_3_10371 > (40 - 3))) || (self.f_hsh_938_1(((n_6861 as f64) * 1.7)) < (if (r_6860 < 2) { 0.5 } else { 0.22 }))) {
                        break 'c4;
                    }
                    hh_6866 = (3 + i64f(m::floor((self.f_hsh_938_0((n_6861 * 7)) * 2.0))));;
                    c_6864 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![252.0, 240.0, 220.0]), Arr::of(vec![248.0, 216.0, 160.0]), Arr::of(vec![244.0, 180.0, 164.0]), Arr::of(vec![252.0, 250.0, 244.0]), Arr::of(vec![200.0, 220.0, 228.0])])).get(i64f(m::floor((self.f_hsh_938_1(((n_6861 as f64) * 2.1)) * 5.0))));;
                    self.f_b1_985_0(x_2_10365, y_3_10371, w_6862, hh_6866, self.f_m_957_0(&c_6864, f64::NAN, f64::NAN));
                    self.f_b1_985_0(x_2_10365, y_3_10371, 1, hh_6866, self.f_m_957_0(&c_6864, 4.0, f64::NAN));
                    self.f_b1_985_0(x_2_10365, (y_3_10371 - 1), w_6862, 1, self.f_m_957_0(&Arr::of(vec![232.0, 128.0, 104.0]), 2.0, 0.0));
                    if (w_6862 > 3) {
                        self.f_p1_984_0(((x_2_10365 + 1) + (n_6861 % 2)), (y_3_10371 + 1), self.f_m_957_0(&Arr::of(vec![140.0, 176.0, 204.0]), 1.0, ((n_6861 % 6) as f64)));
                    }
                }
                x_2_10365 = (x_2_10365 + w_6862);;
            }
            r_6860 = r_6860 + 1;
        }
        y_4_10372 = (40 - 30);;
        a_6863 = 74;;
        'l5: while (a_6863 < 118) {
            self.f_b1_985_0(a_6863, (y_4_10372 - (if (self.f_wrap_950_0(a_6863, 4) < 2.0) { 1 } else { 0 })), 1, 6, self.f_m_957_0(&Arr::of(vec![240.0, 216.0, 184.0]), f64::NAN, f64::NAN));
            a_6863 = a_6863 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[72.0, 5.0, 8.0], [86.0, 7.0, 11.0], [100.0, 5.0, 9.0], [114.0, 5.0, 7.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut e_6867: [f64; 3] = b0_;         self.f_b1_985_1(e_6867[0], (((y_4_10372 + 5) as f64) - e_6867[2]), e_6867[1], e_6867[2], self.f_m_957_0(&Arr::of(vec![248.0, 228.0, 196.0]), f64::NAN, f64::NAN));
        self.f_b1_985_2(e_6867[0], (((y_4_10372 + 5) as f64) - e_6867[2]), 1, e_6867[2], self.f_m_957_0(&Arr::of(vec![248.0, 228.0, 196.0]), 4.0, f64::NAN));
        self.f_b1_985_2(((e_6867[0] + e_6867[1]) - 1.0), (((y_4_10372 + 5) as f64) - e_6867[2]), 1, e_6867[2], self.f_m_957_0(&Arr::of(vec![216.0, 188.0, 176.0]), f64::NAN, f64::NAN));
        q_6865 = 0;;
        'l6: while ((q_6865 as f64) < e_6867[1]) {
            self.f_p1_984_1((e_6867[0] + (q_6865 as f64)), (((y_4_10372 + 4) as f64) - e_6867[2]), self.f_m_957_0(&Arr::of(vec![248.0, 228.0, 196.0]), 2.0, 0.0));
            q_6865 = (q_6865 + 2);;
        }
        self.f_p1_984_1((e_6867[0] + 2.0), (((y_4_10372 + 7) as f64) - e_6867[2]), self.f_m_957_0(&Arr::of(vec![140.0, 176.0, 204.0]), 1.0, 1.0));
 });
        x_3_10366 = 128;;
        'l7: while (x_3_10366 < 160) {
            y_5_10373 = self.f_funY_989_0(x_3_10366);;
            self.f_b1_985_0(x_3_10366, y_5_10373, 1, 3, self.f_m_957_0(&Arr::of(vec![240.0, 212.0, 184.0]), f64::NAN, f64::NAN));
            self.f_p1_984_0(x_3_10366, (y_5_10373 + 1), self.f_m_957_0(&Arr::of(vec![168.0, 124.0, 128.0]), f64::NAN, f64::NAN));
            x_3_10366 = x_3_10366 + 1;
        }
        self.f_b1_985_0(125, (self.f_funY_989_0(128) - 3), 5, 5, self.f_m_957_0(&Arr::of(vec![248.0, 208.0, 96.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(124, (self.f_funY_989_0(128) - 4), 7, 1, self.f_m_957_0(&Arr::of(vec![220.0, 108.0, 88.0]), 2.0, 0.0));
        self.f_b1_985_0(159, (self.f_funY_989_0(159) - 3), 6, 5, self.f_m_957_0(&Arr::of(vec![248.0, 208.0, 96.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(158, (self.f_funY_989_0(159) - 4), 8, 1, self.f_m_957_0(&Arr::of(vec![220.0, 108.0, 88.0]), 2.0, 0.0));
        x_4_10367 = 288;;
        'l8: while (x_4_10367 < 344) {
            self.f_b1_985_0(x_4_10367, (40 - 3), 1, 3, self.f_m_957_0(&(if ((x_4_10367 % 7) != 0) { Arr::of(vec![224.0, 204.0, 196.0]) } else { Arr::of(vec![200.0, 180.0, 180.0]) }), f64::NAN, f64::NAN));
            self.f_p1_984_0(x_4_10367, (40 - 4), self.f_m_957_0(&Arr::of(vec![255.0, 244.0, 228.0]), 2.0, 0.0));
            x_4_10367 = x_4_10367 + 1;
        }
        self.f_b1_985_0(291, (40 - 13), 4, 10, self.f_m_957_0(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(291, (40 - 10), 4, 2, self.f_m_957_0(&Arr::of(vec![236.0, 92.0, 92.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(291, (40 - 6), 4, 2, self.f_m_957_0(&Arr::of(vec![236.0, 92.0, 92.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(290, (40 - 14), 6, 1, self.f_m_957_0(&Arr::of(vec![92.0, 124.0, 160.0]), f64::NAN, f64::NAN));
        self.f_b1_985_0(291, (40 - 16), 4, 2, self.f_m_957_0(&Arr::of(vec![255.0, 232.0, 160.0]), 1.0, 0.0));
        self.f_b1_985_0(292, (40 - 17), 2, 1, self.f_m_957_0(&Arr::of(vec![236.0, 92.0, 92.0]), 2.0, 0.0));
    }

    fn f_p_991(&self, x_6874: f64, y_6875: i64, i_6876: f64) {
        let mut x_2_10385: f64 = f64::NAN;
        x_2_10385 = self.f_wrap_950_1(x_6874, 180);;
        if ((y_6875 >= 0) && (y_6875 < 16)) {
            self.g_S0_6437.r().setf(((x_2_10385 * 16.0) + (y_6875 as f64)), i_6876);;
        }
    }

    fn f_bake0_990(&self) {
        let mut x_6869: i64 = 0;
        let mut h_6870: i64 = 0;
        let mut y_6871: i64 = 0;
        let mut a_6872: f64 = f64::NAN;
        let mut x_2_10378: i64 = 0;
        let mut h_3_10380: i64 = 0;
        let mut y_3_10382: i64 = 0;
        let mut y_4_10383: i64 = 0;
        self.g_S0_6437.set(Ta::<u16>::new(((180 * 16) as f64)));;
        x_6869 = 0;;
        'l1: while (x_6869 < 180) {
            h_6870 = i64f(m::round(m::max(1.5, ((2.0 + (4.0 * self.f_n1_948_0(((x_6869 as f64) / 22.5), 7))) + (1.2 * self.f_n1_948_0(((x_6869 as f64) / 6.0), 8))))));;
            if ((x_6869 > 92) && (x_6869 < 160)) {
                h_6870 = h_6870.min((1 + i64f(m::round(((0.max(((x_6869 - 126).abs() - 28)) as f64) / 2.0)))));;
            }
            y_6871 = (16 - h_6870);;
            'l2: while (y_6871 < 16) {
                self.f_p_991((x_6869 as f64), y_6871, self.f_m_957_0(&Arr::of(vec![136.0, 184.0, 184.0]), 6.0, f64::NAN));
                y_6871 = y_6871 + 1;
            }
            x_6869 = x_6869 + 1;
        }
        x_2_10378 = 90;;
        'l3: while (x_2_10378 < 163) {
            self.f_p_991((x_2_10378 as f64), 11, self.f_m_957_0(&Arr::of(vec![232.0, 112.0, 100.0]), f64::NAN, f64::NAN));
            a_6872 = (if (x_2_10378 < 109) { (((x_2_10378 - 90) as f64) / 19.0) } else { (if (x_2_10378 > 143) { (((162 - x_2_10378) as f64) / 19.0) } else { m::sq((((x_2_10378 - 126).abs() as f64) / 17.0)) }) });;
            y_3_10382 = i64f(m::round((10.0 - (8.0 * a_6872))));;
            self.f_p_991((x_2_10378 as f64), y_3_10382, self.f_m_957_0(&Arr::of(vec![232.0, 112.0, 100.0]), f64::NAN, f64::NAN));
            if ((x_2_10378 % 4) == 1) {
                h_3_10380 = y_3_10382;;
                'l4: while (h_3_10380 < 11) {
                    self.f_p_991((x_2_10378 as f64), h_3_10380, self.f_m_957_0(&Arr::of(vec![228.0, 164.0, 156.0]), f64::NAN, f64::NAN));
                    h_3_10380 = (h_3_10380 + 1);;
                }
            }
            x_2_10378 = x_2_10378 + 1;
        }
        Arr::of([109.0, 143.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut q_6877: f64 = b0_;         y_4_10383 = 1;;
        'l5: while (y_4_10383 < 16) {
            self.f_p_991(q_6877, y_4_10383, self.f_m_957_0(&Arr::of(vec![220.0, 92.0, 84.0]), f64::NAN, f64::NAN));
            self.f_p_991((q_6877 + 1.0), y_4_10383, self.f_m_957_0(&Arr::of(vec![220.0, 92.0, 84.0]), f64::NAN, f64::NAN));
            y_4_10383 = y_4_10383 + 1;
        }
 });
    }

    fn f_k__993(&self, col_6878: &Arr<f64>, k_6879: Sym) -> f64 {
        let mut n_6880: Sym = Sym(0);
        n_6880 = self.st.cat(self.st.hex(&col_6878.clone().arr3()), { let t0 = k_6879; if t0.some() { t0 } else { Sym(1) } });
        if tr(self.g_TI_6454.get((n_6880.0 as f64))) {
            return self.g_TI_6454.get((n_6880.0 as f64));
        }
        let _ = self.g_TL_6455.push(R::new(S13 { _0_: JC::new(col_6878.clone()), _1_: Cell::new({ let t1 = k_6879; if t1.some() { t1 } else { Sym(1) } }) }));
        return { let t2 = n_6880; let t3 = ((self.g_TL_6455.len() - 1) as f64); self.g_TI_6454.set((t2.0 as f64), t3); t3 };
    }

    fn f_r_995(&self, x0_6886: f64, y0_6887: f64, x1_6888: f64, y1_6889: f64, i_6890: f64, B_6881: &Ta<u8>) {
        let mut y_6891: i64 = 0;
        let mut x_6892: i64 = 0;
        y_6891 = i64f(m::round(((y0_6887 + 32.0) * 4.0)));
        'l1: while (y_6891 < i64f(m::round(((y1_6889 + 32.0) * 4.0)))) {
            x_6892 = i64f(m::round(((x0_6886 + 28.0) * 4.0)));
            'l2: while (x_6892 < i64f(m::round(((x1_6888 + 28.0) * 4.0)))) {
                if ((((x_6892 >= 0) && (x_6892 < 224)) && (y_6891 >= 0)) && (y_6891 < 132)) {
                    B_6881.set(((y_6891 * 224) + x_6892), i_6890);;
                }
                x_6892 = x_6892 + 1;
            }
            y_6891 = y_6891 + 1;
        }
    }

    fn f_seat_996(&self, x_6893: f64, B_6881: &Ta<u8>) {
        self.f_r_995(x_6893, -17.0, (x_6893 + 2.0), -15.0, self.f_k__993(&Arr::of(vec![204.0, 140.0, 96.0]), Sym(107)), &B_6881);
        self.f_r_995(x_6893, (-17.5), (x_6893 + 2.0), -17.0, self.f_k__993(&Arr::of(vec![240.0, 192.0, 128.0]), Sym(107)), &B_6881);
    }

    fn f_trams_994(&self) {
        let mut B_6881: Ta<u8> = <Ta<u8>>::u();
        let mut i_6882: i64 = 0;
        let mut x_6883: i64 = 0;
        let mut i_2_10386: i64 = 0;
        let mut i_3_10387: i64 = 0;
        let mut x_3_10389: f64 = f64::NAN;
        let mut x_4_10390: f64 = f64::NAN;
        B_6881 = { let a_ = Ta::<u8>::new(((224 * 132) as f64)); self.g_TA_6452.set(a_.clone()); a_ };;
        self.f_r_995(-14.0, -6.0, 14.0, -3.0, self.f_k__993(&Arr::of(vec![92.0, 88.0, 120.0]), Sym(0)), &B_6881);
        self.f_r_995(-12.0, -5.0, 12.0, -4.0, self.f_k__993(&Arr::of(vec![132.0, 124.0, 152.0]), Sym(0)), &B_6881);
        self.f_r_995(-26.0, -5.0, -20.0, -4.0, self.f_k__993(&Arr::of(vec![108.0, 100.0, 132.0]), Sym(0)), &B_6881);
        self.f_r_995(20.0, -5.0, 26.0, -4.0, self.f_k__993(&Arr::of(vec![108.0, 100.0, 132.0]), Sym(0)), &B_6881);
        self.f_r_995(-27.0, -6.0, -25.0, -5.0, self.f_k__993(&Arr::of(vec![108.0, 100.0, 132.0]), Sym(0)), &B_6881);
        self.f_r_995(25.0, -6.0, 27.0, -5.0, self.f_k__993(&Arr::of(vec![108.0, 100.0, 132.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -14.0, 25.0, -5.0, self.f_k__993(&Arr::of(vec![252.0, 196.0, 40.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -7.0, 25.0, -5.0, self.f_k__993(&Arr::of(vec![232.0, 164.0, 36.0]), Sym(0)), &B_6881);
        self.f_r_995(-24.0, -14.0, 24.0, -13.0, self.f_k__993(&Arr::of(vec![255.0, 220.0, 96.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -10.0, 25.0, -9.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 216.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -24.0, 25.0, -14.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 220.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -15.0, 25.0, -14.0, self.f_k__993(&Arr::of(vec![240.0, 220.0, 192.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -23.0, 25.0, -22.0, self.f_k__993(&Arr::of(vec![252.0, 196.0, 40.0]), Sym(0)), &B_6881);
        i_6882 = 0;;
        'l1: while (i_6882 < 5) {
            x_6883 = ((-17) + (i_6882 * 7));;
            self.f_r_995((x_6883 as f64), -22.0, ((x_6883 + 6) as f64), -15.0, self.f_k__993(&Arr::of(vec![168.0, 216.0, 236.0]), Sym(105)), &B_6881);
            self.f_r_995((x_6883 as f64), -22.0, ((x_6883 + 6) as f64), -21.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 204.0]), Sym(110)), &B_6881);
            if ((i_6882 % 2) == 0) {
                self.f_seat_996(((x_6883 as f64) + 0.7), &B_6881);
                self.f_seat_996(((x_6883 as f64) + 3.3), &B_6881);
            } else {
                self.f_r_995(((x_6883 as f64) + 2.6), -21.0, ((x_6883 as f64) + 3.4), -15.0, self.f_k__993(&Arr::of(vec![248.0, 192.0, 64.0]), Sym(107)), &B_6881);
            }
            i_6882 = i_6882 + 1;
        }
        self.f_r_995(-24.0, -22.0, -19.0, -14.0, self.f_k__993(&Arr::of(vec![124.0, 180.0, 212.0]), Sym(101)), &B_6881);
        self.f_r_995(-24.0, -22.0, -22.0, -18.0, self.f_k__993(&Arr::of(vec![216.0, 240.0, 248.0]), Sym(101)), &B_6881);
        self.f_r_995((-18.6), -22.0, -18.0, -6.0, self.f_k__993(&Arr::of(vec![232.0, 164.0, 36.0]), Sym(0)), &B_6881);
        self.f_r_995(19.0, -22.0, 24.0, -7.0, self.f_k__993(&Arr::of(vec![168.0, 216.0, 236.0]), Sym(105)), &B_6881);
        self.f_r_995(19.0, -22.0, 24.0, -21.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 204.0]), Sym(110)), &B_6881);
        self.f_r_995(21.2, -21.0, 22.0, -7.0, self.f_k__993(&Arr::of(vec![248.0, 192.0, 64.0]), Sym(107)), &B_6881);
        self.f_r_995(19.0, -9.0, 24.0, -7.0, self.f_k__993(&Arr::of(vec![200.0, 156.0, 144.0]), Sym(107)), &B_6881);
        self.f_r_995(24.0, -14.0, 25.0, -5.0, self.f_k__993(&Arr::of(vec![232.0, 164.0, 36.0]), Sym(0)), &B_6881);
        self.f_r_995(-26.0, -26.0, 26.0, -24.0, self.f_k__993(&Arr::of(vec![244.0, 240.0, 244.0]), Sym(116)), &B_6881);
        self.f_r_995(-26.0, (-24.4), 26.0, -24.0, self.f_k__993(&Arr::of(vec![200.0, 192.0, 208.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -27.0, 25.0, -26.0, self.f_k__993(&Arr::of(vec![252.0, 252.0, 255.0]), Sym(116)), &B_6881);
        self.f_r_995(-17.0, -29.0, 17.0, -27.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 220.0]), Sym(0)), &B_6881);
        self.f_r_995(-17.0, (-28.2), 17.0, (-27.4), self.f_k__993(&Arr::of(vec![224.0, 220.0, 228.0]), Sym(0)), &B_6881);
        self.f_r_995(-18.0, -30.0, 18.0, -29.0, self.f_k__993(&Arr::of(vec![244.0, 240.0, 244.0]), Sym(116)), &B_6881);
        self.f_r_995(-25.0, -30.0, -18.0, -26.0, self.f_k__993(&Arr::of(vec![232.0, 164.0, 36.0]), Sym(0)), &B_6881);
        self.f_r_995(-24.0, -29.0, -19.0, -27.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 200.0]), Sym(110)), &B_6881);
        self.f_r_995(-27.0, -12.0, -25.0, -9.0, self.f_k__993(&Arr::of(vec![255.0, 248.0, 216.0]), Sym(106)), &B_6881);
        self.f_r_995(25.0, -11.0, 26.0, -9.0, self.f_k__993(&Arr::of(vec![232.0, 80.0, 80.0]), Sym(0)), &B_6881);
        B_6881 = { let a_ = Ta::<u8>::new(((224 * 132) as f64)); self.g_TB_6453.set(a_.clone()); a_ };;
        self.f_r_995(-17.0, -6.0, 17.0, -3.0, self.f_k__993(&Arr::of(vec![92.0, 88.0, 120.0]), Sym(0)), &B_6881);
        self.f_r_995(-28.0, -13.0, 28.0, -5.0, self.f_k__993(&Arr::of(vec![72.0, 176.0, 160.0]), Sym(0)), &B_6881);
        self.f_r_995(-28.0, -7.0, 28.0, -5.0, self.f_k__993(&Arr::of(vec![56.0, 148.0, 140.0]), Sym(0)), &B_6881);
        self.f_r_995(-28.0, -12.0, 28.0, -11.0, self.f_k__993(&Arr::of(vec![248.0, 252.0, 244.0]), Sym(0)), &B_6881);
        self.f_r_995(-28.0, -23.0, 28.0, -13.0, self.f_k__993(&Arr::of(vec![248.0, 252.0, 244.0]), Sym(0)), &B_6881);
        i_2_10386 = 0;;
        'l2: while (i_2_10386 < 4) {
            x_3_10389 = (-18.0 + ((i_2_10386 as f64) * 9.5));;
            self.f_r_995(x_3_10389, -21.0, (x_3_10389 + 7.5), -14.0, self.f_k__993(&Arr::of(vec![168.0, 216.0, 236.0]), Sym(105)), &B_6881);
            self.f_r_995(x_3_10389, -21.0, (x_3_10389 + 7.5), -20.0, self.f_k__993(&Arr::of(vec![255.0, 244.0, 204.0]), Sym(110)), &B_6881);
            self.f_r_995((x_3_10389 + 1.0), -16.0, (x_3_10389 + 3.0), -14.0, self.f_k__993(&Arr::of(vec![124.0, 152.0, 200.0]), Sym(107)), &B_6881);
            self.f_r_995((x_3_10389 + 4.5), -16.0, (x_3_10389 + 6.5), -14.0, self.f_k__993(&Arr::of(vec![124.0, 152.0, 200.0]), Sym(107)), &B_6881);
            i_2_10386 = i_2_10386 + 1;
        }
        self.f_r_995(-27.0, -21.0, -20.0, -14.0, self.f_k__993(&Arr::of(vec![168.0, 216.0, 236.0]), Sym(105)), &B_6881);
        self.f_r_995(20.5, -21.0, 27.0, -13.0, self.f_k__993(&Arr::of(vec![124.0, 180.0, 212.0]), Sym(101)), &B_6881);
        self.f_r_995(20.5, -21.0, 23.0, -17.0, self.f_k__993(&Arr::of(vec![216.0, 240.0, 248.0]), Sym(101)), &B_6881);
        self.f_r_995(-27.0, -24.0, 27.0, -23.0, self.f_k__993(&Arr::of(vec![72.0, 176.0, 160.0]), Sym(0)), &B_6881);
        self.f_r_995(-25.0, -26.0, 25.0, -24.0, self.f_k__993(&Arr::of(vec![220.0, 228.0, 236.0]), Sym(116)), &B_6881);
        self.f_r_995(-21.0, -27.0, 21.0, -26.0, self.f_k__993(&Arr::of(vec![236.0, 244.0, 248.0]), Sym(116)), &B_6881);
        self.f_r_995(27.0, -11.0, 28.0, -8.0, self.f_k__993(&Arr::of(vec![255.0, 248.0, 216.0]), Sym(106)), &B_6881);
        self.f_r_995(-28.0, -10.0, -27.0, -8.0, self.f_k__993(&Arr::of(vec![232.0, 80.0, 80.0]), Sym(0)), &B_6881);
        i_3_10387 = 0;;
        'l3: while (i_3_10387 < 6) {
            x_4_10390 = 0.0;;
            'l4: while (x_4_10390 < ((6 - (i_3_10387 * 1)) as f64)) {
                x_4_10390 = (x_4_10390 + 0.25);;
            }
            i_3_10387 = i_3_10387 + 1;
        }
        self.g_PO_6456.set(Ta::<f64>::new(((3 * 80) as f64)));;
    }

    fn f_mk_998(&self, w_6895: f64, h_6896: f64, a_6897: f64, b_6898: f64, c_6899: f64, dots_6900: f64, sd_6901: f64) -> Arr<Ta<u16>> {
        let mut g_6902: Arr<Ta<u16>> = <Arr<Ta<u16>>>::u();
        let mut x_6903: i64 = 0;
        let mut y_6904: i64 = 0;
        let mut t_6905: i64 = 0;
        let mut u_6906: f64 = f64::NAN;
        let mut k_6907: f64 = f64::NAN;
        let mut v_6908: i64 = 0;
        let mut y_2_10392: i64 = 0;
        g_6902 = Arr::<Ta<u16>>::of(vec![]);
        y_6904 = 0;;
        'l1: while ((y_6904 as f64) < h_6896) {
            let _ = g_6902.push(Ta::<u16>::new(w_6895));
            y_6904 = y_6904 + 1;
        }
        x_6903 = 0;;
        'l2: while ((x_6903 as f64) < w_6895) {
            u_6906 = (1.0 - m::sq(((((x_6903 as f64) - (w_6895 / 2.0)) + 0.5) / (w_6895 / 2.0))));;
            t_6905 = i64f(m::round(((h_6896 * (0.62 - (0.52 * m::pow(u_6906, 0.55)))) + (3.4 * (self.f_n1_948_1(((x_6903 as f64) / 2.1), sd_6901) - 0.45)))));;
            v_6908 = i64f(m::round(((h_6896 * (0.66 + (0.3 * m::pow(u_6906, 0.5)))) + (3.6 * (self.f_n1_948_1(((x_6903 as f64) / 1.7), (sd_6901 + 1.0)) - 0.6)))));;
            y_2_10392 = 0.max(t_6905);;
            'l3: while ((y_2_10392 as f64) < m::min(h_6896, (v_6908 as f64))) {
                k_6907 = (if (((y_2_10392 - t_6905) as f64) < (2.0 + (2.4 * self.f_n1_948_1(((x_6903 as f64) / 2.6), (sd_6901 + 2.0))))) { a_6897 } else { (if ((y_2_10392 as f64) > (((v_6908 - 1) as f64) - ((h_6896 * 0.24) * (0.5 + self.f_n1_948_1(((x_6903 as f64) / 3.0), (sd_6901 + 3.0)))))) { c_6899 } else { b_6898 }) });;
                { let t0 = g_6902.get(y_2_10392); let t1 = x_6903; let t2 = (if (((y_2_10392 - t_6905) < 4) && (((y_2_10392 - t_6905) < 2) || (k_6907 == a_6897))) { self.f_m_957_0(&self.g_PAL_6394.atf(k_6907).n_.get(), 2.0, ((y_2_10392 - t_6905) as f64)) } else { k_6907 }); t0.set(t1, t2); };
                if ((((tr(dots_6900) && ((y_2_10392 - t_6905) > 2)) && (self.f_hsh_938_1(((((x_6903 as f64) * 3.1) + ((y_2_10392 as f64) * 7.7)) + sd_6901)) > 0.86)) && !((x_6903 != 0) && ((g_6902.at(y_2_10392).geti((x_6903 - 1)) as f64) == dots_6900))) && !((y_2_10392 != 0) && ((g_6902.at((y_2_10392 - 1)).geti(x_6903) as f64) == dots_6900))) {
                    g_6902.at(y_2_10392).set(x_6903, dots_6900);;
                }
                y_2_10392 = y_2_10392 + 1;
            }
            x_6903 = x_6903 + 1;
        }
        return g_6902.clone();
    }

    fn f_crowns_997(&self) {
        {  let t0 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<Ta<u16>> { let mut i_6909: f64 = b0_;         return self.f_mk_998((15.0 + i_6909), 12.0, self.f_m_957_0(&Arr::of(vec![124.0, 204.0, 136.0]), 6.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![84.0, 176.0, 120.0]), 6.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![64.0, 148.0, 108.0]), 6.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![255.0, 156.0, 56.0]), 7.0, f64::NAN), (11.0 + (i_6909 * 5.0)));
 }); self.g_CR_6459.d[0].set(t0); };
        {  let t1 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<Ta<u16>> { let mut i_6910: f64 = b0_;         return self.f_mk_998(40.0, (21.0 + i_6910), self.f_m_957_0(&Arr::of(vec![216.0, 168.0, 244.0]), 7.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![180.0, 132.0, 228.0]), 7.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![148.0, 104.0, 204.0]), 7.0, f64::NAN), 0.0, (31.0 + (i_6910 * 5.0)));
 }); self.g_CR_6459.d[1].set(t1); };
        {  let t2 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<Ta<u16>> { let mut i_6911: f64 = b0_;         return self.f_mk_998(44.0, (20.0 + i_6911), self.f_m_957_0(&Arr::of(vec![228.0, 184.0, 252.0]), 7.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![192.0, 144.0, 236.0]), 7.0, f64::NAN), self.f_m_957_0(&Arr::of(vec![160.0, 116.0, 216.0]), 7.0, f64::NAN), 0.0, (51.0 + (i_6911 * 5.0)));
 }); self.g_CR_6459.d[2].set(t2); };
    }

    fn f_build_952(&self) {
        let mut K_6680: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_6681: i64 = 0;
        let mut k_6682: i64 = 0;
        let mut u_6683: f64 = f64::NAN;
        let mut d_6684: f64 = f64::NAN;
        let mut v_6685: f64 = f64::NAN;
        let mut sl_6686: Ta<f64> = <Ta<f64>>::u();
        let mut h_6687: Ta<f64> = <Ta<f64>>::u();
        let mut f_6688: f64 = f64::NAN;
        let mut i_2_10266: i64 = 0;
        let mut i_3_10267: i64 = 0;
        let mut i_4_10268: i64 = 0;
        K_6680 = Arr::<[f64; 2]>::of(vec![[0.0, 0.0], [190.0, 0.0], [270.0, 0.27], [730.0, 0.27], [800.0, 0.0], [880.0, 0.0], [950.0, 0.28], [1270.0, 0.28], [1350.0, 0.0], [1560.0, 0.0], [1640.0, (-0.26)], [1960.0, (-0.26)], [2030.0, 0.0], [2230.0, 0.0], [2310.0, (-0.27)], [2720.0, (-0.27)], [2800.0, 0.0], [2880.0, 0.0]]);
        d_6684 = 0.0;
        v_6685 = 0.0;
        sl_6686 = Ta::<f64>::new(2880.0);
        h_6687 = Ta::<f64>::new(((2880 + 1) as f64));
        i_6681 = 0;;
        'l1: while (i_6681 < 2880) {
            k_6682 = 1;;
            'l2: while ((k_6682 < (K_6680.len() - 1)) && ((i_6681 as f64) >= K_6680.at(k_6682)[0])) {
                k_6682 = k_6682 + 1;
            }
            u_6683 = self.f_sm_947((((i_6681 as f64) - K_6680.at((k_6682 - 1))[0]) / (K_6680.at(k_6682)[0] - K_6680.at((k_6682 - 1))[0])));;
            { let t0 = i_6681; let t1 = self.f_lerp_937_0(K_6680.at((k_6682 - 1))[1], K_6680.at(k_6682)[1], u_6683); sl_6686.set(t0, t1); };
            if (sl_6686.get(i_6681) > 0.0) {
                d_6684 = (d_6684 + sl_6686.get(i_6681));;
            } else {
                v_6685 = (v_6685 - sl_6686.get(i_6681));;
            }
            i_6681 = i_6681 + 1;
        }
        f_6688 = (d_6684 / v_6685);;
        i_2_10266 = 0;;
        'l3: while (i_2_10266 < 2880) {
            h_6687.set((i_2_10266 + 1), (h_6687.get(i_2_10266) + (if (sl_6686.get(i_2_10266) > 0.0) { sl_6686.get(i_2_10266) } else { (sl_6686.get(i_2_10266) * f_6688) })));;
            i_2_10266 = i_2_10266 + 1;
        }
        self.g_HM_6388.set(d_6684);;
        self.g_G_6386.set(Ta::<f64>::new(((2880 + 1) as f64)));;
        self.g_GI_6387.set(Ta::<i32>::new(2880.0));;
        i_3_10267 = 0;;
        'l4: while (i_3_10267 <= 2880) {
            self.g_G_6386.r().set(i_3_10267, (-(h_6687.get((2880 - i_3_10267)))));;
            i_3_10267 = i_3_10267 + 1;
        }
        i_4_10268 = 0;;
        'l5: while (i_4_10268 < 2880) {
            self.g_GI_6387.r().seti(i_4_10268, i64f(m::round(self.g_G_6386.r().get(i_4_10268))));;
            i_4_10268 = i_4_10268 + 1;
        }
        self.f_bake3_975();
        self.f_bake2_982();
        self.f_bake1_987();
        self.f_bake0_990();
        self.f_trams_994();
        self.f_crowns_997();
    }

    fn f_fresh_1074(&self, pg_7566: Sym, hr_7567: f64) -> R<S5> {
        let mut s_7568: R<S5> = <R<S5>>::u();
        let mut i_7569: i64 = 0;
        let mut n_7570: Sym = Sym(0);
        s_7568 = { let t0: R<S15> = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S16> = R::new(S16 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t3: Sym = pg_7566; let t4: f64 = 99.0; let t5: f64 = ((2880.0 - vgf(&self.g_OPEN_6382.dg(pg_7566), hr_7567)) + 0.001); let t6: f64 = (self.g_SC_6380.dg(pg_7566).v_.get() + 1e-9); let t7: f64 = 1e-9; let t8: f64 = 0.0; let t9: f64 = 1e-9; let t10: f64 = 1e-9; let t11: NMap<f64> = <NMap<f64>>::of(); let t12: f64 = 0.0; let t13: f64 = 1e-9; let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 2.5; let t17: f64 = 1e-9; let t18: f64 = 0.0; let t19: f64 = 60.0; let t20: f64 = 0.0; let t21: f64 = 0.0; let t22: f64 = 0.0; let t23: f64 = 0.0; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = 0.0; let t28: f64 = 0.0; let t29: f64 = 0.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 1e-9; let t34: f64 = 1e-9; let t35: f64 = 0.0; let t36: f64 = 1.6; let t37: f64 = 1e-9; let t38: f64 = 2.01; let t39: f64 = 1000000000.0; let t40: f64 = (2.01 + (13.0 * self.f_hsh_938_1(((({ let x_ = pg_7566; self.g_PN_6381.index_by(|y| *y == x_) } * 3) as f64) + hr_7567)))); let t41: f64 = 1e-9; let t42: f64 = 9.01; let t43: f64 = 7.01; let t44: f64 = 1e-9; let t45: f64 = 1e-9; R::new(S5 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), m_: JC::new(t11), sfr_: JC::new(<R<S19>>::u()) }) };
        i_7569 = 0;;
        'l1: while (i_7569 < 12) {
            { let t46 = s_7568.w_.get(); let t47 = self.g_PN_6381.get(i_7569); let t48 = { let t49 = s_7568.pr_.get(); let t50 = self.g_PN_6381.get(i_7569); let t51 = ((if (self.g_PN_6381.get(i_7569) == pg_7566) { 1 } else { 0 }) as f64); t49.ds(t50, t51); t51 }; t46.ds(t47, t48); };
            i_7569 = i_7569 + 1;
        }
        s_7568.h_.r().setf(hr_7567, 1.0);;
        let t52 = self.g_CLOUD_6507.clone();
        'l2: for k_ in t52.ord.keys(&[Sym(132), Sym(133), Sym(131), Sym(134)]) {
            let on_ = match k_ { _ => t52.dg(k_).some() };
            if !on_ { continue; }
            n_7570 = k_;
                { let t53 = s_7568.m_.get(); let t54 = n_7570; let t55 = (if (self.st.replace(n_7570, "2", "") == pg_7566) { self.g_CLOUD_6507.dg(n_7570).x_.get() } else { 132.0 }); t53.set((t54.0 as f64), t55); };
        }
        if (pg_7566 == Sym(135)) {
            s_7568.d[2].set(0.0);;
        }
        return s_7568.clone();
    }

    fn f_go_1075_0(&self, k_7571: Sym, to_7572: f64, up_7573: i64, dn_7574: i64, dly_7575: i64, first_7576: bool) -> f64 {
        if first_7576 {
            self.g_S_6464.r().ds(k_7571, to_7572);;
        } else {
            if (self.g_S_6464.r().dg(k_7571) < to_7572) {
                if (self.g_S_6464.r().d[0].get() > (dly_7575 as f64)) {
                    self.g_S_6464.r().ds(k_7571, m::min(to_7572, (self.g_S_6464.r().dg(k_7571) + (self.g_dt_6466.get() / (up_7573 as f64)))));;
                }
            } else {
                self.g_S_6464.r().ds(k_7571, m::max(to_7572, (self.g_S_6464.r().dg(k_7571) - (self.g_dt_6466.get() / (dn_7574 as f64)))));;
            }
        }
        return self.g_S_6464.r().dg(k_7571);
    }

    fn f_go_1075_1(&self, k_7571: Sym, to_7572: f64, up_7573: f64, dn_7574: f64, dly_7575: i64, first_7576: bool) -> f64 {
        if first_7576 {
            self.g_S_6464.r().ds(k_7571, to_7572);;
        } else {
            if (self.g_S_6464.r().dg(k_7571) < to_7572) {
                if (self.g_S_6464.r().d[0].get() > (dly_7575 as f64)) {
                    self.g_S_6464.r().ds(k_7571, m::min(to_7572, (self.g_S_6464.r().dg(k_7571) + (self.g_dt_6466.get() / up_7573))));;
                }
            } else {
                self.g_S_6464.r().ds(k_7571, m::max(to_7572, (self.g_S_6464.r().dg(k_7571) - (self.g_dt_6466.get() / dn_7574))));;
            }
        }
        return self.g_S_6464.r().dg(k_7571);
    }

    fn f_wrap_950_2(&self, v_6675: f64, n_6676: f64) -> f64 {
        return (((v_6675 % n_6676) + n_6676) % n_6676);
    }

    fn f_mixw_1002(&self, f_6912: u16) -> f64 {
        let mut r_6913: f64 = f64::NAN;
        let mut i_6914: i64 = 0;
        let mut v_6915: f64 = f64::NAN;
        r_6913 = 1e-9;
        i_6914 = 0;;
        'l1: while (i_6914 < 12) {
            if tr({ let a_ = self.g_w1_6467.r().dg(self.g_PN_6381.get(i_6914)); v_6915 = a_; a_ }) {
                r_6913 = (r_6913 + (self.call0(f_6912, &(self.g_SC_6380.dg(self.g_PN_6381.get(i_6914)))) * v_6915));;
            }
            i_6914 = i_6914 + 1;
        }
        return r_6913;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_1003(&self, f_6916: &FnV<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6917: f64 = f64::NAN;
        let mut g_6918: f64 = f64::NAN;
        let mut b_6919: f64 = f64::NAN;
        let mut i_6920: i64 = 0;
        let mut j_6921: i64 = 0;
        let mut v_6922: f64 = f64::NAN;
        let mut e_6923: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6924: f64 = f64::NAN;
        let mut hw_6925: [f64; 3] = <[f64; 3]>::u();
        let mut c_6926: Arr<f64> = <Arr<f64>>::u();
        r_6917 = 1e-7;
        g_6918 = 1e-7;
        b_6919 = 1e-7;
        hw_6925 = [self.g_D_6461.get(), self.g_U_6462.get(), self.g_N_6463.get()];
        i_6920 = 0;;
        'l1: while (i_6920 < 12) {
            if tr({ let a_ = self.g_w1_6467.r().dg(self.g_PN_6381.get(i_6920)); v_6922 = a_; a_ }) {
                e_6923 = (f_6916.f())(self, &(self.g_SC_6380.dg(self.g_PN_6381.get(i_6920))));;
                j_6921 = 0;;
                'l2: while (j_6921 < 3) {
                    if tr({ let a_ = (vg(&hw_6925, j_6921) * v_6922); q_6924 = a_; a_ }) {
                        c_6926 = self.f_C_1(&e_6923.get(j_6921));
                        r_6917 = (r_6917 + (c_6926.get(0) * q_6924));;
                        g_6918 = (g_6918 + (c_6926.get(1) * q_6924));;
                        b_6919 = (b_6919 + (c_6926.get(2) * q_6924));;
                    }
                    j_6921 = j_6921 + 1;
                }
            }
            i_6920 = i_6920 + 1;
        }
        return Arr::<f64>::of(vec![r_6917, g_6918, b_6919]);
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

    fn f_make_595(&self, c_3777: &R<S24>) -> R<S19> {
        let mut f_3778: R<S19> = <R<S19>>::u();
        f_3778 = R::new(S19 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(157)) { 1.0 } else { (if (c_3777.size_.get() == Sym(158)) { 0.66 } else { (if (c_3777.size_.get() == Sym(155)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8904: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8904 = (K_3783 - 1);;
        'l2: while (i_2_8904 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8904) * ((i_2_8904 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8904);;
            o_3795.set(i_2_8904, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8904 = i_2_8904 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(159) } };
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
        let mut j_2_8888: i64 = 0;
        let mut f_2_8889: f64 = f64::NAN;
        let mut g_2_8890: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8889 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8890 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8888 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8889)) + (l_g_NZ_3703.get((a_3745 + j_2_8888)) * f_2_8889)) * (1.0 - g_2_8890)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8889)) + (l_g_NZ_3703.get((b_3746 + j_2_8888)) * f_2_8889)) * g_2_8890));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S19>) {
        let mut k_3797: R<S2> = <R<S2>>::u();
        let mut M_3798: R<S1> = <R<S1>>::u();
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
        let mut m_3824: R<S25> = <R<S25>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8907: i64 = 0;
        let mut y_3_8908: i64 = 0;
        let mut y_4_8909: i64 = 0;
        let mut y_5_8910: i64 = 0;
        let mut y_6_8911: i64 = 0;
        let mut x_3_8913: i64 = 0;
        let mut x_4_8914: i64 = 0;
        let mut x_5_8915: i64 = 0;
        let mut d_3_8917: f64 = f64::NAN;
        let mut c_3_8919: i64 = 0;
        let mut c_4_8920: i64 = 0;
        let mut c_5_8921: i64 = 0;
        let mut b_3_8923: f64 = f64::NAN;
        let mut a_3_8925: f64 = f64::NAN;
        let mut a_4_8926: f64 = f64::NAN;
        let mut i_3_8928: i64 = 0;
        let mut i_4_8929: i64 = 0;
        let mut i_5_8930: i64 = 0;
        let mut p_3_8932: i64 = 0;
        let mut p_4_8933: f64 = f64::NAN;
        let mut j_3_8935: i64 = 0;
        let mut j_4_8936: i64 = 0;
        let mut q_3_8938: i64 = 0;
        let mut q_4_8939: f64 = f64::NAN;
        let mut g_3_8941: i64 = 0;
        let mut g_4_8942: f64 = f64::NAN;
        let mut g_5_8943: f64 = f64::NAN;
        let mut g_6_8944: f64 = f64::NAN;
        let mut g_7_8945: f64 = f64::NAN;
        let mut g_8_8946: f64 = f64::NAN;
        let mut e_3_8948: f64 = f64::NAN;
        let mut e_4_8949: R<S26> = <R<S26>>::u();
        let mut hi_3_8952: f64 = f64::NAN;
        let mut lo_3_8954: f64 = f64::NAN;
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
                g_3_8941 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8941, (a_3813 / d_3816));;
                    H_3822.set(g_3_8941, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8941, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8948 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8948 > 1.01) {
            i_3_8928 = 0;;
            'l5: while (i_3_8928 < A_3821.len()) {
                { let t0 = i_3_8928; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8928) - 0.45) * e_3_8948)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8928; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8928) - 0.4) * e_3_8948)), 0, 1); U_3823.set(t2, t3); };
                i_3_8928 = i_3_8928 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S25 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8913 = 0;;
        'l6: while (x_3_8913 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8913; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8913; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8907 = 0;;
            'l7: while (y_2_8907 < h_3806) {
                if (A_3821.get(((((y_2_8907 + 1) * s_3807) + x_3_8913) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8913) < 0) {
                        m_3824.ty_.r().seti(x_3_8913, y_2_8907);;
                    }
                    m_3824.by_.r().seti(x_3_8913, y_2_8907);;
                }
                y_2_8907 = y_2_8907 + 1;
            }
            x_3_8913 = x_3_8913 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8929 = 0;;
        'l8: while (i_4_8929 < 2) {
            c_3_8919 = 0;; y_3_8908 = 1;;
            'l9: while (y_3_8908 <= h_3806) {
                if (A_3821.get(((y_3_8908 * s_3807) + (if (i_4_8929 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8919 = c_3_8919 + 1;
                }
                y_3_8908 = y_3_8908 + 1;
            }
            q_3_8938 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8929; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8919 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8919 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8949 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8938 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8938 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8938 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8938 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8949.clone());
            d_3_8917 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8929 * 40) as f64));;
            x_4_8914 = 0;;
            'l10: while (x_4_8914 < q_3_8938) {
                u_3802 = (((x_4_8914 as f64) + 0.5) / (q_3_8938 as f64));;
                j_3_8935 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8914 as f64) * 1.35)))));;
                if (i_4_8929 != 0) {
                    j_3_8935 = ((w_3805 - 1) - j_3_8935);;
                }
                g_4_8942 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8925 = self.f_cl_590_2((m::pow(g_4_8942, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8914 as f64) * 0.17) / sx_3803) + d_3_8917), 3.0) * 2.0) + self.f_nz_591(((((x_4_8914 as f64) * 0.45) / sx_3803) + d_3_8917), 9.0))))), 0.05, 1);;
                a_4_8926 = (1.0 - ((1.0 - a_3_8925) * m::min(1.0, ((x_4_8914 as f64) / 3.0))));;
                b_3_8923 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8914 as f64) * 0.09) / sx_3803) + d_3_8917), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8909 = (h_3806 - 1);;
                'l11: while (y_4_8909 >= 0) {
                    if (A_3821.get(((((y_4_8909 + 1) * s_3807) + j_3_8935) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8909 as f64);;
                        }
                        lo_3826 = (y_4_8909 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8909 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8909 = y_4_8909 - 1;
                }
                if ((x_4_8914 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8914 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8949.m_.r().set(x_4_8914, (0.85 * m::min(1.0, (((x_4_8914 + 1) as f64) / 4.0))));;
                y_5_8910 = 0;;
                'l12: while (y_5_8910 < h_3806) {
                    'c12: {
                        g_5_8943 = (b_3_8923 + ((((y_5_8910 as f64) + 0.5) - b_3_8923) / (if ((y_5_8910 as f64) < b_3_8923) { a_4_8926 } else { (0.2 + (0.8 * a_4_8926)) })));;
                        p_3_8932 = i64f(m::floor(g_5_8943));;
                        if (((p_3_8932 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8932 > (-5))) {
                            p_3_8932 = 0;;
                        }
                        c_4_8920 = ((y_5_8910 * q_3_8938) + x_4_8914);;
                        if ((p_3_8932 < 0) || (p_3_8932 >= h_3806)) {
                            e_4_8949.k_.r().seti(c_4_8920, 0);;
                            break 'c12;
                        }
                        e_4_8949.p_.r().seti(c_4_8920, ((p_3_8932 * w_3805) + j_3_8935));;
                        g_6_8944 = ((0.5 + (self.f_nz_591((((((x_4_8914 as f64) * 0.1) / sx_3803) + ((y_5_8910 as f64) * 0.05)) + d_3_8917), ((((y_5_8910 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8914 as f64) * 0.31) / sx_3803) + d_3_8917), ((((y_5_8910 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8949.k_.get(); let t15 = c_4_8920; let t16 = self.f_cl_590_1((((g_6_8944 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8932 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8949.k_.get(); let t18 = c_4_8920; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8914 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8945 = self.f_cl_590_1((((p_3_8932 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8949.v_.get(); let t22 = c_4_8920; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8945)) + (0.4 * self.f_nz_591(((((x_4_8914 as f64) * 0.13) / sx_3803) + d_3_8917), ((((y_5_8910 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8929 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8910 = y_5_8910 + 1;
                }
                x_4_8914 = x_4_8914 + 1;
            }
            i_4_8929 = i_4_8929 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8930 = 0;;
        'l13: while (i_5_8930 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8930)) {
                y_6_8911 = 0;;
                'l14: while (y_6_8911 < h_3806) {
                    'c14: {
                        x_5_8915 = 0;;
                        'l15: while ((x_5_8915 < w_3805) && (A_3821.get((((y_6_8911 + 1) * s_3807) + (if (i_5_8930 != 0) { (w_3805 - x_5_8915) } else { (x_5_8915 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8911 * w_3805) + (if (i_5_8930 != 0) { ((w_3805 - 1) - x_5_8915) } else { x_5_8915 })), 1);;
                            x_5_8915 = x_5_8915 + 1;
                        }
                        if (x_5_8915 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8936 = 0;;
                        'l16: while ((j_4_8936 < 26) && ((x_5_8915 + j_4_8936) < w_3805)) {
                            c_5_8921 = (if (i_5_8930 != 0) { (((w_3805 - 1) - x_5_8915) - j_4_8936) } else { (x_5_8915 + j_4_8936) });;
                            g_8_8946 = ((0.45 + (self.f_nz_591(((((c_5_8921 as f64) * 0.09) / sx_3803) + ((i_5_8930 * 40) as f64)), ((((y_6_8911 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8921 as f64) * 0.3) / sx_3803), ((((y_6_8911 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8911 * w_3805) + c_5_8921); let t26 = m::max(m_3824.F_.r().get(((y_6_8911 * w_3805) + c_5_8921)), (1.0 - self.f_cl_590_1((((j_4_8936 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8946, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8911 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8921 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8911 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8936 = j_4_8936 + 1;
                        }
                    }
                    y_6_8911 = y_6_8911 + 1;
                }
            }
            i_5_8930 = i_5_8930 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8933 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8939 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8933) + (((v3_3801 - 0.5) * q_4_8939) * 0.4)));;
        lo_3_8954 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8952 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8954 = { let a_ = f_3796.rest_.get(); hi_3_8952 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8954, hi_3_8952))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S25> = <R<S25>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8955: f64 = f64::NAN;
        let mut p_2_8956: i64 = 0;
        let mut p_3_8957: f64 = f64::NAN;
        let mut p_4_8958: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8959: i64 = 0;
        let mut a_3_8960: f64 = f64::NAN;
        let mut u_2_8961: f64 = f64::NAN;
        let mut u_3_8962: f64 = f64::NAN;
        let mut u_4_8963: f64 = f64::NAN;
        let mut i_3_8965: i64 = 0;
        let mut k_3_8967: f64 = f64::NAN;
        let mut k_4_8968: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8955 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8955 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8955) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8955);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8955);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8955 < 0.004)) {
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
        if ((w_2_8955 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8955 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8959 = 0;;
            'l1: while (a_2_8959 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8959 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8956 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8956 > 0) && ((p_2_8956 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8956) - m_3838.ty_.r().geti(p_2_8956)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8959 = a_2_8959 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8957 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8957) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8957) as f64)) + (((m_3838.by_.r().getif(p_3_8957) - m_3838.ty_.r().getif(p_3_8957)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8960 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8958 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8958 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8965 = 0;;
            'l2: while (i_3_8965 < p_4_8958.len()) {
                'c2: {
                    u_2_8961 = (f_3830.ub_.get() - p_4_8958.at(i_3_8965)[0]);;
                    if (u_2_8961 < 0.0) {
                        break 'c2;
                    }
                    u_3_8962 = ((if (u_2_8961 < 0.07) { (u_2_8961 / 0.07) } else { m::exp(((-(u_2_8961 - 0.07)) * 4.2)) }) * p_4_8958.at(i_3_8965)[1]);;
                    if (u_3_8962 >= a_3_8960) {
                        a_3_8960 = u_3_8962;;
                        {  let t16 = ((if (((i_3_8965 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8965) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8965 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8965 = i_3_8965 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8963 = ((f_3830.ub_.get() - p_4_8958.at(1)[0]) - 0.03);;
                k_3_8967 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8963 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8963 < k_3_8967) { 1.0 } else { m::exp(((-(u_4_8963 - k_3_8967)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8968 = (self.f_cl_590_1(((w_2_8955 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8960 < 0.02) { 1e-9 } else { (a_3_8960 * k_4_8968) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8968)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_weather_1076(&self, pg_7577: Sym, hr_7578: f64, first_7579: bool) {
        let mut i_7580: i64 = 0;
        let mut n_7581: Sym = Sym(0);
        let mut q_7582: f64 = f64::NAN;
        let mut sum_7583: f64 = f64::NAN;
        let mut sf_7584: R<S19> = <R<S19>>::u();
        let mut q_2_10759: f64 = f64::NAN;
        let mut q_3_10760: f64 = f64::NAN;
        let mut q_4_10761: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10762: f64 = f64::NAN;
        let mut q_6_10763: f64 = f64::NAN;
        let mut q_7_10764: f64 = f64::NAN;
        let mut i_2_10765: i64 = 0;
        let mut i_3_10766: i64 = 0;
        let mut i_4_10767: i64 = 0;
        sum_7583 = 1e-9;
        if (self.g_S_6464.r().pg_.get() != pg_7577) {
            if ((((self.g_S_6464.r().pg_.get() == Sym(136)) || (self.g_S_6464.r().pg_.get() == Sym(137))) && (self.g_S_6464.r().d[0].get() > 6.0)) && ((pg_7577 == Sym(130)) || (pg_7577 == Sym(132)))) {
                self.g_S_6464.r().d[9].set(1.0);;
                self.g_S_6464.r().d[10].set(0.0);;
            } else {
                if ((pg_7577 != Sym(130)) && (pg_7577 != Sym(132))) {
                    self.g_S_6464.r().d[9].set(0.0);;
                }
            }
            self.g_S_6464.r().pg_.set(pg_7577);;
            self.g_S_6464.r().d[0].set(0.0);;
        }
        { let t0 = self.g_S_6464.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6466.get()); t0.d[0].set(t2);  };
        self.g_w1_6467.set(self.g_S_6464.r().w_.get());;
        self.g_pr_6468.set(self.g_S_6464.r().pr_.get());;
        q_7582 = (self.g_dt_6466.get() / 10.0);;
        i_7580 = 0;;
        'l1: while (i_7580 < 12) {
            n_7581 = self.g_PN_6381.get(i_7580);;
            self.g_w1_6467.r().ds(n_7581, (if (n_7581 == pg_7577) { m::min(1.0, (self.g_w1_6467.r().dg(n_7581) + q_7582)) } else { m::max(0.0, (self.g_w1_6467.r().dg(n_7581) - q_7582)) }));;
            sum_7583 = (sum_7583 + self.g_w1_6467.r().dg(n_7581));;
            self.g_pr_6468.r().ds(n_7581, (if (n_7581 == pg_7577) { (if (self.g_S_6464.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6468.r().dg(n_7581) + (self.g_dt_6466.get() / 8.0))) } else { self.g_pr_6468.r().dg(n_7581) }) } else { m::max(0.0, (self.g_pr_6468.r().dg(n_7581) - (self.g_dt_6466.get() / 6.0))) }));;
            i_7580 = i_7580 + 1;
        }
        i_2_10765 = 0;;
        'l2: while (i_2_10765 < 12) {
            { let t3 = self.g_w1_6467.get(); let t4 = self.g_PN_6381.get(i_2_10765); let t5 = t3.dg(t4); let t6 = (t5 / sum_7583); t3.ds(t4, t6);  };
            i_2_10765 = i_2_10765 + 1;
        }
        i_3_10766 = 0;;
        'l3: while (i_3_10766 < 3) {
            { let t7 = (self.g_S_6464.r().h_.get()); let t8 = i_3_10766; let t9 = self.f_clamp_936_1((self.g_S_6464.r().h_.r().get(i_3_10766) + ((if ((i_3_10766 as f64) == hr_7578) { self.g_dt_6466.get() } else { (-self.g_dt_6466.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10766 = i_3_10766 + 1;
        }
        q_2_10759 = ((self.g_S_6464.r().h_.r().get(0) + self.g_S_6464.r().h_.r().get(1)) + self.g_S_6464.r().h_.r().get(2));;
        self.g_D_6461.set(self.f_sm_947((self.g_S_6464.r().h_.r().get(0) / q_2_10759)));;
        self.g_U_6462.set(self.f_sm_947((self.g_S_6464.r().h_.r().get(1) / q_2_10759)));;
        self.g_N_6463.set(self.f_sm_947((self.g_S_6464.r().h_.r().get(2) / q_2_10759)));;
        q_3_10760 = ((self.g_D_6461.get() + self.g_U_6462.get()) + self.g_N_6463.get());;
        self.g_D_6461.set((self.g_D_6461.get() / q_3_10760));;
        self.g_U_6462.set((self.g_U_6462.get() / q_3_10760));;
        self.g_N_6463.set((self.g_N_6463.get() / q_3_10760));;
        self.g_cv_6483.set(self.f_go_1075_0(Sym(138), ((if (pg_7577 == Sym(139)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7579));;
        self.g_slu_6484.set(self.f_go_1075_0(Sym(140), ((if (pg_7577 == Sym(141)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7579));;
        self.g_fld_6485.set(self.f_go_1075_0(Sym(142), (if (pg_7577 == Sym(137)) { 1.0 } else { (if (pg_7577 == Sym(143)) { 0.12 } else { 0.0 }) }), 14, 13, 4, first_7579));;
        self.g_wet_6486.set(self.f_go_1075_0(Sym(144), { let t10 = self.g_RAINY_6583.dg(pg_7577); if tr(t10) { t10 } else { 0.0 } }, 10, 15, 4, first_7579));;
        let _ = self.f_go_1075_0(Sym(145), ((if (pg_7577 == Sym(146)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7579);
        let _ = self.f_go_1075_0(Sym(147), (if (pg_7577 == Sym(137)) { 1.0 } else { (if (pg_7577 == Sym(136)) { 0.4 } else { (if (pg_7577 == Sym(143)) { 0.6 } else { 0.0 }) }) }), 12, 12, 5, first_7579);
        let _ = self.f_go_1075_0(Sym(148), ((if (pg_7577 == Sym(139)) { 1 } else { 0 }) as f64), 17, 14, 6, first_7579);
        let _ = self.f_go_1075_0(Sym(149), ((if (pg_7577 == Sym(141)) { 1 } else { 0 }) as f64), 14, 11, 6, first_7579);
        let _ = self.f_go_1075_0(Sym(150), { let t11 = ({ let t12: f64 = 1.0; let t13: f64 = 1.0; let t14: f64 = 1.0; let t15: f64 = 0.5; R::new(S23 { d: [Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15)], x: Default::default() }) }).dg(pg_7577); if tr(t11) { t11 } else { 0.0 } }, 9, 14, 4, first_7579);
        let _ = self.f_go_1075_0(Sym(151), ((if (pg_7577 == Sym(137)) { 1 } else { 0 }) as f64), 9, 7, 6, first_7579);
        let _ = self.f_go_1075_0(Sym(152), ((if (self.g_S_6464.r().d[15].get() > 0.25) { 1 } else { 0 }) as f64), 3, 3, 0, first_7579);
        let _ = self.f_go_1075_1(Sym(153), ((if re_test("rain|downpour|sleet|snow|storm", &self.st.str(pg_7577)) { 1 } else { 0 }) as f64), 1.5, 1.5, 4, first_7579);
        { let t16 = self.g_S_6464.get(); let t17 = self.f_wrap_950_2((self.g_S_6464.r().d[21].get() + (self.g_dt_6466.get() * (if ((pg_7577 == Sym(137)) || (pg_7577 == Sym(143))) { 6.2 } else { 4.4 }))), (2.0 * 3.141592653589793)); t16.d[21].set(t17); };
        self.g_WD_6478.set(self.f_mixw_1002(1077));;
        self.g_chop_6487.set(self.f_clamp_936_0(((self.g_WD_6478.get() - 0.38) * 1.45), 0.0, 1.0));;
        self.g_HZ_6474.set(self.f_mixw_1002(1078));;
        self.g_SUN_6476.set(self.f_mixw_1002(1079));;
        self.g_MOON_6477.set(self.f_mixw_1002(1080));;
        self.g_SK_6469.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut k_7589: f64 = b0_;         return self.f_mixc_1003(&{ let k_7589 = k_7589.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7590: R<S18> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7590.s_.r().at(0).getf(k_7589), e_7590.s_.r().at(1).getf(k_7589), e_7590.s_.r().at(2).getf(k_7589)]);
 } }); FnV::of(r_) });
 }));;
        self.g_WQ_6472.set(self.f_mixc_1003(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7591: R<S18> = a0_.clone();         return e_7591.q_.get();
 } }); FnV::of(r_) }));;
        self.g_AMB_6470.set(self.f_mixc_1003(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7592: R<S18> = a0_.clone();         return e_7592.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6471.set(self.f_mixc_1003(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7593: R<S18> = a0_.clone();         return e_7593.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6473.set(1e-9);;
        i_4_10767 = 0;;
        'l4: while (i_4_10767 < 12) {
            q_4_10761 = (self.g_SC_6380.dg(self.g_PN_6381.get(i_4_10767))).l_.get();;
            self.g_LMP_6473.set((self.g_LMP_6473.get() + (self.g_w1_6467.r().dg(self.g_PN_6381.get(i_4_10767)) * (((q_4_10761[0] * self.g_D_6461.get()) + (q_4_10761[1] * self.g_U_6462.get())) + (q_4_10761[2] * self.g_N_6463.get())))));;
            i_4_10767 = i_4_10767 + 1;
        }
        self.g_NLIT_6482.set(self.f_clamp_936_0((((self.g_U_6462.get() * 0.8) + self.g_N_6463.get()) + ((self.g_D_6461.get() * ((((self.g_w1_6467.r().d[0].get() + self.g_w1_6467.r().d[1].get()) + self.g_w1_6467.r().d[2].get()) + (self.g_w1_6467.r().d[3].get() * 0.8)) + self.g_w1_6467.r().d[4].get())) * 0.6)), 0.0, 1.0));;
        self.g_HZC_6475.set(self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.55));;
        self.g_LC_6479.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6480.set((if (self.g_N_6463.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6481.set(m::max(((self.g_U_6462.get() * self.g_SUN_6476.get()) * 0.95), ((self.g_N_6463.get() * self.g_MOON_6477.get()) * 0.6)));;
        if ((pg_7577 == Sym(143)) || (pg_7577 == Sym(135))) {
            { let t18 = self.g_S_6464.get(); let t19 = t18.d[11].get(); let t20 = (t19 - self.g_dt_6466.get()); t18.d[11].set(t20);  };
            if (self.g_S_6464.r().d[11].get() <= 0.0) {
                { let t21 = self.g_S_6464.get(); let t22 = t21.d[13].get(); let n_ = t22 + 1.0; t21.d[13].set(n_);  };
                { let t23 = self.g_S_6464.get(); let t24 = (5.1 + (self.f_hsh_938_1((self.g_S_6464.r().d[13].get() * 7.0)) * 2.0)); t23.d[11].set(t24); };
                self.g_S_6464.r().d[12].set(0.95);;
            }
        }
        self.g_S_6464.r().d[12].set(m::max(0.0, (self.g_S_6464.r().d[12].get() - self.g_dt_6466.get())));;
        q_5_10762 = (if (self.g_S_6464.r().d[12].get() > 0.6) { ((0.95 - self.g_S_6464.r().d[12].get()) / 0.35) } else { (self.g_S_6464.r().d[12].get() / 0.6) });;
        self.g_fl_6488.set((self.f_sm_947(q_5_10762) * (self.g_w1_6467.r().d[0].get() * 0.35)));;
        sf_7584 = { let t25 = self.g_S_6464.r().sfr_.get(); if t25.some() { t25 } else { { let t26 = self.g_S_6464.get(); let t27 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(154)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(26.0), top_: Cell::new(2.0), base_: Cell::new(19.0), ground_: Cell::new(25.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(156)), free_: Cell::new([30.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(155)) })); t26.sfr_.set(t27.clone()); t27 } } };
        let _ = self.f_step_599(&sf_7584, self.g_w1_6467.r().d[5].get(), self.g_t_6465.get());
        self.g_fl_6488.set(m::max(self.g_fl_6488.get(), sf_7584.flash_.get()));;
        if (self.g_fl_6488.get() > 0.02) {
            { let t28 = self.g_SK_6469.get(); let t29 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6488.get() * 0.4)); t28.set(2, t29); };
            { let t30 = self.g_SK_6469.get(); let t31 = self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6488.get() * 0.14)); t30.set(1, t31); };
        }
        if (self.g_w1_6467.r().d[5].get() > 0.1) {
            self.g_RIA_6481.set(m::max(self.g_RIA_6481.get(), ((self.g_w1_6467.r().d[5].get() * 0.35) * (self.g_U_6462.get() + self.g_N_6463.get()))));;
        }
        { let t32 = self.g_S_6464.get(); let t33 = t32.d[10].get(); let t34 = (t33 + self.g_dt_6466.get()); t32.d[10].set(t34);  };
        q_6_10763 = { let t35 = { let t36 = { let t37 = self.g_S_6464.r().d[9].get(); if tr(t37) { ((self.g_S_6464.r().d[10].get() > 8.0) as i64 as f64) } else { t37 } }; if tr(t36) { ((self.g_S_6464.r().d[10].get() < 85.0) as i64 as f64) } else { t36 } }; if tr(t35) { ((hr_7578 == 0.0) as i64 as f64) } else { t35 } };;
        { let t38 = self.g_S_6464.get(); let t39 = self.f_clamp_936_0((self.g_S_6464.r().d[7].get() + (if tr(q_6_10763) { (self.g_dt_6466.get() / 7.0) } else { ((-self.g_dt_6466.get()) / 10.0) })), 0.0, 1.0); t38.d[7].set(t39); };
        q_7_10764 = { let t40 = { let t41 = self.g_S_6464.r().d[9].get(); if tr(t41) { ((self.g_S_6464.r().d[10].get() < 96.0) as i64 as f64) } else { t41 } }; if tr(t40) { ((hr_7578 == 0.0) as i64 as f64) } else { t40 } };;
        { let t42 = self.g_S_6464.get(); let t43 = self.f_clamp_936_0((self.g_S_6464.r().d[8].get() + (if tr(q_7_10764) { (self.g_dt_6466.get() / 1.5) } else { (if (self.g_S_6464.r().d[7].get() > 0.0) { 0.0 } else { ((-self.g_dt_6466.get()) / 14.0) }) })), 0.0, 1.0); t42.d[8].set(t43); };
    }

    fn f_gy_953_0(&self, x_6689: f64) -> f64 {
        let mut i_6690: i64 = 0;
        let mut x_2_10271: f64 = f64::NAN;
        x_2_10271 = self.f_wrap_950_1(x_6689, 2880);;
        i_6690 = i64f(m::floor(x_2_10271));
        return (self.g_G_6386.r().get(i_6690) + ((self.g_G_6386.r().get((i_6690 + 1)) - self.g_G_6386.r().get(i_6690)) * (x_2_10271 - (i_6690 as f64))));
    }

    fn f_slope_954_0(&self, x_6691: f64) -> f64 {
        return ((self.f_gy_953_0((x_6691 + 3.0)) - self.f_gy_953_0((x_6691 - 3.0))) / 6.0);
    }

    fn f_aim_1086(&self, pg_7594: Sym, first_7595: bool) -> f64 {
        let mut i_7596: i64 = 0;
        let mut d_7597: f64 = f64::NAN;
        let mut b_7598: f64 = f64::NAN;
        let mut s_7599: f64 = f64::NAN;
        b_7598 = 1000000000.0;
        if (pg_7594 != Sym(135)) {
            self.g_S_6464.r().d[4].set(0.0);;
            return (self.g_SC_6380.dg(pg_7594).v_.get() * (1.0 - (0.9 * self.g_SLP_6495.get())));
        }
        if !tr(self.g_S_6464.r().d[4].get()) {
            self.g_S_6464.r().d[4].set(1.0);;
            s_7599 = (2880.0 - self.f_wrap_950_1(self.g_S_6464.r().d[1].get(), 2880));;
            i_7596 = 0;;
            'l1: while (i_7596 < 4) {
                d_7597 = self.f_wrap_950_1((vg(&self.g_STOPS_6383, i_7596) - s_7599), 2880);;
                if first_7595 {
                    d_7597 = (if ((d_7597 > ((2880 - 5) as f64)) || (d_7597 < 5.0)) { 0.0 } else { d_7597 });;
                }
                if (!first_7595 && (d_7597 < (((self.g_S_6464.r().d[2].get() * self.g_S_6464.r().d[2].get()) / 14.0) + 3.0))) {
                    d_7597 = (d_7597 + 2880.0);;
                }
                if (d_7597 < b_7598) {
                    b_7598 = d_7597;;
                }
                i_7596 = i_7596 + 1;
            }
            self.g_S_6464.r().d[3].set(b_7598);;
        }
        return (if (self.g_S_6464.r().d[3].get() > 0.02) { m::max(0.5, m::min(19.5, (m::sqrt((12.0 * self.g_S_6464.r().d[3].get())) + 0.6))) } else { 0.0 });
    }

    fn f_lift_956(&self, s_6693: f64) -> f64 {
        return (50.0 - ((10.0 * self.f_sm_947(((s_6693 - 1950.0) / 110.0))) * (1.0 - self.f_sm_947(((s_6693 - 2200.0) / 130.0)))));
    }

    fn f_drive_1087(&self, pg_7600: Sym, hr_7601: f64, first_7602: bool) {
        let mut q_7603: f64 = f64::NAN;
        let mut a_7604: f64 = f64::NAN;
        let mut k_7605: i64 = 0;
        let mut q_2_10772: f64 = f64::NAN;
        let mut q_3_10773: i64 = 0;
        self.g_SLP_6495.set(self.f_slope_954_0(self.f_wrap_950_1(self.g_S_6464.r().d[1].get(), 2880)));;
        q_7603 = self.f_aim_1086(pg_7600, first_7602);;
        if ((pg_7600 == Sym(141)) && (self.g_S_6464.r().d[0].get() > 9.0)) {
            { let t0 = self.g_S_6464.get(); let t1 = t0.d[33].get(); let t2 = (t1 - self.g_dt_6466.get()); t0.d[33].set(t2);  };
            if (self.g_S_6464.r().d[33].get() < (-1.1)) {
                { let t3 = self.g_S_6464.get(); let t4 = (4.5 + (2.0 * self.f_hsh_938_0(i64f(m::floor(self.g_t_6465.get()))))); t3.d[33].set(t4); };
            }
            k_7605 = (if (self.g_S_6464.r().d[33].get() < 0.0) { 1 } else { 0 });;
        } else {
            k_7605 = 0;;
        }
        { let t5 = self.g_S_6464.get(); let t6 = self.f_clamp_936_0((self.g_S_6464.r().d[32].get() + ((if (k_7605 != 0) { self.g_dt_6466.get() } else { (-self.g_dt_6466.get()) }) / 0.35)), 0.0, 1.0); t5.d[32].set(t6); };
        q_7603 = (q_7603 * (1.0 - (0.55 * self.g_S_6464.r().d[32].get())));;
        { let t7 = self.g_S_6464.get(); let t8 = t7.d[2].get(); let t9 = (t8 + self.f_clamp_936_0((q_7603 - self.g_S_6464.r().d[2].get()), (((-((if tr(self.g_S_6464.r().d[4].get()) { 8 } else { 5 }))) as f64) * self.g_dt_6466.get()), (4.0 * self.g_dt_6466.get()))); t7.d[2].set(t9);  };
        if ((self.g_S_6464.r().d[2].get() < 0.02) && (q_7603 == 0.0)) {
            self.g_S_6464.r().d[2].set(0.0);;
        }
        a_7604 = (self.g_S_6464.r().d[2].get() * self.g_dt_6466.get());;
        if (tr(self.g_S_6464.r().d[4].get()) && !first_7602) {
            a_7604 = m::min(a_7604, self.g_S_6464.r().d[3].get());;
            { let t10 = self.g_S_6464.get(); let t11 = t10.d[3].get(); let t12 = (t11 - a_7604); t10.d[3].set(t12);  };
            if (self.g_S_6464.r().d[3].get() <= 0.02) {
                a_7604 = (a_7604 + self.g_S_6464.r().d[3].get());;
                self.g_S_6464.r().d[3].set(0.0);;
                self.g_S_6464.r().d[2].set(0.0);;
            }
        }
        { let t13 = self.g_S_6464.get(); let t14 = self.f_wrap_950_1((self.g_S_6464.r().d[1].get() - a_7604), 2880); t13.d[1].set(t14); };
        { let t15 = self.g_S_6464.get(); let t16 = self.f_wrap_950_2(((self.g_S_6464.r().d[28].get() - (a_7604 / 3.2)) - ((self.g_S_6464.r().d[32].get() * self.g_dt_6466.get()) * 9.0)), (2.0 * 3.141592653589793)); t15.d[28].set(t16); };
        self.g_VS_6489.set(self.g_S_6464.r().d[1].get());;
        q_2_10772 = (2880.0 - self.g_VS_6489.get());;
        self.g_BASE_6494.set(self.f_lift_956(q_2_10772));;
        self.g_CYF_6492.set((self.f_gy_953_0(self.g_VS_6489.get()) - self.g_BASE_6494.get()));;
        self.g_CY3_6491.set((i64f(m::round(self.g_CYF_6492.get())) as f64));;
        self.g_CX3_6490.set(((i64f(m::round(self.g_VS_6489.get())) - 82) as f64));;
        self.g_HGT_6493.set((-(self.f_gy_953_0(self.g_VS_6489.get()))));;
        { let t17 = self.g_S_6464.get(); let t18 = t17.d[6].get(); let t19 = (t18 + (self.g_dt_6466.get() * (0.5 + (self.g_WD_6478.get() * 3.0)))); t17.d[6].set(t19);  };
        q_3_10773 = (if (self.g_LMP_6473.get() > 0.35) { 1 } else { 0 });;
        { let t20 = self.g_S_6464.get(); let t21 = (if first_7602 { (q_3_10773 as f64) } else { self.f_clamp_936_0((self.g_S_6464.r().d[5].get() + ((if (q_3_10773 != 0) { self.g_dt_6466.get() } else { (-self.g_dt_6466.get()) }) / 0.7)), 0.0, 1.0) }); t20.d[5].set(t21); };
        self.g_S_6464.r().d[29].set(m::max(0.0, (self.g_S_6464.r().d[29].get() - self.g_dt_6466.get())));;
        { let t22 = self.g_S_6464.get(); let t23 = t22.d[31].get(); let t24 = (t23 - ((self.g_dt_6466.get() * self.f_clamp_936_1((self.g_S_6464.r().d[2].get() / 8.0), 0, 1)) * ((1.0 + (2.2 * self.g_chop_6487.get())) + self.g_slu_6484.get()))); t22.d[31].set(t24);  };
        if (self.g_S_6464.r().d[31].get() <= 0.0) {
            { let t25 = self.g_S_6464.get(); let t26 = t25.d[30].get(); let n_ = t26 + 1.0; t25.d[30].set(n_);  };
            { let t27 = self.g_S_6464.get(); let t28 = (2.6 + (3.0 * self.f_hsh_938_1((self.g_S_6464.r().d[30].get() * 3.3)))); t27.d[31].set(t28); };
            self.g_S_6464.r().d[29].set(0.5);;
        }
    }

    fn f_traffic_1088(&self, pg_7606: Sym, hr_7607: f64) {
        let mut n_7608: Sym = Sym(0);
        let mut q_7609: f64 = f64::NAN;
        let mut q_3_10776: f64 = f64::NAN;
        let t0 = self.g_CLOUD_6507.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(132), Sym(133), Sym(131), Sym(134)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            n_7608 = k_;
                q_7609 = self.g_S_6464.r().m_.r().get((n_7608.0 as f64));;
                if (self.st.replace(n_7608, "2", "") == pg_7606) {
                    if (q_7609 > 131.0) {
                        q_7609 = { let t1 = (self.g_S_6464.r().m_.get()); let t2 = n_7608; let t3 = -72.0; t1.set((t2.0 as f64), t3); t3 };;
                    }
                    { let t4 = (self.g_S_6464.r().m_.get()); let t5 = n_7608; let t6 = (q_7609 + self.f_clamp_936_0((self.g_CLOUD_6507.dg(n_7608).x_.get() - q_7609), (-14.0 * self.g_dt_6466.get()), (14.0 * self.g_dt_6466.get()))); t4.set((t5.0 as f64), t6); };
                } else {
                    if (q_7609 < 131.0) {
                        self.g_S_6464.r().m_.r().set((n_7608.0 as f64), (q_7609 + (13.0 * self.g_dt_6466.get())));;
                    }
                }
        }
        if (self.g_S_6464.r().d[34].get() > 100000000.0) {
            { let t7 = self.g_S_6464.get(); let t8 = t7.d[35].get(); let t9 = (t8 - self.g_dt_6466.get()); t7.d[35].set(t9);  };
            if (self.g_S_6464.r().d[35].get() <= 0.0) {
                self.g_S_6464.r().d[34].set(-38.0);;
            }
        } else {
            q_3_10776 = (if (pg_7606 == Sym(135)) { 11.0 } else { ((0.9 * self.g_SC_6380.dg(pg_7606).v_.get()) + 3.0) });;
            { let t10 = self.g_S_6464.get(); let t11 = t10.d[34].get(); let t12 = (t11 + ((self.g_S_6464.r().d[2].get() + q_3_10776) * self.g_dt_6466.get())); t10.d[34].set(t12);  };
            { let t13 = self.g_S_6464.get(); let t14 = self.f_wrap_950_2((self.g_S_6464.r().d[36].get() + ((q_3_10776 * self.g_dt_6466.get()) / 3.2)), (2.0 * 3.141592653589793)); t13.d[36].set(t14); };
            if (self.g_S_6464.r().d[34].get() > ((128 + 38) as f64)) {
                self.g_S_6464.r().d[34].set(1000000000.0);;
                { let t15 = self.g_S_6464.get(); let t16 = (19.0 + (12.0 * self.f_hsh_938_0(i64f(m::floor(self.g_t_6465.get()))))); t15.d[35].set(t16); };
            }
        }
        if (self.g_S_6464.r().d[37].get() < 1.05) {
            { let t17 = self.g_S_6464.get(); let t18 = t17.d[37].get(); let t19 = (t18 + (self.g_dt_6466.get() / 7.5)); t17.d[37].set(t19);  };
        } else {
            if ((self.g_N_6463.get() < 0.3) && re_test("clear|partly|cloudy|windy|lightning", &self.st.str(pg_7606))) {
                { let t20 = self.g_S_6464.get(); let t21 = t20.d[38].get(); let t22 = (t21 - self.g_dt_6466.get()); t20.d[38].set(t22);  };
                if (self.g_S_6464.r().d[38].get() <= 0.0) {
                    self.g_S_6464.r().d[37].set(1e-9);;
                    { let t23 = self.g_S_6464.get(); let t24 = (13.0 + (9.0 * self.f_hsh_938_0(i64f(m::floor((self.g_t_6465.get() * 3.0)))))); t23.d[38].set(t24); };
                }
            }
        }
        { let t25 = self.g_S_6464.get(); let t26 = self.f_wrap_950_1((self.g_S_6464.r().d[14].get() + (11.0 * self.g_dt_6466.get())), 300); t25.d[14].set(t26); };
    }

    fn f_clamp_936_2(&self, v_6591: f64, a_6592: i64, b_6593: f64) -> f64 {
        return (if (v_6591 < (a_6592 as f64)) { (a_6592 as f64) } else { (if (v_6591 > b_6593) { b_6593 } else { v_6591 }) });
    }

    fn f_lerp_937_2(&self, a_6594: f64, b_6595: i64, t_6596: f64) -> f64 {
        return (a_6594 + (((b_6595 as f64) - a_6594) * t_6596));
    }

    fn f_tones_1005(&self, o_6932: &Ta<u8>, z_6933: f64) {
        let mut i_6934: i64 = 0;
        let mut e_6935: R<S10> = <R<S10>>::u();
        let mut k_6936: f64 = f64::NAN;
        let mut r_6937: f64 = f64::NAN;
        let mut g_6938: f64 = f64::NAN;
        let mut b_6939: f64 = f64::NAN;
        let mut q_6940: f64 = f64::NAN;
        let mut f_6941: f64 = f64::NAN;
        let mut haz_6942: f64 = f64::NAN;
        let mut gold_6943: f64 = f64::NAN;
        let mut w_6944: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6945: Arr<f64> = <Arr<f64>>::u();
        let mut ap_6946: [f64; 8] = <[f64; 8]>::u();
        let mut tr_6947: f64 = f64::NAN;
        let mut leaf_6948: f64 = f64::NAN;
        let mut g0_6949: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6950: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_10404: i64 = 0;
        let mut k_2_10406: i64 = 0;
        let mut f_2_10412: f64 = f64::NAN;
        let mut f_3_10413: f64 = f64::NAN;
        let mut f_4_10414: f64 = f64::NAN;
        let mut f_5_10415: f64 = f64::NAN;
        haz_6942 = self.f_clamp_936_2(((self.g_HZ_6474.get() * (0.12 + (0.88 * z_6933))) + (z_6933 * 0.36)), 0, 0.92);
        gold_6943 = (self.g_U_6462.get() * self.g_SUN_6476.get());
        w_6944 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        sn_6945 = self.f_mix_939(&self.g_AMB_6470.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        ap_6946 = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        tr_6947 = self.g_S_6464.r().d[27].get();
        leaf_6948 = (1.0 - (0.1 * self.g_cv_6483.get()));
        g0_6949 = self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.55);
        lt_6950 = Arr::<Arr<f64>>::of(vec![self.f_C_1(&Arr::of(vec![255.0, 216.0, 120.0])), self.f_C_1(&Arr::of(vec![255.0, 192.0, 96.0])), self.f_C_1(&Arr::of(vec![255.0, 232.0, 164.0])), self.f_C_1(&Arr::of(vec![255.0, 176.0, 88.0])), self.f_C_1(&Arr::of(vec![255.0, 220.0, 144.0])), self.f_C_1(&Arr::of(vec![255.0, 204.0, 104.0]))]);
        i_6934 = 0;;
        'l1: while (i_6934 < 4) {
            ap_6946[i_6934 as usize] = (tr_6947 * (0.5 + (0.45 * m::cos(((self.g_t_6465.get() * 5.0) - (((i_6934 as f64) * 3.141592653589793) / 2.0))))));;
            ap_6946[(i_6934 + 4) as usize] = (tr_6947 * (0.35 + (0.35 * m::cos((((self.g_t_6465.get() * 5.0) - (((i_6934 as f64) * 3.141592653589793) / 2.0)) - 0.8)))));;
            i_6934 = i_6934 + 1;
        }
        i_2_10404 = 1;;
        'l2: while (i_2_10404 < self.g_NP_6396.get()) {
            e_6935 = self.g_PAL_6394.get(i_2_10404);;
            k_6936 = e_6935.k_.get();;
            r_6937 = ((e_6935.r_.get() * self.g_AMB_6470.r().get(0)) / 255.0);;
            g_6938 = ((e_6935.g_.get() * self.g_AMB_6470.r().get(1)) / 255.0);;
            b_6939 = ((e_6935.b_.get() * self.g_AMB_6470.r().get(2)) / 255.0);;
            q_6940 = haz_6942;;
            if (e_6935.w_.get() > 0.0) {
                r_6937 = (r_6937 * (1.0 + ((0.42 * e_6935.w_.get()) * self.g_N_6463.get())));;
                g_6938 = (g_6938 * (1.0 - ((0.06 * e_6935.w_.get()) * self.g_N_6463.get())));;
                b_6939 = (b_6939 * (1.0 + ((0.5 * e_6935.w_.get()) * self.g_N_6463.get())));;
            }
            if (k_6936 == 1.0) {
                f_6941 = self.f_clamp_936_1((((self.g_NLIT_6482.get() - 0.12) - (e_6935.p_.get() * 0.13)) * 6.0), 0, 1);;
                r_6937 = self.f_lerp_937_0(self.f_lerp_937_0(r_6937, g0_6949.get(0), 0.45), lt_6950.atf((e_6935.p_.get() % 6.0)).get(0), f_6941);;
                g_6938 = self.f_lerp_937_0(self.f_lerp_937_0(g_6938, g0_6949.get(1), 0.45), lt_6950.atf((e_6935.p_.get() % 6.0)).get(1), f_6941);;
                b_6939 = self.f_lerp_937_0(self.f_lerp_937_0(b_6939, g0_6949.get(2), 0.45), lt_6950.atf((e_6935.p_.get() % 6.0)).get(2), f_6941);;
                if ((gold_6943 > 0.05) && (f_6941 < 0.5)) {
                    r_6937 = self.f_lerp_937_2(r_6937, 255, (0.5 * gold_6943));;
                    g_6938 = self.f_lerp_937_2(g_6938, 190, (0.4 * gold_6943));;
                }
                q_6940 = (q_6940 * (1.0 - (0.55 * f_6941)));;
            } else {
                if (k_6936 == 2.0) {
                    f_2_10412 = self.f_clamp_936_1((((self.g_cv_6483.get() * 5.0) - (e_6935.p_.get() * 1.1)) - z_6933), 0, 1);;
                    f_3_10413 = m::max(m::max(f_2_10412, self.f_clamp_936_2(((self.g_S_6464.r().d[26].get() * 3.0) - (e_6935.p_.get() * 3.0)), 0, 0.8)), self.f_clamp_936_2(((self.g_slu_6484.get() * 3.4) - (e_6935.p_.get() * 2.2)), 0, 0.85));;
                    if ((self.g_RIA_6481.get() > 0.02) && (e_6935.p_.get() < 2.0)) {
                        r_6937 = (r_6937 + (((self.g_RIM_6480.r().get(0) - r_6937) * self.g_RIA_6481.get()) * 0.5));;
                        g_6938 = (g_6938 + (((self.g_RIM_6480.r().get(1) - g_6938) * self.g_RIA_6481.get()) * 0.5));;
                        b_6939 = (b_6939 + (((self.g_RIM_6480.r().get(2) - b_6939) * self.g_RIA_6481.get()) * 0.5));;
                    }
                    r_6937 = (r_6937 + ((sn_6945.get(0) - r_6937) * f_3_10413));;
                    g_6938 = (g_6938 + ((sn_6945.get(1) - g_6938) * f_3_10413));;
                    b_6939 = (b_6939 + ((sn_6945.get(2) - b_6939) * f_3_10413));;
                } else {
                    if (k_6936 == 3.0) {
                        r_6937 = (r_6937 + (((255.0 - r_6937) * gold_6943) * 0.34));;
                        g_6938 = (g_6938 + (((184.0 - g_6938) * gold_6943) * 0.34));;
                        b_6939 = (b_6939 + (((84.0 - b_6939) * gold_6943) * 0.4));;
                        if (self.g_wet_6486.get() > 0.05) {
                            r_6937 = (r_6937 + (((self.g_SK_6469.r().at(1).get(0) - r_6937) * self.g_wet_6486.get()) * 0.12));;
                            g_6938 = (g_6938 + (((self.g_SK_6469.r().at(1).get(1) - g_6938) * self.g_wet_6486.get()) * 0.12));;
                            b_6939 = (b_6939 + (((self.g_SK_6469.r().at(1).get(2) - b_6939) * self.g_wet_6486.get()) * 0.12));;
                        }
                    } else {
                        if (k_6936 == 4.0) {
                            r_6937 = (r_6937 + (((self.g_RIM_6480.r().get(0) - r_6937) * self.g_RIA_6481.get()) * 0.8));;
                            g_6938 = (g_6938 + (((self.g_RIM_6480.r().get(1) - g_6938) * self.g_RIA_6481.get()) * 0.8));;
                            b_6939 = (b_6939 + (((self.g_RIM_6480.r().get(2) - b_6939) * self.g_RIA_6481.get()) * 0.8));;
                        } else {
                            if (k_6936 == 5.0) {
                                f_4_10414 = (self.f_clamp_936_2(((self.g_cv_6483.get() * 3.0) - (if (e_6935.p_.get() > 3.0) { 1.6 } else { 0.4 })), 0, (if (e_6935.p_.get() > 3.0) { 0.55 } else { 1.0 })) + self.f_clamp_936_2(((self.g_slu_6484.get() * 1.2) - (if (e_6935.p_.get() > 3.0) { 1.0 } else { 0.4 })), 0, 0.7));;
                                r_6937 = (r_6937 + ((sn_6945.get(0) - r_6937) * f_4_10414));;
                                g_6938 = (g_6938 + ((sn_6945.get(1) - g_6938) * f_4_10414));;
                                b_6939 = (b_6939 + ((sn_6945.get(2) - b_6939) * f_4_10414));;
                                f_5_10415 = vgf(&ap_6946, e_6935.p_.get());;
                                r_6937 = (r_6937 + ((w_6944.get(0) - r_6937) * f_5_10415));;
                                g_6938 = (g_6938 + ((w_6944.get(1) - g_6938) * f_5_10415));;
                                b_6939 = (b_6939 + ((w_6944.get(2) - b_6939) * f_5_10415));;
                            } else {
                                if (k_6936 == 6.0) {
                                    r_6937 = (r_6937 * leaf_6948);;
                                    g_6938 = (g_6938 * leaf_6948);;
                                }
                            }
                        }
                    }
                }
            }
            if ((self.g_fl_6488.get() > 0.02) && ((k_6936 == 4.0) || (k_6936 == 2.0))) {
                r_6937 = (r_6937 + (((255.0 - r_6937) * self.g_fl_6488.get()) * 0.55));;
                g_6938 = (g_6938 + (((248.0 - g_6938) * self.g_fl_6488.get()) * 0.55));;
                b_6939 = (b_6939 + (((255.0 - b_6939) * self.g_fl_6488.get()) * 0.55));;
            }
            k_2_10406 = (i_2_10404 * 3);;
            o_6932.set(k_2_10406, (r_6937 + ((self.g_HZC_6475.r().get(0) - r_6937) * q_6940)));;
            o_6932.set((k_2_10406 + 1), (g_6938 + ((self.g_HZC_6475.r().get(1) - g_6938) * q_6940)));;
            o_6932.set((k_2_10406 + 2), (b_6939 + ((self.g_HZC_6475.r().get(2) - b_6939) * q_6940)));;
            i_2_10404 = i_2_10404 + 1;
        }
    }

    fn f_tramTones_1035(&self) {
        let l_g_PT_6500 = self.g_PT_6500.sl();
        let mut i_7243: i64 = 0;
        let mut e_7244: R<S13> = <R<S13>>::u();
        let mut c_7245: Arr<f64> = <Arr<f64>>::u();
        let mut k_7246: Sym = Sym(0);
        let mut gz_7247: f64 = f64::NAN;
        let mut li_7248: f64 = f64::NAN;
        let mut s1_7249: Arr<f64> = <Arr<f64>>::u();
        let mut q_7250: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7251: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_10583: i64 = 0;
        let mut q_2_10586: Arr<f64> = <Arr<f64>>::u();
        gz_7247 = (1.0 - ((0.13 * self.g_S_6464.r().d[17].get()) * (1.0 - self.g_N_6463.get())));
        li_7248 = self.f_clamp_936_0(((self.g_NLIT_6482.get() * 1.1) + ((self.g_D_6461.get() * 0.35) * self.f_clamp_936_1(((((self.g_pr_6468.r().d[0].get() + self.g_pr_6468.r().d[1].get()) + self.g_pr_6468.r().d[2].get()) + self.g_w1_6467.r().d[3].get()) + self.g_pr_6468.r().d[3].get()), 0, 1))), 0.0, 1.0);
        s1_7249 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 * self.g_D_6461.get()));
        sn_7251 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        i_7243 = 1;;
        'l1: while (i_7243 < self.g_TL_6455.len()) {
            e_7244 = self.g_TL_6455.get(i_7243);;
            k_7246 = e_7244._1_.get();;
            c_7245 = self.f_C_1(&e_7244._0_.get());;
            q_7250 = Arr::<f64>::of(vec![((c_7245.get(0) * self.g_DAMB_6471.r().get(0)) / 255.0), ((c_7245.get(1) * self.g_DAMB_6471.r().get(1)) / 255.0), ((c_7245.get(2) * self.g_DAMB_6471.r().get(2)) / 255.0)]);;
            if (k_7246 == Sym(105)) {
                q_2_10586 = self.f_mix_939(&self.f_mix_939(&q_7250, &s1_7249, 0.5), &Arr::of(vec![255.0, 204.0, 112.0]), (li_7248 * 0.92));;
            } else {
                if (k_7246 == Sym(107)) {
                    q_2_10586 = self.f_mix_939(&q_7250, &self.f_mix_939(&c_7245, &Arr::of(vec![255.0, 184.0, 96.0]), 0.2), (li_7248 * 0.9));;
                } else {
                    if (k_7246 == Sym(110)) {
                        q_2_10586 = self.f_mix_939(&q_7250, &Arr::of(vec![255.0, 251.0, 224.0]), li_7248);;
                    } else {
                        if (k_7246 == Sym(101)) {
                            q_2_10586 = self.f_mix_939(&q_7250, &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), (if (c_7245.get(0) > 180.0) { 0.9 } else { 0.3 })), 0.6);;
                        } else {
                            if (k_7246 == Sym(106)) {
                                q_2_10586 = self.f_mix_939(&q_7250, &Arr::of(vec![255.0, 251.0, 228.0]), self.g_S_6464.r().d[5].get());;
                            } else {
                                if (k_7246 == Sym(116)) {
                                    q_2_10586 = self.f_mix_939(&q_7250, &self.g_RIM_6480.get(), (self.g_RIA_6481.get() * 0.35));;
                                } else {
                                    if (k_7246 == Sym(1)) {
                                        q_2_10586 = Arr::<f64>::of(vec![m::min(255.0, (q_7250.get(0) * (1.0 + (0.12 * li_7248)))), m::min(255.0, (q_7250.get(1) * (1.0 + (0.09 * li_7248)))), q_7250.get(2)]);;
                                        if (self.g_S_6464.r().d[17].get() > 0.02) {
                                            q_2_10586 = Arr::<f64>::of(vec![(q_2_10586.get(0) * (gz_7247 + (0.05 * self.g_S_6464.r().d[17].get()))), (q_2_10586.get(1) * gz_7247), (q_2_10586.get(2) * gz_7247)]);;
                                        }
                                        if (c_7245.get(0) > (c_7245.get(2) + 90.0)) {
                                            q_2_10586 = self.f_mix_939(&q_2_10586, &Arr::<f64>::of(vec![c_7245.get(0), (c_7245.get(1) * 0.93), c_7245.get(2)]), (0.62 * li_7248));;
                                        }
                                    } else {
                                        q_2_10586 = sn_7251.clone();;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (self.g_fl_6488.get() > 0.02) {
                q_2_10586 = self.f_mix_939(&q_2_10586, &Arr::of(vec![255.0, 255.0, 255.0]), (self.g_fl_6488.get() * 0.2));;
            }
            k_2_10583 = (i_7243 * 3);;
            l_g_PT_6500.set(k_2_10583, q_2_10586.get(0));;
            l_g_PT_6500.set((k_2_10583 + 1), q_2_10586.get(1));;
            l_g_PT_6500.set((k_2_10583 + 2), q_2_10586.get(2));;
            i_7243 = i_7243 + 1;
        }
    }

    fn f_rect_940_0(&self, x_6601: i64, y_6602: i64, w_6603: i64, h_6604: i64, c_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605.clone();
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = x_6601;
        y0_6608 = y_6602;
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605.get(0);
        g_6615 = c_6605.get(1);
        b_6616 = c_6605.get(2);
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_hl_942_0(&self, x_6622: i64, y_6623: i64, w_6624: i64, c_6625: &Arr<f64>, a_6626: f64) {
        self.f_rect_940_0(x_6622, y_6623, w_6624, 1, &c_6625, a_6626);
    }

    fn f_px_941_0(&self, x_6617: i64, y_6618: i64, c_6619: [f64; 3], a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619;
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = x_6617;;
        y_2_10245 = y_6618;;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619[0]);;
            l_g_fb_5.set((p_6621 + 1), c_6619[1]);;
            l_g_fb_5.set((p_6621 + 2), c_6619[2]);;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619[0] - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619[1] - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619[2] - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_glow_945_0(&self, cx_6640: i64, cy_6641: i64, r_6642: i64, col_6643: &Arr<f64>, a_6644: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6645: i64 = 0;
        let mut j_6646: i64 = 0;
        let mut d_6647: i64 = 0;
        let mut x_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut p_6650: i64 = 0;
        let mut r2_6651: i64 = 0;
        let mut cx_2_10247: i64 = 0;
        let mut cy_2_10248: i64 = 0;
        let mut col_2_10249: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10253: f64 = f64::NAN;
        if (a_6644 < 0.02) {
            return;
        }
        col_2_10249 = self.f_C_1(&col_6643);;
        cx_2_10247 = cx_6640;;
        cy_2_10248 = cy_6641;;
        if ((((cx_2_10247 < (-r_6642)) || (cx_2_10247 > (128 + r_6642))) || (cy_2_10248 < (-r_6642))) || (cy_2_10248 > (64 + r_6642))) {
            return;
        }
        r2_6651 = (r_6642 * r_6642);
        j_6646 = (-r_6642);;
        'l1: while (j_6646 <= r_6642) {
            'c1: {
                y_6649 = (cy_2_10248 + j_6646);;
                if ((y_6649 < 0) || (y_6649 >= 64)) {
                    break 'c1;
                }
                i_6645 = (-r_6642);;
                'l2: while (i_6645 <= r_6642) {
                    'c2: {
                        x_6648 = (cx_2_10247 + i_6645);;
                        d_6647 = ((i_6645 * i_6645) + (j_6646 * j_6646));;
                        if (((d_6647 > r2_6651) || (x_6648 < 0)) || (x_6648 >= 128)) {
                            break 'c2;
                        }
                        d_2_10253 = (a_6644 * (1.0 - (m::sqrt((d_6647 as f64)) / (r_6642 as f64))));;
                        p_6650 = (((y_6649 * 128) + x_6648) * 3);;
                        { let t0 = p_6650; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(p_6650)) as f64) * col_2_10249.get(0)) / 255.0) * d_2_10253)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_6650 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 1))) as f64) * col_2_10249.get(1)) / 255.0) * d_2_10253)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_6650 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 2))) as f64) * col_2_10249.get(2)) / 255.0) * d_2_10253)); l_g_fb_5.set(t6, t8);  };
                    }
                    i_6645 = i_6645 + 1;
                }
            }
            j_6646 = j_6646 + 1;
        }
    }

    fn f_disc_944_0(&self, cx_6632: i64, cy_6633: i64, r_6634: i64, c_6635: &Arr<f64>, a_6636: f64) {
        let mut rr_6637: f64 = f64::NAN;
        let mut j_6638: i64 = 0;
        let mut i_6639: i64 = 0;
        rr_6637 = (((r_6634 * r_6634) as f64) + ((r_6634 as f64) * 0.6));
        j_6638 = (-r_6634);;
        'l1: while (j_6638 <= r_6634) {
            i_6639 = r_6634;;
            'l2: while ((((i_6639 * i_6639) + (j_6638 * j_6638)) as f64) > rr_6637) {
                i_6639 = i_6639 - 1;
            }
            self.f_rect_940_0((cx_6632 - i_6639), (cy_6633 + j_6638), ((i_6639 * 2) + 1), 1, &c_6635, a_6636);
            j_6638 = j_6638 + 1;
        }
    }

    fn f_rect_940_1(&self, x_6601: i64, y_6602: i64, w_6603: i64, h_6604: i64, c_6605: [f64; 3], a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605;
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = x_6601;
        y0_6608 = y_6602;
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605[0];
        g_6615 = c_6605[1];
        b_6616 = c_6605[2];
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_poly_949_1(&self, p_6672: &Arr<[f64; 2]>, x_6673: i64) -> f64 {
        let mut i_6674: i64 = 0;
        i_6674 = 1;
        'l1: while (i_6674 < p_6672.len()) {
            if ((x_6673 as f64) <= p_6672.at(i_6674)[0]) {
                return self.f_lerp_937_0(p_6672.at((i_6674 - 1))[1], p_6672.at(i_6674)[1], (((x_6673 as f64) - p_6672.at((i_6674 - 1))[0]) / (p_6672.at(i_6674)[0] - p_6672.at((i_6674 - 1))[0])));
            }
            i_6674 = i_6674 + 1;
        }
        return p_6672.at((p_6672.len() - 1))[1];
    }

    fn f_vl_943_0(&self, x_6627: i64, y_6628: i64, h_6629: i64, c_6630: &Arr<f64>, a_6631: f64) {
        self.f_rect_940_0(x_6627, y_6628, 1, h_6629, &c_6630, a_6631);
    }

    fn f_mass_1007(&self, x0_6954: i64, e_6955: &R<S21>, hi_6956: &Arr<f64>, md_6957: &Arr<f64>, lo_6958: &Arr<f64>, n_6959: f64) {
        let mut x_6960: i64 = 0;
        let mut a_6961: i64 = 0;
        let mut b_6962: i64 = 0;
        let mut w_6963: f64 = f64::NAN;
        let mut h_6964: i64 = 0;
        let mut k_6965: i64 = 0;
        let mut k_2_10420: i64 = 0;
        w_6963 = e_6955.t_.r().at((e_6955.t_.r().len() - 1))[0];
        x_6960 = 0;;
        'l1: while ((x_6960 as f64) <= w_6963) {
            'c1: {
                if (((x0_6954 + x_6960) < 0) || ((x0_6954 + x_6960) >= 128)) {
                    break 'c1;
                }
                a_6961 = i64f(m::round(((self.f_poly_949_1(&e_6955.t_.get(), x_6960) + (2.6 * (self.f_n1_948_1(((x_6960 as f64) / 3.1), (n_6959 + 2.0)) - 0.5))) + (1.6 * (self.f_n1_948_1(((x_6960 as f64) / 8.0), (n_6959 + 4.0)) - 0.5)))));;
                b_6962 = i64f(m::round((self.f_poly_949_1(&e_6955.b_.get(), x_6960) + (1.4 * self.f_n1_948_1(((x_6960 as f64) / 9.0), n_6959)))));;
                h_6964 = (b_6962 - a_6961);;
                if (h_6964 < 1) {
                    break 'c1;
                }
                self.f_vl_943_0((x0_6954 + x_6960), a_6961, h_6964, &md_6957, f64::NAN);
                k_6965 = i64f(m::round(self.f_clamp_936_1((((h_6964 as f64) * (0.5 - ((0.3 * (x_6960 as f64)) / w_6963))) + (1.6 * (self.f_n1_948_1(((x_6960 as f64) / 4.3), (n_6959 + 7.0)) - 0.4))), 1, h_6964)));;
                self.f_vl_943_0((x0_6954 + x_6960), a_6961, k_6965, &hi_6956, f64::NAN);
                if (h_6964 > 3) {
                    k_2_10420 = 1.max(i64f(m::round(((h_6964 as f64) * (0.2 + ((0.2 * (x_6960 as f64)) / w_6963))))));;
                    self.f_vl_943_0((x0_6954 + x_6960), (b_6962 - k_2_10420), k_2_10420, &lo_6958, f64::NAN);
                }
            }
            x_6960 = x_6960 + 1;
        }
    }

    fn f_sheet_1008(&self, n_6966: Sym, a_6967: f64, c_6968: &Arr<f64>, c2_6969: &Arr<f64>, amp_6970: i64) {
        let mut p_6971: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6972: i64 = 0;
        let mut y_6973: i64 = 0;
        let mut u_6974: i64 = 0;
        p_6971 = self.g_EDGEP_6508.dg(n_6966);
        if (a_6967 < 0.02) {
            return;
        }
        x_6972 = 0;;
        'l1: while (x_6972 < 128) {
            'c1: {
                y_6973 = i64f(m::round(((self.f_poly_949_1(&p_6971, x_6972) + ((amp_6970 as f64) * (self.f_n1_948_0((((x_6972 as f64) + (self.g_S_6464.r().d[6].get() * 1.6)) / 17.0), 31) - 0.5))) - ((1.0 - self.f_sm_947(a_6967)) * 30.0))));;
                if (y_6973 < 1) {
                    break 'c1;
                }
                self.f_vl_943_0(x_6972, 0, y_6973, &c_6968, f64::NAN);
                u_6974 = i64f(m::round((2.0 + (2.0 * self.f_n1_948_0((((x_6972 as f64) + self.g_S_6464.r().d[6].get()) / 23.0), 9)))));;
                self.f_vl_943_0(x_6972, (y_6973 - u_6974), u_6974, &c2_6969, f64::NAN);
            }
            x_6972 = x_6972 + 1;
        }
    }

    fn f_streaks_1009(&self, n_6975: i64, a_6976: f64, col_6977: &Arr<f64>, y0_6978: i64, y1_6979: i64, th_6980: f64, sd_6981: i64) {
        let mut i_6982: i64 = 0;
        let mut K_6983: f64 = f64::NAN;
        let mut x_6984: f64 = f64::NAN;
        let mut y_6985: f64 = f64::NAN;
        let mut b_6986: i64 = 0;
        let mut c_6987: f64 = f64::NAN;
        i_6982 = 0;
        'l1: while (i_6982 < n_6975) {
            K_6983 = (44.0 + (self.f_hsh_938_0(((i_6982 * 3) + sd_6981)) * 46.0));
            x_6984 = (self.f_wrap_950_1(((((i_6982 * 57) as f64) + (self.f_hsh_938_0((i_6982 + sd_6981)) * 40.0)) + (self.g_S_6464.r().d[6].get() * (1.2 + (self.f_hsh_938_0((i_6982 * 7)) * 1.1)))), 214) - 84.0);
            y_6985 = ((y0_6978 as f64) + (((y1_6979 - y0_6978) as f64) * self.f_hsh_938_1((((i_6982 as f64) * 5.3) + (sd_6981 as f64)))));
            b_6986 = 0;;
            'l2: while ((b_6986 as f64) < K_6983) {
                c_6987 = ((th_6980 * m::pow(m::sin((((b_6986 as f64) / K_6983) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_948_0(((b_6986 as f64) / 9.0), (i_6982 + sd_6981))));;
                if (c_6987 > 0.4) {
                    self.f_vl_943_0(i64f(m::round((x_6984 + (b_6986 as f64)))), i64f(m::round(y_6985)), i64f(m::round(c_6987)), &col_6977, a_6976);
                }
                b_6986 = b_6986 + 1;
            }
            i_6982 = i_6982 + 1;
        }
    }

    fn f_overcast_1011(&self) {
        let mut a_7000: f64 = f64::NAN;
        let mut x_7001: i64 = 0;
        let mut y_7002: i64 = 0;
        let mut a_2_10437: f64 = f64::NAN;
        let mut a_3_10438: f64 = f64::NAN;
        let mut a_4_10439: f64 = f64::NAN;
        self.f_sheet_1008(Sym(160), self.g_w1_6467.r().d[10].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(2), 0.4), 3);
        a_7000 = self.g_w1_6467.r().d[10].get();;
        if (a_7000 > 0.03) {
            self.f_streaks_1009(4, (0.5 * a_7000), &self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.3), 3, 11, 2.0, 5);
        }
        self.f_sheet_1008(Sym(141), self.g_w1_6467.r().d[4].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(2), 0.25), 4);
        a_2_10437 = self.g_w1_6467.r().d[4].get();;
        if (a_2_10437 > 0.03) {
            self.f_streaks_1009(3, (0.5 * a_2_10437), &self.f_mix_939(&self.g_SK_6469.r().get(0), &Arr::of(vec![32.0, 28.0, 48.0]), 0.12), 2, 9, 3.0, 15);
        }
        self.f_sheet_1008(Sym(136), self.g_w1_6467.r().d[1].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(2), 0.22), 3);
        a_3_10438 = self.g_w1_6467.r().d[1].get();;
        if (a_3_10438 > 0.03) {
            self.f_streaks_1009(5, (0.5 * a_3_10438), &self.f_mix_939(&self.g_SK_6469.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.16), 1, 13, 3.4, 7);
        }
        self.f_sheet_1008(Sym(137), self.g_w1_6467.r().d[2].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(2), 0.2), 2);
        self.f_sheet_1008(Sym(146), self.g_w1_6467.r().d[9].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.4), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.55), 4);
        self.f_sheet_1008(Sym(139), self.g_w1_6467.r().d[11].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.35), 2);
        self.f_sheet_1008(Sym(143), self.g_w1_6467.r().d[0].get(), &self.f_mix_939(&self.g_SK_6469.r().get(0), &Arr::of(vec![24.0, 36.0, 56.0]), 0.16), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(2), 0.24), 6);
        a_4_10439 = self.g_w1_6467.r().d[0].get();;
        if (a_4_10439 > 0.3) {
            x_7001 = 0;;
            'l1: while (x_7001 < 128) {
                y_7002 = i64f(m::round(((self.f_poly_949_1(&self.g_EDGEP_6508.d[6].get(), x_7001) * 0.5) + (4.0 * self.f_n1_948_0((((x_7001 as f64) - self.g_S_6464.r().d[6].get()) / 19.0), 8)))));;
                self.f_vl_943_0(x_7001, y_7002, 3, &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.32), a_4_10439);
                x_7001 = x_7001 + 1;
            }
        }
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
        let mut u_2_8985: f64 = f64::NAN;
        let mut u_4_8987: f64 = f64::NAN;
        let mut n_2_8989: i64 = 0;
        let mut n_3_8990: i64 = 0;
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
                n_2_8989 = 0;;
                'l3: while (n_2_8989 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8989), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8989) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8989) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8989) * hw_3877[2])));;
                    n_2_8989 = n_2_8989 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8985 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8985)) + (self.f_lum_601(&b_3886) * u_2_8985)));;
                    n_3_8990 = 0;;
                    'l4: while (n_3_8990 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8990) * (1.0 - u_2_8985)) + (b_3886.get(n_3_8990) * u_2_8985)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8990); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8990))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8990 = n_3_8990 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8987 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8987)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8987)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8987)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S19>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S25> = <R<S25>>::u();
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
        let mut q_2_8972: f64 = f64::NAN;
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
                    q_2_8972 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8972) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8972 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8972 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8972 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8972) * a_3862) + (H_3849.getf((q_2_8972 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8972 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8972 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8972) * a_3862) + (U_3850.getf((q_2_8972 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8972 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8972 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S25> = <R<S25>>::u();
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
        let mut m_3919: R<S25> = <R<S25>>::u();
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
        let mut lean_2_9008: f64 = f64::NAN;
        let mut run_2_9009: i64 = 0;
        let mut x_3_9011: i64 = 0;
        let mut k_3_9013: i64 = 0;
        let mut k_4_9014: f64 = f64::NAN;
        let mut k_5_9015: i64 = 0;
        let mut k_6_9016: i64 = 0;
        let mut k_7_9017: i64 = 0;
        let mut y0_3_9019: f64 = f64::NAN;
        let mut g_3_9021: f64 = f64::NAN;
        let mut n_3_9023: f64 = f64::NAN;
        let mut y_3_9026: f64 = f64::NAN;
        let mut y_4_9027: i64 = 0;
        let mut v_3_9029: f64 = f64::NAN;
        let mut v_4_9030: f64 = f64::NAN;
        let mut xx_2_9031: f64 = f64::NAN;
        let mut d_2_9032: i64 = 0;
        let mut i_3_9034: i64 = 0;
        let mut bn_3_9036: i64 = 0;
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
        x_3_9011 = best_3939;;
        k_3_9013 = (x_3_9011 - X_3915);;
        y0_3_9019 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9013) as f64));;
        g_3_9021 = self.f_gnd_603_0(&f_3914, x_3_9011);;
        f_3914.bx_.set((x_3_9011 as f64));;
        f_3914.by_.set(y0_3_9019);;
        n_3_9023 = (g_3_9021 - y0_3_9019);;
        lean_2_9008 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9029 = 0.0;;
        run_2_9009 = 0;;
        xx_3941 = (x_3_9011 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9026 = (y0_3_9019 - 3.0);;
        'l3: while (y_3_9026 < g_3_9021) {
            if ({ let o_ = run_2_9009; run_2_9009 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9011 as f64))) > (3.0 + (n_3_9023 * 0.2))) { (if (xx_3941 > (x_3_9011 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9014 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9029 = (((d_3928 as f64) * (if (k_4_9014 < 0.3) { 0.2 } else { (if (k_4_9014 < 0.65) { 0.5 } else { (if (k_4_9014 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9008);;
                run_2_9009 = (if ((v_3_9029 * v_3_9029) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_9029), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9015 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9026, (if (y_3_9026 < y0_3_9019) { (0.35 + (0.2 * ((y_3_9026 - y0_3_9019) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9015 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9015 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9015) {
                    self.f_put_606(bn_3932, y_3_9026, (if (y_3_9026 < y0_3_9019) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9015 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9026, v_3_9029]);
            y_3_9026 = y_3_9026 + 1.0;
        }
        bn_3_9036 = (if (n_3_9023 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9034 = 0;;
        'l5: while (i_3_9034 < bn_3_9036) {
            'c5: {
                k_6_9016 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9034 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9036 as f64))) * n_3_9023))));;
                if (k_6_9016 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9016)[0];;
                by_3934 = S_3937.at(k_6_9016)[1];;
                d_2_9032 = (if ((i_3_9034 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9032 = (-d_2_9032);;
                }
                len_3935 = m::min(((g_3_9021 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9023)))) as f64));;
                v_4_9030 = ((d_2_9032 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9031 = (bx_3933 + (d_2_9032 as f64));;
                y_4_9027 = 1;;
                'l6: while ((y_4_9027 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9031)), (by_3934 + (y_4_9027 as f64)), (0.72 - ((0.5 * (y_4_9027 as f64)) / len_3935)), &f_3914);
                    k_7_9017 = i64f(m::round(xx_2_9031));;
                    xx_2_9031 = (xx_2_9031 + (v_4_9030 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9031)) - k_7_9017)).abs() > 1) && ((y_4_9027 as f64) < len_3935)) {
                        self.f_put_606((k_7_9017 + d_2_9032), (by_3934 + (y_4_9027 as f64)), (0.66 - ((0.5 * (y_4_9027 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9027 = y_4_9027 + 1;
                }
            }
            i_3_9034 = i_3_9034 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S19>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7661: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7661 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7661; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7661) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7661 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7661 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7661 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7661 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_9044: f64 = f64::NAN;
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
                    q_2_9044 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9044)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9044)), (hb_3965 + ((246.0 - hb_3965) * q_2_9044)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S19>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S25> = <R<S25>>::u();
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
        let mut E_4005: R<S26> = <R<S26>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9046: f64 = f64::NAN;
        let mut R_2_9047: f64 = f64::NAN;
        let mut x_3_9050: f64 = f64::NAN;
        let mut x_4_9051: f64 = f64::NAN;
        let mut v_3_9053: f64 = f64::NAN;
        let mut v_4_9054: f64 = f64::NAN;
        let mut v_5_9055: f64 = f64::NAN;
        let mut v_6_9056: f64 = f64::NAN;
        let mut v_7_9057: f64 = f64::NAN;
        let mut v_8_9058: f64 = f64::NAN;
        let mut y_3_9060: f64 = f64::NAN;
        let mut y_4_9061: f64 = f64::NAN;
        let mut E_2_9063: R<S26> = <R<S26>>::u();
        let mut q_2_9064: f64 = f64::NAN;
        let mut p_3_9066: f64 = f64::NAN;
        let mut j_3_9069: f64 = f64::NAN;
        let mut i_3_9073: f64 = f64::NAN;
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
            R_2_9047 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9053 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9047);;
                if (v_3_9053 > 0.0) {
                    v_3_9053 = (v_3_9053 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9053) * v_3_9053)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9060 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9060 < h_3985) && ((y_3_9060 + Y_3987) < f_3974.y1_.get())) && ((y_3_9060 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_9060 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9050 = xa_4000;;
            'l4: while (x_3_9050 < xb_4001) {
                'c4: {
                    e_2_9046 = 0.0;;
                    if ((x_3_9050 < 0.0) || (x_3_9050 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9050 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9050 < 0.0) { (((y_3_9060 * L_4006) - 1.0) - x_3_9050) } else { (((y_3_9060 * M_4007) + x_3_9050) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9046 = E_4005.m_.r().getf((if (x_3_9050 < 0.0) { (-1.0 - x_3_9050) } else { (x_3_9050 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9060 * w_3984) + x_3_9050);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9050 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9050));;
                            } else {
                                if (x_3_9050 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9050 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9060 + Y_3987) * bw_3976) + x_3_9050) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9054 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9046 != 0.0) {
                        v_4_9054 = (v_4_9054 + ((E_4005.v_.r().getf(q_3997) - v_4_9054) * e_2_9046));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9050 + 50.0)) * m_3982.gy_.r().getf(y_3_9060));;
                        v_4_9054 = (v_4_9054 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9054))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9055 = ((((i64f(m::floor(((v_4_9054 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9055 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9055 = 7.99;;
                        }
                        k_3996 = (v_5_9055 - ((i32f(v_5_9055) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9055) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9054) | i32i(0));;
                        v_4_9054 = (v_4_9054 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9054 } else { (if (v_4_9054 > 0.68) { ((v_4_9054 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9056 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9056 = (v_6_9056 + ((hz_4010.get(0) - v_6_9056) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9056 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9057 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9057 = (v_7_9057 + ((hz_4010.get(1) - v_7_9057) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9057 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9058 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9058 = (v_8_9058 + ((hz_4010.get(2) - v_8_9058) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9058 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9050 = x_3_9050 + 1.0;
            }
            y_3_9060 = y_3_9060 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9061 = f_3974.y0_.get();;
            'l5: while (y_4_9061 < Y_3987) {
                x_4_9051 = f_3974.x0_.get();;
                'l6: while (x_4_9051 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9066 = (x_4_9051 - (X_3986 as f64));;
                        if ((p_3_9066 < (-L_4006)) || (p_3_9066 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9066 < 0.0) || (p_3_9066 >= w_3984)) {
                            E_2_9063 = m_3982.en_.r().get((if (p_3_9066 < 0.0) { 0 } else { 1 }));;
                            q_2_9064 = (if (p_3_9066 < 0.0) { (-1.0 - p_3_9066) } else { (p_3_9066 - w_3984) });;
                            if ((E_2_9063.k_.r().getf(q_2_9064) * m_3982.a_.r().get(E_2_9063.p_.r().getif(q_2_9064))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9066) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9069 = (((y_4_9061 * bw_3976) + x_4_9051) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9069 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9073 = (((Y_3987 * bw_3976) + x_4_9051) * 3.0);;
                        buf_3975.setif(j_3_9069, buf_3975.getif(i_3_9073));;
                        buf_3975.setif((j_3_9069 + 1.0), buf_3975.getif((i_3_9073 + 1.0)));;
                        buf_3975.setif((j_3_9069 + 2.0), buf_3975.getif((i_3_9073 + 2.0)));;
                    }
                    x_4_9051 = x_4_9051 + 1.0;
                }
                y_4_9061 = y_4_9061 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_1010(&self) {
        let mut y_6988: i64 = 0;
        let mut x_6989: i64 = 0;
        let mut q_6990: f64 = f64::NAN;
        let mut c_6991: Arr<f64> = <Arr<f64>>::u();
        let mut i_6992: i64 = 0;
        let mut a_6993: f64 = f64::NAN;
        let mut hi_6994: Arr<f64> = <Arr<f64>>::u();
        let mut md_6995: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6996: Arr<f64> = <Arr<f64>>::u();
        let mut e_6997: R<S21> = <R<S21>>::u();
        let mut n_6998: i64 = 0;
        let mut xs_6999: Arr<Sym> = <Arr<Sym>>::u();
        let mut y_2_10429: i64 = 0;
        let mut y_3_10430: i64 = 0;
        let mut a_2_10433: f64 = f64::NAN;
        let mut i_3_10435: f64 = f64::NAN;
        xs_6999 = Arr::<Sym>::of(vec![Sym(132), Sym(133), Sym(131), Sym(134)]);
        y_6988 = 0;;
        'l1: while (y_6988 <= 25) {
            q_6990 = ((((i64f(m::floor(((y_6988 as f64) / 2.0))) * 2) as f64) / ((25 - 1) as f64)) * 2.0);;
            c_6991 = (if (q_6990 < 1.0) { self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), q_6990) } else { self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), m::min(1.0, (q_6990 - 1.0))) });;
            self.f_hl_942_0(0, y_6988, 128, &c_6991, f64::NAN);
            y_6988 = y_6988 + 1;
        }
        a_6993 = (self.g_N_6463.get() * self.f_clamp_936_1((((self.g_w1_6467.r().d[6].get() + (self.g_w1_6467.r().d[7].get() * 0.7)) + (self.g_w1_6467.r().d[8].get() * 0.8)) + (self.g_w1_6467.r().d[9].get() * 0.3)), 0, 1));;
        if (a_6993 > 0.05) {
            i_6992 = 0;;
            'l2: while (i_6992 < 34) {
                self.f_px_941_0(i64f(m::floor((self.f_hsh_938_1((((i_6992 as f64) * 17.3) + 9.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_1((((i_6992 as f64) * 29.7) + 3.0)) * 21.0))), (if ((i_6992 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6993 * ((0.3 + (0.4 * self.f_hsh_938_0(i_6992))) + (0.15 * m::sin(((self.g_t_6465.get() * 0.8) + (i_6992 as f64)))))));
                i_6992 = i_6992 + 1;
            }
        }
        a_2_10433 = ((self.g_SUN_6476.get() * (1.0 - self.g_N_6463.get())) * (1.0 - self.f_sm_947((self.g_w1_6467.r().d[5].get() * 2.0))));;
        x_6989 = i64f(m::round(self.f_lerp_937_1(98, 27, self.f_sm_947((self.g_U_6462.get() + self.g_N_6463.get())))));;
        y_2_10429 = i64f(m::round((((self.f_lerp_937_1(9, 21, self.f_sm_947((self.g_U_6462.get() + self.g_N_6463.get()))) + (self.g_N_6463.get() * 14.0)) + ((1.0 - self.f_clamp_936_1(((self.g_SUN_6476.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6462.get() > 0.5) { 14 } else { (-60) }) as f64))) - ((60.0 * self.f_sm_947(self.g_S_6464.r().d[8].get())) * self.g_D_6461.get()))));;
        if (a_2_10433 > 0.02) {
            self.f_glow_945_0(x_6989, y_2_10429, (if (self.g_U_6462.get() > 0.3) { 34 } else { 13 }), &self.f_mix_939(&Arr::of(vec![255.0, 240.0, 176.0]), &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 152.0, 64.0]), 0.5), self.g_U_6462.get()), ((0.26 + (0.12 * self.g_U_6462.get())) * a_2_10433));
            self.f_disc_944_0(x_6989, y_2_10429, (4 + i64f(m::round(self.g_U_6462.get()))), &self.f_mix_939(&self.g_SK_6469.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 168.0]), &Arr::of(vec![255.0, 250.0, 216.0]), self.g_U_6462.get()), self.f_clamp_936_0((a_2_10433 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6463.get() * self.g_MOON_6477.get()) > 0.03) {
            y_3_10430 = (9 + i64f(m::round(((1.0 - self.g_N_6463.get()) * 24.0))));;
            self.f_glow_945_0(74, y_3_10430, 15, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.36 * self.g_N_6463.get()) * self.g_MOON_6477.get()) * (1.0 - self.f_sm_947((self.g_w1_6467.r().d[5].get() * 2.0)))));
            self.f_disc_944_0(74, y_3_10430, 4, &self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_0((self.g_MOON_6477.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_947((self.g_w1_6467.r().d[5].get() * 2.0))));
            if ((self.g_MOON_6477.get() > 0.6) && (self.g_w1_6467.r().d[5].get() < 0.2)) {
                self.f_rect_940_1((74 + 1), (y_3_10430 - 2), 2, 2, [228.0, 220.0, 204.0], f64::NAN);
                self.f_px_941_0((74 - 2), (y_3_10430 + 2), [228.0, 220.0, 204.0], f64::NAN);
            }
        }
        hi_6994 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25), self.g_U_6462.get()), &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6463.get());;
        md_6995 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![232.0, 244.0, 250.0])), &self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.35), self.g_U_6462.get()), &self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.5), self.g_N_6463.get());;
        lo_6996 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![188.0, 216.0, 236.0])), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.75), self.g_U_6462.get()), &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.8), self.g_N_6463.get());;
        n_6998 = 0;;
        'l3: while (n_6998 < 4) {
            'c3: {
                e_6997 = self.g_CLOUD_6507.dg(xs_6999.get(n_6998));;
                i_3_10435 = self.g_S_6464.r().m_.r().get((xs_6999.get(n_6998).0 as f64));;
                if ((i_3_10435 > 129.0) || (i_3_10435 < -75.0)) {
                    break 'c3;
                }
                self.f_mass_1007(i64f(m::round((i_3_10435 + (m::sin(((self.g_t_6465.get() * 0.05) + e_6997.x_.get())) * 3.0)))), &e_6997, &hi_6994, &md_6995, &lo_6996, (e_6997.x_.get() + 9.0));
            }
            n_6998 = n_6998 + 1;
        }
        self.f_overcast_1011();
        if tr(self.g_S_6464.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6464.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6461.get(), self.g_U_6462.get(), self.g_N_6463.get()], &self.g_SK_6469.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_A_1004(&self, col_6927: &Arr<f64>, z_6928: f64) -> Arr<f64> {
        let mut k_6929: f64 = f64::NAN;
        let mut q_6930: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6931: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10403: Arr<f64> = <Arr<f64>>::u();
        k_6929 = { let t0 = z_6928; if tr(t0) { t0 } else { 0.0 } };
        q_6930 = { let t1 = self.g_LC_6479.r().get(k_6929); if t1.some() { t1 } else { { let t2 = self.g_LC_6479.get(); let t3 = k_6929; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6931 = q_6930.get(ckey(&col_6927.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6931.clone().some() {
            return e_6931.clone();
        }
        e_2_10403 = self.f_C_1(&col_6927);;
        return { let t5 = col_6927.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10403.get(0) * self.g_AMB_6470.r().get(0)) / 255.0), ((e_2_10403.get(1) * self.g_AMB_6470.r().get(1)) / 255.0), ((e_2_10403.get(2) * self.g_AMB_6470.r().get(2)) / 255.0)]), &self.g_HZC_6475.get(), self.f_clamp_936_0(((self.g_HZ_6474.get() * (0.3 + (0.7 * k_6929))) + (k_6929 * 0.34)), 0.0, 0.94)); q_6930.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_swifts_1070(&self) {
        let mut i_7544: i64 = 0;
        let mut x_7545: i64 = 0;
        let mut y_7546: i64 = 0;
        let mut q_7547: f64 = f64::NAN;
        let mut a_7548: f64 = f64::NAN;
        let mut b_7549: i64 = 0;
        let mut c_7550: Arr<f64> = <Arr<f64>>::u();
        a_7548 = self.g_S_6464.r().d[37].get();
        c_7550 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![88.0, 96.0, 124.0]), 0.2), &self.g_SK_6469.r().get(0), 0.15);
        if ((a_7548 < 0.0) || (a_7548 > 1.0)) {
            return;
        }
        i_7544 = 0;;
        'l1: while (i_7544 < 4) {
            'c1: {
                q_7547 = ((a_7548 * 1.35) - ((i_7544 as f64) * 0.11));;
                if ((q_7547 < 0.0) || (q_7547 > 1.0)) {
                    break 'c1;
                }
                x_7545 = i64f(m::round((-8.0 + (q_7547 * 146.0))));;
                y_7546 = i64f(m::round((((8.0 + (12.0 * self.f_sm_947(((x_7545 as f64) / 100.0)))) + vg(&([0.0, 3.0, -3.0, 1.0]), i_7544)) + m::sin(((q_7547 * 9.0) + ((i_7544 as f64) * 1.6))))));;
                b_7549 = (if ((m::sin(((q_7547 * 30.0) + (i_7544 as f64))) > 0.3) && (i_7544 != 2)) { 1 } else { 0 });;
                self.f_hl_942_0((x_7545 - 1), y_7546, 3, &c_7550, f64::NAN);
                self.f_hl_942_0((x_7545 - 3), ((y_7546 - 1) + (b_7549 * 2)), 2, &c_7550, f64::NAN);
                self.f_hl_942_0((x_7545 + 2), ((y_7546 - 1) + (b_7549 * 2)), 2, &c_7550, f64::NAN);
            }
            i_7544 = i_7544 + 1;
        }
    }

    fn f_rainbow_1012(&self) {
        let mut a_7003: f64 = f64::NAN;
        let mut cols_7004: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_7005: i64 = 0;
        let mut i_7006: i64 = 0;
        let mut r_7007: i64 = 0;
        let mut d_7008: i64 = 0;
        let mut y_7009: i64 = 0;
        a_7003 = (self.g_S_6464.r().d[7].get() * self.g_D_6461.get());
        if (a_7003 < 0.02) {
            return;
        }
        cols_7004 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);;
        x_7005 = 0;;
        'l1: while (x_7005 < 96) {
            i_7006 = 0;;
            'l2: while (i_7006 < 6) {
                'c2: {
                    r_7007 = (47 - i_7006);;
                    d_7008 = ((r_7007 * r_7007) - ((x_7005 - 46) * (x_7005 - 46)));;
                    if (d_7008 < 0) {
                        break 'c2;
                    }
                    y_7009 = i64f(m::round((54.0 - m::sqrt((d_7008 as f64)))));;
                    if (y_7009 <= 25) {
                        self.f_px_941_0(x_7005, y_7009, cols_7004.get(i_7006), (a_7003 * 0.5));
                    }
                }
                i_7006 = i_7006 + 1;
            }
            x_7005 = x_7005 + 1;
        }
    }

    fn f_blit_1017(&self, o_7045: &Ta<u16>, off_7046: i64, pal_7047: &Ta<u8>, len_7048: i64, hh_7049: i64, y0_7050: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7051: i64 = 0;
        let mut y_7052: i64 = 0;
        let mut X_7053: f64 = f64::NAN;
        let mut a_7054: i64 = 0;
        let mut b_7055: i64 = 0;
        let mut i_7056: i64 = 0;
        let mut p_7057: i64 = 0;
        let mut q_7058: i64 = 0;
        x_7051 = 0;;
        'l1: while (x_7051 < 128) {
            X_7053 = (self.f_wrap_950_0((x_7051 + off_7046), len_7048) * (hh_7049 as f64));;
            a_7054 = (if (y0_7050 < 0) { (-y0_7050) } else { 0 });;
            b_7055 = hh_7049.min((64 - y0_7050));;
            y_7052 = a_7054;; p_7057 = ((((y0_7050 + a_7054) * 128) + x_7051) * 3);;
            'l2: while (y_7052 < b_7055) {
                if ({ let a_ = o_7045.getif((X_7053 + (y_7052 as f64))); i_7056 = a_; a_ } != 0) {
                    q_7058 = (i_7056 * 3);;
                    l_g_fb_5.seti(p_7057, pal_7047.geti(q_7058));;
                    l_g_fb_5.seti((p_7057 + 1), pal_7047.geti((q_7058 + 1)));;
                    l_g_fb_5.seti((p_7057 + 2), pal_7047.geti((q_7058 + 2)));;
                }
                y_7052 = y_7052 + 1; p_7057 = (p_7057 + (128 * 3));;
            }
            x_7051 = x_7051 + 1;
        }
    }

    fn f_path_1014_0(&self, x0_7019: i64, a_7020: f64, col_7021: &Arr<f64>) {
        let mut y_7022: i64 = 0;
        let mut q_7023: i64 = 0;
        let mut n_7024: f64 = f64::NAN;
        let mut k_7025: f64 = f64::NAN;
        let mut w_7026: i64 = 0;
        let mut s_7027: f64 = f64::NAN;
        y_7022 = (25 + 1);
        'l1: while (y_7022 < 64) {
            q_7023 = (y_7022 - 25);
            n_7024 = m::sin(((self.g_t_6465.get() * 1.2) + ((y_7022 as f64) * 1.7)));
            k_7025 = m::sin((((self.g_t_6465.get() * 0.9) + ((y_7022 as f64) * 2.9)) + 1.0));
            w_7026 = (5 + i64f(m::round((((q_7023 as f64) * 0.3) + (2.2 * n_7024)))));
            s_7027 = (1.0 - (self.g_chop_6487.get() * 0.35));
            self.f_hl_942_0(i64f(m::round((((x0_7019 as f64) - ((w_7026 as f64) / 2.0)) + (k_7025 * (0.4 + ((q_7023 as f64) * 0.09)))))), y_7022, w_7026, &col_7021, ((a_7020 * 0.85) * s_7027));
            if (((i32i(y_7022) & i32i(1)) != 0) && (k_7025 > 0.0)) {
                self.f_hl_942_0(i64f(m::round((((x0_7019 + (if (n_7024 > 0.0) { 6 } else { (-10) })) as f64) + ((q_7023 as f64) * 0.1)))), y_7022, 4, &col_7021, ((a_7020 * 0.5) * s_7027));
            }
            y_7022 = y_7022 + 1;
        }
    }

    fn f_hl_942_1(&self, x_6622: i64, y_6623: i64, w_6624: i64, c_6625: [f64; 3], a_6626: f64) {
        self.f_rect_940_1(x_6622, y_6623, w_6624, 1, c_6625, a_6626);
    }

    fn f_crest_1015(&self, i_7028: i64, lt_7029: &Arr<f64>, deep_7030: &Arr<f64>) {
        let mut q_7031: f64 = f64::NAN;
        let mut y_7032: i64 = 0;
        let mut z_7033: f64 = f64::NAN;
        let mut u_7034: f64 = f64::NAN;
        let mut w_7035: i64 = 0;
        let mut x_7036: i64 = 0;
        q_7031 = self.f_hsh_938_1(((i_7028 as f64) * 6.1));
        y_7032 = i64f(m::round((((25 + 3) as f64) + ((q_7031 * q_7031) * 32.0))));
        z_7033 = (0.5 + q_7031);
        u_7034 = m::sin(((self.g_t_6465.get() * 0.8) + ((i_7028 as f64) * 2.1)));
        if ((u_7034 < 0.0) || (self.f_hsh_938_1(((i_7028 as f64) * 9.1)) > (self.g_chop_6487.get() * 1.1))) {
            return;
        }
        x_7036 = i64f(m::round((self.f_wrap_950_1((((self.f_hsh_938_1(((i_7028 as f64) * 5.1)) * 180.0) - (self.g_VS_6489.get() * 0.12)) + (self.g_t_6465.get() * (6.0 + (5.0 * z_7033)))), 180) - 30.0)));;
        w_7035 = i64f(m::round(((3.0 + (9.0 * z_7033)) * u_7034)));;
        self.f_hl_942_1(x_7036, y_7032, w_7035, [255.0, 255.0, 255.0], (0.9 * m::min(1.0, (u_7034 * 2.0))));
        self.f_hl_942_1((x_7036 + (i32i(w_7035) >> (1 & 31))), (y_7032 - 1), i64f(m::round(((w_7035 as f64) * 0.45))), [255.0, 255.0, 255.0], (0.8 * m::min(1.0, (u_7034 * 2.0))));
        self.f_hl_942_0(((x_7036 - w_7035) - 1), (y_7032 + 1), w_7035, &lt_7029, (0.4 * u_7034));
        if (w_7035 > 5) {
            self.f_hl_942_0((x_7036 + 1), (y_7032 + 1), (w_7035 - 1), &deep_7030, 0.5);
        }
    }

    fn f_sea_1013(&self) {
        let mut y_7010: i64 = 0;
        let mut q_7011: f64 = f64::NAN;
        let mut c_7012: Arr<f64> = <Arr<f64>>::u();
        let mut i_7013: i64 = 0;
        let mut x_7014: i64 = 0;
        let mut top_7015: Arr<f64> = <Arr<f64>>::u();
        let mut deep_7016: Arr<f64> = <Arr<f64>>::u();
        let mut lt_7017: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7018: f64 = f64::NAN;
        let mut y_2_10446: i64 = 0;
        let mut y_3_10447: i64 = 0;
        let mut q_3_10449: f64 = f64::NAN;
        let mut q_4_10450: f64 = f64::NAN;
        let mut i_3_10453: i64 = 0;
        let mut i_4_10454: i64 = 0;
        let mut x_3_10456: f64 = f64::NAN;
        top_7015 = self.f_mix_939(&self.g_SK_6469.r().get(2), &self.g_WQ_6472.get(), 0.45);
        deep_7016 = self.f_mix_939(&self.g_WQ_6472.get(), &Arr::of(vec![16.0, 48.0, 104.0]), (0.1 + (0.08 * self.g_D_6461.get())));
        lt_7017 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        gl_7018 = self.f_clamp_936_1(((self.g_SUN_6476.get() * (self.g_D_6461.get() + self.g_U_6462.get())) + (self.g_MOON_6477.get() * self.g_N_6463.get())), 0, 1);
        y_7010 = (25 + 1);;
        'l1: while (y_7010 < 64) {
            q_7011 = ((i64f(m::floor((m::pow((((y_7010 - 25) as f64) / 38.0), 0.7) * 8.0))) as f64) / 8.0);;
            c_7012 = (if (q_7011 < 0.5) { self.f_mix_939(&top_7015, &self.g_WQ_6472.get(), (q_7011 * 2.0)) } else { self.f_mix_939(&self.g_WQ_6472.get(), &deep_7016, ((q_7011 * 2.0) - 1.0)) });;
            self.f_hl_942_0(0, y_7010, 128, &c_7012, f64::NAN);
            y_7010 = y_7010 + 1;
        }
        self.f_hl_942_0(0, (25 + 1), 128, &self.f_mix_939(&top_7015, &deep_7016, 0.35), 0.5);
        if ((self.g_U_6462.get() * self.g_SUN_6476.get()) > 0.05) {
            self.f_path_1014_0(27, (self.g_U_6462.get() * self.g_SUN_6476.get()), &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 240.0, 168.0]), 0.5));
        }
        if ((self.g_N_6463.get() * self.g_MOON_6477.get()) > 0.05) {
            self.f_path_1014_0(74, ((self.g_N_6463.get() * self.g_MOON_6477.get()) * 0.9), &self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])));
        }
        if ((gl_7018 > 0.05) && (self.g_D_6461.get() > 0.02)) {
            i_7013 = 0;;
            'l2: while (i_7013 < 54) {
                y_2_10446 = ((25 + 2) + i64f(m::floor((self.f_hsh_938_1(((i_7013 as f64) * 7.7)) * 34.0))));;
                x_7014 = i64f(m::floor((self.f_hsh_938_1(((i_7013 as f64) * 3.3)) * 124.0)));;
                q_3_10449 = m::sin(((self.g_t_6465.get() * (0.9 + self.f_hsh_938_0(i_7013))) + ((i_7013 as f64) * 2.4)));;
                if (q_3_10449 > 0.0) {
                    self.f_hl_942_1(x_7014, y_2_10446, (2 + (i32i((y_2_10446 - 25)) >> (3 & 31))), [255.0, 255.0, 255.0], ((((q_3_10449 * 0.75) * gl_7018) * self.g_D_6461.get()) * (1.0 - (self.g_chop_6487.get() * 0.7))));
                }
                i_7013 = i_7013 + 1;
            }
        }
        i_3_10453 = 0;;
        'l3: while (i_3_10453 < 18) {
            q_4_10450 = self.f_hsh_938_1(((i_3_10453 as f64) * 5.7));;
            y_3_10447 = ((25 + 3) + i64f(m::floor((q_4_10450 * 30.0))));;
            x_3_10456 = (self.f_wrap_950_1((((self.f_hsh_938_1(((i_3_10453 as f64) * 3.9)) * 170.0) - (self.g_VS_6489.get() * (0.0625 + (0.08 * q_4_10450)))) + ((self.g_t_6465.get() * self.g_WD_6478.get()) * 4.0)), 170) - 26.0);;
            self.f_hl_942_0(i64f(m::round(x_3_10456)), y_3_10447, (6 + i64f(m::round((q_4_10450 * 13.0)))), &(if ((i32i(i_3_10453) & i32i(1)) != 0) { lt_7017.clone() } else { deep_7016.clone() }), (if ((i32i(i_3_10453) & i32i(1)) != 0) { 0.24 } else { 0.3 }));
            i_3_10453 = i_3_10453 + 1;
        }
        if (self.g_chop_6487.get() > 0.04) {
            i_4_10454 = 0;;
            'l4: while (i_4_10454 < 22) {
                self.f_crest_1015(i_4_10454, &lt_7017, &deep_7016);
                i_4_10454 = i_4_10454 + 1;
            }
        }
    }

    fn f_ships_1016(&self) {
        let mut y_7037: i64 = 0;
        let mut x_7038: i64 = 0;
        let mut c_7039: Arr<f64> = <Arr<f64>>::u();
        let mut d_7040: Arr<f64> = <Arr<f64>>::u();
        let mut n_7041: f64 = f64::NAN;
        let mut i_7042: i64 = 0;
        let mut e_7043: i64 = 0;
        let mut o_7044: f64 = f64::NAN;
        let mut d_2_10462: i64 = 0;
        let mut x_2_10463: i64 = 0;
        let mut x_3_10464: i64 = 0;
        let mut i_2_10465: i64 = 0;
        y_7037 = i64f(m::round((self.g_HGT_6493.get() * 0.045)));
        c_7039 = self.f_A_1004(&Arr::of(vec![252.0, 252.0, 252.0]), 0.6);
        d_7040 = self.f_A_1004(&Arr::of(vec![220.0, 108.0, 96.0]), 0.6);
        n_7041 = m::max(self.g_NLIT_6482.get(), 0.0);
        o_7044 = (self.g_VS_6489.get() * 0.0625);
        x_7038 = i64f(m::round((self.f_wrap_950_1(((90.0 - o_7044) - (self.g_t_6465.get() * 0.7)), 260) - 40.0)));;
        self.f_hl_942_0(x_7038, (25 - 1), 19, &d_7040, f64::NAN);
        self.f_hl_942_0((x_7038 + 1), 25, 17, &d_7040, f64::NAN);
        self.f_hl_942_0((x_7038 + 3), (25 - 2), 10, &self.f_A_1004(&Arr::of(vec![240.0, 192.0, 112.0]), 0.6), f64::NAN);
        self.f_rect_940_0((x_7038 + 14), (25 - 5), 3, 4, &c_7039, f64::NAN);
        if (n_7041 > 0.3) {
            self.f_px_941_0((x_7038 + 15), (25 - 4), [255.0, 224.0, 160.0], n_7041);
        }
        x_2_10463 = i64f(m::round((self.f_wrap_950_1(((150.0 - (self.g_VS_6489.get() * 0.09)) + (self.g_t_6465.get() * 2.1)), 300) - 60.0)));;
        i_7042 = ((25 + 5) + y_7037);;
        self.f_hl_942_0(x_2_10463, i_7042, 16, &c_7039, f64::NAN);
        self.f_hl_942_0((x_2_10463 + 1), (i_7042 + 1), 14, &self.f_A_1004(&Arr::of(vec![72.0, 164.0, 160.0]), 0.4), f64::NAN);
        self.f_hl_942_0((x_2_10463 + 3), (i_7042 - 1), 10, &(if (n_7041 > 0.3) { self.f_mix_939(&c_7039, &Arr::of(vec![255.0, 216.0, 128.0]), n_7041) } else { self.f_A_1004(&Arr::of(vec![128.0, 176.0, 204.0]), 0.4) }), f64::NAN);
        self.f_hl_942_0((x_2_10463 + 3), (i_7042 - 2), 11, &c_7039, f64::NAN);
        self.f_rect_940_0((x_2_10463 + 9), (i_7042 - 4), 2, 2, &self.f_A_1004(&Arr::of(vec![240.0, 160.0, 80.0]), 0.4), f64::NAN);
        self.f_hl_942_1((x_2_10463 - 8), (i_7042 + 1), 7, [255.0, 255.0, 255.0], 0.4);
        if (self.g_chop_6487.get() < 0.5) {
            e_7043 = 0;;
            'l1: while (e_7043 < 3) {
                x_3_10464 = i64f(m::round((self.f_wrap_950_1(((((40 + (e_7043 * 71)) as f64) - (self.g_VS_6489.get() * 0.075)) - (self.g_t_6465.get() * (0.9 + (0.3 * (e_7043 as f64))))), 230) - 40.0)));;
                i_2_10465 = (((25 + 3) + (e_7043 * 2)) + i64f(m::round(((y_7037 as f64) * (0.6 + ((e_7043 as f64) * 0.3))))));;
                d_2_10462 = 0;;
                'l2: while (d_2_10462 < (5 + e_7043)) {
                    self.f_hl_942_0((x_3_10464 + 1), (((i_2_10465 - 6) - e_7043) + d_2_10462), (1 + i64f(m::round(((d_2_10462 as f64) * 0.6)))), &(if (e_7043 == 1) { self.f_A_1004(&Arr::of(vec![255.0, 212.0, 156.0]), 0.3) } else { self.f_A_1004(&Arr::of(vec![255.0, 255.0, 255.0]), 0.3) }), f64::NAN);
                    d_2_10462 = d_2_10462 + 1;
                }
                self.f_hl_942_0((x_3_10464 - 1), (i_2_10465 - 1), 6, &self.f_A_1004(&Arr::of(vec![108.0, 124.0, 168.0]), 0.3), f64::NAN);
                e_7043 = e_7043 + 1;
            }
        }
    }

    fn f_bank_1019_0(&self, y0_7075: f64, amp_7076: i64, sp_7077: f64, sd_7078: i64, a_7079: f64) {
        let mut x_7080: i64 = 0;
        let mut y_7081: i64 = 0;
        let mut h_7082: f64 = f64::NAN;
        let mut c_7083: Arr<f64> = <Arr<f64>>::u();
        if (a_7079 < 0.02) {
            return;
        }
        c_7083 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (((0.55 * self.g_D_6461.get()) + (0.12 * self.g_U_6462.get())) + (0.06 * self.g_N_6463.get())));
        x_7080 = 0;;
        'l1: while (x_7080 < 128) {
            h_7082 = ((y0_7075 - ((amp_7076 as f64) * self.f_n1_948_0(((((x_7080 as f64) + ((self.g_t_6465.get() * sp_7077) * 6.0)) + ((self.g_VS_6489.get() * sp_7077) * 0.3)) / 26.0), sd_7078))) - (((amp_7076 as f64) * 0.4) * self.f_n1_948_0((((x_7080 as f64) + ((self.g_t_6465.get() * sp_7077) * 9.0)) / 9.0), (sd_7078 + 1))));;
            y_7081 = i64f(m::floor(h_7082));;
            self.f_vl_943_0(x_7080, (y_7081 - 2), 2, &c_7083, (a_7079 * 0.4));
            self.f_vl_943_0(x_7080, y_7081, 3, &c_7083, (a_7079 * 0.75));
            self.f_vl_943_0(x_7080, (y_7081 + 3), ((64 - y_7081) - 3), &c_7083, a_7079);
            x_7080 = x_7080 + 1;
        }
    }

    fn f_funY_989_1(&self, x_6868: f64) -> i64 {
        return i64f(m::round(self.f_lerp_937_1((40 - 22), (40 - 5), ((x_6868 - 128.0) / 31.0))));
    }

    fn f_funicular_1020(&self) {
        let mut o_7084: i64 = 0;
        let mut y0_7085: i64 = 0;
        let mut q_7086: f64 = f64::NAN;
        let mut i_7087: i64 = 0;
        let mut x_7088: i64 = 0;
        let mut u_7089: f64 = f64::NAN;
        let mut y_7090: i64 = 0;
        o_7084 = i64f(m::round((self.g_VS_6489.get() * 0.125)));
        y0_7085 = i64f(m::round((self.g_HGT_6493.get() * 0.1)));
        q_7086 = (0.5 - (0.5 * m::cos((self.g_t_6465.get() * 0.16))));
        i_7087 = 0;;
        'l1: while (i_7087 < 2) {
            'c1: {
                u_7089 = (131.0 + (24.0 * (if (i_7087 != 0) { (1.0 - q_7086) } else { q_7086 })));;
                x_7088 = i64f(m::round(self.f_wrap_950_1((u_7089 - (o_7084 as f64)), 360)));;
                if (x_7088 > 200) {
                    x_7088 = (x_7088 - 360);;
                }
                if ((x_7088 < (-6)) || (x_7088 > 128)) {
                    break 'c1;
                }
                y_7090 = (((self.f_funY_989_1(u_7089) + y0_7085) - 3) - (if (i_7087 != 0) { 0 } else { 1 }));;
                self.f_rect_940_0(x_7088, y_7090, 4, 3, &(if (i_7087 != 0) { self.f_A_1004(&Arr::of(vec![252.0, 244.0, 220.0]), 0.4) } else { self.f_A_1004(&Arr::of(vec![240.0, 96.0, 88.0]), 0.4) }), f64::NAN);
                self.f_hl_942_0((x_7088 + 1), (y_7090 + 1), 2, &(if (self.g_NLIT_6482.get() > 0.4) { self.f_mix_939(&self.f_A_1004(&Arr::of(vec![144.0, 188.0, 216.0]), 0.4), &Arr::of(vec![255.0, 220.0, 136.0]), self.g_NLIT_6482.get()) } else { self.f_A_1004(&Arr::of(vec![144.0, 188.0, 216.0]), 0.4) }), f64::NAN);
            }
            i_7087 = i_7087 + 1;
        }
    }

    fn f_glow_945_1(&self, cx_6640: f64, cy_6641: i64, r_6642: i64, col_6643: &Arr<f64>, a_6644: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6645: i64 = 0;
        let mut j_6646: i64 = 0;
        let mut d_6647: i64 = 0;
        let mut x_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut p_6650: i64 = 0;
        let mut r2_6651: i64 = 0;
        let mut cx_2_10247: i64 = 0;
        let mut cy_2_10248: i64 = 0;
        let mut col_2_10249: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10253: f64 = f64::NAN;
        if (a_6644 < 0.02) {
            return;
        }
        col_2_10249 = self.f_C_1(&col_6643);;
        cx_2_10247 = i64f(m::round(cx_6640));;
        cy_2_10248 = cy_6641;;
        if ((((cx_2_10247 < (-r_6642)) || (cx_2_10247 > (128 + r_6642))) || (cy_2_10248 < (-r_6642))) || (cy_2_10248 > (64 + r_6642))) {
            return;
        }
        r2_6651 = (r_6642 * r_6642);
        j_6646 = (-r_6642);;
        'l1: while (j_6646 <= r_6642) {
            'c1: {
                y_6649 = (cy_2_10248 + j_6646);;
                if ((y_6649 < 0) || (y_6649 >= 64)) {
                    break 'c1;
                }
                i_6645 = (-r_6642);;
                'l2: while (i_6645 <= r_6642) {
                    'c2: {
                        x_6648 = (cx_2_10247 + i_6645);;
                        d_6647 = ((i_6645 * i_6645) + (j_6646 * j_6646));;
                        if (((d_6647 > r2_6651) || (x_6648 < 0)) || (x_6648 >= 128)) {
                            break 'c2;
                        }
                        d_2_10253 = (a_6644 * (1.0 - (m::sqrt((d_6647 as f64)) / (r_6642 as f64))));;
                        p_6650 = (((y_6649 * 128) + x_6648) * 3);;
                        { let t0 = p_6650; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(p_6650)) as f64) * col_2_10249.get(0)) / 255.0) * d_2_10253)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_6650 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 1))) as f64) * col_2_10249.get(1)) / 255.0) * d_2_10253)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_6650 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 2))) as f64) * col_2_10249.get(2)) / 255.0) * d_2_10253)); l_g_fb_5.set(t6, t8);  };
                    }
                    i_6645 = i_6645 + 1;
                }
            }
            j_6646 = j_6646 + 1;
        }
    }

    fn f_px_941_1(&self, x_6617: f64, y_6618: i64, c_6619: &Arr<f64>, a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619.clone();
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = i64f(m::floor(x_6617));;
        y_2_10245 = y_6618;;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619.get(0));;
            l_g_fb_5.set((p_6621 + 1), c_6619.get(1));;
            l_g_fb_5.set((p_6621 + 2), c_6619.get(2));;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619.get(0) - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619.get(1) - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619.get(2) - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_plume_1022_0(&self, x_7101: f64, y_7102: i64, w_7103: i64, hh_7104: f64, q_7105: f64, sd_7106: i64, c_7107: &Arr<f64>) {
        let mut j_7108: i64 = 0;
        let mut k_7109: i64 = 0;
        let mut h_7110: i64 = 0;
        let mut e_7111: f64 = f64::NAN;
        let mut v_7112: f64 = f64::NAN;
        let mut f_7113: f64 = f64::NAN;
        let mut c2_7114: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7115: Arr<f64> = <Arr<f64>>::u();
        f_7113 = m::sin((m::min(1.0, (q_7105 * 1.05)) * 3.141592653589793));
        c2_7114 = self.f_mix_939(&c_7107, &self.g_WQ_6472.get(), 0.35);
        c3_7115 = self.f_mix_939(&c_7107, &self.g_WQ_6472.get(), 0.6);
        j_7108 = 0;;
        'l1: while (j_7108 < w_7103) {
            e_7111 = m::pow(m::min(m::min(1.0, (((j_7108 + 1) as f64) / ((w_7103 as f64) * 0.3))), (((w_7103 - j_7108) as f64) / ((w_7103 as f64) * 0.45))), 0.6);;
            h_7110 = i64f(m::round((((hh_7104 * f_7113) * e_7111) * ((0.35 + (0.75 * self.f_n1_948_0(((j_7108 as f64) / 4.1), sd_7106))) + (0.22 * (self.f_hsh_938_1(((((i32i(j_7108) >> (1 & 31)) as f64) * 3.7) + (sd_7106 as f64))) - 0.3))))));;
            k_7109 = 0;;
            'l2: while (k_7109 < h_7110) {
                'c2: {
                    v_7112 = (self.f_n1_948_0((((j_7108 as f64) * 0.62) + ((k_7109 as f64) * 0.1)), (sd_7106 + 9)) + (0.35 * (((k_7109 as f64) / (h_7110 as f64)) - 0.4)));;
                    if (((k_7109 as f64) > ((h_7110 as f64) * 0.7)) && (v_7112 < 0.42)) {
                        break 'c2;
                    }
                    self.f_px_941_1(((x_7101 + (j_7108 as f64)) + (i64f(m::round(((k_7109 as f64) * 0.34))) as f64)), (y_7102 - k_7109), &(if ((k_7109 > (h_7110 - 2)) || (v_7112 > 0.58)) { c_7107.clone() } else { (if (v_7112 > 0.36) { c2_7114.clone() } else { c3_7115.clone() }) }), f64::NAN);
                }
                k_7109 = k_7109 + 1;
            }
            if (((h_7110 > 5) && (q_7105 > 0.3)) && ((j_7108 % 3) == 1)) {
                self.f_px_941_1((((x_7101 + (j_7108 as f64)) + (i64f(m::round(((h_7110 as f64) * 0.4))) as f64)) + 1.0), (((y_7102 - h_7110) - 1) - i64f(m::round(((q_7105 * 3.0) * self.f_hsh_938_0(j_7108))))), &c_7107, f64::NAN);
            }
            j_7108 = j_7108 + 1;
        }
    }

    fn f_mole_1021(&self) {
        let mut o_7091: i64 = 0;
        let mut y0_7092: i64 = 0;
        let mut x_7093: f64 = f64::NAN;
        let mut i_7094: f64 = f64::NAN;
        let mut a_7095: f64 = f64::NAN;
        let mut q_7096: f64 = f64::NAN;
        let mut k_7098: i64 = 0;
        let mut c_7099: Arr<f64> = <Arr<f64>>::u();
        let mut v_7100: i64 = 0;
        o_7091 = i64f(m::round((self.g_VS_6489.get() * 0.125)));
        y0_7092 = (i64f(m::round((self.g_HGT_6493.get() * 0.1))) + 40);
        x_7093 = self.f_wrap_950_0((292 - o_7091), 360);
        c_7099 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        if (x_7093 > 220.0) {
            x_7093 = (x_7093 - 360.0);;
        }
        a_7095 = (self.f_clamp_936_1((self.g_NLIT_6482.get() * 1.2), 0, 1) * m::pow((0.5 + (0.5 * m::sin((self.g_t_6465.get() * 1.05)))), 3.0));;
        self.f_glow_945_1((x_7093 + 1.0), (y0_7092 - 15), 9, &Arr::of(vec![255.0, 232.0, 160.0]), (a_7095 * 0.9));
        if (self.g_w1_6467.r().d[0].get() < 0.1) {
            return;
        }
        k_7098 = 0;;
        'l1: while (k_7098 < 3) {
            'c1: {
                q_7096 = self.f_wrap_950_1(((self.g_t_6465.get() / 4.4) + ((k_7098 as f64) * 0.37)), 1);;
                v_7100 = i64f(m::floor(((self.g_t_6465.get() / 4.4) + ((k_7098 as f64) * 0.37))));;
                q_7096 = (q_7096 / 0.6);;
                if (q_7096 > 1.0) {
                    break 'c1;
                }
                i_7094 = ((x_7093 + 4.0) + (i64f(m::floor((self.f_hsh_938_1((((v_7100 as f64) * 3.1) + (k_7098 as f64))) * 34.0))) as f64));;
                self.f_plume_1022_0(i_7094, (y0_7092 - 2), 15, (17.0 * self.g_w1_6467.r().d[0].get()), q_7096, (v_7100 + (k_7098 * 7)), &c_7099);
            }
            k_7098 = k_7098 + 1;
        }
    }

    fn f_bank_1019_1(&self, y0_7075: i64, amp_7076: i64, sp_7077: f64, sd_7078: i64, a_7079: f64) {
        let mut x_7080: i64 = 0;
        let mut y_7081: i64 = 0;
        let mut h_7082: f64 = f64::NAN;
        let mut c_7083: Arr<f64> = <Arr<f64>>::u();
        if (a_7079 < 0.02) {
            return;
        }
        c_7083 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (((0.55 * self.g_D_6461.get()) + (0.12 * self.g_U_6462.get())) + (0.06 * self.g_N_6463.get())));
        x_7080 = 0;;
        'l1: while (x_7080 < 128) {
            h_7082 = (((y0_7075 as f64) - ((amp_7076 as f64) * self.f_n1_948_0(((((x_7080 as f64) + ((self.g_t_6465.get() * sp_7077) * 6.0)) + ((self.g_VS_6489.get() * sp_7077) * 0.3)) / 26.0), sd_7078))) - (((amp_7076 as f64) * 0.4) * self.f_n1_948_0((((x_7080 as f64) + ((self.g_t_6465.get() * sp_7077) * 9.0)) / 9.0), (sd_7078 + 1))));;
            y_7081 = i64f(m::floor(h_7082));;
            self.f_vl_943_0(x_7080, (y_7081 - 2), 2, &c_7083, (a_7079 * 0.4));
            self.f_vl_943_0(x_7080, y_7081, 3, &c_7083, (a_7079 * 0.75));
            self.f_vl_943_0(x_7080, (y_7081 + 3), ((64 - y_7081) - 3), &c_7083, a_7079);
            x_7080 = x_7080 + 1;
        }
    }

    fn f_blitv_1018_0(&self, o_7059: &Ta<u16>, off_7060: i64, pal_7061: &Ta<u8>, len_7062: i64, hh_7063: i64, top_7064: &Ta<i32>, y0_7065: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7066: i64 = 0;
        let mut y_7067: i64 = 0;
        let mut X_7068: f64 = f64::NAN;
        let mut a_7069: i64 = 0;
        let mut b_7070: i64 = 0;
        let mut i_7071: i64 = 0;
        let mut p_7072: i64 = 0;
        let mut q_7073: i64 = 0;
        let mut yy_7074: i64 = 0;
        x_7066 = 0;;
        'l1: while (x_7066 < 128) {
            X_7068 = self.f_wrap_950_0((x_7066 + off_7060), len_7062);;
            yy_7074 = (top_7064.getif(X_7068) + y0_7065);;
            X_7068 = (X_7068 * (hh_7063 as f64));;
            a_7069 = (if (yy_7074 < 0) { (-yy_7074) } else { 0 });;
            b_7070 = hh_7063.min((64 - yy_7074));;
            y_7067 = a_7069;; p_7072 = ((((yy_7074 + a_7069) * 128) + x_7066) * 3);;
            'l2: while (y_7067 < b_7070) {
                if ({ let a_ = o_7059.getif((X_7068 + (y_7067 as f64))); i_7071 = a_; a_ } != 0) {
                    q_7073 = (i_7071 * 3);;
                    l_g_fb_5.seti(p_7072, pal_7061.geti(q_7073));;
                    l_g_fb_5.seti((p_7072 + 1), pal_7061.geti((q_7073 + 1)));;
                    l_g_fb_5.seti((p_7072 + 2), pal_7061.geti((q_7073 + 2)));;
                } else {
                    if ((hh_7063 == 74) && (y_7067 > 30)) {
                    }
                }
                y_7067 = y_7067 + 1; p_7072 = (p_7072 + (128 * 3));;
            }
            x_7066 = x_7066 + 1;
        }
    }

    fn f_pose_1036_0(&self, xs_7252: f64, off_7253: i64, wb_7254: i64) -> R<S27> {
        let mut a_7255: f64 = f64::NAN;
        let mut b_7256: f64 = f64::NAN;
        let mut n_7257: f64 = f64::NAN;
        a_7255 = ((self.f_gy_953_0((((xs_7252 - 82.0) + self.g_VS_6489.get()) - (wb_7254 as f64))) - self.g_CYF_6492.get()) + (off_7253 as f64));
        b_7256 = ((self.f_gy_953_0((((xs_7252 - 82.0) + self.g_VS_6489.get()) + (wb_7254 as f64))) - self.g_CYF_6492.get()) + (off_7253 as f64));
        n_7257 = m::atan2((b_7256 - a_7255), ((2 * wb_7254) as f64));
        return R::new(S27 { x_: Cell::new(xs_7252), y_: Cell::new(((a_7255 + b_7256) / 2.0)), c_: Cell::new(m::cos(n_7257)), s_: Cell::new(m::sin(n_7257)) });
    }

    fn f_scrX_1024(&self, w_7122: f64) -> f64 {
        let mut x_7123: f64 = f64::NAN;
        x_7123 = self.f_wrap_950_1((w_7122 - self.g_CX3_6490.get()), 2880);
        return (if (x_7123 > (2880.0 / 2.0)) { (x_7123 - 2880.0) } else { x_7123 });
    }

    fn f_rect_940_2(&self, x_6601: f64, y_6602: f64, w_6603: i64, h_6604: f64, c_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605.clone();
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = i64f(m::floor(x_6601));
        y0_6608 = i64f(m::floor(y_6602));
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + i64f(m::ceil(h_6604)));
        r_6614 = c_6605.get(0);
        g_6615 = c_6605.get(1);
        b_6616 = c_6605.get(2);
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_vl_943_1(&self, x_6627: f64, y_6628: f64, h_6629: f64, c_6630: &Arr<f64>, a_6631: f64) {
        self.f_rect_940_2(x_6627, y_6628, 1, h_6629, &c_6630, a_6631);
    }

    fn f_px_941_2(&self, x_6617: i64, y_6618: i64, c_6619: &Arr<f64>, a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619.clone();
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = x_6617;;
        y_2_10245 = y_6618;;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619.get(0));;
            l_g_fb_5.set((p_6621 + 1), c_6619.get(1));;
            l_g_fb_5.set((p_6621 + 2), c_6619.get(2));;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619.get(0) - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619.get(1) - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619.get(2) - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_thin_946(&self, x0_6652: f64, y0_6653: f64, x1_6654: f64, y1_6655: f64, c_6656: &Arr<f64>, a_6657: f64, w_6658: f64) {
        let mut x0_6652 = x0_6652;
        let mut y0_6653 = y0_6653;
        let mut x1_6654 = x1_6654;
        let mut y1_6655 = y1_6655;
        let mut c_6656 = c_6656.clone();
        let mut dx_6659: f64 = f64::NAN;
        let mut dy_6660: f64 = f64::NAN;
        let mut st_6661: bool = false;
        let mut n_6662: i64 = 0;
        let mut i_6663: i64 = 0;
        let mut u_6664: f64 = f64::NAN;
        let mut f_6665: f64 = f64::NAN;
        let mut q_6666: f64 = f64::NAN;
        let mut w_2_10256: f64 = f64::NAN;
        let mut q_2_10257: f64 = f64::NAN;
        let mut q_4_10259: f64 = f64::NAN;
        let mut q_5_10260: f64 = f64::NAN;
        dx_6659 = (x1_6654 - x0_6652);
        dy_6660 = (y1_6655 - y0_6653);
        st_6661 = (m::abs(dy_6660) > m::abs(dx_6659));
        if st_6661 {
            q_6666 = x0_6652;;
            x0_6652 = y0_6653;;
            y0_6653 = q_6666;;
            q_2_10257 = x1_6654;;
            x1_6654 = y1_6655;;
            y1_6655 = q_2_10257;;
        }
        if (x0_6652 > x1_6654) {
            q_4_10259 = x0_6652;;
            x0_6652 = x1_6654;;
            x1_6654 = q_4_10259;;
            q_5_10260 = y0_6653;;
            y0_6653 = y1_6655;;
            y1_6655 = q_5_10260;;
        }
        w_2_10256 = ({ let t0 = w_6658; if tr(t0) { t0 } else { 1.0 } } / 2.0);;
        i_6663 = i64f(m::round(x0_6652));;
        'l1: while (i_6663 <= i64f(m::round(x1_6654))) {
            u_6664 = (if ((x1_6654 - x0_6652) < 0.01) { y0_6653 } else { self.f_lerp_937_0(y0_6653, y1_6655, self.f_clamp_936_1((((i_6663 as f64) - x0_6652) / (x1_6654 - x0_6652)), 0, 1)) });;
            n_6662 = i64f(m::floor((u_6664 - w_2_10256)));;
            'l2: while (n_6662 <= i64f(m::floor((u_6664 + w_2_10256)))) {
                f_6665 = (m::min(((n_6662 + 1) as f64), (u_6664 + w_2_10256)) - m::max((n_6662 as f64), (u_6664 - w_2_10256)));;
                if (f_6665 > 0.04) {
                    if st_6661 {
                        self.f_px_941_2(n_6662, i_6663, &c_6656, (f_6665 * a_6657));
                    } else {
                        self.f_px_941_2(i_6663, n_6662, &c_6656, (f_6665 * a_6657));
                    }
                }
                n_6662 = n_6662 + 1;
            }
            i_6663 = i_6663 + 1;
        }
    }

    fn f_rect_940_3(&self, x_6601: f64, y_6602: f64, w_6603: i64, h_6604: i64, c_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605.clone();
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = i64f(m::floor(x_6601));
        y0_6608 = i64f(m::floor(y_6602));
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605.get(0);
        g_6615 = c_6605.get(1);
        b_6616 = c_6605.get(2);
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_hl_942_2(&self, x_6622: f64, y_6623: f64, w_6624: i64, c_6625: &Arr<f64>, a_6626: f64) {
        self.f_rect_940_3(x_6622, y_6623, w_6624, 1, &c_6625, a_6626);
    }

    fn f_boats_1023(&self) {
        let mut i_7116: i64 = 0;
        let mut j_7117: i64 = 0;
        let mut x_7118: f64 = f64::NAN;
        let mut y_7119: f64 = f64::NAN;
        let mut e_7120: R<S29> = <R<S29>>::u();
        let mut b_7121: f64 = f64::NAN;
        i_7116 = 0;;
        'l1: while (i_7116 < 4) {
            'c1: {
                e_7120 = self.g_BOAT_6525.get(i_7116);;
                x_7118 = self.f_scrX_1024(self.f_X_955_1(e_7120._0_.get()));;
                if ((x_7118 < -24.0) || (x_7118 > ((128 + 24) as f64))) {
                    break 'c1;
                }
                b_7121 = (m::sin(((self.g_t_6465.get() * (0.9 + (self.g_WD_6478.get() * 0.8))) + ((i_7116 * 2) as f64))) * (0.6 + (1.6 * self.g_chop_6487.get())));;
                y_7119 = ((((self.g_GI_6387.r().getif(self.f_X_955_1(e_7120._0_.get())) as f64) - self.g_CY3_6491.get()) - 13.0) + (i64f(m::round(b_7121)) as f64));;
                self.f_vl_943_1((x_7118 + 9.0), (y_7119 - e_7120._2_.get()), e_7120._2_.get(), &self.f_A_1004(&Arr::of(vec![168.0, 140.0, 148.0]), f64::NAN), f64::NAN);
                self.f_thin_946((x_7118 + 9.0), (y_7119 - e_7120._2_.get()), (x_7118 + 1.0), (y_7119 - 3.0), &self.f_A_1004(&Arr::of(vec![208.0, 196.0, 208.0]), f64::NAN), 0.7, 0.7);
                self.f_thin_946((x_7118 + 9.0), (y_7119 - e_7120._2_.get()), (x_7118 + 19.0), (y_7119 - 3.0), &self.f_A_1004(&Arr::of(vec![208.0, 196.0, 208.0]), f64::NAN), 0.7, 0.7);
                self.f_hl_942_2(x_7118, (y_7119 - 3.0), 20, &self.f_A_1004(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN), f64::NAN);
                j_7117 = 0;;
                'l2: while (j_7117 < 8) {
                    self.f_hl_942_2(((x_7118 + 1.0) + ((i32i(j_7117) >> (1 & 31)) as f64)), ((y_7119 - 2.0) + (j_7117 as f64)), (18 - j_7117), &self.f_A_1004(&e_7120._1_.get(), f64::NAN), f64::NAN);
                    j_7117 = j_7117 + 1;
                }
                self.f_rect_940_3((x_7118 + 11.0), (y_7119 - 6.0), 6, 3, &self.f_A_1004(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN), f64::NAN);
                self.f_hl_942_2((x_7118 + 12.0), (y_7119 - 5.0), 4, &(if (self.g_NLIT_6482.get() > 0.4) { self.f_mix_939(&self.f_A_1004(&Arr::of(vec![128.0, 168.0, 192.0]), f64::NAN), &Arr::of(vec![255.0, 220.0, 136.0]), self.g_NLIT_6482.get()) } else { self.f_A_1004(&Arr::of(vec![128.0, 168.0, 192.0]), f64::NAN) }), f64::NAN);
            }
            i_7116 = i_7116 + 1;
        }
    }

    fn f_px_941_3(&self, x_6617: f64, y_6618: f64, c_6619: &Arr<f64>, a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619.clone();
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = i64f(m::floor(x_6617));;
        y_2_10245 = i64f(m::floor(y_6618));;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619.get(0));;
            l_g_fb_5.set((p_6621 + 1), c_6619.get(1));;
            l_g_fb_5.set((p_6621 + 2), c_6619.get(2));;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619.get(0) - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619.get(1) - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619.get(2) - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_plume_1022_1(&self, x_7101: f64, y_7102: f64, w_7103: i64, hh_7104: f64, q_7105: f64, sd_7106: i64, c_7107: &Arr<f64>) {
        let mut j_7108: i64 = 0;
        let mut k_7109: i64 = 0;
        let mut h_7110: i64 = 0;
        let mut e_7111: f64 = f64::NAN;
        let mut v_7112: f64 = f64::NAN;
        let mut f_7113: f64 = f64::NAN;
        let mut c2_7114: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7115: Arr<f64> = <Arr<f64>>::u();
        f_7113 = m::sin((m::min(1.0, (q_7105 * 1.05)) * 3.141592653589793));
        c2_7114 = self.f_mix_939(&c_7107, &self.g_WQ_6472.get(), 0.35);
        c3_7115 = self.f_mix_939(&c_7107, &self.g_WQ_6472.get(), 0.6);
        j_7108 = 0;;
        'l1: while (j_7108 < w_7103) {
            e_7111 = m::pow(m::min(m::min(1.0, (((j_7108 + 1) as f64) / ((w_7103 as f64) * 0.3))), (((w_7103 - j_7108) as f64) / ((w_7103 as f64) * 0.45))), 0.6);;
            h_7110 = i64f(m::round((((hh_7104 * f_7113) * e_7111) * ((0.35 + (0.75 * self.f_n1_948_0(((j_7108 as f64) / 4.1), sd_7106))) + (0.22 * (self.f_hsh_938_1(((((i32i(j_7108) >> (1 & 31)) as f64) * 3.7) + (sd_7106 as f64))) - 0.3))))));;
            k_7109 = 0;;
            'l2: while (k_7109 < h_7110) {
                'c2: {
                    v_7112 = (self.f_n1_948_0((((j_7108 as f64) * 0.62) + ((k_7109 as f64) * 0.1)), (sd_7106 + 9)) + (0.35 * (((k_7109 as f64) / (h_7110 as f64)) - 0.4)));;
                    if (((k_7109 as f64) > ((h_7110 as f64) * 0.7)) && (v_7112 < 0.42)) {
                        break 'c2;
                    }
                    self.f_px_941_3(((x_7101 + (j_7108 as f64)) + (i64f(m::round(((k_7109 as f64) * 0.34))) as f64)), (y_7102 - (k_7109 as f64)), &(if ((k_7109 > (h_7110 - 2)) || (v_7112 > 0.58)) { c_7107.clone() } else { (if (v_7112 > 0.36) { c2_7114.clone() } else { c3_7115.clone() }) }), f64::NAN);
                }
                k_7109 = k_7109 + 1;
            }
            if (((h_7110 > 5) && (q_7105 > 0.3)) && ((j_7108 % 3) == 1)) {
                self.f_px_941_3((((x_7101 + (j_7108 as f64)) + (i64f(m::round(((h_7110 as f64) * 0.4))) as f64)) + 1.0), (((y_7102 - (h_7110 as f64)) - 1.0) - (i64f(m::round(((q_7105 * 3.0) * self.f_hsh_938_0(j_7108)))) as f64)), &c_7107, f64::NAN);
            }
            j_7108 = j_7108 + 1;
        }
    }

    fn f_surge_1072(&self) {
        let mut i_7555: i64 = 0;
        let mut q_7556: f64 = f64::NAN;
        let mut v_7557: i64 = 0;
        let mut x_7558: f64 = f64::NAN;
        let mut xw_7559: i64 = 0;
        let mut c_7560: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10752: f64 = f64::NAN;
        let mut x_3_10757: f64 = f64::NAN;
        c_7560 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        if (self.g_w1_6467.r().d[0].get() < 0.2) {
            return;
        }
        i_7555 = 0;;
        'l1: while (i_7555 < 5) {
            'c1: {
                q_7556 = ((self.g_t_6465.get() / 3.6) + ((i_7555 as f64) * 0.215));;
                v_7557 = i64f(m::floor(q_7556));;
                q_2_10752 = ((q_7556 - (v_7557 as f64)) / 0.62);;
                if (q_2_10752 > 1.0) {
                    break 'c1;
                }
                xw_7559 = ((i64f(m::floor(((((self.g_VS_6489.get() - 82.0) / 60.0) + 0.3) + ((i_7555 as f64) * 0.5)))) * 60) + i64f(m::floor((self.f_hsh_938_1((((v_7557 as f64) * 3.3) + (i_7555 as f64))) * 30.0))));;
                x_7558 = (2880.0 - self.f_wrap_950_0(xw_7559, 2880));;
                if ((x_7558 > 118.0) && (x_7558 < ((2880 - 118) as f64))) {
                    break 'c1;
                }
                x_3_10757 = self.f_scrX_1024(self.f_wrap_950_0(xw_7559, 2880));;
                self.f_plume_1022_1(x_3_10757, (((self.g_GI_6387.r().getif(self.f_wrap_950_0(xw_7559, 2880)) as f64) - self.g_CY3_6491.get()) - 9.0), 36, ((17.0 + (8.0 * self.f_hsh_938_0((v_7557 + i_7555)))) * self.g_w1_6467.r().d[0].get()), q_2_10752, ((v_7557 * 3) + i_7555), &c_7560);
            }
            i_7555 = i_7555 + 1;
        }
    }

    fn f_blitv_1018_1(&self, o_7059: &Ta<u16>, off_7060: f64, pal_7061: &Ta<u8>, len_7062: i64, hh_7063: i64, top_7064: &Ta<i32>, y0_7065: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7066: i64 = 0;
        let mut y_7067: f64 = f64::NAN;
        let mut X_7068: f64 = f64::NAN;
        let mut a_7069: f64 = f64::NAN;
        let mut b_7070: f64 = f64::NAN;
        let mut i_7071: i64 = 0;
        let mut p_7072: f64 = f64::NAN;
        let mut q_7073: i64 = 0;
        let mut yy_7074: f64 = f64::NAN;
        x_7066 = 0;;
        'l1: while (x_7066 < 128) {
            X_7068 = self.f_wrap_950_1(((x_7066 as f64) + off_7060), len_7062);;
            yy_7074 = ((top_7064.getif(X_7068) as f64) + y0_7065);;
            X_7068 = (X_7068 * (hh_7063 as f64));;
            a_7069 = (if (yy_7074 < 0.0) { (-yy_7074) } else { 0.0 });;
            b_7070 = m::min((hh_7063 as f64), (64.0 - yy_7074));;
            y_7067 = a_7069;; p_7072 = ((((yy_7074 + a_7069) * 128.0) + (x_7066 as f64)) * 3.0);;
            'l2: while (y_7067 < b_7070) {
                if ({ let a_ = o_7059.getif((X_7068 + y_7067)); i_7071 = a_; a_ } != 0) {
                    q_7073 = (i_7071 * 3);;
                    l_g_fb_5.setif(p_7072, pal_7061.geti(q_7073));;
                    l_g_fb_5.setif((p_7072 + 1.0), pal_7061.geti((q_7073 + 1)));;
                    l_g_fb_5.setif((p_7072 + 2.0), pal_7061.geti((q_7073 + 2)));;
                } else {
                    if ((hh_7063 == 74) && (y_7067 > 30.0)) {
                    }
                }
                y_7067 = y_7067 + 1.0; p_7072 = (p_7072 + ((128 * 3) as f64));;
            }
            x_7066 = x_7066 + 1;
        }
    }

    fn f_smoke_1027(&self) {
        let mut i_7153: i64 = 0;
        let mut j_7154: i64 = 0;
        let mut e_7155: [f64; 3] = <[f64; 3]>::u();
        let mut x_7156: f64 = f64::NAN;
        let mut y_7157: f64 = f64::NAN;
        let mut q_7158: f64 = f64::NAN;
        let mut a_7159: f64 = f64::NAN;
        let mut c_7160: Arr<f64> = <Arr<f64>>::u();
        a_7159 = self.f_clamp_936_1(((((((self.g_w1_6467.r().d[10].get() + self.g_w1_6467.r().d[11].get()) + (self.g_w1_6467.r().d[1].get() * 0.6)) + self.g_w1_6467.r().d[4].get()) + self.g_w1_6467.r().d[5].get()) + ((self.g_w1_6467.r().d[6].get() * 0.5) * (1.0 - self.g_D_6461.get()))) + (self.g_w1_6467.r().d[3].get() * 0.4)), 0, 1);
        c_7160 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        if (a_7159 < 0.05) {
            return;
        }
        i_7153 = 0;;
        'l1: while (i_7153 < self.g_STK_6404.len()) {
            'c1: {
                e_7155 = self.g_STK_6404.get(i_7153);;
                if tr((e_7155[2] % 2.0)) {
                    break 'c1;
                }
                x_7156 = self.f_scrX_1024(self.f_wrap_950_1(e_7155[0], 2880));;
                if ((x_7156 < -5.0) || (x_7156 > ((128 + 25) as f64))) {
                    break 'c1;
                }
                y_7157 = (e_7155[1] - self.g_CY3_6491.get());;
                j_7154 = 0;;
                'l2: while (j_7154 < 7) {
                    q_7158 = self.f_wrap_950_1((((self.g_t_6465.get() * 0.17) + ((j_7154 as f64) / 7.0)) + self.f_hsh_938_0(i_7153)), 1);;
                    self.f_hl_942_0(i64f(m::round(((x_7156 + (((q_7158 * q_7158) * 14.0) * (0.5 + self.g_WD_6478.get()))) + (m::sin(((q_7158 * 7.0) + (i_7153 as f64))) * 1.2)))), i64f(m::round((y_7157 - (q_7158 * 15.0)))), (2 + i64f(m::round((q_7158 * 3.0)))), &c_7160, (((a_7159 * 0.7) * m::min(1.0, (q_7158 * 6.0))) * (1.0 - q_7158)));
                    self.f_hl_942_0((i64f(m::round((x_7156 + (((q_7158 * q_7158) * 14.0) * (0.5 + self.g_WD_6478.get()))))) + 1), (i64f(m::round((y_7157 - (q_7158 * 15.0)))) - 1), (1 + i64f(m::round((q_7158 * 2.0)))), &c_7160, (((a_7159 * 0.55) * m::min(1.0, (q_7158 * 6.0))) * (1.0 - q_7158)));
                    j_7154 = j_7154 + 1;
                }
            }
            i_7153 = i_7153 + 1;
        }
    }

    fn f_streetPix_1029(&self) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let l_g_RD_6531 = self.g_RD_6531.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7190: i64 = 0;
        let mut y_7191: i64 = 0;
        let mut g_7192: f64 = f64::NAN;
        let mut k_7193: i64 = 0;
        let mut i_7194: i64 = 0;
        let mut p_7195: i64 = 0;
        let mut d_7196: i64 = 0;
        let mut xw_7197: f64 = f64::NAN;
        let mut r_7198: f64 = f64::NAN;
        let mut a_7199: f64 = f64::NAN;
        let mut b_7200: f64 = f64::NAN;
        let mut e_7201: f64 = f64::NAN;
        let mut f_7202: f64 = f64::NAN;
        let mut n_7203: i64 = 0;
        x_7190 = 0;;
        'l1: while (x_7190 < 128) {
            g_7192 = l_g_GS_6532.get(x_7190);;
            xw_7197 = ((x_7190 as f64) + self.g_CX3_6490.get());;
            n_7203 = 64.min(i64f(m::ceil((g_7192 + 9.0))));;
            y_7191 = 0.max(i64f(m::floor((g_7192 - 12.0))));;
            'l2: while (y_7191 < n_7203) {
                'c2: {
                    r_7198 = { let a_ = { let a_ = 1e-9; b_7200 = a_; a_ }; a_7199 = a_; a_ };;
                    e_7201 = 0.0;;
                    k_7193 = 0;;
                    'l3: while (k_7193 < 4) {
                        'c3: {
                            i_7194 = i64f(m::floor(((((((y_7191 as f64) + ((k_7193 as f64) / 4.0)) + 0.125) - g_7192) + 12.0) * 4.0)));;
                            if ((i_7194 < 0) || (i_7194 > 83)) {
                                break 'c3;
                            }
                            i_7194 = (i_7194 * 3);;
                            r_7198 = (r_7198 + l_g_RD_6531.get(i_7194));;
                            a_7199 = (a_7199 + l_g_RD_6531.get((i_7194 + 1)));;
                            b_7200 = (b_7200 + l_g_RD_6531.get((i_7194 + 2)));;
                            e_7201 = e_7201 + 1.0;
                        }
                        k_7193 = k_7193 + 1;
                    }
                    if !tr(e_7201) {
                        break 'c2;
                    }
                    d_7196 = i64f(m::floor((((y_7191 as f64) - g_7192) + 12.5)));;
                    f_7202 = (if (((d_7196 > 3) && (d_7196 < 17)) && (d_7196 != 12)) { (if (((xw_7197 + (((i32i(d_7196) >> (1 & 31)) * 4) as f64)) % 7.0) == 0.0) { 0.945 } else { (if ((((xw_7197 + (((i32i(d_7196) >> (1 & 31)) * 4) as f64)) % 7.0) < 3.0) && ((i32i(d_7196) & i32i(1)) != 0)) { 1.03 } else { 1.0 }) }) } else { (if ((d_7196 > 16) && (self.f_wrap_950_1(xw_7197, 10) == 0.0)) { 0.94 } else { 1.0 }) });;
                    f_7202 = (f_7202 * (1.0 / e_7201));;
                    p_7195 = (((y_7191 * 128) + x_7190) * 3);;
                    if (e_7201 < 4.0) {
                        e_7201 = (e_7201 / 4.0);;
                        { let t0 = p_7195; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_7198 * f_7202) - (l_g_fb_5.geti(p_7195) as f64)) * e_7201)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_7195 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((a_7199 * f_7202) - (l_g_fb_5.geti((p_7195 + 1)) as f64)) * e_7201)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_7195 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_7200 * f_7202) - (l_g_fb_5.geti((p_7195 + 2)) as f64)) * e_7201)); l_g_fb_5.set(t6, t8);  };
                    } else {
                        l_g_fb_5.set(p_7195, m::min(255.0, (r_7198 * f_7202)));;
                        l_g_fb_5.set((p_7195 + 1), m::min(255.0, (a_7199 * f_7202)));;
                        l_g_fb_5.set((p_7195 + 2), m::min(255.0, (b_7200 * f_7202)));;
                    }
                }
                y_7191 = y_7191 + 1;
            }
            x_7190 = x_7190 + 1;
        }
    }

    fn f_clamp_936_3(&self, v_6591: f64, a_6592: f64, b_6593: i64) -> f64 {
        return (if (v_6591 < a_6592) { a_6592 } else { (if (v_6591 > (b_6593 as f64)) { (b_6593 as f64) } else { v_6591 }) });
    }

    fn f_px_941_4(&self, x_6617: i64, y_6618: f64, c_6619: &Arr<f64>, a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619.clone();
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = x_6617;;
        y_2_10245 = i64f(m::floor(y_6618));;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619.get(0));;
            l_g_fb_5.set((p_6621 + 1), c_6619.get(1));;
            l_g_fb_5.set((p_6621 + 2), c_6619.get(2));;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619.get(0) - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619.get(1) - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619.get(2) - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_gy_953_1(&self, x_6689: i64) -> f64 {
        let mut i_6690: i64 = 0;
        let mut x_2_10271: f64 = f64::NAN;
        x_2_10271 = self.f_wrap_950_0(x_6689, 2880);;
        i_6690 = i64f(m::floor(x_2_10271));
        return (self.g_G_6386.r().get(i_6690) + ((self.g_G_6386.r().get((i_6690 + 1)) - self.g_G_6386.r().get(i_6690)) * (x_2_10271 - (i_6690 as f64))));
    }

    fn f_slope_954_1(&self, x_6691: i64) -> f64 {
        return ((self.f_gy_953_1((x_6691 + 3)) - self.f_gy_953_1((x_6691 - 3))) / 6.0);
    }

    fn f_clamp_936_4(&self, v_6591: i64, a_6592: i64, b_6593: i64) -> i64 {
        return (if (v_6591 < a_6592) { a_6592 } else { (if (v_6591 > b_6593) { b_6593 } else { v_6591 }) });
    }

    fn f_rect_940_4(&self, x_6601: i64, y_6602: f64, w_6603: i64, h_6604: i64, c_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605.clone();
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = x_6601;
        y0_6608 = i64f(m::floor(y_6602));
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605.get(0);
        g_6615 = c_6605.get(1);
        b_6616 = c_6605.get(2);
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_hl_942_3(&self, x_6622: i64, y_6623: f64, w_6624: i64, c_6625: &Arr<f64>, a_6626: f64) {
        self.f_rect_940_4(x_6622, y_6623, w_6624, 1, &c_6625, a_6626);
    }

    fn f_rect_940_5(&self, x_6601: i64, y_6602: f64, w_6603: i64, h_6604: i64, c_6605: [f64; 3], a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605;
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = x_6601;
        y0_6608 = i64f(m::floor(y_6602));
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605[0];
        g_6615 = c_6605[1];
        b_6616 = c_6605[2];
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_px_941_5(&self, x_6617: i64, y_6618: f64, c_6619: [f64; 3], a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619;
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = x_6617;;
        y_2_10245 = i64f(m::floor(y_6618));;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619[0]);;
            l_g_fb_5.set((p_6621 + 1), c_6619[1]);;
            l_g_fb_5.set((p_6621 + 2), c_6619[2]);;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619[0] - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619[1] - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619[2] - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_flow_1030(&self) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut x_7204: i64 = 0;
        let mut xw_7205: f64 = f64::NAN;
        let mut s_7206: f64 = f64::NAN;
        let mut dir_7207: i64 = 0;
        let mut a_7208: f64 = f64::NAN;
        let mut q_7209: f64 = f64::NAN;
        let mut k_7210: i64 = 0;
        let mut c_7211: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7212: Arr<f64> = <Arr<f64>>::u();
        let mut y_7213: f64 = f64::NAN;
        let mut n_7214: f64 = f64::NAN;
        let mut lane_7215: [f64; 5] = <[f64; 5]>::u();
        let mut c_2_10541: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10543: i64 = 0;
        let mut x_4_10544: i64 = 0;
        let mut x_5_10545: i64 = 0;
        let mut x_6_10546: i64 = 0;
        let mut xw_2_10547: i64 = 0;
        let mut xw_4_10549: i64 = 0;
        let mut xw_5_10550: f64 = f64::NAN;
        let mut xw_6_10551: f64 = f64::NAN;
        let mut s_3_10553: f64 = f64::NAN;
        let mut s_4_10554: i64 = 0;
        let mut s_5_10555: f64 = f64::NAN;
        let mut k_3_10559: i64 = 0;
        let mut k_4_10560: i64 = 0;
        let mut q_3_10562: i64 = 0;
        let mut q_4_10563: i64 = 0;
        let mut q_5_10564: f64 = f64::NAN;
        let mut y_3_10566: f64 = f64::NAN;
        c_7211 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        c2_7212 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6472.get(), &self.g_SK_6469.r().get(1), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.15);
        n_7214 = m::max(self.g_wet_6486.get(), (self.g_slu_6484.get() * 0.7));
        lane_7215 = [(-8.5), 4.5, (-3.4), 2.5, -6.0];
        if (n_7214 > 0.05) {
            x_7204 = 0;;
            'l1: while (x_7204 < 128) {
                xw_7205 = (((x_7204 as f64) + self.g_VS_6489.get()) - 82.0);;
                s_7206 = self.f_slope_954_0(xw_7205);;
                dir_7207 = (if (s_7206 > 0.0) { 1 } else { (-1) });;
                a_7208 = self.f_clamp_936_3((m::abs(s_7206) * 5.0), 0.12, 1);;
                xw_2_10547 = i64f(m::floor(xw_7205));;
                k_7210 = 0;;
                'l2: while (k_7210 < 5) {
                    if ((k_7210 > 1) && (self.g_fld_6485.get() < 0.1)) {
                        break 'l2;
                    }
                    q_7209 = self.f_n1_948_0(((((xw_2_10547 * 1) as f64) - (((dir_7207 as f64) * self.g_t_6465.get()) * ((18 + (5 * k_7210)) as f64))) / (4.5 + (k_7210 as f64))), (60 + k_7210));;
                    y_7213 = (l_g_GS_6532.get(x_7204) + vg(&lane_7215, k_7210));;
                    if (k_7210 < 2) {
                        if (q_7209 > 0.42) {
                            self.f_px_941_4(x_7204, y_7213, &c_7211, ((n_7214 * a_7208) * (if (q_7209 > 0.62) { 0.95 } else { 0.5 })));
                        }
                        if (self.g_fld_6485.get() > 0.2) {
                            self.f_px_941_4(x_7204, (y_7213 - 1.0), &(if (q_7209 > 0.5) { c_7211.clone() } else { c2_7212.clone() }), ((self.g_fld_6485.get() * a_7208) * 0.7));
                        }
                    } else {
                        if (q_7209 > 0.5) {
                            self.f_px_941_4(x_7204, y_7213, &(if (q_7209 > 0.68) { c_7211.clone() } else { c2_7212.clone() }), ((self.g_fld_6485.get() * a_7208) * 0.85));
                        }
                    }
                    k_7210 = k_7210 + 1;
                }
                x_7204 = x_7204 + 1;
            }
        }
        if (self.g_wet_6486.get() > 0.1) {
            k_3_10559 = 0;;
            'l3: while (k_3_10559 < 9) {
                'c3: {
                    xw_4_10549 = i64f(m::floor(((((self.g_VS_6489.get() - 82.0) / 41.0) + (k_3_10559 as f64)) - 1.0)));;
                    q_3_10562 = ((xw_4_10549 * 41) + 20);;
                    s_3_10553 = m::abs(self.f_slope_954_1(q_3_10562));;
                    if (s_3_10553 > 0.06) {
                        break 'c3;
                    }
                    x_3_10543 = i64f(m::round((((q_3_10562 as f64) - self.g_VS_6489.get()) + 82.0)));;
                    s_4_10554 = (-6);;
                    'l4: while (s_4_10554 < 7) {
                        if (((x_3_10543 + s_4_10554) >= 0) && ((x_3_10543 + s_4_10554) < 128)) {
                            self.f_px_941_4((x_3_10543 + s_4_10554), (l_g_GS_6532.get((x_3_10543 + s_4_10554)) + 2.2), &c2_7212, (self.g_wet_6486.get() * 0.85));
                        }
                        s_4_10554 = s_4_10554 + 1;
                    }
                    self.f_hl_942_3(((x_3_10543 - 3) + i64f(m::round((2.0 * m::sin(((self.g_t_6465.get() * 2.0) + (k_3_10559 as f64))))))), (l_g_GS_6532.get(self.f_clamp_936_4(x_3_10543, 0, 127)) + 2.2), 3, &c_7211, (self.g_wet_6486.get() * 0.8));
                }
                k_3_10559 = k_3_10559 + 1;
            }
        }
        if (self.g_S_6464.r().d[26].get() > 0.05) {
            k_4_10560 = 0;;
            'l5: while (k_4_10560 < 46) {
                'c5: {
                    q_4_10563 = (i64f(m::floor(((self.g_VS_6489.get() - 82.0) / 3.0))) + k_4_10560);;
                    if (self.f_hsh_938_1(((q_4_10563 as f64) * 3.7)) > (self.g_S_6464.r().d[26].get() * 0.85)) {
                        break 'c5;
                    }
                    s_5_10555 = self.f_slope_954_1((q_4_10563 * 3));;
                    xw_5_10550 = (if ((k_4_10560 % 4) == 0) { ((((if (s_5_10555 > 0.0) { 1 } else { (-1) }) as f64) * self.f_wrap_950_1(((self.g_t_6465.get() * 9.0) + (self.f_hsh_938_0(q_4_10563) * 12.0)), 12)) * self.f_clamp_936_1((m::abs(s_5_10555) * 8.0), 0, 1)) } else { 0.0 });;
                    x_4_10544 = i64f(m::round((((((q_4_10563 * 3) as f64) + xw_5_10550) - self.g_VS_6489.get()) + 82.0)));;
                    if ((x_4_10544 < 0) || (x_4_10544 >= 128)) {
                        break 'c5;
                    }
                    y_3_10566 = ((l_g_GS_6532.get(x_4_10544) - 8.0) + (13.0 * self.f_hsh_938_1(((q_4_10563 as f64) * 5.3))));;
                    if ((k_4_10560 % 4) == 0) {
                        y_3_10566 = (l_g_GS_6532.get(x_4_10544) + 4.0);;
                    }
                    self.f_rect_940_5(x_4_10544, y_3_10566, (if (self.f_hsh_938_0(q_4_10563) > 0.6) { 2 } else { 1 }), 1, [255.0, 255.0, 255.0], 0.95);
                }
                k_4_10560 = k_4_10560 + 1;
            }
        }
        if (self.g_slu_6484.get() > 0.1) {
            x_5_10545 = 0;;
            'l6: while (x_5_10545 < 128) {
                xw_6_10551 = ((x_5_10545 as f64) + self.g_CX3_6490.get());;
                q_5_10564 = self.f_n1_948_0((xw_6_10551 / 2.4), 77);;
                if (q_5_10564 > 0.4) {
                    self.f_px_941_5(x_5_10545, (l_g_GS_6532.get(x_5_10545) + 1.6), [238.0, 244.0, 250.0], (self.g_slu_6484.get() * 0.75));
                }
                if (q_5_10564 < 0.45) {
                    self.f_px_941_5(x_5_10545, (l_g_GS_6532.get(x_5_10545) - 2.8), [220.0, 228.0, 238.0], (self.g_slu_6484.get() * 0.7));
                }
                x_5_10545 = x_5_10545 + 1;
            }
        }
        if (self.g_cv_6483.get() > 0.2) {
            c_2_10541 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![140.0, 136.0, 168.0]), f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.05);;
            x_6_10546 = 0.max((82 - 8));;
            'l7: while (x_6_10546 < 128) {
                self.f_px_941_4(x_6_10546, (l_g_GS_6532.get(x_6_10546) + 0.3), &c_2_10541, (self.g_cv_6483.get() * 0.75));
                self.f_px_941_4(x_6_10546, (l_g_GS_6532.get(x_6_10546) - 1.8), &c_2_10541, (self.g_cv_6483.get() * 0.45));
                x_6_10546 = x_6_10546 + 1;
            }
        }
    }

    fn f_street_1028(&self) {
        let l_g_RD_6531 = self.g_RD_6531.sl();
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut i_7161: i64 = 0;
        let mut d_7162: f64 = f64::NAN;
        let mut c_7163: Arr<f64> = <Arr<f64>>::u();
        let mut x_7164: i64 = 0;
        let mut g_7169: f64 = f64::NAN;
        let mut q_7173: f64 = f64::NAN;
        let mut rd_7179: Arr<f64> = <Arr<f64>>::u();
        let mut wt_7180: Arr<f64> = <Arr<f64>>::u();
        let mut kb_7181: Arr<f64> = <Arr<f64>>::u();
        let mut pv_7182: Arr<f64> = <Arr<f64>>::u();
        let mut st_7183: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7184: Arr<f64> = <Arr<f64>>::u();
        let mut gt_7185: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7186: Arr<f64> = <Arr<f64>>::u();
        let mut wh_7187: f64 = f64::NAN;
        let mut ss_7188: Arr<f64> = <Arr<f64>>::u();
        let mut W1_7189: Arr<f64> = <Arr<f64>>::u();
        let mut rd_2_10518: Arr<f64> = <Arr<f64>>::u();
        let mut rd_3_10519: Arr<f64> = <Arr<f64>>::u();
        let mut kb_2_10520: Arr<f64> = <Arr<f64>>::u();
        let mut pv_2_10521: Arr<f64> = <Arr<f64>>::u();
        let mut gt_2_10522: Arr<f64> = <Arr<f64>>::u();
        let mut gt_3_10523: Arr<f64> = <Arr<f64>>::u();
        rd_7179 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![196.0, 184.0, 200.0]), f64::NAN), &self.g_SK_6469.r().get(1), (0.05 + (self.g_wet_6486.get() * 0.2)));
        wt_7180 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6469.r().get(1), &self.g_SK_6469.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        kb_7181 = self.f_A_1004(&Arr::of(vec![248.0, 236.0, 220.0]), f64::NAN);
        pv_7182 = self.f_A_1004(&Arr::of(vec![232.0, 216.0, 208.0]), f64::NAN);
        st_7183 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![120.0, 116.0, 148.0]), f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.05);
        sh_7184 = self.f_mix_939(&st_7183, &self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.75);
        gt_7185 = self.f_A_1004(&Arr::of(vec![168.0, 152.0, 176.0]), f64::NAN);
        sn_7186 = self.f_mix_939(&self.g_AMB_6470.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        wh_7187 = self.f_clamp_936_0((self.g_cv_6483.get() * 1.15), 0.0, 1.0);
        ss_7188 = self.f_mix_939(&sn_7186, &rd_7179, 0.45);
        W1_7189 = self.f_mix_939(&wt_7180, &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        if ((self.g_N_6463.get() > 0.2) || (self.g_U_6462.get() > 0.2)) {
            rd_7179 = self.f_mix_939(&rd_7179, &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.5), (0.2 * self.g_N_6463.get()));;
        }
        if (self.g_wet_6486.get() > 0.02) {
            rd_7179 = self.f_mix_939(&rd_7179, &self.f_mix_939(&self.g_SK_6469.r().get(0), &self.g_SK_6469.r().get(1), 0.6), (self.g_wet_6486.get() * 0.3));;
            gt_7185 = self.f_mix_939(&gt_7185, &wt_7180, (self.g_wet_6486.get() * 0.75));;
        }
        rd_2_10518 = self.f_mix_939(&rd_7179, &sn_7186, (wh_7187 * 0.88));;
        rd_3_10519 = self.f_mix_939(&rd_2_10518, &ss_7188, (self.g_slu_6484.get() * 0.55));;
        kb_2_10520 = self.f_mix_939(&kb_7181, &sn_7186, wh_7187);;
        pv_2_10521 = self.f_mix_939(&pv_7182, &sn_7186, wh_7187);;
        if (self.g_S_6464.r().d[26].get() > 0.02) {
            rd_3_10519 = self.f_mix_939(&rd_3_10519, &sn_7186, (self.g_S_6464.r().d[26].get() * 0.35));;
            pv_2_10521 = self.f_mix_939(&pv_2_10521, &sn_7186, (self.g_S_6464.r().d[26].get() * 0.5));;
        }
        gt_2_10522 = self.f_mix_939(&gt_7185, &sn_7186, (wh_7187 * 0.7));;
        gt_3_10523 = self.f_mix_939(&gt_2_10522, &self.f_mix_939(&ss_7188, &st_7183, 0.3), (self.g_slu_6484.get() * 0.5));;
        i_7161 = 0;;
        'l1: while (i_7161 < 84) {
            d_7162 = (-12.0 + ((i_7161 as f64) / 4.0));;
            c_7163 = (if (d_7162 < -10.0) { pv_2_10521.clone() } else { (if (d_7162 < -9.0) { kb_2_10520.clone() } else { (if (d_7162 < -8.0) { gt_3_10523.clone() } else { (if (d_7162 < 4.0) { rd_3_10519.clone() } else { (if (d_7162 < 5.0) { gt_3_10523.clone() } else { (if (d_7162 < 7.0) { kb_2_10520.clone() } else { pv_2_10521.clone() }) }) }) }) }) });;
            q_7173 = (if (((d_7162 >= -7.0) && (d_7162 < (-6.25))) || ((d_7162 >= -5.0) && (d_7162 < -4.0))) { 0.6 } else { (if ((d_7162 >= -2.0) && (d_7162 < (-1.25))) { 0.7 } else { ((if ((d_7162 >= 0.0) && (d_7162 < 1.0)) { 1 } else { 0 }) as f64) }) });;
            if tr(q_7173) {
                c_7163 = self.f_mix_939(&c_7163, &(if ((d_7162 >= 0.0) && (d_7162 < 0.5)) { sh_7184.clone() } else { st_7183.clone() }), (q_7173 * (1.0 - (0.72 * wh_7187))));;
            }
            l_g_RD_6531.set((i_7161 * 3), c_7163.get(0));;
            l_g_RD_6531.set(((i_7161 * 3) + 1), c_7163.get(1));;
            l_g_RD_6531.set(((i_7161 * 3) + 2), c_7163.get(2));;
            i_7161 = i_7161 + 1;
        }
        x_7164 = 0;;
        'l2: while (x_7164 < 128) {
            g_7169 = { let t0 = x_7164; let t1 = (self.f_gy_953_0((((self.g_VS_6489.get() + (x_7164 as f64)) + 0.5) - 82.0)) - self.g_CYF_6492.get()); l_g_GS_6532.set(t0, t1); t1 };;
            x_7164 = x_7164 + 1;
        }
        self.f_streetPix_1029();
        self.f_flow_1030();
    }

    fn f_spouts_1069(&self) {
        let mut a_7537: f64 = f64::NAN;
        let mut i_7538: i64 = 0;
        let mut j_7539: i64 = 0;
        let mut x_7540: f64 = f64::NAN;
        let mut y_7541: f64 = f64::NAN;
        let mut c_7542: Arr<f64> = <Arr<f64>>::u();
        let mut e_7543: [f64; 2] = <[f64; 2]>::u();
        a_7537 = self.g_S_6464.r().d[27].get();
        c_7542 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        if (a_7537 < 0.1) {
            return;
        }
        i_7538 = 0;;
        'l1: while (i_7538 < self.g_DRN_6406.len()) {
            'c1: {
                e_7543 = self.g_DRN_6406.get(i_7538);;
                x_7540 = self.f_scrX_1024(e_7543[0]);;
                if ((x_7540 < -4.0) || (x_7540 > 128.0)) {
                    break 'c1;
                }
                y_7541 = (((self.g_GI_6387.r().getif(e_7543[0]) as f64) - self.g_CY3_6491.get()) + 14.0);;
                j_7539 = 0;;
                'l2: while ((j_7539 as f64) < (30.0 * a_7537)) {
                    if ((y_7541 + (j_7539 as f64)) > 64.0) {
                        break 'l2;
                    }
                    self.f_hl_942_2(x_7540, (y_7541 + (j_7539 as f64)), (if (((a_7537 > 0.5) && (j_7539 > 1)) && (self.f_n1_948_0((((j_7539 as f64) / 3.0) - (self.g_t_6465.get() * 9.0)), i_7538) > 0.4)) { 2 } else { 1 }), &c_7542, ((if (self.f_n1_948_0((((j_7539 as f64) / 2.2) - (self.g_t_6465.get() * 9.0)), (i_7538 + 5)) > 0.4) { 0.9 } else { 0.5 }) - ((j_7539 as f64) * 0.01)));
                    j_7539 = j_7539 + 1;
                }
            }
            i_7538 = i_7538 + 1;
        }
    }

    fn f_gust_1006(&self, x_6951: f64) -> f64 {
        let mut u_6952: f64 = f64::NAN;
        let mut n_6953: i64 = 0;
        u_6952 = (((self.g_t_6465.get() * 34.0) - x_6951) / 170.0);
        n_6953 = i64f(m::floor(u_6952));
        u_6952 = (u_6952 - (n_6953 as f64));;
        return self.f_clamp_936_1((0.2 + ((0.6 + (0.35 * self.f_hsh_938_1(((n_6953 as f64) * 3.1)))) * (if (u_6952 < 0.22) { self.f_sm_947((u_6952 / 0.22)) } else { self.f_sm_947(((1.0 - u_6952) / 0.6)) }))), 0, 1);
    }

    fn f_palm_1026(&self, e_7140: &R<S12>) {
        let mut x_7141: f64 = f64::NAN;
        let mut y_7142: f64 = f64::NAN;
        let mut j_7143: i64 = 0;
        let mut i_7144: i64 = 0;
        let mut k_7145: i64 = 0;
        let mut X0_7146: f64 = f64::NAN;
        let mut le_7147: f64 = f64::NAN;
        let mut c_7148: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7149: f64 = f64::NAN;
        let mut u_7150: f64 = f64::NAN;
        let mut xx_7151: f64 = f64::NAN;
        let mut yy_7152: f64 = f64::NAN;
        let mut u_3_10507: f64 = f64::NAN;
        let mut k_2_10508: i64 = 0;
        x_7141 = self.f_scrX_1024(e_7140._0_.get());
        y_7142 = (((self.g_GI_6387.r().getif(e_7140._0_.get()) as f64) - self.g_CY3_6491.get()) - 9.0);
        X0_7146 = x_7141;
        le_7147 = (self.g_WD_6478.get() * (1.0 + (3.0 * self.f_gust_1006(x_7141))));
        c_7148 = Arr::<Arr<f64>>::of(vec![self.f_A_1004(&Arr::of(vec![88.0, 180.0, 124.0]), f64::NAN), self.f_A_1004(&Arr::of(vec![64.0, 152.0, 124.0]), f64::NAN), self.f_A_1004(&Arr::of(vec![120.0, 204.0, 144.0]), f64::NAN)]);
        if ((x_7141 < -20.0) || (x_7141 > ((128 + 20) as f64))) {
            return;
        }
        j_7143 = 0;;
        'l1: while ((j_7143 as f64) < e_7140._2_.get()) {
            u_7150 = ((j_7143 as f64) / e_7140._2_.get());;
            X0_7146 = (x_7141 + (i64f(m::round((((2.0 * u_7150) * u_7150) + ((le_7147 * u_7150) * u_7150)))) as f64));;
            self.f_rect_940_3(X0_7146, (y_7142 - (j_7143 as f64)), 2, 1, &self.f_A_1004(&(if ((j_7143 % 4) != 0) { Arr::of(vec![200.0, 156.0, 144.0]) } else { Arr::of(vec![168.0, 124.0, 132.0]) }), f64::NAN), f64::NAN);
            j_7143 = j_7143 + 1;
        }
        y_7142 = (y_7142 - e_7140._2_.get());;
        k_7145 = 0;;
        'l2: while (k_7145 < 7) {
            a_7149 = (vg(&([-3.0, (-2.55), (-2.1), (-1.5), (-0.95), (-0.5), (-0.1)]), k_7145) + (0.06 * m::sin(((self.g_t_6465.get() * 1.3) + (k_7145 as f64)))));;
            i_7144 = 0;;
            'l3: while (i_7144 < 12) {
                u_3_10507 = ((i_7144 as f64) / 12.0);;
                xx_7151 = (((X0_7146 + 1.0) + ((m::cos(a_7149) * (i_7144 as f64)) * 0.95)) + (le_7147 * u_3_10507));;
                yy_7152 = ((y_7142 + ((m::sin(a_7149) * (i_7144 as f64)) * 0.75)) + ((7.0 * u_3_10507) * u_3_10507));;
                self.f_rect_940_0(i64f(m::round(xx_7151)), i64f(m::round(yy_7152)), 2, (if ((i_7144 > 2) && (i_7144 < 9)) { 2 } else { 1 }), &c_7148.get((k_7145 % 3)), f64::NAN);
                i_7144 = i_7144 + 1;
            }
            k_7145 = k_7145 + 1;
        }
        if (self.g_cv_6483.get() > 0.4) {
            k_2_10508 = 0;;
            'l4: while (k_2_10508 < 5) {
                self.f_hl_942_2(((X0_7146 - 4.0) + ((k_2_10508 * 2) as f64)), ((y_7142 - 2.0) + ((k_2_10508 % 2) as f64)), 2, &self.f_A_1004(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN), f64::NAN);
                k_2_10508 = k_2_10508 + 1;
            }
        }
    }

    fn f_crown_1025(&self, e_7124: &R<S12>, front_7125: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7126: f64 = f64::NAN;
        let mut i_7127: i64 = 0;
        let mut j_7128: i64 = 0;
        let mut r_7129: Ta<u16> = <Ta<u16>>::u();
        let mut g_7130: Arr<Ta<u16>> = <Arr<Ta<u16>>>::u();
        let mut q_7131: f64 = f64::NAN;
        let mut y_7132: f64 = f64::NAN;
        let mut w_7133: i64 = 0;
        let mut k_7134: i64 = 0;
        let mut sh_7135: f64 = f64::NAN;
        let mut tw_7136: i64 = 0;
        let mut le_7137: f64 = f64::NAN;
        let mut P_7138: Ta<u8> = <Ta<u8>>::u();
        let mut p_7139: f64 = f64::NAN;
        let mut j_2_10499: i64 = 0;
        x_7126 = self.f_scrX_1024(e_7124._0_.get());
        tw_7136 = 2;
        le_7137 = (self.g_WD_6478.get() * (0.6 + (2.6 * self.f_gust_1006(x_7126))));
        P_7138 = (if tr(front_7125) { self.g_B3_6499.clone() } else { self.g_B3_6499.clone() });
        if ((x_7126 < -30.0) || (x_7126 > ((128 + 30) as f64))) {
            return;
        }
        g_7130 = (self.g_CR_6459.dg(e_7124._1_.get())).get((i64f(m::floor((e_7124._3_.get() * 3.0))) % 3));;
        w_7133 = g_7130.at(0).len();;
        y_7132 = (((self.g_GI_6387.r().getif(e_7124._0_.get()) as f64) - self.g_CY3_6491.get()) + ((if tr(front_7125) { 9 } else { (-9) }) as f64));;
        j_7128 = 0;;
        'l1: while ((j_7128 as f64) < e_7124._2_.get()) {
            self.f_rect_940_3(((x_7126 - ((i32i(tw_7136) >> (1 & 31)) as f64)) + (i64f(m::round(((le_7137 * 0.5) * m::sq(((j_7128 as f64) / e_7124._2_.get()))))) as f64)), (y_7132 - (j_7128 as f64)), tw_7136, 1, &self.f_A_1004(&(if tr(front_7125) { Arr::of(vec![160.0, 124.0, 148.0]) } else { Arr::of(vec![176.0, 140.0, 152.0]) }), f64::NAN), f64::NAN);
            j_7128 = j_7128 + 1;
        }
        y_7132 = (y_7132 - ((e_7124._2_.get() + (g_7130.len() as f64)) - ((if (e_7124._1_.get() == Sym(113)) { 4 } else { 6 }) as f64)));;
        j_2_10499 = 0;;
        'l2: while (j_2_10499 < g_7130.len()) {
            'c2: {
                r_7129 = g_7130.get(j_2_10499);;
                sh_7135 = ((x_7126 - ((i32i(w_7133) >> (1 & 31)) as f64)) + (i64f(m::round((le_7137 * (1.0 - ((0.5 * (j_2_10499 as f64)) / (g_7130.len() as f64)))))) as f64));;
                q_7131 = (y_7132 + (j_2_10499 as f64));;
                if ((q_7131 < 0.0) || (q_7131 >= 64.0)) {
                    break 'c2;
                }
                i_7127 = 0;;
                'l3: while (i_7127 < w_7133) {
                    if ((({ let a_ = r_7129.geti(i_7127); k_7134 = a_; a_ } != 0) && ((sh_7135 + (i_7127 as f64)) >= 0.0)) && ((sh_7135 + (i_7127 as f64)) < 128.0)) {
                        p_7139 = ((((q_7131 * 128.0) + sh_7135) + (i_7127 as f64)) * 3.0);
                        k_7134 = (k_7134 * 3);;
                        l_g_fb_5.setif(p_7139, P_7138.geti(k_7134));;
                        l_g_fb_5.setif((p_7139 + 1.0), P_7138.geti((k_7134 + 1)));;
                        l_g_fb_5.setif((p_7139 + 2.0), P_7138.geti((k_7134 + 2)));;
                    }
                    i_7127 = i_7127 + 1;
                }
            }
            j_2_10499 = j_2_10499 + 1;
        }
    }

    fn f_pool_1034(&self, x0_7235: i64, a_7236: f64) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7237: i64 = 0;
        let mut x_7238: i64 = 0;
        let mut y_7239: i64 = 0;
        let mut k_7240: f64 = f64::NAN;
        let mut p_7241: i64 = 0;
        let mut c_7242: f64 = f64::NAN;
        i_7237 = (-15);;
        'l1: while (i_7237 < 16) {
            'c1: {
                x_7238 = (x0_7235 + i_7237);;
                if ((x_7238 < 0) || (x_7238 >= 128)) {
                    break 'c1;
                }
                c_7242 = ((a_7236 * 0.4) * (1.0 - (((i_7237 * i_7237) as f64) / 256.0)));;
                y_7239 = 0.max(i64f(m::floor((l_g_GS_6532.get(x_7238) - 11.0))));;
                'l2: while ((y_7239 as f64) < m::min(64.0, (l_g_GS_6532.get(x_7238) + 7.0))) {
                    k_7240 = (c_7242 * (1.0 - (m::abs((((y_7239 as f64) - l_g_GS_6532.get(x_7238)) + 3.0)) / 12.0)));;
                    p_7241 = (((y_7239 * 128) + x_7238) * 3);;
                    l_g_fb_5.set(p_7241, m::min(255.0, ((l_g_fb_5.geti(p_7241) as f64) + (255.0 * k_7240))));;
                    l_g_fb_5.set((p_7241 + 1), m::min(255.0, ((l_g_fb_5.geti((p_7241 + 1)) as f64) + (196.0 * k_7240))));;
                    l_g_fb_5.set((p_7241 + 2), m::min(255.0, ((l_g_fb_5.geti((p_7241 + 2)) as f64) + (110.0 * k_7240))));;
                    y_7239 = y_7239 + 1;
                }
            }
            i_7237 = i_7237 + 1;
        }
    }

    fn f_poles_1033(&self, k_7225: i64) {
        let mut i_7226: i64 = 0;
        let mut x_7227: i64 = 0;
        let mut y_7228: i64 = 0;
        let mut xw_7229: i64 = 0;
        let mut c_7230: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7231: Arr<f64> = <Arr<f64>>::u();
        let mut a_7232: f64 = f64::NAN;
        let mut q_7233: i64 = 0;
        let mut g_7234: Arr<f64> = <Arr<f64>>::u();
        c_7230 = self.f_A_1004(&Arr::of(vec![76.0, 124.0, 140.0]), f64::NAN);
        c2_7231 = self.f_A_1004(&Arr::of(vec![108.0, 160.0, 168.0]), f64::NAN);
        i_7226 = (-1);;
        'l1: while (i_7226 < 3) {
            'c1: {
                xw_7229 = ((i64f(m::floor(((self.g_VS_6489.get() - 82.0) / 96.0))) + i_7226) * 96);;
                x_7227 = ((xw_7229 - i64f(m::round(self.g_VS_6489.get()))) + 82);;
                if ((x_7227 < (-20)) || (x_7227 > (128 + 20))) {
                    break 'c1;
                }
                y_7228 = i64f(m::round((self.f_gy_953_1(xw_7229) - self.g_CYF_6492.get())));;
                if (k_7225 == 0) {
                    self.f_vl_943_0(x_7227, (y_7228 - 45), 36, &c_7230, f64::NAN);
                    self.f_vl_943_0((x_7227 + 1), (y_7228 - 45), 36, &c2_7231, f64::NAN);
                    self.f_rect_940_0((x_7227 - 1), (y_7228 - 12), 4, 3, &c_7230, f64::NAN);
                    self.f_hl_942_0((x_7227 - 1), (y_7228 - 45), 4, &c_7230, f64::NAN);
                    self.f_hl_942_0((x_7227 + 1), (y_7228 - 30), 5, &c_7230, f64::NAN);
                    self.f_vl_943_0((x_7227 + 5), (y_7228 - 30), 2, &c_7230, f64::NAN);
                    if (self.g_cv_6483.get() > 0.3) {
                        self.f_hl_942_1((x_7227 - 1), (y_7228 - 46), 4, [255.0, 255.0, 255.0], f64::NAN);
                    }
                }
                q_7233 = i64f(m::round(((m::sin(((self.g_t_6465.get() * 2.3) + (xw_7229 as f64))) * self.g_chop_6487.get()) * 1.2)));;
                g_7234 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![232.0, 236.0, 240.0]), f64::NAN), &Arr::of(vec![255.0, 240.0, 176.0]), self.f_clamp_936_0((self.g_LMP_6473.get() * 1.2), 0.0, 1.0));;
                if (k_7225 == 0) {
                    self.f_hl_942_0(((x_7227 + 3) + q_7233), (y_7228 - 28), 5, &c_7230, f64::NAN);
                    self.f_rect_940_0(((x_7227 + 4) + q_7233), (y_7228 - 27), 3, 3, &g_7234, f64::NAN);
                    self.f_px_941_2(((x_7227 + 5) + q_7233), (y_7228 - 24), &c_7230, f64::NAN);
                    if (self.g_cv_6483.get() > 0.3) {
                        self.f_hl_942_1(((x_7227 + 3) + q_7233), (y_7228 - 29), 5, [255.0, 255.0, 255.0], f64::NAN);
                    }
                } else {
                    if (self.g_LMP_6473.get() > 0.05) {
                        a_7232 = (self.g_LMP_6473.get() * (1.0 - (0.45 * self.g_D_6461.get())));;
                        self.f_glow_945_0(((x_7227 + 5) + q_7233), (y_7228 - 26), 15, &Arr::of(vec![255.0, 188.0, 96.0]), (a_7232 * 0.62));
                        self.f_pool_1034((x_7227 + 5), a_7232);
                    }
                }
            }
            i_7226 = i_7226 + 1;
        }
    }

    fn f_wireY_1031(&self, xs_7216: f64, off_7217: i64) -> f64 {
        let mut xw_7218: f64 = f64::NAN;
        let mut u_7219: f64 = f64::NAN;
        xw_7218 = ((xs_7216 + self.g_VS_6489.get()) - 82.0);
        u_7219 = (self.f_wrap_950_1(xw_7218, 96) / 96.0);
        return ((((self.f_gy_953_0(xw_7218) - self.g_CYF_6492.get()) - 35.5) + (off_7217 as f64)) + (((4.0 * u_7219) * (1.0 - u_7219)) * (1.1 + (((self.g_WD_6478.get() + (0.7 * self.g_chop_6487.get())) * 1.1) * m::sin(((self.g_t_6465.get() * 2.1) + ((i64f(m::floor((xw_7218 / 96.0))) * 2) as f64)))))));
    }

    fn f_wires_1032(&self) {
        let mut x_7220: i64 = 0;
        let mut c_7221: Arr<f64> = <Arr<f64>>::u();
        let mut y_7222: f64 = f64::NAN;
        let mut y2_7223: f64 = f64::NAN;
        let mut f_7224: i64 = 0;
        let mut f_2_10568: i64 = 0;
        c_7221 = self.f_mix_939(&self.f_A_1004(&Arr::of(vec![92.0, 100.0, 132.0]), f64::NAN), &self.g_SK_6469.r().get(1), 0.2);
        x_7220 = 0;;
        'l1: while (x_7220 < 128) {
            y_7222 = (self.f_wireY_1031(((x_7220 as f64) + 0.5), 0) - 0.4);;
            f_7224 = i64f(m::floor(y_7222));;
            self.f_px_941_2(x_7220, f_7224, &c_7221, (0.85 * ((1.0 - y_7222) + (f_7224 as f64))));
            self.f_px_941_2(x_7220, (f_7224 + 1), &c_7221, (0.85 * (y_7222 - (f_7224 as f64))));
            y2_7223 = (self.f_wireY_1031(((x_7220 as f64) + 0.5), (-6)) - 0.4);;
            f_2_10568 = i64f(m::floor(y2_7223));;
            self.f_px_941_2(x_7220, f_2_10568, &c_7221, (0.5 * ((1.0 - y2_7223) + (f_2_10568 as f64))));
            self.f_px_941_2(x_7220, (f_2_10568 + 1), &c_7221, (0.5 * (y2_7223 - (f_2_10568 as f64))));
            if (self.g_cv_6483.get() > 0.3) {
                self.f_px_941_0(x_7220, (f_2_10568 - 1), [255.0, 255.0, 255.0], ((self.g_cv_6483.get() - 0.3) * 0.5));
            }
            x_7220 = x_7220 + 1;
        }
    }

    fn f_tramShadow_1058(&self, P_7453: &R<S27>, hw_7454: i64, k_7455: f64) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut x_7456: i64 = 0;
        let mut i_7457: i64 = 0;
        let mut c_7459: Arr<f64> = <Arr<f64>>::u();
        let mut so_7460: i64 = 0;
        c_7459 = self.f_mix_939(&self.g_SK_6469.r().get(0), &Arr::of(vec![40.0, 40.0, 80.0]), 0.6);
        so_7460 = i64f(m::round(((self.g_U_6462.get() * self.g_SUN_6476.get()) * 16.0)));
        x_7456 = i64f(m::round((P_7453.x_.get() - (hw_7454 as f64))));;
        'l1: while ((x_7456 as f64) < ((P_7453.x_.get() + (hw_7454 as f64)) + (so_7460 as f64))) {
            if ((x_7456 >= 0) && (x_7456 < 128)) {
                i_7457 = (-3);;
                'l2: while (i_7457 < (if ((self.g_U_6462.get() * self.g_SUN_6476.get()) > 0.3) { 3 } else { 2 })) {
                    self.f_px_941_4(x_7456, ((l_g_GS_6532.get(x_7456) + (i_7457 as f64)) + { let t0 = k_7455; if tr(t0) { t0 } else { 0.0 } }), &c_7459, ((0.36 * (1.0 - (0.4 * self.g_N_6463.get()))) * (if ((x_7456 as f64) > (P_7453.x_.get() + (hw_7454 as f64))) { (1.0 - ((((x_7456 as f64) - P_7453.x_.get()) - (hw_7454 as f64)) / ((so_7460 + 1) as f64))) } else { 1.0 })));
                    i_7457 = i_7457 + 1;
                }
            }
            x_7456 = x_7456 + 1;
        }
    }

    fn f_texel_1038(&self, B_7266: &Ta<u8>, u_7267: f64, v_7268: f64) -> i64 {
        let mut a_7269: i64 = 0;
        let mut b_7270: i64 = 0;
        a_7269 = (i32f(u_7267) | i32i(0));
        b_7270 = (i32f(v_7268) | i32i(0));
        return (if ((((u_7267 < 0.0) || (v_7268 < 0.0)) || (a_7269 >= 224)) || (b_7270 >= 132)) { 0 } else { B_7266.geti(((b_7270 * 224) + a_7269)) });
    }

    fn f_body_1039(&self, B_7271: &Ta<u8>, P_7272: &R<S27>, x0_7273: i64, x1_7274: i64, y0_7275: i64, y1_7276: i64) {
        let l_g_PT_6500 = self.g_PT_6500.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7277: i64 = 0;
        let mut y_7278: i64 = 0;
        let mut i_7279: i64 = 0;
        let mut j_7280: i64 = 0;
        let mut k_7281: i64 = 0;
        let mut n_7282: i64 = 0;
        let mut p_7283: i64 = 0;
        let mut q_7284: i64 = 0;
        let mut w_7285: f64 = f64::NAN;
        let mut U1_7286: f64 = f64::NAN;
        let mut V1_7287: f64 = f64::NAN;
        let mut r_7288: f64 = f64::NAN;
        let mut g_7289: f64 = f64::NAN;
        let mut b_7290: f64 = f64::NAN;
        let mut c_7291: f64 = f64::NAN;
        let mut s_7292: f64 = f64::NAN;
        let mut ox_7293: f64 = f64::NAN;
        let mut oy_7294: f64 = f64::NAN;
        let mut t3_7295: f64 = f64::NAN;
        let mut k_3_10592: i64 = 0;
        let mut q_3_10599: i64 = 0;
        c_7291 = ((P_7272.c_.get() * 4.0) + 1e-12);
        s_7292 = ((P_7272.s_.get() * 4.0) + 1e-12);
        ox_7293 = (P_7272.x_.get() + 1e-9);
        oy_7294 = (P_7272.y_.get() + 1e-9);
        t3_7295 = (1.0 / 3.0);
        y_7278 = y0_7275;;
        'l1: while (y_7278 < y1_7276) {
            x_7277 = x0_7273;;
            'l2: while (x_7277 < x1_7274) {
                'c2: {
                    U1_7286 = ((((((x_7277 as f64) + 0.5) - ox_7293) * c_7291) + ((((y_7278 as f64) + 0.5) - oy_7294) * s_7292)) + 112.0);;
                    V1_7287 = ((((((y_7278 as f64) + 0.5) - oy_7294) * c_7291) - ((((x_7277 as f64) + 0.5) - ox_7293) * s_7292)) + 128.0);;
                    if ((((U1_7286 < -4.0) || (U1_7286 > 228.0)) || (V1_7287 < -4.0)) || (V1_7287 > 134.0)) {
                        break 'c2;
                    }
                    k_7281 = self.f_texel_1038(&B_7271, U1_7286, V1_7287);;
                    p_7283 = (((y_7278 * 128) + x_7277) * 3);;
                    n_7282 = 0;;
                    r_7288 = 1e-9;;
                    g_7289 = 1e-9;;
                    b_7290 = 1e-9;;
                    if ((((k_7281 == self.f_texel_1038(&B_7271, (U1_7286 - (t3_7295 * (c_7291 + s_7292))), (V1_7287 - (t3_7295 * (c_7291 - s_7292))))) && (k_7281 == self.f_texel_1038(&B_7271, (U1_7286 + (t3_7295 * (c_7291 - s_7292))), (V1_7287 - (t3_7295 * (c_7291 + s_7292)))))) && (k_7281 == self.f_texel_1038(&B_7271, (U1_7286 - (t3_7295 * (c_7291 - s_7292))), (V1_7287 + (t3_7295 * (c_7291 + s_7292)))))) && (k_7281 == self.f_texel_1038(&B_7271, (U1_7286 + (t3_7295 * (c_7291 + s_7292))), (V1_7287 + (t3_7295 * (c_7291 - s_7292)))))) {
                        if (k_7281 != 0) {
                            q_7284 = (k_7281 * 3);;
                            l_g_fb_5.seti(p_7283, l_g_PT_6500.geti(q_7284));;
                            l_g_fb_5.seti((p_7283 + 1), l_g_PT_6500.geti((q_7284 + 1)));;
                            l_g_fb_5.seti((p_7283 + 2), l_g_PT_6500.geti((q_7284 + 2)));;
                        }
                        break 'c2;
                    }
                    j_7280 = (-1);;
                    'l3: while (j_7280 < 2) {
                        i_7279 = (-1);;
                        'l4: while (i_7279 < 2) {
                            k_3_10592 = self.f_texel_1038(&B_7271, (U1_7286 + (t3_7295 * (((i_7279 as f64) * c_7291) + ((j_7280 as f64) * s_7292)))), (V1_7287 + (t3_7295 * (((j_7280 as f64) * c_7291) - ((i_7279 as f64) * s_7292)))));;
                            if (k_3_10592 != 0) {
                                q_3_10599 = (k_3_10592 * 3);;
                                r_7288 = (r_7288 + (l_g_PT_6500.geti(q_3_10599) as f64));;
                                g_7289 = (g_7289 + (l_g_PT_6500.geti((q_3_10599 + 1)) as f64));;
                                b_7290 = (b_7290 + (l_g_PT_6500.geti((q_3_10599 + 2)) as f64));;
                                n_7282 = n_7282 + 1;
                            }
                            i_7279 = i_7279 + 1;
                        }
                        j_7280 = j_7280 + 1;
                    }
                    if (n_7282 != 0) {
                        w_7285 = ((n_7282 as f64) / 9.0);;
                        { let t0 = p_7283; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_7288 / (n_7282 as f64)) - (l_g_fb_5.geti(p_7283) as f64)) * w_7285)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_7283 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_7289 / (n_7282 as f64)) - (l_g_fb_5.geti((p_7283 + 1)) as f64)) * w_7285)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_7283 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_7290 / (n_7282 as f64)) - (l_g_fb_5.geti((p_7283 + 2)) as f64)) * w_7285)); l_g_fb_5.set(t6, t8);  };
                    }
                }
                x_7277 = x_7277 + 1;
            }
            y_7278 = y_7278 + 1;
        }
    }

    fn f_at_1040_0(&self, P_7296: &R<S27>, u_7297: i64, v_7298: f64) -> [f64; 2] {
        return [((P_7296.x_.get() + ((u_7297 as f64) * P_7296.c_.get())) - (v_7298 * P_7296.s_.get())), ((P_7296.y_.get() + ((u_7297 as f64) * P_7296.s_.get())) + (v_7298 * P_7296.c_.get()))];
    }

    fn f_wheel_1056(&self, P_7426: &R<S27>, u_7427: i64, an_7428: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_7429: [f64; 2] = <[f64; 2]>::u();
        let mut x_7430: i64 = 0;
        let mut y_7431: i64 = 0;
        let mut i_7432: i64 = 0;
        let mut j_7433: i64 = 0;
        let mut d_7434: f64 = f64::NAN;
        let mut a_7435: f64 = f64::NAN;
        let mut n_7436: i64 = 0;
        let mut r_7437: f64 = f64::NAN;
        let mut g_7438: f64 = f64::NAN;
        let mut b_7439: f64 = f64::NAN;
        let mut k_7440: f64 = f64::NAN;
        let mut p_7441: i64 = 0;
        let mut T_7442: Arr<f64> = <Arr<f64>>::u();
        let mut R_7443: Arr<f64> = <Arr<f64>>::u();
        let mut K_7444: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_10660: Arr<f64> = <Arr<f64>>::u();
        let mut k_4_10662: f64 = f64::NAN;
        q_7429 = self.f_at_1040_0(&P_7426, u_7427, (-3.2));
        T_7442 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![40.0, 36.0, 60.0]), 0.72);
        R_7443 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![140.0, 144.0, 172.0]), 0.6);
        K_7444 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![216.0, 220.0, 232.0]), 0.3);
        y_7431 = i64f(m::floor((q_7429[1] - 4.0)));;
        'l1: while ((y_7431 as f64) <= (q_7429[1] + 4.0)) {
            x_7430 = i64f(m::floor((q_7429[0] - 4.0)));;
            'l2: while ((x_7430 as f64) <= (q_7429[0] + 4.0)) {
                'c2: {
                    if ((((x_7430 < 0) || (x_7430 >= 128)) || (y_7431 < 0)) || (y_7431 >= 64)) {
                        break 'c2;
                    }
                    n_7436 = 0;;
                    r_7437 = { let a_ = { let a_ = 1e-9; b_7439 = a_; a_ }; g_7438 = a_; a_ };;
                    j_7433 = 0;;
                    'l3: while (j_7433 < 3) {
                        i_7432 = 0;;
                        'l4: while (i_7432 < 3) {
                            'c4: {
                                d_7434 = (((x_7430 as f64) + vg(&self.g_SUB_6544, i_7432)) - q_7429[0]);;
                                a_7435 = (((y_7431 as f64) + vg(&self.g_SUB_6544, j_7433)) - q_7429[1]);;
                                k_7440 = m::sqrt(((d_7434 * d_7434) + (a_7435 * a_7435)));;
                                if (k_7440 > 3.3) {
                                    break 'c4;
                                }
                                if (k_7440 > 2.3) {
                                    k_2_10660 = R_7443.clone();;
                                } else {
                                    if (k_7440 < 0.8) {
                                        k_2_10660 = K_7444.clone();;
                                    } else {
                                        k_2_10660 = (if (m::cos(((m::atan2(a_7435, d_7434) - an_7428) * 3.0)) > 0.45) { K_7444.clone() } else { T_7442.clone() });;
                                    }
                                }
                                r_7437 = (r_7437 + k_2_10660.get(0));;
                                g_7438 = (g_7438 + k_2_10660.get(1));;
                                b_7439 = (b_7439 + k_2_10660.get(2));;
                                n_7436 = n_7436 + 1;
                            }
                            i_7432 = i_7432 + 1;
                        }
                        j_7433 = j_7433 + 1;
                    }
                    if !(n_7436 != 0) {
                        break 'c2;
                    }
                    p_7441 = (((y_7431 * 128) + x_7430) * 3);;
                    k_4_10662 = ((n_7436 as f64) / 9.0);;
                    { let t0 = p_7441; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_7437 / (n_7436 as f64)) - (l_g_fb_5.geti(p_7441) as f64)) * k_4_10662)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_7441 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_7438 / (n_7436 as f64)) - (l_g_fb_5.geti((p_7441 + 1)) as f64)) * k_4_10662)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_7441 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_7439 / (n_7436 as f64)) - (l_g_fb_5.geti((p_7441 + 2)) as f64)) * k_4_10662)); l_g_fb_5.set(t6, t8);  };
                }
                x_7430 = x_7430 + 1;
            }
            y_7431 = y_7431 + 1;
        }
    }

    fn f_tram_1037(&self, B_7258: &Ta<u8>, P_7259: &R<S27>, Q_7260: &R<S27>, wb_7261: i64, turn_7262: f64) {
        let mut c_7263: f64 = f64::NAN;
        let mut s_7264: f64 = f64::NAN;
        let mut a_7265: f64 = f64::NAN;
        c_7263 = Q_7260.c_.get();
        s_7264 = Q_7260.s_.get();
        a_7265 = m::abs(s_7264);
        self.f_body_1039(&B_7258, &Q_7260, 0.max(i64f(m::floor(((P_7259.x_.get() - (30.0 * c_7263)) - (34.0 * a_7265))))), 128.min(i64f(m::ceil(((P_7259.x_.get() + (30.0 * c_7263)) + (34.0 * a_7265))))), 0.max(i64f(m::floor(((P_7259.y_.get() - 34.0) - (30.0 * a_7265))))), 64.min(i64f(m::ceil(((P_7259.y_.get() + 2.0) + (30.0 * a_7265))))));
        self.f_wheel_1056(&P_7259, (-wb_7261), turn_7262);
        self.f_wheel_1056(&P_7259, wb_7261, turn_7262);
    }

    fn f_snowC_1042(&self, k_7303: i64) -> Arr<f64> {
        return (if (k_7303 != 0) { self.f_mix_939(&self.f_mix_939(&self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12), &self.g_SK_6469.r().get(0), 0.5), &Arr::of(vec![127.0, 156.0, 216.0]), (0.45 * self.g_D_6461.get())) } else { self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55) });
    }

    fn f_at_1040_1(&self, P_7296: &R<S27>, u_7297: f64, v_7298: f64) -> [f64; 2] {
        return [((P_7296.x_.get() + (u_7297 * P_7296.c_.get())) - (v_7298 * P_7296.s_.get())), ((P_7296.y_.get() + (u_7297 * P_7296.s_.get())) + (v_7298 * P_7296.c_.get()))];
    }

    fn f_lay_1044(&self, P_7325: &R<S27>, u0_7326: f64, u1_7327: f64, v0_7328: f64, h_7329: f64, sd_7330: i64, col_7331: &Arr<f64>, lo_7332: &Arr<f64>) {
        let l_g_HF_6551 = self.g_HF_6551.sl();
        let mut c_7333: f64 = f64::NAN;
        let mut s_7334: f64 = f64::NAN;
        let mut n_7335: i64 = 0;
        let mut i_7336: i64 = 0;
        let mut x_7337: i64 = 0;
        let mut y_7338: i64 = 0;
        let mut u_7339: f64 = f64::NAN;
        let mut v_7340: f64 = f64::NAN;
        let mut a_7341: f64 = f64::NAN;
        let mut k_7342: f64 = f64::NAN;
        let mut m0_7343: [f64; 2] = <[f64; 2]>::u();
        let mut m1_7344: [f64; 2] = <[f64; 2]>::u();
        let mut xa_7345: i64 = 0;
        let mut xb_7346: i64 = 0;
        let mut ya_7347: i64 = 0;
        let mut yb_7348: i64 = 0;
        let mut u_3_10609: f64 = f64::NAN;
        let mut k_3_10611: f64 = f64::NAN;
        let mut k_4_10612: f64 = f64::NAN;
        c_7333 = P_7325.c_.get();
        s_7334 = P_7325.s_.get();
        n_7335 = (i64f(m::ceil(((u1_7327 - u0_7326) * 4.0))) + 1);
        m0_7343 = self.f_at_1040_1(&P_7325, u0_7326, v0_7328);
        m1_7344 = self.f_at_1040_1(&P_7325, u1_7327, v0_7328);
        i_7336 = 0;;
        'l1: while (i_7336 <= n_7335) {
            u_7339 = ((i_7336 as f64) / 4.0);;
            k_7342 = m::min(u_7339, ((u1_7327 - u0_7326) - u_7339));;
            { let t0 = i_7336; let t1 = ((h_7329 * (0.78 + (0.3 * self.f_n1_948_0((u_7339 / 4.7), sd_7330)))) * m::sqrt(self.f_clamp_936_1(((k_7342 + 0.3) / (0.6 + (h_7329 * 0.7))), 0, 1))); l_g_HF_6551.set(t0, t1); };
            i_7336 = i_7336 + 1;
        }
        xa_7345 = 0.max(i64f(m::floor((m::min(m0_7343[0], m1_7344[0]) - 2.0))));;
        xb_7346 = (128 - 1).min(i64f(m::ceil((m::max(m0_7343[0], m1_7344[0]) + 2.0))));;
        x_7337 = xa_7345;;
        'l2: while (x_7337 <= xb_7346) {
            k_3_10611 = (m0_7343[1] + (((((x_7337 as f64) + 0.5) - m0_7343[0]) * s_7334) / c_7333));;
            ya_7347 = 0.max(i64f(m::floor(((k_3_10611 - (h_7329 * 1.3)) - 1.0))));;
            yb_7348 = (64 - 1).min(i64f(m::ceil((k_3_10611 + 1.0))));;
            y_7338 = ya_7347;;
            'l3: while (y_7338 <= yb_7348) {
                'c3: {
                    u_3_10609 = ((((((x_7337 as f64) + 0.5) - P_7325.x_.get()) * c_7333) + ((((y_7338 as f64) + 0.5) - P_7325.y_.get()) * s_7334)) - u0_7326);;
                    v_7340 = (v0_7328 - (((((y_7338 as f64) + 0.5) - P_7325.y_.get()) * c_7333) - ((((x_7337 as f64) + 0.5) - P_7325.x_.get()) * s_7334)));;
                    if ((u_3_10609 < (-0.5)) || (u_3_10609 > ((u1_7327 - u0_7326) + 0.5))) {
                        break 'c3;
                    }
                    k_4_10612 = l_g_HF_6551.get(0.max(n_7335.min(i64f(m::round((u_3_10609 * 4.0))))));;
                    a_7341 = m::min(m::min(m::min(m::min(m::min(1.0, ((k_4_10612 - v_7340) + 0.5)), (v_7340 + 0.5)), (u_3_10609 + 0.5)), (((u1_7327 - u0_7326) - u_3_10609) + 0.5)), (k_4_10612 * 1.5));;
                    if (a_7341 > 0.04) {
                        self.f_px_941_2(x_7337, y_7338, &(if (v_7340 < m::min(1.3, (k_4_10612 * 0.4))) { lo_7332.clone() } else { col_7331.clone() }), a_7341);
                    }
                }
                y_7338 = y_7338 + 1;
            }
            x_7337 = x_7337 + 1;
        }
    }

    fn f_at_1040_2(&self, P_7296: &R<S27>, u_7297: i64, v_7298: i64) -> [f64; 2] {
        return [((P_7296.x_.get() + ((u_7297 as f64) * P_7296.c_.get())) - ((v_7298 as f64) * P_7296.s_.get())), ((P_7296.y_.get() + ((u_7297 as f64) * P_7296.s_.get())) + ((v_7298 as f64) * P_7296.c_.get()))];
    }

    fn f_bow_1090(&self, Q_7618: &R<S27>) {
        let mut a_7619: [f64; 2] = <[f64; 2]>::u();
        let mut b_7620: [f64; 2] = <[f64; 2]>::u();
        let mut c_7621: Arr<f64> = <Arr<f64>>::u();
        let mut x_7622: f64 = f64::NAN;
        let mut y_7623: f64 = f64::NAN;
        a_7619 = self.f_at_1040_2(&Q_7618, (-7), (-26));
        b_7620 = self.f_at_1040_2(&Q_7618, 5, (-26));
        c_7621 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![76.0, 88.0, 112.0]), 0.72);
        x_7622 = (Q_7618.x_.get() - 1.0);
        y_7623 = self.f_wireY_1031(x_7622, (-6));
        self.f_thin_946(a_7619[0], a_7619[1], (x_7622 - 4.0), (y_7623 + 0.6), &c_7621, 1.0, 1.0);
        self.f_thin_946(b_7620[0], b_7620[1], (x_7622 + 4.0), (y_7623 + 0.6), &c_7621, 1.0, 1.0);
        self.f_thin_946((x_7622 - 5.0), (self.f_wireY_1031((x_7622 - 5.0), (-6)) + 0.4), (x_7622 + 5.0), (self.f_wireY_1031((x_7622 + 5.0), (-6)) + 0.4), &c_7621, 1.0, 1.0);
    }

    fn f_glow_945_2(&self, cx_6640: f64, cy_6641: f64, r_6642: i64, col_6643: &Arr<f64>, a_6644: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6645: i64 = 0;
        let mut j_6646: i64 = 0;
        let mut d_6647: i64 = 0;
        let mut x_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut p_6650: i64 = 0;
        let mut r2_6651: i64 = 0;
        let mut cx_2_10247: i64 = 0;
        let mut cy_2_10248: i64 = 0;
        let mut col_2_10249: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10253: f64 = f64::NAN;
        if (a_6644 < 0.02) {
            return;
        }
        col_2_10249 = self.f_C_1(&col_6643);;
        cx_2_10247 = i64f(m::round(cx_6640));;
        cy_2_10248 = i64f(m::round(cy_6641));;
        if ((((cx_2_10247 < (-r_6642)) || (cx_2_10247 > (128 + r_6642))) || (cy_2_10248 < (-r_6642))) || (cy_2_10248 > (64 + r_6642))) {
            return;
        }
        r2_6651 = (r_6642 * r_6642);
        j_6646 = (-r_6642);;
        'l1: while (j_6646 <= r_6642) {
            'c1: {
                y_6649 = (cy_2_10248 + j_6646);;
                if ((y_6649 < 0) || (y_6649 >= 64)) {
                    break 'c1;
                }
                i_6645 = (-r_6642);;
                'l2: while (i_6645 <= r_6642) {
                    'c2: {
                        x_6648 = (cx_2_10247 + i_6645);;
                        d_6647 = ((i_6645 * i_6645) + (j_6646 * j_6646));;
                        if (((d_6647 > r2_6651) || (x_6648 < 0)) || (x_6648 >= 128)) {
                            break 'c2;
                        }
                        d_2_10253 = (a_6644 * (1.0 - (m::sqrt((d_6647 as f64)) / (r_6642 as f64))));;
                        p_6650 = (((y_6649 * 128) + x_6648) * 3);;
                        { let t0 = p_6650; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(p_6650)) as f64) * col_2_10249.get(0)) / 255.0) * d_2_10253)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_6650 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 1))) as f64) * col_2_10249.get(1)) / 255.0) * d_2_10253)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_6650 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((p_6650 + 2))) as f64) * col_2_10249.get(2)) / 255.0) * d_2_10253)); l_g_fb_5.set(t6, t8);  };
                    }
                    i_6645 = i_6645 + 1;
                }
            }
            j_6646 = j_6646 + 1;
        }
    }

    fn f_beam_1059(&self, P_7461: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut a_7462: f64 = f64::NAN;
        let mut k_7463: i64 = 0;
        let mut i_7464: i64 = 0;
        let mut q_7465: f64 = f64::NAN;
        let mut h_7466: f64 = f64::NAN;
        let mut y_7467: i64 = 0;
        let mut p_7468: [f64; 2] = <[f64; 2]>::u();
        let mut c_7469: Arr<f64> = <Arr<f64>>::u();
        let mut air_7470: f64 = f64::NAN;
        let mut x_7471: i64 = 0;
        let mut p_3_10668: [f64; 2] = <[f64; 2]>::u();
        let mut y_2_10672: i64 = 0;
        a_7462 = self.g_S_6464.r().d[5].get();
        c_7469 = self.f_C_1(&Arr::of(vec![255.0, 228.0, 160.0]));
        air_7470 = (0.08 + (0.4 * self.f_clamp_936_1((self.g_HZ_6474.get() + (0.4 * (((self.g_pr_6468.r().d[0].get() + self.g_pr_6468.r().d[1].get()) + self.g_pr_6468.r().d[4].get()) + self.g_pr_6468.r().d[3].get()))), 0, 1)));
        x_7471 = 999;
        if (a_7462 < 0.03) {
            return;
        }
        i_7464 = 1;;
        'l1: while (i_7464 < 44) {
            'c1: {
                p_7468 = self.f_at_1040_0(&P_7461, ((-27) - i_7464), ((-10.5) + ((i_7464 as f64) * 0.05)));;
                h_7466 = (1.0 + ((i_7464 as f64) * 0.16));;
                q_7465 = (1.0 - ((i_7464 as f64) / 44.0));;
                k_7463 = x_7471;;
                x_7471 = i64f(m::floor(p_7468[0]));;
                if (x_7471 == k_7463) {
                    break 'c1;
                }
                y_7467 = i64f(m::floor((p_7468[1] - h_7466)));;
                'l2: while ((y_7467 as f64) <= (p_7468[1] + h_7466)) {
                    self.f_px_941_2(x_7471, y_7467, &c_7469, ((((a_7462 * air_7470) * q_7465) * (1.0 - (m::abs(((y_7467 as f64) - p_7468[1])) / (h_7466 + 1.0)))) * (1.4 - (0.7 * self.g_D_6461.get()))));
                    y_7467 = y_7467 + 1;
                }
                if ((x_7471 >= 0) && (x_7471 < 128)) {
                    y_2_10672 = (-4);;
                    'l3: while (y_2_10672 < 4) {
                        self.f_px_941_4(x_7471, (l_g_GS_6532.get(x_7471) + (y_2_10672 as f64)), &c_7469, ((((a_7462 * (0.6 - (0.4 * self.g_D_6461.get()))) * m::min(1.0, ((i_7464 as f64) / 9.0))) * q_7465) * (1.0 - (m::abs(((y_2_10672 as f64) + 0.5)) / 5.0))));
                        y_2_10672 = y_2_10672 + 1;
                    }
                }
            }
            i_7464 = i_7464 + 1;
        }
        p_3_10668 = self.f_at_1040_0(&P_7461, (-26), (-10.5));;
        self.f_glow_945_2(p_3_10668[0], p_3_10668[1], 7, &Arr::of(vec![255.0, 216.0, 128.0]), ((0.75 - (0.4 * self.g_D_6461.get())) * a_7462));
        if (self.g_w1_6467.r().d[3].get() > 0.02) {
            self.f_glow_945_2((p_3_10668[0] - 1.0), p_3_10668[1], 15, &Arr::of(vec![255.0, 224.0, 160.0]), (((0.75 - (0.2 * self.g_D_6461.get())) * a_7462) * self.g_w1_6467.r().d[3].get()));
        }
    }

    fn f_sway_1041(&self, P_7299: &R<S27>) -> R<S27> {
        let mut a_7300: f64 = f64::NAN;
        let mut c_7301: f64 = f64::NAN;
        let mut s_7302: f64 = f64::NAN;
        a_7300 = ((((0.012 * self.g_chop_6487.get()) + ((0.013 * self.g_chop_6487.get()) * self.f_gust_1006(P_7299.x_.get()))) * m::sin((self.g_t_6465.get() * 2.9))) + ((0.006 * self.g_chop_6487.get()) * m::sin(((self.g_t_6465.get() * 4.7) + 1.0))));
        if (self.g_chop_6487.get() < 0.02) {
            return P_7299.clone();
        }
        c_7301 = ((P_7299.c_.get() * m::cos(a_7300)) - (P_7299.s_.get() * m::sin(a_7300)));;
        s_7302 = ((P_7299.s_.get() * m::cos(a_7300)) + (P_7299.c_.get() * m::sin(a_7300)));;
        return R::new(S27 { x_: Cell::new(((P_7299.x_.get() + (3.0 * s_7302)) - (3.0 * P_7299.s_.get()))), y_: Cell::new((P_7299.y_.get() + ((0.25 * self.g_chop_6487.get()) * m::sin(((self.g_t_6465.get() * 3.7) + 2.0))))), c_: Cell::new(c_7301), s_: Cell::new(s_7302) });
    }

    fn f_dab_1043_0(&self, P_7304: &R<S27>, u_7305: f64, v_7306: f64, w_7307: i64, h_7308: f64, col_7309: &Arr<f64>, al_7310: i64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + ((w_7307 as f64) / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + ((w_7307 as f64) / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * (al_7310 as f64)));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_1(&self, P_7304: &R<S27>, u_7305: f64, v_7306: f64, w_7307: f64, h_7308: f64, col_7309: &Arr<f64>, al_7310: i64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + (w_7307 / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + (w_7307 / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * (al_7310 as f64)));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_blade_1054(&self, P_7404: &R<S27>) {
        let mut k_7405: f64 = f64::NAN;
        let mut u_7406: f64 = f64::NAN;
        let mut v_7407: f64 = f64::NAN;
        let mut i_7408: i64 = 0;
        let mut c_7409: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7410: Arr<f64> = <Arr<f64>>::u();
        let mut l_7411: Arr<f64> = <Arr<f64>>::u();
        k_7405 = self.f_sm_947(self.g_S_6464.r().d[19].get());
        u_7406 = (7.0 * (1.0 - k_7405));
        v_7407 = (-6.0 * (1.0 - k_7405));
        c_7409 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![224.0, 88.0, 76.0]), 0.72);
        c2_7410 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![168.0, 60.0, 72.0]), 0.72);
        l_7411 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![255.0, 208.0, 168.0]), 0.6);
        self.f_dab_1043_0(&P_7404, (-27.0 + u_7406), ((-4.6) + v_7407), 5, 1.2, &self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![92.0, 88.0, 120.0]), 0.75), 1);
        i_7408 = 0;;
        'l1: while (i_7408 < 6) {
            self.f_dab_1043_1(&P_7404, (((-29.4) - vg(&([0.6, 0.1, 0.0, 0.3, 0.9, 1.7]), i_7408)) + u_7406), (((-7.4) + ((i_7408 as f64) * 1.15)) + v_7407), 3.2, 1.3, &(if (i_7408 < 1) { l_7411.clone() } else { (if (i_7408 < 5) { c_7409.clone() } else { c2_7410.clone() }) }), 1);
            i_7408 = i_7408 + 1;
        }
    }

    fn f_dab_1043_2(&self, P_7304: &R<S27>, u_7305: f64, v_7306: i64, w_7307: f64, h_7308: i64, col_7309: [f64; 3], al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + (w_7307 / 2.0)) * c_7311)) - (((v_7306 as f64) + ((h_7308 as f64) / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + (w_7307 / 2.0)) * s_7312)) + (((v_7306 as f64) + ((h_7308 as f64) / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + ((h_7308 as f64) * 0.2)) + 1.0);
        ry_7316 = ((((h_7308 as f64) / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, ((((h_7308 as f64) / 2.0) + 0.5) - dv_7322)), (h_7308 as f64));;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_0(x_7317, y_7318, col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_3(&self, P_7304: &R<S27>, u_7305: f64, v_7306: f64, w_7307: f64, h_7308: i64, col_7309: [f64; 3], al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + (w_7307 / 2.0)) * c_7311)) - ((v_7306 + ((h_7308 as f64) / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + (w_7307 / 2.0)) * s_7312)) + ((v_7306 + ((h_7308 as f64) / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + ((h_7308 as f64) * 0.2)) + 1.0);
        ry_7316 = ((((h_7308 as f64) / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, ((((h_7308 as f64) / 2.0) + 0.5) - dv_7322)), (h_7308 as f64));;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_0(x_7317, y_7318, col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_glint_1046(&self, P_7350: &R<S27>) {
        let mut u_7351: f64 = f64::NAN;
        u_7351 = (self.f_wrap_950_1(((self.g_t_6465.get() * 9.0) + (self.g_VS_6489.get() * 0.4)), 110) - 30.0);
        if ((u_7351 < 21.0) && (u_7351 > -24.0)) {
            self.f_dab_1043_2(&P_7350, u_7351, (-13), 2.6, 3, [255.0, 255.0, 255.0], ((0.5 * self.g_D_6461.get()) * self.g_SUN_6476.get()));
            self.f_dab_1043_3(&P_7350, (u_7351 - 1.0), (-8.6), 2.2, 2, [255.0, 255.0, 255.0], ((0.32 * self.g_D_6461.get()) * self.g_SUN_6476.get()));
        }
    }

    fn f_dab_1043_4(&self, P_7304: &R<S27>, u_7305: f64, v_7306: f64, w_7307: i64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + ((w_7307 as f64) / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + ((w_7307 as f64) / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_5(&self, P_7304: &R<S27>, u_7305: i64, v_7306: i64, w_7307: i64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * c_7311)) - (((v_7306 as f64) + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * s_7312)) + (((v_7306 as f64) + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_6(&self, P_7304: &R<S27>, u_7305: f64, v_7306: f64, w_7307: f64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + (w_7307 / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + (w_7307 / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_wetShine_1047(&self, P_7352: &R<S27>) {
        let mut i_7353: i64 = 0;
        let mut q_7354: f64 = f64::NAN;
        let mut u_7355: f64 = f64::NAN;
        let mut a_7356: f64 = f64::NAN;
        let mut c_7357: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7358: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10618: i64 = 0;
        a_7356 = self.g_S_6464.r().d[17].get();
        c_7357 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7358 = self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        self.f_dab_1043_4(&P_7352, (-25.5), (-26.2), 51, 0.8, &c_7357, (0.75 * a_7356));
        self.f_dab_1043_5(&P_7352, (-17), (-30), 34, 0.7, &c_7357, (0.6 * a_7356));
        self.f_dab_1043_4(&P_7352, (-24.5), (-13.4), 49, 0.8, &c_7357, (0.6 * a_7356));
        i_7353 = 0;;
        'l1: while (i_7353 < 5) {
            self.f_dab_1043_6(&P_7352, ((-21.0 + ((i_7353 as f64) * 9.6)) + (1.2 * m::sin(((self.g_t_6465.get() * 0.7) + ((i_7353 * 2) as f64))))), (-12.4), (2.4 + ((i32i(i_7353) & i32i(1)) as f64)), 5.2, &c2_7358, (0.3 * a_7356));
            i_7353 = i_7353 + 1;
        }
        i_2_10618 = 0;;
        'l2: while (i_2_10618 < 11) {
            'c2: {
                q_7354 = self.f_wrap_950_1(((self.g_t_6465.get() * (0.55 + (0.25 * self.f_hsh_938_0(i_2_10618)))) + self.f_hsh_938_1(((i_2_10618 as f64) * 3.7))), 1);;
                if (self.f_hsh_938_1(((i_2_10618 as f64) * 2.3)) > a_7356) {
                    break 'c2;
                }
                u_7355 = (-23.0 + ((i_2_10618 as f64) * 4.5));;
                if (q_7354 < 0.7) {
                    self.f_dab_1043_6(&P_7352, (u_7355 + (0.6 * m::sin(((i_2_10618 as f64) + (q_7354 * 5.0))))), (-24.0 + (q_7354 * 26.0)), 0.8, 1.8, &c_7357, 0.7);
                }
            }
            i_2_10618 = i_2_10618 + 1;
        }
    }

    fn f_dab_1043_7(&self, P_7304: &R<S27>, u_7305: i64, v_7306: f64, w_7307: i64, h_7308: f64, col_7309: [f64; 3], al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_0(x_7317, y_7318, col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_8(&self, P_7304: &R<S27>, u_7305: i64, v_7306: i64, w_7307: i64, h_7308: f64, col_7309: [f64; 3], al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * c_7311)) - (((v_7306 as f64) + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * s_7312)) + (((v_7306 as f64) + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_0(x_7317, y_7318, col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_wiper_1048(&self, P_7359: &R<S27>) {
        let mut a_7360: f64 = f64::NAN;
        let mut k_7361: f64 = f64::NAN;
        let mut p_7362: [f64; 2] = <[f64; 2]>::u();
        let mut q_7363: [f64; 2] = <[f64; 2]>::u();
        a_7360 = self.f_lerp_937_0((-1.5), ((-0.7) + (0.72 * m::sin(self.g_S_6464.r().d[21].get()))), self.f_sm_947(self.g_S_6464.r().d[20].get()));
        k_7361 = (4.3 + (2.2 * m::cos(a_7360)));
        p_7362 = self.f_at_1040_1(&P_7359, (-19.6), (-14.5));
        q_7363 = self.f_at_1040_1(&P_7359, ((-19.6) + (k_7361 * m::sin(a_7360))), ((-14.5) - (k_7361 * m::cos(a_7360))));
        if (self.g_S_6464.r().d[16].get() > 0.05) {
            self.f_dab_1043_7(&P_7359, (-24), (-15.6), 5, 1.6, [232.0, 240.0, 248.0], (0.7 * self.g_S_6464.r().d[16].get()));
            self.f_dab_1043_8(&P_7359, (-24), (-22), 5, 0.9, [232.0, 240.0, 248.0], (0.7 * self.g_S_6464.r().d[16].get()));
        }
        self.f_thin_946(p_7362[0], p_7362[1], q_7363[0], q_7363[1], &self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![40.0, 36.0, 60.0]), 0.75), 0.95, 0.9);
    }

    fn f_dab_1043_9(&self, P_7304: &R<S27>, u_7305: f64, v_7306: i64, w_7307: f64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + ((u_7305 + (w_7307 / 2.0)) * c_7311)) - (((v_7306 as f64) + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + ((u_7305 + (w_7307 / 2.0)) * s_7312)) + (((v_7306 as f64) + (h_7308 / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_ice_1049(&self, P_7364: &R<S27>) {
        let mut i_7365: i64 = 0;
        let mut h_7366: f64 = f64::NAN;
        let mut u_7367: f64 = f64::NAN;
        let mut q_7368: f64 = f64::NAN;
        let mut a_7369: f64 = f64::NAN;
        let mut c_7370: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7371: Arr<f64> = <Arr<f64>>::u();
        let mut g_7372: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7373: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10621: i64 = 0;
        let mut h_3_10624: f64 = f64::NAN;
        a_7369 = self.g_S_6464.r().d[16].get();
        c_7370 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![240.0, 252.0, 255.0]), 0.75);
        c2_7371 = self.f_mix_939(&c_7370, &self.g_SK_6469.r().get(0), 0.6);
        g_7372 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![228.0, 236.0, 244.0]), 0.35);
        g2_7373 = self.f_mix_939(&g_7372, &self.g_SK_6469.r().get(0), 0.3);
        self.f_lay_1044(&P_7364, -18.0, 18.0, -30.0, (1.3 * a_7369), 21, &g_7372, &g2_7373);
        self.f_lay_1044(&P_7364, 18.0, 26.0, -27.0, (1.1 * a_7369), 22, &g_7372, &g2_7373);
        self.f_lay_1044(&P_7364, -25.0, -18.0, -30.0, (1.1 * a_7369), 24, &g_7372, &g2_7373);
        self.f_dab_1043_5(&P_7364, (-26), (-25), 52, 0.9, &c_7370, (0.85 * a_7369));
        i_7365 = 0;;
        'l1: while (i_7365 < 17) {
            u_7367 = ((-25.0 + ((i_7365 as f64) * 3.05)) + (0.8 * self.f_hsh_938_1(((i_7365 as f64) * 3.1))));;
            h_7366 = (a_7369 * (2.0 + (4.6 * self.f_hsh_938_1((((i_7365 as f64) * 5.7) + 2.0)))));;
            self.f_dab_1043_1(&P_7364, u_7367, (-24.4), 1.5, (h_7366 * 0.6), &c_7370, 1);
            self.f_dab_1043_1(&P_7364, (u_7367 + 0.3), ((-24.4) + (h_7366 * 0.55)), 0.9, (h_7366 * 0.5), &c_7370, 1);
            if (h_7366 > 3.0) {
                self.f_dab_1043_9(&P_7364, (u_7367 + 1.1), (-24), 0.6, (h_7366 * 0.5), &c2_7371, 0.8);
            }
            if ((i_7365 % 4) == 1) {
                q_7368 = self.f_wrap_950_1(((self.g_t_6465.get() * 0.6) + self.f_hsh_938_0(i_7365)), 1);;
                if (q_7368 < 0.6) {
                    self.f_dab_1043_6(&P_7364, (u_7367 + 0.2), ((-24.0 + h_7366) + ((q_7368 * q_7368) * 44.0)), 0.8, 1.2, &c_7370, (0.8 * a_7369));
                }
            }
            i_7365 = i_7365 + 1;
        }
        i_2_10621 = 0;;
        'l2: while (i_2_10621 < 9) {
            h_3_10624 = (a_7369 * (1.4 + ((6.4 * self.f_n1_948_0(((i_2_10621 as f64) / 1.9), 91)) * (0.35 + ((i_2_10621 as f64) / 12.0)))));;
            self.f_dab_1043_9(&P_7364, (-25.4), ((-14) + i_2_10621), h_3_10624, 1.05, &(if ((i_2_10621 % 4) == 2) { g2_7373.clone() } else { g_7372.clone() }), 0.95);
            i_2_10621 = i_2_10621 + 1;
        }
        self.f_dab_1043_6(&P_7364, (-27.4), ((-12.8) + (0.2 * a_7369)), 2.6, (1.3 * a_7369), &g_7372, 0.95);
    }

    fn f_dab_1043_10(&self, P_7304: &R<S27>, u_7305: i64, v_7306: f64, w_7307: i64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + (((u_7305 as f64) + ((w_7307 as f64) / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = ((((w_7307 as f64) / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + ((w_7307 as f64) * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, ((((w_7307 as f64) / 2.0) + 0.5) - du_7321)), (w_7307 as f64));;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_dab_1043_11(&self, P_7304: &R<S27>, u_7305: i64, v_7306: f64, w_7307: f64, h_7308: f64, col_7309: &Arr<f64>, al_7310: f64) {
        let mut c_7311: f64 = f64::NAN;
        let mut s_7312: f64 = f64::NAN;
        let mut mx_7313: f64 = f64::NAN;
        let mut my_7314: f64 = f64::NAN;
        let mut rx_7315: f64 = f64::NAN;
        let mut ry_7316: f64 = f64::NAN;
        let mut x_7317: i64 = 0;
        let mut y_7318: i64 = 0;
        let mut a_7319: f64 = f64::NAN;
        let mut b_7320: f64 = f64::NAN;
        let mut du_7321: f64 = f64::NAN;
        let mut dv_7322: f64 = f64::NAN;
        let mut x1_7323: i64 = 0;
        let mut y1_7324: i64 = 0;
        c_7311 = P_7304.c_.get();
        s_7312 = P_7304.s_.get();
        mx_7313 = ((P_7304.x_.get() + (((u_7305 as f64) + (w_7307 / 2.0)) * c_7311)) - ((v_7306 + (h_7308 / 2.0)) * s_7312));
        my_7314 = ((P_7304.y_.get() + (((u_7305 as f64) + (w_7307 / 2.0)) * s_7312)) + ((v_7306 + (h_7308 / 2.0)) * c_7311));
        rx_7315 = (((w_7307 / 2.0) + (h_7308 * 0.2)) + 1.0);
        ry_7316 = (((h_7308 / 2.0) + (w_7307 * 0.2)) + 1.0);
        x1_7323 = (128 - 1).min(i64f(m::ceil((mx_7313 + rx_7315))));
        y1_7324 = (64 - 1).min(i64f(m::ceil((my_7314 + ry_7316))));
        y_7318 = 0.max(i64f(m::floor((my_7314 - ry_7316))));;
        'l1: while (y_7318 <= y1_7324) {
            x_7317 = 0.max(i64f(m::floor((mx_7313 - rx_7315))));;
            'l2: while (x_7317 <= x1_7323) {
                du_7321 = m::abs((((((x_7317 as f64) + 0.5) - mx_7313) * c_7311) + ((((y_7318 as f64) + 0.5) - my_7314) * s_7312)));;
                dv_7322 = m::abs((((((y_7318 as f64) + 0.5) - my_7314) * c_7311) - ((((x_7317 as f64) + 0.5) - mx_7313) * s_7312)));;
                a_7319 = m::min(m::min(1.0, (((w_7307 / 2.0) + 0.5) - du_7321)), w_7307);;
                b_7320 = m::min(m::min(1.0, (((h_7308 / 2.0) + 0.5) - dv_7322)), h_7308);;
                if ((a_7319 > 0.04) && (b_7320 > 0.04)) {
                    self.f_px_941_2(x_7317, y_7318, &col_7309, ((a_7319 * b_7320) * al_7310));
                }
                x_7317 = x_7317 + 1;
            }
            y_7318 = y_7318 + 1;
        }
    }

    fn f_snowLoad_1050(&self, P_7374: &R<S27>) {
        let mut a_7375: f64 = f64::NAN;
        let mut c_7376: Arr<f64> = <Arr<f64>>::u();
        let mut lo_7377: Arr<f64> = <Arr<f64>>::u();
        let mut i_7378: i64 = 0;
        let mut h_7379: f64 = f64::NAN;
        a_7375 = self.g_S_6464.r().d[15].get();
        c_7376 = self.f_snowC_1042(0);
        lo_7377 = self.f_snowC_1042(1);
        self.f_lay_1044(&P_7374, 16.6, 26.8, (-26.2), (3.6 * a_7375), 12, &c_7376, &lo_7377);
        self.f_lay_1044(&P_7374, (-26.8), (-17.2), (-29.3), (3.4 * a_7375), 14, &c_7376, &lo_7377);
        self.f_lay_1044(&P_7374, (-18.8), 18.8, (-28.8), (4.9 * a_7375), 11, &c_7376, &lo_7377);
        self.f_dab_1043_10(&P_7374, (-26), (-24.7), 52, 1.1, &lo_7377, (0.9 * a_7375));
        i_7378 = 0;;
        'l1: while (i_7378 < 26) {
            h_7379 = (a_7375 * (0.5 + (1.7 * self.f_n1_948_0(((i_7378 as f64) / 2.1), 33))));;
            self.f_dab_1043_11(&P_7374, ((-26) + (i_7378 * 2)), (-26.2), 2.05, h_7379, &c_7376, 0.95);
            i_7378 = i_7378 + 1;
        }
        self.f_lay_1044(&P_7374, (-28.4), (-24.6), (-11.8), (1.9 * a_7375), 15, &c_7376, &lo_7377);
        self.f_dab_1043_10(&P_7374, (-25), (-14.7), 50, (0.9 * a_7375), &c_7376, (0.9 * a_7375));
        self.f_lay_1044(&P_7374, (-27.4), -20.0, (-4.9), (1.2 * a_7375), 16, &c_7376, &lo_7377);
    }

    fn f_grains_1051(&self, P_7380: &R<S27>) {
        let mut i_7381: i64 = 0;
        let mut u_7382: f64 = f64::NAN;
        let mut q_7383: f64 = f64::NAN;
        let mut a_7384: f64 = f64::NAN;
        let mut c_7385: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7386: Arr<f64> = <Arr<f64>>::u();
        let mut d_7387: i64 = 0;
        let mut i_2_10627: i64 = 0;
        let mut i_3_10628: i64 = 0;
        let mut u_3_10630: f64 = f64::NAN;
        let mut q_2_10631: f64 = f64::NAN;
        a_7384 = self.g_S_6464.r().d[26].get();
        c_7385 = Arr::of(vec![255.0, 255.0, 255.0]);
        c2_7386 = self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        d_7387 = (if (P_7380.s_.get() > 0.02) { 1 } else { (if (P_7380.s_.get() < (-0.02)) { (-1) } else { 0 }) });
        i_7381 = 0;;
        'l1: while (i_7381 < 21) {
            'c1: {
                if (self.f_hsh_938_1(((i_7381 as f64) * 3.9)) > (a_7384 * 0.92)) {
                    break 'c1;
                }
                u_7382 = ((-17.6) + ((i_7381 as f64) * 1.68));;
                self.f_dab_1043_1(&P_7380, u_7382, (-31.5), 1.6, 1.6, &(if ((i_7381 % 3) != 0) { c_7385.clone() } else { c2_7386.clone() }), 1);
                if (self.f_hsh_938_1(((i_7381 as f64) * 7.1)) < (0.4 * a_7384)) {
                    self.f_dab_1043_1(&P_7380, (u_7382 + 0.8), (-32.8), 1.5, 1.4, &c_7385, 1);
                }
            }
            i_7381 = i_7381 + 1;
        }
        i_2_10627 = 0;;
        'l2: while (i_2_10627 < 5) {
            if (self.f_hsh_938_1((((i_2_10627 as f64) * 2.9) + 5.0)) < (a_7384 * 0.9)) {
                self.f_dab_1043_1(&P_7380, (18.4 + ((i_2_10627 as f64) * 1.6)), (-28.4), 1.5, 1.5, &(if ((i32i(i_2_10627) & i32i(1)) != 0) { c_7385.clone() } else { c2_7386.clone() }), 1);
                if (i_2_10627 < 4) {
                    self.f_dab_1043_1(&P_7380, (-25.0 + ((i_2_10627 as f64) * 1.7)), (-31.4), 1.5, 1.5, &(if ((i32i(i_2_10627) & i32i(1)) != 0) { c2_7386.clone() } else { c_7385.clone() }), 1);
                }
            }
            i_2_10627 = i_2_10627 + 1;
        }
        if (self.f_hsh_938_0(1) < a_7384) {
            self.f_dab_1043_9(&P_7380, (-27.2), (-13), 2.2, 1.1, &c_7385, a_7384);
        }
        if (d_7387 != 0) {
            i_3_10628 = 0;;
            'l3: while (i_3_10628 < 3) {
                q_7383 = self.f_wrap_950_1(((self.g_t_6465.get() * 0.34) + ((i_3_10628 as f64) / 3.0)), 1);;
                u_3_10630 = (q_7383 * 34.0);;
                if (u_3_10630 < 27.0) {
                    self.f_dab_1043_6(&P_7380, ((d_7387 as f64) * u_3_10630), (if (u_3_10630 < 18.0) { (-31.2) } else { -28.0 }), 1.2, 1.2, &c_7385, a_7384);
                } else {
                    q_2_10631 = ((u_3_10630 - 27.0) / 7.0);;
                    self.f_dab_1043_6(&P_7380, ((d_7387 as f64) * (u_3_10630 + 0.6)), (-27.0 + ((27.0 * q_2_10631) * q_2_10631)), 1.3, 1.3, &c_7385, a_7384);
                }
                i_3_10628 = i_3_10628 + 1;
            }
        }
    }

    fn f_sheetOff_1052(&self, P_7388: &R<S27>) {
        let mut x_7389: i64 = 0;
        let mut y_7390: i64 = 0;
        let mut u_7391: f64 = f64::NAN;
        let mut p_7392: f64 = f64::NAN;
        let mut v_7393: i64 = 0;
        let mut a_7394: f64 = f64::NAN;
        let mut c_7395: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7396: Arr<f64> = <Arr<f64>>::u();
        let mut e_7397: f64 = f64::NAN;
        let mut h_7398: f64 = f64::NAN;
        let mut k_7399: f64 = f64::NAN;
        let mut k_2_10635: f64 = f64::NAN;
        a_7394 = self.g_S_6464.r().d[18].get();
        c_7395 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7396 = self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        x_7389 = 0.max(i64f(m::floor(((P_7388.x_.get() + (24.4 * P_7388.s_.get())) - 27.0))));;
        'l1: while ((x_7389 as f64) < m::min(128.0, ((P_7388.x_.get() + (24.4 * P_7388.s_.get())) + 28.0))) {
            'c1: {
                u_7391 = (((((x_7389 as f64) + 0.5) - P_7388.x_.get()) - (24.4 * P_7388.s_.get())) / P_7388.c_.get());;
                p_7392 = ((P_7388.y_.get() + (u_7391 * P_7388.s_.get())) - (24.4 * P_7388.c_.get()));;
                if ((u_7391 < (-26.5)) || (u_7391 > 26.5)) {
                    break 'c1;
                }
                k_7399 = ((self.f_n1_948_0((u_7391 / 1.9), 41) * 0.7) + (0.3 * self.f_n1_948_0(((u_7391 / 1.3) + (self.g_t_6465.get() * 0.9)), 42)));;
                e_7397 = (if (m::abs(u_7391) > 24.8) { 1.0 } else { k_7399 });;
                h_7398 = (a_7394 * (6.0 + (19.0 * e_7397)));;
                y_7390 = i64f(m::floor(p_7392));;
                self.f_px_941_2(x_7389, y_7390, &c_7395, (0.9 * a_7394));
                self.f_px_941_2(x_7389, (y_7390 - 1), &c_7395, (0.45 * a_7394));
                v_7393 = 1;;
                'l2: while (((v_7393 as f64) < h_7398) && ((y_7390 + v_7393) < 64)) {
                    k_2_10635 = self.f_n1_948_0(((((v_7393 as f64) / 3.4) - (self.g_t_6465.get() * 11.0)) + (u_7391 * 0.7)), (43 + (x_7389 % 5)));;
                    if (e_7397 > 0.7) {
                        self.f_px_941_2(x_7389, (y_7390 + v_7393), &(if (k_2_10635 > 0.38) { c_7395.clone() } else { c2_7396.clone() }), (a_7394 * (0.72 - ((v_7393 as f64) * 0.012))));
                    } else {
                        if ((v_7393 < 7) || (k_2_10635 > 0.6)) {
                            self.f_px_941_2(x_7389, (y_7390 + v_7393), &c2_7396, (a_7394 * (if (v_7393 < 7) { (0.42 - ((v_7393 as f64) * 0.05)) } else { 0.14 })));
                        }
                    }
                    v_7393 = v_7393 + 1;
                }
            }
            x_7389 = x_7389 + 1;
        }
    }

    fn f_at_1040_3(&self, P_7296: &R<S27>, u_7297: f64, v_7298: i64) -> [f64; 2] {
        return [((P_7296.x_.get() + (u_7297 * P_7296.c_.get())) - ((v_7298 as f64) * P_7296.s_.get())), ((P_7296.y_.get() + (u_7297 * P_7296.s_.get())) + ((v_7298 as f64) * P_7296.c_.get()))];
    }

    fn f_fogLamps_1053(&self, P_7400: &R<S27>) {
        let mut a_7401: f64 = f64::NAN;
        let mut i_7402: i64 = 0;
        let mut p_7403: [f64; 2] = <[f64; 2]>::u();
        let mut p_2_10641: [f64; 2] = <[f64; 2]>::u();
        let mut p_3_10642: [f64; 2] = <[f64; 2]>::u();
        a_7401 = (self.g_w1_6467.r().d[3].get() * self.f_clamp_936_1((self.g_LMP_6473.get() * 1.2), 0, 1));
        p_7403 = self.f_at_1040_3(&P_7400, (-21.5), (-28));;
        self.f_glow_945_2(p_7403[0], p_7403[1], 9, &Arr::of(vec![255.0, 224.0, 160.0]), (0.5 * a_7401));
        p_2_10641 = self.f_at_1040_2(&P_7400, 26, (-10));;
        self.f_glow_945_2(p_2_10641[0], p_2_10641[1], 6, &Arr::of(vec![255.0, 112.0, 96.0]), (0.6 * a_7401));
        i_7402 = 0;;
        'l1: while (i_7402 < 3) {
            p_3_10642 = self.f_at_1040_2(&P_7400, ((-12) + (i_7402 * 14)), (-19));;
            self.f_glow_945_2(p_3_10642[0], p_3_10642[1], 13, &Arr::of(vec![255.0, 216.0, 144.0]), (0.26 * a_7401));
            i_7402 = i_7402 + 1;
        }
    }

    fn f_dress_1045(&self, P_7349: &R<S27>) {
        if ((((self.g_D_6461.get() * self.g_SUN_6476.get()) > 0.4) && (self.g_S_6464.r().d[17].get() < 0.1)) && (self.g_S_6464.r().d[15].get() < 0.1)) {
            self.f_glint_1046(&P_7349);
        }
        if (self.g_S_6464.r().d[17].get() > 0.02) {
            self.f_wetShine_1047(&P_7349);
        }
        self.f_wiper_1048(&P_7349);
        if (self.g_S_6464.r().d[16].get() > 0.02) {
            self.f_ice_1049(&P_7349);
        }
        if (self.g_S_6464.r().d[15].get() > 0.02) {
            self.f_snowLoad_1050(&P_7349);
        }
        if (self.g_S_6464.r().d[26].get() > 0.02) {
            self.f_grains_1051(&P_7349);
        }
        if (self.g_S_6464.r().d[18].get() > 0.02) {
            self.f_sheetOff_1052(&P_7349);
        }
        if (self.g_w1_6467.r().d[3].get() > 0.05) {
            self.f_fogLamps_1053(&P_7349);
        }
    }

    fn f_px_941_6(&self, x_6617: f64, y_6618: f64, c_6619: [f64; 3], a_6620: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6619 = c_6619;
        let mut p_6621: i64 = 0;
        let mut x_2_10244: i64 = 0;
        let mut y_2_10245: i64 = 0;
        x_2_10244 = i64f(m::floor(x_6617));;
        y_2_10245 = i64f(m::floor(y_6618));;
        if ((((x_2_10244 < 0) || (x_2_10244 >= 128)) || (y_2_10245 < 0)) || (y_2_10245 >= 64)) {
            return;
        }
        p_6621 = (((y_2_10245 * 128) + x_2_10244) * 3);
        if (a_6620.is_nan() || (a_6620 >= 1.0)) {
            l_g_fb_5.set(p_6621, c_6619[0]);;
            l_g_fb_5.set((p_6621 + 1), c_6619[1]);;
            l_g_fb_5.set((p_6621 + 2), c_6619[2]);;
        } else {
            if (a_6620 > 0.0) {
                { let t0 = p_6621; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6619[0] - (l_g_fb_5.geti(p_6621) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6621 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6619[1] - (l_g_fb_5.geti((p_6621 + 1)) as f64)) * a_6620)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6621 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6619[2] - (l_g_fb_5.geti((p_6621 + 2)) as f64)) * a_6620)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_trolley_1057(&self, P_7445: &R<S27>) {
        let mut sw_7446: f64 = f64::NAN;
        let mut a_7447: [f64; 2] = <[f64; 2]>::u();
        let mut x_7448: f64 = f64::NAN;
        let mut y_7449: f64 = f64::NAN;
        let mut c_7450: Arr<f64> = <Arr<f64>>::u();
        let mut q_7451: f64 = f64::NAN;
        let mut b_7452: [f64; 2] = <[f64; 2]>::u();
        let mut a_2_10664: i64 = 0;
        sw_7446 = (self.g_chop_6487.get() * (m::sin((self.g_t_6465.get() * 2.3)) + (0.5 * m::sin(((self.g_t_6465.get() * 3.7) + 1.0)))));
        a_7447 = self.f_at_1040_2(&P_7445, 4, (-30));
        x_7448 = (self.f_at_1040_3(&P_7445, (22.0 + (1.5 * sw_7446)), (-36)))[0];
        y_7449 = self.f_wireY_1031(x_7448, 0);
        c_7450 = self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![76.0, 76.0, 104.0]), 0.72);
        b_7452 = [(((a_7447[0] + x_7448) / 2.0) - (0.6 * sw_7446)), (((a_7447[1] + y_7449) / 2.0) + (1.25 * sw_7446))];
        if (self.g_chop_6487.get() < 0.02) {
            self.f_thin_946(a_7447[0], a_7447[1], x_7448, (y_7449 + 0.6), &c_7450, 1.0, 1.25);
        } else {
            self.f_thin_946(a_7447[0], a_7447[1], b_7452[0], b_7452[1], &c_7450, 1.0, 1.25);
            self.f_thin_946((b_7452[0] + 0.5), b_7452[1], x_7448, (y_7449 + 0.6), &c_7450, 1.0, 1.25);
        }
        self.f_rect_940_0((i64f(m::round(a_7447[0])) - 2), (i64f(m::round(a_7447[1])) - 1), 4, 2, &c_7450, f64::NAN);
        self.f_rect_940_0((i64f(m::round(x_7448)) - 1), i64f(m::floor(y_7449)), 2, 2, &self.f_mix_939(&self.g_DAMB_6471.get(), &Arr::of(vec![224.0, 168.0, 80.0]), 0.6), f64::NAN);
        self.g_S_6464.r().d[39].set(x_7448);;
        self.g_S_6464.r().d[40].set(y_7449);;
        if (self.g_S_6464.r().d[29].get() > 0.0) {
            q_7451 = (self.g_S_6464.r().d[29].get() / 0.5);;
            self.f_glow_945_2(x_7448, y_7449, 8, &Arr::of(vec![168.0, 208.0, 255.0]), (0.9 * q_7451));
            self.f_px_941_6(x_7448, (y_7449 - 1.0), [255.0, 255.0, 255.0], q_7451);
            self.f_px_941_6((x_7448 - 1.0), (y_7449 - 1.0), [255.0, 255.0, 255.0], q_7451);
            a_2_10664 = 0;;
            'l1: while (a_2_10664 < 5) {
                self.f_px_941_6((x_7448 + ((((a_2_10664 as f64) - 1.5) * (1.0 - q_7451)) * 5.0)), ((y_7449 + 1.0) + ((1.0 - q_7451) * (3.0 + (6.0 * self.f_hsh_938_1(((a_2_10664 as f64) + self.g_S_6464.r().d[30].get())))))), (if ((i32i(a_2_10664) & i32i(1)) != 0) { [255.0, 244.0, 192.0] } else { [192.0, 228.0, 255.0] }), q_7451);
                a_2_10664 = a_2_10664 + 1;
            }
        }
    }

    fn f_spill_1091(&self, P_7624: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7625: i64 = 0;
        let mut x_7626: i64 = 0;
        let mut y_7627: i64 = 0;
        let mut p_7628: i64 = 0;
        let mut k_7629: f64 = f64::NAN;
        let mut p_2_10783: i64 = 0;
        i_7625 = (-18);;
        'l1: while (i_7625 < 24) {
            'c1: {
                x_7626 = i64f(m::round((P_7624.x_.get() + (i_7625 as f64))));;
                if ((x_7626 < 0) || (x_7626 >= 128)) {
                    break 'c1;
                }
                y_7627 = 1;;
                'l2: while (y_7627 < 7) {
                    'c2: {
                        k_7629 = ((((self.g_NLIT_6482.get() - 0.3) * 0.34) * (1.0 - ((y_7627 as f64) / 8.0))) * (if ((i_7625 % 7) == 3) { 0.5 } else { 1.0 }));;
                        p_7628 = i64f(m::floor((l_g_GS_6532.get(x_7626) + (y_7627 as f64))));;
                        if ((p_7628 < 0) || (p_7628 >= 64)) {
                            break 'c2;
                        }
                        p_2_10783 = (((p_7628 * 128) + x_7626) * 3);;
                        l_g_fb_5.set(p_2_10783, m::min(255.0, ((l_g_fb_5.geti(p_2_10783) as f64) + (255.0 * k_7629))));;
                        l_g_fb_5.set((p_2_10783 + 1), m::min(255.0, ((l_g_fb_5.geti((p_2_10783 + 1)) as f64) + (190.0 * k_7629))));;
                        l_g_fb_5.set((p_2_10783 + 2), m::min(255.0, ((l_g_fb_5.geti((p_2_10783 + 2)) as f64) + (90.0 * k_7629))));;
                    }
                    y_7627 = y_7627 + 1;
                }
            }
            i_7625 = i_7625 + 1;
        }
    }

    fn f_mirror_1060(&self) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7472: f64 = f64::NAN;
        let mut x_7473: i64 = 0;
        let mut y_7474: i64 = 0;
        let mut g_7475: f64 = f64::NAN;
        let mut p_7476: i64 = 0;
        let mut q_7477: i64 = 0;
        let mut so_7478: i64 = 0;
        let mut k_7479: i64 = 0;
        let mut q_2_10678: i64 = 0;
        a_7472 = self.f_clamp_936_2((((self.g_wet_6486.get() * 0.5) + (self.g_fld_6485.get() * 0.12)) + (self.g_slu_6484.get() * 0.1)), 0, 0.6);
        if (a_7472 < 0.04) {
            return;
        }
        x_7473 = 0;;
        'l1: while (x_7473 < 128) {
            g_7475 = l_g_GS_6532.get(x_7473);;
            y_7474 = 0.max(i64f(m::ceil((g_7475 + 1.0))));;
            'l2: while ((y_7474 as f64) < m::min(64.0, (g_7475 + 5.0))) {
                'c2: {
                    so_7478 = i64f(m::round((m::sin((((y_7474 as f64) * 1.9) + (self.g_t_6465.get() * 1.6))) * (0.5 + self.g_fld_6485.get()))));;
                    k_7479 = self.f_clamp_936_4((x_7473 + so_7478), 0, 127);;
                    q_7477 = i64f(m::round((g_7475 - (((y_7474 as f64) - g_7475) * 3.4))));;
                    if (q_7477 < 0) {
                        break 'c2;
                    }
                    q_2_10678 = (((q_7477 * 128) + k_7479) * 3);;
                    p_7476 = (((y_7474 * 128) + x_7473) * 3);;
                    { let t0 = p_7476; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(q_2_10678) - l_g_fb_5.geti(p_7476)) as f64) * a_7472)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_7476 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((q_2_10678 + 1)) - l_g_fb_5.geti((p_7476 + 1))) as f64) * a_7472)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_7476 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((q_2_10678 + 2)) - l_g_fb_5.geti((p_7476 + 2))) as f64) * a_7472)); l_g_fb_5.set(t6, t8);  };
                }
                y_7474 = y_7474 + 1;
            }
            x_7473 = x_7473 + 1;
        }
    }

    fn f_berm_1055(&self, P_7412: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut k_7413: f64 = f64::NAN;
        let mut x_7414: i64 = 0;
        let mut y_7415: i64 = 0;
        let mut g_7416: f64 = f64::NAN;
        let mut h_7417: f64 = f64::NAN;
        let mut u_7418: f64 = f64::NAN;
        let mut xf_7419: f64 = f64::NAN;
        let mut c_7420: Arr<f64> = <Arr<f64>>::u();
        let mut lo_7421: Arr<f64> = <Arr<f64>>::u();
        let mut i_7422: i64 = 0;
        let mut q_7423: f64 = f64::NAN;
        let mut a_7424: f64 = f64::NAN;
        let mut m_7425: f64 = f64::NAN;
        let mut x_2_10643: i64 = 0;
        k_7413 = (self.f_sm_947(self.g_S_6464.r().d[19].get()) * self.g_cv_6483.get());
        xf_7419 = (P_7412.x_.get() - (30.0 * P_7412.c_.get()));
        c_7420 = self.f_snowC_1042(0);
        lo_7421 = self.f_snowC_1042(1);
        m_7425 = (0.6 + (0.4 * self.f_clamp_936_1((self.g_S_6464.r().d[2].get() / 6.0), 0, 1)));
        x_7414 = 0.max(i64f(m::floor((xf_7419 - 13.0))));;
        'l1: while (x_7414 < 128) {
            'c1: {
                u_7418 = (((x_7414 as f64) + 0.5) - xf_7419);;
                if (u_7418 < 1.5) {
                    h_7417 = (((7.0 * m_7425) * m::pow(self.f_clamp_936_1(((u_7418 + 12.5) / 12.0), 0, 1), 1.3)) * (0.72 + (0.4 * self.f_n1_948_0((((x_7414 as f64) + (self.g_VS_6489.get() * 1.6)) / 2.6), 81))));;
                } else {
                    h_7417 = ((if (u_7418 < 58.0) { 5.6 } else { self.f_lerp_937_0(5.6, 3.4, self.f_clamp_936_1(((u_7418 - 58.0) / 16.0), 0, 1)) }) * (0.84 + (0.22 * self.f_n1_948_0((((x_7414 as f64) + self.g_CX3_6490.get()) / 4.3), 82))));;
                }
                h_7417 = (h_7417 * k_7413);;
                if (h_7417 < 0.3) {
                    break 'c1;
                }
                g_7416 = (l_g_GS_6532.get(x_7414) + 2.6);;
                y_7415 = i64f(m::floor((g_7416 - h_7417)));;
                'l2: while ((y_7415 as f64) <= g_7416) {
                    a_7424 = m::min(m::min(1.0, (((y_7415 + 1) as f64) - (g_7416 - h_7417))), ((g_7416 - (y_7415 as f64)) + 0.3));;
                    if (((y_7415 >= 0) && (y_7415 < 64)) && (a_7424 > 0.0)) {
                        self.f_px_941_2(x_7414, y_7415, &(if (((y_7415 as f64) > (g_7416 - 1.4)) || ((u_7418 < 1.5) && ((y_7415 as f64) > (g_7416 - (h_7417 * 0.5))))) { lo_7421.clone() } else { c_7420.clone() }), a_7424);
                    }
                    y_7415 = y_7415 + 1;
                }
            }
            x_7414 = x_7414 + 1;
        }
        if (self.g_S_6464.r().d[2].get() > 1.0) {
            i_7422 = 0;;
            'l3: while (i_7422 < 9) {
                q_7423 = self.f_wrap_950_1(((self.g_t_6465.get() * (1.1 + (0.5 * self.f_hsh_938_0(i_7422)))) + self.f_hsh_938_1(((i_7422 as f64) * 3.3))), 1);;
                x_2_10643 = i64f(m::round(((xf_7419 - 5.0) - (q_7423 * (5.0 + (7.0 * self.f_hsh_938_0((i_7422 * 5))))))));;
                if ((x_2_10643 >= 0) && (x_2_10643 < 128)) {
                    self.f_rect_940_4(x_2_10643, ((l_g_GS_6532.get(x_2_10643) - 3.0) - (m::sin((q_7423 * 3.141592653589793)) * (2.0 + (4.0 * self.f_hsh_938_0((i_7422 * 7)))))), (if ((i_7422 % 3) != 0) { 1 } else { 2 }), 1, &c_7420, (k_7413 * (1.0 - (q_7423 * 0.6))));
                }
                i_7422 = i_7422 + 1;
            }
        }
    }

    fn f_spray_1061(&self, P_7480: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut a_7481: f64 = f64::NAN;
        let mut k_7482: i64 = 0;
        let mut i_7483: i64 = 0;
        let mut h_7484: i64 = 0;
        let mut x_7485: i64 = 0;
        let mut y_7486: i64 = 0;
        let mut c_7487: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7488: Arr<f64> = <Arr<f64>>::u();
        let mut k_3_10682: f64 = f64::NAN;
        let mut i_3_10684: i64 = 0;
        let mut x_3_10687: i64 = 0;
        a_7481 = (self.f_clamp_936_1((self.g_S_6464.r().d[2].get() / 8.0), 0, 1) * self.f_clamp_936_2(((((self.g_wet_6486.get() * 0.5) + (self.g_fld_6485.get() * 1.1)) + (self.g_slu_6484.get() * 0.8)) + (self.f_sm_947(self.g_cv_6483.get()) * 0.5)), 0, 1.3));
        c_7487 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        c2_7488 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6472.get(), &self.g_SK_6469.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        if (a_7481 > 0.05) {
            k_7482 = 0;;
            'l1: while (k_7482 < 3) {
                if ((k_7482 == 2) && (self.g_fld_6485.get() < 0.2)) {
                    break 'l1;
                }
                i_7483 = 0;;
                'l2: while ((i_7483 as f64) < (13.0 + (5.0 * self.g_fld_6485.get()))) {
                    'c2: {
                        h_7484 = i64f(m::round(((((1.4 + (((4.4 + (2.6 * self.g_fld_6485.get())) * a_7481) * (if (k_7482 != 0) { 1.0 } else { 0.7 }))) * m::pow((1.0 - ((i_7483 as f64) / (14.0 + (5.0 * self.g_fld_6485.get())))), 0.8)) * (0.35 + self.f_n1_948_0((((i_7483 as f64) / 1.6) - (self.g_t_6465.get() * 9.0)), (k_7482 + 51)))) * (if (k_7482 == 2) { m::min(1.0, (((i_7483 + 1) as f64) / 5.0)) } else { 1.0 }))));;
                        x_7485 = (i64f(m::round(P_7480.x_.get())) + (if (k_7482 == 2) { ((-20) - i_7483) } else { ((if (k_7482 != 0) { 11 } else { (-5) }) + i_7483) }));;
                        if (((h_7484 < 1) || (x_7485 < 0)) || (x_7485 >= 128)) {
                            break 'c2;
                        }
                        y_7486 = (i64f(m::round(l_g_GS_6532.get(x_7485))) + 1);;
                        self.f_vl_943_0(x_7485, (y_7486 - h_7484), h_7484, &c2_7488, (0.85 - (0.25 * self.g_fld_6485.get())));
                        self.f_vl_943_0(x_7485, (y_7486 - h_7484), (1 + (if (h_7484 > 3) { 1 } else { 0 })), &c_7487, 0.95);
                    }
                    i_7483 = i_7483 + 1;
                }
                k_7482 = k_7482 + 1;
            }
        }
        if (self.g_S_6464.r().d[32].get() > 0.02) {
            i_3_10684 = 0;;
            'l3: while (i_3_10684 < 9) {
                k_3_10682 = self.f_wrap_950_1(((self.g_t_6465.get() * 3.0) + ((i_3_10684 as f64) * 0.37)), 1);;
                x_3_10687 = i64f(m::round(((P_7480.x_.get() + ((if ((i32i(i_3_10684) & i32i(1)) != 0) { 9 } else { (-7) }) as f64)) + (k_3_10682 * 13.0))));;
                if ((x_3_10687 >= 0) && (x_3_10687 < 128)) {
                    self.f_px_941_5(x_3_10687, ((l_g_GS_6532.get(x_3_10687) - 1.0) - (m::sin((k_3_10682 * 3.141592653589793)) * (2.0 + (4.0 * self.f_hsh_938_0(i_3_10684))))), (if ((i_3_10684 % 3) != 0) { [255.0, 216.0, 112.0] } else { [255.0, 248.0, 208.0] }), (self.g_S_6464.r().d[32].get() * (1.0 - k_3_10682)));
                }
                i_3_10684 = i_3_10684 + 1;
            }
        }
    }

    fn f_bloom_1068(&self) -> f64 {
        let mut s_7536: f64 = f64::NAN;
        s_7536 = (2880.0 - self.f_wrap_950_1(self.g_VS_6489.get(), 2880));
        return self.f_clamp_936_1(m::min(((s_7536 - 500.0) / 50.0), ((800.0 - s_7536) / 50.0)), 0, 1);
    }

    fn f_inTram_1062_0(&self, x_7489: f64, y_7490: f64, P_7491: &R<S27>) -> bool {
        let mut dx_7492: f64 = f64::NAN;
        let mut dy_7493: f64 = f64::NAN;
        let mut u_7494: f64 = f64::NAN;
        let mut v_7495: f64 = f64::NAN;
        dx_7492 = (x_7489 - P_7491.x_.get());
        dy_7493 = (y_7490 - P_7491.y_.get());
        u_7494 = ((dx_7492 * P_7491.c_.get()) + (dy_7493 * P_7491.s_.get()));
        v_7495 = ((dy_7493 * P_7491.c_.get()) - (dx_7492 * P_7491.s_.get()));
        return ((((u_7494 > -26.0) && (u_7494 < 26.0)) && (v_7495 > -29.0)) && (v_7495 < 0.0));
    }

    fn f_fallen_1067(&self, P_7528: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut i_7529: i64 = 0;
        let mut q_7530: f64 = f64::NAN;
        let mut n_7531: i64 = 0;
        let mut x_7532: i64 = 0;
        let mut y_7533: f64 = f64::NAN;
        let mut xw_7534: i64 = 0;
        let mut k_7535: f64 = f64::NAN;
        let mut i_2_10735: i64 = 0;
        let mut q_3_10738: f64 = f64::NAN;
        let mut x_3_10740: f64 = f64::NAN;
        k_7535 = self.f_bloom_1068();
        i_7529 = 0;;
        'l1: while (i_7529 < 44) {
            'c1: {
                xw_7534 = (i64f(m::floor(((self.g_VS_6489.get() - 82.0) / 3.0))) + i_7529);;
                q_7530 = (2880.0 - self.f_wrap_950_0((xw_7534 * 3), 2880));;
                if (((q_7530 < 545.0) || (q_7530 > 760.0)) || (self.f_hsh_938_1(((xw_7534 as f64) * 2.9)) < 0.35)) {
                    break 'c1;
                }
                x_7532 = i64f(m::round(((((xw_7534 * 3) as f64) - self.g_VS_6489.get()) + 82.0)));;
                if ((x_7532 >= 0) && (x_7532 < 128)) {
                    self.f_px_941_4(x_7532, ((l_g_GS_6532.get(x_7532) - 9.0) + (14.0 * self.f_hsh_938_1(((xw_7534 as f64) * 7.7)))), &self.f_A_1004(&(if ((i32i(xw_7534) & i32i(1)) != 0) { Arr::of(vec![216.0, 176.0, 244.0]) } else { Arr::of(vec![184.0, 140.0, 228.0]) }), f64::NAN), (1.0 - (self.g_cv_6483.get() * 0.8)));
                }
            }
            i_7529 = i_7529 + 1;
        }
        if (k_7535 > 0.02) {
            i_2_10735 = 0;;
            'l2: while ((i_2_10735 as f64) < (16.0 * k_7535)) {
                q_3_10738 = ((self.g_t_6465.get() * (0.13 + (0.05 * self.f_hsh_938_0(i_2_10735)))) + self.f_hsh_938_1(((i_2_10735 as f64) * 3.7)));;
                n_7531 = i64f(m::floor(q_3_10738));;
                q_3_10738 = (q_3_10738 - (n_7531 as f64));;
                x_3_10740 = self.f_wrap_950_1((((self.f_hsh_938_1((((i_2_10735 as f64) * 9.1) + (n_7531 as f64))) * 128.0) - (self.g_VS_6489.get() * 0.8)) + (m::sin(((q_3_10738 * 9.0) + (i_2_10735 as f64))) * 3.0)), 128);;
                y_7533 = (6.0 + (q_3_10738 * 48.0));;
                if !self.f_inTram_1062_0(x_3_10740, y_7533, &P_7528) {
                    self.f_rect_940_0(i64f(m::round(x_3_10740)), i64f(m::round(y_7533)), (if ((i_2_10735 % 3) != 0) { 1 } else { 2 }), 1, &self.f_A_1004(&Arr::of(vec![228.0, 192.0, 252.0]), f64::NAN), f64::NAN);
                }
                i_2_10735 = i_2_10735 + 1;
            }
        }
    }

    fn f_petals_1066(&self, a_7520: f64, P_7521: &R<S27>, col_7522: f64) {
        let mut i_7523: i64 = 0;
        let mut q_7524: f64 = f64::NAN;
        let mut x_7525: f64 = f64::NAN;
        let mut y_7526: f64 = f64::NAN;
        let mut g_7527: f64 = f64::NAN;
        i_7523 = 0;;
        'l1: while (i_7523 < 28) {
            'c1: {
                q_7524 = ((self.g_t_6465.get() * (0.3 + (0.16 * self.f_hsh_938_1(((i_7523 as f64) * 2.7))))) + self.f_hsh_938_1(((i_7523 as f64) * 5.1)));;
                q_7524 = (q_7524 - (i64f(m::floor(q_7524)) as f64));;
                x_7525 = ((q_7524 * 170.0) - 20.0);;
                g_7527 = self.f_gust_1006(x_7525);;
                if (self.f_hsh_938_1(((i_7523 as f64) * 3.3)) > (a_7520 * (0.3 + g_7527))) {
                    break 'c1;
                }
                y_7526 = (((6.0 + (44.0 * self.f_hsh_938_1(((i_7523 as f64) * 8.7)))) + (7.0 * m::sin(((q_7524 * 9.0) + (i_7523 as f64))))) - (6.0 * g_7527));;
                if self.f_inTram_1062_0(x_7525, y_7526, &P_7521) {
                    break 'c1;
                }
                self.f_rect_940_0(i64f(m::round(x_7525)), i64f(m::round(y_7526)), 2, 1, &self.f_A_1004(&(if ((i_7523 % 3) != 0) { Arr::of(vec![220.0, 172.0, 248.0]) } else { (if ((i_7523 % 2) != 0) { Arr::of(vec![255.0, 224.0, 140.0]) } else { Arr::of(vec![248.0, 132.0, 172.0]) }) }), f64::NAN), f64::NAN);
            }
            i_7523 = i_7523 + 1;
        }
    }

    fn f_vl_943_2(&self, x_6627: f64, y_6628: f64, h_6629: i64, c_6630: &Arr<f64>, a_6631: f64) {
        self.f_rect_940_3(x_6627, y_6628, 1, h_6629, &c_6630, a_6631);
    }

    fn f_inTram_1062_1(&self, x_7489: i64, y_7490: f64, P_7491: &R<S27>) -> bool {
        let mut dx_7492: f64 = f64::NAN;
        let mut dy_7493: f64 = f64::NAN;
        let mut u_7494: f64 = f64::NAN;
        let mut v_7495: f64 = f64::NAN;
        dx_7492 = ((x_7489 as f64) - P_7491.x_.get());
        dy_7493 = (y_7490 - P_7491.y_.get());
        u_7494 = ((dx_7492 * P_7491.c_.get()) + (dy_7493 * P_7491.s_.get()));
        v_7495 = ((dy_7493 * P_7491.c_.get()) - (dx_7492 * P_7491.s_.get()));
        return ((((u_7494 > -26.0) && (u_7494 < 26.0)) && (v_7495 > -29.0)) && (v_7495 < 0.0));
    }

    fn f_roofY_1064_0(&self, x_7508: i64, P_7509: &R<S27>) -> f64 {
        return ((P_7509.y_.get() + ((((x_7508 as f64) - P_7509.x_.get()) * P_7509.s_.get()) / P_7509.c_.get())) - (29.0 / P_7509.c_.get()));
    }

    fn f_vl_943_3(&self, x_6627: i64, y_6628: f64, h_6629: i64, c_6630: &Arr<f64>, a_6631: f64) {
        self.f_rect_940_4(x_6627, y_6628, 1, h_6629, &c_6630, a_6631);
    }

    fn f_rect_940_6(&self, x_6601: f64, y_6602: f64, w_6603: i64, h_6604: i64, c_6605: [f64; 3], a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6605 = c_6605;
        let mut x0_6607: i64 = 0;
        let mut y0_6608: i64 = 0;
        let mut x1_6609: i64 = 0;
        let mut y1_6610: i64 = 0;
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut p_6613: i64 = 0;
        let mut r_6614: f64 = f64::NAN;
        let mut g_6615: f64 = f64::NAN;
        let mut b_6616: f64 = f64::NAN;
        let mut j_2_10238: i64 = 0;
        let mut i_3_10241: i64 = 0;
        let mut p_3_10243: i64 = 0;
        x0_6607 = i64f(m::floor(x_6601));
        y0_6608 = i64f(m::floor(y_6602));
        x1_6609 = (x0_6607 + w_6603);
        y1_6610 = (y0_6608 + h_6604);
        r_6614 = c_6605[0];
        g_6615 = c_6605[1];
        b_6616 = c_6605[2];
        if (x0_6607 < 0) {
            x0_6607 = 0;;
        }
        if (y0_6608 < 0) {
            y0_6608 = 0;;
        }
        if (x1_6609 > 128) {
            x1_6609 = 128;;
        }
        if (y1_6610 > 64) {
            y1_6610 = 64;;
        }
        if (a_6606.is_nan() || (a_6606 >= 1.0)) {
            j_6612 = y0_6608;;
            'l1: while (j_6612 < y1_6610) {
                i_6611 = x0_6607;; p_6613 = (((j_6612 * 128) + x0_6607) * 3);;
                'l2: while (i_6611 < x1_6609) {
                    l_g_fb_5.set(p_6613, r_6614);;
                    l_g_fb_5.set((p_6613 + 1), g_6615);;
                    l_g_fb_5.set((p_6613 + 2), b_6616);;
                    i_6611 = i_6611 + 1; p_6613 = (p_6613 + 3);;
                }
                j_6612 = j_6612 + 1;
            }
        } else {
            if (a_6606 > 0.0) {
                j_2_10238 = y0_6608;;
                'l3: while (j_2_10238 < y1_6610) {
                    i_3_10241 = x0_6607;; p_3_10243 = (((j_2_10238 * 128) + x0_6607) * 3);;
                    'l4: while (i_3_10241 < x1_6609) {
                        { let t0 = p_3_10243; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6614 - (l_g_fb_5.geti(p_3_10243) as f64)) * a_6606)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10243 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6615 - (l_g_fb_5.geti((p_3_10243 + 1)) as f64)) * a_6606)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10243 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6616 - (l_g_fb_5.geti((p_3_10243 + 2)) as f64)) * a_6606)); l_g_fb_5.set(t6, t8);  };
                        i_3_10241 = i_3_10241 + 1; p_3_10243 = (p_3_10243 + 3);;
                    }
                    j_2_10238 = j_2_10238 + 1;
                }
            }
        }
    }

    fn f_inTram_1062_2(&self, x_7489: f64, y_7490: i64, P_7491: &R<S27>) -> bool {
        let mut dx_7492: f64 = f64::NAN;
        let mut dy_7493: f64 = f64::NAN;
        let mut u_7494: f64 = f64::NAN;
        let mut v_7495: f64 = f64::NAN;
        dx_7492 = (x_7489 - P_7491.x_.get());
        dy_7493 = ((y_7490 as f64) - P_7491.y_.get());
        u_7494 = ((dx_7492 * P_7491.c_.get()) + (dy_7493 * P_7491.s_.get()));
        v_7495 = ((dy_7493 * P_7491.c_.get()) - (dx_7492 * P_7491.s_.get()));
        return ((((u_7494 > -26.0) && (u_7494 < 26.0)) && (v_7495 > -29.0)) && (v_7495 < 0.0));
    }

    fn f_roofY_1064_1(&self, x_7508: f64, P_7509: &R<S27>) -> f64 {
        return ((P_7509.y_.get() + (((x_7508 - P_7509.x_.get()) * P_7509.s_.get()) / P_7509.c_.get())) - (29.0 / P_7509.c_.get()));
    }

    fn f_hail_1065(&self, P_7510: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut i_7511: i64 = 0;
        let mut q_7512: f64 = f64::NAN;
        let mut n_7513: i64 = 0;
        let mut x_7514: f64 = f64::NAN;
        let mut y_7515: f64 = f64::NAN;
        let mut v_7516: f64 = f64::NAN;
        let mut sf_7517: f64 = f64::NAN;
        let mut j_7518: f64 = f64::NAN;
        let mut a_7519: f64 = f64::NAN;
        let mut q_2_10722: f64 = f64::NAN;
        let mut j_2_10729: f64 = f64::NAN;
        a_7519 = self.g_pr_6468.r().d[5].get();
        i_7511 = 0;;
        'l1: while ((i_7511 as f64) < (50.0 * a_7519)) {
            'c1: {
                q_7512 = ((self.g_t_6465.get() * 0.72) + self.f_hsh_938_1(((i_7511 as f64) * 4.7)));;
                n_7513 = i64f(m::floor(q_7512));;
                q_2_10722 = ((q_7512 - (n_7513 as f64)) / 0.72);;
                x_7514 = (i64f(m::floor((self.f_hsh_938_1((((i_7511 as f64) * 7.3) + ((n_7513 as f64) * 2.1))) * 128.0))) as f64);;
                v_7516 = (self.f_hsh_938_0((i_7511 + (n_7513 * 5))) - 0.5);;
                sf_7517 = ((self.g_TOP3_6403.r().getif(self.f_wrap_950_1((x_7514 + self.g_CX3_6490.get()), 2880)) as f64) - self.g_CY3_6491.get());;
                if ((((i32i(i_7511) & i32i(1)) != 0) || (sf_7517 > 60.0)) || (sf_7517 < 2.0)) {
                    sf_7517 = ((l_g_GS_6532.getf(x_7514) - 8.0) + (12.0 * self.f_hsh_938_0(((i_7511 * 3) + n_7513))));;
                }
                if (m::abs((x_7514 - P_7510.x_.get())) < 24.0) {
                    sf_7517 = self.f_roofY_1064_1(x_7514, &P_7510);;
                }
                if (q_2_10722 < 0.4) {
                    y_7515 = (sf_7517 - ((0.4 - q_2_10722) * 130.0));;
                } else {
                    if (q_2_10722 < 0.85) {
                        j_7518 = ((q_2_10722 - 0.4) / 0.45);;
                        y_7515 = (sf_7517 - (m::sin((j_7518 * 3.141592653589793)) * 8.0));;
                        x_7514 = (x_7514 + ((v_7516 * 16.0) * j_7518));;
                    } else {
                        j_2_10729 = ((q_2_10722 - 0.85) / 0.54);;
                        if (j_2_10729 > 1.0) {
                            break 'c1;
                        }
                        y_7515 = (sf_7517 - (m::max(0.0, m::sin(((j_2_10729 * 2.0) * 3.141592653589793))) * 3.0));;
                        x_7514 = (x_7514 + (v_7516 * (16.0 + (8.0 * j_2_10729))));;
                    }
                }
                if !self.f_inTram_1062_0(x_7514, y_7515, &P_7510) {
                    self.f_rect_940_1(i64f(m::round(x_7514)), (i64f(m::round(y_7515)) - 1), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                }
            }
            i_7511 = i_7511 + 1;
        }
    }

    fn f_falling_1063(&self, P_7496: &R<S27>) {
        let l_g_GS_6532 = self.g_GS_6532.sl();
        let mut i_7497: i64 = 0;
        let mut q_7498: f64 = f64::NAN;
        let mut n_7499: i64 = 0;
        let mut x_7500: f64 = f64::NAN;
        let mut y_7501: f64 = f64::NAN;
        let mut a_7502: f64 = f64::NAN;
        let mut c_7503: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7504: Arr<f64> = <Arr<f64>>::u();
        let mut j_7505: i64 = 0;
        let mut a_2_10689: f64 = f64::NAN;
        let mut a_3_10690: f64 = f64::NAN;
        let mut a_4_10691: f64 = f64::NAN;
        let mut a_5_10692: f64 = f64::NAN;
        let mut a_6_10693: f64 = f64::NAN;
        let mut i_2_10694: i64 = 0;
        let mut i_3_10695: i64 = 0;
        let mut i_4_10696: i64 = 0;
        let mut i_5_10697: i64 = 0;
        let mut i_6_10698: i64 = 0;
        let mut q_3_10700: f64 = f64::NAN;
        let mut q_4_10701: f64 = f64::NAN;
        let mut q_5_10702: f64 = f64::NAN;
        let mut q_6_10703: f64 = f64::NAN;
        let mut q_7_10704: f64 = f64::NAN;
        let mut n_3_10706: i64 = 0;
        let mut n_4_10707: i64 = 0;
        let mut n_5_10708: i64 = 0;
        let mut n_6_10709: i64 = 0;
        let mut n_7_10710: i64 = 0;
        let mut x_3_10712: f64 = f64::NAN;
        let mut x_4_10713: f64 = f64::NAN;
        let mut x_5_10714: i64 = 0;
        let mut x_6_10715: f64 = f64::NAN;
        let mut x_7_10716: f64 = f64::NAN;
        let mut j_3_10718: i64 = 0;
        let mut y_3_10720: f64 = f64::NAN;
        let mut y_4_10721: i64 = 0;
        c_7503 = self.f_mix_939(&self.g_SK_6469.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7504 = self.f_mix_939(&self.g_SK_6469.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        a_7502 = self.g_pr_6468.r().d[0].get();;
        i_7497 = 0;;
        'l1: while ((i_7497 as f64) < (46.0 * a_7502)) {
            q_7498 = ((self.g_t_6465.get() * 1.05) + self.f_hsh_938_1(((i_7497 as f64) * 3.1)));;
            n_7499 = i64f(m::floor(q_7498));;
            q_7498 = (q_7498 - (n_7499 as f64));;
            x_7500 = (((self.f_hsh_938_1((((i_7497 as f64) * 5.3) + ((n_7499 as f64) * 1.7))) * 142.0) - 14.0) + (q_7498 * 14.0));;
            if !self.f_inTram_1062_0(x_7500, (q_7498 * 66.0), &P_7496) {
                j_7505 = 0;;
                'l2: while (j_7505 < 3) {
                    self.f_vl_943_2((x_7500 - ((j_7505 as f64) * 0.6)), ((q_7498 * 66.0) - ((j_7505 * 2) as f64)), 2, &(if ((i32i(i_7497) & i32i(1)) != 0) { c_7503.clone() } else { c2_7504.clone() }), (0.6 - ((j_7505 as f64) * 0.12)));
                    j_7505 = j_7505 + 1;
                }
            }
            i_7497 = i_7497 + 1;
        }
        a_2_10689 = self.g_pr_6468.r().d[2].get();;
        i_2_10694 = 0;;
        'l3: while ((i_2_10694 as f64) < (52.0 * a_2_10689)) {
            q_3_10700 = ((self.g_t_6465.get() * 1.6) + self.f_hsh_938_1(((i_2_10694 as f64) * 3.1)));;
            n_3_10706 = i64f(m::floor(q_3_10700));;
            q_3_10700 = (q_3_10700 - (n_3_10706 as f64));;
            x_3_10712 = (((self.f_hsh_938_1((((i_2_10694 as f64) * 5.3) + ((n_3_10706 as f64) * 1.7))) * 200.0) - 66.0) + (q_3_10700 * 66.0));;
            if !self.f_inTram_1062_0(x_3_10712, (q_3_10700 * 66.0), &P_7496) {
                j_3_10718 = 0;;
                'l4: while (j_3_10718 < 6) {
                    self.f_px_941_3((x_3_10712 - ((j_3_10718 as f64) * 1.05)), ((q_3_10700 * 66.0) - (j_3_10718 as f64)), &(if ((i32i(i_2_10694) & i32i(1)) != 0) { c_7503.clone() } else { c2_7504.clone() }), (0.62 - ((j_3_10718 as f64) * 0.08)));
                    j_3_10718 = j_3_10718 + 1;
                }
            }
            i_2_10694 = i_2_10694 + 1;
        }
        a_3_10690 = self.g_pr_6468.r().d[1].get();;
        i_3_10695 = 0;;
        'l5: while ((i_3_10695 as f64) < (66.0 * a_3_10690)) {
            q_4_10701 = ((self.g_t_6465.get() * 1.55) + self.f_hsh_938_1(((i_3_10695 as f64) * 3.1)));;
            n_4_10707 = i64f(m::floor(q_4_10701));;
            q_4_10701 = (q_4_10701 - (n_4_10707 as f64));;
            x_4_10713 = (self.f_hsh_938_1((((i_3_10695 as f64) * 5.3) + ((n_4_10707 as f64) * 1.7))) * 128.0);;
            if !self.f_inTram_1062_0(x_4_10713, ((q_4_10701 * 74.0) - 4.0), &P_7496) {
                self.f_vl_943_2(x_4_10713, ((q_4_10701 * 74.0) - 10.0), 9, &(if ((i32i(i_3_10695) & i32i(1)) != 0) { c_7503.clone() } else { c2_7504.clone() }), 0.5);
            }
            i_3_10695 = i_3_10695 + 1;
        }
        a_4_10691 = m::max(m::max(self.g_pr_6468.r().d[1].get(), (self.g_pr_6468.r().d[0].get() * 0.4)), (self.g_pr_6468.r().d[2].get() * 0.5));;
        if (a_4_10691 > 0.05) {
            i_4_10696 = 0;;
            'l6: while ((i_4_10696 as f64) < (24.0 * a_4_10691)) {
                q_5_10702 = ((self.g_t_6465.get() * 1.3) + self.f_hsh_938_1(((i_4_10696 as f64) * 4.3)));;
                n_5_10708 = i64f(m::floor(q_5_10702));;
                q_5_10702 = (q_5_10702 - (n_5_10708 as f64));;
                x_5_10714 = i64f(m::floor((self.f_hsh_938_1((((i_4_10696 as f64) * 3.3) + ((n_5_10708 as f64) * 2.3))) * 128.0)));;
                y_7501 = ((l_g_GS_6532.get(x_5_10714) - 8.0) + (self.f_hsh_938_1((((i_4_10696 as f64) * 7.1) + ((n_5_10708 as f64) * 1.7))) * 13.0));;
                if self.f_inTram_1062_1(x_5_10714, (y_7501 - 2.0), &P_7496) {
                    y_7501 = self.f_roofY_1064_0(x_5_10714, &P_7496);;
                }
                if (q_5_10702 < 0.3) {
                    self.f_vl_943_3(x_5_10714, (y_7501 - 1.0), 2, &c_7503, 0.8);
                } else {
                    self.f_hl_942_3(((x_5_10714 - 1) - i64f(m::round((q_5_10702 * 2.0)))), y_7501, (3 + i64f(m::round((q_5_10702 * 4.0)))), &c_7503, (0.6 * (1.0 - q_5_10702)));
                }
                i_4_10696 = i_4_10696 + 1;
            }
        }
        a_5_10692 = self.g_pr_6468.r().d[3].get();;
        i_5_10697 = 0;;
        'l7: while ((i_5_10697 as f64) < (46.0 * a_5_10692)) {
            'c7: {
                q_6_10703 = ((self.g_t_6465.get() * (if ((i32i(i_5_10697) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_1(((i_5_10697 as f64) * 3.7)));;
                n_6_10709 = i64f(m::floor(q_6_10703));;
                q_6_10703 = (q_6_10703 - (n_6_10709 as f64));;
                x_6_10715 = (((self.f_hsh_938_1((((i_5_10697 as f64) * 5.9) + ((n_6_10709 as f64) * 1.3))) * 148.0) - 22.0) + (q_6_10703 * 22.0));;
                y_3_10720 = (q_6_10703 * 66.0);;
                if self.f_inTram_1062_0(x_6_10715, y_3_10720, &P_7496) {
                    break 'c7;
                }
                if ((i32i(i_5_10697) & i32i(1)) != 0) {
                    self.f_vl_943_2(x_6_10715, y_3_10720, 2, &c_7503, 0.7);
                    self.f_px_941_3((x_6_10715 - 1.0), (y_3_10720 - 1.0), &c_7503, 0.5);
                } else {
                    self.f_rect_940_6(x_6_10715, y_3_10720, 2, 2, [244.0, 248.0, 255.0], 0.9);
                }
            }
            i_5_10697 = i_5_10697 + 1;
        }
        a_6_10693 = self.g_pr_6468.r().d[4].get();;
        i_6_10698 = 0;;
        'l8: while ((i_6_10698 as f64) < (62.0 * a_6_10693)) {
            q_7_10704 = (self.f_hsh_938_1(((i_6_10698 as f64) * 3.9)) + (self.g_t_6465.get() * (0.1 + (0.07 * self.f_hsh_938_0((i_6_10698 * 2))))));;
            n_7_10710 = i64f(m::floor(q_7_10704));;
            q_7_10704 = (q_7_10704 - (n_7_10710 as f64));;
            x_7_10716 = self.f_wrap_950_1(((((self.f_hsh_938_1((((i_6_10698 as f64) * 9.7) + (n_7_10710 as f64))) * 128.0) + (m::sin(((self.g_t_6465.get() * 0.7) + (i_6_10698 as f64))) * 3.0)) + (q_7_10704 * 20.0)) - (self.g_VS_6489.get() * 0.25)), 128);;
            y_4_10721 = i64f(m::round((q_7_10704 * 66.0)));;
            if !self.f_inTram_1062_2(x_7_10716, y_4_10721, &P_7496) {
                self.f_rect_940_1(i64f(m::round(x_7_10716)), y_4_10721, (if ((i_6_10698 % 3) != 0) { 1 } else { 2 }), (if ((i_6_10698 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_6_10698 = i_6_10698 + 1;
        }
        if (self.g_pr_6468.r().d[5].get() > 0.02) {
            self.f_hail_1065(&P_7496);
        }
    }

    fn f_vl_943_4(&self, x_6627: i64, y_6628: i64, h_6629: i64, c_6630: [f64; 3], a_6631: f64) {
        self.f_rect_940_1(x_6627, y_6628, 1, h_6629, c_6630, a_6631);
    }

    fn f_cloudShade_1071(&self, a_7551: f64) {
        let mut q_7552: i64 = 0;
        let mut i_7553: i64 = 0;
        let mut d_7554: f64 = f64::NAN;
        q_7552 = i64f(m::round((150.0 - self.g_S_6464.r().d[14].get())));
        i_7553 = 0;;
        'l1: while (i_7553 < 84) {
            d_7554 = (a_7551 * self.f_sm_947(((i_7553.min((83 - i_7553)) as f64) / 12.0)));;
            self.f_vl_943_4((q_7552 + i_7553), (25 + 1), 38, [40.0, 76.0, 140.0], (0.33 * d_7554));
            self.f_vl_943_4(((q_7552 + i_7553) + 12), 12, (25 - 11), [40.0, 76.0, 140.0], (0.0 * d_7554));
            i_7553 = i_7553 + 1;
        }
    }

    fn f_paint_1089(&self) {
        let mut i_7611: i64 = 0;
        let mut f_7612: f64 = f64::NAN;
        let mut P_7613: R<S27> = <R<S27>>::u();
        let mut Q_7614: R<S27> = <R<S27>>::u();
        let mut R_7615: R<S27> = <R<S27>>::u();
        let mut y1_7616: i64 = 0;
        let mut y2_7617: i64 = 0;
        let mut i_2_10777: [f64; 2] = <[f64; 2]>::u();
        let mut i_3_10778: i64 = 0;
        f_7612 = self.g_w1_6467.r().d[3].get();
        y1_7616 = i64f(m::round((self.g_HGT_6493.get() * 0.1)));
        y2_7617 = i64f(m::round((self.g_HGT_6493.get() * 0.3)));
        self.f_tones_1005(&self.g_B0_6496, 0.8);
        self.f_tones_1005(&self.g_B1_6497, 0.42);
        self.f_tones_1005(&self.g_B2_6498, 0.2);
        self.f_tones_1005(&self.g_B3_6499, 0.0);
        self.f_tramTones_1035();
        self.f_sky_1010();
        self.f_swifts_1070();
        self.f_rainbow_1012();
        self.f_blit_1017(&self.g_S0_6437.get(), i64f(m::round((self.g_VS_6489.get() * 0.0625))), &self.g_B0_6496, 180, 16, (25 - 15));
        self.f_sea_1013();
        self.f_ships_1016();
        if (f_7612 > 0.02) {
            self.f_bank_1019_0((32.0 + ((y1_7616 as f64) * 0.16)), 6, 0.15, 3, (0.85 * f_7612));
        }
        self.f_blit_1017(&self.g_S1_6435.get(), i64f(m::round((self.g_VS_6489.get() * 0.125))), &self.g_B1_6497, 360, 44, y1_7616);
        self.f_funicular_1020();
        self.f_mole_1021();
        if (f_7612 > 0.02) {
            self.f_bank_1019_1((35 + y1_7616), 8, 0.3, 7, (0.85 * f_7612));
        }
        self.f_blitv_1018_0(&self.g_S2_6429.get(), i64f(m::round((self.g_VS_6489.get() * 0.375))), &self.g_B2_6498, 1080, 74, &self.g_T2_6430.get(), (y2_7617 - 18));
        if (f_7612 > 0.02) {
            self.f_bank_1019_0((self.g_BASE_6494.get() - 6.0), 13, 0.5, 11, (0.8 * f_7612));
        }
        P_7613 = self.f_pose_1036_0(82.0, 0, 8);;
        self.f_boats_1023();
        self.f_surge_1072();
        self.f_blitv_1018_1(&self.g_S3_6402.get(), self.g_CX3_6490.get(), &self.g_B3_6499, 2880, 118, &self.g_GI_6387.get(), (-76.0 - self.g_CY3_6491.get()));
        self.f_smoke_1027();
        self.f_street_1028();
        self.f_spouts_1069();
        i_7611 = 0;;
        'l1: while (i_7611 < self.g_TRE_6405.len()) {
            if (self.g_TRE_6405.at(i_7611)._1_.get() == Sym(114)) {
                self.f_palm_1026(&self.g_TRE_6405.get(i_7611));
            } else {
                self.f_crown_1025(&self.g_TRE_6405.get(i_7611), f64::NAN);
            }
            i_7611 = i_7611 + 1;
        }
        self.f_poles_1033(0);
        self.f_poles_1033(1);
        self.f_wires_1032();
        if (self.g_S_6464.r().d[34].get() < 100000000.0) {
            Q_7614 = self.f_pose_1036_0(self.g_S_6464.r().d[34].get(), (-6), 11);;
            self.f_tramShadow_1058(&Q_7614, 25, -6.0);
            self.f_tram_1037(&self.g_TB_6453.get(), &Q_7614, &Q_7614, 11, self.g_S_6464.r().d[36].get());
            if (self.g_S_6464.r().d[15].get() > 0.02) {
                self.f_lay_1044(&Q_7614, -25.0, 25.0, -27.0, (2.6 * self.g_S_6464.r().d[15].get()), 7, &self.f_snowC_1042(0), &self.f_snowC_1042(1));
            }
            self.f_bow_1090(&Q_7614);
            if (self.g_S_6464.r().d[5].get() > 0.05) {
                i_2_10777 = self.f_at_1040_0(&Q_7614, 28, (-9.5));;
                self.f_glow_945_2(i_2_10777[0], i_2_10777[1], 8, &Arr::of(vec![255.0, 224.0, 160.0]), (0.6 * self.g_S_6464.r().d[5].get()));
            }
        }
        self.f_tramShadow_1058(&P_7613, 25, f64::NAN);
        self.f_beam_1059(&P_7613);
        R_7615 = self.f_sway_1041(&P_7613);;
        if (self.g_S_6464.r().d[19].get() > 0.01) {
            self.f_blade_1054(&P_7613);
        }
        self.f_tram_1037(&self.g_TA_6452.get(), &P_7613, &R_7615, 8, self.g_S_6464.r().d[28].get());
        self.f_dress_1045(&R_7615);
        self.f_trolley_1057(&R_7615);
        if (self.g_NLIT_6482.get() > 0.3) {
            self.f_spill_1091(&P_7613);
        }
        self.f_mirror_1060();
        if (self.g_S_6464.r().d[19].get() > 0.01) {
            self.f_berm_1055(&P_7613);
        }
        self.f_spray_1061(&P_7613);
        self.f_fallen_1067(&P_7613);
        i_3_10778 = 0;;
        'l2: while (i_3_10778 < self.g_FRT_6407.len()) {
            self.f_crown_1025(&self.g_FRT_6407.get(i_3_10778), 1.0);
            i_3_10778 = i_3_10778 + 1;
        }
        if (self.g_w1_6467.r().d[8].get() > 0.05) {
            self.f_petals_1066(self.g_w1_6467.r().d[8].get(), &P_7613, f64::NAN);
        }
        self.f_falling_1063(&P_7613);
        if ((self.g_w1_6467.r().d[7].get() * self.g_D_6461.get()) > 0.05) {
            self.f_cloudShade_1071((self.g_w1_6467.r().d[7].get() * self.g_D_6461.get()));
        }
    }

    fn f_anon_1073(&self, c_7561: &R<S6>, o_7562: &R<S0>) {
        let mut pg_7563: Sym = Sym(0);
        let mut first_7564: bool = false;
        let mut hr_7565: f64 = f64::NAN;
        pg_7563 = { let t0 = o_7562.page_.get(); if t0.some() { t0 } else { (if (o_7562.wx_.get() == Sym(130)) { (if (o_7562.wind_.get() > 20.0) { Sym(131) } else { Sym(130) }) } else { o_7562.wx_.get() }) } };
        if !self.g_SC_6380.dg(pg_7563).some() {
            pg_7563 = Sym(130);;
        }
        self.g_t_6465.set(c_7561.t_.get());;
        self.g_dt_6466.set(m::min(0.1, { let t1 = c_7561.dt_.get(); if tr(t1) { t1 } else { 0.0 } }));;
        first_7564 = !(c_7561.st_.r().ctram_.get()).some();
        hr_7565 = { let t2 = self.g_HOUR_6379.dg(o_7562.tod_.get()); if tr(t2) { t2 } else { 0.0 } };
        if !self.g_G_6386.get().some() {
            self.f_build_952();
        }
        if first_7564 {
            { let t3 = c_7561.st_.get(); let t4 = self.f_fresh_1074(pg_7563, hr_7565); t3.ctram_.set(t4); };
        }
        self.g_S_6464.set(c_7561.st_.r().ctram_.get());;
        self.f_weather_1076(pg_7563, hr_7565, first_7564);
        self.f_drive_1087(pg_7563, hr_7565, first_7564);
        self.f_traffic_1088(pg_7563, hr_7565);
        self.f_paint_1089();
    }

    fn f___frame_1093(&self, op_7631: f64, t_7632: f64, dt_7633: f64, tod_7634: Sym, wx_7635: Sym, wind_7636: f64, page_7637: Sym, haze_7638: f64, lights_7639: bool, k_7640: f64, tt_7641: f64, p_7642: f64) {
        let mut o_7643: R<S0> = <R<S0>>::u();
        if (op_7631 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), ctram_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7643 = R::new(S0 { tod_: Cell::new(tod_7634), wx_: Cell::new(wx_7635), wind_: Cell::new(wind_7636), haze_: Cell::new(haze_7638), lights_: Cell::new(lights_7639), future_: Cell::new(wx_7635), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7637) });
        self.g___c_308.t_.set(t_7632);;
        self.g___c_308.dt_.set(dt_7633);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1073(&self.g___c_308, &o_7643);
        self.f_noClip_19();
    }

    fn f_anon_1077(&self, e_7585: &R<S18>) -> f64 {
        return e_7585.w_.get();
    }

    fn f_anon_1078(&self, e_7586: &R<S18>) -> f64 {
        return e_7586.z_.get();
    }

    fn f_anon_1079(&self, e_7587: &R<S18>) -> f64 {
        return e_7587.u_.get();
    }

    fn f_anon_1080(&self, e_7588: &R<S18>) -> f64 {
        return e_7588.m_.get();
    }

    fn call0(&self, f_: u16, a0_: &R<S18>) -> f64 {
        match f_ {
            1077 => self.f_anon_1077(a0_),
            1078 => self.f_anon_1078(a0_),
            1079 => self.f_anon_1079(a0_),
            1080 => self.f_anon_1080(a0_),
            _ => undef_fn(f_),
        }
    }
}
