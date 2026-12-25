// Converted from the JS world "dogsled" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("dogsled.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 900.0, 4.0).night().ok(|q| (q.night && q.clear)),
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
    d_: JC<R<S9>>,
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
    jds3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jds3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// hr tw V V2 T v cl rb rw rt fq fa fn cs ang fan hit mo ml mh mt bl rot st wh wt thaw et rel hs hl ht av ai ds rs ha wet slu fld deep cap rein sun
    d: [Cell<f64>; 44],
    x: Extra<f64>,
    w_: JC<R<S18>>,
    pr_: JC<R<S19>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    eh_: JC<Ta<f64>>,
    sg_: JC<Arr<f64>>,
    hk_: Cell<Sym>,
    sfr_: JC<R<S17>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), eh_: Ld::ld(r), sg_: Ld::ld(r), hk_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 44] = [Sym(207), Sym(208), Sym(88), Sym(209), Sym(86), Sym(120), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(152), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(151), Sym(153), Sym(150), Sym(143), Sym(144), Sym(146), Sym(148), Sym(149), Sym(237), Sym(238)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 207 => Some(0), 208 => Some(1), 88 => Some(2), 209 => Some(3), 86 => Some(4), 120 => Some(5), 210 => Some(6), 211 => Some(7), 212 => Some(8), 213 => Some(9), 214 => Some(10), 215 => Some(11), 216 => Some(12), 217 => Some(13), 218 => Some(14), 219 => Some(15), 220 => Some(16), 221 => Some(17), 222 => Some(18), 223 => Some(19), 224 => Some(20), 225 => Some(21), 226 => Some(22), 227 => Some(23), 228 => Some(24), 229 => Some(25), 152 => Some(26), 230 => Some(27), 231 => Some(28), 232 => Some(29), 233 => Some(30), 234 => Some(31), 235 => Some(32), 236 => Some(33), 151 => Some(34), 153 => Some(35), 150 => Some(36), 143 => Some(37), 144 => Some(38), 146 => Some(39), 148 => Some(40), 149 => Some(41), 237 => Some(42), 238 => Some(43), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S37>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S9 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S10 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S11 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> f64 { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S21>>; 12],
    x: Extra<R<S21>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S21> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S21>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
    c_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S15 {
    ord: Ord_,
    /// partly partly2 windy windy2 storm hail
    d: [JC<R<S16>>; 6],
    x: Extra<R<S16>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 6] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(134), Sym(141)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 134 => Some(4), 141 => Some(5), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> R<S16> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S16>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S16 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    base_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    z_: Cell<f64>,
    b_: JC<Arr<[f64; 4]>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { w_: Ld::ld(r), h_: Ld::ld(r), base_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), z_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S17 {
    m_: JC<R<S28>>,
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S18 {
    /// clear lightning cloudy partly windy hail sleet rain downpour snow storm fog
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(136), Sym(154), Sym(162), Sym(138), Sym(137), Sym(141), Sym(145), Sym(133), Sym(147), Sym(135), Sym(134), Sym(161)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 154 => Some(1), 162 => Some(2), 138 => Some(3), 137 => Some(4), 141 => Some(5), 145 => Some(6), 133 => Some(7), 147 => Some(8), 135 => Some(9), 134 => Some(10), 161 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// rain downpour sleet snow storm hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 6] = [Sym(133), Sym(147), Sym(145), Sym(135), Sym(134), Sym(141)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 147 => Some(1), 145 => Some(2), 135 => Some(3), 134 => Some(4), 141 => Some(5), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    s_: JC<Arr<Arr<Arr<f64>>>>,
    a_: JC<Arr<Arr<f64>>>,
    r_: JC<Arr<Arr<f64>>>,
    l_: Cell<[f64; 3]>,
    v_: Cell<[f64; 3]>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { s_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S22 {
    ord: Ord_,
    /// partly partly2 windy windy2 thunder storm hail
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 7] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(142), Sym(134), Sym(141)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 142 => Some(4), 134 => Some(5), 141 => Some(6), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S23 {
    /// rain downpour sleet hail
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 4] = [Sym(133), Sym(147), Sym(145), Sym(141)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 147 => Some(1), 145 => Some(2), 141 => Some(3), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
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
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S28 {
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
    en_: JC<Arr<R<S29>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S29 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S30 {
    /// clear partly windy
    d: [Cell<[f64; 3]>; 3],
    x: Extra<[f64; 3]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 3] = [Sym(136), Sym(138), Sym(137)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// snow storm
    d: [Cell<f64>; 2],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 2] = [Sym(135), Sym(134)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 135 => Some(0), 134 => Some(1), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(162), Sym(161), Sym(133), Sym(147), Sym(141), Sym(145), Sym(135), Sym(154), Sym(134)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 162 => Some(3), 161 => Some(4), 133 => Some(5), 147 => Some(6), 141 => Some(7), 145 => Some(8), 135 => Some(9), 154 => Some(10), 134 => Some(11), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> f64 { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// partly partly2 windy windy2 thunder storm hail
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 7] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(142), Sym(134), Sym(141)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 142 => Some(4), 134 => Some(5), 141 => Some(6), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> f64 { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// cloudy rain downpour sleet snow
    d: [JC<Arr<[f64; 2]>>; 5],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 5] = [Sym(162), Sym(133), Sym(147), Sym(145), Sym(135)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 162 => Some(0), 133 => Some(1), 147 => Some(2), 145 => Some(3), 135 => Some(4), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    o_: Cell<f64>,
    r_: JC<Arr<Sym>>,
    g_: Cell<f64>,
    c_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { o_: Ld::ld(r), r_: Ld::ld(r), g_: Ld::ld(r), c_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S36 {
    /// a c w n d
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 5] = [Sym(99), Sym(101), Sym(121), Sym(112), Sym(102)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 101 => Some(1), 121 => Some(2), 112 => Some(3), 102 => Some(4), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S10>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S8>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S9>>,
    g_DATA_3697: Arr<R<S4>>,
    g_MAPS_3702: Arr<R<S3>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_OX_6359: Cell<i64>,
    g_HOUR_6389: R<S11>,
    g_SC_6392: R<S12>,
    g_PN_6393: Arr<Sym>,
    g_OPEN_6394: R<S20>,
    g_HALTS_6395: Arr<f64>,
    g_SIGO_6396: [f64; 2],
    g_SIGV_6397: Arr<f64>,
    g_D_6398: Cell<f64>,
    g_U_6399: Cell<f64>,
    g_N_6400: Cell<f64>,
    g_S_6401: JC<R<S7>>,
    g_t_6402: Cell<f64>,
    g_dt_6403: Cell<f64>,
    g_w1_6404: JC<R<S18>>,
    g_pr_6405: JC<R<S19>>,
    g_SK_6406: JC<Arr<Arr<f64>>>,
    g_AMB_6407: JC<Arr<f64>>,
    g_DAMB_6408: JC<Arr<f64>>,
    g_LMP_6409: Cell<f64>,
    g_HZ_6410: Cell<f64>,
    g_HZC_6411: JC<Arr<f64>>,
    g_SUN_6412: Cell<f64>,
    g_MOON_6413: Cell<f64>,
    g_WD_6414: Cell<f64>,
    g_LC_6415: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6416: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6417: JC<Arr<f64>>,
    g_RIA_6418: Cell<f64>,
    g_V_6419: Cell<f64>,
    g_fl_6420: Cell<f64>,
    g_wet_6421: Cell<f64>,
    g_slu_6422: Cell<f64>,
    g_fld_6423: Cell<f64>,
    g_deep_6424: Cell<f64>,
    g_cap_6425: Cell<f64>,
    g_NT_6426: JC<Ta<f32>>,
    g_RBO_6427: Cell<f64>,
    g_CS_6434: R<S15>,
    g_CX_6435: R<S22>,
    g_CYY_6436: R<S33>,
    g_TREES_6438: JC<Arr<R<S13>>>,
    g_FELL_6439: JC<Ta<u8>>,
    g_BELT_6440: JC<Ta<u8>>,
    g_GRD_6441: JC<Ta<u8>>,
    g_PUD_6442: JC<Ta<u8>>,
    g_BAR_6443: JC<Ta<u8>>,
    g_EXT_6444: JC<Ta<u8>>,
    g_CLD_6445: JC<NMap<R<S14>>>,
    g_PEAK_6457: Arr<[f64; 2]>,
    g_EDG_6462: R<S34>,
    g_WW_6467: Ta<f64>,
    g_WCL_6468: JC<Arr<f64>>,
    g_PF_6469: Ta<u8>,
    g_GM_6470: Ta<u8>,
    g_BT_6478: Arr<[f64; 2]>,
    g_FT_6479: Arr<[f64; 3]>,
    g_RD_6487: Arr<R<S35>>,
    g_TS_6489: JC<Arr<Arr<f64>>>,
    g_MP_6494: Arr<[f64; 2]>,
    g_FT3_6495: JC<Arr<Arr<f64>>>,
    g_ROOF_6501: Arr<[f64; 4]>,
    g_POOL_6510: Arr<[f64; 2]>,
    g_DS_6523: R<S25>,
    g_LONG_6524: R<S30>,
    g_FN_6525: R<S32>,
    g_RSN_6526: R<S26>,
    g_MHT_6527: R<S31>,
    g_CPN_6528: R<S24>,
}
impl Core for W {
    const ID: &'static str = "dogsled";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_OX_6359: Ld::ld(r), g_HOUR_6389: Ld::ld(r), g_SC_6392: Ld::ld(r), g_PN_6393: Ld::ld(r), g_OPEN_6394: Ld::ld(r), g_HALTS_6395: Ld::ld(r), g_SIGO_6396: Ld::ld(r), g_SIGV_6397: Ld::ld(r), g_D_6398: Ld::ld(r), g_U_6399: Ld::ld(r), g_N_6400: Ld::ld(r), g_S_6401: Ld::ld(r), g_t_6402: Ld::ld(r), g_dt_6403: Ld::ld(r), g_w1_6404: Ld::ld(r), g_pr_6405: Ld::ld(r), g_SK_6406: Ld::ld(r), g_AMB_6407: Ld::ld(r), g_DAMB_6408: Ld::ld(r), g_LMP_6409: Ld::ld(r), g_HZ_6410: Ld::ld(r), g_HZC_6411: Ld::ld(r), g_SUN_6412: Ld::ld(r), g_MOON_6413: Ld::ld(r), g_WD_6414: Ld::ld(r), g_LC_6415: Ld::ld(r), g_RC_6416: Ld::ld(r), g_RIM_6417: Ld::ld(r), g_RIA_6418: Ld::ld(r), g_V_6419: Ld::ld(r), g_fl_6420: Ld::ld(r), g_wet_6421: Ld::ld(r), g_slu_6422: Ld::ld(r), g_fld_6423: Ld::ld(r), g_deep_6424: Ld::ld(r), g_cap_6425: Ld::ld(r), g_NT_6426: Ld::ld(r), g_RBO_6427: Ld::ld(r), g_CS_6434: Ld::ld(r), g_CX_6435: Ld::ld(r), g_CYY_6436: Ld::ld(r), g_TREES_6438: Ld::ld(r), g_FELL_6439: Ld::ld(r), g_BELT_6440: Ld::ld(r), g_GRD_6441: Ld::ld(r), g_PUD_6442: Ld::ld(r), g_BAR_6443: Ld::ld(r), g_EXT_6444: Ld::ld(r), g_CLD_6445: Ld::ld(r), g_PEAK_6457: Ld::ld(r), g_EDG_6462: Ld::ld(r), g_WW_6467: Ld::ld(r), g_WCL_6468: Ld::ld(r), g_PF_6469: Ld::ld(r), g_GM_6470: Ld::ld(r), g_BT_6478: Ld::ld(r), g_FT_6479: Ld::ld(r), g_RD_6487: Ld::ld(r), g_TS_6489: Ld::ld(r), g_MP_6494: Ld::ld(r), g_FT3_6495: Ld::ld(r), g_ROOF_6501: Ld::ld(r), g_POOL_6510: Ld::ld(r), g_DS_6523: Ld::ld(r), g_LONG_6524: Ld::ld(r), g_FN_6525: Ld::ld(r), g_RSN_6526: Ld::ld(r), g_MHT_6527: Ld::ld(r), g_CPN_6528: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1046(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8623: i64 = 0;
        let mut k_3_8624: i64 = 0;
        let mut k_4_8625: i64 = 0;
        let mut i_2_8626: i64 = 0;
        let mut i_3_8627: i64 = 0;
        let mut i_4_8628: i64 = 0;
        let mut p_2_8633: i64 = 0;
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
        i_2_8626 = 0;;
        'l2: while (i_2_8626 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8626 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8626 = i_2_8626 + 1;
        }
        i_3_8627 = 0;;
        'l3: while (i_3_8627 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8627 = i_3_8627 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8628 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8628 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8628 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8628; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8628, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8628, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8623 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8628; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8623) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8624 = (H_3761.geti(i_4_8628) - p_3765);;
                    k_4_8625 = (if (k_3_8624 < (-1)) { 0 } else { (if (k_3_8624 < 0) { 1 } else { (if (k_3_8624 == 0) { 2 } else { (if (k_3_8624 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8633 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8628; let t6 = self.f_sym_594((4096 + (((p_2_8633 * 5) + k_4_8625) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S8>) -> R<S2> {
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

    fn f_hsh_938_0(&self, n_6541: f64) -> f64 {
        let mut n_2_9969: f64 = f64::NAN;
        n_2_9969 = (m::sin(((n_6541 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9969 - (i64f(m::floor(n_2_9969)) as f64));
    }

    fn f_q_965(&self, u_6719: i64, v_6720: i64, m_6713: f64, sd_6710: i64) -> f64 {
        return self.f_hsh_938_0((((((u_6719 as f64) % m_6713) * 7.31) + (((v_6720 as f64) % m_6713) * 113.7)) + (sd_6710 as f64)));
    }

    fn f_lerp_937_0(&self, a_6538: f64, b_6539: f64, t_6540: f64) -> f64 {
        return (a_6538 + ((b_6539 - a_6538) * t_6540));
    }

    fn f_oc_964(&self, c_6709: i64, sd_6710: i64, x_6711: i64, y_6712: i64) -> f64 {
        let mut m_6713: f64 = f64::NAN;
        let mut xi_6714: i64 = 0;
        let mut yi_6715: i64 = 0;
        let mut f_6716: f64 = f64::NAN;
        let mut g_6717: f64 = f64::NAN;
        let mut f_2_10038: f64 = f64::NAN;
        let mut g_2_10039: f64 = f64::NAN;
        m_6713 = (128.0 / (c_6709 as f64));
        xi_6714 = i64f(m::floor(((x_6711 as f64) / (c_6709 as f64))));
        yi_6715 = i64f(m::floor(((y_6712 as f64) / (c_6709 as f64))));
        f_6716 = (((x_6711 as f64) / (c_6709 as f64)) - (xi_6714 as f64));
        g_6717 = (((y_6712 as f64) / (c_6709 as f64)) - (yi_6715 as f64));
        f_2_10038 = ((f_6716 * f_6716) * (3.0 - (2.0 * f_6716)));;
        g_2_10039 = ((g_6717 * g_6717) * (3.0 - (2.0 * g_6717)));;
        return self.f_lerp_937_0(self.f_lerp_937_0(self.f_q_965(xi_6714, yi_6715, m_6713, sd_6710), self.f_q_965((xi_6714 + 1), yi_6715, m_6713, sd_6710), f_2_10038), self.f_lerp_937_0(self.f_q_965(xi_6714, (yi_6715 + 1), m_6713, sd_6710), self.f_q_965((xi_6714 + 1), (yi_6715 + 1), m_6713, sd_6710), f_2_10038), g_2_10039);
    }

    fn f_clamp_936_0(&self, v_6535: f64, a_6536: i64, b_6537: i64) -> f64 {
        return (if (v_6535 < (a_6536 as f64)) { (a_6536 as f64) } else { (if (v_6535 > (b_6537 as f64)) { (b_6537 as f64) } else { v_6535 }) });
    }

    fn f_growNoise_963(&self) {
        let mut x_6701: i64 = 0;
        let mut y_6702: i64 = 0;
        let mut i_6703: i64 = 0;
        let mut a_6704: f64 = f64::NAN;
        let mut lo_6706: f64 = f64::NAN;
        let mut hi_6707: f64 = f64::NAN;
        lo_6706 = 9.0;
        hi_6707 = -9.0;
        self.g_NT_6426.set(Ta::<f32>::new(16384.0));;
        y_6702 = 0;;
        'l1: while (y_6702 < 128) {
            x_6701 = 0;;
            'l2: while (x_6701 < 128) {
                a_6704 = ((0.62 * self.f_oc_964(8, 1, x_6701, y_6702)) + (0.38 * self.f_oc_964(4, 5, x_6701, y_6702)));;
                self.g_NT_6426.r().set(((y_6702 * 128) + x_6701), a_6704);;
                if (a_6704 < lo_6706) {
                    lo_6706 = a_6704;;
                }
                if (a_6704 > hi_6707) {
                    hi_6707 = a_6704;;
                }
                x_6701 = x_6701 + 1;
            }
            y_6702 = y_6702 + 1;
        }
        i_6703 = 0;;
        'l3: while (i_6703 < 16384) {
            { let t0 = self.g_NT_6426.get(); let t1 = i_6703; let t2 = self.f_clamp_936_0(((((self.g_NT_6426.r().get(i_6703) - lo_6706) / (hi_6707 - lo_6706)) * 1.3) - 0.15), 0, 1); t0.set(t1, t2); };
            i_6703 = i_6703 + 1;
        }
    }

    fn f_growTree_962(&self, h_6688: f64, sd_6689: f64) -> R<S13> {
        let mut w_6690: i64 = 0;
        let mut c_6691: i64 = 0;
        let mut m_6692: Ta<u8> = <Ta<u8>>::u();
        let mut j_6693: i64 = 0;
        let mut i_6694: i64 = 0;
        let mut l_6695: i64 = 0;
        let mut r_6696: i64 = 0;
        let mut p_6697: f64 = f64::NAN;
        let mut tier_6698: i64 = 0;
        let mut u_6699: f64 = f64::NAN;
        let mut q0_6700: f64 = f64::NAN;
        let mut p_2_10030: i64 = 0;
        w_6690 = (i32i(i64f(m::round((h_6688 * 0.42)))) | i32i(1));
        c_6691 = (i32i(w_6690) >> (1 & 31));
        m_6692 = Ta::<u8>::new(((w_6690 as f64) * h_6688));
        j_6693 = 0;;
        'l1: while ((j_6693 as f64) < (h_6688 - 2.0)) {
            tier_6698 = (3 + (i32f((((j_6693 as f64) / h_6688) * 3.0)) | i32i(0)));;
            u_6699 = (((j_6693 as f64) % (tier_6698 as f64)) / (tier_6698 as f64));;
            p_6697 = (0.6 + ((((c_6691 as f64) - 0.6) * m::pow(((j_6693 as f64) / (h_6688 - 3.0)), 0.85)) * (0.58 + (0.42 * u_6699))));;
            l_6695 = i64f(m::round((p_6697 * (0.82 + (0.36 * self.f_hsh_938_0((((j_6693 as f64) * 1.7) + sd_6689)))))));;
            r_6696 = i64f(m::round((p_6697 * (0.82 + (0.36 * self.f_hsh_938_0(((((j_6693 as f64) * 2.3) + sd_6689) + 9.0)))))));;
            if (j_6693 < 3) {
                l_6695 = { let a_ = (if (j_6693 > 1) { 1 } else { 0 }); r_6696 = a_; a_ };;
            }
            i_6694 = (-c_6691.min(l_6695));;
            'l2: while (i_6694 <= c_6691.min(r_6696)) {
                p_2_10030 = (if ((i_6694 as f64) < (((-l_6695) as f64) * 0.35)) { 3 } else { (if ((i_6694 as f64) > ((r_6696 as f64) * 0.35)) { 1 } else { 2 }) });;
                if ((u_6699 > 0.7) && (self.f_hsh_938_0(((((i_6694 as f64) * 3.1) + ((j_6693 as f64) * 1.3)) + sd_6689)) > 0.5)) {
                    p_2_10030 = 1;;
                }
                if ((u_6699 < 0.3) && (j_6693 > 1)) {
                    q0_6700 = self.f_hsh_938_0(((((i_6694 as f64) * 0.9) + ((j_6693 as f64) * 5.1)) + sd_6689));;
                    if (((i_6694.abs() as f64) > (((l_6695 + r_6696) as f64) * 0.12)) || (q0_6700 > 0.5)) {
                        p_2_10030 = (4 + (i32f((q0_6700 * 3.99)) | i32i(0)));;
                    }
                }
                m_6692.seti((((j_6693 * w_6690) + c_6691) + i_6694), p_2_10030);;
                i_6694 = i_6694 + 1;
            }
            j_6693 = j_6693 + 1;
        }
        { let t2 = (((h_6688 - 2.0) * (w_6690 as f64)) + (c_6691 as f64)); let t3 = { let t0 = (((h_6688 - 1.0) * (w_6690 as f64)) + (c_6691 as f64)); let t1 = 9; m_6692.setif(t0, t1); t1 }; m_6692.setif(t2, t3); };
        return R::new(S13 { w_: Cell::new((w_6690 as f64)), h_: Cell::new(h_6688), m_: JC::new(m_6692.clone()), c_: Cell::new((c_6691 as f64)) });
    }

    fn f_wrap_951_0(&self, v_6617: i64, n_6618: i64) -> f64 {
        return ((((v_6617 as f64) % (n_6618 as f64)) + (n_6618 as f64)) % (n_6618 as f64));
    }

    fn f_np_952_0(&self, o_6619: i64, l_6620: i64, s_6621: i64, per_6622: i64) -> f64 {
        let mut n_6623: i64 = 0;
        let mut u_6624: f64 = f64::NAN;
        let mut i_6625: i64 = 0;
        let mut f_6626: f64 = f64::NAN;
        let mut f_2_9995: f64 = f64::NAN;
        n_6623 = i64f(m::round(((per_6622 as f64) / (l_6620 as f64))));
        u_6624 = (self.f_wrap_951_0(o_6619, per_6622) / (l_6620 as f64));
        i_6625 = i64f(m::floor(u_6624));
        f_6626 = (u_6624 - (i_6625 as f64));
        f_2_9995 = ((f_6626 * f_6626) * (3.0 - (2.0 * f_6626)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((((i_6625 as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), self.f_hsh_938_0(((((i_6625 + 1) as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), f_2_9995);
    }

    fn f_hsh_938_1(&self, n_6541: i64) -> f64 {
        let mut n_2_9969: f64 = f64::NAN;
        n_2_9969 = (m::sin((((n_6541 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9969 - (i64f(m::floor(n_2_9969)) as f64));
    }

    fn f_n1_949_0(&self, x_6608: f64, s_6609: i64) -> f64 {
        let mut i_6610: i64 = 0;
        let mut f_6611: f64 = f64::NAN;
        let mut f_2_9993: f64 = f64::NAN;
        i_6610 = i64f(m::floor(x_6608));
        f_6611 = (x_6608 - (i_6610 as f64));
        f_2_9993 = ((f_6611 * f_6611) * (3.0 - (2.0 * f_6611)));;
        return self.f_lerp_937_0(self.f_hsh_938_1((i_6610 + (s_6609 * 131))), self.f_hsh_938_1(((i_6610 + 1) + (s_6609 * 131))), f_2_9993);
    }

    fn f_put_967(&self, o_6743: i64, y_6744: f64, m_6745: i64, g_6721: &Ta<u8>) {
        if ((y_6744 >= 16.0) && (y_6744 < 64.0)) {
            { let t0 = (((y_6744 - 16.0) * 1200.0) + self.f_wrap_951_0(o_6743, 1200)); let t1 = m_6745; g_6721.setif(t0, t1); };
        }
    }

    fn f_np_952_1(&self, o_6619: i64, l_6620: f64, s_6621: i64, per_6622: i64) -> f64 {
        let mut n_6623: i64 = 0;
        let mut u_6624: f64 = f64::NAN;
        let mut i_6625: i64 = 0;
        let mut f_6626: f64 = f64::NAN;
        let mut f_2_9995: f64 = f64::NAN;
        n_6623 = i64f(m::round(((per_6622 as f64) / l_6620)));
        u_6624 = (self.f_wrap_951_0(o_6619, per_6622) / l_6620);
        i_6625 = i64f(m::floor(u_6624));
        f_6626 = (u_6624 - (i_6625 as f64));
        f_2_9995 = ((f_6626 * f_6626) * (3.0 - (2.0 * f_6626)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((((i_6625 as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), self.f_hsh_938_0(((((i_6625 + 1) as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), f_2_9995);
    }

    fn f_n1_949_1(&self, x_6608: f64, s_6609: f64) -> f64 {
        let mut i_6610: i64 = 0;
        let mut f_6611: f64 = f64::NAN;
        let mut f_2_9993: f64 = f64::NAN;
        i_6610 = i64f(m::floor(x_6608));
        f_6611 = (x_6608 - (i_6610 as f64));
        f_2_9993 = ((f_6611 * f_6611) * (3.0 - (2.0 * f_6611)));;
        return self.f_lerp_937_0(self.f_hsh_938_0(((i_6610 as f64) + (s_6609 * 131.0))), self.f_hsh_938_0((((i_6610 + 1) as f64) + (s_6609 * 131.0))), f_2_9993);
    }

    fn f_n2_950(&self, x_6612: f64, y_6613: f64, s_6614: f64) -> f64 {
        let mut i_6615: i64 = 0;
        let mut f_6616: f64 = f64::NAN;
        let mut f_2_9994: f64 = f64::NAN;
        i_6615 = i64f(m::floor(y_6613));
        f_6616 = (y_6613 - (i_6615 as f64));
        f_2_9994 = ((f_6616 * f_6616) * (3.0 - (2.0 * f_6616)));;
        return self.f_lerp_937_0(self.f_n1_949_1((x_6612 + ((i_6615 as f64) * 17.3)), (s_6614 + ((i_6615 * 3) as f64))), self.f_n1_949_1((x_6612 + (((i_6615 + 1) as f64) * 17.3)), (s_6614 + (((i_6615 + 1) * 3) as f64))), f_2_9994);
    }

    fn f_clamp_936_1(&self, v_6535: i64, a_6536: i64, b_6537: i64) -> i64 {
        return (if (v_6535 < a_6536) { a_6536 } else { (if (v_6535 > b_6537) { b_6537 } else { v_6535 }) });
    }

    fn f_slab_969(&self, o_6748: f64, by_6749: i64, h_6750: f64, w_6751: i64, ln_6752: f64, g_6721: &Ta<u8>) {
        let mut j_6753: i64 = 0;
        let mut i_6754: i64 = 0;
        let mut u_6755: f64 = f64::NAN;
        let mut a_6756: f64 = f64::NAN;
        let mut z_6757: i64 = 0;
        let mut x_6758: i64 = 0;
        j_6753 = 0;;
        'l1: while ((j_6753 as f64) < h_6750) {
            u_6755 = ((j_6753 as f64) / h_6750);;
            a_6756 = ((o_6748 + (ln_6752 * (1.0 - u_6755))) + ((if ((j_6753 as f64) > (h_6750 * 0.5)) { 1 } else { 0 }) as f64));;
            z_6757 = 1.max(i64f(m::round(((w_6751 as f64) * m::pow(u_6755, 0.75)))));;
            i_6754 = 0;;
            'l2: while (i_6754 < z_6757) {
                x_6758 = i64f(m::round(((a_6756 + (i_6754 as f64)) - ((z_6757 as f64) * 0.4))));;
                self.f_put_967(x_6758, ((((by_6749 as f64) - h_6750) + 1.0) + (j_6753 as f64)), (if ((j_6753 < 1) || ((i_6754 == 0) && ((j_6753 as f64) < (h_6750 * 0.5)))) { 0 } else { (if ((i_6754 as f64) < ((z_6757 as f64) * 0.52)) { 15 } else { 19 }) }), &g_6721);
                i_6754 = i_6754 + 1;
            }
            j_6753 = j_6753 + 1;
        }
    }

    fn f_growGround_966(&self) {
        let mut g_6721: Ta<u8> = <Ta<u8>>::u();
        let mut p_6722: Ta<u8> = <Ta<u8>>::u();
        let mut b_6723: Ta<u8> = <Ta<u8>>::u();
        let mut ex_6724: Ta<u8> = <Ta<u8>>::u();
        let mut o_6725: i64 = 0;
        let mut y_6726: i64 = 0;
        let mut i_6727: i64 = 0;
        let mut m_6728: i64 = 0;
        let mut l_6729: f64 = f64::NAN;
        let mut r_6730: f64 = f64::NAN;
        let mut q_6731: f64 = f64::NAN;
        let mut d_6732: i64 = 0;
        let mut y0_6733: f64 = f64::NAN;
        let mut tp_6734: f64 = f64::NAN;
        let mut c_6735: f64 = f64::NAN;
        let mut w_6736: i64 = 0;
        let mut h_6737: i64 = 0;
        let mut k_6738: i64 = 0;
        let mut e_6739: f64 = f64::NAN;
        let mut u_6740: f64 = f64::NAN;
        let mut o_2_10040: i64 = 0;
        let mut o_3_10041: i64 = 0;
        let mut o_4_10042: f64 = f64::NAN;
        let mut tp_3_10045: i64 = 0;
        let mut y_3_10048: i64 = 0;
        let mut y_4_10049: i64 = 0;
        let mut y_5_10050: i64 = 0;
        let mut k_3_10053: f64 = f64::NAN;
        let mut k_4_10054: f64 = f64::NAN;
        let mut k_5_10055: i64 = 0;
        let mut q_3_10057: i64 = 0;
        let mut q_4_10058: f64 = f64::NAN;
        let mut q_5_10059: f64 = f64::NAN;
        let mut q_6_10060: f64 = f64::NAN;
        let mut q_7_10061: f64 = f64::NAN;
        let mut q_8_10062: f64 = f64::NAN;
        let mut q_9_10063: f64 = f64::NAN;
        let mut e_3_10065: i64 = 0;
        let mut m_3_10067: i64 = 0;
        let mut m_4_10068: i64 = 0;
        let mut l_2_10071: f64 = f64::NAN;
        let mut r_2_10073: f64 = f64::NAN;
        g_6721 = (Ta::<u8>::new(((1200 * 48) as f64))).fill(255.0, f64::NAN, f64::NAN);
        p_6722 = Ta::<u8>::new(((1200 * 48) as f64));
        b_6723 = Ta::<u8>::new(((1200 * 48) as f64));
        ex_6724 = Ta::<u8>::new(((1200 * 48) as f64));
        o_6725 = 962;;
        'l1: while (o_6725 < 1188) {
            d_6732 = (o_6725 - 962).min((1188 - o_6725));;
            tp_6734 = ((((19.5 + (5.5 * self.f_np_952_0(o_6725, 15, 91, 1200))) + (4.0 * m::pow((m::abs((((((o_6725 as f64) * 0.071) + (0.6 * self.f_np_952_0(o_6725, 40, 95, 1200))) % 1.0) - 0.5)) * 2.0), 3.0))) + ((1.6 * self.f_hsh_938_1((i32i(o_6725) >> (1 & 31)))) * ((if (self.f_hsh_938_1((i32i(o_6725) >> (3 & 31))) > 0.5) { 1 } else { 0 }) as f64))) + (m::pow(((0.max((40 - d_6732)) as f64) / 40.0), 1.6) * 24.0));;
            h_6737 = i64f(m::round(tp_6734));;
            y_6726 = h_6737;;
            'l2: while (y_6726 < 47) {
                u_6740 = (((o_6725 as f64) + (((y_6726 - 20) as f64) * (0.28 + (0.3 * self.f_np_952_0(o_6725, 60, 97, 1200))))) + (3.0 * self.f_n1_949_0(((y_6726 as f64) / 5.0), 99)));;
                k_6738 = i64f(m::floor((u_6740 / 11.0)));;
                q_6731 = ((u_6740 / 11.0) - (k_6738 as f64));;
                e_6739 = self.f_hsh_938_0(((k_6738 as f64) * 3.3));;
                m_6728 = (if (q_6731 < (0.3 + (0.35 * e_6739))) { 16 } else { 17 });;
                if ((q_6731 > (0.9 - (0.1 * e_6739))) && ((y_6726 as f64) < (((h_6737 + 9) as f64) + (16.0 * self.f_hsh_938_0(((k_6738 as f64) * 1.7)))))) {
                    m_6728 = 18;;
                }
                if (((y_6726 > (h_6737 + 5)) && (m::abs(((((y_6726 - 30) as f64) - (9.0 * self.f_hsh_938_0(((k_6738 as f64) * 2.9)))) - ((q_6731 - 0.5) * 5.0))) < 0.7)) && (q_6731 > 0.2)) {
                    m_6728 = 18;;
                }
                if ((y_6726 > 41) && (self.f_n1_949_0((((o_6725 as f64) / 3.0) + (y_6726 as f64)), 101) > 0.55)) {
                    m_6728 = 16;;
                }
                if (((((k_6738 % 5) == 1) && (q_6731 > 0.3)) && (q_6731 < 0.62)) && (y_6726 > (h_6737 + 1))) {
                    m_6728 = (if (m_6728 == 16) { 21 } else { 22 });;
                }
                if (y_6726 < ((h_6737 + 2) + (if (self.f_hsh_938_1((i32i(o_6725) >> (2 & 31))) > 0.6) { 1 } else { 0 }))) {
                    m_6728 = 0;;
                }
                self.f_put_967(o_6725, (y_6726 as f64), m_6728, &g_6721);
                y_6726 = y_6726 + 1;
            }
            o_6725 = o_6725 + 1;
        }
        o_2_10040 = 0;;
        'l3: while (o_2_10040 < 1200) {
            tp_3_10045 = i64f(m::round((39.4 + (1.6 * self.f_np_952_0(o_2_10040, 60, 7, 1200)))));;
            y_3_10048 = tp_3_10045;;
            'l4: while (y_3_10048 < 64) {
                'c4: {
                    if (((o_2_10040 > (962 - 2)) && (o_2_10040 < 1188)) && ((y_3_10048 as f64) < (45.0 - (1.5 * self.f_np_952_0(o_2_10040, 6, 9, 1200))))) {
                        break 'c4;
                    }
                    m_3_10067 = 1;;
                    i_6727 = 0;;
                    'l5: while (i_6727 < 5) {
                        y0_6733 = ((vg(&([41.0, 44.0, 48.0, 57.0, 61.0]), i_6727) + (3.2 * self.f_np_952_1(o_2_10040, vg(&([60.0, 75.0, 48.0, 80.0, 60.0]), i_6727), (3 + i_6727), 1200))) - 1.4);;
                        q_3_10057 = (y_3_10048 - i64f(m::round(y0_6733)));;
                        if ((q_3_10057 == 0) || ((q_3_10057 == 1) && (i_6727 > 2))) {
                            m_3_10067 = 0;;
                        } else {
                            if (((q_3_10057 > 0) && (q_3_10057 < (if (i_6727 > 2) { 3 } else { 2 }))) && (self.f_np_952_0(o_2_10040, 30, (13 + i_6727), 1200) > 0.45)) {
                                m_3_10067 = 2;;
                            }
                        }
                        i_6727 = i_6727 + 1;
                    }
                    if (y_3_10048 == tp_3_10045) {
                        m_3_10067 = 0;;
                    }
                    l_6729 = ((318.0 + (((y_3_10048 - 38) as f64) * 0.5)) + (5.0 * self.f_n1_949_0(((y_3_10048 as f64) / 3.0), 31)));;
                    r_6730 = ((598.0 - (((y_3_10048 - 38) as f64) * 0.4)) + (6.0 * self.f_n1_949_0(((y_3_10048 as f64) / 4.0), 33)));;
                    if ((((o_2_10040 as f64) > l_6729) && ((o_2_10040 as f64) < r_6730)) && ((y_3_10048 < 48) || (y_3_10048 > 53))) {
                        q_4_10058 = self.f_n2_950(((o_2_10040 as f64) / 17.0), ((y_3_10048 as f64) / 1.8), 35.0);;
                        m_3_10067 = (if (q_4_10058 > 0.62) { 0 } else { (if (q_4_10058 > 0.5) { 6 } else { 5 }) });;
                        if ((m_3_10067 == 5) && (m::abs((self.f_n2_950(((o_2_10040 as f64) / 13.0), ((y_3_10048 as f64) / 5.0), 37.0) - 0.5)) < 0.022)) {
                            m_3_10067 = 7;;
                        }
                        if (y_3_10048 < 41) {
                            m_3_10067 = 6;;
                        }
                    } else {
                        if ((y_3_10048 != tp_3_10045) && ((m::abs(((o_2_10040 as f64) - l_6729)) < 1.2) || (m::abs(((o_2_10040 as f64) - r_6730)) < 1.2))) {
                            m_3_10067 = 2;;
                        }
                    }
                    if (((o_2_10040 >= 760) && (o_2_10040 <= 940)) && (y_3_10048 > 40)) {
                        k_3_10053 = (((y_3_10048 - 41) as f64) * 1.75);;
                        e_3_10065 = i64f(m::floor(((y_3_10048 as f64) / 4.0)));;
                        l_2_10071 = ((760.0 + k_3_10053) + (5.0 * self.f_hsh_938_0(((e_3_10065 as f64) * 1.3))));;
                        r_2_10073 = ((940.0 - (k_3_10053 * 0.86)) - (6.0 * self.f_hsh_938_0((((e_3_10065 as f64) * 2.1) + 3.0))));;
                        c_6735 = (856.0 + (1.5 * m::sin(((y_3_10048 as f64) * 0.5))));;
                        if (((o_2_10040 as f64) > l_2_10071) && ((o_2_10040 as f64) < r_2_10073)) {
                            m_3_10067 = (if (y_3_10048 < 50) { 13 } else { 14 });;
                            if (((y_3_10048 % 7) < 2) && (self.f_np_952_0((o_2_10040 + (y_3_10048 * 3)), 15, (40 + i64f(m::floor(((y_3_10048 as f64) / 7.0)))), 1200) > 0.62)) {
                                m_3_10067 = 13;;
                            }
                            q_5_10059 = ((4.4 + (((y_3_10048 - 41) as f64) * 0.16)) + (1.5 * self.f_hsh_938_0(((i64f(m::floor(((y_3_10048 as f64) / 3.0))) as f64) * 1.9))));;
                            if (m::abs(((o_2_10040 as f64) - c_6735)) < q_5_10059) {
                                m_3_10067 = (if (((o_2_10040 as f64) - c_6735) < ((-q_5_10059) * 0.1)) { 11 } else { 12 });;
                            }
                        } else {
                            q_6_10060 = (if ((o_2_10040 as f64) <= l_2_10071) { (l_2_10071 - (o_2_10040 as f64)) } else { ((o_2_10040 as f64) - r_2_10073) });;
                            m_3_10067 = (if ((q_6_10060 < (3.0 + (11.0 * self.f_hsh_938_0(((e_3_10065 as f64) * 3.1))))) || ((((y_3_10048 - 41) as f64) * 0.5) > q_6_10060)) { (if ((o_2_10040 as f64) <= l_2_10071) { 10 } else { 9 }) } else { 1 });;
                            if (((y_3_10048 % 4) == 0) && (q_6_10060 < 11.0)) {
                                m_3_10067 = 0;;
                            }
                        }
                    }
                    g_6721.seti((((y_3_10048 - 16) * 1200) + o_2_10040), m_3_10067);;
                    if ((m_3_10067 < 9) && (y_3_10048 > 42)) {
                        q_7_10061 = ((0.55 * self.f_np_952_0(o_2_10040, 24, (51 + (i32i(y_3_10048) >> (1 & 31))), 1200)) + (0.45 * self.f_np_952_0(o_2_10040, 40, (57 + (i32i(y_3_10048) >> (2 & 31))), 1200)));;
                        if (m_3_10067 > 4) {
                            q_7_10061 = (q_7_10061 + 0.14);;
                        }
                        { let t0 = (((y_3_10048 - 16) * 1200) + o_2_10040); let t1 = self.f_clamp_936_1(i64f(m::round(((1.02 - q_7_10061) * 200.0))), 1, 255); p_6722.seti(t0, t1); };
                        if (m_3_10067 < 5) {
                            q_8_10062 = ((0.6 * self.f_np_952_0((o_2_10040 + (y_3_10048 * 2)), 30, (71 + (i32f(((y_3_10048 as f64) / 3.0)) | i32i(0))), 1200)) + (0.4 * self.f_np_952_0(o_2_10040, 12, (77 + (i32i(y_3_10048) >> (1 & 31))), 1200)));;
                            { let t2 = (((y_3_10048 - 16) * 1200) + o_2_10040); let t3 = self.f_clamp_936_1(i64f(m::round(((1.05 - q_8_10062) * 200.0))), 1, 255); b_6723.seti(t2, t3); };
                        }
                    }
                }
                y_3_10048 = y_3_10048 + 1;
            }
            o_2_10040 = o_2_10040 + 1;
        }
        y_4_10049 = 42;;
        'l6: while (y_4_10049 < 64) {
            o_3_10041 = 0;;
            'l7: while (o_3_10041 < 1200) {
                'c7: {
                    m_4_10068 = g_6721.geti((((y_4_10049 - 16) * 1200) + o_3_10041));;
                    if (m_4_10068 > 4) {
                        break 'c7;
                    }
                    k_4_10054 = ((0.6 * self.f_np_952_0((o_3_10041 + (y_4_10049 * 2)), 40, (121 + (i32f(((y_4_10049 as f64) / 4.0)) | i32i(0))), 1200)) + (0.4 * self.f_np_952_0(o_3_10041, 10, (127 + (i32i(y_4_10049) >> (1 & 31))), 1200)));;
                    ex_6724.seti((((y_4_10049 - 16) * 1200) + o_3_10041), (if (k_4_10054 > 0.5) { 1 } else { 0 }));;
                }
                o_3_10041 = o_3_10041 + 1;
            }
            y_4_10049 = y_4_10049 + 1;
        }
        (Arr::<f64>::of(vec![44.0, 124.0, 212.0, 287.0, 634.0, 718.0, 958.0, 1064.0, 1142.0])).for_each(|b0_: f64, b1_: i64| { let mut c_6746: f64 = b0_; let mut i_6747: i64 = b1_;         y_5_10050 = 41;;
        'l8: while (y_5_10050 < 64) {
            q_9_10063 = ((c_6746 + (((y_5_10050 - 41) as f64) * (if ((i_6747 % 2) != 0) { (-1.3) } else { 1.1 }))) + (3.5 * m::sin((((y_5_10050 as f64) * 0.55) + ((i_6747 * 2) as f64)))));;
            w_6736 = ((1 + (if (y_5_10050 > 47) { 1 } else { 0 })) + (if (y_5_10050 > 57) { 1 } else { 0 }));;
            k_5_10055 = 0;;
            'l9: while (k_5_10055 <= w_6736) {
                o_4_10042 = self.f_wrap_951_0(i64f(m::round((q_9_10063 + (k_5_10055 as f64)))), 1200);;
                if (g_6721.getif(((((y_5_10050 - 16) * 1200) as f64) + o_4_10042)) < 5) {
                    ex_6724.setif(((((y_5_10050 - 16) * 1200) as f64) + o_4_10042), 2);;
                }
                k_5_10055 = k_5_10055 + 1;
            }
            y_5_10050 = y_5_10050 + 1;
        }
 });
        (Arr::<[f64; 2]>::of(vec![[338.0, 5.0], [352.0, 8.0], [359.0, 6.0], [368.0, 4.0], [430.0, 5.0], [441.0, 10.0], [450.0, 7.0], [457.0, 9.0], [466.0, 5.0], [527.0, 6.0], [536.0, 9.0], [545.0, 7.0], [553.0, 4.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut e_6759: [f64; 2] = b0_; let mut i_6760: i64 = b1_;         self.f_slab_969(e_6759[0], (45 + (i_6760 % 2)), e_6759[1], i64f(m::round((e_6759[1] * (0.9 + (0.5 * self.f_hsh_938_1(i_6760)))))), ((self.f_hsh_938_0(((i_6760 as f64) * 3.3)) - 0.35) * 5.0), &g_6721);
 });
        (Arr::<[f64; 2]>::of(vec![[388.0, 5.0], [395.0, 7.0], [403.0, 4.0], [496.0, 5.0], [504.0, 6.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut e_6761: [f64; 2] = b0_; let mut i_6762: i64 = b1_;         self.f_slab_969(e_6761[0], 62, e_6761[1], i64f(m::round((e_6761[1] * 1.3))), ((self.f_hsh_938_0(((i_6762 as f64) * 2.3)) - 0.5) * 5.0), &g_6721);
 });
        self.g_GRD_6441.set(g_6721.clone());;
        self.g_PUD_6442.set(p_6722.clone());;
        self.g_BAR_6443.set(b_6723.clone());;
        self.g_EXT_6444.set(ex_6724.clone());;
    }

    fn f_poly_953_0(&self, p_6627: &Arr<[f64; 2]>, x_6628: i64) -> f64 {
        let mut i_6629: i64 = 0;
        i_6629 = 1;
        'l1: while (i_6629 < p_6627.len()) {
            if ((x_6628 as f64) <= p_6627.at(i_6629)[0]) {
                return self.f_lerp_937_0(p_6627.at((i_6629 - 1))[1], p_6627.at(i_6629)[1], (((x_6628 as f64) - p_6627.at((i_6629 - 1))[0]) / (p_6627.at(i_6629)[0] - p_6627.at((i_6629 - 1))[0])));
            }
            i_6629 = i_6629 + 1;
        }
        return p_6627.at((p_6627.len() - 1))[1];
    }

    fn f_growFar_972(&self) {
        let mut x_6763: i64 = 0;
        let mut y_6764: i64 = 0;
        let mut i_6765: i64 = 0;
        let mut a_6766: i64 = 0;
        let mut sd_6767: i64 = 0;
        let mut P_6768: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut e_6769: [f64; 2] = <[f64; 2]>::u();
        let mut q_6770: f64 = f64::NAN;
        let mut xs_6771: f64 = f64::NAN;
        let mut x_2_10082: i64 = 0;
        let mut a_3_10084: f64 = f64::NAN;
        let mut y_3_10086: i64 = 0;
        P_6768 = Arr::<[f64; 2]>::of(vec![[0.0, 28.0]]);
        self.g_PEAK_6457.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut e_6772: [f64; 2] = b0_; let mut i_6773: i64 = b1_;         let mut n_6774: [f64; 2] = <[f64; 2]>::u();
        let mut g_6775: f64 = f64::NAN;
        n_6774 = self.g_PEAK_6457.get(((i_6773 + 1) % 7));
        g_6775 = ((if (n_6774[0] > e_6772[0]) { n_6774[0] } else { (n_6774[0] + 288.0) }) - e_6772[0]);
        let _ = P_6768.push([(e_6772[0] - 9.0), (e_6772[1] + 6.5)]);
        let _ = P_6768.push([e_6772[0], e_6772[1]]);
        let _ = P_6768.push([(e_6772[0] + 6.0), (e_6772[1] + 3.4)]);
        let _ = P_6768.clone().push([(e_6772[0] + (g_6775 * 0.5)), (29.0 + (3.0 * self.f_hsh_938_1(i_6773)))]);
 });
        let _ = P_6768.push([288.0, 28.0]);
        self.g_FELL_6439.set(Ta::<u8>::new(((288 * 28) as f64)));;
        x_6763 = 0;;
        'l1: while (x_6763 < 288) {
            a_6766 = i64f(m::round((self.f_poly_953_0(&P_6768, x_6763) + (1.2 * (self.f_np_952_0(x_6763, 6, 71, 288) - 0.5)))));;
            y_6764 = 12.max(a_6766);;
            'l2: while (y_6764 < 40) {
                sd_6767 = 1;;
                i_6765 = 0;;
                'l3: while (i_6765 < 7) {
                    e_6769 = self.g_PEAK_6457.get(i_6765);;
                    q_6770 = ((x_6763 as f64) - e_6769[0]);;
                    xs_6771 = ((((y_6764 as f64) - e_6769[1]) * 0.35) + (2.4 * (self.f_n1_949_0(((y_6764 as f64) / 2.3), (73 + i_6765)) - 0.5)));;
                    if ((q_6770 > xs_6771) && (q_6770 < ((((y_6764 as f64) - e_6769[1]) * 1.5) + 2.0))) {
                        sd_6767 = 2;;
                    }
                    i_6765 = i_6765 + 1;
                }
                if (((sd_6767 == 1) && (self.f_n2_950((((x_6763 as f64) / 5.0) + ((y_6764 as f64) * 0.5)), ((y_6764 as f64) / 2.6), 77.0) > 0.74)) && (y_6764 > (a_6766 + 2))) {
                    sd_6767 = 3;;
                }
                if (((sd_6767 == 2) && (self.f_n2_950((((x_6763 as f64) / 5.0) - ((y_6764 as f64) * 0.6)), ((y_6764 as f64) / 2.6), 79.0) > 0.72)) && (y_6764 > (a_6766 + 1))) {
                    sd_6767 = 4;;
                }
                self.g_FELL_6439.r().seti((((y_6764 - 12) * 288) + x_6763), sd_6767);;
                y_6764 = y_6764 + 1;
            }
            x_6763 = x_6763 + 1;
        }
        self.g_BELT_6440.set(Ta::<u8>::new(((240 * 9) as f64)));;
        x_2_10082 = 0;;
        'l4: while (x_2_10082 < 240) {
            a_3_10084 = (if (self.f_np_952_0(x_2_10082, 40, 81, 240) < 0.3) { 0.0 } else { ((1.6 + (2.6 * self.f_np_952_0(x_2_10082, 20, 83, 240))) + ((2.4 * (1.0 - (m::abs(((((x_2_10082 as f64) + (2.0 * self.f_np_952_0(x_2_10082, 12, 85, 240))) % 4.0) - 2.0)) / 2.0))) * (0.5 + self.f_np_952_0(x_2_10082, 5, 87, 240)))) });;
            y_3_10086 = 0;;
            'l5: while (y_3_10086 < 9) {
                self.g_BELT_6440.r().seti(((y_3_10086 * 240) + x_2_10082), (if (y_3_10086 >= 8) { 2 } else { (if (((8 - y_3_10086) as f64) <= a_3_10084) { 1 } else { 0 }) }));;
                y_3_10086 = y_3_10086 + 1;
            }
            x_2_10082 = x_2_10082 + 1;
        }
    }

    fn f_growCloud_961(&self, o_6672: &R<S16>) -> R<S14> {
        let mut w_6673: f64 = f64::NAN;
        let mut h_6674: f64 = f64::NAN;
        let mut m_6675: Ta<u8> = <Ta<u8>>::u();
        let mut x_6676: i64 = 0;
        let mut y_6677: i64 = 0;
        let mut i_6678: i64 = 0;
        let mut b_6679: [f64; 4] = <[f64; 4]>::u();
        let mut f_6680: Ta<f32> = <Ta<f32>>::u();
        let mut sf_6681: Ta<f32> = <Ta<f32>>::u();
        let mut z_6682: f64 = f64::NAN;
        let mut q_6683: f64 = f64::NAN;
        let mut e_6684: f64 = f64::NAN;
        let mut v_6685: f64 = f64::NAN;
        let mut g_6686: f64 = f64::NAN;
        let mut d_6687: f64 = f64::NAN;
        let mut y_2_10008: i64 = 0;
        let mut y_3_10009: i64 = 0;
        let mut x_3_10011: i64 = 0;
        let mut x_4_10012: i64 = 0;
        let mut v_3_10014: f64 = f64::NAN;
        let mut i_3_10016: f64 = f64::NAN;
        let mut i_4_10017: i64 = 0;
        let mut b_3_10019: f64 = f64::NAN;
        let mut q_2_10020: f64 = f64::NAN;
        let mut q_4_10022: f64 = f64::NAN;
        let mut d_3_10025: i64 = 0;
        let mut g_3_10027: i64 = 0;
        w_6673 = o_6672.w_.get();
        h_6674 = o_6672.h_.get();
        m_6675 = Ta::<u8>::new((w_6673 * h_6674));
        f_6680 = Ta::<f32>::new((w_6673 * h_6674));
        sf_6681 = Ta::<f32>::new((w_6673 * h_6674));
        z_6682 = { let t0 = o_6672.z_.get(); if tr(t0) { t0 } else { 1.0 } };
        y_6677 = 0;;
        'l1: while ((y_6677 as f64) < h_6674) {
            x_6676 = 0;;
            'l2: while ((x_6676 as f64) < w_6673) {
                v_6685 = -1.0;;
                i_6678 = 0;;
                'l3: while (i_6678 < o_6672.b_.r().len()) {
                    b_6679 = o_6672.b_.r().get(i_6678);;
                    q_6683 = (((x_6676 as f64) - b_6679[0]) / b_6679[2]);;
                    e_6684 = (((y_6677 as f64) - b_6679[1]) / b_6679[3]);;
                    q_2_10020 = ((1.0 - (q_6683 * q_6683)) - (e_6684 * e_6684));;
                    if (q_2_10020 > v_6685) {
                        v_6685 = q_2_10020;;
                    }
                    i_6678 = i_6678 + 1;
                }
                { let t1 = (((y_6677 as f64) * w_6673) + (x_6676 as f64)); let t2 = (v_6685 + (0.5 * (self.f_n2_950((((x_6676 as f64) / 6.5) / z_6682), (((y_6677 as f64) / 4.2) / z_6682), (o_6672.s_.get() + 20.0)) - 0.5))); sf_6681.setf(t1, t2); };
                { let t3 = (((y_6677 as f64) * w_6673) + (x_6676 as f64)); let t4 = ((v_6685 + (0.62 * (self.f_n2_950(((x_6676 as f64) / 4.3), ((y_6677 as f64) / 3.1), o_6672.s_.get()) - 0.5))) + (0.42 * (self.f_n2_950(((x_6676 as f64) / 1.9), ((y_6677 as f64) / 1.6), (o_6672.s_.get() + 40.0)) - 0.5))); f_6680.setf(t3, t4); };
                x_6676 = x_6676 + 1;
            }
            y_6677 = y_6677 + 1;
        }
        y_2_10008 = 0;;
        'l4: while ((y_2_10008 as f64) < h_6674) {
            x_3_10011 = 0;;
            'l5: while ((x_3_10011 as f64) < w_6673) {
                'c5: {
                    v_3_10014 = f_6680.getf((((y_2_10008 as f64) * w_6673) + (x_3_10011 as f64)));;
                    b_3_10019 = ((o_6672.base_.get() + (1.6 * (self.f_n1_949_1(((x_3_10011 as f64) / 5.0), (o_6672.s_.get() + 7.0)) - 0.5))) + (1.2 * (self.f_n1_949_1(((x_3_10011 as f64) / 1.7), (o_6672.s_.get() + 8.0)) - 0.5)));;
                    if ((v_3_10014 < 0.0) || ((y_2_10008 as f64) > b_3_10019)) {
                        break 'c5;
                    }
                    i_3_10016 = ((m::min((h_6674 - 1.0), ((y_2_10008 + 2) as f64)) * w_6673) + m::min((w_6673 - 1.0), m::max(0.0, ((x_3_10011 as f64) + (2.0 * o_6672.l_.get())))));;
                    d_6687 = ((sf_6681.getf(i_3_10016) - sf_6681.getf((((y_2_10008 as f64) * w_6673) + (x_3_10011 as f64)))) * (if (z_6682 > 1.0) { 1.5 } else { 1.0 }));;
                    g_6686 = ((b_3_10019 - (y_2_10008 as f64)) / o_6672.base_.get());;
                    q_4_10022 = ((((3.1 - (d_6687 * 4.2)) - (g_6686 * 1.5)) + (if ((b_3_10019 - (y_2_10008 as f64)) < 2.6) { 1.6 } else { 0.0 })) + (if ((b_3_10019 - (y_2_10008 as f64)) < 5.0) { 0.6 } else { 0.0 }));;
                    { let t5 = (((y_2_10008 as f64) * w_6673) + (x_3_10011 as f64)); let t6 = self.f_clamp_936_1(i64f(m::round(q_4_10022)), 1, 5); m_6675.setif(t5, t6); };
                }
                x_3_10011 = x_3_10011 + 1;
            }
            y_2_10008 = y_2_10008 + 1;
        }
        y_3_10009 = 0;;
        'l6: while ((y_3_10009 as f64) < h_6674) {
            x_4_10012 = 0;;
            'l7: while ((x_4_10012 as f64) < w_6673) {
                if (m_6675.getif((((y_3_10009 as f64) * w_6673) + (x_4_10012 as f64))) != 0) {
                    g_3_10027 = 0;;
                    i_4_10017 = (-1);;
                    'l8: while (i_4_10017 < 2) {
                        d_3_10025 = (-1);;
                        'l9: while (d_3_10025 < 2) {
                            if ((((((x_4_10012 + i_4_10017) >= 0) && (((x_4_10012 + i_4_10017) as f64) < w_6673)) && ((y_3_10009 + d_3_10025) >= 0)) && (((y_3_10009 + d_3_10025) as f64) < h_6674)) && (m_6675.getif((((((y_3_10009 + d_3_10025) as f64) * w_6673) + (x_4_10012 as f64)) + (i_4_10017 as f64))) != 0)) {
                                g_3_10027 = g_3_10027 + 1;
                            }
                            d_3_10025 = d_3_10025 + 1;
                        }
                        i_4_10017 = i_4_10017 + 1;
                    }
                    if (g_3_10027 < 4) {
                        m_6675.setif((((y_3_10009 as f64) * w_6673) + (x_4_10012 as f64)), 0);;
                    }
                }
                x_4_10012 = x_4_10012 + 1;
            }
            y_3_10009 = y_3_10009 + 1;
        }
        return R::new(S14 { w_: Cell::new(w_6673), h_: Cell::new(h_6674), m_: JC::new(m_6675.clone()) });
    }

    fn f_grow_974(&self) {
        let mut n_6776: Sym = Sym(0);
        self.f_growNoise_963();
        self.g_TREES_6438.set(Arr::of([21.0, 25.0, 29.0, 32.0, 27.0, 31.0, 23.0].to_vec()).map(|b0_: f64, b1_: i64| -> R<S13> { let mut h_6777: f64 = b0_; let mut i_6778: i64 = b1_;         return self.f_growTree_962(h_6777, (((i_6778 as f64) * 7.3) + 2.0));
 }));;
        self.f_growGround_966();
        self.f_growFar_972();
        self.g_CLD_6445.set(<NMap<R<S14>>>::of());;
        let t0 = self.g_CS_6434.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(134), Sym(141)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            n_6776 = k_;
                { let t1 = self.g_CLD_6445.get(); let t2 = n_6776; let t3 = self.f_growCloud_961(&self.g_CS_6434.dg(n_6776)); t1.set((t2.0 as f64), t3); };
        }
    }

    fn f_mk_1030(&self, pg_7296: Sym, hr_7297: f64) -> R<S7> {
        let mut i_7298: i64 = 0;
        let mut n_7299: Sym = Sym(0);
        let mut s_7300: R<S7> = <R<S7>>::u();
        s_7300 = { let t0: R<S18> = R::new(S18 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S19> = R::new(S19 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9]); let t3: Sym = pg_7296; let t4: f64 = hr_7297; let t5: f64 = 99.5; let t6: f64 = (vgf(&self.g_OPEN_6394.dg(pg_7296), hr_7297) + 1e-9); let t7: f64 = (vgf(&self.g_OPEN_6394.dg(pg_7296), hr_7297) + 1e-9); let t8: f64 = 1e-9; let t9: f64 = (vgf(&self.g_SC_6392.dg(pg_7296).v_.get(), hr_7297) + 1e-9); let t10: f64 = 1e-9; let t11: NMap<f64> = <NMap<f64>>::of(); let t12: f64 = 1e-9; let t13: f64 = 0.0; let t14: f64 = 1e-9; let t15: f64 = 2.5; let t16: f64 = 1e-9; let t17: f64 = 0.0; let t18: f64 = 50.5; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = (46.0 + 1e-9); let t24: f64 = 1e-9; let t25: f64 = (3.5 + (6.0 * self.f_hsh_938_0(((({ let x_ = pg_7296; self.g_PN_6393.index_by(|y| *y == x_) } as f64) * 3.1) + (hr_7297 * 1.7))))); let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 5.5; let t31: f64 = 1e-9; let t32: Ta<f64> = Ta::<f64>::new(35.0); let t33: f64 = 1e-9; let t34: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9]); let t35: f64 = -1.0; let t36: f64 = -1.0; let t37: f64 = -1.0; let t38: f64 = 1e-9; let t39: Sym = Sym(1); let t40: f64 = (-9.5); let t41: f64 = 0.0; let t42: f64 = 1e-9; let t43: f64 = 1e-9; let t44: f64 = 1e-9; let t45: f64 = 1e-9; let t46: f64 = 1e-9; let t47: f64 = 1e-9; let t48: f64 = 1e-9; let t49: f64 = 1e-9; let t50: f64 = 1.0; let t51: f64 = 1.0; R::new(S7 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t33), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), m_: JC::new(t11), eh_: JC::new(t32), sg_: JC::new(t34), hk_: Cell::new(t39), sfr_: JC::new(<R<S17>>::u()) }) };
        i_7298 = 0;;
        'l1: while (i_7298 < 12) {
            { let t52 = s_7300.w_.get(); let t53 = self.g_PN_6393.get(i_7298); let t54 = { let t55 = s_7300.pr_.get(); let t56 = self.g_PN_6393.get(i_7298); let t57 = (((if (self.g_PN_6393.get(i_7298) == pg_7296) { 1 } else { 0 }) as f64) + 1e-9); t55.ds(t56, t57); t57 }; t52.ds(t53, t54); };
            i_7298 = i_7298 + 1;
        }
        s_7300.h_.r().setf(hr_7297, 1.0);;
        let t58 = self.g_CX_6435.clone();
        'l2: for k_ in t58.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(142), Sym(134), Sym(141)]) {
            let on_ = match k_ { _ => !t58.dg(k_).is_nan() };
            if !on_ { continue; }
            n_7299 = k_;
                { let t59 = s_7300.m_.get(); let t60 = n_7299; let t61 = ((if (self.st.replace(n_7299, "2", "") == pg_7296) { self.g_CX_6435.dg(n_7299) } else { 134.0 }) + 1e-9); t59.set((t60.0 as f64), t61); };
        }
        return s_7300.clone();
    }

    fn f_sm_948(&self, q_6607: f64) -> f64 {
        let mut q_2_9992: f64 = f64::NAN;
        q_2_9992 = self.f_clamp_936_0(q_6607, 0, 1);;
        return ((q_2_9992 * q_2_9992) * (3.0 - (2.0 * q_2_9992)));
    }

    fn f_go_1031_0(&self, k_7301: Sym, to_7302: f64, up_7303: f64, dn_7304: f64, dly_7305: i64, first_7306: bool) -> f64 {
        if first_7306 {
            self.g_S_6401.r().ds(k_7301, (to_7302 + 1e-9));;
        } else {
            if (self.g_S_6401.r().dg(k_7301) < to_7302) {
                if (self.g_S_6401.r().d[1].get() > (dly_7305 as f64)) {
                    self.g_S_6401.r().ds(k_7301, m::min(to_7302, (self.g_S_6401.r().dg(k_7301) + (self.g_dt_6403.get() * up_7303))));;
                }
            } else {
                self.g_S_6401.r().ds(k_7301, m::max(to_7302, (self.g_S_6401.r().dg(k_7301) - (self.g_dt_6403.get() * dn_7304))));;
            }
        }
        return self.g_S_6401.r().dg(k_7301);
    }

    fn f_go_1031_1(&self, k_7301: Sym, to_7302: i64, up_7303: f64, dn_7304: f64, dly_7305: i64, first_7306: bool) -> f64 {
        if first_7306 {
            self.g_S_6401.r().ds(k_7301, ((to_7302 as f64) + 1e-9));;
        } else {
            if (self.g_S_6401.r().dg(k_7301) < (to_7302 as f64)) {
                if (self.g_S_6401.r().d[1].get() > (dly_7305 as f64)) {
                    self.g_S_6401.r().ds(k_7301, m::min((to_7302 as f64), (self.g_S_6401.r().dg(k_7301) + (self.g_dt_6403.get() * up_7303))));;
                }
            } else {
                self.g_S_6401.r().ds(k_7301, m::max((to_7302 as f64), (self.g_S_6401.r().dg(k_7301) - (self.g_dt_6403.get() * dn_7304))));;
            }
        }
        return self.g_S_6401.r().dg(k_7301);
    }

    fn f_mixw_956(&self, f_6643: u16) -> f64 {
        let mut r_6644: f64 = f64::NAN;
        let mut i_6645: i64 = 0;
        let mut v_6646: f64 = f64::NAN;
        r_6644 = 1e-9;
        i_6645 = 0;;
        'l1: while (i_6645 < 12) {
            if tr({ let a_ = self.g_w1_6404.r().dg(self.g_PN_6393.get(i_6645)); v_6646 = a_; a_ }) {
                r_6644 = (r_6644 + (self.call3(f_6643, &(self.g_SC_6392.dg(self.g_PN_6393.get(i_6645)))) * v_6646));;
            }
            i_6645 = i_6645 + 1;
        }
        return r_6644;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_957(&self, f_6647: &FnV<dyn Fn(&W, &R<S21>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6648: f64 = f64::NAN;
        let mut g_6649: f64 = f64::NAN;
        let mut b_6650: f64 = f64::NAN;
        let mut i_6651: i64 = 0;
        let mut j_6652: i64 = 0;
        let mut v_6653: f64 = f64::NAN;
        let mut e_6654: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6655: f64 = f64::NAN;
        let mut hw_6656: [f64; 3] = <[f64; 3]>::u();
        let mut c_6657: Arr<f64> = <Arr<f64>>::u();
        r_6648 = 1e-7;
        g_6649 = 1e-7;
        b_6650 = 1e-7;
        hw_6656 = [self.g_D_6398.get(), self.g_U_6399.get(), self.g_N_6400.get()];
        i_6651 = 0;;
        'l1: while (i_6651 < 12) {
            if tr({ let a_ = self.g_w1_6404.r().dg(self.g_PN_6393.get(i_6651)); v_6653 = a_; a_ }) {
                e_6654 = (f_6647.f())(self, &(self.g_SC_6392.dg(self.g_PN_6393.get(i_6651))));;
                j_6652 = 0;;
                'l2: while (j_6652 < 3) {
                    if tr({ let a_ = (vg(&hw_6656, j_6652) * v_6653); q_6655 = a_; a_ }) {
                        c_6657 = self.f_C_1(&e_6654.get(j_6652));;
                        r_6648 = (r_6648 + (c_6657.get(0) * q_6655));;
                        g_6649 = (g_6649 + (c_6657.get(1) * q_6655));;
                        b_6650 = (b_6650 + (c_6657.get(2) * q_6655));;
                    }
                    j_6652 = j_6652 + 1;
                }
            }
            i_6651 = i_6651 + 1;
        }
        return Arr::<f64>::of(vec![r_6648, g_6649, b_6650]);
    }

    fn f_mix_939(&self, a_6542: &Arr<f64>, b_6543: &Arr<f64>, t_6544: f64) -> Arr<f64> {
        let mut a_6542 = a_6542.clone();
        let mut b_6543 = b_6543.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6542.get(0) + ((b_6543.get(0) - a_6542.get(0)) * t_6544)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6542.get(1) + ((b_6543.get(1) - a_6542.get(1)) * t_6544)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6542.get(2) + ((b_6543.get(2) - a_6542.get(2)) * t_6544)) + 0.5)) | i32i(0)) as f64)]);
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

    fn f_make_595(&self, c_3777: &R<S27>) -> R<S17> {
        let mut f_3778: R<S17> = <R<S17>>::u();
        f_3778 = R::new(S17 { m_: JC::new(<R<S28>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(158)) { 1.0 } else { (if (c_3777.size_.get() == Sym(159)) { 0.66 } else { (if (c_3777.size_.get() == Sym(156)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8636: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8636 = (K_3783 - 1);;
        'l2: while (i_2_8636 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8636) * ((i_2_8636 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8636);;
            o_3795.set(i_2_8636, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8636 = i_2_8636 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(160) } };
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
        let mut j_2_8620: i64 = 0;
        let mut f_2_8621: f64 = f64::NAN;
        let mut g_2_8622: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8621 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8622 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8620 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8621)) + (l_g_NZ_3703.get((a_3745 + j_2_8620)) * f_2_8621)) * (1.0 - g_2_8622)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8621)) + (l_g_NZ_3703.get((b_3746 + j_2_8620)) * f_2_8621)) * g_2_8622));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S17>) {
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
        let mut m_3824: R<S28> = <R<S28>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8639: i64 = 0;
        let mut y_3_8640: i64 = 0;
        let mut y_4_8641: i64 = 0;
        let mut y_5_8642: i64 = 0;
        let mut y_6_8643: i64 = 0;
        let mut x_3_8645: i64 = 0;
        let mut x_4_8646: i64 = 0;
        let mut x_5_8647: i64 = 0;
        let mut d_3_8649: f64 = f64::NAN;
        let mut c_3_8651: i64 = 0;
        let mut c_4_8652: i64 = 0;
        let mut c_5_8653: i64 = 0;
        let mut b_3_8655: f64 = f64::NAN;
        let mut a_3_8657: f64 = f64::NAN;
        let mut a_4_8658: f64 = f64::NAN;
        let mut i_3_8660: i64 = 0;
        let mut i_4_8661: i64 = 0;
        let mut i_5_8662: i64 = 0;
        let mut p_3_8664: i64 = 0;
        let mut p_4_8665: f64 = f64::NAN;
        let mut j_3_8667: i64 = 0;
        let mut j_4_8668: i64 = 0;
        let mut q_3_8670: i64 = 0;
        let mut q_4_8671: f64 = f64::NAN;
        let mut g_3_8673: i64 = 0;
        let mut g_4_8674: f64 = f64::NAN;
        let mut g_5_8675: f64 = f64::NAN;
        let mut g_6_8676: f64 = f64::NAN;
        let mut g_7_8677: f64 = f64::NAN;
        let mut g_8_8678: f64 = f64::NAN;
        let mut e_3_8680: f64 = f64::NAN;
        let mut e_4_8681: R<S29> = <R<S29>>::u();
        let mut hi_3_8684: f64 = f64::NAN;
        let mut lo_3_8686: f64 = f64::NAN;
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
                g_3_8673 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8673, (a_3813 / d_3816));;
                    H_3822.set(g_3_8673, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8673, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8680 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8680 > 1.01) {
            i_3_8660 = 0;;
            'l5: while (i_3_8660 < A_3821.len()) {
                { let t0 = i_3_8660; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8660) - 0.45) * e_3_8680)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8660; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8660) - 0.4) * e_3_8680)), 0, 1); U_3823.set(t2, t3); };
                i_3_8660 = i_3_8660 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S28 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8645 = 0;;
        'l6: while (x_3_8645 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8645; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8645; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8639 = 0;;
            'l7: while (y_2_8639 < h_3806) {
                if (A_3821.get(((((y_2_8639 + 1) * s_3807) + x_3_8645) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8645) < 0) {
                        m_3824.ty_.r().seti(x_3_8645, y_2_8639);;
                    }
                    m_3824.by_.r().seti(x_3_8645, y_2_8639);;
                }
                y_2_8639 = y_2_8639 + 1;
            }
            x_3_8645 = x_3_8645 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_8661 = 0;;
        'l8: while (i_4_8661 < 2) {
            c_3_8651 = 0;; y_3_8640 = 1;;
            'l9: while (y_3_8640 <= h_3806) {
                if (A_3821.get(((y_3_8640 * s_3807) + (if (i_4_8661 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8651 = c_3_8651 + 1;
                }
                y_3_8640 = y_3_8640 + 1;
            }
            q_3_8670 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8661; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8651 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8651 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8681 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_8670 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8670 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8670 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8670 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8681.clone());
            d_3_8649 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8661 * 40) as f64));;
            x_4_8646 = 0;;
            'l10: while (x_4_8646 < q_3_8670) {
                u_3802 = (((x_4_8646 as f64) + 0.5) / (q_3_8670 as f64));;
                j_3_8667 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8646 as f64) * 1.35)))));;
                if (i_4_8661 != 0) {
                    j_3_8667 = ((w_3805 - 1) - j_3_8667);;
                }
                g_4_8674 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8657 = self.f_cl_590_1((m::pow(g_4_8674, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8646 as f64) * 0.17) / sx_3803) + d_3_8649), 3.0) * 2.0) + self.f_nz_591(((((x_4_8646 as f64) * 0.45) / sx_3803) + d_3_8649), 9.0))))), 0.05, 1);;
                a_4_8658 = (1.0 - ((1.0 - a_3_8657) * m::min(1.0, ((x_4_8646 as f64) / 3.0))));;
                b_3_8655 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8646 as f64) * 0.09) / sx_3803) + d_3_8649), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8641 = (h_3806 - 1);;
                'l11: while (y_4_8641 >= 0) {
                    if (A_3821.get(((((y_4_8641 + 1) * s_3807) + j_3_8667) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8641 as f64);;
                        }
                        lo_3826 = (y_4_8641 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8641 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8641 = y_4_8641 - 1;
                }
                if ((x_4_8646 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8646 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8681.m_.r().set(x_4_8646, (0.85 * m::min(1.0, (((x_4_8646 + 1) as f64) / 4.0))));;
                y_5_8642 = 0;;
                'l12: while (y_5_8642 < h_3806) {
                    'c12: {
                        g_5_8675 = (b_3_8655 + ((((y_5_8642 as f64) + 0.5) - b_3_8655) / (if ((y_5_8642 as f64) < b_3_8655) { a_4_8658 } else { (0.2 + (0.8 * a_4_8658)) })));;
                        p_3_8664 = i64f(m::floor(g_5_8675));;
                        if (((p_3_8664 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8664 > (-5))) {
                            p_3_8664 = 0;;
                        }
                        c_4_8652 = ((y_5_8642 * q_3_8670) + x_4_8646);;
                        if ((p_3_8664 < 0) || (p_3_8664 >= h_3806)) {
                            e_4_8681.k_.r().seti(c_4_8652, 0);;
                            break 'c12;
                        }
                        e_4_8681.p_.r().seti(c_4_8652, ((p_3_8664 * w_3805) + j_3_8667));;
                        g_6_8676 = ((0.5 + (self.f_nz_591((((((x_4_8646 as f64) * 0.1) / sx_3803) + ((y_5_8642 as f64) * 0.05)) + d_3_8649), ((((y_5_8642 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8646 as f64) * 0.31) / sx_3803) + d_3_8649), ((((y_5_8642 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8681.k_.get(); let t15 = c_4_8652; let t16 = self.f_cl_590_0((((g_6_8676 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8664 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8681.k_.get(); let t18 = c_4_8652; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8646 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8677 = self.f_cl_590_0((((p_3_8664 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8681.v_.get(); let t22 = c_4_8652; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8677)) + (0.4 * self.f_nz_591(((((x_4_8646 as f64) * 0.13) / sx_3803) + d_3_8649), ((((y_5_8642 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8661 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8642 = y_5_8642 + 1;
                }
                x_4_8646 = x_4_8646 + 1;
            }
            i_4_8661 = i_4_8661 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8662 = 0;;
        'l13: while (i_5_8662 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8662)) {
                y_6_8643 = 0;;
                'l14: while (y_6_8643 < h_3806) {
                    'c14: {
                        x_5_8647 = 0;;
                        'l15: while ((x_5_8647 < w_3805) && (A_3821.get((((y_6_8643 + 1) * s_3807) + (if (i_5_8662 != 0) { (w_3805 - x_5_8647) } else { (x_5_8647 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8643 * w_3805) + (if (i_5_8662 != 0) { ((w_3805 - 1) - x_5_8647) } else { x_5_8647 })), 1);;
                            x_5_8647 = x_5_8647 + 1;
                        }
                        if (x_5_8647 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8668 = 0;;
                        'l16: while ((j_4_8668 < 26) && ((x_5_8647 + j_4_8668) < w_3805)) {
                            c_5_8653 = (if (i_5_8662 != 0) { (((w_3805 - 1) - x_5_8647) - j_4_8668) } else { (x_5_8647 + j_4_8668) });;
                            g_8_8678 = ((0.45 + (self.f_nz_591(((((c_5_8653 as f64) * 0.09) / sx_3803) + ((i_5_8662 * 40) as f64)), ((((y_6_8643 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8653 as f64) * 0.3) / sx_3803), ((((y_6_8643 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8643 * w_3805) + c_5_8653); let t26 = m::max(m_3824.F_.r().get(((y_6_8643 * w_3805) + c_5_8653)), (1.0 - self.f_cl_590_0((((j_4_8668 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8678, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8643 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8653 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8643 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8668 = j_4_8668 + 1;
                        }
                    }
                    y_6_8643 = y_6_8643 + 1;
                }
            }
            i_5_8662 = i_5_8662 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8665 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8671 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8665) + (((v3_3801 - 0.5) * q_4_8671) * 0.4)));;
        lo_3_8686 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8684 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8686 = { let a_ = f_3796.rest_.get(); hi_3_8684 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8686, hi_3_8684))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S17>, w_3831: f64, t_3832: f64) -> R<S17> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S28> = <R<S28>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8687: f64 = f64::NAN;
        let mut p_2_8688: i64 = 0;
        let mut p_3_8689: f64 = f64::NAN;
        let mut p_4_8690: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8691: i64 = 0;
        let mut a_3_8692: f64 = f64::NAN;
        let mut u_2_8693: f64 = f64::NAN;
        let mut u_3_8694: f64 = f64::NAN;
        let mut u_4_8695: f64 = f64::NAN;
        let mut i_3_8697: i64 = 0;
        let mut k_3_8699: f64 = f64::NAN;
        let mut k_4_8700: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8687 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8687 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8687) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8687);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8687);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8687 < 0.004)) {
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
        if ((w_2_8687 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8687 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8691 = 0;;
            'l1: while (a_2_8691 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8691 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8688 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8688 > 0) && ((p_2_8688 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8688) - m_3838.ty_.r().geti(p_2_8688)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8691 = a_2_8691 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8689 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8689) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8689) as f64)) + (((m_3838.by_.r().getif(p_3_8689) - m_3838.ty_.r().getif(p_3_8689)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8692 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8690 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8690 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8697 = 0;;
            'l2: while (i_3_8697 < p_4_8690.len()) {
                'c2: {
                    u_2_8693 = (f_3830.ub_.get() - p_4_8690.at(i_3_8697)[0]);;
                    if (u_2_8693 < 0.0) {
                        break 'c2;
                    }
                    u_3_8694 = ((if (u_2_8693 < 0.07) { (u_2_8693 / 0.07) } else { m::exp(((-(u_2_8693 - 0.07)) * 4.2)) }) * p_4_8690.at(i_3_8697)[1]);;
                    if (u_3_8694 >= a_3_8692) {
                        a_3_8692 = u_3_8694;;
                        {  let t16 = ((if (((i_3_8697 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8697) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8697 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8697 = i_3_8697 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8695 = ((f_3830.ub_.get() - p_4_8690.at(1)[0]) - 0.03);;
                k_3_8699 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8695 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8695 < k_3_8699) { 1.0 } else { m::exp(((-(u_4_8695 - k_3_8699)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8700 = (self.f_cl_590_0(((w_2_8687 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8692 < 0.02) { 1e-9 } else { (a_3_8692 * k_4_8700) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8700)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_wrap_951_1(&self, v_6617: f64, n_6618: i64) -> f64 {
        return (((v_6617 % (n_6618 as f64)) + (n_6618 as f64)) % (n_6618 as f64));
    }

    fn f_X0_988_0(&self, o_6932: f64) -> i64 {
        let mut x_6933: i64 = 0;
        x_6933 = i64f(m::round(self.f_wrap_951_1((o_6932 - self.g_V_6419.get()), 1200)));
        return (if (x_6933 > (1200 - 260)) { (x_6933 - 1200) } else { x_6933 });
    }

    fn f_clamp_936_2(&self, v_6535: f64, a_6536: f64, b_6537: f64) -> f64 {
        return (if (v_6535 < a_6536) { a_6536 } else { (if (v_6535 > b_6537) { b_6537 } else { v_6535 }) });
    }

    fn f_drive_1041(&self, pg_7326: Sym, hr_7327: f64, first_7328: bool) {
        let mut i_7329: i64 = 0;
        let mut d_7330: f64 = f64::NAN;
        let mut bd_7331: f64 = f64::NAN;
        let mut L_7332: Arr<f64> = <Arr<f64>>::u();
        let mut dec_7333: i64 = 0;
        let mut tv_7334: f64 = f64::NAN;
        let mut a_7335: f64 = f64::NAN;
        let mut x_7336: i64 = 0;
        let mut i_3_10416: i64 = 0;
        let mut d_3_10418: f64 = f64::NAN;
        let mut d_4_10419: i64 = 0;
        let mut d_5_10420: f64 = f64::NAN;
        let mut a_2_10421: f64 = f64::NAN;
        let mut a_3_10422: i64 = 0;
        let mut x_3_10424: i64 = 0;
        bd_7331 = 1000000000.0;
        L_7332 = (if (pg_7326 == Sym(161)) { self.g_SIGV_6397.clone() } else { (if (pg_7326 == Sym(154)) { self.g_HALTS_6395.clone() } else { <Arr<f64>>::u() }) });
        dec_7333 = (if (pg_7326 == Sym(161)) { 6 } else { 9 });
        tv_7334 = vgf(&self.g_SC_6392.dg(pg_7326).v_.get(), hr_7327);
        if (self.g_S_6401.r().hk_.get() != pg_7326) {
            self.g_S_6401.r().hk_.set(pg_7326);;
            self.g_S_6401.r().d[29].set(-1.0);;
            self.g_S_6401.r().d[28].set(-1.0);;
            self.g_S_6401.r().d[30].set(-1.0);;
            self.g_S_6401.r().d[31].set(0.0);;
        }
        if (L_7332.clone().some() && (self.g_S_6401.r().d[29].get() < 0.0)) {
            i_7329 = 0;;
            'l1: while (i_7329 < L_7332.len()) {
                'c1: {
                    d_7330 = self.f_wrap_951_1((self.g_S_6401.r().d[2].get() - L_7332.get(i_7329)), 1200);;
                    if (same(L_7332.get(i_7329), self.g_S_6401.r().d[30].get()) || ((d_7330 > 0.6) && (d_7330 < (((self.g_S_6401.r().d[5].get() * self.g_S_6401.r().d[5].get()) / ((2 * dec_7333) as f64)) + 3.0)))) {
                        break 'c1;
                    }
                    if (d_7330 < bd_7331) {
                        bd_7331 = d_7330;;
                        self.g_S_6401.r().d[29].set(L_7332.get(i_7329));;
                        self.g_S_6401.r().d[31].set(0.0);;
                    }
                }
                i_7329 = i_7329 + 1;
            }
        }
        d_3_10418 = (if (self.g_S_6401.r().d[29].get() >= 0.0) { self.f_wrap_951_1((self.g_S_6401.r().d[2].get() - self.g_S_6401.r().d[29].get()), 1200) } else { -1.0 });;
        if (d_3_10418 > ((1200 - 1) as f64)) {
            d_3_10418 = 0.0;;
        }
        if (d_3_10418 >= 0.0) {
            if (pg_7326 == Sym(154)) {
                tv_7334 = 52.0;;
            }
            tv_7334 = (if (d_3_10418 < 0.05) { 0.0 } else { m::min(tv_7334, (m::sqrt((((2 * dec_7333) as f64) * d_3_10418)) + 0.5)) });;
        }
        if (d_3_10418 < 0.0) {
            tv_7334 = (tv_7334 * (1.0 - (0.3 * self.g_S_6401.r().d[16].get())));;
        }
        if first_7328 {
            self.g_S_6401.r().d[5].set((if (pg_7326 == Sym(154)) { 1e-9 } else { tv_7334 }));;
        } else {
            self.g_S_6401.r().d[5].set((if (self.g_S_6401.r().d[5].get() < tv_7334) { m::min(tv_7334, (self.g_S_6401.r().d[5].get() + (self.g_dt_6403.get() * ((if (pg_7326 == Sym(154)) { 8 } else { 5 }) as f64)))) } else { m::max(tv_7334, (self.g_S_6401.r().d[5].get() - (self.g_dt_6403.get() * 13.0))) }));;
        }
        a_7335 = (self.g_S_6401.r().d[5].get() * self.g_dt_6403.get());;
        if ((d_3_10418 >= 0.0) && (a_7335 > d_3_10418)) {
            a_7335 = d_3_10418;;
        }
        if (d_3_10418 == 0.0) {
            self.g_S_6401.r().d[5].set(0.0);;
        }
        if ((d_3_10418 >= 0.0) && (d_3_10418 < 0.05)) {
            { let t0 = self.g_S_6401.get(); let t1 = t0.d[31].get(); let t2 = (t1 + self.g_dt_6403.get()); t0.d[31].set(t2);  };
            if (pg_7326 == Sym(161)) {
                if (self.g_S_6401.r().d[31].get() > 4.0) {
                    self.g_S_6401.r().d[28].set(({ let x_ = self.g_S_6401.r().d[29].get(); L_7332.index_by(|y| *y == x_) } as f64));;
                }
                if (self.g_S_6401.r().d[31].get() > 6.0) {
                    self.g_S_6401.r().d[30].set(self.g_S_6401.r().d[29].get());;
                    self.g_S_6401.r().d[29].set(-1.0);;
                }
            }
        }
        { let t3 = self.g_S_6401.get(); let t4 = self.f_wrap_951_1((self.g_S_6401.r().d[2].get() - a_7335), 1200); t3.d[2].set(t4); };
        { let t5 = self.g_S_6401.get(); let t6 = t5.d[3].get(); let t7 = (t6 - a_7335); t5.d[3].set(t7);  };
        if (self.g_S_6401.r().d[3].get() < -720000.0) {
            { let t8 = self.g_S_6401.get(); let t9 = t8.d[3].get(); let t10 = (t9 + 720000.0); t8.d[3].set(t10);  };
        }
        if (self.g_S_6401.r().d[2].get() > (1200.0 - 0.000001)) {
            self.g_S_6401.r().d[2].set(0.0);;
        }
        { let t11 = self.g_S_6401.get(); let t12 = t11.d[4].get(); let t13 = (t12 + a_7335); t11.d[4].set(t13);  };
        if (self.g_S_6401.r().d[4].get() > 72000.0) {
            { let t14 = self.g_S_6401.get(); let t15 = t14.d[4].get(); let t16 = (t15 - 72000.0); t14.d[4].set(t16);  };
        }
        { let t17 = self.g_S_6401.get(); let t18 = t17.d[14].get(); let t19 = (t18 + (a_7335 / 6.2)); t17.d[14].set(t19);  };
        self.g_V_6419.set(((i64f(m::floor((self.g_S_6401.r().d[2].get() + 0.000001))) % 1200) as f64));;
        { let t20 = self.g_S_6401.get(); let t21 = t20.d[6].get(); let t22 = (t21 + (self.g_dt_6403.get() * (1.0 + (self.g_WD_6414.get() * 3.0)))); t20.d[6].set(t22);  };
        i_3_10416 = 0;;
        'l2: while (i_3_10416 < 2) {
            x_7336 = self.f_X0_988_0(vg(&self.g_SIGO_6396, i_3_10416));;
            d_4_10419 = (if ((x_7336 > 74) || (x_7336 < (-8))) { 0 } else { (if (pg_7326 == Sym(161)) { (if ((self.g_S_6401.r().d[28].get() == (i_3_10416 as f64)) || (x_7336 > 14)) { 1 } else { 0 }) } else { (if (x_7336 > 20) { 1 } else { 0 }) }) });;
            if first_7328 {
                self.g_S_6401.r().sg_.r().set(i_3_10416, (d_4_10419 as f64));;
            } else {
                { let t23 = (self.g_S_6401.r().sg_.get()); let t24 = i_3_10416; let t25 = t23.get(t24); let t26 = (t25 + self.f_clamp_936_2(((d_4_10419 as f64) - self.g_S_6401.r().sg_.r().get(i_3_10416)), ((-self.g_dt_6403.get()) / 0.4), (self.g_dt_6403.get() / 0.4))); t23.set(t24, t26);  };
            }
            i_3_10416 = i_3_10416 + 1;
        }
        x_3_10424 = (if (self.g_S_6401.r().d[5].get() < 0.5) { 1 } else { 0 });;
        { let t27 = self.g_S_6401.get(); let t28 = t27.d[25].get(); let t29 = (t28 - self.g_dt_6403.get()); t27.d[25].set(t29);  };
        if (self.g_S_6401.r().d[25].get() < (-1.4)) {
            self.g_S_6401.r().d[25].set(7.0);;
        }
        d_5_10420 = self.f_wrap_951_1(self.g_t_6402.get(), 7);;
        a_2_10421 = (if ((x_3_10424 != 0) && (d_5_10420 < 3.0)) { 1.0 } else { (if ((((pg_7326 == Sym(161)) && (self.g_S_6401.r().d[5].get() > 0.5)) && (self.g_S_6401.r().d[5].get() < 9.0)) && (self.g_S_6401.r().d[30].get() >= 0.0)) { 0.8 } else { 0.0 }) });;
        { let t30 = self.g_S_6401.get(); let t31 = t30.d[23].get(); let t32 = (t31 + self.f_clamp_936_2((a_2_10421 - self.g_S_6401.r().d[23].get()), ((-self.g_dt_6403.get()) / 0.9), (self.g_dt_6403.get() / 0.5))); t30.d[23].set(t32);  };
        a_3_10422 = (if ((((pg_7326 == Sym(154)) && (x_3_10424 != 0)) && (d_5_10420 > 3.6)) && (d_5_10420 < 6.0)) { 1 } else { (if ((pg_7326 == Sym(161)) && (((self.g_S_6401.r().d[31].get() > 4.6) && (self.g_S_6401.r().d[31].get() < 5.8)) || (self.g_S_6401.r().d[25].get() < 0.0))) { 1 } else { 0 }) });;
        { let t33 = self.g_S_6401.get(); let t34 = t33.d[24].get(); let t35 = (t34 + self.f_clamp_936_2(((a_3_10422 as f64) - self.g_S_6401.r().d[24].get()), ((-self.g_dt_6403.get()) / 0.6), (self.g_dt_6403.get() / 0.3))); t33.d[24].set(t35);  };
    }

    fn f_poly_953_1(&self, p_6627: &Arr<[f64; 2]>, x_6628: f64) -> f64 {
        let mut i_6629: i64 = 0;
        i_6629 = 1;
        'l1: while (i_6629 < p_6627.len()) {
            if (x_6628 <= p_6627.at(i_6629)[0]) {
                return self.f_lerp_937_0(p_6627.at((i_6629 - 1))[1], p_6627.at(i_6629)[1], ((x_6628 - p_6627.at((i_6629 - 1))[0]) / (p_6627.at(i_6629)[0] - p_6627.at((i_6629 - 1))[0])));
            }
            i_6629 = i_6629 + 1;
        }
        return p_6627.at((p_6627.len() - 1))[1];
    }

    fn f_moundH_1002(&self, u_7075: f64) -> f64 {
        let mut v_7076: f64 = f64::NAN;
        let mut h_7077: f64 = f64::NAN;
        v_7076 = (self.g_S_6401.r().d[18].get() - u_7075);
        if ((u_7075 < 0.0) || (v_7076 < 0.0)) {
            return 0.0;
        }
        if (self.g_S_6401.r().d[18].get() < 47.0) {
            return (self.f_poly_953_1(&self.g_MP_6494, ((u_7075 * 46.0) / self.g_S_6401.r().d[18].get())) * self.g_S_6401.r().d[19].get());
        }
        h_7077 = (if (v_7076 < 4.0) { (0.3 + (v_7076 * 0.23)) } else { (if (v_7076 < 22.0) { (1.22 - ((v_7076 - 4.0) * 0.026)) } else { 0.75 }) });;
        return (((self.g_S_6401.r().d[19].get() * h_7077) * m::min(1.0, (u_7075 / 20.0))) * (0.82 + (0.36 * self.g_NT_6426.r().get((i32i(i32i(i32i(44) << (7 & 31))) | i32i((i32i(i64f(m::floor((u_7075 * 1.5)))) & i32i(127))))))));
    }

    fn f_plough_1042(&self, pg_7337: Sym, first_7338: bool) {
        let mut L_7339: [f64; 3] = <[f64; 3]>::u();
        let mut q_7340: f64 = f64::NAN;
        let mut u_7341: f64 = f64::NAN;
        let mut len_7342: f64 = f64::NAN;
        let mut inn_7343: i64 = 0;
        let mut near_7344: i64 = 0;
        let mut a_7345: f64 = f64::NAN;
        let mut w_7346: f64 = f64::NAN;
        let mut i_7347: i64 = 0;
        let mut q_2_10426: f64 = f64::NAN;
        let mut q_4_10428: f64 = f64::NAN;
        let mut w_2_10430: f64 = f64::NAN;
        let mut i_3_10432: i64 = 0;
        L_7339 = self.g_LONG_6524.dg(pg_7337);
        inn_7343 = 0;
        near_7344 = 0;
        a_7345 = 0.0;
        if (first_7338 && L_7339.some()) {
            self.g_S_6401.r().d[18].set(L_7339[1]);;
            self.g_S_6401.r().d[19].set(L_7339[0]);;
            { let t0 = self.g_S_6401.get(); let t1 = self.f_wrap_951_1(((self.g_V_6419.get() + 12.0) - L_7339[1]), 1200); t0.d[17].set(t1); };
        }
        if (((!first_7338 && (self.g_S_6401.r().d[19].get() > 0.01)) && !L_7339.some()) && !tr(self.g_MHT_6527.dg(pg_7337))) {
            self.g_S_6401.r().d[19].set(m::max(0.01, (self.g_S_6401.r().d[19].get() - (self.g_dt_6403.get() * 1.4))));;
        }
        { let t2 = self.g_S_6401.get(); let t3 = t2.d[20].get(); let t4 = (t3 - self.g_dt_6403.get()); t2.d[20].set(t4);  };
        if ((self.g_S_6401.r().d[20].get() <= 0.0) && (self.g_S_6401.r().d[19].get() <= 0.011)) {
            self.g_S_6401.r().d[20].set(0.4);;
            if ((L_7339.some() && (self.g_S_6401.r().d[34].get() < 1.0)) && (self.g_S_6401.r().d[1].get() > 3.0)) {
                len_7342 = (L_7339[1] * (0.8 + (0.4 * self.f_hsh_938_1(i64f(m::floor(self.g_S_6401.r().d[4].get()))))));;
                q_7340 = (self.g_V_6419.get() - 8.0);;
                if ((q_7340 >= 940.0) && ((q_7340 - len_7342) < 940.0)) {
                    len_7342 = (q_7340 - 940.0);;
                }
                if ((q_7340 > ((760 - 6) as f64)) && (q_7340 < 940.0)) {
                    q_7340 = ((760 - 6) as f64);;
                }
                if (len_7342 > 30.0) {
                    self.g_S_6401.r().d[18].set(len_7342);;
                    self.g_S_6401.r().d[19].set(L_7339[0]);;
                    { let t5 = self.g_S_6401.get(); let t6 = self.f_wrap_951_1((q_7340 - len_7342), 1200); t5.d[17].set(t6); };
                }
            } else {
                if (tr(self.g_MHT_6527.dg(pg_7337)) && (self.g_S_6401.r().d[1].get() > 7.0)) {
                    q_2_10426 = self.f_wrap_951_1((self.g_V_6419.get() - 50.0), 1200);;
                    if !((q_2_10426 > ((760 - 50) as f64)) && (q_2_10426 < ((940 + 4) as f64))) {
                        self.g_S_6401.r().d[18].set(46.0);;
                        self.g_S_6401.r().d[19].set(self.g_MHT_6527.dg(pg_7337));;
                        self.g_S_6401.r().d[17].set(q_2_10426);;
                    }
                }
            }
        }
        if (self.g_S_6401.r().d[19].get() > 0.011) {
            u_7341 = (self.f_wrap_951_1((((self.g_V_6419.get() + 50.0) - self.g_S_6401.r().d[17].get()) + 300.0), 1200) - 300.0);;
            if (u_7341 < -6.0) {
                self.g_S_6401.r().d[19].set(1e-9);;
                self.g_S_6401.r().d[20].set((if L_7339.some() { L_7339[2] } else { 9.0 }));;
            } else {
                q_4_10428 = self.f_moundH_1002(u_7341);;
                if (q_4_10428 > 1.5) {
                    inn_7343 = 1;;
                }
                if ((u_7341 > self.g_S_6401.r().d[18].get()) && (u_7341 < (self.g_S_6401.r().d[18].get() + 48.0))) {
                    near_7344 = 1;;
                }
                if ((u_7341 <= self.g_S_6401.r().d[18].get()) && (self.g_S_6401.r().d[19].get() > 4.0)) {
                    if (self.g_S_6401.r().d[18].get() < 47.0) {
                        a_7345 = ((if (q_4_10428 > (self.g_S_6401.r().d[19].get() * 0.3)) { 1 } else { 0 }) as f64);;
                    } else {
                        if (u_7341 > (self.g_S_6401.r().d[18].get() - 26.0)) {
                            a_7345 = 0.85;;
                        }
                    }
                }
            }
        }
        { let t7 = self.g_S_6401.get(); let t8 = t7.d[16].get(); let t9 = (t8 + self.f_clamp_936_2((a_7345 - self.g_S_6401.r().d[16].get()), ((-self.g_dt_6403.get()) / 1.7), (self.g_dt_6403.get() / 0.7))); t7.d[16].set(t9);  };
        if (self.g_S_6401.r().d[34].get() > 1.2) {
            inn_7343 = 1;;
        }
        if (self.g_S_6401.r().d[34].get() > 0.5) {
            near_7344 = 1;;
        }
        w_7346 = (if ((inn_7343 != 0) || (near_7344 != 0)) { 1.0 } else { (if (self.g_S_6401.r().d[5].get() > 1.0) { 0.15 } else { 0.0 }) });;
        if (first_7338 && (self.g_S_6401.r().d[34].get() < 1.0)) {
            self.g_S_6401.r().d[21].set(w_7346);;
        }
        { let t10 = self.g_S_6401.get(); let t11 = (if (first_7338 && (self.g_S_6401.r().d[34].get() > 1.0)) { 1.0 } else { (self.g_S_6401.r().d[21].get() + self.f_clamp_936_2((w_7346 - self.g_S_6401.r().d[21].get()), ((-self.g_dt_6403.get()) / 3.2), (self.g_dt_6403.get() / 1.3))) }); t10.d[21].set(t11); };
        { let t12 = self.g_S_6401.get(); let t13 = t12.d[22].get(); let t14 = (t13 + ((self.g_dt_6403.get() * 3.6) * self.g_S_6401.r().d[21].get())); t12.d[22].set(t14);  };
        if (self.g_S_6401.r().d[22].get() > 62.8318) {
            { let t15 = self.g_S_6401.get(); let t16 = t15.d[22].get(); let t17 = (t16 - 62.8318); t15.d[22].set(t17);  };
        }
        w_2_10430 = (if ((inn_7343 != 0) && (self.g_S_6401.r().d[21].get() > 0.5)) { (self.g_FN_6525.dg(pg_7337) * m::min(1.0, (0.35 + (m::max(self.g_S_6401.r().d[34].get(), self.g_S_6401.r().d[19].get()) / 5.0)))) } else { 0.0 });;
        if (first_7338 && (self.g_S_6401.r().d[34].get() > 1.0)) {
            self.g_S_6401.r().d[15].set(self.g_FN_6525.dg(pg_7337));;
            i_7347 = 0;;
            'l1: while (i_7347 < 35) {
                self.g_S_6401.r().eh_.r().set(i_7347, self.g_S_6401.r().d[15].get());;
                i_7347 = i_7347 + 1;
            }
        } else {
            { let t18 = self.g_S_6401.get(); let t19 = t18.d[15].get(); let t20 = (t19 + self.f_clamp_936_2((w_2_10430 - self.g_S_6401.r().d[15].get()), ((-self.g_dt_6403.get()) / 0.5), (self.g_dt_6403.get() / 0.6))); t18.d[15].set(t20);  };
        }
        { let t21 = self.g_S_6401.get(); let t22 = t21.d[27].get(); let t23 = (t22 + self.g_dt_6403.get()); t21.d[27].set(t23);  };
        'l2: while (self.g_S_6401.r().d[27].get() >= 0.05) {
            { let t24 = self.g_S_6401.get(); let t25 = t24.d[27].get(); let t26 = (t25 - 0.05); t24.d[27].set(t26);  };
            i_3_10432 = 34;;
            'l3: while (i_3_10432 > 0) {
                self.g_S_6401.r().eh_.r().set(i_3_10432, self.g_S_6401.r().eh_.r().get((i_3_10432 - 1)));;
                i_3_10432 = i_3_10432 - 1;
            }
            self.g_S_6401.r().eh_.r().set(0, self.g_S_6401.r().d[15].get());;
        }
    }

    fn f_X0_988_1(&self, o_6932: i64) -> i64 {
        let mut x_6933: i64 = 0;
        x_6933 = i64f(m::round(self.f_wrap_951_1(((o_6932 as f64) - self.g_V_6419.get()), 1200)));
        return (if (x_6933 > (1200 - 260)) { (x_6933 - 1200) } else { x_6933 });
    }

    fn f_step_1032(&self, c_7307: &R<S8>, pg_7308: Sym, hr_7309: f64, first_7310: bool) {
        let l_g_WW_6467 = self.g_WW_6467.sl();
        let mut i_7311: i64 = 0;
        let mut n_7312: Sym = Sym(0);
        let mut q_7313: f64 = f64::NAN;
        let mut k_7314: f64 = f64::NAN;
        let mut sum_7316: f64 = f64::NAN;
        let mut sf_7317: R<S17> = <R<S17>>::u();
        let mut q_2_10394: f64 = f64::NAN;
        let mut q_3_10395: f64 = f64::NAN;
        let mut q_4_10396: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10397: i64 = 0;
        let mut q_6_10398: f64 = f64::NAN;
        let mut q_7_10399: f64 = f64::NAN;
        let mut q_8_10400: i64 = 0;
        let mut q_9_10401: f64 = f64::NAN;
        let mut q_10_10402: f64 = f64::NAN;
        let mut q_11_10403: f64 = f64::NAN;
        let mut i_2_10404: i64 = 0;
        let mut i_3_10405: i64 = 0;
        let mut i_4_10406: i64 = 0;
        let mut i_5_10407: i64 = 0;
        let mut i_6_10408: i64 = 0;
        let mut i_7_10409: i64 = 0;
        let mut i_8_10410: i64 = 0;
        let mut n_3_10412: Sym = Sym(0);
        let mut n_4_10413: Sym = Sym(0);
        let mut k_2_10414: f64 = f64::NAN;
        if first_7310 {
            self.g_S_6401.set({ let t0 = c_7307.st_.get(); let t1 = self.f_mk_1030(pg_7308, hr_7309); t0.jds3_.set(t1.clone()); t1 });;
        }
        if (self.g_S_6401.r().pg_.get() != pg_7308) {
            if ((re_test("rain|downpour|hail|sleet", &self.st.str(self.g_S_6401.r().pg_.get())) && (self.g_S_6401.r().d[1].get() > 6.0)) && ((pg_7308 == Sym(136)) || (pg_7308 == Sym(138)))) {
                self.g_S_6401.r().d[8].set(1.0);;
                self.g_S_6401.r().d[9].set(0.0);;
            } else {
                if ((pg_7308 != Sym(136)) && (pg_7308 != Sym(138))) {
                    self.g_S_6401.r().d[8].set(0.0);;
                }
            }
            self.g_S_6401.r().pg_.set(pg_7308);;
            self.g_S_6401.r().d[1].set(0.0);;
        }
        { let t2 = self.g_S_6401.get(); let t3 = t2.d[1].get(); let t4 = (t3 + self.g_dt_6403.get()); t2.d[1].set(t4);  };
        self.g_w1_6404.set(self.g_S_6401.r().w_.get());;
        self.g_pr_6405.set(self.g_S_6401.r().pr_.get());;
        q_7313 = (self.g_dt_6403.get() / 10.0);;
        sum_7316 = 1e-9;;
        i_7311 = 0;;
        'l1: while (i_7311 < 12) {
            n_7312 = self.g_PN_6393.get(i_7311);;
            self.g_w1_6404.r().ds(n_7312, (if (n_7312 == pg_7308) { m::min(1.0, (self.g_w1_6404.r().dg(n_7312) + q_7313)) } else { m::max(0.0, (self.g_w1_6404.r().dg(n_7312) - q_7313)) }));;
            sum_7316 = (sum_7316 + self.g_w1_6404.r().dg(n_7312));;
            i_7311 = i_7311 + 1;
        }
        i_2_10404 = 0;;
        'l2: while (i_2_10404 < 12) {
            { let t5 = self.g_w1_6404.get(); let t6 = self.g_PN_6393.get(i_2_10404); let t7 = t5.dg(t6); let t8 = (t7 / sum_7316); t5.ds(t6, t8);  };
            i_2_10404 = i_2_10404 + 1;
        }
        i_3_10405 = 0;;
        'l3: while (i_3_10405 < 12) {
            n_3_10412 = self.g_PN_6393.get(i_3_10405);;
            self.g_pr_6405.r().ds(n_3_10412, (if (n_3_10412 == pg_7308) { (if (self.g_S_6401.r().d[1].get() > 3.2) { m::min(1.0, (self.g_pr_6405.r().dg(n_3_10412) + (self.g_dt_6403.get() / 8.0))) } else { self.g_pr_6405.r().dg(n_3_10412) }) } else { m::max(0.0, (self.g_pr_6405.r().dg(n_3_10412) - (self.g_dt_6403.get() / 6.0))) }));;
            i_3_10405 = i_3_10405 + 1;
        }
        i_4_10406 = 0;;
        'l4: while (i_4_10406 < 3) {
            { let t9 = (self.g_S_6401.r().h_.get()); let t10 = i_4_10406; let t11 = self.f_clamp_936_0((self.g_S_6401.r().h_.r().get(i_4_10406) + ((if ((i_4_10406 as f64) == hr_7309) { self.g_dt_6403.get() } else { (-self.g_dt_6403.get()) }) / 9.0)), 0, 1); t9.set(t10, t11); };
            i_4_10406 = i_4_10406 + 1;
        }
        q_2_10394 = ((self.g_S_6401.r().h_.r().get(0) + self.g_S_6401.r().h_.r().get(1)) + self.g_S_6401.r().h_.r().get(2));;
        self.g_D_6398.set(self.f_sm_948((self.g_S_6401.r().h_.r().get(0) / q_2_10394)));;
        self.g_U_6399.set(self.f_sm_948((self.g_S_6401.r().h_.r().get(1) / q_2_10394)));;
        self.g_N_6400.set(self.f_sm_948((self.g_S_6401.r().h_.r().get(2) / q_2_10394)));;
        q_3_10395 = ((self.g_D_6398.get() + self.g_U_6399.get()) + self.g_N_6400.get());;
        self.g_D_6398.set((self.g_D_6398.get() / q_3_10395));;
        self.g_U_6399.set((self.g_U_6399.get() / q_3_10395));;
        self.g_N_6400.set((self.g_N_6400.get() / q_3_10395));;
        self.g_wet_6421.set(self.f_go_1031_0(Sym(143), { let t12 = ({ let t13: f64 = 1.0; let t14: f64 = 1.0; let t15: f64 = 0.6; let t16: f64 = 0.08; R::new(S23 { d: [Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16)], x: Default::default() }) }).dg(pg_7308); if tr(t12) { t12 } else { 0.0 } }, (1.0 / 11.0), (1.0 / 13.0), 4, first_7310));;
        self.g_slu_6422.set(self.f_go_1031_1(Sym(144), (if (pg_7308 == Sym(145)) { 1 } else { 0 }), (1.0 / 11.0), (1.0 / 11.0), 5, first_7310));;
        self.g_fld_6423.set(self.f_go_1031_1(Sym(146), (if (pg_7308 == Sym(147)) { 1 } else { 0 }), (1.0 / 12.0), (1.0 / 12.0), 5, first_7310));;
        self.g_deep_6424.set(self.f_go_1031_0(Sym(148), (if (pg_7308 == Sym(135)) { 1.0 } else { (if (pg_7308 == Sym(134)) { 0.7 } else { 0.0 }) }), (1.0 / 14.0), (1.0 / 12.0), 5, first_7310));;
        self.g_cap_6425.set(self.f_go_1031_0(Sym(149), self.g_CPN_6528.dg(pg_7308), (1.0 / 16.0), (1.0 / 14.0), 4, first_7310));;
        let _ = self.f_go_1031_1(Sym(150), (if (pg_7308 == Sym(141)) { 1 } else { 0 }), 0.1, (1.0 / 12.0), 5, first_7310);
        let _ = self.f_go_1031_0(Sym(151), self.g_DS_6523.dg(pg_7308), 0.7, 1.5, 4, first_7310);
        let _ = self.f_go_1031_1(Sym(152), (if ((pg_7308 == Sym(133)) || (pg_7308 == Sym(147))) { 1 } else { 0 }), (1.0 / 13.0), (1.0 / 13.0), 4, first_7310);
        let _ = self.f_go_1031_0(Sym(153), self.g_RSN_6526.dg(pg_7308), 0.3, 0.35, 5, first_7310);
        self.g_WD_6414.set(self.f_mixw_956(1033));;
        self.g_HZ_6410.set(self.f_mixw_956(1034));;
        self.g_SUN_6412.set(self.f_mixw_956(1035));;
        self.g_MOON_6413.set(self.f_mixw_956(1036));;
        self.g_SK_6406.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7322: f64 = b0_;         return self.f_mixc_957(&{ let m_7322 = m_7322.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<Arr<f64>> { { let mut e_7323: R<S21> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7323.s_.r().at(0).getf(m_7322), e_7323.s_.r().at(1).getf(m_7322), e_7323.s_.r().at(2).getf(m_7322)]);
 } }); FnV::of(r_) });
 }));;
        self.g_AMB_6407.set(self.f_mixc_957(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<Arr<f64>> { { let mut e_7324: R<S21> = a0_.clone();         return e_7324.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6408.set(self.f_mixc_957(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<Arr<f64>> { { let mut e_7325: R<S21> = a0_.clone();         return e_7325.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6409.set(1e-9);;
        i_5_10407 = 0;;
        'l5: while (i_5_10407 < 12) {
            q_4_10396 = (self.g_SC_6392.dg(self.g_PN_6393.get(i_5_10407))).l_.get();;
            self.g_LMP_6409.set((self.g_LMP_6409.get() + (self.g_w1_6404.r().dg(self.g_PN_6393.get(i_5_10407)) * (((q_4_10396[0] * self.g_D_6398.get()) + (q_4_10396[1] * self.g_U_6399.get())) + (q_4_10396[2] * self.g_N_6400.get())))));;
            i_5_10407 = i_5_10407 + 1;
        }
        self.g_HZC_6411.set(self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.6));;
        self.g_LC_6415.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6416.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6417.set((if (self.g_N_6400.get() > 0.5) { (if (self.g_w1_6404.r().d[0].get() > 0.5) { self.f_C_1(&Arr::of(vec![160.0, 240.0, 208.0])) } else { self.f_C_1(&Arr::of(vec![212.0, 228.0, 255.0])) }) } else { self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6418.set(m::max(m::max(((self.g_U_6399.get() * self.g_SUN_6412.get()) * 0.9), ((self.g_N_6400.get() * self.g_MOON_6413.get()) * 0.6)), ((self.g_N_6400.get() * self.g_w1_6404.r().d[0].get()) * 0.5)));;
        k_7314 = ((((self.g_U_6399.get() * self.g_SUN_6412.get()) * 0.75) + ((self.g_N_6400.get() * self.g_MOON_6413.get()) * 0.3)) + ((self.g_N_6400.get() * self.g_w1_6404.r().d[0].get()) * 0.24));;
        self.g_WCL_6468.set((if (self.g_N_6400.get() > self.g_U_6399.get()) { (if (self.g_w1_6404.r().d[0].get() > 0.5) { Arr::<f64>::of(vec![120.0, 236.0, 190.0, k_7314]) } else { Arr::<f64>::of(vec![214.0, 230.0, 255.0, k_7314]) }) } else { (self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 208.0, 176.0]), 0.35)).concat(&Arr::of(vec![k_7314])) }));;
        q_5_10397 = (if (self.g_N_6400.get() > self.g_U_6399.get()) { (if (self.g_w1_6404.r().d[0].get() > 0.5) { 80 } else { 66 }) } else { 13 });;
        i_6_10408 = 0;;
        'l6: while (i_6_10408 < 128) {
            k_2_10414 = (((i_6_10408 - q_5_10397) as f64) / ((if (self.g_N_6400.get() > self.g_U_6399.get()) { 44 } else { 32 }) as f64));;
            l_g_WW_6467.set(i_6_10408, (0.22 + (0.78 * m::exp(((-k_2_10414) * k_2_10414)))));;
            i_6_10408 = i_6_10408 + 1;
        }
        if (pg_7308 == Sym(154)) {
            { let t17 = self.g_S_6401.get(); let t18 = t17.d[10].get(); let t19 = (t18 - self.g_dt_6403.get()); t17.d[10].set(t19);  };
            if (self.g_S_6401.r().d[10].get() <= 0.0) {
                { let t20 = self.g_S_6401.get(); let t21 = t20.d[12].get(); let n_ = t21 + 1.0; t20.d[12].set(n_);  };
                self.g_S_6401.r().d[10].set(vgf(&([6.4, 5.3, 7.6, 5.1, 6.2]), (self.g_S_6401.r().d[12].get() % 5.0)));;
                self.g_S_6401.r().d[11].set(0.95);;
            }
        }
        self.g_S_6401.r().d[11].set(m::max(0.0, (self.g_S_6401.r().d[11].get() - self.g_dt_6403.get())));;
        q_6_10398 = (if (self.g_S_6401.r().d[11].get() > 0.6) { ((0.95 - self.g_S_6401.r().d[11].get()) / 0.35) } else { (self.g_S_6401.r().d[11].get() / 0.6) });;
        self.g_fl_6420.set(0.0);;
        sf_7317 = { let t22 = self.g_S_6401.r().sfr_.get(); if t22.some() { t22 } else { { let t23 = self.g_S_6401.get(); let t24 = self.f_make_595(&R::new(S27 { id_: Cell::new(Sym(155)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(39.0), top_: Cell::new(2.0), base_: Cell::new(20.0), ground_: Cell::new(36.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(157)), free_: Cell::new([40.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(156)) })); t23.sfr_.set(t24.clone()); t24 } } };
        let _ = self.f_step_599(&sf_7317, self.g_w1_6404.r().d[1].get(), self.g_t_6402.get());
        self.g_fl_6420.set(m::max(self.g_fl_6420.get(), sf_7317.flash_.get()));;
        if (self.g_fl_6420.get() > 0.02) {
            { let t25 = self.g_SK_6406.get(); let t26 = self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6420.get() * 0.35)); t25.set(2, t26); };
            { let t27 = self.g_SK_6406.get(); let t28 = self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6420.get() * 0.12)); t27.set(1, t28); };
            self.g_RIA_6418.set(m::max(self.g_RIA_6418.get(), self.g_fl_6420.get()));;
            self.g_RIM_6417.set(self.f_C_1(&Arr::of(vec![255.0, 250.0, 240.0])));;
            i_7_10409 = 0;;
            'l7: while (i_7_10409 < 3) {
                self.g_AMB_6407.r().set(i_7_10409, m::min(255.0, (self.g_AMB_6407.r().get(i_7_10409) + (26.0 * self.g_fl_6420.get()))));;
                i_7_10409 = i_7_10409 + 1;
            }
        }
        self.f_drive_1041(pg_7308, hr_7309, first_7310);
        self.f_plough_1042(pg_7308, first_7310);
        if (self.g_S_6401.r().d[32].get() >= 0.0) {
            { let t29 = self.g_S_6401.get(); let t30 = t29.d[32].get(); let t31 = (t30 + self.g_dt_6403.get()); t29.d[32].set(t31);  };
            if (self.g_S_6401.r().d[32].get() > 12.0) {
                self.g_S_6401.r().d[32].set(-22.0);;
            }
        } else {
            { let t32 = self.g_S_6401.get(); let t33 = t32.d[32].get(); let t34 = (t33 + self.g_dt_6403.get()); t32.d[32].set(t34);  };
            if (self.g_S_6401.r().d[32].get() >= 0.0) {
                self.g_S_6401.r().d[32].set(-1.0);;
                if ((self.g_HZ_6410.get() < 0.3) && !re_test("rain|downpour|sleet|storm", &self.st.str(pg_7308))) {
                    i_8_10410 = 0;;
                    'l8: while (i_8_10410 < 7) {
                        q_7_10399 = self.f_wrap_951_1((self.g_PEAK_6457.at(i_8_10410)[0] - (i64f(m::floor(self.f_wrap_951_1((self.g_S_6401.r().d[3].get() * 0.1), 288))) as f64)), 288);;
                        if ((q_7_10399 > ((288 - 9) as f64)) || (q_7_10399 < 13.0)) {
                            self.g_S_6401.r().d[33].set((i_8_10410 as f64));;
                            self.g_S_6401.r().d[32].set(0.0);;
                        }
                        i_8_10410 = i_8_10410 + 1;
                    }
                }
            }
        }
        q_8_10400 = self.f_X0_988_1(505);;
        if ((q_8_10400 > (128 + 40)) || (q_8_10400 < (-50))) {
            self.g_S_6401.r().d[42].set(((if (re_test("clear|partly|cloudy|lightning", &self.st.str(pg_7308)) && ((i64f(m::floor((self.g_S_6401.r().d[4].get() / 1200.0))) % 2) == 0)) { 1 } else { 0 }) as f64));;
        }
        let t35 = self.g_CX_6435.clone();
        'l9: for k_ in t35.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(142), Sym(134), Sym(141)]) {
            let on_ = match k_ { _ => !t35.dg(k_).is_nan() };
            if !on_ { continue; }
            n_4_10413 = k_;
            'c9: {
                q_9_10401 = self.g_S_6401.r().m_.r().get((n_4_10413.0 as f64));;
                if (((n_4_10413 == Sym(142)) || (n_4_10413 == Sym(134))) || (n_4_10413 == Sym(141))) {
                    break 'c9;
                }
                if (self.st.replace(n_4_10413, "2", "") == pg_7308) {
                    if (q_9_10401 > 131.0) {
                        q_9_10401 = { let t36 = (self.g_S_6401.r().m_.get()); let t37 = n_4_10413; let t38 = 133.0; t36.set((t37.0 as f64), t38); t38 };;
                    }
                    { let t39 = (self.g_S_6401.r().m_.get()); let t40 = n_4_10413; let t41 = (q_9_10401 + self.f_clamp_936_2(((self.g_CX_6435.dg(n_4_10413) + (4.0 * m::sin(((self.g_t_6402.get() * 0.06) + self.g_CX_6435.dg(n_4_10413))))) - q_9_10401), (-13.0 * self.g_dt_6403.get()), (13.0 * self.g_dt_6403.get()))); t39.set((t40.0 as f64), t41); };
                } else {
                    if (q_9_10401 < 134.0) {
                        self.g_S_6401.r().m_.r().set((n_4_10413.0 as f64), (if (q_9_10401 > -66.0) { (q_9_10401 - (13.0 * self.g_dt_6403.get())) } else { 134.0 }));;
                    }
                }
            }
        }
        { let t42 = self.g_S_6401.get(); let t43 = t42.d[13].get(); let t44 = (t43 + ((self.g_S_6401.r().d[5].get() + 7.0) * self.g_dt_6403.get())); t42.d[13].set(t44);  };
        if (self.g_S_6401.r().d[13].get() >= 118.0) {
            { let t45 = self.g_S_6401.get(); let t46 = t45.d[13].get(); let t47 = (t46 - 118.0); t45.d[13].set(t47);  };
        }
        { let t48 = self.g_S_6401.get(); let t49 = t48.d[9].get(); let t50 = (t49 + self.g_dt_6403.get()); t48.d[9].set(t50);  };
        q_10_10402 = { let t51 = { let t52 = { let t53 = self.g_S_6401.r().d[8].get(); if tr(t53) { ((self.g_S_6401.r().d[9].get() > 9.0) as i64 as f64) } else { t53 } }; if tr(t52) { ((self.g_S_6401.r().d[9].get() < 85.0) as i64 as f64) } else { t52 } }; if tr(t51) { ((hr_7309 == 0.0) as i64 as f64) } else { t51 } };;
        { let t54 = self.g_S_6401.get(); let t55 = self.f_clamp_936_2((self.g_S_6401.r().d[7].get() + (if tr(q_10_10402) { (self.g_dt_6403.get() / 7.0) } else { ((-self.g_dt_6403.get()) / 10.0) })), 0.0, 1.0); t54.d[7].set(t55); };
        q_11_10403 = { let t56 = { let t57 = self.g_S_6401.r().d[8].get(); if tr(t57) { ((self.g_S_6401.r().d[9].get() < 95.0) as i64 as f64) } else { t57 } }; if tr(t56) { ((hr_7309 == 0.0) as i64 as f64) } else { t56 } };;
        { let t58 = self.g_S_6401.get(); let t59 = self.f_clamp_936_2((self.g_S_6401.r().d[43].get() + (if tr(q_11_10403) { ((-self.g_dt_6403.get()) / 3.0) } else { (self.g_dt_6403.get() / 6.0) })), 0.0, 1.0); t58.d[43].set(t59); };
        self.g_RBO_6427.set((1.0 - self.g_S_6401.r().d[43].get()));;
    }

    fn f_R_959(&self, col_6663: &Arr<f64>, L_6664: f64) -> Arr<f64> {
        let mut k_6665: i64 = 0;
        let mut m_6666: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6667: Arr<f64> = <Arr<f64>>::u();
        let mut l_6668: f64 = f64::NAN;
        let mut e_2_10007: Arr<f64> = <Arr<f64>>::u();
        k_6665 = (if tr(L_6664) { i64f(m::round((L_6664 * 8.0))) } else { 0 });
        m_6666 = { let t0 = self.g_RC_6416.r().get((k_6665 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6416.get(); let t2 = k_6665; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6667 = m_6666.get(ckey(&col_6663.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6667.clone().some() {
            return e_6667.clone();
        }
        e_2_10007 = self.f_C_1(&col_6663);;
        l_6668 = (((k_6665 as f64) / 8.0) * self.g_LMP_6409.get());
        return { let t4 = col_6663.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, ((e_2_10007.get(0) * ((self.g_DAMB_6408.r().get(0) / 255.0) + (0.5 * l_6668))) + 1e-7)), m::min(255.0, ((e_2_10007.get(1) * ((self.g_DAMB_6408.r().get(1) / 255.0) + (0.36 * l_6668))) + 1e-7)), m::min(255.0, ((e_2_10007.get(2) * ((self.g_DAMB_6408.r().get(2) / 255.0) + (0.14 * l_6668))) + 1e-7))]); m_6666.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_A_958(&self, col_6658: &Arr<f64>, z_6659: f64) -> Arr<f64> {
        let mut k_6660: f64 = f64::NAN;
        let mut m_6661: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6662: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10006: Arr<f64> = <Arr<f64>>::u();
        k_6660 = { let t0 = z_6659; if tr(t0) { t0 } else { 0.0 } };
        m_6661 = { let t1 = self.g_LC_6415.r().get(k_6660); if t1.some() { t1 } else { { let t2 = self.g_LC_6415.get(); let t3 = k_6660; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6662 = m_6661.get(ckey(&col_6658.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6662.clone().some() {
            return e_6662.clone();
        }
        e_2_10006 = self.f_C_1(&col_6658);;
        return { let t5 = col_6658.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10006.get(0) * self.g_AMB_6407.r().get(0)) / 255.0), ((e_2_10006.get(1) * self.g_AMB_6407.r().get(1)) / 255.0), ((e_2_10006.get(2) * self.g_AMB_6407.r().get(2)) / 255.0)]), &self.g_HZC_6411.get(), self.f_clamp_936_2(((self.g_HZ_6410.get() * (0.55 + (0.45 * k_6660))) + (k_6660 * 0.3)), 0.0, 0.95)); m_6661.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_tones_1043(&self) {
        let mut l_7348: Arr<f64> = <Arr<f64>>::u();
        let mut i_7349: i64 = 0;
        let mut k_7350: f64 = f64::NAN;
        let mut a_7351: Arr<f64> = <Arr<f64>>::u();
        let mut b_7352: Arr<f64> = <Arr<f64>>::u();
        let mut d_7353: Arr<f64> = <Arr<f64>>::u();
        let mut e_7354: Arr<f64> = <Arr<f64>>::u();
        let mut s_7355: f64 = f64::NAN;
        let mut m_7356: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10434: Arr<f64> = <Arr<f64>>::u();
        l_7348 = self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        k_7350 = ((0.3 * self.g_U_6399.get()) * self.g_SUN_6412.get());
        a_7351 = self.f_mix_939(&l_7348, &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), (k_7350 + (0.25 * self.g_N_6400.get())));
        b_7352 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![223.0, 233.0, 250.0]), f64::NAN), &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.6), k_7350);
        d_7353 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![185.0, 203.0, 238.0]), f64::NAN), &self.g_SK_6406.r().get(1), 0.25);
        e_7354 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![207.0, 220.0, 244.0]), f64::NAN), &self.g_SK_6406.r().get(1), 0.35);
        s_7355 = (0.5 * self.g_w1_6404.r().d[2].get());
        m_7356 = self.f_R_959(&Arr::of(vec![124.0, 128.0, 160.0]), f64::NAN);
        self.g_FT3_6495.set(Arr::<Arr<f64>>::of(vec![a_7351.clone(), b_7352.clone(), d_7353.clone(), e_7354.clone()]));;
        self.g_TS_6489.set(Arr::<Arr<f64>>::of(vec![a_7351.clone(), b_7352.clone(), d_7353.clone(), self.f_mix_939(&d_7353, &self.f_R_959(&Arr::of(vec![124.0, 140.0, 188.0]), f64::NAN), 0.45)]));;
        if (s_7355 > 0.02) {
            i_7349 = 0;;
            'l1: while (i_7349 < 4) {
                { let t0 = self.g_TS_6489.get(); let t1 = i_7349; let t2 = self.f_mix_939(&self.g_TS_6489.r().get(i_7349), &m_7356, (s_7355 * (0.7 + (0.2 * (i_7349 as f64))))); t0.set(t1, t2); };
                i_7349 = i_7349 + 1;
            }
        }
        if (self.g_wet_6421.get() > 0.05) {
            self.g_FT3_6495.set(Arr::<Arr<f64>>::of(vec![a_7351.clone(), self.f_mix_939(&b_7352, &self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), (self.g_wet_6421.get() * 0.6)), self.f_mix_939(&d_7353, &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(0), 0.35), (self.g_wet_6421.get() * 0.6)), self.f_mix_939(&e_7354, &self.g_SK_6406.r().get(1), (self.g_wet_6421.get() * 0.5))]));;
            if (self.g_slu_6422.get() > 0.05) {
                i_3_10434 = self.f_A_958(&Arr::of(vec![108.0, 124.0, 148.0]), f64::NAN);;
                self.g_FT3_6495.set(Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_FT3_6495.r().get(0), &i_3_10434, (0.05 * self.g_slu_6422.get())), self.f_mix_939(&self.g_FT3_6495.r().get(1), &i_3_10434, (0.3 * self.g_slu_6422.get())), self.f_mix_939(&self.g_FT3_6495.r().get(2), &i_3_10434, (0.75 * self.g_slu_6422.get())), self.f_mix_939(&self.g_FT3_6495.r().get(3), &i_3_10434, (0.6 * self.g_slu_6422.get()))]));;
            }
        }
    }

    fn f_rect_941_0(&self, x_6547: i64, y_6548: i64, w_6549: i64, h_6550: i64, c_6551: &Arr<f64>, a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551.clone();
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = (x_6547 + self.g_OX_6359.get());
        y0_6554 = y_6548;
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551.get(0);
        g_6561 = c_6551.get(1);
        b_6562 = c_6551.get(2);
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6568: i64, y_6569: i64, w_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        self.f_rect_941_0(x_6568, y_6569, w_6570, 1, &c_6571, a_6572);
    }

    fn f_px_942_0(&self, x_6563: i64, y_6564: i64, c_6565: [f64; 3], a_6566: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6565 = c_6565;
        let mut p_6567: i64 = 0;
        let mut x_2_9976: i64 = 0;
        let mut y_2_9977: i64 = 0;
        x_2_9976 = (x_6563 + self.g_OX_6359.get());;
        y_2_9977 = y_6564;;
        if ((((x_2_9976 < 0) || (x_2_9976 >= 128)) || (y_2_9977 < 0)) || (y_2_9977 >= 64)) {
            return;
        }
        p_6567 = (((y_2_9977 * 128) + x_2_9976) * 3);
        if (a_6566.is_nan() || (a_6566 >= 1.0)) {
            l_g_fb_5.set(p_6567, c_6565[0]);;
            l_g_fb_5.set((p_6567 + 1), c_6565[1]);;
            l_g_fb_5.set((p_6567 + 2), c_6565[2]);;
        } else {
            if (a_6566 > 0.0) {
                { let t0 = p_6567; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6565[0] - (l_g_fb_5.geti(p_6567) as f64)) * a_6566)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6567 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6565[1] - (l_g_fb_5.geti((p_6567 + 1)) as f64)) * a_6566)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6567 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6565[2] - (l_g_fb_5.geti((p_6567 + 2)) as f64)) * a_6566)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_lerp_937_1(&self, a_6538: i64, b_6539: i64, t_6540: f64) -> f64 {
        return ((a_6538 as f64) + (((b_6539 - a_6538) as f64) * t_6540));
    }

    fn f_glow_947_0(&self, cx_6595: i64, cy_6596: i64, r_6597: i64, col_6598: &Arr<f64>, a_6599: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6600: i64 = 0;
        let mut j_6601: i64 = 0;
        let mut d_6602: i64 = 0;
        let mut x_6603: i64 = 0;
        let mut y_6604: i64 = 0;
        let mut p_6605: i64 = 0;
        let mut r2_6606: i64 = 0;
        let mut cx_2_9983: i64 = 0;
        let mut cy_2_9984: i64 = 0;
        let mut col_2_9985: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9989: f64 = f64::NAN;
        if (a_6599 < 0.02) {
            return;
        }
        col_2_9985 = self.f_C_1(&col_6598);;
        cx_2_9983 = (cx_6595 + self.g_OX_6359.get());;
        cy_2_9984 = cy_6596;;
        r2_6606 = (r_6597 * r_6597);
        j_6601 = (-r_6597);;
        'l1: while (j_6601 <= r_6597) {
            'c1: {
                y_6604 = (cy_2_9984 + j_6601);;
                if ((y_6604 < 0) || (y_6604 >= 64)) {
                    break 'c1;
                }
                i_6600 = (-r_6597);;
                'l2: while (i_6600 <= r_6597) {
                    'c2: {
                        x_6603 = (cx_2_9983 + i_6600);;
                        d_6602 = ((i_6600 * i_6600) + (j_6601 * j_6601));;
                        if (((d_6602 > r2_6606) || (x_6603 < 0)) || (x_6603 >= 128)) {
                            break 'c2;
                        }
                        d_2_9989 = (a_6599 * (1.0 - (m::sqrt((d_6602 as f64)) / (r_6597 as f64))));;
                        p_6605 = (((y_6604 * 128) + x_6603) * 3);;
                        l_g_fb_5.set(p_6605, m::min(255.0, ((l_g_fb_5.geti(p_6605) as f64) + (col_2_9985.get(0) * d_2_9989))));;
                        l_g_fb_5.set((p_6605 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6605 + 1)) as f64) + (col_2_9985.get(1) * d_2_9989))));;
                        l_g_fb_5.set((p_6605 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6605 + 2)) as f64) + (col_2_9985.get(2) * d_2_9989))));;
                    }
                    i_6600 = i_6600 + 1;
                }
            }
            j_6601 = j_6601 + 1;
        }
    }

    fn f_disc_945_0(&self, cx_6578: i64, cy_6579: i64, r_6580: i64, c_6581: &Arr<f64>, a_6582: f64) {
        let mut rr_6583: f64 = f64::NAN;
        let mut j_6584: i64 = 0;
        let mut i_6585: i64 = 0;
        rr_6583 = (((r_6580 * r_6580) as f64) + ((r_6580 as f64) * 0.6));
        j_6584 = (-r_6580);;
        'l1: while (j_6584 <= r_6580) {
            i_6585 = r_6580;;
            'l2: while ((((i_6585 * i_6585) + (j_6584 * j_6584)) as f64) > rr_6583) {
                i_6585 = i_6585 - 1;
            }
            self.f_rect_941_0((cx_6578 - i_6585), (cy_6579 + j_6584), ((i_6585 * 2) + 1), 1, &c_6581, a_6582);
            j_6584 = j_6584 + 1;
        }
    }

    fn f_rect_941_1(&self, x_6547: i64, y_6548: i64, w_6549: i64, h_6550: i64, c_6551: [f64; 3], a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551;
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = (x_6547 + self.g_OX_6359.get());
        y0_6554 = y_6548;
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551[0];
        g_6561 = c_6551[1];
        b_6562 = c_6551[2];
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_aurora_981(&self, a_6828: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut b_6829: i64 = 0;
        let mut x_6830: i64 = 0;
        let mut y_6831: i64 = 0;
        let mut h_6832: f64 = f64::NAN;
        let mut p_6833: i64 = 0;
        let mut k_6834: f64 = f64::NAN;
        let mut q_6835: f64 = f64::NAN;
        let mut u_6836: f64 = f64::NAN;
        let mut g_6837: f64 = f64::NAN;
        let mut st_6838: f64 = f64::NAN;
        let mut g_2_10125: i64 = 0;
        b_6829 = 0;;
        'l1: while (b_6829 < 2) {
            x_6830 = 0;;
            'l2: while (x_6830 < 128) {
                u_6836 = ((x_6830 as f64) / 128.0);;
                g_6837 = ((((if (b_6829 != 0) { 17 } else { 27 }) as f64) + (5.0 * m::sin((((u_6836 * 4.1) + (self.g_t_6402.get() * 0.07)) + ((b_6829 * 2) as f64))))) + (2.4 * m::sin((((u_6836 * 9.3) - (self.g_t_6402.get() * 0.11)) + (b_6829 as f64)))));;
                st_6838 = ((((a_6828 * (if (b_6829 != 0) { 0.6 } else { 1.0 })) * (0.3 + (0.7 * self.f_n1_949_0(((((x_6830 as f64) / 31.0) + (self.g_t_6402.get() * 0.045)) + ((b_6829 * 7) as f64)), 91)))) * (0.75 + (0.35 * self.f_n1_949_0((((x_6830 as f64) / 12.0) - (self.g_t_6402.get() * 0.09)), (93 + b_6829))))) * (if (x_6830 < 58) { (0.55 + ((0.45 * (x_6830 as f64)) / 58.0)) } else { 1.0 }));;
                h_6832 = (13.0 + (9.0 * self.f_n1_949_0((((x_6830 as f64) / 24.0) - (self.g_t_6402.get() * 0.05)), (95 + b_6829))));;
                g_2_10125 = i64f(m::round(g_6837));;
                y_6831 = 0;;
                'l3: while ((y_6831 as f64) < h_6832) {
                    'c3: {
                        if (((g_2_10125 - y_6831) < 0) || ((g_2_10125 - y_6831) > 36)) {
                            break 'c3;
                        }
                        q_6835 = ((y_6831 as f64) / h_6832);;
                        k_6834 = ((st_6838 * (if (y_6831 < 2) { (0.5 + (0.25 * (y_6831 as f64))) } else { m::pow((1.0 - q_6835), 1.3) })) * 0.8);;
                        p_6833 = ((((g_2_10125 - y_6831) * 128) + x_6830) * 3);;
                        l_g_fb_5.set(p_6833, m::min(255.0, ((l_g_fb_5.geti(p_6833) as f64) + ((if (q_6835 < 0.5) { (40.0 + (60.0 * q_6835)) } else { (70.0 + (100.0 * (q_6835 - 0.5))) }) * k_6834))));;
                        l_g_fb_5.set((p_6833 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6833 + 1)) as f64) + ((235.0 - (190.0 * q_6835)) * k_6834))));;
                        l_g_fb_5.set((p_6833 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6833 + 2)) as f64) + ((130.0 + (90.0 * q_6835)) * k_6834))));;
                    }
                    y_6831 = y_6831 + 1;
                }
                x_6830 = x_6830 + 1;
            }
            b_6829 = b_6829 + 1;
        }
    }

    fn f_cloud_976_0(&self, n_6779: Sym, x0_6780: i64, y0_6781: f64, T_6782: &Arr<Arr<f64>>, a_6783: i64, F_6784: u16) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_6785: R<S14> = <R<S14>>::u();
        let mut w_6786: f64 = f64::NAN;
        let mut h_6787: f64 = f64::NAN;
        let mut m_6788: Ta<u8> = <Ta<u8>>::u();
        let mut x_6789: i64 = 0;
        let mut y_6790: f64 = f64::NAN;
        let mut v_6791: i64 = 0;
        let mut c_6792: Arr<f64> = <Arr<f64>>::u();
        let mut p_6793: f64 = f64::NAN;
        let mut xa_6794: i64 = 0;
        let mut xb_6795: f64 = f64::NAN;
        let mut ya_6796: f64 = f64::NAN;
        let mut k_6797: i64 = 0;
        let mut k_2_10097: f64 = f64::NAN;
        o_6785 = self.g_CLD_6445.r().get((n_6779.0 as f64));
        w_6786 = o_6785.w_.get();
        h_6787 = o_6785.h_.get();
        m_6788 = o_6785.m_.get();
        xa_6794 = 0.max((-x0_6780));
        xb_6795 = m::min(w_6786, ((128 - x0_6780) as f64));
        ya_6796 = m::max(0.0, (-y0_6781));
        if (((xa_6794 as f64) >= xb_6795) || ((a_6783 as f64) < 0.02)) {
            return;
        }
        y_6790 = ya_6796;;
        'l1: while (y_6790 < h_6787) {
            x_6789 = xa_6794;;
            'l2: while ((x_6789 as f64) < xb_6795) {
                'c2: {
                    if !({ let a_ = m_6788.getif(((y_6790 * w_6786) + (x_6789 as f64))); v_6791 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6792 = T_6782.get((v_6791 - 1));;
                    p_6793 = (((((y0_6781 + y_6790) * 128.0) + (x0_6780 as f64)) + (x_6789 as f64)) * 3.0);;
                    k_6797 = a_6783;;
                    if F_6784.some() {
                        k_2_10097 = self.call4(F_6784, (x_6789 as f64), y_6790, (v_6791 as f64));;
                        l_g_fb_5.setf(p_6793, (c_6792.get(0) + ((255.0 - c_6792.get(0)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 1.0), (c_6792.get(1) + ((244.0 - c_6792.get(1)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 2.0), (c_6792.get(2) + ((210.0 - c_6792.get(2)) * k_2_10097)));;
                    } else {
                        { let t0 = p_6793; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6792.get(0) - (l_g_fb_5.getif(p_6793) as f64)) * (a_6783 as f64))); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_6793 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6792.get(1) - (l_g_fb_5.getif((p_6793 + 1.0)) as f64)) * (a_6783 as f64))); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_6793 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6792.get(2) - (l_g_fb_5.getif((p_6793 + 2.0)) as f64)) * (a_6783 as f64))); l_g_fb_5.setf(t6, t8);  };
                    }
                }
                x_6789 = x_6789 + 1;
            }
            y_6790 = y_6790 + 1.0;
        }
    }

    fn f_vl_944_0(&self, x_6573: i64, y_6574: i64, h_6575: i64, c_6576: &Arr<f64>, a_6577: f64) {
        self.f_rect_941_0(x_6573, y_6574, 1, h_6575, &c_6576, a_6577);
    }

    fn f_sheet_979(&self, n_6808: Sym, a_6809: f64, c_6810: &Arr<f64>, c2_6811: &Arr<f64>, amp_6812: f64, sk_6813: &Arr<f64>) {
        let mut p_6814: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6815: i64 = 0;
        let mut y_6816: i64 = 0;
        let mut u_6817: i64 = 0;
        let mut i_6818: i64 = 0;
        let mut q_6819: f64 = f64::NAN;
        let mut p_2_10102: f64 = f64::NAN;
        let mut x_2_10103: i64 = 0;
        let mut y_3_10105: f64 = f64::NAN;
        let mut u_3_10107: f64 = f64::NAN;
        p_6814 = self.g_EDG_6462.dg(n_6808);
        if (a_6809 < 0.02) {
            return;
        }
        x_6815 = 0;;
        'l1: while (x_6815 < 128) {
            'c1: {
                y_6816 = i64f(m::round((((self.f_poly_953_0(&p_6814, x_6815) + (amp_6812 * (self.f_n1_949_0((((x_6815 as f64) + (self.g_S_6401.r().d[6].get() * 1.4)) / 19.0), 31) - 0.5))) + (2.0 * (self.f_n1_949_0((((x_6815 as f64) + (self.g_S_6401.r().d[6].get() * 1.4)) / 4.0), 32) - 0.5))) - ((1.0 - self.f_sm_948(a_6809)) * 34.0))));;
                if (y_6816 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6815, 0, y_6816, &c_6810, f64::NAN);
                u_6817 = i64f(m::round((2.0 + (2.4 * self.f_n1_949_0((((x_6815 as f64) + self.g_S_6401.r().d[6].get()) / 21.0), 9)))));;
                self.f_vl_944_0(x_6815, (y_6816 - u_6817), u_6817, &c2_6811, f64::NAN);
            }
            x_6815 = x_6815 + 1;
        }
        i_6818 = 0;;
        'l2: while (i_6818 < 4) {
            u_3_10107 = (40.0 + (40.0 * self.f_hsh_938_0((((i_6818 * 3) as f64) + amp_6812))));;
            q_6819 = (self.f_wrap_951_1((((i_6818 * 61) as f64) + (self.g_S_6401.r().d[6].get() * (1.0 + self.f_hsh_938_1((i_6818 * 7))))), 220) - 86.0);;
            y_3_10105 = (2.0 + (self.f_hsh_938_0((((i_6818 as f64) * 5.3) + amp_6812)) * 13.0));;
            x_2_10103 = 0;;
            'l3: while ((x_2_10103 as f64) < u_3_10107) {
                p_2_10102 = ((2.6 * m::pow(m::sin((((x_2_10103 as f64) / u_3_10107) * 3.141592653589793)), 0.8)) * (0.4 + self.f_n1_949_1(((x_2_10103 as f64) / 8.0), ((i_6818 as f64) + amp_6812))));;
                if (p_2_10102 > 0.6) {
                    self.f_vl_944_0(i64f(m::round((q_6819 + (x_2_10103 as f64)))), i64f(m::round(y_3_10105)), i64f(m::round(p_2_10102)), &sk_6813, (0.5 * a_6809));
                }
                x_2_10103 = x_2_10103 + 1;
            }
            i_6818 = i_6818 + 1;
        }
    }

    fn f_cloud_976_1(&self, n_6779: Sym, x0_6780: f64, y0_6781: f64, T_6782: &Arr<Arr<f64>>, a_6783: f64, F_6784: u16) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_6785: R<S14> = <R<S14>>::u();
        let mut w_6786: f64 = f64::NAN;
        let mut h_6787: f64 = f64::NAN;
        let mut m_6788: Ta<u8> = <Ta<u8>>::u();
        let mut x_6789: f64 = f64::NAN;
        let mut y_6790: f64 = f64::NAN;
        let mut v_6791: i64 = 0;
        let mut c_6792: Arr<f64> = <Arr<f64>>::u();
        let mut p_6793: f64 = f64::NAN;
        let mut xa_6794: f64 = f64::NAN;
        let mut xb_6795: f64 = f64::NAN;
        let mut ya_6796: f64 = f64::NAN;
        let mut k_6797: f64 = f64::NAN;
        let mut k_2_10097: f64 = f64::NAN;
        o_6785 = self.g_CLD_6445.r().get((n_6779.0 as f64));
        w_6786 = o_6785.w_.get();
        h_6787 = o_6785.h_.get();
        m_6788 = o_6785.m_.get();
        xa_6794 = m::max(0.0, (-x0_6780));
        xb_6795 = m::min(w_6786, (128.0 - x0_6780));
        ya_6796 = m::max(0.0, (-y0_6781));
        if ((xa_6794 >= xb_6795) || (a_6783 < 0.02)) {
            return;
        }
        y_6790 = ya_6796;;
        'l1: while (y_6790 < h_6787) {
            x_6789 = xa_6794;;
            'l2: while (x_6789 < xb_6795) {
                'c2: {
                    if !({ let a_ = m_6788.getif(((y_6790 * w_6786) + x_6789)); v_6791 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6792 = T_6782.get((v_6791 - 1));;
                    p_6793 = (((((y0_6781 + y_6790) * 128.0) + x0_6780) + x_6789) * 3.0);;
                    k_6797 = a_6783;;
                    if F_6784.some() {
                        k_2_10097 = self.call5(F_6784, x_6789, y_6790, (v_6791 as f64));;
                        l_g_fb_5.setf(p_6793, (c_6792.get(0) + ((255.0 - c_6792.get(0)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 1.0), (c_6792.get(1) + ((244.0 - c_6792.get(1)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 2.0), (c_6792.get(2) + ((210.0 - c_6792.get(2)) * k_2_10097)));;
                    } else {
                        { let t0 = p_6793; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6792.get(0) - (l_g_fb_5.getif(p_6793) as f64)) * a_6783)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_6793 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6792.get(1) - (l_g_fb_5.getif((p_6793 + 1.0)) as f64)) * a_6783)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_6793 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6792.get(2) - (l_g_fb_5.getif((p_6793 + 2.0)) as f64)) * a_6783)); l_g_fb_5.setf(t6, t8);  };
                    }
                }
                x_6789 = x_6789 + 1.0;
            }
            y_6790 = y_6790 + 1.0;
        }
    }

    fn f_cloud_976_2(&self, n_6779: Sym, x0_6780: f64, y0_6781: f64, T_6782: &Arr<Arr<f64>>, a_6783: f64, F_6784: u16) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_6785: R<S14> = <R<S14>>::u();
        let mut w_6786: f64 = f64::NAN;
        let mut h_6787: f64 = f64::NAN;
        let mut m_6788: Ta<u8> = <Ta<u8>>::u();
        let mut x_6789: f64 = f64::NAN;
        let mut y_6790: f64 = f64::NAN;
        let mut v_6791: i64 = 0;
        let mut c_6792: Arr<f64> = <Arr<f64>>::u();
        let mut p_6793: f64 = f64::NAN;
        let mut xa_6794: f64 = f64::NAN;
        let mut xb_6795: f64 = f64::NAN;
        let mut ya_6796: f64 = f64::NAN;
        let mut k_6797: f64 = f64::NAN;
        let mut k_2_10097: f64 = f64::NAN;
        o_6785 = self.g_CLD_6445.r().get((n_6779.0 as f64));
        w_6786 = o_6785.w_.get();
        h_6787 = o_6785.h_.get();
        m_6788 = o_6785.m_.get();
        xa_6794 = m::max(0.0, (-x0_6780));
        xb_6795 = m::min(w_6786, (128.0 - x0_6780));
        ya_6796 = m::max(0.0, (-y0_6781));
        if ((xa_6794 >= xb_6795) || (a_6783 < 0.02)) {
            return;
        }
        y_6790 = ya_6796;;
        'l1: while (y_6790 < h_6787) {
            x_6789 = xa_6794;;
            'l2: while (x_6789 < xb_6795) {
                'c2: {
                    if !({ let a_ = m_6788.getif(((y_6790 * w_6786) + x_6789)); v_6791 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6792 = T_6782.get((v_6791 - 1));;
                    p_6793 = (((((y0_6781 + y_6790) * 128.0) + x0_6780) + x_6789) * 3.0);;
                    k_6797 = a_6783;;
                    if F_6784.some() {
                        k_2_10097 = self.call6(F_6784, x_6789, y_6790, (v_6791 as f64));;
                        l_g_fb_5.setf(p_6793, (c_6792.get(0) + ((255.0 - c_6792.get(0)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 1.0), (c_6792.get(1) + ((244.0 - c_6792.get(1)) * k_2_10097)));;
                        l_g_fb_5.setf((p_6793 + 2.0), (c_6792.get(2) + ((210.0 - c_6792.get(2)) * k_2_10097)));;
                    } else {
                        { let t0 = p_6793; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6792.get(0) - (l_g_fb_5.getif(p_6793) as f64)) * a_6783)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_6793 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6792.get(1) - (l_g_fb_5.getif((p_6793 + 1.0)) as f64)) * a_6783)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_6793 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6792.get(2) - (l_g_fb_5.getif((p_6793 + 2.0)) as f64)) * a_6783)); l_g_fb_5.setf(t6, t8);  };
                    }
                }
                x_6789 = x_6789 + 1.0;
            }
            y_6790 = y_6790 + 1.0;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S17>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8717: f64 = f64::NAN;
        let mut u_4_8719: f64 = f64::NAN;
        let mut n_2_8721: i64 = 0;
        let mut n_3_8722: i64 = 0;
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
                n_2_8721 = 0;;
                'l3: while (n_2_8721 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8721), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8721) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8721) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8721) * hw_3877[2])));;
                    n_2_8721 = n_2_8721 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8717 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8717)) + (self.f_lum_601(&b_3886) * u_2_8717)));;
                    n_3_8722 = 0;;
                    'l4: while (n_3_8722 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8722) * (1.0 - u_2_8717)) + (b_3886.get(n_3_8722) * u_2_8717)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8722); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8722))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8722 = n_3_8722 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8719 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8719)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8719)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8719)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S17>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S28> = <R<S28>>::u();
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
        let mut q_2_8704: f64 = f64::NAN;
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
                    q_2_8704 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8704) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8704 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8704 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8704 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8704) * a_3862) + (H_3849.getf((q_2_8704 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8704 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8704 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8704) * a_3862) + (U_3850.getf((q_2_8704 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8704 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8704 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S17>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S17>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S28> = <R<S28>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S17>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S17>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S28> = <R<S28>>::u();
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
        let mut lean_2_8740: f64 = f64::NAN;
        let mut run_2_8741: i64 = 0;
        let mut x_3_8743: i64 = 0;
        let mut k_3_8745: i64 = 0;
        let mut k_4_8746: f64 = f64::NAN;
        let mut k_5_8747: i64 = 0;
        let mut k_6_8748: i64 = 0;
        let mut k_7_8749: i64 = 0;
        let mut y0_3_8751: f64 = f64::NAN;
        let mut g_3_8753: f64 = f64::NAN;
        let mut n_3_8755: f64 = f64::NAN;
        let mut y_3_8758: f64 = f64::NAN;
        let mut y_4_8759: i64 = 0;
        let mut v_3_8761: f64 = f64::NAN;
        let mut v_4_8762: f64 = f64::NAN;
        let mut xx_2_8763: f64 = f64::NAN;
        let mut d_2_8764: i64 = 0;
        let mut i_3_8766: i64 = 0;
        let mut bn_3_8768: i64 = 0;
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
        x_3_8743 = best_3939;;
        k_3_8745 = (x_3_8743 - X_3915);;
        y0_3_8751 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8745) as f64));;
        g_3_8753 = self.f_gnd_603_0(&f_3914, x_3_8743);;
        f_3914.bx_.set((x_3_8743 as f64));;
        f_3914.by_.set(y0_3_8751);;
        n_3_8755 = (g_3_8753 - y0_3_8751);;
        lean_2_8740 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8761 = 0.0;;
        run_2_8741 = 0;;
        xx_3941 = (x_3_8743 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8758 = (y0_3_8751 - 3.0);;
        'l3: while (y_3_8758 < g_3_8753) {
            if ({ let o_ = run_2_8741; run_2_8741 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8743 as f64))) > (3.0 + (n_3_8755 * 0.2))) { (if (xx_3941 > (x_3_8743 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8746 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8761 = (((d_3928 as f64) * (if (k_4_8746 < 0.3) { 0.2 } else { (if (k_4_8746 < 0.65) { 0.5 } else { (if (k_4_8746 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8740);;
                run_2_8741 = (if ((v_3_8761 * v_3_8761) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8761), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8747 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8758, (if (y_3_8758 < y0_3_8751) { (0.35 + (0.2 * ((y_3_8758 - y0_3_8751) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8747 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8747 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8747) {
                    self.f_put_606(bn_3932, y_3_8758, (if (y_3_8758 < y0_3_8751) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8747 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8758, v_3_8761]);
            y_3_8758 = y_3_8758 + 1.0;
        }
        bn_3_8768 = (if (n_3_8755 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8766 = 0;;
        'l5: while (i_3_8766 < bn_3_8768) {
            'c5: {
                k_6_8748 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8766 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8768 as f64))) * n_3_8755))));;
                if (k_6_8748 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8748)[0];;
                by_3934 = S_3937.at(k_6_8748)[1];;
                d_2_8764 = (if ((i_3_8766 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8764 = (-d_2_8764);;
                }
                len_3935 = m::min(((g_3_8753 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8755)))) as f64));;
                v_4_8762 = ((d_2_8764 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8763 = (bx_3933 + (d_2_8764 as f64));;
                y_4_8759 = 1;;
                'l6: while ((y_4_8759 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8763)), (by_3934 + (y_4_8759 as f64)), (0.72 - ((0.5 * (y_4_8759 as f64)) / len_3935)), &f_3914);
                    k_7_8749 = i64f(m::round(xx_2_8763));;
                    xx_2_8763 = (xx_2_8763 + (v_4_8762 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8763)) - k_7_8749)).abs() > 1) && ((y_4_8759 as f64) < len_3935)) {
                        self.f_put_606((k_7_8749 + d_2_8764), (by_3934 + (y_4_8759 as f64)), (0.66 - ((0.5 * (y_4_8759 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8759 = y_4_8759 + 1;
                }
            }
            i_3_8766 = i_3_8766 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S17>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7393: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7393 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7393; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7393) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7393 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7393 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7393 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7393 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S17>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8776: f64 = f64::NAN;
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
                    q_2_8776 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8776)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8776)), (hb_3965 + ((246.0 - hb_3965) * q_2_8776)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S17>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S28> = <R<S28>>::u();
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
        let mut E_4005: R<S29> = <R<S29>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8778: f64 = f64::NAN;
        let mut R_2_8779: f64 = f64::NAN;
        let mut x_3_8782: f64 = f64::NAN;
        let mut x_4_8783: f64 = f64::NAN;
        let mut v_3_8785: f64 = f64::NAN;
        let mut v_4_8786: f64 = f64::NAN;
        let mut v_5_8787: f64 = f64::NAN;
        let mut v_6_8788: f64 = f64::NAN;
        let mut v_7_8789: f64 = f64::NAN;
        let mut v_8_8790: f64 = f64::NAN;
        let mut y_3_8792: f64 = f64::NAN;
        let mut y_4_8793: f64 = f64::NAN;
        let mut E_2_8795: R<S29> = <R<S29>>::u();
        let mut q_2_8796: f64 = f64::NAN;
        let mut p_3_8798: f64 = f64::NAN;
        let mut j_3_8801: f64 = f64::NAN;
        let mut i_3_8805: f64 = f64::NAN;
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
            R_2_8779 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8785 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8779);;
                if (v_3_8785 > 0.0) {
                    v_3_8785 = (v_3_8785 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8785) * v_3_8785)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8792 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8792 < h_3985) && ((y_3_8792 + Y_3987) < f_3974.y1_.get())) && ((y_3_8792 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8792 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8782 = xa_4000;;
            'l4: while (x_3_8782 < xb_4001) {
                'c4: {
                    e_2_8778 = 0.0;;
                    if ((x_3_8782 < 0.0) || (x_3_8782 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8782 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8782 < 0.0) { (((y_3_8792 * L_4006) - 1.0) - x_3_8782) } else { (((y_3_8792 * M_4007) + x_3_8782) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8778 = E_4005.m_.r().getf((if (x_3_8782 < 0.0) { (-1.0 - x_3_8782) } else { (x_3_8782 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8792 * w_3984) + x_3_8782);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8782 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8782));;
                            } else {
                                if (x_3_8782 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8782 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8792 + Y_3987) * bw_3976) + x_3_8782) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8786 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8778 != 0.0) {
                        v_4_8786 = (v_4_8786 + ((E_4005.v_.r().getf(q_3997) - v_4_8786) * e_2_8778));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8782 + 50.0)) * m_3982.gy_.r().getf(y_3_8792));;
                        v_4_8786 = (v_4_8786 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8786))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8787 = ((((i64f(m::floor(((v_4_8786 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8787 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8787 = 7.99;;
                        }
                        k_3996 = (v_5_8787 - ((i32f(v_5_8787) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8787) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8786) | i32i(0));;
                        v_4_8786 = (v_4_8786 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8786 } else { (if (v_4_8786 > 0.68) { ((v_4_8786 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8788 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8788 = (v_6_8788 + ((hz_4010.get(0) - v_6_8788) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8788 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8789 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8789 = (v_7_8789 + ((hz_4010.get(1) - v_7_8789) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8789 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8790 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8790 = (v_8_8790 + ((hz_4010.get(2) - v_8_8790) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8790 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8782 = x_3_8782 + 1.0;
            }
            y_3_8792 = y_3_8792 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8793 = f_3974.y0_.get();;
            'l5: while (y_4_8793 < Y_3987) {
                x_4_8783 = f_3974.x0_.get();;
                'l6: while (x_4_8783 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8798 = (x_4_8783 - (X_3986 as f64));;
                        if ((p_3_8798 < (-L_4006)) || (p_3_8798 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8798 < 0.0) || (p_3_8798 >= w_3984)) {
                            E_2_8795 = m_3982.en_.r().get((if (p_3_8798 < 0.0) { 0 } else { 1 }));;
                            q_2_8796 = (if (p_3_8798 < 0.0) { (-1.0 - p_3_8798) } else { (p_3_8798 - w_3984) });;
                            if ((E_2_8795.k_.r().getf(q_2_8796) * m_3982.a_.r().get(E_2_8795.p_.r().getif(q_2_8796))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8798) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8801 = (((y_4_8793 * bw_3976) + x_4_8783) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8801 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8805 = (((Y_3987 * bw_3976) + x_4_8783) * 3.0);;
                        buf_3975.setif(j_3_8801, buf_3975.getif(i_3_8805));;
                        buf_3975.setif((j_3_8801 + 1.0), buf_3975.getif((i_3_8805 + 1.0)));;
                        buf_3975.setif((j_3_8801 + 2.0), buf_3975.getif((i_3_8805 + 2.0)));;
                    }
                    x_4_8783 = x_4_8783 + 1.0;
                }
                y_4_8793 = y_4_8793 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_980(&self) {
        let mut y_6820: i64 = 0;
        let mut x_6821: i64 = 0;
        let mut q_6822: f64 = f64::NAN;
        let mut c_6823: Arr<f64> = <Arr<f64>>::u();
        let mut i_6824: i64 = 0;
        let mut a_6825: f64 = f64::NAN;
        let mut n_6826: Sym = Sym(0);
        let mut T_6827: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_2_10109: i64 = 0;
        let mut y_3_10110: i64 = 0;
        let mut q_3_10112: f64 = f64::NAN;
        let mut q_4_10113: f64 = f64::NAN;
        let mut q_5_10114: i64 = 0;
        let mut a_2_10116: f64 = f64::NAN;
        let mut a_3_10117: f64 = f64::NAN;
        let mut a_4_10118: f64 = f64::NAN;
        let mut a_5_10119: f64 = f64::NAN;
        let mut i_3_10121: i64 = 0;
        y_6820 = 0;;
        'l1: while (y_6820 < (38 + 1)) {
            q_6822 = (((y_6820 as f64) / 38.0) * 2.0);;
            c_6823 = (if (q_6822 < 1.0) { self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), q_6822) } else { self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), m::min(1.0, (q_6822 - 1.0))) });;
            self.f_hl_943_0(0, y_6820, 128, &c_6823, f64::NAN);
            y_6820 = y_6820 + 1;
        }
        a_6825 = (self.g_N_6400.get() * self.f_clamp_936_0((((self.g_w1_6404.r().d[0].get() + (self.g_w1_6404.r().d[3].get() * 0.7)) + (self.g_w1_6404.r().d[4].get() * 0.8)) + (self.g_w1_6404.r().d[5].get() * 0.3)), 0, 1));;
        if (a_6825 > 0.05) {
            i_6824 = 0;;
            'l2: while (i_6824 < 40) {
                self.f_px_942_0(i64f(m::floor((self.f_hsh_938_0((((i_6824 as f64) * 13.3) + 2.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_0((((i_6824 as f64) * 27.7) + 5.0)) * 24.0))), (if ((i_6824 % 7) != 0) { [184.0, 208.0, 248.0] } else { [255.0, 255.0, 255.0] }), (a_6825 * ((0.3 + (0.4 * self.f_hsh_938_1(i_6824))) + (0.12 * m::sin(((self.g_t_6402.get() * 0.8) + (i_6824 as f64)))))));
                i_6824 = i_6824 + 1;
            }
        }
        a_2_10116 = ((self.g_SUN_6412.get() * (1.0 - self.g_N_6400.get())) * (1.0 - self.f_sm_948((self.g_w1_6404.r().d[1].get() * 2.0))));;
        q_3_10112 = self.f_sm_948((self.g_U_6399.get() + self.g_N_6400.get()));;
        x_6821 = i64f(m::round(self.f_lerp_937_1(70, 13, q_3_10112)));;
        y_2_10109 = i64f(m::round((((self.f_lerp_937_1(9, 20, q_3_10112) + (self.g_N_6400.get() * 20.0)) - ((self.g_RBO_6427.get() * self.g_D_6398.get()) * 26.0)) - ((1.0 - self.f_clamp_936_0(((self.g_SUN_6412.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6399.get() > 0.5) { (-18) } else { 26 }) as f64)))));;
        if (a_2_10116 > 0.02) {
            self.f_glow_947_0(x_6821, y_2_10109, (if (self.g_U_6399.get() > 0.3) { 30 } else { 14 }), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 192.0]), &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 136.0, 72.0]), 0.6), self.g_U_6399.get()), ((0.28 + (0.2 * self.g_U_6399.get())) * a_2_10116));
            self.f_disc_945_0(x_6821, y_2_10109, (4 + i64f(m::round(self.g_U_6399.get()))), &self.f_mix_939(&self.g_SK_6406.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 250.0, 208.0]), &Arr::of(vec![255.0, 244.0, 216.0]), self.g_U_6399.get()), self.f_clamp_936_2((a_2_10116 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6400.get() * self.g_MOON_6413.get()) > 0.03) {
            y_3_10110 = (9 + i64f(m::round(((1.0 - self.g_N_6400.get()) * 26.0))));;
            self.f_glow_947_0(66, y_3_10110, 14, &Arr::of(vec![144.0, 180.0, 240.0]), (((0.36 * self.g_N_6400.get()) * self.g_MOON_6413.get()) * (1.0 - self.f_sm_948((self.g_w1_6404.r().d[1].get() * 2.0)))));
            self.f_disc_945_0(66, y_3_10110, 4, &self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![255.0, 251.0, 232.0]), self.f_clamp_936_2((self.g_MOON_6413.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6404.r().d[1].get() * 2.0))));
            if ((self.g_MOON_6413.get() > 0.6) && (self.g_w1_6404.r().d[1].get() < 0.2)) {
                self.f_rect_941_1((66 - 2), (y_3_10110 - 2), 2, 2, [220.0, 216.0, 204.0], f64::NAN);
                self.f_px_942_0((66 + 2), (y_3_10110 + 1), [220.0, 216.0, 204.0], f64::NAN);
            }
        }
        if ((self.g_w1_6404.r().d[0].get() * self.g_N_6400.get()) > 0.03) {
            self.f_aurora_981((self.g_w1_6404.r().d[0].get() * self.g_N_6400.get()));
        }
        T_6827 = <Arr<Arr<f64>>>::u();;
        i_3_10121 = 0;;
        'l3: while (i_3_10121 < 4) {
            'c3: {
                n_6826 = (Arr::<Sym>::of(vec![Sym(138), Sym(139), Sym(137), Sym(140)])).get(i_3_10121);;
                q_4_10113 = self.g_S_6401.r().m_.r().get((n_6826.0 as f64));;
                if ((q_4_10113 > 129.0) || (q_4_10113 < -62.0)) {
                    break 'c3;
                }
                T_6827 = { let t0 = T_6827.clone(); if t0.some() { t0 } else { Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_mix_939(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.75), self.g_U_6399.get()), &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45), self.g_N_6400.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![244.0, 250.0, 255.0]), &self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![200.0, 128.0, 140.0]), 0.35), self.g_U_6399.get()), &self.f_mix_939(&self.g_SK_6406.r().get(2), &self.g_SK_6406.r().get(1), 0.25), self.g_N_6400.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![220.0, 235.0, 248.0]), &self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![232.0, 140.0, 124.0]), 0.7), self.g_U_6399.get()), &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.4), self.g_N_6400.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![192.0, 216.0, 240.0]), &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 140.0, 96.0]), 0.4), self.g_U_6399.get()), &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(0), 0.1), self.g_N_6400.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![168.0, 200.0, 236.0]), &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 184.0, 120.0]), 0.4), self.g_U_6399.get()), &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(0), 0.4), self.g_N_6400.get())]) } };;
                self.f_cloud_976_0(n_6826, i64f(m::round(q_4_10113)), self.g_CYY_6436.dg(n_6826), &T_6827, 1, <u16>::u());
            }
            i_3_10121 = i_3_10121 + 1;
        }
        a_3_10117 = self.g_w1_6404.r().d[2].get();;
        self.f_sheet_979(Sym(162), a_3_10117, &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(2), 0.4), 3.0, &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.4));
        self.f_sheet_979(Sym(145), self.g_w1_6404.r().d[6].get(), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.15), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(2), 0.28), 4.0, &self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![64.0, 72.0, 88.0]), 0.2));
        self.f_sheet_979(Sym(133), self.g_w1_6404.r().d[7].get(), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(2), 0.22), 3.4, &self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.2));
        self.f_sheet_979(Sym(147), self.g_w1_6404.r().d[8].get(), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(2), 0.2), 2.0, &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.6));
        self.f_sheet_979(Sym(135), self.g_w1_6404.r().d[9].get(), &self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.35), 2.4, &self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.3));
        a_4_10118 = self.g_w1_6404.r().d[5].get();;
        if (a_4_10118 > 0.02) {
            self.f_cloud_976_1(Sym(141), self.g_CX_6435.d[6].get(), (self.g_CYY_6436.d[6].get() - (i64f(m::round(((1.0 - self.f_sm_948(a_4_10118)) * 5.0))) as f64)), &Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2), self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.4), self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.5), self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![60.0, 80.0, 120.0]), 0.35), self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![48.0, 68.0, 104.0]), 0.6)]), self.f_sm_948((a_4_10118 * 1.15)), <u16>::u());
        }
        a_5_10119 = self.g_w1_6404.r().d[10].get();;
        if (a_5_10119 > 0.02) {
            q_5_10114 = i64f(m::round(((1.0 - self.f_sm_948(a_5_10119)) * 36.0)));;
            self.f_rect_941_0(0, 0, 128, 0.max((7 - q_5_10114)), &self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![32.0, 44.0, 72.0]), 0.1), f64::NAN);
            self.f_cloud_976_2(Sym(134), (self.g_CX_6435.d[5].get() + (i64f(m::round((3.0 * m::sin((self.g_t_6402.get() * 0.07))))) as f64)), (self.g_CYY_6436.d[5].get() - (q_5_10114 as f64)), &Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(2), 0.55), self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.6), self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.2), self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![32.0, 44.0, 72.0]), 0.12), self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![24.0, 36.0, 60.0]), 0.3)]), self.f_sm_948((a_5_10119 * 1.6)), <u16>::u());
        }
        if tr(self.g_S_6401.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6401.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6398.get(), self.g_U_6399.get(), self.g_N_6400.get()], &self.g_SK_6406.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_rainbow_982(&self) {
        let mut a_6839: f64 = f64::NAN;
        let mut cols_6840: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6841: i64 = 0;
        let mut i_6842: i64 = 0;
        let mut r_6843: i64 = 0;
        let mut d_6844: i64 = 0;
        let mut y_6845: i64 = 0;
        a_6839 = (self.g_S_6401.r().d[7].get() * self.g_D_6398.get());
        if (a_6839 < 0.02) {
            return;
        }
        cols_6840 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);
        x_6841 = 0;;
        'l1: while (x_6841 < 84) {
            i_6842 = 0;;
            'l2: while (i_6842 < 6) {
                'c2: {
                    r_6843 = (58 - i_6842);;
                    d_6844 = ((r_6843 * r_6843) - ((x_6841 - 26) * (x_6841 - 26)));;
                    if (d_6844 < 0) {
                        break 'c2;
                    }
                    y_6845 = i64f(m::round((62.0 - m::sqrt((d_6844 as f64)))));;
                    if (y_6845 < 40) {
                        self.f_px_942_0(x_6841, y_6845, cols_6840.get(i_6842), (a_6839 * 0.45));
                    }
                }
                i_6842 = i_6842 + 1;
            }
            x_6841 = x_6841 + 1;
        }
    }

    fn f_rect_941_2(&self, x_6547: f64, y_6548: f64, w_6549: i64, h_6550: i64, c_6551: &Arr<f64>, a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551.clone();
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = i64f(m::floor((x_6547 + (self.g_OX_6359.get() as f64))));
        y0_6554 = i64f(m::floor(y_6548));
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551.get(0);
        g_6561 = c_6551.get(1);
        b_6562 = c_6551.get(2);
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_hl_943_1(&self, x_6568: f64, y_6569: f64, w_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        self.f_rect_941_2(x_6568, y_6569, w_6570, 1, &c_6571, a_6572);
    }

    fn f_vl_944_1(&self, x_6573: f64, y_6574: f64, h_6575: i64, c_6576: &Arr<f64>, a_6577: f64) {
        self.f_rect_941_2(x_6573, y_6574, 1, h_6575, &c_6576, a_6577);
    }

    fn f_avalanche_985(&self, o_6869: i64, c_6870: &Arr<f64>, c2_6871: &Arr<f64>) {
        let mut q_6872: f64 = f64::NAN;
        let mut e_6873: [f64; 2] = <[f64; 2]>::u();
        let mut p_6874: f64 = f64::NAN;
        let mut i_6875: i64 = 0;
        let mut x_6876: f64 = f64::NAN;
        let mut y_6877: f64 = f64::NAN;
        let mut w_6878: f64 = f64::NAN;
        let mut f_6879: f64 = f64::NAN;
        let mut n_6880: i64 = 0;
        let mut j_6881: i64 = 0;
        let mut a_6882: f64 = f64::NAN;
        let mut f_2_10155: f64 = f64::NAN;
        let mut f_3_10156: f64 = f64::NAN;
        let mut i_2_10157: f64 = f64::NAN;
        let mut i_3_10158: i64 = 0;
        let mut w_3_10160: f64 = f64::NAN;
        let mut y_3_10162: f64 = f64::NAN;
        q_6872 = self.g_S_6401.r().d[32].get();
        e_6873 = self.g_PEAK_6457.getf(self.g_S_6401.r().d[33].get());
        a_6882 = self.f_clamp_936_0((1.0 - (self.g_HZ_6410.get() * 1.6)), 0, 1);
        if ((q_6872 < 0.0) || (a_6882 < 0.05)) {
            return;
        }
        x_6876 = self.f_wrap_951_1((e_6873[0] - (o_6869 as f64)), 288);;
        if (x_6876 > ((128 + 8) as f64)) {
            x_6876 = (x_6876 - 288.0);;
        }
        f_6879 = m::min(1.0, (q_6872 / 6.0));;
        f_2_10155 = ((f_6879 * f_6879) * (3.0 - (2.0 * f_6879)));;
        n_6880 = i64f(m::round((f_2_10155 * 20.0)));;
        i_6875 = 2;;
        'l1: while (i_6875 < n_6880) {
            w_6878 = (1.4 + ((i_6875 as f64) * 0.2));;
            if (q_6872 > 7.0) {
                w_6878 = (w_6878 * self.f_clamp_936_0((1.0 - ((q_6872 - 7.0) / 5.0)), 0, 1));;
            }
            y_6877 = (e_6873[1] + (i_6875 as f64));;
            if (y_6877 > 38.0) {
                break 'l1;
            }
            if (w_6878 > 0.6) {
                self.f_hl_943_1(((((x_6876 + 2.0) + ((i_6875 as f64) * 0.95)) - (w_6878 / 2.0)) + (1.4 * m::sin(((i_6875 as f64) * 0.6)))), y_6877, i64f(m::round(w_6878)), &c_6870, a_6882);
            }
            i_6875 = i_6875 + 1;
        }
        if (n_6880 > 3) {
            y_3_10162 = m::min(38.0, ((e_6873[1] + (n_6880 as f64)) + 1.0));;
            w_3_10160 = ((3.0 + ((n_6880 as f64) * 0.45)) + (m::max(0.0, (q_6872 - 5.0)) * 1.8));;
            j_6881 = (-(i64f(m::round(w_3_10160))));;
            'l2: while ((j_6881 as f64) <= w_3_10160) {
                i_2_10157 = (1.0 - ((j_6881.abs() as f64) / (w_3_10160 + 1.0)));;
                f_3_10156 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32f((self.g_S_6401.r().d[33].get() * 17.0)) & i32i(127))) << (7 & 31))) | i32i((i32i(i64f(m::floor((((j_6881 as f64) * 1.5) - (self.g_t_6402.get() * 4.0))))) & i32i(127)))));;
                i_3_10158 = i64f(m::round(((((1.0 + ((n_6880 as f64) * 0.46)) * m::sqrt(i_2_10157)) * (0.35 + f_3_10156)) * self.f_clamp_936_0((1.0 - ((q_6872 - 6.5) / 4.5)), 0, 1))));;
                if (i_3_10158 > 0) {
                    p_6874 = (((x_6876 + 2.0) + ((n_6880 as f64) * 0.95)) + (j_6881 as f64));;
                    self.f_vl_944_1(p_6874, ((y_3_10162 - (i_3_10158 as f64)) + 1.0), i_3_10158, &c_6870, a_6882);
                    if (i_3_10158 > 3) {
                        self.f_vl_944_1(p_6874, (y_3_10162 - 1.0), 2, &c2_6871, (a_6882 * 0.7));
                    }
                }
                j_6881 = j_6881 + 1;
            }
        }
    }

    fn f_banners_984(&self, o_6860: i64, c_6861: &Arr<f64>) {
        let mut i_6862: i64 = 0;
        let mut x_6863: f64 = f64::NAN;
        let mut y_6864: f64 = f64::NAN;
        let mut j_6865: i64 = 0;
        let mut h_6866: i64 = 0;
        let mut e_6867: [f64; 2] = <[f64; 2]>::u();
        let mut n_6868: f64 = f64::NAN;
        i_6862 = 0;;
        'l1: while (i_6862 < 7) {
            'c1: {
                e_6867 = self.g_PEAK_6457.get(i_6862);;
                x_6863 = self.f_wrap_951_1((e_6867[0] - (o_6860 as f64)), 288);;
                if (x_6863 > ((128 + 4) as f64)) {
                    x_6863 = (x_6863 - 288.0);;
                }
                if ((x_6863 < -26.0) || (x_6863 > 128.0)) {
                    break 'c1;
                }
                j_6865 = 0;;
                'l2: while (j_6865 < 24) {
                    n_6868 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32f((e_6867[1] + ((i_6862 * 9) as f64))) & i32i(127))) << (7 & 31))) | i32i((i32i(i64f(m::floor(((j_6865 as f64) - (self.g_t_6402.get() * 14.0))))) & i32i(127)))));;
                    h_6866 = i64f(m::round(((0.6 + ((3.4 * m::sin(((m::min(1.0, ((j_6865 as f64) / 13.0)) * 3.141592653589793) * 0.5))) * (1.0 - ((j_6865 as f64) / 24.0)))) * (0.4 + n_6868))));;
                    y_6864 = ((e_6867[1] - ((i32i(j_6865) >> (3 & 31)) as f64)) + 1.0);;
                    if (h_6866 > 0) {
                        self.f_vl_944_1((x_6863 + (j_6865 as f64)), (y_6864 - ((i32i(h_6866) >> (1 & 31)) as f64)), h_6866, &c_6861, (self.g_w1_6404.r().d[4].get() * (0.95 - (0.028 * (j_6865 as f64)))));
                    }
                    j_6865 = j_6865 + 1;
                }
            }
            i_6862 = i_6862 + 1;
        }
    }

    fn f_farLand_983(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_6846: i64 = 0;
        let mut x_6847: i64 = 0;
        let mut y_6848: i64 = 0;
        let mut v_6849: i64 = 0;
        let mut p_6850: i64 = 0;
        let mut c_6851: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6852: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6853: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6854: Arr<f64> = <Arr<f64>>::u();
        let mut s4_6855: Arr<f64> = <Arr<f64>>::u();
        let mut q_6856: i64 = 0;
        let mut b1_6857: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6858: Arr<f64> = <Arr<f64>>::u();
        let mut F_6859: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut o_2_10137: i64 = 0;
        let mut y_2_10138: i64 = 0;
        let mut x_3_10140: i64 = 0;
        let mut q_3_10142: i64 = 0;
        let mut v_3_10144: i64 = 0;
        let mut c_3_10146: Arr<f64> = <Arr<f64>>::u();
        let mut p_3_10148: i64 = 0;
        o_6846 = i64f(m::floor(self.f_wrap_951_1((self.g_S_6401.r().d[3].get() * 0.1), 288)));
        s1_6852 = self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), 0.8);
        s2_6853 = self.f_A_958(&Arr::of(vec![184.0, 205.0, 240.0]), 0.8);
        s3_6854 = self.f_A_958(&Arr::of(vec![220.0, 232.0, 248.0]), 0.8);
        s4_6855 = self.f_A_958(&Arr::of(vec![156.0, 184.0, 228.0]), 0.8);
        b1_6857 = self.f_A_958(&Arr::of(vec![128.0, 168.0, 180.0]), 0.6);
        b2_6858 = self.f_A_958(&Arr::of(vec![238.0, 244.0, 252.0]), 0.6);
        if ((self.g_U_6399.get() * self.g_SUN_6412.get()) > 0.05) {
            s1_6852 = self.f_mix_939(&s1_6852, &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 156.0, 140.0]), 0.4), ((0.7 * self.g_U_6399.get()) * self.g_SUN_6412.get()));;
            s3_6854 = self.f_mix_939(&s3_6854, &self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![232.0, 140.0, 156.0]), 0.6), ((0.6 * self.g_U_6399.get()) * self.g_SUN_6412.get()));;
        }
        if (self.g_S_6401.r().d[26].get() > 0.02) {
            s3_6854 = self.f_mix_939(&s3_6854, &self.f_A_958(&Arr::of(vec![124.0, 140.0, 176.0]), 0.7), (self.g_S_6401.r().d[26].get() * 0.75));;
            s4_6855 = self.f_mix_939(&s4_6855, &self.f_A_958(&Arr::of(vec![112.0, 128.0, 168.0]), 0.7), (self.g_S_6401.r().d[26].get() * 0.75));;
        }
        F_6859 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), s1_6852.clone(), s2_6853.clone(), s3_6854.clone(), s4_6855.clone()]);;
        y_6848 = 0;;
        'l1: while (y_6848 < 28) {
            x_6847 = 0;; q_6856 = o_6846;;
            'l2: while (x_6847 < 128) {
                'c2: {
                    if !({ let a_ = self.g_FELL_6439.r().geti(((y_6848 * 288) + q_6856)); v_6849 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6851 = F_6859.get(v_6849);;
                    p_6850 = ((((y_6848 + 12) * 128) + x_6847) * 3);;
                    l_g_fb_5.set(p_6850, c_6851.get(0));;
                    l_g_fb_5.set((p_6850 + 1), c_6851.get(1));;
                    l_g_fb_5.set((p_6850 + 2), c_6851.get(2));;
                }
                x_6847 = x_6847 + 1; q_6856 = (if (q_6856 == (288 - 1)) { 0 } else { (q_6856 + 1) });;
            }
            y_6848 = y_6848 + 1;
        }
        self.f_rect_941_0(0, 39, 128, 8, &b2_6858, f64::NAN);
        self.f_avalanche_985(o_6846, &s1_6852, &s2_6853);
        if (self.g_w1_6404.r().d[4].get() > 0.05) {
            self.f_banners_984(o_6846, &s1_6852);
        }
        o_2_10137 = i64f(m::floor(self.f_wrap_951_1((self.g_S_6401.r().d[3].get() / 3.0), 240)));;
        if (self.g_cap_6425.get() > 0.5) {
            b1_6857 = self.f_mix_939(&b1_6857, &b2_6858, ((self.g_cap_6425.get() - 0.5) * 0.5));;
        }
        y_2_10138 = 0;;
        'l3: while (y_2_10138 < 9) {
            x_3_10140 = 0;; q_3_10142 = o_2_10137;;
            'l4: while (x_3_10140 < 128) {
                'c4: {
                    if !({ let a_ = self.g_BELT_6440.r().geti(((y_2_10138 * 240) + q_3_10142)); v_3_10144 = a_; a_ } != 0) {
                        break 'c4;
                    }
                    c_3_10146 = (if (v_3_10144 == 1) { b1_6857.clone() } else { b2_6858.clone() });;
                    p_3_10148 = ((((y_2_10138 + 31) * 128) + x_3_10140) * 3);;
                    l_g_fb_5.set(p_3_10148, c_3_10146.get(0));;
                    l_g_fb_5.set((p_3_10148 + 1), c_3_10146.get(1));;
                    l_g_fb_5.set((p_3_10148 + 2), c_3_10146.get(2));;
                }
                x_3_10140 = x_3_10140 + 1; q_3_10142 = (if (q_3_10142 == 239) { 0 } else { (q_3_10142 + 1) });;
            }
            y_2_10138 = y_2_10138 + 1;
        }
    }

    fn f_otherTrain_1025(&self, a_7272: f64) {
        let mut x_7273: i64 = 0;
        let mut c_7274: Arr<f64> = <Arr<f64>>::u();
        let mut i_7275: i64 = 0;
        let mut n_7276: f64 = f64::NAN;
        let mut l_7277: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10388: i64 = 0;
        x_7273 = i64f(m::round((self.f_wrap_951_1(((self.g_t_6402.get() * 9.0) + 22.0), 175) - 30.0)));
        c_7274 = self.f_mix_939(&self.g_HZC_6411.get(), &self.f_mix_939(&self.g_SK_6406.r().get(0), &Arr::of(vec![80.0, 92.0, 136.0]), 0.55), 0.6);
        n_7276 = (0.45 + (0.55 * (1.0 - self.g_D_6398.get())));
        l_7277 = self.f_mix_939(&self.g_HZC_6411.get(), &Arr::of(vec![255.0, 220.0, 144.0]), n_7276);
        self.f_rect_941_0((x_7273 + 13), 33, 9, 4, &c_7274, a_7272);
        self.f_rect_941_0((x_7273 + 19), 30, 2, 3, &c_7274, a_7272);
        self.f_rect_941_0((x_7273 + 13), 31, 4, 2, &c_7274, a_7272);
        self.f_rect_941_0(x_7273, 32, 12, 5, &c_7274, a_7272);
        self.f_rect_941_0((x_7273 - 14), 32, 13, 5, &c_7274, a_7272);
        i_7275 = 0;;
        'l1: while (i_7275 < 6) {
            self.f_rect_941_0((((x_7273 - 12) + (i_7275 * 4)) + (if (i_7275 > 2) { 2 } else { 0 })), 33, 2, 2, &l_7277, a_7272);
            i_7275 = i_7275 + 1;
        }
        self.f_rect_941_0((x_7273 + 22), 33, 2, 2, &self.f_mix_939(&self.g_HZC_6411.get(), &Arr::of(vec![255.0, 244.0, 208.0]), (0.5 + (0.5 * n_7276))), a_7272);
        self.f_glow_947_0((x_7273 + 23), 34, 8, &Arr::of(vec![255.0, 216.0, 144.0]), ((0.5 * a_7272) * n_7276));
        i_2_10388 = 0;;
        'l2: while (i_2_10388 < 16) {
            self.f_rect_941_0(((x_7273 + 18) - i_2_10388), (28 - i64f(m::round((m::sqrt((i_2_10388 as f64)) * 0.9)))), 1, (1 + (i32i(i_2_10388) >> (2 & 31))), &c_7274, (a_7272 * (0.7 - ((i_2_10388 as f64) * 0.03))));
            i_2_10388 = i_2_10388 + 1;
        }
    }

    fn f_px_942_1(&self, x_6563: i64, y_6564: i64, c_6565: &Arr<f64>, a_6566: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6565 = c_6565.clone();
        let mut p_6567: i64 = 0;
        let mut x_2_9976: i64 = 0;
        let mut y_2_9977: i64 = 0;
        x_2_9976 = (x_6563 + self.g_OX_6359.get());;
        y_2_9977 = y_6564;;
        if ((((x_2_9976 < 0) || (x_2_9976 >= 128)) || (y_2_9977 < 0)) || (y_2_9977 >= 64)) {
            return;
        }
        p_6567 = (((y_2_9977 * 128) + x_2_9976) * 3);
        if (a_6566.is_nan() || (a_6566 >= 1.0)) {
            l_g_fb_5.set(p_6567, c_6565.get(0));;
            l_g_fb_5.set((p_6567 + 1), c_6565.get(1));;
            l_g_fb_5.set((p_6567 + 2), c_6565.get(2));;
        } else {
            if (a_6566 > 0.0) {
                { let t0 = p_6567; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6565.get(0) - (l_g_fb_5.geti(p_6567) as f64)) * a_6566)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6567 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6565.get(1) - (l_g_fb_5.geti((p_6567 + 1)) as f64)) * a_6566)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6567 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6565.get(2) - (l_g_fb_5.geti((p_6567 + 2)) as f64)) * a_6566)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_fogBank_1026(&self, y0_7278: i64, h_7279: i64, sp_7280: i64, a_7281: f64) {
        let mut x_7282: i64 = 0;
        let mut y_7283: i64 = 0;
        let mut n_7284: f64 = f64::NAN;
        let mut o_7285: i64 = 0;
        let mut c_7286: Arr<f64> = <Arr<f64>>::u();
        let mut e_7287: f64 = f64::NAN;
        o_7285 = i64f(m::floor(((self.g_t_6402.get() * (sp_7280 as f64)) + (self.g_S_6401.r().d[4].get() * 0.3))));
        c_7286 = self.g_HZC_6411.get();
        y_7283 = 0;;
        'l1: while (y_7283 < h_7279) {
            e_7287 = (1.0 - (m::abs(((y_7283 as f64) - ((h_7279 as f64) / 2.0))) / ((h_7279 as f64) / 2.0)));;
            x_7282 = 0;;
            'l2: while (x_7282 < 128) {
                n_7284 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(((y_7283 * 2) + y0_7278)) & i32i(127))) << (7 & 31))) | i32i((i32i((i32i((x_7282 - o_7285)) >> (1 & 31))) & i32i(127)))));;
                if ((n_7284 + (e_7287 * 0.55)) > 0.78) {
                    self.f_px_942_1(x_7282, (y0_7278 + y_7283), &c_7286, a_7281);
                }
                x_7282 = x_7282 + 1;
            }
            y_7283 = y_7283 + 1;
        }
    }

    fn f_gust_960_0(&self, x_6669: i64) -> f64 {
        let mut u_6670: f64 = f64::NAN;
        let mut n_6671: i64 = 0;
        u_6670 = (((self.g_t_6402.get() * 40.0) - (x_6669 as f64)) / 190.0);
        n_6671 = i64f(m::floor(u_6670));
        u_6670 = (u_6670 - (n_6671 as f64));;
        return self.f_clamp_936_0((0.25 + ((0.55 + (0.35 * self.f_hsh_938_0(((n_6671 as f64) * 3.1)))) * (if (u_6670 < 0.22) { self.f_sm_948((u_6670 / 0.22)) } else { self.f_sm_948(((1.0 - u_6670) / 0.6)) }))), 0, 1);
    }

    fn f_px_942_2(&self, x_6563: f64, y_6564: f64, c_6565: &Arr<f64>, a_6566: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6565 = c_6565.clone();
        let mut p_6567: i64 = 0;
        let mut x_2_9976: i64 = 0;
        let mut y_2_9977: i64 = 0;
        x_2_9976 = i64f(m::floor((x_6563 + (self.g_OX_6359.get() as f64))));;
        y_2_9977 = i64f(m::floor(y_6564));;
        if ((((x_2_9976 < 0) || (x_2_9976 >= 128)) || (y_2_9977 < 0)) || (y_2_9977 >= 64)) {
            return;
        }
        p_6567 = (((y_2_9977 * 128) + x_2_9976) * 3);
        if (a_6566.is_nan() || (a_6566 >= 1.0)) {
            l_g_fb_5.set(p_6567, c_6565.get(0));;
            l_g_fb_5.set((p_6567 + 1), c_6565.get(1));;
            l_g_fb_5.set((p_6567 + 2), c_6565.get(2));;
        } else {
            if (a_6566 > 0.0) {
                { let t0 = p_6567; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6565.get(0) - (l_g_fb_5.geti(p_6567) as f64)) * a_6566)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6567 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6565.get(1) - (l_g_fb_5.geti((p_6567 + 1)) as f64)) * a_6566)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6567 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6565.get(2) - (l_g_fb_5.geti((p_6567 + 2)) as f64)) * a_6566)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_tree_989(&self, T_6934: &R<S13>, x_6935: i64, by_6936: f64, z_6937: f64, ln_6938: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6939: f64 = f64::NAN;
        let mut h_6940: f64 = f64::NAN;
        let mut m_6941: Ta<u8> = <Ta<u8>>::u();
        let mut y_6942: i64 = 0;
        let mut i_6943: i64 = 0;
        let mut v_6944: f64 = f64::NAN;
        let mut p_6945: f64 = f64::NAN;
        let mut c_6946: Arr<f64> = <Arr<f64>>::u();
        let mut k_6947: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sn_6948: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6949: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6950: f64 = f64::NAN;
        let mut X_6951: f64 = f64::NAN;
        let mut lv_6952: f64 = f64::NAN;
        let mut v_3_10189: i64 = 0;
        let mut i_2_10192: f64 = f64::NAN;
        w_6939 = T_6934.w_.get();
        h_6940 = T_6934.h_.get();
        m_6941 = T_6934.m_.get();
        k_6947 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_958(&Arr::of(vec![44.0, 128.0, 128.0]), z_6937), self.f_A_958(&Arr::of(vec![64.0, 156.0, 144.0]), z_6937), self.f_A_958(&Arr::of(vec![96.0, 184.0, 160.0]), z_6937), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), self.f_A_958(&Arr::of(vec![140.0, 108.0, 132.0]), z_6937)]);
        sn_6948 = self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), z_6937);
        s2_6949 = self.f_A_958(&Arr::of(vec![212.0, 228.0, 248.0]), z_6937);
        lv_6952 = (self.g_cap_6425.get() * 5.0);
        if ((x_6935 < (-20)) || (x_6935 > (128 + 20))) {
            return;
        }
        if (self.g_cap_6425.get() > 0.7) {
            v_6944 = ((self.g_cap_6425.get() - 0.7) * 2.6);;
            {  let t0 = self.f_mix_939(&k_6947.get(3), &sn_6948, v_6944); k_6947.set(3, t0); };
            {  let t1 = self.f_mix_939(&k_6947.get(2), &s2_6949, (v_6944 * 0.7)); k_6947.set(2, t1); };
        }
        if (self.g_cap_6425.get() < 0.2) {
            {  let t2 = self.f_mix_939(&k_6947.get(1), &self.g_SK_6406.r().get(0), 0.12); k_6947.set(1, t2); };
            {  let t3 = self.f_mix_939(&k_6947.get(2), &self.g_SK_6406.r().get(0), 0.12); k_6947.set(2, t3); };
        }
        y_6942 = 0;;
        'l1: while ((y_6942 as f64) < h_6940) {
            sh_6950 = (1.0 - ((y_6942 as f64) / h_6940));;
            X_6951 = (((x_6935 as f64) - T_6934.c_.get()) + (i64f(m::round(((((ln_6938 * sh_6950) * sh_6950) * h_6940) / 26.0))) as f64));;
            i_6943 = 0;;
            'l2: while ((i_6943 as f64) < w_6939) {
                'c2: {
                    if ((!({ let a_ = m_6941.getif((((y_6942 as f64) * w_6939) + (i_6943 as f64))); v_3_10189 = a_; a_ } != 0) || ((X_6951 + (i_6943 as f64)) < 0.0)) || ((X_6951 + (i_6943 as f64)) >= 128.0)) {
                        break 'c2;
                    }
                    c_6946 = (if ((v_3_10189 > 3) && (v_3_10189 < 8)) { (if (((v_3_10189 as f64) - 3.5) < lv_6952) { (if ((i_6943 as f64) > (T_6934.c_.get() + 1.0)) { s2_6949.clone() } else { sn_6948.clone() }) } else { k_6947.get((if ((i_6943 as f64) < T_6934.c_.get()) { 3 } else { 2 })) }) } else { k_6947.get(v_3_10189) });;
                    p_6945 = (((((((by_6936 - h_6940) + 1.0) + (y_6942 as f64)) * 128.0) + X_6951) + (i_6943 as f64)) * 3.0);;
                    l_g_fb_5.setf(p_6945, c_6946.get(0));;
                    l_g_fb_5.setf((p_6945 + 1.0), c_6946.get(1));;
                    l_g_fb_5.setf((p_6945 + 2.0), c_6946.get(2));;
                }
                i_6943 = i_6943 + 1;
            }
            if (self.g_RIA_6418.get() > 0.1) {
                i_2_10192 = (if (self.g_N_6400.get() > self.g_U_6399.get()) { (w_6939 - 1.0) } else { (if (x_6935 < 13) { (w_6939 - 1.0) } else { 0.0 }) });;
                'l3: while (((i_2_10192 >= 0.0) && (i_2_10192 < w_6939)) && !(m_6941.getif((((y_6942 as f64) * w_6939) + i_2_10192)) != 0)) {
                    i_2_10192 = (i_2_10192 + ((if (i_2_10192 > T_6934.c_.get()) { (-1) } else { 1 }) as f64));;
                }
                self.f_px_942_2((X_6951 + i_2_10192), (((by_6936 - h_6940) + 1.0) + (y_6942 as f64)), &self.g_RIM_6417.get(), (0.6 * self.g_RIA_6418.get()));
            }
            y_6942 = y_6942 + 1;
        }
    }

    fn f_rect_941_3(&self, x_6547: i64, y_6548: f64, w_6549: i64, h_6550: i64, c_6551: &Arr<f64>, a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551.clone();
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = (x_6547 + self.g_OX_6359.get());
        y0_6554 = i64f(m::floor(y_6548));
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551.get(0);
        g_6561 = c_6551.get(1);
        b_6562 = c_6551.get(2);
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_vl_944_2(&self, x_6573: i64, y_6574: f64, h_6575: i64, c_6576: &Arr<f64>, a_6577: f64) {
        self.f_rect_941_3(x_6573, y_6574, 1, h_6575, &c_6576, a_6577);
    }

    fn f_drips_992(&self, x_6967: i64, h_6968: f64, by_6969: i64, a_6970: f64) {
        let mut i_6971: i64 = 0;
        let mut q_6972: f64 = f64::NAN;
        let mut n_6973: i64 = 0;
        let mut c_6974: Arr<f64> = <Arr<f64>>::u();
        c_6974 = self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        i_6971 = 0;;
        'l1: while (i_6971 < 3) {
            'c1: {
                q_6972 = ((self.g_t_6402.get() * 0.8) + self.f_hsh_938_0(((((i_6971 as f64) * 3.3) + ((x_6967 * 0) as f64)) + h_6968)));;
                n_6973 = i64f(m::floor(q_6972));;
                q_6972 = (q_6972 - (n_6973 as f64));;
                if (self.f_hsh_938_0((((n_6973 as f64) * 1.7) + (i_6971 as f64))) > a_6970) {
                    break 'c1;
                }
                self.f_vl_944_2(((x_6967 - 4) + (i_6971 * 4)), (((by_6969 as f64) - (h_6968 * 0.5)) + (((q_6972 * q_6972) * h_6968) * 0.5)), 2, &c_6974, 0.8);
            }
            i_6971 = i_6971 + 1;
        }
    }

    fn f_shed_991(&self, x_6959: i64, h_6960: f64, i_6961: i64) {
        let mut q_6962: f64 = f64::NAN;
        let mut y_6963: f64 = f64::NAN;
        let mut j_6964: i64 = 0;
        let mut c_6965: Arr<f64> = <Arr<f64>>::u();
        let mut n_6966: i64 = 0;
        if (self.f_hsh_938_0((((i_6961 as f64) * 3.7) + 1.0)) > ((0.35 + (0.6 * self.g_w1_6404.r().d[2].get())) + (0.3 * self.g_w1_6404.r().d[4].get()))) {
            return;
        }
        q_6962 = ((((x_6959 - 8) as f64) - (60.0 * self.f_hsh_938_0(((i_6961 as f64) * 1.9)))) / 34.0);;
        if ((q_6962 < 0.0) || (q_6962 > 1.0)) {
            return;
        }
        c_6965 = self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), 0.05);;
        y_6963 = ((47.0 - (h_6960 * 0.72)) + (((q_6962 * q_6962) * h_6960) * 0.66));;
        j_6964 = (-3);;
        'l1: while (j_6964 <= 3) {
            n_6966 = i64f(m::round(((((4.0 + (5.0 * q_6962)) * (1.0 - ((j_6964.abs() as f64) / 4.0))) * (0.5 + self.f_hsh_938_0((((j_6964 as f64) * 1.3) + (i_6961 as f64))))) * (1.0 - (q_6962 * 0.5)))));;
            if (n_6966 > 0) {
                self.f_vl_944_1(((((x_6959 - 3) + j_6964) as f64) + (q_6962 * 2.0)), (y_6963 - (n_6966 as f64)), n_6966, &c_6965, (0.95 - (0.5 * q_6962)));
            }
            j_6964 = j_6964 + 1;
        }
    }

    fn f_trees_990(&self, back_6953: bool) {
        let mut i_6954: i64 = 0;
        let mut e_6955: [f64; 2] = <[f64; 2]>::u();
        let mut x_6956: i64 = 0;
        let mut T_6958: R<S13> = <R<S13>>::u();
        let mut i_2_10196: i64 = 0;
        let mut e_3_10198: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_10200: i64 = 0;
        if back_6953 {
            i_6954 = 0;;
            'l1: while (i_6954 < self.g_BT_6478.len()) {
                e_6955 = self.g_BT_6478.get(i_6954);;
                x_6956 = i64f(m::round(self.f_wrap_951_1((e_6955[0] - ((self.g_S_6401.r().d[3].get() * 2.0) / 3.0)), 800)));;
                if (x_6956 > 600) {
                    x_6956 = (x_6956 - 800);;
                }
                if ((x_6956 > (-20)) && (x_6956 < (128 + 20))) {
                    self.f_tree_989(&self.g_TREES_6438.r().getf(e_6955[1]), x_6956, 42.0, 0.42, (self.g_WD_6414.get() * (1.0 + (2.4 * self.f_gust_960_0(x_6956)))));
                }
                i_6954 = i_6954 + 1;
            }
            return;
        }
        i_2_10196 = 0;;
        'l2: while (i_2_10196 < self.g_FT_6479.len()) {
            'c2: {
                e_3_10198 = self.g_FT_6479.get(i_2_10196);;
                x_3_10200 = self.f_X0_988_0(e_3_10198[0]);;
                if ((x_3_10200 < (-20)) || (x_3_10200 > (128 + 20))) {
                    break 'c2;
                }
                T_6958 = self.g_TREES_6438.r().getf(e_3_10198[1]);;
                self.f_tree_989(&T_6958, x_3_10200, (47.0 + e_3_10198[2]), 0.1, (self.g_WD_6414.get() * (2.0 + (5.0 * self.f_gust_960_0(x_3_10200)))));
                if (self.g_wet_6421.get() > 0.1) {
                    self.f_drips_992(x_3_10200, T_6958.h_.get(), 47, self.g_wet_6421.get());
                } else {
                    if (self.g_cap_6425.get() > 0.3) {
                        self.f_shed_991(x_3_10200, T_6958.h_.get(), i_2_10196);
                    }
                }
            }
            i_2_10196 = i_2_10196 + 1;
        }
    }

    fn f_clamp_936_3(&self, v_6535: f64, a_6536: i64, b_6537: f64) -> f64 {
        return (if (v_6535 < (a_6536 as f64)) { (a_6536 as f64) } else { (if (v_6535 > b_6537) { b_6537 } else { v_6535 }) });
    }

    fn f_scl_940(&self, c_6545: &Arr<f64>, k_6546: f64) -> Arr<f64> {
        let mut c_6545 = c_6545.clone();
        return Arr::<f64>::of(vec![(self.f_clamp_936_1((i32f(((c_6545.get(0) * k_6546) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_1((i32f(((c_6545.get(1) * k_6546) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_1((i32f(((c_6545.get(2) * k_6546) + 0.5)) | i32i(0)), 0, 255) as f64)]);
    }

    fn f_groundPal_986(&self, z_6883: f64) -> Arr<Arr<f64>> {
        let mut i_6884: Arr<f64> = <Arr<f64>>::u();
        let mut k_6885: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6886: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6887: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6888: Arr<f64> = <Arr<f64>>::u();
        let mut dp_6889: f64 = f64::NAN;
        let mut m_6890: Arr<f64> = <Arr<f64>>::u();
        let mut rk_6891: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6892: Arr<f64> = <Arr<f64>>::u();
        i_6884 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.5), &self.f_A_958(&Arr::of(vec![152.0, 216.0, 236.0]), z_6883), (0.5 + (0.35 * self.g_D_6398.get())));
        k_6885 = self.f_mix_939(&self.g_SK_6406.r().get(1), &self.f_A_958(&Arr::of(vec![92.0, 156.0, 184.0]), z_6883), 0.5);
        sn_6886 = self.f_A_958(&Arr::of(vec![248.0, 250.0, 255.0]), z_6883);
        s1_6887 = self.f_A_958(&Arr::of(vec![219.0, 230.0, 248.0]), z_6883);
        s2_6888 = self.f_A_958(&Arr::of(vec![188.0, 207.0, 240.0]), z_6883);
        dp_6889 = self.f_clamp_936_3((self.g_wet_6421.get() * 0.5), 0, 0.5);
        m_6890 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![152.0, 176.0, 196.0]), z_6883), &k_6885, 0.3);
        rk_6891 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![148.0, 164.0, 204.0]), z_6883), &self.f_A_958(&Arr::of(vec![112.0, 136.0, 176.0]), z_6883), self.g_wet_6421.get());
        rd_6892 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![116.0, 132.0, 180.0]), z_6883), &self.f_A_958(&Arr::of(vec![84.0, 112.0, 156.0]), z_6883), self.g_wet_6421.get());
        if (dp_6889 > 0.0) {
            sn_6886 = self.f_mix_939(&sn_6886, &m_6890, (dp_6889 * 0.35));;
            s1_6887 = self.f_mix_939(&s1_6887, &m_6890, (dp_6889 * 0.5));;
            s2_6888 = self.f_mix_939(&s2_6888, &m_6890, (dp_6889 * 0.6));;
        }
        return Arr::<Arr<f64>>::of(vec![sn_6886.clone(), s1_6887.clone(), s2_6888.clone(), self.f_scl_940(&s2_6888, 0.86), s2_6888.clone(), i_6884.clone(), self.f_mix_939(&i_6884, &sn_6886, 0.55), self.f_mix_939(&i_6884, &k_6885, 0.5), s1_6887.clone(), rk_6891.clone(), rd_6892.clone(), self.f_A_958(&Arr::of(vec![228.0, 246.0, 252.0]), z_6883), self.f_A_958(&Arr::of(vec![168.0, 220.0, 240.0]), z_6883), self.f_A_958(&Arr::of(vec![124.0, 152.0, 200.0]), (z_6883 + 0.12)), self.f_A_958(&Arr::of(vec![100.0, 128.0, 180.0]), (z_6883 + 0.12)), self.f_A_958(&Arr::of(vec![208.0, 244.0, 250.0]), z_6883), self.f_A_958(&Arr::of(vec![212.0, 242.0, 252.0]), z_6883), self.f_A_958(&Arr::of(vec![152.0, 212.0, 240.0]), z_6883), self.f_A_958(&Arr::of(vec![92.0, 164.0, 216.0]), z_6883), self.f_A_958(&Arr::of(vec![120.0, 188.0, 220.0]), z_6883), s1_6887.clone(), self.f_A_958(&Arr::of(vec![212.0, 242.0, 252.0]), z_6883), self.f_A_958(&Arr::of(vec![152.0, 212.0, 240.0]), z_6883)]);
    }

    fn f_ground_987(&self) {
        let l_g_GM_6470 = self.g_GM_6470.sl();
        let l_g_PF_6469 = self.g_PF_6469.sl();
        let l_g_WW_6467 = self.g_WW_6467.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6893: i64 = 0;
        let mut x_6894: i64 = 0;
        let mut q_6895: f64 = f64::NAN;
        let mut p_6896: i64 = 0;
        let mut v_6897: i64 = 0;
        let mut c_6898: Arr<f64> = <Arr<f64>>::u();
        let mut r_6899: f64 = f64::NAN;
        let mut g_6900: f64 = f64::NAN;
        let mut b_6901: f64 = f64::NAN;
        let mut lim_6902: f64 = f64::NAN;
        let mut ba_6903: f64 = f64::NAN;
        let mut sl_6904: f64 = f64::NAN;
        let mut z_6905: f64 = f64::NAN;
        let mut pal_6906: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut pu_6907: Arr<f64> = <Arr<f64>>::u();
        let mut pe_6908: Arr<f64> = <Arr<f64>>::u();
        let mut su_6909: Arr<f64> = <Arr<f64>>::u();
        let mut bk_6910: Arr<f64> = <Arr<f64>>::u();
        let mut bl_6911: Arr<f64> = <Arr<f64>>::u();
        let mut wk0_6912: f64 = f64::NAN;
        let mut k_6913: f64 = f64::NAN;
        let mut zz_6914: f64 = f64::NAN;
        let mut wr_6915: f64 = f64::NAN;
        let mut wg_6916: f64 = f64::NAN;
        let mut wb_6917: f64 = f64::NAN;
        let mut u_6918: i64 = 0;
        let mut wt_6919: bool = false;
        let mut fo_6920: Arr<f64> = <Arr<f64>>::u();
        let mut fm_6921: Arr<f64> = <Arr<f64>>::u();
        let mut n_6922: f64 = f64::NAN;
        let mut ty_6923: i64 = 0;
        let mut gr_6924: Arr<f64> = <Arr<f64>>::u();
        let mut gr2_6925: Arr<f64> = <Arr<f64>>::u();
        let mut e_6926: bool = false;
        let mut th_6927: f64 = f64::NAN;
        let mut lv_6928: f64 = f64::NAN;
        let mut r1_6929: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6930: Arr<f64> = <Arr<f64>>::u();
        let mut r3_6931: Arr<f64> = <Arr<f64>>::u();
        let mut z_2_10165: i64 = 0;
        let mut z_3_10166: i64 = 0;
        let mut c_2_10173: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_10174: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_10175: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_10176: Arr<f64> = <Arr<f64>>::u();
        let mut c_6_10177: Arr<f64> = <Arr<f64>>::u();
        let mut n_3_10184: f64 = f64::NAN;
        let mut n_4_10185: f64 = f64::NAN;
        lim_6902 = (((self.g_wet_6421.get() * 60.0) + (self.g_slu_6422.get() * 20.0)) + (self.g_fld_6423.get() * 116.0));
        ba_6903 = ((self.g_wet_6421.get() * 84.0) + (self.g_S_6401.r().d[26].get() * 62.0));
        sl_6904 = (self.g_slu_6422.get() * 34.0);
        pal_6906 = <Arr<Arr<f64>>>::u();
        zz_6914 = -1.0;
        wr_6915 = self.g_WCL_6468.r().get(0);
        wg_6916 = self.g_WCL_6468.r().get(1);
        wb_6917 = self.g_WCL_6468.r().get(2);
        wt_6919 = ((lim_6902 > 2.0) || (sl_6904 > 2.0));
        fo_6920 = self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        fm_6921 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![220.0, 200.0, 204.0]), 0.1), &self.g_SK_6406.r().get(1), 0.3);
        ty_6923 = i64f(m::floor((self.g_t_6402.get() * 34.0)));
        th_6927 = self.g_S_6401.r().d[26].get();
        lv_6928 = ((64.0 - (self.g_fld_6423.get() * 8.5)) - (th_6927 * 1.5));
        r1_6929 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![180.0, 136.0, 120.0]), f64::NAN), &self.g_SK_6406.r().get(1), 0.12);
        r2_6930 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![140.0, 100.0, 112.0]), f64::NAN), &self.g_SK_6406.r().get(1), 0.12);
        r3_6931 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![240.0, 220.0, 204.0]), f64::NAN), &self.g_SK_6406.r().get(2), 0.2);
        y_6893 = 0;;
        'l1: while (y_6893 < 48) {
            z_6905 = (if (y_6893 < 22) { 0.36 } else { (if (y_6893 < 27) { 0.2 } else { (if (y_6893 < 32) { 0.1 } else { 0.0 }) }) });;
            if (z_6905 != zz_6914) {
                pal_6906 = self.f_groundPal_986(z_6905);;
                zz_6914 = z_6905;;
                pu_6907 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6406.r().get(1), &self.g_SK_6406.r().get(2), 0.35), &self.f_A_958(&Arr::of(vec![124.0, 152.0, 180.0]), z_6905), 0.4);;
                pe_6908 = (if (self.g_slu_6422.get() > 0.2) { self.f_mix_939(&pu_6907, &self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), z_6905), 0.7) } else { self.f_mix_939(&pu_6907, &self.g_SK_6406.r().get(2), 0.6) });;
                su_6909 = self.f_A_958(&Arr::of(vec![180.0, 196.0, 208.0]), z_6905);;
                bk_6910 = self.f_A_958(&Arr::of(vec![108.0, 124.0, 164.0]), z_6905);;
                bl_6911 = self.f_A_958(&Arr::of(vec![164.0, 184.0, 208.0]), z_6905);;
                gr_6924 = self.f_A_958(&Arr::of(vec![184.0, 148.0, 144.0]), z_6905);;
                gr2_6925 = self.f_A_958(&Arr::of(vec![208.0, 176.0, 160.0]), z_6905);;
            }
            wk0_6912 = ((if (y_6893 < 24) { 0.35 } else { (if (y_6893 < 34) { 0.7 } else { (0.95 - (((y_6893 - 34) as f64) * 0.02)) }) }) * self.g_WCL_6468.r().get(3));;
            x_6894 = 0;; q_6895 = self.g_V_6419.get();; u_6918 = (y_6893 * 128);;
            'l2: while (x_6894 < 128) {
                'c2: {
                    v_6897 = self.g_GRD_6441.r().getif((((y_6893 * 1200) as f64) + q_6895));;
                    l_g_GM_6470.seti(u_6918, v_6897);;
                    l_g_PF_6469.seti(u_6918, (if ((v_6897 == 5) || (v_6897 == 6)) { 2 } else { 0 }));;
                    if (v_6897 == 255) {
                        break 'c2;
                    }
                    c_6898 = pal_6906.get(v_6897);;
                    r_6899 = c_6898.get(0);;
                    g_6900 = c_6898.get(1);;
                    b_6901 = c_6898.get(2);;
                    if (wt_6919 && (v_6897 < 9)) {
                        z_2_10165 = self.g_BAR_6443.r().getif((((y_6893 * 1200) as f64) + q_6895));;
                        if ((z_2_10165 != 0) && ((z_2_10165 as f64) < ba_6903)) {
                            c_2_10173 = (if ((z_2_10165 as f64) > (ba_6903 - 7.0)) { bl_6911.clone() } else { (if (self.g_EXT_6444.r().getif((((y_6893 * 1200) as f64) + q_6895)) == 1) { (if (self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((y_6893 * 9)) & i32i(127))) << (7 & 31))) | i32i((i32f((q_6895 * 2.0)) & i32i(127))))) > 0.62) { gr2_6925.clone() } else { gr_6924.clone() }) } else { bk_6910.clone() }) });;
                            r_6899 = c_2_10173.get(0);;
                            g_6900 = c_2_10173.get(1);;
                            b_6901 = c_2_10173.get(2);;
                        }
                        e_6926 = ((th_6927 > 0.25) && (self.g_EXT_6444.r().getif((((y_6893 * 1200) as f64) + q_6895)) == 2));;
                        if e_6926 {
                            n_6922 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(((y_6893 * 2) - ty_6923)) & i32i(127))) << (7 & 31))) | i32i((i32f((q_6895 * 5.0)) & i32i(127)))));;
                            c_3_10174 = (if (n_6922 > 0.56) { fo_6920.clone() } else { fm_6921.clone() });;
                            r_6899 = (r_6899 + ((c_3_10174.get(0) - r_6899) * th_6927));;
                            g_6900 = (g_6900 + ((c_3_10174.get(1) - g_6900) * th_6927));;
                            b_6901 = (b_6901 + ((c_3_10174.get(2) - b_6901) * th_6927));;
                        }
                        z_3_10166 = self.g_PUD_6442.r().getif((((y_6893 * 1200) as f64) + q_6895));;
                        if ((!e_6926 && (z_3_10166 != 0)) && ((z_3_10166 as f64) < lim_6902)) {
                            c_4_10175 = (if ((z_3_10166 as f64) > (lim_6902 - 6.0)) { pe_6908.clone() } else { pu_6907.clone() });;
                            l_g_PF_6469.seti(u_6918, 1);;
                            r_6899 = c_4_10175.get(0);;
                            g_6900 = c_4_10175.get(1);;
                            b_6901 = c_4_10175.get(2);;
                        } else {
                            if ((z_3_10166 != 0) && ((z_3_10166 as f64) < (lim_6902 + sl_6904))) {
                                r_6899 = su_6909.get(0);;
                                g_6900 = su_6909.get(1);;
                                b_6901 = su_6909.get(2);;
                            }
                        }
                    } else {
                        if ((self.g_wet_6421.get() > 0.05) && (((v_6897 == 11) || (v_6897 == 12)) || (v_6897 > 20))) {
                            n_3_10184 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((y_6893 - ty_6923)) & i32i(127))) << (7 & 31))) | i32i((i32f((q_6895 * 5.0)) & i32i(127)))));;
                            c_5_10176 = (if (n_3_10184 > 0.52) { fo_6920.clone() } else { fm_6921.clone() });;
                            r_6899 = (r_6899 + ((c_5_10176.get(0) - r_6899) * self.g_wet_6421.get()));;
                            g_6900 = (g_6900 + ((c_5_10176.get(1) - g_6900) * self.g_wet_6421.get()));;
                            b_6901 = (b_6901 + ((c_5_10176.get(2) - b_6901) * self.g_wet_6421.get()));;
                        }
                    }
                    if ((((v_6897 > 8) && (v_6897 < 15)) && (((y_6893 + 16) as f64) > (lv_6928 - 2.0))) && (((y_6893 + 16) as f64) >= ((lv_6928 + (1.4 * m::sin(((q_6895 * 0.21) + (self.g_t_6402.get() * 3.1))))) + (0.8 * m::sin(((q_6895 * 0.5) - (self.g_t_6402.get() * 4.3))))))) {
                        n_4_10185 = (m::sin(((((q_6895 * 0.13) + ((y_6893 as f64) * 1.9)) + (self.g_t_6402.get() * 3.4)) + (4.0 * self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((y_6893 * 7)) & i32i(127))) << (7 & 31))) | i32i((i32i((i32f((q_6895 + (ty_6923 as f64))) >> (2 & 31))) & i32i(127)))))))) + (if (((y_6893 + 16) as f64) < (lv_6928 + 1.5)) { 0.5 } else { 0.0 }));;
                        c_6_10177 = (if (n_4_10185 > 0.84) { r3_6931.clone() } else { (if (n_4_10185 > (-0.25)) { r1_6929.clone() } else { r2_6930.clone() }) });;
                        r_6899 = c_6_10177.get(0);;
                        g_6900 = c_6_10177.get(1);;
                        b_6901 = c_6_10177.get(2);;
                    }
                    k_6913 = (l_g_WW_6467.get(x_6894) * wk0_6912);;
                    if ((v_6897 > 4) && (v_6897 < 8)) {
                        k_6913 = (k_6913 * 1.25);;
                    }
                    if (k_6913 > 0.01) {
                        if (k_6913 > 0.9) {
                            k_6913 = 0.9;;
                        }
                        r_6899 = (r_6899 + ((wr_6915 - r_6899) * k_6913));;
                        g_6900 = (g_6900 + ((wg_6916 - g_6900) * k_6913));;
                        b_6901 = (b_6901 + ((wb_6917 - b_6901) * k_6913));;
                    }
                    p_6896 = ((((y_6893 + 16) * 128) + x_6894) * 3);;
                    l_g_fb_5.set(p_6896, r_6899);;
                    l_g_fb_5.set((p_6896 + 1), g_6900);;
                    l_g_fb_5.set((p_6896 + 2), b_6901);;
                }
                x_6894 = x_6894 + 1; u_6918 = u_6918 + 1; q_6895 = (if (q_6895 == ((1200 - 1) as f64)) { 0.0 } else { (q_6895 + 1.0) });;
            }
            y_6893 = y_6893 + 1;
        }
    }

    fn f_topY_1008_0(&self, x_7128: i64) -> f64 {
        let mut x_7128 = x_7128;
        let mut i_7129: i64 = 0;
        x_7128 = (x_7128 - 8);;
        i_7129 = 0;;
        'l1: while (i_7129 < 5) {
            if (((x_7128 as f64) >= self.g_ROOF_6501.at(i_7129)[0]) && ((x_7128 as f64) < (self.g_ROOF_6501.at(i_7129)[0] + self.g_ROOF_6501.at(i_7129)[1]))) {
                return self.g_ROOF_6501.at(i_7129)[2];
            }
            i_7129 = i_7129 + 1;
        }
        return ((if ((x_7128 > 82) && (x_7128 < 102)) { 30 } else { (if (x_7128 > 40) { 32 } else { 99 }) }) as f64);
    }

    fn f_cloudShade_1024(&self, a_7261: f64, tr_7262: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_7263: i64 = 0;
        let mut i_7264: i64 = 0;
        let mut d_7265: f64 = f64::NAN;
        let mut m_7266: i64 = 0;
        let mut x_7267: i64 = 0;
        let mut y_7268: f64 = f64::NAN;
        let mut y0_7269: f64 = f64::NAN;
        let mut c_7270: Arr<f64> = <Arr<f64>>::u();
        let mut p_7271: f64 = f64::NAN;
        let mut d_2_10385: f64 = f64::NAN;
        c_7270 = self.f_C_1(&Arr::of(vec![48.0, 88.0, 164.0]));
        m_7266 = 0;;
        'l1: while (m_7266 < 3) {
            q_7263 = i64f(m::round(((self.g_S_6401.r().d[13].get() + ((m_7266 * 118) as f64)) - 90.0)));;
            i_7264 = 0;;
            'l2: while (i_7264 < 90) {
                'c2: {
                    x_7267 = ((q_7263 + i_7264) - 24);;
                    if ((x_7267 < 0) || (x_7267 >= 128)) {
                        break 'c2;
                    }
                    y0_7269 = (if (tr_7262 != 0) { m::min(self.f_topY_1008_0(x_7267), 50.0) } else { 39.0 });;
                    y_7268 = y0_7269;;
                    'l3: while (y_7268 < ((if (tr_7262 != 0) { 54 } else { 64 }) as f64)) {
                        'c3: {
                            d_7265 = ((i_7264 as f64) - ((y_7268 - 30.0) * 0.8));;
                            if ((d_7265 < 0.0) || (d_7265 > 62.0)) {
                                break 'c3;
                            }
                            d_2_10385 = ((0.34 * a_7261) * m::min(m::min(m::min(1.0, (d_7265 / 7.0)), ((62.0 - d_7265) / 7.0)), (if (tr_7262 != 0) { 1.0 } else { ((y_7268 - 38.0) / 5.0) })));;
                            p_7271 = (((y_7268 * 128.0) + (x_7267 as f64)) * 3.0);;
                            { let t0 = p_7271; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_7270.get(0) - (l_g_fb_5.getif(p_7271) as f64)) * d_2_10385)); l_g_fb_5.setf(t0, t2);  };
                            { let t3 = (p_7271 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_7270.get(1) - (l_g_fb_5.getif((p_7271 + 1.0)) as f64)) * d_2_10385)); l_g_fb_5.setf(t3, t5);  };
                            { let t6 = (p_7271 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_7270.get(2) - (l_g_fb_5.getif((p_7271 + 2.0)) as f64)) * d_2_10385)); l_g_fb_5.setf(t6, t8);  };
                        }
                        y_7268 = y_7268 + 1.0;
                    }
                }
                i_7264 = i_7264 + 1;
            }
            m_7266 = m_7266 + 1;
        }
    }

    fn f_spr_954(&self, rows_6630: &Arr<Sym>, pal_6631: &R<S36>, x_6632: i64, y_6633: i64, flip_6634: f64) {
        let mut i_6635: i64 = 0;
        let mut j_6636: i64 = 0;
        let mut r_6637: Sym = Sym(0);
        let mut n_6638: i64 = 0;
        let mut q_6639: Arr<f64> = <Arr<f64>>::u();
        j_6636 = 0;;
        'l1: while (j_6636 < rows_6630.len()) {
            r_6637 = rows_6630.get(j_6636);;
            n_6638 = self.st.len(r_6637);;
            i_6635 = 0;;
            'l2: while (i_6635 < n_6638) {
                if ({ let a_ = pal_6631.dg(self.st.char_at(r_6637, ((if tr(flip_6634) { ((n_6638 - 1) - i_6635) } else { i_6635 }) as f64))); q_6639 = a_.clone(); a_ }).some() {
                    self.f_px_942_1((x_6632 + i_6635), (y_6633 + j_6636), &q_6639, f64::NAN);
                }
                i_6635 = i_6635 + 1;
            }
            j_6636 = j_6636 + 1;
        }
    }

    fn f_reindeer_997(&self) {
        let mut i_7005: i64 = 0;
        let mut e_7006: R<S35> = <R<S35>>::u();
        let mut x_7007: i64 = 0;
        let mut p_7008: R<S36> = <R<S36>>::u();
        let mut z_7009: f64 = f64::NAN;
        z_7009 = 0.15;
        i_7005 = 0;;
        'l1: while (i_7005 < 3) {
            'c1: {
                e_7006 = self.g_RD_6487.get(i_7005);;
                x_7007 = self.f_X0_988_0(e_7006.o_.get());;
                if ((x_7007 < (-12)) || (x_7007 > (128 + 2))) {
                    break 'c1;
                }
                p_7008 = { let t0: Arr<f64> = self.f_A_958(&Arr::of(vec![128.0, 108.0, 148.0]), z_7009); let t1: Arr<f64> = self.f_A_958(&e_7006.c_.get(), z_7009); let t2: Arr<f64> = self.f_A_958(&e_7006.w_.get(), z_7009); let t3: Arr<f64> = self.f_A_958(&Arr::of(vec![76.0, 68.0, 104.0]), z_7009); let t4: Arr<f64> = self.f_A_958(&Arr::of(vec![140.0, 124.0, 156.0]), z_7009); R::new(S36 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4)], x: Default::default() }) };;
                self.f_spr_954(&e_7006.r_.get(), &p_7008, x_7007, (45 - e_7006.r_.r().len()), e_7006.g_.get());
            }
            i_7005 = i_7005 + 1;
        }
    }

    fn f_poles_993(&self) {
        let mut o_6975: i64 = 0;
        let mut x_6976: i64 = 0;
        let mut c_6977: Arr<f64> = <Arr<f64>>::u();
        c_6977 = self.f_A_958(&Arr::of(vec![160.0, 148.0, 180.0]), 0.2);
        o_6975 = 52;;
        'l1: while (o_6975 < 1200) {
            'c1: {
                if (((o_6975 > (760 - 6)) && (o_6975 < (940 + 6))) || ((o_6975 > 640) && (o_6975 < 712))) {
                    break 'c1;
                }
                x_6976 = self.f_X0_988_1(o_6975);;
                if ((x_6976 < (-3)) || (x_6976 > (128 + 3))) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6976, 25, 22, &c_6977, f64::NAN);
                self.f_hl_943_0((x_6976 - 2), 25, 5, &c_6977, f64::NAN);
                if (self.g_cap_6425.get() > 0.4) {
                    self.f_hl_943_0((x_6976 - 2), 24, 5, &self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), 0.1), f64::NAN);
                }
            }
            o_6975 = (o_6975 + 82);;
        }
    }

    fn f_plume_998(&self, x0_7010: i64, y0_7011: i64, len_7012: i64, h0_7013: f64, gr_7014: f64, rise_7015: f64, sc_7016: f64, sp_7017: f64, sd_7018: i64, a_7019: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7020: i64 = 0;
        let mut x_7021: i64 = 0;
        let mut y_7022: i64 = 0;
        let mut c_7023: f64 = f64::NAN;
        let mut h_7024: f64 = f64::NAN;
        let mut e_7025: f64 = f64::NAN;
        let mut n_7026: f64 = f64::NAN;
        let mut q_7027: f64 = f64::NAN;
        let mut ya_7028: i64 = 0;
        let mut yb_7029: i64 = 0;
        let mut col_7030: Arr<f64> = <Arr<f64>>::u();
        let mut p_7031: i64 = 0;
        let mut off_7032: i64 = 0;
        let mut u_7033: f64 = f64::NAN;
        let mut p_2_10226: i64 = 0;
        off_7032 = i64f(m::floor((self.g_t_6402.get() * sp_7017)));
        i_7020 = 0;;
        'l1: while (i_7020 < len_7012) {
            'c1: {
                x_7021 = (x0_7010 + i_7020);;
                if (x_7021 < 0) {
                    break 'c1;
                }
                if (x_7021 >= 128) {
                    break 'l1;
                }
                u_7033 = ((i_7020 as f64) / (len_7012 as f64));;
                c_7023 = ((y0_7011 as f64) - (rise_7015 * (1.0 - m::exp((((-i_7020) as f64) / sc_7016)))));;
                h_7024 = ((h0_7013 + (gr_7014 * m::pow((i_7020 as f64), 0.7))) * (0.82 + (0.22 * m::sin((((i_7020 as f64) - (self.g_t_6402.get() * sp_7017)) * 0.3)))));;
                ya_7028 = 0.max(i64f(m::floor((c_7023 - (h_7024 * 1.3)))));;
                yb_7029 = 63.min(i64f(m::ceil((c_7023 + (h_7024 * 1.2)))));;
                y_7022 = ya_7028;;
                'l2: while (y_7022 <= yb_7029) {
                    'c2: {
                        e_7025 = (((y_7022 as f64) - c_7023) / h_7024);;
                        n_7026 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((y_7022 + sd_7018)) & i32i(127))) << (7 & 31))) | i32i((i32i((i_7020 - off_7032)) & i32i(127)))));;
                        q_7027 = (((1.1 - (e_7025 * e_7025)) + ((n_7026 - 0.5) * 1.7)) - ((u_7033 * u_7033) * 0.9));;
                        if (q_7027 < 0.3) {
                            break 'c2;
                        }
                        e_7025 = (e_7025 + ((n_7026 - 0.5) * 0.7));;
                        col_7030 = self.g_TS_6489.r().get((if (e_7025 > 0.45) { 3 } else { (if (e_7025 > 0.05) { 2 } else { (if (e_7025 > (-0.4)) { 1 } else { 0 }) }) }));;
                        if (a_7019 < 1.0) {
                            p_7031 = (((y_7022 * 128) + x_7021) * 3);;
                            { let t0 = p_7031; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_7030.get(0) - (l_g_fb_5.geti(p_7031) as f64)) * a_7019)); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (p_7031 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_7030.get(1) - (l_g_fb_5.geti((p_7031 + 1)) as f64)) * a_7019)); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (p_7031 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_7030.get(2) - (l_g_fb_5.geti((p_7031 + 2)) as f64)) * a_7019)); l_g_fb_5.set(t6, t8);  };
                        } else {
                            p_2_10226 = (((y_7022 * 128) + x_7021) * 3);;
                            l_g_fb_5.set(p_2_10226, col_7030.get(0));;
                            l_g_fb_5.set((p_2_10226 + 1), col_7030.get(1));;
                            l_g_fb_5.set((p_2_10226 + 2), col_7030.get(2));;
                        }
                    }
                    y_7022 = y_7022 + 1;
                }
            }
            i_7020 = i_7020 + 1;
        }
    }

    fn f_smoke_999(&self, x_7034: i64, y_7035: i64) {
        let mut w_7036: f64 = f64::NAN;
        w_7036 = (5.0 + (46.0 * self.g_WD_6414.get()));
        self.f_plume_998(x_7034, y_7035, 26, 1.2, 0.22, self.f_clamp_936_0((130.0 / w_7036), 3, 12), (3.0 + (w_7036 * 0.25)), w_7036, 40, 0.9);
    }

    fn f_dl_946_0(&self, x0_6586: i64, y0_6587: i64, x1_6588: i64, y1_6589: i64, c_6590: &Arr<f64>, w_6591: i64, a_6592: f64) {
        let mut n_6593: i64 = 0;
        let mut i_6594: i64 = 0;
        let mut x0_2_9979: i64 = 0;
        let mut y0_2_9980: i64 = 0;
        let mut x1_2_9981: i64 = 0;
        let mut y1_2_9982: i64 = 0;
        x0_2_9979 = x0_6586;;
        y0_2_9980 = y0_6587;;
        x1_2_9981 = x1_6588;;
        y1_2_9982 = y1_6589;;
        n_6593 = (((x1_2_9981 - x0_2_9979).abs()).max((y1_2_9982 - y0_2_9980).abs())).max(1);
        i_6594 = 0;;
        'l1: while (i_6594 <= n_6593) {
            self.f_rect_941_0(i64f(m::round(((x0_2_9979 as f64) + ((((x1_2_9981 - x0_2_9979) * i_6594) as f64) / (n_6593 as f64))))), i64f(m::round(((y0_2_9980 as f64) + ((((y1_2_9982 - y0_2_9980) * i_6594) as f64) / (n_6593 as f64))))), { let t0 = w_6591; if (t0 != 0) { t0 } else { 1 } }, 1, &c_6590, a_6592);
            i_6594 = i_6594 + 1;
        }
    }

    fn f_fall_995(&self, x_6995: i64, y0_6996: i64, y1_6997: i64, a_6998: f64) {
        let mut y_6999: i64 = 0;
        let mut c_7000: Arr<f64> = <Arr<f64>>::u();
        c_7000 = self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        y_6999 = y0_6996;;
        'l1: while (y_6999 < y1_6997) {
            if (self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((y_6999 - i64f(m::floor((self.g_t_6402.get() * 40.0))))) & i32i(127))) << (7 & 31))) | i32i((i32i((x_6995 * 9)) & i32i(127))))) > 0.36) {
                self.f_px_942_1((x_6995 + (i32i((y_6999 - y0_6996)) >> (4 & 31))), y_6999, &c_7000, a_6998);
            }
            y_6999 = y_6999 + 1;
        }
    }

    fn f_station_994(&self, at_6980: i64, kind_6981: i64) {
        let mut x_6982: i64 = 0;
        let mut i_6983: i64 = 0;
        let mut n_6984: f64 = f64::NAN;
        let mut sn_6985: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6986: Arr<f64> = <Arr<f64>>::u();
        let mut w1c_6987: Arr<f64> = <Arr<f64>>::u();
        let mut w2c_6988: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6989: Arr<f64> = <Arr<f64>>::u();
        let mut lx_6990: i64 = 0;
        let mut pl_6991: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6992: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6993: Arr<f64> = <Arr<f64>>::u();
        let mut k_6994: i64 = 0;
        let mut n_2_10206: i64 = 0;
        let mut n_3_10207: i64 = 0;
        let mut i_2_10208: i64 = 0;
        let mut i_3_10209: i64 = 0;
        let mut i_4_10210: i64 = 0;
        let mut i_5_10211: i64 = 0;
        x_6982 = self.f_X0_988_1(at_6980);
        n_6984 = self.f_clamp_936_2((self.g_LMP_6409.get() * 1.1), 0.0, 1.0);
        sn_6985 = self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), 0.05);
        s2_6986 = self.f_A_958(&Arr::of(vec![204.0, 220.0, 244.0]), 0.05);
        w1c_6987 = self.f_A_958(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![72.0, 164.0, 176.0]), Arr::of(vec![228.0, 180.0, 104.0]), Arr::of(vec![168.0, 180.0, 220.0])])).get(kind_6981), 0.08);
        w2c_6988 = self.f_A_958(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![52.0, 132.0, 152.0]), Arr::of(vec![200.0, 144.0, 88.0]), Arr::of(vec![132.0, 148.0, 200.0])])).get(kind_6981), 0.08);
        rf_6989 = self.f_A_958(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![92.0, 100.0, 144.0]), Arr::of(vec![140.0, 100.0, 132.0]), Arr::of(vec![76.0, 116.0, 136.0])])).get(kind_6981), 0.08);
        lx_6990 = (x_6982 + (if (kind_6981 == 1) { 42 } else { 3 }));
        pl_6991 = self.f_A_958(&Arr::of(vec![176.0, 160.0, 184.0]), 0.05);
        wd_6992 = self.f_A_958(&Arr::of(vec![168.0, 132.0, 156.0]), 0.08);
        k_6994 = (1 + i64f(m::round((self.g_cap_6425.get() * 2.4))));
        if ((x_6982 > (128 + 6)) || (x_6982 < (-90))) {
            return;
        }
        wl_6993 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), &Arr::of(vec![255.0, 216.0, 120.0]), n_6984);;
        self.f_rect_941_0(x_6982, 46, 78, 2, &pl_6991, f64::NAN);
        if (self.g_cap_6425.get() > 0.2) {
            self.f_hl_943_0(x_6982, 45, 78, &sn_6985, f64::NAN);
        }
        self.f_rect_941_0((x_6982 + 8), 32, 28, 13, &w1c_6987, f64::NAN);
        i_6983 = 0;;
        'l1: while (i_6983 < 7) {
            self.f_vl_944_0(((x_6982 + 10) + (i_6983 * 4)), 33, 12, &w2c_6988, f64::NAN);
            i_6983 = i_6983 + 1;
        }
        self.f_hl_943_0((x_6982 + 8), 32, 28, &w2c_6988, f64::NAN);
        i_2_10208 = 0;;
        'l2: while (i_2_10208 < 6) {
            self.f_hl_943_0(((x_6982 + 11) - i_2_10208), (26 + i_2_10208), (22 + (i_2_10208 * 2)), &rf_6989, f64::NAN);
            i_2_10208 = i_2_10208 + 1;
        }
        if (self.g_cap_6425.get() > 0.15) {
            i_3_10209 = 0;;
            'l3: while (i_3_10209 < k_6994) {
                self.f_hl_943_0(((x_6982 + 12) - i_3_10209), (25 + i_3_10209), (20 + (i_3_10209 * 2)), &(if (i_3_10209 == (k_6994 - 1)) { s2_6986.clone() } else { sn_6985.clone() }), f64::NAN);
                i_3_10209 = i_3_10209 + 1;
            }
        }
        self.f_rect_941_0((x_6982 + 29), 21, 4, 6, &self.f_A_958(&Arr::of(vec![200.0, 116.0, 132.0]), 0.08), f64::NAN);
        self.f_hl_943_0((x_6982 + 28), 20, 6, &(if (self.g_cap_6425.get() > 0.2) { sn_6985.clone() } else { rf_6989.clone() }), f64::NAN);
        i_4_10210 = 0;;
        'l4: while (i_4_10210 < 2) {
            self.f_rect_941_0(((x_6982 + 11) + (i_4_10210 * 14)), 35, 7, 6, &self.f_A_958(&Arr::of(vec![255.0, 244.0, 228.0]), 0.05), f64::NAN);
            self.f_rect_941_0(((x_6982 + 12) + (i_4_10210 * 14)), 36, 5, 4, &wl_6993, f64::NAN);
            self.f_vl_944_0(((x_6982 + 14) + (i_4_10210 * 14)), 36, 4, &self.f_A_958(&Arr::of(vec![255.0, 244.0, 228.0]), 0.05), f64::NAN);
            if (n_6984 > 0.1) {
                self.f_glow_947_0(((x_6982 + 14) + (i_4_10210 * 14)), 38, 9, &Arr::of(vec![255.0, 176.0, 80.0]), ((0.42 * n_6984) * (1.0 - (0.6 * self.g_D_6398.get()))));
            }
            i_4_10210 = i_4_10210 + 1;
        }
        self.f_rect_941_0((x_6982 + 20), 36, 4, 9, &w2c_6988, f64::NAN);
        self.f_smoke_999((x_6982 + 31), 19);
        self.f_vl_944_0(lx_6990, 33, 13, &self.f_A_958(&Arr::of(vec![96.0, 104.0, 144.0]), 0.05), f64::NAN);
        self.f_hl_943_0((lx_6990 - 1), 28, 3, &self.f_A_958(&Arr::of(vec![96.0, 104.0, 144.0]), 0.05), f64::NAN);
        self.f_rect_941_0((lx_6990 - 1), 29, 3, 3, &self.f_mix_939(&self.f_A_958(&Arr::of(vec![240.0, 240.0, 244.0]), 0.05), &Arr::of(vec![255.0, 240.0, 176.0]), n_6984), f64::NAN);
        self.f_hl_943_0((lx_6990 - 1), 32, 3, &self.f_A_958(&Arr::of(vec![96.0, 104.0, 144.0]), 0.05), f64::NAN);
        if (n_6984 > 0.1) {
            self.f_glow_947_0(lx_6990, 30, 10, &Arr::of(vec![255.0, 184.0, 88.0]), ((0.5 * n_6984) * (1.0 - (0.5 * self.g_D_6398.get()))));
        }
        if (kind_6981 != 0) {
            if (kind_6981 == 1) {
                self.f_rect_941_0((x_6982 + 50), 39, 14, 6, &wd_6992, f64::NAN);
                self.f_hl_943_0((x_6982 + 50), 38, 14, &(if (self.g_cap_6425.get() > 0.2) { sn_6985.clone() } else { rf_6989.clone() }), f64::NAN);
            }
            return;
        }
        i_5_10211 = (x_6982 + 56);;
        self.f_dl_946_0((i_5_10211 - 5), 45, (i_5_10211 - 3), 30, &wd_6992, 1, f64::NAN);
        self.f_dl_946_0((i_5_10211 + 6), 45, (i_5_10211 + 4), 30, &wd_6992, 1, f64::NAN);
        self.f_vl_944_0(i_5_10211, 30, 15, &wd_6992, f64::NAN);
        self.f_vl_944_0((i_5_10211 + 1), 30, 15, &self.f_scl_940(&wd_6992, 0.86), f64::NAN);
        self.f_hl_943_0((i_5_10211 - 5), 38, 11, &wd_6992, f64::NAN);
        self.f_rect_941_0((i_5_10211 - 8), 19, 18, 11, &self.f_A_958(&Arr::of(vec![216.0, 140.0, 128.0]), 0.08), f64::NAN);
        self.f_rect_941_0((i_5_10211 + 3), 19, 7, 11, &self.f_A_958(&Arr::of(vec![184.0, 112.0, 128.0]), 0.08), f64::NAN);
        self.f_hl_943_0((i_5_10211 - 8), 22, 18, &rf_6989, f64::NAN);
        self.f_hl_943_0((i_5_10211 - 8), 27, 18, &rf_6989, f64::NAN);
        n_2_10206 = 0;;
        'l5: while (n_2_10206 < 5) {
            self.f_hl_943_0(((i_5_10211 - 9) + (n_2_10206 * 2)), (18 - n_2_10206), (20 - (n_2_10206 * 4)), &(if (n_2_10206 > (4 - k_6994)) { sn_6985.clone() } else { (if (n_2_10206 == (4 - k_6994)) { s2_6986.clone() } else { rf_6989.clone() }) }), f64::NAN);
            n_2_10206 = n_2_10206 + 1;
        }
        self.f_dl_946_0((i_5_10211 - 9), 28, (i_5_10211 - 13), 33, &rf_6989, 1, f64::NAN);
        if (self.g_wet_6421.get() > 0.3) {
            self.f_fall_995((i_5_10211 - 8), 30, 45, (0.8 * self.g_wet_6421.get()));
        }
        if (self.g_slu_6422.get() > 0.3) {
            n_3_10207 = 0;;
            'l6: while (n_3_10207 < 5) {
                self.f_vl_944_0(((i_5_10211 - 7) + (n_3_10207 * 4)), 30, (1 + i64f(m::round((self.g_slu_6422.get() * (1.0 + (2.0 * self.f_hsh_938_0(((n_3_10207 as f64) * 2.1)))))))), &sn_6985, f64::NAN);
                n_3_10207 = n_3_10207 + 1;
            }
        }
    }

    fn f_signal_996(&self, i_7001: i64) {
        let mut x_7002: i64 = 0;
        let mut c_7003: Arr<f64> = <Arr<f64>>::u();
        let mut g_7004: f64 = f64::NAN;
        x_7002 = self.f_X0_988_0(vg(&self.g_SIGO_6396, i_7001));
        c_7003 = self.f_A_958(&Arr::of(vec![96.0, 104.0, 144.0]), 0.03);
        g_7004 = self.g_S_6401.r().sg_.r().get(i_7001);
        if ((x_7002 < (-8)) || (x_7002 > (128 + 8))) {
            return;
        }
        self.f_vl_944_0(x_7002, 24, 23, &c_7003, f64::NAN);
        self.f_vl_944_0((x_7002 + 1), 24, 23, &self.f_scl_940(&c_7003, 0.85), f64::NAN);
        self.f_rect_941_0((x_7002 - 2), 14, 6, 11, &c_7003, f64::NAN);
        if (self.g_cap_6425.get() > 0.2) {
            self.f_hl_943_0((x_7002 - 2), 13, 6, &self.f_A_958(&Arr::of(vec![248.0, 251.0, 255.0]), 0.05), f64::NAN);
        }
        self.f_rect_941_0(x_7002, 16, 2, 3, &(if (g_7004 < 0.5) { Arr::of(vec![255.0, 76.0, 72.0]) } else { self.f_mix_939(&c_7003, &Arr::of(vec![128.0, 56.0, 72.0]), 0.5) }), f64::NAN);
        self.f_rect_941_0(x_7002, 20, 2, 3, &(if (g_7004 > 0.5) { Arr::of(vec![88.0, 240.0, 160.0]) } else { self.f_mix_939(&c_7003, &Arr::of(vec![40.0, 104.0, 88.0]), 0.5) }), f64::NAN);
        self.f_glow_947_0(x_7002, (if (g_7004 < 0.5) { 17 } else { 21 }), (8 + i64f(m::round((self.g_HZ_6410.get() * 5.0)))), &(if (g_7004 < 0.5) { Arr::of(vec![255.0, 64.0, 64.0]) } else { Arr::of(vec![48.0, 224.0, 144.0]) }), (((0.5 - (0.2 * self.g_D_6398.get())) * m::abs((g_7004 - 0.5))) * 2.0));
    }

    fn f_drift_1004(&self, front_7086: bool) {
        let mut a_7087: f64 = f64::NAN;
        let mut x_7088: i64 = 0;
        let mut y_7089: i64 = 0;
        let mut g_7091: f64 = f64::NAN;
        let mut c_7092: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7093: Arr<f64> = <Arr<f64>>::u();
        let mut b_7094: i64 = 0;
        let mut sp_7095: i64 = 0;
        let mut n_7096: f64 = f64::NAN;
        let mut o_7097: i64 = 0;
        let mut q_7098: f64 = f64::NAN;
        let mut H0_7099: i64 = 0;
        a_7087 = self.f_clamp_936_0(((self.g_w1_6404.r().d[4].get() + (self.g_w1_6404.r().d[10].get() * 1.1)) - 0.05), 0, 1);
        c_7092 = self.g_FT3_6495.r().get(0);
        c2_7093 = self.g_FT3_6495.r().get(1);
        b_7094 = (if front_7086 { 63 } else { 49 });
        sp_7095 = (if front_7086 { 88 } else { 66 });
        o_7097 = i64f(m::floor((self.g_t_6402.get() * (sp_7095 as f64))));
        H0_7099 = i64f(m::round((((if front_7086 { 11 } else { 13 }) as f64) * (1.0 + (0.5 * self.g_w1_6404.r().d[10].get())))));
        if (a_7087 < 0.03) {
            return;
        }
        x_7088 = 0;;
        'l1: while (x_7088 < 128) {
            g_7091 = (a_7087 * (0.35 + (0.65 * self.f_gust_960_0(x_7088))));;
            y_7089 = 0;;
            'l2: while (y_7089 < H0_7099) {
                'c2: {
                    n_7096 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(((y_7089 * 11) + (if front_7086 { 5 } else { 60 }))) & i32i(127))) << (7 & 31))) | i32i((i32i((i32i(((x_7088 - o_7097) - (y_7089 * 9))) >> (2 & 31))) & i32i(127)))));;
                    q_7098 = ((g_7091 * (1.15 - ((y_7089 as f64) / (H0_7099 as f64)))) + (((n_7096 - 0.5) * 0.9) * (1.0 - ((0.5 * (y_7089 as f64)) / (H0_7099 as f64)))));;
                    if (q_7098 < 0.62) {
                        break 'c2;
                    }
                    self.f_px_942_1(x_7088, (b_7094 - y_7089), &(if (q_7098 > 0.8) { c_7092.clone() } else { c2_7093.clone() }), 0.92);
                }
                y_7089 = y_7089 + 1;
            }
            x_7088 = x_7088 + 1;
        }
    }

    fn f_leg_1007(&self, x0_7116: i64, y0_7117: i64, x1_7118: i64, y1_7119: i64, c_7120: &Arr<f64>, w_7121: i64) {
        let l_g_GM_6470 = self.g_GM_6470.sl();
        let mut n_7122: i64 = 0;
        let mut k_7123: i64 = 0;
        let mut xx_7124: i64 = 0;
        let mut yy_7125: i64 = 0;
        let mut v_7126: i64 = 0;
        let mut j_7127: i64 = 0;
        n_7122 = ((y1_7119 - y0_7117).abs()).max((x1_7118 - x0_7116).abs());
        k_7123 = 0;;
        'l1: while (k_7123 <= n_7122) {
            xx_7124 = i64f(m::round(((x0_7116 as f64) + ((((x1_7118 - x0_7116) * k_7123) as f64) / (n_7122 as f64)))));;
            yy_7125 = i64f(m::round(((y0_7117 as f64) + ((((y1_7119 - y0_7117) * k_7123) as f64) / (n_7122 as f64)))));;
            j_7127 = 0;;
            'l2: while (j_7127 < w_7121) {
                'c2: {
                    if (((xx_7124 + j_7127) < 0) || ((xx_7124 + j_7127) >= 128)) {
                        break 'c2;
                    }
                    v_7126 = l_g_GM_6470.geti(((((yy_7125 - 16) * 128) + xx_7124) + j_7127));;
                    if ((v_7126 > 8) && (v_7126 < 15)) {
                        self.f_px_942_1((xx_7124 + j_7127), yy_7125, &c_7120, f64::NAN);
                    }
                }
                j_7127 = j_7127 + 1;
            }
            k_7123 = k_7123 + 1;
        }
    }

    fn f_track_1006(&self) {
        let mut x_7102: i64 = 0;
        let mut o_7103: f64 = f64::NAN;
        let mut r_7104: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7105: Arr<f64> = <Arr<f64>>::u();
        let mut sl_7106: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7107: Arr<f64> = <Arr<f64>>::u();
        let mut b1_7108: Arr<f64> = <Arr<f64>>::u();
        let mut b2_7109: Arr<f64> = <Arr<f64>>::u();
        let mut b3_7110: Arr<f64> = <Arr<f64>>::u();
        let mut X_7112: i64 = 0;
        let mut i_7113: i64 = 0;
        let mut e_7114: i64 = 0;
        r_7104 = self.f_A_958(&Arr::of(vec![234.0, 240.0, 252.0]), f64::NAN);
        r2_7105 = self.f_A_958(&Arr::of(vec![120.0, 132.0, 172.0]), f64::NAN);
        sl_7106 = self.f_A_958(&Arr::of(vec![140.0, 120.0, 152.0]), f64::NAN);
        sh_7107 = self.f_A_958(&Arr::of(vec![196.0, 212.0, 240.0]), f64::NAN);
        b1_7108 = self.f_A_958(&Arr::of(vec![184.0, 144.0, 160.0]), f64::NAN);
        b2_7109 = self.f_A_958(&Arr::of(vec![140.0, 108.0, 140.0]), f64::NAN);
        b3_7110 = self.f_A_958(&Arr::of(vec![220.0, 180.0, 176.0]), f64::NAN);
        x_7102 = 0;;
        'l1: while (x_7102 < 128) {
            o_7103 = (self.g_V_6419.get() + (x_7102 as f64));;
            if (o_7103 >= 1200.0) {
                o_7103 = (o_7103 - 1200.0);;
            }
            self.f_px_942_1(x_7102, 50, &r_7104, f64::NAN);
            if ((o_7103 > ((760 + 4) as f64)) && (o_7103 < ((940 - 4) as f64))) {
                self.f_px_942_1(x_7102, 51, &r2_7105, f64::NAN);
                self.f_px_942_1(x_7102, 52, &(if ((o_7103 % 5.0) < 2.0) { b2_7109.clone() } else { b3_7110.clone() }), f64::NAN);
                self.f_px_942_1(x_7102, 53, &b1_7108, f64::NAN);
                self.f_px_942_1(x_7102, 54, &b2_7109, f64::NAN);
            } else {
                self.f_px_942_1(x_7102, 51, &(if ((o_7103 % 6.0) < 3.0) { sl_7106.clone() } else { r2_7105.clone() }), f64::NAN);
                self.f_px_942_1(x_7102, 52, &(if ((o_7103 % 6.0) < 3.0) { self.f_scl_940(&sl_7106, 0.85) } else { sh_7107.clone() }), f64::NAN);
            }
            x_7102 = x_7102 + 1;
        }
        X_7112 = self.f_X0_988_1(760);;
        if ((X_7112 > 128) || (X_7112 < (-182))) {
            return;
        }
        i_7113 = 0;;
        'l2: while (i_7113 < 7) {
            'c2: {
                e_7114 = ((X_7112 + 12) + (i_7113 * 26));;
                if ((e_7114 < (-30)) || (e_7114 > (128 + 6))) {
                    break 'c2;
                }
                if (i_7113 < 6) {
                    self.f_leg_1007((e_7114 + 3), 55, (e_7114 + 25), 63, &b2_7109, 1);
                    self.f_leg_1007((e_7114 + 25), 55, (e_7114 + 3), 63, &b2_7109, 1);
                }
                self.f_leg_1007(e_7114, 55, (e_7114 - 1), 63, &b1_7108, 2);
                self.f_leg_1007((e_7114 + 3), 55, (e_7114 + 5), 63, &b2_7109, 2);
            }
            i_7113 = i_7113 + 1;
        }
    }

    fn f_shadows_1015(&self) {
        let l_g_GM_6470 = self.g_GM_6470.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7199: f64 = f64::NAN;
        let mut sk_7200: f64 = f64::NAN;
        let mut x_7201: i64 = 0;
        let mut y_7202: i64 = 0;
        let mut sx_7203: i64 = 0;
        let mut p_7204: i64 = 0;
        let mut h_7205: f64 = f64::NAN;
        let mut c_7206: Arr<f64> = <Arr<f64>>::u();
        let mut ln_7207: f64 = f64::NAN;
        let mut p_3_10300: i64 = 0;
        a_7199 = ((((self.g_D_6398.get() * self.g_SUN_6412.get()) * 0.34) + ((self.g_U_6399.get() * self.g_SUN_6412.get()) * 0.5)) + ((self.g_N_6400.get() * self.g_MOON_6413.get()) * 0.42));
        sk_7200 = ((0.55 * self.g_U_6399.get()) * self.g_SUN_6412.get());
        c_7206 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![108.0, 140.0, 208.0]), f64::NAN), &Arr::of(vec![40.0, 64.0, 124.0]), (0.2 + (0.3 * (self.g_U_6399.get() + self.g_N_6400.get()))));
        ln_7207 = (3.2 - ((1.3 * self.g_U_6399.get()) * self.g_SUN_6412.get()));
        if (a_7199 < 0.04) {
            return;
        }
        y_7202 = 52;;
        'l1: while (y_7202 < 63) {
            h_7205 = (((y_7202 - 51) as f64) * ln_7207);;
            x_7201 = 44;;
            'l2: while (x_7201 < 128) {
                'c2: {
                    sx_7203 = i64f(m::round(((x_7201 as f64) - (((y_7202 - 51) as f64) * (0.3 + (sk_7200 * 3.0))))));;
                    if ((sx_7203 < 47) || (sx_7203 > 127)) {
                        break 'c2;
                    }
                    if ((50.0 - h_7205) < self.f_topY_1008_0(sx_7203)) {
                        break 'c2;
                    }
                    p_7204 = l_g_GM_6470.geti((((y_7202 - 16) * 128) + x_7201));;
                    if ((p_7204 > 8) && (p_7204 < 15)) {
                        break 'c2;
                    }
                    p_3_10300 = (((y_7202 * 128) + x_7201) * 3);;
                    { let t0 = p_3_10300; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7206.get(0) - (l_g_fb_5.geti(p_3_10300) as f64)) * a_7199)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_3_10300 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7206.get(1) - (l_g_fb_5.geti((p_3_10300 + 1)) as f64)) * a_7199)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_3_10300 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7206.get(2) - (l_g_fb_5.geti((p_3_10300 + 2)) as f64)) * a_7199)); l_g_fb_5.set(t6, t8);  };
                }
                x_7201 = x_7201 + 1;
            }
            y_7202 = y_7202 + 1;
        }
    }

    fn f_pools_1016(&self) {
        let l_g_GM_6470 = self.g_GM_6470.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_7208: f64 = f64::NAN;
        let mut i_7209: i64 = 0;
        let mut x_7210: i64 = 0;
        let mut y_7211: i64 = 0;
        let mut e_7212: [f64; 2] = <[f64; 2]>::u();
        let mut w_7213: f64 = f64::NAN;
        let mut p_7214: i64 = 0;
        let mut q_7215: f64 = f64::NAN;
        let mut p_3_10306: i64 = 0;
        n_7208 = ((self.f_clamp_936_2(self.g_LMP_6409.get(), 0.0, 1.0) * ((self.g_U_6399.get() * 0.45) + self.g_N_6400.get())) * 0.75);
        if (n_7208 < 0.05) {
            return;
        }
        i_7209 = 0;;
        'l1: while (i_7209 < 2) {
            e_7212 = self.g_POOL_6510.get(i_7209);;
            y_7211 = 53;;
            'l2: while (y_7211 < 61) {
                w_7213 = ((e_7212[1] / 2.0) + (((y_7211 - 52) as f64) * 0.55));;
                x_7210 = i64f(m::round((e_7212[0] - w_7213)));;
                'l3: while ((x_7210 as f64) <= (e_7212[0] + w_7213)) {
                    'c3: {
                        if ((x_7210 < 0) || (x_7210 >= 128)) {
                            break 'c3;
                        }
                        p_7214 = l_g_GM_6470.geti((((y_7211 - 16) * 128) + x_7210));;
                        if ((p_7214 > 8) && (p_7214 < 15)) {
                            break 'c3;
                        }
                        q_7215 = ((n_7208 * (1.0 - (((y_7211 - 53) as f64) / 9.0))) * 0.62);;
                        q_7215 = (q_7215 * m::min(1.0, (((w_7213 + 1.0) - m::abs(((x_7210 as f64) - e_7212[0]))) / 3.0)));;
                        p_3_10306 = (((y_7211 * 128) + x_7210) * 3);;
                        { let t0 = p_3_10306; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(p_3_10306)) as f64) * q_7215)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_10306 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((200 - l_g_fb_5.geti((p_3_10306 + 1))) as f64) * q_7215)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_10306 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((124 - l_g_fb_5.geti((p_3_10306 + 2))) as f64) * q_7215)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_7210 = x_7210 + 1;
                }
                y_7211 = y_7211 + 1;
            }
            i_7209 = i_7209 + 1;
        }
    }

    fn f_np_952_2(&self, o_6619: f64, l_6620: i64, s_6621: i64, per_6622: i64) -> f64 {
        let mut n_6623: i64 = 0;
        let mut u_6624: f64 = f64::NAN;
        let mut i_6625: i64 = 0;
        let mut f_6626: f64 = f64::NAN;
        let mut f_2_9995: f64 = f64::NAN;
        n_6623 = i64f(m::round(((per_6622 as f64) / (l_6620 as f64))));
        u_6624 = (self.f_wrap_951_1(o_6619, per_6622) / (l_6620 as f64));
        i_6625 = i64f(m::floor(u_6624));
        f_6626 = (u_6624 - (i_6625 as f64));
        f_2_9995 = ((f_6626 * f_6626) * (3.0 - (2.0 * f_6626)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((((i_6625 as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), self.f_hsh_938_0(((((i_6625 + 1) as f64) % (n_6623 as f64)) + ((s_6621 * 131) as f64))), f_2_9995);
    }

    fn f_ahead_1003(&self) {
        let mut x_7078: i64 = 0;
        let mut h_7079: f64 = f64::NAN;
        let mut o_7080: f64 = f64::NAN;
        let mut y_7081: i64 = 0;
        let mut c0_7082: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7083: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7084: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_10254: i64 = 0;
        c0_7082 = self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        c1_7083 = self.f_A_958(&Arr::of(vec![212.0, 226.0, 248.0]), f64::NAN);
        c2_7084 = self.f_A_958(&Arr::of(vec![164.0, 188.0, 232.0]), f64::NAN);
        x_7078 = 0;;
        'l1: while (x_7078 < 56) {
            'c1: {
                o_7080 = (self.g_V_6419.get() + (x_7078 as f64));;
                if (o_7080 >= 1200.0) {
                    o_7080 = (o_7080 - 1200.0);;
                }
                h_7079 = ((self.g_S_6401.r().d[34].get() * (0.55 + (0.9 * self.f_np_952_2(o_7080, 24, 33, 1200)))) + (((0.max((x_7078 - 44)) as f64) * 0.35) * m::min(1.0, (self.g_S_6401.r().d[34].get() / 3.0))));;
                if (self.g_S_6401.r().d[19].get() > 0.0) {
                    h_7079 = (h_7079 + (self.f_moundH_1002((self.f_wrap_951_1(((o_7080 - self.g_S_6401.r().d[17].get()) + 200.0), 1200) - 200.0)) * (0.93 + (0.14 * self.f_hsh_938_1(i64f(m::floor((o_7080 / 3.0))))))));;
                }
                h_2_10254 = i64f(m::round(h_7079));;
                if (h_2_10254 < 1) {
                    break 'c1;
                }
                y_7081 = (52 - h_2_10254);;
                if (h_2_10254 > 4) {
                    self.f_px_942_1(x_7078, (y_7081 - 1), &c2_7084, 0.7);
                }
                self.f_vl_944_0(x_7078, y_7081, (h_2_10254 + 1), &c1_7083, f64::NAN);
                self.f_vl_944_0(x_7078, y_7081, 2.min((1 + (i32i(h_2_10254) >> (2 & 31)))), &c0_7082, f64::NAN);
                self.f_vl_944_0(x_7078, (53 - i64f(m::ceil(((h_2_10254 as f64) * (0.25 + (0.2 * self.f_np_952_2(o_7080, 12, 37, 1200))))))), i64f(m::ceil(((h_2_10254 as f64) * 0.45))), &c2_7084, f64::NAN);
                self.f_hl_943_0(x_7078, 53, 1, &c1_7083, f64::NAN);
            }
            x_7078 = x_7078 + 1;
        }
    }

    fn f_beam_1018(&self, f_7223: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7224: f64 = f64::NAN;
        let mut x_7225: i64 = 0;
        let mut y_7226: i64 = 0;
        let mut h_7227: f64 = f64::NAN;
        let mut c_7228: f64 = f64::NAN;
        let mut p_7229: i64 = 0;
        let mut q_7230: i64 = 0;
        let mut k_7231: f64 = f64::NAN;
        let mut m_7232: f64 = f64::NAN;
        let mut m_2_10320: f64 = f64::NAN;
        a_7224 = ((f_7223 * self.f_clamp_936_2(self.g_LMP_6409.get(), 0.0, 1.0)) * (((0.16 * self.g_U_6399.get()) + (0.34 * self.g_N_6400.get())) + ((0.75 * self.g_HZ_6410.get()) * (1.0 - (0.35 * self.g_D_6398.get())))));
        if (a_7224 < 0.03) {
            return;
        }
        x_7225 = 0;;
        'l1: while (x_7225 < 62) {
            q_7230 = (62 - x_7225);;
            h_7227 = (1.5 + ((q_7230 as f64) * 0.15));;
            c_7228 = (23.5 + ((q_7230 as f64) * 0.2));;
            k_7231 = (a_7224 * (1.1 - ((q_7230 as f64) / 80.0)));;
            y_7226 = 0.max(i64f(m::round((c_7228 - h_7227))));;
            'l2: while ((y_7226 as f64) <= (c_7228 + h_7227)) {
                m_7232 = (m::abs(((y_7226 as f64) - c_7228)) / h_7227);;
                m_2_10320 = (k_7231 * (if (m_7232 < 0.3) { 1.0 } else { (if (m_7232 < 0.6) { 0.66 } else { 0.3 }) }));;
                p_7229 = (((y_7226 * 128) + x_7225) * 3);;
                { let t0 = p_7229; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(p_7229)) as f64) * m_2_10320)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7229 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((232 - l_g_fb_5.geti((p_7229 + 1))) as f64) * m_2_10320)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7229 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((176 - l_g_fb_5.geti((p_7229 + 2))) as f64) * m_2_10320)); l_g_fb_5.set(t6, t8);  };
                y_7226 = y_7226 + 1;
            }
            x_7225 = x_7225 + 1;
        }
    }

    fn f_wheel_1009_0(&self, cx_7130: i64, cy_7131: i64, r_7132: i64, an_7133: f64, c_7134: &Arr<f64>, c2_7135: &Arr<f64>, hub_7136: &Arr<f64>) {
        let mut i_7137: i64 = 0;
        let mut j_7138: i64 = 0;
        let mut d_7139: i64 = 0;
        let mut rr_7140: f64 = f64::NAN;
        let mut wx_7141: f64 = f64::NAN;
        let mut wy_7142: f64 = f64::NAN;
        rr_7140 = (((r_7132 * r_7132) as f64) + ((r_7132 as f64) * 0.6));
        wx_7141 = m::cos(an_7133);
        wy_7142 = m::sin(an_7133);
        j_7138 = (-r_7132);;
        'l1: while (j_7138 <= r_7132) {
            i_7137 = (-r_7132);;
            'l2: while (i_7137 <= r_7132) {
                'c2: {
                    d_7139 = ((i_7137 * i_7137) + (j_7138 * j_7138));;
                    if ((d_7139 as f64) > rr_7140) {
                        break 'c2;
                    }
                    self.f_px_942_1((cx_7130 + i_7137), (cy_7131 + j_7138), &(if (d_7139 > (((r_7132 - 1) * (r_7132 - 1)) + 1)) { c_7134.clone() } else { (if ((r_7132 > 2) && ((((i_7137 as f64) * wx_7141) + ((j_7138 as f64) * wy_7142)) > ((r_7132 as f64) * 0.3))) { c_7134.clone() } else { c2_7135.clone() }) }), f64::NAN);
                }
                i_7137 = i_7137 + 1;
            }
            j_7138 = j_7138 + 1;
        }
        self.f_rect_941_0(cx_7130, cy_7131, 1, 1, &hub_7136, f64::NAN);
        if (r_7132 > 2) {
            self.f_px_942_1((cx_7130 + i64f(m::round((2.4 * wx_7141)))), (cy_7131 + i64f(m::round((2.4 * wy_7142)))), &hub_7136, f64::NAN);
            self.f_px_942_1((cx_7130 - 1), cy_7131, &hub_7136, f64::NAN);
        }
    }

    fn f_win_1010(&self, x_7143: i64, y_7144: i64, w_7145: i64, h_7146: i64, wl_7147: &Arr<f64>, w2_7148: &Arr<f64>, fr_7149: &Arr<f64>) {
        self.f_rect_941_0((x_7143 - 1), (y_7144 - 1), (w_7145 + 2), (h_7146 + 2), &fr_7149, f64::NAN);
        self.f_rect_941_0(x_7143, y_7144, w_7145, h_7146, &wl_7147, f64::NAN);
        self.f_hl_943_0(x_7143, ((y_7144 + h_7146) - 1), w_7145, &w2_7148, f64::NAN);
    }

    fn f_rotor_1013(&self, cx_7174: i64, cy_7175: i64, an_7176: f64, sp_7177: f64, bg_7178: &Arr<f64>, pl_7179: &Arr<Arr<f64>>, yl_7180: &Arr<Arr<f64>>, rim_7181: &Arr<f64>) {
        let mut i_7182: i64 = 0;
        let mut j_7183: i64 = 0;
        let mut u_7184: f64 = f64::NAN;
        let mut v_7185: f64 = f64::NAN;
        let mut d_7186: f64 = f64::NAN;
        let mut q_7187: f64 = f64::NAN;
        let mut n_7188: i64 = 0;
        let mut c_7189: Arr<f64> = <Arr<f64>>::u();
        let mut w_7190: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        j_7183 = (-10);;
        'l1: while (j_7183 <= 10) {
            i_7182 = (-6);;
            'l2: while (i_7182 <= 6) {
                'c2: {
                    u_7184 = ((i_7182 as f64) / 6.4);;
                    v_7185 = ((j_7183 as f64) / 10.5);;
                    d_7186 = ((u_7184 * u_7184) + (v_7185 * v_7185));;
                    if (d_7186 > 1.0) {
                        break 'c2;
                    }
                    if (d_7186 < 0.05) {
                        self.f_px_942_1((cx_7174 + i_7182), (cy_7175 + j_7183), &(if (d_7186 < 0.012) { yl_7180.get(1) } else { rim_7181.clone() }), f64::NAN);
                        break 'c2;
                    }
                    q_7187 = (self.f_wrap_951_1(((m::atan2(v_7185, u_7184) + an_7176) / (3.141592653589793 * 2.0)), 1) * 5.0);;
                    n_7188 = i64f(m::floor(q_7187));;
                    q_7187 = (q_7187 - (n_7188 as f64));;
                    w_7190 = (if (n_7188 != 0) { pl_7179.clone() } else { yl_7180.clone() });;
                    c_7189 = (if (q_7187 < 0.17) { w_7190.get(0) } else { (if (q_7187 < 0.42) { w_7190.get(1) } else { (if (q_7187 < 0.6) { w_7190.get(2) } else { (if ((q_7187 < 0.8) && (sp_7177 > 0.5)) { self.f_mix_939(&bg_7178, &w_7190.get(2), ((((0.8 - q_7187) * 2.6) * (sp_7177 - 0.5)) * 2.0)) } else { bg_7178.clone() }) }) }) });;
                    if ((((q_7187 < 0.6) && (v_7185 < (-0.45))) && (u_7184 > (-0.55))) && (u_7184 < 0.35)) {
                        c_7189 = self.f_mix_939(&c_7189, &w_7190.get(0), 0.6);;
                    }
                    if ((d_7186 > 0.9) && (q_7187 > 0.6)) {
                        c_7189 = rim_7181.clone();;
                    }
                    self.f_px_942_1((cx_7174 + i_7182), (cy_7175 + j_7183), &c_7189, f64::NAN);
                }
                i_7182 = i_7182 + 1;
            }
            j_7183 = j_7183 + 1;
        }
    }

    fn f_glow_947_1(&self, cx_6595: f64, cy_6596: f64, r_6597: f64, col_6598: &Arr<f64>, a_6599: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6600: f64 = f64::NAN;
        let mut j_6601: f64 = f64::NAN;
        let mut d_6602: f64 = f64::NAN;
        let mut x_6603: f64 = f64::NAN;
        let mut y_6604: f64 = f64::NAN;
        let mut p_6605: f64 = f64::NAN;
        let mut r2_6606: f64 = f64::NAN;
        let mut cx_2_9983: i64 = 0;
        let mut cy_2_9984: i64 = 0;
        let mut col_2_9985: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9989: f64 = f64::NAN;
        if (a_6599 < 0.02) {
            return;
        }
        col_2_9985 = self.f_C_1(&col_6598);;
        cx_2_9983 = i64f(m::round((cx_6595 + (self.g_OX_6359.get() as f64))));;
        cy_2_9984 = i64f(m::round(cy_6596));;
        r2_6606 = (r_6597 * r_6597);
        j_6601 = (-r_6597);;
        'l1: while (j_6601 <= r_6597) {
            'c1: {
                y_6604 = ((cy_2_9984 as f64) + j_6601);;
                if ((y_6604 < 0.0) || (y_6604 >= 64.0)) {
                    break 'c1;
                }
                i_6600 = (-r_6597);;
                'l2: while (i_6600 <= r_6597) {
                    'c2: {
                        x_6603 = ((cx_2_9983 as f64) + i_6600);;
                        d_6602 = ((i_6600 * i_6600) + (j_6601 * j_6601));;
                        if (((d_6602 > r2_6606) || (x_6603 < 0.0)) || (x_6603 >= 128.0)) {
                            break 'c2;
                        }
                        d_2_9989 = (a_6599 * (1.0 - (m::sqrt(d_6602) / r_6597)));;
                        p_6605 = (((y_6604 * 128.0) + x_6603) * 3.0);;
                        l_g_fb_5.setf(p_6605, m::min(255.0, ((l_g_fb_5.getif(p_6605) as f64) + (col_2_9985.get(0) * d_2_9989))));;
                        l_g_fb_5.setf((p_6605 + 1.0), m::min(255.0, ((l_g_fb_5.getif((p_6605 + 1.0)) as f64) + (col_2_9985.get(1) * d_2_9989))));;
                        l_g_fb_5.setf((p_6605 + 2.0), m::min(255.0, ((l_g_fb_5.getif((p_6605 + 2.0)) as f64) + (col_2_9985.get(2) * d_2_9989))));;
                    }
                    i_6600 = i_6600 + 1.0;
                }
            }
            j_6601 = j_6601 + 1.0;
        }
    }

    fn f_hl_943_2(&self, x_6568: i64, y_6569: i64, w_6570: i64, c_6571: [f64; 3], a_6572: f64) {
        self.f_rect_941_1(x_6568, y_6569, w_6570, 1, c_6571, a_6572);
    }

    fn f_vl_944_3(&self, x_6573: i64, y_6574: i64, h_6575: i64, c_6576: [f64; 3], a_6577: f64) {
        self.f_rect_941_1(x_6573, y_6574, 1, h_6575, c_6576, a_6577);
    }

    fn f_px_942_3(&self, x_6563: f64, y_6564: f64, c_6565: [f64; 3], a_6566: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6565 = c_6565;
        let mut p_6567: i64 = 0;
        let mut x_2_9976: i64 = 0;
        let mut y_2_9977: i64 = 0;
        x_2_9976 = i64f(m::floor((x_6563 + (self.g_OX_6359.get() as f64))));;
        y_2_9977 = i64f(m::floor(y_6564));;
        if ((((x_2_9976 < 0) || (x_2_9976 >= 128)) || (y_2_9977 < 0)) || (y_2_9977 >= 64)) {
            return;
        }
        p_6567 = (((y_2_9977 * 128) + x_2_9976) * 3);
        if (a_6566.is_nan() || (a_6566 >= 1.0)) {
            l_g_fb_5.set(p_6567, c_6565[0]);;
            l_g_fb_5.set((p_6567 + 1), c_6565[1]);;
            l_g_fb_5.set((p_6567 + 2), c_6565[2]);;
        } else {
            if (a_6566 > 0.0) {
                { let t0 = p_6567; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6565[0] - (l_g_fb_5.geti(p_6567) as f64)) * a_6566)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6567 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6565[1] - (l_g_fb_5.geti((p_6567 + 1)) as f64)) * a_6566)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6567 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6565[2] - (l_g_fb_5.geti((p_6567 + 2)) as f64)) * a_6566)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_4(&self, x_6547: i64, y_6548: f64, w_6549: i64, h_6550: i64, c_6551: [f64; 3], a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551;
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = (x_6547 + self.g_OX_6359.get());
        y0_6554 = i64f(m::floor(y_6548));
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551[0];
        g_6561 = c_6551[1];
        b_6562 = c_6551[2];
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_vl_944_4(&self, x_6573: i64, y_6574: f64, h_6575: i64, c_6576: [f64; 3], a_6577: f64) {
        self.f_rect_941_4(x_6573, y_6574, 1, h_6575, c_6576, a_6577);
    }

    fn f_roofs_1014(&self) {
        let mut i_7191: i64 = 0;
        let mut j_7192: i64 = 0;
        let mut e_7193: [f64; 4] = <[f64; 4]>::u();
        let mut h_7194: i64 = 0;
        let mut c_7195: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7196: Arr<f64> = <Arr<f64>>::u();
        let mut n_7197: f64 = f64::NAN;
        let mut m_7198: f64 = f64::NAN;
        let mut i_2_10281: i64 = 0;
        let mut i_3_10282: i64 = 0;
        let mut i_4_10283: i64 = 0;
        let mut e_3_10285: f64 = f64::NAN;
        let mut e_4_10286: [f64; 4] = <[f64; 4]>::u();
        let mut j_3_10288: f64 = f64::NAN;
        let mut j_4_10289: f64 = f64::NAN;
        let mut m_3_10291: f64 = f64::NAN;
        let mut h_3_10293: i64 = 0;
        let mut h_4_10294: f64 = f64::NAN;
        let mut h_5_10295: f64 = f64::NAN;
        c_7195 = self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15);
        c2_7196 = self.f_R_959(&Arr::of(vec![204.0, 220.0, 246.0]), 0.15);
        n_7197 = self.g_S_6401.r().d[35].get();
        i_7191 = 0;;
        'l1: while (i_7191 < 5) {
            e_7193 = self.g_ROOF_6501.get(i_7191);;
            j_7192 = 0;;
            'l2: while (((j_7192 as f64) < e_7193[1]) && ((e_7193[0] + (j_7192 as f64)) < 128.0)) {
                m_7198 = m::min(m::min(1.0, (((j_7192 + 1) as f64) / 3.0)), (if (i_7191 == 4) { 1.0 } else { ((e_7193[1] - (j_7192 as f64)) / 3.0) }));;
                h_7194 = i64f(m::round((((n_7197 * e_7193[3]) * m_7198) * (0.75 + (0.5 * self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((i_7191 * 23)) & i32i(127))) << (7 & 31))) | i32i((j_7192 * 3)))))))));;
                if (h_7194 > 0) {
                    self.f_vl_944_1((e_7193[0] + (j_7192 as f64)), (e_7193[2] - (h_7194 as f64)), h_7194, &c_7195, f64::NAN);
                    if ((h_7194 > 1) && ((j_7192 as f64) > (e_7193[1] * 0.6))) {
                        self.f_px_942_2((e_7193[0] + (j_7192 as f64)), (e_7193[2] - 1.0), &c2_7196, f64::NAN);
                    }
                }
                j_7192 = j_7192 + 1;
            }
            i_7191 = i_7191 + 1;
        }
        if (n_7197 > 1.4) {
            self.f_hl_943_0(85, (21 - 1), 0, &c_7195, f64::NAN);
            self.f_hl_943_0(91, 29, 4, &c_7195, f64::NAN);
            self.f_hl_943_0(100, 29, 3, &c_7195, f64::NAN);
        }
        m_3_10291 = self.g_slu_6422.get();;
        if (m_3_10291 > 0.05) {
            i_2_10281 = 0;;
            'l3: while (i_2_10281 < 26) {
                e_3_10285 = (vg(&([58.0, 80.0, 42.0, 102.0, 118.0]), (i_2_10281 % 5)) + ((i32f((self.f_hsh_938_0(((i_2_10281 as f64) * 2.7)) * vg(&([20.0, 10.0, 12.0, 16.0, 10.0]), (i_2_10281 % 5)))) | i32i(0)) as f64));;
                h_3_10293 = i64f(m::round((m_3_10291 * (1.0 + (4.0 * self.f_hsh_938_0(((i_2_10281 as f64) * 1.7)))))));;
                j_3_10288 = vg(&([29.0, 43.0, 27.0, 24.0, 26.0]), (i_2_10281 % 5));;
                if ((e_3_10285 < 128.0) && !(((i_2_10281 % 5) == 1) && (e_3_10285 > 84.0))) {
                    self.f_vl_944_1(e_3_10285, j_3_10288, h_3_10293, &(if ((i32i(i_2_10281) & i32i(1)) != 0) { Arr::of(vec![240.0, 250.0, 255.0]) } else { c2_7196.clone() }), 0.9);
                }
                i_2_10281 = i_2_10281 + 1;
            }
            self.f_hl_943_2(91, 31, 13, [232.0, 248.0, 255.0], (0.7 * m_3_10291));
            self.f_hl_943_2(59, 30, 19, [232.0, 248.0, 255.0], (0.5 * m_3_10291));
            self.f_vl_944_3(42, 26, 21, [232.0, 248.0, 255.0], (0.7 * m_3_10291));
            self.f_hl_943_2(104, 26, 12, [232.0, 248.0, 255.0], (0.5 * m_3_10291));
            self.f_hl_943_2(85, 31, 5, [216.0, 236.0, 255.0], (0.6 * m_3_10291));
            self.f_hl_943_2(119, 27, 8, [255.0, 255.0, 255.0], (0.5 * m_3_10291));
        }
        if (self.g_S_6401.r().d[36].get() > 0.05) {
            i_3_10282 = 0;;
            'l4: while (i_3_10282 < 26) {
                if (self.f_hsh_938_0(((i_3_10282 as f64) * 3.1)) < self.g_S_6401.r().d[36].get()) {
                    e_4_10286 = self.g_ROOF_6501.get((i_3_10282 % 5));;
                    self.f_px_942_3((e_4_10286[0] + ((i32f((self.f_hsh_938_0(((i_3_10282 as f64) * 1.9)) * e_4_10286[1])) | i32i(0)) as f64)), ((e_4_10286[2] - 1.0) - ((if ((i_3_10282 % 3) != 0) { 0 } else { 1 }) as f64)), [255.0, 255.0, 255.0], f64::NAN);
                }
                i_3_10282 = i_3_10282 + 1;
            }
        }
        if (self.g_S_6401.r().d[26].get() > 0.2) {
            h_4_10294 = self.g_S_6401.r().d[26].get();;
            i_4_10283 = 0;;
            'l5: while (i_4_10283 < 4) {
                j_4_10289 = self.f_wrap_951_1(((self.g_t_6402.get() * 0.9) + self.f_hsh_938_0(((i_4_10283 as f64) * 3.7))), 1);;
                self.f_vl_944_4((42 + (i_4_10283 * 3)), (27.0 + ((j_4_10289 * j_4_10289) * 19.0)), 2, [228.0, 244.0, 255.0], ((0.9 * h_4_10294) * (1.0 - (j_4_10289 * 0.4))));
                i_4_10283 = i_4_10283 + 1;
            }
        }
        if (self.g_wet_6421.get() > 0.2) {
            h_5_10295 = (self.g_wet_6421.get() * (0.4 + (0.6 * self.g_fld_6423.get())));;
            self.f_fall_995(80, 29, 49, (0.9 * h_5_10295));
            self.f_fall_995(101, 24, 41, (0.9 * h_5_10295));
            self.f_fall_995(118, 26, 49, (0.9 * h_5_10295));
            self.f_fall_995(57, 29, 47, (0.9 * h_5_10295));
            if (self.g_fld_6423.get() > 0.4) {
                self.f_fall_995(79, 29, 49, (0.7 * self.g_fld_6423.get()));
                self.f_fall_995(119, 26, 49, (0.7 * self.g_fld_6423.get()));
                self.f_fall_995(70, 28, 43, (0.6 * self.g_fld_6423.get()));
            }
        }
    }

    fn f_train0_1012(&self) {
        let mut L_7150: f64 = f64::NAN;
        let mut rd_7151: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7152: Arr<f64> = <Arr<f64>>::u();
        let mut r3_7153: Arr<f64> = <Arr<f64>>::u();
        let mut r4_7154: Arr<f64> = <Arr<f64>>::u();
        let mut ch_7155: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7156: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7157: Arr<f64> = <Arr<f64>>::u();
        let mut go_7158: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7159: Arr<f64> = <Arr<f64>>::u();
        let mut cr_7160: Arr<f64> = <Arr<f64>>::u();
        let mut c4_7161: Arr<f64> = <Arr<f64>>::u();
        let mut st_7162: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7163: Arr<f64> = <Arr<f64>>::u();
        let mut n_7164: f64 = f64::NAN;
        let mut wl_7165: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7166: Arr<f64> = <Arr<f64>>::u();
        let mut a_7167: f64 = f64::NAN;
        let mut i_7168: i64 = 0;
        let mut x_7169: i64 = 0;
        let mut y_7170: i64 = 0;
        let mut q_7171: f64 = f64::NAN;
        let mut i_2_10269: i64 = 0;
        let mut i_3_10270: i64 = 0;
        let mut i_4_10271: i64 = 0;
        L_7150 = 0.35;
        rd_7151 = self.f_R_959(&Arr::of(vec![240.0, 66.0, 74.0]), L_7150);
        r2_7152 = self.f_R_959(&Arr::of(vec![192.0, 44.0, 72.0]), L_7150);
        r3_7153 = self.f_R_959(&Arr::of(vec![255.0, 124.0, 104.0]), L_7150);
        r4_7154 = self.f_R_959(&Arr::of(vec![140.0, 36.0, 72.0]), L_7150);
        ch_7155 = self.f_R_959(&Arr::of(vec![76.0, 84.0, 128.0]), L_7150);
        c2_7156 = self.f_R_959(&Arr::of(vec![53.0, 60.0, 98.0]), L_7150);
        c3_7157 = self.f_R_959(&Arr::of(vec![116.0, 128.0, 168.0]), L_7150);
        go_7158 = self.f_R_959(&Arr::of(vec![255.0, 204.0, 84.0]), L_7150);
        g2_7159 = self.f_R_959(&Arr::of(vec![216.0, 152.0, 72.0]), L_7150);
        cr_7160 = self.f_R_959(&Arr::of(vec![255.0, 242.0, 220.0]), L_7150);
        c4_7161 = self.f_R_959(&Arr::of(vec![216.0, 200.0, 200.0]), L_7150);
        st_7162 = self.f_R_959(&Arr::of(vec![212.0, 220.0, 240.0]), L_7150);
        rf_7163 = self.f_R_959(&Arr::of(vec![100.0, 108.0, 152.0]), L_7150);
        n_7164 = self.f_clamp_936_2((self.g_LMP_6409.get() * 1.15), 0.0, 1.0);
        wl_7165 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![234.0, 246.0, 255.0]), 0.45), &Arr::of(vec![255.0, 220.0, 128.0]), n_7164);
        w2_7166 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6406.r().get(0), &self.g_SK_6406.r().get(1), 0.6), &Arr::of(vec![240.0, 160.0, 80.0]), n_7164);
        a_7167 = (-(self.g_S_6401.r().d[14].get()));
        self.f_rect_941_0(57, 44, 24, 2, &c2_7156, f64::NAN);
        self.f_rect_941_0(118, 44, 10, 2, &c2_7156, f64::NAN);
        self.f_hl_943_0(78, 43, 6, &c2_7156, f64::NAN);
        i_7168 = 0;;
        'l1: while (i_7168 < 3) {
            self.f_wheel_1009_0((62 + (i_7168 * 7)), 47, 2, (a_7167 * 2.0), &c3_7157, &c2_7156, &st_7162);
            i_7168 = i_7168 + 1;
        }
        self.f_wheel_1009_0(85, 47, 2, (a_7167 * 2.0), &c3_7157, &c2_7156, &st_7162);
        self.f_wheel_1009_0(124, 47, 2, (a_7167 * 2.0), &c3_7157, &c2_7156, &st_7162);
        self.f_rect_941_0(59, 29, 20, 15, &rd_7151, f64::NAN);
        self.f_vl_944_0(78, 29, 15, &r2_7152, f64::NAN);
        self.f_hl_943_0(59, 42, 20, &r2_7152, f64::NAN);
        self.f_hl_943_0(59, 43, 20, &r4_7154, f64::NAN);
        self.f_hl_943_0(59, 39, 20, &cr_7160, f64::NAN);
        self.f_rect_941_0(58, 27, 22, 2, &rf_7163, f64::NAN);
        self.f_hl_943_0(58, 28, 22, &c2_7156, f64::NAN);
        self.f_rect_941_0(59, 23, 9, 5, &rd_7151, f64::NAN);
        self.f_vl_944_0(67, 23, 5, &r2_7152, f64::NAN);
        self.f_rect_941_0(57, 21, 12, 2, &rf_7163, f64::NAN);
        self.f_win_1010(60, 24, 6, 3, &wl_7165, &w2_7166, &r2_7152);
        self.f_win_1010(62, 32, 5, 4, &wl_7165, &w2_7166, &cr_7160);
        self.f_win_1010(70, 32, 5, 4, &wl_7165, &w2_7166, &cr_7160);
        self.f_rect_941_0(74, 22, 3, 5, &ch_7155, f64::NAN);
        self.f_hl_943_0(73, 22, 5, &c3_7157, f64::NAN);
        i_2_10269 = 0;;
        'l2: while (i_2_10269 < 6) {
            self.f_vl_944_0((54 + i_2_10269), (25 + (i32i(i_2_10269) >> (1 & 31))), (24 - i_2_10269), &(if (i_2_10269 < 2) { r2_7152.clone() } else { r4_7154.clone() }), f64::NAN);
            i_2_10269 = i_2_10269 + 1;
        }
        self.f_rect_941_0(39, 25, 16, 24, &rd_7151, f64::NAN);
        self.f_vl_944_0(39, 25, 24, &r3_7153, f64::NAN);
        self.f_hl_943_0(39, 25, 16, &r3_7153, f64::NAN);
        self.f_rect_941_0(41, 27, 13, 21, &c2_7156, f64::NAN);
        self.f_rotor_1013(47, 37, self.g_S_6401.r().d[22].get(), self.g_S_6401.r().d[21].get(), &self.f_R_959(&Arr::of(vec![37.0, 42.0, 72.0]), 0.35), &Arr::<Arr<f64>>::of(vec![self.f_R_959(&Arr::of(vec![240.0, 244.0, 255.0]), 0.35), self.f_R_959(&Arr::of(vec![168.0, 180.0, 216.0]), 0.35), self.f_R_959(&Arr::of(vec![116.0, 128.0, 168.0]), 0.35)]), &Arr::<Arr<f64>>::of(vec![self.f_R_959(&Arr::of(vec![255.0, 240.0, 160.0]), 0.35), self.f_R_959(&Arr::of(vec![255.0, 200.0, 48.0]), 0.35), self.f_R_959(&Arr::of(vec![216.0, 144.0, 48.0]), 0.35)]), &ch_7155);
        self.f_rect_941_0(38, 48, 19, 2, &st_7162, f64::NAN);
        self.f_hl_943_0(38, 49, 19, &c3_7157, f64::NAN);
        self.f_hl_943_0(41, 26, 13, &r2_7152, f64::NAN);
        self.f_rect_941_0(45, 21, 6, 4, &r2_7152, f64::NAN);
        self.f_vl_944_0(45, 21, 4, &rd_7151, f64::NAN);
        self.f_hl_943_0(44, 21, 7, &go_7158, f64::NAN);
        self.f_rect_941_0(82, 41, 3, 4, &r2_7152, f64::NAN);
        self.f_rect_941_0(81, 42, 1, 2, &st_7162, f64::NAN);
        self.f_rect_941_0(84, 31, 7, 10, &ch_7155, f64::NAN);
        self.f_vl_944_0(83, 32, 8, &c3_7157, f64::NAN);
        self.f_vl_944_0(84, 31, 10, &c3_7157, f64::NAN);
        self.f_hl_943_0(85, 30, 6, &c3_7157, f64::NAN);
        self.f_rect_941_0(91, 31, 13, 11, &rd_7151, f64::NAN);
        self.f_hl_943_0(91, 30, 13, &r3_7153, f64::NAN);
        self.f_hl_943_0(91, 31, 13, &r3_7153, f64::NAN);
        self.f_rect_941_0(91, 38, 13, 4, &r2_7152, f64::NAN);
        self.f_vl_944_0(94, 30, 9, &go_7158, f64::NAN);
        self.f_vl_944_0(99, 30, 9, &go_7158, f64::NAN);
        self.f_rect_941_0(86, 23, 4, 8, &ch_7155, f64::NAN);
        self.f_vl_944_0(86, 23, 8, &c3_7157, f64::NAN);
        self.f_hl_943_0(85, 22, 6, &go_7158, f64::NAN);
        self.f_hl_943_0(85, 21, 6, &g2_7159, f64::NAN);
        self.f_rect_941_0(95, 27, 5, 3, &go_7158, f64::NAN);
        self.f_hl_943_0(96, 26, 3, &cr_7160, f64::NAN);
        self.f_vl_944_0(99, 27, 3, &g2_7159, f64::NAN);
        self.f_hl_943_0(82, 41, 36, &go_7158, f64::NAN);
        self.f_hl_943_0(82, 42, 36, &r4_7154, f64::NAN);
        self.f_rect_941_0(104, 24, 13, 17, &rd_7151, f64::NAN);
        self.f_vl_944_0(116, 24, 17, &r2_7152, f64::NAN);
        self.f_hl_943_0(104, 38, 13, &cr_7160, f64::NAN);
        self.f_win_1010(107, 28, 6, 6, &wl_7165, &w2_7166, &cr_7160);
        self.f_rect_941_0(102, 22, 17, 2, &rf_7163, f64::NAN);
        self.f_hl_943_0(103, 24, 15, &c2_7156, f64::NAN);
        self.f_rect_941_0(110, 42, 7, 3, &r2_7152, f64::NAN);
        i_3_10270 = 0;;
        'l3: while (i_3_10270 < 3) {
            self.f_wheel_1009_0((93 + (i_3_10270 * 10)), 45, 4, a_7167, &r3_7153, &r4_7154, &go_7158);
            i_3_10270 = i_3_10270 + 1;
        }
        x_7169 = i64f(m::round((2.4 * m::cos(a_7167))));;
        y_7170 = i64f(m::round((2.4 * m::sin(a_7167))));;
        self.f_rect_941_0(83, 43, 6, 4, &ch_7155, f64::NAN);
        self.f_hl_943_0(83, 43, 6, &c3_7157, f64::NAN);
        self.f_rect_941_0(89, 45, (3 + x_7169), 1, &st_7162, f64::NAN);
        self.f_dl_946_0((91 + x_7169), 45, (103 + x_7169), (45 + y_7170), &st_7162, 1, f64::NAN);
        self.f_hl_943_0((93 + x_7169), (45 + y_7170), 21, &st_7162, f64::NAN);
        self.f_hl_943_0((93 + x_7169), (46 + y_7170), 21, &c3_7157, f64::NAN);
        self.f_rect_941_0(119, 26, 9, 12, &cr_7160, f64::NAN);
        self.f_rect_941_0(119, 37, 9, 7, &rd_7151, f64::NAN);
        self.f_hl_943_0(119, 43, 9, &r2_7152, f64::NAN);
        self.f_vl_944_0(119, 26, 18, &c4_7161, f64::NAN);
        self.f_rect_941_0(118, 24, 10, 2, &rf_7163, f64::NAN);
        self.f_win_1010(122, 29, 6, 6, &wl_7165, &w2_7166, &r2_7152);
        self.f_vl_944_0(118, 40, 3, &c2_7156, f64::NAN);
        if (self.g_RIA_6418.get() > 0.1) {
            q_7171 = (0.55 * self.g_RIA_6418.get());;
            self.f_hl_943_0(57, 21, 12, &self.g_RIM_6417.get(), q_7171);
            self.f_hl_943_0(69, 27, 11, &self.g_RIM_6417.get(), q_7171);
            self.f_hl_943_0(102, 22, 17, &self.g_RIM_6417.get(), q_7171);
            self.f_hl_943_0(118, 24, 10, &self.g_RIM_6417.get(), q_7171);
            self.f_hl_943_0(91, 30, 13, &self.g_RIM_6417.get(), q_7171);
            if (self.g_U_6399.get() > 0.4) {
                self.f_vl_944_0(41, 25, 23, &self.g_RIM_6417.get(), q_7171);
                self.f_vl_944_0(83, 32, 8, &self.g_RIM_6417.get(), q_7171);
                self.f_vl_944_0(86, 23, 7, &self.g_RIM_6417.get(), q_7171);
                self.f_vl_944_0(59, 23, 5, &self.g_RIM_6417.get(), q_7171);
                self.f_vl_944_0(104, 24, 14, &self.g_RIM_6417.get(), q_7171);
            }
        }
        if (n_7164 > 0.1) {
            i_4_10271 = 0;;
            'l4: while (i_4_10271 < 5) {
                self.f_glow_947_1(vg(&([64.0, 72.0, 110.0, 125.0, 63.0]), i_4_10271), vg(&([34.0, 34.0, 31.0, 32.0, 25.0]), i_4_10271), vg(&([8.0, 8.0, 10.0, 9.0, 6.0]), i_4_10271), &Arr::of(vec![255.0, 168.0, 72.0]), ((0.3 * n_7164) * (1.0 - (0.7 * self.g_D_6398.get()))));
                i_4_10271 = i_4_10271 + 1;
            }
        }
        self.f_roofs_1014();
    }

    fn f_train_1011(&self) {
        self.g_OX_6359.set(8);;
        self.f_train0_1012();
        self.g_OX_6359.set(0);;
    }

    fn f_lamp_1019(&self) {
        let mut n_7233: f64 = f64::NAN;
        let mut c_7234: Arr<f64> = <Arr<f64>>::u();
        n_7233 = self.f_clamp_936_2((self.g_LMP_6409.get() * 1.2), 0.0, 1.0);
        c_7234 = self.f_R_959(&Arr::of(vec![76.0, 84.0, 128.0]), 0.3);
        self.g_OX_6359.set(8);;
        self.f_rect_941_0(53, 22, 4, 3, &c_7234, f64::NAN);
        self.f_rect_941_0(52, 22, 2, 3, &self.f_mix_939(&self.f_R_959(&Arr::of(vec![240.0, 244.0, 255.0]), 0.3), &Arr::of(vec![255.0, 244.0, 192.0]), n_7233), f64::NAN);
        self.f_glow_947_0(52, 23, (9 + i64f(m::round((self.g_HZ_6410.get() * 7.0)))), &Arr::of(vec![255.0, 200.0, 104.0]), ((0.55 - (0.2 * self.g_D_6398.get())) * n_7233));
        self.g_OX_6359.set(0);;
    }

    fn f_spray_1022(&self) {
        let mut a_7243: f64 = f64::NAN;
        let mut x_7244: i64 = 0;
        let mut h_7245: i64 = 0;
        let mut c_7246: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7247: Arr<f64> = <Arr<f64>>::u();
        let mut o_7248: i64 = 0;
        let mut n_7249: f64 = f64::NAN;
        a_7243 = ((self.g_wet_6421.get() * (0.5 + (0.5 * self.g_fld_6423.get()))) * self.f_clamp_936_3((self.g_S_6401.r().d[5].get() / 18.0), 0, 1.2));
        c_7246 = self.g_FT3_6495.r().get(0);
        c2_7247 = self.g_FT3_6495.r().get(2);
        o_7248 = i64f(m::floor((self.g_t_6402.get() * 40.0)));
        if (a_7243 < 0.05) {
            return;
        }
        x_7244 = 34;;
        'l1: while (x_7244 < 128) {
            'c1: {
                n_7249 = self.g_NT_6426.r().get((i32i(i32i(i32i(33) << (7 & 31))) | i32i((i32i((x_7244 - o_7248)) & i32i(127)))));;
                h_7245 = i64f(m::round(((a_7243 * (if (x_7244 < 52) { (((9 * (x_7244 - 34)) as f64) / 18.0) } else { 5.0 })) * ((n_7249 * 1.6) - 0.25))));;
                if (h_7245 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_7244, (52 - h_7245), h_7245, &c2_7247, 0.75);
                self.f_px_942_1(x_7244, (52 - h_7245), &c_7246, 0.95);
            }
            x_7244 = x_7244 + 1;
        }
    }

    fn f_steam_1020(&self) {
        let mut a_7235: f64 = f64::NAN;
        let mut i_7236: i64 = 0;
        let mut y_7237: i64 = 0;
        let mut h_7238: f64 = f64::NAN;
        let mut n_7239: f64 = f64::NAN;
        let mut X_7240: f64 = f64::NAN;
        let mut a_2_10323: f64 = f64::NAN;
        a_7235 = self.g_S_6401.r().d[23].get();
        if (a_7235 > 0.03) {
            self.f_plume_998(98, 49, 24, (1.5 + (1.6 * a_7235)), 0.35, 3.0, 9.0, 26.0, 30, (0.92 * m::min(1.0, (a_7235 * 1.6))));
        }
        a_2_10323 = self.g_S_6401.r().d[24].get();;
        if (a_2_10323 < 0.03) {
            return;
        }
        i_7236 = 0;;
        'l1: while ((i_7236 as f64) < (17.0 * m::min(1.0, (a_2_10323 * 1.5)))) {
            y_7237 = (24 - i_7236);;
            if (y_7237 < 4) {
                break 'l1;
            }
            n_7239 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i((i_7236 - i64f(m::floor((self.g_t_6402.get() * 30.0))))) & i32i(127))) << (7 & 31))) | i32i(77)));;
            h_7238 = ((0.9 + ((i_7236 as f64) * 0.24)) * (0.7 + (0.6 * n_7239)));;
            X_7240 = ((106.0 + (((i_7236 * i_7236) as f64) * 0.012)) + ((n_7239 - 0.5) * 2.0));;
            self.f_hl_943_0(i64f(m::round((X_7240 - h_7238))), y_7237, 1.max(i64f(m::round((h_7238 * 2.0)))), &self.g_TS_6489.r().get(0), f64::NAN);
            if (h_7238 > 1.4) {
                self.f_px_942_1((i64f(m::round((X_7240 + h_7238))) - 1), y_7237, &self.g_TS_6489.r().get(1), f64::NAN);
            }
            i_7236 = i_7236 + 1;
        }
    }

    fn f_fan_1000(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_7037: i64 = 0;
        let mut wn_7038: f64 = f64::NAN;
        let mut vx_7039: f64 = f64::NAN;
        let mut vt_7040: f64 = f64::NAN;
        let mut vb_7041: i64 = 0;
        let mut x_7042: i64 = 0;
        let mut y_7043: i64 = 0;
        let mut a_7044: f64 = f64::NAN;
        let mut vy_7045: f64 = f64::NAN;
        let mut v_7046: f64 = f64::NAN;
        let mut q_7047: f64 = f64::NAN;
        let mut n_7048: i64 = 0;
        let mut m_7049: f64 = f64::NAN;
        let mut c_7050: Arr<f64> = <Arr<f64>>::u();
        let mut p_7051: i64 = 0;
        let mut dx_7052: i64 = 0;
        let mut off_7053: i64 = 0;
        let mut g_7054: i64 = 0;
        let mut T_7055: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ln_7056: i64 = 0;
        let mut sh_7057: i64 = 0;
        let mut up_7058: f64 = f64::NAN;
        let mut lump_7059: f64 = f64::NAN;
        let mut any_7060: i64 = 0;
        let mut k_2_10228: f64 = f64::NAN;
        let mut q_2_10231: f64 = f64::NAN;
        let mut q_3_10232: f64 = f64::NAN;
        let mut n_2_10234: f64 = f64::NAN;
        wn_7038 = self.f_clamp_936_2(self.g_WD_6414.get(), 0.0, 1.3);
        vx_7039 = ((38.0 - (9.0 * wn_7038)) * (1.0 - (0.3 * self.g_slu_6422.get())));
        vb_7041 = (-46);
        off_7053 = i64f(m::floor((self.g_t_6402.get() * 36.0)));
        g_7054 = 88;
        T_7055 = self.g_FT3_6495.get();
        ln_7056 = 55;
        up_7058 = ((1.0 - (0.42 * self.g_slu_6422.get())) * (1.0 - (0.2 * wn_7038)));
        lump_7059 = self.g_slu_6422.get();
        any_7060 = 0;
        k_7037 = 0;;
        'l1: while (k_7037 < 34) {
            if (self.g_S_6401.r().eh_.r().get(k_7037) > 0.03) {
                any_7060 = 1;;
            }
            k_7037 = k_7037 + 1;
        }
        if !(any_7060 != 0) {
            return;
        }
        dx_7052 = 1;;
        'l2: while (dx_7052 <= ln_7056) {
            'c2: {
                x_7042 = (55 - dx_7052);;
                if (x_7042 < 0) {
                    break 'l2;
                }
                a_7044 = ((dx_7052 as f64) / vx_7039);;
                q_7047 = (a_7044 * 20.0);;
                n_7048 = 32.min((i32f(q_7047) | i32i(0)));;
                q_2_10231 = m::min(1.0, (q_7047 - (n_7048 as f64)));;
                k_2_10228 = ((self.g_S_6401.r().eh_.r().get(n_7048) * (1.0 - q_2_10231)) + (self.g_S_6401.r().eh_.r().get((n_7048 + 1)) * q_2_10231));;
                if (k_2_10228 < 0.04) {
                    break 'c2;
                }
                vt_7040 = (((39.0 * (0.5 + (0.5 * k_2_10228))) * up_7058) + (5.0 * self.g_S_6401.r().d[16].get()));;
                if (lump_7059 > 0.05) {
                    k_2_10228 = (k_2_10228 * (1.0 - ((lump_7059 * 0.6) * (0.5 + (0.5 * m::sin((((self.g_t_6402.get() - a_7044) * 9.0) + (2.0 * m::sin(((self.g_t_6402.get() - a_7044) * 2.3))))))))));;
                }
                sh_7057 = (i64f(m::floor((a_7044 * 26.0))) - off_7053);;
                y_7043 = 6;;
                'l3: while (y_7043 < 52) {
                    'c3: {
                        vy_7045 = ((((21 - y_7043) as f64) + ((((g_7054 as f64) * a_7044) * a_7044) * 0.5)) / a_7044);;
                        v_7046 = ((vy_7045 - (vb_7041 as f64)) / (vt_7040 - (vb_7041 as f64)));;
                        if ((v_7046 < 0.0) || (v_7046 > 1.1)) {
                            break 'c3;
                        }
                        n_2_10234 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(i64f(m::floor(((v_7046 * 74.0) + 9.0)))) & i32i(127))) << (7 & 31))) | i32i((i32i(sh_7057) & i32i(127)))));;
                        m_7049 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(i64f(m::floor(((v_7046 * 34.0) + 70.0)))) & i32i(127))) << (7 & 31))) | i32i((i32i((i32i(sh_7057) >> (1 & 31))) & i32i(127)))));;
                        q_3_10232 = ((((((m::min(1.0, ((1.1 - v_7046) * 4.5)) * (0.6 + (0.34 * v_7046))) * (0.25 + (0.75 * k_2_10228))) + ((n_2_10234 - 0.5) * (0.6 + (0.6 * a_7044)))) + ((m_7049 - 0.5) * (1.0 - (0.45 * v_7046)))) - (0.17 * a_7044)) + (0.12 * self.g_S_6401.r().d[16].get()));;
                        if (q_3_10232 < 0.4) {
                            break 'c3;
                        }
                        c_7050 = T_7055.get((if (q_3_10232 < 0.5) { 3 } else { (if ((n_2_10234 + ((v_7046 - 0.5) * 1.3)) < 0.34) { 2 } else { (if ((n_2_10234 + ((v_7046 - 0.5) * 1.3)) < 0.66) { 1 } else { 0 }) }) }));;
                        p_7051 = (((y_7043 * 128) + x_7042) * 3);;
                        l_g_fb_5.set(p_7051, c_7050.get(0));;
                        l_g_fb_5.set((p_7051 + 1), c_7050.get(1));;
                        l_g_fb_5.set((p_7051 + 2), c_7050.get(2));;
                    }
                    y_7043 = y_7043 + 1;
                }
            }
            dx_7052 = dx_7052 + 1;
        }
    }

    fn f_blown_1021(&self) {
        let mut s_7241: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k_7242: f64 = f64::NAN;
        s_7241 = self.g_TS_6489.get();
        k_7242 = (self.g_S_6401.r().d[15].get() * self.f_clamp_936_0(((self.g_WD_6414.get() - 0.4) * 1.6), 0, 1));
        self.g_TS_6489.set(self.g_FT3_6495.get());;
        self.f_plume_998((55 - 3), 19, 73, (1.2 + (1.6 * k_7242)), 0.32, 5.0, 16.0, 62.0, 61, m::min(1.0, (k_7242 * 1.3)));
        self.g_TS_6489.set(s_7241.clone());;
    }

    fn f_burst_1001(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7061: f64 = f64::NAN;
        let mut x_7062: i64 = 0;
        let mut y_7063: i64 = 0;
        let mut q_7064: f64 = f64::NAN;
        let mut n_7065: f64 = f64::NAN;
        let mut c_7066: Arr<f64> = <Arr<f64>>::u();
        let mut p_7067: i64 = 0;
        let mut T_7068: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ox_7069: i64 = 0;
        let mut oy_7070: i64 = 0;
        let mut H0_7071: f64 = f64::NAN;
        let mut u_7072: f64 = f64::NAN;
        let mut e_7073: f64 = f64::NAN;
        let mut w_7074: f64 = f64::NAN;
        h_7061 = self.g_S_6401.r().d[16].get();
        T_7068 = self.g_FT3_6495.get();
        ox_7069 = i64f(m::floor((self.g_t_6402.get() * 42.0)));
        oy_7070 = i64f(m::floor((self.g_t_6402.get() * 12.0)));
        if (h_7061 < 0.03) {
            return;
        }
        x_7062 = 12;;
        'l1: while (x_7062 < 128) {
            'c1: {
                u_7072 = (if (x_7062 < 50) { (((50 - x_7062) as f64) / (16.0 + (20.0 * h_7061))) } else { (((x_7062 - 50) as f64) / (14.0 + (62.0 * h_7061))) });;
                if (u_7072 >= 1.0) {
                    break 'c1;
                }
                w_7074 = (if (x_7062 < 50) { (1.0 - (u_7072 * u_7072)) } else { m::pow((1.0 - u_7072), 0.8) });;
                H0_7071 = (((h_7061 * 33.0) * w_7074) * (0.72 + (0.62 * self.g_NT_6426.r().get((i32i(i32i(i32i(12) << (7 & 31))) | i32i((i32i((i32i((x_7062 - ox_7069)) >> (1 & 31))) & i32i(127))))))));;
                if (H0_7071 < 1.0) {
                    break 'c1;
                }
                y_7063 = 6.max(i64f(m::floor((50.0 - (H0_7071 * 1.25)))));;
                'l2: while (y_7063 < 54) {
                    'c2: {
                        n_7065 = self.g_NT_6426.r().get((i32i(i32i(i32i((i32i(((y_7063 + oy_7070) + (i32i(x_7062) >> (2 & 31)))) & i32i(127))) << (7 & 31))) | i32i((i32i((x_7062 - ox_7069)) & i32i(127)))));;
                        e_7073 = (((53 - y_7063) as f64) / H0_7071);;
                        q_7064 = ((1.12 - e_7073) + ((n_7065 - 0.5) * (0.25 + (0.75 * e_7073))));;
                        if (q_7064 < 0.12) {
                            break 'c2;
                        }
                        e_7073 = (e_7073 + (((n_7065 - 0.5) * 0.7) - (u_7072 * 0.2)));;
                        c_7066 = T_7068.get((if (q_7064 < 0.2) { 3 } else { (if (e_7073 < 0.12) { 2 } else { (if (e_7073 < 0.42) { 1 } else { 0 }) }) }));;
                        p_7067 = (((y_7063 * 128) + x_7062) * 3);;
                        l_g_fb_5.set(p_7067, c_7066.get(0));;
                        l_g_fb_5.set((p_7067 + 1), c_7066.get(1));;
                        l_g_fb_5.set((p_7067 + 2), c_7066.get(2));;
                    }
                    y_7063 = y_7063 + 1;
                }
            }
            x_7062 = x_7062 + 1;
        }
    }

    fn f_mirror_1017(&self) {
        let l_g_PF_6469 = self.g_PF_6469.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7216: i64 = 0;
        let mut x_7217: i64 = 0;
        let mut p_7218: i64 = 0;
        let mut q_7219: i64 = 0;
        let mut so_7220: i64 = 0;
        let mut sy_7221: i64 = 0;
        let mut k_7222: i64 = 0;
        let mut k_2_10311: f64 = f64::NAN;
        y_7216 = 53;;
        'l1: while (y_7216 < 64) {
            sy_7221 = i64f(m::round((50.0 - (((y_7216 - 53) as f64) * 2.3))));;
            so_7220 = i64f(m::round((m::sin((((y_7216 as f64) * 1.9) + (self.g_t_6402.get() * 1.8))) * ((self.g_wet_6421.get() * 0.6) + (self.g_fld_6423.get() * 0.7)))));;
            x_7217 = 46;;
            'l2: while (x_7217 < 126) {
                'c2: {
                    if ({ let a_ = l_g_PF_6469.geti((((y_7216 - 16) * 128) + x_7217)); k_7222 = a_; a_ } != 0) {
                        if ((sy_7221 as f64) < self.f_topY_1008_0(x_7217)) {
                            break 'c2;
                        }
                        k_2_10311 = (if (k_7222 == 1) { 0.55 } else { (0.34 * (1.0 - (0.03 * ((y_7216 - 53) as f64)))) });;
                        q_7219 = ((((sy_7221 * 128) + x_7217) + so_7220) * 3);;
                        p_7218 = (((y_7216 * 128) + x_7217) * 3);;
                        { let t0 = p_7218; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(q_7219) - l_g_fb_5.geti(p_7218)) as f64) * k_2_10311)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_7218 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((q_7219 + 1)) - l_g_fb_5.geti((p_7218 + 1))) as f64) * k_2_10311)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_7218 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((q_7219 + 2)) - l_g_fb_5.geti((p_7218 + 2))) as f64) * k_2_10311)); l_g_fb_5.set(t6, t8);  };
                    }
                }
                x_7217 = x_7217 + 1;
            }
            y_7216 = y_7216 + 1;
        }
    }

    fn f_px_942_4(&self, x_6563: i64, y_6564: f64, c_6565: &Arr<f64>, a_6566: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6565 = c_6565.clone();
        let mut p_6567: i64 = 0;
        let mut x_2_9976: i64 = 0;
        let mut y_2_9977: i64 = 0;
        x_2_9976 = (x_6563 + self.g_OX_6359.get());;
        y_2_9977 = i64f(m::floor(y_6564));;
        if ((((x_2_9976 < 0) || (x_2_9976 >= 128)) || (y_2_9977 < 0)) || (y_2_9977 >= 64)) {
            return;
        }
        p_6567 = (((y_2_9977 * 128) + x_2_9976) * 3);
        if (a_6566.is_nan() || (a_6566 >= 1.0)) {
            l_g_fb_5.set(p_6567, c_6565.get(0));;
            l_g_fb_5.set((p_6567 + 1), c_6565.get(1));;
            l_g_fb_5.set((p_6567 + 2), c_6565.get(2));;
        } else {
            if (a_6566 > 0.0) {
                { let t0 = p_6567; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6565.get(0) - (l_g_fb_5.geti(p_6567) as f64)) * a_6566)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6567 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6565.get(1) - (l_g_fb_5.geti((p_6567 + 1)) as f64)) * a_6566)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6567 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6565.get(2) - (l_g_fb_5.geti((p_6567 + 2)) as f64)) * a_6566)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_5(&self, x_6547: f64, y_6548: f64, w_6549: i64, h_6550: i64, c_6551: [f64; 3], a_6552: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6551 = c_6551;
        let mut x0_6553: i64 = 0;
        let mut y0_6554: i64 = 0;
        let mut x1_6555: i64 = 0;
        let mut y1_6556: i64 = 0;
        let mut i_6557: i64 = 0;
        let mut j_6558: i64 = 0;
        let mut p_6559: i64 = 0;
        let mut r_6560: f64 = f64::NAN;
        let mut g_6561: f64 = f64::NAN;
        let mut b_6562: f64 = f64::NAN;
        let mut j_2_9970: i64 = 0;
        let mut i_3_9973: i64 = 0;
        let mut p_3_9975: i64 = 0;
        x0_6553 = i64f(m::floor((x_6547 + (self.g_OX_6359.get() as f64))));
        y0_6554 = i64f(m::floor(y_6548));
        x1_6555 = (x0_6553 + w_6549);
        y1_6556 = (y0_6554 + h_6550);
        r_6560 = c_6551[0];
        g_6561 = c_6551[1];
        b_6562 = c_6551[2];
        if (x0_6553 < 0) {
            x0_6553 = 0;;
        }
        if (y0_6554 < 0) {
            y0_6554 = 0;;
        }
        if (x1_6555 > 128) {
            x1_6555 = 128;;
        }
        if (y1_6556 > 64) {
            y1_6556 = 64;;
        }
        if (a_6552.is_nan() || (a_6552 >= 1.0)) {
            j_6558 = y0_6554;;
            'l1: while (j_6558 < y1_6556) {
                i_6557 = x0_6553;; p_6559 = (((j_6558 * 128) + x0_6553) * 3);;
                'l2: while (i_6557 < x1_6555) {
                    l_g_fb_5.set(p_6559, r_6560);;
                    l_g_fb_5.set((p_6559 + 1), g_6561);;
                    l_g_fb_5.set((p_6559 + 2), b_6562);;
                    i_6557 = i_6557 + 1; p_6559 = (p_6559 + 3);;
                }
                j_6558 = j_6558 + 1;
            }
        } else {
            if (a_6552 > 0.0) {
                j_2_9970 = y0_6554;;
                'l3: while (j_2_9970 < y1_6556) {
                    i_3_9973 = x0_6553;; p_3_9975 = (((j_2_9970 * 128) + x0_6553) * 3);;
                    'l4: while (i_3_9973 < x1_6555) {
                        { let t0 = p_3_9975; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6560 - (l_g_fb_5.geti(p_3_9975) as f64)) * a_6552)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9975 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6561 - (l_g_fb_5.geti((p_3_9975 + 1)) as f64)) * a_6552)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9975 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6562 - (l_g_fb_5.geti((p_3_9975 + 2)) as f64)) * a_6552)); l_g_fb_5.set(t6, t8);  };
                        i_3_9973 = i_3_9973 + 1; p_3_9975 = (p_3_9975 + 3);;
                    }
                    j_2_9970 = j_2_9970 + 1;
                }
            }
        }
    }

    fn f_wrap_951_2(&self, v_6617: f64, n_6618: f64) -> f64 {
        return (((v_6617 % n_6618) + n_6618) % n_6618);
    }

    fn f_falling_1023(&self) {
        let l_g_PF_6469 = self.g_PF_6469.sl();
        let l_g_GM_6470 = self.g_GM_6470.sl();
        let mut i_7250: i64 = 0;
        let mut q_7251: f64 = f64::NAN;
        let mut n_7252: i64 = 0;
        let mut x_7253: f64 = f64::NAN;
        let mut y_7254: f64 = f64::NAN;
        let mut a_7255: f64 = f64::NAN;
        let mut c_7256: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7257: Arr<f64> = <Arr<f64>>::u();
        let mut j_7258: i64 = 0;
        let mut v_7259: i64 = 0;
        let mut sf_7260: f64 = f64::NAN;
        let mut a_2_10330: f64 = f64::NAN;
        let mut a_3_10331: f64 = f64::NAN;
        let mut a_4_10332: f64 = f64::NAN;
        let mut a_5_10333: f64 = f64::NAN;
        let mut a_6_10334: f64 = f64::NAN;
        let mut a_7_10335: f64 = f64::NAN;
        let mut i_2_10336: i64 = 0;
        let mut i_3_10337: i64 = 0;
        let mut i_4_10338: i64 = 0;
        let mut i_5_10339: i64 = 0;
        let mut i_6_10340: i64 = 0;
        let mut i_7_10341: i64 = 0;
        let mut i_8_10342: i64 = 0;
        let mut q_3_10344: f64 = f64::NAN;
        let mut q_4_10345: f64 = f64::NAN;
        let mut q_5_10346: f64 = f64::NAN;
        let mut q_6_10347: f64 = f64::NAN;
        let mut q_7_10348: f64 = f64::NAN;
        let mut q_8_10349: f64 = f64::NAN;
        let mut q_9_10350: f64 = f64::NAN;
        let mut n_3_10352: i64 = 0;
        let mut n_4_10353: i64 = 0;
        let mut n_5_10354: i64 = 0;
        let mut n_6_10355: i64 = 0;
        let mut n_7_10356: i64 = 0;
        let mut n_8_10357: i64 = 0;
        let mut n_9_10358: f64 = f64::NAN;
        let mut n_10_10359: i64 = 0;
        let mut x_3_10361: i64 = 0;
        let mut x_4_10362: f64 = f64::NAN;
        let mut x_5_10363: f64 = f64::NAN;
        let mut x_6_10364: f64 = f64::NAN;
        let mut x_7_10365: f64 = f64::NAN;
        let mut x_8_10366: i64 = 0;
        let mut j_3_10368: f64 = f64::NAN;
        let mut j_4_10369: f64 = f64::NAN;
        let mut y_2_10370: i64 = 0;
        let mut y_4_10372: f64 = f64::NAN;
        let mut y_5_10373: i64 = 0;
        let mut y_6_10374: f64 = f64::NAN;
        let mut y_7_10375: f64 = f64::NAN;
        let mut y_8_10376: i64 = 0;
        let mut v_3_10378: f64 = f64::NAN;
        c_7256 = self.f_mix_939(&self.g_SK_6406.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7257 = self.f_mix_939(&self.g_SK_6406.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        a_7255 = self.g_pr_6405.r().d[0].get();;
        i_7250 = 0;;
        'l1: while ((i_7250 as f64) < (40.0 * a_7255)) {
            q_7251 = (self.g_t_6402.get() + self.f_hsh_938_0(((i_7250 as f64) * 3.1)));;
            n_7252 = i64f(m::floor(q_7251));;
            q_7251 = (q_7251 - (n_7252 as f64));;
            x_7253 = (((self.f_hsh_938_0((((i_7250 as f64) * 5.3) + ((n_7252 as f64) * 1.7))) * 144.0) - 16.0) + (q_7251 * 16.0));;
            j_7258 = 0;;
            'l2: while (j_7258 < 3) {
                self.f_vl_944_1((x_7253 - ((j_7258 as f64) * 0.5)), ((q_7251 * 66.0) - ((j_7258 * 2) as f64)), 2, &(if ((i32i(i_7250) & i32i(1)) != 0) { c_7256.clone() } else { c2_7257.clone() }), (0.6 - ((j_7258 as f64) * 0.13)));
                j_7258 = j_7258 + 1;
            }
            i_7250 = i_7250 + 1;
        }
        a_2_10330 = self.g_pr_6405.r().d[1].get();;
        i_2_10336 = 0;;
        'l3: while ((i_2_10336 as f64) < (66.0 * a_2_10330)) {
            q_3_10344 = ((self.g_t_6402.get() * 1.6) + self.f_hsh_938_0(((i_2_10336 as f64) * 3.1)));;
            n_3_10352 = i64f(m::floor(q_3_10344));;
            q_3_10344 = (q_3_10344 - (n_3_10352 as f64));;
            self.f_vl_944_1((self.f_hsh_938_0((((i_2_10336 as f64) * 5.3) + ((n_3_10352 as f64) * 1.7))) * 128.0), ((q_3_10344 * 74.0) - 10.0), 9, &(if ((i32i(i_2_10336) & i32i(1)) != 0) { c_7256.clone() } else { c2_7257.clone() }), 0.5);
            i_2_10336 = i_2_10336 + 1;
        }
        a_3_10331 = m::max((self.g_pr_6405.r().d[0].get() * 0.7), self.g_pr_6405.r().d[1].get());;
        if (a_3_10331 > 0.05) {
            i_3_10337 = 0;;
            'l4: while ((i_3_10337 as f64) < (34.0 * a_3_10331)) {
                'c4: {
                    q_4_10345 = ((self.g_t_6402.get() * 1.3) + self.f_hsh_938_0(((i_3_10337 as f64) * 4.3)));;
                    n_4_10353 = i64f(m::floor(q_4_10345));;
                    q_4_10345 = (q_4_10345 - (n_4_10353 as f64));;
                    x_3_10361 = i64f(m::floor((self.f_hsh_938_0((((i_3_10337 as f64) * 3.3) + ((n_4_10353 as f64) * 2.3))) * 128.0)));;
                    if ((i32i(i_3_10337) & i32i(1)) != 0) {
                        y_7254 = self.f_topY_1008_0(x_3_10361);;
                        if ((y_7254 < 40.0) && (q_4_10345 < 0.35)) {
                            self.f_px_942_4((x_3_10361 - 1), (y_7254 - 2.0), &c_7256, 0.8);
                            self.f_px_942_4((x_3_10361 + 1), (y_7254 - 2.0), &c_7256, 0.8);
                            self.f_px_942_4(x_3_10361, (y_7254 - 1.0), &c_7256, 0.8);
                        }
                        break 'c4;
                    }
                    y_2_10370 = (54 + i64f(m::floor((self.f_hsh_938_0((((i_3_10337 as f64) * 7.1) + ((n_4_10353 as f64) * 1.7))) * 9.0))));;
                    if (l_g_PF_6469.geti((((y_2_10370 - 16) * 128) + x_3_10361)) != 1) {
                        break 'c4;
                    }
                    if (q_4_10345 < 0.3) {
                        self.f_vl_944_0(x_3_10361, (y_2_10370 - 1), 2, &c_7256, 0.8);
                    } else {
                        self.f_hl_943_0(((x_3_10361 - 1) - i64f(m::round((q_4_10345 * 2.0)))), y_2_10370, (3 + i64f(m::round((q_4_10345 * 4.0)))), &c_7256, (0.65 * (1.0 - q_4_10345)));
                    }
                }
                i_3_10337 = i_3_10337 + 1;
            }
        }
        a_4_10332 = self.g_pr_6405.r().d[2].get();;
        i_4_10338 = 0;;
        'l5: while ((i_4_10338 as f64) < (48.0 * a_4_10332)) {
            q_5_10346 = ((self.g_t_6402.get() * (if ((i32i(i_4_10338) & i32i(1)) != 0) { 0.8 } else { 0.45 })) + self.f_hsh_938_0(((i_4_10338 as f64) * 3.7)));;
            n_5_10354 = i64f(m::floor(q_5_10346));;
            q_5_10346 = (q_5_10346 - (n_5_10354 as f64));;
            x_4_10362 = (((self.f_hsh_938_0((((i_4_10338 as f64) * 5.9) + ((n_5_10354 as f64) * 1.3))) * 156.0) - 28.0) + (q_5_10346 * 26.0));;
            y_4_10372 = (q_5_10346 * 63.0);;
            if ((i32i(i_4_10338) & i32i(1)) != 0) {
                self.f_vl_944_1(x_4_10362, y_4_10372, 2, &c_7256, 0.7);
                self.f_px_942_2((x_4_10362 - 1.0), (y_4_10372 - 2.0), &c_7256, 0.5);
            } else {
                self.f_rect_941_5(x_4_10362, y_4_10372, 2, 2, [244.0, 248.0, 255.0], 0.92);
            }
            i_4_10338 = i_4_10338 + 1;
        }
        a_5_10333 = self.g_pr_6405.r().d[3].get();;
        i_5_10339 = 0;;
        'l6: while ((i_5_10339 as f64) < (64.0 * a_5_10333)) {
            q_6_10347 = (self.f_hsh_938_0(((i_5_10339 as f64) * 3.9)) + (self.g_t_6402.get() * (0.1 + (0.07 * self.f_hsh_938_1((i_5_10339 * 2))))));;
            n_6_10355 = i64f(m::floor(q_6_10347));;
            q_6_10347 = (q_6_10347 - (n_6_10355 as f64));;
            x_5_10363 = self.f_wrap_951_1(((((self.f_hsh_938_0((((i_5_10339 as f64) * 9.7) + (n_6_10355 as f64))) * 128.0) + (m::sin(((self.g_t_6402.get() * 0.7) + (i_5_10339 as f64))) * 3.0)) + (q_6_10347 * 16.0)) + (self.g_S_6401.r().d[4].get() * 0.5)), 128);;
            y_5_10373 = i64f(m::round((q_6_10347 * 64.0)));;
            self.f_rect_941_1(i64f(m::round(x_5_10363)), y_5_10373, (if ((i_5_10339 % 3) != 0) { 1 } else { 2 }), (if ((i_5_10339 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            i_5_10339 = i_5_10339 + 1;
        }
        a_6_10334 = self.g_pr_6405.r().d[4].get();;
        i_6_10340 = 0;;
        'l7: while ((i_6_10340 as f64) < (120.0 * a_6_10334)) {
            v_7259 = (i_6_10340 % 3);;
            q_7_10348 = ((self.g_t_6402.get() * vg(&([0.62, 0.8, 1.05]), v_7259)) + self.f_hsh_938_0(((i_6_10340 as f64) * 3.7)));;
            n_7_10356 = i64f(m::floor(q_7_10348));;
            q_7_10348 = (q_7_10348 - (n_7_10356 as f64));;
            x_6_10364 = (-14.0 + (q_7_10348 * 160.0));;
            y_6_10374 = ((((self.f_hsh_938_0((((i_6_10340 as f64) * 7.9) + ((n_7_10356 as f64) * 1.3))) * 66.0) - 6.0) + (q_7_10348 * 14.0)) + (2.0 * m::sin(((q_7_10348 * 7.0) + (i_6_10340 as f64)))));;
            self.f_hl_943_2(i64f(m::round(x_6_10364)), i64f(m::round(y_6_10374)), (v_7259 + 2), [255.0, 255.0, 255.0], (0.55 + (0.2 * (v_7259 as f64))));
            if (v_7259 == 2) {
                self.f_px_942_0((i64f(m::round(x_6_10364)) - 1), (i64f(m::round(y_6_10374)) - 1), [255.0, 255.0, 255.0], 0.4);
            }
            i_6_10340 = i_6_10340 + 1;
        }
        a_7_10335 = self.g_pr_6405.r().d[5].get();;
        i_7_10341 = 0;;
        'l8: while ((i_7_10341 as f64) < (50.0 * a_7_10335)) {
            'c8: {
                q_8_10349 = ((self.g_t_6402.get() * 0.6) + self.f_hsh_938_0(((i_7_10341 as f64) * 4.7)));;
                n_8_10357 = i64f(m::floor(q_8_10349));;
                q_9_10350 = ((q_8_10349 - (n_8_10357 as f64)) / 0.6);;
                x_7_10365 = (self.f_hsh_938_0((((i_7_10341 as f64) * 7.3) + ((n_8_10357 as f64) * 2.1))) * 128.0);;
                v_3_10378 = (self.f_hsh_938_1((i_7_10341 + (n_8_10357 * 5))) - 0.4);;
                sf_7260 = self.f_topY_1008_0(i64f(m::floor(x_7_10365)));;
                if ((sf_7260 > 90.0) || ((i_7_10341 % 3) == 0)) {
                    sf_7260 = ((53 + i64f(m::floor((self.f_hsh_938_1(((i_7_10341 * 3) + n_8_10357)) * 9.0)))) as f64);;
                }
                if (q_9_10350 < 0.4) {
                    y_7_10375 = (sf_7260 - ((0.4 - q_9_10350) * 130.0));;
                } else {
                    if (q_9_10350 < 0.85) {
                        j_3_10368 = ((q_9_10350 - 0.4) / 0.45);;
                        y_7_10375 = ((sf_7260 - 1.0) - (m::sin((j_3_10368 * 3.141592653589793)) * 8.0));;
                        x_7_10365 = (x_7_10365 + (((v_3_10378 * 14.0) * j_3_10368) + (if (sf_7260 > 52.0) { (self.g_S_6401.r().d[5].get() * (q_9_10350 - 0.4)) } else { 0.0 })));;
                    } else {
                        j_4_10369 = (q_9_10350 - 0.85);;
                        x_7_10365 = (x_7_10365 + ((v_3_10378 * 14.0) + (if (sf_7260 > 52.0) { ((self.g_S_6401.r().d[5].get() * (q_9_10350 - 0.4)) + ((v_3_10378 * 8.0) * j_4_10369)) } else { 0.0 })));;
                        y_7_10375 = (sf_7260 - 1.0);;
                        if (sf_7260 < 52.0) {
                            x_7_10365 = (x_7_10365 + (j_4_10369 * 26.0));;
                            n_9_10358 = self.f_topY_1008_0(i64f(m::floor(x_7_10365)));;
                            if (n_9_10358 != sf_7260) {
                                if (n_9_10358 < sf_7260) {
                                    break 'c8;
                                }
                                y_7_10375 = (sf_7260 + ((j_4_10369 * j_4_10369) * 90.0));;
                                if (y_7_10375 > 60.0) {
                                    break 'c8;
                                }
                            }
                        }
                    }
                }
                self.f_rect_941_1(i64f(m::round(x_7_10365)), i64f(m::round(y_7_10375)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                if (q_9_10350 > 0.4) {
                    self.f_px_942_0((i64f(m::round(x_7_10365)) + 1), (i64f(m::round(y_7_10375)) + 1), [184.0, 204.0, 232.0], f64::NAN);
                }
            }
            i_7_10341 = i_7_10341 + 1;
        }
        if (self.g_S_6401.r().d[36].get() > 0.02) {
            i_8_10342 = 0;;
            'l9: while (i_8_10342 < 90) {
                if (self.f_hsh_938_0(((i_8_10342 as f64) * 1.9)) < self.g_S_6401.r().d[36].get()) {
                    x_8_10366 = i64f(m::round(self.f_wrap_951_2(((self.f_hsh_938_0(((i_8_10342 as f64) * 5.7)) * 1200.0) - self.g_V_6419.get()), (1200.0 / 5.0))));;
                    if (x_8_10366 < 128) {
                        y_8_10376 = (53 + ((i_8_10342 * 7) % 11));;
                        n_10_10359 = l_g_GM_6470.geti((((y_8_10376 - 16) * 128) + x_8_10366));;
                        if (n_10_10359 < 9) {
                            self.f_rect_941_1(x_8_10366, y_8_10376, (if ((i_8_10342 % 3) != 0) { 1 } else { 2 }), 1, [255.0, 255.0, 255.0], f64::NAN);
                        }
                    }
                }
                i_8_10342 = i_8_10342 + 1;
            }
        }
    }

    fn f_show_1044(&self) {
        let mut sp_7359: f64 = f64::NAN;
        sp_7359 = m::max(11.0, (self.g_S_6401.r().d[5].get() + (30.0 * self.g_WD_6414.get())));
        self.f_tones_1043();
        self.f_sky_980();
        self.f_rainbow_982();
        self.f_farLand_983();
        if (self.g_w1_6404.r().d[11].get() > 0.05) {
            self.f_otherTrain_1025(self.g_w1_6404.r().d[11].get());
        }
        if (self.g_w1_6404.r().d[11].get() > 0.05) {
            self.f_fogBank_1026(27, 14, 3, (0.5 * self.g_w1_6404.r().d[11].get()));
        }
        self.f_trees_990(true);
        self.f_ground_987();
        if ((self.g_w1_6404.r().d[3].get() * self.g_D_6398.get()) > 0.02) {
            self.f_cloudShade_1024((self.g_w1_6404.r().d[3].get() * self.g_D_6398.get()), 0);
        }
        if tr(self.g_S_6401.r().d[42].get()) {
            self.f_reindeer_997();
        }
        self.f_trees_990(false);
        self.f_poles_993();
        self.f_station_994(640, 0);
        self.f_station_994(150, 1);
        self.f_station_994(1010, 2);
        self.f_signal_996(0);
        self.f_signal_996(1);
        if (self.g_w1_6404.r().d[11].get() > 0.05) {
            self.f_fogBank_1026(34, 13, 5, (0.42 * self.g_w1_6404.r().d[11].get()));
        }
        self.f_drift_1004(false);
        self.f_track_1006();
        self.f_shadows_1015();
        self.f_pools_1016();
        self.f_ahead_1003();
        self.f_beam_1018(1.0);
        self.f_plume_998(94, 20, 54, 2.3, 0.28, self.f_clamp_936_0(((8.0 + (40.0 / (sp_7359 + 6.0))) - (5.0 * self.g_WD_6414.get())), 3, 10), self.f_clamp_936_0((sp_7359 * 0.35), 4, 22), sp_7359, 7, 1.0);
        self.f_plume_998(83, 21, 22, 0.8, 0.12, self.f_clamp_936_0((5.0 - (3.0 * self.g_WD_6414.get())), 1, 5), 7.0, sp_7359, 90, 0.85);
        self.f_train_1011();
        if ((self.g_w1_6404.r().d[3].get() * self.g_D_6398.get()) > 0.02) {
            self.f_cloudShade_1024((self.g_w1_6404.r().d[3].get() * self.g_D_6398.get()), 1);
        }
        self.f_lamp_1019();
        self.f_spray_1022();
        self.f_steam_1020();
        self.f_fan_1000();
        if ((self.g_WD_6414.get() > 0.4) && (self.g_S_6401.r().d[15].get() > 0.05)) {
            self.f_blown_1021();
        }
        self.f_beam_1018(0.4);
        self.f_burst_1001();
        self.f_mirror_1017();
        self.f_drift_1004(true);
        if (self.g_w1_6404.r().d[11].get() > 0.05) {
            self.f_fogBank_1026(52, 12, 8, (0.3 * self.g_w1_6404.r().d[11].get()));
        }
        self.f_falling_1023();
    }

    fn f_anon_1029(&self, c_7292: &R<S8>, o_7293: &R<S0>) {
        let mut pg_7294: Sym = Sym(0);
        let mut hr_7295: f64 = f64::NAN;
        pg_7294 = { let t0 = o_7293.page_.get(); if t0.some() { t0 } else { (if (o_7293.wx_.get() == Sym(136)) { (if (o_7293.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7293.wx_.get() }) } };
        hr_7295 = { let t1 = self.g_HOUR_6389.dg(o_7293.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        if !self.g_SC_6392.dg(pg_7294).some() {
            pg_7294 = Sym(136);;
        }
        if !self.g_TREES_6438.get().some() {
            self.f_grow_974();
        }
        self.g_t_6402.set(c_7292.t_.get());;
        self.g_dt_6403.set(m::min(0.1, { let t2 = c_7292.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        self.g_S_6401.set(c_7292.st_.r().jds3_.get());;
        self.f_step_1032(&c_7292, pg_7294, hr_7295, !self.g_S_6401.get().some());
        self.f_show_1044();
    }

    fn f___frame_1046(&self, op_7361: f64, t_7362: f64, dt_7363: f64, tod_7364: Sym, wx_7365: Sym, wind_7366: f64, page_7367: Sym, haze_7368: f64, lights_7369: bool, k_7370: f64, tt_7371: f64, p_7372: f64) {
        let mut o_7373: R<S0> = <R<S0>>::u();
        let mut a_7374: R<S1> = <R<S1>>::u();
        let mut q_7375: R<S2> = <R<S2>>::u();
        let mut q_2_10435: R<S2> = <R<S2>>::u();
        let mut q_4_10437: R<S2> = <R<S2>>::u();
        let mut a_2_10438: R<S1> = <R<S1>>::u();
        let mut a_3_10439: R<S1> = <R<S1>>::u();
        let mut a_4_10440: R<S1> = <R<S1>>::u();
        if (op_7361 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jds3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7373 = R::new(S0 { tod_: Cell::new(tod_7364), wx_: Cell::new(wx_7365), wind_: Cell::new(wind_7366), haze_: Cell::new(haze_7368), lights_: Cell::new(lights_7369), future_: Cell::new(wx_7365), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7367) });
        self.g___c_308.t_.set(t_7362);;
        self.g___c_308.dt_.set(dt_7363);;
        if (op_7361 == 1.0) {
            q_7375 = self.f_evCtx_154(&o_7373, &self.g___c_308);;
            a_7374 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7370)), t0_: Cell::new(t_7362), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7371), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7374.clone());;
            if (a_7374.d_.r().start_.get()).some() {
                self.call0((a_7374.d_.r().start_.get()), &a_7374.clone(), &q_7375.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7374.skip_.get());;
            self.g___dur_311.set(a_7374.dur_.get());;
            if a_7374.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7361 == 2.0) {
            a_2_10438 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10438.clone().some() {
                a_2_10438.tt_.set(tt_7371);;
                a_2_10438.p_.set(p_7372);;
                if (a_2_10438.d_.r().draw_.get()).some() {
                    q_2_10435 = self.f_evCtx_154(&o_7373, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10438.d_.r().draw_.get()), &a_2_10438.clone(), &q_2_10435.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7361 == 3.0) {
            a_3_10439 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10439.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10439.d_.r().end_.get()).some() {
                    q_4_10437 = self.f_evCtx_154(&o_7373, &self.g___c_308);;
                    self.call2((a_3_10439.d_.r().end_.get()), &a_3_10439.clone(), &q_4_10437.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10440 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10440.clone().some() {
            a_4_10440.tt_.set(tt_7371);;
            a_4_10440.p_.set(p_7372);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1029(&self.g___c_308, &o_7373);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_clamp_2(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7482: i64 = 0;
        let mut y_2_7483: i64 = 0;
        let mut c_2_7484: Arr<f64> = <Arr<f64>>::u();
        x_2_7482 = x_367;;
        y_2_7483 = y_368;;
        if (((((x_2_7482 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7482 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7483 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7483 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7484 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7483 * 128) + x_2_7482) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7484.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7484.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7484.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7484.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7484.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7484.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7879: i64 = 0;
        let mut y_2_7880: i64 = 0;
        x_2_7879 = i64f(m::floor(x_1316));;
        y_2_7880 = i64f(m::floor(y_1317));;
        if ((((x_2_7879 < 0) || (y_2_7880 < 0)) || (x_2_7879 >= 128)) || (y_2_7880 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7880 * 128) + x_2_7879)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7879, y_2_7880, &col_1318, a_1319);
    }

    fn f_anon_1028(&self, e_7289: &R<S1>) {
        let mut a_7290: f64 = f64::NAN;
        let mut i_7291: i64 = 0;
        a_7290 = ((self.f_env_151(e_7289.p_.get(), 0.15, 0.6) * self.f_clamp_936_0(((self.g_w1_6404.r().d[0].get() * 2.0) - 1.0), 0, 1)) * self.g_N_6400.get());
        if (a_7290 > 0.02) {
            i_7291 = 0;;
            'l1: while (i_7291 < 12) {
                self.f_ep_141(((66.0 + (e_7289.p_.get() * 40.0)) - (i_7291 as f64)), ((4.0 + (e_7289.p_.get() * 8.0)) - ((i_7291 as f64) * 0.2)), &(if (i_7291 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![184.0, 240.0, 224.0]) }), (a_7290 * (1.0 - ((i_7291 as f64) / 12.0))));
                i_7291 = i_7291 + 1;
            }
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1028 => { self.f_anon_1028(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1033(&self, e_7318: &R<S21>) -> f64 {
        return e_7318.w_.get();
    }

    fn f_anon_1034(&self, e_7319: &R<S21>) -> f64 {
        return e_7319.z_.get();
    }

    fn f_anon_1035(&self, e_7320: &R<S21>) -> f64 {
        return e_7320.u_.get();
    }

    fn f_anon_1036(&self, e_7321: &R<S21>) -> f64 {
        return e_7321.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S21>) -> f64 {
        match f_ {
            1033 => self.f_anon_1033(a0_),
            1034 => self.f_anon_1034(a0_),
            1035 => self.f_anon_1035(a0_),
            1036 => self.f_anon_1036(a0_),
            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64) -> f64 {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64) -> f64 {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call6(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64) -> f64 {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
