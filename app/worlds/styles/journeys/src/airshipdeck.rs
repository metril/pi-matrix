// Converted from the JS world "airshipdeck" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("airshipdeck.bin");
static BLOBS: [&[u8]; 13] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/2429de796b.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    jad3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jad3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// hr tw d v cl rb rw rt fq fa fn cv slu fld wet ha wh k sw bl lift pl pt bu g gw iw
    d: [Cell<f64>; 27],
    x: Extra<f64>,
    w_: JC<R<S18>>,
    pr_: JC<R<S19>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    o_: JC<R<S22>>,
    fb_: JC<Arr<R<S23>>>,
    is_: JC<Arr<f64>>,
    sfr_: JC<R<S24>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), o_: Ld::ld(r), fb_: Ld::ld(r), is_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 27] = [Sym(242), Sym(243), Sym(102), Sym(120), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(143), Sym(144), Sym(146), Sym(147), Sym(148), Sym(251), Sym(109), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(105), Sym(258), Sym(259)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 242 => Some(0), 243 => Some(1), 102 => Some(2), 120 => Some(3), 244 => Some(4), 245 => Some(5), 246 => Some(6), 247 => Some(7), 248 => Some(8), 249 => Some(9), 250 => Some(10), 143 => Some(11), 144 => Some(12), 146 => Some(13), 147 => Some(14), 148 => Some(15), 251 => Some(16), 109 => Some(17), 252 => Some(18), 253 => Some(19), 254 => Some(20), 255 => Some(21), 256 => Some(22), 257 => Some(23), 105 => Some(24), 258 => Some(25), 259 => Some(26), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S34>>,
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
static K_S12: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(138), Sym(139), Sym(133), Sym(142), Sym(149), Sym(145), Sym(135), Sym(141), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 138 => Some(3), 139 => Some(4), 133 => Some(5), 142 => Some(6), 149 => Some(7), 145 => Some(8), 135 => Some(9), 141 => Some(10), 134 => Some(11), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S21> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S21>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    grass_: Cell<f64>,
    hedge_: Cell<f64>,
    wood_: Cell<f64>,
    road_: Cell<f64>,
    sand_: Cell<f64>,
    wat_: Cell<f64>,
    deep_: Cell<f64>,
    shal_: Cell<f64>,
    alp_: Cell<f64>,
    scree_: Cell<f64>,
    wl_: Cell<f64>,
    ws_: Cell<f64>,
    rf_: Cell<f64>,
    rs_: Cell<f64>,
    bl_: Cell<f64>,
    bs_: Cell<f64>,
    st_: Cell<f64>,
    ss_: Cell<f64>,
    tr_: Cell<f64>,
    ts_: Cell<f64>,
    hl_: Cell<f64>,
    hs_: Cell<f64>,
    pk_: Cell<f64>,
    ps_: Cell<f64>,
    sn_: Cell<f64>,
    sd_: Cell<f64>,
    red_: Cell<f64>,
    win_: Cell<f64>,
    dk_: Cell<f64>,
    hm_: Cell<f64>,
    or_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { grass_: Ld::ld(r), hedge_: Ld::ld(r), wood_: Ld::ld(r), road_: Ld::ld(r), sand_: Ld::ld(r), wat_: Ld::ld(r), deep_: Ld::ld(r), shal_: Ld::ld(r), alp_: Ld::ld(r), scree_: Ld::ld(r), wl_: Ld::ld(r), ws_: Ld::ld(r), rf_: Ld::ld(r), rs_: Ld::ld(r), bl_: Ld::ld(r), bs_: Ld::ld(r), st_: Ld::ld(r), ss_: Ld::ld(r), tr_: Ld::ld(r), ts_: Ld::ld(r), hl_: Ld::ld(r), hs_: Ld::ld(r), pk_: Ld::ld(r), ps_: Ld::ld(r), sn_: Ld::ld(r), sd_: Ld::ld(r), red_: Ld::ld(r), win_: Ld::ld(r), dk_: Ld::ld(r), hm_: Ld::ld(r), or_: Ld::ld(r) } } }
pub struct S14 {
    X_: Cell<f64>,
    q_: Cell<f64>,
    s_: JC<R<S15>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { X_: Ld::ld(r), q_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S15 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    d_: JC<Ta<u8>>,
    lit_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { w_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r), lit_: Ld::ld(r) } } }
pub struct S16 {
    b_: Cell<f64>,
    w_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { b_: Ld::ld(r), w_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S17 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    d_: JC<Ta<u8>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { w_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S18 {
    /// storm rain downpour fog sleet lightning windy hail clear partly cloudy snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(134), Sym(133), Sym(142), Sym(139), Sym(145), Sym(141), Sym(137), Sym(149), Sym(136), Sym(140), Sym(138), Sym(135)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 133 => Some(1), 142 => Some(2), 139 => Some(3), 145 => Some(4), 141 => Some(5), 137 => Some(6), 149 => Some(7), 136 => Some(8), 140 => Some(9), 138 => Some(10), 135 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// downpour snow rain storm sleet hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 6] = [Sym(142), Sym(135), Sym(133), Sym(134), Sym(145), Sym(149)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 135 => Some(1), 133 => Some(2), 134 => Some(3), 145 => Some(4), 149 => Some(5), _ => None } }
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
static K_S20: [Sym; 12] = [Sym(136), Sym(140), Sym(137), Sym(138), Sym(139), Sym(133), Sym(142), Sym(149), Sym(145), Sym(135), Sym(141), Sym(134)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 138 => Some(3), 139 => Some(4), 133 => Some(5), 142 => Some(6), 149 => Some(7), 145 => Some(8), 135 => Some(9), 141 => Some(10), 134 => Some(11), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    s_: JC<Arr<Arr<[f64; 3]>>>,
    a_: JC<Arr<[f64; 3]>>,
    r_: JC<Arr<[f64; 3]>>,
    l_: Cell<[f64; 3]>,
    v_: Cell<f64>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    k_: Cell<f64>,
    f_: Cell<[f64; 3]>,
    i_: Cell<[f64; 3]>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { s_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), k_: Ld::ld(r), f_: Ld::ld(r), i_: Ld::ld(r) } } }
pub struct S22 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S23 {
    a_: Cell<f64>,
    b_: Cell<f64>,
    o_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { a_: Ld::ld(r), b_: Ld::ld(r), o_: Ld::ld(r) } } }
pub struct S24 {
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S25 {
    /// clear partly windy rain downpour hail sleet snow
    d: [Cell<[f64; 3]>; 8],
    x: Extra<[f64; 3]>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 8] = [Sym(136), Sym(140), Sym(137), Sym(133), Sym(142), Sym(149), Sym(145), Sym(135)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 140 => Some(1), 137 => Some(2), 133 => Some(3), 142 => Some(4), 149 => Some(5), 145 => Some(6), 135 => Some(7), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 5] = [Sym(133), Sym(142), Sym(134), Sym(145), Sym(149)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 142 => Some(1), 134 => Some(2), 145 => Some(3), 149 => Some(4), _ => None } }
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
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S31 {
    /// rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 6],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 6] = [Sym(133), Sym(142), Sym(149), Sym(145), Sym(135), Sym(134)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 142 => Some(1), 149 => Some(2), 145 => Some(3), 135 => Some(4), 134 => Some(5), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// b n h w v t o
    d: [Cell<[f64; 3]>; 7],
    x: Extra<[f64; 3]>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 7] = [Sym(100), Sym(112), Sym(106), Sym(121), Sym(120), Sym(118), Sym(113)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 112 => Some(1), 106 => Some(2), 121 => Some(3), 120 => Some(4), 118 => Some(5), 113 => Some(6), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// big small
    d: [JC<Arr<Arr<Sym>>>; 2],
    x: Extra<Arr<Arr<Sym>>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 2] = [Sym(156), Sym(151)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 156 => Some(0), 151 => Some(1), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<Arr<Sym>> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<Sym>>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S10>,
    g_hc_7: NMap<[f64; 3]>,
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
    g_HOUR_6381: R<S11>,
    g_SC_6382: R<S12>,
    g_PN_6383: Arr<Sym>,
    g_OPEN_6384: R<S20>,
    g_D_6385: Cell<f64>,
    g_U_6386: Cell<f64>,
    g_N_6387: Cell<f64>,
    g_S_6388: JC<R<S7>>,
    g_t_6389: Cell<f64>,
    g_dt_6390: Cell<f64>,
    g_w1_6391: JC<R<S18>>,
    g_pr_6392: JC<R<S19>>,
    g_SK_6393: JC<Arr<Arr<f64>>>,
    g_AMB_6394: JC<Arr<f64>>,
    g_DAMB_6395: JC<Arr<f64>>,
    g_LMP_6396: Cell<f64>,
    g_HZ_6397: Cell<f64>,
    g_HZC_6398: JC<Arr<f64>>,
    g_SUN_6399: Cell<f64>,
    g_MOON_6400: Cell<f64>,
    g_WD_6401: Cell<f64>,
    g_RC_6403: JC<NMap<NMap<Arr<f64>>>>,
    g_NLIT_6404: Cell<f64>,
    g_cv_6405: Cell<f64>,
    g_slu_6406: Cell<f64>,
    g_fld_6407: Cell<f64>,
    g_wet_6408: Cell<f64>,
    g_ha_6409: Cell<f64>,
    g_fl_6410: Cell<f64>,
    g_GX_6411: Cell<f64>,
    g_GA_6412: Cell<f64>,
    g_LMX_6413: Cell<f64>,
    g_LMY_6414: Cell<f64>,
    g_TL_6415: Ta<i16>,
    g_TA_6416: Cell<f64>,
    g_HE_6417: Cell<f64>,
    g_PT_6428: Arr<R<S30>>,
    g_K_6429: R<S13>,
    g_LIT_6430: Arr<f64>,
    g_LUT_6434: Ta<f64>,
    g_GM_6435: JC<Arr<Ta<u8>>>,
    g_GW_6436: JC<Arr<f64>>,
    g_SP_6437: JC<Arr<R<S14>>>,
    g_QH_6438: Ta<u8>,
    g_FLR_6439: JC<Arr<Ta<i8>>>,
    g_ISL_6440: JC<Arr<R<S17>>>,
    g_EDG_6441: Arr<f64>,
    g_B_6446: JC<R<S15>>,
    g_GC_6463: Cell<[f64; 3]>,
    g_BO_6469: Arr<[f64; 3]>,
    g_FQ_6472: [f64; 6],
    g_CT_6474: JC<Arr<Arr<f64>>>,
    g_IO_6477: Arr<R<S16>>,
    g_IG_6478: Arr<[f64; 2]>,
    g_EDGE_6483: R<S31>,
    g_GO_6489: R<S33>,
    g_EY_6498: Arr<f64>,
    g_RT_6499: Arr<f64>,
    g_DK_6500: Arr<f64>,
    g_EM_6501: Ta<u8>,
    g_RP_6503: Arr<[f64; 4]>,
    g_BX_6505: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "airshipdeck";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_HOUR_6381: Ld::ld(r), g_SC_6382: Ld::ld(r), g_PN_6383: Ld::ld(r), g_OPEN_6384: Ld::ld(r), g_D_6385: Ld::ld(r), g_U_6386: Ld::ld(r), g_N_6387: Ld::ld(r), g_S_6388: Ld::ld(r), g_t_6389: Ld::ld(r), g_dt_6390: Ld::ld(r), g_w1_6391: Ld::ld(r), g_pr_6392: Ld::ld(r), g_SK_6393: Ld::ld(r), g_AMB_6394: Ld::ld(r), g_DAMB_6395: Ld::ld(r), g_LMP_6396: Ld::ld(r), g_HZ_6397: Ld::ld(r), g_HZC_6398: Ld::ld(r), g_SUN_6399: Ld::ld(r), g_MOON_6400: Ld::ld(r), g_WD_6401: Ld::ld(r), g_RC_6403: Ld::ld(r), g_NLIT_6404: Ld::ld(r), g_cv_6405: Ld::ld(r), g_slu_6406: Ld::ld(r), g_fld_6407: Ld::ld(r), g_wet_6408: Ld::ld(r), g_ha_6409: Ld::ld(r), g_fl_6410: Ld::ld(r), g_GX_6411: Ld::ld(r), g_GA_6412: Ld::ld(r), g_LMX_6413: Ld::ld(r), g_LMY_6414: Ld::ld(r), g_TL_6415: Ld::ld(r), g_TA_6416: Ld::ld(r), g_HE_6417: Ld::ld(r), g_PT_6428: Ld::ld(r), g_K_6429: Ld::ld(r), g_LIT_6430: Ld::ld(r), g_LUT_6434: Ld::ld(r), g_GM_6435: Ld::ld(r), g_GW_6436: Ld::ld(r), g_SP_6437: Ld::ld(r), g_QH_6438: Ld::ld(r), g_FLR_6439: Ld::ld(r), g_ISL_6440: Ld::ld(r), g_EDG_6441: Ld::ld(r), g_B_6446: Ld::ld(r), g_GC_6463: Ld::ld(r), g_BO_6469: Ld::ld(r), g_FQ_6472: Ld::ld(r), g_CT_6474: Ld::ld(r), g_IO_6477: Ld::ld(r), g_IG_6478: Ld::ld(r), g_EDGE_6483: Ld::ld(r), g_GO_6489: Ld::ld(r), g_EY_6498: Ld::ld(r), g_RT_6499: Ld::ld(r), g_DK_6500: Ld::ld(r), g_EM_6501: Ld::ld(r), g_RP_6503: Ld::ld(r), g_BX_6505: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1053(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8493: i64 = 0;
        let mut k_3_8494: i64 = 0;
        let mut k_4_8495: i64 = 0;
        let mut i_2_8496: i64 = 0;
        let mut i_3_8497: i64 = 0;
        let mut i_4_8498: i64 = 0;
        let mut p_2_8503: i64 = 0;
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
        i_2_8496 = 0;;
        'l2: while (i_2_8496 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8496 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8496 = i_2_8496 + 1;
        }
        i_3_8497 = 0;;
        'l3: while (i_3_8497 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8497 = i_3_8497 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8498 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8498 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8498 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8498; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8498, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8498, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8493 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8498; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8493) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8494 = (H_3761.geti(i_4_8498) - p_3765);;
                    k_4_8495 = (if (k_3_8494 < (-1)) { 0 } else { (if (k_3_8494 < 0) { 1 } else { (if (k_3_8494 == 0) { 2 } else { (if (k_3_8494 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8503 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8498; let t6 = self.f_sym_594((4096 + (((p_2_8503 * 5) + k_4_8495) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_hsh_938_0(&self, n_6531: i64) -> f64 {
        let mut n_2_9839: f64 = f64::NAN;
        n_2_9839 = (m::sin((((n_6531 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9839 - (i64f(m::floor(n_2_9839)) as f64));
    }

    fn f_lerp_937_0(&self, a_6528: f64, b_6529: f64, t_6530: f64) -> f64 {
        return (a_6528 + ((b_6529 - a_6528) * t_6530));
    }

    fn f_n1_949(&self, x_6602: f64, s_6603: i64) -> f64 {
        let mut i_6604: i64 = 0;
        let mut f_6605: f64 = f64::NAN;
        let mut f_2_9864: f64 = f64::NAN;
        i_6604 = i64f(m::floor(x_6602));
        f_6605 = (x_6602 - (i_6604 as f64));
        f_2_9864 = ((f_6605 * f_6605) * (3.0 - (2.0 * f_6605)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((i_6604 + (s_6603 * 131))), self.f_hsh_938_0(((i_6604 + 1) + (s_6603 * 131))), f_2_9864);
    }

    fn f_seaL_964_0(&self, q_6655: f64) -> f64 {
        return (((1345.0 + (60.0 * self.f_n1_949((q_6655 / 5.5), 71))) + (26.0 * self.f_n1_949((q_6655 / 1.9), 72))) - (q_6655 * 1.4));
    }

    fn f_seaR_965_0(&self, q_6656: f64) -> f64 {
        return (((2030.0 - (70.0 * self.f_n1_949((q_6656 / 6.5), 73))) - (26.0 * self.f_n1_949((q_6656 / 2.1), 74))) + (q_6656 * 1.2));
    }

    fn f_rivQ_966(&self, X_6657: f64) -> f64 {
        return ((18.5 + ((7.5 * m::sin((X_6657 / 41.0))) * (0.7 + (0.5 * m::sin((X_6657 / 230.0)))))) + (3.0 * m::sin(((X_6657 / 97.0) + 1.0))));
    }

    fn f_clamp_936_0(&self, v_6525: f64, a_6526: f64, b_6527: i64) -> f64 {
        return (if (v_6525 < a_6526) { a_6526 } else { (if (v_6525 > (b_6527 as f64)) { (b_6527 as f64) } else { v_6525 }) });
    }

    fn f_clamp_936_1(&self, v_6525: f64, a_6526: f64, b_6527: f64) -> f64 {
        return (if (v_6525 < a_6526) { a_6526 } else { (if (v_6525 > b_6527) { b_6527 } else { v_6525 }) });
    }

    fn f_sm_948(&self, q_6601: f64) -> f64 {
        let mut q_2_9863: f64 = f64::NAN;
        q_2_9863 = self.f_clamp_936_1(q_6601, 0.0, 1.0);;
        return ((q_2_9863 * q_2_9863) * (3.0 - (2.0 * q_2_9863)));
    }

    fn f_hsh_938_1(&self, n_6531: f64) -> f64 {
        let mut n_2_9839: f64 = f64::NAN;
        n_2_9839 = (m::sin(((n_6531 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9839 - (i64f(m::floor(n_2_9839)) as f64));
    }

    fn f_matAt_967(&self, X_6658: f64, q_6659: f64) -> f64 {
        let mut sl_6660: f64 = f64::NAN;
        let mut sr_6661: f64 = f64::NAN;
        let mut Z_6662: f64 = f64::NAN;
        let mut j_6663: i64 = 0;
        let mut s_6664: f64 = f64::NAN;
        let mut w_6665: f64 = f64::NAN;
        let mut u_6666: f64 = f64::NAN;
        let mut i_6667: i64 = 0;
        let mut h_6668: f64 = f64::NAN;
        let mut e_6669: f64 = f64::NAN;
        let mut c_6670: i64 = 0;
        let mut s_2_9877: f64 = f64::NAN;
        let mut e_3_9880: f64 = f64::NAN;
        let mut e_4_9881: f64 = f64::NAN;
        let mut w_3_9883: f64 = f64::NAN;
        sl_6660 = self.f_seaL_964_0(q_6659);
        sr_6661 = self.f_seaR_965_0(q_6659);
        Z_6662 = (34.0 / q_6659);
        j_6663 = 0;
        if ((X_6658 > sl_6660) && (X_6658 < sr_6661)) {
            s_6664 = (m::min((X_6658 - sl_6660), (sr_6661 - X_6658)) / Z_6662);;
            return (if (s_6664 < 1.6) { self.g_K_6429.sand_.get() } else { (if (s_6664 < (5.0 + (2.0 * self.f_n1_949((X_6658 / 30.0), 5)))) { self.g_K_6429.shal_.get() } else { (if (s_6664 < (16.0 + (8.0 * self.f_n1_949(((X_6658 / 60.0) + q_6659), 6)))) { self.g_K_6429.wat_.get() } else { self.g_K_6429.deep_.get() }) }) });
        }
        if ((X_6658 > 2010.0) || (X_6658 < 890.0)) {
            e_6669 = self.f_rivQ_966(X_6658);;
            s_2_9877 = ((self.f_rivQ_966((X_6658 + 1.0)) - e_6669) * Z_6662);;
            w_6665 = ((0.62 + (q_6659 * 0.066)) * self.f_clamp_936_0(((900.0 - (if (X_6658 > 2000.0) { (X_6658 - 2600.0) } else { X_6658 })) / 160.0), 0.25, 1));;
            if ((m::abs((q_6659 - e_6669)) / m::sqrt((1.0 + (s_2_9877 * s_2_9877)))) < w_6665) {
                return self.g_K_6429.wat_.get();
            }
            if (((m::abs((q_6659 - e_6669)) / m::sqrt((1.0 + (s_2_9877 * s_2_9877)))) < (w_6665 + 0.7)) && (q_6659 > 9.0)) {
                return (if ((X_6658 % 90.0) < 50.0) { self.g_K_6429.hedge_.get() } else { 8.0 });
            }
        }
        h_6668 = (self.f_sm_948(((X_6658 - 880.0) / 70.0)) * self.f_sm_948(((1300.0 - X_6658) / 60.0)));;
        if (h_6668 > ((0.5 + (0.4 * (self.f_n1_949((X_6658 / 23.0), 8) - 0.5))) + (0.3 * (self.f_n1_949((q_6659 / 3.0), 9) - 0.5)))) {
            e_3_9880 = ((self.f_n1_949(((X_6658 / 34.0) + (q_6659 * 0.5)), 12) * 0.6) + (self.f_n1_949(((X_6658 / 13.0) - q_6659), 13) * 0.4));;
            return (if (e_3_9880 > 0.62) { self.g_K_6429.scree_.get() } else { (if (e_3_9880 < 0.33) { self.g_K_6429.wood_.get() } else { self.g_K_6429.alp_.get() }) });
        }
        e_4_9881 = (((self.f_n1_949(((X_6658 / 46.0) + (q_6659 * 0.33)), 21) * 0.62) + (self.f_n1_949(((X_6658 / 17.0) - (q_6659 * 0.21)), 22) * 0.38)) + (if ((X_6658 > 640.0) && (X_6658 < 900.0)) { 0.17 } else { 0.0 }));;
        if ((e_4_9881 > 0.72) && (q_6659 > 3.0)) {
            return self.g_K_6429.wood_.get();
        }
        if ((q_6659 > 24.0) && (m::abs(((q_6659 - 30.5) - (1.6 * m::sin((X_6658 / 70.0))))) < 0.62)) {
            return self.g_K_6429.road_.get();
        }
        'l1: while (self.g_EDG_6441.get((j_6663 + 1)) <= q_6659) {
            j_6663 = j_6663 + 1;
        }
        if (((q_6659 > 12.0) && ((q_6659 - self.g_EDG_6441.get(j_6663)) < 0.62)) && (self.f_n1_949((X_6658 / 40.0), j_6663) > 0.4)) {
            return self.g_K_6429.hedge_.get();
        }
        w_3_9883 = (((10.0 + (self.g_EDG_6441.get(j_6663) * 0.95)) * 34.0) / ((self.g_EDG_6441.get(j_6663) + m::min(self.g_EDG_6441.get((j_6663 + 1)), 41.0)) / 2.0));;
        u_6666 = ((X_6658 + ((((q_6659 - self.g_EDG_6441.get(j_6663)) * (self.f_hsh_938_1(((j_6663 as f64) * 4.4)) - 0.5)) * 1.4) * Z_6662)) / w_3_9883);;
        i_6667 = i64f(m::floor((u_6666 + (0.55 * (self.f_hsh_938_1((((i64f(m::floor(u_6666)) as f64) * 3.7) + (j_6663 as f64))) - 0.5)))));;
        c_6670 = (i64f(m::floor((self.f_hsh_938_1((((i_6667 as f64) * 2.71) + ((j_6663 as f64) * 17.3))) * 8.0))) + 1);;
        if (c_6670 == (i64f(m::floor((self.f_hsh_938_1(((((i_6667 - 1) as f64) * 2.71) + ((j_6663 as f64) * 17.3))) * 8.0))) + 1)) {
            c_6670 = ((c_6670 % 8) + 1);;
        }
        return (c_6670 as f64);
    }

    fn f_sprite_968_0(&self, w_6671: i64, h_6672: i64) -> R<S15> {
        return { let a_ = R::new(S15 { w_: Cell::new((w_6671 as f64)), h_: Cell::new((h_6672 as f64)), d_: JC::new(Ta::<u8>::new(((w_6671 * h_6672) as f64))), lit_: Cell::new(f64::NAN) }); self.g_B_6446.set(a_.clone()); a_ };
    }

    fn f_br_969_0(&self, x_6673: i64, y_6674: i64, w_6675: i64, h_6676: i64, c_6677: f64) {
        let mut j_6678: i64 = 0;
        let mut i_6679: i64 = 0;
        j_6678 = 0.max(y_6674);
        'l1: while ((j_6678 as f64) < m::min(self.g_B_6446.r().h_.get(), ((y_6674 + h_6676) as f64))) {
            i_6679 = 0.max(x_6673);
            'l2: while ((i_6679 as f64) < m::min(self.g_B_6446.r().w_.get(), ((x_6673 + w_6675) as f64))) {
                self.g_B_6446.r().d_.r().setf((((j_6678 as f64) * self.g_B_6446.r().w_.get()) + (i_6679 as f64)), c_6677);;
                i_6679 = i_6679 + 1;
            }
            j_6678 = j_6678 + 1;
        }
    }

    fn f_tower_971(&self, x_6686: i64, yb_6687: i64, w_6688: i64, h_6689: i64, roof_6690: i64) {
        let mut i_6691: i64 = 0;
        let mut i_2_9885: i64 = 0;
        self.f_br_969_0(x_6686, (yb_6687 - h_6689), w_6688, h_6689, self.g_K_6429.st_.get());
        self.f_br_969_0(x_6686, (yb_6687 - h_6689), (i32i(w_6688) >> (1 & 31)), h_6689, self.g_K_6429.ss_.get());
        if (roof_6690 != 0) {
            i_6691 = 0;
            'l1: while ((i_6691 * 2) < (w_6688 + 1)) {
                self.f_br_969_0((x_6686 + i_6691), (((yb_6687 - h_6689) - 1) - (i_6691 * 2)), (w_6688 - (i_6691 * 2)), 2, (if (i_6691 != 0) { self.g_K_6429.bl_.get() } else { self.g_K_6429.bs_.get() }));
                i_6691 = i_6691 + 1;
            }
        } else {
            i_2_9885 = 0;;
            'l2: while (i_2_9885 < w_6688) {
                self.f_br_969_0((x_6686 + i_2_9885), ((yb_6687 - h_6689) - 1), 1, 1, self.g_K_6429.st_.get());
                i_2_9885 = (i_2_9885 + 2);;
            }
        }
        if (h_6689 > 5) {
            self.f_br_969_0((x_6686 + (i32i(w_6688) >> (1 & 31))), ((yb_6687 - h_6689) + 2), 1, 2, self.g_K_6429.win_.get());
        }
    }

    fn f_br_969_1(&self, x_6673: f64, y_6674: f64, w_6675: f64, h_6676: f64, c_6677: f64) {
        let mut j_6678: f64 = f64::NAN;
        let mut i_6679: f64 = f64::NAN;
        j_6678 = m::max(0.0, y_6674);
        'l1: while (j_6678 < m::min(self.g_B_6446.r().h_.get(), (y_6674 + h_6676))) {
            i_6679 = m::max(0.0, x_6673);
            'l2: while (i_6679 < m::min(self.g_B_6446.r().w_.get(), (x_6673 + w_6675))) {
                self.g_B_6446.r().d_.r().setf(((j_6678 * self.g_B_6446.r().w_.get()) + i_6679), c_6677);;
                i_6679 = i_6679 + 1.0;
            }
            j_6678 = j_6678 + 1.0;
        }
    }

    fn f_br_969_2(&self, x_6673: f64, y_6674: f64, w_6675: f64, h_6676: i64, c_6677: f64) {
        let mut j_6678: f64 = f64::NAN;
        let mut i_6679: f64 = f64::NAN;
        j_6678 = m::max(0.0, y_6674);
        'l1: while (j_6678 < m::min(self.g_B_6446.r().h_.get(), (y_6674 + (h_6676 as f64)))) {
            i_6679 = m::max(0.0, x_6673);
            'l2: while (i_6679 < m::min(self.g_B_6446.r().w_.get(), (x_6673 + w_6675))) {
                self.g_B_6446.r().d_.r().setf(((j_6678 * self.g_B_6446.r().w_.get()) + i_6679), c_6677);;
                i_6679 = i_6679 + 1.0;
            }
            j_6678 = j_6678 + 1.0;
        }
    }

    fn f_br_969_3(&self, x_6673: f64, y_6674: f64, w_6675: i64, h_6676: i64, c_6677: f64) {
        let mut j_6678: f64 = f64::NAN;
        let mut i_6679: f64 = f64::NAN;
        j_6678 = m::max(0.0, y_6674);
        'l1: while (j_6678 < m::min(self.g_B_6446.r().h_.get(), (y_6674 + (h_6676 as f64)))) {
            i_6679 = m::max(0.0, x_6673);
            'l2: while (i_6679 < m::min(self.g_B_6446.r().w_.get(), (x_6673 + (w_6675 as f64)))) {
                self.g_B_6446.r().d_.r().setf(((j_6678 * self.g_B_6446.r().w_.get()) + i_6679), c_6677);;
                i_6679 = i_6679 + 1.0;
            }
            j_6678 = j_6678 + 1.0;
        }
    }

    fn f_hs_970_0(&self, x_6680: f64, yb_6681: f64, w_6682: f64, h_6683: f64, c_6684: f64, sd_6685: i64) {
        self.f_br_969_1(x_6680, (yb_6681 - h_6683), w_6682, h_6683, self.g_K_6429.ws_.get());
        self.f_br_969_1((x_6680 + ((i32f(w_6682) >> (1 & 31)) as f64)), (yb_6681 - h_6683), (w_6682 - ((i32f(w_6682) >> (1 & 31)) as f64)), h_6683, self.g_K_6429.wl_.get());
        self.f_br_969_2(x_6680, ((yb_6681 - h_6683) - 1.0), w_6682, 1, (if (c_6684 == 1.0) { self.g_K_6429.bl_.get() } else { self.g_K_6429.rf_.get() }));
        if (w_6682 > 3.0) {
            self.f_br_969_2((x_6680 + 1.0), ((yb_6681 - h_6683) - 2.0), (w_6682 - 2.0), 1, (if (c_6684 == 1.0) { self.g_K_6429.bl_.get() } else { self.g_K_6429.rf_.get() }));
        }
        if (w_6682 > 5.0) {
            self.f_br_969_2((x_6680 + 2.0), ((yb_6681 - h_6683) - 3.0), (w_6682 - 4.0), 1, (if (c_6684 == 1.0) { self.g_K_6429.bs_.get() } else { self.g_K_6429.rs_.get() }));
        }
        if ((h_6683 > 1.0) && (self.f_hsh_938_0(sd_6685) < 0.75)) {
            self.f_br_969_3(((x_6680 + 1.0) + (i64f(m::floor((self.f_hsh_938_0((sd_6685 + 3)) * (w_6682 - 2.0)))) as f64)), (yb_6681 - 2.0), 1, 1, self.g_K_6429.win_.get());
        }
    }

    fn f_town_974(&self) -> R<S15> {
        let mut i_6714: i64 = 0;
        let mut r_6715: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut i_2_9893: i64 = 0;
        let _ = self.f_sprite_968_0(50, 21);
        r_6715 = Arr::<[f64; 5]>::of(vec![[3.0, 15.0, 6.0, 3.0, 0.0], [8.0, 13.0, 5.0, 3.0, 1.0], [13.0, 14.0, 7.0, 4.0, 0.0], [19.0, 11.0, 6.0, 3.0, 0.0], [31.0, 12.0, 6.0, 3.0, 0.0], [36.0, 14.0, 6.0, 4.0, 0.0], [41.0, 15.0, 5.0, 3.0, 1.0], [27.0, 14.0, 6.0, 3.0, 0.0], [6.0, 18.0, 7.0, 3.0, 0.0], [14.0, 18.0, 6.0, 3.0, 0.0], [21.0, 17.0, 6.0, 4.0, 1.0], [29.0, 18.0, 7.0, 3.0, 0.0], [37.0, 18.0, 6.0, 3.0, 0.0]]);
        self.f_tower_971(24, 14, 4, 7, 1);
        i_6714 = 0;;
        'l1: while (i_6714 < r_6715.len()) {
            self.f_hs_970_0(r_6715.at(i_6714)[0], r_6715.at(i_6714)[1], r_6715.at(i_6714)[2], r_6715.at(i_6714)[3], r_6715.at(i_6714)[4], ((i_6714 * 3) + 1));
            i_6714 = i_6714 + 1;
        }
        self.f_br_969_0(1, 17, 48, 4, self.g_K_6429.st_.get());
        self.f_br_969_0(1, 17, 48, 1, self.g_K_6429.wl_.get());
        i_2_9893 = 2;;
        'l2: while (i_2_9893 < 48) {
            self.f_br_969_0(i_2_9893, 16, 2, 1, self.g_K_6429.st_.get());
            i_2_9893 = (i_2_9893 + 3);;
        }
        self.f_br_969_0(1, 20, 48, 1, self.g_K_6429.ss_.get());
        self.f_tower_971(0, 21, 4, 8, 0);
        self.f_tower_971(46, 21, 4, 9, 1);
        self.f_tower_971(17, 21, 3, 7, 0);
        self.f_tower_971(31, 21, 3, 7, 0);
        self.f_br_969_0(24, 18, 2, 3, self.g_K_6429.dk_.get());
        return self.g_B_6446.get();
    }

    fn f_put_982(&self, X_6739: f64, q_6740: f64, s_6741: &R<S15>) {
        let _ = self.g_SP_6437.r().push(R::new(S14 { X_: Cell::new(X_6739), q_: Cell::new(q_6740), s_: JC::new(s_6741.clone()) }));
    }

    fn f_poly_959_0(&self, p_6647: &Arr<[f64; 2]>, x_6648: i64) -> f64 {
        let mut i_6649: i64 = 0;
        i_6649 = 1;
        'l1: while (i_6649 < p_6647.len()) {
            if ((x_6648 as f64) <= p_6647.at(i_6649)[0]) {
                return self.f_lerp_937_0(p_6647.at((i_6649 - 1))[1], p_6647.at(i_6649)[1], (((x_6648 as f64) - p_6647.at((i_6649 - 1))[0]) / (p_6647.at(i_6649)[0] - p_6647.at((i_6649 - 1))[0])));
            }
            i_6649 = i_6649 + 1;
        }
        return p_6647.at((p_6647.len() - 1))[1];
    }

    fn f_mount_972(&self, w_6692: i64, top_6693: &Arr<[f64; 2]>, sd_6694: i64, l_6695: f64, s_6696: f64, snow_6697: f64, cr_6698: f64) {
        let mut h_6699: f64 = f64::NAN;
        let mut x_6700: i64 = 0;
        let mut y_6701: f64 = f64::NAN;
        let mut k_6702: f64 = f64::NAN;
        let mut ap_6703: i64 = 0;
        let mut best_6704: f64 = f64::NAN;
        let mut T_6705: Arr<f64> = <Arr<f64>>::u();
        let mut q_6706: i64 = 0;
        let mut e_6707: f64 = f64::NAN;
        let mut x_2_9886: i64 = 0;
        h_6699 = self.g_B_6446.r().h_.get();
        ap_6703 = 0;
        best_6704 = 99.0;
        T_6705 = Arr::<f64>::of(vec![]);
        x_6700 = 0;;
        'l1: while (x_6700 < w_6692) {
            { let t0 = x_6700; let t1 = (i64f(m::round(((self.f_poly_959_0(&top_6693, x_6700) + ((self.f_n1_949(((x_6700 as f64) / 2.3), sd_6694) - 0.5) * cr_6698)) + (((self.f_n1_949(((x_6700 as f64) / 6.0), (sd_6694 + 1)) - 0.5) * cr_6698) * 1.4)))) as f64); T_6705.set(t0, t1); };
            if (T_6705.get(x_6700) < best_6704) {
                best_6704 = T_6705.get(x_6700);;
                ap_6703 = x_6700;;
            }
            x_6700 = x_6700 + 1;
        }
        x_2_9886 = 0;;
        'l2: while (x_2_9886 < w_6692) {
            y_6701 = m::max(0.0, T_6705.get(x_2_9886));;
            'l3: while (y_6701 < h_6699) {
                e_6707 = (((ap_6703 as f64) - ((y_6701 - best_6704) * 0.32)) + ((3.4 * (self.f_n1_949((y_6701 / 3.4), (sd_6694 + 2)) - 0.5)) * 2.0));;
                q_6706 = (((x_2_9886 as f64) > e_6707) as i64);;
                if (((q_6706 != 0) && (self.f_n1_949((((x_2_9886 as f64) - ((y_6701 - best_6704) * 0.9)) / 5.5), (sd_6694 + 5)) > 0.7)) && (y_6701 > (best_6704 + 3.0))) {
                    q_6706 = 0;;
                } else {
                    if ((!(q_6706 != 0) && (self.f_n1_949((((x_2_9886 as f64) + ((y_6701 - best_6704) * 0.8)) / 6.0), (sd_6694 + 6)) > 0.76)) && (y_6701 > (best_6704 + 4.0))) {
                        q_6706 = 1;;
                    }
                }
                k_6702 = (if (q_6706 != 0) { l_6695 } else { s_6696 });;
                if (tr(snow_6697) && (y_6701 < (((best_6704 + snow_6697) + ((5.0 * (self.f_n1_949(((x_2_9886 as f64) / 2.6), (sd_6694 + 7)) - 0.5)) * 2.0)) - (((x_2_9886 - ap_6703).abs() as f64) * 0.16)))) {
                    k_6702 = (if (q_6706 != 0) { self.g_K_6429.sn_.get() } else { self.g_K_6429.sd_.get() });;
                } else {
                    if (tr(snow_6697) && (y_6701 > ((h_6699 - 5.0) - (4.0 * self.f_n1_949(((x_2_9886 as f64) / 5.0), (sd_6694 + 8)))))) {
                        k_6702 = (if (q_6706 != 0) { self.g_K_6429.hm_.get() } else { self.g_K_6429.hs_.get() });;
                    }
                }
                self.g_B_6446.r().d_.r().setf(((y_6701 * self.g_B_6446.r().w_.get()) + (x_2_9886 as f64)), k_6702);;
                y_6701 = y_6701 + 1.0;
            }
            x_2_9886 = x_2_9886 + 1;
        }
    }

    fn f_castle_975(&self) -> R<S15> {
        let _ = self.f_sprite_968_0(38, 23);
        self.f_mount_972(38, &Arr::<[f64; 2]>::of(vec![[0.0, 22.0], [5.0, 19.0], [9.0, 14.0], [13.0, 12.0], [25.0, 12.0], [29.0, 15.0], [33.0, 19.0], [37.0, 22.0]]), 31, self.g_K_6429.hl_.get(), self.g_K_6429.hs_.get(), 0.0, 1.4);
        self.f_tower_971(11, 13, 4, 7, 1);
        self.f_tower_971(23, 14, 4, 8, 1);
        self.f_br_969_0(14, 8, 10, 6, self.g_K_6429.st_.get());
        self.f_br_969_0(14, 8, 4, 6, self.g_K_6429.ss_.get());
        self.f_tower_971(17, 9, 5, 6, 1);
        self.f_br_969_0(16, 10, 1, 1, self.g_K_6429.win_.get());
        self.f_br_969_0(21, 10, 1, 1, self.g_K_6429.win_.get());
        return self.g_B_6446.get();
    }

    fn f_hs_970_1(&self, x_6680: i64, yb_6681: i64, w_6682: i64, h_6683: i64, c_6684: i64, sd_6685: i64) {
        self.f_br_969_0(x_6680, (yb_6681 - h_6683), w_6682, h_6683, self.g_K_6429.ws_.get());
        self.f_br_969_0((x_6680 + (i32i(w_6682) >> (1 & 31))), (yb_6681 - h_6683), (w_6682 - (i32i(w_6682) >> (1 & 31))), h_6683, self.g_K_6429.wl_.get());
        self.f_br_969_0(x_6680, ((yb_6681 - h_6683) - 1), w_6682, 1, (if (c_6684 == 1) { self.g_K_6429.bl_.get() } else { self.g_K_6429.rf_.get() }));
        if (w_6682 > 3) {
            self.f_br_969_0((x_6680 + 1), ((yb_6681 - h_6683) - 2), (w_6682 - 2), 1, (if (c_6684 == 1) { self.g_K_6429.bl_.get() } else { self.g_K_6429.rf_.get() }));
        }
        if (w_6682 > 5) {
            self.f_br_969_0((x_6680 + 2), ((yb_6681 - h_6683) - 3), (w_6682 - 4), 1, (if (c_6684 == 1) { self.g_K_6429.bs_.get() } else { self.g_K_6429.rs_.get() }));
        }
        if ((h_6683 > 1) && (self.f_hsh_938_0(sd_6685) < 0.75)) {
            self.f_br_969_0(((x_6680 + 1) + i64f(m::floor((self.f_hsh_938_0((sd_6685 + 3)) * ((w_6682 - 2) as f64))))), (yb_6681 - 2), 1, 1, self.g_K_6429.win_.get());
        }
    }

    fn f_cape_976(&self) -> R<S15> {
        let mut x_6716: i64 = 0;
        let mut y_6717: i64 = 0;
        let _ = self.f_sprite_968_0(44, 23);
        self.f_mount_972(44, &Arr::<[f64; 2]>::of(vec![[0.0, 22.0], [6.0, 17.0], [14.0, 14.0], [26.0, 14.0], [36.0, 16.0], [40.0, 19.0], [43.0, 22.0]]), 41, self.g_K_6429.pk_.get(), self.g_K_6429.ps_.get(), 0.0, 1.2);
        x_6716 = 0;;
        'l1: while (x_6716 < 44) {
            y_6717 = 0;;
            'l2: while (y_6717 < 23) {
                if (self.g_B_6446.r().d_.r().geti(((y_6717 * 44) + x_6716)) != 0) {
                    self.f_br_969_0(x_6716, y_6717, 1, 2, (if (x_6716 > 20) { self.g_K_6429.hl_.get() } else { self.g_K_6429.hm_.get() }));
                    break 'l2;
                }
                y_6717 = y_6717 + 1;
            }
            x_6716 = x_6716 + 1;
        }
        self.f_br_969_0(24, 3, 4, 12, self.g_K_6429.wl_.get());
        self.f_br_969_0(24, 3, 1, 12, self.g_K_6429.ws_.get());
        self.f_br_969_0(24, 6, 4, 2, self.g_K_6429.red_.get());
        self.f_br_969_0(24, 10, 4, 2, self.g_K_6429.red_.get());
        self.f_br_969_0(23, 2, 6, 1, self.g_K_6429.dk_.get());
        self.f_br_969_0(24, 0, 4, 2, self.g_K_6429.win_.get());
        self.f_br_969_0(25, (-1), 2, 1, self.g_K_6429.red_.get());
        self.f_hs_970_1(31, 15, 6, 3, 0, 1);
        return self.g_B_6446.get();
    }

    fn f_peak_979(&self, w_6725: i64, h_6726: i64, sd_6727: i64, a_6728: f64, b_6729: f64) -> R<S15> {
        let _ = self.f_sprite_968_0(w_6725, h_6726);
        self.f_mount_972(w_6725, &Arr::<[f64; 2]>::of(vec![[0.0, ((h_6726 - 1) as f64)], [(((w_6725 as f64) * a_6728) * 0.45), ((h_6726 as f64) * 0.62)], [(((w_6725 as f64) * a_6728) * 0.8), ((h_6726 as f64) * 0.26)], [((w_6725 as f64) * a_6728), 1.0], [((w_6725 as f64) * (a_6728 + 0.08)), ((h_6726 as f64) * 0.16)], [((w_6725 as f64) * b_6729), ((h_6726 as f64) * 0.36)], [((w_6725 as f64) * (b_6729 + 0.1)), ((h_6726 as f64) * 0.44)], [((w_6725 as f64) * 0.86), ((h_6726 as f64) * 0.76)], [((w_6725 - 1) as f64), ((h_6726 - 1) as f64)]]), sd_6727, self.g_K_6429.pk_.get(), self.g_K_6429.ps_.get(), ((h_6726 as f64) * 0.36), 1.8);
        return self.g_B_6446.get();
    }

    fn f_hill_978(&self, w_6721: i64, h_6722: i64, sd_6723: i64) -> R<S15> {
        let mut p_6724: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let _ = self.f_sprite_968_0(w_6721, h_6722);
        p_6724 = Arr::<[f64; 2]>::of(vec![[0.0, ((h_6722 - 1) as f64)], [((w_6721 as f64) * 0.16), ((h_6722 as f64) * 0.62)], [((w_6721 as f64) * (0.3 + (0.2 * self.f_hsh_938_0(sd_6723)))), 1.0], [((w_6721 as f64) * (0.58 + (0.1 * self.f_hsh_938_0((sd_6723 + 1))))), ((h_6722 as f64) * 0.24)], [((w_6721 as f64) * 0.8), ((h_6722 as f64) * 0.6)], [((w_6721 - 1) as f64), ((h_6722 - 1) as f64)]]);
        self.f_mount_972(w_6721, &p_6724, ((sd_6723 * 7) + 2), self.g_K_6429.hl_.get(), self.g_K_6429.hs_.get(), 0.0, 0.8);
        return self.g_B_6446.get();
    }

    fn f_village_977(&self, n_6718: i64, sd_6719: i64) -> R<S15> {
        let mut i_6720: i64 = 0;
        let _ = self.f_sprite_968_0(((n_6718 * 6) + 4), 11);
        if (n_6718 > 2) {
            self.f_tower_971((n_6718 * 3), 9, 3, 6, 1);
        }
        i_6720 = 0;;
        'l1: while (i_6720 < n_6718) {
            self.f_hs_970_1(((i_6720 * 6) + i64f(m::floor((self.f_hsh_938_0((i_6720 + sd_6719)) * 2.0)))), (8 + ((i32i(i_6720) & i32i(1)) * 3)), (5 + i64f(m::floor((self.f_hsh_938_0(((i_6720 * 3) + sd_6719)) * 2.0)))), (2 + (if ((i_6720 % 3) != 0) { 1 } else { 0 })), (if (self.f_hsh_938_0(((i_6720 * 7) + sd_6719)) < 0.2) { 1 } else { 0 }), ((i_6720 * 5) + sd_6719));
            i_6720 = i_6720 + 1;
        }
        return self.g_B_6446.get();
    }

    fn f_sprite_968_1(&self, w_6671: f64, h_6672: f64) -> R<S15> {
        return { let a_ = R::new(S15 { w_: Cell::new(w_6671), h_: Cell::new(h_6672), d_: JC::new(Ta::<u8>::new((w_6671 * h_6672))), lit_: Cell::new(f64::NAN) }); self.g_B_6446.set(a_.clone()); a_ };
    }

    fn f_br_969_4(&self, x_6673: i64, y_6674: f64, w_6675: i64, h_6676: f64, c_6677: f64) {
        let mut j_6678: f64 = f64::NAN;
        let mut i_6679: i64 = 0;
        j_6678 = m::max(0.0, y_6674);
        'l1: while (j_6678 < m::min(self.g_B_6446.r().h_.get(), (y_6674 + h_6676))) {
            i_6679 = 0.max(x_6673);
            'l2: while ((i_6679 as f64) < m::min(self.g_B_6446.r().w_.get(), ((x_6673 + w_6675) as f64))) {
                self.g_B_6446.r().d_.r().setf(((j_6678 * self.g_B_6446.r().w_.get()) + (i_6679 as f64)), c_6677);;
                i_6679 = i_6679 + 1;
            }
            j_6678 = j_6678 + 1.0;
        }
    }

    fn f_br_969_5(&self, x_6673: i64, y_6674: f64, w_6675: i64, h_6676: i64, c_6677: f64) {
        let mut j_6678: f64 = f64::NAN;
        let mut i_6679: i64 = 0;
        j_6678 = m::max(0.0, y_6674);
        'l1: while (j_6678 < m::min(self.g_B_6446.r().h_.get(), (y_6674 + (h_6676 as f64)))) {
            i_6679 = 0.max(x_6673);
            'l2: while ((i_6679 as f64) < m::min(self.g_B_6446.r().w_.get(), ((x_6673 + w_6675) as f64))) {
                self.g_B_6446.r().d_.r().setf(((j_6678 * self.g_B_6446.r().w_.get()) + (i_6679 as f64)), c_6677);;
                i_6679 = i_6679 + 1;
            }
            j_6678 = j_6678 + 1.0;
        }
    }

    fn f_grove_973(&self, w_6708: f64, h_6709: f64, sd_6710: i64) -> R<S15> {
        let mut x_6711: i64 = 0;
        let mut y_6712: f64 = f64::NAN;
        let mut a_6713: f64 = f64::NAN;
        let _ = self.f_sprite_968_1(w_6708, (h_6709 + 3.0));
        x_6711 = 0;;
        'l1: while ((x_6711 as f64) < w_6708) {
            a_6713 = ((h_6709 * m::pow(m::sin(((((x_6711 as f64) + 0.8) / (w_6708 + 0.6)) * 3.141592653589793)), 0.45)) * (0.55 + (0.45 * self.f_n1_949(((x_6711 as f64) / 6.0), sd_6710))));;
            a_6713 = (a_6713 + (if (((x_6711 + i64f(m::floor((self.f_hsh_938_0(sd_6710) * 3.0)))) % 3) == 0) { 1.6 } else { (if (((x_6711 + i64f(m::floor((self.f_hsh_938_0(sd_6710) * 3.0)))) % 3) == 1) { 0.6 } else { (-0.7) }) }));;
            y_6712 = (self.g_B_6446.r().h_.get() - (1.max(i64f(m::round(a_6713))) as f64));;
            self.f_br_969_4(x_6711, y_6712, 1, (self.g_B_6446.r().h_.get() - y_6712), self.g_K_6429.ts_.get());
            self.f_br_969_5(x_6711, y_6712, 1, 1.max(i64f(m::round((a_6713 * (if ((x_6711 % 3) == 1) { 0.6 } else { 0.4 }))))), self.g_K_6429.tr_.get());
            x_6711 = x_6711 + 1;
        }
        return self.g_B_6446.get();
    }

    fn f_isle_980(&self, w_6730: i64, h_6731: i64, sd_6732: i64) -> R<S15> {
        let _ = self.f_sprite_968_0(w_6730, h_6731);
        self.f_mount_972(w_6730, &Arr::<[f64; 2]>::of(vec![[0.0, ((h_6731 - 1) as f64)], [((w_6730 as f64) * 0.2), ((h_6731 as f64) * 0.4)], [((w_6730 as f64) * 0.45), 1.0], [((w_6730 as f64) * 0.7), ((h_6731 as f64) * 0.5)], [((w_6730 - 1) as f64), ((h_6731 - 1) as f64)]]), sd_6732, self.g_K_6429.hl_.get(), self.g_K_6429.hs_.get(), 0.0, 1.2);
        self.f_br_969_0(0, (h_6731 - 1), w_6730, 1, self.g_K_6429.sand_.get());
        return self.g_B_6446.get();
    }

    fn f_lerp_937_1(&self, a_6528: i64, b_6529: i64, t_6530: f64) -> f64 {
        return ((a_6528 as f64) + (((b_6529 - a_6528) as f64) * t_6530));
    }

    fn f_floorBuild_994(&self) {
        let mut j_6842: i64 = 0;
        let mut T_6843: Ta<i8> = <Ta<i8>>::u();
        let mut x_6844: i64 = 0;
        let mut h_6845: f64 = f64::NAN;
        let mut to_6846: f64 = f64::NAN;
        let mut L_6847: i64 = 0;
        let mut z_6848: f64 = f64::NAN;
        let mut i_6849: i64 = 0;
        let mut n_6850: i64 = 0;
        let mut i_3_9954: i64 = 0;
        self.g_FLR_6439.set(Arr::<Ta<i8>>::of(vec![]));;
        j_6842 = 0;
        'l1: while (j_6842 < 5) {
            T_6843 = Ta::<i8>::new(420.0);
            x_6844 = 0;
            h_6845 = 2.0;
            z_6848 = (0.45 + ((j_6842 as f64) * 0.2));
            n_6850 = 0;
            'l2: while (x_6844 < 420) {
                L_6847 = i64f(m::round(((7.0 + (22.0 * self.f_hsh_938_1((((j_6842 * 31) as f64) + ((n_6850 as f64) * 3.1))))) * (0.6 + ((j_6842 as f64) * 0.13)))));;
                to_6846 = ((m::pow(self.f_hsh_938_1((((j_6842 * 17) as f64) + ((n_6850 as f64) * 5.7))), 1.6) * 8.5) * z_6848);;
                i_6849 = 0;;
                'l3: while ((i_6849 < L_6847) && (x_6844 < 420)) {
                    h_6845 = (h_6845 + self.f_clamp_936_1((to_6846 - h_6845), (-0.9), (if (self.f_hsh_938_1((((x_6844 as f64) * 1.7) + (j_6842 as f64))) < 0.5) { 1.6 } else { 0.4 })));;
                    { let t0 = x_6844; let t1 = i64f(m::round((h_6845 + ((self.f_n1_949(((x_6844 as f64) / 2.4), (j_6842 + 60)) - 0.5) * 1.5)))); T_6843.seti(t0, t1); };
                    i_6849 = i_6849 + 1; x_6844 = x_6844 + 1;
                }
                n_6850 = n_6850 + 1;
            }
            i_3_9954 = 0;;
            'l4: while (i_3_9954 < 14) {
                { let t2 = (419 - i_3_9954); let t3 = i64f(m::round(self.f_lerp_937_1(T_6843.geti(0), T_6843.geti((419 - i_3_9954)), ((i_3_9954 as f64) / 14.0)))); T_6843.seti(t2, t3); };
                i_3_9954 = i_3_9954 + 1;
            }
            let _ = self.g_FLR_6439.r().push(T_6843.clone());
            j_6842 = j_6842 + 1;
        }
    }

    fn f_clamp_936_2(&self, v_6525: f64, a_6526: i64, b_6527: i64) -> f64 {
        return (if (v_6525 < (a_6526 as f64)) { (a_6526 as f64) } else { (if (v_6525 > (b_6527 as f64)) { (b_6527 as f64) } else { v_6525 }) });
    }

    fn f_islBuild_997(&self) {
        self.g_ISL_6440.set(self.g_IO_6477.clone().map(|b0_: R<S16>, b1_: i64| -> R<S17> { let mut e_6876: R<S16> = b0_; let mut n_6877: i64 = b1_;         let mut h_6878: f64 = f64::NAN;
        let mut x_6879: i64 = 0;
        let mut y_6880: f64 = f64::NAN;
        let mut d_6881: f64 = f64::NAN;
        let mut r_6882: f64 = f64::NAN;
        let mut T_6883: Arr<f64> = <Arr<f64>>::u();
        let mut s_6884: R<S17> = <R<S17>>::u();
        let mut x_2_9967: i64 = 0;
        let mut x_3_9968: i64 = 0;
        h_6878 = 0.0;
        T_6883 = Arr::<f64>::of(vec![]);
        x_6879 = 0;;
        'l1: while (x_6879 < e_6876.t_.r().len()) {
            h_6878 = m::max(h_6878, e_6876.t_.r().at(x_6879)[1]);;
            x_6879 = x_6879 + 1;
        }
        h_6878 = (h_6878 + ((if (n_6877 < 3) { 5 } else { 3 }) as f64));;
        s_6884 = R::new(S17 { w_: Cell::new(e_6876.w_.get()), h_: Cell::new(h_6878), d_: JC::new(Ta::<u8>::new((e_6876.w_.get() * h_6878))) });;
        x_2_9967 = 0;;
        'l2: while ((x_2_9967 as f64) < (e_6876.w_.get() + 6.0)) {
            { let t0 = x_2_9967; let t1 = (if ((x_2_9967 as f64) < e_6876.w_.get()) { (0.max(i64f(m::round((self.f_poly_959_0(&e_6876.t_.get(), x_2_9967) + (1.5 * (self.f_n1_949(((x_2_9967 as f64) / 2.4), (n_6877 + 80)) - 0.5)))))) as f64) } else { (h_6878 - 2.0) }); T_6883.set(t0, t1); };
            x_2_9967 = x_2_9967 + 1;
        }
        x_3_9968 = 0;;
        'l3: while ((x_3_9968 as f64) < e_6876.w_.get()) {
            y_6880 = T_6883.get(x_3_9968);;
            'l4: while (y_6880 < h_6878) {
                'c4: {
                    if ((y_6880 > (h_6878 - 3.0)) && (((x_3_9968 as f64) < (3.0 + (((y_6880 - h_6878) + 3.0) * 2.0))) || ((x_3_9968 as f64) > ((e_6876.w_.get() - 4.0) - (((y_6880 - h_6878) + 3.0) * 2.0))))) {
                        break 'c4;
                    }
                    r_6882 = ((y_6880 - T_6883.get(x_3_9968)) / (h_6878 - T_6883.get(x_3_9968)));;
                    d_6881 = (((((r_6882 * 0.5) + ((y_6880 / h_6878) * 0.3)) + (0.34 * (1.0 - ((x_3_9968 as f64) / e_6876.w_.get())))) + (0.24 * (self.f_n1_949(((x_3_9968 as f64) / 4.5), (n_6877 + 50)) - 0.5))) + (0.12 * self.f_clamp_936_2(((T_6883.get(x_3_9968) - T_6883.get((x_3_9968 + 4))) / 4.0), (-1), 1)));;
                    s_6884.d_.r().setif(((y_6880 * e_6876.w_.get()) + (x_3_9968 as f64)), (if (y_6880 > (h_6878 - 3.0)) { 5 } else { (if (d_6881 < 0.42) { 1 } else { (if (d_6881 < 0.6) { 2 } else { (if (d_6881 < 0.78) { 3 } else { 4 }) }) }) }));;
                }
                y_6880 = y_6880 + 1.0;
            }
            x_3_9968 = x_3_9968 + 1;
        }
        return s_6884.clone();
 }));;
    }

    fn f_build_981(&self) {
        let mut q_6733: i64 = 0;
        let mut x_6734: i64 = 0;
        let mut w_6736: i64 = 0;
        let mut m_6737: Ta<u8> = <Ta<u8>>::u();
        self.g_GM_6435.set(Arr::<Ta<u8>>::of(vec![]));;
        self.g_GW_6436.set(Arr::<f64>::of(vec![]));;
        q_6733 = 0;;
        'l1: while (q_6733 <= 44) {
            w_6736 = 1.max(i64f(m::round((((2600 * q_6733) as f64) / 34.0))));;
            self.g_GW_6436.r().set(q_6733, (w_6736 as f64));;
            m_6737 = Ta::<u8>::new(((w_6736 + 1) as f64));
            if (q_6733 != 0) {
                x_6734 = 0;;
                'l2: while (x_6734 < w_6736) {
                    { let t0 = x_6734; let t1 = self.f_matAt_967(((((x_6734 as f64) + 0.5) / (w_6736 as f64)) * 2600.0), ((q_6733 as f64) + 0.3)); m_6737.set(t0, t1); };
                    x_6734 = x_6734 + 1;
                }
            }
            m_6737.seti(w_6736, m_6737.geti(0));;
            self.g_GM_6435.r().set(q_6733, m_6737.clone());;
            q_6733 = q_6733 + 1;
        }
        self.g_SP_6437.set(Arr::<R<S14>>::of(vec![]));;
        self.f_put_982(470.0, 20.0, &self.f_town_974());
        self.f_put_982(655.0, 9.0, &self.f_castle_975());
        self.f_put_982(1330.0, 22.0, &self.f_cape_976());
        self.f_put_982(905.0, 8.0, &self.f_peak_979(58, 25, 3, 0.44, 0.66));
        self.f_put_982(1005.0, 11.0, &self.f_peak_979(76, 31, 5, 0.56, 0.74));
        self.f_put_982(1100.0, 7.0, &self.f_peak_979(50, 22, 8, 0.36, 0.6));
        self.f_put_982(1165.0, 13.0, &self.f_peak_979(70, 28, 12, 0.4, 0.62));
        self.f_put_982(985.0, 21.0, &self.f_hill_978(64, 11, 15));
        self.f_put_982(1120.0, 25.0, &self.f_hill_978(52, 9, 16));
        self.f_put_982(1240.0, 9.0, &self.f_hill_978(48, 9, 17));
        self.f_put_982(80.0, 4.0, &self.f_hill_978(46, 6, 1));
        self.f_put_982(330.0, 5.0, &self.f_hill_978(58, 8, 2));
        self.f_put_982(560.0, 6.0, &self.f_hill_978(40, 7, 4));
        self.f_put_982(780.0, 6.0, &self.f_hill_978(56, 9, 6));
        self.f_put_982(2130.0, 5.0, &self.f_hill_978(60, 9, 9));
        self.f_put_982(2330.0, 4.0, &self.f_hill_978(44, 6, 10));
        self.f_put_982(2520.0, 7.0, &self.f_hill_978(50, 8, 11));
        self.f_put_982(95.0, 14.0, &self.f_village_977(4, 2));
        self.f_put_982(255.0, 28.0, &self.f_village_977(5, 5));
        self.f_put_982(735.0, 17.0, &self.f_village_977(3, 8));
        self.f_put_982(2120.0, 24.0, &self.f_village_977(5, 11));
        self.f_put_982(2215.0, 11.0, &self.f_village_977(3, 14));
        self.f_put_982(2400.0, 27.0, &self.f_village_977(4, 17));
        self.f_put_982(2300.0, 16.0, &self.f_village_977(2, 20));
        self.f_put_982(355.0, 11.0, &self.f_village_977(2, 23));
        self.f_put_982(2065.0, 14.0, &self.f_village_977(3, 26));
        (Arr::<[f64; 4]>::of(vec![[30.0, 25.0, 26.0, 6.0], [160.0, 19.0, 22.0, 5.0], [200.0, 9.0, 26.0, 4.0], [330.0, 32.0, 34.0, 8.0], [405.0, 14.0, 20.0, 4.0], [560.0, 30.0, 40.0, 8.0], [600.0, 15.0, 28.0, 5.0], [690.0, 27.0, 46.0, 8.0], [745.0, 12.0, 34.0, 5.0], [800.0, 22.0, 40.0, 7.0], [830.0, 33.0, 52.0, 9.0], [870.0, 15.0, 30.0, 5.0], [940.0, 30.0, 34.0, 7.0], [1065.0, 33.0, 44.0, 8.0], [1200.0, 31.0, 38.0, 8.0], [1250.0, 19.0, 26.0, 6.0], [2090.0, 32.0, 30.0, 7.0], [2180.0, 19.0, 24.0, 5.0], [2270.0, 30.0, 40.0, 8.0], [2350.0, 13.0, 24.0, 4.0], [2450.0, 21.0, 26.0, 5.0], [2530.0, 33.0, 38.0, 8.0], [2570.0, 15.0, 22.0, 4.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut g_6742: [f64; 4] = b0_; let mut n_6743: i64 = b1_;         self.f_put_982(g_6742[0], g_6742[1], &self.f_grove_973(g_6742[2], g_6742[3], (n_6743 + 40)));
 });
        self.f_put_982(1500.0, 5.0, &self.f_isle_980(34, 6, 51));
        self.f_put_982(1700.0, 8.0, &self.f_isle_980(26, 7, 52));
        self.f_put_982(1820.0, 21.0, &self.f_isle_980(40, 9, 53));
        self.f_put_982(1600.0, 28.0, &self.f_isle_980(30, 7, 54));
        let _ = self.g_SP_6437.get().sort(|b0_: R<S14>, b1_: R<S14>| -> f64 { let mut a_6744: R<S14> = b0_; let mut b_6745: R<S14> = b1_;         return (a_6744.q_.get() - b_6745.q_.get());
 });
        self.f_floorBuild_994();
        self.f_islBuild_997();
    }

    fn f_fresh_1036(&self, pg_7184: Sym, hr_7185: f64) -> R<S7> {
        let mut s_7186: R<S7> = <R<S7>>::u();
        let mut i_7187: i64 = 0;
        let mut ow_7188: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_10172: i64 = 0;
        let mut i_3_10173: i64 = 0;
        s_7186 = { let t0: R<S18> = R::new(S18 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S19> = R::new(S19 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t3: Sym = pg_7184; let t4: f64 = hr_7185; let t5: f64 = 99.0; let t6: f64 = (vgf(&self.g_OPEN_6384.dg(pg_7184), hr_7185) + 0.001); let t7: f64 = (self.g_SC_6382.dg(pg_7184).v_.get() + 1e-9); let t8: f64 = 1e-9; let t9: f64 = 1e-9; let t10: f64 = 0.0; let t11: f64 = 1e-9; let t12: f64 = 2.5; let t13: f64 = 1e-9; let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 0.0; let t17: f64 = 0.0; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 1e-9; let t21: f64 = (self.g_SC_6382.dg(pg_7184).k_.get() + 1e-9); let t22: f64 = 0.0; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = (-300.01); let t26: f64 = 9.01; let t27: f64 = 1e-9; let t28: R<S22> = R::new(S22 { x_: Cell::new((-60.01)), y_: Cell::new(27.01), on_: Cell::new(0.0), w_: Cell::new(4.01) }); let t29: f64 = (-70.01); let t30: f64 = 0.01; let t31: Arr<R<S23>> = Arr::<R<S23>>::of(vec![]); let t32: Arr<f64> = Arr::<f64>::of(vec![]); let t33: f64 = 1e-9; R::new(S7 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t29), Cell::new(t30), Cell::new(t33)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), o_: JC::new(t28), fb_: JC::new(t31), is_: JC::new(t32), sfr_: JC::new(<R<S24>>::u()) }) };
        i_7187 = 0;;
        'l1: while (i_7187 < 12) {
            { let t34 = s_7186.w_.get(); let t35 = self.g_PN_6383.get(i_7187); let t36 = { let t37 = s_7186.pr_.get(); let t38 = self.g_PN_6383.get(i_7187); let t39 = ((if (self.g_PN_6383.get(i_7187) == pg_7184) { 1 } else { 0 }) as f64); t37.ds(t38, t39); t39 }; t34.ds(t35, t36); };
            i_7187 = i_7187 + 1;
        }
        s_7186.h_.r().setf(hr_7185, 1.0);;
        ow_7188 = ({ let t40: [f64; 3] = [40.0, 3.0, 26.0]; let t41: [f64; 3] = [30.0, 44.0, 9.0]; let t42: [f64; 3] = [24.0, 50.0, 34.0]; let t43: [f64; 3] = [46.0, 18.0, 30.0]; let t44: [f64; 3] = [99.0, 34.0, 50.0]; let t45: [f64; 3] = [8.0, 28.0, 44.0]; let t46: [f64; 3] = [36.0, 6.0, 60.0]; let t47: [f64; 3] = [28.0, 40.0, 3.0]; R::new(S25 { d: [Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t46), Cell::new(t47)], x: Default::default() }) }).dg(pg_7184);
        s_7186.o_.r().w_.set((if ow_7188.some() { (vgf(&ow_7188, hr_7185) + 0.01) } else { 20.01 }));;
        i_2_10172 = 0;;
        'l2: while (i_2_10172 < 5) {
            let _ = s_7186.fb_.r().push((if tr(vgf(&self.g_SC_6382.dg(pg_7184).f_.get(), hr_7185)) { R::new(S23 { a_: Cell::new((-90.01)), b_: Cell::new(9999.0), o_: Cell::new(((i_2_10172 as f64) * 77.01)) }) } else { R::new(S23 { a_: Cell::new(9999.0), b_: Cell::new(9999.0), o_: Cell::new(((i_2_10172 as f64) * 77.01)) }) }));
            i_2_10172 = i_2_10172 + 1;
        }
        i_3_10173 = 0;;
        'l3: while (i_3_10173 < 8) {
            if (i_3_10173 < 6) {
                let _ = s_7186.is_.r().push((if tr(vgf(&self.g_SC_6382.dg(pg_7184).i_.get(), hr_7185)) { (vg(&([66.0, 156.0, -24.0, 34.0, 118.0, -50.0]), i_3_10173) + 0.01) } else { (-200.01) }));
            }
            i_3_10173 = i_3_10173 + 1;
        }
        if ((pg_7184 == Sym(136)) && (hr_7185 == 0.0)) {
            s_7186.d[24].set(74.01);;
        }
        if (pg_7184 == Sym(138)) {
            s_7186.o_.r().x_.set(58.01);;
            s_7186.o_.r().on_.set(1.0);;
        }
        if ((pg_7184 == Sym(139)) && (hr_7185 != 1.0)) {
            s_7186.o_.r().x_.set(70.01);;
            s_7186.o_.r().on_.set(1.0);;
        }
        if (pg_7184 == Sym(140)) {
            s_7186.d[22].set(22.01);;
        }
        if (pg_7184 == Sym(141)) {
            s_7186.d[3].set(1.21);;
        }
        return s_7186.clone();
    }

    fn f_go_1037_0(&self, k_7189: Sym, to_7190: f64, up_7191: i64, dn_7192: i64, dly_7193: i64, first_7194: bool) -> f64 {
        if first_7194 {
            self.g_S_6388.r().ds(k_7189, to_7190);;
        } else {
            if (self.g_S_6388.r().dg(k_7189) < to_7190) {
                if (self.g_S_6388.r().d[1].get() > (dly_7193 as f64)) {
                    self.g_S_6388.r().ds(k_7189, m::min(to_7190, (self.g_S_6388.r().dg(k_7189) + (self.g_dt_6390.get() / (up_7191 as f64)))));;
                }
            } else {
                self.g_S_6388.r().ds(k_7189, m::max(to_7190, (self.g_S_6388.r().dg(k_7189) - (self.g_dt_6390.get() / (dn_7192 as f64)))));;
            }
        }
        return self.g_S_6388.r().dg(k_7189);
    }

    fn f_mixw_952(&self, f_6619: u16) -> f64 {
        let mut r_6620: f64 = f64::NAN;
        let mut i_6621: i64 = 0;
        let mut v_6622: f64 = f64::NAN;
        r_6620 = 1e-9;
        i_6621 = 0;;
        'l1: while (i_6621 < 12) {
            if tr({ let a_ = self.g_w1_6391.r().dg(self.g_PN_6383.get(i_6621)); v_6622 = a_; a_ }) {
                r_6620 = (r_6620 + (self.call3(f_6619, &(self.g_SC_6382.dg(self.g_PN_6383.get(i_6621)))) * v_6622));;
            }
            i_6621 = i_6621 + 1;
        }
        return r_6620;
    }

    fn f_C_1_0(&self, h_315: [f64; 3]) -> [f64; 3] {
        let mut c_316: [f64; 3] = <[f64; 3]>::u();
        let mut v_317: f64 = f64::NAN;
        return h_315;
    }

    fn f_mixc_954(&self, f_6624: &FnV<dyn Fn(&W, &R<S21>) -> Arr<[f64; 3]> + '_>) -> Arr<f64> {
        let mut r_6625: f64 = f64::NAN;
        let mut g_6626: f64 = f64::NAN;
        let mut b_6627: f64 = f64::NAN;
        let mut i_6628: i64 = 0;
        let mut j_6629: i64 = 0;
        let mut v_6630: f64 = f64::NAN;
        let mut e_6631: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut q_6632: f64 = f64::NAN;
        let mut hw_6633: [f64; 3] = <[f64; 3]>::u();
        let mut c_6634: [f64; 3] = <[f64; 3]>::u();
        r_6625 = 1e-7;
        g_6626 = 1e-7;
        b_6627 = 1e-7;
        hw_6633 = [self.g_D_6385.get(), self.g_U_6386.get(), self.g_N_6387.get()];
        i_6628 = 0;;
        'l1: while (i_6628 < 12) {
            if tr({ let a_ = self.g_w1_6391.r().dg(self.g_PN_6383.get(i_6628)); v_6630 = a_; a_ }) {
                e_6631 = (f_6624.f())(self, &(self.g_SC_6382.dg(self.g_PN_6383.get(i_6628))));;
                j_6629 = 0;;
                'l2: while (j_6629 < 3) {
                    if tr({ let a_ = (vg(&hw_6633, j_6629) * v_6630); q_6632 = a_; a_ }) {
                        c_6634 = self.f_C_1_0(e_6631.get(j_6629));
                        r_6625 = (r_6625 + (c_6634[0] * q_6632));;
                        g_6626 = (g_6626 + (c_6634[1] * q_6632));;
                        b_6627 = (b_6627 + (c_6634[2] * q_6632));;
                    }
                    j_6629 = j_6629 + 1;
                }
            }
            i_6628 = i_6628 + 1;
        }
        return Arr::<f64>::of(vec![r_6625, g_6626, b_6627]);
    }

    fn f_hw3_953(&self, a_6623: [f64; 3]) -> f64 {
        return (((a_6623[0] * self.g_D_6385.get()) + (a_6623[1] * self.g_U_6386.get())) + (a_6623[2] * self.g_N_6387.get()));
    }

    fn f_mix_939(&self, a_6532: &Arr<f64>, b_6533: &Arr<f64>, t_6534: f64) -> Arr<f64> {
        let mut a_6532 = a_6532.clone();
        let mut b_6533 = b_6533.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6532.get(0) + ((b_6533.get(0) - a_6532.get(0)) * t_6534)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6532.get(1) + ((b_6533.get(1) - a_6532.get(1)) * t_6534)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6532.get(2) + ((b_6533.get(2) - a_6532.get(2)) * t_6534)) + 0.5)) | i32i(0)) as f64)]);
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

    fn f_make_595(&self, c_3777: &R<S27>) -> R<S24> {
        let mut f_3778: R<S24> = <R<S24>>::u();
        f_3778 = R::new(S24 { m_: JC::new(<R<S28>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(153)) { 1.0 } else { (if (c_3777.size_.get() == Sym(154)) { 0.66 } else { (if (c_3777.size_.get() == Sym(151)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8506: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8506 = (K_3783 - 1);;
        'l2: while (i_2_8506 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8506) * ((i_2_8506 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8506);;
            o_3795.set(i_2_8506, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8506 = i_2_8506 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(155) } };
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
        let mut j_2_8490: i64 = 0;
        let mut f_2_8491: f64 = f64::NAN;
        let mut g_2_8492: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8491 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8492 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8490 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8491)) + (l_g_NZ_3703.get((a_3745 + j_2_8490)) * f_2_8491)) * (1.0 - g_2_8492)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8491)) + (l_g_NZ_3703.get((b_3746 + j_2_8490)) * f_2_8491)) * g_2_8492));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S24>) {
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
        let mut y_2_8509: i64 = 0;
        let mut y_3_8510: i64 = 0;
        let mut y_4_8511: i64 = 0;
        let mut y_5_8512: i64 = 0;
        let mut y_6_8513: i64 = 0;
        let mut x_3_8515: i64 = 0;
        let mut x_4_8516: i64 = 0;
        let mut x_5_8517: i64 = 0;
        let mut d_3_8519: f64 = f64::NAN;
        let mut c_3_8521: i64 = 0;
        let mut c_4_8522: i64 = 0;
        let mut c_5_8523: i64 = 0;
        let mut b_3_8525: f64 = f64::NAN;
        let mut a_3_8527: f64 = f64::NAN;
        let mut a_4_8528: f64 = f64::NAN;
        let mut i_3_8530: i64 = 0;
        let mut i_4_8531: i64 = 0;
        let mut i_5_8532: i64 = 0;
        let mut p_3_8534: i64 = 0;
        let mut p_4_8535: f64 = f64::NAN;
        let mut j_3_8537: i64 = 0;
        let mut j_4_8538: i64 = 0;
        let mut q_3_8540: i64 = 0;
        let mut q_4_8541: f64 = f64::NAN;
        let mut g_3_8543: i64 = 0;
        let mut g_4_8544: f64 = f64::NAN;
        let mut g_5_8545: f64 = f64::NAN;
        let mut g_6_8546: f64 = f64::NAN;
        let mut g_7_8547: f64 = f64::NAN;
        let mut g_8_8548: f64 = f64::NAN;
        let mut e_3_8550: f64 = f64::NAN;
        let mut e_4_8551: R<S29> = <R<S29>>::u();
        let mut hi_3_8554: f64 = f64::NAN;
        let mut lo_3_8556: f64 = f64::NAN;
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
                g_3_8543 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8543, (a_3813 / d_3816));;
                    H_3822.set(g_3_8543, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8543, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8550 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8550 > 1.01) {
            i_3_8530 = 0;;
            'l5: while (i_3_8530 < A_3821.len()) {
                { let t0 = i_3_8530; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8530) - 0.45) * e_3_8550)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8530; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8530) - 0.4) * e_3_8550)), 0, 1); U_3823.set(t2, t3); };
                i_3_8530 = i_3_8530 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S28 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8515 = 0;;
        'l6: while (x_3_8515 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8515; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8515; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8509 = 0;;
            'l7: while (y_2_8509 < h_3806) {
                if (A_3821.get(((((y_2_8509 + 1) * s_3807) + x_3_8515) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8515) < 0) {
                        m_3824.ty_.r().seti(x_3_8515, y_2_8509);;
                    }
                    m_3824.by_.r().seti(x_3_8515, y_2_8509);;
                }
                y_2_8509 = y_2_8509 + 1;
            }
            x_3_8515 = x_3_8515 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_8531 = 0;;
        'l8: while (i_4_8531 < 2) {
            c_3_8521 = 0;; y_3_8510 = 1;;
            'l9: while (y_3_8510 <= h_3806) {
                if (A_3821.get(((y_3_8510 * s_3807) + (if (i_4_8531 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8521 = c_3_8521 + 1;
                }
                y_3_8510 = y_3_8510 + 1;
            }
            q_3_8540 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8531; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8521 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8521 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8551 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_8540 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8540 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8540 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8540 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8551.clone());
            d_3_8519 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8531 * 40) as f64));;
            x_4_8516 = 0;;
            'l10: while (x_4_8516 < q_3_8540) {
                u_3802 = (((x_4_8516 as f64) + 0.5) / (q_3_8540 as f64));;
                j_3_8537 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8516 as f64) * 1.35)))));;
                if (i_4_8531 != 0) {
                    j_3_8537 = ((w_3805 - 1) - j_3_8537);;
                }
                g_4_8544 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8527 = self.f_cl_590_2((m::pow(g_4_8544, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8516 as f64) * 0.17) / sx_3803) + d_3_8519), 3.0) * 2.0) + self.f_nz_591(((((x_4_8516 as f64) * 0.45) / sx_3803) + d_3_8519), 9.0))))), 0.05, 1);;
                a_4_8528 = (1.0 - ((1.0 - a_3_8527) * m::min(1.0, ((x_4_8516 as f64) / 3.0))));;
                b_3_8525 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8516 as f64) * 0.09) / sx_3803) + d_3_8519), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8511 = (h_3806 - 1);;
                'l11: while (y_4_8511 >= 0) {
                    if (A_3821.get(((((y_4_8511 + 1) * s_3807) + j_3_8537) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8511 as f64);;
                        }
                        lo_3826 = (y_4_8511 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8511 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8511 = y_4_8511 - 1;
                }
                if ((x_4_8516 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8516 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8551.m_.r().set(x_4_8516, (0.85 * m::min(1.0, (((x_4_8516 + 1) as f64) / 4.0))));;
                y_5_8512 = 0;;
                'l12: while (y_5_8512 < h_3806) {
                    'c12: {
                        g_5_8545 = (b_3_8525 + ((((y_5_8512 as f64) + 0.5) - b_3_8525) / (if ((y_5_8512 as f64) < b_3_8525) { a_4_8528 } else { (0.2 + (0.8 * a_4_8528)) })));;
                        p_3_8534 = i64f(m::floor(g_5_8545));;
                        if (((p_3_8534 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8534 > (-5))) {
                            p_3_8534 = 0;;
                        }
                        c_4_8522 = ((y_5_8512 * q_3_8540) + x_4_8516);;
                        if ((p_3_8534 < 0) || (p_3_8534 >= h_3806)) {
                            e_4_8551.k_.r().seti(c_4_8522, 0);;
                            break 'c12;
                        }
                        e_4_8551.p_.r().seti(c_4_8522, ((p_3_8534 * w_3805) + j_3_8537));;
                        g_6_8546 = ((0.5 + (self.f_nz_591((((((x_4_8516 as f64) * 0.1) / sx_3803) + ((y_5_8512 as f64) * 0.05)) + d_3_8519), ((((y_5_8512 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8516 as f64) * 0.31) / sx_3803) + d_3_8519), ((((y_5_8512 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8551.k_.get(); let t15 = c_4_8522; let t16 = self.f_cl_590_1((((g_6_8546 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8534 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8551.k_.get(); let t18 = c_4_8522; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8516 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8547 = self.f_cl_590_1((((p_3_8534 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8551.v_.get(); let t22 = c_4_8522; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8547)) + (0.4 * self.f_nz_591(((((x_4_8516 as f64) * 0.13) / sx_3803) + d_3_8519), ((((y_5_8512 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8531 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8512 = y_5_8512 + 1;
                }
                x_4_8516 = x_4_8516 + 1;
            }
            i_4_8531 = i_4_8531 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8532 = 0;;
        'l13: while (i_5_8532 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8532)) {
                y_6_8513 = 0;;
                'l14: while (y_6_8513 < h_3806) {
                    'c14: {
                        x_5_8517 = 0;;
                        'l15: while ((x_5_8517 < w_3805) && (A_3821.get((((y_6_8513 + 1) * s_3807) + (if (i_5_8532 != 0) { (w_3805 - x_5_8517) } else { (x_5_8517 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8513 * w_3805) + (if (i_5_8532 != 0) { ((w_3805 - 1) - x_5_8517) } else { x_5_8517 })), 1);;
                            x_5_8517 = x_5_8517 + 1;
                        }
                        if (x_5_8517 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8538 = 0;;
                        'l16: while ((j_4_8538 < 26) && ((x_5_8517 + j_4_8538) < w_3805)) {
                            c_5_8523 = (if (i_5_8532 != 0) { (((w_3805 - 1) - x_5_8517) - j_4_8538) } else { (x_5_8517 + j_4_8538) });;
                            g_8_8548 = ((0.45 + (self.f_nz_591(((((c_5_8523 as f64) * 0.09) / sx_3803) + ((i_5_8532 * 40) as f64)), ((((y_6_8513 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8523 as f64) * 0.3) / sx_3803), ((((y_6_8513 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8513 * w_3805) + c_5_8523); let t26 = m::max(m_3824.F_.r().get(((y_6_8513 * w_3805) + c_5_8523)), (1.0 - self.f_cl_590_1((((j_4_8538 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8548, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8513 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8523 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8513 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8538 = j_4_8538 + 1;
                        }
                    }
                    y_6_8513 = y_6_8513 + 1;
                }
            }
            i_5_8532 = i_5_8532 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8535 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8541 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8535) + (((v3_3801 - 0.5) * q_4_8541) * 0.4)));;
        lo_3_8556 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8554 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8556 = { let a_ = f_3796.rest_.get(); hi_3_8554 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8556, hi_3_8554))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S24>, w_3831: f64, t_3832: f64) -> R<S24> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S28> = <R<S28>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8557: f64 = f64::NAN;
        let mut p_2_8558: i64 = 0;
        let mut p_3_8559: f64 = f64::NAN;
        let mut p_4_8560: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8561: i64 = 0;
        let mut a_3_8562: f64 = f64::NAN;
        let mut u_2_8563: f64 = f64::NAN;
        let mut u_3_8564: f64 = f64::NAN;
        let mut u_4_8565: f64 = f64::NAN;
        let mut i_3_8567: i64 = 0;
        let mut k_3_8569: f64 = f64::NAN;
        let mut k_4_8570: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8557 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8557 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8557) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8557);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8557);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8557 < 0.004)) {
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
        if ((w_2_8557 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8557 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8561 = 0;;
            'l1: while (a_2_8561 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8561 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8558 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8558 > 0) && ((p_2_8558 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8558) - m_3838.ty_.r().geti(p_2_8558)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8561 = a_2_8561 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8559 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8559) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8559) as f64)) + (((m_3838.by_.r().getif(p_3_8559) - m_3838.ty_.r().getif(p_3_8559)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8562 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8560 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8560 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8567 = 0;;
            'l2: while (i_3_8567 < p_4_8560.len()) {
                'c2: {
                    u_2_8563 = (f_3830.ub_.get() - p_4_8560.at(i_3_8567)[0]);;
                    if (u_2_8563 < 0.0) {
                        break 'c2;
                    }
                    u_3_8564 = ((if (u_2_8563 < 0.07) { (u_2_8563 / 0.07) } else { m::exp(((-(u_2_8563 - 0.07)) * 4.2)) }) * p_4_8560.at(i_3_8567)[1]);;
                    if (u_3_8564 >= a_3_8562) {
                        a_3_8562 = u_3_8564;;
                        {  let t16 = ((if (((i_3_8567 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8567) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8567 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8567 = i_3_8567 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8565 = ((f_3830.ub_.get() - p_4_8560.at(1)[0]) - 0.03);;
                k_3_8569 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8565 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8565 < k_3_8569) { 1.0 } else { m::exp(((-(u_4_8565 - k_3_8569)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8570 = (self.f_cl_590_1(((w_2_8557 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8562 < 0.02) { 1e-9 } else { (a_3_8562 * k_4_8570) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8570)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_weather_1038(&self, pg_7195: Sym, hr_7196: f64, first_7197: bool) {
        let mut i_7198: i64 = 0;
        let mut n_7199: Sym = Sym(0);
        let mut q_7200: f64 = f64::NAN;
        let mut sum_7201: f64 = f64::NAN;
        let mut sf_7202: R<S24> = <R<S24>>::u();
        let mut q_2_10174: f64 = f64::NAN;
        let mut q_3_10175: f64 = f64::NAN;
        let mut q_4_10176: [f64; 3] = <[f64; 3]>::u();
        let mut q_5_10177: f64 = f64::NAN;
        let mut q_6_10178: f64 = f64::NAN;
        let mut q_7_10179: f64 = f64::NAN;
        let mut q_8_10180: f64 = f64::NAN;
        let mut i_2_10181: i64 = 0;
        let mut i_3_10182: i64 = 0;
        let mut i_4_10183: i64 = 0;
        sum_7201 = 1e-9;
        if (self.g_S_6388.r().pg_.get() != pg_7195) {
            if ((((self.g_S_6388.r().pg_.get() == Sym(133)) || (self.g_S_6388.r().pg_.get() == Sym(142))) && (self.g_S_6388.r().d[1].get() > 6.0)) && ((pg_7195 == Sym(136)) || (pg_7195 == Sym(140)))) {
                self.g_S_6388.r().d[6].set(1.0);;
                self.g_S_6388.r().d[7].set(0.0);;
            } else {
                if ((pg_7195 != Sym(136)) && (pg_7195 != Sym(140))) {
                    self.g_S_6388.r().d[6].set(0.0);;
                }
            }
            self.g_S_6388.r().pg_.set(pg_7195);;
            self.g_S_6388.r().d[1].set(0.0);;
        }
        { let t0 = self.g_S_6388.get(); let t1 = t0.d[1].get(); let t2 = (t1 + self.g_dt_6390.get()); t0.d[1].set(t2);  };
        self.g_w1_6391.set(self.g_S_6388.r().w_.get());;
        self.g_pr_6392.set(self.g_S_6388.r().pr_.get());;
        q_7200 = (self.g_dt_6390.get() / 10.0);;
        i_7198 = 0;;
        'l1: while (i_7198 < 12) {
            n_7199 = self.g_PN_6383.get(i_7198);;
            self.g_w1_6391.r().ds(n_7199, (if (n_7199 == pg_7195) { m::min(1.0, (self.g_w1_6391.r().dg(n_7199) + q_7200)) } else { m::max(0.0, (self.g_w1_6391.r().dg(n_7199) - q_7200)) }));;
            sum_7201 = (sum_7201 + self.g_w1_6391.r().dg(n_7199));;
            self.g_pr_6392.r().ds(n_7199, (if (n_7199 == pg_7195) { (if (self.g_S_6388.r().d[1].get() > 3.2) { m::min(1.0, (self.g_pr_6392.r().dg(n_7199) + (self.g_dt_6390.get() / 8.0))) } else { self.g_pr_6392.r().dg(n_7199) }) } else { m::max(0.0, (self.g_pr_6392.r().dg(n_7199) - (self.g_dt_6390.get() / 6.0))) }));;
            i_7198 = i_7198 + 1;
        }
        i_2_10181 = 0;;
        'l2: while (i_2_10181 < 12) {
            { let t3 = self.g_w1_6391.get(); let t4 = self.g_PN_6383.get(i_2_10181); let t5 = t3.dg(t4); let t6 = (t5 / sum_7201); t3.ds(t4, t6);  };
            i_2_10181 = i_2_10181 + 1;
        }
        i_3_10182 = 0;;
        'l3: while (i_3_10182 < 3) {
            { let t7 = (self.g_S_6388.r().h_.get()); let t8 = i_3_10182; let t9 = self.f_clamp_936_2((self.g_S_6388.r().h_.r().get(i_3_10182) + ((if ((i_3_10182 as f64) == hr_7196) { self.g_dt_6390.get() } else { (-self.g_dt_6390.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10182 = i_3_10182 + 1;
        }
        q_2_10174 = ((self.g_S_6388.r().h_.r().get(0) + self.g_S_6388.r().h_.r().get(1)) + self.g_S_6388.r().h_.r().get(2));;
        self.g_D_6385.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(0) / q_2_10174)));;
        self.g_U_6386.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(1) / q_2_10174)));;
        self.g_N_6387.set(self.f_sm_948((self.g_S_6388.r().h_.r().get(2) / q_2_10174)));;
        q_3_10175 = ((self.g_D_6385.get() + self.g_U_6386.get()) + self.g_N_6387.get());;
        self.g_D_6385.set((self.g_D_6385.get() / q_3_10175));;
        self.g_U_6386.set((self.g_U_6386.get() / q_3_10175));;
        self.g_N_6387.set((self.g_N_6387.get() / q_3_10175));;
        self.g_cv_6405.set(self.f_go_1037_0(Sym(143), ((if (pg_7195 == Sym(135)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7197));;
        self.g_slu_6406.set(self.f_go_1037_0(Sym(144), ((if (pg_7195 == Sym(145)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7197));;
        self.g_fld_6407.set(self.f_go_1037_0(Sym(146), (if (pg_7195 == Sym(142)) { 1.0 } else { (if (pg_7195 == Sym(134)) { 0.2 } else { 0.0 }) }), 14, 13, 4, first_7197));;
        self.g_wet_6408.set(self.f_go_1037_0(Sym(147), { let t10 = ({ let t11: f64 = 0.8; let t12: f64 = 1.0; let t13: f64 = 1.0; let t14: f64 = 0.5; let t15: f64 = 0.15; R::new(S26 { d: [Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15)], x: Default::default() }) }).dg(pg_7195); if tr(t10) { t10 } else { 0.0 } }, 10, 13, 4, first_7197));;
        self.g_ha_6409.set(self.f_go_1037_0(Sym(148), ((if (pg_7195 == Sym(149)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7197));;
        self.g_WD_6401.set(self.f_mixw_952(1039));;
        self.g_HZ_6397.set(self.f_mixw_952(1040));;
        self.g_SUN_6399.set(self.f_mixw_952(1041));;
        self.g_MOON_6400.set(self.f_mixw_952(1042));;
        self.g_SUN_6399.set((self.g_SUN_6399.get() * (1.0 - self.g_S_6388.r().d[5].get())));;
        self.g_SK_6393.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7207: f64 = b0_;         return self.f_mixc_954(&{ let m_7207 = m_7207.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<[f64; 3]>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<[f64; 3]> { { let mut e_7208: R<S21> = a0_.clone();         return Arr::<[f64; 3]>::of(vec![e_7208.s_.r().at(0).getf(m_7207), e_7208.s_.r().at(1).getf(m_7207), e_7208.s_.r().at(2).getf(m_7207)]);
 } }); FnV::of(r_) });
 }));;
        self.g_AMB_6394.set(self.f_mixc_954(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<[f64; 3]>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<[f64; 3]> { { let mut e_7209: R<S21> = a0_.clone();         return e_7209.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6395.set(self.f_mixc_954(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S21>) -> Arr<[f64; 3]>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S21>| -> Arr<[f64; 3]> { { let mut e_7210: R<S21> = a0_.clone();         return e_7210.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6396.set(0.0);;
        i_4_10183 = 0;;
        'l4: while (i_4_10183 < 12) {
            q_4_10176 = (self.g_SC_6382.dg(self.g_PN_6383.get(i_4_10183))).l_.get();;
            self.g_LMP_6396.set((self.g_LMP_6396.get() + (self.g_w1_6391.r().dg(self.g_PN_6383.get(i_4_10183)) * self.f_hw3_953(q_4_10176))));;
            i_4_10183 = i_4_10183 + 1;
        }
        self.g_NLIT_6404.set(self.f_clamp_936_1((((self.g_U_6386.get() + self.g_N_6387.get()) * 0.95) + ((self.g_D_6385.get() * ((((self.g_w1_6391.r().d[0].get() + (self.g_w1_6391.r().d[1].get() * 0.8)) + self.g_w1_6391.r().d[2].get()) + self.g_w1_6391.r().d[3].get()) + (self.g_w1_6391.r().d[4].get() * 0.8))) * 0.7)), 0.0, 1.0));;
        self.g_HZC_6398.set(self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.62));;
        self.g_RC_6403.set(<NMap<NMap<Arr<f64>>>>::of());;
        q_5_10177 = ((self.g_w1_6391.r().d[3].get() * (((0.75 * self.g_D_6385.get()) + (0.9 * self.g_U_6386.get())) + self.g_N_6387.get())) + ((((self.g_w1_6391.r().d[0].get() * 0.55) + (self.g_w1_6391.r().d[2].get() * 0.4)) + (self.g_w1_6391.r().d[4].get() * 0.4)) * (self.g_N_6387.get() + (0.5 * self.g_U_6386.get()))));;
        { let t16 = self.g_S_6388.get(); let t17 = self.f_clamp_936_1(q_5_10177, 0.0, 1.0); t16.d[19].set(t17); };
        q_6_10178 = (self.g_w1_6391.r().d[3].get() * 3.4);;
        self.g_S_6388.r().d[20].set(q_6_10178);;
        self.g_GX_6411.set(((if (self.g_N_6387.get() > 0.5) { 97 } else { 98 }) as f64));;
        self.g_GA_6412.set(self.f_clamp_936_1(((((self.g_D_6385.get() * self.g_SUN_6399.get()) * 0.6) + ((self.g_U_6386.get() * self.g_SUN_6399.get()) * 0.95)) + ((self.g_N_6387.get() * self.g_MOON_6400.get()) * 0.9)), 0.0, 1.0));;
        self.g_GC_6463.set((if (self.g_N_6387.get() > 0.5) { [226.0, 236.0, 255.0] } else { (if (self.g_U_6386.get() > 0.5) { [255.0, 236.0, 168.0] } else { [255.0, 252.0, 226.0] }) }));;
        if ((pg_7195 == Sym(134)) || (pg_7195 == Sym(141))) {
            { let t18 = self.g_S_6388.get(); let t19 = t18.d[8].get(); let t20 = (t19 - self.g_dt_6390.get()); t18.d[8].set(t20);  };
            if (self.g_S_6388.r().d[8].get() <= 0.0) {
                { let t21 = self.g_S_6388.get(); let t22 = t21.d[10].get(); let n_ = t22 + 1.0; t21.d[10].set(n_);  };
                { let t23 = self.g_S_6388.get(); let t24 = (5.2 + (self.f_hsh_938_1((self.g_S_6388.r().d[10].get() * 7.0)) * 2.0)); t23.d[8].set(t24); };
                self.g_S_6388.r().d[9].set(0.95);;
            }
        }
        self.g_S_6388.r().d[9].set(m::max(0.0, (self.g_S_6388.r().d[9].get() - self.g_dt_6390.get())));;
        q_7_10179 = (if (self.g_S_6388.r().d[9].get() > 0.6) { ((0.95 - self.g_S_6388.r().d[9].get()) / 0.35) } else { (self.g_S_6388.r().d[9].get() / 0.6) });;
        self.g_fl_6410.set((self.f_sm_948(q_7_10179) * (self.g_w1_6391.r().d[0].get() * 0.4)));;
        sf_7202 = { let t25 = self.g_S_6388.r().sfr_.get(); if t25.some() { t25 } else { { let t26 = self.g_S_6388.get(); let t27 = self.f_make_595(&R::new(S27 { id_: Cell::new(Sym(150)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(26.0), top_: Cell::new(3.0), base_: Cell::new(19.0), ground_: Cell::new(23.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(152)), free_: Cell::new([66.0, 112.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(151)) })); t26.sfr_.set(t27.clone()); t27 } } };
        let _ = self.f_step_599(&sf_7202, self.g_w1_6391.r().d[5].get(), self.g_t_6389.get());
        self.g_fl_6410.set(m::max(self.g_fl_6410.get(), sf_7202.flash_.get()));;
        if (self.g_fl_6410.get() > 0.02) {
            { let t28 = self.g_SK_6393.get(); let t29 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6410.get() * 0.4)); t28.set(2, t29); };
            { let t30 = self.g_SK_6393.get(); let t31 = self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6410.get() * 0.14)); t30.set(1, t31); };
        }
        { let t32 = self.g_S_6388.get(); let t33 = t32.d[7].get(); let t34 = (t33 + self.g_dt_6390.get()); t32.d[7].set(t34);  };
        q_8_10180 = { let t35 = { let t36 = { let t37 = self.g_S_6388.r().d[6].get(); if tr(t37) { ((self.g_S_6388.r().d[7].get() > 8.0) as i64 as f64) } else { t37 } }; if tr(t36) { ((self.g_S_6388.r().d[7].get() < 85.0) as i64 as f64) } else { t36 } }; if tr(t35) { ((hr_7196 == 0.0) as i64 as f64) } else { t35 } };;
        { let t38 = self.g_S_6388.get(); let t39 = self.f_clamp_936_1((self.g_S_6388.r().d[5].get() + (if tr(q_8_10180) { (self.g_dt_6390.get() / 7.0) } else { ((-self.g_dt_6390.get()) / 10.0) })), 0.0, 1.0); t38.d[5].set(t39); };
    }

    fn f_wrap_960_0(&self, v_6650: f64, n_6651: i64) -> f64 {
        return (((v_6650 % (n_6651 as f64)) + (n_6651 as f64)) % (n_6651 as f64));
    }

    fn f_fly_1047(&self, pg_7211: Sym, hr_7212: f64, first_7213: bool) {
        let l_g_TL_6415 = self.g_TL_6415.sl();
        let mut q_7214: f64 = f64::NAN;
        let mut i_7215: i64 = 0;
        let mut e_7216: R<S23> = <R<S23>>::u();
        let mut f_7217: f64 = f64::NAN;
        let mut x_7218: i64 = 0;
        let mut q_2_10185: f64 = f64::NAN;
        let mut q_3_10186: f64 = f64::NAN;
        let mut q_4_10187: i64 = 0;
        let mut q_5_10188: f64 = f64::NAN;
        let mut q_6_10189: bool = false;
        let mut x_2_10190: f64 = f64::NAN;
        let mut f_2_10191: f64 = f64::NAN;
        let mut f_3_10192: f64 = f64::NAN;
        let mut i_2_10193: i64 = 0;
        let mut e_3_10195: [f64; 2] = <[f64; 2]>::u();
        let mut e_4_10196: R<S22> = <R<S22>>::u();
        q_7214 = self.g_SC_6382.dg(pg_7211).v_.get();;
        if (pg_7211 == Sym(141)) {
            q_7214 = (if ((self.g_S_6388.r().d[2].get() > 1440.0) && (self.g_S_6388.r().d[2].get() < 1690.0)) { 1.2 } else { 24.0 });;
        }
        { let t0 = self.g_S_6388.get(); let t1 = t0.d[3].get(); let t2 = (t1 + self.f_clamp_936_1((q_7214 - self.g_S_6388.r().d[3].get()), ((-2.2) * self.g_dt_6390.get()), (1.6 * self.g_dt_6390.get()))); t0.d[3].set(t2);  };
        { let t3 = self.g_S_6388.get(); let t4 = self.f_wrap_960_0((self.g_S_6388.r().d[2].get() + (self.g_S_6388.r().d[3].get() * self.g_dt_6390.get())), 2600); t3.d[2].set(t4); };
        { let t5 = self.g_S_6388.get(); let t6 = t5.d[4].get(); let t7 = (t6 + (self.g_dt_6390.get() * ((0.4 + (self.g_WD_6401.get() * 2.4)) + (self.g_S_6388.r().d[3].get() * 0.03)))); t5.d[4].set(t7);  };
        { let t8 = self.g_S_6388.get(); let t9 = t8.d[17].get(); let t10 = (t9 + self.f_clamp_936_1((self.g_SC_6382.dg(pg_7211).k_.get() - self.g_S_6388.r().d[17].get()), ((-0.5) * self.g_dt_6390.get()), (0.5 * self.g_dt_6390.get()))); t8.d[17].set(t10);  };
        q_2_10185 = self.f_clamp_936_2(((self.g_S_6388.r().d[17].get() - 2.4) / 2.6), 0, 1);;
        self.g_TA_6416.set(((self.g_S_6388.r().d[17].get() * ((0.95 * m::sin(((self.g_t_6389.get() * (0.17 + 0.0)) + 0.6))) + (0.4 * m::sin((self.g_t_6389.get() * 0.41))))) * (1.0 - (0.25 * q_2_10185))));;
        self.g_HE_6417.set((((q_2_10185 * 2.6) * m::sin((self.g_t_6389.get() * 0.62))) + 0.2));;
        x_7218 = 0;;
        'l1: while (x_7218 < 128) {
            l_g_TL_6415.seti(x_7218, i64f(m::round((self.g_HE_6417.get() + ((self.g_TA_6416.get() * ((x_7218 - 64) as f64)) / 64.0)))));;
            x_7218 = x_7218 + 1;
        }
        self.g_S_6388.r().d[16].set(((((-self.g_TA_6416.get()) * 0.16) + (0.12 * m::sin((self.g_t_6389.get() * 0.5)))) + ((0.05 * m::sin((self.g_t_6389.get() * 1.3))) * (1.0 + self.g_WD_6401.get()))));;
        self.g_S_6388.r().d[18].set((i64f(m::round((1.2 * m::sin(((self.g_t_6389.get() * 0.17) + 0.6))))) as f64));;
        f_7217 = vgf(&self.g_SC_6382.dg(pg_7211).f_.get(), hr_7212);;
        i_7215 = 0;;
        'l2: while (i_7215 < 5) {
            e_7216 = self.g_S_6388.r().fb_.r().get(i_7215);;
            q_3_10186 = ((5.0 + ((i_7215 as f64) * 3.4)) + (((self.g_S_6388.r().d[3].get() * vg(&self.g_FQ_6472, i_7215)) / 34.0) * 1.3));;
            {  let t11 = self.f_wrap_960_0((e_7216.o_.get() + (((((self.g_S_6388.r().d[3].get() * vg(&self.g_FQ_6472, i_7215)) / 34.0) * 1.3) + 0.35) * self.g_dt_6390.get())), 420); e_7216.o_.set(t11); };
            if tr(f_7217) {
                if ((e_7216.a_.get() > 9000.0) && (self.g_S_6388.r().d[1].get() > 1.0)) {
                    e_7216.a_.set((134.01 + ((i_7215 * 7) as f64)));;
                    e_7216.b_.set(9999.0);;
                }
            } else {
                if ((e_7216.b_.get() > 9000.0) && (e_7216.a_.get() < 9000.0)) {
                    e_7216.b_.set((134.01 + ((i_7215 * 7) as f64)));;
                }
            }
            if ((e_7216.a_.get() < 9000.0) && (e_7216.a_.get() > -90.0)) {
                {  let t12 = e_7216.a_.get(); let t13 = (t12 - ((q_3_10186 + 9.0) * self.g_dt_6390.get())); e_7216.a_.set(t13);  };
            }
            if (e_7216.b_.get() < 9000.0) {
                {  let t14 = e_7216.b_.get(); let t15 = (t14 - ((q_3_10186 + 9.0) * self.g_dt_6390.get())); e_7216.b_.set(t15);  };
                if (e_7216.b_.get() < -8.0) {
                    {  let t16 = {  let t17 = 9999.0; e_7216.b_.set(t17); t17 }; e_7216.a_.set(t16); };
                }
            }
            i_7215 = i_7215 + 1;
        }
        f_2_10191 = vgf(&self.g_SC_6382.dg(pg_7211).i_.get(), hr_7212);;
        { let t18 = self.g_S_6388.get(); let t19 = self.f_clamp_936_1((self.g_S_6388.r().d[26].get() + (if tr(f_2_10191) { (self.g_dt_6390.get() / 14.0) } else { ((-self.g_dt_6390.get()) / 5.0) })), 0.0, 1.0); t18.d[26].set(t19); };
        if first_7213 {
            self.g_S_6388.r().d[26].set(f_2_10191);;
        }
        i_2_10193 = 0;;
        'l3: while (i_2_10193 < 6) {
            'c3: {
                e_3_10195 = self.g_IG_6478.get((if (i_2_10193 < 3) { 0 } else { 1 }));;
                x_2_10190 = self.g_S_6388.r().is_.r().get(i_2_10193);;
                if (x_2_10190 < -100.0) {
                    if (!tr(f_2_10191) || (self.g_S_6388.r().d[1].get() < 1.0)) {
                        break 'c3;
                    }
                    q_4_10187 = (if (i_2_10193 < 3) { 0 } else { 3 });;
                    x_2_10190 = m::max(132.0, (m::max(m::max(self.g_S_6388.r().is_.r().get(q_4_10187), self.g_S_6388.r().is_.r().get((q_4_10187 + 1))), self.g_S_6388.r().is_.r().get((q_4_10187 + 2))) + e_3_10195[1]));;
                } else {
                    if (!tr(f_2_10191) && (x_2_10190 > 130.0)) {
                        x_2_10190 = (-200.01);;
                    }
                }
                if (x_2_10190 > -100.0) {
                    x_2_10190 = (x_2_10190 - ((e_3_10195[0] + (if tr(f_2_10191) { (13.0 * (1.0 - self.f_sm_948(self.g_S_6388.r().d[26].get()))) } else { 17.0 })) * self.g_dt_6390.get()));;
                }
                if ((x_2_10190 > -100.0) && (x_2_10190 < ((-(self.g_IO_6477.at(i_2_10193).w_.get())) - 3.0))) {
                    x_2_10190 = (if tr(f_2_10191) { (x_2_10190 + (3.0 * e_3_10195[1])) } else { (-200.01) });;
                }
                self.g_S_6388.r().is_.r().set(i_2_10193, x_2_10190);;
            }
            i_2_10193 = i_2_10193 + 1;
        }
        { let t20 = self.g_S_6388.get(); let t21 = t20.d[22].get(); let t22 = (t21 - self.g_dt_6390.get()); t20.d[22].set(t22);  };
        if (((pg_7211 == Sym(140)) && (self.g_S_6388.r().d[22].get() <= 0.0)) && (self.g_S_6388.r().d[21].get() < -215.0)) {
            self.g_S_6388.r().d[21].set(151.0);;
            self.g_S_6388.r().d[22].set(38.0);;
        }
        if (pg_7211 != Sym(140)) {
            self.g_S_6388.r().d[22].set(m::max(self.g_S_6388.r().d[22].get(), 12.0));;
        }
        q_5_10188 = self.g_S_6388.r().d[21].get();;
        if (self.g_S_6388.r().d[21].get() > -215.0) {
            { let t23 = self.g_S_6388.get(); let t24 = t23.d[21].get(); let t25 = (t24 - (44.0 * self.g_dt_6390.get())); t23.d[21].set(t25);  };
        }
        { let t26 = self.g_S_6388.get(); let t27 = self.f_clamp_936_1((self.g_S_6388.r().d[23].get() + (if ((self.g_S_6388.r().d[21].get() > -170.0) && (self.g_S_6388.r().d[21].get() < -60.0)) { (self.g_dt_6390.get() / 1.4) } else { ((-self.g_dt_6390.get()) / 2.6) })), 0.0, 1.0); t26.d[23].set(t27); };
        e_4_10196 = self.g_S_6388.r().o_.get();;
        f_3_10192 = (if (pg_7211 == Sym(138)) { (58.0 + (9.0 * m::sin((self.g_t_6389.get() * 0.07)))) } else { (if (pg_7211 == Sym(139)) { (66.0 + (8.0 * m::sin((self.g_t_6389.get() * 0.06)))) } else { 999.0 }) });;
        {  let t28 = e_4_10196.w_.get(); let t29 = (t28 - self.g_dt_6390.get()); e_4_10196.w_.set(t29);  };
        if (f_3_10192 < 900.0) {
            if ((e_4_10196.x_.get() < -40.0) || (e_4_10196.x_.get() > 160.0)) {
                if (self.g_S_6388.r().d[1].get() > 2.0) {
                    e_4_10196.x_.set(158.0);;
                }
            } else {
                {  let t30 = e_4_10196.x_.get(); let t31 = (t30 + (self.f_clamp_936_2(((f_3_10192 - e_4_10196.x_.get()) * 0.5), (-9), 6) * self.g_dt_6390.get())); e_4_10196.x_.set(t31);  };
            }
        } else {
            if (e_4_10196.x_.get() > -42.0) {
                {  let t32 = e_4_10196.x_.get(); let t33 = (t32 - ((6.5 * self.g_dt_6390.get()) * (if (pg_7211 == Sym(134)) { 1.6 } else { 1.0 }))); e_4_10196.x_.set(t33);  };
            } else {
                if (((((e_4_10196.w_.get() <= 0.0) && (pg_7211 != Sym(141))) && (pg_7211 != Sym(134))) && (self.g_S_6388.r().d[24].get() < -60.0)) && !(((pg_7211 == Sym(136)) && (hr_7212 == 0.0)) && (self.g_S_6388.r().d[25].get() < 12.0))) {
                    e_4_10196.x_.set(152.0);;
                    e_4_10196.w_.set(62.0);;
                }
            }
        }
        q_6_10189 = (((pg_7211 == Sym(136)) || (pg_7211 == Sym(140))) && (hr_7212 == 0.0));;
        { let t34 = self.g_S_6388.get(); let t35 = t34.d[25].get(); let t36 = (t35 + self.g_dt_6390.get()); t34.d[25].set(t36);  };
        if (self.g_S_6388.r().d[24].get() < -60.0) {
            if ((q_6_10189 && (self.g_S_6388.r().d[25].get() > 26.0)) && ((e_4_10196.x_.get() < -40.0) || (e_4_10196.x_.get() > 190.0))) {
                self.g_S_6388.r().d[24].set(-12.0);;
                self.g_S_6388.r().d[25].set(0.0);;
            }
        } else {
            if (q_6_10189 && (self.g_S_6388.r().d[25].get() < 34.0)) {
                { let t37 = self.g_S_6388.get(); let t38 = t37.d[24].get(); let t39 = (t38 + (self.f_clamp_936_2((((76.0 + (5.0 * m::sin((self.g_t_6389.get() * 0.13)))) - self.g_S_6388.r().d[24].get()) * 0.5), (-4), 9) * self.g_dt_6390.get())); t37.d[24].set(t39);  };
            } else {
                { let t40 = self.g_S_6388.get(); let t41 = t40.d[24].get(); let t42 = (t41 + (13.0 * self.g_dt_6390.get())); t40.d[24].set(t42);  };
                if (self.g_S_6388.r().d[24].get() > 186.0) {
                    self.g_S_6388.r().d[24].set(-70.0);;
                    self.g_S_6388.r().d[25].set(0.0);;
                }
            }
        }
    }

    fn f_C_1_1(&self, h_315: [f64; 3]) -> [f64; 3] {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315;
    }

    fn f_A_955_0(&self, col_6635: [f64; 3]) -> Arr<f64> {
        let mut col_2_9875: [f64; 3] = <[f64; 3]>::u();
        col_2_9875 = self.f_C_1_1(col_6635);;
        return Arr::<f64>::of(vec![((col_2_9875[0] * self.g_AMB_6394.r().get(0)) / 255.0), ((col_2_9875[1] * self.g_AMB_6394.r().get(1)) / 255.0), ((col_2_9875[2] * self.g_AMB_6394.r().get(2)) / 255.0)]);
    }

    fn f_C_1_2(&self, h_315: Sym) -> [f64; 3] {
        let mut c_316: [f64; 3] = <[f64; 3]>::u();
        let mut v_317: f64 = f64::NAN;
        c_316 = self.g_hc_7.get((h_315.0 as f64));
        if !c_316.some() {
            v_317 = self.st.parse_int(self.st.slice(h_315, 1.0, f64::NAN), 16 as u32);
            c_316 = { let t0 = h_315; let t1 = [((i32i((i32f(v_317) >> (16 & 31))) & i32i(255)) as f64), ((i32i((i32f(v_317) >> (8 & 31))) & i32i(255)) as f64), ((i32f(v_317) & i32i(255)) as f64)]; self.g_hc_7.set((t0.0 as f64), t1); t1 };;
        }
        return c_316;
    }

    fn f_A_955_1(&self, col_6635: Sym) -> Arr<f64> {
        let mut col_2_9875: [f64; 3] = <[f64; 3]>::u();
        col_2_9875 = self.f_C_1_2(col_6635);;
        return Arr::<f64>::of(vec![((col_2_9875[0] * self.g_AMB_6394.r().get(0)) / 255.0), ((col_2_9875[1] * self.g_AMB_6394.r().get(1)) / 255.0), ((col_2_9875[2] * self.g_AMB_6394.r().get(2)) / 255.0)]);
    }

    fn f_luts_985(&self) {
        let l_g_LUT_6434 = self.g_LUT_6434.sl();
        let l_g_QH_6438 = self.g_QH_6438.sl();
        let mut l_6746: i64 = 0;
        let mut i_6747: i64 = 0;
        let mut k_6748: Sym = Sym(0);
        let mut h_6749: f64 = f64::NAN;
        let mut c_6750: Arr<f64> = <Arr<f64>>::u();
        let mut e_6751: R<S30> = <R<S30>>::u();
        let mut wa_6752: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6753: Arr<f64> = <Arr<f64>>::u();
        let mut dp_6754: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6755: [f64; 3] = <[f64; 3]>::u();
        let mut win_6756: f64 = f64::NAN;
        let mut du_6757: f64 = f64::NAN;
        let mut fw_6758: Arr<f64> = <Arr<f64>>::u();
        let mut r_6759: f64 = f64::NAN;
        let mut g_6760: f64 = f64::NAN;
        let mut b_6761: f64 = f64::NAN;
        let mut s_6762: i64 = 0;
        let mut ds_6763: f64 = f64::NAN;
        let mut sno_6764: f64 = f64::NAN;
        let mut i_2_9898: i64 = 0;
        let mut k_2_9900: i64 = 0;
        let mut s_2_9906: f64 = f64::NAN;
        let mut s_3_9907: f64 = f64::NAN;
        let mut s_4_9908: f64 = f64::NAN;
        let mut s_5_9909: f64 = f64::NAN;
        let mut s_6_9910: f64 = f64::NAN;
        wa_6752 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.5), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.42), (self.g_N_6387.get() + (self.g_U_6386.get() * 0.8)));
        sh_6753 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), (0.6 * (self.g_N_6387.get() + self.g_U_6386.get()))), &self.f_A_955_0([140.0, 240.0, 224.0]), (0.5 - (0.25 * self.g_N_6387.get())));
        dp_6754 = self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), (0.16 + (0.5 * (self.g_N_6387.get() + self.g_U_6386.get()))));
        wh_6755 = [(self.g_AMB_6394.r().get(0) * 0.99), (self.g_AMB_6394.r().get(1) * 0.995), m::min(255.0, (self.g_AMB_6394.r().get(2) * 1.03))];
        win_6756 = self.g_NLIT_6404.get();
        du_6757 = (self.g_U_6386.get() * self.g_SUN_6399.get());
        fw_6758 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12);
        ds_6763 = (((0.06 * self.g_U_6386.get()) + (0.3 * (self.g_w1_6391.r().d[0].get() + self.g_w1_6391.r().d[2].get()))) + (0.2 * (self.g_w1_6391.r().d[1].get() + self.g_w1_6391.r().d[4].get())));
        sno_6764 = (self.f_sm_948((self.g_cv_6405.get() * 1.1)) + ((0.5 * self.g_slu_6406.get()) * (1.0 - self.g_cv_6405.get())));
        i_6747 = 1;;
        'l1: while (i_6747 < 39) {
            e_6751 = self.g_PT_6428.get(i_6747);;
            k_6748 = e_6751._0_.get();;
            if (k_6748 == Sym(121)) {
                c_6750 = wa_6752.clone();;
            } else {
                if (k_6748 == Sym(102)) {
                    c_6750 = dp_6754.clone();;
                } else {
                    if (k_6748 == Sym(106)) {
                        c_6750 = sh_6753.clone();;
                    } else {
                        if (k_6748 == Sym(110)) {
                            c_6750 = self.f_mix_939(&self.f_A_955_0([124.0, 144.0, 184.0]), &Arr::of(vec![255.0, 220.0, 132.0]), win_6756);;
                        } else {
                            c_6750 = self.f_A_955_1(k_6748);;
                        }
                    }
                }
            }
            r_6759 = c_6750.get(0);;
            g_6760 = c_6750.get(1);;
            b_6761 = c_6750.get(2);;
            if (((i_6747 > 12) && (i_6747 < 16)) || (i_6747 == 35)) {
                s_6762 = 0;;
            } else {
                s_2_9906 = (((r_6759 * 0.3) + (g_6760 * 0.5)) + (b_6761 * 0.2));;
                r_6759 = (r_6759 + ((s_2_9906 - r_6759) * ds_6763));;
                g_6760 = (g_6760 + ((s_2_9906 - g_6760) * ds_6763));;
                b_6761 = (b_6761 + (((s_2_9906 + 5.0) - b_6761) * ds_6763));;
                s_3_9907 = (e_6751._2_.get() * self.g_fld_6407.get());;
                if (s_3_9907 > 0.0) {
                    r_6759 = (r_6759 + ((fw_6758.get(0) - r_6759) * s_3_9907));;
                    g_6760 = (g_6760 + ((fw_6758.get(1) - g_6760) * s_3_9907));;
                    b_6761 = (b_6761 + ((fw_6758.get(2) - b_6761) * s_3_9907));;
                }
                s_4_9908 = m::min(1.0, (e_6751._1_.get() * sno_6764));;
                r_6759 = (r_6759 + ((wh_6755[0] - r_6759) * s_4_9908));;
                g_6760 = (g_6760 + ((wh_6755[1] - g_6760) * s_4_9908));;
                b_6761 = (b_6761 + ((wh_6755[2] - b_6761) * s_4_9908));;
                if (du_6757 > 0.02) {
                    if (self.g_LIT_6430.get(i_6747) > 0.0) {
                        s_5_9909 = ((du_6757 * 0.36) * self.g_LIT_6430.get(i_6747));;
                        r_6759 = (r_6759 + ((255.0 - r_6759) * s_5_9909));;
                        g_6760 = (g_6760 + ((168.0 - g_6760) * s_5_9909));;
                        b_6761 = (b_6761 + ((128.0 - b_6761) * s_5_9909));;
                    } else {
                        if (self.g_LIT_6430.get(i_6747) < 0.0) {
                            s_6_9910 = (((-du_6757) * 0.34) * self.g_LIT_6430.get(i_6747));;
                            r_6759 = (r_6759 + ((92.0 - r_6759) * s_6_9910));;
                            g_6760 = (g_6760 + ((72.0 - g_6760) * s_6_9910));;
                            b_6761 = (b_6761 + ((136.0 - b_6761) * s_6_9910));;
                        }
                    }
                }
            }
            l_6746 = 0;;
            'l2: while (l_6746 < 11) {
                h_6749 = (((l_6746 as f64) / ((11 - 1) as f64)) * 0.94);;
                if (i_6747 == 35) {
                    h_6749 = (h_6749 * (1.0 - (0.6 * win_6756)));;
                }
                k_2_9900 = (((l_6746 * 39) + i_6747) * 3);;
                l_g_LUT_6434.set(k_2_9900, (r_6759 + ((self.g_HZC_6398.r().get(0) - r_6759) * h_6749)));;
                l_g_LUT_6434.set((k_2_9900 + 1), (g_6760 + ((self.g_HZC_6398.r().get(1) - g_6760) * h_6749)));;
                l_g_LUT_6434.set((k_2_9900 + 2), (b_6761 + ((self.g_HZC_6398.r().get(2) - b_6761) * h_6749)));;
                l_6746 = l_6746 + 1;
            }
            i_6747 = i_6747 + 1;
        }
        i_2_9898 = 1;;
        'l3: while (i_2_9898 < 64) {
            { let t0 = i_2_9898; let t1 = i64f(m::round((self.f_clamp_936_2((((m::pow((1.0 - m::min(1.0, ((i_2_9898 as f64) / 24.0))), 2.2) * 0.72) + (self.g_HZ_6397.get() * (1.05 - ((i_2_9898 as f64) / 70.0)))) + ((0.1 * ((1.0 - self.g_w1_6391.r().d[6].get()) - (self.g_w1_6391.r().d[7].get() * 0.7))) * (self.g_D_6385.get() + (0.4 * self.g_U_6386.get())))), 0, 1) * ((11 - 1) as f64)))); l_g_QH_6438.seti(t0, t1); };
            i_2_9898 = i_2_9898 + 1;
        }
    }

    fn f_C_1_3(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_cloudTones_995(&self) {
        let mut hi_6851: Arr<f64> = <Arr<f64>>::u();
        let mut md_6852: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6853: Arr<f64> = <Arr<f64>>::u();
        let mut f_6854: f64 = f64::NAN;
        let mut hi_2_9955: Arr<f64> = <Arr<f64>>::u();
        let mut md_2_9956: Arr<f64> = <Arr<f64>>::u();
        let mut lo_2_9957: Arr<f64> = <Arr<f64>>::u();
        f_6854 = self.g_w1_6391.r().d[3].get();
        hi_6851 = self.f_mix_939(&self.f_mix_939(&self.f_C_1_3(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 184.0, 144.0]), 0.45), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![244.0, 251.0, 255.0]), 0.3), self.g_N_6387.get());;
        md_6852 = self.f_mix_939(&self.f_mix_939(&self.f_C_1_3(&Arr::of(vec![228.0, 240.0, 250.0])), &Arr::of(vec![220.0, 164.0, 172.0]), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.72), self.g_N_6387.get());;
        lo_6853 = self.f_mix_939(&self.f_mix_939(&self.f_C_1_3(&Arr::of(vec![188.0, 212.0, 238.0])), &Arr::of(vec![144.0, 136.0, 188.0]), self.g_U_6386.get()), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.2), self.g_N_6387.get());;
        hi_2_9955 = self.f_mix_939(&hi_6851, &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.4 * self.g_D_6385.get()) + 0.1)), f_6854);;
        md_2_9956 = self.f_mix_939(&md_6852, &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.62), f_6854);;
        lo_2_9957 = self.f_mix_939(&lo_6853, &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.62), f_6854);;
        self.g_CT_6474.set(Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), hi_2_9955.clone(), md_2_9956.clone(), self.f_mix_939(&md_2_9956, &lo_2_9957, 0.6), lo_2_9957.clone(), self.f_mix_939(&lo_2_9957, &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.4), 0.45)]));;
    }

    fn f_rect_941_0(&self, x_6537: i64, y_6538: i64, w_6539: i64, h_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (y_6538 as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6558: i64, y_6559: i64, w_6560: i64, c_6561: &Arr<f64>, a_6562: f64) {
        self.f_rect_941_0(x_6558, y_6559, w_6560, 1, &c_6561, a_6562);
    }

    fn f_px_942_0(&self, x_6553: i64, y_6554: i64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut p_6557: i64 = 0;
        let mut x_2_9846: i64 = 0;
        let mut y_2_9847: i64 = 0;
        x_2_9846 = x_6553;;
        y_2_9847 = y_6554;;
        if (((((x_2_9846 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9846 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9847 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9847 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6557 = (((y_2_9847 * 128) + x_2_9846) * 3);
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            l_g_fb_5.set(p_6557, c_6555[0]);;
            l_g_fb_5.set((p_6557 + 1), c_6555[1]);;
            l_g_fb_5.set((p_6557 + 2), c_6555[2]);;
        } else {
            if (a_6556 > 0.0) {
                { let t0 = p_6557; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6555[0] - (l_g_fb_5.geti(p_6557) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6557 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6555[1] - (l_g_fb_5.geti((p_6557 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6557 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6555[2] - (l_g_fb_5.geti((p_6557 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_tl_961_0(&self, x_6652: f64) -> i64 {
        return i64f(m::round((self.g_HE_6417.get() + ((self.g_TA_6416.get() * (x_6652 - 64.0)) / 64.0))));
    }

    fn f_glow_947_0(&self, cx_6589: f64, cy_6590: i64, r_6591: i64, col_6592: &Arr<f64>, a_6593: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6594: i64 = 0;
        let mut j_6595: i64 = 0;
        let mut d_6596: i64 = 0;
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut p_6599: i64 = 0;
        let mut r2_6600: i64 = 0;
        let mut cx_2_9854: i64 = 0;
        let mut cy_2_9855: i64 = 0;
        let mut col_2_9856: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9860: f64 = f64::NAN;
        if (a_6593 < 0.02) {
            return;
        }
        col_2_9856 = self.f_C_1_3(&col_6592);;
        cx_2_9854 = i64f(m::round(cx_6589));;
        cy_2_9855 = cy_6590;;
        r2_6600 = (r_6591 * r_6591);
        j_6595 = (-r_6591);;
        'l1: while (j_6595 <= r_6591) {
            'c1: {
                y_6598 = (cy_2_9855 + j_6595);;
                if ((y_6598 < 0) || (y_6598 >= 64)) {
                    break 'c1;
                }
                i_6594 = (-r_6591);;
                'l2: while (i_6594 <= r_6591) {
                    'c2: {
                        x_6597 = (cx_2_9854 + i_6594);;
                        d_6596 = ((i_6594 * i_6594) + (j_6595 * j_6595));;
                        if (((d_6596 > r2_6600) || (x_6597 < 0)) || (x_6597 >= 128)) {
                            break 'c2;
                        }
                        d_2_9860 = (a_6593 * (1.0 - (m::sqrt((d_6596 as f64)) / (r_6591 as f64))));;
                        p_6599 = (((y_6598 * 128) + x_6597) * 3);;
                        l_g_fb_5.set(p_6599, m::min(255.0, ((l_g_fb_5.geti(p_6599) as f64) + (col_2_9856.get(0) * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 1)) as f64) + (col_2_9856.get(1) * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 2)) as f64) + (col_2_9856.get(2) * d_2_9860))));;
                    }
                    i_6594 = i_6594 + 1;
                }
            }
            j_6595 = j_6595 + 1;
        }
    }

    fn f_rect_941_1(&self, x_6537: f64, y_6538: i64, w_6539: i64, h_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (i64f(m::floor(x_6537)) as f64);
        y0_6544 = (y_6538 as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_disc_945_0(&self, cx_6568: f64, cy_6569: i64, r_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let mut rr_6573: f64 = f64::NAN;
        let mut j_6574: i64 = 0;
        let mut i_6575: i64 = 0;
        rr_6573 = (((r_6570 * r_6570) as f64) + ((r_6570 as f64) * 0.6));
        j_6574 = (-r_6570);;
        'l1: while (j_6574 <= r_6570) {
            i_6575 = r_6570;;
            'l2: while ((((i_6575 * i_6575) + (j_6574 * j_6574)) as f64) > rr_6573) {
                i_6575 = i_6575 - 1;
            }
            self.f_rect_941_1((cx_6568 - (i_6575 as f64)), (cy_6569 + j_6574), ((i_6575 * 2) + 1), 1, &c_6571, a_6572);
            j_6574 = j_6574 + 1;
        }
    }

    fn f_glow_947_1(&self, cx_6589: f64, cy_6590: i64, r_6591: i64, col_6592: [f64; 3], a_6593: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6594: i64 = 0;
        let mut j_6595: i64 = 0;
        let mut d_6596: i64 = 0;
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut p_6599: i64 = 0;
        let mut r2_6600: i64 = 0;
        let mut cx_2_9854: i64 = 0;
        let mut cy_2_9855: i64 = 0;
        let mut col_2_9856: [f64; 3] = <[f64; 3]>::u();
        let mut d_2_9860: f64 = f64::NAN;
        if (a_6593 < 0.02) {
            return;
        }
        col_2_9856 = self.f_C_1_1(col_6592);;
        cx_2_9854 = i64f(m::round(cx_6589));;
        cy_2_9855 = cy_6590;;
        r2_6600 = (r_6591 * r_6591);
        j_6595 = (-r_6591);;
        'l1: while (j_6595 <= r_6591) {
            'c1: {
                y_6598 = (cy_2_9855 + j_6595);;
                if ((y_6598 < 0) || (y_6598 >= 64)) {
                    break 'c1;
                }
                i_6594 = (-r_6591);;
                'l2: while (i_6594 <= r_6591) {
                    'c2: {
                        x_6597 = (cx_2_9854 + i_6594);;
                        d_6596 = ((i_6594 * i_6594) + (j_6595 * j_6595));;
                        if (((d_6596 > r2_6600) || (x_6597 < 0)) || (x_6597 >= 128)) {
                            break 'c2;
                        }
                        d_2_9860 = (a_6593 * (1.0 - (m::sqrt((d_6596 as f64)) / (r_6591 as f64))));;
                        p_6599 = (((y_6598 * 128) + x_6597) * 3);;
                        l_g_fb_5.set(p_6599, m::min(255.0, ((l_g_fb_5.geti(p_6599) as f64) + (col_2_9856[0] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 1)) as f64) + (col_2_9856[1] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 2)) as f64) + (col_2_9856[2] * d_2_9860))));;
                    }
                    i_6594 = i_6594 + 1;
                }
            }
            j_6595 = j_6595 + 1;
        }
    }

    fn f_rect_941_2(&self, x_6537: i64, y_6538: i64, w_6539: i64, h_6540: i64, c_6541: [f64; 3], a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541;
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (y_6538 as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541[0];
        g_6551 = c_6541[1];
        b_6552 = c_6541[2];
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_0(&self, x_6563: i64, y_6564: i64, h_6565: i64, c_6566: &Arr<f64>, a_6567: f64) {
        self.f_rect_941_0(x_6563, y_6564, 1, h_6565, &c_6566, a_6567);
    }

    fn f_streaks_1002(&self, n_6909: i64, a_6910: f64, col_6911: &Arr<f64>, y0_6912: i64, y1_6913: i64, th_6914: f64, sd_6915: i64) {
        let mut i_6916: i64 = 0;
        let mut L_6917: f64 = f64::NAN;
        let mut x_6918: f64 = f64::NAN;
        let mut y_6919: f64 = f64::NAN;
        let mut b_6920: i64 = 0;
        let mut c_6921: f64 = f64::NAN;
        i_6916 = 0;
        'l1: while (i_6916 < n_6909) {
            L_6917 = (34.0 + (self.f_hsh_938_0(((i_6916 * 3) + sd_6915)) * 44.0));
            x_6918 = (self.f_wrap_960_0(((((i_6916 * 47) as f64) + (self.f_hsh_938_0((i_6916 + sd_6915)) * 40.0)) - (self.g_S_6388.r().d[4].get() * (1.4 + (self.f_hsh_938_0((i_6916 * 7)) * 1.2)))), 190) - 60.0);
            y_6919 = ((y0_6912 as f64) + (((y1_6913 - y0_6912) as f64) * self.f_hsh_938_1((((i_6916 as f64) * 5.3) + (sd_6915 as f64)))));
            b_6920 = 0;;
            'l2: while ((b_6920 as f64) < L_6917) {
                c_6921 = ((th_6914 * m::pow(m::sin((((b_6920 as f64) / L_6917) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949(((b_6920 as f64) / 9.0), (i_6916 + sd_6915))));;
                if (c_6921 > 0.4) {
                    self.f_vl_944_0(i64f(m::round((x_6918 + (b_6920 as f64)))), i64f(m::round(y_6919)), i64f(m::round(c_6921)), &col_6911, a_6910);
                }
                b_6920 = b_6920 + 1;
            }
            i_6916 = i_6916 + 1;
        }
    }

    fn f_sheet_1003(&self, n_6922: Sym, a_6923: f64, c_6924: &Arr<f64>, c2_6925: &Arr<f64>, amp_6926: i64) {
        let mut p_6927: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6928: i64 = 0;
        let mut y_6929: i64 = 0;
        let mut u_6930: i64 = 0;
        p_6927 = self.g_EDGE_6483.dg(n_6922);
        if (a_6923 < 0.02) {
            return;
        }
        x_6928 = 0;;
        'l1: while (x_6928 < 128) {
            'c1: {
                y_6929 = i64f(m::round((((self.f_poly_959_0(&p_6927, x_6928) + ((amp_6926 as f64) * (self.f_n1_949((((x_6928 as f64) + (self.g_S_6388.r().d[4].get() * 1.6)) / 15.0), 31) - 0.5))) + ((0.4 * (amp_6926 as f64)) * (self.f_n1_949((((x_6928 as f64) + (self.g_S_6388.r().d[4].get() * 1.6)) / 4.0), 32) - 0.5))) - ((1.0 - self.f_sm_948(a_6923)) * 26.0))));;
                if (y_6929 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6928, 0, y_6929, &c_6924, f64::NAN);
                u_6930 = i64f(m::round((1.6 + (2.0 * self.f_n1_949((((x_6928 as f64) + self.g_S_6388.r().d[4].get()) / 19.0), 9)))));;
                self.f_vl_944_0(x_6928, (y_6929 - u_6930), u_6930, &c2_6925, f64::NAN);
            }
            x_6928 = x_6928 + 1;
        }
    }

    fn f_glow_947_2(&self, cx_6589: i64, cy_6590: i64, r_6591: i64, col_6592: [f64; 3], a_6593: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6594: i64 = 0;
        let mut j_6595: i64 = 0;
        let mut d_6596: i64 = 0;
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut p_6599: i64 = 0;
        let mut r2_6600: i64 = 0;
        let mut cx_2_9854: i64 = 0;
        let mut cy_2_9855: i64 = 0;
        let mut col_2_9856: [f64; 3] = <[f64; 3]>::u();
        let mut d_2_9860: f64 = f64::NAN;
        if (a_6593 < 0.02) {
            return;
        }
        col_2_9856 = self.f_C_1_1(col_6592);;
        cx_2_9854 = cx_6589;;
        cy_2_9855 = cy_6590;;
        r2_6600 = (r_6591 * r_6591);
        j_6595 = (-r_6591);;
        'l1: while (j_6595 <= r_6591) {
            'c1: {
                y_6598 = (cy_2_9855 + j_6595);;
                if ((y_6598 < 0) || (y_6598 >= 64)) {
                    break 'c1;
                }
                i_6594 = (-r_6591);;
                'l2: while (i_6594 <= r_6591) {
                    'c2: {
                        x_6597 = (cx_2_9854 + i_6594);;
                        d_6596 = ((i_6594 * i_6594) + (j_6595 * j_6595));;
                        if (((d_6596 > r2_6600) || (x_6597 < 0)) || (x_6597 >= 128)) {
                            break 'c2;
                        }
                        d_2_9860 = (a_6593 * (1.0 - (m::sqrt((d_6596 as f64)) / (r_6591 as f64))));;
                        p_6599 = (((y_6598 * 128) + x_6597) * 3);;
                        l_g_fb_5.set(p_6599, m::min(255.0, ((l_g_fb_5.geti(p_6599) as f64) + (col_2_9856[0] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 1)) as f64) + (col_2_9856[1] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 2)) as f64) + (col_2_9856[2] * d_2_9860))));;
                    }
                    i_6594 = i_6594 + 1;
                }
            }
            j_6595 = j_6595 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S24>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8587: f64 = f64::NAN;
        let mut u_4_8589: f64 = f64::NAN;
        let mut n_2_8591: i64 = 0;
        let mut n_3_8592: i64 = 0;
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
                n_2_8591 = 0;;
                'l3: while (n_2_8591 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8591), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8591) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8591) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8591) * hw_3877[2])));;
                    n_2_8591 = n_2_8591 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8587 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8587)) + (self.f_lum_601(&b_3886) * u_2_8587)));;
                    n_3_8592 = 0;;
                    'l4: while (n_3_8592 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8592) * (1.0 - u_2_8587)) + (b_3886.get(n_3_8592) * u_2_8587)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8592); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8592))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8592 = n_3_8592 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8589 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8589)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8589)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8589)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S24>, hw_3843: [f64; 3]) {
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
        let mut q_2_8574: f64 = f64::NAN;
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
                    q_2_8574 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8574) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8574 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8574 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8574 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8574) * a_3862) + (H_3849.getf((q_2_8574 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8574 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8574 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8574) * a_3862) + (U_3850.getf((q_2_8574 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8574 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8574 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S24>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S24>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S24>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S24>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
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
        let mut lean_2_8610: f64 = f64::NAN;
        let mut run_2_8611: i64 = 0;
        let mut x_3_8613: i64 = 0;
        let mut k_3_8615: i64 = 0;
        let mut k_4_8616: f64 = f64::NAN;
        let mut k_5_8617: i64 = 0;
        let mut k_6_8618: i64 = 0;
        let mut k_7_8619: i64 = 0;
        let mut y0_3_8621: f64 = f64::NAN;
        let mut g_3_8623: f64 = f64::NAN;
        let mut n_3_8625: f64 = f64::NAN;
        let mut y_3_8628: f64 = f64::NAN;
        let mut y_4_8629: i64 = 0;
        let mut v_3_8631: f64 = f64::NAN;
        let mut v_4_8632: f64 = f64::NAN;
        let mut xx_2_8633: f64 = f64::NAN;
        let mut d_2_8634: i64 = 0;
        let mut i_3_8636: i64 = 0;
        let mut bn_3_8638: i64 = 0;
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
        x_3_8613 = best_3939;;
        k_3_8615 = (x_3_8613 - X_3915);;
        y0_3_8621 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8615) as f64));;
        g_3_8623 = self.f_gnd_603_0(&f_3914, x_3_8613);;
        f_3914.bx_.set((x_3_8613 as f64));;
        f_3914.by_.set(y0_3_8621);;
        n_3_8625 = (g_3_8623 - y0_3_8621);;
        lean_2_8610 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8631 = 0.0;;
        run_2_8611 = 0;;
        xx_3941 = (x_3_8613 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8628 = (y0_3_8621 - 3.0);;
        'l3: while (y_3_8628 < g_3_8623) {
            if ({ let o_ = run_2_8611; run_2_8611 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8613 as f64))) > (3.0 + (n_3_8625 * 0.2))) { (if (xx_3941 > (x_3_8613 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8616 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8631 = (((d_3928 as f64) * (if (k_4_8616 < 0.3) { 0.2 } else { (if (k_4_8616 < 0.65) { 0.5 } else { (if (k_4_8616 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8610);;
                run_2_8611 = (if ((v_3_8631 * v_3_8631) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8631), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8617 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8628, (if (y_3_8628 < y0_3_8621) { (0.35 + (0.2 * ((y_3_8628 - y0_3_8621) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8617 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8617 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8617) {
                    self.f_put_606(bn_3932, y_3_8628, (if (y_3_8628 < y0_3_8621) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8617 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8628, v_3_8631]);
            y_3_8628 = y_3_8628 + 1.0;
        }
        bn_3_8638 = (if (n_3_8625 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8636 = 0;;
        'l5: while (i_3_8636 < bn_3_8638) {
            'c5: {
                k_6_8618 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8636 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8638 as f64))) * n_3_8625))));;
                if (k_6_8618 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8618)[0];;
                by_3934 = S_3937.at(k_6_8618)[1];;
                d_2_8634 = (if ((i_3_8636 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8634 = (-d_2_8634);;
                }
                len_3935 = m::min(((g_3_8623 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8625)))) as f64));;
                v_4_8632 = ((d_2_8634 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8633 = (bx_3933 + (d_2_8634 as f64));;
                y_4_8629 = 1;;
                'l6: while ((y_4_8629 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8633)), (by_3934 + (y_4_8629 as f64)), (0.72 - ((0.5 * (y_4_8629 as f64)) / len_3935)), &f_3914);
                    k_7_8619 = i64f(m::round(xx_2_8633));;
                    xx_2_8633 = (xx_2_8633 + (v_4_8632 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8633)) - k_7_8619)).abs() > 1) && ((y_4_8629 as f64) < len_3935)) {
                        self.f_put_606((k_7_8619 + d_2_8634), (by_3934 + (y_4_8629 as f64)), (0.66 - ((0.5 * (y_4_8629 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8629 = y_4_8629 + 1;
                }
            }
            i_3_8636 = i_3_8636 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S24>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7263: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7263 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7263; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7263) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7263 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7263 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7263 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7263 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S24>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8646: f64 = f64::NAN;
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
                    q_2_8646 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8646)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8646)), (hb_3965 + ((246.0 - hb_3965) * q_2_8646)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S24>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_8648: f64 = f64::NAN;
        let mut R_2_8649: f64 = f64::NAN;
        let mut x_3_8652: f64 = f64::NAN;
        let mut x_4_8653: f64 = f64::NAN;
        let mut v_3_8655: f64 = f64::NAN;
        let mut v_4_8656: f64 = f64::NAN;
        let mut v_5_8657: f64 = f64::NAN;
        let mut v_6_8658: f64 = f64::NAN;
        let mut v_7_8659: f64 = f64::NAN;
        let mut v_8_8660: f64 = f64::NAN;
        let mut y_3_8662: f64 = f64::NAN;
        let mut y_4_8663: f64 = f64::NAN;
        let mut E_2_8665: R<S29> = <R<S29>>::u();
        let mut q_2_8666: f64 = f64::NAN;
        let mut p_3_8668: f64 = f64::NAN;
        let mut j_3_8671: f64 = f64::NAN;
        let mut i_3_8675: f64 = f64::NAN;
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
            R_2_8649 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8655 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8649);;
                if (v_3_8655 > 0.0) {
                    v_3_8655 = (v_3_8655 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8655) * v_3_8655)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8662 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8662 < h_3985) && ((y_3_8662 + Y_3987) < f_3974.y1_.get())) && ((y_3_8662 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8662 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8652 = xa_4000;;
            'l4: while (x_3_8652 < xb_4001) {
                'c4: {
                    e_2_8648 = 0.0;;
                    if ((x_3_8652 < 0.0) || (x_3_8652 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8652 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8652 < 0.0) { (((y_3_8662 * L_4006) - 1.0) - x_3_8652) } else { (((y_3_8662 * M_4007) + x_3_8652) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8648 = E_4005.m_.r().getf((if (x_3_8652 < 0.0) { (-1.0 - x_3_8652) } else { (x_3_8652 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8662 * w_3984) + x_3_8652);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8652 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8652));;
                            } else {
                                if (x_3_8652 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8652 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8662 + Y_3987) * bw_3976) + x_3_8652) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8656 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8648 != 0.0) {
                        v_4_8656 = (v_4_8656 + ((E_4005.v_.r().getf(q_3997) - v_4_8656) * e_2_8648));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8652 + 50.0)) * m_3982.gy_.r().getf(y_3_8662));;
                        v_4_8656 = (v_4_8656 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8656))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8657 = ((((i64f(m::floor(((v_4_8656 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8657 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8657 = 7.99;;
                        }
                        k_3996 = (v_5_8657 - ((i32f(v_5_8657) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8657) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8656) | i32i(0));;
                        v_4_8656 = (v_4_8656 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8656 } else { (if (v_4_8656 > 0.68) { ((v_4_8656 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8658 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8658 = (v_6_8658 + ((hz_4010.get(0) - v_6_8658) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8658 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8659 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8659 = (v_7_8659 + ((hz_4010.get(1) - v_7_8659) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8659 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8660 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8660 = (v_8_8660 + ((hz_4010.get(2) - v_8_8660) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8660 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8652 = x_3_8652 + 1.0;
            }
            y_3_8662 = y_3_8662 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8663 = f_3974.y0_.get();;
            'l5: while (y_4_8663 < Y_3987) {
                x_4_8653 = f_3974.x0_.get();;
                'l6: while (x_4_8653 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8668 = (x_4_8653 - (X_3986 as f64));;
                        if ((p_3_8668 < (-L_4006)) || (p_3_8668 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8668 < 0.0) || (p_3_8668 >= w_3984)) {
                            E_2_8665 = m_3982.en_.r().get((if (p_3_8668 < 0.0) { 0 } else { 1 }));;
                            q_2_8666 = (if (p_3_8668 < 0.0) { (-1.0 - p_3_8668) } else { (p_3_8668 - w_3984) });;
                            if ((E_2_8665.k_.r().getf(q_2_8666) * m_3982.a_.r().get(E_2_8665.p_.r().getif(q_2_8666))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8668) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8671 = (((y_4_8663 * bw_3976) + x_4_8653) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8671 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8675 = (((Y_3987 * bw_3976) + x_4_8653) * 3.0);;
                        buf_3975.setif(j_3_8671, buf_3975.getif(i_3_8675));;
                        buf_3975.setif((j_3_8671 + 1.0), buf_3975.getif((i_3_8675 + 1.0)));;
                        buf_3975.setif((j_3_8671 + 2.0), buf_3975.getif((i_3_8675 + 2.0)));;
                    }
                    x_4_8653 = x_4_8653 + 1.0;
                }
                y_4_8663 = y_4_8663 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_1004(&self) {
        let mut y_6931: i64 = 0;
        let mut q_6933: f64 = f64::NAN;
        let mut c_6934: Arr<f64> = <Arr<f64>>::u();
        let mut a_6935: f64 = f64::NAN;
        let mut i_6936: i64 = 0;
        let mut y_2_9991: i64 = 0;
        let mut y_3_9992: i64 = 0;
        let mut c_3_9995: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9996: f64 = f64::NAN;
        let mut a_3_9997: f64 = f64::NAN;
        let mut a_4_9998: f64 = f64::NAN;
        let mut a_5_9999: f64 = f64::NAN;
        let mut a_6_10000: f64 = f64::NAN;
        let mut a_7_10001: f64 = f64::NAN;
        y_6931 = 0;;
        'l1: while (y_6931 < (23 + 8)) {
            q_6933 = (m::min(1.0, ((y_6931 as f64) / 23.0)) * 2.0);;
            c_6934 = (if (q_6933 < 1.0) { self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), q_6933) } else { self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), (q_6933 - 1.0)) });;
            self.f_hl_943_0(0, y_6931, 128, &c_6934, f64::NAN);
            y_6931 = y_6931 + 1;
        }
        a_6935 = (self.g_N_6387.get() * self.f_clamp_936_2((((self.g_w1_6391.r().d[8].get() + (self.g_w1_6391.r().d[9].get() * 0.7)) + (self.g_w1_6391.r().d[6].get() * 0.8)) + (self.g_w1_6391.r().d[7].get() * 0.3)), 0, 1));;
        if (a_6935 > 0.05) {
            i_6936 = 0;;
            'l2: while (i_6936 < 40) {
                if ((m::abs(((self.f_hsh_938_1((((i_6936 as f64) * 17.3) + 4.0)) * 128.0) - 97.0)) > 9.0) || ((a_6935 * self.g_MOON_6400.get()) < 0.3)) {
                    self.f_px_942_0(i64f(m::floor((self.f_hsh_938_1((((i_6936 as f64) * 17.3) + 4.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_1((((i_6936 as f64) * 29.7) + 8.0)) * 19.0))), (if ((i_6936 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6935 * ((0.35 + (0.4 * self.f_hsh_938_0(i_6936))) + (0.15 * m::sin(((self.g_t_6389.get() * 0.8) + (i_6936 as f64)))))));
                }
                i_6936 = i_6936 + 1;
            }
        }
        a_2_9996 = (((self.g_SUN_6399.get() * (1.0 - self.g_N_6387.get())) * (1.0 - self.f_sm_948((self.g_w1_6391.r().d[5].get() * 2.0)))) * self.f_sm_948((self.g_U_6386.get() * 1.4)));;
        y_2_9991 = ((((17 + self.f_tl_961_0(98.0)) - i64f(m::round((self.g_D_6385.get() * 22.0)))) + i64f(m::round((self.g_N_6387.get() * 12.0)))) - i64f(m::round(((1.0 - self.f_clamp_936_2(((self.g_SUN_6399.get() - 0.3) * 2.0), 0, 1)) * 34.0))));;
        if (a_2_9996 > 0.03) {
            self.f_glow_947_0(98.0, y_2_9991, 30, &self.f_mix_939(&Arr::of(vec![255.0, 176.0, 64.0]), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 144.0, 64.0]), 0.4), 0.5), (0.36 * a_2_9996));
            self.f_disc_945_0(98.0, y_2_9991, 5, &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 252.0, 224.0]), self.f_clamp_936_1((a_2_9996 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        a_3_9997 = (self.g_N_6387.get() * self.g_MOON_6400.get());;
        if (a_3_9997 > 0.03) {
            y_3_9992 = ((11 + self.f_tl_961_0(97.0)) + i64f(m::round(((1.0 - self.g_N_6387.get()) * 20.0))));;
            self.f_glow_947_1(97.0, y_3_9992, 15, [140.0, 172.0, 240.0], ((0.36 * a_3_9997) * (1.0 - self.f_sm_948((self.g_w1_6391.r().d[5].get() * 2.0)))));
            self.f_disc_945_0(97.0, y_3_9992, 4, &self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.5), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_1((self.g_MOON_6400.get() * 1.3), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6391.r().d[5].get() * 2.0))));
            if ((self.g_MOON_6400.get() > 0.6) && (self.g_w1_6391.r().d[5].get() < 0.2)) {
                self.f_rect_941_2((97 - 2), (y_3_9992 - 2), 2, 2, [228.0, 220.0, 196.0], f64::NAN);
                self.f_px_942_0((97 + 1), (y_3_9992 + 2), [228.0, 220.0, 196.0], f64::NAN);
                self.f_px_942_0((97 + 2), y_3_9992, [236.0, 228.0, 204.0], f64::NAN);
            }
        }
        c_3_9995 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);;
        if (self.g_U_6386.get() > 0.3) {
            c_3_9995 = self.f_mix_939(&c_3_9995, &Arr::of(vec![255.0, 200.0, 144.0]), (0.5 * self.g_U_6386.get()));;
        }
        a_4_9998 = ((self.g_w1_6391.r().d[8].get() * 0.6) + (self.g_w1_6391.r().d[9].get() * 0.7));;
        if (a_4_9998 > 0.03) {
            self.f_streaks_1002(4, a_4_9998, &c_3_9995, 6, 19, 1.4, 3);
        }
        a_5_9999 = self.g_w1_6391.r().d[6].get();;
        if (a_5_9999 > 0.03) {
            self.f_streaks_1002(7, (0.75 * a_5_9999), &c_3_9995, 2, 19, 1.7, 9);
        }
        a_6_10000 = self.g_w1_6391.r().d[10].get();;
        if (a_6_10000 > 0.03) {
            self.f_streaks_1002(7, (0.5 * a_6_10000), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![52.0, 64.0, 92.0]), 0.16), 0, 17, 2.8, 5);
            self.f_streaks_1002(3, (0.5 * a_6_10000), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 14, 19, 1.5, 15);
        }
        self.f_sheet_1003(Sym(133), self.g_w1_6391.r().d[1].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.24), 4);
        if (self.g_w1_6391.r().d[1].get() > 0.03) {
            self.f_streaks_1002(5, (0.5 * self.g_w1_6391.r().d[1].get()), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.18), 0, 12, 3.2, 7);
        }
        self.f_sheet_1003(Sym(142), self.g_w1_6391.r().d[2].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.35), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.3), 3);
        self.f_sheet_1003(Sym(149), self.g_w1_6391.r().d[7].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.35), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.5), 5);
        self.f_sheet_1003(Sym(145), self.g_w1_6391.r().d[4].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.3), 5);
        self.f_sheet_1003(Sym(135), self.g_w1_6391.r().d[11].get(), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.3), 4);
        a_7_10001 = self.g_w1_6391.r().d[0].get();;
        self.f_sheet_1003(Sym(134), a_7_10001, &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![20.0, 32.0, 48.0]), 0.16), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(2), 0.24), 4);
        if (a_7_10001 > 0.3) {
            self.f_streaks_1002(5, (0.55 * a_7_10001), &self.f_mix_939(&self.g_SK_6393.r().get(0), &Arr::of(vec![12.0, 24.0, 40.0]), 0.35), 1, 13, 3.6, 17);
            self.f_streaks_1002(3, (0.5 * a_7_10001), &self.f_mix_939(&self.g_SK_6393.r().get(0), &self.g_SK_6393.r().get(1), 0.45), 5, 15, 2.0, 27);
            if (self.g_fl_6410.get() > 0.02) {
                self.f_glow_947_2(76, 10, 26, [232.0, 240.0, 255.0], (self.g_fl_6410.get() * 0.8));
            }
        }
        if tr(self.g_S_6388.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6388.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6385.get(), self.g_U_6386.get(), self.g_N_6387.get()], &self.g_SK_6393.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_ridge_1005(&self) {
        let l_g_TL_6415 = self.g_TL_6415.sl();
        let mut x_6937: i64 = 0;
        let mut u_6938: f64 = f64::NAN;
        let mut h_6939: i64 = 0;
        let mut c_6940: Arr<f64> = <Arr<f64>>::u();
        let mut s_6941: Arr<f64> = <Arr<f64>>::u();
        let mut o_6942: f64 = f64::NAN;
        c_6940 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(1), &self.f_A_955_0([112.0, 136.0, 200.0]), 0.5), &self.g_SK_6393.r().get(2), 0.25);
        s_6941 = self.f_mix_939(&c_6940, &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 + (0.4 * self.g_cv_6405.get())));
        o_6942 = (self.g_S_6388.r().d[2].get() * 0.035);
        x_6937 = 0;;
        'l1: while (x_6937 < 128) {
            u_6938 = ((x_6937 as f64) + o_6942);;
            h_6939 = i64f(m::round(((1.0 + (4.6 * m::pow(self.f_n1_949((u_6938 / 21.0), 41), 1.8))) + (1.3 * self.f_n1_949((u_6938 / 5.0), 42)))));;
            self.f_vl_944_0(x_6937, ((23 + l_g_TL_6415.geti(x_6937)) - h_6939), (h_6939 + 2), &c_6940, f64::NAN);
            if (h_6939 > 3) {
                self.f_vl_944_0(x_6937, ((23 + l_g_TL_6415.geti(x_6937)) - h_6939), (if (h_6939 > 4) { 2 } else { 1 }), &s_6941, f64::NAN);
            }
            x_6937 = x_6937 + 1;
        }
    }

    fn f_wrap_960_1(&self, v_6650: i64, n_6651: f64) -> f64 {
        return ((((v_6650 as f64) % n_6651) + n_6651) % n_6651);
    }

    fn f_row_986(&self, q_6765: i64, off_6766: f64) {
        let l_g_QH_6438 = self.g_QH_6438.sl();
        let l_g_TL_6415 = self.g_TL_6415.sl();
        let l_g_LUT_6434 = self.g_LUT_6434.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut m_6767: Ta<u8> = <Ta<u8>>::u();
        let mut w_6768: f64 = f64::NAN;
        let mut i_6769: i64 = 0;
        let mut f_6770: f64 = f64::NAN;
        let mut lo_6771: i64 = 0;
        let mut x_6772: i64 = 0;
        let mut y_6773: i64 = 0;
        let mut p_6774: i64 = 0;
        let mut a_6775: i64 = 0;
        let mut b_6776: i64 = 0;
        let mut n_6777: f64 = f64::NAN;
        let mut r_6778: f64 = f64::NAN;
        let mut g_6779: f64 = f64::NAN;
        let mut l_6780: f64 = f64::NAN;
        let mut wa_6781: bool = false;
        let mut gx_6782: f64 = f64::NAN;
        let mut ga_6783: f64 = f64::NAN;
        let mut gu_6784: f64 = f64::NAN;
        let mut c0_6785: f64 = f64::NAN;
        let mut c1_6786: f64 = f64::NAN;
        let mut c2_6787: f64 = f64::NAN;
        let mut i_2_9914: f64 = f64::NAN;
        let mut a_2_9916: i64 = 0;
        let mut b_2_9918: i64 = 0;
        let mut l_3_9926: f64 = f64::NAN;
        let mut l_4_9927: f64 = f64::NAN;
        m_6767 = self.g_GM_6435.r().get(q_6765);
        w_6768 = self.g_GW_6436.r().get(q_6765);
        i_6769 = i64f(m::floor(off_6766));
        f_6770 = (off_6766 - (i_6769 as f64));
        lo_6771 = ((l_g_QH_6438.geti(q_6765) * 39) * 3);
        gx_6782 = self.g_GX_6411.get();
        ga_6783 = (self.g_GA_6412.get() * (0.62 + (0.38 * m::sin((((q_6765 as f64) * 2.4) + (self.g_t_6389.get() * 1.7))))));
        gu_6784 = (self.g_w1_6391.r().d[6].get() * 0.34);
        c0_6785 = self.g_GC_6463.get()[0];
        c1_6786 = self.g_GC_6463.get()[1];
        c2_6787 = self.g_GC_6463.get()[2];
        i_2_9914 = self.f_wrap_960_1(i_6769, w_6768);;
        x_6772 = 0;;
        'l1: while (x_6772 < 128) {
            'c1: {
                y_6773 = ((23 + q_6765) + l_g_TL_6415.geti(x_6772));;
                a_6775 = m_6767.getif(i_2_9914);;
                b_6776 = m_6767.getif((i_2_9914 + 1.0));;
                if ({ i_2_9914 = i_2_9914 + 1.0; i_2_9914 } >= w_6768) {
                    i_2_9914 = 0.0;;
                }
                if ((y_6773 > 63) || (y_6773 < 0)) {
                    break 'c1;
                }
                p_6774 = (((y_6773 * 128) + x_6772) * 3);;
                wa_6781 = ((a_6775 > 12) && (a_6775 < 16));;
                a_2_9916 = (lo_6771 + (a_6775 * 3));;
                b_2_9918 = (lo_6771 + (b_6776 * 3));;
                r_6778 = (l_g_LUT_6434.get(a_2_9916) + ((l_g_LUT_6434.get(b_2_9918) - l_g_LUT_6434.get(a_2_9916)) * f_6770));;
                g_6779 = (l_g_LUT_6434.get((a_2_9916 + 1)) + ((l_g_LUT_6434.get((b_2_9918 + 1)) - l_g_LUT_6434.get((a_2_9916 + 1))) * f_6770));;
                n_6777 = (l_g_LUT_6434.get((a_2_9916 + 2)) + ((l_g_LUT_6434.get((b_2_9918 + 2)) - l_g_LUT_6434.get((a_2_9916 + 2))) * f_6770));;
                if wa_6781 {
                    if (ga_6783 > 0.01) {
                        l_6780 = (ga_6783 * (1.0 - (m::abs(((x_6772 as f64) - gx_6782)) / 20.0)));;
                        if (l_6780 > 0.0) {
                            r_6778 = (r_6778 + ((c0_6785 - r_6778) * l_6780));;
                            g_6779 = (g_6779 + ((c1_6786 - g_6779) * l_6780));;
                            n_6777 = (n_6777 + ((c2_6787 - n_6777) * l_6780));;
                        }
                    }
                } else {
                    if (gu_6784 > 0.01) {
                        l_3_9926 = m::sin((((((x_6772 as f64) + (off_6766 * 0.4)) / 15.0) + ((q_6765 as f64) / 7.0)) + (self.g_t_6389.get() * 2.1)));;
                        if (l_3_9926 > 0.45) {
                            l_4_9927 = ((l_3_9926 - 0.45) * gu_6784);;
                            r_6778 = (r_6778 + ((255.0 - r_6778) * l_4_9927));;
                            g_6779 = (g_6779 + ((255.0 - g_6779) * l_4_9927));;
                            n_6777 = (n_6777 + ((215.0 - n_6777) * l_4_9927));;
                        }
                    }
                }
                l_g_fb_5.set(p_6774, r_6778);;
                l_g_fb_5.set((p_6774 + 1), g_6779);;
                l_g_fb_5.set((p_6774 + 2), n_6777);;
            }
            x_6772 = x_6772 + 1;
        }
    }

    fn f_land_987(&self) {
        let mut q_6788: i64 = 0;
        q_6788 = 1;
        'l1: while (q_6788 <= 44) {
            self.f_row_986(q_6788, (((self.g_S_6388.r().d[2].get() * (q_6788 as f64)) / 34.0) - 64.0));
            q_6788 = q_6788 + 1;
        }
    }

    fn f_wrap_960_2(&self, v_6650: f64, n_6651: f64) -> f64 {
        return (((v_6650 % n_6651) + n_6651) % n_6651);
    }

    fn f_sx_989_0(&self, X_6804: f64, q_6805: i64) -> f64 {
        let mut L_6806: f64 = f64::NAN;
        let mut v_6807: f64 = f64::NAN;
        L_6806 = (((2600 * q_6805) as f64) / 34.0);
        v_6807 = (self.f_wrap_960_2((((((X_6804 - self.g_S_6388.r().d[2].get()) * (q_6805 as f64)) / 34.0) + 64.0) + 90.0), L_6806) - 90.0);
        return v_6807;
    }

    fn f_seaL_964_1(&self, q_6655: i64) -> f64 {
        return (((1345.0 + (60.0 * self.f_n1_949(((q_6655 as f64) / 5.5), 71))) + (26.0 * self.f_n1_949(((q_6655 as f64) / 1.9), 72))) - ((q_6655 as f64) * 1.4));
    }

    fn f_seaR_965_1(&self, q_6656: i64) -> f64 {
        return (((2030.0 - (70.0 * self.f_n1_949(((q_6656 as f64) / 6.5), 73))) - (26.0 * self.f_n1_949(((q_6656 as f64) / 2.1), 74))) + ((q_6656 as f64) * 1.2));
    }

    fn f_tl_961_1(&self, x_6652: i64) -> i64 {
        return i64f(m::round((self.g_HE_6417.get() + ((self.g_TA_6416.get() * ((x_6652 - 64) as f64)) / 64.0))));
    }

    fn f_caps_993(&self) {
        let mut a_6834: f64 = f64::NAN;
        let mut i_6835: i64 = 0;
        let mut q_6836: i64 = 0;
        let mut X_6837: f64 = f64::NAN;
        let mut x_6838: i64 = 0;
        let mut y_6839: i64 = 0;
        let mut u_6840: f64 = f64::NAN;
        let mut c_6841: Arr<f64> = <Arr<f64>>::u();
        let mut u_3_9944: f64 = f64::NAN;
        a_6834 = self.f_clamp_936_0(((self.g_WD_6401.get() - 0.45) * 1.7), 0.3, 1);
        if ((self.g_S_6388.r().d[2].get() < 1000.0) || (self.g_S_6388.r().d[2].get() > 2350.0)) {
            return;
        }
        c_6841 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6393.r().get(1), &self.g_SK_6393.r().get(2), 0.6), &self.f_mix_939(&self.f_mix_939(&self.f_A_955_0([255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * self.g_D_6385.get()) + 0.25)), &self.g_SK_6393.r().get(2), 0.2), self.f_sm_948(((a_6834 - 0.3) / 0.4)));;
        i_6835 = 0;;
        'l1: while (i_6835 < 150) {
            'c1: {
                q_6836 = (5 + i64f(m::floor((m::pow(self.f_hsh_938_1(((i_6835 as f64) * 3.3)), 0.8) * 30.0))));;
                X_6837 = (1420.0 + (self.f_hsh_938_1(((i_6835 as f64) * 7.9)) * 560.0));;
                x_6838 = i64f(m::round(self.f_sx_989_0(X_6837, q_6836)));;
                if ((((x_6838 < (-5)) || (x_6838 > 128)) || (X_6837 < (self.f_seaL_964_1(q_6836) + 30.0))) || (X_6837 > (self.f_seaR_965_1(q_6836) - 30.0))) {
                    break 'c1;
                }
                u_6840 = (((self.g_t_6389.get() * 0.33) + self.f_hsh_938_1(((i_6835 as f64) * 5.1))) % 1.0);;
                if (u_6840 > 0.7) {
                    break 'c1;
                }
                y_6839 = ((23 + q_6836) + self.f_tl_961_1(x_6838));;
                u_3_9944 = m::sin(((u_6840 / 0.7) * 3.141592653589793));;
                self.f_hl_943_0(x_6838, y_6839, 1.max(i64f(m::round((u_3_9944 * (1.4 + ((q_6836 as f64) / 5.0)))))), &c_6841, (a_6834 * 0.9));
                if (q_6836 > 14) {
                    self.f_hl_943_0((x_6838 - i64f(m::round(((u_3_9944 * (q_6836 as f64)) / 5.0)))), (y_6839 + 1), i64f(m::round(((u_3_9944 * (q_6836 as f64)) / 6.0))), &c_6841, (a_6834 * 0.4));
                }
            }
            i_6835 = i_6835 + 1;
        }
    }

    fn f_shades_1001(&self) {
        let l_g_TL_6415 = self.g_TL_6415.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6899: i64 = 0;
        let mut s_6900: R<S17> = <R<S17>>::u();
        let mut x0_6901: i64 = 0;
        let mut y_6902: i64 = 0;
        let mut x_6903: i64 = 0;
        let mut k_6904: i64 = 0;
        let mut p_6905: f64 = f64::NAN;
        let mut n_6906: i64 = 0;
        let mut a_6907: f64 = f64::NAN;
        let mut yy_6908: f64 = f64::NAN;
        a_6907 = ((0.4 * ((self.g_D_6385.get() + (self.g_U_6386.get() * 0.75)) + (self.g_N_6387.get() * 0.5))) * self.f_sm_948((self.g_S_6388.r().d[26].get() * 2.0)));
        if (a_6907 < 0.02) {
            return;
        }
        i_6899 = 0;;
        'l1: while (i_6899 < 6) {
            'c1: {
                s_6900 = self.g_ISL_6440.r().get(i_6899);;
                if ((self.g_S_6388.r().is_.r().get(i_6899) > ((128 + 24) as f64)) || ((self.g_S_6388.r().is_.r().get(i_6899) + s_6900.w_.get()) < -10.0)) {
                    break 'c1;
                }
                x0_6901 = i64f(m::round((self.g_S_6388.r().is_.r().get(i_6899) - ((if (i_6899 < 3) { 14 } else { 7 }) as f64))));;
                n_6906 = (if (i_6899 < 3) { 6 } else { 3 });;
                y_6902 = 0;;
                'l2: while (y_6902 < n_6906) {
                    k_6904 = i64f(m::round((((s_6900.w_.get() * 0.34) * m::pow(m::abs((((((y_6902 as f64) + 0.5) / (n_6906 as f64)) * 2.0) - 1.0)), 1.6)) + (4.0 * self.f_n1_949(((y_6902 as f64) * 1.7), (i_6899 + 3))))));;
                    x_6903 = k_6904;;
                    'l3: while ((x_6903 as f64) < (s_6900.w_.get() - (k_6904 as f64))) {
                        'c3: {
                            if (((x0_6901 + x_6903) < 0) || ((x0_6901 + x_6903) >= 128)) {
                                break 'c3;
                            }
                            yy_6908 = ((((23.0 + self.g_IO_6477.at(i_6899).b_.get()) + ((if (i_6899 < 3) { 5 } else { 4 }) as f64)) + (y_6902 as f64)) + (l_g_TL_6415.geti((x0_6901 + x_6903)) as f64));;
                            if (yy_6908 > 63.0) {
                                break 'c3;
                            }
                            p_6905 = ((((yy_6908 * 128.0) + (x0_6901 as f64)) + (x_6903 as f64)) * 3.0);;
                            { let t0 = p_6905; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) * (1.0 - a_6907)); l_g_fb_5.setf(t0, t2);  };
                            { let t3 = (p_6905 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) * (1.0 - (a_6907 * 0.85))); l_g_fb_5.setf(t3, t5);  };
                            { let t6 = (p_6905 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) * (1.0 - (a_6907 * 0.5))); l_g_fb_5.setf(t6, t8);  };
                        }
                        x_6903 = x_6903 + 1;
                    }
                    y_6902 = y_6902 + 1;
                }
            }
            i_6899 = i_6899 + 1;
        }
    }

    fn f_sx_989_1(&self, X_6804: f64, q_6805: f64) -> f64 {
        let mut L_6806: f64 = f64::NAN;
        let mut v_6807: f64 = f64::NAN;
        L_6806 = ((2600.0 * q_6805) / 34.0);
        v_6807 = (self.f_wrap_960_2((((((X_6804 - self.g_S_6388.r().d[2].get()) * q_6805) / 34.0) + 64.0) + 90.0), L_6806) - 90.0);
        return v_6807;
    }

    fn f_blit_988(&self, s_6789: &R<S15>, x0_6790: i64, y0_6791: f64, lev_6792: i64) {
        let l_g_LUT_6434 = self.g_LUT_6434.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6793: i64 = 0;
        let mut y_6794: f64 = f64::NAN;
        let mut p_6795: f64 = f64::NAN;
        let mut k_6796: i64 = 0;
        let mut d_6797: Ta<u8> = <Ta<u8>>::u();
        let mut w_6798: f64 = f64::NAN;
        let mut lo_6799: i64 = 0;
        let mut xa_6800: i64 = 0;
        let mut xb_6801: f64 = f64::NAN;
        let mut ya_6802: f64 = f64::NAN;
        let mut yb_6803: f64 = f64::NAN;
        let mut k_2_9930: i64 = 0;
        d_6797 = s_6789.d_.get();
        w_6798 = s_6789.w_.get();
        lo_6799 = ((lev_6792 * 39) * 3);
        xa_6800 = 0.max((-x0_6790));
        xb_6801 = m::min(w_6798, ((128 - x0_6790) as f64));
        ya_6802 = m::max(0.0, (-y0_6791));
        yb_6803 = m::min(s_6789.h_.get(), (64.0 - y0_6791));
        y_6794 = ya_6802;;
        'l1: while (y_6794 < yb_6803) {
            x_6793 = xa_6800;; p_6795 = (((((y0_6791 + y_6794) * 128.0) + (x0_6790 as f64)) + (xa_6800 as f64)) * 3.0);;
            'l2: while ((x_6793 as f64) < xb_6801) {
                if ({ let a_ = d_6797.getif(((y_6794 * w_6798) + (x_6793 as f64))); k_6796 = a_; a_ } != 0) {
                    k_2_9930 = (lo_6799 + (k_6796 * 3));;
                    l_g_fb_5.setf(p_6795, l_g_LUT_6434.get(k_2_9930));;
                    l_g_fb_5.setf((p_6795 + 1.0), l_g_LUT_6434.get((k_2_9930 + 1)));;
                    l_g_fb_5.setf((p_6795 + 2.0), l_g_LUT_6434.get((k_2_9930 + 2)));;
                }
                x_6793 = x_6793 + 1; p_6795 = (p_6795 + 3.0);;
            }
            y_6794 = y_6794 + 1.0;
        }
    }

    fn f_glow_947_3(&self, cx_6589: i64, cy_6590: f64, r_6591: i64, col_6592: [f64; 3], a_6593: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6594: i64 = 0;
        let mut j_6595: i64 = 0;
        let mut d_6596: i64 = 0;
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut p_6599: i64 = 0;
        let mut r2_6600: i64 = 0;
        let mut cx_2_9854: i64 = 0;
        let mut cy_2_9855: i64 = 0;
        let mut col_2_9856: [f64; 3] = <[f64; 3]>::u();
        let mut d_2_9860: f64 = f64::NAN;
        if (a_6593 < 0.02) {
            return;
        }
        col_2_9856 = self.f_C_1_1(col_6592);;
        cx_2_9854 = cx_6589;;
        cy_2_9855 = i64f(m::round(cy_6590));;
        r2_6600 = (r_6591 * r_6591);
        j_6595 = (-r_6591);;
        'l1: while (j_6595 <= r_6591) {
            'c1: {
                y_6598 = (cy_2_9855 + j_6595);;
                if ((y_6598 < 0) || (y_6598 >= 64)) {
                    break 'c1;
                }
                i_6594 = (-r_6591);;
                'l2: while (i_6594 <= r_6591) {
                    'c2: {
                        x_6597 = (cx_2_9854 + i_6594);;
                        d_6596 = ((i_6594 * i_6594) + (j_6595 * j_6595));;
                        if (((d_6596 > r2_6600) || (x_6597 < 0)) || (x_6597 >= 128)) {
                            break 'c2;
                        }
                        d_2_9860 = (a_6593 * (1.0 - (m::sqrt((d_6596 as f64)) / (r_6591 as f64))));;
                        p_6599 = (((y_6598 * 128) + x_6597) * 3);;
                        l_g_fb_5.set(p_6599, m::min(255.0, ((l_g_fb_5.geti(p_6599) as f64) + (col_2_9856[0] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 1)) as f64) + (col_2_9856[1] * d_2_9860))));;
                        l_g_fb_5.set((p_6599 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6599 + 2)) as f64) + (col_2_9856[2] * d_2_9860))));;
                    }
                    i_6594 = i_6594 + 1;
                }
            }
            j_6595 = j_6595 + 1;
        }
    }

    fn f_rect_941_3(&self, x_6537: i64, y_6538: f64, w_6539: i64, h_6540: i64, c_6541: [f64; 3], a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541;
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541[0];
        g_6551 = c_6541[1];
        b_6552 = c_6541[2];
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_1(&self, x_6563: i64, y_6564: f64, h_6565: i64, c_6566: [f64; 3], a_6567: f64) {
        self.f_rect_941_3(x_6563, y_6564, 1, h_6565, c_6566, a_6567);
    }

    fn f_lightH_991(&self, x_6815: i64, y_6816: f64) {
        let mut a_6817: f64 = f64::NAN;
        let mut u_6818: f64 = f64::NAN;
        let mut s_6819: f64 = f64::NAN;
        let mut L_6820: i64 = 0;
        let mut j_6821: i64 = 0;
        let mut w_6822: i64 = 0;
        a_6817 = self.g_NLIT_6404.get();
        if (a_6817 < 0.1) {
            return;
        }
        u_6818 = (self.g_t_6389.get() * 0.7);;
        s_6819 = m::cos(u_6818);;
        self.f_glow_947_3((x_6815 - 1), (y_6816 + 1.0), (4 + i64f(m::round((3.0 * m::max(0.0, m::sin(u_6818)))))), [255.0, 232.0, 160.0], (a_6817 * (0.35 + (0.45 * m::max(0.0, m::sin(u_6818))))));
        L_6820 = i64f(m::round((m::abs(s_6819) * 46.0)));;
        j_6821 = 2;;
        'l1: while (j_6821 < L_6820) {
            w_6822 = i64f(m::round(((j_6821 as f64) / 9.0)));;
            self.f_vl_944_1(((x_6815 - 1) + (if (s_6819 > 0.0) { j_6821 } else { (-j_6821) })), ((y_6816 - (w_6822 as f64)) + 1.0), ((w_6822 * 2) + 1), [255.0, 240.0, 184.0], ((a_6817 * 0.34) * (1.0 - ((j_6821 as f64) / 48.0))));
            j_6821 = j_6821 + 1;
        }
    }

    fn f_hl_943_1(&self, x_6558: i64, y_6559: f64, w_6560: i64, c_6561: [f64; 3], a_6562: f64) {
        self.f_rect_941_3(x_6558, y_6559, w_6560, 1, c_6561, a_6562);
    }

    fn f_A_955_2(&self, col_6635: [f64; 3]) -> [f64; 3] {
        let mut col_2_9875: [f64; 3] = <[f64; 3]>::u();
        col_2_9875 = self.f_C_1_1(col_6635);;
        return [((col_2_9875[0] * self.g_AMB_6394.r().get(0)) / 255.0), ((col_2_9875[1] * self.g_AMB_6394.r().get(1)) / 255.0), ((col_2_9875[2] * self.g_AMB_6394.r().get(2)) / 255.0)];
    }

    fn f_rect_941_4(&self, x_6537: i64, y_6538: f64, w_6539: f64, h_6540: i64, c_6541: [f64; 3], a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541;
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (i64f(m::ceil(w_6539)) as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541[0];
        g_6551 = c_6541[1];
        b_6552 = c_6541[2];
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_2(&self, x_6558: i64, y_6559: f64, w_6560: f64, c_6561: [f64; 3], a_6562: f64) {
        self.f_rect_941_4(x_6558, y_6559, w_6560, 1, c_6561, a_6562);
    }

    fn f_px_942_1(&self, x_6553: i64, y_6554: f64, c_6555: [f64; 3], a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555;
        let mut p_6557: i64 = 0;
        let mut x_2_9846: i64 = 0;
        let mut y_2_9847: i64 = 0;
        x_2_9846 = x_6553;;
        y_2_9847 = i64f(m::floor(y_6554));;
        if (((((x_2_9846 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9846 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9847 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9847 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6557 = (((y_2_9847 * 128) + x_2_9846) * 3);
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            l_g_fb_5.set(p_6557, c_6555[0]);;
            l_g_fb_5.set((p_6557 + 1), c_6555[1]);;
            l_g_fb_5.set((p_6557 + 2), c_6555[2]);;
        } else {
            if (a_6556 > 0.0) {
                { let t0 = p_6557; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6555[0] - (l_g_fb_5.geti(p_6557) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6557 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6555[1] - (l_g_fb_5.geti((p_6557 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6557 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6555[2] - (l_g_fb_5.geti((p_6557 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_5(&self, x_6537: f64, y_6538: f64, w_6539: f64, h_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (i64f(m::floor(x_6537)) as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (i64f(m::ceil(w_6539)) as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_3(&self, x_6558: f64, y_6559: f64, w_6560: f64, c_6561: &Arr<f64>, a_6562: f64) {
        self.f_rect_941_5(x_6558, y_6559, w_6560, 1, &c_6561, a_6562);
    }

    fn f_boat_992(&self, e_6823: [f64; 3], n_6824: i64) {
        let l_g_QH_6438 = self.g_QH_6438.sl();
        let l_g_LUT_6434 = self.g_LUT_6434.sl();
        let mut x_6825: f64 = f64::NAN;
        let mut y_6826: f64 = f64::NAN;
        let mut k_6827: f64 = f64::NAN;
        let mut i_6828: i64 = 0;
        let mut z_6829: f64 = f64::NAN;
        let mut lo_6830: i64 = 0;
        let mut c_6831: [f64; 3] = <[f64; 3]>::u();
        let mut h_6832: [f64; 3] = <[f64; 3]>::u();
        let mut away_6833: i64 = 0;
        let mut x_2_9938: i64 = 0;
        let mut k_2_9939: f64 = f64::NAN;
        x_6825 = self.f_sx_989_1((e_6823[0] + (9.0 * m::sin(((self.g_t_6389.get() * 0.02) + (n_6824 as f64))))), e_6823[1]);
        z_6829 = e_6823[2];
        lo_6830 = ((l_g_QH_6438.getif(e_6823[1]) * 39) * 3);
        away_6833 = (if (self.g_w1_6391.r().d[0].get() > 0.5) { 1 } else { 0 });
        if ((x_6825 < -8.0) || (x_6825 > ((128 + 8) as f64))) {
            return;
        }
        x_2_9938 = i64f(m::round(x_6825));;
        y_6826 = ((23.0 + e_6823[1]) + (self.f_tl_961_1(x_2_9938) as f64));;
        k_6827 = ((lo_6830 as f64) + (self.g_K_6429.sn_.get() * 3.0));;
        c_6831 = [l_g_LUT_6434.getf(k_6827), l_g_LUT_6434.getf((k_6827 + 1.0)), l_g_LUT_6434.getf((k_6827 + 2.0))];;
        k_2_9939 = ((lo_6830 as f64) + (self.g_K_6429.sd_.get() * 3.0));;
        h_6832 = [l_g_LUT_6434.getf(k_2_9939), l_g_LUT_6434.getf((k_2_9939 + 1.0)), l_g_LUT_6434.getf((k_2_9939 + 2.0))];;
        i_6828 = 0;;
        'l1: while ((i_6828 as f64) < z_6829) {
            if !(away_6833 != 0) {
                self.f_hl_943_1((x_2_9938 + 1), ((y_6826 - 1.0) - (i_6828 as f64)), 1.max(i64f(m::round(((z_6829 - (i_6828 as f64)) * 0.8)))), c_6831, f64::NAN);
                if ((i_6828 as f64) < (z_6829 - 1.0)) {
                    self.f_hl_943_1((x_2_9938 - 1.max((i32f((z_6829 - (i_6828 as f64))) >> (1 & 31)))), ((y_6826 - 1.0) - (i_6828 as f64)), 1.max((i32f((z_6829 - (i_6828 as f64))) >> (1 & 31))), h_6832, f64::NAN);
                }
            }
            i_6828 = i_6828 + 1;
        }
        self.f_hl_943_2((x_2_9938 - (i32f(z_6829) >> (1 & 31))), y_6826, (z_6829 + 1.0), self.f_A_955_2([200.0, 88.0, 104.0]), f64::NAN);
        if (self.g_N_6387.get() > 0.5) {
            self.f_px_942_1(x_2_9938, (y_6826 - 1.0), [255.0, 208.0, 112.0], f64::NAN);
        }
        self.f_hl_943_3((((x_2_9938 as f64) - z_6829) - 3.0), (y_6826 + 1.0), (z_6829 + 2.0), &self.g_SK_6393.r().get(2), 0.35);
    }

    fn f_things_990(&self, q0_6808: f64, q1_6809: f64) {
        let l_g_QH_6438 = self.g_QH_6438.sl();
        let mut i_6810: i64 = 0;
        let mut e_6811: R<S14> = <R<S14>>::u();
        let mut x_6812: i64 = 0;
        let mut y_6813: f64 = f64::NAN;
        let mut i_2_9932: i64 = 0;
        let mut e_3_9934: [f64; 3] = <[f64; 3]>::u();
        i_6810 = 0;;
        'l1: while (i_6810 < self.g_SP_6437.r().len()) {
            'c1: {
                e_6811 = self.g_SP_6437.r().get(i_6810);;
                if ((e_6811.q_.get() < q0_6808) || (e_6811.q_.get() >= q1_6809)) {
                    break 'c1;
                }
                x_6812 = i64f(m::round(self.f_sx_989_1(e_6811.X_.get(), e_6811.q_.get())));;
                if (((x_6812 - (i32f(e_6811.s_.r().w_.get()) >> (1 & 31))) > 128) || (((x_6812 + (i32f(e_6811.s_.r().w_.get()) >> (1 & 31))) + 1) < 0)) {
                    break 'c1;
                }
                y_6813 = ((((23.0 + e_6811.q_.get()) + (self.f_tl_961_1(x_6812) as f64)) + 1.0) - e_6811.s_.r().h_.get());;
                self.f_blit_988(&e_6811.s_.get(), (x_6812 - (i32f(e_6811.s_.r().w_.get()) >> (1 & 31))), y_6813, i64f(m::round(((l_g_QH_6438.getif(e_6811.q_.get()) as f64) * 0.85))));
                if (e_6811.X_.get() == 1330.0) {
                    self.f_lightH_991((x_6812 + 4), y_6813);
                } else {
                    if ((self.g_NLIT_6404.get() > 0.3) && ((e_6811.s_.r().lit_.get()).is_nan())) {
                        e_6811.s_.r().lit_.set(0.0);;
                    }
                }
                if (((self.g_N_6387.get() + self.g_U_6386.get()) > 0.4) && ((e_6811.X_.get() == 470.0) || (e_6811.s_.r().h_.get() == 11.0))) {
                    self.f_glow_947_3(x_6812, ((y_6813 + e_6811.s_.r().h_.get()) - 4.0), 13.min((i32f(e_6811.s_.r().w_.get()) >> (1 & 31))), [255.0, 156.0, 72.0], ((0.24 * self.g_NLIT_6404.get()) * (1.0 - self.g_HZ_6397.get())));
                }
            }
            i_6810 = i_6810 + 1;
        }
        i_2_9932 = 0;;
        'l2: while (i_2_9932 < self.g_BO_6469.len()) {
            e_3_9934 = self.g_BO_6469.get(i_2_9932);;
            if ((e_3_9934[1] >= q0_6808) && (e_3_9934[1] < q1_6809)) {
                self.f_boat_992(e_3_9934, i_2_9932);
            }
            i_2_9932 = i_2_9932 + 1;
        }
    }

    fn f_wrap_960_3(&self, v_6650: i64, n_6651: i64) -> f64 {
        return ((((v_6650 as f64) % (n_6651 as f64)) + (n_6651 as f64)) % (n_6651 as f64));
    }

    fn f_rect_941_6(&self, x_6537: i64, y_6538: f64, w_6539: i64, h_6540: f64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (i64f(m::ceil(h_6540)) as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_2(&self, x_6563: i64, y_6564: f64, h_6565: f64, c_6566: &Arr<f64>, a_6567: f64) {
        self.f_rect_941_6(x_6563, y_6564, 1, h_6565, &c_6566, a_6567);
    }

    fn f_rect_941_7(&self, x_6537: i64, y_6538: f64, w_6539: i64, h_6540: f64, c_6541: [f64; 3], a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541;
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (i64f(m::ceil(h_6540)) as f64));
        r_6550 = c_6541[0];
        g_6551 = c_6541[1];
        b_6552 = c_6541[2];
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_3(&self, x_6563: i64, y_6564: f64, h_6565: f64, c_6566: [f64; 3], a_6567: f64) {
        self.f_rect_941_7(x_6563, y_6564, 1, h_6565, c_6566, a_6567);
    }

    fn f_bank_996(&self, j_6855: i64) {
        let l_g_TL_6415 = self.g_TL_6415.sl();
        let mut s_6856: R<S23> = <R<S23>>::u();
        let mut a_6857: f64 = f64::NAN;
        let mut b_6858: f64 = f64::NAN;
        let mut T_6859: Ta<i8> = <Ta<i8>>::u();
        let mut x_6860: i64 = 0;
        let mut y_6861: f64 = f64::NAN;
        let mut y0_6862: f64 = f64::NAN;
        let mut y1_6863: f64 = f64::NAN;
        let mut h_6864: i64 = 0;
        let mut u_6865: f64 = f64::NAN;
        let mut o_6866: i64 = 0;
        let mut q_6867: f64 = f64::NAN;
        let mut k_6868: f64 = f64::NAN;
        let mut z_6869: f64 = f64::NAN;
        let mut c1_6870: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6871: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6872: Arr<f64> = <Arr<f64>>::u();
        let mut c4_6873: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6874: f64 = f64::NAN;
        let mut gl_6875: f64 = f64::NAN;
        let mut o_2_9958: f64 = f64::NAN;
        let mut z_2_9964: f64 = f64::NAN;
        s_6856 = self.g_S_6388.r().fb_.r().get(j_6855);
        a_6857 = s_6856.a_.get();
        b_6858 = s_6856.b_.get();
        T_6859 = self.g_FLR_6439.r().get(j_6855);
        o_6866 = i64f(m::floor(s_6856.o_.get()));
        q_6867 = vg(&self.g_FQ_6472, j_6855);
        hz_6874 = vg(&([0.62, 0.36, 0.16, 0.05, 0.0]), j_6855);
        if ((a_6857 > ((128 + 4) as f64)) || (b_6858 < -4.0)) {
            return;
        }
        o_2_9958 = self.f_wrap_960_3(o_6866, 420);;
        c1_6870 = self.f_mix_939(&self.g_CT_6474.r().get(1), &self.g_HZC_6398.get(), hz_6874);;
        c2_6871 = self.f_mix_939(&self.g_CT_6474.r().get(2), &self.g_HZC_6398.get(), hz_6874);;
        c3_6872 = self.f_mix_939(&self.g_CT_6474.r().get(3), &self.g_HZC_6398.get(), hz_6874);;
        c4_6873 = self.f_mix_939(&self.g_CT_6474.r().get(4), &self.g_HZC_6398.get(), hz_6874);;
        y1_6863 = ((23.0 + vg(&self.g_FQ_6472, (j_6855 + 1))) + 3.0);;
        x_6860 = 0.max(i64f(m::floor(a_6857)));;
        'l1: while ((x_6860 < 128) && ((x_6860 as f64) < b_6858)) {
            'c1: {
                u_6865 = ((x_6860 as f64) + o_2_9958);;
                if (u_6865 >= 420.0) {
                    u_6865 = (u_6865 - 420.0);;
                }
                h_6864 = T_6859.getif(u_6865);;
                k_6868 = m::min((((x_6860 as f64) - a_6857) / ((26 + (j_6855 * 5)) as f64)), ((b_6858 - (x_6860 as f64)) / ((26 + (j_6855 * 5)) as f64)));;
                if (k_6868 < 1.0) {
                    h_6864 = i64f(m::round(((((h_6864 as f64) * k_6868) - ((1.0 - k_6868) * ((q_6867 * 0.32) + 5.0))) + (1.4 * self.f_n1_949((u_6865 / 2.0), 5)))));;
                }
                y0_6862 = ((((23.0 + q_6867) - (h_6864 as f64)) + (l_g_TL_6415.geti(x_6860) as f64)) - (i64f(m::round((self.g_S_6388.r().d[20].get() * (0.6 + ((j_6855 as f64) * 0.25))))) as f64));;
                y_6861 = (y1_6863 + (l_g_TL_6415.geti(x_6860) as f64));;
                if (k_6868 < 0.6) {
                    y_6861 = m::min(y_6861, ((y0_6862 + (i64f(m::round((k_6868 * 24.0))) as f64)) + ((if ((u_6865 % 5.0) == 0.0) { 1 } else { 0 }) as f64)));;
                }
                if (y_6861 <= y0_6862) {
                    break 'c1;
                }
                self.f_vl_944_2(x_6860, y0_6862, (y_6861 - y0_6862), &c4_6873, f64::NAN);
                z_6869 = m::min((y_6861 - y0_6862), (((5 + j_6855) + i64f(m::round((4.0 * self.f_n1_949((u_6865 / 13.0), (j_6855 + 9)))))) as f64));;
                self.f_vl_944_2(x_6860, y0_6862, z_6869, &c3_6872, f64::NAN);
                z_2_9964 = m::min((y_6861 - y0_6862), (((2 + (i32i(j_6855) >> (1 & 31))) + i64f(m::round(((2.0 + ((j_6855 as f64) * 0.6)) * self.f_n1_949((u_6865 / 8.0), (j_6855 + 19)))))) as f64));;
                self.f_vl_944_2(x_6860, y0_6862, z_2_9964, &c2_6871, f64::NAN);
                self.f_vl_944_2(x_6860, y0_6862, m::min((y_6861 - y0_6862), ((if (j_6855 > 3) { 3 } else { (if (j_6855 > 0) { 2 } else { 1 }) }) as f64)), &c1_6870, f64::NAN);
                if (((self.g_N_6387.get() * self.g_MOON_6400.get()) > 0.1) || ((self.g_U_6386.get() * self.g_SUN_6399.get()) > 0.1)) {
                    gl_6875 = ((1.0 - (m::abs(((x_6860 as f64) - self.g_GX_6411.get())) / 26.0)) * ((self.g_N_6387.get() * self.g_MOON_6400.get()) + (self.g_U_6386.get() * self.g_SUN_6399.get())));;
                    if (gl_6875 > 0.0) {
                        self.f_vl_944_3(x_6860, y0_6862, m::min((y_6861 - y0_6862), 3.0), self.g_GC_6463.get(), (gl_6875 * 0.7));
                    }
                }
            }
            x_6860 = x_6860 + 1;
        }
    }

    fn f_rainbow_1006(&self) {
        let mut a_6943: f64 = f64::NAN;
        let mut cols_6944: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6945: i64 = 0;
        let mut i_6946: i64 = 0;
        let mut r_6947: i64 = 0;
        let mut d_6948: i64 = 0;
        let mut y_6949: i64 = 0;
        a_6943 = (self.g_S_6388.r().d[5].get() * self.g_D_6385.get());
        cols_6944 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);
        if (a_6943 < 0.02) {
            return;
        }
        x_6945 = 0;;
        'l1: while (x_6945 < 84) {
            i_6946 = 0;;
            'l2: while (i_6946 < 6) {
                'c2: {
                    r_6947 = (45 - i_6946);;
                    d_6948 = ((r_6947 * r_6947) - ((x_6945 - 36) * (x_6945 - 36)));;
                    if (d_6948 < 0) {
                        break 'c2;
                    }
                    y_6949 = i64f(m::round((62.0 - m::sqrt((d_6948 as f64)))));;
                    if (y_6949 < 54) {
                        self.f_px_942_0(x_6945, y_6949, cols_6944.get(i_6946), ((a_6943 * 0.5) * self.f_clamp_936_2((((54 - y_6949) as f64) / 12.0), 0, 1)));
                    }
                }
                i_6946 = i_6946 + 1;
            }
            x_6945 = x_6945 + 1;
        }
    }

    fn f_island_999(&self, i_6885: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut s_6886: R<S17> = <R<S17>>::u();
        let mut x0_6887: i64 = 0;
        let mut q_6888: f64 = f64::NAN;
        let mut y0_6889: f64 = f64::NAN;
        let mut x_6890: i64 = 0;
        let mut y_6891: i64 = 0;
        let mut k_6892: i64 = 0;
        let mut c_6893: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6894: f64 = f64::NAN;
        let mut T_6895: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut d_6896: Ta<u8> = <Ta<u8>>::u();
        let mut p_6897: f64 = f64::NAN;
        s_6886 = self.g_ISL_6440.r().getf(i_6885);
        x0_6887 = i64f(m::round(self.g_S_6388.r().is_.r().getf(i_6885)));
        q_6888 = self.g_IO_6477.atf(i_6885).b_.get();
        hz_6894 = (if (i_6885 > 2.0) { 0.2 } else { 0.0 });
        d_6896 = s_6886.d_.get();
        if ((x0_6887 > 128) || (((x0_6887 as f64) + s_6886.w_.get()) < 0.0)) {
            return;
        }
        T_6895 = Arr::of([0.0, 1.0, 2.0, 3.0, 4.0, 5.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_6898: f64 = b0_;         return (if tr(m_6898) { self.f_mix_939(&self.g_CT_6474.r().getf(m_6898), &self.g_HZC_6398.get(), hz_6894) } else { <Arr<f64>>::u() });
 });;
        y0_6889 = (((23.0 + q_6888) - s_6886.h_.get()) + (self.f_tl_961_0(((x0_6887 as f64) + (s_6886.w_.get() / 2.0))) as f64));;
        y_6891 = 0;;
        'l1: while ((y_6891 as f64) < s_6886.h_.get()) {
            x_6890 = 0;;
            'l2: while ((x_6890 as f64) < s_6886.w_.get()) {
                'c2: {
                    if ({ let a_ = d_6896.getif((((y_6891 as f64) * s_6886.w_.get()) + (x_6890 as f64))); k_6892 = a_; a_ } != 0) {
                        if ((((x0_6887 + x_6890) < 0) || ((x0_6887 + x_6890) >= 128)) || ((y0_6889 + (y_6891 as f64)) > 63.0)) {
                            break 'c2;
                        }
                        c_6893 = T_6895.get(k_6892);;
                        p_6897 = (((((y0_6889 + (y_6891 as f64)) * 128.0) + (x0_6887 as f64)) + (x_6890 as f64)) * 3.0);;
                        l_g_fb_5.setf(p_6897, c_6893.get(0));;
                        l_g_fb_5.setf((p_6897 + 1.0), c_6893.get(1));;
                        l_g_fb_5.setf((p_6897 + 2.0), c_6893.get(2));;
                    }
                }
                x_6890 = x_6890 + 1;
            }
            y_6891 = y_6891 + 1;
        }
    }

    fn f_rect_941_8(&self, x_6537: i64, y_6538: f64, w_6539: i64, h_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (x_6537 as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_4(&self, x_6563: i64, y_6564: f64, h_6565: i64, c_6566: &Arr<f64>, a_6567: f64) {
        self.f_rect_941_8(x_6563, y_6564, 1, h_6565, &c_6566, a_6567);
    }

    fn f_rags_1015(&self) {
        let mut a_7005: f64 = f64::NAN;
        let mut i_7006: i64 = 0;
        let mut x_7007: i64 = 0;
        let mut y_7008: f64 = f64::NAN;
        let mut w_7009: f64 = f64::NAN;
        let mut b_7010: i64 = 0;
        let mut h_7011: i64 = 0;
        let mut c_7012: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7013: Arr<f64> = <Arr<f64>>::u();
        let mut z_7014: f64 = f64::NAN;
        let mut z_3_10034: f64 = f64::NAN;
        a_7005 = m::max((self.g_w1_6391.r().d[6].get() * 0.9), self.g_w1_6391.r().d[0].get());
        if (a_7005 < 0.05) {
            return;
        }
        c_7012 = self.f_mix_939(&self.f_mix_939(&self.g_CT_6474.r().get(1), &self.g_SK_6393.r().get(0), (self.g_w1_6391.r().d[0].get() * 0.62)), &self.g_SK_6393.r().get(2), 0.12);;
        c2_7013 = self.f_mix_939(&c_7012, &self.g_SK_6393.r().get(0), 0.28);;
        i_7006 = 0;;
        'l1: while (i_7006 < 4) {
            'c1: {
                if (self.f_hsh_938_1((((i_7006 as f64) * 3.7) + 1.0)) > a_7005) {
                    break 'c1;
                }
                w_7009 = (34.0 + (self.f_hsh_938_1(((i_7006 as f64) * 2.9)) * 30.0));;
                x_7007 = i64f(m::round((150.0 - (((self.g_t_6389.get() * (26.0 + (9.0 * self.f_hsh_938_0(i_7006)))) + ((i_7006 * 71) as f64)) % 290.0))));;
                y_7008 = (vg(&([27.0, 40.0, 19.0, 34.0]), i_7006) + (self.f_tl_961_1(64) as f64));;
                b_7010 = 0;;
                'l2: while ((b_7010 as f64) < w_7009) {
                    'c2: {
                        if (((x_7007 + b_7010) < 0) || ((x_7007 + b_7010) >= 128)) {
                            break 'c2;
                        }
                        z_7014 = m::pow(m::sin(((((b_7010 as f64) + 0.5) / w_7009) * 3.141592653589793)), 0.7);;
                        h_7011 = i64f(m::round(((z_7014 * (1.2 + (3.4 * self.f_n1_949(((b_7010 as f64) / 7.0), (i_7006 + 3))))) + (0.7 * self.f_n1_949(((b_7010 as f64) / 2.0), i_7006)))));;
                        if (h_7011 < 1) {
                            break 'c2;
                        }
                        z_3_10034 = (y_7008 - (i64f(m::round((((h_7011 as f64) * 0.6) + (2.0 * self.f_n1_949(((b_7010 as f64) / 11.0), (i_7006 + 8)))))) as f64));;
                        self.f_vl_944_4((x_7007 + b_7010), z_3_10034, h_7011, &c_7012, 0.86);
                        if (h_7011 > 2) {
                            self.f_vl_944_4((x_7007 + b_7010), ((z_3_10034 + (h_7011 as f64)) - 1.0), 1, &c2_7013, 0.86);
                        }
                    }
                    b_7010 = b_7010 + 1;
                }
            }
            i_7006 = i_7006 + 1;
        }
    }

    fn f_lit_1009(&self, h_6970: [f64; 3]) -> Arr<f64> {
        let mut h_2_10015: [f64; 3] = <[f64; 3]>::u();
        h_2_10015 = self.f_C_1_0(h_6970);;
        return Arr::<f64>::of(vec![((h_2_10015[0] * self.g_DAMB_6395.r().get(0)) / 255.0), ((h_2_10015[1] * self.g_DAMB_6395.r().get(1)) / 255.0), ((h_2_10015[2] * self.g_DAMB_6395.r().get(2)) / 255.0)]);
    }

    fn f_A_955_3(&self, col_6635: [f64; 3]) -> Arr<f64> {
        let mut col_2_9875: [f64; 3] = <[f64; 3]>::u();
        col_2_9875 = self.f_C_1_0(col_6635);;
        return Arr::<f64>::of(vec![((col_2_9875[0] * self.g_AMB_6394.r().get(0)) / 255.0), ((col_2_9875[1] * self.g_AMB_6394.r().get(1)) / 255.0), ((col_2_9875[2] * self.g_AMB_6394.r().get(2)) / 255.0)]);
    }

    fn f_Z_1008(&self, col_6969: [f64; 3], fz_6953: f64) -> Arr<f64> {
        return (if (fz_6953 > 0.01) { self.f_mix_939(&self.f_A_955_3(col_6969), &self.g_HZC_6398.get(), fz_6953) } else { self.f_A_955_0(col_6969) });
    }

    fn f_px_942_2(&self, x_6553: i64, y_6554: i64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut p_6557: i64 = 0;
        let mut x_2_9846: i64 = 0;
        let mut y_2_9847: i64 = 0;
        x_2_9846 = x_6553;;
        y_2_9847 = y_6554;;
        if (((((x_2_9846 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9846 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9847 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9847 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6557 = (((y_2_9847 * 128) + x_2_9846) * 3);
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            l_g_fb_5.set(p_6557, c_6555.get(0));;
            l_g_fb_5.set((p_6557 + 1), c_6555.get(1));;
            l_g_fb_5.set((p_6557 + 2), c_6555.get(2));;
        } else {
            if (a_6556 > 0.0) {
                { let t0 = p_6557; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6555.get(0) - (l_g_fb_5.geti(p_6557) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6557 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6555.get(1) - (l_g_fb_5.geti((p_6557 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6557 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6555.get(2) - (l_g_fb_5.geti((p_6557 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_vl_944_5(&self, x_6563: i64, y_6564: i64, h_6565: i64, c_6566: [f64; 3], a_6567: f64) {
        self.f_rect_941_2(x_6563, y_6564, 1, h_6565, c_6566, a_6567);
    }

    fn f_other_1007(&self) {
        let mut e_6950: R<S22> = <R<S22>>::u();
        let mut x0_6951: i64 = 0;
        let mut y0_6952: i64 = 0;
        let mut fz_6953: f64 = f64::NAN;
        let mut x_6954: i64 = 0;
        let mut y_6955: i64 = 0;
        let mut h_6956: i64 = 0;
        let mut q_6957: f64 = f64::NAN;
        let mut c_6958: f64 = f64::NAN;
        let mut K1_6960: Arr<f64> = <Arr<f64>>::u();
        let mut K2_6961: Arr<f64> = <Arr<f64>>::u();
        let mut K3_6962: Arr<f64> = <Arr<f64>>::u();
        let mut fn_6963: Arr<f64> = <Arr<f64>>::u();
        let mut f2_6964: Arr<f64> = <Arr<f64>>::u();
        let mut bl_6965: f64 = f64::NAN;
        let mut rim_6966: Arr<f64> = <Arr<f64>>::u();
        let mut u_6968: f64 = f64::NAN;
        let mut rim_2_10010: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10011: i64 = 0;
        let mut q_3_10013: f64 = f64::NAN;
        e_6950 = self.g_S_6388.r().o_.get();
        x0_6951 = i64f(m::round(e_6950.x_.get()));
        y0_6952 = i64f(m::round(((e_6950.y_.get() + (m::sin((self.g_t_6389.get() * 0.5)) * (0.8 + self.g_WD_6401.get()))) + ((self.f_tl_961_1(x0_6951) as f64) * 0.6))));
        fz_6953 = self.f_clamp_936_1((((self.g_w1_6391.r().d[3].get() * (0.34 + (0.4 * self.f_sm_948((0.5 + (0.9 * m::sin(((self.g_t_6389.get() * 0.19) + 2.4)))))))) + (self.g_pr_6392.r().d[0].get() * 0.25)) + (self.g_pr_6392.r().d[1].get() * 0.15)), 0.0, 0.94);
        if ((x0_6951 < (-28)) || (x0_6951 > (128 + 28))) {
            return;
        }
        K1_6960 = self.f_mix_939(&self.f_lit_1009([255.0, 244.0, 220.0]), &self.g_HZC_6398.get(), fz_6953);;
        K2_6961 = self.f_Z_1008([255.0, 164.0, 104.0], fz_6953);;
        K3_6962 = self.f_Z_1008([224.0, 108.0, 96.0], fz_6953);;
        fn_6963 = self.f_Z_1008([72.0, 160.0, 180.0], fz_6953);;
        f2_6964 = self.f_Z_1008([52.0, 124.0, 152.0], fz_6953);;
        if (self.g_U_6386.get() > 0.2) {
            c_6958 = (((0.5 * self.g_U_6386.get()) * self.g_SUN_6399.get()) * (1.0 - fz_6953));;
            K3_6962 = self.f_mix_939(&K3_6962, &Arr::of(vec![255.0, 176.0, 112.0]), c_6958);;
            K2_6961 = self.f_mix_939(&K2_6961, &Arr::of(vec![255.0, 184.0, 104.0]), (c_6958 * 0.6));;
            K1_6960 = self.f_mix_939(&K1_6960, &Arr::of(vec![255.0, 216.0, 168.0]), (c_6958 * 0.9));;
        }
        rim_6966 = self.f_mix_939(&self.f_mix_939(&K1_6960, &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 + (0.4 * self.g_D_6385.get()))), &(if (self.g_N_6387.get() > 0.5) { Arr::of(vec![200.0, 220.0, 255.0]) } else { Arr::of(vec![255.0, 244.0, 200.0]) }), (((0.6 * self.g_U_6386.get()) + (0.55 * self.g_N_6387.get())) * (0.35 + (0.65 * m::max(self.g_SUN_6399.get(), self.g_MOON_6400.get())))));;
        rim_2_10010 = self.f_mix_939(&rim_6966, &K1_6960, self.g_w1_6391.r().d[3].get());;
        y_6955 = 0;;
        'l1: while (y_6955 < 6) {
            self.f_hl_943_0(((x0_6951 - 21) + (i32i(y_6955) >> (1 & 31))), ((y0_6952 - 8) + y_6955), 6, &fn_6963, f64::NAN);
            self.f_hl_943_0(((x0_6951 - 21) + (i32i(y_6955) >> (1 & 31))), ((y0_6952 + 8) - y_6955), 6, &f2_6964, f64::NAN);
            y_6955 = y_6955 + 1;
        }
        self.f_rect_941_0((x0_6951 - 22), (y0_6952 - 1), 5, 2, &fn_6963, f64::NAN);
        x_6954 = (-18);;
        'l2: while (x_6954 <= 18) {
            q_6957 = (if (x_6954 < 0) { (1.0 - (m::pow((((-x_6954) as f64) / 19.0), 2.2) * 0.86)) } else { m::sqrt((1.0 - m::pow(((x_6954 as f64) / 18.6), 2.4))) });;
            h_6956 = i64f(m::round((7.0 * q_6957)));;
            y_2_10011 = (-h_6956);;
            'l3: while (y_2_10011 <= h_6956) {
                self.f_px_942_2((x0_6951 + x_6954), (y0_6952 + y_2_10011), &(if ((y_2_10011 as f64) < (((-h_6956) as f64) * 0.3)) { K1_6960.clone() } else { (if ((y_2_10011 as f64) < ((h_6956 as f64) * 0.42)) { K2_6961.clone() } else { K3_6962.clone() }) }), f64::NAN);
                y_2_10011 = y_2_10011 + 1;
            }
            if (h_6956 > 0) {
                self.f_px_942_2((x0_6951 + x_6954), (y0_6952 - h_6956), &rim_2_10010, f64::NAN);
            }
            if (x_6954 > 15) {
                self.f_px_942_2((x0_6951 + x_6954), ((y0_6952 - h_6956) + 1), &rim_2_10010, f64::NAN);
            }
            if ((self.g_cv_6405.get() > 0.2) && (h_6956 > 1)) {
                self.f_vl_944_5((x0_6951 + x_6954), (y0_6952 - h_6956), (if ((self.g_cv_6405.get() > 0.6) && (h_6956 > 4)) { 2 } else { 1 }), self.f_A_955_2([255.0, 255.0, 255.0]), f64::NAN);
            }
            x_6954 = x_6954 + 1;
        }
        self.f_vl_944_0((x0_6951 - 6), (y0_6952 + 7), 3, &K3_6962, f64::NAN);
        self.f_vl_944_0((x0_6951 + 7), (y0_6952 + 7), 3, &K3_6962, f64::NAN);
        self.f_rect_941_0((x0_6951 - 8), (y0_6952 + 9), 18, 4, &self.f_Z_1008([140.0, 92.0, 132.0], fz_6953), f64::NAN);
        self.f_hl_943_0((x0_6951 - 7), (y0_6952 + 13), 15, &self.f_Z_1008([108.0, 72.0, 112.0], fz_6953), f64::NAN);
        self.f_hl_943_0((x0_6951 - 6), (y0_6952 + 10), 14, &self.f_mix_939(&self.f_Z_1008([196.0, 236.0, 244.0], fz_6953), &Arr::of(vec![255.0, 220.0, 136.0]), ((self.g_NLIT_6404.get() * (1.0 - fz_6953)) * 0.9)), f64::NAN);
        self.f_hl_943_0((x0_6951 - 6), (y0_6952 + 11), 14, &self.f_mix_939(&self.f_Z_1008([148.0, 196.0, 220.0], fz_6953), &Arr::of(vec![255.0, 184.0, 104.0]), ((self.g_NLIT_6404.get() * (1.0 - fz_6953)) * 0.9)), f64::NAN);
        q_3_10013 = (m::sin((self.g_t_6389.get() * 11.0)) * 2.0);;
        self.f_vl_944_2((x0_6951 - 10), (((y0_6952 + 11) as f64) - m::abs(q_3_10013)), (1.0 + (m::abs(q_3_10013) * 2.0)), &self.f_Z_1008([244.0, 236.0, 240.0], fz_6953), 0.75);
        u_6968 = ((self.g_t_6389.get() % 7.0) / 7.0);;
        bl_6965 = m::max(self.f_sm_948((1.0 - (m::abs((u_6968 - 0.12)) / 0.07))), self.f_sm_948((1.0 - (m::abs((u_6968 - 0.3)) / 0.07))));;
        self.f_px_942_2((x0_6951 + 12), (y0_6952 + 11), &self.f_mix_939(&self.f_Z_1008([255.0, 232.0, 176.0], fz_6953), &Arr::of(vec![255.0, 255.0, 255.0]), bl_6965), f64::NAN);
        if (bl_6965 > 0.05) {
            self.f_glow_947_2((x0_6951 + 12), (y0_6952 + 11), 9, [255.0, 232.0, 160.0], (bl_6965 * (0.55 + (0.4 * (self.g_U_6386.get() + self.g_N_6387.get())))));
            self.f_rect_941_2((x0_6951 + 11), (y0_6952 + 10), 2, 2, [255.0, 251.0, 224.0], bl_6965);
        }
    }

    fn f_beam_1031(&self) {
        let mut a_7139: f64 = f64::NAN;
        let mut u_7140: f64 = f64::NAN;
        let mut x_7141: i64 = 0;
        let mut y_7142: f64 = f64::NAN;
        let mut w_7143: f64 = f64::NAN;
        let mut i_7144: i64 = 0;
        let mut m_7145: f64 = f64::NAN;
        let mut e_7146: f64 = f64::NAN;
        let mut y2_7147: f64 = f64::NAN;
        a_7139 = self.g_S_6388.r().d[19].get();
        if (a_7139 < 0.04) {
            return;
        }
        u_7140 = ((0.2 * m::sin((self.g_t_6389.get() * 0.23))) + 0.06);;
        e_7146 = (0.52 * a_7139);;
        i_7144 = 1;;
        'l1: while (i_7144 < 104) {
            x_7141 = (109 - i_7144);;
            m_7145 = (32.0 + ((i_7144 as f64) * u_7140));;
            w_7143 = (1.0 + ((i_7144 as f64) * 0.085));;
            y_7142 = (i64f(m::round((m_7145 - w_7143))) as f64);;
            y2_7147 = (i64f(m::round((m_7145 + w_7143))) as f64);
            if (y_7142 < self.g_EY_6498.get(x_7141)) {
                y_7142 = self.g_EY_6498.get(x_7141);;
            }
            if (y2_7147 > (self.g_RT_6499.get(x_7141) - 1.0)) {
                y2_7147 = (self.g_RT_6499.get(x_7141) - 1.0);;
            }
            if (y2_7147 > y_7142) {
                self.f_vl_944_3(x_7141, y_7142, (y2_7147 - y_7142), [255.0, 242.0, 196.0], (e_7146 * (1.0 - ((i_7144 as f64) / 112.0))));
                if ((y2_7147 - y_7142) > 4.0) {
                    self.f_vl_944_3(x_7141, (y_7142 + 2.0), ((y2_7147 - y_7142) - 4.0), [255.0, 248.0, 220.0], ((e_7146 * 0.4) * (1.0 - ((i_7144 as f64) / 112.0))));
                }
            }
            i_7144 = i_7144 + 1;
        }
    }

    fn f_px_942_3(&self, x_6553: f64, y_6554: f64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut p_6557: i64 = 0;
        let mut x_2_9846: i64 = 0;
        let mut y_2_9847: i64 = 0;
        x_2_9846 = i64f(m::floor(x_6553));;
        y_2_9847 = i64f(m::floor(y_6554));;
        if (((((x_2_9846 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9846 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9847 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9847 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6557 = (((y_2_9847 * 128) + x_2_9846) * 3);
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            l_g_fb_5.set(p_6557, c_6555.get(0));;
            l_g_fb_5.set((p_6557 + 1), c_6555.get(1));;
            l_g_fb_5.set((p_6557 + 2), c_6555.get(2));;
        } else {
            if (a_6556 > 0.0) {
                { let t0 = p_6557; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6555.get(0) - (l_g_fb_5.geti(p_6557) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6557 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6555.get(1) - (l_g_fb_5.geti((p_6557 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6557 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6555.get(2) - (l_g_fb_5.geti((p_6557 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_9(&self, x_6537: f64, y_6538: f64, w_6539: i64, h_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (i64f(m::floor(x_6537)) as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_6(&self, x_6563: f64, y_6564: f64, h_6565: i64, c_6566: &Arr<f64>, a_6567: f64) {
        self.f_rect_941_9(x_6563, y_6564, 1, h_6565, &c_6566, a_6567);
    }

    fn f_rect_941_10(&self, x_6537: f64, y_6538: f64, w_6539: i64, h_6540: i64, c_6541: [f64; 3], a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541;
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (i64f(m::floor(x_6537)) as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (h_6540 as f64));
        r_6550 = c_6541[0];
        g_6551 = c_6541[1];
        b_6552 = c_6541[2];
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_falling_1016(&self) {
        let mut i_7015: i64 = 0;
        let mut q_7016: f64 = f64::NAN;
        let mut n_7017: i64 = 0;
        let mut x_7018: f64 = f64::NAN;
        let mut y_7019: f64 = f64::NAN;
        let mut a_7020: f64 = f64::NAN;
        let mut c_7021: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7022: Arr<f64> = <Arr<f64>>::u();
        let mut j_7023: i64 = 0;
        let mut a_2_10036: f64 = f64::NAN;
        let mut a_3_10037: f64 = f64::NAN;
        let mut a_4_10038: f64 = f64::NAN;
        let mut a_5_10039: f64 = f64::NAN;
        let mut i_2_10040: i64 = 0;
        let mut i_3_10041: i64 = 0;
        let mut i_4_10042: i64 = 0;
        let mut i_5_10043: i64 = 0;
        let mut q_3_10045: f64 = f64::NAN;
        let mut q_4_10046: f64 = f64::NAN;
        let mut q_5_10047: f64 = f64::NAN;
        let mut q_6_10048: f64 = f64::NAN;
        let mut n_3_10050: i64 = 0;
        let mut n_4_10051: i64 = 0;
        let mut n_5_10052: i64 = 0;
        let mut n_6_10053: i64 = 0;
        let mut x_3_10055: f64 = f64::NAN;
        let mut x_4_10056: f64 = f64::NAN;
        let mut x_5_10057: f64 = f64::NAN;
        let mut j_3_10059: i64 = 0;
        c_7021 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        c2_7022 = self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        a_7020 = self.g_pr_6392.r().d[2].get();;
        i_7015 = 0;;
        'l1: while ((i_7015 as f64) < (40.0 * a_7020)) {
            q_7016 = ((self.g_t_6389.get() * 1.05) + self.f_hsh_938_1(((i_7015 as f64) * 3.1)));;
            n_7017 = i64f(m::floor(q_7016));;
            q_7016 = (q_7016 - (n_7017 as f64));;
            x_7018 = ((self.f_hsh_938_1((((i_7015 as f64) * 5.3) + ((n_7017 as f64) * 1.7))) * 140.0) - (q_7016 * 12.0));;
            j_7023 = 0;;
            'l2: while (j_7023 < 5) {
                self.f_px_942_3((x_7018 + ((j_7023 as f64) * 0.25)), ((q_7016 * 66.0) - (j_7023 as f64)), &(if ((i32i(i_7015) & i32i(1)) != 0) { c_7021.clone() } else { c2_7022.clone() }), (0.55 - ((j_7023 as f64) * 0.08)));
                j_7023 = j_7023 + 1;
            }
            i_7015 = i_7015 + 1;
        }
        a_2_10036 = self.g_pr_6392.r().d[3].get();;
        i_2_10040 = 0;;
        'l3: while ((i_2_10040 as f64) < (54.0 * a_2_10036)) {
            q_3_10045 = ((self.g_t_6389.get() * 1.6) + self.f_hsh_938_1(((i_2_10040 as f64) * 3.1)));;
            n_3_10050 = i64f(m::floor(q_3_10045));;
            q_3_10045 = (q_3_10045 - (n_3_10050 as f64));;
            x_3_10055 = ((self.f_hsh_938_1((((i_2_10040 as f64) * 5.3) + ((n_3_10050 as f64) * 1.7))) * 200.0) - (q_3_10045 * 66.0));;
            j_3_10059 = 0;;
            'l4: while (j_3_10059 < 6) {
                self.f_px_942_3((x_3_10055 + ((j_3_10059 as f64) * 1.05)), ((q_3_10045 * 66.0) - (j_3_10059 as f64)), &(if ((i32i(i_2_10040) & i32i(1)) != 0) { c_7021.clone() } else { c2_7022.clone() }), (0.6 - ((j_3_10059 as f64) * 0.08)));
                j_3_10059 = j_3_10059 + 1;
            }
            i_2_10040 = i_2_10040 + 1;
        }
        a_3_10037 = self.g_pr_6392.r().d[0].get();;
        i_3_10041 = 0;;
        'l5: while ((i_3_10041 as f64) < (40.0 * a_3_10037)) {
            q_4_10046 = ((self.g_t_6389.get() * 1.5) + self.f_hsh_938_1(((i_3_10041 as f64) * 3.1)));;
            n_4_10051 = i64f(m::floor(q_4_10046));;
            q_4_10046 = (q_4_10046 - (n_4_10051 as f64));;
            self.f_vl_944_6((self.f_hsh_938_1((((i_3_10041 as f64) * 5.3) + ((n_4_10051 as f64) * 1.7))) * 128.0), ((q_4_10046 * 74.0) - 10.0), 8, &(if ((i32i(i_3_10041) & i32i(1)) != 0) { c_7021.clone() } else { c2_7022.clone() }), 0.4);
            i_3_10041 = i_3_10041 + 1;
        }
        a_4_10038 = self.g_pr_6392.r().d[4].get();;
        i_4_10042 = 0;;
        'l6: while ((i_4_10042 as f64) < (44.0 * a_4_10038)) {
            q_5_10047 = ((self.g_t_6389.get() * (if ((i32i(i_4_10042) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_1(((i_4_10042 as f64) * 3.7)));;
            n_5_10052 = i64f(m::floor(q_5_10047));;
            q_5_10047 = (q_5_10047 - (n_5_10052 as f64));;
            x_4_10056 = ((self.f_hsh_938_1((((i_4_10042 as f64) * 5.9) + ((n_5_10052 as f64) * 1.3))) * 146.0) - (q_5_10047 * 20.0));;
            y_7019 = (q_5_10047 * 60.0);;
            if ((i32i(i_4_10042) & i32i(1)) != 0) {
                self.f_px_942_3(x_4_10056, y_7019, &c_7021, 0.7);
                self.f_px_942_3(x_4_10056, (y_7019 - 1.0), &c_7021, 0.6);
                self.f_px_942_3((x_4_10056 + 1.0), (y_7019 - 2.0), &c_7021, 0.5);
            } else {
                self.f_rect_941_10(x_4_10056, y_7019, 2, 2, [244.0, 248.0, 255.0], 0.9);
            }
            i_4_10042 = i_4_10042 + 1;
        }
        a_5_10039 = self.g_pr_6392.r().d[1].get();;
        i_5_10043 = 0;;
        'l7: while ((i_5_10043 as f64) < (52.0 * a_5_10039)) {
            q_6_10048 = (self.f_hsh_938_1(((i_5_10043 as f64) * 3.9)) + (self.g_t_6389.get() * (0.1 + (0.07 * self.f_hsh_938_0((i_5_10043 * 2))))));;
            n_6_10053 = i64f(m::floor(q_6_10048));;
            q_6_10048 = (q_6_10048 - (n_6_10053 as f64));;
            x_5_10057 = self.f_wrap_960_0(((((self.f_hsh_938_1((((i_5_10043 as f64) * 9.7) + (n_6_10053 as f64))) * 128.0) + (m::sin(((self.g_t_6389.get() * 0.7) + (i_5_10043 as f64))) * 3.0)) - (q_6_10048 * 20.0)) - (self.g_t_6389.get() * 3.0)), 128);;
            self.f_rect_941_2(i64f(m::round(x_5_10057)), i64f(m::round((q_6_10048 * 62.0))), (if ((i_5_10043 % 3) != 0) { 1 } else { 2 }), (if ((i_5_10043 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            i_5_10043 = i_5_10043 + 1;
        }
    }

    fn f_spr_950(&self, rows_6606: &Arr<Sym>, pal_6607: &R<S32>, x_6608: i64, y_6609: i64, flip_6610: bool) {
        let mut i_6611: i64 = 0;
        let mut j_6612: i64 = 0;
        let mut r_6613: Sym = Sym(0);
        let mut n_6614: i64 = 0;
        let mut q_6615: [f64; 3] = <[f64; 3]>::u();
        j_6612 = 0;;
        'l1: while (j_6612 < rows_6606.len()) {
            r_6613 = rows_6606.get(j_6612);;
            n_6614 = self.st.len(r_6613);;
            i_6611 = 0;;
            'l2: while (i_6611 < n_6614) {
                if ({ let a_ = pal_6607.dg(self.st.char_at(r_6613, ((if flip_6610 { ((n_6614 - 1) - i_6611) } else { i_6611 }) as f64))); q_6615 = a_; a_ }).some() {
                    self.f_px_942_0((x_6608 + i_6611), (y_6609 + j_6612), q_6615, f64::NAN);
                }
                i_6611 = i_6611 + 1;
            }
            j_6612 = j_6612 + 1;
        }
    }

    fn f_goose_1010(&self, x_6971: f64, y_6972: f64, v_6973: i64, ph_6974: f64) {
        let mut u_6975: f64 = f64::NAN;
        let mut fr_6976: i64 = 0;
        let mut g_6977: Arr<Sym> = <Arr<Sym>>::u();
        let mut b_6978: [f64; 3] = <[f64; 3]>::u();
        let mut pal_6979: R<S32> = <R<S32>>::u();
        u_6975 = (((self.g_t_6389.get() * (if ((v_6973 == 1) || (v_6973 == 3)) { 2.3 } else { 2.0 })) + ph_6974) % 1.0);
        fr_6976 = (if (u_6975 < 0.28) { 0 } else { (if (u_6975 < 0.45) { 1 } else { (if (u_6975 < 0.78) { 2 } else { 1 }) }) });
        g_6977 = (self.g_GO_6489.dg((if ((v_6973 == 1) || (v_6973 == 3)) { Sym(151) } else { Sym(156) }))).get(fr_6976);
        b_6978 = (Arr::<[f64; 3]>::of(vec![[255.0, 250.0, 244.0], [255.0, 255.0, 255.0], [244.0, 236.0, 244.0], [255.0, 246.0, 236.0], [244.0, 240.0, 255.0]])).get(v_6973);
        pal_6979 = { let t0: [f64; 3] = self.f_A_955_2(b_6978); let t1: [f64; 3] = self.f_A_955_2((if (v_6973 == 2) { [255.0, 244.0, 236.0] } else { b_6978 })); let t2: [f64; 3] = self.f_A_955_2((if (v_6973 == 0) { [140.0, 116.0, 148.0] } else { (if (v_6973 == 2) { [108.0, 92.0, 128.0] } else { b_6978 }) })); let t3: [f64; 3] = self.f_A_955_2((Arr::<[f64; 3]>::of(vec![[92.0, 92.0, 132.0], [116.0, 108.0, 144.0], [76.0, 80.0, 120.0], [100.0, 88.0, 120.0], [132.0, 136.0, 176.0]])).get(v_6973)); let t4: [f64; 3] = self.f_A_955_2([255.0, 255.0, 255.0]); let t5: [f64; 3] = self.f_A_955_2((if (v_6973 == 3) { [255.0, 255.0, 255.0] } else { [108.0, 92.0, 128.0] })); let t6: [f64; 3] = self.f_A_955_2([255.0, 144.0, 64.0]); R::new(S32 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6)], x: Default::default() }) };
        self.f_spr_950(&g_6977, &pal_6979, (i64f(m::round(x_6971)) - 8), (i64f(m::round((y_6972 - (m::cos((u_6975 * 6.283185307179586)) * 0.6)))) - (if (fr_6976 == 0) { (if (g_6977.len() == 7) { 4 } else { 3 }) } else { 0 })), false);
    }

    fn f_geese_1011(&self) {
        let mut g_6981: f64 = f64::NAN;
        g_6981 = self.g_S_6388.r().d[24].get();
        if ((g_6981 < -10.0) || (g_6981 > 190.0)) {
            return;
        }
        (Arr::<[f64; 3]>::of(vec![[0.0, 0.0, 2.0], [-16.0, -5.0, 1.0], [-19.0, 6.0, 0.0], [-34.0, -8.0, 2.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6982: [f64; 3] = b0_; let mut v_6983: i64 = b1_;         self.f_goose_1010(((g_6981 + q_6982[0]) + (m::sin(((self.g_t_6389.get() * 0.31) + ((v_6983 as f64) * 1.7))) * 1.4)), ((31.0 + (q_6982[1] * 0.9)) + m::sin(((self.g_t_6389.get() * 0.43) + ((v_6983 * 2) as f64)))), v_6983, ((v_6983 as f64) * 0.37));
 });
    }

    fn f_plunge_1014(&self) {
        let mut p_6995: f64 = f64::NAN;
        let mut x_6996: i64 = 0;
        let mut y_6997: i64 = 0;
        let mut u_6998: f64 = f64::NAN;
        let mut a_6999: f64 = f64::NAN;
        let mut b_7000: f64 = f64::NAN;
        let mut k_7001: f64 = f64::NAN;
        let mut c1_7002: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7003: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7004: Arr<f64> = <Arr<f64>>::u();
        p_6995 = self.g_S_6388.r().d[21].get();
        if ((p_6995 > 150.0) || (p_6995 < -210.0)) {
            return;
        }
        c1_7002 = self.g_CT_6474.r().get(1);;
        c2_7003 = self.g_CT_6474.r().get(2);;
        c3_7004 = self.g_CT_6474.r().get(3);;
        y_6997 = 0;;
        'l1: while (y_6997 < 56) {
            a_6999 = (((p_6995 + (20.0 * self.f_n1_949(((y_6997 as f64) / 7.0), 3))) + (7.0 * self.f_n1_949(((y_6997 as f64) / 2.2), 4))) + (((y_6997 - 28) as f64) * 0.35));;
            b_7000 = ((((p_6995 + 170.0) + (18.0 * self.f_n1_949(((y_6997 as f64) / 6.0), 5))) + (8.0 * self.f_n1_949(((y_6997 as f64) / 1.9), 6))) - (((y_6997 - 28) as f64) * 0.3));;
            x_6996 = 0.max(i64f(m::round(a_6999)));;
            'l2: while ((x_6996 < 128) && ((x_6996 as f64) < b_7000)) {
                u_6998 = ((x_6996 as f64) - p_6995);;
                k_7001 = ((((self.f_n1_949(((u_6998 / 34.0) + ((y_6997 as f64) * 0.05)), 7) * 0.7) + (self.f_n1_949(((u_6998 / 13.0) - ((y_6997 as f64) * 0.12)), 8) * 0.3)) + (((y_6997 - 28) as f64) * 0.006)) - (0.2 * self.f_clamp_936_2((1.0 - ((b_7000 - (x_6996 as f64)) / 26.0)), 0, 1)));;
                self.f_px_942_2(x_6996, y_6997, &(if (k_7001 < 0.4) { c1_7002.clone() } else { (if (k_7001 < 0.58) { c2_7003.clone() } else { c3_7004.clone() }) }), f64::NAN);
                x_6996 = x_6996 + 1;
            }
            y_6997 = y_6997 + 1;
        }
    }

    fn f_px_942_4(&self, x_6553: i64, y_6554: f64, c_6555: &Arr<f64>, a_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6555 = c_6555.clone();
        let mut p_6557: i64 = 0;
        let mut x_2_9846: i64 = 0;
        let mut y_2_9847: i64 = 0;
        x_2_9846 = x_6553;;
        y_2_9847 = i64f(m::floor(y_6554));;
        if (((((x_2_9846 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9846 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9847 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9847 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6557 = (((y_2_9847 * 128) + x_2_9846) * 3);
        if (a_6556.is_nan() || (a_6556 >= 1.0)) {
            l_g_fb_5.set(p_6557, c_6555.get(0));;
            l_g_fb_5.set((p_6557 + 1), c_6555.get(1));;
            l_g_fb_5.set((p_6557 + 2), c_6555.get(2));;
        } else {
            if (a_6556 > 0.0) {
                { let t0 = p_6557; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6555.get(0) - (l_g_fb_5.geti(p_6557) as f64)) * a_6556)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6557 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6555.get(1) - (l_g_fb_5.geti((p_6557 + 1)) as f64)) * a_6556)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6557 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6555.get(2) - (l_g_fb_5.geti((p_6557 + 2)) as f64)) * a_6556)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_drips_1018(&self) {
        let mut i_7033: i64 = 0;
        let mut q_7034: f64 = f64::NAN;
        let mut x_7035: i64 = 0;
        let mut u_7036: f64 = f64::NAN;
        let mut y_7037: f64 = f64::NAN;
        let mut n_7038: i64 = 0;
        let mut a_7039: f64 = f64::NAN;
        let mut c_7040: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_10077: f64 = f64::NAN;
        let mut i_3_10079: i64 = 0;
        let mut x_3_10082: i64 = 0;
        a_7039 = (m::max(self.g_wet_6408.get(), (self.g_slu_6406.get() * 0.8)) * (1.0 - self.g_pr_6392.r().d[0].get()));
        c_7040 = self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        if (a_7039 > 0.04) {
            i_7033 = 0;;
            'l1: while (i_7033 < 15) {
                q_7034 = (((self.g_t_6389.get() * (0.75 + (0.3 * self.f_hsh_938_0(i_7033)))) + ((i_7033 as f64) * 0.29)) % 1.0);;
                x_7035 = ((3 + (i_7033 * 7)) - ((i32i(i_7033) & i32i(1)) * 2));;
                if (self.f_hsh_938_1(((i_7033 as f64) * 2.2)) < (a_7039 * 1.1)) {
                    self.f_vl_944_4((x_7035 - i64f(m::round((q_7034 * 3.0)))), (self.g_EY_6498.get(x_7035) + ((q_7034 * q_7034) * 44.0)), (2 + i64f(m::round((q_7034 * 2.0)))), &c_7040, 0.85);
                    if (q_7034 < 0.2) {
                        self.f_px_942_4(x_7035, self.g_EY_6498.get(x_7035), &c_7040, f64::NAN);
                    }
                }
                i_7033 = i_7033 + 1;
            }
        }
        a_2_10077 = self.g_pr_6392.r().d[0].get();;
        if (a_2_10077 > 0.02) {
            i_3_10079 = 0;;
            'l2: while (i_3_10079 < 26) {
                'c2: {
                    if (self.f_hsh_938_1(((i_3_10079 as f64) * 4.1)) > (a_2_10077 * 1.05)) {
                        break 'c2;
                    }
                    x_3_10082 = ((1 + (i_3_10079 * 4)) - (i_3_10079 % 3));;
                    if (x_3_10082 > 100) {
                        break 'l2;
                    }
                    y_7037 = self.g_EY_6498.get(x_3_10082);;
                    n_7038 = 0;;
                    'l3: while (n_7038 < 4) {
                        u_7036 = ((((self.g_t_6389.get() * 0.9) + self.f_hsh_938_1(((i_3_10079 as f64) * 2.7))) + (((n_7038 as f64) + (0.4 * self.f_hsh_938_0((n_7038 + (i_3_10079 * 5))))) / 4.0)) % 1.0);;
                        self.f_vl_944_4((x_3_10082 - i64f(m::round((u_7036 * 2.0)))), (y_7037 + ((u_7036 * u_7036) * 50.0)), (3 + i64f(m::round((u_7036 * (4.0 + (5.0 * self.f_hsh_938_0((i_3_10079 + (n_7038 * 7))))))))), &c_7040, (0.8 - (0.35 * u_7036)));
                        n_7038 = n_7038 + 1;
                    }
                    self.f_px_942_1(x_3_10082, y_7037, [255.0, 255.0, 255.0], 0.7);
                }
                i_3_10079 = i_3_10079 + 1;
            }
        }
    }

    fn f_R_956(&self, col_6636: [f64; 3], L_6637: f64) -> Arr<f64> {
        let mut k_6638: i64 = 0;
        let mut m_6639: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6640: Arr<f64> = <Arr<f64>>::u();
        let mut l_6641: f64 = f64::NAN;
        let mut e_2_9876: [f64; 3] = <[f64; 3]>::u();
        k_6638 = (if tr(L_6637) { i64f(m::round((L_6637 * 48.0))) } else { 0 });
        m_6639 = { let t0 = self.g_RC_6403.r().get((k_6638 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6403.get(); let t2 = k_6638; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6640 = m_6639.get(ckey(&col_6636));
        if e_6640.clone().some() {
            return e_6640.clone();
        }
        e_2_9876 = self.f_C_1_1(col_6636);;
        l_6641 = (((k_6638 as f64) / 48.0) * self.g_LMP_6396.get());
        return { let t4 = col_6636; let t5 = Arr::<f64>::of(vec![m::min(254.99, ((e_2_9876[0] * ((self.g_DAMB_6395.r().get(0) / 255.0) + (0.5 * l_6641))) + 1e-7)), m::min(254.99, ((e_2_9876[1] * ((self.g_DAMB_6395.r().get(1) / 255.0) + (0.34 * l_6641))) + 1e-7)), m::min(254.99, ((e_2_9876[2] * ((self.g_DAMB_6395.r().get(2) / 255.0) + (0.12 * l_6641))) + 1e-7))]); m_6639.set(ckey(&t4), t5.clone()); t5 };
    }

    fn f_line_946_0(&self, x0_6576: i64, y0_6577: i64, x1_6578: i64, y1_6579: i64, c_6580: &Arr<f64>, a_6581: f64) {
        let mut dx_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut sx_6584: i64 = 0;
        let mut sy_6585: i64 = 0;
        let mut e_6586: i64 = 0;
        let mut n_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut x0_2_9849: i64 = 0;
        let mut y0_2_9850: i64 = 0;
        let mut x1_2_9851: i64 = 0;
        let mut y1_2_9852: i64 = 0;
        x0_2_9849 = x0_6576;;
        y0_2_9850 = y0_6577;;
        x1_2_9851 = x1_6578;;
        y1_2_9852 = y1_6579;;
        dx_6582 = (x1_2_9851 - x0_2_9849).abs();
        dy_6583 = (-((y1_2_9852 - y0_2_9850).abs()));
        sx_6584 = (if (x0_2_9849 < x1_2_9851) { 1 } else { (-1) });
        sy_6585 = (if (y0_2_9850 < y1_2_9852) { 1 } else { (-1) });
        e_6586 = (dx_6582 + dy_6583);
        n_6587 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9849, y0_2_9850, &c_6580, a_6581);
            if (((x0_2_9849 == x1_2_9851) && (y0_2_9850 == y1_2_9852)) || ({ let o_ = n_6587; n_6587 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6588 = (2 * e_6586);;
            if (q_6588 >= dy_6583) {
                e_6586 = (e_6586 + dy_6583);;
                x0_2_9849 = (x0_2_9849 + sx_6584);;
            }
            if (q_6588 <= dx_6582) {
                e_6586 = (e_6586 + dx_6582);;
                y0_2_9850 = (y0_2_9850 + sy_6585);;
            }
        }
    }

    fn f_hl_943_4(&self, x_6558: i64, y_6559: i64, w_6560: i64, c_6561: [f64; 3], a_6562: f64) {
        self.f_rect_941_2(x_6558, y_6559, w_6560, 1, c_6561, a_6562);
    }

    fn f_engine_1013(&self) {
        let mut x_6984: i64 = 0;
        let mut y_6985: i64 = 0;
        let mut q_6986: f64 = f64::NAN;
        let mut a_6987: f64 = f64::NAN;
        let mut g_6988: f64 = f64::NAN;
        let mut sp_6989: f64 = f64::NAN;
        let mut ps_6990: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6991: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6992: Arr<f64> = <Arr<f64>>::u();
        let mut i_6993: i64 = 0;
        let mut q_3_10017: f64 = f64::NAN;
        let mut y_3_10020: i64 = 0;
        let mut g_2_10022: f64 = f64::NAN;
        sp_6989 = (1.0 - (0.55 * self.g_w1_6391.r().d[5].get()));
        ps_6990 = self.f_R_956([124.0, 100.0, 128.0], 0.0);
        self.f_line_946_0(15, 13, 16, 27, &ps_6990, f64::NAN);
        self.f_line_946_0(26, 13, 23, 27, &ps_6990, f64::NAN);
        self.f_line_946_0(26, 13, 17, 27, &self.f_R_956([160.0, 140.0, 172.0], 0.0), f64::NAN);
        i_6993 = 0;;
        'l1: while (i_6993 < 4) {
            q_6986 = (((self.g_t_6389.get() * 0.5) + ((i_6993 as f64) / 4.0)) % 1.0);;
            a_6987 = (0.42 * (1.0 - q_6986));;
            y_6985 = i64f(m::round(((33.0 - (q_6986 * 4.0)) + (m::sin((((i_6993 * 3) as f64) + self.g_t_6389.get())) * 1.2))));;
            self.f_rect_941_2(i64f(m::round((4.0 - (q_6986 * 14.0)))), y_6985, (4 + i64f(m::round((q_6986 * 4.0)))), 2, [244.0, 244.0, 250.0], a_6987);
            self.f_hl_943_4(i64f(m::round((2.0 - (q_6986 * 14.0)))), (y_6985 + 2), (3 + i64f(m::round((q_6986 * 3.0)))), [244.0, 244.0, 250.0], (a_6987 * 0.6));
            i_6993 = i_6993 + 1;
        }
        c1_6991 = self.f_R_956([84.0, 164.0, 176.0], 0.0);;
        c2_6992 = self.f_R_956([56.0, 120.0, 140.0], 0.0);;
        self.f_rect_941_0(13, 27, 13, 9, &c1_6991, f64::NAN);
        self.f_rect_941_0(12, 28, 16, 6, &c1_6991, f64::NAN);
        self.f_rect_941_0(13, 33, 13, 3, &c2_6992, f64::NAN);
        self.f_hl_943_0(13, 27, 13, &self.f_R_956([164.0, 220.0, 216.0], 0.0), f64::NAN);
        self.f_rect_941_0(25, 28, 2, 7, &self.f_R_956([255.0, 208.0, 96.0], 0.0), f64::NAN);
        self.f_rect_941_0(27, 29, 2, 5, &self.f_R_956([216.0, 160.0, 72.0], 0.0), f64::NAN);
        self.f_vl_944_0(17, 28, 7, &c2_6992, f64::NAN);
        self.f_vl_944_0(21, 28, 7, &c2_6992, f64::NAN);
        self.f_rect_941_0(9, 30, 4, 3, &self.f_R_956([255.0, 208.0, 96.0], 0.0), f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            self.f_hl_943_0(13, 26, 13, &self.f_R_956([255.0, 255.0, 255.0], 0.0), f64::NAN);
        }
        if ((self.g_U_6386.get() * self.g_SUN_6399.get()) > 0.1) {
            self.f_vl_944_5(28, 29, 5, [255.0, 216.0, 144.0], (self.g_U_6386.get() * self.g_SUN_6399.get()));
        }
        y_3_10020 = (-12);;
        'l2: while (y_3_10020 <= 12) {
            x_6984 = (-4);;
            'l3: while (x_6984 <= 4) {
                'c3: {
                    q_3_10017 = ((((x_6984 * x_6984) as f64) / 18.0) + (((y_3_10020 * y_3_10020) as f64) / 150.0));;
                    if (q_3_10017 > 1.0) {
                        break 'c3;
                    }
                    g_6988 = (m::atan2(((y_3_10020 as f64) / 12.0), ((x_6984 as f64) / 4.2)) - ((self.g_t_6389.get() * 3.6) * sp_6989));;
                    g_2_10022 = m::pow(m::abs(m::cos((g_6988 * 1.5))), 6.0);;
                    self.f_px_942_2((8 + x_6984), (31 + y_3_10020), &self.f_R_956((if (q_3_10017 > 0.74) { [255.0, 240.0, 200.0] } else { [252.0, 244.0, 236.0] }), 0.0), ((0.26 + (0.44 * g_2_10022)) + (if (q_3_10017 > 0.74) { 0.26 } else { 0.0 })));
                }
                x_6984 = x_6984 + 1;
            }
            y_3_10020 = y_3_10020 + 1;
        }
        self.f_rect_941_0(7, 30, 3, 3, &self.f_R_956([200.0, 148.0, 72.0], 0.0), f64::NAN);
        self.f_px_942_2(8, 30, &self.f_R_956([255.0, 240.0, 176.0], 0.0), f64::NAN);
    }

    fn f_clamp_936_3(&self, v_6525: i64, a_6526: i64, b_6527: i64) -> i64 {
        return (if (v_6525 < a_6526) { a_6526 } else { (if (v_6525 > b_6527) { b_6527 } else { v_6525 }) });
    }

    fn f_bag_1020(&self) {
        let l_g_EM_6501 = self.g_EM_6501.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7047: i64 = 0;
        let mut y_7048: i64 = 0;
        let mut k_7049: i64 = 0;
        let mut c_7050: Arr<f64> = <Arr<f64>>::u();
        let mut L_7051: i64 = 0;
        let mut s_7052: Arr<f64> = <Arr<f64>>::u();
        let mut p_7053: i64 = 0;
        let mut T_7054: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut g_7055: f64 = f64::NAN;
        let mut u_7056: f64 = f64::NAN;
        let mut rip_7057: f64 = f64::NAN;
        let mut q_7058: f64 = f64::NAN;
        let mut L_2_10086: i64 = 0;
        let mut x_2_10087: i64 = 0;
        let mut x_3_10088: i64 = 0;
        let mut k_3_10092: i64 = 0;
        T_7054 = Arr::<Arr<Arr<f64>>>::of(vec![]);
        g_7055 = (self.g_N_6387.get() * self.g_MOON_6400.get());
        u_7056 = m::max((self.g_U_6386.get() * self.g_SUN_6399.get()), (g_7055 * 0.7));
        rip_7057 = (self.g_w1_6391.r().d[6].get() + (self.g_w1_6391.r().d[0].get() * 0.7));
        L_7051 = 0;;
        'l1: while (L_7051 <= 24) {
            { let t0 = L_7051; let t1 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_R_956([232.0, 120.0, 96.0], ((L_7051 as f64) / 48.0)), self.f_R_956([246.0, 180.0, 148.0], ((L_7051 as f64) / 48.0)), self.f_R_956([208.0, 104.0, 88.0], ((L_7051 as f64) / 48.0)), self.f_R_956([204.0, 108.0, 96.0], ((L_7051 as f64) / 48.0)), self.f_R_956([168.0, 76.0, 92.0], ((L_7051 as f64) / 48.0)), self.f_R_956([255.0, 216.0, 184.0], ((L_7051 as f64) / 48.0))]); T_7054.set(t0, t1); };
            L_7051 = L_7051 + 1;
        }
        s_7052 = (if (self.g_N_6387.get() > 0.5) { self.f_C_1_3(&Arr::of(vec![184.0, 204.0, 255.0])) } else { self.f_C_1_3(&Arr::of(vec![255.0, 200.0, 120.0])) });;
        x_7047 = 0;;
        'l2: while (x_7047 < 93) {
            y_7048 = 0;;
            'l3: while ((y_7048 as f64) < self.g_EY_6498.get(x_7047)) {
                L_2_10086 = self.f_clamp_936_3(i64f(m::round(((((x_7047 as f64) + ((y_7048 as f64) * 1.5)) - 60.0) / 2.0))), 0, 24);;
                q_7058 = (if (rip_7057 > 0.05) { ((rip_7057 * 0.045) * (1.0 + m::sin(((((x_7047 as f64) + ((self.g_EY_6498.get(x_7047) - (y_7048 as f64)) * 1.6)) / 6.0) + (self.g_t_6389.get() * 2.6))))) } else { 0.0 });;
                k_7049 = l_g_EM_6501.geti(((y_7048 * 128) + x_7047));;
                c_7050 = T_7054.at(L_2_10086).get(k_7049);;
                if (tr(q_7058) && (k_7049 < 4)) {
                    c_7050 = Arr::<f64>::of(vec![(c_7050.get(0) * (1.0 - q_7058)), (c_7050.get(1) * (1.0 - q_7058)), (c_7050.get(2) * (1.0 - q_7058))]);;
                }
                if (((u_7056 > 0.05) && ((y_7048 as f64) > (self.g_EY_6498.get(x_7047) - 6.0))) && (x_7047 > 58)) {
                    c_7050 = self.f_mix_939(&c_7050, &s_7052, (((u_7056 * 0.6) * self.f_clamp_936_2((((x_7047 - 58) as f64) / 34.0), 0, 1)) * (1.0 - ((self.g_EY_6498.get(x_7047) - (y_7048 as f64)) / 8.0))));;
                }
                p_7053 = (((y_7048 * 128) + x_7047) * 3);;
                l_g_fb_5.set(p_7053, c_7050.get(0));;
                l_g_fb_5.set((p_7053 + 1), c_7050.get(1));;
                l_g_fb_5.set((p_7053 + 2), c_7050.get(2));;
                y_7048 = y_7048 + 1;
            }
            x_7047 = x_7047 + 1;
        }
        if (self.g_slu_6406.get() > 0.05) {
            x_2_10087 = 2;;
            'l4: while (x_2_10087 < 100) {
                k_3_10092 = i64f(m::round((self.g_slu_6406.get() * (1.0 + (4.4 * self.f_hsh_938_1(((x_2_10087 as f64) * 3.3)))))));;
                if (k_3_10092 > 0) {
                    self.f_vl_944_4(x_2_10087, self.g_EY_6498.get(x_2_10087), k_3_10092, &self.f_R_956([234.0, 248.0, 255.0], 0.2), f64::NAN);
                }
                x_2_10087 = (x_2_10087 + 3);;
            }
        }
        if (self.g_w1_6391.r().d[5].get() > 0.1) {
            x_3_10088 = 60;;
            'l5: while (x_3_10088 < 93) {
                if tr(self.g_EY_6498.get(x_3_10088)) {
                    self.f_px_942_1(x_3_10088, (self.g_EY_6498.get(x_3_10088) - 1.0), [255.0, 244.0, 216.0], (self.g_w1_6391.r().d[5].get() * (0.25 + (0.6 * self.g_fl_6410.get()))));
                }
                x_3_10088 = x_3_10088 + 1;
            }
        }
    }

    fn f_line_946_1(&self, x0_6576: f64, y0_6577: f64, x1_6578: f64, y1_6579: f64, c_6580: &Arr<f64>, a_6581: f64) {
        let mut dx_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut sx_6584: i64 = 0;
        let mut sy_6585: i64 = 0;
        let mut e_6586: i64 = 0;
        let mut n_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut x0_2_9849: i64 = 0;
        let mut y0_2_9850: i64 = 0;
        let mut x1_2_9851: i64 = 0;
        let mut y1_2_9852: i64 = 0;
        x0_2_9849 = i64f(m::round(x0_6576));;
        y0_2_9850 = i64f(m::round(y0_6577));;
        x1_2_9851 = i64f(m::round(x1_6578));;
        y1_2_9852 = i64f(m::round(y1_6579));;
        dx_6582 = (x1_2_9851 - x0_2_9849).abs();
        dy_6583 = (-((y1_2_9852 - y0_2_9850).abs()));
        sx_6584 = (if (x0_2_9849 < x1_2_9851) { 1 } else { (-1) });
        sy_6585 = (if (y0_2_9850 < y1_2_9852) { 1 } else { (-1) });
        e_6586 = (dx_6582 + dy_6583);
        n_6587 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9849, y0_2_9850, &c_6580, a_6581);
            if (((x0_2_9849 == x1_2_9851) && (y0_2_9850 == y1_2_9852)) || ({ let o_ = n_6587; n_6587 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6588 = (2 * e_6586);;
            if (q_6588 >= dy_6583) {
                e_6586 = (e_6586 + dy_6583);;
                x0_2_9849 = (x0_2_9849 + sx_6584);;
            }
            if (q_6588 <= dx_6582) {
                e_6586 = (e_6586 + dx_6582);;
                y0_2_9850 = (y0_2_9850 + sy_6585);;
            }
        }
    }

    fn f_ropes_1021(&self) {
        let mut i_7059: i64 = 0;
        let mut r_7060: [f64; 4] = <[f64; 4]>::u();
        let mut j_7061: i64 = 0;
        let mut y_7062: f64 = f64::NAN;
        let mut x_7063: f64 = f64::NAN;
        let mut ro_7064: Arr<f64> = <Arr<f64>>::u();
        let mut hum_7065: f64 = f64::NAN;
        let mut y_3_10099: f64 = f64::NAN;
        ro_7064 = self.f_R_956([236.0, 200.0, 156.0], 0.3);
        hum_7065 = (m::max(0.0, (self.g_w1_6391.r().d[6].get() - 0.3)) + (self.g_w1_6391.r().d[0].get() * 0.6));
        i_7059 = 0;;
        'l1: while (i_7059 < self.g_RP_6503.len()) {
            r_7060 = self.g_RP_6503.get(i_7059);;
            self.f_line_946_1(r_7060[0], r_7060[2], r_7060[1], r_7060[3], &ro_7064, f64::NAN);
            self.f_rect_941_9((r_7060[0] - 1.0), (r_7060[2] - 1.0), 3, 1, &self.f_R_956([255.0, 208.0, 96.0], 0.3), f64::NAN);
            if (hum_7065 > 0.1) {
                j_7061 = 5;;
                'l2: while ((j_7061 as f64) < ((r_7060[3] - r_7060[2]) - 5.0)) {
                    x_7063 = ((r_7060[0] + (((r_7060[1] - r_7060[0]) * (j_7061 as f64)) / (r_7060[3] - r_7060[2]))) + ((if (m::sin(((self.g_t_6389.get() * 9.0) + ((i_7059 * 2) as f64))) > 0.0) { 1 } else { (-1) }) as f64));;
                    self.f_px_942_4(i64f(m::round(x_7063)), (r_7060[2] + (j_7061 as f64)), &ro_7064, ((0.4 * m::min(1.0, hum_7065)) * m::sin((((j_7061 as f64) / (r_7060[3] - r_7060[2])) * 3.141592653589793))));
                    j_7061 = j_7061 + 1;
                }
            }
            if (self.g_slu_6406.get() > 0.4) {
                y_7062 = (r_7060[2] + 4.0);;
                'l3: while (y_7062 < (r_7060[3] - 2.0)) {
                    self.f_vl_944_4(i64f(m::round(self.f_lerp_937_0(r_7060[0], r_7060[1], ((y_7062 - r_7060[2]) / (r_7060[3] - r_7060[2]))))), y_7062, 2, &self.f_R_956([240.0, 251.0, 255.0], 0.4), f64::NAN);
                    y_7062 = (y_7062 + 5.0);;
                }
            }
            if (self.g_cv_6405.get() > 0.5) {
                y_3_10099 = (r_7060[2] + 5.0);;
                'l4: while (y_3_10099 < (r_7060[3] - 1.0)) {
                    self.f_px_942_4(i64f(m::round(self.f_lerp_937_0(r_7060[0], r_7060[1], ((y_3_10099 - r_7060[2]) / (r_7060[3] - r_7060[2]))))), y_3_10099, &self.f_R_956([255.0, 255.0, 255.0], 0.4), f64::NAN);
                    y_3_10099 = (y_3_10099 + 4.0);;
                }
            }
            i_7059 = i_7059 + 1;
        }
    }

    fn f_Lx_957_0(&self, x_6642: i64, y_6643: i64) -> f64 {
        return self.f_clamp_936_2((1.08 - (m::sqrt(((((x_6642 - 114) * (x_6642 - 114)) as f64) + ((((y_6643 - 40) * (y_6643 - 40)) as f64) * 1.6))) / 62.0)), 0, 1);
    }

    fn f_hl_943_5(&self, x_6558: f64, y_6559: f64, w_6560: i64, c_6561: [f64; 3], a_6562: f64) {
        self.f_rect_941_10(x_6558, y_6559, w_6560, 1, c_6561, a_6562);
    }

    fn f_wetDeck_1023(&self) {
        let mut x_7079: i64 = 0;
        let mut y_7080: f64 = f64::NAN;
        let mut q_7082: f64 = f64::NAN;
        let mut sk_7086: Arr<f64> = <Arr<f64>>::u();
        sk_7086 = self.f_mix_939(&self.g_SK_6393.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        if (self.g_wet_6408.get() > 0.02) {
            x_7079 = 0;;
            'l1: while (x_7079 < 128) {
                y_7080 = (self.g_DK_6500.get(x_7079) + 1.0);;
                'l2: while (y_7080 < 64.0) {
                    q_7082 = (self.f_n1_949((((x_7079 as f64) / 10.0) + (y_7080 * 1.3)), (60 + (i32f(y_7080) >> (1 & 31)))) + (self.g_pr_6392.r().d[0].get() * 0.4));;
                    if (q_7082 > 0.5) {
                        self.f_px_942_4(x_7079, y_7080, &self.f_mix_939(&sk_7086, &Arr::of(vec![255.0, 216.0, 144.0]), ((self.g_LMP_6396.get() * 0.55) * self.f_clamp_936_2((1.0 - (((x_7079 - 108).abs() as f64) / 34.0)), 0, 1))), (0.5 * self.g_wet_6408.get()));
                    }
                    y_7080 = y_7080 + 1.0;
                }
                x_7079 = x_7079 + 1;
            }
        }
    }

    fn f_flow_1024(&self) {
        let mut x_7087: i64 = 0;
        let mut y_7088: i64 = 0;
        let mut i_7089: i64 = 0;
        let mut q_7090: f64 = f64::NAN;
        let mut a_7093: f64 = f64::NAN;
        a_7093 = self.g_pr_6392.r().d[0].get();;
        if (a_7093 > 0.05) {
            i_7089 = 0;;
            'l1: while ((i_7089 as f64) < (16.0 * a_7093)) {
                q_7090 = (((self.g_t_6389.get() * 0.55) + self.f_hsh_938_1(((i_7089 as f64) * 2.3))) % 1.0);;
                x_7087 = i64f(m::round((118.0 - (q_7090 * 130.0))));;
                y_7088 = (57 + (i_7089 % 7));;
                if ((x_7087 > 0) && ((y_7088 as f64) > (self.g_DK_6500.clone().get(self.f_clamp_936_3(x_7087, 0, 127)) + 1.0))) {
                    self.f_hl_943_4(x_7087, y_7088, (5 + (i_7089 % 4)), [244.0, 252.0, 255.0], 0.5);
                }
                i_7089 = i_7089 + 1;
            }
        }
    }

    fn f_splash_1025(&self) {
        let mut x_7094: i64 = 0;
        let mut y_7095: f64 = f64::NAN;
        let mut i_7096: i64 = 0;
        let mut q_7097: f64 = f64::NAN;
        let mut n_7099: i64 = 0;
        let mut a_7100: f64 = f64::NAN;
        a_7100 = m::max(m::max(self.g_pr_6392.r().d[0].get(), (self.g_pr_6392.r().d[2].get() * 0.4)), (self.g_pr_6392.r().d[3].get() * 0.6));;
        if (a_7100 > 0.05) {
            i_7096 = 0;;
            'l1: while ((i_7096 as f64) < (16.0 * a_7100)) {
                q_7097 = ((self.g_t_6389.get() * 1.9) + self.f_hsh_938_1(((i_7096 as f64) * 2.9)));;
                n_7099 = i64f(m::floor(q_7097));;
                q_7097 = (q_7097 - (n_7099 as f64));;
                x_7094 = i64f(m::floor((self.f_hsh_938_1((((i_7096 as f64) * 7.7) + ((n_7099 as f64) * 1.9))) * 126.0)));;
                y_7095 = ((self.g_DK_6500.get(x_7094) + 1.0) + (i64f(m::floor((self.f_hsh_938_1((((i_7096 as f64) * 3.1) + (n_7099 as f64))) * (62.0 - self.g_DK_6500.get(x_7094))))) as f64));;
                if (q_7097 < 0.5) {
                    self.f_px_942_1((x_7094 - 1), (y_7095 - 1.0), [240.0, 250.0, 255.0], f64::NAN);
                    self.f_px_942_1((x_7094 + 1), (y_7095 - 1.0), [240.0, 250.0, 255.0], f64::NAN);
                } else {
                    self.f_hl_943_1((x_7094 - 1), y_7095, 3, [240.0, 250.0, 255.0], (0.8 * (1.0 - q_7097)));
                }
                i_7096 = i_7096 + 1;
            }
        }
    }

    fn f_slush_1026(&self) {
        let mut x_7101: i64 = 0;
        let mut y_7102: f64 = f64::NAN;
        let mut q_7104: f64 = f64::NAN;
        if (self.g_slu_6406.get() > 0.02) {
            x_7101 = 0;;
            'l1: while (x_7101 < 128) {
                y_7102 = (self.g_DK_6500.get(x_7101) + 1.0);;
                'l2: while (y_7102 < 64.0) {
                    q_7104 = (self.f_n1_949((((x_7101 as f64) / 8.0) + (y_7102 * 0.6)), (70 + (i32f(y_7102) >> (1 & 31)))) + (if (x_7101 > 84) { 0.1 } else { 0.0 }));;
                    if (q_7104 > (1.05 - (self.g_slu_6406.get() * 0.62))) {
                        self.f_px_942_4(x_7101, y_7102, &self.f_R_956((if (q_7104 > (1.2 - (self.g_slu_6406.get() * 0.62))) { [240.0, 246.0, 252.0] } else { [184.0, 200.0, 220.0] }), 0.3), f64::NAN);
                    }
                    y_7102 = y_7102 + 1.0;
                }
                x_7101 = x_7101 + 1;
            }
        }
    }

    fn f_Lx_957_1(&self, x_6642: i64, y_6643: f64) -> f64 {
        return self.f_clamp_936_2((1.08 - (m::sqrt(((((x_6642 - 114) * (x_6642 - 114)) as f64) + (((y_6643 - 40.0) * (y_6643 - 40.0)) * 1.6))) / 62.0)), 0, 1);
    }

    fn f_snowDeck_1027(&self) {
        let mut x_7108: i64 = 0;
        let mut y_7109: f64 = f64::NAN;
        let mut k_7112: i64 = 0;
        if (self.g_cv_6405.get() > 0.02) {
            x_7108 = 0;;
            'l1: while (x_7108 < 128) {
                k_7112 = i64f(m::round((self.g_cv_6405.get() * (((2.5 * self.f_clamp_936_2((((x_7108 - 70) as f64) / 42.0), 0, 1)) * (if (x_7108 > 112) { 0.6 } else { 1.0 })) + (1.2 * self.f_n1_949(((x_7108 as f64) / 7.0), 14))))));;
                y_7109 = (self.g_DK_6500.get(x_7108) - (k_7112 as f64));;
                'l2: while (y_7109 < 64.0) {
                    if ((y_7109 <= self.g_DK_6500.get(x_7108)) || (self.f_n1_949((((x_7108 as f64) / 9.0) + (y_7109 * 0.4)), (80 + (i32f(y_7109) >> (1 & 31)))) < (self.g_cv_6405.get() * 1.2))) {
                        self.f_px_942_4(x_7108, y_7109, &self.f_R_956((if ((y_7109 < (self.g_DK_6500.get(x_7108) + 2.0)) || !tr((y_7109 % 3.0))) { [251.0, 253.0, 255.0] } else { [228.0, 236.0, 250.0] }), (self.f_Lx_957_1(x_7108, y_7109) * 0.7)), f64::NAN);
                    }
                    y_7109 = y_7109 + 1.0;
                }
                x_7108 = x_7108 + 1;
            }
        }
    }

    fn f_hailDeck_1028(&self) {
        let mut x_7115: i64 = 0;
        let mut y_7116: f64 = f64::NAN;
        let mut i_7117: i64 = 0;
        if (self.g_ha_6409.get() > 0.02) {
            i_7117 = 0;;
            'l1: while (i_7117 < 110) {
                if (self.f_hsh_938_1(((i_7117 as f64) * 1.9)) < self.g_ha_6409.get()) {
                    x_7115 = i64f(m::floor((m::pow(self.f_hsh_938_1(((i_7117 as f64) * 5.7)), (if ((i32i(i_7117) & i32i(1)) != 0) { 0.5 } else { 1.0 })) * 126.0)));;
                    y_7116 = ((self.g_DK_6500.get(x_7115) + 1.0) + (i64f(m::floor((m::pow(self.f_hsh_938_1(((i_7117 as f64) * 3.3)), (if ((i_7117 % 3) != 0) { 1.8 } else { 0.8 })) * (62.0 - self.g_DK_6500.get(x_7115))))) as f64));;
                    self.f_rect_941_8(x_7115, y_7116, 2, 1, &(if ((i32i(i_7117) & i32i(3)) != 0) { self.f_R_956([255.0, 255.0, 255.0], 0.4) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
                }
                i_7117 = i_7117 + 1;
            }
        }
    }

    fn f_deck_1022(&self) {
        let mut x_7066: i64 = 0;
        let mut y_7067: f64 = f64::NAN;
        let mut i_7068: i64 = 0;
        let mut q_7069: f64 = f64::NAN;
        let mut c_7070: Arr<f64> = <Arr<f64>>::u();
        let mut L_7071: f64 = f64::NAN;
        let mut e1_7072: Arr<f64> = <Arr<f64>>::u();
        let mut k_7073: i64 = 0;
        let mut a_7074: f64 = f64::NAN;
        let mut D1_7075: [f64; 3] = <[f64; 3]>::u();
        let mut D2_7076: [f64; 3] = <[f64; 3]>::u();
        let mut D3_7077: [f64; 3] = <[f64; 3]>::u();
        let mut sh_7078: [f64; 3] = <[f64; 3]>::u();
        let mut x_2_10100: f64 = f64::NAN;
        let mut y_2_10104: i64 = 0;
        let mut y_4_10106: f64 = f64::NAN;
        let mut y_5_10107: i64 = 0;
        let mut i_3_10111: i64 = 0;
        D1_7075 = [236.0, 180.0, 152.0];
        D2_7076 = [224.0, 164.0, 140.0];
        D3_7077 = [196.0, 136.0, 128.0];
        x_7066 = 0;;
        'l1: while (x_7066 < 128) {
            L_7071 = self.f_Lx_957_0(x_7066, 58);;
            c_7070 = self.f_R_956(D1_7075, L_7071);;
            e1_7072 = self.f_R_956(D3_7077, L_7071);;
            y_7067 = self.g_DK_6500.get(x_7066);;
            'l2: while (y_7067 < 64.0) {
                q_7069 = ((y_7067 - self.g_DK_6500.get(x_7066)) / (66.0 - self.g_DK_6500.get(x_7066)));;
                k_7073 = i64f(m::floor(((q_7069 * 3.4) + (if (x_7066 > 112) { (((x_7066 - 112) as f64) * 0.04) } else { 0.0 }))));;
                self.f_px_942_4(x_7066, y_7067, &(if ((i32i(k_7073) & i32i(1)) != 0) { self.f_R_956(D2_7076, L_7071) } else { c_7070.clone() }), f64::NAN);
                y_7067 = y_7067 + 1.0;
            }
            i_7068 = 1;;
            'l3: while (i_7068 < 4) {
                y_2_10104 = i64f(m::round((self.g_DK_6500.get(x_7066) + (((66.0 - self.g_DK_6500.get(x_7066)) * (i_7068 as f64)) / 3.4))));;
                if (y_2_10104 < 64) {
                    self.f_px_942_2(x_7066, y_2_10104, &e1_7072, 0.7);
                }
                i_7068 = i_7068 + 1;
            }
            self.f_px_942_4(x_7066, self.g_DK_6500.get(x_7066), &self.f_R_956([168.0, 120.0, 128.0], L_7071), f64::NAN);
            x_7066 = x_7066 + 1;
        }
        a_7074 = (0.3 * m::max((self.g_U_6386.get() * self.g_SUN_6399.get()), ((self.g_N_6387.get() * self.g_MOON_6400.get()) * 0.8)));;
        if (a_7074 > 0.02) {
            sh_7078 = (if (self.g_N_6387.get() > 0.5) { [16.0, 24.0, 64.0] } else { [88.0, 36.0, 76.0] });;
            i_3_10111 = 0;;
            'l4: while (i_3_10111 < 8) {
                x_2_10100 = (if (i_3_10111 == 7) { 111.0 } else { self.g_BX_6505.get(i_3_10111) });;
                y_4_10106 = (self.g_DK_6500.getf(x_2_10100) + 1.0);;
                'l5: while (y_4_10106 < 64.0) {
                    self.f_hl_943_5(((x_2_10100 - (i64f(m::round(((y_4_10106 - self.g_DK_6500.getf(x_2_10100)) * (1.1 + ((112.0 - x_2_10100) * 0.012))))) as f64)) - (self.g_S_6388.r().d[18].get() * 2.0)), y_4_10106, 2, sh_7078, a_7074);
                    y_4_10106 = y_4_10106 + 1.0;
                }
                i_3_10111 = i_3_10111 + 1;
            }
        }
        if ((self.g_D_6385.get() * self.g_SUN_6399.get()) > 0.3) {
            y_5_10107 = 57;;
            'l6: while (y_5_10107 < 64) {
                self.f_hl_943_4(0, y_5_10107, 128, [76.0, 48.0, 96.0], ((((0.05 * ((y_5_10107 - 56) as f64)) * self.g_D_6385.get()) * self.g_SUN_6399.get()) * 0.3));
                y_5_10107 = y_5_10107 + 1;
            }
        }
        if (self.g_wet_6408.get() > 0.02) {
            self.f_wetDeck_1023();
        }
        if (self.g_pr_6392.r().d[0].get() > 0.05) {
            self.f_flow_1024();
        }
        if (m::max(m::max(self.g_pr_6392.r().d[0].get(), (self.g_pr_6392.r().d[2].get() * 0.4)), (self.g_pr_6392.r().d[3].get() * 0.6)) > 0.05) {
            self.f_splash_1025();
        }
        if (self.g_slu_6406.get() > 0.02) {
            self.f_slush_1026();
        }
        if (self.g_cv_6405.get() > 0.02) {
            self.f_snowDeck_1027();
        }
        if (self.g_ha_6409.get() > 0.02) {
            self.f_hailDeck_1028();
        }
    }

    fn f_Lx_957_2(&self, x_6642: f64, y_6643: f64) -> f64 {
        return self.f_clamp_936_2((1.08 - (m::sqrt((((x_6642 - 114.0) * (x_6642 - 114.0)) + (((y_6643 - 40.0) * (y_6643 - 40.0)) * 1.6))) / 62.0)), 0, 1);
    }

    fn f_rect_941_11(&self, x_6537: f64, y_6538: f64, w_6539: i64, h_6540: f64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6541 = c_6541.clone();
        let mut x0_6543: f64 = f64::NAN;
        let mut y0_6544: f64 = f64::NAN;
        let mut x1_6545: f64 = f64::NAN;
        let mut y1_6546: f64 = f64::NAN;
        let mut i_6547: f64 = f64::NAN;
        let mut j_6548: f64 = f64::NAN;
        let mut p_6549: f64 = f64::NAN;
        let mut r_6550: f64 = f64::NAN;
        let mut g_6551: f64 = f64::NAN;
        let mut b_6552: f64 = f64::NAN;
        let mut j_2_9840: f64 = f64::NAN;
        let mut i_3_9843: f64 = f64::NAN;
        let mut p_3_9845: f64 = f64::NAN;
        x0_6543 = (i64f(m::floor(x_6537)) as f64);
        y0_6544 = (i64f(m::floor(y_6538)) as f64);
        x1_6545 = (x0_6543 + (w_6539 as f64));
        y1_6546 = (y0_6544 + (i64f(m::ceil(h_6540)) as f64));
        r_6550 = c_6541.get(0);
        g_6551 = c_6541.get(1);
        b_6552 = c_6541.get(2);
        if (x0_6543 < self.g_clip_6.x0_.get()) {
            x0_6543 = self.g_clip_6.x0_.get();;
        }
        if (y0_6544 < self.g_clip_6.y0_.get()) {
            y0_6544 = self.g_clip_6.y0_.get();;
        }
        if (x1_6545 > self.g_clip_6.x1_.get()) {
            x1_6545 = self.g_clip_6.x1_.get();;
        }
        if (y1_6546 > self.g_clip_6.y1_.get()) {
            y1_6546 = self.g_clip_6.y1_.get();;
        }
        if (a_6542.is_nan() || (a_6542 >= 1.0)) {
            j_6548 = y0_6544;;
            'l1: while (j_6548 < y1_6546) {
                i_6547 = x0_6543;; p_6549 = (((j_6548 * 128.0) + x0_6543) * 3.0);;
                'l2: while (i_6547 < x1_6545) {
                    l_g_fb_5.setf(p_6549, r_6550);;
                    l_g_fb_5.setf((p_6549 + 1.0), g_6551);;
                    l_g_fb_5.setf((p_6549 + 2.0), b_6552);;
                    i_6547 = i_6547 + 1.0; p_6549 = (p_6549 + 3.0);;
                }
                j_6548 = j_6548 + 1.0;
            }
        } else {
            if (a_6542 > 0.0) {
                j_2_9840 = y0_6544;;
                'l3: while (j_2_9840 < y1_6546) {
                    i_3_9843 = x0_6543;; p_3_9845 = (((j_2_9840 * 128.0) + x0_6543) * 3.0);;
                    'l4: while (i_3_9843 < x1_6545) {
                        { let t0 = p_3_9845; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6550 - (l_g_fb_5.getif(p_3_9845) as f64)) * a_6542)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9845 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6551 - (l_g_fb_5.getif((p_3_9845 + 1.0)) as f64)) * a_6542)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9845 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6552 - (l_g_fb_5.getif((p_3_9845 + 2.0)) as f64)) * a_6542)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9843 = i_3_9843 + 1.0; p_3_9845 = (p_3_9845 + 3.0);;
                    }
                    j_2_9840 = j_2_9840 + 1.0;
                }
            }
        }
    }

    fn f_rail_1029(&self) {
        let mut i_7122: i64 = 0;
        let mut x_7123: f64 = f64::NAN;
        let mut y_7124: f64 = f64::NAN;
        let mut h_7125: f64 = f64::NAN;
        let mut L_7126: f64 = f64::NAN;
        let mut g_7127: Arr<f64> = <Arr<f64>>::u();
        let mut b_7128: Arr<f64> = <Arr<f64>>::u();
        let mut d_7129: Arr<f64> = <Arr<f64>>::u();
        let mut u_7130: f64 = f64::NAN;
        let mut a_7131: f64 = f64::NAN;
        let mut X_7132: Arr<f64> = <Arr<f64>>::u();
        let mut g_2_10134: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10135: i64 = 0;
        let mut i_3_10136: i64 = 0;
        let mut i_4_10137: i64 = 0;
        let mut x_3_10139: i64 = 0;
        let mut x_4_10140: i64 = 0;
        let mut y_3_10142: f64 = f64::NAN;
        let mut L_3_10145: f64 = f64::NAN;
        let mut u_3_10149: f64 = f64::NAN;
        g_7127 = self.f_R_956([255.0, 240.0, 168.0], 0.2);
        X_7132 = self.g_BX_6505.concat(&(Arr::<f64>::of(vec![118.0, 125.0])));
        i_7122 = 0;;
        'l1: while (i_7122 < X_7132.len()) {
            x_7123 = X_7132.get(i_7122);;
            y_7124 = self.g_RT_6499.getf(x_7123);;
            h_7125 = (self.g_DK_6500.getf(x_7123) - y_7124);;
            L_7126 = self.f_Lx_957_2(x_7123, y_7124);;
            self.f_rect_941_11(x_7123, (y_7124 + 2.0), 2, (h_7125 - 1.0), &self.f_R_956([200.0, 148.0, 72.0], L_7126), f64::NAN);
            self.f_rect_941_9((x_7123 - 1.0), (y_7124 + 4.0), 4, 2.max(i64f(m::round((h_7125 * 0.4)))), &self.f_R_956([255.0, 208.0, 96.0], L_7126), f64::NAN);
            self.f_vl_944_6((x_7123 + 2.0), (y_7124 + 4.0), 2.max(i64f(m::round((h_7125 * 0.4)))), &self.f_R_956([255.0, 244.0, 192.0], L_7126), f64::NAN);
            i_7122 = i_7122 + 1;
        }
        a_7131 = m::max((self.g_U_6386.get() * self.g_SUN_6399.get()), ((self.g_N_6387.get() * self.g_MOON_6400.get()) * 0.6));;
        x_3_10139 = 0;;
        'l2: while (x_3_10139 < 128) {
            L_3_10145 = self.f_Lx_957_0(x_3_10139, 42);;
            g_2_10134 = self.f_R_956([255.0, 240.0, 168.0], L_3_10145);;
            b_7128 = self.f_R_956([255.0, 208.0, 96.0], L_3_10145);;
            d_7129 = self.f_R_956([196.0, 140.0, 80.0], L_3_10145);;
            y_3_10142 = self.g_RT_6499.get(x_3_10139);;
            if (a_7131 > 0.05) {
                u_7130 = (a_7131 * self.f_clamp_936_2((0.15 + ((x_3_10139 as f64) / 90.0)), 0, 1));;
                g_2_10134 = self.f_mix_939(&g_2_10134, &(if (self.g_N_6387.get() > 0.5) { Arr::of(vec![220.0, 232.0, 255.0]) } else { Arr::of(vec![255.0, 240.0, 176.0]) }), u_7130);;
                b_7128 = self.f_mix_939(&b_7128, &(if (self.g_N_6387.get() > 0.5) { Arr::of(vec![144.0, 168.0, 216.0]) } else { Arr::of(vec![255.0, 176.0, 72.0]) }), (u_7130 * 0.6));;
            }
            if (self.g_w1_6391.r().d[5].get() > 0.1) {
                g_2_10134 = self.f_mix_939(&g_2_10134, &Arr::of(vec![255.0, 251.0, 232.0]), (self.g_w1_6391.r().d[5].get() * (0.3 + (0.6 * self.g_fl_6410.get()))));;
            }
            self.f_px_942_4(x_3_10139, y_3_10142, &g_2_10134, f64::NAN);
            self.f_px_942_4(x_3_10139, (y_3_10142 + 1.0), &b_7128, f64::NAN);
            self.f_px_942_4(x_3_10139, (y_3_10142 + 2.0), &d_7129, f64::NAN);
            self.f_px_942_4(x_3_10139, (self.g_DK_6500.get(x_3_10139) - 1.0), &d_7129, f64::NAN);
            if (self.g_slu_6406.get() > 0.02) {
                self.f_px_942_4(x_3_10139, y_3_10142, &self.f_R_956([232.0, 246.0, 255.0], 0.3), (self.g_slu_6406.get() * 0.9));
                if ((x_3_10139 % 3) == 0) {
                    i_2_10135 = i64f(m::round(((self.g_slu_6406.get() * 4.8) * self.f_hsh_938_1(((x_3_10139 as f64) * 1.7)))));;
                    if (i_2_10135 > 1) {
                        self.f_vl_944_4(x_3_10139, (y_3_10142 + 3.0), i_2_10135, &self.f_R_956([232.0, 246.0, 255.0], 0.3), f64::NAN);
                    }
                }
            }
            if (self.g_cv_6405.get() > 0.02) {
                i_3_10136 = i64f(m::round((self.g_cv_6405.get() * ((1.2 + (1.5 * self.f_n1_949(((x_3_10139 as f64) / 8.0), 12))) + (1.4 * self.f_clamp_936_2((((x_3_10139 - 76) as f64) / 34.0), 0, 1))))));;
                if (i_3_10136 > 0) {
                    self.f_vl_944_4(x_3_10139, ((y_3_10142 - (i_3_10136 as f64)) + 1.0), i_3_10136, &self.f_R_956([251.0, 253.0, 255.0], (L_3_10145 * 0.6)), f64::NAN);
                }
            }
            x_3_10139 = x_3_10139 + 1;
        }
        if (self.g_wet_6408.get() > 0.3) {
            i_4_10137 = 0;;
            'l3: while (i_4_10137 < 9) {
                u_3_10149 = (((self.g_t_6389.get() * 0.7) + self.f_hsh_938_1(((i_4_10137 as f64) * 3.1))) % 1.0);;
                x_4_10140 = (6 + (i_4_10137 * 13));;
                if (x_4_10140 < 112) {
                    self.f_px_942_1(x_4_10140, ((self.g_RT_6499.get(x_4_10140) + 3.0) + (i64f(m::floor(((u_3_10149 * u_3_10149) * 9.0))) as f64)), [240.0, 250.0, 255.0], 0.9);
                }
                i_4_10137 = i_4_10137 + 1;
            }
        }
    }

    fn f_scope_1032(&self) {
        let mut b_7148: Arr<f64> = <Arr<f64>>::u();
        let mut d_7149: Arr<f64> = <Arr<f64>>::u();
        let mut hi_7150: Arr<f64> = <Arr<f64>>::u();
        let mut le_7151: Arr<f64> = <Arr<f64>>::u();
        let mut i_7152: i64 = 0;
        let mut y_7153: i64 = 0;
        let mut i_2_10155: i64 = 0;
        b_7148 = self.f_R_956([84.0, 116.0, 168.0], 0.35);
        d_7149 = self.f_R_956([255.0, 208.0, 96.0], 0.4);
        hi_7150 = self.f_R_956([144.0, 180.0, 220.0], 0.35);
        le_7151 = self.f_R_956([140.0, 96.0, 120.0], 0.25);
        self.f_line_946_0(49, 46, 44, 60, &le_7151, f64::NAN);
        self.f_line_946_0(50, 46, 50, 61, &le_7151, f64::NAN);
        self.f_line_946_0(51, 46, 56, 60, &le_7151, f64::NAN);
        self.f_rect_941_0(48, 44, 4, 3, &self.f_R_956([196.0, 140.0, 80.0], 0.3), f64::NAN);
        i_7152 = 0;;
        'l1: while (i_7152 < 14) {
            y_7153 = (44 - (i32i(i_7152) >> (1 & 31)));
            self.f_rect_941_0((43 + i_7152), y_7153, 1, (if (i_7152 > 9) { 4 } else { 3 }), &(if ((i_7152 > 9) || (i_7152 == 5)) { d_7149.clone() } else { b_7148.clone() }), f64::NAN);
            if !((i_7152 > 9) || (i_7152 == 5)) {
                self.f_px_942_2((43 + i_7152), y_7153, &hi_7150, f64::NAN);
            }
            i_7152 = i_7152 + 1;
        }
        self.f_vl_944_0(57, 36, 6, &d_7149, f64::NAN);
        self.f_px_942_2(57, 38, &self.f_R_956([216.0, 244.0, 255.0], 0.4), f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            i_2_10155 = 0;;
            'l2: while (i_2_10155 < 14) {
                self.f_px_942_2((43 + i_2_10155), (43 - (i32i(i_2_10155) >> (1 & 31))), &self.f_R_956([255.0, 255.0, 255.0], 0.3), f64::NAN);
                i_2_10155 = i_2_10155 + 1;
            }
        }
        if (self.g_slu_6406.get() > 0.4) {
            self.f_vl_944_0(46, 47, 3, &self.f_R_956([232.0, 246.0, 255.0], 0.3), f64::NAN);
            self.f_vl_944_0(54, 43, 3, &self.f_R_956([232.0, 246.0, 255.0], 0.3), f64::NAN);
        }
    }

    fn f_coil_1033(&self) {
        let mut c_7154: Arr<f64> = <Arr<f64>>::u();
        let mut d_7155: Arr<f64> = <Arr<f64>>::u();
        let mut h_7156: Arr<f64> = <Arr<f64>>::u();
        let mut x_7157: i64 = 0;
        let mut y_7158: i64 = 0;
        let mut r_7159: f64 = f64::NAN;
        let mut E_7160: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_7161: i64 = 0;
        c_7154 = self.f_R_956((if (self.g_cv_6405.get() > 0.5) { [255.0, 255.0, 255.0] } else { [255.0, 240.0, 200.0] }), 0.6);
        d_7155 = self.f_R_956([192.0, 140.0, 120.0], 0.5);
        h_7156 = self.f_R_956([108.0, 68.0, 96.0], 0.3);
        E_7160 = Arr::<[f64; 2]>::of(vec![[59.0, 60.0], [58.0, 61.0], [57.0, 61.0], [56.0, 62.0], [55.0, 62.0], [54.0, 62.0], [53.0, 61.0], [52.0, 61.0], [51.0, 61.0], [50.0, 62.0]]);
        y_7158 = (-4);;
        'l1: while (y_7158 <= 4) {
            x_7157 = (-7);;
            'l2: while (x_7157 <= 7) {
                'c2: {
                    r_7159 = m::sqrt(((((x_7157 * x_7157) as f64) / 54.0) + (((y_7158 * y_7158) as f64) / 18.5)));;
                    if (r_7159 > 1.0) {
                        break 'c2;
                    }
                    self.f_px_942_2((66 + x_7157), (58 + y_7158), &(if (r_7159 > 0.78) { c_7154.clone() } else { (if (r_7159 > 0.58) { d_7155.clone() } else { (if (r_7159 > 0.34) { c_7154.clone() } else { h_7156.clone() }) }) }), f64::NAN);
                    if ((r_7159 > 0.8) && (y_7158 > 1)) {
                        self.f_px_942_2((66 + x_7157), (59 + y_7158), &d_7155, f64::NAN);
                    }
                }
                x_7157 = x_7157 + 1;
            }
            y_7158 = y_7158 + 1;
        }
        i_7161 = 0;;
        'l3: while (i_7161 < E_7160.len()) {
            self.f_px_942_3(E_7160.at(i_7161)[0], E_7160.at(i_7161)[1], &c_7154, f64::NAN);
            self.f_px_942_3(E_7160.at(i_7161)[0], (E_7160.at(i_7161)[1] + 1.0), &d_7155, f64::NAN);
            i_7161 = i_7161 + 1;
        }
    }

    fn f_disc_945_1(&self, cx_6568: i64, cy_6569: i64, r_6570: i64, c_6571: &Arr<f64>, a_6572: f64) {
        let mut rr_6573: f64 = f64::NAN;
        let mut j_6574: i64 = 0;
        let mut i_6575: i64 = 0;
        rr_6573 = (((r_6570 * r_6570) as f64) + ((r_6570 as f64) * 0.6));
        j_6574 = (-r_6570);;
        'l1: while (j_6574 <= r_6570) {
            i_6575 = r_6570;;
            'l2: while ((((i_6575 * i_6575) + (j_6574 * j_6574)) as f64) > rr_6573) {
                i_6575 = i_6575 - 1;
            }
            self.f_rect_941_0((cx_6568 - i_6575), (cy_6569 + j_6574), ((i_6575 * 2) + 1), 1, &c_6571, a_6572);
            j_6574 = j_6574 + 1;
        }
    }

    fn f_line_946_2(&self, x0_6576: i64, y0_6577: i64, x1_6578: i64, y1_6579: i64, c_6580: [f64; 3], a_6581: f64) {
        let mut dx_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut sx_6584: i64 = 0;
        let mut sy_6585: i64 = 0;
        let mut e_6586: i64 = 0;
        let mut n_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut x0_2_9849: i64 = 0;
        let mut y0_2_9850: i64 = 0;
        let mut x1_2_9851: i64 = 0;
        let mut y1_2_9852: i64 = 0;
        x0_2_9849 = x0_6576;;
        y0_2_9850 = y0_6577;;
        x1_2_9851 = x1_6578;;
        y1_2_9852 = y1_6579;;
        dx_6582 = (x1_2_9851 - x0_2_9849).abs();
        dy_6583 = (-((y1_2_9852 - y0_2_9850).abs()));
        sx_6584 = (if (x0_2_9849 < x1_2_9851) { 1 } else { (-1) });
        sy_6585 = (if (y0_2_9850 < y1_2_9852) { 1 } else { (-1) });
        e_6586 = (dx_6582 + dy_6583);
        n_6587 = 0;
        'l1: loop {
            self.f_px_942_0(x0_2_9849, y0_2_9850, c_6580, a_6581);
            if (((x0_2_9849 == x1_2_9851) && (y0_2_9850 == y1_2_9852)) || ({ let o_ = n_6587; n_6587 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6588 = (2 * e_6586);;
            if (q_6588 >= dy_6583) {
                e_6586 = (e_6586 + dy_6583);;
                x0_2_9849 = (x0_2_9849 + sx_6584);;
            }
            if (q_6588 <= dx_6582) {
                e_6586 = (e_6586 + dx_6582);;
                y0_2_9850 = (y0_2_9850 + sy_6585);;
            }
        }
    }

    fn f_box_1035(&self) {
        let mut x_7172: i64 = 0;
        let mut y_7173: i64 = 0;
        let mut a_7174: f64 = f64::NAN;
        let mut i_7175: i64 = 0;
        let mut c_7176: Arr<f64> = <Arr<f64>>::u();
        let mut d_7177: Arr<f64> = <Arr<f64>>::u();
        let mut h_7178: Arr<f64> = <Arr<f64>>::u();
        let mut b_7179: Arr<f64> = <Arr<f64>>::u();
        let mut g_7180: f64 = f64::NAN;
        let mut w_7181: i64 = 0;
        let mut X_7182: i64 = 0;
        let mut Y_7183: i64 = 0;
        let mut g_2_10165: f64 = f64::NAN;
        let mut a_2_10166: f64 = f64::NAN;
        let mut a_3_10167: f64 = f64::NAN;
        let mut i_2_10168: i64 = 0;
        x_7172 = 97;
        y_7173 = 45;
        c_7176 = self.f_R_956([76.0, 152.0, 164.0], 0.8);
        d_7177 = self.f_R_956([52.0, 112.0, 140.0], 0.8);
        h_7178 = self.f_R_956([148.0, 212.0, 208.0], 0.8);
        b_7179 = self.f_R_956([255.0, 208.0, 96.0], 0.8);
        g_7180 = (self.g_S_6388.r().d[16].get() * 1.6);
        self.f_line_946_0(82, (49 + i64f(m::round((m::sin(self.g_S_6388.r().d[16].get()) * 2.0)))), 99, (56 + i64f(m::round((m::cos(g_7180) * 1.4)))), &self.f_R_956([255.0, 240.0, 192.0], 0.7), f64::NAN);
        self.f_rect_941_0(x_7172, (y_7173 + 1), 12, 15, &c_7176, f64::NAN);
        self.f_rect_941_0(x_7172, (y_7173 + 1), 2, 15, &d_7177, f64::NAN);
        self.f_hl_943_0(x_7172, (y_7173 + 1), 12, &h_7178, f64::NAN);
        self.f_rect_941_0((x_7172 - 1), (y_7173 + 16), 14, 1, &self.f_R_956([44.0, 84.0, 112.0], 0.6), f64::NAN);
        self.f_disc_945_1((x_7172 + 6), (y_7173 + 5), 3, &b_7179, f64::NAN);
        self.f_disc_945_1((x_7172 + 6), (y_7173 + 5), 2, &self.f_R_956([255.0, 248.0, 228.0], 0.9), f64::NAN);
        a_7174 = ((((-2.3) + (1.1 * m::min(1.3, (self.g_S_6388.r().d[3].get() / 14.0)))) + ((0.12 * m::sin((self.g_t_6389.get() * 7.0))) * (0.4 + self.g_WD_6401.get()))) + (0.12 * m::sin((self.g_t_6389.get() * 2.3))));;
        self.f_line_946_2((x_7172 + 6), (y_7173 + 5), ((x_7172 + 6) + i64f(m::round((m::cos(a_7174) * 2.2)))), ((y_7173 + 5) + i64f(m::round((m::sin(a_7174) * 2.2)))), [192.0, 56.0, 72.0], f64::NAN);
        i_7175 = 0;;
        'l1: while (i_7175 < 6) {
            a_2_10166 = (g_7180 + (((i_7175 as f64) * 6.283185307179586) / 6.0));;
            self.f_px_942_2(i64f(m::round((((x_7172 + 5) as f64) + (m::cos(a_2_10166) * 3.0)))), i64f(m::round((((y_7173 + 12) as f64) + (m::sin(a_2_10166) * 3.0)))), &b_7179, f64::NAN);
            i_7175 = i_7175 + 1;
        }
        self.f_disc_945_1((x_7172 + 5), (y_7173 + 12), 2, &b_7179, f64::NAN);
        self.f_px_942_2((x_7172 + 5), (y_7173 + 12), &d_7177, f64::NAN);
        self.f_vl_944_0((x_7172 + 10), (y_7173 - 3), 4, &self.f_R_956([200.0, 148.0, 72.0], 0.7), f64::NAN);
        self.f_rect_941_0((x_7172 + 9), (y_7173 - 4), 3, 1, &b_7179, f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            self.f_hl_943_0(x_7172, y_7173, 9, &self.f_R_956([255.0, 255.0, 255.0], 0.5), f64::NAN);
            self.f_hl_943_0((x_7172 + 1), (y_7173 - 1), 6, &self.f_R_956([255.0, 255.0, 255.0], 0.5), f64::NAN);
        }
        a_3_10167 = ((self.g_t_6389.get() + 6.0) % 15.0);;
        if (a_3_10167 < 3.2) {
            i_2_10168 = 0;;
            'l2: while (i_2_10168 < 6) {
                'c2: {
                    g_2_10165 = (a_3_10167 - ((i_2_10168 as f64) * 0.12));;
                    if ((g_2_10165 < 0.0) || (g_2_10165 > 2.6)) {
                        break 'c2;
                    }
                    w_7181 = (2 + i64f(m::round((g_2_10165 * 2.4))));
                    X_7182 = i64f(m::round(((((x_7172 + 10) as f64) - ((g_2_10165 * g_2_10165) * (4.0 + (self.g_WD_6401.get() * 8.0)))) - (i_2_10168 as f64))));
                    Y_7183 = i64f(m::round(((((y_7173 - 5) as f64) - (g_2_10165 * 8.0)) - (((i32i(i_2_10168) & i32i(1)) * 2) as f64))));
                    self.f_hl_943_4(X_7182, Y_7183, w_7181, [255.0, 255.0, 255.0], (0.75 * (1.0 - (g_2_10165 / 2.6))));
                    self.f_hl_943_0((X_7182 - 1), (Y_7183 + 1), ((w_7181 - 1) + (i_2_10168 % 3)), &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7), (0.75 * (1.0 - (g_2_10165 / 2.6))));
                }
                i_2_10168 = i_2_10168 + 1;
            }
        }
    }

    fn f_line_946_3(&self, x0_6576: i64, y0_6577: i64, x1_6578: f64, y1_6579: f64, c_6580: &Arr<f64>, a_6581: f64) {
        let mut dx_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut sx_6584: i64 = 0;
        let mut sy_6585: i64 = 0;
        let mut e_6586: i64 = 0;
        let mut n_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut x0_2_9849: i64 = 0;
        let mut y0_2_9850: i64 = 0;
        let mut x1_2_9851: i64 = 0;
        let mut y1_2_9852: i64 = 0;
        x0_2_9849 = x0_6576;;
        y0_2_9850 = y0_6577;;
        x1_2_9851 = i64f(m::round(x1_6578));;
        y1_2_9852 = i64f(m::round(y1_6579));;
        dx_6582 = (x1_2_9851 - x0_2_9849).abs();
        dy_6583 = (-((y1_2_9852 - y0_2_9850).abs()));
        sx_6584 = (if (x0_2_9849 < x1_2_9851) { 1 } else { (-1) });
        sy_6585 = (if (y0_2_9850 < y1_2_9852) { 1 } else { (-1) });
        e_6586 = (dx_6582 + dy_6583);
        n_6587 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9849, y0_2_9850, &c_6580, a_6581);
            if (((x0_2_9849 == x1_2_9851) && (y0_2_9850 == y1_2_9852)) || ({ let o_ = n_6587; n_6587 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6588 = (2 * e_6586);;
            if (q_6588 >= dy_6583) {
                e_6586 = (e_6586 + dy_6583);;
                x0_2_9849 = (x0_2_9849 + sx_6584);;
            }
            if (q_6588 <= dx_6582) {
                e_6586 = (e_6586 + dx_6582);;
                y0_2_9850 = (y0_2_9850 + sy_6585);;
            }
        }
    }

    fn f_wheel_1034(&self) {
        let mut i_7162: i64 = 0;
        let mut a_7163: f64 = f64::NAN;
        let mut x_7164: i64 = 0;
        let mut y_7165: i64 = 0;
        let mut q_7166: f64 = f64::NAN;
        let mut c_7167: Arr<f64> = <Arr<f64>>::u();
        let mut d_7168: Arr<f64> = <Arr<f64>>::u();
        let mut g_7169: Arr<f64> = <Arr<f64>>::u();
        let mut hi_7170: Arr<f64> = <Arr<f64>>::u();
        let mut w_7171: [f64; 2] = <[f64; 2]>::u();
        let mut i_2_10159: i64 = 0;
        let mut i_3_10160: i64 = 0;
        let mut i_4_10161: i64 = 0;
        let mut a_3_10163: f64 = f64::NAN;
        x_7164 = 80;
        y_7165 = 46;
        q_7166 = self.g_S_6388.r().d[16].get();
        c_7167 = self.f_R_956([232.0, 148.0, 112.0], 0.7);
        d_7168 = self.f_R_956([168.0, 92.0, 92.0], 0.7);
        g_7169 = self.f_R_956([255.0, 224.0, 128.0], 0.7);
        hi_7170 = self.f_R_956([255.0, 192.0, 156.0], 0.8);
        self.f_rect_941_0((x_7164 - 1), y_7165, 4, 15, &self.f_R_956([140.0, 96.0, 136.0], 0.6), f64::NAN);
        self.f_vl_944_0((x_7164 + 2), y_7165, 15, &self.f_R_956([184.0, 136.0, 168.0], 0.6), f64::NAN);
        self.f_rect_941_0((x_7164 - 4), 60, 10, 2, &self.f_R_956([108.0, 76.0, 120.0], 0.6), f64::NAN);
        self.f_hl_943_0((x_7164 - 4), 60, 10, &self.f_R_956([164.0, 124.0, 160.0], 0.6), f64::NAN);
        i_7162 = 0;;
        'l1: while (i_7162 < 8) {
            a_7163 = (q_7166 + (((i_7162 as f64) * 6.283185307179586) / 8.0));;
            self.f_line_946_3(x_7164, y_7165, ((x_7164 as f64) + (m::cos(a_7163) * 10.4)), ((y_7165 as f64) + (m::sin(a_7163) * 12.4)), &d_7168, f64::NAN);
            w_7171 = [(i64f(m::round(((x_7164 as f64) + (m::cos(a_7163) * 11.0)))) as f64), (i64f(m::round(((y_7165 as f64) + (m::sin(a_7163) * 13.0)))) as f64)];;
            self.f_px_942_3(w_7171[0], w_7171[1], &g_7169, f64::NAN);
            i_7162 = i_7162 + 1;
        }
        i_2_10159 = 0;;
        'l2: while (i_2_10159 < 72) {
            a_3_10163 = (((i_2_10159 as f64) / 72.0) * 6.283185307179586);;
            self.f_px_942_2(i64f(m::round(((x_7164 as f64) + (m::cos(a_3_10163) * 8.5)))), i64f(m::round(((y_7165 as f64) + (m::sin(a_3_10163) * 10.0)))), &(if ((a_3_10163 > 3.141592653589793) && (a_3_10163 < (6.283185307179586 - 0.3))) { hi_7170.clone() } else { c_7167.clone() }), f64::NAN);
            self.f_px_942_2(i64f(m::round(((x_7164 as f64) + (m::cos(a_3_10163) * 7.5)))), i64f(m::round(((y_7165 as f64) + (m::sin(a_3_10163) * 9.0)))), &d_7168, f64::NAN);
            i_2_10159 = i_2_10159 + 1;
        }
        self.f_rect_941_0((x_7164 - 1), (y_7165 - 1), 3, 3, &g_7169, f64::NAN);
        self.f_px_942_2(x_7164, y_7165, &d_7168, f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            i_3_10160 = (-5);;
            'l3: while (i_3_10160 <= 5) {
                self.f_vl_944_0((x_7164 + i_3_10160), ((y_7165 - i64f(m::round((10.0 * m::sqrt((1.0 - (((i_3_10160 * i_3_10160) as f64) / 76.0))))))) - 1), 2, &self.f_R_956([255.0, 255.0, 255.0], 0.5), f64::NAN);
                i_3_10160 = i_3_10160 + 1;
            }
        }
        if (self.g_slu_6406.get() > 0.4) {
            i_4_10161 = (-4);;
            'l4: while (i_4_10161 <= 4) {
                self.f_vl_944_0((x_7164 + i_4_10161), ((y_7165 + i64f(m::round((10.0 * m::sqrt((1.0 - (((i_4_10161 * i_4_10161) as f64) / 76.0))))))) + 1), (2 + (i32i(i_4_10161) & i32i(1))), &self.f_R_956([232.0, 246.0, 255.0], 0.4), f64::NAN);
                i_4_10161 = (i_4_10161 + 4);;
            }
        }
    }

    fn f_line_946_4(&self, x0_6576: i64, y0_6577: i64, x1_6578: f64, y1_6579: i64, c_6580: &Arr<f64>, a_6581: f64) {
        let mut dx_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut sx_6584: i64 = 0;
        let mut sy_6585: i64 = 0;
        let mut e_6586: i64 = 0;
        let mut n_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut x0_2_9849: i64 = 0;
        let mut y0_2_9850: i64 = 0;
        let mut x1_2_9851: i64 = 0;
        let mut y1_2_9852: i64 = 0;
        x0_2_9849 = x0_6576;;
        y0_2_9850 = y0_6577;;
        x1_2_9851 = i64f(m::round(x1_6578));;
        y1_2_9852 = y1_6579;;
        dx_6582 = (x1_2_9851 - x0_2_9849).abs();
        dy_6583 = (-((y1_2_9852 - y0_2_9850).abs()));
        sx_6584 = (if (x0_2_9849 < x1_2_9851) { 1 } else { (-1) });
        sy_6585 = (if (y0_2_9850 < y1_2_9852) { 1 } else { (-1) });
        e_6586 = (dx_6582 + dy_6583);
        n_6587 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9849, y0_2_9850, &c_6580, a_6581);
            if (((x0_2_9849 == x1_2_9851) && (y0_2_9850 == y1_2_9852)) || ({ let o_ = n_6587; n_6587 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6588 = (2 * e_6586);;
            if (q_6588 >= dy_6583) {
                e_6586 = (e_6586 + dy_6583);;
                x0_2_9849 = (x0_2_9849 + sx_6584);;
            }
            if (q_6588 <= dx_6582) {
                e_6586 = (e_6586 + dx_6582);;
                y0_2_9850 = (y0_2_9850 + sy_6585);;
            }
        }
    }

    fn f_hl_943_6(&self, x_6558: i64, y_6559: f64, w_6560: i64, c_6561: &Arr<f64>, a_6562: f64) {
        self.f_rect_941_8(x_6558, y_6559, w_6560, 1, &c_6561, a_6562);
    }

    fn f_prow_1030(&self) {
        let mut c_7133: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7134: Arr<f64> = <Arr<f64>>::u();
        let mut y_7135: i64 = 0;
        let mut a_7136: f64 = f64::NAN;
        let mut L_7137: f64 = f64::NAN;
        let mut x_7138: i64 = 0;
        c_7133 = self.f_R_956([192.0, 124.0, 116.0], 0.7);
        c2_7134 = self.f_R_956([140.0, 84.0, 104.0], 0.6);
        L_7137 = self.g_LMP_6396.get();
        self.f_line_946_0(113, 37, 127, 30, &self.f_R_956([216.0, 148.0, 140.0], 0.8), f64::NAN);
        self.f_line_946_0(113, 38, 127, 31, &c_7133, f64::NAN);
        self.f_line_946_0(113, 39, 127, 32, &c2_7134, f64::NAN);
        self.f_line_946_0(112, 45, 125, 33, &self.f_R_956([168.0, 120.0, 136.0], 0.4), f64::NAN);
        self.f_rect_941_0(110, 36, 5, 13, &c_7133, f64::NAN);
        self.f_rect_941_0(110, 36, 2, 13, &c2_7134, f64::NAN);
        self.f_vl_944_0(114, 36, 13, &self.f_R_956([232.0, 168.0, 152.0], 0.8), f64::NAN);
        self.f_rect_941_0(109, 34, 7, 2, &self.f_R_956([255.0, 208.0, 96.0], 0.8), f64::NAN);
        self.f_hl_943_0(109, 34, 7, &self.f_R_956([255.0, 244.0, 192.0], 0.8), f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            self.f_hl_943_0(109, 33, 7, &self.f_R_956([255.0, 255.0, 255.0], 0.4), f64::NAN);
            self.f_line_946_0(116, 35, 127, 29, &self.f_R_956([255.0, 255.0, 255.0], 0.4), f64::NAN);
        }
        self.f_rect_941_0(110, 30, 4, 4, &self.f_R_956([216.0, 160.0, 72.0], 0.6), f64::NAN);
        self.f_hl_943_0(110, 30, 4, &self.f_R_956([255.0, 240.0, 168.0], 0.6), f64::NAN);
        self.f_rect_941_0(109, 30, 1, 4, &self.f_mix_939(&self.f_R_956([200.0, 236.0, 240.0], 0.3), &Arr::of(vec![255.0, 251.0, 224.0]), self.g_S_6388.r().d[19].get()), f64::NAN);
        if (self.g_S_6388.r().d[19].get() > 0.05) {
            self.f_glow_947_2(109, 32, 6, [255.0, 232.0, 168.0], ((0.5 * self.g_S_6388.r().d[19].get()) * (1.0 - (0.7 * self.g_D_6385.get()))));
        }
        a_7136 = (((((self.g_WD_6401.get() * 0.3) + (self.g_w1_6391.r().d[0].get() * 0.2)) * m::sin((self.g_t_6389.get() * 1.9))) + (0.07 * m::sin((self.g_t_6389.get() * 1.1)))) - (self.g_WD_6401.get() * 0.12));;
        x_7138 = i64f(m::round((122.0 + (m::sin(a_7136) * 9.0))));;
        y_7135 = 36;;
        self.f_line_946_4(122, 33, (x_7138 as f64), (y_7135 - 1), &self.f_R_956([108.0, 76.0, 104.0], 0.5), f64::NAN);
        if (L_7137 > 0.03) {
            self.f_glow_947_1((x_7138 as f64), (y_7135 + 3), 15, [255.0, 152.0, 56.0], ((0.44 * L_7137) * (1.0 - ((0.6 * self.g_w1_6391.r().d[3].get()) * self.g_D_6385.get()))));
        }
        self.f_hl_943_0((x_7138 - 1), (y_7135 - 1), 3, &self.f_R_956([200.0, 148.0, 72.0], 0.8), f64::NAN);
        self.f_hl_943_6((x_7138 - 2), (y_7135 as f64), 5, &self.f_R_956([255.0, 208.0, 96.0], 0.8), f64::NAN);
        self.f_rect_941_0((x_7138 - 2), (y_7135 + 1), 5, 5, &self.f_mix_939(&self.f_A_955_0([200.0, 236.0, 240.0]), &Arr::of(vec![255.0, 240.0, 180.0]), self.f_clamp_936_1((L_7137 * 2.0), 0.0, 1.0)), f64::NAN);
        if (L_7137 > 0.1) {
            self.f_rect_941_2((x_7138 - 1), (y_7135 + 2), 3, 3, [255.0, 255.0, 255.0], L_7137);
        }
        self.f_hl_943_0((x_7138 - 2), (y_7135 + 6), 5, &self.f_R_956([255.0, 208.0, 96.0], 0.8), f64::NAN);
        if (self.g_cv_6405.get() > 0.4) {
            self.f_hl_943_0((x_7138 - 2), (y_7135 - 1), 5, &self.f_R_956([255.0, 255.0, 255.0], 0.6), f64::NAN);
        }
        self.g_LMX_6413.set((x_7138 as f64));;
        self.g_LMY_6414.set((y_7135 as f64));;
    }

    fn f_onDeck_1017(&self) {
        let mut i_7024: i64 = 0;
        let mut q_7025: f64 = f64::NAN;
        let mut n_7026: i64 = 0;
        let mut x_7027: f64 = f64::NAN;
        let mut y_7028: f64 = f64::NAN;
        let mut a_7029: f64 = f64::NAN;
        let mut j_7030: i64 = 0;
        let mut v_7031: f64 = f64::NAN;
        let mut sf_7032: f64 = f64::NAN;
        let mut a_2_10061: f64 = f64::NAN;
        let mut i_2_10062: i64 = 0;
        let mut q_3_10064: f64 = f64::NAN;
        let mut q_4_10065: f64 = f64::NAN;
        let mut n_3_10067: i64 = 0;
        let mut x_3_10069: f64 = f64::NAN;
        let mut y_3_10071: f64 = f64::NAN;
        let mut j_2_10072: f64 = f64::NAN;
        let mut j_3_10073: f64 = f64::NAN;
        a_7029 = self.g_pr_6392.r().d[1].get();;
        i_7024 = 0;;
        'l1: while ((i_7024 as f64) < (12.0 * a_7029)) {
            q_7025 = (self.f_hsh_938_1(((i_7024 as f64) * 4.9)) + (self.g_t_6389.get() * 0.13));;
            n_7026 = i64f(m::floor(q_7025));;
            q_7025 = (q_7025 - (n_7026 as f64));;
            x_7027 = ((70.0 + (self.f_hsh_938_1((((i_7024 as f64) * 8.7) + (n_7026 as f64))) * 62.0)) - (q_7025 * 16.0));;
            y_7028 = (16.0 + (q_7025 * (self.g_DK_6500.clone().get(self.f_clamp_936_3(i64f(m::round(x_7027)), 0, 127)) - 10.0)));;
            self.f_rect_941_2(i64f(m::round(x_7027)), i64f(m::round(y_7028)), (if ((i32i(i_7024) & i32i(1)) != 0) { 1 } else { 2 }), (if ((i32i(i_7024) & i32i(1)) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            i_7024 = i_7024 + 1;
        }
        a_2_10061 = self.g_pr_6392.r().d[5].get();;
        i_2_10062 = 0;;
        'l2: while ((i_2_10062 as f64) < (44.0 * a_2_10061)) {
            'c2: {
                q_3_10064 = ((self.g_t_6389.get() * 0.72) + self.f_hsh_938_1(((i_2_10062 as f64) * 4.7)));;
                n_3_10067 = i64f(m::floor(q_3_10064));;
                q_4_10065 = ((q_3_10064 - (n_3_10067 as f64)) / 0.72);;
                x_3_10069 = (self.f_hsh_938_1((((i_2_10062 as f64) * 7.3) + ((n_3_10067 as f64) * 2.1))) * 128.0);;
                j_7030 = self.f_clamp_936_3(i64f(m::round(x_3_10069)), 0, 127);;
                sf_7032 = (if ((i_2_10062 % 5) == 0) { (self.g_RT_6499.get(j_7030) - 2.0) } else { ((self.g_DK_6500.get(j_7030) + 1.0) + (i64f(m::floor((self.f_hsh_938_0(((i_2_10062 * 3) + n_3_10067)) * (62.0 - self.g_DK_6500.get(j_7030))))) as f64)) });;
                v_7031 = (self.f_hsh_938_0((i_2_10062 + (n_3_10067 * 5))) - 0.6);;
                if (q_4_10065 < 0.4) {
                    y_3_10071 = (sf_7032 - ((0.4 - q_4_10065) * 130.0));;
                    x_3_10069 = (x_3_10069 + ((0.4 - q_4_10065) * 24.0));;
                } else {
                    if (q_4_10065 < 0.85) {
                        j_2_10072 = ((q_4_10065 - 0.4) / 0.45);;
                        y_3_10071 = (sf_7032 - (m::sin((j_2_10072 * 3.141592653589793)) * 9.0));;
                        x_3_10069 = (x_3_10069 + ((v_7031 * 14.0) * j_2_10072));;
                    } else {
                        j_3_10073 = ((q_4_10065 - 0.85) / 0.54);;
                        y_3_10071 = (sf_7032 - (m::max(0.0, m::sin(((j_3_10073 * 2.0) * 3.141592653589793))) * 3.0));;
                        x_3_10069 = (x_3_10069 + (v_7031 * (14.0 + (7.0 * j_3_10073))));;
                    }
                }
                if (y_3_10071 < self.g_EY_6498.clone().get(self.f_clamp_936_3(i64f(m::round(x_3_10069)), 0, 127))) {
                    break 'c2;
                }
                self.f_rect_941_2(i64f(m::round(x_3_10069)), i64f(m::round(y_3_10071)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            }
            i_2_10062 = i_2_10062 + 1;
        }
    }

    fn f_paint_1048(&self) {
        let mut i_7219: i64 = 0;
        let mut y_7220: i64 = 0;
        let mut i_2_10197: i64 = 0;
        self.f_luts_985();
        self.f_cloudTones_995();
        self.f_sky_1004();
        self.f_ridge_1005();
        self.f_land_987();
        if (self.g_WD_6401.get() > 0.45) {
            self.f_caps_993();
        }
        if (self.g_S_6388.r().d[26].get() > 0.01) {
            self.f_shades_1001();
        }
        i_7219 = 0;;
        'l1: while (i_7219 < 5) {
            self.f_things_990((if (i_7219 != 0) { (vg(&self.g_FQ_6472, (i_7219 - 1)) + ((if (i_7219 > 1) { 2 } else { 0 }) as f64)) } else { 0.0 }), (if (i_7219 < 4) { (vg(&self.g_FQ_6472, i_7219) + ((if (i_7219 != 0) { 2 } else { 0 }) as f64)) } else { 60.0 }));
            self.f_bank_996(i_7219);
            i_7219 = i_7219 + 1;
        }
        self.f_rainbow_1006();
        if (self.g_S_6388.r().d[26].get() > 0.01) {
            i_2_10197 = 0;;
            'l2: while (i_2_10197 < 6) {
                self.f_island_999(vg(&([5.0, 3.0, 4.0, 2.0, 0.0, 1.0]), i_2_10197));
                i_2_10197 = i_2_10197 + 1;
            }
        }
        if ((self.g_w1_6391.r().d[6].get() + self.g_w1_6391.r().d[0].get()) > 0.05) {
            self.f_rags_1015();
        }
        self.f_other_1007();
        self.f_beam_1031();
        self.f_falling_1016();
        self.f_geese_1011();
        self.f_plunge_1014();
        self.f_drips_1018();
        self.f_engine_1013();
        self.f_bag_1020();
        self.f_ropes_1021();
        self.f_deck_1022();
        self.f_rail_1029();
        self.f_scope_1032();
        self.f_coil_1033();
        self.f_box_1035();
        self.f_wheel_1034();
        self.f_prow_1030();
        self.f_onDeck_1017();
        if (self.g_S_6388.r().d[23].get() > 0.02) {
            y_7220 = 0;;
            'l3: while (y_7220 < 64) {
                self.f_hl_943_0(0, y_7220, 128, &self.f_mix_939(&self.g_SK_6393.r().get(2), &Arr::of(vec![255.0, 248.0, 224.0]), (0.5 * self.g_D_6385.get())), ((self.g_S_6388.r().d[23].get() * 0.24) * (1.0 - (self.g_N_6387.get() * 0.4))));
                y_7220 = y_7220 + 1;
            }
        }
    }

    fn f_anon_1051(&self, c_7225: &R<S8>, o_7226: &R<S0>) {
        let mut pg_7227: Sym = Sym(0);
        let mut first_7228: bool = false;
        let mut hr_7229: f64 = f64::NAN;
        pg_7227 = { let t0 = o_7226.page_.get(); if t0.some() { t0 } else { (if (o_7226.wx_.get() == Sym(136)) { (if (o_7226.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7226.wx_.get() }) } };
        first_7228 = !(c_7225.st_.r().jad3_.get()).some();
        hr_7229 = { let t1 = self.g_HOUR_6381.dg(o_7226.tod_.get()); if tr(t1) { t1 } else { 0.0 } };
        if !self.g_SC_6382.dg(pg_7227).some() {
            pg_7227 = Sym(136);;
        }
        self.g_t_6389.set(c_7225.t_.get());;
        self.g_dt_6390.set(m::min(0.1, { let t2 = c_7225.dt_.get(); if tr(t2) { t2 } else { 0.0 } }));;
        if !self.g_GM_6435.get().some() {
            self.f_build_981();
        }
        if first_7228 {
            { let t3 = c_7225.st_.get(); let t4 = self.f_fresh_1036(pg_7227, hr_7229); t3.jad3_.set(t4); };
        }
        self.g_S_6388.set(c_7225.st_.r().jad3_.get());;
        self.f_weather_1038(pg_7227, hr_7229, first_7228);
        self.f_fly_1047(pg_7227, hr_7229, first_7228);
        self.f_paint_1048();
    }

    fn f___frame_1053(&self, op_7231: f64, t_7232: f64, dt_7233: f64, tod_7234: Sym, wx_7235: Sym, wind_7236: f64, page_7237: Sym, haze_7238: f64, lights_7239: bool, k_7240: f64, tt_7241: f64, p_7242: f64) {
        let mut o_7243: R<S0> = <R<S0>>::u();
        let mut a_7244: R<S1> = <R<S1>>::u();
        let mut q_7245: R<S2> = <R<S2>>::u();
        let mut q_2_10199: R<S2> = <R<S2>>::u();
        let mut q_4_10201: R<S2> = <R<S2>>::u();
        let mut a_2_10202: R<S1> = <R<S1>>::u();
        let mut a_3_10203: R<S1> = <R<S1>>::u();
        let mut a_4_10204: R<S1> = <R<S1>>::u();
        if (op_7231 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jad3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7243 = R::new(S0 { tod_: Cell::new(tod_7234), wx_: Cell::new(wx_7235), wind_: Cell::new(wind_7236), haze_: Cell::new(haze_7238), lights_: Cell::new(lights_7239), future_: Cell::new(wx_7235), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7237) });
        self.g___c_308.t_.set(t_7232);;
        self.g___c_308.dt_.set(dt_7233);;
        if (op_7231 == 1.0) {
            q_7245 = self.f_evCtx_154(&o_7243, &self.g___c_308);;
            a_7244 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7240)), t0_: Cell::new(t_7232), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7241), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7244.clone());;
            if (a_7244.d_.r().start_.get()).some() {
                self.call0((a_7244.d_.r().start_.get()), &a_7244.clone(), &q_7245.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7244.skip_.get());;
            self.g___dur_311.set(a_7244.dur_.get());;
            if a_7244.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7231 == 2.0) {
            a_2_10202 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10202.clone().some() {
                a_2_10202.tt_.set(tt_7241);;
                a_2_10202.p_.set(p_7242);;
                if (a_2_10202.d_.r().draw_.get()).some() {
                    q_2_10199 = self.f_evCtx_154(&o_7243, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10202.d_.r().draw_.get()), &a_2_10202.clone(), &q_2_10199.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7231 == 3.0) {
            a_3_10203 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10203.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10203.d_.r().end_.get()).some() {
                    q_4_10201 = self.f_evCtx_154(&o_7243, &self.g___c_308);;
                    self.call2((a_3_10203.d_.r().end_.get()), &a_3_10203.clone(), &q_4_10201.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10204 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10204.clone().some() {
            a_4_10204.tt_.set(tt_7241);;
            a_4_10204.p_.set(p_7242);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1051(&self.g___c_308, &o_7243);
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

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7352: i64 = 0;
        let mut y_2_7353: i64 = 0;
        let mut c_2_7354: [f64; 3] = <[f64; 3]>::u();
        x_2_7352 = x_367;;
        y_2_7353 = y_368;;
        if (((((x_2_7352 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7352 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7353 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7353 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7354 = self.f_C_1_1(c_369);;
        i_371 = (((y_2_7353 * 128) + x_2_7352) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7354[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_7354[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_7354[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7354[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7354[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7354[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: [f64; 3], a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7749: i64 = 0;
        let mut y_2_7750: i64 = 0;
        x_2_7749 = i64f(m::floor(x_1316));;
        y_2_7750 = i64f(m::floor(y_1317));;
        if ((((x_2_7749 < 0) || (y_2_7750 < 0)) || (x_2_7749 >= 128)) || (y_2_7750 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7750 * 128) + x_2_7749)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7749, y_2_7750, col_1318, a_1319);
    }

    fn f_anon_1050(&self, e_7222: &R<S1>) {
        let mut a_7223: f64 = f64::NAN;
        let mut i_7224: i64 = 0;
        a_7223 = self.f_env_151(e_7222.p_.get(), 0.15, 0.6);
        i_7224 = 0;;
        'l1: while (i_7224 < 12) {
            self.f_ep_141(((76.0 + (e_7222.p_.get() * 40.0)) - (i_7224 as f64)), ((13.0 + (e_7222.p_.get() * 6.0)) - ((i_7224 as f64) * 0.2)), (if (i_7224 < 2) { [255.0, 255.0, 255.0] } else { [184.0, 200.0, 255.0] }), (a_7223 * (1.0 - ((i_7224 as f64) / 12.0))));
            i_7224 = i_7224 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1050 => { self.f_anon_1050(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1039(&self, e_7203: &R<S21>) -> f64 {
        return e_7203.w_.get();
    }

    fn f_anon_1040(&self, e_7204: &R<S21>) -> f64 {
        return e_7204.z_.get();
    }

    fn f_anon_1041(&self, e_7205: &R<S21>) -> f64 {
        return e_7205.u_.get();
    }

    fn f_anon_1042(&self, e_7206: &R<S21>) -> f64 {
        return e_7206.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S21>) -> f64 {
        match f_ {
            1039 => self.f_anon_1039(a0_),
            1040 => self.f_anon_1040(a0_),
            1041 => self.f_anon_1041(a0_),
            1042 => self.f_anon_1042(a0_),
            _ => undef_fn(f_),
        }
    }
}
