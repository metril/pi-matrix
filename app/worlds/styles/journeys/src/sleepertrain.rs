// Converted from the JS world "sleepertrain" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("sleepertrain.bin");
static BLOBS: [&[u8]; 11] = [include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    jst3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jst3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// tw V T v left stop hk sg tx tn cl rb sh rw rt fq fa fn cs gw ps st pool cv slu fld wet ha vent pp
    d: [Cell<f64>; 30],
    x: Extra<f64>,
    w_: JC<R<S14>>,
    pr_: JC<R<S15>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<Arr<f64>>,
    sfr_: JC<R<S18>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 30] = [Sym(183), Sym(88), Sym(86), Sym(120), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(141), Sym(142), Sym(144), Sym(145), Sym(146), Sym(148), Sym(203)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 183 => Some(0), 88 => Some(1), 86 => Some(2), 120 => Some(3), 184 => Some(4), 185 => Some(5), 186 => Some(6), 187 => Some(7), 188 => Some(8), 189 => Some(9), 190 => Some(10), 191 => Some(11), 192 => Some(12), 193 => Some(13), 194 => Some(14), 195 => Some(15), 196 => Some(16), 197 => Some(17), 198 => Some(18), 199 => Some(19), 200 => Some(20), 201 => Some(21), 202 => Some(22), 141 => Some(23), 142 => Some(24), 144 => Some(25), 145 => Some(26), 146 => Some(27), 148 => Some(28), 203 => Some(29), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S26>>,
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S17>>; 12],
    x: Extra<R<S17>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(155), Sym(180), Sym(133), Sym(139), Sym(147), Sym(143), Sym(135), Sym(138), Sym(134)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 155 => Some(3), 180 => Some(4), 133 => Some(5), 139 => Some(6), 147 => Some(7), 143 => Some(8), 135 => Some(9), 138 => Some(10), 134 => Some(11), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> R<S17> { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S17>) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S14 {
    /// storm rain downpour fog sleet lightning windy partly clear hail cloudy snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 12] = [Sym(134), Sym(133), Sym(139), Sym(180), Sym(143), Sym(138), Sym(137), Sym(140), Sym(136), Sym(147), Sym(155), Sym(135)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 133 => Some(1), 139 => Some(2), 180 => Some(3), 143 => Some(4), 138 => Some(5), 137 => Some(6), 140 => Some(7), 136 => Some(8), 147 => Some(9), 155 => Some(10), 135 => Some(11), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    /// rain storm downpour sleet snow hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 6] = [Sym(133), Sym(134), Sym(139), Sym(143), Sym(135), Sym(147)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 134 => Some(1), 139 => Some(2), 143 => Some(3), 135 => Some(4), 147 => Some(5), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(155), Sym(180), Sym(133), Sym(139), Sym(147), Sym(143), Sym(135), Sym(138), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 155 => Some(3), 180 => Some(4), 133 => Some(5), 139 => Some(6), 147 => Some(7), 143 => Some(8), 135 => Some(9), 138 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { s_: Ld::ld(r), q_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S18 {
    m_: JC<R<S23>>,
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S19 {
    /// partly partly2 windy windy2
    d: [JC<R<S20>>; 4],
    x: Extra<R<S20>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 4] = [Sym(140), Sym(181), Sym(137), Sym(182)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 140 => Some(0), 181 => Some(1), 137 => Some(2), 182 => Some(3), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> R<S20> { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S20>) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    x_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
    b_: JC<Arr<[f64; 2]>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), t_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S21 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 5] = [Sym(133), Sym(139), Sym(134), Sym(143), Sym(147)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 139 => Some(1), 134 => Some(2), 143 => Some(3), 147 => Some(4), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S23 {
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
    en_: JC<Arr<R<S24>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S24 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S25 {
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 7] = [Sym(155), Sym(133), Sym(139), Sym(147), Sym(143), Sym(135), Sym(134)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 155 => Some(0), 133 => Some(1), 139 => Some(2), 147 => Some(3), 143 => Some(4), 135 => Some(5), 134 => Some(6), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S10>,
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
    g_L0_6393: JC<R<S13>>,
    g_L1_6394: JC<R<S13>>,
    g_L2_6395: JC<R<S13>>,
    g_L3_6396: JC<R<S13>>,
    g_L4_6397: JC<R<S13>>,
    g_TUN_6400: [f64; 2],
    g_HOUR_6411: R<S12>,
    g_SC_6412: R<S11>,
    g_PN_6413: Arr<Sym>,
    g_OPEN_6414: R<S16>,
    g_STOPS_6415: [f64; 7],
    g_CURVES_6416: Arr<[f64; 2]>,
    g_BRG_6417: [f64; 2],
    g_LAKE_6418: [f64; 2],
    g_STN_6419: [f64; 2],
    g_PASS_6420: [f64; 3],
    g_D_6421: Cell<f64>,
    g_U_6422: Cell<f64>,
    g_N_6423: Cell<f64>,
    g_S_6424: JC<R<S7>>,
    g_t_6425: Cell<f64>,
    g_dt_6426: Cell<f64>,
    g_w1_6427: JC<R<S14>>,
    g_pr_6428: JC<R<S15>>,
    g_SK_6429: JC<Arr<Arr<f64>>>,
    g_AMB_6430: JC<Arr<f64>>,
    g_DAMB_6431: JC<Arr<f64>>,
    g_WQ_6432: JC<Arr<f64>>,
    g_LMP_6433: Cell<f64>,
    g_HZ_6434: Cell<f64>,
    g_HZC_6435: JC<Arr<f64>>,
    g_SUN_6436: Cell<f64>,
    g_MOON_6437: Cell<f64>,
    g_WD_6438: Cell<f64>,
    g_LC_6439: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6440: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6441: JC<Arr<f64>>,
    g_RIA_6442: Cell<f64>,
    g_NLIT_6443: Cell<f64>,
    g_cv_6444: Cell<f64>,
    g_slu_6445: Cell<f64>,
    g_fld_6446: Cell<f64>,
    g_wet_6447: Cell<f64>,
    g_chop_6448: Cell<f64>,
    g_fl_6449: Cell<f64>,
    g_ha_6450: Cell<f64>,
    g_V_6451: Cell<f64>,
    g_YW_6453: Cell<f64>,
    g_KA_6454: Cell<f64>,
    g_OX_6455: Cell<f64>,
    g_TN_6456: Cell<f64>,
    g_SWG_6457: Cell<f64>,
    g_RCK_6458: Cell<f64>,
    g_CRT_6459: Cell<f64>,
    g_CLOUD_6462: R<S19>,
    g_EDGEP_6463: R<S25>,
    g_CLN_6465: Arr<Sym>,
    g_BASE_6467: Arr<Arr<f64>>,
    g_SNOWY_6468: Arr<f64>,
    g_BEND_6469: Ta<u8>,
    g_PB_6471: Arr<Ta<f64>>,
    g_PLF_6473: JC<Ta<u8>>,
    g_PLN_6474: JC<Ta<u8>>,
    g_WAT_6475: JC<Ta<u8>>,
    g_NT_6476: JC<Ta<f32>>,
    g_FRO_6477: JC<Ta<f32>>,
    g_RM_6479: JC<Ta<u8>>,
    g_RLV_6480: JC<Ta<u8>>,
    g_ROWT_6481: JC<Ta<f32>>,
    g_GRD_6496: Arr<Arr<f64>>,
    g_GPER_6497: Arr<f64>,
    g_GC_6498: Ta<f64>,
    g_q1_6502: Cell<f64>,
    g_CHM_6509: Arr<[f64; 2]>,
    g_LOCO_6514: Arr<f64>,
    g_MAT_6530: Arr<Arr<f64>>,
    g_CUR_6535: Arr<Arr<f64>>,
    g_WETS_6542: R<S21>,
}
impl Core for W {
    const ID: &'static str = "sleepertrain";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_L0_6393: Ld::ld(r), g_L1_6394: Ld::ld(r), g_L2_6395: Ld::ld(r), g_L3_6396: Ld::ld(r), g_L4_6397: Ld::ld(r), g_TUN_6400: Ld::ld(r), g_HOUR_6411: Ld::ld(r), g_SC_6412: Ld::ld(r), g_PN_6413: Ld::ld(r), g_OPEN_6414: Ld::ld(r), g_STOPS_6415: Ld::ld(r), g_CURVES_6416: Ld::ld(r), g_BRG_6417: Ld::ld(r), g_LAKE_6418: Ld::ld(r), g_STN_6419: Ld::ld(r), g_PASS_6420: Ld::ld(r), g_D_6421: Ld::ld(r), g_U_6422: Ld::ld(r), g_N_6423: Ld::ld(r), g_S_6424: Ld::ld(r), g_t_6425: Ld::ld(r), g_dt_6426: Ld::ld(r), g_w1_6427: Ld::ld(r), g_pr_6428: Ld::ld(r), g_SK_6429: Ld::ld(r), g_AMB_6430: Ld::ld(r), g_DAMB_6431: Ld::ld(r), g_WQ_6432: Ld::ld(r), g_LMP_6433: Ld::ld(r), g_HZ_6434: Ld::ld(r), g_HZC_6435: Ld::ld(r), g_SUN_6436: Ld::ld(r), g_MOON_6437: Ld::ld(r), g_WD_6438: Ld::ld(r), g_LC_6439: Ld::ld(r), g_RC_6440: Ld::ld(r), g_RIM_6441: Ld::ld(r), g_RIA_6442: Ld::ld(r), g_NLIT_6443: Ld::ld(r), g_cv_6444: Ld::ld(r), g_slu_6445: Ld::ld(r), g_fld_6446: Ld::ld(r), g_wet_6447: Ld::ld(r), g_chop_6448: Ld::ld(r), g_fl_6449: Ld::ld(r), g_ha_6450: Ld::ld(r), g_V_6451: Ld::ld(r), g_YW_6453: Ld::ld(r), g_KA_6454: Ld::ld(r), g_OX_6455: Ld::ld(r), g_TN_6456: Ld::ld(r), g_SWG_6457: Ld::ld(r), g_RCK_6458: Ld::ld(r), g_CRT_6459: Ld::ld(r), g_CLOUD_6462: Ld::ld(r), g_EDGEP_6463: Ld::ld(r), g_CLN_6465: Ld::ld(r), g_BASE_6467: Ld::ld(r), g_SNOWY_6468: Ld::ld(r), g_BEND_6469: Ld::ld(r), g_PB_6471: Ld::ld(r), g_PLF_6473: Ld::ld(r), g_PLN_6474: Ld::ld(r), g_WAT_6475: Ld::ld(r), g_NT_6476: Ld::ld(r), g_FRO_6477: Ld::ld(r), g_RM_6479: Ld::ld(r), g_RLV_6480: Ld::ld(r), g_ROWT_6481: Ld::ld(r), g_GRD_6496: Ld::ld(r), g_GPER_6497: Ld::ld(r), g_GC_6498: Ld::ld(r), g_q1_6502: Ld::ld(r), g_CHM_6509: Ld::ld(r), g_LOCO_6514: Ld::ld(r), g_MAT_6530: Ld::ld(r), g_CUR_6535: Ld::ld(r), g_WETS_6542: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1057(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8626: i64 = 0;
        let mut k_3_8627: i64 = 0;
        let mut k_4_8628: i64 = 0;
        let mut i_2_8629: i64 = 0;
        let mut i_3_8630: i64 = 0;
        let mut i_4_8631: i64 = 0;
        let mut p_2_8636: i64 = 0;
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
        i_2_8629 = 0;;
        'l2: while (i_2_8629 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8629 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8629 = i_2_8629 + 1;
        }
        i_3_8630 = 0;;
        'l3: while (i_3_8630 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8630 = i_3_8630 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8631 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8631 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8631 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8631; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8631, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8631, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8626 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8631; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8626) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8627 = (H_3761.geti(i_4_8631) - p_3765);;
                    k_4_8628 = (if (k_3_8627 < (-1)) { 0 } else { (if (k_3_8627 < 0) { 1 } else { (if (k_3_8627 == 0) { 2 } else { (if (k_3_8627 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8636 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8631; let t6 = self.f_sym_594((4096 + (((p_2_8636 * 5) + k_4_8628) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_setClip_18_0(&self, x_363: i64, y_364: i64, w_365: i64, h_366: i64) {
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

    fn f_hsh_938_0(&self, n_6553: f64) -> f64 {
        let mut n_2_9972: f64 = f64::NAN;
        n_2_9972 = (m::sin(((n_6553 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9972 - (i64f(m::floor(n_2_9972)) as f64));
    }

    fn f_lerp_937(&self, a_6550: f64, b_6551: f64, t_6552: f64) -> f64 {
        return (a_6550 + ((b_6551 - a_6550) * t_6552));
    }

    fn f_strip_960(&self, w_6695: i64, y0_6696: i64, y1_6697: i64) -> R<S13> {
        return R::new(S13 { w_: Cell::new((w_6695 as f64)), y0_: Cell::new((y0_6696 as f64)), h_: Cell::new(((y1_6697 - y0_6696) as f64)), m_: JC::new(Ta::<u8>::new(((w_6695 * (y1_6697 - y0_6696)) as f64))) });
    }

    fn f_wrap_956_0(&self, v_6660: i64, n_6661: f64) -> f64 {
        return ((((v_6660 as f64) % n_6661) + n_6661) % n_6661);
    }

    fn f_put_961_0(&self, s_6698: &R<S13>, x_6699: i64, y_6700: f64, v_6701: i64) {
        let mut y_6700 = y_6700;
        let mut x_2_10017: f64 = f64::NAN;
        y_6700 = (y_6700 - s_6698.y0_.get());;
        if ((y_6700 < 0.0) || (y_6700 >= s_6698.h_.get())) {
            return;
        }
        x_2_10017 = self.f_wrap_956_0(x_6699, s_6698.w_.get());;
        s_6698.m_.r().setif(((y_6700 * s_6698.w_.get()) + x_2_10017), v_6701);;
    }

    fn f_mount_987(&self, s_6870: &R<S13>, mx_6871: f64, my_6872: f64, wl_6873: f64, wr_6874: f64, sd_6875: f64) {
        let mut y_6876: f64 = f64::NAN;
        let mut x_6877: i64 = 0;
        let mut xl_6878: i64 = 0;
        let mut xr_6879: i64 = 0;
        let mut m_6880: i64 = 0;
        let mut r_6881: f64 = f64::NAN;
        let mut e_6882: f64 = f64::NAN;
        let mut z_6883: f64 = f64::NAN;
        let mut sn_6884: bool = false;
        let mut l_6885: i64 = 0;
        r_6881 = 0.0;
        e_6882 = 0.0;
        z_6883 = 0.0;
        y_6876 = my_6872;;
        'l1: while (y_6876 < 31.0) {
            r_6881 = (r_6881 + (wl_6873 * (0.45 + (1.1 * self.f_hsh_938_0(((y_6876 * 3.1) + sd_6875))))));;
            e_6882 = (e_6882 + (wr_6874 * (0.45 + (1.1 * self.f_hsh_938_0(((y_6876 * 5.3) + sd_6875))))));;
            z_6883 = (z_6883 + (0.9 * (self.f_hsh_938_0(((y_6876 * 1.7) + sd_6875)) - 0.35)));;
            xl_6878 = i64f(m::round((mx_6871 - r_6881)));;
            xr_6879 = i64f(m::round((mx_6871 + e_6882)));;
            m_6880 = i64f(m::round((mx_6871 + z_6883)));;
            x_6877 = xl_6878;;
            'l2: while (x_6877 <= xr_6879) {
                sn_6884 = (((y_6876 - my_6872) < (4.0 + (3.4 * self.f_hsh_938_0((((i64f(m::floor(((x_6877 as f64) / 2.0))) as f64) * 2.3) + sd_6875))))) || (((y_6876 - my_6872) < 9.0) && (self.f_hsh_938_0((((i64f(m::floor((((x_6877 as f64) + y_6876) / 3.0))) as f64) * 4.1) + sd_6875)) > 0.72)));
                l_6885 = (if (x_6877 >= m_6880) { 1 } else { 0 });
                if ((!(l_6885 != 0) && (x_6877 < (m_6880 - 5))) && (self.f_hsh_938_0((((i64f(m::floor((((x_6877 as f64) + (y_6876 * 0.7)) / 5.0))) as f64) * 7.7) + sd_6875)) > 0.6)) {
                    l_6885 = 1;;
                }
                self.f_put_961_0(&s_6870, x_6877, y_6876, (if sn_6884 { (if (l_6885 != 0) { 52 } else { 53 }) } else { (if (l_6885 != 0) { 50 } else { 51 }) }));
                x_6877 = x_6877 + 1;
            }
            y_6876 = y_6876 + 1.0;
        }
    }

    fn f_inR_992_0(&self, x_6918: f64, r_6919: [f64; 2], m_6920: f64) -> bool {
        return ((x_6918 > (r_6919[0] - { let t0 = m_6920; if tr(t0) { t0 } else { 0.0 } })) && (x_6918 < (r_6919[1] + { let t1 = m_6920; if tr(t1) { t1 } else { 0.0 } })));
    }

    fn f_hsh_938_1(&self, n_6553: i64) -> f64 {
        let mut n_2_9972: f64 = f64::NAN;
        n_2_9972 = (m::sin((((n_6553 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9972 - (i64f(m::floor(n_2_9972)) as f64));
    }

    fn f_n1_949_0(&self, x_6624: f64, s_6625: i64) -> f64 {
        let mut i_6626: i64 = 0;
        let mut f_6627: f64 = f64::NAN;
        let mut f_2_9997: f64 = f64::NAN;
        i_6626 = i64f(m::floor(x_6624));
        f_6627 = (x_6624 - (i_6626 as f64));
        f_2_9997 = ((f_6627 * f_6627) * (3.0 - (2.0 * f_6627)));;
        return self.f_lerp_937(self.f_hsh_938_1((i_6626 + (s_6625 * 131))), self.f_hsh_938_1(((i_6626 + 1) + (s_6625 * 131))), f_2_9997);
    }

    fn f_box_963_0(&self, s_6705: &R<S13>, x_6706: i64, y_6707: i64, w_6708: i64, h_6709: i64, v_6710: i64) {
        let mut j_6711: i64 = 0;
        let mut i_6712: i64 = 0;
        j_6711 = 0;
        'l1: while (j_6711 < h_6709) {
            i_6712 = 0;
            'l2: while (i_6712 < w_6708) {
                self.f_put_961_0(&s_6705, (x_6706 + i_6712), ((y_6707 + j_6711) as f64), v_6710);
                i_6712 = i_6712 + 1;
            }
            j_6711 = j_6711 + 1;
        }
    }

    fn f_rect2_1001_0(&self, s_6945: &R<S13>, x_6946: i64, y_6947: i64, w_6948: i64, h_6949: i64, v_6950: i64) {
        self.f_box_963_0(&s_6945, x_6946, y_6947, w_6948, h_6949, v_6950);
    }

    fn f_hrow_972_0(&self, s_6779: &R<S13>, x_6780: i64, y_6781: i64, w_6782: i64, v_6783: i64) {
        let mut i_6784: i64 = 0;
        i_6784 = 0;
        'l1: while (i_6784 < w_6782) {
            self.f_put_961_0(&s_6779, (x_6780 + i_6784), (y_6781 as f64), v_6783);
            i_6784 = i_6784 + 1;
        }
    }

    fn f_vl2_989_0(&self, s_6893: &R<S13>, x_6894: i64, y_6895: i64, h_6896: i64, v_6897: i64) {
        let mut j_6898: i64 = 0;
        j_6898 = 0;
        'l1: while (j_6898 < h_6896) {
            self.f_put_961_0(&s_6893, x_6894, ((y_6895 + j_6898) as f64), v_6897);
            j_6898 = j_6898 + 1;
        }
    }

    fn f_inR_992_1(&self, x_6918: f64, r_6919: [f64; 2], m_6920: i64) -> bool {
        return ((x_6918 > (r_6919[0] - ({ let t0 = m_6920; if (t0 != 0) { t0 } else { 0 } } as f64))) && (x_6918 < (r_6919[1] + ({ let t1 = m_6920; if (t1 != 0) { t1 } else { 0 } } as f64))));
    }

    fn f_X_995(&self, a_6937: f64) -> i64 {
        return i64f(m::round((a_6937 * 0.36)));
    }

    fn f_put_961_1(&self, s_6698: &R<S13>, x_6699: i64, y_6700: f64, v_6701: f64) {
        let mut y_6700 = y_6700;
        let mut x_2_10017: f64 = f64::NAN;
        y_6700 = (y_6700 - s_6698.y0_.get());;
        if ((y_6700 < 0.0) || (y_6700 >= s_6698.h_.get())) {
            return;
        }
        x_2_10017 = self.f_wrap_956_0(x_6699, s_6698.w_.get());;
        s_6698.m_.r().setf(((y_6700 * s_6698.w_.get()) + x_2_10017), v_6701);;
    }

    fn f_box_963_1(&self, s_6705: &R<S13>, x_6706: i64, y_6707: f64, w_6708: f64, h_6709: f64, v_6710: f64) {
        let mut j_6711: i64 = 0;
        let mut i_6712: i64 = 0;
        j_6711 = 0;
        'l1: while ((j_6711 as f64) < h_6709) {
            i_6712 = 0;
            'l2: while ((i_6712 as f64) < w_6708) {
                self.f_put_961_1(&s_6705, (x_6706 + i_6712), (y_6707 + (j_6711 as f64)), v_6710);
                i_6712 = i_6712 + 1;
            }
            j_6711 = j_6711 + 1;
        }
    }

    fn f_hrow_972_1(&self, s_6779: &R<S13>, x_6780: i64, y_6781: f64, w_6782: f64, v_6783: f64) {
        let mut i_6784: i64 = 0;
        i_6784 = 0;
        'l1: while ((i_6784 as f64) < w_6782) {
            self.f_put_961_1(&s_6779, (x_6780 + i_6784), y_6781, v_6783);
            i_6784 = i_6784 + 1;
        }
    }

    fn f_hrow_972_2(&self, s_6779: &R<S13>, x_6780: i64, y_6781: f64, w_6782: f64, v_6783: i64) {
        let mut i_6784: i64 = 0;
        i_6784 = 0;
        'l1: while ((i_6784 as f64) < w_6782) {
            self.f_put_961_0(&s_6779, (x_6780 + i_6784), y_6781, v_6783);
            i_6784 = i_6784 + 1;
        }
    }

    fn f_box_963_2(&self, s_6705: &R<S13>, x_6706: i64, y_6707: f64, w_6708: i64, h_6709: i64, v_6710: i64) {
        let mut j_6711: i64 = 0;
        let mut i_6712: i64 = 0;
        j_6711 = 0;
        'l1: while (j_6711 < h_6709) {
            i_6712 = 0;
            'l2: while (i_6712 < w_6708) {
                self.f_put_961_0(&s_6705, (x_6706 + i_6712), (y_6707 + (j_6711 as f64)), v_6710);
                i_6712 = i_6712 + 1;
            }
            j_6711 = j_6711 + 1;
        }
    }

    fn f_home_966_0(&self, s_6738: &R<S13>, x_6739: i64, y_6740: i64, w_6741: f64, h_6742: f64, wall_6743: f64, roof_6744: f64, k_6745: i64) {
        let mut i_6746: i64 = 0;
        let mut j_6747: i64 = 0;
        self.f_box_963_1(&s_6738, x_6739, ((y_6740 as f64) - h_6742), w_6741, h_6742, wall_6743);
        if tr(roof_6744) {
            self.f_hrow_972_1(&s_6738, (x_6739 - 1), (((y_6740 as f64) - h_6742) - 1.0), (w_6741 + 2.0), roof_6744);
            self.f_hrow_972_2(&s_6738, (x_6739 + 1), (((y_6740 as f64) - h_6742) - 2.0), (w_6741 - 2.0), 42);
        } else {
            self.f_hrow_972_2(&s_6738, x_6739, ((y_6740 as f64) - h_6742), w_6741, 42);
        }
        j_6747 = (if (h_6742 > 8.0) { 3 } else { 2 });;
        'l1: while (((j_6747 + 3) as f64) <= h_6742) {
            i_6746 = 2;;
            'l2: while (((i_6746 + 2) as f64) < w_6741) {
                if (self.f_hsh_938_0(((((i_6746 as f64) * 3.1) + ((j_6747 as f64) * 1.7)) + ((k_6745 as f64) * 5.3))) > 0.16) {
                    self.f_box_963_2(&s_6738, (x_6739 + i_6746), (((y_6740 as f64) - h_6742) + (j_6747 as f64)), (if (w_6741 > 9.0) { 2 } else { 1 }), (if (w_6741 > 9.0) { 3 } else { 2 }), (19 + i64f(m::floor((self.f_hsh_938_0(((((i_6746 as f64) * 1.3) + (j_6747 as f64)) + ((k_6745 as f64) * 2.9))) * 3.99)))));
                }
                i_6746 = (i_6746 + (if (w_6741 > 9.0) { 4 } else { 3 }));;
            }
            j_6747 = (j_6747 + 6);;
        }
    }

    fn f_tree_973(&self, s_6785: &R<S13>, x_6786: i64, y_6787: i64, h_6788: f64) {
        let mut i_6789: i64 = 0;
        let mut r_6790: i64 = 0;
        i_6789 = 0;;
        'l1: while ((i_6789 as f64) < h_6788) {
            r_6790 = (if ((i_6789 as f64) > (h_6788 - 3.0)) { 0 } else { (if (((i_6789 as f64) > (h_6788 * 0.7)) || (i_6789 < 2)) { 1 } else { (if (h_6788 > 9.0) { 2 } else { 1 }) }) });;
            if ((self.f_hsh_938_0((((i_6789 as f64) * 2.3) + (x_6786 as f64))) > 0.75) && (r_6790 != 0)) {
                r_6790 = r_6790 - 1;
            }
            self.f_hrow_972_0(&s_6785, (x_6786 - r_6790), (y_6787 - i_6789), ((r_6790 * 2) + 1), 26);
            self.f_hrow_972_0(&s_6785, (x_6786 - r_6790), (y_6787 - i_6789), r_6790, 27);
            i_6789 = i_6789 + 1;
        }
    }

    fn f_firs_988_0(&self, s_6886: &R<S13>, x_6887: i64, b_6888: i64, h_6889: i64) {
        let mut j_6890: i64 = 0;
        let mut w_6891: i64 = 0;
        let mut md_6892: i64 = 0;
        md_6892 = 3.max(i64f(m::round(((h_6889 as f64) / 5.0))));
        self.f_vl2_989_0(&s_6886, x_6887, (b_6888 - 1), 2, 28);
        j_6890 = 0;;
        'l1: while (j_6890 < (h_6889 - 1)) {
            w_6891 = i64f(m::round(((((((j_6890 as f64) % (md_6892 as f64)) / (md_6892 as f64)) * (h_6889 as f64)) * 0.13) + ((((j_6890 as f64) / (h_6889 as f64)) * (h_6889 as f64)) * 0.23))));;
            self.f_hrow_972_0(&s_6886, (x_6887 - w_6891), ((b_6888 - h_6889) + j_6890), ((w_6891 * 2) + 1), 47);
            self.f_hrow_972_0(&s_6886, x_6887, ((b_6888 - h_6889) + j_6890), (w_6891 + 1), (if (((j_6890 as f64) % (md_6892 as f64)) == ((md_6892 - 1) as f64)) { 47 } else { 48 }));
            if ((((j_6890 as f64) % (md_6892 as f64)) > ((md_6892 - 3) as f64)) && (j_6890 > 2)) {
                self.f_hrow_972_0(&s_6886, (((x_6887 + w_6891) - (i32i(w_6891) >> (1 & 31))) - 1), ((b_6888 - h_6889) + j_6890), ((i32i(w_6891) >> (1 & 31)) + 2), 61);
                if ((j_6890 % 2) != 0) {
                    self.f_hrow_972_0(&s_6886, (x_6887 - w_6891), ((b_6888 - h_6889) + j_6890), 2, 61);
                }
            }
            j_6890 = j_6890 + 1;
        }
    }

    fn f_poly_955_0(&self, p_6657: &Arr<[f64; 2]>, x_6658: f64) -> f64 {
        let mut i_6659: i64 = 0;
        i_6659 = 1;
        'l1: while (i_6659 < p_6657.len()) {
            if (x_6658 <= p_6657.at(i_6659)[0]) {
                return self.f_lerp_937(p_6657.at((i_6659 - 1))[1], p_6657.at(i_6659)[1], ((x_6658 - p_6657.at((i_6659 - 1))[0]) / (p_6657.at(i_6659)[0] - p_6657.at((i_6659 - 1))[0])));
            }
            i_6659 = i_6659 + 1;
        }
        return p_6657.at((p_6657.len() - 1))[1];
    }

    fn f_wrap_956_1(&self, v_6660: f64, n_6661: f64) -> f64 {
        return (((v_6660 % n_6661) + n_6661) % n_6661);
    }

    fn f_put_961_2(&self, s_6698: &R<S13>, x_6699: f64, y_6700: f64, v_6701: i64) {
        let mut y_6700 = y_6700;
        let mut x_2_10017: f64 = f64::NAN;
        y_6700 = (y_6700 - s_6698.y0_.get());;
        if ((y_6700 < 0.0) || (y_6700 >= s_6698.h_.get())) {
            return;
        }
        x_2_10017 = self.f_wrap_956_1(x_6699, s_6698.w_.get());;
        s_6698.m_.r().setif(((y_6700 * s_6698.w_.get()) + x_2_10017), v_6701);;
    }

    fn f_cliff_965(&self, s_6721: &R<S13>, p_6722: &Arr<[f64; 2]>, b_6723: i64, sd_6724: i64, gr_6725: i64, rough_6726: i64) {
        let mut x0_6727: f64 = f64::NAN;
        let mut x1_6728: f64 = f64::NAN;
        let mut x_6729: f64 = f64::NAN;
        let mut y_6730: f64 = f64::NAN;
        let mut tp_6731: f64 = f64::NAN;
        let mut sl_6732: f64 = f64::NAN;
        let mut q_6733: f64 = f64::NAN;
        let mut v_6734: f64 = f64::NAN;
        let mut d_6735: f64 = f64::NAN;
        let mut tops_6736: Arr<f64> = <Arr<f64>>::u();
        let mut r_6737: f64 = f64::NAN;
        let mut x_2_10023: f64 = f64::NAN;
        let mut v_2_10029: i64 = 0;
        x0_6727 = p_6722.at(0)[0];
        x1_6728 = p_6722.at((p_6722.len() - 1))[0];
        tops_6736 = Arr::<f64>::of(vec![]);
        r_6737 = (if false { 1.6 } else { (rough_6726 as f64) });
        x_6729 = x0_6727;;
        'l1: while (x_6729 <= x1_6728) {
            let _ = tops_6736.clone().push((i64f(m::round(((self.f_poly_955_0(&p_6722, x_6729) + (r_6737 * (self.f_n1_949_0((x_6729 / 3.1), sd_6724) - 0.5))) + ((r_6737 * 0.8) * (self.f_n1_949_0((x_6729 / 8.0), (sd_6724 + 2)) - 0.5))))) as f64));
            x_6729 = x_6729 + 1.0;
        }
        x_2_10023 = x0_6727;;
        'l2: while (x_2_10023 <= x1_6728) {
            tp_6731 = tops_6736.getf((x_2_10023 - x0_6727));;
            sl_6732 = (self.f_poly_955_0(&p_6722, (x_2_10023 + 4.0)) - self.f_poly_955_0(&p_6722, (x_2_10023 - 4.0)));;
            y_6730 = tp_6731;;
            'l3: while (y_6730 < (b_6723 as f64)) {
                d_6735 = (y_6730 - tp_6731);;
                q_6733 = ((x_2_10023 + (d_6735 * 0.28)) + (2.0 * self.f_n1_949_0((y_6730 / 6.0), (sd_6724 + 5))));;
                v_6734 = ((((self.f_n1_949_0((q_6733 / 5.5), (sd_6724 + 7)) - self.f_n1_949_0(((q_6733 / 5.5) + 0.55), (sd_6724 + 7))) * 1.5) + (sl_6732 * 0.11)) + 0.1);;
                v_2_10029 = (if (v_6734 < (-0.22)) { 1 } else { (if (v_6734 < 0.24) { 2 } else { 3 }) });;
                if (d_6735 < (gr_6725 as f64)) {
                    v_2_10029 = (if ((d_6735 < ((gr_6725 - 1) as f64)) || (gr_6725 == 1)) { 4 } else { 5 });;
                } else {
                    if (((d_6735 > 3.0) && (self.f_hsh_938_0(((((i64f(m::floor((q_6733 / 6.0))) as f64) * 3.1) + ((i64f(m::floor(((y_6730 + ((i64f(m::floor((q_6733 / 6.0))) * 3) as f64)) / 7.0))) as f64) * 1.7)) + (sd_6724 as f64))) > 0.6)) && (((y_6730 + ((i64f(m::floor((q_6733 / 6.0))) * 3) as f64)) % 7.0) == 0.0)) {
                        v_2_10029 = 6;;
                    }
                }
                if ((y_6730 > ((b_6723 - 3) as f64)) && (v_2_10029 != 4)) {
                    v_2_10029 = 7;;
                }
                self.f_put_961_2(&s_6721, x_2_10023, y_6730, v_2_10029);
                y_6730 = y_6730 + 1.0;
            }
            x_2_10023 = x_2_10023 + 1.0;
        }
    }

    fn f_box_963_3(&self, s_6705: &R<S13>, x_6706: i64, y_6707: i64, w_6708: i64, h_6709: i64, v_6710: f64) {
        let mut j_6711: i64 = 0;
        let mut i_6712: i64 = 0;
        j_6711 = 0;
        'l1: while (j_6711 < h_6709) {
            i_6712 = 0;
            'l2: while (i_6712 < w_6708) {
                self.f_put_961_1(&s_6705, (x_6706 + i_6712), ((y_6707 + j_6711) as f64), v_6710);
                i_6712 = i_6712 + 1;
            }
            j_6711 = j_6711 + 1;
        }
    }

    fn f_home_966_1(&self, s_6738: &R<S13>, x_6739: i64, y_6740: i64, w_6741: i64, h_6742: i64, wall_6743: f64, roof_6744: i64, k_6745: i64) {
        let mut i_6746: i64 = 0;
        let mut j_6747: i64 = 0;
        self.f_box_963_3(&s_6738, x_6739, (y_6740 - h_6742), w_6741, h_6742, wall_6743);
        if (roof_6744 != 0) {
            self.f_hrow_972_0(&s_6738, (x_6739 - 1), ((y_6740 - h_6742) - 1), (w_6741 + 2), roof_6744);
            self.f_hrow_972_0(&s_6738, (x_6739 + 1), ((y_6740 - h_6742) - 2), (w_6741 - 2), 42);
        } else {
            self.f_hrow_972_0(&s_6738, x_6739, (y_6740 - h_6742), w_6741, 42);
        }
        j_6747 = (if (h_6742 > 8) { 3 } else { 2 });;
        'l1: while ((j_6747 + 3) <= h_6742) {
            i_6746 = 2;;
            'l2: while ((i_6746 + 2) < w_6741) {
                if (self.f_hsh_938_0(((((i_6746 as f64) * 3.1) + ((j_6747 as f64) * 1.7)) + ((k_6745 as f64) * 5.3))) > 0.16) {
                    self.f_box_963_0(&s_6738, (x_6739 + i_6746), ((y_6740 - h_6742) + j_6747), (if (w_6741 > 9) { 2 } else { 1 }), (if (w_6741 > 9) { 3 } else { 2 }), (19 + i64f(m::floor((self.f_hsh_938_0(((((i_6746 as f64) * 1.3) + (j_6747 as f64)) + ((k_6745 as f64) * 2.9))) * 3.99)))));
                }
                i_6746 = (i_6746 + (if (w_6741 > 9) { 4 } else { 3 }));;
            }
            j_6747 = (j_6747 + 6);;
        }
    }

    fn f_edges_964(&self, s_6713: &R<S13>) {
        let mut o_6714: Ta<u8> = <Ta<u8>>::u();
        let mut x_6715: i64 = 0;
        let mut y_6716: i64 = 0;
        let mut v_6717: i64 = 0;
        let mut l_6718: i64 = 0;
        let mut r_6719: i64 = 0;
        let mut w_6720: f64 = f64::NAN;
        o_6714 = Ta::<u8>::conv(&s_6713.m_.r());
        w_6720 = s_6713.w_.get();
        y_6716 = 0;;
        'l1: while ((y_6716 as f64) < s_6713.h_.get()) {
            x_6715 = 0;;
            'l2: while ((x_6715 as f64) < w_6720) {
                'c2: {
                    v_6717 = o_6714.getif((((y_6716 as f64) * w_6720) + (x_6715 as f64)));;
                    if !(v_6717 != 0) {
                        break 'c2;
                    }
                    l_6718 = o_6714.getif((((y_6716 as f64) * w_6720) + ((((x_6715 as f64) + w_6720) - 1.0) % w_6720)));;
                    r_6719 = o_6714.getif((((y_6716 as f64) * w_6720) + (((x_6715 + 1) as f64) % w_6720)));;
                    if ((v_6717 < 4) || (v_6717 == 6)) {
                        if !(l_6718 != 0) {
                            s_6713.m_.r().setif((((y_6716 as f64) * w_6720) + (x_6715 as f64)), 9);;
                        } else {
                            if !(r_6719 != 0) {
                                s_6713.m_.r().setif((((y_6716 as f64) * w_6720) + (x_6715 as f64)), 10);;
                            }
                        }
                    } else {
                        if ((v_6717 > 10) && (v_6717 < 16)) {
                            if ((!(l_6718 != 0) || ((l_6718 > 3) && (l_6718 < 8))) || ((l_6718 > 15) && (l_6718 < 19))) {
                                s_6713.m_.r().setif((((y_6716 as f64) * w_6720) + (x_6715 as f64)), 40);;
                            } else {
                                if (!(r_6719 != 0) || ((r_6719 > 3) && (r_6719 < 8))) {
                                    s_6713.m_.r().setif((((y_6716 as f64) * w_6720) + (x_6715 as f64)), 41);;
                                }
                            }
                        }
                    }
                }
                x_6715 = x_6715 + 1;
            }
            y_6716 = y_6716 + 1;
        }
    }

    fn f_inR_992_2(&self, x_6918: i64, r_6919: [f64; 2], m_6920: f64) -> bool {
        return (((x_6918 as f64) > (r_6919[0] - { let t0 = m_6920; if tr(t0) { t0 } else { 0.0 } })) && ((x_6918 as f64) < (r_6919[1] + { let t1 = m_6920; if tr(t1) { t1 } else { 0.0 } })));
    }

    fn f_inR_992_3(&self, x_6918: i64, r_6919: [f64; 2], m_6920: i64) -> bool {
        return (((x_6918 as f64) > (r_6919[0] - ({ let t0 = m_6920; if (t0 != 0) { t0 } else { 0 } } as f64))) && ((x_6918 as f64) < (r_6919[1] + ({ let t1 = m_6920; if (t1 != 0) { t1 } else { 0 } } as f64))));
    }

    fn f_vl2_989_1(&self, s_6893: &R<S13>, x_6894: f64, y_6895: i64, h_6896: i64, v_6897: i64) {
        let mut j_6898: i64 = 0;
        j_6898 = 0;
        'l1: while (j_6898 < h_6896) {
            self.f_put_961_2(&s_6893, x_6894, ((y_6895 + j_6898) as f64), v_6897);
            j_6898 = j_6898 + 1;
        }
    }

    fn f_n1_949_1(&self, x_6624: f64, s_6625: f64) -> f64 {
        let mut i_6626: i64 = 0;
        let mut f_6627: f64 = f64::NAN;
        let mut f_2_9997: f64 = f64::NAN;
        i_6626 = i64f(m::floor(x_6624));
        f_6627 = (x_6624 - (i_6626 as f64));
        f_2_9997 = ((f_6627 * f_6627) * (3.0 - (2.0 * f_6627)));;
        return self.f_lerp_937(self.f_hsh_938_0(((i_6626 as f64) + (s_6625 * 131.0))), self.f_hsh_938_0((((i_6626 + 1) as f64) + (s_6625 * 131.0))), f_2_9997);
    }

    fn f_put_961_3(&self, s_6698: &R<S13>, x_6699: f64, y_6700: f64, v_6701: f64) {
        let mut y_6700 = y_6700;
        let mut x_2_10017: f64 = f64::NAN;
        y_6700 = (y_6700 - s_6698.y0_.get());;
        if ((y_6700 < 0.0) || (y_6700 >= s_6698.h_.get())) {
            return;
        }
        x_2_10017 = self.f_wrap_956_1(x_6699, s_6698.w_.get());;
        s_6698.m_.r().setf(((y_6700 * s_6698.w_.get()) + x_2_10017), v_6701);;
    }

    fn f_apple_991(&self, s_6908: &R<S13>, x_6909: f64, b_6910: i64, h_6911: f64, v_6912: f64, sd_6913: f64) {
        let mut i_6914: i64 = 0;
        let mut j_6915: i64 = 0;
        let mut e_6916: i64 = 0;
        let mut y_6917: i64 = 0;
        self.f_vl2_989_1(&s_6908, x_6909, (b_6910 - 5), 6, 28);
        self.f_put_961_2(&s_6908, (x_6909 + 1.0), ((b_6910 - 5) as f64), 28);
        self.f_put_961_2(&s_6908, (x_6909 - 1.0), ((b_6910 - 6) as f64), 28);
        i_6914 = (-7);;
        'l1: while (i_6914 < 8) {
            e_6916 = i64f(m::round((((h_6911 - 4.0) * m::pow((1.0 - m::sq(((i_6914 as f64) / 7.6))), 0.5)) * (0.6 + (0.5 * self.f_n1_949_1(((i_6914 as f64) / 1.9), sd_6913))))));;
            y_6917 = (((b_6910 - 4) - e_6916) + i64f(m::round((2.4 * self.f_n1_949_1(((i_6914 as f64) / 2.2), (sd_6913 + 3.0))))));;
            j_6915 = 0;;
            'l2: while (j_6915 < e_6916) {
                self.f_put_961_3(&s_6908, (x_6909 + (i_6914 as f64)), ((y_6917 + j_6915) as f64), (if (tr(v_6912) && (self.f_hsh_938_0(((((i_6914 as f64) * 3.7) + ((j_6915 as f64) * 9.1)) + sd_6913)) > 0.62)) { v_6912 } else { ((if (((j_6915 as f64) < ((e_6916 as f64) * 0.4)) && (i_6914 > (-5))) { 27 } else { 26 }) as f64) }));
                j_6915 = j_6915 + 1;
            }
            i_6914 = i_6914 + 1;
        }
    }

    fn f_vl2_989_2(&self, s_6893: &R<S13>, x_6894: f64, y_6895: f64, h_6896: f64, v_6897: i64) {
        let mut j_6898: i64 = 0;
        j_6898 = 0;
        'l1: while ((j_6898 as f64) < h_6896) {
            self.f_put_961_2(&s_6893, x_6894, (y_6895 + (j_6898 as f64)), v_6897);
            j_6898 = j_6898 + 1;
        }
    }

    fn f_birch_990(&self, s_6899: &R<S13>, x_6900: f64, b_6901: i64, h_6902: f64, sd_6903: f64) {
        let mut i_6904: i64 = 0;
        let mut e_6905: i64 = 0;
        let mut y_6906: f64 = f64::NAN;
        let mut j_6907: i64 = 0;
        let mut y_2_10150: f64 = f64::NAN;
        self.f_vl2_989_2(&s_6899, x_6900, (((b_6901 as f64) - h_6902) + 5.0), (h_6902 - 4.0), 49);
        y_6906 = (((b_6901 as f64) - h_6902) + 8.0);;
        'l1: while (y_6906 < (b_6901 as f64)) {
            self.f_put_961_2(&s_6899, x_6900, y_6906, 41);
            y_6906 = (y_6906 + 5.0);;
        }
        i_6904 = (-5);;
        'l2: while (i_6904 < 6) {
            e_6905 = i64f(m::round((((h_6902 * 0.62) * m::pow((1.0 - ((i_6904.abs() as f64) / 6.2)), 0.6)) * (0.55 + (0.6 * self.f_n1_949_1(((i_6904 as f64) / 1.7), sd_6903))))));;
            y_2_10150 = (((b_6901 as f64) - h_6902) + (i64f(m::round((((i_6904.abs() as f64) * 0.9) + (2.0 * self.f_n1_949_1(((i_6904 as f64) / 1.3), (sd_6903 + 4.0)))))) as f64));;
            j_6907 = 0;
            'l3: while (j_6907 < e_6905) {
                if ((self.f_hsh_938_0(((((i_6904 as f64) * 3.3) + ((j_6907 as f64) * 7.1)) + sd_6903)) > 0.12) || (j_6907 < 2)) {
                    self.f_put_961_2(&s_6899, (x_6900 + (i_6904 as f64)), (y_2_10150 + (j_6907 as f64)), (if (self.f_hsh_938_0(((((i_6904 as f64) * 5.1) + (((i32i(j_6907) >> (1 & 31)) as f64) * 3.7)) + sd_6903)) > 0.45) { 27 } else { 26 }));
                }
                j_6907 = j_6907 + 1;
            }
            i_6904 = i_6904 + 1;
        }
    }

    fn f_bush_974(&self, s_6791: &R<S13>, x_6792: f64, y_6793: i64, w_6794: f64, h_6795: f64, v_6796: i64, sd_6797: i64) {
        let mut i_6798: i64 = 0;
        let mut q_6799: f64 = f64::NAN;
        let mut e_6800: i64 = 0;
        let mut j_6801: i64 = 0;
        i_6798 = 0;;
        'l1: while ((i_6798 as f64) < w_6794) {
            q_6799 = (1.0 - m::sq(((((i_6798 as f64) / w_6794) * 2.0) - 1.0)));;
            e_6800 = i64f(m::round(((h_6795 * m::pow(q_6799, 0.45)) * (0.5 + (0.75 * self.f_n1_949_0(((i_6798 as f64) / 2.1), sd_6797))))));;
            j_6801 = 0;
            'l2: while (j_6801 < e_6800) {
                self.f_put_961_2(&s_6791, (x_6792 + (i_6798 as f64)), ((y_6793 - j_6801) as f64), (if (((v_6796 != 0) && (self.f_hsh_938_0(((((i_6798 as f64) * 3.7) + ((j_6801 as f64) * 9.1)) + (sd_6797 as f64))) > 0.5)) && (j_6801 > 0)) { v_6796 } else { (if (j_6801 >= ((e_6800 - 1) - (i32i(i_6798) & i32i(1)))) { 27 } else { 26 }) }));
                j_6801 = j_6801 + 1;
            }
            i_6798 = i_6798 + 1;
        }
    }

    fn f_box_963_4(&self, s_6705: &R<S13>, x_6706: f64, y_6707: i64, w_6708: f64, h_6709: i64, v_6710: i64) {
        let mut j_6711: i64 = 0;
        let mut i_6712: i64 = 0;
        j_6711 = 0;
        'l1: while (j_6711 < h_6709) {
            i_6712 = 0;
            'l2: while ((i_6712 as f64) < w_6708) {
                self.f_put_961_2(&s_6705, (x_6706 + (i_6712 as f64)), ((y_6707 + j_6711) as f64), v_6710);
                i_6712 = i_6712 + 1;
            }
            j_6711 = j_6711 + 1;
        }
    }

    fn f_rect2_1001_1(&self, s_6945: &R<S13>, x_6946: f64, y_6947: i64, w_6948: f64, h_6949: i64, v_6950: i64) {
        self.f_box_963_4(&s_6945, x_6946, y_6947, w_6948, h_6949, v_6950);
    }

    fn f_hrow_972_3(&self, s_6779: &R<S13>, x_6780: f64, y_6781: i64, w_6782: f64, v_6783: i64) {
        let mut i_6784: i64 = 0;
        i_6784 = 0;
        'l1: while ((i_6784 as f64) < w_6782) {
            self.f_put_961_2(&s_6779, (x_6780 + (i_6784 as f64)), (y_6781 as f64), v_6783);
            i_6784 = i_6784 + 1;
        }
    }

    fn f_frost_1002(&self) {
        let mut x_6951: i64 = 0;
        let mut y_6952: i64 = 0;
        let mut a_6953: f64 = f64::NAN;
        let mut b_6954: f64 = f64::NAN;
        let mut i_6955: f64 = f64::NAN;
        let mut q_6956: f64 = f64::NAN;
        self.g_FRO_6477.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6952 = 4;;
        'l1: while (y_6952 <= 48) {
            x_6951 = 4;;
            'l2: while (x_6951 <= 106) {
                a_6953 = (((0.max((x_6951 - 9).min((97 - x_6951))) as f64) / 25.0) + (((48 - y_6952) as f64) / 40.0));;
                b_6954 = (((0.max((x_6951 - 8).min((94 - x_6951))) as f64) / 11.0) + (((y_6952 - 4).abs() as f64) / 22.0));;
                q_6956 = m::min(a_6953, (b_6954 + 0.25));;
                i_6955 = (m::abs(((((x_6951 as f64) + ((y_6952 as f64) * 1.3)) % 7.0) - 3.0)) / 3.0);;
                self.g_FRO_6477.r().set(((y_6952 * 128) + x_6951), ((q_6956 + (0.16 * i_6955)) + (0.22 * (self.g_NT_6476.r().get(((((y_6952 * 2) % 64) * 128) + ((x_6951 * 2) % 128))) - 0.5))));;
                x_6951 = x_6951 + 1;
            }
            y_6952 = y_6952 + 1;
        }
    }

    fn f_clamp_936_0(&self, v_6547: f64, a_6548: f64, b_6549: i64) -> f64 {
        return (if (v_6547 < a_6548) { a_6548 } else { (if (v_6547 > (b_6549 as f64)) { (b_6549 as f64) } else { v_6547 }) });
    }

    fn f_lx_1031(&self, x_7245: i64, y_7246: i64) -> f64 {
        let mut x_7245 = x_7245;
        let mut y_2_10456: f64 = f64::NAN;
        x_7245 = (x_7245 - 118);;
        y_2_10456 = (((y_7246 - 20) as f64) * 1.15);;
        return self.f_clamp_936_0((1.05 - (m::sqrt((((x_7245 * x_7245) as f64) + (y_2_10456 * y_2_10456))) / 74.0)), 0.04, 1);
    }

    fn f_roomMap_1032(&self) {
        let mut x_7247: i64 = 0;
        let mut y_7248: i64 = 0;
        let mut r_7249: i64 = 0;
        let mut dx_7250: i64 = 0;
        let mut dy_7251: i64 = 0;
        let mut d_7252: f64 = f64::NAN;
        let mut m_7253: i64 = 0;
        let mut q_7254: f64 = f64::NAN;
        let mut y_2_10457: i64 = 0;
        let mut y_3_10458: i64 = 0;
        let mut y_4_10459: i64 = 0;
        let mut x_3_10461: i64 = 0;
        let mut x_4_10462: i64 = 0;
        let mut x_5_10463: i64 = 0;
        let mut dx_3_10465: i64 = 0;
        let mut d_3_10468: i64 = 0;
        let mut d_4_10469: i64 = 0;
        let mut d_5_10470: i64 = 0;
        let mut m_2_10471: i64 = 0;
        let mut q_2_10473: f64 = f64::NAN;
        let mut q_4_10475: f64 = f64::NAN;
        let mut q_5_10476: f64 = f64::NAN;
        r_7249 = 6;
        self.g_RM_6479.set(Ta::<u8>::new(((128 * 64) as f64)));;
        self.g_RLV_6480.set(Ta::<u8>::new(((128 * 64) as f64)));;
        y_7248 = 0;;
        'l1: while (y_7248 < 64) {
            x_7247 = 0;;
            'l2: while (x_7247 < 128) {
                dx_7250 = (((4 + r_7249) - x_7247).max(0)).max((x_7247 - (106 - r_7249)));;
                dy_7251 = (((4 + r_7249) - y_7248).max(0)).max((y_7248 - (48 - r_7249)));;
                d_7252 = (m::sqrt((((dx_7250 * dx_7250) + (dy_7251 * dy_7251)) as f64)) - (r_7249 as f64));;
                m_7253 = 0;;
                q_7254 = self.f_n1_949_0((((y_7248 as f64) / 1.6) + (1.2 * self.f_n1_949_0(((x_7247 as f64) / 19.0), 7))), (5 + (if (x_7247 > 109) { 3 } else { 0 })));;
                if (d_7252 <= 0.0) {
                    m_2_10471 = 0;;
                } else {
                    if (d_7252 <= 1.3) {
                        m_2_10471 = (if (y_7248 < 26) { 1 } else { 2 });;
                    } else {
                        if (d_7252 <= 2.5) {
                            m_2_10471 = (if (y_7248 < 26) { 2 } else { 1 });;
                        } else {
                            m_2_10471 = (if (q_7254 > 0.72) { 6 } else { (if (q_7254 < 0.24) { 5 } else { 4 }) });;
                        }
                    }
                }
                if (x_7247 > 109) {
                    m_2_10471 = (if (x_7247 == 110) { 10 } else { (if (x_7247 == 111) { 6 } else { (if ((m_2_10471 == 2) || (m_2_10471 == 1)) { 4 } else { m_2_10471 }) }) });;
                    if ((((x_7247 == 114) || (x_7247 == 125)) && (y_7248 > 5)) && (y_7248 < 38)) {
                        m_2_10471 = 10;;
                    }
                    if ((((y_7248 == 5) || (y_7248 == 38)) && (x_7247 > 113)) && (x_7247 < 126)) {
                        m_2_10471 = 10;;
                    }
                }
                if (y_7248 > 50) {
                    m_2_10471 = (if (y_7248 == 51) { 2 } else { (if (y_7248 == 52) { 1 } else { 0 }) });;
                    if (y_7248 > 52) {
                        q_2_10473 = self.f_n1_949_0((((x_7247 as f64) / 13.0) + ((y_7248 as f64) * 2.7)), 9);;
                        m_2_10471 = (if (q_2_10473 > 0.66) { 8 } else { (if (q_2_10473 < 0.3) { 9 } else { 7 }) });;
                    }
                    if (y_7248 == 53) {
                        m_2_10471 = 18;;
                    }
                }
                self.g_RM_6479.r().seti(((y_7248 * 128) + x_7247), m_2_10471);;
                { let t0 = self.g_RLV_6480.get(); let t1 = ((y_7248 * 128) + x_7247); let t2 = i64f(m::floor((self.f_lx_1031(x_7247, y_7248) * 7.99))); t0.seti(t1, t2); };
                x_7247 = x_7247 + 1;
            }
            y_7248 = y_7248 + 1;
        }
        x_3_10461 = 78;;
        'l3: while (x_3_10461 < 128) {
            d_3_10468 = i64f(m::round(((54.0 - (1.2 * m::sin((((x_3_10461 - 78) as f64) / 16.0)))) - ((if (x_3_10461 > 96) { 1 } else { 0 }) as f64))));;
            if (x_3_10461 < 84) {
                d_3_10468 = (d_3_10468 + i64f(m::round((m::sq((((84 - x_3_10461) as f64) / 6.0)) * 5.0))));;
            }
            y_2_10457 = d_3_10468;;
            'l4: while (y_2_10457 < 64) {
                q_4_10475 = (((x_3_10461 as f64) + (((y_2_10457 - 54) as f64) * 0.6)) % 13.0);;
                self.g_RM_6479.r().seti(((y_2_10457 * 128) + x_3_10461), (if (y_2_10457 < (d_3_10468 + 2)) { 12 } else { (if (q_4_10475 < 2.0) { 12 } else { (if (q_4_10475 > 11.0) { 13 } else { 11 }) }) }));;
                y_2_10457 = y_2_10457 + 1;
            }
            x_3_10461 = x_3_10461 + 1;
        }
        x_4_10462 = 86;;
        'l5: while (x_4_10462 < 128) {
            d_4_10469 = i64f(m::round((53.0 - (((x_4_10462 - 86) as f64) * 0.05))));;
            dx_3_10465 = i64f(m::round(((56.5 + ((0.max((x_4_10462 - 92)) as f64) * 0.21)) + (0.7 * m::sin(((x_4_10462 as f64) / 5.0))))));;
            if (x_4_10462 < 90) {
                d_4_10469 = (d_4_10469 + (90 - x_4_10462));;
                dx_3_10465 = (dx_3_10465 - (i32i((90 - x_4_10462)) >> (1 & 31)));;
            }
            y_3_10458 = d_4_10469;;
            'l6: while ((y_3_10458 <= dx_3_10465) && (y_3_10458 < 64)) {
                self.g_RM_6479.r().seti(((y_3_10458 * 128) + x_4_10462), (if (y_3_10458 > (dx_3_10465 - 1)) { 15 } else { 14 }));;
                y_3_10458 = y_3_10458 + 1;
            }
            x_4_10462 = x_4_10462 + 1;
        }
        x_5_10463 = 101;;
        'l7: while (x_5_10463 < 128) {
            q_5_10476 = (((x_5_10463 - 101) as f64) / 26.0);;
            d_5_10470 = i64f(m::round(((43.0 + (5.5 * m::sq((1.0 - m::min(1.0, (q_5_10476 * 2.2)))))) - (1.1 * m::sin((q_5_10476 * 5.0))))));;
            y_4_10459 = d_5_10470;;
            'l8: while (y_4_10459 < 55) {
                self.g_RM_6479.r().seti(((y_4_10459 * 128) + x_5_10463), (if (((y_4_10459 > 52) || ((x_5_10463 < 104) && (y_4_10459 > (d_5_10470 + 2)))) || (((y_4_10459 == (d_5_10470 + 2)) && (x_5_10463 > 106)) && (x_5_10463 < 112))) { 17 } else { 16 }));;
                y_4_10459 = y_4_10459 + 1;
            }
            x_5_10463 = x_5_10463 + 1;
        }
    }

    fn f_build_993(&self) {
        let mut i_6921: f64 = f64::NAN;
        let mut j_6922: f64 = f64::NAN;
        let mut x_6923: i64 = 0;
        let mut y_6924: i64 = 0;
        let mut q_6925: f64 = f64::NAN;
        let mut e_6926: i64 = 0;
        let mut s_6927: R<S13> = <R<S13>>::u();
        let mut k_6928: i64 = 0;
        let mut ix_6929: i64 = 0;
        let mut iy_6930: i64 = 0;
        let mut fx_6931: f64 = f64::NAN;
        let mut fy_6932: f64 = f64::NAN;
        let mut mx_6933: f64 = f64::NAN;
        let mut my_6934: f64 = f64::NAN;
        let mut y_2_10156: i64 = 0;
        let mut y_3_10157: i64 = 0;
        let mut y_4_10158: i64 = 0;
        let mut y_5_10159: i64 = 0;
        let mut y_6_10160: i64 = 0;
        let mut y_7_10161: f64 = f64::NAN;
        let mut x_3_10163: i64 = 0;
        let mut x_4_10164: i64 = 0;
        let mut x_5_10165: i64 = 0;
        let mut x_6_10166: i64 = 0;
        let mut x_7_10167: i64 = 0;
        let mut x_8_10168: i64 = 0;
        let mut x_9_10169: i64 = 0;
        let mut x_10_10170: i64 = 0;
        let mut x_11_10171: i64 = 0;
        let mut x_12_10172: i64 = 0;
        let mut x_13_10173: i64 = 0;
        let mut x_14_10174: i64 = 0;
        let mut x_15_10175: i64 = 0;
        let mut x_16_10176: i64 = 0;
        let mut q_3_10178: f64 = f64::NAN;
        let mut q_4_10179: f64 = f64::NAN;
        let mut q_5_10180: i64 = 0;
        let mut q_6_10181: i64 = 0;
        let mut q_7_10182: f64 = f64::NAN;
        let mut q_8_10183: i64 = 0;
        let mut q_9_10184: f64 = f64::NAN;
        let mut q_10_10185: i64 = 0;
        let mut k_3_10187: bool = false;
        let mut k_4_10188: bool = false;
        let mut k_5_10189: i64 = 0;
        let mut e_3_10191: i64 = 0;
        let mut e_4_10192: i64 = 0;
        let mut e_5_10193: i64 = 0;
        let mut e_6_10194: f64 = f64::NAN;
        let mut i_3_10196: f64 = f64::NAN;
        let mut i_4_10197: i64 = 0;
        let mut i_5_10198: f64 = f64::NAN;
        let mut i_6_10199: i64 = 0;
        let mut i_7_10200: i64 = 0;
        let mut i_8_10201: i64 = 0;
        let mut i_9_10202: i64 = 0;
        let mut i_10_10203: i64 = 0;
        let mut i_11_10204: i64 = 0;
        let mut i_12_10205: i64 = 0;
        let mut i_13_10206: i64 = 0;
        let mut i_14_10207: i64 = 0;
        let mut i_15_10208: i64 = 0;
        let mut i_16_10209: i64 = 0;
        let mut i_17_10210: i64 = 0;
        let mut i_18_10211: i64 = 0;
        let mut i_19_10212: i64 = 0;
        let mut j_3_10214: i64 = 0;
        let mut j_4_10215: i64 = 0;
        let mut j_5_10216: i64 = 0;
        let mut j_6_10217: i64 = 0;
        let mut j_7_10218: i64 = 0;
        let mut j_8_10219: i64 = 0;
        let mut fx_2_10222: f64 = f64::NAN;
        let mut fy_2_10224: f64 = f64::NAN;
        let mut s_2_10228: R<S13> = <R<S13>>::u();
        let mut s_3_10229: R<S13> = <R<S13>>::u();
        let mut s_4_10230: R<S13> = <R<S13>>::u();
        let mut s_5_10231: R<S13> = <R<S13>>::u();
        self.g_NT_6476.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6924 = 0;;
        'l1: while (y_6924 < 64) {
            x_6923 = 0;;
            'l2: while (x_6923 < 128) {
                q_6925 = 0.0;;
                k_6928 = 0;;
                'l3: while (k_6928 < 2) {
                    e_6926 = (if (k_6928 != 0) { 4 } else { 8 });;
                    i_6921 = ((x_6923 as f64) / (e_6926 as f64));;
                    j_6922 = ((y_6924 as f64) / (e_6926 as f64));;
                    ix_6929 = i64f(m::floor(i_6921));
                    iy_6930 = i64f(m::floor(j_6922));
                    fx_6931 = (i_6921 - (ix_6929 as f64));
                    fy_6932 = (j_6922 - (iy_6930 as f64));
                    mx_6933 = (128.0 / (e_6926 as f64));
                    my_6934 = (64.0 / (e_6926 as f64));
                    fx_2_10222 = ((fx_6931 * fx_6931) * (3.0 - (2.0 * fx_6931)));;
                    fy_2_10224 = ((fy_6932 * fy_6932) * (3.0 - (2.0 * fy_6932)));;
                    q_6925 = (q_6925 + ((if (k_6928 != 0) { 0.35 } else { 0.65 }) * self.f_lerp_937(self.f_lerp_937(self.f_hsh_938_0(((((ix_6929 as f64) % mx_6933) + (((iy_6930 as f64) % my_6934) * 57.0)) + ((k_6928 * 999) as f64))), self.f_hsh_938_0((((((ix_6929 + 1) as f64) % mx_6933) + (((iy_6930 as f64) % my_6934) * 57.0)) + ((k_6928 * 999) as f64))), fx_2_10222), self.f_lerp_937(self.f_hsh_938_0(((((ix_6929 as f64) % mx_6933) + ((((iy_6930 + 1) as f64) % my_6934) * 57.0)) + ((k_6928 * 999) as f64))), self.f_hsh_938_0((((((ix_6929 + 1) as f64) % mx_6933) + ((((iy_6930 + 1) as f64) % my_6934) * 57.0)) + ((k_6928 * 999) as f64))), fx_2_10222), fy_2_10224)));;
                    k_6928 = k_6928 + 1;
                }
                self.g_NT_6476.r().set(((y_6924 * 128) + x_6923), q_6925);;
                x_6923 = x_6923 + 1;
            }
            y_6924 = y_6924 + 1;
        }
        s_6927 = { let a_ = self.f_strip_960(252, 8, 31); self.g_L0_6393.set(a_.clone()); a_ };;
        (Arr::<[f64; 5]>::of(vec![[18.0, 17.0, 1.7, 2.0, 1.0], [88.0, 23.0, 2.6, 2.4, 2.0], [150.0, 16.0, 1.6, 2.2, 3.0], [216.0, 18.0, 1.9, 1.8, 4.0], [40.0, 13.0, 1.5, 1.9, 5.0], [114.0, 24.0, 2.6, 2.6, 6.0], [176.0, 10.0, 1.35, 1.7, 7.0], [240.0, 15.0, 1.7, 1.6, 8.0], [62.0, 19.0, 2.0, 1.7, 9.0], [4.0, 20.0, 2.2, 2.2, 10.0], [136.0, 22.0, 2.2, 2.4, 11.0], [200.0, 20.0, 2.2, 2.6, 12.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut m_6936: [f64; 5] = b0_;         self.f_mount_987(&s_6927, m_6936[0], m_6936[1], m_6936[2], m_6936[3], m_6936[4]);
 });
        s_2_10228 = { let a_ = self.f_strip_960(672, 16, 33); self.g_L1_6394.set(a_.clone()); a_ };;
        x_3_10163 = 0;;
        'l4: while (x_3_10163 < 672) {
            i_3_10196 = ((x_3_10163 as f64) / 0.16);;
            k_3_10187 = self.f_inR_992_0(i_3_10196, [(self.g_LAKE_6418[0] - 100.0), (self.g_LAKE_6418[1] + 60.0)], f64::NAN);;
            q_3_10178 = (if k_3_10187 { (27.4 + (1.6 * m::sin(((x_3_10163 as f64) / 15.0)))) } else { ((25.0 + (2.6 * m::sin((((x_3_10163 as f64) * 6.283185307179586) / 112.0)))) + (1.8 * m::sin(((((x_3_10163 as f64) * 6.283185307179586) / 48.0) + 1.0)))) });;
            e_3_10191 = i64f(m::round((q_3_10178 - ((1.8 * ((if (self.f_hsh_938_0(((x_3_10163 as f64) * 1.9)) > 0.45) { 1 } else { 0 }) as f64)) * self.f_hsh_938_0(((x_3_10163 as f64) * 3.7))))));;
            y_2_10156 = e_3_10191;;
            'l5: while (y_2_10156 < 33) {
                self.f_put_961_0(&s_2_10228, x_3_10163, (y_2_10156 as f64), (if ((y_2_10156 - e_3_10191) < 1) { 54 } else { (if ((self.f_n1_949_0((((x_3_10163 as f64) / 9.0) + ((y_2_10156 as f64) * 0.35)), 77) > 0.56) && (y_2_10156 > (e_3_10191 + 2))) { 4 } else { (if (self.f_n1_949_0((((x_3_10163 as f64) + ((y_2_10156 as f64) * 1.6)) / 7.0), 73) > 0.5) { 54 } else { 55 }) }) }));
                y_2_10156 = y_2_10156 + 1;
            }
            x_3_10163 = x_3_10163 + 1;
        }
        i_4_10197 = 0;;
        'l6: while (i_4_10197 < 26) {
            x_4_10164 = i64f(m::round(((15.0 + ((i_4_10197 as f64) * 25.4)) + (self.f_hsh_938_1((i_4_10197 * 3)) * 12.0))));;
            y_3_10157 = (29 + (i32i(i_4_10197) & i32i(1)));;
            self.f_rect2_1001_0(&s_2_10228, x_4_10164, (y_3_10157 - 2), 3, 2, 11);
            self.f_hrow_972_0(&s_2_10228, (x_4_10164 - 1), (y_3_10157 - 3), 5, 16);
            self.f_put_961_0(&s_2_10228, (x_4_10164 + 1), ((y_3_10157 - 1) as f64), (19 + (i_4_10197 % 4)));
            if ((i_4_10197 % 3) == 0) {
                self.f_rect2_1001_0(&s_2_10228, (x_4_10164 + 5), (y_3_10157 - 2), 3, 2, 13);
                self.f_hrow_972_0(&s_2_10228, (x_4_10164 + 4), (y_3_10157 - 3), 5, 17);
                self.f_put_961_0(&s_2_10228, (x_4_10164 + 6), ((y_3_10157 - 1) as f64), 20);
            }
            if ((i_4_10197 % 6) == 0) {
                self.f_vl2_989_0(&s_2_10228, (x_4_10164 + 10), (y_3_10157 - 7), 7, 11);
                self.f_put_961_0(&s_2_10228, (x_4_10164 + 10), ((y_3_10157 - 8) as f64), 18);
            }
            i_4_10197 = i_4_10197 + 1;
        }
        s_3_10229 = { let a_ = self.f_strip_960(1512, 10, 41); self.g_L2_6395.set(a_.clone()); a_ };;
        x_5_10165 = 0;;
        'l7: while (x_5_10165 < 1512) {
            'c7: {
                i_5_10198 = ((x_5_10165 as f64) / 0.36);;
                if (self.f_inR_992_1(i_5_10198, self.g_LAKE_6418, 30) || self.f_inR_992_1(i_5_10198, self.g_BRG_6417, 60)) {
                    break 'c7;
                }
                q_4_10179 = self.f_n1_949_0(((x_5_10165 as f64) / 7.0), 31);;
                e_4_10192 = i64f(m::round((1.0 + ((3.4 * q_4_10179) * ((if (self.f_n1_949_0(((x_5_10165 as f64) / 31.0), 33) > 0.35) { 1 } else { 0 }) as f64)))));;
                j_3_10214 = 0;;
                'l8: while (j_3_10214 < e_4_10192) {
                    self.f_put_961_0(&s_3_10229, x_5_10165, ((34 - j_3_10214) as f64), (if (j_3_10214 == (e_4_10192 - 1)) { 27 } else { 26 }));
                    j_3_10214 = j_3_10214 + 1;
                }
            }
            x_5_10165 = x_5_10165 + 1;
        }
        (Arr::<[f64; 5]>::of(vec![[60.0, 9.0, 6.0, 11.0, 16.0], [92.0, 11.0, 8.0, 13.0, 16.0], [130.0, 8.0, 6.0, 15.0, 17.0], [190.0, 13.0, 7.0, 11.0, 16.0], [232.0, 8.0, 6.0, 14.0, 16.0], [292.0, 10.0, 7.0, 13.0, 17.0], [330.0, 9.0, 6.0, 11.0, 16.0], [560.0, 12.0, 7.0, 15.0, 16.0], [1080.0, 13.0, 7.0, 11.0, 17.0], [1118.0, 8.0, 5.0, 13.0, 16.0], [1720.0, 9.0, 6.0, 11.0, 16.0], [3560.0, 12.0, 7.0, 13.0, 16.0], [3600.0, 8.0, 6.0, 11.0, 16.0], [4110.0, 10.0, 7.0, 14.0, 17.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut h_6938: [f64; 5] = b0_; let mut n_6939: i64 = b1_;         self.f_home_966_0(&s_3_10229, self.f_X_995(h_6938[0]), 35, h_6938[1], h_6938[2], h_6938[3], h_6938[4], (n_6939 + 3));
 });
        x_6_10166 = self.f_X_995(165.0);;
        self.f_rect2_1001_0(&s_3_10229, x_6_10166, 19, 5, 16, 11);
        self.f_vl2_989_0(&s_3_10229, (x_6_10166 + 4), 19, 16, 12);
        self.f_vl2_989_0(&s_3_10229, (x_6_10166 + 3), 19, 16, 12);
        i_6_10199 = 0;;
        'l9: while (i_6_10199 < 6) {
            self.f_hrow_972_0(&s_3_10229, (x_6_10166 + (i32i(i_6_10199) >> (1 & 31))), (18 - i_6_10199), (5 - ((i32i(i_6_10199) >> (1 & 31)) * 2)), 18);
            i_6_10199 = i_6_10199 + 1;
        }
        self.f_vl2_989_0(&s_3_10229, (x_6_10166 + 2), 11, 2, 18);
        self.f_rect2_1001_0(&s_3_10229, (x_6_10166 + 1), 22, 2, 2, 20);
        self.f_rect2_1001_0(&s_3_10229, (x_6_10166 + 5), 28, 9, 7, 13);
        i_7_10200 = 0;;
        'l10: while (i_7_10200 < 4) {
            self.f_hrow_972_0(&s_3_10229, (x_6_10166 + 5), (27 - i_7_10200), (10 - i_7_10200), 16);
            i_7_10200 = i_7_10200 + 1;
        }
        self.f_vl2_989_0(&s_3_10229, (x_6_10166 + 7), 30, 3, 21);
        self.f_vl2_989_0(&s_3_10229, (x_6_10166 + 11), 30, 3, 21);
        (Arr::<[f64; 2]>::of(vec![[30.0, 13.0], [112.0, 10.0], [262.0, 14.0], [272.0, 11.0], [380.0, 12.0], [598.0, 13.0], [1040.0, 12.0], [1150.0, 14.0], [1160.0, 11.0], [3540.0, 13.0], [4150.0, 12.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut h_6940: [f64; 2] = b0_;         self.f_tree_973(&s_3_10229, self.f_X_995(h_6940[0]), 35, h_6940[1]);
 });
        i_8_10201 = 0;;
        'l11: while (i_8_10201 < 26) {
            q_5_10180 = (1640 + (i_8_10201 * 9));;
            if (q_5_10180 < 1840) {
                self.f_firs_988_0(&s_3_10229, (self.f_X_995((q_5_10180 as f64)) + (i32i(i_8_10201) & i32i(1))), (35 + (if ((i_8_10201 % 3) == 0) { 1 } else { 0 })), (9 + i64f(m::floor((self.f_hsh_938_0(((i_8_10201 as f64) * 2.9)) * 6.0)))));
            }
            i_8_10201 = i_8_10201 + 1;
        }
        i_9_10202 = 0;;
        'l12: while (i_9_10202 < 16) {
            self.f_firs_988_0(&s_3_10229, self.f_X_995(((2030 + (i_9_10202 * 6)) as f64)), 35, (8 + i64f(m::floor((self.f_hsh_938_0(((i_9_10202 as f64) * 3.9)) * 5.0)))));
            i_9_10202 = i_9_10202 + 1;
        }
        x_7_10167 = self.f_X_995(2560.0);;
        self.f_cliff_965(&s_3_10229, &Arr::<[f64; 2]>::of(vec![[((x_7_10167 - 21) as f64), 36.0], [((x_7_10167 - 16) as f64), 32.0], [((x_7_10167 - 8) as f64), 29.0], [((x_7_10167 + 5) as f64), 28.0], [((x_7_10167 + 13) as f64), 31.0], [((x_7_10167 + 20) as f64), 34.0], [((x_7_10167 + 24) as f64), 36.0]]), 37, 61, 1, 1);
        self.f_rect2_1001_0(&s_3_10229, (x_7_10167 - 8), 22, 17, 7, 11);
        i_10_10203 = 0;;
        'l13: while (i_10_10203 < 17) {
            self.f_put_961_0(&s_3_10229, ((x_7_10167 - 8) + i_10_10203), 21.0, 11);
            i_10_10203 = (i_10_10203 + 2);;
        }
        self.f_rect2_1001_0(&s_3_10229, (x_7_10167 - 10), 18, 5, 12, 13);
        self.f_vl2_989_0(&s_3_10229, (x_7_10167 - 6), 18, 12, 12);
        i_11_10204 = 0;;
        'l14: while (i_11_10204 < 4) {
            self.f_hrow_972_0(&s_3_10229, ((x_7_10167 - 11) + i_11_10204), (17 - i_11_10204), (7 - (i_11_10204 * 2)), 18);
            i_11_10204 = i_11_10204 + 1;
        }
        self.f_rect2_1001_0(&s_3_10229, (x_7_10167 + 5), 15, 5, 14, 11);
        self.f_vl2_989_0(&s_3_10229, (x_7_10167 + 9), 15, 14, 12);
        i_12_10205 = 0;;
        'l15: while (i_12_10205 < 4) {
            self.f_hrow_972_0(&s_3_10229, ((x_7_10167 + 4) + i_12_10205), (14 - i_12_10205), (7 - (i_12_10205 * 2)), 18);
            i_12_10205 = i_12_10205 + 1;
        }
        self.f_put_961_0(&s_3_10229, (x_7_10167 - 8), 21.0, 19);
        self.f_put_961_0(&s_3_10229, (x_7_10167 + 7), 18.0, 20);
        self.f_put_961_0(&s_3_10229, (x_7_10167 + 7), 22.0, 21);
        self.f_put_961_0(&s_3_10229, (x_7_10167 - 3), 25.0, 19);
        self.f_put_961_0(&s_3_10229, x_7_10167, 25.0, 20);
        self.f_put_961_0(&s_3_10229, (x_7_10167 + 3), 25.0, 22);
        self.f_tree_973(&s_3_10229, (x_7_10167 + 14), 32, 7.0);
        self.f_tree_973(&s_3_10229, (x_7_10167 - 14), 32, 6.0);
        i_13_10206 = 0;; x_8_10168 = self.f_X_995(3040.0);;
        'l16: while (x_8_10168 < self.f_X_995(3225.0)) {
            q_6_10181 = (7 + i64f(m::floor((self.f_hsh_938_0(((i_13_10206 as f64) * 2.3)) * 4.0))));;
            e_5_10193 = (11 + i64f(m::floor((self.f_hsh_938_0((((i_13_10206 as f64) * 5.1) + 2.0)) * 7.0))));;
            self.f_home_966_1(&s_3_10229, x_8_10168, 36, q_6_10181, e_5_10193, vg(&([13.0, 11.0, 15.0, 14.0, 11.0]), (i_13_10206 % 5)), (if ((i_13_10206 % 3) != 0) { 16 } else { 17 }), (i_13_10206 + 30));
            x_8_10168 = (x_8_10168 + q_6_10181);;
            i_13_10206 = i_13_10206 + 1;
        }
        j_4_10215 = 0;;
        'l17: while (j_4_10215 < 5) {
            x_9_10169 = (self.f_X_995(3760.0) + (j_4_10215 * 9));;
            'l18: while (x_9_10169 < (self.f_X_995(4060.0) - (j_4_10215 * 8))) {
                y_4_10158 = ((34 - (j_4_10215 * 2)) - i64f(m::round((1.6 * m::sin(((((x_9_10169 - self.f_X_995(3760.0)) as f64) / 34.0) * 3.141592653589793))))));;
                self.f_put_961_0(&s_3_10229, x_9_10169, (y_4_10158 as f64), (if ((x_9_10169 % 3) != 0) { 56 } else { 57 }));
                self.f_put_961_0(&s_3_10229, x_9_10169, ((y_4_10158 + 1) as f64), 5);
                self.f_put_961_0(&s_3_10229, x_9_10169, ((y_4_10158 + 2) as f64), 5);
                x_9_10169 = x_9_10169 + 1;
            }
            j_4_10215 = j_4_10215 + 1;
        }
        self.f_edges_964(&s_3_10229);
        s_4_10230 = { let a_ = self.f_strip_960(4200, 5, 49); self.g_L3_6396.set(a_.clone()); a_ };;
        x_10_10170 = 0;;
        'l19: while (x_10_10170 < 4200) {
            'c19: {
                if (self.f_inR_992_2(x_10_10170, self.g_BRG_6417, f64::NAN) || self.f_inR_992_3(x_10_10170, self.g_STN_6419, 6)) {
                    break 'c19;
                }
                k_4_10188 = (self.f_inR_992_3(x_10_10170, self.g_LAKE_6418, (-20)) || self.f_inR_992_3(x_10_10170, self.g_CURVES_6416.get(0), (-90)));;
                q_7_10182 = (self.f_n1_949_0(((x_10_10170 as f64) / 9.0), 12) * self.f_n1_949_0(((x_10_10170 as f64) / 37.0), 14));;
                y_5_10159 = i64f(m::round(((if k_4_10188 { 0.8 } else { 1.6 }) + (((if k_4_10188 { 2 } else { 7 }) as f64) * q_7_10182))));;
                j_5_10216 = 0;;
                'l20: while (j_5_10216 < y_5_10159) {
                    self.f_put_961_0(&s_4_10230, x_10_10170, ((48 - j_5_10216) as f64), (if (j_5_10216 > (y_5_10159 - 2)) { 27 } else { 26 }));
                    j_5_10216 = j_5_10216 + 1;
                }
                if (self.f_hsh_938_0(((x_10_10170 as f64) * 1.7)) > 0.86) {
                    self.f_put_961_1(&s_4_10230, x_10_10170, ((48 - y_5_10159) as f64), vg(&([35.0, 36.0, 46.0]), (x_10_10170 % 3)));
                }
            }
            x_10_10170 = x_10_10170 + 1;
        }
        x_11_10171 = 0;;
        'l21: while (x_11_10171 < 4200) {
            q_8_10183 = (if ((self.f_inR_992_2(x_11_10171, [20.0, 330.0], f64::NAN) || self.f_inR_992_2(x_11_10171, [560.0, 700.0], f64::NAN)) || self.f_inR_992_2(x_11_10171, [3560.0, 3700.0], f64::NAN)) { 1 } else { 0 });;
            if (q_8_10183 != 0) {
                if ((x_11_10171 % 16) < 2) {
                    self.f_vl2_989_0(&s_4_10230, x_11_10171, 41, 8, 46);
                }
                self.f_hrow_972_0(&s_4_10230, x_11_10171, 43, 1, 46);
                self.f_hrow_972_0(&s_4_10230, x_11_10171, 46, 1, 46);
            }
            if self.f_inR_992_2(x_11_10171, [(self.g_LAKE_6418[0] + 60.0), (self.g_LAKE_6418[1] - 40.0)], f64::NAN) {
                j_6_10217 = (x_11_10171 % 26);;
                if (j_6_10217 < 22) {
                    self.f_hrow_972_0(&s_4_10230, x_11_10171, 45, 1, 11);
                    self.f_rect2_1001_0(&s_4_10230, x_11_10171, 46, 1, 3, (if (j_6_10217 > 19) { 30 } else { 29 }));
                } else {
                    self.f_rect2_1001_0(&s_4_10230, x_11_10171, 47, 1, 2, 30);
                }
            }
            x_11_10171 = x_11_10171 + 1;
        }
        (Arr::<[f64; 4]>::of(vec![[250.0, 17.0, 36.0, 1.0], [276.0, 15.0, 0.0, 2.0], [505.0, 18.0, 0.0, 3.0], [530.0, 15.0, 36.0, 4.0], [1020.0, 17.0, 36.0, 5.0], [1090.0, 18.0, 0.0, 6.0], [3480.0, 16.0, 0.0, 8.0], [3625.0, 17.0, 36.0, 9.0], [4140.0, 17.0, 0.0, 10.0], [4166.0, 15.0, 36.0, 11.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut a_6941: [f64; 4] = b0_;         self.f_apple_991(&s_4_10230, a_6941[0], 48, a_6941[1], a_6941[2], a_6941[3]);
 });
        (Arr::<[f64; 2]>::of(vec![[402.0, 30.0], [414.0, 26.0], [700.0, 28.0], [1005.0, 31.0], [1680.0, 27.0], [2080.0, 29.0], [2094.0, 25.0], [3040.0, 30.0], [3500.0, 28.0], [3690.0, 27.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut a_6942: [f64; 2] = b0_;         self.f_birch_990(&s_4_10230, a_6942[0], 48, a_6942[1], a_6942[0]);
 });
        i_14_10207 = 0;;
        'l22: while (i_14_10207 < 12) {
            self.f_firs_988_0(&s_4_10230, ((1662 + (i_14_10207 * 14)) + i64f(m::floor((self.f_hsh_938_1(i_14_10207) * 5.0)))), 49, (22 + i64f(m::floor((self.f_hsh_938_0(((i_14_10207 as f64) * 4.1)) * 17.0)))));
            i_14_10207 = i_14_10207 + 1;
        }
        self.f_firs_988_0(&s_4_10230, 2046, 49, 30);
        self.f_firs_988_0(&s_4_10230, 2062, 49, 23);
        (Arr::<[f64; 2]>::of(vec![[320.0, 12.0], [735.0, 15.0], [985.0, 13.0], [1120.0, 16.0], [2130.0, 14.0], [2460.0, 8.0], [2700.0, 9.0], [2990.0, 15.0], [3700.0, 13.0], [4090.0, 14.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut a_6943: [f64; 2] = b0_; let mut n_6944: i64 = b1_;         self.f_bush_974(&s_4_10230, a_6943[0], 48, (a_6943[1] * 2.0), (a_6943[1] * 0.62), (if ((n_6944 % 2) != 0) { 36 } else { 35 }), (n_6944 + 3));
 });
        self.f_rect2_1001_1(&s_4_10230, self.g_STN_6419[0], 46, (self.g_STN_6419[1] - self.g_STN_6419[0]), 3, 29);
        self.f_hrow_972_3(&s_4_10230, self.g_STN_6419[0], 46, (self.g_STN_6419[1] - self.g_STN_6419[0]), 46);
        self.f_rect2_1001_0(&s_4_10230, 3270, 18, 122, 28, 13);
        self.f_rect2_1001_0(&s_4_10230, 3270, 40, 122, 6, 15);
        i_15_10208 = 0;;
        'l23: while (i_15_10208 < 6) {
            self.f_hrow_972_0(&s_4_10230, (3266 + (i_15_10208 * 2)), (17 - i_15_10208), (130 - (i_15_10208 * 4)), (if (i_15_10208 != 0) { 16 } else { 42 }));
            i_15_10208 = i_15_10208 + 1;
        }
        i_16_10209 = 0;;
        'l24: while (i_16_10209 < 6) {
            x_12_10172 = (3278 + (i_16_10209 * 19));;
            if (i_16_10209 == 3) {
                self.f_rect2_1001_0(&s_4_10230, x_12_10172, 26, 11, 20, 46);
                self.f_rect2_1001_0(&s_4_10230, (x_12_10172 + 1), 27, 9, 19, 18);
                self.f_rect2_1001_0(&s_4_10230, (x_12_10172 + 3), 29, 5, 7, 20);
            } else {
                self.f_rect2_1001_0(&s_4_10230, x_12_10172, 27, 11, 11, 46);
                self.f_rect2_1001_0(&s_4_10230, (x_12_10172 + 1), 28, 4, 9, (19 + (i_16_10209 % 4)));
                self.f_rect2_1001_0(&s_4_10230, (x_12_10172 + 6), 28, 4, 9, (19 + (i_16_10209 % 4)));
                self.f_hrow_972_0(&s_4_10230, (x_12_10172 - 1), 38, 13, 29);
                self.f_hrow_972_0(&s_4_10230, x_12_10172, 39, 11, 36);
            }
            i_16_10209 = i_16_10209 + 1;
        }
        x_13_10173 = 3258;;
        'l25: while (x_13_10173 < 3402) {
            self.f_put_961_0(&s_4_10230, x_13_10173, 22.0, 46);
            self.f_put_961_0(&s_4_10230, (x_13_10173 + 1), 22.0, 18);
            self.f_put_961_0(&s_4_10230, x_13_10173, 23.0, 46);
            x_13_10173 = (x_13_10173 + 2);;
        }
        self.f_rect2_1001_0(&s_4_10230, 3256, 19, 148, 3, 18);
        x_14_10174 = 3262;;
        'l26: while (x_14_10174 < 3402) {
            self.f_rect2_1001_0(&s_4_10230, x_14_10174, 22, 2, 24, 58);
            self.f_put_961_0(&s_4_10230, (x_14_10174 - 1), 23.0, 58);
            self.f_put_961_0(&s_4_10230, (x_14_10174 + 2), 23.0, 58);
            x_14_10174 = (x_14_10174 + 34);;
        }
        s_5_10231 = { let a_ = self.f_strip_960(510, 40, 49); self.g_L4_6397.set(a_.clone()); a_ };;
        i_17_10210 = 0;;
        'l27: while (i_17_10210 < 510) {
            q_9_10184 = ((m::max(0.0, (self.f_n1_949_0(((i_17_10210 as f64) / 17.0), 95) - 0.45)) * 1.8) * (0.6 + (0.8 * self.f_n1_949_0(((i_17_10210 as f64) / 2.3), 96))));;
            y_6_10160 = i64f(m::round((6.0 * q_9_10184)));;
            j_7_10218 = 0;;
            'l28: while (j_7_10218 < y_6_10160) {
                self.f_put_961_0(&s_5_10231, i_17_10210, ((48 - j_7_10218) as f64), (if (j_7_10218 == (y_6_10160 - 1)) { 5 } else { 44 }));
                j_7_10218 = j_7_10218 + 1;
            }
            i_17_10210 = i_17_10210 + 1;
        }
        self.g_PLF_6473.set(Ta::<u8>::new(4200.0));;
        self.g_PLN_6474.set(Ta::<u8>::new(4200.0));;
        self.g_WAT_6475.set(Ta::<u8>::new(4200.0));;
        k_5_10189 = 0;;
        'l29: while (k_5_10189 < 2) {
            x_15_10175 = 0;; i_18_10211 = 0;;
            'l30: while (x_15_10175 < 4200) {
                q_10_10185 = (90 + i64f(m::floor((self.f_hsh_938_0((((i_18_10211 as f64) * 3.7) + ((k_5_10189 * 51) as f64))) * 130.0))));;
                e_6_10194 = (Arr::<f64>::of(vec![1.0, 3.0, 5.0, 2.0, 4.0, 1.0, 5.0, 3.0, 6.0, 2.0])).get(((((i_18_10211 * 3) + (k_5_10189 * 4)) + i64f(m::floor((self.f_hsh_938_0((((i_18_10211 as f64) * 1.9) + (k_5_10189 as f64))) * 3.0)))) % 10));;
                j_8_10219 = 0;;
                'l31: while ((j_8_10219 < q_10_10185) && (x_15_10175 < 4200)) {
                    y_7_10161 = e_6_10194;;
                    if self.f_inR_992_2(x_15_10175, [1580.0, 2110.0], f64::NAN) {
                        y_7_10161 = ((if ((i32i(j_8_10219) & i32i(64)) != 0) { 1 } else { 2 }) as f64);;
                    }
                    if self.f_inR_992_2(x_15_10175, [1180.0, 1580.0], f64::NAN) {
                        y_7_10161 = ((if (k_5_10189 != 0) { 1 } else { 2 }) as f64);;
                    }
                    if self.f_inR_992_2(x_15_10175, [3010.0, 3460.0], f64::NAN) {
                        y_7_10161 = 8.0;;
                    }
                    if self.f_inR_992_2(x_15_10175, [3700.0, 4090.0], f64::NAN) {
                        y_7_10161 = ((if (k_5_10189 != 0) { 7 } else { 1 }) as f64);;
                    }
                    (if (k_5_10189 != 0) { self.g_PLN_6474.get() } else { self.g_PLF_6473.get() }).set(x_15_10175, y_7_10161);;
                    j_8_10219 = j_8_10219 + 1; x_15_10175 = x_15_10175 + 1;
                }
                i_18_10211 = i_18_10211 + 1;
            }
            k_5_10189 = k_5_10189 + 1;
        }
        x_16_10176 = 0;;
        'l32: while (x_16_10176 < 4200) {
            { let t0 = self.g_WAT_6475.get(); let t1 = x_16_10176; let t2 = (if self.f_inR_992_3(x_16_10176, self.g_LAKE_6418, (-10)) { 1 } else { (if self.f_inR_992_2(x_16_10176, self.g_LAKE_6418, f64::NAN) { 2 } else { (if self.f_inR_992_3(x_16_10176, self.g_BRG_6417, (-14)) { 3 } else { (if self.f_inR_992_3(x_16_10176, self.g_BRG_6417, (-4)) { 4 } else { (if self.f_inR_992_2(x_16_10176, [1395.0, 1435.0], f64::NAN) { 3 } else { 0 }) }) }) }) }); t0.seti(t1, t2); };
            x_16_10176 = x_16_10176 + 1;
        }
        self.g_ROWT_6481.set(Ta::<f32>::new(16.0));;
        i_19_10212 = 0;;
        'l33: while (i_19_10212 < 16) {
            self.g_ROWT_6481.r().seti(i_19_10212, (if (i_19_10212 < 8) { 0 } else { 1 }));;
            i_19_10212 = i_19_10212 + 1;
        }
        self.f_frost_1002();
        self.f_roomMap_1032();
    }

    fn f_fresh_1039(&self, pg_7312: Sym, hr_7313: f64) -> R<S7> {
        let mut i_7314: i64 = 0;
        let mut s_7315: R<S7> = <R<S7>>::u();
        let mut i_2_10521: i64 = 0;
        s_7315 = { let t0: R<S14> = R::new(S14 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S15> = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t3: Sym = pg_7312; let t4: f64 = 99.0; let t5: f64 = (vgf(&self.g_OPEN_6414.dg(pg_7312), hr_7313) + 0.001); let t6: f64 = 1e-9; let t7: f64 = (self.g_SC_6412.dg(pg_7312).v_.get() + 1e-9); let t8: f64 = 1e-9; let t9: f64 = 0.0; let t10: f64 = 0.0; let t11: f64 = 1e-9; let t12: f64 = 10.0; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: Arr<f64> = Arr::<f64>::of(vec![132.01, 132.01, 132.01, 132.01]); let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 0.0; let t19: f64 = 1e-9; let t20: f64 = 2.5; let t21: f64 = 1e-9; let t22: f64 = 0.0; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = (-9999.01); let t26: f64 = 60.01; let t27: f64 = (1.0 + 1e-9); let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 1e-9; let t31: f64 = 1e-9; let t32: f64 = 1e-9; let t33: f64 = 1e-9; R::new(S7 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), m_: JC::new(t15), sfr_: JC::new(<R<S18>>::u()) }) };
        i_7314 = 0;;
        'l1: while (i_7314 < 12) {
            { let t34 = s_7315.w_.get(); let t35 = self.g_PN_6413.get(i_7314); let t36 = { let t37 = s_7315.pr_.get(); let t38 = self.g_PN_6413.get(i_7314); let t39 = ((if (self.g_PN_6413.get(i_7314) == pg_7312) { 1 } else { 0 }) as f64); t37.ds(t38, t39); t39 }; t34.ds(t35, t36); };
            i_7314 = i_7314 + 1;
        }
        s_7315.h_.r().setf(hr_7313, 1.0);;
        i_2_10521 = 0;;
        'l2: while (i_2_10521 < 4) {
            if (self.st.replace(self.g_CLN_6465.get(i_2_10521), "2", "") == pg_7312) {
                s_7315.m_.r().set(i_2_10521, ((self.g_CLOUD_6462.dg(self.g_CLN_6465.get(i_2_10521))).x_.get() + 0.001));;
            }
            i_2_10521 = i_2_10521 + 1;
        }
        if (pg_7312 == Sym(138)) {
            s_7315.d[3].set(1e-9);;
            s_7315.d[7].set(1.0);;
        }
        return s_7315.clone();
    }

    fn f_clamp_936_1(&self, v_6547: f64, a_6548: i64, b_6549: i64) -> f64 {
        return (if (v_6547 < (a_6548 as f64)) { (a_6548 as f64) } else { (if (v_6547 > (b_6549 as f64)) { (b_6549 as f64) } else { v_6547 }) });
    }

    fn f_clamp_936_2(&self, v_6547: f64, a_6548: f64, b_6549: f64) -> f64 {
        return (if (v_6547 < a_6548) { a_6548 } else { (if (v_6547 > b_6549) { b_6549 } else { v_6547 }) });
    }

    fn f_sm_948(&self, q_6623: f64) -> f64 {
        let mut q_2_9996: f64 = f64::NAN;
        q_2_9996 = self.f_clamp_936_2(q_6623, 0.0, 1.0);;
        return ((q_2_9996 * q_2_9996) * (3.0 - (2.0 * q_2_9996)));
    }

    fn f_go_1040_0(&self, k_7316: Sym, to_7317: f64, up_7318: i64, dn_7319: i64, dly_7320: i64, first_7321: bool) -> f64 {
        if first_7321 {
            self.g_S_6424.r().ds(k_7316, to_7317);;
        } else {
            if (self.g_S_6424.r().dg(k_7316) < to_7317) {
                if (self.g_S_6424.r().d[0].get() > (dly_7320 as f64)) {
                    self.g_S_6424.r().ds(k_7316, m::min(to_7317, (self.g_S_6424.r().dg(k_7316) + (self.g_dt_6426.get() / (up_7318 as f64)))));;
                }
            } else {
                self.g_S_6424.r().ds(k_7316, m::max(to_7317, (self.g_S_6424.r().dg(k_7316) - (self.g_dt_6426.get() / (dn_7319 as f64)))));;
            }
        }
        return self.g_S_6424.r().dg(k_7316);
    }

    fn f_mixw_950(&self, f_6628: u16) -> f64 {
        let mut r_6629: f64 = f64::NAN;
        let mut i_6630: i64 = 0;
        let mut v_6631: f64 = f64::NAN;
        r_6629 = 0.0;
        i_6630 = 0;;
        'l1: while (i_6630 < 12) {
            if tr({ let a_ = self.g_w1_6427.r().dg(self.g_PN_6413.get(i_6630)); v_6631 = a_; a_ }) {
                r_6629 = (r_6629 + (self.call3(f_6628, &(self.g_SC_6412.dg(self.g_PN_6413.get(i_6630)))) * v_6631));;
            }
            i_6630 = i_6630 + 1;
        }
        return r_6629;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_951(&self, f_6632: &FnV<dyn Fn(&W, &R<S17>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6633: f64 = f64::NAN;
        let mut g_6634: f64 = f64::NAN;
        let mut b_6635: f64 = f64::NAN;
        let mut i_6636: i64 = 0;
        let mut j_6637: i64 = 0;
        let mut v_6638: f64 = f64::NAN;
        let mut e_6639: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6640: f64 = f64::NAN;
        let mut hw_6641: [f64; 3] = <[f64; 3]>::u();
        let mut c_6642: Arr<f64> = <Arr<f64>>::u();
        r_6633 = 0.0;
        g_6634 = 0.0;
        b_6635 = 0.0;
        hw_6641 = [self.g_D_6421.get(), self.g_U_6422.get(), self.g_N_6423.get()];
        i_6636 = 0;;
        'l1: while (i_6636 < 12) {
            if tr({ let a_ = self.g_w1_6427.r().dg(self.g_PN_6413.get(i_6636)); v_6638 = a_; a_ }) {
                e_6639 = (f_6632.f())(self, &(self.g_SC_6412.dg(self.g_PN_6413.get(i_6636))));;
                j_6637 = 0;;
                'l2: while (j_6637 < 3) {
                    if tr({ let a_ = (vg(&hw_6641, j_6637) * v_6638); q_6640 = a_; a_ }) {
                        c_6642 = self.f_C_1(&e_6639.get(j_6637));
                        r_6633 = (r_6633 + (c_6642.get(0) * q_6640));;
                        g_6634 = (g_6634 + (c_6642.get(1) * q_6640));;
                        b_6635 = (b_6635 + (c_6642.get(2) * q_6640));;
                    }
                    j_6637 = j_6637 + 1;
                }
            }
            i_6636 = i_6636 + 1;
        }
        return Arr::<f64>::of(vec![r_6633, g_6634, b_6635]);
    }

    fn f_mix_939(&self, a_6554: &Arr<f64>, b_6555: &Arr<f64>, t_6556: f64) -> Arr<f64> {
        let mut a_6554 = a_6554.clone();
        let mut b_6555 = b_6555.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6554.get(0) + ((b_6555.get(0) - a_6554.get(0)) * t_6556)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6554.get(1) + ((b_6555.get(1) - a_6554.get(1)) * t_6556)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6554.get(2) + ((b_6555.get(2) - a_6554.get(2)) * t_6556)) + 0.5)) | i32i(0)) as f64)]);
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

    fn f_make_595(&self, c_3777: &R<S22>) -> R<S18> {
        let mut f_3778: R<S18> = <R<S18>>::u();
        f_3778 = R::new(S18 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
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
        let mut i_2_8639: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8639 = (K_3783 - 1);;
        'l2: while (i_2_8639 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8639) * ((i_2_8639 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8639);;
            o_3795.set(i_2_8639, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8639 = i_2_8639 - 1;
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
        let mut j_2_8623: i64 = 0;
        let mut f_2_8624: f64 = f64::NAN;
        let mut g_2_8625: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8624 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8625 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8623 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8624)) + (l_g_NZ_3703.get((a_3745 + j_2_8623)) * f_2_8624)) * (1.0 - g_2_8625)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8624)) + (l_g_NZ_3703.get((b_3746 + j_2_8623)) * f_2_8624)) * g_2_8625));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S18>) {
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
        let mut m_3824: R<S23> = <R<S23>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8642: i64 = 0;
        let mut y_3_8643: i64 = 0;
        let mut y_4_8644: i64 = 0;
        let mut y_5_8645: i64 = 0;
        let mut y_6_8646: i64 = 0;
        let mut x_3_8648: i64 = 0;
        let mut x_4_8649: i64 = 0;
        let mut x_5_8650: i64 = 0;
        let mut d_3_8652: f64 = f64::NAN;
        let mut c_3_8654: i64 = 0;
        let mut c_4_8655: i64 = 0;
        let mut c_5_8656: i64 = 0;
        let mut b_3_8658: f64 = f64::NAN;
        let mut a_3_8660: f64 = f64::NAN;
        let mut a_4_8661: f64 = f64::NAN;
        let mut i_3_8663: i64 = 0;
        let mut i_4_8664: i64 = 0;
        let mut i_5_8665: i64 = 0;
        let mut p_3_8667: i64 = 0;
        let mut p_4_8668: f64 = f64::NAN;
        let mut j_3_8670: i64 = 0;
        let mut j_4_8671: i64 = 0;
        let mut q_3_8673: i64 = 0;
        let mut q_4_8674: f64 = f64::NAN;
        let mut g_3_8676: i64 = 0;
        let mut g_4_8677: f64 = f64::NAN;
        let mut g_5_8678: f64 = f64::NAN;
        let mut g_6_8679: f64 = f64::NAN;
        let mut g_7_8680: f64 = f64::NAN;
        let mut g_8_8681: f64 = f64::NAN;
        let mut e_3_8683: f64 = f64::NAN;
        let mut e_4_8684: R<S24> = <R<S24>>::u();
        let mut hi_3_8687: f64 = f64::NAN;
        let mut lo_3_8689: f64 = f64::NAN;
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
                g_3_8676 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8676, (a_3813 / d_3816));;
                    H_3822.set(g_3_8676, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8676, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8683 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8683 > 1.01) {
            i_3_8663 = 0;;
            'l5: while (i_3_8663 < A_3821.len()) {
                { let t0 = i_3_8663; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8663) - 0.45) * e_3_8683)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8663; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8663) - 0.4) * e_3_8683)), 0, 1); U_3823.set(t2, t3); };
                i_3_8663 = i_3_8663 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S23 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8648 = 0;;
        'l6: while (x_3_8648 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8648; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8648; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8642 = 0;;
            'l7: while (y_2_8642 < h_3806) {
                if (A_3821.get(((((y_2_8642 + 1) * s_3807) + x_3_8648) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8648) < 0) {
                        m_3824.ty_.r().seti(x_3_8648, y_2_8642);;
                    }
                    m_3824.by_.r().seti(x_3_8648, y_2_8642);;
                }
                y_2_8642 = y_2_8642 + 1;
            }
            x_3_8648 = x_3_8648 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_8664 = 0;;
        'l8: while (i_4_8664 < 2) {
            c_3_8654 = 0;; y_3_8643 = 1;;
            'l9: while (y_3_8643 <= h_3806) {
                if (A_3821.get(((y_3_8643 * s_3807) + (if (i_4_8664 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8654 = c_3_8654 + 1;
                }
                y_3_8643 = y_3_8643 + 1;
            }
            q_3_8673 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8664; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8654 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8654 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8684 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_8673 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8673 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8673 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8673 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8684.clone());
            d_3_8652 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8664 * 40) as f64));;
            x_4_8649 = 0;;
            'l10: while (x_4_8649 < q_3_8673) {
                u_3802 = (((x_4_8649 as f64) + 0.5) / (q_3_8673 as f64));;
                j_3_8670 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8649 as f64) * 1.35)))));;
                if (i_4_8664 != 0) {
                    j_3_8670 = ((w_3805 - 1) - j_3_8670);;
                }
                g_4_8677 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8660 = self.f_cl_590_2((m::pow(g_4_8677, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8649 as f64) * 0.17) / sx_3803) + d_3_8652), 3.0) * 2.0) + self.f_nz_591(((((x_4_8649 as f64) * 0.45) / sx_3803) + d_3_8652), 9.0))))), 0.05, 1);;
                a_4_8661 = (1.0 - ((1.0 - a_3_8660) * m::min(1.0, ((x_4_8649 as f64) / 3.0))));;
                b_3_8658 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8649 as f64) * 0.09) / sx_3803) + d_3_8652), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8644 = (h_3806 - 1);;
                'l11: while (y_4_8644 >= 0) {
                    if (A_3821.get(((((y_4_8644 + 1) * s_3807) + j_3_8670) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8644 as f64);;
                        }
                        lo_3826 = (y_4_8644 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8644 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8644 = y_4_8644 - 1;
                }
                if ((x_4_8649 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8649 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8684.m_.r().set(x_4_8649, (0.85 * m::min(1.0, (((x_4_8649 + 1) as f64) / 4.0))));;
                y_5_8645 = 0;;
                'l12: while (y_5_8645 < h_3806) {
                    'c12: {
                        g_5_8678 = (b_3_8658 + ((((y_5_8645 as f64) + 0.5) - b_3_8658) / (if ((y_5_8645 as f64) < b_3_8658) { a_4_8661 } else { (0.2 + (0.8 * a_4_8661)) })));;
                        p_3_8667 = i64f(m::floor(g_5_8678));;
                        if (((p_3_8667 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8667 > (-5))) {
                            p_3_8667 = 0;;
                        }
                        c_4_8655 = ((y_5_8645 * q_3_8673) + x_4_8649);;
                        if ((p_3_8667 < 0) || (p_3_8667 >= h_3806)) {
                            e_4_8684.k_.r().seti(c_4_8655, 0);;
                            break 'c12;
                        }
                        e_4_8684.p_.r().seti(c_4_8655, ((p_3_8667 * w_3805) + j_3_8670));;
                        g_6_8679 = ((0.5 + (self.f_nz_591((((((x_4_8649 as f64) * 0.1) / sx_3803) + ((y_5_8645 as f64) * 0.05)) + d_3_8652), ((((y_5_8645 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8649 as f64) * 0.31) / sx_3803) + d_3_8652), ((((y_5_8645 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8684.k_.get(); let t15 = c_4_8655; let t16 = self.f_cl_590_1((((g_6_8679 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8667 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8684.k_.get(); let t18 = c_4_8655; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8649 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8680 = self.f_cl_590_1((((p_3_8667 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8684.v_.get(); let t22 = c_4_8655; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8680)) + (0.4 * self.f_nz_591(((((x_4_8649 as f64) * 0.13) / sx_3803) + d_3_8652), ((((y_5_8645 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8664 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8645 = y_5_8645 + 1;
                }
                x_4_8649 = x_4_8649 + 1;
            }
            i_4_8664 = i_4_8664 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8665 = 0;;
        'l13: while (i_5_8665 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8665)) {
                y_6_8646 = 0;;
                'l14: while (y_6_8646 < h_3806) {
                    'c14: {
                        x_5_8650 = 0;;
                        'l15: while ((x_5_8650 < w_3805) && (A_3821.get((((y_6_8646 + 1) * s_3807) + (if (i_5_8665 != 0) { (w_3805 - x_5_8650) } else { (x_5_8650 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8646 * w_3805) + (if (i_5_8665 != 0) { ((w_3805 - 1) - x_5_8650) } else { x_5_8650 })), 1);;
                            x_5_8650 = x_5_8650 + 1;
                        }
                        if (x_5_8650 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8671 = 0;;
                        'l16: while ((j_4_8671 < 26) && ((x_5_8650 + j_4_8671) < w_3805)) {
                            c_5_8656 = (if (i_5_8665 != 0) { (((w_3805 - 1) - x_5_8650) - j_4_8671) } else { (x_5_8650 + j_4_8671) });;
                            g_8_8681 = ((0.45 + (self.f_nz_591(((((c_5_8656 as f64) * 0.09) / sx_3803) + ((i_5_8665 * 40) as f64)), ((((y_6_8646 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8656 as f64) * 0.3) / sx_3803), ((((y_6_8646 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8646 * w_3805) + c_5_8656); let t26 = m::max(m_3824.F_.r().get(((y_6_8646 * w_3805) + c_5_8656)), (1.0 - self.f_cl_590_1((((j_4_8671 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8681, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8646 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8656 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8646 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8671 = j_4_8671 + 1;
                        }
                    }
                    y_6_8646 = y_6_8646 + 1;
                }
            }
            i_5_8665 = i_5_8665 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8668 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8674 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8668) + (((v3_3801 - 0.5) * q_4_8674) * 0.4)));;
        lo_3_8689 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8687 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8689 = { let a_ = f_3796.rest_.get(); hi_3_8687 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8689, hi_3_8687))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S18>, w_3831: f64, t_3832: f64) -> R<S18> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S23> = <R<S23>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8690: f64 = f64::NAN;
        let mut p_2_8691: i64 = 0;
        let mut p_3_8692: f64 = f64::NAN;
        let mut p_4_8693: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8694: i64 = 0;
        let mut a_3_8695: f64 = f64::NAN;
        let mut u_2_8696: f64 = f64::NAN;
        let mut u_3_8697: f64 = f64::NAN;
        let mut u_4_8698: f64 = f64::NAN;
        let mut i_3_8700: i64 = 0;
        let mut k_3_8702: f64 = f64::NAN;
        let mut k_4_8703: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8690 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8690 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8690) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8690);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8690);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8690 < 0.004)) {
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
        if ((w_2_8690 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8690 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8694 = 0;;
            'l1: while (a_2_8694 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8694 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8691 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8691 > 0) && ((p_2_8691 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8691) - m_3838.ty_.r().geti(p_2_8691)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8694 = a_2_8694 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8692 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8692) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8692) as f64)) + (((m_3838.by_.r().getif(p_3_8692) - m_3838.ty_.r().getif(p_3_8692)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8695 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8693 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8693 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8700 = 0;;
            'l2: while (i_3_8700 < p_4_8693.len()) {
                'c2: {
                    u_2_8696 = (f_3830.ub_.get() - p_4_8693.at(i_3_8700)[0]);;
                    if (u_2_8696 < 0.0) {
                        break 'c2;
                    }
                    u_3_8697 = ((if (u_2_8696 < 0.07) { (u_2_8696 / 0.07) } else { m::exp(((-(u_2_8696 - 0.07)) * 4.2)) }) * p_4_8693.at(i_3_8700)[1]);;
                    if (u_3_8697 >= a_3_8695) {
                        a_3_8695 = u_3_8697;;
                        {  let t16 = ((if (((i_3_8700 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8700) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8700 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8700 = i_3_8700 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8698 = ((f_3830.ub_.get() - p_4_8693.at(1)[0]) - 0.03);;
                k_3_8702 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8698 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8698 < k_3_8702) { 1.0 } else { m::exp(((-(u_4_8698 - k_3_8702)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8703 = (self.f_cl_590_1(((w_2_8690 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8695 < 0.02) { 1e-9 } else { (a_3_8695 * k_4_8703) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8703)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_weather_1041(&self, pg_7322: Sym, hr_7323: f64, first_7324: bool) {
        let mut i_7325: i64 = 0;
        let mut n_7326: Sym = Sym(0);
        let mut q_7327: f64 = f64::NAN;
        let mut sum_7328: f64 = f64::NAN;
        let mut sf_7329: R<S18> = <R<S18>>::u();
        let mut q_2_10522: f64 = f64::NAN;
        let mut q_3_10523: f64 = f64::NAN;
        let mut q_4_10524: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10525: f64 = f64::NAN;
        let mut q_6_10526: f64 = f64::NAN;
        let mut q_7_10527: f64 = f64::NAN;
        let mut i_2_10528: i64 = 0;
        let mut i_3_10529: i64 = 0;
        let mut i_4_10530: i64 = 0;
        sum_7328 = 1e-9;
        if (self.g_S_6424.r().pg_.get() != pg_7322) {
            if ((((self.g_S_6424.r().pg_.get() == Sym(133)) || (self.g_S_6424.r().pg_.get() == Sym(139))) && (self.g_S_6424.r().d[0].get() > 6.0)) && ((pg_7322 == Sym(136)) || (pg_7322 == Sym(140)))) {
                self.g_S_6424.r().d[13].set(1.0);;
                self.g_S_6424.r().d[14].set(0.0);;
            } else {
                if ((pg_7322 != Sym(136)) && (pg_7322 != Sym(140))) {
                    self.g_S_6424.r().d[13].set(0.0);;
                }
            }
            self.g_S_6424.r().pg_.set(pg_7322);;
            self.g_S_6424.r().d[0].set(0.0);;
        }
        { let t0 = self.g_S_6424.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6426.get()); t0.d[0].set(t2);  };
        self.g_w1_6427.set(self.g_S_6424.r().w_.get());;
        self.g_pr_6428.set(self.g_S_6424.r().pr_.get());;
        q_7327 = (self.g_dt_6426.get() / 10.0);;
        i_7325 = 0;;
        'l1: while (i_7325 < 12) {
            n_7326 = self.g_PN_6413.get(i_7325);;
            self.g_w1_6427.r().ds(n_7326, (if (n_7326 == pg_7322) { m::min(1.0, (self.g_w1_6427.r().dg(n_7326) + q_7327)) } else { m::max(0.0, (self.g_w1_6427.r().dg(n_7326) - q_7327)) }));;
            sum_7328 = (sum_7328 + self.g_w1_6427.r().dg(n_7326));;
            self.g_pr_6428.r().ds(n_7326, (if (n_7326 == pg_7322) { (if (self.g_S_6424.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6428.r().dg(n_7326) + (self.g_dt_6426.get() / 8.0))) } else { self.g_pr_6428.r().dg(n_7326) }) } else { m::max(0.0, (self.g_pr_6428.r().dg(n_7326) - (self.g_dt_6426.get() / 6.0))) }));;
            i_7325 = i_7325 + 1;
        }
        i_2_10528 = 0;;
        'l2: while (i_2_10528 < 12) {
            { let t3 = self.g_w1_6427.get(); let t4 = self.g_PN_6413.get(i_2_10528); let t5 = t3.dg(t4); let t6 = (t5 / sum_7328); t3.ds(t4, t6);  };
            i_2_10528 = i_2_10528 + 1;
        }
        i_3_10529 = 0;;
        'l3: while (i_3_10529 < 3) {
            { let t7 = (self.g_S_6424.r().h_.get()); let t8 = i_3_10529; let t9 = self.f_clamp_936_1((self.g_S_6424.r().h_.r().get(i_3_10529) + ((if ((i_3_10529 as f64) == hr_7323) { self.g_dt_6426.get() } else { (-self.g_dt_6426.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10529 = i_3_10529 + 1;
        }
        q_2_10522 = ((self.g_S_6424.r().h_.r().get(0) + self.g_S_6424.r().h_.r().get(1)) + self.g_S_6424.r().h_.r().get(2));;
        self.g_D_6421.set(self.f_sm_948((self.g_S_6424.r().h_.r().get(0) / q_2_10522)));;
        self.g_U_6422.set(self.f_sm_948((self.g_S_6424.r().h_.r().get(1) / q_2_10522)));;
        self.g_N_6423.set(self.f_sm_948((self.g_S_6424.r().h_.r().get(2) / q_2_10522)));;
        q_3_10523 = ((self.g_D_6421.get() + self.g_U_6422.get()) + self.g_N_6423.get());;
        self.g_D_6421.set((self.g_D_6421.get() / q_3_10523));;
        self.g_U_6422.set((self.g_U_6422.get() / q_3_10523));;
        self.g_N_6423.set((self.g_N_6423.get() / q_3_10523));;
        self.g_cv_6444.set(self.f_go_1040_0(Sym(141), ((if (pg_7322 == Sym(135)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7324));;
        self.g_slu_6445.set(self.f_go_1040_0(Sym(142), ((if (pg_7322 == Sym(143)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7324));;
        self.g_fld_6446.set(self.f_go_1040_0(Sym(144), ((if (pg_7322 == Sym(139)) { 1 } else { 0 }) as f64), 14, 13, 4, first_7324));;
        self.g_wet_6447.set(self.f_go_1040_0(Sym(145), { let t10 = self.g_WETS_6542.dg(pg_7322); if tr(t10) { t10 } else { 0.0 } }, 10, 15, 4, first_7324));;
        self.g_ha_6450.set(self.f_go_1040_0(Sym(146), ((if (pg_7322 == Sym(147)) { 1 } else { 0 }) as f64), 11, 12, 5, first_7324));;
        let _ = self.f_go_1040_0(Sym(148), ((if (pg_7322 == Sym(137)) { 1 } else { 0 }) as f64), 5, 4, 2, first_7324);
        self.g_WD_6438.set(self.f_mixw_950(1042));;
        self.g_chop_6448.set(self.f_clamp_936_2(((self.g_WD_6438.get() - 0.3) * 1.4), 0.0, 1.0));;
        self.g_HZ_6434.set(self.f_mixw_950(1043));;
        self.g_SUN_6436.set(self.f_mixw_950(1044));;
        self.g_MOON_6437.set(self.f_mixw_950(1045));;
        self.g_SK_6429.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7334: f64 = b0_;         return self.f_mixc_951(&{ let m_7334 = m_7334.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S17>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S17>| -> Arr<Arr<f64>> { { let mut e_7335: R<S17> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7335.s_.r().at(0).getf(m_7334), e_7335.s_.r().at(1).getf(m_7334), e_7335.s_.r().at(2).getf(m_7334)]);
 } }); FnV::of(r_) });
 }));;
        self.g_WQ_6432.set(self.f_mixc_951(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S17>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S17>| -> Arr<Arr<f64>> { { let mut e_7336: R<S17> = a0_.clone();         return e_7336.q_.get();
 } }); FnV::of(r_) }));;
        self.g_AMB_6430.set(self.f_mixc_951(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S17>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S17>| -> Arr<Arr<f64>> { { let mut e_7337: R<S17> = a0_.clone();         return e_7337.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6431.set(self.f_mixc_951(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S17>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S17>| -> Arr<Arr<f64>> { { let mut e_7338: R<S17> = a0_.clone();         return e_7338.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6433.set(0.0);;
        i_4_10530 = 0;;
        'l4: while (i_4_10530 < 12) {
            q_4_10524 = (self.g_SC_6412.dg(self.g_PN_6413.get(i_4_10530))).l_.get();;
            self.g_LMP_6433.set((self.g_LMP_6433.get() + (self.g_w1_6427.r().dg(self.g_PN_6413.get(i_4_10530)) * (((q_4_10524[0] * self.g_D_6421.get()) + (q_4_10524[1] * self.g_U_6422.get())) + (q_4_10524[2] * self.g_N_6423.get())))));;
            i_4_10530 = i_4_10530 + 1;
        }
        self.g_NLIT_6443.set(self.f_clamp_936_2((((self.g_U_6422.get() * 0.9) + (self.g_N_6423.get() * 0.9)) + ((self.g_D_6421.get() * ((((self.g_w1_6427.r().d[0].get() + self.g_w1_6427.r().d[1].get()) + self.g_w1_6427.r().d[2].get()) + self.g_w1_6427.r().d[3].get()) + self.g_w1_6427.r().d[4].get())) * 0.75)), 0.0, 1.0));;
        self.g_HZC_6435.set(self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), 0.55));;
        self.g_LC_6439.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6440.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6441.set((if (self.g_N_6423.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6442.set(m::max(((self.g_U_6422.get() * self.g_SUN_6436.get()) * 0.9), ((self.g_N_6423.get() * self.g_MOON_6437.get()) * 0.6)));;
        if ((pg_7322 == Sym(134)) || (pg_7322 == Sym(138))) {
            { let t11 = self.g_S_6424.get(); let t12 = t11.d[15].get(); let t13 = (t12 - self.g_dt_6426.get()); t11.d[15].set(t13);  };
            if (self.g_S_6424.r().d[15].get() <= 0.0) {
                { let t14 = self.g_S_6424.get(); let t15 = t14.d[17].get(); let n_ = t15 + 1.0; t14.d[17].set(n_);  };
                { let t16 = self.g_S_6424.get(); let t17 = (5.1 + (self.f_hsh_938_0((self.g_S_6424.r().d[17].get() * 7.0)) * 2.0)); t16.d[15].set(t17); };
                self.g_S_6424.r().d[16].set(0.95);;
            }
        }
        self.g_S_6424.r().d[16].set(m::max(0.0, (self.g_S_6424.r().d[16].get() - self.g_dt_6426.get())));;
        q_5_10525 = (if (self.g_S_6424.r().d[16].get() > 0.6) { ((0.95 - self.g_S_6424.r().d[16].get()) / 0.35) } else { (self.g_S_6424.r().d[16].get() / 0.6) });;
        self.g_fl_6449.set((self.f_sm_948(q_5_10525) * (self.g_w1_6427.r().d[0].get() * 0.3)));;
        sf_7329 = { let t18 = self.g_S_6424.r().sfr_.get(); if t18.some() { t18 } else { { let t19 = self.g_S_6424.get(); let t20 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(149)), x0_: Cell::new(4.0), x1_: Cell::new(107.0), y0_: Cell::new(4.0), y1_: Cell::new(29.0), top_: Cell::new(6.0), base_: Cell::new(22.0), ground_: Cell::new(28.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(151)), free_: Cell::new([self.g_S_6424.r().d[8].get(), (self.g_S_6424.r().d[8].get() + 52.0)]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(150)) })); t19.sfr_.set(t20.clone()); t20 } } };
        if !tr(sf_7329.on_.get()) {
            sf_7329.free_.set([self.g_S_6424.r().d[8].get(), (self.g_S_6424.r().d[8].get() + 52.0)]);;
        }
        let _ = self.f_step_599(&sf_7329, self.g_w1_6427.r().d[5].get(), self.g_t_6425.get());
        self.g_fl_6449.set(m::max(self.g_fl_6449.get(), sf_7329.flash_.get()));;
        if (self.g_fl_6449.get() > 0.02) {
            { let t21 = self.g_SK_6429.get(); let t22 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6449.get() * 0.4)); t21.set(2, t22); };
            { let t23 = self.g_SK_6429.get(); let t24 = self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6449.get() * 0.14)); t23.set(1, t24); };
        }
        if (self.g_w1_6427.r().d[5].get() > 0.1) {
            self.g_RIA_6442.set(m::max(self.g_RIA_6442.get(), (self.g_w1_6427.r().d[5].get() * ((0.3 * (self.g_U_6422.get() + self.g_N_6423.get())) + (0.6 * self.g_fl_6449.get())))));;
        }
        { let t25 = self.g_S_6424.get(); let t26 = t25.d[14].get(); let t27 = (t26 + self.g_dt_6426.get()); t25.d[14].set(t27);  };
        q_6_10526 = { let t28 = { let t29 = { let t30 = self.g_S_6424.r().d[13].get(); if tr(t30) { ((self.g_S_6424.r().d[14].get() > 8.0) as i64 as f64) } else { t30 } }; if tr(t29) { ((self.g_S_6424.r().d[14].get() < 85.0) as i64 as f64) } else { t29 } }; if tr(t28) { ((hr_7323 == 0.0) as i64 as f64) } else { t28 } };;
        { let t31 = self.g_S_6424.get(); let t32 = self.f_clamp_936_2((self.g_S_6424.r().d[11].get() + (if tr(q_6_10526) { (self.g_dt_6426.get() / 7.0) } else { ((-self.g_dt_6426.get()) / 10.0) })), 0.0, 1.0); t31.d[11].set(t32); };
        q_7_10527 = { let t33 = { let t34 = self.g_S_6424.r().d[13].get(); if tr(t34) { ((self.g_S_6424.r().d[14].get() < 96.0) as i64 as f64) } else { t34 } }; if tr(t33) { ((hr_7323 == 0.0) as i64 as f64) } else { t33 } };;
        { let t35 = self.g_S_6424.get(); let t36 = self.f_clamp_936_2((self.g_S_6424.r().d[12].get() + (if tr(q_7_10527) { (self.g_dt_6426.get() / 1.5) } else { (if (self.g_S_6424.r().d[11].get() > 0.0) { 0.0 } else { ((-self.g_dt_6426.get()) / 14.0) }) })), 0.0, 1.0); t35.d[12].set(t36); };
    }

    fn f_wrap_956_2(&self, v_6660: f64, n_6661: i64) -> f64 {
        return (((v_6660 % (n_6661 as f64)) + (n_6661 as f64)) % (n_6661 as f64));
    }

    fn f_got_962_0(&self, s_6702: &R<S13>, x_6703: i64, y_6704: f64) -> i64 {
        let mut y_6704 = y_6704;
        y_6704 = (y_6704 - s_6702.y0_.get());;
        return (if ((y_6704 < 0.0) || (y_6704 >= s_6702.h_.get())) { 0 } else { s_6702.m_.r().getif(((y_6704 * s_6702.w_.get()) + self.f_wrap_956_0(x_6703, s_6702.w_.get()))) });
    }

    fn f_openSky_1037(&self, v_7299: f64) -> f64 {
        let mut q_7300: f64 = f64::NAN;
        let mut x_7301: i64 = 0;
        let mut i_7302: i64 = 0;
        let mut y_7303: i64 = 0;
        let mut n_7304: f64 = f64::NAN;
        let mut b_7305: f64 = f64::NAN;
        let mut r_7306: i64 = 0;
        b_7305 = 1000000000.0;
        r_7306 = 14;
        x_7301 = 9;;
        'l1: while (x_7301 < 14) {
            n_7304 = (((x_7301 - 10).abs() as f64) * 0.5);;
            i_7302 = 2;;
            'l2: while (i_7302 < 42) {
                y_7303 = 6;;
                'l3: while (y_7303 < 28) {
                    q_7300 = (if (y_7303 < 24) { 2.0 } else { 0.5 });;
                    if (self.f_got_962_0(&self.g_L0_6393.get(), (((x_7301 + i_7302) - 54) + i64f(m::round((v_7299 * 0.06)))), (y_7303 as f64)) != 0) {
                        n_7304 = (n_7304 + (q_7300 * 0.3));;
                    }
                    if (self.f_got_962_0(&self.g_L2_6395.get(), (((x_7301 + i_7302) - 54) + i64f(m::round((v_7299 * 0.36)))), (y_7303 as f64)) != 0) {
                        n_7304 = (n_7304 + q_7300);;
                    }
                    if (self.f_got_962_0(&self.g_L3_6396.get(), (((x_7301 + i_7302) - 54) + i64f(m::round(v_7299))), (y_7303 as f64)) != 0) {
                        n_7304 = (n_7304 + (q_7300 * 1.5));;
                    }
                    y_7303 = (y_7303 + 2);;
                }
                i_7302 = (i_7302 + 2);;
            }
            if (n_7304 < b_7305) {
                b_7305 = n_7304;;
                r_7306 = x_7301;;
            }
            x_7301 = (x_7301 + 2);;
        }
        return (r_7306 as f64);
    }

    fn f_aim_1038(&self, pg_7307: Sym, first_7308: bool) -> f64 {
        let mut i_7309: i64 = 0;
        let mut d_7310: f64 = f64::NAN;
        let mut b_7311: f64 = f64::NAN;
        b_7311 = 1000000000.0;
        if (pg_7307 != Sym(138)) {
            self.g_S_6424.r().d[6].set(0.0);;
            return self.g_SC_6412.dg(pg_7307).v_.get();
        }
        if !tr(self.g_S_6424.r().d[6].get()) {
            self.g_S_6424.r().d[6].set(1.0);;
            i_7309 = 0;;
            'l1: while (i_7309 < 7) {
                d_7310 = self.f_wrap_956_2((vg(&self.g_STOPS_6415, i_7309) - self.g_S_6424.r().d[1].get()), 4200);;
                if (first_7308 && (d_7310 > ((4200 - 1) as f64))) {
                    d_7310 = 0.0;;
                }
                if ((d_7310 < b_7311) && (first_7308 || (d_7310 > (((self.g_S_6424.r().d[3].get() * self.g_S_6424.r().d[3].get()) / 14.0) + 4.0)))) {
                    b_7311 = d_7310;;
                    self.g_S_6424.r().d[5].set(vg(&self.g_STOPS_6415, i_7309));;
                }
                i_7309 = i_7309 + 1;
            }
            self.g_S_6424.r().d[4].set(b_7311);;
            if (first_7308 || (self.g_w1_6427.r().d[5].get() < 0.08)) {
                { let t0 = self.g_S_6424.get(); let t1 = self.f_openSky_1037(self.g_S_6424.r().d[5].get()); t0.d[8].set(t1); };
            }
        }
        return (if (self.g_S_6424.r().d[4].get() > 0.02) { m::max(0.5, m::min(42.0, (m::sqrt((16.0 * self.g_S_6424.r().d[4].get())) + 0.6))) } else { 0.0 });
    }

    fn f_rel_985(&self, x_6867: f64) -> f64 {
        let mut x_2_10142: f64 = f64::NAN;
        x_2_10142 = (self.f_wrap_956_2(((x_6867 - self.g_V_6451.get()) + (4200.0 / 2.0)), 4200) - (4200.0 / 2.0));;
        return x_2_10142;
    }

    fn f_bump_1051(&self, x_7339: f64, r_7340: [f64; 2]) -> f64 {
        let mut L_7341: f64 = f64::NAN;
        let mut x_2_10532: f64 = f64::NAN;
        x_2_10532 = (if ((self.f_rel_985(r_7340[0]) < 0.0) && (self.f_rel_985(r_7340[1]) > 0.0)) { (-(self.f_rel_985(r_7340[0]))) } else { -1.0 });;
        L_7341 = (r_7340[1] - r_7340[0]);
        return (if (x_2_10532 < 0.0) { 0.0 } else { (self.f_sm_948((x_2_10532 / 130.0)) * self.f_sm_948(((L_7341 - x_2_10532) / 130.0))) });
    }

    fn f_clamp_936_3(&self, v_6547: f64, a_6548: i64, b_6549: f64) -> f64 {
        return (if (v_6547 < (a_6548 as f64)) { (a_6548 as f64) } else { (if (v_6547 > b_6549) { b_6549 } else { v_6547 }) });
    }

    fn f_gust_954(&self, x_6654: f64) -> f64 {
        let mut u_6655: f64 = f64::NAN;
        let mut n_6656: i64 = 0;
        u_6655 = (((self.g_t_6425.get() * 34.0) - x_6654) / 170.0);
        n_6656 = i64f(m::floor(u_6655));
        u_6655 = (u_6655 - (n_6656 as f64));;
        return self.f_clamp_936_1((0.2 + ((0.6 + (0.35 * self.f_hsh_938_0(((n_6656 as f64) * 3.1)))) * (if (u_6655 < 0.22) { self.f_sm_948((u_6655 / 0.22)) } else { self.f_sm_948(((1.0 - u_6655) / 0.6)) }))), 0, 1);
    }

    fn f_clamp_936_4(&self, v_6547: i64, a_6548: i64, b_6549: i64) -> i64 {
        return (if (v_6547 < a_6548) { a_6548 } else { (if (v_6547 > b_6549) { b_6549 } else { v_6547 }) });
    }

    fn f_scl_940(&self, c_6557: &Arr<f64>, k_6558: f64) -> Arr<f64> {
        let mut c_6557 = c_6557.clone();
        return Arr::<f64>::of(vec![(self.f_clamp_936_4((i32f(((c_6557.get(0) * k_6558) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_4((i32f(((c_6557.get(1) * k_6558) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_4((i32f(((c_6557.get(2) * k_6558) + 0.5)) | i32i(0)), 0, 255) as f64)]);
    }

    fn f_drive_1052(&self, pg_7342: Sym, hr_7343: f64, first_7344: bool) {
        let mut q_7345: f64 = f64::NAN;
        let mut a_7346: f64 = f64::NAN;
        let mut i_7347: i64 = 0;
        let mut v0_7348: f64 = f64::NAN;
        let mut k_7349: f64 = f64::NAN;
        let mut q_2_10533: f64 = f64::NAN;
        let mut q_3_10534: f64 = f64::NAN;
        let mut q_4_10535: i64 = 0;
        let mut q_5_10536: f64 = f64::NAN;
        let mut q_6_10537: f64 = f64::NAN;
        let mut q_7_10538: f64 = f64::NAN;
        let mut a_2_10539: f64 = f64::NAN;
        let mut i_2_10540: i64 = 0;
        q_7345 = self.f_aim_1038(pg_7342, first_7344);
        v0_7348 = self.g_S_6424.r().d[1].get();
        { let t0 = self.g_S_6424.get(); let t1 = t0.d[3].get(); let t2 = (t1 + self.f_clamp_936_2((q_7345 - self.g_S_6424.r().d[3].get()), (((-((if tr(self.g_S_6424.r().d[6].get()) { 14 } else { 6 }))) as f64) * self.g_dt_6426.get()), (((if tr(self.g_S_6424.r().d[6].get()) { 12 } else { 5 }) as f64) * self.g_dt_6426.get()))); t0.d[3].set(t2);  };
        if ((self.g_S_6424.r().d[3].get() < 0.02) && (q_7345 == 0.0)) {
            self.g_S_6424.r().d[3].set(0.0);;
        }
        a_7346 = (self.g_S_6424.r().d[3].get() * self.g_dt_6426.get());;
        if (tr(self.g_S_6424.r().d[6].get()) && !first_7344) {
            a_7346 = m::min(a_7346, self.g_S_6424.r().d[4].get());;
            { let t3 = self.g_S_6424.get(); let t4 = t3.d[4].get(); let t5 = (t4 - a_7346); t3.d[4].set(t5);  };
            if (self.g_S_6424.r().d[4].get() <= 0.02) {
                a_7346 = (a_7346 + self.g_S_6424.r().d[4].get());;
                self.g_S_6424.r().d[4].set(0.0);;
                self.g_S_6424.r().d[3].set(0.0);;
            }
        }
        { let t6 = self.g_S_6424.get(); let t7 = self.f_wrap_956_2((self.g_S_6424.r().d[1].get() + a_7346), 4200); t6.d[1].set(t7); };
        { let t8 = self.g_S_6424.get(); let t9 = t8.d[2].get(); let t10 = (t9 + a_7346); t8.d[2].set(t10);  };
        if (self.g_S_6424.r().d[2].get() > 1000000.0) {
            { let t11 = self.g_S_6424.get(); let t12 = t11.d[2].get(); let t13 = (t12 - 1000000.0); t11.d[2].set(t13);  };
        }
        self.g_V_6451.set(self.g_S_6424.r().d[1].get());;
        { let t14 = self.g_S_6424.get(); let t15 = self.f_clamp_936_2((self.g_S_6424.r().d[7].get() + ((if tr(self.g_S_6424.r().d[6].get()) { self.g_dt_6426.get() } else { (-self.g_dt_6426.get()) }) / 1.6)), 0.0, 1.0); t14.d[7].set(t15); };
        self.g_KA_6454.set(m::max(self.f_bump_1051(self.g_V_6451.get(), self.g_CURVES_6416.get(0)), self.f_bump_1051(self.g_V_6451.get(), self.g_CURVES_6416.get(1))));;
        self.g_YW_6453.set((i64f(m::round((20.0 * self.g_KA_6454.get()))) as f64));;
        self.g_OX_6455.set((54.0 + self.g_YW_6453.get()));;
        i_7347 = 0;;
        'l1: while (i_7347 < 3) {
            k_7349 = vg(&self.g_PASS_6420, i_7347);;
            if ((((v0_7348 < k_7349) && (self.g_V_6451.get() >= k_7349)) && !tr(self.g_S_6424.r().d[6].get())) && (self.g_S_6424.r().d[20].get() < -560.0)) {
                self.g_S_6424.r().d[20].set(((106 + 30) as f64));;
            }
            i_7347 = i_7347 + 1;
        }
        if (self.g_S_6424.r().d[20].get() > (((-560) - 100) as f64)) {
            { let t16 = self.g_S_6424.get(); let t17 = t16.d[20].get(); let t18 = (t17 - ((76.0 + (self.g_S_6424.r().d[3].get() * 0.6)) * self.g_dt_6426.get())); t16.d[20].set(t18);  };
        } else {
            self.g_S_6424.r().d[20].set((-9999.01));;
        }
        q_2_10533 = self.f_clamp_936_3((self.g_S_6424.r().d[3].get() / 22.0), 0, 1.2);;
        self.g_SWG_6457.set((((q_2_10533 * ((0.55 * m::sin((self.g_t_6425.get() * 1.55))) + (0.25 * m::sin(((self.g_t_6425.get() * 2.7) + 1.0))))) * ((1.0 + (1.1 * self.g_w1_6427.r().d[0].get())) + (0.3 * self.g_w1_6427.r().d[6].get()))) + (1.3 * self.g_KA_6454.get())));;
        self.g_RCK_6458.set((q_2_10533 * m::sin((self.g_t_6425.get() * 2.3))));;
        self.g_CRT_6459.set((self.g_S_6424.r().d[28].get() * self.f_clamp_936_1((0.3 + (0.8 * self.f_gust_954(60.0))), 0, 1)));;
        { let t19 = self.g_S_6424.get(); let t20 = t19.d[10].get(); let t21 = (t20 + (self.g_dt_6426.get() * (0.5 + (self.g_WD_6438.get() * 3.0)))); t19.d[10].set(t21);  };
        { let t22 = self.g_S_6424.get(); let t23 = self.f_wrap_956_2((self.g_S_6424.r().d[18].get() + (22.0 * self.g_dt_6426.get())), 2048); t22.d[18].set(t23); };
        { let t24 = self.g_S_6424.get(); let t25 = self.f_wrap_956_2((self.g_S_6424.r().d[19].get() + (46.0 * self.g_dt_6426.get())), 256); t24.d[19].set(t25); };
        { let t26 = self.g_S_6424.get(); let t27 = (self.f_wrap_956_2(((self.g_S_6424.r().d[21].get() + 100.0) + (5.0 * self.g_dt_6426.get())), 700) - 100.0); t26.d[21].set(t27); };
        i_2_10540 = 0;;
        'l2: while (i_2_10540 < 4) {
            q_3_10534 = self.g_S_6424.r().m_.r().get(i_2_10540);;
            if (self.st.replace(self.g_CLN_6465.get(i_2_10540), "2", "") == pg_7342) {
                if (q_3_10534 > 131.0) {
                    q_3_10534 = (-76.01);;
                }
                { let t28 = (self.g_S_6424.r().m_.get()); let t29 = i_2_10540; let t30 = (q_3_10534 + self.f_clamp_936_2(((self.g_CLOUD_6462.dg(self.g_CLN_6465.get(i_2_10540))).x_.get() - q_3_10534), (-14.0 * self.g_dt_6426.get()), (14.0 * self.g_dt_6426.get()))); t28.set(t29, t30); };
            } else {
                if (q_3_10534 < 131.5) {
                    self.g_S_6424.r().m_.r().set(i_2_10540, (q_3_10534 + (13.0 * self.g_dt_6426.get())));;
                }
            }
            i_2_10540 = i_2_10540 + 1;
        }
        q_4_10535 = (if (self.g_NT_6476.r().get(((63 * 128) + (i32i(i64f(m::floor(((self.g_V_6451.get() + self.g_S_6424.r().d[18].get()) / 24.0)))) & i32i(127)))) > 0.5) { 0 } else { 1 });;
        { let t31 = self.g_S_6424.get(); let t32 = self.f_lerp_937(1.0, { let t33 = self.g_S_6424.get(); let t34 = self.f_clamp_936_2(((if ((self.g_S_6424.r().d[29].get()).is_nan()) { 1.0 } else { self.g_S_6424.r().d[29].get() }) + ((if (q_4_10535 != 0) { self.g_dt_6426.get() } else { (-self.g_dt_6426.get()) }) / 1.2)), 0.0, 1.0); t33.d[29].set(t34); t34 }, self.g_w1_6427.r().d[7].get()); t31.d[22].set(t32); };
        a_2_10539 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_TUN_6400[0]) * 2.2));;
        q_5_10536 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_TUN_6400[1]) * 2.2));;
        self.g_TN_6456.set(self.f_clamp_936_2(((m::min(106.0, q_5_10536) - m::max(4.0, a_2_10539)) / ((106 - 4) as f64)), 0.0, 1.0));;
        { let t35 = self.g_S_6424.get(); let t36 = (if first_7344 { self.g_TN_6456.get() } else { (self.g_S_6424.r().d[9].get() + self.f_clamp_936_2((self.g_TN_6456.get() - self.g_S_6424.r().d[9].get()), ((-self.g_dt_6426.get()) * 1.4), (self.g_dt_6426.get() * 1.4))) }); t35.d[9].set(t36); };
        q_6_10537 = self.g_S_6424.r().d[9].get();;
        if (q_6_10537 > 0.01) {
            self.g_LMP_6433.set(m::max(self.g_LMP_6433.get(), self.f_lerp_937(self.g_LMP_6433.get(), 0.95, q_6_10537)));;
            self.g_DAMB_6431.set(self.f_mix_939(&self.g_DAMB_6431.get(), &Arr::of(vec![140.0, 136.0, 176.0]), (q_6_10537 * ((0.85 * self.g_D_6421.get()) + (0.4 * self.g_U_6422.get())))));;
            self.g_RIA_6442.set((self.g_RIA_6442.get() * (1.0 - q_6_10537)));;
        }
        q_7_10538 = ((self.g_w1_6427.r().d[7].get() * (1.0 - self.g_S_6424.r().d[22].get())) * ((0.12 * self.g_D_6421.get()) + (0.12 * (self.g_U_6422.get() + self.g_N_6423.get()))));;
        if (q_7_10538 > 0.01) {
            self.g_DAMB_6431.set(self.f_scl_940(&self.g_DAMB_6431.get(), (1.0 - q_7_10538)));;
        }
        self.g_RC_6440.set(<NMap<NMap<Arr<f64>>>>::of());;
    }

    fn f_A_952(&self, col_6643: &Arr<f64>, z_6644: f64) -> Arr<f64> {
        let mut k_6645: f64 = f64::NAN;
        let mut m_6646: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6647: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10004: Arr<f64> = <Arr<f64>>::u();
        k_6645 = { let t0 = z_6644; if tr(t0) { t0 } else { 0.0 } };
        m_6646 = { let t1 = self.g_LC_6439.r().get(k_6645); if t1.some() { t1 } else { { let t2 = self.g_LC_6439.get(); let t3 = k_6645; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6647 = m_6646.get(ckey(&col_6643.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6647.clone().some() {
            return e_6647.clone();
        }
        e_2_10004 = self.f_C_1(&col_6643);;
        return { let t5 = col_6643.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10004.get(0) * self.g_AMB_6430.r().get(0)) / 255.0), ((e_2_10004.get(1) * self.g_AMB_6430.r().get(1)) / 255.0), ((e_2_10004.get(2) * self.g_AMB_6430.r().get(2)) / 255.0)]), &self.g_HZC_6435.get(), self.f_clamp_936_2(((self.g_HZ_6434.get() * (0.36 + (0.64 * k_6645))) + (k_6645 * 0.36)), 0.0, 0.94)); m_6646.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_tones_982(&self, k_6829: i64, z_6830: f64) -> Ta<f64> {
        let mut P_6831: Ta<f64> = <Ta<f64>>::u();
        let mut i_6832: i64 = 0;
        let mut c_6833: Arr<f64> = <Arr<f64>>::u();
        let mut q_6834: f64 = f64::NAN;
        let mut wh_6835: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6836: f64 = f64::NAN;
        let mut on_6837: f64 = f64::NAN;
        let mut lx_6838: bool = false;
        let mut r_6839: f64 = f64::NAN;
        P_6831 = { let t0 = self.g_PB_6471.get(k_6829); if t0.some() { t0 } else { { let t1 = k_6829; let t2 = Ta::<f64>::new(((62 * 3) as f64)); self.g_PB_6471.set(t1, t2.clone()); t2 } } };
        wh_6835 = self.f_A_952(&Arr::of(vec![246.0, 249.0, 255.0]), z_6830);
        sn_6836 = self.f_sm_948(self.g_cv_6444.get());
        lx_6838 = (self.g_N_6423.get() > self.g_U_6422.get());
        r_6839 = (self.g_RIA_6442.get() * (1.0 - (0.6 * self.g_HZ_6434.get())));
        i_6832 = 1;;
        'l1: while (i_6832 < 62) {
            c_6833 = self.f_A_952(&self.g_BASE_6467.get(i_6832), z_6830);;
            if (((self.g_U_6422.get() > 0.01) && (i_6832 > 49)) && (i_6832 < 54)) {
                c_6833 = self.f_mix_939(&c_6833, &self.f_A_952(&self.g_BASE_6467.get((i32i(i_6832) ^ i32i(1))), z_6830), self.g_U_6422.get());;
            }
            q_6834 = (self.g_SNOWY_6468.get(i_6832) * m::max(m::max(sn_6836, (self.g_slu_6445.get() * 0.5)), (self.g_ha_6450.get() * 0.4)));;
            if (q_6834 > 0.0) {
                c_6833 = self.f_mix_939(&c_6833, &wh_6835, q_6834);;
            }
            if ((i_6832 > 18) && (i_6832 < 23)) {
                on_6837 = (self.f_sm_948(self.f_clamp_936_2((((self.g_NLIT_6443.get() - 0.12) - (((i_6832 - 19) as f64) * 0.13)) / 0.16), 0.0, 1.0)) * (1.0 - (self.g_HZ_6434.get() * 0.45)));;
                c_6833 = self.f_mix_939(&c_6833, &Arr::of(vec![255.0, 212.0, 104.0]), on_6837);;
            } else {
                if ((i_6832 == 9) || (i_6832 == 40)) {
                    if !lx_6838 {
                        c_6833 = self.f_mix_939(&c_6833, &self.g_RIM_6441.get(), (0.7 * r_6839));;
                    }
                } else {
                    if ((i_6832 == 10) || (i_6832 == 41)) {
                        if lx_6838 {
                            c_6833 = self.f_mix_939(&c_6833, &self.g_RIM_6441.get(), (0.7 * r_6839));;
                        }
                    } else {
                        if (i_6832 == 52) {
                            c_6833 = self.f_mix_939(&c_6833, &self.g_RIM_6441.get(), (0.75 * r_6839));;
                        } else {
                            if (i_6832 == 50) {
                                c_6833 = self.f_mix_939(&c_6833, &self.g_RIM_6441.get(), (0.35 * r_6839));;
                            }
                        }
                    }
                }
            }
            P_6831.set((i_6832 * 3), c_6833.get(0));;
            P_6831.set(((i_6832 * 3) + 1), c_6833.get(1));;
            P_6831.set(((i_6832 * 3) + 2), c_6833.get(2));;
            i_6832 = i_6832 + 1;
        }
        return P_6831.clone();
    }

    fn f_rect_941_0(&self, x_6559: i64, y_6560: i64, w_6561: i64, h_6562: i64, c_6563: &Arr<f64>, a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563.clone();
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (x_6559 as f64);
        y0_6566 = (y_6560 as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563.get(0);
        g_6573 = c_6563.get(1);
        b_6574 = c_6563.get(2);
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6580: i64, y_6581: i64, w_6582: i64, c_6583: &Arr<f64>, a_6584: f64) {
        self.f_rect_941_0(x_6580, y_6581, w_6582, 1, &c_6583, a_6584);
    }

    fn f_px_942_0(&self, x_6575: i64, y_6576: i64, c_6577: [f64; 3], a_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6577 = c_6577;
        let mut p_6579: i64 = 0;
        let mut x_2_9979: i64 = 0;
        let mut y_2_9980: i64 = 0;
        x_2_9979 = x_6575;;
        y_2_9980 = y_6576;;
        if (((((x_2_9979 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9979 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9980 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9980 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6579 = (((y_2_9980 * 128) + x_2_9979) * 3);
        if (a_6578.is_nan() || (a_6578 >= 1.0)) {
            l_g_fb_5.set(p_6579, c_6577[0]);;
            l_g_fb_5.set((p_6579 + 1), c_6577[1]);;
            l_g_fb_5.set((p_6579 + 2), c_6577[2]);;
        } else {
            if (a_6578 > 0.0) {
                { let t0 = p_6579; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6577[0] - (l_g_fb_5.geti(p_6579) as f64)) * a_6578)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6579 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6577[1] - (l_g_fb_5.geti((p_6579 + 1)) as f64)) * a_6578)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6579 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6577[2] - (l_g_fb_5.geti((p_6579 + 2)) as f64)) * a_6578)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_glow_947_0(&self, cx_6611: i64, cy_6612: i64, r_6613: i64, col_6614: &Arr<f64>, a_6615: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6616: i64 = 0;
        let mut j_6617: i64 = 0;
        let mut d_6618: i64 = 0;
        let mut x_6619: i64 = 0;
        let mut y_6620: i64 = 0;
        let mut p_6621: i64 = 0;
        let mut r2_6622: i64 = 0;
        let mut cx_2_9987: i64 = 0;
        let mut cy_2_9988: i64 = 0;
        let mut col_2_9989: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9993: f64 = f64::NAN;
        if (a_6615 < 0.02) {
            return;
        }
        col_2_9989 = self.f_C_1(&col_6614);;
        cx_2_9987 = cx_6611;;
        cy_2_9988 = cy_6612;;
        r2_6622 = (r_6613 * r_6613);
        j_6617 = (-r_6613);;
        'l1: while (j_6617 <= r_6613) {
            'c1: {
                y_6620 = (cy_2_9988 + j_6617);;
                if ((y_6620 < 0) || (y_6620 >= 64)) {
                    break 'c1;
                }
                i_6616 = (-r_6613);;
                'l2: while (i_6616 <= r_6613) {
                    'c2: {
                        x_6619 = (cx_2_9987 + i_6616);;
                        d_6618 = ((i_6616 * i_6616) + (j_6617 * j_6617));;
                        if (((d_6618 > r2_6622) || (x_6619 < 0)) || (x_6619 >= 128)) {
                            break 'c2;
                        }
                        d_2_9993 = (a_6615 * (1.0 - (m::sqrt((d_6618 as f64)) / (r_6613 as f64))));;
                        p_6621 = (((y_6620 * 128) + x_6619) * 3);;
                        l_g_fb_5.set(p_6621, m::min(255.0, ((l_g_fb_5.geti(p_6621) as f64) + (col_2_9989.get(0) * d_2_9993))));;
                        l_g_fb_5.set((p_6621 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6621 + 1)) as f64) + (col_2_9989.get(1) * d_2_9993))));;
                        l_g_fb_5.set((p_6621 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6621 + 2)) as f64) + (col_2_9989.get(2) * d_2_9993))));;
                    }
                    i_6616 = i_6616 + 1;
                }
            }
            j_6617 = j_6617 + 1;
        }
    }

    fn f_disc_945_0(&self, cx_6590: i64, cy_6591: i64, r_6592: i64, c_6593: &Arr<f64>, a_6594: f64) {
        let mut rr_6595: f64 = f64::NAN;
        let mut j_6596: i64 = 0;
        let mut i_6597: i64 = 0;
        rr_6595 = (((r_6592 * r_6592) as f64) + ((r_6592 as f64) * 0.6));
        j_6596 = (-r_6592);;
        'l1: while (j_6596 <= r_6592) {
            i_6597 = r_6592;;
            'l2: while ((((i_6597 * i_6597) + (j_6596 * j_6596)) as f64) > rr_6595) {
                i_6597 = i_6597 - 1;
            }
            self.f_rect_941_0((cx_6590 - i_6597), (cy_6591 + j_6596), ((i_6597 * 2) + 1), 1, &c_6593, a_6594);
            j_6596 = j_6596 + 1;
        }
    }

    fn f_rect_941_1(&self, x_6559: i64, y_6560: i64, w_6561: i64, h_6562: i64, c_6563: [f64; 3], a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563;
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (x_6559 as f64);
        y0_6566 = (y_6560 as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563[0];
        g_6573 = c_6563[1];
        b_6574 = c_6563[2];
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_poly_955_1(&self, p_6657: &Arr<[f64; 2]>, x_6658: i64) -> f64 {
        let mut i_6659: i64 = 0;
        i_6659 = 1;
        'l1: while (i_6659 < p_6657.len()) {
            if ((x_6658 as f64) <= p_6657.at(i_6659)[0]) {
                return self.f_lerp_937(p_6657.at((i_6659 - 1))[1], p_6657.at(i_6659)[1], (((x_6658 as f64) - p_6657.at((i_6659 - 1))[0]) / (p_6657.at(i_6659)[0] - p_6657.at((i_6659 - 1))[0])));
            }
            i_6659 = i_6659 + 1;
        }
        return p_6657.at((p_6657.len() - 1))[1];
    }

    fn f_vl_944_0(&self, x_6585: i64, y_6586: i64, h_6587: i64, c_6588: &Arr<f64>, a_6589: f64) {
        self.f_rect_941_0(x_6585, y_6586, 1, h_6587, &c_6588, a_6589);
    }

    fn f_mass_957(&self, x0_6662: i64, m_6663: &R<S20>, hi_6664: &Arr<f64>, md_6665: &Arr<f64>, lo_6666: &Arr<f64>, n_6667: f64) {
        let mut x_6668: i64 = 0;
        let mut a_6669: i64 = 0;
        let mut b_6670: i64 = 0;
        let mut w_6671: f64 = f64::NAN;
        let mut h_6672: i64 = 0;
        let mut a_3_10007: i64 = 0;
        w_6671 = m_6663.t_.r().at((m_6663.t_.r().len() - 1))[0];
        x_6668 = 0;;
        'l1: while ((x_6668 as f64) <= w_6671) {
            'c1: {
                if (((x0_6662 + x_6668) < 0) || ((x0_6662 + x_6668) >= 128)) {
                    break 'c1;
                }
                a_6669 = i64f(m::round(((self.f_poly_955_1(&m_6663.t_.get(), x_6668) + (3.4 * (self.f_n1_949_1(((x_6668 as f64) / 2.7), (n_6667 + 2.0)) - 0.5))) + (2.0 * (self.f_n1_949_1(((x_6668 as f64) / 7.0), (n_6667 + 4.0)) - 0.5)))));;
                b_6670 = i64f(m::round(((self.f_poly_955_1(&m_6663.b_.get(), x_6668) + (1.5 * self.f_n1_949_1(((x_6668 as f64) / 9.0), n_6667))) + (2.4 * (self.f_n1_949_1(((x_6668 as f64) / 3.3), (n_6667 + 6.0)) - 0.5)))));;
                if ((x_6668 < 7) || ((x_6668 as f64) > (w_6671 - 7.0))) {
                    if (self.f_n1_949_1(((x_6668 as f64) / 1.6), (n_6667 + 8.0)) < 0.36) {
                        break 'c1;
                    }
                }
                h_6672 = (b_6670 - a_6669);;
                if (h_6672 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0((x0_6662 + x_6668), a_6669, h_6672, &md_6665, f64::NAN);
                self.f_vl_944_0((x0_6662 + x_6668), a_6669, h_6672.min((if (h_6672 > 7) { 3 } else { (if (h_6672 > 3) { 2 } else { 1 }) })), &hi_6664, f64::NAN);
                if (h_6672 > 3) {
                    a_3_10007 = 1.max(i64f(m::round(((h_6672 as f64) * 0.3))));;
                    self.f_vl_944_0((x0_6662 + x_6668), (b_6670 - a_3_10007), a_3_10007, &lo_6666, f64::NAN);
                }
            }
            x_6668 = x_6668 + 1;
        }
    }

    fn f_streaks_959(&self, n_6682: i64, a_6683: f64, col_6684: &Arr<f64>, y0_6685: i64, y1_6686: i64, th_6687: f64, sd_6688: i64) {
        let mut i_6689: i64 = 0;
        let mut L_6690: f64 = f64::NAN;
        let mut x_6691: f64 = f64::NAN;
        let mut y_6692: f64 = f64::NAN;
        let mut b_6693: i64 = 0;
        let mut c_6694: f64 = f64::NAN;
        i_6689 = 0;
        'l1: while (i_6689 < n_6682) {
            L_6690 = (44.0 + (self.f_hsh_938_1(((i_6689 * 3) + sd_6688)) * 46.0));
            x_6691 = (self.f_wrap_956_2(((((i_6689 * 57) as f64) + (self.f_hsh_938_1((i_6689 + sd_6688)) * 40.0)) + (self.g_S_6424.r().d[10].get() * (1.2 + (self.f_hsh_938_1((i_6689 * 7)) * 1.1)))), 214) - 84.0);
            y_6692 = ((y0_6685 as f64) + (((y1_6686 - y0_6685) as f64) * self.f_hsh_938_0((((i_6689 as f64) * 5.3) + (sd_6688 as f64)))));
            b_6693 = 0;;
            'l2: while ((b_6693 as f64) < L_6690) {
                c_6694 = ((th_6687 * m::pow(m::sin((((b_6693 as f64) / L_6690) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949_0(((b_6693 as f64) / 9.0), (i_6689 + sd_6688))));;
                if (c_6694 > 0.4) {
                    self.f_vl_944_0(i64f(m::round((x_6691 + (b_6693 as f64)))), i64f(m::round(y_6692)), i64f(m::round(c_6694)), &col_6684, a_6683);
                }
                b_6693 = b_6693 + 1;
            }
            i_6689 = i_6689 + 1;
        }
    }

    fn f_sheet_958(&self, n_6673: Sym, a_6674: f64, c_6675: &Arr<f64>, c2_6676: &Arr<f64>, amp_6677: i64) {
        let mut p_6678: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6679: i64 = 0;
        let mut y_6680: i64 = 0;
        let mut u_6681: i64 = 0;
        p_6678 = self.g_EDGEP_6463.dg(n_6673);
        if (a_6674 < 0.02) {
            return;
        }
        x_6679 = 0;;
        'l1: while (x_6679 < 128) {
            'c1: {
                y_6680 = i64f(m::round(((self.f_poly_955_1(&p_6678, x_6679) + ((amp_6677 as f64) * (self.f_n1_949_0((((x_6679 as f64) + (self.g_S_6424.r().d[10].get() * 1.6)) / 17.0), 31) - 0.5))) - ((1.0 - self.f_sm_948(a_6674)) * 30.0))));;
                if (y_6680 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6679, 0, y_6680, &c_6675, f64::NAN);
                u_6681 = i64f(m::round((2.0 + (2.0 * self.f_n1_949_0((((x_6679 as f64) + self.g_S_6424.r().d[10].get()) / 23.0), 9)))));;
                self.f_vl_944_0(x_6679, (y_6680 - u_6681), u_6681, &c2_6676, f64::NAN);
            }
            x_6679 = x_6679 + 1;
        }
    }

    fn f_sky_978(&self) {
        let mut y_6806: i64 = 0;
        let mut x_6807: i64 = 0;
        let mut q_6808: f64 = f64::NAN;
        let mut c_6809: Arr<f64> = <Arr<f64>>::u();
        let mut i_6810: i64 = 0;
        let mut a_6811: f64 = f64::NAN;
        let mut hi_6812: Arr<f64> = <Arr<f64>>::u();
        let mut md_6813: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6814: Arr<f64> = <Arr<f64>>::u();
        let mut m_6815: R<S20> = <R<S20>>::u();
        let mut n_6816: Sym = Sym(0);
        let mut yy_6817: i64 = 0;
        let mut y_2_10102: i64 = 0;
        let mut y_3_10103: i64 = 0;
        let mut y_4_10104: i64 = 0;
        let mut q_3_10106: f64 = f64::NAN;
        let mut q_4_10107: f64 = f64::NAN;
        let mut a_2_10109: f64 = f64::NAN;
        let mut a_3_10110: f64 = f64::NAN;
        let mut a_4_10111: f64 = f64::NAN;
        let mut a_5_10112: f64 = f64::NAN;
        let mut a_6_10113: f64 = f64::NAN;
        let mut i_3_10115: i64 = 0;
        let mut x_3_10117: i64 = 0;
        let mut x_4_10118: i64 = 0;
        let mut x_5_10119: i64 = 0;
        yy_6817 = i64f(m::round((self.g_YW_6453.get() * 0.7)));
        y_6806 = 4;;
        'l1: while (y_6806 < 32) {
            q_6808 = ((((y_6806 - 3) as f64) / ((28 - 3) as f64)) * 2.0);;
            c_6809 = (if (q_6808 < 1.0) { self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), q_6808) } else { self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), m::min(1.0, (q_6808 - 1.0))) });;
            self.f_hl_943_0(4, y_6806, ((106 - 4) + 1), &c_6809, f64::NAN);
            y_6806 = y_6806 + 1;
        }
        a_6811 = (self.g_N_6423.get() * self.f_clamp_936_1((((self.g_w1_6427.r().d[8].get() + (self.g_w1_6427.r().d[7].get() * 0.7)) + (self.g_w1_6427.r().d[6].get() * 0.8)) + (self.g_w1_6427.r().d[9].get() * 0.3)), 0, 1));;
        if (a_6811 > 0.05) {
            i_6810 = 0;;
            'l2: while (i_6810 < 34) {
                x_6807 = (4 + i64f(m::floor(self.f_wrap_956_2(((self.f_hsh_938_0((((i_6810 as f64) * 17.3) + 4.0)) * 150.0) + (yy_6817 as f64)), 150))));;
                if (x_6807 < 106) {
                    self.f_px_942_0(x_6807, (4 + i64f(m::floor((self.f_hsh_938_0((((i_6810 as f64) * 29.7) + 8.0)) * 17.0)))), (if ((i_6810 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6811 * ((0.35 + (0.4 * self.f_hsh_938_1(i_6810))) + (0.15 * m::sin(((self.g_t_6425.get() * 0.8) + (i_6810 as f64)))))));
                }
                i_6810 = i_6810 + 1;
            }
        }
        a_2_10109 = ((self.g_SUN_6436.get() * self.f_clamp_936_1((1.9 - (2.0 * self.g_N_6423.get())), 0, 1)) * (1.0 - self.f_sm_948((self.g_w1_6427.r().d[5].get() * 2.0))));;
        x_3_10117 = (i64f(m::round(self.f_lerp_937(74.0, 53.0, self.f_sm_948((self.g_U_6422.get() + self.g_N_6423.get()))))) + yy_6817);;
        y_2_10102 = i64f(m::round((((self.f_lerp_937(12.0, 19.0, self.f_sm_948((self.g_U_6422.get() + self.g_N_6423.get()))) + (self.g_N_6423.get() * 34.0)) - ((40.0 * self.f_sm_948(self.g_S_6424.r().d[12].get())) * self.g_D_6421.get())) - ((1.0 - self.f_clamp_936_1(((self.g_SUN_6436.get() - 0.2) * 2.5), 0, 1)) * ((if (self.g_D_6421.get() > 0.5) { 30 } else { (-16) }) as f64)))));;
        if (a_2_10109 > 0.02) {
            self.f_glow_947_0(x_3_10117, y_2_10102, (if (self.g_U_6422.get() > 0.3) { 28 } else { 13 }), &self.f_mix_939(&Arr::of(vec![255.0, 240.0, 176.0]), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 152.0, 64.0]), 0.5), self.g_U_6422.get()), ((0.24 + (0.2 * self.g_U_6422.get())) * a_2_10109));
            self.f_disc_945_0(x_3_10117, y_2_10102, (4 + i64f(m::round(self.g_U_6422.get()))), &self.f_mix_939(&self.g_SK_6429.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 246.0, 176.0]), &Arr::of(vec![255.0, 250.0, 220.0]), self.g_U_6422.get()), self.f_clamp_936_2((a_2_10109 * 1.4), 0.0, 1.0)), f64::NAN);
        }
        q_3_10106 = self.f_clamp_936_1(((self.g_N_6423.get() * 2.0) - 1.0), 0, 1);;
        if ((q_3_10106 * self.g_MOON_6437.get()) > 0.03) {
            x_4_10118 = (82 + yy_6817);;
            y_3_10103 = (11 + i64f(m::round(((1.0 - q_3_10106) * 22.0))));;
            self.f_glow_947_0(x_4_10118, y_3_10103, 15, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.36 * q_3_10106) * self.g_MOON_6437.get()) * (1.0 - self.f_sm_948((self.g_w1_6427.r().d[5].get() * 2.0)))));
            self.f_disc_945_0(x_4_10118, y_3_10103, 4, &self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_2((self.g_MOON_6437.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6427.r().d[5].get() * 2.0))));
            if ((self.g_MOON_6437.get() > 0.6) && (self.g_w1_6427.r().d[5].get() < 0.2)) {
                self.f_rect_941_1((x_4_10118 - 1), (y_3_10103 - 2), 2, 2, [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_942_0((x_4_10118 - 2), (y_3_10103 + 1), [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_942_0((x_4_10118 + 2), (y_3_10103 + 1), [236.0, 228.0, 204.0], f64::NAN);
            }
        }
        hi_6812 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.6), self.g_U_6422.get()), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6423.get());;
        md_6813 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![236.0, 246.0, 250.0])), &self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![184.0, 116.0, 120.0]), 0.5), self.g_U_6422.get()), &self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), 0.5), self.g_N_6423.get());;
        lo_6814 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![188.0, 216.0, 236.0])), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 144.0, 104.0]), 0.45), self.g_U_6422.get()), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.8), self.g_N_6423.get());;
        i_3_10115 = 0;;
        'l3: while (i_3_10115 < 4) {
            'c3: {
                n_6816 = self.g_CLN_6465.get(i_3_10115);;
                m_6815 = self.g_CLOUD_6462.dg(n_6816);;
                q_4_10107 = self.g_S_6424.r().m_.r().get(i_3_10115);;
                if ((q_4_10107 > 129.0) || (q_4_10107 < -78.0)) {
                    break 'c3;
                }
                self.f_mass_957((i64f(m::round((q_4_10107 + (m::sin(((self.g_t_6425.get() * 0.05) + m_6815.x_.get())) * 3.0)))) + yy_6817), &m_6815, &hi_6812, &md_6813, &lo_6814, (m_6815.x_.get() + 9.0));
            }
            i_3_10115 = i_3_10115 + 1;
        }
        a_3_10110 = self.g_w1_6427.r().d[8].get();;
        if (a_3_10110 > 0.03) {
            self.f_streaks_959(2, (a_3_10110 * 0.5), &self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 7, 19, 1.4, 3);
        }
        self.f_sheet_958(Sym(155), self.g_w1_6427.r().d[10].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(2), 0.4), 3);
        a_4_10111 = self.g_w1_6427.r().d[10].get();;
        if (a_4_10111 > 0.03) {
            self.f_streaks_959(4, (0.5 * a_4_10111), &self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), 0.3), 5, 11, 2.0, 5);
        }
        self.f_sheet_958(Sym(143), self.g_w1_6427.r().d[4].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(2), 0.25), 4);
        self.f_sheet_958(Sym(133), self.g_w1_6427.r().d[1].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(2), 0.22), 3);
        a_5_10112 = self.g_w1_6427.r().d[1].get();;
        if (a_5_10112 > 0.03) {
            self.f_streaks_959(4, (0.5 * a_5_10112), &self.f_mix_939(&self.g_SK_6429.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.14), 4, 14, 3.4, 7);
        }
        self.f_sheet_958(Sym(139), self.g_w1_6427.r().d[2].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(2), 0.2), 2);
        self.f_sheet_958(Sym(147), self.g_w1_6427.r().d[9].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.35), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.55), 4);
        self.f_sheet_958(Sym(135), self.g_w1_6427.r().d[11].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), 0.35), 2);
        self.f_sheet_958(Sym(134), self.g_w1_6427.r().d[0].get(), &self.f_mix_939(&self.g_SK_6429.r().get(0), &Arr::of(vec![24.0, 36.0, 56.0]), 0.12), &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(2), 0.24), 6);
        a_6_10113 = self.g_w1_6427.r().d[0].get();;
        if (a_6_10113 > 0.3) {
            x_5_10119 = 4;;
            'l4: while (x_5_10119 <= 106) {
                y_4_10104 = i64f(m::round(((self.f_poly_955_1(&self.g_EDGEP_6463.d[6].get(), x_5_10119) * 0.5) + (4.0 * self.f_n1_949_0((((x_5_10119 as f64) - self.g_S_6424.r().d[10].get()) / 19.0), 8)))));;
                self.f_vl_944_0(x_5_10119, y_4_10104, 3, &self.f_mix_939(&self.g_SK_6429.r().get(0), &self.g_SK_6429.r().get(1), 0.32), a_6_10113);
                x_5_10119 = x_5_10119 + 1;
            }
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S18>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8720: f64 = f64::NAN;
        let mut u_4_8722: f64 = f64::NAN;
        let mut n_2_8724: i64 = 0;
        let mut n_3_8725: i64 = 0;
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
                n_2_8724 = 0;;
                'l3: while (n_2_8724 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8724), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8724) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8724) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8724) * hw_3877[2])));;
                    n_2_8724 = n_2_8724 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8720 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8720)) + (self.f_lum_601(&b_3886) * u_2_8720)));;
                    n_3_8725 = 0;;
                    'l4: while (n_3_8725 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8725) * (1.0 - u_2_8720)) + (b_3886.get(n_3_8725) * u_2_8720)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8725); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8725))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8725 = n_3_8725 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8722 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8722)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8722)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8722)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S18>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S23> = <R<S23>>::u();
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
        let mut q_2_8707: f64 = f64::NAN;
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
                    q_2_8707 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8707) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8707 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8707 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8707 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8707) * a_3862) + (H_3849.getf((q_2_8707 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8707 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8707 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8707) * a_3862) + (U_3850.getf((q_2_8707 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8707 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8707 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S18>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S18>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S23> = <R<S23>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S18>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S18>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S23> = <R<S23>>::u();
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
        let mut lean_2_8743: f64 = f64::NAN;
        let mut run_2_8744: i64 = 0;
        let mut x_3_8746: i64 = 0;
        let mut k_3_8748: i64 = 0;
        let mut k_4_8749: f64 = f64::NAN;
        let mut k_5_8750: i64 = 0;
        let mut k_6_8751: i64 = 0;
        let mut k_7_8752: i64 = 0;
        let mut y0_3_8754: f64 = f64::NAN;
        let mut g_3_8756: f64 = f64::NAN;
        let mut n_3_8758: f64 = f64::NAN;
        let mut y_3_8761: f64 = f64::NAN;
        let mut y_4_8762: i64 = 0;
        let mut v_3_8764: f64 = f64::NAN;
        let mut v_4_8765: f64 = f64::NAN;
        let mut xx_2_8766: f64 = f64::NAN;
        let mut d_2_8767: i64 = 0;
        let mut i_3_8769: i64 = 0;
        let mut bn_3_8771: i64 = 0;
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
        x_3_8746 = best_3939;;
        k_3_8748 = (x_3_8746 - X_3915);;
        y0_3_8754 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8748) as f64));;
        g_3_8756 = self.f_gnd_603_0(&f_3914, x_3_8746);;
        f_3914.bx_.set((x_3_8746 as f64));;
        f_3914.by_.set(y0_3_8754);;
        n_3_8758 = (g_3_8756 - y0_3_8754);;
        lean_2_8743 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8764 = 0.0;;
        run_2_8744 = 0;;
        xx_3941 = (x_3_8746 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8761 = (y0_3_8754 - 3.0);;
        'l3: while (y_3_8761 < g_3_8756) {
            if ({ let o_ = run_2_8744; run_2_8744 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8746 as f64))) > (3.0 + (n_3_8758 * 0.2))) { (if (xx_3941 > (x_3_8746 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8749 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8764 = (((d_3928 as f64) * (if (k_4_8749 < 0.3) { 0.2 } else { (if (k_4_8749 < 0.65) { 0.5 } else { (if (k_4_8749 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8743);;
                run_2_8744 = (if ((v_3_8764 * v_3_8764) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8764), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8750 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8761, (if (y_3_8761 < y0_3_8754) { (0.35 + (0.2 * ((y_3_8761 - y0_3_8754) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8750 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8750 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8750) {
                    self.f_put_606(bn_3932, y_3_8761, (if (y_3_8761 < y0_3_8754) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8750 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8761, v_3_8764]);
            y_3_8761 = y_3_8761 + 1.0;
        }
        bn_3_8771 = (if (n_3_8758 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8769 = 0;;
        'l5: while (i_3_8769 < bn_3_8771) {
            'c5: {
                k_6_8751 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8769 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8771 as f64))) * n_3_8758))));;
                if (k_6_8751 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8751)[0];;
                by_3934 = S_3937.at(k_6_8751)[1];;
                d_2_8767 = (if ((i_3_8769 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8767 = (-d_2_8767);;
                }
                len_3935 = m::min(((g_3_8756 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8758)))) as f64));;
                v_4_8765 = ((d_2_8767 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8766 = (bx_3933 + (d_2_8767 as f64));;
                y_4_8762 = 1;;
                'l6: while ((y_4_8762 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8766)), (by_3934 + (y_4_8762 as f64)), (0.72 - ((0.5 * (y_4_8762 as f64)) / len_3935)), &f_3914);
                    k_7_8752 = i64f(m::round(xx_2_8766));;
                    xx_2_8766 = (xx_2_8766 + (v_4_8765 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8766)) - k_7_8752)).abs() > 1) && ((y_4_8762 as f64) < len_3935)) {
                        self.f_put_606((k_7_8752 + d_2_8767), (by_3934 + (y_4_8762 as f64)), (0.66 - ((0.5 * (y_4_8762 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8762 = y_4_8762 + 1;
                }
            }
            i_3_8769 = i_3_8769 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S18>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7396: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7396 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7396; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7396) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7396 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7396 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7396 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7396 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S18>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8779: f64 = f64::NAN;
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
                    q_2_8779 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8779)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8779)), (hb_3965 + ((246.0 - hb_3965) * q_2_8779)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S18>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S23> = <R<S23>>::u();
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
        let mut E_4005: R<S24> = <R<S24>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8781: f64 = f64::NAN;
        let mut R_2_8782: f64 = f64::NAN;
        let mut x_3_8785: f64 = f64::NAN;
        let mut x_4_8786: f64 = f64::NAN;
        let mut v_3_8788: f64 = f64::NAN;
        let mut v_4_8789: f64 = f64::NAN;
        let mut v_5_8790: f64 = f64::NAN;
        let mut v_6_8791: f64 = f64::NAN;
        let mut v_7_8792: f64 = f64::NAN;
        let mut v_8_8793: f64 = f64::NAN;
        let mut y_3_8795: f64 = f64::NAN;
        let mut y_4_8796: f64 = f64::NAN;
        let mut E_2_8798: R<S24> = <R<S24>>::u();
        let mut q_2_8799: f64 = f64::NAN;
        let mut p_3_8801: f64 = f64::NAN;
        let mut j_3_8804: f64 = f64::NAN;
        let mut i_3_8808: f64 = f64::NAN;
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
            R_2_8782 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8788 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8782);;
                if (v_3_8788 > 0.0) {
                    v_3_8788 = (v_3_8788 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8788) * v_3_8788)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8795 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8795 < h_3985) && ((y_3_8795 + Y_3987) < f_3974.y1_.get())) && ((y_3_8795 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8795 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8785 = xa_4000;;
            'l4: while (x_3_8785 < xb_4001) {
                'c4: {
                    e_2_8781 = 0.0;;
                    if ((x_3_8785 < 0.0) || (x_3_8785 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8785 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8785 < 0.0) { (((y_3_8795 * L_4006) - 1.0) - x_3_8785) } else { (((y_3_8795 * M_4007) + x_3_8785) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8781 = E_4005.m_.r().getf((if (x_3_8785 < 0.0) { (-1.0 - x_3_8785) } else { (x_3_8785 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8795 * w_3984) + x_3_8785);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8785 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8785));;
                            } else {
                                if (x_3_8785 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8785 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8795 + Y_3987) * bw_3976) + x_3_8785) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8789 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8781 != 0.0) {
                        v_4_8789 = (v_4_8789 + ((E_4005.v_.r().getf(q_3997) - v_4_8789) * e_2_8781));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8785 + 50.0)) * m_3982.gy_.r().getf(y_3_8795));;
                        v_4_8789 = (v_4_8789 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8789))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8790 = ((((i64f(m::floor(((v_4_8789 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8790 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8790 = 7.99;;
                        }
                        k_3996 = (v_5_8790 - ((i32f(v_5_8790) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8790) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8789) | i32i(0));;
                        v_4_8789 = (v_4_8789 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8789 } else { (if (v_4_8789 > 0.68) { ((v_4_8789 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8791 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8791 = (v_6_8791 + ((hz_4010.get(0) - v_6_8791) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8791 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8792 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8792 = (v_7_8792 + ((hz_4010.get(1) - v_7_8792) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8792 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8793 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8793 = (v_8_8793 + ((hz_4010.get(2) - v_8_8793) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8793 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8785 = x_3_8785 + 1.0;
            }
            y_3_8795 = y_3_8795 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8796 = f_3974.y0_.get();;
            'l5: while (y_4_8796 < Y_3987) {
                x_4_8786 = f_3974.x0_.get();;
                'l6: while (x_4_8786 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8801 = (x_4_8786 - (X_3986 as f64));;
                        if ((p_3_8801 < (-L_4006)) || (p_3_8801 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8801 < 0.0) || (p_3_8801 >= w_3984)) {
                            E_2_8798 = m_3982.en_.r().get((if (p_3_8801 < 0.0) { 0 } else { 1 }));;
                            q_2_8799 = (if (p_3_8801 < 0.0) { (-1.0 - p_3_8801) } else { (p_3_8801 - w_3984) });;
                            if ((E_2_8798.k_.r().getf(q_2_8799) * m_3982.a_.r().get(E_2_8798.p_.r().getif(q_2_8799))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8801) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8804 = (((y_4_8796 * bw_3976) + x_4_8786) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8804 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8808 = (((Y_3987 * bw_3976) + x_4_8786) * 3.0);;
                        buf_3975.setif(j_3_8804, buf_3975.getif(i_3_8808));;
                        buf_3975.setif((j_3_8804 + 1.0), buf_3975.getif((i_3_8808 + 1.0)));;
                        buf_3975.setif((j_3_8804 + 2.0), buf_3975.getif((i_3_8808 + 2.0)));;
                    }
                    x_4_8786 = x_4_8786 + 1.0;
                }
                y_4_8796 = y_4_8796 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_blit_983_0(&self, s_6840: &R<S13>, f_6841: f64, P_6842: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6843: i64 = 0;
        let mut x_6844: i64 = 0;
        let mut p_6845: f64 = f64::NAN;
        let mut v_6846: i64 = 0;
        let mut r_6847: f64 = f64::NAN;
        let mut w_6848: f64 = f64::NAN;
        let mut m_6849: Ta<u8> = <Ta<u8>>::u();
        let mut o_6850: f64 = f64::NAN;
        let mut off_6851: f64 = f64::NAN;
        w_6848 = s_6840.w_.get();
        m_6849 = s_6840.m_.get();
        off_6851 = self.f_wrap_956_1((((i64f(m::round((self.g_V_6451.get() * f_6841))) + 4) as f64) - self.g_OX_6455.get()), w_6848);
        y_6843 = 0;;
        'l1: while ((y_6843 as f64) < s_6840.h_.get()) {
            'c1: {
                if (((s_6840.y0_.get() + (y_6843 as f64)) < 4.0) || ((s_6840.y0_.get() + (y_6843 as f64)) > 48.0)) {
                    break 'c1;
                }
                p_6845 = ((((s_6840.y0_.get() + (y_6843 as f64)) * 128.0) + 4.0) * 3.0);;
                r_6847 = ((y_6843 as f64) * w_6848);;
                o_6850 = off_6851;;
                x_6844 = 4;;
                'l2: while (x_6844 <= 106) {
                    v_6846 = (m_6849.getif((r_6847 + o_6850)) * 3);;
                    if (v_6846 != 0) {
                        l_g_fb_5.setf(p_6845, P_6842.get(v_6846));;
                        l_g_fb_5.setf((p_6845 + 1.0), P_6842.get((v_6846 + 1)));;
                        l_g_fb_5.setf((p_6845 + 2.0), P_6842.get((v_6846 + 2)));;
                    }
                    if ({ o_6850 = o_6850 + 1.0; o_6850 } == w_6848) {
                        o_6850 = 0.0;;
                    }
                    x_6844 = x_6844 + 1; p_6845 = (p_6845 + 3.0);;
                }
            }
            y_6843 = y_6843 + 1;
        }
    }

    fn f_rainbow_980(&self) {
        let mut a_6821: f64 = f64::NAN;
        let mut cols_6822: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6823: i64 = 0;
        let mut i_6824: i64 = 0;
        let mut r_6825: i64 = 0;
        let mut d_6826: i64 = 0;
        let mut y_6827: i64 = 0;
        a_6821 = (self.g_S_6424.r().d[11].get() * self.g_D_6421.get());
        if (a_6821 < 0.02) {
            return;
        }
        cols_6822 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);;
        x_6823 = 4;;
        'l1: while (x_6823 < 104) {
            i_6824 = 0;;
            'l2: while (i_6824 < 6) {
                'c2: {
                    r_6825 = (46 - i_6824);;
                    d_6826 = ((r_6825 * r_6825) - ((x_6823 - 50) * (x_6823 - 50)));;
                    if (d_6826 < 0) {
                        break 'c2;
                    }
                    y_6827 = i64f(m::round((55.0 - m::sqrt((d_6826 as f64)))));;
                    if (y_6827 < 31) {
                        self.f_px_942_0(x_6823, y_6827, cols_6822.get(i_6824), (a_6821 * 0.5));
                    }
                }
                i_6824 = i_6824 + 1;
            }
            x_6823 = x_6823 + 1;
        }
    }

    fn f_bank_1028(&self, y_7211: i64, th_7212: i64, f_7213: f64, sd_7214: i64, a_7215: f64) {
        let mut x_7216: i64 = 0;
        let mut h_7217: i64 = 0;
        let mut c_7218: Arr<f64> = <Arr<f64>>::u();
        let mut u_7219: f64 = f64::NAN;
        c_7218 = self.f_mix_939(&self.g_HZC_6435.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 * self.g_D_6421.get()));
        if (a_7215 < 0.03) {
            return;
        }
        x_7216 = 4;;
        'l1: while (x_7216 <= 106) {
            u_7219 = ((((x_7216 as f64) - self.g_OX_6455.get()) + (self.g_V_6451.get() * f_7213)) + (self.g_t_6425.get() * 2.0));;
            h_7217 = i64f(m::round((((th_7212 as f64) * (0.2 + (1.0 * self.f_n1_949_0((self.f_wrap_956_1(u_7219, (4200.0 * f_7213)) / 23.0), sd_7214)))) + (2.0 * self.f_n1_949_0((u_7219 / 5.5), (sd_7214 + 1))))));;
            self.f_vl_944_0(x_7216, (y_7211 - h_7217), h_7217, &c_7218, a_7215);
            self.f_vl_944_0(x_7216, ((y_7211 - h_7217) - 1), 1, &c_7218, (a_7215 * 0.45));
            x_7216 = x_7216 + 1;
        }
    }

    fn f_at_986(&self, x_6868: f64, f_6869: f64) -> f64 {
        return (self.g_OX_6455.get() + (i64f(m::round((self.f_rel_985(x_6868) * f_6869))) as f64));
    }

    fn f_rect_941_2(&self, x_6559: f64, y_6560: i64, w_6561: i64, h_6562: i64, c_6563: &Arr<f64>, a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563.clone();
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (i64f(m::floor(x_6559)) as f64);
        y0_6566 = (y_6560 as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563.get(0);
        g_6573 = c_6563.get(1);
        b_6574 = c_6563.get(2);
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_1(&self, x_6585: f64, y_6586: i64, h_6587: i64, c_6588: &Arr<f64>, a_6589: f64) {
        self.f_rect_941_2(x_6585, y_6586, 1, h_6587, &c_6588, a_6589);
    }

    fn f_px_942_1(&self, x_6575: f64, y_6576: i64, c_6577: &Arr<f64>, a_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6577 = c_6577.clone();
        let mut p_6579: i64 = 0;
        let mut x_2_9979: i64 = 0;
        let mut y_2_9980: i64 = 0;
        x_2_9979 = i64f(m::floor(x_6575));;
        y_2_9980 = y_6576;;
        if (((((x_2_9979 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9979 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9980 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9980 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6579 = (((y_2_9980 * 128) + x_2_9979) * 3);
        if (a_6578.is_nan() || (a_6578 >= 1.0)) {
            l_g_fb_5.set(p_6579, c_6577.get(0));;
            l_g_fb_5.set((p_6579 + 1), c_6577.get(1));;
            l_g_fb_5.set((p_6579 + 2), c_6577.get(2));;
        } else {
            if (a_6578 > 0.0) {
                { let t0 = p_6579; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6577.get(0) - (l_g_fb_5.geti(p_6579) as f64)) * a_6578)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6579 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6577.get(1) - (l_g_fb_5.geti((p_6579 + 1)) as f64)) * a_6578)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6579 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6577.get(2) - (l_g_fb_5.geti((p_6579 + 2)) as f64)) * a_6578)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_shuttle_1010(&self) {
        let mut u_7019: f64 = f64::NAN;
        let mut x_7020: f64 = f64::NAN;
        let mut i_7021: i64 = 0;
        let mut l_7022: Arr<f64> = <Arr<f64>>::u();
        let mut c_7023: Arr<f64> = <Arr<f64>>::u();
        u_7019 = self.f_wrap_956_2(((self.g_t_6425.get() * 5.0) + 40.0), 300);
        l_7022 = self.f_mix_939(&self.f_A_952(&Arr::of(vec![220.0, 236.0, 244.0]), 0.6), &Arr::of(vec![255.0, 220.0, 128.0]), self.g_NLIT_6443.get());
        c_7023 = self.f_A_952(&Arr::of(vec![240.0, 120.0, 104.0]), 0.55);
        if ((self.f_rel_985(2550.0) > 700.0) || (self.f_rel_985(2550.0) < -700.0)) {
            return;
        }
        x_7020 = self.f_at_986((3150.0 - (u_7019 * 4.0)), 0.16);;
        i_7021 = 0;;
        'l1: while (i_7021 < 18) {
            'c1: {
                if ((i_7021 % 6) == 5) {
                    break 'c1;
                }
                self.f_vl_944_1((x_7020 + (i_7021 as f64)), 29, 2, &c_7023, f64::NAN);
                if (((i_7021 % 6) != 0) && ((i_7021 % 2) != 0)) {
                    self.f_px_942_1((x_7020 + (i_7021 as f64)), 29, &l_7022, f64::NAN);
                }
            }
            i_7021 = i_7021 + 1;
        }
    }

    fn f_j3_1005(&self, a_6966: &Ta<f64>, i_6967: i64, c_6968: &Arr<f64>) {
        a_6966.set(i_6967, c_6968.get(0));;
        a_6966.set((i_6967 + 1), c_6968.get(1));;
        a_6966.set((i_6967 + 2), c_6968.get(2));;
    }

    fn f_groundTones_1004(&self) {
        let mut k_6958: i64 = 0;
        let mut i_6959: i64 = 0;
        let mut c_6960: Arr<f64> = <Arr<f64>>::u();
        let mut q_6961: i64 = 0;
        let mut sn_6962: f64 = f64::NAN;
        let mut w_6963: Arr<f64> = <Arr<f64>>::u();
        let mut z_6964: [f64; 4] = <[f64; 4]>::u();
        let mut wh_6965: Arr<f64> = <Arr<f64>>::u();
        sn_6962 = self.f_sm_948(self.g_cv_6444.get());
        w_6963 = self.f_mix_939(&self.g_WQ_6432.get(), &self.g_SK_6429.r().get(2), 0.45);
        z_6964 = [0.6, 0.3, 0.12, 0.0];
        k_6958 = 0;;
        'l1: while (k_6958 < 4) {
            wh_6965 = self.f_A_952(&Arr::of(vec![248.0, 250.0, 255.0]), vg(&z_6964, k_6958));;
            i_6959 = 1;;
            'l2: while (i_6959 < 17) {
                c_6960 = self.f_A_952(&self.g_GRD_6496.get(i_6959), vg(&z_6964, k_6958));;
                q_6961 = (i32i(i_6959) & i32i(1));;
                if (sn_6962 > 0.0) {
                    c_6960 = self.f_mix_939(&c_6960, &(if (q_6961 != 0) { wh_6965.clone() } else { self.f_mix_939(&wh_6965, &self.g_WQ_6432.get(), 0.14) }), (sn_6962 * 0.96));;
                }
                if (self.g_slu_6445.get() > 0.01) {
                    c_6960 = self.f_mix_939(&c_6960, &(if (q_6961 != 0) { wh_6965.clone() } else { self.f_mix_939(&c_6960, &self.g_WQ_6432.get(), 0.5) }), (self.g_slu_6445.get() * (if (q_6961 != 0) { 0.62 } else { 0.6 })));;
                }
                if (self.g_ha_6450.get() > 0.01) {
                    c_6960 = self.f_mix_939(&c_6960, &wh_6965, (self.g_ha_6450.get() * (if (q_6961 != 0) { 0.86 } else { 0.45 })));;
                }
                if ((self.g_fld_6446.get() > 0.01) && (!(q_6961 != 0) || (i_6959 < 5))) {
                    c_6960 = self.f_mix_939(&c_6960, &w_6963, (self.g_fld_6446.get() * (if (i_6959 < 5) { (if (i_6959 > 2) { 0.7 } else { 0.25 }) } else { 0.85 })));;
                } else {
                    if (self.g_wet_6447.get() > 0.01) {
                        c_6960 = self.f_mix_939(&c_6960, &w_6963, (self.g_wet_6447.get() * (if (q_6961 != 0) { 0.06 } else { 0.24 })));;
                    }
                }
                self.f_j3_1005(&self.g_GC_6498, (((k_6958 * 24) + i_6959) * 3), &c_6960);
                i_6959 = i_6959 + 1;
            }
            self.f_j3_1005(&self.g_GC_6498, (((k_6958 * 24) + 17) * 3), &self.f_mix_939(&self.f_A_952(&Arr::of(vec![100.0, 164.0, 124.0]), vg(&z_6964, k_6958)), &wh_6965, (sn_6962 * 0.7)));
            self.f_j3_1005(&self.g_GC_6498, (((k_6958 * 24) + 18) * 3), &self.f_mix_939(&self.f_A_952(&Arr::of(vec![240.0, 220.0, 184.0]), vg(&z_6964, k_6958)), &wh_6965, sn_6962));
            self.f_j3_1005(&self.g_GC_6498, (((k_6958 * 24) + 19) * 3), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4));
            k_6958 = k_6958 + 1;
        }
    }

    fn f_sp_1003(&self, y_6957: i64) -> f64 {
        return (0.06 + (((y_6957 - 28) as f64) * 0.05));
    }

    fn f_ground_1006(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_GC_6498 = self.g_GC_6498.sl();
        let mut y_6969: i64 = 0;
        let mut x_6970: i64 = 0;
        let mut s_6971: f64 = f64::NAN;
        let mut inv_6972: f64 = f64::NAN;
        let mut k_6973: i64 = 0;
        let mut X_6974: f64 = f64::NAN;
        let mut off_6975: f64 = f64::NAN;
        let mut xi_6976: i64 = 0;
        let mut w_6977: i64 = 0;
        let mut c_6978: i64 = 0;
        let mut p_6979: i64 = 0;
        let mut r_6980: i64 = 0;
        let mut far_6981: bool = false;
        let mut P_6982: Ta<u8> = <Ta<u8>>::u();
        let mut src_6984: i64 = 0;
        let mut q_6985: f64 = f64::NAN;
        let mut rip_6986: i64 = 0;
        let mut wr_6987: f64 = f64::NAN;
        let mut wg_6988: f64 = f64::NAN;
        let mut wb_6989: f64 = f64::NAN;
        let mut cs_6990: f64 = f64::NAN;
        let mut shd_6991: f64 = f64::NAN;
        let mut gw_6992: f64 = f64::NAN;
        let mut m_6993: i64 = 0;
        let mut sx_6994: i64 = 0;
        let mut wob_6995: f64 = f64::NAN;
        let mut q_2_10249: f64 = f64::NAN;
        let mut xi_2_10255: i64 = 0;
        let mut w_2_10257: i64 = 0;
        let mut sx_2_10259: i64 = 0;
        let mut r_3_10262: f64 = f64::NAN;
        let mut r_4_10263: f64 = f64::NAN;
        let mut r_5_10264: f64 = f64::NAN;
        let mut c_3_10266: i64 = 0;
        let mut c_4_10267: i64 = 0;
        wr_6987 = self.g_WQ_6432.r().get(0);
        wg_6988 = self.g_WQ_6432.r().get(1);
        wb_6989 = self.g_WQ_6432.r().get(2);
        cs_6990 = self.g_S_6424.r().d[18].get();
        shd_6991 = self.g_w1_6427.r().d[7].get();
        gw_6992 = ((self.g_w1_6427.r().d[6].get() * self.g_D_6421.get()) + (self.g_w1_6427.r().d[0].get() * 0.6));
        y_6969 = (28 + 1);;
        'l1: while (y_6969 <= 48) {
            s_6971 = self.f_sp_1003(y_6969);;
            inv_6972 = (1.0 / s_6971);;
            k_6973 = (if (y_6969 < 31) { 0 } else { (if (y_6969 < 35) { 1 } else { (if (y_6969 < 41) { 2 } else { 3 }) }) });;
            far_6981 = (y_6969 < 38);;
            P_6982 = (if far_6981 { self.g_PLF_6473.get() } else { self.g_PLN_6474.get() });;
            off_6975 = (self.g_V_6451.get() + ((4.0 - self.g_OX_6455.get()) * inv_6972));;
            p_6979 = (((y_6969 * 128) + 4) * 3);;
            src_6984 = 4.max(i64f(m::round((29.0 - (((y_6969 - 28) as f64) * 0.78)))));;
            q_6985 = self.f_clamp_936_3((((0.3 + (0.026 * ((y_6969 - 28) as f64))) + (self.g_chop_6448.get() * 0.3)) + (self.g_wet_6447.get() * 0.2)), 0, 0.93);;
            rip_6986 = i64f(m::round((((m::sin((((y_6969 as f64) * 2.1) + (self.g_t_6425.get() * 1.3))) * ((y_6969 - 28) as f64)) * 0.09) + (m::sin((((y_6969 as f64) * 1.1) - (self.g_t_6425.get() * 0.8))) * self.g_chop_6448.get()))));;
            wob_6995 = (24.0 * m::sin(((y_6969 as f64) * 0.42)));;
            x_6970 = 4;;
            'l2: while (x_6970 <= 106) {
                'c2: {
                    X_6974 = (off_6975 + (((x_6970 - 4) as f64) * inv_6972));;
                    if (X_6974 < 0.0) {
                        X_6974 = (X_6974 + 4200.0);;
                    } else {
                        if (X_6974 >= 4200.0) {
                            X_6974 = (X_6974 - 4200.0);;
                        }
                    }
                    xi_6976 = i64f(m::floor((X_6974 + wob_6995)));;
                    if (xi_6976 < 0) {
                        xi_6976 = (xi_6976 + 4200);;
                    } else {
                        if (xi_6976 >= 4200) {
                            xi_6976 = (xi_6976 - 4200);;
                        }
                    }
                    w_6977 = self.g_WAT_6475.r().geti(xi_6976);;
                    if ((w_6977 > 2) || ((w_6977 != 0) && (y_6969 < 45))) {
                        if ((i32i(w_6977) & i32i(1)) != 0) {
                            sx_6994 = (x_6970 + rip_6986);;
                            sx_2_10259 = (if (sx_6994 < 4) { 4 } else { (if (sx_6994 > 106) { 106 } else { sx_6994 }) });;
                            r_6980 = (((src_6984 * 128) + sx_2_10259) * 3);;
                            l_g_fb_5.set(p_6979, ((l_g_fb_5.geti(r_6980) as f64) + ((wr_6987 - (l_g_fb_5.geti(r_6980) as f64)) * q_6985)));;
                            l_g_fb_5.set((p_6979 + 1), ((l_g_fb_5.geti((r_6980 + 1)) as f64) + ((wg_6988 - (l_g_fb_5.geti((r_6980 + 1)) as f64)) * q_6985)));;
                            l_g_fb_5.set((p_6979 + 2), ((l_g_fb_5.geti((r_6980 + 2)) as f64) + ((wb_6989 - (l_g_fb_5.geti((r_6980 + 2)) as f64)) * q_6985)));;
                        } else {
                            c_6978 = (((k_6973 * 24) + 18) * 3);;
                            l_g_fb_5.set(p_6979, l_g_GC_6498.get(c_6978));;
                            l_g_fb_5.set((p_6979 + 1), l_g_GC_6498.get((c_6978 + 1)));;
                            l_g_fb_5.set((p_6979 + 2), l_g_GC_6498.get((c_6978 + 2)));;
                        }
                        break 'c2;
                    }
                    xi_2_10255 = i64f(m::floor(X_6974));;
                    w_2_10257 = P_6982.geti(xi_2_10255);;
                    m_6993 = 0;;
                    if (y_6969 == 38) {
                        c_3_10266 = 17;;
                    } else {
                        c_3_10266 = ((w_2_10257 * 2) - 1);;
                        if (s_6971 > 0.16) {
                            r_3_10262 = (X_6974 / self.g_GPER_6497.get(w_2_10257));;
                            r_3_10262 = (r_3_10262 - (i64f(m::floor(r_3_10262)) as f64));;
                            if (w_2_10257 > 2) {
                                if (r_3_10262 > 0.52) {
                                    c_3_10266 = c_3_10266 + 1;
                                }
                            } else {
                                if (self.g_NT_6476.r().get((((i32i((y_6969 * 3)) & i32i(63)) * 128) + (i32i((i32i(xi_2_10255) >> (2 & 31))) & i32i(127)))) > 0.56) {
                                    c_3_10266 = c_3_10266 + 1;
                                }
                            }
                        }
                    }
                    c_4_10267 = (((k_6973 * 24) + c_3_10266) * 3);;
                    self.g_q1_6502.set(1.0);;
                    if (shd_6991 > 0.02) {
                        r_4_10263 = self.g_NT_6476.r().get((((i32i((i32i(y_6969) >> (1 & 31))) & i32i(63)) * 128) + (i32i((i32f((X_6974 + cs_6990)) >> (4 & 31))) & i32i(127))));;
                        if (r_4_10263 > 0.5) {
                            self.g_q1_6502.set((1.0 - (shd_6991 * m::min(0.3, ((r_4_10263 - 0.5) * 5.0)))));;
                        }
                    }
                    if (gw_6992 > 0.05) {
                        r_5_10264 = self.g_NT_6476.r().get((((i32i((y_6969 * 2)) & i32i(63)) * 128) + (i32i((i32f((X_6974 - self.g_S_6424.r().d[19].get())) >> (1 & 31))) & i32i(127))));;
                        if (r_5_10264 > 0.55) {
                            self.g_q1_6502.set((self.g_q1_6502.get() * (1.0 + (gw_6992 * m::min(0.2, ((r_5_10264 - 0.55) * 1.6))))));;
                        }
                    }
                    l_g_fb_5.set(p_6979, m::min(255.0, (l_g_GC_6498.get(c_4_10267) * self.g_q1_6502.get())));;
                    l_g_fb_5.set((p_6979 + 1), m::min(255.0, (l_g_GC_6498.get((c_4_10267 + 1)) * self.g_q1_6502.get())));;
                    l_g_fb_5.set((p_6979 + 2), m::min(255.0, (l_g_GC_6498.get((c_4_10267 + 2)) * (if (self.g_q1_6502.get() < 1.0) { (self.g_q1_6502.get() + ((1.0 - self.g_q1_6502.get()) * 0.45)) } else { self.g_q1_6502.get() }))));;
                }
                x_6970 = x_6970 + 1; p_6979 = (p_6979 + 3);;
            }
            q_2_10249 = self.f_clamp_936_1((0.3 + (0.026 * ((y_6969 - 28) as f64))), 0, 1);;
            y_6969 = y_6969 + 1;
        }
    }

    fn f_isW_1007(&self, x_6996: i64, y_6997: i64) -> bool {
        let mut X_6998: f64 = f64::NAN;
        let mut w_6999: i64 = 0;
        let mut X_2_10269: f64 = f64::NAN;
        X_6998 = ((self.g_V_6451.get() + (((x_6996 as f64) - self.g_OX_6455.get()) / self.f_sp_1003(y_6997))) + (24.0 * m::sin(((y_6997 as f64) * 0.42))));
        X_2_10269 = self.f_wrap_956_2(X_6998, 4200);;
        w_6999 = self.g_WAT_6475.r().geti((i32f(X_2_10269) | i32i(0)));
        return ((w_6999 == 3) || ((w_6999 == 1) && (y_6997 < 45)));
    }

    fn f_px2_1009_0(&self, x_7014: i64, y_7015: i64, c_7016: &Arr<f64>, a_7017: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut p_7018: i64 = 0;
        if ((x_7014 < 4) || (x_7014 > 106)) {
            return;
        }
        p_7018 = (((y_7015 * 128) + x_7014) * 3);
        { let t0 = p_7018; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7016.get(0) - (l_g_fb_5.geti(p_7018) as f64)) * a_7017)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (p_7018 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7016.get(1) - (l_g_fb_5.geti((p_7018 + 1)) as f64)) * a_7017)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (p_7018 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7016.get(2) - (l_g_fb_5.geti((p_7018 + 2)) as f64)) * a_7017)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_glints_1008(&self) {
        let mut y_7000: i64 = 0;
        let mut x0_7001: i64 = 0;
        let mut a_7002: f64 = f64::NAN;
        let mut col_7003: Arr<f64> = <Arr<f64>>::u();
        let mut n_7004: f64 = f64::NAN;
        let mut m_7005: f64 = f64::NAN;
        let mut w_7006: i64 = 0;
        let mut q_7007: f64 = f64::NAN;
        let mut i_7008: i64 = 0;
        let mut x_7009: i64 = 0;
        let mut h_7010: f64 = f64::NAN;
        let mut j_7011: i64 = 0;
        let mut c_7012: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7013: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10270: i64 = 0;
        let mut q_3_10271: f64 = f64::NAN;
        let mut q_4_10272: f64 = f64::NAN;
        let mut y_3_10274: i64 = 0;
        let mut y_4_10275: i64 = 0;
        let mut n_3_10277: f64 = f64::NAN;
        let mut n_4_10278: i64 = 0;
        let mut w_3_10281: i64 = 0;
        let mut w_4_10282: i64 = 0;
        let mut x_3_10284: i64 = 0;
        let mut x_4_10285: i64 = 0;
        let mut i_3_10287: i64 = 0;
        let mut i_4_10288: i64 = 0;
        let mut j_3_10290: i64 = 0;
        if ((!((self.f_rel_985(self.g_LAKE_6418[0]) < 900.0) && (self.f_rel_985(self.g_LAKE_6418[1]) > -900.0)) && !(m::abs(self.f_rel_985(865.0)) < 500.0)) && !(m::abs(self.f_rel_985(1415.0)) < 300.0)) {
            return;
        }
        a_7002 = ((self.g_U_6422.get() * self.g_SUN_6436.get()) * self.f_clamp_936_1((1.6 - (2.0 * self.g_N_6423.get())), 0, 1));;
        x0_7001 = i64f(m::round((53.0 + (self.g_YW_6453.get() * 0.7))));;
        col_7003 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 244.0, 184.0]), 0.5);;
        q_7007 = (self.f_clamp_936_1(((self.g_N_6423.get() * 2.0) - 1.0), 0, 1) * self.g_MOON_6437.get());;
        if (q_7007 > a_7002) {
            a_7002 = (q_7007 * 0.9);;
            x0_7001 = i64f(m::round((82.0 + (self.g_YW_6453.get() * 0.7))));;
            col_7003 = self.f_C_1(&Arr::of(vec![224.0, 234.0, 255.0]));;
        }
        if (a_7002 > 0.05) {
            y_7000 = (28 + 2);;
            'l1: while (y_7000 < 45) {
                q_2_10270 = (y_7000 - 28);;
                n_7004 = m::sin(((self.g_t_6425.get() * 1.2) + ((y_7000 as f64) * 1.7)));;
                m_7005 = m::sin((((self.g_t_6425.get() * 0.9) + ((y_7000 as f64) * 2.9)) + 1.0));;
                w_7006 = (4 + i64f(m::round((((q_2_10270 as f64) * 0.35) + (2.0 * n_7004)))));;
                x_7009 = i64f(m::round((((x0_7001 as f64) - ((w_7006 as f64) / 2.0)) + (m_7005 * (0.4 + ((q_2_10270 as f64) * 0.09))))));;
                i_7008 = 0;;
                'l2: while (i_7008 < w_7006) {
                    if self.f_isW_1007((x_7009 + i_7008), y_7000) {
                        self.f_px2_1009_0((x_7009 + i_7008), y_7000, &col_7003, (a_7002 * 0.8));
                    }
                    i_7008 = i_7008 + 1;
                }
                y_7000 = y_7000 + 1;
            }
        }
        i_3_10287 = 0;;
        'l3: while (i_3_10287 < 34) {
            'c3: {
                y_3_10274 = ((28 + 2) + i64f(m::floor((self.f_hsh_938_0(((i_3_10287 as f64) * 7.7)) * 15.0))));;
                q_3_10271 = m::sin(((self.g_t_6425.get() * (0.9 + self.f_hsh_938_1(i_3_10287))) + ((i_3_10287 as f64) * 2.4)));;
                if (q_3_10271 <= 0.0) {
                    break 'c3;
                }
                x_3_10284 = ((i64f(m::round(self.f_wrap_956_2(((self.f_hsh_938_0(((i_3_10287 as f64) * 3.3)) * 120.0) - (self.g_V_6451.get() * self.f_sp_1003(y_3_10274))), 120))) + 4) - 8);;
                w_3_10281 = (2 + (i32i((y_3_10274 - 28)) >> (2 & 31)));;
                j_7011 = 0;;
                'l4: while (j_7011 < w_3_10281) {
                    if self.f_isW_1007((x_3_10284 + j_7011), y_3_10274) {
                        self.f_px2_1009_0((x_3_10284 + j_7011), y_3_10274, &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), ((q_3_10271 * 0.55) * (1.0 - (0.7 * self.g_w1_6427.r().d[3].get()))));
                    }
                    j_7011 = j_7011 + 1;
                }
            }
            i_3_10287 = i_3_10287 + 1;
        }
        if (self.g_chop_6448.get() > 0.05) {
            i_4_10288 = 0;;
            'l5: while (i_4_10288 < 16) {
                'c5: {
                    q_4_10272 = (((i_4_10288 as f64) + self.f_hsh_938_0(((i_4_10288 as f64) * 3.7))) / 16.0);;
                    y_4_10275 = i64f(m::round((((28 + 4) as f64) + ((q_4_10272 * q_4_10272) * 13.0))));;
                    w_4_10282 = i64f(m::round((6.0 + (15.0 * q_4_10272))));;
                    h_7010 = ((self.g_chop_6448.get() * (0.4 + (0.6 * m::sin(((self.g_t_6425.get() * 0.9) + ((i_4_10288 as f64) * 2.1)))))) * (1.2 + (4.0 * q_4_10272)));;
                    if (h_7010 < 1.0) {
                        break 'c5;
                    }
                    x_4_10285 = (i64f(m::round(self.f_wrap_956_2((((self.f_hsh_938_0(((i_4_10288 as f64) * 5.1)) * 150.0) - (self.g_V_6451.get() * self.f_sp_1003(y_4_10275))) - ((self.g_t_6425.get() * 6.0) * (0.5 + q_4_10272))), 150))) - 22);;
                    c_7012 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), &self.g_WQ_6432.get(), 0.15);;
                    dk_7013 = self.f_mix_939(&self.g_WQ_6432.get(), &Arr::of(vec![16.0, 36.0, 72.0]), 0.35);;
                    j_3_10290 = 0;;
                    'l6: while (j_3_10290 < w_4_10282) {
                        'c6: {
                            if !self.f_isW_1007((x_4_10285 + j_3_10290), y_4_10275) {
                                break 'c6;
                            }
                            n_3_10277 = (if ((j_3_10290 as f64) < ((w_4_10282 as f64) * 0.3)) { ((j_3_10290 as f64) / ((w_4_10282 as f64) * 0.3)) } else { m::pow((1.0 - (((j_3_10290 as f64) - ((w_4_10282 as f64) * 0.3)) / ((w_4_10282 as f64) * 0.7))), 1.7) });;
                            n_4_10278 = i64f(m::round((h_7010 * n_3_10277)));;
                            self.f_vl_944_0((x_4_10285 + j_3_10290), (y_4_10275 - n_4_10278), (n_4_10278 + 1), &(if ((j_3_10290 as f64) < ((w_4_10282 as f64) * 0.3)) { dk_7013.clone() } else { self.f_mix_939(&self.g_WQ_6432.get(), &self.g_SK_6429.r().get(1), 0.35) }), f64::NAN);
                            if (((n_4_10278 > 0) && ((j_3_10290 as f64) > ((w_4_10282 as f64) * 0.2))) && ((j_3_10290 as f64) < ((w_4_10282 as f64) * 0.55))) {
                                self.f_vl_944_0((x_4_10285 + j_3_10290), (y_4_10275 - n_4_10278), (1 + (if (h_7010 > 3.0) { 1 } else { 0 })), &c_7012, f64::NAN);
                            }
                        }
                        j_3_10290 = j_3_10290 + 1;
                    }
                }
                i_4_10288 = i_4_10288 + 1;
            }
        }
    }

    fn f_puff_1012_0(&self, x_7031: f64, y_7032: f64, n_7033: i64, rise_7034: f64, sd_7035: i64, a_7036: f64) {
        let mut i_7037: i64 = 0;
        let mut h_7038: f64 = f64::NAN;
        let mut c_7039: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7040: Arr<f64> = <Arr<f64>>::u();
        let mut e_7041: f64 = f64::NAN;
        let mut yy_7042: i64 = 0;
        c_7039 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * self.g_D_6421.get()) + 0.2)), &self.g_HZC_6435.get(), 0.2);
        c2_7040 = self.f_mix_939(&c_7039, &self.g_SK_6429.r().get(0), 0.3);
        e_7041 = (1.0 - (0.7 * self.g_chop_6448.get()));
        i_7037 = 0;;
        'l1: while (i_7037 < n_7033) {
            'c1: {
                h_7038 = ((1.4 + ((i_7037 as f64) * 0.16)) + (2.6 * (self.f_n1_949_0((((i_7037 as f64) / 3.1) - (self.g_t_6425.get() * 1.6)), sd_7035) - 0.4)));;
                if ((h_7038 < 0.7) || (((i_7037 as f64) > ((n_7033 as f64) * 0.6)) && (self.f_n1_949_0((((i_7037 as f64) / 1.7) - (self.g_t_6425.get() * 2.0)), (sd_7035 + 3)) < 0.4))) {
                    break 'c1;
                }
                yy_7042 = i64f(m::round(((y_7032 - ((m::pow((i_7037 as f64), 0.8) * rise_7034) * e_7041)) - (h_7038 * 0.6))));
                self.f_vl_944_1((x_7031 + (i_7037 as f64)), yy_7042, i64f(m::round(h_7038)), &c_7039, (a_7036 * (1.0 - (((i_7037 as f64) / (n_7033 as f64)) * 0.7))));
                if (h_7038 > 2.4) {
                    self.f_vl_944_1((x_7031 + (i_7037 as f64)), ((yy_7042 + i64f(m::round(h_7038))) - 1), 1, &c2_7040, (a_7036 * (1.0 - ((i_7037 as f64) / (n_7033 as f64)))));
                }
            }
            i_7037 = i_7037 + 1;
        }
    }

    fn f_chimneys_1013(&self) {
        let mut i_7043: i64 = 0;
        let mut x_7044: f64 = f64::NAN;
        let mut a_7045: f64 = f64::NAN;
        a_7045 = (self.f_clamp_936_1(((self.g_U_6422.get() + self.g_N_6423.get()) + (self.g_D_6421.get() * ((((self.g_cv_6444.get() + self.g_slu_6445.get()) + self.g_w1_6427.r().d[10].get()) + self.g_w1_6427.r().d[1].get()) + self.g_w1_6427.r().d[3].get()))), 0, 1) * (1.0 - self.g_w1_6427.r().d[0].get()));
        if (a_7045 < 0.05) {
            return;
        }
        i_7043 = 0;;
        'l1: while (i_7043 < self.g_CHM_6509.len()) {
            x_7044 = (self.f_at_986(self.g_CHM_6509.at(i_7043)[0], 0.36) + 3.0);;
            if ((x_7044 > -12.0) && (x_7044 < 106.0)) {
                self.f_puff_1012_0(x_7044, self.g_CHM_6509.at(i_7043)[1], 11, 0.75, (i_7043 + 7), (0.6 * a_7045));
            }
            i_7043 = i_7043 + 1;
        }
    }

    fn f_hl_943_1(&self, x_6580: f64, y_6581: i64, w_6582: i64, c_6583: &Arr<f64>, a_6584: f64) {
        self.f_rect_941_2(x_6580, y_6581, w_6582, 1, &c_6583, a_6584);
    }

    fn f_puff_1012_1(&self, x_7031: f64, y_7032: i64, n_7033: i64, rise_7034: f64, sd_7035: i64, a_7036: f64) {
        let mut i_7037: i64 = 0;
        let mut h_7038: f64 = f64::NAN;
        let mut c_7039: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7040: Arr<f64> = <Arr<f64>>::u();
        let mut e_7041: f64 = f64::NAN;
        let mut yy_7042: i64 = 0;
        c_7039 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * self.g_D_6421.get()) + 0.2)), &self.g_HZC_6435.get(), 0.2);
        c2_7040 = self.f_mix_939(&c_7039, &self.g_SK_6429.r().get(0), 0.3);
        e_7041 = (1.0 - (0.7 * self.g_chop_6448.get()));
        i_7037 = 0;;
        'l1: while (i_7037 < n_7033) {
            'c1: {
                h_7038 = ((1.4 + ((i_7037 as f64) * 0.16)) + (2.6 * (self.f_n1_949_0((((i_7037 as f64) / 3.1) - (self.g_t_6425.get() * 1.6)), sd_7035) - 0.4)));;
                if ((h_7038 < 0.7) || (((i_7037 as f64) > ((n_7033 as f64) * 0.6)) && (self.f_n1_949_0((((i_7037 as f64) / 1.7) - (self.g_t_6425.get() * 2.0)), (sd_7035 + 3)) < 0.4))) {
                    break 'c1;
                }
                yy_7042 = i64f(m::round((((y_7032 as f64) - ((m::pow((i_7037 as f64), 0.8) * rise_7034) * e_7041)) - (h_7038 * 0.6))));
                self.f_vl_944_1((x_7031 + (i_7037 as f64)), yy_7042, i64f(m::round(h_7038)), &c_7039, (a_7036 * (1.0 - (((i_7037 as f64) / (n_7033 as f64)) * 0.7))));
                if (h_7038 > 2.4) {
                    self.f_vl_944_1((x_7031 + (i_7037 as f64)), ((yy_7042 + i64f(m::round(h_7038))) - 1), 1, &c2_7040, (a_7036 * (1.0 - ((i_7037 as f64) / (n_7033 as f64)))));
                }
            }
            i_7037 = i_7037 + 1;
        }
    }

    fn f_rect_941_3(&self, x_6559: f64, y_6560: i64, w_6561: i64, h_6562: i64, c_6563: [f64; 3], a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563;
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (i64f(m::floor(x_6559)) as f64);
        y0_6566 = (y_6560 as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563[0];
        g_6573 = c_6563[1];
        b_6574 = c_6563[2];
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_2(&self, x_6580: f64, y_6581: i64, w_6582: i64, c_6583: [f64; 3], a_6584: f64) {
        self.f_rect_941_3(x_6580, y_6581, w_6582, 1, c_6583, a_6584);
    }

    fn f_steamer_1011(&self) {
        let mut u_7024: f64 = f64::NAN;
        let mut x_7025: f64 = f64::NAN;
        let mut y_7026: i64 = 0;
        let mut i_7027: i64 = 0;
        let mut c_7028: Arr<f64> = <Arr<f64>>::u();
        let mut w_7029: Arr<f64> = <Arr<f64>>::u();
        let mut l_7030: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10294: i64 = 0;
        u_7024 = self.g_S_6424.r().d[21].get();
        x_7025 = self.f_at_986((2280.0 + u_7024), 0.42);
        y_7026 = 36;
        if ((x_7025 < -26.0) || (x_7025 > 132.0)) {
            return;
        }
        w_7029 = self.f_A_952(&Arr::of(vec![255.0, 250.0, 240.0]), 0.2);;
        c_7028 = self.f_mix_939(&self.f_A_952(&Arr::of(vec![124.0, 148.0, 180.0]), 0.2), &Arr::of(vec![255.0, 216.0, 112.0]), self.g_NLIT_6443.get());;
        self.f_hl_943_1((x_7025 - 9.0), (y_7026 - 1), 19, &w_7029, f64::NAN);
        self.f_hl_943_1((x_7025 - 8.0), y_7026, 17, &self.f_A_952(&Arr::of(vec![224.0, 96.0, 76.0]), 0.2), f64::NAN);
        self.f_rect_941_2((x_7025 - 6.0), (y_7026 - 4), 13, 3, &w_7029, f64::NAN);
        i_7027 = 0;;
        'l1: while (i_7027 < 6) {
            self.f_px_942_1(((x_7025 - 5.0) + ((i_7027 * 2) as f64)), (y_7026 - 3), &c_7028, f64::NAN);
            i_7027 = i_7027 + 1;
        }
        self.f_hl_943_1((x_7025 - 7.0), (y_7026 - 5), 15, &self.f_A_952(&Arr::of(vec![232.0, 196.0, 156.0]), 0.2), f64::NAN);
        self.f_rect_941_2((x_7025 - 1.0), (y_7026 - 9), 2, 4, &self.f_A_952(&Arr::of(vec![224.0, 96.0, 76.0]), 0.2), f64::NAN);
        self.f_hl_943_1((x_7025 - 1.0), (y_7026 - 9), 2, &self.f_A_952(&Arr::of(vec![72.0, 80.0, 108.0]), 0.2), f64::NAN);
        self.f_rect_941_2((x_7025 - 2.0), (y_7026 - 2), 4, 2, &self.f_A_952(&Arr::of(vec![216.0, 204.0, 212.0]), 0.2), f64::NAN);
        self.f_vl_944_1((x_7025 + 7.0), (y_7026 - 8), 4, &self.f_A_952(&Arr::of(vec![184.0, 152.0, 152.0]), 0.2), f64::NAN);
        self.f_puff_1012_1(x_7025, (y_7026 - 10), 15, 0.45, 5, 0.55);
        l_7030 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);;
        self.f_hl_943_1((x_7025 - 15.0), (y_7026 + 1), 24, &l_7030, 0.55);
        self.f_hl_943_1((x_7025 - 20.0), (y_7026 + 2), 14, &l_7030, 0.3);
        if (self.g_NLIT_6443.get() > 0.3) {
            i_2_10294 = 0;;
            'l2: while (i_2_10294 < 4) {
                self.f_hl_943_2(((x_7025 - 5.0) + ((i32i(i_2_10294) & i32i(1)) as f64)), ((y_7026 + 2) + i_2_10294), (9 - i_2_10294), [255.0, 200.0, 112.0], ((0.4 * self.g_NLIT_6443.get()) * (1.0 - ((i_2_10294 as f64) / 5.0))));
                i_2_10294 = i_2_10294 + 1;
            }
        }
    }

    fn f_plume_1018(&self, x0_7102: i64, y0_7103: i64, z_7104: f64) {
        let mut i_7105: i64 = 0;
        let mut h_7106: f64 = f64::NAN;
        let mut y_7107: f64 = f64::NAN;
        let mut c_7108: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7109: Arr<f64> = <Arr<f64>>::u();
        let mut w_7110: f64 = f64::NAN;
        let mut L_7111: i64 = 0;
        let mut fl2_7112: f64 = f64::NAN;
        let mut a_7113: f64 = f64::NAN;
        c_7108 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.55 * self.g_D_6421.get()) + 0.25)), &self.g_HZC_6435.get(), 0.12);
        c2_7109 = self.f_mix_939(&c_7108, &self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![124.0, 124.0, 156.0]), 0.4), 0.42);
        L_7111 = 46;
        fl2_7112 = (1.0 - (0.6 * self.f_clamp_936_2(self.g_WD_6438.get(), 0.0, 1.0)));
        i_7105 = 0;;
        'l1: while (i_7105 < L_7111) {
            'c1: {
                if ((x0_7102 + i_7105) > 106) {
                    break 'l1;
                }
                w_7110 = ((i_7105 as f64) / (L_7111 as f64));;
                h_7106 = (((2.4 + (9.0 * w_7110)) * (0.55 + (0.8 * self.f_n1_949_0((((i_7105 as f64) / 5.0) - (self.g_t_6425.get() * 2.1)), 21)))) + (1.8 * (self.f_n1_949_0((((i_7105 as f64) / 1.8) - (self.g_t_6425.get() * 3.4)), 23) - 0.5)));;
                if (i_7105 > 24) {
                    h_7106 = ((h_7106 * m::pow((((L_7111 - i_7105) as f64) / ((L_7111 - 24) as f64)), 0.8)) + (1.6 * (self.f_n1_949_0((((i_7105 as f64) / 1.5) - (self.g_t_6425.get() * 3.0)), 25) - 0.5)));;
                }
                if (h_7106 < 0.8) {
                    break 'c1;
                }
                y_7107 = ((((y0_7103 - 1) as f64) - ((m::pow((i_7105 as f64), 0.62) * 1.25) * fl2_7112)) - (h_7106 * 0.5));;
                a_7113 = (0.96 - (0.3 * w_7110));
                self.f_vl_944_0((x0_7102 + i_7105), i64f(m::round(y_7107)), 1.max(i64f(m::round(h_7106))), &c_7108, a_7113);
                if (h_7106 > 3.0) {
                    self.f_vl_944_0((x0_7102 + i_7105), i64f(m::round((y_7107 + (h_7106 * 0.62)))), 1.max(i64f(m::round((h_7106 * 0.38)))), &c2_7109, (a_7113 * 0.9));
                }
            }
            i_7105 = i_7105 + 1;
        }
    }

    fn f_curve_1017(&self) {
        let mut K_7065: f64 = f64::NAN;
        let mut F_7066: i64 = 0;
        let mut ca_7067: f64 = f64::NAN;
        let mut sa_7068: f64 = f64::NAN;
        let mut s_7069: f64 = f64::NAN;
        let mut th_7070: f64 = f64::NAN;
        let mut f0_7071: f64 = f64::NAN;
        let mut la_7072: f64 = f64::NAN;
        let mut d_7073: f64 = f64::NAN;
        let mut sd_7074: f64 = f64::NAN;
        let mut x_7075: i64 = 0;
        let mut px0_7076: i64 = 0;
        let mut x1_7077: i64 = 0;
        let mut z_7078: f64 = f64::NAN;
        let mut yr_7079: i64 = 0;
        let mut yt_7080: i64 = 0;
        let mut i_7081: f64 = f64::NAN;
        let mut u_7082: f64 = f64::NAN;
        let mut e_7083: f64 = f64::NAN;
        let mut ck_7084: i64 = 0;
        let mut yb_7085: i64 = 0;
        let mut st_7086: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7087: Arr<f64> = <Arr<f64>>::u();
        let mut s3_7088: Arr<f64> = <Arr<f64>>::u();
        let mut wh_7089: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7090: Arr<f64> = <Arr<f64>>::u();
        let mut tl_7091: Arr<f64> = <Arr<f64>>::u();
        let mut cr_7092: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7093: Arr<f64> = <Arr<f64>>::u();
        let mut rd_7094: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7095: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7096: f64 = f64::NAN;
        let mut h_7097: i64 = 0;
        let mut v_7098: i64 = 0;
        let mut cx_7099: i64 = 0;
        let mut cy_7100: i64 = 0;
        let mut cz_7101: f64 = f64::NAN;
        let mut u_2_10320: f64 = f64::NAN;
        let mut e_2_10322: i64 = 0;
        let mut e_3_10323: i64 = 0;
        let mut e_4_10324: i64 = 0;
        let mut v_2_10326: f64 = f64::NAN;
        let mut i_2_10328: f64 = f64::NAN;
        let mut i_3_10329: i64 = 0;
        let mut yt_2_10331: i64 = 0;
        K_7065 = (self.g_KA_6454.get() / 40.0);
        F_7066 = 96;
        ca_7067 = 0.766;
        sa_7068 = 0.643;
        px0_7076 = 999;
        ck_7084 = (-1);
        st_7086 = self.f_A_952(&Arr::of(vec![248.0, 232.0, 216.0]), 0.1);
        s2_7087 = self.f_A_952(&Arr::of(vec![216.0, 192.0, 192.0]), 0.1);
        s3_7088 = self.f_A_952(&Arr::of(vec![176.0, 156.0, 176.0]), 0.1);
        wh_7089 = self.f_A_952(&Arr::of(vec![246.0, 249.0, 255.0]), 0.1);
        dk_7090 = self.f_A_952(&Arr::of(vec![64.0, 80.0, 108.0]), 0.1);
        tl_7091 = self.f_A_952(&Arr::of(vec![64.0, 156.0, 156.0]), 0.1);
        cr_7092 = self.f_A_952(&Arr::of(vec![255.0, 240.0, 212.0]), 0.1);
        rf_7093 = self.f_A_952(&Arr::of(vec![164.0, 92.0, 100.0]), 0.1);
        rd_7094 = self.f_A_952(&Arr::of(vec![228.0, 88.0, 76.0]), 0.1);
        gl_7095 = self.f_mix_939(&self.f_A_952(&Arr::of(vec![92.0, 124.0, 160.0]), 0.1), &Arr::of(vec![255.0, 216.0, 120.0]), self.f_clamp_936_2((self.g_NLIT_6443.get() * 1.1), 0.0, 1.0));
        sn_7096 = self.f_sm_948(self.g_cv_6444.get());
        cx_7099 = 0;
        cy_7100 = 0;
        cz_7101 = 0.0;
        if (self.g_KA_6454.get() < 0.03) {
            return;
        }
        if (sn_7096 > 0.4) {
            rf_7093 = self.f_mix_939(&rf_7093, &wh_7089, sn_7096);;
        }
        s_7069 = 118.0;;
        'l1: while (s_7069 > 13.0) {
            'c1: {
                th_7070 = (s_7069 * K_7065);;
                if (th_7070 > 2.9) {
                    break 'c1;
                }
                f0_7071 = (m::sin(th_7070) / K_7065);;
                la_7072 = ((1.0 - m::cos(th_7070)) / K_7065);;
                d_7073 = ((la_7072 * ca_7067) + (f0_7071 * sa_7068));;
                if (d_7073 < 6.0) {
                    break 'c1;
                }
                sd_7074 = ((f0_7071 * ca_7067) - (la_7072 * sa_7068));;
                x1_7077 = i64f(m::round((54.0 + (((F_7066 as f64) * sd_7074) / d_7073))));;
                if (x1_7077 == px0_7076) {
                    break 'c1;
                }
                if (px0_7076 == 999) {
                    px0_7076 = (x1_7077 - 1);;
                }
                z_7078 = ((F_7066 as f64) / d_7073);;
                x_7075 = (px0_7076 + 1);;
                'l2: while (x_7075 <= x1_7077) {
                    'c2: {
                        if ((x_7075 < 4) || (x_7075 > 106)) {
                            break 'c2;
                        }
                        yr_7079 = i64f(m::round((28.0 + (3.7 * z_7078))));;
                        h_7097 = 2.max(i64f(m::round((0.9 * z_7078))));;
                        yb_7085 = i64f(m::round((28.0 + (12.5 * z_7078))));;
                        u_7082 = (s_7069 / 10.0);;
                        u_7082 = (u_7082 - (i64f(m::floor(u_7082)) as f64));;
                        e_7083 = (m::abs((u_7082 - 0.5)) * 2.0);;
                        v_7098 = (if (e_7083 > 0.74) { yb_7085 } else { ((yr_7079 + h_7097) + i64f(m::round(((((1.0 - m::sqrt((1.0 - ((e_7083 * e_7083) / 0.56)))) * 3.6) * z_7078) + (0.8 * z_7078))))) });;
                        if (v_7098 > (48 + 1)) {
                            v_7098 = (48 + 1);;
                        }
                        self.f_vl_944_0(x_7075, (yr_7079 + 1), ((v_7098 - yr_7079) - 1), &(if (((u_7082 > 0.5) && (u_7082 < 0.92)) && (e_7083 > 0.74)) { st_7086.clone() } else { (if (e_7083 > 0.74) { s3_7088.clone() } else { s2_7087.clone() }) }), f64::NAN);
                        self.f_vl_944_0(x_7075, (yr_7079 + 1), 1.max((i32i(h_7097) >> (1 & 31))), &st_7086, f64::NAN);
                        self.f_hl_943_0(x_7075, (yr_7079 + 1), 1, &(if (sn_7096 > 0.3) { wh_7089.clone() } else { st_7086.clone() }), f64::NAN);
                        if ((s_7069 < 84.0) && (s_7069 > 62.0)) {
                            i_7081 = self.g_LOCO_6514.get(i64f(m::floor((((s_7069 - 62.0) / 22.0) * (self.g_LOCO_6514.len() as f64)))));;
                            e_2_10322 = i64f(m::round(((4.4 * z_7078) * i_7081)));;
                            yt_7080 = (yr_7079 - e_2_10322);;
                            self.f_vl_944_0(x_7075, yt_7080, e_2_10322, &dk_7090, f64::NAN);
                            i_2_10328 = ((s_7069 - 62.0) / 22.0);;
                            if (i_2_10328 < 0.22) {
                                self.f_vl_944_0(x_7075, yt_7080, 1, &rf_7093, f64::NAN);
                                if ((i_2_10328 > 0.05) && (i_2_10328 < 0.17)) {
                                    self.f_vl_944_0(x_7075, (yt_7080 + 2), 2, &self.f_mix_939(&gl_7095, &Arr::of(vec![255.0, 176.0, 96.0]), (self.g_NLIT_6443.get() * 0.5)), f64::NAN);
                                }
                            } else {
                                if (i_2_10328 < 0.86) {
                                    self.f_vl_944_0(x_7075, (yr_7079 - i64f(m::round(((4.4 * z_7078) * 0.62)))), 1, &self.f_mix_939(&dk_7090, &Arr::of(vec![196.0, 216.0, 232.0]), 0.45), f64::NAN);
                                }
                            }
                            self.f_vl_944_0(x_7075, (yr_7079 - 1.max(i64f(m::round((1.1 * z_7078))))), 1, &rd_7094, f64::NAN);
                            if ((i_2_10328 > 0.755) && !(cx_7099 != 0)) {
                                cx_7099 = x_7075;;
                                cy_7100 = yt_7080;;
                                cz_7101 = z_7078;;
                            }
                            if ((i_2_10328 > 0.95) && ((self.g_U_6422.get() + self.g_N_6423.get()) > 0.2)) {
                                self.f_glow_947_0(x_7075, (yr_7079 - 3), 5, &Arr::of(vec![255.0, 224.0, 160.0]), (0.4 * (self.g_U_6422.get() + self.g_N_6423.get())));
                            }
                        } else {
                            if (s_7069 <= 62.0) {
                                i_3_10329 = (if (s_7069 < 55.0) { i64f(m::floor(((55.0 - s_7069) / 16.0))) } else { 9 });;
                                u_2_10320 = (if (s_7069 < 55.0) { (((55.0 - s_7069) / 16.0) - (i_3_10329 as f64)) } else { ((62.0 - s_7069) / 7.0) });;
                                if ((u_2_10320 > 0.045) && (u_2_10320 < 0.955)) {
                                    if (i_3_10329 == 9) {
                                        e_3_10323 = i64f(m::round((2.8 * z_7078)));;
                                        self.f_vl_944_0(x_7075, (yr_7079 - e_3_10323), e_3_10323, &dk_7090, f64::NAN);
                                        self.f_vl_944_0(x_7075, (yr_7079 - e_3_10323), 1, &self.f_A_952(&Arr::of(vec![84.0, 72.0, 92.0]), f64::NAN), f64::NAN);
                                    } else {
                                        e_4_10324 = i64f(m::round((4.5 * z_7078)));;
                                        yt_2_10331 = (yr_7079 - e_4_10324);;
                                        self.f_vl_944_0(x_7075, yt_2_10331, e_4_10324, &tl_7091, f64::NAN);
                                        self.f_vl_944_0(x_7075, yt_2_10331, 1.max(i64f(m::round((0.7 * z_7078)))), &rf_7093, f64::NAN);
                                        self.f_vl_944_0(x_7075, (yt_2_10331 + 1.max(i64f(m::round((0.7 * z_7078))))), 2.max(i64f(m::round((1.7 * z_7078)))), &cr_7092, f64::NAN);
                                        v_2_10326 = (u_2_10320 * 6.5);;
                                        v_2_10326 = (v_2_10326 - (i64f(m::floor(v_2_10326)) as f64));;
                                        if ((((v_2_10326 > 0.3) && (v_2_10326 < 0.85)) && (u_2_10320 > 0.08)) && (u_2_10320 < 0.92)) {
                                            self.f_vl_944_0(x_7075, (yt_2_10331 + 2.max(i64f(m::round((1.05 * z_7078))))), 1.max(i64f(m::round((1.1 * z_7078)))), &gl_7095, f64::NAN);
                                        }
                                        self.f_vl_944_0(x_7075, (yr_7079 - 1.max(i64f(m::round((0.45 * z_7078))))), 1.max(i64f(m::round((0.45 * z_7078)))), &dk_7090, f64::NAN);
                                    }
                                }
                            }
                        }
                    }
                    x_7075 = x_7075 + 1;
                }
                px0_7076 = x1_7077;;
            }
            s_7069 = (s_7069 - (if (s_7069 > 60.0) { 0.35 } else { 0.2 }));;
        }
        if (cx_7099 != 0) {
            self.f_plume_1018(cx_7099, (cy_7100 - 1), cz_7101);
        }
    }

    fn f_wrap_956_3(&self, v_6660: i64, n_6661: i64) -> f64 {
        return ((((v_6660 as f64) % (n_6661 as f64)) + (n_6661 as f64)) % (n_6661 as f64));
    }

    fn f_poleOff_1016(&self, X_7064: f64) -> bool {
        let mut X_2_10308: f64 = f64::NAN;
        X_2_10308 = self.f_wrap_956_2(X_7064, 4200);;
        return (((((self.f_inR_992_1(X_2_10308, self.g_TUN_6400, 40) || self.f_inR_992_1(X_2_10308, self.g_BRG_6417, 20)) || self.f_inR_992_1(X_2_10308, self.g_STN_6419, 40)) || self.f_inR_992_1(X_2_10308, self.g_CURVES_6416.get(0), 60)) || self.f_inR_992_1(X_2_10308, self.g_CURVES_6416.get(1), 60)) || self.f_inR_992_1(X_2_10308, self.g_LAKE_6418, 0));
    }

    fn f_poles_1015(&self) {
        let mut i_7054: i64 = 0;
        let mut x_7055: f64 = f64::NAN;
        let mut y_7056: i64 = 0;
        let mut u_7057: i64 = 0;
        let mut n_7058: i64 = 0;
        let mut a_7059: i64 = 0;
        let mut c_7060: Arr<f64> = <Arr<f64>>::u();
        let mut w_7061: Arr<f64> = <Arr<f64>>::u();
        let mut bad_7062: bool = false;
        let mut X_7063: f64 = f64::NAN;
        let mut x_3_10306: f64 = f64::NAN;
        n_7058 = 150;
        a_7059 = i64f(m::floor(((self.g_V_6451.get() - 70.0) / (n_7058 as f64))));
        c_7060 = self.f_A_952(&Arr::of(vec![160.0, 128.0, 144.0]), f64::NAN);
        w_7061 = self.f_mix_939(&self.f_A_952(&Arr::of(vec![124.0, 116.0, 152.0]), f64::NAN), &self.g_SK_6429.r().get(1), 0.35);
        i_7054 = a_7059;;
        'l1: while (i_7054 < (a_7059 + 3)) {
            X_7063 = self.f_wrap_956_3((i_7054 * n_7058), 4200);;
            bad_7062 = (self.f_poleOff_1016(X_7063) || self.f_poleOff_1016((X_7063 + (n_7058 as f64))));;
            if !bad_7062 {
                u_7057 = 0;;
                'l2: while (u_7057 <= n_7058) {
                    'c2: {
                        x_7055 = (self.g_OX_6455.get() + (i64f(m::round(((((i_7054 * n_7058) + u_7057) as f64) - self.g_V_6451.get()))) as f64));;
                        if ((x_7055 < 4.0) || (x_7055 > 106.0)) {
                            break 'c2;
                        }
                        y_7056 = (7 + i64f(m::round(((26.0 * ((u_7057 as f64) / (n_7058 as f64))) * (1.0 - ((u_7057 as f64) / (n_7058 as f64)))))));;
                        self.f_px_942_1(x_7055, y_7056, &w_7061, 0.6);
                        self.f_px_942_1(x_7055, (y_7056 + 4), &w_7061, 0.5);
                    }
                    u_7057 = u_7057 + 1;
                }
            }
            if !self.f_poleOff_1016(X_7063) {
                x_3_10306 = (self.g_OX_6455.get() + (i64f(m::round((((i_7054 * n_7058) as f64) - self.g_V_6451.get()))) as f64));;
                self.f_vl_944_1(x_3_10306, 5, 44, &c_7060, f64::NAN);
                self.f_vl_944_1((x_3_10306 + 1.0), 5, 44, &self.f_A_952(&Arr::of(vec![200.0, 164.0, 168.0]), f64::NAN), f64::NAN);
                self.f_hl_943_1((x_3_10306 - 3.0), 7, 8, &c_7060, f64::NAN);
                self.f_hl_943_1((x_3_10306 - 3.0), 11, 8, &c_7060, f64::NAN);
                self.f_px_942_1((x_3_10306 - 3.0), 6, &self.f_A_952(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN), f64::NAN);
                self.f_px_942_1((x_3_10306 + 4.0), 6, &self.f_A_952(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN), f64::NAN);
            }
            i_7054 = i_7054 + 1;
        }
    }

    fn f_blit_983_1(&self, s_6840: &R<S13>, f_6841: i64, P_6842: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6843: i64 = 0;
        let mut x_6844: i64 = 0;
        let mut p_6845: f64 = f64::NAN;
        let mut v_6846: i64 = 0;
        let mut r_6847: f64 = f64::NAN;
        let mut w_6848: f64 = f64::NAN;
        let mut m_6849: Ta<u8> = <Ta<u8>>::u();
        let mut o_6850: f64 = f64::NAN;
        let mut off_6851: f64 = f64::NAN;
        w_6848 = s_6840.w_.get();
        m_6849 = s_6840.m_.get();
        off_6851 = self.f_wrap_956_1((((i64f(m::round((self.g_V_6451.get() * (f_6841 as f64)))) + 4) as f64) - self.g_OX_6455.get()), w_6848);
        y_6843 = 0;;
        'l1: while ((y_6843 as f64) < s_6840.h_.get()) {
            'c1: {
                if (((s_6840.y0_.get() + (y_6843 as f64)) < 4.0) || ((s_6840.y0_.get() + (y_6843 as f64)) > 48.0)) {
                    break 'c1;
                }
                p_6845 = ((((s_6840.y0_.get() + (y_6843 as f64)) * 128.0) + 4.0) * 3.0);;
                r_6847 = ((y_6843 as f64) * w_6848);;
                o_6850 = off_6851;;
                x_6844 = 4;;
                'l2: while (x_6844 <= 106) {
                    v_6846 = (m_6849.getif((r_6847 + o_6850)) * 3);;
                    if (v_6846 != 0) {
                        l_g_fb_5.setf(p_6845, P_6842.get(v_6846));;
                        l_g_fb_5.setf((p_6845 + 1.0), P_6842.get((v_6846 + 1)));;
                        l_g_fb_5.setf((p_6845 + 2.0), P_6842.get((v_6846 + 2)));;
                    }
                    if ({ o_6850 = o_6850 + 1.0; o_6850 } == w_6848) {
                        o_6850 = 0.0;;
                    }
                    x_6844 = x_6844 + 1; p_6845 = (p_6845 + 3.0);;
                }
            }
            y_6843 = y_6843 + 1;
        }
    }

    fn f_blitW_984(&self, s_6852: &R<S13>, f_6853: i64, P_6854: &Ta<f64>) {
        let l_g_BEND_6469 = self.g_BEND_6469.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6855: i64 = 0;
        let mut x_6856: i64 = 0;
        let mut p_6857: f64 = f64::NAN;
        let mut v_6858: i64 = 0;
        let mut r_6859: f64 = f64::NAN;
        let mut w_6860: f64 = f64::NAN;
        let mut m_6861: Ta<u8> = <Ta<u8>>::u();
        let mut o_6862: f64 = f64::NAN;
        let mut off_6863: f64 = f64::NAN;
        let mut sh_6864: i64 = 0;
        let mut g_6865: f64 = f64::NAN;
        let mut q_6866: i64 = 0;
        let mut q_3_10141: f64 = f64::NAN;
        w_6860 = s_6852.w_.get();
        m_6861 = s_6852.m_.get();
        off_6863 = self.f_wrap_956_1((((i64f(m::round((self.g_V_6451.get() * (f_6853 as f64)))) + 4) as f64) - self.g_OX_6455.get()), w_6860);
        g_6865 = (if (self.g_WD_6438.get() < 0.3) { 0.0 } else { ((self.g_WD_6438.get() - 0.2) * (0.45 + (0.9 * self.f_gust_954(60.0)))) });
        if (g_6865 < 0.05) {
            self.f_blit_983_1(&s_6852, f_6853, &P_6854);
            return;
        }
        y_6855 = 0;;
        'l1: while ((y_6855 as f64) < s_6852.h_.get()) {
            'c1: {
                if (((s_6852.y0_.get() + (y_6855 as f64)) < 4.0) || ((s_6852.y0_.get() + (y_6855 as f64)) > 48.0)) {
                    break 'c1;
                }
                sh_6864 = i64f(m::round(((g_6865 * m::pow((m::max(0.0, ((48.0 - s_6852.y0_.get()) - (y_6855 as f64))) / 26.0), 1.6)) * 6.0)));;
                p_6857 = (((s_6852.y0_.get() + (y_6855 as f64)) * 128.0) * 3.0);;
                r_6859 = ((y_6855 as f64) * w_6860);;
                o_6862 = off_6863;;
                x_6856 = 4;;
                'l2: while (x_6856 <= (106 + 12)) {
                    'c2: {
                        v_6858 = m_6861.getif((r_6859 + o_6862));;
                        if ({ o_6862 = o_6862 + 1.0; o_6862 } == w_6860) {
                            o_6862 = 0.0;;
                        }
                        if !(v_6858 != 0) {
                            break 'c2;
                        }
                        q_6866 = (if (l_g_BEND_6469.geti(v_6858) != 0) { (x_6856 - sh_6864) } else { x_6856 });;
                        if ((q_6866 < 4) || (q_6866 > 106)) {
                            break 'c2;
                        }
                        q_3_10141 = (p_6857 + ((q_6866 * 3) as f64));;
                        v_6858 = (v_6858 * 3);;
                        l_g_fb_5.setf(q_3_10141, P_6854.get(v_6858));;
                        l_g_fb_5.setf((q_3_10141 + 1.0), P_6854.get((v_6858 + 1)));;
                        l_g_fb_5.setf((q_3_10141 + 2.0), P_6854.get((v_6858 + 2)));;
                    }
                    x_6856 = x_6856 + 1;
                }
            }
            y_6855 = y_6855 + 1;
        }
    }

    fn f_glow_947_1(&self, cx_6611: f64, cy_6612: i64, r_6613: i64, col_6614: &Arr<f64>, a_6615: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6616: i64 = 0;
        let mut j_6617: i64 = 0;
        let mut d_6618: i64 = 0;
        let mut x_6619: i64 = 0;
        let mut y_6620: i64 = 0;
        let mut p_6621: i64 = 0;
        let mut r2_6622: i64 = 0;
        let mut cx_2_9987: i64 = 0;
        let mut cy_2_9988: i64 = 0;
        let mut col_2_9989: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9993: f64 = f64::NAN;
        if (a_6615 < 0.02) {
            return;
        }
        col_2_9989 = self.f_C_1(&col_6614);;
        cx_2_9987 = i64f(m::round(cx_6611));;
        cy_2_9988 = cy_6612;;
        r2_6622 = (r_6613 * r_6613);
        j_6617 = (-r_6613);;
        'l1: while (j_6617 <= r_6613) {
            'c1: {
                y_6620 = (cy_2_9988 + j_6617);;
                if ((y_6620 < 0) || (y_6620 >= 64)) {
                    break 'c1;
                }
                i_6616 = (-r_6613);;
                'l2: while (i_6616 <= r_6613) {
                    'c2: {
                        x_6619 = (cx_2_9987 + i_6616);;
                        d_6618 = ((i_6616 * i_6616) + (j_6617 * j_6617));;
                        if (((d_6618 > r2_6622) || (x_6619 < 0)) || (x_6619 >= 128)) {
                            break 'c2;
                        }
                        d_2_9993 = (a_6615 * (1.0 - (m::sqrt((d_6618 as f64)) / (r_6613 as f64))));;
                        p_6621 = (((y_6620 * 128) + x_6619) * 3);;
                        l_g_fb_5.set(p_6621, m::min(255.0, ((l_g_fb_5.geti(p_6621) as f64) + (col_2_9989.get(0) * d_2_9993))));;
                        l_g_fb_5.set((p_6621 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6621 + 1)) as f64) + (col_2_9989.get(1) * d_2_9993))));;
                        l_g_fb_5.set((p_6621 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6621 + 2)) as f64) + (col_2_9989.get(2) * d_2_9993))));;
                    }
                    i_6616 = i_6616 + 1;
                }
            }
            j_6617 = j_6617 + 1;
        }
    }

    fn f_signal_1014(&self) {
        let mut i_7046: i64 = 0;
        let mut x_7047: f64 = f64::NAN;
        let mut on_7048: f64 = f64::NAN;
        let mut c_7049: Arr<f64> = <Arr<f64>>::u();
        let mut q_7050: f64 = f64::NAN;
        let mut y_7051: i64 = 0;
        let mut j_7052: i64 = 0;
        let mut yy_7053: i64 = 0;
        on_7048 = self.g_S_6424.r().d[6].get();
        q_7050 = self.f_clamp_936_2(self.g_S_6424.r().d[7].get(), 0.0, 1.0);
        y_7051 = 14;
        i_7046 = 0;;
        'l1: while (i_7046 < 7) {
            'c1: {
                x_7047 = self.f_at_986((vg(&self.g_STOPS_6415, i_7046) + 10.0), 1.0);;
                if ((x_7047 < -12.0) || (x_7047 > 128.0)) {
                    break 'c1;
                }
                self.f_vl_944_1(x_7047, (y_7051 - 3), (51 - y_7051), &self.f_A_952(&Arr::of(vec![244.0, 236.0, 240.0]), f64::NAN), f64::NAN);
                self.f_vl_944_1((x_7047 + 1.0), (y_7051 - 3), (51 - y_7051), &self.f_A_952(&Arr::of(vec![164.0, 152.0, 180.0]), f64::NAN), f64::NAN);
                self.f_px_942_1(x_7047, (y_7051 - 4), &self.f_A_952(&Arr::of(vec![228.0, 88.0, 76.0]), f64::NAN), f64::NAN);
                c_7049 = self.f_A_952(&Arr::of(vec![240.0, 88.0, 76.0]), f64::NAN);;
                j_7052 = 0;
                'l2: while (j_7052 < 9) {
                    yy_7053 = (y_7051 + i64f(m::round((((1.0 - q_7050) * (j_7052 as f64)) * 0.7))));
                    self.f_vl_944_1(((x_7047 + 2.0) + (j_7052 as f64)), yy_7053, 3, &(if (j_7052 == 6) { self.f_A_952(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN) } else { c_7049.clone() }), f64::NAN);
                    j_7052 = j_7052 + 1;
                }
                self.f_rect_941_2((x_7047 - 2.0), y_7051, 2, 3, &self.f_mix_939(&Arr::of(vec![88.0, 224.0, 160.0]), &Arr::of(vec![255.0, 80.0, 64.0]), q_7050), f64::NAN);
                self.f_glow_947_1((x_7047 - 1.0), (y_7051 + 1), 7, &self.f_mix_939(&Arr::of(vec![64.0, 200.0, 136.0]), &Arr::of(vec![255.0, 72.0, 56.0]), q_7050), ((0.12 + (0.4 * (self.g_U_6422.get() + self.g_N_6423.get()))) * (0.35 + (0.65 * q_7050))));
            }
            i_7046 = i_7046 + 1;
        }
    }

    fn f_px_942_2(&self, x_6575: i64, y_6576: i64, c_6577: &Arr<f64>, a_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6577 = c_6577.clone();
        let mut p_6579: i64 = 0;
        let mut x_2_9979: i64 = 0;
        let mut y_2_9980: i64 = 0;
        x_2_9979 = x_6575;;
        y_2_9980 = y_6576;;
        if (((((x_2_9979 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9979 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9980 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9980 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6579 = (((y_2_9980 * 128) + x_2_9979) * 3);
        if (a_6578.is_nan() || (a_6578 >= 1.0)) {
            l_g_fb_5.set(p_6579, c_6577.get(0));;
            l_g_fb_5.set((p_6579 + 1), c_6577.get(1));;
            l_g_fb_5.set((p_6579 + 2), c_6577.get(2));;
        } else {
            if (a_6578 > 0.0) {
                { let t0 = p_6579; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6577.get(0) - (l_g_fb_5.geti(p_6579) as f64)) * a_6578)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6579 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6577.get(1) - (l_g_fb_5.geti((p_6579 + 1)) as f64)) * a_6578)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6579 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6577.get(2) - (l_g_fb_5.geti((p_6579 + 2)) as f64)) * a_6578)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_girders_1019(&self) {
        let mut x0_7114: f64 = f64::NAN;
        let mut x1_7115: f64 = f64::NAN;
        let mut P_7116: i64 = 0;
        let mut a_7117: i64 = 0;
        let mut i_7118: i64 = 0;
        let mut x_7119: i64 = 0;
        let mut y_7120: i64 = 0;
        let mut u_7121: f64 = f64::NAN;
        let mut c_7122: Arr<f64> = <Arr<f64>>::u();
        let mut l_7123: Arr<f64> = <Arr<f64>>::u();
        let mut d_7124: Arr<f64> = <Arr<f64>>::u();
        let mut top_7125: i64 = 0;
        let mut bot_7126: i64 = 0;
        let mut sn_7127: f64 = f64::NAN;
        let mut e0_7128: i64 = 0;
        let mut e1_7129: i64 = 0;
        let mut i_2_10337: i64 = 0;
        let mut x_3_10342: i64 = 0;
        x0_7114 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_BRG_6417[0]) * 1.7));
        x1_7115 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_BRG_6417[1]) * 1.7));
        P_7116 = 68;
        c_7122 = self.f_A_952(&self.g_BASE_6467.get(58), f64::NAN);
        l_7123 = self.f_A_952(&self.g_BASE_6467.get(59), f64::NAN);
        d_7124 = self.f_A_952(&Arr::of(vec![76.0, 112.0, 144.0]), f64::NAN);
        top_7125 = 7;
        bot_7126 = 45;
        sn_7127 = self.f_sm_948(self.g_cv_6444.get());
        if ((x1_7115 < ((4 - 4) as f64)) || (x0_7114 > ((106 + 4) as f64))) {
            return;
        }
        e0_7128 = 4.max(i64f(m::round(x0_7114)));;
        e1_7129 = 106.min(i64f(m::round(x1_7115)));;
        i_7118 = 0;;
        'l1: while (((i_7118 * P_7116) as f64) < ((self.g_BRG_6417[1] - self.g_BRG_6417[0]) * 1.7)) {
            'c1: {
                a_7117 = i64f(m::round((x0_7114 + ((i_7118 * P_7116) as f64))));;
                if ((a_7117 > 106) || ((a_7117 + P_7116) < 4)) {
                    break 'c1;
                }
                y_7120 = top_7125;;
                'l2: while (y_7120 <= bot_7126) {
                    u_7121 = (((y_7120 - top_7125) as f64) / ((bot_7126 - top_7125) as f64));;
                    x_7119 = (a_7117 + i64f(m::round(((if ((i32i(i_7118) & i32i(1)) != 0) { (1.0 - u_7121) } else { u_7121 }) * (P_7116 as f64)))));;
                    self.f_rect_941_0(4.max(x_7119), y_7120, 4.min(((x_7119 + 4) - 4)), 1, &c_7122, f64::NAN);
                    if ((x_7119 >= 4) && (x_7119 <= 106)) {
                        self.f_px_942_2(x_7119, y_7120, &l_7123, f64::NAN);
                    }
                    y_7120 = y_7120 + 1;
                }
            }
            i_7118 = i_7118 + 1;
        }
        i_2_10337 = 0;;
        'l3: while (((i_2_10337 * P_7116) as f64) <= (((self.g_BRG_6417[1] - self.g_BRG_6417[0]) * 1.7) + 1.0)) {
            x_3_10342 = i64f(m::round((x0_7114 + ((i_2_10337 * P_7116) as f64))));;
            self.f_rect_941_0(x_3_10342, top_7125, 4, (bot_7126 - top_7125), &c_7122, f64::NAN);
            self.f_vl_944_0(x_3_10342, top_7125, (bot_7126 - top_7125), &l_7123, f64::NAN);
            self.f_vl_944_0((x_3_10342 + 3), top_7125, (bot_7126 - top_7125), &d_7124, f64::NAN);
            i_2_10337 = i_2_10337 + 1;
        }
        if (e1_7129 > e0_7128) {
            self.f_rect_941_0(e0_7128, (top_7125 - 2), ((e1_7129 - e0_7128) + 1), 4, &c_7122, f64::NAN);
            self.f_hl_943_0(e0_7128, (top_7125 - 2), ((e1_7129 - e0_7128) + 1), &(if (sn_7127 > 0.3) { self.f_A_952(&Arr::of(vec![248.0, 250.0, 255.0]), f64::NAN) } else { l_7123.clone() }), f64::NAN);
            self.f_hl_943_0(e0_7128, (top_7125 + 1), ((e1_7129 - e0_7128) + 1), &d_7124, f64::NAN);
            self.f_rect_941_0(e0_7128, (bot_7126 - 1), ((e1_7129 - e0_7128) + 1), 4, &c_7122, f64::NAN);
            self.f_hl_943_0(e0_7128, (bot_7126 - 1), ((e1_7129 - e0_7128) + 1), &(if (sn_7127 > 0.3) { self.f_A_952(&Arr::of(vec![248.0, 250.0, 255.0]), f64::NAN) } else { l_7123.clone() }), f64::NAN);
        }
    }

    fn f_rect_941_4(&self, x_6559: i64, y_6560: i64, w_6561: i64, h_6562: f64, c_6563: &Arr<f64>, a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563.clone();
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (x_6559 as f64);
        y0_6566 = (y_6560 as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (i64f(m::ceil(h_6562)) as f64));
        r_6572 = c_6563.get(0);
        g_6573 = c_6563.get(1);
        b_6574 = c_6563.get(2);
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_2(&self, x_6585: i64, y_6586: i64, h_6587: f64, c_6588: &Arr<f64>, a_6589: f64) {
        self.f_rect_941_4(x_6585, y_6586, 1, h_6587, &c_6588, a_6589);
    }

    fn f_line_946_0(&self, x0_6598: i64, y0_6599: i64, x1_6600: f64, y1_6601: f64, c_6602: &Arr<f64>, a_6603: f64) {
        let mut dx_6604: i64 = 0;
        let mut dy_6605: i64 = 0;
        let mut sx_6606: i64 = 0;
        let mut sy_6607: i64 = 0;
        let mut e_6608: i64 = 0;
        let mut n_6609: i64 = 0;
        let mut q_6610: i64 = 0;
        let mut x0_2_9982: i64 = 0;
        let mut y0_2_9983: i64 = 0;
        let mut x1_2_9984: i64 = 0;
        let mut y1_2_9985: i64 = 0;
        x0_2_9982 = x0_6598;;
        y0_2_9983 = y0_6599;;
        x1_2_9984 = i64f(m::round(x1_6600));;
        y1_2_9985 = i64f(m::round(y1_6601));;
        dx_6604 = (x1_2_9984 - x0_2_9982).abs();
        dy_6605 = (-((y1_2_9985 - y0_2_9983).abs()));
        sx_6606 = (if (x0_2_9982 < x1_2_9984) { 1 } else { (-1) });
        sy_6607 = (if (y0_2_9983 < y1_2_9985) { 1 } else { (-1) });
        e_6608 = (dx_6604 + dy_6605);
        n_6609 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9982, y0_2_9983, &c_6602, a_6603);
            if (((x0_2_9982 == x1_2_9984) && (y0_2_9983 == y1_2_9985)) || ({ let o_ = n_6609; n_6609 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6610 = (2 * e_6608);;
            if (q_6610 >= dy_6605) {
                e_6608 = (e_6608 + dy_6605);;
                x0_2_9982 = (x0_2_9982 + sx_6606);;
            }
            if (q_6610 <= dx_6604) {
                e_6608 = (e_6608 + dx_6604);;
                y0_2_9983 = (y0_2_9983 + sy_6607);;
            }
        }
    }

    fn f_wheel_1021_0(&self, x_7151: i64, y_7152: i64, r_7153: i64, c_7154: &Arr<f64>, l_7155: &Arr<f64>, h_7156: &Arr<f64>) {
        let mut a_7157: f64 = f64::NAN;
        let mut i_7158: i64 = 0;
        if (((x_7151 + r_7153) < 4) || ((x_7151 - r_7153) > 106)) {
            return;
        }
        self.f_disc_945_0(x_7151, y_7152, r_7153, &c_7154, f64::NAN);
        a_7157 = (((-(((self.g_S_6424.r().d[20].get() * 0.8) + self.g_V_6451.get()))) / (r_7153 as f64)) * 0.5);
        self.f_disc_945_0(x_7151, y_7152, (r_7153 - 2), &l_7155, f64::NAN);
        if (r_7153 > 4) {
            self.f_disc_945_0(x_7151, y_7152, 1, &h_7156, f64::NAN);
        } else {
            self.f_px_942_2(x_7151, y_7152, &h_7156, f64::NAN);
        }
        if (r_7153 > 4) {
            i_7158 = 0;;
            'l1: while (i_7158 < 5) {
                self.f_line_946_0(x_7151, y_7152, ((x_7151 as f64) + (m::cos((a_7157 + (((i_7158 as f64) * 6.283185307179586) / 5.0))) * ((r_7153 - 2) as f64))), ((y_7152 as f64) + (m::sin((a_7157 + (((i_7158 as f64) * 6.283185307179586) / 5.0))) * ((r_7153 - 2) as f64))), &c_7154, f64::NAN);
                i_7158 = i_7158 + 1;
            }
        }
    }

    fn f_passing_1020(&self) {
        let mut x0_7130: i64 = 0;
        let mut i_7131: i64 = 0;
        let mut x_7132: i64 = 0;
        let mut u_7134: i64 = 0;
        let mut e_7135: bool = false;
        let mut c_7136: Arr<f64> = <Arr<f64>>::u();
        let mut X_7137: i64 = 0;
        let mut top_7138: i64 = 0;
        let mut sn_7139: f64 = f64::NAN;
        let mut lb_7140: f64 = f64::NAN;
        let mut cr_7141: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7142: Arr<f64> = <Arr<f64>>::u();
        let mut cm_7143: Arr<f64> = <Arr<f64>>::u();
        let mut rf_7144: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7145: Arr<f64> = <Arr<f64>>::u();
        let mut d2_7146: Arr<f64> = <Arr<f64>>::u();
        let mut md_7147: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7148: Arr<f64> = <Arr<f64>>::u();
        let mut bl_7149: Arr<f64> = <Arr<f64>>::u();
        let mut br_7150: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10343: i64 = 0;
        let mut u_3_10346: i64 = 0;
        let mut u_4_10347: f64 = f64::NAN;
        let mut e_3_10349: i64 = 0;
        let mut i_3_10351: i64 = 0;
        let mut i_4_10352: i64 = 0;
        let mut i_5_10353: i64 = 0;
        let mut c_3_10355: Arr<f64> = <Arr<f64>>::u();
        x0_7130 = i64f(m::round(self.g_S_6424.r().d[20].get()));
        top_7138 = 12;
        sn_7139 = self.f_sm_948(self.g_cv_6444.get());
        lb_7140 = self.f_clamp_936_2(self.g_NLIT_6443.get(), 0.0, 1.0);
        cr_7141 = self.f_A_952(&Arr::of(vec![224.0, 120.0, 96.0]), f64::NAN);
        c2_7142 = self.f_A_952(&Arr::of(vec![196.0, 92.0, 88.0]), f64::NAN);
        cm_7143 = self.f_A_952(&Arr::of(vec![255.0, 240.0, 216.0]), f64::NAN);
        rf_7144 = (if (sn_7139 > 0.3) { self.f_A_952(&Arr::of(vec![244.0, 248.0, 255.0]), f64::NAN) } else { self.f_A_952(&Arr::of(vec![140.0, 124.0, 148.0]), f64::NAN) });
        dk_7145 = self.f_A_952(&Arr::of(vec![84.0, 92.0, 128.0]), f64::NAN);
        d2_7146 = self.f_A_952(&Arr::of(vec![60.0, 68.0, 104.0]), f64::NAN);
        md_7147 = self.f_A_952(&Arr::of(vec![132.0, 144.0, 180.0]), f64::NAN);
        gl_7148 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(1), &self.g_SK_6429.r().get(2), 0.4), &Arr::of(vec![255.0, 216.0, 144.0]), lb_7140);
        bl_7149 = self.f_mix_939(&self.f_A_952(&Arr::of(vec![244.0, 216.0, 168.0]), f64::NAN), &Arr::of(vec![255.0, 196.0, 104.0]), lb_7140);
        br_7150 = self.f_A_952(&Arr::of(vec![248.0, 208.0, 128.0]), f64::NAN);
        if ((x0_7130 > 106) || ((x0_7130 + 560) < 4)) {
            return;
        }
        x_7132 = 4;;
        'l1: while (x_7132 <= 106) {
            'c1: {
                X_7137 = (x_7132 - x0_7130);;
                if ((X_7137 < 0) || (X_7137 >= 560)) {
                    break 'c1;
                }
                if (X_7137 < 92) {
                    if (X_7137 < 3) {
                        self.f_vl_944_0(x_7132, 34, 6, &c2_7142, f64::NAN);
                        break 'c1;
                    }
                    if (X_7137 < 66) {
                        u_7134 = (if (X_7137 < 8) { i64f(m::round((((8 - X_7137) as f64) * 0.7))) } else { 0 });;
                        if (X_7137 > 4) {
                            self.f_vl_944_0(x_7132, (18 + u_7134), (16 - u_7134), &dk_7145, f64::NAN);
                            self.f_vl_944_0(x_7132, (19 + u_7134), 2, &md_7147, f64::NAN);
                            self.f_vl_944_0(x_7132, 30, 4, &d2_7146, f64::NAN);
                            if (((X_7137 % 17) < 2) && (X_7137 > 14)) {
                                self.f_vl_944_0(x_7132, 18, 16, &br_7150, f64::NAN);
                            }
                            if (X_7137 < 14) {
                                self.f_vl_944_0(x_7132, (18 + u_7134), (16 - u_7134), &d2_7146, f64::NAN);
                            }
                        }
                        if ((X_7137 > 9) && (X_7137 < 17)) {
                            self.f_vl_944_0(x_7132, 12, 7, &(if (X_7137 < 11) { md_7147.clone() } else { d2_7146.clone() }), f64::NAN);
                        }
                        if ((X_7137 > 7) && (X_7137 < 19)) {
                            self.f_vl_944_0(x_7132, 11, 2, &dk_7145, f64::NAN);
                        }
                        if ((X_7137 > 34) && (X_7137 < 46)) {
                            self.f_vl_944_0(x_7132, (14 + (if ((X_7137 < 36) || (X_7137 > 43)) { 2 } else { 0 })), 5, &br_7150, f64::NAN);
                        }
                    } else {
                        if (X_7137 < 88) {
                            self.f_vl_944_0(x_7132, 14, 22, &dk_7145, f64::NAN);
                            self.f_vl_944_0(x_7132, 12, 2, &rf_7144, f64::NAN);
                            if ((X_7137 > 69) && (X_7137 < 83)) {
                                self.f_vl_944_0(x_7132, 17, 8, &self.f_mix_939(&gl_7148, &Arr::of(vec![255.0, 176.0, 96.0]), (0.3 * lb_7140)), f64::NAN);
                            }
                            self.f_vl_944_0(x_7132, 34, 2, &br_7150, f64::NAN);
                        }
                    }
                    if (X_7137 < 88) {
                        self.f_vl_944_0(x_7132, 34, 2, &cr_7141, f64::NAN);
                        self.f_vl_944_0(x_7132, 36, 3, &d2_7146, f64::NAN);
                    }
                } else {
                    u_3_10346 = ((X_7137 - 92) % 117);;
                    if (u_3_10346 >= 112) {
                        self.f_vl_944_0(x_7132, 20, 20, &d2_7146, f64::NAN);
                        break 'c1;
                    }
                    e_7135 = ((u_3_10346 < 2) || (u_3_10346 > 109));;
                    self.f_vl_944_0(x_7132, (top_7138 + (if e_7135 { 1 } else { 0 })), 3, &rf_7144, f64::NAN);
                    self.f_vl_944_0(x_7132, (top_7138 + 3), 13, &cm_7143, f64::NAN);
                    self.f_vl_944_0(x_7132, (top_7138 + 16), 1, &br_7150, f64::NAN);
                    self.f_vl_944_0(x_7132, (top_7138 + 17), 10, &cr_7141, f64::NAN);
                    self.f_vl_944_0(x_7132, (top_7138 + 26), 2, &c2_7142, f64::NAN);
                    self.f_vl_944_0(x_7132, (top_7138 + 28), 3, &d2_7146, f64::NAN);
                    i_7131 = ((u_3_10346 - 8) % 34);;
                    if (((u_3_10346 > 8) && (u_3_10346 < 108)) && (i_7131 < 23)) {
                        c_7136 = (if ((i_7131 < 1) || (i_7131 > 21)) { br_7150.clone() } else { gl_7148.clone() });;
                        self.f_vl_944_0(x_7132, (top_7138 + 5), 10, &c_7136, f64::NAN);
                        if ((i_7131 > 0) && (i_7131 < 22)) {
                            self.f_vl_944_2(x_7132, (top_7138 + 5), vg(&([4.0, 7.0, 3.0, 5.0]), (i64f(m::floor((((X_7137 - 92) as f64) / 34.0))) % 4)), &bl_7149, f64::NAN);
                            self.f_vl_944_0(x_7132, (top_7138 + 14), 1, &br_7150, f64::NAN);
                        }
                    }
                }
            }
            x_7132 = x_7132 + 1;
        }
        i_3_10351 = 0;;
        'l2: while (i_3_10351 < 4) {
            self.f_wheel_1021_0(((x0_7130 + 22) + (i_3_10351 * 15)), 41, 6, &dk_7145, &md_7147, &c2_7142);
            i_3_10351 = i_3_10351 + 1;
        }
        i_4_10352 = 0;;
        'l3: while (i_4_10352 < 4) {
            x_2_10343 = ((x0_7130 + 92) + (i_4_10352 * 117));;
            self.f_wheel_1021_0((x_2_10343 + 16), 43, 4, &d2_7146, &md_7147, &d2_7146);
            self.f_wheel_1021_0((x_2_10343 + 28), 43, 4, &d2_7146, &md_7147, &d2_7146);
            self.f_wheel_1021_0((x_2_10343 + 86), 43, 4, &d2_7146, &md_7147, &d2_7146);
            self.f_wheel_1021_0((x_2_10343 + 98), 43, 4, &d2_7146, &md_7147, &d2_7146);
            i_4_10352 = i_4_10352 + 1;
        }
        e_3_10349 = (x0_7130 + 12);;
        if ((e_3_10349 > (-90)) && (e_3_10349 < 106)) {
            c_3_10355 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.4 * self.g_D_6421.get()) + 0.2));;
            i_5_10353 = 0;;
            'l4: while (i_5_10353 < 74) {
                u_4_10347 = (((5.5 * self.f_n1_949_0((((i_5_10353 as f64) / 7.0) - (self.g_t_6425.get() * 3.0)), 61)) + (2.0 * self.f_n1_949_0((((i_5_10353 as f64) / 2.0) - (self.g_t_6425.get() * 5.0)), 63))) - ((i_5_10353 as f64) * 0.045));;
                if ((u_4_10347 > 1.0) && ((e_3_10349 + i_5_10353) >= 4)) {
                    self.f_vl_944_0((e_3_10349 + i_5_10353), i64f(m::round((10.0 - (u_4_10347 * 0.75)))), i64f(m::round(u_4_10347)), &c_3_10355, 0.85);
                }
                i_5_10353 = i_5_10353 + 1;
            }
        }
    }

    fn f_steam_1027(&self, a_7202: f64) {
        let mut x_7203: i64 = 0;
        let mut h_7204: f64 = f64::NAN;
        let mut u_7205: f64 = f64::NAN;
        let mut e_7206: f64 = f64::NAN;
        let mut y0_7207: i64 = 0;
        let mut y1_7208: i64 = 0;
        let mut c_7209: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7210: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_10405: i64 = 0;
        c_7209 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.4 * self.g_D_6421.get()) + 0.15)), &self.g_HZC_6435.get(), 0.2);
        c2_7210 = self.f_mix_939(&c_7209, &self.g_SK_6429.r().get(1), 0.45);
        if (a_7202 < 0.03) {
            return;
        }
        x_7203 = 4;;
        'l1: while (x_7203 <= 106) {
            'c1: {
                u_7205 = ((x_7203 as f64) + (self.g_t_6425.get() * 34.0));;
                e_7206 = self.f_n1_949_0((u_7205 / 52.0), 3);;
                h_7204 = (((e_7206 - 0.42) * 17.0) * a_7202);;
                if ((h_7204 < 0.4) || (self.f_n1_949_0((u_7205 / 2.1), 11) > (0.35 + (h_7204 * 0.3)))) {
                    break 'c1;
                }
                y0_7207 = i64f(m::round((((11.0 + (5.0 * self.f_n1_949_0((u_7205 / 33.0), 9))) - (h_7204 * (0.35 + (0.75 * self.f_n1_949_0((u_7205 / 4.2), 5))))) - (1.6 * self.f_n1_949_0((u_7205 / 1.7), 6)))));;
                y1_7208 = i64f(m::round((((11.0 + (5.0 * self.f_n1_949_0((u_7205 / 33.0), 9))) + ((h_7204 * 0.5) * self.f_n1_949_0((u_7205 / 6.1), 7))) + (1.8 * self.f_n1_949_0((u_7205 / 2.3), 8)))));;
                if (y1_7208 < y0_7207) {
                    break 'c1;
                }
                self.f_vl_944_0(x_7203, y0_7207, ((y1_7208 - y0_7207) + 1), &c_7209, 0.62);
                h_2_10405 = (i32i((y1_7208 - y0_7207)) >> (1 & 31));;
                if (h_2_10405 > 0) {
                    self.f_vl_944_0(x_7203, ((y1_7208 - h_2_10405) + 1), h_2_10405, &c2_7210, 0.5);
                }
            }
            x_7203 = x_7203 + 1;
        }
    }

    fn f_petals_1026(&self, a_7193: f64) {
        let mut i_7194: i64 = 0;
        let mut q_7195: f64 = f64::NAN;
        let mut x_7196: f64 = f64::NAN;
        let mut y_7197: f64 = f64::NAN;
        let mut g_7198: f64 = f64::NAN;
        let mut c1_7199: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7200: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7201: Arr<f64> = <Arr<f64>>::u();
        c1_7199 = self.f_A_952(&Arr::of(vec![248.0, 132.0, 172.0]), f64::NAN);
        c2_7200 = self.f_A_952(&Arr::of(vec![255.0, 224.0, 140.0]), f64::NAN);
        c3_7201 = self.f_A_952(&Arr::of(vec![120.0, 196.0, 124.0]), f64::NAN);
        i_7194 = 0;;
        'l1: while (i_7194 < 26) {
            'c1: {
                q_7195 = ((self.g_t_6425.get() * (0.42 + (0.2 * self.f_hsh_938_0(((i_7194 as f64) * 2.7))))) + self.f_hsh_938_0(((i_7194 as f64) * 5.1)));;
                q_7195 = (q_7195 - (i64f(m::floor(q_7195)) as f64));;
                x_7196 = (((106 + 6) as f64) - (q_7195 * 116.0));;
                g_7198 = self.f_gust_954(x_7196);;
                if (self.f_hsh_938_0(((i_7194 as f64) * 3.3)) > (a_7193 * (0.35 + g_7198))) {
                    break 'c1;
                }
                y_7197 = (((12.0 + (34.0 * self.f_hsh_938_0(((i_7194 as f64) * 8.7)))) + (6.0 * m::sin(((q_7195 * 9.0) + (i_7194 as f64))))) - (5.0 * g_7198));;
                self.f_rect_941_0(i64f(m::round(x_7196)), i64f(m::round(y_7197)), 2, (if ((i_7194 % 4) != 0) { 1 } else { 2 }), &(if ((i_7194 % 3) == 0) { c2_7200.clone() } else { (if ((i_7194 % 3) == 1) { c1_7199.clone() } else { c3_7201.clone() }) }), f64::NAN);
            }
            i_7194 = i_7194 + 1;
        }
    }

    fn f_rect_941_5(&self, x_6559: f64, y_6560: f64, w_6561: i64, h_6562: i64, c_6563: &Arr<f64>, a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563.clone();
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (i64f(m::floor(x_6559)) as f64);
        y0_6566 = (i64f(m::floor(y_6560)) as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563.get(0);
        g_6573 = c_6563.get(1);
        b_6574 = c_6563.get(2);
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_3(&self, x_6585: f64, y_6586: f64, h_6587: i64, c_6588: &Arr<f64>, a_6589: f64) {
        self.f_rect_941_5(x_6585, y_6586, 1, h_6587, &c_6588, a_6589);
    }

    fn f_px_942_3(&self, x_6575: f64, y_6576: f64, c_6577: &Arr<f64>, a_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6577 = c_6577.clone();
        let mut p_6579: i64 = 0;
        let mut x_2_9979: i64 = 0;
        let mut y_2_9980: i64 = 0;
        x_2_9979 = i64f(m::floor(x_6575));;
        y_2_9980 = i64f(m::floor(y_6576));;
        if (((((x_2_9979 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9979 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9980 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9980 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6579 = (((y_2_9980 * 128) + x_2_9979) * 3);
        if (a_6578.is_nan() || (a_6578 >= 1.0)) {
            l_g_fb_5.set(p_6579, c_6577.get(0));;
            l_g_fb_5.set((p_6579 + 1), c_6577.get(1));;
            l_g_fb_5.set((p_6579 + 2), c_6577.get(2));;
        } else {
            if (a_6578 > 0.0) {
                { let t0 = p_6579; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6577.get(0) - (l_g_fb_5.geti(p_6579) as f64)) * a_6578)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6579 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6577.get(1) - (l_g_fb_5.geti((p_6579 + 1)) as f64)) * a_6578)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6579 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6577.get(2) - (l_g_fb_5.geti((p_6579 + 2)) as f64)) * a_6578)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_6(&self, x_6559: f64, y_6560: f64, w_6561: i64, h_6562: i64, c_6563: [f64; 3], a_6564: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6563 = c_6563;
        let mut x0_6565: f64 = f64::NAN;
        let mut y0_6566: f64 = f64::NAN;
        let mut x1_6567: f64 = f64::NAN;
        let mut y1_6568: f64 = f64::NAN;
        let mut i_6569: f64 = f64::NAN;
        let mut j_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut j_2_9973: f64 = f64::NAN;
        let mut i_3_9976: f64 = f64::NAN;
        let mut p_3_9978: f64 = f64::NAN;
        x0_6565 = (i64f(m::floor(x_6559)) as f64);
        y0_6566 = (i64f(m::floor(y_6560)) as f64);
        x1_6567 = (x0_6565 + (w_6561 as f64));
        y1_6568 = (y0_6566 + (h_6562 as f64));
        r_6572 = c_6563[0];
        g_6573 = c_6563[1];
        b_6574 = c_6563[2];
        if (x0_6565 < self.g_clip_6.x0_.get()) {
            x0_6565 = self.g_clip_6.x0_.get();;
        }
        if (y0_6566 < self.g_clip_6.y0_.get()) {
            y0_6566 = self.g_clip_6.y0_.get();;
        }
        if (x1_6567 > self.g_clip_6.x1_.get()) {
            x1_6567 = self.g_clip_6.x1_.get();;
        }
        if (y1_6568 > self.g_clip_6.y1_.get()) {
            y1_6568 = self.g_clip_6.y1_.get();;
        }
        if (a_6564.is_nan() || (a_6564 >= 1.0)) {
            j_6570 = y0_6566;;
            'l1: while (j_6570 < y1_6568) {
                i_6569 = x0_6565;; p_6571 = (((j_6570 * 128.0) + x0_6565) * 3.0);;
                'l2: while (i_6569 < x1_6567) {
                    l_g_fb_5.setf(p_6571, r_6572);;
                    l_g_fb_5.setf((p_6571 + 1.0), g_6573);;
                    l_g_fb_5.setf((p_6571 + 2.0), b_6574);;
                    i_6569 = i_6569 + 1.0; p_6571 = (p_6571 + 3.0);;
                }
                j_6570 = j_6570 + 1.0;
            }
        } else {
            if (a_6564 > 0.0) {
                j_2_9973 = y0_6566;;
                'l3: while (j_2_9973 < y1_6568) {
                    i_3_9976 = x0_6565;; p_3_9978 = (((j_2_9973 * 128.0) + x0_6565) * 3.0);;
                    'l4: while (i_3_9976 < x1_6567) {
                        { let t0 = p_3_9978; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6572 - (l_g_fb_5.getif(p_3_9978) as f64)) * a_6564)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9978 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6573 - (l_g_fb_5.getif((p_3_9978 + 1.0)) as f64)) * a_6564)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9978 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6574 - (l_g_fb_5.getif((p_3_9978 + 2.0)) as f64)) * a_6564)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9976 = i_3_9976 + 1.0; p_3_9978 = (p_3_9978 + 3.0);;
                    }
                    j_2_9973 = j_2_9973 + 1.0;
                }
            }
        }
    }

    fn f_falling_1025(&self) {
        let mut i_7181: i64 = 0;
        let mut q_7182: f64 = f64::NAN;
        let mut n_7183: i64 = 0;
        let mut x_7184: f64 = f64::NAN;
        let mut y_7185: f64 = f64::NAN;
        let mut a_7186: f64 = f64::NAN;
        let mut c_7187: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7188: Arr<f64> = <Arr<f64>>::u();
        let mut j_7189: i64 = 0;
        let mut wd_7190: i64 = 0;
        let mut vv_7191: f64 = f64::NAN;
        let mut e_7192: i64 = 0;
        let mut a_2_10363: f64 = f64::NAN;
        let mut a_3_10364: f64 = f64::NAN;
        let mut a_4_10365: f64 = f64::NAN;
        let mut a_5_10366: f64 = f64::NAN;
        let mut a_6_10367: f64 = f64::NAN;
        let mut i_2_10368: i64 = 0;
        let mut i_3_10369: i64 = 0;
        let mut i_4_10370: i64 = 0;
        let mut i_5_10371: i64 = 0;
        let mut i_6_10372: i64 = 0;
        let mut q_3_10374: f64 = f64::NAN;
        let mut q_4_10375: f64 = f64::NAN;
        let mut q_5_10376: f64 = f64::NAN;
        let mut q_6_10377: f64 = f64::NAN;
        let mut q_7_10378: f64 = f64::NAN;
        let mut q_8_10379: f64 = f64::NAN;
        let mut n_3_10381: i64 = 0;
        let mut n_4_10382: i64 = 0;
        let mut n_5_10383: i64 = 0;
        let mut n_6_10384: i64 = 0;
        let mut n_7_10385: i64 = 0;
        let mut x_3_10387: f64 = f64::NAN;
        let mut x_4_10388: f64 = f64::NAN;
        let mut x_5_10389: f64 = f64::NAN;
        let mut x_6_10390: f64 = f64::NAN;
        let mut j_3_10392: i64 = 0;
        let mut j_4_10393: i64 = 0;
        let mut y_3_10395: f64 = f64::NAN;
        let mut e_3_10397: f64 = f64::NAN;
        let mut e_4_10398: f64 = f64::NAN;
        c_7187 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7188 = self.f_mix_939(&self.g_SK_6429.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        wd_7190 = (106 - 4);
        vv_7191 = (self.g_S_6424.r().d[3].get() / 22.0);
        a_7186 = self.g_pr_6428.r().d[0].get();;
        i_7181 = 0;;
        'l1: while ((i_7181 as f64) < (34.0 * a_7186)) {
            q_7182 = ((self.g_t_6425.get() * 1.15) + self.f_hsh_938_0(((i_7181 as f64) * 3.1)));;
            n_7183 = i64f(m::floor(q_7182));;
            q_7182 = (q_7182 - (n_7183 as f64));;
            x_7184 = ((4.0 + (self.f_hsh_938_0((((i_7181 as f64) * 5.3) + ((n_7183 as f64) * 1.7))) * 135.0)) - ((q_7182 * 26.0) * vv_7191));;
            j_7189 = 0;;
            'l2: while (j_7189 < 3) {
                self.f_vl_944_3((x_7184 + ((j_7189 as f64) * 1.1)), ((4.0 + (q_7182 * 46.0)) - ((j_7189 * 2) as f64)), 2, &(if ((i32i(i_7181) & i32i(1)) != 0) { c_7187.clone() } else { c2_7188.clone() }), (0.5 - ((j_7189 as f64) * 0.1)));
                j_7189 = j_7189 + 1;
            }
            i_7181 = i_7181 + 1;
        }
        a_2_10363 = self.g_pr_6428.r().d[1].get();;
        i_2_10368 = 0;;
        'l3: while ((i_2_10368 as f64) < (46.0 * a_2_10363)) {
            q_3_10374 = ((self.g_t_6425.get() * 1.6) + self.f_hsh_938_0(((i_2_10368 as f64) * 3.1)));;
            n_3_10381 = i64f(m::floor(q_3_10374));;
            q_3_10374 = (q_3_10374 - (n_3_10381 as f64));;
            x_3_10387 = ((4.0 + (self.f_hsh_938_0((((i_2_10368 as f64) * 5.3) + ((n_3_10381 as f64) * 1.7))) * 170.0)) - (q_3_10374 * 62.0));;
            j_3_10392 = 0;;
            'l4: while (j_3_10392 < 6) {
                self.f_px_942_3((x_3_10387 + ((j_3_10392 as f64) * 1.3)), ((4.0 + (q_3_10374 * 48.0)) - (j_3_10392 as f64)), &(if ((i32i(i_2_10368) & i32i(1)) != 0) { c_7187.clone() } else { c2_7188.clone() }), (0.6 - ((j_3_10392 as f64) * 0.08)));
                j_3_10392 = j_3_10392 + 1;
            }
            i_2_10368 = i_2_10368 + 1;
        }
        a_3_10364 = self.g_pr_6428.r().d[2].get();;
        i_3_10369 = 0;;
        'l5: while ((i_3_10369 as f64) < (52.0 * a_3_10364)) {
            q_4_10375 = ((self.g_t_6425.get() * 1.6) + self.f_hsh_938_0(((i_3_10369 as f64) * 3.1)));;
            n_4_10382 = i64f(m::floor(q_4_10375));;
            q_4_10375 = (q_4_10375 - (n_4_10382 as f64));;
            self.f_vl_944_3(((4.0 + (self.f_hsh_938_0((((i_3_10369 as f64) * 5.3) + ((n_4_10382 as f64) * 1.7))) * (wd_7190 as f64))) - (q_4_10375 * 6.0)), ((4.0 + (q_4_10375 * 52.0)) - 8.0), 8, &(if ((i32i(i_3_10369) & i32i(1)) != 0) { c_7187.clone() } else { c2_7188.clone() }), 0.42);
            i_3_10369 = i_3_10369 + 1;
        }
        a_4_10365 = self.g_pr_6428.r().d[3].get();;
        i_4_10370 = 0;;
        'l6: while ((i_4_10370 as f64) < (36.0 * a_4_10365)) {
            q_5_10376 = ((self.g_t_6425.get() * (if ((i32i(i_4_10370) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_0(((i_4_10370 as f64) * 3.7)));;
            n_5_10383 = i64f(m::floor(q_5_10376));;
            q_5_10376 = (q_5_10376 - (n_5_10383 as f64));;
            x_4_10388 = ((4.0 + (self.f_hsh_938_0((((i_4_10370 as f64) * 5.9) + ((n_5_10383 as f64) * 1.3))) * 140.0)) - (q_5_10376 * 34.0));;
            y_7185 = (4.0 + (q_5_10376 * 45.0));;
            if ((i32i(i_4_10370) & i32i(1)) != 0) {
                self.f_vl_944_3(x_4_10388, y_7185, 2, &c_7187, 0.7);
                self.f_px_942_3((x_4_10388 + 1.0), (y_7185 - 1.0), &c_7187, 0.5);
            } else {
                self.f_rect_941_6(x_4_10388, y_7185, 2, 2, [244.0, 248.0, 255.0], 0.9);
            }
            i_4_10370 = i_4_10370 + 1;
        }
        a_5_10366 = self.g_pr_6428.r().d[4].get();;
        i_5_10371 = 0;;
        'l7: while ((i_5_10371 as f64) < (58.0 * a_5_10366)) {
            e_7192 = (if ((i_5_10371 % 3) != 0) { 1 } else { 2 });;
            q_6_10377 = (self.f_hsh_938_0(((i_5_10371 as f64) * 3.9)) + (self.g_t_6425.get() * (0.11 + (0.07 * self.f_hsh_938_1((i_5_10371 * 2))))));;
            n_6_10384 = i64f(m::floor(q_6_10377));;
            q_6_10377 = (q_6_10377 - (n_6_10384 as f64));;
            x_5_10389 = (4.0 + self.f_wrap_956_2((((self.f_hsh_938_0((((i_5_10371 as f64) * 9.7) + (n_6_10384 as f64))) * 110.0) + (m::sin(((self.g_t_6425.get() * 0.7) + (i_5_10371 as f64))) * 3.0)) - (self.g_S_6424.r().d[2].get() * (0.35 + (0.3 * (e_7192 as f64))))), 108));;
            self.f_rect_941_1(i64f(m::floor(x_5_10389)), (4 + i64f(m::floor((q_6_10377 * 44.0)))), e_7192, e_7192, [255.0, 255.0, 255.0], f64::NAN);
            i_5_10371 = i_5_10371 + 1;
        }
        a_6_10367 = self.g_pr_6428.r().d[5].get();;
        i_6_10372 = 0;;
        'l8: while ((i_6_10372 as f64) < (38.0 * a_6_10367)) {
            q_7_10378 = ((self.g_t_6425.get() * 0.8) + self.f_hsh_938_0(((i_6_10372 as f64) * 4.7)));;
            n_7_10385 = i64f(m::floor(q_7_10378));;
            q_8_10379 = ((q_7_10378 - (n_7_10385 as f64)) / 0.8);;
            x_6_10390 = (((4 + 6) as f64) + (self.f_hsh_938_0((((i_6_10372 as f64) * 7.3) + ((n_7_10385 as f64) * 2.1))) * ((wd_7190 - 4) as f64)));;
            j_4_10393 = 47;;
            if (q_8_10379 < 0.45) {
                y_3_10395 = ((j_4_10393 as f64) - ((0.45 - q_8_10379) * 118.0));;
                x_6_10390 = (x_6_10390 + ((0.45 - q_8_10379) * 30.0));;
            } else {
                if (q_8_10379 < 0.9) {
                    e_3_10397 = ((q_8_10379 - 0.45) / 0.45);;
                    y_3_10395 = ((j_4_10393 as f64) - (m::sin((e_3_10397 * 3.141592653589793)) * (6.0 + (5.0 * self.f_hsh_938_1((i_6_10372 + n_7_10385))))));;
                    x_6_10390 = (x_6_10390 - (9.0 * e_3_10397));;
                } else {
                    e_4_10398 = m::min(1.0, ((q_8_10379 - 0.9) / 0.35));;
                    y_3_10395 = ((j_4_10393 as f64) - (m::sin((e_4_10398 * 3.141592653589793)) * 2.0));;
                    x_6_10390 = (x_6_10390 - (9.0 + (4.0 * e_4_10398)));;
                }
            }
            self.f_rect_941_1(i64f(m::round(x_6_10390)), (i64f(m::round(y_3_10395)) - 1), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            i_6_10372 = i_6_10372 + 1;
        }
    }

    fn f_edge_1023(&self, x0_7171: f64, x1_7172: f64, st_7173: &Arr<f64>, s2_7174: &Arr<f64>) {
        let mut i_7175: i64 = 0;
        let mut y_7176: i64 = 0;
        let mut x0_2_10359: i64 = 0;
        let mut x1_2_10360: i64 = 0;
        let mut y_3_10362: i64 = 0;
        x0_2_10359 = i64f(m::round(x0_7171));;
        x1_2_10360 = i64f(m::round(x1_7172));;
        i_7175 = 0;;
        'l1: while (i_7175 < 9) {
            if ((((x0_2_10359 - 9) + i_7175) >= 4) && (((x0_2_10359 - 9) + i_7175) <= 106)) {
                y_7176 = 4;;
                'l2: while (y_7176 <= 48) {
                    self.f_px_942_2(((x0_2_10359 - 9) + i_7175), y_7176, &(if ((((y_7176 + (if (i_7175 > 4) { 3 } else { 0 })) % 7) == 0) || (i_7175 == 8)) { s2_7174.clone() } else { st_7173.clone() }), f64::NAN);
                    y_7176 = y_7176 + 1;
                }
            }
            if ((((x1_2_10360 + 1) + i_7175) >= 4) && (((x1_2_10360 + 1) + i_7175) <= 106)) {
                y_3_10362 = 4;;
                'l3: while (y_3_10362 <= 48) {
                    self.f_px_942_2(((x1_2_10360 + 1) + i_7175), y_3_10362, &(if ((((y_3_10362 + (if (i_7175 > 4) { 3 } else { 0 })) % 7) == 0) || (i_7175 == 0)) { s2_7174.clone() } else { st_7173.clone() }), f64::NAN);
                    y_3_10362 = y_3_10362 + 1;
                }
            }
            i_7175 = i_7175 + 1;
        }
    }

    fn f_vl_944_4(&self, x_6585: i64, y_6586: i64, h_6587: i64, c_6588: [f64; 3], a_6589: f64) {
        self.f_rect_941_1(x_6585, y_6586, 1, h_6587, c_6588, a_6589);
    }

    fn f_hl_943_3(&self, x_6580: i64, y_6581: i64, w_6582: i64, c_6583: [f64; 3], a_6584: f64) {
        self.f_rect_941_1(x_6580, y_6581, w_6582, 1, c_6583, a_6584);
    }

    fn f_mirrored_1024(&self, l_7177: f64) {
        let mut w_7178: f64 = f64::NAN;
        let mut r_7179: i64 = 0;
        let mut i_7180: i64 = 0;
        w_7178 = (0.62 * l_7177);
        r_7179 = i64f(m::round((self.g_RCK_6458.get() * 0.6)));
        self.f_rect_941_1(4, 4, 103, 45, [180.0, 100.0, 88.0], (w_7178 * 0.62));
        self.f_rect_941_1(4, 36, 103, 13, [140.0, 76.0, 84.0], (w_7178 * 0.55));
        self.f_rect_941_1((48 + r_7179), 9, 25, 40, [200.0, 124.0, 100.0], (w_7178 * 0.8));
        self.f_rect_941_1((47 + r_7179), 8, 27, 1, [240.0, 192.0, 120.0], (w_7178 * 0.9));
        self.f_vl_944_4((47 + r_7179), 9, 40, [240.0, 192.0, 120.0], (w_7178 * 0.8));
        self.f_vl_944_4((73 + r_7179), 9, 40, [240.0, 192.0, 120.0], (w_7178 * 0.8));
        self.f_rect_941_1((53 + r_7179), 13, 15, 19, [108.0, 124.0, 164.0], (w_7178 * 0.9));
        self.f_rect_941_1((55 + r_7179), 14, 3, 17, [164.0, 184.0, 208.0], (w_7178 * 0.5));
        self.f_hl_943_3((52 + r_7179), 12, 17, [240.0, 192.0, 120.0], (w_7178 * 0.8));
        self.f_hl_943_3((52 + r_7179), 32, 17, [240.0, 192.0, 120.0], (w_7178 * 0.8));
        self.f_rect_941_1((50 + r_7179), 35, 2, 4, [255.0, 224.0, 160.0], w_7178);
        self.f_hl_943_3((8 + r_7179), 19, 33, [240.0, 192.0, 120.0], w_7178);
        self.f_hl_943_3((8 + r_7179), 21, 33, [240.0, 192.0, 120.0], (w_7178 * 0.6));
        self.f_rect_941_1((12 + r_7179), 11, 16, 8, [72.0, 160.0, 160.0], w_7178);
        self.f_rect_941_1((15 + r_7179), 11, 2, 8, [240.0, 208.0, 140.0], (w_7178 * 0.8));
        self.f_rect_941_1((23 + r_7179), 11, 2, 8, [240.0, 208.0, 140.0], (w_7178 * 0.8));
        self.f_hl_943_3((18 + r_7179), 10, 4, [240.0, 208.0, 140.0], (w_7178 * 0.8));
        self.f_rect_941_1((31 + r_7179), 13, 8, 6, [244.0, 220.0, 196.0], (w_7178 * 0.9));
        self.f_hl_943_3((30 + r_7179), 13, 10, [228.0, 124.0, 104.0], (w_7178 * 0.9));
        self.f_glow_947_0((88 + r_7179), 18, 15, &Arr::of(vec![240.0, 176.0, 112.0]), (0.3 * l_7177));
        i_7180 = 0;
        'l1: while (i_7180 < 6) {
            self.f_hl_943_3(((85 + r_7179) - (i32i(i_7180) >> (1 & 31))), (14 + i_7180), (7 + ((i32i(i_7180) >> (1 & 31)) * 2)), [255.0, 224.0, 160.0], (0.85 * l_7177));
            i_7180 = i_7180 + 1;
        }
        self.f_vl_944_4((88 + r_7179), 20, 5, [240.0, 192.0, 120.0], w_7178);
        self.f_rect_941_1(70, 40, 6, 7, [232.0, 176.0, 112.0], (w_7178 * 0.8));
        self.f_hl_943_3(69, 44, 8, [228.0, 228.0, 240.0], (w_7178 * 0.9));
    }

    fn f_tunnel_1022(&self) {
        let mut x0_7159: f64 = f64::NAN;
        let mut x1_7160: f64 = f64::NAN;
        let mut a_7161: i64 = 0;
        let mut b_7162: i64 = 0;
        let mut x_7163: i64 = 0;
        let mut c_7165: Arr<f64> = <Arr<f64>>::u();
        let mut l_7166: f64 = f64::NAN;
        let mut i_7167: i64 = 0;
        let mut st_7168: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7169: Arr<f64> = <Arr<f64>>::u();
        let mut g_7170: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10358: i64 = 0;
        x0_7159 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_TUN_6400[0]) * 2.2));
        x1_7160 = (self.g_OX_6455.get() + (self.f_rel_985(self.g_TUN_6400[1]) * 2.2));
        a_7161 = 4.max(i64f(m::round(x0_7159)));
        b_7162 = 106.min(i64f(m::round(x1_7160)));
        c_7165 = self.f_mix_939(&Arr::of(vec![44.0, 52.0, 88.0]), &self.g_AMB_6430.get(), 0.12);
        l_7166 = self.f_clamp_936_1((0.35 + (self.g_LMP_6433.get() * 0.65)), 0, 1);
        st_7168 = self.f_A_952(&Arr::of(vec![236.0, 224.0, 220.0]), f64::NAN);
        s2_7169 = self.f_A_952(&Arr::of(vec![188.0, 172.0, 184.0]), f64::NAN);
        self.g_TN_6456.set(self.f_clamp_936_2((((b_7162 - a_7161) as f64) / ((106 - 4) as f64)), 0.0, 1.0));;
        if (b_7162 < a_7161) {
            self.g_TN_6456.set(0.0);;
            self.f_edge_1023(x0_7159, x1_7160, &st_7168, &s2_7169);
            return;
        }
        self.f_setClip_18_0(a_7161, 4, ((b_7162 - a_7161) + 1), ((48 - 4) + 1));
        self.f_rect_941_0(a_7161, 4, ((b_7162 - a_7161) + 1), 45, &c_7165, f64::NAN);
        g_7170 = self.f_mix_939(&c_7165, &Arr::of(vec![92.0, 96.0, 136.0]), 0.5);;
        i_7167 = 0;;
        'l1: while (i_7167 < 4) {
            x_7163 = i64f(m::floor((-(self.f_wrap_956_2(((self.g_V_6451.get() * 2.2) + ((i_7167 * 31) as f64)), 62)))));;
            'l2: while (x_7163 < 128) {
                self.f_hl_943_0(x_7163, (12 + (i_7167 * 11)), 34, &g_7170, 0.55);
                self.f_hl_943_0((x_7163 + 4), (13 + (i_7167 * 11)), 22, &g_7170, 0.3);
                x_7163 = (x_7163 + 62);;
            }
            i_7167 = i_7167 + 1;
        }
        x_3_10358 = (i64f(m::floor((-(self.f_wrap_956_2((self.g_V_6451.get() * 2.2), 150))))) + 40);;
        'l3: while (x_3_10358 < (128 + 20)) {
            self.f_glow_947_0(x_3_10358, 14, 10, &Arr::of(vec![255.0, 184.0, 96.0]), 0.4);
            self.f_rect_941_1((x_3_10358 - 1), 13, 3, 2, [255.0, 224.0, 160.0], f64::NAN);
            x_3_10358 = (x_3_10358 + 150);;
        }
        self.f_mirrored_1024(l_7166);
        self.f_setClip_18_0(4, 4, ((106 - 4) + 1), ((48 - 4) + 1));
        self.f_edge_1023(x0_7159, x1_7160, &st_7168, &s2_7169);
    }

    fn f_ice_1030(&self, q_7235: f64) {
        let mut x_7236: i64 = 0;
        let mut y_7237: i64 = 0;
        let mut i_7238: i64 = 0;
        let mut f_7239: f64 = f64::NAN;
        let mut h_7241: i64 = 0;
        let mut sn_7242: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7243: Arr<f64> = <Arr<f64>>::u();
        let mut wh_7244: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10453: i64 = 0;
        sn_7242 = self.f_A_952(&Arr::of(vec![246.0, 249.0, 255.0]), f64::NAN);
        s2_7243 = self.f_A_952(&Arr::of(vec![200.0, 220.0, 244.0]), f64::NAN);
        wh_7244 = self.f_mix_939(&sn_7242, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        y_7237 = 4;; i_7238 = 0;;
        'l1: while (y_7237 <= 48) {
            x_7236 = 4;;
            'l2: while (x_7236 <= 106) {
                f_7239 = ((q_7235 * 0.62) - self.g_FRO_6477.r().get(((y_7237 * 128) + x_7236)));;
                if (f_7239 > 0.0) {
                    self.f_px2_1009_0(x_7236, y_7237, &wh_7244, m::min(0.72, (f_7239 * 4.0)));
                }
                x_7236 = x_7236 + 1;
            }
            y_7237 = y_7237 + 1;
        }
        x_3_10453 = 4;;
        'l3: while (x_3_10453 <= 106) {
            h_7241 = i64f(m::round((q_7235 * (((1.6 + (2.2 * self.f_n1_949_0(((x_3_10453 as f64) / 7.0), 83))) + (8.0 * m::pow(self.f_clamp_936_1((1.0 - (((x_3_10453 - 8) as f64) / 34.0)), 0, 1), 1.6))) + (3.0 * m::sq(self.f_clamp_936_1((1.0 - (((97 - x_3_10453) as f64) / 18.0)), 0, 1)))))));;
            if (h_7241 > 0) {
                self.f_vl_944_0(x_3_10453, ((48 + 1) - h_7241), h_7241, &sn_7242, f64::NAN);
                self.f_px_942_2(x_3_10453, (48 - h_7241), &s2_7243, 0.8);
                if (h_7241 > 3) {
                    self.f_vl_944_0(x_3_10453, ((48 - (i32i(h_7241) >> (1 & 31))) + 1), (i32i(h_7241) >> (1 & 31)), &s2_7243, 0.7);
                }
            }
            x_3_10453 = x_3_10453 + 1;
        }
    }

    fn f_pane_1029(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7220: i64 = 0;
        let mut q_7221: f64 = f64::NAN;
        let mut n_7222: i64 = 0;
        let mut x_7223: i64 = 0;
        let mut y_7224: i64 = 0;
        let mut a_7225: f64 = f64::NAN;
        let mut c_7226: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7227: Arr<f64> = <Arr<f64>>::u();
        let mut v_7228: f64 = f64::NAN;
        let mut j_7229: i64 = 0;
        let mut L_7230: i64 = 0;
        let mut h_7231: i64 = 0;
        let mut e_7232: i64 = 0;
        let mut p_7233: i64 = 0;
        let mut r_7234: i64 = 0;
        let mut a_2_10411: f64 = f64::NAN;
        let mut a_3_10412: f64 = f64::NAN;
        let mut a_4_10413: f64 = f64::NAN;
        let mut a_5_10414: f64 = f64::NAN;
        let mut y_3_10416: i64 = 0;
        let mut y_4_10417: i64 = 0;
        let mut y_5_10418: i64 = 0;
        let mut e_3_10421: f64 = f64::NAN;
        let mut e_4_10422: f64 = f64::NAN;
        let mut e_5_10423: i64 = 0;
        let mut e_6_10424: f64 = f64::NAN;
        let mut x_3_10426: i64 = 0;
        let mut x_4_10427: i64 = 0;
        let mut x_5_10428: i64 = 0;
        let mut x_6_10429: i64 = 0;
        let mut x_7_10430: i64 = 0;
        let mut q_3_10432: f64 = f64::NAN;
        let mut q_4_10433: f64 = f64::NAN;
        let mut q_5_10434: f64 = f64::NAN;
        let mut i_3_10437: i64 = 0;
        let mut i_4_10438: i64 = 0;
        let mut i_5_10439: i64 = 0;
        let mut n_3_10441: i64 = 0;
        let mut n_4_10442: i64 = 0;
        let mut n_5_10443: i64 = 0;
        let mut j_3_10446: i64 = 0;
        let mut j_4_10447: i64 = 0;
        let mut j_5_10448: i64 = 0;
        let mut j_6_10449: i64 = 0;
        let mut h_3_10451: i64 = 0;
        c_7226 = self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        dk_7227 = self.f_mix_939(&self.g_SK_6429.r().get(0), &Arr::of(vec![32.0, 48.0, 80.0]), 0.3);
        v_7228 = (self.g_S_6424.r().d[3].get() / 22.0);
        a_7225 = self.g_pr_6428.r().d[2].get();;
        if (a_7225 > 0.05) {
            y_7224 = 4;;
            'l1: while (y_7224 <= 48) {
                p_7233 = (((y_7224 * 128) + 4) * 3);;
                e_7232 = ((i32i((y_7224 + i64f(m::floor((self.g_t_6425.get() * 5.0))))) & i32i(63)) * 128);;
                x_7223 = 4;;
                'l2: while (x_7223 < (106 - 3)) {
                    q_7221 = self.g_NT_6476.r().get((e_7232 + (i32i((i32f((((x_7223 as f64) + (self.g_t_6425.get() * 46.0)) - ((y_7224 as f64) * 0.5))) >> (1 & 31))) & i32i(127))));;
                    if (q_7221 > (1.02 - (0.44 * a_7225))) {
                        r_7234 = (p_7233 + (if (q_7221 > 0.68) { 9 } else { 6 }));;
                        l_g_fb_5.set(p_7233, (((l_g_fb_5.geti(r_7234) as f64) * 0.8) + (c_7226.get(0) * 0.2)));;
                        l_g_fb_5.set((p_7233 + 1), (((l_g_fb_5.geti((r_7234 + 1)) as f64) * 0.8) + (c_7226.get(1) * 0.2)));;
                        l_g_fb_5.set((p_7233 + 2), (((l_g_fb_5.geti((r_7234 + 2)) as f64) * 0.8) + (c_7226.get(2) * 0.2)));;
                    }
                    x_7223 = x_7223 + 1; p_7233 = (p_7233 + 3);;
                }
                y_7224 = y_7224 + 1;
            }
        }
        a_2_10411 = m::max(m::max(m::max(self.g_pr_6428.r().d[0].get(), self.g_pr_6428.r().d[2].get()), self.g_pr_6428.r().d[1].get()), (self.g_pr_6428.r().d[3].get() * 0.4));;
        if (a_2_10411 > 0.03) {
            i_7220 = 0;;
            'l3: while ((i_7220 as f64) < (26.0 * a_2_10411)) {
                q_3_10432 = (((self.g_t_6425.get() * (0.2 + (0.12 * self.f_hsh_938_0(((i_7220 as f64) * 2.3))))) * (0.6 + (0.4 * v_7228))) + self.f_hsh_938_0(((i_7220 as f64) * 5.7)));;
                n_7222 = i64f(m::floor(q_3_10432));;
                q_3_10432 = (q_3_10432 - (n_7222 as f64));;
                e_3_10421 = (if (q_3_10432 < 0.3) { (q_3_10432 * 0.12) } else { (0.036 + (m::pow(((q_3_10432 - 0.3) / 0.7), 1.4) * 1.1)) });;
                x_3_10426 = i64f(m::round(((4.0 + (self.f_hsh_938_0((((i_7220 as f64) * 3.1) + ((n_7222 as f64) * 1.9))) * 118.0)) - (e_3_10421 * 96.0))));;
                y_3_10416 = i64f(m::round(((((4 + 2) as f64) + (self.f_hsh_938_0((((i_7220 as f64) * 7.9) + ((n_7222 as f64) * 2.7))) * 34.0)) + (e_3_10421 * 11.0))));;
                L_7230 = (if (q_3_10432 < 0.3) { 0 } else { i64f(m::round((3.0 + (7.0 * m::min(1.0, ((q_3_10432 - 0.3) * 3.0)))))) });;
                j_7229 = 1;;
                'l4: while (j_7229 < L_7230) {
                    self.f_px_942_2(((x_3_10426 + 1) + j_7229), (y_3_10416 - i64f(m::round(((j_7229 as f64) * 0.14)))), &c_7226, (0.38 * (1.0 - ((j_7229 as f64) / (L_7230 as f64)))));
                    j_7229 = j_7229 + 1;
                }
                if ((i_7220 % 3) != 0) {
                    self.f_px_942_2(x_3_10426, y_3_10416, &c_7226, 0.85);
                    self.f_px_942_2((x_3_10426 + 1), y_3_10416, &c_7226, 0.55);
                    self.f_px_942_2(x_3_10426, (y_3_10416 + 1), &c_7226, 0.6);
                } else {
                    self.f_rect_941_0(x_3_10426, y_3_10416, 2, 2, &c_7226, 0.8);
                    self.f_px_942_2((x_3_10426 + 1), (y_3_10416 + 1), &dk_7227, 0.35);
                }
                i_7220 = i_7220 + 1;
            }
        }
        a_3_10412 = self.g_pr_6428.r().d[3].get();;
        if (a_3_10412 > 0.03) {
            i_3_10437 = 0;;
            'l5: while ((i_3_10437 as f64) < (11.0 * a_3_10412)) {
                'c5: {
                    q_4_10433 = ((self.g_t_6425.get() * 0.13) + self.f_hsh_938_0(((i_3_10437 as f64) * 4.7)));;
                    n_3_10441 = i64f(m::floor(q_4_10433));;
                    q_4_10433 = (q_4_10433 - (n_3_10441 as f64));;
                    e_4_10422 = (if (q_4_10433 < 0.35) { 0.0 } else { ((q_4_10433 - 0.35) * 0.7) });;
                    x_4_10427 = i64f(m::round(((((4 + 8) as f64) + (self.f_hsh_938_0((((i_3_10437 as f64) * 3.7) + (n_3_10441 as f64))) * 96.0)) - (e_4_10422 * 34.0))));;
                    y_4_10417 = i64f(m::round(((((4 + 5) as f64) + (self.f_hsh_938_0((((i_3_10437 as f64) * 6.1) + ((n_3_10441 as f64) * 1.3))) * 26.0)) + (e_4_10422 * 26.0))));;
                    if (y_4_10417 > (48 - 2)) {
                        break 'c5;
                    }
                    j_3_10446 = (if (q_4_10433 > 0.8) { 1 } else { 0 });;
                    self.f_hl_943_3((x_4_10427 - 1), y_4_10417, (3 + (i32i(i_3_10437) & i32i(1))), [244.0, 248.0, 252.0], f64::NAN);
                    self.f_hl_943_3((x_4_10427 - 2), (y_4_10417 + 1), ((4 - j_3_10446) + (i_3_10437 % 3)), [232.0, 240.0, 250.0], f64::NAN);
                    self.f_hl_943_0((x_4_10427 + 2), y_4_10417, (3 + (i_3_10437 % 3)), &c_7226, 0.4);
                    if (e_4_10422 > 0.05) {
                        j_4_10447 = 1;;
                        'l6: while (j_4_10447 < 6) {
                            self.f_px_942_2(((x_4_10427 + 2) + j_4_10447), (y_4_10417 - (i32i(j_4_10447) >> (1 & 31))), &c_7226, (0.32 - ((j_4_10447 as f64) * 0.05)));
                            j_4_10447 = j_4_10447 + 1;
                        }
                    }
                }
                i_3_10437 = i_3_10437 + 1;
            }
        }
        if (self.g_slu_6445.get() > 0.05) {
            self.f_hl_943_3(4, 4, ((106 - 4) + 1), [244.0, 250.0, 255.0], m::min(1.0, (self.g_slu_6445.get() * 2.0)));
            i_4_10438 = 0;; x_5_10428 = (4 + 5);;
            'l7: while (x_5_10428 < 106) {
                h_7231 = i64f(m::round((self.g_slu_6445.get() * (1.5 + (6.5 * self.f_hsh_938_0(((i_4_10438 as f64) * 3.7)))))));;
                e_5_10423 = (2 + (if (h_7231 > 3) { 1 } else { 0 }));;
                j_5_10448 = 0;;
                'l8: while (j_5_10448 < h_7231) {
                    n_4_10442 = 1.max(i64f(m::round(((e_5_10423 as f64) * (1.0 - ((j_5_10448 as f64) / (h_7231 as f64)))))));;
                    self.f_hl_943_0((x_5_10428 - (i32i(j_5_10448) >> (2 & 31))), ((4 + 1) + j_5_10448), n_4_10442, &self.f_mix_939(&Arr::of(vec![212.0, 232.0, 252.0]), &self.g_SK_6429.r().get(1), 0.2), f64::NAN);
                    self.f_px_942_0((x_5_10428 - (i32i(j_5_10448) >> (2 & 31))), ((4 + 1) + j_5_10448), [255.0, 255.0, 255.0], f64::NAN);
                    j_5_10448 = j_5_10448 + 1;
                }
                x_5_10428 = (x_5_10428 + ((e_5_10423 + 2) + i64f(m::floor((self.f_hsh_938_0(((i_4_10438 as f64) * 5.9)) * 5.0)))));;
                i_4_10438 = i_4_10438 + 1;
            }
        }
        a_4_10413 = m::max(self.g_ha_6450.get(), (self.g_slu_6445.get() * 0.7));;
        if (a_4_10413 > 0.03) {
            x_6_10429 = 4;;
            'l9: while (x_6_10429 <= 106) {
                h_3_10451 = i64f(m::round((a_4_10413 * ((0.4 + (2.6 * self.f_n1_949_0(((x_6_10429 as f64) / 5.0), 81))) + (2.4 * self.f_clamp_936_1((1.0 - (((x_6_10429 - 4) as f64) / 30.0)), 0, 1))))));;
                if (h_3_10451 > 0) {
                    self.f_vl_944_0(x_6_10429, ((48 + 1) - h_3_10451), h_3_10451, &self.f_A_952(&Arr::of(vec![248.0, 252.0, 255.0]), f64::NAN), f64::NAN);
                    if (((i32i(x_6_10429) & i32i(1)) != 0) && (h_3_10451 > 1)) {
                        self.f_px_942_2(x_6_10429, ((48 - h_3_10451) + 2), &self.f_A_952(&Arr::of(vec![196.0, 216.0, 236.0]), f64::NAN), f64::NAN);
                    }
                }
                x_6_10429 = x_6_10429 + 1;
            }
        }
        if (self.g_cv_6444.get() > 0.02) {
            self.f_ice_1030(self.f_sm_948(self.g_cv_6444.get()));
        }
        a_5_10414 = self.g_w1_6427.r().d[3].get();;
        if (a_5_10414 > 0.03) {
            i_5_10439 = 0;;
            'l10: while ((i_5_10439 as f64) < (30.0 * a_5_10414)) {
                q_5_10434 = ((self.g_t_6425.get() * 0.07) + self.f_hsh_938_0(((i_5_10439 as f64) * 2.9)));;
                n_5_10443 = i64f(m::floor(q_5_10434));;
                q_5_10434 = (q_5_10434 - (n_5_10443 as f64));;
                x_7_10430 = i64f(m::round((((4 + 1) as f64) + (self.f_hsh_938_0((((i_5_10439 as f64) * 3.3) + (n_5_10443 as f64))) * 100.0))));;
                y_5_10418 = (34 + i64f(m::floor((self.f_hsh_938_0((((i_5_10439 as f64) * 7.3) + (n_5_10443 as f64))) * 11.0))));;
                if ((q_5_10434 > 0.6) && ((i_5_10439 % 10) == 0)) {
                    e_6_10424 = ((q_5_10434 - 0.6) / 0.4);;
                    j_6_10449 = 1;;
                    'l11: while (j_6_10449 < 9) {
                        if ((j_6_10449 as f64) < (e_6_10424 * 12.0)) {
                            self.f_px_942_2(((x_7_10430 - i64f(m::round((e_6_10424 * 9.0)))) + j_6_10449), (y_5_10418 + i64f(m::round(((e_6_10424 * 6.0) - ((j_6_10449 as f64) * 0.66))))), &c_7226, (0.34 - ((j_6_10449 as f64) * 0.03)));
                        }
                        j_6_10449 = j_6_10449 + 1;
                    }
                    x_7_10430 = (x_7_10430 - i64f(m::round((e_6_10424 * 9.0))));;
                    y_5_10418 = (y_5_10418 + i64f(m::round((e_6_10424 * 6.0))));;
                }
                if (y_5_10418 <= 48) {
                    self.f_px_942_0(x_7_10430, y_5_10418, [255.0, 255.0, 255.0], 0.7);
                    self.f_px_942_2(x_7_10430, (y_5_10418 + 1), &dk_7227, 0.2);
                }
                i_5_10439 = i_5_10439 + 1;
            }
        }
    }

    fn f_R_953(&self, col_6648: &Arr<f64>, L_6649: f64) -> Arr<f64> {
        let mut k_6650: i64 = 0;
        let mut m_6651: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6652: Arr<f64> = <Arr<f64>>::u();
        let mut l_6653: f64 = f64::NAN;
        let mut e_2_10005: Arr<f64> = <Arr<f64>>::u();
        k_6650 = (if tr(L_6649) { i64f(m::round((L_6649 * 8.0))) } else { 0 });
        m_6651 = { let t0 = self.g_RC_6440.r().get((k_6650 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6440.get(); let t2 = k_6650; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6652 = m_6651.get(ckey(&col_6648.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6652.clone().some() {
            return e_6652.clone();
        }
        e_2_10005 = self.f_C_1(&col_6648);;
        l_6653 = (((k_6650 as f64) / 8.0) * self.g_LMP_6433.get());
        return { let t4 = col_6648.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, (e_2_10005.get(0) * ((self.g_DAMB_6431.r().get(0) / 255.0) + (0.4 * l_6653)))), m::min(255.0, (e_2_10005.get(1) * ((self.g_DAMB_6431.r().get(1) / 255.0) + (0.37 * l_6653)))), m::min(255.0, (e_2_10005.get(2) * ((self.g_DAMB_6431.r().get(2) / 255.0) + (0.2 * l_6653))))]); m_6651.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_lamp_1034(&self, L_7267: f64) {
        let mut i_7268: i64 = 0;
        let mut tb_7269: i64 = 0;
        let mut b_7270: Arr<f64> = <Arr<f64>>::u();
        let mut d_7271: Arr<f64> = <Arr<f64>>::u();
        let mut c_7272: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10491: i64 = 0;
        let mut i_3_10492: i64 = 0;
        tb_7269 = i64f(m::round((self.g_SWG_6457.get() * 1.2)));
        b_7270 = self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.9);
        d_7271 = self.f_R_953(&Arr::of(vec![184.0, 140.0, 80.0]), 0.7);
        if (L_7267 > 0.05) {
            self.f_glow_947_0((119 + tb_7269), 20, 17, &Arr::of(vec![232.0, 176.0, 120.0]), (0.2 * L_7267));
        }
        self.f_rect_941_0(117, 31, 6, 2, &d_7271, f64::NAN);
        self.f_rect_941_0(118, 32, 4, 4, &b_7270, f64::NAN);
        self.f_vl_944_0(121, 32, 4, &d_7271, f64::NAN);
        self.f_vl_944_0(119, 24, 8, &b_7270, f64::NAN);
        self.f_vl_944_0(120, 24, 8, &d_7271, f64::NAN);
        i_7268 = 0;;
        'l1: while (i_7268 < 9) {
            c_7272 = self.f_mix_939(&self.f_R_953(&(if (i_7268 > 7) { Arr::of(vec![232.0, 176.0, 136.0]) } else { Arr::of(vec![252.0, 236.0, 208.0]) }), 0.2), &(if (i_7268 > 6) { Arr::of(vec![255.0, 202.0, 112.0]) } else { Arr::of(vec![255.0, 240.0, 184.0]) }), (L_7267 * (0.7 + ((i_7268 as f64) * 0.03))));;
            self.f_hl_943_0(((117 - (i32i(i_7268) >> (1 & 31))) + i64f(m::round(((tb_7269 as f64) * (1.0 - ((i_7268 as f64) / 14.0)))))), (15 + i_7268), (6 + ((i32i(i_7268) >> (1 & 31)) * 2)), &c_7272, f64::NAN);
            i_7268 = i_7268 + 1;
        }
        i_2_10491 = 0;;
        'l2: while (i_2_10491 < 4) {
            self.f_px_942_2(((114 + (i_2_10491 * 3)) + i64f(m::round(((tb_7269 as f64) * 0.4)))), 24, &self.f_R_953(&Arr::of(vec![224.0, 124.0, 104.0]), 0.8), f64::NAN);
            i_2_10491 = i_2_10491 + 1;
        }
        i_3_10492 = 0;;
        'l3: while (i_3_10492 < 3) {
            self.f_vl_944_0(((116 + (i_3_10492 * 3)) + i64f(m::round(((tb_7269 as f64) * 0.6)))), 17, 6, &self.f_R_953(&Arr::of(vec![232.0, 196.0, 160.0]), 0.3), (0.5 * (1.0 - (0.5 * L_7267))));
            i_3_10492 = i_3_10492 + 1;
        }
    }

    fn f_line_946_1(&self, x0_6598: i64, y0_6599: i64, x1_6600: f64, y1_6601: i64, c_6602: &Arr<f64>, a_6603: f64) {
        let mut dx_6604: i64 = 0;
        let mut dy_6605: i64 = 0;
        let mut sx_6606: i64 = 0;
        let mut sy_6607: i64 = 0;
        let mut e_6608: i64 = 0;
        let mut n_6609: i64 = 0;
        let mut q_6610: i64 = 0;
        let mut x0_2_9982: i64 = 0;
        let mut y0_2_9983: i64 = 0;
        let mut x1_2_9984: i64 = 0;
        let mut y1_2_9985: i64 = 0;
        x0_2_9982 = x0_6598;;
        y0_2_9983 = y0_6599;;
        x1_2_9984 = i64f(m::round(x1_6600));;
        y1_2_9985 = y1_6601;;
        dx_6604 = (x1_2_9984 - x0_2_9982).abs();
        dy_6605 = (-((y1_2_9985 - y0_2_9983).abs()));
        sx_6606 = (if (x0_2_9982 < x1_2_9984) { 1 } else { (-1) });
        sy_6607 = (if (y0_2_9983 < y1_2_9985) { 1 } else { (-1) });
        e_6608 = (dx_6604 + dy_6605);
        n_6609 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9982, y0_2_9983, &c_6602, a_6603);
            if (((x0_2_9982 == x1_2_9984) && (y0_2_9983 == y1_2_9985)) || ({ let o_ = n_6609; n_6609 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6610 = (2 * e_6608);;
            if (q_6610 >= dy_6605) {
                e_6608 = (e_6608 + dy_6605);;
                x0_2_9982 = (x0_2_9982 + sx_6606);;
            }
            if (q_6610 <= dx_6604) {
                e_6608 = (e_6608 + dx_6604);;
                y0_2_9983 = (y0_2_9983 + sy_6607);;
            }
        }
    }

    fn f_curtains_1035(&self) {
        let mut y_7273: i64 = 0;
        let mut j_7274: f64 = f64::NAN;
        let mut g_7275: f64 = f64::NAN;
        let mut m_7276: i64 = 0;
        let mut i_7277: i64 = 0;
        let mut u_7278: f64 = f64::NAN;
        let mut c_7279: i64 = 0;
        let mut CC_7280: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut G_7281: f64 = f64::NAN;
        let mut x0_7282: i64 = 0;
        let mut o_7283: f64 = f64::NAN;
        let mut i_2_10494: i64 = 0;
        let mut i_3_10495: i64 = 0;
        let mut y_2_10496: i64 = 0;
        let mut u_3_10498: f64 = f64::NAN;
        let mut o_3_10501: i64 = 0;
        let mut o_4_10502: f64 = f64::NAN;
        let mut g_3_10504: f64 = f64::NAN;
        let mut m_3_10506: i64 = 0;
        CC_7280 = Arr::<Arr<f64>>::of(vec![]);
        G_7281 = self.g_CRT_6459.get();
        x0_7282 = 108;
        i_7277 = 0;;
        'l1: while (i_7277 < 6) {
            { let t0 = i_7277; let t1 = self.f_R_953(&self.g_CUR_6535.get(i_7277), 0.62); CC_7280.set(t0, t1); };
            i_7277 = i_7277 + 1;
        }
        y_7273 = 2;;
        'l2: while (y_7273 < 52) {
            u_7278 = (((y_7273 - 2) as f64) / 49.0);;
            j_7274 = (if (y_7273 < 33) { (1.0 - m::pow((((y_7273 - 2) as f64) / 31.0), 1.7)) } else { 0.0 });;
            o_7283 = (self.g_SWG_6457.get() * (if (y_7273 > 33) { (((y_7273 - 33) as f64) * 0.13) } else { (m::sin((u_7278 * 4.6)) * 0.8) }));;
            g_7275 = ((G_7281 * m::sin((self.f_clamp_936_1((((y_7273 - 3) as f64) / 44.0), 0, 1) * 3.141592653589793))) * (15.0 + (2.6 * m::sin(((self.g_t_6425.get() * 3.2) - ((y_7273 as f64) * 0.2))))));;
            m_7276 = 3.max(i64f(m::round(((((7.0 + (10.0 * j_7274)) + (if (y_7273 > 35) { m::min(3.4, (((y_7273 - 35) as f64) * 0.36)) } else { 0.0 })) + g_7275) + o_7283))));;
            i_2_10494 = 0;;
            'l3: while (i_2_10494 < m_7276) {
                c_7279 = i64f(m::floor(((((i_2_10494 as f64) / (m_7276 as f64)) * 11.0) + (0.35 * m::sin((((y_7273 as f64) * 0.16) + (self.g_t_6425.get() * (0.5 + (G_7281 * 2.4)))))))));;
                self.f_px_942_2((x0_7282 - i_2_10494), y_7273, &CC_7280.clone().getf((Arr::<f64>::of(vec![0.0, 1.0, 2.0, 1.0, 3.0, 5.0, 0.0, 4.0, 2.0, 1.0, 5.0, 0.0])).get(self.f_clamp_936_4(c_7279, 0, 11))), f64::NAN);
                i_2_10494 = i_2_10494 + 1;
            }
            if (self.g_RIA_6442.get() > 0.1) {
                self.f_px_942_2(((x0_7282 + 1) - m_7276), y_7273, &self.g_RIM_6441.get(), (self.g_RIA_6442.get() * 0.7));
            }
            y_7273 = y_7273 + 1;
        }
        if (G_7281 < 0.4) {
            self.f_rect_941_0(101, 33, 8, 2, &self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.7), f64::NAN);
            self.f_hl_943_0(101, 35, 8, &self.f_R_953(&Arr::of(vec![184.0, 140.0, 80.0]), 0.6), f64::NAN);
        } else {
            self.f_rect_941_0(105, 33, 4, 3, &self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.7), f64::NAN);
        }
        o_3_10501 = i64f(m::round(((self.g_SWG_6457.get() * 1.8) - (G_7281 * 3.0))));;
        self.f_line_946_1(102, 36, (102.0 - ((o_3_10501 as f64) * 0.6)), 39, &self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.7), f64::NAN);
        self.f_rect_941_0((101 - o_3_10501), 40, 3, 4, &self.f_R_953(&Arr::of(vec![240.0, 176.0, 96.0]), 0.7), f64::NAN);
        self.f_hl_943_0((101 - o_3_10501), 40, 3, &self.f_R_953(&Arr::of(vec![255.0, 240.0, 184.0]), 0.7), f64::NAN);
        y_2_10496 = 2;;
        'l4: while (y_2_10496 < 52) {
            u_3_10498 = (((y_2_10496 - 2) as f64) / 49.0);;
            g_3_10504 = ((G_7281 * m::sin(((self.f_clamp_936_1((u_3_10498 * 1.1), 0, 1) * 3.141592653589793) * 0.62))) * 6.0);;
            o_4_10502 = ((self.g_SWG_6457.get() * u_3_10498) * 2.4);;
            m_3_10506 = 3.max(i64f(m::round((((5.0 + (2.2 * u_3_10498)) + o_4_10502) + g_3_10504))));;
            i_3_10495 = 0;;
            'l5: while (i_3_10495 < m_3_10506) {
                self.f_px_942_2((1 + i_3_10495), y_2_10496, &CC_7280.getf(vg(&([5.0, 0.0, 1.0, 2.0, 1.0, 3.0, 0.0]), i64f(m::floor((((i_3_10495 as f64) / (m_3_10506 as f64)) * 7.0))))), f64::NAN);
                i_3_10495 = i_3_10495 + 1;
            }
            if ((self.g_RIA_6442.get() > 0.1) && (self.g_N_6423.get() > self.g_U_6422.get())) {
                self.f_px_942_2(m_3_10506, y_2_10496, &self.g_RIM_6441.get(), (self.g_RIA_6442.get() * 0.4));
            }
            y_2_10496 = y_2_10496 + 1;
        }
        self.f_hl_943_0(0, 1, 110, &self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.5), f64::NAN);
        self.f_hl_943_0(0, 2, 110, &self.f_R_953(&Arr::of(vec![184.0, 140.0, 80.0]), 0.4), f64::NAN);
        self.f_px_942_2(110, 1, &self.f_R_953(&Arr::of(vec![255.0, 240.0, 184.0]), 0.6), f64::NAN);
        self.f_px_942_2(110, 2, &self.f_R_953(&Arr::of(vec![248.0, 216.0, 144.0]), 0.6), f64::NAN);
    }

    fn f_line_946_2(&self, x0_6598: i64, y0_6599: i64, x1_6600: i64, y1_6601: i64, c_6602: &Arr<f64>, a_6603: f64) {
        let mut dx_6604: i64 = 0;
        let mut dy_6605: i64 = 0;
        let mut sx_6606: i64 = 0;
        let mut sy_6607: i64 = 0;
        let mut e_6608: i64 = 0;
        let mut n_6609: i64 = 0;
        let mut q_6610: i64 = 0;
        let mut x0_2_9982: i64 = 0;
        let mut y0_2_9983: i64 = 0;
        let mut x1_2_9984: i64 = 0;
        let mut y1_2_9985: i64 = 0;
        x0_2_9982 = x0_6598;;
        y0_2_9983 = y0_6599;;
        x1_2_9984 = x1_6600;;
        y1_2_9985 = y1_6601;;
        dx_6604 = (x1_2_9984 - x0_2_9982).abs();
        dy_6605 = (-((y1_2_9985 - y0_2_9983).abs()));
        sx_6606 = (if (x0_2_9982 < x1_2_9984) { 1 } else { (-1) });
        sy_6607 = (if (y0_2_9983 < y1_2_9985) { 1 } else { (-1) });
        e_6608 = (dx_6604 + dy_6605);
        n_6609 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9982, y0_2_9983, &c_6602, a_6603);
            if (((x0_2_9982 == x1_2_9984) && (y0_2_9983 == y1_2_9985)) || ({ let o_ = n_6609; n_6609 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6610 = (2 * e_6608);;
            if (q_6610 >= dy_6605) {
                e_6608 = (e_6608 + dy_6605);;
                x0_2_9982 = (x0_2_9982 + sx_6606);;
            }
            if (q_6610 <= dx_6604) {
                e_6608 = (e_6608 + dx_6604);;
                y0_2_9983 = (y0_2_9983 + sy_6607);;
            }
        }
    }

    fn f_tea_1036(&self, L_7284: f64) {
        let mut X_7285: i64 = 0;
        let mut Y_7286: i64 = 0;
        let mut i_7287: i64 = 0;
        let mut j_7288: i64 = 0;
        let mut x_7289: i64 = 0;
        let mut e_7290: i64 = 0;
        let mut sl_7291: Arr<f64> = <Arr<f64>>::u();
        let mut s0_7292: Arr<f64> = <Arr<f64>>::u();
        let mut s1_7293: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7294: Arr<f64> = <Arr<f64>>::u();
        let mut te_7295: Arr<f64> = <Arr<f64>>::u();
        let mut t2_7296: Arr<f64> = <Arr<f64>>::u();
        let mut rk_7297: i64 = 0;
        let mut a_7298: f64 = f64::NAN;
        let mut j_2_10508: i64 = 0;
        let mut i_3_10510: i64 = 0;
        let mut i_4_10511: i64 = 0;
        let mut x_3_10513: f64 = f64::NAN;
        X_7285 = 62;
        Y_7286 = 42;
        sl_7291 = self.f_C_1(&Arr::of(vec![228.0, 232.0, 244.0]));
        s0_7292 = self.f_R_953(&Arr::of(vec![240.0, 242.0, 252.0]), 0.6);
        s1_7293 = self.f_R_953(&Arr::of(vec![168.0, 176.0, 204.0]), 0.5);
        s2_7294 = self.f_R_953(&Arr::of(vec![124.0, 132.0, 168.0]), 0.4);
        te_7295 = self.f_mix_939(&self.f_R_953(&Arr::of(vec![224.0, 128.0, 56.0]), 0.8), &Arr::of(vec![255.0, 176.0, 80.0]), (((0.25 * self.g_D_6421.get()) * self.g_SUN_6436.get()) + (0.35 * L_7284)));
        t2_7296 = self.f_mix_939(&te_7295, &Arr::of(vec![140.0, 60.0, 48.0]), 0.3);
        rk_7297 = (if (self.g_S_6424.r().d[3].get() > 1.0) { i64f(m::round(((m::sin((self.g_t_6425.get() * 5.1)) * 0.5) * (0.3 + self.g_w1_6427.r().d[0].get())))) } else { 0 });
        self.f_hl_943_0((X_7285 - 3), 58, 19, &self.f_R_953(&Arr::of(vec![140.0, 80.0, 80.0]), 0.3), 0.5);
        self.f_hl_943_0((X_7285 - 3), 57, 17, &s1_7293, f64::NAN);
        self.f_hl_943_0((X_7285 - 2), 56, 15, &s0_7292, f64::NAN);
        self.f_hl_943_0(X_7285, 57, 11, &s2_7294, f64::NAN);
        Y_7286 = (Y_7286 + 0);;
        j_7288 = 0;;
        'l1: while (j_7288 < 7) {
            i_7287 = 0;;
            'l2: while (i_7287 < 11) {
                'c2: {
                    x_7289 = (X_7285 + i_7287);;
                    e_7290 = (3 + i64f(m::round(((((i_7287 - 5) as f64) * (-self.g_SWG_6457.get())) * 0.24))));;
                    if ((i_7287 == 0) || (i_7287 == 10)) {
                        self.f_px_942_2(x_7289, (Y_7286 + j_7288), &self.f_mix_939(&self.g_SK_6429.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.75);
                        break 'c2;
                    }
                    if (j_7288 >= e_7290) {
                        self.f_px_942_2(x_7289, (Y_7286 + j_7288), &(if (j_7288 == e_7290) { self.f_mix_939(&te_7295, &Arr::of(vec![255.0, 224.0, 160.0]), 0.55) } else { (if (i_7287 > 6) { t2_7296.clone() } else { te_7295.clone() }) }), 0.94);
                    } else {
                        if (i_7287 == 2) {
                            self.f_px_942_0(x_7289, (Y_7286 + j_7288), [255.0, 255.0, 255.0], 0.45);
                        }
                    }
                }
                i_7287 = i_7287 + 1;
            }
            j_7288 = j_7288 + 1;
        }
        self.f_line_946_2((X_7285 + 6), (Y_7286 + 5), ((X_7285 + 9) + rk_7297), (Y_7286 - 3), &s1_7293, f64::NAN);
        self.f_rect_941_0(((X_7285 + 9) + rk_7297), (Y_7286 - 4), 2, 2, &s0_7292, f64::NAN);
        j_2_10508 = 7;;
        'l3: while (j_2_10508 < 14) {
            i_3_10510 = 0;;
            'l4: while (i_3_10510 < 11) {
                self.f_px_942_2((X_7285 + i_3_10510), (Y_7286 + j_2_10508), &(if ((j_2_10508 == 7) || (j_2_10508 == 13)) { s0_7292.clone() } else { (if ((j_2_10508 == 10) && ((i_3_10510 % 3) == 1)) { te_7295.clone() } else { (if (i_3_10510 < 2) { s1_7293.clone() } else { (if (i_3_10510 < 5) { s0_7292.clone() } else { (if (i_3_10510 < 8) { s1_7293.clone() } else { s2_7294.clone() }) }) }) }) }), f64::NAN);
                i_3_10510 = i_3_10510 + 1;
            }
            j_2_10508 = j_2_10508 + 1;
        }
        self.f_vl_944_0((X_7285 + 11), (Y_7286 + 7), 1, &s0_7292, f64::NAN);
        self.f_hl_943_0((X_7285 + 11), (Y_7286 + 7), 3, &s0_7292, f64::NAN);
        self.f_vl_944_0((X_7285 + 14), (Y_7286 + 8), 4, &s1_7293, f64::NAN);
        self.f_hl_943_0((X_7285 + 11), (Y_7286 + 12), 3, &s1_7293, f64::NAN);
        self.f_px_942_2((X_7285 + 13), (Y_7286 + 11), &s1_7293, f64::NAN);
        a_7298 = ((0.5 * (0.5 + (0.5 * self.f_clamp_936_1(((((((self.g_U_6422.get() + self.g_N_6423.get()) + self.g_cv_6444.get()) + self.g_slu_6445.get()) + self.g_w1_6427.r().d[1].get()) + self.g_w1_6427.r().d[10].get()) + self.g_w1_6427.r().d[3].get()), 0, 1)))) * (1.0 - (0.6 * self.g_w1_6427.r().d[6].get())));;
        i_4_10511 = 0;;
        'l5: while (i_4_10511 < 13) {
            x_3_10513 = (((((X_7285 + 5) as f64) + (m::sin((((i_4_10511 as f64) * 0.55) - (self.g_t_6425.get() * 1.7))) * (0.6 + ((i_4_10511 as f64) * 0.12)))) - ((self.g_SWG_6457.get() * (i_4_10511 as f64)) * 0.3)) - ((self.g_CRT_6459.get() * (i_4_10511 as f64)) * 0.7));;
            self.f_rect_941_1(i64f(m::round(x_3_10513)), ((Y_7286 - 1) - i_4_10511), 2, 1, [255.0, 255.0, 255.0], (a_7298 * (1.0 - ((i_4_10511 as f64) / 13.0))));
            if (i_4_10511 > 4) {
                self.f_px_942_0(i64f(m::round((x_3_10513 + (2.5 * m::sin((((i_4_10511 as f64) * 0.4) + self.g_t_6425.get())))))), ((Y_7286 - 1) - i_4_10511), [255.0, 255.0, 255.0], ((a_7298 * 0.5) * (1.0 - ((i_4_10511 as f64) / 13.0))));
            }
            i_4_10511 = i_4_10511 + 1;
        }
    }

    fn f_room_1033(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7255: i64 = 0;
        let mut y_7256: i64 = 0;
        let mut i_7257: i64 = 0;
        let mut m_7258: i64 = 0;
        let mut p_7259: i64 = 0;
        let mut e_7260: Arr<f64> = <Arr<f64>>::u();
        let mut L_7261: f64 = f64::NAN;
        let mut lut_7262: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_7263: f64 = f64::NAN;
        let mut w_7264: i64 = 0;
        let mut o_7265: i64 = 0;
        let mut m_2_10477: i64 = 0;
        let mut i_3_10479: i64 = 0;
        let mut p_2_10480: i64 = 0;
        let mut e_3_10482: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_10484: i64 = 0;
        let mut y_3_10486: i64 = 0;
        let mut q_3_10488: f64 = f64::NAN;
        L_7261 = self.f_clamp_936_2(self.g_LMP_6433.get(), 0.0, 1.0);
        lut_7262 = Arr::<Arr<f64>>::of(vec![]);
        m_7258 = 1;;
        'l1: while (m_7258 < 19) {
            i_7257 = 0;;
            'l2: while (i_7257 < 8) {
                { let t0 = ((m_7258 * 8) + i_7257); let t1 = self.f_R_953(&self.g_MAT_6530.get(m_7258), (((i_7257 as f64) + 0.5) / 8.0)); lut_7262.set(t0, t1); };
                i_7257 = i_7257 + 1;
            }
            m_7258 = m_7258 + 1;
        }
        i_3_10479 = 0;; p_7259 = 0;;
        'l3: while (i_3_10479 < 8192) {
            'c3: {
                m_2_10477 = self.g_RM_6479.r().geti(i_3_10479);;
                if !(m_2_10477 != 0) {
                    break 'c3;
                }
                e_7260 = lut_7262.get(((m_2_10477 * 8) + self.g_RLV_6480.r().geti(i_3_10479)));;
                if (((m_2_10477 > 6) && (m_2_10477 < 10)) && (i_3_10479 > (6912 + 0))) {
                    x_7255 = (i32i(i_3_10479) & i32i(127));;
                    y_7256 = (i32i(i_3_10479) >> (7 & 31));;
                    q_7263 = (0.34 - (((y_7256 - 54) as f64) * 0.035));;
                    o_7265 = ((((47 - ((y_7256 - 54) * 3)) * 128) + self.f_clamp_936_4(x_7255, (4 + 2), (106 - 2))) * 3);;
                    if (y_7256 < (59 + 5)) {
                        l_g_fb_5.set(p_7259, (e_7260.get(0) + (((l_g_fb_5.geti(o_7265) as f64) - e_7260.get(0)) * q_7263)));;
                        l_g_fb_5.set((p_7259 + 1), (e_7260.get(1) + (((l_g_fb_5.geti((o_7265 + 1)) as f64) - e_7260.get(1)) * q_7263)));;
                        l_g_fb_5.set((p_7259 + 2), (e_7260.get(2) + (((l_g_fb_5.geti((o_7265 + 2)) as f64) - e_7260.get(2)) * q_7263)));;
                        break 'c3;
                    }
                }
                l_g_fb_5.set(p_7259, e_7260.get(0));;
                l_g_fb_5.set((p_7259 + 1), e_7260.get(1));;
                l_g_fb_5.set((p_7259 + 2), e_7260.get(2));;
            }
            i_3_10479 = i_3_10479 + 1; p_7259 = (p_7259 + 3);;
        }
        if (self.g_RIA_6442.get() > 0.1) {
            self.f_hl_943_0(8, 51, 92, &self.g_RIM_6441.get(), (self.g_RIA_6442.get() * 0.55));
        }
        q_3_10488 = ((((((self.g_U_6422.get() * self.g_SUN_6436.get()) * 0.5) + ((self.g_N_6423.get() * self.g_MOON_6437.get()) * 0.4)) + ((self.g_D_6421.get() * self.g_SUN_6436.get()) * 0.14)) * (1.0 - self.g_TN_6456.get())) * self.g_S_6424.r().d[22].get());;
        if (q_3_10488 > 0.03) {
            e_3_10482 = (if (self.g_U_6422.get() > self.g_N_6423.get()) { self.f_C_1(&Arr::of(vec![255.0, 180.0, 104.0])) } else { (if (self.g_D_6421.get() > self.g_N_6423.get()) { self.f_C_1(&Arr::of(vec![255.0, 244.0, 208.0])) } else { self.f_C_1(&Arr::of(vec![196.0, 216.0, 255.0])) }) });;
            w_7264 = i64f(m::round(((6.0 * m::sin((self.g_t_6425.get() * 0.21))) + (self.g_KA_6454.get() * 10.0))));;
            y_3_10486 = 44;;
            'l4: while (y_3_10486 < 64) {
                x_3_10484 = ((88 + w_7264) + (i32i((y_3_10486 - 44)) >> (1 & 31)));;
                'l5: while (x_3_10484 < ((110 + w_7264) + (i32i((y_3_10486 - 44)) >> (1 & 31)))) {
                    if (((x_3_10484 < 128) && (self.g_RM_6479.r().geti(((y_3_10486 * 128) + x_3_10484)) > 10)) && (((x_3_10484 - w_7264) - (i32i((y_3_10486 - 44)) >> (1 & 31))) != 99)) {
                        p_2_10480 = (((y_3_10486 * 128) + x_3_10484) * 3);;
                        { let t2 = p_2_10480; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((e_3_10482.get(0) - (l_g_fb_5.geti(p_2_10480) as f64)) * q_3_10488)); l_g_fb_5.set(t2, t4);  };
                        { let t5 = (p_2_10480 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((e_3_10482.get(1) - (l_g_fb_5.geti((p_2_10480 + 1)) as f64)) * q_3_10488)); l_g_fb_5.set(t5, t7);  };
                        { let t8 = (p_2_10480 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((e_3_10482.get(2) - (l_g_fb_5.geti((p_2_10480 + 2)) as f64)) * q_3_10488)); l_g_fb_5.set(t8, t10);  };
                    }
                    x_3_10484 = x_3_10484 + 1;
                }
                y_3_10486 = y_3_10486 + 1;
            }
        }
        self.f_lamp_1034(L_7261);
        self.f_curtains_1035();
        self.f_tea_1036(L_7261);
    }

    fn f_paint_1053(&self) {
        let mut f_7350: f64 = f64::NAN;
        let mut P0_7351: Ta<f64> = <Ta<f64>>::u();
        let mut P1_7352: Ta<f64> = <Ta<f64>>::u();
        let mut P2_7353: Ta<f64> = <Ta<f64>>::u();
        let mut P3_7354: Ta<f64> = <Ta<f64>>::u();
        f_7350 = self.g_w1_6427.r().d[3].get();
        P0_7351 = self.f_tones_982(0, 0.9);
        P1_7352 = self.f_tones_982(1, 0.55);
        P2_7353 = self.f_tones_982(2, 0.22);
        P3_7354 = self.f_tones_982(3, 0.0);
        self.f_setClip_18_0(4, 4, ((106 - 4) + 1), ((48 - 4) + 1));
        if (self.g_TN_6456.get() < 1.0) {
            self.f_sky_978();
            if tr(self.g_S_6424.r().sfr_.r().on_.get()) {
                self.f_draw_610(&self.g_S_6424.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6421.get(), self.g_U_6422.get(), self.g_N_6423.get()], &self.g_SK_6429.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
            }
            self.f_blit_983_0(&self.g_L0_6393.get(), 0.06, &P0_7351);
            self.f_rainbow_980();
            self.f_bank_1028(31, 5, 0.1, 3, (0.55 * f_7350));
            self.f_blit_983_0(&self.g_L1_6394.get(), 0.16, &P1_7352);
            self.f_shuttle_1010();
            self.f_groundTones_1004();
            self.f_ground_1006();
            self.f_glints_1008();
            self.f_bank_1028(35, 6, 0.25, 5, (0.5 * f_7350));
            self.f_blit_983_0(&self.g_L2_6395.get(), 0.36, &P2_7353);
            self.f_chimneys_1013();
            self.f_steamer_1011();
            self.f_bank_1028(41, 6, 0.6, 7, (0.45 * f_7350));
            self.f_curve_1017();
            self.f_poles_1015();
            self.f_blitW_984(&self.g_L3_6396.get(), 1, &P3_7354);
            self.f_signal_1014();
            self.f_blit_983_0(&self.g_L4_6397.get(), 1.7, &P3_7354);
            self.f_girders_1019();
            self.f_passing_1020();
            self.f_steam_1027(m::max(self.g_w1_6427.r().d[10].get(), (0.8 * self.g_w1_6427.r().d[11].get())));
            if (self.g_w1_6427.r().d[6].get() > 0.05) {
                self.f_petals_1026(self.g_w1_6427.r().d[6].get());
            }
            self.f_falling_1025();
        }
        self.f_tunnel_1022();
        self.f_pane_1029();
        self.f_noClip_19();
        self.f_room_1033();
    }

    fn f_evOf_161(&self, c_1464: &R<S8>, ident_1465: Sym) -> R<S1> {
        let mut S_1466: R<S6> = <R<S6>>::u();
        let mut a_1467: R<S1> = <R<S1>>::u();
        S_1466 = c_1464.st_.r().ev_.get();
        a_1467 = (if S_1466.clone().some() { S_1466.act_.get() } else { <R<S1>>::u() });
        return (if (a_1467.clone().some() && (a_1467.d_.r().id_.get() == ident_1465)) { a_1467.clone() } else { <R<S1>>::u() });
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

    fn f_px_942_4(&self, x_6575: f64, y_6576: f64, c_6577: [f64; 3], a_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6577 = c_6577;
        let mut p_6579: i64 = 0;
        let mut x_2_9979: i64 = 0;
        let mut y_2_9980: i64 = 0;
        x_2_9979 = i64f(m::floor(x_6575));;
        y_2_9980 = i64f(m::floor(y_6576));;
        if (((((x_2_9979 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9979 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9980 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9980 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6579 = (((y_2_9980 * 128) + x_2_9979) * 3);
        if (a_6578.is_nan() || (a_6578 >= 1.0)) {
            l_g_fb_5.set(p_6579, c_6577[0]);;
            l_g_fb_5.set((p_6579 + 1), c_6577[1]);;
            l_g_fb_5.set((p_6579 + 2), c_6577[2]);;
        } else {
            if (a_6578 > 0.0) {
                { let t0 = p_6579; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6577[0] - (l_g_fb_5.geti(p_6579) as f64)) * a_6578)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6579 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6577[1] - (l_g_fb_5.geti((p_6579 + 1)) as f64)) * a_6578)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6579 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6577[2] - (l_g_fb_5.geti((p_6579 + 2)) as f64)) * a_6578)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_anon_1055(&self, c_7356: &R<S8>, o_7357: &R<S0>) {
        let mut pg_7358: Sym = Sym(0);
        let mut e_7359: R<S1> = <R<S1>>::u();
        let mut i_7360: i64 = 0;
        let mut first_7361: bool = false;
        let mut hr_7362: f64 = f64::NAN;
        pg_7358 = { let t0 = o_7357.page_.get(); if t0.some() { t0 } else { (if (o_7357.wx_.get() == Sym(136)) { (if (o_7357.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7357.wx_.get() }) } };
        if !self.g_SC_6412.dg(pg_7358).some() {
            pg_7358 = Sym(136);;
        }
        self.g_t_6425.set(c_7356.t_.get());;
        self.g_dt_6426.set(m::min(0.1, { let t1 = c_7356.dt_.get(); if tr(t1) { t1 } else { 0.0 } }));;
        first_7361 = !(c_7356.st_.r().jst3_.get()).some();
        hr_7362 = { let t2 = self.g_HOUR_6411.dg(o_7357.tod_.get()); if tr(t2) { t2 } else { 0.0 } };
        if !self.g_L0_6393.get().some() {
            self.f_build_993();
        }
        if first_7361 {
            { let t3 = c_7356.st_.get(); let t4 = self.f_fresh_1039(pg_7358, hr_7362); t3.jst3_.set(t4); };
        }
        self.g_S_6424.set(c_7356.st_.r().jst3_.get());;
        self.f_weather_1041(pg_7358, hr_7362, first_7361);
        self.f_drive_1052(pg_7358, hr_7362, first_7361);
        self.f_paint_1053();
        if (({ let a_ = self.f_evOf_161(&c_7356, Sym(156)); e_7359 = a_.clone(); a_ }).some() && (self.g_TN_6456.get() < 0.1)) {
            self.f_setClip_18_0(4, 4, 90, 16);
            i_7360 = 0;;
            'l1: while (i_7360 < 12) {
                self.f_px_942_4(((24.0 + (e_7359.p_.get() * 46.0)) - (i_7360 as f64)), ((6.0 + (e_7359.p_.get() * 9.0)) - ((i_7360 as f64) * 0.2)), (if (i_7360 < 2) { [255.0, 255.0, 255.0] } else { [184.0, 200.0, 255.0] }), (self.f_env_151(e_7359.p_.get(), 0.15, 0.6) * (1.0 - ((i_7360 as f64) / 12.0))));
                i_7360 = i_7360 + 1;
            }
            self.f_noClip_19();
        }
    }

    fn f___frame_1057(&self, op_7364: f64, t_7365: f64, dt_7366: f64, tod_7367: Sym, wx_7368: Sym, wind_7369: f64, page_7370: Sym, haze_7371: f64, lights_7372: bool, k_7373: f64, tt_7374: f64, p_7375: f64) {
        let mut o_7376: R<S0> = <R<S0>>::u();
        let mut a_7377: R<S1> = <R<S1>>::u();
        let mut q_7378: R<S2> = <R<S2>>::u();
        let mut q_2_10543: R<S2> = <R<S2>>::u();
        let mut q_4_10545: R<S2> = <R<S2>>::u();
        let mut a_2_10546: R<S1> = <R<S1>>::u();
        let mut a_3_10547: R<S1> = <R<S1>>::u();
        let mut a_4_10548: R<S1> = <R<S1>>::u();
        if (op_7364 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jst3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7376 = R::new(S0 { tod_: Cell::new(tod_7367), wx_: Cell::new(wx_7368), wind_: Cell::new(wind_7369), haze_: Cell::new(haze_7371), lights_: Cell::new(lights_7372), future_: Cell::new(wx_7368), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7370) });
        self.g___c_308.t_.set(t_7365);;
        self.g___c_308.dt_.set(dt_7366);;
        if (op_7364 == 1.0) {
            q_7378 = self.f_evCtx_154(&o_7376, &self.g___c_308);;
            a_7377 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7373)), t0_: Cell::new(t_7365), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7374), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7377.clone());;
            if (a_7377.d_.r().start_.get()).some() {
                self.call0((a_7377.d_.r().start_.get()), &a_7377.clone(), &q_7378.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7377.skip_.get());;
            self.g___dur_311.set(a_7377.dur_.get());;
            if a_7377.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7364 == 2.0) {
            a_2_10546 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10546.clone().some() {
                a_2_10546.tt_.set(tt_7374);;
                a_2_10546.p_.set(p_7375);;
                if (a_2_10546.d_.r().draw_.get()).some() {
                    q_2_10543 = self.f_evCtx_154(&o_7376, &self.g___c_308);;
                    self.f_setClip_18_0(0, 0, 95, 64);
                    self.call1((a_2_10546.d_.r().draw_.get()), &a_2_10546.clone(), &q_2_10543.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7364 == 3.0) {
            a_3_10547 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10547.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10547.d_.r().end_.get()).some() {
                    q_4_10545 = self.f_evCtx_154(&o_7376, &self.g___c_308);;
                    self.call2((a_3_10547.d_.r().end_.get()), &a_3_10547.clone(), &q_4_10545.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10548 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10548.clone().some() {
            a_4_10548.tt_.set(tt_7374);;
            a_4_10548.p_.set(p_7375);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1055(&self.g___c_308, &o_7376);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1042(&self, e_7330: &R<S17>) -> f64 {
        return e_7330.w_.get();
    }

    fn f_anon_1043(&self, e_7331: &R<S17>) -> f64 {
        return e_7331.z_.get();
    }

    fn f_anon_1044(&self, e_7332: &R<S17>) -> f64 {
        return e_7332.u_.get();
    }

    fn f_anon_1045(&self, e_7333: &R<S17>) -> f64 {
        return e_7333.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S17>) -> f64 {
        match f_ {
            1042 => self.f_anon_1042(a0_),
            1043 => self.f_anon_1043(a0_),
            1044 => self.f_anon_1044(a0_),
            1045 => self.f_anon_1045(a0_),
            _ => undef_fn(f_),
        }
    }
}
