// Converted from the JS world "nightflight" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("nightflight.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 600.0, 3.0).night().ok(|q| (q.night && q.clear)),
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
    jnf9_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jnf9_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// tw d cl cv slu fld wet ha ice icb icx icn fx fv tl he slat spo ll fan jt jw co pl rb rw rt fq fa fn top bt e0 edy lx ly sx sy pt
    d: [Cell<f64>; 39],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    pr_: JC<Ta<f64>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    sfr_: JC<R<S17>>,
    te0_: JC<Arr<f64>>,
    te1_: JC<Arr<f64>>,
    te6_: JC<Arr<f64>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), sfr_: Ld::ld(r), te0_: Ld::ld(r), te1_: Ld::ld(r), te6_: Ld::ld(r) } } }
static K_S7: [Sym; 39] = [Sym(194), Sym(102), Sym(195), Sym(142), Sym(143), Sym(144), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(152), Sym(206), Sym(153), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 194 => Some(0), 102 => Some(1), 195 => Some(2), 142 => Some(3), 143 => Some(4), 144 => Some(5), 196 => Some(6), 197 => Some(7), 198 => Some(8), 199 => Some(9), 200 => Some(10), 201 => Some(11), 202 => Some(12), 203 => Some(13), 204 => Some(14), 205 => Some(15), 152 => Some(16), 206 => Some(17), 153 => Some(18), 207 => Some(19), 208 => Some(20), 209 => Some(21), 210 => Some(22), 211 => Some(23), 212 => Some(24), 213 => Some(25), 214 => Some(26), 215 => Some(27), 216 => Some(28), 217 => Some(29), 218 => Some(30), 219 => Some(31), 220 => Some(32), 221 => Some(33), 222 => Some(34), 223 => Some(35), 224 => Some(36), 225 => Some(37), 226 => Some(38), _ => None } }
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
    d: [JC<R<S19>>; 12],
    x: Extra<R<S19>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(139), Sym(154), Sym(133), Sym(141), Sym(155), Sym(138), Sym(135), Sym(145), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 139 => Some(3), 154 => Some(4), 133 => Some(5), 141 => Some(6), 155 => Some(7), 138 => Some(8), 135 => Some(9), 145 => Some(10), 134 => Some(11), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S19> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S19>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    s_: Cell<f64>,
    n_: Cell<f64>,
    m_: JC<Ta<u8>>,
    h_: JC<Ta<u8>>,
    hi_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { s_: Ld::ld(r), n_: Ld::ld(r), m_: Ld::ld(r), h_: Ld::ld(r), hi_: Ld::ld(r) } } }
pub struct S14 {
    wood_: Cell<f64>,
    deep_: Cell<f64>,
    wat_: Cell<f64>,
    shal_: Cell<f64>,
    sand_: Cell<f64>,
    alp_: Cell<f64>,
    rl_: Cell<f64>,
    rs_: Cell<f64>,
    sn_: Cell<f64>,
    ss_: Cell<f64>,
    blk_: Cell<f64>,
    rf_: Cell<f64>,
    str_: Cell<f64>,
    run_: Cell<f64>,
    rlt_: Cell<f64>,
    ship_: Cell<f64>,
    sh_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { wood_: Ld::ld(r), deep_: Ld::ld(r), wat_: Ld::ld(r), shal_: Ld::ld(r), sand_: Ld::ld(r), alp_: Ld::ld(r), rl_: Ld::ld(r), rs_: Ld::ld(r), sn_: Ld::ld(r), ss_: Ld::ld(r), blk_: Ld::ld(r), rf_: Ld::ld(r), str_: Ld::ld(r), run_: Ld::ld(r), rlt_: Ld::ld(r), ship_: Ld::ld(r), sh_: Ld::ld(r) } } }
pub struct S15 {
    s_: Cell<f64>,
    n_: Cell<f64>,
    c_: JC<Ta<f32>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { s_: Ld::ld(r), n_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(139), Sym(154), Sym(133), Sym(141), Sym(155), Sym(138), Sym(135), Sym(145), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 139 => Some(3), 154 => Some(4), 133 => Some(5), 141 => Some(6), 155 => Some(7), 138 => Some(8), 135 => Some(9), 145 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S18 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(139), Sym(154), Sym(133), Sym(141), Sym(155), Sym(138), Sym(135), Sym(145), Sym(134)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 139 => Some(3), 154 => Some(4), 133 => Some(5), 141 => Some(6), 155 => Some(7), 138 => Some(8), 135 => Some(9), 145 => Some(10), 134 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// H K T A z v b x e u m r
    d: [Cell<f64>; 12],
    x: Extra<f64>,
    s_: JC<Arr<Arr<[f64; 3]>>>,
    c_: JC<Arr<Arr<[f64; 3]>>>,
    a_: JC<Arr<[f64; 3]>>,
    w_: JC<Arr<Arr<[f64; 3]>>>,
    l_: Cell<[f64; 3]>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), s_: Ld::ld(r), c_: Ld::ld(r), a_: Ld::ld(r), w_: Ld::ld(r), l_: Ld::ld(r) } } }
static K_S19: [Sym; 12] = [Sym(74), Sym(77), Sym(86), Sym(67), Sym(124), Sym(120), Sym(100), Sym(122), Sym(103), Sym(119), Sym(111), Sym(116)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 74 => Some(0), 77 => Some(1), 86 => Some(2), 67 => Some(3), 124 => Some(4), 120 => Some(5), 100 => Some(6), 122 => Some(7), 103 => Some(8), 119 => Some(9), 111 => Some(10), 116 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    p_: JC<Arr<Arr<[f64; 3]>>>,
    e_: JC<R<S19>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { p_: Ld::ld(r), e_: Ld::ld(r) } } }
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
    _0_: JC<Arr<f64>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S25 {
    /// w g r d y
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 5] = [Sym(121), Sym(105), Sym(116), Sym(102), Sym(123)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 105 => Some(1), 116 => Some(2), 102 => Some(3), 123 => Some(4), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 {  } } }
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
    g_PR_6366: JC<Ta<f64>>,
    g_SC_6368: R<S12>,
    g_IX_6370: R<S18>,
    g_LST_6371: Arr<R<S20>>,
    g_HOUR_6372: R<S11>,
    g_OPEN_6373: R<S16>,
    g_wb_6378: Ta<f32>,
    g_WM_6379: Ta<u8>,
    g_TL_6380: Ta<i16>,
    g_PT_6385: Arr<R<S24>>,
    g_G_6386: R<S14>,
    g_LS_6389: JC<Arr<R<S13>>>,
    g_CS_6390: JC<Arr<R<S15>>>,
    g_CITY_6391: Arr<[f64; 3]>,
    g_SHIPS_6392: Arr<[f64; 2]>,
    g_PK_6394: Arr<[f64; 5]>,
    g_PF_6395: Cell<i64>,
    g_D_6400: Cell<f64>,
    g_U_6401: Cell<f64>,
    g_N_6402: Cell<f64>,
    g_S_6403: JC<R<S7>>,
    g_t_6404: Cell<f64>,
    g_dt_6405: Cell<f64>,
    g_w1_6406: JC<Ta<f64>>,
    g_pr_6407: JC<Ta<f64>>,
    g_PC_6408: JC<Arr<Arr<f64>>>,
    g_SK_6409: JC<Arr<Arr<f64>>>,
    g_CT_6410: JC<Arr<Arr<f64>>>,
    g_AMB_6411: JC<Arr<f64>>,
    g_WL_6412: JC<Arr<f64>>,
    g_WS_6413: JC<Arr<f64>>,
    g_HL_6414: Cell<f64>,
    g_KC_6415: Cell<f64>,
    g_COV_6416: Cell<f64>,
    g_CAH_6417: Cell<f64>,
    g_HAZ_6418: Cell<f64>,
    g_VEL_6419: Cell<f64>,
    g_BNK_6420: Cell<f64>,
    g_FLX_6421: Cell<f64>,
    g_BNC_6422: Cell<f64>,
    g_LMP_6423: Cell<f64>,
    g_SUN_6424: Cell<f64>,
    g_MOON_6425: Cell<f64>,
    g_ROOF_6426: Cell<f64>,
    g_NLIT_6427: Cell<f64>,
    g_LUT_6430: Ta<f64>,
    g_CLT_6431: Ta<f64>,
    g_cv_6432: Cell<f64>,
    g_slu_6433: Cell<f64>,
    g_fld_6434: Cell<f64>,
    g_fl_6437: Cell<f64>,
    g_STB_6438: Cell<f64>,
    g_HX_6439: Cell<i64>,
    g_RCH_6440: JC<NMap<NMap<Arr<f64>>>>,
    g_GX_6441: Cell<f64>,
    g_GA_6442: Cell<f64>,
    g_GC_6443: Cell<[f64; 3]>,
    g_MW_6449: JC<Ta<f32>>,
    g_STR_6450: Arr<[f64; 4]>,
    g_RT_6455: JC<Ta<f32>>,
    g_SHW_6462: Arr<f64>,
    g_jetP_6464: R<S25>,
    g_FAR_6465: Arr<Sym>,
    g_CO_6466: Arr<Sym>,
    g_EN_6480: JC<Arr<[f64; 8]>>,
    g_VL_6489: [f64; 7],
    g_WY_6490: Arr<Ta<f64>>,
    g_WSX_6491: Arr<Ta<f64>>,
}
impl Core for W {
    const ID: &'static str = "nightflight";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_PR_6366: Ld::ld(r), g_SC_6368: Ld::ld(r), g_IX_6370: Ld::ld(r), g_LST_6371: Ld::ld(r), g_HOUR_6372: Ld::ld(r), g_OPEN_6373: Ld::ld(r), g_wb_6378: Ld::ld(r), g_WM_6379: Ld::ld(r), g_TL_6380: Ld::ld(r), g_PT_6385: Ld::ld(r), g_G_6386: Ld::ld(r), g_LS_6389: Ld::ld(r), g_CS_6390: Ld::ld(r), g_CITY_6391: Ld::ld(r), g_SHIPS_6392: Ld::ld(r), g_PK_6394: Ld::ld(r), g_PF_6395: Ld::ld(r), g_D_6400: Ld::ld(r), g_U_6401: Ld::ld(r), g_N_6402: Ld::ld(r), g_S_6403: Ld::ld(r), g_t_6404: Ld::ld(r), g_dt_6405: Ld::ld(r), g_w1_6406: Ld::ld(r), g_pr_6407: Ld::ld(r), g_PC_6408: Ld::ld(r), g_SK_6409: Ld::ld(r), g_CT_6410: Ld::ld(r), g_AMB_6411: Ld::ld(r), g_WL_6412: Ld::ld(r), g_WS_6413: Ld::ld(r), g_HL_6414: Ld::ld(r), g_KC_6415: Ld::ld(r), g_COV_6416: Ld::ld(r), g_CAH_6417: Ld::ld(r), g_HAZ_6418: Ld::ld(r), g_VEL_6419: Ld::ld(r), g_BNK_6420: Ld::ld(r), g_FLX_6421: Ld::ld(r), g_BNC_6422: Ld::ld(r), g_LMP_6423: Ld::ld(r), g_SUN_6424: Ld::ld(r), g_MOON_6425: Ld::ld(r), g_ROOF_6426: Ld::ld(r), g_NLIT_6427: Ld::ld(r), g_LUT_6430: Ld::ld(r), g_CLT_6431: Ld::ld(r), g_cv_6432: Ld::ld(r), g_slu_6433: Ld::ld(r), g_fld_6434: Ld::ld(r), g_fl_6437: Ld::ld(r), g_STB_6438: Ld::ld(r), g_HX_6439: Ld::ld(r), g_RCH_6440: Ld::ld(r), g_GX_6441: Ld::ld(r), g_GA_6442: Ld::ld(r), g_GC_6443: Ld::ld(r), g_MW_6449: Ld::ld(r), g_STR_6450: Ld::ld(r), g_RT_6455: Ld::ld(r), g_SHW_6462: Ld::ld(r), g_jetP_6464: Ld::ld(r), g_FAR_6465: Ld::ld(r), g_CO_6466: Ld::ld(r), g_EN_6480: Ld::ld(r), g_VL_6489: Ld::ld(r), g_WY_6490: Ld::ld(r), g_WSX_6491: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1016(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8359: i64 = 0;
        let mut k_3_8360: i64 = 0;
        let mut k_4_8361: i64 = 0;
        let mut i_2_8362: i64 = 0;
        let mut i_3_8363: i64 = 0;
        let mut i_4_8364: i64 = 0;
        let mut p_2_8369: i64 = 0;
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
        i_2_8362 = 0;;
        'l2: while (i_2_8362 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8362 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8362 = i_2_8362 + 1;
        }
        i_3_8363 = 0;;
        'l3: while (i_3_8363 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8363 = i_3_8363 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8364 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8364 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8364 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8364; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8364, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8364, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8359 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8364; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8359) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8360 = (H_3761.geti(i_4_8364) - p_3765);;
                    k_4_8361 = (if (k_3_8360 < (-1)) { 0 } else { (if (k_3_8360 < 0) { 1 } else { (if (k_3_8360 == 0) { 2 } else { (if (k_3_8360 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8369 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8364; let t6 = self.f_sym_594((4096 + (((p_2_8369 * 5) + k_4_8361) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_wrap_941_0(&self, v_6525: f64, n_6526: i64) -> f64 {
        let mut v_2_9707: f64 = f64::NAN;
        v_2_9707 = (v_6525 % (n_6526 as f64));;
        return (if (v_2_9707 < 0.0) { (v_2_9707 + (n_6526 as f64)) } else { v_2_9707 });
    }

    fn f_hsh_938_0(&self, n_6520: f64) -> f64 {
        let mut n_2_9705: f64 = f64::NAN;
        n_2_9705 = (m::sin(((n_6520 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9705 - (i64f(m::floor(n_2_9705)) as f64));
    }

    fn f_wrap_941_1(&self, v_6525: i64, n_6526: i64) -> f64 {
        let mut v_2_9707: f64 = f64::NAN;
        v_2_9707 = ((v_6525 as f64) % (n_6526 as f64));;
        return (if (v_2_9707 < 0.0) { (v_2_9707 + (n_6526 as f64)) } else { v_2_9707 });
    }

    fn f_lerp_937(&self, a_6517: f64, b_6518: f64, t_6519: f64) -> f64 {
        return (a_6517 + ((b_6518 - a_6517) * t_6519));
    }

    fn f_pn_943(&self, x_6531: f64, z_6532: f64, m_6533: i64, sd_6534: i64) -> f64 {
        let mut i_6535: i64 = 0;
        let mut a_6536: f64 = f64::NAN;
        let mut b_6537: f64 = f64::NAN;
        let mut c_6538: f64 = f64::NAN;
        let mut d_6539: f64 = f64::NAN;
        let mut xi_6540: i64 = 0;
        let mut zi_6541: i64 = 0;
        let mut fx_6542: f64 = f64::NAN;
        let mut fz_6543: f64 = f64::NAN;
        let mut x1_6544: f64 = f64::NAN;
        let mut xi_2_9709: f64 = f64::NAN;
        let mut fx_2_9710: f64 = f64::NAN;
        let mut fz_2_9711: f64 = f64::NAN;
        xi_6540 = i64f(m::floor(x_6531));
        zi_6541 = i64f(m::floor(z_6532));
        fx_6542 = (x_6531 - (xi_6540 as f64));
        fz_6543 = (z_6532 - (zi_6541 as f64));
        if !self.g_PR_6366.get().some() {
            self.g_PR_6366.set(Ta::<f64>::new(4096.0));;
            i_6535 = 0;;
            'l1: while (i_6535 < 4096) {
                { let t0 = self.g_PR_6366.get(); let t1 = i_6535; let t2 = self.f_hsh_938_0((((i_6535 as f64) * 1.37) + 5.0)); t0.set(t1, t2); };
                i_6535 = i_6535 + 1;
            }
        }
        fx_2_9710 = ((fx_6542 * fx_6542) * (3.0 - (2.0 * fx_6542)));;
        fz_2_9711 = ((fz_6543 * fz_6543) * (3.0 - (2.0 * fz_6543)));;
        xi_2_9709 = self.f_wrap_941_1(xi_6540, m_6533);;
        x1_6544 = (if ((xi_2_9709 + 1.0) == (m_6533 as f64)) { 0.0 } else { (xi_2_9709 + 1.0) });;
        a_6536 = self.g_PR_6366.r().get((i32f((((xi_2_9709 * 57.0) + ((zi_6541 * 269) as f64)) + ((sd_6534 * 911) as f64))) & i32i(4095)));;
        b_6537 = self.g_PR_6366.r().get((i32f((((x1_6544 * 57.0) + ((zi_6541 * 269) as f64)) + ((sd_6534 * 911) as f64))) & i32i(4095)));;
        c_6538 = self.g_PR_6366.r().get((i32f(((((xi_2_9709 * 57.0) + ((zi_6541 * 269) as f64)) + 269.0) + ((sd_6534 * 911) as f64))) & i32i(4095)));;
        d_6539 = self.g_PR_6366.r().get((i32f(((((x1_6544 * 57.0) + ((zi_6541 * 269) as f64)) + 269.0) + ((sd_6534 * 911) as f64))) & i32i(4095)));;
        return self.f_lerp_937(self.f_lerp_937(a_6536, b_6537, fx_2_9710), self.f_lerp_937(c_6538, d_6539, fx_2_9710), fz_2_9711);
    }

    fn f_peak_953(&self, X_6586: f64, Z_6587: f64) -> f64 {
        let mut X_6586 = X_6586;
        let mut i_6588: i64 = 0;
        let mut p_6589: [f64; 5] = <[f64; 5]>::u();
        let mut a_6590: f64 = f64::NAN;
        let mut b_6591: f64 = f64::NAN;
        let mut h_6592: f64 = f64::NAN;
        let mut q_6593: f64 = f64::NAN;
        h_6592 = 0.0;
        self.g_PF_6395.set(0);;
        X_6586 = (X_6586 + (5.0 * (self.f_pn_943(((X_6586 / 5000.0) * 200.0), (Z_6587 / 26.0), 200, 5) - 0.5)));;
        i_6588 = 0;;
        'l1: while (i_6588 < self.g_PK_6394.len()) {
            'c1: {
                p_6589 = self.g_PK_6394.get(i_6588);;
                a_6590 = (((X_6586 - p_6589[0]) + ((Z_6587 - p_6589[1]) * p_6589[4])) / p_6589[2]);;
                b_6591 = ((Z_6587 - p_6589[1]) / (p_6589[2] * 0.8));;
                if ((((a_6590 < (-1.2)) || (a_6590 > 1.2)) || (b_6591 < (-1.2))) || (b_6591 > 1.2)) {
                    break 'c1;
                }
                q_6593 = (p_6589[3] * (1.04 - m::max(((m::abs(a_6590) * 0.8) + (m::abs(b_6591) * 0.4)), ((m::abs(b_6591) * 0.85) + (m::abs(a_6590) * 0.3)))));;
                if (q_6593 > h_6592) {
                    h_6592 = q_6593;;
                    self.g_PF_6395.set((if (a_6590 > (0.03 + (0.12 * m::sin(((b_6591 * 9.0) + (i_6588 as f64)))))) { 1 } else { 0 }));;
                }
            }
            i_6588 = i_6588 + 1;
        }
        return h_6592;
    }

    fn f_clamp_936_0(&self, v_6514: f64, a_6515: i64, b_6516: i64) -> f64 {
        return (if (v_6514 < (a_6515 as f64)) { (a_6515 as f64) } else { (if (v_6514 > (b_6516 as f64)) { (b_6516 as f64) } else { v_6514 }) });
    }

    fn f_sm_939(&self, q_6521: f64) -> f64 {
        let mut q_2_9706: f64 = f64::NAN;
        q_2_9706 = self.f_clamp_936_0(q_6521, 0, 1);;
        return ((q_2_9706 * q_2_9706) * (3.0 - (2.0 * q_2_9706)));
    }

    fn f_seaAt_951(&self, X_6579: f64, Z_6580: f64) -> f64 {
        let mut a_6581: f64 = f64::NAN;
        let mut f_6582: f64 = f64::NAN;
        let mut a_2_9725: f64 = f64::NAN;
        a_6581 = (((self.f_sm_939(((X_6579 - 2560.0) / 260.0)) * self.f_sm_939(((4010.0 - X_6579) / 200.0))) * 1.5) - 0.62);
        f_6582 = (if ((X_6579 > 3900.0) || (X_6579 < 500.0)) { (((self.f_sm_939(((Z_6580 - 900.0) / 700.0)) * 1.2) * (if (X_6579 > 3900.0) { 1.0 } else { self.f_sm_939(((500.0 - X_6579) / 300.0)) })) - 0.5) } else { -1.0 });
        a_2_9725 = ((m::max(a_6581, f_6582) + (0.55 * (self.f_pn_943(((X_6579 / 5000.0) * 34.0), (Z_6580 / 210.0), 34, 3) - 0.5))) + (0.26 * (self.f_pn_943(((X_6579 / 5000.0) * 110.0), (Z_6580 / 70.0), 110, 4) - 0.5)));;
        if ((X_6579 > 2750.0) && (X_6579 < 3850.0)) {
            a_2_9725 = (a_2_9725 - ((2.1 * m::max(0.0, (self.f_pn_943(((X_6579 / 5000.0) * 26.0), (Z_6580 / 240.0), 26, 9) - 0.66))) * 3.0));;
        }
        return a_2_9725;
    }

    fn f_rivZ_954(&self, X_6594: f64) -> f64 {
        return (((300.0 + (85.0 * m::sin((((X_6594 / 5000.0) * 6.283185307179586) * 9.0)))) + (46.0 * m::sin(((((X_6594 / 5000.0) * 6.283185307179586) * 23.0) + 1.0)))) + (14.0 * m::sin((((X_6594 / 5000.0) * 6.283185307179586) * 57.0))));
    }

    fn f_wrap_941_2(&self, v_6525: f64, n_6526: f64) -> f64 {
        let mut v_2_9707: f64 = f64::NAN;
        v_2_9707 = (v_6525 % n_6526);;
        return (if (v_2_9707 < 0.0) { (v_2_9707 + n_6526) } else { v_2_9707 });
    }

    fn f_hsh_938_1(&self, n_6520: i64) -> f64 {
        let mut n_2_9705: f64 = f64::NAN;
        n_2_9705 = (m::sin((((n_6520 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9705 - (i64f(m::floor(n_2_9705)) as f64));
    }

    fn f_matAt_956(&self, X_6615: f64, Z_6616: f64, s_6617: f64, h_6618: f64, hq_6619: i64) -> f64 {
        let mut g_6620: f64 = f64::NAN;
        let mut i_6621: i64 = 0;
        let mut c_6622: [f64; 2] = <[f64; 2]>::u();
        let mut dx_6623: f64 = f64::NAN;
        let mut dz_6624: f64 = f64::NAN;
        let mut r_6625: f64 = f64::NAN;
        let mut a_6626: f64 = f64::NAN;
        let mut k_6627: i64 = 0;
        let mut iz_6628: i64 = 0;
        let mut w_6629: f64 = f64::NAN;
        let mut u_6630: f64 = f64::NAN;
        let mut i_2_9749: i64 = 0;
        let mut i_3_9750: f64 = f64::NAN;
        let mut c_3_9752: [f64; 3] = <[f64; 3]>::u();
        let mut c_4_9753: i64 = 0;
        let mut k_2_9754: i64 = 0;
        let mut k_3_9755: i64 = 0;
        let mut a_2_9756: i64 = 0;
        let mut a_4_9758: f64 = f64::NAN;
        let mut a_5_9759: f64 = f64::NAN;
        let mut a_6_9760: f64 = f64::NAN;
        let mut dx_2_9761: f64 = f64::NAN;
        let mut dz_2_9762: f64 = f64::NAN;
        let mut dz_3_9763: f64 = f64::NAN;
        let mut r_2_9764: f64 = f64::NAN;
        let mut u_3_9766: f64 = f64::NAN;
        let mut u_4_9767: f64 = f64::NAN;
        let mut w_2_9768: f64 = f64::NAN;
        let mut w_4_9770: f64 = f64::NAN;
        g_6620 = self.f_seaAt_951(X_6615, Z_6616);
        if (g_6620 > 0.0) {
            i_6621 = 0;;
            'l1: while (i_6621 < self.g_SHIPS_6392.len()) {
                c_6622 = self.g_SHIPS_6392.get(i_6621);;
                if ((m::abs((X_6615 - c_6622[0])) < (1.6 / s_6617)) && (m::abs((Z_6616 - c_6622[1])) < (((0.5 * Z_6616) * Z_6616) / 8400.0))) {
                    return self.g_G_6386.ship_.get();
                }
                i_6621 = i_6621 + 1;
            }
            return (if (g_6620 < 0.05) { self.g_G_6386.shal_.get() } else { (if (g_6620 < (0.2 + (0.12 * self.f_pn_943(((X_6615 / 5000.0) * 60.0), (Z_6616 / 50.0), 60, 7)))) { self.g_G_6386.wat_.get() } else { self.g_G_6386.deep_.get() }) });
        }
        if (g_6620 > (-0.045)) {
            return self.g_G_6386.sand_.get();
        }
        if (h_6618 > 2.0) {
            k_6627 = hq_6619;;
            a_6626 = (h_6618 + (5.0 * (self.f_pn_943(((X_6615 / 5000.0) * 160.0), (Z_6616 / 60.0), 160, 11) - 0.5)));;
            if (a_6626 > 20.0) {
                return (if (k_6627 != 0) { self.g_G_6386.sn_.get() } else { self.g_G_6386.ss_.get() });
            }
            if (a_6626 > 9.0) {
                return (if (k_6627 != 0) { self.g_G_6386.rl_.get() } else { self.g_G_6386.rs_.get() });
            }
            return (if (k_6627 != 0) { self.g_G_6386.alp_.get() } else { self.g_G_6386.sh_.get() });
        }
        dx_6623 = ((X_6615 - 2330.0) / 190.0);;
        dz_6624 = (((Z_6616 - 315.0) - (26.0 * m::sin((X_6615 / 46.0)))) / 46.0);;
        r_6625 = ((dx_6623 * dx_6623) + (dz_6624 * dz_6624));;
        if (r_6625 < 1.0) {
            return (if (r_6625 > 0.8) { self.g_G_6386.shal_.get() } else { self.g_G_6386.wat_.get() });
        }
        if (r_6625 < 1.18) {
            return self.g_G_6386.sand_.get();
        }
        if ((X_6615 > 3960.0) || (X_6615 < 1250.0)) {
            u_6630 = self.f_rivZ_954(X_6615);;
            w_6629 = ((self.f_rivZ_954((X_6615 + 4.0)) - u_6630) / 4.0);;
            w_2_9768 = (m::abs((Z_6616 - u_6630)) / m::sqrt((1.0 + (w_6629 * w_6629))));;
            a_2_9756 = (7 + (if (X_6615 > 3960.0) { 5 } else { 0 }));;
            if (w_2_9768 < m::max((a_2_9756 as f64), (((0.5 * Z_6616) * Z_6616) / 8400.0))) {
                return self.g_G_6386.wat_.get();
            }
        }
        if ((m::abs((X_6615 - 4590.0)) < 150.0) && (m::abs((Z_6616 - 196.0)) < 20.0)) {
            dz_2_9762 = m::abs((Z_6616 - 196.0));;
            if (dz_2_9762 < 6.0) {
                return self.g_G_6386.run_.get();
            }
            if (dz_2_9762 < 11.5) {
                return (if (self.f_wrap_941_0(X_6615, 15) < 5.0) { self.g_G_6386.rlt_.get() } else { 1.0 });
            }
            if ((((((X_6615 > 4560.0) && (X_6615 < 4650.0)) && (dz_2_9762 > 10.0)) && (dz_2_9762 < 16.0)) && (dz_2_9762 > 12.0)) && (Z_6616 > 196.0)) {
                return self.g_G_6386.blk_.get();
            }
            return 1.0;
        }
        i_2_9749 = 0;;
        'l2: while (i_2_9749 < self.g_CITY_6391.len()) {
            c_3_9752 = self.g_CITY_6391.get(i_2_9749);;
            dx_2_9761 = (X_6615 - c_3_9752[0]);;
            dz_3_9763 = (Z_6616 - c_3_9752[1]);;
            r_2_9764 = ((m::sqrt(((dx_2_9761 * dx_2_9761) + ((dz_3_9763 * dz_3_9763) * 1.4))) / c_3_9752[2]) + (0.5 * (self.f_pn_943(((X_6615 / 5000.0) * 120.0), (Z_6616 / 40.0), 120, 14) - 0.5)));;
            if (r_2_9764 < 1.0) {
                k_2_9754 = (17 + (5 * (i_2_9749 % 3)));;
                a_4_9758 = m::max(18.0, ((((1.2 * Z_6616) * Z_6616) / 8400.0) * 2.4));;
                u_3_9766 = self.f_wrap_941_0((X_6615 + ((if ((i_2_9749 % 2) != 0) { 0.35 } else { (-0.25) }) * Z_6616)), k_2_9754);;
                if ((u_3_9766 < m::max(3.2, (0.9 / s_6617))) || (self.f_wrap_941_2(Z_6616, a_4_9758) < (a_4_9758 * 0.3))) {
                    return (if (self.f_hsh_938_1((i64f(m::floor((X_6615 / 9.0))) + (i64f(m::floor((Z_6616 / a_4_9758))) * 37))) < (1.15 - (r_2_9764 * 0.75))) { self.g_G_6386.str_.get() } else { self.g_G_6386.blk_.get() });
                }
                return (if (self.f_hsh_938_0((((i64f(m::floor((X_6615 / (k_2_9754 as f64)))) as f64) * 3.1) + ((i64f(m::floor((Z_6616 / a_4_9758))) as f64) * 7.7))) < 0.4) { self.g_G_6386.rf_.get() } else { (if (self.f_hsh_938_0(((i64f(m::floor((X_6615 / (k_2_9754 as f64)))) as f64) + ((i64f(m::floor((Z_6616 / a_4_9758))) as f64) * 3.3))) < 0.25) { self.g_G_6386.wood_.get() } else { self.g_G_6386.blk_.get() }) });
            }
            i_2_9749 = i_2_9749 + 1;
        }
        a_5_9759 = (415.0 + (40.0 * m::sin((((X_6615 / 5000.0) * 6.283185307179586) * 6.0))));;
        if (((X_6615 < 1150.0) || (X_6615 > 4020.0)) && (m::abs((Z_6616 - a_5_9759)) < (((0.45 * Z_6616) * Z_6616) / 8400.0))) {
            return (if (self.f_wrap_941_0(X_6615, 24) < 9.0) { self.g_G_6386.str_.get() } else { 5.0 });
        }
        a_6_9760 = (if (Z_6616 > 700.0) { self.f_pn_943(((X_6615 / 5000.0) * 34.0), (m::log(Z_6616) * 4.0), 34, 12) } else { ((0.6 * self.f_pn_943(((X_6615 / 5000.0) * 60.0), (Z_6616 / 90.0), 60, 12)) + (0.4 * self.f_pn_943(((X_6615 / 5000.0) * 190.0), (Z_6616 / 30.0), 190, 13))) });;
        if (a_6_9760 > 0.63) {
            return self.g_G_6386.wood_.get();
        }
        if (Z_6616 > 1500.0) {
            return ((if (a_6_9760 > 0.5) { 6 } else { 1 }) as f64);
        }
        iz_6628 = i64f(m::floor(((m::log(Z_6616) * 5.0) + (0.3 * m::sin((((X_6615 / 5000.0) * 6.283185307179586) * 40.0))))));;
        w_4_9770 = (26.0 + (0.13 * Z_6616));;
        k_3_9755 = i64f(m::round((5000.0 / w_4_9770)));;
        u_4_9767 = ((((X_6615 / 5000.0) * (k_3_9755 as f64)) + ((iz_6628 as f64) * 0.37)) + (Z_6616 * 0.012));;
        i_3_9750 = self.f_wrap_941_1(i64f(m::floor(u_4_9767)), k_3_9755);;
        c_4_9753 = (i64f(m::floor((self.f_hsh_938_0(((i_3_9750 * 2.71) + ((iz_6628 as f64) * 17.3))) * 8.0))) + 1);;
        return ((if (c_4_9753 == (i64f(m::floor((self.f_hsh_938_0(((self.f_wrap_941_0((i_3_9750 - 1.0), k_3_9755) * 2.71) + ((iz_6628 as f64) * 17.3))) * 8.0))) + 1)) { ((c_4_9753 % 8) + 1) } else { c_4_9753 }) as f64);
    }

    fn f_build_955(&self) {
        let mut i_6595: i64 = 0;
        let mut j_6596: i64 = 0;
        let mut n_6597: i64 = 0;
        let mut s_6598: f64 = f64::NAN;
        let mut Z_6599: f64 = f64::NAN;
        let mut X_6600: f64 = f64::NAN;
        let mut m_6601: f64 = f64::NAN;
        let mut h_6602: f64 = f64::NAN;
        let mut st_6603: Ta<f32> = <Ta<f32>>::u();
        let mut r_6605: f64 = f64::NAN;
        let mut a_6606: f64 = f64::NAN;
        let mut u_6609: f64 = f64::NAN;
        let mut hq_6613: i64 = 0;
        let mut P_6614: R<S13> = <R<S13>>::u();
        let mut i_2_9730: i64 = 0;
        let mut s_3_9732: f64 = f64::NAN;
        let mut n_3_9734: i64 = 0;
        let mut Z_3_9736: f64 = f64::NAN;
        let mut hq_2_9738: f64 = f64::NAN;
        let mut j_3_9741: i64 = 0;
        self.g_LS_6389.set(Arr::<R<S13>>::of(vec![]));;
        i_6595 = 1;;
        'l1: while (i_6595 <= 112) {
            s_6598 = ((i_6595 as f64) / 100.0);;
            n_6597 = i64f(m::round((5000.0 * s_6598)));;
            Z_6599 = (84.0 / s_6598);;
            P_6614 = R::new(S13 { s_: Cell::new(s_6598), n_: Cell::new((n_6597 as f64)), m_: JC::new(Ta::<u8>::new((n_6597 as f64))), h_: JC::new(Ta::<u8>::new((n_6597 as f64))), hi_: Cell::new(0.0) });;
            hq_6613 = 0;;
            j_6596 = (n_6597 - 1);;
            'l2: while (j_6596 >= (-2)) {
                X_6600 = self.f_wrap_941_0((((j_6596 as f64) / (n_6597 as f64)) * 5000.0), 5000);;
                h_6602 = (if ((X_6600 > 1100.0) && (X_6600 < 2280.0)) { self.f_peak_953(X_6600, Z_6599) } else { 0.0 });;
                if (j_6596 >= 0) {
                    m_6601 = self.f_matAt_956(X_6600, Z_6599, s_6598, h_6602, self.g_PF_6395.get());;
                    P_6614.m_.r().set(j_6596, m_6601);;
                    P_6614.h_.r().seti(j_6596, i64f(m::round((h_6602 * 4.0))));;
                    if ((h_6602 * s_6598) > 0.8) {
                        P_6614.hi_.set(1.0);;
                    }
                }
                hq_2_9738 = h_6602;;
                j_6596 = j_6596 - 1;
            }
            let _ = self.g_LS_6389.r().push(P_6614.clone());
            i_6595 = (i_6595 + (if (i_6595 < 54) { 1 } else { 2 }));;
        }
        self.g_CS_6390.set(Arr::<R<S15>>::of(vec![]));;
        i_2_9730 = 1;;
        'l3: while (i_2_9730 <= 60) {
            s_3_9732 = ((i_2_9730 as f64) / 56.0);;
            n_3_9734 = i64f(m::round((4000.0 * s_3_9732)));;
            Z_3_9736 = (84.0 / s_3_9732);;
            st_6603 = Ta::<f32>::new(((n_3_9734 + 1) as f64));;
            j_3_9741 = 0;;
            'l4: while (j_3_9741 < n_3_9734) {
                u_6609 = ((j_3_9741 as f64) / (n_3_9734 as f64));;
                r_6605 = self.f_clamp_936_0((s_3_9732 * 7.0), 0, 1);;
                a_6606 = self.f_clamp_936_0(((s_3_9732 * 2.6) - 0.1), 0, 1);;
                { let t0 = j_3_9741; let t1 = ((((0.55 * self.f_pn_943((u_6609 * 15.0), (Z_3_9736 / 250.0), 15, 21)) + (0.33 * ((r_6605 * self.f_pn_943((u_6609 * 41.0), (Z_3_9736 / 92.0), 41, 22)) + ((1.0 - r_6605) * 0.5)))) + (0.06 * ((a_6606 * self.f_pn_943((u_6609 * 90.0), (Z_3_9736 / 40.0), 90, 23)) + ((1.0 - a_6606) * 0.5)))) + 0.03); st_6603.set(t0, t1); };
                j_3_9741 = j_3_9741 + 1;
            }
            st_6603.set(n_3_9734, st_6603.get(0));;
            let _ = self.g_CS_6390.r().push(R::new(S15 { s_: Cell::new(s_3_9732), n_: Cell::new((n_3_9734 as f64)), c_: JC::new(st_6603.clone()) }));
            i_2_9730 = i_2_9730 + 1;
        }
    }

    fn f_mkEngine_987(&self) {
        let mut de_6880: f64 = f64::NAN;
        let mut he_6881: f64 = f64::NAN;
        let mut xl_6882: f64 = f64::NAN;
        let mut LN_6883: i64 = 0;
        let mut RR_6884: f64 = f64::NAN;
        let mut x_6885: i64 = 0;
        let mut y_6886: i64 = 0;
        let mut k_6887: f64 = f64::NAN;
        let mut rx_6888: f64 = f64::NAN;
        let mut rd_6889: f64 = f64::NAN;
        let mut ru_6890: f64 = f64::NAN;
        let mut q_6891: f64 = f64::NAN;
        let mut X_6892: f64 = f64::NAN;
        let mut D1_6893: f64 = f64::NAN;
        let mut H1_6894: f64 = f64::NAN;
        let mut u_6895: f64 = f64::NAN;
        let mut r_6896: f64 = f64::NAN;
        let mut rad_6897: f64 = f64::NAN;
        let mut hit_6898: i64 = 0;
        let mut z_6899: f64 = f64::NAN;
        let mut hit_2_9957: i64 = 0;
        let mut hit_3_9958: i64 = 0;
        let mut D1_2_9962: f64 = f64::NAN;
        let mut H1_2_9964: f64 = f64::NAN;
        let mut rad_3_9968: f64 = f64::NAN;
        de_6880 = 8.6;
        he_6881 = (-2.62);
        xl_6882 = (-3.5);
        LN_6883 = 4;
        RR_6884 = 1.12;
        self.g_EN_6480.set(Arr::<[f64; 8]>::of(vec![]));;
        y_6886 = 26;;
        'l1: while (y_6886 < 64) {
            x_6885 = 40;;
            'l2: while (x_6885 < 118) {
                q_6891 = ((((x_6885 as f64) + 0.5) - 62.0) / 78.0);;
                rx_6888 = ((-0.7173560908995228) + (0.6967067093471654 * q_6891));;
                rd_6889 = (0.6967067093471654 + (0.7173560908995228 * q_6891));;
                ru_6890 = ((((23 - y_6886) as f64) - 0.5) / 78.0);;
                hit_6898 = 0;;
                k_6887 = 5.0;;
                'l3: while (k_6887 < 15.0) {
                    'c3: {
                        X_6892 = (rx_6888 * k_6887);;
                        D1_6893 = ((rd_6889 * k_6887) - de_6880);;
                        H1_6894 = ((ru_6890 * k_6887) - he_6881);;
                        u_6895 = ((xl_6882 - X_6892) / (LN_6883 as f64));;
                        if ((u_6895 < 0.0) || (u_6895 > 1.0)) {
                            break 'c3;
                        }
                        rad_6897 = m::sqrt(((D1_6893 * D1_6893) + (H1_6894 * H1_6894)));;
                        r_6896 = (RR_6884 * (if (u_6895 < 0.1) { (0.88 + (0.12 * m::sqrt((1.0 - ((1.0 - (u_6895 / 0.1)) * (1.0 - (u_6895 / 0.1))))))) } else { (if (u_6895 < 0.4) { 1.0 } else { (1.0 - (0.42 * m::pow(((u_6895 - 0.4) / 0.6), 1.5))) }) }));;
                        if (rad_6897 > r_6896) {
                            break 'c3;
                        }
                        if ((u_6895 < 0.03) && (rad_6897 < (RR_6884 * 0.8))) {
                            z_6899 = ((xl_6882 - 0.16) / rx_6888);;
                            D1_2_9962 = ((rd_6889 * z_6899) - de_6880);;
                            H1_2_9964 = ((ru_6890 * z_6899) - he_6881);;
                            rad_3_9968 = (m::sqrt(((D1_2_9962 * D1_2_9962) + (H1_2_9964 * H1_2_9964))) / RR_6884);;
                            hit_2_9957 = (if (rad_3_9968 < 0.36) { 5 } else { (if (rad_3_9968 < 0.8) { 4 } else { 6 }) });;
                            let _ = self.g_EN_6480.r().push([(x_6885 as f64), (y_6886 as f64), (hit_2_9957 as f64), 0.0, (D1_2_9962 / RR_6884), (H1_2_9964 / RR_6884), rad_3_9968, u_6895]);
                            break 'l3;
                        }
                        hit_3_9958 = (if (u_6895 < 0.12) { 1 } else { (if (u_6895 > 0.86) { 7 } else { (if ((u_6895 > 0.6) && (u_6895 < 0.7)) { 3 } else { 2 }) }) });;
                        let _ = self.g_EN_6480.r().push([(x_6885 as f64), (y_6886 as f64), (hit_3_9958 as f64), (if (u_6895 < 0.1) { (1.0 - (u_6895 / 0.1)) } else { 0.0 }), (D1_6893 / rad_6897), (H1_6894 / rad_6897), rad_6897, u_6895]);
                        break 'l3;
                    }
                    k_6887 = (k_6887 + 0.02);;
                }
                x_6885 = x_6885 + 1;
            }
            y_6886 = y_6886 + 1;
        }
    }

    fn f_mkRoof_967(&self) {
        let mut y_6714: i64 = 0;
        let mut x_6715: i64 = 0;
        self.g_RT_6455.set(Ta::<f32>::new(((512 * 36) as f64)));;
        y_6714 = 0;;
        'l1: while (y_6714 < 36) {
            x_6715 = 0;;
            'l2: while (x_6715 < 512) {
                { let t0 = self.g_RT_6455.get(); let t1 = ((y_6714 * 512) + x_6715); let t2 = ((0.62 * self.f_pn_943((((x_6715 as f64) / 512.0) * 7.0), ((y_6714 as f64) / 4.6), 7, 41)) + (0.38 * self.f_pn_943((((x_6715 as f64) / 512.0) * 19.0), ((y_6714 as f64) / 2.1), 19, 42))); t0.set(t1, t2); };
                x_6715 = x_6715 + 1;
            }
            y_6714 = y_6714 + 1;
        }
    }

    fn f_fresh_1007(&self, pg_7065: Sym, hr_7066: f64) -> R<S7> {
        let mut s_7067: R<S7> = <R<S7>>::u();
        s_7067 = { let t0: Ta<f64> = Ta::<f64>::new(12.0); let t1: Ta<f64> = Ta::<f64>::new(12.0); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t3: Sym = pg_7065; let t4: f64 = 99.01; let t5: f64 = (vgf(&self.g_OPEN_6373.dg(pg_7065), hr_7066) + 0.001); let t6: f64 = 0.001; let t7: f64 = 0.0; let t8: f64 = 0.0; let t9: f64 = 0.0; let t10: f64 = 0.0; let t11: f64 = 0.0; let t12: f64 = (if (pg_7065 == Sym(138)) { 0.9 } else { 1e-9 }); let t13: f64 = (-4.01); let t14: f64 = 48.01; let t15: f64 = 0.0; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = (if (pg_7065 == Sym(136)) { 3.01 } else { 30.01 }); let t25: f64 = (if (pg_7065 == Sym(136)) { 1.0 } else { 1e-9 }); let t26: f64 = (if (pg_7065 == Sym(139)) { 88.01 } else { 200.01 }); let t27: f64 = (if (pg_7065 == Sym(140)) { (-11.01) } else { (-16.01) }); let t28: f64 = 1e-9; let t29: f64 = 0.0; let t30: f64 = 1e-9; let t31: f64 = 2.5; let t32: f64 = 1e-9; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 1e-9; let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: f64 = 0.0; R::new(S7 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), sfr_: JC::new(<R<S17>>::u()), te0_: JC::new(<Arr<f64>>::u()), te1_: JC::new(<Arr<f64>>::u()), te6_: JC::new(<Arr<f64>>::u()) }) };
        { let t45 = s_7067.w_.get(); let t46 = self.g_IX_6370.dg(pg_7065); let t47 = { let t42 = s_7067.pr_.get(); let t43 = self.g_IX_6370.dg(pg_7065); let t44 = 1; t42.setif(t43, t44); t44 }; t45.setif(t46, t47); };
        s_7067.h_.r().setf(hr_7066, 1.0);;
        return s_7067.clone();
    }

    fn f_go_1008_0(&self, k_7068: Sym, to_7069: f64, up_7070: i64, dn_7071: i64, dly_7072: i64, first_7073: bool) -> f64 {
        if first_7073 {
            self.g_S_6403.r().ds(k_7068, to_7069);;
        } else {
            if (self.g_S_6403.r().dg(k_7068) < to_7069) {
                if (self.g_S_6403.r().d[0].get() > (dly_7072 as f64)) {
                    self.g_S_6403.r().ds(k_7068, m::min(to_7069, (self.g_S_6403.r().dg(k_7068) + (self.g_dt_6405.get() / (up_7070 as f64)))));;
                }
            } else {
                self.g_S_6403.r().ds(k_7068, m::max(to_7069, (self.g_S_6403.r().dg(k_7068) - (self.g_dt_6405.get() / (dn_7071 as f64)))));;
            }
        }
        return self.g_S_6403.r().dg(k_7068);
    }

    fn f_mixw_957(&self, k_6631: Sym) -> f64 {
        let mut r_6632: f64 = f64::NAN;
        let mut i_6633: i64 = 0;
        r_6632 = 1e-9;
        i_6633 = 0;;
        'l1: while (i_6633 < 12) {
            if tr(self.g_w1_6406.r().get(i_6633)) {
                r_6632 = (r_6632 + (self.g_LST_6371.at(i_6633).e_.r().dg(k_6631) * self.g_w1_6406.r().get(i_6633)));;
            }
            i_6633 = i_6633 + 1;
        }
        return r_6632;
    }

    fn f_colours_958(&self) {
        let mut i_6634: i64 = 0;
        let mut j_6635: i64 = 0;
        let mut c_6636: i64 = 0;
        let mut q_6637: f64 = f64::NAN;
        let mut p_6638: [f64; 3] = <[f64; 3]>::u();
        let mut r_6639: f64 = f64::NAN;
        let mut g_6640: f64 = f64::NAN;
        let mut b_6641: f64 = f64::NAN;
        let mut h_6642: [f64; 3] = <[f64; 3]>::u();
        h_6642 = [self.g_D_6400.get(), self.g_U_6401.get(), self.g_N_6402.get()];
        self.g_PC_6408.set(Arr::<Arr<f64>>::of(vec![]));;
        c_6636 = 0;;
        'l1: while (c_6636 < 10) {
            r_6639 = { let a_ = { let a_ = 1e-7; b_6641 = a_; a_ }; g_6640 = a_; a_ };;
            i_6634 = 0;;
            'l2: while (i_6634 < 12) {
                if tr(self.g_w1_6406.r().get(i_6634)) {
                    j_6635 = 0;;
                    'l3: while (j_6635 < 3) {
                        if tr(vg(&h_6642, j_6635)) {
                            p_6638 = self.g_LST_6371.at(i_6634).p_.r().at(j_6635).get(c_6636);;
                            q_6637 = (self.g_w1_6406.r().get(i_6634) * vg(&h_6642, j_6635));;
                            r_6639 = (r_6639 + (p_6638[0] * q_6637));;
                            g_6640 = (g_6640 + (p_6638[1] * q_6637));;
                            b_6641 = (b_6641 + (p_6638[2] * q_6637));;
                        }
                        j_6635 = j_6635 + 1;
                    }
                }
                i_6634 = i_6634 + 1;
            }
            let _ = self.g_PC_6408.r().push(Arr::<f64>::of(vec![r_6639, g_6640, b_6641]));
            c_6636 = c_6636 + 1;
        }
    }

    fn f_clamp_936_1(&self, v_6514: f64, a_6515: f64, b_6516: f64) -> f64 {
        return (if (v_6514 < a_6515) { a_6515 } else { (if (v_6514 > b_6516) { b_6516 } else { v_6514 }) });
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

    fn f_make_595(&self, c_3777: &R<S21>) -> R<S17> {
        let mut f_3778: R<S17> = <R<S17>>::u();
        f_3778 = R::new(S17 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(147)) { 1.0 } else { (if (c_3777.size_.get() == Sym(148)) { 0.66 } else { (if (c_3777.size_.get() == Sym(149)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8372: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8372 = (K_3783 - 1);;
        'l2: while (i_2_8372 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8372) * ((i_2_8372 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8372);;
            o_3795.set(i_2_8372, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8372 = i_2_8372 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(151) } };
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
        let mut j_2_8356: i64 = 0;
        let mut f_2_8357: f64 = f64::NAN;
        let mut g_2_8358: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8357 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8358 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8356 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8357)) + (l_g_NZ_3703.get((a_3745 + j_2_8356)) * f_2_8357)) * (1.0 - g_2_8358)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8357)) + (l_g_NZ_3703.get((b_3746 + j_2_8356)) * f_2_8357)) * g_2_8358));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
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
        let mut m_3824: R<S22> = <R<S22>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8375: i64 = 0;
        let mut y_3_8376: i64 = 0;
        let mut y_4_8377: i64 = 0;
        let mut y_5_8378: i64 = 0;
        let mut y_6_8379: i64 = 0;
        let mut x_3_8381: i64 = 0;
        let mut x_4_8382: i64 = 0;
        let mut x_5_8383: i64 = 0;
        let mut d_3_8385: f64 = f64::NAN;
        let mut c_3_8387: i64 = 0;
        let mut c_4_8388: i64 = 0;
        let mut c_5_8389: i64 = 0;
        let mut b_3_8391: f64 = f64::NAN;
        let mut a_3_8393: f64 = f64::NAN;
        let mut a_4_8394: f64 = f64::NAN;
        let mut i_3_8396: i64 = 0;
        let mut i_4_8397: i64 = 0;
        let mut i_5_8398: i64 = 0;
        let mut p_3_8400: i64 = 0;
        let mut p_4_8401: f64 = f64::NAN;
        let mut j_3_8403: i64 = 0;
        let mut j_4_8404: i64 = 0;
        let mut q_3_8406: i64 = 0;
        let mut q_4_8407: f64 = f64::NAN;
        let mut g_3_8409: i64 = 0;
        let mut g_4_8410: f64 = f64::NAN;
        let mut g_5_8411: f64 = f64::NAN;
        let mut g_6_8412: f64 = f64::NAN;
        let mut g_7_8413: f64 = f64::NAN;
        let mut g_8_8414: f64 = f64::NAN;
        let mut e_3_8416: f64 = f64::NAN;
        let mut e_4_8417: R<S23> = <R<S23>>::u();
        let mut hi_3_8420: f64 = f64::NAN;
        let mut lo_3_8422: f64 = f64::NAN;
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
                g_3_8409 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8409, (a_3813 / d_3816));;
                    H_3822.set(g_3_8409, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8409, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8416 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8416 > 1.01) {
            i_3_8396 = 0;;
            'l5: while (i_3_8396 < A_3821.len()) {
                { let t0 = i_3_8396; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8396) - 0.45) * e_3_8416)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8396; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8396) - 0.4) * e_3_8416)), 0, 1); U_3823.set(t2, t3); };
                i_3_8396 = i_3_8396 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S22 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8381 = 0;;
        'l6: while (x_3_8381 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8381; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8381; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8375 = 0;;
            'l7: while (y_2_8375 < h_3806) {
                if (A_3821.get(((((y_2_8375 + 1) * s_3807) + x_3_8381) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8381) < 0) {
                        m_3824.ty_.r().seti(x_3_8381, y_2_8375);;
                    }
                    m_3824.by_.r().seti(x_3_8381, y_2_8375);;
                }
                y_2_8375 = y_2_8375 + 1;
            }
            x_3_8381 = x_3_8381 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8397 = 0;;
        'l8: while (i_4_8397 < 2) {
            c_3_8387 = 0;; y_3_8376 = 1;;
            'l9: while (y_3_8376 <= h_3806) {
                if (A_3821.get(((y_3_8376 * s_3807) + (if (i_4_8397 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8387 = c_3_8387 + 1;
                }
                y_3_8376 = y_3_8376 + 1;
            }
            q_3_8406 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8397; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8387 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8387 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8417 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8406 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8406 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8406 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8406 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8417.clone());
            d_3_8385 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8397 * 40) as f64));;
            x_4_8382 = 0;;
            'l10: while (x_4_8382 < q_3_8406) {
                u_3802 = (((x_4_8382 as f64) + 0.5) / (q_3_8406 as f64));;
                j_3_8403 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8382 as f64) * 1.35)))));;
                if (i_4_8397 != 0) {
                    j_3_8403 = ((w_3805 - 1) - j_3_8403);;
                }
                g_4_8410 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8393 = self.f_cl_590_2((m::pow(g_4_8410, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8382 as f64) * 0.17) / sx_3803) + d_3_8385), 3.0) * 2.0) + self.f_nz_591(((((x_4_8382 as f64) * 0.45) / sx_3803) + d_3_8385), 9.0))))), 0.05, 1);;
                a_4_8394 = (1.0 - ((1.0 - a_3_8393) * m::min(1.0, ((x_4_8382 as f64) / 3.0))));;
                b_3_8391 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8382 as f64) * 0.09) / sx_3803) + d_3_8385), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8377 = (h_3806 - 1);;
                'l11: while (y_4_8377 >= 0) {
                    if (A_3821.get(((((y_4_8377 + 1) * s_3807) + j_3_8403) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8377 as f64);;
                        }
                        lo_3826 = (y_4_8377 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8377 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8377 = y_4_8377 - 1;
                }
                if ((x_4_8382 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8382 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8417.m_.r().set(x_4_8382, (0.85 * m::min(1.0, (((x_4_8382 + 1) as f64) / 4.0))));;
                y_5_8378 = 0;;
                'l12: while (y_5_8378 < h_3806) {
                    'c12: {
                        g_5_8411 = (b_3_8391 + ((((y_5_8378 as f64) + 0.5) - b_3_8391) / (if ((y_5_8378 as f64) < b_3_8391) { a_4_8394 } else { (0.2 + (0.8 * a_4_8394)) })));;
                        p_3_8400 = i64f(m::floor(g_5_8411));;
                        if (((p_3_8400 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8400 > (-5))) {
                            p_3_8400 = 0;;
                        }
                        c_4_8388 = ((y_5_8378 * q_3_8406) + x_4_8382);;
                        if ((p_3_8400 < 0) || (p_3_8400 >= h_3806)) {
                            e_4_8417.k_.r().seti(c_4_8388, 0);;
                            break 'c12;
                        }
                        e_4_8417.p_.r().seti(c_4_8388, ((p_3_8400 * w_3805) + j_3_8403));;
                        g_6_8412 = ((0.5 + (self.f_nz_591((((((x_4_8382 as f64) * 0.1) / sx_3803) + ((y_5_8378 as f64) * 0.05)) + d_3_8385), ((((y_5_8378 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8382 as f64) * 0.31) / sx_3803) + d_3_8385), ((((y_5_8378 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8417.k_.get(); let t15 = c_4_8388; let t16 = self.f_cl_590_1((((g_6_8412 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8400 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8417.k_.get(); let t18 = c_4_8388; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8382 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8413 = self.f_cl_590_1((((p_3_8400 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8417.v_.get(); let t22 = c_4_8388; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8413)) + (0.4 * self.f_nz_591(((((x_4_8382 as f64) * 0.13) / sx_3803) + d_3_8385), ((((y_5_8378 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8397 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8378 = y_5_8378 + 1;
                }
                x_4_8382 = x_4_8382 + 1;
            }
            i_4_8397 = i_4_8397 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8398 = 0;;
        'l13: while (i_5_8398 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8398)) {
                y_6_8379 = 0;;
                'l14: while (y_6_8379 < h_3806) {
                    'c14: {
                        x_5_8383 = 0;;
                        'l15: while ((x_5_8383 < w_3805) && (A_3821.get((((y_6_8379 + 1) * s_3807) + (if (i_5_8398 != 0) { (w_3805 - x_5_8383) } else { (x_5_8383 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8379 * w_3805) + (if (i_5_8398 != 0) { ((w_3805 - 1) - x_5_8383) } else { x_5_8383 })), 1);;
                            x_5_8383 = x_5_8383 + 1;
                        }
                        if (x_5_8383 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8404 = 0;;
                        'l16: while ((j_4_8404 < 26) && ((x_5_8383 + j_4_8404) < w_3805)) {
                            c_5_8389 = (if (i_5_8398 != 0) { (((w_3805 - 1) - x_5_8383) - j_4_8404) } else { (x_5_8383 + j_4_8404) });;
                            g_8_8414 = ((0.45 + (self.f_nz_591(((((c_5_8389 as f64) * 0.09) / sx_3803) + ((i_5_8398 * 40) as f64)), ((((y_6_8379 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8389 as f64) * 0.3) / sx_3803), ((((y_6_8379 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8379 * w_3805) + c_5_8389); let t26 = m::max(m_3824.F_.r().get(((y_6_8379 * w_3805) + c_5_8389)), (1.0 - self.f_cl_590_1((((j_4_8404 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8414, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8379 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8389 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8379 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8404 = j_4_8404 + 1;
                        }
                    }
                    y_6_8379 = y_6_8379 + 1;
                }
            }
            i_5_8398 = i_5_8398 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8401 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8407 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8401) + (((v3_3801 - 0.5) * q_4_8407) * 0.4)));;
        lo_3_8422 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8420 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8422 = { let a_ = f_3796.rest_.get(); hi_3_8420 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8422, hi_3_8420))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S22> = <R<S22>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8423: f64 = f64::NAN;
        let mut p_2_8424: i64 = 0;
        let mut p_3_8425: f64 = f64::NAN;
        let mut p_4_8426: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8427: i64 = 0;
        let mut a_3_8428: f64 = f64::NAN;
        let mut u_2_8429: f64 = f64::NAN;
        let mut u_3_8430: f64 = f64::NAN;
        let mut u_4_8431: f64 = f64::NAN;
        let mut i_3_8433: i64 = 0;
        let mut k_3_8435: f64 = f64::NAN;
        let mut k_4_8436: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8423 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8423 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8423) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8423);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8423);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8423 < 0.004)) {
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
        if ((w_2_8423 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8423 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8427 = 0;;
            'l1: while (a_2_8427 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8427 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8424 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8424 > 0) && ((p_2_8424 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8424) - m_3838.ty_.r().geti(p_2_8424)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8427 = a_2_8427 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8425 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8425) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8425) as f64)) + (((m_3838.by_.r().getif(p_3_8425) - m_3838.ty_.r().getif(p_3_8425)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8428 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8426 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8426 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8433 = 0;;
            'l2: while (i_3_8433 < p_4_8426.len()) {
                'c2: {
                    u_2_8429 = (f_3830.ub_.get() - p_4_8426.at(i_3_8433)[0]);;
                    if (u_2_8429 < 0.0) {
                        break 'c2;
                    }
                    u_3_8430 = ((if (u_2_8429 < 0.07) { (u_2_8429 / 0.07) } else { m::exp(((-(u_2_8429 - 0.07)) * 4.2)) }) * p_4_8426.at(i_3_8433)[1]);;
                    if (u_3_8430 >= a_3_8428) {
                        a_3_8428 = u_3_8430;;
                        {  let t16 = ((if (((i_3_8433 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8433) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8433 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8433 = i_3_8433 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8431 = ((f_3830.ub_.get() - p_4_8426.at(1)[0]) - 0.03);;
                k_3_8435 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8431 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8431 < k_3_8435) { 1.0 } else { m::exp(((-(u_4_8431 - k_3_8435)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8436 = (self.f_cl_590_1(((w_2_8423 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8428 < 0.02) { 1e-9 } else { (a_3_8428 * k_4_8436) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8436)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_mix_940(&self, a_6522: &Arr<f64>, b_6523: &Arr<f64>, t_6524: f64) -> Arr<f64> {
        let mut a_6522 = a_6522.clone();
        let mut b_6523 = b_6523.clone();
        return Arr::<f64>::of(vec![(a_6522.get(0) + ((b_6523.get(0) - a_6522.get(0)) * t_6524)), (a_6522.get(1) + ((b_6523.get(1) - a_6522.get(1)) * t_6524)), (a_6522.get(2) + ((b_6523.get(2) - a_6522.get(2)) * t_6524))]);
    }

    fn f_clamp_936_2(&self, v_6514: f64, a_6515: i64, b_6516: f64) -> f64 {
        return (if (v_6514 < (a_6515 as f64)) { (a_6515 as f64) } else { (if (v_6514 > b_6516) { b_6516 } else { v_6514 }) });
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_luts_959(&self) {
        let l_g_LUT_6430 = self.g_LUT_6430.sl();
        let l_g_CLT_6431 = self.g_CLT_6431.sl();
        let mut l_6643: i64 = 0;
        let mut m_6644: i64 = 0;
        let mut z_6646: f64 = f64::NAN;
        let mut c_6647: R<S24> = <R<S24>>::u();
        let mut r_6649: f64 = f64::NAN;
        let mut g_6650: f64 = f64::NAN;
        let mut b_6651: f64 = f64::NAN;
        let mut q_6652: f64 = f64::NAN;
        let mut hz_6653: Arr<f64> = <Arr<f64>>::u();
        let mut sno_6654: [f64; 3] = <[f64; 3]>::u();
        let mut fc_6655: Arr<f64> = <Arr<f64>>::u();
        let mut k_6656: i64 = 0;
        let mut tw_6657: [f64; 3] = <[f64; 3]>::u();
        let mut x_6658: bool = false;
        let mut cv__6659: Arr<f64> = <Arr<f64>>::u();
        let mut T6_6660: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut l_2_9778: i64 = 0;
        let mut z_3_9780: f64 = f64::NAN;
        let mut m_3_9782: i64 = 0;
        let mut c_3_9784: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9790: f64 = f64::NAN;
        let mut q_4_9791: f64 = f64::NAN;
        let mut q_5_9792: f64 = f64::NAN;
        let mut q_6_9793: f64 = f64::NAN;
        let mut q_7_9794: f64 = f64::NAN;
        let mut x_3_9796: f64 = f64::NAN;
        let mut k_3_9798: i64 = 0;
        hz_6653 = self.f_mix_940(&self.g_SK_6409.r().get(2), &self.g_SK_6409.r().get(1), 0.35);
        sno_6654 = [255.0, 255.0, 255.0];
        fc_6655 = self.f_mix_940(&self.g_SK_6409.r().get(1), &self.g_SK_6409.r().get(2), 0.6);
        tw_6657 = [self.f_lerp_937(210.0, 255.0, self.g_U_6401.get()), 206.0, 120.0];
        l_6643 = 0;;
        'l1: while (l_6643 < 12) {
            z_6646 = self.f_clamp_936_2((self.g_HAZ_6418.get() + (((1.0 - self.g_HAZ_6418.get()) * 0.92) * m::pow((1.0 - ((l_6643 as f64) / ((12 - 1) as f64))), 2.3))), 0, 0.97);;
            m_6644 = 0;;
            'l2: while (m_6644 < 26) {
                c_6647 = self.g_PT_6385.get(m_6644);;
                cv__6659 = self.f_C_1(&c_6647._0_.get());
                r_6649 = cv__6659.get(0);;
                g_6650 = cv__6659.get(1);;
                b_6651 = cv__6659.get(2);;
                if (self.g_cv_6432.get() > 0.0) {
                    q_6652 = (self.g_cv_6432.get() * c_6647._1_.get());;
                    r_6649 = (r_6649 + ((252.0 - r_6649) * q_6652));;
                    g_6650 = (g_6650 + ((253.0 - g_6650) * q_6652));;
                    b_6651 = (b_6651 + ((255.0 - b_6651) * q_6652));;
                }
                if (self.g_slu_6433.get() > 0.0) {
                    q_3_9790 = ((self.g_slu_6433.get() * c_6647._1_.get()) * 0.45);;
                    r_6649 = (r_6649 + ((226.0 - r_6649) * q_3_9790));;
                    g_6650 = (g_6650 + ((228.0 - g_6650) * q_3_9790));;
                    b_6651 = (b_6651 + ((236.0 - b_6651) * q_3_9790));;
                }
                r_6649 = (r_6649 * (self.g_AMB_6411.r().get(0) / 255.0));;
                g_6650 = (g_6650 * (self.g_AMB_6411.r().get(1) / 255.0));;
                b_6651 = (b_6651 * (self.g_AMB_6411.r().get(2) / 255.0));;
                if (self.g_fld_6434.get() > 0.0) {
                    q_4_9791 = (self.g_fld_6434.get() * c_6647._2_.get());;
                    r_6649 = (r_6649 + ((fc_6655.get(0) - r_6649) * q_4_9791));;
                    g_6650 = (g_6650 + ((fc_6655.get(1) - g_6650) * q_4_9791));;
                    b_6651 = (b_6651 + ((fc_6655.get(2) - b_6651) * q_4_9791));;
                }
                if (((m_6644 as f64) >= self.g_G_6386.deep_.get()) && ((m_6644 as f64) <= self.g_G_6386.shal_.get())) {
                    q_5_9792 = (if ((m_6644 as f64) == self.g_G_6386.shal_.get()) { 0.1 } else { 0.3 });;
                    r_6649 = (r_6649 + ((self.g_SK_6409.r().at(1).get(0) - r_6649) * q_5_9792));;
                    g_6650 = (g_6650 + ((self.g_SK_6409.r().at(1).get(1) - g_6650) * q_5_9792));;
                    b_6651 = (b_6651 + ((self.g_SK_6409.r().at(1).get(2) - b_6651) * q_5_9792));;
                }
                if ((self.g_U_6401.get() > 0.0) && (((m_6644 as f64) == self.g_G_6386.sn_.get()) || ((m_6644 as f64) == self.g_G_6386.rl_.get()))) {
                    q_6_9793 = ((0.7 * self.g_U_6401.get()) * (1.0 - self.g_ROOF_6426.get()));;
                    r_6649 = (r_6649 + ((self.g_WL_6412.r().get(0) - r_6649) * q_6_9793));;
                    g_6650 = (g_6650 + ((self.g_WL_6412.r().get(1) - g_6650) * q_6_9793));;
                    b_6651 = (b_6651 + ((self.g_WL_6412.r().get(2) - b_6651) * q_6_9793));;
                }
                q_7_9794 = (if (((m_6644 as f64) == self.g_G_6386.str_.get()) || ((m_6644 as f64) == self.g_G_6386.ship_.get())) { self.g_NLIT_6427.get() } else { (if ((m_6644 as f64) == self.g_G_6386.rlt_.get()) { m::max(self.g_NLIT_6427.get(), 0.3) } else { (if (((m_6644 as f64) == self.g_G_6386.blk_.get()) || ((m_6644 as f64) == self.g_G_6386.rf_.get())) { (self.g_NLIT_6427.get() * 0.36) } else { 0.0 }) }) });;
                if (q_7_9794 > 0.0) {
                    x_6658 = (((m_6644 as f64) == self.g_G_6386.rlt_.get()) || ((m_6644 as f64) == self.g_G_6386.ship_.get()));;
                    r_6649 = (r_6649 + ((255.0 - r_6649) * q_7_9794));;
                    g_6650 = (g_6650 + ((((if x_6658 { 250 } else { 204 }) as f64) - g_6650) * q_7_9794));;
                    b_6651 = (b_6651 + ((((if x_6658 { 220 } else { 116 }) as f64) - b_6651) * q_7_9794));;
                }
                x_3_9796 = (if (((m_6644 as f64) == self.g_G_6386.str_.get()) || ((m_6644 as f64) == self.g_G_6386.rlt_.get())) { (z_6646 * 0.65) } else { z_6646 });;
                k_6656 = (((l_6643 * 26) + m_6644) * 3);;
                l_g_LUT_6430.set(k_6656, (r_6649 + ((hz_6653.get(0) - r_6649) * x_3_9796)));;
                l_g_LUT_6430.set((k_6656 + 1), (g_6650 + ((hz_6653.get(1) - g_6650) * x_3_9796)));;
                l_g_LUT_6430.set((k_6656 + 2), (b_6651 + ((hz_6653.get(2) - b_6651) * x_3_9796)));;
                m_6644 = m_6644 + 1;
            }
            l_6643 = l_6643 + 1;
        }
        T6_6660 = Arr::<Arr<f64>>::of(vec![self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 255.0, 255.0]), (0.25 * self.g_D_6400.get())), self.g_CT_6410.r().get(0), self.g_CT_6410.r().get(1), self.g_CT_6410.r().get(2), self.f_mix_940(&self.g_CT_6410.r().get(2), &self.g_CT_6410.r().get(3), 0.55), self.g_CT_6410.r().get(3)]);
        l_2_9778 = 0;;
        'l3: while (l_2_9778 <= 60) {
            z_3_9780 = self.f_clamp_936_2(((0.85 * m::pow((1.0 - ((l_2_9778 as f64) / 60.0)), 5.0)) + (self.g_HAZ_6418.get() * 0.4)), 0, 0.9);;
            m_3_9782 = 0;;
            'l4: while (m_3_9782 < 6) {
                k_3_9798 = (((l_2_9778 * 6) + m_3_9782) * 3);;
                c_3_9784 = T6_6660.get(m_3_9782);;
                l_g_CLT_6431.set(k_3_9798, (c_3_9784.get(0) + ((hz_6653.get(0) - c_3_9784.get(0)) * z_3_9780)));;
                l_g_CLT_6431.set((k_3_9798 + 1), (c_3_9784.get(1) + ((hz_6653.get(1) - c_3_9784.get(1)) * z_3_9780)));;
                l_g_CLT_6431.set((k_3_9798 + 2), (c_3_9784.get(2) + ((hz_6653.get(2) - c_3_9784.get(2)) * z_3_9780)));;
                m_3_9782 = m_3_9782 + 1;
            }
            l_2_9778 = l_2_9778 + 1;
        }
    }

    fn f_weather_1009(&self, pg_7074: Sym, hr_7075: f64, first_7076: bool) {
        let mut i_7077: i64 = 0;
        let mut q_7078: f64 = f64::NAN;
        let mut sum_7079: f64 = f64::NAN;
        let mut id_7080: f64 = f64::NAN;
        let mut q_2_10101: f64 = f64::NAN;
        let mut q_3_10102: f64 = f64::NAN;
        let mut q_4_10103: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10104: f64 = f64::NAN;
        let mut q_6_10105: f64 = f64::NAN;
        let mut i_2_10106: i64 = 0;
        let mut i_3_10107: i64 = 0;
        let mut i_4_10108: i64 = 0;
        sum_7079 = 1e-9;
        id_7080 = self.g_IX_6370.dg(pg_7074);
        if (self.g_S_6403.r().pg_.get() != pg_7074) {
            if ((((self.g_S_6403.r().pg_.get() == Sym(133)) || (self.g_S_6403.r().pg_.get() == Sym(141))) && (self.g_S_6403.r().d[0].get() > 6.0)) && ((pg_7074 == Sym(136)) || (pg_7074 == Sym(140)))) {
                self.g_S_6403.r().d[25].set(1.0);;
                self.g_S_6403.r().d[26].set(0.0);;
            } else {
                if ((pg_7074 != Sym(136)) && (pg_7074 != Sym(140))) {
                    self.g_S_6403.r().d[25].set(0.0);;
                }
            }
            self.g_S_6403.r().pg_.set(pg_7074);;
            self.g_S_6403.r().d[0].set(0.0);;
        }
        { let t0 = self.g_S_6403.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6405.get()); t0.d[0].set(t2);  };
        self.g_w1_6406.set(self.g_S_6403.r().w_.get());;
        self.g_pr_6407.set(self.g_S_6403.r().pr_.get());;
        q_7078 = (self.g_dt_6405.get() / 10.0);;
        self.g_S_6403.r().d[30].set(id_7080);;
        i_7077 = 0;;
        'l1: while (i_7077 < 12) {
            self.g_w1_6406.r().set(i_7077, (if ((i_7077 as f64) == id_7080) { m::min(1.0, (self.g_w1_6406.r().get(i_7077) + q_7078)) } else { m::max(0.0, (self.g_w1_6406.r().get(i_7077) - q_7078)) }));;
            sum_7079 = (sum_7079 + self.g_w1_6406.r().get(i_7077));;
            self.g_pr_6407.r().set(i_7077, (if ((i_7077 as f64) == id_7080) { (if (self.g_S_6403.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6407.r().get(i_7077) + (self.g_dt_6405.get() / 8.0))) } else { self.g_pr_6407.r().get(i_7077) }) } else { m::max(0.0, (self.g_pr_6407.r().get(i_7077) - (self.g_dt_6405.get() / 6.0))) }));;
            i_7077 = i_7077 + 1;
        }
        i_2_10106 = 0;;
        'l2: while (i_2_10106 < 12) {
            { let t3 = self.g_w1_6406.get(); let t4 = i_2_10106; let t5 = t3.get(t4); let t6 = (t5 / sum_7079); t3.set(t4, t6);  };
            i_2_10106 = i_2_10106 + 1;
        }
        i_3_10107 = 0;;
        'l3: while (i_3_10107 < 3) {
            { let t7 = (self.g_S_6403.r().h_.get()); let t8 = i_3_10107; let t9 = self.f_clamp_936_0((self.g_S_6403.r().h_.r().get(i_3_10107) + ((if ((i_3_10107 as f64) == hr_7075) { self.g_dt_6405.get() } else { (-self.g_dt_6405.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10107 = i_3_10107 + 1;
        }
        q_2_10101 = ((self.g_S_6403.r().h_.r().get(0) + self.g_S_6403.r().h_.r().get(1)) + self.g_S_6403.r().h_.r().get(2));;
        self.g_D_6400.set(self.f_sm_939((self.g_S_6403.r().h_.r().get(0) / q_2_10101)));;
        self.g_U_6401.set(self.f_sm_939((self.g_S_6403.r().h_.r().get(1) / q_2_10101)));;
        self.g_N_6402.set(self.f_sm_939((self.g_S_6403.r().h_.r().get(2) / q_2_10101)));;
        q_3_10102 = ((self.g_D_6400.get() + self.g_U_6401.get()) + self.g_N_6402.get());;
        self.g_D_6400.set((self.g_D_6400.get() / q_3_10102));;
        self.g_U_6401.set((self.g_U_6401.get() / q_3_10102));;
        self.g_N_6402.set((self.g_N_6402.get() / q_3_10102));;
        self.g_cv_6432.set(self.f_go_1008_0(Sym(142), ((if (pg_7074 == Sym(135)) { 1 } else { 0 }) as f64), 13, 13, 4, first_7076));;
        self.g_slu_6433.set(self.f_go_1008_0(Sym(143), ((if (pg_7074 == Sym(138)) { 1 } else { 0 }) as f64), 12, 12, 4, first_7076));;
        self.g_fld_6434.set(self.f_go_1008_0(Sym(144), (if (pg_7074 == Sym(141)) { 1.0 } else { (if (pg_7074 == Sym(134)) { 0.2 } else { 0.0 }) }), 14, 13, 4, first_7076));;
        self.g_HL_6414.set(self.f_mixw_957(Sym(74)));;
        self.g_KC_6415.set(self.f_mixw_957(Sym(77)));;
        self.g_COV_6416.set(self.f_mixw_957(Sym(86)));;
        self.g_CAH_6417.set(self.f_mixw_957(Sym(67)));;
        self.g_HAZ_6418.set(self.f_mixw_957(Sym(124)));;
        self.g_VEL_6419.set(self.f_mixw_957(Sym(120)));;
        self.g_BNK_6420.set(self.f_mixw_957(Sym(100)));;
        self.g_FLX_6421.set(self.f_mixw_957(Sym(122)));;
        self.g_BNC_6422.set(self.f_mixw_957(Sym(103)));;
        self.g_SUN_6424.set(self.f_mixw_957(Sym(119)));;
        self.g_MOON_6425.set(self.f_mixw_957(Sym(111)));;
        self.g_ROOF_6426.set(self.f_mixw_957(Sym(116)));;
        self.g_LMP_6423.set(1e-9);;
        i_4_10108 = 0;;
        'l4: while (i_4_10108 < 12) {
            q_4_10103 = self.g_LST_6371.at(i_4_10108).e_.r().l_.get();;
            self.g_LMP_6423.set((self.g_LMP_6423.get() + (self.g_w1_6406.r().get(i_4_10108) * (((q_4_10103[0] * self.g_D_6400.get()) + (q_4_10103[1] * self.g_U_6401.get())) + (q_4_10103[2] * self.g_N_6402.get())))));;
            i_4_10108 = i_4_10108 + 1;
        }
        self.f_colours_958();
        self.g_SK_6409.set(self.g_PC_6408.r().slice(0.0, 3.0));;
        self.g_CT_6410.set(self.g_PC_6408.r().slice(3.0, 7.0));;
        self.g_AMB_6411.set(self.g_PC_6408.r().get(7));;
        self.g_WL_6412.set(self.g_PC_6408.r().get(8));;
        self.g_WS_6413.set(self.g_PC_6408.r().get(9));;
        self.g_NLIT_6427.set(self.f_clamp_936_1((((self.g_U_6401.get() * 0.85) + self.g_N_6402.get()) + ((self.g_D_6400.get() * ((((self.g_w1_6406.r().get(11) + (self.g_w1_6406.r().get(5) * 0.7)) + self.g_w1_6406.r().get(6)) + (self.g_w1_6406.r().get(8) * 0.6)) + self.g_w1_6406.r().get(4))) * 0.7)), 0.0, 1.0));;
        self.g_RCH_6440.set(<NMap<NMap<Arr<f64>>>>::of());;
        if ((pg_7074 == Sym(134)) || (pg_7074 == Sym(145))) {
            { let t10 = self.g_S_6403.get(); let t11 = t10.d[27].get(); let t12 = (t11 - self.g_dt_6405.get()); t10.d[27].set(t12);  };
            if (self.g_S_6403.r().d[27].get() <= 0.0) {
                self.g_S_6403.r().d[29].set(((self.g_S_6403.r().d[29].get() + 1.0) % 60.0));;
                { let t13 = self.g_S_6403.get(); let t14 = (5.2 + (self.f_hsh_938_0((self.g_S_6403.r().d[29].get() * 7.0)) * 1.6)); t13.d[27].set(t14); };
                self.g_S_6403.r().d[28].set(1.3);;
            }
        }
        self.g_S_6403.r().d[28].set(m::max(0.0, (self.g_S_6403.r().d[28].get() - self.g_dt_6405.get())));;
        q_5_10104 = (if (self.g_S_6403.r().d[28].get() > 0.9) { ((1.3 - self.g_S_6403.r().d[28].get()) / 0.4) } else { (self.g_S_6403.r().d[28].get() / 0.9) });;
        self.g_fl_6437.set((self.f_sm_939(q_5_10104) * (self.g_w1_6406.r().get(10) + (self.g_w1_6406.r().get(11) * 0.55))));;
        if !(self.g_S_6403.r().sfr_.get()).some() {
            { let t15 = self.g_S_6403.get(); let t16 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(146)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((36 + 14) as f64)), top_: Cell::new(((36 - 24) as f64)), base_: Cell::new(((36 + 3) as f64)), ground_: Cell::new(((36 + 11) as f64)), light_: Cell::new(1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.3), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([82.0, 122.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(147)) })); t15.sfr_.set(t16); };
        }
        self.g_S_6403.r().sfr_.r().only_.set((if (self.g_D_6400.get() > 0.5) { Sym(150) } else { Sym(151) }));;
        let _ = self.f_step_599(&self.g_S_6403.r().sfr_.get(), self.f_sm_939(self.g_w1_6406.r().get(10)), self.g_t_6404.get());
        if (self.g_w1_6406.r().get(10) > 0.5) {
            self.g_fl_6437.set(self.g_S_6403.r().sfr_.r().flash_.get());;
        }
        if (self.g_fl_6437.get() > 0.02) {
            { let t17 = self.g_SK_6409.get(); let t18 = self.f_mix_940(&self.g_SK_6409.r().get(2), &Arr::of(vec![255.0, 248.0, 232.0]), (self.g_fl_6437.get() * 0.3)); t17.set(2, t18); };
            { let t19 = self.g_CT_6410.get(); let t20 = self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6437.get() * 0.4)); t19.set(0, t20); };
            { let t21 = self.g_CT_6410.get(); let t22 = self.f_mix_940(&self.g_CT_6410.r().get(1), &Arr::of(vec![240.0, 232.0, 252.0]), ((self.g_fl_6437.get() * 0.3) * (if (self.g_w1_6406.r().get(11) > 0.5) { 1.4 } else { 1.0 }))); t21.set(1, t22); };
            self.g_WL_6412.set(self.f_mix_940(&self.g_WL_6412.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (self.g_fl_6437.get() * 0.4)));;
        }
        { let t23 = self.g_S_6403.get(); let t24 = t23.d[26].get(); let t25 = (t24 + self.g_dt_6405.get()); t23.d[26].set(t25);  };
        q_6_10105 = { let t26 = { let t27 = { let t28 = self.g_S_6403.r().d[25].get(); if tr(t28) { ((self.g_S_6403.r().d[26].get() > 8.0) as i64 as f64) } else { t28 } }; if tr(t27) { ((self.g_S_6403.r().d[26].get() < 85.0) as i64 as f64) } else { t27 } }; if tr(t26) { ((hr_7075 == 0.0) as i64 as f64) } else { t26 } };;
        { let t29 = self.g_S_6403.get(); let t30 = self.f_clamp_936_1((self.g_S_6403.r().d[24].get() + (if tr(q_6_10105) { (self.g_dt_6405.get() / 7.0) } else { ((-self.g_dt_6405.get()) / 10.0) })), 0.0, 1.0); t29.d[24].set(t30); };
        self.f_luts_959();
        self.g_GX_6441.set(((if (self.g_N_6402.get() > 0.5) { 108 } else { 90 }) as f64));;
        self.g_GA_6442.set(self.f_clamp_936_1((((((self.g_D_6400.get() * self.g_SUN_6424.get()) * (1.0 - self.g_S_6403.r().d[24].get())) * 0.75) + ((self.g_N_6402.get() * self.g_MOON_6425.get()) * 0.85)) + ((self.g_U_6401.get() * self.g_w1_6406.r().get(0)) * 0.35)), 0.0, 1.0));;
        self.g_GC_6443.set((if (self.g_N_6402.get() > 0.5) { [220.0, 232.0, 255.0] } else { (if (self.g_U_6401.get() > 0.5) { [255.0, 214.0, 190.0] } else { [255.0, 253.0, 236.0] }) }));;
    }

    fn f_clamp_936_3(&self, v_6514: i64, a_6515: i64, b_6516: i64) -> i64 {
        return (if (v_6514 < a_6515) { a_6515 } else { (if (v_6514 > b_6516) { b_6516 } else { v_6514 }) });
    }

    fn f_fly_1010(&self, pg_7081: Sym, hr_7082: f64, first_7083: bool) {
        let l_g_TL_6380 = self.g_TL_6380.sl();
        let mut x_7084: i64 = 0;
        let mut q_7085: f64 = f64::NAN;
        let mut e_7086: bool = false;
        let mut q_2_10109: i64 = 0;
        let mut q_3_10110: f64 = f64::NAN;
        let mut q_4_10111: f64 = f64::NAN;
        { let t0 = self.g_S_6403.get(); let t1 = self.f_wrap_941_2((self.g_S_6403.r().d[1].get() + (self.g_VEL_6419.get() * self.g_dt_6405.get())), (((5000 * 4000) as f64) / 1000.0)); t0.d[1].set(t1); };
        { let t2 = self.g_S_6403.get(); let t3 = t2.d[2].get(); let t4 = (t3 + ((self.g_dt_6405.get() * self.g_VEL_6419.get()) * 0.32)); t2.d[2].set(t4);  };
        { let t5 = self.g_S_6403.get(); let t6 = self.f_wrap_941_2((self.g_S_6403.r().d[19].get() + (self.g_dt_6405.get() * 4.2)), (6.283185307179586 * 2.0)); t5.d[19].set(t6); };
        { let t7 = self.g_S_6403.get(); let t8 = t7.d[31].get(); let t9 = (t8 + (self.g_dt_6405.get() * (0.8 + (0.25 * self.g_BNC_6422.get())))); t7.d[31].set(t9);  };
        q_7085 = (self.g_BNK_6420.get() * ((0.85 * m::sin(((self.g_t_6404.get() * 0.23) + 0.7))) + (0.45 * m::sin((self.g_t_6404.get() * 0.47)))));;
        { let t10 = self.g_S_6403.get(); let t11 = t10.d[14].get(); let t12 = (t11 + self.f_clamp_936_1((q_7085 - self.g_S_6403.r().d[14].get()), (-3.0 * self.g_dt_6405.get()), (3.0 * self.g_dt_6405.get()))); t10.d[14].set(t12);  };
        if first_7083 {
            self.g_S_6403.r().d[14].set(q_7085);;
        }
        self.g_S_6403.r().d[15].set((((self.g_BNC_6422.get() * 1.15) * m::sin((self.g_S_6403.r().d[31].get() * 0.9))) + ((self.g_BNC_6422.get() * 0.6) * m::sin(((self.g_S_6403.r().d[31].get() * 1.7) + 1.0)))));;
        { let t13 = self.g_S_6403.get(); let t14 = self.f_clamp_936_1(self.g_S_6403.r().d[15].get(), (-4.5), 4.5); t13.d[15].set(t14); };
        x_7084 = 0;;
        'l1: while (x_7084 < 128) {
            { let t15 = x_7084; let t16 = self.f_clamp_936_3(i64f(m::round((self.g_S_6403.r().d[15].get() + ((self.g_S_6403.r().d[14].get() * ((x_7084 - 64) as f64)) / 64.0)))), (-13), (13 - 1)); l_g_TL_6380.seti(t15, t16); };
            x_7084 = x_7084 + 1;
        }
        self.g_S_6403.r().d[12].set(((self.g_FLX_6421.get() * (((0.62 * m::sin(((self.g_S_6403.r().d[31].get() * 0.9) - 0.7))) + (0.4 * m::sin((self.g_S_6403.r().d[31].get() * 2.1)))) + (0.24 * m::sin(((self.g_S_6403.r().d[31].get() * 3.3) + 1.0))))) + (0.1 * m::sin((self.g_t_6404.get() * 0.8)))));;
        self.g_S_6403.r().d[38].set(0.0);;
        let _ = self.f_go_1008_0(Sym(152), ((if ((pg_7081 == Sym(141)) || (pg_7081 == Sym(133))) { 1 } else { 0 }) as f64), 4, 4, 3, first_7083);
        let _ = self.f_go_1008_0(Sym(153), ((if (((pg_7081 == Sym(141)) || (pg_7081 == Sym(134))) || (pg_7081 == Sym(154))) { 1 } else { 0 }) as f64), 2, 2, 5, first_7083);
        q_2_10109 = (if (((self.f_wrap_941_0(self.g_t_6404.get(), 19) < 6.0) && ((pg_7081 == Sym(141)) || (pg_7081 == Sym(134)))) || ((pg_7081 == Sym(136)) && (self.f_wrap_941_0(self.g_t_6404.get(), 31) > 26.0))) { 1 } else { 0 });;
        { let t17 = self.g_S_6403.get(); let t18 = self.f_clamp_936_1((self.g_S_6403.r().d[17].get() + ((if (q_2_10109 != 0) { self.g_dt_6405.get() } else { (-self.g_dt_6405.get()) }) / 1.2)), 0.0, 1.0); t17.d[17].set(t18); };
        { let t19 = self.g_S_6403.get(); let t20 = self.f_clamp_936_1((self.g_S_6403.r().d[8].get() + (if ((pg_7081 == Sym(138)) && (self.g_S_6403.r().d[0].get() > 4.0)) { (self.g_dt_6405.get() / 16.0) } else { (if (pg_7081 == Sym(135)) { (if (self.g_S_6403.r().d[8].get() < 0.35) { (self.g_dt_6405.get() / 20.0) } else { ((-self.g_dt_6405.get()) / 14.0) }) } else { ((-self.g_dt_6405.get()) / 9.0) }) })), 0.0, 1.0); t19.d[8].set(t20); };
        { let t21 = self.g_S_6403.get(); let t22 = t21.d[9].get(); let t23 = (t22 + self.g_dt_6405.get()); t21.d[9].set(t23);  };
        if (self.g_S_6403.r().d[9].get() > 14.0) {
            self.g_S_6403.r().d[9].set(0.01);;
            self.g_S_6403.r().d[11].set(((self.g_S_6403.r().d[11].get() + 1.0) % 40.0));;
            { let t24 = self.g_S_6403.get(); let t25 = (34.0 + (self.f_hsh_938_0((self.g_S_6403.r().d[11].get() * 3.3)) * 30.0)); t24.d[10].set(t25); };
        }
        q_3_10110 = self.f_wrap_941_2(self.g_t_6404.get(), 1.7);;
        self.g_STB_6438.set((if (q_3_10110 < 0.12) { (q_3_10110 / 0.12) } else { (if (q_3_10110 < 0.6) { (1.0 - ((q_3_10110 - 0.12) / 0.48)) } else { 0.0 }) }));;
        { let t26 = self.g_S_6403.get(); let t27 = t26.d[20].get(); let t28 = (t27 + self.g_dt_6405.get()); t26.d[20].set(t28);  };
        e_7086 = ((pg_7081 == Sym(136)) || (pg_7081 == Sym(137)));;
        { let t29 = self.g_S_6403.get(); let t30 = self.f_clamp_936_1((self.g_S_6403.r().d[21].get() + (if e_7086 { (self.g_dt_6405.get() / 3.0) } else { ((-self.g_dt_6405.get()) / 3.0) })), 0.0, 1.0); t29.d[21].set(t30); };
        if ((self.g_S_6403.r().d[20].get() > 33.0) && e_7086) {
            self.g_S_6403.r().d[20].set(0.01);;
        }
        if (pg_7081 == Sym(139)) {
            q_4_10111 = (88.0 + (7.0 * m::sin((self.g_t_6404.get() * 0.11))));;
            if (self.g_S_6403.r().d[22].get() > 170.0) {
                if (self.g_S_6403.r().d[0].get() > 2.5) {
                    self.g_S_6403.r().d[22].set(134.0);;
                }
            } else {
                { let t31 = self.g_S_6403.get(); let t32 = t31.d[22].get(); let t33 = (t32 + (self.f_clamp_936_0(((q_4_10111 - self.g_S_6403.r().d[22].get()) * 0.4), (-9), 4) * self.g_dt_6405.get())); t31.d[22].set(t33);  };
            }
        } else {
            if (self.g_S_6403.r().d[22].get() < 170.0) {
                { let t34 = self.g_S_6403.get(); let t35 = t34.d[22].get(); let t36 = (t35 + (13.0 * self.g_dt_6405.get())); t34.d[22].set(t36);  };
                if (self.g_S_6403.r().d[22].get() > 140.0) {
                    self.g_S_6403.r().d[22].set(200.0);;
                }
            }
        }
        { let t37 = self.g_S_6403.get(); let t38 = t37.d[23].get(); let t39 = (t38 + self.g_dt_6405.get()); t37.d[23].set(t39);  };
        if (self.g_S_6403.r().d[23].get() > 7.0) {
            { let t40 = self.g_S_6403.get(); let t41 = (-((17.0 + (6.0 * self.f_hsh_938_1(i64f(m::floor(self.g_t_6404.get()))))))); t40.d[23].set(t41); };
        }
        if ((((self.g_S_6403.r().d[23].get() > (-0.1)) && (self.g_S_6403.r().d[23].get() <= 0.0)) && !((((pg_7081 == Sym(140)) || (pg_7081 == Sym(135))) || (pg_7081 == Sym(134))) || (pg_7081 == Sym(155)))) || ((self.g_S_6403.r().d[23].get() < 0.0) && (self.g_S_6403.r().d[0].get() < 9.0))) {
            self.g_S_6403.r().d[23].set(m::min(self.g_S_6403.r().d[23].get(), -3.0));;
        }
    }

    fn f_sky_961(&self) {
        let l_g_TL_6380 = self.g_TL_6380.sl();
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut y_6670: i64 = 0;
        let mut x_6671: i64 = 0;
        let mut q_6672: f64 = f64::NAN;
        let mut r_6673: f64 = f64::NAN;
        let mut g_6674: f64 = f64::NAN;
        let mut b_6675: f64 = f64::NAN;
        let mut p_6676: i64 = 0;
        let mut c_6677: Arr<f64> = <Arr<f64>>::u();
        let mut i_6678: i64 = 0;
        let mut q_2_9800: f64 = f64::NAN;
        y_6670 = (-13);;
        'l1: while (y_6670 < (90 + 13)) {
            q_6672 = self.f_clamp_936_0(((((y_6670 - 13) + 2) as f64) / ((23 + 2) as f64)), 0, 1);;
            q_2_9800 = ((i64f(m::round((q_6672 * 17.0))) as f64) / 17.0);;
            if (q_2_9800 < 0.62) {
                c_6677 = self.f_mix_940(&self.g_SK_6409.r().get(0), &self.g_SK_6409.r().get(1), (q_2_9800 / 0.62));;
            } else {
                c_6677 = self.f_mix_940(&self.g_SK_6409.r().get(1), &self.g_SK_6409.r().get(2), ((q_2_9800 - 0.62) / 0.38));;
            }
            r_6673 = c_6677.get(0);;
            g_6674 = c_6677.get(1);;
            b_6675 = c_6677.get(2);;
            x_6671 = 0;;
            'l2: while (x_6671 < 128) {
                'c2: {
                    i_6678 = (y_6670 - l_g_TL_6380.geti(x_6671));;
                    if ((i_6678 < 0) || (i_6678 >= 90)) {
                        break 'c2;
                    }
                    p_6676 = (((i_6678 * 128) + x_6671) * 3);;
                    l_g_wb_6378.set(p_6676, r_6673);;
                    l_g_wb_6378.set((p_6676 + 1), g_6674);;
                    l_g_wb_6378.set((p_6676 + 2), b_6675);;
                }
                x_6671 = x_6671 + 1;
            }
            y_6670 = y_6670 + 1;
        }
    }

    fn f_n1_942(&self, x_6527: f64, s_6528: i64) -> f64 {
        let mut i_6529: i64 = 0;
        let mut f_6530: f64 = f64::NAN;
        let mut f_2_9708: f64 = f64::NAN;
        i_6529 = i64f(m::floor(x_6527));
        f_6530 = (x_6527 - (i_6529 as f64));
        f_2_9708 = ((f_6530 * f_6530) * (3.0 - (2.0 * f_6530)));;
        return self.f_lerp_937(self.f_hsh_938_1((i_6529 + (s_6528 * 131))), self.f_hsh_938_1(((i_6529 + 1) + (s_6528 * 131))), f_2_9708);
    }

    fn f_wp_947_0(&self, x_6554: i64, y_6555: i64, c_6556: [f64; 3], a_6557: f64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut p_6558: i64 = 0;
        if ((((x_6554 < 0) || (y_6555 < 0)) || (x_6554 >= 128)) || (y_6555 >= 90)) {
            return;
        }
        p_6558 = (((y_6555 * 128) + x_6554) * 3);
        if (a_6557 >= 1.0) {
            l_g_wb_6378.set(p_6558, c_6556[0]);;
            l_g_wb_6378.set((p_6558 + 1), c_6556[1]);;
            l_g_wb_6378.set((p_6558 + 2), c_6556[2]);;
        } else {
            if (a_6557 > 0.0) {
                { let t0 = p_6558; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6556[0] - l_g_wb_6378.get(p_6558)) * a_6557)); l_g_wb_6378.set(t0, t2);  };
                { let t3 = (p_6558 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6556[1] - l_g_wb_6378.get((p_6558 + 1))) * a_6557)); l_g_wb_6378.set(t3, t5);  };
                { let t6 = (p_6558 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6556[2] - l_g_wb_6378.get((p_6558 + 2))) * a_6557)); l_g_wb_6378.set(t6, t8);  };
            }
        }
    }

    fn f_wp_947_1(&self, x_6554: f64, y_6555: f64, c_6556: [f64; 3], a_6557: f64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut p_6558: f64 = f64::NAN;
        if ((((x_6554 < 0.0) || (y_6555 < 0.0)) || (x_6554 >= 128.0)) || (y_6555 >= 90.0)) {
            return;
        }
        p_6558 = (((y_6555 * 128.0) + x_6554) * 3.0);
        if (a_6557 >= 1.0) {
            l_g_wb_6378.setf(p_6558, c_6556[0]);;
            l_g_wb_6378.setf((p_6558 + 1.0), c_6556[1]);;
            l_g_wb_6378.setf((p_6558 + 2.0), c_6556[2]);;
        } else {
            if (a_6557 > 0.0) {
                { let t0 = p_6558; let t1 = l_g_wb_6378.getf(t0); let t2 = (t1 + ((c_6556[0] - l_g_wb_6378.getf(p_6558)) * a_6557)); l_g_wb_6378.setf(t0, t2);  };
                { let t3 = (p_6558 + 1.0); let t4 = l_g_wb_6378.getf(t3); let t5 = (t4 + ((c_6556[1] - l_g_wb_6378.getf((p_6558 + 1.0))) * a_6557)); l_g_wb_6378.setf(t3, t5);  };
                { let t6 = (p_6558 + 2.0); let t7 = l_g_wb_6378.getf(t6); let t8 = (t7 + ((c_6556[2] - l_g_wb_6378.getf((p_6558 + 2.0))) * a_6557)); l_g_wb_6378.setf(t6, t8);  };
            }
        }
    }

    fn f_stars_963(&self, a_6680: f64) {
        let mut i_6681: i64 = 0;
        let mut s_6682: f64 = f64::NAN;
        let mut x_6683: i64 = 0;
        let mut y_6684: i64 = 0;
        let mut q_6685: f64 = f64::NAN;
        let mut c_6686: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6687: [f64; 3] = <[f64; 3]>::u();
        let mut c3_6688: [f64; 3] = <[f64; 3]>::u();
        let mut d_6689: f64 = f64::NAN;
        let mut y_3_9810: i64 = 0;
        let mut x_3_9812: i64 = 0;
        let mut q_3_9814: f64 = f64::NAN;
        let mut s_3_9816: f64 = f64::NAN;
        let mut s_4_9817: [f64; 4] = <[f64; 4]>::u();
        c_6686 = [220.0, 232.0, 255.0];
        c2_6687 = [150.0, 170.0, 235.0];
        c3_6688 = [190.0, 170.0, 235.0];
        if (a_6680 < 0.03) {
            return;
        }
        d_6689 = (a_6680 * self.g_w1_6406.r().get(0));;
        if (d_6689 > 0.03) {
            if !self.g_MW_6449.get().some() {
                self.g_MW_6449.set(Ta::<f32>::new(((128 * 36) as f64)));;
                y_6684 = 0;;
                'l1: while (y_6684 < 36) {
                    x_6683 = 30;;
                    'l2: while (x_6683 < 128) {
                        q_6685 = (((((x_6683 - 104) as f64) + (((y_6684 - 13) as f64) * 1.5)) * 0.55) + (5.0 * (self.f_n1_942((((x_6683 - y_6684) as f64) / 15.0), 5) - 0.5)));;
                        s_6682 = ((1.05 - (m::abs(q_6685) / 13.0)) + (0.7 * (self.f_pn_943(((x_6683 as f64) / 9.0), ((y_6684 as f64) / 6.0), 64, 61) - 0.5)));;
                        if (m::abs(((q_6685 + 1.5) - (5.0 * (self.f_n1_942((((x_6683 - y_6684) as f64) / 10.0), 8) - 0.5)))) < ((1.5 * self.f_n1_942((((x_6683 - y_6684) as f64) / 6.0), 6)) + 0.6)) {
                            s_6682 = (s_6682 * 0.45);;
                        }
                        self.g_MW_6449.r().set(((y_6684 * 128) + x_6683), (if (s_6682 > 0.8) { 0.62 } else { (if (s_6682 > 0.55) { 0.42 } else { (if (s_6682 > 0.28) { 0.22 } else { (if (s_6682 > 0.05) { 0.09 } else { 0.0 }) }) }) }));;
                        x_6683 = x_6683 + 1;
                    }
                    y_6684 = y_6684 + 1;
                }
            }
            y_3_9810 = 0;;
            'l3: while (y_3_9810 < 36) {
                x_3_9812 = 30;;
                'l4: while (x_3_9812 < 128) {
                    s_3_9816 = self.g_MW_6449.r().get(((y_3_9810 * 128) + x_3_9812));;
                    if tr(s_3_9816) {
                        self.f_wp_947_0(x_3_9812, y_3_9810, (if (s_3_9816 > 0.4) { c3_6688 } else { c2_6687 }), ((s_3_9816 * d_6689) * self.f_clamp_936_0(((((36 + 2) - y_3_9810) as f64) / 10.0), 0, 1)));
                    }
                    x_3_9812 = x_3_9812 + 1;
                }
                y_3_9810 = y_3_9810 + 1;
            }
        }
        i_6681 = 0;;
        'l5: while (i_6681 < 70) {
            'c5: {
                s_4_9817 = self.g_STR_6450.get(i_6681);;
                if ((((s_4_9817[0] < 62.0) && (s_4_9817[1] < 30.0)) && (s_4_9817[1] > 12.0)) && (s_4_9817[2] < 0.6)) {
                    break 'c5;
                }
                q_3_9814 = (((a_6680 * (0.45 + (0.5 * s_4_9817[2]))) * (0.85 + (0.15 * m::sin(((self.g_t_6404.get() * (0.5 + s_4_9817[2])) + s_4_9817[3]))))) * (1.0 - (s_4_9817[1] / 40.0)));;
                self.f_wp_947_1(s_4_9817[0], (s_4_9817[1] + 5.0), c_6686, q_3_9814);
            }
            i_6681 = i_6681 + 1;
        }
    }

    fn f_aurora_965(&self, a_6695: f64) {
        let mut x_6696: i64 = 0;
        let mut u_6697: f64 = f64::NAN;
        let mut b_6698: f64 = f64::NAN;
        let mut h_6699: f64 = f64::NAN;
        let mut j_6700: i64 = 0;
        let mut g_6701: [f64; 3] = <[f64; 3]>::u();
        let mut v_6702: [f64; 3] = <[f64; 3]>::u();
        let mut q_6703: f64 = f64::NAN;
        let mut k_6704: i64 = 0;
        g_6701 = [120.0, 255.0, 190.0];
        v_6702 = [150.0, 130.0, 250.0];
        if (a_6695 < 0.02) {
            return;
        }
        k_6704 = 0;;
        'l1: while (k_6704 < 2) {
            x_6696 = 0;;
            'l2: while (x_6696 < 128) {
                u_6697 = (((x_6696 as f64) + (9.0 * m::sin(((((x_6696 as f64) / 19.0) + (self.g_t_6404.get() * 0.16)) + ((k_6704 * 2) as f64))))) + (5.0 * m::sin(((((x_6696 as f64) / 9.0) - (self.g_t_6404.get() * 0.23)) + (k_6704 as f64)))));;
                b_6698 = ((((36 - 5) - (k_6704 * 4)) as f64) - (3.5 * m::sin(((((x_6696 as f64) / 27.0) + ((k_6704 as f64) * 1.9)) + (self.g_t_6404.get() * 0.1)))));;
                h_6699 = (9.0 + (7.0 * self.f_n1_942(((u_6697 / 6.0) + ((k_6704 * 40) as f64)), 31)));;
                q_6703 = ((((0.35 + (0.65 * self.f_n1_942(((u_6697 / 13.0) + (self.g_t_6404.get() * 0.12)), (33 + k_6704)))) * a_6695) * (if (k_6704 != 0) { 0.5 } else { 0.8 })) * self.f_sm_939((((x_6696 + 6) as f64) / 40.0)));;
                j_6700 = 0;;
                'l3: while ((j_6700 as f64) < h_6699) {
                    self.f_wp_947_0(x_6696, i64f(m::round((b_6698 - (j_6700 as f64)))), (if ((j_6700 as f64) > (h_6699 * 0.62)) { v_6702 } else { g_6701 }), ((q_6703 * (if (j_6700 < 2) { (0.55 + (0.2 * (j_6700 as f64))) } else { (1.0 - ((j_6700 as f64) / h_6699)) })) * 0.85));
                    j_6700 = j_6700 + 1;
                }
                x_6696 = x_6696 + 1;
            }
            k_6704 = k_6704 + 1;
        }
    }

    fn f_wglow_949(&self, cx_6565: i64, cy_6566: i64, r_6567: i64, c_6568: [f64; 3], a_6569: f64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut i_6570: i64 = 0;
        let mut j_6571: i64 = 0;
        let mut d_6572: f64 = f64::NAN;
        let mut p_6573: i64 = 0;
        let mut cx_2_9715: i64 = 0;
        let mut cy_2_9716: i64 = 0;
        let mut d_2_9718: f64 = f64::NAN;
        if (a_6569 < 0.02) {
            return;
        }
        cx_2_9715 = cx_6565;;
        cy_2_9716 = cy_6566;;
        j_6571 = (-r_6567);;
        'l1: while (j_6571 <= r_6567) {
            i_6570 = (-r_6567);;
            'l2: while (i_6570 <= r_6567) {
                'c2: {
                    d_6572 = (m::sqrt((((i_6570 * i_6570) + (j_6571 * j_6571)) as f64)) / (r_6567 as f64));;
                    if (((((d_6572 >= 1.0) || ((cx_2_9715 + i_6570) < 0)) || ((cx_2_9715 + i_6570) >= 128)) || ((cy_2_9716 + j_6571) < 0)) || ((cy_2_9716 + j_6571) >= 90)) {
                        break 'c2;
                    }
                    p_6573 = (((((cy_2_9716 + j_6571) * 128) + cx_2_9715) + i_6570) * 3);;
                    d_2_9718 = ((a_6569 * (1.0 - d_6572)) * (1.0 - d_6572));;
                    { let t0 = p_6573; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6568[0] - l_g_wb_6378.get(p_6573)) * d_2_9718)); l_g_wb_6378.set(t0, t2);  };
                    { let t3 = (p_6573 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6568[1] - l_g_wb_6378.get((p_6573 + 1))) * d_2_9718)); l_g_wb_6378.set(t3, t5);  };
                    { let t6 = (p_6573 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6568[2] - l_g_wb_6378.get((p_6573 + 2))) * d_2_9718)); l_g_wb_6378.set(t6, t8);  };
                }
                i_6570 = i_6570 + 1;
            }
            j_6571 = j_6571 + 1;
        }
    }

    fn f_wh_948_0(&self, x_6559: f64, y_6560: i64, w_6561: f64, c_6562: [f64; 3], a_6563: f64) {
        let mut i_6564: i64 = 0;
        let mut x_2_9714: i64 = 0;
        x_2_9714 = i64f(m::round(x_6559));;
        i_6564 = 0;
        'l1: while ((i_6564 as f64) < w_6561) {
            self.f_wp_947_0((x_2_9714 + i_6564), y_6560, c_6562, a_6563);
            i_6564 = i_6564 + 1;
        }
    }

    fn f_wp_947_2(&self, x_6554: i64, y_6555: i64, c_6556: &Arr<f64>, a_6557: i64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut p_6558: i64 = 0;
        if ((((x_6554 < 0) || (y_6555 < 0)) || (x_6554 >= 128)) || (y_6555 >= 90)) {
            return;
        }
        p_6558 = (((y_6555 * 128) + x_6554) * 3);
        if (a_6557 >= 1) {
            l_g_wb_6378.set(p_6558, c_6556.get(0));;
            l_g_wb_6378.set((p_6558 + 1), c_6556.get(1));;
            l_g_wb_6378.set((p_6558 + 2), c_6556.get(2));;
        } else {
            if (a_6557 > 0) {
                { let t0 = p_6558; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6556.get(0) - l_g_wb_6378.get(p_6558)) * (a_6557 as f64))); l_g_wb_6378.set(t0, t2);  };
                { let t3 = (p_6558 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6556.get(1) - l_g_wb_6378.get((p_6558 + 1))) * (a_6557 as f64))); l_g_wb_6378.set(t3, t5);  };
                { let t6 = (p_6558 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6556.get(2) - l_g_wb_6378.get((p_6558 + 2))) * (a_6557 as f64))); l_g_wb_6378.set(t6, t8);  };
            }
        }
    }

    fn f_wh_948_1(&self, x_6559: f64, y_6560: i64, w_6561: f64, c_6562: &Arr<f64>, a_6563: i64) {
        let mut i_6564: i64 = 0;
        let mut x_2_9714: i64 = 0;
        x_2_9714 = i64f(m::round(x_6559));;
        i_6564 = 0;
        'l1: while ((i_6564 as f64) < w_6561) {
            self.f_wp_947_2((x_2_9714 + i_6564), y_6560, &c_6562, a_6563);
            i_6564 = i_6564 + 1;
        }
    }

    fn f_wh_948_2(&self, x_6559: i64, y_6560: i64, w_6561: i64, c_6562: &Arr<f64>, a_6563: i64) {
        let mut i_6564: i64 = 0;
        let mut x_2_9714: i64 = 0;
        x_2_9714 = x_6559;;
        i_6564 = 0;
        'l1: while (i_6564 < w_6561) {
            self.f_wp_947_2((x_2_9714 + i_6564), y_6560, &c_6562, a_6563);
            i_6564 = i_6564 + 1;
        }
    }

    fn f_orbs_964(&self) {
        let mut a_6690: f64 = f64::NAN;
        let mut x_6691: i64 = 0;
        let mut y_6692: i64 = 0;
        let mut c_6693: [f64; 3] = <[f64; 3]>::u();
        let mut i_6694: i64 = 0;
        let mut a_2_9818: f64 = f64::NAN;
        let mut a_3_9819: i64 = 0;
        let mut x_2_9820: i64 = 0;
        let mut y_2_9821: i64 = 0;
        let mut c_3_9823: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9825: i64 = 0;
        a_6690 = (self.g_SUN_6424.get() * ((if (self.g_D_6400.get() > 0.001) { 1 } else { 0 }) as f64));
        x_6691 = i64f(m::round((90.0 + (56.0 * m::max(self.f_sm_939(((1.0 - self.g_D_6400.get()) * 1.6)), self.f_sm_939((self.g_S_6403.r().d[24].get() * 1.4)))))));
        y_6692 = (36 - 15);
        if (a_6690 > 0.02) {
            self.f_wglow_949(x_6691, y_6692, 26, [255.0, 250.0, 220.0], (0.55 * a_6690));
            c_6693 = [255.0, 250.0, 214.0];;
            i_6694 = (-4);;
            'l1: while (i_6694 <= 4) {
                self.f_wh_948_0((((x_6691 as f64) - vg(&([4.0, 4.0, 4.0, 3.0, 2.0]), i_6694.abs())) + ((if (i_6694.abs() == 4) { 1 } else { 0 }) as f64)), (y_6692 + i_6694), vg(&([9.0, 9.0, 9.0, 7.0, 3.0]), i_6694.abs()), c_6693, a_6690);
                i_6694 = i_6694 + 1;
            }
        }
        a_2_9818 = ((self.g_U_6401.get() * (self.g_w1_6406.r().get(0) + self.g_w1_6406.r().get(1))) + (self.g_N_6402.get() * self.g_w1_6406.r().get(1)));;
        if (a_2_9818 > 0.02) {
            x_2_9820 = 108;;
            y_2_9821 = i64f(m::round(((((36 + 5) as f64) - (10.0 * a_2_9818)) - ((8.0 * self.g_N_6402.get()) * a_2_9818))));;
            a_3_9819 = 1;;
            self.f_wglow_949(x_2_9820, y_2_9821, 18, [220.0, 226.0, 255.0], (0.4 * (a_3_9819 as f64)));
            c_3_9823 = self.f_mix_940(&Arr::of(vec![244.0, 240.0, 228.0]), &Arr::of(vec![255.0, 216.0, 184.0]), self.g_U_6401.get());;
            i_3_9825 = (-3);;
            'l2: while (i_3_9825 <= 3) {
                self.f_wh_948_1(((x_2_9820 as f64) - vg(&([3.0, 3.0, 3.0, 1.0]), i_3_9825.abs())), (y_2_9821 + i_3_9825), vg(&([7.0, 7.0, 7.0, 3.0]), i_3_9825.abs()), &c_3_9823, a_3_9819);
                i_3_9825 = i_3_9825 + 1;
            }
            self.f_wh_948_2((x_2_9820 - 1), (y_2_9821 - 1), 2, &self.f_mix_940(&c_3_9823, &self.g_SK_6409.r().get(1), 0.3), a_3_9819);
            self.f_wh_948_2((x_2_9820 + 1), (y_2_9821 + 1), 2, &self.f_mix_940(&c_3_9823, &self.g_SK_6409.r().get(1), 0.22), a_3_9819);
        }
    }

    fn f_wp_947_3(&self, x_6554: i64, y_6555: i64, c_6556: &Arr<f64>, a_6557: f64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut p_6558: i64 = 0;
        if ((((x_6554 < 0) || (y_6555 < 0)) || (x_6554 >= 128)) || (y_6555 >= 90)) {
            return;
        }
        p_6558 = (((y_6555 * 128) + x_6554) * 3);
        if (a_6557 >= 1.0) {
            l_g_wb_6378.set(p_6558, c_6556.get(0));;
            l_g_wb_6378.set((p_6558 + 1), c_6556.get(1));;
            l_g_wb_6378.set((p_6558 + 2), c_6556.get(2));;
        } else {
            if (a_6557 > 0.0) {
                { let t0 = p_6558; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6556.get(0) - l_g_wb_6378.get(p_6558)) * a_6557)); l_g_wb_6378.set(t0, t2);  };
                { let t3 = (p_6558 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6556.get(1) - l_g_wb_6378.get((p_6558 + 1))) * a_6557)); l_g_wb_6378.set(t3, t5);  };
                { let t6 = (p_6558 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6556.get(2) - l_g_wb_6378.get((p_6558 + 2))) * a_6557)); l_g_wb_6378.set(t6, t8);  };
            }
        }
    }

    fn f_R_960(&self, col_6661: &Arr<f64>, k_6662: f64, L_6663: f64) -> Arr<f64> {
        let mut i_6664: i64 = 0;
        let mut j_6665: i64 = 0;
        let mut m_6666: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6667: Arr<f64> = <Arr<f64>>::u();
        let mut q_6668: f64 = f64::NAN;
        let mut l_6669: f64 = f64::NAN;
        let mut e_2_9799: Arr<f64> = <Arr<f64>>::u();
        i_6664 = i64f(m::round((self.f_clamp_936_2(k_6662, 0, 1.25) * 12.0)));
        j_6665 = i64f(m::round(({ let t0 = L_6663; if tr(t0) { t0 } else { 0.0 } } * 14.0)));
        m_6666 = { let t1 = self.g_RCH_6440.r().get((((i_6664 * 16) + j_6665) as f64)); if t1.some() { t1 } else { { let t2 = self.g_RCH_6440.get(); let t3 = ((i_6664 * 16) + j_6665); let t4 = <NMap<Arr<f64>>>::of(); t2.set((t3 as f64), t4.clone()); t4 } } };
        e_6667 = m_6666.get(ckey(&col_6661.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6667.clone().some() {
            return e_6667.clone();
        }
        e_2_9799 = self.f_C_1(&col_6661);;
        q_6668 = ((i_6664 as f64) / 12.0);;
        l_6669 = (((j_6665 as f64) / 14.0) * self.g_LMP_6423.get());;
        return { let t5 = col_6661.clone(); let t6 = Arr::<f64>::of(vec![m::min(254.0, ((e_2_9799.get(0) * (((self.g_WS_6413.r().get(0) + ((self.g_WL_6412.r().get(0) - self.g_WS_6413.r().get(0)) * q_6668)) / 255.0) + (0.5 * l_6669))) + 1e-7)), m::min(254.0, ((e_2_9799.get(1) * (((self.g_WS_6413.r().get(1) + ((self.g_WL_6412.r().get(1) - self.g_WS_6413.r().get(1)) * q_6668)) / 255.0) + (0.34 * l_6669))) + 1e-7)), m::min(254.0, ((e_2_9799.get(2) * (((self.g_WS_6413.r().get(2) + ((self.g_WL_6412.r().get(2) - self.g_WS_6413.r().get(2)) * q_6668)) / 255.0) + (0.17 * l_6669))) + 1e-7))]); m_6666.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_spr_974(&self, rows_6791: &Arr<Sym>, x_6792: i64, y_6793: i64, lf_6794: f64) {
        let mut i_6795: i64 = 0;
        let mut j_6796: i64 = 0;
        let mut q_6797: Sym = Sym(0);
        j_6796 = 0;;
        'l1: while (j_6796 < rows_6791.len()) {
            i_6795 = 0;;
            'l2: while (i_6795 < self.st.len(rows_6791.get(j_6796))) {
                if ({ let a_ = self.st.char_at(rows_6791.get(j_6796), (i_6795 as f64)); q_6797 = a_; a_ } != Sym(48)) {
                    self.f_wp_947_2((x_6792 + i_6795), (y_6793 + j_6796), &self.f_mix_940(&self.f_R_960(&self.g_jetP_6464.dg(q_6797), (if (q_6797 == Sym(105)) { 0.3 } else { 0.95 }), f64::NAN), &self.g_SK_6409.r().get(2), lf_6794), 1);
                }
                i_6795 = i_6795 + 1;
            }
            j_6796 = j_6796 + 1;
        }
    }

    fn f_wp_947_4(&self, x_6554: i64, y_6555: i64, c_6556: [f64; 3], a_6557: i64) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut p_6558: i64 = 0;
        if ((((x_6554 < 0) || (y_6555 < 0)) || (x_6554 >= 128)) || (y_6555 >= 90)) {
            return;
        }
        p_6558 = (((y_6555 * 128) + x_6554) * 3);
        if (a_6557 >= 1) {
            l_g_wb_6378.set(p_6558, c_6556[0]);;
            l_g_wb_6378.set((p_6558 + 1), c_6556[1]);;
            l_g_wb_6378.set((p_6558 + 2), c_6556[2]);;
        } else {
            if (a_6557 > 0) {
                { let t0 = p_6558; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6556[0] - l_g_wb_6378.get(p_6558)) * (a_6557 as f64))); l_g_wb_6378.set(t0, t2);  };
                { let t3 = (p_6558 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6556[1] - l_g_wb_6378.get((p_6558 + 1))) * (a_6557 as f64))); l_g_wb_6378.set(t3, t5);  };
                { let t6 = (p_6558 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6556[2] - l_g_wb_6378.get((p_6558 + 2))) * (a_6557 as f64))); l_g_wb_6378.set(t6, t8);  };
            }
        }
    }

    fn f_jet_975(&self) {
        let mut p_6798: f64 = f64::NAN;
        let mut x_6799: i64 = 0;
        let mut y_6800: i64 = 0;
        let mut i_6801: f64 = f64::NAN;
        let mut a_6802: f64 = f64::NAN;
        let mut c_6803: Arr<f64> = <Arr<f64>>::u();
        let mut age_6804: f64 = f64::NAN;
        let mut X_6805: f64 = f64::NAN;
        p_6798 = self.g_S_6403.r().d[20].get();
        X_6805 = (-16.0 + (p_6798 * 11.0));
        if ((p_6798 > 26.0) || (self.g_S_6403.r().d[21].get() < 0.02)) {
            return;
        }
        c_6803 = self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
        i_6801 = m::min(X_6805, ((128 + 12) as f64));;
        'l1: while (i_6801 > -16.0) {
            'c1: {
                age_6804 = ((X_6805 - i_6801) / 11.0);;
                if (age_6804 < 0.4) {
                    break 'c1;
                }
                y_6800 = (36 - 6);;
                a_6802 = ((self.g_S_6403.r().d[21].get() * self.f_clamp_936_0((1.15 - (age_6804 / 13.0)), 0, 1)) * (if (p_6798 > 20.0) { ((26.0 - p_6798) / 6.0) } else { 1.0 }));;
                x_6799 = i64f(m::round((i_6801 - (age_6804 * 0.4))));;
                self.f_wp_947_3(x_6799, y_6800, &c_6803, (a_6802 * 0.95));
                if (age_6804 > 3.0) {
                    self.f_wp_947_3(x_6799, (y_6800 - 1), &c_6803, ((a_6802 * 0.5) * self.f_n1_942((i_6801 / 7.0), 4)));
                }
            }
            i_6801 = i_6801 - 1.0;
        }
        if ((X_6805 < ((128 + 8) as f64)) && (self.g_S_6403.r().d[21].get() > 0.5)) {
            self.f_spr_974(&self.g_FAR_6465, i64f(m::round(X_6805)), (36 - 8), 0.12);
            if (self.g_NLIT_6427.get() > 0.3) {
                self.f_wp_947_4((i64f(m::round(X_6805)) + 3), (36 - 6), [255.0, 90.0, 80.0], 1);
            }
        }
    }

    fn f_roof_968(&self) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut y_6716: i64 = 0;
        let mut x_6717: i64 = 0;
        let mut q_6718: i64 = 0;
        let mut off_6719: f64 = f64::NAN;
        let mut i_6720: i64 = 0;
        let mut v_6721: f64 = f64::NAN;
        let mut a_6722: f64 = f64::NAN;
        let mut c1_6723: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6724: Arr<f64> = <Arr<f64>>::u();
        let mut z_6725: f64 = f64::NAN;
        let mut row_6726: i64 = 0;
        let mut k_6727: f64 = f64::NAN;
        let mut p_6728: i64 = 0;
        let mut c_6729: Arr<f64> = <Arr<f64>>::u();
        a_6722 = self.g_ROOF_6426.get();
        c1_6723 = self.f_mix_940(&self.g_SK_6409.r().get(0), &self.g_CT_6410.r().get(3), 0.55);
        c2_6724 = self.f_mix_940(&self.g_SK_6409.r().get(0), &self.g_CT_6410.r().get(1), 0.34);
        if (a_6722 < 0.02) {
            return;
        }
        y_6716 = 0;;
        'l1: while (y_6716 < (36 - 3)) {
            q_6718 = (36 - y_6716);;
            off_6719 = (((self.g_S_6403.r().d[1].get() * (q_6718 as f64)) / 170.0) * 1.0);;
            i_6720 = i64f(m::floor(off_6719));;
            row_6726 = (y_6716 * 512);;
            z_6725 = (a_6722 * self.f_clamp_936_0((((q_6718 - 3) as f64) / 9.0), 0, 1));;
            x_6717 = 0;;
            'l2: while (x_6717 < 128) {
                'c2: {
                    v_6721 = self.g_RT_6455.r().get((row_6726 + (i32i((x_6717 + i_6720)) & i32i(511))));;
                    if ((v_6721 > 0.44) && (v_6721 < 0.6)) {
                        break 'c2;
                    }
                    c_6729 = (if (v_6721 < 0.44) { c1_6723.clone() } else { c2_6724.clone() });;
                    k_6727 = (z_6725 * (if ((v_6721 < 0.36) || (v_6721 > 0.68)) { 0.8 } else { 0.42 }));;
                    p_6728 = (((y_6716 * 128) + x_6717) * 3);;
                    { let t0 = p_6728; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 + ((c_6729.get(0) - l_g_wb_6378.get(p_6728)) * k_6727)); l_g_wb_6378.set(t0, t2);  };
                    { let t3 = (p_6728 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 + ((c_6729.get(1) - l_g_wb_6378.get((p_6728 + 1))) * k_6727)); l_g_wb_6378.set(t3, t5);  };
                    { let t6 = (p_6728 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 + ((c_6729.get(2) - l_g_wb_6378.get((p_6728 + 2))) * k_6727)); l_g_wb_6378.set(t6, t8);  };
                }
                x_6717 = x_6717 + 1;
            }
            y_6716 = y_6716 + 1;
        }
    }

    fn f_mass_978(&self, a_6823: f64) {
        let mut x_6824: i64 = 0;
        let mut y_6825: i64 = 0;
        let mut b_6826: f64 = f64::NAN;
        let mut d_6827: f64 = f64::NAN;
        let mut v_6828: f64 = f64::NAN;
        let mut c1_6829: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6830: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6831: Arr<f64> = <Arr<f64>>::u();
        let mut up_6832: f64 = f64::NAN;
        let mut o_6833: f64 = f64::NAN;
        c1_6829 = self.f_mix_940(&self.g_SK_6409.r().get(0), &self.g_CT_6410.r().get(3), 0.6);
        c2_6830 = self.f_mix_940(&self.g_CT_6410.r().get(3), &self.g_CT_6410.r().get(2), 0.55);
        c3_6831 = self.f_mix_940(&self.g_CT_6410.r().get(2), &self.g_CT_6410.r().get(1), 0.35);
        up_6832 = ((1.0 - self.f_sm_939(a_6823)) * 40.0);
        o_6833 = (self.g_S_6403.r().d[1].get() * 0.22);
        if (a_6823 < 0.02) {
            return;
        }
        x_6824 = 0;;
        'l1: while (x_6824 < 128) {
            b_6826 = ((((((36 - 6) as f64) - up_6832) - (7.0 * self.f_sm_939((((x_6824 - 50) as f64) / 60.0)))) + (5.0 * (self.f_n1_942((((x_6824 as f64) + o_6833) / 17.0), 51) - 0.5))) + (4.0 * (self.f_n1_942((((x_6824 as f64) + o_6833) / 6.0), 52) - 0.5)));;
            y_6825 = 0;;
            'l2: while ((y_6825 as f64) < b_6826) {
                d_6827 = (b_6826 - (y_6825 as f64));;
                v_6828 = (self.f_pn_943(self.f_wrap_941_0((((x_6824 as f64) + o_6833) / 21.0), 64), (((y_6825 as f64) / 5.0) + 4.0), 64, 53) + (if (d_6827 < 4.0) { (0.2 - (d_6827 * 0.04)) } else { 0.0 }));;
                self.f_wp_947_2(x_6824, y_6825, &(if (v_6828 > 0.66) { c3_6831.clone() } else { (if (v_6828 > 0.46) { c2_6830.clone() } else { c1_6829.clone() }) }), 1);
                y_6825 = y_6825 + 1;
            }
            x_6824 = x_6824 + 1;
        }
    }

    fn f_rainbow_980(&self) {
        let mut a_6840: f64 = f64::NAN;
        let mut x_6841: i64 = 0;
        let mut y_6842: i64 = 0;
        let mut d_6843: f64 = f64::NAN;
        let mut i_6844: i64 = 0;
        let mut B_6845: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        a_6840 = self.g_S_6403.r().d[24].get();
        B_6845 = Arr::<[f64; 3]>::of(vec![[250.0, 90.0, 90.0], [255.0, 176.0, 80.0], [255.0, 240.0, 120.0], [110.0, 220.0, 140.0], [90.0, 170.0, 250.0], [170.0, 120.0, 240.0]]);
        if (a_6840 < 0.02) {
            return;
        }
        y_6842 = 0;;
        'l1: while (y_6842 < (36 + 8)) {
            x_6841 = 60;;
            'l2: while (x_6841 < 128) {
                d_6843 = m::sqrt(((((x_6841 as f64) - 87.5) * ((x_6841 as f64) - 87.5)) + ((((y_6842 - 36) - 16) * ((y_6842 - 36) - 16)) as f64)));;
                i_6844 = i64f(m::floor((37.0 - d_6843)));;
                if ((i_6844 >= 0) && (i_6844 < 6)) {
                    self.f_wp_947_0(x_6841, y_6842, B_6845.get(i_6844), (a_6840 * 0.42));
                }
                x_6841 = x_6841 + 1;
            }
            y_6842 = y_6842 + 1;
        }
    }

    fn f_curtains_979(&self, a_6834: f64) {
        let mut i_6835: i64 = 0;
        let mut x_6836: i64 = 0;
        let mut y_6837: i64 = 0;
        let mut X_6838: f64 = f64::NAN;
        let mut c_6839: Arr<f64> = <Arr<f64>>::u();
        if (a_6834 < 0.03) {
            return;
        }
        c_6839 = self.f_mix_940(&self.g_SK_6409.r().get(1), &self.g_CT_6410.r().get(3), 0.5);;
        i_6835 = 0;;
        'l1: while (i_6835 < 3) {
            X_6838 = (self.f_wrap_941_0(((((i_6835 * 97) + 40) as f64) - (self.g_S_6403.r().d[1].get() * 0.1)), 290) - 60.0);;
            y_6837 = (36 - 14);;
            'l2: while (y_6837 < (36 + 5)) {
                x_6836 = 0;;
                'l3: while (x_6836 < (24 + (i_6835 * 7))) {
                    self.f_wp_947_3(i64f(m::round(((X_6838 + (x_6836 as f64)) - (((y_6837 - 36) as f64) * 0.5)))), y_6837, &c_6839, (((a_6834 * 0.4) * m::min(m::min(1.0, ((x_6836 as f64) / 5.0)), ((((24 + (i_6835 * 7)) - x_6836) as f64) / 5.0))) * (0.75 + (0.25 * self.f_hsh_938_1((x_6836 + (i_6835 * 9)))))));
                    x_6836 = x_6836 + 1;
                }
                y_6837 = y_6837 + 1;
            }
            i_6835 = i_6835 + 1;
        }
    }

    fn f_company_976(&self) {
        let mut x_6806: i64 = 0;
        let mut y_6807: i64 = 0;
        let mut a_6808: i64 = 0;
        let mut a_2_9913: f64 = f64::NAN;
        if (self.g_S_6403.r().d[22].get() > 150.0) {
            return;
        }
        x_6806 = i64f(m::round(self.g_S_6403.r().d[22].get()));
        y_6807 = ((36 - 13) + i64f(m::round((1.4 * m::sin((self.g_t_6404.get() * 0.31))))));
        self.f_spr_974(&self.g_CO_6466, x_6806, y_6807, 0.1);
        if (self.g_NLIT_6427.get() > 0.3) {
            a_6808 = 6;;
            'l1: while (a_6808 < 20) {
                self.f_wp_947_0((x_6806 + a_6808), (y_6807 + 4), [255.0, 220.0, 140.0], self.g_NLIT_6427.get());
                a_6808 = (a_6808 + 2);;
            }
            self.f_wp_947_4((x_6806 + 5), (y_6807 + 9), [255.0, 80.0, 80.0], 1);
            a_2_9913 = m::pow(m::max(0.0, m::sin(((self.g_t_6404.get() * 1.9) + 2.0))), 10.0);;
            self.f_wglow_949((x_6806 + 1), y_6807, 5, [255.0, 255.0, 255.0], (a_2_9913 * 0.8));
        }
    }

    fn f_land_969(&self) {
        let l_g_LUT_6430 = self.g_LUT_6430.sl();
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let l_g_WM_6379 = self.g_WM_6379.sl();
        let mut i_6730: i64 = 0;
        let mut e_6731: R<S13> = <R<S13>>::u();
        let mut s_6732: f64 = f64::NAN;
        let mut y0_6733: i64 = 0;
        let mut y1_6734: i64 = 0;
        let mut n_6735: f64 = f64::NAN;
        let mut x_6737: i64 = 0;
        let mut idx_6738: f64 = f64::NAN;
        let mut h_6739: i64 = 0;
        let mut m_6740: i64 = 0;
        let mut top_6741: i64 = 0;
        let mut k_6742: i64 = 0;
        let mut p_6743: i64 = 0;
        let mut y_6744: i64 = 0;
        let mut r_6745: f64 = f64::NAN;
        let mut g_6746: f64 = f64::NAN;
        let mut b_6747: f64 = f64::NAN;
        let mut lk_6748: i64 = 0;
        let mut wt_6749: i64 = 0;
        let mut hi_6750: f64 = f64::NAN;
        let mut m0_6751: i64 = 0;
        let mut HS_6752: f64 = f64::NAN;
        HS_6752 = (0.25 * self.f_clamp_936_0((self.g_HL_6414.get() / 96.0), 0, 1));
        let _ = self.g_WM_6379.fill(0.0, f64::NAN, f64::NAN);
        i_6730 = 0;;
        'l1: while (i_6730 < self.g_LS_6389.r().len()) {
            'c1: {
                e_6731 = self.g_LS_6389.r().get(i_6730);;
                s_6732 = e_6731.s_.get();;
                y0_6733 = i64f(m::floor((36.0 + (self.g_HL_6414.get() * s_6732))));;
                if (y0_6733 >= 90) {
                    break 'l1;
                }
                y1_6734 = (if ((i_6730 + 1) < self.g_LS_6389.r().len()) { i64f(m::floor((36.0 + (self.g_HL_6414.get() * self.g_LS_6389.r().at((i_6730 + 1)).s_.get())))) } else { 90 });;
                if (y1_6734 > 90) {
                    y1_6734 = 90;;
                }
                if ((y1_6734 == y0_6733) && !tr(e_6731.hi_.get())) {
                    break 'c1;
                }
                n_6735 = e_6731.n_.get();;
                idx_6738 = ((i64f(m::floor((self.f_wrap_941_0(self.g_S_6403.r().d[1].get(), 5000) * s_6732))) as f64) % n_6735);;
                k_6742 = (self.f_clamp_936_3(i64f(m::floor(((m::pow((((y0_6733 - 36) as f64) / 42.0), 0.62) * ((12 - 1) as f64)) + 0.5))), 0, (12 - 1)) * 26);;
                m0_6751 = (-1);;
                hi_6750 = e_6731.hi_.get();;
                x_6737 = 0;;
                'l2: while (x_6737 < 128) {
                    m_6740 = e_6731.m_.r().getif(idx_6738);;
                    h_6739 = (if tr(hi_6750) { e_6731.h_.r().getif(idx_6738) } else { 0 });;
                    if ({ idx_6738 = idx_6738 + 1.0; idx_6738 } >= n_6735) {
                        idx_6738 = 0.0;;
                    }
                    if (m_6740 != m0_6751) {
                        lk_6748 = ((k_6742 + m_6740) * 3);;
                        r_6745 = l_g_LUT_6430.get(lk_6748);;
                        g_6746 = l_g_LUT_6430.get((lk_6748 + 1));;
                        b_6747 = l_g_LUT_6430.get((lk_6748 + 2));;
                        wt_6749 = (if ((m_6740 >= 10) && (m_6740 <= 12)) { 1 } else { 0 });;
                        m0_6751 = m_6740;;
                    }
                    top_6741 = (if (h_6739 != 0) { i64f(m::floor(((y0_6733 as f64) - (((h_6739 as f64) * HS_6752) * s_6732)))) } else { y0_6733 });;
                    y_6744 = top_6741;; p_6743 = (((y_6744 * 128) + x_6737) * 3);;
                    'l3: while (y_6744 < y1_6734) {
                        l_g_wb_6378.set(p_6743, r_6745);;
                        l_g_wb_6378.set((p_6743 + 1), g_6746);;
                        l_g_wb_6378.set((p_6743 + 2), b_6747);;
                        l_g_WM_6379.seti(((y_6744 * 128) + x_6737), wt_6749);;
                        y_6744 = y_6744 + 1; p_6743 = (p_6743 + (128 * 3));;
                    }
                    x_6737 = x_6737 + 1;
                }
            }
            i_6730 = i_6730 + 1;
        }
    }

    fn f_shades_966(&self) {
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut a_6705: f64 = f64::NAN;
        let mut y_6706: i64 = 0;
        let mut x_6707: i64 = 0;
        let mut s_6708: f64 = f64::NAN;
        let mut e_6709: R<S15> = <R<S15>>::u();
        let mut i_6710: i64 = 0;
        let mut p_6711: i64 = 0;
        let mut T_6712: f64 = f64::NAN;
        let mut n_6713: f64 = f64::NAN;
        let mut i_2_9833: f64 = f64::NAN;
        a_6705 = ((((((self.g_w1_6406.r().get(1) + (0.8 * self.g_w1_6406.r().get(0))) + (0.7 * self.g_w1_6406.r().get(2))) + (0.7 * self.g_w1_6406.r().get(7))) + (0.6 * self.g_w1_6406.r().get(10))) * (self.g_D_6400.get() + ((0.5 * self.g_N_6402.get()) * self.g_MOON_6425.get()))) * 0.3);
        T_6712 = (0.8 - (0.62 * self.g_COV_6416.get()));
        if (a_6705 < 0.02) {
            return;
        }
        y_6706 = (36 + 5);;
        'l1: while (y_6706 < 90) {
            s_6708 = (((y_6706 - 36) as f64) / self.g_HL_6414.get());;
            i_6710 = 59.min(0.max((i64f(m::round((s_6708 * 56.0))) - 1)));;
            e_6709 = self.g_CS_6390.r().get(i_6710);;
            n_6713 = e_6709.n_.get();;
            i_2_9833 = ((i64f(m::floor((self.f_wrap_941_0((self.g_S_6403.r().d[1].get() + 240.0), 4000) * e_6709.s_.get()))) as f64) % n_6713);;
            x_6707 = 0;; p_6711 = ((y_6706 * 128) * 3);;
            'l2: while (x_6707 < 128) {
                if (e_6709.c_.r().getf(i_2_9833) > T_6712) {
                    { let t0 = p_6711; let t1 = l_g_wb_6378.get(t0); let t2 = (t1 * (1.0 - a_6705)); l_g_wb_6378.set(t0, t2);  };
                    { let t3 = (p_6711 + 1); let t4 = l_g_wb_6378.get(t3); let t5 = (t4 * (1.0 - (a_6705 * 0.85))); l_g_wb_6378.set(t3, t5);  };
                    { let t6 = (p_6711 + 2); let t7 = l_g_wb_6378.get(t6); let t8 = (t7 * (1.0 - (a_6705 * 0.6))); l_g_wb_6378.set(t6, t8);  };
                }
                if ({ i_2_9833 = i_2_9833 + 1.0; i_2_9833 } >= n_6713) {
                    i_2_9833 = 0.0;;
                }
                x_6707 = x_6707 + 1; p_6711 = (p_6711 + 3);;
            }
            y_6706 = y_6706 + 1;
        }
    }

    fn f_glitter_970(&self) {
        let l_g_WM_6379 = self.g_WM_6379.sl();
        let mut y_6753: i64 = 0;
        let mut x_6754: i64 = 0;
        let mut w_6755: f64 = f64::NAN;
        let mut q_6756: i64 = 0;
        let mut a_6757: f64 = f64::NAN;
        let mut i_6758: i64 = 0;
        let mut u_6759: f64 = f64::NAN;
        let mut x0_6760: i64 = 0;
        let mut a_2_9866: f64 = f64::NAN;
        let mut y_3_9868: i64 = 0;
        let mut q_3_9870: f64 = f64::NAN;
        let mut w_3_9872: i64 = 0;
        let mut i_3_9874: i64 = 0;
        let mut u_2_9875: i64 = 0;
        let mut u_4_9877: f64 = f64::NAN;
        let mut x_3_9880: i64 = 0;
        a_6757 = self.g_GA_6442.get();
        if (a_6757 > 0.03) {
            y_6753 = (36 + 1);;
            'l1: while (y_6753 < 90) {
                q_6756 = (y_6753 - 36);;
                w_6755 = (3.0 + ((q_6756 as f64) * 0.42));;
                i_6758 = 0;;
                'l2: while ((i_6758 as f64) < (2.0 + ((q_6756 as f64) / 9.0))) {
                    u_6759 = self.f_hsh_938_0((((y_6753 as f64) * 3.3) + ((i_6758 as f64) * 7.1)));;
                    x0_6760 = i64f(m::round(((self.g_GX_6441.get() + (((u_6759 - 0.5) * 2.0) * w_6755)) + (1.5 * m::sin(((self.g_t_6404.get() * (0.6 + u_6759)) + (y_6753 as f64)))))));;
                    u_2_9875 = (2 + i64f(m::floor((self.f_hsh_938_1((y_6753 + (i_6758 * 5))) * (2.0 + ((q_6756 as f64) * 0.14))))));;
                    x_6754 = x0_6760;;
                    'l3: while (x_6754 < (x0_6760 + u_2_9875)) {
                        if (((x_6754 >= 0) && (x_6754 < 128)) && (l_g_WM_6379.geti(((y_6753 * 128) + x_6754)) != 0)) {
                            self.f_wp_947_0(x_6754, y_6753, self.g_GC_6443.get(), (a_6757 * (0.55 + (0.4 * m::sin((((self.g_t_6404.get() * 1.1) + ((y_6753 as f64) * 2.1)) + (i_6758 as f64)))))));
                        }
                        x_6754 = x_6754 + 1;
                    }
                    i_6758 = i_6758 + 1;
                }
                y_6753 = y_6753 + 1;
            }
        }
        a_2_9866 = (self.g_w1_6406.r().getf(self.g_IX_6370.d[2].get()) + (0.8 * self.g_w1_6406.r().getf(self.g_IX_6370.d[11].get())));;
        if (a_2_9866 > 0.05) {
            i_3_9874 = 0;;
            'l4: while (i_3_9874 < 90) {
                'c4: {
                    q_3_9870 = (6.0 + (self.f_hsh_938_0(((i_3_9874 as f64) * 2.7)) * 44.0));;
                    y_3_9868 = (36 + i64f(m::floor(q_3_9870)));;
                    x_3_9880 = (i64f(m::round(self.f_wrap_941_0(((self.f_hsh_938_0(((i_3_9874 as f64) * 7.9)) * 150.0) - ((self.g_S_6403.r().d[1].get() * q_3_9870) / self.g_HL_6414.get())), 150))) - 10);;
                    u_4_9877 = m::sin(((self.g_t_6404.get() * 0.9) + ((i_3_9874 as f64) * 2.4)));;
                    if (u_4_9877 < 0.0) {
                        break 'c4;
                    }
                    w_3_9872 = 0;;
                    'l5: while ((w_3_9872 as f64) < (1.0 + (q_3_9870 / 13.0))) {
                        if ((((x_3_9880 + w_3_9872) >= 0) && ((x_3_9880 + w_3_9872) < 128)) && (l_g_WM_6379.geti((((y_3_9868 * 128) + x_3_9880) + w_3_9872)) != 0)) {
                            self.f_wp_947_3((x_3_9880 + w_3_9872), y_3_9868, &self.g_CT_6410.r().get(0), ((a_2_9866 * u_4_9877) * 0.85));
                        }
                        w_3_9872 = w_3_9872 + 1;
                    }
                }
                i_3_9874 = i_3_9874 + 1;
            }
        }
    }

    fn f_cloudH_972(&self, c_6788: f64, A_6789: f64) -> f64 {
        let mut e_6790: f64 = f64::NAN;
        let mut e_2_9906: f64 = f64::NAN;
        e_6790 = (c_6788 * 5.4);
        if (e_6790 > 1.0) {
            e_6790 = 1.0;;
        }
        e_2_9906 = (1.0 - e_6790);;
        return (A_6789 * ((0.7 - ((0.6 * e_2_9906) * e_2_9906)) + (0.3 * m::min(1.0, (c_6788 * 2.6)))));
    }

    fn f_deck_971(&self, i0_6761: i64, i1_6762: i64) {
        let l_g_CLT_6431 = self.g_CLT_6431.sl();
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let mut i_6763: i64 = 0;
        let mut e_6764: R<S15> = <R<S15>>::u();
        let mut s_6765: f64 = f64::NAN;
        let mut n_6766: f64 = f64::NAN;
        let mut off_6767: f64 = f64::NAN;
        let mut x_6768: i64 = 0;
        let mut f_6769: f64 = f64::NAN;
        let mut a_6770: i64 = 0;
        let mut c_6771: f64 = f64::NAN;
        let mut st_6772: Ta<f32> = <Ta<f32>>::u();
        let mut h_6773: f64 = f64::NAN;
        let mut hp_6774: f64 = f64::NAN;
        let mut T_6775: f64 = f64::NAN;
        let mut y0_6776: i64 = 0;
        let mut yb_6777: f64 = f64::NAN;
        let mut top_6778: i64 = 0;
        let mut y_6779: i64 = 0;
        let mut p_6780: i64 = 0;
        let mut tn_6781: f64 = f64::NAN;
        let mut k_6782: i64 = 0;
        let mut q_6783: f64 = f64::NAN;
        let mut A_6784: f64 = f64::NAN;
        let mut sl_6785: f64 = f64::NAN;
        let mut d0_6786: i64 = 0;
        let mut w_6787: f64 = f64::NAN;
        let mut a_2_9888: f64 = f64::NAN;
        let mut c_2_9891: f64 = f64::NAN;
        let mut tn_2_9903: i64 = 0;
        T_6775 = (0.8 - (0.62 * self.g_COV_6416.get()));
        A_6784 = self.g_CAH_6417.get();
        if (self.g_COV_6416.get() < 0.03) {
            return;
        }
        i_6763 = i0_6761;;
        'l1: while (i_6763 < i1_6762) {
            e_6764 = self.g_CS_6390.r().get(i_6763);;
            s_6765 = e_6764.s_.get();;
            yb_6777 = (36.0 + (self.g_KC_6415.get() * s_6765));;
            y0_6776 = i64f(m::floor((36.0 + (self.g_KC_6415.get() * (s_6765 + (1.0 / 56.0))))));;
            if (yb_6777 > (90.0 + (A_6784 * s_6765))) {
                break 'l1;
            }
            n_6766 = e_6764.n_.get();;
            st_6772 = e_6764.c_.get();;
            off_6767 = ((self.f_wrap_941_0((self.g_S_6403.r().d[1].get() + 300.0), 4000) * s_6765) + 128.0);;
            a_6770 = i64f(m::floor(off_6767));;
            f_6769 = (off_6767 - (a_6770 as f64));;
            a_2_9888 = ((a_6770 as f64) % n_6766);;
            c_6771 = ((st_6772.getf(a_2_9888) + ((st_6772.getf((a_2_9888 + 1.0)) - st_6772.getf(a_2_9888)) * f_6769)) - T_6775);;
            hp_6774 = (if (c_6771 > 0.0) { self.f_cloudH_972(c_6771, A_6784) } else { 0.0 });;
            w_6787 = m::max(2.0, (9.0 * s_6765));;
            x_6768 = (128 - 1);;
            'l2: while (x_6768 >= 0) {
                'c2: {
                    if ({ a_2_9888 = a_2_9888 - 1.0; a_2_9888 } < 0.0) {
                        a_2_9888 = (n_6766 - 1.0);;
                    }
                    c_2_9891 = ((st_6772.getf(a_2_9888) + ((st_6772.getf((a_2_9888 + 1.0)) - st_6772.getf(a_2_9888)) * f_6769)) - T_6775);;
                    if (c_2_9891 <= 0.0) {
                        hp_6774 = 0.0;;
                        break 'c2;
                    }
                    h_6773 = self.f_cloudH_972(c_2_9891, A_6784);;
                    sl_6785 = ((h_6773 - hp_6774) * s_6765);;
                    hp_6774 = h_6773;;
                    q_6783 = ((2.9 - ((1.9 * h_6773) / A_6784)) - self.f_clamp_936_1((sl_6785 * 5.0), (-1.7), 1.6));;
                    top_6778 = i64f(m::round((yb_6777 - (h_6773 * s_6765))));;
                    if (top_6778 < 0) {
                        top_6778 = 0;;
                    }
                    if (y0_6776 > 90) {
                        y0_6776 = 90;;
                    }
                    y_6779 = top_6778;; p_6780 = (((y_6779 * 128) + x_6768) * 3);; d0_6786 = 0;;
                    'l3: while (y_6779 < y0_6776) {
                        tn_6781 = (q_6783 + ((d0_6786 as f64) / w_6787));;
                        tn_2_9903 = (if (tn_6781 < 0.0) { 0 } else { (if (tn_6781 > 5.0) { 5 } else { (i32f(tn_6781) | i32i(0)) }) });;
                        k_6782 = (((i_6763 * 6) + tn_2_9903) * 3);;
                        l_g_wb_6378.set(p_6780, l_g_CLT_6431.get(k_6782));;
                        l_g_wb_6378.set((p_6780 + 1), l_g_CLT_6431.get((k_6782 + 1)));;
                        l_g_wb_6378.set((p_6780 + 2), l_g_CLT_6431.get((k_6782 + 2)));;
                        y_6779 = y_6779 + 1; p_6780 = (p_6780 + (128 * 3));; d0_6786 = d0_6786 + 1;
                    }
                }
                x_6768 = x_6768 - 1;
            }
            i_6763 = i_6763 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S17>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8453: f64 = f64::NAN;
        let mut u_4_8455: f64 = f64::NAN;
        let mut n_2_8457: i64 = 0;
        let mut n_3_8458: i64 = 0;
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
                n_2_8457 = 0;;
                'l3: while (n_2_8457 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8457), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8457) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8457) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8457) * hw_3877.get(2))));;
                    n_2_8457 = n_2_8457 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8453 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8453)) + (self.f_lum_601(&b_3886) * u_2_8453)));;
                    n_3_8458 = 0;;
                    'l4: while (n_3_8458 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8458) * (1.0 - u_2_8453)) + (b_3886.get(n_3_8458) * u_2_8453)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8458); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8458))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8458 = n_3_8458 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8455 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8455)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8455)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_8455)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S17>, hw_3843: &Arr<f64>) {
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
        let mut q_2_8440: f64 = f64::NAN;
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
        hu_3872 = hw_3843.get(1);
        hd_3873 = (hw_3843.get(0) + hw_3843.get(2));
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
                    q_2_8440 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8440) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8440 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8440 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8440 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8440) * a_3862) + (H_3849.getf((q_2_8440 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8440 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8440 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8440) * a_3862) + (U_3850.getf((q_2_8440 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8440 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8440 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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

    fn f_rain_604(&self, f_3891: &R<S17>, buf_3892: &Ta<f32>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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
                            { let t0 = j_3905; let t1 = buf_3892.getf(t0); let t2 = (t1 + ((c_3912.get(6) - buf_3892.getf(j_3905)) * a_3903)); buf_3892.setf(t0, t2);  };
                            { let t3 = (j_3905 + 1.0); let t4 = buf_3892.getf(t3); let t5 = (t4 + ((c_3912.get(7) - buf_3892.getf((j_3905 + 1.0))) * a_3903)); buf_3892.setf(t3, t5);  };
                            { let t6 = (j_3905 + 2.0); let t7 = buf_3892.getf(t6); let t8 = (t7 + ((c_3912.get(8) - buf_3892.getf((j_3905 + 2.0))) * a_3903)); buf_3892.setf(t6, t8);  };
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
        let mut lean_2_8476: f64 = f64::NAN;
        let mut run_2_8477: i64 = 0;
        let mut x_3_8479: i64 = 0;
        let mut k_3_8481: i64 = 0;
        let mut k_4_8482: f64 = f64::NAN;
        let mut k_5_8483: i64 = 0;
        let mut k_6_8484: i64 = 0;
        let mut k_7_8485: i64 = 0;
        let mut y0_3_8487: f64 = f64::NAN;
        let mut g_3_8489: f64 = f64::NAN;
        let mut n_3_8491: f64 = f64::NAN;
        let mut y_3_8494: f64 = f64::NAN;
        let mut y_4_8495: i64 = 0;
        let mut v_3_8497: f64 = f64::NAN;
        let mut v_4_8498: f64 = f64::NAN;
        let mut xx_2_8499: f64 = f64::NAN;
        let mut d_2_8500: i64 = 0;
        let mut i_3_8502: i64 = 0;
        let mut bn_3_8504: i64 = 0;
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
        x_3_8479 = best_3939;;
        k_3_8481 = (x_3_8479 - X_3915);;
        y0_3_8487 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8481) as f64));;
        g_3_8489 = self.f_gnd_603_0(&f_3914, x_3_8479);;
        f_3914.bx_.set((x_3_8479 as f64));;
        f_3914.by_.set(y0_3_8487);;
        n_3_8491 = (g_3_8489 - y0_3_8487);;
        lean_2_8476 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8497 = 0.0;;
        run_2_8477 = 0;;
        xx_3941 = (x_3_8479 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8494 = (y0_3_8487 - 3.0);;
        'l3: while (y_3_8494 < g_3_8489) {
            if ({ let o_ = run_2_8477; run_2_8477 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8479 as f64))) > (3.0 + (n_3_8491 * 0.2))) { (if (xx_3941 > (x_3_8479 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8482 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8497 = (((d_3928 as f64) * (if (k_4_8482 < 0.3) { 0.2 } else { (if (k_4_8482 < 0.65) { 0.5 } else { (if (k_4_8482 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8476);;
                run_2_8477 = (if ((v_3_8497 * v_3_8497) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8497), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8483 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8494, (if (y_3_8494 < y0_3_8487) { (0.35 + (0.2 * ((y_3_8494 - y0_3_8487) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8483 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8483 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8483) {
                    self.f_put_606(bn_3932, y_3_8494, (if (y_3_8494 < y0_3_8487) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8483 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8494, v_3_8497]);
            y_3_8494 = y_3_8494 + 1.0;
        }
        bn_3_8504 = (if (n_3_8491 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8502 = 0;;
        'l5: while (i_3_8502 < bn_3_8504) {
            'c5: {
                k_6_8484 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8502 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8504 as f64))) * n_3_8491))));;
                if (k_6_8484 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8484)[0];;
                by_3934 = S_3937.at(k_6_8484)[1];;
                d_2_8500 = (if ((i_3_8502 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8500 = (-d_2_8500);;
                }
                len_3935 = m::min(((g_3_8489 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8491)))) as f64));;
                v_4_8498 = ((d_2_8500 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8499 = (bx_3933 + (d_2_8500 as f64));;
                y_4_8495 = 1;;
                'l6: while ((y_4_8495 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8499)), (by_3934 + (y_4_8495 as f64)), (0.72 - ((0.5 * (y_4_8495 as f64)) / len_3935)), &f_3914);
                    k_7_8485 = i64f(m::round(xx_2_8499));;
                    xx_2_8499 = (xx_2_8499 + (v_4_8498 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8499)) - k_7_8485)).abs() > 1) && ((y_4_8495 as f64) < len_3935)) {
                        self.f_put_606((k_7_8485 + d_2_8500), (by_3934 + (y_4_8495 as f64)), (0.66 - ((0.5 * (y_4_8495 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8495 = y_4_8495 + 1;
                }
            }
            i_3_8502 = i_3_8502 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S17>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<f32>) {
        let mut j_7129: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7129 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7129; let t1 = buf_3949.getf(t0); let t2 = (t1 + ((r_3970 - buf_3949.getf(j_7129)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7129 + 1.0); let t4 = buf_3949.getf(t3); let t5 = (t4 + ((g_3971 - buf_3949.getf((j_7129 + 1.0))) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7129 + 2.0); let t7 = buf_3949.getf(t6); let t8 = (t7 + ((bl_3972 - buf_3949.getf((j_7129 + 2.0))) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S17>, buf_3949: &Ta<f32>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_8512: f64 = f64::NAN;
        b_3961 = f_3948.bolt_.get();
        core_3962 = m::min(1.0, (b_3961 * 1.25));
        hr_3963 = (210.0 + (45.0 * hw_3953.get(1)));
        hg_3964 = 200;
        hb_3965 = (255.0 - (40.0 * hw_3953.get(1)));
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
                    q_2_8512 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8512)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8512)), (hb_3965 + ((246.0 - hb_3965) * q_2_8512)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S17>, buf_3975: &Ta<f32>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_8514: f64 = f64::NAN;
        let mut R_2_8515: f64 = f64::NAN;
        let mut x_3_8518: f64 = f64::NAN;
        let mut x_4_8519: f64 = f64::NAN;
        let mut v_3_8521: f64 = f64::NAN;
        let mut v_4_8522: f64 = f64::NAN;
        let mut v_5_8523: f64 = f64::NAN;
        let mut v_6_8524: f64 = f64::NAN;
        let mut v_7_8525: f64 = f64::NAN;
        let mut v_8_8526: f64 = f64::NAN;
        let mut y_3_8528: f64 = f64::NAN;
        let mut y_4_8529: f64 = f64::NAN;
        let mut E_2_8531: R<S23> = <R<S23>>::u();
        let mut q_2_8532: f64 = f64::NAN;
        let mut p_3_8534: f64 = f64::NAN;
        let mut j_3_8537: f64 = f64::NAN;
        let mut i_3_8541: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3974, &hw_3978, &sky_3979, &tones_3980);
        self.f_boil_600(&f_3974, &hw_3978);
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
            R_2_8515 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8521 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8515);;
                if (v_3_8521 > 0.0) {
                    v_3_8521 = (v_3_8521 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8521) * v_3_8521)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8528 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8528 < h_3985) && ((y_3_8528 + Y_3987) < f_3974.y1_.get())) && ((y_3_8528 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8528 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8518 = xa_4000;;
            'l4: while (x_3_8518 < xb_4001) {
                'c4: {
                    e_2_8514 = 0.0;;
                    if ((x_3_8518 < 0.0) || (x_3_8518 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8518 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8518 < 0.0) { (((y_3_8528 * L_4006) - 1.0) - x_3_8518) } else { (((y_3_8528 * M_4007) + x_3_8518) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8514 = E_4005.m_.r().getf((if (x_3_8518 < 0.0) { (-1.0 - x_3_8518) } else { (x_3_8518 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8528 * w_3984) + x_3_8518);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8518 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8518));;
                            } else {
                                if (x_3_8518 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8518 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8528 + Y_3987) * bw_3976) + x_3_8518) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8522 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8514 != 0.0) {
                        v_4_8522 = (v_4_8522 + ((E_4005.v_.r().getf(q_3997) - v_4_8522) * e_2_8514));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8518 + 50.0)) * m_3982.gy_.r().getf(y_3_8528));;
                        v_4_8522 = (v_4_8522 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8522))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8523 = ((((i64f(m::floor(((v_4_8522 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8523 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8523 = 7.99;;
                        }
                        k_3996 = (v_5_8523 - ((i32f(v_5_8523) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8523) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8522) | i32i(0));;
                        v_4_8522 = (v_4_8522 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8522 } else { (if (v_4_8522 > 0.68) { ((v_4_8522 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8524 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8524 = (v_6_8524 + ((hz_4010.get(0) - v_6_8524) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getf(t0); let t2 = (t1 + ((v_6_8524 - buf_3975.getf(j_3995)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8525 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8525 = (v_7_8525 + ((hz_4010.get(1) - v_7_8525) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getf(t3); let t5 = (t4 + ((v_7_8525 - buf_3975.getf((j_3995 + 1.0))) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8526 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8526 = (v_8_8526 + ((hz_4010.get(2) - v_8_8526) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getf(t6); let t8 = (t7 + ((v_8_8526 - buf_3975.getf((j_3995 + 2.0))) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8518 = x_3_8518 + 1.0;
            }
            y_3_8528 = y_3_8528 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8529 = f_3974.y0_.get();;
            'l5: while (y_4_8529 < Y_3987) {
                x_4_8519 = f_3974.x0_.get();;
                'l6: while (x_4_8519 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8534 = (x_4_8519 - (X_3986 as f64));;
                        if ((p_3_8534 < (-L_4006)) || (p_3_8534 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8534 < 0.0) || (p_3_8534 >= w_3984)) {
                            E_2_8531 = m_3982.en_.r().get((if (p_3_8534 < 0.0) { 0 } else { 1 }));;
                            q_2_8532 = (if (p_3_8534 < 0.0) { (-1.0 - p_3_8534) } else { (p_3_8534 - w_3984) });;
                            if ((E_2_8531.k_.r().getf(q_2_8532) * m_3982.a_.r().get(E_2_8531.p_.r().getif(q_2_8532))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8534) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8537 = (((y_4_8529 * bw_3976) + x_4_8519) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8537 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8541 = (((Y_3987 * bw_3976) + x_4_8519) * 3.0);;
                        buf_3975.setf(j_3_8537, buf_3975.getf(i_3_8541));;
                        buf_3975.setf((j_3_8537 + 1.0), buf_3975.getf((i_3_8541 + 1.0)));;
                        buf_3975.setf((j_3_8537 + 2.0), buf_3975.getf((i_3_8541 + 2.0)));;
                    }
                    x_4_8519 = x_4_8519 + 1.0;
                }
                y_4_8529 = y_4_8529 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_front_973(&self) {
        self.g_SHW_6462.set(0, self.g_D_6400.get());;
        self.g_SHW_6462.set(1, self.g_U_6401.get());;
        self.g_SHW_6462.set(2, self.g_N_6402.get());;
        self.g_HX_6439.set(100);;
        self.f_draw_610(&self.g_S_6403.r().sfr_.get(), &self.g_wb_6378, 128.0, 90.0, &self.g_SHW_6462, &self.g_SK_6409.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
    }

    fn f_rags_977(&self, a_6809: f64, dark_6810: i64) {
        let mut i_6811: i64 = 0;
        let mut x_6812: f64 = f64::NAN;
        let mut y_6813: i64 = 0;
        let mut w_6814: f64 = f64::NAN;
        let mut h_6815: f64 = f64::NAN;
        let mut j_6816: f64 = f64::NAN;
        let mut k_6817: i64 = 0;
        let mut u_6818: f64 = f64::NAN;
        let mut c_6819: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6820: Arr<f64> = <Arr<f64>>::u();
        let mut v_6821: f64 = f64::NAN;
        let mut m_6822: i64 = 0;
        let mut u_2_9915: f64 = f64::NAN;
        let mut v_2_9917: i64 = 0;
        if (a_6809 < 0.03) {
            return;
        }
        c_6819 = (if (dark_6810 != 0) { self.f_mix_940(&self.g_CT_6410.r().get(2), &self.g_CT_6410.r().get(3), 0.5) } else { self.g_CT_6410.r().get(0) });;
        c2_6820 = (if (dark_6810 != 0) { self.g_CT_6410.r().get(2) } else { self.f_mix_940(&self.g_CT_6410.r().get(0), &self.g_CT_6410.r().get(1), 0.6) });;
        i_6811 = 0;;
        'l1: while (i_6811 < 7) {
            'c1: {
                u_6818 = self.f_hsh_938_0((((i_6811 as f64) * 3.1) + ((dark_6810 * 9) as f64)));;
                v_6821 = (0.5 + (0.9 * self.f_hsh_938_0(((i_6811 as f64) * 5.7))));;
                w_6814 = (34.0 + (40.0 * u_6818));;
                x_6812 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_6811 as f64) * 7.3)) * 300.0) - ((self.g_S_6403.r().d[2].get() * v_6821) * 3.2)), 290) - 90.0);;
                y_6813 = ((36 - 14) + i64f(m::floor((self.f_hsh_938_0((((i_6811 as f64) * 9.9) + (dark_6810 as f64))) * 30.0))));;
                if (dark_6810 != 0) {
                    y_6813 = (y_6813 - 3);;
                }
                h_6815 = (if (dark_6810 != 0) { (5.0 + (5.0 * u_6818)) } else { (2.0 + (2.6 * u_6818)) });;
                if (((i_6811 as f64) / 7.0) > (a_6809 * 1.2)) {
                    break 'c1;
                }
                k_6817 = 0;;
                'l2: while ((k_6817 as f64) < w_6814) {
                    'c2: {
                        if (((x_6812 + (k_6817 as f64)) < 0.0) || ((x_6812 + (k_6817 as f64)) >= 128.0)) {
                            break 'c2;
                        }
                        u_2_9915 = ((k_6817 as f64) / w_6814);;
                        j_6816 = ((h_6815 * m::pow(m::sin((std::f64::consts::PI * m::pow(u_2_9915, 0.62))), 0.8)) * (0.55 + (0.6 * self.f_n1_942((((k_6817 + (i_6811 * 40)) as f64) / 5.0), 9))));;
                        v_2_9917 = i64f(m::round((((y_6813 as f64) - ((k_6817 as f64) * 0.13)) + (1.6 * self.f_n1_942((((k_6817 as f64) / 11.0) + (i_6811 as f64)), 12)))));;
                        m_6822 = 0;
                        'l3: while ((m_6822 as f64) < j_6816) {
                            self.f_wp_947_3(i64f(m::round((x_6812 + (k_6817 as f64)))), (v_2_9917 + m_6822), &(if ((m_6822 as f64) < (j_6816 * 0.45)) { c2_6820.clone() } else { c_6819.clone() }), ((if (dark_6810 != 0) { 0.9 } else { 0.8 }) * m::min(1.0, (a_6809 * 1.6))));
                            m_6822 = m_6822 + 1;
                        }
                    }
                    k_6817 = k_6817 + 1;
                }
            }
            i_6811 = i_6811 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7218: i64 = 0;
        let mut y_2_7219: i64 = 0;
        let mut c_2_7220: Arr<f64> = <Arr<f64>>::u();
        x_2_7218 = x_367;;
        y_2_7219 = y_368;;
        if (((((x_2_7218 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7218 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7219 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7219 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7220 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7219 * 128) + x_2_7218) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7220.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7220.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7220.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7220.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7220.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7220.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_greyout_982(&self, front_6860: i64) {
        let mut a_6861: f64 = f64::NAN;
        let mut y_6862: i64 = 0;
        let mut x_6863: i64 = 0;
        let mut v_6864: f64 = f64::NAN;
        let mut q_6865: f64 = f64::NAN;
        let mut c1_6866: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6867: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6868: Arr<f64> = <Arr<f64>>::u();
        let mut o_6869: i64 = 0;
        let mut te_6870: f64 = f64::NAN;
        let mut u_6871: f64 = f64::NAN;
        let mut y_2_9944: i64 = 0;
        let mut x_3_9947: i64 = 0;
        let mut v_3_9949: f64 = f64::NAN;
        let mut q_3_9951: f64 = f64::NAN;
        a_6861 = self.g_w1_6406.r().getf(self.g_IX_6370.d[4].get());
        if (a_6861 < 0.02) {
            return;
        }
        c1_6866 = self.g_CT_6410.r().get(0);;
        c2_6867 = self.f_mix_940(&self.g_CT_6410.r().get(1), &self.g_CT_6410.r().get(0), 0.4);;
        c3_6868 = self.f_mix_940(&self.g_CT_6410.r().get(1), &self.g_CT_6410.r().get(2), 0.5);;
        u_6871 = self.f_wrap_941_0((self.g_t_6404.get() + 5.0), 21);;
        te_6870 = (self.f_sm_939((u_6871 / 3.0)) * self.f_sm_939(((11.0 - u_6871) / 3.0)));;
        if !(front_6860 != 0) {
            y_6862 = 0;;
            'l1: while (y_6862 < 90) {
                o_6869 = i64f(m::floor((self.g_t_6404.get() * (((9 + (if ((y_6862 % 36) > 18) { 5 } else { 0 })) + (if (y_6862 > 36) { 9 } else { 0 })) as f64))));;
                x_6863 = 0;;
                'l2: while (x_6863 < 128) {
                    v_6864 = self.g_RT_6455.r().get((((y_6862 % 36) * 512) + (i32i((x_6863 + o_6869)) & i32i(511))));;
                    q_6865 = 0.93;;
                    if (te_6870 > 0.0) {
                        q_6865 = (q_6865 - ((te_6870 * 0.88) * self.f_clamp_936_0((((1.5 - (m::abs((((((y_6862 - 36) - 20) as f64) + (4.0 * m::sin(((x_6863 as f64) / 17.0)))) + (9.0 * (v_6864 - 0.5)))) / 12.0)) - (m::abs((((x_6863 - 100) as f64) + (((y_6862 - 36) as f64) * 0.4))) / 46.0)) * 1.8), 0, 1)));;
                    }
                    self.f_wp_947_3(x_6863, y_6862, &(if (v_6864 > 0.62) { c1_6866.clone() } else { (if (v_6864 > 0.42) { c2_6867.clone() } else { c3_6868.clone() }) }), (q_6865 * self.f_sm_939(a_6861)));
                    x_6863 = x_6863 + 1;
                }
                y_6862 = y_6862 + 1;
            }
        } else {
            y_2_9944 = 0;;
            'l3: while (y_2_9944 < 64) {
                x_3_9947 = 0;;
                'l4: while (x_3_9947 < 128) {
                    v_3_9949 = self.g_RT_6455.r().get((((y_2_9944 % 36) * 512) + (i32i((x_3_9947 + i64f(m::floor((self.g_t_6404.get() * 34.0))))) & i32i(511))));;
                    q_3_9951 = (a_6861 * ((0.1 + (0.5 * self.f_sm_939((((x_3_9947 - 16) as f64) / 66.0)))) + (if (v_3_9949 > 0.6) { 0.1 } else { 0.0 })));;
                    if (x_3_9947 > 82) {
                        q_3_9951 = (q_3_9951 * self.f_clamp_936_0((1.0 - (((x_3_9947 - 82) as f64) / 8.0)), 0, 1));;
                    }
                    self.f_px_20_0(x_3_9947, y_2_9944, &c2_6867, q_3_9951);
                    x_3_9947 = x_3_9947 + 1;
                }
                y_2_9944 = y_2_9944 + 1;
            }
        }
    }

    fn f_plunge_981(&self, front_6846: i64) {
        let mut p_6847: f64 = f64::NAN;
        let mut x_6848: i64 = 0;
        let mut y_6849: i64 = 0;
        let mut a_6850: f64 = f64::NAN;
        let mut b_6851: f64 = f64::NAN;
        let mut v_6853: f64 = f64::NAN;
        let mut e_6854: f64 = f64::NAN;
        let mut c1_6855: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6856: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6857: Arr<f64> = <Arr<f64>>::u();
        let mut q_6858: f64 = f64::NAN;
        let mut o_6859: i64 = 0;
        let mut y_2_9936: i64 = 0;
        let mut e_3_9938: f64 = f64::NAN;
        let mut x_3_9940: i64 = 0;
        let mut v_3_9942: f64 = f64::NAN;
        p_6847 = self.g_S_6403.r().d[23].get();
        if ((p_6847 < 0.0) || (p_6847 > 7.0)) {
            return;
        }
        a_6850 = (150.0 - (p_6847 * 120.0));;
        b_6851 = (if (p_6847 > 4.2) { (150.0 - ((p_6847 - 4.2) * 110.0)) } else { 999.0 });;
        c1_6855 = self.g_CT_6410.r().get(0);;
        c2_6856 = self.f_mix_940(&self.g_CT_6410.r().get(1), &self.g_CT_6410.r().get(2), ((0.35 * self.g_U_6401.get()) + 0.1));;
        c3_6857 = self.f_mix_940(&self.f_mix_940(&self.g_CT_6410.r().get(1), &self.g_CT_6410.r().get(2), 0.7), &self.g_CT_6410.r().get(3), (0.6 * self.g_U_6401.get()));;
        o_6859 = i64f(m::floor((self.g_t_6404.get() * 46.0)));;
        if !(front_6846 != 0) {
            y_6849 = 0;;
            'l1: while (y_6849 < 90) {
                e_6854 = ((26.0 * (self.f_n1_942(((y_6849 as f64) / 9.0), 61) - 0.5)) + (12.0 * (self.f_n1_942(((y_6849 as f64) / 3.5), 62) - 0.5)));;
                x_6848 = 0.max(i64f(m::round((a_6850 + e_6854))));;
                'l2: while ((x_6848 < 128) && ((x_6848 as f64) < (b_6851 + e_6854))) {
                    v_6853 = self.g_RT_6455.r().get((((y_6849 % 36) * 512) + (i32i(((x_6848 + o_6859) + ((i32i(y_6849) >> (5 & 31)) * 90))) & i32i(511))));;
                    self.f_wp_947_2(x_6848, y_6849, &(if ((x_6848 as f64) < ((a_6850 + e_6854) + 3.0)) { self.g_CT_6410.r().get(0) } else { (if (v_6853 > 0.6) { c1_6855.clone() } else { (if (v_6853 > 0.42) { c2_6856.clone() } else { c3_6857.clone() }) }) }), 1);
                    x_6848 = x_6848 + 1;
                }
                y_6849 = y_6849 + 1;
            }
        } else {
            y_2_9936 = 0;;
            'l3: while (y_2_9936 < 64) {
                e_3_9938 = (26.0 * (self.f_n1_942((((y_2_9936 + 13) as f64) / 9.0), 61) - 0.5));;
                x_3_9940 = 0.max(i64f(m::round((a_6850 + e_3_9938))));;
                'l4: while ((x_3_9940 < 128) && ((x_3_9940 as f64) < (b_6851 + e_3_9938))) {
                    v_3_9942 = self.g_RT_6455.r().get((((y_2_9936 % 36) * 512) + (i32i((x_3_9940 + (o_6859 * 2))) & i32i(511))));;
                    q_6858 = (((0.12 + (0.38 * self.f_sm_939(((x_3_9940 as f64) / 80.0)))) + (if (v_3_9942 > 0.6) { 0.12 } else { 0.0 })) * (1.0 - (0.35 * self.g_U_6401.get())));;
                    self.f_px_20_0(x_3_9940, y_2_9936, &c2_6856, q_6858);
                    x_3_9940 = x_3_9940 + 1;
                }
                y_2_9936 = y_2_9936 + 1;
            }
        }
    }

    fn f_blit_950(&self) {
        let l_g_TL_6380 = self.g_TL_6380.sl();
        let l_g_wb_6378 = self.g_wb_6378.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6574: i64 = 0;
        let mut y_6575: i64 = 0;
        let mut p_6576: i64 = 0;
        let mut q_6577: i64 = 0;
        let mut d_6578: i64 = 0;
        x_6574 = 0;;
        'l1: while (x_6574 < 128) {
            d_6578 = (13 - l_g_TL_6380.geti(x_6574));;
            p_6576 = (x_6574 * 3);;
            q_6577 = (((d_6578 * 128) + x_6574) * 3);;
            y_6575 = 0;;
            'l2: while (y_6575 < 64) {
                l_g_fb_5.set(p_6576, (l_g_wb_6378.get(q_6577) + 0.5));;
                l_g_fb_5.set((p_6576 + 1), (l_g_wb_6378.get((q_6577 + 1)) + 0.5));;
                l_g_fb_5.set((p_6576 + 2), (l_g_wb_6378.get((q_6577 + 2)) + 0.5));;
                y_6575 = y_6575 + 1; p_6576 = (p_6576 + (128 * 3));; q_6577 = (q_6577 + (128 * 3));;
            }
            x_6574 = x_6574 + 1;
        }
    }

    fn f_pj_983_0(&self, x_6872: i64, d_6873: f64, h_6874: f64) -> [f64; 2] {
        let mut z_6875: f64 = f64::NAN;
        z_6875 = ((((-x_6872) as f64) * 0.7173560908995228) + (d_6873 * 0.6967067093471654));
        return [(62.0 + ((78.0 * (((x_6872 as f64) * 0.6967067093471654) + (d_6873 * 0.7173560908995228))) / z_6875)), (23.0 - ((78.0 * h_6874) / z_6875))];
    }

    fn f_teX_985(&self, d_6877: f64) -> f64 {
        return (if (d_6877 < 6.0) { ((-9.6) - (0.05 * (d_6877 - 1.0))) } else { ((-9.85) - (0.36 * (d_6877 - 6.0))) });
    }

    fn f_leX_984(&self, d_6876: f64) -> f64 {
        return ((-3.2) - (0.58 * (d_6876 - 1.0)));
    }

    fn f_upH_986(&self, d_6878: f64) -> f64 {
        let mut q_6879: f64 = f64::NAN;
        q_6879 = ((d_6878 - 1.0) / 15.0);
        return (((-1.95) + (0.085 * (d_6878 - 1.0))) + (((0.7 + self.g_S_6403.r().d[12].get()) * q_6879) * q_6879));
    }

    fn f_pj_983_1(&self, x_6872: f64, d_6873: f64, h_6874: f64) -> Arr<f64> {
        let mut z_6875: f64 = f64::NAN;
        z_6875 = (((-x_6872) * 0.7173560908995228) + (d_6873 * 0.6967067093471654));
        return Arr::<f64>::of(vec![(62.0 + ((78.0 * ((x_6872 * 0.6967067093471654) + (d_6873 * 0.7173560908995228))) / z_6875)), (23.0 - ((78.0 * h_6874) / z_6875))]);
    }

    fn f_wingLines_991(&self) {
        let mut v_6912: i64 = 0;
        let mut i_6913: i64 = 0;
        let mut d_6914: f64 = f64::NAN;
        let mut p_6915: Arr<f64> = <Arr<f64>>::u();
        let mut q_6916: Arr<f64> = <Arr<f64>>::u();
        let mut x_6917: i64 = 0;
        let mut a_6919: f64 = f64::NAN;
        let mut NS_6920: i64 = 0;
        NS_6920 = 12;
        { let t0 = self.g_S_6403.get(); let t1 = { let t2 = self.g_S_6403.r().d[32].get(); if tr(t2) { t2 } else { (self.f_pj_983_0((-5), 8.6, (((-1.95) + (0.085 * 7.6)) + (0.7 * m::sq((7.6 / 15.0))))))[1] } }; t0.d[32].set(t1); };
        v_6912 = 0;;
        'l1: while (v_6912 < 7) {
            let _ = self.g_WY_6490.at(v_6912).fill(((if (v_6912 != 0) { 99 } else { 99 }) as f64), f64::NAN, f64::NAN);
            let _ = self.g_WSX_6491.at(v_6912).fill(0.0, f64::NAN, f64::NAN);
            q_6916 = <Arr<f64>>::u();;
            i_6913 = 0;;
            'l2: while (i_6913 <= NS_6920) {
                d_6914 = (0.6 + (((16.0 - 0.6) * (i_6913 as f64)) / (NS_6920 as f64)));;
                p_6915 = self.f_pj_983_1(self.f_lerp_937(self.f_teX_985(d_6914), self.f_leX_984(d_6914), vg(&self.g_VL_6489, v_6912)), d_6914, ((self.f_upH_986(d_6914) + (if (v_6912 == 6) { (-0.06) } else { 0.0 })) - (if ((v_6912 == 5) || (v_6912 == 6)) { (0.1 * self.g_S_6403.r().d[16].get()) } else { 0.0 })));;
                let _ = p_6915.push(d_6914);
                if q_6916.clone().some() {
                    x_6917 = 0.max(i64f(m::ceil(q_6916.get(0))));;
                    'l3: while (((x_6917 as f64) <= p_6915.get(0)) && (x_6917 < 128)) {
                        a_6919 = (((x_6917 as f64) - q_6916.get(0)) / (p_6915.get(0) - q_6916.get(0)));;
                        { let t3 = self.g_WY_6490.get(v_6912); let t4 = x_6917; let t5 = self.f_lerp_937(q_6916.get(1), p_6915.get(1), a_6919); t3.set(t4, t5); };
                        { let t6 = self.g_WSX_6491.get(v_6912); let t7 = x_6917; let t8 = self.f_lerp_937(q_6916.get(2), p_6915.get(2), a_6919); t6.set(t7, t8); };
                        x_6917 = x_6917 + 1;
                    }
                }
                q_6916 = p_6915.clone();;
                i_6913 = i_6913 + 1;
            }
            if (v_6912 == 0) {
                self.g_S_6403.r().te0_.set(q_6916.clone());;
            } else {
                if (v_6912 == 1) {
                    self.g_S_6403.r().te1_.set(q_6916.clone());;
                } else {
                    if (v_6912 == 6) {
                        self.g_S_6403.r().te6_.set(q_6916.clone());;
                    }
                }
            }
            v_6912 = v_6912 + 1;
        }
    }

    fn f_TILTN_989(&self) -> f64 {
        return self.g_S_6403.r().d[14].get();
    }

    fn f_rect_23_0(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_0((x_380 + i_387), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7218: i64 = 0;
        let mut y_2_7219: i64 = 0;
        let mut c_2_7220: Arr<f64> = <Arr<f64>>::u();
        x_2_7218 = i64f(m::floor(x_367));;
        y_2_7219 = i64f(m::floor(y_368));;
        if (((((x_2_7218 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7218 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7219 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7219 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7220 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7219 * 128) + x_2_7218) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7220.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7220.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7220.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7220.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7220.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7220.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_engine_988(&self) {
        let mut i_6900: i64 = 0;
        let mut e_6901: [f64; 8] = <[f64; 8]>::u();
        let mut k_6902: f64 = f64::NAN;
        let mut c_6903: Arr<f64> = <Arr<f64>>::u();
        let mut dy_6904: i64 = 0;
        let mut a_6905: f64 = f64::NAN;
        let mut g_6906: f64 = f64::NAN;
        let mut L_6907: f64 = f64::NAN;
        let mut ic_6909: f64 = f64::NAN;
        let mut bx_6910: f64 = f64::NAN;
        let mut i_2_9971: i64 = 0;
        let mut i_3_9972: i64 = 0;
        let mut e_3_9974: [f64; 8] = <[f64; 8]>::u();
        let mut a_2_9976: f64 = f64::NAN;
        let mut a_4_9978: f64 = f64::NAN;
        let mut g_2_9980: f64 = f64::NAN;
        let mut g_4_9982: f64 = f64::NAN;
        dy_6904 = i64f(m::round((((self.f_pj_983_0((-5), 8.6, self.f_upH_986(8.6)))[1] - self.g_S_6403.r().d[32].get()) * 0.8)));
        ic_6909 = self.f_clamp_936_1(self.g_S_6403.r().d[8].get(), 0.0, 1.0);
        bx_6910 = ((-self.f_TILTN_989()) * 0.035);
        self.g_S_6403.r().d[33].set((dy_6904 as f64));;
        i_6900 = 0;;
        'l1: while (i_6900 < 9) {
            self.f_rect_23_0((55 + i_6900), ((33 + dy_6904) + i64f(m::floor(((i_6900 as f64) * 0.8)))), 10, 4, &self.f_R_960(&Arr::of(vec![60.0, 152.0, 168.0]), 0.35, 0.3), f64::NAN);
            i_6900 = i_6900 + 1;
        }
        i_2_9971 = 0;;
        'l2: while (i_2_9971 < self.g_EN_6480.r().len()) {
            e_6901 = self.g_EN_6480.r().get(i_2_9971);;
            k_6902 = e_6901[2];;
            if (k_6902 == 4.0) {
                a_6905 = (m::atan2(e_6901[5], e_6901[4]) - self.g_S_6403.r().d[19].get());;
                a_2_9976 = m::cos((a_6905 - (e_6901[6] * 1.6)));;
                c_6903 = self.f_R_960(&(if (a_2_9976 > 0.7) { Arr::of(vec![164.0, 180.0, 216.0]) } else { (if (a_2_9976 > 0.1) { Arr::of(vec![100.0, 116.0, 164.0]) } else { Arr::of(vec![76.0, 88.0, 136.0]) }) }), 0.6, 0.2);;
            } else {
                if (k_6902 == 5.0) {
                    c_6903 = self.f_R_960(&(if (e_6901[5] > 0.05) { Arr::of(vec![168.0, 184.0, 224.0]) } else { Arr::of(vec![132.0, 148.0, 196.0]) }), 0.8, 0.2);;
                } else {
                    if (k_6902 == 6.0) {
                        c_6903 = self.f_R_960(&(if (e_6901[4] < 0.0) { Arr::of(vec![184.0, 196.0, 220.0]) } else { Arr::of(vec![116.0, 132.0, 172.0]) }), (if (e_6901[5] < 0.0) { 0.7 } else { 0.3 }), 0.4);;
                    } else {
                        g_6906 = ((((0.36 + (0.62 * e_6901[5])) - (0.24 * e_6901[4])) + (0.34 * e_6901[3])) + (bx_6910 * e_6901[5]));;
                        L_6907 = self.f_clamp_936_1(((0.35 - (0.7 * e_6901[4])) + (0.2 * e_6901[5])), 0.0, 1.0);;
                        g_2_9980 = ((i64f(m::round((g_6906 * 5.0))) as f64) / 5.0);;
                        if (k_6902 == 1.0) {
                            c_6903 = self.f_R_960(&(if (g_2_9980 > 0.75) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![220.0, 228.0, 240.0]) }), (g_2_9980 + 0.12), L_6907);;
                        } else {
                            if (k_6902 == 2.0) {
                                c_6903 = self.f_R_960(&(if (self.g_N_6402.get() > 0.5) { (if (g_2_9980 > 0.75) { Arr::of(vec![255.0, 212.0, 152.0]) } else { (if (g_2_9980 > 0.5) { Arr::of(vec![255.0, 180.0, 104.0]) } else { (if (g_2_9980 > 0.25) { Arr::of(vec![244.0, 148.0, 108.0]) } else { Arr::of(vec![212.0, 124.0, 120.0]) }) }) }) } else { (if (g_2_9980 > 0.75) { Arr::of(vec![255.0, 216.0, 80.0]) } else { (if (g_2_9980 > 0.5) { Arr::of(vec![255.0, 188.0, 60.0]) } else { (if (g_2_9980 > 0.25) { Arr::of(vec![252.0, 156.0, 68.0]) } else { Arr::of(vec![236.0, 124.0, 80.0]) }) }) }) }), (0.45 + (0.6 * g_2_9980)), m::max(L_6907, (0.35 - (0.2 * self.g_D_6400.get()))));;
                            } else {
                                c_6903 = self.f_R_960(&(if (k_6902 == 3.0) { Arr::of(vec![44.0, 148.0, 164.0]) } else { Arr::of(vec![156.0, 164.0, 188.0]) }), g_2_9980, L_6907);;
                            }
                        }
                        if ((((ic_6909 > 0.05) && (k_6902 == 1.0)) && (self.f_hsh_938_0(((e_6901[1] * 3.3) + (e_6901[0] * 7.1))) < (ic_6909 * 1.3))) && (e_6901[7] > 0.0)) {
                            c_6903 = self.f_R_960(&Arr::of(vec![248.0, 252.0, 255.0]), 0.95, L_6907);;
                        }
                    }
                }
            }
            if ((e_6901[1] + (dy_6904 as f64)) >= 0.0) {
                self.f_px_20_1(e_6901[0], (e_6901[1] + (dy_6904 as f64)), &c_6903, f64::NAN);
            }
            i_2_9971 = i_2_9971 + 1;
        }
        a_4_9978 = (self.f_sm_939((1.0 - self.g_ROOF_6426.get())) * ((0.5 + (0.5 * self.g_D_6400.get())) + (0.4 * self.g_U_6401.get())));;
        if (a_4_9978 > 0.1) {
            g_4_9982 = self.f_wrap_941_2(((self.g_t_6404.get() * 0.11) + 0.3), 1.6);;
            i_3_9972 = 0;;
            'l3: while (i_3_9972 < self.g_EN_6480.r().len()) {
                e_3_9974 = self.g_EN_6480.r().get(i_3_9972);;
                if ((((e_3_9974[2] == 2.0) && (e_3_9974[5] > 0.5)) && (e_3_9974[5] < 0.86)) && (m::abs((e_3_9974[7] - g_4_9982)) < 0.08)) {
                    self.f_px_20_1(e_3_9974[0], (e_3_9974[1] + (dy_6904 as f64)), &self.f_mix_940(&self.g_WL_6412.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (0.75 * a_4_9978));
                }
                i_3_9972 = i_3_9972 + 1;
            }
        }
    }

    fn f_vortex_1005(&self) {
        let mut a_7058: f64 = f64::NAN;
        let mut i_7059: i64 = 0;
        let mut c_7060: Arr<f64> = <Arr<f64>>::u();
        a_7058 = (self.f_clamp_936_0(((((self.g_w1_6406.r().getf(self.g_IX_6370.d[5].get()) + self.g_w1_6406.r().getf(self.g_IX_6370.d[6].get())) + (0.8 * self.g_w1_6406.r().getf(self.g_IX_6370.d[8].get()))) + (0.7 * self.g_w1_6406.r().getf(self.g_IX_6370.d[3].get()))) + (0.6 * self.g_w1_6406.r().getf(self.g_IX_6370.d[11].get()))), 0, 1) * 0.55);
        if (a_7058 < 0.03) {
            return;
        }
        c_7060 = self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);;
        i_7059 = 0;;
        'l1: while (i_7059 < 60) {
            self.f_px_20_1(((self.g_S_6403.r().d[36].get() - 2.0) - (i_7059 as f64)), (self.g_S_6403.r().d[37].get() + (i64f(m::round(((0.8 * m::sin((((i_7059 as f64) / 5.0) + (self.g_t_6404.get() * 5.0)))) - ((i_7059 as f64) * 0.03)))) as f64)), &c_7060, (a_7058 * (1.0 - ((i_7059 as f64) / 60.0))));
            i_7059 = i_7059 + 1;
        }
    }

    fn f_ln3_994(&self, v_6946: i64, d0_6947: i64, d1_6948: f64, col_6949: &Arr<f64>, k_6950: f64) {
        let mut x_6951: i64 = 0;
        let mut c_6952: Arr<f64> = <Arr<f64>>::u();
        let mut y_6953: f64 = f64::NAN;
        c_6952 = self.f_R_960(&col_6949, k_6950, 0.3);
        x_6951 = 0;;
        'l1: while (x_6951 < 80) {
            y_6953 = self.g_WY_6490.at(v_6946).get(x_6951);;
            if (((y_6953 < 70.0) && (self.g_WSX_6491.at(v_6946).get(x_6951) > (d0_6947 as f64))) && (self.g_WSX_6491.at(v_6946).get(x_6951) < d1_6948)) {
                self.f_px_20_0(x_6951, i64f(m::round(y_6953)), &c_6952, 0.75);
            }
            x_6951 = x_6951 + 1;
        }
    }

    fn f_pj_983_2(&self, x_6872: f64, d_6873: f64, h_6874: f64) -> [f64; 2] {
        let mut z_6875: f64 = f64::NAN;
        z_6875 = (((-x_6872) * 0.7173560908995228) + (d_6873 * 0.6967067093471654));
        return [(62.0 + ((78.0 * ((x_6872 * 0.6967067093471654) + (d_6873 * 0.7173560908995228))) / z_6875)), (23.0 - ((78.0 * h_6874) / z_6875))];
    }

    fn f_yv_993(&self, v_6944: f64, d_6945: f64) -> [f64; 2] {
        return self.f_pj_983_2(self.f_lerp_937(self.f_teX_985(d_6945), self.f_leX_984(d_6945), v_6944), d_6945, self.f_upH_986(d_6945));
    }

    fn f_seg_995(&self, d_6954: f64, v0_6955: f64, v1_6956: f64) {
        let mut a_6957: [f64; 2] = <[f64; 2]>::u();
        let mut b_6958: [f64; 2] = <[f64; 2]>::u();
        let mut i_6959: i64 = 0;
        let mut n_6960: i64 = 0;
        let mut c_6961: Arr<f64> = <Arr<f64>>::u();
        a_6957 = self.f_yv_993(v0_6955, d_6954);
        b_6958 = self.f_yv_993(v1_6956, d_6954);
        n_6960 = i64f(m::ceil(m::max(m::abs((a_6957[0] - b_6958[0])), m::abs((a_6957[1] - b_6958[1])))));
        c_6961 = self.f_R_960(&Arr::of(vec![132.0, 148.0, 184.0]), 0.4, 0.3);
        i_6959 = 0;;
        'l1: while (i_6959 <= n_6960) {
            self.f_px_20_0(i64f(m::round(self.f_lerp_937(a_6957[0], b_6958[0], ((i_6959 as f64) / (n_6960 as f64))))), i64f(m::round(self.f_lerp_937(a_6957[1], b_6958[1], ((i_6959 as f64) / (n_6960 as f64))))), &c_6961, 0.6);
            i_6959 = i_6959 + 1;
        }
    }

    fn f_spoilers_996(&self) {
        let mut i_6962: i64 = 0;
        let mut a_6963: [f64; 2] = <[f64; 2]>::u();
        let mut b_6964: [f64; 2] = <[f64; 2]>::u();
        let mut x_6965: i64 = 0;
        let mut y_6966: i64 = 0;
        let mut h_6967: i64 = 0;
        let mut h0_6968: f64 = f64::NAN;
        let mut c_6969: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6970: Arr<f64> = <Arr<f64>>::u();
        let mut y0_6971: i64 = 0;
        c_6969 = self.f_R_960(&Arr::of(vec![252.0, 252.0, 255.0]), 1.0, 0.3);
        c2_6970 = self.f_R_960(&Arr::of(vec![168.0, 184.0, 212.0]), 0.4, 0.3);
        i_6962 = 0;;
        'l1: while (i_6962 < 4) {
            a_6963 = self.f_yv_993(0.45, (4.2 + ((i_6962 as f64) * 2.7)));;
            b_6964 = self.f_yv_993(0.45, (6.3 + ((i_6962 as f64) * 2.7)));;
            h0_6968 = (self.g_S_6403.r().d[17].get() * (6.5 - ((i_6962 as f64) * 1.2)));;
            x_6965 = i64f(m::round(a_6963[0]));;
            'l2: while (x_6965 < i64f(m::round(b_6964[0]))) {
                y_6966 = i64f(m::round(self.g_WY_6490.at(3).get(x_6965)));;
                h_6967 = i64f(m::round((h0_6968 * (1.0 - ((0.15 * ((x_6965 as f64) - a_6963[0])) / (b_6964[0] - a_6963[0]))))));;
                y0_6971 = (y_6966 - h_6967);;
                'l3: while (y0_6971 < y_6966) {
                    self.f_px_20_0((x_6965 - 1), y0_6971, &(if (y0_6971 == (y_6966 - h_6967)) { c_6969.clone() } else { c2_6970.clone() }), f64::NAN);
                    y0_6971 = y0_6971 + 1;
                }
                x_6965 = x_6965 + 1;
            }
            i_6962 = i_6962 + 1;
        }
    }

    fn f_iceEdge_997(&self, ic_6973: f64) {
        let mut x_6974: i64 = 0;
        let mut y_6975: f64 = f64::NAN;
        let mut h_6976: i64 = 0;
        let mut q_6977: f64 = f64::NAN;
        let mut c_6978: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6979: Arr<f64> = <Arr<f64>>::u();
        let mut j_6980: i64 = 0;
        let mut q_2_10010: i64 = 0;
        c_6978 = self.f_R_960(&Arr::of(vec![255.0, 255.0, 255.0]), 1.1, 0.5);
        c2_6979 = self.f_R_960(&Arr::of(vec![184.0, 212.0, 244.0]), 0.7, 0.5);
        x_6974 = 18;;
        'l1: while ((x_6974 as f64) < self.g_S_6403.r().te6_.r().get(0)) {
            'c1: {
                y_6975 = self.g_WY_6490.at(6).get(x_6974);;
                if (y_6975 > 66.0) {
                    break 'c1;
                }
                q_6977 = (if ((self.g_S_6403.r().d[9].get() > 0.0) && (m::abs(((x_6974 as f64) - self.g_S_6403.r().d[10].get())) < 7.0)) { self.f_clamp_936_0((1.0 - (self.g_S_6403.r().d[9].get() / 1.0)), 0, 1) } else { 1.0 });;
                if (self.g_S_6403.r().d[9].get() > 9.0) {
                    q_2_10010 = 1;;
                }
                h_6976 = i64f(m::round((((2.2 + (4.0 * self.f_hsh_938_0(((i64f(m::floor(((x_6974 as f64) / 2.0))) as f64) * 3.7)))) * ic_6973) * (if ((self.g_S_6403.r().d[9].get() > 0.0) && (m::abs(((x_6974 as f64) - self.g_S_6403.r().d[10].get())) < 7.0)) { (if (self.f_clamp_936_0(((14.0 - self.g_S_6403.r().d[9].get()) / 9.0), 0, 1) < 1.0) { self.f_sm_939((1.0 - (self.g_S_6403.r().d[9].get() / 13.0))) } else { 1.0 }) } else { 1.0 }))));;
                j_6980 = 0;
                'l2: while (j_6980 < h_6976) {
                    self.f_px_20_0(x_6974, ((i64f(m::round(y_6975)) - 1) + j_6980), &(if ((j_6980 == 0) || (j_6980 == (h_6976 - 1))) { c2_6979.clone() } else { c_6978.clone() }), f64::NAN);
                    j_6980 = j_6980 + 1;
                }
            }
            x_6974 = x_6974 + 1;
        }
    }

    fn f_winglet_998(&self, tip_6981: i64) {
        let mut a_6982: Arr<f64> = <Arr<f64>>::u();
        let mut b_6983: Arr<f64> = <Arr<f64>>::u();
        let mut x0_6984: f64 = f64::NAN;
        let mut x1_6985: f64 = f64::NAN;
        let mut y0_6986: i64 = 0;
        let mut h_6987: i64 = 0;
        let mut j_6988: i64 = 0;
        let mut q_6989: f64 = f64::NAN;
        let mut l_6990: f64 = f64::NAN;
        let mut r_6991: f64 = f64::NAN;
        let mut i_6992: i64 = 0;
        let mut c_6993: Arr<f64> = <Arr<f64>>::u();
        let mut g_6994: f64 = f64::NAN;
        a_6982 = self.g_S_6403.r().te6_.get();
        b_6983 = self.g_S_6403.r().te0_.get();
        x0_6984 = b_6983.get(0);
        x1_6985 = (a_6982.get(0) + 1.0);
        y0_6986 = (i64f(m::round(((a_6982.get(1) + b_6983.get(1)) / 2.0))) + 1);
        h_6987 = 11;
        self.g_S_6403.r().d[34].set((i64f(m::round(x1_6985)) as f64));;
        self.g_S_6403.r().d[35].set((y0_6986 as f64));;
        self.g_S_6403.r().d[36].set((i64f(m::round((x0_6984 - 1.0))) as f64));;
        self.g_S_6403.r().d[37].set((y0_6986 as f64));;
        j_6988 = 0;;
        'l1: while (j_6988 <= h_6987) {
            q_6989 = ((j_6988 as f64) / (h_6987 as f64));;
            l_6990 = (((x0_6984 + 0.5) - (q_6989 * 2.2)) - ((q_6989 * q_6989) * 0.5));;
            r_6991 = ((x1_6985 + 0.2) - (q_6989 * 5.2));;
            if (j_6988 == h_6987) {
                r_6991 = (l_6990 + 1.6);;
            }
            i_6992 = i64f(m::round(l_6990));;
            'l2: while (i_6992 <= i64f(m::round(r_6991))) {
                g_6994 = (if (i_6992 >= i64f(m::round(r_6991))) { 1.05 } else { (if ((i_6992 as f64) > (l_6990 + 2.0)) { 0.8 } else { 0.5 }) });;
                c_6993 = (if (j_6988 > 7) { (if (self.g_N_6402.get() > 0.5) { Arr::of(vec![255.0, 192.0, 120.0]) } else { Arr::of(vec![255.0, 196.0, 64.0]) }) } else { (if (j_6988 < 1) { Arr::of(vec![244.0, 248.0, 252.0]) } else { Arr::of(vec![44.0, 156.0, 172.0]) }) });;
                self.f_px_20_0(i_6992, (y0_6986 - j_6988), &self.f_R_960(&c_6993, (g_6994 - (0.05 * self.g_S_6403.r().d[14].get())), 0.0), f64::NAN);
                i_6992 = i_6992 + 1;
            }
            j_6988 = j_6988 + 1;
        }
    }

    fn f_wing_992(&self) {
        let mut x_6923: i64 = 0;
        let mut y_6924: i64 = 0;
        let mut v_6925: i64 = 0;
        let mut y0_6926: f64 = f64::NAN;
        let mut y1_6927: f64 = f64::NAN;
        let mut d_6928: f64 = f64::NAN;
        let mut g_6930: f64 = f64::NAN;
        let mut tip_6931: i64 = 0;
        let mut L_6932: f64 = f64::NAN;
        let mut gp_6933: f64 = f64::NAN;
        let mut ds_6936: f64 = f64::NAN;
        let mut e_6937: f64 = f64::NAN;
        let mut ic_6940: f64 = f64::NAN;
        let mut gl_6942: f64 = f64::NAN;
        let mut CO2_6943: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y0_2_9991: i64 = 0;
        let mut y1_2_9993: i64 = 0;
        tip_6931 = i64f(m::floor(self.g_S_6403.r().te6_.r().get(0)));
        ic_6940 = self.f_clamp_936_1(self.g_S_6403.r().d[8].get(), 0.0, 1.0);
        gl_6942 = ((0.35 + (0.65 * (self.g_D_6400.get() + self.g_U_6401.get()))) * (1.0 - (0.65 * self.g_ROOF_6426.get())));
        gp_6933 = (8.5 + (6.5 * m::sin(((self.g_t_6404.get() * 0.21) + (self.g_S_6403.r().d[14].get() * 0.3)))));;
        CO2_6943 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![200.0, 212.0, 232.0]), Arr::of(vec![220.0, 228.0, 240.0]), Arr::of(vec![238.0, 242.0, 248.0]), Arr::of(vec![252.0, 252.0, 255.0]), Arr::of(vec![232.0, 238.0, 248.0]), Arr::of(vec![255.0, 255.0, 255.0])]);
        x_6923 = 0;;
        'l1: while (x_6923 <= tip_6931) {
            v_6925 = 0;;
            'l2: while (v_6925 < 6) {
                'c2: {
                    y0_6926 = self.g_WY_6490.at(v_6925).get(x_6923);;
                    y1_6927 = self.g_WY_6490.at((v_6925 + 1)).get(x_6923);;
                    if (y0_6926 > 70.0) {
                        break 'c2;
                    }
                    if (y1_6927 > 70.0) {
                        y1_6927 = 66.0;;
                    }
                    y0_2_9991 = i64f(m::round(y0_6926));;
                    y1_2_9993 = i64f(m::round(y1_6927));;
                    if ((v_6925 == 5) && (y1_2_9993 <= y0_2_9991)) {
                        y1_2_9993 = (y0_2_9991 + 1);;
                    }
                    d_6928 = self.g_WSX_6491.at(v_6925).get(x_6923);;
                    y_6924 = y0_2_9991;;
                    'l3: while ((y_6924 < y1_2_9993) && (y_6924 < 64)) {
                        ds_6936 = (d_6928 + (if (tr(self.g_WSX_6491.at((v_6925 + 1)).get(x_6923)) && (y1_2_9993 > y0_2_9991)) { (((self.g_WSX_6491.at((v_6925 + 1)).get(x_6923) - d_6928) * ((y_6924 - y0_2_9991) as f64)) / ((y1_2_9993 - y0_2_9991) as f64)) } else { 0.0 }));;
                        g_6930 = (vg(&([0.42, 0.55, 0.62, 0.72, 0.82, 1.0]), v_6925) - (0.05 * self.g_S_6403.r().d[14].get()));;
                        e_6937 = m::abs((ds_6936 - gp_6933));;
                        g_6930 = (g_6930 + (gl_6942 * (if (e_6937 < 0.8) { 0.34 } else { (if (e_6937 < 1.9) { 0.18 } else { 0.0 }) })));;
                        if (v_6925 == 5) {
                            g_6930 = (g_6930 + 0.06);;
                        }
                        L_6932 = (self.f_clamp_936_2((0.95 - (ds_6936 / 10.0)), 0, 0.75) * (if (v_6925 > 2) { 1.0 } else { 0.6 }));;
                        self.f_px_20_0(x_6923, y_6924, &self.f_R_960(&CO2_6943.get(v_6925), ((i64f(m::round((g_6930 * 7.0))) as f64) / 7.0), L_6932), f64::NAN);
                        y_6924 = y_6924 + 1;
                    }
                }
                v_6925 = v_6925 + 1;
            }
            x_6923 = x_6923 + 1;
        }
        self.f_ln3_994(1, 3, 0.96, &Arr::of(vec![132.0, 148.0, 184.0]), 0.4);
        self.f_seg_995(5.9, 0.0, 0.27);
        self.f_seg_995(11.2, 0.0, 0.1);
        self.f_seg_995(4.0, 0.27, 0.45);
        self.f_seg_995(6.6, 0.27, 0.45);
        self.f_seg_995(9.4, 0.27, 0.45);
        self.f_seg_995(12.0, 0.27, 0.45);
        self.f_ln3_994(2, 4, 12.0, &Arr::of(vec![132.0, 148.0, 184.0]), 0.45);
        self.f_ln3_994(5, 1, 15.0, &Arr::of(vec![116.0, 132.0, 172.0]), 0.55);
        if (self.g_S_6403.r().d[17].get() > 0.03) {
            self.f_spoilers_996();
        }
        if (ic_6940 > 0.03) {
            self.f_iceEdge_997(ic_6940);
        }
        self.f_winglet_998(tip_6931);
    }

    fn f_line2_1004(&self, p_7052: [f64; 2], q_7053: [f64; 2], c_7054: &Arr<f64>, a_7055: f64) {
        let mut n_7056: i64 = 0;
        let mut i_7057: i64 = 0;
        n_7056 = i64f(m::ceil(m::max(m::abs((p_7052[0] - q_7053[0])), m::abs((p_7052[1] - q_7053[1])))));
        i_7057 = 0;;
        'l1: while (i_7057 <= n_7056) {
            self.f_px_20_0(i64f(m::round(self.f_lerp_937(p_7052[0], q_7053[0], ((i_7057 as f64) / (1.max(n_7056) as f64))))), i64f(m::round(self.f_lerp_937(p_7052[1], q_7053[1], ((i_7057 as f64) / (1.max(n_7056) as f64))))), &c_7054, a_7055);
            i_7057 = i_7057 + 1;
        }
    }

    fn f_runoff_1003(&self) {
        let mut a_7041: f64 = f64::NAN;
        let mut i_7042: i64 = 0;
        let mut u_7043: f64 = f64::NAN;
        let mut d_7044: f64 = f64::NAN;
        let mut p_7045: [f64; 2] = <[f64; 2]>::u();
        let mut q_7046: [f64; 2] = <[f64; 2]>::u();
        let mut c_7047: Arr<f64> = <Arr<f64>>::u();
        let mut x_7048: i64 = 0;
        let mut y_7049: f64 = f64::NAN;
        let mut j_7050: i64 = 0;
        let mut l_7051: f64 = f64::NAN;
        let mut d_3_10091: f64 = f64::NAN;
        let mut y_2_10094: i64 = 0;
        a_7041 = self.f_clamp_936_0(((self.g_pr_6407.r().getf(self.g_IX_6370.d[6].get()) + (0.45 * self.g_pr_6407.r().getf(self.g_IX_6370.d[5].get()))) + (0.7 * self.g_pr_6407.r().getf(self.g_IX_6370.d[11].get()))), 0, 1);
        c_7047 = self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        if (a_7041 < 0.05) {
            return;
        }
        i_7042 = 0;;
        'l1: while ((i_7042 as f64) < (24.0 * a_7041)) {
            u_7043 = self.f_wrap_941_0(((self.g_t_6404.get() * (0.8 + (0.5 * self.f_hsh_938_1(i_7042)))) + self.f_hsh_938_0(((i_7042 as f64) * 3.3))), 1);;
            d_7044 = (2.4 + (12.6 * self.f_hsh_938_0(((i_7042 as f64) * 7.1))));;
            p_7045 = self.f_yv_993((1.0 - u_7043), d_7044);;
            q_7046 = self.f_yv_993(m::max(0.0, ((1.0 - u_7043) - 0.12)), d_7044);;
            self.f_line2_1004(p_7045, q_7046, &c_7047, 0.5);
            i_7042 = i_7042 + 1;
        }
        d_3_10091 = ((0.35 * a_7041) + (0.65 * self.g_pr_6407.r().getf(self.g_IX_6370.d[6].get())));;
        x_7048 = 0;;
        'l2: while (x_7048 < 66) {
            'c2: {
                y_7049 = self.g_WY_6490.at(0).get(x_7048);;
                if (y_7049 > 66.0) {
                    break 'c2;
                }
                y_2_10094 = i64f(m::round(y_7049));;
                l_7051 = (d_3_10091 * (0.8 + ((7.5 * m::pow(self.f_n1_942((((x_7048 as f64) + (self.g_t_6404.get() * 17.0)) / 6.5), 71), 1.6)) * (0.5 + (0.7 * self.f_n1_942((((x_7048 as f64) + (self.g_t_6404.get() * 11.0)) / 19.0), 72))))));;
                j_7050 = 0;;
                'l3: while ((j_7050 as f64) < l_7051) {
                    self.f_px_20_0((x_7048 - i64f(m::floor(((j_7050 as f64) * 0.7)))), ((y_2_10094 - 1) - j_7050), &c_7047, (0.8 * (1.0 - ((0.8 * (j_7050 as f64)) / l_7051))));
                    j_7050 = j_7050 + 1;
                }
            }
            x_7048 = x_7048 + 1;
        }
    }

    fn f_rect_23_1(&self, x_380: f64, y_381: f64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_chunks_1006(&self) {
        let mut i_7061: i64 = 0;
        let mut u_7062: f64 = f64::NAN;
        let mut x_7063: f64 = f64::NAN;
        let mut y_7064: f64 = f64::NAN;
        if (((self.g_S_6403.r().d[9].get() <= 0.0) || (self.g_S_6403.r().d[9].get() > 2.0)) || (self.g_S_6403.r().d[8].get() < 0.3)) {
            return;
        }
        i_7061 = 0;;
        'l1: while (i_7061 < 6) {
            u_7062 = (self.g_S_6403.r().d[9].get() * (0.8 + (0.4 * self.f_hsh_938_1(i_7061))));;
            x_7063 = (((self.g_S_6403.r().d[10].get() - 6.0) + ((i_7061 as f64) * 2.4)) - ((u_7062 * u_7062) * 60.0));;
            y_7064 = ((((self.g_WY_6490.at(6).get(self.f_clamp_936_3(i64f(m::round(self.g_S_6403.r().d[10].get())), 0, 70)) + 2.0) - (u_7062 * 10.0)) + (((u_7062 * u_7062) * 16.0) * self.f_hsh_938_1((i_7061 * 3)))) + ((i_7061 % 3) as f64));;
            self.f_rect_23_1(x_7063, y_7064, (2 + (i32i(i_7061) & i32i(1))), (1 + (i_7061 % 2)), &(if ((i_7061 % 3) != 0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![192.0, 216.0, 244.0]) }), f64::NAN);
            i_7061 = i_7061 + 1;
        }
    }

    fn f_glow_1000_0(&self, cx_7005: f64, cy_7006: f64, r_7007: i64, col_7008: [f64; 3], a_7009: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7010: i64 = 0;
        let mut j_7011: i64 = 0;
        let mut d_7012: i64 = 0;
        let mut x_7013: i64 = 0;
        let mut y_7014: i64 = 0;
        let mut p_7015: i64 = 0;
        let mut r2_7016: i64 = 0;
        let mut cx_2_10028: i64 = 0;
        let mut cy_2_10029: i64 = 0;
        let mut d_2_10033: f64 = f64::NAN;
        let mut d_3_10034: f64 = f64::NAN;
        if (a_7009 < 0.02) {
            return;
        }
        cx_2_10028 = i64f(m::round(cx_7005));;
        cy_2_10029 = i64f(m::round(cy_7006));;
        r2_7016 = (r_7007 * r_7007);
        j_7011 = (-r_7007);;
        'l1: while (j_7011 <= r_7007) {
            'c1: {
                y_7014 = (cy_2_10029 + j_7011);;
                if ((y_7014 < 0) || (y_7014 >= 64)) {
                    break 'c1;
                }
                i_7010 = (-r_7007);;
                'l2: while (i_7010 <= r_7007) {
                    'c2: {
                        x_7013 = (cx_2_10028 + i_7010);;
                        d_7012 = ((i_7010 * i_7010) + (j_7011 * j_7011));;
                        if (((d_7012 > r2_7016) || (x_7013 < 0)) || (x_7013 >= 128)) {
                            break 'c2;
                        }
                        d_2_10033 = (1.0 - (m::sqrt((d_7012 as f64)) / (r_7007 as f64)));;
                        d_3_10034 = ((a_7009 * d_2_10033) * d_2_10033);;
                        p_7015 = (((y_7014 * 128) + x_7013) * 3);;
                        l_g_fb_5.set(p_7015, m::min(255.0, ((l_g_fb_5.geti(p_7015) as f64) + (col_7008[0] * d_3_10034))));;
                        l_g_fb_5.set((p_7015 + 1), m::min(255.0, ((l_g_fb_5.geti((p_7015 + 1)) as f64) + (col_7008[1] * d_3_10034))));;
                        l_g_fb_5.set((p_7015 + 2), m::min(255.0, ((l_g_fb_5.geti((p_7015 + 2)) as f64) + (col_7008[2] * d_3_10034))));;
                    }
                    i_7010 = i_7010 + 1;
                }
            }
            j_7011 = j_7011 + 1;
        }
    }

    fn f_px_20_2(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7218: i64 = 0;
        let mut y_2_7219: i64 = 0;
        let mut c_2_7220: Arr<f64> = <Arr<f64>>::u();
        x_2_7218 = x_367;;
        y_2_7219 = i64f(m::floor(y_368));;
        if (((((x_2_7218 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7218 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7219 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7219 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7220 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7219 * 128) + x_2_7218) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7220.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7220.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7220.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7220.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7220.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7220.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23_2(&self, x_380: i64, y_381: f64, w_382: i64, h_383: f64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while ((j_386 as f64) < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_2((x_380 + i_387), (y_381 + (j_386 as f64)), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_glow_1000_1(&self, cx_7005: i64, cy_7006: i64, r_7007: i64, col_7008: [f64; 3], a_7009: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7010: i64 = 0;
        let mut j_7011: i64 = 0;
        let mut d_7012: i64 = 0;
        let mut x_7013: i64 = 0;
        let mut y_7014: i64 = 0;
        let mut p_7015: i64 = 0;
        let mut r2_7016: i64 = 0;
        let mut cx_2_10028: i64 = 0;
        let mut cy_2_10029: i64 = 0;
        let mut d_2_10033: f64 = f64::NAN;
        let mut d_3_10034: f64 = f64::NAN;
        if (a_7009 < 0.02) {
            return;
        }
        cx_2_10028 = cx_7005;;
        cy_2_10029 = cy_7006;;
        r2_7016 = (r_7007 * r_7007);
        j_7011 = (-r_7007);;
        'l1: while (j_7011 <= r_7007) {
            'c1: {
                y_7014 = (cy_2_10029 + j_7011);;
                if ((y_7014 < 0) || (y_7014 >= 64)) {
                    break 'c1;
                }
                i_7010 = (-r_7007);;
                'l2: while (i_7010 <= r_7007) {
                    'c2: {
                        x_7013 = (cx_2_10028 + i_7010);;
                        d_7012 = ((i_7010 * i_7010) + (j_7011 * j_7011));;
                        if (((d_7012 > r2_7016) || (x_7013 < 0)) || (x_7013 >= 128)) {
                            break 'c2;
                        }
                        d_2_10033 = (1.0 - (m::sqrt((d_7012 as f64)) / (r_7007 as f64)));;
                        d_3_10034 = ((a_7009 * d_2_10033) * d_2_10033);;
                        p_7015 = (((y_7014 * 128) + x_7013) * 3);;
                        l_g_fb_5.set(p_7015, m::min(255.0, ((l_g_fb_5.geti(p_7015) as f64) + (col_7008[0] * d_3_10034))));;
                        l_g_fb_5.set((p_7015 + 1), m::min(255.0, ((l_g_fb_5.geti((p_7015 + 1)) as f64) + (col_7008[1] * d_3_10034))));;
                        l_g_fb_5.set((p_7015 + 2), m::min(255.0, ((l_g_fb_5.geti((p_7015 + 2)) as f64) + (col_7008[2] * d_3_10034))));;
                    }
                    i_7010 = i_7010 + 1;
                }
            }
            j_7011 = j_7011 + 1;
        }
    }

    fn f_lamps_999(&self) {
        let mut a_6995: f64 = f64::NAN;
        let mut x_6996: f64 = f64::NAN;
        let mut y_6997: f64 = f64::NAN;
        let mut q_6998: f64 = f64::NAN;
        let mut F_6999: f64 = f64::NAN;
        let mut z_7000: f64 = f64::NAN;
        let mut p_7001: [f64; 2] = <[f64; 2]>::u();
        let mut i_7002: i64 = 0;
        let mut w_7003: f64 = f64::NAN;
        let mut k_7004: f64 = f64::NAN;
        let mut a_2_10020: f64 = f64::NAN;
        let mut x_2_10021: i64 = 0;
        let mut y_2_10022: i64 = 0;
        let mut F_2_10023: f64 = f64::NAN;
        a_6995 = self.f_clamp_936_1(((self.g_NLIT_6427.get() + (0.35 * self.g_ROOF_6426.get())) + (0.4 * self.g_w1_6406.r().getf(self.g_IX_6370.d[4].get()))), 0.15, 1.0);
        x_6996 = self.g_S_6403.r().d[34].get();
        y_6997 = (self.g_S_6403.r().d[35].get() - 1.0);
        q_6998 = self.g_STB_6438.get();
        F_6999 = (((((self.g_w1_6406.r().getf(self.g_IX_6370.d[4].get()) + (0.7 * self.g_w1_6406.r().getf(self.g_IX_6370.d[9].get()))) + (0.4 * self.g_w1_6406.r().getf(self.g_IX_6370.d[5].get()))) + (0.3 * self.g_w1_6406.r().getf(self.g_IX_6370.d[8].get()))) + (0.5 * self.g_w1_6406.r().getf(self.g_IX_6370.d[6].get()))) + (if ((self.g_S_6403.r().d[23].get() > 0.6) && (self.g_S_6403.r().d[23].get() < 5.0)) { 0.9 } else { 0.0 }));
        z_7000 = (0.45 + (0.55 * a_6995));
        F_2_10023 = self.f_clamp_936_0(F_6999, 0, 1);;
        self.f_rect_23_1((x_6996 - 1.0), y_6997, 2, 2, &self.f_mix_940(&Arr::of(vec![200.0, 56.0, 72.0]), &Arr::of(vec![255.0, 80.0, 88.0]), a_6995), f64::NAN);
        self.f_glow_1000_0(x_6996, y_6997, (7 + i64f(m::round((F_2_10023 * 7.0)))), [255.0, 60.0, 60.0], (((0.35 + (0.35 * F_2_10023)) * a_6995) * (if (F_2_10023 > 0.5) { (0.72 + (0.28 * m::sin((self.g_t_6404.get() * 1.7)))) } else { 1.0 })));
        if (q_6998 > 0.03) {
            self.f_glow_1000_0(self.g_S_6403.r().d[36].get(), (self.g_S_6403.r().d[37].get() - 1.0), (6 + i64f(m::round((F_2_10023 * 18.0)))), [200.0, 216.0, 255.0], (((q_6998 * z_7000) * (0.5 + (0.1 * F_2_10023))) * (1.0 - ((0.45 + (0.3 * F_2_10023)) * self.g_D_6400.get()))));
            self.f_rect_23_1((self.g_S_6403.r().d[36].get() - 1.0), (self.g_S_6403.r().d[37].get() - 2.0), 2, 2, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), q_6998);
        }
        a_2_10020 = self.g_S_6403.r().d[18].get();;
        if (a_2_10020 > 0.03) {
            p_7001 = self.f_yv_993(1.0, 2.1);
            x_2_10021 = i64f(m::round(p_7001[0]));;
            y_2_10022 = i64f(m::round(p_7001[1]));;
            i_7002 = 0;;
            'l1: while (i_7002 < 74) {
                w_7003 = (1.0 + ((i_7002 as f64) * 0.2));;
                k_7004 = ((a_2_10020 * (0.1 + (0.2 * (1.0 - self.g_D_6400.get())))) * m::pow((1.0 - ((i_7002 as f64) / 74.0)), 0.8));;
                self.f_rect_23_2(((x_2_10021 + 2) + i_7002), (((y_2_10022 as f64) + ((i_7002 as f64) * 0.05)) - (w_7003 * 0.5)), 1, w_7003, &Arr::<f64>::of(vec![255.0, 244.0, 204.0]), k_7004);
                i_7002 = i_7002 + 1;
            }
            self.f_glow_1000_1((x_2_10021 + 1), y_2_10022, 5, [255.0, 240.0, 196.0], (a_2_10020 * (0.4 + (0.35 * (1.0 - self.g_D_6400.get())))));
            self.f_rect_23_0(x_2_10021, (y_2_10022 - 1), 2, 2, &Arr::<f64>::of(vec![255.0, 252.0, 236.0]), a_2_10020);
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7218: i64 = 0;
        let mut y_2_7219: i64 = 0;
        let mut c_2_7220: Arr<f64> = <Arr<f64>>::u();
        x_2_7218 = i64f(m::floor(x_367));;
        y_2_7219 = y_368;;
        if (((((x_2_7218 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7218 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7219 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7219 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7220 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7219 * 128) + x_2_7218) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7220.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7220.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7220.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7220.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7220.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7220.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23_3(&self, x_380: f64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_3((x_380 + (i_387 as f64)), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_rect_23_4(&self, x_380: i64, y_381: f64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_2((x_380 + i_387), (y_381 + (j_386 as f64)), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_outer_1001(&self) {
        let mut i_7017: i64 = 0;
        let mut m_7018: i64 = 0;
        let mut u_7019: f64 = f64::NAN;
        let mut x_7020: f64 = f64::NAN;
        let mut y_7021: f64 = f64::NAN;
        let mut v_7022: f64 = f64::NAN;
        let mut a_7023: f64 = f64::NAN;
        let mut c_7024: Arr<f64> = <Arr<f64>>::u();
        let mut w_7025: i64 = 0;
        let mut j_7026: i64 = 0;
        let mut a_2_10037: f64 = f64::NAN;
        let mut a_3_10038: f64 = f64::NAN;
        let mut a_4_10039: f64 = f64::NAN;
        let mut a_5_10040: f64 = f64::NAN;
        let mut m_2_10041: i64 = 0;
        let mut m_3_10042: i64 = 0;
        let mut m_4_10043: i64 = 0;
        let mut m_5_10044: i64 = 0;
        let mut m_6_10045: i64 = 0;
        let mut i_2_10046: i64 = 0;
        let mut i_3_10047: i64 = 0;
        let mut i_4_10048: i64 = 0;
        let mut i_5_10049: i64 = 0;
        let mut i_6_10050: i64 = 0;
        let mut u_3_10052: f64 = f64::NAN;
        let mut u_4_10053: f64 = f64::NAN;
        let mut u_5_10054: f64 = f64::NAN;
        let mut u_6_10055: f64 = f64::NAN;
        let mut u_7_10056: f64 = f64::NAN;
        let mut v_3_10058: f64 = f64::NAN;
        let mut v_4_10059: f64 = f64::NAN;
        let mut v_5_10060: i64 = 0;
        let mut x_3_10062: f64 = f64::NAN;
        let mut x_4_10063: f64 = f64::NAN;
        let mut x_5_10064: f64 = f64::NAN;
        let mut x_6_10065: f64 = f64::NAN;
        let mut y_3_10067: f64 = f64::NAN;
        let mut y_4_10068: f64 = f64::NAN;
        let mut y_5_10069: i64 = 0;
        let mut y_6_10070: f64 = f64::NAN;
        let mut y_7_10071: f64 = f64::NAN;
        let mut y_8_10072: f64 = f64::NAN;
        let mut y_9_10073: f64 = f64::NAN;
        let mut w_3_10075: i64 = 0;
        let mut w_4_10076: f64 = f64::NAN;
        let mut j_3_10078: i64 = 0;
        c_7024 = self.f_mix_940(&self.g_CT_6410.r().get(0), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);;
        a_7023 = ((self.g_pr_6407.r().getf(self.g_IX_6370.d[5].get()) + (self.g_pr_6407.r().getf(self.g_IX_6370.d[8].get()) * 0.6)) + self.g_pr_6407.r().getf(self.g_IX_6370.d[11].get()));;
        m_7018 = i64f(m::round((30.0 * m::min(1.0, a_7023))));;
        i_7017 = 0;;
        'l1: while (i_7017 < m_7018) {
            u_7019 = self.f_hsh_938_0(((i_7017 as f64) * 3.7));;
            v_7022 = (80.0 + (60.0 * u_7019));;
            x_7020 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_7017 as f64) * 9.1)) * 180.0) - (self.g_t_6404.get() * v_7022)), 180) - 26.0);;
            y_7021 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_7017 as f64) * 5.9)) * 74.0) + (self.g_t_6404.get() * (12.0 + (9.0 * u_7019)))), 74) - 6.0);;
            w_7025 = (4 + i64f(m::floor((u_7019 * 6.0))));;
            j_7026 = 0;
            'l2: while (j_7026 < w_7025) {
                self.f_px_20_1((x_7020 + (j_7026 as f64)), (y_7021 - ((j_7026 as f64) * 0.16)), &c_7024, 0.3);
                j_7026 = j_7026 + 1;
            }
            i_7017 = i_7017 + 1;
        }
        a_2_10037 = self.g_pr_6407.r().getf(self.g_IX_6370.d[6].get());;
        m_2_10041 = i64f(m::round((120.0 * a_2_10037)));;
        i_2_10046 = 0;;
        'l3: while (i_2_10046 < m_2_10041) {
            u_3_10052 = self.f_hsh_938_0(((i_2_10046 as f64) * 4.7));;
            v_3_10058 = (60.0 + (60.0 * u_3_10052));;
            x_3_10062 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_2_10046 as f64) * 8.1)) * 170.0) - (self.g_t_6404.get() * v_3_10058)), 170) - 26.0);;
            y_3_10067 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_2_10046 as f64) * 6.9)) * 84.0) + (self.g_t_6404.get() * (60.0 + (40.0 * u_3_10052)))), 84) - 10.0);;
            w_3_10075 = (4 + i64f(m::floor((u_3_10052 * 7.0))));;
            j_3_10078 = 0;;
            'l4: while (j_3_10078 < w_3_10075) {
                self.f_px_20_1((x_3_10062 + ((j_3_10078 as f64) * 0.6)), (y_3_10067 - (j_3_10078 as f64)), &c_7024, (0.3 + (0.3 * u_3_10052)));
                j_3_10078 = j_3_10078 + 1;
            }
            i_2_10046 = i_2_10046 + 1;
        }
        a_3_10038 = self.g_pr_6407.r().getf(self.g_IX_6370.d[9].get());;
        m_3_10042 = i64f(m::round((64.0 * a_3_10038)));;
        i_3_10047 = 0;;
        'l5: while (i_3_10047 < m_3_10042) {
            'c5: {
                u_4_10053 = self.f_hsh_938_0(((i_3_10047 as f64) * 2.9));;
                v_4_10059 = (16.0 + ((34.0 * u_4_10053) * u_4_10053));;
                x_4_10063 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_3_10047 as f64) * 6.1)) * 150.0) - (self.g_t_6404.get() * v_4_10059)), 150) - 10.0);;
                y_4_10068 = (self.f_wrap_941_0((((self.f_hsh_938_0(((i_3_10047 as f64) * 4.3)) * 74.0) + (self.g_t_6404.get() * (4.0 + (4.0 * u_4_10053)))) + (2.0 * m::sin(((self.g_t_6404.get() * 0.9) + (i_3_10047 as f64))))), 74) - 5.0);;
                y_5_10069 = i64f(m::floor(y_4_10068));;
                if (((x_4_10063 < 62.0) && (y_5_10069 < 18)) && ((i_3_10047 % 3) != 0)) {
                    break 'c5;
                }
                self.f_rect_23_3(x_4_10063, y_5_10069, (if (u_4_10053 > 0.6) { 2 } else { 1 }), (if (u_4_10053 > 0.8) { 2 } else { 1 }), &Arr::of(vec![255.0, 255.0, 255.0]), self.f_clamp_936_0(((0.55 + (0.35 * u_4_10053)) + (0.5 * self.g_STB_6438.get())), 0, 1));
            }
            i_3_10047 = i_3_10047 + 1;
        }
        a_4_10039 = self.g_pr_6407.r().getf(self.g_IX_6370.d[8].get());;
        m_4_10043 = i64f(m::round((26.0 * a_4_10039)));;
        i_4_10048 = 0;;
        'l6: while (i_4_10048 < m_4_10043) {
            u_5_10054 = self.f_hsh_938_0((((i_4_10048 as f64) * 2.3) + 4.0));;
            x_5_10064 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_4_10048 as f64) * 6.7)) * 160.0) - (self.g_t_6404.get() * (50.0 + (40.0 * u_5_10054)))), 160) - 14.0);;
            y_6_10070 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_4_10048 as f64) * 4.9)) * 76.0) + (self.g_t_6404.get() * (14.0 + (9.0 * u_5_10054)))), 76) - 6.0);;
            self.f_rect_23_1(x_5_10064, y_6_10070, 3, 1, &Arr::of(vec![244.0, 244.0, 252.0]), 0.75);
            self.f_px_20_3((x_5_10064 + 3.0), (i64f(m::floor(y_6_10070)) - 1), &Arr::of(vec![220.0, 224.0, 236.0]), 0.5);
            i_4_10048 = i_4_10048 + 1;
        }
        a_5_10040 = self.g_pr_6407.r().getf(self.g_IX_6370.d[7].get());;
        m_5_10044 = i64f(m::round((34.0 * a_5_10040)));;
        i_5_10049 = 0;;
        'l7: while (i_5_10049 < m_5_10044) {
            u_6_10055 = self.f_hsh_938_0((((i_5_10049 as f64) * 3.3) + 1.0));;
            x_6_10065 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_5_10049 as f64) * 7.7)) * 150.0) - (self.g_t_6404.get() * (44.0 + (40.0 * u_6_10055)))), 150) - 10.0);;
            y_7_10071 = (self.f_wrap_941_0(((self.f_hsh_938_0(((i_5_10049 as f64) * 5.1)) * 78.0) + (self.g_t_6404.get() * (26.0 + (14.0 * u_6_10055)))), 78) - 8.0);;
            self.f_rect_23_1(x_6_10065, y_7_10071, (if (u_6_10055 > 0.35) { 2 } else { 1 }), (if (u_6_10055 > 0.35) { 2 } else { 1 }), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            i_5_10049 = i_5_10049 + 1;
        }
        m_6_10045 = i64f(m::round((20.0 * a_5_10040)));;
        i_6_10050 = 0;;
        'l8: while (i_6_10050 < m_6_10045) {
            'c8: {
                u_7_10056 = self.f_wrap_941_0(((self.g_t_6404.get() * (0.75 + (0.3 * self.f_hsh_938_1(i_6_10050)))) + self.f_hsh_938_0(((i_6_10050 as f64) * 3.9))), 1);;
                w_4_10076 = (8.0 + (50.0 * self.f_hsh_938_0((((i_6_10050 * 7) as f64) + ((i64f(m::floor(((self.g_t_6404.get() * (0.75 + (0.3 * self.f_hsh_938_1(i_6_10050)))) + self.f_hsh_938_0(((i_6_10050 as f64) * 3.9))))) as f64) * 3.1)))));;
                v_5_10060 = i64f(m::round((w_4_10076 - (u_7_10056 * 26.0))));;
                if ((v_5_10060 < 0) || (v_5_10060 > 66)) {
                    break 'c8;
                }
                y_8_10072 = self.g_WY_6490.at(3).get(v_5_10060);;
                if (y_8_10072 > 66.0) {
                    break 'c8;
                }
                y_9_10073 = ((y_8_10072 - ((m::abs(m::sin((u_7_10056 * 9.4))) * 9.0) * (1.0 - u_7_10056))) - 1.0);;
                self.f_rect_23_4(v_5_10060, y_9_10073, 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_6_10050 = i_6_10050 + 1;
        }
    }

    fn f_glass_1002(&self) {
        let mut i_7027: i64 = 0;
        let mut a_7028: f64 = f64::NAN;
        let mut m_7029: i64 = 0;
        let mut u_7030: f64 = f64::NAN;
        let mut x_7031: f64 = f64::NAN;
        let mut y0_7033: i64 = 0;
        let mut j_7034: i64 = 0;
        let mut T_7035: f64 = f64::NAN;
        let mut n_7036: i64 = 0;
        let mut c_7037: Arr<f64> = <Arr<f64>>::u();
        let mut L_7039: f64 = f64::NAN;
        let mut hx_7040: f64 = f64::NAN;
        let mut u_2_10081: f64 = f64::NAN;
        let mut hx_2_10084: f64 = f64::NAN;
        a_7028 = self.f_clamp_936_0(((((self.g_pr_6407.r().getf(self.g_IX_6370.d[5].get()) * 0.75) + self.g_pr_6407.r().getf(self.g_IX_6370.d[6].get())) + (self.g_pr_6407.r().getf(self.g_IX_6370.d[11].get()) * 0.9)) + (self.g_pr_6407.r().getf(self.g_IX_6370.d[8].get()) * 0.45)), 0, 1);
        m_7029 = i64f(m::round((26.0 * a_7028)));
        c_7037 = self.f_mix_940(&self.g_SK_6409.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        if (m_7029 < 1) {
            return;
        }
        i_7027 = 0;;
        'l1: while (i_7027 < m_7029) {
            'c1: {
                T_7035 = (3.4 + (3.5 * self.f_hsh_938_0(((i_7027 as f64) * 3.1))));;
                n_7036 = i64f(m::floor(((self.g_t_6404.get() / T_7035) + self.f_hsh_938_0(((i_7027 as f64) * 7.9)))));;
                u_7030 = (((self.g_t_6404.get() / T_7035) + self.f_hsh_938_0(((i_7027 as f64) * 7.9))) - (n_7036 as f64));;
                y0_7033 = (2 + i64f(m::floor((self.f_hsh_938_0((((i_7027 as f64) * 5.3) + ((n_7036 as f64) * 1.7))) * 60.0))));;
                hx_7040 = (40.0 + (self.f_hsh_938_0((((i_7027 as f64) * 2.2) + ((n_7036 as f64) * 3.9))) * 92.0));;
                if (u_7030 < 0.35) {
                    self.f_px_20_0(i64f(m::round(hx_7040)), y0_7033, &c_7037, (u_7030 * 1.5));
                    if (u_7030 > 0.18) {
                        self.f_px_20_0((i64f(m::round(hx_7040)) + 1), y0_7033, &c_7037, 0.4);
                    }
                    break 'c1;
                }
                u_2_10081 = ((u_7030 - 0.35) / 0.65);;
                x_7031 = (hx_7040 - ((u_2_10081 * u_2_10081) * 150.0));;
                L_7039 = (5.0 + (u_2_10081 * 26.0));;
                j_7034 = 0;;
                'l2: while ((j_7034 as f64) < L_7039) {
                    'c2: {
                        hx_2_10084 = (x_7031 + (j_7034 as f64));;
                        if (((hx_2_10084 < 0.0) || (hx_2_10084 >= 128.0)) || (hx_2_10084 > (40.0 + (self.f_hsh_938_0((((i_7027 as f64) * 2.2) + ((n_7036 as f64) * 3.9))) * 92.0)))) {
                            break 'c2;
                        }
                        self.f_px_20_3(hx_2_10084, (y0_7033 + i64f(m::round(((1.7 * self.f_n1_942((hx_2_10084 / 13.0), i_7027)) + ((100.0 - hx_2_10084) * 0.045))))), &c_7037, ((if (j_7034 < 2) { 0.8 } else { (0.36 * (1.0 - ((j_7034 as f64) / L_7039))) }) * (0.6 + (0.4 * a_7028))));
                    }
                    j_7034 = j_7034 + 1;
                }
            }
            i_7027 = i_7027 + 1;
        }
    }

    fn f_paint_1011(&self) {
        self.f_sky_961();
        self.f_stars_963((((self.g_N_6402.get() * (1.0 - self.g_ROOF_6426.get())) * (1.0 - self.g_w1_6406.r().getf(self.g_IX_6370.d[4].get()))) * (((self.g_w1_6406.r().get(10) * 0.4) + 1.0) - self.g_w1_6406.r().get(10))));
        self.f_aurora_965((self.g_N_6402.get() * self.g_w1_6406.r().getf(self.g_IX_6370.d[2].get())));
        self.f_orbs_964();
        self.f_jet_975();
        self.f_roof_968();
        self.f_mass_978(self.g_w1_6406.r().getf(self.g_IX_6370.d[11].get()));
        self.f_rainbow_980();
        self.f_curtains_979((self.g_w1_6406.r().getf(self.g_IX_6370.d[5].get()) + (0.5 * self.g_w1_6406.r().getf(self.g_IX_6370.d[8].get()))));
        self.f_company_976();
        self.f_land_969();
        self.f_shades_966();
        self.f_glitter_970();
        if tr(self.g_S_6403.r().sfr_.r().on_.get()) {
            self.f_deck_971(0, 17);
            self.f_front_973();
            self.f_deck_971(17, 60);
        } else {
            self.f_deck_971(0, 60);
        }
        self.f_rags_977(self.g_w1_6406.r().getf(self.g_IX_6370.d[2].get()), 0);
        self.f_rags_977(self.g_w1_6406.r().getf(self.g_IX_6370.d[11].get()), 1);
        self.f_greyout_982(0);
        self.f_plunge_981(0);
        self.f_blit_950();
        self.f_wingLines_991();
        self.f_engine_988();
        self.f_vortex_1005();
        self.f_wing_992();
        self.f_runoff_1003();
        self.f_chunks_1006();
        self.f_greyout_982(1);
        self.f_plunge_981(1);
        self.f_lamps_999();
        self.f_outer_1001();
        self.f_glass_1002();
    }

    fn f_anon_1014(&self, c_7091: &R<S8>, o_7092: &R<S0>) {
        let mut pg_7093: Sym = Sym(0);
        let mut first_7094: bool = false;
        let mut hr_7095: f64 = f64::NAN;
        pg_7093 = { let t0 = o_7092.page_.get(); if t0.some() { t0 } else { (if (o_7092.wx_.get() == Sym(136)) { (if (o_7092.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7092.wx_.get() }) } };
        first_7094 = !(c_7091.st_.r().jnf9_.get()).some();
        hr_7095 = { let t1 = self.g_HOUR_6372.dg(o_7092.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        if !self.g_SC_6368.dg(pg_7093).some() {
            pg_7093 = Sym(136);;
        }
        self.g_t_6404.set(c_7091.t_.get());;
        self.g_dt_6405.set(m::min(0.1, { let t2 = c_7091.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        if !self.g_LS_6389.get().some() {
            self.f_build_955();
            self.f_mkEngine_987();
            self.f_mkRoof_967();
        }
        if first_7094 {
            { let t3 = c_7091.st_.get(); let t4 = self.f_fresh_1007(pg_7093, hr_7095); t3.jnf9_.set(t4); };
        }
        self.g_S_6403.set(c_7091.st_.r().jnf9_.get());;
        self.f_weather_1009(pg_7093, hr_7095, first_7094);
        self.f_fly_1010(pg_7093, hr_7095, first_7094);
        self.f_paint_1011();
    }

    fn f___frame_1016(&self, op_7097: f64, t_7098: f64, dt_7099: f64, tod_7100: Sym, wx_7101: Sym, wind_7102: f64, page_7103: Sym, haze_7104: f64, lights_7105: bool, k_7106: f64, tt_7107: f64, p_7108: f64) {
        let mut o_7109: R<S0> = <R<S0>>::u();
        let mut a_7110: R<S1> = <R<S1>>::u();
        let mut q_7111: R<S2> = <R<S2>>::u();
        let mut q_2_10112: R<S2> = <R<S2>>::u();
        let mut q_4_10114: R<S2> = <R<S2>>::u();
        let mut a_2_10115: R<S1> = <R<S1>>::u();
        let mut a_3_10116: R<S1> = <R<S1>>::u();
        let mut a_4_10117: R<S1> = <R<S1>>::u();
        if (op_7097 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jnf9_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7109 = R::new(S0 { tod_: Cell::new(tod_7100), wx_: Cell::new(wx_7101), wind_: Cell::new(wind_7102), haze_: Cell::new(haze_7104), lights_: Cell::new(lights_7105), future_: Cell::new(wx_7101), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7103) });
        self.g___c_308.t_.set(t_7098);;
        self.g___c_308.dt_.set(dt_7099);;
        if (op_7097 == 1.0) {
            q_7111 = self.f_evCtx_154(&o_7109, &self.g___c_308);;
            a_7110 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7106)), t0_: Cell::new(t_7098), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7107), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7110.clone());;
            if (a_7110.d_.r().start_.get()).some() {
                self.call0((a_7110.d_.r().start_.get()), &a_7110.clone(), &q_7111.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7110.skip_.get());;
            self.g___dur_311.set(a_7110.dur_.get());;
            if a_7110.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7097 == 2.0) {
            a_2_10115 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10115.clone().some() {
                a_2_10115.tt_.set(tt_7107);;
                a_2_10115.p_.set(p_7108);;
                if (a_2_10115.d_.r().draw_.get()).some() {
                    q_2_10112 = self.f_evCtx_154(&o_7109, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10115.d_.r().draw_.get()), &a_2_10115.clone(), &q_2_10112.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7097 == 3.0) {
            a_3_10116 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10116.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10116.d_.r().end_.get()).some() {
                    q_4_10114 = self.f_evCtx_154(&o_7109, &self.g___c_308);;
                    self.call2((a_3_10116.d_.r().end_.get()), &a_3_10116.clone(), &q_4_10114.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10117 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10117.clone().some() {
            a_4_10117.tt_.set(tt_7107);;
            a_4_10117.p_.set(p_7108);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1014(&self.g___c_308, &o_7109);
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

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7615: i64 = 0;
        let mut y_2_7616: i64 = 0;
        x_2_7615 = i64f(m::floor(x_1316));;
        y_2_7616 = i64f(m::floor(y_1317));;
        if ((((x_2_7615 < 0) || (y_2_7616 < 0)) || (x_2_7615 >= 128)) || (y_2_7616 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7616 * 128) + x_2_7615)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7615, y_2_7616, &col_1318, a_1319);
    }

    fn f_anon_1013(&self, e_7088: &R<S1>) {
        let mut a_7089: f64 = f64::NAN;
        let mut i_7090: i64 = 0;
        a_7089 = self.f_env_151(e_7088.p_.get(), 0.15, 0.6);
        i_7090 = 0;;
        'l1: while (i_7090 < 14) {
            self.f_ep_141(((70.0 + (e_7088.p_.get() * 46.0)) - (i_7090 as f64)), ((5.0 + (e_7088.p_.get() * 9.0)) - ((i_7090 as f64) * 0.2)), &(if (i_7090 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![184.0, 200.0, 255.0]) }), (a_7089 * (1.0 - ((i_7090 as f64) / 14.0))));
            i_7090 = i_7090 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1013 => { self.f_anon_1013(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
