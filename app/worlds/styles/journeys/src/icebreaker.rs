// Converted from the JS world "icebreaker" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("icebreaker.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/1ac8eaf141.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("sundog", 800.0, 40.0).ok(|q| (!q.night && q.clear)),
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
    jib3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jib3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// tw V sx v lf hv pb wp sg sp cl rb rw rt fq fa fn cs dog lk wi wa bm dk cr ha wet slu fld cap sea op th dg
    d: [Cell<f64>; 34],
    x: Extra<f64>,
    w_: JC<R<S21>>,
    pr_: JC<R<S22>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    bk_: JC<NMap<f64>>,
    cv_: JC<NMap<f64>>,
    rf_: JC<NMap<f64>>,
    sfr_: JC<R<S11>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), bk_: Ld::ld(r), cv_: Ld::ld(r), rf_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 34] = [Sym(187), Sym(88), Sym(188), Sym(120), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(160), Sym(149), Sym(150), Sym(148), Sym(142), Sym(143), Sym(145), Sym(147), Sym(151), Sym(152), Sym(207), Sym(208)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 187 => Some(0), 88 => Some(1), 188 => Some(2), 120 => Some(3), 189 => Some(4), 190 => Some(5), 191 => Some(6), 192 => Some(7), 193 => Some(8), 194 => Some(9), 195 => Some(10), 196 => Some(11), 197 => Some(12), 198 => Some(13), 199 => Some(14), 200 => Some(15), 201 => Some(16), 202 => Some(17), 203 => Some(18), 204 => Some(19), 205 => Some(20), 206 => Some(21), 160 => Some(22), 149 => Some(23), 150 => Some(24), 148 => Some(25), 142 => Some(26), 143 => Some(27), 145 => Some(28), 147 => Some(29), 151 => Some(30), 152 => Some(31), 207 => Some(32), 208 => Some(33), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S33>>,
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
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S12 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> f64 { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S23>>; 12],
    x: Extra<R<S23>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(161), Sym(186), Sym(133), Sym(146), Sym(141), Sym(144), Sym(135), Sym(153), Sym(134)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 161 => Some(3), 186 => Some(4), 133 => Some(5), 146 => Some(6), 141 => Some(7), 144 => Some(8), 135 => Some(9), 153 => Some(10), 134 => Some(11), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> R<S23> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S23>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    p_: JC<Arr<Arr<f64>>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { w_: Ld::ld(r), h_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S15 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S16 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S17 {
    /// hail storm
    d: [JC<R<S18>>; 2],
    x: Extra<R<S18>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 2] = [Sym(141), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 134 => Some(1), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    w_: Cell<f64>,
    m_: JC<Ta<u8>>,
    h_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), m_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S19 {
    ord: Ord_,
    /// partly partly2 windy windy2 hail storm
    d: [JC<R<S20>>; 6],
    x: Extra<R<S20>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 6] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 141 => Some(4), 134 => Some(5), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> R<S20> { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S20>) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S20 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    s_: Cell<f64>,
    e_: JC<Arr<[f64; 2]>>,
    z_: Cell<f64>,
    b_: JC<Arr<[f64; 4]>>,
    l_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { w_: Ld::ld(r), h_: Ld::ld(r), s_: Ld::ld(r), e_: Ld::ld(r), z_: Ld::ld(r), b_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S21 {
    /// clear lightning partly windy hail cloudy sleet rain downpour snow storm fog
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(136), Sym(153), Sym(138), Sym(137), Sym(141), Sym(161), Sym(144), Sym(133), Sym(146), Sym(135), Sym(134), Sym(186)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 153 => Some(1), 138 => Some(2), 137 => Some(3), 141 => Some(4), 161 => Some(5), 144 => Some(6), 133 => Some(7), 146 => Some(8), 135 => Some(9), 134 => Some(10), 186 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// downpour storm rain sleet snow hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 6] = [Sym(146), Sym(134), Sym(133), Sym(144), Sym(135), Sym(141)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 134 => Some(1), 133 => Some(2), 144 => Some(3), 135 => Some(4), 141 => Some(5), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    s_: JC<Arr<Arr<Arr<f64>>>>,
    a_: JC<Arr<Arr<f64>>>,
    r_: JC<Arr<Arr<f64>>>,
    l_: Cell<[f64; 3]>,
    v_: Cell<[f64; 3]>,
    t_: Cell<f64>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    x_: Cell<f64>,
    b_: Cell<[f64; 3]>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { s_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), t_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), x_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S24 {
    ord: Ord_,
    /// partly partly2 windy windy2 hail storm
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 6] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 141 => Some(4), 134 => Some(5), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S25 {
    /// rain downpour sleet hail
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 4] = [Sym(133), Sym(146), Sym(144), Sym(141)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 146 => Some(1), 144 => Some(2), 141 => Some(3), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// rain downpour sleet snow storm
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 5] = [Sym(133), Sym(146), Sym(144), Sym(135), Sym(134)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 146 => Some(1), 144 => Some(2), 135 => Some(3), 134 => Some(4), _ => None } }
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
    /// partly partly2 windy windy2 hail storm
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 6] = [Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 137 => Some(2), 140 => Some(3), 141 => Some(4), 134 => Some(5), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> f64 { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// cloudy rain downpour sleet snow
    d: [JC<Arr<[f64; 2]>>; 5],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 5] = [Sym(161), Sym(133), Sym(146), Sym(144), Sym(135)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 161 => Some(0), 133 => Some(1), 146 => Some(2), 144 => Some(3), 135 => Some(4), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(161), Sym(186), Sym(133), Sym(146), Sym(141), Sym(144), Sym(135), Sym(153), Sym(134)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 161 => Some(3), 186 => Some(4), 133 => Some(5), 146 => Some(6), 141 => Some(7), 144 => Some(8), 135 => Some(9), 153 => Some(10), 134 => Some(11), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S10>,
    g_WFLOOR_300: Cell<f64>,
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
    g_cx1_6361: Cell<f64>,
    g_HOUR_6386: R<S12>,
    g_SC_6392: R<S13>,
    g_PN_6393: Arr<Sym>,
    g_D_6394: Cell<f64>,
    g_U_6395: Cell<f64>,
    g_N_6396: Cell<f64>,
    g_S_6397: JC<R<S7>>,
    g_t_6398: Cell<f64>,
    g_dt_6399: Cell<f64>,
    g_w1_6400: JC<R<S21>>,
    g_pr_6401: JC<R<S22>>,
    g_SK_6402: JC<Arr<Arr<f64>>>,
    g_AMB_6403: JC<Arr<f64>>,
    g_DAMB_6404: JC<Arr<f64>>,
    g_LMP_6405: Cell<f64>,
    g_HZ_6406: Cell<f64>,
    g_HZC_6407: JC<Arr<f64>>,
    g_SUN_6408: Cell<f64>,
    g_MOON_6409: Cell<f64>,
    g_WD_6410: Cell<f64>,
    g_LC_6411: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6412: JC<NMap<NMap<Arr<f64>>>>,
    g_WCL_6415: JC<Arr<f64>>,
    g_fl_6416: Cell<f64>,
    g_FN_6417: Cell<f64>,
    g_wet_6419: Cell<f64>,
    g_slu_6420: Cell<f64>,
    g_fld_6421: Cell<f64>,
    g_cap_6422: Cell<f64>,
    g_sea_6423: Cell<f64>,
    g_TH_6424: Cell<f64>,
    g_CAM_6425: Cell<f64>,
    g_SX_6426: Cell<f64>,
    g_WW_6428: Ta<f64>,
    g_RR_6436: Ta<f64>,
    g_RL_6437: Ta<i32>,
    g_ED_6438: JC<Arr<Ta<u8>>>,
    g_TN_6439: Arr<Ta<u8>>,
    g_PL_6440: Arr<Ta<u8>>,
    g_WV_6441: Arr<Ta<u8>>,
    g_BERG_6442: JC<Arr<R<S15>>>,
    g_RIDGE_6443: JC<Arr<R<S16>>>,
    g_CLD_6444: JC<R<S17>>,
    g_BG_6447: Arr<R<S14>>,
    g_CS_6452: R<S19>,
    g_CPX_6453: R<S24>,
    g_CPY_6454: R<S30>,
    g_EDG_6457: R<S31>,
    g_HKY_6461: Ta<f64>,
    g_HVL_6462: Ta<f64>,
    g_LIKE_6473: R<S32>,
    g_ICE_6480: JC<Arr<Arr<f64>>>,
    g_WTR_6481: JC<Arr<Arr<f64>>>,
    g_FA_6482: Ta<i8>,
    g_NY_6483: Ta<f64>,
    g_RP_6489: Arr<[f64; 3]>,
    g_L2_6496: Cell<i64>,
    g_DK_6504: Ta<i8>,
    g_KL_6505: Ta<i8>,
    g_FL_6506: Ta<i8>,
    g_OX_6507: Cell<f64>,
    g_OY_6508: Cell<i64>,
    g_TOPS_6512: Arr<[f64; 4]>,
    g_SLD_6514: Cell<f64>,
    g_MF_6524: JC<Arr<f64>>,
    g_STX_6525: Ta<i8>,
    g_OPEN_6537: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "icebreaker";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_cx1_6361: Ld::ld(r), g_HOUR_6386: Ld::ld(r), g_SC_6392: Ld::ld(r), g_PN_6393: Ld::ld(r), g_D_6394: Ld::ld(r), g_U_6395: Ld::ld(r), g_N_6396: Ld::ld(r), g_S_6397: Ld::ld(r), g_t_6398: Ld::ld(r), g_dt_6399: Ld::ld(r), g_w1_6400: Ld::ld(r), g_pr_6401: Ld::ld(r), g_SK_6402: Ld::ld(r), g_AMB_6403: Ld::ld(r), g_DAMB_6404: Ld::ld(r), g_LMP_6405: Ld::ld(r), g_HZ_6406: Ld::ld(r), g_HZC_6407: Ld::ld(r), g_SUN_6408: Ld::ld(r), g_MOON_6409: Ld::ld(r), g_WD_6410: Ld::ld(r), g_LC_6411: Ld::ld(r), g_RC_6412: Ld::ld(r), g_WCL_6415: Ld::ld(r), g_fl_6416: Ld::ld(r), g_FN_6417: Ld::ld(r), g_wet_6419: Ld::ld(r), g_slu_6420: Ld::ld(r), g_fld_6421: Ld::ld(r), g_cap_6422: Ld::ld(r), g_sea_6423: Ld::ld(r), g_TH_6424: Ld::ld(r), g_CAM_6425: Ld::ld(r), g_SX_6426: Ld::ld(r), g_WW_6428: Ld::ld(r), g_RR_6436: Ld::ld(r), g_RL_6437: Ld::ld(r), g_ED_6438: Ld::ld(r), g_TN_6439: Ld::ld(r), g_PL_6440: Ld::ld(r), g_WV_6441: Ld::ld(r), g_BERG_6442: Ld::ld(r), g_RIDGE_6443: Ld::ld(r), g_CLD_6444: Ld::ld(r), g_BG_6447: Ld::ld(r), g_CS_6452: Ld::ld(r), g_CPX_6453: Ld::ld(r), g_CPY_6454: Ld::ld(r), g_EDG_6457: Ld::ld(r), g_HKY_6461: Ld::ld(r), g_HVL_6462: Ld::ld(r), g_LIKE_6473: Ld::ld(r), g_ICE_6480: Ld::ld(r), g_WTR_6481: Ld::ld(r), g_FA_6482: Ld::ld(r), g_NY_6483: Ld::ld(r), g_RP_6489: Ld::ld(r), g_L2_6496: Ld::ld(r), g_DK_6504: Ld::ld(r), g_KL_6505: Ld::ld(r), g_FL_6506: Ld::ld(r), g_OX_6507: Ld::ld(r), g_OY_6508: Ld::ld(r), g_TOPS_6512: Ld::ld(r), g_SLD_6514: Ld::ld(r), g_MF_6524: Ld::ld(r), g_STX_6525: Ld::ld(r), g_OPEN_6537: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1041(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8561: i64 = 0;
        let mut k_3_8562: i64 = 0;
        let mut k_4_8563: i64 = 0;
        let mut i_2_8564: i64 = 0;
        let mut i_3_8565: i64 = 0;
        let mut i_4_8566: i64 = 0;
        let mut p_2_8571: i64 = 0;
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
        i_2_8564 = 0;;
        'l2: while (i_2_8564 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8564 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8564 = i_2_8564 + 1;
        }
        i_3_8565 = 0;;
        'l3: while (i_3_8565 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8565 = i_3_8565 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8566 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8566 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8566 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8566; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8566, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8566, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8561 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8566; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8561) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8562 = (H_3761.geti(i_4_8566) - p_3765);;
                    k_4_8563 = (if (k_3_8562 < (-1)) { 0 } else { (if (k_3_8562 < 0) { 1 } else { (if (k_3_8562 == 0) { 2 } else { (if (k_3_8562 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8571 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8566; let t6 = self.f_sym_594((4096 + (((p_2_8571 * 5) + k_4_8563) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_setClip_18(&self, x_363: i64, y_364: i64, w_365: i64, h_366: f64) {
        self.g_clip_6.x0_.set((0.max(x_363) as f64));;
        self.g_clip_6.y0_.set((0.max(y_364) as f64));;
        self.g_clip_6.x1_.set((128.min((x_363 + w_365)) as f64));;
        self.g_clip_6.y1_.set(m::min(64.0, ((y_364 as f64) + h_366)));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_hsh_938_0(&self, n_6544: f64) -> f64 {
        let mut n_2_9907: f64 = f64::NAN;
        n_2_9907 = (m::sin(((n_6544 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9907 - (i64f(m::floor(n_2_9907)) as f64));
    }

    fn f_wrap_951_0(&self, v_6620: i64, n_6621: i64) -> f64 {
        return ((((v_6620 as f64) % (n_6621 as f64)) + (n_6621 as f64)) % (n_6621 as f64));
    }

    fn f_wrap_951_1(&self, v_6620: i64, n_6621: f64) -> f64 {
        return ((((v_6620 as f64) % n_6621) + n_6621) % n_6621);
    }

    fn f_wrap_951_2(&self, v_6620: f64, n_6621: i64) -> f64 {
        return (((v_6620 % (n_6621 as f64)) + (n_6621 as f64)) % (n_6621 as f64));
    }

    fn f_lerp_937_0(&self, a_6541: f64, b_6542: f64, t_6543: f64) -> f64 {
        return (a_6541 + ((b_6542 - a_6541) * t_6543));
    }

    fn f_np_952(&self, o_6622: f64, l_6623: i64, s_6624: i64, per_6625: i64) -> f64 {
        let mut n_6626: i64 = 0;
        let mut u_6627: f64 = f64::NAN;
        let mut i_6628: i64 = 0;
        let mut f_6629: f64 = f64::NAN;
        let mut f_2_9933: f64 = f64::NAN;
        n_6626 = i64f(m::round(((per_6625 as f64) / (l_6623 as f64))));
        u_6627 = (self.f_wrap_951_2(o_6622, per_6625) / (l_6623 as f64));
        i_6628 = i64f(m::floor(u_6627));
        f_6629 = (u_6627 - (i_6628 as f64));
        f_2_9933 = ((f_6629 * f_6629) * (3.0 - (2.0 * f_6629)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((((i_6628 as f64) % (n_6626 as f64)) + ((s_6624 * 131) as f64))), self.f_hsh_938_0(((((i_6628 + 1) as f64) % (n_6626 as f64)) + ((s_6624 * 131) as f64))), f_2_9933);
    }

    fn f_clamp_936_0(&self, v_6538: i64, a_6539: i64, b_6540: i64) -> i64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_growIce_963(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let l_g_RL_6437 = self.g_RL_6437.sl();
        let mut G_6689: i64 = 0;
        let mut nx_6690: f64 = f64::NAN;
        let mut nz_6691: i64 = 0;
        let mut PX_6692: Arr<f64> = <Arr<f64>>::u();
        let mut PZ_6693: Arr<f64> = <Arr<f64>>::u();
        let mut i_6694: i64 = 0;
        let mut j_6695: i64 = 0;
        let mut y_6696: i64 = 0;
        let mut x_6697: i64 = 0;
        let mut X_6698: f64 = f64::NAN;
        let mut Z_6699: f64 = f64::NAN;
        let mut a_6700: i64 = 0;
        let mut b_6701: i64 = 0;
        let mut d_6702: f64 = f64::NAN;
        let mut d1_6703: f64 = f64::NAN;
        let mut d2_6704: f64 = f64::NAN;
        let mut id_6705: f64 = f64::NAN;
        let mut q_6706: f64 = f64::NAN;
        let mut e_6707: f64 = f64::NAN;
        let mut n_6708: i64 = 0;
        let mut k_6709: f64 = f64::NAN;
        let mut r_6710: f64 = f64::NAN;
        let mut j_2_9949: i64 = 0;
        let mut i_3_9951: i64 = 0;
        let mut k_3_9963: i64 = 0;
        let mut q_3_9965: f64 = f64::NAN;
        let mut q_4_9966: f64 = f64::NAN;
        let mut q_5_9967: f64 = f64::NAN;
        let mut d_3_9970: f64 = f64::NAN;
        G_6689 = 75;
        nx_6690 = (1200.0 / (G_6689 as f64));
        nz_6691 = 9;
        PX_6692 = Arr::<f64>::of(vec![]);
        PZ_6693 = Arr::<f64>::of(vec![]);
        self.g_ED_6438.set(Arr::<Ta<u8>>::of(vec![]));;
        j_6695 = 0;;
        'l1: while (j_6695 < nz_6691) {
            i_6694 = 0;;
            'l2: while ((i_6694 as f64) < nx_6690) {
                let _ = PX_6692.clone().push(((((i_6694 as f64) + 0.12) + (0.76 * self.f_hsh_938_0((((i_6694 as f64) * 7.1) + ((j_6695 as f64) * 31.7))))) * (G_6689 as f64)));
                let _ = PZ_6693.clone().push(((((j_6695 as f64) + 0.12) + (0.76 * self.f_hsh_938_0(((((i_6694 as f64) * 11.3) + ((j_6695 as f64) * 57.1)) + 3.0)))) * (G_6689 as f64)));
                i_6694 = i_6694 + 1;
            }
            j_6695 = j_6695 + 1;
        }
        y_6696 = 32;;
        'l3: while (y_6696 < 64) {
            r_6710 = { let t0 = y_6696; let t1 = (((y_6696 - 31) as f64) / ((53 - 31) as f64)); l_g_RR_6436.set(t0, t1); t1 };;
            n_6708 = { let t2 = y_6696; let t3 = i64f(m::round((1200.0 * r_6710))); l_g_RL_6437.seti(t2, t3); t3 };;
            self.g_ED_6438.r().set(y_6696, Ta::<u8>::new((n_6708 as f64)));;
            self.g_TN_6439.set(y_6696, Ta::<u8>::new((n_6708 as f64)));;
            self.g_PL_6440.set(y_6696, Ta::<u8>::new((n_6708 as f64)));;
            self.g_WV_6441.set(y_6696, Ta::<u8>::new((n_6708 as f64)));;
            Z_6699 = (if (y_6696 > 44) { (((64 - y_6696) as f64) * 9.4) } else { ((188 + ((44 - y_6696) * 17)) as f64) });;
            x_6697 = 0;;
            'l4: while (x_6697 < n_6708) {
                X_6698 = (((x_6697 as f64) / (n_6708 as f64)) * 1200.0);;
                d1_6703 = { let a_ = 1000000000.0; d2_6704 = a_; a_ };;
                id_6705 = 0.0;;
                i_3_9951 = i64f(m::floor((X_6698 / (G_6689 as f64))));;
                j_2_9949 = i64f(m::floor((Z_6699 / (G_6689 as f64))));;
                b_6701 = (-1);;
                'l5: while (b_6701 < 2) {
                    a_6700 = (-1);;
                    'l6: while (a_6700 < 2) {
                        k_6709 = ((self.f_wrap_951_0((j_2_9949 + b_6701), nz_6691) * nx_6690) + self.f_wrap_951_1((i_3_9951 + a_6700), nx_6690));;
                        q_6706 = ((PX_6692.getf(k_6709) + ((((i_3_9951 + a_6700) as f64) - self.f_wrap_951_1((i_3_9951 + a_6700), nx_6690)) * (G_6689 as f64))) - X_6698);;
                        e_6707 = ((PZ_6693.getf(k_6709) + ((((j_2_9949 + b_6701) as f64) - self.f_wrap_951_0((j_2_9949 + b_6701), nz_6691)) * (G_6689 as f64))) - Z_6699);;
                        d_6702 = m::sqrt(((q_6706 * q_6706) + (e_6707 * e_6707)));;
                        if (d_6702 < d1_6703) {
                            d2_6704 = d1_6703;;
                            d1_6703 = d_6702;;
                            id_6705 = k_6709;;
                        } else {
                            if (d_6702 < d2_6704) {
                                d2_6704 = d_6702;;
                            }
                        }
                        a_6700 = a_6700 + 1;
                    }
                    b_6701 = b_6701 + 1;
                }
                d_3_9970 = ((d2_6704 - d1_6703) + (5.0 * (self.f_np_952(X_6698, 12, (i32i(y_6696) >> (1 & 31)), 1200) - 0.5)));;
                if (y_6696 < 37) {
                    d_3_9970 = (((30.0 * self.f_np_952(X_6698, 200, (y_6696 + 5), 1200)) + (10.0 * (self.f_np_952(X_6698, 100, (i32i(y_6696) >> (1 & 31)), 1200) - 0.5))) - 3.0);;
                }
                { let t4 = (self.g_ED_6438.r().get(y_6696)); let t5 = x_6697; let t6 = self.f_clamp_936_0(i64f(m::round((d_3_9970 * 3.4))), 1, 255); t4.seti(t5, t6); };
                q_3_9965 = self.f_hsh_938_0(((id_6705 * 1.9) + 4.0));;
                k_3_9963 = (if (q_3_9965 > 0.55) { 0 } else { (if (q_3_9965 > 0.2) { 1 } else { 2 }) });;
                q_4_9966 = ((self.f_np_952(X_6698, 100, (40 + (i32i(y_6696) >> (1 & 31))), 1200) * 0.7) + (self.f_np_952(X_6698, 50, (60 + (i32i(y_6696) >> (1 & 31))), 1200) * 0.3));;
                if (q_4_9966 > 0.68) {
                    k_3_9963 = 0.max((k_3_9963 - 1));;
                } else {
                    if (q_4_9966 < 0.27) {
                        k_3_9963 = 3.min((k_3_9963 + 1));;
                    }
                }
                self.g_TN_6439.at(y_6696).seti(x_6697, k_3_9963);;
                { let t7 = self.g_PL_6440.get(y_6696); let t8 = x_6697; let t9 = (if (y_6696 < 37) { 255 } else { self.f_clamp_936_0(i64f(m::round((((120.0 - (d_3_9970 * 2.6)) + (self.f_hsh_938_0(((id_6705 * 2.3) + 1.0)) * 60.0)) + (26.0 * (self.f_np_952(X_6698, 40, (90 + (i32i(y_6696) >> (1 & 31))), 1200) - 0.5))))), 1, 255) }); t7.seti(t8, t9); };
                q_5_9967 = ((self.f_np_952(X_6698, (if (y_6696 < 44) { 60 } else { 24 }), (200 + y_6696), 1200) * 0.75) + (self.f_np_952(X_6698, 8, (240 + y_6696), 1200) * 0.25));;
                self.g_WV_6441.at(y_6696).seti(x_6697, (if (q_5_9967 > 0.64) { 2 } else { (if (q_5_9967 < 0.38) { 1 } else { 0 }) }));;
                x_6697 = x_6697 + 1;
            }
            y_6696 = y_6696 + 1;
        }
    }

    fn f_inPoly_962(&self, p_6683: &Arr<f64>, x_6684: f64, y_6685: f64) -> bool {
        let mut i_6686: i64 = 0;
        let mut j_6687: i64 = 0;
        let mut r_6688: bool = false;
        r_6688 = false;
        i_6686 = 0;; j_6687 = (p_6683.len() - 2);;
        'l1: while (i_6686 < p_6683.len()) {
            if (((p_6683.get((i_6686 + 1)) > y_6685) != (p_6683.get((j_6687 + 1)) > y_6685)) && (x_6684 < ((((p_6683.get(j_6687) - p_6683.get(i_6686)) * (y_6685 - p_6683.get((i_6686 + 1)))) / (p_6683.get((j_6687 + 1)) - p_6683.get((i_6686 + 1)))) + p_6683.get(i_6686)))) {
                r_6688 = !r_6688;;
            }
            j_6687 = i_6686;; i_6686 = (i_6686 + 2);;
        }
        return r_6688;
    }

    fn f_growPoly_964(&self, o_6711: &R<S14>) -> R<S15> {
        let mut m_6712: Ta<u8> = <Ta<u8>>::u();
        let mut x_6713: i64 = 0;
        let mut y_6714: i64 = 0;
        let mut i_6715: i64 = 0;
        let mut q_6716: Arr<f64> = <Arr<f64>>::u();
        m_6712 = Ta::<u8>::new((o_6711.w_.get() * o_6711.h_.get()));
        i_6715 = 0;;
        'l1: while (i_6715 < o_6711.p_.r().len()) {
            q_6716 = o_6711.p_.r().at(i_6715).slice(1.0, f64::NAN);
            y_6714 = 0;;
            'l2: while ((y_6714 as f64) < o_6711.h_.get()) {
                x_6713 = 0;;
                'l3: while ((x_6713 as f64) < o_6711.w_.get()) {
                    if self.f_inPoly_962(&q_6716, ((x_6713 as f64) + 0.5), ((y_6714 as f64) + 0.5)) {
                        m_6712.setf((((y_6714 as f64) * o_6711.w_.get()) + (x_6713 as f64)), o_6711.p_.r().at(i_6715).get(0));;
                    }
                    x_6713 = x_6713 + 1;
                }
                y_6714 = y_6714 + 1;
            }
            i_6715 = i_6715 + 1;
        }
        return R::new(S15 { w_: Cell::new(o_6711.w_.get()), h_: Cell::new(o_6711.h_.get()), m_: JC::new(m_6712.clone()) });
    }

    fn f_hsh_938_1(&self, n_6544: i64) -> f64 {
        let mut n_2_9907: f64 = f64::NAN;
        n_2_9907 = (m::sin((((n_6544 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9907 - (i64f(m::floor(n_2_9907)) as f64));
    }

    fn f_growRidge_965(&self, w_6717: i64, h_6718: i64, sd_6719: i64) -> R<S16> {
        let mut m_6720: Ta<u8> = <Ta<u8>>::u();
        let mut i_6721: i64 = 0;
        let mut n_6722: i64 = 0;
        let mut x_6723: i64 = 0;
        let mut y_6724: i64 = 0;
        let mut cx_6725: f64 = f64::NAN;
        let mut an_6726: f64 = f64::NAN;
        let mut l_6727: f64 = f64::NAN;
        let mut th_6728: f64 = f64::NAN;
        let mut c_6729: f64 = f64::NAN;
        let mut s_6730: f64 = f64::NAN;
        let mut u_6731: f64 = f64::NAN;
        let mut v_6732: f64 = f64::NAN;
        let mut hh_6733: f64 = f64::NAN;
        let mut x_3_9983: i64 = 0;
        m_6720 = Ta::<u8>::new(((w_6717 * h_6718) as f64));
        n_6722 = i64f(m::round(((w_6717 as f64) / 4.0)));
        i_6721 = 0;;
        'l1: while (i_6721 < n_6722) {
            cx_6725 = (((((i_6721 as f64) + 0.5) / (n_6722 as f64)) * ((w_6717 - 8) as f64)) + 4.0);;
            hh_6733 = (((h_6718 as f64) * (0.35 + (0.65 * m::sin(((((i_6721 as f64) + 0.6) / (n_6722 as f64)) * 3.141592653589793))))) * (0.6 + (0.4 * self.f_hsh_938_1((i_6721 + sd_6719)))));;
            an_6726 = (((self.f_hsh_938_0((((i_6721 as f64) * 3.3) + (sd_6719 as f64))) - 0.5) * 2.1) + (if ((i_6721 as f64) < ((n_6722 as f64) / 2.0)) { 0.5 } else { (-0.5) }));;
            l_6727 = (hh_6733 * 0.95);;
            th_6728 = (1.5 + (1.2 * self.f_hsh_938_0((((i_6721 as f64) * 5.1) + (sd_6719 as f64)))));;
            c_6729 = m::cos(an_6726);;
            s_6730 = m::sin(an_6726);;
            y_6724 = 0;;
            'l2: while (y_6724 < h_6718) {
                x_6723 = 0;;
                'l3: while (x_6723 < w_6717) {
                    u_6731 = ((((x_6723 as f64) - cx_6725) * c_6729) + (((y_6724 - h_6718) as f64) * s_6730));;
                    v_6732 = (((-((x_6723 as f64) - cx_6725)) * s_6730) + (((y_6724 - h_6718) as f64) * c_6729));;
                    if (((v_6732 < 1.0) && (v_6732 > (-l_6727))) && (m::abs(u_6731) < (th_6728 * 1.5))) {
                        { let t0 = ((y_6724 * w_6717) + x_6723); let t1 = (if (v_6732 < ((-l_6727) + 1.4)) { 1 } else { (if ((u_6731 * ((if (c_6729 > 0.0) { 1 } else { (-1) }) as f64)) > (th_6728 * 0.3)) { 1 } else { (if (u_6731 > ((-th_6728) * 0.5)) { 2 } else { (if (self.f_hsh_938_1(((i_6721 * 7) + sd_6719)) > 0.6) { 5 } else { 3 }) }) }) }); m_6720.seti(t0, t1); };
                    }
                    x_6723 = x_6723 + 1;
                }
                y_6724 = y_6724 + 1;
            }
            i_6721 = i_6721 + 1;
        }
        x_3_9983 = 1;;
        'l4: while (x_3_9983 < (w_6717 - 1)) {
            m_6720.seti((((h_6718 - 1) * w_6717) + x_3_9983), { let t2 = m_6720.geti((((h_6718 - 1) * w_6717) + x_3_9983)); if (t2 != 0) { t2 } else { 2 } });;
            x_3_9983 = x_3_9983 + 1;
        }
        return R::new(S16 { w_: Cell::new((w_6717 as f64)), h_: Cell::new((h_6718 as f64)), m_: JC::new(m_6720.clone()) });
    }

    fn f_poly_953(&self, p_6630: &Arr<[f64; 2]>, x_6631: i64) -> f64 {
        let mut i_6632: i64 = 0;
        i_6632 = 1;
        'l1: while (i_6632 < p_6630.len()) {
            if ((x_6631 as f64) <= p_6630.at(i_6632)[0]) {
                return self.f_lerp_937_0(p_6630.at((i_6632 - 1))[1], p_6630.at(i_6632)[1], (((x_6631 as f64) - p_6630.at((i_6632 - 1))[0]) / (p_6630.at(i_6632)[0] - p_6630.at((i_6632 - 1))[0])));
            }
            i_6632 = i_6632 + 1;
        }
        return p_6630.at((p_6630.len() - 1))[1];
    }

    fn f_n1_949_0(&self, x_6611: f64, s_6612: f64) -> f64 {
        let mut i_6613: i64 = 0;
        let mut f_6614: f64 = f64::NAN;
        let mut f_2_9931: f64 = f64::NAN;
        i_6613 = i64f(m::floor(x_6611));
        f_6614 = (x_6611 - (i_6613 as f64));
        f_2_9931 = ((f_6614 * f_6614) * (3.0 - (2.0 * f_6614)));;
        return self.f_lerp_937_0(self.f_hsh_938_0(((i_6613 as f64) + (s_6612 * 131.0))), self.f_hsh_938_0((((i_6613 + 1) as f64) + (s_6612 * 131.0))), f_2_9931);
    }

    fn f_n2_950(&self, x_6615: f64, y_6616: f64, s_6617: f64) -> f64 {
        let mut i_6618: i64 = 0;
        let mut f_6619: f64 = f64::NAN;
        let mut f_2_9932: f64 = f64::NAN;
        i_6618 = i64f(m::floor(y_6616));
        f_6619 = (y_6616 - (i_6618 as f64));
        f_2_9932 = ((f_6619 * f_6619) * (3.0 - (2.0 * f_6619)));;
        return self.f_lerp_937_0(self.f_n1_949_0((x_6615 + ((i_6618 as f64) * 17.3)), (s_6617 + ((i_6618 * 3) as f64))), self.f_n1_949_0((x_6615 + (((i_6618 + 1) as f64) * 17.3)), (s_6617 + (((i_6618 + 1) * 3) as f64))), f_2_9932);
    }

    fn f_f_968(&self, x_6758: f64, y_6759: f64, o_6748: &R<S20>) -> f64 {
        return (self.f_n2_950(((x_6758 / 19.0) + (y_6759 * 0.06)), (y_6759 / 6.5), o_6748.s_.get()) + (0.42 * self.f_n2_950(((x_6758 / 8.0) - (y_6759 * 0.08)), (y_6759 / 3.4), (o_6748.s_.get() + 9.0))));
    }

    fn f_growFront_967(&self, o_6748: &R<S20>) -> R<S18> {
        let mut w_6749: f64 = f64::NAN;
        let mut h_6750: f64 = f64::NAN;
        let mut m_6751: Ta<u8> = <Ta<u8>>::u();
        let mut x_6752: i64 = 0;
        let mut y_6753: i64 = 0;
        let mut b_6754: f64 = f64::NAN;
        let mut q_6755: f64 = f64::NAN;
        let mut g_6757: f64 = f64::NAN;
        w_6749 = o_6748.w_.get();
        h_6750 = o_6748.h_.get();
        m_6751 = Ta::<u8>::new((w_6749 * h_6750));
        x_6752 = 0;;
        'l1: while ((x_6752 as f64) < w_6749) {
            b_6754 = ((self.f_poly_953(&o_6748.e_.get(), x_6752) + (3.4 * (self.f_n1_949_0(((x_6752 as f64) / 6.5), (o_6748.s_.get() + 3.0)) - 0.5))) + (2.0 * (self.f_n1_949_0(((x_6752 as f64) / 2.3), (o_6748.s_.get() + 4.0)) - 0.5)));;
            y_6753 = 0;;
            'l2: while (((y_6753 as f64) <= b_6754) && ((y_6753 as f64) < h_6750)) {
                g_6757 = (b_6754 - (y_6753 as f64));;
                q_6755 = ((2.9 - ((6.5 * (self.f_f_968(((x_6752 as f64) + 2.4), ((y_6753 as f64) - 1.6), &o_6748) - self.f_f_968((x_6752 as f64), (y_6753 as f64), &o_6748))) * -1.0)) - 0.0);;
                q_6755 = (q_6755 + (if (g_6757 < 2.0) { 1.5 } else { (if (g_6757 < 5.0) { 0.7 } else { (if (g_6757 < 9.0) { 0.0 } else { (-0.3) }) }) }));;
                { let t0 = (((y_6753 as f64) * w_6749) + (x_6752 as f64)); let t1 = self.f_clamp_936_0(i64f(m::round(q_6755)), 1, 5); m_6751.setif(t0, t1); };
                y_6753 = y_6753 + 1;
            }
            x_6752 = x_6752 + 1;
        }
        return R::new(S18 { w_: Cell::new(w_6749), m_: JC::new(m_6751.clone()), h_: Cell::new(h_6750) });
    }

    fn f_growCloud_966(&self, o_6734: &R<S20>) -> R<S18> {
        let mut w_6735: f64 = f64::NAN;
        let mut h_6736: f64 = f64::NAN;
        let mut m_6737: Ta<u8> = <Ta<u8>>::u();
        let mut x_6738: i64 = 0;
        let mut y_6739: i64 = 0;
        let mut i_6740: i64 = 0;
        let mut b_6741: [f64; 4] = <[f64; 4]>::u();
        let mut q_6742: f64 = f64::NAN;
        let mut top_6743: f64 = f64::NAN;
        let mut k_6744: f64 = f64::NAN;
        let mut e_6745: f64 = f64::NAN;
        let mut g_6746: f64 = f64::NAN;
        let mut z_6747: f64 = f64::NAN;
        let mut i_2_9986: i64 = 0;
        let mut x_3_9989: i64 = 0;
        let mut q_3_9991: i64 = 0;
        let mut k_2_9992: f64 = f64::NAN;
        let mut k_4_9994: i64 = 0;
        let mut e_3_9997: f64 = f64::NAN;
        let mut y_3_9999: i64 = 0;
        let mut g_3_10001: f64 = f64::NAN;
        w_6735 = o_6734.w_.get();
        h_6736 = o_6734.h_.get();
        m_6737 = Ta::<u8>::new((w_6735 * h_6736));
        z_6747 = { let t0 = o_6734.z_.get(); if tr(t0) { t0 } else { 1.0 } };
        i_6740 = 0;;
        'l1: while (i_6740 < o_6734.b_.r().len()) {
            b_6741 = o_6734.b_.r().get(i_6740);;
            x_6738 = 0;;
            'l2: while ((x_6738 as f64) < w_6735) {
                'c2: {
                    q_6742 = (((x_6738 as f64) - b_6741[0]) / b_6741[1]);;
                    if ((q_6742 < -1.0) || (q_6742 > 1.0)) {
                        break 'c2;
                    }
                    k_6744 = m::pow((1.0 - m::pow(m::abs(q_6742), 2.6)), 0.62);;
                    k_2_9992 = ((i64f(m::round(((k_6744 * 5.0) + (1.1 * (self.f_n1_949_0(((x_6738 as f64) / (3.2 * z_6747)), (o_6734.s_.get() + ((i_6740 * 7) as f64))) - 0.5))))) as f64) / 5.0);;
                    top_6743 = ((b_6741[3] - ((b_6741[3] - b_6741[2]) * k_2_9992)) + (1.8 * (self.f_n1_949_0(((x_6738 as f64) / 2.1), (o_6734.s_.get() + ((i_6740 * 3) as f64))) - 0.5)));;
                    e_6745 = ((b_6741[3] + (1.6 * (self.f_n1_949_0(((x_6738 as f64) / 4.3), ((o_6734.s_.get() + 50.0) + (i_6740 as f64))) - 0.5))) + (self.f_n1_949_0(((x_6738 as f64) / 1.6), (o_6734.s_.get() + 60.0)) - 0.5));;
                    y_6739 = 0.max(i64f(m::round(top_6743)));;
                    'l3: while (((y_6739 as f64) <= e_6745) && ((y_6739 as f64) < h_6736)) {
                        g_6746 = (((((y_6739 as f64) - top_6743) / m::max(3.0, (b_6741[3] - b_6741[2]))) + ((q_6742 * 0.32) * { let t1 = o_6734.l_.get(); if tr(t1) { t1 } else { -1.0 } })) + (0.34 * (self.f_n2_950(((x_6738 as f64) / (5.0 * z_6747)), ((y_6739 as f64) / 2.4), ((o_6734.s_.get() + 30.0) + (i_6740 as f64))) - 0.5)));;
                        m_6737.setif((((y_6739 as f64) * w_6735) + (x_6738 as f64)), (if ((e_6745 - (y_6739 as f64)) < 1.6) { 5 } else { (if (g_6746 < 0.14) { 1 } else { (if (g_6746 < 0.4) { 2 } else { (if (g_6746 < 0.68) { 3 } else { 4 }) }) }) }));;
                        y_6739 = y_6739 + 1;
                    }
                }
                x_6738 = x_6738 + 1;
            }
            i_6740 = i_6740 + 1;
        }
        y_3_9999 = 0;;
        'l4: while ((y_3_9999 as f64) < h_6736) {
            x_3_9989 = 0;;
            'l5: while ((x_3_9989 as f64) < w_6735) {
                if ({ let a_ = m_6737.getif((((y_3_9999 as f64) * w_6735) + (x_3_9989 as f64))); q_3_9991 = a_; a_ } != 0) {
                    k_4_9994 = 0;;
                    i_2_9986 = 0;;
                    'l6: while (i_2_9986 < 4) {
                        g_3_10001 = ((x_3_9989 as f64) + vg(&([1.0, -1.0, 0.0, 0.0]), i_2_9986));;
                        e_3_9997 = ((y_3_9999 as f64) + vg(&([0.0, 0.0, 1.0, -1.0]), i_2_9986));;
                        if (((((g_3_10001 >= 0.0) && (g_3_10001 < w_6735)) && (e_3_9997 >= 0.0)) && (e_3_9997 < h_6736)) && (m_6737.getif(((e_3_9997 * w_6735) + g_3_10001)) != 0)) {
                            k_4_9994 = k_4_9994 + 1;
                        }
                        i_2_9986 = i_2_9986 + 1;
                    }
                    if (k_4_9994 < 2) {
                        m_6737.setif((((y_3_9999 as f64) * w_6735) + (x_3_9989 as f64)), 0);;
                    }
                }
                x_3_9989 = x_3_9989 + 1;
            }
            y_3_9999 = y_3_9999 + 1;
        }
        return R::new(S18 { w_: Cell::new(w_6735), m_: JC::new(m_6737.clone()), h_: Cell::new(h_6736) });
    }

    fn f_grow_969(&self) {
        let mut n_6760: Sym = Sym(0);
        self.f_growIce_963();
        self.g_BERG_6442.set(self.g_BG_6447.clone().map(|b0_: R<S14>, b1_: i64| { self.f_growPoly_964(&b0_) }));;
        self.g_RIDGE_6443.set(Arr::<R<S16>>::of(vec![self.f_growRidge_965(26, 7, 3), self.f_growRidge_965(18, 5, 9), self.f_growRidge_965(34, 9, 17), self.f_growRidge_965(22, 6, 29), self.f_growRidge_965(30, 6, 37)]));;
        self.g_CLD_6444.set(R::new(S17 { d: [JC::new(<R<S18>>::u()), JC::new(<R<S18>>::u())], x: Default::default() }));;
        let t0 = self.g_CS_6452.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            n_6760 = k_;
                { let t1 = self.g_CLD_6444.get(); let t2 = n_6760; let t3 = (if (self.g_CS_6452.dg(n_6760).e_.get()).some() { self.f_growFront_967(&self.g_CS_6452.dg(n_6760)) } else { self.f_growCloud_966(&self.g_CS_6452.dg(n_6760)) }); t1.ds(t2, t3); };
        }
    }

    fn f_clamp_936_1(&self, v_6538: f64, a_6539: i64, b_6540: i64) -> f64 {
        return (if (v_6538 < (a_6539 as f64)) { (a_6539 as f64) } else { (if (v_6538 > (b_6540 as f64)) { (b_6540 as f64) } else { v_6538 }) });
    }

    fn f_sm_948(&self, q_6610: f64) -> f64 {
        let mut q_2_9930: f64 = f64::NAN;
        q_2_9930 = self.f_clamp_936_1(q_6610, 0, 1);;
        return ((q_2_9930 * q_2_9930) * (3.0 - (2.0 * q_2_9930)));
    }

    fn f_go_1030(&self, k_7284: Sym, to_7285: f64, up_7286: i64, dn_7287: i64, dly_7288: i64, first_7279: bool) -> f64 {
        if first_7279 {
            self.g_S_6397.r().ds(k_7284, (to_7285 + 1e-9));;
        } else {
            if (self.g_S_6397.r().dg(k_7284) < to_7285) {
                if (self.g_S_6397.r().d[0].get() > ({ let t0 = dly_7288; if (t0 != 0) { t0 } else { 0 } } as f64)) {
                    self.g_S_6397.r().ds(k_7284, m::min(to_7285, (self.g_S_6397.r().dg(k_7284) + (self.g_dt_6399.get() / (up_7286 as f64)))));;
                }
            } else {
                self.g_S_6397.r().ds(k_7284, m::max(to_7285, (self.g_S_6397.r().dg(k_7284) - (self.g_dt_6399.get() / (dn_7287 as f64)))));;
            }
        }
        return self.g_S_6397.r().dg(k_7284);
    }

    fn f_mixw_956(&self, f_6646: u16) -> f64 {
        let mut r_6647: f64 = f64::NAN;
        let mut i_6648: i64 = 0;
        let mut v_6649: f64 = f64::NAN;
        r_6647 = 1e-9;
        i_6648 = 0;;
        'l1: while (i_6648 < 12) {
            if tr({ let a_ = self.g_w1_6400.r().dg(self.g_PN_6393.get(i_6648)); v_6649 = a_; a_ }) {
                r_6647 = (r_6647 + (self.call3(f_6646, &(self.g_SC_6392.dg(self.g_PN_6393.get(i_6648)))) * v_6649));;
            }
            i_6648 = i_6648 + 1;
        }
        return r_6647;
    }

    fn f_clamp_936_2(&self, v_6538: f64, a_6539: f64, b_6540: f64) -> f64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_957(&self, f_6650: &FnV<dyn Fn(&W, &R<S23>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6651: f64 = f64::NAN;
        let mut g_6652: f64 = f64::NAN;
        let mut b_6653: f64 = f64::NAN;
        let mut i_6654: i64 = 0;
        let mut j_6655: i64 = 0;
        let mut v_6656: f64 = f64::NAN;
        let mut e_6657: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6658: f64 = f64::NAN;
        let mut hw_6659: [f64; 3] = <[f64; 3]>::u();
        let mut c_6660: Arr<f64> = <Arr<f64>>::u();
        r_6651 = 1e-7;
        g_6652 = 1e-7;
        b_6653 = 1e-7;
        hw_6659 = [self.g_D_6394.get(), self.g_U_6395.get(), self.g_N_6396.get()];
        i_6654 = 0;;
        'l1: while (i_6654 < 12) {
            if tr({ let a_ = self.g_w1_6400.r().dg(self.g_PN_6393.get(i_6654)); v_6656 = a_; a_ }) {
                e_6657 = (f_6650.f())(self, &(self.g_SC_6392.dg(self.g_PN_6393.get(i_6654))));;
                j_6655 = 0;;
                'l2: while (j_6655 < 3) {
                    if tr({ let a_ = (vg(&hw_6659, j_6655) * v_6656); q_6658 = a_; a_ }) {
                        c_6660 = self.f_C_1(&e_6657.get(j_6655));;
                        r_6651 = (r_6651 + (c_6660.get(0) * q_6658));;
                        g_6652 = (g_6652 + (c_6660.get(1) * q_6658));;
                        b_6653 = (b_6653 + (c_6660.get(2) * q_6658));;
                    }
                    j_6655 = j_6655 + 1;
                }
            }
            i_6654 = i_6654 + 1;
        }
        return Arr::<f64>::of(vec![r_6651, g_6652, b_6653]);
    }

    fn f_mix_939(&self, a_6545: &Arr<f64>, b_6546: &Arr<f64>, t_6547: f64) -> Arr<f64> {
        let mut a_6545 = a_6545.clone();
        let mut b_6546 = b_6546.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6545.get(0) + ((b_6546.get(0) - a_6545.get(0)) * t_6547)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6545.get(1) + ((b_6546.get(1) - a_6545.get(1)) * t_6547)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6545.get(2) + ((b_6546.get(2) - a_6545.get(2)) * t_6547)) + 0.5)) | i32i(0)) as f64)]);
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

    fn f_make_595(&self, c_3777: &R<S27>) -> R<S11> {
        let mut f_3778: R<S11> = <R<S11>>::u();
        f_3778 = R::new(S11 { m_: JC::new(<R<S28>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(157)) { 1.0 } else { (if (c_3777.size_.get() == Sym(158)) { 0.66 } else { (if (c_3777.size_.get() == Sym(155)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8574: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8574 = (K_3783 - 1);;
        'l2: while (i_2_8574 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8574) * ((i_2_8574 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8574);;
            o_3795.set(i_2_8574, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8574 = i_2_8574 - 1;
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
        let mut j_2_8558: i64 = 0;
        let mut f_2_8559: f64 = f64::NAN;
        let mut g_2_8560: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8559 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8560 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8558 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8559)) + (l_g_NZ_3703.get((a_3745 + j_2_8558)) * f_2_8559)) * (1.0 - g_2_8560)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8559)) + (l_g_NZ_3703.get((b_3746 + j_2_8558)) * f_2_8559)) * g_2_8560));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S11>) {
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
        let mut y_2_8577: i64 = 0;
        let mut y_3_8578: i64 = 0;
        let mut y_4_8579: i64 = 0;
        let mut y_5_8580: i64 = 0;
        let mut y_6_8581: i64 = 0;
        let mut x_3_8583: i64 = 0;
        let mut x_4_8584: i64 = 0;
        let mut x_5_8585: i64 = 0;
        let mut d_3_8587: f64 = f64::NAN;
        let mut c_3_8589: i64 = 0;
        let mut c_4_8590: i64 = 0;
        let mut c_5_8591: i64 = 0;
        let mut b_3_8593: f64 = f64::NAN;
        let mut a_3_8595: f64 = f64::NAN;
        let mut a_4_8596: f64 = f64::NAN;
        let mut i_3_8598: i64 = 0;
        let mut i_4_8599: i64 = 0;
        let mut i_5_8600: i64 = 0;
        let mut p_3_8602: i64 = 0;
        let mut p_4_8603: f64 = f64::NAN;
        let mut j_3_8605: i64 = 0;
        let mut j_4_8606: i64 = 0;
        let mut q_3_8608: i64 = 0;
        let mut q_4_8609: f64 = f64::NAN;
        let mut g_3_8611: i64 = 0;
        let mut g_4_8612: f64 = f64::NAN;
        let mut g_5_8613: f64 = f64::NAN;
        let mut g_6_8614: f64 = f64::NAN;
        let mut g_7_8615: f64 = f64::NAN;
        let mut g_8_8616: f64 = f64::NAN;
        let mut e_3_8618: f64 = f64::NAN;
        let mut e_4_8619: R<S29> = <R<S29>>::u();
        let mut hi_3_8622: f64 = f64::NAN;
        let mut lo_3_8624: f64 = f64::NAN;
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
                g_3_8611 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8611, (a_3813 / d_3816));;
                    H_3822.set(g_3_8611, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8611, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8618 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8618 > 1.01) {
            i_3_8598 = 0;;
            'l5: while (i_3_8598 < A_3821.len()) {
                { let t0 = i_3_8598; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8598) - 0.45) * e_3_8618)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8598; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8598) - 0.4) * e_3_8618)), 0, 1); U_3823.set(t2, t3); };
                i_3_8598 = i_3_8598 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S28 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8583 = 0;;
        'l6: while (x_3_8583 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8583; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8583; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8577 = 0;;
            'l7: while (y_2_8577 < h_3806) {
                if (A_3821.get(((((y_2_8577 + 1) * s_3807) + x_3_8583) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8583) < 0) {
                        m_3824.ty_.r().seti(x_3_8583, y_2_8577);;
                    }
                    m_3824.by_.r().seti(x_3_8583, y_2_8577);;
                }
                y_2_8577 = y_2_8577 + 1;
            }
            x_3_8583 = x_3_8583 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_8599 = 0;;
        'l8: while (i_4_8599 < 2) {
            c_3_8589 = 0;; y_3_8578 = 1;;
            'l9: while (y_3_8578 <= h_3806) {
                if (A_3821.get(((y_3_8578 * s_3807) + (if (i_4_8599 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8589 = c_3_8589 + 1;
                }
                y_3_8578 = y_3_8578 + 1;
            }
            q_3_8608 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8599; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8589 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8589 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8619 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_8608 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8608 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8608 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8608 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8619.clone());
            d_3_8587 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8599 * 40) as f64));;
            x_4_8584 = 0;;
            'l10: while (x_4_8584 < q_3_8608) {
                u_3802 = (((x_4_8584 as f64) + 0.5) / (q_3_8608 as f64));;
                j_3_8605 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8584 as f64) * 1.35)))));;
                if (i_4_8599 != 0) {
                    j_3_8605 = ((w_3805 - 1) - j_3_8605);;
                }
                g_4_8612 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8595 = self.f_cl_590_1((m::pow(g_4_8612, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8584 as f64) * 0.17) / sx_3803) + d_3_8587), 3.0) * 2.0) + self.f_nz_591(((((x_4_8584 as f64) * 0.45) / sx_3803) + d_3_8587), 9.0))))), 0.05, 1);;
                a_4_8596 = (1.0 - ((1.0 - a_3_8595) * m::min(1.0, ((x_4_8584 as f64) / 3.0))));;
                b_3_8593 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8584 as f64) * 0.09) / sx_3803) + d_3_8587), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8579 = (h_3806 - 1);;
                'l11: while (y_4_8579 >= 0) {
                    if (A_3821.get(((((y_4_8579 + 1) * s_3807) + j_3_8605) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8579 as f64);;
                        }
                        lo_3826 = (y_4_8579 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8579 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8579 = y_4_8579 - 1;
                }
                if ((x_4_8584 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8584 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8619.m_.r().set(x_4_8584, (0.85 * m::min(1.0, (((x_4_8584 + 1) as f64) / 4.0))));;
                y_5_8580 = 0;;
                'l12: while (y_5_8580 < h_3806) {
                    'c12: {
                        g_5_8613 = (b_3_8593 + ((((y_5_8580 as f64) + 0.5) - b_3_8593) / (if ((y_5_8580 as f64) < b_3_8593) { a_4_8596 } else { (0.2 + (0.8 * a_4_8596)) })));;
                        p_3_8602 = i64f(m::floor(g_5_8613));;
                        if (((p_3_8602 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8602 > (-5))) {
                            p_3_8602 = 0;;
                        }
                        c_4_8590 = ((y_5_8580 * q_3_8608) + x_4_8584);;
                        if ((p_3_8602 < 0) || (p_3_8602 >= h_3806)) {
                            e_4_8619.k_.r().seti(c_4_8590, 0);;
                            break 'c12;
                        }
                        e_4_8619.p_.r().seti(c_4_8590, ((p_3_8602 * w_3805) + j_3_8605));;
                        g_6_8614 = ((0.5 + (self.f_nz_591((((((x_4_8584 as f64) * 0.1) / sx_3803) + ((y_5_8580 as f64) * 0.05)) + d_3_8587), ((((y_5_8580 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8584 as f64) * 0.31) / sx_3803) + d_3_8587), ((((y_5_8580 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8619.k_.get(); let t15 = c_4_8590; let t16 = self.f_cl_590_0((((g_6_8614 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8602 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8619.k_.get(); let t18 = c_4_8590; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8584 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8615 = self.f_cl_590_0((((p_3_8602 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8619.v_.get(); let t22 = c_4_8590; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8615)) + (0.4 * self.f_nz_591(((((x_4_8584 as f64) * 0.13) / sx_3803) + d_3_8587), ((((y_5_8580 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8599 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8580 = y_5_8580 + 1;
                }
                x_4_8584 = x_4_8584 + 1;
            }
            i_4_8599 = i_4_8599 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8600 = 0;;
        'l13: while (i_5_8600 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8600)) {
                y_6_8581 = 0;;
                'l14: while (y_6_8581 < h_3806) {
                    'c14: {
                        x_5_8585 = 0;;
                        'l15: while ((x_5_8585 < w_3805) && (A_3821.get((((y_6_8581 + 1) * s_3807) + (if (i_5_8600 != 0) { (w_3805 - x_5_8585) } else { (x_5_8585 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8581 * w_3805) + (if (i_5_8600 != 0) { ((w_3805 - 1) - x_5_8585) } else { x_5_8585 })), 1);;
                            x_5_8585 = x_5_8585 + 1;
                        }
                        if (x_5_8585 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8606 = 0;;
                        'l16: while ((j_4_8606 < 26) && ((x_5_8585 + j_4_8606) < w_3805)) {
                            c_5_8591 = (if (i_5_8600 != 0) { (((w_3805 - 1) - x_5_8585) - j_4_8606) } else { (x_5_8585 + j_4_8606) });;
                            g_8_8616 = ((0.45 + (self.f_nz_591(((((c_5_8591 as f64) * 0.09) / sx_3803) + ((i_5_8600 * 40) as f64)), ((((y_6_8581 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8591 as f64) * 0.3) / sx_3803), ((((y_6_8581 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8581 * w_3805) + c_5_8591); let t26 = m::max(m_3824.F_.r().get(((y_6_8581 * w_3805) + c_5_8591)), (1.0 - self.f_cl_590_0((((j_4_8606 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8616, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8581 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8591 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8581 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8606 = j_4_8606 + 1;
                        }
                    }
                    y_6_8581 = y_6_8581 + 1;
                }
            }
            i_5_8600 = i_5_8600 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8603 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8609 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8603) + (((v3_3801 - 0.5) * q_4_8609) * 0.4)));;
        lo_3_8624 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8622 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8624 = { let a_ = f_3796.rest_.get(); hi_3_8622 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8624, hi_3_8622))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S11>, w_3831: f64, t_3832: f64) -> R<S11> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S28> = <R<S28>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8625: f64 = f64::NAN;
        let mut p_2_8626: i64 = 0;
        let mut p_3_8627: f64 = f64::NAN;
        let mut p_4_8628: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8629: i64 = 0;
        let mut a_3_8630: f64 = f64::NAN;
        let mut u_2_8631: f64 = f64::NAN;
        let mut u_3_8632: f64 = f64::NAN;
        let mut u_4_8633: f64 = f64::NAN;
        let mut i_3_8635: i64 = 0;
        let mut k_3_8637: f64 = f64::NAN;
        let mut k_4_8638: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8625 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8625 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8625) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8625);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8625);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8625 < 0.004)) {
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
        if ((w_2_8625 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8625 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8629 = 0;;
            'l1: while (a_2_8629 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8629 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8626 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8626 > 0) && ((p_2_8626 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8626) - m_3838.ty_.r().geti(p_2_8626)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8629 = a_2_8629 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8627 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8627) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8627) as f64)) + (((m_3838.by_.r().getif(p_3_8627) - m_3838.ty_.r().getif(p_3_8627)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8630 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8628 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8628 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8635 = 0;;
            'l2: while (i_3_8635 < p_4_8628.len()) {
                'c2: {
                    u_2_8631 = (f_3830.ub_.get() - p_4_8628.at(i_3_8635)[0]);;
                    if (u_2_8631 < 0.0) {
                        break 'c2;
                    }
                    u_3_8632 = ((if (u_2_8631 < 0.07) { (u_2_8631 / 0.07) } else { m::exp(((-(u_2_8631 - 0.07)) * 4.2)) }) * p_4_8628.at(i_3_8635)[1]);;
                    if (u_3_8632 >= a_3_8630) {
                        a_3_8630 = u_3_8632;;
                        {  let t16 = ((if (((i_3_8635 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8635) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8635 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8635 = i_3_8635 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8633 = ((f_3830.ub_.get() - p_4_8628.at(1)[0]) - 0.03);;
                k_3_8637 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8633 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8633 < k_3_8637) { 1.0 } else { m::exp(((-(u_4_8633 - k_3_8637)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8638 = (self.f_cl_590_0(((w_2_8625 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8630 < 0.02) { 1e-9 } else { (a_3_8630 * k_4_8638) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8638)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_rams_993(&self, m_6993: i64) -> f64 {
        return (((m_6993 * 34) as f64) + (12.0 * self.f_hsh_938_0(((m_6993 as f64) * 1.7))));
    }

    fn f_clamp_936_3(&self, v_6538: f64, a_6539: f64, b_6540: i64) -> f64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > (b_6540 as f64)) { (b_6540 as f64) } else { v_6538 }) });
    }

    fn f_ride_1026(&self) {
        let mut B0_7261: f64 = f64::NAN;
        let mut m_7262: i64 = 0;
        let mut a_7264: f64 = f64::NAN;
        let mut b_7265: f64 = f64::NAN;
        let mut c_7266: f64 = f64::NAN;
        let mut k_7267: i64 = 0;
        let mut lift_7268: i64 = 0;
        let mut sw_7269: f64 = f64::NAN;
        let mut d_7270: i64 = 0;
        let mut k_2_10318: f64 = f64::NAN;
        let mut k_3_10319: f64 = f64::NAN;
        let mut lift_2_10320: f64 = f64::NAN;
        B0_7261 = (self.g_S_6397.r().d[1].get() + 77.0);
        m_7262 = (i64f(m::floor((B0_7261 / 34.0))) + 1);
        k_7267 = 1;
        lift_7268 = 0;
        'l1: while (self.f_rams_993(m_7262) > B0_7261) {
            m_7262 = m_7262 - 1;
        }
        a_7264 = self.f_rams_993(m_7262);;
        b_7265 = self.f_rams_993((m_7262 + 1));;
        c_7266 = ((B0_7261 - a_7264) / (b_7265 - a_7264));;
        k_2_10318 = (if (c_7266 < 0.12) { 1.3 } else { (if (c_7266 < 0.6) { (1.3 - (0.8 * self.f_sm_948(((c_7266 - 0.12) / 0.45)))) } else { (if (c_7266 < 0.76) { (0.5 + (1.2 * self.f_sm_948(((c_7266 - 0.6) / 0.16)))) } else { (1.7 - (0.4 * self.f_sm_948(((c_7266 - 0.76) / 0.24)))) }) }) });;
        lift_2_10320 = (if (c_7266 < 0.62) { ((-4.6) * self.f_sm_948((c_7266 / 0.56))) } else { (if (c_7266 < 0.78) { ((-4.6) + (6.0 * self.f_sm_948(((c_7266 - 0.62) / 0.16)))) } else { (1.4 * (1.0 - self.f_sm_948(((c_7266 - 0.78) / 0.2)))) }) });;
        sw_7269 = self.f_clamp_936_3((1.0 - ((self.g_TH_6424.get() - 40.0) / 40.0)), 0.35, 1);;
        lift_2_10320 = (lift_2_10320 * (sw_7269 * (1.0 - (0.35 * self.g_w1_6400.r().d[1].get()))));;
        k_3_10319 = (1.0 + ((k_2_10318 - 1.0) * sw_7269));;
        { let t0 = self.g_S_6397.get(); let t1 = t0.d[1].get(); let t2 = (t1 + ((self.g_S_6397.r().d[3].get() * k_3_10319) * self.g_dt_6399.get())); t0.d[1].set(t2);  };
        { let t3 = self.g_S_6397.get(); let t4 = t3.d[4].get(); let t5 = (t4 + ((lift_2_10320 - self.g_S_6397.r().d[4].get()) * m::min(1.0, (self.g_dt_6399.get() * 7.0)))); t3.d[4].set(t5);  };
        d_7270 = (if ((c_7266 > 0.62) && (c_7266 < 0.8)) { 1 } else { 0 });;
        { let t6 = self.g_S_6397.get(); let t7 = t6.d[8].get(); let t8 = (t7 + self.f_clamp_936_2(((d_7270 as f64) - self.g_S_6397.r().d[8].get()), ((-self.g_dt_6399.get()) * 0.9), (self.g_dt_6399.get() * 3.5))); t6.d[8].set(t8);  };
        { let t9 = self.g_S_6397.get(); let t10 = self.f_wrap_951_2((self.g_S_6397.r().d[7].get() + (self.g_dt_6399.get() / 4.2)), 1); t9.d[7].set(t10); };
        self.g_S_6397.r().d[6].set(((self.g_S_6397.r().d[4].get() + ((self.g_sea_6423.get() * 3.4) * m::cos((self.g_S_6397.r().d[7].get() * 6.283185307179586)))) + (0.4 * m::sin((self.g_t_6398.get() * 0.7)))));;
        self.g_S_6397.r().d[5].set((((self.g_sea_6423.get() * 1.2) * m::cos(((self.g_S_6397.r().d[7].get() * 6.283185307179586) + 1.1))) + 0.4));;
    }

    fn f_rect_941_0(&self, x_6550: i64, y_6551: i64, w_6552: i64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = x_6550;
        y0_6557 = y_6551;
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6571: i64, y_6572: i64, w_6573: i64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_0(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_px_942_0(&self, x_6566: i64, y_6567: i64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = x_6566;;
        y_2_9915 = y_6567;;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568[0]);;
            l_g_fb_5.set((p_6570 + 1), c_6568[1]);;
            l_g_fb_5.set((p_6570 + 2), c_6568[2]);;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568[0] - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568[1] - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568[2] - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_lerp_937_1(&self, a_6541: i64, b_6542: i64, t_6543: f64) -> f64 {
        return ((a_6541 as f64) + (((b_6542 - a_6541) as f64) * t_6543));
    }

    fn f_glow_947_0(&self, cx_6598: i64, cy_6599: i64, r_6600: i64, col_6601: &Arr<f64>, a_6602: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6603: i64 = 0;
        let mut j_6604: i64 = 0;
        let mut d_6605: i64 = 0;
        let mut x_6606: i64 = 0;
        let mut y_6607: i64 = 0;
        let mut p_6608: i64 = 0;
        let mut r2_6609: i64 = 0;
        let mut cx_2_9921: i64 = 0;
        let mut cy_2_9922: i64 = 0;
        let mut col_2_9923: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9927: f64 = f64::NAN;
        if (a_6602 < 0.02) {
            return;
        }
        col_2_9923 = self.f_C_1(&col_6601);;
        cx_2_9921 = cx_6598;;
        cy_2_9922 = cy_6599;;
        r2_6609 = (r_6600 * r_6600);
        j_6604 = (-r_6600);;
        'l1: while (j_6604 <= r_6600) {
            'c1: {
                y_6607 = (cy_2_9922 + j_6604);;
                if ((y_6607 < 0) || (y_6607 >= 64)) {
                    break 'c1;
                }
                i_6603 = (-r_6600);;
                'l2: while (i_6603 <= r_6600) {
                    'c2: {
                        x_6606 = (cx_2_9921 + i_6603);;
                        d_6605 = ((i_6603 * i_6603) + (j_6604 * j_6604));;
                        if (((d_6605 > r2_6609) || (x_6606 < 0)) || (x_6606 >= 128)) {
                            break 'c2;
                        }
                        d_2_9927 = (a_6602 * (1.0 - (m::sqrt((d_6605 as f64)) / (r_6600 as f64))));;
                        p_6608 = (((y_6607 * 128) + x_6606) * 3);;
                        l_g_fb_5.set(p_6608, m::min(255.0, ((l_g_fb_5.geti(p_6608) as f64) + (col_2_9923.get(0) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 1)) as f64) + (col_2_9923.get(1) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 2)) as f64) + (col_2_9923.get(2) * d_2_9927))));;
                    }
                    i_6603 = i_6603 + 1;
                }
            }
            j_6604 = j_6604 + 1;
        }
    }

    fn f_disc_945(&self, cx_6581: i64, cy_6582: i64, r_6583: i64, c_6584: &Arr<f64>, a_6585: f64) {
        let mut rr_6586: f64 = f64::NAN;
        let mut j_6587: i64 = 0;
        let mut i_6588: i64 = 0;
        rr_6586 = (((r_6583 * r_6583) as f64) + ((r_6583 as f64) * 0.6));
        j_6587 = (-r_6583);;
        'l1: while (j_6587 <= r_6583) {
            i_6588 = r_6583;;
            'l2: while ((((i_6588 * i_6588) + (j_6587 * j_6587)) as f64) > rr_6586) {
                i_6588 = i_6588 - 1;
            }
            self.f_rect_941_0((cx_6581 - i_6588), (cy_6582 + j_6587), ((i_6588 * 2) + 1), 1, &c_6584, a_6585);
            j_6587 = j_6587 + 1;
        }
    }

    fn f_rect_941_1(&self, x_6550: i64, y_6551: i64, w_6552: i64, h_6553: i64, c_6554: [f64; 3], a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554;
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = x_6550;
        y0_6557 = y_6551;
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554[0];
        g_6564 = c_6554[1];
        b_6565 = c_6554[2];
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_px_942_1(&self, x_6566: f64, y_6567: f64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = i64f(m::floor(x_6566));;
        y_2_9915 = i64f(m::floor(y_6567));;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568[0]);;
            l_g_fb_5.set((p_6570 + 1), c_6568[1]);;
            l_g_fb_5.set((p_6570 + 2), c_6568[2]);;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568[0] - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568[1] - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568[2] - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_sundog_973(&self, x_6801: i64, y_6802: i64, a_6803: f64) {
        let mut i_6804: i64 = 0;
        let mut k_6805: i64 = 0;
        let mut q_6806: f64 = f64::NAN;
        k_6805 = (-1);;
        'l1: while (k_6805 < 2) {
            self.f_rect_941_1(((x_6801 + (k_6805 * 17)) - 1), (y_6802 - 2), 3, 5, [255.0, 240.0, 216.0], (0.35 * a_6803));
            self.f_rect_941_1((x_6801 + (k_6805 * 17)), (y_6802 - 3), 1, 7, [255.0, 244.0, 220.0], (0.5 * a_6803));
            self.f_rect_941_1((x_6801 + (k_6805 * 17)), (y_6802 - 1), 1, 3, [255.0, 250.0, 232.0], (0.8 * a_6803));
            k_6805 = (k_6805 + 2);;
        }
        i_6804 = 0;;
        'l2: while (i_6804 < 40) {
            q_6806 = ((-3.141592653589793) + (((i_6804 as f64) / 39.0) * 3.141592653589793));;
            self.f_px_942_1(((x_6801 as f64) + (m::cos(q_6806) * 17.0)), ((y_6802 as f64) + (m::sin(q_6806) * 17.0)), [255.0, 255.0, 255.0], (0.32 * a_6803));
            i_6804 = i_6804 + 1;
        }
    }

    fn f_hshm_974(&self, n_6807: i64) -> f64 {
        let l_g_HKY_6461 = self.g_HKY_6461.sl();
        let l_g_HVL_6462 = self.g_HVL_6462.sl();
        let mut h_6808: i64 = 0;
        h_6808 = (i32i(n_6807) & i32i(511));
        if (l_g_HKY_6461.get(h_6808) != (n_6807 as f64)) {
            l_g_HKY_6461.seti(h_6808, n_6807);;
            { let t0 = h_6808; let t1 = self.f_hsh_938_1(n_6807); l_g_HVL_6462.set(t0, t1); };
        }
        return l_g_HVL_6462.get(h_6808);
    }

    fn f_n1m_975(&self, x_6809: f64, s_6810: i64) -> f64 {
        let mut i_6811: i64 = 0;
        let mut f_6812: f64 = f64::NAN;
        let mut f_2_10033: f64 = f64::NAN;
        i_6811 = i64f(m::floor(x_6809));
        f_6812 = (x_6809 - (i_6811 as f64));
        f_2_10033 = ((f_6812 * f_6812) * (3.0 - (2.0 * f_6812)));;
        return self.f_lerp_937_0(self.f_hshm_974((i_6811 + (s_6810 * 131))), self.f_hshm_974(((i_6811 + 1) + (s_6810 * 131))), f_2_10033);
    }

    fn f_aurora_976(&self, a_6813: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6814: i64 = 0;
        let mut y_6815: i64 = 0;
        let mut p_6816: i64 = 0;
        let mut dx_6817: i64 = 0;
        let mut an_6818: f64 = f64::NAN;
        let mut d_6819: i64 = 0;
        let mut ray_6820: f64 = f64::NAN;
        let mut f0_6821: f64 = f64::NAN;
        let mut f1_6822: f64 = f64::NAN;
        let mut k_6823: f64 = f64::NAN;
        let mut g_6824: f64 = f64::NAN;
        let mut cy_6825: i64 = 0;
        let mut cx_6826: i64 = 0;
        let mut r_6827: f64 = f64::NAN;
        let mut C0_6828: Ta<f64> = <Ta<f64>>::u();
        cy_6825 = 66;
        cx_6826 = 70;
        C0_6828 = Ta::<f64>::new(3.0);
        y_6815 = 0;;
        'l1: while (y_6815 <= 31) {
            x_6814 = 0;;
            'l2: while (x_6814 < 128) {
                'c2: {
                    dx_6817 = (x_6814 - cx_6826);;
                    d_6819 = (cy_6825 - y_6815);;
                    an_6818 = ((dx_6817 as f64) / (d_6819 as f64));;
                    f0_6821 = ((37.0 + (4.4 * m::sin(((an_6818 * 3.1) + (self.g_t_6398.get() * 0.11))))) + (1.6 * m::sin(((an_6818 * 8.0) - (self.g_t_6398.get() * 0.14)))));;
                    if (((d_6819 as f64) < f0_6821) || (((d_6819 as f64) - f0_6821) > 41.5)) {
                        break 'c2;
                    }
                    f1_6822 = (20.0 + (21.0 * self.f_n1m_975((((an_6818 * 2.6) + 30.0) - (self.g_t_6398.get() * 0.07)), 5)));;
                    k_6823 = (((d_6819 as f64) - f0_6821) / f1_6822);;
                    if (k_6823 > 1.0) {
                        break 'c2;
                    }
                    ray_6820 = ((self.f_n1m_975((((an_6818 * 6.0) + 40.0) + (self.g_t_6398.get() * 0.14)), 3) * 0.62) + (self.f_n1m_975((((an_6818 * 17.0) + 40.0) - (self.g_t_6398.get() * 0.22)), 4) * 0.38));;
                    g_6824 = ((((a_6813 * m::pow(ray_6820, 1.25)) * 1.3) * (if (k_6823 < 0.16) { (k_6823 / 0.16) } else { m::pow((1.0 - k_6823), 0.8) })) * (1.0 - ((0.45 * self.f_sm_948((((66 - x_6814) as f64) / 20.0))) * self.f_sm_948((((20 - y_6815) as f64) / 10.0)))));;
                    r_6827 = self.f_sm_948(((k_6823 * 1.5) - 0.35));;
                    p_6816 = (((y_6815 * 128) + x_6814) * 3);;
                    l_g_fb_5.set(p_6816, m::min(255.0, ((l_g_fb_5.geti(p_6816) as f64) + ((20.0 + (130.0 * r_6827)) * g_6824))));;
                    l_g_fb_5.set((p_6816 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6816 + 1)) as f64) + ((220.0 - (130.0 * r_6827)) * g_6824))));;
                    l_g_fb_5.set((p_6816 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6816 + 2)) as f64) + ((110.0 + (70.0 * r_6827)) * g_6824))));;
                }
                x_6814 = x_6814 + 1;
            }
            y_6815 = y_6815 + 1;
        }
    }

    fn f_stamp_970_0(&self, o_6761: &R<S18>, x0_6762: i64, y0_6763: f64, T_6764: &Arr<Arr<f64>>, a_6765: i64, y9_6766: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6767: f64 = f64::NAN;
        let mut m_6768: Ta<u8> = <Ta<u8>>::u();
        let mut x_6769: i64 = 0;
        let mut y_6770: f64 = f64::NAN;
        let mut v_6771: i64 = 0;
        let mut c_6772: Arr<f64> = <Arr<f64>>::u();
        let mut p_6773: f64 = f64::NAN;
        let mut xa_6774: i64 = 0;
        let mut xb_6775: f64 = f64::NAN;
        let mut yb_6776: f64 = f64::NAN;
        w_6767 = o_6761.w_.get();
        m_6768 = o_6761.m_.get();
        xa_6774 = 0.max((-x0_6762));
        xb_6775 = m::min(w_6767, ((128 - x0_6762) as f64));
        yb_6776 = m::min(o_6761.h_.get(), ({ let t0 = y9_6766; if tr(t0) { t0 } else { 64.0 } } - y0_6763));
        if (((xa_6774 as f64) >= xb_6775) || ((a_6765 as f64) < 0.02)) {
            return;
        }
        y_6770 = m::max(0.0, (-y0_6763));;
        'l1: while (y_6770 < yb_6776) {
            x_6769 = xa_6774;;
            'l2: while ((x_6769 as f64) < xb_6775) {
                'c2: {
                    if !({ let a_ = m_6768.getif(((y_6770 * w_6767) + (x_6769 as f64))); v_6771 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6772 = T_6764.get((v_6771 - 1));;
                    p_6773 = (((((y0_6763 + y_6770) * 128.0) + (x0_6762 as f64)) + (x_6769 as f64)) * 3.0);;
                    if (a_6765 >= 1) {
                        l_g_fb_5.setf(p_6773, c_6772.get(0));;
                        l_g_fb_5.setf((p_6773 + 1.0), c_6772.get(1));;
                        l_g_fb_5.setf((p_6773 + 2.0), c_6772.get(2));;
                    } else {
                        { let t1 = p_6773; let t2 = l_g_fb_5.getif(t1); let t3 = ((t2 as f64) + ((c_6772.get(0) - (l_g_fb_5.getif(p_6773) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t1, t3);  };
                        { let t4 = (p_6773 + 1.0); let t5 = l_g_fb_5.getif(t4); let t6 = ((t5 as f64) + ((c_6772.get(1) - (l_g_fb_5.getif((p_6773 + 1.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t4, t6);  };
                        { let t7 = (p_6773 + 2.0); let t8 = l_g_fb_5.getif(t7); let t9 = ((t8 as f64) + ((c_6772.get(2) - (l_g_fb_5.getif((p_6773 + 2.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t7, t9);  };
                    }
                }
                x_6769 = x_6769 + 1;
            }
            y_6770 = y_6770 + 1.0;
        }
    }

    fn f_vl_944_0(&self, x_6576: i64, y_6577: i64, h_6578: i64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941_0(x_6576, y_6577, 1, h_6578, &c_6579, a_6580);
    }

    fn f_sheet_971(&self, n_6777: Sym, a_6778: f64, c_6779: &Arr<f64>, c2_6780: &Arr<f64>, amp_6781: f64, sk_6782: &Arr<f64>) {
        let mut p_6783: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6784: i64 = 0;
        let mut y_6785: i64 = 0;
        let mut u_6786: i64 = 0;
        let mut i_6787: i64 = 0;
        let mut q_6788: f64 = f64::NAN;
        let mut h_6789: f64 = f64::NAN;
        let mut l_6790: f64 = f64::NAN;
        let mut sd_6791: f64 = f64::NAN;
        let mut p_2_10011: f64 = f64::NAN;
        let mut x_2_10012: i64 = 0;
        let mut q_3_10014: f64 = f64::NAN;
        let mut y_3_10016: f64 = f64::NAN;
        p_6783 = self.g_EDG_6457.dg(n_6777);
        sd_6791 = (amp_6781 * 7.0);
        if (a_6778 < 0.02) {
            return;
        }
        h_6789 = ((1.0 - self.f_sm_948(a_6778)) * 32.0);;
        x_6784 = 0;;
        'l1: while (x_6784 < 128) {
            'c1: {
                q_6788 = (((x_6784 as f64) - (self.g_S_6397.r().d[10].get() * 1.6)) / 17.0);;
                y_6785 = i64f(m::round((((self.f_poly_953(&p_6783, x_6784) + (amp_6781 * (self.f_n1_949_0(q_6788, sd_6791) - 0.5))) + (2.0 * (self.f_n1_949_0((q_6788 * 4.3), (sd_6791 + 1.0)) - 0.5))) - h_6789)));;
                if (y_6785 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6784, 0, y_6785, &c_6779, f64::NAN);
                u_6786 = i64f(m::round((1.6 + (2.6 * self.f_n1_949_0((q_6788 * 0.8), (sd_6791 + 3.0))))));;
                self.f_vl_944_0(x_6784, 0.max((y_6785 - u_6786)), u_6786.min(y_6785), &c2_6780, f64::NAN);
            }
            x_6784 = x_6784 + 1;
        }
        i_6787 = 0;;
        'l2: while (i_6787 < 3) {
            l_6790 = (50.0 + (34.0 * self.f_hsh_938_0((((i_6787 * 3) as f64) + sd_6791))));;
            q_3_10014 = (self.f_wrap_951_2(((((i_6787 * 71) as f64) + (self.f_hsh_938_0((sd_6791 + (i_6787 as f64))) * 40.0)) + (self.g_S_6397.r().d[10].get() * (0.8 + (0.6 * self.f_hsh_938_1((i_6787 * 7)))))), 220) - 88.0);;
            y_3_10016 = (3.0 + (self.f_hsh_938_0((((i_6787 as f64) * 5.3) + sd_6791)) * 10.0));;
            x_2_10012 = 0;;
            'l3: while ((x_2_10012 as f64) < l_6790) {
                p_2_10011 = ((2.8 * m::pow(m::sin((((x_2_10012 as f64) / l_6790) * 3.141592653589793)), 0.8)) * (0.35 + self.f_n1_949_0(((x_2_10012 as f64) / 9.0), ((i_6787 as f64) + sd_6791))));;
                if (p_2_10011 > 0.6) {
                    self.f_vl_944_0(i64f(m::round((q_3_10014 + (x_2_10012 as f64)))), i64f(m::round((y_3_10016 - h_6789))), i64f(m::round(p_2_10011)), &sk_6782, (0.5 * a_6778));
                }
                x_2_10012 = x_2_10012 + 1;
            }
            i_6787 = i_6787 + 1;
        }
    }

    fn f_stamp_970_1(&self, o_6761: &R<S18>, x0_6762: f64, y0_6763: f64, T_6764: &Arr<Arr<f64>>, a_6765: i64, y9_6766: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6767: f64 = f64::NAN;
        let mut m_6768: Ta<u8> = <Ta<u8>>::u();
        let mut x_6769: f64 = f64::NAN;
        let mut y_6770: f64 = f64::NAN;
        let mut v_6771: i64 = 0;
        let mut c_6772: Arr<f64> = <Arr<f64>>::u();
        let mut p_6773: f64 = f64::NAN;
        let mut xa_6774: f64 = f64::NAN;
        let mut xb_6775: f64 = f64::NAN;
        let mut yb_6776: f64 = f64::NAN;
        w_6767 = o_6761.w_.get();
        m_6768 = o_6761.m_.get();
        xa_6774 = m::max(0.0, (-x0_6762));
        xb_6775 = m::min(w_6767, (128.0 - x0_6762));
        yb_6776 = m::min(o_6761.h_.get(), ({ let t0 = y9_6766; if tr(t0) { t0 } else { 64.0 } } - y0_6763));
        if ((xa_6774 >= xb_6775) || ((a_6765 as f64) < 0.02)) {
            return;
        }
        y_6770 = m::max(0.0, (-y0_6763));;
        'l1: while (y_6770 < yb_6776) {
            x_6769 = xa_6774;;
            'l2: while (x_6769 < xb_6775) {
                'c2: {
                    if !({ let a_ = m_6768.getif(((y_6770 * w_6767) + x_6769)); v_6771 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6772 = T_6764.get((v_6771 - 1));;
                    p_6773 = (((((y0_6763 + y_6770) * 128.0) + x0_6762) + x_6769) * 3.0);;
                    if (a_6765 >= 1) {
                        l_g_fb_5.setf(p_6773, c_6772.get(0));;
                        l_g_fb_5.setf((p_6773 + 1.0), c_6772.get(1));;
                        l_g_fb_5.setf((p_6773 + 2.0), c_6772.get(2));;
                    } else {
                        { let t1 = p_6773; let t2 = l_g_fb_5.getif(t1); let t3 = ((t2 as f64) + ((c_6772.get(0) - (l_g_fb_5.getif(p_6773) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t1, t3);  };
                        { let t4 = (p_6773 + 1.0); let t5 = l_g_fb_5.getif(t4); let t6 = ((t5 as f64) + ((c_6772.get(1) - (l_g_fb_5.getif((p_6773 + 1.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t4, t6);  };
                        { let t7 = (p_6773 + 2.0); let t8 = l_g_fb_5.getif(t7); let t9 = ((t8 as f64) + ((c_6772.get(2) - (l_g_fb_5.getif((p_6773 + 2.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t7, t9);  };
                    }
                }
                x_6769 = x_6769 + 1.0;
            }
            y_6770 = y_6770 + 1.0;
        }
    }

    fn f_sky_972(&self) {
        let mut y_6792: i64 = 0;
        let mut x_6793: i64 = 0;
        let mut q_6794: f64 = f64::NAN;
        let mut c_6795: Arr<f64> = <Arr<f64>>::u();
        let mut i_6796: i64 = 0;
        let mut a_6797: f64 = f64::NAN;
        let mut n_6798: Sym = Sym(0);
        let mut T_6799: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut r_6800: i64 = 0;
        let mut y_2_10019: i64 = 0;
        let mut y_3_10020: i64 = 0;
        let mut q_3_10022: f64 = f64::NAN;
        let mut q_4_10023: f64 = f64::NAN;
        let mut q_5_10024: i64 = 0;
        let mut a_2_10026: f64 = f64::NAN;
        let mut a_3_10027: f64 = f64::NAN;
        let mut a_4_10028: f64 = f64::NAN;
        let mut i_3_10030: i64 = 0;
        y_6792 = 0;;
        'l1: while (y_6792 < (31 + 2)) {
            q_6794 = (((y_6792 as f64) / 31.0) * 2.0);;
            c_6795 = (if (q_6794 < 1.0) { self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), q_6794) } else { self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), m::min(1.0, (q_6794 - 1.0))) });;
            self.f_hl_943_0(0, y_6792, 128, &c_6795, f64::NAN);
            y_6792 = y_6792 + 1;
        }
        a_6797 = (self.g_N_6396.get() * self.f_clamp_936_1(((((self.g_w1_6400.r().d[0].get() + (self.g_w1_6400.r().d[2].get() * 0.6)) + (self.g_w1_6400.r().d[3].get() * 0.9)) + (self.g_w1_6400.r().d[4].get() * 0.3)) + (self.g_w1_6400.r().d[1].get() * 0.25)), 0, 1));;
        if (a_6797 > 0.05) {
            i_6796 = 0;;
            'l2: while (i_6796 < 36) {
                self.f_px_942_0(i64f(m::floor((self.f_hsh_938_0((((i_6796 as f64) * 17.3) + 5.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_0((((i_6796 as f64) * 23.7) + 8.0)) * 25.0))), (if ((i_6796 % 6) != 0) { [192.0, 200.0, 248.0] } else { [255.0, 255.0, 255.0] }), (a_6797 * ((0.3 + (0.4 * self.f_hsh_938_1((i_6796 * 3)))) + (0.12 * m::sin(((self.g_t_6398.get() * 0.7) + (i_6796 as f64)))))));
                i_6796 = i_6796 + 1;
            }
        }
        a_2_10026 = ((self.g_SUN_6408.get() * (1.0 - self.g_N_6396.get())) * (1.0 - self.f_sm_948((self.g_w1_6400.r().d[1].get() * 2.0))));;
        q_3_10022 = self.f_sm_948((self.g_U_6395.get() + self.g_N_6396.get()));;
        x_6793 = i64f(m::round(self.f_lerp_937_1(103, 117, q_3_10022)));;
        y_2_10019 = i64f(m::round((((self.f_lerp_937_1(17, 27, q_3_10022) - (44.0 * self.f_sm_948((self.g_S_6397.r().d[11].get() * 1.6)))) + (self.g_N_6396.get() * 14.0)) + ((1.0 - self.f_clamp_936_1(((self.g_SUN_6408.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6395.get() > 0.5) { 14 } else { (-40) }) as f64)))));;
        r_6800 = (3 + i64f(m::round((2.0 * self.g_U_6395.get()))));;
        if (a_2_10026 > 0.02) {
            self.f_glow_947_0(x_6793, y_2_10019, (if (self.g_U_6395.get() > 0.3) { 32 } else { 16 }), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 196.0]), &self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 160.0, 64.0]), 0.6), self.g_U_6395.get()), ((0.3 + (0.16 * self.g_U_6395.get())) * a_2_10026));
            self.f_disc_945(x_6793, y_2_10019, r_6800, &self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 252.0, 224.0]), self.f_clamp_936_2((a_2_10026 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_S_6397.r().d[33].get() > 0.02) && (a_2_10026 > 0.3)) {
            self.f_sundog_973(x_6793, y_2_10019, ((self.g_S_6397.r().d[33].get() * a_2_10026) * self.g_w1_6400.r().d[0].get()));
        }
        if ((self.g_N_6396.get() * self.g_MOON_6409.get()) > 0.03) {
            y_3_10020 = (18 + i64f(m::round(((1.0 - self.g_N_6396.get()) * 22.0))));;
            self.f_glow_947_0(112, y_3_10020, 16, &Arr::of(vec![152.0, 184.0, 244.0]), (((0.36 * self.g_N_6396.get()) * self.g_MOON_6409.get()) * (1.0 - self.f_sm_948((self.g_w1_6400.r().d[1].get() * 2.0)))));
            self.f_disc_945(112, y_3_10020, 4, &self.f_mix_939(&self.g_SK_6402.r().get(1), &Arr::of(vec![255.0, 251.0, 232.0]), self.f_clamp_936_2((self.g_MOON_6409.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6400.r().d[1].get() * 2.0))));
            if ((self.g_MOON_6409.get() > 0.6) && (self.g_w1_6400.r().d[1].get() < 0.2)) {
                self.f_rect_941_1(112, (y_3_10020 - 2), 2, 2, [224.0, 220.0, 204.0], f64::NAN);
                self.f_rect_941_1((112 - 2), (y_3_10020 + 1), 2, 1, [224.0, 220.0, 204.0], f64::NAN);
            }
        }
        if ((self.g_w1_6400.r().d[0].get() * self.g_N_6396.get()) > 0.03) {
            self.f_aurora_976((self.g_w1_6400.r().d[0].get() * self.g_N_6396.get()));
        }
        T_6799 = <Arr<Arr<f64>>>::u();;
        i_3_10030 = 0;;
        'l3: while (i_3_10030 < 4) {
            'c3: {
                n_6798 = (Arr::<Sym>::of(vec![Sym(138), Sym(139), Sym(137), Sym(140)])).get(i_3_10030);;
                q_4_10023 = self.g_S_6397.r().m_.r().get((n_6798.0 as f64));;
                if ((q_4_10023 > 131.0) || (q_4_10023 < -68.0)) {
                    break 'c3;
                }
                T_6799 = { let t0 = T_6799.clone(); if t0.some() { t0 } else { Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_mix_939(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_U_6395.get()), &self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6396.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![240.0, 248.0, 255.0]), &self.f_mix_939(&self.g_SK_6402.r().get(2), &self.g_SK_6402.r().get(1), 0.35), self.g_U_6395.get()), &self.f_mix_939(&self.g_SK_6402.r().get(2), &self.g_SK_6402.r().get(1), 0.2), self.g_N_6396.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![216.0, 232.0, 248.0]), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.2), self.g_U_6395.get()), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.45), self.g_N_6396.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![188.0, 216.0, 240.0]), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(0), 0.3), self.g_U_6395.get()), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(0), 0.1), self.g_N_6396.get()), self.f_mix_939(&self.f_mix_939(&Arr::of(vec![168.0, 200.0, 234.0]), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(0), 0.5), self.g_U_6395.get()), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(0), 0.35), self.g_N_6396.get())]) } };;
                self.f_stamp_970_0(&self.g_CLD_6444.r().dg(n_6798), i64f(m::round(q_4_10023)), self.g_CPY_6454.dg(n_6798), &T_6799, 1, f64::NAN);
            }
            i_3_10030 = i_3_10030 + 1;
        }
        self.f_sheet_971(Sym(161), self.g_w1_6400.r().d[5].get(), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(2), 0.42), 4.0, &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.35));
        self.f_sheet_971(Sym(144), self.g_w1_6400.r().d[6].get(), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.15), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(2), 0.3), 5.0, &self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![56.0, 68.0, 76.0]), 0.18));
        self.f_sheet_971(Sym(133), self.g_w1_6400.r().d[7].get(), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(2), 0.22), 3.4, &self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![32.0, 40.0, 80.0]), 0.2));
        self.f_sheet_971(Sym(146), self.g_w1_6400.r().d[8].get(), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(2), 0.2), 2.0, &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.6));
        self.f_sheet_971(Sym(135), self.g_w1_6400.r().d[9].get(), &self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.35), 2.7, &self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.3));
        a_3_10027 = self.g_w1_6400.r().d[4].get();;
        if (a_3_10027 > 0.02) {
            self.f_stamp_970_1(&self.g_CLD_6444.r().d[0].get(), (self.g_CPX_6453.d[4].get() + (i64f(m::round(((1.0 - self.f_sm_948(a_3_10027)) * 96.0))) as f64)), self.g_CPY_6454.d[4].get(), &Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.62), self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.28), self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.62), self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.25), self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![64.0, 76.0, 128.0]), 0.35)]), 1, f64::NAN);
        }
        a_4_10028 = self.g_w1_6400.r().d[10].get();;
        if (a_4_10028 > 0.02) {
            q_5_10024 = i64f(m::round(((1.0 - self.f_sm_948(a_4_10028)) * 34.0)));;
            self.f_rect_941_0(0, 0, 128, 0.max((5 - q_5_10024)), &self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![32.0, 44.0, 56.0]), 0.12), f64::NAN);
            self.f_stamp_970_1(&self.g_CLD_6444.r().d[1].get(), (self.g_CPX_6453.d[5].get() + (i64f(m::round((3.0 * m::sin((self.g_t_6398.get() * 0.07))))) as f64)), (self.g_CPY_6454.d[5].get() - (q_5_10024 as f64)), &Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(2), 0.4), self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.55), self.f_mix_939(&self.g_SK_6402.r().get(0), &self.g_SK_6402.r().get(1), 0.2), self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![32.0, 48.0, 56.0]), 0.12), self.f_mix_939(&self.g_SK_6402.r().get(0), &Arr::of(vec![24.0, 40.0, 48.0]), 0.35)]), 1, f64::NAN);
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S11>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8655: f64 = f64::NAN;
        let mut u_4_8657: f64 = f64::NAN;
        let mut n_2_8659: i64 = 0;
        let mut n_3_8660: i64 = 0;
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
                n_2_8659 = 0;;
                'l3: while (n_2_8659 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8659), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8659) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8659) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8659) * hw_3877[2])));;
                    n_2_8659 = n_2_8659 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8655 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8655)) + (self.f_lum_601(&b_3886) * u_2_8655)));;
                    n_3_8660 = 0;;
                    'l4: while (n_3_8660 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8660) * (1.0 - u_2_8655)) + (b_3886.get(n_3_8660) * u_2_8655)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8660); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8660))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8660 = n_3_8660 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8657 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8657)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8657)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8657)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S11>, hw_3843: [f64; 3]) {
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
        let mut q_2_8642: f64 = f64::NAN;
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
                    q_2_8642 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8642) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8642 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8642 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8642 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8642) * a_3862) + (H_3849.getf((q_2_8642 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8642 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8642 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8642) * a_3862) + (U_3850.getf((q_2_8642 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8642 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8642 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S11>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S11>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S11>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S11>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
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
        let mut lean_2_8678: f64 = f64::NAN;
        let mut run_2_8679: i64 = 0;
        let mut x_3_8681: i64 = 0;
        let mut k_3_8683: i64 = 0;
        let mut k_4_8684: f64 = f64::NAN;
        let mut k_5_8685: i64 = 0;
        let mut k_6_8686: i64 = 0;
        let mut k_7_8687: i64 = 0;
        let mut y0_3_8689: f64 = f64::NAN;
        let mut g_3_8691: f64 = f64::NAN;
        let mut n_3_8693: f64 = f64::NAN;
        let mut y_3_8696: f64 = f64::NAN;
        let mut y_4_8697: i64 = 0;
        let mut v_3_8699: f64 = f64::NAN;
        let mut v_4_8700: f64 = f64::NAN;
        let mut xx_2_8701: f64 = f64::NAN;
        let mut d_2_8702: i64 = 0;
        let mut i_3_8704: i64 = 0;
        let mut bn_3_8706: i64 = 0;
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
        x_3_8681 = best_3939;;
        k_3_8683 = (x_3_8681 - X_3915);;
        y0_3_8689 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8683) as f64));;
        g_3_8691 = self.f_gnd_603_0(&f_3914, x_3_8681);;
        f_3914.bx_.set((x_3_8681 as f64));;
        f_3914.by_.set(y0_3_8689);;
        n_3_8693 = (g_3_8691 - y0_3_8689);;
        lean_2_8678 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8699 = 0.0;;
        run_2_8679 = 0;;
        xx_3941 = (x_3_8681 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8696 = (y0_3_8689 - 3.0);;
        'l3: while (y_3_8696 < g_3_8691) {
            if ({ let o_ = run_2_8679; run_2_8679 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8681 as f64))) > (3.0 + (n_3_8693 * 0.2))) { (if (xx_3941 > (x_3_8681 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8684 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8699 = (((d_3928 as f64) * (if (k_4_8684 < 0.3) { 0.2 } else { (if (k_4_8684 < 0.65) { 0.5 } else { (if (k_4_8684 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8678);;
                run_2_8679 = (if ((v_3_8699 * v_3_8699) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8699), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8685 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8696, (if (y_3_8696 < y0_3_8689) { (0.35 + (0.2 * ((y_3_8696 - y0_3_8689) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8685 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8685 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8685) {
                    self.f_put_606(bn_3932, y_3_8696, (if (y_3_8696 < y0_3_8689) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8685 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8696, v_3_8699]);
            y_3_8696 = y_3_8696 + 1.0;
        }
        bn_3_8706 = (if (n_3_8693 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8704 = 0;;
        'l5: while (i_3_8704 < bn_3_8706) {
            'c5: {
                k_6_8686 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8704 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8706 as f64))) * n_3_8693))));;
                if (k_6_8686 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8686)[0];;
                by_3934 = S_3937.at(k_6_8686)[1];;
                d_2_8702 = (if ((i_3_8704 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8702 = (-d_2_8702);;
                }
                len_3935 = m::min(((g_3_8691 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8693)))) as f64));;
                v_4_8700 = ((d_2_8702 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8701 = (bx_3933 + (d_2_8702 as f64));;
                y_4_8697 = 1;;
                'l6: while ((y_4_8697 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8701)), (by_3934 + (y_4_8697 as f64)), (0.72 - ((0.5 * (y_4_8697 as f64)) / len_3935)), &f_3914);
                    k_7_8687 = i64f(m::round(xx_2_8701));;
                    xx_2_8701 = (xx_2_8701 + (v_4_8700 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8701)) - k_7_8687)).abs() > 1) && ((y_4_8697 as f64) < len_3935)) {
                        self.f_put_606((k_7_8687 + d_2_8702), (by_3934 + (y_4_8697 as f64)), (0.66 - ((0.5 * (y_4_8697 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8697 = y_4_8697 + 1;
                }
            }
            i_3_8704 = i_3_8704 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S11>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7331: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7331 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7331; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7331) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7331 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7331 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7331 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7331 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S11>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8714: f64 = f64::NAN;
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
                    q_2_8714 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8714)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8714)), (hb_3965 + ((246.0 - hb_3965) * q_2_8714)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S11>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_8716: f64 = f64::NAN;
        let mut R_2_8717: f64 = f64::NAN;
        let mut x_3_8720: f64 = f64::NAN;
        let mut x_4_8721: f64 = f64::NAN;
        let mut v_3_8723: f64 = f64::NAN;
        let mut v_4_8724: f64 = f64::NAN;
        let mut v_5_8725: f64 = f64::NAN;
        let mut v_6_8726: f64 = f64::NAN;
        let mut v_7_8727: f64 = f64::NAN;
        let mut v_8_8728: f64 = f64::NAN;
        let mut y_3_8730: f64 = f64::NAN;
        let mut y_4_8731: f64 = f64::NAN;
        let mut E_2_8733: R<S29> = <R<S29>>::u();
        let mut q_2_8734: f64 = f64::NAN;
        let mut p_3_8736: f64 = f64::NAN;
        let mut j_3_8739: f64 = f64::NAN;
        let mut i_3_8743: f64 = f64::NAN;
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
            R_2_8717 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8723 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8717);;
                if (v_3_8723 > 0.0) {
                    v_3_8723 = (v_3_8723 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8723) * v_3_8723)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8730 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8730 < h_3985) && ((y_3_8730 + Y_3987) < f_3974.y1_.get())) && ((y_3_8730 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8730 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8720 = xa_4000;;
            'l4: while (x_3_8720 < xb_4001) {
                'c4: {
                    e_2_8716 = 0.0;;
                    if ((x_3_8720 < 0.0) || (x_3_8720 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8720 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8720 < 0.0) { (((y_3_8730 * L_4006) - 1.0) - x_3_8720) } else { (((y_3_8730 * M_4007) + x_3_8720) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8716 = E_4005.m_.r().getf((if (x_3_8720 < 0.0) { (-1.0 - x_3_8720) } else { (x_3_8720 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8730 * w_3984) + x_3_8720);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8720 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8720));;
                            } else {
                                if (x_3_8720 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8720 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8730 + Y_3987) * bw_3976) + x_3_8720) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8724 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8716 != 0.0) {
                        v_4_8724 = (v_4_8724 + ((E_4005.v_.r().getf(q_3997) - v_4_8724) * e_2_8716));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8720 + 50.0)) * m_3982.gy_.r().getf(y_3_8730));;
                        v_4_8724 = (v_4_8724 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8724))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8725 = ((((i64f(m::floor(((v_4_8724 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8725 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8725 = 7.99;;
                        }
                        k_3996 = (v_5_8725 - ((i32f(v_5_8725) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8725) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8724) | i32i(0));;
                        v_4_8724 = (v_4_8724 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8724 } else { (if (v_4_8724 > 0.68) { ((v_4_8724 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8726 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8726 = (v_6_8726 + ((hz_4010.get(0) - v_6_8726) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8726 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8727 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8727 = (v_7_8727 + ((hz_4010.get(1) - v_7_8727) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8727 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8728 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8728 = (v_8_8728 + ((hz_4010.get(2) - v_8_8728) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8728 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8720 = x_3_8720 + 1.0;
            }
            y_3_8730 = y_3_8730 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8731 = f_3974.y0_.get();;
            'l5: while (y_4_8731 < Y_3987) {
                x_4_8721 = f_3974.x0_.get();;
                'l6: while (x_4_8721 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8736 = (x_4_8721 - (X_3986 as f64));;
                        if ((p_3_8736 < (-L_4006)) || (p_3_8736 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8736 < 0.0) || (p_3_8736 >= w_3984)) {
                            E_2_8733 = m_3982.en_.r().get((if (p_3_8736 < 0.0) { 0 } else { 1 }));;
                            q_2_8734 = (if (p_3_8736 < 0.0) { (-1.0 - p_3_8736) } else { (p_3_8736 - w_3984) });;
                            if ((E_2_8733.k_.r().getf(q_2_8734) * m_3982.a_.r().get(E_2_8733.p_.r().getif(q_2_8734))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8736) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8739 = (((y_4_8731 * bw_3976) + x_4_8721) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8739 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8743 = (((Y_3987 * bw_3976) + x_4_8721) * 3.0);;
                        buf_3975.setif(j_3_8739, buf_3975.getif(i_3_8743));;
                        buf_3975.setif((j_3_8739 + 1.0), buf_3975.getif((i_3_8743 + 1.0)));;
                        buf_3975.setif((j_3_8739 + 2.0), buf_3975.getif((i_3_8743 + 2.0)));;
                    }
                    x_4_8721 = x_4_8721 + 1.0;
                }
                y_4_8731 = y_4_8731 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_rainbow_977(&self) {
        let mut a_6829: f64 = f64::NAN;
        let mut cols_6830: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6831: i64 = 0;
        let mut i_6832: i64 = 0;
        let mut r_6833: i64 = 0;
        let mut d_6834: i64 = 0;
        let mut y_6835: i64 = 0;
        a_6829 = (self.g_S_6397.r().d[11].get() * self.g_D_6394.get());
        cols_6830 = Arr::<[f64; 3]>::of(vec![[255.0, 120.0, 120.0], [255.0, 184.0, 96.0], [255.0, 240.0, 136.0], [120.0, 220.0, 152.0], [112.0, 184.0, 255.0], [184.0, 148.0, 244.0]]);
        if (a_6829 < 0.02) {
            return;
        }
        x_6831 = 0;;
        'l1: while (x_6831 < 66) {
            i_6832 = 0;;
            'l2: while (i_6832 < 6) {
                'c2: {
                    r_6833 = (60 - i_6832);;
                    d_6834 = ((r_6833 * r_6833) - ((x_6831 - 4) * (x_6831 - 4)));;
                    if (d_6834 < 0) {
                        break 'c2;
                    }
                    y_6835 = i64f(m::round((68.0 - m::sqrt((d_6834 as f64)))));;
                    if (y_6835 < 31) {
                        self.f_px_942_0(x_6831, y_6835, cols_6830.get(i_6832), (a_6829 * 0.42));
                    }
                }
                i_6832 = i_6832 + 1;
            }
            x_6831 = x_6831 + 1;
        }
    }

    fn f_A_958(&self, col_6661: &Arr<f64>, z_6662: f64) -> Arr<f64> {
        let mut k_6663: f64 = f64::NAN;
        let mut m_6664: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6665: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9944: Arr<f64> = <Arr<f64>>::u();
        k_6663 = { let t0 = z_6662; if tr(t0) { t0 } else { 0.0 } };
        m_6664 = { let t1 = self.g_LC_6411.r().get(k_6663); if t1.some() { t1 } else { { let t2 = self.g_LC_6411.get(); let t3 = k_6663; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6665 = m_6664.get(ckey(&col_6661.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6665.clone().some() {
            return e_6665.clone();
        }
        e_2_9944 = self.f_C_1(&col_6661);;
        return { let t5 = col_6661.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_9944.get(0) * self.g_AMB_6403.r().get(0)) / 255.0), ((e_2_9944.get(1) * self.g_AMB_6403.r().get(1)) / 255.0), ((e_2_9944.get(2) * self.g_AMB_6403.r().get(2)) / 255.0)]), &self.g_HZC_6407.get(), self.f_clamp_936_2(((self.g_HZ_6406.get() * (0.3 + (0.7 * k_6663))) + (k_6663 * 0.3)), 0.0, 0.95)); m_6664.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_n1_949_1(&self, x_6611: f64, s_6612: i64) -> f64 {
        let mut i_6613: i64 = 0;
        let mut f_6614: f64 = f64::NAN;
        let mut f_2_9931: f64 = f64::NAN;
        i_6613 = i64f(m::floor(x_6611));
        f_6614 = (x_6611 - (i_6613 as f64));
        f_2_9931 = ((f_6614 * f_6614) * (3.0 - (2.0 * f_6614)));;
        return self.f_lerp_937_0(self.f_hsh_938_1((i_6613 + (s_6612 * 131))), self.f_hsh_938_1(((i_6613 + 1) + (s_6612 * 131))), f_2_9931);
    }

    fn f_pk_979(&self, X_6854: i64) -> i64 {
        let mut a_6855: i64 = 0;
        let mut i_6856: i64 = 0;
        let mut h_6857: f64 = f64::NAN;
        let mut c_6858: f64 = f64::NAN;
        let mut w_6859: f64 = f64::NAN;
        let mut q_6860: f64 = f64::NAN;
        a_6855 = i64f(m::floor(((X_6854 as f64) / 17.0)));
        h_6857 = 0.0;
        i_6856 = (a_6855 - 1);;
        'l1: while (i_6856 < (a_6855 + 2)) {
            c_6858 = ((((i_6856 as f64) + 0.5) + (0.5 * (self.f_hsh_938_0(((i_6856 as f64) * 3.3)) - 0.5))) * 17.0);;
            w_6859 = (9.0 + (8.0 * self.f_hsh_938_0(((i_6856 as f64) * 5.7))));;
            q_6860 = ((4.0 + (8.0 * self.f_hsh_938_0((((i_6856 as f64) * 7.9) + 2.0)))) * (1.0 - (m::abs(((X_6854 as f64) - c_6858)) / w_6859)));;
            if (q_6860 > h_6857) {
                h_6857 = q_6860;;
            }
            i_6856 = i_6856 + 1;
        }
        return i64f(m::round(m::max(0.0, ((h_6857 + (1.6 * (self.f_n1_949_1(((X_6854 as f64) / 3.0), 81) - 0.5))) - 1.0))));
    }

    fn f_coast_978(&self) {
        let mut x_6836: i64 = 0;
        let mut X_6837: i64 = 0;
        let mut h_6838: i64 = 0;
        let mut g_6839: f64 = f64::NAN;
        let mut q_6840: i64 = 0;
        let mut s_6841: i64 = 0;
        let mut y_6842: i64 = 0;
        let mut r_6844: f64 = f64::NAN;
        let mut off_6845: f64 = f64::NAN;
        let mut dk_6846: Arr<f64> = <Arr<f64>>::u();
        let mut md_6847: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6848: Arr<f64> = <Arr<f64>>::u();
        let mut ic_6849: Arr<f64> = <Arr<f64>>::u();
        let mut bl_6850: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6851: f64 = f64::NAN;
        let mut hp_6852: i64 = 0;
        let mut hn_6853: i64 = 0;
        let mut g_2_10053: i64 = 0;
        r_6844 = 0.07;
        off_6845 = (self.g_CAM_6425.get() * r_6844);
        dk_6846 = self.f_A_958(&Arr::of(vec![76.0, 100.0, 140.0]), 0.45);
        md_6847 = self.f_A_958(&Arr::of(vec![112.0, 144.0, 184.0]), 0.45);
        sn_6848 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![244.0, 248.0, 255.0]), 0.6), &self.g_WCL_6415.get(), (0.4 * self.g_WCL_6415.r().get(3)));
        ic_6849 = self.f_A_958(&Arr::of(vec![212.0, 236.0, 248.0]), 0.75);
        bl_6850 = self.f_A_958(&Arr::of(vec![140.0, 204.0, 228.0]), 0.75);
        lo_6851 = ((self.g_w1_6400.r().d[1].get() * 0.8) + (self.g_w1_6400.r().d[11].get() * 0.5));
        if (lo_6851 > 0.02) {
            dk_6846 = self.f_mix_939(&dk_6846, &self.g_SK_6402.r().get(2), lo_6851);;
            md_6847 = self.f_mix_939(&md_6847, &self.g_SK_6402.r().get(2), lo_6851);;
            sn_6848 = self.f_mix_939(&sn_6848, &self.g_SK_6402.r().get(2), (lo_6851 * 0.8));;
            ic_6849 = self.f_mix_939(&ic_6849, &self.g_SK_6402.r().get(2), (lo_6851 * 0.7));;
            bl_6850 = self.f_mix_939(&bl_6850, &self.g_SK_6402.r().get(2), (lo_6851 * 0.8));;
        }
        x_6836 = (-1);;
        'l1: while (x_6836 <= 128) {
            'c1: {
                X_6837 = (i64f(m::floor(off_6845)) + x_6836);;
                h_6838 = self.f_pk_979(X_6837);;
                if (x_6836 < 0) {
                    hp_6852 = h_6838;;
                    break 'c1;
                }
                hn_6853 = self.f_pk_979((X_6837 + 1));;
                g_6839 = (6.0 * self.f_sm_948(((self.f_n1_949_1(((X_6837 as f64) / 70.0), 71) - 0.42) * 6.0)));;
                y_6842 = ((31 + 1) - h_6838);;
                if (h_6838 > 0) {
                    s_6841 = (if (hn_6853 > h_6838) { 0 } else { 1 });;
                    self.f_vl_944_0(x_6836, y_6842, h_6838, &(if (s_6841 != 0) { dk_6846.clone() } else { md_6847.clone() }), f64::NAN);
                    q_6840 = i64f(m::round((((h_6838 - 4) as f64) * (0.45 + (0.35 * self.f_n1_949_1(((X_6837 as f64) / 2.2), 73))))));;
                    if (q_6840 > 0) {
                        self.f_vl_944_0(x_6836, y_6842, q_6840, &(if (s_6841 != 0) { self.f_mix_939(&sn_6848, &md_6847, 0.35) } else { sn_6848.clone() }), f64::NAN);
                    }
                }
                if (g_6839 > 1.0) {
                    g_2_10053 = i64f(m::round((g_6839 - (1.4 * self.f_n1_949_1(((X_6837 as f64) / 9.0), 75)))));;
                    self.f_vl_944_0(x_6836, ((31 + 1) - g_2_10053), g_2_10053, &ic_6849, f64::NAN);
                    self.f_vl_944_0(x_6836, ((31 + 1) - g_2_10053), 1, &sn_6848, f64::NAN);
                    if (self.f_hsh_938_0(((X_6837 as f64) * 1.7)) > 0.72) {
                        self.f_vl_944_0(x_6836, ((31 + 2) - g_2_10053), (g_2_10053 - 1), &bl_6850, f64::NAN);
                    }
                }
            }
            x_6836 = x_6836 + 1;
        }
    }

    fn f_clamp_936_4(&self, v_6538: f64, a_6539: i64, b_6540: f64) -> f64 {
        return (if (v_6538 < (a_6539 as f64)) { (a_6539 as f64) } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_icePal_987(&self, z_6914: f64) -> Arr<Arr<f64>> {
        let mut pk_6915: f64 = f64::NAN;
        let mut g_6916: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6917: Arr<f64> = <Arr<f64>>::u();
        let mut i0_6918: Arr<f64> = <Arr<f64>>::u();
        let mut i1_6919: Arr<f64> = <Arr<f64>>::u();
        let mut i2_6920: Arr<f64> = <Arr<f64>>::u();
        let mut i3_6921: Arr<f64> = <Arr<f64>>::u();
        let mut c_6922: f64 = f64::NAN;
        pk_6915 = self.f_clamp_936_4(((self.g_wet_6419.get() * 0.15) + (self.g_slu_6420.get() * 0.45)), 0, 0.6);
        g_6916 = self.f_A_958(&Arr::of(vec![140.0, 180.0, 196.0]), z_6914);
        sn_6917 = self.f_A_958(&Arr::of(vec![250.0, 253.0, 255.0]), z_6914);
        i0_6918 = self.f_A_958(&Arr::of(vec![234.0, 244.0, 251.0]), z_6914);
        i1_6919 = self.f_A_958(&Arr::of(vec![214.0, 232.0, 245.0]), z_6914);
        i2_6920 = self.f_A_958(&Arr::of(vec![192.0, 219.0, 238.0]), z_6914);
        i3_6921 = self.f_A_958(&Arr::of(vec![172.0, 208.0, 232.0]), z_6914);
        c_6922 = (self.f_clamp_936_1(((self.g_cap_6422.get() - 0.5) * 2.0), 0, 1) * 0.65);
        if (pk_6915 > 0.0) {
            i0_6918 = self.f_mix_939(&i0_6918, &g_6916, (pk_6915 * 0.5));;
            i1_6919 = self.f_mix_939(&i1_6919, &g_6916, (pk_6915 * 0.6));;
            i2_6920 = self.f_mix_939(&i2_6920, &g_6916, (pk_6915 * 0.7));;
            i3_6921 = self.f_mix_939(&i3_6921, &g_6916, (pk_6915 * 0.8));;
            sn_6917 = self.f_mix_939(&sn_6917, &g_6916, (pk_6915 * 0.3));;
        }
        if (c_6922 > 0.0) {
            i1_6919 = self.f_mix_939(&i1_6919, &i0_6918, c_6922);;
            i2_6920 = self.f_mix_939(&i2_6920, &i1_6919, c_6922);;
            i3_6921 = self.f_mix_939(&i3_6921, &i2_6920, c_6922);;
        }
        return Arr::<Arr<f64>>::of(vec![i0_6918.clone(), i1_6919.clone(), i2_6920.clone(), i3_6921.clone(), sn_6917.clone(), self.f_A_958(&Arr::of(vec![92.0, 212.0, 232.0]), z_6914), self.f_A_958(&Arr::of(vec![44.0, 164.0, 204.0]), z_6914)]);
    }

    fn f_ice_989(&self) {
        let l_g_FA_6482 = self.g_FA_6482.sl();
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let l_g_NY_6483 = self.g_NY_6483.sl();
        let l_g_RL_6437 = self.g_RL_6437.sl();
        let l_g_WW_6428 = self.g_WW_6428.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6925: i64 = 0;
        let mut x_6926: i64 = 0;
        let mut r_6927: f64 = f64::NAN;
        let mut n_6928: i64 = 0;
        let mut m_6929: f64 = f64::NAN;
        let mut p_6930: i64 = 0;
        let mut v_6931: i64 = 0;
        let mut q_6932: f64 = f64::NAN;
        let mut z_6933: f64 = f64::NAN;
        let mut zz_6934: f64 = f64::NAN;
        let mut pal_6935: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut E_6936: Ta<u8> = <Ta<u8>>::u();
        let mut T_6937: Ta<u8> = <Ta<u8>>::u();
        let mut P_6938: Ta<u8> = <Ta<u8>>::u();
        let mut V_6939: Ta<u8> = <Ta<u8>>::u();
        let mut off_6940: f64 = f64::NAN;
        let mut c_6941: Arr<f64> = <Arr<f64>>::u();
        let mut k_6942: f64 = f64::NAN;
        let mut kk_6943: f64 = f64::NAN;
        let mut w0_6944: Arr<f64> = <Arr<f64>>::u();
        let mut wa_6945: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6946: Arr<f64> = <Arr<f64>>::u();
        let mut pu_6947: Arr<f64> = <Arr<f64>>::u();
        let mut pe_6948: Arr<f64> = <Arr<f64>>::u();
        let mut su_6949: Arr<f64> = <Arr<f64>>::u();
        let mut lim_6950: f64 = f64::NAN;
        let mut fh_6951: i64 = 0;
        let mut R0_6952: f64 = f64::NAN;
        let mut G0_6953: f64 = f64::NAN;
        let mut B0_6954: f64 = f64::NAN;
        let mut wr_6955: f64 = f64::NAN;
        let mut wg_6956: f64 = f64::NAN;
        let mut wb_6957: f64 = f64::NAN;
        let mut ch_6958: bool = false;
        let mut xb_6959: f64 = f64::NAN;
        let mut xs_6960: f64 = f64::NAN;
        let mut vo_6961: i64 = 0;
        let mut f_6962: i64 = 0;
        let mut wn_6963: f64 = f64::NAN;
        let mut wc_6964: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10082: i64 = 0;
        let mut q_3_10084: i64 = 0;
        zz_6934 = -1.0;
        lim_6950 = (((self.g_wet_6419.get() * 112.0) + (self.g_fld_6421.get() * 62.0)) + (self.g_slu_6420.get() * 14.0));
        wr_6955 = self.g_WCL_6415.r().get(0);
        wg_6956 = self.g_WCL_6415.r().get(1);
        wb_6957 = self.g_WCL_6415.r().get(2);
        wn_6963 = (self.g_w1_6400.r().d[3].get() * 0.8);
        wc_6964 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN), &self.g_SK_6402.r().get(2), 0.2);
        x_6926 = 0;;
        'l1: while (x_6926 < 128) {
            l_g_FA_6482.seti(x_6926, 0);;
            q_6932 = (self.g_CAM_6425.get() + (((x_6926 - 60) as f64) / l_g_RR_6436.get(56)));;
            { let t0 = x_6926; let t1 = ((56.6 + (2.6 * self.f_n1_949_1((q_6932 / 9.0), 31))) + (1.2 * self.f_n1_949_1((q_6932 / 3.1), 32))); l_g_NY_6483.set(t0, t1); };
            x_6926 = x_6926 + 1;
        }
        y_6925 = 32;;
        'l2: while (y_6925 < 64) {
            r_6927 = l_g_RR_6436.get(y_6925);;
            n_6928 = l_g_RL_6437.geti(y_6925);;
            z_6933 = (if (y_6925 < 34) { 0.9 } else { (if (y_6925 < 37) { 0.7 } else { (if (y_6925 < 41) { 0.42 } else { (if (y_6925 < 46) { 0.2 } else { 0.0 }) }) }) });;
            if (z_6933 != zz_6934) {
                pal_6935 = self.f_icePal_987(z_6933);;
                zz_6934 = z_6933;;
                w0_6944 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![28.0, 108.0, 152.0]), z_6933), &self.g_SK_6402.r().get(1), (0.14 + (z_6933 * 0.3)));;
                wa_6945 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![18.0, 84.0, 120.0]), z_6933), &self.g_SK_6402.r().get(0), (0.12 + (z_6933 * 0.2)));;
                w2_6946 = self.f_mix_939(&w0_6944, &self.g_SK_6402.r().get(2), 0.24);;
                pu_6947 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.4), &self.f_A_958(&Arr::of(vec![52.0, 196.0, 228.0]), z_6933), (0.86 - (0.3 * self.g_fld_6421.get())));;
                pe_6948 = (if (self.g_slu_6420.get() > 0.3) { self.f_A_958(&Arr::of(vec![220.0, 232.0, 236.0]), z_6933) } else { self.f_A_958(&Arr::of(vec![168.0, 232.0, 244.0]), z_6933) });;
                su_6949 = self.f_A_958(&Arr::of(vec![180.0, 196.0, 204.0]), z_6933);;
                if (z_6933 == 0.0) {
                    self.g_ICE_6480.set(pal_6935.clone());;
                }
                self.g_WTR_6481.set(Arr::<Arr<f64>>::of(vec![w0_6944.clone(), wa_6945.clone(), w2_6946.clone()]));;
            }
            E_6936 = self.g_ED_6438.r().get(y_6925);;
            T_6937 = self.g_TN_6439.get(y_6925);;
            P_6938 = self.g_PL_6440.get(y_6925);;
            V_6939 = self.g_WV_6441.get(y_6925);;
            off_6940 = self.f_wrap_951_0((i64f(m::floor((self.g_CAM_6425.get() * r_6927))) - 60), n_6928);;
            vo_6961 = i64f(m::floor((self.g_t_6398.get() * (1.2 + (((y_6925 % 3) as f64) * 0.7)))));;
            fh_6951 = (if (y_6925 < 45) { 0 } else { (if (y_6925 < 50) { 1 } else { 2 }) });;
            ch_6958 = ((y_6925 > 47) && (y_6925 < 60));;
            xb_6959 = (60.0 + (((((self.g_S_6397.r().d[1].get() + 77.0) - 3.0) - ((if (y_6925 < 52) { 6 } else { 0 }) as f64)) - self.g_CAM_6425.get()) * r_6927));;
            xs_6960 = (self.g_TH_6424.get() + (if (y_6925 < 37) { ((self.g_OPEN_6537.get() * ((38 - y_6925) as f64)) * 60.0) } else { (if (y_6925 < 46) { (0.6 / r_6927) } else { 0.0 }) }));;
            kk_6943 = ((if (y_6925 < 40) { (0.4 + (((y_6925 - 32) as f64) * 0.05)) } else { (if (y_6925 < 54) { 0.9 } else { (0.9 - (((y_6925 - 54) as f64) * 0.05)) }) }) * self.g_WCL_6415.r().get(3));;
            x_2_10082 = 0;; m_6929 = off_6940;;
            'l3: while (x_2_10082 < 128) {
                v_6931 = E_6936.getif(m_6929);;
                p_6930 = (((y_6925 * 128) + x_2_10082) * 3);;
                k_6942 = (l_g_WW_6428.get(x_2_10082) * kk_6943);;
                f_6962 = l_g_FA_6482.geti(x_2_10082);;
                if (((v_6931 as f64) < xs_6960) || ((ch_6958 && ((x_2_10082 as f64) < xb_6959)) && ((y_6925 < 55) || ((y_6925 as f64) < l_g_NY_6483.get(x_2_10082))))) {
                    if ((f_6962 > 0) && (f_6962 < 9)) {
                        c_6941 = (if (f_6962 > 1) { pal_6935.get(5) } else { (if (fh_6951 > 1) { pal_6935.get(6) } else { pal_6935.get(5) }) });;
                        l_g_FA_6482.seti(x_2_10082, (f_6962 - 1));;
                        k_6942 = (k_6942 * 0.6);;
                    } else {
                        q_3_10084 = V_6939.getif(((m_6929 + (vo_6961 as f64)) % (n_6928 as f64)));;
                        c_6941 = (if (q_3_10084 == 2) { w2_6946.clone() } else { (if (q_3_10084 != 0) { wa_6945.clone() } else { w0_6944.clone() }) });;
                        k_6942 = (k_6942 * 1.5);;
                        if ((((wn_6963 > 0.1) && (q_3_10084 == 2)) && (V_6939.getif((((m_6929 + (vo_6961 as f64)) + 3.0) % (n_6928 as f64))) != 2)) && (y_6925 > 40)) {
                            c_6941 = wc_6964.clone();;
                        }
                    }
                } else {
                    c_6941 = (if ((v_6931 as f64) < (xs_6960 + 5.0)) { pal_6935.get(4) } else { pal_6935.get(T_6937.getif(m_6929)) });;
                    l_g_FA_6482.seti(x_2_10082, fh_6951);;
                    if (((lim_6950 > 2.0) && ((P_6938.getif(m_6929) as f64) < lim_6950)) && ((v_6931 as f64) > (xs_6960 + 8.0))) {
                        c_6941 = (if ((P_6938.getif(m_6929) as f64) > (lim_6950 - 6.0)) { pe_6948.clone() } else { (if ((self.g_slu_6420.get() > 0.4) && ((P_6938.getif(m_6929) as f64) > (lim_6950 * 0.4))) { su_6949.clone() } else { pu_6947.clone() }) });;
                        k_6942 = (k_6942 * 1.3);;
                    }
                }
                R0_6952 = c_6941.get(0);;
                G0_6953 = c_6941.get(1);;
                B0_6954 = c_6941.get(2);;
                if (k_6942 > 0.01) {
                    if (k_6942 > 0.9) {
                        k_6942 = 0.9;;
                    }
                    R0_6952 = (R0_6952 + ((wr_6955 - R0_6952) * k_6942));;
                    G0_6953 = (G0_6953 + ((wg_6956 - G0_6953) * k_6942));;
                    B0_6954 = (B0_6954 + ((wb_6957 - B0_6954) * k_6942));;
                }
                l_g_fb_5.set(p_6930, R0_6952);;
                l_g_fb_5.set((p_6930 + 1), G0_6953);;
                l_g_fb_5.set((p_6930 + 2), B0_6954);;
                x_2_10082 = x_2_10082 + 1; m_6929 = (if (m_6929 == ((n_6928 - 1) as f64)) { 0.0 } else { (m_6929 + 1.0) });;
            }
            y_6925 = y_6925 + 1;
        }
    }

    fn f_px_942_2(&self, x_6566: i64, y_6567: i64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = x_6566;;
        y_2_9915 = y_6567;;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568.get(0));;
            l_g_fb_5.set((p_6570 + 1), c_6568.get(1));;
            l_g_fb_5.set((p_6570 + 2), c_6568.get(2));;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568.get(0) - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568.get(1) - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568.get(2) - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rift_992(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut i_6980: i64 = 0;
        let mut a_6981: i64 = 0;
        let mut X_6982: f64 = f64::NAN;
        let mut y_6983: i64 = 0;
        let mut x_6984: f64 = f64::NAN;
        let mut e_6985: f64 = f64::NAN;
        let mut w_6986: f64 = f64::NAN;
        let mut k_6987: f64 = f64::NAN;
        let mut q_6988: f64 = f64::NAN;
        let mut p_6989: i64 = 0;
        let mut l_6991: f64 = f64::NAN;
        let mut lx_6992: i64 = 0;
        let mut x_2_10115: i64 = 0;
        let mut q_2_10122: i64 = 0;
        a_6981 = i64f(m::floor(((self.g_S_6397.r().d[1].get() - 40.0) / 370.0)));
        p_6989 = 0;
        i_6980 = a_6981;;
        'l1: while (i_6980 < (a_6981 + 3)) {
            'c1: {
                X_6982 = (((i_6980 * 370) as f64) + (90.0 * self.f_hsh_938_0(((i_6980 as f64) * 3.9))));;
                x_6984 = (60.0 + ((X_6982 - self.g_CAM_6425.get()) * l_g_RR_6436.get(50)));;
                e_6985 = self.g_S_6397.r().rf_.r().get((i_6980 as f64));;
                if e_6985.is_nan() {
                    if ((x_6984 > 121.0) || (self.g_S_6397.r().d[9].get() < 1.5)) {
                        break 'c1;
                    }
                    if (x_6984 < 60.0) {
                        self.g_S_6397.r().rf_.r().set((i_6980 as f64), 9.0);;
                        break 'c1;
                    }
                    e_6985 = { let t0 = (self.g_S_6397.r().rf_.get()); let t1 = i_6980; let t2 = 1e-9; t0.set((t1 as f64), t2); t2 };;
                    let _ = { self.g_S_6397.r().rf_.r().set(((i_6980 - 4) as f64), f64::NAN); true };
                }
                self.g_S_6397.r().rf_.r().set((i_6980 as f64), (e_6985 + self.g_dt_6399.get()));;
                if (x_6984 < -90.0) {
                    break 'c1;
                }
                l_6991 = (33.0 + (31.0 * self.f_sm_948((e_6985 / 1.1))));;
                w_6986 = ((11.0 * self.f_sm_948(((e_6985 - 0.9) / 2.6))) + 0.9);;
                lx_6992 = 0;;
                y_6983 = 33;;
                'l2: while ((y_6983 as f64) < l_6991) {
                    q_6988 = (((y_6983 - 33) as f64) * 1.05);;
                    k_6987 = (((X_6982 + ((self.f_n1_949_1(((y_6983 as f64) / 3.4), ((i_6980 * 7) + 3)) - 0.5) * 30.0)) - (q_6988 * 0.9)) + ((self.f_n1_949_1(((y_6983 as f64) / 1.5), (i_6980 * 7)) - 0.5) * 9.0));;
                    x_2_10115 = i64f(m::round((60.0 + ((k_6987 - self.g_CAM_6425.get()) * l_g_RR_6436.get(y_6983)))));;
                    q_2_10122 = 1.max(i64f(m::round(((w_6986 * l_g_RR_6436.get(y_6983)) * (0.7 + (0.6 * self.f_n1_949_1(((y_6983 as f64) / 2.0), i_6980)))))));;
                    self.f_hl_943_0(x_2_10115, y_6983, q_2_10122, &self.g_WTR_6481.r().get(1), f64::NAN);
                    if ((lx_6992 != 0) && ((x_2_10115 - lx_6992).abs() > q_2_10122)) {
                        if (x_2_10115 > lx_6992) {
                            self.f_hl_943_0(lx_6992, y_6983, (x_2_10115 - lx_6992), &self.g_WTR_6481.r().get(1), f64::NAN);
                        } else {
                            self.f_hl_943_0(x_2_10115, y_6983, (lx_6992 - x_2_10115), &self.g_WTR_6481.r().get(1), f64::NAN);
                        }
                    }
                    if (q_2_10122 > 2) {
                        self.f_px_942_2(((x_2_10115 + q_2_10122) - 1), y_6983, &self.g_WTR_6481.r().get(0), f64::NAN);
                    }
                    if (y_6983 > 40) {
                        self.f_px_942_2((x_2_10115 - 1), y_6983, &self.g_ICE_6480.r().get(4), f64::NAN);
                        if ((y_6983 > 44) && (q_2_10122 > 1)) {
                            self.f_px_942_2((x_2_10115 + q_2_10122), y_6983, &self.g_ICE_6480.r().get(5), f64::NAN);
                        }
                    }
                    lx_6992 = x_2_10115;;
                    y_6983 = y_6983 + 1;
                }
            }
            i_6980 = i_6980 + 1;
        }
    }

    fn f_bergTones_980(&self, z_6861: f64) -> Arr<Arr<f64>> {
        return Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), z_6861), &self.g_WCL_6415.get(), (self.g_WCL_6415.r().get(3) * 0.6)), self.f_A_958(&Arr::of(vec![220.0, 235.0, 248.0]), z_6861), self.f_A_958(&Arr::of(vec![170.0, 203.0, 232.0]), z_6861), self.f_A_958(&Arr::of(vec![140.0, 180.0, 220.0]), z_6861), self.f_A_958(&Arr::of(vec![92.0, 204.0, 228.0]), z_6861), self.f_A_958(&Arr::of(vec![44.0, 140.0, 188.0]), z_6861)]);
    }

    fn f_kindOf_981_0(&self, i_6862: i64, first_6863: i64) -> f64 {
        let mut k_6864: f64 = f64::NAN;
        k_6864 = self.g_S_6397.r().bk_.r().get((i_6862 as f64));
        if k_6864.is_nan() {
            k_6864 = vgf(&(self.g_LIKE_6473.dg(self.g_S_6397.r().pg_.get())), self.f_wrap_951_0(i_6862, 3));;
            if (false && same(self.g_S_6397.r().d[19].get(), k_6864)) {
                k_6864 = (((k_6864 + 1.0) + (i64f(m::floor((self.f_hsh_938_1((i_6862 * 3)) * 3.0))) as f64)) % 6.0);;
            }
            self.g_S_6397.r().d[19].set(k_6864);;
            self.g_S_6397.r().bk_.r().set((i_6862 as f64), k_6864);;
            let _ = { self.g_S_6397.r().bk_.r().set(((i_6862 - 5) as f64), f64::NAN); true };
        }
        return k_6864;
    }

    fn f_kindOf_981_1(&self, i_6862: i64, first_6863: f64) -> f64 {
        let mut k_6864: f64 = f64::NAN;
        k_6864 = self.g_S_6397.r().bk_.r().get((i_6862 as f64));
        if k_6864.is_nan() {
            k_6864 = vgf(&(self.g_LIKE_6473.dg(self.g_S_6397.r().pg_.get())), self.f_wrap_951_0(i_6862, 3));;
            if (first_6863.is_nan() && same(self.g_S_6397.r().d[19].get(), k_6864)) {
                k_6864 = (((k_6864 + 1.0) + (i64f(m::floor((self.f_hsh_938_1((i_6862 * 3)) * 3.0))) as f64)) % 6.0);;
            }
            self.g_S_6397.r().d[19].set(k_6864);;
            self.g_S_6397.r().bk_.r().set((i_6862 as f64), k_6864);;
            let _ = { self.g_S_6397.r().bk_.r().set(((i_6862 - 5) as f64), f64::NAN); true };
        }
        return k_6864;
    }

    fn f_R_959(&self, col_6666: &Arr<f64>, L_6667: f64) -> Arr<f64> {
        let mut k_6668: i64 = 0;
        let mut m_6669: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6670: Arr<f64> = <Arr<f64>>::u();
        let mut l_6671: f64 = f64::NAN;
        let mut e_2_9945: Arr<f64> = <Arr<f64>>::u();
        k_6668 = (if tr(L_6667) { i64f(m::round((L_6667 * 8.0))) } else { 0 });
        m_6669 = { let t0 = self.g_RC_6412.r().get((k_6668 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6412.get(); let t2 = k_6668; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6670 = m_6669.get(ckey(&col_6666.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6670.clone().some() {
            return e_6670.clone();
        }
        e_2_9945 = self.f_C_1(&col_6666);;
        l_6671 = (((k_6668 as f64) / 8.0) * self.g_LMP_6405.get());
        return { let t4 = col_6666.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, ((e_2_9945.get(0) * ((self.g_DAMB_6404.r().get(0) / 255.0) + (0.5 * l_6671))) + 1e-7)), m::min(255.0, ((e_2_9945.get(1) * ((self.g_DAMB_6404.r().get(1) / 255.0) + (0.34 * l_6671))) + 1e-7)), m::min(255.0, ((e_2_9945.get(2) * ((self.g_DAMB_6404.r().get(2) / 255.0) + (0.12 * l_6671))) + 1e-7))]); m_6669.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_rect_941_2(&self, x_6550: f64, y_6551: i64, w_6552: i64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = y_6551;
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_1(&self, x_6571: f64, y_6572: i64, w_6573: i64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_2(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_hut_986(&self, x_6901: i64, y_6902: i64, i_6903: i64) {
        let mut sn_6904: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6905: Arr<f64> = <Arr<f64>>::u();
        let mut rk_6906: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6907: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6908: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6909: Arr<f64> = <Arr<f64>>::u();
        let mut n_6910: f64 = f64::NAN;
        let mut wi_6911: Arr<f64> = <Arr<f64>>::u();
        let mut j_6912: i64 = 0;
        let mut q_6913: i64 = 0;
        let mut j_2_10079: i64 = 0;
        let mut q_3_10081: f64 = f64::NAN;
        sn_6904 = self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        s2_6905 = self.f_A_958(&Arr::of(vec![196.0, 216.0, 236.0]), 0.45);
        rk_6906 = self.f_A_958(&Arr::of(vec![100.0, 120.0, 156.0]), 0.5);
        rd_6907 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![224.0, 68.0, 56.0]), 0.2), &self.g_HZC_6407.get(), (self.g_HZ_6406.get() * 0.8));
        r2_6908 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![168.0, 48.0, 64.0]), 0.2), &self.g_HZC_6407.get(), (self.g_HZ_6406.get() * 0.8));
        rf_6909 = (if (self.g_cap_6422.get() > 0.6) { sn_6904.clone() } else { self.f_A_958(&Arr::of(vec![228.0, 236.0, 248.0]), 0.4) });
        n_6910 = self.f_clamp_936_2(self.g_LMP_6405.get(), 0.0, 1.0);
        wi_6911 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![92.0, 128.0, 168.0]), 0.4), &Arr::of(vec![255.0, 224.0, 140.0]), n_6910);
        j_6912 = 0;;
        'l1: while (j_6912 < 40) {
            q_6913 = i64f(m::round(((5.0 * m::pow(m::sin(((((j_6912 as f64) + 0.5) / 40.0) * 3.141592653589793)), 0.6)) + (1.5 * self.f_n1_949_1(((j_6912 as f64) / 5.0), 9)))));;
            self.f_vl_944_0((x_6901 + j_6912), (y_6902 - q_6913), q_6913, &(if ((j_6912 < 9) || (j_6912 > 33)) { s2_6905.clone() } else { sn_6904.clone() }), f64::NAN);
            if ((q_6913 > 3) && (self.f_hsh_938_0(((j_6912 as f64) * 2.1)) > 0.6)) {
                self.f_vl_944_0((x_6901 + j_6912), (y_6902 - 2), 2, &rk_6906, f64::NAN);
            }
            j_6912 = j_6912 + 1;
        }
        self.f_hl_943_0((x_6901 + 2), (y_6902 - 1), 36, &rk_6906, f64::NAN);
        self.f_rect_941_0((x_6901 + 14), (y_6902 - 12), 13, 7, &rd_6907, f64::NAN);
        self.f_rect_941_0((x_6901 + 24), (y_6902 - 12), 3, 7, &r2_6908, f64::NAN);
        self.f_hl_943_0((x_6901 + 13), (y_6902 - 13), 15, &rf_6909, f64::NAN);
        self.f_hl_943_0((x_6901 + 14), (y_6902 - 14), 12, &rf_6909, f64::NAN);
        self.f_hl_943_0((x_6901 + 16), (y_6902 - 15), 8, &rf_6909, f64::NAN);
        self.f_rect_941_0((x_6901 + 16), (y_6902 - 10), 2, 2, &wi_6911, f64::NAN);
        self.f_rect_941_0((x_6901 + 20), (y_6902 - 10), 2, 2, &wi_6911, f64::NAN);
        if (n_6910 > 0.3) {
            self.f_glow_947_0((x_6901 + 19), (y_6902 - 9), 7, &Arr::of(vec![255.0, 176.0, 96.0]), (0.35 * n_6910));
        }
        self.f_vl_944_0((x_6901 + 32), (y_6902 - 22), 17, &self.f_A_958(&Arr::of(vec![124.0, 140.0, 172.0]), 0.3), f64::NAN);
        self.f_hl_943_0((x_6901 + 31), (y_6902 - 18), 3, &self.f_A_958(&Arr::of(vec![124.0, 140.0, 172.0]), 0.3), f64::NAN);
        self.f_hl_943_0((x_6901 + 31), (y_6902 - 14), 3, &self.f_A_958(&Arr::of(vec![124.0, 140.0, 172.0]), 0.3), f64::NAN);
        q_3_10081 = (0.35 + (0.65 * self.f_sm_948((0.5 + (0.8 * m::sin((self.g_t_6398.get() * 1.4)))))));;
        self.f_px_942_2((x_6901 + 32), (y_6902 - 23), &self.f_mix_939(&Arr::of(vec![168.0, 72.0, 80.0]), &Arr::of(vec![255.0, 124.0, 100.0]), q_3_10081), f64::NAN);
        if (n_6910 > 0.3) {
            self.f_glow_947_0((x_6901 + 32), (y_6902 - 23), 5, &Arr::of(vec![255.0, 96.0, 80.0]), ((0.5 * q_3_10081) * n_6910));
        }
        if ((n_6910 > 0.2) || (self.g_w1_6400.r().d[9].get() > 0.5)) {
            j_2_10079 = 0;;
            'l2: while (j_2_10079 < 7) {
                self.f_hl_943_1(((((x_6901 + 23) as f64) + (((j_2_10079 as f64) * 0.8) * (if (self.g_WD_6410.get() < (-0.5)) { (-1.6) } else { (-0.5) }))) + (m::sin(((self.g_t_6398.get() * 0.9) + ((j_2_10079 as f64) * 0.8))) * 0.6)), ((y_6902 - 16) - j_2_10079), (1 + (i32i(j_2_10079) >> (2 & 31))), &self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (0.6 - ((j_2_10079 as f64) * 0.07)));
                j_2_10079 = j_2_10079 + 1;
            }
        }
    }

    fn f_rect_941_3(&self, x_6550: i64, y_6551: i64, w_6552: f64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = x_6550;
        y0_6557 = y_6551;
        x1_6558 = ((x0_6556 + i64f(m::ceil(w_6552))) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_2(&self, x_6571: i64, y_6572: i64, w_6573: f64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_3(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_stamp_970_2(&self, o_6761: &R<S15>, x0_6762: i64, y0_6763: f64, T_6764: &Arr<Arr<f64>>, a_6765: i64, y9_6766: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6767: f64 = f64::NAN;
        let mut m_6768: Ta<u8> = <Ta<u8>>::u();
        let mut x_6769: i64 = 0;
        let mut y_6770: f64 = f64::NAN;
        let mut v_6771: i64 = 0;
        let mut c_6772: Arr<f64> = <Arr<f64>>::u();
        let mut p_6773: f64 = f64::NAN;
        let mut xa_6774: i64 = 0;
        let mut xb_6775: f64 = f64::NAN;
        let mut yb_6776: f64 = f64::NAN;
        w_6767 = o_6761.w_.get();
        m_6768 = o_6761.m_.get();
        xa_6774 = 0.max((-x0_6762));
        xb_6775 = m::min(w_6767, ((128 - x0_6762) as f64));
        yb_6776 = m::min(o_6761.h_.get(), ({ let t0 = y9_6766; if tr(t0) { t0 } else { 64.0 } } - y0_6763));
        if (((xa_6774 as f64) >= xb_6775) || ((a_6765 as f64) < 0.02)) {
            return;
        }
        y_6770 = m::max(0.0, (-y0_6763));;
        'l1: while (y_6770 < yb_6776) {
            x_6769 = xa_6774;;
            'l2: while ((x_6769 as f64) < xb_6775) {
                'c2: {
                    if !({ let a_ = m_6768.getif(((y_6770 * w_6767) + (x_6769 as f64))); v_6771 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6772 = T_6764.get((v_6771 - 1));;
                    p_6773 = (((((y0_6763 + y_6770) * 128.0) + (x0_6762 as f64)) + (x_6769 as f64)) * 3.0);;
                    if (a_6765 >= 1) {
                        l_g_fb_5.setf(p_6773, c_6772.get(0));;
                        l_g_fb_5.setf((p_6773 + 1.0), c_6772.get(1));;
                        l_g_fb_5.setf((p_6773 + 2.0), c_6772.get(2));;
                    } else {
                        { let t1 = p_6773; let t2 = l_g_fb_5.getif(t1); let t3 = ((t2 as f64) + ((c_6772.get(0) - (l_g_fb_5.getif(p_6773) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t1, t3);  };
                        { let t4 = (p_6773 + 1.0); let t5 = l_g_fb_5.getif(t4); let t6 = ((t5 as f64) + ((c_6772.get(1) - (l_g_fb_5.getif((p_6773 + 1.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t4, t6);  };
                        { let t7 = (p_6773 + 2.0); let t8 = l_g_fb_5.getif(t7); let t9 = ((t8 as f64) + ((c_6772.get(2) - (l_g_fb_5.getif((p_6773 + 2.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t7, t9);  };
                    }
                }
                x_6769 = x_6769 + 1;
            }
            y_6770 = y_6770 + 1.0;
        }
    }

    fn f_px_942_3(&self, x_6566: i64, y_6567: f64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = x_6566;;
        y_2_9915 = i64f(m::floor(y_6567));;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568.get(0));;
            l_g_fb_5.set((p_6570 + 1), c_6568.get(1));;
            l_g_fb_5.set((p_6570 + 2), c_6568.get(2));;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568.get(0) - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568.get(1) - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568.get(2) - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_stampC_984(&self, o_6886: &R<S15>, x0_6887: i64, y0_6888: f64, T_6889: &Arr<Arr<f64>>, xe_6890: f64) {
        let mut x_6891: i64 = 0;
        let mut y_6892: i64 = 0;
        let mut v_6893: i64 = 0;
        y_6892 = 0;;
        'l1: while ((y_6892 as f64) < o_6886.h_.get()) {
            x_6891 = 0.max((-x0_6887));;
            'l2: while (((x_6891 as f64) < o_6886.w_.get()) && (((x0_6887 + x_6891) as f64) < xe_6890)) {
                if ({ let a_ = o_6886.m_.r().getif((((y_6892 as f64) * o_6886.w_.get()) + (x_6891 as f64))); v_6893 = a_; a_ } != 0) {
                    self.f_px_942_3((x0_6887 + x_6891), (y0_6888 + (y_6892 as f64)), &T_6889.get((v_6893 - 1)), f64::NAN);
                }
                x_6891 = x_6891 + 1;
            }
            y_6892 = y_6892 + 1;
        }
    }

    fn f_rect_941_4(&self, x_6550: f64, y_6551: f64, w_6552: i64, h_6553: f64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = i64f(m::floor(y_6551));
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + i64f(m::ceil(h_6553)));
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_vl_944_1(&self, x_6576: f64, y_6577: f64, h_6578: f64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941_4(x_6576, y_6577, 1, h_6578, &c_6579, a_6580);
    }

    fn f_vl_944_2(&self, x_6576: f64, y_6577: i64, h_6578: i64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941_2(x_6576, y_6577, 1, h_6578, &c_6579, a_6580);
    }

    fn f_px_942_4(&self, x_6566: f64, y_6567: f64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = i64f(m::floor(x_6566));;
        y_2_9915 = i64f(m::floor(y_6567));;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568.get(0));;
            l_g_fb_5.set((p_6570 + 1), c_6568.get(1));;
            l_g_fb_5.set((p_6570 + 2), c_6568.get(2));;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568.get(0) - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568.get(1) - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568.get(2) - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_5(&self, x_6550: f64, y_6551: i64, w_6552: f64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = y_6551;
        x1_6558 = ((x0_6556 + i64f(m::ceil(w_6552))) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_3(&self, x_6571: f64, y_6572: i64, w_6573: f64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_5(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_calving_983(&self, o_6873: &R<S15>, x_6874: i64, i_6875: i64, T_6876: &Arr<Arr<f64>>) {
        let mut e_6877: f64 = f64::NAN;
        let mut w_6878: i64 = 0;
        let mut c0_6879: f64 = f64::NAN;
        let mut q_6880: f64 = f64::NAN;
        let mut f_6881: f64 = f64::NAN;
        let mut y_6882: i64 = 0;
        let mut j_6883: i64 = 0;
        let mut h_6884: f64 = f64::NAN;
        let mut c_6885: i64 = 0;
        let mut f_2_10066: f64 = f64::NAN;
        let mut j_3_10068: i64 = 0;
        let mut j_4_10069: f64 = f64::NAN;
        let mut h_3_10071: f64 = f64::NAN;
        let mut c_3_10074: Arr<f64> = <Arr<f64>>::u();
        e_6877 = self.g_S_6397.r().cv_.r().get((i_6875 as f64));
        w_6878 = 11;
        c0_6879 = (o_6873.w_.get() - (w_6878 as f64));
        if (((e_6877.is_nan() && (((((x_6874 as f64) + o_6873.w_.get()) < 127.0) && (((x_6874 as f64) + o_6873.w_.get()) > 119.0)) || ((((x_6874 as f64) + o_6873.w_.get()) < 52.0) && (x_6874 > (-4))))) && (self.g_S_6397.r().d[9].get() > 2.0)) && ((self.f_hsh_938_0(((i_6875 as f64) * 9.1)) > 0.25) || (self.g_w1_6400.r().d[5].get() > 0.5))) {
            e_6877 = { let t0 = (self.g_S_6397.r().cv_.get()); let t1 = i_6875; let t2 = 1e-9; t0.set((t1 as f64), t2); t2 };;
            let _ = { self.g_S_6397.r().cv_.r().set(((i_6875 - 4) as f64), f64::NAN); true };
        }
        if e_6877.is_nan() {
            self.f_stamp_970_2(&o_6873, x_6874, (37.0 - o_6873.h_.get()), &T_6876, 1, f64::NAN);
            return;
        }
        q_6880 = { let t3 = (self.g_S_6397.r().cv_.get()); let t4 = i_6875; let t5 = (e_6877 + self.g_dt_6399.get()); t3.set((t4 as f64), t5); t5 };;
        self.g_cx1_6361.set(m::min(128.0, ((x_6874 as f64) + c0_6879)));;
        self.f_stampC_984(&o_6873, x_6874, (37.0 - o_6873.h_.get()), &T_6876, self.g_cx1_6361.get());
        self.g_cx1_6361.set(128.0);;
        f_6881 = (if (q_6880 < 1.2) { 0.0 } else { (m::sq(m::min(2.2, (q_6880 - 1.2))) * 6.0) });;
        self.f_vl_944_1((((x_6874 as f64) + c0_6879) - 1.0), ((37.0 - o_6873.h_.get()) + 3.0), (o_6873.h_.get() - 3.0), &T_6876.get(4), f64::NAN);
        self.f_vl_944_1(((x_6874 as f64) + c0_6879), ((37.0 - o_6873.h_.get()) + 5.0), (o_6873.h_.get() - 5.0), &T_6876.get(5), f64::NAN);
        self.f_vl_944_2((((x_6874 as f64) + c0_6879) + 1.0), (37 - 5), 5, &T_6876.get(4), f64::NAN);
        if (f_6881 < o_6873.h_.get()) {
            j_6883 = 0;;
            'l1: while (j_6883 < w_6878) {
                h_6884 = ((o_6873.h_.get() - f_6881) + (if (q_6880 > 0.4) { (((m::min(2.0, q_6880) * ((w_6878 - j_6883) as f64)) / (w_6878 as f64)) * -1.0) } else { 0.0 }));;
                y_6882 = 0.max(i64f(m::round(f_6881)));;
                'l2: while ((y_6882 as f64) < o_6873.h_.get()) {
                    if ({ let a_ = o_6873.m_.r().getif((((((y_6882 - i64f(m::round(f_6881))) as f64) * o_6873.w_.get()) + c0_6879) + (j_6883 as f64))); c_6885 = a_; a_ } != 0) {
                        self.f_px_942_4(((((x_6874 as f64) + c0_6879) + (j_6883 as f64)) + (i64f(m::round(m::min(2.0, (q_6880 * 1.4)))) as f64)), ((37.0 - o_6873.h_.get()) + (y_6882 as f64)), &T_6876.get((c_6885 - 1)), f64::NAN);
                    }
                    y_6882 = y_6882 + 1;
                }
                j_6883 = j_6883 + 1;
            }
        }
        h_3_10071 = (q_6880 - 1.8);;
        if ((h_3_10071 > 0.0) && (h_3_10071 < 3.4)) {
            c_3_10074 = self.f_mix_939(&T_6876.get(0), &self.g_SK_6402.r().get(2), 0.2);;
            j_3_10068 = 0;;
            'l3: while (j_3_10068 < 15) {
                f_2_10066 = (((5.0 + (8.0 * self.f_hsh_938_0((((j_3_10068 as f64) * 3.1) + (i_6875 as f64))))) * m::max(0.0, ((h_3_10071 * 2.2) - ((h_3_10071 * h_3_10071) * 0.95)))) * (1.0 - (((j_3_10068 - 7).abs() as f64) / 11.0)));;
                if (f_2_10066 > 0.6) {
                    self.f_vl_944_1((((((x_6874 as f64) + c0_6879) - 2.0) + (j_3_10068 as f64)) + ((((j_3_10068 - 7) as f64) * h_3_10071) * 0.25)), (37.0 - f_2_10066), f_2_10066, &c_3_10074, (if ((i32i(j_3_10068) & i32i(1)) != 0) { 0.95 } else { 0.75 }));
                }
                j_3_10068 = j_3_10068 + 1;
            }
        }
        if ((h_3_10071 > 0.4) && (h_3_10071 < 7.0)) {
            j_4_10069 = (5.0 + (h_3_10071 * 5.0));;
            self.f_hl_943_3(((((x_6874 as f64) + c0_6879) + 5.0) - j_4_10069), (37 + 1), (j_4_10069 * 2.0), &T_6876.get(0), (0.7 * (1.0 - (h_3_10071 / 7.0))));
            self.f_hl_943_3(((((x_6874 as f64) + c0_6879) + 5.0) - (j_4_10069 * 0.6)), (37 + 3), (j_4_10069 * 1.2), &T_6876.get(0), (0.5 * (1.0 - (h_3_10071 / 7.0))));
        }
    }

    fn f_rect_941_6(&self, x_6550: f64, y_6551: f64, w_6552: i64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = i64f(m::floor(y_6551));
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_vl_944_3(&self, x_6576: f64, y_6577: f64, h_6578: i64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941_6(x_6576, y_6577, 1, h_6578, &c_6579, a_6580);
    }

    fn f_runoff_985(&self, x_6894: i64, y_6895: i64, o_6896: &R<S15>) {
        let mut i_6897: i64 = 0;
        let mut j_6898: i64 = 0;
        let mut q_6899: f64 = f64::NAN;
        let mut c_6900: Arr<f64> = <Arr<f64>>::u();
        c_6900 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        i_6897 = 0;;
        'l1: while (i_6897 < 3) {
            j_6898 = 0;;
            'l2: while (j_6898 < 3) {
                q_6899 = self.f_wrap_951_2((((self.g_t_6398.get() * 0.9) + ((i_6897 as f64) * 0.37)) + ((j_6898 as f64) / 3.0)), 1);;
                if (self.f_hsh_938_0((((i_6897 * 3) as f64) + o_6896.w_.get())) < self.g_fld_6421.get()) {
                    self.f_vl_944_3(((x_6894 as f64) + (o_6896.w_.get() * (0.25 + ((i_6897 as f64) * 0.22)))), (((y_6895 as f64) - (o_6896.h_.get() * 0.55)) + ((q_6899 * o_6896.h_.get()) * 0.5)), 2, &c_6900, 0.8);
                }
                j_6898 = j_6898 + 1;
            }
            i_6897 = i_6897 + 1;
        }
    }

    fn f_bergs_982(&self) {
        let mut a_6865: i64 = 0;
        let mut i_6866: i64 = 0;
        let mut k_6867: f64 = f64::NAN;
        let mut x_6868: i64 = 0;
        let mut o_6869: R<S15> = <R<S15>>::u();
        let mut T_6870: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_10062: i64 = 0;
        a_6865 = (i64f(m::floor((((self.g_CAM_6425.get() * 0.2727272727272727) - 60.0) / 86.0))) - 1);
        T_6870 = self.f_bergTones_980(self.f_clamp_936_2(0.55, 0.0, 1.0));
        if (((self.g_S_6397.r().bk_.r().get(((a_6865 + 2) as f64))).is_nan()) && ((self.g_S_6397.r().bk_.r().get(((a_6865 + 1) as f64))).is_nan())) {
            self.g_S_6397.r().d[19].set(-1.0);;
            i_6866 = a_6865;;
            'l1: while (i_6866 < (a_6865 + 4)) {
                let _ = self.f_kindOf_981_0(i_6866, 1);
                i_6866 = i_6866 + 1;
            }
        }
        i_3_10062 = a_6865;;
        'l2: while (i_3_10062 < (a_6865 + 4)) {
            'c2: {
                x_6868 = i64f(m::round((((((i_3_10062 as f64) + (0.24 * self.f_hsh_938_0(((i_3_10062 as f64) * 3.7)))) * 86.0) - (self.g_CAM_6425.get() * 0.2727272727272727)) + 60.0)));;
                if ((x_6868 > 128) || (x_6868 < (-50))) {
                    break 'c2;
                }
                k_6867 = self.f_kindOf_981_1(i_3_10062, f64::NAN);;
                if (k_6867 == 5.0) {
                    self.f_hut_986(x_6868, 37, i_3_10062);
                    break 'c2;
                }
                o_6869 = self.g_BERG_6442.r().getf(k_6867);;
                self.f_hl_943_2((x_6868 - 2), 37, (o_6869.w_.get() + 4.0), &self.f_mix_939(&T_6870.get(2), &self.g_WTR_6481.r().get(0), 0.5), 0.8);
                if ((k_6867 == 0.0) || (k_6867 == 2.0)) {
                    self.f_calving_983(&o_6869, x_6868, i_3_10062, &T_6870);
                } else {
                    self.f_stamp_970_2(&o_6869, x_6868, (37.0 - o_6869.h_.get()), &T_6870, 1, f64::NAN);
                }
                if (self.g_fld_6421.get() > 0.05) {
                    self.f_runoff_985(x_6868, 37, &o_6869);
                }
            }
            i_3_10062 = i_3_10062 + 1;
        }
    }

    fn f_seaSmoke_1022(&self, lay_7223: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7224: f64 = f64::NAN;
        let mut x_7225: i64 = 0;
        let mut h_7226: f64 = f64::NAN;
        let mut y_7227: f64 = f64::NAN;
        let mut b_7228: f64 = f64::NAN;
        let mut q_7229: f64 = f64::NAN;
        let mut c_7230: Arr<f64> = <Arr<f64>>::u();
        let mut p_7231: f64 = f64::NAN;
        let mut k_7232: f64 = f64::NAN;
        let mut m_7233: i64 = 0;
        let mut k_2_10255: f64 = f64::NAN;
        a_7224 = self.g_w1_6400.r().d[11].get();
        b_7228 = vg(&([37.0, 47.0, 63.0]), lay_7223);
        c_7230 = self.f_mix_939(&self.f_mix_939(&self.g_HZC_6407.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), &self.g_SK_6402.r().get(2), 0.2);
        if (a_7224 < 0.03) {
            return;
        }
        x_7225 = 0;;
        'l1: while (x_7225 < 128) {
            'c1: {
                q_7229 = ((x_7225 as f64) + ((self.g_t_6398.get() * vg(&([2.5, 6.0, 11.0]), lay_7223)) * (if (lay_7223 == 1) { 0.6 } else { 1.0 })));;
                h_7226 = ((vg(&([12.0, 20.0, 21.0]), lay_7223) * (0.2 + self.f_n1_949_1(((q_7229 / vg(&([17.0, 21.0, 27.0]), lay_7223)) + 60.0), (3 + lay_7223)))) * (0.55 + (0.75 * self.f_n1_949_1((((q_7229 / 5.5) + (self.g_t_6398.get() * 0.35)) + 60.0), (13 + lay_7223)))));;
                if (lay_7223 == 2) {
                    h_7226 = (h_7226 * (0.6 + (0.4 * self.f_sm_948(((x_7225 as f64) / 60.0)))));;
                }
                if (((lay_7223 == 1) && ((x_7225 as f64) > self.g_SX_6426.get())) && ((x_7225 as f64) < (self.g_SX_6426.get() + 84.0))) {
                    break 'c1;
                }
                m_7233 = i64f(m::round(h_7226));;
                y_7227 = (b_7228 - (m_7233 as f64));;
                'l2: while (y_7227 <= b_7228) {
                    'c2: {
                        if ((y_7227 < 0.0) || (y_7227 > 63.0)) {
                            break 'c2;
                        }
                        k_7232 = ((((y_7227 - b_7228) + (m_7233 as f64)) + 1.0) / ((m_7233 + 1) as f64));;
                        k_2_10255 = ((a_7224 * vg(&([0.8, 0.75, 0.72]), lay_7223)) * m::min(1.0, (k_7232 * 2.0)));;
                        p_7231 = (((y_7227 * 128.0) + (x_7225 as f64)) * 3.0);;
                        { let t0 = p_7231; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_7230.get(0) - (l_g_fb_5.getif(p_7231) as f64)) * k_2_10255)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_7231 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_7230.get(1) - (l_g_fb_5.getif((p_7231 + 1.0)) as f64)) * k_2_10255)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_7231 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_7230.get(2) - (l_g_fb_5.getif((p_7231 + 2.0)) as f64)) * k_2_10255)); l_g_fb_5.setf(t6, t8);  };
                    }
                    y_7227 = y_7227 + 1.0;
                }
            }
            x_7225 = x_7225 + 1;
        }
    }

    fn f_whale_998(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut i_7041: i64 = 0;
        let mut X_7042: f64 = f64::NAN;
        let mut y_7043: i64 = 0;
        let mut x_7044: i64 = 0;
        let mut e_7045: f64 = f64::NAN;
        let mut j_7046: i64 = 0;
        let mut q_7047: f64 = f64::NAN;
        let mut c_7048: Arr<f64> = <Arr<f64>>::u();
        let mut d_7049: Arr<f64> = <Arr<f64>>::u();
        let mut h_7050: i64 = 0;
        let mut bx_7051: i64 = 0;
        let mut j_2_10153: i64 = 0;
        let mut j_3_10154: i64 = 0;
        let mut q_3_10156: i64 = 0;
        let mut q_4_10157: f64 = f64::NAN;
        let mut h_3_10159: f64 = f64::NAN;
        let mut h_4_10160: f64 = f64::NAN;
        let mut c_2_10161: Arr<f64> = <Arr<f64>>::u();
        i_7041 = i64f(m::floor(((self.g_CAM_6425.get() + 100.0) / 640.0)));
        X_7042 = ((((i_7041 * 640) + 300) as f64) + (120.0 * self.f_hsh_938_1((i_7041 * 5))));
        y_7043 = 42;
        x_7044 = i64f(m::round((60.0 + ((X_7042 - self.g_CAM_6425.get()) * l_g_RR_6436.get(y_7043)))));
        if ((x_7044 < (-50)) || (x_7044 > 170)) {
            return;
        }
        j_7046 = (-30);;
        'l1: while (j_7046 < 30) {
            q_7047 = (1.0 - (((j_7046 * j_7046) as f64) / 900.0));;
            h_7050 = i64f(m::round(((5.6 * m::sqrt(q_7047)) + (1.6 * self.f_n1_949_0((((j_7046 as f64) / 4.0) + 40.0), (i_7041 as f64))))));;
            self.f_vl_944_0((x_7044 + j_7046), (y_7043 - (i32i(h_7050) >> (1 & 31))), h_7050, &self.g_WTR_6481.r().get(0), f64::NAN);
            if (h_7050 > 2) {
                self.f_px_942_2((x_7044 + j_7046), ((y_7043 - (i32i(h_7050) >> (1 & 31))) + 1), &self.g_WTR_6481.r().get(1), f64::NAN);
            }
            self.f_px_942_2((x_7044 + j_7046), (y_7043 - (i32i(h_7050) >> (1 & 31))), &self.g_ICE_6480.r().get(5), f64::NAN);
            self.f_px_942_2((x_7044 + j_7046), ((y_7043 - (i32i(h_7050) >> (1 & 31))) + h_7050), &self.g_ICE_6480.r().get(4), f64::NAN);
            j_7046 = j_7046 + 1;
        }
        if (self.g_S_6397.r().d[20].get() != (i_7041 as f64)) {
            if ((x_7044 > 119) || (self.g_S_6397.r().d[9].get() < 1.0)) {
                return;
            }
            self.g_S_6397.r().d[20].set((i_7041 as f64));;
            self.g_S_6397.r().d[21].set((if (x_7044 > 100) { 1e-9 } else { 9.0 }));;
        }
        e_7045 = { let t0 = self.g_S_6397.get(); let t1 = t0.d[21].get(); let t2 = (t1 + self.g_dt_6399.get()); t0.d[21].set(t2); t2 };;
        if (e_7045 > 5.5) {
            return;
        }
        bx_7051 = i64f(m::round((((x_7044 - 11) as f64) + (((e_7045 * self.g_S_6397.r().d[3].get()) * l_g_RR_6436.get(42)) * 0.85))));;
        c_7048 = self.f_R_959(&Arr::of(vec![60.0, 80.0, 112.0]), 0.1);;
        d_7049 = self.f_R_959(&Arr::of(vec![124.0, 152.0, 180.0]), 0.1);;
        h_3_10159 = (4.6 * m::pow(m::max(0.0, m::sin(((e_7045 / 5.5) * 3.141592653589793))), 0.7));;
        j_2_10153 = 0;;
        'l2: while (j_2_10153 < 17) {
            q_3_10156 = i64f(m::round(((h_3_10159 * m::pow(m::max(0.0, m::sin(((((j_2_10153 + 1) as f64) / 18.0) * 3.141592653589793))), 0.8)) + (if (j_2_10153 == 5) { (h_3_10159 * 0.4) } else { 0.0 }))));;
            if (q_3_10156 > 0) {
                self.f_vl_944_0((bx_7051 + j_2_10153), ((y_7043 + 1) - q_3_10156), q_3_10156, &c_7048, f64::NAN);
                self.f_px_942_2((bx_7051 + j_2_10153), ((y_7043 + 1) - q_3_10156), &d_7049, f64::NAN);
            }
            j_2_10153 = j_2_10153 + 1;
        }
        self.f_hl_943_0((bx_7051 - 2), (y_7043 + 1), 21, &self.g_WTR_6481.r().get(2), f64::NAN);
        q_4_10157 = (e_7045 - 1.0);;
        if ((q_4_10157 > 0.0) && (q_4_10157 < 2.4)) {
            c_2_10161 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);;
            j_3_10154 = 0;;
            'l3: while (j_3_10154 < 9) {
                h_4_10160 = (((9.0 * self.f_sm_948((q_4_10157 / 0.5))) * (1.0 - (0.35 * self.f_hsh_938_1((j_3_10154 * 3))))) - (((j_3_10154 - 4).abs() as f64) * 1.1));;
                if ((h_4_10160 > 1.0) && !((q_4_10157 > 1.2) && ((j_3_10154 % 3) == 1))) {
                    self.f_vl_944_1((((((bx_7051 + 9) + j_3_10154) - 2) as f64) - (q_4_10157 * 2.0)), ((((y_7043 - 3) as f64) - h_4_10160) + (q_4_10157 * 1.4)), m::max(1.0, (h_4_10160 * (1.0 - (q_4_10157 / 2.6)))), &c_2_10161, (0.85 * (1.0 - (q_4_10157 / 2.6))));
                }
                j_3_10154 = j_3_10154 + 1;
            }
        }
    }

    fn f_stamp_970_3(&self, o_6761: &R<S16>, x0_6762: i64, y0_6763: f64, T_6764: &Arr<Arr<f64>>, a_6765: i64, y9_6766: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6767: f64 = f64::NAN;
        let mut m_6768: Ta<u8> = <Ta<u8>>::u();
        let mut x_6769: i64 = 0;
        let mut y_6770: f64 = f64::NAN;
        let mut v_6771: i64 = 0;
        let mut c_6772: Arr<f64> = <Arr<f64>>::u();
        let mut p_6773: f64 = f64::NAN;
        let mut xa_6774: i64 = 0;
        let mut xb_6775: f64 = f64::NAN;
        let mut yb_6776: f64 = f64::NAN;
        w_6767 = o_6761.w_.get();
        m_6768 = o_6761.m_.get();
        xa_6774 = 0.max((-x0_6762));
        xb_6775 = m::min(w_6767, ((128 - x0_6762) as f64));
        yb_6776 = m::min(o_6761.h_.get(), ({ let t0 = y9_6766; if tr(t0) { t0 } else { 64.0 } } - y0_6763));
        if (((xa_6774 as f64) >= xb_6775) || ((a_6765 as f64) < 0.02)) {
            return;
        }
        y_6770 = m::max(0.0, (-y0_6763));;
        'l1: while (y_6770 < yb_6776) {
            x_6769 = xa_6774;;
            'l2: while ((x_6769 as f64) < xb_6775) {
                'c2: {
                    if !({ let a_ = m_6768.getif(((y_6770 * w_6767) + (x_6769 as f64))); v_6771 = a_; a_ } != 0) {
                        break 'c2;
                    }
                    c_6772 = T_6764.get((v_6771 - 1));;
                    p_6773 = (((((y0_6763 + y_6770) * 128.0) + (x0_6762 as f64)) + (x_6769 as f64)) * 3.0);;
                    if (a_6765 >= 1) {
                        l_g_fb_5.setf(p_6773, c_6772.get(0));;
                        l_g_fb_5.setf((p_6773 + 1.0), c_6772.get(1));;
                        l_g_fb_5.setf((p_6773 + 2.0), c_6772.get(2));;
                    } else {
                        { let t1 = p_6773; let t2 = l_g_fb_5.getif(t1); let t3 = ((t2 as f64) + ((c_6772.get(0) - (l_g_fb_5.getif(p_6773) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t1, t3);  };
                        { let t4 = (p_6773 + 1.0); let t5 = l_g_fb_5.getif(t4); let t6 = ((t5 as f64) + ((c_6772.get(1) - (l_g_fb_5.getif((p_6773 + 1.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t4, t6);  };
                        { let t7 = (p_6773 + 2.0); let t8 = l_g_fb_5.getif(t7); let t9 = ((t8 as f64) + ((c_6772.get(2) - (l_g_fb_5.getif((p_6773 + 2.0)) as f64)) * (a_6765 as f64))); l_g_fb_5.setf(t7, t9);  };
                    }
                }
                x_6769 = x_6769 + 1;
            }
            y_6770 = y_6770 + 1.0;
        }
    }

    fn f_rect_941_7(&self, x_6550: i64, y_6551: f64, w_6552: f64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = x_6550;
        y0_6557 = i64f(m::floor(y_6551));
        x1_6558 = ((x0_6556 + i64f(m::ceil(w_6552))) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_4(&self, x_6571: i64, y_6572: f64, w_6573: f64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_7(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_spin_991(&self, x_6973: i64, y_6974: f64, w_6975: f64, a_6976: f64) {
        let mut i_6977: i64 = 0;
        let mut h_6978: f64 = f64::NAN;
        let mut c_6979: Arr<f64> = <Arr<f64>>::u();
        c_6979 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        i_6977 = 0;;
        'l1: while ((i_6977 as f64) < (w_6975 + 14.0)) {
            h_6978 = ((((5.0 * self.f_n1_949_1((((((x_6973 - i_6977) as f64) + (self.g_t_6398.get() * 26.0)) / 6.0) + 900.0), 3)) * self.f_n1_949_1((((((x_6973 - i_6977) as f64) + (self.g_t_6398.get() * 34.0)) / 2.2) + 900.0), 5)) * (if ((i_6977 as f64) < w_6975) { 1.0 } else { (1.0 - (((i_6977 as f64) - w_6975) / 14.0)) })) + 0.3);;
            if (h_6978 > 1.0) {
                self.f_vl_944_1((((x_6973 as f64) + w_6975) - (i_6977 as f64)), ((y_6974 - h_6978) + ((i_6977 as f64) * 0.1)), h_6978, &c_6979, (0.55 * a_6976));
            }
            i_6977 = i_6977 + 1;
        }
    }

    fn f_ridges_990(&self, near_6965: bool) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut i_6966: i64 = 0;
        let mut e_6967: [f64; 3] = <[f64; 3]>::u();
        let mut x_6968: i64 = 0;
        let mut o_6969: R<S16> = <R<S16>>::u();
        let mut T_6970: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_6971: f64 = f64::NAN;
        let mut d_6972: f64 = f64::NAN;
        T_6970 = <Arr<Arr<f64>>>::u();
        i_6966 = (if near_6965 { 8 } else { 0 });;
        'l1: while (i_6966 < (if near_6965 { 12 } else { 8 })) {
            'c1: {
                e_6967 = self.g_RP_6489.get(i_6966);;
                y_6971 = e_6967[1];;
                d_6972 = (self.f_wrap_951_2(((e_6967[0] - self.g_CAM_6425.get()) + (1200.0 / 2.0)), 1200) - (1200.0 / 2.0));;
                o_6969 = self.g_RIDGE_6443.r().getf(e_6967[2]);;
                x_6968 = (i64f(m::round((60.0 + (d_6972 * l_g_RR_6436.getf(y_6971))))) - (i32f(o_6969.w_.get()) >> (1 & 31)));;
                if ((x_6968 > 128) || ((x_6968 as f64) < (-o_6969.w_.get()))) {
                    break 'c1;
                }
                T_6970 = { let t0 = T_6970.clone(); if t0.some() { t0 } else { Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), 0.2), &self.g_WCL_6415.get(), (self.g_WCL_6415.r().get(3) * 0.7)), self.f_A_958(&Arr::of(vec![220.0, 234.0, 246.0]), 0.2), self.f_A_958(&Arr::of(vec![176.0, 208.0, 232.0]), 0.2), self.f_A_958(&Arr::of(vec![144.0, 188.0, 220.0]), 0.2), self.f_A_958(&Arr::of(vec![84.0, 196.0, 220.0]), 0.2)]) } };;
                self.f_stamp_970_3(&o_6969, x_6968, ((y_6971 - o_6969.h_.get()) + 1.0), &T_6970, 1, f64::NAN);
                self.f_hl_943_4((x_6968 + 2), (y_6971 + 1.0), (o_6969.w_.get() - 4.0), &self.f_A_958(&Arr::of(vec![168.0, 200.0, 228.0]), 0.2), 0.7);
                if (self.g_w1_6400.r().d[3].get() > 0.05) {
                    self.f_spin_991((x_6968 + 2), (y_6971 - (o_6969.h_.get() * 0.6)), o_6969.w_.get(), self.g_w1_6400.r().d[3].get());
                }
            }
            i_6966 = i_6966 + 1;
        }
    }

    fn f_cloudShade_1000(&self, a_7065: f64) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7066: i64 = 0;
        let mut x_7067: i64 = 0;
        let mut k_7068: f64 = f64::NAN;
        let mut r_7069: f64 = f64::NAN;
        let mut p_7070: i64 = 0;
        let mut xs_7071: f64 = f64::NAN;
        let mut k_2_10175: f64 = f64::NAN;
        xs_7071 = self.g_S_6397.r().d[17].get();
        y_7066 = 32;;
        'l1: while (y_7066 < 64) {
            r_7069 = l_g_RR_6436.get(y_7066);;
            x_7067 = 0.max(i64f(m::floor((xs_7071 - (((y_7066 - 32) as f64) * 0.7)))));;
            'l2: while ((x_7067 as f64) < m::min(128.0, ((xs_7071 + 62.0) - (((y_7066 - 32) as f64) * 0.7)))) {
                k_7068 = (m::min((((x_7067 as f64) - xs_7071) + (((y_7066 - 32) as f64) * 0.7)), (((xs_7071 + 62.0) - (((y_7066 - 32) as f64) * 0.7)) - (x_7067 as f64))) / 12.0);;
                k_2_10175 = ((a_7065 * 0.34) * self.f_sm_948(k_7068));;
                p_7070 = (((y_7066 * 128) + x_7067) * 3);;
                { let t0 = p_7070; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((60 - l_g_fb_5.geti(p_7070)) as f64) * k_2_10175)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7070 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((104 - l_g_fb_5.geti((p_7070 + 1))) as f64) * k_2_10175)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7070 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((172 - l_g_fb_5.geti((p_7070 + 2))) as f64) * k_2_10175)); l_g_fb_5.set(t6, t8);  };
                x_7067 = x_7067 + 1;
            }
            y_7066 = y_7066 + 1;
        }
    }

    fn f_shade_1019(&self) {
        let mut a_7196: f64 = f64::NAN;
        let mut y_7197: i64 = 0;
        let mut ln_7198: f64 = f64::NAN;
        let mut c_7199: Arr<f64> = <Arr<f64>>::u();
        a_7196 = ((((self.g_D_6394.get() * self.g_SUN_6408.get()) * 0.26) + ((self.g_U_6395.get() * self.g_SUN_6408.get()) * 0.5)) + ((self.g_N_6396.get() * self.g_MOON_6409.get()) * 0.36));
        ln_7198 = (if (self.g_U_6395.get() > 0.5) { 1.5 } else { 1.1 });
        c_7199 = self.f_mix_939(&self.f_A_958(&Arr::of(vec![88.0, 120.0, 192.0]), f64::NAN), &(if (self.g_U_6395.get() > 0.5) { Arr::of(vec![92.0, 60.0, 140.0]) } else { Arr::of(vec![40.0, 64.0, 124.0]) }), (0.35 + (0.2 * (self.g_U_6395.get() + self.g_N_6396.get()))));
        if (a_7196 < 0.03) {
            return;
        }
        y_7197 = 56;;
        'l1: while (y_7197 < 64) {
            self.f_hl_943_3((self.g_SX_6426.get() - ((((y_7197 - 55) as f64) * 3.4) * ln_7198)), y_7197, (82.0 - (((y_7197 - 55) as f64) * 1.4)), &c_7199, (a_7196 * (1.0 - (((y_7197 - 56) as f64) / 14.0))));
            if (y_7197 < 62) {
                self.f_hl_943_1(((self.g_SX_6426.get() + 34.0) - ((((y_7197 - 55) as f64) * 3.4) * ln_7198)), y_7197, 34, &c_7199, (a_7196 * 0.5));
            }
            y_7197 = y_7197 + 1;
        }
    }

    fn f_px_942_5(&self, x_6566: f64, y_6567: i64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_9914: i64 = 0;
        let mut y_2_9915: i64 = 0;
        x_2_9914 = i64f(m::floor(x_6566));;
        y_2_9915 = y_6567;;
        if ((((x_2_9914 < 0) || ((x_2_9914 as f64) >= self.g_cx1_6361.get())) || (y_2_9915 < 0)) || (y_2_9915 >= 64)) {
            return;
        }
        p_6570 = (((y_2_9915 * 128) + x_2_9914) * 3);
        if (a_6569.is_nan() || (a_6569 >= 1.0)) {
            l_g_fb_5.set(p_6570, c_6568.get(0));;
            l_g_fb_5.set((p_6570 + 1), c_6568.get(1));;
            l_g_fb_5.set((p_6570 + 2), c_6568.get(2));;
        } else {
            if (a_6569 > 0.0) {
                { let t0 = p_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6568.get(0) - (l_g_fb_5.geti(p_6570) as f64)) * a_6569)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6568.get(1) - (l_g_fb_5.geti((p_6570 + 1)) as f64)) * a_6569)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6568.get(2) - (l_g_fb_5.geti((p_6570 + 2)) as f64)) * a_6569)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_cracks_994(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut B_6994: f64 = f64::NAN;
        let mut m_6995: i64 = 0;
        let mut i_6996: i64 = 0;
        let mut k_6997: i64 = 0;
        let mut j_6998: i64 = 0;
        let mut l_6999: f64 = f64::NAN;
        let mut X_7000: f64 = f64::NAN;
        let mut y_7001: f64 = f64::NAN;
        let mut x_7002: f64 = f64::NAN;
        let mut u_7003: f64 = f64::NAN;
        let mut v_7004: f64 = f64::NAN;
        let mut s_7005: f64 = f64::NAN;
        let mut c_7006: Arr<f64> = <Arr<f64>>::u();
        let mut n_7007: f64 = f64::NAN;
        let mut u_2_10126: f64 = f64::NAN;
        B_6994 = (self.g_S_6397.r().d[1].get() + 77.0);
        m_6995 = (i64f(m::floor((B_6994 / 34.0))) + 2);
        c_7006 = self.f_mix_939(&self.g_WTR_6481.r().get(1), &self.g_ICE_6480.r().get(6), 0.35);
        i_6996 = (m_6995 - 5);;
        'l1: while (i_6996 <= m_6995) {
            'c1: {
                X_7000 = self.f_rams_993(i_6996);;
                u_7003 = (B_6994 - self.f_rams_993((i_6996 - 1)));;
                s_7005 = (self.f_rams_993(i_6996) - self.f_rams_993((i_6996 - 1)));;
                u_2_10126 = (u_7003 / s_7005);;
                if (u_2_10126 < 0.3) {
                    break 'c1;
                }
                k_6997 = 0;;
                'l2: while (k_6997 < 3) {
                    'c2: {
                        l_6999 = ((vg(&([66.0, 48.0, 40.0]), k_6997) * self.f_sm_948((((u_2_10126 - 0.3) - ((k_6997 as f64) * 0.12)) / 0.5))) * (0.7 + (0.5 * self.f_hsh_938_1((i_6996 + (k_6997 * 3))))));;
                        if (l_6999 < 1.0) {
                            break 'c2;
                        }
                        y_7001 = 53.0;;
                        v_7004 = 0.0;;
                        n_7007 = (60.0 + ((X_7000 - self.g_CAM_6425.get()) * l_g_RR_6436.get(53)));;
                        j_6998 = 0;;
                        'l3: while ((j_6998 as f64) < l_6999) {
                            'c3: {
                                if ((j_6998 % 5) == 0) {
                                    v_7004 = (vg(&([0.03, 0.16, (-0.17)]), k_6997) + ((self.f_hsh_938_1((((i_6996 * 13) + (k_6997 * 5)) + (i32f(((j_6998 as f64) / 5.0)) | i32i(0)))) - 0.5) * 0.42));;
                                }
                                y_7001 = (y_7001 + v_7004);;
                                if ((y_7001 < 41.0) || (y_7001 > 62.4)) {
                                    break 'l3;
                                }
                                x_7002 = (60.0 + (((X_7000 + (j_6998 as f64)) - self.g_CAM_6425.get()) * l_g_RR_6436.get(i64f(m::round(y_7001)))));;
                                if ((x_7002 < ((self.g_SX_6426.get() + 77.0) - 9.0)) && (y_7001 < 55.0)) {
                                    break 'c3;
                                }
                                self.f_rect_941_0(i64f(m::round(x_7002)), i64f(m::round(y_7001)), (if (y_7001 > 52.0) { 2 } else { 1 }), (if ((k_6997 != 0) || ((j_6998 as f64) > (l_6999 - 12.0))) { 1 } else { (1 + (if ((j_6998 as f64) < (l_6999 * 0.4)) { 1 } else { 0 })) }), &c_7006, f64::NAN);
                                if ((k_6997 == 0) && ((j_6998 as f64) < (l_6999 - 14.0))) {
                                    self.f_px_942_5(x_7002, (i64f(m::round(y_7001)) - 1), &self.g_ICE_6480.r().get(4), f64::NAN);
                                }
                            }
                            j_6998 = j_6998 + 1;
                        }
                    }
                    k_6997 = k_6997 + 1;
                }
            }
            i_6996 = i_6996 + 1;
        }
    }

    fn f_slab_995(&self, x_7008: f64, y_7009: i64, w_7010: i64, h_7011: f64, sd_7012: f64, lean_7013: i64, T_7014: &Arr<Arr<f64>>) {
        let mut i_7015: i64 = 0;
        let mut q_7016: f64 = f64::NAN;
        let mut g_7017: i64 = 0;
        let mut hh_7018: f64 = f64::NAN;
        let mut x0_7019: i64 = 0;
        let mut b_7020: i64 = 0;
        let mut b_2_10139: i64 = 0;
        x0_7019 = i64f(m::round(x_7008));
        i_7015 = 0;;
        'l1: while (i_7015 < w_7010) {
            q_7016 = (((i_7015 as f64) + 0.5) / (w_7010 as f64));;
            hh_7018 = (((h_7011 * (if (lean_7013 > 0) { ((0.25 + (0.75 * q_7016)) * (if (i_7015 > (w_7010 - 4)) { (1.0 - (0.16 * (((i_7015 - w_7010) + 4) as f64))) } else { 1.0 })) } else { (if (lean_7013 < 0) { (1.0 - (0.75 * q_7016)) } else { 1.0 }) })) * (if ((i_7015 == 0) || (i_7015 >= (w_7010 - 1))) { 0.6 } else { 1.0 })) + ((self.f_hsh_938_0(((sd_7012 * 7.0) + ((i32i(i_7015) >> (1 & 31)) as f64))) - 0.5) * m::min(1.6, (h_7011 * 0.4))));;
            g_7017 = 1.max(i64f(m::round(hh_7018)));;
            b_7020 = (y_7009 + (if ((i_7015 == 0) || (i_7015 >= (w_7010 - 1))) { 0 } else { 1 }));;
            if (hh_7018 > 1.6) {
                self.f_vl_944_0((x0_7019 + i_7015), (b_7020 - g_7017), g_7017, &(if ((i_7015 as f64) > ((w_7010 as f64) * 0.55)) { T_7014.get(6) } else { T_7014.get(5) }), f64::NAN);
                if (g_7017 > 4) {
                    self.f_vl_944_0((x0_7019 + i_7015), (b_7020 - 2), 2, &T_7014.get(7), f64::NAN);
                }
                self.f_vl_944_0((x0_7019 + i_7015), ((b_7020 - g_7017) - (if (h_7011 > 3.0) { 1 } else { 0 })), (if (h_7011 > 3.0) { 2 } else { 1 }), &T_7014.get(4), f64::NAN);
            } else {
                b_2_10139 = y_7009;;
                self.f_px_942_2((x0_7019 + i_7015), (b_2_10139 - 1), &(if ((i_7015 as f64) < ((w_7010 as f64) * 0.6)) { T_7014.get(4) } else { T_7014.get(1) }), f64::NAN);
                if ((i_7015 > 0) && (i_7015 < (w_7010 - 1))) {
                    self.f_px_942_2((x0_7019 + i_7015), b_2_10139, &T_7014.get((if ((i32i(i_7015) & i32i(3)) != 0) { 5 } else { 6 })), f64::NAN);
                }
                if (((w_7010 > 9) && (i_7015 > 1)) && (i_7015 < (w_7010 - 3))) {
                    self.f_px_942_2((x0_7019 + i_7015), (b_2_10139 - 2), &T_7014.get(4), f64::NAN);
                }
            }
            i_7015 = i_7015 + 1;
        }
    }

    fn f_plates_996(&self, L_7021: i64) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut i_7022: i64 = 0;
        let mut b_7023: f64 = f64::NAN;
        let mut X_7024: f64 = f64::NAN;
        let mut x_7025: f64 = f64::NAN;
        let mut u_7026: f64 = f64::NAN;
        let mut h_7027: f64 = f64::NAN;
        let mut w_7028: i64 = 0;
        let mut sp_7029: i64 = 0;
        let mut T_7030: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_7031: i64 = 0;
        let mut r_7032: f64 = f64::NAN;
        let mut sw_7033: f64 = f64::NAN;
        let mut z_7034: f64 = f64::NAN;
        self.g_L2_6496.set(L_7021);;
        sp_7029 = 9;
        T_7030 = self.g_ICE_6480.get().concat(&(Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_ICE_6480.r().get(6), &self.g_WTR_6481.r().get(1), 0.4)])));
        r_7032 = (if (L_7021 != 0) { l_g_RR_6436.get(55) } else { l_g_RR_6436.get(49) });
        sw_7033 = (self.g_sea_6423.get() * 1.6);
        b_7023 = ((self.g_S_6397.r().d[1].get() + 77.0) + 5.0);;
        i_7022 = i64f(m::floor((b_7023 / (sp_7029 as f64))));;
        'l1: loop {
            'c1: {
                X_7024 = (((i_7022 * sp_7029) as f64) + (7.0 * self.f_hsh_938_0((((i_7022 as f64) * 3.1) + ((L_7021 * 40) as f64)))));;
                x_7025 = (60.0 + ((X_7024 - self.g_CAM_6425.get()) * r_7032));;
                if (x_7025 < -20.0) {
                    break 'l1;
                }
                u_7026 = (b_7023 - X_7024);;
                z_7034 = self.f_hsh_938_0((((i_7022 as f64) * 6.7) + (L_7021 as f64)));;
                if ((u_7026 < 0.0) || (z_7034 < 0.24)) {
                    break 'c1;
                }
                w_7028 = i64f(m::round((if (L_7021 != 0) { ((5.0 + ((11.0 * self.f_hsh_938_0(((i_7022 as f64) * 1.3))) * self.f_hsh_938_0(((i_7022 as f64) * 4.1)))) + (4.0 * z_7034)) } else { (4.0 + (7.0 * self.f_hsh_938_0(((i_7022 as f64) * 2.3)))) })));;
                if !(L_7021 != 0) {
                    if (x_7025 > ((self.g_SX_6426.get() - (w_7028 as f64)) + 1.0)) {
                        break 'c1;
                    }
                    self.f_slab_995(x_7025, ((50 + (i32i((i_7022 % 3)) & i32i(1))) + i64f(m::round((sw_7033 * m::sin(((self.g_t_6398.get() * 1.3) + (i_7022 as f64))))))), w_7028, 0.0, (i_7022 as f64), 0, &T_7030);
                    break 'c1;
                }
                h_7027 = (((3.4 + (5.6 * self.f_hsh_938_0(((i_7022 as f64) * 4.7)))) * self.f_sm_948((u_7026 / 9.0))) * (1.0 - self.f_sm_948(((u_7026 - 15.0) / 17.0))));;
                if (z_7034 > 0.74) {
                    h_7027 = m::max(h_7027, (7.0 * m::sin((self.f_clamp_936_1((((u_7026 - 26.0) - (30.0 * self.f_hsh_938_0(((i_7022 as f64) * 8.3)))) / 26.0), 0, 1) * 3.141592653589793))));;
                }
                y_7031 = ((56 + i64f(m::floor((3.0 * self.f_hsh_938_0(((i_7022 as f64) * 5.9)))))) + i64f(m::round(((0.6 * m::sin(((self.g_t_6398.get() * 1.1) + ((i_7022 * 2) as f64)))) + (sw_7033 * m::sin(((self.g_t_6398.get() * 1.3) + (i_7022 as f64))))))));;
                self.f_slab_995((x_7025 - ((w_7028 as f64) * 0.5)), y_7031, (if (h_7027 > 2.0) { 8.max(w_7028) } else { w_7028 }), h_7027, (i_7022 as f64), (if (self.f_hsh_938_0(((i_7022 as f64) * 9.7)) > 0.5) { 1 } else { (-1) }), &T_7030);
            }
            i_7022 = i_7022 - 1;
        }
    }

    fn f_py_1002_0(&self, x_7074: i64) -> i64 {
        return i64f(m::round((self.g_S_6397.r().d[5].get() + ((self.g_S_6397.r().d[6].get() * ((x_7074 - 28) as f64)) / 58.0))));
    }

    fn f_smoke_1004(&self, x_7080: f64, y_7081: i64) {
        let mut i_7082: i64 = 0;
        let mut u_7083: f64 = f64::NAN;
        let mut w_7084: f64 = f64::NAN;
        let mut X_7085: f64 = f64::NAN;
        let mut c_7086: Arr<f64> = <Arr<f64>>::u();
        let mut be_7087: f64 = f64::NAN;
        let mut rise_7088: f64 = f64::NAN;
        c_7086 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), &self.g_SK_6402.r().get(0), 0.28);
        be_7087 = self.f_clamp_936_2(self.g_WD_6410.get(), (-0.9), 0.9);
        rise_7088 = (1.0 - (m::abs(be_7087) * 0.6));
        i_7082 = 0;;
        'l1: while (i_7082 < 26) {
            u_7083 = ((i_7082 as f64) / 26.0);;
            w_7084 = ((2.4 + (6.5 * u_7083)) * (0.55 + (0.9 * self.f_n1_949_1(((((i_7082 as f64) / 2.2) - (self.g_t_6398.get() * 1.5)) + 90.0), 7))));;
            X_7085 = ((((x_7080 + ((be_7087 * (i_7082 as f64)) * (0.5 + u_7083))) - (((4.0 + (self.g_S_6397.r().d[3].get() * 1.5)) * u_7083) * u_7083)) - ((self.g_S_6397.r().d[3].get() * u_7083) * 0.5)) + (((3.0 * (self.f_n1_949_1(((((i_7082 as f64) / 5.0) - (self.g_t_6398.get() * 0.7)) + 50.0), 9) - 0.5)) * u_7083) * 2.4));;
            self.f_hl_943_0(i64f(m::round((X_7085 - (w_7084 * 0.5)))), i64f(m::round(((y_7081 as f64) - (((i_7082 as f64) * rise_7088) * 0.85)))), 1.max(i64f(m::round(w_7084))), &c_7086, ((0.8 * (1.0 - u_7083)) * (1.0 - (0.5 * self.g_pr_6401.r().d[0].get()))));
            i_7082 = i_7082 + 1;
        }
    }

    fn f_B_1003_0(&self, x_7075: i64, y_7076: i64, w_7077: i64, h_7078: i64, c_7079: &Arr<f64>) {
        self.f_rect_941_2((self.g_OX_6507.get() + (x_7075 as f64)), (self.g_OY_6508.get() + y_7076), w_7077, h_7078, &c_7079, f64::NAN);
    }

    fn f_B_1003_1(&self, x_7075: i64, y_7076: f64, w_7077: i64, h_7078: i64, c_7079: &Arr<f64>) {
        self.f_rect_941_6((self.g_OX_6507.get() + (x_7075 as f64)), ((self.g_OY_6508.get() as f64) + y_7076), w_7077, h_7078, &c_7079, f64::NAN);
    }

    fn f_dl_946(&self, x0_6589: f64, y0_6590: i64, x1_6591: f64, y1_6592: f64, c_6593: &Arr<f64>, w_6594: i64, a_6595: f64) {
        let mut n_6596: i64 = 0;
        let mut i_6597: i64 = 0;
        let mut x0_2_9917: i64 = 0;
        let mut y0_2_9918: i64 = 0;
        let mut x1_2_9919: i64 = 0;
        let mut y1_2_9920: i64 = 0;
        x0_2_9917 = i64f(m::round(x0_6589));;
        y0_2_9918 = y0_6590;;
        x1_2_9919 = i64f(m::round(x1_6591));;
        y1_2_9920 = i64f(m::round(y1_6592));;
        n_6596 = (((x1_2_9919 - x0_2_9917).abs()).max((y1_2_9920 - y0_2_9918).abs())).max(1);
        i_6597 = 0;;
        'l1: while (i_6597 <= n_6596) {
            self.f_rect_941_0(i64f(m::round(((x0_2_9917 as f64) + ((((x1_2_9919 - x0_2_9917) * i_6597) as f64) / (n_6596 as f64))))), i64f(m::round(((y0_2_9918 as f64) + ((((y1_2_9920 - y0_2_9918) * i_6597) as f64) / (n_6596 as f64))))), { let t0 = w_6594; if (t0 != 0) { t0 } else { 1 } }, 1, &c_6593, a_6595);
            i_6597 = i_6597 + 1;
        }
    }

    fn f_crane_1009(&self, yl_7135: &Arr<f64>, y2_7136: &Arr<f64>, wi_7137: &Arr<f64>) {
        let mut i_7138: i64 = 0;
        let mut x_7139: i64 = 0;
        let mut y_7140: f64 = f64::NAN;
        let mut q_7141: f64 = f64::NAN;
        let mut sw_7142: f64 = f64::NAN;
        let mut n_7143: i64 = 0;
        let mut i_2_10193: i64 = 0;
        let mut i_3_10194: i64 = 0;
        let mut i_4_10195: i64 = 0;
        let mut x_3_10197: i64 = 0;
        sw_7142 = ((m::sin((self.g_t_6398.get() * 1.25)) * ((0.8 + (2.4 * self.g_w1_6400.r().d[3].get())) + (2.4 * self.g_w1_6400.r().d[10].get()))) + (self.g_S_6397.r().d[6].get() * 0.4));
        self.g_OY_6508.set(self.f_py_1002_0(22));;
        q_7141 = (0.8 * m::sin((self.g_t_6398.get() * 0.6)));;
        self.f_B_1003_0(20, 29, 5, 12, &yl_7135);
        self.f_B_1003_0(24, 29, 1, 12, &y2_7136);
        self.f_B_1003_0(19, 28, 7, 5, &yl_7135);
        self.f_B_1003_0(20, 29, 3, 2, &wi_7137);
        self.f_B_1003_0(19, 33, 7, 1, &y2_7136);
        i_7138 = 0;;
        'l1: while (i_7138 < 22) {
            x_7139 = (21 - i_7138);;
            y_7140 = ((28.0 - ((i_7138 as f64) * 0.42)) + ((q_7141 * (i_7138 as f64)) / 22.0));;
            self.f_B_1003_1(x_7139, (y_7140 - 1.0), 1, 2, &yl_7135);
            if ((i_7138 % 4) > 1) {
                self.f_B_1003_1(x_7139, (y_7140 + 1.0), 1, 1, &y2_7136);
            }
            i_7138 = i_7138 + 1;
        }
        self.f_B_1003_1(0, ((27.5 - 9.3) + q_7141), 2, 2, &y2_7136);
        self.f_vl_944_2((self.g_SX_6426.get() + 23.0), (23 + self.g_OY_6508.get()), 5, &y2_7136, f64::NAN);
        self.f_dl_946((self.g_SX_6426.get() + 23.0), (22 + self.g_OY_6508.get()), (self.g_SX_6426.get() + 8.0), (((21 + self.g_OY_6508.get()) as f64) + (q_7141 * 0.6)), &y2_7136, 1, f64::NAN);
        n_7143 = (8 + i64f(m::round((2.0 * m::sin((self.g_t_6398.get() * 0.21))))));;
        i_2_10193 = 0;;
        'l2: while (i_2_10193 < n_7143) {
            self.f_px_942_4(((self.g_SX_6426.get() + 1.0) + ((sw_7142 * (i_2_10193 as f64)) / 9.0)), ((((21 + self.g_OY_6508.get()) + i_2_10193) as f64) + q_7141), &self.f_R_959(&Arr::of(vec![92.0, 100.0, 132.0]), 0.2), f64::NAN);
            i_2_10193 = i_2_10193 + 1;
        }
        self.f_rect_941_6(((self.g_SX_6426.get() + 0.0) + ((sw_7142 * (n_7143 as f64)) / 9.0)), ((((21 + self.g_OY_6508.get()) + n_7143) as f64) + q_7141), 3, 2, &yl_7135, f64::NAN);
        if (self.g_S_6397.r().d[23].get() > 0.2) {
            i_3_10194 = 1;;
            'l3: while (i_3_10194 < 21) {
                self.f_B_1003_1((21 - i_3_10194), (((28.0 - ((i_3_10194 as f64) * 0.42)) + ((q_7141 * (i_3_10194 as f64)) / 22.0)) - 2.0), 1, (1 + (if (self.g_S_6397.r().d[23].get() > 0.8) { 1 } else { 0 })), &self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15));
                i_3_10194 = i_3_10194 + 1;
            }
        }
        if (self.g_S_6397.r().d[24].get() > 0.1) {
            i_4_10195 = 2;;
            'l4: while (i_4_10195 < 21) {
                x_3_10197 = i64f(m::round((self.g_S_6397.r().d[24].get() * (1.0 + (4.5 * self.f_hsh_938_0(((i_4_10195 as f64) * 3.9)))))));;
                self.f_B_1003_1((21 - i_4_10195), ((28.0 - ((i_4_10195 as f64) * 0.42)) + 2.0), 1, x_3_10197, &self.f_R_959(&(if ((i_4_10195 % 4) != 0) { Arr::of(vec![228.0, 250.0, 252.0]) } else { Arr::of(vec![164.0, 224.0, 240.0]) }), 0.2));
                i_4_10195 = (i_4_10195 + 2);;
            }
        }
    }

    fn f_glow_947_1(&self, cx_6598: f64, cy_6599: i64, r_6600: i64, col_6601: &Arr<f64>, a_6602: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6603: i64 = 0;
        let mut j_6604: i64 = 0;
        let mut d_6605: i64 = 0;
        let mut x_6606: i64 = 0;
        let mut y_6607: i64 = 0;
        let mut p_6608: i64 = 0;
        let mut r2_6609: i64 = 0;
        let mut cx_2_9921: i64 = 0;
        let mut cy_2_9922: i64 = 0;
        let mut col_2_9923: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9927: f64 = f64::NAN;
        if (a_6602 < 0.02) {
            return;
        }
        col_2_9923 = self.f_C_1(&col_6601);;
        cx_2_9921 = i64f(m::round(cx_6598));;
        cy_2_9922 = cy_6599;;
        r2_6609 = (r_6600 * r_6600);
        j_6604 = (-r_6600);;
        'l1: while (j_6604 <= r_6600) {
            'c1: {
                y_6607 = (cy_2_9922 + j_6604);;
                if ((y_6607 < 0) || (y_6607 >= 64)) {
                    break 'c1;
                }
                i_6603 = (-r_6600);;
                'l2: while (i_6603 <= r_6600) {
                    'c2: {
                        x_6606 = (cx_2_9921 + i_6603);;
                        d_6605 = ((i_6603 * i_6603) + (j_6604 * j_6604));;
                        if (((d_6605 > r2_6609) || (x_6606 < 0)) || (x_6606 >= 128)) {
                            break 'c2;
                        }
                        d_2_9927 = (a_6602 * (1.0 - (m::sqrt((d_6605 as f64)) / (r_6600 as f64))));;
                        p_6608 = (((y_6607 * 128) + x_6606) * 3);;
                        l_g_fb_5.set(p_6608, m::min(255.0, ((l_g_fb_5.geti(p_6608) as f64) + (col_2_9923.get(0) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 1)) as f64) + (col_2_9923.get(1) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 2)) as f64) + (col_2_9923.get(2) * d_2_9927))));;
                    }
                    i_6603 = i_6603 + 1;
                }
            }
            j_6604 = j_6604 + 1;
        }
    }

    fn f_k9_1011(&self, x_7150: i64, y_7151: i64) {
        let mut n_7152: f64 = f64::NAN;
        n_7152 = self.f_clamp_936_2(self.g_LMP_6405.get(), 0.0, 1.0);
        self.f_rect_941_2(((self.g_SX_6426.get() + (x_7150 as f64)) - 1.0), (y_7151 - 1), 2, 2, &self.f_mix_939(&self.f_R_959(&Arr::of(vec![248.0, 240.0, 216.0]), f64::NAN), &Arr::of(vec![255.0, 244.0, 192.0]), n_7152), f64::NAN);
        if (n_7152 > 0.2) {
            self.f_glow_947_1((self.g_SX_6426.get() + (x_7150 as f64)), y_7151, 8, &Arr::of(vec![255.0, 216.0, 144.0]), ((0.45 * n_7152) * (1.0 - (0.5 * self.g_D_6394.get()))));
        }
    }

    fn f_mast_1010(&self, W0_7144: &Arr<f64>, W1_7145: &Arr<f64>, W2_7146: &Arr<f64>, yl_7147: &Arr<f64>) {
        let mut a_7148: f64 = f64::NAN;
        let mut w_7149: f64 = f64::NAN;
        a_7148 = (self.g_t_6398.get() * 2.2);
        w_7149 = ((m::abs(m::cos(a_7148)) * 5.5) + 0.6);
        self.g_OY_6508.set(self.f_py_1002_0(54));;
        self.f_B_1003_0(52, 3, 2, 8, &W1_7145);
        self.f_B_1003_0(51, 7, 1, 4, &W2_7146);
        self.f_B_1003_0(54, 7, 1, 4, &W2_7146);
        self.f_B_1003_0(48, 6, 10, 1, &W1_7145);
        self.f_B_1003_0(48, 4, 1, 2, &W2_7146);
        self.f_B_1003_0(57, 4, 1, 2, &W2_7146);
        self.f_rect_941_5(((self.g_SX_6426.get() + 53.0) - w_7149), (2 + self.g_OY_6508.get()), (w_7149 * 2.0), 1, &yl_7147, f64::NAN);
        self.f_B_1003_0(59, 8, 4, 3, &W0_7144);
        self.f_B_1003_0(60, 7, 2, 1, &W0_7144);
        self.f_B_1003_0(62, 8, 1, 3, &W2_7146);
        self.f_B_1003_0(65, 9, 3, 2, &W2_7146);
        self.f_B_1003_0(67, 9, 1, 2, &self.f_mix_939(&self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN), &Arr::of(vec![255.0, 244.0, 192.0]), (if (self.g_S_6397.r().d[22].get() > 0.1) { 1.0 } else { 0.3 })));
        self.g_OY_6508.set(self.f_py_1002_0(76));;
        self.f_B_1003_0(75, 21, 2, 13, &W1_7145);
        self.f_B_1003_0(73, 25, 6, 1, &W2_7146);
        self.f_B_1003_0(74, 20, 4, 1, &W2_7146);
        self.f_B_1003_0(71, 32, 6, 3, &self.f_R_959(&Arr::of(vec![40.0, 160.0, 164.0]), 0.3));
        self.f_B_1003_0(71, 32, 6, 1, &self.f_R_959(&Arr::of(vec![100.0, 204.0, 196.0]), 0.3));
        self.f_k9_1011(76, (19 + self.g_OY_6508.get()));
    }

    fn f_k9x_1016(&self, y_7180: i64) -> i64 {
        let l_g_STX_6525 = self.g_STX_6525.sl();
        return l_g_STX_6525.geti(y_7180);
    }

    fn f_mixf_1014(&self, a_7176: &Arr<f64>, b_7177: &Arr<f64>) -> Arr<f64> {
        return { let t0 = self.g_MF_6524.get(); if t0.some() { t0 } else { { let a_ = self.f_mix_939(&a_7176, &b_7177, 0.4); self.g_MF_6524.set(a_.clone()); a_ } } };
    }

    fn f_py_1002_1(&self, x_7074: f64) -> i64 {
        return i64f(m::round((self.g_S_6397.r().d[5].get() + ((self.g_S_6397.r().d[6].get() * (x_7074 - 28.0)) / 58.0))));
    }

    fn f_dkc_1013(&self) -> Arr<f64> {
        return self.f_R_959(&Arr::of(vec![76.0, 32.0, 56.0]), 0.2);
    }

    fn f_hull_1012(&self, rd_7153: &Arr<f64>, r1_7154: &Arr<f64>, r2_7155: &Arr<f64>, r3_7156: &Arr<f64>, W0_7157: &Arr<f64>, W1_7158: &Arr<f64>) {
        let l_g_DK_6504 = self.g_DK_6504.sl();
        let l_g_KL_6505 = self.g_KL_6505.sl();
        let l_g_FL_6506 = self.g_FL_6506.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7159: i64 = 0;
        let mut y_7160: i64 = 0;
        let mut o_7161: i64 = 0;
        let mut d_7162: i64 = 0;
        let mut k_7163: i64 = 0;
        let mut X_7164: f64 = f64::NAN;
        let mut f_7165: bool = false;
        let mut c_7166: Arr<f64> = <Arr<f64>>::u();
        let mut p_7167: f64 = f64::NAN;
        let mut y9_7168: i64 = 0;
        let mut sl_7169: f64 = f64::NAN;
        let mut gz_7170: f64 = f64::NAN;
        let mut ic_7171: Arr<f64> = <Arr<f64>>::u();
        let mut s_7172: f64 = f64::NAN;
        let mut ps_7173: Arr<f64> = <Arr<f64>>::u();
        let mut pw_7174: Arr<f64> = <Arr<f64>>::u();
        let mut g_7175: i64 = 0;
        let mut x_2_10199: i64 = 0;
        let mut x_3_10200: i64 = 0;
        let mut x_4_10201: f64 = f64::NAN;
        let mut o_3_10203: i64 = 0;
        let mut o_4_10204: f64 = f64::NAN;
        let mut y_3_10209: i64 = 0;
        gz_7170 = (self.g_S_6397.r().d[24].get() * 0.55);
        ic_7171 = self.f_R_959(&Arr::of(vec![200.0, 236.0, 244.0]), 0.2);
        ps_7173 = self.f_R_959(&Arr::of(vec![255.0, 140.0, 96.0]), 0.4);
        pw_7174 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![88.0, 32.0, 44.0]), f64::NAN), &Arr::of(vec![255.0, 224.0, 144.0]), self.f_clamp_936_2(((self.g_LMP_6405.get() * 2.4) - 0.5), 0.0, 1.0));
        g_7175 = 0;
        x_7159 = 66;;
        'l1: while (x_7159 < 87) {
            o_7161 = self.f_py_1002_0(x_7159);;
            self.f_vl_944_2((self.g_SX_6426.get() + (x_7159 as f64)), ((l_g_DK_6504.geti(x_7159) + o_7161) - (if (x_7159 > 72) { 1 } else { 0 })), 2, &r2_7155, f64::NAN);
            x_7159 = x_7159 + 1;
        }
        x_2_10199 = 0;;
        'l2: while (x_2_10199 < 87) {
            'c2: {
                o_3_10203 = self.f_py_1002_0(x_2_10199);;
                d_7162 = l_g_DK_6504.geti(x_2_10199);;
                k_7163 = l_g_KL_6505.geti(x_2_10199);;
                X_7164 = (self.g_SX_6426.get() + (x_2_10199 as f64));;
                if ((X_7164 < 0.0) || (X_7164 >= 128.0)) {
                    break 'c2;
                }
                y_7160 = d_7162;;
                'l3: while (y_7160 < k_7163) {
                    'c3: {
                        y9_7168 = (y_7160 + o_3_10203);;
                        if ((y9_7168 < 0) || (y9_7168 > 63)) {
                            break 'c3;
                        }
                        f_7165 = (x_2_10199 > l_g_FL_6506.geti(self.f_clamp_936_0(y_7160, 30, 59)));;
                        c_7166 = (if (y_7160 < (d_7162 + 1)) { W0_7157.clone() } else { (if (y_7160 == (d_7162 + 1)) { r1_7154.clone() } else { (if (y_7160 > 51) { r3_7156.clone() } else { (if f_7165 { (if (x_2_10199 > (self.f_k9x_1016(y_7160) - 3)) { r1_7154.clone() } else { self.f_mixf_1014(&rd_7153, &r1_7154) }) } else { (if (y_7160 > 48) { r2_7155.clone() } else { rd_7153.clone() }) }) }) }) });;
                        sl_7169 = ((x_2_10199 as f64) + (((y_7160 - 38) as f64) * 0.5));;
                        if ((y_7160 > (d_7162 + 1)) && (y_7160 < 52)) {
                            if ((sl_7169 > 47.0) && (sl_7169 < 53.0)) {
                                c_7166 = (if (y_7160 > 48) { W1_7158.clone() } else { W0_7157.clone() });;
                            } else {
                                if ((sl_7169 >= 54.0) && (sl_7169 < 56.0)) {
                                    c_7166 = (if (y_7160 > 48) { W1_7158.clone() } else { W0_7157.clone() });;
                                }
                            }
                        }
                        p_7167 = ((((y9_7168 * 128) as f64) + X_7164) * 3.0);;
                        if ((gz_7170 > 0.02) && (y_7160 > d_7162)) {
                            s_7172 = (gz_7170 * (if ((y_7160 as f64) < (((d_7162 + 2) as f64) + (5.0 * self.f_hsh_938_0(((x_2_10199 as f64) * 1.7))))) { 1.0 } else { (if (y_7160 > 50) { 0.6 } else { 0.22 }) }));;
                            l_g_fb_5.setf(p_7167, (c_7166.get(0) + ((ic_7171.get(0) - c_7166.get(0)) * s_7172)));;
                            l_g_fb_5.setf((p_7167 + 1.0), (c_7166.get(1) + ((ic_7171.get(1) - c_7166.get(1)) * s_7172)));;
                            l_g_fb_5.setf((p_7167 + 2.0), (c_7166.get(2) + ((ic_7171.get(2) - c_7166.get(2)) * s_7172)));;
                        } else {
                            l_g_fb_5.setf(p_7167, c_7166.get(0));;
                            l_g_fb_5.setf((p_7167 + 1.0), c_7166.get(1));;
                            l_g_fb_5.setf((p_7167 + 2.0), c_7166.get(2));;
                        }
                    }
                    y_7160 = y_7160 + 1;
                }
            }
            x_2_10199 = x_2_10199 + 1;
        }
        x_3_10200 = 0;;
        'l4: while (x_3_10200 < 8) {
            o_4_10204 = vg(&([5.0, 11.0, 17.0, 23.0, 29.0, 35.0, 40.0, 64.0]), x_3_10200);;
            if (x_3_10200 < 7) {
                self.f_rect_941_2((self.g_SX_6426.get() + o_4_10204), (43 + self.f_py_1002_1(o_4_10204)), 2, 1, &pw_7174, f64::NAN);
            }
            x_3_10200 = x_3_10200 + 1;
        }
        x_4_10201 = (self.g_SX_6426.get() + 73.0);;
        y_3_10209 = (40 + self.f_py_1002_0(73));;
        self.f_vl_944_2(x_4_10201, (y_3_10209 - 1), 5, &self.f_dkc_1013(), f64::NAN);
        self.f_hl_943_1((x_4_10201 - 1.0), y_3_10209, 3, &self.f_dkc_1013(), f64::NAN);
        self.f_hl_943_1((x_4_10201 - 2.0), (y_3_10209 + 3), 5, &self.f_dkc_1013(), f64::NAN);
        self.f_px_942_5((x_4_10201 - 2.0), (y_3_10209 + 2), &self.f_dkc_1013(), f64::NAN);
        self.f_px_942_5((x_4_10201 + 2.0), (y_3_10209 + 2), &self.f_dkc_1013(), f64::NAN);
    }

    fn f_B_1003_2(&self, x_7075: f64, y_7076: f64, w_7077: i64, h_7078: i64, c_7079: &Arr<f64>) {
        self.f_rect_941_6((self.g_OX_6507.get() + x_7075), ((self.g_OY_6508.get() as f64) + y_7076), w_7077, h_7078, &c_7079, f64::NAN);
    }

    fn f_rect_941_8(&self, x_6550: f64, y_6551: f64, w_6552: f64, h_6553: i64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = i64f(m::floor(y_6551));
        x1_6558 = ((x0_6556 + i64f(m::ceil(w_6552))) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_B_1003_3(&self, x_7075: f64, y_7076: f64, w_7077: f64, h_7078: i64, c_7079: &Arr<f64>) {
        self.f_rect_941_8((self.g_OX_6507.get() + x_7075), ((self.g_OY_6508.get() as f64) + y_7076), w_7077, h_7078, &c_7079, f64::NAN);
    }

    fn f_load_1005(&self) {
        let l_g_DK_6504 = self.g_DK_6504.sl();
        let mut i_7089: i64 = 0;
        let mut j_7090: i64 = 0;
        let mut e_7091: [f64; 4] = <[f64; 4]>::u();
        let mut h_7092: f64 = f64::NAN;
        let mut c_7093: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7094: Arr<f64> = <Arr<f64>>::u();
        let mut g_7095: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7096: Arr<f64> = <Arr<f64>>::u();
        let mut q_7097: f64 = f64::NAN;
        let mut k_7098: f64 = f64::NAN;
        let mut l_7099: i64 = 0;
        let mut j_3_10183: i64 = 0;
        let mut j_4_10184: i64 = 0;
        let mut j_5_10185: i64 = 0;
        let mut h_2_10186: i64 = 0;
        let mut h_4_10188: i64 = 0;
        c_7093 = self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15);
        c2_7094 = self.f_R_959(&Arr::of(vec![200.0, 216.0, 240.0]), 0.15);
        g_7095 = self.f_R_959(&Arr::of(vec![220.0, 246.0, 252.0]), 0.2);
        g2_7096 = self.f_R_959(&Arr::of(vec![160.0, 220.0, 236.0]), 0.2);
        q_7097 = self.g_S_6397.r().d[23].get();
        k_7098 = self.g_S_6397.r().d[24].get();
        if (((q_7097 < 0.03) && (k_7098 < 0.03)) && (self.g_S_6397.r().d[25].get() < 0.03)) {
            return;
        }
        i_7089 = 0;;
        'l1: while (i_7089 < 9) {
            e_7091 = self.g_TOPS_6512.get(i_7089);;
            self.g_OY_6508.set(self.f_py_1002_1((e_7091[0] + (e_7091[2] / 2.0))));;
            if (q_7097 > 0.03) {
                j_7090 = 0;;
                'l2: while ((j_7090 as f64) < e_7091[2]) {
                    h_7092 = ((q_7097 * (3.0 + (1.4 * self.f_n1_949_1((((j_7090 as f64) / 3.0) + ((i_7089 * 9) as f64)), 5)))) * (if ((j_7090 == 0) || ((j_7090 as f64) == (e_7091[2] - 1.0))) { 0.6 } else { 1.0 }));;
                    if ((i_7089 == 7) && (j_7090 > 17)) {
                        h_7092 = (h_7092 * self.g_SLD_6514.get());;
                    }
                    h_2_10186 = i64f(m::round(h_7092));;
                    if (h_2_10186 > 0) {
                        self.f_B_1003_2((e_7091[0] + (j_7090 as f64)), (e_7091[1] - (h_2_10186 as f64)), 1, h_2_10186, &c_7093);
                        if (h_2_10186 > 1) {
                            self.f_B_1003_2((e_7091[0] + (j_7090 as f64)), (e_7091[1] - 1.0), 1, 1, &c2_7094);
                        }
                    }
                    j_7090 = j_7090 + 1;
                }
            }
            if (self.g_S_6397.r().d[25].get() > 0.03) {
                j_3_10183 = 0;;
                'l3: while ((j_3_10183 as f64) < e_7091[2]) {
                    if (self.f_hsh_938_0((((j_3_10183 as f64) * 3.3) + ((i_7089 * 7) as f64))) < (self.g_S_6397.r().d[25].get() * 0.7)) {
                        self.f_B_1003_2((e_7091[0] + (j_3_10183 as f64)), ((e_7091[1] - 1.0) - ((if (self.f_hsh_938_1(((j_3_10183 * 7) + i_7089)) < (self.g_S_6397.r().d[25].get() * 0.35)) { 1 } else { 0 }) as f64)), 1, (1 + (if (self.f_hsh_938_1(((j_3_10183 * 7) + i_7089)) < (self.g_S_6397.r().d[25].get() * 0.35)) { 1 } else { 0 })), &c_7093);
                    }
                    j_3_10183 = j_3_10183 + 1;
                }
            }
            if (k_7098 > 0.03) {
                self.f_B_1003_3(e_7091[0], e_7091[1], e_7091[2], 1, &(if (k_7098 > 0.5) { g_7095.clone() } else { self.f_mix_939(&g2_7096, &g_7095, k_7098) }));
                j_4_10184 = 0;;
                'l4: while ((j_4_10184 as f64) < e_7091[2]) {
                    l_7099 = i64f(m::round((k_7098 * ((self.f_hsh_938_0((((i_7089 * 11) as f64) + ((j_4_10184 as f64) * 2.7))) * 5.0) - 1.0))));;
                    if ((l_7099 > 0) && ((j_4_10184 % 2) == 0)) {
                        self.f_B_1003_2((e_7091[0] + (j_4_10184 as f64)), (e_7091[1] + 1.0), 1, l_7099, &(if ((j_4_10184 % 4) != 0) { g_7095.clone() } else { g2_7096.clone() }));
                    }
                    j_4_10184 = j_4_10184 + 1;
                }
            }
            i_7089 = i_7089 + 1;
        }
        if ((q_7097 > 0.05) || (self.g_S_6397.r().d[25].get() > 0.3)) {
            j_5_10185 = 58;;
            'l5: while (j_5_10185 < 86) {
                h_4_10188 = i64f(m::round(m::max((q_7097 * (1.6 + self.f_n1_949_1(((j_5_10185 as f64) / 4.0), 6))), self.g_S_6397.r().d[25].get())));;
                if (h_4_10188 > 0) {
                    self.f_vl_944_2((self.g_SX_6426.get() + (j_5_10185 as f64)), ((l_g_DK_6504.geti(j_5_10185) + self.f_py_1002_0(j_5_10185)) - h_4_10188), h_4_10188, &c_7093, f64::NAN);
                }
                j_5_10185 = j_5_10185 + 1;
            }
        }
    }

    fn f_slide_1006(&self) {
        let mut u_7101: f64 = f64::NAN;
        let mut c_7102: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_10190: i64 = 0;
        self.g_SLD_6514.set(1.0);;
        if (self.g_S_6397.r().d[23].get() < 0.7) {
            return;
        }
        u_7101 = (self.f_wrap_951_2(self.g_t_6398.get(), 13) - 7.0);;
        if (u_7101 < 0.0) {
            return;
        }
        self.g_SLD_6514.set(self.f_clamp_936_1(((u_7101 - 1.4) / 4.0), 0, 1));;
        if (u_7101 < 1.1) {
            c_7102 = self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15);;
            self.g_OY_6508.set(self.f_py_1002_0(60));;
            self.f_B_1003_2((57.0 + (u_7101 * 2.0)), (10.0 + ((u_7101 * u_7101) * 24.0)), 11, 2, &c_7102);
            self.f_B_1003_2((59.0 + (u_7101 * 2.0)), (8.0 + ((u_7101 * u_7101) * 22.0)), 6, 2, &c_7102);
        } else {
            if (u_7101 < 2.2) {
                u_7101 = (u_7101 - 1.1);;
                c_2_10190 = 0;;
                'l1: while (c_2_10190 < 9) {
                    self.f_rect_941_6(((self.g_SX_6426.get() + 67.0) + (((c_2_10190 - 3) as f64) * (1.0 + (u_7101 * 1.6)))), ((((34 + self.f_py_1002_0(66)) as f64) - ((5.0 * m::sin((m::min(1.0, u_7101) * 3.141592653589793))) * self.f_hsh_938_1((c_2_10190 * 3)))) + ((u_7101 * u_7101) * 3.0)), 2, 1, &self.f_R_959(&Arr::of(vec![255.0, 255.0, 255.0]), 0.15), f64::NAN);
                    c_2_10190 = c_2_10190 + 1;
                }
            }
        }
    }

    fn f_ship_1008(&self) {
        let mut i_7108: i64 = 0;
        let mut L_7112: f64 = f64::NAN;
        let mut W0_7113: Arr<f64> = <Arr<f64>>::u();
        let mut W1_7114: Arr<f64> = <Arr<f64>>::u();
        let mut W2_7115: Arr<f64> = <Arr<f64>>::u();
        let mut W3c_7116: Arr<f64> = <Arr<f64>>::u();
        let mut wi_7117: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7118: Arr<f64> = <Arr<f64>>::u();
        let mut yl_7119: Arr<f64> = <Arr<f64>>::u();
        let mut y2_7120: Arr<f64> = <Arr<f64>>::u();
        let mut rd_7121: Arr<f64> = <Arr<f64>>::u();
        let mut r1_7122: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7123: Arr<f64> = <Arr<f64>>::u();
        let mut r3_7124: Arr<f64> = <Arr<f64>>::u();
        let mut dk0_7125: Arr<f64> = <Arr<f64>>::u();
        let mut k_7127: Arr<f64> = <Arr<f64>>::u();
        let mut Lw_7128: f64 = f64::NAN;
        let mut sd_7129: i64 = 0;
        let mut wr_7134: f64 = f64::NAN;
        let mut i_2_10192: i64 = 0;
        L_7112 = self.f_clamp_936_2(self.g_LMP_6405.get(), 0.0, 1.0);
        sd_7129 = (if ((self.g_N_6396.get() > 0.5) || (self.g_U_6395.get() > 0.5)) { 1 } else { 0 });
        self.g_OX_6507.set(self.g_SX_6426.get());;
        wr_7134 = self.f_clamp_936_2(self.g_wet_6419.get(), 0.0, 1.0);;
        W0_7113 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![251.0, 252.0, 255.0]), 0.3), &self.g_WCL_6415.get(), (0.55 * self.g_WCL_6415.r().get(3)));;
        W1_7114 = self.f_R_959(&Arr::of(vec![226.0, 233.0, 244.0]), 0.3);;
        W2_7115 = self.f_R_959(&Arr::of(vec![184.0, 198.0, 220.0]), 0.3);;
        W3c_7116 = self.f_R_959(&Arr::of(vec![140.0, 156.0, 188.0]), 0.2);;
        Lw_7128 = self.f_clamp_936_2(((L_7112 * 2.4) - 0.5), 0.0, 1.0);; wi_7117 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![60.0, 108.0, 152.0]), f64::NAN), &Arr::of(vec![255.0, 214.0, 124.0]), Lw_7128);;
        gl_7118 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![40.0, 88.0, 128.0]), f64::NAN), &Arr::of(vec![255.0, 228.0, 156.0]), (Lw_7128 * 0.9));;
        yl_7119 = self.f_R_959(&Arr::of(vec![255.0, 196.0, 44.0]), 0.35);;
        y2_7120 = self.f_R_959(&Arr::of(vec![208.0, 140.0, 28.0]), 0.35);;
        rd_7121 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![228.0, 60.0, 44.0]), 0.3), &self.f_R_959(&Arr::of(vec![184.0, 44.0, 48.0]), 0.3), (wr_7134 * 0.4));;
        r1_7122 = self.f_mix_939(&self.f_R_959(&Arr::of(vec![255.0, 106.0, 72.0]), 0.35), &self.g_WCL_6415.get(), (0.45 * self.g_WCL_6415.r().get(3)));;
        r2_7123 = self.f_R_959(&Arr::of(vec![180.0, 40.0, 52.0]), 0.3);;
        r3_7124 = self.f_R_959(&Arr::of(vec![116.0, 28.0, 56.0]), 0.25);;
        dk0_7125 = self.f_R_959(&Arr::of(vec![92.0, 72.0, 104.0]), 0.2);;
        self.g_OY_6508.set(self.f_py_1002_0(34));;
        self.f_smoke_1004((self.g_SX_6426.get() + 34.0), (19 + self.g_OY_6508.get()));
        self.f_B_1003_0(28, 33, 12, 8, &W1_7114);
        self.f_B_1003_0(28, 33, 12, 1, &W0_7113);
        self.f_B_1003_0(37, 34, 3, 7, &W2_7115);
        self.f_B_1003_0(30, 36, 2, 2, &wi_7117);
        self.f_B_1003_0(34, 36, 2, 2, &wi_7117);
        self.f_B_1003_0(31, 21, 7, 12, &rd_7121);
        self.f_B_1003_0(36, 21, 2, 12, &r1_7122);
        self.f_B_1003_0(31, 25, 7, 3, &W0_7113);
        self.f_B_1003_0(31, 21, 7, 2, &dk0_7125);
        self.f_B_1003_0(32, 20, 5, 1, &dk0_7125);
        self.g_OY_6508.set(self.f_py_1002_0(14));;
        self.f_B_1003_0(9, 35, 9, 6, &self.f_R_959(&Arr::of(vec![40.0, 160.0, 164.0]), 0.3));
        self.f_B_1003_0(9, 35, 9, 1, &self.f_R_959(&Arr::of(vec![100.0, 204.0, 196.0]), 0.3));
        self.f_B_1003_0(11, 36, 1, 5, &self.f_R_959(&Arr::of(vec![28.0, 124.0, 140.0]), 0.3));
        self.f_B_1003_0(14, 36, 1, 5, &self.f_R_959(&Arr::of(vec![28.0, 124.0, 140.0]), 0.3));
        self.f_B_1003_0(17, 36, 1, 5, &self.f_R_959(&Arr::of(vec![28.0, 124.0, 140.0]), 0.3));
        self.f_B_1003_0(2, 38, 1, 3, &W2_7115);
        self.f_B_1003_0(5, 38, 1, 3, &W2_7115);
        self.f_B_1003_0(1, 37, 7, 1, &W1_7114);
        self.f_crane_1009(&yl_7119, &y2_7120, &wi_7117);
        self.g_OY_6508.set(self.f_py_1002_0(54));;
        k_7127 = self.f_mix_939(&self.f_mix_939(&W1_7114, &W0_7113, ((self.g_D_6394.get() * self.g_SUN_6408.get()) * 0.5)), &W3c_7116, (((0.42 * self.g_U_6395.get()) + (0.3 * self.g_N_6396.get())) + ((0.12 * (1.0 - self.g_SUN_6408.get())) * self.g_D_6394.get())));;
        self.f_B_1003_0(39, 26, 29, 12, &k_7127);
        self.f_B_1003_0(63, 26, 5, 12, &(if (sd_7129 != 0) { W0_7113.clone() } else { W2_7115.clone() }));
        self.f_B_1003_0(39, 26, 29, 1, &W0_7113);
        self.f_B_1003_0(39, 31, 24, 1, &W2_7115);
        i_7108 = 0;;
        'l1: while (i_7108 < 6) {
            self.f_B_1003_0((41 + (i_7108 * 4)), 28, 2, 2, &wi_7117);
            self.f_B_1003_0((41 + (i_7108 * 4)), 33, 2, 2, &(if (self.f_hsh_938_1(((i_7108 * 3) + 1)) > 0.3) { wi_7117.clone() } else { self.f_mix_939(&wi_7117, &W3c_7116, 0.7) }));
            i_7108 = i_7108 + 1;
        }
        self.f_B_1003_0(64, 28, 1, 2, &wi_7117);
        self.f_B_1003_0(66, 28, 1, 2, &wi_7117);
        self.f_B_1003_0(64, 33, 1, 2, &wi_7117);
        self.f_B_1003_0(66, 33, 1, 2, &wi_7117);
        self.f_B_1003_0(41, 19, 25, 7, &k_7127);
        self.f_B_1003_0(61, 19, 5, 7, &(if (sd_7129 != 0) { W0_7113.clone() } else { W2_7115.clone() }));
        self.f_B_1003_0(41, 25, 25, 1, &W3c_7116);
        self.f_B_1003_0(55, 21, 2, 2, &wi_7117);
        self.f_B_1003_0(58, 21, 2, 2, &wi_7117);
        self.f_B_1003_0(62, 21, 1, 2, &wi_7117);
        self.f_B_1003_0(64, 21, 1, 2, &wi_7117);
        self.f_B_1003_0(42, 21, 10, 3, &self.f_R_959(&Arr::of(vec![255.0, 140.0, 48.0]), 0.4));
        self.f_B_1003_0(43, 24, 8, 1, &self.f_R_959(&Arr::of(vec![200.0, 92.0, 48.0]), 0.3));
        self.f_B_1003_0(44, 20, 6, 1, &self.f_R_959(&Arr::of(vec![255.0, 176.0, 88.0]), 0.4));
        self.f_B_1003_0(42, 20, 1, 5, &W3c_7116);
        self.f_B_1003_0(51, 20, 1, 5, &W3c_7116);
        self.f_B_1003_0(38, 11, 31, 8, &k_7127);
        self.f_B_1003_0(63, 11, 6, 8, &(if (sd_7129 != 0) { W0_7113.clone() } else { W2_7115.clone() }));
        self.f_B_1003_0(38, 11, 31, 1, &W0_7113);
        self.f_B_1003_0(39, 13, 29, 3, &gl_7118);
        i_2_10192 = 0;;
        'l2: while (i_2_10192 < 5) {
            self.f_B_1003_0((43 + (i_2_10192 * 5)), 13, 1, 3, &k_7127);
            i_2_10192 = i_2_10192 + 1;
        }
        self.f_B_1003_0(66, 13, 1, 3, &W2_7115);
        self.f_B_1003_0(38, 18, 31, 1, &W3c_7116);
        if (self.g_D_6394.get() > 0.3) {
            self.f_B_1003_0(44, 13, 2, 1, &self.f_mix_939(&gl_7118, &Arr::of(vec![180.0, 228.0, 248.0]), (0.6 * self.g_D_6394.get())));
            self.f_B_1003_0(54, 13, 2, 1, &self.f_mix_939(&gl_7118, &Arr::of(vec![180.0, 228.0, 248.0]), (0.6 * self.g_D_6394.get())));
        }
        self.f_mast_1010(&W0_7113, &W1_7114, &W2_7115, &yl_7119);
        self.f_hull_1012(&rd_7121, &r1_7122, &r2_7123, &r3_7124, &W0_7113, &W1_7114);
        self.f_load_1005();
        self.f_slide_1006();
        if (L_7112 > 0.2) {
            self.g_OY_6508.set(self.f_py_1002_0(54));;
            self.f_glow_947_1((self.g_SX_6426.get() + 53.0), (16 + self.g_OY_6508.get()), 15, &Arr::of(vec![255.0, 180.0, 88.0]), ((0.24 * L_7112) * (1.0 - (self.g_D_6394.get() * 0.6))));
            self.f_glow_947_1((self.g_SX_6426.get() + 50.0), (33 + self.g_OY_6508.get()), 12, &Arr::of(vec![255.0, 156.0, 72.0]), ((0.2 * L_7112) * (1.0 - (self.g_D_6394.get() * 0.6))));
        }
    }

    fn f_bigSlab_997(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut B_7035: f64 = f64::NAN;
        let mut m_7036: i64 = 0;
        let mut R0_7037: f64 = f64::NAN;
        let mut L_7038: f64 = f64::NAN;
        let mut u_7039: f64 = f64::NAN;
        let mut i_7040: i64 = 0;
        let mut u_2_10151: f64 = f64::NAN;
        B_7035 = (self.g_S_6397.r().d[1].get() + 77.0);
        i_7040 = 0;;
        'l1: while (i_7040 < 2) {
            'c1: {
                m_7036 = ((i64f(m::floor((B_7035 / 34.0))) + 1) - i_7040);;
                R0_7037 = self.f_rams_993(m_7036);;
                L_7038 = (self.f_rams_993((m_7036 + 1)) - R0_7037);;
                u_7039 = (B_7035 - (R0_7037 - (L_7038 * 0.12)));;
                if ((u_7039 < 0.0) || (u_7039 > 30.0)) {
                    break 'c1;
                }
                u_2_10151 = (u_7039 / 30.0);;
                self.f_slab_995((60.0 + (((R0_7037 + 6.0) - self.g_CAM_6425.get()) * l_g_RR_6436.get(54))), 55, 19, (11.0 * m::pow(m::sin((m::pow(u_2_10151, 0.6) * 3.141592653589793)), 0.8)), ((m_7036 as f64) * 3.1), 1, &self.g_ICE_6480.get().concat(&(Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_ICE_6480.r().get(6), &self.g_WTR_6481.r().get(1), 0.4)]))));
            }
            i_7040 = i_7040 + 1;
        }
    }

    fn f_hl_943_5(&self, x_6571: f64, y_6572: f64, w_6573: f64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941_8(x_6571, y_6572, w_6573, 1, &c_6574, a_6575);
    }

    fn f_foam_1018(&self) {
        let mut i_7188: i64 = 0;
        let mut b_7189: f64 = f64::NAN;
        let mut q_7190: f64 = f64::NAN;
        let mut x_7191: f64 = f64::NAN;
        let mut y_7192: f64 = f64::NAN;
        let mut c_7193: Arr<f64> = <Arr<f64>>::u();
        let mut a_7194: f64 = f64::NAN;
        let mut n_7195: f64 = f64::NAN;
        let mut i_2_10225: i64 = 0;
        let mut i_3_10226: i64 = 0;
        let mut i_4_10227: i64 = 0;
        let mut q_3_10229: i64 = 0;
        let mut x_3_10231: f64 = f64::NAN;
        let mut x_4_10232: f64 = f64::NAN;
        let mut y_3_10234: i64 = 0;
        c_7193 = self.f_mix_939(&self.f_mix_939(&Arr::of(vec![255.0, 255.0, 255.0]), &self.g_SK_6402.r().get(2), 0.25), &self.f_A_958(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN), 0.5);
        a_7194 = self.f_clamp_936_2(self.g_S_6397.r().d[8].get(), 0.0, 1.0);
        n_7195 = (self.g_S_6397.r().d[3].get() / 14.0);
        i_7188 = 0;;
        'l1: while (i_7188 < 9) {
            q_7190 = self.f_wrap_951_2(((self.g_t_6398.get() * (0.5 + (0.3 * self.f_hsh_938_1((i_7188 * 3))))) + self.f_hsh_938_1((i_7188 * 7))), 1);;
            x_7191 = ((self.g_SX_6426.get() - 1.0) - (q_7190 * 26.0));;
            y_7192 = (((50 + ((i_7188 * 5) % 6)) as f64) + q_7190);;
            self.f_hl_943_5(x_7191, y_7192, (2.0 + (5.0 * m::sin((q_7190 * 3.141592653589793)))), &c_7193, ((0.75 * (1.0 - q_7190)) * m::min(1.0, n_7195)));
            i_7188 = i_7188 + 1;
        }
        i_2_10225 = 0;;
        'l2: while (i_2_10225 < 6) {
            x_3_10231 = (((self.g_SX_6426.get() + 4.0) + ((i_2_10225 * 12) as f64)) - self.f_wrap_951_2((self.g_t_6398.get() * self.g_S_6397.r().d[3].get()), 12));;
            self.f_hl_943_3(x_3_10231, 56, (3.0 + (3.0 * self.f_hsh_938_1((i_2_10225 * 3)))), &c_7193, 0.35);
            i_2_10225 = i_2_10225 + 1;
        }
        if (a_7194 > 0.04) {
            y_3_10234 = (i64f(m::floor((self.g_S_6397.r().d[1].get() / 34.0))) * 7);;
            i_3_10226 = 0;;
            'l3: while (i_3_10226 < 6) {
                b_7189 = (((4.0 + (6.0 * self.f_hsh_938_0((((i_3_10226 as f64) * 3.7) + (y_3_10234 as f64))))) * (1.1 - ((i_3_10226 as f64) * 0.13))) * a_7194);;
                q_3_10229 = 0;;
                'l4: while ((q_3_10229 as f64) < b_7189) {
                    x_4_10232 = ((((self.g_SX_6426.get() + 77.0) - 9.0) + ((i_3_10226 as f64) * 3.2)) + ((0.3 + (0.16 * (i_3_10226 as f64))) * (q_3_10229 as f64)));;
                    self.f_hl_943_0(i64f(m::round((x_4_10232 - ((1.0 - ((q_3_10229 as f64) / b_7189)) * 3.0)))), i64f(m::round((((56 - q_3_10229) as f64) + ((1.0 - a_7194) * 3.0)))), 1.max(i64f(m::round(((1.0 - ((q_3_10229 as f64) / b_7189)) * 6.2)))), &(if (((q_3_10229 as f64) < (b_7189 * 0.35)) && ((i32i(i_3_10226) & i32i(1)) != 0)) { self.f_mix_939(&c_7193, &self.g_ICE_6480.r().get(5), 0.35) } else { c_7193.clone() }), f64::NAN);
                    q_3_10229 = q_3_10229 + 1;
                }
                i_3_10226 = i_3_10226 + 1;
            }
            if (a_7194 < 0.95) {
                i_4_10227 = 0;;
                'l5: while (i_4_10227 < 6) {
                    self.f_rect_941_6(((((self.g_SX_6426.get() + 77.0) - 8.0) + ((i_4_10227 * 3) as f64)) + ((((i_4_10227 - 2) * 5) as f64) * (1.0 - a_7194))), (((44.0 + ((9.0 * (1.0 - a_7194)) * (1.0 - a_7194))) - (3.0 * self.f_hsh_938_1(((i_4_10227 * 3) + y_3_10234)))) + 3.0), 1, 1, &c_7193, (a_7194 * 1.4));
                    i_4_10227 = i_4_10227 + 1;
                }
            }
        }
    }

    fn f_scuppers_1017(&self) {
        let l_g_DK_6504 = self.g_DK_6504.sl();
        let mut i_7181: i64 = 0;
        let mut j_7182: i64 = 0;
        let mut q_7183: f64 = f64::NAN;
        let mut a_7184: f64 = f64::NAN;
        let mut c_7185: Arr<f64> = <Arr<f64>>::u();
        let mut x_7186: f64 = f64::NAN;
        let mut y_7187: i64 = 0;
        let mut i_2_10216: i64 = 0;
        let mut x_3_10218: f64 = f64::NAN;
        let mut j_3_10221: i64 = 0;
        let mut q_3_10223: f64 = f64::NAN;
        let mut q_4_10224: f64 = f64::NAN;
        a_7184 = self.f_clamp_936_1(((self.g_wet_6419.get() * 0.4) + (self.g_fld_6421.get() * 0.7)), 0, 1);
        c_7185 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (a_7184 < 0.05) {
            return;
        }
        i_7181 = 0;;
        'l1: while (i_7181 < 9) {
            'c1: {
                if (self.f_hsh_938_0((((i_7181 as f64) * 3.3) + 1.0)) > a_7184) {
                    break 'c1;
                }
                x_7186 = (Arr::<f64>::of(vec![38.0, 60.0, 26.0, 8.0, 68.0, 17.0, 31.0, 54.0, 2.0])).get(i_7181);;
                y_7187 = ((l_g_DK_6504.getif(x_7186) + 2) + self.f_py_1002_1(x_7186));;
                j_7182 = 0;;
                'l2: while (j_7182 < 5) {
                    q_7183 = self.f_wrap_951_2((((self.g_t_6398.get() * 1.6) + ((i_7181 as f64) * 0.31)) + ((j_7182 as f64) / 5.0)), 1);;
                    self.f_rect_941_6(((self.g_SX_6426.get() + x_7186) + ((q_7183 * 2.0) * self.g_fld_6421.get())), ((y_7187 as f64) + ((q_7183 * q_7183) * 13.0)), 1, (2 + (i32i(j_7182) & i32i(1))), &c_7185, 0.75);
                    j_7182 = j_7182 + 1;
                }
                if (self.g_fld_6421.get() > 0.4) {
                    q_3_10223 = self.f_wrap_951_2(((self.g_t_6398.get() * 2.0) + ((i_7181 as f64) * 0.3)), 1);;
                    self.f_hl_943_3(((self.g_SX_6426.get() + x_7186) - (q_3_10223 * 2.0)), 56, (3.0 + (q_3_10223 * 4.0)), &c_7185, (0.8 * (1.0 - q_3_10223)));
                }
            }
            i_7181 = i_7181 + 1;
        }
        if (self.g_fld_6421.get() > 0.1) {
            i_2_10216 = 0;;
            'l3: while (i_2_10216 < 4) {
                j_3_10221 = 0;;
                'l4: while (j_3_10221 < 3) {
                    q_4_10224 = self.f_wrap_951_2((((self.g_t_6398.get() * 1.8) + ((i_2_10216 as f64) * 0.4)) + ((j_3_10221 as f64) / 3.0)), 1);;
                    x_3_10218 = vg(&([40.0, 48.0, 58.0, 67.0]), i_2_10216);;
                    if (self.f_hsh_938_1((i_2_10216 + 5)) < self.g_fld_6421.get()) {
                        self.f_vl_944_3((self.g_SX_6426.get() + x_3_10218), (((19 + self.f_py_1002_0(54)) as f64) + ((q_4_10224 * q_4_10224) * 7.0)), 2, &c_7185, 0.8);
                    }
                    j_3_10221 = j_3_10221 + 1;
                }
                i_2_10216 = i_2_10216 + 1;
            }
        }
    }

    fn f_pool_1020(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_7200: f64 = f64::NAN;
        let mut x_7201: f64 = f64::NAN;
        let mut y_7202: i64 = 0;
        let mut q_7203: f64 = f64::NAN;
        let mut p_7204: f64 = f64::NAN;
        let mut X_7205: f64 = f64::NAN;
        let mut d_7206: f64 = f64::NAN;
        let mut q_2_10237: f64 = f64::NAN;
        n_7200 = (self.f_clamp_936_2(self.g_LMP_6405.get(), 0.0, 1.0) * (1.0 - (0.85 * self.g_D_6394.get())));
        X_7205 = (self.g_SX_6426.get() + 44.0);
        if (n_7200 < 0.05) {
            return;
        }
        y_7202 = 55;;
        'l1: while (y_7202 < 64) {
            x_7201 = m::max(0.0, (X_7205 - 50.0));;
            'l2: while ((x_7201 < (X_7205 + 50.0)) && (x_7201 < 128.0)) {
                'c2: {
                    q_7203 = ((x_7201 - X_7205) / 50.0);;
                    d_7206 = (((y_7202 - 54) as f64) / 11.0);;
                    q_2_10237 = ((1.0 - (q_7203 * q_7203)) - (d_7206 * d_7206));;
                    if (q_2_10237 <= 0.0) {
                        break 'c2;
                    }
                    q_2_10237 = (q_2_10237 * (0.42 * n_7200));;
                    p_7204 = ((((y_7202 * 128) as f64) + x_7201) * 3.0);;
                    l_g_fb_5.setf(p_7204, m::min(255.0, ((l_g_fb_5.getif(p_7204) as f64) + (170.0 * q_2_10237))));;
                    l_g_fb_5.setf((p_7204 + 1.0), m::min(255.0, ((l_g_fb_5.getif((p_7204 + 1.0)) as f64) + (105.0 * q_2_10237))));;
                    l_g_fb_5.setf((p_7204 + 2.0), m::min(255.0, ((l_g_fb_5.getif((p_7204 + 2.0)) as f64) + (24.0 * q_2_10237))));;
                }
                x_7201 = x_7201 + 1.0;
            }
            y_7202 = y_7202 + 1;
        }
    }

    fn f_snakes_999(&self) {
        let l_g_STX_6525 = self.g_STX_6525.sl();
        let mut a_7052: f64 = f64::NAN;
        let mut i_7053: i64 = 0;
        let mut x_7054: i64 = 0;
        let mut y_7055: f64 = f64::NAN;
        let mut q_7056: f64 = f64::NAN;
        let mut u_7057: f64 = f64::NAN;
        let mut n_7058: i64 = 0;
        let mut x0_7059: i64 = 0;
        let mut l_7060: f64 = f64::NAN;
        let mut w_7061: f64 = f64::NAN;
        let mut c_7062: Arr<f64> = <Arr<f64>>::u();
        let mut s_7063: Arr<f64> = <Arr<f64>>::u();
        let mut g_7064: i64 = 0;
        let mut q_2_10162: f64 = f64::NAN;
        let mut w_2_10171: i64 = 0;
        a_7052 = m::max(self.g_w1_6400.r().d[3].get(), (self.g_w1_6400.r().d[10].get() * 0.8));
        c_7062 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75), &self.g_WCL_6415.get(), (0.4 * self.g_WCL_6415.r().get(3)));
        s_7063 = self.f_mix_939(&self.g_ICE_6480.r().get(2), &self.g_SK_6402.r().get(1), 0.3);
        if (a_7052 < 0.03) {
            return;
        }
        i_7053 = 0;;
        'l1: while (i_7053 < 9) {
            q_7056 = ((0.16 + (0.05 * self.f_hsh_938_1((i_7053 * 3)))) + (0.012 * (i_7053 as f64)));;
            q_2_10162 = ((self.g_t_6398.get() * q_7056) + self.f_hsh_938_0(((i_7053 as f64) * 5.7)));;
            n_7058 = i64f(m::floor(q_2_10162));;
            q_2_10162 = (q_2_10162 - (n_7058 as f64));;
            y_7055 = (41.0 + ((i_7053 as f64) * 2.5));;
            l_7060 = (34.0 + (40.0 * self.f_hsh_938_1((i_7053 + (n_7058 * 3)))));;
            x0_7059 = i64f(m::round((((128 + 6) as f64) - (q_2_10162 * ((128.0 + l_7060) + 12.0)))));;
            x_7054 = 0.max(x0_7059);;
            'l2: while (((x_7054 as f64) < ((x0_7059 as f64) + l_7060)) && (x_7054 < 128)) {
                'c2: {
                    u_7057 = (((x_7054 - x0_7059) as f64) / l_7060);;
                    g_7064 = i64f(m::round(((y_7055 + (2.2 * m::sin(((((x_7054 as f64) + (self.g_t_6398.get() * 9.0)) / 11.0) + (i_7053 as f64))))) + (0.8 * m::sin((((x_7054 as f64) / 4.1) + (i_7053 as f64)))))));;
                    w_7061 = (m::sin((u_7057 * 3.141592653589793)) * (1.6 + (2.8 * self.f_n1_949_1(((((x_7054 as f64) + (self.g_t_6398.get() * 20.0)) / 6.0) + 50.0), i_7053))));;
                    if (w_7061 < 0.7) {
                        break 'c2;
                    }
                    w_2_10171 = i64f(m::round(w_7061));;
                    if (((g_7064 < 56) && ((x_7054 as f64) > (self.g_SX_6426.get() - 2.0))) && ((x_7054 as f64) < ((self.g_SX_6426.get() + (l_g_STX_6525.geti(self.f_clamp_936_0((g_7064 - 5), 0, 63)) as f64)) + 4.0))) {
                        break 'c2;
                    }
                    self.f_vl_944_0(x_7054, ((g_7064 - w_2_10171) + 1), w_2_10171, &c_7062, (0.8 * a_7052));
                    self.f_px_942_2(x_7054, (g_7064 + 1), &s_7063, (0.5 * a_7052));
                }
                x_7054 = x_7054 + 1;
            }
            i_7053 = i_7053 + 1;
        }
    }

    fn f_glitter_1024(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut a_7243: f64 = f64::NAN;
        let mut i_7244: i64 = 0;
        let mut X_7245: f64 = f64::NAN;
        let mut y_7246: i64 = 0;
        let mut x_7247: i64 = 0;
        let mut q_7248: f64 = f64::NAN;
        let mut q_2_10268: f64 = f64::NAN;
        a_7243 = (self.g_w1_6400.r().d[0].get() * ((self.g_D_6394.get() + (0.5 * self.g_U_6395.get())) + (0.5 * self.g_N_6396.get())));
        if (a_7243 < 0.05) {
            return;
        }
        i_7244 = 0;;
        'l1: while (i_7244 < 26) {
            'c1: {
                y_7246 = (40 + ((i_7244 * 11) % 23));;
                X_7245 = (((i_7244 * 46) as f64) + (30.0 * self.f_hsh_938_0(((i_7244 as f64) * 3.3))));;
                x_7247 = i64f(m::round((60.0 + ((self.f_wrap_951_2(((X_7245 - self.g_CAM_6425.get()) + 600.0), 1200) - 600.0) * l_g_RR_6436.get(y_7246)))));;
                if (((x_7247 < 1) || (x_7247 > 126)) || (((y_7246 < 57) && ((x_7247 as f64) > (self.g_SX_6426.get() - 2.0))) && ((x_7247 as f64) < (self.g_SX_6426.get() + 84.0)))) {
                    break 'c1;
                }
                q_7248 = m::sin(((self.g_t_6398.get() * 1.3) + ((i_7244 as f64) * 2.4)));;
                if (q_7248 > 0.3) {
                    q_2_10268 = (((q_7248 - 0.3) / 0.7) * a_7243);;
                    self.f_px_942_0(x_7247, y_7246, [255.0, 255.0, 255.0], q_2_10268);
                    self.f_px_942_0((x_7247 - 1), y_7246, [255.0, 255.0, 255.0], (q_2_10268 * 0.4));
                    self.f_px_942_0((x_7247 + 1), y_7246, [255.0, 255.0, 255.0], (q_2_10268 * 0.4));
                    self.f_px_942_0(x_7247, (y_7246 - 1), [255.0, 255.0, 255.0], (q_2_10268 * 0.4));
                }
            }
            i_7244 = i_7244 + 1;
        }
    }

    fn f_blizzard_1023(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7234: f64 = f64::NAN;
        let mut x_7235: i64 = 0;
        let mut y_7236: i64 = 0;
        let mut k_7237: f64 = f64::NAN;
        let mut p_7238: i64 = 0;
        let mut c_7239: Arr<f64> = <Arr<f64>>::u();
        let mut g_7240: f64 = f64::NAN;
        let mut u_7241: f64 = f64::NAN;
        let mut e_7242: i64 = 0;
        let mut k_2_10261: f64 = f64::NAN;
        a_7234 = self.g_pr_6401.r().d[1].get();
        c_7239 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12);
        if (a_7234 < 0.03) {
            return;
        }
        y_7236 = 8;;
        'l1: while (y_7236 < 64) {
            g_7240 = (0.5 + (0.4 * m::min(1.0, (((y_7236 - 8) as f64) / 20.0))));;
            x_7235 = 0;;
            'l2: while (x_7235 < 128) {
                'c2: {
                    u_7241 = (((x_7235 as f64) + (self.g_t_6398.get() * 62.0)) + ((y_7236 as f64) * 1.4));;
                    k_7237 = ((self.f_n1_949_1(((u_7241 / 46.0) + 40.0), 91) * 0.75) + (self.f_n1_949_1((((u_7241 + (self.g_t_6398.get() * 26.0)) / 15.0) + 40.0), (92 + (i32i(y_7236) >> (3 & 31)))) * 0.35));;
                    k_2_10261 = ((a_7234 * g_7240) * self.f_clamp_936_4(((k_7237 - 0.42) * 2.0), 0, 0.56));;
                    if (k_2_10261 < 0.02) {
                        break 'c2;
                    }
                    p_7238 = (((y_7236 * 128) + x_7235) * 3);; e_7242 = (p_7238 + 6);;
                    'l3: while (p_7238 < e_7242) {
                        { let t0 = p_7238; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7239.get(0) - (l_g_fb_5.geti(p_7238) as f64)) * k_2_10261)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_7238 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7239.get(1) - (l_g_fb_5.geti((p_7238 + 1)) as f64)) * k_2_10261)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_7238 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7239.get(2) - (l_g_fb_5.geti((p_7238 + 2)) as f64)) * k_2_10261)); l_g_fb_5.set(t6, t8);  };
                        p_7238 = (p_7238 + 3);;
                    }
                }
                x_7235 = (x_7235 + 2);;
            }
            y_7236 = y_7236 + 1;
        }
    }

    fn f_glow_947_2(&self, cx_6598: f64, cy_6599: f64, r_6600: i64, col_6601: &Arr<f64>, a_6602: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6603: i64 = 0;
        let mut j_6604: i64 = 0;
        let mut d_6605: i64 = 0;
        let mut x_6606: i64 = 0;
        let mut y_6607: i64 = 0;
        let mut p_6608: i64 = 0;
        let mut r2_6609: i64 = 0;
        let mut cx_2_9921: i64 = 0;
        let mut cy_2_9922: i64 = 0;
        let mut col_2_9923: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9927: f64 = f64::NAN;
        if (a_6602 < 0.02) {
            return;
        }
        col_2_9923 = self.f_C_1(&col_6601);;
        cx_2_9921 = i64f(m::round(cx_6598));;
        cy_2_9922 = i64f(m::round(cy_6599));;
        r2_6609 = (r_6600 * r_6600);
        j_6604 = (-r_6600);;
        'l1: while (j_6604 <= r_6600) {
            'c1: {
                y_6607 = (cy_2_9922 + j_6604);;
                if ((y_6607 < 0) || (y_6607 >= 64)) {
                    break 'c1;
                }
                i_6603 = (-r_6600);;
                'l2: while (i_6603 <= r_6600) {
                    'c2: {
                        x_6606 = (cx_2_9921 + i_6603);;
                        d_6605 = ((i_6603 * i_6603) + (j_6604 * j_6604));;
                        if (((d_6605 > r2_6609) || (x_6606 < 0)) || (x_6606 >= 128)) {
                            break 'c2;
                        }
                        d_2_9927 = (a_6602 * (1.0 - (m::sqrt((d_6605 as f64)) / (r_6600 as f64))));;
                        p_6608 = (((y_6607 * 128) + x_6606) * 3);;
                        l_g_fb_5.set(p_6608, m::min(255.0, ((l_g_fb_5.geti(p_6608) as f64) + (col_2_9923.get(0) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 1)) as f64) + (col_2_9923.get(1) * d_2_9927))));;
                        l_g_fb_5.set((p_6608 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6608 + 2)) as f64) + (col_2_9923.get(2) * d_2_9927))));;
                    }
                    i_6603 = i_6603 + 1;
                }
            }
            j_6604 = j_6604 + 1;
        }
    }

    fn f_beams_1021(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7207: f64 = f64::NAN;
        let mut i_7208: i64 = 0;
        let mut x0_7209: f64 = f64::NAN;
        let mut y0_7210: f64 = f64::NAN;
        let mut sl_7211: f64 = f64::NAN;
        let mut x_7212: f64 = f64::NAN;
        let mut q_7213: f64 = f64::NAN;
        let mut hw_7214: f64 = f64::NAN;
        let mut L_7215: f64 = f64::NAN;
        let mut y_7216: i64 = 0;
        let mut k_7217: f64 = f64::NAN;
        let mut p_7218: f64 = f64::NAN;
        let mut st_7222: f64 = f64::NAN;
        a_7207 = (self.g_S_6397.r().d[22].get() * ((1.0 - (0.35 * self.g_D_6394.get())) - ((0.3 * self.g_D_6394.get()) * self.g_w1_6400.r().d[11].get())));
        st_7222 = ((self.g_pr_6401.r().d[1].get() * 0.7) + (self.g_w1_6400.r().d[11].get() * 0.25));
        if (a_7207 < 0.03) {
            return;
        }
        i_7208 = 0;;
        'l1: while (i_7208 < 2) {
            x0_7209 = (self.g_SX_6426.get() + vg(&([69.0, 78.0]), i_7208));;
            y0_7210 = (vg(&([10.0, 19.0]), i_7208) + (self.f_py_1002_1((x0_7209 - self.g_SX_6426.get())) as f64));;
            sl_7211 = vg(&([(0.52 + (0.2 * m::sin((self.g_t_6398.get() * 0.37)))), (0.5 + (0.22 * m::sin(((self.g_t_6398.get() * 0.29) + 2.0))))]), i_7208);;
            x_7212 = m::max(0.0, x0_7209);;
            'l2: while (x_7212 < 128.0) {
                q_7213 = (x_7212 - x0_7209);;
                hw_7214 = (0.8 + (q_7213 * 0.15));;
                L_7215 = (y0_7210 + (q_7213 * sl_7211));;
                y_7216 = 0.max(i64f(m::round((L_7215 - hw_7214))));;
                'l3: while (((y_7216 as f64) <= (L_7215 + hw_7214)) && (y_7216 < 64)) {
                    k_7217 = ((((a_7207 * (1.0 - ((m::abs(((y_7216 as f64) - L_7215)) / (hw_7214 + 0.6)) * 0.7))) * (1.0 - (q_7213 / 110.0))) * (if (i_7208 != 0) { 0.6 } else { 0.8 })) * (1.0 + st_7222));;
                    p_7218 = ((((y_7216 * 128) as f64) + x_7212) * 3.0);;
                    l_g_fb_5.setf(p_7218, m::min(255.0, ((l_g_fb_5.getif(p_7218) as f64) + (84.0 * k_7217))));;
                    l_g_fb_5.setf((p_7218 + 1.0), m::min(255.0, ((l_g_fb_5.getif((p_7218 + 1.0)) as f64) + (80.0 * k_7217))));;
                    l_g_fb_5.setf((p_7218 + 2.0), m::min(255.0, ((l_g_fb_5.getif((p_7218 + 2.0)) as f64) + (58.0 * k_7217))));;
                    y_7216 = y_7216 + 1;
                }
                x_7212 = x_7212 + 1.0;
            }
            self.f_glow_947_2(x0_7209, y0_7210, 5, &Arr::of(vec![255.0, 240.0, 192.0]), (0.4 * a_7207));
            i_7208 = i_7208 + 1;
        }
    }

    fn f_rect_941_9(&self, x_6550: f64, y_6551: f64, w_6552: i64, h_6553: i64, c_6554: [f64; 3], a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554;
        let mut x0_6556: i64 = 0;
        let mut y0_6557: i64 = 0;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: i64 = 0;
        let mut i_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut p_6562: i64 = 0;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_9908: i64 = 0;
        let mut i_3_9911: i64 = 0;
        let mut p_3_9913: i64 = 0;
        x0_6556 = i64f(m::floor(x_6550));
        y0_6557 = i64f(m::floor(y_6551));
        x1_6558 = ((x0_6556 + w_6552) as f64);
        y1_6559 = (y0_6557 + h_6553);
        r_6563 = c_6554[0];
        g_6564 = c_6554[1];
        b_6565 = c_6554[2];
        if (x0_6556 < 0) {
            x0_6556 = 0;;
        }
        if (y0_6557 < 0) {
            y0_6557 = 0;;
        }
        if (x1_6558 > self.g_cx1_6361.get()) {
            x1_6558 = self.g_cx1_6361.get();;
        }
        if (y1_6559 > 64) {
            y1_6559 = 64;;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128) + x0_6556) * 3);;
                'l2: while ((i_6560 as f64) < x1_6558) {
                    l_g_fb_5.set(p_6562, r_6563);;
                    l_g_fb_5.set((p_6562 + 1), g_6564);;
                    l_g_fb_5.set((p_6562 + 2), b_6565);;
                    i_6560 = i_6560 + 1; p_6562 = (p_6562 + 3);;
                }
                j_6561 = j_6561 + 1;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_9908 = y0_6557;;
                'l3: while (j_2_9908 < y1_6559) {
                    i_3_9911 = x0_6556;; p_3_9913 = (((j_2_9908 * 128) + x0_6556) * 3);;
                    'l4: while ((i_3_9911 as f64) < x1_6558) {
                        { let t0 = p_3_9913; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.geti(p_3_9913) as f64)) * a_6555)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_3_9913 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.geti((p_3_9913 + 1)) as f64)) * a_6555)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_3_9913 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.geti((p_3_9913 + 2)) as f64)) * a_6555)); l_g_fb_5.set(t6, t8);  };
                        i_3_9911 = i_3_9911 + 1; p_3_9913 = (p_3_9913 + 3);;
                    }
                    j_2_9908 = j_2_9908 + 1;
                }
            }
        }
    }

    fn f_hl_943_6(&self, x_6571: f64, y_6572: f64, w_6573: i64, c_6574: [f64; 3], a_6575: f64) {
        self.f_rect_941_9(x_6571, y_6572, w_6573, 1, c_6574, a_6575);
    }

    fn f_falling_1025(&self) {
        let l_g_RR_6436 = self.g_RR_6436.sl();
        let mut i_7249: i64 = 0;
        let mut q_7250: f64 = f64::NAN;
        let mut n_7251: i64 = 0;
        let mut x_7252: f64 = f64::NAN;
        let mut y_7253: i64 = 0;
        let mut a_7254: f64 = f64::NAN;
        let mut c_7255: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7256: Arr<f64> = <Arr<f64>>::u();
        let mut j_7257: i64 = 0;
        let mut v_7258: i64 = 0;
        let mut sf_7259: i64 = 0;
        let mut L_7260: f64 = f64::NAN;
        let mut a_2_10270: f64 = f64::NAN;
        let mut a_3_10271: f64 = f64::NAN;
        let mut a_4_10272: f64 = f64::NAN;
        let mut a_5_10273: f64 = f64::NAN;
        let mut a_6_10274: f64 = f64::NAN;
        let mut a_7_10275: f64 = f64::NAN;
        let mut i_2_10276: i64 = 0;
        let mut i_3_10277: i64 = 0;
        let mut i_4_10278: i64 = 0;
        let mut i_5_10279: i64 = 0;
        let mut i_6_10280: i64 = 0;
        let mut i_7_10281: i64 = 0;
        let mut i_8_10282: i64 = 0;
        let mut q_3_10284: f64 = f64::NAN;
        let mut q_4_10285: f64 = f64::NAN;
        let mut q_5_10286: f64 = f64::NAN;
        let mut q_6_10287: f64 = f64::NAN;
        let mut q_7_10288: f64 = f64::NAN;
        let mut q_8_10289: f64 = f64::NAN;
        let mut q_9_10290: f64 = f64::NAN;
        let mut n_3_10292: i64 = 0;
        let mut n_4_10293: i64 = 0;
        let mut n_5_10294: i64 = 0;
        let mut n_6_10295: i64 = 0;
        let mut n_7_10296: i64 = 0;
        let mut n_8_10297: i64 = 0;
        let mut x_3_10299: i64 = 0;
        let mut x_4_10300: f64 = f64::NAN;
        let mut x_5_10301: f64 = f64::NAN;
        let mut x_6_10302: f64 = f64::NAN;
        let mut x_7_10303: f64 = f64::NAN;
        let mut x_8_10304: i64 = 0;
        let mut j_3_10306: f64 = f64::NAN;
        let mut j_4_10307: f64 = f64::NAN;
        let mut y_3_10309: f64 = f64::NAN;
        let mut y_4_10310: i64 = 0;
        let mut y_5_10311: f64 = f64::NAN;
        let mut y_6_10312: f64 = f64::NAN;
        let mut y_7_10313: i64 = 0;
        let mut v_3_10315: f64 = f64::NAN;
        c_7255 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7256 = self.f_mix_939(&self.g_SK_6402.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        a_7254 = self.g_pr_6401.r().d[2].get();;
        i_7249 = 0;;
        'l1: while ((i_7249 as f64) < (40.0 * a_7254)) {
            q_7250 = ((self.g_t_6398.get() * 1.0) + self.f_hsh_938_0(((i_7249 as f64) * 3.1)));;
            n_7251 = i64f(m::floor(q_7250));;
            q_7250 = (q_7250 - (n_7251 as f64));;
            x_7252 = ((self.f_hsh_938_0((((i_7249 as f64) * 5.3) + ((n_7251 as f64) * 1.7))) * 142.0) - (q_7250 * 12.0));;
            j_7257 = 0;;
            'l2: while (j_7257 < 3) {
                self.f_vl_944_3((x_7252 + ((j_7257 as f64) * 0.5)), ((q_7250 * 66.0) - ((j_7257 * 2) as f64)), 2, &(if ((i32i(i_7249) & i32i(1)) != 0) { c_7255.clone() } else { c2_7256.clone() }), (0.6 - ((j_7257 as f64) * 0.13)));
                j_7257 = j_7257 + 1;
            }
            i_7249 = i_7249 + 1;
        }
        a_2_10270 = self.g_pr_6401.r().d[0].get();;
        i_2_10276 = 0;;
        'l3: while ((i_2_10276 as f64) < (66.0 * a_2_10270)) {
            q_3_10284 = ((self.g_t_6398.get() * 1.6) + self.f_hsh_938_0(((i_2_10276 as f64) * 3.1)));;
            n_3_10292 = i64f(m::floor(q_3_10284));;
            q_3_10284 = (q_3_10284 - (n_3_10292 as f64));;
            self.f_vl_944_3((self.f_hsh_938_0((((i_2_10276 as f64) * 5.3) + ((n_3_10292 as f64) * 1.7))) * 128.0), ((q_3_10284 * 74.0) - 10.0), 9, &(if ((i32i(i_2_10276) & i32i(1)) != 0) { c_7255.clone() } else { c2_7256.clone() }), 0.5);
            i_2_10276 = i_2_10276 + 1;
        }
        a_3_10271 = m::max((self.g_pr_6401.r().d[2].get() * 0.7), self.g_pr_6401.r().d[0].get());;
        if (a_3_10271 > 0.05) {
            i_3_10277 = 0;;
            'l4: while ((i_3_10277 as f64) < (20.0 * a_3_10271)) {
                q_4_10285 = ((self.g_t_6398.get() * 1.3) + self.f_hsh_938_0(((i_3_10277 as f64) * 4.3)));;
                n_4_10293 = i64f(m::floor(q_4_10285));;
                q_4_10285 = (q_4_10285 - (n_4_10293 as f64));;
                y_7253 = (57 + i64f(m::floor((self.f_hsh_938_0((((i_3_10277 as f64) * 7.1) + ((n_4_10293 as f64) * 1.7))) * 7.0))));;
                x_3_10299 = i64f(m::floor((self.f_hsh_938_0((((i_3_10277 as f64) * 3.3) + ((n_4_10293 as f64) * 2.3))) * 128.0)));;
                if (q_4_10285 < 0.3) {
                    self.f_vl_944_0(x_3_10299, (y_7253 - 1), 2, &c_7255, 0.8);
                } else {
                    self.f_hl_943_0(((x_3_10299 - 1) - i64f(m::round((q_4_10285 * 2.0)))), y_7253, (3 + i64f(m::round((q_4_10285 * 4.0)))), &c_7255, (0.6 * (1.0 - q_4_10285)));
                }
                i_3_10277 = i_3_10277 + 1;
            }
        }
        a_4_10272 = self.g_pr_6401.r().d[3].get();;
        i_4_10278 = 0;;
        'l5: while ((i_4_10278 as f64) < (48.0 * a_4_10272)) {
            q_5_10286 = ((self.g_t_6398.get() * (if ((i32i(i_4_10278) & i32i(1)) != 0) { 0.8 } else { 0.45 })) + self.f_hsh_938_0(((i_4_10278 as f64) * 3.7)));;
            n_5_10294 = i64f(m::floor(q_5_10286));;
            q_5_10286 = (q_5_10286 - (n_5_10294 as f64));;
            x_4_10300 = ((self.f_hsh_938_0((((i_4_10278 as f64) * 5.9) + ((n_5_10294 as f64) * 1.3))) * 156.0) - (q_5_10286 * 24.0));;
            y_3_10309 = (q_5_10286 * 63.0);;
            if ((i32i(i_4_10278) & i32i(1)) != 0) {
                self.f_vl_944_3(x_4_10300, y_3_10309, 2, &c_7255, 0.7);
                self.f_px_942_4((x_4_10300 + 1.0), (y_3_10309 - 2.0), &c_7255, 0.5);
            } else {
                self.f_rect_941_9(x_4_10300, y_3_10309, 2, 2, [244.0, 248.0, 255.0], 0.92);
            }
            i_4_10278 = i_4_10278 + 1;
        }
        a_5_10273 = self.g_pr_6401.r().d[4].get();;
        i_5_10279 = 0;;
        'l6: while ((i_5_10279 as f64) < (62.0 * a_5_10273)) {
            q_6_10287 = (self.f_hsh_938_0(((i_5_10279 as f64) * 3.9)) + (self.g_t_6398.get() * (0.1 + (0.07 * self.f_hsh_938_1((i_5_10279 * 2))))));;
            n_6_10295 = i64f(m::floor(q_6_10287));;
            q_6_10287 = (q_6_10287 - (n_6_10295 as f64));;
            x_5_10301 = self.f_wrap_951_2((((self.f_hsh_938_0((((i_5_10279 as f64) * 9.7) + (n_6_10295 as f64))) * 128.0) + (m::sin(((self.g_t_6398.get() * 0.7) + (i_5_10279 as f64))) * 3.0)) - (q_6_10287 * 14.0)), 128);;
            y_4_10310 = i64f(m::round((q_6_10287 * 64.0)));;
            self.f_rect_941_1(i64f(m::round(x_5_10301)), y_4_10310, (if ((i_5_10279 % 3) != 0) { 1 } else { 2 }), (if ((i_5_10279 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            i_5_10279 = i_5_10279 + 1;
        }
        a_6_10274 = self.g_pr_6401.r().d[1].get();;
        i_6_10280 = 0;;
        'l7: while ((i_6_10280 as f64) < (74.0 * a_6_10274)) {
            v_7258 = (i_6_10280 % 3);;
            q_7_10288 = ((self.g_t_6398.get() * vg(&([0.7, 0.9, 1.15]), v_7258)) + self.f_hsh_938_0(((i_6_10280 as f64) * 3.7)));;
            n_7_10296 = i64f(m::floor(q_7_10288));;
            q_7_10288 = (q_7_10288 - (n_7_10296 as f64));;
            x_6_10302 = (140.0 - (q_7_10288 * 160.0));;
            y_5_10311 = (((self.f_hsh_938_0((((i_6_10280 as f64) * 7.9) + ((n_7_10296 as f64) * 1.3))) * 66.0) - 8.0) + (q_7_10288 * 14.0));;
            self.f_hl_943_6(x_6_10302, y_5_10311, (3 + v_7258), [255.0, 255.0, 255.0], (0.45 + (0.17 * (v_7258 as f64))));
            i_6_10280 = i_6_10280 + 1;
        }
        a_7_10275 = self.g_pr_6401.r().d[5].get();;
        i_7_10281 = 0;;
        'l8: while ((i_7_10281 as f64) < (44.0 * a_7_10275)) {
            q_8_10289 = ((self.g_t_6398.get() * 0.72) + self.f_hsh_938_0(((i_7_10281 as f64) * 4.7)));;
            n_8_10297 = i64f(m::floor(q_8_10289));;
            q_9_10290 = ((q_8_10289 - (n_8_10297 as f64)) / 0.72);;
            x_7_10303 = (self.f_hsh_938_0((((i_7_10281 as f64) * 7.3) + ((n_8_10297 as f64) * 2.1))) * 128.0);;
            v_3_10315 = (self.f_hsh_938_1((i_7_10281 + (n_8_10297 * 5))) - 0.5);;
            L_7260 = (x_7_10303 - self.g_SX_6426.get());;
            sf_7259 = (if ((L_7260 > 38.0) && (L_7260 < 68.0)) { 10 } else { (if ((L_7260 > 58.0) && (L_7260 < 84.0)) { 33 } else { (if ((L_7260 > 26.0) && (L_7260 < 38.0)) { 31 } else { (if ((L_7260 > 2.0) && (L_7260 < 26.0)) { 35 } else { (57 + i64f(m::floor((self.f_hsh_938_1(((i_7_10281 * 3) + n_8_10297)) * 6.0)))) }) }) }) });;
            if (q_9_10290 < 0.4) {
                y_6_10312 = ((sf_7259 as f64) - ((0.4 - q_9_10290) * 130.0));;
            } else {
                if (q_9_10290 < 0.85) {
                    j_3_10306 = ((q_9_10290 - 0.4) / 0.45);;
                    y_6_10312 = ((sf_7259 as f64) - (m::sin((j_3_10306 * 3.141592653589793)) * 9.0));;
                    x_7_10303 = (x_7_10303 + (((v_3_10315 * 18.0) * j_3_10306) - (if (sf_7259 > 53) { (self.g_S_6397.r().d[3].get() * (q_9_10290 - 0.4)) } else { 0.0 })));;
                } else {
                    j_4_10307 = ((q_9_10290 - 0.85) / 0.54);;
                    x_7_10303 = (x_7_10303 + ((v_3_10315 * (18.0 + (8.0 * j_4_10307))) - (if (sf_7259 > 53) { (self.g_S_6397.r().d[3].get() * (q_9_10290 - 0.4)) } else { 0.0 })));;
                    y_6_10312 = (if (sf_7259 > 40) { ((sf_7259 as f64) - (m::max(0.0, m::sin((j_4_10307 * 3.141592653589793))) * 3.0)) } else { ((sf_7259 as f64) + ((j_4_10307 * j_4_10307) * 48.0)) });;
                }
            }
            self.f_rect_941_1(i64f(m::round(x_7_10303)), i64f(m::round(y_6_10312)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            i_7_10281 = i_7_10281 + 1;
        }
        if (self.g_S_6397.r().d[25].get() > 0.02) {
            i_8_10282 = 0;;
            'l9: while (i_8_10282 < 90) {
                if (self.f_hsh_938_0(((i_8_10282 as f64) * 1.9)) < self.g_S_6397.r().d[25].get()) {
                    y_7_10313 = (57 + ((i_8_10282 * 5) % 7));;
                    x_8_10304 = i64f(m::round(self.f_wrap_951_2(((self.f_hsh_938_0(((i_8_10282 as f64) * 5.7)) * 260.0) - (self.g_CAM_6425.get() * l_g_RR_6436.get(y_7_10313))), 260)));;
                    if (x_8_10304 < 128) {
                        self.f_rect_941_1(x_8_10304, y_7_10313, (if ((i_8_10282 % 3) != 0) { 1 } else { 2 }), 1, [255.0, 255.0, 255.0], f64::NAN);
                    }
                }
                i_8_10282 = i_8_10282 + 1;
            }
        }
    }

    fn f_anon_1029(&self, c_7272: &R<S8>, o_7273: &R<S0>) {
        let l_g_WW_6428 = self.g_WW_6428.sl();
        let mut pg_7274: Sym = Sym(0);
        let mut i_7275: i64 = 0;
        let mut q_7276: f64 = f64::NAN;
        let mut n_7277: Sym = Sym(0);
        let mut hr_7278: f64 = f64::NAN;
        let mut first_7279: bool = false;
        let mut sum_7280: f64 = f64::NAN;
        let mut k_7281: f64 = f64::NAN;
        let mut sf_7283: R<S11> = <R<S11>>::u();
        let mut i_3_10322: i64 = 0;
        let mut i_4_10323: i64 = 0;
        let mut i_5_10324: i64 = 0;
        let mut i_6_10325: i64 = 0;
        let mut i_7_10326: i64 = 0;
        let mut i_8_10327: i64 = 0;
        let mut n_3_10329: Sym = Sym(0);
        let mut n_4_10330: Sym = Sym(0);
        let mut n_5_10331: Sym = Sym(0);
        let mut q_2_10332: f64 = f64::NAN;
        let mut q_3_10333: f64 = f64::NAN;
        let mut q_4_10334: f64 = f64::NAN;
        let mut q_5_10335: f64 = f64::NAN;
        let mut q_6_10336: i64 = 0;
        let mut q_7_10337: f64 = f64::NAN;
        let mut q_8_10338: f64 = f64::NAN;
        let mut q_9_10339: f64 = f64::NAN;
        let mut q_10_10340: f64 = f64::NAN;
        let mut q_11_10341: f64 = f64::NAN;
        let mut q_12_10342: f64 = f64::NAN;
        let mut q_13_10343: f64 = f64::NAN;
        let mut k_2_10344: f64 = f64::NAN;
        let mut k_3_10345: f64 = f64::NAN;
        pg_7274 = { let t0 = o_7273.page_.get(); if t0.some() { t0 } else { (if (o_7273.wx_.get() == Sym(136)) { (if (o_7273.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7273.wx_.get() }) } };
        hr_7278 = { let t1 = self.g_HOUR_6386.dg(o_7273.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        first_7279 = !(c_7272.st_.r().jib3_.get()).some();
        if !self.g_SC_6392.dg(pg_7274).some() {
            pg_7274 = Sym(136);;
        }
        if !self.g_ED_6438.get().some() {
            self.f_grow_969();
        }
        self.g_t_6398.set(c_7272.t_.get());;
        self.g_dt_6399.set(m::min(0.1, { let t2 = c_7272.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        self.g_S_6397.set(c_7272.st_.r().jib3_.get());;
        self.f_noClip_19();
        if first_7279 {
            self.g_S_6397.set({ let t3 = c_7272.st_.get(); let t4 = { let t5: R<S21> = R::new(S21 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t6: R<S22> = R::new(S22 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t7: Arr<f64> = Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9]); let t8: Sym = pg_7274; let t9: f64 = 99.5; let t10: f64 = ((1300.5 + (({ let x_ = pg_7274; self.g_PN_6393.index_by(|y| *y == x_) } * 431) as f64)) + (hr_7278 * 157.0)); let t11: f64 = (self.g_SC_6392.dg(pg_7274).x_.get() + 1e-9); let t12: f64 = (vgf(&self.g_SC_6392.dg(pg_7274).v_.get(), hr_7278) + 1e-9); let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: NMap<f64> = <NMap<f64>>::of(); let t21: f64 = 1e-9; let t22: f64 = 0.0; let t23: f64 = 1e-9; let t24: f64 = 2.5; let t25: f64 = 1e-9; let t26: f64 = 0.0; let t27: f64 = (-60.5); let t28: f64 = 1e-9; let t29: NMap<f64> = <NMap<f64>>::of(); let t30: NMap<f64> = <NMap<f64>>::of(); let t31: NMap<f64> = <NMap<f64>>::of(); let t32: f64 = -1.0; let t33: f64 = -99.0; let t34: f64 = 9.5; let t35: f64 = 1e-9; let t36: f64 = 1e-9; let t37: f64 = 1e-9; let t38: f64 = 1e-9; let t39: f64 = 1e-9; let t40: f64 = 1e-9; let t41: f64 = 1e-9; let t42: f64 = 1e-9; let t43: f64 = 1e-9; let t44: f64 = 1e-9; let t45: f64 = (self.g_SC_6392.dg(pg_7274).t_.get() + 1e-9); R::new(S7 { d: [Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t5), pr_: JC::new(t6), h_: JC::new(t7), pg_: Cell::new(t8), m_: JC::new(t20), bk_: JC::new(t29), cv_: JC::new(t30), rf_: JC::new(t31), sfr_: JC::new(<R<S11>>::u()) }) }; t3.jib3_.set(t4.clone()); t4 });;
            i_7275 = 0;;
            'l1: while (i_7275 < 12) {
                { let t46 = (self.g_S_6397.r().w_.get()); let t47 = self.g_PN_6393.get(i_7275); let t48 = { let t49 = (self.g_S_6397.r().pr_.get()); let t50 = self.g_PN_6393.get(i_7275); let t51 = (((if (self.g_PN_6393.get(i_7275) == pg_7274) { 1 } else { 0 }) as f64) + 1e-9); t49.ds(t50, t51); t51 }; t46.ds(t47, t48); };
                i_7275 = i_7275 + 1;
            }
            self.g_S_6397.r().h_.r().setf(hr_7278, 1.0);;
            let t52 = self.g_CPX_6453.clone();
            'l2: for k_ in t52.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)]) {
                let on_ = match k_ { _ => !t52.dg(k_).is_nan() };
                if !on_ { continue; }
                n_7277 = k_;
                    { let t53 = (self.g_S_6397.r().m_.get()); let t54 = n_7277; let t55 = ((if (self.st.replace(n_7277, "2", "") == pg_7274) { self.g_CPX_6453.dg(n_7277) } else { 136.0 }) + 1e-9); t53.set((t54.0 as f64), t55); };
            }
        }
        if (self.g_S_6397.r().pg_.get() != pg_7274) {
            if ((re_test("rain|downpour|hail|sleet", &self.st.str(self.g_S_6397.r().pg_.get())) && (self.g_S_6397.r().d[0].get() > 6.0)) && ((pg_7274 == Sym(136)) || (pg_7274 == Sym(138)))) {
                self.g_S_6397.r().d[12].set(1.0);;
                self.g_S_6397.r().d[13].set(0.0);;
            } else {
                if ((pg_7274 != Sym(136)) && (pg_7274 != Sym(138))) {
                    self.g_S_6397.r().d[12].set(0.0);;
                }
            }
            self.g_S_6397.r().pg_.set(pg_7274);;
            self.g_S_6397.r().d[0].set(0.0);;
        }
        { let t56 = self.g_S_6397.get(); let t57 = t56.d[0].get(); let t58 = (t57 + self.g_dt_6399.get()); t56.d[0].set(t58);  };
        self.g_w1_6400.set(self.g_S_6397.r().w_.get());;
        self.g_pr_6401.set(self.g_S_6397.r().pr_.get());;
        q_7276 = (self.g_dt_6399.get() / 10.0);;
        sum_7280 = 1e-9;;
        i_3_10322 = 0;;
        'l3: while (i_3_10322 < 12) {
            n_3_10329 = self.g_PN_6393.get(i_3_10322);;
            self.g_w1_6400.r().ds(n_3_10329, (if (n_3_10329 == pg_7274) { m::min(1.0, (self.g_w1_6400.r().dg(n_3_10329) + q_7276)) } else { m::max(0.0, (self.g_w1_6400.r().dg(n_3_10329) - q_7276)) }));;
            sum_7280 = (sum_7280 + self.g_w1_6400.r().dg(n_3_10329));;
            i_3_10322 = i_3_10322 + 1;
        }
        i_4_10323 = 0;;
        'l4: while (i_4_10323 < 12) {
            { let t59 = self.g_w1_6400.get(); let t60 = self.g_PN_6393.get(i_4_10323); let t61 = t59.dg(t60); let t62 = (t61 / sum_7280); t59.ds(t60, t62);  };
            i_4_10323 = i_4_10323 + 1;
        }
        i_5_10324 = 0;;
        'l5: while (i_5_10324 < 12) {
            n_4_10330 = self.g_PN_6393.get(i_5_10324);;
            self.g_pr_6401.r().ds(n_4_10330, (if (n_4_10330 == pg_7274) { (if (self.g_S_6397.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6401.r().dg(n_4_10330) + (self.g_dt_6399.get() / 8.0))) } else { self.g_pr_6401.r().dg(n_4_10330) }) } else { m::max(0.0, (self.g_pr_6401.r().dg(n_4_10330) - (self.g_dt_6399.get() / 6.0))) }));;
            i_5_10324 = i_5_10324 + 1;
        }
        i_6_10325 = 0;;
        'l6: while (i_6_10325 < 3) {
            { let t63 = (self.g_S_6397.r().h_.get()); let t64 = i_6_10325; let t65 = self.f_clamp_936_1((self.g_S_6397.r().h_.r().get(i_6_10325) + ((if ((i_6_10325 as f64) == hr_7278) { self.g_dt_6399.get() } else { (-self.g_dt_6399.get()) }) / 9.0)), 0, 1); t63.set(t64, t65); };
            i_6_10325 = i_6_10325 + 1;
        }
        q_2_10332 = ((self.g_S_6397.r().h_.r().get(0) + self.g_S_6397.r().h_.r().get(1)) + self.g_S_6397.r().h_.r().get(2));;
        self.g_D_6394.set(self.f_sm_948((self.g_S_6397.r().h_.r().get(0) / q_2_10332)));;
        self.g_U_6395.set(self.f_sm_948((self.g_S_6397.r().h_.r().get(1) / q_2_10332)));;
        self.g_N_6396.set(self.f_sm_948((self.g_S_6397.r().h_.r().get(2) / q_2_10332)));;
        q_3_10333 = ((self.g_D_6394.get() + self.g_U_6395.get()) + self.g_N_6396.get());;
        self.g_D_6394.set((self.g_D_6394.get() / q_3_10333));;
        self.g_U_6395.set((self.g_U_6395.get() / q_3_10333));;
        self.g_N_6396.set((self.g_N_6396.get() / q_3_10333));;
        self.g_wet_6419.set(self.f_go_1030(Sym(142), { let t66 = ({ let t67: f64 = 1.0; let t68: f64 = 1.0; let t69: f64 = 0.7; let t70: f64 = 0.1; R::new(S25 { d: [Cell::new(t67), Cell::new(t68), Cell::new(t69), Cell::new(t70)], x: Default::default() }) }).dg(pg_7274); if tr(t66) { t66 } else { 0.0 } }, 11, 13, 4, first_7279));;
        self.g_slu_6420.set(self.f_go_1030(Sym(143), ((if (pg_7274 == Sym(144)) { 1 } else { 0 }) as f64), 11, 11, 5, first_7279));;
        self.g_fld_6421.set(self.f_go_1030(Sym(145), ((if (pg_7274 == Sym(146)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7279));;
        q_4_10334 = ({ let t71: f64 = 0.1; let t72: f64 = 0.0; let t73: f64 = 0.3; let t74: f64 = 1.0; let t75: f64 = 0.9; R::new(S26 { d: [Cell::new(t71), Cell::new(t72), Cell::new(t73), Cell::new(t74), Cell::new(t75)], x: Default::default() }) }).dg(pg_7274);;
        self.g_cap_6422.set(self.f_go_1030(Sym(147), (if q_4_10334.is_nan() { 0.5 } else { q_4_10334 }), 16, 14, 5, first_7279));;
        let _ = self.f_go_1030(Sym(148), ((if (pg_7274 == Sym(141)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7279);
        let _ = self.f_go_1030(Sym(149), (if (pg_7274 == Sym(135)) { 1.0 } else { (if (pg_7274 == Sym(134)) { 0.45 } else { 0.0 }) }), 14, 9, 6, first_7279);
        let _ = self.f_go_1030(Sym(150), ((if (pg_7274 == Sym(144)) { 1 } else { 0 }) as f64), 12, 9, 6, first_7279);
        self.g_sea_6423.set(self.f_go_1030(Sym(151), (if (pg_7274 == Sym(134)) { 1.0 } else { (if (pg_7274 == Sym(137)) { 0.35 } else { 0.0 }) }), 9, 11, 3, first_7279));;
        self.g_OPEN_6537.set(self.f_go_1030(Sym(152), ((if (pg_7274 == Sym(153)) { 1 } else { 0 }) as f64), 9, 9, 1, first_7279));;
        self.g_WD_6410.set(self.f_mixw_956(1031));;
        self.g_HZ_6406.set(self.f_mixw_956(1032));;
        self.g_SUN_6408.set(self.f_mixw_956(1033));;
        self.g_MOON_6409.set(self.f_mixw_956(1034));;
        q_5_10335 = self.g_SC_6392.dg(pg_7274).t_.get();;
        { let t76 = self.g_S_6397.get(); let t77 = t76.d[32].get(); let t78 = (t77 + self.f_clamp_936_2((q_5_10335 - self.g_S_6397.r().d[32].get()), (-5.0 * self.g_dt_6399.get()), (5.0 * self.g_dt_6399.get()))); t76.d[32].set(t78);  };
        self.g_TH_6424.set(self.g_S_6397.r().d[32].get());;
        self.g_SK_6402.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7293: f64 = b0_;         return self.f_mixc_957(&{ let m_7293 = m_7293.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S23>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S23>| -> Arr<Arr<f64>> { { let mut e_7294: R<S23> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7294.s_.r().at(0).getf(m_7293), e_7294.s_.r().at(1).getf(m_7293), e_7294.s_.r().at(2).getf(m_7293)]);
 } }); FnV::of(r_) });
 }));;
        self.g_AMB_6403.set(self.f_mixc_957(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S23>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S23>| -> Arr<Arr<f64>> { { let mut e_7295: R<S23> = a0_.clone();         return e_7295.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6404.set(self.f_mixc_957(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S23>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S23>| -> Arr<Arr<f64>> { { let mut e_7296: R<S23> = a0_.clone();         return e_7296.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6405.set(self.f_mixw_956(1039));;
        self.g_WFLOOR_300.set(0.24);;
        self.g_HZC_6407.set(self.f_mix_939(&self.g_SK_6402.r().get(1), &self.g_SK_6402.r().get(2), 0.6));;
        self.g_LC_6411.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6412.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_MF_6524.set(<Arr<f64>>::u());;
        k_7281 = ((((self.g_U_6395.get() * self.g_SUN_6408.get()) * 0.8) + ((self.g_N_6396.get() * self.g_MOON_6409.get()) * 0.34)) + ((self.g_N_6396.get() * self.g_w1_6400.r().d[0].get()) * 0.24));;
        self.g_WCL_6415.set((if (self.g_N_6396.get() > self.g_U_6395.get()) { (if (self.g_w1_6400.r().d[0].get() > 0.5) { Arr::<f64>::of(vec![120.0, 230.0, 190.0, k_7281]) } else { Arr::<f64>::of(vec![214.0, 230.0, 255.0, k_7281]) }) } else { (self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 208.0, 144.0]), 0.35)).concat(&Arr::of(vec![k_7281])) }));;
        q_6_10336 = (if (self.g_N_6396.get() > self.g_U_6395.get()) { (if (self.g_w1_6400.r().d[0].get() > 0.5) { 104 } else { 112 }) } else { 117 });;
        i_7_10326 = 0;;
        'l7: while (i_7_10326 < 128) {
            k_2_10344 = (((i_7_10326 - q_6_10336) as f64) / ((if (self.g_N_6396.get() > self.g_U_6395.get()) { 34 } else { 27 }) as f64));;
            l_g_WW_6428.set(i_7_10326, (0.18 + (0.82 * m::exp(((-k_2_10344) * k_2_10344)))));;
            i_7_10326 = i_7_10326 + 1;
        }
        if (pg_7274 == Sym(153)) {
            { let t79 = self.g_S_6397.get(); let t80 = t79.d[14].get(); let t81 = (t80 - self.g_dt_6399.get()); t79.d[14].set(t81);  };
            if (self.g_S_6397.r().d[14].get() <= 0.0) {
                { let t82 = self.g_S_6397.get(); let t83 = t82.d[16].get(); let n_ = t83 + 1.0; t82.d[16].set(n_);  };
                self.g_S_6397.r().d[14].set(vgf(&([5.6, 5.1, 6.7, 5.3, 6.1]), (self.g_S_6397.r().d[16].get() % 5.0)));;
                self.g_S_6397.r().d[15].set((if ((self.g_S_6397.r().d[16].get() % 5.0) == 2.0) { 0.7 } else { 0.95 }));;
            }
        }
        self.g_S_6397.r().d[15].set(m::max(0.0, (self.g_S_6397.r().d[15].get() - self.g_dt_6399.get())));;
        q_7_10337 = (if (self.g_S_6397.r().d[15].get() > 0.6) { ((0.95 - self.g_S_6397.r().d[15].get()) / 0.35) } else { (self.g_S_6397.r().d[15].get() / 0.6) });;
        self.g_fl_6416.set(0.0);;
        sf_7283 = { let t84 = self.g_S_6397.r().sfr_.get(); if t84.some() { t84 } else { { let t85 = self.g_S_6397.get(); let t86 = self.f_make_595(&R::new(S27 { id_: Cell::new(Sym(154)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(32.0), top_: Cell::new(2.0), base_: Cell::new(21.0), ground_: Cell::new(31.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(156)), free_: Cell::new([84.0, 124.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(155)) })); t85.sfr_.set(t86.clone()); t86 } } };
        let _ = self.f_step_599(&sf_7283, self.g_w1_6400.r().d[1].get(), self.g_t_6398.get());
        self.g_fl_6416.set(m::max(self.g_fl_6416.get(), sf_7283.flash_.get()));;
        self.g_FN_6417.set(self.g_S_6397.r().d[16].get());;
        if (self.g_fl_6416.get() > 0.02) {
            { let t87 = self.g_SK_6402.get(); let t88 = self.f_mix_939(&self.g_SK_6402.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6416.get() * 0.35)); t87.set(2, t88); };
            { let t89 = self.g_SK_6402.get(); let t90 = self.f_mix_939(&self.g_SK_6402.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6416.get() * 0.12)); t89.set(1, t90); };
            q_8_10338 = (1.0 + ((self.g_fl_6416.get() * 0.16) * (1.0 - (self.g_D_6394.get() * 0.6))));;
            self.g_AMB_6403.set(Arr::<f64>::of(vec![m::min(255.0, (self.g_AMB_6403.r().get(0) * q_8_10338)), m::min(255.0, (self.g_AMB_6403.r().get(1) * q_8_10338)), m::min(255.0, (self.g_AMB_6403.r().get(2) * q_8_10338))]));;
            self.g_LC_6411.set(<NMap<NMap<Arr<f64>>>>::of());;
            k_3_10345 = (0.45 * self.g_fl_6416.get());;
            self.g_WCL_6415.set((self.f_mix_939(&self.g_WCL_6415.get(), &Arr::of(vec![240.0, 236.0, 255.0]), self.g_fl_6416.get())).concat(&Arr::of(vec![(self.g_WCL_6415.r().get(3) + k_3_10345)])));;
        }
        q_9_10339 = (self.g_SC_6392.dg(pg_7274).x_.get() - self.g_S_6397.r().d[2].get());;
        { let t91 = self.g_S_6397.get(); let t92 = t91.d[2].get(); let t93 = (t92 + (self.f_clamp_936_2((q_9_10339 * 0.4), (-2.5), 2.5) * self.g_dt_6399.get())); t91.d[2].set(t93);  };
        if (m::abs(q_9_10339) < 0.02) {
            self.g_S_6397.r().d[2].set(self.g_SC_6392.dg(pg_7274).x_.get());;
        }
        self.g_SX_6426.set((i64f(m::round(self.g_S_6397.r().d[2].get())) as f64));;
        q_10_10340 = vgf(&self.g_SC_6392.dg(pg_7274).v_.get(), hr_7278);;
        { let t94 = self.g_S_6397.get(); let t95 = t94.d[3].get(); let t96 = (t95 + self.f_clamp_936_2((q_10_10340 - self.g_S_6397.r().d[3].get()), ((-self.g_dt_6399.get()) * 1.2), (self.g_dt_6399.get() * 1.2))); t94.d[3].set(t96);  };
        self.f_ride_1026();
        self.g_CAM_6425.set(((self.g_S_6397.r().d[1].get() - self.g_S_6397.r().d[2].get()) + 60.0));;
        { let t97 = self.g_S_6397.get(); let t98 = t97.d[10].get(); let t99 = (t98 + (self.g_dt_6399.get() * (0.5 + (m::abs(self.g_WD_6410.get()) * 3.0)))); t97.d[10].set(t99);  };
        { let t100 = self.g_S_6397.get(); let t101 = t100.d[9].get(); let t102 = (t101 + self.g_dt_6399.get()); t100.d[9].set(t102);  };
        if first_7279 {
            i_8_10327 = 0;;
            'l8: while (i_8_10327 < 40) {
                self.g_dt_6399.set(0.1);;
                { let t103 = self.g_S_6397.get(); let t104 = t103.d[1].get(); let t105 = (t104 - (self.g_S_6397.r().d[3].get() * 0.1)); t103.d[1].set(t105);  };
                self.f_ride_1026();
                i_8_10327 = i_8_10327 + 1;
            }
        }
        q_11_10341 = vgf(&self.g_SC_6392.dg(pg_7274).b_.get(), hr_7278);;
        let _ = self.f_go_1030(Sym(160), q_11_10341, 4, 4, 2, first_7279);
        let t106 = self.g_CPX_6453.clone();
        'l9: for k_ in t106.ord.keys(&[Sym(138), Sym(139), Sym(137), Sym(140), Sym(141), Sym(134)]) {
            let on_ = match k_ { _ => !t106.dg(k_).is_nan() };
            if !on_ { continue; }
            n_5_10331 = k_;
            'c9: {
                q_12_10342 = self.g_S_6397.r().m_.r().get((n_5_10331.0 as f64));;
                if ((n_5_10331 == Sym(134)) || (n_5_10331 == Sym(141))) {
                    break 'c9;
                }
                if (self.st.replace(n_5_10331, "2", "") == pg_7274) {
                    if (q_12_10342 > 133.0) {
                        q_12_10342 = { let t107 = (self.g_S_6397.r().m_.get()); let t108 = n_5_10331; let t109 = 135.0; t107.set((t108.0 as f64), t109); t109 };;
                    }
                    { let t110 = (self.g_S_6397.r().m_.get()); let t111 = n_5_10331; let t112 = (q_12_10342 + self.f_clamp_936_2(((self.g_CPX_6453.dg(n_5_10331) + (4.0 * m::sin(((self.g_t_6398.get() * 0.06) + self.g_CPX_6453.dg(n_5_10331))))) - q_12_10342), (-13.0 * self.g_dt_6399.get()), (13.0 * self.g_dt_6399.get()))); t110.set((t111.0 as f64), t112); };
                } else {
                    if (q_12_10342 < 136.0) {
                        self.g_S_6397.r().m_.r().set((n_5_10331.0 as f64), (if (q_12_10342 > -72.0) { (q_12_10342 - (13.0 * self.g_dt_6399.get())) } else { 136.0 }));;
                    }
                }
            }
        }
        { let t113 = self.g_S_6397.get(); let t114 = t113.d[17].get(); let t115 = (t114 + (12.0 * self.g_dt_6399.get())); t113.d[17].set(t115);  };
        if (self.g_S_6397.r().d[17].get() > 190.0) {
            self.g_S_6397.r().d[17].set(-100.0);;
        }
        { let t116 = self.g_S_6397.get(); let t117 = t116.d[13].get(); let t118 = (t117 + self.g_dt_6399.get()); t116.d[13].set(t118);  };
        q_13_10343 = { let t119 = { let t120 = { let t121 = self.g_S_6397.r().d[12].get(); if tr(t121) { ((self.g_S_6397.r().d[13].get() > 8.0) as i64 as f64) } else { t121 } }; if tr(t120) { ((self.g_S_6397.r().d[13].get() < 85.0) as i64 as f64) } else { t120 } }; if tr(t119) { ((hr_7278 == 0.0) as i64 as f64) } else { t119 } };;
        { let t122 = self.g_S_6397.get(); let t123 = self.f_clamp_936_2((self.g_S_6397.r().d[11].get() + (if tr(q_13_10343) { (self.g_dt_6399.get() / 7.0) } else { ((-self.g_dt_6399.get()) / 10.0) })), 0.0, 1.0); t122.d[11].set(t123); };
        if ((self.g_w1_6400.r().d[0].get() * (self.g_D_6394.get() + self.g_U_6395.get())) > 0.6) {
            self.g_S_6397.r().d[18].set(1.0);;
        }
        { let t124 = self.g_S_6397.get(); let t125 = ({ let t126 = self.g_S_6397.r().d[33].get(); if tr(t126) { t126 } else { 0.0 } } + self.f_clamp_936_2((((if tr(self.g_S_6397.r().d[18].get()) { 1 } else { 0 }) as f64) - { let t127 = self.g_S_6397.r().d[33].get(); if tr(t127) { t127 } else { 0.0 } }), ((-self.g_dt_6399.get()) / 4.0), (if first_7279 { 1.0 } else { (self.g_dt_6399.get() / 4.0) }))); t124.d[33].set(t125); };
        self.g_S_6397.r().d[18].set(0.0);;
        self.f_sky_972();
        if tr(self.g_S_6397.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6397.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6394.get(), self.g_U_6395.get(), self.g_N_6396.get()], &self.g_SK_6402.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        self.f_rainbow_977();
        self.f_coast_978();
        self.f_ice_989();
        self.f_rift_992();
        self.f_bergs_982();
        self.f_seaSmoke_1022(0);
        self.f_whale_998();
        self.f_ridges_990(false);
        if ((self.g_w1_6400.r().d[2].get() * self.g_D_6394.get()) > 0.05) {
            self.f_cloudShade_1000((self.g_w1_6400.r().d[2].get() * self.g_D_6394.get()));
        }
        self.f_seaSmoke_1022(1);
        self.f_shade_1019();
        self.f_cracks_994();
        self.f_plates_996(0);
        self.f_ship_1008();
        self.f_bigSlab_997();
        self.f_plates_996(1);
        self.f_foam_1018();
        self.f_scuppers_1017();
        self.f_pool_1020();
        self.f_snakes_999();
        self.f_ridges_990(true);
        self.f_glitter_1024();
        self.f_seaSmoke_1022(2);
        self.f_blizzard_1023();
        self.f_beams_1021();
        self.f_falling_1025();
    }

    fn f___frame_1041(&self, op_7299: f64, t_7300: f64, dt_7301: f64, tod_7302: Sym, wx_7303: Sym, wind_7304: f64, page_7305: Sym, haze_7306: f64, lights_7307: bool, k_7308: f64, tt_7309: f64, p_7310: f64) {
        let mut o_7311: R<S0> = <R<S0>>::u();
        let mut a_7312: R<S1> = <R<S1>>::u();
        let mut q_7313: R<S2> = <R<S2>>::u();
        let mut q_2_10346: R<S2> = <R<S2>>::u();
        let mut q_4_10348: R<S2> = <R<S2>>::u();
        let mut a_2_10349: R<S1> = <R<S1>>::u();
        let mut a_3_10350: R<S1> = <R<S1>>::u();
        let mut a_4_10351: R<S1> = <R<S1>>::u();
        if (op_7299 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jib3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7311 = R::new(S0 { tod_: Cell::new(tod_7302), wx_: Cell::new(wx_7303), wind_: Cell::new(wind_7304), haze_: Cell::new(haze_7306), lights_: Cell::new(lights_7307), future_: Cell::new(wx_7303), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7305) });
        self.g___c_308.t_.set(t_7300);;
        self.g___c_308.dt_.set(dt_7301);;
        if (op_7299 == 1.0) {
            q_7313 = self.f_evCtx_154(&o_7311, &self.g___c_308);;
            a_7312 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7308)), t0_: Cell::new(t_7300), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7309), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7312.clone());;
            if (a_7312.d_.r().start_.get()).some() {
                self.call0((a_7312.d_.r().start_.get()), &a_7312.clone(), &q_7313.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7312.skip_.get());;
            self.g___dur_311.set(a_7312.dur_.get());;
            if a_7312.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7299 == 2.0) {
            a_2_10349 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10349.clone().some() {
                a_2_10349.tt_.set(tt_7309);;
                a_2_10349.p_.set(p_7310);;
                if (a_2_10349.d_.r().draw_.get()).some() {
                    q_2_10346 = self.f_evCtx_154(&o_7311, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_10349.d_.r().draw_.get()), &a_2_10349.clone(), &q_2_10346.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7299 == 3.0) {
            a_3_10350 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10350.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10350.d_.r().end_.get()).some() {
                    q_4_10348 = self.f_evCtx_154(&o_7311, &self.g___c_308);;
                    self.call2((a_3_10350.d_.r().end_.get()), &a_3_10350.clone(), &q_4_10348.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10351 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10351.clone().some() {
            a_4_10351.tt_.set(tt_7309);;
            a_4_10351.p_.set(p_7310);;
        }
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_1029(&self.g___c_308, &o_7311);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1028(&self) {
        if self.g_S_6397.get().some() {
            self.g_S_6397.r().d[18].set(1.0);;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1028 => { self.f_anon_1028(); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1031(&self, e_7289: &R<S23>) -> f64 {
        return e_7289.w_.get();
    }

    fn f_anon_1032(&self, e_7290: &R<S23>) -> f64 {
        return e_7290.z_.get();
    }

    fn f_anon_1033(&self, e_7291: &R<S23>) -> f64 {
        return e_7291.u_.get();
    }

    fn f_anon_1034(&self, e_7292: &R<S23>) -> f64 {
        return e_7292.m_.get();
    }

    fn f_anon_1039(&self, e_7297: &R<S23>) -> f64 {
        return (((e_7297.l_.get()[0] * self.g_D_6394.get()) + (e_7297.l_.get()[1] * self.g_U_6395.get())) + (e_7297.l_.get()[2] * self.g_N_6396.get()));
    }

    fn call3(&self, f_: u16, a0_: &R<S23>) -> f64 {
        match f_ {
            1031 => self.f_anon_1031(a0_),
            1032 => self.f_anon_1032(a0_),
            1033 => self.f_anon_1033(a0_),
            1034 => self.f_anon_1034(a0_),
            1039 => self.f_anon_1039(a0_),
            _ => undef_fn(f_),
        }
    }
}
