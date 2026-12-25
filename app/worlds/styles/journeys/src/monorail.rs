// Converted from the JS world "monorail" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("monorail.bin");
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
    jmono4_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), jmono4_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// tw V T v left hk sg sx hl cl rb sh rw rt fq fs fn cs cv slu fd wet ha fa jt sl sl2 sp il mi bl bt o2 on ot mv
    d: [Cell<f64>; 36],
    x: Extra<f64>,
    w_: JC<R<S17>>,
    pr_: JC<R<S18>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<Ta<f64>>,
    dk_: JC<Ta<f64>>,
    PB_: JC<Arr<Ta<f64>>>,
    sfr_: JC<R<S21>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), dk_: Ld::ld(r), PB_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S5: [Sym; 36] = [Sym(183), Sym(88), Sym(86), Sym(120), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(137), Sym(139), Sym(141), Sym(143), Sym(144), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 183 => Some(0), 88 => Some(1), 86 => Some(2), 120 => Some(3), 184 => Some(4), 185 => Some(5), 186 => Some(6), 187 => Some(7), 188 => Some(8), 189 => Some(9), 190 => Some(10), 191 => Some(11), 192 => Some(12), 193 => Some(13), 194 => Some(14), 195 => Some(15), 196 => Some(16), 197 => Some(17), 137 => Some(18), 139 => Some(19), 141 => Some(20), 143 => Some(21), 144 => Some(22), 146 => Some(23), 147 => Some(24), 148 => Some(25), 149 => Some(26), 150 => Some(27), 198 => Some(28), 199 => Some(29), 200 => Some(30), 201 => Some(31), 202 => Some(32), 203 => Some(33), 204 => Some(34), 205 => Some(35), _ => None } }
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S20>>; 12],
    x: Extra<R<S20>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S8: [Sym; 12] = [Sym(130), Sym(136), Sym(131), Sym(133), Sym(157), Sym(134), Sym(135), Sym(145), Sym(140), Sym(138), Sym(132), Sym(142)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 136 => Some(1), 131 => Some(2), 133 => Some(3), 157 => Some(4), 134 => Some(5), 135 => Some(6), 145 => Some(7), 140 => Some(8), 138 => Some(9), 132 => Some(10), 142 => Some(11), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> R<S20> { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S20>) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S9: [Sym; 3] = [Sym(206), Sym(207), Sym(208)];
#[inline] fn K_S9_(k: Sym) -> Option<usize> { match k.0 { 206 => Some(0), 207 => Some(1), 208 => Some(2), _ => None } }
impl S9 {
    fn dg(&self, k: Sym) -> f64 { match K_S9_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S9_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S10 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S11 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S12 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S13 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S14 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S15 {
    o_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { o_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S16 {
    o_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { o_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S17 {
    /// storm lightning fog clear partly windy hail cloudy sleet rain downpour snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(142), Sym(132), Sym(157), Sym(130), Sym(136), Sym(131), Sym(145), Sym(133), Sym(140), Sym(134), Sym(135), Sym(138)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 132 => Some(1), 157 => Some(2), 130 => Some(3), 136 => Some(4), 131 => Some(5), 145 => Some(6), 133 => Some(7), 140 => Some(8), 134 => Some(9), 135 => Some(10), 138 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    /// rain storm downpour sleet snow hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 6] = [Sym(134), Sym(142), Sym(135), Sym(140), Sym(138), Sym(145)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 142 => Some(1), 135 => Some(2), 140 => Some(3), 138 => Some(4), 145 => Some(5), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 12] = [Sym(130), Sym(136), Sym(131), Sym(133), Sym(157), Sym(134), Sym(135), Sym(145), Sym(140), Sym(138), Sym(132), Sym(142)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 136 => Some(1), 131 => Some(2), 133 => Some(3), 157 => Some(4), 134 => Some(5), 135 => Some(6), 145 => Some(7), 140 => Some(8), 138 => Some(9), 132 => Some(10), 142 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { s_: Ld::ld(r), q_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S21 {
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S22 {
    /// partly partly2 windy windy2 hail
    d: [JC<R<S23>>; 5],
    x: Extra<R<S23>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 5] = [Sym(136), Sym(181), Sym(131), Sym(182), Sym(145)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 181 => Some(1), 131 => Some(2), 182 => Some(3), 145 => Some(4), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> R<S23> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S23>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r) } } }
pub struct S24 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 5] = [Sym(134), Sym(135), Sym(142), Sym(140), Sym(145)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 135 => Some(1), 142 => Some(2), 140 => Some(3), 145 => Some(4), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 7] = [Sym(133), Sym(134), Sym(135), Sym(145), Sym(140), Sym(138), Sym(142)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 134 => Some(1), 135 => Some(2), 145 => Some(3), 140 => Some(4), 138 => Some(5), 142 => Some(6), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    g___c_308: R<S6>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_HOUR_6384: R<S9>,
    g_SC_6385: R<S8>,
    g_PN_6386: Arr<Sym>,
    g_OPEN_6387: R<S19>,
    g_D_6388: Cell<f64>,
    g_U_6389: Cell<f64>,
    g_N_6390: Cell<f64>,
    g_S_6391: JC<R<S5>>,
    g_t_6392: Cell<f64>,
    g_dt_6393: Cell<f64>,
    g_w1_6394: JC<R<S17>>,
    g_pr_6395: JC<R<S18>>,
    g_SK_6396: JC<Arr<Arr<f64>>>,
    g_AMB_6397: JC<Arr<f64>>,
    g_DAMB_6398: JC<Arr<f64>>,
    g_WQ_6399: JC<Arr<f64>>,
    g_LMP_6400: Cell<f64>,
    g_HZ_6401: Cell<f64>,
    g_HZC_6402: JC<Arr<f64>>,
    g_SUN_6403: Cell<f64>,
    g_MOON_6404: Cell<f64>,
    g_WD_6405: Cell<f64>,
    g_LC_6406: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6407: JC<NMap<Arr<f64>>>,
    g_RIM_6408: JC<Arr<f64>>,
    g_RIA_6409: Cell<f64>,
    g_NLIT_6410: Cell<f64>,
    g_NEON_6411: Cell<f64>,
    g_cv_6412: Cell<f64>,
    g_slu_6413: Cell<f64>,
    g_fld_6414: Cell<f64>,
    g_wet_6415: Cell<f64>,
    g_chop_6416: Cell<f64>,
    g_fl_6417: Cell<f64>,
    g_VS_6419: Cell<f64>,
    g_HW_6420: Ta<f64>,
    g_L0_6428: JC<R<S10>>,
    g_L1_6429: JC<R<S11>>,
    g_L2_6430: JC<R<S11>>,
    g_L3_6431: JC<R<S12>>,
    g_L4_6432: JC<R<S13>>,
    g_LS_6433: JC<R<S14>>,
    g_LH_6434: JC<R<S14>>,
    g_TRE_6435: JC<Arr<[f64; 5]>>,
    g_FAL_6436: JC<Arr<[f64; 4]>>,
    g_VIN_6437: JC<Arr<[f64; 5]>>,
    g_MIL_6438: JC<Arr<[f64; 5]>>,
    g_ROD_6439: JC<Arr<[f64; 3]>>,
    g_REFL_6440: JC<Ta<u8>>,
    g_REFN_6441: JC<Ta<u8>>,
    g_REF1_6442: JC<Ta<u8>>,
    g_LAWN_6461: Arr<[f64; 3]>,
    g_STA_6463: R<S15>,
    g_HALL_6464: R<S16>,
    g_BASE_6466: Arr<Arr<f64>>,
    g_SNOWY_6467: Arr<f64>,
    g_LIT_6469: Arr<Arr<f64>>,
    g_NEO_6470: Arr<Arr<f64>>,
    g_CLOUD_6475: R<S22>,
    g_EDGEP_6476: R<S28>,
    g_CN_6482: Arr<Sym>,
    g_AH_6486: Arr<f64>,
    g_BOAT_6491: Arr<[f64; 4]>,
    g_JET_6493: Arr<[f64; 2]>,
    g_LINE2_6502: Arr<[f64; 2]>,
    g_NOS_6515: Arr<f64>,
    g_PIL_6521: Arr<f64>,
    g_QUA_6527: Arr<[f64; 2]>,
    g_WETS_6534: R<S24>,
}
impl Core for W {
    const ID: &'static str = "monorail";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_HOUR_6384: Ld::ld(r), g_SC_6385: Ld::ld(r), g_PN_6386: Ld::ld(r), g_OPEN_6387: Ld::ld(r), g_D_6388: Ld::ld(r), g_U_6389: Ld::ld(r), g_N_6390: Ld::ld(r), g_S_6391: Ld::ld(r), g_t_6392: Ld::ld(r), g_dt_6393: Ld::ld(r), g_w1_6394: Ld::ld(r), g_pr_6395: Ld::ld(r), g_SK_6396: Ld::ld(r), g_AMB_6397: Ld::ld(r), g_DAMB_6398: Ld::ld(r), g_WQ_6399: Ld::ld(r), g_LMP_6400: Ld::ld(r), g_HZ_6401: Ld::ld(r), g_HZC_6402: Ld::ld(r), g_SUN_6403: Ld::ld(r), g_MOON_6404: Ld::ld(r), g_WD_6405: Ld::ld(r), g_LC_6406: Ld::ld(r), g_RC_6407: Ld::ld(r), g_RIM_6408: Ld::ld(r), g_RIA_6409: Ld::ld(r), g_NLIT_6410: Ld::ld(r), g_NEON_6411: Ld::ld(r), g_cv_6412: Ld::ld(r), g_slu_6413: Ld::ld(r), g_fld_6414: Ld::ld(r), g_wet_6415: Ld::ld(r), g_chop_6416: Ld::ld(r), g_fl_6417: Ld::ld(r), g_VS_6419: Ld::ld(r), g_HW_6420: Ld::ld(r), g_L0_6428: Ld::ld(r), g_L1_6429: Ld::ld(r), g_L2_6430: Ld::ld(r), g_L3_6431: Ld::ld(r), g_L4_6432: Ld::ld(r), g_LS_6433: Ld::ld(r), g_LH_6434: Ld::ld(r), g_TRE_6435: Ld::ld(r), g_FAL_6436: Ld::ld(r), g_VIN_6437: Ld::ld(r), g_MIL_6438: Ld::ld(r), g_ROD_6439: Ld::ld(r), g_REFL_6440: Ld::ld(r), g_REFN_6441: Ld::ld(r), g_REF1_6442: Ld::ld(r), g_LAWN_6461: Ld::ld(r), g_STA_6463: Ld::ld(r), g_HALL_6464: Ld::ld(r), g_BASE_6466: Ld::ld(r), g_SNOWY_6467: Ld::ld(r), g_LIT_6469: Ld::ld(r), g_NEO_6470: Ld::ld(r), g_CLOUD_6475: Ld::ld(r), g_EDGEP_6476: Ld::ld(r), g_CN_6482: Ld::ld(r), g_AH_6486: Ld::ld(r), g_BOAT_6491: Ld::ld(r), g_JET_6493: Ld::ld(r), g_LINE2_6502: Ld::ld(r), g_NOS_6515: Ld::ld(r), g_PIL_6521: Ld::ld(r), g_QUA_6527: Ld::ld(r), g_WETS_6534: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1058(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8655: i64 = 0;
        let mut k_3_8656: i64 = 0;
        let mut k_4_8657: i64 = 0;
        let mut i_2_8658: i64 = 0;
        let mut i_3_8659: i64 = 0;
        let mut i_4_8660: i64 = 0;
        let mut p_2_8665: i64 = 0;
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
        i_2_8658 = 0;;
        'l2: while (i_2_8658 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8658 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8658 = i_2_8658 + 1;
        }
        i_3_8659 = 0;;
        'l3: while (i_3_8659 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8659 = i_3_8659 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8660 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8660 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8660 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8660; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8660, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8660, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8655 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8660; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8655) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8656 = (H_3761.geti(i_4_8660) - p_3765);;
                    k_4_8657 = (if (k_3_8656 < (-1)) { 0 } else { (if (k_3_8656 < 0) { 1 } else { (if (k_3_8656 == 0) { 2 } else { (if (k_3_8656 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8665 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8660; let t6 = self.f_sym_594((4096 + (((p_2_8665 * 5) + k_4_8657) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_strip_960_0(&self, w_6674: i64, y0_6675: i64, y1_6676: i64) -> R<S10> {
        return R::new(S10 { w_: Cell::new((w_6674 as f64)), y0_: Cell::new((y0_6675 as f64)), h_: Cell::new(((y1_6676 - y0_6675) as f64)), m_: JC::new(Ta::<u8>::new(((w_6674 * (y1_6676 - y0_6675)) as f64))) });
    }

    fn f_hsh_938_0(&self, n_6547: i64) -> f64 {
        let mut n_2_10001: f64 = f64::NAN;
        n_2_10001 = (m::sin((((n_6547 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10001 - (i64f(m::floor(n_2_10001)) as f64));
    }

    fn f_lerp_937_0(&self, a_6544: f64, b_6545: f64, t_6546: f64) -> f64 {
        return (a_6544 + ((b_6545 - a_6544) * t_6546));
    }

    fn f_n1_949_0(&self, x_6636: f64, s_6637: i64) -> f64 {
        let mut i_6638: i64 = 0;
        let mut f_6639: f64 = f64::NAN;
        let mut f_2_10031: f64 = f64::NAN;
        i_6638 = i64f(m::floor(x_6636));
        f_6639 = (x_6636 - (i_6638 as f64));
        f_2_10031 = ((f_6639 * f_6639) * (3.0 - (2.0 * f_6639)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((i_6638 + (s_6637 * 131))), self.f_hsh_938_0(((i_6638 + 1) + (s_6637 * 131))), f_2_10031);
    }

    fn f_wrap_950_0(&self, v_6640: i64, n_6641: f64) -> f64 {
        return ((((v_6640 as f64) % n_6641) + n_6641) % n_6641);
    }

    fn f_put_961_0(&self, s_6677: &R<S10>, x_6678: i64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_hsh_938_1(&self, n_6547: f64) -> f64 {
        let mut n_2_10001: f64 = f64::NAN;
        n_2_10001 = (m::sin(((n_6547 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10001 - (i64f(m::floor(n_2_10001)) as f64));
    }

    fn f_winv_965_0(&self, a_6698: i64, b_6699: i64) -> i64 {
        return (20 + i64f(m::floor((self.f_hsh_938_1((((a_6698 as f64) * 1.3) + ((b_6699 as f64) * 2.9))) * 3.99))));
    }

    fn f_box_963_0(&self, s_6684: &R<S10>, x_6685: i64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_0(&s_6684, (x_6685 + i_6691), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_strip_960_1(&self, w_6674: i64, y0_6675: i64, y1_6676: i64) -> R<S11> {
        return R::new(S11 { w_: Cell::new((w_6674 as f64)), y0_: Cell::new((y0_6675 as f64)), h_: Cell::new(((y1_6676 - y0_6675) as f64)), m_: JC::new(Ta::<u8>::new(((w_6674 * (y1_6676 - y0_6675)) as f64))) });
    }

    fn f_put_961_1(&self, s_6677: &R<S11>, x_6678: i64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_put_961_2(&self, s_6677: &R<S11>, x_6678: f64, y_6679: f64, v_6680: f64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((i64f(m::floor(y_6679)) as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setf(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_put_961_3(&self, s_6677: &R<S11>, x_6678: f64, y_6679: f64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((i64f(m::floor(y_6679)) as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_wrap_950_1(&self, v_6640: f64, n_6641: f64) -> f64 {
        return (((v_6640 % n_6641) + n_6641) % n_6641);
    }

    fn f_got_962_0(&self, s_6681: &R<S11>, x_6682: f64, y_6683: f64) -> i64 {
        let mut y_6683 = y_6683;
        y_6683 = (y_6683 - s_6681.y0_.get());;
        return (if ((y_6683 < 0.0) || (y_6683 >= s_6681.h_.get())) { 0 } else { s_6681.m_.r().getif(((y_6683 * s_6681.w_.get()) + self.f_wrap_950_1(x_6682, s_6681.w_.get()))) });
    }

    fn f_edge_969_0(&self, s_6737: &R<S11>, x_6738: f64, w_6739: f64, top_6740: f64, foot_6741: i64) {
        let mut y_6742: f64 = f64::NAN;
        y_6742 = (top_6740 + 1.0);
        'l1: while (y_6742 < (foot_6741 as f64)) {
            if (self.f_got_962_0(&s_6737, x_6738, y_6742) != 11) {
                self.f_put_961_3(&s_6737, x_6738, y_6742, 41);
            }
            if (self.f_got_962_0(&s_6737, ((x_6738 + w_6739) - 1.0), y_6742) != 11) {
                self.f_put_961_3(&s_6737, ((x_6738 + w_6739) - 1.0), y_6742, 42);
            }
            y_6742 = y_6742 + 1.0;
        }
    }

    fn f_garden_967(&self, s_6711: &R<S11>, x_6712: f64, w_6713: f64, top_6714: f64, foot_6715: i64, wall_6716: i64, st_6717: i64, sd_6718: i64) {
        let mut y_6719: f64 = f64::NAN;
        let mut i_6720: i64 = 0;
        let mut k_6721: i64 = 0;
        let mut a_6722: i64 = 0;
        let mut b_6723: f64 = f64::NAN;
        let mut g_6724: [f64; 3] = <[f64; 3]>::u();
        let mut k_2_10046: f64 = f64::NAN;
        let mut y_2_10047: f64 = f64::NAN;
        let mut a_3_10049: f64 = f64::NAN;
        let mut i_3_10052: i64 = 0;
        k_6721 = 0;
        g_6724 = (Arr::<[f64; 3]>::of(vec![[6.0, 7.0, 8.0], [9.0, 10.0, 8.0], [7.0, 8.0, 8.0]])).get((sd_6718 % 3));
        y_6719 = top_6714;;
        'l1: while (y_6719 < (foot_6715 as f64)) {
            k_2_10046 = ((y_6719 - top_6714) % (st_6717 as f64));;
            a_6722 = 0;;
            b_6723 = w_6713;;
            if (k_2_10046 == 0.0) {
                a_6722 = (-1);;
                b_6723 = (w_6713 + 1.0);;
            }
            i_6720 = a_6722;;
            'l2: while ((i_6720 as f64) < b_6723) {
                self.f_put_961_2(&s_6711, (x_6712 + (i_6720 as f64)), y_6719, (if (k_2_10046 == 0.0) { 11.0 } else { (if (k_2_10046 == 1.0) { 12.0 } else { (if (i_6720 < 2) { ((wall_6716 + 1) as f64) } else { (if ((i_6720 as f64) > (w_6713 - 3.0)) { (wall_6716 as f64) } else { (if (((i_6720 - 2) % 5) == 4) { (wall_6716 as f64) } else { (if (self.f_hsh_938_1(((((i64f(m::floor((((i_6720 - 2) as f64) / 5.0))) as f64) * 3.1) + ((i64f(m::floor(((y_6719 - top_6714) / (st_6717 as f64)))) as f64) * 1.7)) + (sd_6718 as f64))) > 0.3) { (self.f_winv_965_0((i64f(m::floor((((i_6720 - 2) as f64) / 15.0))) + sd_6718), i64f(m::floor(((y_6719 - top_6714) / (st_6717 as f64))))) as f64) } else { vg(&g_6724, 2.min(i64f(m::floor(((1.0 - ((i_6720 as f64) / w_6713)) * 3.0))))) }) }) }) }) }) }));
                i_6720 = i_6720 + 1;
            }
            y_6719 = y_6719 + 1.0;
        }
        y_2_10047 = top_6714;;
        'l3: while (y_2_10047 < (foot_6715 as f64)) {
            i_3_10052 = (-1);;
            'l4: while ((i_3_10052 as f64) <= w_6713) {
                a_3_10049 = self.f_n1_949_0((((i_3_10052 as f64) + (y_2_10047 * 3.3)) / 2.3), sd_6718);;
                if (a_3_10049 > 0.36) {
                    self.f_put_961_3(&s_6711, (x_6712 + (i_3_10052 as f64)), (y_2_10047 - 1.0), (if (a_3_10049 > 0.72) { 13 } else { 14 }));
                    if (a_3_10049 > 0.66) {
                        self.f_put_961_3(&s_6711, (x_6712 + (i_3_10052 as f64)), (y_2_10047 - 2.0), (if (self.f_hsh_938_1((((i_3_10052 as f64) + y_2_10047) + (sd_6718 as f64))) > 0.82) { 16 } else { 13 }));
                    }
                }
                if (((i_3_10052 > 1) && ((i_3_10052 as f64) < (w_6713 - 3.0))) && (self.f_hsh_938_1(((((i_3_10052 as f64) * 2.3) + (y_2_10047 * 1.1)) + (sd_6718 as f64))) > 0.58)) {
                    let _ = self.g_VIN_6437.get().push([((if (s_6711.clone().same(&self.g_L2_6430.get())) { 2 } else { 1 }) as f64), (x_6712 + (i_3_10052 as f64)), (y_2_10047 + 1.0), ((1 + i64f(m::floor((self.f_hsh_938_1(((((i_3_10052 as f64) * 5.7) + y_2_10047) + (sd_6718 as f64))) * ((st_6717 - 2) as f64))))) as f64), ((if ((i32i(i_3_10052) & i32i(1)) != 0) { 0 } else { 1 }) as f64)]);
                }
                i_3_10052 = i_3_10052 + 1;
            }
            y_2_10047 = (y_2_10047 + (st_6717 as f64));;
        }
        self.f_edge_969_0(&s_6711, x_6712, w_6713, top_6714, foot_6715);
    }

    fn f_hrow_964_0(&self, s_6692: &R<S11>, x_6693: f64, y_6694: f64, w_6695: f64, v_6696: i64) {
        let mut i_6697: i64 = 0;
        i_6697 = 0;
        'l1: while ((i_6697 as f64) < w_6695) {
            self.f_put_961_3(&s_6692, (x_6693 + (i_6697 as f64)), y_6694, v_6696);
            i_6697 = i_6697 + 1;
        }
    }

    fn f_glassy_968(&self, s_6725: &R<S11>, x_6726: f64, w_6727: f64, top_6728: f64, foot_6729: i64, kind_6730: i64, st_6731: i64, sd_6732: i64) {
        let mut y_6733: f64 = f64::NAN;
        let mut i_6734: i64 = 0;
        let mut u_6735: f64 = f64::NAN;
        let mut v_6736: i64 = 0;
        y_6733 = top_6728;;
        'l1: while (y_6733 < (foot_6729 as f64)) {
            i_6734 = 0;;
            'l2: while ((i_6734 as f64) < w_6727) {
                u_6735 = (((i_6734 as f64) / w_6727) + (0.12 * (i64f(m::floor(((y_6733 - top_6728) / 13.0))) as f64)));;
                v_6736 = (if (kind_6730 != 0) { (if (u_6735 > 0.7) { 9 } else { (if (u_6735 > 0.34) { 10 } else { 8 }) }) } else { (if (u_6735 > 0.68) { 6 } else { (if (u_6735 > 0.3) { 7 } else { 8 }) }) });;
                if (((y_6733 - top_6728) % (st_6731 as f64)) == 0.0) {
                    v_6736 = (if (kind_6730 != 0) { 10 } else { 7 });;
                } else {
                    if (((i_6734 % 3) != 2) && (self.f_hsh_938_1(((((i64f(m::floor(((i_6734 as f64) / 3.0))) as f64) * 3.7) + ((i64f(m::floor(((y_6733 - top_6728) / (st_6731 as f64)))) as f64) * 1.9)) + (sd_6732 as f64))) > 0.45)) {
                        v_6736 = self.f_winv_965_0((i64f(m::floor(((i_6734 as f64) / 3.0))) + sd_6732), i64f(m::floor(((y_6733 - top_6728) / (st_6731 as f64)))));;
                    }
                }
                self.f_put_961_3(&s_6725, (x_6726 + (i_6734 as f64)), y_6733, v_6736);
                i_6734 = i_6734 + 1;
            }
            y_6733 = y_6733 + 1.0;
        }
        self.f_hrow_964_0(&s_6725, (x_6726 - 1.0), top_6728, (w_6727 + 2.0), 11);
        self.f_edge_969_0(&s_6725, x_6726, w_6727, top_6728, foot_6729);
    }

    fn f_box_963_1(&self, s_6684: &R<S11>, x_6685: f64, y_6686: f64, w_6687: f64, h_6688: f64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while ((j_6690 as f64) < h_6688) {
            i_6691 = 0;
            'l2: while ((i_6691 as f64) < w_6687) {
                self.f_put_961_3(&s_6684, (x_6685 + (i_6691 as f64)), (y_6686 + (j_6690 as f64)), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_winv_965_1(&self, a_6698: i64, b_6699: f64) -> i64 {
        return (20 + i64f(m::floor((self.f_hsh_938_1((((a_6698 as f64) * 1.3) + (b_6699 * 2.9))) * 3.99))));
    }

    fn f_leafy_966_0(&self, s_6700: &R<S11>, x_6701: f64, y_6702: f64, w_6703: f64, h_6704: i64, sd_6705: i64, bl_6706: i64) {
        let mut i_6707: i64 = 0;
        let mut j_6708: i64 = 0;
        let mut q_6709: f64 = f64::NAN;
        let mut e_6710: i64 = 0;
        i_6707 = 0;;
        'l1: while ((i_6707 as f64) < w_6703) {
            q_6709 = (1.0 - m::sq((((((i_6707 as f64) + 0.5) / w_6703) * 2.0) - 1.0)));;
            e_6710 = i64f(m::round((((h_6704 as f64) * m::pow(q_6709, 0.4)) * (0.45 + (0.8 * self.f_n1_949_0(((i_6707 as f64) / 1.9), sd_6705))))));;
            j_6708 = 0;;
            'l2: while (j_6708 < e_6710) {
                self.f_put_961_3(&s_6700, (x_6701 + (i_6707 as f64)), (y_6702 - (j_6708 as f64)), (if (((bl_6706 != 0) && (self.f_hsh_938_1(((((i_6707 as f64) * 3.7) + ((j_6708 as f64) * 9.1)) + (sd_6705 as f64))) > 0.62)) && (j_6708 > 0)) { bl_6706 } else { (if (j_6708 >= (e_6710 - 1)) { 13 } else { (if ((j_6708 as f64) > ((e_6710 as f64) * 0.45)) { 14 } else { 15 }) }) }));
                j_6708 = j_6708 + 1;
            }
            i_6707 = i_6707 + 1;
        }
    }

    fn f_neonv_971(&self, s_6754: &R<S11>, x_6755: f64, y0_6756: f64, y1_6757: i64, v_6758: i64) {
        let mut y_6759: f64 = f64::NAN;
        y_6759 = y0_6756;
        'l1: while (y_6759 < (y1_6757 as f64)) {
            self.f_put_961_3(&s_6754, x_6755, y_6759, v_6758);
            if (s_6754.clone().same(&self.g_L2_6430.get())) {
                self.f_put_961_3(&s_6754, (x_6755 + 1.0), y_6759, v_6758);
            }
            y_6759 = y_6759 + 1.0;
        }
    }

    fn f_leafy_966_1(&self, s_6700: &R<S11>, x_6701: i64, y_6702: i64, w_6703: i64, h_6704: i64, sd_6705: i64, bl_6706: i64) {
        let mut i_6707: i64 = 0;
        let mut j_6708: i64 = 0;
        let mut q_6709: f64 = f64::NAN;
        let mut e_6710: i64 = 0;
        i_6707 = 0;;
        'l1: while (i_6707 < w_6703) {
            q_6709 = (1.0 - m::sq((((((i_6707 as f64) + 0.5) / (w_6703 as f64)) * 2.0) - 1.0)));;
            e_6710 = i64f(m::round((((h_6704 as f64) * m::pow(q_6709, 0.4)) * (0.45 + (0.8 * self.f_n1_949_0(((i_6707 as f64) / 1.9), sd_6705))))));;
            j_6708 = 0;;
            'l2: while (j_6708 < e_6710) {
                self.f_put_961_1(&s_6700, (x_6701 + i_6707), (y_6702 - j_6708), (if (((bl_6706 != 0) && (self.f_hsh_938_1(((((i_6707 as f64) * 3.7) + ((j_6708 as f64) * 9.1)) + (sd_6705 as f64))) > 0.62)) && (j_6708 > 0)) { bl_6706 } else { (if (j_6708 >= (e_6710 - 1)) { 13 } else { (if ((j_6708 as f64) > ((e_6710 as f64) * 0.45)) { 14 } else { 15 }) }) }));
                j_6708 = j_6708 + 1;
            }
            i_6707 = i_6707 + 1;
        }
    }

    fn f_put_961_4(&self, s_6677: &R<S11>, x_6678: f64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_box_963_2(&self, s_6684: &R<S11>, x_6685: i64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_1(&s_6684, (x_6685 + i_6691), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_wavy_970(&self, s_6743: &R<S11>, x_6744: i64, w_6745: i64, top_6746: i64, foot_6747: i64, sd_6748: i64) {
        let mut y_6749: i64 = 0;
        let mut i_6750: i64 = 0;
        let mut a_6751: i64 = 0;
        let mut b_6752: i64 = 0;
        let mut k_6753: i64 = 0;
        y_6749 = top_6746;;
        'l1: while (y_6749 < foot_6747) {
            a_6751 = i64f(m::round((2.2 * m::sin((((y_6749 as f64) / 5.2) + (sd_6748 as f64))))));;
            b_6752 = i64f(m::round((2.2 * m::sin((((y_6749 as f64) / 6.3) + ((sd_6748 * 2) as f64))))));;
            k_6753 = ((y_6749 - top_6746) % 3);;
            i_6750 = a_6751;;
            'l2: while (i_6750 < (w_6745 + b_6752)) {
                self.f_put_961_1(&s_6743, (x_6744 + i_6750), y_6749, (if (k_6753 == 0) { (if ((i_6750 as f64) < ((w_6745 as f64) * 0.3)) { 2 } else { 1 }) } else { (if ((i_6750 as f64) < ((w_6745 as f64) * 0.3)) { 8 } else { self.f_winv_965_0((i64f(m::floor(((i_6750 as f64) / 4.0))) + sd_6748), i64f(m::floor(((y_6749 as f64) / 3.0)))) }) }));
                i_6750 = i_6750 + 1;
            }
            self.f_put_961_1(&s_6743, (x_6744 + a_6751), y_6749, 41);
            self.f_put_961_1(&s_6743, (((x_6744 + w_6745) + b_6752) - 1), y_6749, 42);
            y_6749 = y_6749 + 1;
        }
        self.f_leafy_966_1(&s_6743, (x_6744 + 1), (top_6746 - 1), (w_6745 - 2), 4, (sd_6748 + 5), 0);
    }

    fn f_dome_984(&self, s_6800: &R<S11>, cx_6801: i64, y0_6802: i64, r_6803: i64, h_6804: i64) {
        let mut x_6805: i64 = 0;
        let mut y_6806: i64 = 0;
        let mut q_6807: f64 = f64::NAN;
        let mut u_6808: f64 = f64::NAN;
        let mut i_6809: i64 = 0;
        let mut j_6810: i64 = 0;
        let mut e_6811: i64 = 0;
        let mut x_2_10122: i64 = 0;
        let mut y_3_10126: i64 = 0;
        x_6805 = (-r_6803);;
        'l1: while (x_6805 <= r_6803) {
            q_6807 = m::sqrt((1.0 - (((x_6805 * x_6805) as f64) / (((r_6803 as f64) + 0.5) * ((r_6803 as f64) + 0.5)))));;
            e_6811 = i64f(m::round(((h_6804 as f64) * m::pow(q_6807, 0.8))));;
            y_6806 = 0;;
            'l2: while (y_6806 < e_6811) {
                u_6808 = ((x_6805.abs() as f64) / m::max(0.4, (m::sqrt((1.0 - m::sq(((y_6806 as f64) / ((h_6804 as f64) + 0.5))))) * (r_6803 as f64))));;
                self.f_put_961_1(&s_6800, (cx_6801 + x_6805), ((y0_6802 - 1) - y_6806), (if (y_6806 == (e_6811 - 1)) { 11 } else { (if ((y_6806 % 7) == 6) { 33 } else { (if (((m::abs((u_6808 - 0.36)) < (0.5 / (r_6803 as f64))) || (m::abs((u_6808 - 0.74)) < (0.6 / (r_6803 as f64)))) || (x_6805 == 0)) { 33 } else { (if ((x_6805 as f64) > ((r_6803 as f64) * 0.2)) { 31 } else { 32 }) }) }) }));
                y_6806 = y_6806 + 1;
            }
            x_6805 = x_6805 + 1;
        }
        if (r_6803 > 20) {
            (Arr::<[f64; 2]>::of(vec![[-13.0, 11.0], [3.0, 15.0], [14.0, 10.0], [-4.0, 9.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6812: [f64; 2] = b0_; let mut k_6813: i64 = b1_;         y_3_10126 = 1;;
        'l3: while ((y_3_10126 as f64) < p_6812[1]) {
            self.f_put_961_4(&s_6800, (((cx_6801 as f64) + p_6812[0]) + ((if ((y_3_10126 as f64) > (p_6812[1] * 0.6)) { 1 } else { 0 }) as f64)), (y0_6802 - y_3_10126), 5);
            y_3_10126 = y_3_10126 + 1;
        }
        i_6809 = (-5);;
        'l4: while (i_6809 < 6) {
            j_6810 = i64f(m::round((((i_6809.abs() * i_6809.abs()) as f64) * 0.13)));;
            if ((i_6809 != 0) && ((((k_6813 * 3) + i_6809) % 4) != 3)) {
                self.f_put_961_3(&s_6800, ((((cx_6801 as f64) + p_6812[0]) + 1.0) + (i_6809 as f64)), (((y0_6802 as f64) - p_6812[1]) + (j_6810 as f64)), (if (i_6809 > 0) { 13 } else { 14 }));
            }
            self.f_put_961_3(&s_6800, ((((cx_6801 as f64) + p_6812[0]) + 1.0) + (i64f(m::round(((i_6809 as f64) * 0.6))) as f64)), ((((y0_6802 as f64) - p_6812[1]) - 1.0) + (i64f(m::round((((i_6809 * i_6809) as f64) * 0.05))) as f64)), 14);
            i_6809 = i_6809 + 1;
        }
 });
        }
        self.f_leafy_966_1(&s_6800, ((cx_6801 - r_6803) + 3), (y0_6802 - 1), (r_6803 - 3), (if (r_6803 > 20) { 6 } else { 4 }), cx_6801, 16);
        self.f_leafy_966_1(&s_6800, cx_6801, (y0_6802 - 1), (r_6803 - 3), (if (r_6803 > 20) { 7 } else { 4 }), (cx_6801 + 3), 0);
        x_2_10122 = (-r_6803);;
        'l5: while (x_2_10122 <= r_6803) {
            if ((x_2_10122 % 7) == 0) {
                self.f_put_961_1(&s_6800, (cx_6801 + x_2_10122), (y0_6802 - 2), 33);
            }
            x_2_10122 = x_2_10122 + 1;
        }
    }

    fn f_hrow_964_1(&self, s_6692: &R<S11>, x_6693: i64, y_6694: i64, w_6695: i64, v_6696: i64) {
        let mut i_6697: i64 = 0;
        i_6697 = 0;
        'l1: while (i_6697 < w_6695) {
            self.f_put_961_1(&s_6692, (x_6693 + i_6697), y_6694, v_6696);
            i_6697 = i_6697 + 1;
        }
    }

    fn f_got_962_1(&self, s_6681: &R<S11>, x_6682: i64, y_6683: f64) -> i64 {
        let mut y_6683 = y_6683;
        y_6683 = (y_6683 - s_6681.y0_.get());;
        return (if ((y_6683 < 0.0) || (y_6683 >= s_6681.h_.get())) { 0 } else { s_6681.m_.r().getif(((y_6683 * s_6681.w_.get()) + self.f_wrap_950_0(x_6682, s_6681.w_.get()))) });
    }

    fn f_edge_969_1(&self, s_6737: &R<S11>, x_6738: i64, w_6739: i64, top_6740: i64, foot_6741: i64) {
        let mut y_6742: i64 = 0;
        y_6742 = (top_6740 + 1);
        'l1: while (y_6742 < foot_6741) {
            if (self.f_got_962_1(&s_6737, x_6738, (y_6742 as f64)) != 11) {
                self.f_put_961_1(&s_6737, x_6738, y_6742, 41);
            }
            if (self.f_got_962_1(&s_6737, ((x_6738 + w_6739) - 1), (y_6742 as f64)) != 11) {
                self.f_put_961_1(&s_6737, ((x_6738 + w_6739) - 1), y_6742, 42);
            }
            y_6742 = y_6742 + 1;
        }
    }

    fn f_clamp_936_0(&self, v_6541: f64, a_6542: i64, b_6543: i64) -> f64 {
        return (if (v_6541 < (a_6542 as f64)) { (a_6542 as f64) } else { (if (v_6541 > (b_6543 as f64)) { (b_6543 as f64) } else { v_6541 }) });
    }

    fn f_stadium_986(&self, s_6814: &R<S11>, cx_6815: i64, y0_6816: i64) {
        let mut x_6817: i64 = 0;
        let mut y_6818: i64 = 0;
        let mut r_6819: i64 = 0;
        let mut q_6820: f64 = f64::NAN;
        let mut a_6821: i64 = 0;
        let mut b_6822: i64 = 0;
        let mut k_6823: i64 = 0;
        let mut u_6824: f64 = f64::NAN;
        let mut x_2_10130: i64 = 0;
        let mut q_3_10132: i64 = 0;
        let mut a_3_10134: i64 = 0;
        let mut y_2_10137: i64 = 0;
        let mut y_4_10139: i64 = 0;
        r_6819 = 36;
        x_6817 = (-r_6819);;
        'l1: while (x_6817 <= r_6819) {
            q_6820 = ((x_6817 as f64) / (r_6819 as f64));;
            a_6821 = i64f(m::round((17.0 - (5.0 * (1.0 - (q_6820 * q_6820))))));;
            b_6822 = i64f(m::round((30.0 - ((2.0 * q_6820) * q_6820))));;
            u_6824 = ((m::asin(self.f_clamp_936_0(q_6820, (-1), 1)) * 57.3) + 90.0);;
            y_6818 = a_6821;;
            'l2: while (y_6818 < b_6822) {
                self.f_put_961_1(&s_6814, (cx_6815 + x_6817), y_6818, (if (y_6818 == a_6821) { 11 } else { (if (y_6818 == (a_6821 + 1)) { 1 } else { (if (y_6818 == (b_6822 - 1)) { 1 } else { (if (i64f(m::floor((u_6824 / 15.0))) != i64f(m::floor((((m::asin(self.f_clamp_936_0((((x_6817 + 1) as f64) / (r_6819 as f64)), (-1), 1)) * 57.3) + 90.0) / 15.0)))) { (if (q_6820 > 0.0) { 1 } else { 2 }) } else { 45 }) }) }) }));
                y_6818 = y_6818 + 1;
            }
            self.f_put_961_1(&s_6814, (cx_6815 + x_6817), b_6822, 12);
            self.f_put_961_1(&s_6814, (cx_6815 + x_6817), (b_6822 + 1), 8);
            y_2_10137 = (b_6822 + 2);;
            'l3: while (y_2_10137 < 37) {
                self.f_put_961_1(&s_6814, (cx_6815 + x_6817), y_2_10137, (if ((u_6824 % 20.0) < 5.0) { 1 } else { 22 }));
                y_2_10137 = y_2_10137 + 1;
            }
            x_6817 = x_6817 + 1;
        }
        k_6823 = 0;;
        'l4: while (k_6823 < 4) {
            q_3_10132 = ((-27) + (k_6823 * 18));;
            a_3_10134 = i64f(m::round((17.0 - (5.0 * (1.0 - ((((q_3_10132 * q_3_10132) as f64) / (r_6819 as f64)) / (r_6819 as f64)))))));;
            y_4_10139 = 5;;
            'l5: while (y_4_10139 < a_3_10134) {
                self.f_put_961_1(&s_6814, (cx_6815 + q_3_10132), y_4_10139, 34);
                y_4_10139 = y_4_10139 + 1;
            }
            x_2_10130 = 1;;
            'l6: while (x_2_10130 < 9) {
                self.f_put_961_1(&s_6814, ((cx_6815 + q_3_10132) - x_2_10130), (5 + i64f(m::round((((x_2_10130 * (a_3_10134 - 5)) as f64) / 9.0)))), 35);
                self.f_put_961_1(&s_6814, ((cx_6815 + q_3_10132) + x_2_10130), (5 + i64f(m::round((((x_2_10130 * (a_3_10134 - 5)) as f64) / 9.0)))), 35);
                x_2_10130 = x_2_10130 + 1;
            }
            k_6823 = k_6823 + 1;
        }
    }

    fn f_box_963_3(&self, s_6684: &R<S11>, x_6685: f64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_4(&s_6684, (x_6685 + (i_6691 as f64)), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_leafy_966_2(&self, s_6700: &R<S11>, x_6701: f64, y_6702: i64, w_6703: i64, h_6704: i64, sd_6705: i64, bl_6706: i64) {
        let mut i_6707: i64 = 0;
        let mut j_6708: i64 = 0;
        let mut q_6709: f64 = f64::NAN;
        let mut e_6710: i64 = 0;
        i_6707 = 0;;
        'l1: while (i_6707 < w_6703) {
            q_6709 = (1.0 - m::sq((((((i_6707 as f64) + 0.5) / (w_6703 as f64)) * 2.0) - 1.0)));;
            e_6710 = i64f(m::round((((h_6704 as f64) * m::pow(q_6709, 0.4)) * (0.45 + (0.8 * self.f_n1_949_0(((i_6707 as f64) / 1.9), sd_6705))))));;
            j_6708 = 0;;
            'l2: while (j_6708 < e_6710) {
                self.f_put_961_4(&s_6700, (x_6701 + (i_6707 as f64)), (y_6702 - j_6708), (if (((bl_6706 != 0) && (self.f_hsh_938_1(((((i_6707 as f64) * 3.7) + ((j_6708 as f64) * 9.1)) + (sd_6705 as f64))) > 0.62)) && (j_6708 > 0)) { bl_6706 } else { (if (j_6708 >= (e_6710 - 1)) { 13 } else { (if ((j_6708 as f64) > ((e_6710 as f64) * 0.45)) { 14 } else { 15 }) }) }));
                j_6708 = j_6708 + 1;
            }
            i_6707 = i_6707 + 1;
        }
    }

    fn f_calm_983(&self, m_6792: &Ta<u8>, w_6793: i64, n_6794: i64) {
        let mut x_6795: i64 = 0;
        let mut k_6796: i64 = 0;
        let mut i_6797: i64 = 0;
        let mut b_6798: i64 = 0;
        let mut v_6799: i64 = 0;
        let mut i_2_10119: i64 = 0;
        k_6796 = 0;;
        'l1: while (k_6796 < 5) {
            x_6795 = 0;;
            'l2: while (x_6795 < w_6793) {
                b_6798 = 0;;
                i_6797 = 0;;
                'l3: while (i_6797 < n_6794) {
                    v_6799 = m_6792.geti((((k_6796 * w_6793) + x_6795) + i_6797));;
                    if ((v_6799 > 23) && (v_6799 < 27)) {
                        b_6798 = v_6799;;
                        break 'l3;
                    }
                    if (((v_6799 > 19) && (v_6799 < 24)) || !(b_6798 != 0)) {
                        b_6798 = v_6799;;
                    }
                    i_6797 = i_6797 + 1;
                }
                i_2_10119 = 0;;
                'l4: while (i_2_10119 < n_6794) {
                    m_6792.seti((((k_6796 * w_6793) + x_6795) + i_2_10119), b_6798);;
                    i_2_10119 = i_2_10119 + 1;
                }
                x_6795 = (x_6795 + n_6794);;
            }
            k_6796 = k_6796 + 1;
        }
    }

    fn f_near_978(&self) {
        let mut s_6777: R<S11> = <R<S11>>::u();
        let mut x_6779: i64 = 0;
        let mut y_6780: i64 = 0;
        let mut i_6781: i64 = 0;
        let mut j_6782: i64 = 0;
        let mut k_6783: i64 = 0;
        let mut q_6784: i64 = 0;
        let mut e_6785: i64 = 0;
        let mut w_6786: f64 = f64::NAN;
        let mut x_2_10089: i64 = 0;
        let mut x_3_10090: f64 = f64::NAN;
        let mut x_4_10091: f64 = f64::NAN;
        let mut x_5_10092: i64 = 0;
        let mut x_6_10093: i64 = 0;
        let mut x_7_10094: i64 = 0;
        let mut i_3_10096: i64 = 0;
        let mut i_4_10097: i64 = 0;
        let mut i_5_10098: i64 = 0;
        let mut i_6_10099: i64 = 0;
        let mut i_7_10100: i64 = 0;
        let mut k_2_10101: i64 = 0;
        let mut k_3_10102: i64 = 0;
        let mut k_4_10103: i64 = 0;
        let mut y_3_10105: f64 = f64::NAN;
        let mut w_3_10107: i64 = 0;
        let mut w_4_10108: i64 = 0;
        let mut e_3_10110: i64 = 0;
        let mut e_4_10111: i64 = 0;
        let mut j_3_10113: i64 = 0;
        let mut q_3_10115: i64 = 0;
        let mut q_4_10116: i64 = 0;
        s_6777 = { let a_ = self.f_strip_960_1(1500, 0, 54); self.g_L2_6430.set(a_.clone()); a_ };
        x_6779 = 0;;
        'l1: while (x_6779 < 1500) {
            i_6781 = (x_6779 % 300);;
            if ((i_6781 < 146) || (i_6781 > 292)) {
                self.f_box_963_2(&s_6777, x_6779, 37, 1, 2, 27);
                self.f_box_963_2(&s_6777, x_6779, 39, 1, 15, 28);
                if ((x_6779 % 9) == 0) {
                    self.f_box_963_2(&s_6777, x_6779, 41, 1, 12, 27);
                }
            }
            x_6779 = x_6779 + 1;
        }
        self.f_garden_967(&s_6777, 8.0, 27.0, 2.0, 37, 1, 9, 0);
        let _ = { let t0 = self.g_FAL_6436.get(); t0.push([20.0, 5.0, 36.0, 4.0]); t0.push([31.0, 14.0, 36.0, 2.0]); t0.len() };
        self.f_glassy_968(&s_6777, 40.0, 17.0, 11.0, 37, 0, 4, 3);
        self.f_neonv_971(&s_6777, 43.0, 13.0, 37, 24);
        self.f_garden_967(&s_6777, 62.0, 34.0, 15.0, 37, 4, 8, 1);
        let _ = { let t1 = self.g_FAL_6436.get(); t1.push([72.0, 17.0, 36.0, 5.0]); t1.push([89.0, 24.0, 36.0, 2.0]); t1.len() };
        self.f_wavy_970(&s_6777, 101, 15, 6, 37, 2);
        self.f_neonv_971(&s_6777, 108.0, 11.0, 37, 26);
        self.f_garden_967(&s_6777, 122.0, 21.0, 22.0, 37, 1, 7, 2);
        let _ = self.g_FAL_6436.r().push([130.0, 23.0, 37.0, 3.0]);
        self.f_glassy_968(&s_6777, 304.0, 20.0, 0.0, 37, 1, 4, 7);
        self.f_neonv_971(&s_6777, 320.0, 2.0, 37, 25);
        self.f_dome_984(&s_6777, 366, 37, 28, 21);
        self.f_garden_967(&s_6777, 396.0, 26.0, 9.0, 37, 1, 9, 3);
        let _ = { let t2 = self.g_FAL_6436.get(); t2.push([404.0, 11.0, 36.0, 4.0]); t2.push([417.0, 20.0, 36.0, 3.0]); t2.len() };
        self.f_dome_984(&s_6777, 437, 37, 12, 9);
        k_6783 = 0;;
        'l2: while (k_6783 < 4) {
            x_2_10089 = (606 + (k_6783 * 9));;
            y_6780 = (30 - (k_6783 * 8));;
            self.f_box_963_2(&s_6777, x_2_10089, y_6780, (58 - (k_6783 * 15)), 9, (if ((i32i(k_6783) & i32i(1)) != 0) { 49 } else { 1 }));
            self.f_hrow_964_1(&s_6777, (x_2_10089 - 1), y_6780, (60 - (k_6783 * 15)), 11);
            self.f_hrow_964_1(&s_6777, x_2_10089, (y_6780 + 1), (58 - (k_6783 * 15)), 12);
            i_3_10096 = 3;;
            'l3: while (i_3_10096 < (54 - (k_6783 * 15))) {
                self.f_box_963_2(&s_6777, (x_2_10089 + i_3_10096), (y_6780 + 3), 3, 3, self.f_winv_965_0((i_3_10096 + k_6783), k_6783));
                i_3_10096 = (i_3_10096 + 5);;
            }
            self.f_leafy_966_1(&s_6777, (x_2_10089 - 1), (y_6780 - 1), 9, 5, (k_6783 + 7), 0);
            self.f_leafy_966_1(&s_6777, ((x_2_10089 + 50) - (k_6783 * 15)), (y_6780 - 1), 8, 4, (k_6783 + 17), 16);
            self.f_edge_969_1(&s_6777, x_2_10089, (58 - (k_6783 * 15)), y_6780, (y_6780 + 9));
            k_6783 = k_6783 + 1;
        }
        let _ = { let t3 = self.g_FAL_6436.get(); t3.push([611.0, 23.0, 30.0, 4.0]); t3.push([620.0, 15.0, 22.0, 3.0]); t3.push([629.0, 7.0, 14.0, 3.0]); t3.push([606.0, 31.0, 37.0, 5.0]); t3.len() };
        self.f_wavy_970(&s_6777, 672, 17, 3, 37, 4);
        self.f_neonv_971(&s_6777, 680.0, 8.0, 37, 24);
        self.f_garden_967(&s_6777, 694.0, 24.0, 13.0, 37, 4, 8, 4);
        let _ = self.g_FAL_6436.r().push([704.0, 15.0, 36.0, 4.0]);
        self.f_glassy_968(&s_6777, 722.0, 18.0, 19.0, 37, 0, 4, 9);
        self.f_neonv_971(&s_6777, 737.0, 21.0, 37, 25);
        self.f_stadium_986(&s_6777, 944, 37);
        self.f_garden_967(&s_6777, 996.0, 23.0, 5.0, 37, 1, 8, 6);
        let _ = self.g_FAL_6436.r().push([1004.0, 7.0, 36.0, 4.0]);
        self.f_glassy_968(&s_6777, 1023.0, 19.0, 14.0, 37, 1, 4, 12);
        self.f_neonv_971(&s_6777, 1027.0, 16.0, 37, 26);
        self.f_garden_967(&s_6777, 1206.0, 24.0, 0.0, 37, 4, 9, 7);
        let _ = { let t4 = self.g_FAL_6436.get(); t4.push([1214.0, 2.0, 36.0, 4.0]); t4.push([1226.0, 11.0, 36.0, 2.0]); t4.len() };
        self.f_glassy_968(&s_6777, 1235.0, 16.0, 7.0, 37, 1, 4, 15);
        self.f_neonv_971(&s_6777, 1239.0, 9.0, 37, 24);
        self.f_wavy_970(&s_6777, 1257, 16, 12, 37, 6);
        self.f_garden_967(&s_6777, 1279.0, 30.0, 18.0, 37, 1, 7, 9);
        let _ = { let t5 = self.g_FAL_6436.get(); t5.push([1288.0, 20.0, 36.0, 5.0]); t5.push([1303.0, 26.0, 36.0, 2.0]); t5.len() };
        self.f_glassy_968(&s_6777, 1314.0, 15.0, 3.0, 37, 0, 4, 17);
        self.f_neonv_971(&s_6777, 1325.0, 5.0, 37, 25);
        self.f_garden_967(&s_6777, 1331.0, 13.0, 25.0, 37, 4, 6, 10);
        (Arr::<[f64; 2]>::of(vec![[418.0, 610.0], [1038.0, 1210.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut b_6787: [f64; 2] = b0_;         x_3_10090 = b_6787[0];;
        'l4: while (x_3_10090 < b_6787[1]) {
            if ((x_3_10090 % 34.0) == 20.0) {
                self.f_box_963_3(&s_6777, (x_3_10090 - 1.0), 31, 3, 23, 35);
                self.f_put_961_4(&s_6777, (x_3_10090 + 1.0), 31, 34);
            }
            if (!(self.f_got_962_0(&s_6777, x_3_10090, 29.0) != 0) || (self.f_got_962_0(&s_6777, x_3_10090, 29.0) == 35)) {
                self.f_put_961_4(&s_6777, x_3_10090, 28, 34);
                self.f_put_961_4(&s_6777, x_3_10090, 29, 35);
                self.f_put_961_4(&s_6777, x_3_10090, 30, 8);
            }
            x_3_10090 = x_3_10090 + 1.0;
        }
 });
        (Arr::<[f64; 3]>::of(vec![[164.0, 22.0, 0.0], [462.0, 34.0, 1.0], [548.0, 26.0, 0.0], [760.0, 20.0, 2.0], [866.0, 18.0, 0.0], [1070.0, 40.0, 1.0], [1150.0, 24.0, 0.0], [1372.0, 30.0, 0.0], [1450.0, 26.0, 1.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut g_6788: [f64; 3] = b0_; let mut m_6789: i64 = b1_;         x_4_10091 = g_6788[0];;
        w_6786 = g_6788[1];;
        i_4_10097 = 0;;
        'l5: while ((i_4_10097 as f64) < w_6786) {
            e_6785 = (if ((i_4_10097 < 2) || ((i_4_10097 as f64) > (w_6786 - 3.0))) { 1 } else { 0 });;
            self.f_box_963_3(&s_6777, (x_4_10091 + (i_4_10097 as f64)), (34 + e_6785), 1, 1, 36);
            self.f_box_963_3(&s_6777, (x_4_10091 + (i_4_10097 as f64)), 35, 1, 2, (if (e_6785 != 0) { 28 } else { 27 }));
            self.f_put_961_4(&s_6777, (x_4_10091 + (i_4_10097 as f64)), 37, 28);
            i_4_10097 = i_4_10097 + 1;
        }
        self.f_leafy_966_2(&s_6777, (x_4_10091 + 2.0), 34, 9, 4, (m_6789 + 60), (if tr(g_6788[2]) { 16 } else { 0 }));
        self.f_leafy_966_2(&s_6777, ((x_4_10091 + w_6786) - 13.0), 34, 11, 3, (m_6789 + 70), (if (g_6788[2] == 2.0) { 17 } else { 0 }));
        let _ = self.g_TRE_6435.r().push([2.0, ((x_4_10091 + 6.0) + ((m_6789 % 3) as f64)), 34.0, ((9 + (m_6789 % 4)) as f64), ((if tr(g_6788[2]) { 2 } else { (m_6789 % 2) }) as f64)]);
        if (w_6786 > 25.0) {
            let _ = self.g_TRE_6435.r().push([2.0, ((x_4_10091 + w_6786) - 8.0), 34.0, ((8 + ((m_6789 * 2) % 5)) as f64), ((m_6789 % 3) as f64)]);
        }
 });
        (Arr::<[f64; 4]>::of(vec![[112.0, 37.0, 9.0, 0.0], [60.0, 37.0, 10.0, 1.0], [98.0, 37.0, 9.0, 1.0], [147.0, 37.0, 11.0, 2.0], [68.0, 14.0, 7.0, 0.0], [128.0, 21.0, 7.0, 0.0], [328.0, 37.0, 11.0, 1.0], [334.0, 37.0, 9.0, 1.0], [392.0, 37.0, 9.0, 0.0], [424.0, 37.0, 10.0, 2.0], [402.0, 8.0, 6.0, 0.0], [604.0, 37.0, 10.0, 1.0], [668.0, 37.0, 10.0, 0.0], [720.0, 37.0, 10.0, 1.0], [742.0, 37.0, 9.0, 0.0], [700.0, 12.0, 7.0, 0.0], [990.0, 37.0, 10.0, 1.0], [1021.0, 37.0, 11.0, 0.0], [896.0, 37.0, 9.0, 0.0], [904.0, 37.0, 11.0, 1.0], [1202.0, 37.0, 9.0, 1.0], [1233.0, 37.0, 9.0, 0.0], [1255.0, 37.0, 11.0, 1.0], [1276.0, 37.0, 10.0, 0.0], [1286.0, 17.0, 7.0, 0.0], [1346.0, 37.0, 11.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_6790: [f64; 4] = b0_;         let _ = self.g_TRE_6435.r().push([2.0, q_6790[0], q_6790[1], q_6790[2], q_6790[3]]);
 });
        self.g_FAL_6436.get().for_each(|b0_: [f64; 4], b1_: i64| { let mut f_6791: [f64; 4] = b0_;         y_3_10105 = f_6791[1];;
        'l6: while (y_3_10105 < m::min(37.0, (f_6791[2] + 1.0))) {
            i_5_10098 = (-1);;
            'l7: while ((i_5_10098 as f64) <= f_6791[3]) {
                self.f_put_961_3(&s_6777, (f_6791[0] + (i_5_10098 as f64)), y_3_10105, (if (i_5_10098 < 0) { 3 } else { (if ((i_5_10098 as f64) == f_6791[3]) { 2 } else { 8 }) }));
                i_5_10098 = i_5_10098 + 1;
            }
            y_3_10105 = y_3_10105 + 1.0;
        }
        self.f_hrow_964_0(&s_6777, (f_6791[0] - 1.0), (f_6791[1] - 1.0), (f_6791[3] + 2.0), 11);
 });
        self.g_REFL_6440.set(Ta::<u8>::new(((1500 * 5) as f64)));;
        x_5_10092 = 0;;
        'l8: while (x_5_10092 < 1500) {
            k_2_10101 = 0;;
            'l9: while (k_2_10101 < 5) {
                e_3_10110 = 0;;
                j_6782 = 0;;
                'l10: while (j_6782 < 7) {
                    q_6784 = self.f_got_962_1(&s_6777, x_5_10092, (((36 - (k_2_10101 * 7)) - j_6782) as f64));;
                    i_6_10099 = (-2);;
                    'l11: while (i_6_10099 < 3) {
                        if (({ let a_ = self.f_got_962_1(&s_6777, (x_5_10092 + i_6_10099), (((36 - (k_2_10101 * 7)) - j_6782) as f64)); w_3_10107 = a_; a_ } > 23) && (w_3_10107 < 27)) {
                            q_6784 = w_3_10107;;
                        }
                        i_6_10099 = i_6_10099 + 1;
                    }
                    if ((q_6784 > 23) && (q_6784 < 27)) {
                        e_3_10110 = q_6784;;
                        break 'l10;
                    }
                    if (q_6784 == 45) {
                        e_3_10110 = q_6784;;
                    }
                    if (!(e_3_10110 != 0) && (q_6784 != 0)) {
                        e_3_10110 = (if (((q_6784 == 11) || (q_6784 == 12)) || (q_6784 == 41)) { 2 } else { q_6784 });;
                    }
                    j_6782 = j_6782 + 1;
                }
                self.g_REFL_6440.r().seti(((k_2_10101 * 1500) + x_5_10092), e_3_10110);;
                k_2_10101 = k_2_10101 + 1;
            }
            x_5_10092 = x_5_10092 + 1;
        }
        self.g_REF1_6442.set(Ta::<u8>::new(((600 * 5) as f64)));;
        x_6_10093 = 0;;
        'l12: while (x_6_10093 < 600) {
            k_3_10102 = 0;;
            'l13: while (k_3_10102 < 5) {
                e_4_10111 = 0;;
                j_3_10113 = 0;;
                'l14: while (j_3_10113 < 5) {
                    q_3_10115 = self.f_got_962_1(&self.g_L1_6429.get(), x_6_10093, (((28 - (k_3_10102 * 5)) - j_3_10113) as f64));;
                    i_7_10100 = (-2);;
                    'l15: while (i_7_10100 < 3) {
                        if (({ let a_ = self.f_got_962_1(&self.g_L1_6429.get(), (x_6_10093 + i_7_10100), (((28 - (k_3_10102 * 5)) - j_3_10113) as f64)); w_4_10108 = a_; a_ } > 23) && (w_4_10108 < 27)) {
                            q_3_10115 = w_4_10108;;
                        }
                        i_7_10100 = i_7_10100 + 1;
                    }
                    if ((q_3_10115 > 23) && (q_3_10115 < 27)) {
                        e_4_10111 = q_3_10115;;
                        break 'l14;
                    }
                    if ((q_3_10115 > 19) && (q_3_10115 < 24)) {
                        e_4_10111 = q_3_10115;;
                    }
                    if (!(e_4_10111 != 0) && (q_3_10115 != 0)) {
                        e_4_10111 = q_3_10115;;
                    }
                    j_3_10113 = j_3_10113 + 1;
                }
                self.g_REF1_6442.r().seti(((k_3_10102 * 600) + x_6_10093), e_4_10111);;
                k_3_10102 = k_3_10102 + 1;
            }
            x_6_10093 = x_6_10093 + 1;
        }
        self.f_calm_983(&self.g_REF1_6442.get(), 600, 4);
        self.f_calm_983(&self.g_REFL_6440.get(), 1500, 3);
        self.g_REFN_6441.set(Ta::<u8>::new(1500.0));;
        x_7_10094 = 0;;
        'l16: while (x_7_10094 < 1500) {
            k_4_10103 = 0;;
            'l17: while (k_4_10103 < 5) {
                q_4_10116 = self.g_REFL_6440.r().geti(((k_4_10103 * 1500) + x_7_10094));;
                if ((q_4_10116 > 23) && (q_4_10116 < 27)) {
                    self.g_REFN_6441.r().seti(x_7_10094, q_4_10116);;
                }
                k_4_10103 = k_4_10103 + 1;
            }
            x_7_10094 = x_7_10094 + 1;
        }
    }

    fn f_strip_960_2(&self, w_6674: i64, y0_6675: i64, y1_6676: i64) -> R<S12> {
        return R::new(S12 { w_: Cell::new((w_6674 as f64)), y0_: Cell::new((y0_6675 as f64)), h_: Cell::new(((y1_6676 - y0_6675) as f64)), m_: JC::new(Ta::<u8>::new(((w_6674 * (y1_6676 - y0_6675)) as f64))) });
    }

    fn f_put_961_5(&self, s_6677: &R<S12>, x_6678: i64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_box_963_4(&self, s_6684: &R<S12>, x_6685: i64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_5(&s_6684, (x_6685 + i_6691), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_put_961_6(&self, s_6677: &R<S12>, x_6678: f64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_n1_949_1(&self, x_6636: f64, s_6637: f64) -> f64 {
        let mut i_6638: i64 = 0;
        let mut f_6639: f64 = f64::NAN;
        let mut f_2_10031: f64 = f64::NAN;
        i_6638 = i64f(m::floor(x_6636));
        f_6639 = (x_6636 - (i_6638 as f64));
        f_2_10031 = ((f_6639 * f_6639) * (3.0 - (2.0 * f_6639)));;
        return self.f_lerp_937_0(self.f_hsh_938_1(((i_6638 as f64) + (s_6637 * 131.0))), self.f_hsh_938_1((((i_6638 + 1) as f64) + (s_6637 * 131.0))), f_2_10031);
    }

    fn f_put_961_7(&self, s_6677: &R<S12>, x_6678: f64, y_6679: i64, v_6680: f64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setf(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_bed_987(&self, s_6825: &R<S12>, x_6826: f64, y_6827: i64, w_6828: i64, v_6829: f64, sd_6830: f64) {
        let mut i_6831: i64 = 0;
        let mut j_6832: i64 = 0;
        let mut h_6833: i64 = 0;
        i_6831 = 0;;
        'l1: while (i_6831 < w_6828) {
            h_6833 = (1 + i64f(m::round(((1.2 * m::sin(((((i_6831 as f64) + 0.5) / (w_6828 as f64)) * 3.141592653589793))) + self.f_n1_949_1(((i_6831 as f64) / 3.2), sd_6830)))));;
            j_6832 = 0;;
            'l2: while (j_6832 <= h_6833) {
                self.f_put_961_7(&s_6825, (x_6826 + (i_6831 as f64)), (y_6827 - j_6832), (if (j_6832 == 0) { 14.0 } else { (if (((j_6832 >= (h_6833 - 1)) && (i_6831 > 1)) && (i_6831 < (w_6828 - 2))) { { let t0 = v_6829; if tr(t0) { t0 } else { 13.0 } } } else { ((if (j_6832 > 1) { 13 } else { 14 }) as f64) }) }));
                j_6832 = j_6832 + 1;
            }
            i_6831 = i_6831 + 1;
        }
    }

    fn f_got_962_2(&self, s_6681: &R<S12>, x_6682: i64, y_6683: f64) -> i64 {
        let mut y_6683 = y_6683;
        y_6683 = (y_6683 - s_6681.y0_.get());;
        return (if ((y_6683 < 0.0) || (y_6683 >= s_6681.h_.get())) { 0 } else { s_6681.m_.r().getif(((y_6683 * s_6681.w_.get()) + self.f_wrap_950_0(x_6682, s_6681.w_.get()))) });
    }

    fn f_strip_960_3(&self, w_6674: i64, y0_6675: i64, y1_6676: i64) -> R<S13> {
        return R::new(S13 { w_: Cell::new((w_6674 as f64)), y0_: Cell::new((y0_6675 as f64)), h_: Cell::new(((y1_6676 - y0_6675) as f64)), m_: JC::new(Ta::<u8>::new(((w_6674 * (y1_6676 - y0_6675)) as f64))) });
    }

    fn f_put_961_8(&self, s_6677: &R<S13>, x_6678: i64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_under_988(&self) {
        let mut s_6834: R<S12> = <R<S12>>::u();
        let mut x_6835: f64 = f64::NAN;
        let mut y_6836: i64 = 0;
        let mut i_6837: f64 = f64::NAN;
        let mut m_6838: i64 = 0;
        let mut e_6840: i64 = 0;
        let mut q_6841: i64 = 0;
        let mut s_2_10142: R<S13> = <R<S13>>::u();
        let mut x_2_10143: f64 = f64::NAN;
        let mut x_4_10145: i64 = 0;
        let mut i_3_10147: i64 = 0;
        let mut y_3_10150: i64 = 0;
        let mut q_3_10152: f64 = f64::NAN;
        s_6834 = { let a_ = self.f_strip_960_2(3000, 50, 64); self.g_L3_6431.set(a_.clone()); a_ };
        self.f_box_963_4(&s_6834, 0, 50, 3000, 14, 29);
        self.g_LAWN_6461.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut l_6842: [f64; 3] = b0_; let mut k_6843: i64 = b1_;         x_6835 = l_6842[0];;
        'l1: while (x_6835 < l_6842[1]) {
            i_6837 = m::min((x_6835 - l_6842[0]), ((l_6842[1] - 1.0) - x_6835));;
            e_6840 = (if (i_6837 < 3.0) { 1 } else { 0 });;
            y_6836 = 53;;
            'l2: while (y_6836 < 64) {
                self.f_put_961_6(&s_6834, x_6835, y_6836, (if (i_6837 < 2.0) { 27 } else { (if (y_6836 > 61) { (if (y_6836 > 62) { 28 } else { 27 }) } else { (if ((y_6836 > 58) && (y_6836 < 61)) { 40 } else { (if ((i64f(m::floor(((x_6835 + ((y_6836 * 2) as f64)) / 16.0))) % 2) != 0) { 36 } else { 37 }) }) }) }));
                y_6836 = y_6836 + 1;
            }
            x_6835 = x_6835 + 1.0;
        }
        x_2_10143 = (l_6842[0] + 8.0);;
        'l3: while (x_2_10143 < (l_6842[1] - 16.0)) {
            q_6841 = (12 + i64f(m::floor((self.f_hsh_938_1((x_2_10143 * 2.1)) * 10.0))));;
            self.f_bed_987(&s_6834, x_2_10143, 57, q_6841, vg(&([16.0, 17.0, 0.0, 11.0]), i64f(m::floor((self.f_hsh_938_1((x_2_10143 * 3.3)) * 3.99)))), x_2_10143);
            x_2_10143 = (x_2_10143 + ((24 + i64f(m::floor((self.f_hsh_938_1(x_2_10143) * 16.0)))) as f64));;
        }
 });
        x_4_10145 = 0;;
        'l4: while (x_4_10145 < 3000) {
            if ((self.f_got_962_2(&s_6834, x_4_10145, 60.0) == 29) && (((((x_4_10145 > 180) && (x_4_10145 < 260)) || ((x_4_10145 > 860) && (x_4_10145 < 930))) || ((x_4_10145 > 1980) && (x_4_10145 < 2080))) || ((x_4_10145 > 2640) && (x_4_10145 < 2720)))) {
                self.f_put_961_5(&s_6834, x_4_10145, 56, 34);
                self.f_put_961_5(&s_6834, x_4_10145, 57, 35);
                if ((x_4_10145 % 12) < 2) {
                    self.f_box_963_4(&s_6834, x_4_10145, 58, 1, 3, 35);
                }
            }
            x_4_10145 = x_4_10145 + 1;
        }
        s_2_10142 = { let a_ = self.f_strip_960_3(800, 54, 64); self.g_L4_6432.set(a_.clone()); a_ };;
        i_3_10147 = 0;;
        'l5: while (i_3_10147 < 800) {
            q_3_10152 = ((m::max(0.0, (self.f_n1_949_0(((i_3_10147 as f64) / 26.0), 95) - 0.55)) * 1.9) * (0.5 + (0.9 * self.f_n1_949_0(((i_3_10147 as f64) / 2.4), 96))));;
            y_3_10150 = i64f(m::round((9.0 * q_3_10152)));;
            m_6838 = 0;;
            'l6: while (m_6838 < y_3_10150) {
                self.f_put_961_8(&s_2_10142, i_3_10147, (63 - m_6838), (if (m_6838 == (y_3_10150 - 1)) { 43 } else { (if ((m_6838 as f64) > ((y_3_10150 as f64) * 0.5)) { 44 } else { 30 }) }));
                m_6838 = m_6838 + 1;
            }
            i_3_10147 = i_3_10147 + 1;
        }
    }

    fn f_strip_960_4(&self, w_6674: f64, y0_6675: i64, y1_6676: i64) -> R<S14> {
        return R::new(S14 { w_: Cell::new(w_6674), y0_: Cell::new((y0_6675 as f64)), h_: Cell::new(((y1_6676 - y0_6675) as f64)), m_: JC::new(Ta::<u8>::new((w_6674 * ((y1_6676 - y0_6675) as f64)))) });
    }

    fn f_put_961_9(&self, s_6677: &R<S14>, x_6678: i64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_box_963_5(&self, s_6684: &R<S14>, x_6685: i64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: i64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_9(&s_6684, (x_6685 + i_6691), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_put_961_10(&self, s_6677: &R<S14>, x_6678: i64, y_6679: i64, v_6680: f64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(x_6678, s_6677.w_.get());;
        s_6677.m_.r().setf(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_box_963_6(&self, s_6684: &R<S14>, x_6685: i64, y_6686: i64, w_6687: i64, h_6688: i64, v_6689: f64) {
        let mut j_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        j_6690 = 0;
        'l1: while (j_6690 < h_6688) {
            i_6691 = 0;
            'l2: while (i_6691 < w_6687) {
                self.f_put_961_10(&s_6684, (x_6685 + i_6691), (y_6686 + j_6690), v_6689);
                i_6691 = i_6691 + 1;
            }
            j_6690 = j_6690 + 1;
        }
    }

    fn f_got_962_3(&self, s_6681: &R<S14>, x_6682: i64, y_6683: f64) -> i64 {
        let mut y_6683 = y_6683;
        y_6683 = (y_6683 - s_6681.y0_.get());;
        return (if ((y_6683 < 0.0) || (y_6683 >= s_6681.h_.get())) { 0 } else { s_6681.m_.r().getif(((y_6683 * s_6681.w_.get()) + self.f_wrap_950_0(x_6682, s_6681.w_.get()))) });
    }

    fn f_got_962_4(&self, s_6681: &R<S14>, x_6682: f64, y_6683: f64) -> i64 {
        let mut y_6683 = y_6683;
        y_6683 = (y_6683 - s_6681.y0_.get());;
        return (if ((y_6683 < 0.0) || (y_6683 >= s_6681.h_.get())) { 0 } else { s_6681.m_.r().getif(((y_6683 * s_6681.w_.get()) + self.f_wrap_950_1(x_6682, s_6681.w_.get()))) });
    }

    fn f_put_961_11(&self, s_6677: &R<S14>, x_6678: f64, y_6679: i64, v_6680: i64) {
        let mut x_2_10040: f64 = f64::NAN;
        let mut y_2_10041: f64 = f64::NAN;
        y_2_10041 = ((y_6679 as f64) - s_6677.y0_.get());;
        if ((y_2_10041 < 0.0) || (y_2_10041 >= s_6677.h_.get())) {
            return;
        }
        x_2_10040 = self.f_wrap_950_0(i64f(m::floor(x_6678)), s_6677.w_.get());;
        s_6677.m_.r().setif(((y_2_10041 * s_6677.w_.get()) + x_2_10040), v_6680);;
    }

    fn f_halls_990(&self) {
        let mut s_6844: R<S14> = <R<S14>>::u();
        let mut e_6845: i64 = 0;
        let mut x_6846: i64 = 0;
        let mut y_6847: i64 = 0;
        let mut i_6848: i64 = 0;
        let mut j_6849: f64 = f64::NAN;
        let mut k_6850: i64 = 0;
        let mut q_6851: f64 = f64::NAN;
        let mut w_6852: f64 = f64::NAN;
        let mut s_2_10154: R<S14> = <R<S14>>::u();
        let mut w_2_10155: f64 = f64::NAN;
        let mut x_2_10156: i64 = 0;
        let mut x_3_10157: i64 = 0;
        let mut x_4_10158: i64 = 0;
        let mut q_3_10160: i64 = 0;
        let mut q_4_10161: f64 = f64::NAN;
        let mut q_5_10162: i64 = 0;
        let mut q_6_10163: f64 = f64::NAN;
        let mut y_3_10165: i64 = 0;
        let mut y_4_10166: i64 = 0;
        let mut y_5_10167: i64 = 0;
        let mut j_3_10169: i64 = 0;
        let mut j_4_10170: i64 = 0;
        let mut j_5_10171: i64 = 0;
        let mut j_6_10172: i64 = 0;
        let mut k_3_10174: i64 = 0;
        let mut k_4_10175: i64 = 0;
        let mut k_5_10176: f64 = f64::NAN;
        let mut i_2_10177: i64 = 0;
        let mut i_3_10178: i64 = 0;
        s_6844 = { let a_ = self.f_strip_960_4(self.g_STA_6463.w_.get(), 0, 54); self.g_LS_6433.set(a_.clone()); a_ };
        w_6852 = self.g_STA_6463.w_.get();
        x_6846 = 0;;
        'l1: while ((x_6846 as f64) < w_6852) {
            q_6851 = ((((x_6846 as f64) / (w_6852 - 1.0)) * 2.0) - 1.0);;
            y_6847 = i64f(m::round((9.0 + ((5.0 * q_6851) * q_6851))));;
            j_6849 = m::min((x_6846 as f64), ((w_6852 - 1.0) - (x_6846 as f64)));;
            if (j_6849 > 5.0) {
                self.f_box_963_5(&s_6844, x_6846, (y_6847 + 5), 1, (45 - y_6847), (if ((y_6847 + 5) < 20) { 47 } else { 47 }));
                k_6850 = (y_6847 + 5);;
                'l2: while (k_6850 < 47) {
                    self.f_put_961_9(&s_6844, x_6846, k_6850, (if (k_6850 < (y_6847 + 8)) { 46 } else { (if ((x_6846 % 29) < 2) { 34 } else { (if ((((k_6850 > 26) && (k_6850 < 43)) && ((x_6846 % 29) > 5)) && ((x_6846 % 29) < 26)) { 48 } else { 47 }) }) }));
                    k_6850 = k_6850 + 1;
                }
            }
            self.f_box_963_5(&s_6844, x_6846, y_6847, 1, 2, 11);
            self.f_put_961_9(&s_6844, x_6846, (y_6847 + 2), 1);
            self.f_put_961_9(&s_6844, x_6846, (y_6847 + 3), 3);
            self.f_put_961_9(&s_6844, x_6846, (y_6847 + 4), 12);
            self.f_box_963_5(&s_6844, x_6846, 47, 1, 1, 1);
            self.f_box_963_5(&s_6844, x_6846, 48, 1, 6, 3);
            if ((self.f_n1_949_0(((x_6846 as f64) / 4.0), 88) > 0.4) && (j_6849 > 4.0)) {
                self.f_put_961_9(&s_6844, x_6846, (y_6847 - 1), 14);
                if (self.f_n1_949_0(((x_6846 as f64) / 2.4), 89) > 0.6) {
                    self.f_put_961_9(&s_6844, x_6846, (y_6847 - 2), 13);
                }
            }
            x_6846 = x_6846 + 1;
        }
        i_6848 = 0;;
        'l3: while (i_6848 < 7) {
            x_2_10156 = (14 + (i_6848 * 29));;
            q_3_10160 = i64f(m::round((9.0 + (5.0 * m::sq((((((x_2_10156 + 12) as f64) / (w_6852 - 1.0)) * 2.0) - 1.0))))));;
            if ((i32i(i_6848) & i32i(1)) != 0) {
                self.f_box_963_5(&s_6844, (x_2_10156 + 11), 30, 1, 10, 5);
                j_3_10169 = (-9);;
                'l4: while (j_3_10169 < 10) {
                    q_4_10161 = m::pow((1.0 - (((j_3_10169 * j_3_10169) as f64) / 100.0)), 0.5);;
                    k_3_10174 = (24 - i64f(m::round((q_4_10161 * (1.5 + (5.0 * self.f_n1_949_0((((j_3_10169 as f64) / 2.1) + ((i_6848 * 3) as f64)), 21)))))));;
                    e_6845 = (27 + i64f(m::round((q_4_10161 * (0.5 + (5.0 * self.f_n1_949_0((((j_3_10169 as f64) / 1.7) + ((i_6848 * 5) as f64)), 25)))))));;
                    self.f_box_963_5(&s_6844, ((x_2_10156 + 11) + j_3_10169), k_3_10174, 1, (e_6845 - k_3_10174), 53);
                    self.f_box_963_5(&s_6844, ((x_2_10156 + 11) + j_3_10169), k_3_10174, 1, (1 + i64f(m::round((((e_6845 - k_3_10174) as f64) * (0.25 + (((j_3_10169 + 9) as f64) * 0.018)))))), 52);
                    j_3_10169 = j_3_10169 + 1;
                }
                q_3_10160 = i64f(m::round((9.0 + (5.0 * m::sq((((((x_2_10156 + 12) as f64) / (w_6852 - 1.0)) * 2.0) - 1.0))))));;
                j_4_10170 = 0;;
                'l5: while (j_4_10170 < 15) {
                    k_4_10175 = i64f(m::round(((9.0 * m::pow(m::sin(((((j_4_10170 as f64) + 0.5) / 15.0) * 3.141592653589793)), 0.4)) * (0.45 + (0.8 * self.f_n1_949_0(((j_4_10170 as f64) / 1.9), (i_6848 + 30)))))));;
                    self.f_box_963_5(&s_6844, ((x_2_10156 + 4) + j_4_10170), (41 - k_4_10175), 1, k_4_10175, 53);
                    if (k_4_10175 > 1) {
                        self.f_box_963_5(&s_6844, ((x_2_10156 + 4) + j_4_10170), (41 - k_4_10175), 1, 2, 52);
                    }
                    j_4_10170 = j_4_10170 + 1;
                }
                self.f_box_963_5(&s_6844, (x_2_10156 + 5), 40, 13, 6, 1);
            } else {
                self.f_box_963_5(&s_6844, (x_2_10156 + 4), 21, 18, 9, 1);
                self.f_box_963_6(&s_6844, (x_2_10156 + 5), 22, 16, 7, vgf(&([7.0, 10.0, 49.0]), (((i_6848 as f64) / 2.0) % 3.0)));
                self.f_box_963_6(&s_6844, (x_2_10156 + 5), 26, 9, 3, vgf(&([13.0, 16.0, 17.0]), (((i_6848 as f64) / 2.0) % 3.0)));
                self.f_box_963_6(&s_6844, (x_2_10156 + 14), 23, 4, 2, (24.0 + (((i_6848 as f64) / 2.0) % 3.0)));
                self.f_box_963_5(&s_6844, (x_2_10156 + 5), 41, 15, 2, 38);
            }
            self.f_box_963_5(&s_6844, (x_2_10156 + 24), (q_3_10160 + 5), 1, 3, 3);
            self.f_box_963_5(&s_6844, (x_2_10156 + 22), (q_3_10160 + 8), 5, 2, 46);
            i_6848 = i_6848 + 1;
        }
        s_2_10154 = { let a_ = self.f_strip_960_4(self.g_HALL_6464.w_.get(), 0, 64); self.g_LH_6434.set(a_.clone()); a_ };;
        w_2_10155 = self.g_HALL_6464.w_.get();;
        y_3_10165 = 0;;
        'l6: while (y_3_10165 < 64) {
            x_3_10157 = 0;;
            'l7: while ((x_3_10157 as f64) < w_2_10155) {
                q_5_10162 = 0;;
                i_2_10177 = 0;;
                'l8: while (i_2_10177 < 3) {
                    j_5_10171 = ((x_3_10157 - (39 + (i_2_10177 * 73)))).abs();;
                    k_5_10176 = (if (y_3_10165 < 26) { (31.0 - m::max(0.0, (5.0 - m::sqrt(m::max(0.0, (25.0 - m::sq(((26 - y_3_10165) as f64)))))))) } else { 31.0 });;
                    if (((y_3_10165 > 20) && (y_3_10165 < 54)) && ((j_5_10171 as f64) < k_5_10176)) {
                        q_5_10162 = (if (((j_5_10171 as f64) > (k_5_10176 - 2.0)) || (y_3_10165 < 23)) { 1 } else { 2 });;
                    }
                    i_2_10177 = i_2_10177 + 1;
                }
                self.f_put_961_9(&s_2_10154, x_3_10157, y_3_10165, (if (q_5_10162 == 2) { 0 } else { (if (q_5_10162 == 1) { 34 } else { (if (y_3_10165 > 55) { 28 } else { (if ((y_3_10165 == 54) || (y_3_10165 == 55)) { 27 } else { (if (y_3_10165 == 19) { 11 } else { (if (y_3_10165 == 20) { 12 } else { (if (y_3_10165 == 8) { 11 } else { (if (y_3_10165 == 9) { 12 } else { (if (y_3_10165 < 8) { (if (((((x_3_10157 % 12) < 9) && ((x_3_10157 % 12) > 1)) && (y_3_10165 > 1)) && (y_3_10165 < 7)) { self.f_winv_965_0(i64f(m::floor(((x_3_10157 as f64) / 12.0))), 5) } else { 4 }) } else { (if ((((y_3_10165 > 11) && (y_3_10165 < 17)) && ((x_3_10157 % 12) > 1)) && ((x_3_10157 % 12) < 9)) { self.f_winv_965_0(i64f(m::floor(((x_3_10157 as f64) / 12.0))), 2) } else { (if (x_3_10157 < 40) { 5 } else { 4 }) }) }) }) }) }) }) }) }) }) }));
                x_3_10157 = x_3_10157 + 1;
            }
            y_3_10165 = y_3_10165 + 1;
        }
        x_4_10158 = 0;;
        'l9: while ((x_4_10158 as f64) < w_2_10155) {
            i_3_10178 = 0;;
            'l10: while (i_3_10178 < 2) {
                y_4_10166 = (if (i_3_10178 != 0) { 18 } else { 7 });;
                q_6_10163 = self.f_n1_949_0(((x_4_10158 as f64) / 3.1), (90 + i_3_10178));;
                if (q_6_10163 > 0.35) {
                    self.f_put_961_9(&s_2_10154, x_4_10158, y_4_10166, 14);
                    if (q_6_10163 > 0.6) {
                        self.f_put_961_9(&s_2_10154, x_4_10158, (y_4_10166 - 1), (if (self.f_hsh_938_0((x_4_10158 * 3)) > 0.8) { 16 } else { 13 }));
                    }
                    if (q_6_10163 > 0.5) {
                        j_6_10172 = 0;;
                        'l11: while ((j_6_10172 as f64) < (5.0 * self.f_hsh_938_1(((x_4_10158 as f64) * 1.9)))) {
                            self.f_put_961_9(&s_2_10154, x_4_10158, ((y_4_10166 + 3) + j_6_10172), (if ((i32i(j_6_10172) & i32i(1)) != 0) { 14 } else { 15 }));
                            j_6_10172 = j_6_10172 + 1;
                        }
                    }
                }
                i_3_10178 = i_3_10178 + 1;
            }
            x_4_10158 = x_4_10158 + 1;
        }
        y_5_10167 = 0;;
        'l12: while (y_5_10167 < 64) {
            if (self.f_got_962_3(&s_2_10154, 0, (y_5_10167 as f64)) != 0) {
                self.f_put_961_9(&s_2_10154, 0, y_5_10167, 41);
            }
            if (self.f_got_962_4(&s_2_10154, (w_2_10155 - 1.0), (y_5_10167 as f64)) != 0) {
                self.f_put_961_11(&s_2_10154, (w_2_10155 - 1.0), y_5_10167, 42);
            }
            y_5_10167 = y_5_10167 + 1;
        }
    }

    fn f_build_972(&self) {
        let mut i_6760: i64 = 0;
        let mut j_6761: i64 = 0;
        let mut k_6762: i64 = 0;
        let mut x_6763: i64 = 0;
        let mut y_6764: i64 = 0;
        let mut q_6765: i64 = 0;
        let mut e_6766: i64 = 0;
        let mut s_6767: R<S10> = <R<S10>>::u();
        let mut w_6768: i64 = 0;
        let mut s_2_10060: R<S11> = <R<S11>>::u();
        let mut x_2_10061: i64 = 0;
        let mut x_3_10062: i64 = 0;
        let mut x_4_10063: i64 = 0;
        let mut x_5_10064: f64 = f64::NAN;
        let mut x_6_10065: f64 = f64::NAN;
        let mut x_7_10066: i64 = 0;
        let mut y_3_10068: i64 = 0;
        let mut y_4_10069: i64 = 0;
        let mut y_5_10070: i64 = 0;
        let mut y_6_10071: f64 = f64::NAN;
        let mut y_7_10072: f64 = f64::NAN;
        let mut y_8_10073: i64 = 0;
        let mut y_9_10074: i64 = 0;
        let mut y_10_10075: i64 = 0;
        let mut j_3_10077: i64 = 0;
        let mut j_4_10078: i64 = 0;
        let mut i_3_10080: i64 = 0;
        let mut i_4_10081: i64 = 0;
        let mut i_5_10082: i64 = 0;
        let mut i_6_10083: i64 = 0;
        let mut k_3_10088: i64 = 0;
        self.g_TRE_6435.set(Arr::<[f64; 5]>::of(vec![]));;
        self.g_FAL_6436.set(Arr::<[f64; 4]>::of(vec![]));;
        self.g_VIN_6437.set(Arr::<[f64; 5]>::of(vec![]));;
        self.g_MIL_6438.set(Arr::<[f64; 5]>::of(vec![]));;
        self.g_ROD_6439.set(Arr::<[f64; 3]>::of(vec![]));;
        s_6767 = { let a_ = self.f_strip_960_0(360, 6, 26); self.g_L0_6428.set(a_.clone()); a_ };;
        x_6763 = 0;;
        'l1: while (x_6763 < 360) {
            y_6764 = i64f(m::round((23.4 - ((3.6 * self.f_n1_949_0(((x_6763 as f64) / 22.5), 61)) * self.f_n1_949_0(((x_6763 as f64) / 9.0), 62)))));;
            j_6761 = y_6764;;
            'l2: while (j_6761 < 25) {
                self.f_put_961_0(&s_6767, x_6763, j_6761, 14);
                j_6761 = j_6761 + 1;
            }
            x_6763 = x_6763 + 1;
        }
        x_2_10061 = 0;;
        'l3: while (x_2_10061 < 360) {
            i_6760 = (x_2_10061 % 72);;
            w_6768 = (3 + i64f(m::floor((self.f_hsh_938_1(((x_2_10061 as f64) * 1.7)) * 4.0))));;
            q_6765 = (if ((i_6760 > 34) || (i_6760 < 22)) { 1 } else { 0 });;
            e_6766 = (if (q_6765 != 0) { (3 + i64f(m::floor((self.f_hsh_938_1(((x_2_10061 as f64) * 3.1)) * 3.0)))) } else { (5 + i64f(m::floor((self.f_hsh_938_1(((x_2_10061 as f64) * 3.1)) * 7.0)))) });;
            if (self.f_hsh_938_1(((x_2_10061 as f64) * 5.3)) > (if (q_6765 != 0) { 0.35 } else { 0.12 })) {
                y_3_10068 = (24 - e_6766);;
                'l4: while (y_3_10068 < 25) {
                    k_6762 = 0;;
                    'l5: while (k_6762 < w_6768) {
                        self.f_put_961_0(&s_6767, (x_2_10061 + k_6762), y_3_10068, (if (y_3_10068 == (24 - e_6766)) { 11 } else { (if (k_6762 == (w_6768 - 1)) { 42 } else { (if (k_6762 == 0) { 50 } else { (if (((((y_3_10068 + e_6766) % 2) != 0) && ((k_6762 % 2) != 0)) && (self.f_hsh_938_0(((k_6762 + (y_3_10068 * 3)) + x_2_10061)) > 0.3)) { self.f_winv_965_0((x_2_10061 + k_6762), y_3_10068) } else { 51 }) }) }) }));
                        k_6762 = k_6762 + 1;
                    }
                    y_3_10068 = y_3_10068 + 1;
                }
            }
            x_2_10061 = (x_2_10061 + (w_6768 + (if (self.f_hsh_938_1(((x_2_10061 as f64) * 7.9)) > 0.6) { 2 } else { 0 })));;
        }
        k_3_10088 = 0;;
        'l6: while (k_3_10088 < 5) {
            x_3_10062 = ((k_3_10088 * 72) + 28);;
            y_4_10069 = 12;;
            'l7: while (y_4_10069 < 25) {
                self.f_box_963_0(&s_6767, (x_3_10062 - (if (y_4_10069 > 19) { 2 } else { (if (y_4_10069 > 15) { 1 } else { 0 }) })), y_4_10069, (if (y_4_10069 > 19) { 5 } else { (if (y_4_10069 > 15) { 3 } else { 1 }) }), 1, (if (y_4_10069 < 14) { 34 } else { (if (((i32i(y_4_10069) & i32i(1)) != 0) && (y_4_10069 > 16)) { self.f_winv_965_0(k_3_10088, y_4_10069) } else { 51 }) }));
                y_4_10069 = y_4_10069 + 1;
            }
            self.f_put_961_0(&s_6767, (x_3_10062 - 1), 16, 11);
            self.f_put_961_0(&s_6767, (x_3_10062 + 1), 16, 11);
            let _ = self.g_ROD_6439.r().push([0.0, (x_3_10062 as f64), 12.0]);
            k_3_10088 = k_3_10088 + 1;
        }
        s_2_10060 = { let a_ = self.f_strip_960_1(600, 2, 34); self.g_L1_6429.set(a_.clone()); a_ };;
        x_4_10063 = 0;;
        'l8: while (x_4_10063 < 600) {
            i_3_10080 = (x_4_10063 % 120);;
            if ((i_3_10080 > 4) && (i_3_10080 < 72)) {
                y_5_10070 = (if ((i_3_10080 < 10) || (i_3_10080 > 66)) { 29 } else { 28 });;
                j_3_10077 = y_5_10070;;
                'l9: while (j_3_10077 < 31) {
                    self.f_put_961_1(&s_2_10060, x_4_10063, j_3_10077, (if (j_3_10077 == 30) { 28 } else { 27 }));
                    j_3_10077 = j_3_10077 + 1;
                }
            }
            x_4_10063 = x_4_10063 + 1;
        }
        (Arr::<Arr<[f64; 4]>>::of(vec![Arr::<[f64; 4]>::of(vec![[10.0, 10.0, 9.0, 0.0], [22.0, 8.0, 14.0, 3.0], [32.0, 12.0, 6.0, 1.0], [47.0, 9.0, 15.0, 2.0]]), Arr::<[f64; 4]>::of(vec![[9.0, 12.0, 13.0, 1.0], [24.0, 9.0, 5.0, 2.0], [36.0, 9.0, 17.0, 3.0], [49.0, 11.0, 10.0, 0.0]]), Arr::<[f64; 4]>::of(vec![[12.0, 11.0, 7.0, 2.0], [27.0, 9.0, 16.0, 0.0], [40.0, 10.0, 11.0, 3.0], [54.0, 8.0, 17.0, 1.0]]), Arr::<[f64; 4]>::of(vec![[8.0, 9.0, 15.0, 3.0], [20.0, 12.0, 8.0, 0.0], [35.0, 8.0, 12.0, 1.0], [46.0, 13.0, 16.0, 2.0]]), Arr::<[f64; 4]>::of(vec![[11.0, 9.0, 12.0, 1.0], [23.0, 10.0, 7.0, 3.0], [37.0, 11.0, 14.0, 2.0], [51.0, 9.0, 9.0, 0.0]])])).for_each(|b0_: Arr<[f64; 4]>, b1_: i64| { let mut d_6769: Arr<[f64; 4]> = b0_; let mut n_6770: i64 = b1_;         d_6769.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut b_6771: [f64; 4] = b0_; let mut m_6772: i64 = b1_;         x_5_10064 = (((n_6770 * 120) as f64) + b_6771[0]);;
        if (b_6771[3] == 0.0) {
            self.f_garden_967(&s_2_10060, x_5_10064, b_6771[1], b_6771[2], 29, 1, 5, (n_6770 + m_6772));
        } else {
            if (b_6771[3] == 1.0) {
                self.f_glassy_968(&s_2_10060, x_5_10064, b_6771[1], b_6771[2], 29, (i32i(n_6770) & i32i(1)), 3, ((n_6770 * 3) + m_6772));
            } else {
                if (b_6771[3] == 2.0) {
                    self.f_box_963_1(&s_2_10060, x_5_10064, b_6771[2], b_6771[1], (29.0 - b_6771[2]), 49);
                    y_6_10071 = (b_6771[2] + 2.0);;
                    'l10: while (y_6_10071 < 27.0) {
                        i_4_10081 = 1;;
                        'l11: while ((i_4_10081 as f64) < (b_6771[1] - 1.0)) {
                            self.f_put_961_3(&s_2_10060, (x_5_10064 + (i_4_10081 as f64)), y_6_10071, self.f_winv_965_1((i_4_10081 + n_6770), y_6_10071));
                            i_4_10081 = (i_4_10081 + 2);;
                        }
                        y_6_10071 = (y_6_10071 + 3.0);;
                    }
                    self.f_hrow_964_0(&s_2_10060, (x_5_10064 - 1.0), b_6771[2], (b_6771[1] + 2.0), 11);
                    self.f_edge_969_0(&s_2_10060, x_5_10064, b_6771[1], b_6771[2], 29);
                    self.f_leafy_966_0(&s_2_10060, (x_5_10064 + 1.0), (b_6771[2] - 1.0), (b_6771[1] - 2.0), 3, (n_6770 + m_6772), 0);
                } else {
                    self.f_box_963_1(&s_2_10060, x_5_10064, b_6771[2], b_6771[1], (29.0 - b_6771[2]), 4);
                    y_7_10072 = (b_6771[2] + 2.0);;
                    'l12: while (y_7_10072 < 27.0) {
                        i_5_10082 = 1;;
                        'l13: while ((i_5_10082 as f64) < (b_6771[1] - 1.0)) {
                            self.f_put_961_3(&s_2_10060, (x_5_10064 + (i_5_10082 as f64)), y_7_10072, self.f_winv_965_1((i_5_10082 + m_6772), y_7_10072));
                            self.f_put_961_3(&s_2_10060, ((x_5_10064 + (i_5_10082 as f64)) + 1.0), y_7_10072, self.f_winv_965_1((i_5_10082 + m_6772), y_7_10072));
                            i_5_10082 = (i_5_10082 + 3);;
                        }
                        y_7_10072 = (y_7_10072 + 3.0);;
                    }
                    self.f_hrow_964_0(&s_2_10060, x_5_10064, b_6771[2], b_6771[1], 11);
                    self.f_edge_969_0(&s_2_10060, x_5_10064, b_6771[1], b_6771[2], 29);
                }
            }
        }
        if ((m_6772 == 1) || (m_6772 == 2)) {
            self.f_neonv_971(&s_2_10060, (x_5_10064 + (if (m_6772 == 1) { 1.0 } else { (b_6771[1] - 2.0) })), (b_6771[2] + 2.0), 28, (24 + ((n_6770 + m_6772) % 3)));
        }
 });
        self.f_leafy_966_1(&s_2_10060, ((n_6770 * 120) + 58), 28, 14, 5, (n_6770 + 40), 0);
        self.f_leafy_966_1(&s_2_10060, ((n_6770 * 120) + 4), 28, 9, 4, (n_6770 + 50), 0);
 });
        (Arr::<[f64; 2]>::of(vec![[((24 + 120) as f64), 5.0], [((12 + 240) as f64), 7.0], [((20 + 360) as f64), 8.0], [((23 + 480) as f64), 7.0], [32.0, 6.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut b_6773: [f64; 2] = b0_;         x_6_10065 = (b_6773[0] + 4.0);;
        y_8_10073 = 2;;
        'l14: while ((y_8_10073 as f64) < b_6773[1]) {
            self.f_put_961_4(&s_2_10060, x_6_10065, y_8_10073, 34);
            y_8_10073 = y_8_10073 + 1;
        }
        let _ = self.g_ROD_6439.r().push([1.0, x_6_10065, 2.0]);
 });
        (Arr::<[f64; 4]>::of(vec![[1.0, 3.0, 10.0, 8.0], [1.0, 124.0, 12.0, 7.0], [1.0, 242.0, 10.0, 8.0], [1.0, 364.0, 13.0, 7.0], [1.0, 483.0, 11.0, 8.0], [1.0, 44.0, 7.0, 6.0], [1.0, 283.0, 9.0, 7.0], [1.0, 527.0, 8.0, 6.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut m_6774: [f64; 4] = b0_; let mut i_6775: i64 = b1_;         let _ = self.g_MIL_6438.r().push([m_6774[0], m_6774[1], m_6774[2], m_6774[3], ((i_6775 as f64) * 0.7)]);
 });
        x_7_10066 = 426;;
        'l15: while (x_7_10066 < 486) {
            self.f_put_961_1(&s_2_10060, x_7_10066, 26, 34);
            self.f_put_961_1(&s_2_10060, x_7_10066, 27, 35);
            if ((x_7_10066 % 9) == 0) {
                self.f_put_961_1(&s_2_10060, x_7_10066, 28, 35);
            }
            x_7_10066 = x_7_10066 + 1;
        }
        Arr::of([440.0, 470.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut p_6776: f64 = b0_;         y_9_10074 = 18;;
        'l16: while (y_9_10074 < 31) {
            self.f_put_961_4(&s_2_10060, p_6776, y_9_10074, (if (y_9_10074 < 26) { 34 } else { 35 }));
            y_9_10074 = y_9_10074 + 1;
        }
        i_6_10083 = 7;;
        'l17: while (i_6_10083 < 15) {
            j_4_10078 = 0;;
            'l18: while (j_4_10078 <= i_6_10083) {
                y_10_10075 = (19 + i64f(m::round((((j_4_10078 * 7) as f64) / (i_6_10083 as f64)))));;
                if (y_10_10075 < 26) {
                    self.f_put_961_4(&s_2_10060, (p_6776 - (j_4_10078 as f64)), y_10_10075, 35);
                    self.f_put_961_4(&s_2_10060, (p_6776 + (j_4_10078 as f64)), y_10_10075, 35);
                }
                j_4_10078 = j_4_10078 + 1;
            }
            i_6_10083 = (i_6_10083 + 7);;
        }
 });
        self.f_near_978();
        self.f_under_988();
        self.f_halls_990();
    }

    fn f_fresh_1040(&self, pg_7334: Sym, hr_7335: f64) -> R<S5> {
        let mut s_7336: R<S5> = <R<S5>>::u();
        let mut i_7337: i64 = 0;
        let mut i_2_10482: i64 = 0;
        s_7336 = { let t0: R<S17> = R::new(S17 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S18> = R::new(S18 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9]); let t3: Sym = pg_7334; let t4: f64 = 99.0; let t5: f64 = (vgf(&self.g_OPEN_6387.dg(pg_7334), hr_7335) + 0.001); let t6: f64 = 1e-9; let t7: f64 = (self.g_SC_6385.dg(pg_7334).v_.get() + 1e-9); let t8: f64 = 1e-9; let t9: f64 = 0.0; let t10: f64 = 1e-9; let t11: f64 = -1.0; let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: Ta<f64> = Ta::<f64>::new((self.g_CN_6482.len() as f64)); let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 0.0; let t18: f64 = 1e-9; let t19: f64 = 2.5; let t20: f64 = 1e-9; let t21: f64 = 0.0; let t22: f64 = 60.01; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 1e-9; let t31: f64 = 1e-9; let t32: f64 = 1e-9; let t33: f64 = 1e-9; let t34: f64 = 0.3; let t35: f64 = 150.01; let t36: f64 = 1e-9; let t37: f64 = (-90.01); let t38: f64 = 0.0; let t39: f64 = 3.01; let t40: Ta<f64> = Ta::<f64>::new(4.0); let t41: Arr<Ta<f64>> = Arr::<Ta<f64>>::of(vec![]); R::new(S5 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), m_: JC::new(t14), dk_: JC::new(t40), PB_: JC::new(t41), sfr_: JC::new(<R<S21>>::u()) }) };
        i_7337 = 0;;
        'l1: while (i_7337 < 12) {
            { let t42 = s_7336.w_.get(); let t43 = self.g_PN_6386.get(i_7337); let t44 = { let t45 = s_7336.pr_.get(); let t46 = self.g_PN_6386.get(i_7337); let t47 = (if (self.g_PN_6386.get(i_7337) == pg_7334) { 1.0 } else { 1e-9 }); t45.ds(t46, t47); t47 }; t42.ds(t43, t44); };
            i_7337 = i_7337 + 1;
        }
        s_7336.h_.r().setf(hr_7335, 1.0);;
        i_2_10482 = 0;;
        'l2: while (i_2_10482 < self.g_CN_6482.len()) {
            { let t48 = s_7336.m_.get(); let t49 = i_2_10482; let t50 = (if (self.st.replace(self.g_CN_6482.get(i_2_10482), "2", "") == pg_7334) { (self.g_CLOUD_6475.dg(self.g_CN_6482.get(i_2_10482))).x_.get() } else { 132.0 }); t48.set(t49, t50); };
            i_2_10482 = i_2_10482 + 1;
        }
        if (pg_7334 == Sym(132)) {
            s_7336.d[3].set(1e-9);;
        }
        if ((pg_7334 == Sym(130)) || (pg_7334 == Sym(133))) {
            s_7336.d[30].set(74.01);;
        }
        return s_7336.clone();
    }

    fn f_clamp_936_1(&self, v_6541: f64, a_6542: f64, b_6543: f64) -> f64 {
        return (if (v_6541 < a_6542) { a_6542 } else { (if (v_6541 > b_6543) { b_6543 } else { v_6541 }) });
    }

    fn f_sm_948(&self, q_6635: f64) -> f64 {
        let mut q_2_10030: f64 = f64::NAN;
        q_2_10030 = self.f_clamp_936_1(q_6635, 0.0, 1.0);;
        return ((q_2_10030 * q_2_10030) * (3.0 - (2.0 * q_2_10030)));
    }

    fn f_go_1041_0(&self, k_7338: Sym, to_7339: f64, up_7340: i64, dn_7341: i64, dly_7342: i64, first_7343: bool) -> f64 {
        if first_7343 {
            self.g_S_6391.r().ds(k_7338, to_7339);;
        } else {
            if (self.g_S_6391.r().dg(k_7338) < to_7339) {
                if (self.g_S_6391.r().d[0].get() > (dly_7342 as f64)) {
                    self.g_S_6391.r().ds(k_7338, m::min(to_7339, (self.g_S_6391.r().dg(k_7338) + (self.g_dt_6393.get() / (up_7340 as f64)))));;
                }
            } else {
                self.g_S_6391.r().ds(k_7338, m::max(to_7339, (self.g_S_6391.r().dg(k_7338) - (self.g_dt_6393.get() / (dn_7341 as f64)))));;
            }
        }
        return self.g_S_6391.r().dg(k_7338);
    }

    fn f_weather_1042(&self, pg_7344: Sym, hr_7345: f64, first_7346: bool) {
        let l_g_HW_6420 = self.g_HW_6420.sl();
        let mut i_7347: i64 = 0;
        let mut n_7348: Sym = Sym(0);
        let mut q_7349: f64 = f64::NAN;
        let mut sum_7350: f64 = f64::NAN;
        let mut q_2_10483: f64 = f64::NAN;
        let mut q_3_10484: f64 = f64::NAN;
        let mut i_2_10485: i64 = 0;
        let mut i_3_10486: i64 = 0;
        sum_7350 = 1e-9;
        if (self.g_S_6391.r().pg_.get() != pg_7344) {
            if ((((self.g_S_6391.r().pg_.get() == Sym(134)) || (self.g_S_6391.r().pg_.get() == Sym(135))) && (self.g_S_6391.r().d[0].get() > 6.0)) && ((pg_7344 == Sym(130)) || (pg_7344 == Sym(136)))) {
                self.g_S_6391.r().d[12].set(1.0);;
                self.g_S_6391.r().d[13].set(1e-9);;
            } else {
                if ((pg_7344 != Sym(130)) && (pg_7344 != Sym(136))) {
                    self.g_S_6391.r().d[12].set(0.0);;
                }
            }
            self.g_S_6391.r().pg_.set(pg_7344);;
            self.g_S_6391.r().d[0].set(1e-9);;
        }
        { let t0 = self.g_S_6391.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6393.get()); t0.d[0].set(t2);  };
        self.g_w1_6394.set(self.g_S_6391.r().w_.get());;
        self.g_pr_6395.set(self.g_S_6391.r().pr_.get());;
        q_7349 = (self.g_dt_6393.get() / 10.0);;
        i_7347 = 0;;
        'l1: while (i_7347 < 12) {
            n_7348 = self.g_PN_6386.get(i_7347);;
            self.g_w1_6394.r().ds(n_7348, (if (n_7348 == pg_7344) { m::min(1.0, (self.g_w1_6394.r().dg(n_7348) + q_7349)) } else { m::max(0.0, (self.g_w1_6394.r().dg(n_7348) - q_7349)) }));;
            sum_7350 = (sum_7350 + self.g_w1_6394.r().dg(n_7348));;
            self.g_pr_6395.r().ds(n_7348, (if (n_7348 == pg_7344) { (if (self.g_S_6391.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6395.r().dg(n_7348) + (self.g_dt_6393.get() / 8.0))) } else { self.g_pr_6395.r().dg(n_7348) }) } else { m::max(0.0, (self.g_pr_6395.r().dg(n_7348) - (self.g_dt_6393.get() / 6.0))) }));;
            i_7347 = i_7347 + 1;
        }
        i_2_10485 = 0;;
        'l2: while (i_2_10485 < 12) {
            { let t3 = self.g_w1_6394.get(); let t4 = self.g_PN_6386.get(i_2_10485); let t5 = t3.dg(t4); let t6 = (t5 / sum_7350); t3.ds(t4, t6);  };
            i_2_10485 = i_2_10485 + 1;
        }
        i_3_10486 = 0;;
        'l3: while (i_3_10486 < 3) {
            { let t7 = (self.g_S_6391.r().h_.get()); let t8 = i_3_10486; let t9 = self.f_clamp_936_0((self.g_S_6391.r().h_.r().get(i_3_10486) + ((if ((i_3_10486 as f64) == hr_7345) { self.g_dt_6393.get() } else { (-self.g_dt_6393.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10486 = i_3_10486 + 1;
        }
        q_2_10483 = ((self.g_S_6391.r().h_.r().get(0) + self.g_S_6391.r().h_.r().get(1)) + self.g_S_6391.r().h_.r().get(2));;
        self.g_D_6388.set(self.f_sm_948((self.g_S_6391.r().h_.r().get(0) / q_2_10483)));;
        self.g_U_6389.set(self.f_sm_948((self.g_S_6391.r().h_.r().get(1) / q_2_10483)));;
        self.g_N_6390.set(self.f_sm_948((self.g_S_6391.r().h_.r().get(2) / q_2_10483)));;
        q_3_10484 = ((self.g_D_6388.get() + self.g_U_6389.get()) + self.g_N_6390.get());;
        {  let t10 = { let a_ = (self.g_D_6388.get() / q_3_10484); self.g_D_6388.set(a_); a_ }; l_g_HW_6420.set(0, t10); };
        {  let t11 = { let a_ = (self.g_U_6389.get() / q_3_10484); self.g_U_6389.set(a_); a_ }; l_g_HW_6420.set(1, t11); };
        {  let t12 = { let a_ = (self.g_N_6390.get() / q_3_10484); self.g_N_6390.set(a_); a_ }; l_g_HW_6420.set(2, t12); };
        self.g_cv_6412.set(self.f_go_1041_0(Sym(137), ((if (pg_7344 == Sym(138)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7346));;
        self.g_slu_6413.set(self.f_go_1041_0(Sym(139), ((if (pg_7344 == Sym(140)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7346));;
        self.g_fld_6414.set(self.f_go_1041_0(Sym(141), (if (pg_7344 == Sym(135)) { 1.0 } else { (if (pg_7344 == Sym(142)) { 0.3 } else { 0.0 }) }), 14, 13, 4, first_7346));;
        self.g_wet_6415.set(self.f_go_1041_0(Sym(143), { let t13 = self.g_WETS_6534.dg(pg_7344); if tr(t13) { t13 } else { 0.0 } }, 10, 15, 4, first_7346));;
        let _ = self.f_go_1041_0(Sym(144), ((if (pg_7344 == Sym(145)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7346);
        let _ = self.f_go_1041_0(Sym(146), (if (pg_7344 == Sym(135)) { 1.0 } else { (if (pg_7344 == Sym(134)) { 0.25 } else { (if (pg_7344 == Sym(142)) { 0.5 } else { 0.0 }) }) }), 12, 12, 5, first_7346);
        let _ = self.f_go_1041_0(Sym(147), ((if ((((pg_7344 == Sym(130)) || (pg_7344 == Sym(136))) || (pg_7344 == Sym(133))) || (pg_7344 == Sym(131))) { 1 } else { 0 }) as f64), 6, 5, 3, first_7346);
        let _ = self.f_go_1041_0(Sym(148), ((if re_test("clear|partly|cloudy|fog|rain", &self.st.str(pg_7344)) { 1 } else { 0 }) as f64), 6, 5, 2, first_7346);
        let _ = self.f_go_1041_0(Sym(149), (if (pg_7344 == Sym(140)) { 0.6 } else { 0.0 }), 12, 12, 5, first_7346);
        let _ = self.f_go_1041_0(Sym(150), ((if (pg_7344 == Sym(133)) { 1 } else { 0 }) as f64), 6, 5, 4, first_7346);
    }

    fn f_mixw_953(&self, f_6648: u16) -> f64 {
        let mut r_6649: f64 = f64::NAN;
        let mut i_6650: i64 = 0;
        let mut v_6651: f64 = f64::NAN;
        r_6649 = 1e-9;
        i_6650 = 0;;
        'l1: while (i_6650 < 12) {
            if tr({ let a_ = self.g_w1_6394.r().dg(self.g_PN_6386.get(i_6650)); v_6651 = a_; a_ }) {
                r_6649 = (r_6649 + (self.call0(f_6648, &(self.g_SC_6385.dg(self.g_PN_6386.get(i_6650)))) * v_6651));;
            }
            i_6650 = i_6650 + 1;
        }
        return r_6649;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_954(&self, f_6652: &FnV<dyn Fn(&W, &R<S20>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let l_g_HW_6420 = self.g_HW_6420.sl();
        let mut r_6653: f64 = f64::NAN;
        let mut g_6654: f64 = f64::NAN;
        let mut b_6655: f64 = f64::NAN;
        let mut i_6656: i64 = 0;
        let mut j_6657: i64 = 0;
        let mut v_6658: f64 = f64::NAN;
        let mut e_6659: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6660: f64 = f64::NAN;
        let mut c_6661: Arr<f64> = <Arr<f64>>::u();
        r_6653 = 1e-7;
        g_6654 = 1e-7;
        b_6655 = 1e-7;
        i_6656 = 0;;
        'l1: while (i_6656 < 12) {
            if tr({ let a_ = self.g_w1_6394.r().dg(self.g_PN_6386.get(i_6656)); v_6658 = a_; a_ }) {
                e_6659 = (f_6652.f())(self, &(self.g_SC_6385.dg(self.g_PN_6386.get(i_6656))));;
                j_6657 = 0;;
                'l2: while (j_6657 < 3) {
                    if tr({ let a_ = (l_g_HW_6420.get(j_6657) * v_6658); q_6660 = a_; a_ }) {
                        c_6661 = self.f_C_1(&e_6659.get(j_6657));
                        r_6653 = (r_6653 + (c_6661.get(0) * q_6660));;
                        g_6654 = (g_6654 + (c_6661.get(1) * q_6660));;
                        b_6655 = (b_6655 + (c_6661.get(2) * q_6660));;
                    }
                    j_6657 = j_6657 + 1;
                }
            }
            i_6656 = i_6656 + 1;
        }
        return Arr::<f64>::of(vec![r_6653, g_6654, b_6655]);
    }

    fn f_mix_939(&self, a_6548: &Arr<f64>, b_6549: &Arr<f64>, t_6550: f64) -> Arr<f64> {
        let mut a_6548 = a_6548.clone();
        let mut b_6549 = b_6549.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6548.get(0) + ((b_6549.get(0) - a_6548.get(0)) * t_6550)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6548.get(1) + ((b_6549.get(1) - a_6548.get(1)) * t_6550)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6548.get(2) + ((b_6549.get(2) - a_6548.get(2)) * t_6550)) + 0.5)) | i32i(0)) as f64)]);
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

    fn f_make_595(&self, c_3777: &R<S25>) -> R<S21> {
        let mut f_3778: R<S21> = <R<S21>>::u();
        f_3778 = R::new(S21 { m_: JC::new(<R<S26>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(154)) { 1.0 } else { (if (c_3777.size_.get() == Sym(155)) { 0.66 } else { (if (c_3777.size_.get() == Sym(152)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8668: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8668 = (K_3783 - 1);;
        'l2: while (i_2_8668 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8668) * ((i_2_8668 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8668);;
            o_3795.set(i_2_8668, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8668 = i_2_8668 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(156) } };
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
        let mut j_2_8652: i64 = 0;
        let mut f_2_8653: f64 = f64::NAN;
        let mut g_2_8654: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8653 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8654 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8652 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8653)) + (l_g_NZ_3703.get((a_3745 + j_2_8652)) * f_2_8653)) * (1.0 - g_2_8654)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8653)) + (l_g_NZ_3703.get((b_3746 + j_2_8652)) * f_2_8653)) * g_2_8654));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S21>) {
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
        let mut m_3824: R<S26> = <R<S26>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8671: i64 = 0;
        let mut y_3_8672: i64 = 0;
        let mut y_4_8673: i64 = 0;
        let mut y_5_8674: i64 = 0;
        let mut y_6_8675: i64 = 0;
        let mut x_3_8677: i64 = 0;
        let mut x_4_8678: i64 = 0;
        let mut x_5_8679: i64 = 0;
        let mut d_3_8681: f64 = f64::NAN;
        let mut c_3_8683: i64 = 0;
        let mut c_4_8684: i64 = 0;
        let mut c_5_8685: i64 = 0;
        let mut b_3_8687: f64 = f64::NAN;
        let mut a_3_8689: f64 = f64::NAN;
        let mut a_4_8690: f64 = f64::NAN;
        let mut i_3_8692: i64 = 0;
        let mut i_4_8693: i64 = 0;
        let mut i_5_8694: i64 = 0;
        let mut p_3_8696: i64 = 0;
        let mut p_4_8697: f64 = f64::NAN;
        let mut j_3_8699: i64 = 0;
        let mut j_4_8700: i64 = 0;
        let mut q_3_8702: i64 = 0;
        let mut q_4_8703: f64 = f64::NAN;
        let mut g_3_8705: i64 = 0;
        let mut g_4_8706: f64 = f64::NAN;
        let mut g_5_8707: f64 = f64::NAN;
        let mut g_6_8708: f64 = f64::NAN;
        let mut g_7_8709: f64 = f64::NAN;
        let mut g_8_8710: f64 = f64::NAN;
        let mut e_3_8712: f64 = f64::NAN;
        let mut e_4_8713: R<S27> = <R<S27>>::u();
        let mut hi_3_8716: f64 = f64::NAN;
        let mut lo_3_8718: f64 = f64::NAN;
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
                g_3_8705 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8705, (a_3813 / d_3816));;
                    H_3822.set(g_3_8705, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8705, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8712 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8712 > 1.01) {
            i_3_8692 = 0;;
            'l5: while (i_3_8692 < A_3821.len()) {
                { let t0 = i_3_8692; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8692) - 0.45) * e_3_8712)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8692; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8692) - 0.4) * e_3_8712)), 0, 1); U_3823.set(t2, t3); };
                i_3_8692 = i_3_8692 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S26 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S27>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8677 = 0;;
        'l6: while (x_3_8677 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8677; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8677; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8671 = 0;;
            'l7: while (y_2_8671 < h_3806) {
                if (A_3821.get(((((y_2_8671 + 1) * s_3807) + x_3_8677) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8677) < 0) {
                        m_3824.ty_.r().seti(x_3_8677, y_2_8671);;
                    }
                    m_3824.by_.r().seti(x_3_8677, y_2_8671);;
                }
                y_2_8671 = y_2_8671 + 1;
            }
            x_3_8677 = x_3_8677 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S27>>::of(vec![]));;
        i_4_8693 = 0;;
        'l8: while (i_4_8693 < 2) {
            c_3_8683 = 0;; y_3_8672 = 1;;
            'l9: while (y_3_8672 <= h_3806) {
                if (A_3821.get(((y_3_8672 * s_3807) + (if (i_4_8693 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8683 = c_3_8683 + 1;
                }
                y_3_8672 = y_3_8672 + 1;
            }
            q_3_8702 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8693; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8683 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8683 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8713 = R::new(S27 { p_: JC::new(Ta::<i32>::new(((q_3_8702 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8702 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8702 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8702 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8713.clone());
            d_3_8681 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8693 * 40) as f64));;
            x_4_8678 = 0;;
            'l10: while (x_4_8678 < q_3_8702) {
                u_3802 = (((x_4_8678 as f64) + 0.5) / (q_3_8702 as f64));;
                j_3_8699 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8678 as f64) * 1.35)))));;
                if (i_4_8693 != 0) {
                    j_3_8699 = ((w_3805 - 1) - j_3_8699);;
                }
                g_4_8706 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8689 = self.f_cl_590_2((m::pow(g_4_8706, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8678 as f64) * 0.17) / sx_3803) + d_3_8681), 3.0) * 2.0) + self.f_nz_591(((((x_4_8678 as f64) * 0.45) / sx_3803) + d_3_8681), 9.0))))), 0.05, 1);;
                a_4_8690 = (1.0 - ((1.0 - a_3_8689) * m::min(1.0, ((x_4_8678 as f64) / 3.0))));;
                b_3_8687 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8678 as f64) * 0.09) / sx_3803) + d_3_8681), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8673 = (h_3806 - 1);;
                'l11: while (y_4_8673 >= 0) {
                    if (A_3821.get(((((y_4_8673 + 1) * s_3807) + j_3_8699) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8673 as f64);;
                        }
                        lo_3826 = (y_4_8673 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8673 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8673 = y_4_8673 - 1;
                }
                if ((x_4_8678 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8678 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8713.m_.r().set(x_4_8678, (0.85 * m::min(1.0, (((x_4_8678 + 1) as f64) / 4.0))));;
                y_5_8674 = 0;;
                'l12: while (y_5_8674 < h_3806) {
                    'c12: {
                        g_5_8707 = (b_3_8687 + ((((y_5_8674 as f64) + 0.5) - b_3_8687) / (if ((y_5_8674 as f64) < b_3_8687) { a_4_8690 } else { (0.2 + (0.8 * a_4_8690)) })));;
                        p_3_8696 = i64f(m::floor(g_5_8707));;
                        if (((p_3_8696 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8696 > (-5))) {
                            p_3_8696 = 0;;
                        }
                        c_4_8684 = ((y_5_8674 * q_3_8702) + x_4_8678);;
                        if ((p_3_8696 < 0) || (p_3_8696 >= h_3806)) {
                            e_4_8713.k_.r().seti(c_4_8684, 0);;
                            break 'c12;
                        }
                        e_4_8713.p_.r().seti(c_4_8684, ((p_3_8696 * w_3805) + j_3_8699));;
                        g_6_8708 = ((0.5 + (self.f_nz_591((((((x_4_8678 as f64) * 0.1) / sx_3803) + ((y_5_8674 as f64) * 0.05)) + d_3_8681), ((((y_5_8674 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8678 as f64) * 0.31) / sx_3803) + d_3_8681), ((((y_5_8674 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8713.k_.get(); let t15 = c_4_8684; let t16 = self.f_cl_590_1((((g_6_8708 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8696 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8713.k_.get(); let t18 = c_4_8684; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8678 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8709 = self.f_cl_590_1((((p_3_8696 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8713.v_.get(); let t22 = c_4_8684; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8709)) + (0.4 * self.f_nz_591(((((x_4_8678 as f64) * 0.13) / sx_3803) + d_3_8681), ((((y_5_8674 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8693 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8674 = y_5_8674 + 1;
                }
                x_4_8678 = x_4_8678 + 1;
            }
            i_4_8693 = i_4_8693 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8694 = 0;;
        'l13: while (i_5_8694 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8694)) {
                y_6_8675 = 0;;
                'l14: while (y_6_8675 < h_3806) {
                    'c14: {
                        x_5_8679 = 0;;
                        'l15: while ((x_5_8679 < w_3805) && (A_3821.get((((y_6_8675 + 1) * s_3807) + (if (i_5_8694 != 0) { (w_3805 - x_5_8679) } else { (x_5_8679 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8675 * w_3805) + (if (i_5_8694 != 0) { ((w_3805 - 1) - x_5_8679) } else { x_5_8679 })), 1);;
                            x_5_8679 = x_5_8679 + 1;
                        }
                        if (x_5_8679 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8700 = 0;;
                        'l16: while ((j_4_8700 < 26) && ((x_5_8679 + j_4_8700) < w_3805)) {
                            c_5_8685 = (if (i_5_8694 != 0) { (((w_3805 - 1) - x_5_8679) - j_4_8700) } else { (x_5_8679 + j_4_8700) });;
                            g_8_8710 = ((0.45 + (self.f_nz_591(((((c_5_8685 as f64) * 0.09) / sx_3803) + ((i_5_8694 * 40) as f64)), ((((y_6_8675 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8685 as f64) * 0.3) / sx_3803), ((((y_6_8675 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8675 * w_3805) + c_5_8685); let t26 = m::max(m_3824.F_.r().get(((y_6_8675 * w_3805) + c_5_8685)), (1.0 - self.f_cl_590_1((((j_4_8700 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8710, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8675 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8685 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8675 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8700 = j_4_8700 + 1;
                        }
                    }
                    y_6_8675 = y_6_8675 + 1;
                }
            }
            i_5_8694 = i_5_8694 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8697 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8703 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8697) + (((v3_3801 - 0.5) * q_4_8703) * 0.4)));;
        lo_3_8718 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8716 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8718 = { let a_ = f_3796.rest_.get(); hi_3_8716 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8718, hi_3_8716))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S21>, w_3831: f64, t_3832: f64) -> R<S21> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S26> = <R<S26>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8719: f64 = f64::NAN;
        let mut p_2_8720: i64 = 0;
        let mut p_3_8721: f64 = f64::NAN;
        let mut p_4_8722: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8723: i64 = 0;
        let mut a_3_8724: f64 = f64::NAN;
        let mut u_2_8725: f64 = f64::NAN;
        let mut u_3_8726: f64 = f64::NAN;
        let mut u_4_8727: f64 = f64::NAN;
        let mut i_3_8729: i64 = 0;
        let mut k_3_8731: f64 = f64::NAN;
        let mut k_4_8732: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8719 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8719 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8719) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8719);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8719);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8719 < 0.004)) {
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
        if ((w_2_8719 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8719 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8723 = 0;;
            'l1: while (a_2_8723 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8723 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8720 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8720 > 0) && ((p_2_8720 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8720) - m_3838.ty_.r().geti(p_2_8720)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8723 = a_2_8723 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8721 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8721) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8721) as f64)) + (((m_3838.by_.r().getif(p_3_8721) - m_3838.ty_.r().getif(p_3_8721)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8724 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8722 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8722 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8729 = 0;;
            'l2: while (i_3_8729 < p_4_8722.len()) {
                'c2: {
                    u_2_8725 = (f_3830.ub_.get() - p_4_8722.at(i_3_8729)[0]);;
                    if (u_2_8725 < 0.0) {
                        break 'c2;
                    }
                    u_3_8726 = ((if (u_2_8725 < 0.07) { (u_2_8725 / 0.07) } else { m::exp(((-(u_2_8725 - 0.07)) * 4.2)) }) * p_4_8722.at(i_3_8729)[1]);;
                    if (u_3_8726 >= a_3_8724) {
                        a_3_8724 = u_3_8726;;
                        {  let t16 = ((if (((i_3_8729 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8729) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8729 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8729 = i_3_8729 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8727 = ((f_3830.ub_.get() - p_4_8722.at(1)[0]) - 0.03);;
                k_3_8731 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8727 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8727 < k_3_8731) { 1.0 } else { m::exp(((-(u_4_8727 - k_3_8731)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8732 = (self.f_cl_590_1(((w_2_8719 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8724 < 0.02) { 1e-9 } else { (a_3_8724 * k_4_8732) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8732)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_wrap_950_2(&self, v_6640: f64, n_6641: i64) -> f64 {
        return (((v_6640 % (n_6641 as f64)) + (n_6641 as f64)) % (n_6641 as f64));
    }

    fn f_light_1043(&self) {
        let mut i_7351: i64 = 0;
        let mut q_7352: [f64; 3] = <[f64; 3]>::u();
        let mut sf_7353: R<S21> = <R<S21>>::u();
        let mut i_2_10488: i64 = 0;
        let mut q_3_10490: f64 = f64::NAN;
        let mut q_4_10491: f64 = f64::NAN;
        let mut q_5_10492: f64 = f64::NAN;
        let mut q_6_10493: f64 = f64::NAN;
        self.g_WD_6405.set(self.f_mixw_953(1044));;
        self.g_chop_6416.set(self.f_clamp_936_1(((self.g_WD_6405.get() - 0.38) * 1.45), 0.0, 1.0));;
        self.g_HZ_6401.set(self.f_mixw_953(1045));;
        self.g_SUN_6403.set(self.f_mixw_953(1046));;
        self.g_MOON_6404.set(self.f_mixw_953(1047));;
        self.g_SK_6396.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7358: f64 = b0_;         return self.f_mixc_954(&{ let m_7358 = m_7358.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S20>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S20>| -> Arr<Arr<f64>> { { let mut e_7359: R<S20> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7359.s_.r().at(0).getf(m_7358), e_7359.s_.r().at(1).getf(m_7358), e_7359.s_.r().at(2).getf(m_7358)]);
 } }); FnV::of(r_) });
 }));;
        self.g_WQ_6399.set(self.f_mixc_954(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S20>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S20>| -> Arr<Arr<f64>> { { let mut e_7360: R<S20> = a0_.clone();         return e_7360.q_.get();
 } }); FnV::of(r_) }));;
        self.g_AMB_6397.set(self.f_mixc_954(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S20>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S20>| -> Arr<Arr<f64>> { { let mut e_7361: R<S20> = a0_.clone();         return e_7361.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6398.set(self.f_mixc_954(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S20>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S20>| -> Arr<Arr<f64>> { { let mut e_7362: R<S20> = a0_.clone();         return e_7362.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6400.set(1e-9);;
        i_7351 = 0;;
        'l1: while (i_7351 < 12) {
            q_7352 = (self.g_SC_6385.dg(self.g_PN_6386.get(i_7351))).l_.get();;
            self.g_LMP_6400.set((self.g_LMP_6400.get() + (self.g_w1_6394.r().dg(self.g_PN_6386.get(i_7351)) * (((q_7352[0] * self.g_D_6388.get()) + (q_7352[1] * self.g_U_6389.get())) + (q_7352[2] * self.g_N_6390.get())))));;
            i_7351 = i_7351 + 1;
        }
        self.g_NLIT_6410.set(self.f_clamp_936_1((((self.g_U_6389.get() * 0.75) + (self.g_N_6390.get() * 0.95)) + ((self.g_D_6388.get() * self.g_LMP_6400.get()) * 0.6)), 0.0, 1.0));;
        self.g_NEON_6411.set(self.f_clamp_936_1(((self.g_N_6390.get() + (self.g_U_6389.get() * 0.42)) + ((self.g_D_6388.get() * (self.g_LMP_6400.get() - 0.4)) * 0.5)), 0.0, 1.0));;
        self.g_HZC_6402.set(self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.55));;
        self.g_LC_6406.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6407.set(<NMap<Arr<f64>>>::of());;
        self.g_RIM_6408.set((if (self.g_N_6390.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 232.0, 160.0]), 0.4) }));;
        self.g_RIA_6409.set(m::max((self.g_U_6389.get() * self.g_SUN_6403.get()), ((self.g_N_6390.get() * self.g_MOON_6404.get()) * 0.6)));;
        if ((self.g_S_6391.r().pg_.get() == Sym(142)) || (self.g_S_6391.r().pg_.get() == Sym(132))) {
            { let t0 = self.g_S_6391.get(); let t1 = t0.d[14].get(); let t2 = (t1 - self.g_dt_6393.get()); t0.d[14].set(t2);  };
            if (self.g_S_6391.r().d[14].get() <= 0.0) {
                { let t3 = self.g_S_6391.get(); let t4 = t3.d[16].get(); let n_ = t4 + 1.0; t3.d[16].set(n_);  };
                { let t5 = self.g_S_6391.get(); let t6 = (5.1 + (self.f_hsh_938_1((self.g_S_6391.r().d[16].get() * 7.0)) * 2.0)); t5.d[14].set(t6); };
                self.g_S_6391.r().d[15].set(0.95);;
            }
        }
        self.g_S_6391.r().d[15].set(m::max(0.0, (self.g_S_6391.r().d[15].get() - self.g_dt_6393.get())));;
        q_3_10490 = (if (self.g_S_6391.r().d[15].get() > 0.6) { ((0.95 - self.g_S_6391.r().d[15].get()) / 0.35) } else { (self.g_S_6391.r().d[15].get() / 0.6) });;
        self.g_fl_6417.set((self.f_sm_948(q_3_10490) * (self.g_w1_6394.r().d[0].get() * 0.5)));;
        sf_7353 = { let t7 = self.g_S_6391.r().sfr_.get(); if t7.some() { t7 } else { { let t8 = self.g_S_6391.get(); let t9 = self.f_make_595(&R::new(S25 { id_: Cell::new(Sym(151)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(25.0), top_: Cell::new(2.0), base_: Cell::new(18.0), ground_: Cell::new(24.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(153)), free_: Cell::new([8.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(152)) })); t8.sfr_.set(t9.clone()); t9 } } };
        let _ = self.f_step_599(&sf_7353, self.g_w1_6394.r().d[1].get(), self.g_t_6392.get());
        self.g_fl_6417.set(m::max(self.g_fl_6417.get(), sf_7353.flash_.get()));;
        if (self.g_fl_6417.get() > 0.02) {
            { let t10 = self.g_SK_6396.get(); let t11 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6417.get() * 0.4)); t10.set(2, t11); };
            { let t12 = self.g_SK_6396.get(); let t13 = self.f_mix_939(&self.g_SK_6396.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6417.get() * 0.14)); t12.set(1, t13); };
        }
        if (self.g_w1_6394.r().d[1].get() > 0.1) {
            self.g_RIA_6409.set(m::max(self.g_RIA_6409.get(), (self.g_w1_6394.r().d[1].get() * ((0.35 * (self.g_U_6389.get() + self.g_N_6390.get())) + (0.6 * self.g_fl_6417.get())))));;
        }
        i_2_10488 = 0;;
        'l2: while (i_2_10488 < 4) {
            q_4_10491 = self.f_wrap_950_2(((self.g_t_6392.get() / 13.0) + ((i_2_10488 as f64) * 0.27)), 1);;
            { let t14 = (self.g_S_6391.r().dk_.get()); let t15 = i_2_10488; let t16 = (if (q_4_10491 < 0.3) { ((self.f_sm_948((q_4_10491 / 0.07)) * (1.0 - self.f_sm_948(((q_4_10491 - 0.22) / 0.08)))) * (0.85 + (0.15 * m::sin(((self.g_t_6392.get() * 6.0) + (i_2_10488 as f64)))))) } else { 0.0 }); t14.set(t15, t16); };
            i_2_10488 = i_2_10488 + 1;
        }
        { let t17 = self.g_S_6391.get(); let t18 = t17.d[13].get(); let t19 = (t18 + self.g_dt_6393.get()); t17.d[13].set(t19);  };
        q_5_10492 = { let t20 = { let t21 = { let t22 = self.g_S_6391.r().d[12].get(); if tr(t22) { ((self.g_S_6391.r().d[13].get() > 8.0) as i64 as f64) } else { t22 } }; if tr(t21) { ((self.g_S_6391.r().d[13].get() < 85.0) as i64 as f64) } else { t21 } }; if tr(t20) { ((self.g_S_6391.r().h_.r().get(0) > 0.9) as i64 as f64) } else { t20 } };;
        { let t23 = self.g_S_6391.get(); let t24 = self.f_clamp_936_1((self.g_S_6391.r().d[10].get() + (if tr(q_5_10492) { (self.g_dt_6393.get() / 7.0) } else { ((-self.g_dt_6393.get()) / 10.0) })), 0.0, 1.0); t23.d[10].set(t24); };
        q_6_10493 = { let t25 = { let t26 = self.g_S_6391.r().d[12].get(); if tr(t26) { ((self.g_S_6391.r().d[13].get() < 96.0) as i64 as f64) } else { t26 } }; if tr(t25) { ((self.g_S_6391.r().h_.r().get(0) > 0.9) as i64 as f64) } else { t25 } };;
        { let t27 = self.g_S_6391.get(); let t28 = self.f_clamp_936_1((self.g_S_6391.r().d[11].get() + (if tr(q_6_10493) { (self.g_dt_6393.get() / 1.5) } else { (if (self.g_S_6391.r().d[10].get() > 0.0) { 0.0 } else { ((-self.g_dt_6393.get()) / 14.0) }) })), 0.0, 1.0); t27.d[11].set(t28); };
    }

    fn f_wrap_950_3(&self, v_6640: i64, n_6641: i64) -> f64 {
        return ((((v_6640 as f64) % (n_6641 as f64)) + (n_6641 as f64)) % (n_6641 as f64));
    }

    fn f_aim_1038(&self, pg_7325: Sym, first_7326: bool) -> f64 {
        let mut d_7327: f64 = f64::NAN;
        let mut held_7328: bool = false;
        if (pg_7325 != Sym(132)) {
            self.g_S_6391.r().d[5].set(0.0);;
            return (if ((self.g_S_6391.r().d[3].get() < 0.01) && (self.g_S_6391.r().d[6].get() > 0.02)) { 0.0 } else { self.g_SC_6385.dg(pg_7325).v_.get() });
        }
        if !tr(self.g_S_6391.r().d[5].get()) {
            self.g_S_6391.r().d[5].set(1.0);;
            held_7328 = (first_7326 || ((self.g_S_6391.r().d[3].get() < 0.01) && (self.g_S_6391.r().d[6].get() > 0.0)));
            d_7327 = (if held_7328 { 0.0 } else { self.f_wrap_950_2((310.0 - self.g_S_6391.r().d[1].get()), 600) });;
            if (!held_7328 && (d_7327 < (((self.g_S_6391.r().d[3].get() * self.g_S_6391.r().d[3].get()) / 34.0) + 3.0))) {
                d_7327 = (d_7327 + 600.0);;
            }
            self.g_S_6391.r().d[4].set(d_7327);;
            { let t0 = self.g_S_6391.get(); let t1 = self.f_wrap_950_3(i64f(m::round((self.g_S_6391.r().d[1].get() + d_7327))), 3000); t0.d[7].set(t1); };
        }
        return (if (self.g_S_6391.r().d[4].get() > 0.02) { m::max(0.5, m::min(38.0, (m::sqrt((34.0 * self.g_S_6391.r().d[4].get())) + 1.0))) } else { 0.0 });
    }

    fn f_drive_1053(&self, pg_7363: Sym, hr_7364: f64, first_7365: bool) {
        let mut q_7366: f64 = f64::NAN;
        let mut a_7367: f64 = f64::NAN;
        let mut q_2_10494: f64 = f64::NAN;
        let mut q_3_10495: bool = false;
        let mut a_2_10496: f64 = f64::NAN;
        q_7366 = self.f_aim_1038(pg_7363, first_7365);
        { let t0 = self.g_S_6391.get(); let t1 = (if first_7365 { ((if (pg_7363 == Sym(132)) { 1 } else { 0 }) as f64) } else { self.f_clamp_936_1((self.g_S_6391.r().d[6].get() + ((if (pg_7363 == Sym(132)) { (if (self.g_S_6391.r().d[0].get() > 0.6) { self.g_dt_6393.get() } else { 0.0 }) } else { (if (self.g_S_6391.r().d[0].get() > 1.0) { (-self.g_dt_6393.get()) } else { 0.0 }) }) / 0.9)), 0.0, 1.0) }); t0.d[6].set(t1); };
        { let t2 = self.g_S_6391.get(); let t3 = t2.d[3].get(); let t4 = (t3 + self.f_clamp_936_1((q_7366 - self.g_S_6391.r().d[3].get()), (((-((if tr(self.g_S_6391.r().d[5].get()) { 20 } else { 6 }))) as f64) * self.g_dt_6393.get()), (((if tr(self.g_S_6391.r().d[5].get()) { 14 } else { 5 }) as f64) * self.g_dt_6393.get()))); t2.d[3].set(t4);  };
        if ((self.g_S_6391.r().d[3].get() < 0.02) && (q_7366 == 0.0)) {
            self.g_S_6391.r().d[3].set(0.0);;
        }
        a_7367 = (self.g_S_6391.r().d[3].get() * self.g_dt_6393.get());;
        if (tr(self.g_S_6391.r().d[5].get()) && !first_7365) {
            a_7367 = m::min(a_7367, self.g_S_6391.r().d[4].get());;
            { let t5 = self.g_S_6391.get(); let t6 = t5.d[4].get(); let t7 = (t6 - a_7367); t5.d[4].set(t7);  };
            if (self.g_S_6391.r().d[4].get() <= 0.02) {
                a_7367 = (a_7367 + self.g_S_6391.r().d[4].get());;
                self.g_S_6391.r().d[4].set(0.0);;
                self.g_S_6391.r().d[3].set(0.0);;
            }
        }
        { let t8 = self.g_S_6391.get(); let t9 = t8.d[1].get(); let t10 = (t9 + a_7367); t8.d[1].set(t10);  };
        if (self.g_S_6391.r().d[1].get() > 600000.0) {
            { let t11 = self.g_S_6391.get(); let t12 = t11.d[1].get(); let t13 = (t12 - 600000.0); t11.d[1].set(t13);  };
        }
        { let t14 = self.g_S_6391.get(); let t15 = t14.d[2].get(); let t16 = (t15 + a_7367); t14.d[2].set(t16);  };
        if (self.g_S_6391.r().d[2].get() > 244800.0) {
            { let t17 = self.g_S_6391.get(); let t18 = t17.d[2].get(); let t19 = (t18 - 244800.0); t17.d[2].set(t19);  };
        }
        self.g_VS_6419.set(self.g_S_6391.r().d[1].get());;
        { let t20 = self.g_S_6391.get(); let t21 = t20.d[9].get(); let t22 = (t21 + (self.g_dt_6393.get() * (0.5 + (self.g_WD_6405.get() * 3.0)))); t20.d[9].set(t22);  };
        q_2_10494 = self.f_wrap_950_2((self.g_VS_6419.get() + 60.0), 3000);;
        q_3_10495 = (((self.g_LMP_6400.get() > 0.4) || ((q_2_10494 > self.g_STA_6463.o_.get()) && (q_2_10494 < (self.g_STA_6463.o_.get() + self.g_STA_6463.w_.get())))) || ((q_2_10494 > self.g_HALL_6464.o_.get()) && (q_2_10494 < (self.g_HALL_6464.o_.get() + self.g_HALL_6464.w_.get()))));;
        { let t23 = self.g_S_6391.get(); let t24 = (if first_7365 { ((if q_3_10495 { 1 } else { 0 }) as f64) } else { self.f_clamp_936_1((self.g_S_6391.r().d[8].get() + ((if q_3_10495 { self.g_dt_6393.get() } else { (-self.g_dt_6393.get()) }) / 0.9)), 0.0, 1.0) }); t23.d[8].set(t24); };
        a_2_10496 = (if q_3_10495 { ((0.62 + (0.16 * self.g_N_6390.get())) + (0.06 * self.g_U_6389.get())) } else { 0.06 });;
        { let t25 = self.g_S_6391.get(); let t26 = (if first_7365 { a_2_10496 } else { (self.g_S_6391.r().d[28].get() + self.f_clamp_936_1((a_2_10496 - self.g_S_6391.r().d[28].get()), ((-self.g_dt_6393.get()) * 0.5), (self.g_dt_6393.get() * 0.5))) }); t25.d[28].set(t26); };
    }

    fn f_traffic_1054(&self, pg_7368: Sym, hr_7369: f64, first_7370: bool) {
        let mut n_7371: i64 = 0;
        let mut q_7372: f64 = f64::NAN;
        let mut a_7373: f64 = f64::NAN;
        let mut n_2_10497: i64 = 0;
        let mut q_3_10499: f64 = f64::NAN;
        let mut a_2_10500: bool = false;
        n_7371 = 0;;
        'l1: while (n_7371 < self.g_CN_6482.len()) {
            q_7372 = self.g_S_6391.r().m_.r().get(n_7371);;
            if (self.st.replace(self.g_CN_6482.get(n_7371), "2", "") == pg_7368) {
                if (q_7372 < -78.0) {
                    q_7372 = ({ let t0 = (self.g_S_6391.r().m_.get()); let t1 = n_7371; let t2 = 131; t0.seti(t1, t2); t2 } as f64);;
                }
                { let t3 = (self.g_S_6391.r().m_.get()); let t4 = n_7371; let t5 = (q_7372 + self.f_clamp_936_1(((self.g_CLOUD_6475.dg(self.g_CN_6482.get(n_7371))).x_.get() - q_7372), (-14.0 * self.g_dt_6393.get()), (14.0 * self.g_dt_6393.get()))); t3.set(t4, t5); };
            } else {
                if (q_7372 > -79.0) {
                    self.g_S_6391.r().m_.r().set(n_7371, (if (q_7372 > 130.0) { 132.0 } else { (q_7372 - (13.0 * self.g_dt_6393.get())) }));;
                }
            }
            n_7371 = n_7371 + 1;
        }
        a_7373 = (if (pg_7368 == Sym(142)) { 0.0 } else { (if (pg_7368 == Sym(132)) { 0.12 } else { (if (pg_7368 == Sym(131)) { 3.4 } else { (0.5 + (self.g_WD_6405.get() * 2.2)) }) }) });;
        { let t6 = self.g_S_6391.get(); let t7 = (if (first_7370 || ((self.g_S_6391.r().d[35].get()).is_nan())) { (a_7373 + 1e-9) } else { (self.g_S_6391.r().d[35].get() + self.f_clamp_936_1((a_7373 - self.g_S_6391.r().d[35].get()), ((-0.5) * self.g_dt_6393.get()), (0.4 * self.g_dt_6393.get()))) }); t6.d[35].set(t7); };
        { let t8 = self.g_S_6391.get(); let t9 = t8.d[29].get(); let t10 = (t9 - (self.g_S_6391.r().d[35].get() * self.g_dt_6393.get())); t8.d[29].set(t10);  };
        if (self.g_S_6391.r().d[29].get() < (-6.283185307179586)) {
            { let t11 = self.g_S_6391.get(); let t12 = t11.d[29].get(); let t13 = (t12 + 6.283185307179586); t11.d[29].set(t13);  };
        }
        a_2_10500 = (((((pg_7368 == Sym(130)) || (pg_7368 == Sym(136))) || (pg_7368 == Sym(133))) || (pg_7368 == Sym(138))) || (pg_7368 == Sym(157)));;
        if ((self.g_S_6391.r().d[30].get() > -40.0) && (self.g_S_6391.r().d[30].get() < 140.0)) {
            { let t14 = self.g_S_6391.get(); let t15 = t14.d[30].get(); let t16 = (t15 - ((if a_2_10500 { 4.2 } else { 13.0 }) * self.g_dt_6393.get())); t14.d[30].set(t16);  };
        } else {
            { let t17 = self.g_S_6391.get(); let t18 = t17.d[31].get(); let t19 = (t18 + self.g_dt_6393.get()); t17.d[31].set(t19);  };
            if ((a_2_10500 && (self.g_S_6391.r().d[31].get() > 14.0)) && (self.g_S_6391.r().d[0].get() > 6.0)) {
                self.g_S_6391.r().d[31].set(1e-9);;
                self.g_S_6391.r().d[30].set(133.01);;
            }
        }
        if (self.g_S_6391.r().d[32].get() > -81.0) {
            { let t20 = self.g_S_6391.get(); let t21 = t20.d[32].get(); let t22 = (t21 - (62.0 * self.g_dt_6393.get())); t20.d[32].set(t22);  };
        } else {
            { let t23 = self.g_S_6391.get(); let t24 = t23.d[34].get(); let t25 = (t24 - self.g_dt_6393.get()); t23.d[34].set(t25);  };
            if (self.g_S_6391.r().d[34].get() <= 0.0) {
                n_2_10497 = 0;;
                'l2: while (n_2_10497 < 2) {
                    q_3_10499 = (self.f_wrap_950_2(((self.g_LINE2_6502.at(n_2_10497)[0] - (self.g_VS_6419.get() * 0.5)) + 300.0), 1500) - 300.0);;
                    if ((q_3_10499 < 60.0) && (((q_3_10499 + self.g_LINE2_6502.at(n_2_10497)[1]) - self.g_LINE2_6502.at(n_2_10497)[0]) > 50.0)) {
                        self.g_S_6391.r().d[33].set((n_2_10497 as f64));;
                        self.g_S_6391.r().d[32].set(((self.g_LINE2_6502.at(n_2_10497)[1] - self.g_LINE2_6502.at(n_2_10497)[0]) + 1.01));;
                        { let t26 = self.g_S_6391.get(); let t27 = (7.01 + (3.0 * self.f_hsh_938_0(i64f(m::floor(self.g_t_6392.get()))))); t26.d[34].set(t27); };
                        break 'l2;
                    }
                    n_2_10497 = n_2_10497 + 1;
                }
            }
        }
        { let t28 = self.g_S_6391.get(); let t29 = self.f_wrap_950_2((self.g_S_6391.r().d[17].get() + (13.0 * self.g_dt_6393.get())), 260); t28.d[17].set(t29); };
    }

    fn f_A_955(&self, col_6662: &Arr<f64>, z_6663: f64) -> Arr<f64> {
        let mut k_6664: f64 = f64::NAN;
        let mut m_6665: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6666: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10038: Arr<f64> = <Arr<f64>>::u();
        k_6664 = { let t0 = z_6663; if tr(t0) { t0 } else { 0.0 } };
        m_6665 = { let t1 = self.g_LC_6406.r().get(k_6664); if t1.some() { t1 } else { { let t2 = self.g_LC_6406.get(); let t3 = k_6664; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6666 = m_6665.get(ckey(&col_6662.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6666.clone().some() {
            return e_6666.clone();
        }
        e_2_10038 = self.f_C_1(&col_6662);;
        return { let t5 = col_6662.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10038.get(0) * self.g_AMB_6397.r().get(0)) / 255.0), ((e_2_10038.get(1) * self.g_AMB_6397.r().get(1)) / 255.0), ((e_2_10038.get(2) * self.g_AMB_6397.r().get(2)) / 255.0)]), &self.g_HZC_6402.get(), self.f_clamp_936_1(((self.g_HZ_6401.get() * (0.3 + (0.7 * k_6664))) + (k_6664 * 0.4)), 0.0, 0.94)); m_6665.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_tones_991(&self, k_6853: i64, z_6854: f64) -> Ta<f64> {
        let mut P_6855: Ta<f64> = <Ta<f64>>::u();
        let mut i_6856: i64 = 0;
        let mut c_6857: Arr<f64> = <Arr<f64>>::u();
        let mut q_6858: f64 = f64::NAN;
        let mut wh_6859: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6860: f64 = f64::NAN;
        let mut on_6861: f64 = f64::NAN;
        let mut f_6862: f64 = f64::NAN;
        let mut r_6863: f64 = f64::NAN;
        let mut st_6864: f64 = f64::NAN;
        let mut f_2_10182: f64 = f64::NAN;
        P_6855 = { let t0 = self.g_S_6391.r().PB_.r().get(k_6853); if t0.some() { t0 } else { { let t1 = (self.g_S_6391.r().PB_.get()); let t2 = k_6853; let t3 = Ta::<f64>::new(((54 * 3) as f64)); t1.set(t2, t3.clone()); t3 } } };
        wh_6859 = self.f_A_955(&Arr::of(vec![248.0, 250.0, 255.0]), z_6854);
        sn_6860 = m::max(self.f_sm_948(self.g_cv_6412.get()), (self.g_slu_6413.get() * 0.5));
        r_6863 = (self.g_RIA_6409.get() * (1.0 - (0.6 * self.g_HZ_6401.get())));
        st_6864 = self.g_w1_6394.r().d[0].get();
        i_6856 = 1;;
        'l1: while (i_6856 < 54) {
            c_6857 = self.f_A_955(&self.g_BASE_6466.get(i_6856), z_6854);;
            q_6858 = (self.g_SNOWY_6467.get(i_6856) * sn_6860);;
            if (q_6858 > 0.0) {
                c_6857 = self.f_mix_939(&c_6857, &(if (self.g_slu_6413.get() > self.g_cv_6412.get()) { self.f_A_955(&Arr::of(vec![212.0, 220.0, 228.0]), z_6854) } else { wh_6859.clone() }), q_6858);;
            }
            if ((i_6856 > 19) && (i_6856 < 24)) {
                f_6862 = (if (st_6864 > 0.02) { (1.0 - (st_6864 * self.g_S_6391.r().dk_.r().get((i_6856 - 20)))) } else { 1.0 });;
                on_6861 = ((self.f_sm_948(self.f_clamp_936_1((((self.g_NLIT_6410.get() - 0.1) - (((i_6856 - 20) as f64) * 0.13)) / 0.18), 0.0, 1.0)) * (1.0 - (self.g_HZ_6401.get() * 0.35))) * f_6862);;
                c_6857 = self.f_mix_939(&c_6857, &self.g_LIT_6469.get((i_6856 - 20)), (on_6861 * (0.92 - (0.35 * z_6854))));;
                if ((self.g_N_6390.get() > 0.3) && (on_6861 < 0.5)) {
                    c_6857 = self.f_mix_939(&c_6857, &Arr::of(vec![16.0, 28.0, 64.0]), (0.2 * self.g_N_6390.get()));;
                }
            } else {
                if ((i_6856 > 23) && (i_6856 < 27)) {
                    f_2_10182 = (if (st_6864 > 0.02) { (1.0 - (st_6864 * self.g_S_6391.r().dk_.r().get((((i_6856 - 24) * 2) % 4)))) } else { 1.0 });;
                    c_6857 = self.f_mix_939(&c_6857, &self.g_NEO_6470.get((i_6856 - 24)), (((self.g_NEON_6411.get() * f_2_10182) * (0.84 + (0.16 * m::sin(((self.g_t_6392.get() * 0.9) + ((i_6856 as f64) * 2.1)))))) * (1.0 - (self.g_HZ_6401.get() * 0.3))));;
                } else {
                    if (i_6856 == 45) {
                        c_6857 = self.f_mix_939(&c_6857, &self.f_mix_939(&self.f_mix_939(&Arr::of(vec![255.0, 124.0, 176.0]), &Arr::of(vec![255.0, 176.0, 96.0]), (0.5 + (0.5 * m::sin((self.g_t_6392.get() * 0.45))))), &Arr::of(vec![112.0, 232.0, 240.0]), (0.5 + (0.5 * m::sin(((self.g_t_6392.get() * 0.31) + 2.0))))), ((self.g_NEON_6411.get() * 0.85) * (if (st_6864 > 0.02) { (1.0 - (st_6864 * self.g_S_6391.r().dk_.r().get(1))) } else { 1.0 })));;
                    } else {
                        if ((i_6856 == 31) || (i_6856 == 32)) {
                            c_6857 = self.f_mix_939(&c_6857, &(if (i_6856 == 31) { Arr::of(vec![255.0, 232.0, 168.0]) } else { Arr::of(vec![255.0, 200.0, 144.0]) }), (self.g_NLIT_6410.get() * 0.72));;
                        } else {
                            if (i_6856 == 46) {
                                c_6857 = self.f_mix_939(&c_6857, &Arr::of(vec![255.0, 232.0, 164.0]), (0.35 + (0.6 * self.g_NLIT_6410.get())));;
                            } else {
                                if ((i_6856 == 47) || (i_6856 == 48)) {
                                    c_6857 = self.f_mix_939(&c_6857, &(if (i_6856 == 47) { Arr::of(vec![255.0, 204.0, 148.0]) } else { Arr::of(vec![232.0, 160.0, 136.0]) }), ((self.g_NLIT_6410.get() * 0.8) + 0.1));;
                                } else {
                                    if (i_6856 == 40) {
                                        c_6857 = self.f_mix_939(&c_6857, &Arr::of(vec![255.0, 216.0, 144.0]), ((0.4 * self.g_N_6390.get()) + (0.2 * self.g_U_6389.get())));;
                                    } else {
                                        if ((((i_6856 == 6) || (i_6856 == 9)) || (i_6856 == 7)) || (i_6856 == 10)) {
                                            c_6857 = self.f_mix_939(&c_6857, &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 216.0, 120.0]), 0.5), ((if ((i_6856 == 6) || (i_6856 == 9)) { 0.85 } else { 0.4 }) * r_6863));;
                                        } else {
                                            if (i_6856 == 42) {
                                                c_6857 = self.f_mix_939(&c_6857, &self.g_RIM_6408.get(), ((0.8 * r_6863) + 0.1));;
                                            } else {
                                                if ((i_6856 == 1) || (i_6856 == 4)) {
                                                    c_6857 = self.f_mix_939(&c_6857, &self.g_RIM_6408.get(), (0.34 * r_6863));;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            P_6855.set((i_6856 * 3), c_6857.get(0));;
            P_6855.set(((i_6856 * 3) + 1), c_6857.get(1));;
            P_6855.set(((i_6856 * 3) + 2), c_6857.get(2));;
            i_6856 = i_6856 + 1;
        }
        return P_6855.clone();
    }

    fn f_rect_940_0(&self, x_6551: i64, y_6552: i64, w_6553: i64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = x_6551;
        y0_6558 = y_6552;
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_0(&self, x_6572: i64, y_6573: i64, w_6574: i64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_0(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_px_941_0(&self, x_6567: i64, y_6568: i64, c_6569: [f64; 3], a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569;
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = x_6567;;
        y_2_10009 = y_6568;;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569[0]);;
            l_g_fb_5.set((p_6571 + 1), c_6569[1]);;
            l_g_fb_5.set((p_6571 + 2), c_6569[2]);;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569[0] - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569[1] - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569[2] - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_stars_998(&self) {
        let mut i_6923: i64 = 0;
        let mut a_6924: f64 = f64::NAN;
        a_6924 = (self.g_N_6390.get() * self.f_clamp_936_0((((self.g_w1_6394.r().d[3].get() + (self.g_w1_6394.r().d[4].get() * 0.7)) + (self.g_w1_6394.r().d[5].get() * 0.8)) + (self.g_w1_6394.r().d[6].get() * 0.3)), 0, 1));
        if (a_6924 > 0.05) {
            i_6923 = 0;;
            'l1: while (i_6923 < 40) {
                self.f_px_941_0(i64f(m::floor((self.f_hsh_938_1((((i_6923 as f64) * 17.3) + 4.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_1((((i_6923 as f64) * 29.7) + 8.0)) * 20.0))), (if ((i_6923 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6924 * ((0.3 + (0.4 * self.f_hsh_938_0(i_6923))) + (0.15 * m::sin(((self.g_t_6392.get() * 0.8) + (i_6923 as f64)))))));
                i_6923 = i_6923 + 1;
            }
        }
    }

    fn f_lerp_937_1(&self, a_6544: i64, b_6545: i64, t_6546: f64) -> f64 {
        return ((a_6544 as f64) + (((b_6545 - a_6544) as f64) * t_6546));
    }

    fn f_glow_947_0(&self, cx_6623: i64, cy_6624: i64, r_6625: i64, col_6626: &Arr<f64>, a_6627: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6628: i64 = 0;
        let mut j_6629: i64 = 0;
        let mut d_6630: i64 = 0;
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut p_6633: i64 = 0;
        let mut r2_6634: i64 = 0;
        let mut cx_2_10021: i64 = 0;
        let mut cy_2_10022: i64 = 0;
        let mut col_2_10023: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10027: f64 = f64::NAN;
        if (a_6627 < 0.02) {
            return;
        }
        col_2_10023 = self.f_C_1(&col_6626);;
        cx_2_10021 = cx_6623;;
        cy_2_10022 = cy_6624;;
        r2_6634 = (r_6625 * r_6625);
        j_6629 = (-r_6625);;
        'l1: while (j_6629 <= r_6625) {
            'c1: {
                y_6632 = (cy_2_10022 + j_6629);;
                if ((y_6632 < 0) || (y_6632 >= 64)) {
                    break 'c1;
                }
                i_6628 = (-r_6625);;
                'l2: while (i_6628 <= r_6625) {
                    'c2: {
                        x_6631 = (cx_2_10021 + i_6628);;
                        d_6630 = ((i_6628 * i_6628) + (j_6629 * j_6629));;
                        if (((d_6630 > r2_6634) || (x_6631 < 0)) || (x_6631 >= 128)) {
                            break 'c2;
                        }
                        d_2_10027 = (a_6627 * (1.0 - (m::sqrt((d_6630 as f64)) / (r_6625 as f64))));;
                        p_6633 = (((y_6632 * 128) + x_6631) * 3);;
                        l_g_fb_5.set(p_6633, m::min(255.0, ((l_g_fb_5.geti(p_6633) as f64) + (col_2_10023.get(0) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 1)) as f64) + (col_2_10023.get(1) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 2)) as f64) + (col_2_10023.get(2) * d_2_10027))));;
                    }
                    i_6628 = i_6628 + 1;
                }
            }
            j_6629 = j_6629 + 1;
        }
    }

    fn f_disc_944_0(&self, cx_6582: i64, cy_6583: i64, r_6584: i64, c_6585: &Arr<f64>, a_6586: f64) {
        let mut rr_6587: f64 = f64::NAN;
        let mut j_6588: i64 = 0;
        let mut i_6589: i64 = 0;
        rr_6587 = (((r_6584 * r_6584) as f64) + ((r_6584 as f64) * 0.6));
        j_6588 = (-r_6584);;
        'l1: while (j_6588 <= r_6584) {
            i_6589 = r_6584;;
            'l2: while ((((i_6589 * i_6589) + (j_6588 * j_6588)) as f64) > rr_6587) {
                i_6589 = i_6589 - 1;
            }
            self.f_rect_940_0((cx_6582 - i_6589), (cy_6583 + j_6588), ((i_6589 * 2) + 1), 1, &c_6585, a_6586);
            j_6588 = j_6588 + 1;
        }
    }

    fn f_rect_940_1(&self, x_6551: i64, y_6552: i64, w_6553: i64, h_6554: i64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = x_6551;
        y0_6558 = y_6552;
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555[0];
        g_6565 = c_6555[1];
        b_6566 = c_6555[2];
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_rect_940_2(&self, x_6551: f64, y_6552: f64, w_6553: f64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + i64f(m::ceil(w_6553)));
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_1(&self, x_6572: f64, y_6573: f64, w_6574: f64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_2(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_cloud_995(&self, m_6892: &R<S23>, x0_6893: i64, hi_6894: &Arr<f64>, md_6895: &Arr<f64>, lo_6896: &Arr<f64>) {
        let mut j_6897: i64 = 0;
        let mut r_6898: [f64; 4] = <[f64; 4]>::u();
        let mut y_6899: f64 = f64::NAN;
        let mut x_6900: f64 = f64::NAN;
        j_6897 = 0;
        'l1: while (j_6897 < m_6892.r_.r().len()) {
            r_6898 = m_6892.r_.r().get(j_6897);
            y_6899 = (m_6892.y_.get() + (j_6897 as f64));
            x_6900 = ((x0_6893 as f64) + r_6898[0]);
            self.f_hl_942_1(x_6900, y_6899, r_6898[1], &lo_6896, f64::NAN);
            self.f_hl_942_1((x_6900 + r_6898[1]), y_6899, r_6898[2], &md_6895, f64::NAN);
            self.f_hl_942_1(((x_6900 + r_6898[1]) + r_6898[2]), y_6899, r_6898[3], &hi_6894, f64::NAN);
            j_6897 = j_6897 + 1;
        }
    }

    fn f_vl_943_0(&self, x_6577: i64, y_6578: i64, h_6579: i64, c_6580: &Arr<f64>, a_6581: f64) {
        self.f_rect_940_0(x_6577, y_6578, 1, h_6579, &c_6580, a_6581);
    }

    fn f_streaks_997(&self, n_6910: i64, a_6911: f64, col_6912: &Arr<f64>, y0_6913: i64, y1_6914: i64, th_6915: f64, sd_6916: i64) {
        let mut i_6917: i64 = 0;
        let mut L_6918: f64 = f64::NAN;
        let mut x_6919: f64 = f64::NAN;
        let mut y_6920: f64 = f64::NAN;
        let mut b_6921: i64 = 0;
        let mut c_6922: f64 = f64::NAN;
        i_6917 = 0;
        'l1: while (i_6917 < n_6910) {
            L_6918 = (44.0 + (self.f_hsh_938_0(((i_6917 * 3) + sd_6916)) * 46.0));
            x_6919 = (130.0 - self.f_wrap_950_2(((((i_6917 * 57) as f64) + (self.f_hsh_938_0((i_6917 + sd_6916)) * 40.0)) + (self.g_S_6391.r().d[9].get() * (1.2 + (self.f_hsh_938_0((i_6917 * 7)) * 1.1)))), 214));
            y_6920 = ((y0_6913 as f64) + (((y1_6914 - y0_6913) as f64) * self.f_hsh_938_1((((i_6917 as f64) * 5.3) + (sd_6916 as f64)))));
            b_6921 = 0;;
            'l2: while ((b_6921 as f64) < L_6918) {
                c_6922 = ((th_6915 * m::pow(m::sin((((b_6921 as f64) / L_6918) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949_0(((b_6921 as f64) / 9.0), (i_6917 + sd_6916))));;
                if (c_6922 > 0.4) {
                    self.f_vl_943_0(i64f(m::round((x_6919 + (b_6921 as f64)))), i64f(m::round(y_6920)), i64f(m::round(c_6922)), &col_6912, a_6911);
                }
                b_6921 = b_6921 + 1;
            }
            i_6917 = i_6917 + 1;
        }
    }

    fn f_poly_951_0(&self, p_6642: &Arr<[f64; 2]>, x_6643: i64) -> f64 {
        let mut i_6644: i64 = 0;
        i_6644 = 1;
        'l1: while (i_6644 < p_6642.len()) {
            if ((x_6643 as f64) <= p_6642.at(i_6644)[0]) {
                return self.f_lerp_937_0(p_6642.at((i_6644 - 1))[1], p_6642.at(i_6644)[1], (((x_6643 as f64) - p_6642.at((i_6644 - 1))[0]) / (p_6642.at(i_6644)[0] - p_6642.at((i_6644 - 1))[0])));
            }
            i_6644 = i_6644 + 1;
        }
        return p_6642.at((p_6642.len() - 1))[1];
    }

    fn f_sheet_996(&self, n_6901: Sym, a_6902: f64, c_6903: &Arr<f64>, c2_6904: &Arr<f64>, amp_6905: i64) {
        let mut p_6906: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6907: i64 = 0;
        let mut y_6908: i64 = 0;
        let mut u_6909: i64 = 0;
        p_6906 = self.g_EDGEP_6476.dg(n_6901);
        if (a_6902 < 0.02) {
            return;
        }
        x_6907 = 0;;
        'l1: while (x_6907 < 128) {
            'c1: {
                y_6908 = i64f(m::round(((self.f_poly_951_0(&p_6906, x_6907) + ((amp_6905 as f64) * (self.f_n1_949_0((((x_6907 as f64) + (self.g_S_6391.r().d[9].get() * 1.6)) / 17.0), 31) - 0.5))) - ((1.0 - self.f_sm_948(a_6902)) * 30.0))));;
                if (y_6908 < 1) {
                    break 'c1;
                }
                self.f_vl_943_0(x_6907, 0, y_6908, &c_6903, f64::NAN);
                u_6909 = i64f(m::round((2.0 + (2.0 * self.f_n1_949_0((((x_6907 as f64) + self.g_S_6391.r().d[9].get()) / 23.0), 9)))));;
                self.f_vl_943_0(x_6907, (y_6908 - u_6909), u_6909, &c2_6904, f64::NAN);
            }
            x_6907 = x_6907 + 1;
        }
    }

    fn f_overcast_1001(&self) {
        let mut a_6937: f64 = f64::NAN;
        let mut x_6938: i64 = 0;
        let mut y_6939: i64 = 0;
        let mut a_2_10212: f64 = f64::NAN;
        let mut a_3_10213: f64 = f64::NAN;
        self.f_sheet_996(Sym(133), self.g_w1_6394.r().d[7].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(2), 0.4), 3);
        a_6937 = self.g_w1_6394.r().d[7].get();;
        if (a_6937 > 0.03) {
            self.f_streaks_997(4, (0.5 * a_6937), &self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.3), 2, 9, 2.0, 5);
        }
        self.f_sheet_996(Sym(140), self.g_w1_6394.r().d[8].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(2), 0.25), 4);
        self.f_sheet_996(Sym(134), self.g_w1_6394.r().d[9].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(2), 0.22), 3);
        a_2_10212 = self.g_w1_6394.r().d[9].get();;
        if (a_2_10212 > 0.03) {
            self.f_streaks_997(5, (0.45 * a_2_10212), &self.f_mix_939(&self.g_SK_6396.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.16), 1, 10, 3.0, 7);
        }
        self.f_sheet_996(Sym(135), self.g_w1_6394.r().d[10].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(2), 0.2), 2);
        self.f_sheet_996(Sym(145), self.g_w1_6394.r().d[6].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.35), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.5), 4);
        self.f_sheet_996(Sym(138), self.g_w1_6394.r().d[11].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.35), 2);
        self.f_sheet_996(Sym(142), self.g_w1_6394.r().d[0].get(), &self.f_mix_939(&self.g_SK_6396.r().get(0), &Arr::of(vec![24.0, 36.0, 56.0]), 0.16), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(2), 0.22), 6);
        a_3_10213 = self.g_w1_6394.r().d[0].get();;
        if (a_3_10213 > 0.3) {
            x_6938 = 0;;
            'l1: while (x_6938 < 128) {
                y_6939 = i64f(m::round(((self.f_poly_951_0(&self.g_EDGEP_6476.d[6].get(), x_6938) * 0.5) + (4.0 * self.f_n1_949_0((((x_6938 as f64) - self.g_S_6391.r().d[9].get()) / 19.0), 8)))));;
                self.f_vl_943_0(x_6938, y_6939, 3, &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.32), a_3_10213);
                x_6938 = x_6938 + 1;
            }
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S21>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8749: f64 = f64::NAN;
        let mut u_4_8751: f64 = f64::NAN;
        let mut n_2_8753: i64 = 0;
        let mut n_3_8754: i64 = 0;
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
                n_2_8753 = 0;;
                'l3: while (n_2_8753 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8753), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8753) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8753) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8753) * hw_3877[2])));;
                    n_2_8753 = n_2_8753 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8749 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8749)) + (self.f_lum_601(&b_3886) * u_2_8749)));;
                    n_3_8754 = 0;;
                    'l4: while (n_3_8754 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8754) * (1.0 - u_2_8749)) + (b_3886.get(n_3_8754) * u_2_8749)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8754); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8754))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8754 = n_3_8754 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8751 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8751)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8751)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8751)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S21>, hw_3843: [f64; 3]) {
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
        let mut q_2_8736: f64 = f64::NAN;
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
                    q_2_8736 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8736) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8736 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8736 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8736 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8736) * a_3862) + (H_3849.getf((q_2_8736 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8736 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8736 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8736) * a_3862) + (U_3850.getf((q_2_8736 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8736 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8736 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S21>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S21>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S21>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S21>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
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
        let mut lean_2_8772: f64 = f64::NAN;
        let mut run_2_8773: i64 = 0;
        let mut x_3_8775: i64 = 0;
        let mut k_3_8777: i64 = 0;
        let mut k_4_8778: f64 = f64::NAN;
        let mut k_5_8779: i64 = 0;
        let mut k_6_8780: i64 = 0;
        let mut k_7_8781: i64 = 0;
        let mut y0_3_8783: f64 = f64::NAN;
        let mut g_3_8785: f64 = f64::NAN;
        let mut n_3_8787: f64 = f64::NAN;
        let mut y_3_8790: f64 = f64::NAN;
        let mut y_4_8791: i64 = 0;
        let mut v_3_8793: f64 = f64::NAN;
        let mut v_4_8794: f64 = f64::NAN;
        let mut xx_2_8795: f64 = f64::NAN;
        let mut d_2_8796: i64 = 0;
        let mut i_3_8798: i64 = 0;
        let mut bn_3_8800: i64 = 0;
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
        x_3_8775 = best_3939;;
        k_3_8777 = (x_3_8775 - X_3915);;
        y0_3_8783 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8777) as f64));;
        g_3_8785 = self.f_gnd_603_0(&f_3914, x_3_8775);;
        f_3914.bx_.set((x_3_8775 as f64));;
        f_3914.by_.set(y0_3_8783);;
        n_3_8787 = (g_3_8785 - y0_3_8783);;
        lean_2_8772 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8793 = 0.0;;
        run_2_8773 = 0;;
        xx_3941 = (x_3_8775 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8790 = (y0_3_8783 - 3.0);;
        'l3: while (y_3_8790 < g_3_8785) {
            if ({ let o_ = run_2_8773; run_2_8773 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8775 as f64))) > (3.0 + (n_3_8787 * 0.2))) { (if (xx_3941 > (x_3_8775 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8778 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8793 = (((d_3928 as f64) * (if (k_4_8778 < 0.3) { 0.2 } else { (if (k_4_8778 < 0.65) { 0.5 } else { (if (k_4_8778 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8772);;
                run_2_8773 = (if ((v_3_8793 * v_3_8793) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8793), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8779 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8790, (if (y_3_8790 < y0_3_8783) { (0.35 + (0.2 * ((y_3_8790 - y0_3_8783) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8779 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8779 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8779) {
                    self.f_put_606(bn_3932, y_3_8790, (if (y_3_8790 < y0_3_8783) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8779 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8790, v_3_8793]);
            y_3_8790 = y_3_8790 + 1.0;
        }
        bn_3_8800 = (if (n_3_8787 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8798 = 0;;
        'l5: while (i_3_8798 < bn_3_8800) {
            'c5: {
                k_6_8780 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8798 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8800 as f64))) * n_3_8787))));;
                if (k_6_8780 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8780)[0];;
                by_3934 = S_3937.at(k_6_8780)[1];;
                d_2_8796 = (if ((i_3_8798 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8796 = (-d_2_8796);;
                }
                len_3935 = m::min(((g_3_8785 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8787)))) as f64));;
                v_4_8794 = ((d_2_8796 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8795 = (bx_3933 + (d_2_8796 as f64));;
                y_4_8791 = 1;;
                'l6: while ((y_4_8791 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8795)), (by_3934 + (y_4_8791 as f64)), (0.72 - ((0.5 * (y_4_8791 as f64)) / len_3935)), &f_3914);
                    k_7_8781 = i64f(m::round(xx_2_8795));;
                    xx_2_8795 = (xx_2_8795 + (v_4_8794 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8795)) - k_7_8781)).abs() > 1) && ((y_4_8791 as f64) < len_3935)) {
                        self.f_put_606((k_7_8781 + d_2_8796), (by_3934 + (y_4_8791 as f64)), (0.66 - ((0.5 * (y_4_8791 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8791 = y_4_8791 + 1;
                }
            }
            i_3_8798 = i_3_8798 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S21>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7425: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7425 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7425; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7425) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7425 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7425 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7425 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7425 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S21>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8808: f64 = f64::NAN;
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
                    q_2_8808 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8808)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8808)), (hb_3965 + ((246.0 - hb_3965) * q_2_8808)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S21>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_8810: f64 = f64::NAN;
        let mut R_2_8811: f64 = f64::NAN;
        let mut x_3_8814: f64 = f64::NAN;
        let mut x_4_8815: f64 = f64::NAN;
        let mut v_3_8817: f64 = f64::NAN;
        let mut v_4_8818: f64 = f64::NAN;
        let mut v_5_8819: f64 = f64::NAN;
        let mut v_6_8820: f64 = f64::NAN;
        let mut v_7_8821: f64 = f64::NAN;
        let mut v_8_8822: f64 = f64::NAN;
        let mut y_3_8824: f64 = f64::NAN;
        let mut y_4_8825: f64 = f64::NAN;
        let mut E_2_8827: R<S27> = <R<S27>>::u();
        let mut q_2_8828: f64 = f64::NAN;
        let mut p_3_8830: f64 = f64::NAN;
        let mut j_3_8833: f64 = f64::NAN;
        let mut i_3_8837: f64 = f64::NAN;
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
            R_2_8811 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8817 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8811);;
                if (v_3_8817 > 0.0) {
                    v_3_8817 = (v_3_8817 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8817) * v_3_8817)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8824 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8824 < h_3985) && ((y_3_8824 + Y_3987) < f_3974.y1_.get())) && ((y_3_8824 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8824 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8814 = xa_4000;;
            'l4: while (x_3_8814 < xb_4001) {
                'c4: {
                    e_2_8810 = 0.0;;
                    if ((x_3_8814 < 0.0) || (x_3_8814 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8814 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8814 < 0.0) { (((y_3_8824 * L_4006) - 1.0) - x_3_8814) } else { (((y_3_8824 * M_4007) + x_3_8814) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8810 = E_4005.m_.r().getf((if (x_3_8814 < 0.0) { (-1.0 - x_3_8814) } else { (x_3_8814 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8824 * w_3984) + x_3_8814);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8814 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8814));;
                            } else {
                                if (x_3_8814 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8814 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8824 + Y_3987) * bw_3976) + x_3_8814) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8818 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8810 != 0.0) {
                        v_4_8818 = (v_4_8818 + ((E_4005.v_.r().getf(q_3997) - v_4_8818) * e_2_8810));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8814 + 50.0)) * m_3982.gy_.r().getf(y_3_8824));;
                        v_4_8818 = (v_4_8818 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8818))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8819 = ((((i64f(m::floor(((v_4_8818 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8819 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8819 = 7.99;;
                        }
                        k_3996 = (v_5_8819 - ((i32f(v_5_8819) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8819) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8818) | i32i(0));;
                        v_4_8818 = (v_4_8818 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8818 } else { (if (v_4_8818 > 0.68) { ((v_4_8818 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8820 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8820 = (v_6_8820 + ((hz_4010.get(0) - v_6_8820) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8820 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8821 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8821 = (v_7_8821 + ((hz_4010.get(1) - v_7_8821) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8821 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8822 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8822 = (v_8_8822 + ((hz_4010.get(2) - v_8_8822) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8822 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8814 = x_3_8814 + 1.0;
            }
            y_3_8824 = y_3_8824 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8825 = f_3974.y0_.get();;
            'l5: while (y_4_8825 < Y_3987) {
                x_4_8815 = f_3974.x0_.get();;
                'l6: while (x_4_8815 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8830 = (x_4_8815 - (X_3986 as f64));;
                        if ((p_3_8830 < (-L_4006)) || (p_3_8830 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8830 < 0.0) || (p_3_8830 >= w_3984)) {
                            E_2_8827 = m_3982.en_.r().get((if (p_3_8830 < 0.0) { 0 } else { 1 }));;
                            q_2_8828 = (if (p_3_8830 < 0.0) { (-1.0 - p_3_8830) } else { (p_3_8830 - w_3984) });;
                            if ((E_2_8827.k_.r().getf(q_2_8828) * m_3982.a_.r().get(E_2_8827.p_.r().getif(q_2_8828))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8830) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8833 = (((y_4_8825 * bw_3976) + x_4_8815) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8833 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8837 = (((Y_3987 * bw_3976) + x_4_8815) * 3.0);;
                        buf_3975.setif(j_3_8833, buf_3975.getif(i_3_8837));;
                        buf_3975.setif((j_3_8833 + 1.0), buf_3975.getif((i_3_8837 + 1.0)));;
                        buf_3975.setif((j_3_8833 + 2.0), buf_3975.getif((i_3_8837 + 2.0)));;
                    }
                    x_4_8815 = x_4_8815 + 1.0;
                }
                y_4_8825 = y_4_8825 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_999(&self) {
        let mut y_6925: i64 = 0;
        let mut x_6926: i64 = 0;
        let mut q_6927: f64 = f64::NAN;
        let mut c_6928: Arr<f64> = <Arr<f64>>::u();
        let mut a_6929: f64 = f64::NAN;
        let mut hi_6930: Arr<f64> = <Arr<f64>>::u();
        let mut md_6931: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6932: Arr<f64> = <Arr<f64>>::u();
        let mut n_6933: i64 = 0;
        let mut y_2_10206: i64 = 0;
        let mut y_3_10207: i64 = 0;
        let mut q_3_10209: f64 = f64::NAN;
        let mut a_2_10211: f64 = f64::NAN;
        y_6925 = 0;;
        'l1: while (y_6925 < (24 + 1)) {
            q_6927 = (((y_6925 as f64) / 24.0) * 2.0);;
            c_6928 = (if (q_6927 < 1.0) { self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), q_6927) } else { self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), m::min(1.0, (q_6927 - 1.0))) });;
            self.f_hl_942_0(0, y_6925, 128, &c_6928, f64::NAN);
            y_6925 = y_6925 + 1;
        }
        self.f_stars_998();
        a_6929 = ((self.g_SUN_6403.get() * (1.0 - self.g_N_6390.get())) * (1.0 - self.f_sm_948((self.g_w1_6394.r().d[1].get() * 2.0))));;
        x_6926 = i64f(m::round(self.f_lerp_937_1(86, 114, self.f_sm_948((self.g_U_6389.get() + self.g_N_6390.get())))));;
        y_2_10206 = i64f(m::round((((self.f_lerp_937_1(8, 19, self.f_sm_948((self.g_U_6389.get() + self.g_N_6390.get()))) + (self.g_N_6390.get() * 16.0)) + ((1.0 - self.f_clamp_936_0(((self.g_SUN_6403.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6389.get() > 0.5) { 14 } else { (-40) }) as f64))) - ((40.0 * self.f_sm_948(self.g_S_6391.r().d[11].get())) * self.g_D_6388.get()))));;
        if (a_6929 > 0.02) {
            self.f_glow_947_0(x_6926, y_2_10206, (if (self.g_U_6389.get() > 0.3) { 34 } else { 13 }), &self.f_mix_939(&Arr::of(vec![255.0, 240.0, 176.0]), &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 152.0, 64.0]), 0.5), self.g_U_6389.get()), ((0.26 + (0.2 * self.g_U_6389.get())) * a_6929));
            self.f_disc_944_0(x_6926, y_2_10206, (4 + i64f(m::round((2.0 * self.g_U_6389.get())))), &self.f_mix_939(&self.g_SK_6396.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 168.0]), &Arr::of(vec![255.0, 250.0, 216.0]), self.g_U_6389.get()), self.f_clamp_936_1((a_6929 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6390.get() * self.g_MOON_6404.get()) > 0.03) {
            y_3_10207 = (11 + i64f(m::round(((1.0 - self.g_N_6390.get()) * 22.0))));;
            self.f_glow_947_0(84, y_3_10207, 15, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.36 * self.g_N_6390.get()) * self.g_MOON_6404.get()) * (1.0 - self.f_sm_948((self.g_w1_6394.r().d[1].get() * 2.0)))));
            self.f_disc_944_0(84, y_3_10207, 4, &self.f_mix_939(&self.g_SK_6396.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_1((self.g_MOON_6404.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6394.r().d[1].get() * 2.0))));
            if ((self.g_MOON_6404.get() > 0.6) && (self.g_w1_6394.r().d[1].get() < 0.2)) {
                self.f_rect_940_1((84 + 1), (y_3_10207 - 2), 2, 2, [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_941_0((84 - 2), (y_3_10207 + 2), [224.0, 216.0, 200.0], f64::NAN);
            }
        }
        hi_6930 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 244.0, 216.0]), 0.4), self.g_U_6389.get()), &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6390.get());;
        md_6931 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![228.0, 240.0, 248.0])), &self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.45), self.g_U_6389.get()), &self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.5), self.g_N_6390.get());;
        lo_6932 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![184.0, 212.0, 236.0])), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.75), self.g_U_6389.get()), &self.f_mix_939(&self.g_SK_6396.r().get(0), &self.g_SK_6396.r().get(1), 0.8), self.g_N_6390.get());;
        n_6933 = 0;;
        'l2: while (n_6933 < self.g_CN_6482.len()) {
            q_3_10209 = self.g_S_6391.r().m_.r().get(n_6933);;
            if ((q_3_10209 < 129.0) && (q_3_10209 > -80.0)) {
                self.f_cloud_995(&self.g_CLOUD_6475.dg(self.g_CN_6482.get(n_6933)), i64f(m::round((q_3_10209 + (m::sin(((self.g_t_6392.get() * 0.05) + (n_6933 as f64))) * 2.0)))), &hi_6930, &md_6931, &lo_6932);
            }
            n_6933 = n_6933 + 1;
        }
        a_2_10211 = self.g_w1_6394.r().d[3].get();;
        if (a_2_10211 > 0.03) {
            self.f_streaks_997(2, (a_2_10211 * 0.5), &self.f_mix_939(&self.g_SK_6396.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 17, 21, 1.4, 3);
        }
        self.f_overcast_1001();
        if tr(self.g_S_6391.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6391.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6388.get(), self.g_U_6389.get(), self.g_N_6390.get()], &self.g_SK_6396.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_rainbow_1003(&self) {
        let mut a_6951: f64 = f64::NAN;
        let mut cols_6952: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6953: i64 = 0;
        let mut i_6954: i64 = 0;
        let mut r_6955: i64 = 0;
        let mut d_6956: i64 = 0;
        let mut y_6957: i64 = 0;
        a_6951 = (self.g_S_6391.r().d[10].get() * self.g_D_6388.get());
        if (a_6951 < 0.02) {
            return;
        }
        cols_6952 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);;
        x_6953 = 18;;
        'l1: while (x_6953 < 126) {
            i_6954 = 0;;
            'l2: while (i_6954 < 6) {
                'c2: {
                    r_6955 = (54 - i_6954);;
                    d_6956 = ((r_6955 * r_6955) - ((x_6953 - 72) * (x_6953 - 72)));;
                    if (d_6956 < 0) {
                        break 'c2;
                    }
                    y_6957 = i64f(m::round((58.0 - m::sqrt((d_6956 as f64)))));;
                    if (y_6957 < (24 + 1)) {
                        self.f_px_941_0(x_6953, y_6957, cols_6952.get(i_6954), (a_6951 * 0.5));
                    }
                }
                i_6954 = i_6954 + 1;
            }
            x_6953 = x_6953 + 1;
        }
    }

    fn f_px_941_1(&self, x_6567: i64, y_6568: i64, c_6569: &Arr<f64>, a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569.clone();
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = x_6567;;
        y_2_10009 = y_6568;;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569.get(0));;
            l_g_fb_5.set((p_6571 + 1), c_6569.get(1));;
            l_g_fb_5.set((p_6571 + 2), c_6569.get(2));;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569.get(0) - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569.get(1) - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569.get(2) - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_airship_1004(&self) {
        let mut x_6958: i64 = 0;
        let mut y_6959: i64 = 0;
        let mut i_6960: i64 = 0;
        let mut h_6961: i64 = 0;
        let mut a_6963: Arr<f64> = <Arr<f64>>::u();
        let mut b_6964: Arr<f64> = <Arr<f64>>::u();
        let mut c_6965: Arr<f64> = <Arr<f64>>::u();
        let mut d_6966: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10225: i64 = 0;
        let mut i_3_10226: i64 = 0;
        let mut i_4_10227: i64 = 0;
        x_6958 = i64f(m::round(self.g_S_6391.r().d[30].get()));
        y_6959 = (8 + i64f(m::round((m::sin((self.g_t_6392.get() * 0.3)) * 1.0))));
        a_6963 = self.f_A_955(&Arr::of(vec![255.0, 244.0, 232.0]), 0.25);
        b_6964 = self.f_A_955(&Arr::of(vec![228.0, 208.0, 216.0]), 0.25);
        c_6965 = self.f_A_955(&Arr::of(vec![184.0, 156.0, 184.0]), 0.25);
        d_6966 = self.f_A_955(&Arr::of(vec![255.0, 128.0, 164.0]), 0.25);
        if ((x_6958 > 132) || (x_6958 < (-40))) {
            return;
        }
        i_6960 = 0;;
        'l1: while (i_6960 < 5) {
            self.f_hl_942_0(((x_6958 + 24) + i_6960), ((y_6959 - 2) - i_6960), ((7 - i_6960) + (if (i_6960 > 2) { 1 } else { 0 })), &d_6966, f64::NAN);
            self.f_hl_942_0(((x_6958 + 24) + i_6960), ((y_6959 + 2) + i_6960), ((7 - i_6960) + (if (i_6960 > 2) { 1 } else { 0 })), &d_6966, f64::NAN);
            i_6960 = i_6960 + 1;
        }
        i_2_10225 = 0;;
        'l2: while (i_2_10225 < 31) {
            h_6961 = i64f(m::round(self.g_AH_6486.get(i_2_10225)));;
            self.f_vl_943_0((x_6958 + i_2_10225), (y_6959 - h_6961), ((h_6961 * 2) + 1), &b_6964, f64::NAN);
            self.f_vl_943_0((x_6958 + i_2_10225), (y_6959 - h_6961), 1.max(i64f(m::round(((h_6961 as f64) * 0.7)))), &a_6963, f64::NAN);
            if (h_6961 > 1) {
                self.f_vl_943_0((x_6958 + i_2_10225), (y_6959 + i64f(m::round(((h_6961 as f64) * 0.5)))), ((h_6961 - i64f(m::round(((h_6961 as f64) * 0.5)))) + 1), &c_6965, f64::NAN);
            }
            if (((((i_2_10225 == 9) || (i_2_10225 == 10)) || (i_2_10225 == 20)) || (i_2_10225 == 21)) && (h_6961 > 2)) {
                self.f_vl_943_0((x_6958 + i_2_10225), (y_6959 - h_6961), ((h_6961 * 2) + 1), &d_6966, f64::NAN);
            }
            i_2_10225 = i_2_10225 + 1;
        }
        self.f_hl_942_0((x_6958 + 28), y_6959, 5, &d_6966, f64::NAN);
        self.f_rect_940_0((x_6958 + 9), (y_6959 + 6), 12, 1, &c_6965, f64::NAN);
        self.f_rect_940_0((x_6958 + 9), (y_6959 + 7), 12, 2, &self.f_A_955(&Arr::of(vec![92.0, 136.0, 168.0]), 0.2), f64::NAN);
        i_3_10226 = 0;;
        'l3: while (i_3_10226 < 13) {
            if (self.f_hsh_938_1(((i_3_10226 as f64) * 3.3)) > 0.3) {
                self.f_px_941_1(((x_6958 + 9) + i_3_10226), (y_6959 + 6), &self.f_A_955(&(if ((i_3_10226 % 4) != 0) { Arr::of(vec![108.0, 200.0, 120.0]) } else { Arr::of(vec![255.0, 144.0, 184.0]) }), 0.2), f64::NAN);
            }
            i_3_10226 = i_3_10226 + 1;
        }
        if (self.g_NLIT_6410.get() > 0.2) {
            i_4_10227 = 0;;
            'l4: while (i_4_10227 < 4) {
                self.f_px_941_0(((x_6958 + 10) + (i_4_10227 * 3)), (y_6959 + 8), [255.0, 224.0, 152.0], self.g_NLIT_6410.get());
                i_4_10227 = i_4_10227 + 1;
            }
            self.f_px_941_0(x_6958, y_6959, [255.0, 112.0, 96.0], (0.6 * self.g_NLIT_6410.get()));
        }
    }

    fn f_blit_992_0(&self, s_6865: &R<S10>, off_6866: i64, P_6867: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6868: i64 = 0;
        let mut x_6869: i64 = 0;
        let mut p_6870: f64 = f64::NAN;
        let mut v_6871: i64 = 0;
        let mut r_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut m_6874: Ta<u8> = <Ta<u8>>::u();
        let mut o_6875: f64 = f64::NAN;
        let mut off_2_10185: f64 = f64::NAN;
        w_6873 = s_6865.w_.get();
        m_6874 = s_6865.m_.get();
        off_2_10185 = self.f_wrap_950_0(off_6866, w_6873);;
        y_6868 = 0;;
        'l1: while ((y_6868 as f64) < s_6865.h_.get()) {
            p_6870 = (((s_6865.y0_.get() + (y_6868 as f64)) * 128.0) * 3.0);;
            r_6872 = ((y_6868 as f64) * w_6873);;
            o_6875 = off_2_10185;;
            x_6869 = 0;;
            'l2: while (x_6869 < 128) {
                v_6871 = (m_6874.getif((r_6872 + o_6875)) * 3);;
                if (v_6871 != 0) {
                    l_g_fb_5.setf(p_6870, P_6867.get(v_6871));;
                    l_g_fb_5.setf((p_6870 + 1.0), P_6867.get((v_6871 + 1)));;
                    l_g_fb_5.setf((p_6870 + 2.0), P_6867.get((v_6871 + 2)));;
                }
                if ({ o_6875 = o_6875 + 1.0; o_6875 } == w_6873) {
                    o_6875 = 0.0;;
                }
                x_6869 = x_6869 + 1; p_6870 = (p_6870 + 3.0);;
            }
            y_6868 = y_6868 + 1;
        }
    }

    fn f_path_1007_0(&self, x0_6985: i64, a_6986: f64, col_6987: &Arr<f64>) {
        let mut y_6988: i64 = 0;
        let mut q_6989: i64 = 0;
        let mut n_6990: f64 = f64::NAN;
        let mut m_6991: f64 = f64::NAN;
        let mut w_6992: i64 = 0;
        let mut s_6993: f64 = f64::NAN;
        y_6988 = (24 + 1);
        'l1: while (y_6988 < 54) {
            q_6989 = (y_6988 - 24);
            n_6990 = m::sin(((self.g_t_6392.get() * 1.2) + ((y_6988 as f64) * 1.7)));
            m_6991 = m::sin((((self.g_t_6392.get() * 0.9) + ((y_6988 as f64) * 2.9)) + 1.0));
            w_6992 = (5 + i64f(m::round((((q_6989 as f64) * 0.3) + (2.2 * n_6990)))));
            s_6993 = (1.0 - (self.g_chop_6416.get() * 0.35));
            self.f_hl_942_0(i64f(m::round((((x0_6985 as f64) - ((w_6992 as f64) / 2.0)) + (m_6991 * (0.4 + ((q_6989 as f64) * 0.09)))))), y_6988, w_6992, &col_6987, ((a_6986 * 0.85) * s_6993));
            if (((i32i(y_6988) & i32i(1)) != 0) && (m_6991 > 0.0)) {
                self.f_hl_942_0(i64f(m::round((((x0_6985 + (if (n_6990 > 0.0) { 6 } else { (-10) })) as f64) + ((q_6989 as f64) * 0.1)))), y_6988, 4, &col_6987, ((a_6986 * 0.5) * s_6993));
            }
            y_6988 = y_6988 + 1;
        }
    }

    fn f_crest_1006_0(&self, x_6978: i64, y_6979: i64, w_6980: f64, c_6981: &Arr<f64>) {
        let mut i_6982: i64 = 0;
        let mut u_6983: f64 = f64::NAN;
        let mut n_6984: i64 = 0;
        u_6983 = (0.5 + (0.5 * m::sin((((self.g_t_6392.get() * 1.1) + ((x_6978 as f64) * 0.07)) + (y_6979 as f64)))));
        n_6984 = i64f(m::round((w_6980 * u_6983)));
        if (u_6983 < 0.25) {
            return;
        }
        i_6982 = 0;;
        'l1: while (i_6982 < n_6984) {
            self.f_px_941_1((x_6978 + i_6982), (y_6979 - (if (((i_6982 as f64) > ((n_6984 as f64) * 0.3)) && ((i_6982 as f64) < ((n_6984 as f64) * 0.75))) { 1 } else { 0 })), &c_6981, (self.g_chop_6416.get() * 0.9));
            i_6982 = i_6982 + 1;
        }
        self.f_hl_942_0(((x_6978 + n_6984) + 1), y_6979, 3, &c_6981, (0.4 * self.g_chop_6416.get()));
    }

    fn f_sea_1005(&self) {
        let mut y_6967: i64 = 0;
        let mut q_6968: f64 = f64::NAN;
        let mut c_6969: Arr<f64> = <Arr<f64>>::u();
        let mut i_6970: i64 = 0;
        let mut x_6971: f64 = f64::NAN;
        let mut w_6972: i64 = 0;
        let mut f_6973: f64 = f64::NAN;
        let mut top_6974: Arr<f64> = <Arr<f64>>::u();
        let mut deep_6975: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6976: Arr<f64> = <Arr<f64>>::u();
        let mut ic_6977: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10229: i64 = 0;
        let mut q_3_10231: f64 = f64::NAN;
        top_6974 = self.f_mix_939(&self.g_SK_6396.r().get(2), &self.g_WQ_6399.get(), 0.45);
        deep_6975 = self.f_mix_939(&self.g_WQ_6399.get(), &Arr::of(vec![16.0, 48.0, 104.0]), (0.12 + (0.1 * self.g_D_6388.get())));
        lt_6976 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        ic_6977 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![244.0, 250.0, 255.0]), 0.6);
        y_6967 = (24 + 1);;
        'l1: while (y_6967 < 54) {
            q_6968 = ((i64f(m::floor((m::pow((((y_6967 - 24) as f64) / 24.0), 0.7) * 7.0))) as f64) / 7.0);;
            c_6969 = (if (q_6968 < 0.5) { self.f_mix_939(&top_6974, &self.g_WQ_6399.get(), (q_6968 * 2.0)) } else { self.f_mix_939(&self.g_WQ_6399.get(), &deep_6975, ((q_6968 * 2.0) - 1.0)) });;
            self.f_hl_942_0(0, y_6967, 128, &c_6969, f64::NAN);
            y_6967 = y_6967 + 1;
        }
        self.f_hl_942_0(0, (24 + 1), 128, &self.f_mix_939(&top_6974, &deep_6975, 0.3), 0.5);
        if ((self.g_U_6389.get() * self.g_SUN_6403.get()) > 0.05) {
            self.f_path_1007_0(114, (self.g_U_6389.get() * self.g_SUN_6403.get()), &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 240.0, 168.0]), 0.5));
        }
        if ((self.g_N_6390.get() * self.g_MOON_6404.get()) > 0.05) {
            self.f_path_1007_0(84, ((self.g_N_6390.get() * self.g_MOON_6404.get()) * 0.9), &self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])));
        }
        i_6970 = 0;;
        'l2: while (i_6970 < 30) {
            q_3_10231 = self.f_hsh_938_1(((i_6970 as f64) * 5.7));;
            y_2_10229 = ((24 + 2) + i64f(m::floor((q_3_10231 * 12.0))));;
            f_6973 = (0.13 + (((y_2_10229 - 24) as f64) * 0.022));;
            x_6971 = (self.f_wrap_950_2((((self.f_hsh_938_1(((i_6970 as f64) * 3.9)) * 170.0) - (self.g_VS_6419.get() * f_6973)) - ((self.g_t_6392.get() * self.g_WD_6405.get()) * 3.0)), 170) - 26.0);;
            w_6972 = (5 + i64f(m::round((q_3_10231 * 13.0))));;
            if ((self.g_cv_6412.get() > 0.02) && ((i_6970 % 2) != 0)) {
                self.f_hl_942_0(i64f(m::round(x_6971)), y_2_10229, i64f(m::round(((w_6972 as f64) * 1.3))), &ic_6977, self.f_sm_948(((self.g_cv_6412.get() * 1.6) - (0.6 * self.f_hsh_938_0(i_6970)))));
            } else {
                self.f_hl_942_0(i64f(m::round(x_6971)), y_2_10229, w_6972, &(if ((i_6970 % 3) != 0) { lt_6976.clone() } else { deep_6975.clone() }), (if ((i_6970 % 3) != 0) { (0.3 + (((0.35 * self.g_D_6388.get()) * self.g_SUN_6403.get()) * (0.5 + (0.5 * m::sin(((self.g_t_6392.get() * 1.3) + ((i_6970 * 2) as f64))))))) } else { 0.3 }));
            }
            if (((self.g_chop_6416.get() > 0.05) && ((i_6970 % 3) == 0)) && (y_2_10229 > (24 + 3))) {
                self.f_crest_1006_0(i64f(m::round((x_6971 + 4.0))), y_2_10229, (6.0 + ((w_6972 as f64) * 0.6)), &self.f_mix_939(&lt_6976, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5));
            }
            i_6970 = i_6970 + 1;
        }
    }

    fn f_bank_1019(&self, y0_7124: i64, y1_7125: i64, f_7126: f64, sd_7127: i64, a_7128: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7129: i64 = 0;
        let mut y_7130: i64 = 0;
        let mut q_7131: f64 = f64::NAN;
        let mut c_7132: Arr<f64> = <Arr<f64>>::u();
        let mut p_7133: i64 = 0;
        let mut u_7134: f64 = f64::NAN;
        let mut o_7135: f64 = f64::NAN;
        let mut u_2_10338: f64 = f64::NAN;
        if (a_7128 < 0.02) {
            return;
        }
        c_7132 = self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.6);
        o_7135 = ((self.g_VS_6419.get() * f_7126) + (self.g_t_6392.get() * 1.5));
        x_7129 = 0;;
        'l1: while (x_7129 < 128) {
            q_7131 = (((y0_7124 as f64) + (9.0 * (self.f_n1_949_0((((x_7129 as f64) + o_7135) / 26.0), sd_7127) - 0.5))) + (4.0 * (self.f_n1_949_0((((x_7129 as f64) + (o_7135 * 1.1)) / 9.0), (sd_7127 + 1)) - 0.5)));;
            y_7130 = 0.max(i64f(m::floor(q_7131)));;
            'l2: while (y_7130 < y1_7125) {
                u_7134 = (self.f_clamp_936_0(((((y_7130 as f64) - q_7131) / ((y1_7125 - y0_7124) as f64)) * 1.7), 0, 1) * a_7128);;
                u_2_10338 = ((i64f(m::round((u_7134 * 6.0))) as f64) / 6.0);;
                p_7133 = (((y_7130 * 128) + x_7129) * 3);;
                { let t0 = p_7133; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7132.get(0) - (l_g_fb_5.geti(p_7133) as f64)) * u_2_10338)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7133 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7132.get(1) - (l_g_fb_5.geti((p_7133 + 1)) as f64)) * u_2_10338)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7133 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7132.get(2) - (l_g_fb_5.geti((p_7133 + 2)) as f64)) * u_2_10338)); l_g_fb_5.set(t6, t8);  };
                y_7130 = y_7130 + 1;
            }
            x_7129 = x_7129 + 1;
        }
    }

    fn f_at_994_0(&self, o_6888: f64, f_6889: f64, L_6890: i64) -> f64 {
        let mut x_6891: f64 = f64::NAN;
        x_6891 = self.f_wrap_950_2((o_6888 - (i64f(m::round((self.g_VS_6419.get() * f_6889))) as f64)), L_6890);
        return (if (x_6891 > ((L_6890 - 190) as f64)) { (x_6891 - (L_6890 as f64)) } else { x_6891 });
    }

    fn f_px_941_2(&self, x_6567: f64, y_6568: f64, c_6569: &Arr<f64>, a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569.clone();
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = i64f(m::floor(x_6567));;
        y_2_10009 = i64f(m::floor(y_6568));;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569.get(0));;
            l_g_fb_5.set((p_6571 + 1), c_6569.get(1));;
            l_g_fb_5.set((p_6571 + 2), c_6569.get(2));;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569.get(0) - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569.get(1) - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569.get(2) - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_940_3(&self, x_6551: f64, y_6552: f64, w_6553: i64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_stroke_946(&self, x0_6603: f64, y0_6604: f64, x1_6605: f64, y1_6606: f64, th_6607: f64, c_6608: &Arr<f64>, a_6609: f64) {
        let mut ax_6610: i64 = 0;
        let mut bx_6611: i64 = 0;
        let mut ay_6612: i64 = 0;
        let mut by_6613: i64 = 0;
        let mut x_6614: i64 = 0;
        let mut y_6615: i64 = 0;
        let mut dx_6616: f64 = f64::NAN;
        let mut dy_6617: f64 = f64::NAN;
        let mut L_6618: f64 = f64::NAN;
        let mut u_6619: f64 = f64::NAN;
        let mut ex_6620: f64 = f64::NAN;
        let mut ey_6621: f64 = f64::NAN;
        let mut d_6622: f64 = f64::NAN;
        ax_6610 = i64f(m::floor((m::min(x0_6603, x1_6605) - 1.0)));
        bx_6611 = i64f(m::ceil((m::max(x0_6603, x1_6605) + 1.0)));
        ay_6612 = i64f(m::floor((m::min(y0_6604, y1_6606) - 1.0)));
        by_6613 = i64f(m::ceil((m::max(y0_6604, y1_6606) + 1.0)));
        dx_6616 = (x1_6605 - x0_6603);
        dy_6617 = (y1_6606 - y0_6604);
        L_6618 = ((dx_6616 * dx_6616) + (dy_6617 * dy_6617));
        y_6615 = ay_6612;;
        'l1: while (y_6615 <= by_6613) {
            x_6614 = ax_6610;;
            'l2: while (x_6614 <= bx_6611) {
                u_6619 = self.f_clamp_936_0((((((x_6614 as f64) - x0_6603) * dx_6616) + (((y_6615 as f64) - y0_6604) * dy_6617)) / L_6618), 0, 1);;
                ex_6620 = (((x_6614 as f64) - x0_6603) - (u_6619 * dx_6616));;
                ey_6621 = (((y_6615 as f64) - y0_6604) - (u_6619 * dy_6617));;
                d_6622 = (((th_6607 * (1.1 - (0.5 * u_6619))) + 0.5) - m::sqrt(((ex_6620 * ex_6620) + (ey_6621 * ey_6621))));;
                if (d_6622 > 0.0) {
                    self.f_px_941_1(x_6614, y_6615, &c_6608, (m::min(1.0, d_6622) * a_6609));
                }
                x_6614 = x_6614 + 1;
            }
            y_6615 = y_6615 + 1;
        }
    }

    fn f_px_941_3(&self, x_6567: f64, y_6568: f64, c_6569: [f64; 3], a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569;
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = i64f(m::floor(x_6567));;
        y_2_10009 = i64f(m::floor(y_6568));;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569[0]);;
            l_g_fb_5.set((p_6571 + 1), c_6569[1]);;
            l_g_fb_5.set((p_6571 + 2), c_6569[2]);;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569[0] - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569[1] - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569[2] - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_mills_1016(&self) {
        let mut i_7100: i64 = 0;
        let mut m_7101: [f64; 5] = <[f64; 5]>::u();
        let mut x_7102: f64 = f64::NAN;
        let mut k_7103: f64 = f64::NAN;
        let mut a_7104: f64 = f64::NAN;
        let mut c_7105: Arr<f64> = <Arr<f64>>::u();
        let mut d_7106: Arr<f64> = <Arr<f64>>::u();
        let mut r_7107: f64 = f64::NAN;
        let mut k_2_10324: i64 = 0;
        c_7105 = self.f_A_955(&Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        d_7106 = self.f_A_955(&Arr::of(vec![180.0, 196.0, 220.0]), 0.4);
        i_7100 = 0;;
        'l1: while (i_7100 < self.g_MIL_6438.r().len()) {
            'c1: {
                m_7101 = self.g_MIL_6438.r().get(i_7100);;
                x_7102 = self.f_at_994_0(m_7101[1], 0.2, 600);;
                if ((x_7102 < -10.0) || (x_7102 > ((128 + 10) as f64))) {
                    break 'c1;
                }
                k_7103 = m_7101[2];;
                'l2: while (k_7103 < 31.0) {
                    self.f_px_941_2(x_7102, k_7103, &c_7105, f64::NAN);
                    if (k_7103 > 21.0) {
                        self.f_px_941_2((x_7102 - 1.0), k_7103, &d_7106, f64::NAN);
                    }
                    k_7103 = k_7103 + 1.0;
                }
                self.f_rect_940_3((x_7102 - 1.0), (m_7101[2] - 1.0), 2, 2, &c_7105, f64::NAN);
                a_7104 = (self.g_S_6391.r().d[29].get() + m_7101[4]);;
                k_2_10324 = 0;;
                'l3: while (k_2_10324 < 3) {
                    r_7107 = (a_7104 + (((k_2_10324 as f64) * 6.283185307179586) / 3.0));;
                    self.f_stroke_946(x_7102, m_7101[2], (x_7102 + (m::sin(r_7107) * m_7101[3])), (m_7101[2] - (m::cos(r_7107) * m_7101[3])), 0.42, &c_7105, 0.95);
                    k_2_10324 = k_2_10324 + 1;
                }
                if (self.g_N_6390.get() > 0.2) {
                    self.f_px_941_3(x_7102, (m_7101[2] - 1.0), [255.0, 108.0, 96.0], (self.g_N_6390.get() * (0.5 + (0.4 * m::sin((self.g_t_6392.get() * 1.5))))));
                }
            }
            i_7100 = i_7100 + 1;
        }
    }

    fn f_blit_992_1(&self, s_6865: &R<S11>, off_6866: i64, P_6867: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6868: i64 = 0;
        let mut x_6869: i64 = 0;
        let mut p_6870: f64 = f64::NAN;
        let mut v_6871: i64 = 0;
        let mut r_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut m_6874: Ta<u8> = <Ta<u8>>::u();
        let mut o_6875: f64 = f64::NAN;
        let mut off_2_10185: f64 = f64::NAN;
        w_6873 = s_6865.w_.get();
        m_6874 = s_6865.m_.get();
        off_2_10185 = self.f_wrap_950_0(off_6866, w_6873);;
        y_6868 = 0;;
        'l1: while ((y_6868 as f64) < s_6865.h_.get()) {
            p_6870 = (((s_6865.y0_.get() + (y_6868 as f64)) * 128.0) * 3.0);;
            r_6872 = ((y_6868 as f64) * w_6873);;
            o_6875 = off_2_10185;;
            x_6869 = 0;;
            'l2: while (x_6869 < 128) {
                v_6871 = (m_6874.getif((r_6872 + o_6875)) * 3);;
                if (v_6871 != 0) {
                    l_g_fb_5.setf(p_6870, P_6867.get(v_6871));;
                    l_g_fb_5.setf((p_6870 + 1.0), P_6867.get((v_6871 + 1)));;
                    l_g_fb_5.setf((p_6870 + 2.0), P_6867.get((v_6871 + 2)));;
                }
                if ({ o_6875 = o_6875 + 1.0; o_6875 } == w_6873) {
                    o_6875 = 0.0;;
                }
                x_6869 = x_6869 + 1; p_6870 = (p_6870 + 3.0);;
            }
            y_6868 = y_6868 + 1;
        }
    }

    fn f_gust_957(&self, x_6669: f64) -> f64 {
        let mut u_6670: f64 = f64::NAN;
        let mut n_6671: i64 = 0;
        u_6670 = (((self.g_t_6392.get() * 34.0) - x_6669) / 170.0);
        n_6671 = i64f(m::floor(u_6670));
        u_6670 = (u_6670 - (n_6671 as f64));;
        return self.f_clamp_936_0((0.2 + ((0.6 + (0.35 * self.f_hsh_938_1(((n_6671 as f64) * 3.1)))) * (if (u_6670 < 0.22) { self.f_sm_948((u_6670 / 0.22)) } else { self.f_sm_948(((1.0 - u_6670) / 0.6)) }))), 0, 1);
    }

    fn f_vines_1013(&self, lay_7063: i64) {
        let mut i_7064: i64 = 0;
        let mut e_7065: [f64; 5] = <[f64; 5]>::u();
        let mut x_7066: f64 = f64::NAN;
        let mut j_7067: i64 = 0;
        let mut g_7068: f64 = f64::NAN;
        let mut sn_7069: f64 = f64::NAN;
        let mut a_7070: Arr<f64> = <Arr<f64>>::u();
        let mut b_7071: Arr<f64> = <Arr<f64>>::u();
        let mut fa_7072: Arr<f64> = <Arr<f64>>::u();
        let mut wh_7073: Arr<f64> = <Arr<f64>>::u();
        let mut x2_7074: i64 = 0;
        let mut x1_7075: i64 = 0;
        let mut x_2_10299: f64 = f64::NAN;
        sn_7069 = self.f_sm_948(self.g_cv_6412.get());
        a_7070 = self.f_A_955(&Arr::of(vec![72.0, 172.0, 116.0]), 0.12);
        b_7071 = self.f_A_955(&Arr::of(vec![108.0, 196.0, 124.0]), 0.12);
        fa_7072 = self.f_A_955(&Arr::of(vec![72.0, 172.0, 116.0]), 0.5);
        wh_7073 = self.f_A_955(&Arr::of(vec![238.0, 246.0, 255.0]), 0.1);
        x2_7074 = i64f(m::round((self.g_VS_6419.get() * 0.5)));
        x1_7075 = i64f(m::round((self.g_VS_6419.get() * 0.2)));
        i_7064 = 0;;
        'l1: while (i_7064 < self.g_VIN_6437.r().len()) {
            'c1: {
                e_7065 = self.g_VIN_6437.r().get(i_7064);;
                if (e_7065[0] != (lay_7063 as f64)) {
                    break 'c1;
                }
                if (lay_7063 == 2) {
                    x_7066 = (e_7065[1] - (x2_7074 as f64));;
                    x_2_10299 = self.f_wrap_950_2(x_7066, 1500);;
                    if (x_2_10299 > 1490.0) {
                        x_2_10299 = (x_2_10299 - 1500.0);;
                    }
                } else {
                    x_2_10299 = self.f_wrap_950_2((e_7065[1] - (x1_7075 as f64)), 600);;
                }
                if (x_2_10299 > ((128 + 3) as f64)) {
                    break 'c1;
                }
                g_7068 = ((self.g_WD_6405.get() * (0.3 + self.f_gust_957(x_2_10299))) + (0.05 * m::sin(((self.g_t_6392.get() * 1.3) + e_7065[1]))));;
                j_7067 = 0;;
                'l2: while ((j_7067 as f64) < e_7065[3]) {
                    self.f_px_941_2((x_2_10299 - ((g_7068 * (j_7067 as f64)) * 0.55)), ((e_7065[2] + (j_7067 as f64)) - ((if ((g_7068 > 0.8) && (j_7067 > 3)) { 1 } else { 0 }) as f64)), &(if ((sn_7069 > (0.4 + (0.5 * self.f_hsh_938_0(i_7064)))) && (j_7067 < 2)) { wh_7073.clone() } else { (if (e_7065[0] == 1.0) { fa_7072.clone() } else { (if tr(e_7065[4]) { a_7070.clone() } else { b_7071.clone() }) }) }), f64::NAN);
                    j_7067 = j_7067 + 1;
                }
            }
            i_7064 = i_7064 + 1;
        }
    }

    fn f_rect_940_4(&self, x_6551: f64, y_6552: i64, w_6553: i64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = y_6552;
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_2(&self, x_6572: f64, y_6573: i64, w_6574: i64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_4(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_glow_947_1(&self, cx_6623: f64, cy_6624: i64, r_6625: i64, col_6626: &Arr<f64>, a_6627: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6628: i64 = 0;
        let mut j_6629: i64 = 0;
        let mut d_6630: i64 = 0;
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut p_6633: i64 = 0;
        let mut r2_6634: i64 = 0;
        let mut cx_2_10021: i64 = 0;
        let mut cy_2_10022: i64 = 0;
        let mut col_2_10023: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10027: f64 = f64::NAN;
        if (a_6627 < 0.02) {
            return;
        }
        col_2_10023 = self.f_C_1(&col_6626);;
        cx_2_10021 = i64f(m::round(cx_6623));;
        cy_2_10022 = cy_6624;;
        r2_6634 = (r_6625 * r_6625);
        j_6629 = (-r_6625);;
        'l1: while (j_6629 <= r_6625) {
            'c1: {
                y_6632 = (cy_2_10022 + j_6629);;
                if ((y_6632 < 0) || (y_6632 >= 64)) {
                    break 'c1;
                }
                i_6628 = (-r_6625);;
                'l2: while (i_6628 <= r_6625) {
                    'c2: {
                        x_6631 = (cx_2_10021 + i_6628);;
                        d_6630 = ((i_6628 * i_6628) + (j_6629 * j_6629));;
                        if (((d_6630 > r2_6634) || (x_6631 < 0)) || (x_6631 >= 128)) {
                            break 'c2;
                        }
                        d_2_10027 = (a_6627 * (1.0 - (m::sqrt((d_6630 as f64)) / (r_6625 as f64))));;
                        p_6633 = (((y_6632 * 128) + x_6631) * 3);;
                        l_g_fb_5.set(p_6633, m::min(255.0, ((l_g_fb_5.geti(p_6633) as f64) + (col_2_10023.get(0) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 1)) as f64) + (col_2_10023.get(1) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 2)) as f64) + (col_2_10023.get(2) * d_2_10027))));;
                    }
                    i_6628 = i_6628 + 1;
                }
            }
            j_6629 = j_6629 + 1;
        }
    }

    fn f_line_945(&self, x0_6590: f64, y0_6591: f64, x1_6592: f64, y1_6593: f64, c_6594: &Arr<f64>, a_6595: f64) {
        let mut dx_6596: i64 = 0;
        let mut dy_6597: i64 = 0;
        let mut sx_6598: i64 = 0;
        let mut sy_6599: i64 = 0;
        let mut e_6600: i64 = 0;
        let mut n_6601: i64 = 0;
        let mut q_6602: i64 = 0;
        let mut x0_2_10011: i64 = 0;
        let mut y0_2_10012: i64 = 0;
        let mut x1_2_10013: i64 = 0;
        let mut y1_2_10014: i64 = 0;
        x0_2_10011 = i64f(m::round(x0_6590));;
        y0_2_10012 = i64f(m::round(y0_6591));;
        x1_2_10013 = i64f(m::round(x1_6592));;
        y1_2_10014 = i64f(m::round(y1_6593));;
        dx_6596 = (x1_2_10013 - x0_2_10011).abs();
        dy_6597 = (-((y1_2_10014 - y0_2_10012).abs()));
        sx_6598 = (if (x0_2_10011 < x1_2_10013) { 1 } else { (-1) });
        sy_6599 = (if (y0_2_10012 < y1_2_10014) { 1 } else { (-1) });
        e_6600 = (dx_6596 + dy_6597);
        n_6601 = 0;
        'l1: loop {
            self.f_px_941_1(x0_2_10011, y0_2_10012, &c_6594, a_6595);
            if (((x0_2_10011 == x1_2_10013) && (y0_2_10012 == y1_2_10014)) || ({ let o_ = n_6601; n_6601 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6602 = (2 * e_6600);;
            if (q_6602 >= dy_6597) {
                e_6600 = (e_6600 + dy_6597);;
                x0_2_10011 = (x0_2_10011 + sx_6598);;
            }
            if (q_6602 <= dx_6596) {
                e_6600 = (e_6600 + dx_6596);;
                y0_2_10012 = (y0_2_10012 + sy_6599);;
            }
        }
    }

    fn f_glow_947_2(&self, cx_6623: f64, cy_6624: f64, r_6625: i64, col_6626: &Arr<f64>, a_6627: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6628: i64 = 0;
        let mut j_6629: i64 = 0;
        let mut d_6630: i64 = 0;
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut p_6633: i64 = 0;
        let mut r2_6634: i64 = 0;
        let mut cx_2_10021: i64 = 0;
        let mut cy_2_10022: i64 = 0;
        let mut col_2_10023: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10027: f64 = f64::NAN;
        if (a_6627 < 0.02) {
            return;
        }
        col_2_10023 = self.f_C_1(&col_6626);;
        cx_2_10021 = i64f(m::round(cx_6623));;
        cy_2_10022 = i64f(m::round(cy_6624));;
        r2_6634 = (r_6625 * r_6625);
        j_6629 = (-r_6625);;
        'l1: while (j_6629 <= r_6625) {
            'c1: {
                y_6632 = (cy_2_10022 + j_6629);;
                if ((y_6632 < 0) || (y_6632 >= 64)) {
                    break 'c1;
                }
                i_6628 = (-r_6625);;
                'l2: while (i_6628 <= r_6625) {
                    'c2: {
                        x_6631 = (cx_2_10021 + i_6628);;
                        d_6630 = ((i_6628 * i_6628) + (j_6629 * j_6629));;
                        if (((d_6630 > r2_6634) || (x_6631 < 0)) || (x_6631 >= 128)) {
                            break 'c2;
                        }
                        d_2_10027 = (a_6627 * (1.0 - (m::sqrt((d_6630 as f64)) / (r_6625 as f64))));;
                        p_6633 = (((y_6632 * 128) + x_6631) * 3);;
                        l_g_fb_5.set(p_6633, m::min(255.0, ((l_g_fb_5.geti(p_6633) as f64) + (col_2_10023.get(0) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 1)) as f64) + (col_2_10023.get(1) * d_2_10027))));;
                        l_g_fb_5.set((p_6633 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6633 + 2)) as f64) + (col_2_10023.get(2) * d_2_10027))));;
                    }
                    i_6628 = i_6628 + 1;
                }
            }
            j_6629 = j_6629 + 1;
        }
    }

    fn f_bolt_1002(&self) {
        let mut i_6940: i64 = 0;
        let mut x_6941: f64 = f64::NAN;
        let mut y_6942: f64 = f64::NAN;
        let mut b_6943: [f64; 3] = <[f64; 3]>::u();
        let mut r_6944: [f64; 3] = <[f64; 3]>::u();
        let mut xs_6945: f64 = f64::NAN;
        let mut d_6946: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut px0_6947: f64 = f64::NAN;
        let mut py0_6948: i64 = 0;
        let mut a_6949: f64 = f64::NAN;
        let mut c_6950: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10216: i64 = 0;
        let mut px0_2_10219: f64 = f64::NAN;
        let mut py0_2_10220: f64 = f64::NAN;
        b_6943 = <[f64; 3]>::u();
        a_6949 = self.f_sm_948(((self.g_fl_6417.get() - 0.1) / 0.3));
        if ((a_6949 < 0.02) || tr((self.g_S_6391.r().d[16].get() % 2.0))) {
            return;
        }
        i_6940 = 0;;
        'l1: while (i_6940 < self.g_ROD_6439.r().len()) {
            'c1: {
                r_6944 = self.g_ROD_6439.r().get(i_6940);;
                if (if (self.g_w1_6394.r().d[1].get() > 0.5) { (r_6944[0] != 0.0) } else { (r_6944[0] != 1.0) }) {
                    break 'c1;
                }
                xs_6945 = self.f_at_994_0(r_6944[1], (if tr(r_6944[0]) { 0.2 } else { 0.12 }), (if tr(r_6944[0]) { 600 } else { 360 }));;
                if ((xs_6945 > 8.0) && (xs_6945 < 122.0)) {
                    b_6943 = r_6944;;
                    x_6941 = xs_6945;;
                }
            }
            i_6940 = i_6940 + 1;
        }
        if !b_6943.some() {
            return;
        }
        y_6942 = b_6943[2];;
        c_6950 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 251.0, 232.0]), 0.8);;
        if tr(b_6943[0]) {
            px0_6947 = (x_6941 + 13.0);;
            py0_6948 = 0;;
            if (y_6942 < 4.0) {
                self.f_hl_942_2((x_6941 - 1.0), 1, 3, &c_6950, a_6949);
                self.f_glow_947_1(x_6941, 1, 13, &Arr::of(vec![255.0, 240.0, 208.0]), (a_6949 * 0.6));
            }
            return;
        }
        px0_2_10219 = 47.0;;
        py0_2_10220 = 8.0;;
        d_6946 = Arr::<[f64; 2]>::of(vec![[53.0, 7.0], [55.0, 9.0], [58.0, 9.0], [x_6941, y_6942]]);;
        i_2_10216 = 0;;
        'l2: while (i_2_10216 < 4) {
            self.f_line_945(px0_2_10219, py0_2_10220, d_6946.at(i_2_10216)[0], d_6946.at(i_2_10216)[1], &c_6950, a_6949);
            px0_2_10219 = d_6946.at(i_2_10216)[0];;
            py0_2_10220 = d_6946.at(i_2_10216)[1];;
            i_2_10216 = i_2_10216 + 1;
        }
        self.f_glow_947_2(x_6941, y_6942, 6, &Arr::of(vec![255.0, 240.0, 208.0]), (a_6949 * 0.5));
    }

    fn f_hl_942_3(&self, x_6572: f64, y_6573: f64, w_6574: i64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_3(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_vl_943_1(&self, x_6577: f64, y_6578: f64, h_6579: i64, c_6580: &Arr<f64>, a_6581: f64) {
        self.f_rect_940_3(x_6577, y_6578, 1, h_6579, &c_6580, a_6581);
    }

    fn f_rect_940_5(&self, x_6551: f64, y_6552: f64, w_6553: f64, h_6554: i64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + i64f(m::ceil(w_6553)));
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555[0];
        g_6565 = c_6555[1];
        b_6566 = c_6555[2];
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_4(&self, x_6572: f64, y_6573: f64, w_6574: f64, c_6575: [f64; 3], a_6576: f64) {
        self.f_rect_940_5(x_6572, y_6573, w_6574, 1, c_6575, a_6576);
    }

    fn f_boats_1008(&self) {
        let mut k_6994: i64 = 0;
        let mut b_6995: [f64; 4] = <[f64; 4]>::u();
        let mut x_6996: f64 = f64::NAN;
        let mut y_6997: f64 = f64::NAN;
        let mut w_6998: f64 = f64::NAN;
        let mut d_6999: i64 = 0;
        let mut i_7000: i64 = 0;
        let mut j_7001: i64 = 0;
        let mut bob_7002: i64 = 0;
        let mut wh_7003: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7004: Arr<f64> = <Arr<f64>>::u();
        let mut li_7005: Arr<f64> = <Arr<f64>>::u();
        let mut h_7006: i64 = 0;
        let mut i_3_10252: i64 = 0;
        k_6994 = 0;
        'l1: while (k_6994 < 4) {
            'c1: {
                b_6995 = self.g_BOAT_6491.get(k_6994);
                x_6996 = self.f_at_994_0((b_6995[0] + self.f_wrap_950_2((self.g_t_6392.get() * b_6995[3]), 600)), 0.27, 600);
                y_6997 = b_6995[1];
                w_6998 = b_6995[2];
                d_6999 = (if (b_6995[3] > 0.0) { 1 } else { (-1) });
                bob_7002 = (if ((m::sin(((self.g_t_6392.get() * (1.0 + self.g_chop_6416.get())) + ((k_6994 * 2) as f64))) * (0.3 + (0.9 * self.g_chop_6416.get()))) > 0.55) { 1 } else { 0 });
                wh_7003 = self.f_A_955(&Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
                sh_7004 = self.f_A_955(&Arr::of(vec![184.0, 196.0, 216.0]), 0.35);
                li_7005 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![92.0, 152.0, 184.0]), 0.35), &Arr::of(vec![255.0, 224.0, 144.0]), self.f_clamp_936_1(self.g_NLIT_6410.get(), 0.0, 1.0));
                if ((x_6996 < -40.0) || (x_6996 > ((128 + 10) as f64))) {
                    break 'c1;
                }
                y_6997 = (y_6997 + (bob_7002 as f64));;
                self.f_hl_942_3((if (d_6999 > 0) { (x_6996 - 9.0) } else { (x_6996 + w_6998) }), (y_6997 + 3.0), 9, &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.55);
                if (k_6994 == 2) {
                    self.f_rect_940_3(x_6996, (y_6997 + 2.0), 9, 1, &wh_7003, f64::NAN);
                    self.f_rect_940_3((x_6996 + 1.0), (y_6997 + 3.0), 7, 1, &sh_7004, f64::NAN);
                    self.f_vl_943_1((x_6996 + 4.0), (y_6997 - 7.0), 9, &sh_7004, f64::NAN);
                    if ((self.g_WD_6405.get() < 0.7) && (self.g_S_6391.r().d[25].get() > 0.03)) {
                        j_7001 = 0;;
                        'l2: while ((j_7001 as f64) < (8.0 * self.g_S_6391.r().d[25].get())) {
                            self.f_hl_942_3((x_6996 + 5.0), ((y_6997 + 1.0) - (j_7001 as f64)), (i64f(m::round((((8 - j_7001) as f64) * 0.6))) + 1), &self.f_A_955(&Arr::of(vec![255.0, 244.0, 224.0]), 0.3), f64::NAN);
                            if (j_7001 < 6) {
                                self.f_hl_942_3(((x_6996 + 1.0) + (i64f(m::round(((j_7001 as f64) * 0.5))) as f64)), ((y_6997 + 1.0) - (j_7001 as f64)), 1.max((3 - i64f(m::round(((j_7001 as f64) * 0.5))))), &self.f_A_955(&Arr::of(vec![255.0, 156.0, 128.0]), 0.3), f64::NAN);
                            }
                            j_7001 = j_7001 + 1;
                        }
                    }
                    break 'c1;
                }
                if (k_6994 == 3) {
                    self.f_rect_940_2(x_6996, (y_6997 + 1.0), w_6998, 3, &self.f_A_955(&Arr::of(vec![60.0, 136.0, 144.0]), 0.35), f64::NAN);
                    self.f_hl_942_1(x_6996, (y_6997 + 1.0), w_6998, &wh_7003, f64::NAN);
                    i_7000 = 2;;
                    'l3: while ((i_7000 as f64) < (w_6998 - 6.0)) {
                        h_7006 = i64f(m::round((1.0 + (3.0 * self.f_n1_949_0(((i_7000 as f64) / 1.8), 77)))));;
                        self.f_vl_943_1((x_6996 + (i_7000 as f64)), ((y_6997 + 1.0) - (h_7006 as f64)), h_7006, &self.f_A_955(&(if (h_7006 > 2) { Arr::of(vec![116.0, 204.0, 124.0]) } else { Arr::of(vec![76.0, 168.0, 116.0]) }), 0.3), f64::NAN);
                        i_7000 = i_7000 + 1;
                    }
                    self.f_rect_940_3(((x_6996 + w_6998) - 5.0), (y_6997 - 2.0), 4, 3, &wh_7003, f64::NAN);
                    self.f_px_941_2(((x_6996 + w_6998) - 4.0), (y_6997 - 1.0), &li_7005, f64::NAN);
                    self.f_px_941_2(((x_6996 + w_6998) - 3.0), (y_6997 - 1.0), &li_7005, f64::NAN);
                    break 'c1;
                }
                self.f_rect_940_2(x_6996, (y_6997 + 1.0), w_6998, 2, &wh_7003, f64::NAN);
                self.f_rect_940_2((x_6996 + 1.0), (y_6997 + 3.0), (w_6998 - 2.0), 1, &self.f_A_955(&(if (k_6994 != 0) { Arr::of(vec![240.0, 120.0, 92.0]) } else { Arr::of(vec![92.0, 120.0, 208.0]) }), 0.35), f64::NAN);
                self.f_rect_940_2((x_6996 + 2.0), (y_6997 - 1.0), (w_6998 - 5.0), 2, &sh_7004, f64::NAN);
                i_3_10252 = 3;;
                'l4: while ((i_3_10252 as f64) < (w_6998 - 5.0)) {
                    self.f_px_941_2((x_6996 + (i_3_10252 as f64)), (y_6997 - 1.0), &li_7005, f64::NAN);
                    i_3_10252 = (i_3_10252 + 2);;
                }
                self.f_hl_942_1((x_6996 + 1.0), (y_6997 - 2.0), (w_6998 - 4.0), &wh_7003, f64::NAN);
                self.f_rect_940_3((x_6996 + (if (d_6999 > 0) { (w_6998 - 9.0) } else { 4.0 })), (y_6997 - 4.0), 5, 2, &wh_7003, f64::NAN);
                self.f_hl_942_3((x_6996 + (if (d_6999 > 0) { (w_6998 - 7.0) } else { 5.0 })), (y_6997 - 4.0), 3, &li_7005, f64::NAN);
                if (self.g_cv_6412.get() > 0.4) {
                    self.f_hl_942_4((x_6996 + 2.0), (y_6997 - 2.0), (w_6998 - 6.0), [255.0, 255.0, 255.0], f64::NAN);
                }
            }
            k_6994 = k_6994 + 1;
        }
    }

    fn f_px_941_4(&self, x_6567: f64, y_6568: i64, c_6569: &Arr<f64>, a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569.clone();
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = i64f(m::floor(x_6567));;
        y_2_10009 = y_6568;;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569.get(0));;
            l_g_fb_5.set((p_6571 + 1), c_6569.get(1));;
            l_g_fb_5.set((p_6571 + 2), c_6569.get(2));;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569.get(0) - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569.get(1) - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569.get(2) - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_fountains_1009(&self) {
        let mut a_7007: f64 = f64::NAN;
        let mut i_7008: i64 = 0;
        let mut k_7009: i64 = 0;
        let mut h_7010: f64 = f64::NAN;
        let mut x_7011: f64 = f64::NAN;
        let mut y_7012: i64 = 0;
        let mut g_7013: f64 = f64::NAN;
        let mut u_7014: f64 = f64::NAN;
        let mut c_7015: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7016: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10257: f64 = f64::NAN;
        let mut u_3_10260: f64 = f64::NAN;
        a_7007 = self.g_S_6391.r().d[24].get();
        c_7015 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72), &self.g_NEO_6470.get(1), (0.3 * self.g_N_6390.get()));
        c2_7016 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6396.r().get(2), &self.g_WQ_6399.get(), 0.35), &self.g_NEO_6470.get(0), (0.45 * self.g_N_6390.get()));
        if (a_7007 < 0.03) {
            return;
        }
        k_7009 = 0;;
        'l1: while (k_7009 < self.g_JET_6493.len()) {
            'c1: {
                x_7011 = self.f_at_994_0(self.g_JET_6493.at(k_7009)[0], 0.5, 1500);;
                if ((x_7011 < -12.0) || (x_7011 > ((128 + 12) as f64))) {
                    break 'c1;
                }
                h_7010 = (a_7007 * (if (k_7009 > 4) { (7.0 + (4.0 * m::sin(((self.g_t_6392.get() * 0.9) + (self.g_JET_6493.at(k_7009)[1] * 1.1))))) } else { ((11.0 + (6.0 * m::sin(((self.g_t_6392.get() * 0.8) + (self.g_JET_6493.at(k_7009)[1] * 1.25))))) + (3.0 * m::sin((self.g_t_6392.get() * 0.37)))) }));;
                g_7013 = ((self.g_WD_6405.get() * self.f_gust_957(x_7011)) * 7.0);;
                y_7012 = 0;;
                'l2: while ((y_7012 as f64) < h_7010) {
                    u_7014 = ((y_7012 as f64) / h_7010);;
                    self.f_px_941_4((x_7011 - ((g_7013 * u_7014) * u_7014)), (33 - y_7012), &c_7015, f64::NAN);
                    if (u_7014 < 0.75) {
                        self.f_px_941_4(((x_7011 + 1.0) - ((g_7013 * u_7014) * u_7014)), (33 - y_7012), &c2_7016, f64::NAN);
                    }
                    if (u_7014 < 0.35) {
                        self.f_px_941_4(((x_7011 - 1.0) - ((g_7013 * u_7014) * u_7014)), (33 - y_7012), &c2_7016, f64::NAN);
                    }
                    y_7012 = y_7012 + 1;
                }
                i_7008 = 0;;
                'l3: while (i_7008 < 8) {
                    'c3: {
                        u_3_10260 = self.f_wrap_950_2((((self.g_t_6392.get() * 0.8) + ((i_7008 as f64) / 8.0)) + ((k_7009 as f64) * 0.31)), 1);;
                        y_2_10257 = ((33.0 - h_7010) + (((u_3_10260 * u_3_10260) * h_7010) * 1.05));;
                        if (y_2_10257 > 34.0) {
                            break 'c3;
                        }
                        self.f_vl_943_0(i64f(m::round((((x_7011 + (((if ((i32i(i_7008) & i32i(1)) != 0) { 1 } else { (-1) }) as f64) * (0.8 + (3.8 * u_3_10260)))) - (g_7013 * (1.0 - (0.2 * u_3_10260)))) - ((g_7013 * u_3_10260) * 0.6)))), i64f(m::round(y_2_10257)), (1 + (if ((i_7008 % 3) != 0) { 1 } else { 0 })), &(if ((i_7008 % 3) != 0) { c2_7016.clone() } else { c_7015.clone() }), f64::NAN);
                    }
                    i_7008 = i_7008 + 1;
                }
                self.f_hl_942_2((x_7011 - 4.0), 34, 9, &c_7015, 0.55);
            }
            k_7009 = k_7009 + 1;
        }
    }

    fn f_falls_1012(&self) {
        let mut i_7046: i64 = 0;
        let mut e_7047: [f64; 4] = <[f64; 4]>::u();
        let mut x_7048: f64 = f64::NAN;
        let mut y_7049: i64 = 0;
        let mut j_7050: i64 = 0;
        let mut w_7051: f64 = f64::NAN;
        let mut q_7052: f64 = f64::NAN;
        let mut v_7053: i64 = 0;
        let mut c_7054: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7055: Arr<f64> = <Arr<f64>>::u();
        let mut ice_7056: Arr<f64> = <Arr<f64>>::u();
        let mut ic2_7057: Arr<f64> = <Arr<f64>>::u();
        let mut fr_7058: bool = false;
        let mut g_7059: f64 = f64::NAN;
        let mut sh_7060: f64 = f64::NAN;
        let mut L_7061: f64 = f64::NAN;
        let mut k_7062: i64 = 0;
        let mut v_2_10290: f64 = f64::NAN;
        let mut k_3_10293: i64 = 0;
        let mut q_3_10296: f64 = f64::NAN;
        c_7054 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75), &self.g_WQ_6399.get(), 0.08);
        c2_7055 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6399.get(), &self.g_SK_6396.r().get(2), 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.18);
        ice_7056 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![220.0, 240.0, 255.0]), 0.1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);
        ic2_7057 = self.f_A_955(&Arr::of(vec![144.0, 184.0, 228.0]), 0.1);
        if (self.g_N_6390.get() > 0.05) {
            c_7054 = self.f_mix_939(&c_7054, &self.g_NEO_6470.get(0), (0.16 * self.g_N_6390.get()));;
            c2_7055 = self.f_mix_939(&c2_7055, &self.g_NEO_6470.get(0), (0.25 * self.g_N_6390.get()));;
        }
        i_7046 = 0;;
        'l1: while (i_7046 < self.g_FAL_6436.r().len()) {
            'c1: {
                e_7047 = self.g_FAL_6436.r().get(i_7046);;
                x_7048 = self.f_at_994_0(e_7047[0], 0.5, 1500);;
                if ((x_7048 < -14.0) || (x_7048 > ((128 + 14) as f64))) {
                    break 'c1;
                }
                w_7051 = (e_7047[3] + (self.g_S_6391.r().d[23].get() * (e_7047[3] + 2.0)));;
                L_7061 = (e_7047[2] - e_7047[1]);;
                j_7050 = i64f(m::floor((((-(self.g_S_6391.r().d[23].get())) * (e_7047[3] + 2.0)) / 2.0)));;
                'l2: while ((j_7050 as f64) < (w_7051 - ((self.g_S_6391.r().d[23].get() * (e_7047[3] + 2.0)) / 2.0))) {
                    'c2: {
                        fr_7058 = ((self.g_cv_6412.get() > (0.3 + (0.6 * self.f_hsh_938_1((((j_7050 as f64) * 3.3) + (i_7046 as f64)))))) || (self.g_S_6391.r().d[26].get() > (0.4 + (0.6 * self.f_hsh_938_1((((j_7050 as f64) * 2.7) + (i_7046 as f64)))))));;
                        g_7059 = ((self.g_WD_6405.get() * (0.4 + self.f_gust_957(x_7048))) * ((self.f_hsh_938_0((j_7050 + (i_7046 * 3))) * 0.6) + 0.7));;
                        if fr_7058 {
                            v_7053 = i64f(m::round((L_7061 * (0.35 + (0.6 * self.f_hsh_938_1((((j_7050 as f64) * 5.1) + ((i_7046 * 2) as f64))))))));;
                            self.f_vl_943_1((x_7048 + (j_7050 as f64)), e_7047[1], v_7053, &(if ((i32i(j_7050) & i32i(1)) != 0) { ice_7056.clone() } else { ic2_7057.clone() }), f64::NAN);
                            if (v_7053 > 4) {
                                self.f_vl_943_1((x_7048 + (j_7050 as f64)), (e_7047[1] + (i64f(m::round(((v_7053 as f64) * 0.3))) as f64)), 2, &(if ((i32i(j_7050) & i32i(1)) != 0) { ic2_7057.clone() } else { ice_7056.clone() }), f64::NAN);
                            }
                            break 'c2;
                        }
                        k_7062 = (if (((j_7050 as f64) <= (((-(self.g_S_6391.r().d[23].get())) * (e_7047[3] + 2.0)) / 2.0)) || ((j_7050 as f64) > ((w_7051 - ((self.g_S_6391.r().d[23].get() * (e_7047[3] + 2.0)) / 2.0)) - 1.5))) { 1 } else { 0 });;
                        y_7049 = 0;;
                        'l3: while ((y_7049 as f64) < L_7061) {
                            'c3: {
                                q_7052 = (((((y_7049 as f64) * 0.11) - (self.g_t_6392.get() * (1.7 + self.g_S_6391.r().d[23].get()))) + (self.f_hsh_938_1(((((i32i(j_7050) >> (1 & 31)) as f64) * 7.7) + ((i_7046 as f64) * 1.3))) * 5.0)) + (((i32i(j_7050) & i32i(1)) as f64) * 0.2));;
                                v_2_10290 = (q_7052 - (i64f(m::floor(q_7052)) as f64));;
                                sh_7060 = (if (g_7059 > 0.3) { ((g_7059 * 6.0) * m::pow(((y_7049 as f64) / 12.0), 1.5)) } else { 0.0 });;
                                if ((sh_7060 > 1.0) && (self.f_hsh_938_1(((((y_7049 as f64) * 3.7) + ((j_7050 as f64) * 1.9)) + (i64f(m::floor(q_7052)) as f64))) < m::min(0.6, (sh_7060 * 0.06)))) {
                                    break 'c3;
                                }
                                if ((k_7062 != 0) && (v_2_10290 > 0.62)) {
                                    break 'c3;
                                }
                                self.f_px_941_2(((x_7048 + (j_7050 as f64)) - sh_7060), (e_7047[1] + (y_7049 as f64)), &(if (v_2_10290 < 0.62) { c_7054.clone() } else { c2_7055.clone() }), f64::NAN);
                            }
                            y_7049 = y_7049 + 1;
                        }
                    }
                    j_7050 = j_7050 + 1;
                }
                if (self.g_cv_6412.get() < 0.6) {
                    k_3_10293 = 0;;
                    'l4: while ((k_3_10293 as f64) < (6.0 + (5.0 * self.g_S_6391.r().d[23].get()))) {
                        q_3_10296 = self.f_wrap_950_2((((self.g_t_6392.get() * 1.1) + ((k_3_10293 as f64) * 0.17)) + ((i_7046 as f64) * 0.3)), 1);;
                        self.f_px_941_2((((x_7048 + (e_7047[3] / 2.0)) + (((if ((k_3_10293 % 2) != 0) { 1 } else { (-1) }) as f64) * (1.0 + ((3.0 + (2.0 * self.g_S_6391.r().d[23].get())) * q_3_10296)))) - ((self.g_WD_6405.get() * 4.0) * q_3_10296)), (e_7047[2] - (((((3.0 + (3.0 * self.g_S_6391.r().d[23].get())) * 4.0) * q_3_10296) * (1.0 - q_3_10296)) * self.f_hsh_938_0((k_3_10293 + i_7046)))), &c_7054, 0.8);
                        k_3_10293 = k_3_10293 + 1;
                    }
                }
            }
            i_7046 = i_7046 + 1;
        }
    }

    fn f_vl_943_2(&self, x_6577: f64, y_6578: i64, h_6579: i64, c_6580: &Arr<f64>, a_6581: f64) {
        self.f_rect_940_4(x_6577, y_6578, 1, h_6579, &c_6580, a_6581);
    }

    fn f_px_941_5(&self, x_6567: f64, y_6568: i64, c_6569: [f64; 3], a_6570: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6569 = c_6569;
        let mut p_6571: i64 = 0;
        let mut x_2_10008: i64 = 0;
        let mut y_2_10009: i64 = 0;
        x_2_10008 = i64f(m::floor(x_6567));;
        y_2_10009 = y_6568;;
        if ((((x_2_10008 < 0) || (x_2_10008 >= 128)) || (y_2_10009 < 0)) || (y_2_10009 >= 64)) {
            return;
        }
        p_6571 = (((y_2_10009 * 128) + x_2_10008) * 3);
        if (a_6570.is_nan() || (a_6570 >= 1.0)) {
            l_g_fb_5.set(p_6571, c_6569[0]);;
            l_g_fb_5.set((p_6571 + 1), c_6569[1]);;
            l_g_fb_5.set((p_6571 + 2), c_6569[2]);;
        } else {
            if (a_6570 > 0.0) {
                { let t0 = p_6571; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6569[0] - (l_g_fb_5.geti(p_6571) as f64)) * a_6570)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6571 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6569[1] - (l_g_fb_5.geti((p_6571 + 1)) as f64)) * a_6570)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6571 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6569[2] - (l_g_fb_5.geti((p_6571 + 2)) as f64)) * a_6570)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_other_1017(&self) {
        let mut b_7108: [f64; 2] = <[f64; 2]>::u();
        let mut a0_7109: f64 = f64::NAN;
        let mut k_7110: i64 = 0;
        let mut i_7111: i64 = 0;
        let mut x_7112: f64 = f64::NAN;
        let mut X_7113: i64 = 0;
        let mut c1_7114: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7115: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7116: Arr<f64> = <Arr<f64>>::u();
        let mut g_7117: Arr<f64> = <Arr<f64>>::u();
        let mut a0_2_10328: f64 = f64::NAN;
        if (self.g_S_6391.r().d[32].get() < -80.0) {
            return;
        }
        b_7108 = self.g_LINE2_6502.getf(self.g_S_6391.r().d[33].get());
        a0_7109 = (b_7108[0] - (i64f(m::round((self.g_VS_6419.get() * 0.5))) as f64));
        c1_7114 = self.f_A_955(&Arr::of(vec![255.0, 255.0, 255.0]), 0.14);
        c2_7115 = self.f_A_955(&Arr::of(vec![56.0, 180.0, 184.0]), 0.14);
        c3_7116 = self.f_A_955(&Arr::of(vec![184.0, 200.0, 220.0]), 0.14);
        g_7117 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![60.0, 108.0, 144.0]), 0.14), &Arr::of(vec![255.0, 228.0, 160.0]), self.f_clamp_936_1((self.g_NLIT_6410.get() * 1.1), 0.0, 1.0));
        a0_2_10328 = (self.f_wrap_950_2((a0_7109 + 300.0), 1500) - 300.0);;
        if ((a0_2_10328 > 128.0) || (((a0_2_10328 + b_7108[1]) - b_7108[0]) < 0.0)) {
            return;
        }
        i_7111 = 0;;
        'l1: while (i_7111 < 74) {
            'c1: {
                X_7113 = (i64f(m::round(self.g_S_6391.r().d[32].get())) + i_7111);;
                if ((X_7113 < 0) || ((X_7113 as f64) >= (b_7108[1] - b_7108[0]))) {
                    break 'c1;
                }
                x_7112 = (a0_2_10328 + (X_7113 as f64));;
                if ((x_7112 < 0.0) || (x_7112 >= 128.0)) {
                    break 'c1;
                }
                k_7110 = (if (i_7111 < 5) { (5 - i_7111) } else { 0 });;
                if ((i_7111 % 25) == 24) {
                    self.f_vl_943_2(x_7112, 23, 4, &c3_7116, f64::NAN);
                    break 'c1;
                }
                if ((((self.f_got_962_0(&self.g_L2_6430.get(), (b_7108[0] + (X_7113 as f64)), 24.0) != 0) && (X_7113 > 4)) && ((X_7113 as f64) < ((b_7108[1] - b_7108[0]) - 4.0))) && (self.f_got_962_0(&self.g_L2_6430.get(), (b_7108[0] + (X_7113 as f64)), 24.0) != 34)) {
                    break 'c1;
                }
                self.f_vl_943_2(x_7112, (21 + (if (k_7110 > 3) { 3 } else { (if (k_7110 > 1) { 1 } else { 0 }) })), (7 - (if (k_7110 > 3) { 3 } else { (if (k_7110 > 1) { 1 } else { 0 }) })), &c1_7114, f64::NAN);
                if (((i_7111 > 2) && ((i_7111 % 25) > 1)) && ((i_7111 % 25) < 23)) {
                    self.f_vl_943_2(x_7112, 23, 2, &g_7117, f64::NAN);
                }
                self.f_px_941_4(x_7112, 26, &c2_7115, f64::NAN);
                self.f_px_941_4(x_7112, 27, &c3_7116, f64::NAN);
                if (self.g_cv_6412.get() > 0.4) {
                    self.f_px_941_5(x_7112, 21, [255.0, 255.0, 255.0], f64::NAN);
                }
            }
            i_7111 = i_7111 + 1;
        }
        if ((self.g_NLIT_6410.get() > 0.2) && ((a0_2_10328 + self.g_S_6391.r().d[32].get()) > 0.0)) {
            self.f_glow_947_1((a0_2_10328 + self.g_S_6391.r().d[32].get()), 25, 5, &Arr::of(vec![255.0, 240.0, 192.0]), (0.5 * self.g_NLIT_6410.get()));
        }
    }

    fn f_rect_940_6(&self, x_6551: i64, y_6552: f64, w_6553: i64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = x_6551;
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_5(&self, x_6572: i64, y_6573: f64, w_6574: i64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_6(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_tree_1014(&self, x_7076: f64, y_7077: f64, h_7078: f64, k_7079: f64, z_7080: f64, sd_7081: i64) {
        let mut g_7082: f64 = f64::NAN;
        let mut le_7083: f64 = f64::NAN;
        let mut i_7084: i64 = 0;
        let mut j_7085: i64 = 0;
        let mut u_7086: f64 = f64::NAN;
        let mut r_7087: f64 = f64::NAN;
        let mut X_7088: f64 = f64::NAN;
        let mut a_7089: Arr<f64> = <Arr<f64>>::u();
        let mut b_7090: Arr<f64> = <Arr<f64>>::u();
        let mut c_7091: Arr<f64> = <Arr<f64>>::u();
        let mut st_7092: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7093: f64 = f64::NAN;
        let mut wh_7094: Arr<f64> = <Arr<f64>>::u();
        let mut hz_7095: i64 = 0;
        let mut l_7096: i64 = 0;
        let mut j_2_10303: i64 = 0;
        let mut j_3_10304: i64 = 0;
        let mut j_4_10305: i64 = 0;
        let mut u_3_10307: f64 = f64::NAN;
        let mut u_4_10308: f64 = f64::NAN;
        let mut X_2_10309: i64 = 0;
        let mut i_2_10311: i64 = 0;
        let mut l_3_10314: f64 = f64::NAN;
        let mut l_4_10315: i64 = 0;
        let mut r_3_10317: f64 = f64::NAN;
        let mut r_4_10318: f64 = f64::NAN;
        let mut r_5_10319: i64 = 0;
        g_7082 = ((self.g_WD_6405.get() * (0.35 + (1.1 * self.f_gust_957(x_7076)))) + (0.12 * m::sin(((self.g_t_6392.get() * 1.1) + (sd_7081 as f64)))));
        le_7083 = ((g_7082 * h_7078) * 0.29);
        a_7089 = self.f_A_955(&Arr::of(vec![144.0, 224.0, 128.0]), z_7080);
        b_7090 = self.f_A_955(&Arr::of(vec![88.0, 188.0, 116.0]), z_7080);
        c_7091 = self.f_A_955(&Arr::of(vec![60.0, 148.0, 112.0]), z_7080);
        st_7092 = self.f_A_955(&Arr::of(vec![180.0, 140.0, 140.0]), z_7080);
        sn_7093 = self.f_sm_948(((self.g_cv_6412.get() * 1.3) - (0.3 * self.f_hsh_938_0(sd_7081))));
        wh_7094 = self.f_A_955(&Arr::of(vec![248.0, 252.0, 255.0]), z_7080);
        if (k_7079 == 2.0) {
            j_7085 = 0;;
            'l1: while ((j_7085 as f64) < h_7078) {
                u_7086 = ((j_7085 as f64) / h_7078);;
                self.f_px_941_2((x_7076 - ((le_7083 * u_7086) * u_7086)), (y_7077 - (j_7085 as f64)), &st_7092, f64::NAN);
                j_7085 = j_7085 + 1;
            }
            X_7088 = (x_7076 - le_7083);;
            i_7084 = 0;;
            'l2: while (i_7084 < 7) {
                l_7096 = (5 + (((i_7084 * 3) + sd_7081) % 3));;
                u_3_10307 = vg(&([-1.0, (-0.8), (-0.35), 0.05, 0.45, 0.8, 1.0]), i_7084);;
                j_2_10303 = 1;;
                'l3: while (j_2_10303 <= l_7096) {
                    r_7087 = ((j_2_10303 as f64) / (l_7096 as f64));;
                    self.f_px_941_2(((X_7088 + (u_3_10307 * (j_2_10303 as f64))) - (((g_7082 * r_7087) * r_7087) * 3.4)), ((((y_7077 - h_7078) - (m::sin((3.141592653589793 * m::min(1.0, (r_7087 * 0.9)))) * (2.6 - m::abs(u_3_10307)))) + (((r_7087 * r_7087) * 3.4) * m::abs(u_3_10307))) - ((g_7082 * r_7087) * 0.8)), &(if ((sn_7093 > 0.5) && (r_7087 < 0.6)) { wh_7094.clone() } else { (if (i_7084 > 3) { a_7089.clone() } else { (if ((i32i(i_7084) & i32i(1)) != 0) { b_7090.clone() } else { c_7091.clone() }) }) }), f64::NAN);
                    if (r_7087 < 0.75) {
                        self.f_px_941_2(((X_7088 + (u_3_10307 * (j_2_10303 as f64))) - (((g_7082 * r_7087) * r_7087) * 3.4)), (((((y_7077 - h_7078) + 1.0) - (m::sin((3.141592653589793 * m::min(1.0, (r_7087 * 0.9)))) * (2.6 - m::abs(u_3_10307)))) + (((r_7087 * r_7087) * 3.4) * m::abs(u_3_10307))) - ((g_7082 * r_7087) * 0.8)), &(if (i_7084 > 3) { b_7090.clone() } else { c_7091.clone() }), f64::NAN);
                    }
                    j_2_10303 = j_2_10303 + 1;
                }
                i_7084 = i_7084 + 1;
            }
            return;
        }
        hz_7095 = (if tr(k_7079) { 2 } else { i64f(m::round((h_7078 * 0.3))) });;
        j_3_10304 = 0;;
        'l4: while (j_3_10304 < (hz_7095 + 1)) {
            self.f_px_941_2((x_7076 - ((((le_7083 * (j_3_10304 as f64)) * (j_3_10304 as f64)) / h_7078) / h_7078)), (y_7077 - (j_3_10304 as f64)), &st_7092, f64::NAN);
            j_3_10304 = j_3_10304 + 1;
        }
        j_4_10305 = hz_7095;;
        'l5: while ((j_4_10305 as f64) <= h_7078) {
            u_4_10308 = (((j_4_10305 - hz_7095) as f64) / (h_7078 - (hz_7095 as f64)));;
            r_3_10317 = (if tr(k_7079) { (2.3 * m::pow(m::sin((3.141592653589793 * (0.12 + (0.86 * u_4_10308)))), 0.8)) } else { ((h_7078 * 0.46) * m::pow(m::sin((3.141592653589793 * (0.1 + (0.84 * u_4_10308)))), 0.6)) });;
            l_3_10314 = (r_3_10317 + (1.7 * (self.f_n1_949_0((((j_4_10305 as f64) / 1.5) + ((sd_7081 * 7) as f64)), 3) - 0.5)));;
            r_4_10318 = (r_3_10317 + (1.7 * (self.f_n1_949_0((((j_4_10305 as f64) / 1.7) + ((sd_7081 * 5) as f64)), 9) - 0.5)));;
            X_2_10309 = i64f(m::round((x_7076 - ((le_7083 * ((j_4_10305 as f64) / h_7078)) * ((j_4_10305 as f64) / h_7078)))));;
            l_4_10315 = 0.max(i64f(m::round(l_3_10314)));;
            r_5_10319 = 0.max(i64f(m::round(r_4_10318)));;
            self.f_hl_942_5((X_2_10309 - l_4_10315), (y_7077 - (j_4_10305 as f64)), ((l_4_10315 + r_5_10319) + 1), &b_7090, f64::NAN);
            self.f_hl_942_5((X_2_10309 - l_4_10315), (y_7077 - (j_4_10305 as f64)), 1.max(i64f(m::round((((l_4_10315 + r_5_10319) as f64) * (0.45 - (0.35 * u_4_10308)))))), &c_7091, f64::NAN);
            self.f_hl_942_5(((X_2_10309 + r_5_10319) - i64f(m::round(((r_5_10319 as f64) * (0.3 + (0.6 * u_4_10308)))))), (y_7077 - (j_4_10305 as f64)), (1 + i64f(m::round(((r_5_10319 as f64) * (0.3 + (0.6 * u_4_10308)))))), &a_7089, f64::NAN);
            if ((sn_7093 > 0.05) && ((u_4_10308 > 0.72) || (self.f_hsh_938_1((((j_4_10305 as f64) * 3.3) + (sd_7081 as f64))) > 0.72))) {
                i_2_10311 = i64f(m::round((((((l_4_10315 + r_5_10319) + 1) as f64) * sn_7093) * (if (u_4_10308 > 0.72) { 1.0 } else { 0.6 }))));;
                self.f_hl_942_5((((X_2_10309 + r_5_10319) + 1) - i_2_10311), (y_7077 - (j_4_10305 as f64)), i_2_10311, &wh_7094, f64::NAN);
            }
            j_4_10305 = j_4_10305 + 1;
        }
    }

    fn f_trees_1015(&self) {
        let mut i_7097: i64 = 0;
        let mut e_7098: [f64; 5] = <[f64; 5]>::u();
        let mut x_7099: f64 = f64::NAN;
        i_7097 = 0;
        'l1: while (i_7097 < self.g_TRE_6435.r().len()) {
            e_7098 = self.g_TRE_6435.r().get(i_7097);
            x_7099 = self.f_at_994_0(e_7098[1], 0.5, 1500);
            if ((x_7099 > -9.0) && (x_7099 < ((128 + 9) as f64))) {
                self.f_tree_1014(x_7099, e_7098[2], e_7098[3], e_7098[4], 0.12, i_7097);
            }
            i_7097 = i_7097 + 1;
        }
    }

    fn f_breakers_1035(&self) {
        let mut i_7296: i64 = 0;
        let mut a_7297: f64 = f64::NAN;
        let mut q_7298: f64 = f64::NAN;
        let mut n_7299: i64 = 0;
        let mut x_7300: f64 = f64::NAN;
        let mut j_7301: i64 = 0;
        let mut h_7302: i64 = 0;
        let mut y_7303: i64 = 0;
        let mut u_7304: f64 = f64::NAN;
        let mut p_7305: f64 = f64::NAN;
        let mut b_7306: f64 = f64::NAN;
        let mut c_7307: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7308: Arr<f64> = <Arr<f64>>::u();
        a_7297 = self.f_clamp_936_0((self.g_w1_6394.r().d[0].get() * 1.2), 0, 1);
        c_7307 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7308 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6399.get(), &self.g_SK_6396.r().get(2), 0.55), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);
        i_7296 = 0;;
        'l1: while (i_7296 < self.g_QUA_6527.len()) {
            'c1: {
                x_7300 = self.f_at_994_0(self.g_QUA_6527.at(i_7296)[0], 0.5, 1500);;
                if ((x_7300 < -20.0) || (x_7300 > ((128 + 20) as f64))) {
                    break 'c1;
                }
                q_7298 = ((self.g_t_6392.get() * 0.34) + ((i_7296 as f64) * 0.39));;
                n_7299 = i64f(m::floor(q_7298));;
                q_7298 = (q_7298 - (n_7299 as f64));;
                if (q_7298 > 0.8) {
                    break 'c1;
                }
                q_7298 = (q_7298 / 0.8);;
                b_7306 = (((12.0 * a_7297) * self.g_QUA_6527.at(i_7296)[1]) * m::pow(m::sin((3.141592653589793 * m::pow(q_7298, 0.7))), 0.8));;
                j_7301 = (-11);;
                'l2: while (j_7301 < 12) {
                    u_7304 = (1.0 - ((j_7301.abs() as f64) / 12.0));;
                    h_7302 = i64f(m::round(((b_7306 * m::pow(u_7304, 0.6)) * ((0.5 + (0.55 * self.f_n1_949_0(((((j_7301 as f64) / 1.5) + ((n_7299 * 3) as f64)) + ((i_7296 * 5) as f64)), 91))) + (0.25 * self.f_n1_949_0(((((j_7301 as f64) / 5.0) + ((n_7299 * 7) as f64)) + (i_7296 as f64)), 94))))));;
                    y_7303 = 0;;
                    'l3: while (y_7303 < h_7302) {
                        p_7305 = ((y_7303 as f64) / 17.0);;
                        self.f_px_941_4((((x_7300 + (j_7301 as f64)) - ((7.0 * p_7305) * p_7305)) - (2.0 * q_7298)), (36 - y_7303), &(if (((y_7303 as f64) > ((h_7302 as f64) * 0.55)) || (((j_7301 + y_7303) % 5) == 0)) { c_7307.clone() } else { c2_7308.clone() }), 0.95);
                        y_7303 = y_7303 + 1;
                    }
                    j_7301 = j_7301 + 1;
                }
            }
            i_7296 = i_7296 + 1;
        }
    }

    fn f_sprinkle_1018(&self, a_7118: f64) {
        let mut i_7119: i64 = 0;
        let mut k_7120: i64 = 0;
        let mut q_7121: f64 = f64::NAN;
        let mut e_7122: [f64; 5] = <[f64; 5]>::u();
        let mut x_7123: f64 = f64::NAN;
        i_7119 = 0;;
        'l1: while (i_7119 < self.g_TRE_6435.r().len()) {
            'c1: {
                e_7122 = self.g_TRE_6435.r().get(i_7119);;
                x_7123 = (self.f_at_994_0(e_7122[1], 0.5, 1500) + 9.0);;
                if ((x_7123 < -9.0) || (x_7123 > ((128 + 9) as f64))) {
                    break 'c1;
                }
                k_7120 = 0;;
                'l2: while (k_7120 < 9) {
                    q_7121 = self.f_wrap_950_2(((self.g_t_6392.get() * 0.9) + ((k_7120 as f64) / 9.0)), 1);;
                    self.f_px_941_3((x_7123 + ((((if ((k_7120 % 2) != 0) { 1 } else { (-1) }) as f64) * q_7121) * ((4 + ((k_7120 % 3) * 2)) as f64))), ((e_7122[2] - 1.0) - (((((5 * 4) as f64) * q_7121) * (1.0 - q_7121)) * (0.6 + (0.13 * ((k_7120 % 4) as f64))))), [255.0, 255.0, 255.0], (0.85 * a_7118));
                    k_7120 = k_7120 + 1;
                }
            }
            i_7119 = (i_7119 + 2);;
        }
    }

    fn f_once_993(&self, s_6876: &R<S14>, X_6877: f64, P_6878: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6879: i64 = 0;
        let mut x_6880: f64 = f64::NAN;
        let mut p_6881: f64 = f64::NAN;
        let mut v_6882: i64 = 0;
        let mut r_6883: f64 = f64::NAN;
        let mut w_6884: f64 = f64::NAN;
        let mut m_6885: Ta<u8> = <Ta<u8>>::u();
        let mut a_6886: f64 = f64::NAN;
        let mut b_6887: f64 = f64::NAN;
        w_6884 = s_6876.w_.get();
        m_6885 = s_6876.m_.get();
        a_6886 = m::max(0.0, (-X_6877));
        b_6887 = m::min(w_6884, (128.0 - X_6877));
        if (a_6886 >= b_6887) {
            return;
        }
        y_6879 = 0;;
        'l1: while ((y_6879 as f64) < s_6876.h_.get()) {
            p_6881 = (((((s_6876.y0_.get() + (y_6879 as f64)) * 128.0) + X_6877) + a_6886) * 3.0);;
            r_6883 = ((y_6879 as f64) * w_6884);;
            x_6880 = a_6886;;
            'l2: while (x_6880 < b_6887) {
                v_6882 = (m_6885.getif((r_6883 + x_6880)) * 3);;
                if (v_6882 != 0) {
                    l_g_fb_5.setf(p_6881, P_6878.get(v_6882));;
                    l_g_fb_5.setf((p_6881 + 1.0), P_6878.get((v_6882 + 1)));;
                    l_g_fb_5.setf((p_6881 + 2.0), P_6878.get((v_6882 + 2)));;
                }
                x_6880 = x_6880 + 1.0; p_6881 = (p_6881 + 3.0);;
            }
            y_6879 = y_6879 + 1;
        }
    }

    fn f_rect_940_7(&self, x_6551: f64, y_6552: i64, w_6553: f64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = y_6552;
        x1_6559 = (x0_6557 + i64f(m::ceil(w_6553)));
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hallback_1056(&self, X_7382: f64) {
        let mut i_7383: i64 = 0;
        let mut x_7384: i64 = 0;
        let mut a_7385: f64 = f64::NAN;
        let mut b_7386: f64 = f64::NAN;
        let mut c_7387: Arr<f64> = <Arr<f64>>::u();
        let mut d_7388: Arr<f64> = <Arr<f64>>::u();
        let mut l_7389: Arr<f64> = <Arr<f64>>::u();
        let mut g_7390: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7391: Arr<f64> = <Arr<f64>>::u();
        let mut h_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        a_7385 = m::max(0.0, (X_7382 + 5.0));
        b_7386 = m::min(128.0, ((X_7382 + self.g_HALL_6464.w_.get()) - 5.0));
        c_7387 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![232.0, 192.0, 184.0]), 0.0), &Arr::of(vec![255.0, 200.0, 144.0]), ((0.5 * self.g_NLIT_6410.get()) + 0.12));
        d_7388 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![180.0, 144.0, 168.0]), 0.0), &Arr::of(vec![208.0, 144.0, 128.0]), (0.35 * self.g_NLIT_6410.get()));
        l_7389 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![255.0, 240.0, 208.0]), 0.0), &Arr::of(vec![255.0, 240.0, 184.0]), 0.7);
        g_7390 = self.f_A_955(&Arr::of(vec![92.0, 192.0, 124.0]), 0.0);
        g2_7391 = self.f_A_955(&Arr::of(vec![144.0, 224.0, 136.0]), 0.0);
        if (b_7386 <= a_7385) {
            return;
        }
        self.f_rect_940_7(a_7385, 20, (b_7386 - a_7385), 34, &c_7387, f64::NAN);
        self.f_rect_940_7(a_7385, 20, (b_7386 - a_7385), 3, &d_7388, f64::NAN);
        i_7383 = 0;;
        'l1: while (i_7383 < 16) {
            'c1: {
                x_7384 = i64f(m::round(((X_7382 * 0.8) + ((i_7383 * 15) as f64))));;
                if (((x_7384 as f64) < a_7385) || ((x_7384 as f64) > (b_7386 - 8.0))) {
                    break 'c1;
                }
                if ((i_7383 % 2) != 0) {
                    self.f_vl_943_0((x_7384 + 3), 23, 3, &d_7388, f64::NAN);
                    self.f_rect_940_0((x_7384 + 1), 26, 5, 2, &l_7389, f64::NAN);
                    self.f_glow_947_0((x_7384 + 3), 27, 8, &Arr::of(vec![255.0, 216.0, 144.0]), 0.3);
                } else {
                    j_7393 = 0;;
                    'l2: while (j_7393 < 13) {
                        h_7392 = i64f(m::round(((9.0 * m::pow(m::sin(((((j_7393 as f64) + 0.6) / 13.2) * 3.141592653589793)), 0.5)) * (0.5 + (0.8 * self.f_n1_949_0((((j_7393 as f64) / 1.8) + ((i_7383 * 3) as f64)), 33))))));;
                        self.f_vl_943_0(((x_7384 - 2) + j_7393), (36 - h_7392), h_7392, &g_7390, f64::NAN);
                        self.f_vl_943_0(((x_7384 - 2) + j_7393), (36 - h_7392), 1.max(i64f(m::round(((h_7392 as f64) * (0.2 + ((j_7393 as f64) * 0.03)))))), &g2_7391, f64::NAN);
                        j_7393 = j_7393 + 1;
                    }
                }
            }
            i_7383 = i_7383 + 1;
        }
    }

    fn f_blit_992_2(&self, s_6865: &R<S12>, off_6866: f64, P_6867: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6868: i64 = 0;
        let mut x_6869: i64 = 0;
        let mut p_6870: f64 = f64::NAN;
        let mut v_6871: i64 = 0;
        let mut r_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut m_6874: Ta<u8> = <Ta<u8>>::u();
        let mut o_6875: f64 = f64::NAN;
        let mut off_2_10185: f64 = f64::NAN;
        w_6873 = s_6865.w_.get();
        m_6874 = s_6865.m_.get();
        off_2_10185 = self.f_wrap_950_1(off_6866, w_6873);;
        y_6868 = 0;;
        'l1: while ((y_6868 as f64) < s_6865.h_.get()) {
            p_6870 = (((s_6865.y0_.get() + (y_6868 as f64)) * 128.0) * 3.0);;
            r_6872 = ((y_6868 as f64) * w_6873);;
            o_6875 = off_2_10185;;
            x_6869 = 0;;
            'l2: while (x_6869 < 128) {
                v_6871 = (m_6874.getif((r_6872 + o_6875)) * 3);;
                if (v_6871 != 0) {
                    l_g_fb_5.setf(p_6870, P_6867.get(v_6871));;
                    l_g_fb_5.setf((p_6870 + 1.0), P_6867.get((v_6871 + 1)));;
                    l_g_fb_5.setf((p_6870 + 2.0), P_6867.get((v_6871 + 2)));;
                }
                if ({ o_6875 = o_6875 + 1.0; o_6875 } == w_6873) {
                    o_6875 = 0.0;;
                }
                x_6869 = x_6869 + 1; p_6870 = (p_6870 + 3.0);;
            }
            y_6868 = y_6868 + 1;
        }
    }

    fn f_crest_1006_1(&self, x_6978: i64, y_6979: i64, w_6980: i64, c_6981: &Arr<f64>) {
        let mut i_6982: i64 = 0;
        let mut u_6983: f64 = f64::NAN;
        let mut n_6984: i64 = 0;
        u_6983 = (0.5 + (0.5 * m::sin((((self.g_t_6392.get() * 1.1) + ((x_6978 as f64) * 0.07)) + (y_6979 as f64)))));
        n_6984 = i64f(m::round(((w_6980 as f64) * u_6983)));
        if (u_6983 < 0.25) {
            return;
        }
        i_6982 = 0;;
        'l1: while (i_6982 < n_6984) {
            self.f_px_941_1((x_6978 + i_6982), (y_6979 - (if (((i_6982 as f64) > ((n_6984 as f64) * 0.3)) && ((i_6982 as f64) < ((n_6984 as f64) * 0.75))) { 1 } else { 0 })), &c_6981, (self.g_chop_6416.get() * 0.9));
            i_6982 = i_6982 + 1;
        }
        self.f_hl_942_0(((x_6978 + n_6984) + 1), y_6979, 3, &c_6981, (0.4 * self.g_chop_6416.get()));
    }

    fn f_canal_1010(&self, P_7017: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7018: i64 = 0;
        let mut y_7019: i64 = 0;
        let mut k_7020: i64 = 0;
        let mut q_7021: f64 = f64::NAN;
        let mut v_7022: i64 = 0;
        let mut p_7023: i64 = 0;
        let mut c_7024: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7025: Arr<f64> = <Arr<f64>>::u();
        let mut o_7026: i64 = 0;
        let mut m_7027: Ta<u8> = <Ta<u8>>::u();
        let mut i_7028: i64 = 0;
        let mut r_7029: Arr<f64> = <Arr<f64>>::u();
        let mut g_7030: f64 = f64::NAN;
        let mut b_7031: f64 = f64::NAN;
        let mut off_7032: i64 = 0;
        let mut of1_7033: i64 = 0;
        let mut str_7034: f64 = f64::NAN;
        let mut sh_7035: i64 = 0;
        let mut li_7036: Arr<f64> = <Arr<f64>>::u();
        let mut al_7037: f64 = f64::NAN;
        let mut X_7038: f64 = f64::NAN;
        let mut y_2_10262: i64 = 0;
        let mut i_3_10268: i64 = 0;
        let mut x_3_10270: i64 = 0;
        let mut X_3_10272: i64 = 0;
        let mut v_2_10273: i64 = 0;
        c_7024 = self.f_mix_939(&self.g_WQ_6399.get(), &self.g_SK_6396.r().get(1), 0.25);
        c2_7025 = self.f_mix_939(&self.g_WQ_6399.get(), &Arr::of(vec![12.0, 40.0, 80.0]), 0.16);
        o_7026 = i64f(m::round(self.g_VS_6419.get()));
        m_7027 = self.g_L3_6431.r().m_.get();
        off_7032 = i64f(m::round((self.g_VS_6419.get() * 0.5)));
        of1_7033 = i64f(m::round((self.g_VS_6419.get() * 0.2)));
        str_7034 = (self.f_clamp_936_1(((((0.34 + (0.3 * self.g_wet_6415.get())) + (0.34 * self.g_NEON_6411.get())) - (0.2 * self.g_chop_6416.get())) - (0.3 * self.g_cv_6412.get())), 0.08, 0.86) * (1.0 - (0.6 * self.g_HZ_6401.get())));
        li_7036 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        if (o_7026 < 0) {
            o_7026 = 0;;
        }
        y_7019 = 53;;
        'l1: while (y_7019 < 64) {
            k_7020 = (y_7019 - 53);;
            sh_7035 = i64f(m::round(((1.6 * m::sin((((y_7019 as f64) * 2.1) + (self.g_t_6392.get() * (1.4 + self.g_WD_6405.get()))))) * ((0.5 + self.g_chop_6416.get()) + (0.2 * self.g_WD_6405.get())))));;
            al_7037 = (str_7034 * (1.0 - ((k_7020 as f64) * 0.035)));;
            q_7021 = ((self.g_REFL_6440.r().len() as f64) / 5.0);;
            i_7028 = 4.min((i32i(k_7020) >> (1 & 31)));;
            x_7018 = 0;;
            'l2: while (x_7018 < 128) {
                'c2: {
                    X_7038 = self.f_wrap_950_3((x_7018 + o_7026), 3000);;
                    v_7022 = m_7027.getif(((((y_7019 - 50) * 3000) as f64) + X_7038));;
                    if (v_7022 != 29) {
                        if (((self.g_S_6391.r().d[20].get() < 0.02) || (v_7022 == 27)) || (v_7022 == 28)) {
                            break 'c2;
                        }
                        if (((self.f_n1_949_0((X_7038 / 13.0), 41) * 0.7) + (self.f_n1_949_0(((X_7038 / 5.0) + ((y_7019 as f64) * 0.9)), 42) * 0.3)) > (self.g_S_6391.r().d[20].get() * 1.05)) {
                            break 'c2;
                        }
                    }
                    v_2_10273 = ({ let t0 = self.g_REFL_6440.r().getif((((i_7028 as f64) * q_7021) + self.f_wrap_950_0(((x_7018 + off_7032) + sh_7035), q_7021))); if (t0 != 0) { t0 } else { self.g_REF1_6442.r().getif((((i_7028 * 600) as f64) + self.f_wrap_950_3(((x_7018 + of1_7033) + sh_7035), 600))) } } * 3);;
                    p_7023 = (((y_7019 * 128) + x_7018) * 3);;
                    r_7029 = (if (k_7020 < 5) { c_7024.clone() } else { c2_7025.clone() });;
                    g_7030 = (if (v_2_10273 != 0) { (if ((v_2_10273 > 71) && (v_2_10273 < 80)) { (al_7037 + (((0.95 - al_7037) * self.g_NEON_6411.get()) * 0.85)) } else { (if ((v_2_10273 > 59) && (v_2_10273 < 71)) { (al_7037 + (((0.8 - al_7037) * self.g_NEON_6411.get()) * 0.6)) } else { al_7037 }) }) } else { (al_7037 * 0.6) });;
                    if (v_2_10273 != 0) {
                        b_7031 = P_7017.get(v_2_10273);;
                        l_g_fb_5.set(p_7023, (r_7029.get(0) + ((b_7031 - r_7029.get(0)) * g_7030)));;
                        l_g_fb_5.set((p_7023 + 1), (r_7029.get(1) + ((P_7017.get((v_2_10273 + 1)) - r_7029.get(1)) * g_7030)));;
                        l_g_fb_5.set((p_7023 + 2), (r_7029.get(2) + ((P_7017.get((v_2_10273 + 2)) - r_7029.get(2)) * g_7030)));;
                    } else {
                        l_g_fb_5.set(p_7023, (r_7029.get(0) + ((self.g_SK_6396.r().at(1).get(0) - r_7029.get(0)) * g_7030)));;
                        l_g_fb_5.set((p_7023 + 1), (r_7029.get(1) + ((self.g_SK_6396.r().at(1).get(1) - r_7029.get(1)) * g_7030)));;
                        l_g_fb_5.set((p_7023 + 2), (r_7029.get(2) + ((self.g_SK_6396.r().at(1).get(2) - r_7029.get(2)) * g_7030)));;
                    }
                }
                x_7018 = x_7018 + 1;
            }
            y_7019 = y_7019 + 1;
        }
        i_3_10268 = 0;;
        'l3: while (i_3_10268 < 16) {
            'c3: {
                y_2_10262 = (55 + i64f(m::floor((self.f_hsh_938_1(((i_3_10268 as f64) * 5.1)) * 9.0))));;
                X_3_10272 = i64f(m::floor((self.f_hsh_938_1(((i_3_10268 as f64) * 3.7)) * 170.0)));;
                x_3_10270 = i64f(m::round((self.f_wrap_950_2(((X_3_10272 as f64) - (self.g_VS_6419.get() * (0.9 + (((y_2_10262 - 55) as f64) * 0.03)))), 170) - 22.0)));;
                if ((self.g_L3_6431.r().m_.r().getif(((((y_2_10262 - 50) * 3000) as f64) + self.f_wrap_950_3((x_3_10270 + o_7026), 3000))) != 29) && (self.g_S_6391.r().d[20].get() < 0.5)) {
                    break 'c3;
                }
                self.f_hl_942_0(x_3_10270, y_2_10262, (6 + (i_3_10268 % 8)), &li_7036, (0.32 + (0.2 * m::sin(((self.g_t_6392.get() * 1.7) + (i_3_10268 as f64))))));
                if ((self.g_chop_6416.get() > 0.1) && ((i_3_10268 % 2) != 0)) {
                    self.f_crest_1006_1(x_3_10270, y_2_10262, 11, &li_7036);
                }
            }
            i_3_10268 = i_3_10268 + 1;
        }
    }

    fn f_at_994_1(&self, o_6888: i64, f_6889: i64, L_6890: i64) -> f64 {
        let mut x_6891: f64 = f64::NAN;
        x_6891 = self.f_wrap_950_3((o_6888 - i64f(m::round((self.g_VS_6419.get() * (f_6889 as f64))))), L_6890);
        return (if (x_6891 > ((L_6890 - 190) as f64)) { (x_6891 - (L_6890 as f64)) } else { x_6891 });
    }

    fn f_wetlawn_1011(&self) {
        let mut i_7039: i64 = 0;
        let mut x_7040: f64 = f64::NAN;
        let mut y_7041: i64 = 0;
        let mut X_7042: i64 = 0;
        let mut v_7043: i64 = 0;
        let mut a_7044: f64 = f64::NAN;
        let mut c_7045: Arr<f64> = <Arr<f64>>::u();
        a_7044 = (self.f_clamp_936_0((self.g_wet_6415.get() - (self.g_slu_6413.get() * 0.3)), 0, 1) * (1.0 - self.g_cv_6412.get()));
        c_7045 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        if (a_7044 < 0.03) {
            return;
        }
        i_7039 = 0;;
        'l1: while (i_7039 < 12) {
            'c1: {
                X_7042 = ((i_7039 * 250) + i64f(m::floor((self.f_hsh_938_0(i_7039) * 200.0))));;
                x_7040 = self.f_at_994_1(X_7042, 1, 3000);;
                if ((x_7040 < -30.0) || (x_7040 > 128.0)) {
                    break 'c1;
                }
                y_7041 = 0;;
                'l2: while (y_7041 < 3) {
                    v_7043 = self.f_got_962_2(&self.g_L3_6431.get(), (X_7042 + 6), ((58 + y_7041) as f64));;
                    if (((v_7043 == 40) || (v_7043 == 36)) || (v_7043 == 37)) {
                        self.f_hl_942_2((x_7040 + ((y_7041 * 3) as f64)), (58 + y_7041), (24 - (y_7041 * 5)), &c_7045, (0.5 * a_7044));
                    }
                    y_7041 = y_7041 + 1;
                }
            }
            i_7039 = i_7039 + 1;
        }
    }

    fn f_at_994_2(&self, o_6888: f64, f_6889: i64, L_6890: i64) -> f64 {
        let mut x_6891: f64 = f64::NAN;
        x_6891 = self.f_wrap_950_2((o_6888 - (i64f(m::round((self.g_VS_6419.get() * (f_6889 as f64)))) as f64)), L_6890);
        return (if (x_6891 > ((L_6890 - 190) as f64)) { (x_6891 - (L_6890 as f64)) } else { x_6891 });
    }

    fn f_surge_1036(&self) {
        let mut i_7309: i64 = 0;
        let mut a_7310: f64 = f64::NAN;
        let mut q_7311: f64 = f64::NAN;
        let mut n_7312: i64 = 0;
        let mut x_7313: i64 = 0;
        let mut j_7314: i64 = 0;
        let mut h_7315: i64 = 0;
        let mut u_7316: f64 = f64::NAN;
        let mut c_7317: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7318: Arr<f64> = <Arr<f64>>::u();
        a_7310 = self.f_clamp_936_0((self.g_w1_6394.r().d[0].get() * 1.2), 0, 1);
        c_7317 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7318 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6399.get(), &self.g_SK_6396.r().get(2), 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        i_7309 = 0;;
        'l1: while (i_7309 < 6) {
            'c1: {
                q_7311 = ((self.g_t_6392.get() * 0.42) + ((i_7309 as f64) * 0.37));;
                n_7312 = i64f(m::floor(q_7311));;
                q_7311 = (q_7311 - (n_7312 as f64));;
                if (q_7311 > 0.7) {
                    break 'c1;
                }
                q_7311 = (q_7311 / 0.7);;
                x_7313 = i64f(m::round(self.f_at_994_2(self.f_wrap_950_2(((((i_7309 * 500) + 60) as f64) + (self.f_hsh_938_0((n_7312 + i_7309)) * 180.0)), 3000), 1, 3000)));;
                if ((x_7313 < (-20)) || (x_7313 > (128 + 20))) {
                    break 'c1;
                }
                j_7314 = (-9);;
                'l2: while (j_7314 < 10) {
                    'c2: {
                        u_7316 = (1.0 - ((j_7314.abs() as f64) / 10.0));;
                        h_7315 = i64f(m::round(((((((a_7310 * 13.0) * 4.0) * q_7311) * (1.0 - q_7311)) * m::pow(u_7316, 0.8)) * (0.3 + (1.0 * self.f_n1_949_0(((((j_7314 as f64) / 1.6) + ((n_7312 * 3) as f64)) + (i_7309 as f64)), 91))))));;
                        if (h_7315 < 1) {
                            break 'c2;
                        }
                        self.f_vl_943_0(((x_7313 + j_7314) - i64f(m::round(((h_7315 as f64) * 0.3)))), (63 - h_7315), h_7315, &c2_7318, 0.9);
                        self.f_vl_943_0(((x_7313 + j_7314) - i64f(m::round(((h_7315 as f64) * 0.35)))), (63 - h_7315), (1 + (i32i(h_7315) >> (1 & 31))), &c_7317, 0.95);
                    }
                    j_7314 = j_7314 + 1;
                }
            }
            i_7309 = i_7309 + 1;
        }
    }

    fn f_rise_958_0(&self, X_6672: f64) -> f64 {
        return ((1.5 * m::sin(((X_6672 * 6.283185307179586) / 500.0))) + (1.1 * m::sin((((X_6672 * 6.283185307179586) / 750.0) + 1.0))));
    }

    fn f_rise_958_1(&self, X_6672: i64) -> f64 {
        return ((1.5 * m::sin((((X_6672 as f64) * 6.283185307179586) / 500.0))) + (1.1 * m::sin(((((X_6672 as f64) * 6.283185307179586) / 750.0) + 1.0))));
    }

    fn f_drips_1021(&self) {
        let mut i_7149: i64 = 0;
        let mut X_7150: f64 = f64::NAN;
        let mut x_7151: i64 = 0;
        let mut y_7152: i64 = 0;
        let mut j_7153: i64 = 0;
        let mut k_7154: i64 = 0;
        let mut q_7155: f64 = f64::NAN;
        let mut h_7156: i64 = 0;
        let mut o_7157: i64 = 0;
        let mut a_7158: f64 = f64::NAN;
        let mut c_7159: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7160: Arr<f64> = <Arr<f64>>::u();
        let mut ic_7161: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_10347: f64 = f64::NAN;
        let mut X_3_10350: f64 = f64::NAN;
        let mut x_3_10352: i64 = 0;
        let mut q_2_10354: f64 = f64::NAN;
        let mut q_4_10356: f64 = f64::NAN;
        o_7157 = i64f(m::round(self.g_VS_6419.get()));
        a_7158 = self.f_clamp_936_1(self.g_wet_6415.get(), 0.0, 1.0);
        c_7159 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7160 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6399.get(), &self.g_SK_6396.r().get(2), 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        ic_7161 = self.f_A_955(&Arr::of(vec![232.0, 244.0, 255.0]), 0.0);
        if (a_7158 > 0.05) {
            i_7149 = (-1);;
            'l1: while (i_7149 < 12) {
                'c1: {
                    X_7150 = (((i64f(m::floor(((o_7157 as f64) / 12.5))) + i_7149) as f64) * 12.5);;
                    x_7151 = i64f(m::round((X_7150 - self.g_VS_6419.get())));;
                    y_7152 = ((50 + 5) + i64f(m::round(self.f_rise_958_0(X_7150))));;
                    if (if ((i32i(i_7149) & i32i(1)) != 0) { (self.f_hsh_938_1(self.f_wrap_950_2(X_7150, 3000)) > a_7158) } else { (self.f_hsh_938_1(self.f_wrap_950_2(X_7150, 3000)) > (a_7158 * 1.2)) }) {
                        break 'c1;
                    }
                    q_7155 = self.f_wrap_950_2(((self.g_t_6392.get() * 1.7) + self.f_hsh_938_1((self.f_wrap_950_2(X_7150, 3000) * 3.0))), 1);;
                    self.f_vl_943_1(((x_7151 as f64) - (q_7155 * 2.0)), ((y_7152 as f64) + ((q_7155 * q_7155) * 12.0)), 2, &c_7159, 0.9);
                    if ((self.g_S_6391.r().d[20].get() > 0.05) && (self.f_wrap_950_2(X_7150, 25) < 1.0)) {
                        j_7153 = 0;;
                        'l2: while (j_7153 < 12) {
                            q_2_10354 = self.f_wrap_950_2(((((j_7153 as f64) * 0.17) - (self.g_t_6392.get() * 2.6)) + ((i_7149 as f64) * 0.3)), 1);;
                            k_7154 = i64f(m::round(((((x_7151 + 1) as f64) - (((j_7153 * j_7153) as f64) * 0.03)) - ((j_7153 as f64) * 0.25))));;
                            self.f_hl_942_0(k_7154, (y_7152 + j_7153), (if (self.g_S_6391.r().d[20].get() > 0.5) { 2 } else { 1 }), &(if (q_2_10354 < 0.55) { c_7159.clone() } else { c2_7160.clone() }), f64::NAN);
                            if ((self.g_S_6391.r().d[20].get() > 0.6) && (j_7153 > 2)) {
                                self.f_px_941_1((k_7154 + 2), (y_7152 + j_7153), &c2_7160, f64::NAN);
                            }
                            j_7153 = j_7153 + 1;
                        }
                    }
                }
                i_7149 = i_7149 + 1;
            }
        }
        a_2_10347 = m::max(self.g_slu_6413.get(), (self.g_cv_6412.get() * 0.8));;
        if (a_2_10347 > 0.1) {
            x_3_10352 = 0;;
            'l3: while (x_3_10352 < 128) {
                X_3_10350 = self.f_wrap_950_3((x_3_10352 + o_7157), 3000);;
                q_4_10356 = self.f_hsh_938_1((X_3_10350 * 2.9));;
                if (q_4_10356 < 0.36) {
                    h_7156 = i64f(m::round((a_2_10347 * (1.0 + (13.0 * q_4_10356)))));;
                    self.f_vl_943_0(x_3_10352, ((50 + 5) + i64f(m::round(self.f_rise_958_1((x_3_10352 + o_7157))))), h_7156, &ic_7161, 0.95);
                }
                x_3_10352 = x_3_10352 + 1;
            }
        }
    }

    fn f_beam_1020(&self) {
        let mut x_7136: f64 = f64::NAN;
        let mut y_7137: i64 = 0;
        let mut X_7138: i64 = 0;
        let mut o_7139: i64 = 0;
        let mut c1_7140: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7141: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7142: Arr<f64> = <Arr<f64>>::u();
        let mut c4_7143: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7144: f64 = f64::NAN;
        let mut wh_7145: Arr<f64> = <Arr<f64>>::u();
        let mut i_7146: i64 = 0;
        let mut ne_7147: Arr<f64> = <Arr<f64>>::u();
        let mut k_7148: i64 = 0;
        let mut x_3_10342: i64 = 0;
        let mut y_3_10344: i64 = 0;
        o_7139 = i64f(m::round(self.g_VS_6419.get()));
        c1_7140 = self.f_A_955(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0);
        c2_7141 = self.f_A_955(&Arr::of(vec![212.0, 220.0, 232.0]), 0.0);
        c3_7142 = self.f_A_955(&Arr::of(vec![148.0, 164.0, 192.0]), 0.0);
        c4_7143 = self.f_A_955(&Arr::of(vec![100.0, 120.0, 152.0]), 0.0);
        sn_7144 = m::max(m::max(self.g_cv_6412.get(), (self.g_S_6391.r().d[22].get() * 0.8)), (self.g_slu_6413.get() * 0.7));
        wh_7145 = (if (self.g_slu_6413.get() > self.g_cv_6412.get()) { self.f_A_955(&Arr::of(vec![216.0, 224.0, 232.0]), 0.0) } else { self.f_A_955(&Arr::of(vec![251.0, 253.0, 255.0]), 0.0) });
        ne_7147 = self.g_NEO_6470.get(0);
        i_7146 = (-1);;
        'l1: while (i_7146 < 3) {
            x_7136 = ((((i_7146 * 75) as f64) - self.f_wrap_950_3(o_7139, 75)) + 20.0);;
            y_7137 = ((50 + i64f(m::round(self.f_rise_958_0((x_7136 + (o_7139 as f64)))))) + 4);;
            self.f_rect_940_4(x_7136, y_7137, 6, 2, &c3_7142, f64::NAN);
            self.f_rect_940_4((x_7136 + 1.0), (y_7137 + 2), 4, 14, &c2_7141, f64::NAN);
            self.f_vl_943_2((x_7136 + 1.0), (y_7137 + 2), 14, &c4_7143, f64::NAN);
            self.f_vl_943_2((x_7136 + 4.0), (y_7137 + 2), 14, &c1_7140, f64::NAN);
            if (self.g_cv_6412.get() > 0.3) {
                self.f_hl_942_2((x_7136 - 1.0), y_7137, 2, &wh_7145, f64::NAN);
            }
            i_7146 = i_7146 + 1;
        }
        x_3_10342 = 0;;
        'l2: while (x_3_10342 < 128) {
            X_7138 = (x_3_10342 + o_7139);;
            y_3_10344 = (50 + i64f(m::round(self.f_rise_958_1(X_7138))));;
            self.f_vl_943_0(x_3_10342, y_3_10344, 1, &c1_7140, f64::NAN);
            self.f_vl_943_0(x_3_10342, (y_3_10344 + 1), 2, &c2_7141, f64::NAN);
            self.f_vl_943_0(x_3_10342, (y_3_10344 + 3), 1, &c3_7142, f64::NAN);
            self.f_vl_943_0(x_3_10342, (y_3_10344 + 4), 1, &c4_7143, f64::NAN);
            if (self.f_wrap_950_3(X_7138, 25) == 0.0) {
                self.f_vl_943_0(x_3_10342, (y_3_10344 + 1), 3, &c3_7142, f64::NAN);
            }
            if (self.g_NEON_6411.get() > 0.05) {
                self.f_px_941_1(x_3_10342, (y_3_10344 + 3), &ne_7147, (self.g_NEON_6411.get() * 0.8));
            }
            if ((sn_7144 > 0.03) && (self.f_hsh_938_1((self.f_wrap_950_3(X_7138, 3000) * 1.7)) < (sn_7144 * 1.5))) {
                k_7148 = (if (((sn_7144 > 0.6) && (self.f_n1_949_0(((X_7138 as f64) / 3.0), 71) > 0.4)) && (x_3_10342 > (107 + 3))) { 1 } else { 0 });;
                self.f_vl_943_0(x_3_10342, (y_3_10344 - k_7148), (1 + k_7148), &wh_7145, f64::NAN);
            }
            if (self.g_wet_6415.get() > 0.05) {
                self.f_px_941_1(x_3_10342, y_3_10344, &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), (self.g_wet_6415.get() * (0.3 + (0.3 * self.f_n1_949_0(((X_7138 as f64) / 7.0), 72)))));
            }
            x_3_10342 = x_3_10342 + 1;
        }
    }

    fn f_lean_959(&self, X_6673: f64) -> f64 {
        return (m::sin((((X_6673 * 6.283185307179586) / 600.0) + 2.0)) + (0.4 * m::sin(((X_6673 * 6.283185307179586) / 375.0))));
    }

    fn f_R_956(&self, col_6667: &Arr<f64>) -> Arr<f64> {
        let mut e_6668: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10039: Arr<f64> = <Arr<f64>>::u();
        e_6668 = self.g_RC_6407.r().get(ckey(&col_6667.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6668.clone().some() {
            return e_6668.clone();
        }
        e_2_10039 = self.f_C_1(&col_6667);;
        return { let t0 = self.g_RC_6407.get(); let t1 = col_6667.clone(); let t2 = Arr::<f64>::of(vec![((e_2_10039.get(0) * self.g_DAMB_6398.r().get(0)) / 255.0), ((e_2_10039.get(1) * self.g_DAMB_6398.r().get(1)) / 255.0), ((e_2_10039.get(2) * self.g_DAMB_6398.r().get(2)) / 255.0)]); t0.set(ckey(&t1.slice(f64::NAN, f64::NAN).arr3()), t2.clone()); t2 };
    }

    fn f_gold_1024(&self, c_7181: &Arr<f64>) -> Arr<f64> {
        return self.f_mix_939(&self.f_mix_939(&self.f_R_956(&c_7181), &self.f_C_1(&c_7181), 0.38), &Arr::of(vec![255.0, 156.0, 80.0]), ((0.16 * self.g_N_6390.get()) + (0.08 * self.g_U_6389.get())));
    }

    fn f_rect_940_8(&self, x_6551: i64, y_6552: i64, w_6553: f64, h_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = x_6551;
        y0_6558 = y_6552;
        x1_6559 = (x0_6557 + i64f(m::ceil(w_6553)));
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555.get(0);
        g_6565 = c_6555.get(1);
        b_6566 = c_6555.get(2);
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_hl_942_6(&self, x_6572: i64, y_6573: i64, w_6574: f64, c_6575: &Arr<f64>, a_6576: f64) {
        self.f_rect_940_8(x_6572, y_6573, w_6574, 1, &c_6575, a_6576);
    }

    fn f_hl_942_7(&self, x_6572: i64, y_6573: i64, w_6574: i64, c_6575: [f64; 3], a_6576: f64) {
        self.f_rect_940_1(x_6572, y_6573, w_6574, 1, c_6575, a_6576);
    }

    fn f_inside_1026(&self, a_7216: i64, b_7217: i64, y_7218: i64, k_7219: i64, li_7220: f64) {
        let mut i_7221: i64 = 0;
        let mut x_7222: f64 = f64::NAN;
        let mut w_7223: i64 = 0;
        let mut m_7224: i64 = 0;
        let mut e_7225: i64 = 0;
        let mut c_7226: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut h_7227: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g1_7228: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7229: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7230: Arr<f64> = <Arr<f64>>::u();
        let mut B_7231: [f64; 3] = <[f64; 3]>::u();
        c_7226 = Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_R_956(&Arr::of(vec![244.0, 124.0, 100.0])), &Arr::of(vec![204.0, 100.0, 84.0]), (0.3 * li_7220)), self.f_mix_939(&self.f_R_956(&Arr::of(vec![92.0, 156.0, 216.0])), &Arr::of(vec![72.0, 120.0, 184.0]), (0.3 * li_7220))]);
        h_7227 = Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_R_956(&Arr::of(vec![255.0, 180.0, 156.0])), &Arr::of(vec![248.0, 144.0, 124.0]), (0.45 * li_7220)), self.f_mix_939(&self.f_R_956(&Arr::of(vec![160.0, 208.0, 248.0])), &Arr::of(vec![116.0, 176.0, 236.0]), (0.45 * li_7220))]);
        g1_7228 = self.f_mix_939(&self.f_R_956(&Arr::of(vec![88.0, 184.0, 112.0])), &Arr::of(vec![60.0, 144.0, 88.0]), (0.3 * li_7220));
        g2_7229 = self.f_mix_939(&self.f_R_956(&Arr::of(vec![152.0, 220.0, 124.0])), &Arr::of(vec![112.0, 184.0, 92.0]), (0.3 * li_7220));
        wd_7230 = self.f_mix_939(&self.f_R_956(&Arr::of(vec![224.0, 164.0, 104.0])), &Arr::of(vec![180.0, 124.0, 76.0]), (0.4 * li_7220));
        B_7231 = [1.0, 10.0, 30.0];
        self.f_hl_942_7((a_7216 + 2), (y_7218 + 4), ((b_7217 - a_7216) - 2), [255.0, 244.0, 208.0], (0.25 + (0.6 * li_7220)));
        i_7221 = 0;;
        'l1: while (i_7221 < 3) {
            'c1: {
                x_7222 = ((a_7216 as f64) + vg(&B_7231, i_7221));;
                w_7223 = (if (i_7221 == 1) { 9 } else { 8 });;
                if ((x_7222 + (w_7223 as f64)) > ((b_7217 + 1) as f64)) {
                    break 'c1;
                }
                e_7225 = (i32i((i_7221 + k_7219)) & i32i(1));;
                m_7224 = (if (i_7221 == 1) { 2 } else { 1 });;
                self.f_rect_940_4(x_7222, (y_7218 + 5), 2, 5, &c_7226.get(e_7225), f64::NAN);
                self.f_rect_940_4((x_7222 + 2.0), (y_7218 + 8), m_7224, 2, &c_7226.get(e_7225), f64::NAN);
                self.f_hl_942_2(x_7222, (y_7218 + 5), 2, &h_7227.get(e_7225), f64::NAN);
                self.f_rect_940_4(((x_7222 + (w_7223 as f64)) - 2.0), (y_7218 + 5), 2, 5, &c_7226.get(e_7225), f64::NAN);
                self.f_rect_940_4((((x_7222 + (w_7223 as f64)) - 2.0) - (m_7224 as f64)), (y_7218 + 8), m_7224, 2, &c_7226.get(e_7225), f64::NAN);
                self.f_hl_942_2(((x_7222 + (w_7223 as f64)) - 2.0), (y_7218 + 5), 2, &h_7227.get(e_7225), f64::NAN);
                if (i_7221 == 1) {
                    self.f_vl_943_2((x_7222 + 4.0), (y_7218 + 6), 4, &g1_7228, f64::NAN);
                    self.f_vl_943_2((x_7222 + 3.0), (y_7218 + 6), 2, &g2_7229, f64::NAN);
                    self.f_vl_943_2((x_7222 + 5.0), (y_7218 + 5), 3, &g1_7228, f64::NAN);
                    self.f_px_941_4((x_7222 + 5.0), (y_7218 + 5), &g2_7229, f64::NAN);
                } else {
                    self.f_hl_942_2((x_7222 + 2.0), (y_7218 + 7), 4, &wd_7230, f64::NAN);
                    self.f_rect_940_4((x_7222 + 3.0), (y_7218 + 8), 2, 2, &wd_7230, 0.55);
                }
            }
            i_7221 = i_7221 + 1;
        }
    }

    fn f_vl_943_3(&self, x_6577: i64, y_6578: i64, h_6579: i64, c_6580: [f64; 3], a_6581: f64) {
        self.f_rect_940_1(x_6577, y_6578, 1, h_6579, c_6580, a_6581);
    }

    fn f_cone_1028(&self, x_7240: i64, y_7241: i64, a_7242: f64) {
        let mut a_7242 = a_7242;
        let mut i_7243: i64 = 0;
        let mut h_7244: i64 = 0;
        let mut f_7245: f64 = f64::NAN;
        f_7245 = self.f_clamp_936_0(((((((self.g_w1_6394.r().d[2].get() + (0.4 * self.g_w1_6394.r().d[9].get())) + (0.5 * self.g_w1_6394.r().d[10].get())) + (0.5 * self.g_w1_6394.r().d[0].get())) + (0.35 * self.g_w1_6394.r().d[8].get())) + (0.3 * self.g_w1_6394.r().d[11].get())) + (0.25 * self.g_N_6390.get())), 0, 1);
        a_7242 = (a_7242 * (f_7245 * 0.5));;
        if (a_7242 > 0.02) {
            i_7243 = 0;;
            'l1: while (i_7243 < (128 - x_7240)) {
                h_7244 = (1 + i64f(m::round(((i_7243 as f64) * 0.22))));;
                self.f_vl_943_3((x_7240 + i_7243), ((y_7241 - h_7244) + 1), (h_7244 * 2), [255.0, 242.0, 200.0], (a_7242 * (1.0 - ((i_7243 as f64) / 40.0))));
                i_7243 = i_7243 + 1;
            }
        }
    }

    fn f_head_1027(&self, x1_7232: i64, y_7233: i64, y1_7234: &Arr<f64>, y2_7235: &Arr<f64>, y3_7236: &Arr<f64>, gl_7237: &Arr<f64>) {
        let mut j_7238: i64 = 0;
        let mut w_7239: i64 = 0;
        let mut j_2_10396: i64 = 0;
        let mut j_3_10397: i64 = 0;
        j_7238 = 1;;
        'l1: while (j_7238 < 9) {
            w_7239 = i64f(m::round((6.0 + ((j_7238 as f64) * 0.9))));;
            self.f_hl_942_2(((((x1_7232 as f64) - self.g_NOS_6515.get(j_7238)) - (w_7239 as f64)) - ((if (j_7238 < 3) { 1 } else { 2 }) as f64)), (y_7233 + j_7238), w_7239, &gl_7237, 0.96);
            self.f_px_941_4(((((x1_7232 as f64) - self.g_NOS_6515.get(j_7238)) - (w_7239 as f64)) - ((if (j_7238 < 3) { 2 } else { 3 }) as f64)), (y_7233 + j_7238), &y1_7234, f64::NAN);
            j_7238 = j_7238 + 1;
        }
        j_2_10396 = 2;;
        'l2: while (j_2_10396 < 6) {
            self.f_hl_942_2(((((x1_7232 as f64) - self.g_NOS_6515.get(j_2_10396)) - 5.0) + ((i32i(j_2_10396) >> (1 & 31)) as f64)), (y_7233 + j_2_10396), 2, &self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), 0.55);
            j_2_10396 = j_2_10396 + 1;
        }
        j_3_10397 = 9;;
        'l3: while (j_3_10397 < 15) {
            self.f_hl_942_2((((x1_7232 as f64) - self.g_NOS_6515.get(j_3_10397)) - ((if (j_3_10397 > 11) { 7 } else { 10 }) as f64)), (y_7233 + j_3_10397), (if (j_3_10397 > 11) { 7 } else { 10 }), &(if (j_3_10397 > 12) { y3_7236.clone() } else { y2_7235.clone() }), f64::NAN);
            j_3_10397 = j_3_10397 + 1;
        }
        self.f_hl_942_0((x1_7232 - 7), (y_7233 + 10), 5, &self.f_mix_939(&self.f_R_956(&Arr::of(vec![255.0, 255.0, 255.0])), &Arr::of(vec![255.0, 251.0, 224.0]), self.g_S_6391.r().d[8].get()), f64::NAN);
        if (self.g_S_6391.r().d[8].get() > 0.05) {
            self.f_glow_947_0((x1_7232 - 3), (y_7233 + 10), 6, &Arr::of(vec![255.0, 240.0, 192.0]), (0.75 * self.g_S_6391.r().d[8].get()));
            self.f_cone_1028(x1_7232, (y_7233 + 10), self.g_S_6391.r().d[8].get());
        }
    }

    fn f_car_1025(&self, x0_7182: i64, x1_7183: i64, y_7184: i64, le_7185: f64, front_7186: bool, gl_7187: &Arr<f64>, li_7188: f64, k_7189: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut j_7190: i64 = 0;
        let mut w_7191: f64 = f64::NAN;
        let mut c_7192: Arr<f64> = <Arr<f64>>::u();
        let mut e_7193: f64 = f64::NAN;
        let mut i_7194: i64 = 0;
        let mut x_7195: i64 = 0;
        let mut p_7196: i64 = 0;
        let mut q_7198: f64 = f64::NAN;
        let mut m_7199: f64 = f64::NAN;
        let mut r_7200: f64 = f64::NAN;
        let mut y1_7201: Arr<f64> = <Arr<f64>>::u();
        let mut y2_7202: Arr<f64> = <Arr<f64>>::u();
        let mut y3_7203: Arr<f64> = <Arr<f64>>::u();
        let mut si_7204: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7205: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7206: Arr<f64> = <Arr<f64>>::u();
        let mut wa_7207: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7208: f64 = f64::NAN;
        let mut a_7209: f64 = f64::NAN;
        let mut P_7210: Ta<f64> = <Ta<f64>>::u();
        let mut q0_7211: f64 = f64::NAN;
        let mut off_7212: i64 = 0;
        let mut sn_7213: f64 = f64::NAN;
        let mut wh_7214: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7215: f64 = f64::NAN;
        let mut j_2_10364: i64 = 0;
        let mut a_3_10367: f64 = f64::NAN;
        let mut c_3_10369: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10371: i64 = 0;
        let mut x_4_10372: i64 = 0;
        let mut x_5_10373: i64 = 0;
        let mut x_6_10374: i64 = 0;
        let mut x_7_10375: i64 = 0;
        let mut e_3_10377: f64 = f64::NAN;
        let mut p_3_10379: i64 = 0;
        let mut i_3_10381: i64 = 0;
        let mut i_4_10382: i64 = 0;
        let mut i_5_10383: i64 = 0;
        let mut q_2_10384: i64 = 0;
        let mut q_4_10386: f64 = f64::NAN;
        let mut q_5_10387: f64 = f64::NAN;
        let mut r_2_10389: f64 = f64::NAN;
        let mut r_3_10390: f64 = f64::NAN;
        y1_7201 = self.f_gold_1024(&Arr::of(vec![255.0, 228.0, 88.0]));
        y2_7202 = self.f_gold_1024(&Arr::of(vec![255.0, 200.0, 60.0]));
        y3_7203 = self.f_gold_1024(&Arr::of(vec![236.0, 152.0, 56.0]));
        si_7204 = self.f_R_956(&Arr::of(vec![240.0, 244.0, 250.0]));
        s2_7205 = self.f_R_956(&Arr::of(vec![184.0, 196.0, 216.0]));
        dk_7206 = self.f_R_956(&Arr::of(vec![80.0, 96.0, 132.0]));
        wa_7207 = self.f_C_1(&Arr::of(vec![255.0, 220.0, 152.0]));
        rf_7208 = (3.0 + (le_7185 * 0.8));
        P_7210 = self.g_S_6391.r().PB_.r().get(2);
        q0_7211 = ((self.g_REFL_6440.r().len() as f64) / 5.0);
        off_7212 = i64f(m::round(((self.g_VS_6419.get() * 0.8) + ((k_7189 * 41) as f64))));
        sn_7213 = m::max(self.f_sm_948(self.g_cv_6412.get()), (self.g_S_6391.r().d[22].get() * 0.4));
        wh_7214 = self.f_R_956(&Arr::of(vec![251.0, 253.0, 255.0]));
        sh_7215 = self.f_clamp_936_0((0.5 + (0.18 * le_7185)), 0, 1);
        self.f_rect_940_0((x0_7182 - 3), (y_7184 + 2), 4, 12, &self.f_R_956(&Arr::of(vec![72.0, 88.0, 124.0])), f64::NAN);
        self.f_vl_943_0((x0_7182 - 2), (y_7184 + 3), 10, &self.f_R_956(&Arr::of(vec![108.0, 124.0, 160.0])), f64::NAN);
        j_7190 = 0;;
        'l1: while (j_7190 < 16) {
            'c1: {
                w_7191 = (((x1_7183 - x0_7182) as f64) - (if front_7186 { self.g_NOS_6515.get(j_7190) } else { 0.0 }));;
                if (j_7190 == 0) {
                    self.f_hl_942_6((x0_7182 + 1), y_7184, (w_7191 - 2.0), &y1_7201, f64::NAN);
                    break 'c1;
                }
                if (j_7190 < 4) {
                    a_7209 = self.f_clamp_936_1(((rf_7208 - (j_7190 as f64)) + 0.5), 0.0, 1.0);;
                    c_7192 = (if (a_7209 >= 1.0) { (if (j_7190 < 2) { y1_7201.clone() } else { y2_7202.clone() }) } else { self.f_mix_939(&y3_7203, &y2_7202, a_7209) });;
                    self.f_hl_942_6(x0_7182, (y_7184 + j_7190), w_7191, &c_7192, f64::NAN);
                    break 'c1;
                }
                if (j_7190 < 10) {
                    x_7195 = 0.max((x0_7182 + 1));; e_7193 = m::min(128.0, (((x0_7182 as f64) + w_7191) - ((if front_7186 { 0 } else { 1 }) as f64)));; p_7196 = ((((y_7184 + j_7190) * 128) + x_7195) * 3);;
                    'l2: while ((x_7195 as f64) < e_7193) {
                        a_3_10367 = 0.42;;
                        { let t0 = p_7196; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((gl_7187.get(0) - (l_g_fb_5.geti(p_7196) as f64)) * a_3_10367)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_7196 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((gl_7187.get(1) - (l_g_fb_5.geti((p_7196 + 1)) as f64)) * a_3_10367)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_7196 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((gl_7187.get(2) - (l_g_fb_5.geti((p_7196 + 2)) as f64)) * a_3_10367)); l_g_fb_5.set(t6, t8);  };
                        if (!front_7186 || (x_7195 < (x1_7183 - 21))) {
                            { let t9 = p_7196; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((wa_7207.get(0) - (l_g_fb_5.geti(p_7196) as f64)) * li_7188)); l_g_fb_5.set(t9, t11);  };
                            { let t12 = (p_7196 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((wa_7207.get(1) - (l_g_fb_5.geti((p_7196 + 1)) as f64)) * li_7188)); l_g_fb_5.set(t12, t14);  };
                            { let t15 = (p_7196 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((wa_7207.get(2) - (l_g_fb_5.geti((p_7196 + 2)) as f64)) * li_7188)); l_g_fb_5.set(t15, t17);  };
                        }
                        x_7195 = x_7195 + 1; p_7196 = (p_7196 + 3);;
                    }
                    self.f_vl_943_0(x0_7182, (y_7184 + j_7190), 1, &y2_7202, f64::NAN);
                    if !front_7186 {
                        self.f_vl_943_0((x1_7183 - 1), (y_7184 + j_7190), 1, &y2_7202, f64::NAN);
                    }
                    break 'c1;
                }
                if (j_7190 == 10) {
                    self.f_hl_942_6(x0_7182, (y_7184 + j_7190), w_7191, &si_7204, f64::NAN);
                    break 'c1;
                }
                if (j_7190 < 14) {
                    c_3_10369 = (if (j_7190 < 12) { si_7204.clone() } else { s2_7205.clone() });;
                    i_7194 = (13 - j_7190);;
                    x_3_10371 = 0.max(x0_7182);; e_3_10377 = m::min(128.0, ((x0_7182 as f64) + w_7191));; p_3_10379 = ((((y_7184 + j_7190) * 128) + x_3_10371) * 3);;
                    'l3: while ((x_3_10371 as f64) < e_3_10377) {
                        q_7198 = self.f_wrap_950_0((x_3_10371 + off_7212), q0_7211);;
                        q_2_10384 = ({ let t18 = self.g_REFN_6441.r().getif(q_7198); if (t18 != 0) { t18 } else { self.g_REFL_6440.r().getif(((((i_7194 + (if (j_7190 == 12) { 1 } else { 0 })) as f64) * q0_7211) + q_7198)) } } * 3);;
                        m_7199 = (if (q_2_10384 != 0) { (if ((q_2_10384 > 71) && (q_2_10384 < 80)) { (0.5 + (0.45 * self.g_NEON_6411.get())) } else { 0.52 }) } else { 0.42 });;
                        r_7200 = (if (q_2_10384 != 0) { P_7210.get(q_2_10384) } else { self.g_SK_6396.r().at(1).get(0) });;
                        l_g_fb_5.set(p_3_10379, (c_3_10369.get(0) + ((r_7200 - c_3_10369.get(0)) * m_7199)));;
                        r_2_10389 = (if (q_2_10384 != 0) { P_7210.get((q_2_10384 + 1)) } else { self.g_SK_6396.r().at(1).get(1) });;
                        l_g_fb_5.set((p_3_10379 + 1), (c_3_10369.get(1) + ((r_2_10389 - c_3_10369.get(1)) * m_7199)));;
                        r_3_10390 = (if (q_2_10384 != 0) { P_7210.get((q_2_10384 + 2)) } else { self.g_SK_6396.r().at(1).get(2) });;
                        l_g_fb_5.set((p_3_10379 + 2), (c_3_10369.get(2) + ((r_3_10390 - c_3_10369.get(2)) * m_7199)));;
                        x_3_10371 = x_3_10371 + 1; p_3_10379 = (p_3_10379 + 3);;
                    }
                    if front_7186 {
                        self.f_hl_942_2(((((x0_7182 as f64) + w_7191) - 7.0) + ((13 - j_7190) as f64)), (y_7184 + j_7190), (7 - (13 - j_7190)), &y2_7202, f64::NAN);
                    }
                    break 'c1;
                }
                if (j_7190 == 14) {
                    self.f_hl_942_6(x0_7182, (y_7184 + j_7190), w_7191, &dk_7206, f64::NAN);
                    if (self.g_NEON_6411.get() > 0.05) {
                        self.f_hl_942_6((x0_7182 + 1), (y_7184 + j_7190), (w_7191 - 3.0), &self.g_NEO_6470.get(0), (0.9 * self.g_NEON_6411.get()));
                    }
                    break 'c1;
                }
                self.f_hl_942_6((x0_7182 + 3), (y_7184 + j_7190), (w_7191 - 6.0), &dk_7206, f64::NAN);
            }
            j_7190 = j_7190 + 1;
        }
        i_3_10381 = 0;;
        'l4: while (i_3_10381 < 2) {
            x_4_10372 = ((x0_7182 + 6) + (i_3_10381 * ((x1_7183 - x0_7182) - (if front_7186 { 27 } else { 18 }))));;
            self.f_rect_940_0(x_4_10372, (y_7184 + 15), 7, 3, &dk_7206, f64::NAN);
            self.f_hl_942_0(x_4_10372, (y_7184 + 15), 7, &s2_7205, 0.5);
            i_3_10381 = i_3_10381 + 1;
        }
        self.f_inside_1026(x0_7182, (if front_7186 { (x1_7183 - 22) } else { (x1_7183 - 2) }), y_7184, k_7189, li_7188);
        i_4_10382 = 1;;
        'l5: while (i_4_10382 < (if front_7186 { 3 } else { 4 })) {
            x_5_10373 = ((x0_7182 + (i_4_10382 * 10)) - 1);;
            self.f_vl_943_0(x_5_10373, (y_7184 + 4), 6, &(if (i_4_10382 == 2) { y2_7202.clone() } else { self.f_R_956(&Arr::of(vec![224.0, 228.0, 236.0])) }), f64::NAN);
            if (i_4_10382 == 2) {
                self.f_vl_943_0(x_5_10373, (y_7184 + 10), 4, &s2_7205, f64::NAN);
                self.f_vl_943_0((x_5_10373 + 6), (y_7184 + 10), 4, &s2_7205, f64::NAN);
                self.f_vl_943_0((x_5_10373 + 6), (y_7184 + 4), 6, &y2_7202, f64::NAN);
            }
            i_4_10382 = i_4_10382 + 1;
        }
        q_4_10386 = (self.f_wrap_950_2(((self.g_VS_6419.get() * 0.35) + ((k_7189 * 50) as f64)), 260) - 30.0);;
        if ((((self.g_D_6388.get() * self.g_SUN_6403.get()) + (self.g_U_6389.get() * self.g_SUN_6403.get())) + (self.g_N_6390.get() * self.g_MOON_6404.get())) > 0.2) {
            j_2_10364 = 4;;
            'l6: while (j_2_10364 < 10) {
                x_6_10374 = i64f(m::round((((x0_7182 as f64) + q_4_10386) - (j_2_10364 as f64))));;
                if ((x_6_10374 > x0_7182) && ((x_6_10374 as f64) < ((x1_7183 as f64) - (if front_7186 { (self.g_NOS_6515.get(j_2_10364) + 1.0) } else { 1.0 })))) {
                    self.f_hl_942_7(x_6_10374, (y_7184 + j_2_10364), 3.min((x1_7183 - x_6_10374)), [255.0, 255.0, 255.0], (0.42 * (((self.g_D_6388.get() * self.g_SUN_6403.get()) + (self.g_U_6389.get() * self.g_SUN_6403.get())) + ((0.5 * self.g_N_6390.get()) * self.g_MOON_6404.get()))));
                }
                j_2_10364 = j_2_10364 + 1;
            }
        }
        if (self.g_RIA_6409.get() > 0.05) {
            self.f_hl_942_0((x0_7182 + 1), y_7184, ((x1_7183 - x0_7182) - (if front_7186 { 20 } else { 2 })), &self.g_RIM_6408.get(), (0.55 * self.g_RIA_6409.get()));
        }
        if (sn_7213 > 0.05) {
            x_7_10375 = x0_7182;;
            'l7: while (x_7_10375 < (x1_7183 - (if front_7186 { 17 } else { 1 }))) {
                q_5_10387 = self.f_n1_949_0(((((x_7_10375 - x0_7182) as f64) / 3.3) + ((k_7189 * 9) as f64)), 57);;
                if (q_5_10387 < (sn_7213 * 1.3)) {
                    i_5_10383 = (if (self.g_slu_6413.get() > 0.4) { 1 } else { (if ((self.g_cv_6412.get() > 0.6) && (q_5_10387 > 0.3)) { 1 } else { 0 }) });;
                    self.f_vl_943_0(x_7_10375, (y_7184 - i_5_10383), (1 + i_5_10383), &wh_7214, f64::NAN);
                }
                x_7_10375 = x_7_10375 + 1;
            }
        }
        if front_7186 {
            self.f_head_1027(x1_7183, y_7184, &y1_7201, &y2_7202, &y3_7203, &gl_7187);
        }
    }

    fn f_train_1022(&self) {
        let mut o_7162: f64 = f64::NAN;
        let mut k_7163: i64 = 0;
        let mut x0_7164: i64 = 0;
        let mut x1_7165: i64 = 0;
        let mut dy_7166: i64 = 0;
        let mut le_7167: f64 = f64::NAN;
        let mut gl_7168: Arr<f64> = <Arr<f64>>::u();
        let mut li_7169: f64 = f64::NAN;
        let mut c_7170: Arr<f64> = <Arr<f64>>::u();
        o_7162 = self.g_VS_6419.get();
        gl_7168 = self.f_mix_939(&self.f_A_955(&Arr::of(vec![40.0, 80.0, 124.0]), 0.0), &Arr::of(vec![28.0, 56.0, 104.0]), (0.4 * self.g_N_6390.get()));
        li_7169 = self.g_S_6391.r().d[28].get();
        c_7170 = Arr::<f64>::of(vec![]);
        k_7163 = 2;;
        'l1: while (k_7163 >= 0) {
            x1_7165 = ((107 - (k_7163 * 41)) - (if (k_7163 != 0) { 6 } else { 0 }));;
            x0_7164 = (if (k_7163 != 0) { (x1_7165 - 39) } else { (107 - 45) });;
            if (k_7163 == 0) {
                x1_7165 = 107;;
            }
            dy_7166 = i64f(m::round((self.f_rise_958_0((o_7162 + (((x0_7164 + x1_7165) as f64) / 2.0))) + ((0.55 * self.g_w1_6394.r().d[0].get()) * m::sin(((self.g_t_6392.get() * 1.9) - ((k_7163 as f64) * 1.1)))))));;
            le_7167 = (self.f_lean_959((o_7162 + (((x0_7164 + x1_7165) as f64) / 2.0))) + ((1.3 * self.g_w1_6394.r().d[0].get()) * m::sin((((self.g_t_6392.get() * 1.9) + 0.8) - ((k_7163 as f64) * 1.1)))));;
            self.f_car_1025(x0_7164, x1_7165, (34 + dy_7166), le_7167, (k_7163 == 0), &gl_7168, li_7169, k_7163);
            k_7163 = k_7163 - 1;
        }
    }

    fn f_clamp_936_2(&self, v_6541: f64, a_6542: i64, b_6543: f64) -> f64 {
        return (if (v_6541 < (a_6542 as f64)) { (a_6542 as f64) } else { (if (v_6541 > b_6543) { b_6543 } else { v_6541 }) });
    }

    fn f_plume_1029(&self) {
        let mut a_7246: f64 = f64::NAN;
        let mut sn_7247: f64 = f64::NAN;
        let mut wt_7248: f64 = f64::NAN;
        let mut i_7249: i64 = 0;
        let mut h_7250: f64 = f64::NAN;
        let mut x_7251: i64 = 0;
        let mut y_7252: i64 = 0;
        let mut c_7253: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7254: Arr<f64> = <Arr<f64>>::u();
        let mut k_7255: f64 = f64::NAN;
        let mut L_7256: i64 = 0;
        let mut i_2_10401: i64 = 0;
        let mut h_2_10403: i64 = 0;
        let mut h_4_10405: f64 = f64::NAN;
        a_7246 = self.f_clamp_936_2((self.g_S_6391.r().d[3].get() / 14.0), 0, 1.4);
        sn_7247 = (self.g_cv_6412.get() * a_7246);
        wt_7248 = (self.f_clamp_936_2((((self.g_wet_6415.get() * 0.5) + (self.g_S_6391.r().d[20].get() * 0.9)) + (self.g_slu_6413.get() * 0.7)), 0, 1.4) * a_7246);
        y_7252 = (50 + i64f(m::round(self.f_rise_958_0((self.g_VS_6419.get() + 107.0)))));
        c_7253 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.8);
        c2_7254 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6396.r().get(1), &self.g_SK_6396.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);
        k_7255 = m::max((sn_7247 * 1.15), (wt_7248 * 0.62));
        L_7256 = 50;
        if (k_7255 < 0.06) {
            return;
        }
        i_7249 = (-5);;
        'l1: while (i_7249 < L_7256) {
            'c1: {
                x_7251 = (107 - i_7249);;
                h_7250 = (if (i_7249 < 0) { (((i_7249 + 6) as f64) * 1.1) } else { (6.5 * m::pow((1.0 - ((i_7249 as f64) / (L_7256 as f64))), 0.9)) });;
                h_2_10403 = i64f(m::round(((((k_7255 * h_7250) * (if (i_7249 < 14) { 0.62 } else { (0.62 + (0.38 * self.f_sm_948((((i_7249 - 14) as f64) / 12.0)))) })) * (0.3 + (1.15 * self.f_n1_949_0((((i_7249 as f64) - (self.g_t_6392.get() * 34.0)) / 2.3), 51)))) * (0.7 + (0.5 * self.f_n1_949_0((((i_7249 as f64) - (self.g_t_6392.get() * 26.0)) / 9.0), 52))))));;
                if (h_2_10403 < 1) {
                    break 'c1;
                }
                self.f_vl_943_0(x_7251, ((y_7252 + 1) - h_2_10403), h_2_10403, &c2_7254, 0.9);
                self.f_vl_943_0(x_7251, ((y_7252 + 1) - h_2_10403), 1.max((i32i(h_2_10403) >> (1 & 31))), &c_7253, 0.95);
                if (self.f_n1_949_0((((i_7249 as f64) - (self.g_t_6392.get() * 30.0)) / 2.0), 53) > 0.66) {
                    self.f_px_941_1((x_7251 - 1), ((y_7252 - 1) - h_2_10403), &c_7253, 0.8);
                }
            }
            i_7249 = i_7249 + 1;
        }
        if (sn_7247 > 0.1) {
            i_2_10401 = 0;;
            'l2: while (i_2_10401 < 14) {
                h_4_10405 = self.f_wrap_950_2(((self.g_t_6392.get() * 1.4) + self.f_hsh_938_0((i_2_10401 * 3))), 1);;
                self.f_px_941_3((((107 - 14) as f64) - (h_4_10405 * 92.0)), ((((34 - 1) as f64) - ((5.0 * h_4_10405) * self.f_hsh_938_0((i_2_10401 * 7)))) + (2.0 * m::sin(((h_4_10405 * 9.0) + (i_2_10401 as f64))))), [255.0, 255.0, 255.0], (sn_7247 * (1.0 - h_4_10405)));
                i_2_10401 = i_2_10401 + 1;
            }
        }
    }

    fn f_signal_1023(&self) {
        let mut X_7171: i64 = 0;
        let mut x_7172: i64 = 0;
        let mut y_7173: i64 = 0;
        let mut q_7174: f64 = f64::NAN;
        let mut red_7175: f64 = f64::NAN;
        let mut gr_7176: f64 = f64::NAN;
        let mut b_7177: Arr<f64> = <Arr<f64>>::u();
        let mut p_7178: Arr<f64> = <Arr<f64>>::u();
        let mut m_7179: Arr<f64> = <Arr<f64>>::u();
        let mut of_7180: Arr<f64> = <Arr<f64>>::u();
        X_7171 = (424 + (600 * i64f(m::ceil((((self.g_VS_6419.get() - 424.0) - 8.0) / 600.0)))));
        x_7172 = i64f(m::round(((X_7171 as f64) - self.g_VS_6419.get())));
        y_7173 = (50 + i64f(m::round(self.f_rise_958_1(X_7171))));
        b_7177 = self.f_A_955(&Arr::of(vec![52.0, 68.0, 108.0]), 0.0);
        p_7178 = self.f_A_955(&Arr::of(vec![244.0, 246.0, 250.0]), 0.0);
        m_7179 = self.f_A_955(&Arr::of(vec![168.0, 180.0, 204.0]), 0.0);
        of_7180 = self.f_mix_939(&b_7177, &Arr::of(vec![16.0, 24.0, 48.0]), 0.4);
        if (x_7172 > (128 + 8)) {
            return;
        }
        q_7174 = (if (m::abs(((self.f_wrap_950_2(((X_7171 as f64) - self.g_S_6391.r().d[7].get()), 3000) - 424.0) + 310.0)) < 1.0) { self.g_S_6391.r().d[6].get() } else { 0.0 });;
        red_7175 = self.f_sm_948(((q_7174 * 2.0) - 1.0));;
        gr_7176 = self.f_sm_948((1.0 - (q_7174 * 2.0)));;
        self.f_rect_940_0((x_7172 - 2), (y_7173 + 1), 5, 3, &m_7179, f64::NAN);
        self.f_vl_943_0(x_7172, (y_7173 - 12), 14, &p_7178, f64::NAN);
        self.f_vl_943_0((x_7172 + 1), (y_7173 - 12), 14, &m_7179, f64::NAN);
        self.f_rect_940_0((x_7172 - 2), (y_7173 - 21), 6, 10, &p_7178, f64::NAN);
        self.f_rect_940_0((x_7172 - 1), (y_7173 - 20), 4, 8, &b_7177, f64::NAN);
        self.f_rect_940_0((x_7172 - 1), (y_7173 - 20), 4, 4, &self.f_mix_939(&of_7180, &Arr::of(vec![255.0, 48.0, 56.0]), red_7175), f64::NAN);
        self.f_rect_940_0((x_7172 - 1), (y_7173 - 16), 4, 4, &self.f_mix_939(&of_7180, &Arr::of(vec![56.0, 240.0, 136.0]), gr_7176), f64::NAN);
        if (red_7175 > 0.4) {
            self.f_rect_940_1(x_7172, (y_7173 - 19), 2, 2, [255.0, 156.0, 140.0], red_7175);
        }
        if (gr_7176 > 0.4) {
            self.f_rect_940_1(x_7172, (y_7173 - 15), 2, 2, [192.0, 255.0, 216.0], gr_7176);
        }
        self.f_glow_947_1(((x_7172 as f64) + 0.5), (y_7173 - 18), 8, &Arr::of(vec![255.0, 48.0, 48.0]), (0.5 * red_7175));
        self.f_glow_947_1(((x_7172 as f64) + 0.5), (y_7173 - 14), 5, &Arr::of(vec![48.0, 232.0, 128.0]), (0.3 * gr_7176));
    }

    fn f_slush_1034(&self) {
        let mut i_7289: i64 = 0;
        let mut q_7290: f64 = f64::NAN;
        let mut n_7291: i64 = 0;
        let mut x_7292: i64 = 0;
        let mut y_7293: f64 = f64::NAN;
        let mut a_7294: f64 = f64::NAN;
        let mut c_7295: Arr<f64> = <Arr<f64>>::u();
        a_7294 = self.g_slu_6413.get();
        c_7295 = self.f_A_955(&Arr::of(vec![228.0, 236.0, 242.0]), 0.0);
        i_7289 = 0;;
        'l1: while ((i_7289 as f64) < (5.0 * a_7294)) {
            q_7290 = ((self.g_t_6392.get() * 0.34) + ((i_7289 as f64) * 0.21));;
            n_7291 = i64f(m::floor(q_7290));;
            q_7290 = (q_7290 - (n_7291 as f64));;
            x_7292 = (8 + i64f(m::floor((self.f_hsh_938_1((((i_7289 as f64) * 3.7) + (n_7291 as f64))) * 78.0))));;
            y_7293 = (if (q_7290 < 0.45) { (((34 + 1) as f64) + (q_7290 * 5.0)) } else { (((34 + 3) as f64) + (m::sq(((q_7290 - 0.45) / 0.55)) * 26.0)) });;
            self.f_rect_940_3(((x_7292 as f64) - (if (q_7290 > 0.45) { ((q_7290 - 0.45) * 9.0) } else { 0.0 })), y_7293, (if (q_7290 < 0.45) { 5 } else { 3 }), 2, &c_7295, f64::NAN);
            i_7289 = i_7289 + 1;
        }
    }

    fn f_blit_992_3(&self, s_6865: &R<S13>, off_6866: i64, P_6867: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6868: i64 = 0;
        let mut x_6869: i64 = 0;
        let mut p_6870: f64 = f64::NAN;
        let mut v_6871: i64 = 0;
        let mut r_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut m_6874: Ta<u8> = <Ta<u8>>::u();
        let mut o_6875: f64 = f64::NAN;
        let mut off_2_10185: f64 = f64::NAN;
        w_6873 = s_6865.w_.get();
        m_6874 = s_6865.m_.get();
        off_2_10185 = self.f_wrap_950_0(off_6866, w_6873);;
        y_6868 = 0;;
        'l1: while ((y_6868 as f64) < s_6865.h_.get()) {
            p_6870 = (((s_6865.y0_.get() + (y_6868 as f64)) * 128.0) * 3.0);;
            r_6872 = ((y_6868 as f64) * w_6873);;
            o_6875 = off_2_10185;;
            x_6869 = 0;;
            'l2: while (x_6869 < 128) {
                v_6871 = (m_6874.getif((r_6872 + o_6875)) * 3);;
                if (v_6871 != 0) {
                    l_g_fb_5.setf(p_6870, P_6867.get(v_6871));;
                    l_g_fb_5.setf((p_6870 + 1.0), P_6867.get((v_6871 + 1)));;
                    l_g_fb_5.setf((p_6870 + 2.0), P_6867.get((v_6871 + 2)));;
                }
                if ({ o_6875 = o_6875 + 1.0; o_6875 } == w_6873) {
                    o_6875 = 0.0;;
                }
                x_6869 = x_6869 + 1; p_6870 = (p_6870 + 3.0);;
            }
            y_6868 = y_6868 + 1;
        }
    }

    fn f_pillars_1030(&self) {
        let mut i_7257: i64 = 0;
        let mut x_7258: f64 = f64::NAN;
        let mut y_7259: i64 = 0;
        let mut c1_7260: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7261: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7262: Arr<f64> = <Arr<f64>>::u();
        let mut g1_7263: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7264: Arr<f64> = <Arr<f64>>::u();
        let mut q_7265: f64 = f64::NAN;
        let mut r_7266: i64 = 0;
        let mut wh_7267: Arr<f64> = <Arr<f64>>::u();
        c1_7260 = self.f_A_955(&Arr::of(vec![244.0, 246.0, 250.0]), 0.0);
        c2_7261 = self.f_A_955(&Arr::of(vec![196.0, 208.0, 224.0]), 0.0);
        c3_7262 = self.f_A_955(&Arr::of(vec![140.0, 156.0, 184.0]), 0.0);
        g1_7263 = self.f_A_955(&Arr::of(vec![140.0, 220.0, 136.0]), 0.0);
        g2_7264 = self.f_A_955(&Arr::of(vec![92.0, 184.0, 128.0]), 0.0);
        wh_7267 = self.f_A_955(&Arr::of(vec![248.0, 252.0, 255.0]), 0.0);
        i_7257 = 0;;
        'l1: while (i_7257 < self.g_PIL_6521.len()) {
            'c1: {
                x_7258 = self.f_at_994_0(self.g_PIL_6521.get(i_7257), 1.6, 4800);;
                if ((x_7258 < -8.0) || (x_7258 > ((128 + 2) as f64))) {
                    break 'c1;
                }
                self.f_rect_940_4(x_7258, 0, 6, 64, &c2_7261, f64::NAN);
                self.f_rect_940_4((x_7258 + 4.0), 0, 2, 64, &c1_7260, f64::NAN);
                self.f_vl_943_2(x_7258, 0, 64, &c3_7262, f64::NAN);
                y_7259 = 0;;
                'l2: while (y_7259 < 64) {
                    q_7265 = self.f_n1_949_0((((y_7259 as f64) / 11.0) + ((i_7257 * 9) as f64)), 81);;
                    if (q_7265 > 0.5) {
                        r_7266 = i64f(m::round((((q_7265 - 0.5) * 9.0) + (2.0 * self.f_n1_949_0((((y_7259 as f64) / 1.6) + (i_7257 as f64)), 82)))));;
                        self.f_hl_942_2(x_7258, y_7259, 7.min(r_7266), &g2_7264, f64::NAN);
                        if (r_7266 > 1) {
                            self.f_hl_942_2(((x_7258 + (r_7266 as f64)) - 2.0), y_7259, 2, &g1_7263, f64::NAN);
                        }
                        if ((self.g_cv_6412.get() > (q_7265 - 0.2)) && (self.f_n1_949_0((((y_7259 as f64) / 1.6) + (i_7257 as f64)), 82) > 0.6)) {
                            self.f_hl_942_2(x_7258, y_7259, r_7266, &wh_7267, f64::NAN);
                        }
                    }
                    y_7259 = y_7259 + 1;
                }
            }
            i_7257 = i_7257 + 1;
        }
    }

    fn f_leaves_1031(&self, a_7268: f64) {
        let mut i_7269: i64 = 0;
        let mut q_7270: f64 = f64::NAN;
        let mut x_7271: f64 = f64::NAN;
        let mut y_7272: f64 = f64::NAN;
        let mut g_7273: f64 = f64::NAN;
        let mut c_7274: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        c_7274 = Arr::<Arr<f64>>::of(vec![self.f_A_955(&Arr::of(vec![255.0, 144.0, 184.0]), f64::NAN), self.f_A_955(&Arr::of(vec![255.0, 224.0, 112.0]), f64::NAN), self.f_A_955(&Arr::of(vec![144.0, 224.0, 128.0]), f64::NAN)]);
        i_7269 = 0;;
        'l1: while (i_7269 < 58) {
            'c1: {
                q_7270 = self.f_wrap_950_2(((self.g_t_6392.get() * (0.42 + (0.2 * self.f_hsh_938_1(((i_7269 as f64) * 2.7))))) + self.f_hsh_938_1(((i_7269 as f64) * 5.1))), 1);;
                x_7271 = (((128 + 12) as f64) - (q_7270 * 160.0));;
                g_7273 = self.f_gust_957(x_7271);;
                if (self.f_hsh_938_1(((i_7269 as f64) * 3.3)) > (a_7268 * (0.45 + g_7273))) {
                    break 'c1;
                }
                y_7272 = (((6.0 + (50.0 * self.f_hsh_938_1(((i_7269 as f64) * 8.7)))) + (8.0 * m::sin(((q_7270 * 9.0) + (i_7269 as f64))))) - (6.0 * g_7273));;
                if (((y_7272 > ((34 - 2) as f64)) && (y_7272 < ((50 + 3) as f64))) && (x_7271 < 107.0)) {
                    break 'c1;
                }
                self.f_hl_942_0(i64f(m::round(x_7271)), i64f(m::round(y_7272)), (if ((i_7269 % 4) != 0) { 2 } else { 3 }), &c_7274.get((i_7269 % 3)), f64::NAN);
                if ((i_7269 % 5) == 0) {
                    self.f_hl_942_0((i64f(m::round(x_7271)) + 1), (i64f(m::round(y_7272)) + 1), 2, &c_7274.get((i_7269 % 3)), f64::NAN);
                }
            }
            i_7269 = i_7269 + 1;
        }
    }

    fn f_clear_1032_0(&self, x_7275: f64, y_7276: f64) -> bool {
        return !(((x_7275 < ((107 - 4) as f64)) && (y_7276 > 34.0)) && (y_7276 < ((50 + 3) as f64)));
    }

    fn f_rect_940_9(&self, x_6551: f64, y_6552: f64, w_6553: i64, h_6554: i64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + h_6554);
        r_6564 = c_6555[0];
        g_6565 = c_6555[1];
        b_6566 = c_6555[2];
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_clear_1032_1(&self, x_7275: f64, y_7276: i64) -> bool {
        return !(((x_7275 < ((107 - 4) as f64)) && (y_7276 > 34)) && (y_7276 < (50 + 3)));
    }

    fn f_falling_1033(&self) {
        let mut i_7277: i64 = 0;
        let mut q_7278: f64 = f64::NAN;
        let mut n_7279: i64 = 0;
        let mut x_7280: f64 = f64::NAN;
        let mut y_7281: i64 = 0;
        let mut a_7282: f64 = f64::NAN;
        let mut c_7283: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7284: Arr<f64> = <Arr<f64>>::u();
        let mut j_7285: i64 = 0;
        let mut sf_7286: i64 = 0;
        let mut v_7287: f64 = f64::NAN;
        let mut sl_7288: f64 = f64::NAN;
        let mut a_2_10414: f64 = f64::NAN;
        let mut a_3_10415: f64 = f64::NAN;
        let mut a_4_10416: f64 = f64::NAN;
        let mut a_5_10417: f64 = f64::NAN;
        let mut a_6_10418: f64 = f64::NAN;
        let mut a_7_10419: f64 = f64::NAN;
        let mut i_2_10420: i64 = 0;
        let mut i_3_10421: i64 = 0;
        let mut i_4_10422: i64 = 0;
        let mut i_5_10423: i64 = 0;
        let mut i_6_10424: i64 = 0;
        let mut i_7_10425: i64 = 0;
        let mut q_3_10427: f64 = f64::NAN;
        let mut q_4_10428: f64 = f64::NAN;
        let mut q_5_10429: f64 = f64::NAN;
        let mut q_6_10430: f64 = f64::NAN;
        let mut q_7_10431: f64 = f64::NAN;
        let mut q_8_10432: f64 = f64::NAN;
        let mut q_9_10433: f64 = f64::NAN;
        let mut n_3_10435: i64 = 0;
        let mut n_4_10436: i64 = 0;
        let mut n_5_10437: i64 = 0;
        let mut n_6_10438: i64 = 0;
        let mut n_7_10439: i64 = 0;
        let mut n_8_10440: i64 = 0;
        let mut x_3_10442: f64 = f64::NAN;
        let mut x_4_10443: f64 = f64::NAN;
        let mut x_5_10444: i64 = 0;
        let mut x_6_10445: f64 = f64::NAN;
        let mut x_7_10446: f64 = f64::NAN;
        let mut x_8_10447: f64 = f64::NAN;
        let mut j_3_10449: i64 = 0;
        let mut j_4_10450: f64 = f64::NAN;
        let mut j_5_10451: f64 = f64::NAN;
        let mut y_2_10452: i64 = 0;
        let mut y_4_10454: f64 = f64::NAN;
        let mut y_5_10455: i64 = 0;
        let mut y_6_10456: f64 = f64::NAN;
        c_7283 = self.f_mix_939(&self.g_SK_6396.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7284 = self.f_mix_939(&self.g_SK_6396.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sl_7288 = (self.g_S_6391.r().d[3].get() * 0.25);
        a_7282 = self.g_pr_6395.r().d[0].get();;
        i_7277 = 0;;
        'l1: while ((i_7277 as f64) < (44.0 * a_7282)) {
            q_7278 = ((self.g_t_6392.get() * 1.05) + self.f_hsh_938_1(((i_7277 as f64) * 3.1)));;
            n_7279 = i64f(m::floor(q_7278));;
            q_7278 = (q_7278 - (n_7279 as f64));;
            x_7280 = ((self.f_hsh_938_1((((i_7277 as f64) * 5.3) + ((n_7279 as f64) * 1.7))) * 150.0) - (q_7278 * 20.0));;
            if self.f_clear_1032_0(x_7280, (q_7278 * 66.0)) {
                j_7285 = 0;;
                'l2: while (j_7285 < 3) {
                    self.f_vl_943_1((x_7280 + ((j_7285 as f64) * 0.7)), ((q_7278 * 66.0) - ((j_7285 * 2) as f64)), 2, &(if ((i32i(i_7277) & i32i(1)) != 0) { c_7283.clone() } else { c2_7284.clone() }), (0.6 - ((j_7285 as f64) * 0.12)));
                    j_7285 = j_7285 + 1;
                }
            }
            i_7277 = i_7277 + 1;
        }
        a_2_10414 = self.g_pr_6395.r().d[1].get();;
        i_2_10420 = 0;;
        'l3: while ((i_2_10420 as f64) < (56.0 * a_2_10414)) {
            q_3_10427 = ((self.g_t_6392.get() * 1.6) + self.f_hsh_938_1(((i_2_10420 as f64) * 3.1)));;
            n_3_10435 = i64f(m::floor(q_3_10427));;
            q_3_10427 = (q_3_10427 - (n_3_10435 as f64));;
            x_3_10442 = ((self.f_hsh_938_1((((i_2_10420 as f64) * 5.3) + ((n_3_10435 as f64) * 1.7))) * 205.0) - (q_3_10427 * 72.0));;
            if self.f_clear_1032_0(x_3_10442, (q_3_10427 * 66.0)) {
                j_3_10449 = 0;;
                'l4: while (j_3_10449 < 6) {
                    self.f_px_941_2((x_3_10442 + ((j_3_10449 as f64) * 1.1)), ((q_3_10427 * 66.0) - (j_3_10449 as f64)), &(if ((i32i(i_2_10420) & i32i(1)) != 0) { c_7283.clone() } else { c2_7284.clone() }), (0.62 - ((j_3_10449 as f64) * 0.08)));
                    j_3_10449 = j_3_10449 + 1;
                }
            }
            i_2_10420 = i_2_10420 + 1;
        }
        a_3_10415 = self.g_pr_6395.r().d[2].get();;
        i_3_10421 = 0;;
        'l5: while ((i_3_10421 as f64) < (70.0 * a_3_10415)) {
            q_4_10428 = ((self.g_t_6392.get() * 1.55) + self.f_hsh_938_1(((i_3_10421 as f64) * 3.1)));;
            n_4_10436 = i64f(m::floor(q_4_10428));;
            q_4_10428 = (q_4_10428 - (n_4_10436 as f64));;
            x_4_10443 = (self.f_hsh_938_1((((i_3_10421 as f64) * 5.3) + ((n_4_10436 as f64) * 1.7))) * 128.0);;
            if self.f_clear_1032_0(x_4_10443, ((q_4_10428 * 74.0) - 4.0)) {
                self.f_vl_943_1(x_4_10443, ((q_4_10428 * 74.0) - 10.0), 9, &(if ((i32i(i_3_10421) & i32i(1)) != 0) { c_7283.clone() } else { c2_7284.clone() }), 0.45);
            }
            i_3_10421 = i_3_10421 + 1;
        }
        a_4_10416 = m::max(m::max(self.g_pr_6395.r().d[2].get(), (self.g_pr_6395.r().d[0].get() * 0.45)), (self.g_pr_6395.r().d[1].get() * 0.5));;
        if (a_4_10416 > 0.05) {
            i_4_10422 = 0;;
            'l6: while ((i_4_10422 as f64) < (26.0 * a_4_10416)) {
                q_5_10429 = ((self.g_t_6392.get() * 1.3) + self.f_hsh_938_1(((i_4_10422 as f64) * 4.3)));;
                n_5_10437 = i64f(m::floor(q_5_10429));;
                q_5_10429 = (q_5_10429 - (n_5_10437 as f64));;
                x_5_10444 = i64f(m::floor(((self.f_hsh_938_1((((i_4_10422 as f64) * 3.3) + ((n_5_10437 as f64) * 2.3))) * 128.0) - (q_5_10429 * sl_7288))));;
                if (((i32i(i_4_10422) & i32i(1)) != 0) && (x_5_10444 < (107 - 20))) {
                    y_7281 = (34 - 1);;
                    if (q_5_10429 < 0.35) {
                        self.f_vl_943_0(x_5_10444, (y_7281 - 1), 2, &c_7283, 0.85);
                    } else {
                        if (q_5_10429 < 0.6) {
                            self.f_px_941_1((x_5_10444 - 1), (y_7281 - 1), &c_7283, 0.7);
                            self.f_px_941_1((x_5_10444 + 2), (y_7281 - 1), &c_7283, 0.7);
                        }
                    }
                } else {
                    y_2_10452 = (56 + i64f(m::floor((self.f_hsh_938_1((((i_4_10422 as f64) * 7.1) + ((n_5_10437 as f64) * 1.7))) * 8.0))));;
                    self.f_hl_942_0(((x_5_10444 - 1) - i64f(m::round((q_5_10429 * 2.0)))), y_2_10452, (3 + i64f(m::round((q_5_10429 * 4.0)))), &c_7283, (0.65 * (1.0 - q_5_10429)));
                }
                i_4_10422 = i_4_10422 + 1;
            }
        }
        a_5_10417 = self.g_pr_6395.r().d[3].get();;
        i_5_10423 = 0;;
        'l7: while ((i_5_10423 as f64) < (46.0 * a_5_10417)) {
            'c7: {
                q_6_10430 = ((self.g_t_6392.get() * (if ((i32i(i_5_10423) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_1(((i_5_10423 as f64) * 3.7)));;
                n_6_10438 = i64f(m::floor(q_6_10430));;
                q_6_10430 = (q_6_10430 - (n_6_10438 as f64));;
                x_6_10445 = ((self.f_hsh_938_1((((i_5_10423 as f64) * 5.9) + ((n_6_10438 as f64) * 1.3))) * 156.0) - (q_6_10430 * 28.0));;
                y_4_10454 = (q_6_10430 * 62.0);;
                if !self.f_clear_1032_0(x_6_10445, y_4_10454) {
                    break 'c7;
                }
                if ((i32i(i_5_10423) & i32i(1)) != 0) {
                    self.f_vl_943_1(x_6_10445, y_4_10454, 2, &c_7283, 0.7);
                    self.f_px_941_2((x_6_10445 + 1.0), (y_4_10454 - 1.0), &c_7283, 0.5);
                } else {
                    self.f_rect_940_9(x_6_10445, y_4_10454, 2, 2, [244.0, 248.0, 255.0], 0.9);
                }
            }
            i_5_10423 = i_5_10423 + 1;
        }
        a_6_10418 = self.g_pr_6395.r().d[4].get();;
        i_6_10424 = 0;;
        'l8: while ((i_6_10424 as f64) < (62.0 * a_6_10418)) {
            q_7_10431 = (self.f_hsh_938_1(((i_6_10424 as f64) * 3.9)) + (self.g_t_6392.get() * (0.1 + (0.07 * self.f_hsh_938_0((i_6_10424 * 2))))));;
            n_7_10439 = i64f(m::floor(q_7_10431));;
            q_7_10431 = (q_7_10431 - (n_7_10439 as f64));;
            x_7_10446 = self.f_wrap_950_2((((self.f_hsh_938_1((((i_6_10424 as f64) * 9.7) + (n_7_10439 as f64))) * 128.0) + (m::sin(((self.g_t_6392.get() * 0.7) + (i_6_10424 as f64))) * 3.0)) - (self.g_S_6391.r().d[2].get() * (0.2 + (0.3 * self.f_hsh_938_0(i_6_10424))))), 128);;
            y_5_10455 = i64f(m::round((q_7_10431 * 63.0)));;
            if self.f_clear_1032_1(x_7_10446, y_5_10455) {
                self.f_rect_940_1(i64f(m::round(x_7_10446)), y_5_10455, (if ((i_6_10424 % 3) != 0) { 1 } else { 2 }), (if ((i_6_10424 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_6_10424 = i_6_10424 + 1;
        }
        a_7_10419 = self.g_pr_6395.r().d[5].get();;
        i_7_10425 = 0;;
        'l9: while ((i_7_10425 as f64) < (50.0 * a_7_10419)) {
            q_8_10432 = ((self.g_t_6392.get() * 0.72) + self.f_hsh_938_1(((i_7_10425 as f64) * 4.7)));;
            n_8_10440 = i64f(m::floor(q_8_10432));;
            q_9_10433 = ((q_8_10432 - (n_8_10440 as f64)) / 0.72);;
            x_8_10447 = (self.f_hsh_938_1((((i_7_10425 as f64) * 7.3) + ((n_8_10440 as f64) * 2.1))) * ((128 + 20) as f64));;
            v_7287 = (self.f_hsh_938_0((i_7_10425 + (n_8_10440 * 5))) - 0.7);;
            sf_7286 = (if ((x_8_10447 < ((107 - 18) as f64)) && ((i_7_10425 % 3) != 0)) { (34 - 2) } else { (if ((i_7_10425 % 3) == 1) { (50 - 1) } else { (54 + i64f(m::floor((self.f_hsh_938_0(((i_7_10425 * 3) + n_8_10440)) * 8.0)))) }) });;
            if (q_9_10433 < 0.4) {
                y_6_10456 = ((sf_7286 as f64) - ((0.4 - q_9_10433) * 130.0));;
            } else {
                if (q_9_10433 < 0.85) {
                    j_4_10450 = ((q_9_10433 - 0.4) / 0.45);;
                    y_6_10456 = ((sf_7286 as f64) - (m::sin((j_4_10450 * 3.141592653589793)) * 9.0));;
                    x_8_10447 = (x_8_10447 + ((v_7287 * 18.0) * j_4_10450));;
                } else {
                    j_5_10451 = ((q_9_10433 - 0.85) / 0.54);;
                    y_6_10456 = ((sf_7286 as f64) - (m::max(0.0, m::sin(((j_5_10451 * 2.0) * 3.141592653589793))) * 3.0));;
                    x_8_10447 = (x_8_10447 + (v_7287 * (18.0 + (9.0 * j_5_10451))));;
                }
            }
            if self.f_clear_1032_0(x_8_10447, y_6_10456) {
                self.f_rect_940_1(i64f(m::round(x_8_10447)), i64f(m::round(y_6_10456)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            }
            i_7_10425 = i_7_10425 + 1;
        }
    }

    fn f_rect_940_10(&self, x_6551: f64, y_6552: f64, w_6553: i64, h_6554: f64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut x0_6557: i64 = 0;
        let mut y0_6558: i64 = 0;
        let mut x1_6559: i64 = 0;
        let mut y1_6560: i64 = 0;
        let mut i_6561: i64 = 0;
        let mut j_6562: i64 = 0;
        let mut p_6563: i64 = 0;
        let mut r_6564: f64 = f64::NAN;
        let mut g_6565: f64 = f64::NAN;
        let mut b_6566: f64 = f64::NAN;
        let mut j_2_10002: i64 = 0;
        let mut i_3_10005: i64 = 0;
        let mut p_3_10007: i64 = 0;
        x0_6557 = i64f(m::floor(x_6551));
        y0_6558 = i64f(m::floor(y_6552));
        x1_6559 = (x0_6557 + w_6553);
        y1_6560 = (y0_6558 + i64f(m::ceil(h_6554)));
        r_6564 = c_6555[0];
        g_6565 = c_6555[1];
        b_6566 = c_6555[2];
        if (x0_6557 < 0) {
            x0_6557 = 0;;
        }
        if (y0_6558 < 0) {
            y0_6558 = 0;;
        }
        if (x1_6559 > 128) {
            x1_6559 = 128;;
        }
        if (y1_6560 > 64) {
            y1_6560 = 64;;
        }
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            j_6562 = y0_6558;;
            'l1: while (j_6562 < y1_6560) {
                i_6561 = x0_6557;; p_6563 = (((j_6562 * 128) + x0_6557) * 3);;
                'l2: while (i_6561 < x1_6559) {
                    l_g_fb_5.set(p_6563, r_6564);;
                    l_g_fb_5.set((p_6563 + 1), g_6565);;
                    l_g_fb_5.set((p_6563 + 2), b_6566);;
                    i_6561 = i_6561 + 1; p_6563 = (p_6563 + 3);;
                }
                j_6562 = j_6562 + 1;
            }
        } else {
            if (a_6556 > 0.0) {
                j_2_10002 = y0_6558;;
                'l3: while (j_2_10002 < y1_6560) {
                    i_3_10005 = x0_6557;; p_3_10007 = (((j_2_10002 * 128) + x0_6557) * 3);;
                    'l4: while (i_3_10005 < x1_6559) {
                        { let t0 = p_3_10007; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6564 - (l_g_fb_5.geti(p_3_10007) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10007 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6565 - (l_g_fb_5.geti((p_3_10007 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10007 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6566 - (l_g_fb_5.geti((p_3_10007 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
                        i_3_10005 = i_3_10005 + 1; p_3_10007 = (p_3_10007 + 3);;
                    }
                    j_2_10002 = j_2_10002 + 1;
                }
            }
        }
    }

    fn f_vl_943_4(&self, x_6577: f64, y_6578: f64, h_6579: f64, c_6580: [f64; 3], a_6581: f64) {
        self.f_rect_940_10(x_6577, y_6578, 1, h_6579, c_6580, a_6581);
    }

    fn f_cloudShade_1037(&self, a_7319: f64) {
        let mut q_7320: i64 = 0;
        let mut i_7321: i64 = 0;
        let mut d_7322: f64 = f64::NAN;
        let mut y_7323: i64 = 0;
        let mut o_7324: [f64; 3] = <[f64; 3]>::u();
        q_7320 = i64f(m::round((140.0 - self.g_S_6391.r().d[17].get())));
        o_7324 = [0.0, 5.0, 12.0];
        i_7321 = 0;;
        'l1: while (i_7321 < 74) {
            d_7322 = ((a_7319 * self.f_sm_948(((i_7321.min((73 - i_7321)) as f64) / 11.0))) * 0.36);;
            y_7323 = 0;;
            'l2: while (y_7323 < 3) {
                self.f_vl_943_4((((q_7320 + i_7321) as f64) - vg(&o_7324, y_7323)), vg(&([10.0, 34.0, 50.0]), y_7323), vg(&([24.0, 16.0, 14.0]), y_7323), [36.0, 64.0, 124.0], d_7322);
                y_7323 = y_7323 + 1;
            }
            i_7321 = i_7321 + 1;
        }
    }

    fn f_paint_1055(&self) {
        let mut P0_7374: Ta<f64> = <Ta<f64>>::u();
        let mut P1_7375: Ta<f64> = <Ta<f64>>::u();
        let mut P2_7376: Ta<f64> = <Ta<f64>>::u();
        let mut P3_7377: Ta<f64> = <Ta<f64>>::u();
        let mut f_7378: f64 = f64::NAN;
        let mut o_7379: i64 = 0;
        let mut q_7380: f64 = f64::NAN;
        let mut X_7381: f64 = f64::NAN;
        P0_7374 = self.f_tones_991(0, 0.85);
        P1_7375 = self.f_tones_991(1, 0.42);
        P2_7376 = self.f_tones_991(2, 0.12);
        P3_7377 = self.f_tones_991(3, 0.0);
        f_7378 = self.g_w1_6394.r().d[2].get();
        o_7379 = i64f(m::round(self.g_VS_6419.get()));
        self.f_sky_999();
        self.f_rainbow_1003();
        self.f_airship_1004();
        self.f_blit_992_0(&self.g_L0_6428.get(), i64f(m::round((self.g_VS_6419.get() * 0.12))), &P0_7374);
        self.f_sea_1005();
        self.f_bank_1019(20, 36, 0.15, 3, (f_7378 * 0.9));
        self.f_mills_1016();
        self.f_blit_992_1(&self.g_L1_6429.get(), i64f(m::round((self.g_VS_6419.get() * 0.2))), &P1_7375);
        self.f_vines_1013(1);
        if ((self.g_fl_6417.get() > 0.1) && (self.g_w1_6394.r().d[0].get() > 0.5)) {
            self.f_bolt_1002();
        }
        self.f_boats_1008();
        self.f_bank_1019(23, 42, 0.3, 7, (f_7378 * 0.9));
        self.f_fountains_1009();
        self.f_blit_992_1(&self.g_L2_6430.get(), i64f(m::round((self.g_VS_6419.get() * 0.5))), &P2_7376);
        self.f_vines_1013(2);
        self.f_falls_1012();
        self.f_other_1017();
        self.f_trees_1015();
        if (self.g_w1_6394.r().d[0].get() > 0.05) {
            self.f_breakers_1035();
        }
        if (self.g_S_6391.r().d[27].get() > 0.03) {
            self.f_sprinkle_1018(self.g_S_6391.r().d[27].get());
        }
        self.f_bank_1019(25, 50, 0.6, 11, f_7378);
        X_7381 = (self.g_STA_6463.o_.get() - self.f_wrap_950_3(o_7379, 3000));;
        if (X_7381 < -400.0) {
            X_7381 = (X_7381 + 3000.0);;
        }
        if ((X_7381 < 128.0) && (X_7381 > (-self.g_STA_6463.w_.get()))) {
            self.f_once_993(&self.g_LS_6433.get(), X_7381, &P3_7377);
        }
        q_7380 = (self.g_HALL_6464.o_.get() - self.f_wrap_950_3(o_7379, 3000));;
        if (q_7380 < -400.0) {
            q_7380 = (q_7380 + 3000.0);;
        }
        if ((q_7380 < 128.0) && (q_7380 > (-self.g_HALL_6464.w_.get()))) {
            self.f_hallback_1056(q_7380);
        }
        self.f_blit_992_2(&self.g_L3_6431.get(), self.f_wrap_950_3(o_7379, 3000), &P3_7377);
        self.f_canal_1010(&P2_7376);
        self.f_wetlawn_1011();
        if (self.g_w1_6394.r().d[0].get() > 0.05) {
            self.f_surge_1036();
        }
        if (((self.g_wet_6415.get() > 0.05) || (self.g_slu_6413.get() > 0.1)) || (self.g_cv_6412.get() > 0.1)) {
            self.f_drips_1021();
        }
        self.f_beam_1020();
        self.f_train_1022();
        self.f_plume_1029();
        self.f_signal_1023();
        if (self.g_slu_6413.get() > 0.1) {
            self.f_slush_1034();
        }
        if ((q_7380 < 128.0) && (q_7380 > (-self.g_HALL_6464.w_.get()))) {
            self.f_once_993(&self.g_LH_6434.get(), q_7380, &P3_7377);
        }
        self.f_blit_992_3(&self.g_L4_6432.get(), i64f(m::round((self.g_VS_6419.get() * 1.6))), &P3_7377);
        self.f_bank_1019(47, 66, 1.0, 15, (f_7378 * 0.75));
        self.f_pillars_1030();
        if ((self.g_w1_6394.r().d[5].get() + (self.g_w1_6394.r().d[0].get() * 0.5)) > 0.05) {
            self.f_leaves_1031((self.g_w1_6394.r().d[5].get() + (self.g_w1_6394.r().d[0].get() * 0.5)));
        }
        self.f_falling_1033();
        if ((self.g_w1_6394.r().d[4].get() * self.g_D_6388.get()) > 0.05) {
            self.f_cloudShade_1037((self.g_w1_6394.r().d[4].get() * self.g_D_6388.get()));
        }
    }

    fn f_anon_1039(&self, c_7329: &R<S6>, o_7330: &R<S0>) {
        let mut pg_7331: Sym = Sym(0);
        let mut first_7332: bool = false;
        let mut hr_7333: f64 = f64::NAN;
        pg_7331 = { let t0 = o_7330.page_.get(); if t0.some() { t0 } else { (if (o_7330.wx_.get() == Sym(130)) { (if (o_7330.wind_.get() > 20.0) { Sym(131) } else { Sym(130) }) } else { o_7330.wx_.get() }) } };
        if !self.g_SC_6385.dg(pg_7331).some() {
            pg_7331 = Sym(130);;
        }
        self.g_t_6392.set(c_7329.t_.get());;
        self.g_dt_6393.set(m::min(0.1, { let t1 = c_7329.dt_.get(); if tr(t1) { t1 } else { 0.0 } }));;
        first_7332 = !(c_7329.st_.r().jmono4_.get()).some();
        hr_7333 = { let t2 = self.g_HOUR_6384.dg(o_7330.tod_.get()); if tr(t2) { t2 } else { 0.0 } };
        if !self.g_L0_6428.get().some() {
            self.f_build_972();
        }
        if first_7332 {
            { let t3 = c_7329.st_.get(); let t4 = self.f_fresh_1040(pg_7331, hr_7333); t3.jmono4_.set(t4); };
        }
        self.g_S_6391.set(c_7329.st_.r().jmono4_.get());;
        self.f_weather_1042(pg_7331, hr_7333, first_7332);
        self.f_light_1043();
        self.f_drive_1053(pg_7331, hr_7333, first_7332);
        self.f_traffic_1054(pg_7331, hr_7333, first_7332);
        self.f_paint_1055();
    }

    fn f___frame_1058(&self, op_7395: f64, t_7396: f64, dt_7397: f64, tod_7398: Sym, wx_7399: Sym, wind_7400: f64, page_7401: Sym, haze_7402: f64, lights_7403: bool, k_7404: f64, tt_7405: f64, p_7406: f64) {
        let mut o_7407: R<S0> = <R<S0>>::u();
        if (op_7395 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), jmono4_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7407 = R::new(S0 { tod_: Cell::new(tod_7398), wx_: Cell::new(wx_7399), wind_: Cell::new(wind_7400), haze_: Cell::new(haze_7402), lights_: Cell::new(lights_7403), future_: Cell::new(wx_7399), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7401) });
        self.g___c_308.t_.set(t_7396);;
        self.g___c_308.dt_.set(dt_7397);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1039(&self.g___c_308, &o_7407);
        self.f_noClip_19();
    }

    fn f_anon_1044(&self, e_7354: &R<S20>) -> f64 {
        return e_7354.w_.get();
    }

    fn f_anon_1045(&self, e_7355: &R<S20>) -> f64 {
        return e_7355.z_.get();
    }

    fn f_anon_1046(&self, e_7356: &R<S20>) -> f64 {
        return e_7356.u_.get();
    }

    fn f_anon_1047(&self, e_7357: &R<S20>) -> f64 {
        return e_7357.m_.get();
    }

    fn call0(&self, f_: u16, a0_: &R<S20>) -> f64 {
        match f_ {
            1044 => self.f_anon_1044(a0_),
            1045 => self.f_anon_1045(a0_),
            1046 => self.f_anon_1046(a0_),
            1047 => self.f_anon_1047(a0_),
            _ => undef_fn(f_),
        }
    }
}
