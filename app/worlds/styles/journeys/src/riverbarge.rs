// Converted from the JS world "riverbarge" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("riverbarge.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("kingfisher", 800.0, 5.0).ok(|q| (q.day && !q.storm)),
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
    jrb3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jrb3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// tw V0 V md d v cl cv wet slu fld ha sk rb rw rt fq fa fn wh bk tr tq sq gh gq swo lev op ls lt gx lkv b0 b1
    d: [Cell<f64>; 35],
    x: Extra<f64>,
    w_: JC<R<S15>>,
    pr_: JC<R<S16>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    sto_: JC<R<S19>>,
    fo_: JC<Arr<f64>>,
    ct_: JC<R<S20>>,
    sfr_: JC<R<S22>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), sto_: Ld::ld(r), fo_: Ld::ld(r), ct_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 35] = [Sym(248), Sym(249), Sym(88), Sym(250), Sym(102), Sym(120), Sym(251), Sym(141), Sym(147), Sym(142), Sym(144), Sym(145), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 248 => Some(0), 249 => Some(1), 88 => Some(2), 250 => Some(3), 102 => Some(4), 120 => Some(5), 251 => Some(6), 141 => Some(7), 147 => Some(8), 142 => Some(9), 144 => Some(10), 145 => Some(11), 252 => Some(12), 253 => Some(13), 254 => Some(14), 255 => Some(15), 256 => Some(16), 257 => Some(17), 258 => Some(18), 259 => Some(19), 260 => Some(20), 261 => Some(21), 262 => Some(22), 263 => Some(23), 264 => Some(24), 265 => Some(25), 266 => Some(26), 267 => Some(27), 268 => Some(28), 269 => Some(29), 270 => Some(30), 271 => Some(31), 272 => Some(32), 273 => Some(33), 274 => Some(34), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S35>>,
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
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 4] = [Sym(133), Sym(138), Sym(146), Sym(143)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 146 => Some(2), 143 => Some(3), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> f64 { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(156), Sym(155), Sym(133), Sym(138), Sym(146), Sym(143), Sym(135), Sym(148), Sym(134)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 156 => Some(3), 155 => Some(4), 133 => Some(5), 138 => Some(6), 146 => Some(7), 143 => Some(8), 135 => Some(9), 148 => Some(10), 134 => Some(11), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S15 {
    /// storm rain downpour fog sleet lightning clear partly windy hail cloudy snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 12] = [Sym(134), Sym(133), Sym(138), Sym(155), Sym(143), Sym(148), Sym(136), Sym(140), Sym(137), Sym(146), Sym(156), Sym(135)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 133 => Some(1), 138 => Some(2), 155 => Some(3), 143 => Some(4), 148 => Some(5), 136 => Some(6), 140 => Some(7), 137 => Some(8), 146 => Some(9), 156 => Some(10), 135 => Some(11), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// rain downpour hail storm sleet snow
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 6] = [Sym(133), Sym(138), Sym(146), Sym(134), Sym(143), Sym(135)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 146 => Some(2), 134 => Some(3), 143 => Some(4), 135 => Some(5), _ => None } }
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
static K_S17: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(156), Sym(155), Sym(133), Sym(138), Sym(146), Sym(143), Sym(135), Sym(148), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 156 => Some(3), 155 => Some(4), 133 => Some(5), 138 => Some(6), 146 => Some(7), 143 => Some(8), 135 => Some(9), 148 => Some(10), 134 => Some(11), _ => None } }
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
    x_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r) } } }
pub struct S20 {
    m_: Cell<Sym>,
    x_: Cell<f64>,
    d_: Cell<f64>,
    t_: Cell<f64>,
    n_: Cell<Sym>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), x_: Ld::ld(r), d_: Ld::ld(r), t_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S21 {
    /// clear partly cloudy fog lightning
    d: [Cell<Sym>; 5],
    x: Extra<Sym>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 5] = [Sym(136), Sym(140), Sym(156), Sym(155), Sym(148)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 156 => Some(2), 155 => Some(3), 148 => Some(4), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Sym { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S23 {
    /// partly partly2 windy windy2
    d: [JC<R<S24>>; 4],
    x: Extra<R<S24>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 4] = [Sym(140), Sym(186), Sym(137), Sym(187)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 140 => Some(0), 186 => Some(1), 137 => Some(2), 187 => Some(3), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> R<S24> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S24>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    x_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
    b_: JC<Arr<[f64; 2]>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), t_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S25 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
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
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 7] = [Sym(156), Sym(133), Sym(138), Sym(146), Sym(143), Sym(135), Sym(134)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 156 => Some(0), 133 => Some(1), 138 => Some(2), 146 => Some(3), 143 => Some(4), 135 => Some(5), 134 => Some(6), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S31 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: JC<Arr<f64>>,
    _5_: JC<Arr<f64>>,
    _6_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
pub struct S32 {
    /// w s k r
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 4] = [Sym(121), Sym(117), Sym(109), Sym(116)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 117 => Some(1), 109 => Some(2), 116 => Some(3), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// a b w e
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 4] = [Sym(99), Sym(100), Sym(121), Sym(103)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), 121 => Some(2), 103 => Some(3), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    curl_: JC<Arr<Sym>>,
    up_: JC<Arr<Sym>>,
    w0_: JC<Arr<Sym>>,
    w1_: JC<Arr<Sym>>,
    sit_: JC<Arr<Sym>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { curl_: Ld::ld(r), up_: Ld::ld(r), w0_: Ld::ld(r), w1_: Ld::ld(r), sit_: Ld::ld(r) } } }
pub struct S35 {
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 {  } } }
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
    g_GQ_6370: JC<Arr<R<S14>>>,
    g_OY_6375: Cell<i64>,
    g_HOUR_6385: R<S12>,
    g_SC_6386: R<S13>,
    g_PN_6387: Arr<Sym>,
    g_OPEN_6388: R<S17>,
    g_D_6389: Cell<f64>,
    g_U_6390: Cell<f64>,
    g_N_6391: Cell<f64>,
    g_S_6392: JC<R<S7>>,
    g_t_6393: Cell<f64>,
    g_dt_6394: Cell<f64>,
    g_w1_6395: JC<R<S15>>,
    g_pr_6396: JC<R<S16>>,
    g_SK_6397: JC<Arr<Arr<f64>>>,
    g_AMB_6398: JC<Arr<f64>>,
    g_DAMB_6399: JC<Arr<f64>>,
    g_WQ_6400: JC<Arr<f64>>,
    g_LMP_6401: Cell<f64>,
    g_HZ_6402: Cell<f64>,
    g_HZC_6403: JC<Arr<f64>>,
    g_SUN_6404: Cell<f64>,
    g_MOON_6405: Cell<f64>,
    g_WD_6406: Cell<f64>,
    g_LC_6407: JC<NMap<Arr<f64>>>,
    g_RC_6408: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6409: JC<Arr<f64>>,
    g_RIA_6410: Cell<f64>,
    g_EDGE_6411: Cell<f64>,
    g_BY_6412: Cell<f64>,
    g_cv_6413: Cell<f64>,
    g_slu_6414: Cell<f64>,
    g_fld_6415: Cell<f64>,
    g_chop_6416: Cell<f64>,
    g_fl_6417: Cell<f64>,
    g_NLIT_6418: Cell<f64>,
    g_CLOUD_6430: R<S23>,
    g_EDGEP_6431: R<S29>,
    g_CN_6434: Arr<Sym>,
    g_CP_6437: Arr<[f64; 2]>,
    g_MID_6440: Arr<R<S30>>,
    g_TREE_6447: JC<Arr<R<S25>>>,
    g_GRN_6448: Arr<Arr<Arr<f64>>>,
    g_MAP_6461: Arr<R<S31>>,
    g_BRG_6463: Arr<[f64; 3]>,
    g_USZ_6482: JC<Arr<f64>>,
    g_STONE_6487: Arr<Arr<Arr<f64>>>,
    g_SNAP_6497: Ta<u8>,
    g_X0_6501: Arr<f64>,
    g_X1_6502: Arr<f64>,
    g_LEM_6511: JC<R<S25>>,
    g_CATP_6516: R<S34>,
    g_STK_6520: Arr<Arr<Arr<Sym>>>,
    g_WET_6530: R<S21>,
}
impl Core for W {
    const ID: &'static str = "riverbarge";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_GQ_6370: Ld::ld(r), g_OY_6375: Ld::ld(r), g_HOUR_6385: Ld::ld(r), g_SC_6386: Ld::ld(r), g_PN_6387: Ld::ld(r), g_OPEN_6388: Ld::ld(r), g_D_6389: Ld::ld(r), g_U_6390: Ld::ld(r), g_N_6391: Ld::ld(r), g_S_6392: Ld::ld(r), g_t_6393: Ld::ld(r), g_dt_6394: Ld::ld(r), g_w1_6395: Ld::ld(r), g_pr_6396: Ld::ld(r), g_SK_6397: Ld::ld(r), g_AMB_6398: Ld::ld(r), g_DAMB_6399: Ld::ld(r), g_WQ_6400: Ld::ld(r), g_LMP_6401: Ld::ld(r), g_HZ_6402: Ld::ld(r), g_HZC_6403: Ld::ld(r), g_SUN_6404: Ld::ld(r), g_MOON_6405: Ld::ld(r), g_WD_6406: Ld::ld(r), g_LC_6407: Ld::ld(r), g_RC_6408: Ld::ld(r), g_RIM_6409: Ld::ld(r), g_RIA_6410: Ld::ld(r), g_EDGE_6411: Ld::ld(r), g_BY_6412: Ld::ld(r), g_cv_6413: Ld::ld(r), g_slu_6414: Ld::ld(r), g_fld_6415: Ld::ld(r), g_chop_6416: Ld::ld(r), g_fl_6417: Ld::ld(r), g_NLIT_6418: Ld::ld(r), g_CLOUD_6430: Ld::ld(r), g_EDGEP_6431: Ld::ld(r), g_CN_6434: Ld::ld(r), g_CP_6437: Ld::ld(r), g_MID_6440: Ld::ld(r), g_TREE_6447: Ld::ld(r), g_GRN_6448: Ld::ld(r), g_MAP_6461: Ld::ld(r), g_BRG_6463: Ld::ld(r), g_USZ_6482: Ld::ld(r), g_STONE_6487: Ld::ld(r), g_SNAP_6497: Ld::ld(r), g_X0_6501: Ld::ld(r), g_X1_6502: Ld::ld(r), g_LEM_6511: Ld::ld(r), g_CATP_6516: Ld::ld(r), g_STK_6520: Ld::ld(r), g_WET_6530: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1065(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8675: i64 = 0;
        let mut k_3_8676: i64 = 0;
        let mut k_4_8677: i64 = 0;
        let mut i_2_8678: i64 = 0;
        let mut i_3_8679: i64 = 0;
        let mut i_4_8680: i64 = 0;
        let mut p_2_8685: i64 = 0;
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
        i_2_8678 = 0;;
        'l2: while (i_2_8678 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8678 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8678 = i_2_8678 + 1;
        }
        i_3_8679 = 0;;
        'l3: while (i_3_8679 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8679 = i_3_8679 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8680 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8680 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8680 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8680; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8680, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8680, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8675 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8680; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8675) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8676 = (H_3761.geti(i_4_8680) - p_3765);;
                    k_4_8677 = (if (k_3_8676 < (-1)) { 0 } else { (if (k_3_8676 < 0) { 1 } else { (if (k_3_8676 == 0) { 2 } else { (if (k_3_8676 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8685 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8680; let t6 = self.f_sym_594((4096 + (((p_2_8685 * 5) + k_4_8677) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_clamp_936_0(&self, v_6538: f64, a_6539: i64, b_6540: i64) -> f64 {
        return (if (v_6538 < (a_6539 as f64)) { (a_6539 as f64) } else { (if (v_6538 > (b_6540 as f64)) { (b_6540 as f64) } else { v_6538 }) });
    }

    fn f_hsh_938_0(&self, n_6544: i64) -> f64 {
        let mut n_2_10021: f64 = f64::NAN;
        n_2_10021 = (m::sin((((n_6544 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10021 - (i64f(m::floor(n_2_10021)) as f64));
    }

    fn f_lerp_937_0(&self, a_6541: f64, b_6542: f64, t_6543: f64) -> f64 {
        return (a_6541 + ((b_6542 - a_6541) * t_6543));
    }

    fn f_n1_949_0(&self, x_6615: f64, s_6616: i64) -> f64 {
        let mut i_6617: i64 = 0;
        let mut f_6618: f64 = f64::NAN;
        let mut f_2_10046: f64 = f64::NAN;
        i_6617 = i64f(m::floor(x_6615));
        f_6618 = (x_6615 - (i_6617 as f64));
        f_2_10046 = ((f_6618 * f_6618) * (3.0 - (2.0 * f_6618)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((i_6617 + (s_6616 * 131))), self.f_hsh_938_0(((i_6617 + 1) + (s_6616 * 131))), f_2_10046);
    }

    fn f_growTree_973(&self, w_6788: i64, h_6789: i64, sd_6790: i64, tr_6791: i64) -> R<S25> {
        let mut m_6792: Ta<u8> = <Ta<u8>>::u();
        let mut x_6793: i64 = 0;
        let mut y_6794: i64 = 0;
        let mut dx_6795: f64 = f64::NAN;
        let mut dy_6796: f64 = f64::NAN;
        let mut d_6797: f64 = f64::NAN;
        let mut v_6798: f64 = f64::NAN;
        let mut hh_6799: i64 = 0;
        let mut c_6800: f64 = f64::NAN;
        let mut y_2_10124: i64 = 0;
        let mut y_3_10125: i64 = 0;
        let mut x_3_10127: i64 = 0;
        let mut x_4_10128: i64 = 0;
        let mut d_3_10132: i64 = 0;
        m_6792 = Ta::<u8>::new(((w_6788 * h_6789) as f64));
        hh_6799 = (h_6789 - tr_6791);
        c_6800 = (((w_6788 - 1) as f64) / 2.0);
        y_6794 = 0;;
        'l1: while (y_6794 < hh_6799) {
            x_6793 = 0;;
            'l2: while (x_6793 < w_6788) {
                'c2: {
                    dx_6795 = (((x_6793 as f64) - c_6800) / ((w_6788 as f64) / 2.0));;
                    dy_6796 = (((y_6794 as f64) - ((hh_6799 as f64) * 0.54)) / ((hh_6799 as f64) * 0.54));;
                    d_6797 = (((((dx_6795 * dx_6795) * (if (w_6788 < 10) { (0.9 + (3.6 * self.f_clamp_936_0(((-dy_6796) - 0.1), 0, 1))) } else { 1.0 })) + ((dy_6796 * dy_6796) * 0.94)) + (0.62 * (self.f_n1_949_0((((x_6793 as f64) / 2.6) + ((y_6794 as f64) * 0.21)), sd_6790) - 0.5))) + (0.5 * (self.f_n1_949_0((((y_6794 as f64) / 2.2) - ((x_6793 as f64) * 0.17)), (sd_6790 + 3)) - 0.42)));;
                    if (d_6797 > 0.88) {
                        break 'c2;
                    }
                    v_6798 = ((((-dx_6795) * 0.55) - (dy_6796 * 0.55)) + (0.9 * (self.f_n1_949_0((((x_6793 as f64) / 3.0) + ((i64f(m::floor(((y_6794 as f64) / 3.0))) as f64) * 1.7)), (sd_6790 + 7)) - 0.5)));;
                    m_6792.seti(((y_6794 * w_6788) + x_6793), (if (v_6798 > 0.24) { 1 } else { (if (v_6798 > (-0.24)) { 2 } else { 3 }) }));;
                }
                x_6793 = x_6793 + 1;
            }
            y_6794 = y_6794 + 1;
        }
        y_2_10124 = i64f(m::floor(((hh_6799 as f64) * 0.6)));;
        'l3: while (y_2_10124 >= 0) {
            x_3_10127 = 0;;
            'l4: while (x_3_10127 < w_6788) {
                if ((((m_6792.geti(((y_2_10124 * w_6788) + x_3_10127)) != 0) && !(m_6792.geti((((y_2_10124 + 1) * w_6788) + x_3_10127)) != 0)) && !(((x_3_10127 != 0) && (m_6792.geti(((((y_2_10124 + 1) * w_6788) + x_3_10127) - 1)) != 0)) && (m_6792.geti((((y_2_10124 * w_6788) + x_3_10127) - 1)) != 0))) && !(((x_3_10127 < (w_6788 - 1)) && (m_6792.geti(((((y_2_10124 + 1) * w_6788) + x_3_10127) + 1)) != 0)) && (m_6792.geti((((y_2_10124 * w_6788) + x_3_10127) + 1)) != 0))) {
                    m_6792.seti(((y_2_10124 * w_6788) + x_3_10127), 0);;
                }
                x_3_10127 = x_3_10127 + 1;
            }
            y_2_10124 = y_2_10124 - 1;
        }
        d_3_10132 = (if (w_6788 > 12) { 3 } else { (if (w_6788 > 6) { 2 } else { 1 }) });;
        y_3_10125 = i64f(m::floor(((hh_6799 as f64) * 0.8)));;
        'l5: while (y_3_10125 < h_6789) {
            x_4_10128 = 0;;
            'l6: while (x_4_10128 < d_3_10132) {
                if (!(m_6792.geti((((y_3_10125 * w_6788) + i64f(m::floor(c_6800))) + x_4_10128)) != 0) || (y_3_10125 >= (hh_6799 - 1))) {
                    m_6792.seti((((y_3_10125 * w_6788) + i64f(m::floor(c_6800))) + x_4_10128), 4);;
                }
                x_4_10128 = x_4_10128 + 1;
            }
            y_3_10125 = y_3_10125 + 1;
        }
        return R::new(S25 { w_: Cell::new((w_6788 as f64)), h_: Cell::new((h_6789 as f64)), m_: JC::new(m_6792.clone()) });
    }

    fn f_setup_1043(&self, c_7342: &R<S8>, pg_7343: Sym, hr_7344: f64) -> R<S7> {
        let mut i_7345: i64 = 0;
        let mut n_7346: Sym = Sym(0);
        let mut s_7347: R<S7> = <R<S7>>::u();
        let mut i_2_10431: i64 = 0;
        s_7347 = { let t0 = c_7342.st_.get(); let t1 = { let t2: R<S15> = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t3: R<S16> = R::new(S16 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t4: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t5: Sym = pg_7343; let t6: f64 = 99.0; let t7: f64 = (vgf(&self.g_OPEN_6388.dg(pg_7343), hr_7344) + 1e-9); let t8: f64 = vgf(&self.g_OPEN_6388.dg(pg_7343), hr_7344); let t9: f64 = 0.0; let t10: f64 = 1e-9; let t11: f64 = (self.g_SC_6386.dg(pg_7343).v_.get() + 1e-9); let t12: f64 = 1e-9; let t13: NMap<f64> = <NMap<f64>>::of(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 0.0; let t17: f64 = 0.0; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 0.0; let t21: f64 = 0.0; let t22: f64 = 0.0; let t23: f64 = 2.2; let t24: f64 = 0.0; let t25: f64 = 0.0; let t26: f64 = 0.2; let t27: f64 = 0.1; let t28: f64 = (-60.01); let t29: f64 = 6.0; let t30: R<S19> = R::new(S19 { x_: Cell::new(200.01) }); let t31: f64 = 9.0; let t32: f64 = (-60.01); let t33: f64 = 1.0; let t34: f64 = 1.0; let t35: Arr<f64> = (if (pg_7343 == Sym(138)) { Arr::<f64>::of(vec![96.1, 10.1, 150.1]) } else { Arr::<f64>::of(vec![-60.0, -60.0, -60.0]) }); let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: f64 = (false as i64 as f64); let t42: f64 = -999.0; let t43: f64 = -999.0; let t45: R<S20> = R::new(S20 { m_: Cell::new({ let t44 = self.g_WET_6530.dg(pg_7343); if t44.some() { t44 } else { Sym(139) } }), x_: Cell::new(63.01), d_: Cell::new(-1.0), t_: Cell::new(9.01), n_: Cell::new(Sym(1)) }); R::new(S7 { d: [Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43)], x: Default::default(), w_: JC::new(t2), pr_: JC::new(t3), h_: JC::new(t4), pg_: Cell::new(t5), m_: JC::new(t13), sto_: JC::new(t30), fo_: JC::new(t35), ct_: JC::new(t45), sfr_: JC::new(<R<S22>>::u()) }) }; t0.jrb3_.set(t1.clone()); t1 };
        i_7345 = 0;;
        'l1: while (i_7345 < 12) {
            { let t46 = s_7347.w_.get(); let t47 = self.g_PN_6387.get(i_7345); let t48 = { let t49 = s_7347.pr_.get(); let t50 = self.g_PN_6387.get(i_7345); let t51 = ((if (self.g_PN_6387.get(i_7345) == pg_7343) { 1 } else { 0 }) as f64); t49.ds(t50, t51); t51 }; t46.ds(t47, t48); };
            i_7345 = i_7345 + 1;
        }
        s_7347.h_.r().setf(hr_7344, 1.0);;
        i_2_10431 = 0;;
        'l2: while (i_2_10431 < self.g_CN_6434.len()) {
            n_7346 = self.g_CN_6434.get(i_2_10431);;
            { let t52 = s_7347.m_.get(); let t53 = n_7346; let t54 = (if (self.st.replace(n_7346, "2", "") == pg_7343) { self.g_CLOUD_6430.dg(n_7346).x_.get() } else { 132.0 }); t52.set((t53.0 as f64), t54); };
            i_2_10431 = i_2_10431 + 1;
        }
        if !self.g_LEM_6511.get().some() {
            self.g_LEM_6511.set(self.f_growTree_973(13, 17, 31, 4));;
        }
        return s_7347.clone();
    }

    fn f_clamp_936_1(&self, v_6538: f64, a_6539: f64, b_6540: f64) -> f64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_sm_948(&self, q_6614: f64) -> f64 {
        let mut q_2_10045: f64 = f64::NAN;
        q_2_10045 = self.f_clamp_936_1(q_6614, 0.0, 1.0);;
        return ((q_2_10045 * q_2_10045) * (3.0 - (2.0 * q_2_10045)));
    }

    fn f_go_1044_0(&self, k_7348: Sym, to_7349: f64, up_7350: i64, dn_7351: i64, dly_7352: i64, first_7353: bool) -> f64 {
        if first_7353 {
            self.g_S_6392.r().ds(k_7348, to_7349);;
        } else {
            if (self.g_S_6392.r().dg(k_7348) < to_7349) {
                if (self.g_S_6392.r().d[0].get() > ({ let t0 = dly_7352; if (t0 != 0) { t0 } else { 0 } } as f64)) {
                    self.g_S_6392.r().ds(k_7348, m::min(to_7349, (self.g_S_6392.r().dg(k_7348) + (self.g_dt_6394.get() / (up_7350 as f64)))));;
                }
            } else {
                self.g_S_6392.r().ds(k_7348, m::max(to_7349, (self.g_S_6392.r().dg(k_7348) - (self.g_dt_6394.get() / (dn_7351 as f64)))));;
            }
        }
        return self.g_S_6392.r().dg(k_7348);
    }

    fn f_mixw_952(&self, f_6632: u16) -> f64 {
        let mut r_6633: f64 = f64::NAN;
        let mut i_6634: i64 = 0;
        let mut v_6635: f64 = f64::NAN;
        r_6633 = 0.0;
        i_6634 = 0;;
        'l1: while (i_6634 < 12) {
            if tr({ let a_ = self.g_w1_6395.r().dg(self.g_PN_6387.get(i_6634)); v_6635 = a_; a_ }) {
                r_6633 = (r_6633 + (self.call3(f_6632, &(self.g_SC_6386.dg(self.g_PN_6387.get(i_6634)))) * v_6635));;
            }
            i_6634 = i_6634 + 1;
        }
        return r_6633;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_953(&self, f_6636: &FnV<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6637: f64 = f64::NAN;
        let mut g_6638: f64 = f64::NAN;
        let mut b_6639: f64 = f64::NAN;
        let mut i_6640: i64 = 0;
        let mut j_6641: i64 = 0;
        let mut v_6642: f64 = f64::NAN;
        let mut e_6643: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6644: f64 = f64::NAN;
        let mut hw_6645: [f64; 3] = <[f64; 3]>::u();
        let mut c_6646: Arr<f64> = <Arr<f64>>::u();
        r_6637 = 0.0;
        g_6638 = 0.0;
        b_6639 = 0.0;
        hw_6645 = [self.g_D_6389.get(), self.g_U_6390.get(), self.g_N_6391.get()];
        i_6640 = 0;;
        'l1: while (i_6640 < 12) {
            if tr({ let a_ = self.g_w1_6395.r().dg(self.g_PN_6387.get(i_6640)); v_6642 = a_; a_ }) {
                e_6643 = (f_6636.f())(self, &(self.g_SC_6386.dg(self.g_PN_6387.get(i_6640))));;
                j_6641 = 0;;
                'l2: while (j_6641 < 3) {
                    if tr({ let a_ = (vg(&hw_6645, j_6641) * v_6642); q_6644 = a_; a_ }) {
                        c_6646 = self.f_C_1(&e_6643.get(j_6641));
                        r_6637 = (r_6637 + (c_6646.get(0) * q_6644));;
                        g_6638 = (g_6638 + (c_6646.get(1) * q_6644));;
                        b_6639 = (b_6639 + (c_6646.get(2) * q_6644));;
                    }
                    j_6641 = j_6641 + 1;
                }
            }
            i_6640 = i_6640 + 1;
        }
        return Arr::<f64>::of(vec![r_6637, g_6638, b_6639]);
    }

    fn f_mix_939(&self, a_6545: &Arr<f64>, b_6546: &Arr<f64>, t_6547: f64) -> Arr<f64> {
        let mut a_6545 = a_6545.clone();
        let mut b_6546 = b_6546.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6545.get(0) + ((b_6546.get(0) - a_6545.get(0)) * t_6547)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6545.get(1) + ((b_6546.get(1) - a_6545.get(1)) * t_6547)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6545.get(2) + ((b_6546.get(2) - a_6545.get(2)) * t_6547)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_hsh_938_1(&self, n_6544: f64) -> f64 {
        let mut n_2_10021: f64 = f64::NAN;
        n_2_10021 = (m::sin(((n_6544 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10021 - (i64f(m::floor(n_2_10021)) as f64));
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

    fn f_make_595(&self, c_3777: &R<S26>) -> R<S22> {
        let mut f_3778: R<S22> = <R<S22>>::u();
        f_3778 = R::new(S22 { m_: JC::new(<R<S27>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(152)) { 1.0 } else { (if (c_3777.size_.get() == Sym(153)) { 0.66 } else { (if (c_3777.size_.get() == Sym(150)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8688: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8688 = (K_3783 - 1);;
        'l2: while (i_2_8688 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8688) * ((i_2_8688 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8688);;
            o_3795.set(i_2_8688, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8688 = i_2_8688 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(154) } };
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
        let mut j_2_8672: i64 = 0;
        let mut f_2_8673: f64 = f64::NAN;
        let mut g_2_8674: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8673 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8674 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8672 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8673)) + (l_g_NZ_3703.get((a_3745 + j_2_8672)) * f_2_8673)) * (1.0 - g_2_8674)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8673)) + (l_g_NZ_3703.get((b_3746 + j_2_8672)) * f_2_8673)) * g_2_8674));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S22>) {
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
        let mut m_3824: R<S27> = <R<S27>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8691: i64 = 0;
        let mut y_3_8692: i64 = 0;
        let mut y_4_8693: i64 = 0;
        let mut y_5_8694: i64 = 0;
        let mut y_6_8695: i64 = 0;
        let mut x_3_8697: i64 = 0;
        let mut x_4_8698: i64 = 0;
        let mut x_5_8699: i64 = 0;
        let mut d_3_8701: f64 = f64::NAN;
        let mut c_3_8703: i64 = 0;
        let mut c_4_8704: i64 = 0;
        let mut c_5_8705: i64 = 0;
        let mut b_3_8707: f64 = f64::NAN;
        let mut a_3_8709: f64 = f64::NAN;
        let mut a_4_8710: f64 = f64::NAN;
        let mut i_3_8712: i64 = 0;
        let mut i_4_8713: i64 = 0;
        let mut i_5_8714: i64 = 0;
        let mut p_3_8716: i64 = 0;
        let mut p_4_8717: f64 = f64::NAN;
        let mut j_3_8719: i64 = 0;
        let mut j_4_8720: i64 = 0;
        let mut q_3_8722: i64 = 0;
        let mut q_4_8723: f64 = f64::NAN;
        let mut g_3_8725: i64 = 0;
        let mut g_4_8726: f64 = f64::NAN;
        let mut g_5_8727: f64 = f64::NAN;
        let mut g_6_8728: f64 = f64::NAN;
        let mut g_7_8729: f64 = f64::NAN;
        let mut g_8_8730: f64 = f64::NAN;
        let mut e_3_8732: f64 = f64::NAN;
        let mut e_4_8733: R<S28> = <R<S28>>::u();
        let mut hi_3_8736: f64 = f64::NAN;
        let mut lo_3_8738: f64 = f64::NAN;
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
                g_3_8725 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8725, (a_3813 / d_3816));;
                    H_3822.set(g_3_8725, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8725, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8732 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8732 > 1.01) {
            i_3_8712 = 0;;
            'l5: while (i_3_8712 < A_3821.len()) {
                { let t0 = i_3_8712; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8712) - 0.45) * e_3_8732)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8712; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8712) - 0.4) * e_3_8732)), 0, 1); U_3823.set(t2, t3); };
                i_3_8712 = i_3_8712 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S27 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S28>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8697 = 0;;
        'l6: while (x_3_8697 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8697; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8697; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8691 = 0;;
            'l7: while (y_2_8691 < h_3806) {
                if (A_3821.get(((((y_2_8691 + 1) * s_3807) + x_3_8697) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8697) < 0) {
                        m_3824.ty_.r().seti(x_3_8697, y_2_8691);;
                    }
                    m_3824.by_.r().seti(x_3_8697, y_2_8691);;
                }
                y_2_8691 = y_2_8691 + 1;
            }
            x_3_8697 = x_3_8697 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S28>>::of(vec![]));;
        i_4_8713 = 0;;
        'l8: while (i_4_8713 < 2) {
            c_3_8703 = 0;; y_3_8692 = 1;;
            'l9: while (y_3_8692 <= h_3806) {
                if (A_3821.get(((y_3_8692 * s_3807) + (if (i_4_8713 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8703 = c_3_8703 + 1;
                }
                y_3_8692 = y_3_8692 + 1;
            }
            q_3_8722 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8713; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8703 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8703 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8733 = R::new(S28 { p_: JC::new(Ta::<i32>::new(((q_3_8722 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8722 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8722 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8722 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8733.clone());
            d_3_8701 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8713 * 40) as f64));;
            x_4_8698 = 0;;
            'l10: while (x_4_8698 < q_3_8722) {
                u_3802 = (((x_4_8698 as f64) + 0.5) / (q_3_8722 as f64));;
                j_3_8719 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8698 as f64) * 1.35)))));;
                if (i_4_8713 != 0) {
                    j_3_8719 = ((w_3805 - 1) - j_3_8719);;
                }
                g_4_8726 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8709 = self.f_cl_590_2((m::pow(g_4_8726, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8698 as f64) * 0.17) / sx_3803) + d_3_8701), 3.0) * 2.0) + self.f_nz_591(((((x_4_8698 as f64) * 0.45) / sx_3803) + d_3_8701), 9.0))))), 0.05, 1);;
                a_4_8710 = (1.0 - ((1.0 - a_3_8709) * m::min(1.0, ((x_4_8698 as f64) / 3.0))));;
                b_3_8707 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8698 as f64) * 0.09) / sx_3803) + d_3_8701), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8693 = (h_3806 - 1);;
                'l11: while (y_4_8693 >= 0) {
                    if (A_3821.get(((((y_4_8693 + 1) * s_3807) + j_3_8719) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8693 as f64);;
                        }
                        lo_3826 = (y_4_8693 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8693 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8693 = y_4_8693 - 1;
                }
                if ((x_4_8698 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8698 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8733.m_.r().set(x_4_8698, (0.85 * m::min(1.0, (((x_4_8698 + 1) as f64) / 4.0))));;
                y_5_8694 = 0;;
                'l12: while (y_5_8694 < h_3806) {
                    'c12: {
                        g_5_8727 = (b_3_8707 + ((((y_5_8694 as f64) + 0.5) - b_3_8707) / (if ((y_5_8694 as f64) < b_3_8707) { a_4_8710 } else { (0.2 + (0.8 * a_4_8710)) })));;
                        p_3_8716 = i64f(m::floor(g_5_8727));;
                        if (((p_3_8716 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8716 > (-5))) {
                            p_3_8716 = 0;;
                        }
                        c_4_8704 = ((y_5_8694 * q_3_8722) + x_4_8698);;
                        if ((p_3_8716 < 0) || (p_3_8716 >= h_3806)) {
                            e_4_8733.k_.r().seti(c_4_8704, 0);;
                            break 'c12;
                        }
                        e_4_8733.p_.r().seti(c_4_8704, ((p_3_8716 * w_3805) + j_3_8719));;
                        g_6_8728 = ((0.5 + (self.f_nz_591((((((x_4_8698 as f64) * 0.1) / sx_3803) + ((y_5_8694 as f64) * 0.05)) + d_3_8701), ((((y_5_8694 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8698 as f64) * 0.31) / sx_3803) + d_3_8701), ((((y_5_8694 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8733.k_.get(); let t15 = c_4_8704; let t16 = self.f_cl_590_1((((g_6_8728 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8716 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8733.k_.get(); let t18 = c_4_8704; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8698 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8729 = self.f_cl_590_1((((p_3_8716 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8733.v_.get(); let t22 = c_4_8704; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8729)) + (0.4 * self.f_nz_591(((((x_4_8698 as f64) * 0.13) / sx_3803) + d_3_8701), ((((y_5_8694 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8713 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8694 = y_5_8694 + 1;
                }
                x_4_8698 = x_4_8698 + 1;
            }
            i_4_8713 = i_4_8713 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8714 = 0;;
        'l13: while (i_5_8714 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8714)) {
                y_6_8695 = 0;;
                'l14: while (y_6_8695 < h_3806) {
                    'c14: {
                        x_5_8699 = 0;;
                        'l15: while ((x_5_8699 < w_3805) && (A_3821.get((((y_6_8695 + 1) * s_3807) + (if (i_5_8714 != 0) { (w_3805 - x_5_8699) } else { (x_5_8699 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8695 * w_3805) + (if (i_5_8714 != 0) { ((w_3805 - 1) - x_5_8699) } else { x_5_8699 })), 1);;
                            x_5_8699 = x_5_8699 + 1;
                        }
                        if (x_5_8699 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8720 = 0;;
                        'l16: while ((j_4_8720 < 26) && ((x_5_8699 + j_4_8720) < w_3805)) {
                            c_5_8705 = (if (i_5_8714 != 0) { (((w_3805 - 1) - x_5_8699) - j_4_8720) } else { (x_5_8699 + j_4_8720) });;
                            g_8_8730 = ((0.45 + (self.f_nz_591(((((c_5_8705 as f64) * 0.09) / sx_3803) + ((i_5_8714 * 40) as f64)), ((((y_6_8695 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8705 as f64) * 0.3) / sx_3803), ((((y_6_8695 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8695 * w_3805) + c_5_8705); let t26 = m::max(m_3824.F_.r().get(((y_6_8695 * w_3805) + c_5_8705)), (1.0 - self.f_cl_590_1((((j_4_8720 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8730, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8695 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8705 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8695 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8720 = j_4_8720 + 1;
                        }
                    }
                    y_6_8695 = y_6_8695 + 1;
                }
            }
            i_5_8714 = i_5_8714 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8717 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8723 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8717) + (((v3_3801 - 0.5) * q_4_8723) * 0.4)));;
        lo_3_8738 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8736 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8738 = { let a_ = f_3796.rest_.get(); hi_3_8736 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8738, hi_3_8736))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S22>, w_3831: f64, t_3832: f64) -> R<S22> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S27> = <R<S27>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8739: f64 = f64::NAN;
        let mut p_2_8740: i64 = 0;
        let mut p_3_8741: f64 = f64::NAN;
        let mut p_4_8742: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8743: i64 = 0;
        let mut a_3_8744: f64 = f64::NAN;
        let mut u_2_8745: f64 = f64::NAN;
        let mut u_3_8746: f64 = f64::NAN;
        let mut u_4_8747: f64 = f64::NAN;
        let mut i_3_8749: i64 = 0;
        let mut k_3_8751: f64 = f64::NAN;
        let mut k_4_8752: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8739 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8739 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8739) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8739);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8739);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8739 < 0.004)) {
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
        if ((w_2_8739 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8739 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8743 = 0;;
            'l1: while (a_2_8743 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8743 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8740 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8740 > 0) && ((p_2_8740 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8740) - m_3838.ty_.r().geti(p_2_8740)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8743 = a_2_8743 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8741 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8741) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8741) as f64)) + (((m_3838.by_.r().getif(p_3_8741) - m_3838.ty_.r().getif(p_3_8741)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8744 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8742 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8742 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8749 = 0;;
            'l2: while (i_3_8749 < p_4_8742.len()) {
                'c2: {
                    u_2_8745 = (f_3830.ub_.get() - p_4_8742.at(i_3_8749)[0]);;
                    if (u_2_8745 < 0.0) {
                        break 'c2;
                    }
                    u_3_8746 = ((if (u_2_8745 < 0.07) { (u_2_8745 / 0.07) } else { m::exp(((-(u_2_8745 - 0.07)) * 4.2)) }) * p_4_8742.at(i_3_8749)[1]);;
                    if (u_3_8746 >= a_3_8744) {
                        a_3_8744 = u_3_8746;;
                        {  let t16 = ((if (((i_3_8749 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8749) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8749 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8749 = i_3_8749 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8747 = ((f_3830.ub_.get() - p_4_8742.at(1)[0]) - 0.03);;
                k_3_8751 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8747 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8747 < k_3_8751) { 1.0 } else { m::exp(((-(u_4_8747 - k_3_8751)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8752 = (self.f_cl_590_1(((w_2_8739 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8744 < 0.02) { 1e-9 } else { (a_3_8744 * k_4_8752) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8752)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_mood_1045(&self, pg_7354: Sym, hr_7355: f64, first_7356: bool) {
        let mut q_7357: f64 = f64::NAN;
        let mut i_7358: i64 = 0;
        let mut n_7359: Sym = Sym(0);
        let mut sum_7360: f64 = f64::NAN;
        let mut hw_7361: [f64; 3] = <[f64; 3]>::u();
        let mut sf_7362: R<S22> = <R<S22>>::u();
        let mut q_2_10433: f64 = f64::NAN;
        let mut q_3_10434: f64 = f64::NAN;
        let mut q_4_10435: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10436: f64 = f64::NAN;
        let mut i_2_10437: i64 = 0;
        let mut i_3_10438: i64 = 0;
        let mut i_4_10439: i64 = 0;
        let mut i_5_10440: i64 = 0;
        let mut n_3_10442: Sym = Sym(0);
        sum_7360 = 0.0;
        self.g_w1_6395.set(self.g_S_6392.r().w_.get());;
        self.g_pr_6396.set(self.g_S_6392.r().pr_.get());;
        q_7357 = (self.g_dt_6394.get() / 10.0);;
        i_7358 = 0;;
        'l1: while (i_7358 < 12) {
            n_7359 = self.g_PN_6387.get(i_7358);;
            self.g_w1_6395.r().ds(n_7359, (if (n_7359 == pg_7354) { m::min(1.0, (self.g_w1_6395.r().dg(n_7359) + q_7357)) } else { m::max(0.0, (self.g_w1_6395.r().dg(n_7359) - q_7357)) }));;
            sum_7360 = (sum_7360 + self.g_w1_6395.r().dg(n_7359));;
            i_7358 = i_7358 + 1;
        }
        i_2_10437 = 0;;
        'l2: while (i_2_10437 < 12) {
            { let t0 = self.g_w1_6395.get(); let t1 = self.g_PN_6387.get(i_2_10437); let t2 = t0.dg(t1); let t3 = (t2 / sum_7360); t0.ds(t1, t3);  };
            i_2_10437 = i_2_10437 + 1;
        }
        i_3_10438 = 0;;
        'l3: while (i_3_10438 < 12) {
            n_3_10442 = self.g_PN_6387.get(i_3_10438);;
            self.g_pr_6396.r().ds(n_3_10442, (if (n_3_10442 == pg_7354) { (if (self.g_S_6392.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6396.r().dg(n_3_10442) + (self.g_dt_6394.get() / 8.0))) } else { self.g_pr_6396.r().dg(n_3_10442) }) } else { m::max(0.0, (self.g_pr_6396.r().dg(n_3_10442) - (self.g_dt_6394.get() / 6.0))) }));;
            i_3_10438 = i_3_10438 + 1;
        }
        i_4_10439 = 0;;
        'l4: while (i_4_10439 < 3) {
            { let t4 = (self.g_S_6392.r().h_.get()); let t5 = i_4_10439; let t6 = self.f_clamp_936_0((self.g_S_6392.r().h_.r().get(i_4_10439) + ((if ((i_4_10439 as f64) == hr_7355) { self.g_dt_6394.get() } else { (-self.g_dt_6394.get()) }) / 9.0)), 0, 1); t4.set(t5, t6); };
            i_4_10439 = i_4_10439 + 1;
        }
        q_2_10433 = ((self.g_S_6392.r().h_.r().get(0) + self.g_S_6392.r().h_.r().get(1)) + self.g_S_6392.r().h_.r().get(2));;
        hw_7361 = [(self.g_S_6392.r().h_.r().get(0) / q_2_10433), (self.g_S_6392.r().h_.r().get(1) / q_2_10433), (self.g_S_6392.r().h_.r().get(2) / q_2_10433)];;
        self.g_D_6389.set(self.f_sm_948(hw_7361[0]));;
        self.g_U_6390.set(self.f_sm_948(hw_7361[1]));;
        self.g_N_6391.set(self.f_sm_948(hw_7361[2]));;
        q_3_10434 = ((self.g_D_6389.get() + self.g_U_6390.get()) + self.g_N_6391.get());;
        self.g_D_6389.set((self.g_D_6389.get() / q_3_10434));;
        self.g_U_6390.set((self.g_U_6390.get() / q_3_10434));;
        self.g_N_6391.set((self.g_N_6391.get() / q_3_10434));;
        self.g_cv_6413.set(self.f_go_1044_0(Sym(141), ((if (pg_7354 == Sym(135)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7356));;
        self.g_slu_6414.set(self.f_go_1044_0(Sym(142), ((if (pg_7354 == Sym(143)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7356));;
        self.g_fld_6415.set(self.f_go_1044_0(Sym(144), (if (pg_7354 == Sym(138)) { 1.0 } else { (if (pg_7354 == Sym(134)) { 0.2 } else { 0.0 }) }), 15, 14, 4, first_7356));;
        let _ = self.f_go_1044_0(Sym(145), ((if (pg_7354 == Sym(146)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7356);
        let _ = self.f_go_1044_0(Sym(147), (if (((pg_7354 == Sym(133)) || (pg_7354 == Sym(138))) || (pg_7354 == Sym(134))) { 1.0 } else { (if (pg_7354 == Sym(143)) { 0.5 } else { 0.0 }) }), 8, 16, 4, first_7356);
        self.g_WD_6406.set(self.f_mixw_952(1046));;
        self.g_chop_6416.set(self.f_clamp_936_1(((self.g_WD_6406.get() - 0.38) * 1.45), 0.0, 1.0));;
        self.g_HZ_6402.set(self.f_mixw_952(1047));;
        self.g_SUN_6404.set(self.f_mixw_952(1048));;
        self.g_MOON_6405.set(self.f_mixw_952(1049));;
        self.g_SK_6397.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7367: f64 = b0_;         return self.f_mixc_953(&{ let m_7367 = m_7367.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7368: R<S18> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7368.s_.r().at(0).getf(m_7367), e_7368.s_.r().at(1).getf(m_7367), e_7368.s_.r().at(2).getf(m_7367)]);
 } }); FnV::of(r_) });
 }));;
        self.g_WQ_6400.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7369: R<S18> = a0_.clone();         return e_7369.q_.get();
 } }); FnV::of(r_) }));;
        self.g_AMB_6398.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7370: R<S18> = a0_.clone();         return e_7370.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6399.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7371: R<S18> = a0_.clone();         return e_7371.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6401.set(0.0);;
        i_5_10440 = 0;;
        'l5: while (i_5_10440 < 12) {
            q_4_10435 = (self.g_SC_6386.dg(self.g_PN_6387.get(i_5_10440))).l_.get();;
            self.g_LMP_6401.set((self.g_LMP_6401.get() + (self.g_w1_6395.r().dg(self.g_PN_6387.get(i_5_10440)) * (((q_4_10435[0] * self.g_D_6389.get()) + (q_4_10435[1] * self.g_U_6390.get())) + (q_4_10435[2] * self.g_N_6391.get())))));;
            i_5_10440 = i_5_10440 + 1;
        }
        self.g_NLIT_6418.set(self.f_clamp_936_1(((self.g_U_6390.get() + (self.g_N_6391.get() * 0.85)) + ((self.g_D_6389.get() * ((((self.g_w1_6395.r().d[0].get() + self.g_w1_6395.r().d[1].get()) + self.g_w1_6395.r().d[2].get()) + self.g_w1_6395.r().d[3].get()) + self.g_w1_6395.r().d[4].get())) * 0.75)), 0.0, 1.0));;
        self.g_HZC_6403.set(self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.55));;
        self.g_LC_6407.set(<NMap<Arr<f64>>>::of());;
        self.g_RC_6408.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6409.set((if (self.g_N_6391.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6410.set(m::max(((self.g_U_6390.get() * self.g_SUN_6404.get()) * 0.9), ((self.g_N_6391.get() * self.g_MOON_6405.get()) * 0.6)));;
        if ((pg_7354 == Sym(134)) || (pg_7354 == Sym(148))) {
            { let t7 = self.g_S_6392.get(); let t8 = t7.d[16].get(); let t9 = (t8 - self.g_dt_6394.get()); t7.d[16].set(t9);  };
            if (self.g_S_6392.r().d[16].get() <= 0.0) {
                { let t10 = self.g_S_6392.get(); let t11 = t10.d[18].get(); let n_ = t11 + 1.0; t10.d[18].set(n_);  };
                { let t12 = self.g_S_6392.get(); let t13 = (5.6 + (self.f_hsh_938_1((self.g_S_6392.r().d[18].get() * 3.7)) * 3.0)); t12.d[16].set(t13); };
                self.g_S_6392.r().d[17].set(0.95);;
            }
        }
        self.g_S_6392.r().d[17].set(m::max(0.0, (self.g_S_6392.r().d[17].get() - self.g_dt_6394.get())));;
        q_5_10436 = (if (self.g_S_6392.r().d[17].get() > 0.6) { ((0.95 - self.g_S_6392.r().d[17].get()) / 0.35) } else { (self.g_S_6392.r().d[17].get() / 0.6) });;
        self.g_fl_6417.set((self.f_sm_948(q_5_10436) * (self.g_w1_6395.r().d[0].get() * 0.4)));;
        sf_7362 = { let t14 = self.g_S_6392.r().sfr_.get(); if t14.some() { t14 } else { { let t15 = self.g_S_6392.get(); let t16 = self.f_make_595(&R::new(S26 { id_: Cell::new(Sym(149)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(34.0), top_: Cell::new(2.0), base_: Cell::new(20.0), ground_: Cell::new(32.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(151)), free_: Cell::new([50.0, 100.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(150)) })); t15.sfr_.set(t16.clone()); t16 } } };
        let _ = self.f_step_599(&sf_7362, self.g_w1_6395.r().d[5].get(), self.g_t_6393.get());
        self.g_fl_6417.set(m::max(self.g_fl_6417.get(), sf_7362.flash_.get()));;
        if (self.g_fl_6417.get() > 0.02) {
            { let t17 = self.g_SK_6397.get(); let t18 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![248.0, 244.0, 255.0]), (self.g_fl_6417.get() * 0.4)); t17.set(2, t18); };
            { let t19 = self.g_SK_6397.get(); let t20 = self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![232.0, 224.0, 255.0]), (self.g_fl_6417.get() * 0.12)); t19.set(1, t20); };
        }
        if (self.g_w1_6395.r().d[5].get() > 0.2) {
            self.g_RIA_6410.set(m::max(self.g_RIA_6410.get(), (self.g_w1_6395.r().d[5].get() * (0.3 + (0.7 * self.g_fl_6417.get())))));;
            self.g_RIM_6409.set(self.f_mix_939(&self.g_RIM_6409.get(), &Arr::of(vec![255.0, 244.0, 216.0]), (self.g_w1_6395.r().d[5].get() * 0.7)));;
        }
    }

    fn f_voyage_1055(&self, pg_7372: Sym, first_7373: bool) {
        let mut g_7374: f64 = f64::NAN;
        let mut left_7375: f64 = f64::NAN;
        let mut v_7376: f64 = f64::NAN;
        let mut q_7377: f64 = f64::NAN;
        g_7374 = (((((((self.g_S_6392.r().d[1].get() + 64.0) - 1950.0) + (3600.0 / 2.0)) % 3600.0) + 3600.0) % 3600.0) - (3600.0 / 2.0));
        left_7375 = (g_7374 - 27.0);
        v_7376 = self.g_SC_6386.dg(pg_7372).v_.get();
        { let t0 = self.g_S_6392.get(); let t1 = t0.d[30].get(); let t2 = (t1 + self.g_dt_6394.get()); t0.d[30].set(t2);  };
        if (((self.g_S_6392.r().d[29].get() == 0.0) && (left_7375 > -1.0)) && (left_7375 < 34.0)) {
            v_7376 = self.f_clamp_936_1((left_7375 * 0.35), 0.5, v_7376);;
            if (left_7375 <= 0.15) {
                self.g_S_6392.r().d[29].set(1.0);;
                self.g_S_6392.r().d[30].set(0.0);;
                v_7376 = 0.0;;
            }
        }
        if (self.g_S_6392.r().d[29].get() == 1.0) {
            v_7376 = 0.0;;
            if (self.g_S_6392.r().d[30].get() > 1.6) {
                self.g_S_6392.r().d[27].set(m::min(8.0, (self.g_S_6392.r().d[27].get() + (self.g_dt_6394.get() * 0.95))));;
                if (self.g_S_6392.r().d[27].get() >= 8.0) {
                    self.g_S_6392.r().d[29].set(2.0);;
                    self.g_S_6392.r().d[30].set(0.0);;
                }
            }
        }
        if (self.g_S_6392.r().d[29].get() == 2.0) {
            v_7376 = 0.0;;
            if (self.g_S_6392.r().d[30].get() > 1.0) {
                self.g_S_6392.r().d[28].set(m::min(1.0, (self.g_S_6392.r().d[28].get() + (self.g_dt_6394.get() / 4.5))));;
                if (self.g_S_6392.r().d[28].get() >= 0.92) {
                    self.g_S_6392.r().d[29].set(3.0);;
                }
            }
        }
        if (self.g_S_6392.r().d[29].get() == 3.0) {
            self.g_S_6392.r().d[28].set(m::min(1.0, (self.g_S_6392.r().d[28].get() + (self.g_dt_6394.get() / 4.5))));;
            if (g_7374 < -66.0) {
                self.g_S_6392.r().d[29].set(0.0);;
                self.g_S_6392.r().d[27].set(0.0);;
                self.g_S_6392.r().d[28].set(0.0);;
            }
        }
        { let t3 = self.g_S_6392.get(); let t4 = t3.d[5].get(); let t5 = (t4 + self.f_clamp_936_1((v_7376 - self.g_S_6392.r().d[5].get()), (-5.0 * self.g_dt_6394.get()), (1.6 * self.g_dt_6394.get()))); t3.d[5].set(t5);  };
        if ((self.g_S_6392.r().d[29].get() == 1.0) || (self.g_S_6392.r().d[29].get() == 2.0)) {
            self.g_S_6392.r().d[5].set(0.0);;
        }
        { let t6 = self.g_S_6392.get(); let t7 = t6.d[1].get(); let t8 = (t7 - (self.g_S_6392.r().d[5].get() * self.g_dt_6394.get())); t6.d[1].set(t8);  };
        { let t9 = self.g_S_6392.get(); let t10 = t9.d[4].get(); let t11 = (t10 + (self.g_S_6392.r().d[5].get() * self.g_dt_6394.get())); t9.d[4].set(t11);  };
        if (self.g_S_6392.r().d[1].get() < 0.0) {
            { let t12 = self.g_S_6392.get(); let t13 = t12.d[1].get(); let t14 = (t13 + 3600.0); t12.d[1].set(t14);  };
        }
        self.g_S_6392.r().d[2].set((i64f(m::floor(self.g_S_6392.r().d[1].get())) as f64));;
        { let t15 = self.g_S_6392.get(); let t16 = t15.d[6].get(); let t17 = (t16 + (self.g_dt_6394.get() * (0.5 + (self.g_WD_6406.get() * 3.0)))); t15.d[6].set(t17);  };
        { let t18 = self.g_S_6392.get(); let t19 = t18.d[19].get(); let t20 = (t19 - (self.g_dt_6394.get() * ((0.35 + (self.g_WD_6406.get() * 0.9)) + (self.g_fld_6415.get() * 0.3)))); t18.d[19].set(t20);  };
        { let t21 = self.g_S_6392.get(); let t22 = t21.d[20].get(); let t23 = (t22 + (((self.g_dt_6394.get() * self.g_WD_6406.get()) * self.g_WD_6406.get()) * 3.0)); t21.d[20].set(t23);  };
        q_7377 = ((self.g_S_6392.r().d[5].get() * 1.7) - (self.g_WD_6406.get() * 62.0));;
        if first_7373 {
            self.g_S_6392.r().d[12].set(q_7377);;
        }
        { let t24 = self.g_S_6392.get(); let t25 = t24.d[12].get(); let t26 = (t25 + ((q_7377 - self.g_S_6392.r().d[12].get()) * m::min(1.0, (self.g_dt_6394.get() * 0.8)))); t24.d[12].set(t26);  };
    }

    fn f_sxOf_988_0(&self, X_6919: i64) -> i64 {
        let mut X_2_10160: i64 = 0;
        X_2_10160 = i64f(m::round(((X_6919 as f64) - self.g_S_6392.r().d[2].get())));;
        return (if ((X_2_10160 as f64) < (-3600.0 / 2.0)) { (X_2_10160 + 3600) } else { (if ((X_2_10160 as f64) > (3600.0 / 2.0)) { (X_2_10160 - 3600) } else { X_2_10160 }) });
    }

    fn f_others_1056(&self, pg_7378: Sym, hr_7379: f64, first_7380: bool) {
        let mut i_7381: i64 = 0;
        let mut n_7382: Sym = Sym(0);
        let mut q_7383: f64 = f64::NAN;
        let mut i_2_10443: i64 = 0;
        let mut q_3_10446: bool = false;
        let mut q_4_10447: f64 = f64::NAN;
        let mut q_5_10448: i64 = 0;
        let mut q_6_10449: f64 = f64::NAN;
        i_7381 = 0;;
        'l1: while (i_7381 < self.g_CN_6434.len()) {
            n_7382 = self.g_CN_6434.get(i_7381);;
            q_7383 = self.g_S_6392.r().m_.r().get((n_7382.0 as f64));;
            if (self.st.replace(n_7382, "2", "") == pg_7378) {
                if (q_7383 < -70.0) {
                    q_7383 = 132.0;;
                }
                { let t0 = (self.g_S_6392.r().m_.get()); let t1 = n_7382; let t2 = (q_7383 + self.f_clamp_936_1((self.g_CLOUD_6430.dg(n_7382).x_.get() - q_7383), (-13.0 * self.g_dt_6394.get()), (13.0 * self.g_dt_6394.get()))); t0.set((t1.0 as f64), t2); };
            } else {
                if (q_7383 < 131.0) {
                    self.g_S_6392.r().m_.r().set((n_7382.0 as f64), (if (q_7383 < -72.0) { 132.0 } else { (q_7383 - (13.0 * self.g_dt_6394.get())) }));;
                }
            }
            i_7381 = i_7381 + 1;
        }
        { let t3 = self.g_S_6392.get(); let t4 = t3.d[22].get(); let t5 = (t4 - self.g_dt_6394.get()); t3.d[22].set(t5);  };
        if (self.g_S_6392.r().d[21].get() > ((128 + 80) as f64)) {
            if (self.g_S_6392.r().d[22].get() < 0.0) {
                self.g_S_6392.r().d[21].set(-8.0);;
            }
        } else {
            if ((self.g_S_6392.r().d[21].get() > -50.0) || (self.g_S_6392.r().d[22].get() < 0.0)) {
                if (self.g_S_6392.r().d[21].get() < -20.0) {
                    self.g_S_6392.r().d[21].set(-8.0);;
                }
                { let t6 = self.g_S_6392.get(); let t7 = t6.d[21].get(); let t8 = (t7 + ((15.0 + (self.g_S_6392.r().d[5].get() * 0.3)) * self.g_dt_6394.get())); t6.d[21].set(t8);  };
                if (self.g_S_6392.r().d[21].get() > ((128 + 80) as f64)) {
                    self.g_S_6392.r().d[22].set(17.0);;
                }
            }
        }
        { let t9 = self.g_S_6392.get(); let t10 = t9.d[23].get(); let t11 = (t10 - self.g_dt_6394.get()); t9.d[23].set(t11);  };
        q_3_10446 = ((pg_7378 == Sym(136)) && (hr_7379 < 2.0));;
        if (self.g_S_6392.r().sto_.r().x_.get() < -30.0) {
            self.g_S_6392.r().sto_.r().x_.set(200.0);;
            self.g_S_6392.r().d[23].set(24.0);;
        }
        if ((self.g_S_6392.r().sto_.r().x_.get() < 190.0) || (q_3_10446 && (self.g_S_6392.r().d[23].get() < 0.0))) {
            if (self.g_S_6392.r().sto_.r().x_.get() >= 190.0) {
                self.g_S_6392.r().sto_.r().x_.set(136.0);;
            }
            { let t12 = (self.g_S_6392.r().sto_.get()); let t13 = t12.x_.get(); let t14 = (t13 - (((if q_3_10446 { 9 } else { 17 }) as f64) * self.g_dt_6394.get())); t12.x_.set(t14);  };
        }
        { let t15 = self.g_S_6392.get(); let t16 = t15.d[25].get(); let t17 = (t16 - self.g_dt_6394.get()); t15.d[25].set(t17);  };
        if ((self.g_S_6392.r().d[24].get() > -40.0) || (((pg_7378 == Sym(155)) && (self.g_S_6392.r().d[0].get() > 6.0)) && (self.g_S_6392.r().d[25].get() < 0.0))) {
            if (self.g_S_6392.r().d[24].get() < -40.0) {
                self.g_S_6392.r().d[24].set(-36.0);;
            }
            { let t18 = self.g_S_6392.get(); let t19 = t18.d[24].get(); let t20 = (t19 + (((if (pg_7378 == Sym(155)) { 8 } else { 16 }) as f64) * self.g_dt_6394.get())); t18.d[24].set(t20);  };
            if (self.g_S_6392.r().d[24].get() > ((128 + 34) as f64)) {
                self.g_S_6392.r().d[24].set(-60.0);;
                self.g_S_6392.r().d[25].set(9.0);;
            }
        }
        if (first_7380 && (pg_7378 == Sym(155))) {
            self.g_S_6392.r().d[24].set(-30.0);;
        }
        i_2_10443 = 0;;
        'l2: while (i_2_10443 < 3) {
            q_4_10447 = self.g_S_6392.r().fo_.r().get(i_2_10443);;
            if (q_4_10447 > ((128 + 22) as f64)) {
                q_4_10447 = -60.0;;
            }
            if (((q_4_10447 < -40.0) && (pg_7378 == Sym(138))) && (self.g_S_6392.r().d[0].get() > 7.0)) {
                q_4_10447 = (-26.0 - (((i_2_10443 * 34) as f64) * self.f_hsh_938_1((((i_2_10443 as f64) + self.g_S_6392.r().d[18].get()) + 1.0))));;
            }
            if ((q_4_10447 > -40.0) || (pg_7378 == Sym(138))) {
                q_4_10447 = (q_4_10447 + (17.0 * self.g_dt_6394.get()));;
            }
            if ((q_4_10447 < -26.0) && (pg_7378 != Sym(138))) {
                q_4_10447 = -60.0;;
            }
            self.g_S_6392.r().fo_.r().set(i_2_10443, q_4_10447);;
            i_2_10443 = i_2_10443 + 1;
        }
        q_5_10448 = self.f_sxOf_988_0(690);;
        if ((first_7380 || (q_5_10448 < (-52))) || (q_5_10448 > (128 + 12))) {
            self.g_S_6392.r().d[26].set(((if ((((pg_7378 == Sym(136)) || (pg_7378 == Sym(140))) || (pg_7378 == Sym(156))) || (pg_7378 == Sym(155))) { 1 } else { 0 }) as f64));;
        }
        { let t21 = self.g_S_6392.get(); let t22 = t21.d[15].get(); let t23 = (t22 + self.g_dt_6394.get()); t21.d[15].set(t23);  };
        q_6_10449 = { let t24 = { let t25 = { let t26 = self.g_S_6392.r().d[14].get(); if tr(t26) { ((self.g_S_6392.r().d[15].get() > 8.0) as i64 as f64) } else { t26 } }; if tr(t25) { ((self.g_S_6392.r().d[15].get() < 85.0) as i64 as f64) } else { t25 } }; if tr(t24) { ((hr_7379 == 0.0) as i64 as f64) } else { t24 } };;
        { let t27 = self.g_S_6392.get(); let t28 = self.f_clamp_936_1((self.g_S_6392.r().d[13].get() + (if tr(q_6_10449) { (self.g_dt_6394.get() / 7.0) } else { ((-self.g_dt_6394.get()) / 10.0) })), 0.0, 1.0); t27.d[13].set(t28); };
    }

    fn f_catStep_1031(&self, want_7265: Sym) {
        let mut k_7266: R<S20> = <R<S20>>::u();
        k_7266 = self.g_S_6392.r().ct_.get();
        {  let t0 = k_7266.t_.get(); let t1 = (t0 + self.g_dt_6394.get()); k_7266.t_.set(t1);  };
        'l1: {
            let t2 = k_7266.m_.get();
            let t3 = if t2 == Sym(158) { 0 } else if t2 == Sym(157) { 1 } else if t2 == Sym(159) { 2 } else if t2 == Sym(160) { 3 } else if t2 == Sym(139) { 4 } else { 5 };
            if t3 <= 0 {
                if ((want_7265 != Sym(158)) && (k_7266.t_.get() > 0.6)) {
                    k_7266.m_.set(Sym(159));;
                    k_7266.t_.set(0.0);;
                    k_7266.n_.set((if (want_7265 == Sym(139)) { Sym(160) } else { Sym(157) }));;
                    k_7266.d_.set(-1.0);;
                }
                break 'l1;
            }
            if t3 <= 1 {
                if ((want_7265 != Sym(157)) && (k_7266.t_.get() > 0.6)) {
                    k_7266.m_.set(Sym(159));;
                    k_7266.t_.set(0.0);;
                    k_7266.n_.set((if (want_7265 == Sym(139)) { Sym(160) } else { Sym(158) }));;
                    k_7266.d_.set(-1.0);;
                }
                break 'l1;
            }
            if t3 <= 2 {
                if (k_7266.t_.get() > 0.5) {
                    if ((k_7266.n_.get() == Sym(160)) && (k_7266.d_.get() < 0.0)) {
                        k_7266.d_.set(1.0);;
                        k_7266.t_.set(0.1);;
                    } else {
                        k_7266.m_.set(k_7266.n_.get());;
                        k_7266.t_.set(0.0);;
                    }
                }
                break 'l1;
            }
            if t3 <= 3 {
                k_7266.d_.set(((if (want_7265 == Sym(139)) { 1 } else { (-1) }) as f64));;
                {  let t4 = k_7266.x_.get(); let t5 = (t4 + ((k_7266.d_.get() * 15.0) * self.g_dt_6394.get())); k_7266.x_.set(t5);  };
                if ((k_7266.d_.get() > 0.0) && (k_7266.x_.get() > 110.0)) {
                    k_7266.m_.set(Sym(139));;
                    k_7266.t_.set(0.0);;
                } else {
                    if ((k_7266.d_.get() < 0.0) && (k_7266.x_.get() <= 63.0)) {
                        k_7266.x_.set(63.0);;
                        k_7266.m_.set(Sym(159));;
                        k_7266.t_.set(0.0);;
                        k_7266.n_.set(want_7265);;
                    }
                }
                break 'l1;
            }
            if t3 <= 4 {
                if ((want_7265 != Sym(139)) && (k_7266.t_.get() > 3.0)) {
                    k_7266.m_.set(Sym(160));;
                    k_7266.t_.set(0.0);;
                    k_7266.x_.set(109.0);;
                    k_7266.d_.set(-1.0);;
                }
                break 'l1;
            }
        }
    }

    fn f_rect_941(&self, x_6550: f64, y_6551: f64, w_6552: f64, h_6553: f64, c_6554: &Arr<f64>, a_6555: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6554 = c_6554.clone();
        let mut x0_6556: f64 = f64::NAN;
        let mut y0_6557: f64 = f64::NAN;
        let mut x1_6558: f64 = f64::NAN;
        let mut y1_6559: f64 = f64::NAN;
        let mut i_6560: f64 = f64::NAN;
        let mut j_6561: f64 = f64::NAN;
        let mut p_6562: f64 = f64::NAN;
        let mut r_6563: f64 = f64::NAN;
        let mut g_6564: f64 = f64::NAN;
        let mut b_6565: f64 = f64::NAN;
        let mut j_2_10022: f64 = f64::NAN;
        let mut i_3_10025: f64 = f64::NAN;
        let mut p_3_10027: f64 = f64::NAN;
        x0_6556 = (i64f(m::floor(x_6550)) as f64);
        y0_6557 = ((i64f(m::floor(y_6551)) + self.g_OY_6375.get()) as f64);
        x1_6558 = (x0_6556 + (i64f(m::ceil(w_6552)) as f64));
        y1_6559 = (y0_6557 + (i64f(m::ceil(h_6553)) as f64));
        r_6563 = c_6554.get(0);
        g_6564 = c_6554.get(1);
        b_6565 = c_6554.get(2);
        if (x0_6556 < self.g_clip_6.x0_.get()) {
            x0_6556 = self.g_clip_6.x0_.get();;
        }
        if (y0_6557 < self.g_clip_6.y0_.get()) {
            y0_6557 = self.g_clip_6.y0_.get();;
        }
        if (x1_6558 > self.g_clip_6.x1_.get()) {
            x1_6558 = self.g_clip_6.x1_.get();;
        }
        if (y1_6559 > self.g_clip_6.y1_.get()) {
            y1_6559 = self.g_clip_6.y1_.get();;
        }
        if (a_6555.is_nan() || (a_6555 >= 1.0)) {
            j_6561 = y0_6557;;
            'l1: while (j_6561 < y1_6559) {
                i_6560 = x0_6556;; p_6562 = (((j_6561 * 128.0) + x0_6556) * 3.0);;
                'l2: while (i_6560 < x1_6558) {
                    l_g_fb_5.setf(p_6562, r_6563);;
                    l_g_fb_5.setf((p_6562 + 1.0), g_6564);;
                    l_g_fb_5.setf((p_6562 + 2.0), b_6565);;
                    i_6560 = i_6560 + 1.0; p_6562 = (p_6562 + 3.0);;
                }
                j_6561 = j_6561 + 1.0;
            }
        } else {
            if (a_6555 > 0.0) {
                j_2_10022 = y0_6557;;
                'l3: while (j_2_10022 < y1_6559) {
                    i_3_10025 = x0_6556;; p_3_10027 = (((j_2_10022 * 128.0) + x0_6556) * 3.0);;
                    'l4: while (i_3_10025 < x1_6558) {
                        { let t0 = p_3_10027; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6563 - (l_g_fb_5.getif(p_3_10027) as f64)) * a_6555)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10027 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6564 - (l_g_fb_5.getif((p_3_10027 + 1.0)) as f64)) * a_6555)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10027 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6565 - (l_g_fb_5.getif((p_3_10027 + 2.0)) as f64)) * a_6555)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10025 = i_3_10025 + 1.0; p_3_10027 = (p_3_10027 + 3.0);;
                    }
                    j_2_10022 = j_2_10022 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6571: f64, y_6572: f64, w_6573: f64, c_6574: &Arr<f64>, a_6575: f64) {
        self.f_rect_941(x_6571, y_6572, w_6573, 1.0, &c_6574, a_6575);
    }

    fn f_px_942_0(&self, x_6566: i64, y_6567: i64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = x_6566;;
        y_2_10029 = (y_6567 + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_glow_947_0(&self, cx_6602: f64, cy_6603: i64, r_6604: i64, col_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6607: i64 = 0;
        let mut j_6608: i64 = 0;
        let mut d_6609: i64 = 0;
        let mut x_6610: i64 = 0;
        let mut y_6611: i64 = 0;
        let mut p_6612: i64 = 0;
        let mut r2_6613: i64 = 0;
        let mut cx_2_10036: i64 = 0;
        let mut cy_2_10037: i64 = 0;
        let mut col_2_10038: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10042: f64 = f64::NAN;
        if self.g_GQ_6370.get().some() {
            let _ = self.g_GQ_6370.r().push(R::new(S14 { _0_: Cell::new(cx_6602), _1_: Cell::new((cy_6603 as f64)), _2_: Cell::new((r_6604 as f64)), _3_: JC::new(col_6605.clone()), _4_: Cell::new(a_6606) }));
            return;
        }
        if (a_6606 < 0.02) {
            return;
        }
        col_2_10038 = self.f_C_1(&col_6605);;
        cx_2_10036 = i64f(m::round(cx_6602));;
        cy_2_10037 = (cy_6603 + self.g_OY_6375.get());;
        r2_6613 = (r_6604 * r_6604);
        j_6608 = (-r_6604);;
        'l1: while (j_6608 <= r_6604) {
            'c1: {
                y_6611 = (cy_2_10037 + j_6608);;
                if ((y_6611 < 0) || (y_6611 >= 64)) {
                    break 'c1;
                }
                i_6607 = (-r_6604);;
                'l2: while (i_6607 <= r_6604) {
                    'c2: {
                        x_6610 = (cx_2_10036 + i_6607);;
                        d_6609 = ((i_6607 * i_6607) + (j_6608 * j_6608));;
                        if (((d_6609 > r2_6613) || (x_6610 < 0)) || (x_6610 >= 128)) {
                            break 'c2;
                        }
                        d_2_10042 = (a_6606 * (1.0 - (m::sqrt((d_6609 as f64)) / (r_6604 as f64))));;
                        p_6612 = (((y_6611 * 128) + x_6610) * 3);;
                        l_g_fb_5.set(p_6612, m::min(255.0, ((l_g_fb_5.geti(p_6612) as f64) + (col_2_10038.get(0) * d_2_10042))));;
                        l_g_fb_5.set((p_6612 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6612 + 1)) as f64) + (col_2_10038.get(1) * d_2_10042))));;
                        l_g_fb_5.set((p_6612 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6612 + 2)) as f64) + (col_2_10038.get(2) * d_2_10042))));;
                    }
                    i_6607 = i_6607 + 1;
                }
            }
            j_6608 = j_6608 + 1;
        }
    }

    fn f_disc_945_0(&self, cx_6581: f64, cy_6582: i64, r_6583: i64, c_6584: &Arr<f64>, a_6585: f64) {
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
            self.f_rect_941((cx_6581 - (i_6588 as f64)), ((cy_6582 + j_6587) as f64), (((i_6588 * 2) + 1) as f64), 1.0, &c_6584, a_6585);
            j_6587 = j_6587 + 1;
        }
    }

    fn f_poly_960_0(&self, p_6675: &Arr<[f64; 2]>, x_6676: i64) -> f64 {
        let mut i_6677: i64 = 0;
        i_6677 = 1;
        'l1: while (i_6677 < p_6675.len()) {
            if ((x_6676 as f64) <= p_6675.at(i_6677)[0]) {
                return self.f_lerp_937_0(p_6675.at((i_6677 - 1))[1], p_6675.at(i_6677)[1], (((x_6676 as f64) - p_6675.at((i_6677 - 1))[0]) / (p_6675.at(i_6677)[0] - p_6675.at((i_6677 - 1))[0])));
            }
            i_6677 = i_6677 + 1;
        }
        return p_6675.at((p_6675.len() - 1))[1];
    }

    fn f_n1_949_1(&self, x_6615: f64, s_6616: f64) -> f64 {
        let mut i_6617: i64 = 0;
        let mut f_6618: f64 = f64::NAN;
        let mut f_2_10046: f64 = f64::NAN;
        i_6617 = i64f(m::floor(x_6615));
        f_6618 = (x_6615 - (i_6617 as f64));
        f_2_10046 = ((f_6618 * f_6618) * (3.0 - (2.0 * f_6618)));;
        return self.f_lerp_937_0(self.f_hsh_938_1(((i_6617 as f64) + (s_6616 * 131.0))), self.f_hsh_938_1((((i_6617 + 1) as f64) + (s_6616 * 131.0))), f_2_10046);
    }

    fn f_vl_944_0(&self, x_6576: f64, y_6577: f64, h_6578: i64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941(x_6576, y_6577, 1.0, (h_6578 as f64), &c_6579, a_6580);
    }

    fn f_mass_961(&self, x0_6678: i64, m_6679: &R<S24>, hi_6680: &Arr<f64>, md_6681: &Arr<f64>, lo_6682: &Arr<f64>, n_6683: f64) {
        let mut x_6684: i64 = 0;
        let mut a_6685: i64 = 0;
        let mut b_6686: i64 = 0;
        let mut w_6687: f64 = f64::NAN;
        let mut h_6688: i64 = 0;
        w_6687 = m_6679.t_.r().at((m_6679.t_.r().len() - 1))[0];
        x_6684 = 0;;
        'l1: while ((x_6684 as f64) <= w_6687) {
            'c1: {
                if (((x0_6678 + x_6684) < 0) || ((x0_6678 + x_6684) >= 128)) {
                    break 'c1;
                }
                a_6685 = i64f(m::round(self.f_poly_960_0(&m_6679.t_.get(), x_6684)));;
                b_6686 = i64f(m::round((self.f_poly_960_0(&m_6679.b_.get(), x_6684) + (1.6 * self.f_n1_949_1(((x_6684 as f64) / 7.0), n_6683)))));;
                h_6688 = (b_6686 - a_6685);;
                if (h_6688 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(((x0_6678 + x_6684) as f64), (a_6685 as f64), h_6688, &md_6681, f64::NAN);
                self.f_vl_944_0(((x0_6678 + x_6684) as f64), (a_6685 as f64), h_6688.min((if (h_6688 > 7) { 3 } else { (if (h_6688 > 3) { 2 } else { 1 }) })), &hi_6680, f64::NAN);
                if (h_6688 > 3) {
                    self.f_vl_944_0(((x0_6678 + x_6684) as f64), ((b_6686 - 1.max(i64f(m::round(((h_6688 as f64) * 0.28))))) as f64), 1.max(i64f(m::round(((h_6688 as f64) * 0.28)))), &lo_6682, f64::NAN);
                }
            }
            x_6684 = x_6684 + 1;
        }
    }

    fn f_streaks_959(&self, n_6662: i64, a_6663: f64, col_6664: &Arr<f64>, y0_6665: i64, y1_6666: i64, th_6667: f64, sd_6668: i64) {
        let mut i_6669: i64 = 0;
        let mut L_6670: f64 = f64::NAN;
        let mut x_6671: f64 = f64::NAN;
        let mut y_6672: f64 = f64::NAN;
        let mut b_6673: i64 = 0;
        let mut c_6674: f64 = f64::NAN;
        i_6669 = 0;
        'l1: while (i_6669 < n_6662) {
            L_6670 = (40.0 + (self.f_hsh_938_0(((i_6669 * 3) + sd_6668)) * 46.0));
            x_6671 = ((((((((i_6669 * 53) as f64) + (self.f_hsh_938_0((i_6669 + sd_6668)) * 40.0)) - (self.g_S_6392.r().d[6].get() * (1.2 + (self.f_hsh_938_0((i_6669 * 7)) * 1.1)))) % 210.0) + 210.0) % 210.0) - 80.0);
            y_6672 = ((y0_6665 as f64) + (((y1_6666 - y0_6665) as f64) * self.f_hsh_938_1((((i_6669 as f64) * 5.3) + (sd_6668 as f64)))));
            b_6673 = 0;;
            'l2: while ((b_6673 as f64) < L_6670) {
                c_6674 = ((th_6667 * m::pow(m::sin((((b_6673 as f64) / L_6670) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949_0(((b_6673 as f64) / 9.0), (i_6669 + sd_6668))));;
                if (c_6674 > 0.4) {
                    self.f_vl_944_0((i64f(m::round((x_6671 + (b_6673 as f64)))) as f64), (i64f(m::round(y_6672)) as f64), i64f(m::round(c_6674)), &col_6664, a_6663);
                }
                b_6673 = b_6673 + 1;
            }
            i_6669 = i_6669 + 1;
        }
    }

    fn f_poly_960_1(&self, p_6675: &Arr<[f64; 2]>, x_6676: f64) -> f64 {
        let mut i_6677: i64 = 0;
        i_6677 = 1;
        'l1: while (i_6677 < p_6675.len()) {
            if (x_6676 <= p_6675.at(i_6677)[0]) {
                return self.f_lerp_937_0(p_6675.at((i_6677 - 1))[1], p_6675.at(i_6677)[1], ((x_6676 - p_6675.at((i_6677 - 1))[0]) / (p_6675.at(i_6677)[0] - p_6675.at((i_6677 - 1))[0])));
            }
            i_6677 = i_6677 + 1;
        }
        return p_6675.at((p_6675.len() - 1))[1];
    }

    fn f_sheet_962(&self, n_6689: Sym, a_6690: f64, c_6691: &Arr<f64>, c2_6692: &Arr<f64>, amp_6693: i64) {
        let mut p_6694: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6695: i64 = 0;
        let mut y_6696: i64 = 0;
        let mut u_6697: i64 = 0;
        p_6694 = self.g_EDGEP_6431.dg(n_6689);
        if (a_6690 < 0.02) {
            return;
        }
        x_6695 = 0;;
        'l1: while (x_6695 < 128) {
            'c1: {
                y_6696 = i64f(m::round(((self.f_poly_960_1(&p_6694, (x_6695 as f64)) + ((amp_6693 as f64) * (self.f_n1_949_0((((x_6695 as f64) + (self.g_S_6392.r().d[6].get() * 1.6)) / 15.0), 31) - 0.5))) - ((1.0 - self.f_sm_948(a_6690)) * 30.0))));;
                if (y_6696 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0((x_6695 as f64), 0.0, y_6696, &c_6691, f64::NAN);
                u_6697 = i64f(m::round((2.0 + (2.0 * self.f_n1_949_0((((x_6695 as f64) + self.g_S_6392.r().d[6].get()) / 21.0), 9)))));;
                self.f_vl_944_0((x_6695 as f64), ((y_6696 - u_6697) as f64), u_6697, &c2_6692, f64::NAN);
            }
            x_6695 = x_6695 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S22>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8769: f64 = f64::NAN;
        let mut u_4_8771: f64 = f64::NAN;
        let mut n_2_8773: i64 = 0;
        let mut n_3_8774: i64 = 0;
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
                n_2_8773 = 0;;
                'l3: while (n_2_8773 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8773), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8773) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8773) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8773) * hw_3877[2])));;
                    n_2_8773 = n_2_8773 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8769 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8769)) + (self.f_lum_601(&b_3886) * u_2_8769)));;
                    n_3_8774 = 0;;
                    'l4: while (n_3_8774 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8774) * (1.0 - u_2_8769)) + (b_3886.get(n_3_8774) * u_2_8769)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8774); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8774))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8774 = n_3_8774 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8771 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8771)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8771)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8771)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S22>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S27> = <R<S27>>::u();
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
        let mut q_2_8756: f64 = f64::NAN;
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
                    q_2_8756 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8756) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8756 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8756 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8756 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8756) * a_3862) + (H_3849.getf((q_2_8756 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8756 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8756 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8756) * a_3862) + (U_3850.getf((q_2_8756 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8756 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8756 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S22>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S22>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S27> = <R<S27>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S22>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S22>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S27> = <R<S27>>::u();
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
        let mut lean_2_8792: f64 = f64::NAN;
        let mut run_2_8793: i64 = 0;
        let mut x_3_8795: i64 = 0;
        let mut k_3_8797: i64 = 0;
        let mut k_4_8798: f64 = f64::NAN;
        let mut k_5_8799: i64 = 0;
        let mut k_6_8800: i64 = 0;
        let mut k_7_8801: i64 = 0;
        let mut y0_3_8803: f64 = f64::NAN;
        let mut g_3_8805: f64 = f64::NAN;
        let mut n_3_8807: f64 = f64::NAN;
        let mut y_3_8810: f64 = f64::NAN;
        let mut y_4_8811: i64 = 0;
        let mut v_3_8813: f64 = f64::NAN;
        let mut v_4_8814: f64 = f64::NAN;
        let mut xx_2_8815: f64 = f64::NAN;
        let mut d_2_8816: i64 = 0;
        let mut i_3_8818: i64 = 0;
        let mut bn_3_8820: i64 = 0;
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
        x_3_8795 = best_3939;;
        k_3_8797 = (x_3_8795 - X_3915);;
        y0_3_8803 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8797) as f64));;
        g_3_8805 = self.f_gnd_603_0(&f_3914, x_3_8795);;
        f_3914.bx_.set((x_3_8795 as f64));;
        f_3914.by_.set(y0_3_8803);;
        n_3_8807 = (g_3_8805 - y0_3_8803);;
        lean_2_8792 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8813 = 0.0;;
        run_2_8793 = 0;;
        xx_3941 = (x_3_8795 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8810 = (y0_3_8803 - 3.0);;
        'l3: while (y_3_8810 < g_3_8805) {
            if ({ let o_ = run_2_8793; run_2_8793 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8795 as f64))) > (3.0 + (n_3_8807 * 0.2))) { (if (xx_3941 > (x_3_8795 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8798 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8813 = (((d_3928 as f64) * (if (k_4_8798 < 0.3) { 0.2 } else { (if (k_4_8798 < 0.65) { 0.5 } else { (if (k_4_8798 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8792);;
                run_2_8793 = (if ((v_3_8813 * v_3_8813) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8813), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8799 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8810, (if (y_3_8810 < y0_3_8803) { (0.35 + (0.2 * ((y_3_8810 - y0_3_8803) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8799 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8799 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8799) {
                    self.f_put_606(bn_3932, y_3_8810, (if (y_3_8810 < y0_3_8803) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8799 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8810, v_3_8813]);
            y_3_8810 = y_3_8810 + 1.0;
        }
        bn_3_8820 = (if (n_3_8807 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8818 = 0;;
        'l5: while (i_3_8818 < bn_3_8820) {
            'c5: {
                k_6_8800 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8818 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8820 as f64))) * n_3_8807))));;
                if (k_6_8800 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8800)[0];;
                by_3934 = S_3937.at(k_6_8800)[1];;
                d_2_8816 = (if ((i_3_8818 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8816 = (-d_2_8816);;
                }
                len_3935 = m::min(((g_3_8805 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8807)))) as f64));;
                v_4_8814 = ((d_2_8816 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8815 = (bx_3933 + (d_2_8816 as f64));;
                y_4_8811 = 1;;
                'l6: while ((y_4_8811 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8815)), (by_3934 + (y_4_8811 as f64)), (0.72 - ((0.5 * (y_4_8811 as f64)) / len_3935)), &f_3914);
                    k_7_8801 = i64f(m::round(xx_2_8815));;
                    xx_2_8815 = (xx_2_8815 + (v_4_8814 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8815)) - k_7_8801)).abs() > 1) && ((y_4_8811 as f64) < len_3935)) {
                        self.f_put_606((k_7_8801 + d_2_8816), (by_3934 + (y_4_8811 as f64)), (0.66 - ((0.5 * (y_4_8811 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8811 = y_4_8811 + 1;
                }
            }
            i_3_8818 = i_3_8818 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7442: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7442 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7442; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7442) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7442 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7442 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7442 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7442 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S22>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8828: f64 = f64::NAN;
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
                    q_2_8828 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8828)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8828)), (hb_3965 + ((246.0 - hb_3965) * q_2_8828)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S22>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S27> = <R<S27>>::u();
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
        let mut E_4005: R<S28> = <R<S28>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8830: f64 = f64::NAN;
        let mut R_2_8831: f64 = f64::NAN;
        let mut x_3_8834: f64 = f64::NAN;
        let mut x_4_8835: f64 = f64::NAN;
        let mut v_3_8837: f64 = f64::NAN;
        let mut v_4_8838: f64 = f64::NAN;
        let mut v_5_8839: f64 = f64::NAN;
        let mut v_6_8840: f64 = f64::NAN;
        let mut v_7_8841: f64 = f64::NAN;
        let mut v_8_8842: f64 = f64::NAN;
        let mut y_3_8844: f64 = f64::NAN;
        let mut y_4_8845: f64 = f64::NAN;
        let mut E_2_8847: R<S28> = <R<S28>>::u();
        let mut q_2_8848: f64 = f64::NAN;
        let mut p_3_8850: f64 = f64::NAN;
        let mut j_3_8853: f64 = f64::NAN;
        let mut i_3_8857: f64 = f64::NAN;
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
            R_2_8831 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8837 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8831);;
                if (v_3_8837 > 0.0) {
                    v_3_8837 = (v_3_8837 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8837) * v_3_8837)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8844 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8844 < h_3985) && ((y_3_8844 + Y_3987) < f_3974.y1_.get())) && ((y_3_8844 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8844 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8834 = xa_4000;;
            'l4: while (x_3_8834 < xb_4001) {
                'c4: {
                    e_2_8830 = 0.0;;
                    if ((x_3_8834 < 0.0) || (x_3_8834 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8834 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8834 < 0.0) { (((y_3_8844 * L_4006) - 1.0) - x_3_8834) } else { (((y_3_8844 * M_4007) + x_3_8834) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8830 = E_4005.m_.r().getf((if (x_3_8834 < 0.0) { (-1.0 - x_3_8834) } else { (x_3_8834 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8844 * w_3984) + x_3_8834);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8834 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8834));;
                            } else {
                                if (x_3_8834 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8834 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8844 + Y_3987) * bw_3976) + x_3_8834) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8838 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8830 != 0.0) {
                        v_4_8838 = (v_4_8838 + ((E_4005.v_.r().getf(q_3997) - v_4_8838) * e_2_8830));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8834 + 50.0)) * m_3982.gy_.r().getf(y_3_8844));;
                        v_4_8838 = (v_4_8838 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8838))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8839 = ((((i64f(m::floor(((v_4_8838 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8839 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8839 = 7.99;;
                        }
                        k_3996 = (v_5_8839 - ((i32f(v_5_8839) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8839) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8838) | i32i(0));;
                        v_4_8838 = (v_4_8838 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8838 } else { (if (v_4_8838 > 0.68) { ((v_4_8838 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8840 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8840 = (v_6_8840 + ((hz_4010.get(0) - v_6_8840) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8840 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8841 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8841 = (v_7_8841 + ((hz_4010.get(1) - v_7_8841) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8841 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8842 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8842 = (v_8_8842 + ((hz_4010.get(2) - v_8_8842) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8842 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8834 = x_3_8834 + 1.0;
            }
            y_3_8844 = y_3_8844 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8845 = f_3974.y0_.get();;
            'l5: while (y_4_8845 < Y_3987) {
                x_4_8835 = f_3974.x0_.get();;
                'l6: while (x_4_8835 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8850 = (x_4_8835 - (X_3986 as f64));;
                        if ((p_3_8850 < (-L_4006)) || (p_3_8850 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8850 < 0.0) || (p_3_8850 >= w_3984)) {
                            E_2_8847 = m_3982.en_.r().get((if (p_3_8850 < 0.0) { 0 } else { 1 }));;
                            q_2_8848 = (if (p_3_8850 < 0.0) { (-1.0 - p_3_8850) } else { (p_3_8850 - w_3984) });;
                            if ((E_2_8847.k_.r().getf(q_2_8848) * m_3982.a_.r().get(E_2_8847.p_.r().getif(q_2_8848))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8850) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8853 = (((y_4_8845 * bw_3976) + x_4_8835) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8853 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8857 = (((Y_3987 * bw_3976) + x_4_8835) * 3.0);;
                        buf_3975.setif(j_3_8853, buf_3975.getif(i_3_8857));;
                        buf_3975.setif((j_3_8853 + 1.0), buf_3975.getif((i_3_8857 + 1.0)));;
                        buf_3975.setif((j_3_8853 + 2.0), buf_3975.getif((i_3_8857 + 2.0)));;
                    }
                    x_4_8835 = x_4_8835 + 1.0;
                }
                y_4_8845 = y_4_8845 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_963(&self) {
        let mut y_6698: i64 = 0;
        let mut x_6699: Arr<f64> = <Arr<f64>>::u();
        let mut q_6700: f64 = f64::NAN;
        let mut c_6701: Arr<f64> = <Arr<f64>>::u();
        let mut i_6702: i64 = 0;
        let mut a_6703: f64 = f64::NAN;
        let mut hi_6704: Arr<f64> = <Arr<f64>>::u();
        let mut md_6705: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6706: Arr<f64> = <Arr<f64>>::u();
        let mut m_6707: R<S24> = <R<S24>>::u();
        let mut n_6708: Arr<f64> = <Arr<f64>>::u();
        let mut H0_6709: i64 = 0;
        let mut y_2_10069: i64 = 0;
        let mut y_3_10070: i64 = 0;
        let mut y_4_10071: i64 = 0;
        let mut q_3_10073: f64 = f64::NAN;
        let mut q_4_10074: f64 = f64::NAN;
        let mut q_5_10075: f64 = f64::NAN;
        let mut a_2_10077: f64 = f64::NAN;
        let mut a_3_10078: f64 = f64::NAN;
        let mut a_4_10079: f64 = f64::NAN;
        let mut i_3_10081: i64 = 0;
        let mut x_3_10083: i64 = 0;
        H0_6709 = 36;
        y_6698 = 0;;
        'l1: while (y_6698 < H0_6709) {
            q_6700 = (((y_6698 as f64) / ((H0_6709 - 4) as f64)) * 2.0);;
            c_6701 = (if (q_6700 < 1.0) { self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), q_6700) } else { self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), m::min(1.0, (q_6700 - 1.0))) });;
            self.f_hl_943_0(0.0, (y_6698 as f64), 128.0, &c_6701, f64::NAN);
            y_6698 = y_6698 + 1;
        }
        a_6703 = (self.g_N_6391.get() * self.f_clamp_936_0((((self.g_w1_6395.r().d[6].get() + (self.g_w1_6395.r().d[7].get() * 0.6)) + (self.g_w1_6395.r().d[8].get() * 0.8)) + (self.g_w1_6395.r().d[9].get() * 0.3)), 0, 1));;
        if (a_6703 > 0.05) {
            i_6702 = 0;;
            'l2: while (i_6702 < 40) {
                self.f_px_942_0(i64f(m::floor((self.f_hsh_938_1(((i_6702 as f64) * 3.3)) * 128.0))), i64f(m::floor((self.f_hsh_938_1(((i_6702 as f64) * 7.1)) * 24.0))), (if ((i_6702 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6703 * ((0.3 + (0.4 * self.f_hsh_938_0(i_6702))) + (0.15 * m::sin(((self.g_t_6393.get() * 0.8) + (i_6702 as f64)))))));
                i_6702 = i_6702 + 1;
            }
        }
        q_3_10073 = self.f_clamp_936_0(((self.g_U_6390.get() + self.g_N_6391.get()) * 1.05), 0, 1);;
        a_2_10077 = ((self.g_SUN_6404.get() * (1.0 - self.g_N_6391.get())) * (1.0 - self.f_sm_948((self.g_w1_6395.r().d[5].get() * 2.0))));;
        y_2_10069 = ((24 - i64f(m::round(((1.0 - q_3_10073) * 40.0)))) + i64f(m::round((self.g_N_6391.get() * 14.0))));;
        if ((a_2_10077 > 0.02) && (self.g_U_6390.get() > 0.02)) {
            self.f_glow_947_0(13.0, y_2_10069, 34, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 168.0, 64.0]), 0.5), ((0.4 * a_2_10077) * self.g_U_6390.get()));
            self.f_disc_945_0(13.0, y_2_10069, 7, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 240.0, 160.0]), 0.6), (0.5 * a_2_10077));
            self.f_disc_945_0(13.0, y_2_10069, 6, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 252.0, 224.0]), self.f_clamp_936_1((a_2_10077 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6391.get() * self.g_MOON_6405.get()) > 0.03) {
            y_3_10070 = (21 + i64f(m::round(((1.0 - self.g_N_6391.get()) * 22.0))));;
            self.f_glow_947_0(17.0, y_3_10070, 18, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.4 * self.g_N_6391.get()) * self.g_MOON_6405.get()) * (1.0 - self.f_sm_948((self.g_w1_6395.r().d[5].get() * 2.0)))));
            self.f_disc_945_0(17.0, y_3_10070, 4, &self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_1((self.g_MOON_6405.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6395.r().d[5].get() * 2.0))));
            if ((self.g_MOON_6405.get() > 0.6) && (self.g_w1_6395.r().d[5].get() < 0.2)) {
                self.f_rect_941(((17 - 2) as f64), ((y_3_10070 - 1) as f64), 2.0, 2.0, &Arr::of(vec![228.0, 220.0, 204.0]), f64::NAN);
                self.f_px_942_0((17 + 2), (y_3_10070 + 1), [236.0, 228.0, 204.0], f64::NAN);
            }
        }
        hi_6704 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &Arr::of(vec![255.0, 184.0, 128.0]), self.g_U_6390.get()), &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6391.get());;
        md_6705 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![236.0, 244.0, 250.0])), &self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![168.0, 100.0, 112.0]), 0.6), self.g_U_6390.get()), &self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.55), self.g_N_6391.get());;
        lo_6706 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![192.0, 216.0, 236.0])), &self.f_mix_939(&self.g_SK_6397.r().get(0), &Arr::of(vec![108.0, 72.0, 104.0]), 0.45), self.g_U_6390.get()), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.8), self.g_N_6391.get());;
        if (self.g_w1_6395.r().d[8].get() > 0.3) {
            hi_6704 = self.f_mix_939(&hi_6704, &Arr::of(vec![255.0, 244.0, 176.0]), (0.6 * self.g_U_6390.get()));;
            md_6705 = self.f_mix_939(&md_6705, &Arr::of(vec![200.0, 160.0, 112.0]), (0.6 * self.g_U_6390.get()));;
        }
        if (self.g_U_6390.get() > 0.02) {
            q_4_10074 = self.f_sm_948(((self.g_U_6390.get() * 1.2) - 0.1));;
            x_6699 = hi_6704.clone();;
            n_6708 = md_6705.clone();;
            hi_6704 = self.f_mix_939(&hi_6704, &md_6705, q_4_10074);;
            md_6705 = self.f_mix_939(&md_6705, &lo_6706, q_4_10074);;
            lo_6706 = self.f_mix_939(&lo_6706, &x_6699, q_4_10074);;
        }
        i_3_10081 = 0;;
        'l3: while (i_3_10081 < self.g_CN_6434.len()) {
            'c3: {
                m_6707 = self.g_CLOUD_6430.dg(self.g_CN_6434.get(i_3_10081));;
                q_5_10075 = self.g_S_6392.r().m_.r().get((self.g_CN_6434.get(i_3_10081).0 as f64));;
                if ((q_5_10075 > 129.0) || (q_5_10075 < -75.0)) {
                    break 'c3;
                }
                self.f_mass_961(i64f(m::round((q_5_10075 + (m::sin(((self.g_t_6393.get() * 0.05) + m_6707.x_.get())) * 3.0)))), &m_6707, &hi_6704, &md_6705, &lo_6706, m_6707.x_.get());
            }
            i_3_10081 = i_3_10081 + 1;
        }
        a_3_10078 = self.g_w1_6395.r().d[6].get();;
        if (a_3_10078 > 0.03) {
            self.f_streaks_959(2, (a_3_10078 * 0.6), &self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 19, 25, 1.4, 3);
        }
        if (self.g_w1_6395.r().d[10].get() > 0.02) {
            self.f_sheet_962(Sym(156), self.g_w1_6395.r().d[10].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.38), 3);
            self.f_streaks_959(4, (0.5 * self.g_w1_6395.r().d[10].get()), &self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.3), 2, 10, 2.0, 5);
        }
        if (self.g_w1_6395.r().d[4].get() > 0.02) {
            self.f_sheet_962(Sym(143), self.g_w1_6395.r().d[4].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.25), 4);
        }
        if (self.g_w1_6395.r().d[1].get() > 0.02) {
            self.f_sheet_962(Sym(133), self.g_w1_6395.r().d[1].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.22), 3);
            self.f_streaks_959(5, (0.5 * self.g_w1_6395.r().d[1].get()), &self.f_mix_939(&self.g_SK_6397.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.18), 1, 14, 3.4, 7);
        }
        if (self.g_w1_6395.r().d[2].get() > 0.02) {
            self.f_sheet_962(Sym(138), self.g_w1_6395.r().d[2].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.2), 2);
        }
        if (self.g_w1_6395.r().d[9].get() > 0.02) {
            self.f_sheet_962(Sym(146), self.g_w1_6395.r().d[9].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.45), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.55), 4);
        }
        if (self.g_w1_6395.r().d[11].get() > 0.02) {
            self.f_sheet_962(Sym(135), self.g_w1_6395.r().d[11].get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.35), 2);
        }
        a_4_10079 = self.g_w1_6395.r().d[0].get();;
        if (a_4_10079 > 0.02) {
            self.f_sheet_962(Sym(134), a_4_10079, &self.f_mix_939(&self.g_SK_6397.r().get(0), &Arr::of(vec![24.0, 36.0, 56.0]), 0.2), &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.24), 6);
            if (a_4_10079 > 0.3) {
                x_3_10083 = 0;;
                'l4: while (x_3_10083 < 128) {
                    y_4_10071 = i64f(m::round(((self.f_poly_960_1(&self.g_EDGEP_6431.d[6].get(), (x_3_10083 as f64)) * 0.45) + (4.0 * self.f_n1_949_0((((x_3_10083 as f64) + self.g_S_6392.r().d[6].get()) / 19.0), 8)))));;
                    self.f_vl_944_0((x_3_10083 as f64), (y_4_10071 as f64), 3, &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(1), 0.35), a_4_10079);
                    x_3_10083 = x_3_10083 + 1;
                }
            }
        }
        if tr(self.g_S_6392.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6392.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6389.get(), self.g_U_6390.get(), self.g_N_6391.get()], &self.g_SK_6397.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_rainbow_965(&self) {
        let mut a_6713: f64 = f64::NAN;
        let mut cols_6714: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_6715: i64 = 0;
        let mut i_6716: i64 = 0;
        let mut y_6717: i64 = 0;
        let mut r_6718: i64 = 0;
        let mut d_6719: i64 = 0;
        a_6713 = (self.g_S_6392.r().d[13].get() * self.g_D_6389.get());
        if (a_6713 < 0.02) {
            return;
        }
        cols_6714 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 108.0, 108.0]), Arr::of(vec![255.0, 184.0, 80.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![112.0, 216.0, 144.0]), Arr::of(vec![104.0, 176.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])]);
        x_6715 = 0;;
        'l1: while (x_6715 < 78) {
            i_6716 = 0;;
            'l2: while (i_6716 < 6) {
                'c2: {
                    r_6718 = (50 - i_6716);
                    d_6719 = ((r_6718 * r_6718) - ((x_6715 - 26) * (x_6715 - 26)));
                    if (d_6719 < 0) {
                        break 'c2;
                    }
                    y_6717 = i64f(m::round((58.0 - m::sqrt((d_6719 as f64)))));;
                    if ((y_6717 > 5) && (y_6717 < 37)) {
                        self.f_vl_944_0((x_6715 as f64), (y_6717 as f64), 1, &cols_6714.get(i_6716), (a_6713 * 0.5));
                    }
                }
                i_6716 = i_6716 + 1;
            }
            x_6715 = x_6715 + 1;
        }
    }

    fn f_A_954(&self, col_6647: &Arr<f64>) -> Arr<f64> {
        let mut e_6648: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10057: Arr<f64> = <Arr<f64>>::u();
        e_6648 = self.g_LC_6407.r().get(ckey(&col_6647.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6648.clone().some() {
            return e_6648.clone();
        }
        e_2_10057 = self.f_C_1(&col_6647);;
        return { let t0 = self.g_LC_6407.get(); let t1 = col_6647.clone(); let t2 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10057.get(0) * self.g_AMB_6398.r().get(0)) / 255.0), ((e_2_10057.get(1) * self.g_AMB_6398.r().get(1)) / 255.0), ((e_2_10057.get(2) * self.g_AMB_6398.r().get(2)) / 255.0)]), &self.g_HZC_6403.get(), (0.17 + (self.g_HZ_6402.get() * 0.78))); t0.set(ckey(&t1.slice(f64::NAN, f64::NAN).arr3()), t2.clone()); t2 };
    }

    fn f_far1_955(&self, col_6649: &Arr<f64>) -> Arr<f64> {
        return self.f_mix_939(&self.f_A_954(&col_6649), &self.g_HZC_6403.get(), (0.3 + (self.g_HZ_6402.get() * 0.3)));
    }

    fn f_midx_966_0(&self, X_6720: i64) -> f64 {
        let mut X_2_10090: f64 = f64::NAN;
        let mut X_3_10091: f64 = f64::NAN;
        X_2_10090 = (((X_6720 as f64) - (self.g_S_6392.r().d[2].get() * 0.3)) + self.g_S_6392.r().d[3].get());;
        X_3_10091 = (((((X_2_10090 + 200.0) % 1080.0) + 1080.0) % 1080.0) - 200.0);;
        return X_3_10091;
    }

    fn f_px_942_1(&self, x_6566: i64, y_6567: i64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = x_6566;;
        y_2_10029 = (y_6567 + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_px_942_2(&self, x_6566: i64, y_6567: f64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = x_6566;;
        y_2_10029 = (i64f(m::floor(y_6567)) + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_vl_944_1(&self, x_6576: f64, y_6577: f64, h_6578: f64, c_6579: &Arr<f64>, a_6580: f64) {
        self.f_rect_941(x_6576, y_6577, 1.0, h_6578, &c_6579, a_6580);
    }

    fn f_castle_970(&self, cx_6746: f64, wh_6747: &Arr<f64>, sn_6748: f64) {
        let mut x_6749: i64 = 0;
        let mut y_6750: i64 = 0;
        let mut k_6751: i64 = 0;
        let mut c_6752: Arr<f64> = <Arr<f64>>::u();
        let mut v1_6753: Arr<f64> = <Arr<f64>>::u();
        let mut v2_6754: Arr<f64> = <Arr<f64>>::u();
        let mut s_6755: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6756: Arr<f64> = <Arr<f64>>::u();
        let mut hole_6757: Arr<f64> = <Arr<f64>>::u();
        let mut X_6758: i64 = 0;
        let mut rk_6759: Arr<f64> = <Arr<f64>>::u();
        let mut i_6760: i64 = 0;
        let mut y_3_10103: i64 = 0;
        let mut k_3_10105: f64 = f64::NAN;
        let mut k_4_10106: f64 = f64::NAN;
        let mut k_5_10107: f64 = f64::NAN;
        let mut i_2_10108: i64 = 0;
        let mut i_3_10109: i64 = 0;
        c_6752 = self.f_mix_939(&self.f_far1_955(&Arr::of(vec![124.0, 180.0, 124.0])), &self.g_HZC_6403.get(), 0.08);
        v1_6753 = self.f_far1_955(&Arr::of(vec![84.0, 152.0, 112.0]));
        v2_6754 = self.f_far1_955(&Arr::of(vec![200.0, 216.0, 136.0]));
        s_6755 = self.f_far1_955(&Arr::of(vec![216.0, 196.0, 188.0]));
        s2_6756 = self.f_far1_955(&Arr::of(vec![168.0, 148.0, 164.0]));
        hole_6757 = self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.6);
        X_6758 = i64f(m::round(cx_6746));
        rk_6759 = self.f_far1_955(&Arr::of(vec![184.0, 164.0, 164.0]));
        if (sn_6748 > 0.0) {
            c_6752 = self.f_mix_939(&c_6752, &wh_6747, (0.75 * sn_6748));;
            v2_6754 = self.f_mix_939(&v2_6754, &wh_6747, (0.9 * sn_6748));;
            v1_6753 = self.f_mix_939(&v1_6753, &wh_6747, (0.25 * sn_6748));;
        }
        x_6749 = (-86);;
        'l1: while (x_6749 <= 84) {
            'c1: {
                if (((X_6758 + x_6749) < 0) || ((X_6758 + x_6749) >= 128)) {
                    break 'c1;
                }
                y_6750 = i64f(m::round(self.f_poly_960_0(&self.g_CP_6437, x_6749)));;
                self.f_vl_944_0(((X_6758 + x_6749) as f64), (y_6750 as f64), (36 - y_6750), &c_6752, f64::NAN);
                if ((x_6749 > 14) && (x_6749 < 24)) {
                    self.f_vl_944_0(((X_6758 + x_6749) as f64), ((y_6750 + 1) as f64), 4.min((34 - y_6750)), &rk_6759, f64::NAN);
                }
                k_6751 = 3;;
                'l2: while (k_6751 < 14) {
                    if ((((y_6750 + k_6751) < 33) && ((x_6749 < 12) || (x_6749 > 26))) && (x_6749.abs() < 62)) {
                        if ((i32i((x_6749 + k_6751)) & i32i(3)) < 3) {
                            self.f_px_942_1((X_6758 + x_6749), (y_6750 + k_6751), &v1_6753, f64::NAN);
                        }
                        self.f_px_942_1((X_6758 + x_6749), ((y_6750 + k_6751) + 1), &v2_6754, 0.6);
                    }
                    k_6751 = (k_6751 + 3);;
                }
                self.f_px_942_2((X_6758 + x_6749), (y_6750 as f64), &self.f_mix_939(&c_6752, &v2_6754, 0.5), f64::NAN);
            }
            x_6749 = x_6749 + 1;
        }
        y_3_10103 = 20;;
        i_6760 = 0;;
        'l3: while (i_6760 < 10) {
            k_3_10105 = (Arr::<f64>::of(vec![11.0, 11.0, 9.0, 11.0, 11.0, 9.0, 11.0, 10.0, 7.0, 6.0])).get(i_6760);;
            self.f_vl_944_1((((X_6758 - 9) + i_6760) as f64), ((y_3_10103 as f64) - k_3_10105), k_3_10105, &(if (i_6760 > 6) { s2_6756.clone() } else { s_6755.clone() }), f64::NAN);
            if (sn_6748 > 0.4) {
                self.f_px_942_2(((X_6758 - 9) + i_6760), ((y_3_10103 as f64) - k_3_10105), &wh_6747, f64::NAN);
            }
            i_6760 = i_6760 + 1;
        }
        self.f_vl_944_0(((X_6758 - 6) as f64), ((y_3_10103 - 7) as f64), 3, &hole_6757, f64::NAN);
        self.f_vl_944_0(((X_6758 - 3) as f64), ((y_3_10103 - 7) as f64), 3, &hole_6757, f64::NAN);
        self.f_hl_943_0(((X_6758 - 9) as f64), ((y_3_10103 - 8) as f64), 9.0, &s2_6756, 0.6);
        i_2_10108 = 0;;
        'l4: while (i_2_10108 < 15) {
            k_4_10106 = (Arr::<f64>::of(vec![6.0, 4.0, 4.0, 6.0, 6.0, 4.0, 4.0, 6.0, 6.0, 4.0, 3.0, 3.0, 2.0, 1.0, 1.0])).get(i_2_10108);;
            self.f_vl_944_1((((X_6758 + 1) + i_2_10108) as f64), ((y_3_10103 as f64) - k_4_10106), k_4_10106, &(if (i_2_10108 > 9) { s2_6756.clone() } else { s_6755.clone() }), f64::NAN);
            if (sn_6748 > 0.4) {
                self.f_px_942_2(((X_6758 + 1) + i_2_10108), ((y_3_10103 as f64) - k_4_10106), &wh_6747, f64::NAN);
            }
            i_2_10108 = i_2_10108 + 1;
        }
        self.f_rect_941(((X_6758 + 5) as f64), ((y_3_10103 - 3) as f64), 3.0, 3.0, &s2_6756, f64::NAN);
        self.f_hl_943_0(((X_6758 + 6) as f64), ((y_3_10103 - 4) as f64), 1.0, &s2_6756, f64::NAN);
        i_3_10109 = 0;;
        'l5: while (i_3_10109 < 9) {
            k_5_10107 = (Arr::<f64>::of(vec![2.0, 2.0, 3.0, 5.0, 5.0, 3.0, 3.0, 5.0, 5.0])).get(i_3_10109);;
            self.f_vl_944_1((((X_6758 - 18) + i_3_10109) as f64), (((y_3_10103 + 1) as f64) - k_5_10107), k_5_10107, &s_6755, f64::NAN);
            if (sn_6748 > 0.4) {
                self.f_px_942_2(((X_6758 - 18) + i_3_10109), (((y_3_10103 + 1) as f64) - k_5_10107), &wh_6747, f64::NAN);
            }
            i_3_10109 = i_3_10109 + 1;
        }
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0(((X_6758 - 9) as f64), ((y_3_10103 - 11) as f64), 11, &self.g_RIM_6409.get(), (0.7 * self.g_RIA_6410.get()));
            self.f_vl_944_0(((X_6758 - 15) as f64), ((y_3_10103 - 4) as f64), 4, &self.g_RIM_6409.get(), (0.5 * self.g_RIA_6410.get()));
        }
    }

    fn f_midy_967(&self, X_6721: f64) -> f64 {
        return ((33.0 - (1.5 * m::sin(((((6.283185307179586 * X_6721) * 5.0) / 1080.0) + 1.0)))) - (1.1 * m::sin((((6.283185307179586 * X_6721) * 13.0) / 1080.0))));
    }

    fn f_midx_966_1(&self, X_6720: f64) -> f64 {
        let mut X_2_10090: f64 = f64::NAN;
        let mut X_3_10091: f64 = f64::NAN;
        X_2_10090 = ((X_6720 - (self.g_S_6392.r().d[2].get() * 0.3)) + self.g_S_6392.r().d[3].get());;
        X_3_10091 = (((((X_2_10090 + 200.0) % 1080.0) + 1080.0) % 1080.0) - 200.0);;
        return X_3_10091;
    }

    fn f_px_942_3(&self, x_6566: f64, y_6567: i64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = i64f(m::floor(x_6566));;
        y_2_10029 = (y_6567 + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_train_971(&self, wh_6761: &Arr<f64>, sn_6762: f64) {
        let mut x_6763: i64 = 0;
        let mut i_6764: i64 = 0;
        let mut j_6765: i64 = 0;
        let mut q_6766: i64 = 0;
        let mut X_6768: i64 = 0;
        let mut y_6769: i64 = 0;
        let mut bk_6770: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6771: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6772: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6773: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6774: Arr<f64> = <Arr<f64>>::u();
        let mut st_6775: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10110: f64 = f64::NAN;
        let mut i_2_10111: i64 = 0;
        let mut x_3_10113: f64 = f64::NAN;
        let mut j_3_10115: i64 = 0;
        X_6768 = i64f(m::round(self.g_S_6392.r().d[21].get()));
        y_6769 = 33;
        bk_6770 = self.f_far1_955(&Arr::of(vec![196.0, 180.0, 164.0]));
        dk_6771 = self.f_far1_955(&Arr::of(vec![76.0, 84.0, 120.0]));
        rd_6772 = self.f_far1_955(&Arr::of(vec![192.0, 88.0, 96.0]));
        cr_6773 = self.f_far1_955(&Arr::of(vec![255.0, 236.0, 200.0]));
        gl_6774 = (if (self.g_NLIT_6418.get() > 0.25) { self.f_mix_939(&Arr::of(vec![255.0, 216.0, 128.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)) } else { self.f_far1_955(&Arr::of(vec![184.0, 220.0, 236.0])) });
        st_6775 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.66), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.5));
        self.f_hl_943_0(0.0, ((y_6769 + 1) as f64), 128.0, &(if (sn_6762 > 0.4) { wh_6761.clone() } else { bk_6770.clone() }), f64::NAN);
        self.f_hl_943_0(0.0, ((y_6769 + 2) as f64), 128.0, &self.f_far1_955(&Arr::of(vec![144.0, 164.0, 140.0])), f64::NAN);
        if ((X_6768 < (-90)) || (X_6768 > (128 + 74))) {
            return;
        }
        self.f_rect_941(((X_6768 - 9) as f64), ((y_6769 - 2) as f64), 9.0, 2.0, &dk_6771, f64::NAN);
        self.f_rect_941(((X_6768 - 5) as f64), ((y_6769 - 4) as f64), 5.0, 2.0, &dk_6771, f64::NAN);
        self.f_rect_941(((X_6768 - 9) as f64), ((y_6769 - 5) as f64), 4.0, 5.0, &dk_6771, f64::NAN);
        self.f_hl_943_0(((X_6768 - 10) as f64), ((y_6769 - 6) as f64), 6.0, &rd_6772, f64::NAN);
        self.f_rect_941(((X_6768 - 8) as f64), ((y_6769 - 4) as f64), 2.0, 2.0, &(if (self.g_NLIT_6418.get() > 0.25) { self.f_mix_939(&Arr::of(vec![255.0, 156.0, 80.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)) } else { gl_6774.clone() }), f64::NAN);
        self.f_vl_944_0(((X_6768 - 2) as f64), ((y_6769 - 6) as f64), 2, &dk_6771, f64::NAN);
        self.f_px_942_1((X_6768 - 4), (y_6769 - 5), &self.f_far1_955(&Arr::of(vec![232.0, 184.0, 88.0])), f64::NAN);
        self.f_hl_943_0(((X_6768 - 9) as f64), (y_6769 as f64), 9.0, &rd_6772, f64::NAN);
        q_6766 = (i32i(i64f(m::floor((self.g_S_6392.r().d[21].get() * 0.5)))) & i32i(1));;
        self.f_px_942_2(((X_6768 - 7) + q_6766), (y_6769 as f64), &cr_6773, f64::NAN);
        self.f_px_942_2(((X_6768 - 3) + q_6766), (y_6769 as f64), &cr_6773, f64::NAN);
        self.f_px_942_1(X_6768, (y_6769 - 1), &(if (self.g_NLIT_6418.get() > 0.25) { Arr::of(vec![255.0, 240.0, 176.0]) } else { cr_6773.clone() }), f64::NAN);
        if (self.g_NLIT_6418.get() > 0.25) {
            self.f_glow_947_0(((X_6768 + 1) as f64), (y_6769 - 1), 5, &Arr::of(vec![255.0, 200.0, 112.0]), (0.35 * self.g_NLIT_6418.get()));
        }
        self.f_rect_941(((X_6768 - 15) as f64), ((y_6769 - 3) as f64), 5.0, 3.0, &dk_6771, f64::NAN);
        self.f_hl_943_0(((X_6768 - 15) as f64), (y_6769 as f64), 5.0, &rd_6772, f64::NAN);
        i_6764 = 0;;
        'l1: while (i_6764 < 4) {
            x_6763 = ((X_6768 - 27) - (i_6764 * 13));;
            self.f_rect_941((x_6763 as f64), ((y_6769 - 4) as f64), 11.0, 4.0, &(if ((i32i(i_6764) & i32i(1)) != 0) { rd_6772.clone() } else { self.f_far1_955(&Arr::of(vec![88.0, 144.0, 128.0])) }), f64::NAN);
            self.f_hl_943_0(((x_6763 - 0) as f64), ((y_6769 - 5) as f64), 11.0, &(if (sn_6762 > 0.5) { wh_6761.clone() } else { cr_6773.clone() }), f64::NAN);
            j_6765 = 1;;
            'l2: while (j_6765 < 10) {
                self.f_rect_941(((x_6763 + j_6765) as f64), ((y_6769 - 3) as f64), 2.0, 1.0, &gl_6774, f64::NAN);
                j_6765 = (j_6765 + 3);;
            }
            self.f_hl_943_0(((x_6763 + 1) as f64), (y_6769 as f64), 9.0, &dk_6771, f64::NAN);
            self.f_px_942_1((x_6763 + 11), (y_6769 - 1), &dk_6771, f64::NAN);
            i_6764 = i_6764 + 1;
        }
        i_2_10111 = 0;;
        'l3: while (i_2_10111 < 26) {
            q_2_10110 = (((i_2_10111 as f64) + ((self.g_S_6392.r().d[21].get() * 0.35) % 1.0)) / 26.0);;
            x_3_10113 = (((X_6768 - 2) as f64) - (q_2_10110 * 62.0));;
            j_3_10115 = i64f(m::round((1.0 + ((2.4 * m::sin(((m::min(1.0, (q_2_10110 * 2.2)) * 3.141592653589793) * 0.5))) * (0.7 + (0.6 * self.f_hsh_938_0((i64f(m::floor((self.g_S_6392.r().d[21].get() * 0.35))) - i_2_10111))))))));;
            self.f_rect_941(((x_3_10113 - 1.0) - ((self.g_WD_6406.get() * 8.0) * q_2_10110)), ((((y_6769 - 7) - i64f(m::round((((q_2_10110 * 4.0) * (1.0 - (0.5 * self.g_WD_6406.get()))) + (self.f_hsh_938_1((((i64f(m::floor((self.g_S_6392.r().d[21].get() * 0.35))) - i_2_10111) as f64) * 3.1)) * 2.0))))) - (i32i(j_3_10115) >> (1 & 31))) as f64), 4.0, (j_3_10115 as f64), &st_6775, ((0.85 * (1.0 - q_2_10110)) * m::min(1.0, (0.35 + (q_2_10110 * 9.0)))));
            i_2_10111 = i_2_10111 + 1;
        }
    }

    fn f_middle_969(&self, c1_6729: &Arr<f64>, wh_6730: &Arr<f64>, sn_6731: f64) {
        let mut x_6732: i64 = 0;
        let mut y_6734: i64 = 0;
        let mut i_6735: i64 = 0;
        let mut e_6736: R<S30> = <R<S30>>::u();
        let mut w_6737: f64 = f64::NAN;
        let mut h_6738: i64 = 0;
        let mut u_6739: f64 = f64::NAN;
        let mut c2_6740: Arr<f64> = <Arr<f64>>::u();
        let mut cx_6741: f64 = f64::NAN;
        let mut v_6742: f64 = f64::NAN;
        let mut wl_6743: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6744: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6745: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10094: i64 = 0;
        let mut y_3_10096: i64 = 0;
        let mut u_2_10099: i64 = 0;
        c2_6740 = self.f_far1_955(&Arr::of(vec![100.0, 168.0, 132.0]));
        cx_6741 = self.f_midx_966_0(700);
        v_6742 = ((self.g_S_6392.r().d[2].get() * 0.3) - self.g_S_6392.r().d[3].get());
        wl_6743 = self.f_far1_955(&Arr::of(vec![255.0, 240.0, 220.0]));
        rf_6744 = (if (sn_6731 > 0.5) { wh_6730.clone() } else { self.f_far1_955(&Arr::of(vec![216.0, 120.0, 104.0])) });
        lt_6745 = self.f_mix_939(&Arr::of(vec![255.0, 208.0, 112.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.7));
        if (sn_6731 > 0.0) {
            c2_6740 = self.f_mix_939(&c2_6740, &wh_6730, (0.3 * sn_6731));;
        }
        if ((cx_6741 > -90.0) && (cx_6741 < ((128 + 90) as f64))) {
            self.f_castle_970(cx_6741, &wh_6730, sn_6731);
        }
        x_6732 = 0;;
        'l1: while (x_6732 < 128) {
            y_6734 = i64f(m::round(self.f_midy_967(((x_6732 as f64) + v_6742))));;
            self.f_vl_944_0((x_6732 as f64), (y_6734 as f64), (48 - y_6734), &c1_6729, f64::NAN);
            x_6732 = x_6732 + 1;
        }
        i_6735 = 0;;
        'l2: while (i_6735 < self.g_MID_6440.len()) {
            'c2: {
                e_6736 = self.g_MID_6440.get(i_6735);;
                x_2_10094 = i64f(m::round(self.f_midx_966_1(e_6736._0_.get())));;
                if ((x_2_10094 < (-30)) || (x_2_10094 > (128 + 30))) {
                    break 'c2;
                }
                y_3_10096 = i64f(m::round(self.f_midy_967(e_6736._0_.get())));;
                if (e_6736._1_.get() == Sym(105)) {
                    w_6737 = e_6736._2_.get();;
                    u_6739 = (-w_6737);;
                    'l3: while (u_6739 <= w_6737) {
                        h_6738 = i64f(m::round(((3.4 * m::pow((1.0 - ((u_6739 * u_6739) / ((w_6737 * w_6737) + 1.0))), 0.4)) + (2.4 * self.f_n1_949_1(((u_6739 + 40.0) / 2.6), e_6736._3_.get())))));;
                        self.f_vl_944_0(((x_2_10094 as f64) + u_6739), ((y_3_10096 - h_6738) as f64), (h_6738 + 2), &c2_6740, f64::NAN);
                        if ((h_6738 > 3) && ((i32f(u_6739) & i32i(3)) == 1)) {
                            self.f_px_942_3(((x_2_10094 as f64) + u_6739), (y_3_10096 - h_6738), &self.f_mix_939(&c2_6740, &c1_6729, 0.5), f64::NAN);
                        }
                        u_6739 = u_6739 + 1.0;
                    }
                } else {
                    if (e_6736._1_.get() == Sym(104)) {
                        self.f_rect_941((x_2_10094 as f64), ((y_3_10096 - 4) as f64), 8.0, 5.0, &wl_6743, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 - 1) as f64), ((y_3_10096 - 5) as f64), 10.0, &rf_6744, f64::NAN);
                        self.f_hl_943_0((x_2_10094 as f64), ((y_3_10096 - 6) as f64), 8.0, &rf_6744, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 + 1) as f64), ((y_3_10096 - 7) as f64), 6.0, &rf_6744, f64::NAN);
                        if (self.g_NLIT_6418.get() > 0.3) {
                            self.f_rect_941(((x_2_10094 + 2) as f64), ((y_3_10096 - 3) as f64), 2.0, 2.0, &lt_6745, self.g_NLIT_6418.get());
                        } else {
                            self.f_rect_941(((x_2_10094 + 2) as f64), ((y_3_10096 - 3) as f64), 1.0, 2.0, &c2_6740, f64::NAN);
                        }
                    } else {
                        self.f_rect_941(((x_2_10094 - 10) as f64), ((y_3_10096 - 4) as f64), 6.0, 5.0, &wl_6743, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 - 11) as f64), ((y_3_10096 - 5) as f64), 8.0, &rf_6744, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 - 10) as f64), ((y_3_10096 - 6) as f64), 6.0, &rf_6744, f64::NAN);
                        self.f_rect_941(((x_2_10094 + 5) as f64), ((y_3_10096 - 3) as f64), 7.0, 4.0, &wl_6743, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 + 4) as f64), ((y_3_10096 - 4) as f64), 9.0, &rf_6744, f64::NAN);
                        self.f_hl_943_0(((x_2_10094 + 5) as f64), ((y_3_10096 - 5) as f64), 7.0, &rf_6744, f64::NAN);
                        self.f_rect_941(((x_2_10094 - 2) as f64), ((y_3_10096 - 7) as f64), 4.0, 8.0, &wl_6743, f64::NAN);
                        u_2_10099 = 0;;
                        'l4: while (u_2_10099 < 5) {
                            self.f_hl_943_0((((x_2_10094 - 2) + (i32i(u_2_10099) >> (1 & 31))) as f64), (((y_3_10096 - 8) - u_2_10099) as f64), ({ let t0 = (4 - ((i32i(u_2_10099) >> (1 & 31)) * 2)); if (t0 != 0) { t0 } else { 1 } } as f64), &self.f_far1_955(&Arr::of(vec![120.0, 144.0, 180.0])), f64::NAN);
                            u_2_10099 = u_2_10099 + 1;
                        }
                        if (self.g_NLIT_6418.get() > 0.3) {
                            self.f_px_942_1((x_2_10094 - 8), (y_3_10096 - 2), &lt_6745, self.g_NLIT_6418.get());
                            self.f_px_942_1((x_2_10094 + 8), (y_3_10096 - 1), &lt_6745, self.g_NLIT_6418.get());
                            self.f_px_942_3((x_2_10094 as f64), (y_3_10096 - 4), &lt_6745, self.g_NLIT_6418.get());
                        }
                    }
                }
            }
            i_6735 = i_6735 + 1;
        }
        self.f_train_971(&wh_6730, sn_6731);
    }

    fn f_far_968(&self) {
        let mut x_6722: i64 = 0;
        let mut y_6723: i64 = 0;
        let mut u_6724: f64 = f64::NAN;
        let mut c0_6725: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6726: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6727: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6728: f64 = f64::NAN;
        c0_6725 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6397.r().get(1), &self.f_A_954(&Arr::of(vec![120.0, 168.0, 192.0])), 0.45), &self.g_SK_6397.r().get(2), 0.25);
        c1_6726 = self.f_far1_955(&Arr::of(vec![144.0, 204.0, 152.0]));
        wh_6727 = self.f_A_954(&Arr::of(vec![240.0, 244.0, 255.0]));
        sn_6728 = self.f_sm_948(self.g_cv_6413.get());
        if (sn_6728 > 0.0) {
            c0_6725 = self.f_mix_939(&c0_6725, &wh_6727, (0.35 * sn_6728));;
            c1_6726 = self.f_mix_939(&c1_6726, &wh_6727, (0.8 * sn_6728));;
        }
        if ((self.g_U_6390.get() * self.g_SUN_6404.get()) > 0.1) {
            c0_6725 = self.f_mix_939(&c0_6725, &self.f_mix_939(&self.g_SK_6397.r().get(0), &self.g_SK_6397.r().get(2), 0.3), ((0.5 * self.g_U_6390.get()) * self.g_SUN_6404.get()));;
        }
        x_6722 = 0;;
        'l1: while (x_6722 < 128) {
            u_6724 = ((x_6722 as f64) - (self.g_S_6392.r().d[4].get() * 0.05));;
            y_6723 = i64f(m::round(((30.0 - (5.0 * self.f_n1_949_0((u_6724 / 31.0), 41))) - (1.5 * self.f_n1_949_0((u_6724 / 11.0), 42)))));;
            self.f_vl_944_0((x_6722 as f64), (y_6723 as f64), (36 - y_6723), &c0_6725, f64::NAN);
            x_6722 = x_6722 + 1;
        }
        self.f_middle_969(&c1_6726, &wh_6727, sn_6728);
    }

    fn f_sxOf_988_1(&self, X_6919: i64) -> f64 {
        let mut X_2_10160: i64 = 0;
        X_2_10160 = i64f(m::round(((X_6919 as f64) - self.g_S_6392.r().d[2].get())));;
        return ((if ((X_2_10160 as f64) < (-3600.0 / 2.0)) { (X_2_10160 + 3600) } else { (if ((X_2_10160 as f64) > (3600.0 / 2.0)) { (X_2_10160 - 3600) } else { X_2_10160 }) }) as f64);
    }

    fn f_growWillow_972(&self, w_6776: i64, h_6777: i64, sd_6778: i64) -> R<S25> {
        let mut m_6779: Ta<u8> = <Ta<u8>>::u();
        let mut x_6780: i64 = 0;
        let mut y_6781: i64 = 0;
        let mut q_6782: f64 = f64::NAN;
        let mut st_6783: i64 = 0;
        let mut top_6784: f64 = f64::NAN;
        let mut bot_6785: f64 = f64::NAN;
        let mut c_6786: f64 = f64::NAN;
        let mut tw_6787: i64 = 0;
        let mut x_2_10116: i64 = 0;
        let mut q_3_10118: i64 = 0;
        let mut y_3_10123: i64 = 0;
        m_6779 = Ta::<u8>::new(((w_6776 * h_6777) as f64));
        c_6786 = (((w_6776 as f64) / 2.0) - 0.5);
        tw_6787 = 3;
        x_6780 = 0;;
        'l1: while (x_6780 < w_6776) {
            q_6782 = (((x_6780 as f64) - c_6786) / ((w_6776 as f64) / 2.0));;
            st_6783 = i64f(m::floor((((x_6780 as f64) + (1.4 * m::sin((((x_6780 as f64) * 0.9) + (sd_6778 as f64))))) / 2.4)));;
            top_6784 = (((h_6777 as f64) * (0.03 + (0.5 * m::pow(m::abs((q_6782 + (0.12 * m::sin((sd_6778 as f64))))), 2.4)))) + (1.5 * self.f_n1_949_0(((x_6780 as f64) / 4.0), sd_6778)));;
            bot_6785 = ((h_6777 as f64) * ((0.66 + (0.26 * self.f_hsh_938_1((((st_6783 as f64) * 3.1) + (sd_6778 as f64))))) + (if (m::abs(q_6782) > 0.75) { (-0.12) } else { 0.0 })));;
            y_6781 = i64f(m::round(top_6784));;
            'l2: while ((y_6781 as f64) < bot_6785) {
                { let t0 = ((y_6781 * w_6776) + x_6780); let t1 = (if ((y_6781 as f64) < (top_6784 + 2.0)) { 1 } else { (1 + ((((st_6783 * 7) + (if ((y_6781 as f64) > (((h_6777 as f64) * 0.36) + (3.0 * self.f_hsh_938_0(st_6783)))) { 1 } else { 0 })) + (if (q_6782 > 0.25) { 1 } else { 0 })) % 3)) }); m_6779.seti(t0, t1); };
                y_6781 = y_6781 + 1;
            }
            x_6780 = x_6780 + 1;
        }
        y_3_10123 = i64f(m::round(((h_6777 as f64) * 0.35)));;
        'l3: while (y_3_10123 < h_6777) {
            x_2_10116 = 0;;
            'l4: while (x_2_10116 < (tw_6787 + (if (y_3_10123 > (h_6777 - 3)) { 2 } else { 0 }))) {
                q_3_10118 = i64f(m::round(((((c_6786 - 1.0) - ((if (y_3_10123 > (h_6777 - 3)) { 1 } else { 0 }) as f64)) + (x_2_10116 as f64)) + ((((h_6777 - y_3_10123) as f64) * 0.06) * ((if ((sd_6778 % 2) != 0) { 1 } else { (-1) }) as f64)))));;
                if (!(m_6779.geti(((y_3_10123 * w_6776) + q_3_10118)) != 0) || ((y_3_10123 as f64) > ((h_6777 as f64) * 0.86))) {
                    m_6779.seti(((y_3_10123 * w_6776) + q_3_10118), 4);;
                }
                x_2_10116 = x_2_10116 + 1;
            }
            y_3_10123 = y_3_10123 + 1;
        }
        return R::new(S25 { w_: Cell::new((w_6776 as f64)), h_: Cell::new((h_6777 as f64)), m_: JC::new(m_6779.clone()) });
    }

    fn f_px_942_4(&self, x_6566: f64, y_6567: i64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = i64f(m::floor(x_6566));;
        y_2_10029 = (y_6567 + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_gust_958_0(&self, x_6659: f64) -> f64 {
        let mut u_6660: f64 = f64::NAN;
        let mut n_6661: i64 = 0;
        u_6660 = (((self.g_t_6393.get() * 30.0) + x_6659) / 170.0);
        n_6661 = i64f(m::floor(u_6660));
        u_6660 = (u_6660 - (n_6661 as f64));;
        return self.f_clamp_936_0((0.2 + ((0.6 + (0.35 * self.f_hsh_938_1(((n_6661 as f64) * 3.1)))) * (if (u_6660 < 0.22) { self.f_sm_948((u_6660 / 0.22)) } else { self.f_sm_948(((1.0 - u_6660) / 0.6)) }))), 0, 1);
    }

    fn f_wrapX_987(&self, X_6918: f64) -> f64 {
        return (if (X_6918 < 0.0) { (X_6918 + 3600.0) } else { (if (X_6918 >= 3600.0) { (X_6918 - 3600.0) } else { X_6918 }) });
    }

    fn f_quay_985_0(&self, X_6916: f64) -> bool {
        return (((X_6916 > 24.0) && (X_6916 < 312.0)) || ((X_6916 > 3284.0) && (X_6916 < 3410.0)));
    }

    fn f_inlock_986_0(&self, X_6917: f64) -> bool {
        return ((X_6917 >= ((1950 - 14) as f64)) && (X_6917 < ((1950 + 156) as f64)));
    }

    fn f_stone_991(&self, sn_6933: f64, pa_6934: &Arr<f64>, wh_6935: &Arr<f64>) {
        let mut x_6936: f64 = f64::NAN;
        let mut X_6937: f64 = f64::NAN;
        let mut y_6938: i64 = 0;
        let mut s_6939: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6940: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6941: Arr<f64> = <Arr<f64>>::u();
        let mut l_6942: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10169: i64 = 0;
        let mut y_3_10170: i64 = 0;
        s_6939 = self.f_A_954(&Arr::of(vec![220.0, 204.0, 204.0]));
        s2_6940 = self.f_A_954(&Arr::of(vec![184.0, 168.0, 180.0]));
        s3_6941 = self.f_A_954(&Arr::of(vec![144.0, 164.0, 152.0]));
        l_6942 = self.f_A_954(&Arr::of(vec![255.0, 240.0, 228.0]));
        x_6936 = self.g_clip_6.x0_.get();;
        'l1: while (x_6936 < self.g_clip_6.x1_.get()) {
            X_6937 = self.f_wrapX_987((self.g_S_6392.r().d[2].get() + x_6936));;
            if self.f_quay_985_0(X_6937) {
                self.f_vl_944_0(x_6936, 37.0, 2, &(if (sn_6933 > 0.4) { wh_6935.clone() } else { pa_6934.clone() }), f64::NAN);
                self.f_vl_944_0(x_6936, 39.0, 6, &(if ((X_6937 % 7.0) == 0.0) { s2_6940.clone() } else { s_6939.clone() }), f64::NAN);
                if (sn_6933 < 0.5) {
                    self.f_px_942_3(x_6936, 39, &l_6942, f64::NAN);
                }
                if (tr((X_6937 % 7.0)) && ((i32i((i32f((X_6937 / 7.0)) | i32i(0))) & i32i(1)) != 0)) {
                    self.f_px_942_3(x_6936, 41, &s2_6940, f64::NAN);
                }
            } else {
                if self.f_inlock_986_0(X_6937) {
                    self.f_vl_944_0(x_6936, 37.0, 2, &(if (sn_6933 > 0.4) { wh_6935.clone() } else { pa_6934.clone() }), f64::NAN);
                    self.f_vl_944_0(x_6936, 39.0, 13, &s_6939, f64::NAN);
                    self.f_px_942_3(x_6936, 39, &(if (sn_6933 > 0.4) { wh_6935.clone() } else { l_6942.clone() }), f64::NAN);
                    y_6938 = 42;;
                    'l2: while (y_6938 < 52) {
                        self.f_px_942_3(x_6936, y_6938, &s2_6940, f64::NAN);
                        if (((X_6937 + (((i32i(y_6938) & i32i(1)) * 5) as f64)) % 9.0) == 0.0) {
                            self.f_vl_944_0(x_6936, ((y_6938 + 1) as f64), 2, &s2_6940, f64::NAN);
                        }
                        y_6938 = (y_6938 + 3);;
                    }
                    y_2_10169 = 43;;
                    'l3: while (y_2_10169 < 52) {
                        if tr(((X_6937 + (y_2_10169 as f64)) % 3.0)) {
                            self.f_px_942_3(x_6936, y_2_10169, &s3_6941, 0.6);
                        }
                        y_2_10169 = y_2_10169 + 1;
                    }
                    if ((X_6937 == ((1950 + 20) as f64)) || (X_6937 == ((1950 + 92) as f64))) {
                        y_3_10170 = 40;;
                        'l4: while (y_3_10170 < 52) {
                            self.f_hl_943_0(x_6936, (y_3_10170 as f64), 4.0, &self.f_A_954(&Arr::of(vec![104.0, 120.0, 140.0])), f64::NAN);
                            y_3_10170 = (y_3_10170 + 2);;
                        }
                    }
                }
            }
            x_6936 = x_6936 + 1.0;
        }
    }

    fn f_sxOf_988_2(&self, X_6919: f64) -> i64 {
        let mut X_2_10160: i64 = 0;
        X_2_10160 = i64f(m::round((X_6919 - self.g_S_6392.r().d[2].get())));;
        return (if ((X_2_10160 as f64) < (-3600.0 / 2.0)) { (X_2_10160 + 3600) } else { (if ((X_2_10160 as f64) > (3600.0 / 2.0)) { (X_2_10160 - 3600) } else { X_2_10160 }) });
    }

    fn f_shadows_992(&self, sh_6943: &Arr<f64>) {
        let mut i_6944: i64 = 0;
        let mut e_6945: R<S31> = <R<S31>>::u();
        let mut x_6946: i64 = 0;
        let mut y_6947: i64 = 0;
        let mut w_6948: f64 = f64::NAN;
        i_6944 = 0;;
        'l1: while (i_6944 < self.g_MAP_6461.len()) {
            'c1: {
                e_6945 = self.g_MAP_6461.get(i_6944);;
                if ((e_6945._1_.get() == Sym(120)) || (e_6945._1_.get() == Sym(110))) {
                    break 'c1;
                }
                x_6946 = self.f_sxOf_988_2(e_6945._0_.get());;
                if ((x_6946 < (-60)) || (x_6946 > (128 + 60))) {
                    break 'c1;
                }
                w_6948 = (if (e_6945._1_.get() == Sym(106)) { e_6945._2_.get() } else { ((if (e_6945._1_.get() == Sym(99)) { 44 } else { 12 }) as f64) });;
                y_6947 = 36;;
                'l2: while (y_6947 < 41) {
                    self.f_hl_943_0((((x_6946 + (if ((e_6945._1_.get() == Sym(118)) || (e_6945._1_.get() == Sym(122))) { (-6) } else { 0 })) + ((y_6947 - 35) * 4)) as f64), (y_6947 as f64), w_6948, &sh_6943, (0.5 * m::max((self.g_U_6390.get() * self.g_SUN_6404.get()), (self.g_N_6391.get() * self.g_MOON_6405.get()))));
                    y_6947 = y_6947 + 1;
                }
            }
            i_6944 = i_6944 + 1;
        }
    }

    fn f_sxOf_988_3(&self, X_6919: f64) -> f64 {
        let mut X_2_10160: i64 = 0;
        X_2_10160 = i64f(m::round((X_6919 - self.g_S_6392.r().d[2].get())));;
        return ((if ((X_2_10160 as f64) < (-3600.0 / 2.0)) { (X_2_10160 + 3600) } else { (if ((X_2_10160 as f64) > (3600.0 / 2.0)) { (X_2_10160 - 3600) } else { X_2_10160 }) }) as f64);
    }

    fn f_tree_974(&self, x_6801: f64, k_6802: f64, g_6803: f64) {
        let mut o_6804: R<S25> = <R<S25>>::u();
        let mut w_6805: f64 = f64::NAN;
        let mut h_6806: f64 = f64::NAN;
        let mut m_6807: Ta<u8> = <Ta<u8>>::u();
        let mut y_6808: i64 = 0;
        let mut j_6809: i64 = 0;
        let mut c_6810: i64 = 0;
        let mut u_6811: f64 = f64::NAN;
        let mut sh_6812: i64 = 0;
        let mut x0_6813: i64 = 0;
        let mut y0_6814: f64 = f64::NAN;
        let mut wl_6815: bool = false;
        let mut L_6816: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wh_6817: Arr<f64> = <Arr<f64>>::u();
        let mut le_6818: f64 = f64::NAN;
        let mut sg_6819: f64 = f64::NAN;
        let mut rim_6820: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6821: f64 = f64::NAN;
        let mut iy_6822: f64 = f64::NAN;
        let mut p_6823: f64 = f64::NAN;
        o_6804 = self.g_TREE_6447.r().getf(k_6802);
        w_6805 = o_6804.w_.get();
        h_6806 = o_6804.h_.get();
        m_6807 = o_6804.m_.get();
        x0_6813 = i64f(m::round((x_6801 - (w_6805 / 2.0))));
        y0_6814 = (38.0 - h_6806);
        wl_6815 = (k_6802 < 3.0);
        L_6816 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_954(&self.g_GRN_6448.atf(g_6803).get(0)), self.f_A_954(&self.g_GRN_6448.atf(g_6803).get(1)), self.f_A_954(&self.g_GRN_6448.atf(g_6803).get(2)), self.f_A_954(&Arr::of(vec![168.0, 140.0, 128.0]))]);
        wh_6817 = self.f_A_954(&Arr::of(vec![244.0, 248.0, 255.0]));
        le_6818 = ((self.g_WD_6406.get() * (if wl_6815 { (2.5 + ((7.5 * self.f_gust_958_0(x_6801)) * (0.5 + (0.5 * self.g_WD_6406.get())))) } else { (0.6 + (2.6 * self.f_gust_958_0(x_6801))) })) * (if wl_6815 { 1.0 } else { (h_6806 / 20.0) }));
        sg_6819 = (m::sin((((self.g_t_6393.get() * 0.9) + (x_6801 * 0.0)) + (k_6802 * 2.0))) * (if wl_6815 { 0.9 } else { (0.5 + self.g_WD_6406.get()) }));
        rim_6820 = self.f_mix_939(&L_6816.get(1), &self.g_RIM_6409.get(), (0.62 * self.g_RIA_6410.get()));
        s2_6821 = self.f_sm_948(self.g_cv_6413.get());
        iy_6822 = (self.g_slu_6414.get() * 0.5);
        if (s2_6821 > 0.0) {
            {  let t0 = self.f_mix_939(&L_6816.get(1), &wh_6817, (0.88 * s2_6821)); L_6816.set(1, t0); };
            {  let t1 = self.f_mix_939(&L_6816.get(2), &wh_6817, (0.42 * s2_6821)); L_6816.set(2, t1); };
            {  let t2 = self.f_mix_939(&L_6816.get(3), &wh_6817, (0.2 * s2_6821)); L_6816.set(3, t2); };
        } else {
            if (iy_6822 > 0.0) {
                {  let t3 = self.f_mix_939(&L_6816.get(1), &wh_6817, iy_6822); L_6816.set(1, t3); };
            }
        }
        y_6808 = 0;;
        'l1: while ((y_6808 as f64) < h_6806) {
            u_6811 = (if wl_6815 { ((y_6808 as f64) / h_6806) } else { (1.0 - ((y_6808 as f64) / h_6806)) });;
            sh_6812 = i64f(m::round(((((-le_6818) * u_6811) * u_6811) + (((sg_6819 * u_6811) * (0.4 + self.g_WD_6406.get())) * (if wl_6815 { 1.0 } else { u_6811 })))));;
            j_6809 = 0;;
            'l2: while ((j_6809 as f64) < w_6805) {
                'c2: {
                    c_6810 = m_6807.getif({ let a_ = (((y_6808 as f64) * w_6805) + (j_6809 as f64)); p_6823 = a_; a_ });;
                    if !(c_6810 != 0) {
                        break 'c2;
                    }
                    self.f_px_942_2(((x0_6813 + j_6809) + (if (c_6810 == 4) { 0 } else { sh_6812 })), (y0_6814 + (y_6808 as f64)), &(if ((((self.g_RIA_6410.get() > 0.1) && (c_6810 != 4)) && ((j_6809 as f64) < (w_6805 * 0.6))) && ((j_6809 < 2) || !(m_6807.getif((p_6823 - 2.0)) != 0))) { rim_6820.clone() } else { L_6816.get(c_6810) }), f64::NAN);
                }
                j_6809 = j_6809 + 1;
            }
            y_6808 = y_6808 + 1;
        }
    }

    fn f_clamp_936_2(&self, v_6538: i64, a_6539: i64, b_6540: i64) -> i64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_scl_940(&self, c_6548: &Arr<f64>, k_6549: f64) -> Arr<f64> {
        let mut c_6548 = c_6548.clone();
        return Arr::<f64>::of(vec![(self.f_clamp_936_2((i32f(((c_6548.get(0) * k_6549) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_2((i32f(((c_6548.get(1) * k_6549) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_2((i32f(((c_6548.get(2) * k_6549) + 0.5)) | i32i(0)), 0, 255) as f64)]);
    }

    fn f_lerp_937_1(&self, a_6541: i64, b_6542: i64, t_6543: f64) -> f64 {
        return ((a_6541 as f64) + (((b_6542 - a_6541) as f64) * t_6543));
    }

    fn f_puffs_976(&self, x_6838: f64, y_6839: f64, a_6840: f64, sd_6841: f64) {
        let mut i_6842: i64 = 0;
        let mut q_6843: f64 = f64::NAN;
        i_6842 = 0;
        'l1: while (i_6842 < 5) {
            q_6843 = ((((self.g_t_6393.get() * 0.16) + ((i_6842 as f64) / 5.0)) + (sd_6841 * 0.13)) % 1.0);
            self.f_rect_941(((x_6838 - ((self.g_WD_6406.get() * 22.0) * q_6843)) + m::sin((((i_6842 * 2) as f64) + (self.g_t_6393.get() * 0.4)))), (y_6839 - (q_6843 * self.f_lerp_937_1(9, 3, m::min(1.0, self.g_WD_6406.get())))), ((if (q_6843 > 0.4) { 2 } else { 1 }) as f64), ((if (q_6843 > 0.4) { 2 } else { 1 }) as f64), &self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), (a_6840 * (1.0 - q_6843)));
            i_6842 = i_6842 + 1;
        }
    }

    fn f_glow_947_1(&self, cx_6602: f64, cy_6603: f64, r_6604: i64, col_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6607: i64 = 0;
        let mut j_6608: i64 = 0;
        let mut d_6609: i64 = 0;
        let mut x_6610: i64 = 0;
        let mut y_6611: i64 = 0;
        let mut p_6612: i64 = 0;
        let mut r2_6613: i64 = 0;
        let mut cx_2_10036: i64 = 0;
        let mut cy_2_10037: i64 = 0;
        let mut col_2_10038: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10042: f64 = f64::NAN;
        if self.g_GQ_6370.get().some() {
            let _ = self.g_GQ_6370.r().push(R::new(S14 { _0_: Cell::new(cx_6602), _1_: Cell::new(cy_6603), _2_: Cell::new((r_6604 as f64)), _3_: JC::new(col_6605.clone()), _4_: Cell::new(a_6606) }));
            return;
        }
        if (a_6606 < 0.02) {
            return;
        }
        col_2_10038 = self.f_C_1(&col_6605);;
        cx_2_10036 = i64f(m::round(cx_6602));;
        cy_2_10037 = (i64f(m::round(cy_6603)) + self.g_OY_6375.get());;
        r2_6613 = (r_6604 * r_6604);
        j_6608 = (-r_6604);;
        'l1: while (j_6608 <= r_6604) {
            'c1: {
                y_6611 = (cy_2_10037 + j_6608);;
                if ((y_6611 < 0) || (y_6611 >= 64)) {
                    break 'c1;
                }
                i_6607 = (-r_6604);;
                'l2: while (i_6607 <= r_6604) {
                    'c2: {
                        x_6610 = (cx_2_10036 + i_6607);;
                        d_6609 = ((i_6607 * i_6607) + (j_6608 * j_6608));;
                        if (((d_6609 > r2_6613) || (x_6610 < 0)) || (x_6610 >= 128)) {
                            break 'c2;
                        }
                        d_2_10042 = (a_6606 * (1.0 - (m::sqrt((d_6609 as f64)) / (r_6604 as f64))));;
                        p_6612 = (((y_6611 * 128) + x_6610) * 3);;
                        l_g_fb_5.set(p_6612, m::min(255.0, ((l_g_fb_5.geti(p_6612) as f64) + (col_2_10038.get(0) * d_2_10042))));;
                        l_g_fb_5.set((p_6612 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6612 + 1)) as f64) + (col_2_10038.get(1) * d_2_10042))));;
                        l_g_fb_5.set((p_6612 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6612 + 2)) as f64) + (col_2_10038.get(2) * d_2_10042))));;
                    }
                    i_6607 = i_6607 + 1;
                }
            }
            j_6608 = j_6608 + 1;
        }
    }

    fn f_house_975(&self, x_6824: f64, w_6825: f64, h_6826: f64, wall_6827: &Arr<f64>, roof_6828: &Arr<f64>, k_6829: f64) {
        let mut y_6830: i64 = 0;
        let mut i_6831: i64 = 0;
        let mut rh_6832: i64 = 0;
        let mut wc_6833: Arr<f64> = <Arr<f64>>::u();
        let mut rc_6834: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6835: Arr<f64> = <Arr<f64>>::u();
        let mut lx_6836: i64 = 0;
        let mut n_6837: i64 = 0;
        let mut i_2_10139: i64 = 0;
        let mut n_3_10141: f64 = f64::NAN;
        y_6830 = 38;
        rh_6832 = 8.min(i64f(m::round((w_6825 * 0.36))));
        wc_6833 = self.f_A_954(&wall_6827);
        rc_6834 = self.f_A_954(&roof_6828);
        wh_6835 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        lx_6836 = 0;
        self.f_rect_941(x_6824, ((y_6830 as f64) - h_6826), w_6825, h_6826, &wc_6833, f64::NAN);
        self.f_vl_944_1((if (lx_6836 != 0) { x_6824 } else { ((x_6824 + w_6825) - 1.0) }), ((y_6830 as f64) - h_6826), h_6826, &self.f_scl_940(&wc_6833, 0.85), f64::NAN);
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_1((if (lx_6836 != 0) { ((x_6824 + w_6825) - 1.0) } else { x_6824 }), ((y_6830 as f64) - h_6826), h_6826, &self.f_mix_939(&wc_6833, &self.g_RIM_6409.get(), (0.7 * self.g_RIA_6410.get())), f64::NAN);
        }
        i_6831 = 0;;
        'l1: while (i_6831 < rh_6832) {
            n_6837 = (if ((i32f(k_6829) & i32i(1)) != 0) { i64f(m::round((((i_6831 as f64) * (w_6825 / 2.0)) / (rh_6832 as f64)))) } else { i64f(m::round(((i_6831 as f64) * 0.7))) });;
            self.f_hl_943_0(((x_6824 - 1.0) + (n_6837 as f64)), ((((y_6830 as f64) - h_6826) - 1.0) - (i_6831 as f64)), ((w_6825 + 2.0) - ((n_6837 * 2) as f64)), &(if (i_6831 > ((rh_6832 - 1) - i64f(m::round((self.g_cv_6413.get() * (rh_6832 as f64)))))) { wh_6835.clone() } else { rc_6834.clone() }), f64::NAN);
            i_6831 = i_6831 + 1;
        }
        if (self.g_cv_6413.get() > 0.5) {
            self.f_hl_943_0((x_6824 - 1.0), (((y_6830 as f64) - h_6826) - 1.0), (w_6825 + 2.0), &rc_6834, f64::NAN);
        }
        if ((i32f(k_6829) & i32i(2)) != 0) {
            self.f_rect_941(((x_6824 + w_6825) - 5.0), ((((y_6830 as f64) - h_6826) - (rh_6832 as f64)) - 2.0), 2.0, 4.0, &self.f_A_954(&Arr::of(vec![208.0, 136.0, 128.0])), f64::NAN);
            if (k_6829 > 5.0) {
                self.f_puffs_976(((x_6824 + w_6825) - 4.0), ((((y_6830 as f64) - h_6826) - (rh_6832 as f64)) - 3.0), 0.5, k_6829);
            }
        }
        n_3_10141 = self.g_NLIT_6418.get();;
        i_2_10139 = 2;;
        'l2: while ((i_2_10139 as f64) < (w_6825 - 3.0)) {
            self.f_rect_941((x_6824 + (i_2_10139 as f64)), (((y_6830 as f64) - h_6826) + 2.0), 2.0, 3.0, &(if ((n_3_10141 > 0.1) && (self.f_hsh_938_1((x_6824 + (i_2_10139 as f64))) < 0.75)) { self.f_mix_939(&self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])), &self.f_mix_939(&Arr::of(vec![255.0, 216.0, 112.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)), n_3_10141) } else { self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])) }), f64::NAN);
            if ((h_6826 > 11.0) && (i_2_10139 != 7)) {
                self.f_rect_941((x_6824 + (i_2_10139 as f64)), (((y_6830 as f64) - h_6826) + 8.0), 2.0, 3.0, &(if ((n_3_10141 > 0.1) && (self.f_hsh_938_1((x_6824 + ((i_2_10139 * 3) as f64))) < 0.7)) { self.f_mix_939(&self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])), &self.f_mix_939(&Arr::of(vec![255.0, 200.0, 96.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)), n_3_10141) } else { self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])) }), f64::NAN);
            }
            i_2_10139 = (i_2_10139 + 5);;
        }
        self.f_rect_941((x_6824 + 7.0), ((y_6830 - 5) as f64), 3.0, 5.0, &self.f_A_954(&Arr::of(vec![168.0, 100.0, 108.0])), f64::NAN);
        if (n_3_10141 > 0.2) {
            self.f_glow_947_1((x_6824 + ((i32f(w_6825) >> (1 & 31)) as f64)), (((y_6830 as f64) - h_6826) + 5.0), 9, &Arr::of(vec![255.0, 156.0, 64.0]), ((0.22 * n_3_10141) * (1.0 - self.g_HZ_6402.get())));
        }
    }

    fn f_win_977_0(&self, x_6844: f64, y_6845: f64, w_6846: f64, h_6847: i64) {
        let mut n_6848: f64 = f64::NAN;
        n_6848 = self.g_NLIT_6418.get();
        self.f_rect_941(x_6844, y_6845, w_6846, (h_6847 as f64), &(if ((n_6848 > 0.1) && (self.f_hsh_938_1(((((x_6844 * 0.0) + (y_6845 * 3.0)) + w_6846) + (h_6847 as f64))) >= 0.0)) { self.f_mix_939(&self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])), &self.f_mix_939(&Arr::of(vec![255.0, 208.0, 112.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)), n_6848) } else { self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])) }), f64::NAN);
    }

    fn f_church_978(&self, x_6849: f64) {
        let mut y_6850: i64 = 0;
        let mut w_6851: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6852: Arr<f64> = <Arr<f64>>::u();
        let mut r_6853: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6854: Arr<f64> = <Arr<f64>>::u();
        let mut i_6855: i64 = 0;
        let mut wh_6856: Arr<f64> = <Arr<f64>>::u();
        let mut k_6857: bool = false;
        let mut i_2_10143: i64 = 0;
        let mut i_3_10144: i64 = 0;
        y_6850 = 38;
        w_6851 = self.f_A_954(&Arr::of(vec![255.0, 240.0, 220.0]));
        w2_6852 = self.f_A_954(&Arr::of(vec![220.0, 200.0, 204.0]));
        r_6853 = self.f_A_954(&Arr::of(vec![108.0, 140.0, 188.0]));
        r2_6854 = self.f_A_954(&Arr::of(vec![84.0, 116.0, 168.0]));
        wh_6856 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        k_6857 = (self.g_cv_6413.get() > 0.5);
        self.f_rect_941((x_6849 - 6.0), ((y_6850 - 18) as f64), 10.0, 18.0, &w_6851, f64::NAN);
        self.f_rect_941((x_6849 + 2.0), ((y_6850 - 18) as f64), 2.0, 18.0, &w2_6852, f64::NAN);
        i_6855 = 0;;
        'l1: while (i_6855 < 11) {
            self.f_hl_943_0(((x_6849 - 6.0) + (i64f(m::round(((i_6855 as f64) * 0.46))) as f64)), (((y_6850 - 19) - i_6855) as f64), (1.max((10 - i64f(m::round(((i_6855 as f64) * 0.92))))) as f64), &(if ((k_6857 && (i_6855 > 1)) && (i_6855 < 8)) { wh_6856.clone() } else { r_6853.clone() }), f64::NAN);
            if (i_6855 < 8) {
                self.f_px_942_3(((x_6849 + 3.0) - (i64f(m::round(((i_6855 as f64) * 0.46))) as f64)), ((y_6850 - 19) - i_6855), &r2_6854, f64::NAN);
            }
            i_6855 = i_6855 + 1;
        }
        self.f_hl_943_0((x_6849 - 7.0), ((y_6850 - 19) as f64), 12.0, &w2_6852, f64::NAN);
        self.f_rect_941((x_6849 + 4.0), ((y_6850 - 11) as f64), 21.0, 11.0, &w_6851, f64::NAN);
        i_2_10143 = 0;;
        'l2: while (i_2_10143 < 6) {
            self.f_hl_943_0((x_6849 + 4.0), (((y_6850 - 12) - i_2_10143) as f64), ((22 - i_2_10143) as f64), &(if ((self.g_cv_6413.get() * 6.0) > ((5 - i_2_10143) as f64)) { wh_6856.clone() } else { r_6853.clone() }), f64::NAN);
            i_2_10143 = i_2_10143 + 1;
        }
        self.f_hl_943_0((x_6849 + 4.0), ((y_6850 - 12) as f64), 22.0, &r2_6854, f64::NAN);
        self.f_rect_941((x_6849 - 3.0), ((y_6850 - 16) as f64), 4.0, 4.0, &self.f_A_954(&Arr::of(vec![255.0, 250.0, 240.0])), f64::NAN);
        self.f_px_942_3((x_6849 - 2.0), (y_6850 - 15), &self.f_A_954(&Arr::of(vec![80.0, 80.0, 124.0])), f64::NAN);
        self.f_px_942_3((x_6849 - 1.0), (y_6850 - 14), &self.f_A_954(&Arr::of(vec![80.0, 80.0, 124.0])), f64::NAN);
        i_3_10144 = 0;;
        'l3: while (i_3_10144 < 4) {
            self.f_win_977_0(((x_6849 + 7.0) + ((i_3_10144 * 5) as f64)), ((y_6850 - 9) as f64), 2.0, 5);
            i_3_10144 = i_3_10144 + 1;
        }
        self.f_win_977_0((x_6849 - 3.0), ((y_6850 - 10) as f64), 3.0, 3);
        self.f_rect_941((x_6849 - 3.0), ((y_6850 - 6) as f64), 4.0, 6.0, &self.f_A_954(&Arr::of(vec![168.0, 100.0, 108.0])), f64::NAN);
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0((x_6849 - 6.0), ((y_6850 - 18) as f64), 18, &self.f_mix_939(&w_6851, &self.g_RIM_6409.get(), (0.75 * self.g_RIA_6410.get())), f64::NAN);
        }
        if (self.g_NLIT_6418.get() > 0.2) {
            self.f_glow_947_0((x_6849 + 14.0), (y_6850 - 7), 10, &Arr::of(vec![255.0, 156.0, 64.0]), ((0.22 * self.g_NLIT_6418.get()) * (1.0 - self.g_HZ_6402.get())));
        }
    }

    fn f_line_946_0(&self, x0_6589: f64, y0_6590: i64, x1_6591: f64, y1_6592: f64, c_6593: &Arr<f64>, a_6594: f64) {
        let mut dx_6595: i64 = 0;
        let mut dy_6596: i64 = 0;
        let mut sx_6597: i64 = 0;
        let mut sy_6598: i64 = 0;
        let mut e_6599: i64 = 0;
        let mut n_6600: i64 = 0;
        let mut q_6601: i64 = 0;
        let mut x0_2_10031: i64 = 0;
        let mut y0_2_10032: i64 = 0;
        let mut x1_2_10033: i64 = 0;
        let mut y1_2_10034: i64 = 0;
        x0_2_10031 = i64f(m::round(x0_6589));;
        y0_2_10032 = y0_6590;;
        x1_2_10033 = i64f(m::round(x1_6591));;
        y1_2_10034 = i64f(m::round(y1_6592));;
        dx_6595 = (x1_2_10033 - x0_2_10031).abs();
        dy_6596 = (-((y1_2_10034 - y0_2_10032).abs()));
        sx_6597 = (if (x0_2_10031 < x1_2_10033) { 1 } else { (-1) });
        sy_6598 = (if (y0_2_10032 < y1_2_10034) { 1 } else { (-1) });
        e_6599 = (dx_6595 + dy_6596);
        n_6600 = 0;
        'l1: loop {
            self.f_px_942_1(x0_2_10031, y0_2_10032, &c_6593, a_6594);
            if (((x0_2_10031 == x1_2_10033) && (y0_2_10032 == y1_2_10034)) || ({ let o_ = n_6600; n_6600 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6601 = (2 * e_6599);;
            if (q_6601 >= dy_6596) {
                e_6599 = (e_6599 + dy_6596);;
                x0_2_10031 = (x0_2_10031 + sx_6597);;
            }
            if (q_6601 <= dx_6595) {
                e_6599 = (e_6599 + dx_6595);;
                y0_2_10032 = (y0_2_10032 + sy_6598);;
            }
        }
    }

    fn f_mill_980(&self, x_6872: f64) {
        let mut y_6873: i64 = 0;
        let mut w_6874: Arr<f64> = <Arr<f64>>::u();
        let mut st_6875: Arr<f64> = <Arr<f64>>::u();
        let mut r_6876: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6877: Arr<f64> = <Arr<f64>>::u();
        let mut i_6878: i64 = 0;
        let mut a_6879: f64 = f64::NAN;
        let mut wx_6880: f64 = f64::NAN;
        let mut wy_6881: i64 = 0;
        let mut c_6882: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6883: Arr<f64> = <Arr<f64>>::u();
        let mut b_6884: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10150: i64 = 0;
        let mut i_3_10151: i64 = 0;
        let mut i_4_10152: i64 = 0;
        let mut a_3_10154: f64 = f64::NAN;
        y_6873 = 38;
        w_6874 = self.f_A_954(&Arr::of(vec![255.0, 232.0, 208.0]));
        st_6875 = self.f_A_954(&Arr::of(vec![200.0, 188.0, 200.0]));
        r_6876 = self.f_A_954(&Arr::of(vec![200.0, 108.0, 116.0]));
        wh_6877 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        wx_6880 = (x_6872 - 8.0);
        wy_6881 = (y_6873 - 1);
        c_6882 = self.f_A_954(&Arr::of(vec![168.0, 124.0, 132.0]));
        c2_6883 = self.f_A_954(&Arr::of(vec![124.0, 92.0, 120.0]));
        b_6884 = self.f_A_954(&Arr::of(vec![220.0, 232.0, 240.0]));
        self.f_rect_941(x_6872, ((y_6873 - 16) as f64), 24.0, 16.0, &w_6874, f64::NAN);
        self.f_rect_941(x_6872, ((y_6873 - 6) as f64), 24.0, 6.0, &st_6875, f64::NAN);
        i_6878 = 0;;
        'l1: while (i_6878 < 8) {
            self.f_hl_943_0(((x_6872 - 1.0) + (i_6878 as f64)), (((y_6873 - 17) - i_6878) as f64), ((26 - (2 * i_6878)) as f64), &(if ((self.g_cv_6413.get() * 8.0) > ((7 - i_6878) as f64)) { wh_6877.clone() } else { r_6876.clone() }), f64::NAN);
            i_6878 = i_6878 + 1;
        }
        i_2_10150 = 0;;
        'l2: while (i_2_10150 < 3) {
            self.f_rect_941(((x_6872 + 4.0) + ((i_2_10150 * 7) as f64)), ((y_6873 - 13) as f64), 3.0, 4.0, &(if (self.g_NLIT_6418.get() > 0.1) { self.f_mix_939(&self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])), &self.f_mix_939(&Arr::of(vec![255.0, 208.0, 112.0]), &self.g_HZC_6403.get(), (self.g_HZ_6402.get() * 0.6)), self.g_NLIT_6418.get()) } else { self.f_A_954(&Arr::of(vec![124.0, 156.0, 180.0])) }), f64::NAN);
            i_2_10150 = i_2_10150 + 1;
        }
        self.f_rect_941((x_6872 + 14.0), ((y_6873 - 6) as f64), 4.0, 6.0, &self.f_A_954(&Arr::of(vec![140.0, 92.0, 112.0])), f64::NAN);
        if (self.g_NLIT_6418.get() > 0.2) {
            self.f_glow_947_0((x_6872 + 12.0), (y_6873 - 11), 12, &Arr::of(vec![255.0, 156.0, 64.0]), ((0.22 * self.g_NLIT_6418.get()) * (1.0 - self.g_HZ_6402.get())));
        }
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0((if (self.g_N_6391.get() > self.g_U_6390.get()) { (x_6872 + 23.0) } else { x_6872 }), ((y_6873 - 16) as f64), 16, &self.f_mix_939(&w_6874, &self.g_RIM_6409.get(), (0.7 * self.g_RIA_6410.get())), f64::NAN);
        }
        i_3_10151 = 0;;
        'l3: while (i_3_10151 < 44) {
            a_6879 = (((i_3_10151 as f64) / 44.0) * 6.283185307179586);;
            self.f_px_942_3((wx_6880 + (i64f(m::round((m::cos(a_6879) * 8.0))) as f64)), (wy_6881 + i64f(m::round((m::sin(a_6879) * 8.0)))), &c_6882, f64::NAN);
            self.f_px_942_3((wx_6880 + (i64f(m::round((m::cos(a_6879) * 7.0))) as f64)), (wy_6881 + i64f(m::round((m::sin(a_6879) * 7.0)))), &c_6882, f64::NAN);
            i_3_10151 = i_3_10151 + 1;
        }
        i_4_10152 = 0;;
        'l4: while (i_4_10152 < 8) {
            a_3_10154 = (self.g_S_6392.r().d[19].get() + (((i_4_10152 as f64) * 6.283185307179586) / 8.0));;
            self.f_line_946_0(wx_6880, wy_6881, (wx_6880 + (m::cos(a_3_10154) * 7.0)), ((wy_6881 as f64) + (m::sin(a_3_10154) * 7.0)), &c2_6883, f64::NAN);
            self.f_rect_941(((wx_6880 + (m::cos(a_3_10154) * 9.0)) - 0.5), (((wy_6881 as f64) + (m::sin(a_3_10154) * 9.0)) - 0.5), 2.0, 2.0, &(if ((m::sin(a_3_10154) < 0.0) && (m::cos(a_3_10154) < 0.3)) { b_6884.clone() } else { c_6882.clone() }), f64::NAN);
            i_4_10152 = i_4_10152 + 1;
        }
        self.f_rect_941((wx_6880 - 1.0), ((wy_6881 - 1) as f64), 3.0, 3.0, &c2_6883, f64::NAN);
    }

    fn f_px_942_5(&self, x_6566: f64, y_6567: f64, c_6568: &Arr<f64>, a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568.clone();
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = i64f(m::floor(x_6566));;
        y_2_10029 = (i64f(m::floor(y_6567)) + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_windmill_979(&self, x_6858: f64) {
        let mut y_6859: i64 = 0;
        let mut i_6860: i64 = 0;
        let mut w_6861: i64 = 0;
        let mut a_6862: f64 = f64::NAN;
        let mut j_6863: i64 = 0;
        let mut wl_6864: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6865: Arr<f64> = <Arr<f64>>::u();
        let mut cp_6866: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6867: Arr<f64> = <Arr<f64>>::u();
        let mut ar_6868: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6869: Arr<f64> = <Arr<f64>>::u();
        let mut hx_6870: f64 = f64::NAN;
        let mut hy_6871: i64 = 0;
        let mut i_2_10145: i64 = 0;
        let mut i_3_10146: i64 = 0;
        y_6859 = 38;
        wl_6864 = self.f_A_954(&Arr::of(vec![255.0, 244.0, 228.0]));
        w2_6865 = self.f_A_954(&Arr::of(vec![216.0, 196.0, 200.0]));
        cp_6866 = self.f_A_954(&Arr::of(vec![92.0, 132.0, 180.0]));
        sl_6867 = self.f_A_954(&Arr::of(vec![208.0, 108.0, 100.0]));
        ar_6868 = self.f_A_954(&Arr::of(vec![140.0, 108.0, 116.0]));
        wh_6869 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        hx_6870 = (x_6858 - 5.0);
        hy_6871 = (y_6859 - 22);
        i_6860 = 0;;
        'l1: while (i_6860 < 21) {
            w_6861 = (6 - i64f(m::round(((i_6860 as f64) * 0.13))));;
            self.f_hl_943_0((x_6858 - (w_6861 as f64)), (((y_6859 - 1) - i_6860) as f64), (((w_6861 * 2) + 1) as f64), &wl_6864, f64::NAN);
            self.f_hl_943_0(((x_6858 + (w_6861 as f64)) - 2.0), (((y_6859 - 1) - i_6860) as f64), 3.0, &w2_6865, f64::NAN);
            i_6860 = i_6860 + 1;
        }
        i_2_10145 = 0;;
        'l2: while (i_2_10145 < 4) {
            self.f_hl_943_0(((x_6858 - 4.0) + ((if (i_2_10145 > 2) { 1 } else { 0 }) as f64)), (((y_6859 - 22) - i_2_10145) as f64), ((9 - (if (i_2_10145 > 2) { 2 } else { 0 })) as f64), &(if ((self.g_cv_6413.get() > 0.5) && (i_2_10145 > 1)) { wh_6869.clone() } else { cp_6866.clone() }), f64::NAN);
            i_2_10145 = i_2_10145 + 1;
        }
        self.f_win_977_0(x_6858, ((y_6859 - 15) as f64), 2.0, 3);
        self.f_win_977_0((x_6858 - 2.0), ((y_6859 - 8) as f64), 2.0, 3);
        self.f_rect_941((x_6858 - 1.0), ((y_6859 - 4) as f64), 3.0, 4.0, &self.f_A_954(&Arr::of(vec![168.0, 100.0, 108.0])), f64::NAN);
        self.f_hl_943_0((x_6858 - 7.0), ((y_6859 - 11) as f64), 15.0, &w2_6865, f64::NAN);
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0((x_6858 - 5.0), ((y_6859 - 20) as f64), 9, &self.f_mix_939(&wl_6864, &self.g_RIM_6409.get(), (0.7 * self.g_RIA_6410.get())), f64::NAN);
        }
        i_3_10146 = 0;;
        'l3: while (i_3_10146 < 6) {
            a_6862 = (self.g_S_6392.r().d[19].get() + (((i_3_10146 as f64) * 6.283185307179586) / 6.0));;
            j_6863 = 2;;
            'l4: while (j_6863 < 15) {
                self.f_px_942_5((hx_6870 + (m::cos(a_6862) * (j_6863 as f64))), ((hy_6871 as f64) + (m::sin(a_6862) * (j_6863 as f64))), &ar_6868, f64::NAN);
                if (j_6863 > 4) {
                    self.f_px_942_5(((hx_6870 + (m::cos(a_6862) * (j_6863 as f64))) - (m::sin(a_6862) * 1.3)), (((hy_6871 as f64) + (m::sin(a_6862) * (j_6863 as f64))) + (m::cos(a_6862) * 1.3)), &sl_6867, f64::NAN);
                }
                j_6863 = j_6863 + 1;
            }
            i_3_10146 = i_3_10146 + 1;
        }
        self.f_rect_941((hx_6870 - 1.0), ((hy_6871 - 1) as f64), 3.0, 3.0, &ar_6868, f64::NAN);
    }

    fn f_granary_981(&self, x_6885: f64) {
        let mut y_6886: i64 = 0;
        let mut i_6887: i64 = 0;
        let mut j_6888: f64 = f64::NAN;
        let mut k_6889: i64 = 0;
        let mut c_6890: Arr<f64> = <Arr<f64>>::u();
        let mut h_6891: f64 = f64::NAN;
        let mut wh_6892: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10158: i64 = 0;
        y_6886 = 38;
        wh_6892 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        k_6889 = 0;;
        'l1: while (k_6889 < 3) {
            c_6890 = self.f_A_954(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![216.0, 128.0, 108.0]), Arr::of(vec![240.0, 200.0, 144.0]), Arr::of(vec![200.0, 120.0, 128.0])])).get(k_6889));;
            h_6891 = vg(&([15.0, 13.0, 17.0]), k_6889);;
            j_6888 = (x_6885 + ((k_6889 * 15) as f64));;
            self.f_rect_941(j_6888, ((y_6886 as f64) - h_6891), 14.0, h_6891, &c_6890, f64::NAN);
            i_6887 = 0;;
            'l2: while (i_6887 < 7) {
                self.f_rect_941((j_6888 + (i_6887 as f64)), ((((y_6886 as f64) - h_6891) - 1.0) - (i_6887 as f64)), ((14 - (i_6887 * 2)) as f64), 1.0, &c_6890, f64::NAN);
                if ((k_6889 != 1) || ((i_6887 % 2) == 0)) {
                    self.f_px_942_5((j_6888 + (i_6887 as f64)), ((((y_6886 as f64) - h_6891) - 1.0) - (i_6887 as f64)), &(if (self.g_cv_6413.get() > 0.4) { wh_6892.clone() } else { self.f_A_954(&Arr::of(vec![255.0, 240.0, 220.0])) }), f64::NAN);
                    self.f_px_942_5(((j_6888 + 13.0) - (i_6887 as f64)), ((((y_6886 as f64) - h_6891) - 1.0) - (i_6887 as f64)), &(if (self.g_cv_6413.get() > 0.4) { wh_6892.clone() } else { self.f_A_954(&Arr::of(vec![255.0, 240.0, 220.0])) }), f64::NAN);
                }
                i_6887 = i_6887 + 1;
            }
            self.f_vl_944_1((j_6888 + 13.0), ((y_6886 as f64) - h_6891), h_6891, &self.f_scl_940(&c_6890, 0.86), f64::NAN);
            self.f_hl_943_0(j_6888, ((y_6886 - 7) as f64), 13.0, &self.f_A_954(&Arr::of(vec![255.0, 240.0, 220.0])), 0.7);
            self.f_win_977_0((j_6888 + 6.0), (((y_6886 as f64) - h_6891) - 2.0), 2.0, 3);
            i_2_10158 = 0;;
            'l3: while (i_2_10158 < 3) {
                self.f_win_977_0(((j_6888 + 2.0) + ((i_2_10158 * 4) as f64)), (((y_6886 as f64) - h_6891) + 2.0), 2.0, 3);
                if (i_2_10158 != 1) {
                    self.f_win_977_0(((j_6888 + 2.0) + ((i_2_10158 * 4) as f64)), ((y_6886 - 5) as f64), 2.0, 3);
                }
                i_2_10158 = i_2_10158 + 1;
            }
            self.f_rect_941((j_6888 + 5.0), ((y_6886 - 5) as f64), 4.0, 5.0, &self.f_A_954(&Arr::of(vec![124.0, 92.0, 120.0])), f64::NAN);
            if (self.g_RIA_6410.get() > 0.1) {
                self.f_vl_944_1(j_6888, ((y_6886 as f64) - h_6891), h_6891, &self.f_mix_939(&c_6890, &self.g_RIM_6409.get(), (0.6 * self.g_RIA_6410.get())), f64::NAN);
            }
            k_6889 = k_6889 + 1;
        }
        if (self.g_NLIT_6418.get() > 0.2) {
            self.f_glow_947_0((x_6885 + 22.0), (y_6886 - 10), 16, &Arr::of(vec![255.0, 156.0, 64.0]), ((0.2 * self.g_NLIT_6418.get()) * (1.0 - self.g_HZ_6402.get())));
        }
    }

    fn f_vines_982(&self, x_6893: f64, w_6894: f64) {
        let mut i_6895: i64 = 0;
        let mut a_6896: Arr<f64> = <Arr<f64>>::u();
        let mut b_6897: Arr<f64> = <Arr<f64>>::u();
        let mut p_6898: Arr<f64> = <Arr<f64>>::u();
        let mut g_6899: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6900: Arr<f64> = <Arr<f64>>::u();
        a_6896 = self.f_A_954(&Arr::of(vec![140.0, 200.0, 112.0]));
        b_6897 = self.f_A_954(&Arr::of(vec![92.0, 160.0, 108.0]));
        p_6898 = self.f_A_954(&Arr::of(vec![168.0, 140.0, 136.0]));
        g_6899 = self.f_A_954(&Arr::of(vec![168.0, 120.0, 184.0]));
        wh_6900 = self.f_A_954(&Arr::of(vec![244.0, 248.0, 255.0]));
        i_6895 = 0;;
        'l1: while ((i_6895 as f64) < w_6894) {
            'c1: {
                if (((x_6893 + (i_6895 as f64)) < -6.0) || ((x_6893 + (i_6895 as f64)) > 128.0)) {
                    break 'c1;
                }
                self.f_vl_944_0(((x_6893 + (i_6895 as f64)) + 2.0), 34.0, 4, &p_6898, f64::NAN);
                self.f_rect_941((x_6893 + (i_6895 as f64)), 32.0, 5.0, 3.0, &b_6897, f64::NAN);
                self.f_hl_943_0(((x_6893 + (i_6895 as f64)) + ((if ((i_6895 % 12) != 0) { 1 } else { 0 }) as f64)), 31.0, 4.0, &(if (self.g_cv_6413.get() > 0.4) { wh_6900.clone() } else { a_6896.clone() }), f64::NAN);
                self.f_px_942_3(((x_6893 + (i_6895 as f64)) + 1.0), 33, &a_6896, f64::NAN);
                if (self.g_cv_6413.get() < 0.4) {
                    self.f_px_942_3(((x_6893 + (i_6895 as f64)) + 3.0), 34, &g_6899, f64::NAN);
                }
            }
            i_6895 = (i_6895 + 6);;
        }
    }

    fn f_lamp_983(&self, x_6901: f64, h_6902: i64) {
        let mut c_6903: Arr<f64> = <Arr<f64>>::u();
        let mut y_6904: i64 = 0;
        c_6903 = self.f_A_954(&Arr::of(vec![124.0, 132.0, 156.0]));
        y_6904 = 38;
        self.f_vl_944_0(x_6901, ((y_6904 - h_6902) as f64), h_6902, &c_6903, f64::NAN);
        self.f_rect_941((x_6901 - 1.0), (((y_6904 - h_6902) - 3) as f64), 3.0, 3.0, &self.f_mix_939(&self.f_A_954(&Arr::of(vec![232.0, 240.0, 240.0])), &Arr::of(vec![255.0, 240.0, 184.0]), self.g_NLIT_6418.get()), f64::NAN);
        self.f_hl_943_0((x_6901 - 1.0), (((y_6904 - h_6902) - 4) as f64), 3.0, &c_6903, f64::NAN);
        self.f_glow_947_0(x_6901, ((y_6904 - h_6902) - 2), 8, &Arr::of(vec![255.0, 184.0, 88.0]), (0.5 * self.g_NLIT_6418.get()));
    }

    fn f_gust_958_1(&self, x_6659: i64) -> f64 {
        let mut u_6660: f64 = f64::NAN;
        let mut n_6661: i64 = 0;
        u_6660 = (((self.g_t_6393.get() * 30.0) + (x_6659 as f64)) / 170.0);
        n_6661 = i64f(m::floor(u_6660));
        u_6660 = (u_6660 - (n_6661 as f64));;
        return self.f_clamp_936_0((0.2 + ((0.6 + (0.35 * self.f_hsh_938_1(((n_6661 as f64) * 3.1)))) * (if (u_6660 < 0.22) { self.f_sm_948((u_6660 / 0.22)) } else { self.f_sm_948(((1.0 - u_6660) / 0.6)) }))), 0, 1);
    }

    fn f_quay_985_1(&self, X_6916: i64) -> bool {
        return (((X_6916 > 24) && (X_6916 < 312)) || ((X_6916 > 3284) && (X_6916 < 3410)));
    }

    fn f_inlock_986_1(&self, X_6917: i64) -> bool {
        return ((X_6917 >= (1950 - 14)) && (X_6917 < (1950 + 156)));
    }

    fn f_edge_993(&self, wh_6949: &Arr<f64>) {
        let mut x_6950: i64 = 0;
        let mut i_6951: i64 = 0;
        let mut k_6952: i64 = 0;
        let mut h_6953: f64 = f64::NAN;
        let mut c_6954: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6955: Arr<f64> = <Arr<f64>>::u();
        let mut b_6956: Arr<f64> = <Arr<f64>>::u();
        let mut w_6957: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6958: Arr<f64> = <Arr<f64>>::u();
        let mut le_6959: f64 = f64::NAN;
        let mut X_6960: f64 = f64::NAN;
        let mut rd_6961: bool = false;
        let mut k_2_10176: i64 = 0;
        let mut h_2_10178: i64 = 0;
        let mut x_3_10182: f64 = f64::NAN;
        c_6954 = self.f_A_954(&Arr::of(vec![148.0, 200.0, 120.0]));
        c2_6955 = self.f_A_954(&Arr::of(vec![112.0, 172.0, 120.0]));
        b_6956 = self.f_A_954(&Arr::of(vec![176.0, 128.0, 112.0]));
        w_6957 = self.f_A_954(&Arr::of(vec![255.0, 250.0, 240.0]));
        w2_6958 = self.f_A_954(&Arr::of(vec![212.0, 196.0, 204.0]));
        k_6952 = i64f(m::floor(((self.g_S_6392.r().d[2].get() - 6.0) / 4.0)));;
        'l1: while (((k_6952 * 4) as f64) < ((self.g_S_6392.r().d[2].get() + 128.0) + 6.0)) {
            'c1: {
                X_6960 = (((((k_6952 * 4) % 3600) + 3600) % 3600) as f64);;
                h_6953 = self.f_hsh_938_1((X_6960 * 3.3));;
                if ((self.f_quay_985_0(X_6960) || self.f_inlock_986_0(X_6960)) || self.f_inlock_986_0((X_6960 + 10.0))) {
                    break 'c1;
                }
                rd_6961 = ((((X_6960 > 1690.0) && (X_6960 < 1870.0)) || ((X_6960 > 800.0) && (X_6960 < 860.0))) || ((X_6960 > 3230.0) && (X_6960 < 3280.0)));;
                if (h_6953 > (if rd_6961 { 0.8 } else { 0.16 })) {
                    break 'c1;
                }
                x_6950 = i64f(m::round(((((k_6952 * 4) as f64) - self.g_S_6392.r().d[2].get()) + (h_6953 * 4.0))));;
                h_2_10178 = (3 + i64f(m::round((self.f_hsh_938_1((X_6960 * 1.7)) * ((if rd_6961 { 7 } else { 2 }) as f64)))));;
                le_6959 = ((self.g_WD_6406.get() * (1.0 + (2.0 * self.f_gust_958_1(x_6950)))) + (m::sin(((self.g_t_6393.get() * 1.1) + X_6960)) * 0.3));;
                i_6951 = 0;;
                'l2: while (i_6951 < h_2_10178) {
                    self.f_px_942_1((x_6950 - i64f(m::round((((((le_6959 * (i_6951 as f64)) * (i_6951 as f64)) / (h_2_10178 as f64)) / (h_2_10178 as f64)) * 1.6)))), (42 - i_6951), &(if ((self.g_cv_6413.get() > 0.4) && (i_6951 > (h_2_10178 - 2))) { wh_6949.clone() } else { (if ((i_6951 > (h_2_10178 - 3)) && (h_2_10178 > 6)) { b_6956.clone() } else { c_6954.clone() }) }), f64::NAN);
                    if (i_6951 < (h_2_10178 - 1)) {
                        self.f_px_942_1(((x_6950 + 1) - i64f(m::round((((((le_6959 * (i_6951 as f64)) * (i_6951 as f64)) / (h_2_10178 as f64)) / (h_2_10178 as f64)) * 1.6)))), (42 - i_6951), &c2_6955, f64::NAN);
                    }
                    i_6951 = i_6951 + 1;
                }
            }
            k_6952 = k_6952 + 1;
        }
        k_2_10176 = 60;;
        'l3: while (k_2_10176 < 3600) {
            'c3: {
                if (self.f_quay_985_1(k_2_10176) || self.f_inlock_986_1(k_2_10176)) {
                    break 'c3;
                }
                x_3_10182 = self.f_sxOf_988_1(k_2_10176);;
                if ((x_3_10182 < -3.0) || (x_3_10182 > 128.0)) {
                    break 'c3;
                }
                self.f_rect_941(x_3_10182, 34.0, 3.0, 9.0, &w_6957, f64::NAN);
                self.f_vl_944_0((x_3_10182 + 2.0), 35.0, 8, &w2_6958, f64::NAN);
                self.f_rect_941(x_3_10182, 36.0, 3.0, 2.0, &self.f_A_954(&Arr::of(vec![224.0, 92.0, 92.0])), f64::NAN);
                if (self.g_cv_6413.get() > 0.3) {
                    self.f_hl_943_0(x_3_10182, 33.0, 3.0, &wh_6949, f64::NAN);
                }
            }
            k_2_10176 = (k_2_10176 + 180);;
        }
    }

    fn f_bankPart_990(&self) {
        let mut x_6922: i64 = 0;
        let mut i_6923: i64 = 0;
        let mut e_6924: R<S31> = <R<S31>>::u();
        let mut g1_6925: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6926: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6927: Arr<f64> = <Arr<f64>>::u();
        let mut pa_6928: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6929: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6930: f64 = f64::NAN;
        let mut q_6931: f64 = f64::NAN;
        let mut X_6932: f64 = f64::NAN;
        let mut i_3_10162: i64 = 0;
        let mut x_3_10165: f64 = f64::NAN;
        g1_6925 = self.f_A_954(&Arr::of(vec![164.0, 220.0, 148.0]));
        g2_6926 = self.f_A_954(&Arr::of(vec![136.0, 204.0, 136.0]));
        g3_6927 = self.f_A_954(&Arr::of(vec![108.0, 180.0, 132.0]));
        pa_6928 = self.f_A_954(&Arr::of(vec![244.0, 224.0, 184.0]));
        wh_6929 = self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0]));
        sn_6930 = self.f_sm_948(self.g_cv_6413.get());
        if (sn_6930 > 0.0) {
            g1_6925 = self.f_mix_939(&g1_6925, &wh_6929, (0.95 * sn_6930));;
            g2_6926 = self.f_mix_939(&g2_6926, &wh_6929, (0.9 * sn_6930));;
            g3_6927 = self.f_mix_939(&g3_6927, &self.f_A_954(&Arr::of(vec![200.0, 212.0, 236.0])), (0.85 * sn_6930));;
            pa_6928 = self.f_mix_939(&pa_6928, &self.f_A_954(&Arr::of(vec![228.0, 232.0, 244.0])), sn_6930);;
        }
        if (self.g_slu_6414.get() > 0.0) {
            g1_6925 = self.f_mix_939(&g1_6925, &self.f_A_954(&Arr::of(vec![208.0, 216.0, 220.0])), (self.g_slu_6414.get() * 0.55));;
            pa_6928 = self.f_mix_939(&pa_6928, &self.f_A_954(&Arr::of(vec![200.0, 200.0, 212.0])), (self.g_slu_6414.get() * 0.6));;
        }
        self.f_hl_943_0(0.0, 35.0, 128.0, &g2_6926, f64::NAN);
        self.f_rect_941(0.0, 36.0, 128.0, 2.0, &g1_6925, f64::NAN);
        self.f_hl_943_0(0.0, 38.0, 128.0, &pa_6928, f64::NAN);
        self.f_rect_941(0.0, 39.0, 128.0, 2.0, &g2_6926, f64::NAN);
        self.f_rect_941(0.0, 41.0, 128.0, 9.0, &g3_6927, f64::NAN);
        if (self.g_S_6392.r().d[11].get() > 0.02) {
            i_6923 = 0;;
            'l1: while (i_6923 < 60) {
                if (self.f_hsh_938_1(((i_6923 as f64) * 1.9)) < self.g_S_6392.r().d[11].get()) {
                    X_6932 = (((((self.f_hsh_938_1(((i_6923 as f64) * 5.7)) * 1200.0) - self.g_S_6392.r().d[2].get()) % 137.0) + 137.0) % 137.0);;
                    self.f_px_942_4(X_6932, (36 + (i_6923 % 5)), [255.0, 255.0, 255.0], f64::NAN);
                }
                i_6923 = i_6923 + 1;
            }
        }
        if (self.g_w1_6395.r().d[8].get() > 0.1) {
            x_6922 = 0;;
            'l2: while (x_6922 < 128) {
                q_6931 = self.f_gust_958_0((x_6922 as f64));;
                if (q_6931 > 0.6) {
                    self.f_vl_944_0((x_6922 as f64), 35.0, 2, &Arr::of(vec![255.0, 255.0, 255.0]), ((((q_6931 - 0.6) * 0.8) * self.g_w1_6395.r().d[8].get()) * self.g_D_6389.get()));
                }
                x_6922 = x_6922 + 1;
            }
        }
        self.f_stone_991(sn_6930, &pa_6928, &wh_6929);
        if (((self.g_U_6390.get() * self.g_SUN_6404.get()) + (self.g_N_6391.get() * self.g_MOON_6405.get())) > 0.1) {
            self.f_shadows_992(&self.f_mix_939(&g3_6927, &Arr::of(vec![44.0, 40.0, 80.0]), 0.45));
        }
        i_3_10162 = 0;;
        'l3: while (i_3_10162 < self.g_MAP_6461.len()) {
            'c3: {
                e_6924 = self.g_MAP_6461.get(i_3_10162);;
                x_3_10165 = self.f_sxOf_988_3(e_6924._0_.get());;
                if (((x_3_10165 < -200.0) || (x_3_10165 > ((128 + 26) as f64))) || ((x_3_10165 < -60.0) && (e_6924._1_.get() != Sym(120)))) {
                    break 'c3;
                }
                'l4: {
                    let t0 = e_6924._1_.get();
                    let t1 = if t0 == Sym(118) { 0 } else if t0 == Sym(106) { 1 } else if t0 == Sym(117) { 2 } else if t0 == Sym(111) { 3 } else if t0 == Sym(122) { 4 } else if t0 == Sym(99) { 5 } else if t0 == Sym(120) { 6 } else if t0 == Sym(110) { 7 } else { 8 };
                    if t1 <= 0 {
                        self.f_tree_974(x_3_10165, e_6924._2_.get(), e_6924._3_.get());
                        break 'l4;
                    }
                    if t1 <= 1 {
                        self.f_house_975(x_3_10165, e_6924._2_.get(), e_6924._3_.get(), &e_6924._4_.get(), &e_6924._5_.get(), e_6924._6_.get());
                        break 'l4;
                    }
                    if t1 <= 2 {
                        self.f_church_978(x_3_10165);
                        break 'l4;
                    }
                    if t1 <= 3 {
                        self.f_mill_980(x_3_10165);
                        break 'l4;
                    }
                    if t1 <= 4 {
                        self.f_windmill_979(x_3_10165);
                        break 'l4;
                    }
                    if t1 <= 5 {
                        self.f_granary_981(x_3_10165);
                        break 'l4;
                    }
                    if t1 <= 6 {
                        self.f_vines_982(x_3_10165, e_6924._2_.get());
                        break 'l4;
                    }
                    if t1 <= 7 {
                        self.f_lamp_983(x_3_10165, 12);
                        break 'l4;
                    }
                }
            }
            i_3_10162 = i_3_10162 + 1;
        }
        self.f_edge_993(&wh_6929);
    }

    fn f_bank_989(&self) {
        let mut g_6920: f64 = f64::NAN;
        let mut E_6921: i64 = 0;
        g_6920 = self.f_sxOf_988_1(1950);
        E_6921 = (42 - i64f(m::round((self.g_fld_6415.get() * 5.0))));
        self.g_EDGE_6411.set((E_6921 as f64));;
        self.g_S_6392.r().d[31].set(g_6920);;
        self.g_S_6392.r().d[32].set(({ let t0 = (g_6920 > 0.0); if t0 { (g_6920 < 128.0) } else { t0 } } as i64 as f64));;
        if !self.g_TREE_6447.get().some() {
            self.g_TREE_6447.set(Arr::<R<S25>>::of(vec![self.f_growWillow_972(33, 25, 3), self.f_growWillow_972(27, 22, 6), self.f_growWillow_972(37, 24, 9), self.f_growTree_973(8, 28, 3, 3), self.f_growTree_973(8, 25, 5, 3), self.f_growTree_973(9, 29, 8, 3), self.f_growTree_973(23, 24, 11, 6), self.f_growTree_973(19, 21, 14, 5), self.f_growTree_973(21, 19, 17, 6), self.f_growTree_973(13, 13, 21, 4), self.f_growTree_973(15, 14, 24, 4)]));;
        }
        if !tr(self.g_S_6392.r().d[32].get()) {
            self.g_OY_6375.set((if (g_6920 <= 0.0) { (-(i64f(m::round(self.g_S_6392.r().d[27].get())))) } else { 0 }));;
            self.f_bankPart_990();
            self.g_OY_6375.set(0);;
            return;
        }
        self.g_clip_6.x1_.set(g_6920);;
        self.g_OY_6375.set((8 - i64f(m::round(self.g_S_6392.r().d[27].get()))));;
        self.f_bankPart_990();
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.x0_.set(g_6920);;
        self.g_OY_6375.set((-(i64f(m::round(self.g_S_6392.r().d[27].get())))));;
        self.f_bankPart_990();
        self.g_clip_6.x0_.set(0.0);;
        self.g_OY_6375.set(0);;
    }

    fn f_spr_950_0(&self, rows_6619: &Arr<Sym>, pal_6620: &R<S32>, x_6621: i64, y_6622: i64, flip_6623: bool) {
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut r_6626: Sym = Sym(0);
        let mut n_6627: i64 = 0;
        let mut q_6628: Arr<f64> = <Arr<f64>>::u();
        j_6625 = 0;;
        'l1: while (j_6625 < rows_6619.len()) {
            r_6626 = rows_6619.get(j_6625);;
            n_6627 = self.st.len(r_6626);;
            i_6624 = 0;;
            'l2: while (i_6624 < n_6627) {
                if ({ let a_ = pal_6620.dg(self.st.char_at(r_6626, ((if flip_6623 { ((n_6627 - 1) - i_6624) } else { i_6624 }) as f64))); q_6628 = a_.clone(); a_ }).some() {
                    self.f_px_942_1((x_6621 + i_6624), (y_6622 + j_6625), &q_6628, f64::NAN);
                }
                i_6624 = i_6624 + 1;
            }
            j_6625 = j_6625 + 1;
        }
    }

    fn f_storks_1033(&self) {
        let mut g_7277: R<S19> = <R<S19>>::u();
        let mut i_7278: i64 = 0;
        let mut q_7279: f64 = f64::NAN;
        let mut f_7280: f64 = f64::NAN;
        let mut p_7281: R<S32> = <R<S32>>::u();
        g_7277 = self.g_S_6392.r().sto_.get();
        if ((g_7277.x_.get() < -30.0) || (g_7277.x_.get() > ((128 + 40) as f64))) {
            return;
        }
        p_7281 = { let t0: Arr<f64> = self.f_mix_939(&self.f_A_954(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7), 0.55); let t1: Arr<f64> = self.f_mix_939(&self.f_A_954(&Arr::of(vec![204.0, 216.0, 236.0])), &self.g_SK_6397.r().get(1), 0.2); let t2: Arr<f64> = self.f_A_954(&Arr::of(vec![60.0, 68.0, 104.0])); let t3: Arr<f64> = self.f_A_954(&Arr::of(vec![248.0, 120.0, 80.0])); R::new(S32 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };;
        i_7278 = 0;;
        'l1: while (i_7278 < 2) {
            q_7279 = (((self.g_t_6393.get() * 0.21) + ((i_7278 as f64) * 0.37)) % 1.0);;
            f_7280 = (if (q_7279 > 0.72) { 1.0 } else { vg(&([0.0, 1.0, 2.0, 1.0]), (i64f(m::floor(((self.g_t_6393.get() * 5.2) + ((i_7278 as f64) * 1.7)))) % 4)) });;
            self.f_spr_950_0(&self.g_STK_6520.at(i_7278).getf(f_7280), &p_7281, i64f(m::round((g_7277.x_.get() + ((i_7278 * 24) as f64)))), i64f(m::round((((if (i_7278 != 0) { 2 } else { 6 }) as f64) + (m::sin(((self.g_t_6393.get() * 0.5) + (i_7278 as f64))) * 1.4)))), false);
            i_7278 = i_7278 + 1;
        }
    }

    fn f_heron_1035(&self) {
        (Arr::<[f64; 2]>::of(vec![[1748.0, 1.0], [842.0, 0.0], [3262.0, 1.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut h_7289: [f64; 2] = b0_;         let mut x_7290: f64 = f64::NAN;
        let mut y_7291: i64 = 0;
        let mut c_7292: Arr<f64> = <Arr<f64>>::u();
        let mut d_7293: Arr<f64> = <Arr<f64>>::u();
        let mut w_7294: Arr<f64> = <Arr<f64>>::u();
        let mut q_7295: i64 = 0;
        x_7290 = self.f_sxOf_988_3(h_7289[0]);
        y_7291 = 42;
        c_7292 = self.f_A_954(&(if tr(h_7289[1]) { Arr::of(vec![164.0, 176.0, 200.0]) } else { Arr::of(vec![180.0, 188.0, 208.0]) }));
        d_7293 = self.f_A_954(&Arr::of(vec![92.0, 100.0, 132.0]));
        w_7294 = self.f_A_954(&Arr::of(vec![240.0, 240.0, 244.0]));
        if ((x_7290 < -8.0) || (x_7290 > ((128 + 8) as f64))) {
            return;
        }
        q_7295 = (if (m::sin(((self.g_t_6393.get() * 0.3) + h_7289[1])) > 0.4) { 1 } else { 0 });;
        self.f_vl_944_0(x_7290, ((y_7291 - 3) as f64), 4, &self.f_A_954(&Arr::of(vec![216.0, 168.0, 128.0])), f64::NAN);
        self.f_vl_944_0((x_7290 + 2.0), ((y_7291 - 3) as f64), 4, &self.f_A_954(&Arr::of(vec![216.0, 168.0, 128.0])), f64::NAN);
        self.f_rect_941((x_7290 - 1.0), ((y_7291 - 7) as f64), 5.0, 4.0, &c_7292, f64::NAN);
        self.f_hl_943_0((x_7290 + 1.0), ((y_7291 - 4) as f64), 4.0, &d_7293, f64::NAN);
        self.f_vl_944_0((x_7290 - 2.0), (((y_7291 - 11) + q_7295) as f64), (5 - q_7295), &w_7294, f64::NAN);
        self.f_hl_943_0((x_7290 - 3.0), (((y_7291 - 12) + q_7295) as f64), 2.0, &w_7294, f64::NAN);
        self.f_px_942_3((x_7290 - 1.0), ((y_7291 - 12) + q_7295), &d_7293, f64::NAN);
        self.f_hl_943_0((x_7290 - 6.0), (((y_7291 - 12) + q_7295) as f64), 3.0, &self.f_A_954(&Arr::of(vec![255.0, 184.0, 80.0])), f64::NAN);
 });
    }

    fn f_clamp_936_3(&self, v_6538: f64, a_6539: i64, b_6540: f64) -> f64 {
        return (if (v_6538 < (a_6539 as f64)) { (a_6539 as f64) } else { (if (v_6538 > b_6540) { b_6540 } else { v_6538 }) });
    }

    fn f_waterRow_996(&self, y_6984: f64, sy_6985: f64, so_6986: i64, am_6987: f64, r_6988: f64, g_6989: f64, b_6990: f64, x0_6991: f64, x1_6992: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut p_6993: f64 = f64::NAN;
        let mut o_6994: f64 = f64::NAN;
        let mut x_6995: f64 = f64::NAN;
        let mut q_6996: f64 = f64::NAN;
        let mut q_2_10198: f64 = f64::NAN;
        p_6993 = (((y_6984 * 128.0) + x0_6991) * 3.0);
        o_6994 = ((sy_6985 * 128.0) * 3.0);
        x_6995 = x0_6991;;
        'l1: while (x_6995 < x1_6992) {
            q_6996 = (x_6995 + (so_6986 as f64));;
            if (q_6996 < 0.0) {
                q_6996 = 0.0;;
            } else {
                if (q_6996 > 127.0) {
                    q_6996 = 127.0;;
                }
            }
            q_2_10198 = (o_6994 + (q_6996 * 3.0));;
            l_g_fb_5.setf(p_6993, (r_6988 + (((l_g_fb_5.getif(q_2_10198) as f64) - r_6988) * am_6987)));;
            l_g_fb_5.setf((p_6993 + 1.0), (g_6989 + (((l_g_fb_5.getif((q_2_10198 + 1.0)) as f64) - g_6989) * am_6987)));;
            l_g_fb_5.setf((p_6993 + 2.0), (b_6990 + (((l_g_fb_5.getif((q_2_10198 + 2.0)) as f64) - b_6990) * am_6987)));;
            x_6995 = x_6995 + 1.0; p_6993 = (p_6993 + 3.0);;
        }
    }

    fn f_level_995_0(&self, y_6975: f64, E_6976: f64, x0_6977: f64, x1_6978: f64, rough_6979: f64, str_6980: f64, w0_6981: &Arr<f64>) {
        let mut q_6982: f64 = f64::NAN;
        let mut s_6983: f64 = f64::NAN;
        q_6982 = ((y_6975 - E_6976) / (64.0 - E_6976));
        s_6983 = self.f_sm_948((q_6982 * 1.5));
        self.f_waterRow_996(y_6975, self.f_clamp_936_3((((2.0 * E_6976) - 1.0) - y_6975), 0, (E_6976 - 1.0)), i64f(m::round(((m::sin(((y_6975 * 1.1) + (self.g_t_6393.get() * 1.5))) * (0.35 + (rough_6979 * 1.8))) * (0.3 + (q_6982 * 1.5))))), self.f_clamp_936_1((self.f_lerp_937_0(0.8, 0.45, q_6982) * str_6980), 0.06, 0.9), self.f_lerp_937_0(w0_6981.get(0), self.g_WQ_6400.r().get(0), s_6983), self.f_lerp_937_0(w0_6981.get(1), self.g_WQ_6400.r().get(1), s_6983), self.f_lerp_937_0(w0_6981.get(2), self.g_WQ_6400.r().get(2), s_6983), x0_6977, x1_6978);
    }

    fn f_path_997_0(&self, x0_6997: f64, a_6998: f64, col_6999: &Arr<f64>, E_7000: f64) {
        let mut y_7001: f64 = f64::NAN;
        let mut q_7002: f64 = f64::NAN;
        let mut n_7003: f64 = f64::NAN;
        let mut m_7004: f64 = f64::NAN;
        let mut f_7005: f64 = f64::NAN;
        let mut w_7006: i64 = 0;
        let mut s_7007: f64 = f64::NAN;
        y_7001 = E_7000;
        'l1: while (y_7001 < 64.0) {
            q_7002 = (y_7001 - E_7000);
            n_7003 = m::sin(((self.g_t_6393.get() * 1.2) + (y_7001 * 1.7)));
            m_7004 = m::sin((((self.g_t_6393.get() * 0.9) + (y_7001 * 2.9)) + 1.0));
            f_7005 = (if (y_7001 > 53.0) { 0.6 } else { 0.85 });
            w_7006 = (7 + i64f(m::round(((q_7002 * 0.22) + (2.4 * n_7003)))));
            s_7007 = (1.0 - (self.g_chop_6416.get() * 0.35));
            self.f_hl_943_0((i64f(m::round(((x0_6997 - ((w_7006 as f64) / 2.0)) + (m_7004 * (0.4 + (q_7002 * 0.09)))))) as f64), y_7001, (w_7006 as f64), &col_6999, ((a_6998 * f_7005) * s_7007));
            if (((i32f(y_7001) & i32i(1)) != 0) && (m_7004 > 0.0)) {
                self.f_hl_943_0((i64f(m::round(((x0_6997 + ((if (n_7003 > 0.0) { 6 } else { (-10) }) as f64)) + (q_7002 * 0.1)))) as f64), y_7001, 4.0, &col_6999, (((a_6998 * f_7005) * s_7007) * 0.6));
            }
            y_7001 = y_7001 + 1.0;
        }
    }

    fn f_wave_998(&self, i_7008: i64, E_7009: f64) {
        let mut q_7010: f64 = f64::NAN;
        let mut y_7011: i64 = 0;
        let mut z_7012: f64 = f64::NAN;
        let mut n_7013: i64 = 0;
        let mut x_7014: i64 = 0;
        let mut u_7015: f64 = f64::NAN;
        let mut w_7016: i64 = 0;
        let mut h_7017: f64 = f64::NAN;
        let mut bd_7018: Arr<f64> = <Arr<f64>>::u();
        let mut cr_7019: Arr<f64> = <Arr<f64>>::u();
        q_7010 = (((i_7008 as f64) + self.f_hsh_938_1(((i_7008 as f64) * 3.7))) / 40.0);
        y_7011 = i64f(m::round(((E_7009 + 2.0) + ((q_7010 * q_7010) * 19.0))));
        z_7012 = (0.5 + (q_7010 * 1.1));
        n_7013 = 176;
        x_7014 = i64f(m::round((((((((self.f_hsh_938_1(((i_7008 as f64) * 5.1)) * (n_7013 as f64)) + ((self.g_S_6392.r().d[4].get() * ((y_7011 - 28) as f64)) / 14.0)) + (self.g_t_6393.get() * (3.0 + (3.0 * z_7012)))) % (n_7013 as f64)) + (n_7013 as f64)) % (n_7013 as f64)) - 24.0)));
        u_7015 = (0.5 + (0.5 * m::sin(((self.g_t_6393.get() * 1.5) + ((i_7008 as f64) * 2.1)))));
        w_7016 = i64f(m::round(((6.0 + (10.0 * z_7012)) * (0.5 + (0.5 * u_7015)))));
        h_7017 = ((self.g_chop_6416.get() * (0.4 + (0.6 * u_7015))) * z_7012);
        if (self.f_hsh_938_1(((i_7008 as f64) * 9.1)) > self.g_chop_6416.get()) {
            return;
        }
        bd_7018 = self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![24.0, 48.0, 88.0]), 0.2);;
        cr_7019 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);;
        self.f_hl_943_0(((x_7014 + 1) as f64), ((y_7011 + 1) as f64), (w_7016 as f64), &bd_7018, 0.55);
        self.f_hl_943_0((x_7014 as f64), (y_7011 as f64), (w_7016 as f64), &self.f_mix_939(&self.g_WQ_6400.get(), &cr_7019, 0.45), 0.9);
        if (h_7017 > 0.35) {
            self.f_hl_943_0(((x_7014 + 1) as f64), ((y_7011 - 1) as f64), (i64f(m::round(((w_7016 as f64) * 0.6))) as f64), &cr_7019, f64::NAN);
        }
        if (h_7017 > 0.8) {
            self.f_hl_943_0(((x_7014 + 3) as f64), ((y_7011 - 2) as f64), (i64f(m::round(((w_7016 as f64) * 0.28))) as f64), &cr_7019, f64::NAN);
            self.f_hl_943_0(((x_7014 + i64f(m::round(((w_7016 as f64) * 0.7)))) as f64), ((y_7011 + 2) as f64), (i64f(m::round(((w_7016 as f64) * 0.4))) as f64), &cr_7019, 0.5);
        }
    }

    fn f_water_994(&self) {
        let mut E_6962: f64 = f64::NAN;
        let mut y_6963: f64 = f64::NAN;
        let mut q_6964: f64 = f64::NAN;
        let mut lt_6965: Arr<f64> = <Arr<f64>>::u();
        let mut i_6966: Arr<f64> = <Arr<f64>>::u();
        let mut k_6967: f64 = f64::NAN;
        let mut n_6968: i64 = 0;
        let mut x_6969: i64 = 0;
        let mut w0_6970: Arr<f64> = <Arr<f64>>::u();
        let mut rough_6971: f64 = f64::NAN;
        let mut str_6972: f64 = f64::NAN;
        let mut E2_6973: f64 = f64::NAN;
        let mut dx_6974: f64 = f64::NAN;
        let mut y_2_10185: f64 = f64::NAN;
        let mut y_3_10186: f64 = f64::NAN;
        let mut q_3_10188: f64 = f64::NAN;
        let mut q_4_10189: f64 = f64::NAN;
        let mut i_2_10190: i64 = 0;
        let mut i_3_10191: i64 = 0;
        let mut i_4_10192: i64 = 0;
        let mut x_3_10194: f64 = f64::NAN;
        let mut x_4_10195: f64 = f64::NAN;
        E_6962 = self.g_EDGE_6411.get();
        lt_6965 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        w0_6970 = self.f_mix_939(&self.g_SK_6397.r().get(2), &self.g_WQ_6400.get(), 0.4);
        rough_6971 = self.f_clamp_936_3((((self.g_chop_6416.get() + (self.g_pr_6396.r().d[0].get() * 0.25)) + (self.g_pr_6396.r().d[1].get() * 0.45)) + (self.g_pr_6396.r().d[2].get() * 0.2)), 0, 1.2);
        str_6972 = ((((1.0 - (0.5 * m::min(1.0, rough_6971))) - (0.45 * self.g_fld_6415.get())) - (0.35 * self.g_slu_6414.get())) - (0.2 * self.g_cv_6413.get()));
        E2_6973 = ((E_6962 + 8.0) - (i64f(m::round(self.g_S_6392.r().d[27].get())) as f64));
        dx_6974 = (self.g_S_6392.r().d[31].get() - 64.0);
        y_6963 = E_6962;;
        'l1: while (y_6963 < 64.0) {
            q_6964 = (if tr(self.g_S_6392.r().d[32].get()) { self.f_clamp_936_1((i64f(m::round((64.0 + ((dx_6974 * (y_6963 - 28.0)) / 14.0)))) as f64), 0.0, 128.0) } else { 0.0 });;
            if (q_6964 < 128.0) {
                self.f_level_995_0(y_6963, E_6962, q_6964, 128.0, rough_6971, str_6972, &w0_6970);
            }
            if ((q_6964 > 0.0) && (y_6963 >= E2_6973)) {
                self.f_level_995_0(y_6963, E2_6973, 0.0, q_6964, rough_6971, str_6972, &w0_6970);
            }
            y_6963 = y_6963 + 1.0;
        }
        i_6966 = self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![28.0, 44.0, 88.0]), 0.3);;
        self.f_hl_943_0((if tr(self.g_S_6392.r().d[32].get()) { self.g_S_6392.r().d[31].get() } else { 0.0 }), E_6962, 128.0, &i_6966, 0.5);
        if tr(self.g_S_6392.r().d[32].get()) {
            x_6969 = 0;;
            'l2: while ((x_6969 as f64) < self.g_S_6392.r().d[31].get()) {
                if ((x_6969 as f64) < (64.0 + ((dx_6974 * (E2_6973 - 28.0)) / 14.0))) {
                    self.f_px_942_2(x_6969, E2_6973, &i_6966, 0.5);
                }
                x_6969 = x_6969 + 1;
            }
        }
        if ((self.g_U_6390.get() * self.g_SUN_6404.get()) > 0.05) {
            self.f_path_997_0(13.0, (self.g_U_6390.get() * self.g_SUN_6404.get()), &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 240.0, 168.0]), 0.55), E_6962);
        }
        if ((self.g_N_6391.get() * self.g_MOON_6405.get()) > 0.05) {
            self.f_path_997_0(17.0, ((self.g_N_6391.get() * self.g_MOON_6405.get()) * 0.9), &self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])), E_6962);
        }
        i_2_10190 = 0;;
        'l3: while (i_2_10190 < 18) {
            q_3_10188 = self.f_hsh_938_1(((i_2_10190 as f64) * 7.7));;
            y_2_10185 = ((E_6962 + 2.0) + (i64f(m::floor((q_3_10188 * ((64.0 - E_6962) - 3.0)))) as f64));;
            k_6967 = ((y_2_10185 - 28.0) / 14.0);;
            n_6968 = 170;;
            x_3_10194 = (((((((self.f_hsh_938_1(((i_2_10190 as f64) * 3.3)) * (n_6968 as f64)) + (self.g_S_6392.r().d[4].get() * k_6967)) - ((self.g_t_6393.get() * self.g_WD_6406.get()) * 5.0)) % (n_6968 as f64)) + (n_6968 as f64)) % (n_6968 as f64)) - 26.0);;
            self.f_hl_943_0((i64f(m::round(x_3_10194)) as f64), y_2_10185, ((5 + i64f(m::round((q_3_10188 * 12.0)))) as f64), &lt_6965, (0.28 * (1.0 - (self.g_chop_6416.get() * 0.6))));
            i_2_10190 = i_2_10190 + 1;
        }
        if (self.g_fld_6415.get() > 0.05) {
            i_3_10191 = 0;;
            'l4: while (i_3_10191 < 18) {
                q_4_10189 = self.f_hsh_938_1(((i_3_10191 as f64) * 4.7));;
                y_3_10186 = ((E_6962 + 2.0) + (i64f(m::floor((q_4_10189 * ((64.0 - E_6962) - 3.0)))) as f64));;
                x_4_10195 = ((((((self.f_hsh_938_1(((i_3_10191 as f64) * 2.3)) * 180.0) + (self.g_t_6393.get() * (22.0 + (18.0 * q_4_10189)))) % 180.0) + 180.0) % 180.0) - 30.0);;
                self.f_hl_943_0((i64f(m::round(x_4_10195)) as f64), y_3_10186, ((9 + i64f(m::round((q_4_10189 * 14.0)))) as f64), &(if ((i32i(i_3_10191) & i32i(1)) != 0) { self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3) } else { self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![96.0, 72.0, 96.0]), 0.3) }), (0.6 * self.g_fld_6415.get()));
                i_3_10191 = i_3_10191 + 1;
            }
        }
        if (self.g_chop_6416.get() > 0.05) {
            i_4_10192 = 0;;
            'l5: while (i_4_10192 < 40) {
                self.f_wave_998(i_4_10192, E_6962);
                i_4_10192 = i_4_10192 + 1;
            }
        }
    }

    fn f_lane_1000(&self, i_7035: i64, m_7036: i64, y_7023: &Cell<f64>, front_7020: bool, z_7032: &Cell<f64>, x_7024: &Cell<i64>) {
        let mut q_7521: f64 = f64::NAN;
        let mut k_7522: f64 = f64::NAN;
        let mut n_7523: i64 = 0;
        q_7521 = self.f_hsh_938_1(((i_7035 as f64) * 3.9));;
        y_7023.set(((if front_7020 { (58 + i64f(m::floor((q_7521 * 6.0)))) } else { (44 + i64f(m::floor((q_7521 * 9.0)))) }) as f64));;
        k_7522 = ((y_7023.get() - 28.0) / 14.0);;
        n_7523 = 196;;
        z_7032.set(((y_7023.get() - 38.0) / 24.0));;
        x_7024.set(i64f(m::round(((((((self.f_hsh_938_1((((i_7035 as f64) * 6.3) + (m_7036 as f64))) * (n_7523 as f64)) + (self.g_S_6392.r().d[4].get() * k_7522)) % (n_7523 as f64)) + (n_7523 as f64)) % (n_7523 as f64)) - 40.0))));;
    }

    fn f_px_942_6(&self, x_6566: i64, y_6567: f64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = x_6566;;
        y_2_10029 = (i64f(m::floor(y_6567)) + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_px_942_7(&self, x_6566: f64, y_6567: f64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6568 = c_6568;
        let mut p_6570: i64 = 0;
        let mut x_2_10028: i64 = 0;
        let mut y_2_10029: i64 = 0;
        x_2_10028 = i64f(m::floor(x_6566));;
        y_2_10029 = (i64f(m::floor(y_6567)) + self.g_OY_6375.get());;
        if (((((x_2_10028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6570 = (((y_2_10029 * 128) + x_2_10028) * 3);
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

    fn f_onWater_999(&self, front_7020: bool) {
        let mut i_7021: i64 = 0;
        let mut q_7022: f64 = f64::NAN;
        let y_7023 = Cell::new(f64::NAN);
        let x_7024 = Cell::new(0);
        let mut w_7025: i64 = 0;
        let mut n_7027: i64 = 0;
        let mut c_7028: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7029: Arr<f64> = <Arr<f64>>::u();
        let mut a_7030: f64 = f64::NAN;
        let mut E_7031: f64 = f64::NAN;
        let z_7032 = Cell::new(f64::NAN);
        let mut j_7033: i64 = 0;
        let mut i_3_10207: i64 = 0;
        let mut i_4_10208: i64 = 0;
        let mut i_5_10209: i64 = 0;
        let mut w_3_10211: i64 = 0;
        let mut w_4_10212: i64 = 0;
        let mut w_5_10213: i64 = 0;
        let mut w_6_10214: i64 = 0;
        let mut c_3_10216: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_10217: Arr<f64> = <Arr<f64>>::u();
        let mut c2_3_10219: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_10221: f64 = f64::NAN;
        let mut q_3_10223: f64 = f64::NAN;
        let mut n_3_10225: i64 = 0;
        E_7031 = self.g_EDGE_6411.get();
        if (self.g_cv_6413.get() > 0.04) {
            i_7021 = (if front_7020 { 1 } else { 0 });;
            'l1: while (i_7021 < 22) {
                'c1: {
                    self.f_lane_1000(i_7021, 1, &y_7023, front_7020, &z_7032, &x_7024);
                    w_7025 = i64f(m::round((((10.0 + (14.0 * self.f_hsh_938_1(((i_7021 as f64) * 2.1)))) * z_7032.get()) * self.f_sm_948(((self.g_cv_6413.get() * 1.5) - (0.5 * self.f_hsh_938_0(i_7021)))))));;
                    if (w_7025 < 2) {
                        break 'c1;
                    }
                    c_7028 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);;
                    c2_7029 = self.f_mix_939(&self.g_WQ_6400.get(), &self.g_SK_6397.r().get(1), 0.55);;
                    self.f_hl_943_0(((x_7024.get() + 1) as f64), (y_7023.get() - 1.0), ((w_7025 - 2) as f64), &c_7028, f64::NAN);
                    self.f_hl_943_0((x_7024.get() as f64), y_7023.get(), (w_7025 as f64), &c_7028, f64::NAN);
                    if (z_7032.get() > 0.6) {
                        self.f_hl_943_0(((x_7024.get() + 2) as f64), (y_7023.get() + 1.0), ((w_7025 - 3) as f64), &c_7028, f64::NAN);
                    }
                    self.f_hl_943_0(((x_7024.get() + 1) as f64), (y_7023.get() + ((if (z_7032.get() > 0.6) { 2 } else { 1 }) as f64)), ((w_7025 - 2) as f64), &c2_7029, f64::NAN);
                    self.f_px_942_2((x_7024.get() + (i32i(w_7025) >> (1 & 31))), y_7023.get(), &c2_7029, f64::NAN);
                }
                i_7021 = (i_7021 + 2);;
            }
        }
        if (self.g_slu_6414.get() > 0.04) {
            i_3_10207 = (if front_7020 { 1 } else { 0 });;
            'l2: while (i_3_10207 < 30) {
                'c2: {
                    self.f_lane_1000(i_3_10207, 2, &y_7023, front_7020, &z_7032, &x_7024);
                    w_3_10211 = i64f(m::round((((9.0 + (15.0 * self.f_hsh_938_1(((i_3_10207 as f64) * 2.7)))) * z_7032.get()) * self.f_sm_948(((self.g_slu_6414.get() * 1.5) - (0.5 * self.f_hsh_938_0(i_3_10207)))))));;
                    if (w_3_10211 < 2) {
                        break 'c2;
                    }
                    c_3_10216 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6397.r().get(1), &self.g_SK_6397.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);;
                    c2_3_10219 = self.f_mix_939(&self.g_WQ_6400.get(), &self.g_SK_6397.r().get(1), 0.5);;
                    j_7033 = 0;;
                    'l3: while (j_7033 < 3) {
                        self.f_hl_943_0(((x_7024.get() + i64f(m::round((3.0 * self.f_hsh_938_0(((i_3_10207 * 5) + j_7033)))))) as f64), ((y_7023.get() - 1.0) + (j_7033 as f64)), ((w_3_10211 - i64f(m::round((5.0 * self.f_hsh_938_0((i_3_10207 + (j_7033 * 3))))))) as f64), &(if (j_7033 == 2) { c2_3_10219.clone() } else { c_3_10216.clone() }), 0.92);
                        j_7033 = j_7033 + 1;
                    }
                }
                i_3_10207 = (i_3_10207 + 2);;
            }
        }
        a_7030 = m::max(m::max(m::max(self.g_pr_6396.r().d[0].get(), self.g_pr_6396.r().d[1].get()), (self.g_pr_6396.r().d[3].get() * 0.6)), (self.g_pr_6396.r().d[4].get() * 0.4));;
        c_4_10217 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);;
        if (a_7030 > 0.03) {
            i_4_10208 = (if front_7020 { 1 } else { 0 });;
            'l4: while ((i_4_10208 as f64) < (44.0 * a_7030)) {
                q_7022 = ((self.g_t_6393.get() * (if (self.g_pr_6396.r().d[1].get() > 0.5) { 1.5 } else { 0.95 })) + self.f_hsh_938_1(((i_4_10208 as f64) * 4.3)));;
                n_7027 = i64f(m::floor(q_7022));;
                q_7022 = (q_7022 - (n_7027 as f64));;
                z_7032.set(self.f_hsh_938_1((((i_4_10208 as f64) * 7.1) + ((n_7027 as f64) * 1.7))));;
                y_7023.set((if front_7020 { ((57 + i64f(m::floor((z_7032.get() * 7.0)))) as f64) } else { ((E_7031 + 2.0) + (i64f(m::floor((z_7032.get() * (55.0 - E_7031)))) as f64)) }));;
                x_7024.set(i64f(m::floor((self.f_hsh_938_1((((i_4_10208 as f64) * 3.3) + ((n_7027 as f64) * 2.3))) * 128.0))));;
                w_4_10212 = (1 + i64f(m::round((q_7022 * (1.0 + ((y_7023.get() - 40.0) * 0.12))))));;
                if (q_7022 < 0.25) {
                    self.f_px_942_5((x_7024.get() as f64), (y_7023.get() - 1.0), &c_4_10217, 0.8);
                    self.f_px_942_5((x_7024.get() as f64), y_7023.get(), &c_4_10217, 0.6);
                } else {
                    self.f_hl_943_0((((x_7024.get() - w_4_10212) + 1) as f64), (y_7023.get() - 1.0), (((w_4_10212 * 2) - 1) as f64), &c_4_10217, (0.6 * (1.0 - q_7022)));
                    self.f_px_942_2((x_7024.get() - w_4_10212), y_7023.get(), &c_4_10217, (0.7 * (1.0 - q_7022)));
                    self.f_px_942_2((x_7024.get() + w_4_10212), y_7023.get(), &c_4_10217, (0.7 * (1.0 - q_7022)));
                    self.f_hl_943_0((((x_7024.get() - w_4_10212) + 1) as f64), (y_7023.get() + 1.0), (((w_4_10212 * 2) - 1) as f64), &c_4_10217, (0.6 * (1.0 - q_7022)));
                }
                i_4_10208 = (i_4_10208 + 2);;
            }
        }
        a_2_10221 = self.g_pr_6396.r().d[2].get();;
        if (a_2_10221 > 0.03) {
            i_5_10209 = (if front_7020 { 1 } else { 0 });;
            'l5: while ((i_5_10209 as f64) < (26.0 * a_2_10221)) {
                q_3_10223 = ((self.g_t_6393.get() * 1.2) + self.f_hsh_938_1(((i_5_10209 as f64) * 4.1)));;
                n_3_10225 = i64f(m::floor(q_3_10223));;
                q_3_10223 = (q_3_10223 - (n_3_10225 as f64));;
                z_7032.set(self.f_hsh_938_1((((i_5_10209 as f64) * 7.9) + ((n_3_10225 as f64) * 1.3))));;
                y_7023.set((if front_7020 { ((58 + i64f(m::floor((z_7032.get() * 6.0)))) as f64) } else { ((E_7031 + 3.0) + (i64f(m::floor((z_7032.get() * 9.0))) as f64)) }));;
                x_7024.set(i64f(m::floor((self.f_hsh_938_1((((i_5_10209 as f64) * 2.9) + ((n_3_10225 as f64) * 2.7))) * 128.0))));;
                if (q_3_10223 < 0.4) {
                    w_5_10213 = i64f(m::round((m::sin(((q_3_10223 / 0.4) * 3.141592653589793)) * 3.0)));;
                    self.f_hl_943_0(((x_7024.get() - 1) as f64), y_7023.get(), 3.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    if (w_5_10213 > 0) {
                        self.f_px_942_6(((x_7024.get() - 1) - (if (w_5_10213 > 1) { 1 } else { 0 })), (y_7023.get() - (w_5_10213 as f64)), [255.0, 255.0, 255.0], f64::NAN);
                        self.f_px_942_6(((x_7024.get() + 1) + (if (w_5_10213 > 1) { 1 } else { 0 })), (y_7023.get() - (w_5_10213 as f64)), [255.0, 255.0, 255.0], f64::NAN);
                        self.f_px_942_7((x_7024.get() as f64), (y_7023.get() - 1.0), [255.0, 255.0, 255.0], f64::NAN);
                    }
                } else {
                    w_6_10214 = (1 + i64f(m::round((q_3_10223 * 3.0))));;
                    self.f_px_942_2((x_7024.get() - w_6_10214), y_7023.get(), &c_4_10217, (1.0 - q_3_10223));
                    self.f_px_942_2((x_7024.get() + w_6_10214), y_7023.get(), &c_4_10217, (1.0 - q_3_10223));
                    self.f_hl_943_0((((x_7024.get() - w_6_10214) + 1) as f64), (y_7023.get() + 1.0), (((w_6_10214 * 2) - 1) as f64), &c_4_10217, (0.7 * (1.0 - q_3_10223)));
                }
                i_5_10209 = (i_5_10209 + 2);;
            }
        }
    }

    fn f_swans_1034(&self) {
        let mut i_7282: i64 = 0;
        let mut x_7283: i64 = 0;
        let mut y_7284: i64 = 0;
        let mut w_7285: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7286: Arr<f64> = <Arr<f64>>::u();
        let mut r_7287: [f64; 5] = <[f64; 5]>::u();
        let mut gx_7288: f64 = f64::NAN;
        w_7285 = self.f_A_954(&Arr::of(vec![255.0, 255.0, 255.0]));
        w2_7286 = self.f_A_954(&Arr::of(vec![216.0, 224.0, 240.0]));
        r_7287 = [0.0, 15.0, 27.0, 33.0, 39.0];
        gx_7288 = ((self.f_sxOf_988_0(690) as f64) + (m::sin((self.g_t_6393.get() * 0.13)) * 5.0));
        if (((gx_7288 < -50.0) || (gx_7288 > ((128 + 10) as f64))) || !tr(self.g_S_6392.r().d[26].get())) {
            return;
        }
        i_7282 = 4;;
        'l1: while (i_7282 >= 0) {
            'c1: {
                x_7283 = i64f(m::round(((gx_7288 + vg(&r_7287, i_7282)) + (m::sin(((self.g_t_6393.get() * 0.4) + ((i_7282 as f64) * 1.7))) * 1.4))));;
                y_7284 = (48 + (if (i_7282 == 1) { (-2) } else { (if (i_7282 > 1) { (i32i(i_7282) & i32i(1)) } else { 0 }) }));;
                if (i_7282 > 1) {
                    self.f_rect_941((x_7283 as f64), ((y_7284 - 1) as f64), 3.0, 2.0, &self.f_A_954(&Arr::of(vec![212.0, 204.0, 216.0])), f64::NAN);
                    self.f_rect_941(((x_7283 - 1) as f64), ((y_7284 - 2) as f64), 2.0, 2.0, &self.f_A_954(&Arr::of(vec![196.0, 188.0, 204.0])), f64::NAN);
                    self.f_px_942_1((x_7283 - 2), (y_7284 - 1), &self.f_A_954(&Arr::of(vec![112.0, 96.0, 128.0])), f64::NAN);
                    self.f_hl_943_0(((x_7283 - 1) as f64), ((y_7284 + 1) as f64), 5.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
                    break 'c1;
                }
                self.f_hl_943_0(((x_7283 - 3) as f64), ((y_7284 - 1) as f64), 9.0, &w_7285, f64::NAN);
                self.f_hl_943_0(((x_7283 - 2) as f64), ((y_7284 - 2) as f64), 9.0, &w_7285, f64::NAN);
                self.f_hl_943_0((x_7283 as f64), ((y_7284 - 3) as f64), ((if (i_7282 != 0) { 6 } else { 8 }) as f64), &w_7285, f64::NAN);
                self.f_hl_943_0(((x_7283 - 2) as f64), (y_7284 as f64), 7.0, &w2_7286, f64::NAN);
                self.f_px_942_1((x_7283 + 6), (y_7284 - 3), &w_7285, f64::NAN);
                self.f_vl_944_0(((x_7283 - 3) as f64), (((y_7284 - 6) + i_7282) as f64), (5 - i_7282), &w_7285, f64::NAN);
                self.f_vl_944_0(((x_7283 - 2) as f64), ((y_7284 - 3) as f64), 2, &w_7285, f64::NAN);
                self.f_rect_941(((x_7283 - 5) as f64), (((y_7284 - 7) + i_7282) as f64), 3.0, 2.0, &w_7285, f64::NAN);
                self.f_px_942_1((x_7283 - 6), ((y_7284 - 6) + i_7282), &self.f_A_954(&Arr::of(vec![255.0, 144.0, 64.0])), f64::NAN);
                self.f_px_942_1((x_7283 - 5), ((y_7284 - 6) + i_7282), &self.f_A_954(&Arr::of(vec![80.0, 64.0, 108.0])), f64::NAN);
                self.f_hl_943_0(((x_7283 - 4) as f64), ((y_7284 + 1) as f64), 11.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
                self.f_vl_944_0(((x_7283 - 3) as f64), ((y_7284 + 2) as f64), 3, &w_7285, 0.35);
            }
            i_7282 = i_7282 - 1;
        }
    }

    fn f_line_946_1(&self, x0_6589: i64, y0_6590: f64, x1_6591: i64, y1_6592: f64, c_6593: &Arr<f64>, a_6594: f64) {
        let mut dx_6595: i64 = 0;
        let mut dy_6596: i64 = 0;
        let mut sx_6597: i64 = 0;
        let mut sy_6598: i64 = 0;
        let mut e_6599: i64 = 0;
        let mut n_6600: i64 = 0;
        let mut q_6601: i64 = 0;
        let mut x0_2_10031: i64 = 0;
        let mut y0_2_10032: i64 = 0;
        let mut x1_2_10033: i64 = 0;
        let mut y1_2_10034: i64 = 0;
        x0_2_10031 = x0_6589;;
        y0_2_10032 = i64f(m::round(y0_6590));;
        x1_2_10033 = x1_6591;;
        y1_2_10034 = i64f(m::round(y1_6592));;
        dx_6595 = (x1_2_10033 - x0_2_10031).abs();
        dy_6596 = (-((y1_2_10034 - y0_2_10032).abs()));
        sx_6597 = (if (x0_2_10031 < x1_2_10033) { 1 } else { (-1) });
        sy_6598 = (if (y0_2_10032 < y1_2_10034) { 1 } else { (-1) });
        e_6599 = (dx_6595 + dy_6596);
        n_6600 = 0;
        'l1: loop {
            self.f_px_942_1(x0_2_10031, y0_2_10032, &c_6593, a_6594);
            if (((x0_2_10031 == x1_2_10033) && (y0_2_10032 == y1_2_10034)) || ({ let o_ = n_6600; n_6600 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6601 = (2 * e_6599);;
            if (q_6601 >= dy_6596) {
                e_6599 = (e_6599 + dy_6596);;
                x0_2_10031 = (x0_2_10031 + sx_6597);;
            }
            if (q_6601 <= dx_6595) {
                e_6599 = (e_6599 + dx_6595);;
                y0_2_10032 = (y0_2_10032 + sy_6598);;
            }
        }
    }

    fn f_skiff_984(&self, x_6905: i64, y_6906: f64, c1_6907: &Arr<f64>, c2_6908: &Arr<f64>, sd_6909: f64) {
        let mut x_6905 = x_6905;
        let mut y_6906 = y_6906;
        let mut b_6910: i64 = 0;
        let mut dx_6912: i64 = 0;
        let mut c_6913: Arr<f64> = <Arr<f64>>::u();
        let mut d_6914: Arr<f64> = <Arr<f64>>::u();
        let mut l_6915: Arr<f64> = <Arr<f64>>::u();
        b_6910 = i64f(m::round((m::sin(((self.g_t_6393.get() * 1.1) + sd_6909)) * (0.6 + self.g_chop_6416.get()))));
        dx_6912 = i64f(m::round((m::sin(((self.g_t_6393.get() * 0.5) + sd_6909)) * 2.5)));
        c_6913 = self.f_A_954(&c1_6907);
        d_6914 = self.f_A_954(&c2_6908);
        l_6915 = self.f_A_954(&Arr::of(vec![255.0, 244.0, 228.0]));
        x_6905 = (x_6905 + dx_6912);;
        y_6906 = (y_6906 + (b_6910 as f64));;
        self.f_hl_943_0(((x_6905 - 7) as f64), (y_6906 - 3.0), 15.0, &l_6915, f64::NAN);
        self.f_hl_943_0(((x_6905 - 6) as f64), (y_6906 - 2.0), 13.0, &c_6913, f64::NAN);
        self.f_hl_943_0(((x_6905 - 5) as f64), (y_6906 - 1.0), 11.0, &d_6914, f64::NAN);
        self.f_px_942_2((x_6905 - 8), (y_6906 - 4.0), &l_6915, f64::NAN);
        self.f_px_942_2((x_6905 + 7), (y_6906 - 4.0), &l_6915, f64::NAN);
        self.f_hl_943_0(((x_6905 - 3) as f64), (y_6906 - 3.0), 3.0, &d_6914, f64::NAN);
        self.f_hl_943_0(((x_6905 + 2) as f64), (y_6906 - 3.0), 3.0, &d_6914, f64::NAN);
        self.f_hl_943_0(((x_6905 - 6) as f64), y_6906, 13.0, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), 0.45);
        if (self.g_cv_6413.get() > 0.4) {
            self.f_hl_943_0(((x_6905 - 5) as f64), (y_6906 - 4.0), 11.0, &self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0])), f64::NAN);
        }
        self.f_vl_944_0((((x_6905 - 14) - dx_6912) as f64), ((y_6906 - 7.0) - (b_6910 as f64)), 7, &self.f_A_954(&Arr::of(vec![255.0, 250.0, 240.0])), f64::NAN);
        self.f_line_946_1(((x_6905 - 14) - dx_6912), ((y_6906 - 6.0) - (b_6910 as f64)), (x_6905 - 8), (y_6906 - 3.0), &self.f_A_954(&Arr::of(vec![232.0, 216.0, 192.0])), f64::NAN);
    }

    fn f_stranger_1037(&self) {
        let mut x_7296: i64 = 0;
        let mut y_7297: i64 = 0;
        let mut c_7298: Arr<f64> = <Arr<f64>>::u();
        let mut z_7299: f64 = f64::NAN;
        let mut c_2_10360: i64 = 0;
        x_7296 = i64f(m::round(self.g_S_6392.r().d[24].get()));
        y_7297 = 46;
        z_7299 = (0.3 + (0.2 * self.f_sm_948((1.0 - (((x_7296 - 40).abs() as f64) / 70.0)))));
        if ((x_7296 < (-34)) || (x_7296 > (128 + 34))) {
            return;
        }
        c_7298 = self.f_mix_939(&self.g_HZC_6403.get(), &self.f_mix_939(&self.g_SK_6397.r().get(0), &Arr::of(vec![48.0, 64.0, 96.0]), 0.7), z_7299);;
        self.f_hl_943_0(((x_7296 - 20) as f64), ((y_7297 - 3) as f64), 41.0, &c_7298, f64::NAN);
        self.f_hl_943_0(((x_7296 - 19) as f64), ((y_7297 - 2) as f64), 39.0, &c_7298, f64::NAN);
        self.f_hl_943_0(((x_7296 - 18) as f64), ((y_7297 - 1) as f64), 36.0, &c_7298, f64::NAN);
        self.f_rect_941(((x_7296 - 14) as f64), ((y_7297 - 7) as f64), 22.0, 4.0, &c_7298, f64::NAN);
        self.f_rect_941(((x_7296 + 9) as f64), ((y_7297 - 13) as f64), 8.0, 10.0, &c_7298, f64::NAN);
        self.f_hl_943_0(((x_7296 + 8) as f64), ((y_7297 - 14) as f64), 10.0, &c_7298, f64::NAN);
        self.f_vl_944_0(((x_7296 - 18) as f64), ((y_7297 - 11) as f64), 8, &c_7298, f64::NAN);
        self.f_rect_941(((x_7296 - 19) as f64), ((y_7297 - 12) as f64), 3.0, 3.0, &Arr::of(vec![255.0, 232.0, 168.0]), f64::NAN);
        self.f_glow_947_0(((x_7296 - 18) as f64), (y_7297 - 11), 10, &Arr::of(vec![255.0, 168.0, 72.0]), 0.5);
        self.f_rect_941(((x_7296 + 11) as f64), ((y_7297 - 11) as f64), 4.0, 3.0, &Arr::of(vec![255.0, 216.0, 144.0]), 0.7);
        c_2_10360 = 0;;
        'l1: while (c_2_10360 < 6) {
            self.f_hl_943_0((((x_7296 - 19) + i64f(m::round(m::sin((((c_2_10360 * 2) as f64) + (self.g_t_6393.get() * 2.0)))))) as f64), (((y_7297 + 1) + c_2_10360) as f64), 3.0, &Arr::of(vec![255.0, 216.0, 144.0]), (0.4 - ((c_2_10360 as f64) * 0.05)));
            c_2_10360 = c_2_10360 + 1;
        }
    }

    fn f_lerp_937_2(&self, a_6541: f64, b_6542: i64, t_6543: f64) -> f64 {
        return (a_6541 + (((b_6542 as f64) - a_6541) * t_6543));
    }

    fn f_wallq_1002(&self, x1_7047: f64, z1_7048: f64, x2_7049: f64, z2_7050: f64, hT_7051: f64, hB_7052: i64, col_7053: &Arr<f64>, col2_7054: &Arr<f64>, rail_7055: &Arr<f64>) {
        let mut a_7056: f64 = f64::NAN;
        let mut b_7057: f64 = f64::NAN;
        let mut i1_7058: f64 = f64::NAN;
        let mut i2_7059: f64 = f64::NAN;
        let mut s_7060: f64 = f64::NAN;
        let mut u_7061: f64 = f64::NAN;
        let mut iz_7062: f64 = f64::NAN;
        let mut T_7063: i64 = 0;
        let mut B_7064: i64 = 0;
        let mut e_7065: i64 = 0;
        let mut w_7066: f64 = f64::NAN;
        let mut s_2_10231: f64 = f64::NAN;
        let mut s_4_10233: i64 = 0;
        let mut T_2_10236: i64 = 0;
        let mut T_3_10237: i64 = 0;
        a_7056 = (64.0 + (x1_7047 / z1_7048));
        b_7057 = (64.0 + (x2_7049 / z2_7050));
        i1_7058 = (1.0 / z1_7048);
        i2_7059 = (1.0 / z2_7050);
        if (a_7056 > b_7057) {
            s_7060 = a_7056;;
            a_7056 = b_7057;;
            b_7057 = s_7060;;
            s_2_10231 = i1_7058;;
            i1_7058 = i2_7059;;
            i2_7059 = s_2_10231;;
        }
        if (((b_7057 < 0.0) || (a_7056 > 128.0)) || ((b_7057 - a_7056) < 0.5)) {
            return;
        }
        s_4_10233 = 0.max(i64f(m::round(a_7056)));;
        'l1: while (s_4_10233 < 128.min(i64f(m::round(b_7057)))) {
            u_7061 = (((s_4_10233 as f64) - a_7056) / (b_7057 - a_7056));;
            iz_7062 = self.f_lerp_937_0(i1_7058, i2_7059, u_7061);;
            T_7063 = i64f(m::round((28.0 - (hT_7051 * iz_7062))));;
            B_7064 = i64f(m::round((28.0 - ((hB_7052 as f64) * iz_7062))));;
            w_7066 = ((u_7061 * i2_7059) / iz_7062);;
            e_7065 = i64f(m::floor((w_7066 * 9.0)));;
            self.f_vl_944_0((s_4_10233 as f64), (T_7063 as f64), (B_7064 - T_7063), &(if ((i32i(e_7065) & i32i(1)) != 0) { col_7053.clone() } else { col2_7054.clone() }), f64::NAN);
            if rail_7055.clone().some() {
                self.f_vl_944_0((s_4_10233 as f64), (T_7063 as f64), 1.max(i64f(m::round(iz_7062))), &rail_7055, f64::NAN);
                T_2_10236 = i64f(m::round((28.0 - ((hT_7051 - 3.2) * iz_7062))));;
                self.f_vl_944_0((s_4_10233 as f64), (T_2_10236 as f64), 1.max(i64f(m::round((iz_7062 * 0.7)))), &col2_7054, f64::NAN);
                T_3_10237 = i64f(m::round((28.0 - (self.f_lerp_937_2((hT_7051 - 1.0), (hB_7052 + 1), self.f_clamp_936_0(w_7066, 0, 1)) * iz_7062))));;
                if (T_3_10237 < B_7064) {
                    self.f_vl_944_0((s_4_10233 as f64), (T_3_10237 as f64), 1, &rail_7055, 0.5);
                }
            }
            s_4_10233 = s_4_10233 + 1;
        }
    }

    fn f_gate_1003(&self) {
        let mut d_7067: f64 = f64::NAN;
        let mut dx_7068: f64 = f64::NAN;
        let mut a_7069: f64 = f64::NAN;
        let mut g_7070: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7071: Arr<f64> = <Arr<f64>>::u();
        let mut w_7072: Arr<f64> = <Arr<f64>>::u();
        let mut top_7073: f64 = f64::NAN;
        let mut sn_7074: f64 = f64::NAN;
        let mut cs_7075: f64 = f64::NAN;
        let mut i_7076: i64 = 0;
        let mut q_7077: i64 = 0;
        let mut x_7078: f64 = f64::NAN;
        let mut z_7079: f64 = f64::NAN;
        let mut y_7080: f64 = f64::NAN;
        let mut x_2_10242: f64 = f64::NAN;
        let mut q_2_10243: f64 = f64::NAN;
        if ((self.g_S_6392.r().d[31].get() < -40.0) || (self.g_S_6392.r().d[31].get() > ((128 + 40) as f64))) {
            return;
        }
        d_7067 = (self.g_S_6392.r().d[1].get() - (i64f(m::floor(self.g_S_6392.r().d[1].get())) as f64));
        dx_7068 = ((self.g_S_6392.r().d[31].get() - 64.0) - (d_7067 * 0.0));
        a_7069 = self.f_lerp_937_0(0.15, ((-3.141592653589793) / 2.0), self.f_sm_948(self.g_S_6392.r().d[28].get()));
        g_7070 = self.f_A_954(&Arr::of(vec![108.0, 156.0, 148.0]));
        g2_7071 = self.f_A_954(&Arr::of(vec![88.0, 136.0, 128.0]));
        w_7072 = (if (self.g_cv_6413.get() > 0.4) { self.f_A_954(&Arr::of(vec![246.0, 250.0, 255.0])) } else { self.f_A_954(&Arr::of(vec![255.0, 250.0, 240.0])) });
        top_7073 = ((((-14) + 4) as f64) + self.g_S_6392.r().d[27].get());
        sn_7074 = (32.0 * m::sin(a_7069));
        cs_7075 = (0.355 * m::cos(a_7069));
        self.f_wallq_1002(dx_7068, 1.0, (dx_7068 + sn_7074), (1.0 - cs_7075), top_7073, (-14), &g_7070, &g2_7071, &w_7072);
        if (self.g_S_6392.r().d[28].get() < 0.75) {
            self.f_wallq_1002(dx_7068, 0.3, (dx_7068 + sn_7074), (0.3 + cs_7075), top_7073, (-14), &g_7070, &g2_7071, &w_7072);
        }
        self.g_OY_6375.set((if (self.g_S_6392.r().d[31].get() > 0.0) { (8 - i64f(m::round(self.g_S_6392.r().d[27].get()))) } else { 0 }));;
        if !tr(self.g_S_6392.r().d[32].get()) {
            self.g_OY_6375.set(0);;
        }
        x_7078 = (self.g_S_6392.r().d[31].get() - 21.0);;
        self.f_vl_944_0((x_7078 + 1.0), 25.0, 13, &self.f_A_954(&Arr::of(vec![124.0, 132.0, 156.0])), f64::NAN);
        self.f_rect_941(x_7078, 21.0, 3.0, 5.0, &self.f_A_954(&Arr::of(vec![80.0, 88.0, 124.0])), f64::NAN);
        q_7077 = (if ((self.g_S_6392.r().d[28].get() > 0.05) || (self.g_S_6392.r().d[29].get() > 2.0)) { 1 } else { 0 });;
        self.f_rect_941(x_7078, ((if (q_7077 != 0) { 24 } else { 21 }) as f64), 3.0, 2.0, &(if (q_7077 != 0) { Arr::of(vec![96.0, 240.0, 160.0]) } else { Arr::of(vec![255.0, 96.0, 88.0]) }), f64::NAN);
        self.f_glow_947_0((x_7078 + 1.0), (if (q_7077 != 0) { 24 } else { 22 }), 6, &(if (q_7077 != 0) { Arr::of(vec![64.0, 224.0, 128.0]) } else { Arr::of(vec![255.0, 80.0, 64.0]) }), (0.3 + (0.2 * (self.g_U_6390.get() + self.g_N_6391.get()))));
        self.g_OY_6375.set(0);;
        if ((self.g_S_6392.r().d[27].get() > 0.5) && (self.g_S_6392.r().d[28].get() < 0.4)) {
            i_7076 = 0;;
            'l1: while (i_7076 < 7) {
                q_2_10243 = (((self.g_t_6393.get() * 1.3) + ((i_7076 as f64) / 7.0)) % 1.0);;
                z_7079 = 0.64;;
                x_2_10242 = (64.0 + ((dx_7068 + 5.0) / z_7079));;
                y_7080 = (28.0 + ((((14 - 1) as f64) - (self.g_S_6392.r().d[27].get() * 0.4)) / z_7079));;
                self.f_rect_941(((x_2_10242 - 2.0) - ((q_2_10243 * 9.0) * (if ((i32i(i_7076) & i32i(1)) != 0) { 1.0 } else { 0.6 }))), ((y_7080 - 8.0) + ((q_2_10243 * q_2_10243) * 9.0)), 2.0, 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), (0.8 * (1.0 - q_2_10243)));
                i_7076 = i_7076 + 1;
            }
        }
    }

    fn f_bridgeAt_1007(&self, b_7087: [f64; 3]) -> f64 {
        return ((((((((b_7087[0] - self.g_S_6392.r().d[1].get()) - 64.0) + (3600.0 / 2.0)) % 3600.0) + 3600.0) % 3600.0) - (3600.0 / 2.0)) + 0.5);
    }

    fn f_shy_1012(&self) -> f64 {
        return self.f_clamp_936_0(((self.g_D_6389.get() * ((((((1.0 - self.g_w1_6395.r().d[1].get()) - self.g_w1_6395.r().d[2].get()) - self.g_w1_6395.r().d[4].get()) - self.g_w1_6395.r().d[3].get()) - (self.g_w1_6395.r().d[0].get() * 0.8)) - (self.g_w1_6395.r().d[10].get() * 0.5))) + (((self.g_U_6390.get() * self.g_SUN_6404.get()) + (self.g_N_6391.get() * self.g_MOON_6405.get())) * 0.4)), 0, 1);
    }

    fn f_shadeWater_1011(&self, b_7132: [f64; 3]) {
        let mut d_7133: f64 = f64::NAN;
        let mut w_7134: f64 = f64::NAN;
        let mut y_7135: i64 = 0;
        let mut z_7136: f64 = f64::NAN;
        d_7133 = self.f_bridgeAt_1007(b_7132);
        w_7134 = b_7132[1];
        if ((d_7133 > 60.0) || (d_7133 < -90.0)) {
            return;
        }
        y_7135 = 43;;
        'l1: while (y_7135 < 64) {
            z_7136 = (((y_7135 - 28) as f64) / 14.0);;
            self.f_hl_943_0((i64f(m::round((64.0 + (d_7133 * z_7136)))) as f64), (y_7135 as f64), (i64f(m::round((w_7134 * z_7136))) as f64), &self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![28.0, 40.0, 80.0]), 0.6), (0.1 + (0.14 * self.f_shy_1012())));
            y_7135 = y_7135 + 1;
        }
    }

    fn f_B_1006(&self, col_7085: &Arr<f64>) -> Arr<f64> {
        let mut e_7086: Arr<f64> = <Arr<f64>>::u();
        e_7086 = self.f_C_1(&col_7085);
        return self.f_mix_939(&Arr::<f64>::of(vec![((e_7086.get(0) * self.g_DAMB_6399.r().get(0)) / 255.0), ((e_7086.get(1) * self.g_DAMB_6399.r().get(1)) / 255.0), ((e_7086.get(2) * self.g_DAMB_6399.r().get(2)) / 255.0)]), &self.g_HZC_6403.get(), (0.05 + (self.g_HZ_6402.get() * 0.5)));
    }

    fn f_hu_1004(&self, z_7081: f64) -> f64 {
        let mut q_7082: f64 = f64::NAN;
        q_7082 = (if (z_7081 > 0.36) { ((z_7081 - 0.68) / 0.32) } else { (if (z_7081 > 0.2) { ((z_7081 - 0.2) / 0.16) } else { 0.0 }) });
        return (4.5 + (4.0 * m::sqrt(m::max(0.0, (1.0 - (q_7082 * q_7082))))));
    }

    fn f_soffit_1005(&self) {
        let mut y_7083: i64 = 0;
        let mut z_7084: f64 = f64::NAN;
        let mut y_2_10247: i64 = 0;
        let mut z_3_10249: f64 = f64::NAN;
        self.g_USZ_6482.set(Arr::<f64>::of(vec![]));;
        y_7083 = 0;;
        'l1: while (y_7083 < 28) {
            z_7084 = 0.12;;
            'l2: while (z_7084 < 1.0) {
                if ((self.f_hu_1004(z_7084) / z_7084) <= ((28 - y_7083) as f64)) {
                    break 'l2;
                }
                z_7084 = (z_7084 + 0.002);;
            }
            let _ = self.g_USZ_6482.r().push((if (z_7084 < 1.0) { z_7084 } else { 0.0 }));
            y_7083 = y_7083 + 1;
        }
        y_2_10247 = 0;;
        'l3: while (y_2_10247 < 28) {
            z_3_10249 = 1.0;;
            'l4: while (z_3_10249 > 0.5) {
                if ((self.f_hu_1004(z_3_10249) / z_3_10249) >= ((28 - y_2_10247) as f64)) {
                    break 'l4;
                }
                z_3_10249 = (z_3_10249 - 0.002);;
            }
            let _ = self.g_USZ_6482.r().push((if ((z_3_10249 > 0.501) && (z_3_10249 < 0.999)) { z_3_10249 } else { 0.0 }));
            y_2_10247 = y_2_10247 + 1;
        }
    }

    fn f_side_1009(&self, xf_7107: f64, R1_7108: bool, fc_7109: &Arr<f64>, top_7110: &Arr<f64>, ring_7111: &Arr<f64>, line_7112: &Arr<f64>) {
        let mut s_7113: i64 = 0;
        let mut z_7114: f64 = f64::NAN;
        let mut i_7115: f64 = f64::NAN;
        let mut T_7116: i64 = 0;
        let mut Bt_7117: i64 = 0;
        let mut h_7118: i64 = 0;
        s_7113 = (if R1_7108 { 0 } else { 64 });;
        'l1: while (s_7113 < (if R1_7108 { 64 } else { 128 })) {
            'c1: {
                z_7114 = (xf_7107 / (((s_7113 as f64) + 0.5) - 64.0));;
                if !((z_7114 > 0.12) && (z_7114 <= 1.0)) {
                    break 'c1;
                }
                i_7115 = (1.0 / z_7114);;
                T_7116 = i64f(m::round((28.0 - (11.5 * i_7115))));;
                Bt_7117 = i64f(m::round((28.0 - (self.f_hu_1004(z_7114) * i_7115))));;
                if (Bt_7117 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0((s_7113 as f64), (0.max(T_7116) as f64), (Bt_7117 - 0.max(T_7116)), &fc_7109, f64::NAN);
                if ((xf_7107 > -7.0) && (xf_7107 < 7.0)) {
                    break 'c1;
                }
                h_7118 = 1.max(i64f(m::round((1.1 * i_7115))));;
                self.f_vl_944_0((s_7113 as f64), ((Bt_7117 - h_7118) as f64), h_7118, &ring_7111, f64::NAN);
                if ((28.0 - (9.0 * i_7115)) > 0.0) {
                    self.f_vl_944_0((s_7113 as f64), (i64f(m::round((28.0 - (9.2 * i_7115)))) as f64), 1.max(i64f(m::round((0.6 * i_7115)))), &line_7112, f64::NAN);
                }
                if (T_7116 > (-2)) {
                    self.f_vl_944_0((s_7113 as f64), (T_7116 as f64), 1.max(i64f(m::round((0.8 * i_7115)))), &top_7110, f64::NAN);
                }
            }
            s_7113 = s_7113 + 1;
        }
    }

    fn f_bridge_1008(&self, b_7088: [f64; 3]) {
        let mut d_7089: f64 = f64::NAN;
        let mut w_7090: f64 = f64::NAN;
        let mut p_7091: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c0_7092: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7093: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7094: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7095: Arr<f64> = <Arr<f64>>::u();
        let mut c4_7096: Arr<f64> = <Arr<f64>>::u();
        let mut y_7097: i64 = 0;
        let mut z_7098: f64 = f64::NAN;
        let mut x_7099: i64 = 0;
        let mut x0_7100: f64 = f64::NAN;
        let mut x1_7101: f64 = f64::NAN;
        let mut R1_7102: bool = false;
        let mut fc_7103: Arr<f64> = <Arr<f64>>::u();
        let mut e0_7104: i64 = 0;
        let mut i_7105: i64 = 0;
        let mut X_7106: f64 = f64::NAN;
        let mut y_2_10250: i64 = 0;
        d_7089 = self.f_bridgeAt_1007(b_7088);
        w_7090 = b_7088[1];
        p_7091 = self.g_STONE_6487.getf(b_7088[2]);
        c0_7092 = self.f_B_1006(&p_7091.get(0));
        c1_7093 = self.f_B_1006(&p_7091.get(1));
        c2_7094 = self.f_B_1006(&p_7091.get(2));
        c3_7095 = self.f_B_1006(&p_7091.get(3));
        c4_7096 = self.f_B_1006(&p_7091.get(4));
        R1_7102 = ((d_7089 + w_7090) < 0.0);
        fc_7103 = (if R1_7102 { c2_7094.clone() } else { c1_7093.clone() });
        X_7106 = self.f_sxOf_988_3(b_7088[0]);
        if (self.g_cv_6413.get() > 0.4) {
            c0_7092 = self.f_B_1006(&Arr::of(vec![246.0, 250.0, 255.0]));;
        }
        if ((self.g_RIA_6410.get() > 0.1) && !R1_7102) {
            c0_7092 = self.f_mix_939(&c0_7092, &self.g_RIM_6409.get(), (0.5 * self.g_RIA_6410.get()));;
        }
        if !self.g_USZ_6482.get().some() {
            self.f_soffit_1005();
        }
        self.g_S_6392.r().d[33].set((64.0 + (d_7089 * 2.0)));;
        self.g_S_6392.r().d[34].set((64.0 + ((d_7089 + w_7090) * 2.0)));;
        self.f_rect_941(X_7106, ((28 - 11) as f64), w_7090, 26.0, &c2_7094, f64::NAN);
        self.f_vl_944_0(X_7106, ((28 - 11) as f64), 26, &c1_7093, f64::NAN);
        self.f_vl_944_0((X_7106 + 1.0), ((28 - 11) as f64), 26, &c1_7093, f64::NAN);
        y_7097 = (28 - 2);;
        'l1: while (y_7097 < 42) {
            self.f_hl_943_0((X_7106 + 2.0), (y_7097 as f64), (w_7090 - 2.0), &c3_7095, f64::NAN);
            y_7097 = (y_7097 + 4);;
        }
        self.f_rect_941((X_7106 - 2.0), 41.0, (w_7090 + 4.0), 2.0, &c3_7095, f64::NAN);
        self.f_hl_943_0((X_7106 - 2.0), 40.0, (w_7090 + 4.0), &c1_7093, f64::NAN);
        e0_7104 = 55;;
        'l2: while (e0_7104 >= 0) {
            'c2: {
                y_2_10250 = (e0_7104 % 28);;
                if !tr({ let a_ = self.g_USZ_6482.r().get(e0_7104); z_7098 = a_; a_ }) {
                    break 'c2;
                }
                x0_7100 = (64.0 + (d_7089 / z_7098));;
                x1_7101 = (64.0 + ((d_7089 + w_7090) / z_7098));;
                self.f_rect_941((i64f(m::round(x0_7100)) as f64), ((if (e0_7104 > 27) { (y_2_10250 - 1) } else { y_2_10250 }) as f64), ((i64f(m::round(x1_7101)) - i64f(m::round(x0_7100))) as f64), ((if (e0_7104 > 27) { 3 } else { 1 }) as f64), &c3_7095, f64::NAN);
                if (z_7098 < 0.6) {
                    i_7105 = 1;;
                    'l3: while (i_7105 < 4) {
                        x_7099 = i64f(m::round(self.f_lerp_937_0(x0_7100, x1_7101, ((i_7105 as f64) / 4.0))));;
                        self.f_hl_943_0(((x_7099 - i64f(m::round((0.4 / z_7098)))) as f64), (y_2_10250 as f64), (1.max(i64f(m::round((0.8 / z_7098)))) as f64), &c4_7096, f64::NAN);
                        i_7105 = i_7105 + 1;
                    }
                }
            }
            e0_7104 = e0_7104 - 1;
        }
        if ((d_7089 >= 0.0) || R1_7102) {
            self.f_side_1009((if R1_7102 { (d_7089 + w_7090) } else { d_7089 }), R1_7102, &fc_7103, &c0_7092, &(if R1_7102 { c1_7093.clone() } else { c0_7092.clone() }), &c3_7095);
        }
    }

    fn f_smoke_1032(&self) {
        let mut i_7267: i64 = 0;
        let mut q_7268: f64 = f64::NAN;
        let mut x_7269: f64 = f64::NAN;
        let mut y_7270: f64 = f64::NAN;
        let mut r_7271: i64 = 0;
        let mut y0_7272: f64 = f64::NAN;
        let mut n_7273: i64 = 0;
        let mut dr_7274: f64 = f64::NAN;
        let mut c_7275: Arr<f64> = <Arr<f64>>::u();
        let mut a_7276: f64 = f64::NAN;
        y0_7272 = (25.0 + self.g_BY_6412.get());
        n_7273 = 14;
        dr_7274 = self.g_S_6392.r().d[12].get();
        c_7275 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.62), &self.g_SK_6397.r().get(0), ((0.35 * (1.0 - self.g_N_6391.get())) * (self.g_w1_6395.r().d[3].get() + self.g_w1_6395.r().d[11].get())));
        a_7276 = ((0.7 * (1.0 - (0.5 * self.g_pr_6396.r().d[1].get()))) * (1.0 - (0.75 * self.g_w1_6395.r().d[5].get())));
        i_7267 = 0;;
        'l1: while (i_7267 < n_7273) {
            q_7268 = (((self.g_t_6393.get() * 0.15) + ((i_7267 as f64) / (n_7273 as f64))) % 1.0);;
            x_7269 = ((71.0 + (dr_7274 * m::pow(q_7268, 1.25))) + ((m::sin(((q_7268 * 7.0) + (self.g_t_6393.get() * 0.6))) * 1.6) * q_7268));;
            y_7270 = (y0_7272 - (q_7268 * self.f_lerp_937_1(18, 6, self.f_clamp_936_0((m::abs(dr_7274) / 60.0), 0, 1))));;
            r_7271 = (1 + i64f(m::round((q_7268 * 2.6))));;
            self.f_hl_943_0((x_7269 - (r_7271 as f64)), y_7270, ((r_7271 * 2) as f64), &c_7275, ((a_7276 * (1.0 - q_7268)) * m::min(1.0, (q_7268 * 8.0))));
            self.f_hl_943_0((((x_7269 - (r_7271 as f64)) + 1.0) + ((i32i(i_7267) & i32i(1)) as f64)), (y_7270 - 1.0), ((r_7271 + 1) as f64), &c_7275, ((a_7276 * (1.0 - q_7268)) * m::min(1.0, (q_7268 * 8.0))));
            if (r_7271 > 2) {
                self.f_hl_943_0((((x_7269 - (r_7271 as f64)) + 2.0) - (((i32i(i_7267) & i32i(1)) * 2) as f64)), (y_7270 + 1.0), (r_7271 as f64), &c_7275, (a_7276 * (1.0 - q_7268)));
            }
            i_7267 = i_7267 + 1;
        }
    }

    fn f_sheer_1019_0(&self, x_7171: f64) -> i64 {
        return (if (x_7171 < 42.0) { (46 - i64f(m::round((m::pow(((42.0 - x_7171) / 20.0), 1.8) * 5.0)))) } else { (if (x_7171 > 106.0) { (46 - i64f(m::round((m::sq(((x_7171 - 106.0) / 20.0)) * 3.0)))) } else { 46 }) });
    }

    fn f_clamp_936_4(&self, v_6538: f64, a_6539: f64, b_6540: i64) -> f64 {
        return (if (v_6538 < a_6539) { a_6539 } else { (if (v_6538 > (b_6540 as f64)) { (b_6540 as f64) } else { v_6538 }) });
    }

    fn f_Lx_957_0(&self, x_6656: f64) -> f64 {
        let mut a_6657: f64 = f64::NAN;
        let mut b_6658: f64 = f64::NAN;
        a_6657 = (1.0 - (m::abs((x_6656 - 33.0)) / 22.0));
        b_6658 = (1.0 - (m::abs((x_6656 - 109.0)) / 24.0));
        return self.f_clamp_936_4(m::max(a_6657, b_6658), 0.15, 1);
    }

    fn f_R_956(&self, col_6650: &Arr<f64>, L_6651: f64) -> Arr<f64> {
        let mut k_6652: i64 = 0;
        let mut m_6653: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6654: Arr<f64> = <Arr<f64>>::u();
        let mut l_6655: f64 = f64::NAN;
        let mut e_2_10058: Arr<f64> = <Arr<f64>>::u();
        k_6652 = (if tr(L_6651) { i64f(m::round((L_6651 * 8.0))) } else { 0 });
        m_6653 = { let t0 = self.g_RC_6408.r().get((k_6652 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6408.get(); let t2 = k_6652; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6654 = m_6653.get(ckey(&col_6650.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6654.clone().some() {
            return e_6654.clone();
        }
        e_2_10058 = self.f_C_1(&col_6650);;
        l_6655 = (((k_6652 as f64) / 8.0) * self.g_LMP_6401.get());
        return { let t4 = col_6650.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, (e_2_10058.get(0) * ((self.g_DAMB_6399.r().get(0) / 255.0) + (0.55 * l_6655)))), m::min(255.0, (e_2_10058.get(1) * ((self.g_DAMB_6399.r().get(1) / 255.0) + (0.38 * l_6655)))), m::min(255.0, (e_2_10058.get(2) * ((self.g_DAMB_6399.r().get(2) / 255.0) + (0.14 * l_6655))))]); m_6653.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_sheer_1019_1(&self, x_7171: i64) -> i64 {
        return (if (x_7171 < 42) { (46 - i64f(m::round((m::pow((((42 - x_7171) as f64) / 20.0), 1.8) * 5.0)))) } else { (if (x_7171 > 106) { (46 - i64f(m::round((m::sq((((x_7171 - 106) as f64) / 20.0)) * 3.0)))) } else { 46 }) });
    }

    fn f_hull_1020(&self, yb_7172: f64) {
        let mut x_7173: i64 = 0;
        let mut y_7174: i64 = 0;
        let mut s_7175: i64 = 0;
        let mut L_7176: f64 = f64::NAN;
        let mut i_7177: i64 = 0;
        let mut q_7178: i64 = 0;
        let mut w_7179: i64 = 0;
        let mut B_7180: i64 = 0;
        let mut cr_7181: Arr<f64> = <Arr<f64>>::u();
        let mut gd_7182: Arr<f64> = <Arr<f64>>::u();
        let mut cols_7183: f64 = f64::NAN;
        let mut x_2_10285: f64 = f64::NAN;
        let mut x_3_10286: i64 = 0;
        let mut L_3_10289: f64 = f64::NAN;
        let mut L_4_10290: f64 = f64::NAN;
        let mut y_2_10291: i64 = 0;
        let mut y_4_10293: f64 = f64::NAN;
        let mut y_5_10294: i64 = 0;
        let mut i_3_10297: i64 = 0;
        B_7180 = 56;
        cr_7181 = Arr::of(vec![255.0, 240.0, 204.0]);
        gd_7182 = Arr::of(vec![255.0, 208.0, 96.0]);
        x_7173 = 22;;
        'l1: while (x_7173 < 126) {
            'c1: {
                s_7175 = self.f_sheer_1019_0((x_7173 as f64));;
                L_7176 = (self.f_Lx_957_0((x_7173 as f64)) * 0.75);;
                y_7174 = 0;;
                'l2: while ((y_7174 < 16) && ((((x_7173 as f64) < self.g_X0_6501.get(y_7174)) || ((x_7173 as f64) >= self.g_X1_6502.get(y_7174))) || ((y_7174 + 41) < s_7175))) {
                    y_7174 = y_7174 + 1;
                }
                if (y_7174 >= 16) {
                    break 'c1;
                }
                w_7179 = (y_7174 + 41);;
                i_7177 = 15;;
                'l3: while ((i_7177 > 0) && (((x_7173 as f64) < self.g_X0_6501.get(i_7177)) || ((x_7173 as f64) >= self.g_X1_6502.get(i_7177)))) {
                    i_7177 = i_7177 - 1;
                }
                q_7178 = (i_7177 + 42);;
                cols_7183 = L_7176;;
                self.f_vl_944_1((x_7173 as f64), ((w_7179 as f64) + yb_7172), (m::min((q_7178 as f64), (56.0 - yb_7172)) - (w_7179 as f64)), &self.f_R_956(&Arr::of(vec![47.0, 156.0, 118.0]), cols_7183), f64::NAN);
                self.f_vl_944_0((x_7173 as f64), ((w_7179 as f64) + yb_7172), 1, &self.f_R_956(&cr_7181, cols_7183), f64::NAN);
                if ((w_7179 + 1) < q_7178) {
                    self.f_px_942_5((x_7173 as f64), (((w_7179 + 1) as f64) + yb_7172), &self.f_R_956(&Arr::of(vec![72.0, 184.0, 140.0]), cols_7183), f64::NAN);
                }
                y_2_10291 = (s_7175 + 5);;
                if (y_2_10291 < q_7178) {
                    self.f_vl_944_1((x_7173 as f64), ((y_2_10291 as f64) + yb_7172), m::max(0.0, (m::min((q_7178 as f64), (56.0 - yb_7172)) - (y_2_10291 as f64))), &self.f_R_956(&Arr::of(vec![35.0, 124.0, 100.0]), cols_7183), f64::NAN);
                    self.f_px_942_5((x_7173 as f64), (((y_2_10291 - 1) as f64) + yb_7172), &self.f_R_956(&gd_7182, cols_7183), f64::NAN);
                }
                if (53 < q_7178) {
                    self.f_vl_944_1((x_7173 as f64), (53.0 + yb_7172), (m::min((q_7178 as f64), (56.0 - yb_7172)) - 53.0), &self.f_R_956(&Arr::of(vec![212.0, 76.0, 80.0]), cols_7183), f64::NAN);
                }
            }
            x_7173 = x_7173 + 1;
        }
        if (yb_7172 < 0.0) {
            y_4_10293 = (56.0 + yb_7172);;
            'l4: while (y_4_10293 < 56.0) {
                self.f_hl_943_0(36.0, y_4_10293, 81.0, &self.f_R_956(&Arr::of(vec![168.0, 60.0, 80.0]), 0.3), f64::NAN);
                y_4_10293 = y_4_10293 + 1.0;
            }
        }
        i_3_10297 = 0;;
        'l5: while (i_3_10297 < 5) {
            x_2_10285 = vg(&([45.0, 60.0, 75.0, 90.0, 105.0]), i_3_10297);;
            L_3_10289 = ((self.f_Lx_957_0(x_2_10285) * 0.6) + 0.2);;
            self.f_rect_941(x_2_10285, (48.0 + yb_7172), 3.0, 3.0, &self.f_R_956(&gd_7182, L_3_10289), f64::NAN);
            self.f_px_942_5((x_2_10285 + 1.0), (49.0 + yb_7172), &self.f_R_956(&Arr::of(vec![47.0, 156.0, 118.0]), L_3_10289), f64::NAN);
            i_3_10297 = i_3_10297 + 1;
        }
        L_4_10290 = 0.8;;
        self.f_vl_944_0(29.0, (44.0 + yb_7172), 6, &self.f_R_956(&cr_7181, L_4_10290), f64::NAN);
        self.f_hl_943_0(28.0, (45.0 + yb_7172), 3.0, &self.f_R_956(&cr_7181, L_4_10290), f64::NAN);
        self.f_hl_943_0(27.0, (49.0 + yb_7172), 5.0, &self.f_R_956(&cr_7181, L_4_10290), f64::NAN);
        self.f_px_942_2(26, (48.0 + yb_7172), &self.f_R_956(&cr_7181, L_4_10290), f64::NAN);
        self.f_px_942_2(32, (48.0 + yb_7172), &self.f_R_956(&cr_7181, L_4_10290), f64::NAN);
        if (self.g_RIA_6410.get() > 0.1) {
            x_3_10286 = 22;;
            'l6: while (x_3_10286 < 40) {
                self.f_px_942_2(x_3_10286, ((self.f_sheer_1019_1(x_3_10286) as f64) + yb_7172), &self.g_RIM_6409.get(), (0.75 * self.g_RIA_6410.get()));
                x_3_10286 = x_3_10286 + 1;
            }
            y_5_10294 = 42;;
            'l7: while (y_5_10294 < 52) {
                self.f_px_942_5(self.g_X0_6501.get((y_5_10294 - 41)), ((y_5_10294 as f64) + yb_7172), &self.g_RIM_6409.get(), (0.6 * self.g_RIA_6410.get()));
                y_5_10294 = y_5_10294 + 1;
            }
        }
    }

    fn f_cabin_1021(&self, yb_7184: f64, lit_7185: f64) {
        let mut x_7186: i64 = 0;
        let mut L_7187: f64 = f64::NAN;
        let mut i_7188: i64 = 0;
        let mut X_7189: f64 = f64::NAN;
        let mut q_7190: f64 = f64::NAN;
        let mut c_7191: Arr<f64> = <Arr<f64>>::u();
        let mut n_7192: f64 = f64::NAN;
        let mut x_2_10300: i64 = 0;
        let mut L_3_10302: f64 = f64::NAN;
        n_7192 = lit_7185;
        x_7186 = 41;;
        'l1: while (x_7186 < 102) {
            L_7187 = (self.f_Lx_957_0((x_7186 as f64)) * 0.8);;
            self.f_rect_941((x_7186 as f64), (38.0 + yb_7184), 3.0, 8.0, &self.f_R_956(&Arr::of(vec![216.0, 80.0, 76.0]), L_7187), f64::NAN);
            self.f_hl_943_0((x_7186 as f64), (45.0 + yb_7184), 3.0, &self.f_R_956(&Arr::of(vec![168.0, 60.0, 80.0]), L_7187), f64::NAN);
            self.f_hl_943_0((x_7186 as f64), (38.0 + yb_7184), 3.0, &self.f_R_956(&Arr::of(vec![180.0, 64.0, 76.0]), L_7187), f64::NAN);
            x_7186 = (x_7186 + 3);;
        }
        i_7188 = 0;;
        'l2: while (i_7188 < 5) {
            X_7189 = vg(&([45.0, 56.0, 67.0, 78.0, 89.0]), i_7188);;
            q_7190 = (40.0 + yb_7184);;
            c_7191 = self.f_mix_939(&self.f_R_956(&Arr::of(vec![164.0, 220.0, 236.0]), 0.2), &(if ((i32i(i_7188) & i32i(1)) != 0) { Arr::of(vec![255.0, 200.0, 88.0]) } else { Arr::of(vec![255.0, 220.0, 128.0]) }), n_7192);;
            self.f_hl_943_0(X_7189, (q_7190 - 1.0), 4.0, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.7), f64::NAN);
            self.f_hl_943_0(X_7189, (q_7190 + 4.0), 4.0, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.7), f64::NAN);
            self.f_vl_944_0((X_7189 - 1.0), q_7190, 4, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.7), f64::NAN);
            self.f_vl_944_0((X_7189 + 4.0), q_7190, 4, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.7), f64::NAN);
            self.f_rect_941(X_7189, q_7190, 4.0, 4.0, &c_7191, f64::NAN);
            if (n_7192 < 0.4) {
                self.f_px_942_5(X_7189, q_7190, &self.f_R_956(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0), f64::NAN);
                self.f_px_942_5((X_7189 + 1.0), q_7190, &self.f_R_956(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0), f64::NAN);
                self.f_px_942_5(X_7189, (q_7190 + 1.0), &self.f_R_956(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0), f64::NAN);
            } else {
                self.f_hl_943_0(X_7189, q_7190, 4.0, &Arr::of(vec![255.0, 244.0, 208.0]), 0.5);
            }
            if (n_7192 > 0.2) {
                self.f_glow_947_1((X_7189 + 2.0), (q_7190 + 2.0), 7, &Arr::of(vec![255.0, 156.0, 64.0]), (0.3 * n_7192));
            }
            i_7188 = i_7188 + 1;
        }
        x_2_10300 = 40;;
        'l3: while (x_2_10300 < 103) {
            L_3_10302 = self.f_Lx_957_0((x_2_10300 as f64));;
            self.f_hl_943_0((x_2_10300 as f64), (36.0 + yb_7184), 3.0, &self.f_R_956(&Arr::of(vec![255.0, 240.0, 204.0]), L_3_10302), f64::NAN);
            self.f_hl_943_0((x_2_10300 as f64), (37.0 + yb_7184), 3.0, &self.f_R_956(&Arr::of(vec![88.0, 184.0, 168.0]), L_3_10302), f64::NAN);
            x_2_10300 = (x_2_10300 + 3);;
        }
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_hl_943_0(40.0, (36.0 + yb_7184), 40.0, &self.g_RIM_6409.get(), (0.5 * self.g_RIA_6410.get()));
        }
        self.f_rect_941(38.0, (43.0 + yb_7184), 3.0, 3.0, &self.f_R_956(&Arr::of(vec![255.0, 240.0, 204.0]), 0.8), f64::NAN);
        self.f_hl_943_0(38.0, (43.0 + yb_7184), 3.0, &self.f_R_956(&Arr::of(vec![88.0, 184.0, 168.0]), 0.8), f64::NAN);
    }

    fn f_bulbs_1028(&self, yb_7243: f64) {
        let mut i_7244: i64 = 0;
        let mut x_7245: i64 = 0;
        let mut y_7246: f64 = f64::NAN;
        let mut a_7247: f64 = f64::NAN;
        let mut sw_7248: f64 = f64::NAN;
        let mut pc_7249: Arr<f64> = <Arr<f64>>::u();
        let mut c_7250: Arr<f64> = <Arr<f64>>::u();
        let mut on_7251: f64 = f64::NAN;
        a_7247 = self.f_clamp_936_0(((((self.g_U_6390.get() + self.g_N_6391.get()) * (1.0 - (self.g_w1_6395.r().d[5].get() * 0.2))) * 1.3) - 0.15), 0, 1);
        sw_7248 = (m::sin((self.g_t_6393.get() * (0.8 + self.g_WD_6406.get()))) * (0.4 + (self.g_WD_6406.get() * 1.2)));
        pc_7249 = self.f_R_956(&Arr::of(vec![255.0, 240.0, 204.0]), 0.5);
        self.f_vl_944_0(31.0, (21.0 + yb_7243), 22, &pc_7249, f64::NAN);
        self.f_rect_941(31.0, (36.0 + yb_7243), 2.0, 7.0, &pc_7249, f64::NAN);
        self.f_vl_944_0(57.0, (23.0 + yb_7243), 13, &pc_7249, f64::NAN);
        self.f_px_942_2(31, (20.0 + yb_7243), &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.5), f64::NAN);
        i_7244 = 0;;
        'l1: while (i_7244 <= 26) {
            x_7245 = (31 + i_7244);;
            y_7246 = ((22.0 + yb_7243) + (i64f(m::round(((3.4 * m::sin((((i_7244 as f64) / 26.0) * 3.141592653589793))) + ((i_7244 as f64) * 0.05)))) as f64));;
            if ((i_7244 % 5) != 3) {
                self.f_px_942_2((x_7245 - i64f(m::round(((sw_7248 * m::sin((((i_7244 as f64) / 26.0) * 3.141592653589793))) * 0.5)))), y_7246, &self.f_R_956(&Arr::of(vec![140.0, 132.0, 152.0]), 0.3), 0.8);
            } else {
                on_7251 = self.f_clamp_936_1(((a_7247 * 5.0) - ((((i_7244 - 3) as f64) / 5.0) * 0.8)), 0.0, 1.0);;
                c_7250 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 144.0, 104.0]), Arr::of(vec![255.0, 224.0, 112.0]), Arr::of(vec![136.0, 224.0, 168.0]), Arr::of(vec![255.0, 176.0, 208.0]), Arr::of(vec![128.0, 200.0, 255.0])])).get((i32f(((i_7244 as f64) / 5.0)) | i32i(0)));;
                x_7245 = (x_7245 - i64f(m::round(((sw_7248 * m::sin((((i_7244 as f64) / 26.0) * 3.141592653589793))) * 0.5))));;
                self.f_rect_941((x_7245 as f64), y_7246, 2.0, 2.0, &self.f_mix_939(&self.f_R_956(&c_7250, 0.0), &c_7250, on_7251), f64::NAN);
                if (on_7251 > 0.1) {
                    self.f_glow_947_1((x_7245 as f64), (y_7246 + 1.0), 5, &c_7250, (0.32 * on_7251));
                }
            }
            i_7244 = i_7244 + 1;
        }
    }

    fn f_snowy_1025(&self, o_7214: &R<S25>, i_7215: i64, j_7216: i64) -> i64 {
        let mut j_7216 = j_7216;
        let mut n_7217: i64 = 0;
        n_7217 = 0;
        'l1: while ((j_7216 >= 0) && (o_7214.m_.r().getif((((j_7216 as f64) * o_7214.w_.get()) + (i_7215 as f64))) != 0)) {
            j_7216 = j_7216 - 1;
            n_7217 = n_7217 + 1;
        }
        return n_7217;
    }

    fn f_bike_1027(&self, x_7234: i64, y_7235: f64, yb_7236: f64) {
        let mut f_7237: Arr<f64> = <Arr<f64>>::u();
        let mut k_7238: Arr<f64> = <Arr<f64>>::u();
        let mut s_7239: Arr<f64> = <Arr<f64>>::u();
        let mut i_7240: i64 = 0;
        let mut a_7241: f64 = f64::NAN;
        let mut w_7242: [f64; 2] = <[f64; 2]>::u();
        f_7237 = self.f_R_956(&Arr::of(vec![240.0, 72.0, 108.0]), 0.6);
        k_7238 = self.f_R_956(&Arr::of(vec![84.0, 96.0, 136.0]), 0.6);
        s_7239 = self.f_R_956(&Arr::of(vec![200.0, 212.0, 228.0]), 0.6);
        w_7242 = [(x_7234 as f64), ((x_7234 + 9) as f64)];
        i_7240 = 0;;
        'l1: while (i_7240 < 2) {
            self.f_hl_943_0((vg(&w_7242, i_7240) - 1.0), (y_7235 - 6.0), 3.0, &k_7238, f64::NAN);
            self.f_hl_943_0((vg(&w_7242, i_7240) - 1.0), y_7235, 3.0, &k_7238, f64::NAN);
            self.f_vl_944_0((vg(&w_7242, i_7240) - 3.0), (y_7235 - 4.0), 3, &k_7238, f64::NAN);
            self.f_vl_944_0((vg(&w_7242, i_7240) + 3.0), (y_7235 - 4.0), 3, &k_7238, f64::NAN);
            self.f_px_942_5((vg(&w_7242, i_7240) - 2.0), (y_7235 - 5.0), &k_7238, f64::NAN);
            self.f_px_942_5((vg(&w_7242, i_7240) + 2.0), (y_7235 - 5.0), &k_7238, f64::NAN);
            self.f_px_942_5((vg(&w_7242, i_7240) - 2.0), (y_7235 - 1.0), &k_7238, f64::NAN);
            self.f_px_942_5((vg(&w_7242, i_7240) + 2.0), (y_7235 - 1.0), &k_7238, f64::NAN);
            self.f_px_942_5(vg(&w_7242, i_7240), (y_7235 - 3.0), &s_7239, f64::NAN);
            a_7241 = (self.g_S_6392.r().d[20].get() + (i_7240 as f64));;
            self.f_px_942_5((vg(&w_7242, i_7240) + (i64f(m::round((m::cos(a_7241) * 1.5))) as f64)), ((y_7235 - 3.0) + (i64f(m::round((m::sin(a_7241) * 1.5))) as f64)), &s_7239, f64::NAN);
            i_7240 = i_7240 + 1;
        }
        self.f_line_946_1(x_7234, (y_7235 - 3.0), (x_7234 + 2), (y_7235 - 8.0), &f_7237, f64::NAN);
        self.f_line_946_1((x_7234 + 2), (y_7235 - 7.0), (x_7234 + 5), (y_7235 - 3.0), &f_7237, f64::NAN);
        self.f_hl_943_0(((x_7234 + 2) as f64), (y_7235 - 7.0), 5.0, &f_7237, f64::NAN);
        self.f_line_946_1((x_7234 + 5), (y_7235 - 3.0), (x_7234 + 7), (y_7235 - 8.0), &f_7237, f64::NAN);
        self.f_hl_943_0(((x_7234 + 5) as f64), (y_7235 - 3.0), 4.0, &f_7237, f64::NAN);
        self.f_hl_943_0(((x_7234 + 6) as f64), (y_7235 - 9.0), 3.0, &self.f_R_956(&Arr::of(vec![108.0, 76.0, 92.0]), 0.6), f64::NAN);
        self.f_px_942_2((x_7234 + 2), (y_7235 - 9.0), &s_7239, f64::NAN);
        self.f_hl_943_0(((x_7234 + 1) as f64), (y_7235 - 10.0), 2.0, &s_7239, f64::NAN);
        self.f_rect_941(((x_7234 - 4) as f64), (y_7235 - 9.0), 4.0, 3.0, &self.f_R_956(&Arr::of(vec![232.0, 184.0, 120.0]), 0.6), f64::NAN);
        self.f_hl_943_0(((x_7234 - 4) as f64), (y_7235 - 9.0), 4.0, &self.f_R_956(&Arr::of(vec![255.0, 240.0, 204.0]), 0.6), f64::NAN);
        if (self.g_cv_6413.get() > 0.4) {
            self.f_hl_943_0(((x_7234 - 4) as f64), (y_7235 - 10.0), 4.0, &Arr::of(vec![251.0, 253.0, 255.0]), f64::NAN);
            self.f_hl_943_0(((x_7234 + 6) as f64), (y_7235 - 10.0), 3.0, &Arr::of(vec![251.0, 253.0, 255.0]), f64::NAN);
            self.f_hl_943_0(((x_7234 + 8) as f64), (y_7235 - 7.0), 3.0, &Arr::of(vec![251.0, 253.0, 255.0]), f64::NAN);
        }
    }

    fn f_garden_1026(&self, yb_7218: f64) {
        let mut y_7219: f64 = f64::NAN;
        let mut i_7220: i64 = 0;
        let mut x_7221: i64 = 0;
        let mut h_7222: f64 = f64::NAN;
        let mut le_7223: i64 = 0;
        let mut b_7224: f64 = f64::NAN;
        let mut c_7225: i64 = 0;
        let mut gn_7226: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7227: Arr<f64> = <Arr<f64>>::u();
        let mut g3_7228: Arr<f64> = <Arr<f64>>::u();
        let mut st_7229: Arr<f64> = <Arr<f64>>::u();
        let mut o_7230: f64 = f64::NAN;
        let mut m_7231: Ta<u8> = <Ta<u8>>::u();
        let mut j_7232: i64 = 0;
        let mut wt_7233: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10309: i64 = 0;
        let mut i_3_10310: i64 = 0;
        let mut i_4_10311: i64 = 0;
        let mut i_5_10312: i64 = 0;
        let mut i_6_10313: i64 = 0;
        let mut i_7_10314: i64 = 0;
        let mut x_3_10316: f64 = f64::NAN;
        let mut x_4_10317: i64 = 0;
        let mut x_5_10318: f64 = f64::NAN;
        let mut x_6_10319: i64 = 0;
        let mut h_3_10321: f64 = f64::NAN;
        let mut h_4_10322: f64 = f64::NAN;
        let mut j_3_10324: f64 = f64::NAN;
        let mut j_4_10325: i64 = 0;
        let mut j_5_10326: f64 = f64::NAN;
        let mut j_6_10327: i64 = 0;
        let mut le_3_10329: i64 = 0;
        let mut le_4_10330: i64 = 0;
        let mut o_3_10332: R<S25> = <R<S25>>::u();
        y_7219 = (35.0 + yb_7218);
        b_7224 = ((1.4 * self.g_WD_6406.get()) * self.f_gust_958_1(60));
        gn_7226 = self.f_R_956(&Arr::of(vec![88.0, 180.0, 104.0]), 0.35);
        g2_7227 = self.f_R_956(&Arr::of(vec![60.0, 148.0, 104.0]), 0.35);
        g3_7228 = self.f_R_956(&Arr::of(vec![140.0, 212.0, 108.0]), 0.35);
        st_7229 = self.f_R_956(&Arr::of(vec![240.0, 208.0, 160.0]), 0.4);
        wt_7233 = self.f_R_956(&Arr::of(vec![255.0, 250.0, 240.0]), 0.4);
        i_7220 = 0;;
        'l1: while (i_7220 < 4) {
            x_7221 = (44 + (i_7220 * 3));;
            h_7222 = vg(&([8.0, 10.0, 9.0, 7.0]), i_7220);;
            self.f_vl_944_1((x_7221 as f64), ((y_7219 - 2.0) - h_7222), h_7222, &st_7229, f64::NAN);
            j_7232 = 1;;
            'l2: while ((j_7232 as f64) < h_7222) {
                le_7223 = i64f(m::round(((((-b_7224) * (j_7232 as f64)) / h_7222) + (0.4 * m::sin((((self.g_t_6393.get() * 1.3) + (i_7220 as f64)) + (j_7232 as f64)))))));;
                o_7230 = self.f_hsh_938_0(((i_7220 * 7) + (j_7232 * 3)));;
                self.f_hl_943_0((((x_7221 + le_7223) - (if (o_7230 > 0.35) { 1 } else { 0 })) as f64), ((y_7219 - 2.0) - (j_7232 as f64)), ((if (o_7230 > 0.7) { 3 } else { 2 }) as f64), &(if (o_7230 > 0.66) { g3_7228.clone() } else { (if (o_7230 > 0.3) { gn_7226.clone() } else { g2_7227.clone() }) }), f64::NAN);
                j_7232 = j_7232 + 1;
            }
            i_7220 = i_7220 + 1;
        }
        i_2_10309 = 0;;
        'l3: while (i_2_10309 < 6) {
            x_3_10316 = vg(&([43.0, 46.0, 49.0, 52.0, 45.0, 51.0]), i_2_10309);;
            j_3_10324 = vg(&([30.0, 28.0, 31.0, 30.0, 32.0, 27.0]), i_2_10309);;
            if ((self.g_cv_6413.get() < 0.5) || ((i32i(i_2_10309) & i32i(1)) != 0)) {
                self.f_rect_941((x_3_10316 - (i64f(m::round((b_7224 * 0.5))) as f64)), (j_3_10324 + yb_7218), 2.0, 2.0, &self.f_R_956(&(if (i_2_10309 == 3) { Arr::of(vec![255.0, 192.0, 64.0]) } else { Arr::of(vec![244.0, 76.0, 64.0]) }), 0.4), f64::NAN);
            }
            i_2_10309 = i_2_10309 + 1;
        }
        self.f_rect_941(42.0, (y_7219 - 2.0), 13.0, 3.0, &self.f_R_956(&Arr::of(vec![200.0, 120.0, 80.0]), 0.4), f64::NAN);
        self.f_hl_943_0(42.0, (y_7219 - 2.0), 13.0, &self.f_R_956(&Arr::of(vec![240.0, 168.0, 112.0]), 0.4), f64::NAN);
        self.f_vl_944_0(46.0, (y_7219 - 1.0), 2, &self.f_R_956(&Arr::of(vec![160.0, 92.0, 80.0]), 0.4), f64::NAN);
        self.f_vl_944_0(50.0, (y_7219 - 1.0), 2, &self.f_R_956(&Arr::of(vec![160.0, 92.0, 80.0]), 0.4), f64::NAN);
        i_3_10310 = 0;;
        'l4: while (i_3_10310 < 4) {
            h_3_10321 = vg(&([8.0, 10.0, 9.0, 7.0]), i_3_10310);;
            x_4_10317 = (43 + (i_3_10310 * 3));;
            if (self.g_cv_6413.get() > 0.25) {
                self.f_hl_943_0((x_4_10317 as f64), ((y_7219 - 2.0) - h_3_10321), 3.0, &wt_7233, f64::NAN);
                if (self.g_cv_6413.get() > 0.6) {
                    self.f_hl_943_0(((x_4_10317 - 1) as f64), ((y_7219 - 1.0) - h_3_10321), 4.0, &wt_7233, f64::NAN);
                    self.f_hl_943_0(((x_4_10317 + (i32i(i_3_10310) & i32i(1))) as f64), ((y_7219 + 2.0) - h_3_10321), 2.0, &wt_7233, f64::NAN);
                }
            } else {
                if (self.g_slu_6414.get() > 0.4) {
                    self.f_hl_943_0((x_4_10317 as f64), ((y_7219 - 2.0) - h_3_10321), 2.0, &self.f_R_956(&Arr::of(vec![216.0, 228.0, 236.0]), 0.3), f64::NAN);
                }
            }
            i_3_10310 = i_3_10310 + 1;
        }
        if (self.g_cv_6413.get() > 0.3) {
            self.f_hl_943_0(42.0, (y_7219 - 3.0), 13.0, &wt_7233, f64::NAN);
        }
        self.f_rect_941(70.0, (y_7219 - 8.0), 3.0, 9.0, &self.f_R_956(&Arr::of(vec![100.0, 112.0, 156.0]), 0.5), f64::NAN);
        self.f_vl_944_0(70.0, (y_7219 - 8.0), 9, &self.f_R_956(&Arr::of(vec![140.0, 156.0, 196.0]), 0.5), f64::NAN);
        self.f_hl_943_0(69.0, (y_7219 - 9.0), 5.0, &self.f_R_956(&Arr::of(vec![140.0, 156.0, 196.0]), 0.5), f64::NAN);
        self.f_hl_943_0(70.0, (y_7219 - 3.0), 3.0, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.5), f64::NAN);
        o_3_10332 = self.g_LEM_6511.get();;
        m_7231 = o_3_10332.m_.get();;
        j_4_10325 = 0;;
        'l5: while ((j_4_10325 as f64) < o_3_10332.h_.get()) {
            le_3_10329 = i64f(m::round((((-b_7224) * (1.0 - ((j_4_10325 as f64) / o_3_10332.h_.get()))) + (0.35 * m::sin(((self.g_t_6393.get() * 1.1) + ((j_4_10325 as f64) * 0.3)))))));;
            i_4_10311 = 0;;
            'l6: while ((i_4_10311 as f64) < o_3_10332.w_.get()) {
                if ({ let a_ = m_7231.getif((((j_4_10325 as f64) * o_3_10332.w_.get()) + (i_4_10311 as f64))); c_7225 = a_; a_ } != 0) {
                    self.f_px_942_2(((74 + i_4_10311) + (if (c_7225 == 4) { 0 } else { le_3_10329 })), ((y_7219 - 17.0) + (j_4_10325 as f64)), &(if ((self.g_cv_6413.get() > 0.15) && ((self.f_snowy_1025(&o_3_10332, i_4_10311, j_4_10325) as f64) < (1.0 + (self.g_cv_6413.get() * 2.4)))) { wt_7233.clone() } else { (if (c_7225 == 1) { g3_7228.clone() } else { (if (c_7225 == 2) { gn_7226.clone() } else { (if (c_7225 == 3) { g2_7227.clone() } else { self.f_R_956(&Arr::of(vec![160.0, 124.0, 116.0]), 0.3) }) }) }) }), f64::NAN);
                }
                i_4_10311 = i_4_10311 + 1;
            }
            j_4_10325 = j_4_10325 + 1;
        }
        i_5_10312 = 0;;
        'l7: while (i_5_10312 < 6) {
            x_5_10318 = vg(&([76.0, 81.0, 78.0, 84.0, 74.0, 82.0]), i_5_10312);;
            j_5_10326 = vg(&([21.0, 20.0, 25.0, 24.0, 26.0, 27.0]), i_5_10312);;
            if ((self.g_cv_6413.get() < 0.5) || (i_5_10312 > 2)) {
                self.f_rect_941((x_5_10318 - (i64f(m::round((b_7224 * 0.7))) as f64)), (j_5_10326 + yb_7218), 2.0, 2.0, &self.f_R_956(&Arr::of(vec![255.0, 224.0, 64.0]), 0.4), f64::NAN);
            }
            i_5_10312 = i_5_10312 + 1;
        }
        self.f_rect_941(77.0, (y_7219 - 4.0), 7.0, 5.0, &self.f_R_956(&Arr::of(vec![80.0, 144.0, 208.0]), 0.4), f64::NAN);
        self.f_hl_943_0(76.0, (y_7219 - 4.0), 9.0, &wt_7233, f64::NAN);
        self.f_hl_943_0(77.0, (y_7219 - 2.0), 7.0, &wt_7233, f64::NAN);
        if (self.g_cv_6413.get() > 0.3) {
            self.f_hl_943_0(76.0, (y_7219 - 5.0), 9.0, &wt_7233, f64::NAN);
        } else {
            if (self.g_slu_6414.get() > 0.4) {
                i_6_10313 = 0;;
                'l8: while (i_6_10313 < 5) {
                    self.f_px_942_2((76 + (i_6_10313 * 2)), ((y_7219 - 16.0) + ((if ((i_6_10313 == 0) || (i_6_10313 == 4)) { 2 } else { 0 }) as f64)), &self.f_R_956(&Arr::of(vec![228.0, 238.0, 244.0]), 0.3), f64::NAN);
                    i_6_10313 = i_6_10313 + 1;
                }
                self.f_hl_943_0(77.0, (y_7219 - 5.0), 6.0, &self.f_R_956(&Arr::of(vec![216.0, 228.0, 236.0]), 0.3), f64::NAN);
            }
        }
        x_6_10319 = 35;;
        h_4_10322 = ((self.f_sheer_1019_1(35) as f64) + yb_7218);;
        i_7_10314 = 0;;
        'l9: while (i_7_10314 < 6) {
            j_6_10327 = (2 + i64f(m::round((self.f_hsh_938_1(((i_7_10314 as f64) * 3.3)) * 2.0))));;
            le_4_10330 = i64f(m::round(((-b_7224) * 0.7)));;
            self.f_vl_944_0((((x_6_10319 - 1) + i_7_10314) as f64), ((h_4_10322 - 3.0) - (j_6_10327 as f64)), j_6_10327, &(if ((i32i(i_7_10314) & i32i(1)) != 0) { gn_7226.clone() } else { g3_7228.clone() }), f64::NAN);
            if (i_7_10314 != 2) {
                self.f_rect_941(((((x_6_10319 - 1) + i_7_10314) + le_4_10330) as f64), ((h_4_10322 - 4.0) - (j_6_10327 as f64)), ((1 + (i32i(i_7_10314) & i32i(1))) as f64), ((1 + (i32i(i_7_10314) & i32i(1))) as f64), &(if (self.g_cv_6413.get() > 0.5) { wt_7233.clone() } else { self.f_R_956(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 112.0, 164.0]), Arr::of(vec![255.0, 216.0, 80.0]), Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 136.0, 88.0]), Arr::of(vec![208.0, 148.0, 248.0]), Arr::of(vec![255.0, 112.0, 164.0])])).get(i_7_10314), 0.6) }), f64::NAN);
            }
            i_7_10314 = i_7_10314 + 1;
        }
        self.f_rect_941(((x_6_10319 - 1) as f64), (h_4_10322 - 3.0), 6.0, 4.0, &self.f_R_956(&Arr::of(vec![200.0, 120.0, 80.0]), 0.7), f64::NAN);
        self.f_hl_943_0(((x_6_10319 - 1) as f64), (h_4_10322 - 3.0), 6.0, &self.f_R_956(&Arr::of(vec![240.0, 168.0, 112.0]), 0.7), f64::NAN);
        self.f_bike_1027(90, y_7219, yb_7218);
    }

    fn f_spr_950_1(&self, rows_6619: &Arr<Sym>, pal_6620: &R<S33>, x_6621: i64, y_6622: f64, flip_6623: bool) {
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut r_6626: Sym = Sym(0);
        let mut n_6627: i64 = 0;
        let mut q_6628: Arr<f64> = <Arr<f64>>::u();
        j_6625 = 0;;
        'l1: while (j_6625 < rows_6619.len()) {
            r_6626 = rows_6619.get(j_6625);;
            n_6627 = self.st.len(r_6626);;
            i_6624 = 0;;
            'l2: while (i_6624 < n_6627) {
                if ({ let a_ = pal_6620.dg(self.st.char_at(r_6626, ((if flip_6623 { ((n_6627 - 1) - i_6624) } else { i_6624 }) as f64))); q_6628 = a_.clone(); a_ }).some() {
                    self.f_px_942_2((x_6621 + i_6624), (y_6622 + (j_6625 as f64)), &q_6628, f64::NAN);
                }
                i_6624 = i_6624 + 1;
            }
            j_6625 = j_6625 + 1;
        }
    }

    fn f_cat_1030(&self, yb_7259: f64) {
        let mut k_7260: R<S20> = <R<S20>>::u();
        let mut L_7261: f64 = f64::NAN;
        let mut p_7262: R<S33> = <R<S33>>::u();
        let mut y_7263: f64 = f64::NAN;
        let mut r_7264: Arr<Sym> = <Arr<Sym>>::u();
        let mut r_3_10350: Arr<Sym> = <Arr<Sym>>::u();
        let mut r_4_10351: Arr<Sym> = <Arr<Sym>>::u();
        k_7260 = self.g_S_6392.r().ct_.get();
        L_7261 = 0.5;
        p_7262 = { let t0: Arr<f64> = self.f_R_956(&Arr::of(vec![248.0, 152.0, 64.0]), L_7261); let t1: Arr<f64> = self.f_R_956(&Arr::of(vec![208.0, 104.0, 48.0]), L_7261); let t2: Arr<f64> = self.f_R_956(&Arr::of(vec![255.0, 240.0, 220.0]), L_7261); let t3: Arr<f64> = self.f_R_956(&(if (k_7260.m_.get() == Sym(158)) { Arr::of(vec![168.0, 80.0, 40.0]) } else { Arr::of(vec![64.0, 88.0, 56.0]) }), L_7261); R::new(S33 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };
        y_7263 = (35.0 + yb_7259);
        if (k_7260.m_.get() == Sym(139)) {
            self.g_clip_6.x0_.set(107.0);;
            self.g_clip_6.x1_.set(118.0);;
            if (k_7260.t_.get() > 1.2) {
                r_7264 = self.g_CATP_6516.curl_.get();;
                self.f_spr_950_1(&r_7264, &p_7262, 107, ((28.0 + yb_7259) + (i64f(m::round(((1.0 - self.f_sm_948(((k_7260.t_.get() - 1.2) / 1.5))) * 7.0))) as f64)), false);
            }
            self.g_clip_6.x0_.set(0.0);;
            self.g_clip_6.x1_.set(128.0);;
            return;
        }
        if (k_7260.m_.get() == Sym(158)) {
            r_3_10350 = self.g_CATP_6516.curl_.get();;
            self.f_spr_950_1(&r_3_10350, &p_7262, 58, (y_7263 - 5.0), false);
            if (m::sin((self.g_t_6393.get() * 1.4)) > 0.1) {
                self.f_hl_943_0(63.0, (y_7263 - 6.0), 3.0, &p_7262.d[0].get(), f64::NAN);
            }
            if (m::sin((self.g_t_6393.get() * 0.7)) > 0.86) {
                self.f_px_942_2(59, (y_7263 - 4.0), &p_7262.d[0].get(), f64::NAN);
            }
            return;
        }
        if (k_7260.m_.get() == Sym(157)) {
            r_4_10351 = self.g_CATP_6516.sit_.get();;
            self.f_spr_950_1(&r_4_10351, &p_7262, 59, (y_7263 - 8.0), false);
            if (m::sin((self.g_t_6393.get() * 0.9)) > 0.5) {
                self.f_px_942_2(68, (y_7263 - 2.0), &p_7262.d[1].get(), f64::NAN);
            }
            return;
        }
        if (k_7260.m_.get() == Sym(159)) {
            self.f_spr_950_1(&self.g_CATP_6516.up_.get(), &p_7262, (i64f(m::round(k_7260.x_.get())) - 5), (y_7263 - 5.0), (k_7260.d_.get() > 0.0));
            return;
        }
        self.g_clip_6.x1_.set(102.0);;
        self.f_spr_950_1(&(if ((i32i((i32f((k_7260.x_.get() * 0.45)) | i32i(0))) & i32i(1)) != 0) { self.g_CATP_6516.w0_.get() } else { self.g_CATP_6516.w1_.get() }), &p_7262, (i64f(m::round(k_7260.x_.get())) - 5), (y_7263 - 6.0), (k_7260.d_.get() > 0.0));
        self.g_clip_6.x1_.set(128.0);;
    }

    fn f_buoy_1023(&self, x_7206: i64, y_7207: f64) {
        let mut a_7208: Arr<f64> = <Arr<f64>>::u();
        let mut b_7209: Arr<f64> = <Arr<f64>>::u();
        a_7208 = self.f_R_956(&Arr::of(vec![248.0, 112.0, 76.0]), 0.8);
        b_7209 = self.f_R_956(&Arr::of(vec![255.0, 250.0, 240.0]), 0.8);
        self.f_hl_943_0(((x_7206 - 1) as f64), (y_7207 - 3.0), 3.0, &a_7208, f64::NAN);
        self.f_hl_943_0(((x_7206 - 1) as f64), (y_7207 + 3.0), 3.0, &a_7208, f64::NAN);
        self.f_vl_944_0(((x_7206 - 3) as f64), (y_7207 - 1.0), 3, &a_7208, f64::NAN);
        self.f_vl_944_0(((x_7206 + 3) as f64), (y_7207 - 1.0), 3, &a_7208, f64::NAN);
        self.f_px_942_2((x_7206 - 2), (y_7207 - 2.0), &b_7209, f64::NAN);
        self.f_px_942_2((x_7206 + 2), (y_7207 - 2.0), &b_7209, f64::NAN);
        self.f_px_942_2((x_7206 - 2), (y_7207 + 2.0), &b_7209, f64::NAN);
        self.f_px_942_2((x_7206 + 2), (y_7207 + 2.0), &b_7209, f64::NAN);
        self.f_hl_943_0(((x_7206 - 1) as f64), (y_7207 - 2.0), 3.0, &a_7208, f64::NAN);
        self.f_hl_943_0(((x_7206 - 1) as f64), (y_7207 + 2.0), 3.0, &a_7208, f64::NAN);
        self.f_vl_944_0(((x_7206 - 2) as f64), (y_7207 - 1.0), 3, &a_7208, f64::NAN);
        self.f_vl_944_0(((x_7206 + 2) as f64), (y_7207 - 1.0), 3, &a_7208, f64::NAN);
    }

    fn f_wheelhouse_1022(&self, yb_7193: f64, lit_7194: f64) {
        let mut i_7195: i64 = 0;
        let mut x_7196: i64 = 0;
        let mut w_7198: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7199: Arr<f64> = <Arr<f64>>::u();
        let mut cr_7200: Arr<f64> = <Arr<f64>>::u();
        let mut y_7201: f64 = f64::NAN;
        let mut g1_7202: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7203: Arr<f64> = <Arr<f64>>::u();
        let mut l1_7204: Arr<f64> = <Arr<f64>>::u();
        let mut l2_7205: Arr<f64> = <Arr<f64>>::u();
        let mut g1_2_10306: Arr<f64> = <Arr<f64>>::u();
        let mut g2_2_10307: Arr<f64> = <Arr<f64>>::u();
        w_7198 = self.f_R_956(&Arr::of(vec![232.0, 168.0, 96.0]), 0.8);
        w2_7199 = self.f_R_956(&Arr::of(vec![200.0, 128.0, 80.0]), 0.8);
        cr_7200 = self.f_R_956(&Arr::of(vec![255.0, 240.0, 204.0]), 0.8);
        y_7201 = (25.0 + yb_7193);
        g1_7202 = self.f_R_956(&Arr::of(vec![184.0, 228.0, 240.0]), 0.2);
        g2_7203 = self.f_R_956(&Arr::of(vec![140.0, 196.0, 220.0]), 0.2);
        l1_7204 = self.f_C_1(&Arr::of(vec![255.0, 228.0, 156.0]));
        l2_7205 = self.f_C_1(&Arr::of(vec![255.0, 200.0, 104.0]));
        g1_2_10306 = self.f_mix_939(&g1_7202, &l1_7204, lit_7194);;
        g2_2_10307 = self.f_mix_939(&g2_7203, &l2_7205, lit_7194);;
        self.f_rect_941(101.0, y_7201, 19.0, 21.0, &w_7198, f64::NAN);
        x_7196 = 104;;
        'l1: while (x_7196 < 119) {
            self.f_vl_944_0((x_7196 as f64), (y_7201 + 11.0), 10, &w2_7199, f64::NAN);
            x_7196 = (x_7196 + 4);;
        }
        self.f_hl_943_0(101.0, (y_7201 + 10.0), 19.0, &cr_7200, f64::NAN);
        self.f_hl_943_0(101.0, (y_7201 + 20.0), 19.0, &w2_7199, f64::NAN);
        self.f_vl_944_0(119.0, y_7201, 20, &w2_7199, f64::NAN);
        self.f_rect_941(103.0, (y_7201 + 2.0), 15.0, 7.0, &g1_2_10306, f64::NAN);
        self.f_rect_941(103.0, (y_7201 + 6.0), 15.0, 3.0, &g2_2_10307, f64::NAN);
        if (lit_7194 < 0.5) {
            i_7195 = 0;;
            'l2: while (i_7195 < 4) {
                self.f_px_942_6((105 + i_7195), ((y_7201 + 5.0) - (i_7195 as f64)), [255.0, 255.0, 255.0], (0.7 * (1.0 - lit_7194)));
                self.f_px_942_6((113 + i_7195), ((y_7201 + 6.0) - (i_7195 as f64)), [255.0, 255.0, 255.0], (0.7 * (1.0 - lit_7194)));
                i_7195 = i_7195 + 1;
            }
        }
        if (lit_7194 > 0.2) {
            self.f_rect_941(110.0, (y_7201 + 2.0), 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), lit_7194);
            self.f_glow_947_1(111.0, (y_7201 + 5.0), 16, &Arr::of(vec![255.0, 156.0, 64.0]), (0.26 * lit_7194));
        }
        if (self.g_S_6392.r().ct_.r().m_.get() == Sym(139)) {
            self.f_cat_1030(yb_7193);
        }
        self.f_vl_944_0(106.0, (y_7201 + 2.0), 7, &w_7198, f64::NAN);
        self.f_vl_944_0(102.0, (y_7201 + 1.0), 9, &cr_7200, f64::NAN);
        self.f_vl_944_0(118.0, (y_7201 + 1.0), 9, &cr_7200, f64::NAN);
        self.f_hl_943_0(102.0, (y_7201 + 1.0), 17.0, &cr_7200, f64::NAN);
        self.f_hl_943_0(99.0, (y_7201 - 1.0), 23.0, &self.f_R_956(&Arr::of(vec![216.0, 80.0, 76.0]), 0.7), f64::NAN);
        self.f_hl_943_0(99.0, (y_7201 - 2.0), 23.0, &cr_7200, f64::NAN);
        self.f_hl_943_0(101.0, (y_7201 - 3.0), 19.0, &cr_7200, f64::NAN);
        self.f_buoy_1023(110, (y_7201 + 15.0));
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0(101.0, y_7201, 20, &self.g_RIM_6409.get(), (0.6 * self.g_RIA_6410.get()));
            self.f_hl_943_0(99.0, (y_7201 - 2.0), 10.0, &self.g_RIM_6409.get(), (0.6 * self.g_RIA_6410.get()));
        }
        self.f_hl_943_0(120.0, (39.0 + yb_7193), 5.0, &cr_7200, f64::NAN);
        self.f_vl_944_0(124.0, (39.0 + yb_7193), 5, &cr_7200, f64::NAN);
        self.f_vl_944_0(121.0, (36.0 + yb_7193), 7, &w2_7199, f64::NAN);
    }

    fn f_cover_1029(&self, yb_7252: f64) {
        let mut x_7253: i64 = 0;
        let mut q_7254: i64 = 0;
        let mut w_7255: Arr<f64> = <Arr<f64>>::u();
        let mut y_7256: f64 = f64::NAN;
        let mut a_7257: f64 = f64::NAN;
        let mut i_7258: i64 = 0;
        let mut x_2_10339: i64 = 0;
        let mut x_4_10341: i64 = 0;
        let mut x_5_10342: i64 = 0;
        let mut x_6_10343: i64 = 0;
        let mut x_7_10344: i64 = 0;
        let mut x_8_10345: i64 = 0;
        let mut q_3_10347: i64 = 0;
        w_7255 = self.f_R_956(&Arr::of(vec![251.0, 253.0, 255.0]), 0.5);
        y_7256 = (36.0 + yb_7252);
        if (self.g_cv_6413.get() > 0.05) {
            x_7253 = 40;;
            'l1: while (x_7253 < 103) {
                'c1: {
                    if ((self.g_S_6392.r().ct_.r().m_.get() != Sym(139)) && (m::abs(((x_7253 as f64) - self.g_S_6392.r().ct_.r().x_.get())) < 6.0)) {
                        break 'c1;
                    }
                    q_7254 = i64f(m::round((self.g_cv_6413.get() * (0.9 + (1.4 * self.f_n1_949_0(((x_7253 as f64) / 7.0), 12))))));;
                    if (q_7254 > 0) {
                        self.f_vl_944_0((x_7253 as f64), ((y_7256 - (q_7254 as f64)) + 1.0), q_7254, &w_7255, f64::NAN);
                    }
                }
                x_7253 = x_7253 + 1;
            }
            if (self.g_cv_6413.get() > 0.4) {
                self.f_hl_943_0(99.0, (21.0 + yb_7252), 23.0, &w_7255, f64::NAN);
                self.f_hl_943_0(101.0, (20.0 + yb_7252), 18.0, &w_7255, f64::NAN);
                self.f_hl_943_0(69.0, (25.0 + yb_7252), 5.0, &w_7255, f64::NAN);
                self.f_hl_943_0(120.0, (38.0 + yb_7252), 5.0, &w_7255, f64::NAN);
            }
            x_2_10339 = 24;;
            'l2: while (x_2_10339 < 40) {
                if (self.f_n1_949_0(((x_2_10339 as f64) / 5.0), 15) < self.g_cv_6413.get()) {
                    self.f_px_942_2(x_2_10339, ((self.f_sheer_1019_1(x_2_10339) as f64) + yb_7252), &w_7255, f64::NAN);
                }
                x_2_10339 = x_2_10339 + 1;
            }
        }
        if (self.g_slu_6414.get() > 0.05) {
            x_4_10341 = 41;;
            'l3: while (x_4_10341 < 102) {
                if (self.g_slu_6414.get() > self.f_n1_949_0(((x_4_10341 as f64) / 4.0), 23)) {
                    self.f_px_942_5((x_4_10341 as f64), y_7256, &self.f_R_956(&Arr::of(vec![220.0, 232.0, 240.0]), 0.4), f64::NAN);
                }
                if ((x_4_10341 % 3) == 0) {
                    q_3_10347 = i64f(m::round((self.g_slu_6414.get() * (1.0 + (3.2 * self.f_hsh_938_1(((x_4_10341 as f64) * 1.7)))))));;
                    if (q_3_10347 > 0) {
                        self.f_vl_944_0((x_4_10341 as f64), (y_7256 + 2.0), q_3_10347, &self.f_R_956(&Arr::of(vec![236.0, 248.0, 255.0]), 0.3), f64::NAN);
                    }
                }
                x_4_10341 = x_4_10341 + 1;
            }
            x_5_10342 = 100;;
            'l4: while (x_5_10342 < 121) {
                self.f_vl_944_0((x_5_10342 as f64), (25.0 + yb_7252), i64f(m::round((self.g_slu_6414.get() * (1.0 + (3.0 * self.f_hsh_938_1((x_5_10342 as f64))))))), &self.f_R_956(&Arr::of(vec![236.0, 248.0, 255.0]), 0.3), f64::NAN);
                x_5_10342 = (x_5_10342 + 3);;
            }
        }
        if (self.g_S_6392.r().d[11].get() > 0.02) {
            i_7258 = 0;;
            'l5: while (i_7258 < 46) {
                if (self.f_hsh_938_1(((i_7258 as f64) * 2.7)) < self.g_S_6392.r().d[11].get()) {
                    x_6_10343 = (41 + i64f(m::floor((self.f_hsh_938_1(((i_7258 as f64) * 4.9)) * 60.0))));;
                    if (i_7258 > 34) {
                        self.f_px_942_6((99 + i64f(m::floor((self.f_hsh_938_0(i_7258) * 22.0)))), (22.0 + yb_7252), [255.0, 255.0, 255.0], f64::NAN);
                    } else {
                        self.f_rect_941((x_6_10343 as f64), (y_7256 - ((if (self.f_hsh_938_0(i_7258) > 0.6) { 1 } else { 0 }) as f64)), ((1 + (i32i(i_7258) & i32i(1))) as f64), 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    }
                }
                i_7258 = i_7258 + 1;
            }
        }
        a_7257 = self.g_S_6392.r().d[8].get();;
        if (a_7257 > 0.05) {
            x_7_10344 = 41;;
            'l6: while (x_7_10344 < 102) {
                if (self.f_n1_949_0((((x_7_10344 + 3) as f64) / 6.0), 33) > 0.45) {
                    self.f_px_942_2(x_7_10344, y_7256, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (0.75 * a_7257));
                }
                x_7_10344 = x_7_10344 + 1;
            }
            x_8_10345 = 44;;
            'l7: while (x_8_10345 < 120) {
                if (self.f_n1_949_0(((x_8_10345 as f64) / 8.0), 37) > 0.55) {
                    self.f_px_942_2(x_8_10345, (((self.f_sheer_1019_1(x_8_10345) + 2) as f64) + yb_7252), &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), (0.55 * a_7257));
                }
                x_8_10345 = x_8_10345 + 1;
            }
        }
    }

    fn f_lantern_1024(&self, x_7210: f64, y_7211: f64, on_7212: f64, r_7213: i64) {
        self.f_rect_941((x_7210 - 1.0), y_7211, 3.0, 4.0, &self.f_mix_939(&self.f_R_956(&Arr::of(vec![216.0, 236.0, 236.0]), 0.0), &Arr::of(vec![255.0, 232.0, 144.0]), on_7212), f64::NAN);
        self.f_hl_943_0((x_7210 - 1.0), (y_7211 - 1.0), 3.0, &self.f_R_956(&Arr::of(vec![216.0, 152.0, 64.0]), 0.6), f64::NAN);
        self.f_hl_943_0((x_7210 - 1.0), (y_7211 + 4.0), 3.0, &self.f_R_956(&Arr::of(vec![216.0, 152.0, 64.0]), 0.6), f64::NAN);
        if (on_7212 > 0.05) {
            self.f_glow_947_1(x_7210, (y_7211 + 1.0), r_7213, &Arr::of(vec![255.0, 156.0, 60.0]), (((0.62 * on_7212) * (1.0 - ((0.55 * self.g_D_6389.get()) * self.g_w1_6395.r().d[3].get()))) * (1.0 - ((0.3 * self.g_U_6390.get()) * self.g_w1_6395.r().d[3].get()))));
            self.f_px_942_7(x_7210, (y_7211 + 1.0), [255.0, 255.0, 255.0], on_7212);
        }
    }

    fn f_shadeBoat_1013(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_SNAP_6497 = self.g_SNAP_6497.sl();
        let mut x_7137: i64 = 0;
        let mut y_7138: i64 = 0;
        let mut p_7139: i64 = 0;
        let mut k_7140: f64 = f64::NAN;
        let mut o_7141: f64 = f64::NAN;
        let mut a_7142: f64 = f64::NAN;
        let mut x0_7143: i64 = 0;
        let mut x1_7144: i64 = 0;
        a_7142 = (0.91 - (0.11 * self.f_shy_1012()));
        if ((self.g_S_6392.r().d[34].get() < 16.0) || (self.g_S_6392.r().d[33].get() > 140.0)) {
            return;
        }
        y_7138 = 14;;
        'l1: while (y_7138 < 57) {
            o_7141 = (if (y_7138 > 46) { (5.0 - (((y_7138 - 46) as f64) * 0.5)) } else { (if (y_7138 > 37) { (((46 - y_7138) as f64) * 0.5) } else { (if (y_7138 > 34) { ((4 + ((37 - y_7138) * 3)) as f64) } else { (9.0 + (((34 - y_7138) as f64) * 0.45)) }) }) });;
            x0_7143 = 18.max(i64f(m::round((self.g_S_6392.r().d[33].get() + o_7141))));;
            x1_7144 = 127.min(i64f(m::round((self.g_S_6392.r().d[34].get() + o_7141))));;
            x_7137 = x0_7143;; p_7139 = (((y_7138 * 128) + x0_7143) * 3);;
            'l2: while (x_7137 < x1_7144) {
                'c2: {
                    if (((l_g_fb_5.geti(p_7139) == l_g_SNAP_6497.geti(p_7139)) && (l_g_fb_5.geti((p_7139 + 1)) == l_g_SNAP_6497.geti((p_7139 + 1)))) && (l_g_fb_5.geti((p_7139 + 2)) == l_g_SNAP_6497.geti((p_7139 + 2)))) {
                        break 'c2;
                    }
                    k_7140 = (if (((l_g_fb_5.geti(p_7139) + l_g_fb_5.geti((p_7139 + 1))) > 420) && (self.g_LMP_6401.get() > 0.3)) { 1.0 } else { a_7142 });;
                    { let t0 = p_7139; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * k_7140); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_7139 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * k_7140); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_7139 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (if (k_7140 > 0.99) { 1.0 } else { (k_7140 + 0.04) })); l_g_fb_5.set(t6, t8);  };
                }
                x_7137 = x_7137 + 1; p_7139 = (p_7139 + 3);;
            }
            y_7138 = y_7138 + 1;
        }
    }

    fn f_glow_947_2(&self, cx_6602: f64, cy_6603: f64, r_6604: f64, col_6605: &Arr<f64>, a_6606: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6607: f64 = f64::NAN;
        let mut j_6608: f64 = f64::NAN;
        let mut d_6609: f64 = f64::NAN;
        let mut x_6610: f64 = f64::NAN;
        let mut y_6611: f64 = f64::NAN;
        let mut p_6612: f64 = f64::NAN;
        let mut r2_6613: f64 = f64::NAN;
        let mut cx_2_10036: i64 = 0;
        let mut cy_2_10037: i64 = 0;
        let mut col_2_10038: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10042: f64 = f64::NAN;
        if self.g_GQ_6370.get().some() {
            let _ = self.g_GQ_6370.r().push(R::new(S14 { _0_: Cell::new(cx_6602), _1_: Cell::new(cy_6603), _2_: Cell::new(r_6604), _3_: JC::new(col_6605.clone()), _4_: Cell::new(a_6606) }));
            return;
        }
        if (a_6606 < 0.02) {
            return;
        }
        col_2_10038 = self.f_C_1(&col_6605);;
        cx_2_10036 = i64f(m::round(cx_6602));;
        cy_2_10037 = (i64f(m::round(cy_6603)) + self.g_OY_6375.get());;
        r2_6613 = (r_6604 * r_6604);
        j_6608 = (-r_6604);;
        'l1: while (j_6608 <= r_6604) {
            'c1: {
                y_6611 = ((cy_2_10037 as f64) + j_6608);;
                if ((y_6611 < 0.0) || (y_6611 >= 64.0)) {
                    break 'c1;
                }
                i_6607 = (-r_6604);;
                'l2: while (i_6607 <= r_6604) {
                    'c2: {
                        x_6610 = ((cx_2_10036 as f64) + i_6607);;
                        d_6609 = ((i_6607 * i_6607) + (j_6608 * j_6608));;
                        if (((d_6609 > r2_6613) || (x_6610 < 0.0)) || (x_6610 >= 128.0)) {
                            break 'c2;
                        }
                        d_2_10042 = (a_6606 * (1.0 - (m::sqrt(d_6609) / r_6604)));;
                        p_6612 = (((y_6611 * 128.0) + x_6610) * 3.0);;
                        l_g_fb_5.setf(p_6612, m::min(255.0, ((l_g_fb_5.getif(p_6612) as f64) + (col_2_10038.get(0) * d_2_10042))));;
                        l_g_fb_5.setf((p_6612 + 1.0), m::min(255.0, ((l_g_fb_5.getif((p_6612 + 1.0)) as f64) + (col_2_10038.get(1) * d_2_10042))));;
                        l_g_fb_5.setf((p_6612 + 2.0), m::min(255.0, ((l_g_fb_5.getif((p_6612 + 2.0)) as f64) + (col_2_10038.get(2) * d_2_10042))));;
                    }
                    i_6607 = i_6607 + 1.0;
                }
            }
            j_6608 = j_6608 + 1.0;
        }
    }

    fn f_mirRow_1017(&self, y_7158: i64, sy_7159: f64, so_7160: i64, a_7161: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_SNAP_6497 = self.g_SNAP_6497.sl();
        let mut x_7162: i64 = 0;
        let mut p_7163: i64 = 0;
        let mut q_7164: f64 = f64::NAN;
        x_7162 = 23;;
        'l1: while (x_7162 < 126) {
            'c1: {
                q_7164 = (((sy_7159 * 128.0) + (self.f_clamp_936_2((x_7162 + so_7160), 0, 127) as f64)) * 3.0);;
                if (((l_g_fb_5.getif(q_7164) == l_g_SNAP_6497.getif(q_7164)) && (l_g_fb_5.getif((q_7164 + 1.0)) == l_g_SNAP_6497.getif((q_7164 + 1.0)))) && (l_g_fb_5.getif((q_7164 + 2.0)) == l_g_SNAP_6497.getif((q_7164 + 2.0)))) {
                    break 'c1;
                }
                p_7163 = (((y_7158 * 128) + x_7162) * 3);;
                { let t0 = p_7163; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((((l_g_fb_5.getif(q_7164) as f64) * 0.92) - (l_g_fb_5.geti(p_7163) as f64)) * a_7161)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7163 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((((l_g_fb_5.getif((q_7164 + 1.0)) as f64) * 0.94) - (l_g_fb_5.geti((p_7163 + 1)) as f64)) * a_7161)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7163 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.getif((q_7164 + 2.0)) - l_g_fb_5.geti((p_7163 + 2))) as f64) * a_7161)); l_g_fb_5.set(t6, t8);  };
            }
            x_7162 = x_7162 + 1;
        }
    }

    fn f_mirrorBoat_1016(&self) {
        let mut y_7155: i64 = 0;
        let mut so_7156: i64 = 0;
        let mut r_7157: f64 = f64::NAN;
        r_7157 = self.f_clamp_936_0(((self.g_chop_6416.get() + (self.g_pr_6396.r().d[1].get() * 0.4)) + (self.g_pr_6396.r().d[0].get() * 0.2)), 0, 1);
        y_7155 = 56;;
        'l1: while (y_7155 < 64) {
            so_7156 = i64f(m::round((m::sin((((y_7155 as f64) * 1.3) + (self.g_t_6393.get() * 1.7))) * (0.45 + (r_7157 * 1.6)))));;
            self.f_mirRow_1017(y_7155, (((111 - y_7155) as f64) + self.g_BY_6412.get()), so_7156, (((0.74 - (((y_7155 - 56) as f64) * 0.045)) * (1.0 - (0.4 * r_7157))) * ((1.0 - (0.35 * self.g_fld_6415.get())) - (0.3 * self.g_slu_6414.get()))));
            y_7155 = y_7155 + 1;
        }
    }

    fn f_wake_1015(&self) {
        let mut a_7147: f64 = f64::NAN;
        let mut x_7148: f64 = f64::NAN;
        let mut y_7149: f64 = f64::NAN;
        let mut q_7150: i64 = 0;
        let mut i_7151: i64 = 0;
        let mut c_7152: Arr<f64> = <Arr<f64>>::u();
        let mut d_7153: Arr<f64> = <Arr<f64>>::u();
        let mut ph_7154: f64 = f64::NAN;
        let mut q_2_10272: f64 = f64::NAN;
        let mut q_3_10273: f64 = f64::NAN;
        let mut q_4_10274: f64 = f64::NAN;
        let mut i_2_10275: f64 = f64::NAN;
        let mut i_3_10276: i64 = 0;
        let mut x_3_10278: i64 = 0;
        let mut y_3_10280: f64 = f64::NAN;
        a_7147 = self.f_clamp_936_3((self.g_S_6392.r().d[5].get() / 7.0), 0, 1.5);
        c_7152 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        d_7153 = self.f_mix_939(&self.g_WQ_6400.get(), &Arr::of(vec![28.0, 44.0, 92.0]), 0.25);
        ph_7154 = (self.g_S_6392.r().d[4].get() * 2.0);
        if (a_7147 < 0.05) {
            return;
        }
        q_7150 = i64f(m::round((1.6 * m::min(1.4, a_7147))));;
        self.f_hl_943_0(((27 - q_7150) as f64), 55.0, ((6 + q_7150) as f64), &c_7152, m::min(1.0, a_7147));
        self.f_hl_943_0(((25 - q_7150) as f64), 56.0, ((12 + (q_7150 * 2)) as f64), &c_7152, m::min(1.0, (a_7147 * 0.9)));
        self.f_hl_943_0(27.0, 57.0, ((8 + q_7150) as f64), &c_7152, (0.5 * m::min(1.0, a_7147)));
        if (a_7147 > 0.9) {
            self.f_hl_943_0(26.0, 54.0, 4.0, &c_7152, f64::NAN);
        }
        i_7151 = 0;;
        'l1: while (i_7151 < 3) {
            q_2_10272 = (((self.g_S_6392.r().d[4].get() * 0.12) + ((i_7151 as f64) / 3.0)) % 1.0);;
            x_7148 = (24.0 - (q_2_10272 * 17.0));;
            y_7149 = (57.0 + (q_2_10272 * 1.5));;
            self.f_hl_943_0((i64f(m::round(x_7148)) as f64), (i64f(m::round(y_7149)) as f64), 5.0, &c_7152, ((0.5 * m::min(1.0, a_7147)) * (1.0 - q_2_10272)));
            self.f_hl_943_0((i64f(m::round((x_7148 + 3.0))) as f64), (i64f(m::round((54.0 - (q_2_10272 * 7.0)))) as f64), 4.0, &c_7152, ((0.45 * m::min(1.0, a_7147)) * (1.0 - q_2_10272)));
            i_7151 = i_7151 + 1;
        }
        x_3_10278 = 32;;
        'l2: while (x_3_10278 < (128 + 4)) {
            y_3_10280 = ((57.4 + (((x_3_10278 - 32) as f64) * 0.055)) + (0.6 * m::sin((((x_3_10278 as f64) - ph_7154) * 0.24))));;
            q_3_10273 = (0.5 + (0.5 * m::sin((((x_3_10278 as f64) - ph_7154) * 0.31))));;
            i_2_10275 = (m::min(1.0, a_7147) * (1.0 - (((x_3_10278 - 32) as f64) / 140.0)));;
            self.f_vl_944_0((x_3_10278 as f64), (i64f(m::round(y_3_10280)) as f64), 1, &c_7152, (i_2_10275 * (0.35 + (0.5 * q_3_10273))));
            self.f_vl_944_0((x_3_10278 as f64), ((i64f(m::round(y_3_10280)) + 1) as f64), 1, &d_7153, (i_2_10275 * 0.5));
            if (((x_3_10278 > 36) && (x_3_10278 < 120)) && ((m::sin((((x_3_10278 as f64) - ph_7154) * 0.5)) + m::sin((((x_3_10278 as f64) - ph_7154) * 0.23))) > 0.7)) {
                self.f_px_942_3((x_3_10278 as f64), 56, &c_7152, (0.75 * m::min(1.0, a_7147)));
            }
            x_3_10278 = x_3_10278 + 1;
        }
        i_3_10276 = 0;;
        'l3: while (i_3_10276 < 9) {
            q_4_10274 = (((self.g_t_6393.get() * 1.1) + ((i_3_10276 as f64) / 9.0)) % 1.0);;
            self.f_rect_941((120.0 + (q_4_10274 * 10.0)), ((53 + ((i_3_10276 * 5) % 5)) as f64), ((2 + (i32i(i_3_10276) & i32i(1))) as f64), 1.0, &c_7152, (m::min(1.0, a_7147) * (1.0 - (q_4_10274 * 0.6))));
            i_3_10276 = i_3_10276 + 1;
        }
    }

    fn f_pads_1001(&self) {
        let mut k_7037: i64 = 0;
        let mut i_7038: f64 = f64::NAN;
        let mut x_7039: i64 = 0;
        let mut y_7040: i64 = 0;
        let mut X_7041: i64 = 0;
        let mut w_7042: i64 = 0;
        let mut z_7043: f64 = f64::NAN;
        let mut c_7044: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7045: Arr<f64> = <Arr<f64>>::u();
        let mut b_7046: f64 = f64::NAN;
        z_7043 = (self.f_clamp_936_0((((1.0 - self.g_cv_6413.get()) - self.g_fld_6415.get()) - self.g_slu_6414.get()), 0, 1) * (1.0 - (self.g_chop_6416.get() * 0.6)));
        c_7044 = self.f_A_954(&Arr::of(vec![108.0, 188.0, 124.0]));
        c2_7045 = self.f_A_954(&Arr::of(vec![160.0, 220.0, 136.0]));
        b_7046 = (self.g_S_6392.r().d[1].get() * 2.4);
        if (z_7043 < 0.1) {
            return;
        }
        k_7037 = i64f(m::floor(((b_7046 - 12.0) / 9.0)));;
        'l1: while (((k_7037 * 9) as f64) < ((b_7046 + 128.0) + 8.0)) {
            'c1: {
                X_7041 = (((k_7037 % 960) + 960) % 960);;
                if (self.f_n1_949_0(((X_7041 as f64) / 11.0), 71) < 0.62) {
                    break 'c1;
                }
                i_7038 = self.f_hsh_938_1(((X_7041 as f64) * 3.1));;
                x_7039 = i64f(m::round(((((k_7037 * 9) as f64) - b_7046) + (i_7038 * 6.0))));;
                y_7040 = (60 + i64f(m::floor((self.f_hsh_938_1(((X_7041 as f64) * 5.7)) * 4.0))));;
                w_7042 = i64f(m::round(((3.0 + (i_7038 * 5.0)) * z_7043)));;
                if (w_7042 < 2) {
                    break 'c1;
                }
                self.f_hl_943_0((x_7039 as f64), (y_7040 as f64), (w_7042 as f64), &c2_7045, f64::NAN);
                if (w_7042 > 4) {
                    self.f_hl_943_0(((x_7039 + 1) as f64), ((y_7040 + 1) as f64), ((w_7042 - 2) as f64), &c_7044, f64::NAN);
                }
            }
            k_7037 = k_7037 + 1;
        }
    }

    fn f_gleam_1018(&self, x_7165: f64, w_7166: i64, col_7167: &Arr<f64>, a_7168: f64) {
        let mut y_7169: i64 = 0;
        let mut k_7170: f64 = f64::NAN;
        if (a_7168 < 0.04) {
            return;
        }
        y_7169 = 57;;
        'l1: while (y_7169 < 64) {
            k_7170 = m::sin((((self.g_t_6393.get() * 1.4) + ((y_7169 as f64) * 2.5)) + x_7165));;
            self.f_hl_943_0((i64f(m::round(((x_7165 - ((w_7166 as f64) / 2.0)) + (k_7170 * (0.6 + self.g_chop_6416.get()))))) as f64), (y_7169 as f64), ((w_7166 + (if (k_7170 > 0.3) { 1 } else { 0 })) as f64), &col_7167, (a_7168 * (1.0 - (((y_7169 - 57) as f64) * 0.1))));
            y_7169 = y_7169 + 1;
        }
    }

    fn f_line_946_2(&self, x0_6589: i64, y0_6590: i64, x1_6591: i64, y1_6592: i64, c_6593: &Arr<f64>, a_6594: f64) {
        let mut dx_6595: i64 = 0;
        let mut dy_6596: i64 = 0;
        let mut sx_6597: i64 = 0;
        let mut sy_6598: i64 = 0;
        let mut e_6599: i64 = 0;
        let mut n_6600: i64 = 0;
        let mut q_6601: i64 = 0;
        let mut x0_2_10031: i64 = 0;
        let mut y0_2_10032: i64 = 0;
        let mut x1_2_10033: i64 = 0;
        let mut y1_2_10034: i64 = 0;
        x0_2_10031 = x0_6589;;
        y0_2_10032 = y0_6590;;
        x1_2_10033 = x1_6591;;
        y1_2_10034 = y1_6592;;
        dx_6595 = (x1_2_10033 - x0_2_10031).abs();
        dy_6596 = (-((y1_2_10034 - y0_2_10032).abs()));
        sx_6597 = (if (x0_2_10031 < x1_2_10033) { 1 } else { (-1) });
        sy_6598 = (if (y0_2_10032 < y1_2_10034) { 1 } else { (-1) });
        e_6599 = (dx_6595 + dy_6596);
        n_6600 = 0;
        'l1: loop {
            self.f_px_942_1(x0_2_10031, y0_2_10032, &c_6593, a_6594);
            if (((x0_2_10031 == x1_2_10033) && (y0_2_10032 == y1_2_10034)) || ({ let o_ = n_6600; n_6600 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6601 = (2 * e_6599);;
            if (q_6601 >= dy_6596) {
                e_6599 = (e_6599 + dy_6596);;
                x0_2_10031 = (x0_2_10031 + sx_6597);;
            }
            if (q_6601 <= dx_6595) {
                e_6599 = (e_6599 + dx_6595);;
                y0_2_10032 = (y0_2_10032 + sy_6598);;
            }
        }
    }

    fn f_flotsam_1038(&self) {
        let mut i_7300: i64 = 0;
        let mut f_7301: f64 = f64::NAN;
        let mut x_7302: i64 = 0;
        let mut y_7303: i64 = 0;
        let mut c_7304: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7305: Arr<f64> = <Arr<f64>>::u();
        let mut u_7306: i64 = 0;
        let mut c_2_10364: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_10365: Arr<f64> = <Arr<f64>>::u();
        y_7303 = 60;
        i_7300 = 0;;
        'l1: while (i_7300 < 3) {
            'c1: {
                f_7301 = self.g_S_6392.r().fo_.r().get(i_7300);;
                if ((f_7301 < -24.0) || (f_7301 > ((128 + 20) as f64))) {
                    break 'c1;
                }
                x_7302 = i64f(m::round(f_7301));;
                u_7306 = ((y_7303 + i64f(m::round((m::sin(((self.g_t_6393.get() * 1.4) + ((i_7300 * 2) as f64))) * 0.8)))) - (i32i(i_7300) & i32i(1)));;
                if (i_7300 == 0) {
                    c_7304 = self.f_R_956(&Arr::of(vec![240.0, 168.0, 104.0]), 0.4);;
                    c2_7305 = self.f_R_956(&Arr::of(vec![200.0, 124.0, 96.0]), 0.4);;
                    self.f_rect_941(((x_7302 - 5) as f64), ((u_7306 - 3) as f64), 11.0, 4.0, &c_7304, f64::NAN);
                    self.f_vl_944_0(((x_7302 - 3) as f64), ((u_7306 - 3) as f64), 4, &c2_7305, f64::NAN);
                    self.f_vl_944_0(((x_7302 + 3) as f64), ((u_7306 - 3) as f64), 4, &c2_7305, f64::NAN);
                    self.f_hl_943_0(((x_7302 - 4) as f64), ((u_7306 - 4) as f64), 9.0, &c_7304, f64::NAN);
                } else {
                    if (i_7300 == 1) {
                        c_2_10364 = self.f_R_956(&Arr::of(vec![168.0, 124.0, 132.0]), 0.4);;
                        self.f_hl_943_0(((x_7302 - 9) as f64), (u_7306 as f64), 19.0, &c_2_10364, f64::NAN);
                        self.f_hl_943_0(((x_7302 - 7) as f64), ((u_7306 - 1) as f64), 14.0, &self.f_R_956(&Arr::of(vec![200.0, 152.0, 144.0]), 0.4), f64::NAN);
                        self.f_line_946_2((x_7302 - 3), (u_7306 - 1), (x_7302 - 7), (u_7306 - 5), &c_2_10364, f64::NAN);
                        self.f_line_946_2((x_7302 + 3), (u_7306 - 1), (x_7302 + 6), (u_7306 - 4), &c_2_10364, f64::NAN);
                        self.f_rect_941(((x_7302 - 9) as f64), ((u_7306 - 6) as f64), 4.0, 2.0, &self.f_R_956(&Arr::of(vec![124.0, 196.0, 120.0]), 0.4), f64::NAN);
                        self.f_rect_941(((x_7302 + 5) as f64), ((u_7306 - 5) as f64), 3.0, 2.0, &self.f_R_956(&Arr::of(vec![124.0, 196.0, 120.0]), 0.4), f64::NAN);
                    } else {
                        c_3_10365 = self.f_R_956(&Arr::of(vec![228.0, 208.0, 200.0]), 0.4);;
                        self.f_hl_943_0(((x_7302 - 8) as f64), ((u_7306 - 1) as f64), 17.0, &c_3_10365, f64::NAN);
                        self.f_hl_943_0(((x_7302 - 6) as f64), (u_7306 as f64), 17.0, &self.f_R_956(&Arr::of(vec![192.0, 164.0, 164.0]), 0.4), f64::NAN);
                    }
                }
                self.f_hl_943_0(((x_7302 - 8) as f64), ((u_7306 + 1) as f64), 17.0, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.5);
            }
            i_7300 = i_7300 + 1;
        }
    }

    fn f_leaves_1039(&self) {
        let mut a_7307: f64 = f64::NAN;
        let mut i_7308: i64 = 0;
        let mut q_7309: f64 = f64::NAN;
        let mut n_7310: i64 = 0;
        let mut x_7311: f64 = f64::NAN;
        let mut y_7312: f64 = f64::NAN;
        let mut c_7313: Arr<f64> = <Arr<f64>>::u();
        a_7307 = (self.g_w1_6395.r().d[8].get() + (self.g_w1_6395.r().d[0].get() * 0.6));
        if (a_7307 < 0.1) {
            return;
        }
        i_7308 = 0;;
        'l1: while ((i_7308 as f64) < (12.0 * a_7307)) {
            q_7309 = ((self.g_t_6393.get() * (0.24 + (0.08 * self.f_hsh_938_0(i_7308)))) + self.f_hsh_938_1(((i_7308 as f64) * 3.7)));;
            n_7310 = i64f(m::floor(q_7309));;
            q_7309 = (q_7309 - (n_7310 as f64));;
            x_7311 = (134.0 - (q_7309 * 150.0));;
            y_7312 = ((12.0 + (self.f_hsh_938_1((((i_7308 as f64) * 5.1) + (n_7310 as f64))) * 30.0)) + (m::sin(((q_7309 * 9.0) + (i_7308 as f64))) * 4.0));;
            c_7313 = self.f_A_954(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 184.0, 208.0]), Arr::of(vec![168.0, 220.0, 120.0]), Arr::of(vec![255.0, 224.0, 140.0])])).get((i_7308 % 3)));;
            self.f_px_942_5(x_7311, y_7312, &c_7313, f64::NAN);
            self.f_px_942_5((x_7311 + 1.0), (y_7312 + ((i32i((i32f((q_7309 * 14.0)) | i32i(0))) & i32i(1)) as f64)), &c_7313, f64::NAN);
            i_7308 = i_7308 + 1;
        }
    }

    fn f_burst_1040(&self) {
        let mut a_7314: f64 = f64::NAN;
        let mut p_7315: f64 = f64::NAN;
        let mut q_7316: f64 = f64::NAN;
        let mut i_7317: i64 = 0;
        let mut j_7318: i64 = 0;
        let mut h_7319: f64 = f64::NAN;
        let mut x_7320: f64 = f64::NAN;
        let mut w_7321: f64 = f64::NAN;
        let mut n_7322: i64 = 0;
        let mut c_7323: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7324: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10373: f64 = f64::NAN;
        let mut i_3_10375: i64 = 0;
        let mut h_3_10377: i64 = 0;
        let mut x_3_10381: i64 = 0;
        let mut x_4_10382: f64 = f64::NAN;
        a_7314 = m::max(self.g_w1_6395.r().d[0].get(), (self.g_w1_6395.r().d[8].get() * 0.42));
        c_7323 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7324 = self.f_mix_939(&c_7323, &self.g_WQ_6400.get(), 0.4);
        if ((a_7314 < 0.2) || (self.g_chop_6416.get() < 0.2)) {
            return;
        }
        p_7315 = (self.g_t_6393.get() / 3.3);;
        n_7322 = i64f(m::floor(p_7315));;
        p_7315 = (p_7315 - (n_7322 as f64));;
        q_7316 = (p_7315 / 0.5);;
        if (q_7316 < 1.0) {
            i_7317 = 0;;
            'l1: while (i_7317 < 9) {
                h_7319 = (((a_7314 * (Arr::<f64>::of(vec![7.0, 13.0, 18.0, 24.0, 20.0, 25.0, 17.0, 12.0, 7.0])).get(i_7317)) * (0.8 + (0.3 * self.f_hsh_938_0(((i_7317 * 3) + n_7322))))) * m::pow(m::sin((q_7316 * 3.141592653589793)), 0.8));;
                w_7321 = (((i_7317 as f64) - 3.6) * (0.2 + (0.42 * q_7316)));;
                j_7318 = 0;;
                'l2: while ((j_7318 as f64) < h_7319) {
                    'c2: {
                        x_7320 = (((25.0 + ((i_7317 as f64) * 1.6)) + ((w_7321 * (j_7318 as f64)) / 5.0)) + (if (q_7316 > 0.5) { (((q_7316 - 0.5) * (j_7318 as f64)) * 0.3) } else { 0.0 }));;
                        if (((j_7318 as f64) > (h_7319 * 0.4)) && (self.f_hsh_938_0((((i_7317 * 7) + j_7318) + n_7322)) < 0.4)) {
                            break 'c2;
                        }
                        self.f_rect_941(x_7320, (((56 - j_7318) as f64) + (if (q_7316 > 0.5) { (((q_7316 - 0.5) * (j_7318 as f64)) * 0.5) } else { 0.0 })), ((if ((j_7318 as f64) < (h_7319 * 0.3)) { 3 } else { (if ((j_7318 as f64) < (h_7319 * 0.65)) { 2 } else { 1 }) }) as f64), 1.0, &(if (((j_7318 as f64) > (h_7319 * 0.4)) || (i_7317 < 4)) { c_7323.clone() } else { c2_7324.clone() }), f64::NAN);
                    }
                    j_7318 = j_7318 + 1;
                }
                i_7317 = i_7317 + 1;
            }
        }
        if (((p_7315 > 0.2) && (p_7315 < 0.75)) && (self.g_w1_6395.r().d[0].get() > 0.4)) {
            q_2_10373 = ((p_7315 - 0.2) / 0.55);;
            x_3_10381 = 26;;
            'l3: while (x_3_10381 < 41) {
                if (self.f_n1_949_0((((x_3_10381 as f64) / 2.4) - (q_2_10373 * 6.0)), 5) > (0.35 + (q_2_10373 * 0.4))) {
                    self.f_px_942_2(x_3_10381, ((self.f_sheer_1019_1(x_3_10381) as f64) + self.g_BY_6412.get()), &c_7323, f64::NAN);
                }
                x_3_10381 = x_3_10381 + 1;
            }
            i_3_10375 = 0;;
            'l4: while (i_3_10375 < 4) {
                x_4_10382 = vg(&([27.0, 33.0, 39.0, 44.0]), i_3_10375);;
                h_3_10377 = i64f(m::round(((6.0 * m::sin((q_2_10373 * 3.141592653589793))) * (0.6 + (0.4 * self.f_hsh_938_0(i_3_10375))))));;
                self.f_vl_944_0(x_4_10382, (((self.f_sheer_1019_0(x_4_10382) as f64) + self.g_BY_6412.get()) + 1.0), h_3_10377, &c_7323, 0.8);
                i_3_10375 = i_3_10375 + 1;
            }
        }
    }

    fn f_pier_1010(&self, b_7119: [f64; 3]) {
        let mut d_7120: f64 = f64::NAN;
        let mut w_7121: f64 = f64::NAN;
        let mut p_7122: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_7123: f64 = f64::NAN;
        let mut x0_7124: i64 = 0;
        let mut x1_7125: i64 = 0;
        let mut y_7126: i64 = 0;
        let mut k_7127: i64 = 0;
        let mut c1_7128: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7129: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7130: Arr<f64> = <Arr<f64>>::u();
        let mut c0_7131: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10261: i64 = 0;
        let mut y_3_10262: i64 = 0;
        let mut k_3_10264: i64 = 0;
        d_7120 = self.f_bridgeAt_1007(b_7119);
        w_7121 = b_7119[1];
        if ((d_7120 > 30.0) || (d_7120 < -50.0)) {
            return;
        }
        p_7122 = self.g_STONE_6487.getf(b_7119[2]);;
        c0_7131 = self.f_B_1006(&(if (self.g_cv_6413.get() > 0.4) { Arr::of(vec![246.0, 250.0, 255.0]) } else { p_7122.get(0) }));;
        c1_7128 = self.f_B_1006(&p_7122.get(1));;
        c2_7129 = self.f_B_1006(&p_7122.get(2));;
        c3_7130 = self.f_B_1006(&p_7122.get(3));;
        x_7123 = (64.0 + ((d_7120 + (w_7121 / 2.0)) / 0.36));;
        x0_7124 = i64f(m::round((x_7123 - 6.0)));;
        x1_7125 = (x0_7124 + 12);;
        if ((x1_7125 < (-8)) || (x0_7124 > (128 + 8))) {
            return;
        }
        y_7126 = 10;;
        'l1: while (y_7126 < 17) {
            k_7127 = i64f(m::round(((((w_7121 / 0.36) / 2.0) - 6.0) * m::pow((((16 - y_7126) as f64) / 6.0), 1.6))));;
            self.f_hl_943_0(((x0_7124 - k_7127) as f64), (y_7126 as f64), ((12 + (k_7127 * 2)) as f64), &c3_7130, f64::NAN);
            self.f_hl_943_0(((x0_7124 - k_7127) as f64), (y_7126 as f64), 3.0, &c1_7128, f64::NAN);
            y_7126 = y_7126 + 1;
        }
        self.f_rect_941((x0_7124 as f64), 16.0, 12.0, 48.0, &c2_7129, f64::NAN);
        self.f_rect_941((x0_7124 as f64), 16.0, 3.0, 48.0, &c1_7128, f64::NAN);
        self.f_rect_941(((x0_7124 + 9) as f64), 16.0, 3.0, 48.0, &c3_7130, f64::NAN);
        if (self.g_RIA_6410.get() > 0.1) {
            self.f_vl_944_0((x0_7124 as f64), 16.0, 40, &self.g_RIM_6409.get(), (0.6 * self.g_RIA_6410.get()));
        }
        y_2_10261 = 21;;
        'l2: while (y_2_10261 < 57) {
            self.f_hl_943_0(((x0_7124 + 3) as f64), (y_2_10261 as f64), 6.0, &self.f_mix_939(&c2_7129, &c3_7130, 0.45), f64::NAN);
            y_2_10261 = (y_2_10261 + 6);;
        }
        y_3_10262 = 56;;
        'l3: while (y_3_10262 < 64) {
            k_3_10264 = 3.min((y_3_10262 - 55));;
            self.f_hl_943_0(((x0_7124 - k_3_10264) as f64), (y_3_10262 as f64), ((12 + (k_3_10264 * 2)) as f64), &(if (y_3_10262 == 56) { c0_7131.clone() } else { c2_7129.clone() }), f64::NAN);
            self.f_hl_943_0(((x0_7124 - k_3_10264) as f64), (y_3_10262 as f64), 3.0, &(if (y_3_10262 == 56) { c0_7131.clone() } else { c1_7128.clone() }), f64::NAN);
            y_3_10262 = y_3_10262 + 1;
        }
        self.f_hl_943_0(((x0_7124 - 6) as f64), 63.0, 24.0, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.8);
        self.f_hl_943_0(((x0_7124 - 8) as f64), 62.0, 5.0, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.6);
        self.f_hl_943_0(((x0_7124 + 15) as f64), 62.0, 6.0, &self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.6);
    }

    fn f_dry_1014(&self, x_7145: f64, y_7146: f64) -> bool {
        return (((x_7145 > self.g_S_6392.r().d[33].get()) && (x_7145 < self.g_S_6392.r().d[34].get())) && (y_7146 > 12.0));
    }

    fn f_spouts_1042(&self, a_7336: f64, c_7337: &Arr<f64>) {
        let mut i_7338: i64 = 0;
        let mut j_7339: i64 = 0;
        let mut q_7340: f64 = f64::NAN;
        let mut x_7341: f64 = f64::NAN;
        let mut i_2_10423: i64 = 0;
        let mut x_3_10425: f64 = f64::NAN;
        let mut j_3_10427: i64 = 0;
        let mut q_3_10429: f64 = f64::NAN;
        let mut q_4_10430: f64 = f64::NAN;
        i_7338 = 0;;
        'l1: while (i_7338 < 6) {
            x_7341 = vg(&([43.0, 53.0, 64.0, 75.0, 86.0, 97.0]), i_7338);;
            self.f_hl_943_0((x_7341 - 1.0), (38.0 + self.g_BY_6412.get()), 3.0, &self.f_R_956(&Arr::of(vec![255.0, 208.0, 96.0]), 0.5), f64::NAN);
            j_7339 = 0;;
            'l2: while (j_7339 < 5) {
                q_7340 = ((((self.g_t_6393.get() * 1.5) + ((i_7338 as f64) * 0.37)) + ((j_7339 as f64) / 5.0)) % 1.0);;
                if (self.f_hsh_938_1(((i_7338 as f64) * 1.3)) < (a_7336 + 0.2)) {
                    self.f_rect_941((x_7341 + (q_7340 * 2.0)), ((39.0 + self.g_BY_6412.get()) + ((q_7340 * q_7340) * 17.0)), ((if (q_7340 > 0.6) { 1 } else { 2 }) as f64), ((2 + (i32i(j_7339) & i32i(1))) as f64), &c_7337, 0.85);
                }
                j_7339 = j_7339 + 1;
            }
            if (a_7336 > 0.5) {
                q_3_10429 = (((self.g_t_6393.get() * 2.0) + ((i_7338 as f64) * 0.3)) % 1.0);;
                self.f_hl_943_0(((x_7341 + 1.0) - (q_3_10429 * 3.0)), 56.0, (2.0 + (q_3_10429 * 5.0)), &c_7337, (0.8 * (1.0 - q_3_10429)));
            }
            i_7338 = i_7338 + 1;
        }
        i_2_10423 = 0;;
        'l3: while (i_2_10423 < 3) {
            x_3_10425 = vg(&([100.0, 109.0, 120.0]), i_2_10423);;
            j_3_10427 = 0;;
            'l4: while (j_3_10427 < 3) {
                q_4_10430 = ((((self.g_t_6393.get() * 1.6) + ((i_2_10423 as f64) * 0.3)) + ((j_3_10427 as f64) / 3.0)) % 1.0);;
                self.f_rect_941(x_3_10425, ((25.0 + self.g_BY_6412.get()) + ((q_4_10430 * q_4_10430) * 19.0)), 1.0, 2.0, &c_7337, (0.7 * a_7336));
                j_3_10427 = j_3_10427 + 1;
            }
            i_2_10423 = i_2_10423 + 1;
        }
    }

    fn f_falling_1041(&self) {
        let mut i_7325: i64 = 0;
        let mut q_7326: f64 = f64::NAN;
        let mut n_7327: i64 = 0;
        let mut x_7328: f64 = f64::NAN;
        let mut y_7329: f64 = f64::NAN;
        let mut a_7330: f64 = f64::NAN;
        let mut c_7331: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7332: Arr<f64> = <Arr<f64>>::u();
        let mut j_7333: i64 = 0;
        let mut sf_7334: f64 = f64::NAN;
        let mut v_7335: f64 = f64::NAN;
        let mut a_2_10383: f64 = f64::NAN;
        let mut a_3_10384: f64 = f64::NAN;
        let mut a_4_10385: f64 = f64::NAN;
        let mut a_5_10386: f64 = f64::NAN;
        let mut a_6_10387: f64 = f64::NAN;
        let mut a_7_10388: f64 = f64::NAN;
        let mut i_2_10389: i64 = 0;
        let mut i_3_10390: i64 = 0;
        let mut i_4_10391: i64 = 0;
        let mut i_5_10392: i64 = 0;
        let mut i_6_10393: i64 = 0;
        let mut i_7_10394: i64 = 0;
        let mut q_3_10396: f64 = f64::NAN;
        let mut q_4_10397: f64 = f64::NAN;
        let mut q_5_10398: f64 = f64::NAN;
        let mut q_6_10399: f64 = f64::NAN;
        let mut q_7_10400: f64 = f64::NAN;
        let mut q_8_10401: f64 = f64::NAN;
        let mut q_9_10402: f64 = f64::NAN;
        let mut n_3_10404: i64 = 0;
        let mut n_4_10405: i64 = 0;
        let mut n_5_10406: i64 = 0;
        let mut n_6_10407: i64 = 0;
        let mut n_7_10408: i64 = 0;
        let mut x_3_10410: f64 = f64::NAN;
        let mut x_4_10411: f64 = f64::NAN;
        let mut x_5_10412: f64 = f64::NAN;
        let mut x_6_10413: f64 = f64::NAN;
        let mut x_7_10414: f64 = f64::NAN;
        let mut j_3_10416: i64 = 0;
        let mut j_4_10417: f64 = f64::NAN;
        let mut j_5_10418: f64 = f64::NAN;
        let mut y_3_10420: f64 = f64::NAN;
        c_7331 = self.f_mix_939(&self.g_SK_6397.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7332 = self.f_mix_939(&self.g_SK_6397.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        a_7330 = self.g_pr_6396.r().d[0].get();;
        i_7325 = 0;;
        'l1: while ((i_7325 as f64) < (44.0 * a_7330)) {
            'c1: {
                q_7326 = ((self.g_t_6393.get() * 1.05) + self.f_hsh_938_1(((i_7325 as f64) * 3.1)));;
                n_7327 = i64f(m::floor(q_7326));;
                q_7326 = (q_7326 - (n_7327 as f64));;
                x_7328 = ((self.f_hsh_938_1((((i_7325 as f64) * 5.3) + ((n_7327 as f64) * 1.7))) * 142.0) - (q_7326 * 14.0));;
                if self.f_dry_1014(x_7328, (q_7326 * 66.0)) {
                    break 'c1;
                }
                j_7333 = 0;;
                'l2: while (j_7333 < 5) {
                    self.f_px_942_5((x_7328 + ((j_7333 as f64) * 0.25)), ((q_7326 * 66.0) - (j_7333 as f64)), &(if ((i32i(i_7325) & i32i(1)) != 0) { c_7331.clone() } else { c2_7332.clone() }), (0.6 - ((j_7333 as f64) * 0.08)));
                    j_7333 = j_7333 + 1;
                }
            }
            i_7325 = i_7325 + 1;
        }
        a_2_10383 = self.g_pr_6396.r().d[3].get();;
        i_2_10389 = 0;;
        'l3: while ((i_2_10389 as f64) < (52.0 * a_2_10383)) {
            q_3_10396 = ((self.g_t_6393.get() * 1.6) + self.f_hsh_938_1(((i_2_10389 as f64) * 3.1)));;
            n_3_10404 = i64f(m::floor(q_3_10396));;
            q_3_10396 = (q_3_10396 - (n_3_10404 as f64));;
            x_3_10410 = ((self.f_hsh_938_1((((i_2_10389 as f64) * 5.3) + ((n_3_10404 as f64) * 1.7))) * 200.0) - (q_3_10396 * 66.0));;
            j_3_10416 = 0;;
            'l4: while (j_3_10416 < 6) {
                self.f_px_942_5((x_3_10410 + ((j_3_10416 as f64) * 1.05)), ((q_3_10396 * 66.0) - (j_3_10416 as f64)), &(if ((i32i(i_2_10389) & i32i(1)) != 0) { c_7331.clone() } else { c2_7332.clone() }), (0.62 - ((j_3_10416 as f64) * 0.08)));
                j_3_10416 = j_3_10416 + 1;
            }
            i_2_10389 = i_2_10389 + 1;
        }
        a_3_10384 = self.g_pr_6396.r().d[1].get();;
        i_3_10390 = 0;;
        'l5: while ((i_3_10390 as f64) < (64.0 * a_3_10384)) {
            q_4_10397 = ((self.g_t_6393.get() * 1.55) + self.f_hsh_938_1(((i_3_10390 as f64) * 3.1)));;
            n_4_10405 = i64f(m::floor(q_4_10397));;
            q_4_10397 = (q_4_10397 - (n_4_10405 as f64));;
            x_4_10411 = (self.f_hsh_938_1((((i_3_10390 as f64) * 5.3) + ((n_4_10405 as f64) * 1.7))) * 128.0);;
            if !self.f_dry_1014(x_4_10411, (q_4_10397 * 74.0)) {
                self.f_vl_944_0(x_4_10411, ((q_4_10397 * 74.0) - 10.0), 9, &(if ((i32i(i_3_10390) & i32i(1)) != 0) { c_7331.clone() } else { c2_7332.clone() }), 0.5);
            }
            i_3_10390 = i_3_10390 + 1;
        }
        if (a_3_10384 > 0.05) {
            self.f_spouts_1042(a_3_10384, &c_7331);
        }
        a_4_10385 = self.g_pr_6396.r().d[4].get();;
        i_4_10391 = 0;;
        'l6: while ((i_4_10391 as f64) < (44.0 * a_4_10385)) {
            'c6: {
                q_5_10398 = ((self.g_t_6393.get() * (if ((i32i(i_4_10391) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_1(((i_4_10391 as f64) * 3.7)));;
                n_5_10406 = i64f(m::floor(q_5_10398));;
                q_5_10398 = (q_5_10398 - (n_5_10406 as f64));;
                x_5_10412 = ((self.f_hsh_938_1((((i_4_10391 as f64) * 5.9) + ((n_5_10406 as f64) * 1.3))) * 148.0) - (q_5_10398 * 22.0));;
                y_7329 = (q_5_10398 * 62.0);;
                if self.f_dry_1014(x_5_10412, y_7329) {
                    break 'c6;
                }
                if ((i32i(i_4_10391) & i32i(1)) != 0) {
                    self.f_px_942_5(x_5_10412, y_7329, &c_7331, 0.7);
                    self.f_px_942_5(x_5_10412, (y_7329 - 1.0), &c_7331, 0.6);
                    self.f_px_942_5((x_5_10412 + 1.0), (y_7329 - 2.0), &c_7331, 0.5);
                } else {
                    self.f_rect_941(x_5_10412, y_7329, 2.0, 2.0, &Arr::of(vec![244.0, 248.0, 255.0]), 0.9);
                }
            }
            i_4_10391 = i_4_10391 + 1;
        }
        a_5_10386 = (m::max((self.g_slu_6414.get() * 0.8), (self.g_pr_6396.r().d[0].get() * 0.7)) * (1.0 - self.g_pr_6396.r().d[1].get()));;
        if (a_5_10386 > 0.05) {
            i_5_10392 = 0;;
            'l7: while (i_5_10392 < 8) {
                q_6_10399 = (((self.g_t_6393.get() * (0.7 + (0.3 * self.f_hsh_938_0(i_5_10392)))) + ((i_5_10392 as f64) * 0.29)) % 1.0);;
                if (self.f_hsh_938_1(((i_5_10392 as f64) * 2.2)) < a_5_10386) {
                    self.f_rect_941(((42 + (i_5_10392 * 8)) as f64), ((38.0 + self.g_BY_6412.get()) + ((q_6_10399 * q_6_10399) * 17.0)), 1.0, 2.0, &Arr::of(vec![238.0, 248.0, 255.0]), 0.85);
                }
                i_5_10392 = i_5_10392 + 1;
            }
        }
        a_6_10387 = self.g_pr_6396.r().d[5].get();;
        i_6_10393 = 0;;
        'l8: while ((i_6_10393 as f64) < (58.0 * a_6_10387)) {
            q_7_10400 = (self.f_hsh_938_1(((i_6_10393 as f64) * 3.9)) + (self.g_t_6393.get() * (0.1 + (0.07 * self.f_hsh_938_0((i_6_10393 * 2))))));;
            n_6_10407 = i64f(m::floor(q_7_10400));;
            q_7_10400 = (q_7_10400 - (n_6_10407 as f64));;
            x_6_10413 = ((((((self.f_hsh_938_1((((i_6_10393 as f64) * 9.7) + (n_6_10407 as f64))) * 128.0) + (m::sin(((self.g_t_6393.get() * 0.7) + (i_6_10393 as f64))) * 3.0)) + (q_7_10400 * 14.0)) % 128.0) + 128.0) % 128.0);;
            if !self.f_dry_1014(x_6_10413, (q_7_10400 * 63.0)) {
                self.f_rect_941((i64f(m::round(x_6_10413)) as f64), (i64f(m::round((q_7_10400 * 63.0))) as f64), ((if ((i_6_10393 % 3) != 0) { 1 } else { 2 }) as f64), ((if ((i_6_10393 % 3) != 0) { 1 } else { 2 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_6_10393 = i_6_10393 + 1;
        }
        a_7_10388 = self.g_pr_6396.r().d[2].get();;
        i_7_10394 = 0;;
        'l9: while ((i_7_10394 as f64) < (40.0 * a_7_10388)) {
            'c9: {
                q_8_10401 = ((self.g_t_6393.get() * 0.72) + self.f_hsh_938_1(((i_7_10394 as f64) * 4.7)));;
                n_7_10408 = i64f(m::floor(q_8_10401));;
                q_9_10402 = ((q_8_10401 - (n_7_10408 as f64)) / 0.72);;
                x_7_10414 = (self.f_hsh_938_1((((i_7_10394 as f64) * 7.3) + ((n_7_10408 as f64) * 2.1))) * 128.0);;
                sf_7334 = ((if ((x_7_10414 > 98.0) && (x_7_10414 < 122.0)) { 21 } else { (if ((x_7_10414 > 40.0) && (x_7_10414 < 99.0)) { 35 } else { (if ((x_7_10414 > 23.0) && (x_7_10414 < 41.0)) { 43 } else { 0 }) }) }) as f64);;
                v_7335 = (self.f_hsh_938_0((i_7_10394 + (n_7_10408 * 5))) - 0.5);;
                if !tr(sf_7334) {
                    y_3_10420 = ((q_9_10402 * 78.0) - 4.0);;
                    if (y_3_10420 > (44.0 + (self.f_hsh_938_0((i_7_10394 + n_7_10408)) * 16.0))) {
                        break 'c9;
                    }
                } else {
                    sf_7334 = (sf_7334 + self.g_BY_6412.get());;
                    if (q_9_10402 < 0.4) {
                        y_3_10420 = (sf_7334 - ((0.4 - q_9_10402) * 120.0));;
                    } else {
                        if (q_9_10402 < 0.8) {
                            j_4_10417 = ((q_9_10402 - 0.4) / 0.4);;
                            y_3_10420 = (sf_7334 - (m::sin((j_4_10417 * 3.141592653589793)) * 8.0));;
                            x_7_10414 = (x_7_10414 + ((v_7335 * 14.0) * j_4_10417));;
                        } else {
                            if (q_9_10402 < 1.05) {
                                j_5_10418 = ((q_9_10402 - 0.8) / 0.25);;
                                y_3_10420 = (sf_7334 - (m::sin((j_5_10418 * 3.141592653589793)) * 3.0));;
                                x_7_10414 = (x_7_10414 + (v_7335 * (14.0 + (6.0 * j_5_10418))));;
                            } else {
                                y_3_10420 = (sf_7334 + ((q_9_10402 - 1.05) * 70.0));;
                                x_7_10414 = (x_7_10414 + (v_7335 * 22.0));;
                                if (y_3_10420 > 56.0) {
                                    break 'c9;
                                }
                            }
                        }
                    }
                }
                self.f_rect_941((i64f(m::round(x_7_10414)) as f64), (i64f(m::round(y_3_10420)) as f64), 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_7_10394 = i_7_10394 + 1;
        }
    }

    fn f_shadowBand_1057(&self) {
        let mut q_7384: f64 = f64::NAN;
        let mut i_7385: i64 = 0;
        let mut a_7386: f64 = f64::NAN;
        q_7384 = (156.0 - ((self.g_t_6393.get() * 11.0) % 260.0));
        a_7386 = (self.g_w1_6395.r().d[7].get() * self.g_D_6389.get());
        i_7385 = 0;;
        'l1: while (i_7385 < 74) {
            self.f_vl_944_0(((q_7384 - 90.0) + (i_7385 as f64)), 33.0, (64 - 33), &Arr::of(vec![40.0, 76.0, 140.0]), ((0.26 * a_7386) * self.f_sm_948(((i_7385.min((73 - i_7385)) as f64) / 14.0))));
            i_7385 = i_7385 + 1;
        }
    }

    fn f_paint_1058(&self) {
        let mut i_7387: i64 = 0;
        let mut b_7388: i64 = 0;
        let mut lit_7389: f64 = f64::NAN;
        let mut sw_7390: i64 = 0;
        let mut i_2_10450: i64 = 0;
        let mut i_3_10451: i64 = 0;
        let mut i_4_10452: i64 = 0;
        let mut i_5_10453: i64 = 0;
        let mut b_3_10455: Arr<R<S14>> = <Arr<R<S14>>>::u();
        lit_7389 = self.f_clamp_936_1((self.g_LMP_6401.get() * 1.25), 0.0, 1.0);
        self.f_sky_963();
        self.f_rainbow_965();
        self.f_far_968();
        { let t0 = self.g_S_6392.get(); let t1 = { let t2 = self.g_S_6392.get(); let t3 = -999.0; t2.d[34].set(t3); t3 }; t0.d[33].set(t1); };
        self.f_bank_989();
        if (self.g_S_6392.r().sto_.r().x_.get() < 170.0) {
            self.f_storks_1033();
        }
        self.f_heron_1035();
        self.f_water_994();
        self.f_onWater_999(false);
        self.f_swans_1034();
        self.f_skiff_984(self.f_sxOf_988_0(610), 47.0, &Arr::of(vec![232.0, 108.0, 92.0]), &Arr::of(vec![184.0, 76.0, 92.0]), 1.0);
        self.f_skiff_984(self.f_sxOf_988_0(214), 47.0, &Arr::of(vec![88.0, 168.0, 208.0]), &Arr::of(vec![60.0, 124.0, 168.0]), 2.6);
        self.f_skiff_984(self.f_sxOf_988_0(3330), 47.0, &Arr::of(vec![240.0, 192.0, 80.0]), &Arr::of(vec![192.0, 136.0, 72.0]), 4.0);
        if (self.g_S_6392.r().d[24].get() > -40.0) {
            self.f_stranger_1037();
        }
        self.f_gate_1003();
        i_7387 = 0;;
        'l1: while (i_7387 < 2) {
            self.f_shadeWater_1011(self.g_BRG_6463.get(i_7387));
            i_7387 = i_7387 + 1;
        }
        sw_7390 = (-999);;
        i_2_10450 = 0;;
        'l2: while (i_2_10450 < 2) {
            b_7388 = (self.f_sxOf_988_2(self.g_BRG_6463.at(i_2_10450)[0]) - 64);;
            if ((b_7388 < 66) && (b_7388 > (-80))) {
                self.f_bridge_1008(self.g_BRG_6463.get(i_2_10450));
                sw_7390 = 1;;
            }
            i_2_10450 = i_2_10450 + 1;
        }
        if (sw_7390 < 0) {
            { let t4 = self.g_S_6392.get(); let t5 = { let t6 = self.g_S_6392.get(); let t7 = -999.0; t6.d[34].set(t7); t7 }; t4.d[33].set(t5); };
        }
        self.f_smoke_1032();
        self.g_SNAP_6497.put(&self.g_fb_5, f64::NAN);
        self.g_GQ_6370.set(Arr::<R<S14>>::of(vec![]));;
        self.f_hull_1020(self.g_BY_6412.get());
        self.f_cabin_1021(self.g_BY_6412.get(), lit_7389);
        self.f_bulbs_1028(self.g_BY_6412.get());
        self.f_garden_1026(self.g_BY_6412.get());
        self.f_wheelhouse_1022(self.g_BY_6412.get(), lit_7389);
        self.f_cover_1029(self.g_BY_6412.get());
        if (self.g_S_6392.r().ct_.r().m_.get() != Sym(139)) {
            self.f_cat_1030(self.g_BY_6412.get());
        }
        self.f_lantern_1024(31.0, (28.0 + self.g_BY_6412.get()), self.f_clamp_936_1((self.g_LMP_6401.get() * 1.2), 0.0, 1.0), i64f(m::round((13.0 + (7.0 * self.g_w1_6395.r().d[3].get())))));
        self.f_lantern_1024(121.0, (33.0 + self.g_BY_6412.get()), self.f_clamp_936_1((self.g_LMP_6401.get() * 1.2), 0.0, 1.0), 8);
        self.f_shadeBoat_1013();
        b_3_10455 = self.g_GQ_6370.get();;
        self.g_GQ_6370.set(<Arr<R<S14>>>::u());;
        i_3_10451 = 0;;
        'l3: while (i_3_10451 < b_3_10455.len()) {
            self.f_glow_947_2(b_3_10455.at(i_3_10451)._0_.get(), b_3_10455.at(i_3_10451)._1_.get(), b_3_10455.at(i_3_10451)._2_.get(), &b_3_10455.at(i_3_10451)._3_.get(), b_3_10455.at(i_3_10451)._4_.get());
            i_3_10451 = i_3_10451 + 1;
        }
        self.f_mirrorBoat_1016();
        self.f_wake_1015();
        self.f_pads_1001();
        self.f_onWater_999(true);
        i_4_10452 = 0;;
        'l4: while (i_4_10452 < 5) {
            self.f_gleam_1018(vg(&([47.0, 58.0, 69.0, 80.0, 91.0]), i_4_10452), 3, &Arr::of(vec![255.0, 192.0, 96.0]), ((0.5 * lit_7389) * (0.35 + (0.65 * (self.g_U_6390.get() + self.g_N_6391.get())))));
            i_4_10452 = i_4_10452 + 1;
        }
        self.f_gleam_1018(111.0, 9, &Arr::of(vec![255.0, 184.0, 80.0]), ((0.55 * lit_7389) * (0.35 + (0.65 * (self.g_U_6390.get() + self.g_N_6391.get())))));
        self.f_gleam_1018(30.0, 3, &Arr::of(vec![255.0, 200.0, 104.0]), ((0.5 * lit_7389) * (0.35 + (0.65 * (self.g_U_6390.get() + self.g_N_6391.get())))));
        self.f_flotsam_1038();
        self.f_leaves_1039();
        self.f_burst_1040();
        i_5_10453 = 0;;
        'l5: while (i_5_10453 < 2) {
            self.f_pier_1010(self.g_BRG_6463.get(i_5_10453));
            i_5_10453 = i_5_10453 + 1;
        }
        self.f_falling_1041();
        if ((self.g_w1_6395.r().d[7].get() * self.g_D_6389.get()) > 0.05) {
            self.f_shadowBand_1057();
        }
    }

    fn f_anon_1063(&self, c_7403: &R<S8>, o_7404: &R<S0>) {
        let mut pg_7405: Sym = Sym(0);
        let mut q_7406: R<S11> = <R<S11>>::u();
        let mut hr_7407: f64 = f64::NAN;
        let mut first_7408: bool = false;
        pg_7405 = { let t0 = o_7404.page_.get(); if t0.some() { t0 } else { (if (o_7404.wx_.get() == Sym(136)) { (if (o_7404.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7404.wx_.get() }) } };
        hr_7407 = { let t1 = self.g_HOUR_6385.dg(o_7404.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        first_7408 = !(c_7403.st_.r().jrb3_.get()).some();
        if !self.g_SC_6386.dg(pg_7405).some() {
            pg_7405 = Sym(136);;
        }
        self.g_t_6393.set(c_7403.t_.get());;
        self.g_dt_6394.set(m::min(0.1, { let t2 = c_7403.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        self.g_OY_6375.set(0);;
        self.g_GQ_6370.set(<Arr<R<S14>>>::u());;
        self.g_S_6392.set({ let t3 = c_7403.st_.r().jrb3_.get(); if t3.some() { t3 } else { self.f_setup_1043(&c_7403, pg_7405, hr_7407) } });;
        if (self.g_S_6392.r().pg_.get() != pg_7405) {
            q_7406 = { let t4: f64 = 1.0; let t5: f64 = 1.0; let t6: f64 = 1.0; let t7: f64 = 1.0; R::new(S11 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7)], x: Default::default() }) };;
            if ((tr(q_7406.dg(self.g_S_6392.r().pg_.get())) && (self.g_S_6392.r().d[0].get() > 6.0)) && ((pg_7405 == Sym(136)) || (pg_7405 == Sym(140)))) {
                self.g_S_6392.r().d[14].set(1.0);;
                self.g_S_6392.r().d[15].set(0.0);;
            } else {
                if ((pg_7405 != Sym(136)) && (pg_7405 != Sym(140))) {
                    self.g_S_6392.r().d[14].set(0.0);;
                }
            }
            self.g_S_6392.r().pg_.set(pg_7405);;
            self.g_S_6392.r().d[0].set(0.0);;
        }
        { let t8 = self.g_S_6392.get(); let t9 = t8.d[0].get(); let t10 = (t9 + self.g_dt_6394.get()); t8.d[0].set(t10);  };
        self.f_mood_1045(pg_7405, hr_7407, first_7408);
        self.f_voyage_1055(pg_7405, first_7408);
        self.f_others_1056(pg_7405, hr_7407, first_7408);
        if !first_7408 {
            self.f_catStep_1031((if (self.g_S_6392.r().d[0].get() > 1.5) { { let t11 = self.g_WET_6530.dg(pg_7405); if t11.some() { t11 } else { Sym(139) } } } else { (if (self.g_S_6392.r().ct_.r().m_.get() == Sym(139)) { Sym(139) } else { (if (self.g_S_6392.r().ct_.r().m_.get() == Sym(157)) { Sym(157) } else { (if (self.g_S_6392.r().ct_.r().m_.get() == Sym(158)) { Sym(158) } else { { let t12 = self.g_WET_6530.dg(pg_7405); if t12.some() { t12 } else { Sym(139) } } }) }) }) }));
        }
        self.g_BY_6412.set((1.min(i64f(m::round((((-2.0 * self.g_fld_6415.get()) + (m::sin((self.g_t_6393.get() * (0.9 + (self.g_chop_6416.get() * 0.9)))) * (0.42 + (self.g_chop_6416.get() * 1.1)))) - (if (self.g_chop_6416.get() > 0.4) { 0.5 } else { 0.0 }))))) as f64));;
        self.f_paint_1058();
    }

    fn f___frame_1065(&self, op_7410: f64, t_7411: f64, dt_7412: f64, tod_7413: Sym, wx_7414: Sym, wind_7415: f64, page_7416: Sym, haze_7417: f64, lights_7418: bool, k_7419: f64, tt_7420: f64, p_7421: f64) {
        let mut o_7422: R<S0> = <R<S0>>::u();
        let mut a_7423: R<S1> = <R<S1>>::u();
        let mut q_7424: R<S2> = <R<S2>>::u();
        let mut q_2_10457: R<S2> = <R<S2>>::u();
        let mut q_4_10459: R<S2> = <R<S2>>::u();
        let mut a_2_10460: R<S1> = <R<S1>>::u();
        let mut a_3_10461: R<S1> = <R<S1>>::u();
        let mut a_4_10462: R<S1> = <R<S1>>::u();
        if (op_7410 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jrb3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7422 = R::new(S0 { tod_: Cell::new(tod_7413), wx_: Cell::new(wx_7414), wind_: Cell::new(wind_7415), haze_: Cell::new(haze_7417), lights_: Cell::new(lights_7418), future_: Cell::new(wx_7414), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7416) });
        self.g___c_308.t_.set(t_7411);;
        self.g___c_308.dt_.set(dt_7412);;
        if (op_7410 == 1.0) {
            q_7424 = self.f_evCtx_154(&o_7422, &self.g___c_308);;
            a_7423 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7419)), t0_: Cell::new(t_7411), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7420), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7423.clone());;
            if (a_7423.d_.r().start_.get()).some() {
                self.call0((a_7423.d_.r().start_.get()), &a_7423.clone(), &q_7424.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7423.skip_.get());;
            self.g___dur_311.set(a_7423.dur_.get());;
            if a_7423.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7410 == 2.0) {
            a_2_10460 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10460.clone().some() {
                a_2_10460.tt_.set(tt_7420);;
                a_2_10460.p_.set(p_7421);;
                if (a_2_10460.d_.r().draw_.get()).some() {
                    q_2_10457 = self.f_evCtx_154(&o_7422, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10460.d_.r().draw_.get()), &a_2_10460.clone(), &q_2_10457.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7410 == 3.0) {
            a_3_10461 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10461.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10461.d_.r().end_.get()).some() {
                    q_4_10459 = self.f_evCtx_154(&o_7422, &self.g___c_308);;
                    self.call2((a_3_10461.d_.r().end_.get()), &a_3_10461.clone(), &q_4_10459.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10462 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10462.clone().some() {
            a_4_10462.tt_.set(tt_7420);;
            a_4_10462.p_.set(p_7421);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1063(&self.g___c_308, &o_7422);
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
        let mut x_2_7534: i64 = 0;
        let mut y_2_7535: i64 = 0;
        let mut c_2_7536: Arr<f64> = <Arr<f64>>::u();
        x_2_7534 = x_367;;
        y_2_7535 = y_368;;
        if (((((x_2_7534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7536 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7535 * 128) + x_2_7534) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7536.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7536.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7536.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7536.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7536.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7536.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7931: i64 = 0;
        let mut y_2_7932: i64 = 0;
        x_2_7931 = i64f(m::floor(x_1316));;
        y_2_7932 = i64f(m::floor(y_1317));;
        if ((((x_2_7931 < 0) || (y_2_7932 < 0)) || (x_2_7931 >= 128)) || (y_2_7932 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7932 * 128) + x_2_7931)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7931, y_2_7932, &col_1318, a_1319);
    }

    fn f_anon_1062(&self, e_7400: &R<S1>) {
        let mut a_7401: f64 = f64::NAN;
        let mut i_7402: i64 = 0;
        a_7401 = self.f_env_151(e_7400.p_.get(), 0.15, 0.6);
        i_7402 = 0;;
        'l1: while (i_7402 < 12) {
            self.f_ep_141_0(((20.0 + (e_7400.p_.get() * 46.0)) - (i_7402 as f64)), ((5.0 + (e_7400.p_.get() * 10.0)) - ((i_7402 as f64) * 0.24)), &(if (i_7402 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![184.0, 200.0, 255.0]) }), (a_7401 * (1.0 - ((i_7402 as f64) / 12.0))));
            i_7402 = i_7402 + 1;
        }
    }

    fn f_ep_141_1(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7931: i64 = 0;
        let mut y_2_7932: i64 = 0;
        x_2_7931 = x_1316;;
        y_2_7932 = y_1317;;
        if ((((x_2_7931 < 0) || (y_2_7932 < 0)) || (x_2_7931 >= 128)) || (y_2_7932 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7932 * 128) + x_2_7931)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7931, y_2_7932, &col_1318, a_1319);
    }

    fn f_er_142(&self, x_1320: i64, y_1321: i64, w_1322: i64, h_1323: i64, col_1324: &Arr<f64>, a_1325: f64) {
        let mut j_1326: i64 = 0;
        let mut i_1327: i64 = 0;
        j_1326 = 0;
        'l1: while (j_1326 < h_1323) {
            i_1327 = 0;
            'l2: while (i_1327 < w_1322) {
                self.f_ep_141_1((x_1320 + i_1327), (y_1321 + j_1326), &col_1324, a_1325);
                i_1327 = i_1327 + 1;
            }
            j_1326 = j_1326 + 1;
        }
    }

    fn f_anon_1060(&self, e_7392: &R<S1>, q_7393: &R<S2>, c_7394: &R<S8>) {
        let mut x_7395: i64 = 0;
        let mut y_7396: i64 = 0;
        let mut a_7397: f64 = f64::NAN;
        let mut u_7398: i64 = 0;
        x_7395 = i64f(m::round((26.0 - (e_7392.p_.get() * 34.0))));
        y_7396 = i64f(m::round((48.0 - (5.0 * m::sin((e_7392.p_.get() * 3.141592653589793))))));
        a_7397 = self.f_env_151(e_7392.p_.get(), 0.1, 0.9);
        u_7398 = (i32i(i64f(m::floor((c_7394.t_.get() * 5.0)))) & i32i(1));
        self.f_er_142(x_7395, y_7396, 4, 2, &Arr::of(vec![28.0, 152.0, 216.0]), a_7397);
        self.f_er_142(x_7395, (y_7396 + 1), 2, 1, &Arr::of(vec![255.0, 144.0, 64.0]), a_7397);
        self.f_ep_141_1((x_7395 - 1), y_7396, &Arr::of(vec![48.0, 80.0, 106.0]), a_7397);
        self.f_er_142((x_7395 + 1), (if (u_7398 != 0) { (y_7396 - 2) } else { (y_7396 + 2) }), 2, 2, &Arr::of(vec![80.0, 208.0, 240.0]), a_7397);
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1062 => { self.f_anon_1062(a0_); },
            1060 => { self.f_anon_1060(a0_, a1_, a2_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1046(&self, e_7363: &R<S18>) -> f64 {
        return e_7363.w_.get();
    }

    fn f_anon_1047(&self, e_7364: &R<S18>) -> f64 {
        return e_7364.z_.get();
    }

    fn f_anon_1048(&self, e_7365: &R<S18>) -> f64 {
        return e_7365.u_.get();
    }

    fn f_anon_1049(&self, e_7366: &R<S18>) -> f64 {
        return e_7366.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S18>) -> f64 {
        match f_ {
            1046 => self.f_anon_1046(a0_),
            1047 => self.f_anon_1047(a0_),
            1048 => self.f_anon_1048(a0_),
            1049 => self.f_anon_1049(a0_),
            _ => undef_fn(f_),
        }
    }
}
