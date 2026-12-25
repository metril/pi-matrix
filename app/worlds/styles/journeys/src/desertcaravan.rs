// Converted from the JS world "desertcaravan" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("desertcaravan.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 500.0, 4.0).night().ok(|q| (q.night && q.clear)),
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
    jdc3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jdc3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// n9 hr tw v hx pp b0 b1 sln fxn ddn eg cs sr dw cl rb rw rt fq fa fn mi we bl hl mt late ha
    d: [Cell<f64>; 29],
    x: Extra<f64>,
    w_: JC<R<S13>>,
    pr_: JC<R<S14>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    fp_: JC<Arr<R<S15>>>,
    df_: JC<Arr<R<S16>>>,
    lp_: JC<Arr<[f64; 3]>>,
    wq_: JC<Arr<f64>>,
    sl_: JC<R<S17>>,
    fx_: JC<R<S17>>,
    dd_: JC<R<S17>>,
    ck_: Cell<Sym>,
    a_: JC<R<S18>>,
    sfr_: JC<R<S20>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), fp_: Ld::ld(r), df_: Ld::ld(r), lp_: Ld::ld(r), wq_: Ld::ld(r), sl_: Ld::ld(r), fx_: Ld::ld(r), dd_: Ld::ld(r), ck_: Ld::ld(r), a_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 29] = [Sym(269), Sym(270), Sym(271), Sym(120), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(148), Sym(149), Sym(147), Sym(290), Sym(291), Sym(292), Sym(145)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 269 => Some(0), 270 => Some(1), 271 => Some(2), 120 => Some(3), 272 => Some(4), 273 => Some(5), 274 => Some(6), 275 => Some(7), 276 => Some(8), 277 => Some(9), 278 => Some(10), 279 => Some(11), 280 => Some(12), 281 => Some(13), 282 => Some(14), 283 => Some(15), 284 => Some(16), 285 => Some(17), 286 => Some(18), 287 => Some(19), 288 => Some(20), 289 => Some(21), 148 => Some(22), 149 => Some(23), 147 => Some(24), 290 => Some(25), 291 => Some(26), 292 => Some(27), 145 => Some(28), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S41>>,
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
    d: [JC<R<S22>>; 12],
    x: Extra<R<S22>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(161), Sym(193), Sym(133), Sym(143), Sym(146), Sym(141), Sym(135), Sym(150), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 161 => Some(3), 193 => Some(4), 133 => Some(5), 143 => Some(6), 146 => Some(7), 141 => Some(8), 135 => Some(9), 150 => Some(10), 134 => Some(11), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S22> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S22>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    /// fog lightning storm clear partly windy hail cloudy sleet rain downpour snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 12] = [Sym(193), Sym(150), Sym(134), Sym(136), Sym(138), Sym(137), Sym(146), Sym(161), Sym(141), Sym(133), Sym(143), Sym(135)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 193 => Some(0), 150 => Some(1), 134 => Some(2), 136 => Some(3), 138 => Some(4), 137 => Some(5), 146 => Some(6), 161 => Some(7), 141 => Some(8), 133 => Some(9), 143 => Some(10), 135 => Some(11), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> f64 { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    /// hail downpour rain sleet snow
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 5] = [Sym(146), Sym(143), Sym(133), Sym(141), Sym(135)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 143 => Some(1), 133 => Some(2), 141 => Some(3), 135 => Some(4), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    w_: Cell<f64>,
    a_: Cell<f64>,
    l_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S16 {
    h_: Cell<f64>,
    x_: Cell<f64>,
    g_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { h_: Ld::ld(r), x_: Ld::ld(r), g_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S17 {
    age_: Cell<f64>,
    x_: Cell<f64>,
    k_: Cell<f64>,
    id_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { age_: Ld::ld(r), x_: Ld::ld(r), k_: Ld::ld(r), id_: Ld::ld(r) } } }
pub struct S18 {
    /// A
    d: [JC<R<S19>>; 1],
    x: Extra<R<S19>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 1] = [Sym(67)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 67 => Some(0), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S19> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S19>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    d_: Cell<f64>,
    id_: Cell<Sym>,
    hd_: Cell<Sym>,
    ph_: Cell<f64>,
    am_: Cell<f64>,
    sh_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    o_: Cell<f64>,
    j_: Cell<f64>,
    seat_: Cell<f64>,
    sway_: Cell<f64>,
    ring_: Cell<f64>,
    shk_: Cell<f64>,
    sk0_: Cell<f64>,
    dirty_: Cell<f64>,
    chew_: Cell<f64>,
    sx_: Cell<f64>,
    dy_: Cell<f64>,
    mx_: Cell<f64>,
    my_: Cell<f64>,
    nx_: Cell<f64>,
    fb_: JC<Ta<u8>>,
    b_: JC<Arr<f64>>,
    x_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d_: Ld::ld(r), id_: Ld::ld(r), hd_: Ld::ld(r), ph_: Ld::ld(r), am_: Ld::ld(r), sh_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), o_: Ld::ld(r), j_: Ld::ld(r), seat_: Ld::ld(r), sway_: Ld::ld(r), ring_: Ld::ld(r), shk_: Ld::ld(r), sk0_: Ld::ld(r), dirty_: Ld::ld(r), chew_: Ld::ld(r), sx_: Ld::ld(r), dy_: Ld::ld(r), mx_: Ld::ld(r), my_: Ld::ld(r), nx_: Ld::ld(r), fb_: Ld::ld(r), b_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<R<S24>>,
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S21 {
    /// rain downpour sleet hail
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 4] = [Sym(133), Sym(143), Sym(141), Sym(146)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 143 => Some(1), 141 => Some(2), 146 => Some(3), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    s_: JC<Arr<Arr<Arr<f64>>>>,
    a_: JC<Arr<Arr<f64>>>,
    r_: JC<Arr<Arr<f64>>>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { s_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S23 {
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
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S24 {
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
    en_: JC<Arr<R<S25>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S25 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S26 {
    /// partly partly2 windy windy2
    d: [JC<R<S27>>; 4],
    x: Extra<R<S27>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 4] = [Sym(138), Sym(195), Sym(137), Sym(196)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 195 => Some(1), 137 => Some(2), 196 => Some(3), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> R<S27> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S27>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    x_: Cell<f64>,
    w_: Cell<f64>,
    h_: Cell<f64>,
    sd_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
    y_: Cell<f64>,
    d_: JC<Ta<u8>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r), sd_: Ld::ld(r), t_: Ld::ld(r), y_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S28 {
    m_: Cell<Sym>,
    p_: Cell<f64>,
    o_: JC<R<S31>>,
    hd_: JC<Arr<Sym>>,
    lie_: Cell<[f64; 6]>,
    l_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { m_: Ld::ld(r), p_: Ld::ld(r), o_: Ld::ld(r), hd_: Ld::ld(r), lie_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S29 {
    s_: Cell<f64>,
    leg_: Cell<f64>,
    P_: Cell<f64>,
    off_: Cell<f64>,
    tuft_: Cell<f64>,
    pal_: JC<Arr<Arr<f64>>>,
    top_: JC<Arr<[f64; 2]>>,
    head_: JC<Arr<Sym>>,
    pale_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { s_: Ld::ld(r), leg_: Ld::ld(r), P_: Ld::ld(r), off_: Ld::ld(r), tuft_: Ld::ld(r), pal_: Ld::ld(r), top_: Ld::ld(r), head_: Ld::ld(r), pale_: Ld::ld(r) } } }
pub struct S30 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S28>>>; 12],
    x: Extra<Arr<R<S28>>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 12] = [Sym(136), Sym(138), Sym(137), Sym(161), Sym(193), Sym(133), Sym(143), Sym(146), Sym(141), Sym(135), Sym(150), Sym(134)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 138 => Some(1), 137 => Some(2), 161 => Some(3), 193 => Some(4), 133 => Some(5), 143 => Some(6), 146 => Some(7), 141 => Some(8), 135 => Some(9), 150 => Some(10), 134 => Some(11), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Arr<R<S28>> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S28>>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S32 {
    /// A B C F E G K
    d: [JC<R<S29>>; 7],
    x: Extra<R<S29>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 7] = [Sym(67), Sym(68), Sym(69), Sym(72), Sym(71), Sym(73), Sym(77)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 67 => Some(0), 68 => Some(1), 69 => Some(2), 72 => Some(3), 71 => Some(4), 73 => Some(5), 77 => Some(6), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> R<S29> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S29>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// w u l x g s
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 6] = [Sym(121), Sym(119), Sym(110), Sym(122), Sym(105), Sym(117)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 119 => Some(1), 110 => Some(2), 122 => Some(3), 105 => Some(4), 117 => Some(5), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// cloudy rain downpour hail sleet snow
    d: [JC<Arr<[f64; 2]>>; 6],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 6] = [Sym(161), Sym(133), Sym(143), Sym(146), Sym(141), Sym(135)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 161 => Some(0), 133 => Some(1), 143 => Some(2), 146 => Some(3), 141 => Some(4), 135 => Some(5), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    d_: JC<Ta<u8>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { w_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S36 {
    /// dune arch fort rocks pool
    d: [JC<R<S35>>; 5],
    x: Extra<R<S35>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 5] = [Sym(160), Sym(162), Sym(164), Sym(163), Sym(165)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 160 => Some(0), 162 => Some(1), 164 => Some(2), 163 => Some(3), 165 => Some(4), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> R<S35> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S35>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    /// arch fort rocks
    d: [JC<Arr<[f64; 3]>>; 3],
    x: Extra<Arr<[f64; 3]>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 3] = [Sym(162), Sym(164), Sym(163)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 162 => Some(0), 164 => Some(1), 163 => Some(2), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> Arr<[f64; 3]> { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 3]>) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    /// A B C F E G
    d: [Cell<u16>; 6],
    x: Extra<u16>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 6] = [Sym(67), Sym(68), Sym(69), Sym(72), Sym(71), Sym(73)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 67 => Some(0), 68 => Some(1), 69 => Some(2), 72 => Some(3), 71 => Some(4), 73 => Some(5), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> u16 { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: u16) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// t e m y r l o
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 7] = [Sym(118), Sym(103), Sym(111), Sym(123), Sym(116), Sym(110), Sym(113)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 118 => Some(0), 103 => Some(1), 111 => Some(2), 123 => Some(3), 116 => Some(4), 110 => Some(5), 113 => Some(6), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> f64 { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
    _3_: Cell<f64>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S41 {
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 {  } } }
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
    g_HOUR_6376: R<S11>,
    g_SC_6381: R<S12>,
    g_PN_6382: Arr<Sym>,
    g_CAST_6383: R<S30>,
    g_HOLD_6384: Arr<Sym>,
    g_D_6385: Cell<f64>,
    g_U_6386: Cell<f64>,
    g_N_6387: Cell<f64>,
    g_S_6388: JC<R<S7>>,
    g_t_6389: Cell<f64>,
    g_dt_6390: Cell<f64>,
    g_w1_6391: JC<R<S13>>,
    g_pr_6392: JC<R<S14>>,
    g_SK_6393: JC<Arr<Arr<f64>>>,
    g_AMB_6394: JC<Arr<f64>>,
    g_DAMB_6395: JC<Arr<f64>>,
    g_HZ_6396: Cell<f64>,
    g_HZC_6397: JC<Arr<f64>>,
    g_SUN_6398: Cell<f64>,
    g_MOON_6399: Cell<f64>,
    g_WD_6400: Cell<f64>,
    g_LC_6401: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6402: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6403: JC<Arr<f64>>,
    g_RIA_6404: Cell<f64>,
    g_cv_6405: Cell<f64>,
    g_slu_6406: Cell<f64>,
    g_fld_6407: Cell<f64>,
    g_wet_6408: Cell<f64>,
    g_fl_6409: Cell<f64>,
    g_TOPL_6410: Cell<f64>,
    g_BED0_6411: Cell<f64>,
    g_BED1_6412: Cell<f64>,
    g_CX_6413: Cell<f64>,
    g_DRY_6414: Cell<f64>,
    g_CLOUD_6419: R<S26>,
    g_CIDS_6420: Arr<Sym>,
    g_EDGEP_6423: R<S34>,
    g_STAR_6426: JC<Arr<[f64; 3]>>,
    g_MM_6431: JC<Ta<u8>>,
    g_PEAK_6435: Arr<[f64; 4]>,
    g_MESA_6436: Arr<[f64; 3]>,
    g_D1_6440: JC<Ta<u8>>,
    g_D2_6441: JC<Ta<u8>>,
    g_PK1_6442: Arr<[f64; 4]>,
    g_PK2_6443: Arr<[f64; 4]>,
    g_SAND_6446: Arr<Arr<f64>>,
    g_SANDN_6447: Arr<Arr<f64>>,
    g_F2_6450: JC<Arr<Arr<f64>>>,
    g_PM__6459: R<S36>,
    g_KINDS_6466: Arr<Sym>,
    g_ORD_6469: Arr<[f64; 6]>,
    g_GM_6476: JC<Ta<u8>>,
    g_FB__6495: JC<Ta<u8>>,
    g_SHD_6496: Ta<u8>,
    g_TOPY_6497: Ta<i16>,
    g_fx0_6498: Cell<f64>,
    g_fx1_6499: Cell<f64>,
    g_fy0_6500: Cell<f64>,
    g_fy1_6501: Cell<f64>,
    g_LX_6502: Cell<i64>,
    g_COL__6508: Arr<Arr<f64>>,
    g_CAM_6514: R<S32>,
    g_CID_6515: Arr<Sym>,
    g_BIG_6516: Arr<Sym>,
    g_HMAP_6517: R<S39>,
    g_HP_6518: R<S33>,
    g_LOADS_6525: R<S38>,
    g_WEED_6533: Arr<Arr<Sym>>,
    g_WEB_6534: Cell<bool>,
    g_NM_6536: JC<Ta<f32>>,
}
impl Core for W {
    const ID: &'static str = "desertcaravan";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_HOUR_6376: Ld::ld(r), g_SC_6381: Ld::ld(r), g_PN_6382: Ld::ld(r), g_CAST_6383: Ld::ld(r), g_HOLD_6384: Ld::ld(r), g_D_6385: Ld::ld(r), g_U_6386: Ld::ld(r), g_N_6387: Ld::ld(r), g_S_6388: Ld::ld(r), g_t_6389: Ld::ld(r), g_dt_6390: Ld::ld(r), g_w1_6391: Ld::ld(r), g_pr_6392: Ld::ld(r), g_SK_6393: Ld::ld(r), g_AMB_6394: Ld::ld(r), g_DAMB_6395: Ld::ld(r), g_HZ_6396: Ld::ld(r), g_HZC_6397: Ld::ld(r), g_SUN_6398: Ld::ld(r), g_MOON_6399: Ld::ld(r), g_WD_6400: Ld::ld(r), g_LC_6401: Ld::ld(r), g_RC_6402: Ld::ld(r), g_RIM_6403: Ld::ld(r), g_RIA_6404: Ld::ld(r), g_cv_6405: Ld::ld(r), g_slu_6406: Ld::ld(r), g_fld_6407: Ld::ld(r), g_wet_6408: Ld::ld(r), g_fl_6409: Ld::ld(r), g_TOPL_6410: Ld::ld(r), g_BED0_6411: Ld::ld(r), g_BED1_6412: Ld::ld(r), g_CX_6413: Ld::ld(r), g_DRY_6414: Ld::ld(r), g_CLOUD_6419: Ld::ld(r), g_CIDS_6420: Ld::ld(r), g_EDGEP_6423: Ld::ld(r), g_STAR_6426: Ld::ld(r), g_MM_6431: Ld::ld(r), g_PEAK_6435: Ld::ld(r), g_MESA_6436: Ld::ld(r), g_D1_6440: Ld::ld(r), g_D2_6441: Ld::ld(r), g_PK1_6442: Ld::ld(r), g_PK2_6443: Ld::ld(r), g_SAND_6446: Ld::ld(r), g_SANDN_6447: Ld::ld(r), g_F2_6450: Ld::ld(r), g_PM__6459: Ld::ld(r), g_KINDS_6466: Ld::ld(r), g_ORD_6469: Ld::ld(r), g_GM_6476: Ld::ld(r), g_FB__6495: Ld::ld(r), g_SHD_6496: Ld::ld(r), g_TOPY_6497: Ld::ld(r), g_fx0_6498: Ld::ld(r), g_fx1_6499: Ld::ld(r), g_fy0_6500: Ld::ld(r), g_fy1_6501: Ld::ld(r), g_LX_6502: Ld::ld(r), g_COL__6508: Ld::ld(r), g_CAM_6514: Ld::ld(r), g_CID_6515: Ld::ld(r), g_BIG_6516: Ld::ld(r), g_HMAP_6517: Ld::ld(r), g_HP_6518: Ld::ld(r), g_LOADS_6525: Ld::ld(r), g_WEED_6533: Ld::ld(r), g_WEB_6534: Ld::ld(r), g_NM_6536: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1092(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8831: i64 = 0;
        let mut k_3_8832: i64 = 0;
        let mut k_4_8833: i64 = 0;
        let mut i_2_8834: i64 = 0;
        let mut i_3_8835: i64 = 0;
        let mut i_4_8836: i64 = 0;
        let mut p_2_8841: i64 = 0;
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
        i_2_8834 = 0;;
        'l2: while (i_2_8834 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8834 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8834 = i_2_8834 + 1;
        }
        i_3_8835 = 0;;
        'l3: while (i_3_8835 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8835 = i_3_8835 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8836 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8836 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8836 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8836; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8836, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8836, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8831 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8836; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8831) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8832 = (H_3761.geti(i_4_8836) - p_3765);;
                    k_4_8833 = (if (k_3_8832 < (-1)) { 0 } else { (if (k_3_8832 < 0) { 1 } else { (if (k_3_8832 == 0) { 2 } else { (if (k_3_8832 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8841 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8836; let t6 = self.f_sym_594((4096 + (((p_2_8841 * 5) + k_4_8833) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_clamp_936_0(&self, v_6555: f64, a_6556: i64, b_6557: i64) -> f64 {
        return (if (v_6555 < (a_6556 as f64)) { (a_6556 as f64) } else { (if (v_6555 > (b_6557 as f64)) { (b_6557 as f64) } else { v_6555 }) });
    }

    fn f_clamp_936_1(&self, v_6555: f64, a_6556: f64, b_6557: f64) -> f64 {
        return (if (v_6555 < a_6556) { a_6556 } else { (if (v_6555 > b_6557) { b_6557 } else { v_6555 }) });
    }

    fn f_sm_948(&self, q_6631: f64) -> f64 {
        let mut q_2_10201: f64 = f64::NAN;
        q_2_10201 = self.f_clamp_936_1(q_6631, 0.0, 1.0);;
        return ((q_2_10201 * q_2_10201) * (3.0 - (2.0 * q_2_10201)));
    }

    fn f_weights_1068(&self, pg_7459: Sym, hr_7460: f64, first_7461: bool) {
        let mut i_7462: i64 = 0;
        let mut n_7463: Sym = Sym(0);
        let mut q_7464: f64 = f64::NAN;
        let mut sum_7465: f64 = f64::NAN;
        let mut i_2_10609: i64 = 0;
        let mut i_3_10610: i64 = 0;
        let mut n_3_10612: Sym = Sym(0);
        let mut q_2_10613: f64 = f64::NAN;
        sum_7465 = 0.0;
        self.g_w1_6391.set(self.g_S_6388.r().w_.get());;
        self.g_pr_6392.set(self.g_S_6388.r().pr_.get());;
        i_7462 = 0;;
        'l1: while (i_7462 < 12) {
            n_7463 = self.g_PN_6382.get(i_7462);;
            if first_7461 {
                { let t0 = self.g_w1_6391.get(); let t1 = n_7463; let t2 = { let t3 = self.g_pr_6392.get(); let t4 = n_7463; let t5 = ((if (n_7463 == pg_7459) { 1 } else { 0 }) as f64); t3.ds(t4, t5); t5 }; t0.ds(t1, t2); };
            }
            self.g_w1_6391.r().ds(n_7463, (if (n_7463 == pg_7459) { m::min(1.0, (self.g_w1_6391.r().dg(n_7463) + (self.g_dt_6390.get() / 10.0))) } else { m::max(0.0, (self.g_w1_6391.r().dg(n_7463) - (self.g_dt_6390.get() / 10.0))) }));;
            sum_7465 = (sum_7465 + self.g_w1_6391.r().dg(n_7463));;
            i_7462 = i_7462 + 1;
        }
        i_2_10609 = 0;;
        'l2: while (i_2_10609 < 12) {
            n_3_10612 = self.g_PN_6382.get(i_2_10609);;
            { let t6 = self.g_w1_6391.get(); let t7 = n_3_10612; let t8 = t6.dg(t7); let t9 = (t8 / sum_7465); t6.ds(t7, t9);  };
            self.g_pr_6392.r().ds(n_3_10612, (if (n_3_10612 == pg_7459) { (if (self.g_S_6388.r().d[2].get() > 3.2) { m::min(1.0, (self.g_pr_6392.r().dg(n_3_10612) + (self.g_dt_6390.get() / 8.0))) } else { self.g_pr_6392.r().dg(n_3_10612) }) } else { m::max(0.0, (self.g_pr_6392.r().dg(n_3_10612) - (self.g_dt_6390.get() / 6.0))) }));;
            i_2_10609 = i_2_10609 + 1;
        }
        if first_7461 {
            self.g_S_6388.r().h_.r().setf(hr_7460, 1.0);;
        }
        i_3_10610 = 0;;
        'l3: while (i_3_10610 < 3) {
            { let t10 = (self.g_S_6388.r().h_.get()); let t11 = i_3_10610; let t12 = self.f_clamp_936_0((self.g_S_6388.r().h_.r().get(i_3_10610) + ((if ((i_3_10610 as f64) == hr_7460) { self.g_dt_6390.get() } else { (-self.g_dt_6390.get()) }) / 9.0)), 0, 1); t10.set(t11, t12); };
            i_3_10610 = i_3_10610 + 1;
        }
        q_7464 = ((self.g_S_6388.r().h_.r().get(0) + self.g_S_6388.r().h_.r().get(1)) + self.g_S_6388.r().h_.r().get(2));;
        self.g_D_6385.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(0) / q_7464)));;
        self.g_U_6386.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(1) / q_7464)));;
        self.g_N_6387.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(2) / q_7464)));;
        q_2_10613 = ((self.g_D_6385.get() + self.g_U_6386.get()) + self.g_N_6387.get());;
        self.g_D_6385.set((self.g_D_6385.get() / q_2_10613));;
        self.g_U_6386.set((self.g_U_6386.get() / q_2_10613));;
        self.g_N_6387.set((self.g_N_6387.get() / q_2_10613));;
    }

    fn f_go_1070(&self, k_7475: Sym, to_7476: f64, up_7477: i64, dn_7478: i64, dly_7479: i64, first_7468: bool) -> f64 {
        if first_7468 {
            self.g_S_6388.r().ds(k_7475, to_7476);;
        } else {
            if (self.g_S_6388.r().dg(k_7475) < to_7476) {
                if (self.g_S_6388.r().d[2].get() > ({ let t0 = dly_7479; if (t0 != 0) { t0 } else { 0 } } as f64)) {
                    self.g_S_6388.r().ds(k_7475, m::min(to_7476, (self.g_S_6388.r().dg(k_7475) + (self.g_dt_6390.get() / (up_7477 as f64)))));;
                }
            } else {
                self.g_S_6388.r().ds(k_7475, m::max(to_7476, (self.g_S_6388.r().dg(k_7475) - (self.g_dt_6390.get() / (dn_7478 as f64)))));;
            }
        }
        return self.g_S_6388.r().dg(k_7475);
    }

    fn f_mixw_954(&self, f_6647: u16) -> f64 {
        let mut r_6648: f64 = f64::NAN;
        let mut i_6649: i64 = 0;
        let mut v_6650: f64 = f64::NAN;
        r_6648 = 0.0;
        i_6649 = 0;;
        'l1: while (i_6649 < 12) {
            if tr({ let a_ = self.g_w1_6391.r().dg(self.g_PN_6382.get(i_6649)); v_6650 = a_; a_ }) {
                r_6648 = (r_6648 + (self.call3(f_6647, &(self.g_SC_6381.dg(self.g_PN_6382.get(i_6649)))) * v_6650));;
            }
            i_6649 = i_6649 + 1;
        }
        return r_6648;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_955(&self, f_6651: &FnV<dyn Fn(&W, &R<S22>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6652: f64 = f64::NAN;
        let mut g_6653: f64 = f64::NAN;
        let mut b_6654: f64 = f64::NAN;
        let mut i_6655: i64 = 0;
        let mut j_6656: i64 = 0;
        let mut v_6657: f64 = f64::NAN;
        let mut e_6658: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6659: f64 = f64::NAN;
        let mut hw_6660: [f64; 3] = <[f64; 3]>::u();
        let mut c_6661: Arr<f64> = <Arr<f64>>::u();
        r_6652 = 0.0;
        g_6653 = 0.0;
        b_6654 = 0.0;
        hw_6660 = [self.g_D_6385.get(), self.g_U_6386.get(), self.g_N_6387.get()];
        i_6655 = 0;;
        'l1: while (i_6655 < 12) {
            if tr({ let a_ = self.g_w1_6391.r().dg(self.g_PN_6382.get(i_6655)); v_6657 = a_; a_ }) {
                e_6658 = (f_6651.f())(self, &(self.g_SC_6381.dg(self.g_PN_6382.get(i_6655))));;
                j_6656 = 0;;
                'l2: while (j_6656 < 3) {
                    if tr({ let a_ = (vg(&hw_6660, j_6656) * v_6657); q_6659 = a_; a_ }) {
                        c_6661 = self.f_C_1(&e_6658.get(j_6656));
                        r_6652 = (r_6652 + (c_6661.get(0) * q_6659));;
                        g_6653 = (g_6653 + (c_6661.get(1) * q_6659));;
                        b_6654 = (b_6654 + (c_6661.get(2) * q_6659));;
                    }
                    j_6656 = j_6656 + 1;
                }
            }
            i_6655 = i_6655 + 1;
        }
        return Arr::<f64>::of(vec![r_6652, g_6653, b_6654]);
    }

    fn f_mix_939(&self, a_6562: &Arr<f64>, b_6563: &Arr<f64>, t_6564: f64) -> Arr<f64> {
        let mut a_6562 = a_6562.clone();
        let mut b_6563 = b_6563.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6562.get(0) + ((b_6563.get(0) - a_6562.get(0)) * t_6564)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6562.get(1) + ((b_6563.get(1) - a_6562.get(1)) * t_6564)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6562.get(2) + ((b_6563.get(2) - a_6562.get(2)) * t_6564)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_hsh_938_0(&self, n_6561: f64) -> f64 {
        let mut n_2_10177: f64 = f64::NAN;
        n_2_10177 = (m::sin(((n_6561 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10177 - (i64f(m::floor(n_2_10177)) as f64));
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

    fn f_make_595(&self, c_3777: &R<S23>) -> R<S20> {
        let mut f_3778: R<S20> = <R<S20>>::u();
        f_3778 = R::new(S20 { m_: JC::new(<R<S24>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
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
        let mut i_2_8844: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8844 = (K_3783 - 1);;
        'l2: while (i_2_8844 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8844) * ((i_2_8844 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8844);;
            o_3795.set(i_2_8844, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8844 = i_2_8844 - 1;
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
        let mut j_2_8828: i64 = 0;
        let mut f_2_8829: f64 = f64::NAN;
        let mut g_2_8830: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8829 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8830 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8828 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8829)) + (l_g_NZ_3703.get((a_3745 + j_2_8828)) * f_2_8829)) * (1.0 - g_2_8830)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8829)) + (l_g_NZ_3703.get((b_3746 + j_2_8828)) * f_2_8829)) * g_2_8830));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S20>) {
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
        let mut m_3824: R<S24> = <R<S24>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8847: i64 = 0;
        let mut y_3_8848: i64 = 0;
        let mut y_4_8849: i64 = 0;
        let mut y_5_8850: i64 = 0;
        let mut y_6_8851: i64 = 0;
        let mut x_3_8853: i64 = 0;
        let mut x_4_8854: i64 = 0;
        let mut x_5_8855: i64 = 0;
        let mut d_3_8857: f64 = f64::NAN;
        let mut c_3_8859: i64 = 0;
        let mut c_4_8860: i64 = 0;
        let mut c_5_8861: i64 = 0;
        let mut b_3_8863: f64 = f64::NAN;
        let mut a_3_8865: f64 = f64::NAN;
        let mut a_4_8866: f64 = f64::NAN;
        let mut i_3_8868: i64 = 0;
        let mut i_4_8869: i64 = 0;
        let mut i_5_8870: i64 = 0;
        let mut p_3_8872: i64 = 0;
        let mut p_4_8873: f64 = f64::NAN;
        let mut j_3_8875: i64 = 0;
        let mut j_4_8876: i64 = 0;
        let mut q_3_8878: i64 = 0;
        let mut q_4_8879: f64 = f64::NAN;
        let mut g_3_8881: i64 = 0;
        let mut g_4_8882: f64 = f64::NAN;
        let mut g_5_8883: f64 = f64::NAN;
        let mut g_6_8884: f64 = f64::NAN;
        let mut g_7_8885: f64 = f64::NAN;
        let mut g_8_8886: f64 = f64::NAN;
        let mut e_3_8888: f64 = f64::NAN;
        let mut e_4_8889: R<S25> = <R<S25>>::u();
        let mut hi_3_8892: f64 = f64::NAN;
        let mut lo_3_8894: f64 = f64::NAN;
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
                g_3_8881 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8881, (a_3813 / d_3816));;
                    H_3822.set(g_3_8881, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8881, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8888 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8888 > 1.01) {
            i_3_8868 = 0;;
            'l5: while (i_3_8868 < A_3821.len()) {
                { let t0 = i_3_8868; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8868) - 0.45) * e_3_8888)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8868; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8868) - 0.4) * e_3_8888)), 0, 1); U_3823.set(t2, t3); };
                i_3_8868 = i_3_8868 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S24 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S25>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8853 = 0;;
        'l6: while (x_3_8853 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8853; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8853; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8847 = 0;;
            'l7: while (y_2_8847 < h_3806) {
                if (A_3821.get(((((y_2_8847 + 1) * s_3807) + x_3_8853) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8853) < 0) {
                        m_3824.ty_.r().seti(x_3_8853, y_2_8847);;
                    }
                    m_3824.by_.r().seti(x_3_8853, y_2_8847);;
                }
                y_2_8847 = y_2_8847 + 1;
            }
            x_3_8853 = x_3_8853 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S25>>::of(vec![]));;
        i_4_8869 = 0;;
        'l8: while (i_4_8869 < 2) {
            c_3_8859 = 0;; y_3_8848 = 1;;
            'l9: while (y_3_8848 <= h_3806) {
                if (A_3821.get(((y_3_8848 * s_3807) + (if (i_4_8869 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8859 = c_3_8859 + 1;
                }
                y_3_8848 = y_3_8848 + 1;
            }
            q_3_8878 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8869; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8859 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8859 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8889 = R::new(S25 { p_: JC::new(Ta::<i32>::new(((q_3_8878 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8878 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8878 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8878 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8889.clone());
            d_3_8857 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8869 * 40) as f64));;
            x_4_8854 = 0;;
            'l10: while (x_4_8854 < q_3_8878) {
                u_3802 = (((x_4_8854 as f64) + 0.5) / (q_3_8878 as f64));;
                j_3_8875 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8854 as f64) * 1.35)))));;
                if (i_4_8869 != 0) {
                    j_3_8875 = ((w_3805 - 1) - j_3_8875);;
                }
                g_4_8882 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8865 = self.f_cl_590_2((m::pow(g_4_8882, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8854 as f64) * 0.17) / sx_3803) + d_3_8857), 3.0) * 2.0) + self.f_nz_591(((((x_4_8854 as f64) * 0.45) / sx_3803) + d_3_8857), 9.0))))), 0.05, 1);;
                a_4_8866 = (1.0 - ((1.0 - a_3_8865) * m::min(1.0, ((x_4_8854 as f64) / 3.0))));;
                b_3_8863 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8854 as f64) * 0.09) / sx_3803) + d_3_8857), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8849 = (h_3806 - 1);;
                'l11: while (y_4_8849 >= 0) {
                    if (A_3821.get(((((y_4_8849 + 1) * s_3807) + j_3_8875) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8849 as f64);;
                        }
                        lo_3826 = (y_4_8849 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8849 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8849 = y_4_8849 - 1;
                }
                if ((x_4_8854 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8854 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8889.m_.r().set(x_4_8854, (0.85 * m::min(1.0, (((x_4_8854 + 1) as f64) / 4.0))));;
                y_5_8850 = 0;;
                'l12: while (y_5_8850 < h_3806) {
                    'c12: {
                        g_5_8883 = (b_3_8863 + ((((y_5_8850 as f64) + 0.5) - b_3_8863) / (if ((y_5_8850 as f64) < b_3_8863) { a_4_8866 } else { (0.2 + (0.8 * a_4_8866)) })));;
                        p_3_8872 = i64f(m::floor(g_5_8883));;
                        if (((p_3_8872 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8872 > (-5))) {
                            p_3_8872 = 0;;
                        }
                        c_4_8860 = ((y_5_8850 * q_3_8878) + x_4_8854);;
                        if ((p_3_8872 < 0) || (p_3_8872 >= h_3806)) {
                            e_4_8889.k_.r().seti(c_4_8860, 0);;
                            break 'c12;
                        }
                        e_4_8889.p_.r().seti(c_4_8860, ((p_3_8872 * w_3805) + j_3_8875));;
                        g_6_8884 = ((0.5 + (self.f_nz_591((((((x_4_8854 as f64) * 0.1) / sx_3803) + ((y_5_8850 as f64) * 0.05)) + d_3_8857), ((((y_5_8850 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8854 as f64) * 0.31) / sx_3803) + d_3_8857), ((((y_5_8850 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8889.k_.get(); let t15 = c_4_8860; let t16 = self.f_cl_590_1((((g_6_8884 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8872 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8889.k_.get(); let t18 = c_4_8860; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8854 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8885 = self.f_cl_590_1((((p_3_8872 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8889.v_.get(); let t22 = c_4_8860; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8885)) + (0.4 * self.f_nz_591(((((x_4_8854 as f64) * 0.13) / sx_3803) + d_3_8857), ((((y_5_8850 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8869 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8850 = y_5_8850 + 1;
                }
                x_4_8854 = x_4_8854 + 1;
            }
            i_4_8869 = i_4_8869 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8870 = 0;;
        'l13: while (i_5_8870 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8870)) {
                y_6_8851 = 0;;
                'l14: while (y_6_8851 < h_3806) {
                    'c14: {
                        x_5_8855 = 0;;
                        'l15: while ((x_5_8855 < w_3805) && (A_3821.get((((y_6_8851 + 1) * s_3807) + (if (i_5_8870 != 0) { (w_3805 - x_5_8855) } else { (x_5_8855 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8851 * w_3805) + (if (i_5_8870 != 0) { ((w_3805 - 1) - x_5_8855) } else { x_5_8855 })), 1);;
                            x_5_8855 = x_5_8855 + 1;
                        }
                        if (x_5_8855 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8876 = 0;;
                        'l16: while ((j_4_8876 < 26) && ((x_5_8855 + j_4_8876) < w_3805)) {
                            c_5_8861 = (if (i_5_8870 != 0) { (((w_3805 - 1) - x_5_8855) - j_4_8876) } else { (x_5_8855 + j_4_8876) });;
                            g_8_8886 = ((0.45 + (self.f_nz_591(((((c_5_8861 as f64) * 0.09) / sx_3803) + ((i_5_8870 * 40) as f64)), ((((y_6_8851 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8861 as f64) * 0.3) / sx_3803), ((((y_6_8851 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8851 * w_3805) + c_5_8861); let t26 = m::max(m_3824.F_.r().get(((y_6_8851 * w_3805) + c_5_8861)), (1.0 - self.f_cl_590_1((((j_4_8876 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8886, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8851 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8861 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8851 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8876 = j_4_8876 + 1;
                        }
                    }
                    y_6_8851 = y_6_8851 + 1;
                }
            }
            i_5_8870 = i_5_8870 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8873 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8879 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8873) + (((v3_3801 - 0.5) * q_4_8879) * 0.4)));;
        lo_3_8894 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8892 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8894 = { let a_ = f_3796.rest_.get(); hi_3_8892 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8894, hi_3_8892))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S20>, w_3831: f64, t_3832: f64) -> R<S20> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S24> = <R<S24>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8895: f64 = f64::NAN;
        let mut p_2_8896: i64 = 0;
        let mut p_3_8897: f64 = f64::NAN;
        let mut p_4_8898: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8899: i64 = 0;
        let mut a_3_8900: f64 = f64::NAN;
        let mut u_2_8901: f64 = f64::NAN;
        let mut u_3_8902: f64 = f64::NAN;
        let mut u_4_8903: f64 = f64::NAN;
        let mut i_3_8905: i64 = 0;
        let mut k_3_8907: f64 = f64::NAN;
        let mut k_4_8908: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8895 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8895 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8895) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8895);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8895);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8895 < 0.004)) {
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
        if ((w_2_8895 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8895 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8899 = 0;;
            'l1: while (a_2_8899 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8899 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8896 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8896 > 0) && ((p_2_8896 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8896) - m_3838.ty_.r().geti(p_2_8896)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8899 = a_2_8899 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8897 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8897) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8897) as f64)) + (((m_3838.by_.r().getif(p_3_8897) - m_3838.ty_.r().getif(p_3_8897)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8900 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8898 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8898 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8905 = 0;;
            'l2: while (i_3_8905 < p_4_8898.len()) {
                'c2: {
                    u_2_8901 = (f_3830.ub_.get() - p_4_8898.at(i_3_8905)[0]);;
                    if (u_2_8901 < 0.0) {
                        break 'c2;
                    }
                    u_3_8902 = ((if (u_2_8901 < 0.07) { (u_2_8901 / 0.07) } else { m::exp(((-(u_2_8901 - 0.07)) * 4.2)) }) * p_4_8898.at(i_3_8905)[1]);;
                    if (u_3_8902 >= a_3_8900) {
                        a_3_8900 = u_3_8902;;
                        {  let t16 = ((if (((i_3_8905 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8905) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8905 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8905 = i_3_8905 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8903 = ((f_3830.ub_.get() - p_4_8898.at(1)[0]) - 0.03);;
                k_3_8907 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8903 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8903 < k_3_8907) { 1.0 } else { m::exp(((-(u_4_8903 - k_3_8907)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8908 = (self.f_cl_590_1(((w_2_8895 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8900 < 0.02) { 1e-9 } else { (a_3_8900 * k_4_8908) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8908)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_ease_952_0(&self, a_6641: f64, b_6642: i64, m_6643: f64) -> f64 {
        return (if (a_6641 < (b_6642 as f64)) { m::min((b_6642 as f64), (a_6641 + m_6643)) } else { m::max((b_6642 as f64), (a_6641 - m_6643)) });
    }

    fn f_mood_1069(&self, pg_7466: Sym, hr_7467: f64, first_7468: bool) {
        let mut i_7469: i64 = 0;
        let mut q_7470: f64 = f64::NAN;
        let mut n_7471: Sym = Sym(0);
        let mut a_7472: bool = false;
        let mut sf_7474: R<S20> = <R<S20>>::u();
        let mut q_2_10614: f64 = f64::NAN;
        let mut q_3_10615: f64 = f64::NAN;
        let mut q_4_10616: f64 = f64::NAN;
        let mut q_5_10617: f64 = f64::NAN;
        let mut a_3_10620: bool = false;
        self.g_cv_6405.set(self.f_go_1070(Sym(139), ((if (pg_7466 == Sym(135)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7468));;
        self.g_slu_6406.set(self.f_go_1070(Sym(140), ((if (pg_7466 == Sym(141)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7468));;
        self.g_fld_6407.set(self.f_go_1070(Sym(142), ((if (pg_7466 == Sym(143)) { 1 } else { 0 }) as f64), 13, 13, 4, first_7468));;
        self.g_wet_6408.set(self.f_go_1070(Sym(144), { let t0 = ({ let t1: f64 = 1.0; let t2: f64 = 1.0; let t3: f64 = 0.6; let t4: f64 = 0.15; R::new(S21 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) }).dg(pg_7466); if tr(t0) { t0 } else { 0.0 } }, 10, 15, 4, first_7468));;
        let _ = self.f_go_1070(Sym(145), ((if (pg_7466 == Sym(146)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7468);
        let _ = self.f_go_1070(Sym(147), (if (pg_7466 == Sym(133)) { 1.0 } else { (if (pg_7466 == Sym(143)) { 0.5 } else { 0.0 }) }), 22, (if re_test("snow|sleet|storm|hail", &self.st.str(pg_7466)) { 9 } else { 70 }), 8, first_7468);
        let _ = self.f_go_1070(Sym(148), ((if ((pg_7466 == Sym(136)) && (hr_7467 == 0.0)) { 1 } else { 0 }) as f64), 6, 4, 6, first_7468);
        let _ = self.f_go_1070(Sym(149), ((if ((pg_7466 == Sym(137)) || (pg_7466 == Sym(134))) { 1 } else { 0 }) as f64), 4, 1000000000, 3, first_7468);
        if (((self.g_S_6388.r().d[23].get() > 0.5) && (pg_7466 != Sym(137))) && (pg_7466 != Sym(134))) {
            self.g_S_6388.r().d[23].set(0.4);;
        }
        self.g_WD_6400.set(self.f_mixw_954(1071));;
        self.g_HZ_6396.set(self.f_mixw_954(1072));;
        self.g_SUN_6398.set(self.f_mixw_954(1073));;
        self.g_MOON_6399.set(self.f_mixw_954(1074));;
        self.g_DRY_6414.set(((self.f_clamp_936_0((((1.0 - (self.g_wet_6408.get() * 1.6)) - (self.g_slu_6406.get() * 2.0)) - self.g_fld_6407.get()), 0, 1) * (1.0 - (0.6 * self.g_cv_6405.get()))) * (1.0 - self.g_w1_6391.r().d[0].get())));;
        self.g_SK_6393.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7484: f64 = b0_;         return self.f_mixc_955(&{ let m_7484 = m_7484.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S22>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S22>| -> Arr<Arr<f64>> { { let mut e_7485: R<S22> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7485.s_.r().at(0).getf(m_7484), e_7485.s_.r().at(1).getf(m_7484), e_7485.s_.r().at(2).getf(m_7484)]);
 } }); FnV::of(r_) });
 }));;
        self.g_AMB_6394.set(self.f_mixc_955(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S22>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S22>| -> Arr<Arr<f64>> { { let mut e_7486: R<S22> = a0_.clone();         return e_7486.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6395.set(self.f_mixc_955(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S22>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S22>| -> Arr<Arr<f64>> { { let mut e_7487: R<S22> = a0_.clone();         return e_7487.r_.get();
 } }); FnV::of(r_) }));;
        self.g_HZC_6397.set(self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.6));;
        self.g_LC_6401.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6402.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6403.set((if (self.g_N_6387.get() > 0.5) { self.f_C_1(&Arr::of(vec![212.0, 226.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6404.set(m::max(((self.g_U_6386.get() * self.g_SUN_6398.get()) * 0.95), ((self.g_N_6387.get() * self.g_MOON_6399.get()) * 0.7)));;
        self.g_TOPL_6410.set(0.0);;
        self.g_S_6388.r().d[27].set(0.0);;
        if (pg_7466 == Sym(150)) {
            { let t5 = self.g_S_6388.get(); let t6 = t5.d[19].get(); let t7 = (t6 - self.g_dt_6390.get()); t5.d[19].set(t7);  };
            if (self.g_S_6388.r().d[19].get() <= 0.0) {
                { let t8 = self.g_S_6388.get(); let t9 = t8.d[21].get(); let n_ = t9 + 1.0; t8.d[21].set(n_);  };
                { let t10 = self.g_S_6388.get(); let t11 = (5.2 + (self.f_hsh_938_0(self.g_S_6388.r().d[21].get()) * 2.2)); t10.d[19].set(t11); };
                self.g_S_6388.r().d[20].set(0.95);;
            }
        }
        self.g_S_6388.r().d[20].set(m::max(0.0, (self.g_S_6388.r().d[20].get() - self.g_dt_6390.get())));;
        q_7470 = (if (self.g_S_6388.r().d[20].get() > 0.6) { ((0.95 - self.g_S_6388.r().d[20].get()) / 0.35) } else { (self.g_S_6388.r().d[20].get() / 0.6) });;
        self.g_fl_6409.set(0.0);;
        sf_7474 = { let t12 = self.g_S_6388.r().sfr_.get(); if t12.some() { t12 } else { { let t13 = self.g_S_6388.get(); let t14 = self.f_make_595(&R::new(S23 { id_: Cell::new(Sym(151)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(36.0), top_: Cell::new(2.0), base_: Cell::new(19.0), ground_: Cell::new(34.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(153)), free_: Cell::new([10.0, 62.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(152)) })); t13.sfr_.set(t14.clone()); t14 } } };
        let _ = self.f_step_599(&sf_7474, self.g_w1_6391.r().d[1].get(), self.g_t_6389.get());
        self.g_fl_6409.set(m::max(self.g_fl_6409.get(), sf_7474.flash_.get()));;
        if tr(sf_7474.on_.get()) {
            self.g_LX_6502.set(i64f(m::round(sf_7474.fx_.get())));;
        }
        q_2_10614 = self.f_sm_948(((self.g_w1_6391.r().d[1].get() - 0.3) / 0.6));;
        if (q_2_10614 > 0.0) {
            self.g_TOPL_6410.set((q_2_10614 * (((self.g_D_6385.get() * 0.2) + ((self.g_U_6386.get() + self.g_N_6387.get()) * 0.08)) + (self.g_fl_6409.get() * 0.5))));;
            if ((q_2_10614 * (0.2 + (0.75 * self.g_fl_6409.get()))) > self.g_RIA_6404.get()) {
                self.g_RIA_6404.set((q_2_10614 * (0.2 + (0.75 * self.g_fl_6409.get()))));;
                self.g_S_6388.r().d[27].set(1.0);;
                self.g_RIM_6403.set(self.f_C_1(&(if (self.g_D_6385.get() > 0.5) { Arr::of(vec![255.0, 255.0, 255.0]) } else { (if (self.g_U_6386.get() > 0.5) { Arr::of(vec![255.0, 216.0, 168.0]) } else { Arr::of(vec![240.0, 228.0, 255.0]) }) })));;
            }
        }
        if (self.g_fl_6409.get() > 0.02) {
            { let t15 = self.g_SK_6393.get(); let t16 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6409.get() * 0.4)); t15.set(2, t16); };
            { let t17 = self.g_SK_6393.get(); let t18 = self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![236.0, 232.0, 255.0]), (self.g_fl_6409.get() * 0.14)); t17.set(1, t18); };
        }
        if ((self.g_w1_6391.r().d[2].get() > 0.1) && (self.g_U_6386.get() > 0.3)) {
            q_3_10615 = ((self.g_w1_6391.r().d[2].get() * self.g_U_6386.get()) * 0.6);;
            if (q_3_10615 > self.g_RIA_6404.get()) {
                self.g_RIA_6404.set(q_3_10615);;
                self.g_RIM_6403.set(self.f_C_1(&Arr::of(vec![255.0, 192.0, 112.0])));;
            }
        }
        i_7469 = 0;;
        'l1: while (i_7469 < 4) {
            n_7471 = self.g_CIDS_6420.get(i_7469);;
            a_7472 = (self.st.replace(n_7471, "2", "") == pg_7466);;
            if first_7468 {
                self.g_S_6388.r().m_.r().set((n_7471.0 as f64), (if a_7472 { self.g_CLOUD_6419.dg(n_7471).x_.get() } else { 132.0 }));;
            }
            q_4_10616 = self.g_S_6388.r().m_.r().get((n_7471.0 as f64));;
            if a_7472 {
                if (q_4_10616 > 131.0) {
                    q_4_10616 = -72.0;;
                }
                { let t19 = (self.g_S_6388.r().m_.get()); let t20 = n_7471; let t21 = (q_4_10616 + self.f_clamp_936_1((self.g_CLOUD_6419.dg(n_7471).x_.get() - q_4_10616), (-14.0 * self.g_dt_6390.get()), (14.0 * self.g_dt_6390.get()))); t19.set((t20.0 as f64), t21); };
            } else {
                if (q_4_10616 < 131.0) {
                    self.g_S_6388.r().m_.r().set((n_7471.0 as f64), (q_4_10616 + (13.0 * self.g_dt_6390.get())));;
                }
            }
            i_7469 = i_7469 + 1;
        }
        { let t22 = self.g_S_6388.get(); let t23 = t22.d[15].get(); let t24 = (t23 + (self.g_dt_6390.get() * (0.5 + (self.g_WD_6400.get() * 3.0)))); t22.d[15].set(t24);  };
        { let t25 = self.g_S_6388.get(); let t26 = t25.d[13].get(); let t27 = (t26 + ((self.g_dt_6390.get() * 34.0) * self.f_clamp_936_1(self.g_WD_6400.get(), 0.4, 1.3))); t25.d[13].set(t27);  };
        { let t28 = self.g_S_6388.get(); let t29 = t28.d[14].get(); let t30 = (t29 + self.g_dt_6390.get()); t28.d[14].set(t30);  };
        { let t31 = self.g_S_6388.get(); let t32 = t31.d[12].get(); let t33 = (t32 + (13.0 * self.g_dt_6390.get())); t31.d[12].set(t33);  };
        { let t34 = self.g_S_6388.get(); let t35 = t34.d[18].get(); let t36 = (t35 + self.g_dt_6390.get()); t34.d[18].set(t36);  };
        q_5_10617 = { let t37 = { let t38 = { let t39 = self.g_S_6388.r().d[17].get(); if tr(t39) { ((self.g_S_6388.r().d[18].get() > 8.0) as i64 as f64) } else { t39 } }; if tr(t38) { ((self.g_S_6388.r().d[18].get() < 85.0) as i64 as f64) } else { t38 } }; if tr(t37) { ((hr_7467 == 0.0) as i64 as f64) } else { t37 } };;
        { let t40 = self.g_S_6388.get(); let t41 = self.f_clamp_936_1((self.g_S_6388.r().d[16].get() + (if tr(q_5_10617) { (self.g_dt_6390.get() / 7.0) } else { ((-self.g_dt_6390.get()) / 10.0) })), 0.0, 1.0); t40.d[16].set(t41); };
        a_3_10620 = ((hr_7467 == 0.0) && ((pg_7466 == Sym(136)) || (pg_7466 == Sym(138))));;
        { let t42 = self.g_S_6388.get(); let t43 = (if first_7468 { ((if a_3_10620 { 0 } else { 60 }) as f64) } else { self.f_ease_952_0(self.g_S_6388.r().d[11].get(), (if a_3_10620 { 0 } else { 60 }), (self.g_dt_6390.get() * 12.0)) }); t42.d[11].set(t43); };
    }

    fn f_wrap_951_0(&self, v_6639: i64, n_6640: i64) -> f64 {
        return ((((v_6639 as f64) % (n_6640 as f64)) + (n_6640 as f64)) % (n_6640 as f64));
    }

    fn f_kindAt_998(&self, i_6987: i64) -> Sym {
        let mut b_6988: i64 = 0;
        b_6988 = i64f(m::floor(((i_6987 as f64) / 6.0)));
        return self.g_KINDS_6466.clone().getf(vg(&(self.g_ORD_6469.clone().getf(self.f_wrap_951_0(b_6988, 3))), (i_6987 - (b_6988 * 6))));
    }

    fn f_spotAt_999(&self, i_6989: i64) -> f64 {
        return (((i_6989 * 144) as f64) + (26.0 * (self.f_hsh_938_0(((i_6989 as f64) * 3.7)) - 0.5)));
    }

    fn f_lead_1079(&self, p_7488: f64) -> f64 {
        return (98.0 + (92.0 * (1.0 - m::cos((p_7488 * 6.283185307179586)))));
    }

    fn f_ease_952_1(&self, a_6641: f64, b_6642: f64, m_6643: f64) -> f64 {
        return (if (a_6641 < b_6642) { m::min(b_6642, (a_6641 + m_6643)) } else { m::max(b_6642, (a_6641 - m_6643)) });
    }

    fn f_wrap_951_1(&self, v_6639: f64, n_6640: i64) -> f64 {
        return (((v_6639 % (n_6640 as f64)) + (n_6640 as f64)) % (n_6640 as f64));
    }

    fn f_dip_1008(&self, x_7051: f64) -> i64 {
        return i64f(m::round(((2.0 * self.f_sm_948(((x_7051 - self.g_BED0_6411.get()) / 9.0))) * self.f_sm_948(((self.g_BED1_6412.get() - x_7051) / 9.0)))));
    }

    fn f_feet_1082(&self, a_7508: &R<S19>, k_7509: &R<S29>, p0_7510: f64, pg_7511: Sym) {
        let mut i_7512: i64 = 0;
        let mut off_7513: f64 = f64::NAN;
        if ((a_7508.sx_.get() < -14.0) || (a_7508.sx_.get() > 142.0)) {
            return;
        }
        i_7512 = 0;
        'l1: while (i_7512 < 4) {
            off_7513 = (((if ((i32i(i_7512) & i32i(1)) != 0) { 0.5 } else { 0.0 }) + (if ((i32i(i_7512) & i32i(2)) != 0) { 0.06 } else { 0.0 })) - 0.62);
            if (i64f(m::floor((a_7508.ph_.get() + off_7513))) > i64f(m::floor((p0_7510 + off_7513)))) {
                if (self.g_S_6388.r().fp_.r().len() > 190) {
                    let _ = self.g_S_6388.r().fp_.r().shift();
                }
                let _ = (self.g_S_6388.r().fp_.get()).push(R::new(S15 { x_: Cell::new(((a_7508.x_.get() + ((if ((i32i(i_7512) & i32i(2)) != 0) { (-6.2) } else { 6.0 }) * k_7509.s_.get())) - (k_7509.P_.get() * 0.31))), y_: Cell::new((((if ((i32i(i_7512) & i32i(1)) != 0) { 57 } else { 58 }) + self.f_dip_1008(a_7508.sx_.get())) as f64)), w_: Cell::new(((if (k_7509.s_.get() > 1.0) { 3 } else { 2 }) as f64)), a_: Cell::new(0.0), l_: Cell::new(((if (pg_7511 == Sym(135)) { 60 } else { 16 }) as f64)) }));
            }
            i_7512 = i_7512 + 1;
        }
    }

    fn f_wrap_951_2(&self, v_6639: f64, n_6640: f64) -> f64 {
        return (((v_6639 % n_6640) + n_6640) % n_6640);
    }

    fn f_lerp_937_0(&self, a_6558: f64, b_6559: f64, t_6560: f64) -> f64 {
        return (a_6558 + ((b_6559 - a_6558) * t_6560));
    }

    fn f_hgt_1027(&self, k_7178: &R<S29>, d_7179: f64) -> [f64; 2] {
        return [self.f_lerp_937_0(k_7178.leg_.get(), 0.6, self.f_sm_948(((d_7179 - 0.4) / 0.6))), self.f_lerp_937_0(k_7178.leg_.get(), 0.8, self.f_sm_948((d_7179 * 1.8)))];
    }

    fn f_headAt_1026(&self, a_7173: &R<S19>) -> [f64; 2] {
        let mut k_7174: R<S29> = <R<S29>>::u();
        let mut q_7175: Arr<f64> = <Arr<f64>>::u();
        let mut s_7176: f64 = f64::NAN;
        let mut hf_7177: f64 = f64::NAN;
        k_7174 = self.g_CAM_6514.dg(a_7173.id_.get());
        q_7175 = { let t0 = self.g_HP_6518.dg(a_7173.hd_.get()); if t0.some() { t0 } else { self.g_HP_6518.d[0].get() } };
        s_7176 = k_7174.s_.get();
        hf_7177 = (self.f_hgt_1027(&k_7174, a_7173.d_.get()))[1];
        return (if (a_7173.id_.get() == Sym(77)) { [(q_7175.get(0) * 0.8), (if tr(q_7175.get(2)) { (q_7175.get(1) - 0.6) } else { (hf_7177 + (q_7175.get(1) * 0.8)) })] } else { [(q_7175.get(0) * (0.5 + (s_7176 * 0.5))), (if tr(q_7175.get(2)) { q_7175.get(1) } else { (hf_7177 + (q_7175.get(1) * s_7176)) })] });
    }

    fn f_march_1080(&self, pg_7489: Sym, hr_7490: f64, first_7491: bool) {
        let mut K_7492: R<S28> = <R<S28>>::u();
        let mut i_7493: i64 = 0;
        let mut a_7494: R<S19> = <R<S19>>::u();
        let mut k_7495: R<S29> = <R<S29>>::u();
        let mut q_7496: f64 = f64::NAN;
        let mut m_7497: i64 = 0;
        let mut want_7498: f64 = f64::NAN;
        let mut busy_7499: i64 = 0;
        let mut key_7500: Sym = Sym(0);
        let mut h_7501: f64 = f64::NAN;
        let mut sp_7502: f64 = f64::NAN;
        let mut v_7503: f64 = f64::NAN;
        let mut p0_7504: f64 = f64::NAN;
        let mut d0_7505: f64 = f64::NAN;
        let mut big_7506: i64 = 0;
        let mut i_3_10622: Sym = Sym(0);
        let mut i_4_10623: Sym = Sym(0);
        let mut i_5_10624: i64 = 0;
        let mut i_6_10625: i64 = 0;
        let mut i_7_10626: i64 = 0;
        let mut m_2_10627: i64 = 0;
        let mut k_3_10629: R<S29> = <R<S29>>::u();
        let mut big_3_10631: i64 = 0;
        let mut want_3_10633: f64 = f64::NAN;
        let mut a_3_10635: R<S19> = <R<S19>>::u();
        let mut a_4_10636: R<S19> = <R<S19>>::u();
        let mut a_5_10637: R<S16> = <R<S16>>::u();
        let mut q_3_10639: f64 = f64::NAN;
        let mut q_4_10640: Sym = Sym(0);
        let mut q_5_10641: f64 = f64::NAN;
        let mut q_6_10642: R<S15> = <R<S15>>::u();
        let mut h_2_10647: [f64; 2] = <[f64; 2]>::u();
        K_7492 = self.g_CAST_6383.dg(pg_7489).getf(hr_7490);
        busy_7499 = 0;
        key_7500 = self.st.cat(pg_7489, self.st.num(hr_7490));
        if (self.g_S_6388.r().ck_.get() != key_7500) {
            self.g_S_6388.r().ck_.set(key_7500);;
            self.g_S_6388.r().d[26].set(0.0);;
        }
        { let t0 = self.g_S_6388.get(); let t1 = t0.d[26].get(); let t2 = (t1 + self.g_dt_6390.get()); t0.d[26].set(t2);  };
        if first_7491 {
            self.g_S_6388.r().d[5].set(K_7492.p_.get());;
            self.g_S_6388.r().d[3].set((if (K_7492.m_.get() == Sym(157)) { self.g_SC_6381.dg(pg_7489).v_.get() } else { 1e-9 }));;
            i_7493 = (-40);;
            'l1: while (i_7493 < 60) {
                if ((self.f_kindAt_998(i_7493) == K_7492.o_.r()._0_.get()) && (i_7493 >= 0)) {
                    { let t3 = self.g_S_6388.get(); let t4 = (((self.f_spotAt_999(i_7493) - K_7492.o_.r()._1_.get()) / 0.73) + self.f_lead_1079(self.g_S_6388.r().d[5].get())); t3.d[4].set(t4); };
                    break 'l1;
                }
                i_7493 = i_7493 + 1;
            }
            self.g_CX_6413.set((self.g_S_6388.r().d[4].get() - self.f_lead_1079(self.g_S_6388.r().d[5].get())));;
            if (pg_7489 == Sym(143)) {
                self.g_S_6388.r().d[6].set((self.g_CX_6413.get() - 600.0));;
                self.g_S_6388.r().d[7].set((self.g_CX_6413.get() + 500.0));;
            } else {
                self.g_S_6388.r().d[6].set((self.g_CX_6413.get() + 300.0));;
                self.g_S_6388.r().d[7].set((self.g_S_6388.r().d[6].get() + 62.0));;
            }
        }
        m_7497 = 0;;
        'l2: while (m_7497 < 7) {
            i_3_10622 = self.g_CID_6515.get(m_7497);;
            k_7495 = self.g_CAM_6514.dg(i_3_10622);;
            big_7506 = { let x_ = i_3_10622; self.g_BIG_6516.index_by(|y| *y == x_) };;
            want_7498 = (if (K_7492.m_.get() == Sym(158)) { 1.0 } else { (if (K_7492.lie_.get().some() && (big_7506 >= 0)) { vg(&K_7492.lie_.get(), big_7506) } else { 0.0 }) });;
            if first_7491 {
                a_7494 = { let t5 = (self.g_S_6388.r().a_.get()); let t6 = i_3_10622; let t7 = R::new(S19 { d_: Cell::new((want_7498 + 1e-9)), id_: Cell::new(i_3_10622), hd_: Cell::new(Sym(121)), ph_: Cell::new(((m_7497 as f64) * 0.29)), am_: Cell::new((if (K_7492.m_.get() == Sym(157)) { 1.0 } else { 1e-9 })), sh_: Cell::new(1e-9), hx_: Cell::new(0.0), hy_: Cell::new(0.0), o_: Cell::new(((m_7497 as f64) * 1.9)), j_: Cell::new(1e-9), seat_: Cell::new((-20.5)), sway_: Cell::new(1e-9), ring_: Cell::new(1e-9), shk_: Cell::new(1e-9), sk0_: Cell::new(0.0), dirty_: Cell::new(0.0), chew_: Cell::new(0.0), sx_: Cell::new(0.0), dy_: Cell::new(0.0), mx_: Cell::new(0.0), my_: Cell::new(0.0), nx_: Cell::new(0.0), fb_: JC::new(Ta::<u8>::new(((76 * 62) as f64))), b_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0])), x_: Cell::new(f64::NAN) }); t5.ds(t6, t7.clone()); t7 };;
                if (want_7498 == 0.0) {
                    a_7494.d_.set(0.0);;
                }
            }
            a_3_10635 = self.g_S_6388.r().a_.r().dg(i_3_10622);;
            q_7496 = (0.5 + ((m_7497 as f64) * 0.42));;
            if ((self.g_S_6388.r().d[26].get() > q_7496) && (self.g_S_6388.r().d[3].get() < 0.05)) {
                d0_7505 = a_3_10635.d_.get();;
                {  let t8 = self.f_ease_952_1(a_3_10635.d_.get(), want_7498, (self.g_dt_6390.get() / 2.3)); a_3_10635.d_.set(t8); };
            }
            if (((a_3_10635.d_.get() > 0.0) && (want_7498 == 0.0)) || (a_3_10635.shk_.get() > 0.0)) {
                busy_7499 = 1;;
            }
            if ((self.g_S_6388.r().d[2].get() > 7.0) && re_test("storm|snow|rain|downpour|hail|sleet", &self.st.str(pg_7489))) {
                a_3_10635.dirty_.set(((if (pg_7489 == Sym(134)) { 1 } else { (if ((pg_7489 == Sym(135)) || (pg_7489 == Sym(146))) { 2 } else { 3 }) }) as f64));;
            } else {
                if (first_7491 && re_test("storm|snow", &self.st.str(pg_7489))) {
                    a_3_10635.dirty_.set(((if (pg_7489 == Sym(134)) { 1 } else { 2 }) as f64));;
                }
            }
            if ((((tr(a_3_10635.dirty_.get()) && (self.g_S_6388.r().d[2].get() < 40.0)) && (self.g_S_6388.r().d[2].get() > (4.0 + ((m_7497 as f64) * 0.5)))) && same(a_3_10635.d_.get(), want_7498)) && !re_test("storm|snow|rain|downpour|hail|sleet", &self.st.str(pg_7489))) {
                a_3_10635.sk0_.set(a_3_10635.dirty_.get());;
                a_3_10635.dirty_.set(0.0);;
                a_3_10635.shk_.set(1.5);;
            }
            if (a_3_10635.shk_.get() > 0.0) {
                a_3_10635.shk_.set(m::max(0.0, (a_3_10635.shk_.get() - self.g_dt_6390.get())));;
            } else {
                if ((((re_test("rain|snow|sleet|downpour", &self.st.str(pg_7489)) && (self.g_S_6388.r().d[2].get() > 9.0)) && (big_7506 >= 0)) && ((i64f(m::floor((self.g_t_6389.get() / 5.0))) % 6) == big_7506)) && (self.f_wrap_951_1(self.g_t_6389.get(), 5) < (self.g_dt_6390.get() * 1.01))) {
                    a_3_10635.shk_.set(1.4);;
                    a_3_10635.sk0_.set(((if (pg_7489 == Sym(135)) { 2 } else { 3 }) as f64));;
                }
            }
            m_7497 = m_7497 + 1;
        }
        want_3_10633 = (if ((K_7492.m_.get() == Sym(157)) && !(busy_7499 != 0)) { self.g_SC_6381.dg(pg_7489).v_.get() } else { 0.0 });;
        if (first_7491 && tr(want_3_10633)) {
            self.g_S_6388.r().d[3].set(want_3_10633);;
        }
        self.g_S_6388.r().d[3].set((if (want_3_10633 > self.g_S_6388.r().d[3].get()) { m::min(want_3_10633, (self.g_S_6388.r().d[3].get() + (5.0 * self.g_dt_6390.get()))) } else { m::max(want_3_10633, (self.g_S_6388.r().d[3].get() - (7.0 * self.g_dt_6390.get()))) }));;
        { let t9 = self.g_S_6388.get(); let t10 = t9.d[4].get(); let t11 = (t10 + (self.g_S_6388.r().d[3].get() * self.g_dt_6390.get())); t9.d[4].set(t11);  };
        { let t12 = self.g_S_6388.get(); let t13 = self.f_wrap_951_1((self.g_S_6388.r().d[5].get() + (self.g_dt_6390.get() / ((if (self.g_S_6388.r().d[3].get() > 0.5) { 135 } else { 170 }) as f64))), 1); t12.d[5].set(t13); };
        self.g_CX_6413.set((self.g_S_6388.r().d[4].get() - self.f_lead_1079(self.g_S_6388.r().d[5].get())));;
        if (pg_7489 == Sym(143)) {
            if ((self.g_S_6388.r().d[7].get() < self.g_CX_6413.get()) || (self.g_S_6388.r().d[6].get() > ((self.g_CX_6413.get() + 128.0) + 8.0))) {
                self.g_S_6388.r().d[6].set(((self.g_CX_6413.get() + 128.0) + 8.0));;
            }
            self.g_S_6388.r().d[7].set(m::max(self.g_S_6388.r().d[7].get(), ((self.g_CX_6413.get() + 128.0) + 80.0)));;
        } else {
            if (self.g_S_6388.r().d[7].get() < (self.g_CX_6413.get() - 200.0)) {
                self.g_S_6388.r().d[6].set((self.g_CX_6413.get() + 480.0));;
                self.g_S_6388.r().d[7].set((self.g_S_6388.r().d[6].get() + 62.0));;
            } else {
                if ((self.g_S_6388.r().d[7].get() > ((self.g_CX_6413.get() + 128.0) + 70.0)) && (self.g_S_6388.r().d[6].get() < (self.g_CX_6413.get() + 128.0))) {
                    self.g_S_6388.r().d[7].set(((self.g_CX_6413.get() + 128.0) + 20.0));;
                }
            }
        }
        self.g_BED0_6411.set((self.g_S_6388.r().d[6].get() - self.g_CX_6413.get()));;
        self.g_BED1_6412.set((self.g_S_6388.r().d[7].get() - self.g_CX_6413.get()));;
        m_2_10627 = 0;;
        'l3: while (m_2_10627 < 7) {
            i_4_10623 = self.g_CID_6515.get(m_2_10627);;
            a_4_10636 = self.g_S_6388.r().a_.r().dg(i_4_10623);;
            k_3_10629 = self.g_CAM_6514.dg(i_4_10623);;
            big_3_10631 = { let x_ = i_4_10623; self.g_BIG_6516.index_by(|y| *y == x_) };;
            q_3_10639 = ((if (i_4_10623 == Sym(77)) { 3.5 } else { 1.6 }) * m::sin(((self.g_t_6389.get() * (if (i_4_10623 == Sym(77)) { 0.5 } else { 0.21 })) + ((m_2_10627 as f64) * 1.7))));;
            q_3_10639 = (q_3_10639 * self.f_clamp_936_0((self.g_S_6388.r().d[3].get() / 6.0), 0, 1));;
            if first_7491 {
                a_4_10636.j_.set(q_3_10639);;
            }
            v_7503 = self.f_clamp_936_1((q_3_10639 - a_4_10636.j_.get()), ((-2.4) * self.g_dt_6390.get()), (2.4 * self.g_dt_6390.get()));;
            {  let t14 = a_4_10636.j_.get(); let t15 = (t14 + v_7503); a_4_10636.j_.set(t15);  };
            sp_7502 = (self.g_S_6388.r().d[3].get() + (if tr(self.g_dt_6390.get()) { (v_7503 / self.g_dt_6390.get()) } else { 0.0 }));;
            p0_7504 = a_4_10636.ph_.get();;
            {  let t16 = a_4_10636.ph_.get(); let t17 = (t16 + ((sp_7502 * self.g_dt_6390.get()) / k_3_10629.P_.get())); a_4_10636.ph_.set(t17);  };
            {  let t18 = self.f_ease_952_0(a_4_10636.am_.get(), (if (self.g_S_6388.r().d[3].get() > 1.2) { 1 } else { 0 }), (self.g_dt_6390.get() * 2.4)); a_4_10636.am_.set(t18); };
            a_4_10636.x_.set(((self.g_S_6388.r().d[4].get() - k_3_10629.off_.get()) + a_4_10636.j_.get()));;
            a_4_10636.sx_.set((a_4_10636.x_.get() - self.g_CX_6413.get()));;
            if (self.g_S_6388.r().d[3].get() > 1.0) {
                self.f_feet_1082(&a_4_10636, &k_3_10629, p0_7504, pg_7489);
            }
            q_4_10640 = (if (big_3_10631 < 0) { (if ((K_7492.m_.get() == Sym(158)) && (((hr_7490 == 2.0) || (pg_7489 == Sym(134))) || (pg_7489 == Sym(135)))) { Sym(117) } else { Sym(121) }) } else { (if K_7492.hd_.get().some() { K_7492.hd_.r().get(big_3_10631) } else { (if (K_7492.m_.get() == Sym(159)) { Sym(105) } else { self.g_HOLD_6384.get(big_3_10631) }) }) });;
            a_4_10636.chew_.set(0.0);;
            h_7501 = self.f_wrap_951_2((self.g_t_6389.get() + ((m_2_10627 as f64) * 5.3)), 15.7);;
            if ((K_7492.m_.get() == Sym(159)) && (big_3_10631 >= 0)) {
                a_4_10636.chew_.set(1.0);;
                if (h_7501 > 10.0) {
                    q_4_10640 = Sym(121);;
                }
            } else {
                if (((h_7501 < 2.6) && !re_test("[sx]", &self.st.str(q_4_10640))) && (pg_7489 != Sym(150))) {
                    q_4_10640 = (if (q_4_10640 == Sym(119)) { Sym(121) } else { Sym(119) });;
                } else {
                    if ((((K_7492.m_.get() == Sym(158)) && (q_4_10640 != Sym(117))) && (pg_7489 != Sym(150))) && (pg_7489 != Sym(146))) {
                        a_4_10636.chew_.set(1.0);;
                    }
                }
            }
            if (((q_4_10640 == Sym(117)) && (a_4_10636.d_.get() < 0.85)) || ((q_4_10640 == Sym(105)) && (self.g_S_6388.r().d[3].get() > 0.3))) {
                q_4_10640 = Sym(121);;
            }
            if (a_4_10636.shk_.get() > 0.0) {
                q_4_10640 = (if (a_4_10636.d_.get() > 0.6) { Sym(110) } else { Sym(121) });;
            }
            a_4_10636.hd_.set(q_4_10640);;
            h_2_10647 = self.f_headAt_1026(&a_4_10636);;
            if first_7491 {
                a_4_10636.hx_.set(h_2_10647[0]);;
                a_4_10636.hy_.set(h_2_10647[1]);;
            }
            {  let t19 = self.f_ease_952_1(a_4_10636.hx_.get(), h_2_10647[0], (self.g_dt_6390.get() * 9.0)); a_4_10636.hx_.set(t19); };
            {  let t20 = self.f_ease_952_1(a_4_10636.hy_.get(), h_2_10647[1], (self.g_dt_6390.get() * 12.0)); a_4_10636.hy_.set(t20); };
            {  let t21 = (if first_7491 { ((if ((q_4_10640 == Sym(117)) || (q_4_10640 == Sym(122))) { 1 } else { 0 }) as f64) } else { self.f_ease_952_0(a_4_10636.sh_.get(), (if ((q_4_10640 == Sym(117)) || (q_4_10640 == Sym(122))) { 1 } else { 0 }), (self.g_dt_6390.get() * 2.0)) }); a_4_10636.sh_.set(t21); };
            a_4_10636.ring_.set((if (self.g_pr_6392.r().d[0].get() > 0.3) { ((1.1 * m::sin(((self.g_t_6389.get() * 9.0) + (m_2_10627 as f64)))) * self.g_pr_6392.r().d[0].get()) } else { 0.0 }));;
            m_2_10627 = m_2_10627 + 1;
        }
        q_5_10641 = { let t22 = ((K_7492.m_.get() == Sym(158)) as i64 as f64); if tr(t22) { (if (pg_7489 == Sym(134)) { 1.0 } else { (if (pg_7489 == Sym(135)) { 0.4 } else { 0.0 }) }) } else { t22 } };;
        if ((tr(q_5_10641) && (self.g_S_6388.r().a_.r().d[0].r().d_.get() > 0.9)) && (!(self.g_S_6388.r().df_.r().len() != 0) || (m::abs((self.g_S_6388.r().df_.r().at(0).h_.get() - self.g_S_6388.r().d[4].get())) > 1.0))) {
            { let t23 = self.g_S_6388.get(); let t24 = self.g_BIG_6516.clone().map(|b0_: Sym, b1_: i64| -> R<S16> { let mut i_7507: Sym = b0_;         return R::new(S16 { h_: Cell::new(self.g_S_6388.r().d[4].get()), x_: Cell::new((self.g_S_6388.r().a_.r().dg(i_7507)).x_.get()), g_: Cell::new((if first_7491 { (q_5_10641 * 0.62) } else { 0.0 })), s_: Cell::new((self.g_CAM_6514.dg(i_7507).s_.get() / 1.3)) });
 }); t23.df_.set(t24); };
        }
        i_5_10624 = 0;;
        'l4: while (i_5_10624 < self.g_S_6388.r().df_.r().len()) {
            a_5_10637 = self.g_S_6388.r().df_.r().get(i_5_10624);;
            if (tr(q_5_10641) && (m::abs((a_5_10637.h_.get() - self.g_S_6388.r().d[4].get())) < 1.0)) {
                if (self.g_S_6388.r().d[2].get() > 3.0) {
                    {  let t25 = self.f_ease_952_1(a_5_10637.g_.get(), q_5_10641, (self.g_dt_6390.get() / 24.0)); a_5_10637.g_.set(t25); };
                }
            } else {
                {  let t26 = self.f_ease_952_0(a_5_10637.g_.get(), 0, (self.g_dt_6390.get() / 26.0)); a_5_10637.g_.set(t26); };
            }
            i_5_10624 = i_5_10624 + 1;
        }
        i_6_10625 = (self.g_S_6388.r().fp_.r().len() - 1);;
        'l5: while (i_6_10625 >= 0) {
            q_6_10642 = self.g_S_6388.r().fp_.r().get(i_6_10625);;
            {  let t27 = q_6_10642.a_.get(); let t28 = (t27 + self.g_dt_6390.get()); q_6_10642.a_.set(t28);  };
            if ((q_6_10642.a_.get() > q_6_10642.l_.get()) || (q_6_10642.x_.get() < (self.g_CX_6413.get() - 240.0))) {
                let _ = self.g_S_6388.r().fp_.r().splice((i_6_10625 as f64), 1.0, vec![]);
            }
            i_6_10625 = i_6_10625 - 1;
        }
        if (first_7491 && (K_7492.m_.get() == Sym(157))) {
            i_7_10626 = 0;;
            'l6: while (i_7_10626 < 90) {
                let _ = self.g_S_6388.r().fp_.r().push(R::new(S15 { x_: Cell::new(((self.g_CX_6413.get() - 60.0) + ((i_7_10626 as f64) * 2.9))), y_: Cell::new(((57 + ((i_7_10626 % 2) * 2)) as f64)), w_: Cell::new(3.0), a_: Cell::new(1.0), l_: Cell::new(((if (pg_7489 == Sym(135)) { 60 } else { 16 }) as f64)) }));
                i_7_10626 = i_7_10626 + 1;
            }
        }
        { let t29 = self.g_S_6388.get(); let t30 = (if first_7491 { ((if tr(K_7492.l_.get()) { 1 } else { 0 }) as f64) } else { self.f_ease_952_0(self.g_S_6388.r().d[25].get(), (if tr(K_7492.l_.get()) { 1 } else { 0 }), (self.g_dt_6390.get() / 3.0)) }); t29.d[25].set(t30); };
    }

    fn f_places_1000(&self, f_6990: &FnV<dyn Fn(&W, Sym, f64, f64) -> f64 + '_>) {
        let mut a_6991: i64 = 0;
        let mut i_6992: i64 = 0;
        let mut k_6993: i64 = 0;
        let mut X_6994: i64 = 0;
        let mut kd_6995: Sym = Sym(0);
        a_6991 = i64f(m::floor((((self.g_CX_6413.get() * 0.73) - 90.0) / 144.0)));
        k_6993 = 0;;
        'l1: while (k_6993 < 2) {
            i_6992 = a_6991;;
            'l2: while (i_6992 < (a_6991 + 4)) {
                'c2: {
                    X_6994 = i64f(m::round((self.f_spotAt_999(i_6992) - (self.g_CX_6413.get() * 0.73))));
                    kd_6995 = self.f_kindAt_998(i_6992);
                    if (((X_6994 < (-84)) || (X_6994 > (128 + 84))) || ((kd_6995 == Sym(160)) != !(k_6993 != 0))) {
                        break 'c2;
                    }
                    let _ = (f_6990.f())(self, kd_6995, (X_6994 as f64), (i_6992 as f64));
                }
                i_6992 = i_6992 + 1;
            }
            k_6993 = k_6993 + 1;
        }
    }

    fn f_near_1084(&self, lo_7525: i64, hi_7526: i64, o2_7522: f64) -> i64 {
        let mut b_7676: i64 = 0;
        let mut d_7677: f64 = f64::NAN;
        let mut i_7678: i64 = 0;
        let mut x_7679: f64 = f64::NAN;
        b_7676 = (-1);;
        d_7677 = 1000000000.0;;
        i_7678 = 0;;
        'l1: while (i_7678 < 8) {
            x_7679 = (self.f_wrap_951_1(((self.g_PK2_6443.at(i_7678)[0] - o2_7522) + 80.0), 768) - 80.0);;
            if (((x_7679 > (lo_7525 as f64)) && (x_7679 < (hi_7526 as f64))) && (m::abs((x_7679 - 66.0)) < d_7677)) {
                d_7677 = m::abs((x_7679 - 66.0));;
                b_7676 = i_7678;;
            }
            i_7678 = i_7678 + 1;
        }
        return b_7676;
    }

    fn f_hsh_938_1(&self, n_6561: i64) -> f64 {
        let mut n_2_10177: f64 = f64::NAN;
        n_2_10177 = (m::sin((((n_6561 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_10177 - (i64f(m::floor(n_2_10177)) as f64));
    }

    fn f_events_1083(&self, pg_7514: Sym, hr_7515: f64, first_7516: bool) {
        let q_7517 = JC::new(<R<S17>>::u());
        let mut o2_7522: f64 = f64::NAN;
        let mut calm_7523: bool = false;
        o2_7522 = (self.g_CX_6413.get() * 0.4);
        calm_7523 = !re_test("storm|rain|downpour|fog|sleet|hail", &self.st.str(pg_7514));
        if ({ let t0 = self.g_S_6388.get(); let t1 = t0.d[0].get(); let n_ = t1 + 1.0; t0.d[0].set(n_); t1 } == 0.0) {
            return;
        }
        q_7517.set(self.g_S_6388.r().sl_.get());;
        { let t2 = q_7517.get(); let t3 = t2.age_.get(); let t4 = (t3 + self.g_dt_6390.get()); t2.age_.set(t4);  };
        { let t5 = self.g_S_6388.get(); let t6 = t5.d[8].get(); let t7 = (t6 - self.g_dt_6390.get()); t5.d[8].set(t7);  };
        if (self.g_S_6388.r().d[8].get() < 0.0) {
            self.g_S_6388.r().d[8].set(3.0);;
            if !re_test("rain|downpour|sleet", &self.st.str(pg_7514)) {
                q_7517.r().k_.set(-1.0);;
                self.f_places_1000(&{ let q_7517 = &q_7517; let r_: std::rc::Rc<dyn Fn(&W, Sym, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: Sym, a1_: f64, a2_: f64| -> f64 { { let mut k_7527: Sym = a0_; let mut X_7528: f64 = a1_; let mut i_7529: f64 = a2_;         if (((k_7527 == Sym(160)) && (X_7528 > -4.0)) && (X_7528 < 100.0)) {
            q_7517.r().k_.set(-2.0);;
            q_7517.r().id_.set(i_7529);;
        }
        f64::NAN
 } }); FnV::of(r_) });
                if (q_7517.r().k_.get() == -1.0) {
                    { let t8 = q_7517.get(); let t9 = (self.f_near_1084(4, 112, o2_7522) as f64); t8.k_.set(t9); };
                }
                if (q_7517.r().k_.get() != -1.0) {
                    q_7517.r().age_.set(0.0);;
                    { let t10 = self.g_S_6388.get(); let t11 = (19.0 + (6.0 * self.f_hsh_938_1(i64f(m::floor(self.g_t_6389.get()))))); t10.d[8].set(t11); };
                }
            }
        }
        q_7517.set(self.g_S_6388.r().fx_.get());;
        { let t12 = q_7517.get(); let t13 = t12.age_.get(); let t14 = (t13 + self.g_dt_6390.get()); t12.age_.set(t14);  };
        { let t15 = self.g_S_6388.get(); let t16 = t15.d[9].get(); let t17 = (t16 - self.g_dt_6390.get()); t15.d[9].set(t17);  };
        if (self.g_S_6388.r().d[9].get() < 0.0) {
            self.g_S_6388.r().d[9].set(4.0);;
            if (calm_7523 && (pg_7514 != Sym(137))) {
                { let t18 = q_7517.get(); let t19 = (self.f_near_1084(16, 112, o2_7522) as f64); t18.k_.set(t19); };
                if (q_7517.r().k_.get() >= 0.0) {
                    self.f_places_1000(&{ let q_7517 = &q_7517; let o2_7522 = o2_7522.clone(); let r_: std::rc::Rc<dyn Fn(&W, Sym, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: Sym, a1_: f64, a2_: f64| -> f64 { { let mut k_7530: Sym = a0_; let mut X_7531: f64 = a1_; let mut i_7532: f64 = a2_;         if ((q_7517.r().k_.get() >= 0.0) && (m::abs((X_7531 - (w_.f_wrap_951_1(((w_.g_PK2_6443.atf(q_7517.r().k_.get())[0] - o2_7522) + 80.0), 768) - 80.0))) < ((if (k_7530 == Sym(160)) { 60 } else { 42 }) as f64))) {
            q_7517.r().k_.set(-1.0);;
        }
        f64::NAN
 } }); FnV::of(r_) });
                }
                if (q_7517.r().k_.get() >= 0.0) {
                    q_7517.r().age_.set(0.0);;
                    self.g_S_6388.r().d[9].set(38.0);;
                }
            }
        }
        q_7517.set(self.g_S_6388.r().dd_.get());;
        { let t20 = q_7517.get(); let t21 = t20.age_.get(); let t22 = (t21 + self.g_dt_6390.get()); t20.age_.set(t22);  };
        { let t23 = q_7517.get(); let t24 = t23.x_.get(); let t25 = (t24 + (self.g_dt_6390.get() * 3.2)); t23.x_.set(t25);  };
        { let t26 = self.g_S_6388.get(); let t27 = t26.d[10].get(); let t28 = (t27 - self.g_dt_6390.get()); t26.d[10].set(t28);  };
        if (self.g_S_6388.r().d[10].get() < 0.0) {
            self.g_S_6388.r().d[10].set(3.0);;
            if (((hr_7515 < 2.0) && re_test("clear|partly|windy|cloudy|lightning", &self.st.str(pg_7514))) && (self.g_DRY_6414.get() > 0.8)) {
                q_7517.r().age_.set(0.0);;
                { let t29 = q_7517.get(); let t30 = (((self.g_CX_6413.get() * 0.55) + 40.0) + (60.0 * self.f_hsh_938_1(i64f(m::floor(self.g_t_6389.get()))))); t29.x_.set(t30); };
                self.g_S_6388.r().d[10].set(46.0);;
            }
        }
    }

    fn f_rect_941_0(&self, x_6567: i64, y_6568: i64, w_6569: i64, h_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571.clone();
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (x_6567 as f64);
        y0_6574 = (y_6568 as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571.get(0);
        g_6581 = c_6571.get(1);
        b_6582 = c_6571.get(2);
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6588: i64, y_6589: i64, w_6590: i64, c_6591: &Arr<f64>, a_6592: f64) {
        self.f_rect_941_0(x_6588, y_6589, w_6590, 1, &c_6591, a_6592);
    }

    fn f_n1_949_0(&self, x_6632: f64, s_6633: i64) -> f64 {
        let mut i_6634: i64 = 0;
        let mut f_6635: f64 = f64::NAN;
        let mut f_2_10202: f64 = f64::NAN;
        i_6634 = i64f(m::floor(x_6632));
        f_6635 = (x_6632 - (i_6634 as f64));
        f_2_10202 = ((f_6635 * f_6635) * (3.0 - (2.0 * f_6635)));;
        return self.f_lerp_937_0(self.f_hsh_938_1((i_6634 + (s_6633 * 131))), self.f_hsh_938_1(((i_6634 + 1) + (s_6633 * 131))), f_2_10202);
    }

    fn f_rect_941_1(&self, x_6567: i64, y_6568: i64, w_6569: i64, h_6570: i64, c_6571: [f64; 3], a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571;
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (x_6567 as f64);
        y0_6574 = (y_6568 as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571[0];
        g_6581 = c_6571[1];
        b_6582 = c_6571[2];
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_0(&self, x_6593: i64, y_6594: i64, h_6595: i64, c_6596: [f64; 3], a_6597: f64) {
        self.f_rect_941_1(x_6593, y_6594, 1, h_6595, c_6596, a_6597);
    }

    fn f_px_942_0(&self, x_6583: f64, y_6584: f64, c_6585: [f64; 3], a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585;
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = i64f(m::floor(x_6583));;
        y_2_10185 = i64f(m::floor(y_6584));;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585[0]);;
            l_g_fb_5.set((p_6587 + 1), c_6585[1]);;
            l_g_fb_5.set((p_6587 + 2), c_6585[2]);;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585[0] - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585[1] - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585[2] - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_starry_964(&self) {
        let mut a_6719: f64 = f64::NAN;
        let mut i_6720: i64 = 0;
        let mut x_6721: i64 = 0;
        let mut y_6722: i64 = 0;
        let mut q_6723: f64 = f64::NAN;
        let mut v_6724: f64 = f64::NAN;
        let mut i_3_10231: i64 = 0;
        let mut x_3_10233: i64 = 0;
        let mut y_3_10235: f64 = f64::NAN;
        let mut q_3_10237: [f64; 3] = <[f64; 3]>::u();
        a_6719 = (self.g_N_6387.get() * self.f_clamp_936_0((((self.g_w1_6391.r().d[3].get() + (self.g_w1_6391.r().d[4].get() * 0.6)) + (self.g_w1_6391.r().d[5].get() * 0.8)) + (self.g_w1_6391.r().d[6].get() * 0.35)), 0, 1));
        if (a_6719 < 0.05) {
            return;
        }
        if !self.g_STAR_6426.get().some() {
            self.g_STAR_6426.set(Arr::<[f64; 3]>::of(vec![]));;
            i_6720 = 0;;
            'l1: while (i_6720 < 110) {
                x_6721 = i64f(m::floor((self.f_hsh_938_0((((i_6720 as f64) * 17.3) + 4.0)) * 128.0)));;
                y_6722 = (if (i_6720 < 56) { i64f(m::floor((self.f_hsh_938_0((((i_6720 as f64) * 29.7) + 8.0)) * 27.0))) } else { i64f(m::round(((23.0 - ((x_6721 as f64) * 0.17)) + (9.0 * (self.f_hsh_938_0(((i_6720 as f64) * 7.9)) - 0.5))))) });;
                if (y_6722 >= 0) {
                    let _ = self.g_STAR_6426.r().push([(x_6721 as f64), (y_6722 as f64), (i_6720 as f64)]);
                }
                i_6720 = i_6720 + 1;
            }
        }
        if (self.g_w1_6391.r().d[3].get() > 0.05) {
            x_3_10233 = 0;;
            'l2: while (x_3_10233 < 128) {
                y_3_10235 = ((23.0 - ((x_3_10233 as f64) * 0.17)) + (2.0 * self.f_n1_949_0(((x_3_10233 as f64) / 19.0), 8)));;
                q_6723 = (a_6719 * self.g_w1_6391.r().d[3].get());;
                v_6724 = (5.0 + (2.4 * self.f_n1_949_0(((x_3_10233 as f64) / 9.0), 9)));;
                self.f_vl_944_0(x_3_10233, i64f(m::round((y_3_10235 - v_6724))), i64f(m::round((v_6724 * 2.0))), [140.0, 156.0, 240.0], (0.13 * q_6723));
                v_6724 = (v_6724 * 0.55);;
                self.f_vl_944_0(x_3_10233, i64f(m::round((y_3_10235 - v_6724))), i64f(m::round((v_6724 * 2.0))), [200.0, 196.0, 255.0], (0.13 * q_6723));
                if (self.f_n1_949_0(((x_3_10233 as f64) / 7.0), 12) > 0.45) {
                    self.f_vl_944_0(x_3_10233, i64f(m::round((y_3_10235 - 1.0))), 2, [255.0, 232.0, 244.0], (0.14 * q_6723));
                }
                x_3_10233 = x_3_10233 + 1;
            }
        }
        i_3_10231 = 0;;
        'l3: while (i_3_10231 < self.g_STAR_6426.r().len()) {
            'c3: {
                q_3_10237 = self.g_STAR_6426.r().get(i_3_10231);;
                if (((q_3_10237[2] >= 56.0) && (self.g_w1_6391.r().d[3].get() < 0.5)) || ((m::abs((q_3_10237[0] - 86.0)) < 8.0) && (q_3_10237[1] < 15.0))) {
                    break 'c3;
                }
                self.f_px_942_0(q_3_10237[0], q_3_10237[1], (if tr((q_3_10237[2] % 6.0)) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6719 * ((0.3 + (0.45 * self.f_hsh_938_0(q_3_10237[2]))) + (0.15 * m::sin(((self.g_t_6389.get() * 0.8) + q_3_10237[2]))))));
            }
            i_3_10231 = i_3_10231 + 1;
        }
    }

    fn f_lerp_937_1(&self, a_6558: i64, b_6559: i64, t_6560: f64) -> f64 {
        return ((a_6558 as f64) + (((b_6559 - a_6558) as f64) * t_6560));
    }

    fn f_glow_947_0(&self, cx_6619: i64, cy_6620: i64, r_6621: i64, col_6622: &Arr<f64>, a_6623: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut d_6626: i64 = 0;
        let mut x_6627: i64 = 0;
        let mut y_6628: i64 = 0;
        let mut p_6629: i64 = 0;
        let mut r2_6630: i64 = 0;
        let mut cx_2_10192: i64 = 0;
        let mut cy_2_10193: i64 = 0;
        let mut col_2_10194: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10198: f64 = f64::NAN;
        if (a_6623 < 0.02) {
            return;
        }
        col_2_10194 = self.f_C_1(&col_6622);;
        cx_2_10192 = cx_6619;;
        cy_2_10193 = cy_6620;;
        r2_6630 = (r_6621 * r_6621);
        j_6625 = (-r_6621);;
        'l1: while (j_6625 <= r_6621) {
            'c1: {
                y_6628 = (cy_2_10193 + j_6625);;
                if ((y_6628 < 0) || (y_6628 >= 64)) {
                    break 'c1;
                }
                i_6624 = (-r_6621);;
                'l2: while (i_6624 <= r_6621) {
                    'c2: {
                        x_6627 = (cx_2_10192 + i_6624);;
                        d_6626 = ((i_6624 * i_6624) + (j_6625 * j_6625));;
                        if (((d_6626 > r2_6630) || (x_6627 < 0)) || (x_6627 >= 128)) {
                            break 'c2;
                        }
                        d_2_10198 = (a_6623 * (1.0 - (m::sqrt((d_6626 as f64)) / (r_6621 as f64))));;
                        p_6629 = (((y_6628 * 128) + x_6627) * 3);;
                        l_g_fb_5.set(p_6629, m::min(255.0, ((l_g_fb_5.geti(p_6629) as f64) + (col_2_10194.get(0) * d_2_10198))));;
                        l_g_fb_5.set((p_6629 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6629 + 1)) as f64) + (col_2_10194.get(1) * d_2_10198))));;
                        l_g_fb_5.set((p_6629 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6629 + 2)) as f64) + (col_2_10194.get(2) * d_2_10198))));;
                    }
                    i_6624 = i_6624 + 1;
                }
            }
            j_6625 = j_6625 + 1;
        }
    }

    fn f_disc_945(&self, cx_6598: i64, cy_6599: i64, r_6600: i64, c_6601: &Arr<f64>, a_6602: f64) {
        let mut rr_6603: f64 = f64::NAN;
        let mut j_6604: i64 = 0;
        let mut i_6605: i64 = 0;
        rr_6603 = (((r_6600 * r_6600) as f64) + ((r_6600 as f64) * 0.6));
        j_6604 = (-r_6600);;
        'l1: while (j_6604 <= r_6600) {
            i_6605 = r_6600;;
            'l2: while ((((i_6605 * i_6605) + (j_6604 * j_6604)) as f64) > rr_6603) {
                i_6605 = i_6605 - 1;
            }
            self.f_rect_941_0((cx_6598 - i_6605), (cy_6599 + j_6604), ((i_6605 * 2) + 1), 1, &c_6601, a_6602);
            j_6604 = j_6604 + 1;
        }
    }

    fn f_px_942_1(&self, x_6583: i64, y_6584: i64, c_6585: [f64; 3], a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585;
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = x_6583;;
        y_2_10185 = y_6584;;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585[0]);;
            l_g_fb_5.set((p_6587 + 1), c_6585[1]);;
            l_g_fb_5.set((p_6587 + 2), c_6585[2]);;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585[0] - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585[1] - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585[2] - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_poly_950_0(&self, p_6636: &Arr<[f64; 2]>, x_6637: i64) -> f64 {
        let mut i_6638: i64 = 0;
        if ((x_6637 as f64) <= p_6636.at(0)[0]) {
            return p_6636.at(0)[1];
        }
        i_6638 = 1;
        'l1: while (i_6638 < p_6636.len()) {
            if ((x_6637 as f64) <= p_6636.at(i_6638)[0]) {
                return self.f_lerp_937_0(p_6636.at((i_6638 - 1))[1], p_6636.at(i_6638)[1], (((x_6637 as f64) - p_6636.at((i_6638 - 1))[0]) / (p_6636.at(i_6638)[0] - p_6636.at((i_6638 - 1))[0])));
            }
            i_6638 = i_6638 + 1;
        }
        return p_6636.at((p_6636.len() - 1))[1];
    }

    fn f_n1_949_1(&self, x_6632: f64, s_6633: f64) -> f64 {
        let mut i_6634: i64 = 0;
        let mut f_6635: f64 = f64::NAN;
        let mut f_2_10202: f64 = f64::NAN;
        i_6634 = i64f(m::floor(x_6632));
        f_6635 = (x_6632 - (i_6634 as f64));
        f_2_10202 = ((f_6635 * f_6635) * (3.0 - (2.0 * f_6635)));;
        return self.f_lerp_937_0(self.f_hsh_938_0(((i_6634 as f64) + (s_6633 * 131.0))), self.f_hsh_938_0((((i_6634 + 1) as f64) + (s_6633 * 131.0))), f_2_10202);
    }

    fn f_inn_960(&self, x_6685: f64, y_6686: f64, m_6677: &R<S27>, T_6682: &Arr<f64>) -> bool {
        return ((((x_6685 >= 0.0) && (x_6685 < m_6677.w_.get())) && (y_6686 < m_6677.h_.get())) && (y_6686 >= T_6682.get(i64f(m::round(x_6685)))));
    }

    fn f_growCloud_959(&self, m_6677: &R<S27>) -> Ta<u8> {
        let mut x_6678: i64 = 0;
        let mut y_6679: f64 = f64::NAN;
        let mut d_6680: i64 = 0;
        let mut v_6681: f64 = f64::NAN;
        let mut T_6682: Arr<f64> = <Arr<f64>>::u();
        let mut o_6683: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_10211: i64 = 0;
        T_6682 = Arr::<f64>::of(vec![]);
        o_6683 = Ta::<u8>::new((m_6677.w_.get() * m_6677.h_.get()));
        x_6678 = 0;;
        'l1: while ((x_6678 as f64) < m_6677.w_.get()) {
            { let t0 = x_6678; let t1 = (i64f(m::round((self.f_poly_950_0(&m_6677.t_.get(), x_6678) + (1.7 * (self.f_n1_949_1(((x_6678 as f64) / 3.1), m_6677.sd_.get()) - 0.5))))) as f64); T_6682.set(t0, t1); };
            x_6678 = x_6678 + 1;
        }
        x_2_10211 = 0;;
        'l2: while ((x_2_10211 as f64) < m_6677.w_.get()) {
            y_6679 = m::max(0.0, T_6682.get(x_2_10211));;
            'l3: while (y_6679 < m_6677.h_.get()) {
                'c3: {
                    if ((y_6679 == (m_6677.h_.get() - 1.0)) && (((x_2_10211 < 3) || ((x_2_10211 as f64) > (m_6677.w_.get() - 4.0))) || (self.f_n1_949_1(((x_2_10211 as f64) / 5.0), (m_6677.sd_.get() + 5.0)) < 0.3))) {
                        break 'c3;
                    }
                    d_6680 = 1;;
                    'l4: while (d_6680 < 12) {
                        if !self.f_inn_960(((x_2_10211 as f64) + ((d_6680 as f64) * 0.5)), (y_6679 - (d_6680 as f64)), &m_6677, &T_6682) {
                            break 'l4;
                        }
                        d_6680 = d_6680 + 1;
                    }
                    v_6681 = ((d_6680 as f64) + (2.4 * (self.f_n1_949_1((((x_2_10211 as f64) / 5.5) + (y_6679 * 0.3)), (m_6677.sd_.get() + 2.0)) - 0.5)));;
                    o_6683.setif(((y_6679 * m_6677.w_.get()) + (x_2_10211 as f64)), (if (y_6679 >= (m_6677.h_.get() - 2.0)) { 4 } else { (if (v_6681 < 3.6) { 1 } else { (if (v_6681 < 6.0) { 2 } else { 3 }) }) }));;
                }
                y_6679 = y_6679 + 1.0;
            }
            x_2_10211 = x_2_10211 + 1;
        }
        return o_6683.clone();
    }

    fn f_clouds_961(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6687: f64 = f64::NAN;
        let mut n_6688: i64 = 0;
        let mut m_6689: R<S27> = <R<S27>>::u();
        let mut X_6690: i64 = 0;
        let mut x_6691: i64 = 0;
        let mut y_6692: i64 = 0;
        let mut v_6693: i64 = 0;
        let mut p_6694: f64 = f64::NAN;
        let mut c_6695: Arr<f64> = <Arr<f64>>::u();
        let mut T_6696: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        T_6696 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![196.0, 120.0, 128.0]), 0.72), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), self.g_N_6387.get()), self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![228.0, 238.0, 250.0])), &self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![240.0, 140.0, 120.0]), 0.72), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(2), &self.g_SK_6393.r().get(1), 0.35), self.g_N_6387.get()), self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![196.0, 214.0, 240.0])), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 148.0, 88.0]), 0.45), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(0), 0.25), self.g_N_6387.get()), self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![164.0, 188.0, 228.0])), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 240.0, 176.0]), 0.35), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.4), self.g_N_6387.get())]);
        n_6688 = 0;;
        'l1: while (n_6688 < 4) {
            'c1: {
                m_6689 = self.g_CLOUD_6419.dg(self.g_CIDS_6420.get(n_6688));;
                X_6690 = i64f(m::round((self.g_S_6388.r().m_.r().get((self.g_CIDS_6420.get(n_6688).0 as f64)) + (m::sin(((self.g_t_6389.get() * 0.05) + m_6689.x_.get())) * 3.0))));;
                if ((X_6690 >= 128) || ((X_6690 as f64) < (-m_6689.w_.get()))) {
                    break 'c1;
                }
                if !m_6689.d_.get().some() {
                    {  let t0 = self.f_growCloud_959(&m_6689); m_6689.d_.set(t0); };
                }
                y_6692 = 0;;
                'l2: while ((y_6692 as f64) < m_6689.h_.get()) {
                    x_6691 = 0.max((-X_6690));; i_6687 = m::min(m_6689.w_.get(), ((128 - X_6690) as f64));;
                    'l3: while ((x_6691 as f64) < i_6687) {
                        if ({ let a_ = m_6689.d_.r().getif((((y_6692 as f64) * m_6689.w_.get()) + (x_6691 as f64))); v_6693 = a_; a_ } != 0) {
                            c_6695 = T_6696.get(v_6693);;
                            p_6694 = (((((m_6689.y_.get() + (y_6692 as f64)) * 128.0) + (X_6690 as f64)) + (x_6691 as f64)) * 3.0);;
                            l_g_fb_5.setf(p_6694, c_6695.get(0));;
                            l_g_fb_5.setf((p_6694 + 1.0), c_6695.get(1));;
                            l_g_fb_5.setf((p_6694 + 2.0), c_6695.get(2));;
                        }
                        x_6691 = x_6691 + 1;
                    }
                    y_6692 = y_6692 + 1;
                }
            }
            n_6688 = n_6688 + 1;
        }
    }

    fn f_vl_944_1(&self, x_6593: i64, y_6594: i64, h_6595: i64, c_6596: &Arr<f64>, a_6597: f64) {
        self.f_rect_941_0(x_6593, y_6594, 1, h_6595, &c_6596, a_6597);
    }

    fn f_sheet_962(&self, n_6697: Sym, a_6698: f64, c_6699: &Arr<f64>, c2_6700: &Arr<f64>, amp_6701: i64) {
        let mut p_6702: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6703: i64 = 0;
        let mut y_6704: i64 = 0;
        let mut u_6705: i64 = 0;
        p_6702 = self.g_EDGEP_6423.dg(n_6697);
        if (a_6698 < 0.02) {
            return;
        }
        x_6703 = 0;;
        'l1: while (x_6703 < 128) {
            'c1: {
                y_6704 = i64f(m::round((((self.f_poly_950_0(&p_6702, x_6703) + ((amp_6701 as f64) * (self.f_n1_949_0((((x_6703 as f64) + (self.g_S_6388.r().d[15].get() * 1.6)) / 17.0), 31) - 0.5))) + (((amp_6701 as f64) * 0.5) * (self.f_n1_949_0((((x_6703 as f64) + (self.g_S_6388.r().d[15].get() * 1.6)) / 4.0), 33) - 0.5))) - ((1.0 - self.f_sm_948(a_6698)) * 30.0))));;
                if (y_6704 < 1) {
                    break 'c1;
                }
                self.f_vl_944_1(x_6703, 0, y_6704, &c_6699, f64::NAN);
                u_6705 = i64f(m::round((2.0 + (2.0 * self.f_n1_949_0((((x_6703 as f64) + self.g_S_6388.r().d[15].get()) / 23.0), 9)))));;
                self.f_vl_944_1(x_6703, (y_6704 - u_6705), u_6705, &c2_6700, f64::NAN);
            }
            x_6703 = x_6703 + 1;
        }
    }

    fn f_streaks_963(&self, n_6706: i64, a_6707: f64, col_6708: &Arr<f64>, y0_6709: i64, y1_6710: i64, th_6711: f64, sd_6712: i64) {
        let mut i_6713: i64 = 0;
        let mut L_6714: f64 = f64::NAN;
        let mut x_6715: f64 = f64::NAN;
        let mut y_6716: f64 = f64::NAN;
        let mut b_6717: i64 = 0;
        let mut c_6718: f64 = f64::NAN;
        i_6713 = 0;
        'l1: while (i_6713 < n_6706) {
            L_6714 = (44.0 + (self.f_hsh_938_1(((i_6713 * 3) + sd_6712)) * 46.0));
            x_6715 = (self.f_wrap_951_1(((((i_6713 * 57) as f64) + (self.f_hsh_938_1((i_6713 + sd_6712)) * 40.0)) + (self.g_S_6388.r().d[15].get() * (1.2 + (self.f_hsh_938_1((i_6713 * 7)) * 1.1)))), 214) - 84.0);
            y_6716 = ((y0_6709 as f64) + (((y1_6710 - y0_6709) as f64) * self.f_hsh_938_0((((i_6713 as f64) * 5.3) + (sd_6712 as f64)))));
            b_6717 = 0;;
            'l2: while ((b_6717 as f64) < L_6714) {
                c_6718 = ((th_6711 * m::pow(m::sin((((b_6717 as f64) / L_6714) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949_0(((b_6717 as f64) / 9.0), (i_6713 + sd_6712))));;
                if (c_6718 > 0.4) {
                    self.f_vl_944_1(i64f(m::round((x_6715 + (b_6717 as f64)))), i64f(m::round(y_6716)), i64f(m::round(c_6718)), &col_6708, a_6707);
                }
                b_6717 = b_6717 + 1;
            }
            i_6713 = i_6713 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S20>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8925: f64 = f64::NAN;
        let mut u_4_8927: f64 = f64::NAN;
        let mut n_2_8929: i64 = 0;
        let mut n_3_8930: i64 = 0;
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
                n_2_8929 = 0;;
                'l3: while (n_2_8929 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8929), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8929) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8929) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8929) * hw_3877[2])));;
                    n_2_8929 = n_2_8929 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8925 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8925)) + (self.f_lum_601(&b_3886) * u_2_8925)));;
                    n_3_8930 = 0;;
                    'l4: while (n_3_8930 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8930) * (1.0 - u_2_8925)) + (b_3886.get(n_3_8930) * u_2_8925)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8930); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8930))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8930 = n_3_8930 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8927 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8927)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8927)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8927)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S20>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S24> = <R<S24>>::u();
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
        let mut q_2_8912: f64 = f64::NAN;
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
                    q_2_8912 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8912) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8912 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8912 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8912 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8912) * a_3862) + (H_3849.getf((q_2_8912 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8912 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8912 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8912) * a_3862) + (U_3850.getf((q_2_8912 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8912 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8912 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S20>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S20>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S24> = <R<S24>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S20>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S20>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S24> = <R<S24>>::u();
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
        let mut lean_2_8948: f64 = f64::NAN;
        let mut run_2_8949: i64 = 0;
        let mut x_3_8951: i64 = 0;
        let mut k_3_8953: i64 = 0;
        let mut k_4_8954: f64 = f64::NAN;
        let mut k_5_8955: i64 = 0;
        let mut k_6_8956: i64 = 0;
        let mut k_7_8957: i64 = 0;
        let mut y0_3_8959: f64 = f64::NAN;
        let mut g_3_8961: f64 = f64::NAN;
        let mut n_3_8963: f64 = f64::NAN;
        let mut y_3_8966: f64 = f64::NAN;
        let mut y_4_8967: i64 = 0;
        let mut v_3_8969: f64 = f64::NAN;
        let mut v_4_8970: f64 = f64::NAN;
        let mut xx_2_8971: f64 = f64::NAN;
        let mut d_2_8972: i64 = 0;
        let mut i_3_8974: i64 = 0;
        let mut bn_3_8976: i64 = 0;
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
        x_3_8951 = best_3939;;
        k_3_8953 = (x_3_8951 - X_3915);;
        y0_3_8959 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8953) as f64));;
        g_3_8961 = self.f_gnd_603_0(&f_3914, x_3_8951);;
        f_3914.bx_.set((x_3_8951 as f64));;
        f_3914.by_.set(y0_3_8959);;
        n_3_8963 = (g_3_8961 - y0_3_8959);;
        lean_2_8948 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8969 = 0.0;;
        run_2_8949 = 0;;
        xx_3941 = (x_3_8951 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8966 = (y0_3_8959 - 3.0);;
        'l3: while (y_3_8966 < g_3_8961) {
            if ({ let o_ = run_2_8949; run_2_8949 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8951 as f64))) > (3.0 + (n_3_8963 * 0.2))) { (if (xx_3941 > (x_3_8951 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8954 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8969 = (((d_3928 as f64) * (if (k_4_8954 < 0.3) { 0.2 } else { (if (k_4_8954 < 0.65) { 0.5 } else { (if (k_4_8954 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8948);;
                run_2_8949 = (if ((v_3_8969 * v_3_8969) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8969), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8955 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8966, (if (y_3_8966 < y0_3_8959) { (0.35 + (0.2 * ((y_3_8966 - y0_3_8959) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8955 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8955 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8955) {
                    self.f_put_606(bn_3932, y_3_8966, (if (y_3_8966 < y0_3_8959) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8955 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8966, v_3_8969]);
            y_3_8966 = y_3_8966 + 1.0;
        }
        bn_3_8976 = (if (n_3_8963 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8974 = 0;;
        'l5: while (i_3_8974 < bn_3_8976) {
            'c5: {
                k_6_8956 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8974 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8976 as f64))) * n_3_8963))));;
                if (k_6_8956 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8956)[0];;
                by_3934 = S_3937.at(k_6_8956)[1];;
                d_2_8972 = (if ((i_3_8974 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8972 = (-d_2_8972);;
                }
                len_3935 = m::min(((g_3_8961 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8963)))) as f64));;
                v_4_8970 = ((d_2_8972 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8971 = (bx_3933 + (d_2_8972 as f64));;
                y_4_8967 = 1;;
                'l6: while ((y_4_8967 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8971)), (by_3934 + (y_4_8967 as f64)), (0.72 - ((0.5 * (y_4_8967 as f64)) / len_3935)), &f_3914);
                    k_7_8957 = i64f(m::round(xx_2_8971));;
                    xx_2_8971 = (xx_2_8971 + (v_4_8970 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8971)) - k_7_8957)).abs() > 1) && ((y_4_8967 as f64) < len_3935)) {
                        self.f_put_606((k_7_8957 + d_2_8972), (by_3934 + (y_4_8967 as f64)), (0.66 - ((0.5 * (y_4_8967 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8967 = y_4_8967 + 1;
                }
            }
            i_3_8974 = i_3_8974 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S20>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7594: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7594 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7594; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7594) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7594 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7594 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7594 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7594 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S20>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8984: f64 = f64::NAN;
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
                    q_2_8984 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8984)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8984)), (hb_3965 + ((246.0 - hb_3965) * q_2_8984)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S20>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S24> = <R<S24>>::u();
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
        let mut E_4005: R<S25> = <R<S25>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8986: f64 = f64::NAN;
        let mut R_2_8987: f64 = f64::NAN;
        let mut x_3_8990: f64 = f64::NAN;
        let mut x_4_8991: f64 = f64::NAN;
        let mut v_3_8993: f64 = f64::NAN;
        let mut v_4_8994: f64 = f64::NAN;
        let mut v_5_8995: f64 = f64::NAN;
        let mut v_6_8996: f64 = f64::NAN;
        let mut v_7_8997: f64 = f64::NAN;
        let mut v_8_8998: f64 = f64::NAN;
        let mut y_3_9000: f64 = f64::NAN;
        let mut y_4_9001: f64 = f64::NAN;
        let mut E_2_9003: R<S25> = <R<S25>>::u();
        let mut q_2_9004: f64 = f64::NAN;
        let mut p_3_9006: f64 = f64::NAN;
        let mut j_3_9009: f64 = f64::NAN;
        let mut i_3_9013: f64 = f64::NAN;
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
            R_2_8987 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8993 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8987);;
                if (v_3_8993 > 0.0) {
                    v_3_8993 = (v_3_8993 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8993) * v_3_8993)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9000 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9000 < h_3985) && ((y_3_9000 + Y_3987) < f_3974.y1_.get())) && ((y_3_9000 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_9000 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8990 = xa_4000;;
            'l4: while (x_3_8990 < xb_4001) {
                'c4: {
                    e_2_8986 = 0.0;;
                    if ((x_3_8990 < 0.0) || (x_3_8990 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8990 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8990 < 0.0) { (((y_3_9000 * L_4006) - 1.0) - x_3_8990) } else { (((y_3_9000 * M_4007) + x_3_8990) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8986 = E_4005.m_.r().getf((if (x_3_8990 < 0.0) { (-1.0 - x_3_8990) } else { (x_3_8990 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9000 * w_3984) + x_3_8990);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8990 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8990));;
                            } else {
                                if (x_3_8990 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8990 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9000 + Y_3987) * bw_3976) + x_3_8990) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8994 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8986 != 0.0) {
                        v_4_8994 = (v_4_8994 + ((E_4005.v_.r().getf(q_3997) - v_4_8994) * e_2_8986));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8990 + 50.0)) * m_3982.gy_.r().getf(y_3_9000));;
                        v_4_8994 = (v_4_8994 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8994))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8995 = ((((i64f(m::floor(((v_4_8994 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8995 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8995 = 7.99;;
                        }
                        k_3996 = (v_5_8995 - ((i32f(v_5_8995) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8995) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8994) | i32i(0));;
                        v_4_8994 = (v_4_8994 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8994 } else { (if (v_4_8994 > 0.68) { ((v_4_8994 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8996 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8996 = (v_6_8996 + ((hz_4010.get(0) - v_6_8996) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8996 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8997 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8997 = (v_7_8997 + ((hz_4010.get(1) - v_7_8997) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8997 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8998 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8998 = (v_8_8998 + ((hz_4010.get(2) - v_8_8998) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8998 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8990 = x_3_8990 + 1.0;
            }
            y_3_9000 = y_3_9000 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9001 = f_3974.y0_.get();;
            'l5: while (y_4_9001 < Y_3987) {
                x_4_8991 = f_3974.x0_.get();;
                'l6: while (x_4_8991 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9006 = (x_4_8991 - (X_3986 as f64));;
                        if ((p_3_9006 < (-L_4006)) || (p_3_9006 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9006 < 0.0) || (p_3_9006 >= w_3984)) {
                            E_2_9003 = m_3982.en_.r().get((if (p_3_9006 < 0.0) { 0 } else { 1 }));;
                            q_2_9004 = (if (p_3_9006 < 0.0) { (-1.0 - p_3_9006) } else { (p_3_9006 - w_3984) });;
                            if ((E_2_9003.k_.r().getf(q_2_9004) * m_3982.a_.r().get(E_2_9003.p_.r().getif(q_2_9004))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9006) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9009 = (((y_4_9001 * bw_3976) + x_4_8991) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9009 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9013 = (((Y_3987 * bw_3976) + x_4_8991) * 3.0);;
                        buf_3975.setif(j_3_9009, buf_3975.getif(i_3_9013));;
                        buf_3975.setif((j_3_9009 + 1.0), buf_3975.getif((i_3_9013 + 1.0)));;
                        buf_3975.setif((j_3_9009 + 2.0), buf_3975.getif((i_3_9013 + 2.0)));;
                    }
                    x_4_8991 = x_4_8991 + 1.0;
                }
                y_4_9001 = y_4_9001 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_965(&self) {
        let mut y_6725: i64 = 0;
        let mut x_6726: i64 = 0;
        let mut q_6727: f64 = f64::NAN;
        let mut c_6728: Arr<f64> = <Arr<f64>>::u();
        let mut a_6730: f64 = f64::NAN;
        let mut y_2_10239: i64 = 0;
        let mut y_3_10240: i64 = 0;
        let mut a_2_10243: f64 = f64::NAN;
        let mut a_3_10244: f64 = f64::NAN;
        y_6725 = 0;;
        'l1: while (y_6725 < 38) {
            q_6727 = m::min(2.0, (((y_6725 as f64) / 30.0) * 2.0));;
            c_6728 = (if (q_6727 < 1.0) { self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), q_6727) } else { self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), (q_6727 - 1.0)) });;
            self.f_hl_943_0(0, y_6725, 128, &c_6728, f64::NAN);
            y_6725 = y_6725 + 1;
        }
        self.f_starry_964();
        a_6730 = ((self.g_SUN_6398.get() * (1.0 - self.g_N_6387.get())) * (1.0 - self.f_sm_948((self.g_w1_6391.r().d[1].get() * 2.0))));;
        x_6726 = i64f(m::round(self.f_lerp_937_1(82, 46, self.f_sm_948((self.g_U_6386.get() + self.g_N_6387.get())))));;
        y_2_10239 = i64f(m::round((((self.f_lerp_937_1(7, 23, self.f_sm_948((self.g_U_6386.get() + self.g_N_6387.get()))) + (self.g_N_6387.get() * 16.0)) + ((1.0 - self.f_clamp_936_0(((self.g_SUN_6398.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6386.get() > 0.5) { 14 } else { (-40) }) as f64))) - ((self.g_S_6388.r().d[16].get() * self.g_D_6385.get()) * 24.0))));;
        if (a_6730 > 0.02) {
            self.f_glow_947_0(x_6726, y_2_10239, (if (self.g_U_6386.get() > 0.3) { 34 } else { 13 }), &self.f_mix_939(&Arr::of(vec![255.0, 240.0, 176.0]), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 152.0, 64.0]), 0.4), self.g_U_6386.get()), ((0.26 + (0.18 * self.g_U_6386.get())) * a_6730));
            self.f_disc_945(x_6726, y_2_10239, (if (self.g_U_6386.get() > 0.5) { 6 } else { 5 }), &self.f_mix_939(&self.g_SK_6393.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 168.0]), &Arr::of(vec![255.0, 251.0, 220.0]), self.g_U_6386.get()), self.f_clamp_936_1((a_6730 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6387.get() * self.g_MOON_6399.get()) > 0.03) {
            y_3_10240 = (7 + i64f(m::round(((1.0 - self.g_N_6387.get()) * 26.0))));;
            self.f_glow_947_0(86, y_3_10240, 15, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.36 * self.g_N_6387.get()) * self.g_MOON_6399.get()) * (1.0 - self.f_sm_948((self.g_w1_6391.r().d[1].get() * 2.0)))));
            self.f_disc_945(86, y_3_10240, 4, &self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_1((self.g_MOON_6399.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6391.r().d[1].get() * 2.0))));
            if ((self.g_MOON_6399.get() > 0.6) && (self.g_w1_6391.r().d[1].get() < 0.2)) {
                self.f_rect_941_1((86 - 1), (y_3_10240 - 2), 2, 2, [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_942_1((86 + 1), (y_3_10240 + 1), [224.0, 216.0, 200.0], f64::NAN);
            }
        }
        self.f_clouds_961();
        self.f_sheet_962(Sym(161), self.g_w1_6391.r().d[7].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.4), 3);
        a_2_10243 = self.g_w1_6391.r().d[7].get();;
        if (a_2_10243 > 0.03) {
            self.f_streaks_963(4, (0.5 * a_2_10243), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.3), 2, 9, 2.0, 5);
        }
        self.f_sheet_962(Sym(141), self.g_w1_6391.r().d[8].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.25), 5);
        self.f_sheet_962(Sym(133), self.g_w1_6391.r().d[9].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.22), 4);
        a_3_10244 = self.g_w1_6391.r().d[9].get();;
        if (a_3_10244 > 0.03) {
            self.f_streaks_963(5, (0.5 * a_3_10244), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![24.0, 36.0, 72.0]), 0.14), 1, 13, 3.4, 7);
        }
        self.f_sheet_962(Sym(143), self.g_w1_6391.r().d[10].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.2), 3);
        self.f_sheet_962(Sym(146), self.g_w1_6391.r().d[6].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.4), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.5), 3);
        self.f_sheet_962(Sym(135), self.g_w1_6391.r().d[11].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.35), 3);
        if tr(self.g_S_6388.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6388.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6385.get(), self.g_U_6386.get(), self.g_N_6387.get()], &self.g_SK_6393.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_rainbow_966(&self) {
        let mut a_6731: f64 = f64::NAN;
        let mut cols_6732: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6733: i64 = 0;
        let mut i_6734: i64 = 0;
        let mut r_6735: i64 = 0;
        let mut d_6736: i64 = 0;
        let mut y_6737: i64 = 0;
        a_6731 = (self.g_S_6388.r().d[16].get() * self.g_D_6385.get());
        if (a_6731 < 0.02) {
            return;
        }
        cols_6732 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);
        x_6733 = 0;;
        'l1: while (x_6733 < 58) {
            i_6734 = 0;;
            'l2: while (i_6734 < 6) {
                'c2: {
                    r_6735 = (46 - i_6734);;
                    d_6736 = ((r_6735 * r_6735) - ((x_6733 - 8) * (x_6733 - 8)));;
                    if (d_6736 < 0) {
                        break 'c2;
                    }
                    y_6737 = i64f(m::round((58.0 - m::sqrt((d_6736 as f64)))));;
                    if (y_6737 < 36) {
                        self.f_px_942_1(x_6733, y_6737, cols_6732.get(i_6734), (a_6731 * 0.5));
                    }
                }
                i_6734 = i_6734 + 1;
            }
            x_6733 = x_6733 + 1;
        }
    }

    fn f_growRange_969(&self) -> Ta<u8> {
        let mut m_6765: Ta<u8> = <Ta<u8>>::u();
        let mut i_6766: f64 = f64::NAN;
        let mut x_6767: i64 = 0;
        let mut y_6768: i64 = 0;
        let mut p_6769: [f64; 4] = <[f64; 4]>::u();
        let mut h_6770: f64 = f64::NAN;
        let mut r_6771: f64 = f64::NAN;
        let mut b_6772: f64 = f64::NAN;
        let mut d_6773: f64 = f64::NAN;
        let mut X_6774: f64 = f64::NAN;
        let mut tp_6775: i64 = 0;
        let mut n_6776: i64 = 0;
        let mut k_6777: i64 = 0;
        let mut sn_6778: bool = false;
        let mut lt_6779: bool = false;
        let mut x_2_10261: f64 = f64::NAN;
        let mut x_3_10262: f64 = f64::NAN;
        let mut y_3_10264: i64 = 0;
        let mut y_4_10265: i64 = 0;
        let mut i_3_10267: i64 = 0;
        let mut p_3_10269: [f64; 3] = <[f64; 3]>::u();
        let mut h_3_10272: f64 = f64::NAN;
        let mut X_3_10274: f64 = f64::NAN;
        let mut d_3_10276: f64 = f64::NAN;
        let mut b_3_10278: bool = false;
        m_6765 = Ta::<u8>::new(((512 * 24) as f64));
        n_6776 = self.g_PEAK_6435.len();
        x_6767 = 0;;
        'l1: while (x_6767 < 512) {
            y_6768 = (24 - 5);;
            'l2: while (y_6768 < 24) {
                m_6765.seti(((y_6768 * 512) + x_6767), 5);;
                y_6768 = y_6768 + 1;
            }
            x_6767 = x_6767 + 1;
        }
        k_6777 = 0;;
        'l3: while (k_6777 < n_6776) {
            i_6766 = (((k_6777 * 5) as f64) % (n_6776 as f64));;
            p_6769 = self.g_PEAK_6435.getf(i_6766);;
            x_2_10261 = (p_6769[0] - p_6769[2]);;
            'l4: while (x_2_10261 < (p_6769[0] + p_6769[3])) {
                r_6771 = (if (x_2_10261 < p_6769[0]) { ((p_6769[0] - x_2_10261) / p_6769[2]) } else { ((x_2_10261 - p_6769[0]) / p_6769[3]) });;
                h_6770 = ((p_6769[1] * (1.0 - m::pow(r_6771, 0.9))) + (if (r_6771 > 0.08) { (2.2 * (self.f_n1_949_1((x_2_10261 / 2.2), (i_6766 + 3.0)) - 0.5)) } else { 0.0 }));;
                X_6774 = self.f_wrap_951_1(x_2_10261, 512);;
                y_3_10264 = 0.max(i64f(m::round((((24 - 5) as f64) - h_6770))));;
                'l5: while (y_3_10264 < 24) {
                    d_6773 = ((y_3_10264 as f64) - (((24 - 5) as f64) - p_6769[1]));;
                    b_6772 = ((p_6769[0] + (d_6773 * 0.34)) + (3.2 * (self.f_n1_949_1(((y_3_10264 as f64) / 2.3), (i_6766 + 9.0)) - 0.5)));;
                    sn_6778 = ((p_6769[1] > 12.0) && (d_6773 < ((p_6769[1] * 0.3) + (3.4 * self.f_n1_949_1((x_2_10261 / 1.9), (i_6766 + 20.0))))));
                    lt_6779 = ((x_2_10261 < b_6772) || ((x_2_10261 > (b_6772 + 5.0)) && (self.f_n1_949_1(((x_2_10261 - (d_6773 * 0.5)) / 3.4), (i_6766 + 40.0)) > 0.62)));
                    m_6765.setif((((y_3_10264 * 512) as f64) + X_6774), (if (y_3_10264 > (24 - 6)) { 5 } else { (if sn_6778 { (if lt_6779 { 3 } else { 4 }) } else { (if lt_6779 { 1 } else { 2 }) }) }));;
                    y_3_10264 = y_3_10264 + 1;
                }
                x_2_10261 = x_2_10261 + 1.0;
            }
            k_6777 = k_6777 + 1;
        }
        i_3_10267 = 0;;
        'l6: while (i_3_10267 < self.g_MESA_6436.len()) {
            p_3_10269 = self.g_MESA_6436.get(i_3_10267);;
            x_3_10262 = (((-(p_3_10269[2])) / 2.0) - 7.0);;
            'l7: while (x_3_10262 < ((p_3_10269[2] / 2.0) + 7.0)) {
                'c7: {
                    d_3_10276 = ((m::abs(x_3_10262) - (p_3_10269[2] / 2.0)) + (1.6 * (self.f_n1_949_0(((p_3_10269[0] + x_3_10262) / 2.4), 60) - 0.5)));;
                    h_3_10272 = (if (d_3_10276 < 0.0) { (p_3_10269[1] - ((if (self.f_n1_949_0(((p_3_10269[0] + x_3_10262) / 6.0), 61) > 0.62) { 1 } else { 0 }) as f64)) } else { ((p_3_10269[1] * 0.52) * (1.0 - (d_3_10276 / 7.0))) });;
                    if (h_3_10272 < 1.0) {
                        break 'c7;
                    }
                    X_3_10274 = self.f_wrap_951_0(i64f(m::round((p_3_10269[0] + x_3_10262))), 512);;
                    tp_6775 = i64f(m::round((((24 - 5) as f64) - h_3_10272)));;
                    y_4_10265 = tp_6775;;
                    'l8: while (y_4_10265 < (24 - 5)) {
                        b_3_10278 = ((x_3_10262 > (((p_3_10269[2] / 2.0) - 4.0) - (2.0 * self.f_n1_949_0(((y_4_10265 as f64) / 2.0), i_3_10267)))) || (((y_4_10265 > (tp_6775 + 1)) && (d_3_10276 < 0.0)) && (self.f_n1_949_0(((p_3_10269[0] + x_3_10262) / 2.1), (63 + i_3_10267)) > 0.7)));;
                        m_6765.setif((((y_4_10265 * 512) as f64) + X_3_10274), (if ((y_4_10265 == tp_6775) && (d_3_10276 < 0.0)) { 3 } else { (if (((((24 - 5) - y_4_10265) as f64) > (p_3_10269[1] * 0.5)) && ((y_4_10265 % 4) == 2)) { 6 } else { (if b_3_10278 { 2 } else { 1 }) }) }));;
                        y_4_10265 = y_4_10265 + 1;
                    }
                }
                x_3_10262 = x_3_10262 + 1.0;
            }
            i_3_10267 = i_3_10267 + 1;
        }
        return m_6765.clone();
    }

    fn f_A_956(&self, col_6662: &Arr<f64>, z_6663: f64) -> Arr<f64> {
        let mut k_6664: f64 = f64::NAN;
        let mut m_6665: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6666: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10209: Arr<f64> = <Arr<f64>>::u();
        k_6664 = { let t0 = z_6663; if tr(t0) { t0 } else { 0.0 } };
        m_6665 = { let t1 = self.g_LC_6401.r().get(k_6664); if t1.some() { t1 } else { { let t2 = self.g_LC_6401.get(); let t3 = k_6664; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6666 = m_6665.get(ckey(&col_6662.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6666.clone().some() {
            return e_6666.clone();
        }
        e_2_10209 = self.f_C_1(&col_6662);;
        return { let t5 = col_6662.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_10209.get(0) * self.g_AMB_6394.r().get(0)) / 255.0), ((e_2_10209.get(1) * self.g_AMB_6394.r().get(1)) / 255.0), ((e_2_10209.get(2) * self.g_AMB_6394.r().get(2)) / 255.0)]), &self.g_HZC_6397.get(), self.f_clamp_936_1(((self.g_HZ_6396.get() * (0.45 + (0.55 * k_6664))) + (k_6664 * 0.3)), 0.0, 0.95)); m_6665.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_range_970(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6780: i64 = 0;
        let mut y_6781: i64 = 0;
        let mut v_6782: i64 = 0;
        let mut c_6783: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut p_6784: i64 = 0;
        let mut q_6785: f64 = f64::NAN;
        let mut X_6786: f64 = f64::NAN;
        let mut o_6787: i64 = 0;
        let mut c7_6788: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10282: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_10283: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_10284: f64 = f64::NAN;
        let mut q_5_10285: Arr<f64> = <Arr<f64>>::u();
        if !self.g_MM_6431.get().some() {
            self.g_MM_6431.set(self.f_growRange_969());;
        }
        c_6783 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![184.0, 164.0, 208.0]), 0.9), self.f_A_956(&Arr::of(vec![148.0, 132.0, 188.0]), 0.9), self.f_A_956(&Arr::of(vec![255.0, 255.0, 255.0]), 0.6), self.f_A_956(&Arr::of(vec![196.0, 204.0, 240.0]), 0.7), self.f_A_956(&Arr::of(vec![200.0, 180.0, 208.0]), 1.0), self.f_A_956(&Arr::of(vec![168.0, 152.0, 200.0]), 0.9)]);
        o_6787 = i64f(m::floor((self.g_CX_6413.get() * 0.045)));
        c7_6788 = self.f_mix_939(&self.f_A_956(&Arr::of(vec![216.0, 192.0, 212.0]), 0.8), &c_6783.get(3), self.f_sm_948(self.g_cv_6405.get()));
        q_6785 = self.f_sm_948(self.g_cv_6405.get());;
        if (q_6785 > 0.0) {
            {  let t0 = self.f_mix_939(&c_6783.get(1), &c_6783.get(4), (0.6 * q_6785)); c_6783.set(1, t0); };
            {  let t1 = self.f_mix_939(&c_6783.get(2), &c_6783.get(4), (0.35 * q_6785)); c_6783.set(2, t1); };
            {  let t2 = self.f_mix_939(&c_6783.get(5), &c_6783.get(3), (0.5 * q_6785)); c_6783.set(5, t2); };
        }
        if (self.g_N_6387.get() > 0.5) {
            q_2_10282 = c_6783.get(1);;
            c_6783.set(1, c_6783.get(2));;
            c_6783.set(2, q_2_10282.clone());;
            q_3_10283 = c_6783.get(3);;
            c_6783.set(3, c_6783.get(4));;
            c_6783.set(4, q_3_10283.clone());;
        }
        q_4_10284 = (self.g_U_6386.get() * self.g_SUN_6398.get());;
        if (q_4_10284 > 0.05) {
            {  let t3 = self.f_mix_939(&c_6783.get(1), &self.g_SK_6393.r().get(2), (0.32 * q_4_10284)); c_6783.set(1, t3); };
            {  let t4 = self.f_mix_939(&c_6783.get(3), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 156.0, 128.0]), 0.4), (0.7 * q_4_10284)); c_6783.set(3, t4); };
            {  let t5 = self.f_mix_939(&c_6783.get(2), &self.g_SK_6393.r().get(0), (0.25 * q_4_10284)); c_6783.set(2, t5); };
            {  let t6 = self.f_mix_939(&c_6783.get(6), &self.g_SK_6393.r().get(0), (0.1 * q_4_10284)); c_6783.set(6, t6); };
        }
        y_6781 = 0;;
        'l1: while (y_6781 < 24) {
            x_6780 = 0;;
            'l2: while (x_6780 < 128) {
                X_6786 = self.f_wrap_951_0((x_6780 + o_6787), 512);;
                v_6782 = self.g_MM_6431.r().getif((((y_6781 * 512) as f64) + X_6786));;
                if (v_6782 != 0) {
                    p_6784 = (((((y_6781 + 40) - 24) * 128) + x_6780) * 3);;
                    q_5_10285 = (if ((v_6782 == 3) && (((X_6786 > 112.0) && (X_6786 < 236.0)) || ((X_6786 > 346.0) && (X_6786 < 484.0)))) { c7_6788.clone() } else { c_6783.get(v_6782) });;
                    l_g_fb_5.set(p_6784, q_5_10285.get(0));;
                    l_g_fb_5.set((p_6784 + 1), q_5_10285.get(1));;
                    l_g_fb_5.set((p_6784 + 2), q_5_10285.get(2));;
                }
                x_6780 = x_6780 + 1;
            }
            y_6781 = y_6781 + 1;
        }
    }

    fn f_h_1057(&self, i_7373: i64, j_7374: i64, p_7366: f64, s_7367: i64) -> f64 {
        return self.f_hsh_938_0((((((i_7373 as f64) % p_7366) * 1.7) + ((j_7374 as f64) * 37.3)) + (s_7367 as f64)));
    }

    fn f_g_1056(&self, x_7364: f64, y_7365: f64, p_7366: f64, s_7367: i64) -> f64 {
        let mut i_7368: i64 = 0;
        let mut j_7369: i64 = 0;
        let mut u_7370: f64 = f64::NAN;
        let mut w_7371: f64 = f64::NAN;
        let mut u_2_10570: f64 = f64::NAN;
        let mut w_2_10571: f64 = f64::NAN;
        i_7368 = i64f(m::floor(x_7364));
        j_7369 = i64f(m::floor(y_7365));
        u_7370 = (x_7364 - (i_7368 as f64));
        w_7371 = (y_7365 - (j_7369 as f64));
        u_2_10570 = ((u_7370 * u_7370) * (3.0 - (2.0 * u_7370)));;
        w_2_10571 = ((w_7371 * w_7371) * (3.0 - (2.0 * w_7371)));;
        return self.f_lerp_937_0(self.f_lerp_937_0(self.f_h_1057(i_7368, j_7369, p_7366, s_7367), self.f_h_1057((i_7368 + 1), j_7369, p_7366, s_7367), u_2_10570), self.f_lerp_937_0(self.f_h_1057(i_7368, (j_7369 + 1), p_7366, s_7367), self.f_h_1057((i_7368 + 1), (j_7369 + 1), p_7366, s_7367), u_2_10570), w_2_10571);
    }

    fn f_growNoise_1055(&self) {
        let mut x_7357: i64 = 0;
        let mut y_7358: i64 = 0;
        let mut o_7359: i64 = 0;
        let mut v_7360: f64 = f64::NAN;
        let mut f_7361: f64 = f64::NAN;
        let mut a_7362: f64 = f64::NAN;
        self.g_NM_6536.set(Ta::<f32>::new(((256 * 64) as f64)));;
        y_7358 = 0;;
        'l1: while (y_7358 < 64) {
            x_7357 = 0;;
            'l2: while (x_7357 < 256) {
                v_7360 = 0.0;;
                f_7361 = (1.0 / 32.0);;
                a_7362 = 0.5;;
                o_7359 = 0;;
                'l3: while (o_7359 < 4) {
                    v_7360 = (v_7360 + (a_7362 * self.f_g_1056(((x_7357 as f64) * f_7361), (((y_7358 as f64) * f_7361) * 1.7), (256.0 * f_7361), (o_7359 * 9))));;
                    f_7361 = (f_7361 * 2.0);;
                    a_7362 = (a_7362 * 0.5);;
                    o_7359 = o_7359 + 1;
                }
                self.g_NM_6536.r().set(((y_7358 * 256) + x_7357), (v_7360 / 0.94));;
                x_7357 = x_7357 + 1;
            }
            y_7358 = y_7358 + 1;
        }
    }

    fn f_fogBank_1059(&self, y0_7390: i64, y1_7391: i64, a_7392: f64, sd_7393: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7394: i64 = 0;
        let mut x_7395: i64 = 0;
        let mut p_7396: i64 = 0;
        let mut q_7397: f64 = f64::NAN;
        let mut c_7398: Arr<f64> = <Arr<f64>>::u();
        let mut m_7399: f64 = f64::NAN;
        let mut hh_7400: f64 = f64::NAN;
        let mut s_7401: i64 = 0;
        let mut v_7402: f64 = f64::NAN;
        if (a_7392 < 0.02) {
            return;
        }
        if !self.g_NM_6536.get().some() {
            self.f_growNoise_1055();
        }
        c_7398 = self.g_HZC_6397.get();
        m_7399 = (((y0_7390 + y1_7391) as f64) / 2.0);
        hh_7400 = (((y1_7391 - y0_7390) as f64) / 2.0);
        s_7401 = i64f(m::floor(((self.g_S_6388.r().d[15].get() * (1.4 + (sd_7393 as f64))) + (self.g_CX_6413.get() * (0.2 + ((sd_7393 as f64) * 0.1))))));
        y_7394 = y0_7390;;
        'l1: while (y_7394 < y1_7391) {
            q_7397 = (1.0 - (m::abs(((y_7394 as f64) - m_7399)) / hh_7400));;
            x_7395 = 0;; p_7396 = ((y_7394 * 128) * 3);;
            'l2: while (x_7395 < 128) {
                v_7402 = ((a_7392 * q_7397) * self.f_clamp_936_0(((self.g_NM_6536.r().get((((i32i((y_7394 + (sd_7393 * 11))) & i32i(63)) * 256) + (i32i((x_7395 + s_7401)) & i32i(255)))) - 0.22) * 2.4), 0, 1));
                { let t0 = p_7396; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7398.get(0) - (l_g_fb_5.geti(p_7396) as f64)) * v_7402)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7396 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7398.get(1) - (l_g_fb_5.geti((p_7396 + 1)) as f64)) * v_7402)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7396 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7398.get(2) - (l_g_fb_5.geti((p_7396 + 2)) as f64)) * v_7402)); l_g_fb_5.set(t6, t8);  };
                x_7395 = x_7395 + 1; p_7396 = (p_7396 + 3);;
            }
            y_7394 = y_7394 + 1;
        }
    }

    fn f_R_957(&self, col_6667: &Arr<f64>, L_6668: f64) -> Arr<f64> {
        let mut k_6669: i64 = 0;
        let mut m_6670: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6671: Arr<f64> = <Arr<f64>>::u();
        let mut l_6672: f64 = f64::NAN;
        let mut h_6673: f64 = f64::NAN;
        let mut e_2_10210: Arr<f64> = <Arr<f64>>::u();
        k_6669 = (if tr(L_6668) { i64f(m::round((self.f_clamp_936_1(L_6668, 0.0, 1.0) * 8.0))) } else { 0 });
        m_6670 = { let t0 = self.g_RC_6402.r().get((k_6669 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6402.get(); let t2 = k_6669; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6671 = m_6670.get(ckey(&col_6667.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6671.clone().some() {
            return e_6671.clone();
        }
        e_2_10210 = self.f_C_1(&col_6667);;
        l_6672 = ((k_6669 as f64) / 8.0);
        h_6673 = (self.g_HZ_6396.get() * 0.22);
        return { let t4 = col_6667.clone(); let t5 = self.f_mix_939(&Arr::<f64>::of(vec![m::min(255.0, (e_2_10210.get(0) * ((self.g_DAMB_6395.r().get(0) / 255.0) + (0.5 * l_6672)))), m::min(255.0, (e_2_10210.get(1) * ((self.g_DAMB_6395.r().get(1) / 255.0) + (0.32 * l_6672)))), m::min(255.0, (e_2_10210.get(2) * ((self.g_DAMB_6395.r().get(2) / 255.0) + (0.08 * l_6672))))]), &self.g_HZC_6397.get(), h_6673); m_6670.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_px_942_2(&self, x_6583: i64, y_6584: i64, c_6585: &Arr<f64>, a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585.clone();
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = x_6583;;
        y_2_10185 = y_6584;;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585.get(0));;
            l_g_fb_5.set((p_6587 + 1), c_6585.get(1));;
            l_g_fb_5.set((p_6587 + 2), c_6585.get(2));;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585.get(0) - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585.get(1) - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585.get(2) - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_P_968(&self, x_6762: f64, y_6763: f64, c_6764: &Arr<f64>, X_6740: f64, Y_6741: f64) {
        self.f_px_942_2(i64f(m::round((X_6740 + x_6762))), i64f(m::round((Y_6741 + y_6763))), &c_6764, f64::NAN);
    }

    fn f_lerp_937_2(&self, a_6558: f64, b_6559: i64, t_6560: f64) -> f64 {
        return (a_6558 + (((b_6559 as f64) - a_6558) * t_6560));
    }

    fn f_eagle_967(&self) {
        let mut e_6738: f64 = f64::NAN;
        let mut h_6739: f64 = f64::NAN;
        let mut X_6740: f64 = f64::NAN;
        let mut Y_6741: f64 = f64::NAN;
        let mut fx_6742: f64 = f64::NAN;
        let mut fy_6743: f64 = f64::NAN;
        let mut q_6744: f64 = f64::NAN;
        let mut fp_6745: f64 = f64::NAN;
        let mut dk_6746: Arr<f64> = <Arr<f64>>::u();
        let mut md_6747: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6748: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6749: Arr<f64> = <Arr<f64>>::u();
        let mut i_6750: i64 = 0;
        let mut k_6751: i64 = 0;
        let mut s_6752: i64 = 0;
        let mut u_6753: i64 = 0;
        let mut v_6754: f64 = f64::NAN;
        let mut wx_6757: f64 = f64::NAN;
        let mut wy_6758: f64 = f64::NAN;
        let mut bx_6759: f64 = f64::NAN;
        let mut i_2_10249: i64 = 0;
        let mut i_3_10250: i64 = 0;
        let mut i_4_10251: i64 = 0;
        let mut k_3_10253: f64 = f64::NAN;
        let mut u_3_10255: f64 = f64::NAN;
        let mut v_3_10257: i64 = 0;
        e_6738 = self.g_S_6388.r().d[11].get();
        if (e_6738 > 40.0) {
            return;
        }
        h_6739 = (self.g_t_6389.get() * 0.42);
        X_6740 = ((60.0 + (m::sin(h_6739) * 15.0)) + (e_6738 * 1.4));
        Y_6741 = ((12.0 - (m::cos(h_6739) * 3.0)) - (e_6738 * 0.3));
        fx_6742 = m::cos(h_6739);
        fy_6743 = (m::sin(h_6739) * 0.34);
        q_6744 = self.f_wrap_951_1(self.g_t_6389.get(), 9);
        fp_6745 = (if (q_6744 < 2.2) { (m::sin((q_6744 * 8.6)) * 2.4) } else { 0.0 });
        dk_6746 = self.f_R_957(&Arr::of(vec![116.0, 72.0, 92.0]), f64::NAN);
        md_6747 = self.f_R_957(&Arr::of(vec![160.0, 108.0, 96.0]), f64::NAN);
        lt_6748 = self.f_R_957(&Arr::of(vec![216.0, 160.0, 120.0]), f64::NAN);
        gd_6749 = self.f_R_957(&Arr::of(vec![255.0, 204.0, 112.0]), f64::NAN);
        i_6750 = 0;;
        'l1: while (i_6750 < 4) {
            k_6751 = (-i_6750);;
            'l2: while (k_6751 <= i_6750) {
                u_6753 = ((-3) - i_6750);;
                v_6754 = ((k_6751 as f64) * 0.55);;
                self.f_P_968(((fx_6742 * (u_6753 as f64)) - ((fy_6743 * v_6754) * 2.0)), ((fy_6743 * (u_6753 as f64)) + (((m::abs(fx_6742) * 0.75) + 0.25) * v_6754)), &(if (i_6750 == 1) { lt_6748.clone() } else { (if (i_6750 == 3) { dk_6746.clone() } else { md_6747.clone() }) }), X_6740, Y_6741);
                k_6751 = k_6751 + 1;
            }
            i_6750 = i_6750 + 1;
        }
        s_6752 = 1;;
        'l3: while (s_6752 > (-2)) {
            i_2_10249 = 0;;
            'l4: while (i_2_10249 <= 18) {
                u_3_10255 = ((i_2_10249 as f64) / 18.0);;
                wx_6757 = (((((-m::sin(h_6739)) * 8.4) * (s_6752 as f64)) * u_3_10255) - (((fx_6742 * 1.6) * u_3_10255) * u_3_10255));;
                wy_6758 = (((((m::cos(h_6739) * 3.2) * (s_6752 as f64)) * u_3_10255) - (((2.0 + fp_6745) * u_3_10255) * (1.25 - (0.4 * u_3_10255)))) + ((((s_6752 as f64) * 2.6) * u_3_10255) * ((if (m::cos(h_6739) > 0.0) { 1 } else { (-1) }) as f64)));;
                k_3_10253 = self.f_lerp_937_2(3.4, 2, u_3_10255);;
                v_3_10257 = 0;;
                'l5: while (v_3_10257 <= 6) {
                    bx_6759 = self.f_lerp_937_0((k_3_10253 * 0.55), ((-k_3_10253) * 0.65), ((v_3_10257 as f64) / 6.0));;
                    self.f_P_968((wx_6757 + (((fx_6742 * 0.75) + (if (fx_6742 < 0.0) { (-0.25) } else { 0.25 })) * bx_6759)), ((wy_6758 + (fy_6743 * bx_6759)) + (((1.0 - m::abs(fx_6742)) * (-bx_6759)) * 0.5)), &(if (v_3_10257 < 2) { dk_6746.clone() } else { (if ((v_3_10257 > 4) && (i_2_10249 < 14)) { lt_6748.clone() } else { (if (i_2_10249 > 15) { dk_6746.clone() } else { md_6747.clone() }) }) }), X_6740, Y_6741);
                    v_3_10257 = v_3_10257 + 1;
                }
                i_2_10249 = i_2_10249 + 1;
            }
            s_6752 = (s_6752 - 2);;
        }
        i_3_10250 = (-3);;
        'l6: while (i_3_10250 < 4) {
            self.f_P_968((fx_6742 * (i_3_10250 as f64)), (fy_6743 * (i_3_10250 as f64)), &dk_6746, X_6740, Y_6741);
            if ((i_3_10250 > (-3)) && (i_3_10250 < 3)) {
                self.f_P_968((fx_6742 * (i_3_10250 as f64)), ((fy_6743 * (i_3_10250 as f64)) + 1.0), &md_6747, X_6740, Y_6741);
            }
            i_3_10250 = i_3_10250 + 1;
        }
        i_4_10251 = (if (fx_6742 < 0.0) { (-1) } else { 1 });;
        self.f_P_968((fx_6742 * 4.0), (fy_6743 * 4.0), &gd_6749, X_6740, Y_6741);
        self.f_P_968((fx_6742 * 4.0), ((fy_6743 * 4.0) - 1.0), &gd_6749, X_6740, Y_6741);
        self.f_P_968(((fx_6742 * 4.0) + (i_4_10251 as f64)), (fy_6743 * 4.0), &gd_6749, X_6740, Y_6741);
        self.f_P_968(((fx_6742 * 4.0) + ((i_4_10251 * 2) as f64)), ((fy_6743 * 4.0) + 0.6), &self.f_R_957(&Arr::of(vec![108.0, 92.0, 112.0]), f64::NAN), X_6740, Y_6741);
    }

    fn f_growDunes_971(&self, h_6789: i64, n_6790: i64, amp_6791: i64, sd_6792: i64, PK_6793: &Arr<[f64; 4]>) -> Ta<u8> {
        let mut m_6794: Ta<u8> = <Ta<u8>>::u();
        let mut i_6795: f64 = f64::NAN;
        let mut k_6796: i64 = 0;
        let mut x_6797: i64 = 0;
        let mut y_6798: i64 = 0;
        let mut X_6799: f64 = f64::NAN;
        let mut p_6800: i64 = 0;
        let mut hh_6801: f64 = f64::NAN;
        let mut wl_6802: f64 = f64::NAN;
        let mut wr_6803: f64 = f64::NAN;
        let mut r_6804: f64 = f64::NAN;
        let mut tp_6805: f64 = f64::NAN;
        let mut b_6806: f64 = f64::NAN;
        let mut d_6807: f64 = f64::NAN;
        let mut v_6808: f64 = f64::NAN;
        let mut x_2_10290: i64 = 0;
        let mut y_3_10292: i64 = 0;
        m_6794 = Ta::<u8>::new(((768 * h_6789) as f64));
        x_6797 = 0;;
        'l1: while (x_6797 < 768) {
            y_6798 = (h_6789 - 4);;
            'l2: while (y_6798 < h_6789) {
                m_6794.seti(((y_6798 * 768) + x_6797), 1);;
                y_6798 = y_6798 + 1;
            }
            x_6797 = x_6797 + 1;
        }
        k_6796 = 0;;
        'l3: while (k_6796 < n_6790) {
            i_6795 = (((k_6796 * 3) as f64) % (n_6790 as f64));;
            p_6800 = i64f(m::round((((i_6795 + (0.5 * self.f_hsh_938_0(((i_6795 * 3.0) + (sd_6792 as f64))))) * 768.0) / (n_6790 as f64))));;
            hh_6801 = ((amp_6791 as f64) * (0.45 + (0.55 * self.f_hsh_938_0(((i_6795 * 7.0) + (sd_6792 as f64))))));;
            wl_6802 = ((768.0 / (n_6790 as f64)) * (0.8 + (0.5 * self.f_hsh_938_0((i_6795 + (sd_6792 as f64))))));;
            wr_6803 = ((768.0 / (n_6790 as f64)) * (0.55 + (0.35 * self.f_hsh_938_0(((i_6795 * 5.0) + (sd_6792 as f64))))));;
            PK_6793.setf(i_6795, [(p_6800 as f64), (((h_6789 - 2) as f64) - hh_6801), i_6795, (k_6796 as f64)]);;
            x_2_10290 = i64f(m::ceil((-wl_6802)));;
            'l4: while ((x_2_10290 as f64) < wr_6803) {
                r_6804 = (if (x_2_10290 < 0) { (((-x_2_10290) as f64) / wl_6802) } else { ((x_2_10290 as f64) / wr_6803) });;
                tp_6805 = (((h_6789 - 2) as f64) - (hh_6801 * (if (x_2_10290 < 0) { m::pow((1.0 - r_6804), 1.35) } else { m::pow((1.0 - r_6804), 1.7) })));;
                X_6799 = self.f_wrap_951_0((p_6800 + x_2_10290), 768);;
                y_3_10292 = 0.max(i64f(m::round(tp_6805)));;
                'l5: while (y_3_10292 < h_6789) {
                    d_6807 = ((y_3_10292 as f64) - (((h_6789 - 2) as f64) - hh_6801));;
                    b_6806 = ((d_6807 * 0.9) + (3.4 * m::sin(((d_6807 * 0.42) + i_6795))));;
                    v_6808 = ((d_6807 - (0.25 * (x_2_10290 as f64))) + (1.6 * m::sin((((x_2_10290 as f64) * 0.13) + i_6795))));;
                    { let t0 = (((y_3_10292 * 768) as f64) + X_6799); let t1 = (if ((y_3_10292 == i64f(m::round(tp_6805))) && ((x_2_10290 as f64) < (b_6806 + 1.0))) { 3 } else { (if ((x_2_10290 as f64) < b_6806) { (if ((((y_3_10292 as f64) > (tp_6805 + 2.0)) && (self.f_wrap_951_1(v_6808, 5) < 1.0)) && (self.f_n1_949_1((((x_2_10290 + (y_3_10292 * 2)) as f64) / 7.0), (i_6795 + 31.0)) > 0.36)) { 4 } else { 1 }) } else { (if (((x_2_10290 as f64) < (b_6806 + 1.2)) && (d_6807 > 1.0)) { 3 } else { 2 }) }) }); m_6794.setif(t0, t1); };
                    y_3_10292 = y_3_10292 + 1;
                }
                x_2_10290 = x_2_10290 + 1;
            }
            k_6796 = k_6796 + 1;
        }
        return m_6794.clone();
    }

    fn f_sandc_973(&self, i_6822: i64, z_6823: f64, fv_6824: f64) -> Arr<f64> {
        let mut c_6825: Arr<f64> = <Arr<f64>>::u();
        let mut w_6826: f64 = f64::NAN;
        c_6825 = self.f_A_956(&self.g_SAND_6446.get(i_6822), z_6823);
        if (self.g_N_6387.get() > 0.02) {
            c_6825 = self.f_mix_939(&c_6825, &self.f_A_956(&self.g_SANDN_6447.get(i_6822), z_6823), (0.75 * self.g_N_6387.get()));;
        }
        w_6826 = m::max((self.g_wet_6408.get() * 0.95), (self.g_slu_6406.get() * 0.7));;
        if (w_6826 > 0.02) {
            c_6825 = self.f_mix_939(&c_6825, &self.f_A_956(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![216.0, 168.0, 164.0]), Arr::of(vec![192.0, 144.0, 152.0]), Arr::of(vec![152.0, 120.0, 156.0]), Arr::of(vec![232.0, 196.0, 188.0])])).get(i_6822), z_6823), w_6826);;
        }
        if (self.g_cv_6405.get() > 0.0) {
            c_6825 = self.f_mix_939(&c_6825, &self.f_A_956(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![238.0, 242.0, 252.0]), Arr::of(vec![208.0, 220.0, 248.0]), Arr::of(vec![255.0, 255.0, 255.0])])).get(i_6822), z_6823), (self.f_sm_948(self.g_cv_6405.get()) * (if tr(fv_6824) { 0.5 } else { 0.95 })));;
        }
        if (self.g_S_6388.r().d[28].get() > 0.02) {
            c_6825 = self.f_mix_939(&c_6825, &self.f_A_956(&Arr::of(vec![255.0, 255.0, 255.0]), z_6823), (self.g_S_6388.r().d[28].get() * 0.35));;
        }
        return c_6825.clone();
    }

    fn f_clamp_936_2(&self, v_6555: i64, a_6556: i64, b_6557: i64) -> i64 {
        return (if (v_6555 < a_6556) { a_6556 } else { (if (v_6555 > b_6557) { b_6557 } else { v_6555 }) });
    }

    fn f_scl_940(&self, c_6565: &Arr<f64>, k_6566: f64) -> Arr<f64> {
        let mut c_6565 = c_6565.clone();
        return Arr::<f64>::of(vec![(self.f_clamp_936_2((i32f(((c_6565.get(0) * k_6566) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_2((i32f(((c_6565.get(1) * k_6566) + 0.5)) | i32i(0)), 0, 255) as f64), (self.f_clamp_936_2((i32f(((c_6565.get(2) * k_6566) + 0.5)) | i32i(0)), 0, 255) as f64)]);
    }

    fn f_faces_974(&self, z_6827: f64, k_6828: f64) -> Arr<Arr<f64>> {
        let mut l_6829: Arr<f64> = <Arr<f64>>::u();
        let mut s_6830: Arr<f64> = <Arr<f64>>::u();
        let mut c_6831: Arr<f64> = <Arr<f64>>::u();
        let mut q_6832: f64 = f64::NAN;
        let mut r_6833: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10309: Arr<f64> = <Arr<f64>>::u();
        l_6829 = self.f_sandc_973(0, z_6827, 1.0);
        s_6830 = self.f_sandc_973(2, z_6827, f64::NAN);
        c_6831 = self.f_sandc_973(3, (z_6827 - 0.05), f64::NAN);
        q_6832 = (self.g_U_6386.get() * self.g_SUN_6398.get());
        if (q_6832 > 0.05) {
            l_6829 = self.f_mix_939(&l_6829, &self.g_SK_6393.r().get(2), (k_6828 * q_6832));;
            c_6831 = self.f_mix_939(&c_6831, &self.g_SK_6393.r().get(2), (0.7 * q_6832));;
            s_6830 = self.f_mix_939(&s_6830, &self.g_SK_6393.r().get(0), (0.36 * q_6832));;
        }
        if ((self.g_N_6387.get() > 0.5) && (self.g_cv_6405.get() < 0.5)) {
            q_2_10309 = l_6829.clone();;
            l_6829 = self.f_scl_940(&self.f_mix_939(&l_6829, &s_6830, 0.8), (1.0 - (0.14 * self.g_MOON_6399.get())));;
            s_6830 = self.f_mix_939(&s_6830, &q_2_10309, 0.85);;
            c_6831 = self.f_mix_939(&c_6831, &Arr::of(vec![220.0, 232.0, 255.0]), (0.35 * self.g_MOON_6399.get()));;
        }
        r_6833 = self.f_mix_939(&l_6829, &s_6830, (0.3 + (0.12 * self.g_U_6386.get())));;
        if (self.g_cv_6405.get() > 0.0) {
            r_6833 = self.f_mix_939(&r_6833, &self.f_sandc_973(3, z_6827, f64::NAN), (self.g_cv_6405.get() * 0.8));;
        }
        return Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), l_6829.clone(), s_6830.clone(), c_6831.clone(), r_6833.clone(), self.f_mix_939(&s_6830, &l_6829, 0.4)]);
    }

    fn f_dunes_972(&self, m_6809: &Ta<u8>, h_6810: i64, yb_6811: i64, off_6812: f64, T_6813: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6814: i64 = 0;
        let mut y_6815: i64 = 0;
        let mut v_6816: i64 = 0;
        let mut p_6817: i64 = 0;
        let mut q_6818: Arr<f64> = <Arr<f64>>::u();
        let mut o_6819: f64 = f64::NAN;
        let mut X_6820: f64 = f64::NAN;
        let mut Y_6821: i64 = 0;
        o_6819 = self.f_wrap_951_0(i64f(m::floor(off_6812)), 768);
        Y_6821 = (yb_6811 - h_6810);
        y_6815 = 0;;
        'l1: while (y_6815 < h_6810) {
            x_6814 = 0;; p_6817 = (((Y_6821 + y_6815) * 128) * 3);;
            'l2: while (x_6814 < 128) {
                X_6820 = ((x_6814 as f64) + o_6819);;
                if (X_6820 >= 768.0) {
                    X_6820 = (X_6820 - 768.0);;
                }
                v_6816 = m_6809.getif((((y_6815 * 768) as f64) + X_6820));;
                if (v_6816 != 0) {
                    q_6818 = T_6813.get(v_6816);;
                    l_g_fb_5.set(p_6817, q_6818.get(0));;
                    l_g_fb_5.set((p_6817 + 1), q_6818.get(1));;
                    l_g_fb_5.set((p_6817 + 2), q_6818.get(2));;
                }
                x_6814 = x_6814 + 1; p_6817 = (p_6817 + 3);;
            }
            y_6815 = y_6815 + 1;
        }
    }

    fn f_mirage_981(&self) {
        let mut a_6879: f64 = f64::NAN;
        let mut y_6880: i64 = 0;
        let mut x0_6881: i64 = 0;
        let mut x1_6882: i64 = 0;
        let mut c_6883: Arr<f64> = <Arr<f64>>::u();
        let mut w_6884: Arr<f64> = <Arr<f64>>::u();
        let mut i_6885: i64 = 0;
        let mut q_6886: f64 = f64::NAN;
        let mut x0_3_10323: i64 = 0;
        a_6879 = self.g_S_6388.r().d[22].get();
        c_6883 = self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.7);
        w_6884 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (a_6879 < 0.02) {
            return;
        }
        y_6880 = 39;;
        'l1: while (y_6880 < 43) {
            q_6886 = vg(&([6.0, 0.0, 3.0, 14.0]), (y_6880 - 39));;
            x0_6881 = i64f(m::round((((20.0 + q_6886) + (2.6 * m::sin(((self.g_t_6389.get() * 1.7) + ((y_6880 as f64) * 1.9))))) + (6.0 * m::sin((self.g_t_6389.get() * 0.11))))));;
            x1_6882 = i64f(m::round((((100.0 - (q_6886 * 1.3)) + (2.6 * m::sin(((self.g_t_6389.get() * 1.4) + ((y_6880 as f64) * 2.3))))) + (7.0 * m::sin(((self.g_t_6389.get() * 0.13) + 1.0))))));;
            self.f_hl_943_0(x0_6881, y_6880, (x1_6882 - x0_6881), &(if (y_6880 == 39) { w_6884.clone() } else { c_6883.clone() }), (a_6879 * (if (y_6880 == 39) { 0.55 } else { 0.8 })));
            self.f_hl_943_0((x0_6881 - 4), y_6880, 3, &c_6883, (a_6879 * 0.5));
            self.f_hl_943_0((x1_6882 + 2), y_6880, 4, &c_6883, (a_6879 * 0.4));
            y_6880 = y_6880 + 1;
        }
        i_6885 = 0;;
        'l2: while (i_6885 < 5) {
            x0_3_10323 = ((30 + (i_6885 * 14)) + i64f(m::round((2.0 * m::sin(((self.g_t_6389.get() * 1.1) + (i_6885 as f64)))))));;
            self.f_hl_943_0(x0_3_10323, (40 + (i_6885 % 3)), (5 + (i_6885 % 4)), &w_6884, (a_6879 * (0.4 + (0.4 * m::sin(((self.g_t_6389.get() * 1.9) + ((i_6885 as f64) * 1.7)))))));
            i_6885 = i_6885 + 1;
        }
    }

    fn f_fennec_982(&self, o2_6887: f64) {
        let mut P_6888: R<S17> = <R<S17>>::u();
        let mut i_6889: [f64; 4] = <[f64; 4]>::u();
        let mut x_6890: i64 = 0;
        let mut y_6891: i64 = 0;
        let mut u_6892: f64 = f64::NAN;
        let mut c_6893: Arr<f64> = <Arr<f64>>::u();
        let mut d_6894: Arr<f64> = <Arr<f64>>::u();
        let mut e_6895: Arr<f64> = <Arr<f64>>::u();
        let mut h_6896: i64 = 0;
        let mut u_2_10325: i64 = 0;
        P_6888 = self.g_S_6388.r().fx_.get();
        if ((P_6888.k_.get() < 0.0) || (P_6888.age_.get() > 13.0)) {
            return;
        }
        i_6889 = self.g_PK2_6443.getf(P_6888.k_.get());;
        x_6890 = (i64f(m::round((self.f_wrap_951_1(((i_6889[0] - o2_6887) + 80.0), 768) - 80.0))) - 1);;
        if ((x_6890 < (-8)) || (x_6890 > (128 + 8))) {
            return;
        }
        u_6892 = (self.f_sm_948((P_6888.age_.get() / 1.4)) * self.f_sm_948(((13.0 - P_6888.age_.get()) / 1.2)));;
        y_6891 = (((27 + i64f(m::round(i_6889[1]))) + 1) + i64f(m::round(((1.0 - u_6892) * 9.0))));;
        c_6893 = self.f_A_956(&Arr::of(vec![248.0, 180.0, 128.0]), 0.15);;
        d_6894 = self.f_A_956(&Arr::of(vec![255.0, 240.0, 220.0]), 0.1);;
        e_6895 = self.f_A_956(&Arr::of(vec![160.0, 92.0, 96.0]), 0.1);;
        h_6896 = (if ((P_6888.age_.get() > 5.0) && (P_6888.age_.get() < 8.5)) { (-1) } else { 1 });;
        if (self.g_N_6387.get() > 0.5) {
            c_6893 = self.f_mix_939(&c_6893, &Arr::of(vec![255.0, 240.0, 220.0]), 0.25);;
            d_6894 = self.f_mix_939(&d_6894, &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
        }
        self.f_rect_941_0(x_6890, (y_6891 - 3), 3, 4, &c_6893, f64::NAN);
        self.f_vl_944_1((x_6890 + (if (h_6896 > 0) { 2 } else { 0 })), (y_6891 - 2), 2, &d_6894, f64::NAN);
        self.f_rect_941_0(x_6890, (y_6891 - 5), 3, 2, &c_6893, f64::NAN);
        self.f_px_942_2((x_6890 + (if (h_6896 > 0) { 3 } else { (-1) })), (y_6891 - 4), &d_6894, f64::NAN);
        self.f_px_942_2((x_6890 + (if (h_6896 > 0) { 2 } else { 0 })), (y_6891 - 5), &e_6895, f64::NAN);
        u_2_10325 = (if (self.f_wrap_951_1(P_6888.age_.get(), 3) > 2.7) { 1 } else { 0 });;
        self.f_vl_944_1((x_6890 - 1), ((y_6891 - 7) + u_2_10325), 2, &c_6893, f64::NAN);
        self.f_px_942_2(x_6890, (y_6891 - 6), &c_6893, f64::NAN);
        self.f_vl_944_1((x_6890 + 3), (y_6891 - 7), 2, &c_6893, f64::NAN);
        self.f_px_942_2((x_6890 + 2), (y_6891 - 6), &c_6893, f64::NAN);
    }

    fn f_px_942_3(&self, x_6583: f64, y_6584: f64, c_6585: &Arr<f64>, a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585.clone();
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = i64f(m::floor(x_6583));;
        y_2_10185 = i64f(m::floor(y_6584));;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585.get(0));;
            l_g_fb_5.set((p_6587 + 1), c_6585.get(1));;
            l_g_fb_5.set((p_6587 + 2), c_6585.get(2));;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585.get(0) - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585.get(1) - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585.get(2) - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_tongue_980(&self, age_6861: f64, x_6862: f64, Y_6863: f64, tp_6864: i64, h_6865: i64, f_6866: &Arr<Arr<f64>>, ok_6867: &FnV<dyn Fn(&W, f64, f64) -> bool + '_>, sd_6868: f64) {
        let mut y_6869: i64 = 0;
        let mut u_6870: i64 = 0;
        let mut d_6871: i64 = 0;
        let mut fr_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut c_6874: f64 = f64::NAN;
        let mut a_6875: f64 = f64::NAN;
        let mut q_6876: f64 = f64::NAN;
        let mut lt_6877: Arr<f64> = <Arr<f64>>::u();
        let mut md_6878: Arr<f64> = <Arr<f64>>::u();
        let mut u_3_10318: i64 = 0;
        let mut q_2_10319: f64 = f64::NAN;
        fr_6872 = ((age_6861 * 6.5) - ((age_6861 * age_6861) * 0.28));
        a_6875 = (1.0 - self.f_sm_948(((age_6861 - 6.0) / 5.0)));
        lt_6877 = self.f_mix_939(&f_6866.get(1), &f_6866.get(3), 0.5);
        md_6878 = self.f_mix_939(&f_6866.get(2), &f_6866.get(1), 0.45);
        if (age_6861 > 7.0) {
            fr_6872 = ((6.5 * 7.0) - (49.0 * 0.28));;
        }
        y_6869 = (tp_6864 + 1);;
        'l1: while (y_6869 < h_6865) {
            d_6871 = (y_6869 - tp_6864);;
            if ((d_6871 as f64) > fr_6872) {
                break 'l1;
            }
            w_6873 = (2.4 + ((d_6871 as f64) * 0.36));;
            c_6874 = ((3.0 + ((d_6871 as f64) * 1.15)) + (2.4 * m::sin((((d_6871 as f64) * 0.34) + sd_6868))));;
            u_6870 = i64f(m::floor((c_6874 - w_6873)));;
            'l2: while ((u_6870 as f64) <= (c_6874 + w_6873)) {
                'c2: {
                    q_6876 = (m::abs(((u_6870 as f64) - c_6874)) / w_6873);;
                    if (((q_6876 > 0.8) && (self.f_n1_949_1(((y_6869 as f64) / 2.5), (if ((u_6870 as f64) > c_6874) { sd_6868 } else { (sd_6868 + 1.0) })) < 0.5)) || !(ok_6867.f())(self, (x_6862 + (u_6870 as f64)), (y_6869 as f64))) {
                        break 'c2;
                    }
                    q_2_10319 = self.f_n1_949_1((((d_6871 as f64) - (age_6861 * 7.0)) / 5.5), ((((i32i(i64f(m::round(((u_6870 as f64) - c_6874)))) >> (1 & 31)) * 3) as f64) + sd_6868));;
                    self.f_px_942_3((x_6862 + (u_6870 as f64)), (Y_6863 + (y_6869 as f64)), &(if ((q_2_10319 > 0.55) || ((d_6871 as f64) > (fr_6872 - 1.6))) { lt_6877.clone() } else { md_6878.clone() }), a_6875);
                }
                u_6870 = u_6870 + 1;
            }
            y_6869 = y_6869 + 1;
        }
        if ((age_6861 < 6.0) && (fr_6872 < ((h_6865 - tp_6864) as f64))) {
            u_3_10318 = 0;;
            'l3: while (u_3_10318 < 5) {
                if (self.f_hsh_938_0((((u_3_10318 as f64) * 3.1) + (i64f(m::floor((age_6861 * 6.0))) as f64))) > 0.4) {
                    self.f_px_942_3((((((x_6862 + 3.0) + (fr_6872 * 1.15)) + ((u_3_10318 as f64) * 1.6)) - 3.0) + (2.4 * m::sin(((fr_6872 * 0.34) + sd_6868)))), ((((Y_6863 + (tp_6864 as f64)) + fr_6872) - 1.0) - (2.0 * self.f_hsh_938_1((u_3_10318 + i64f(m::floor((age_6861 * 6.0))))))), &lt_6877, 0.7);
                }
                u_3_10318 = u_3_10318 + 1;
            }
        }
    }

    fn f_slides_978(&self, o2_6853: f64, f_6854: &Arr<Arr<f64>>) {
        let mut P_6855: R<S17> = <R<S17>>::u();
        let mut i_6856: [f64; 4] = <[f64; 4]>::u();
        let mut x_6857: i64 = 0;
        P_6855 = self.g_S_6388.r().sl_.get();
        if (P_6855.age_.get() > 11.0) {
            return;
        }
        if (P_6855.k_.get() < 0.0) {
            return;
        }
        i_6856 = self.g_PK2_6443.getf(P_6855.k_.get());;
        x_6857 = i64f(m::round((self.f_wrap_951_1(((i_6856[0] - o2_6853) + 80.0), 768) - 80.0)));;
        if ((x_6857 < (-40)) || (x_6857 > (128 + 10))) {
            return;
        }
        self.f_tongue_980(P_6855.age_.get(), (x_6857 as f64), 27.0, i64f(m::round(i_6856[1])), 23, &f_6854, &{ let o2_6853 = o2_6853.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> bool> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> bool { { let mut xx_6858: f64 = a0_; let mut y_6859: f64 = a1_;         let mut v_6860: i64 = 0;
        v_6860 = w_.g_D2_6441.r().getif(((y_6859 * 768.0) + w_.f_wrap_951_1((xx_6858 + (i64f(m::floor(o2_6853)) as f64)), 768)));
        return ((v_6860 == 2) || (v_6860 == 5));
 } }); FnV::of(r_) }, i_6856[2]);
    }

    fn f_plume_977_0(&self, x_6844: i64, y_6845: i64, i_6846: i64, a_6847: f64, c_6848: &Arr<f64>) {
        let mut j_6849: i64 = 0;
        let mut h_6850: f64 = f64::NAN;
        let mut n_6851: i64 = 0;
        let mut sp_6852: f64 = f64::NAN;
        n_6851 = i64f(m::round((10.0 + (22.0 * self.f_clamp_936_1(self.g_WD_6400.get(), 0.0, 1.0)))));
        sp_6852 = (5.0 + (12.0 * self.f_clamp_936_1(self.g_WD_6400.get(), 0.0, 1.2)));
        j_6849 = 0;;
        'l1: while (j_6849 < n_6851) {
            'c1: {
                h_6850 = ((0.6 + (((j_6849 as f64) * 0.09) * (0.5 + self.g_WD_6400.get()))) + ((2.2 * (self.f_n1_949_0((((j_6849 as f64) - (self.g_t_6389.get() * sp_6852)) / 4.4), i_6846) - 0.3)) * (0.5 + (0.5 * a_6847))));;
                if (h_6850 < 0.5) {
                    break 'c1;
                }
                self.f_vl_944_1((x_6844 + j_6849), i64f(m::round(((((y_6845 as f64) - ((j_6849 as f64) * 0.1)) - (h_6850 * 0.6)) + (1.3 * self.f_n1_949_0((((j_6849 as f64) - (self.g_t_6389.get() * sp_6852)) / 7.0), (i_6846 + 4)))))), 1.max(i64f(m::round(h_6850))), &c_6848, ((a_6847 * 0.8) * (1.0 - ((j_6849 as f64) / (n_6851 as f64)))));
            }
            j_6849 = j_6849 + 1;
        }
    }

    fn f_smoke_976(&self, o2_6837: f64, f_6838: &Arr<Arr<f64>>) {
        let mut i_6839: i64 = 0;
        let mut x_6840: i64 = 0;
        let mut P_6841: [f64; 4] = <[f64; 4]>::u();
        let mut a_6842: f64 = f64::NAN;
        let mut c_6843: Arr<f64> = <Arr<f64>>::u();
        a_6842 = (self.f_clamp_936_0((0.22 + ((self.g_WD_6400.get() - 0.1) * 1.3)), 0, 1) * self.g_DRY_6414.get());
        c_6843 = self.f_mix_939(&f_6838.get(3), &self.g_SK_6393.r().get(2), 0.4);
        if (a_6842 < 0.05) {
            return;
        }
        i_6839 = 0;;
        'l1: while (i_6839 < 8) {
            'c1: {
                P_6841 = self.g_PK2_6443.get(i_6839);;
                x_6840 = i64f(m::round((self.f_wrap_951_1(((P_6841[0] - o2_6837) + 80.0), 768) - 80.0)));;
                if ((x_6840 < (-45)) || (x_6840 > 134)) {
                    break 'c1;
                }
                self.f_plume_977_0(x_6840, (27 + i64f(m::round(P_6841[1]))), i_6839, a_6842, &c_6843);
            }
            i_6839 = i_6839 + 1;
        }
    }

    fn f_devil_983(&self) {
        let mut P_6897: R<S17> = <R<S17>>::u();
        let mut a_6898: f64 = f64::NAN;
        let mut j_6899: i64 = 0;
        let mut i_6900: i64 = 0;
        let mut H_6901: i64 = 0;
        let mut w_6902: f64 = f64::NAN;
        let mut c_6903: f64 = f64::NAN;
        let mut x_6904: f64 = f64::NAN;
        let mut l_6905: Arr<f64> = <Arr<f64>>::u();
        let mut s_6906: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10329: i64 = 0;
        P_6897 = self.g_S_6388.r().dd_.get();
        a_6898 = P_6897.age_.get();
        if (a_6898 > 24.0) {
            return;
        }
        H_6901 = i64f(m::round(((21.0 * self.f_sm_948((a_6898 / 4.0))) * self.f_sm_948(((24.0 - a_6898) / 4.0)))));;
        if (H_6901 < 2) {
            return;
        }
        x_6904 = (P_6897.x_.get() - (self.g_CX_6413.get() * 0.55));;
        if ((x_6904 < -14.0) || (x_6904 > ((128 + 14) as f64))) {
            return;
        }
        l_6905 = self.f_mix_939(&self.g_F2_6450.r().get(3), &self.g_SK_6393.r().get(2), 0.25);;
        s_6906 = self.f_mix_939(&self.g_F2_6450.r().get(1), &self.g_F2_6450.r().get(2), 0.6);;
        j_6899 = 0;;
        'l1: while (j_6899 < H_6901) {
            w_6902 = ((1.0 + (4.2 * m::pow(((j_6899 as f64) / 21.0), 1.3))) + (0.8 * self.f_n1_949_0((((j_6899 as f64) / 2.0) - (self.g_t_6389.get() * 3.0)), 3)));;
            c_6903 = ((x_6904 + ((j_6899 as f64) * 0.22)) + (1.5 * m::sin(((self.g_t_6389.get() * 1.5) - ((j_6899 as f64) * 0.33)))));;
            i_6900 = i64f(m::round((-w_6902)));;
            'l2: while ((i_6900 as f64) <= w_6902) {
                'c2: {
                    if (((j_6899 as f64) > ((H_6901 as f64) * 0.75)) && ((i_6900.abs() as f64) > (w_6902 * ((1.9 - ((1.5 * (j_6899 as f64)) / (H_6901 as f64))) + (0.7 * (self.f_n1_949_0((((j_6899 as f64) / 1.6) + (self.g_t_6389.get() * 1.2)), (if (i_6900 > 0) { 4 } else { 5 })) - 0.5)))))) {
                        break 'c2;
                    }
                    self.f_px_942_2(i64f(m::round((c_6903 + (i_6900 as f64)))), (48 - j_6899), &(if (((i_6900 as f64) > (w_6902 * 0.35)) || ((w_6902 > 2.0) && (m::abs((((i_6900 as f64) / w_6902) - (1.3 * m::sin(((self.g_t_6389.get() * 1.3) - ((j_6899 as f64) * 0.24)))))) < 0.28))) { s_6906.clone() } else { l_6905.clone() }), (0.8 * (1.0 - ((0.5 * (j_6899 as f64)) / (H_6901 as f64)))));
                }
                i_6900 = i_6900 + 1;
            }
            j_6899 = j_6899 + 1;
        }
        i_3_10329 = (-5);;
        'l3: while (i_3_10329 < 6) {
            if (self.f_n1_949_0(((i_3_10329 as f64) + (self.g_t_6389.get() * 3.0)), 8) > 0.35) {
                self.f_vl_944_1(i64f(m::round((x_6904 + (i_3_10329 as f64)))), (49 - i64f(m::round((2.0 * self.f_n1_949_0(((i_3_10329 as f64) - (self.g_t_6389.get() * 3.0)), 5))))), 2, &l_6905, 0.7);
            }
            i_3_10329 = i_3_10329 + 1;
        }
    }

    fn f_land_975(&self) {
        let mut f_6834: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut o1_6835: f64 = f64::NAN;
        let mut o2_6836: f64 = f64::NAN;
        let mut f_2_10310: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        if !self.g_D1_6440.get().some() {
            self.g_D1_6440.set(self.f_growDunes_971(16, 11, 13, 3, &self.g_PK1_6442));;
            self.g_D2_6441.set(self.f_growDunes_971(23, 8, 21, 11, &self.g_PK2_6443));;
        }
        f_6834 = self.f_faces_974(0.7, 0.35);
        o1_6835 = (self.g_CX_6413.get() * 0.14);
        o2_6836 = (self.g_CX_6413.get() * 0.4);
        self.f_rect_941_0(0, 36, 128, 6, &self.f_mix_939(&f_6834.get(1), &f_6834.get(2), 0.3), f64::NAN);
        self.f_dunes_972(&self.g_D1_6440.get(), 16, 42, o1_6835, &f_6834);
        self.f_mirage_981();
        self.f_fennec_982(o2_6836);
        self.g_F2_6450.set({ let a_ = self.f_faces_974(0.35, 0.25); f_2_10310 = a_.clone(); a_ });;
        self.f_rect_941_0(0, 42, 128, 9, &self.f_mix_939(&f_2_10310.get(1), &f_2_10310.get(2), 0.3), f64::NAN);
        self.f_dunes_972(&self.g_D2_6441.get(), 23, 50, o2_6836, &f_2_10310);
        self.f_slides_978(o2_6836, &f_2_10310);
        self.f_smoke_976(o2_6836, &f_2_10310);
        self.f_devil_983();
    }

    fn f_mistSea_1061(&self, yb_7412: i64, h_7413: i64, y1_7414: i64, a_7415: f64, sd_7416: i64, f_7417: f64) {
        let mut x_7418: i64 = 0;
        let mut y_7419: i64 = 0;
        let mut T_7420: i64 = 0;
        let mut u_7421: f64 = f64::NAN;
        let mut v_7422: i64 = 0;
        let mut c_7423: Arr<f64> = <Arr<f64>>::u();
        let mut hi_7424: Arr<f64> = <Arr<f64>>::u();
        let mut k_7425: f64 = f64::NAN;
        if (a_7415 < 0.02) {
            return;
        }
        c_7423 = self.f_mix_939(&self.g_HZC_6397.get(), &self.g_SK_6393.r().get(2), 0.35);
        hi_7424 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * (1.0 - (self.g_U_6386.get() * 0.5))));
        x_7418 = 0;;
        'l1: while (x_7418 < 128) {
            u_7421 = ((x_7418 as f64) + (self.g_CX_6413.get() * f_7417));;
            T_7420 = i64f(m::round((((yb_7412 as f64) - ((h_7413 as f64) * ((self.f_n1_949_0(((u_7421 / 23.0) - (self.g_t_6389.get() * 0.12)), sd_7416) + (0.4 * self.f_n1_949_0(((u_7421 / 7.0) + (self.g_t_6389.get() * 0.2)), (sd_7416 + 2)))) - 0.5))) + ((1.0 - self.f_sm_948(a_7415)) * 14.0))));;
            y_7419 = T_7420;;
            'l2: while (y_7419 < y1_7414) {
                v_7422 = (y_7419 - T_7420);;
                k_7425 = (a_7415 * (if (v_7422 < 1) { 0.5 } else { (if (v_7422 < 3) { 0.72 } else { 0.84 }) }));;
                self.f_px_942_2(x_7418, y_7419, &(if (v_7422 < 2) { hi_7424.clone() } else { c_7423.clone() }), k_7425);
                y_7419 = y_7419 + 1;
            }
            x_7418 = x_7418 + 1;
        }
    }

    fn f_dustWall_1058(&self, a_7375: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7377: i64 = 0;
        let mut e_7378: f64 = f64::NAN;
        let mut v_7379: f64 = f64::NAN;
        let mut p_7380: i64 = 0;
        let mut c_7381: Arr<f64> = <Arr<f64>>::u();
        let mut b_7382: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s1_7383: i64 = 0;
        let mut s2_7384: i64 = 0;
        let mut edge_7385: f64 = f64::NAN;
        let mut i_7386: i64 = 0;
        let mut r1_7387: i64 = 0;
        let mut r2_7388: i64 = 0;
        let mut X_7389: i64 = 0;
        if (a_7375 < 0.01) {
            return;
        }
        if !self.g_NM_6536.get().some() {
            self.f_growNoise_1055();
        }
        b_7382 = Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![108.0, 60.0, 80.0]), 0.1), self.g_SK_6393.r().get(0), self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.3), self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.62), self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.3)]);
        s1_7383 = i64f(m::floor((self.g_S_6388.r().d[14].get() * 5.0)));
        s2_7384 = i64f(m::floor((self.g_S_6388.r().d[14].get() * 9.0)));
        edge_7385 = self.f_lerp_937_1(200, 22, self.f_sm_948(a_7375));
        y_7377 = 0;;
        'l1: while (y_7377 < 50) {
            r1_7387 = (y_7377 * 256);;
            r2_7388 = ((i32i((y_7377 + 23)) & i32i(63)) * 256);;
            X_7389 = 0;; p_7380 = ((((y_7377 * 128) + 128) - 1) * 3);;
            'l2: while (X_7389 < 128) {
                'c2: {
                    v_7379 = ((self.g_NM_6536.r().get((r1_7387 + (i32i(((((i32i(X_7389) >> (1 & 31)) + y_7377) + (i32i(y_7377) >> (1 & 31))) + s1_7383)) & i32i(255)))) * 0.6) + (self.g_NM_6536.r().get((r2_7388 + (i32i((((i32i((X_7389 * 3)) >> (2 & 31)) - y_7377) + s2_7384)) & i32i(255)))) * 0.4));;
                    e_7378 = ((((X_7389 as f64) - edge_7385) - (if (y_7377 > 14) { (((y_7377 - 14) as f64) * 1.7) } else { (((y_7377 - 14) as f64) * 1.2) })) + ((v_7379 - 0.5) * 74.0));;
                    if (e_7378 < 0.0) {
                        break 'c2;
                    }
                    i_7386 = i64f(m::floor(((((v_7379 - 0.26) * 8.2) + (if (e_7378 < 5.0) { 1.4 } else { (if (e_7378 < 11.0) { 0.6 } else { 0.0 }) })) - ((y_7377 as f64) * 0.012))));;
                    c_7381 = b_7382.get((if (i_7386 < 0) { 0 } else { (if (i_7386 > 4) { 4 } else { i_7386 }) }));;
                    l_g_fb_5.set(p_7380, c_7381.get(0));;
                    l_g_fb_5.set((p_7380 + 1), c_7381.get(1));;
                    l_g_fb_5.set((p_7380 + 2), c_7381.get(2));;
                }
                X_7389 = X_7389 + 1; p_7380 = (p_7380 - 3);;
            }
            y_7377 = y_7377 + 1;
        }
    }

    fn f_mapOf_984(&self, w_6907: i64, h_6908: i64, f_6909: u16) -> R<S35> {
        let mut m_6910: R<S35> = <R<S35>>::u();
        m_6910 = R::new(S35 { w_: Cell::new((w_6907 as f64)), h_: Cell::new((h_6908 as f64)), d_: JC::new(Ta::<u8>::new(((w_6907 * h_6908) as f64))) });
        self.call4(f_6909, &({ let w_6907 = w_6907.clone(); let h_6908 = h_6908.clone(); let m_6910 = m_6910.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64, a2_: f64| -> f64 { { let mut x_6911: f64 = a0_; let mut y_6912: f64 = a1_; let mut v_6913: f64 = a2_;         let mut x_2_10330: i64 = 0;
        let mut y_2_10331: i64 = 0;
        x_2_10330 = i64f(m::round(x_6911));;
        y_2_10331 = i64f(m::round(y_6912));;
        if ((((x_2_10330 >= 0) && (x_2_10330 < w_6907)) && (y_2_10331 >= 0)) && (y_2_10331 < h_6908)) {
            m_6910.d_.r().set(((y_2_10331 * w_6907) + x_2_10330), v_6913);;
        }
        f64::NAN
 } }); FnV::of(r_) }), &({ let w_6907 = w_6907.clone(); let h_6908 = h_6908.clone(); let m_6910 = m_6910.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut x_6914: f64 = a0_; let mut y_6915: f64 = a1_;         return ((if ((((x_6914 >= 0.0) && (x_6914 < (w_6907 as f64))) && (y_6915 >= 0.0)) && (y_6915 < (h_6908 as f64))) { m_6910.d_.r().getif(((y_6915 * (w_6907 as f64)) + x_6914)) } else { 0 }) as f64);
 } }); FnV::of(r_) }));
        return m_6910.clone();
    }

    fn f_growPlaces_988(&self) {
        {  let t0 = self.f_mapOf_984(158, 37, 989); self.g_PM__6459.d[0].set(t0); };
        {  let t1 = self.f_mapOf_984(54, 34, 990); self.g_PM__6459.d[1].set(t1); };
        {  let t2 = self.f_mapOf_984(72, 27, 991); self.g_PM__6459.d[2].set(t2); };
        {  let t3 = self.f_mapOf_984(76, 30, 993); self.g_PM__6459.d[3].set(t3); };
        {  let t4 = self.f_mapOf_984(66, 35, 994); self.g_PM__6459.d[4].set(t4); };
    }

    fn f_stampM_996(&self, m_6973: &R<S35>, X_6974: f64, Y_6975: f64, col_6976: &Arr<Arr<f64>>, lean_6977: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6978: f64 = f64::NAN;
        let mut y_6979: i64 = 0;
        let mut v_6980: i64 = 0;
        let mut p_6981: f64 = f64::NAN;
        let mut q_6982: Arr<f64> = <Arr<f64>>::u();
        let mut o_6983: f64 = f64::NAN;
        let mut sx_6984: i64 = 0;
        o_6983 = m_6973.w_.get();
        y_6979 = 0;;
        'l1: while ((y_6979 as f64) < m_6973.h_.get()) {
            'c1: {
                if (((Y_6975 + (y_6979 as f64)) < 0.0) || ((Y_6975 + (y_6979 as f64)) > 50.0)) {
                    break 'c1;
                }
                sx_6984 = (if tr(lean_6977) { i64f(m::round((lean_6977 * m::pow((1.0 - ((y_6979 as f64) / m_6973.h_.get())), 1.6)))) } else { 0 });;
                x_6978 = m::max(0.0, ((-X_6974) - (sx_6984 as f64)));;
                'l2: while ((x_6978 < o_6983) && (((X_6974 + x_6978) + (sx_6984 as f64)) < 128.0)) {
                    'c2: {
                        v_6980 = m_6973.d_.r().getif((((y_6979 as f64) * o_6983) + x_6978));;
                        if !(v_6980 != 0) {
                            break 'c2;
                        }
                        q_6982 = col_6976.get(v_6980);;
                        p_6981 = ((((((Y_6975 + (y_6979 as f64)) * 128.0) + X_6974) + x_6978) + (sx_6984 as f64)) * 3.0);;
                        l_g_fb_5.setf(p_6981, q_6982.get(0));;
                        l_g_fb_5.setf((p_6981 + 1.0), q_6982.get(1));;
                        l_g_fb_5.setf((p_6981 + 2.0), q_6982.get(2));;
                    }
                    x_6978 = x_6978 + 1.0;
                }
            }
            y_6979 = y_6979 + 1;
        }
    }

    fn f_rect_941_2(&self, x_6567: f64, y_6568: i64, w_6569: i64, h_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571.clone();
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (i64f(m::floor(x_6567)) as f64);
        y0_6574 = (y_6568 as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571.get(0);
        g_6581 = c_6571.get(1);
        b_6582 = c_6571.get(2);
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_2(&self, x_6593: f64, y_6594: i64, h_6595: i64, c_6596: &Arr<f64>, a_6597: f64) {
        self.f_rect_941_2(x_6593, y_6594, 1, h_6595, &c_6596, a_6597);
    }

    fn f_plume_977_1(&self, x_6844: f64, y_6845: f64, i_6846: f64, a_6847: f64, c_6848: &Arr<f64>) {
        let mut j_6849: i64 = 0;
        let mut h_6850: f64 = f64::NAN;
        let mut n_6851: i64 = 0;
        let mut sp_6852: f64 = f64::NAN;
        n_6851 = i64f(m::round((10.0 + (22.0 * self.f_clamp_936_1(self.g_WD_6400.get(), 0.0, 1.0)))));
        sp_6852 = (5.0 + (12.0 * self.f_clamp_936_1(self.g_WD_6400.get(), 0.0, 1.2)));
        j_6849 = 0;;
        'l1: while (j_6849 < n_6851) {
            'c1: {
                h_6850 = ((0.6 + (((j_6849 as f64) * 0.09) * (0.5 + self.g_WD_6400.get()))) + ((2.2 * (self.f_n1_949_1((((j_6849 as f64) - (self.g_t_6389.get() * sp_6852)) / 4.4), i_6846) - 0.3)) * (0.5 + (0.5 * a_6847))));;
                if (h_6850 < 0.5) {
                    break 'c1;
                }
                self.f_vl_944_2((x_6844 + (j_6849 as f64)), i64f(m::round((((y_6845 - ((j_6849 as f64) * 0.1)) - (h_6850 * 0.6)) + (1.3 * self.f_n1_949_1((((j_6849 as f64) - (self.g_t_6389.get() * sp_6852)) / 7.0), (i_6846 + 4.0)))))), 1.max(i64f(m::round(h_6850))), &c_6848, ((a_6847 * 0.8) * (1.0 - ((j_6849 as f64) / (n_6851 as f64)))));
            }
            j_6849 = j_6849 + 1;
        }
    }

    fn f_toneSwap_997(&self, l_6985: &Arr<f64>, d_6986: &Arr<f64>) -> Arr<Arr<f64>> {
        return (if (self.g_N_6387.get() > 0.5) { Arr::<Arr<f64>>::of(vec![self.f_mix_939(&d_6986, &l_6985, 0.25), self.f_mix_939(&l_6985, &d_6986, 0.15)]) } else { Arr::<Arr<f64>>::of(vec![l_6985.clone(), d_6986.clone()]) });
    }

    fn f_place_1001(&self, k_6996: Sym, X_6997: f64, id_6998: f64) {
        let X_6997 = Cell::new(X_6997);
        let mut m_6999: R<S35> = <R<S35>>::u();
        let mut Y_7000: f64 = f64::NAN;
        let mut c_7001: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_7002: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_7003: f64 = f64::NAN;
        let mut sn_7004: f64 = f64::NAN;
        let mut wh_7005: Arr<f64> = <Arr<f64>>::u();
        let mut i_7006: i64 = 0;
        let mut x_7007: i64 = 0;
        let mut y_7008: i64 = 0;
        let mut z_7009: f64 = f64::NAN;
        let mut q_2_10370: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_3_10371: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_4_10372: f64 = f64::NAN;
        let mut q_5_10373: f64 = f64::NAN;
        let mut q_6_10374: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_2_10375: i64 = 0;
        let mut i_3_10376: i64 = 0;
        let mut i_4_10377: i64 = 0;
        let mut y_3_10380: f64 = f64::NAN;
        if !(self.g_PM__6459.d[0].get()).some() {
            self.f_growPlaces_988();
        }
        m_6999 = self.g_PM__6459.dg(k_6996);
        u_7003 = (self.g_U_6386.get() * self.g_SUN_6398.get());
        sn_7004 = self.f_sm_948(self.g_cv_6405.get());
        wh_7005 = self.f_A_956(&Arr::of(vec![251.0, 252.0, 255.0]), 0.2);
        z_7009 = 0.25;
        Y_7000 = ((49.0 - m_6999.h_.get()) + 1.0);;
        X_6997.set((X_6997.get() - ((i32f(m_6999.w_.get()) >> (1 & 31)) as f64)));;
        if (k_6996 == Sym(160)) {
            q_7002 = self.f_faces_974(z_7009, 0.25);;
            self.f_stampM_996(&m_6999, X_6997.get(), Y_7000, &Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), q_7002.get(1), self.f_mix_939(&q_7002.get(1), &q_7002.get(2), 0.35), q_7002.get(2), q_7002.get(3), <Arr<f64>>::u(), q_7002.get(4)]), 0.0);
            if (self.g_DRY_6414.get() > 0.3) {
                self.f_plume_977_1((X_6997.get() + 79.0), (Y_7000 + 1.0), (40.0 + id_6998), (self.f_clamp_936_0((0.25 + ((self.g_WD_6400.get() - 0.1) * 1.3)), 0, 1) * self.g_DRY_6414.get()), &self.f_mix_939(&q_7002.get(3), &self.g_SK_6393.r().get(2), 0.4));
            }
            if (((self.g_S_6388.r().sl_.r().k_.get() == -2.0) && same(self.g_S_6388.r().sl_.r().id_.get(), id_6998)) && (self.g_S_6388.r().sl_.r().age_.get() < 11.0)) {
                self.f_tongue_980(self.g_S_6388.r().sl_.r().age_.get(), (X_6997.get() + 78.0), Y_7000, 1, 35, &q_7002, &{ let X_6997 = &X_6997; let m_6999 = m_6999.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> bool> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> bool { { let mut xx_7010: f64 = a0_; let mut yy_7011: f64 = a1_;         xx_7010 = (xx_7010 - X_6997.get());;
        return (((xx_7010 >= 0.0) && (xx_7010 < m_6999.w_.get())) && (m_6999.d_.r().getif(((yy_7011 * m_6999.w_.get()) + xx_7010)) == 3));
 } }); FnV::of(r_) }, 2.0);
            }
            return;
        }
        if (k_6996 == Sym(162)) {
            c_7001 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![248.0, 176.0, 156.0]), z_7009), self.f_A_956(&Arr::of(vec![224.0, 140.0, 140.0]), z_7009), self.f_A_956(&Arr::of(vec![184.0, 108.0, 132.0]), z_7009), self.f_A_956(&Arr::of(vec![255.0, 208.0, 176.0]), z_7009), <Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![208.0, 124.0, 132.0]), z_7009)]);;
        }
        if (k_6996 == Sym(163)) {
            c_7001 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![255.0, 196.0, 152.0]), z_7009), self.f_A_956(&Arr::of(vec![236.0, 156.0, 140.0]), z_7009), self.f_A_956(&Arr::of(vec![184.0, 112.0, 136.0]), z_7009), self.f_A_956(&Arr::of(vec![255.0, 220.0, 180.0]), z_7009), <Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![216.0, 136.0, 140.0]), z_7009)]);;
        }
        if (k_6996 == Sym(164)) {
            c_7001 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![255.0, 224.0, 180.0]), z_7009), self.f_A_956(&Arr::of(vec![240.0, 192.0, 156.0]), z_7009), self.f_A_956(&Arr::of(vec![200.0, 148.0, 140.0]), z_7009), self.f_A_956(&Arr::of(vec![255.0, 236.0, 200.0]), z_7009), self.f_A_956(&Arr::of(vec![140.0, 96.0, 120.0]), z_7009), self.f_A_956(&Arr::of(vec![220.0, 168.0, 144.0]), z_7009)]);;
        }
        if (k_6996 == Sym(165)) {
            c_7001 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), self.f_A_956(&Arr::of(vec![255.0, 228.0, 104.0]), z_7009), self.f_A_956(&Arr::of(vec![244.0, 188.0, 72.0]), z_7009), self.f_A_956(&Arr::of(vec![208.0, 144.0, 60.0]), z_7009), self.f_A_956(&Arr::of(vec![216.0, 192.0, 184.0]), z_7009)]);;
            q_2_10370 = self.f_toneSwap_997(&c_7001.get(7), &c_7001.get(9));;
            c_7001.set(7, q_2_10370.get(0));;
            c_7001.set(9, q_2_10370.get(1));;
            if (sn_7004 > 0.0) {
                {  let t0 = self.f_mix_939(&c_7001.get(7), &wh_7005, (sn_7004 * 0.9)); c_7001.set(7, t0); };
                {  let t1 = self.f_mix_939(&c_7001.get(8), &wh_7005, (sn_7004 * 0.25)); c_7001.set(8, t1); };
            }
        } else {
            q_3_10371 = self.f_toneSwap_997(&c_7001.get(1), &c_7001.get(3));;
            c_7001.set(1, q_3_10371.get(0));;
            c_7001.set(3, q_3_10371.get(1));;
            if (sn_7004 > 0.0) {
                {  let t2 = self.f_mix_939(&c_7001.get(4), &wh_7005, sn_7004); c_7001.set(4, t2); };
                {  let t3 = self.f_mix_939(&c_7001.get(1), &wh_7005, (sn_7004 * 0.25)); c_7001.set(1, t3); };
            }
        }
        i_7006 = (if (k_6996 == Sym(165)) { 7 } else { 1 });;
        if (u_7003 > 0.05) {
            { let t4 = i_7006; let t5 = self.f_mix_939(&c_7001.get(i_7006), &self.g_SK_6393.r().get(2), (0.4 * u_7003)); c_7001.set(t4, t5); };
            { let t6 = (i_7006 + 2); let t7 = self.f_mix_939(&c_7001.get((i_7006 + 2)), &self.g_SK_6393.r().get(0), (0.25 * u_7003)); c_7001.set(t6, t7); };
        }
        q_4_10372 = m::max(self.g_wet_6408.get(), self.g_slu_6406.get());;
        if ((q_4_10372 > 0.05) && (k_6996 != Sym(165))) {
            i_2_10375 = 1;;
            'l1: while (i_2_10375 < 7) {
                if c_7001.get(i_2_10375).some() {
                    { let t8 = i_2_10375; let t9 = self.f_scl_940(&c_7001.get(i_2_10375), (1.0 - (0.13 * q_4_10372))); c_7001.set(t8, t9); };
                }
                i_2_10375 = i_2_10375 + 1;
            }
        }
        self.f_stampM_996(&m_6999, X_6997.get(), Y_7000, &c_7001, (if (k_6996 == Sym(165)) { ((self.g_WD_6400.get() * 2.4) * (0.7 + (0.3 * m::sin((self.g_t_6389.get() * 2.1))))) } else { 0.0 }));
        if ((sn_7004 > 0.4) && (k_6996 != Sym(165))) {
            x_7007 = 0;;
            'l2: while ((x_7007 as f64) < m_6999.w_.get()) {
                y_7008 = 0;;
                'l3: while ((y_7008 as f64) < m_6999.h_.get()) {
                    if (m_6999.d_.r().getif((((y_7008 as f64) * m_6999.w_.get()) + (x_7007 as f64))) != 0) {
                        if (m_6999.d_.r().getif((((y_7008 as f64) * m_6999.w_.get()) + (x_7007 as f64))) == 4) {
                            self.f_px_942_3((X_6997.get() + (x_7007 as f64)), ((Y_7000 + (y_7008 as f64)) - 1.0), &wh_7005, sn_7004);
                        }
                        break 'l3;
                    }
                    y_7008 = y_7008 + 1;
                }
                x_7007 = x_7007 + 1;
            }
        }
        if (((k_6996 == Sym(165)) && (self.g_WD_6400.get() > 0.08)) && (self.g_cv_6405.get() < 0.4)) {
            i_3_10376 = 0;;
            'l4: while ((i_3_10376 as f64) < (5.0 + (9.0 * self.g_WD_6400.get()))) {
                q_5_10373 = self.f_wrap_951_1(((self.g_t_6389.get() * (0.12 + (0.2 * self.g_WD_6400.get()))) + self.f_hsh_938_0(((i_3_10376 as f64) * 3.3))), 1);;
                self.f_px_942_3((((X_6997.get() + 6.0) + (self.f_hsh_938_1((i_3_10376 * 7)) * 50.0)) + (q_5_10373 * (12.0 + (60.0 * self.g_WD_6400.get())))), ((((Y_7000 + 6.0) + (self.f_hsh_938_1((i_3_10376 * 5)) * 12.0)) + (q_5_10373 * 24.0)) + (1.5 * m::sin(((q_5_10373 * 17.0) + (i_3_10376 as f64))))), &(if ((i_3_10376 % 3) != 0) { c_7001.get(7) } else { c_7001.get(8) }), f64::NAN);
                i_3_10376 = i_3_10376 + 1;
            }
        }
        if ((self.g_pr_6392.r().d[1].get() > 0.1) && (k_6996 != Sym(165))) {
            q_6_10374 = ({ let t10: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![[13.0, 6.0, 0.0], [27.0, 13.0, 20.0], [46.0, 13.0, 0.0]]); let t11: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![[10.0, 13.0, 0.0], [22.0, 13.0, 0.0], [51.0, 17.0, 0.0]]); let t12: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![[6.0, 8.0, 0.0], [28.0, 9.0, 0.0], [62.0, 15.0, 0.0]]); R::new(S37 { d: [JC::new(t10), JC::new(t11), JC::new(t12)], x: Default::default() }) }).dg(k_6996);;
            i_4_10377 = 0;;
            'l5: while (i_4_10377 < 3) {
                y_3_10380 = q_6_10374.at(i_4_10377)[1];;
                'l6: while (y_3_10380 < (if tr(q_6_10374.at(i_4_10377)[2]) { 33.0 } else { m_6999.h_.get() })) {
                    if (self.f_wrap_951_1(((y_3_10380 - (i64f(m::floor((self.g_t_6389.get() * 26.0))) as f64)) + ((i_4_10377 * 3) as f64)), 7) < 5.0) {
                        self.f_px_942_3(((X_6997.get() + q_6_10374.at(i_4_10377)[0]) + ((if ((i_4_10377 == 0) && (k_6996 == Sym(162))) { (-(i64f(m::round(((y_3_10380 - 6.0) * 0.2))))) } else { 0 }) as f64)), (Y_7000 + y_3_10380), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), (0.85 * self.g_pr_6392.r().d[1].get()));
                        if tr((y_3_10380 % 3.0)) {
                            self.f_px_942_3(((X_6997.get() + q_6_10374.at(i_4_10377)[0]) + 1.0), (Y_7000 + y_3_10380), &self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), (0.6 * self.g_pr_6392.r().d[1].get()));
                        }
                    }
                    y_3_10380 = y_3_10380 + 1.0;
                }
                i_4_10377 = i_4_10377 + 1;
            }
        }
    }

    fn f_growGround_1004(&self) -> Ta<u8> {
        let mut m_7023: Ta<u8> = <Ta<u8>>::u();
        let mut i_7024: i64 = 0;
        let mut j_7025: i64 = 0;
        let mut x_7026: i64 = 0;
        let mut y_7027: i64 = 0;
        let mut L_7028: i64 = 0;
        let mut i_2_10390: i64 = 0;
        let mut y_3_10392: i64 = 0;
        let mut x_3_10394: i64 = 0;
        m_7023 = Ta::<u8>::new(((512 * 16) as f64));
        i_7024 = 0;;
        'l1: while (i_7024 < 92) {
            y_7027 = (1 + i64f(m::floor((self.f_hsh_938_0(((i_7024 as f64) * 3.3)) * 15.0))));;
            x_7026 = i64f(m::floor((self.f_hsh_938_0(((i_7024 as f64) * 7.7)) * 512.0)));;
            L_7028 = (6 + i64f(m::floor((self.f_hsh_938_0(((i_7024 as f64) * 5.1)) * ((6 + y_7027) as f64)))));;
            j_7025 = 0;;
            'l2: while (j_7025 < L_7028) {
                m_7023.seti(((y_7027 * 512) + ((x_7026 + j_7025) % 512)), 1);;
                if ((y_7027 < 15) && (j_7025 > 1)) {
                    m_7023.seti((((y_7027 + 1) * 512) + ((x_7026 + j_7025) % 512)), 2);;
                }
                j_7025 = j_7025 + 1;
            }
            i_7024 = i_7024 + 1;
        }
        i_2_10390 = 0;;
        'l3: while (i_2_10390 < 44) {
            y_3_10392 = (2 + i64f(m::floor((self.f_hsh_938_0((((i_2_10390 as f64) * 9.3) + 2.0)) * 13.0))));;
            x_3_10394 = i64f(m::floor((self.f_hsh_938_0(((i_2_10390 as f64) * 11.7)) * 512.0)));;
            m_7023.seti(((y_3_10392 * 512) + x_3_10394), 3);;
            m_7023.seti(((y_3_10392 * 512) + ((x_3_10394 + 1) % 512)), 4);;
            i_2_10390 = i_2_10390 + 1;
        }
        return m_7023.clone();
    }

    fn f_rf_1005(&self, y_7029: i64) -> f64 {
        return (0.76 + (((y_7029 - 48) as f64) * 0.03));
    }

    fn f_bedX_1006(&self, e_7030: f64, y_7031: i64) -> f64 {
        return ((e_7030 + (((56 - y_7031) as f64) * 0.5)) + (3.0 * (self.f_n1_949_0(((y_7031 as f64) / 2.2), 5) - 0.5)));
    }

    fn f_rect_941_3(&self, x_6567: i64, y_6568: f64, w_6569: f64, h_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571.clone();
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (x_6567 as f64);
        y0_6574 = (i64f(m::floor(y_6568)) as f64);
        x1_6575 = (x0_6573 + (i64f(m::ceil(w_6569)) as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571.get(0);
        g_6581 = c_6571.get(1);
        b_6582 = c_6571.get(2);
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_1(&self, x_6588: i64, y_6589: f64, w_6590: f64, c_6591: &Arr<f64>, a_6592: f64) {
        self.f_rect_941_3(x_6588, y_6589, w_6590, 1, &c_6591, a_6592);
    }

    fn f_prints_1009(&self, s_7052: &Arr<f64>) {
        let mut i_7053: i64 = 0;
        let mut e_7054: R<S15> = <R<S15>>::u();
        let mut x_7055: i64 = 0;
        let mut d_7056: Arr<f64> = <Arr<f64>>::u();
        let mut a_7057: f64 = f64::NAN;
        d_7056 = self.f_mix_939(&s_7052, &self.f_sandc_973(2, 0.0, f64::NAN), 0.6);
        i_7053 = 0;;
        'l1: while (i_7053 < self.g_S_6388.r().fp_.r().len()) {
            'c1: {
                e_7054 = self.g_S_6388.r().fp_.r().get(i_7053);;
                x_7055 = i64f(m::round((e_7054.x_.get() - self.g_CX_6413.get())));;
                if ((x_7055 < (-4)) || (x_7055 > 128)) {
                    break 'c1;
                }
                a_7057 = (self.f_clamp_936_0(((e_7054.l_.get() - e_7054.a_.get()) / 4.0), 0, 1) * (1.0 - (0.8 * self.g_fld_6407.get())));;
                self.f_hl_943_1(x_7055, e_7054.y_.get(), e_7054.w_.get(), &d_7056, (a_7057 * 0.9));
                if ((self.g_cv_6405.get() > 0.5) && (e_7054.w_.get() > 1.0)) {
                    self.f_hl_943_1(x_7055, (e_7054.y_.get() + 1.0), e_7054.w_.get(), &self.f_mix_939(&d_7056, &Arr::of(vec![255.0, 255.0, 255.0]), 0.7), (a_7057 * 0.8));
                }
            }
            i_7053 = i_7053 + 1;
        }
    }

    fn f_pool_1011_0(&self, i_7074: i64) -> [f64; 3] {
        let mut x_7075: f64 = f64::NAN;
        x_7075 = (self.f_wrap_951_1(((((i_7074 * 47) as f64) + (self.f_hsh_938_1(i_7074) * 20.0)) - (self.g_CX_6413.get() * 1.05)), 188) - 30.0);
        return [(i64f(m::round(x_7075)) as f64), vg(&([51.0, 59.0, 61.0, 60.0]), (i_7074 % 4)), ((15 + i64f(m::round((self.f_hsh_938_1((i_7074 * 3)) * 12.0)))) as f64)];
    }

    fn f_rect_941_4(&self, x_6567: f64, y_6568: f64, w_6569: i64, h_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571.clone();
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (i64f(m::floor(x_6567)) as f64);
        y0_6574 = (i64f(m::floor(y_6568)) as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571.get(0);
        g_6581 = c_6571.get(1);
        b_6582 = c_6571.get(2);
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_2(&self, x_6588: f64, y_6589: f64, w_6590: i64, c_6591: &Arr<f64>, a_6592: f64) {
        self.f_rect_941_4(x_6588, y_6589, w_6590, 1, &c_6591, a_6592);
    }

    fn f_slush_1013(&self) {
        let mut i_7083: i64 = 0;
        let mut p_7084: i64 = 0;
        let mut w_7085: i64 = 0;
        let mut k_7086: f64 = f64::NAN;
        let mut x_7087: i64 = 0;
        let mut c_7088: Arr<f64> = <Arr<f64>>::u();
        let mut ic_7089: Arr<f64> = <Arr<f64>>::u();
        let mut g_7090: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10433: i64 = 0;
        let mut w_3_10436: i64 = 0;
        let mut p_3_10438: [f64; 3] = <[f64; 3]>::u();
        k_7086 = self.f_sm_948(self.g_slu_6406.get());
        c_7088 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.3), &self.f_A_956(&Arr::of(vec![112.0, 136.0, 168.0]), f64::NAN), 0.4);
        ic_7089 = self.f_A_956(&Arr::of(vec![244.0, 248.0, 255.0]), f64::NAN);
        g_7090 = self.f_A_956(&Arr::of(vec![216.0, 220.0, 232.0]), f64::NAN);
        i_7083 = 0;;
        'l1: while (i_7083 < 12) {
            'c1: {
                x_7087 = i64f(m::round((self.f_wrap_951_1(((((i_7083 * 31) as f64) + (self.f_hsh_938_1((i_7083 * 9)) * 18.0)) - (self.g_CX_6413.get() * 1.05)), 188) - 30.0)));;
                w_7085 = i64f(m::round(((9.0 + (self.f_hsh_938_1((i_7083 * 4)) * 16.0)) * k_7086)));;
                if (w_7085 < 3) {
                    break 'c1;
                }
                p_7084 = (50 + ((i_7083 * 5) % 13));;
                self.f_hl_943_0(x_7087, p_7084, w_7085, &g_7090, f64::NAN);
                self.f_hl_943_0((x_7087 + 2), (p_7084 + 1), (w_7085 - 3), &g_7090, f64::NAN);
                self.f_hl_943_0((x_7087 + 1), p_7084, 1.max((w_7085 - 6)), &ic_7089, f64::NAN);
            }
            i_7083 = i_7083 + 1;
        }
        i_2_10433 = 0;;
        'l2: while (i_2_10433 < 4) {
            'c2: {
                p_3_10438 = self.f_pool_1011_0(i_2_10433);;
                w_3_10436 = i64f(m::round(((p_3_10438[2] * 0.9) * k_7086)));;
                if (w_3_10436 < 5) {
                    break 'c2;
                }
                self.f_hl_943_2(((p_3_10438[0] - ((i32i(w_3_10436) >> (1 & 31)) as f64)) - 1.0), (p_3_10438[1] - 1.0), w_3_10436, &ic_7089, f64::NAN);
                self.f_hl_943_2(((p_3_10438[0] - ((i32i(w_3_10436) >> (1 & 31)) as f64)) + 1.0), (p_3_10438[1] - 1.0), (w_3_10436 - 5), &c_7088, f64::NAN);
                self.f_hl_943_2(((p_3_10438[0] - ((i32i(w_3_10436) >> (1 & 31)) as f64)) - 1.0), p_3_10438[1], (w_3_10436 + 2), &ic_7089, f64::NAN);
                self.f_hl_943_2((p_3_10438[0] - ((i32i(w_3_10436) >> (1 & 31)) as f64)), p_3_10438[1], w_3_10436, &c_7088, f64::NAN);
                self.f_hl_943_2(((p_3_10438[0] - ((i32i(w_3_10436) >> (1 & 31)) as f64)) + 2.0), (p_3_10438[1] + 1.0), (w_3_10436 - 3), &ic_7089, f64::NAN);
            }
            i_2_10433 = i_2_10433 + 1;
        }
    }

    fn f_rect_941_5(&self, x_6567: i64, y_6568: f64, w_6569: i64, h_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571.clone();
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (x_6567 as f64);
        y0_6574 = (i64f(m::floor(y_6568)) as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571.get(0);
        g_6581 = c_6571.get(1);
        b_6582 = c_6571.get(2);
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_3(&self, x_6588: i64, y_6589: f64, w_6590: i64, c_6591: &Arr<f64>, a_6592: f64) {
        self.f_rect_941_5(x_6588, y_6589, w_6590, 1, &c_6591, a_6592);
    }

    fn f_puddles_1012(&self) {
        let mut i_7076: i64 = 0;
        let mut p_7077: [f64; 3] = <[f64; 3]>::u();
        let mut r_7078: i64 = 0;
        let mut w_7079: i64 = 0;
        let mut c_7080: Arr<f64> = <Arr<f64>>::u();
        let mut k_7081: f64 = f64::NAN;
        let mut q_7082: f64 = f64::NAN;
        c_7080 = self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.4);
        k_7081 = self.f_sm_948(self.g_wet_6408.get());
        i_7076 = 0;;
        'l1: while (i_7076 < 4) {
            'c1: {
                p_7077 = self.f_pool_1011_0(i_7076);;
                w_7079 = i64f(m::round(((p_7077[2] * k_7081) * (1.0 - self.g_fld_6407.get()))));;
                if (w_7079 < 4) {
                    break 'c1;
                }
                self.f_hl_943_2(((p_7077[0] - ((i32i(w_7079) >> (1 & 31)) as f64)) + 2.0), (p_7077[1] - 1.0), (w_7079 - 5), &c_7080, f64::NAN);
                self.f_hl_943_2((p_7077[0] - ((i32i(w_7079) >> (1 & 31)) as f64)), p_7077[1], w_7079, &c_7080, f64::NAN);
                self.f_hl_943_2(((p_7077[0] - ((i32i(w_7079) >> (1 & 31)) as f64)) + 3.0), (p_7077[1] + 1.0), (w_7079 - 4), &self.f_mix_939(&c_7080, &self.g_SK_6393.r().get(2), 0.5), f64::NAN);
                if ((self.g_pr_6392.r().d[2].get() + self.g_pr_6392.r().d[1].get()) > 0.2) {
                    r_7078 = 0;;
                    'l2: while (r_7078 < 2) {
                        q_7082 = self.f_wrap_951_1((((self.g_t_6389.get() * 1.1) + ((i_7076 as f64) * 0.4)) + ((r_7078 as f64) * 0.5)), 1);
                        self.f_hl_943_3(i64f(m::round((((p_7077[0] - ((w_7079 as f64) * 0.3)) + (((r_7078 * w_7079) as f64) * 0.5)) - (q_7082 * 2.0)))), p_7077[1], (1 + i64f(m::round((q_7082 * 4.0)))), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), (1.0 - q_7082));
                        r_7078 = r_7078 + 1;
                    }
                }
            }
            i_7076 = i_7076 + 1;
        }
    }

    fn f_track_1007(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7032: i64 = 0;
        let mut y_7033: i64 = 0;
        let mut v_7034: i64 = 0;
        let mut p_7035: i64 = 0;
        let mut q_7036: i64 = 0;
        let mut o_7037: f64 = f64::NAN;
        let mut a_7038: Arr<f64> = <Arr<f64>>::u();
        let mut b_7039: Arr<f64> = <Arr<f64>>::u();
        let mut l_7040: Arr<f64> = <Arr<f64>>::u();
        let mut s_7041: Arr<f64> = <Arr<f64>>::u();
        let mut st_7042: Arr<f64> = <Arr<f64>>::u();
        let mut st2_7043: Arr<f64> = <Arr<f64>>::u();
        let mut u_7044: f64 = f64::NAN;
        let mut c_7045: Arr<f64> = <Arr<f64>>::u();
        let mut x0_7046: i64 = 0;
        let mut x1_7047: i64 = 0;
        let mut g_7048: Arr<f64> = <Arr<f64>>::u();
        let mut gd_7049: Arr<f64> = <Arr<f64>>::u();
        let mut T_7050: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut v_2_10405: Arr<f64> = <Arr<f64>>::u();
        if !self.g_GM_6476.get().some() {
            self.g_GM_6476.set(self.f_growGround_1004());;
        }
        a_7038 = self.f_sandc_973(1, 0.1, f64::NAN);
        b_7039 = self.f_sandc_973(0, 0.0, f64::NAN);
        l_7040 = self.f_sandc_973(3, 0.0, f64::NAN);
        s_7041 = self.f_mix_939(&b_7039, &self.f_sandc_973(2, 0.0, f64::NAN), 0.42);
        st_7042 = self.f_A_956(&Arr::of(vec![184.0, 156.0, 172.0]), f64::NAN);
        st2_7043 = self.f_A_956(&Arr::of(vec![232.0, 216.0, 220.0]), f64::NAN);
        u_7044 = (self.g_U_6386.get() * self.g_SUN_6398.get());
        g_7048 = self.f_mix_939(&b_7039, &self.f_A_956(&Arr::of(vec![212.0, 200.0, 216.0]), f64::NAN), 0.6);
        gd_7049 = self.f_mix_939(&b_7039, &self.f_A_956(&Arr::of(vec![168.0, 152.0, 180.0]), f64::NAN), 0.6);
        if (u_7044 > 0.05) {
            a_7038 = self.f_mix_939(&a_7038, &self.g_SK_6393.r().get(2), (0.12 * u_7044));;
            l_7040 = self.f_mix_939(&l_7040, &self.g_SK_6393.r().get(2), (0.5 * u_7044));;
        }
        if (self.g_cv_6405.get() > 0.4) {
            st_7042 = self.f_mix_939(&st_7042, &s_7041, self.g_cv_6405.get());;
            st2_7043 = self.f_mix_939(&st2_7043, &l_7040, self.g_cv_6405.get());;
        }
        y_7033 = (48 - 1);;
        'l1: while (y_7033 < 64) {
            q_7036 = (y_7033 - 48);;
            c_7045 = self.f_mix_939(&a_7038, &b_7039, self.f_clamp_936_1(((q_7036 as f64) / 9.0), 0.0, 1.0));;
            T_7050 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), l_7040.clone(), self.f_mix_939(&c_7045, &s_7041, 0.6), st_7042.clone(), st2_7043.clone()]);;
            o_7037 = self.f_wrap_951_0(i64f(m::floor((self.g_CX_6413.get() * self.f_rf_1005(48.max(y_7033))))), 512);;
            x0_7046 = i64f(m::round(self.f_bedX_1006(self.g_BED0_6411.get(), y_7033)));;
            x1_7047 = i64f(m::round(self.f_bedX_1006(self.g_BED1_6412.get(), y_7033)));;
            p_7035 = ((y_7033 * 128) * 3);;
            x_7032 = 0;;
            'l2: while (x_7032 < 128) {
                'c2: {
                    if ((y_7033 == (48 - 1)) && (self.f_n1_949_0((((x_7032 as f64) + o_7037) / 13.0), 4) < 0.5)) {
                        break 'c2;
                    }
                    v_7034 = (if (q_7036 < 0) { 0 } else { self.g_GM_6476.r().geti(((q_7036 * 512) + (i32f(((x_7032 as f64) + o_7037)) & i32i(511)))) });;
                    if ((x_7032 >= x0_7046) && (x_7032 < x1_7047)) {
                        v_2_10405 = (if (v_7034 == 1) { st2_7043.clone() } else { (if (v_7034 == 2) { gd_7049.clone() } else { (if (v_7034 > 2) { T_7050.get(v_7034) } else { (if (x_7032 < (x0_7046 + 3)) { gd_7049.clone() } else { (if (x_7032 > (x1_7047 - 3)) { st2_7043.clone() } else { g_7048.clone() }) }) }) }) });;
                        if (self.g_cv_6405.get() > 0.3) {
                            v_2_10405 = self.f_mix_939(&v_2_10405, &l_7040, (self.g_cv_6405.get() * 0.7));;
                        }
                    } else {
                        v_2_10405 = (if (v_7034 != 0) { T_7050.get(v_7034) } else { c_7045.clone() });;
                    }
                    l_g_fb_5.set(p_7035, v_2_10405.get(0));;
                    l_g_fb_5.set((p_7035 + 1), v_2_10405.get(1));;
                    l_g_fb_5.set((p_7035 + 2), v_2_10405.get(2));;
                }
                x_7032 = x_7032 + 1; p_7035 = (p_7035 + 3);;
            }
            y_7033 = y_7033 + 1;
        }
        self.f_prints_1009(&s_7041);
        if (self.g_slu_6406.get() > 0.03) {
            self.f_slush_1013();
        }
        if ((self.g_wet_6408.get() > 0.05) && (self.g_fld_6407.get() < 0.9)) {
            self.f_puddles_1012();
        }
    }

    fn f_lerp_937_3(&self, a_6558: f64, b_6559: f64, t_6560: i64) -> f64 {
        return (a_6558 + ((b_6559 - a_6558) * (t_6560 as f64)));
    }

    fn f_n1_949_2(&self, x_6632: i64, s_6633: i64) -> f64 {
        let mut i_6634: i64 = 0;
        let mut f_6635: i64 = 0;
        let mut f_2_10202: i64 = 0;
        i_6634 = x_6632;
        f_6635 = (x_6632 - i_6634);
        f_2_10202 = ((f_6635 * f_6635) * (3 - (2 * f_6635)));;
        return self.f_lerp_937_3(self.f_hsh_938_1((i_6634 + (s_6633 * 131))), self.f_hsh_938_1(((i_6634 + 1) + (s_6633 * 131))), f_2_10202);
    }

    fn f_hl_943_4(&self, x_6588: f64, y_6589: i64, w_6590: i64, c_6591: &Arr<f64>, a_6592: f64) {
        self.f_rect_941_2(x_6588, y_6589, w_6590, 1, &c_6591, a_6592);
    }

    fn f_line_946_0(&self, x0_6606: f64, y0_6607: i64, x1_6608: f64, y1_6609: i64, c_6610: &Arr<f64>, a_6611: f64) {
        let mut dx_6612: i64 = 0;
        let mut dy_6613: i64 = 0;
        let mut sx_6614: i64 = 0;
        let mut sy_6615: i64 = 0;
        let mut e_6616: i64 = 0;
        let mut n_6617: i64 = 0;
        let mut q_6618: i64 = 0;
        let mut x0_2_10187: i64 = 0;
        let mut y0_2_10188: i64 = 0;
        let mut x1_2_10189: i64 = 0;
        let mut y1_2_10190: i64 = 0;
        x0_2_10187 = i64f(m::round(x0_6606));;
        y0_2_10188 = y0_6607;;
        x1_2_10189 = i64f(m::round(x1_6608));;
        y1_2_10190 = y1_6609;;
        dx_6612 = (x1_2_10189 - x0_2_10187).abs();
        dy_6613 = (-((y1_2_10190 - y0_2_10188).abs()));
        sx_6614 = (if (x0_2_10187 < x1_2_10189) { 1 } else { (-1) });
        sy_6615 = (if (y0_2_10188 < y1_2_10190) { 1 } else { (-1) });
        e_6616 = (dx_6612 + dy_6613);
        n_6617 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_10187, y0_2_10188, &c_6610, a_6611);
            if (((x0_2_10187 == x1_2_10189) && (y0_2_10188 == y1_2_10190)) || ({ let o_ = n_6617; n_6617 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6618 = (2 * e_6616);;
            if (q_6618 >= dy_6613) {
                e_6616 = (e_6616 + dy_6613);;
                x0_2_10187 = (x0_2_10187 + sx_6614);;
            }
            if (q_6618 <= dx_6612) {
                e_6616 = (e_6616 + dx_6612);;
                y0_2_10188 = (y0_2_10188 + sy_6615);;
            }
        }
    }

    fn f_px_942_4(&self, x_6583: f64, y_6584: i64, c_6585: [f64; 3], a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585;
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = i64f(m::floor(x_6583));;
        y_2_10185 = y_6584;;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585[0]);;
            l_g_fb_5.set((p_6587 + 1), c_6585[1]);;
            l_g_fb_5.set((p_6587 + 2), c_6585[2]);;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585[0] - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585[1] - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585[2] - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_poolWater_1003(&self, k_7012: Sym, X_7013: f64) {
        let mut X_7013 = X_7013;
        let mut y_7014: i64 = 0;
        let mut w_7015: i64 = 0;
        let mut q_7016: f64 = f64::NAN;
        let mut ic_7017: f64 = f64::NAN;
        let mut c_7018: Arr<f64> = <Arr<f64>>::u();
        let mut h_7019: Arr<f64> = <Arr<f64>>::u();
        let mut b_7020: Arr<f64> = <Arr<f64>>::u();
        let mut i_7021: i64 = 0;
        let mut x_7022: f64 = f64::NAN;
        let mut y_2_10381: i64 = 0;
        let mut q_3_10383: f64 = f64::NAN;
        let mut x_3_10386: f64 = f64::NAN;
        let mut x_4_10387: f64 = f64::NAN;
        let mut i_2_10388: i64 = 0;
        let mut i_3_10389: i64 = 0;
        if (k_7012 != Sym(165)) {
            return;
        }
        ic_7017 = self.f_sm_948(self.g_cv_6405.get());
        c_7018 = self.f_mix_939(&self.f_mix_939(&self.f_A_956(&Arr::of(vec![72.0, 180.0, 216.0]), f64::NAN), &self.g_SK_6393.r().get(1), (0.3 + (0.3 * (self.g_U_6386.get() + self.g_N_6387.get())))), &self.f_A_956(&Arr::of(vec![220.0, 236.0, 252.0]), f64::NAN), (ic_7017 * 0.8));
        h_7019 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), &Arr::of(vec![255.0, 255.0, 255.0]), (ic_7017 * 0.5));
        b_7020 = self.f_mix_939(&self.f_sandc_973(2, 0.1, f64::NAN), &c_7018, 0.25);
        X_7013 = (X_7013 + 4.0);;
        y_7014 = 48;;
        'l1: while (y_7014 < 54) {
            q_7016 = (((y_7014 - 51) as f64) / 3.2);;
            w_7015 = i64f(m::round(((25.0 * m::sqrt(m::max(0.0, (1.0 - (q_7016 * q_7016))))) + (1.5 * self.f_n1_949_2(y_7014, 6)))));;
            x_7022 = ((X_7013 - (w_7015 as f64)) + (((y_7014 - 48) * 2) as f64));;
            self.f_hl_943_4((x_7022 - 1.0), y_7014, ((w_7015 * 2) + 3), &b_7020, f64::NAN);
            if (w_7015 > 2) {
                self.f_hl_943_4((x_7022 + 1.0), y_7014, ((w_7015 * 2) - 1), &c_7018, f64::NAN);
            }
            if (y_7014 < 51) {
                self.f_hl_943_4((x_7022 + 6.0), y_7014, w_7015, &self.f_mix_939(&c_7018, &self.f_A_956(&Arr::of(vec![224.0, 168.0, 72.0]), 0.2), (0.5 * (1.0 - (ic_7017 * 0.7)))), f64::NAN);
            }
            y_7014 = y_7014 + 1;
        }
        i_7021 = 0;;
        'l2: while (i_7021 < 5) {
            x_3_10386 = (((X_7013 - 15.0) + ((i_7021 * 8) as f64)) + ((if (ic_7017 > 0.5) { 0 } else { i64f(m::round((2.0 * m::sin(((self.g_t_6389.get() * 0.9) + ((i_7021 * 2) as f64)))))) }) as f64));;
            self.f_hl_943_4(x_3_10386, (49 + ((i_7021 * 3) % 5)), (3 + ((i_7021 % 3) * 2)), &h_7019, (0.5 + (if (ic_7017 > 0.5) { 0.0 } else { (0.35 * m::sin(((self.g_t_6389.get() * 1.6) + (i_7021 as f64)))) })));
            i_7021 = i_7021 + 1;
        }
        if ((self.g_pr_6392.r().d[2].get() + self.g_pr_6392.r().d[1].get()) > 0.2) {
            i_2_10388 = 0;;
            'l3: while (i_2_10388 < 5) {
                q_3_10383 = self.f_wrap_951_1(((self.g_t_6389.get() * 0.9) + ((i_2_10388 as f64) * 0.37)), 1);;
                self.f_hl_943_0(i64f(m::round((((X_7013 - 14.0) + ((i_2_10388 * 7) as f64)) - (q_3_10383 * 2.0)))), (49 + ((i_2_10388 * 2) % 5)), (1 + i64f(m::round((q_3_10383 * 4.0)))), &h_7019, (1.0 - q_3_10383));
                i_2_10388 = i_2_10388 + 1;
            }
        }
        i_3_10389 = 0;;
        'l4: while (i_3_10389 < 9) {
            x_4_10387 = ((X_7013 + 17.0) + (i_3_10389 as f64));;
            y_2_10381 = (4 + i64f(m::round((4.0 * self.f_hsh_938_0(((i_3_10389 as f64) * 3.1))))));;
            self.f_line_946_0(x_4_10387, 53, ((x_4_10387 + (i64f(m::round(((self.g_WD_6400.get() * 2.0) * (0.6 + (0.4 * m::sin(((self.g_t_6389.get() * 2.6) + ((i_3_10389 as f64) * 0.4)))))))) as f64)) + ((i32i(i_3_10389) & i32i(1)) as f64)), (53 - y_2_10381), &self.f_A_956(&(if ((i_3_10389 % 3) != 0) { Arr::of(vec![168.0, 184.0, 108.0]) } else { Arr::of(vec![232.0, 204.0, 120.0]) }), 0.1), f64::NAN);
            if (self.g_cv_6405.get() > 0.5) {
                self.f_px_942_4((x_4_10387 + ((i32i(i_3_10389) & i32i(1)) as f64)), (53 - y_2_10381), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_3_10389 = i_3_10389 + 1;
        }
    }

    fn f_floodC_1014(&self) -> Arr<Arr<f64>> {
        return Arr::<Arr<f64>>::of(vec![self.f_mix_939(&self.f_A_956(&Arr::of(vec![168.0, 208.0, 196.0]), f64::NAN), &self.g_SK_6393.r().get(1), 0.4), self.f_mix_939(&self.f_A_956(&Arr::of(vec![132.0, 180.0, 176.0]), f64::NAN), &self.g_SK_6393.r().get(0), 0.3), self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45)]);
    }

    fn f_line_946_1(&self, x0_6606: i64, y0_6607: i64, x1_6608: i64, y1_6609: i64, c_6610: &Arr<f64>, a_6611: f64) {
        let mut dx_6612: i64 = 0;
        let mut dy_6613: i64 = 0;
        let mut sx_6614: i64 = 0;
        let mut sy_6615: i64 = 0;
        let mut e_6616: i64 = 0;
        let mut n_6617: i64 = 0;
        let mut q_6618: i64 = 0;
        let mut x0_2_10187: i64 = 0;
        let mut y0_2_10188: i64 = 0;
        let mut x1_2_10189: i64 = 0;
        let mut y1_2_10190: i64 = 0;
        x0_2_10187 = x0_6606;;
        y0_2_10188 = y0_6607;;
        x1_2_10189 = x1_6608;;
        y1_2_10190 = y1_6609;;
        dx_6612 = (x1_2_10189 - x0_2_10187).abs();
        dy_6613 = (-((y1_2_10190 - y0_2_10188).abs()));
        sx_6614 = (if (x0_2_10187 < x1_2_10189) { 1 } else { (-1) });
        sy_6615 = (if (y0_2_10188 < y1_2_10190) { 1 } else { (-1) });
        e_6616 = (dx_6612 + dy_6613);
        n_6617 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_10187, y0_2_10188, &c_6610, a_6611);
            if (((x0_2_10187 == x1_2_10189) && (y0_2_10188 == y1_2_10190)) || ({ let o_ = n_6617; n_6617 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6618 = (2 * e_6616);;
            if (q_6618 >= dy_6613) {
                e_6616 = (e_6616 + dy_6613);;
                x0_2_10187 = (x0_2_10187 + sx_6614);;
            }
            if (q_6618 <= dx_6612) {
                e_6616 = (e_6616 + dx_6612);;
                y0_2_10188 = (y0_2_10188 + sy_6615);;
            }
        }
    }

    fn f_flood_1015(&self, front_7091: i64) {
        let mut y0_7092: i64 = 0;
        let mut y_7093: i64 = 0;
        let mut x_7094: i64 = 0;
        let mut x0_7095: i64 = 0;
        let mut x1_7096: i64 = 0;
        let mut c_7097: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7098: i64 = 0;
        let mut b_7099: i64 = 0;
        let mut i_7100: i64 = 0;
        let mut w_7101: i64 = 0;
        let mut q_7102: i64 = 0;
        let mut y_2_10439: i64 = 0;
        let mut y_3_10440: i64 = 0;
        let mut x_3_10445: i64 = 0;
        let mut q_3_10447: Arr<f64> = <Arr<f64>>::u();
        if (self.g_fld_6407.get() < 0.02) {
            return;
        }
        y0_7092 = i64f(m::round((64.0 - (14.5 * self.g_fld_6407.get()))));
        c_7097 = self.f_floodC_1014();
        a_7098 = (if (front_7091 != 0) { 54.max(y0_7092) } else { y0_7092 });
        b_7099 = (if (front_7091 != 0) { 64 } else { 54 });
        y_7093 = a_7098;;
        'l1: while (y_7093 < b_7099) {
            'c1: {
                x0_7095 = 0.max((i64f(m::round(self.f_bedX_1006(self.g_BED0_6411.get(), y_7093))) + 1));;
                x1_7096 = 128.min((i64f(m::round(self.f_bedX_1006(self.g_BED1_6412.get(), y_7093))) - 1));;
                if (x1_7096 <= x0_7095) {
                    break 'c1;
                }
                self.f_hl_943_0(x0_7095, y_7093, (x1_7096 - x0_7095), &self.f_mix_939(&c_7097.get(0), &c_7097.get(1), self.f_clamp_936_1((((y_7093 - 50) as f64) / 9.0), 0.0, 1.0)), f64::NAN);
                if (y_7093 == y0_7092) {
                    self.f_hl_943_0(x0_7095, y_7093, (x1_7096 - x0_7095), &c_7097.get(2), 0.7);
                }
            }
            y_7093 = y_7093 + 1;
        }
        i_7100 = 0;;
        'l2: while (i_7100 < 18) {
            'c2: {
                y_2_10439 = (51 + ((i_7100 * 5) % 13));;
                if (((y_2_10439 < y0_7092) || (y_2_10439 < a_7098)) || (y_2_10439 >= b_7099)) {
                    break 'c2;
                }
                w_7101 = (5 + i64f(m::floor((self.f_hsh_938_1((i_7100 * 3)) * (((4 + y_2_10439) - 48) as f64)))));;
                x_7094 = i64f(m::round((self.f_wrap_951_1((((self.f_hsh_938_1((i_7100 * 7)) * 170.0) - (self.g_t_6389.get() * (15.0 + (((y_2_10439 - 50) as f64) * 1.3)))) - self.g_CX_6413.get()), 170) - 25.0)));;
                q_7102 = i64f(m::round(m::sin(((self.g_t_6389.get() * 2.0) + (i_7100 as f64)))));;
                if (((x_7094 as f64) < (self.f_bedX_1006(self.g_BED0_6411.get(), y_2_10439) + 1.0)) || (((x_7094 + w_7101) as f64) > self.f_bedX_1006(self.g_BED1_6412.get(), y_2_10439))) {
                    break 'c2;
                }
                self.f_hl_943_0(x_7094, y_2_10439, w_7101, &(if ((i_7100 % 3) != 0) { self.f_mix_939(&c_7097.get(0), &c_7097.get(2), 0.6) } else { c_7097.get(2) }), f64::NAN);
                self.f_hl_943_0((x_7094 + 3), (y_2_10439 + 1), (w_7101 - 2), &self.f_mix_939(&c_7097.get(1), &self.f_C_1(&Arr::of(vec![60.0, 108.0, 128.0])), 0.25), f64::NAN);
                if (((i_7100 % 6) == 0) && (y_2_10439 < 62)) {
                    self.f_hl_943_0(((x_7094 + 1) + q_7102), (y_2_10439 - 1), (i32i(w_7101) >> (1 & 31)), &c_7097.get(2), f64::NAN);
                }
            }
            i_7100 = i_7100 + 1;
        }
        if !(front_7091 != 0) {
            return;
        }
        x_3_10445 = i64f(m::round((self.f_wrap_951_1(((-self.g_t_6389.get()) * 21.0), 260) - 40.0)));;
        if (((x_3_10445 < 128) && ((x_3_10445 as f64) > self.f_bedX_1006(self.g_BED0_6411.get(), 60))) && (self.g_fld_6407.get() > 0.8)) {
            y_3_10440 = (60 + i64f(m::round(m::sin((self.g_t_6389.get() * 2.2)))));;
            q_3_10447 = self.f_A_956(&Arr::of(vec![168.0, 116.0, 120.0]), f64::NAN);;
            self.f_hl_943_0(x_3_10445, y_3_10440, 13, &q_3_10447, f64::NAN);
            self.f_line_946_1((x_3_10445 + 4), y_3_10440, (x_3_10445 + 1), (y_3_10440 - 3), &q_3_10447, f64::NAN);
            self.f_line_946_1((x_3_10445 + 8), y_3_10440, (x_3_10445 + 11), (y_3_10440 - 2), &q_3_10447, f64::NAN);
            self.f_hl_943_0((x_3_10445 - 3), (y_3_10440 + 1), 5, &c_7097.get(2), f64::NAN);
        }
    }

    fn f_herbs_1010(&self, front_7058: i64) {
        let mut y_7059: i64 = 0;
        let mut i_7060: i64 = 0;
        let mut i0_7061: i64 = 0;
        let mut x_7062: i64 = 0;
        let mut r_7063: f64 = f64::NAN;
        let mut f_7064: f64 = f64::NAN;
        let mut c_7065: Arr<f64> = <Arr<f64>>::u();
        let mut d_7066: Arr<f64> = <Arr<f64>>::u();
        let mut n_7067: i64 = 0;
        let mut bl_7068: f64 = f64::NAN;
        let mut h_7069: i64 = 0;
        let mut w_7070: f64 = f64::NAN;
        let mut u_7071: i64 = 0;
        let mut gd_7072: Arr<f64> = <Arr<f64>>::u();
        let mut C4_7073: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_2_10415: Arr<f64> = <Arr<f64>>::u();
        let mut w_2_10417: i64 = 0;
        let mut c_2_10419: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_10421: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10422: Arr<f64> = <Arr<f64>>::u();
        let mut d_4_10424: Arr<f64> = <Arr<f64>>::u();
        let mut h_2_10425: f64 = f64::NAN;
        let mut u_3_10428: i64 = 0;
        bl_7068 = self.g_S_6388.r().d[24].get();
        gd_7072 = self.f_sandc_973(3, 0.0, f64::NAN);
        C4_7073 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 124.0, 184.0]), Arr::of(vec![255.0, 224.0, 92.0]), Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![200.0, 144.0, 255.0]), Arr::of(vec![255.0, 156.0, 108.0])]);
        y_7059 = (if (front_7058 != 0) { 60 } else { 50 });;
        'l1: while (y_7059 < (if (front_7058 != 0) { 64 } else { 56 })) {
            f_7064 = self.f_rf_1005(y_7059);;
            i0_7061 = i64f(m::floor((((self.g_CX_6413.get() * f_7064) - 8.0) / 9.0)));;
            i_7060 = i0_7061;;
            'l2: while (i_7060 < (i0_7061 + 17)) {
                'c2: {
                    r_7063 = self.f_hsh_938_0((((i_7060 as f64) * 3.17) + ((y_7059 as f64) * 7.3)));;
                    x_7062 = i64f(m::round(((((i_7060 * 9) as f64) + (r_7063 * 6.0)) - (self.g_CX_6413.get() * f_7064))));;
                    if (((x_7062 < (-3)) || (x_7062 > (128 + 2))) || (((x_7062 as f64) > (self.g_BED0_6411.get() - 4.0)) && ((x_7062 as f64) < (self.g_BED1_6412.get() + 2.0)))) {
                        break 'c2;
                    }
                    if (r_7063 > 0.86) {
                        n_7067 = (2 + i64f(m::floor((self.f_hsh_938_1(((i_7060 * 5) + y_7059)) * 2.0))));;
                        w_7070 = ((self.g_WD_6400.get() * 1.2) * (0.6 + (0.4 * m::sin(((self.g_t_6389.get() * 2.7) + ((x_7062 as f64) * 0.1))))));;
                        c_7065 = self.f_mix_939(&self.f_A_956(&Arr::of(vec![224.0, 176.0, 112.0]), 0.1), &self.f_A_956(&Arr::of(vec![144.0, 184.0, 104.0]), 0.0), (bl_7068 * 0.7));;
                        d_7066 = self.f_mix_939(&self.f_A_956(&Arr::of(vec![248.0, 220.0, 148.0]), 0.1), &self.f_A_956(&Arr::of(vec![180.0, 212.0, 124.0]), 0.0), (bl_7068 * 0.7));;
                        if (self.g_N_6387.get() > 0.0) {
                            c_7065 = self.f_mix_939(&c_7065, &gd_7072, (0.55 * self.g_N_6387.get()));;
                            d_7066 = self.f_mix_939(&d_7066, &gd_7072, (0.3 * self.g_N_6387.get()));;
                        }
                        h_7069 = 0;;
                        'l3: while (h_7069 < 7) {
                            'c3: {
                                u_7071 = i64f(m::round((((n_7067 as f64) - (((h_7069 - 3).abs() as f64) * 0.7)) + (if ((i32i(h_7069) & i32i(1)) != 0) { 0.8 } else { (-0.3) }))));;
                                if (u_7071 < 1) {
                                    break 'c3;
                                }
                                self.f_vl_944_1(((x_7062 + h_7069) - 3), ((y_7059 - u_7071) + 1), u_7071, &(if ((i32i(h_7069) & i32i(1)) != 0) { c_7065.clone() } else { d_7066.clone() }), f64::NAN);
                                if ((u_7071 > 1) && (w_7070 > 0.4)) {
                                    self.f_px_942_2(((x_7062 + h_7069) - 3), ((y_7059 - u_7071) + 1), &d_7066, f64::NAN);
                                    self.f_px_942_2(((x_7062 + h_7069) - 2), ((y_7059 - u_7071) + 1), &(if ((i32i(h_7069) & i32i(1)) != 0) { c_7065.clone() } else { d_7066.clone() }), f64::NAN);
                                }
                            }
                            h_7069 = h_7069 + 1;
                        }
                        if (self.g_cv_6405.get() > 0.4) {
                            self.f_hl_943_0((x_7062 - 1), ((y_7059 - n_7067) + 1), 3, &self.f_A_956(&Arr::of(vec![255.0, 255.0, 255.0]), 0.0), self.g_cv_6405.get());
                        }
                    } else {
                        if (((bl_7068 > 0.02) && (r_7063 < 0.66)) && (self.f_n1_949_0(((((i_7060 * 9) as f64) + ((y_7059 as f64) * 1.7)) / 31.0), 41) > 0.42)) {
                            h_2_10425 = self.f_clamp_936_0(((bl_7068 * 1.7) - (self.f_hsh_938_0((((i_7060 as f64) * 9.1) + (y_7059 as f64))) * 0.7)), 0, 1);;
                            if (h_2_10425 < 0.15) {
                                break 'c2;
                            }
                            u_3_10428 = i64f(m::round((h_2_10425 * (2.4 + (2.0 * self.f_hsh_938_0((((i_7060 as f64) * 4.3) + (y_7059 as f64))))))));;
                            c_2_10419 = self.f_A_956(&Arr::of(vec![120.0, 184.0, 120.0]), 0.0);;
                            d_2_10422 = self.f_A_956(&Arr::of(vec![164.0, 208.0, 136.0]), 0.0);;
                            self.f_hl_943_0((x_7062 - u_3_10428), y_7059, (u_3_10428 * 2), &c_2_10419, f64::NAN);
                            if (u_3_10428 > 1) {
                                self.f_hl_943_0((((x_7062 - u_3_10428) + 1) + (i32i(i_7060) & i32i(1))), (y_7059 - 1), ((u_3_10428 * 2) - 3), &c_2_10419, f64::NAN);
                                self.f_hl_943_0(((x_7062 - u_3_10428) + 1), (y_7059 - 1), 2, &d_2_10422, f64::NAN);
                            }
                            if (h_2_10425 < 0.6) {
                                break 'c2;
                            }
                            n_2_10415 = C4_7073.clone().get(i64f(m::floor((self.f_n1_949_0(((((i_7060 * 9) as f64) + ((y_7059 as f64) * 1.7)) / 31.0), 47) * 4.99))));;
                            c_4_10421 = self.f_mix_939(&self.f_A_956(&n_2_10415, 0.0), &n_2_10415, 0.4);;
                            d_4_10424 = self.f_mix_939(&c_4_10421, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);;
                            w_2_10417 = i64f(m::round(((self.g_WD_6400.get() * 0.8) * m::sin(((self.g_t_6389.get() * 2.3) + (x_7062 as f64))))));;
                            self.f_hl_943_0((((x_7062 - u_3_10428) + 1) + w_2_10417), (y_7059 - 2), 2, &c_4_10421, f64::NAN);
                            self.f_px_942_2((((x_7062 - u_3_10428) + 1) + w_2_10417), (y_7059 - 3), &d_4_10424, f64::NAN);
                            if (h_2_10425 > 0.75) {
                                self.f_hl_943_0((((x_7062 + u_3_10428) - 2) + w_2_10417), (y_7059 - 2), 2, &c_4_10421, f64::NAN);
                                self.f_px_942_2((((x_7062 + u_3_10428) - 1) + w_2_10417), (y_7059 - 1), &c_4_10421, f64::NAN);
                            }
                            if ((h_2_10425 > 0.9) && (u_3_10428 > 2)) {
                                self.f_hl_943_0(((x_7062 - 1) + w_2_10417), (y_7059 - 3), 2, &c_4_10421, f64::NAN);
                                self.f_px_942_2((x_7062 + w_2_10417), (y_7059 - 4), &d_4_10424, f64::NAN);
                            }
                        }
                    }
                }
                i_7060 = i_7060 + 1;
            }
            y_7059 = (y_7059 + 2);;
        }
    }

    fn f_cloudShade_1062(&self, a_7426: f64) {
        let mut k_7427: i64 = 0;
        let mut i_7428: i64 = 0;
        let mut d_7429: f64 = f64::NAN;
        let mut q_7430: i64 = 0;
        if (a_7426 < 0.03) {
            return;
        }
        k_7427 = 0;;
        'l1: while (k_7427 < 2) {
            q_7430 = i64f(m::round((self.f_wrap_951_1(((((k_7427 * 125) as f64) - self.g_S_6388.r().d[12].get()) - (self.g_CX_6413.get() * 0.4)), 250) - 74.0)));;
            i_7428 = 0;;
            'l2: while (i_7428 < 72) {
                d_7429 = (a_7426 * self.f_sm_948(((i_7428.min((71 - i_7428)) as f64) / 9.0)));;
                self.f_vl_944_0((q_7430 + i_7428), 38, (64 - 38), [72.0, 88.0, 168.0], (0.36 * d_7429));
                i_7428 = i_7428 + 1;
            }
            k_7427 = k_7427 + 1;
        }
    }

    fn f_px_942_5(&self, x_6583: i64, y_6584: f64, c_6585: &Arr<f64>, a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585.clone();
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = x_6583;;
        y_2_10185 = i64f(m::floor(y_6584));;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585.get(0));;
            l_g_fb_5.set((p_6587 + 1), c_6585.get(1));;
            l_g_fb_5.set((p_6587 + 2), c_6585.get(2));;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585.get(0) - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585.get(1) - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585.get(2) - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_weeds_1054(&self) {
        let mut i_7345: i64 = 0;
        let mut q_7346: f64 = f64::NAN;
        let mut x_7347: i64 = 0;
        let mut y_7348: f64 = f64::NAN;
        let mut r_7349: Arr<Sym> = <Arr<Sym>>::u();
        let mut j_7350: i64 = 0;
        let mut u_7351: i64 = 0;
        let mut P_7352: i64 = 0;
        let mut a_7353: Sym = Sym(0);
        let mut c_7354: Arr<f64> = <Arr<f64>>::u();
        let mut d_7355: Arr<f64> = <Arr<f64>>::u();
        let mut e_7356: Arr<f64> = <Arr<f64>>::u();
        if (self.g_S_6388.r().d[23].get() < 0.02) {
            return;
        }
        c_7354 = self.f_A_956(&Arr::of(vec![216.0, 164.0, 104.0]), 0.0);;
        d_7355 = self.f_A_956(&Arr::of(vec![168.0, 120.0, 100.0]), 0.0);;
        e_7356 = self.f_A_956(&Arr::of(vec![248.0, 212.0, 156.0]), 0.0);;
        i_7345 = 0;;
        'l1: while (i_7345 < 2) {
            'c1: {
                P_7352 = (13 + (i_7345 * 6));;
                if ((i_7345 == 1) != self.g_WEB_6534.get()) {
                    break 'c1;
                }
                q_7346 = self.f_wrap_951_1(((self.g_t_6389.get() / (P_7352 as f64)) + self.f_hsh_938_0(((i_7345 as f64) * 7.7))), 1);;
                if ((self.g_S_6388.r().wq_.r().get(i_7345)).is_nan()) {
                    self.g_S_6388.r().wq_.r().set(i_7345, 0.0);;
                }
                if (q_7346 < 0.03) {
                    self.g_S_6388.r().wq_.r().set(i_7345, ((if ((self.g_S_6388.r().d[23].get() > 0.5) && ((i_7345 == 1) || (self.g_S_6388.r().pg_.get() == Sym(137)))) { 1 } else { 0 }) as f64));;
                }
                if !tr(self.g_S_6388.r().wq_.r().get(i_7345)) {
                    break 'c1;
                }
                x_7347 = i64f(m::round((-10.0 + (q_7346 * 150.0))));;
                y_7348 = ((vg(&([60.0, 52.0, 62.0]), i_7345) - 7.0) - (i64f(m::round((m::abs(m::sin(((self.g_t_6389.get() * 2.3) + ((i_7345 * 2) as f64)))) * ((if (i_7345 == 1) { 3 } else { 6 }) as f64)))) as f64));;
                r_7349 = self.g_WEED_6533.get((i64f(m::floor(((self.g_t_6389.get() * 5.0) + (i_7345 as f64)))) % 3));;
                j_7350 = 0;;
                'l2: while (j_7350 < 8) {
                    u_7351 = 0;;
                    'l3: while (u_7351 < 9) {
                        a_7353 = self.st.char_at(r_7349.get(j_7350), (u_7351 as f64));;
                        if (a_7353 != Sym(48)) {
                            self.f_px_942_5((x_7347 + u_7351), ((y_7348 + (j_7350 as f64)) + ((if (i_7345 == 1) { 1 } else { 0 }) as f64)), &(if (a_7353 == Sym(99)) { c_7354.clone() } else { (if (a_7353 == Sym(100)) { d_7355.clone() } else { e_7356.clone() }) }), f64::NAN);
                        }
                        u_7351 = u_7351 + 1;
                    }
                    j_7350 = j_7350 + 1;
                }
            }
            i_7345 = i_7345 + 1;
        }
    }

    fn f_fnew_1017(&self) {
        let _ = self.g_FB__6495.r().fill(0.0, f64::NAN, f64::NAN);
        self.g_fx0_6498.set(76.0);;
        self.g_fx1_6499.set(0.0);;
        self.g_fy0_6500.set(62.0);;
        self.g_fy1_6501.set(0.0);;
    }

    fn f_gaitX_1029(&self, ph_7197: f64, P_7198: f64) -> [f64; 2] {
        let mut ph_7197 = ph_7197;
        let mut du_7199: f64 = f64::NAN;
        let mut st_7200: f64 = f64::NAN;
        ph_7197 = (ph_7197 - (i64f(m::floor(ph_7197)) as f64));;
        du_7199 = 0.62;
        st_7200 = (P_7198 * du_7199);
        return (if (ph_7197 < du_7199) { [((st_7200 / 2.0) - (ph_7197 * P_7198)), 0.0] } else { [(((-st_7200) / 2.0) + (st_7200 * self.f_sm_948(((ph_7197 - du_7199) / (1.0 - du_7199))))), m::sin((((ph_7197 - du_7199) / (1.0 - du_7199)) * 3.141592653589793))] });
    }

    fn f_fs_1018_0(&self, x_7108: i64, y_7109: i64, v_7110: i64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (x_7108 + 34);;
        y_2_10449 = (y_7109 + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().seti(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_fl__1020(&self, x0_7118: f64, y0_7119: f64, x1_7120: f64, y1_7121: f64, th_7122: i64, v_7123: i64) {
        let mut n_7124: i64 = 0;
        let mut i_7125: i64 = 0;
        let mut x_7126: i64 = 0;
        let mut y_7127: i64 = 0;
        let mut k_7128: i64 = 0;
        n_7124 = 1.max(i64f(m::ceil(m::max(m::abs((x1_7120 - x0_7118)), m::abs((y1_7121 - y0_7119))))));
        i_7125 = 0;;
        'l1: while (i_7125 <= n_7124) {
            x_7126 = i64f(m::round((x0_7118 + (((x1_7120 - x0_7118) * (i_7125 as f64)) / (n_7124 as f64)))));;
            y_7127 = i64f(m::round((y0_7119 + (((y1_7121 - y0_7119) * (i_7125 as f64)) / (n_7124 as f64)))));;
            k_7128 = 0;;
            'l2: while (k_7128 < th_7122) {
                self.f_fs_1018_0(((x_7126 + k_7128) - (i32i((th_7122 - 1)) >> (1 & 31))), y_7127, v_7123);
                k_7128 = k_7128 + 1;
            }
            i_7125 = i_7125 + 1;
        }
    }

    fn f_fr_1019_0(&self, x_7111: f64, y_7112: f64, w_7113: i64, h_7114: i64, v_7115: i64) {
        let mut j_7116: i64 = 0;
        let mut i_7117: i64 = 0;
        let mut x_2_10450: i64 = 0;
        let mut y_2_10451: i64 = 0;
        x_2_10450 = i64f(m::round(x_7111));;
        y_2_10451 = i64f(m::round(y_7112));;
        j_7116 = 0;
        'l1: while (j_7116 < h_7114) {
            i_7117 = 0;
            'l2: while (i_7117 < w_7113) {
                self.f_fs_1018_0((x_2_10450 + i_7117), (y_2_10451 + j_7116), v_7115);
                i_7117 = i_7117 + 1;
            }
            j_7116 = j_7116 + 1;
        }
    }

    fn f_legIK_1028(&self, x0_7180: f64, y0_7181: f64, x1_7182: f64, y1_7183: f64, len_7184: f64, bend_7185: i64, near_7186: bool, s_7187: f64, up_7188: f64) {
        let mut dx_7189: f64 = f64::NAN;
        let mut dy_7190: f64 = f64::NAN;
        let mut d_7191: f64 = f64::NAN;
        let mut h_7192: f64 = f64::NAN;
        let mut kx_7193: i64 = 0;
        let mut ky_7194: i64 = 0;
        let mut v_7195: i64 = 0;
        let mut big_7196: bool = false;
        let mut kx_2_10473: f64 = f64::NAN;
        let mut ky_2_10474: f64 = f64::NAN;
        let mut ky_3_10475: f64 = f64::NAN;
        dx_7189 = (x1_7182 - x0_7180);
        dy_7190 = (y1_7183 - y0_7181);
        d_7191 = m::sqrt(((dx_7189 * dx_7189) + (dy_7190 * dy_7190)));
        h_7192 = m::sqrt(m::max(0.0, (((len_7184 * len_7184) / 4.0) - ((d_7191 * d_7191) / 4.0))));
        kx_7193 = 0;
        ky_7194 = 0;
        v_7195 = (if near_7186 { 1 } else { 5 });
        big_7196 = (s_7187 > 1.0);
        h_7192 = (h_7192 * (0.3 + (0.5 * up_7188)));;
        kx_2_10473 = (((x0_7180 + x1_7182) / 2.0) + ((((bend_7185 as f64) * h_7192) * dy_7190) / { let t0 = d_7191; if tr(t0) { t0 } else { 1.0 } }));;
        ky_2_10474 = (((y0_7181 + y1_7183) / 2.0) - ((((bend_7185 as f64) * h_7192) * dx_7189) / { let t1 = d_7191; if tr(t1) { t1 } else { 1.0 } }));;
        ky_3_10475 = m::min(ky_2_10474, -1.0);;
        self.f_fl__1020(x0_7180, y0_7181, kx_2_10473, ky_3_10475, (if big_7196 { 4 } else { 3 }), v_7195);
        self.f_fl__1020(kx_2_10473, ky_3_10475, x1_7182, (y1_7183 - 1.0), (if big_7196 { 3 } else { 2 }), v_7195);
        if near_7186 {
            self.f_fl__1020((x0_7180 - 1.0), (y0_7181 + 2.0), (kx_2_10473 - 1.0), ky_3_10475, 1, 3);
            if big_7196 {
                self.f_fl__1020((kx_2_10473 - 1.0), (ky_3_10475 + 1.0), (x1_7182 - 1.0), (y1_7183 - 2.0), 1, 3);
                self.f_fr_1019_0(kx_2_10473, (ky_3_10475 - 1.0), 2, 2, 2);
            }
        }
        if big_7196 {
            self.f_fr_1019_0((x1_7182 - 1.0), (y1_7183 - 1.0), 4, 2, (if near_7186 { 3 } else { 5 }));
        } else {
            self.f_fr_1019_0((x1_7182 - 1.0), y1_7183, 3, 1, (if near_7186 { 3 } else { 5 }));
        }
    }

    fn f_lg_1031(&self, far_7242: i64, fore_7243: i64, ph_7216: f64, k_7202: &R<S29>, s_7203: f64, am_7217: f64, hf_7206: f64, hr_7205: f64, leg_7222: f64) {
        let mut p_7244: f64 = f64::NAN;
        let mut q_7245: [f64; 2] = <[f64; 2]>::u();
        let mut X_7246: f64 = f64::NAN;
        let mut fx_7247: f64 = f64::NAN;
        let mut fy_7248: f64 = f64::NAN;
        p_7244 = ((ph_7216 + (if (far_7242 != 0) { 0.5 } else { 0.0 })) + (if (fore_7243 != 0) { 0.0 } else { 0.06 }));
        q_7245 = self.f_gaitX_1029(p_7244, k_7202.P_.get());
        X_7246 = (((if (fore_7243 != 0) { 6.0 } else { (-6.2) }) * s_7203) + (if (far_7242 != 0) { ((if (fore_7243 != 0) { -2.0 } else { 2.4 }) * s_7203) } else { 0.0 }));
        fx_7247 = ((X_7246 + (q_7245[0] * am_7217)) + ((if (fore_7243 != 0) { 0.6 } else { (-0.8) }) * s_7203));
        fy_7248 = ((((-(q_7245[1])) * am_7217) * 2.6) * s_7203);
        self.f_legIK_1028(X_7246, (-(((if (fore_7243 != 0) { hf_7206 } else { hr_7205 }) + (2.0 * s_7203)))), fx_7247, fy_7248, leg_7222, (if (fore_7243 != 0) { 1 } else { (-1) }), !(far_7242 != 0), s_7203, (q_7245[1] * am_7217));
    }

    fn f_fs_1018_1(&self, x_7108: f64, y_7109: f64, v_7110: i64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (i64f(m::round(x_7108)) + 34);;
        y_2_10449 = (i64f(m::round(y_7109)) + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().seti(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_poly_950_1(&self, p_6636: &Arr<[f64; 2]>, x_6637: f64) -> f64 {
        let mut i_6638: i64 = 0;
        if (x_6637 <= p_6636.at(0)[0]) {
            return p_6636.at(0)[1];
        }
        i_6638 = 1;
        'l1: while (i_6638 < p_6636.len()) {
            if (x_6637 <= p_6636.at(i_6638)[0]) {
                return self.f_lerp_937_0(p_6636.at((i_6638 - 1))[1], p_6636.at(i_6638)[1], ((x_6637 - p_6636.at((i_6638 - 1))[0]) / (p_6636.at(i_6638)[0] - p_6636.at((i_6638 - 1))[0])));
            }
            i_6638 = i_6638 + 1;
        }
        return p_6636.at((p_6636.len() - 1))[1];
    }

    fn f_fs_1018_2(&self, x_7108: f64, y_7109: i64, v_7110: i64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (i64f(m::round(x_7108)) + 34);;
        y_2_10449 = (y_7109 + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().seti(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_fr_1019_1(&self, x_7111: f64, y_7112: f64, w_7113: f64, h_7114: i64, v_7115: i64) {
        let mut j_7116: i64 = 0;
        let mut i_7117: i64 = 0;
        let mut x_2_10450: i64 = 0;
        let mut y_2_10451: i64 = 0;
        x_2_10450 = i64f(m::round(x_7111));;
        y_2_10451 = i64f(m::round(y_7112));;
        j_7116 = 0;
        'l1: while (j_7116 < h_7114) {
            i_7117 = 0;
            'l2: while ((i_7117 as f64) < w_7113) {
                self.f_fs_1018_0((x_2_10450 + i_7117), (y_2_10451 + j_7116), v_7115);
                i_7117 = i_7117 + 1;
            }
            j_7116 = j_7116 + 1;
        }
    }

    fn f_fr_1019_2(&self, x_7111: f64, y_7112: i64, w_7113: f64, h_7114: i64, v_7115: i64) {
        let mut j_7116: i64 = 0;
        let mut i_7117: i64 = 0;
        let mut x_2_10450: i64 = 0;
        let mut y_2_10451: i64 = 0;
        x_2_10450 = i64f(m::round(x_7111));;
        y_2_10451 = y_7112;;
        j_7116 = 0;
        'l1: while (j_7116 < h_7114) {
            i_7117 = 0;
            'l2: while ((i_7117 as f64) < w_7113) {
                self.f_fs_1018_0((x_2_10450 + i_7117), (y_2_10451 + j_7116), v_7115);
                i_7117 = i_7117 + 1;
            }
            j_7116 = j_7116 + 1;
        }
    }

    fn f_fs_1018_3(&self, x_7108: i64, y_7109: i64, v_7110: f64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (x_7108 + 34);;
        y_2_10449 = (y_7109 + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().set(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_fsp_1021(&self, rows_7129: &Arr<Sym>, map_7130: &R<S39>, x_7131: i64, y_7132: i64) {
        let mut i_7133: i64 = 0;
        let mut j_7134: i64 = 0;
        let mut r_7135: Sym = Sym(0);
        let mut v_7136: f64 = f64::NAN;
        j_7134 = 0;;
        'l1: while (j_7134 < rows_7129.len()) {
            r_7135 = rows_7129.get(j_7134);;
            i_7133 = 0;;
            'l2: while (i_7133 < self.st.len(r_7135)) {
                if tr({ let a_ = map_7130.dg(self.st.char_at(r_7135, (i_7133 as f64))); v_7136 = a_; a_ }) {
                    self.f_fs_1018_3((x_7131 + i_7133), (y_7132 + j_7134), v_7136);
                }
                i_7133 = i_7133 + 1;
            }
            j_7134 = j_7134 + 1;
        }
    }

    fn f_fr_1019_3(&self, x_7111: i64, y_7112: i64, w_7113: i64, h_7114: i64, v_7115: i64) {
        let mut j_7116: i64 = 0;
        let mut i_7117: i64 = 0;
        let mut x_2_10450: i64 = 0;
        let mut y_2_10451: i64 = 0;
        x_2_10450 = x_7111;;
        y_2_10451 = y_7112;;
        j_7116 = 0;
        'l1: while (j_7116 < h_7114) {
            i_7117 = 0;
            'l2: while (i_7117 < w_7113) {
                self.f_fs_1018_0((x_2_10450 + i_7117), (y_2_10451 + j_7116), v_7115);
                i_7117 = i_7117 + 1;
            }
            j_7116 = j_7116 + 1;
        }
    }

    fn f_camel_1030(&self, a_7201: &R<S19>) {
        let mut k_7202: R<S29> = <R<S29>>::u();
        let mut s_7203: f64 = f64::NAN;
        let mut h_7204: [f64; 2] = <[f64; 2]>::u();
        let mut hr_7205: f64 = f64::NAN;
        let mut hf_7206: f64 = f64::NAN;
        let mut u_7207: f64 = f64::NAN;
        let mut y_7208: f64 = f64::NAN;
        let mut b_7209: f64 = f64::NAN;
        let mut tp_7210: f64 = f64::NAN;
        let mut i_7211: i64 = 0;
        let mut j_7212: f64 = f64::NAN;
        let mut x0_7213: i64 = 0;
        let mut x1_7214: i64 = 0;
        let mut n_7215: i64 = 0;
        let mut ph_7216: f64 = f64::NAN;
        let mut am_7217: f64 = f64::NAN;
        let mut bob_7218: i64 = 0;
        let mut kk_7219: bool = false;
        let mut dn_7220: bool = false;
        let mut br_7221: i64 = 0;
        let mut leg_7222: f64 = f64::NAN;
        let mut w_7223: i64 = 0;
        let mut q_7224: i64 = 0;
        let mut sk_7225: f64 = f64::NAN;
        let mut wv_7226: f64 = f64::NAN;
        let mut hx_7228: f64 = f64::NAN;
        let mut hy_7229: f64 = f64::NAN;
        let mut p0x_7230: f64 = f64::NAN;
        let mut p0y_7231: f64 = f64::NAN;
        let mut p2x_7232: f64 = f64::NAN;
        let mut p2y_7233: f64 = f64::NAN;
        let mut up_7234: f64 = f64::NAN;
        let mut p1x_7235: f64 = f64::NAN;
        let mut p1y_7236: f64 = f64::NAN;
        let mut nx_7237: f64 = f64::NAN;
        let mut ny_7238: f64 = f64::NAN;
        let mut th_7239: f64 = f64::NAN;
        let mut bx_7240: f64 = f64::NAN;
        let mut by_7241: f64 = f64::NAN;
        let mut i_2_10476: i64 = 0;
        let mut i_3_10477: f64 = f64::NAN;
        let mut i_4_10478: i64 = 0;
        let mut u_3_10480: i64 = 0;
        let mut y_3_10482: i64 = 0;
        let mut y_4_10483: i64 = 0;
        let mut y_5_10484: i64 = 0;
        let mut n_2_10485: f64 = f64::NAN;
        let mut n_3_10486: i64 = 0;
        let mut w_3_10492: i64 = 0;
        let mut q_3_10494: i64 = 0;
        let mut b_2_10495: i64 = 0;
        let mut b_4_10497: i64 = 0;
        let mut tp_2_10498: i64 = 0;
        k_7202 = self.g_CAM_6514.dg(a_7201.id_.get());
        s_7203 = k_7202.s_.get();
        h_7204 = self.f_hgt_1027(&k_7202, a_7201.d_.get());
        hr_7205 = h_7204[0];
        hf_7206 = h_7204[1];
        x0_7213 = i64f(m::round((-9.0 * s_7203)));
        x1_7214 = i64f(m::round((9.0 * s_7203)));
        ph_7216 = a_7201.ph_.get();
        am_7217 = a_7201.am_.get();
        bob_7218 = i64f(m::round(((am_7217 * 0.9) * m::abs(m::sin((ph_7216 * 6.283185307179586))))));
        kk_7219 = (a_7201.id_.get() == Sym(77));
        dn_7220 = (a_7201.d_.get() > 0.6);
        br_7221 = (if (dn_7220 && (m::sin(((self.g_t_6389.get() * 1.1) + a_7201.o_.get())) > 0.4)) { 1 } else { 0 });
        leg_7222 = ((k_7202.leg_.get() + (2.0 * s_7203)) + 0.35);
        sk_7225 = (if (a_7201.shk_.get() > 0.0) { (m::sin(((self.g_t_6389.get() * 17.0) + a_7201.o_.get())) * m::min(1.0, (a_7201.shk_.get() * 1.6))) } else { 0.0 });
        wv_7226 = (self.g_WD_6400.get() * (0.75 + (0.25 * m::sin(((self.g_t_6389.get() * 3.1) + a_7201.o_.get())))));
        self.f_fnew_1017();
        hr_7205 = (hr_7205 + (bob_7218 as f64));;
        hf_7206 = (hf_7206 + (bob_7218 as f64));;
        if !dn_7220 {
            self.f_lg_1031(1, 0, ph_7216, &k_7202, s_7203, am_7217, hf_7206, hr_7205, leg_7222);
            self.f_lg_1031(1, 1, ph_7216, &k_7202, s_7203, am_7217, hf_7206, hr_7205, leg_7222);
        }
        i_7211 = 0;;
        'l1: while ((i_7211 as f64) < (8.0 * s_7203)) {
            u_7207 = ((((x0_7213 as f64) - 0.6) - (((0.5 * m::sin(((self.g_t_6389.get() * 1.4) + a_7201.o_.get()))) * (i_7211 as f64)) / 5.0)) + ((wv_7226 * (i_7211 as f64)) * 0.12));;
            y_7208 = ((-(hr_7205 + (6.0 * s_7203))) + (i_7211 as f64));;
            if (y_7208 > -1.0) {
                break 'l1;
            }
            self.f_fs_1018_1(u_7207, y_7208, (if ((i_7211 as f64) > (4.5 * s_7203)) { 4 } else { 3 }));
            if (((i_7211 as f64) > (4.5 * s_7203)) || (s_7203 > 1.0)) {
                self.f_fs_1018_1((u_7207 - 1.0), y_7208, 4);
            }
            i_7211 = i_7211 + 1;
        }
        hx_7228 = ((a_7201.hx_.get() + (if (am_7217 > 0.3) { (0.9 * m::sin((((ph_7216 * 6.283185307179586) * 2.0) + 0.6))) } else { 0.0 })) + (sk_7225 * 2.0));
        hy_7229 = (a_7201.hy_.get() + ((bob_7218 as f64) * 0.5));
        p0x_7230 = (6.6 * s_7203);
        p0y_7231 = (-(hf_7206 + (5.4 * s_7203)));
        p2x_7232 = hx_7228;
        p2y_7233 = (-hy_7229);
        up_7234 = self.f_clamp_936_0(((p0y_7231 - p2y_7233) / 8.0), (-1), 1);
        p1x_7235 = (p0x_7230 + ((4.5 + (1.5 * up_7234)) * s_7203));
        p1y_7236 = ((p0y_7231 + ((2.4 + up_7234) * s_7203)) - (if (up_7234 < 0.0) { ((-up_7234) * 1.5) } else { 0.0 }));
        bx_7240 = 0.0;
        by_7241 = 0.0;
        if (a_7201.hd_.get() == Sym(117)) {
            p1y_7236 = m::min(p1y_7236, -3.0);;
        }
        n_7215 = i64f(m::round((18.0 * m::max(1.0, s_7203))));;
        i_2_10476 = 0;;
        'l2: while (i_2_10476 <= n_7215) {
            j_7212 = ((i_2_10476 as f64) / (n_7215 as f64));;
            nx_7237 = (((((1.0 - j_7212) * (1.0 - j_7212)) * p0x_7230) + (((2.0 * j_7212) * (1.0 - j_7212)) * p1x_7235)) + ((j_7212 * j_7212) * p2x_7232));;
            ny_7238 = (((((1.0 - j_7212) * (1.0 - j_7212)) * p0y_7231) + (((2.0 * j_7212) * (1.0 - j_7212)) * p1y_7236)) + ((j_7212 * j_7212) * p2y_7233));;
            th_7239 = ((self.f_lerp_937_0(5.8, 3.3, j_7212) * s_7203) * (if kk_7219 { 1.1 } else { 1.0 }));;
            w_7223 = i64f(m::round(th_7239));;
            self.f_fr_1019_0((nx_7237 - (th_7239 / 2.0)), (ny_7238 - (th_7239 / 2.0)), w_7223, w_7223, 1);
            self.f_fs_1018_1((nx_7237 - (th_7239 / 2.0)), (ny_7238 - (th_7239 / 2.0)), 2);
            self.f_fs_1018_1(((nx_7237 - (th_7239 / 2.0)) + 1.0), (ny_7238 - (th_7239 / 2.0)), 2);
            self.f_fs_1018_1(((nx_7237 + (th_7239 / 2.0)) - 1.0), ((ny_7238 + (th_7239 / 2.0)) - 1.0), 3);
            if ((j_7212 > 0.42) && !tr(bx_7240)) {
                bx_7240 = (nx_7237 + (th_7239 * 0.3));;
                by_7241 = (ny_7238 + (th_7239 / 2.0));;
            }
            if !kk_7219 {
                q_7224 = (if (a_7201.id_.get() == Sym(71)) { 4 } else { (if ((a_7201.id_.get() == Sym(72)) || tr(k_7202.pale_.get())) { 1 } else { 2 }) });;
                if (j_7212 < 0.86) {
                    y_3_10482 = 0;;
                    'l3: while (y_3_10482 < q_7224) {
                        if (self.f_hsh_938_1(((i_2_10476 * 3) + (y_3_10482 * 7))) > 0.25) {
                            self.f_fs_1018_1((((nx_7237 + (th_7239 / 2.0)) - 0.5) + (if (y_3_10482 != 0) { (wv_7226 * 0.8) } else { 0.0 })), (((ny_7238 + (th_7239 / 2.0)) + (y_3_10482 as f64)) - 0.5), 4);
                        }
                        y_3_10482 = y_3_10482 + 1;
                    }
                }
                if ((a_7201.id_.get() != Sym(72)) && ((i_2_10476 as f64) > ((n_7215 as f64) * 0.5))) {
                    self.f_fs_1018_1((nx_7237 - (th_7239 / 2.0)), ((ny_7238 - (th_7239 / 2.0)) - ((if (a_7201.id_.get() == Sym(71)) { 1 } else { 0 }) as f64)), 4);
                }
            }
            i_2_10476 = i_2_10476 + 1;
        }
        u_3_10480 = x0_7213;;
        'l4: while (u_3_10480 <= x1_7214) {
            b_7209 = (-(self.f_lerp_937_0(hr_7205, hf_7206, (((u_3_10480 - x0_7213) as f64) / ((x1_7214 - x0_7213) as f64)))));;
            i_3_10477 = ((u_3_10480 as f64) / s_7203);;
            b_7209 = (b_7209 - (if (i_3_10477 < -7.0) { (2.6 * s_7203) } else { (if (i_3_10477 > 7.6) { (1.7 * s_7203) } else { (if (i_3_10477 < 0.0) { 0.8 } else { 0.0 }) }) }));;
            n_2_10485 = self.f_poly_950_1(&k_7202.top_.get(), i_3_10477);;
            if (n_2_10485 > 9.5) {
                n_2_10485 = (n_2_10485 + (((((n_2_10485 - 9.5) / 5.0) * 0.5) * am_7217) * m::sin((((ph_7216 * 6.283185307179586) * 2.0) - 0.7))));;
            }
            tp_7210 = ((b_7209 - (n_2_10485 * s_7203)) - ((br_7221 * (if ((i_3_10477 > -5.0) && (i_3_10477 < 5.0)) { 1 } else { 0 })) as f64));;
            b_2_10495 = i64f(m::round(b_7209));;
            tp_2_10498 = i64f(m::round(tp_7210));;
            w_3_10492 = i64f(m::round((if (n_2_10485 > 9.5) { sk_7225 } else { 0.0 })));;
            y_4_10483 = tp_2_10498;;
            'l5: while (y_4_10483 < b_2_10495) {
                self.f_fs_1018_0((u_3_10480 + (if (y_4_10483 < (tp_2_10498 + 4)) { w_3_10492 } else { 0 })), y_4_10483, (if (y_4_10483 < (tp_2_10498 + 2)) { 2 } else { (if (y_4_10483 >= (b_2_10495 - (if kk_7219 { 1 } else { 3 }))) { 3 } else { (if (i_3_10477 < (-7.4)) { 3 } else { (if (((i_3_10477 > 4.6) && (i_3_10477 < 6.0)) && ((y_4_10483 as f64) > ((b_2_10495 as f64) - (7.0 * s_7203)))) { 2 } else { 1 }) }) }) }));
                y_4_10483 = y_4_10483 + 1;
            }
            if (((!tr(k_7202.pale_.get()) && !kk_7219) && !dn_7220) && (self.f_hsh_938_0(((u_3_10480 as f64) * 1.7)) > (if (a_7201.id_.get() == Sym(71)) { 0.15 } else { 0.4 }))) {
                self.f_fs_1018_0(u_3_10480, b_2_10495, (if ((i_3_10477 > 3.0) || (a_7201.id_.get() == Sym(71))) { 4 } else { 3 }));
                if ((a_7201.id_.get() == Sym(71)) && ((i32i(u_3_10480) & i32i(1)) != 0)) {
                    self.f_fs_1018_0(u_3_10480, (b_2_10495 + 1), 4);
                }
            }
            if (n_2_10485 > (if tr(k_7202.pale_.get()) { 10.0 } else { (if (a_7201.id_.get() == Sym(72)) { 10.8 } else { 11.6 }) })) {
                self.f_fs_1018_0((u_3_10480 + w_3_10492), tp_2_10498, 4);
                if (n_2_10485 > (if tr(k_7202.pale_.get()) { 11.6 } else { 12.6 })) {
                    self.f_fs_1018_0((u_3_10480 + w_3_10492), (tp_2_10498 + 1), 4);
                }
                if (((i32i(u_3_10480) & i32i(1)) != 0) && (s_7203 > 1.0)) {
                    self.f_fs_1018_2((((u_3_10480 + w_3_10492) as f64) + wv_7226), (tp_2_10498 - 1), 4);
                }
            }
            u_3_10480 = u_3_10480 + 1;
        }
        if !dn_7220 {
            self.f_lg_1031(0, 0, ph_7216, &k_7202, s_7203, am_7217, hf_7206, hr_7205, leg_7222);
            self.f_lg_1031(0, 1, ph_7216, &k_7202, s_7203, am_7217, hf_7206, hr_7205, leg_7222);
            self.f_fr_1019_0(((-7.6) * s_7203), (-(hr_7205 + (5.4 * s_7203))), 6, 5, 1);
            self.f_fr_1019_0((-7.0 * s_7203), (-(hr_7205 + (5.4 * s_7203))), 3, 2, 2);
            self.f_fr_1019_0((4.6 * s_7203), (-(hf_7206 + (4.4 * s_7203))), 5, 4, 1);
        } else {
            i_4_10478 = i64f(m::round(s_7203));;
            self.f_fr_1019_1(((-7.4) * s_7203), (-2.0 * s_7203), (8.0 * s_7203), (2 * i_4_10478), 1);
            self.f_fr_1019_2(((-7.4) * s_7203), (-1), (9.0 * s_7203), 1, 3);
            self.f_fr_1019_1((4.0 * s_7203), (-2.0 * s_7203), (6.0 * s_7203), (2 * i_4_10478), 1);
            self.f_fr_1019_2((4.0 * s_7203), (-1), (6.6 * s_7203), 1, 3);
        }
        b_4_10497 = (-(i64f(m::round(((hr_7205 + hf_7206) / 2.0)))));;
        a_7201.seat_.set((((b_4_10497 - i64f(m::round((8.0 * s_7203)))) - br_7221) as f64));;
        a_7201.sway_.set(((((am_7217 * m::sin(((ph_7216 * 6.283185307179586) * 2.0))) * 1.2) + (wv_7226 * 1.4)) + a_7201.ring_.get()));;
        if !kk_7219 {
            self.call5((self.g_LOADS_6525.dg(a_7201.id_.get())), &a_7201.clone(), a_7201.seat_.get(), ((if dn_7220 { 7 } else { 10 }) as f64), (i64f(m::round(a_7201.sway_.get())) as f64), wv_7226);
        }
        self.g_HMAP_6517.d[3].set(((if (a_7201.sh_.get() > 0.5) { 3 } else { 7 }) as f64));;
        if !kk_7219 {
            n_3_10486 = i64f(m::round((a_7201.sway_.get() * 0.8)));;
            self.f_fs_1018_1((bx_7240 - 1.0), by_7241, 12);
            self.f_fs_1018_1(bx_7240, by_7241, 12);
            if (a_7201.id_.get() == Sym(67)) {
                self.f_fr_1019_0(((bx_7240 - 1.0) + (n_3_10486 as f64)), (by_7241 + 1.0), 3, 1, 23);
                self.f_fr_1019_0(((bx_7240 - 2.0) + (n_3_10486 as f64)), (by_7241 + 2.0), 5, 2, 23);
                self.f_fr_1019_0(((bx_7240 - 2.0) + (n_3_10486 as f64)), (by_7241 + 2.0), 1, 2, 24);
                self.f_fr_1019_0(((bx_7240 - 2.0) + (n_3_10486 as f64)), (by_7241 + 4.0), 5, 1, 25);
                self.f_fs_1018_1((bx_7240 + (n_3_10486 as f64)), (by_7241 + 5.0), 28);
            } else {
                self.f_fr_1019_0(((bx_7240 - 1.0) + (n_3_10486 as f64)), (by_7241 + 1.0), 3, 2, 23);
                self.f_fs_1018_1(((bx_7240 - 1.0) + (n_3_10486 as f64)), (by_7241 + 1.0), 24);
                self.f_fr_1019_0(((bx_7240 - 1.0) + (n_3_10486 as f64)), (by_7241 + 3.0), 3, 1, 25);
            }
        } else {
            self.f_fs_1018_1(bx_7240, by_7241, 13);
            self.f_fs_1018_1(bx_7240, (by_7241 + 1.0), 23);
        }
        self.f_fsp_1021(&k_7202.head_.get(), &self.g_HMAP_6517, (i64f(m::round(p2x_7232)) - (if kk_7219 { 2 } else { 3 })), (i64f(m::round(p2y_7233)) - (if kk_7219 { 3 } else { 4 })));
        q_3_10494 = i64f(m::round(p2x_7232));;
        y_5_10484 = i64f(m::round(p2y_7233));;
        if (tr(a_7201.chew_.get()) && (m::sin(((self.g_t_6389.get() * 5.0) + a_7201.o_.get())) > 0.0)) {
            self.f_fr_1019_3((q_3_10494 + (if kk_7219 { 2 } else { 3 })), (y_5_10484 + (if kk_7219 { 3 } else { 4 })), 3, 1, 6);
        }
        if (a_7201.id_.get() == Sym(67)) {
            self.f_fr_1019_3((q_3_10494 - 2), (y_5_10484 - 6), 2, 2, 27);
            self.f_fs_1018_2((((q_3_10494 - 1) as f64) + (wv_7226 * 2.0)), (y_5_10484 - 7), 27);
            self.f_fs_1018_2(((q_3_10494 as f64) + (wv_7226 * 2.0)), (y_5_10484 - 7), 23);
        }
        if (a_7201.id_.get() == Sym(73)) {
            self.f_fs_1018_0((q_3_10494 - 1), (y_5_10484 + 1), 9);
            self.f_fs_1018_0((q_3_10494 - 1), (y_5_10484 + 3), 9);
        }
        a_7201.mx_.set(((q_3_10494 + 5) as f64));;
        a_7201.my_.set(((y_5_10484 + 1) as f64));;
        a_7201.nx_.set(((q_3_10494 + 7) as f64));;
    }

    fn f_lampPos_1050(&self, a_7320: &R<S19>) -> [f64; 2] {
        return [(i64f(m::round((((a_7320.sx_.get() - (9.0 * (self.g_CAM_6514.dg(a_7320.id_.get())).s_.get())) - 3.0) + (a_7320.sway_.get() * 0.9)))) as f64), (((57.0 + a_7320.dy_.get()) + a_7320.seat_.get()) + 9.0)];
    }

    fn f_use_1090(&self, a_7560: &R<S19>) {
        self.g_FB__6495.set(a_7560.fb_.get());;
        self.g_fx0_6498.set(a_7560.b_.r().get(0));;
        self.g_fx1_6499.set(a_7560.b_.r().get(1));;
        self.g_fy0_6500.set(a_7560.b_.r().get(2));;
        self.g_fy1_6501.set(a_7560.b_.r().get(3));;
    }

    fn f_shade_1023(&self, X_7156: i64, Y_7157: f64, up_7158: i64) {
        let l_g_SHD_6496 = self.g_SHD_6496.sl();
        let mut lx_7159: f64 = f64::NAN;
        let mut ly_7160: f64 = f64::NAN;
        let mut i_7161: f64 = f64::NAN;
        let mut j_7162: f64 = f64::NAN;
        let mut x_7163: i64 = 0;
        let mut y_7164: i64 = 0;
        let mut h_7165: f64 = f64::NAN;
        lx_7159 = ((((self.g_U_6386.get() * 1.5) * self.g_SUN_6398.get()) - ((self.g_N_6387.get() * 0.8) * self.g_MOON_6399.get())) + (self.g_D_6385.get() * 0.12));
        ly_7160 = (((((self.g_U_6386.get() * self.g_SUN_6398.get()) * 0.2) + ((self.g_N_6387.get() * self.g_MOON_6399.get()) * 0.24)) + (self.g_D_6385.get() * 0.12)) + 0.02);
        j_7162 = self.g_fy0_6500.get();;
        'l1: while (j_7162 <= self.g_fy1_6501.get()) {
            'c1: {
                h_7165 = ((54.0 - j_7162) + ({ let t0 = up_7158; if (t0 != 0) { t0 } else { 0 } } as f64));;
                if (h_7165 < 0.0) {
                    h_7165 = 0.0;;
                }
                y_7164 = (i64f(m::round(((Y_7157 + (h_7165 * ly_7160)) + 0.6))) - 47);;
                if ((y_7164 < 0) || (y_7164 > 16)) {
                    break 'c1;
                }
                i_7161 = self.g_fx0_6498.get();;
                'l2: while (i_7161 <= self.g_fx1_6499.get()) {
                    'c2: {
                        if !(self.g_FB__6495.r().getif(((j_7162 * 76.0) + i_7161)) != 0) {
                            break 'c2;
                        }
                        x_7163 = i64f(m::round(((((X_7156 as f64) + i_7161) - 34.0) + (h_7165 * lx_7159))));;
                        if ((x_7163 >= 0) && (x_7163 < 128)) {
                            l_g_SHD_6496.seti(((y_7164 * 128) + x_7163), 1);;
                        }
                    }
                    i_7161 = i_7161 + 1.0;
                }
            }
            j_7162 = j_7162 + 1.0;
        }
    }

    fn f_clamp_936_3(&self, v_6555: f64, a_6556: i64, b_6557: f64) -> f64 {
        return (if (v_6555 < (a_6556 as f64)) { (a_6556 as f64) } else { (if (v_6555 > b_6557) { b_6557 } else { v_6555 }) });
    }

    fn f_layShade_1024(&self) {
        let l_g_SHD_6496 = self.g_SHD_6496.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7166: f64 = f64::NAN;
        let mut c_7167: Arr<f64> = <Arr<f64>>::u();
        let mut i_7168: i64 = 0;
        let mut p_7169: i64 = 0;
        a_7166 = ((self.f_clamp_936_3((((self.g_D_6385.get() * (0.2 + (0.32 * self.g_SUN_6398.get()))) + (self.g_U_6386.get() * (0.12 + (0.5 * self.g_SUN_6398.get())))) + (self.g_N_6387.get() * (0.14 + (0.36 * self.g_MOON_6399.get())))), 0, 0.6) * (1.0 - (0.5 * self.g_w1_6391.r().d[0].get()))) * (1.0 - (self.g_fld_6407.get() * 0.7)));
        c_7167 = self.f_mix_939(&self.f_mix_939(&self.f_sandc_973(2, 0.0, f64::NAN), &Arr::of(vec![76.0, 72.0, 136.0]), 0.45), &self.g_SK_6393.r().get(0), (0.3 * (self.g_U_6386.get() + self.g_N_6387.get())));
        p_7169 = ((47 * 128) * 3);
        i_7168 = 0;;
        'l1: while (i_7168 < (128 * 17)) {
            if (l_g_SHD_6496.geti(i_7168) != 0) {
                { let t0 = p_7169; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7167.get(0) - (l_g_fb_5.geti(p_7169) as f64)) * a_7166)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7169 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7167.get(1) - (l_g_fb_5.geti((p_7169 + 1)) as f64)) * a_7166)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7169 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7167.get(2) - (l_g_fb_5.geti((p_7169 + 2)) as f64)) * a_7166)); l_g_fb_5.set(t6, t8);  };
            }
            i_7168 = i_7168 + 1; p_7169 = (p_7169 + 3);;
        }
    }

    fn f_sandRun_1053(&self, front_7336: i64) {
        let mut a_7337: f64 = f64::NAN;
        let mut i_7338: i64 = 0;
        let mut j_7339: i64 = 0;
        let mut x_7340: f64 = f64::NAN;
        let mut y_7341: i64 = 0;
        let mut L_7342: i64 = 0;
        let mut c_7343: Arr<f64> = <Arr<f64>>::u();
        let mut s_7344: f64 = f64::NAN;
        a_7337 = (((if (front_7336 != 0) { 0.75 } else { 1.0 }) * self.f_clamp_936_0(((self.g_WD_6400.get() - 0.55) * 1.7), 0, 1)) * self.g_DRY_6414.get());
        s_7344 = self.g_w1_6391.r().d[2].get();
        if (a_7337 < 0.03) {
            return;
        }
        c_7343 = self.f_mix_939(&self.f_sandc_973(3, 0.0, f64::NAN), &self.g_SK_6393.r().get(2), 0.45);;
        i_7338 = (if (front_7336 != 0) { 0 } else { 1 });;
        'l1: while ((i_7338 as f64) < (12.0 + (9.0 * s_7344))) {
            'c1: {
                if ((if (front_7336 != 0) { (i_7338 % 5) } else { (!((i_7338 % 5) != 0) as i64) }) != 0) {
                    break 'c1;
                }
                L_7342 = (16 + i64f(m::floor((self.f_hsh_938_1((i_7338 * 3)) * 26.0))));;
                x_7340 = (self.f_wrap_951_1((((self.f_hsh_938_1((i_7338 * 7)) * 190.0) + (self.g_S_6388.r().d[13].get() * (1.0 + (0.5 * self.f_hsh_938_1((i_7338 * 5)))))) - self.g_CX_6413.get()), 190) - 40.0);;
                y_7341 = ((49 + ((i_7338 * 5) % 14)) - (if ((s_7344 > 0.3) && (i_7338 > 12)) { 8 } else { 0 }));;
                j_7339 = 0;;
                'l2: while (j_7339 < L_7342) {
                    self.f_hl_943_0(i64f(m::round((x_7340 + (j_7339 as f64)))), i64f(m::round(((y_7341 as f64) + (1.2 * m::sin((((x_7340 + (j_7339 as f64)) * 0.09) + (i_7338 as f64))))))), 2, &c_7343, ((a_7337 * (0.55 + (0.2 * s_7344))) * m::sin((((j_7339 as f64) / (L_7342 as f64)) * 3.141592653589793))));
                    j_7339 = (j_7339 + 2);;
                }
            }
            i_7338 = i_7338 + 1;
        }
    }

    fn f_drifts_1064(&self, front_7439: i64) {
        let mut i_7440: i64 = 0;
        let mut q_7441: R<S16> = <R<S16>>::u();
        let mut x_7442: i64 = 0;
        let mut u_7443: i64 = 0;
        let mut h_7444: f64 = f64::NAN;
        let mut k_7445: i64 = 0;
        let mut l_7446: Arr<f64> = <Arr<f64>>::u();
        let mut m_7447: Arr<f64> = <Arr<f64>>::u();
        let mut s_7448: Arr<f64> = <Arr<f64>>::u();
        let mut g_7449: f64 = f64::NAN;
        let mut h_2_10606: i64 = 0;
        l_7446 = self.f_mix_939(&self.f_sandc_973(3, 0.0, f64::NAN), &Arr::of(vec![255.0, 251.0, 232.0]), 0.3);
        m_7447 = self.f_mix_939(&self.f_sandc_973(3, 0.0, f64::NAN), &self.f_sandc_973(0, 0.0, f64::NAN), 0.4);
        s_7448 = self.f_mix_939(&self.f_sandc_973(2, 0.0, f64::NAN), &self.f_sandc_973(1, 0.0, f64::NAN), 0.15);
        i_7440 = 0;;
        'l1: while (i_7440 < self.g_S_6388.r().df_.r().len()) {
            'c1: {
                q_7441 = self.g_S_6388.r().df_.r().get(i_7440);;
                x_7442 = i64f(m::round((q_7441.x_.get() - self.g_CX_6413.get())));;
                if (((q_7441.g_.get() < 0.04) || (x_7442 < (-40))) || (x_7442 > (128 + 40))) {
                    break 'c1;
                }
                g_7449 = (q_7441.g_.get() * q_7441.s_.get());;
                u_7443 = (-30);;
                'l2: while (u_7443 < 20) {
                    'c2: {
                        if (front_7439 != 0) {
                            h_7444 = (if ((u_7443 < (-12)) || (u_7443 > 19)) { 0.0 } else { (((g_7449 * self.f_poly_950_1(&Arr::<[f64; 2]>::of(vec![[-12.0, 1.0], [-6.0, 3.0], [1.0, 4.6], [6.0, 3.2], [12.0, 1.6], [19.0, 0.6]]), ((u_7443 as f64) + (3.0 * self.f_hsh_938_1((i_7440 * 3)))))) + (1.4 * self.f_n1_949_0(((u_7443 as f64) / 3.4), (7 + i_7440)))) - 0.7) });;
                        } else {
                            h_7444 = (if (u_7443 < (-7)) { ((15.0 * g_7449) * m::pow((((u_7443 + 30) as f64) / 23.0), 1.6)) } else { ((15.0 * g_7449) * m::max(0.0, (1.0 - (((u_7443 + 7) as f64) / 9.0)))) });;
                            h_7444 = (h_7444 + (self.f_n1_949_0(((u_7443 as f64) / 5.0), (9 + i_7440)) - 0.5));;
                        }
                        h_2_10606 = i64f(m::round(h_7444));;
                        if (h_2_10606 < 1) {
                            break 'c2;
                        }
                        self.f_vl_944_1((x_7442 + u_7443), (58 - h_2_10606), h_2_10606, &(if ((u_7443 < (-7)) || (front_7439 != 0)) { m_7447.clone() } else { s_7448.clone() }), f64::NAN);
                        self.f_px_942_2((x_7442 + u_7443), (58 - h_2_10606), &l_7446, f64::NAN);
                        if ((!(front_7439 != 0) && (h_2_10606 > 3)) && (u_7443 < (-7))) {
                            k_7445 = i64f(m::round(((h_2_10606 as f64) * 0.35)));;
                            self.f_vl_944_1((x_7442 + u_7443), (58 - k_7445), k_7445, &self.f_mix_939(&m_7447, &s_7448, 0.5), f64::NAN);
                            if ((h_2_10606 > 6) && ((i32i((u_7443 + (i_7440 * 3))) & i32i(3)) == 0)) {
                                self.f_px_942_2((x_7442 + u_7443), ((58 - h_2_10606) + 3), &self.f_mix_939(&m_7447, &s_7448, 0.4), f64::NAN);
                            }
                        }
                        if ((front_7439 != 0) && (h_2_10606 > 2)) {
                            self.f_hl_943_0((x_7442 + u_7443), 57, 1, &self.f_mix_939(&m_7447, &s_7448, 0.6), f64::NAN);
                        }
                    }
                    u_7443 = u_7443 + 1;
                }
            }
            i_7440 = i_7440 + 1;
        }
    }

    fn f_ropes_1087(&self) {
        let mut i_7533: i64 = 0;
        let mut a_7534: R<S19> = <R<S19>>::u();
        let mut b_7535: R<S19> = <R<S19>>::u();
        let mut x0_7536: f64 = f64::NAN;
        let mut y0_7537: f64 = f64::NAN;
        let mut x1_7538: f64 = f64::NAN;
        let mut y1_7539: f64 = f64::NAN;
        let mut n_7540: i64 = 0;
        let mut j_7541: i64 = 0;
        let mut q_7542: f64 = f64::NAN;
        let mut c_7543: Arr<f64> = <Arr<f64>>::u();
        let mut sag_7544: f64 = f64::NAN;
        c_7543 = self.f_R_957(&Arr::of(vec![255.0, 232.0, 192.0]), 0.2);
        i_7533 = 1;;
        'l1: while (i_7533 < 6) {
            'c1: {
                a_7534 = self.g_S_6388.r().a_.r().dg(self.g_BIG_6516.get(i_7533));;
                b_7535 = self.g_S_6388.r().a_.r().dg(self.g_BIG_6516.get((i_7533 - 1)));;
                x0_7536 = ((a_7534.sx_.get() + a_7534.mx_.get()) - 1.0);;
                y0_7537 = (((57.0 + a_7534.dy_.get()) + a_7534.my_.get()) + 1.0);;
                x1_7538 = (b_7535.sx_.get() - (9.0 * (self.g_CAM_6514.dg(b_7535.id_.get())).s_.get()));;
                y1_7539 = (((57.0 + b_7535.dy_.get()) + b_7535.seat_.get()) + 3.0);;
                if ((x1_7538 < 0.0) || (x0_7536 > 128.0)) {
                    break 'c1;
                }
                n_7540 = 1.max(i64f(m::round((x1_7538 - x0_7536))));;
                sag_7544 = self.f_clamp_936_0(((3.5 - ((n_7540 as f64) * 0.02)) + (m::sin(((self.g_t_6389.get() * 1.3) + (i_7533 as f64))) * 0.5)), 1, 4);;
                j_7541 = 0;;
                'l2: while (j_7541 <= n_7540) {
                    q_7542 = ((j_7541 as f64) / (n_7540 as f64));;
                    self.f_px_942_2(i64f(m::round((x0_7536 + (j_7541 as f64)))), 60.min(i64f(m::round(((y0_7537 + ((y1_7539 - y0_7537) * q_7542)) + (((sag_7544 * 4.0) * q_7542) * (1.0 - q_7542)))))), &c_7543, f64::NAN);
                    j_7541 = j_7541 + 1;
                }
            }
            i_7533 = i_7533 + 1;
        }
    }

    fn f_lampAt_1047(&self, x_7302: f64) -> f64 {
        let mut i_7303: i64 = 0;
        let mut l_7304: f64 = f64::NAN;
        let mut d_7305: f64 = f64::NAN;
        let mut q_7306: [f64; 3] = <[f64; 3]>::u();
        l_7304 = 0.0;
        i_7303 = 0;;
        'l1: while (i_7303 < self.g_S_6388.r().lp_.r().len()) {
            q_7306 = self.g_S_6388.r().lp_.r().get(i_7303);;
            d_7305 = (m::abs((q_7306[0] - x_7302)) / 26.0);;
            if (d_7305 < 1.0) {
                l_7304 = m::max(l_7304, ((1.0 - d_7305) * q_7306[2]));;
            }
            i_7303 = i_7303 + 1;
        }
        return (l_7304 * (1.0 - (self.g_D_6385.get() * 0.6)));
    }

    fn f_stamp_1022(&self, X_7137: i64, Y_7138: f64, pal_7139: &Arr<Arr<f64>>, L_7140: f64, snow_7141: f64, late_7142: f64) {
        let l_g_TOPY_6497 = self.g_TOPY_6497.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7143: f64 = f64::NAN;
        let mut j_7144: f64 = f64::NAN;
        let mut v_7145: i64 = 0;
        let mut p_7146: f64 = f64::NAN;
        let mut c_7147: Arr<f64> = <Arr<f64>>::u();
        let mut col_7148: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut top_7149: bool = false;
        let mut sn_7150: i64 = 0;
        let mut w1__7151: Arr<f64> = <Arr<f64>>::u();
        let mut w2__7152: Arr<f64> = <Arr<f64>>::u();
        let mut rx_7153: i64 = 0;
        let mut x_7154: f64 = f64::NAN;
        let mut y_7155: f64 = f64::NAN;
        col_7148 = self.g_COL__6508.clone();
        w1__7151 = self.f_R_957(&Arr::of(vec![250.0, 252.0, 255.0]), L_7140);
        w2__7152 = self.f_R_957(&Arr::of(vec![200.0, 212.0, 244.0]), L_7140);
        rx_7153 = (if tr(late_7142) { (if (X_7137 < self.g_LX_6502.get()) { 1 } else { (-1) }) } else { (if (self.g_N_6387.get() > self.g_U_6386.get()) { 1 } else { (-1) }) });
        col_7148.set_len(0.0);
        i_7143 = self.g_fx0_6498.get();;
        'l1: while (i_7143 <= self.g_fx1_6499.get()) {
            'c1: {
                x_7154 = (((X_7137 as f64) + i_7143) - 34.0);;
                if ((x_7154 < 0.0) || (x_7154 >= 128.0)) {
                    break 'c1;
                }
                top_7149 = true;;
                sn_7150 = 0;;
                j_7144 = self.g_fy0_6500.get();;
                'l2: while (j_7144 <= self.g_fy1_6501.get()) {
                    'c2: {
                        v_7145 = self.g_FB__6495.r().getif(((j_7144 * 76.0) + i_7143));;
                        if !(v_7145 != 0) {
                            break 'c2;
                        }
                        y_7155 = ((Y_7138 + j_7144) - 54.0);;
                        if ((y_7155 < 0.0) || (y_7155 >= 64.0)) {
                            top_7149 = false;;
                            break 'c2;
                        }
                        c_7147 = { let t0 = col_7148.get(v_7145); if t0.some() { t0 } else { { let t1 = v_7145; let t2 = self.f_R_957(&pal_7139.get(v_7145), L_7140); col_7148.set(t1, t2.clone()); t2 } } };;
                        if (((self.g_RIA_6404.get() > 0.05) && (v_7145 != 7)) && (!(self.g_FB__6495.r().getif((((j_7144 * 76.0) + i_7143) + (rx_7153 as f64))) != 0) || ((self.g_RIA_6404.get() > 0.4) && !(self.g_FB__6495.r().getif((((j_7144 - 1.0) * 76.0) + i_7143)) != 0)))) {
                            c_7147 = self.f_mix_939(&c_7147, &self.g_RIM_6403.get(), (self.g_RIA_6404.get() * 0.75));;
                        }
                        if ((self.g_TOPL_6410.get() > 0.03) && !(self.g_FB__6495.r().getif((((j_7144 - 1.0) * 76.0) + i_7143)) != 0)) {
                            c_7147 = self.f_mix_939(&c_7147, &Arr::of(vec![255.0, 255.0, 255.0]), self.g_TOPL_6410.get());;
                        }
                        if top_7149 {
                            if (y_7155 < (l_g_TOPY_6497.getif(x_7154) as f64)) {
                                l_g_TOPY_6497.setf(x_7154, y_7155);;
                            }
                            if ((snow_7141 > 0.1) && (j_7144 < ((54 - 8) as f64))) {
                                sn_7150 = (if (i_7143 < ((34 + 12) as f64)) { i64f(m::round((snow_7141 * (3.2 + (1.6 * self.f_hsh_938_1((i32f(i_7143) >> (1 & 31)))))))) } else { 1 });;
                            }
                            top_7149 = false;;
                        }
                        if ((sn_7150 > 0) && (v_7145 != 7)) {
                            c_7147 = (if ((sn_7150 > 1) || (snow_7141 < 0.5)) { w1__7151.clone() } else { w2__7152.clone() });;
                            sn_7150 = sn_7150 - 1;
                        }
                        p_7146 = (((y_7155 * 128.0) + x_7154) * 3.0);;
                        l_g_fb_5.setf(p_7146, c_7147.get(0));;
                        l_g_fb_5.setf((p_7146 + 1.0), c_7147.get(1));;
                        l_g_fb_5.setf((p_7146 + 2.0), c_7147.get(2));;
                    }
                    j_7144 = j_7144 + 1.0;
                }
            }
            i_7143 = i_7143 + 1.0;
        }
    }

    fn f_px_942_6(&self, x_6583: f64, y_6584: i64, c_6585: &Arr<f64>, a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585.clone();
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = i64f(m::floor(x_6583));;
        y_2_10185 = y_6584;;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585.get(0));;
            l_g_fb_5.set((p_6587 + 1), c_6585.get(1));;
            l_g_fb_5.set((p_6587 + 2), c_6585.get(2));;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585.get(0) - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585.get(1) - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585.get(2) - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_wake_1016(&self, x_7103: f64, w_7104: i64) {
        let mut c_7105: Arr<f64> = <Arr<f64>>::u();
        let mut i_7106: i64 = 0;
        let mut q_7107: f64 = f64::NAN;
        if (((self.g_fld_6407.get() < 0.3) || (x_7103 < self.g_BED0_6411.get())) || (x_7103 > self.g_BED1_6412.get())) {
            return;
        }
        c_7105 = self.f_floodC_1014().get(2);
        q_7107 = ((self.g_t_6389.get() * 3.0) + x_7103);
        self.f_hl_943_4(((x_7103 - ((i32i(w_7104) >> (1 & 31)) as f64)) - 1.0), 54, (w_7104 + 2), &c_7105, f64::NAN);
        i_7106 = 1;;
        'l1: while (i_7106 < 4) {
            self.f_hl_943_4((((x_7103 - ((i32i(w_7104) >> (1 & 31)) as f64)) - 2.0) - ((i_7106 * 2) as f64)), (54 + i_7106), 3, &c_7105, (0.9 - ((i_7106 as f64) * 0.18)));
            self.f_hl_943_4(((x_7103 + ((i32i(w_7104) >> (1 & 31)) as f64)) + (i_7106 as f64)), (54 + i_7106), 2, &c_7105, (0.9 - ((i_7106 as f64) * 0.2)));
            i_7106 = i_7106 + 1;
        }
        self.f_px_942_6(((x_7103 + ((i32i(w_7104) >> (1 & 31)) as f64)) + 1.0), (52 - i64f(m::round((m::abs(m::sin(q_7107)) * 1.5)))), &c_7105, f64::NAN);
        self.f_px_942_6(((x_7103 - ((i32i(w_7104) >> (1 & 31)) as f64)) - 2.0), (53 - i64f(m::round((m::abs(m::cos(q_7107)) * 1.5)))), &c_7105, f64::NAN);
    }

    fn f_vl_944_3(&self, x_6593: i64, y_6594: f64, h_6595: i64, c_6596: &Arr<f64>, a_6597: f64) {
        self.f_rect_941_5(x_6593, y_6594, 1, h_6595, &c_6596, a_6597);
    }

    fn f_rect_941_6(&self, x_6567: i64, y_6568: f64, w_6569: i64, h_6570: i64, c_6571: [f64; 3], a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571;
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (x_6567 as f64);
        y0_6574 = (i64f(m::floor(y_6568)) as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571[0];
        g_6581 = c_6571[1];
        b_6582 = c_6571[2];
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_px_942_7(&self, x_6583: i64, y_6584: f64, c_6585: [f64; 3], a_6586: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6585 = c_6585;
        let mut p_6587: i64 = 0;
        let mut x_2_10184: i64 = 0;
        let mut y_2_10185: i64 = 0;
        x_2_10184 = x_6583;;
        y_2_10185 = i64f(m::floor(y_6584));;
        if (((((x_2_10184 as f64) < self.g_clip_6.x0_.get()) || ((x_2_10184 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_10185 as f64) < self.g_clip_6.y0_.get())) || ((y_2_10185 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6587 = (((y_2_10185 * 128) + x_2_10184) * 3);
        if (a_6586.is_nan() || (a_6586 >= 1.0)) {
            l_g_fb_5.set(p_6587, c_6585[0]);;
            l_g_fb_5.set((p_6587 + 1), c_6585[1]);;
            l_g_fb_5.set((p_6587 + 2), c_6585[2]);;
        } else {
            if (a_6586 > 0.0) {
                { let t0 = p_6587; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6585[0] - (l_g_fb_5.geti(p_6587) as f64)) * a_6586)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6587 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6585[1] - (l_g_fb_5.geti((p_6587 + 1)) as f64)) * a_6586)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6587 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6585[2] - (l_g_fb_5.geti((p_6587 + 2)) as f64)) * a_6586)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_lantern_1051(&self, x_7321: f64, y_7322: f64) {
        let mut f_7323: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10508: i64 = 0;
        f_7323 = self.f_R_957(&Arr::of(vec![88.0, 64.0, 92.0]), 0.0);
        x_2_10508 = i64f(m::round(x_7321));;
        self.f_vl_944_3(x_2_10508, (y_7322 - 3.0), 2, &f_7323, f64::NAN);
        self.f_hl_943_3((x_2_10508 - 1), (y_7322 - 1.0), 3, &f_7323, f64::NAN);
        self.f_rect_941_6((x_2_10508 - 1), y_7322, 3, 3, [255.0, 240.0, 160.0], f64::NAN);
        self.f_px_942_7((x_2_10508 - 1), (y_7322 + 1.0), [255.0, 200.0, 80.0], f64::NAN);
        self.f_px_942_7((x_2_10508 + 1), (y_7322 + 2.0), [255.0, 200.0, 80.0], f64::NAN);
        self.f_hl_943_3((x_2_10508 - 1), (y_7322 + 3.0), 3, &f_7323, f64::NAN);
    }

    fn f_glow_947_1(&self, cx_6619: f64, cy_6620: f64, r_6621: i64, col_6622: &Arr<f64>, a_6623: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut d_6626: i64 = 0;
        let mut x_6627: i64 = 0;
        let mut y_6628: i64 = 0;
        let mut p_6629: i64 = 0;
        let mut r2_6630: i64 = 0;
        let mut cx_2_10192: i64 = 0;
        let mut cy_2_10193: i64 = 0;
        let mut col_2_10194: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_10198: f64 = f64::NAN;
        if (a_6623 < 0.02) {
            return;
        }
        col_2_10194 = self.f_C_1(&col_6622);;
        cx_2_10192 = i64f(m::round(cx_6619));;
        cy_2_10193 = i64f(m::round(cy_6620));;
        r2_6630 = (r_6621 * r_6621);
        j_6625 = (-r_6621);;
        'l1: while (j_6625 <= r_6621) {
            'c1: {
                y_6628 = (cy_2_10193 + j_6625);;
                if ((y_6628 < 0) || (y_6628 >= 64)) {
                    break 'c1;
                }
                i_6624 = (-r_6621);;
                'l2: while (i_6624 <= r_6621) {
                    'c2: {
                        x_6627 = (cx_2_10192 + i_6624);;
                        d_6626 = ((i_6624 * i_6624) + (j_6625 * j_6625));;
                        if (((d_6626 > r2_6630) || (x_6627 < 0)) || (x_6627 >= 128)) {
                            break 'c2;
                        }
                        d_2_10198 = (a_6623 * (1.0 - (m::sqrt((d_6626 as f64)) / (r_6621 as f64))));;
                        p_6629 = (((y_6628 * 128) + x_6627) * 3);;
                        l_g_fb_5.set(p_6629, m::min(255.0, ((l_g_fb_5.geti(p_6629) as f64) + (col_2_10194.get(0) * d_2_10198))));;
                        l_g_fb_5.set((p_6629 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6629 + 1)) as f64) + (col_2_10194.get(1) * d_2_10198))));;
                        l_g_fb_5.set((p_6629 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6629 + 2)) as f64) + (col_2_10194.get(2) * d_2_10198))));;
                    }
                    i_6624 = i_6624 + 1;
                }
            }
            j_6625 = j_6625 + 1;
        }
    }

    fn f_addp_1048(&self, x_7307: i64, y_7308: i64, r_7309: i64, g_7310: i64, b_7311: i64, a_7312: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut p_7313: i64 = 0;
        if ((((x_7307 < 0) || (x_7307 >= 128)) || (y_7308 < 0)) || (y_7308 >= 64)) {
            return;
        }
        p_7313 = (((y_7308 * 128) + x_7307) * 3);
        l_g_fb_5.set(p_7313, m::min(255.0, ((l_g_fb_5.geti(p_7313) as f64) + ((r_7309 as f64) * a_7312))));;
        l_g_fb_5.set((p_7313 + 1), m::min(255.0, ((l_g_fb_5.geti((p_7313 + 1)) as f64) + ((g_7310 as f64) * a_7312))));;
        l_g_fb_5.set((p_7313 + 2), m::min(255.0, ((l_g_fb_5.geti((p_7313 + 2)) as f64) + ((b_7311 as f64) * a_7312))));;
    }

    fn f_groundPool_1049(&self, x_7314: f64, w_7315: i64, a_7316: f64) {
        let mut y_7317: i64 = 0;
        let mut i_7318: i64 = 0;
        let mut h_7319: f64 = f64::NAN;
        y_7317 = 50;;
        'l1: while (y_7317 < 63) {
            h_7319 = ((w_7315 as f64) * m::sqrt(m::max(0.0, (1.0 - m::sq((((y_7317 - 57) as f64) / 7.5))))));;
            i_7318 = i64f(m::ceil((-h_7319)));;
            'l2: while ((i_7318 as f64) <= h_7319) {
                self.f_addp_1048(i64f(m::round((x_7314 + (i_7318 as f64)))), y_7317, 255, 176, 84, ((a_7316 * (1.0 - ((i_7318.abs() as f64) / (h_7319 + 1.0)))) * 0.62));
                i_7318 = i_7318 + 1;
            }
            y_7317 = y_7317 + 1;
        }
    }

    fn f_rect_941_7(&self, x_6567: f64, y_6568: f64, w_6569: i64, h_6570: i64, c_6571: [f64; 3], a_6572: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6571 = c_6571;
        let mut x0_6573: f64 = f64::NAN;
        let mut y0_6574: f64 = f64::NAN;
        let mut x1_6575: f64 = f64::NAN;
        let mut y1_6576: f64 = f64::NAN;
        let mut i_6577: f64 = f64::NAN;
        let mut j_6578: f64 = f64::NAN;
        let mut p_6579: f64 = f64::NAN;
        let mut r_6580: f64 = f64::NAN;
        let mut g_6581: f64 = f64::NAN;
        let mut b_6582: f64 = f64::NAN;
        let mut j_2_10178: f64 = f64::NAN;
        let mut i_3_10181: f64 = f64::NAN;
        let mut p_3_10183: f64 = f64::NAN;
        x0_6573 = (i64f(m::floor(x_6567)) as f64);
        y0_6574 = (i64f(m::floor(y_6568)) as f64);
        x1_6575 = (x0_6573 + (w_6569 as f64));
        y1_6576 = (y0_6574 + (h_6570 as f64));
        r_6580 = c_6571[0];
        g_6581 = c_6571[1];
        b_6582 = c_6571[2];
        if (x0_6573 < self.g_clip_6.x0_.get()) {
            x0_6573 = self.g_clip_6.x0_.get();;
        }
        if (y0_6574 < self.g_clip_6.y0_.get()) {
            y0_6574 = self.g_clip_6.y0_.get();;
        }
        if (x1_6575 > self.g_clip_6.x1_.get()) {
            x1_6575 = self.g_clip_6.x1_.get();;
        }
        if (y1_6576 > self.g_clip_6.y1_.get()) {
            y1_6576 = self.g_clip_6.y1_.get();;
        }
        if (a_6572.is_nan() || (a_6572 >= 1.0)) {
            j_6578 = y0_6574;;
            'l1: while (j_6578 < y1_6576) {
                i_6577 = x0_6573;; p_6579 = (((j_6578 * 128.0) + x0_6573) * 3.0);;
                'l2: while (i_6577 < x1_6575) {
                    l_g_fb_5.setf(p_6579, r_6580);;
                    l_g_fb_5.setf((p_6579 + 1.0), g_6581);;
                    l_g_fb_5.setf((p_6579 + 2.0), b_6582);;
                    i_6577 = i_6577 + 1.0; p_6579 = (p_6579 + 3.0);;
                }
                j_6578 = j_6578 + 1.0;
            }
        } else {
            if (a_6572 > 0.0) {
                j_2_10178 = y0_6574;;
                'l3: while (j_2_10178 < y1_6576) {
                    i_3_10181 = x0_6573;; p_3_10183 = (((j_2_10178 * 128.0) + x0_6573) * 3.0);;
                    'l4: while (i_3_10181 < x1_6575) {
                        { let t0 = p_3_10183; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6580 - (l_g_fb_5.getif(p_3_10183) as f64)) * a_6572)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_10183 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6581 - (l_g_fb_5.getif((p_3_10183 + 1.0)) as f64)) * a_6572)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_10183 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6582 - (l_g_fb_5.getif((p_3_10183 + 2.0)) as f64)) * a_6572)); l_g_fb_5.setf(t6, t8);  };
                        i_3_10181 = i_3_10181 + 1.0; p_3_10183 = (p_3_10183 + 3.0);;
                    }
                    j_2_10178 = j_2_10178 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_5(&self, x_6588: f64, y_6589: f64, w_6590: i64, c_6591: [f64; 3], a_6592: f64) {
        self.f_rect_941_7(x_6588, y_6589, w_6590, 1, c_6591, a_6592);
    }

    fn f_puffs_1088(&self) {
        let mut m_7545: i64 = 0;
        let mut a_7546: R<S19> = <R<S19>>::u();
        let mut q_7547: f64 = f64::NAN;
        let mut i_7548: i64 = 0;
        let mut c_7549: Arr<f64> = <Arr<f64>>::u();
        let mut cold_7550: f64 = f64::NAN;
        let mut x_7551: f64 = f64::NAN;
        let mut y_7552: f64 = f64::NAN;
        let mut q_3_10663: f64 = f64::NAN;
        let mut x_3_10665: f64 = f64::NAN;
        let mut y_3_10667: f64 = f64::NAN;
        cold_7550 = m::max(m::max(m::max(self.g_w1_6391.r().d[11].get(), self.g_w1_6391.r().d[8].get()), (self.g_w1_6391.r().d[6].get() * 0.6)), ((self.g_N_6387.get() * 0.5) * self.g_w1_6391.r().d[3].get()));
        m_7545 = 0;;
        'l1: while (m_7545 < 7) {
            'c1: {
                a_7546 = self.g_S_6388.r().a_.r().dg(self.g_CID_6515.get(m_7545));;
                if ((a_7546.sx_.get() < -30.0) || (a_7546.sx_.get() > 150.0)) {
                    break 'c1;
                }
                if (cold_7550 > 0.1) {
                    q_7547 = self.f_wrap_951_1(((self.g_t_6389.get() * 0.34) + ((m_7545 as f64) * 0.37)), 1);;
                    if (q_7547 < 0.6) {
                        x_7551 = ((((a_7546.sx_.get() + a_7546.nx_.get()) + 1.0) + (q_7547 * 6.0)) + ((self.g_WD_6400.get() * q_7547) * 9.0));;
                        y_7552 = ((((57.0 + a_7546.dy_.get()) + a_7546.my_.get()) + 1.0) - (q_7547 * 4.0));;
                        self.f_hl_943_5(x_7551, y_7552, (2 + i64f(m::round((q_7547 * 3.0)))), [255.0, 255.0, 255.0], ((cold_7550 * 0.55) * (1.0 - (q_7547 / 0.6))));
                        self.f_hl_943_5((x_7551 + 1.0), (y_7552 - 1.0), (1 + i64f(m::round((q_7547 * 3.0)))), [255.0, 255.0, 255.0], ((cold_7550 * 0.4) * (1.0 - (q_7547 / 0.6))));
                    }
                }
                if (a_7546.shk_.get() > 0.0) {
                    c_7549 = (if (a_7546.sk0_.get() == 1.0) { self.f_sandc_973(3, 0.0, f64::NAN) } else { (if (a_7546.sk0_.get() == 2.0) { self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6) }) });;
                    i_7548 = 0;;
                    'l2: while (i_7548 < 18) {
                        'c2: {
                            q_3_10663 = ((1.5 - a_7546.shk_.get()) - (self.f_hsh_938_0(((i_7548 as f64) * 3.3)) * 0.7));;
                            if ((q_3_10663 < 0.0) || (q_3_10663 > 0.75)) {
                                break 'c2;
                            }
                            x_3_10665 = ((a_7546.sx_.get() - 11.0) + (self.f_hsh_938_0(((i_7548 as f64) * 7.1)) * 24.0));;
                            y_3_10667 = ((((57.0 + a_7546.dy_.get()) + a_7546.seat_.get()) - 2.0) - (4.0 * self.f_hsh_938_0(((i_7548 as f64) * 2.2))));;
                            x_3_10665 = (x_3_10665 + (((self.f_hsh_938_0(((i_7548 as f64) * 5.7)) - 0.5) * 34.0) * q_3_10663));;
                            y_3_10667 = (y_3_10667 + ((-26.0 * q_3_10663) + ((62.0 * q_3_10663) * q_3_10663)));;
                            self.f_px_942_3(x_3_10665, y_3_10667, &c_7549, f64::NAN);
                            if ((i_7548 % 3) == 0) {
                                self.f_px_942_3((x_3_10665 + 1.0), y_3_10667, &c_7549, f64::NAN);
                            }
                        }
                        i_7548 = i_7548 + 1;
                    }
                }
            }
            m_7545 = m_7545 + 1;
        }
    }

    fn f_mirror_1063(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7431: f64 = f64::NAN;
        let mut y_7432: i64 = 0;
        let mut x_7433: i64 = 0;
        let mut p_7434: i64 = 0;
        let mut q_7435: i64 = 0;
        let mut so_7436: i64 = 0;
        a_7431 = self.f_clamp_936_3(((((self.g_wet_6408.get() * 0.4) * (1.0 - self.g_fld_6407.get())) + (self.g_fld_6407.get() * 0.32)) + (self.g_slu_6406.get() * 0.12)), 0, 0.6);
        if (a_7431 < 0.05) {
            return;
        }
        y_7432 = 59;;
        'l1: while (y_7432 < 64) {
            so_7436 = i64f(m::round((m::sin((((y_7432 as f64) * 1.9) + (self.g_t_6389.get() * 1.6))) * (0.5 + self.g_fld_6407.get()))));;
            x_7433 = 2;;
            'l2: while (x_7433 < 126) {
                q_7435 = (((((58 - ((y_7432 - 58) * 3)) * 128) + x_7433) + so_7436) * 3);;
                p_7434 = (((y_7432 * 128) + x_7433) * 3);;
                { let t0 = p_7434; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(q_7435) - l_g_fb_5.geti(p_7434)) as f64) * a_7431)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7434 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((q_7435 + 1)) - l_g_fb_5.geti((p_7434 + 1))) as f64) * a_7431)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7434 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((q_7435 + 2)) - l_g_fb_5.geti((p_7434 + 2))) as f64) * a_7431)); l_g_fb_5.set(t6, t8);  };
                x_7433 = x_7433 + 1;
            }
            y_7432 = y_7432 + 1;
        }
    }

    fn f_veil_1060(&self, a_7403: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7404: i64 = 0;
        let mut y_7405: i64 = 0;
        let mut p_7406: i64 = 0;
        let mut v_7407: f64 = f64::NAN;
        let mut c_7408: Arr<f64> = <Arr<f64>>::u();
        let mut s_7409: i64 = 0;
        let mut r_7410: i64 = 0;
        let mut o_7411: i64 = 0;
        let mut v_2_10588: f64 = f64::NAN;
        if (a_7403 < 0.02) {
            return;
        }
        if !self.g_NM_6536.get().some() {
            self.f_growNoise_1055();
        }
        c_7408 = self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.45);
        s_7409 = i64f(m::floor((self.g_t_6389.get() * 46.0)));
        y_7405 = 26;;
        'l1: while (y_7405 < 64) {
            r_7410 = ((i32i((i32i((y_7405 * 3)) >> (1 & 31))) & i32i(63)) * 256);;
            o_7411 = (s_7409 - ((i32i(y_7405) >> (1 & 31)) * 3));;
            x_7404 = 0;; p_7406 = ((y_7405 * 128) * 3);;
            'l2: while (x_7404 < 128) {
                v_7407 = self.g_NM_6536.r().get((r_7410 + (i32i((i32i((x_7404 - o_7411)) >> (1 & 31))) & i32i(255))));;
                v_2_10588 = (if (v_7407 < 0.44) { 0.06 } else { (if (v_7407 < 0.58) { 0.2 } else { 0.34 }) });;
                v_2_10588 = (v_2_10588 * (a_7403 * m::min(1.0, (((y_7405 - 25) as f64) / 8.0))));;
                { let t0 = p_7406; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7408.get(0) - (l_g_fb_5.geti(p_7406) as f64)) * v_2_10588)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7406 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7408.get(1) - (l_g_fb_5.geti((p_7406 + 1)) as f64)) * v_2_10588)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7406 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7408.get(2) - (l_g_fb_5.geti((p_7406 + 2)) as f64)) * v_2_10588)); l_g_fb_5.set(t6, t8);  };
                x_7404 = x_7404 + 1; p_7406 = (p_7406 + 3);;
            }
            y_7405 = y_7405 + 1;
        }
    }

    fn f_vl_944_4(&self, x_6593: f64, y_6594: f64, h_6595: i64, c_6596: &Arr<f64>, a_6597: f64) {
        self.f_rect_941_4(x_6593, y_6594, 1, h_6595, &c_6596, a_6597);
    }

    fn f_falling_1052(&self) {
        let l_g_TOPY_6497 = self.g_TOPY_6497.sl();
        let mut i_7324: i64 = 0;
        let mut q_7325: f64 = f64::NAN;
        let mut n_7326: i64 = 0;
        let mut x_7327: f64 = f64::NAN;
        let mut y_7328: f64 = f64::NAN;
        let mut a_7329: f64 = f64::NAN;
        let mut c_7330: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7331: Arr<f64> = <Arr<f64>>::u();
        let mut j_7332: i64 = 0;
        let mut sf_7333: i64 = 0;
        let mut v_7334: f64 = f64::NAN;
        let mut X_7335: i64 = 0;
        let mut a_2_10509: f64 = f64::NAN;
        let mut a_3_10510: f64 = f64::NAN;
        let mut a_4_10511: f64 = f64::NAN;
        let mut a_5_10512: f64 = f64::NAN;
        let mut a_6_10513: f64 = f64::NAN;
        let mut i_2_10514: i64 = 0;
        let mut i_3_10515: i64 = 0;
        let mut i_4_10516: i64 = 0;
        let mut i_5_10517: i64 = 0;
        let mut i_6_10518: i64 = 0;
        let mut i_7_10519: i64 = 0;
        let mut q_3_10521: f64 = f64::NAN;
        let mut q_4_10522: f64 = f64::NAN;
        let mut q_5_10523: f64 = f64::NAN;
        let mut q_6_10524: f64 = f64::NAN;
        let mut q_7_10525: f64 = f64::NAN;
        let mut q_8_10526: f64 = f64::NAN;
        let mut n_3_10528: i64 = 0;
        let mut n_4_10529: i64 = 0;
        let mut n_5_10530: i64 = 0;
        let mut n_6_10531: i64 = 0;
        let mut n_7_10532: i64 = 0;
        let mut x_3_10534: f64 = f64::NAN;
        let mut x_4_10535: i64 = 0;
        let mut x_5_10536: f64 = f64::NAN;
        let mut x_6_10537: f64 = f64::NAN;
        let mut x_7_10538: f64 = f64::NAN;
        let mut x_8_10539: i64 = 0;
        let mut y_3_10541: f64 = f64::NAN;
        let mut y_4_10542: i64 = 0;
        let mut y_5_10543: f64 = f64::NAN;
        let mut y_6_10544: i64 = 0;
        let mut y_7_10545: f64 = f64::NAN;
        let mut y_8_10546: i64 = 0;
        let mut j_3_10548: f64 = f64::NAN;
        let mut j_4_10549: f64 = f64::NAN;
        c_7330 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7331 = self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        a_7329 = self.g_pr_6392.r().d[2].get();;
        i_7324 = 0;;
        'l1: while ((i_7324 as f64) < (40.0 * a_7329)) {
            q_7325 = (self.g_t_6389.get() + self.f_hsh_938_0(((i_7324 as f64) * 3.1)));;
            n_7326 = i64f(m::floor(q_7325));;
            q_7325 = (q_7325 - (n_7326 as f64));;
            x_7327 = (((self.f_hsh_938_0((((i_7324 as f64) * 5.3) + ((n_7326 as f64) * 1.7))) * 142.0) - 14.0) + (q_7325 * 12.0));;
            y_7328 = (q_7325 * 66.0);;
            j_7332 = 0;;
            'l2: while (j_7332 < 3) {
                self.f_vl_944_4((x_7327 - ((j_7332 as f64) * 0.5)), (y_7328 - ((j_7332 * 2) as f64)), 2, &(if ((i32i(i_7324) & i32i(1)) != 0) { c_7330.clone() } else { c2_7331.clone() }), (0.62 - ((j_7332 as f64) * 0.14)));
                j_7332 = j_7332 + 1;
            }
            i_7324 = i_7324 + 1;
        }
        a_2_10509 = self.g_pr_6392.r().d[1].get();;
        i_2_10514 = 0;;
        'l3: while ((i_2_10514 as f64) < (66.0 * a_2_10509)) {
            q_3_10521 = ((self.g_t_6389.get() * 1.55) + self.f_hsh_938_0(((i_2_10514 as f64) * 3.1)));;
            n_3_10528 = i64f(m::floor(q_3_10521));;
            q_3_10521 = (q_3_10521 - (n_3_10528 as f64));;
            x_3_10534 = (self.f_hsh_938_0((((i_2_10514 as f64) * 5.3) + ((n_3_10528 as f64) * 1.7))) * 128.0);;
            y_3_10541 = ((q_3_10521 * 74.0) - 10.0);;
            self.f_vl_944_4(x_3_10534, y_3_10541, 9, &(if ((i32i(i_2_10514) & i32i(1)) != 0) { c_7330.clone() } else { c2_7331.clone() }), 0.48);
            i_2_10514 = i_2_10514 + 1;
        }
        a_3_10510 = m::max(self.g_pr_6392.r().d[1].get(), (self.g_pr_6392.r().d[2].get() * 0.35));;
        if (a_3_10510 > 0.05) {
            i_3_10515 = 0;;
            'l4: while ((i_3_10515 as f64) < (36.0 * a_3_10510)) {
                'c4: {
                    q_4_10522 = ((self.g_t_6389.get() * 1.3) + self.f_hsh_938_0(((i_3_10515 as f64) * 4.3)));;
                    n_4_10529 = i64f(m::floor(q_4_10522));;
                    q_4_10522 = (q_4_10522 - (n_4_10529 as f64));;
                    x_4_10535 = i64f(m::floor((self.f_hsh_938_0((((i_3_10515 as f64) * 3.3) + ((n_4_10529 as f64) * 2.3))) * 128.0)));;
                    if (((i_3_10515 % 3) == 0) && (l_g_TOPY_6497.geti(x_4_10535) < 60)) {
                        if (q_4_10522 < 0.4) {
                            self.f_px_942_2(((x_4_10535 - 1) - i64f(m::round((q_4_10522 * 4.0)))), ((l_g_TOPY_6497.geti(x_4_10535) - 1) - i64f(m::round((q_4_10522 * 3.0)))), &c_7330, 0.8);
                            self.f_px_942_2(((x_4_10535 + 1) + i64f(m::round((q_4_10522 * 4.0)))), ((l_g_TOPY_6497.geti(x_4_10535) - 1) - i64f(m::round((q_4_10522 * 2.0)))), &c_7330, 0.8);
                        }
                        break 'c4;
                    }
                    y_4_10542 = (50 + i64f(m::floor((self.f_hsh_938_0((((i_3_10515 as f64) * 7.1) + ((n_4_10529 as f64) * 1.7))) * 13.0))));;
                    if ((y_4_10542 < 58) && ((l_g_TOPY_6497.geti(x_4_10535) < 60) || (self.g_fld_6407.get() < 0.5))) {
                        break 'c4;
                    }
                    if (q_4_10522 < 0.3) {
                        self.f_vl_944_1(x_4_10535, (y_4_10542 - 1), 2, &c_7330, 0.8);
                    } else {
                        self.f_hl_943_0(((x_4_10535 - 1) - i64f(m::round((q_4_10522 * 2.0)))), y_4_10542, (3 + i64f(m::round((q_4_10522 * 4.0)))), &c_7330, (0.6 * (1.0 - q_4_10522)));
                    }
                }
                i_3_10515 = i_3_10515 + 1;
            }
        }
        a_4_10511 = self.g_pr_6392.r().d[3].get();;
        i_4_10516 = 0;;
        'l5: while ((i_4_10516 as f64) < (46.0 * a_4_10511)) {
            q_5_10523 = ((self.g_t_6389.get() * (if ((i32i(i_4_10516) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_0(((i_4_10516 as f64) * 3.7)));;
            n_5_10530 = i64f(m::floor(q_5_10523));;
            q_5_10523 = (q_5_10523 - (n_5_10530 as f64));;
            x_5_10536 = (((self.f_hsh_938_0((((i_4_10516 as f64) * 5.9) + ((n_5_10530 as f64) * 1.3))) * 148.0) - 22.0) + (q_5_10523 * 22.0));;
            y_5_10543 = (q_5_10523 * 62.0);;
            if ((i32i(i_4_10516) & i32i(1)) != 0) {
                self.f_vl_944_4(x_5_10536, y_5_10543, 2, &c_7330, 0.7);
                self.f_vl_944_4((x_5_10536 - 1.0), (y_5_10543 - 2.0), 1, &c_7330, 0.5);
            } else {
                self.f_rect_941_7(x_5_10536, y_5_10543, 2, 2, [244.0, 248.0, 255.0], 0.9);
            }
            i_4_10516 = i_4_10516 + 1;
        }
        a_5_10512 = self.g_pr_6392.r().d[4].get();;
        i_5_10517 = 0;;
        'l6: while ((i_5_10517 as f64) < (62.0 * a_5_10512)) {
            q_6_10524 = (self.f_hsh_938_0(((i_5_10517 as f64) * 3.9)) + (self.g_t_6389.get() * (0.1 + (0.07 * self.f_hsh_938_1((i_5_10517 * 2))))));;
            n_6_10531 = i64f(m::floor(q_6_10524));;
            q_6_10524 = (q_6_10524 - (n_6_10531 as f64));;
            x_6_10537 = self.f_wrap_951_1((((self.f_hsh_938_0((((i_5_10517 as f64) * 9.7) + (n_6_10531 as f64))) * 128.0) + (m::sin(((self.g_t_6389.get() * 0.7) + (i_5_10517 as f64))) * 3.0)) + (q_6_10524 * 14.0)), 128);;
            y_6_10544 = i64f(m::round((q_6_10524 * ((if ((i_5_10517 % 4) != 0) { 63 } else { 52 }) as f64))));;
            self.f_rect_941_1(i64f(m::round(x_6_10537)), y_6_10544, (if ((i_5_10517 % 3) != 0) { 1 } else { 2 }), (if ((i_5_10517 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            i_5_10517 = i_5_10517 + 1;
        }
        a_6_10513 = self.g_pr_6392.r().d[0].get();;
        i_6_10518 = 0;;
        'l7: while ((i_6_10518 as f64) < (44.0 * a_6_10513)) {
            'c7: {
                q_7_10525 = ((self.g_t_6389.get() * 0.72) + self.f_hsh_938_0(((i_6_10518 as f64) * 4.7)));;
                n_7_10532 = i64f(m::floor(q_7_10525));;
                q_8_10526 = ((q_7_10525 - (n_7_10532 as f64)) / 0.72);;
                x_7_10538 = (self.f_hsh_938_0((((i_6_10518 as f64) * 7.3) + ((n_7_10532 as f64) * 2.1))) * 128.0);;
                X_7335 = i64f(m::floor(x_7_10538));;
                v_7334 = (self.f_hsh_938_1((i_6_10518 + (n_7_10532 * 5))) - 0.5);;
                sf_7333 = (if (((i_6_10518 % 3) != 0) && (l_g_TOPY_6497.geti(X_7335) < 60)) { (l_g_TOPY_6497.geti(X_7335) - 1) } else { (56 + i64f(m::floor((self.f_hsh_938_1(((i_6_10518 * 3) + n_7_10532)) * 7.0)))) });;
                if (q_8_10526 < 0.4) {
                    y_7_10545 = ((sf_7333 as f64) - ((0.4 - q_8_10526) * 130.0));;
                } else {
                    if (q_8_10526 < 0.85) {
                        j_3_10548 = ((q_8_10526 - 0.4) / 0.45);;
                        y_7_10545 = ((sf_7333 as f64) - (m::sin((j_3_10548 * 3.141592653589793)) * 8.0));;
                        x_7_10538 = (x_7_10538 + ((v_7334 * 18.0) * j_3_10548));;
                    } else {
                        j_4_10549 = ((q_8_10526 - 0.85) / 0.54);;
                        x_7_10538 = (x_7_10538 + (v_7334 * (18.0 + (10.0 * j_4_10549))));;
                        y_7_10545 = (if (sf_7333 < 54) { ((sf_7333 as f64) + ((j_4_10549 * j_4_10549) * 40.0)) } else { ((sf_7333 as f64) - (m::max(0.0, m::sin(((j_4_10549 * 2.0) * 3.141592653589793))) * 3.0)) });;
                        if ((y_7_10545 > 60.0) && (sf_7333 < 54)) {
                            break 'c7;
                        }
                    }
                }
                self.f_rect_941_1(i64f(m::round(x_7_10538)), i64f(m::round(y_7_10545)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            }
            i_6_10518 = i_6_10518 + 1;
        }
        if (self.g_S_6388.r().d[28].get() > 0.02) {
            i_7_10519 = 0;;
            'l8: while ((i_7_10519 as f64) < (100.0 * self.g_S_6388.r().d[28].get())) {
                'c8: {
                    y_8_10546 = (50 + i64f(m::floor((self.f_hsh_938_0(((i_7_10519 as f64) * 8.1)) * 13.0))));;
                    x_8_10539 = i64f(m::round((self.f_wrap_951_1(((self.f_hsh_938_0(((i_7_10519 as f64) * 3.3)) * 170.0) - (self.g_CX_6413.get() * self.f_rf_1005(y_8_10546))), 170) - 20.0)));;
                    if (((x_8_10539 < 0) || (x_8_10539 >= 128)) || ((y_8_10546 < 58) && (l_g_TOPY_6497.geti(x_8_10539) < 60))) {
                        break 'c8;
                    }
                    self.f_rect_941_1(x_8_10539, y_8_10546, (if ((i_7_10519 % 3) != 0) { 1 } else { 2 }), 1, [255.0, 255.0, 255.0], 0.95);
                }
                i_7_10519 = i_7_10519 + 1;
            }
        }
    }

    fn f_paint_1089(&self, pg_7553: Sym, hr_7554: f64) {
        let mut i_7555: i64 = 0;
        let mut a_7556: R<S19> = <R<S19>>::u();
        let mut q_7558: [f64; 2] = <[f64; 2]>::u();
        let mut kl_7559: f64 = f64::NAN;
        let mut i_2_10670: i64 = 0;
        let mut i_3_10671: i64 = 0;
        let mut i_4_10672: i64 = 0;
        let mut i_5_10673: i64 = 0;
        let mut i_6_10674: i64 = 0;
        let mut a_3_10676: R<S19> = <R<S19>>::u();
        let mut a_4_10677: R<S19> = <R<S19>>::u();
        let mut a_5_10678: R<S19> = <R<S19>>::u();
        let mut a_6_10679: R<S19> = <R<S19>>::u();
        let mut q_3_10681: [f64; 2] = <[f64; 2]>::u();
        let mut q_4_10682: [f64; 3] = <[f64; 3]>::u();
        self.f_sky_965();
        self.f_rainbow_966();
        self.f_range_970();
        self.f_fogBank_1059(18, 40, (self.g_w1_6391.r().d[0].get() * 0.7), 1);
        self.f_eagle_967();
        self.f_land_975();
        self.f_mistSea_1061(40, 5, 50, (self.g_w1_6391.r().d[0].get() * 0.9), 21, 0.4);
        self.f_dustWall_1058(self.g_w1_6391.r().d[2].get());
        self.f_places_1000(&{  let r_: std::rc::Rc<dyn Fn(&W, Sym, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: Sym, a1_: f64, a2_: f64| -> f64 { { w_.f_place_1001(a0_, a1_, a2_); f64::NAN } }); FnV::of(r_) });
        self.f_fogBank_1059(30, 52, (self.g_w1_6391.r().d[0].get() * 0.5), 5);
        self.f_track_1007();
        self.f_places_1000(&{  let r_: std::rc::Rc<dyn Fn(&W, Sym, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: Sym, a1_: f64, a2_: f64| -> f64 { { w_.f_poolWater_1003(a0_, a1_); f64::NAN } }); FnV::of(r_) });
        self.f_flood_1015(0);
        self.f_herbs_1010(0);
        self.f_cloudShade_1062((self.g_w1_6391.r().d[4].get() * self.g_D_6385.get()));
        self.g_WEB_6534.set(true);;
        self.f_weeds_1054();
        self.g_S_6388.r().lp_.r().set_len(0.0);
        kl_7559 = (self.f_clamp_936_0(((self.g_N_6387.get() + (self.g_U_6386.get() * 0.85)) + (self.g_D_6385.get() * 0.4)), 0, 1) * self.g_S_6388.r().d[25].get());;
        i_7555 = 0;;
        'l1: while (i_7555 < 7) {
            'c1: {
                a_7556 = self.g_S_6388.r().a_.r().dg(self.g_CID_6515.get(i_7555));;
                {  let t0 = (self.f_dip_1008(a_7556.sx_.get()) as f64); a_7556.dy_.set(t0); };
                if ((a_7556.sx_.get() < -50.0) || (a_7556.sx_.get() > 166.0)) {
                    break 'c1;
                }
                self.g_FB__6495.set(a_7556.fb_.get());;
                self.f_camel_1030(&a_7556);
                a_7556.b_.r().set(0, self.g_fx0_6498.get());;
                a_7556.b_.r().set(1, self.g_fx1_6499.get());;
                a_7556.b_.r().set(2, self.g_fy0_6500.get());;
                a_7556.b_.r().set(3, self.g_fy1_6501.get());;
                if ((kl_7559 > 0.05) && (a_7556.id_.get() != Sym(77))) {
                    q_7558 = self.f_lampPos_1050(&a_7556);;
                    let _ = self.g_S_6388.r().lp_.r().push([q_7558[0], q_7558[1], kl_7559]);
                }
            }
            i_7555 = i_7555 + 1;
        }
        let _ = self.g_SHD_6496.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_TOPY_6497.fill(99.0, f64::NAN, f64::NAN);
        i_2_10670 = 0;;
        'l2: while (i_2_10670 < 7) {
            'c2: {
                a_3_10676 = self.g_S_6388.r().a_.r().dg(self.g_CID_6515.get(i_2_10670));;
                if ((a_3_10676.sx_.get() < -50.0) || (a_3_10676.sx_.get() > 166.0)) {
                    break 'c2;
                }
                self.f_use_1090(&a_3_10676);
                self.f_shade_1023(i64f(m::round(a_3_10676.sx_.get())), (57.0 + a_3_10676.dy_.get()), 0);
            }
            i_2_10670 = i_2_10670 + 1;
        }
        self.f_layShade_1024();
        self.f_sandRun_1053(0);
        self.f_drifts_1064(0);
        i_3_10671 = 6;;
        'l3: while (i_3_10671 >= 0) {
            'c3: {
                if (i_3_10671 == 2) {
                    self.f_ropes_1087();
                }
                a_4_10677 = self.g_S_6388.r().a_.r().dg(self.g_CID_6515.get(i_3_10671));;
                if ((a_4_10677.sx_.get() < -50.0) || (a_4_10677.sx_.get() > 166.0)) {
                    break 'c3;
                }
                self.f_use_1090(&a_4_10677);
                self.f_stamp_1022(i64f(m::round(a_4_10677.sx_.get())), (57.0 + a_4_10677.dy_.get()), &(self.g_CAM_6514.dg(a_4_10677.id_.get())).pal_.get(), (if (self.g_S_6388.r().lp_.r().len() != 0) { self.f_lampAt_1047(a_4_10677.sx_.get()) } else { 0.0 }), m::max(self.g_cv_6405.get(), (if ((self.g_S_6388.r().d[28].get() > 0.6) && (a_4_10677.d_.get() > 0.5)) { 0.5 } else { 0.0 })), self.g_S_6388.r().d[27].get());
            }
            i_3_10671 = i_3_10671 - 1;
        }
        self.f_drifts_1064(1);
        if (self.g_fld_6407.get() > 0.02) {
            self.f_flood_1015(1);
            i_4_10672 = 0;;
            'l4: while (i_4_10672 < 7) {
                a_5_10678 = self.g_S_6388.r().a_.r().dg(self.g_CID_6515.get(i_4_10672));;
                if ((a_5_10678.sx_.get() > -20.0) && (a_5_10678.sx_.get() < 148.0)) {
                    self.f_wake_1016((a_5_10678.sx_.get() - (6.0 * (self.g_CAM_6514.dg(a_5_10678.id_.get())).s_.get())), 5);
                    self.f_wake_1016((a_5_10678.sx_.get() + (6.0 * (self.g_CAM_6514.dg(a_5_10678.id_.get())).s_.get())), 5);
                }
                i_4_10672 = i_4_10672 + 1;
            }
        }
        if (self.g_S_6388.r().d[25].get() > 0.5) {
            i_5_10673 = 0;;
            'l5: while (i_5_10673 < 6) {
                a_6_10679 = self.g_S_6388.r().a_.r().dg(self.g_BIG_6516.get(i_5_10673));;
                if ((a_6_10679.sx_.get() > -20.0) && (a_6_10679.sx_.get() < 160.0)) {
                    q_3_10681 = self.f_lampPos_1050(&a_6_10679);;
                    self.f_lantern_1051(q_3_10681[0], q_3_10681[1]);
                }
                i_5_10673 = i_5_10673 + 1;
            }
        }
        i_6_10674 = 0;;
        'l6: while (i_6_10674 < self.g_S_6388.r().lp_.r().len()) {
            q_4_10682 = self.g_S_6388.r().lp_.r().get(i_6_10674);;
            self.f_glow_947_1(q_4_10682[0], (q_4_10682[1] + 1.0), (10 + i64f(m::round((5.0 * self.g_w1_6391.r().d[0].get())))), &Arr::of(vec![255.0, 184.0, 80.0]), ((q_4_10682[2] * (0.42 - (0.18 * self.g_D_6385.get()))) * (1.0 + (0.05 * m::sin(((self.g_t_6389.get() * 5.0) + ((i_6_10674 * 2) as f64)))))));
            self.f_groundPool_1049(q_4_10682[0], 15, (q_4_10682[2] * ((0.3 * self.g_N_6387.get()) + (0.2 * self.g_U_6386.get()))));
            i_6_10674 = i_6_10674 + 1;
        }
        self.f_puffs_1088();
        self.f_herbs_1010(1);
        self.f_mirror_1063();
        self.f_sandRun_1053(1);
        self.f_veil_1060(self.g_w1_6391.r().d[2].get());
        self.g_WEB_6534.set(false);;
        self.f_weeds_1054();
        self.f_mistSea_1061(53, 8, 64, self.g_w1_6391.r().d[0].get(), 27, 1.05);
        self.f_falling_1052();
    }

    fn f_anon_1067(&self, c_7454: &R<S8>, o_7455: &R<S0>) {
        let mut pg_7456: Sym = Sym(0);
        let mut hr_7457: f64 = f64::NAN;
        let mut first_7458: bool = false;
        pg_7456 = { let t0 = o_7455.page_.get(); if t0.some() { t0 } else { (if (o_7455.wx_.get() == Sym(136)) { (if (o_7455.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7455.wx_.get() }) } };
        hr_7457 = { let t1 = self.g_HOUR_6376.dg(o_7455.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        first_7458 = !(c_7454.st_.r().jdc3_.get()).some();
        if !self.g_SC_6381.dg(pg_7456).some() {
            pg_7456 = Sym(136);;
        }
        self.g_t_6389.set(c_7454.t_.get());;
        self.g_dt_6390.set(m::min(0.1, { let t2 = c_7454.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        if first_7458 {
            c_7454.st_.r().jdc3_.set({ let t3: f64 = 0.0; let t4: R<S13> = R::new(S13 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t5: R<S14> = R::new(S14 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t6: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t7: Sym = pg_7456; let t8: f64 = hr_7457; let t9: f64 = 99.0; let t10: f64 = 1e-9; let t11: f64 = 0.0; let t12: f64 = 0.0; let t13: NMap<f64> = <NMap<f64>>::of(); let t14: f64 = 1000000.0; let t15: f64 = ((1000000 + 60) as f64); let t16: Arr<R<S15>> = Arr::<R<S15>>::of(vec![]); let t17: Arr<R<S16>> = Arr::<R<S16>>::of(vec![]); let t18: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![]); let t19: Arr<f64> = Arr::<f64>::of(vec![]); let t20: R<S17> = R::new(S17 { age_: Cell::new(6.5), x_: Cell::new(f64::NAN), k_: Cell::new(-1.0), id_: Cell::new(0.0) }); let t21: f64 = 9.0; let t22: R<S17> = R::new(S17 { age_: Cell::new(99.0), x_: Cell::new(f64::NAN), k_: Cell::new(-1.0), id_: Cell::new(f64::NAN) }); let t23: f64 = 16.0; let t24: R<S17> = R::new(S17 { age_: Cell::new(99.0), x_: Cell::new(0.0), k_: Cell::new(f64::NAN), id_: Cell::new(f64::NAN) }); let t25: f64 = 12.0; let t26: f64 = 0.0; let t27: f64 = 40.0; let t28: f64 = 0.0; let t29: f64 = 40.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 2.5; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: Sym = Sym(1); let t42: f64 = 99.0; let t43: R<S18> = R::new(S18 { d: [JC::new(<R<S19>>::u())], x: Default::default() }); R::new(S7 { d: [Cell::new(t3), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t14), Cell::new(t15), Cell::new(t21), Cell::new(t23), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t42), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t4), pr_: JC::new(t5), h_: JC::new(t6), pg_: Cell::new(t7), m_: JC::new(t13), fp_: JC::new(t16), df_: JC::new(t17), lp_: JC::new(t18), wq_: JC::new(t19), sl_: JC::new(t20), fx_: JC::new(t22), dd_: JC::new(t24), ck_: Cell::new(t41), a_: JC::new(t43), sfr_: JC::new(<R<S20>>::u()) }) });;
        }
        self.g_S_6388.set(c_7454.st_.r().jdc3_.get());;
        if (self.g_S_6388.r().pg_.get() != pg_7456) {
            if ((re_test("rain|downpour|hail|sleet", &self.st.str(self.g_S_6388.r().pg_.get())) && (self.g_S_6388.r().d[2].get() > 6.0)) && ((pg_7456 == Sym(136)) || (pg_7456 == Sym(138)))) {
                self.g_S_6388.r().d[17].set(1.0);;
                self.g_S_6388.r().d[18].set(0.0);;
            } else {
                if ((pg_7456 != Sym(136)) && (pg_7456 != Sym(138))) {
                    self.g_S_6388.r().d[17].set(0.0);;
                }
            }
            self.g_S_6388.r().pg_.set(pg_7456);;
            self.g_S_6388.r().d[2].set(0.0);;
        }
        { let t44 = self.g_S_6388.get(); let t45 = t44.d[2].get(); let t46 = (t45 + self.g_dt_6390.get()); t44.d[2].set(t46);  };
        self.g_S_6388.r().d[1].set(hr_7457);;
        self.f_weights_1068(pg_7456, hr_7457, first_7458);
        self.f_mood_1069(pg_7456, hr_7457, first_7458);
        self.f_march_1080(pg_7456, hr_7457, first_7458);
        self.f_events_1083(pg_7456, hr_7457, first_7458);
        self.f_paint_1089(pg_7456, hr_7457);
    }

    fn f___frame_1092(&self, op_7562: f64, t_7563: f64, dt_7564: f64, tod_7565: Sym, wx_7566: Sym, wind_7567: f64, page_7568: Sym, haze_7569: f64, lights_7570: bool, k_7571: f64, tt_7572: f64, p_7573: f64) {
        let mut o_7574: R<S0> = <R<S0>>::u();
        let mut a_7575: R<S1> = <R<S1>>::u();
        let mut q_7576: R<S2> = <R<S2>>::u();
        let mut q_2_10683: R<S2> = <R<S2>>::u();
        let mut q_4_10685: R<S2> = <R<S2>>::u();
        let mut a_2_10686: R<S1> = <R<S1>>::u();
        let mut a_3_10687: R<S1> = <R<S1>>::u();
        let mut a_4_10688: R<S1> = <R<S1>>::u();
        if (op_7562 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jdc3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7574 = R::new(S0 { tod_: Cell::new(tod_7565), wx_: Cell::new(wx_7566), wind_: Cell::new(wind_7567), haze_: Cell::new(haze_7569), lights_: Cell::new(lights_7570), future_: Cell::new(wx_7566), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7568) });
        self.g___c_308.t_.set(t_7563);;
        self.g___c_308.dt_.set(dt_7564);;
        if (op_7562 == 1.0) {
            q_7576 = self.f_evCtx_154(&o_7574, &self.g___c_308);;
            a_7575 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7571)), t0_: Cell::new(t_7563), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7572), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7575.clone());;
            if (a_7575.d_.r().start_.get()).some() {
                self.call0((a_7575.d_.r().start_.get()), &a_7575.clone(), &q_7576.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7575.skip_.get());;
            self.g___dur_311.set(a_7575.dur_.get());;
            if a_7575.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7562 == 2.0) {
            a_2_10686 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10686.clone().some() {
                a_2_10686.tt_.set(tt_7572);;
                a_2_10686.p_.set(p_7573);;
                if (a_2_10686.d_.r().draw_.get()).some() {
                    q_2_10683 = self.f_evCtx_154(&o_7574, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10686.d_.r().draw_.get()), &a_2_10686.clone(), &q_2_10683.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7562 == 3.0) {
            a_3_10687 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10687.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10687.d_.r().end_.get()).some() {
                    q_4_10685 = self.f_evCtx_154(&o_7574, &self.g___c_308);;
                    self.call2((a_3_10687.d_.r().end_.get()), &a_3_10687.clone(), &q_4_10685.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10688 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10688.clone().some() {
            a_4_10688.tt_.set(tt_7572);;
            a_4_10688.p_.set(p_7573);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1067(&self.g___c_308, &o_7574);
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
        let mut x_2_7690: i64 = 0;
        let mut y_2_7691: i64 = 0;
        let mut c_2_7692: Arr<f64> = <Arr<f64>>::u();
        x_2_7690 = x_367;;
        y_2_7691 = y_368;;
        if (((((x_2_7690 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7690 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7691 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7691 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7692 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7691 * 128) + x_2_7690) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7692.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7692.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7692.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7692.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7692.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7692.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = i64f(m::floor(x_1316));;
        y_2_8088 = i64f(m::floor(y_1317));;
        if ((((x_2_8087 < 0) || (y_2_8088 < 0)) || (x_2_8087 >= 128)) || (y_2_8088 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_8088 * 128) + x_2_8087)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_8087, y_2_8088, &col_1318, a_1319);
    }

    fn f_anon_1066(&self, e_7451: &R<S1>) {
        let mut a_7452: f64 = f64::NAN;
        let mut i_7453: i64 = 0;
        a_7452 = self.f_env_151(e_7451.p_.get(), 0.15, 0.6);
        i_7453 = 0;;
        'l1: while (i_7453 < 12) {
            self.f_ep_141(((62.0 - (e_7451.p_.get() * 36.0)) + (i_7453 as f64)), ((5.0 + (e_7451.p_.get() * 9.0)) - ((i_7453 as f64) * 0.24)), &(if (i_7453 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![184.0, 200.0, 255.0]) }), (a_7452 * (1.0 - ((i_7453 as f64) / 12.0))));
            i_7453 = i_7453 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1066 => { self.f_anon_1066(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1071(&self, e_7480: &R<S22>) -> f64 {
        return e_7480.w_.get();
    }

    fn f_anon_1072(&self, e_7481: &R<S22>) -> f64 {
        return e_7481.z_.get();
    }

    fn f_anon_1073(&self, e_7482: &R<S22>) -> f64 {
        return e_7482.u_.get();
    }

    fn f_anon_1074(&self, e_7483: &R<S22>) -> f64 {
        return e_7483.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S22>) -> f64 {
        match f_ {
            1071 => self.f_anon_1071(a0_),
            1072 => self.f_anon_1072(a0_),
            1073 => self.f_anon_1073(a0_),
            1074 => self.f_anon_1074(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_anon_989(&self, p_6924: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>) {
        let mut x_6925: i64 = 0;
        let mut y_6926: i64 = 0;
        let mut tp_6927: f64 = f64::NAN;
        let mut b_6928: f64 = f64::NAN;
        let mut v_6929: f64 = f64::NAN;
        x_6925 = 0;;
        'l1: while (x_6925 < 158) {
            tp_6927 = (if (x_6925 < 78) { (36.0 - (35.0 * m::pow(((x_6925 as f64) / 78.0), 1.55))) } else { (36.0 - (35.0 * m::pow((1.0 - (((x_6925 - 78) as f64) / 80.0)), 1.5))) });;
            y_6926 = i64f(m::round(tp_6927));;
            'l2: while (y_6926 < 37) {
                b_6928 = ((78.0 + ((y_6926 as f64) * 0.9)) - (9.0 * m::sin(((y_6926 as f64) * 0.17))));;
                v_6929 = (((y_6926 as f64) - (0.34 * ((x_6925 - 78) as f64))) + (2.0 * m::sin(((x_6925 as f64) * 0.12))));;
                let _ = (p_6924.f())(self, (x_6925 as f64), (y_6926 as f64), ((if ((x_6925 as f64) < b_6928) { (if (y_6926 == i64f(m::round(tp_6927))) { 4 } else { (if ((((y_6926 as f64) > (tp_6927 + 2.0)) && (self.f_wrap_951_1(v_6929, 6) < 1.0)) && (self.f_n1_949_0((((x_6925 + (y_6926 * 2)) as f64) / 9.0), 5) > 0.34)) { 6 } else { 1 }) }) } else { (if ((x_6925 as f64) < (b_6928 + 1.5)) { 4 } else { (if ((y_6926 > 22) && ((x_6925 as f64) > ((b_6928 + 28.0) - ((y_6926 - 22) as f64)))) { 2 } else { 3 }) }) }) as f64));
                y_6926 = y_6926 + 1;
            }
            x_6925 = x_6925 + 1;
        }
    }

    fn f_anon_990(&self, p_6930: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>) {
        let mut x_6931: i64 = 0;
        let mut y_6932: i64 = 0;
        let mut tp_6933: f64 = f64::NAN;
        let mut q_6934: f64 = f64::NAN;
        let mut O_6935: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut v_6936: i64 = 0;
        let mut str_6937: i64 = 0;
        O_6935 = Arr::<[f64; 2]>::of(vec![[0.0, 33.0], [2.0, 22.0], [5.0, 11.0], [10.0, 5.0], [17.0, 1.0], [27.0, 0.0], [36.0, 2.0], [43.0, 7.0], [47.0, 14.0], [50.0, 25.0], [53.0, 33.0]]);
        x_6931 = 0;;
        'l1: while (x_6931 < 54) {
            tp_6933 = (self.f_poly_950_0(&O_6935, x_6931) + (2.4 * (self.f_n1_949_0(((x_6931 as f64) / 2.6), 3) - 0.5)));;
            y_6932 = 0.max(i64f(m::round(tp_6933)));;
            'l2: while (y_6932 < 34) {
                'c2: {
                    q_6934 = (m::sq(((((x_6931 - 27) as f64) - (1.4 * m::sin(((y_6932 as f64) * 0.4)))) / 11.5)) + m::sq((((y_6932 - 34) as f64) / 21.5)));;
                    if (q_6934 < 1.0) {
                        break 'c2;
                    }
                    str_6937 = ((y_6932 + i64f(m::round((1.6 * self.f_n1_949_0(((x_6931 as f64) / 9.0), 7))))) % 7);;
                    v_6936 = (if (((x_6931 as f64) < (9.0 + (3.0 * self.f_n1_949_0(((y_6932 as f64) / 3.0), 5)))) || ((x_6931 > 38) && ((x_6931 as f64) < (43.0 + (2.0 * self.f_n1_949_0(((y_6932 as f64) / 2.0), 6)))))) { 1 } else { (if ((x_6931 > 47) || ((q_6934 < 1.4) && (x_6931 < 30))) { 3 } else { 2 }) });;
                    if ((str_6937 == 5) && (v_6936 != 3)) {
                        v_6936 = (if (v_6936 == 1) { 2 } else { 6 });;
                    }
                    if (((y_6932 as f64) - tp_6933) < 1.3) {
                        v_6936 = 4;;
                    }
                    let _ = (p_6930.f())(self, (x_6931 as f64), (y_6932 as f64), (v_6936 as f64));
                }
                y_6932 = y_6932 + 1;
            }
            x_6931 = x_6931 + 1;
        }
    }

    fn f_box_987(&self, p_6916: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>, x_6917: i64, y_6918: i64, w_6919: i64, h_6920: i64, v_6921: i64) {
        let mut i_6922: i64 = 0;
        let mut j_6923: i64 = 0;
        j_6923 = 0;;
        'l1: while (j_6923 < h_6920) {
            i_6922 = 0;;
            'l2: while (i_6922 < w_6919) {
                let _ = (p_6916.f())(self, ((x_6917 + i_6922) as f64), ((y_6918 + j_6923) as f64), (v_6921 as f64));
                i_6922 = i_6922 + 1;
            }
            j_6923 = j_6923 + 1;
        }
    }

    fn f_tower_992(&self, x0_6944: i64, w_6945: i64, h_6946: i64, cr_6947: Sym, p_6938: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>) {
        let mut k_6948: i64 = 0;
        let mut y_7673: i64 = 0;
        let mut x_7674: i64 = 0;
        let mut i_7675: i64 = 0;
        y_7673 = 0;;
        'l1: while (y_7673 < h_6946) {
            k_6948 = i64f(m::round((((h_6946 - y_7673) as f64) * 0.09)));
            x_7674 = ((x0_6944 + 2) - k_6948);;
            'l2: while (x_7674 < (((x0_6944 + w_6945) - 2) + k_6948)) {
                let _ = (p_6938.f())(self, (x_7674 as f64), (((27 - h_6946) + y_7673) as f64), ((if (x_7674 < (x0_6944 + 3)) { 1 } else { (if (x_7674 > ((x0_6944 + w_6945) - 4)) { 3 } else { 2 }) }) as f64));
                x_7674 = x_7674 + 1;
            }
            y_7673 = y_7673 + 1;
        }
        i_7675 = 0;;
        'l3: while (i_7675 < self.st.len(cr_6947)) {
            if (self.st.char_at(cr_6947, (i_7675 as f64)) == Sym(37)) {
                self.f_box_987(&p_6938, ((x0_6944 + 1) + i_7675), ((27 - h_6946) - 2), 1, 3, (if (i_7675 < 2) { 1 } else { 2 }));
            }
            i_7675 = i_7675 + 1;
        }
    }

    fn f_hlm_995(&self, p_6967: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>, x_6968: i64, y_6969: i64, w_6970: i64, v_6971: i64) {
        let mut i_6972: i64 = 0;
        i_6972 = 0;
        'l1: while (i_6972 < w_6970) {
            let _ = (p_6967.f())(self, ((x_6968 + i_6972) as f64), (y_6969 as f64), (v_6971 as f64));
            i_6972 = i_6972 + 1;
        }
    }

    fn f_anon_991(&self, p_6938: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + 'static>, g_6939: &FnV<dyn Fn(&W, f64, f64) -> f64 + 'static>) {
        let mut i_6940: i64 = 0;
        let mut x_6941: i64 = 0;
        let mut y_6942: i64 = 0;
        let mut x_2_10342: i64 = 0;
        let mut y_3_10344: i64 = 0;
        x_6941 = 8;;
        'l1: while (x_6941 < 66) {
            y_6942 = ((((27 - 14) - (if (x_6941 < 34) { 0 } else { 1 })) + (if ((x_6941 > 48) && (x_6941 < 56)) { i64f(m::round(((5.0 * m::sin(((((x_6941 - 48) as f64) / 8.0) * 3.141592653589793))) + self.f_n1_949_0(((x_6941 as f64) / 1.3), 4)))) } else { 0 })) - (if (((x_6941 % 4) < 2) && ((x_6941 < 46) || (x_6941 > 57))) { 2 } else { 0 }));;
            i_6940 = y_6942;;
            'l2: while (i_6940 < 27) {
                let _ = (p_6938.f())(self, (x_6941 as f64), (i_6940 as f64), ((if (i_6940 == y_6942) { 4 } else { (if (i_6940 > 23) { 3 } else { (if ((i_6940 == 18) && ((x_6941 % 3) != 0)) { 6 } else { 2 }) }) }) as f64));
                i_6940 = i_6940 + 1;
            }
            x_6941 = x_6941 + 1;
        }
        self.f_tower_992(0, 13, 20, Sym(166), &p_6938);
        self.f_tower_992(24, 11, 24, Sym(167), &p_6938);
        self.f_tower_992(36, 11, 24, Sym(167), &p_6938);
        self.f_tower_992(61, 11, 17, Sym(168), &p_6938);
        self.f_box_987(&p_6938, 31, 13, 9, 14, 2);
        self.f_hlm_995(&p_6938, 31, 12, 9, 4);
        y_3_10344 = 0;;
        'l3: while (y_3_10344 < 10) {
            x_2_10342 = 0;;
            'l4: while (x_2_10342 < 7) {
                if ((y_3_10344 > 2) || ((x_2_10342 - 3).abs() < (y_3_10344 + 1))) {
                    let _ = (p_6938.f())(self, ((32 + x_2_10342) as f64), ((17 + y_3_10344) as f64), 5.0);
                }
                x_2_10342 = x_2_10342 + 1;
            }
            y_3_10344 = y_3_10344 + 1;
        }
        self.f_box_987(&p_6938, 5, 11, 1, 3, 5);
        self.f_box_987(&p_6938, 28, 8, 1, 3, 5);
        self.f_box_987(&p_6938, 40, 8, 1, 3, 5);
        self.f_box_987(&p_6938, 65, 15, 1, 3, 5);
    }

    fn f_anon_993(&self, p_6949: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>) {
        let mut Q_6950: Arr<R<S40>> = <Arr<R<S40>>>::u();
        let mut k_6951: i64 = 0;
        let mut q_6952: R<S40> = <R<S40>>::u();
        let mut x_6953: i64 = 0;
        let mut y_6954: i64 = 0;
        let mut w_6955: f64 = f64::NAN;
        let mut l_6956: i64 = 0;
        let mut r_6957: i64 = 0;
        let mut Y_6958: f64 = f64::NAN;
        let mut c_6959: f64 = f64::NAN;
        Q_6950 = Arr::<R<S40>>::of(vec![R::new(S40 { _0_: Cell::new(17.0), _1_: Cell::new(29.0), _2_: JC::new(Arr::<[f64; 2]>::of(vec![[0.0, 5.0], [2.0, 11.0], [5.0, 13.0], [9.0, 11.0], [12.0, 7.0], [16.0, 3.6], [23.0, 3.4], [29.0, 6.5]])), _3_: Cell::new(3.0) }), R::new(S40 { _0_: Cell::new(47.0), _1_: Cell::new(22.0), _2_: JC::new(Arr::<[f64; 2]>::of(vec![[0.0, 7.0], [2.0, 13.0], [5.0, 14.0], [8.0, 9.0], [11.0, 5.0], [15.0, 4.0], [22.0, 7.0]])), _3_: Cell::new(8.0) }), R::new(S40 { _0_: Cell::new(68.0), _1_: Cell::new(12.0), _2_: JC::new(Arr::<[f64; 2]>::of(vec![[0.0, 2.0], [3.0, 5.0], [6.0, 5.4], [8.0, 2.6], [12.0, 4.0]])), _3_: Cell::new(12.0) })]);
        k_6951 = 0;;
        'l1: while (k_6951 < 3) {
            q_6952 = Q_6950.get(k_6951);;
            y_6954 = 0;;
            'l2: while ((y_6954 as f64) < q_6952._1_.get()) {
                w_6955 = self.f_poly_950_0(&q_6952._2_.get(), y_6954);;
                c_6959 = (q_6952._0_.get() + (if ((y_6954 as f64) < (q_6952._1_.get() * 0.45)) { (if (k_6951 == 1) { 2.0 } else { (-1.5) }) } else { 0.0 }));;
                l_6956 = i64f(m::round(((c_6959 - (w_6955 * (if (k_6951 == 1) { 0.86 } else { 1.0 }))) + (2.0 * (self.f_n1_949_1(((y_6954 as f64) / 1.4), q_6952._3_.get()) - 0.5)))));;
                r_6957 = i64f(m::round(((c_6959 + (w_6955 * (if (k_6951 == 1) { 1.1 } else { 0.9 }))) + (2.0 * (self.f_n1_949_1(((y_6954 as f64) / 1.7), (q_6952._3_.get() + 1.0)) - 0.5)))));;
                Y_6958 = ((30.0 - q_6952._1_.get()) + (y_6954 as f64));;
                x_6953 = l_6956;;
                'l3: while (x_6953 <= r_6957) {
                    let _ = (p_6949.f())(self, (x_6953 as f64), Y_6958, ((if ((y_6954 == 0) || ((y_6954 < 3) && (x_6953 < (l_6956 + 2)))) { 4 } else { (if (((((x_6953 - l_6956) as f64) / (((r_6957 - l_6956) + 1) as f64)) > 0.7) || ((((y_6954 as f64) > (q_6952._1_.get() * 0.3)) && ((y_6954 as f64) < (q_6952._1_.get() * 0.58))) && (x_6953 > (l_6956 + 1)))) { 3 } else { (if (((y_6954 + (i32i(x_6953) >> (4 & 31))) % 5) == 3) { 6 } else { (if ((x_6953 as f64) < (((l_6956 + 3) as f64) + (w_6955 * 0.3))) { 1 } else { 2 }) }) }) }) as f64));
                    x_6953 = x_6953 + 1;
                }
                y_6954 = y_6954 + 1;
            }
            k_6951 = k_6951 + 1;
        }
    }

    fn f_anon_994(&self, p_6960: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + '_>) {
        let mut k_6961: i64 = 0;
        let mut x_6962: i64 = 0;
        let mut y_6963: f64 = f64::NAN;
        let mut q_6964: [f64; 4] = <[f64; 4]>::u();
        let mut r_6965: f64 = f64::NAN;
        let mut P_6966: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut y_2_10357: i64 = 0;
        let mut r_2_10359: f64 = f64::NAN;
        P_6966 = Arr::<[f64; 4]>::of(vec![[8.0, 27.0, 5.0, 5.0], [21.0, 34.0, 6.0, 9.0], [33.0, 24.0, 4.6, 14.0], [56.0, 30.0, 5.6, 21.0]]);
        k_6961 = 0;;
        'l1: while (k_6961 < 4) {
            q_6964 = P_6966.get(k_6961);;
            y_6963 = (q_6964[1] - 10.0);;
            'l2: while (y_6963 < q_6964[1]) {
                let _ = (p_6960.f())(self, q_6964[0], ((35.0 - q_6964[1]) + y_6963), 10.0);
                let _ = (p_6960.f())(self, (q_6964[0] + 1.0), ((35.0 - q_6964[1]) + y_6963), 10.0);
                y_6963 = y_6963 + 1.0;
            }
            y_2_10357 = 0;;
            'l3: while ((y_2_10357 as f64) < (q_6964[1] - 4.0)) {
                r_6965 = ((y_2_10357 as f64) / (q_6964[1] - 4.0));;
                r_2_10359 = ((q_6964[2] * m::pow(m::sin((m::min(1.0, ((r_6965 * 0.86) + 0.06)) * 3.141592653589793)), 0.6)) * (0.7 + (0.5 * self.f_n1_949_1(((y_2_10357 as f64) / 1.7), q_6964[3]))));;
                x_6962 = i64f(m::ceil((-r_2_10359)));;
                'l4: while ((x_6962 as f64) <= (r_2_10359 + ((self.f_n1_949_1(((y_2_10357 as f64) / 1.2), (q_6964[3] + 3.0)) - 0.5) * 2.0))) {
                    let _ = (p_6960.f())(self, (q_6964[0] + (x_6962 as f64)), ((35.0 - q_6964[1]) + (y_2_10357 as f64)), ((if ((x_6962 as f64) < (((-r_2_10359) * 0.25) + (1.4 * (self.f_n1_949_1(((y_2_10357 as f64) / 2.0), (q_6964[3] + 7.0)) - 0.5)))) { 7 } else { (if (((x_6962 as f64) > (r_2_10359 * 0.4)) || (self.f_n1_949_0((((x_6962 as f64) + ((y_2_10357 as f64) * 0.7)) / 2.4), (k_6961 + 21)) > 0.76)) { 9 } else { 8 }) }) as f64));
                    x_6962 = x_6962 + 1;
                }
                y_2_10357 = y_2_10357 + 1;
            }
            k_6961 = k_6961 + 1;
        }
    }

    fn call4(&self, f_: u16, a0_: &FnV<dyn Fn(&W, f64, f64, f64) -> f64 + 'static>, a1_: &FnV<dyn Fn(&W, f64, f64) -> f64 + 'static>) {
        match f_ {
            989 => { self.f_anon_989(a0_); },
            990 => { self.f_anon_990(a0_); },
            991 => { self.f_anon_991(a0_, a1_); },
            993 => { self.f_anon_993(a0_); },
            994 => { self.f_anon_994(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_fs_1018_4(&self, x_7108: i64, y_7109: f64, v_7110: f64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (x_7108 + 34);;
        y_2_10449 = (i64f(m::round(y_7109)) + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().set(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_rug_1032(&self, j_7249: f64, w_7250: f64, l_7251: i64, r_7252: i64, pat_7253: u16) {
        let mut x_7254: i64 = 0;
        let mut y_7255: i64 = 0;
        y_7255 = 0;;
        'l1: while ((y_7255 as f64) < w_7250) {
            x_7254 = l_7251;;
            'l2: while (x_7254 <= r_7252) {
                self.f_fs_1018_4(x_7254, (j_7249 + (y_7255 as f64)), (if ((((y_7255 == 0) || ((y_7255 as f64) == (w_7250 - 1.0))) || (x_7254 == l_7251)) || (x_7254 == r_7252)) { 9.0 } else { self.call6(pat_7253, ((x_7254 - l_7251) as f64), (y_7255 as f64)) }));
                x_7254 = x_7254 + 1;
            }
            y_7255 = y_7255 + 1;
        }
    }

    fn f_fr_1019_4(&self, x_7111: i64, y_7112: f64, w_7113: i64, h_7114: i64, v_7115: i64) {
        let mut j_7116: i64 = 0;
        let mut i_7117: i64 = 0;
        let mut x_2_10450: i64 = 0;
        let mut y_2_10451: i64 = 0;
        x_2_10450 = x_7111;;
        y_2_10451 = i64f(m::round(y_7112));;
        j_7116 = 0;
        'l1: while (j_7116 < h_7114) {
            i_7117 = 0;
            'l2: while (i_7117 < w_7113) {
                self.f_fs_1018_0((x_2_10450 + i_7117), (y_2_10451 + j_7116), v_7115);
                i_7117 = i_7117 + 1;
            }
            j_7116 = j_7116 + 1;
        }
    }

    fn f_fs_1018_5(&self, x_7108: i64, y_7109: f64, v_7110: i64) {
        let mut x_2_10448: i64 = 0;
        let mut y_2_10449: i64 = 0;
        x_2_10448 = (x_7108 + 34);;
        y_2_10449 = (i64f(m::round(y_7109)) + 54);;
        if ((((x_2_10448 < 0) || (y_2_10449 < 0)) || (x_2_10448 >= 76)) || (y_2_10449 >= 62)) {
            return;
        }
        self.g_FB__6495.r().seti(((y_2_10449 * 76) + x_2_10448), v_7110);;
        if ((x_2_10448 as f64) < self.g_fx0_6498.get()) {
            self.g_fx0_6498.set((x_2_10448 as f64));;
        }
        if ((x_2_10448 as f64) > self.g_fx1_6499.get()) {
            self.g_fx1_6499.set((x_2_10448 as f64));;
        }
        if ((y_2_10449 as f64) < self.g_fy0_6500.get()) {
            self.g_fy0_6500.set((y_2_10449 as f64));;
        }
        if ((y_2_10449 as f64) > self.g_fy1_6501.get()) {
            self.g_fy1_6501.set((y_2_10449 as f64));;
        }
    }

    fn f_anon_1045(&self, a_7296: &R<S19>, j_7297: f64, w_7298: f64, n_7299: f64) {
        self.f_rug_1032(j_7297, w_7298, (-5), 5, 1046);
        self.f_fr_1019_4((-12), j_7297, 7, 6, 10);
        self.f_fr_1019_4((-12), j_7297, 7, 2, 11);
        self.f_fr_1019_4((-12), (j_7297 + 5.0), 7, 1, 15);
        self.f_fr_1019_4((-10), j_7297, 1, 6, 12);
        self.f_fr_1019_4((-7), j_7297, 1, 6, 12);
        self.f_fs_1018_5(5, (j_7297 + 1.0), 12);
        self.f_fr_1019_0((4.0 + n_7299), (j_7297 + 2.0), 3, 2, 25);
        self.f_fr_1019_0((3.0 + n_7299), (j_7297 + 4.0), 5, 4, 25);
        self.f_fr_1019_0((3.0 + n_7299), (j_7297 + 4.0), 1, 3, 31);
        self.f_fr_1019_0((4.0 + n_7299), (j_7297 + 8.0), 3, 1, 22);
        self.f_fr_1019_4((-3), (j_7297 - 2.0), 6, 2, 11);
        self.f_fr_1019_4((-3), (j_7297 - 1.0), 6, 1, 15);
    }

    fn f_roll_1044(&self, x_7292: i64, y_7293: f64, L_7294: i64, c_7295: i64) {
        self.f_fr_1019_4(x_7292, y_7293, L_7294, 4, c_7295);
        self.f_fr_1019_4(x_7292, y_7293, L_7294, 1, 11);
        self.f_fr_1019_4(x_7292, (y_7293 + 3.0), L_7294, 1, 15);
        self.f_fr_1019_4(((x_7292 + L_7294) - 1), y_7293, 1, 4, 11);
        self.f_fr_1019_4(x_7292, y_7293, 1, 4, 11);
    }

    fn f_anon_1042(&self, a_7284: &R<S19>, j_7285: f64, w_7286: f64, n_7287: f64) {
        let mut i_7288: i64 = 0;
        self.f_rug_1032(j_7285, w_7286, (-6), 6, 1043);
        self.f_roll_1044((-13), (j_7285 + 3.0), 11, 10);
        self.f_roll_1044(2, (j_7285 + 3.0), 10, 10);
        self.f_roll_1044((-6), (j_7285 - 4.0), 12, 16);
        self.f_fr_1019_4((-3), (j_7285 - 4.0), 1, 5, 12);
        self.f_fr_1019_4(3, (j_7285 - 4.0), 1, 5, 12);
        if (w_7286 > 8.0) {
            i_7288 = (-6);;
            'l1: while (i_7288 < 7) {
                self.f_fs_1018_5((i_7288 + (if (n_7287 > 1.0) { 1 } else { 0 })), (j_7285 + w_7286), 9);
                i_7288 = (i_7288 + 3);;
            }
        }
    }

    fn f_bask_1041(&self, x_7281: i64, j_7276: f64) {
        let mut i_7282: i64 = 0;
        let mut y_7283: i64 = 0;
        y_7283 = 0;;
        'l1: while (y_7283 < 5) {
            i_7282 = 0;;
            'l2: while (i_7282 < 6) {
                self.f_fs_1018_5((x_7281 + i_7282), ((j_7276 + 3.0) + (y_7283 as f64)), (if (y_7283 == 0) { 11 } else { (if ((i32i((i_7282 + y_7283)) & i32i(1)) != 0) { 10 } else { 15 }) }));
                i_7282 = i_7282 + 1;
            }
            y_7283 = y_7283 + 1;
        }
        self.f_fr_1019_4((x_7281 + 1), j_7276, 4, 3, 26);
        self.f_fr_1019_4((x_7281 + 1), (j_7276 + 1.0), 4, 1, 29);
        self.f_fr_1019_4((x_7281 + 2), (j_7276 - 1.0), 2, 1, 29);
    }

    fn f_anon_1039(&self, a_7275: &R<S19>, j_7276: f64, w_7277: f64) {
        self.f_rug_1032(j_7276, (w_7277 - 1.0), (-5), 5, 1040);
        self.f_bask_1041((-10), j_7276);
        self.f_bask_1041(3, j_7276);
        self.f_fr_1019_4((-4), (j_7276 - 1.0), 7, 1, 11);
    }

    fn f_anon_1037(&self, a_7269: &R<S19>, j_7270: f64, w_7271: f64, n_7272: f64) {
        self.f_rug_1032(j_7270, (w_7271 - 1.0), (-5), 5, 1038);
        self.f_fr_1019_4((-11), (j_7270 + 2.0), 6, 6, 10);
        self.f_fr_1019_4((-10), (j_7270 + 1.0), 4, 1, 11);
        self.f_fr_1019_4((-11), (j_7270 + 2.0), 6, 1, 11);
        self.f_fr_1019_4((-11), (j_7270 + 7.0), 6, 1, 15);
        self.f_fs_1018_5((-8), (j_7270 + 0.0), 12);
        self.f_fr_1019_4((-9), (j_7270 + 3.0), 1, 4, 15);
        self.f_fs_1018_5(7, (j_7270 + 2.0), 12);
        self.f_fs_1018_5(7, (j_7270 + 3.0), 12);
        self.f_fr_1019_0((6.0 + n_7272), (j_7270 + 4.0), 4, 1, 22);
        self.f_fr_1019_0((5.0 + n_7272), (j_7270 + 5.0), 6, 3, 20);
        self.f_fr_1019_0((5.0 + n_7272), (j_7270 + 5.0), 2, 2, 21);
        self.f_fr_1019_0((6.0 + n_7272), (j_7270 + 8.0), 4, 1, 22);
        self.f_fs_1018_1((-3.0 + n_7272), (j_7270 + 8.0), 12);
        self.f_fr_1019_0((-5.0 + n_7272), (j_7270 + 9.0), 5, 1, 21);
        self.f_fr_1019_0((-5.0 + n_7272), (j_7270 + 10.0), 5, 2, 20);
        self.f_fr_1019_0((-4.0 + n_7272), (j_7270 + 12.0), 3, 1, 22);
    }

    fn f_anon_1035(&self, a_7264: &R<S19>, j_7265: f64, w_7266: f64) {
        self.f_rug_1032(j_7265, w_7266, (-7), 7, 1036);
        self.f_fr_1019_4((-9), (j_7265 + 2.0), 7, 7, 10);
        self.f_fr_1019_4((-9), (j_7265 + 2.0), 7, 1, 11);
        self.f_fr_1019_4((-9), (j_7265 + 8.0), 7, 1, 15);
        self.f_fr_1019_4((-7), (j_7265 + 2.0), 1, 7, 12);
        self.f_fr_1019_4((-4), (j_7265 + 2.0), 1, 7, 12);
        self.f_fs_1018_5((-6), (j_7265 + 5.0), 23);
        self.f_fs_1018_5((-5), (j_7265 + 5.0), 23);
        self.f_fr_1019_4(2, (j_7265 + 2.0), 7, 7, 10);
        self.f_fr_1019_4(2, (j_7265 + 2.0), 7, 1, 11);
        self.f_fr_1019_4(2, (j_7265 + 8.0), 7, 1, 15);
        self.f_fr_1019_4(4, (j_7265 + 2.0), 1, 7, 12);
        self.f_fr_1019_4(7, (j_7265 + 2.0), 1, 7, 12);
        self.f_fs_1018_5(5, (j_7265 + 5.0), 23);
        self.f_fs_1018_5(6, (j_7265 + 5.0), 23);
        self.f_fr_1019_4((-4), (j_7265 - 3.0), 8, 3, 29);
        self.f_fr_1019_4((-4), (j_7265 - 3.0), 8, 1, 26);
        self.f_fr_1019_4((-2), (j_7265 - 3.0), 1, 3, 26);
        self.f_fr_1019_4(1, (j_7265 - 3.0), 1, 3, 26);
    }

    fn f_anon_1033(&self, a_7256: &R<S19>, j_7257: f64, w_7258: f64, n_7259: f64) {
        let mut i_7260: i64 = 0;
        self.f_fr_1019_4((-13), (j_7257 + 1.0), 5, 5, 10);
        self.f_fr_1019_4((-13), (j_7257 + 1.0), 5, 1, 11);
        self.f_fr_1019_4((-13), (j_7257 + 5.0), 5, 1, 15);
        self.f_fr_1019_4((-11), (j_7257 + 1.0), 1, 5, 12);
        self.f_rug_1032(j_7257, w_7258, (-6), 6, 1034);
        if (w_7258 > 8.0) {
            i_7260 = (-6);
            'l1: while (i_7260 < 7) {
                self.f_fs_1018_5((i_7260 + (if (n_7259 > 1.0) { 1 } else { 0 })), (j_7257 + w_7258), 27);
                self.f_fs_1018_5((i_7260 + (if (n_7259 > 1.0) { 1 } else { 0 })), ((j_7257 + w_7258) + 1.0), 27);
                i_7260 = (i_7260 + 2);;
            }
        }
        self.f_fr_1019_4((-5), (j_7257 - 2.0), 9, 2, 10);
        self.f_fr_1019_4((-5), (j_7257 - 2.0), 9, 1, 11);
    }

    fn call5(&self, f_: u16, a0_: &R<S19>, a1_: f64, a2_: f64, a3_: f64, a4_: f64) {
        match f_ {
            1045 => { self.f_anon_1045(a0_, a1_, a2_, a3_); },
            1042 => { self.f_anon_1042(a0_, a1_, a2_, a3_); },
            1039 => { self.f_anon_1039(a0_, a1_, a2_); },
            1037 => { self.f_anon_1037(a0_, a1_, a2_, a3_); },
            1035 => { self.f_anon_1035(a0_, a1_, a2_); },
            1033 => { self.f_anon_1033(a0_, a1_, a2_, a3_); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_1034(&self, x_7261: f64, y_7262: f64) -> f64 {
        let mut q_7263: f64 = f64::NAN;
        q_7263 = (m::abs(((x_7261 % 6.0) - 3.0)) + m::abs((y_7262 - 4.0)));
        return ((if (q_7263 == 0.0) { 26 } else { (if (q_7263 == 2.0) { 9 } else { (if (y_7262 > 6.0) { 16 } else { 8 }) }) }) as f64);
    }

    fn f_anon_1036(&self, x_7267: f64, y_7268: f64) -> f64 {
        return ((if (((x_7267 + y_7268) % 4.0) == 0.0) { 16 } else { 8 }) as f64);
    }

    fn f_anon_1038(&self, x_7273: f64, y_7274: f64) -> f64 {
        return ((if ((y_7274 == 2.0) || (y_7274 == 6.0)) { 30 } else { (if (y_7274 == 4.0) { 16 } else { 8 }) }) as f64);
    }

    fn f_anon_1040(&self, x_7279: f64, y_7280: f64) -> f64 {
        return ((if (((y_7280 + m::abs(((x_7279 % 4.0) - 2.0))) % 4.0) == 2.0) { 9 } else { 8 }) as f64);
    }

    fn f_anon_1043(&self, x_7290: f64, y_7291: f64) -> f64 {
        return ((if (y_7291 == 7.0) { 16 } else { 8 }) as f64);
    }

    fn f_anon_1046(&self, x_7300: f64, y_7301: f64) -> f64 {
        return ((if ((y_7301 == 2.0) || (y_7301 == 6.0)) { 9 } else { (if (((x_7300 + ((if (y_7301 > 4.0) { 2 } else { 0 }) as f64)) % 4.0) == 2.0) { 26 } else { (if (y_7301 > 6.0) { 16 } else { 8 }) }) }) as f64);
    }

    fn call6(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            1034 => self.f_anon_1034(a0_, a1_),
            1036 => self.f_anon_1036(a0_, a1_),
            1038 => self.f_anon_1038(a0_, a1_),
            1040 => self.f_anon_1040(a0_, a1_),
            1043 => self.f_anon_1043(a0_, a1_),
            1046 => self.f_anon_1046(a0_, a1_),
            _ => undef_fn(f_),
        }
    }
}
