// Converted from the JS world "greatswell" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("greatswell.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("gulls", 900.0, 14.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    d_: JC<R<S10>>,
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
    wk_: JC<R<S7>>,
    gsw_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), gsw_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    wind_: Cell<f64>,
    dr_: Cell<f64>,
    sw_: Cell<f64>,
    fl_: Cell<f64>,
    p_: JC<Arr<f64>>,
    acc_: Cell<f64>,
    rp_: JC<Arr<f64>>,
    sm_: JC<Arr<f64>>,
    smt_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    sa_: Cell<f64>,
    rot_: Cell<f64>,
    cr_: Cell<f64>,
    hot_: Cell<f64>,
    tw_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S8 {
    /// p fl D dv amp nw kd th tk t n moon lp sn ice pile fz fa fx f0 junk cx cs bow bt burst ba bx hit ha wet wr bend bk m F K jsl
    d: [Cell<f64>; 38],
    x: Extra<f64>,
    R_: JC<Ta<u8>>,
    v_: JC<Ta<f64>>,
    g_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    ns_: JC<Ta<f64>>,
    sun_: JC<Arr<f64>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    padsn_: JC<Arr<f64>>,
    clump_: JC<Arr<Arr<f64>>>,
    out_: JC<Arr<Arr<f64>>>,
    inn_: JC<Arr<Arr<f64>>>,
    cr_: JC<Arr<f64>>,
    sfr_: JC<R<S16>>,
    pX_: JC<Arr<[f64; 2]>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), R_: Ld::ld(r), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), hv_: Ld::ld(r), ns_: Ld::ld(r), sun_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), padsn_: Ld::ld(r), clump_: Ld::ld(r), out_: Ld::ld(r), inn_: Ld::ld(r), cr_: Ld::ld(r), sfr_: Ld::ld(r), pX_: Ld::ld(r) } } }
static K_S8: [Sym; 38] = [Sym(114), Sym(204), Sym(70), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(118), Sym(112), Sym(211), Sym(212), Sym(143), Sym(144), Sym(145), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(111), Sym(72), Sym(77), Sym(146)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 114 => Some(0), 204 => Some(1), 70 => Some(2), 205 => Some(3), 206 => Some(4), 207 => Some(5), 208 => Some(6), 209 => Some(7), 210 => Some(8), 118 => Some(9), 112 => Some(10), 211 => Some(11), 212 => Some(12), 143 => Some(13), 144 => Some(14), 145 => Some(15), 213 => Some(16), 214 => Some(17), 215 => Some(18), 216 => Some(19), 217 => Some(20), 218 => Some(21), 219 => Some(22), 220 => Some(23), 221 => Some(24), 222 => Some(25), 223 => Some(26), 224 => Some(27), 225 => Some(28), 226 => Some(29), 227 => Some(30), 228 => Some(31), 229 => Some(32), 230 => Some(33), 111 => Some(34), 72 => Some(35), 77 => Some(36), 146 => Some(37), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S29>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S10 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S11 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S12 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S7>>,
    el_: Cell<f64>,
    sky_: JC<Arr<[f64; 3]>>,
    sunA_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    dayF_: Cell<f64>,
    nightF_: Cell<f64>,
    duskF_: Cell<f64>,
    wind_: Cell<f64>,
    wf_: Cell<f64>,
    dr_: Cell<f64>,
    sw_: Cell<f64>,
    fl_: Cell<f64>,
    wx_: Cell<Sym>,
    rain_: Cell<bool>,
    snow_: Cell<bool>,
    storm_: Cell<bool>,
    cloudy_: Cell<bool>,
    lights_: Cell<bool>,
    haze_: Cell<f64>,
    future_: Cell<Sym>,
    sa_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S13>>; 3],
    x: Extra<R<S13>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S13> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S13>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S17 {
    /// ink low foam s0 s1 s2 s3 s4 lt dk fuji snow fsh far near md foot
    d: [JC<Arr<f64>>; 17],
    x: Extra<Arr<f64>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 17] = [Sym(189), Sym(190), Sym(186), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(185), Sym(183), Sym(188), Sym(135), Sym(187), Sym(180), Sym(181), Sym(184), Sym(182)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 189 => Some(0), 190 => Some(1), 186 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 185 => Some(8), 183 => Some(9), 188 => Some(10), 135 => Some(11), 187 => Some(12), 180 => Some(13), 181 => Some(14), 184 => Some(15), 182 => Some(16), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    ord: Ord_,
    /// a r g k f t s m b
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 9] = [Sym(99), Sym(116), Sym(105), Sym(109), Sym(104), Sym(118), Sym(117), Sym(111), Sym(100)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 116 => Some(1), 105 => Some(2), 109 => Some(3), 104 => Some(4), 118 => Some(5), 117 => Some(6), 111 => Some(7), 100 => Some(8), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S19 {
    /// t a m f r g k b s
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 9] = [Sym(118), Sym(99), Sym(111), Sym(104), Sym(116), Sym(105), Sym(109), Sym(100), Sym(117)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 118 => Some(0), 99 => Some(1), 111 => Some(2), 104 => Some(3), 116 => Some(4), 105 => Some(5), 109 => Some(6), 100 => Some(7), 117 => Some(8), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S21 {
    t_: JC<Arr<[f64; 2]>>,
    b_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { t_: Ld::ld(r), b_: Ld::ld(r) } } }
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
    _0_: JC<R<S26>>,
    _1_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S26 {
    S_: JC<Arr<R<S27>>>,
    M_: JC<Arr<Arr<f64>>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { S_: Ld::ld(r), M_: Ld::ld(r) } } }
pub struct S27 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S28 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    w_: Cell<f64>,
    k_: Cell<f64>,
    o_: JC<Arr<[f64; 2]>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { x_: Ld::ld(r), y_: Ld::ld(r), w_: Ld::ld(r), k_: Ld::ld(r), o_: Ld::ld(r) } } }
pub struct S29 {
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___L2_307: u16,
    g___c_312: R<S9>,
    g___skip_314: Cell<bool>,
    g___dur_315: Cell<f64>,
    g___evd_316: Arr<R<S10>>,
    g_DATA_3702: Arr<R<S4>>,
    g_MAPS_3707: Arr<R<S3>>,
    g_NZ_3708: Ta<f32>,
    g_C64_3709: Sym,
    g_RAMP_3711: Arr<Arr<[f64; 3]>>,
    g_GAP_3712: Arr<f64>,
    g_BLT_3713: Arr<f64>,
    g_PUL_3714: Arr<Arr<[f64; 2]>>,
    g_PH_4947: Ta<f32>,
    g_AM_4948: Ta<f32>,
    g_BEND_4950: Ta<f32>,
    g_NZ_4951: Ta<f32>,
    g_x_5141: Cell<i64>,
    g_y_5142: Cell<i64>,
    g_i_5143: Cell<i64>,
    g_v_5145: Cell<f64>,
    g_GM_5779: NMap<Ta<f32>>,
    g_PAL_5786: Arr<Arr<Arr<[f64; 3]>>>,
    g_PN_5787: Arr<Sym>,
    g_SEA_5788: Arr<R<S18>>,
    g_KC_5793: R<S26>,
    g_KR_5794: R<S26>,
    g_KG_5795: R<S26>,
    g_SUN_5800: Ta<f32>,
    g_MOON_5801: Ta<f32>,
    g_SHORE_5802: Arr<f64>,
    g_LACE_5803: Ta<f32>,
    g_RK_5804: Ta<u8>,
    g_TOP_5805: Arr<f64>,
    g_RUN_5807: Arr<Arr<f64>>,
    g_LAN_5810: Arr<Sym>,
    g_PADS_5813: Arr<R<S28>>,
    g_TCO_5814: Arr<Arr<[f64; 3]>>,
    g_FAIR_5815: Arr<R<S21>>,
    g_RKC_5816: Arr<Arr<f64>>,
    g_PNC_5817: Arr<Arr<f64>>,
    g_TRC_5818: Arr<Arr<f64>>,
    g_STC_5819: Arr<Arr<f64>>,
    g_BOWC_5820: Arr<[f64; 3]>,
    g_SET_5821: [f64; 4],
    g_KEYS_5822: Arr<Sym>,
    g_s_5823: JC<R<S8>>,
    g_P_5824: JC<R<S17>>,
    g_R_5825: JC<Ta<u8>>,
    g_E_5826: R<S19>,
    g_t_5827: Cell<f64>,
    g_dt_5828: Cell<f64>,
    g_w_5829: JC<Ta<f64>>,
    g_g_5830: JC<Ta<f64>>,
    g_r_5831: JC<Ta<f64>>,
    g_pg_5832: Cell<f64>,
    g_T3_5833: Cell<f64>,
    g_wd_5834: Cell<f64>,
    g_wu_5835: Cell<f64>,
    g_wn_5836: Cell<f64>,
    g_sunV_5837: Cell<f64>,
    g_moonV_5838: Cell<f64>,
    g_dark_5839: Cell<f64>,
    g_foam_5840: JC<Arr<f64>>,
    g_ik_5841: JC<Arr<f64>>,
    g_low_5842: JC<Arr<f64>>,
    g_sky_5843: JC<Arr<Arr<f64>>>,
    g_p_5844: Cell<f64>,
    g_hx_5845: Cell<f64>,
    g_FOG_5847: Cell<f64>,
    g_WS_5848: Ta<f64>,
    g_GS_5849: Ta<f64>,
    g_HWS_5850: Ta<f64>,
    g_COL_5851: Arr<Arr<Arr<f64>>>,
}
impl Core for W {
    const ID: &'static str = "greatswell";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___c_312: Ld::ld(r), g___skip_314: Ld::ld(r), g___dur_315: Ld::ld(r), g___evd_316: Ld::ld(r), g_DATA_3702: Ld::ld(r), g_MAPS_3707: Ld::ld(r), g_NZ_3708: Ld::ld(r), g_C64_3709: Ld::ld(r), g_RAMP_3711: Ld::ld(r), g_GAP_3712: Ld::ld(r), g_BLT_3713: Ld::ld(r), g_PUL_3714: Ld::ld(r), g_PH_4947: Ld::ld(r), g_AM_4948: Ld::ld(r), g_BEND_4950: Ld::ld(r), g_NZ_4951: Ld::ld(r), g_x_5141: Ld::ld(r), g_y_5142: Ld::ld(r), g_i_5143: Ld::ld(r), g_v_5145: Ld::ld(r), g_GM_5779: Ld::ld(r), g_PAL_5786: Ld::ld(r), g_PN_5787: Ld::ld(r), g_SEA_5788: Ld::ld(r), g_KC_5793: Ld::ld(r), g_KR_5794: Ld::ld(r), g_KG_5795: Ld::ld(r), g_SUN_5800: Ld::ld(r), g_MOON_5801: Ld::ld(r), g_SHORE_5802: Ld::ld(r), g_LACE_5803: Ld::ld(r), g_RK_5804: Ld::ld(r), g_TOP_5805: Ld::ld(r), g_RUN_5807: Ld::ld(r), g_LAN_5810: Ld::ld(r), g_PADS_5813: Ld::ld(r), g_TCO_5814: Ld::ld(r), g_FAIR_5815: Ld::ld(r), g_RKC_5816: Ld::ld(r), g_PNC_5817: Ld::ld(r), g_TRC_5818: Ld::ld(r), g_STC_5819: Ld::ld(r), g_BOWC_5820: Ld::ld(r), g_SET_5821: Ld::ld(r), g_KEYS_5822: Ld::ld(r), g_s_5823: Ld::ld(r), g_P_5824: Ld::ld(r), g_R_5825: Ld::ld(r), g_E_5826: Ld::ld(r), g_t_5827: Ld::ld(r), g_dt_5828: Ld::ld(r), g_w_5829: Ld::ld(r), g_g_5830: Ld::ld(r), g_r_5831: Ld::ld(r), g_pg_5832: Ld::ld(r), g_T3_5833: Ld::ld(r), g_wd_5834: Ld::ld(r), g_wu_5835: Ld::ld(r), g_wn_5836: Ld::ld(r), g_sunV_5837: Ld::ld(r), g_moonV_5838: Ld::ld(r), g_dark_5839: Ld::ld(r), g_foam_5840: Ld::ld(r), g_ik_5841: Ld::ld(r), g_low_5842: Ld::ld(r), g_sky_5843: Ld::ld(r), g_p_5844: Ld::ld(r), g_hx_5845: Ld::ld(r), g_FOG_5847: Ld::ld(r), g_WS_5848: Ld::ld(r), g_GS_5849: Ld::ld(r), g_HWS_5850: Ld::ld(r), g_COL_5851: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_314.get(), self.g___dur_315.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_918(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_917(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
    }

    fn f_bit_593(&self, c_3774: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut q_3775: i64 = 0;
        let mut b_3776: i64 = 0;
        let mut r_3777: i64 = 0;
        q_3775 = P_3764.geti(c_3774);
        b_3776 = (i64f(m::floor(((rng_3761.get() as f64) / 2048.0))) * q_3775);
        if (code_3762.get() < (b_3776 as f64)) {
            rng_3761.set(b_3776);;
            P_3764.seti(c_3774, (q_3775 + (i32i((2048 - q_3775)) >> (4 & 31))));;
            r_3777 = 0;;
        } else {
            code_3762.set((code_3762.get() - (b_3776 as f64)));;
            rng_3761.set((rng_3761.get() - b_3776));;
            P_3764.seti(c_3774, (q_3775 - (i32i(q_3775) >> (4 & 31))));;
            r_3777 = 1;;
        }
        'l1: while (rng_3761.get() < 16777216) {
            rng_3761.set((rng_3761.get() * 256));;
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3777;
    }

    fn f_sym_594(&self, c_3778: i64, n_3779: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut m_3780: i64 = 0;
        let mut i_3781: i64 = 0;
        m_3780 = 1;
        i_3781 = 0;;
        'l1: while (i_3781 < n_3779) {
            m_3780 = (i32i(i32i(i32i(m_3780) << (1 & 31))) | i32i(self.f_bit_593((c_3778 + m_3780), &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763)));;
            i_3781 = i_3781 + 1;
        }
        return (m_3780 - i32i(i32i(1) << (n_3779 & 31)));
    }

    fn f_open_592(&self, n_3752: f64) -> R<S3> {
        let mut s_3753: Sym = Sym(0);
        let mut L_3754: NMap<f64> = <NMap<f64>>::u();
        let mut i_3755: i64 = 0;
        let mut x_3756: i64 = 0;
        let mut y_3757: i64 = 0;
        let mut B_3758: Arr<f64> = <Arr<f64>>::u();
        let mut v_3759: i64 = 0;
        let mut k_3760: i64 = 0;
        let rng_3761 = Cell::new(0);
        let code_3762 = Cell::new(f64::NAN);
        let at_3763 = Cell::new(0);
        let mut P_3764: Ta<u16> = <Ta<u16>>::u();
        let mut A_3765: Ta<u8> = <Ta<u8>>::u();
        let mut H_3766: Ta<u8> = <Ta<u8>>::u();
        let mut U_3767: Ta<u8> = <Ta<u8>>::u();
        let mut l_3768: i64 = 0;
        let mut u_3769: i64 = 0;
        let mut p_3770: i64 = 0;
        let mut a_3771: i64 = 0;
        let mut k_2_7702: i64 = 0;
        let mut k_3_7703: i64 = 0;
        let mut k_4_7704: i64 = 0;
        let mut i_2_7705: i64 = 0;
        let mut i_3_7706: i64 = 0;
        let mut i_4_7707: i64 = 0;
        let mut p_2_7712: i64 = 0;
        if self.g_MAPS_3707.getf(n_3752).some() {
            return self.g_MAPS_3707.getf(n_3752);
        }
        s_3753 = self.g_DATA_3702.atf(n_3752).b_.get();
        L_3754 = <NMap<f64>>::of();
        B_3758 = Arr::<f64>::of(vec![]);
        v_3759 = 0;
        k_3760 = 0;
        rng_3761.set(4294967295);
        code_3762.set(0.0);
        at_3763.set(1);
        P_3764 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3765 = Ta::<u8>::new(((148 * 40) as f64));
        H_3766 = Ta::<u8>::new(((148 * 40) as f64));
        U_3767 = Ta::<u8>::new(((148 * 40) as f64));
        i_3755 = 0;;
        'l1: while (i_3755 < 64) {
            L_3754.set((self.st.char_at(self.g_C64_3709, (i_3755 as f64)).0 as f64), (i_3755 as f64));;
            i_3755 = i_3755 + 1;
        }
        i_2_7705 = 0;;
        'l2: while (i_2_7705 < self.st.len(s_3753)) {
            v_3759 = (i32i(i32i(i32i(v_3759) << (6 & 31))) | i32f(L_3754.get((self.st.char_at(s_3753, (i_2_7705 as f64)).0 as f64))));;
            k_3760 = (k_3760 + 6);;
            if (k_3760 >= 8) {
                k_3760 = (k_3760 - 8);;
                let _ = B_3758.push(((i32i((i32i(v_3759) >> (k_3760 & 31))) & i32i(255)) as f64));
                v_3759 = (i32i(v_3759) & i32i((i32i(i32i(1) << (k_3760 & 31)) - 1)));;
            }
            i_2_7705 = i_2_7705 + 1;
        }
        i_3_7706 = 0;;
        'l3: while (i_3_7706 < 4) {
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7706 = i_3_7706 + 1;
        }
        y_3757 = 0;;
        'l4: while (y_3757 < 40) {
            x_3756 = 0;;
            'l5: while (x_3756 < 148) {
                'c5: {
                    i_4_7707 = ((y_3757 * 148) + x_3756);;
                    l_3768 = (if (x_3756 != 0) { (i_4_7707 - 1) } else { (-1) });;
                    u_3769 = (if (y_3757 != 0) { (i_4_7707 - 148) } else { (-1) });;
                    a_3771 = { let t1 = i_4_7707; let t2 = self.f_sym_594((((((if (l_3768 < 0) { 0 } else { A_3765.geti(l_3768) }) * 16) + ((if (u_3769 < 0) { 0 } else { A_3765.geti(u_3769) }) * 4)) + (if ((u_3769 < 0) || (x_3756 == (148 - 1))) { 0 } else { A_3765.geti((u_3769 + 1)) })) * 4), 2, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); A_3765.seti(t1, t2); t2 };;
                    if !(a_3771 != 0) {
                        if (l_3768 >= 0) {
                            H_3766.seti(i_4_7707, H_3766.geti(l_3768));;
                            U_3767.seti(i_4_7707, U_3767.geti(l_3768));;
                        }
                        break 'c5;
                    }
                    p_3770 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { H_3766.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { H_3766.geti(l_3768) } else { (i32i(((H_3766.geti(l_3768) + H_3766.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    k_2_7702 = (if ((l_3768 < 0) || (u_3769 < 0)) { 0 } else { 3.min((H_3766.geti(l_3768) - H_3766.geti(u_3769)).abs()) });;
                    { let t3 = i_4_7707; let t4 = self.f_sym_594((1024 + (((p_3770 * 4) + k_2_7702) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); H_3766.seti(t3, t4); };
                    k_3_7703 = (H_3766.geti(i_4_7707) - p_3770);;
                    k_4_7704 = (if (k_3_7703 < (-1)) { 0 } else { (if (k_3_7703 < 0) { 1 } else { (if (k_3_7703 == 0) { 2 } else { (if (k_3_7703 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7712 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { U_3767.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { U_3767.geti(l_3768) } else { (i32i(((U_3767.geti(l_3768) + U_3767.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7707; let t6 = self.f_sym_594((4096 + (((p_2_7712 * 5) + k_4_7704) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); U_3767.seti(t5, t6); };
                }
                x_3756 = x_3756 + 1;
            }
            y_3757 = y_3757 + 1;
        }
        return { let t7 = n_3752; let t8 = R::new(S3 { A_: JC::new(A_3765.clone()), H_: JC::new(H_3766.clone()), U_: JC::new(U_3767.clone()) }); self.g_MAPS_3707.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4016: i64 = 0;
        i_4016 = 0;
        'l1: while (i_4016 < 11) {
            let _ = self.f_open_592((i_4016 as f64));
            i_4016 = i_4016 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1426: &R<S0>, c_1427: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1426.clone()), tod_: Cell::new(o_1426.tod_.get()), day_: Cell::new((o_1426.tod_.get() == Sym(130))), dusk_: Cell::new((o_1426.tod_.get() == Sym(131))), night_: Cell::new((o_1426.tod_.get() == Sym(132))), wx_: Cell::new(o_1426.wx_.get()), wind_: Cell::new(o_1426.wind_.get()), haze_: Cell::new(o_1426.haze_.get()), lights_: Cell::new(o_1426.lights_.get()), rain_: Cell::new(((o_1426.wx_.get() == Sym(133)) || (o_1426.wx_.get() == Sym(134)))), snow_: Cell::new((o_1426.wx_.get() == Sym(135))), storm_: Cell::new((o_1426.wx_.get() == Sym(134))), clear_: Cell::new((o_1426.wx_.get() == Sym(136))), t_: Cell::new(c_1427.t_.get()), dt_: Cell::new({ let t0 = c_1427.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1426.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_368: i64, y_369: i64, w_370: i64, h_371: i64) {
        self.g_clip_6.x0_.set((0.max(x_368) as f64));;
        self.g_clip_6.y0_.set((0.max(y_369) as f64));;
        self.g_clip_6.x1_.set((128.min((x_368 + w_370)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_369 + h_371)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_323: f64, a_324: i64, b_325: i64) -> f64 {
        return (if (v_323 < (a_324 as f64)) { (a_324 as f64) } else { (if (v_323 > (b_325 as f64)) { (b_325 as f64) } else { v_323 }) });
    }

    fn f_C_1(&self, h_320: [f64; 3]) -> [f64; 3] {
        let mut c_321: f64 = f64::NAN;
        let mut v_322: f64 = f64::NAN;
        return h_320;
    }

    fn f_lin9_6(&self, v_334: f64) -> f64 {
        let mut v_334 = v_334;
        v_334 = (v_334 / 255.0);;
        return (if (v_334 <= 0.04045) { (v_334 / 12.92) } else { m::pow(((v_334 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_340: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_340 >= 0.0) && (v_340 <= 255.0)) && (v_340 == (i64f(m::floor(v_340)) as f64))) { l_g_LIN9_17.getf(v_340) } else { self.f_lin9_6(v_340) });
    }

    fn f_toLab_11(&self, c_344: [f64; 3]) -> [f64; 3] {
        let mut r_345: f64 = f64::NAN;
        let mut g_346: f64 = f64::NAN;
        let mut b_347: f64 = f64::NAN;
        let mut l_348: f64 = f64::NAN;
        let mut m_349: f64 = f64::NAN;
        let mut s_350: f64 = f64::NAN;
        let mut c_2_6556: [f64; 3] = <[f64; 3]>::u();
        c_2_6556 = self.f_C_1(c_344);;
        r_345 = self.f_lin_9(c_2_6556[0]);
        g_346 = self.f_lin_9(c_2_6556[1]);
        b_347 = self.f_lin_9(c_2_6556[2]);
        l_348 = m::cbrt((((0.4122214708 * r_345) + (0.5363325363 * g_346)) + (0.0514459929 * b_347)));
        m_349 = m::cbrt((((0.2119034982 * r_345) + (0.6806995451 * g_346)) + (0.1073969566 * b_347)));
        s_350 = m::cbrt((((0.0883024619 * r_345) + (0.2817188376 * g_346)) + (0.6299787005 * b_347)));
        return [(((0.2104542553 * l_348) + (0.793617785 * m_349)) - (0.0040720468 * s_350)), (((1.9779984951 * l_348) - (2.428592205 * m_349)) + (0.4505937099 * s_350)), (((0.0259040371 * l_348) + (0.7827717662 * m_349)) - (0.808675766 * s_350))];
    }

    fn f_labOf_13(&self, h_355: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_355);
    }

    fn f_dlin_10(&self, v_341: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_342: i64 = 0;
        let mut i_343: i64 = 0;
        a_342 = 0;
        i_343 = 128;;
        'l1: while (i_343 >= 1) {
            if (v_341 >= l_g_DLI9_18.get(((a_342 + i_343) - 1))) {
                a_342 = (a_342 + i_343);;
            }
            i_343 = (i32i(i_343) >> (1 & 31));;
        }
        return a_342;
    }

    fn f_fromLab_12(&self, L_351: [f64; 3]) -> [f64; 3] {
        let mut l_352: f64 = f64::NAN;
        let mut m_353: f64 = f64::NAN;
        let mut s_354: f64 = f64::NAN;
        let mut l_2_6557: f64 = f64::NAN;
        let mut m_2_6558: f64 = f64::NAN;
        let mut s_2_6559: f64 = f64::NAN;
        l_352 = ((L_351[0] + (0.3963377774 * L_351[1])) + (0.2158037573 * L_351[2]));
        m_353 = ((L_351[0] - (0.1055613458 * L_351[1])) - (0.0638541728 * L_351[2]));
        s_354 = ((L_351[0] - (0.0894841775 * L_351[1])) - (1.291485548 * L_351[2]));
        l_2_6557 = ((l_352 * l_352) * l_352);;
        m_2_6558 = ((m_353 * m_353) * m_353);;
        s_2_6559 = ((s_354 * s_354) * s_354);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6557) - (3.3077115913 * m_2_6558)) + (0.2309699292 * s_2_6559))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6557) + (2.6097574011 * m_2_6558)) - (0.3413193965 * s_2_6559))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6557) - (0.7034186147 * m_2_6558)) + (1.707614701 * s_2_6559))) as f64)];
    }

    fn f_mixLab_14(&self, a_356: [f64; 3], b_357: [f64; 3], t_358: f64) -> [f64; 3] {
        let mut A_359: [f64; 3] = <[f64; 3]>::u();
        let mut B_360: [f64; 3] = <[f64; 3]>::u();
        A_359 = self.f_labOf_13(a_356);
        B_360 = self.f_labOf_13(b_357);
        return self.f_fromLab_12([(A_359[0] + ((B_360[0] - A_359[0]) * t_358)), (A_359[1] + ((B_360[1] - A_359[1]) * t_358)), (A_359[2] + ((B_360[2] - A_359[2]) * t_358))]);
    }

    fn f_skyAt_75(&self, el_720: f64) -> Arr<[f64; 3]> {
        let mut k_721: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_722: i64 = 0;
        let mut t_723: f64 = f64::NAN;
        k_721 = self.g_SKY_KEYS_85.clone();
        if (el_720 <= k_721.at(0).e_.get()) {
            return k_721.at(0).c_.get();
        }
        if (el_720 >= k_721.at((k_721.len() - 1)).e_.get()) {
            return k_721.at((k_721.len() - 1)).c_.get();
        }
        i_722 = 1;;
        'l1: while (i_722 < k_721.len()) {
            if (el_720 <= k_721.at(i_722).e_.get()) {
                t_723 = ((el_720 - k_721.at((i_722 - 1)).e_.get()) / (k_721.at(i_722).e_.get() - k_721.at((i_722 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_724: f64 = b0_;         return self.f_mixLab_14(k_721.at((i_722 - 1)).c_.r().getf(n_724), k_721.at(i_722).c_.r().getf(n_724), t_723);
 });
            }
            i_722 = i_722 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_818: &R<S9>, o_819: &R<S0>) -> R<S12> {
        let mut s_820: R<S7> = <R<S7>>::u();
        let mut T_821: R<S13> = <R<S13>>::u();
        let mut dt_822: f64 = f64::NAN;
        let mut t_823: f64 = f64::NAN;
        let mut storm_824: bool = false;
        let mut kk_825: f64 = f64::NAN;
        let mut wf_826: f64 = f64::NAN;
        let mut el_827: f64 = f64::NAN;
        s_820 = c_818.st_.r().wk_.get();
        if !s_820.clone().some() {
            s_820 = { let t0 = c_818.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_819.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_819.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_819.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_821 = { let t2 = self.g_TOD_84.dg(o_819.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_822 = m::min(0.1, { let t3 = c_818.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_823 = c_818.t_.get();
        storm_824 = (o_819.wx_.get() == Sym(134));
        if (s_820.el_.get().is_nan()) {
            s_820.el_.set(T_821.el_.get());;
            s_820.bx_.set(T_821.bx_.get());;
            s_820.by_.set(T_821.by_.get());;
        }
        kk_825 = (1.0 - m::exp(((-dt_822) * 1.3)));
        {  let t4 = s_820.el_.get(); let t5 = (t4 + ((T_821.el_.get() - s_820.el_.get()) * kk_825)); s_820.el_.set(t5);  };
        {  let t6 = s_820.bx_.get(); let t7 = (t6 + ((T_821.bx_.get() - s_820.bx_.get()) * kk_825)); s_820.bx_.set(t7);  };
        {  let t8 = s_820.by_.get(); let t9 = (t8 + ((T_821.by_.get() - s_820.by_.get()) * kk_825)); s_820.by_.set(t9);  };
        {  let t10 = s_820.wind_.get(); let t11 = (t10 + ((o_819.wind_.get() - s_820.wind_.get()) * (1.0 - m::exp(((-dt_822) * 0.8))))); s_820.wind_.set(t11);  };
        wf_826 = (s_820.wind_.get() / 40.0);
        {  let t12 = s_820.dr_.get(); let t13 = (t12 + (dt_822 * (0.9 + (s_820.wind_.get() * 0.35)))); s_820.dr_.set(t13);  };
        {  let t14 = s_820.sw_.get(); let t15 = (t14 + (dt_822 * (0.7 + (wf_826 * 3.0)))); s_820.sw_.set(t15);  };
        if (storm_824 && (self.rng.next() < (dt_822 * 0.45))) {
            s_820.fl_.set(1.0);;
            s_820.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_820.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_820.fl_.set(m::max(0.0, (s_820.fl_.get() - (dt_822 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_820.sa_.get() + (dt_822 * (if (o_819.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_819.wx_.get() == Sym(133)) || storm_824) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_820.sa_.set(t16); };
        el_827 = s_820.el_.get();
        return { let t17: f64 = t_823; let t18: f64 = dt_822; let t19: R<S7> = s_820.clone(); let t20: f64 = el_827; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_827); let t22: f64 = self.f_clamp_2(((el_827 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_820.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_820.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_827 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_827) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_827 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_820.wind_.get(); let t29: f64 = wf_826; let t30: f64 = s_820.dr_.get(); let t31: f64 = s_820.sw_.get(); let t32: f64 = s_820.fl_.get(); let t33: Sym = o_819.wx_.get(); let t34: bool = ((o_819.wx_.get() == Sym(133)) || storm_824); let t35: bool = (o_819.wx_.get() == Sym(135)); let t36: bool = storm_824; let t37: bool = (o_819.wx_.get() != Sym(136)); let t38: bool = o_819.lights_.get(); let t39: f64 = o_819.haze_.get(); let t40: Sym = o_819.future_.get(); let t41: f64 = s_820.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_869(&self, n_6096: f64) -> Ta<f64> {
        let mut o_6097: Ta<f64> = <Ta<f64>>::u();
        o_6097 = Ta::<f64>::new(12.0);
        o_6097.setif(n_6096, 1);;
        return o_6097.clone();
    }

    fn f_clamp_828_0(&self, v_5896: f64, a_5897: i64, b_5898: i64) -> f64 {
        return (if (v_5896 < (a_5897 as f64)) { (a_5897 as f64) } else { (if (v_5896 > (b_5898 as f64)) { (b_5898 as f64) } else { v_5896 }) });
    }

    fn f_share_865(&self, v_6083: &Ta<f64>, o_6084: &Ta<f64>) -> Ta<f64> {
        let mut z_6085: f64 = f64::NAN;
        let mut i_6086: i64 = 0;
        let mut a_6087: f64 = f64::NAN;
        let mut n_6088: i64 = 0;
        let mut i_2_8804: i64 = 0;
        z_6085 = 1e-9;
        n_6088 = o_6084.len();
        i_6086 = 0;;
        'l1: while (i_6086 < n_6088) {
            a_6087 = (if (v_6083.get(i_6086) < 0.005) { 0.0 } else { ((v_6083.get(i_6086) * v_6083.get(i_6086)) * (3.0 - (2.0 * v_6083.get(i_6086)))) });;
            o_6084.set(i_6086, a_6087);;
            z_6085 = (z_6085 + a_6087);;
            i_6086 = i_6086 + 1;
        }
        i_2_8804 = 0;;
        'l2: while (i_2_8804 < n_6088) {
            { let t0 = i_2_8804; let t1 = o_6084.get(t0); let t2 = (t1 / z_6085); o_6084.set(t0, t2);  };
            i_2_8804 = i_2_8804 + 1;
        }
        return o_6084.clone();
    }

    fn f_by_866(&self, A_6089: &Arr<f64>) -> f64 {
        let mut z_6090: f64 = f64::NAN;
        let mut i_6091: i64 = 0;
        z_6090 = 1e-9;
        i_6091 = 0;
        'l1: while (i_6091 < 12) {
            z_6090 = (z_6090 + (A_6089.get(i_6091) * self.g_w_5829.r().get(i_6091)));;
            i_6091 = i_6091 + 1;
        }
        return z_6090;
    }

    fn f_begin_872(&self, c_6103: &R<S9>, o_6104: &R<S0>) {
        let l_g_HWS_5850 = self.g_HWS_5850.sl();
        let mut k_6105: R<S12> = <R<S12>>::u();
        let mut i_6106: i64 = 0;
        let mut h_6107: i64 = 0;
        let mut j_6108: i64 = 0;
        let mut a_6109: f64 = f64::NAN;
        let mut u_6110: [f64; 3] = <[f64; 3]>::u();
        let mut c0_6111: f64 = f64::NAN;
        let mut c1_6112: f64 = f64::NAN;
        let mut c2_6113: f64 = f64::NAN;
        let mut i_2_8806: i64 = 0;
        let mut i_3_8807: i64 = 0;
        k_6105 = self.f_wk_88(&c_6103, &o_6104);
        self.g_s_5823.set(c_6103.st_.r().gsw_.get());;
        self.g_dt_5828.set(k_6105.dt_.get());;
        self.g_pg_5832.set(({ let x_ = o_6104.page_.get(); self.g_KEYS_5822.index_by(|y| *y == x_) } as f64));;
        if (self.g_pg_5832.get() < 0.0) {
            self.g_pg_5832.set(((if (o_6104.wx_.get() == Sym(134)) { 11 } else { (if (o_6104.wx_.get() == Sym(133)) { 5 } else { (if (o_6104.wx_.get() == Sym(135)) { 9 } else { (if (o_6104.wind_.get() >= ((if (self.g_s_5823.get().some() && (self.g_s_5823.r().d[6].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6104.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5833.set(((if (o_6104.tod_.get() == Sym(132)) { 2 } else { (if (o_6104.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        if !self.g_s_5823.get().some() {
            self.g_s_5823.set({ let t0 = c_6103.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(8192.0); let t3: Ta<f64> = self.f_one_869(self.g_pg_5832.get()); let t4: Ta<f64> = self.f_one_869(self.g_pg_5832.get()); let t5: Ta<f64> = self.f_one_869(self.g_pg_5832.get()); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: f64 = (0.24 + 1e-9); let t8: f64 = 1e-9; let t9: f64 = (4.0 + 1e-9); let t10: f64 = (4.0 + 1e-9); let t11: f64 = (1.0 + 1e-9); let t12: f64 = 0.0; let t13: f64 = self.g_pg_5832.get(); let t14: f64 = self.g_T3_5833.get(); let t15: f64 = 99.5; let t16: f64 = 1e-9; let t17: f64 = 0.0; let t18: Ta<f64> = Ta::<f64>::new(((128 + 12) as f64)); let t19: Arr<f64> = Arr::of((Arr::<[f64; 2]>::of(vec![[104.0, -16.0], [73.0, 42.0], [73.0, 60.0]])).getf(self.g_T3_5833.get()).to_vec()); let t20: f64 = (vgf(&([56.0, 58.0, 21.0]), self.g_T3_5833.get()) + 1e-9); let t21: f64 = 1e-9; let t22: f64 = (if (self.g_pg_5832.get() == 9.0) { 1.0 } else { 1e-9 }); let t23: f64 = (if (self.g_pg_5832.get() == 8.0) { 1.0 } else { 1e-9 }); let t24: f64 = (if (self.g_pg_5832.get() == 7.0) { 0.8 } else { 1e-9 }); let t25: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t26: NMap<f64> = <NMap<f64>>::of(); let t27: f64 = (2.4 + 1e-9); let t28: f64 = 1e-9; let t29: f64 = 0.0; let t30: f64 = 9.5; let t31: f64 = (84.0 + 1e-9); let t32: f64 = (20.0 + 1e-9); let t33: f64 = 1e-9; let t34: f64 = 1e-9; let t35: f64 = 99.5; let t36: f64 = 7.5; let t37: f64 = 0.7; let t38: f64 = (49.0 + 1e-9); let t39: f64 = 9.5; let t40: f64 = 1e-9; let t41: f64 = 0.3; let t42: f64 = 0.0; let t43: f64 = ((Arr::<f64>::of(vec![0.0, 0.1, 0.8, 0.05, 0.0, 0.1, 0.05, 0.2, 0.15, 0.0, 0.0, 1.1])).getf(self.g_pg_5832.get()) + 1e-9); let t44: Arr<f64> = Arr::<f64>::of(vec![1.0, 1.0, 1.0, 1.0, 1.0]); let t45: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t46: f64 = 1e-9; let t47: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t48: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t49: Arr<f64> = Arr::<f64>::of(vec![100.5, 20.5]); let t50: f64 = 0.0; let t51: f64 = 1e-9; let t52: f64 = 1e-9; R::new(S8 { d: [Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t46), Cell::new(t50), Cell::new(t51), Cell::new(t52), Cell::new(f64::NAN)], x: Default::default(), R_: JC::new(t2), v_: JC::new(t3), g_: JC::new(t4), r_: JC::new(t5), hv_: JC::new(t6), ns_: JC::new(t18), sun_: JC::new(t19), DF_: JC::new(t25), LV_: JC::new(t26), padsn_: JC::new(t44), clump_: JC::new(t45), out_: JC::new(t47), inn_: JC::new(t48), cr_: JC::new(t49), sfr_: JC::new(<R<S16>>::u()), pX_: JC::new(<Arr<[f64; 2]>>::u()) }) }; t0.gsw_.set(t1.clone()); t1 });;
            self.g_s_5823.r().hv_.r().setif(self.g_T3_5833.get(), 1);;
            self.g_s_5823.r().d[12].set((if (((((tr(self.g_T3_5833.get()) || (self.g_pg_5832.get() == 4.0)) || (self.g_pg_5832.get() == 5.0)) || (self.g_pg_5832.get() == 6.0)) || (self.g_pg_5832.get() == 11.0)) || (self.g_pg_5832.get() == 8.0)) { 1.0 } else { 1e-9 }));;
        }
        { let t53 = self.g_s_5823.get(); let t54 = t53.d[9].get(); let t55 = (t54 + self.g_dt_5828.get()); t53.d[9].set(t55);  };
        { let t56 = self.g_s_5823.get(); let t57 = t56.d[10].get(); let n_ = t57 + 1.0; t56.d[10].set(n_);  };
        self.g_t_5827.set(self.g_s_5823.r().d[9].get());;
        self.g_R_5825.set(self.g_s_5823.r().R_.get());;
        if !same(self.g_s_5823.r().d[6].get(), self.g_pg_5832.get()) {
            self.g_s_5823.r().d[8].set(0.0);;
            self.g_s_5823.r().d[31].set(((if (((self.g_s_5823.r().d[6].get() >= 5.0) && (self.g_s_5823.r().d[6].get() <= 8.0)) && (self.g_pg_5832.get() < 4.0)) { 1 } else { 0 }) as f64));;
            self.g_s_5823.r().d[24].set(0.0);;
            self.g_s_5823.r().d[6].set(self.g_pg_5832.get());;
        }
        { let t58 = self.g_s_5823.get(); let t59 = t58.d[8].get(); let t60 = (t59 + self.g_dt_5828.get()); t58.d[8].set(t60);  };
        { let t61 = self.g_s_5823.get(); let t62 = t61.d[24].get(); let t63 = (t62 + self.g_dt_5828.get()); t61.d[24].set(t63);  };
        i_6106 = 0;;
        'l1: while (i_6106 < 12) {
            { let t64 = (self.g_s_5823.r().v_.get()); let t65 = i_6106; let t66 = t64.get(t65); let t67 = (t66 + ((((if ((i_6106 as f64) == self.g_pg_5832.get()) { 1 } else { 0 }) as f64) - self.g_s_5823.r().v_.r().get(i_6106)) * (1.0 - m::exp(((-self.g_dt_5828.get()) * 0.27))))); t64.set(t65, t67);  };
            { let t68 = (self.g_s_5823.r().g_.get()); let t69 = i_6106; let t70 = t68.get(t69); let t71 = (t70 + ((self.g_s_5823.r().v_.r().get(i_6106) - self.g_s_5823.r().g_.r().get(i_6106)) * (1.0 - m::exp(((-self.g_dt_5828.get()) * 0.4))))); t68.set(t69, t71);  };
            { let t72 = (self.g_s_5823.r().r_.get()); let t73 = i_6106; let t74 = self.f_clamp_828_0((self.g_s_5823.r().r_.r().get(i_6106) + (if ((i_6106 as f64) == self.g_pg_5832.get()) { (if (self.g_s_5823.r().d[8].get() > 3.0) { (self.g_dt_5828.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5828.get()) / 8.0) })), 0, 1); t72.set(t73, t74); };
            i_6106 = i_6106 + 1;
        }
        self.g_w_5829.set(self.f_share_865(&self.g_s_5823.r().v_.get(), &self.g_WS_5848));;
        self.g_g_5830.set(self.f_share_865(&self.g_s_5823.r().g_.get(), &self.g_GS_5849));;
        self.g_r_5831.set(self.g_s_5823.r().r_.get());;
        i_2_8806 = 0;;
        'l2: while (i_2_8806 < 3) {
            { let t75 = (self.g_s_5823.r().hv_.get()); let t76 = i_2_8806; let t77 = self.f_clamp_828_0((self.g_s_5823.r().hv_.r().get(i_2_8806) + ((if ((i_2_8806 as f64) == self.g_T3_5833.get()) { self.g_dt_5828.get() } else { (-self.g_dt_5828.get()) }) / 10.0)), 0, 1); t75.set(t76, t77); };
            i_2_8806 = i_2_8806 + 1;
        }
        let _ = self.f_share_865(&self.g_s_5823.r().hv_.get(), &self.g_HWS_5850);
        self.g_wd_5834.set(l_g_HWS_5850.get(0));;
        self.g_wu_5835.set(l_g_HWS_5850.get(1));;
        self.g_wn_5836.set(l_g_HWS_5850.get(2));;
        self.g_P_5824.set(R::new(S17 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6108 = 0;;
        'l3: while (j_6108 < self.g_PN_5787.len()) {
            c0_6111 = 1e-7;;
            c1_6112 = 1e-7;;
            c2_6113 = 1e-7;;
            h_6107 = 0;;
            'l4: while (h_6107 < 3) {
                if (l_g_HWS_5850.get(h_6107) > 0.0) {
                    i_3_8807 = 0;;
                    'l5: while (i_3_8807 < 12) {
                        if (self.g_w_5829.r().get(i_3_8807) > 0.0) {
                            a_6109 = (l_g_HWS_5850.get(h_6107) * self.g_w_5829.r().get(i_3_8807));;
                            u_6110 = self.g_PAL_5786.at(h_6107).at(i_3_8807).get(j_6108);;
                            c0_6111 = (c0_6111 + (u_6110[0] * a_6109));;
                            c1_6112 = (c1_6112 + (u_6110[1] * a_6109));;
                            c2_6113 = (c2_6113 + (u_6110[2] * a_6109));;
                        }
                        i_3_8807 = i_3_8807 + 1;
                    }
                }
                h_6107 = h_6107 + 1;
            }
            self.g_P_5824.r().ds(self.g_PN_5787.get(j_6108), Arr::<f64>::of(vec![c0_6111, c1_6112, c2_6113]));;
            j_6108 = j_6108 + 1;
        }
        self.g_ik_5841.set(self.g_P_5824.r().d[0].get());;
        self.g_low_5842.set(self.g_P_5824.r().d[1].get());;
        self.g_foam_5840.set(self.g_P_5824.r().d[2].get());;
        self.g_FOG_5847.set(self.g_w_5829.r().get(4));;
        self.g_sunV_5837.set((self.g_wu_5835.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.45, 0.0, 0.0, 1.0, 0.0, 0.35, 0.25, 0.3]))));;
        self.g_moonV_5838.set((self.g_wn_5836.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_dark_5839.set((((self.g_wu_5835.get() * self.f_by_866(&Arr::<f64>::of(vec![0.5, 0.36, 0.5, 0.4, 0.4, 0.35, 0.35, 0.44, 0.34, 0.25, 0.46, 0.42]))) + (self.g_wn_5836.get() * self.f_by_866(&Arr::<f64>::of(vec![0.46, 0.44, 0.46, 0.56, 0.4, 0.5, 0.52, 0.4, 0.5, 0.4, 0.54, 0.52])))) + (self.g_wd_5834.get() * self.f_by_866(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.1, 0.0, 0.18, 0.14, 0.0, 0.16, 0.0, 0.04, 0.22])))));;
    }

    fn f_sm_830_0(&self, p_5902: f64, a_5903: f64, b_5904: f64) -> f64 {
        let mut t_5905: f64 = f64::NAN;
        t_5905 = self.f_clamp_828_0(((p_5902 - a_5903) / (b_5904 - a_5903)), 0, 1);
        return ((t_5905 * t_5905) * (3.0 - (2.0 * t_5905)));
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135(&self, a_1312: i64, b_1313: f64) -> f64 {
        return ((a_1312 as f64) + (self.f_rU_134() * (b_1313 - (a_1312 as f64))));
    }

    fn f_crv_843(&self, p_5999: &Arr<Arr<f64>>, n_6000: i64) -> Arr<Arr<f64>> {
        let mut o_6001: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6002: i64 = 0;
        let mut j_6003: i64 = 0;
        let mut m_6004: i64 = 0;
        let mut L_6005: i64 = 0;
        let mut a_6006: Arr<f64> = <Arr<f64>>::u();
        let mut b_6007: Arr<f64> = <Arr<f64>>::u();
        let mut c_6008: Arr<f64> = <Arr<f64>>::u();
        let mut d_6009: Arr<f64> = <Arr<f64>>::u();
        let mut t_6010: f64 = f64::NAN;
        let mut t2_6011: f64 = f64::NAN;
        let mut t3_6012: f64 = f64::NAN;
        let mut r_6013: Arr<f64> = <Arr<f64>>::u();
        o_6001 = Arr::<Arr<f64>>::of(vec![]);
        L_6005 = p_5999.len();
        i_6002 = 0;;
        'l1: while (i_6002 < (L_6005 - 1)) {
            a_6006 = p_5999.get(0.max((i_6002 - 1)));
            b_6007 = p_5999.get(i_6002);
            c_6008 = p_5999.get((i_6002 + 1));
            d_6009 = p_5999.get((L_6005 - 1).min((i_6002 + 2)));
            j_6003 = 0;;
            'l2: while (j_6003 < n_6000) {
                t_6010 = ((j_6003 as f64) / (n_6000 as f64));
                t2_6011 = (t_6010 * t_6010);
                t3_6012 = (t2_6011 * t_6010);
                r_6013 = Arr::<f64>::of(vec![0.0, 0.0]);
                m_6004 = 0;;
                'l3: while (m_6004 < 2) {
                    r_6013.set(m_6004, (0.5 * ((((2.0 * b_6007.get(m_6004)) + ((c_6008.get(m_6004) - a_6006.get(m_6004)) * t_6010)) + (((((2.0 * a_6006.get(m_6004)) - (5.0 * b_6007.get(m_6004))) + (4.0 * c_6008.get(m_6004))) - d_6009.get(m_6004)) * t2_6011)) + (((((3.0 * b_6007.get(m_6004)) - a_6006.get(m_6004)) - (3.0 * c_6008.get(m_6004))) + d_6009.get(m_6004)) * t3_6012))));;
                    m_6004 = m_6004 + 1;
                }
                let _ = o_6001.push(r_6013.clone());
                j_6003 = j_6003 + 1;
            }
            i_6002 = i_6002 + 1;
        }
        let _ = o_6001.push(p_5999.get((L_6005 - 1)));
        return o_6001.clone();
    }

    fn f_lerp_829(&self, a_5899: f64, b_5900: f64, t_5901: f64) -> f64 {
        return (a_5899 + ((b_5900 - a_5899) * t_5901));
    }

    fn f_swell_873(&self) {
        let mut i_6114: i64 = 0;
        let mut x_6115: i64 = 0;
        let mut u_6116: f64 = f64::NAN;
        let mut y_6118: f64 = f64::NAN;
        let mut e_6119: f64 = f64::NAN;
        let mut q0_6120: Sym = Sym(0);
        let mut hang_6121: f64 = f64::NAN;
        let mut p0_6122: f64 = f64::NAN;
        let mut w1_6123: f64 = f64::NAN;
        let mut w2_6124: f64 = f64::NAN;
        let mut nk_6125: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut nc_6126: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut m_6127: f64 = f64::NAN;
        let mut G_6128: f64 = f64::NAN;
        let mut bd_6129: f64 = f64::NAN;
        let mut i_3_8817: i64 = 0;
        let mut y_2_8819: f64 = f64::NAN;
        p0_6122 = self.g_s_5823.r().d[0].get();
        let t0 = self.g_SEA_5788.get(0);
        'l1: for k_ in t0.ord.keys(&[Sym(99), Sym(116), Sym(105), Sym(109), Sym(104), Sym(118), Sym(117), Sym(111), Sym(100)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            q0_6120 = k_;
                e_6119 = 1e-9;; i_6114 = 0;;
                'l2: while (i_6114 < 12) {
                    e_6119 = (e_6119 + (self.g_SEA_5788.at(i_6114).dg(q0_6120) * self.g_g_5830.r().get(i_6114)));;
                    i_6114 = i_6114 + 1;
                }
                self.g_E_5826.ds(q0_6120, e_6119);;
        }
        hang_6121 = (self.f_sm_830_0(p0_6122, 0.3, 0.38) * (1.0 - self.f_sm_830_0(p0_6122, 0.5, 0.58)));;
        { let t1 = self.g_s_5823.get(); let t2 = t1.d[0].get(); let t3 = (t2 + ((self.g_dt_5828.get() / self.g_E_5826.d[0].get()) * ((1.12 - (0.42 * hang_6121)) + ((0.25 * self.f_sm_830_0(p0_6122, 0.56, 0.62)) * (1.0 - self.f_sm_830_0(p0_6122, 0.7, 0.76)))))); t1.d[0].set(t3);  };
        if (self.g_s_5823.r().d[0].get() >= 1.0) {
            { let t4 = self.g_s_5823.get(); let t5 = t4.d[0].get(); let t6 = (t5 - 1.0); t4.d[0].set(t6);  };
        }
        if ((p0_6122 < 0.84) && (self.g_s_5823.r().d[0].get() >= 0.84)) {
            { let t7 = self.g_s_5823.get(); let t8 = (4.0 + self.f_rR_135((-2), 2.5)); t7.d[3].set(t8); };
            { let t9 = self.g_s_5823.get(); let t10 = t9.d[5].get(); let n_ = t10 + 1.0; t9.d[5].set(n_);  };
        }
        if ((p0_6122 < 0.655) && (self.g_s_5823.r().d[0].get() >= 0.655)) {
            self.g_s_5823.r().d[25].set(0.0);;
            self.g_s_5823.r().d[26].set((((self.g_E_5826.d[1].get() * self.g_s_5823.r().d[4].get()) * (1.0 - (self.g_E_5826.d[2].get() * 0.7))) * (0.35 + (0.65 * m::min(1.0, self.g_E_5826.d[3].get())))));;
            self.g_s_5823.r().d[27].set((46.0 + (self.g_s_5823.r().d[2].get() * 0.7)));;
        }
        if ((self.g_s_5823.r().d[25].get() < 0.7) && ((self.g_s_5823.r().d[25].get() + self.g_dt_5828.get()) >= 0.7)) {
            self.g_s_5823.r().d[28].set(0.0);;
            self.g_s_5823.r().d[29].set(self.g_s_5823.r().d[26].get());;
        }
        { let t11 = self.g_s_5823.get(); let t12 = t11.d[25].get(); let t13 = (t12 + self.g_dt_5828.get()); t11.d[25].set(t13);  };
        { let t14 = self.g_s_5823.get(); let t15 = t14.d[28].get(); let t16 = (t15 + self.g_dt_5828.get()); t14.d[28].set(t16);  };
        { let t17 = self.g_s_5823.get(); let t18 = t17.d[4].get(); let t19 = (t18 + ((vgf(&self.g_SET_5821, (self.g_s_5823.r().d[5].get() % 4.0)) - self.g_s_5823.r().d[4].get()) * (1.0 - m::exp(((-self.g_dt_5828.get()) * 0.8))))); t17.d[4].set(t19);  };
        { let t20 = self.g_s_5823.get(); let t21 = t20.d[2].get(); let t22 = (t21 + ((self.g_s_5823.r().d[3].get() - self.g_s_5823.r().d[2].get()) * (1.0 - m::exp(((-self.g_dt_5828.get()) * 0.45))))); t20.d[2].set(t22);  };
        { let t23 = self.g_s_5823.get(); let t24 = t23.d[1].get(); let t25 = (t24 + (self.g_dt_5828.get() * (((0.12 + (0.07 * self.g_w_5829.r().get(11))) + (0.05 * self.g_w_5829.r().get(2))) - (0.05 * self.g_w_5829.r().get(8))))); t23.d[1].set(t25);  };
        self.g_p_5844.set(self.g_s_5823.r().d[0].get());;
        { let t26 = self.g_s_5823.get(); let t27 = m::max(m::max(m::max(m::max((self.g_s_5823.r().d[30].get() - (self.g_dt_5828.get() * 0.13)), (if (self.g_s_5823.r().d[28].get() < 1.0) { (m::min(1.0, (self.g_s_5823.r().d[28].get() * 2.0)) * self.f_clamp_828_0((self.g_s_5823.r().d[29].get() * 1.3), 0, 1)) } else { 0.0 })), (self.g_r_5831.r().get(5) * 0.4)), self.g_r_5831.r().get(6)), (self.g_r_5831.r().get(11) * 0.5)); t26.d[30].set(t27); };
        w1_6123 = ((3.0 * m::sin(((self.g_p_5844.get() - 0.62) * 6.283185307179586))) * self.g_E_5826.d[1].get());;
        w2_6124 = ((2.6 * m::sin(((self.g_p_5844.get() - 0.7) * 6.283185307179586))) * self.g_E_5826.d[1].get());;
        self.g_hx_5845.set(self.g_s_5823.r().d[27].get());;
        nk_6125 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![-8.0, (55.0 - w2_6124)]), Arr::<f64>::of(vec![8.0, (54.6 - w2_6124)]), Arr::<f64>::of(vec![20.0, (54.6 - w1_6123)]), Arr::<f64>::of(vec![34.0, (55.4 - w1_6123)]), Arr::<f64>::of(vec![50.0, (57.6 - (w1_6123 * 0.7))]), Arr::<f64>::of(vec![68.0, (59.4 - (w1_6123 * 0.3))]), Arr::<f64>::of(vec![94.0, 58.6]), Arr::<f64>::of(vec![112.0, 58.0]), Arr::<f64>::of(vec![138.0, 58.6])]);;
        nc_6126 = self.f_crv_843(&nk_6125, 5);;
        m_6127 = (self.f_clamp_828_0(((self.g_E_5826.d[2].get() * 1.1) - 0.15), 0, 1) * 0.7);;
        x_6115 = (-6);; i_3_8817 = 0;;
        'l3: while (x_6115 < (128 + 6)) {
            'l4: while ((i_3_8817 < (nc_6126.len() - 2)) && (nc_6126.at((i_3_8817 + 1)).get(0) < (x_6115 as f64))) {
                i_3_8817 = i_3_8817 + 1;
            }
            u_6116 = (((x_6115 as f64) - nc_6126.at(i_3_8817).get(0)) / (nc_6126.at((i_3_8817 + 1)).get(0) - nc_6126.at(i_3_8817).get(0)));;
            y_6118 = self.f_lerp_829(nc_6126.at(i_3_8817).get(1), nc_6126.at((i_3_8817 + 1)).get(1), u_6116);;
            y_2_8819 = self.f_lerp_829(y_6118, (55.0 + ((x_6115 as f64) * 0.024)), m_6127);;
            self.g_s_5823.r().ns_.r().set((x_6115 + 6), (y_2_8819 + ((((m::sin((((x_6115 as f64) * 0.16) + (self.g_t_5827.get() * 1.3))) * 0.45) * ((1.0 + self.g_g_5830.r().get(11)) + self.g_g_5830.r().get(2))) * (1.0 - self.g_g_5830.r().get(4))) * (1.0 - self.g_g_5830.r().get(10)))));;
            x_6115 = x_6115 + 1;
        }
        G_6128 = (0.5 + ((0.5 * m::sin((self.g_t_5827.get() * 0.9))) * m::sin(((self.g_t_5827.get() * 0.37) + 1.0))));;
        bd_6129 = (((Arr::<f64>::of(vec![0.02, 0.12, 0.85, 0.06, 0.0, 0.12, 0.02, 0.25, 0.18, 0.02, 0.0, 1.15])).getf(self.g_pg_5832.get()) * (0.45 + (0.75 * G_6128))) + (if ((self.g_s_5823.r().d[28].get() > 0.1) && (self.g_s_5823.r().d[28].get() < 1.6)) { (((-0.25) * self.g_s_5823.r().d[29].get()) * m::sin((((self.g_s_5823.r().d[28].get() - 0.1) / 1.5) * 3.141592653589793))) } else { 0.0 }));;
        { let t28 = self.g_s_5823.get(); let t29 = t28.d[32].get(); let t30 = (t29 + ((bd_6129 - self.g_s_5823.r().d[32].get()) * (1.0 - m::exp(((-self.g_dt_5828.get()) * 1.6))))); t28.d[32].set(t30);  };
    }

    fn f_clamp_828_1(&self, v_5896: f64, a_5897: f64, b_5898: f64) -> f64 {
        return (if (v_5896 < a_5897) { a_5897 } else { (if (v_5896 > b_5898) { b_5898 } else { v_5896 }) });
    }

    fn f_mx_832(&self, a_5907: &Arr<f64>, b_5908: &Arr<f64>, t_5909: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5907.get(0) + ((b_5908.get(0) - a_5907.get(0)) * t_5909)), (a_5907.get(1) + ((b_5908.get(1) - a_5907.get(1)) * t_5909)), (a_5907.get(2) + ((b_5908.get(2) - a_5907.get(2)) * t_5909))]);
    }

    fn f_rows_844(&self, st_6014: &Arr<R<S20>>) -> Arr<Arr<f64>> {
        let mut o_6015: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6016: i64 = 0;
        let mut y_6017: i64 = 0;
        o_6015 = Arr::<Arr<f64>>::of(vec![]);
        i_6016 = 0;
        y_6017 = 0;;
        'l1: while (y_6017 < 64) {
            'l2: while ((i_6016 < (st_6014.len() - 2)) && ((y_6017 as f64) >= st_6014.at((i_6016 + 1))._0_.get())) {
                i_6016 = i_6016 + 1;
            }
            let _ = o_6015.clone().push(self.f_mx_832(&st_6014.at(i_6016)._1_.get(), &st_6014.at((i_6016 + 1))._1_.get(), self.f_clamp_828_1((((y_6017 as f64) - st_6014.at(i_6016)._0_.get()) / (st_6014.at((i_6016 + 1))._0_.get() - st_6014.at(i_6016)._0_.get())), 0.0, 1.0)));
            y_6017 = y_6017 + 1;
        }
        return o_6015.clone();
    }

    fn f_hs_831_0(&self, n_5906: f64) -> f64 {
        let mut n_2_8726: f64 = f64::NAN;
        n_2_8726 = (m::sin(((n_5906 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8726 - (i64f(m::floor(n_2_8726)) as f64));
    }

    fn f_hs_831_1(&self, n_5906: i64) -> f64 {
        let mut n_2_8726: f64 = f64::NAN;
        n_2_8726 = (m::sin((((n_5906 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8726 - (i64f(m::floor(n_2_8726)) as f64));
    }

    fn f_q_833_0(&self, x_5910: i64, y_5911: i64, c_5912: &Arr<f64>, a_5913: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = x_5910;;
        y_2_8728 = y_5911;;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (a_5913.is_nan() || (a_5913 >= 1.0)) {
            l_g_fb_5.set(i_5914, c_5912.get(0));;
            l_g_fb_5.set((i_5914 + 1), c_5912.get(1));;
            l_g_fb_5.set((i_5914 + 2), c_5912.get(2));;
        } else {
            if (a_5913 > 0.0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912.get(0) - (l_g_fb_5.geti(i_5914) as f64)) * a_5913)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912.get(1) - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * a_5913)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912.get(2) - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * a_5913)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_sm_830_1(&self, p_5902: f64, a_5903: i64, b_5904: f64) -> f64 {
        let mut t_5905: f64 = f64::NAN;
        t_5905 = self.f_clamp_828_0(((p_5902 - (a_5903 as f64)) / (b_5904 - (a_5903 as f64))), 0, 1);
        return ((t_5905 * t_5905) * (3.0 - (2.0 * t_5905)));
    }

    fn f_glo_838_0(&self, cx_5947: f64, cy_5948: f64, r_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5952: Ta<f32> = <Ta<f32>>::u();
        let mut n_5953: i64 = 0;
        let mut x_5954: i64 = 0;
        let mut y_5955: i64 = 0;
        let mut d_5956: f64 = f64::NAN;
        let mut i_5957: i64 = 0;
        let mut cx_2_8742: i64 = 0;
        let mut cy_2_8743: i64 = 0;
        let mut y_3_8745: i64 = 0;
        let mut x_3_8747: i64 = 0;
        let mut d_3_8749: f64 = f64::NAN;
        cx_2_8742 = i64f(m::round(cx_5947));;
        cy_2_8743 = i64f(m::round(cy_5948));;
        g_5952 = self.g_GM_5779.get((r_5949 as f64));
        n_5953 = ((2 * r_5949) + 1);
        if (a_5951 <= 0.01) {
            return;
        }
        if !g_5952.clone().some() {
            g_5952 = { let t0 = r_5949; let t1 = Ta::<f32>::new(((n_5953 * n_5953) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5955 = (-r_5949);;
            'l1: while (y_5955 <= r_5949) {
                x_5954 = (-r_5949);;
                'l2: while (x_5954 <= r_5949) {
                    d_5956 = m::max(0.0, (1.0 - (m::sqrt((((x_5954 * x_5954) + (y_5955 * y_5955)) as f64)) / (r_5949 as f64))));;
                    g_5952.set(((((y_5955 + r_5949) * n_5953) + x_5954) + r_5949), ((d_5956 * d_5956) * (1.6 - (0.6 * d_5956))));;
                    x_5954 = x_5954 + 1;
                }
                y_5955 = y_5955 + 1;
            }
        }
        y_3_8745 = 0.max((cy_2_8743 - r_5949));;
        'l3: while (y_3_8745 <= (64 - 1).min((cy_2_8743 + r_5949))) {
            x_3_8747 = 0.max((cx_2_8742 - r_5949));;
            'l4: while (x_3_8747 <= (128 - 1).min((cx_2_8742 + r_5949))) {
                'c4: {
                    d_3_8749 = (g_5952.get(((((((y_3_8745 - cy_2_8743) + r_5949) * n_5953) + x_3_8747) - cx_2_8742) + r_5949)) * a_5951);;
                    if !tr(d_3_8749) {
                        break 'c4;
                    }
                    i_5957 = (((y_3_8745 * 128) + x_3_8747) * 3);;
                    l_g_fb_5.set(i_5957, m::min(255.0, ((l_g_fb_5.geti(i_5957) as f64) + (c_5950.get(0) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 1), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 1)) as f64) + (c_5950.get(1) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 2), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 2)) as f64) + (c_5950.get(2) * d_3_8749))));;
                }
                x_3_8747 = x_3_8747 + 1;
            }
            y_3_8745 = y_3_8745 + 1;
        }
    }

    fn f_bar_834_0(&self, x_5915: i64, y_5916: i64, w_5917: i64, h_5918: i64, c_5919: &Arr<f64>, a_5920: f64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = x_5915;;
        y_2_8730 = y_5916;;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while (i_5922 < w_5917) {
                self.f_q_833_0((x_2_8729 + i_5922), (y_2_8730 + j_5921), &c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_dsc_836_0(&self, cx_5931: i64, cy_5932: i64, r_5933: f64, c_5934: &Arr<f64>, a_5935: f64) {
        let mut y_5936: i64 = 0;
        let mut h_5937: f64 = f64::NAN;
        let mut x_5938: i64 = 0;
        if (r_5933 < 1.5) {
            self.f_bar_834_0(cx_5931, cy_5932, 2, 2, &c_5934, a_5935);
            return;
        }
        y_5936 = i64f(m::ceil(((cy_5932 as f64) - r_5933)));
        'l1: while ((y_5936 as f64) <= ((cy_5932 as f64) + r_5933)) {
            h_5937 = m::sqrt(m::max(0.0, ((r_5933 * r_5933) - (((y_5936 - cy_5932) * (y_5936 - cy_5932)) as f64))));
            x_5938 = i64f(m::ceil(((cx_5931 as f64) - h_5937)));
            'l2: while ((x_5938 as f64) <= ((cx_5931 as f64) + h_5937)) {
                self.f_q_833_0(x_5938, y_5936, &c_5934, a_5935);
                x_5938 = x_5938 + 1;
            }
            y_5936 = y_5936 + 1;
        }
    }

    fn f_glo_838_1(&self, cx_5947: i64, cy_5948: i64, r_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5952: Ta<f32> = <Ta<f32>>::u();
        let mut n_5953: i64 = 0;
        let mut x_5954: i64 = 0;
        let mut y_5955: i64 = 0;
        let mut d_5956: f64 = f64::NAN;
        let mut i_5957: i64 = 0;
        let mut cx_2_8742: i64 = 0;
        let mut cy_2_8743: i64 = 0;
        let mut y_3_8745: i64 = 0;
        let mut x_3_8747: i64 = 0;
        let mut d_3_8749: f64 = f64::NAN;
        cx_2_8742 = cx_5947;;
        cy_2_8743 = cy_5948;;
        g_5952 = self.g_GM_5779.get((r_5949 as f64));
        n_5953 = ((2 * r_5949) + 1);
        if (a_5951 <= 0.01) {
            return;
        }
        if !g_5952.clone().some() {
            g_5952 = { let t0 = r_5949; let t1 = Ta::<f32>::new(((n_5953 * n_5953) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5955 = (-r_5949);;
            'l1: while (y_5955 <= r_5949) {
                x_5954 = (-r_5949);;
                'l2: while (x_5954 <= r_5949) {
                    d_5956 = m::max(0.0, (1.0 - (m::sqrt((((x_5954 * x_5954) + (y_5955 * y_5955)) as f64)) / (r_5949 as f64))));;
                    g_5952.set(((((y_5955 + r_5949) * n_5953) + x_5954) + r_5949), ((d_5956 * d_5956) * (1.6 - (0.6 * d_5956))));;
                    x_5954 = x_5954 + 1;
                }
                y_5955 = y_5955 + 1;
            }
        }
        y_3_8745 = 0.max((cy_2_8743 - r_5949));;
        'l3: while (y_3_8745 <= (64 - 1).min((cy_2_8743 + r_5949))) {
            x_3_8747 = 0.max((cx_2_8742 - r_5949));;
            'l4: while (x_3_8747 <= (128 - 1).min((cx_2_8742 + r_5949))) {
                'c4: {
                    d_3_8749 = (g_5952.get(((((((y_3_8745 - cy_2_8743) + r_5949) * n_5953) + x_3_8747) - cx_2_8742) + r_5949)) * a_5951);;
                    if !tr(d_3_8749) {
                        break 'c4;
                    }
                    i_5957 = (((y_3_8745 * 128) + x_3_8747) * 3);;
                    l_g_fb_5.set(i_5957, m::min(255.0, ((l_g_fb_5.geti(i_5957) as f64) + (c_5950.get(0) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 1), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 1)) as f64) + (c_5950.get(1) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 2), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 2)) as f64) + (c_5950.get(2) * d_3_8749))));;
                }
                x_3_8747 = x_3_8747 + 1;
            }
            y_3_8745 = y_3_8745 + 1;
        }
    }

    fn f_q_833_1(&self, x_5910: i64, y_5911: i64, c_5912: [f64; 3], a_5913: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = x_5910;;
        y_2_8728 = y_5911;;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (a_5913.is_nan() || (a_5913 >= 1.0)) {
            l_g_fb_5.set(i_5914, c_5912[0]);;
            l_g_fb_5.set((i_5914 + 1), c_5912[1]);;
            l_g_fb_5.set((i_5914 + 2), c_5912[2]);;
        } else {
            if (a_5913 > 0.0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912[0] - (l_g_fb_5.geti(i_5914) as f64)) * a_5913)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912[1] - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * a_5913)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912[2] - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * a_5913)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_bar_834_1(&self, x_5915: i64, y_5916: i64, w_5917: i64, h_5918: i64, c_5919: [f64; 3], a_5920: f64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = x_5915;;
        y_2_8730 = y_5916;;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while (i_5922 < w_5917) {
                self.f_q_833_1((x_2_8729 + i_5922), (y_2_8730 + j_5921), c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_dsc_836_1(&self, cx_5931: i64, cy_5932: i64, r_5933: f64, c_5934: [f64; 3], a_5935: f64) {
        let mut y_5936: i64 = 0;
        let mut h_5937: f64 = f64::NAN;
        let mut x_5938: i64 = 0;
        if (r_5933 < 1.5) {
            self.f_bar_834_1(cx_5931, cy_5932, 2, 2, c_5934, a_5935);
            return;
        }
        y_5936 = i64f(m::ceil(((cy_5932 as f64) - r_5933)));
        'l1: while ((y_5936 as f64) <= ((cy_5932 as f64) + r_5933)) {
            h_5937 = m::sqrt(m::max(0.0, ((r_5933 * r_5933) - (((y_5936 - cy_5932) * (y_5936 - cy_5932)) as f64))));
            x_5938 = i64f(m::ceil(((cx_5931 as f64) - h_5937)));
            'l2: while ((x_5938 as f64) <= ((cx_5931 as f64) + h_5937)) {
                self.f_q_833_1(x_5938, y_5936, c_5934, a_5935);
                x_5938 = x_5938 + 1;
            }
            y_5936 = y_5936 + 1;
        }
    }

    fn f_wrap_870_0(&self, v_6098: f64, n_6099: i64) -> f64 {
        return (((v_6098 % (n_6099 as f64)) + (n_6099 as f64)) % (n_6099 as f64));
    }

    fn f_poly_871(&self, L_6100: &Arr<[f64; 2]>, x_6101: i64) -> f64 {
        let mut i_6102: i64 = 0;
        i_6102 = 1;
        'l1: while (i_6102 < L_6100.len()) {
            if ((x_6101 as f64) <= L_6100.at(i_6102)[0]) {
                return self.f_lerp_829(L_6100.at((i_6102 - 1))[1], L_6100.at(i_6102)[1], (((x_6101 as f64) - L_6100.at((i_6102 - 1))[0]) / (L_6100.at(i_6102)[0] - L_6100.at((i_6102 - 1))[0])));
            }
            i_6102 = i_6102 + 1;
        }
        return L_6100.at((L_6100.len() - 1))[1];
    }

    fn f_n1_851(&self, x_6049: f64, s_6050: i64) -> f64 {
        let mut i_6051: i64 = 0;
        let mut f_6052: f64 = f64::NAN;
        let mut f_2_8789: f64 = f64::NAN;
        i_6051 = i64f(m::floor(x_6049));
        f_6052 = (x_6049 - (i_6051 as f64));
        f_2_8789 = ((f_6052 * f_6052) * (3.0 - (2.0 * f_6052)));;
        return self.f_lerp_829(self.f_hs_831_1((i_6051 + (s_6050 * 131))), self.f_hs_831_1(((i_6051 + 1) + (s_6050 * 131))), f_2_8789);
    }

    fn f_q_833_2(&self, x_5910: i64, y_5911: i64, c_5912: &Arr<f64>, a_5913: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = x_5910;;
        y_2_8728 = y_5911;;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (false || (a_5913 >= 1)) {
            l_g_fb_5.set(i_5914, c_5912.get(0));;
            l_g_fb_5.set((i_5914 + 1), c_5912.get(1));;
            l_g_fb_5.set((i_5914 + 2), c_5912.get(2));;
        } else {
            if (a_5913 > 0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912.get(0) - (l_g_fb_5.geti(i_5914) as f64)) * (a_5913 as f64))); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912.get(1) - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * (a_5913 as f64))); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912.get(2) - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * (a_5913 as f64))); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_mass_883(&self, x0_6262: i64, y0_6263: i64, m_6264: &R<S21>, sd_6265: i64, hi_6266: &Arr<f64>, md_6267: &Arr<f64>, lo_6268: &Arr<f64>, a_6269: i64) {
        let mut x_6270: i64 = 0;
        let mut top_6271: i64 = 0;
        let mut b_6272: i64 = 0;
        let mut h_6273: i64 = 0;
        let mut y_6274: i64 = 0;
        let mut n_6275: f64 = f64::NAN;
        let mut c_6276: Arr<f64> = <Arr<f64>>::u();
        n_6275 = m_6264.t_.r().at((m_6264.t_.r().len() - 1))[0];
        x_6270 = 0;;
        'l1: while ((x_6270 as f64) <= n_6275) {
            'c1: {
                if (((x0_6262 + x_6270) < 0) || ((x0_6262 + x_6270) >= 128)) {
                    break 'c1;
                }
                top_6271 = i64f(m::round(((self.f_poly_871(&m_6264.t_.get(), x_6270) + (2.6 * (self.f_n1_851(((x_6270 as f64) / 2.7), sd_6265) - 0.5))) + (1.6 * (self.f_n1_851(((x_6270 as f64) / 7.0), (sd_6265 + 2)) - 0.5)))));;
                b_6272 = i64f(m::round((m_6264.b_.get() + (1.2 * self.f_n1_851(((x_6270 as f64) / 6.0), (sd_6265 + 4))))));;
                if (((x_6270 < 2) || ((x_6270 as f64) > (n_6275 - 2.0))) && (self.f_n1_851(((x_6270 as f64) / 1.6), (sd_6265 + 6)) < 0.4)) {
                    break 'c1;
                }
                h_6273 = (b_6272 - top_6271);;
                y_6274 = 0;;
                'l2: while (y_6274 < h_6273) {
                    c_6276 = (if (y_6274 < (if (h_6273 > 6) { 3 } else { (if (h_6273 > 3) { 2 } else { 1 }) })) { hi_6266.clone() } else { (if ((y_6274 >= (h_6273 - 1.max(i64f(m::round(((h_6273 as f64) * 0.28)))))) && (h_6273 > 3)) { lo_6268.clone() } else { md_6267.clone() }) });;
                    self.f_q_833_2((x0_6262 + x_6270), ((y0_6263 + top_6271) + y_6274), &c_6276, a_6269);
                    y_6274 = y_6274 + 1;
                }
            }
            x_6270 = x_6270 + 1;
        }
    }

    fn f_bar_834_2(&self, x_5915: f64, y_5916: f64, w_5917: i64, h_5918: i64, c_5919: &Arr<f64>, a_5920: f64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = i64f(m::round(x_5915));;
        y_2_8730 = i64f(m::round(y_5916));;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while (i_5922 < w_5917) {
                self.f_q_833_0((x_2_8729 + i_5922), (y_2_8730 + j_5921), &c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_streaks_884(&self, n_6277: i64, a_6278: f64, c_6279: &Arr<f64>, y0_6280: i64, y1_6281: i64, th_6282: f64, sd_6283: i64) {
        let mut i_6284: i64 = 0;
        let mut L_6285: f64 = f64::NAN;
        let mut x_6286: f64 = f64::NAN;
        let mut y_6287: f64 = f64::NAN;
        let mut b_6288: i64 = 0;
        let mut h_6289: f64 = f64::NAN;
        i_6284 = 0;;
        'l1: while (i_6284 < n_6277) {
            L_6285 = (46.0 + (self.f_hs_831_1(((i_6284 * 3) + sd_6283)) * 48.0));;
            x_6286 = (self.f_wrap_870_0(((((i_6284 * 57) as f64) + (self.f_hs_831_1((i_6284 + sd_6283)) * 40.0)) + (self.g_s_5823.r().d[21].get() * (0.5 + (self.f_hs_831_1((i_6284 * 7)) * 0.6)))), 226) - 96.0);;
            y_6287 = ((y0_6280 as f64) + (((y1_6281 - y0_6280) as f64) * self.f_hs_831_0((((i_6284 as f64) * 5.3) + (sd_6283 as f64)))));;
            b_6288 = 0;;
            'l2: while ((b_6288 as f64) < L_6285) {
                h_6289 = ((th_6282 * m::pow(m::sin((((b_6288 as f64) / L_6285) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_851(((b_6288 as f64) / 9.0), (i_6284 + sd_6283))));;
                if (h_6289 > 0.4) {
                    self.f_bar_834_2((x_6286 + (b_6288 as f64)), y_6287, 1, i64f(m::round(h_6289)), &c_6279, a_6278);
                }
                b_6288 = b_6288 + 1;
            }
            i_6284 = i_6284 + 1;
        }
    }

    fn f_bar_834_3(&self, x_5915: f64, y_5916: f64, w_5917: i64, h_5918: i64, c_5919: &Arr<f64>, a_5920: i64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = i64f(m::round(x_5915));;
        y_2_8730 = i64f(m::round(y_5916));;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while (i_5922 < w_5917) {
                self.f_q_833_2((x_2_8729 + i_5922), (y_2_8730 + j_5921), &c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_sm_830_2(&self, p_5902: f64, a_5903: i64, b_5904: i64) -> f64 {
        let mut t_5905: f64 = f64::NAN;
        t_5905 = self.f_clamp_828_0(((p_5902 - (a_5903 as f64)) / ((b_5904 - a_5903) as f64)), 0, 1);
        return ((t_5905 * t_5905) * (3.0 - (2.0 * t_5905)));
    }

    fn f_ceiling_885(&self, a_6290: f64, y0_6291: i64, c_6292: &Arr<f64>, c2_6293: &Arr<f64>, amp_6294: f64, sd_6295: i64) {
        let mut x_6296: i64 = 0;
        let mut y_6297: i64 = 0;
        let mut u_6298: i64 = 0;
        let mut v_6299: i64 = 0;
        x_6296 = 0;;
        'l1: while (x_6296 < 128) {
            u_6298 = i64f(m::round(((((y0_6291 as f64) + ((amp_6294 * (self.f_n1_851((((x_6296 as f64) - self.g_s_5823.r().d[21].get()) / 21.0), sd_6295) - 0.5)) * 2.0)) + ((amp_6294 * 0.6) * (self.f_n1_851((((x_6296 as f64) - self.g_s_5823.r().d[21].get()) / 6.0), (sd_6295 + 1)) - 0.5))) - ((1.0 - self.f_sm_830_2(a_6290, 0, 1)) * ((y0_6291 as f64) + (amp_6294 * 2.0))))));;
            v_6299 = (2 + i64f(m::round((2.4 * self.f_n1_851((((x_6296 as f64) - self.g_s_5823.r().d[21].get()) / 13.0), (sd_6295 + 2))))));;
            y_6297 = 0;;
            'l2: while (y_6297 < u_6298) {
                self.f_q_833_2(x_6296, y_6297, &(if (y_6297 >= (u_6298 - v_6299)) { c2_6293.clone() } else { c_6292.clone() }), 1);
                y_6297 = y_6297 + 1;
            }
            x_6296 = x_6296 + 1;
        }
    }

    fn f_sm_830_3(&self, p_5902: i64, a_5903: i64, b_5904: i64) -> f64 {
        let mut t_5905: f64 = f64::NAN;
        t_5905 = self.f_clamp_828_0((((p_5902 - a_5903) as f64) / ((b_5904 - a_5903) as f64)), 0, 1);
        return ((t_5905 * t_5905) * (3.0 - (2.0 * t_5905)));
    }

    fn f_idn_589(&self, s_3738: Sym) -> f64 {
        let mut i_3739: i64 = 0;
        let mut h_3740: f64 = f64::NAN;
        h_3740 = 7.0;
        i_3739 = 0;;
        'l1: while (i_3739 < self.st.len(s_3738)) {
            h_3740 = (((h_3740 * 31.0) + self.st.code_at(s_3738, (i_3739 as f64))) % 9973.0);;
            i_3739 = i_3739 + 1;
        }
        return h_3740;
    }

    fn f_make_595(&self, c_3782: &R<S22>) -> R<S16> {
        let mut f_3783: R<S16> = <R<S16>>::u();
        f_3783 = R::new(S16 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3782.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3782.tint_.get().is_nan()) { 0.45 } else { c_3782.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3782.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3782.rain_.get().is_nan()) { 1.0 } else { c_3782.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3782.ground_.get(); if tr(t7) { t7 } else { c_3782.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3782.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3782.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3782.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3782.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3782.haze_.get().is_nan()) { 0.2 } else { c_3782.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3782.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3782.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3782.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3782.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3782.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3782.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3782.flash_.get().is_nan()) { 1.0 } else { c_3782.flash_.get() })), top_: Cell::new((if (c_3782.top_.get().is_nan()) { 1.0 } else { c_3782.top_.get() })), pt_: Cell::new(0.0) });
        f_3783.sy_.set(((f_3783.base_.get() - f_3783.top_.get()) / 29.0));;
        f_3783.sa_.set(m::min((f_3783.sy_.get() * 1.08), 1.0));;
        if !f_3783.free_.get().some() {
            f_3783.free_.set([f_3783.x0_.get(), f_3783.x1_.get()]);;
        }
        f_3783.sx_.set((if (c_3782.size_.get() == Sym(139)) { 1.0 } else { (if (c_3782.size_.get() == Sym(140)) { 0.66 } else { (if (c_3782.size_.get() == Sym(141)) { 0.42 } else { ((c_3782.size_.get().some() || tr(m::min(1.0, (f_3783.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3783.sx_.set(m::max(f_3783.sx_.get(), (((f_3783.x1_.get() - f_3783.x0_.get()) + 12.0) / 148.0)));;
        return f_3783.clone();
    }

    fn f_cl_590_0(&self, v_3741: f64, a_3742: f64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_hs_588_0(&self, a_3735: f64, b_3736: i64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + ((b_3736 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_deal_597(&self, b_3796: i64, K_3788: i64, id_3784: f64) -> Arr<f64> {
        let mut i_3797: i64 = 0;
        let mut j_3798: i64 = 0;
        let mut v_3799: f64 = f64::NAN;
        let mut o_3800: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7715: i64 = 0;
        o_3800 = Arr::<f64>::of(vec![]);
        i_3797 = 0;;
        'l1: while (i_3797 < K_3788) {
            let _ = o_3800.push((i_3797 as f64));
            i_3797 = i_3797 + 1;
        }
        i_2_7715 = (K_3788 - 1);;
        'l2: while (i_2_7715 > 0) {
            j_3798 = i64f(m::floor((self.f_hs_588_0((id_3784 + ((b_3796 * 17) as f64)), i_2_7715) * ((i_2_7715 + 1) as f64))));;
            v_3799 = o_3800.get(i_2_7715);;
            o_3800.set(i_2_7715, o_3800.get(j_3798));;
            o_3800.set(j_3798, v_3799);;
            i_2_7715 = i_2_7715 - 1;
        }
        return o_3800.clone();
    }

    fn f_hs_588_1(&self, a_3735: f64, b_3736: f64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + (b_3736 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_pick_596(&self, id_3784: f64, n_3785: f64, only_3786: Sym) -> f64 {
        let mut L_3787: Sym = Sym(0);
        let mut K_3788: i64 = 0;
        let mut b_3789: i64 = 0;
        let mut i_3790: i64 = 0;
        let mut o_3791: Arr<f64> = <Arr<f64>>::u();
        let mut p_3792: f64 = f64::NAN;
        let mut v_3793: Sym = Sym(0);
        let mut V_3794: Arr<f64> = <Arr<f64>>::u();
        L_3787 = { let t0 = only_3786; if t0.some() { t0 } else { Sym(142) } };
        K_3788 = self.st.len(L_3787);
        b_3789 = i64f(m::floor((n_3785 / (K_3788 as f64))));
        V_3794 = Arr::<f64>::of(vec![]);
        o_3791 = (if (K_3788 == 2) { Arr::<f64>::of(vec![(id_3784 % 2.0), (1.0 - (id_3784 % 2.0))]) } else { self.f_deal_597(b_3789, K_3788, id_3784) });;
        if ((K_3788 > 2) && (b_3789 > 0)) {
            p_3792 = (self.f_deal_597((b_3789 - 1), K_3788, id_3784)).get((K_3788 - 1));;
            if same(o_3791.get(0), p_3792) {
                o_3791.set(0, o_3791.get(1));;
                o_3791.set(1, p_3792);;
            }
        }
        v_3793 = self.st.char_at(L_3787, o_3791.getf((n_3785 - ((b_3789 * K_3788) as f64))));;
        i_3790 = 0;;
        'l1: while (i_3790 < 11) {
            if (self.st.char_at(self.g_DATA_3702.at(i_3790).n_.get(), 0.0) == v_3793) {
                let _ = V_3794.push((i_3790 as f64));
            }
            i_3790 = i_3790 + 1;
        }
        return V_3794.clone().getf((((b_3789 + i64f(m::floor((self.f_hs_588_1(id_3784, self.st.code_at(v_3793, 0.0)) * (V_3794.len() as f64))))) as f64) % (V_3794.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3741: f64, a_3742: i64, b_3743: i64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_cl_590_2(&self, v_3741: f64, a_3742: f64, b_3743: i64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_nz_591(&self, x_3744: f64, y_3745: f64) -> f64 {
        let l_g_NZ_3708 = self.g_NZ_3708.sl();
        let mut i_3746: i64 = 0;
        let mut j_3747: i64 = 0;
        let mut f_3748: f64 = f64::NAN;
        let mut g_3749: f64 = f64::NAN;
        let mut a_3750: i64 = 0;
        let mut b_3751: i64 = 0;
        let mut j_2_7699: i64 = 0;
        let mut f_2_7700: f64 = f64::NAN;
        let mut g_2_7701: f64 = f64::NAN;
        i_3746 = i64f(m::floor(x_3744));
        j_3747 = i64f(m::floor(y_3745));
        f_3748 = (x_3744 - (i_3746 as f64));
        g_3749 = (y_3745 - (j_3747 as f64));
        f_2_7700 = ((f_3748 * f_3748) * (3.0 - (2.0 * f_3748)));;
        g_2_7701 = ((g_3749 * g_3749) * (3.0 - (2.0 * g_3749)));;
        a_3750 = i32i(i32i((i32i(j_3747) & i32i(63))) << (6 & 31));;
        b_3751 = i32i(i32i((i32i((j_3747 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7699 = (i32i((i_3746 + 1)) & i32i(63));;
        i_3746 = (i32i(i_3746) & i32i(63));;
        return ((((l_g_NZ_3708.get((a_3750 + i_3746)) * (1.0 - f_2_7700)) + (l_g_NZ_3708.get((a_3750 + j_2_7699)) * f_2_7700)) * (1.0 - g_2_7701)) + (((l_g_NZ_3708.get((b_3751 + i_3746)) * (1.0 - f_2_7700)) + (l_g_NZ_3708.get((b_3751 + j_2_7699)) * f_2_7700)) * g_2_7701));
    }

    fn f_cl_590_3(&self, v_3741: f64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_fit_598(&self, f_3801: &R<S16>) {
        let mut k_3802: R<S4> = <R<S4>>::u();
        let mut M_3803: R<S3> = <R<S3>>::u();
        let mut v1_3804: f64 = f64::NAN;
        let mut v2_3805: f64 = f64::NAN;
        let mut v3_3806: f64 = f64::NAN;
        let mut u_3807: f64 = f64::NAN;
        let mut sx_3808: f64 = f64::NAN;
        let mut sy_3809: f64 = f64::NAN;
        let mut w_3810: i64 = 0;
        let mut h_3811: i64 = 0;
        let mut s_3812: i64 = 0;
        let mut fl_3813: bool = false;
        let mut x_3814: i64 = 0;
        let mut y_3815: i64 = 0;
        let mut i_3816: i64 = 0;
        let mut j_3817: i64 = 0;
        let mut a_3818: f64 = f64::NAN;
        let mut b_3819: f64 = f64::NAN;
        let mut c_3820: f64 = f64::NAN;
        let mut d_3821: f64 = f64::NAN;
        let mut e_3822: f64 = f64::NAN;
        let mut g_3823: i64 = 0;
        let mut p_3824: f64 = f64::NAN;
        let mut q_3825: f64 = f64::NAN;
        let mut A_3826: Ta<f32> = <Ta<f32>>::u();
        let mut H_3827: Ta<f32> = <Ta<f32>>::u();
        let mut U_3828: Ta<f32> = <Ta<f32>>::u();
        let mut m_3829: R<S23> = <R<S23>>::u();
        let mut cw_3830: f64 = f64::NAN;
        let mut lo_3831: f64 = f64::NAN;
        let mut hi_3832: f64 = f64::NAN;
        let mut ma_3833: f64 = f64::NAN;
        let mut mb_3834: f64 = f64::NAN;
        let mut y_2_7718: i64 = 0;
        let mut y_3_7719: i64 = 0;
        let mut y_4_7720: i64 = 0;
        let mut y_5_7721: i64 = 0;
        let mut y_6_7722: i64 = 0;
        let mut x_3_7724: i64 = 0;
        let mut x_4_7725: i64 = 0;
        let mut x_5_7726: i64 = 0;
        let mut d_3_7728: f64 = f64::NAN;
        let mut c_3_7730: i64 = 0;
        let mut c_4_7731: i64 = 0;
        let mut c_5_7732: i64 = 0;
        let mut b_3_7734: f64 = f64::NAN;
        let mut a_3_7736: f64 = f64::NAN;
        let mut a_4_7737: f64 = f64::NAN;
        let mut i_3_7739: i64 = 0;
        let mut i_4_7740: i64 = 0;
        let mut i_5_7741: i64 = 0;
        let mut p_3_7743: i64 = 0;
        let mut p_4_7744: f64 = f64::NAN;
        let mut j_3_7746: i64 = 0;
        let mut j_4_7747: i64 = 0;
        let mut q_3_7749: i64 = 0;
        let mut q_4_7750: f64 = f64::NAN;
        let mut g_3_7752: i64 = 0;
        let mut g_4_7753: f64 = f64::NAN;
        let mut g_5_7754: f64 = f64::NAN;
        let mut g_6_7755: f64 = f64::NAN;
        let mut g_7_7756: f64 = f64::NAN;
        let mut g_8_7757: f64 = f64::NAN;
        let mut e_3_7759: f64 = f64::NAN;
        let mut e_4_7760: R<S24> = <R<S24>>::u();
        let mut hi_3_7763: f64 = f64::NAN;
        let mut lo_3_7765: f64 = f64::NAN;
        k_3802 = self.g_DATA_3702.getf(f_3801.kind_.get());
        M_3803 = self.f_open_592(f_3801.kind_.get());
        v1_3804 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 1);
        v2_3805 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 2);
        v3_3806 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 4);
        sx_3808 = ((if tr(k_3802.c_.get()) { f_3801.sx_.get() } else { f_3801.sa_.get() }) * (1.0 + (0.07 * v1_3804)));
        sy_3809 = (f_3801.sy_.get() * (0.95 + (0.07 * v2_3805)));
        w_3810 = i64f(m::ceil((148.0 * sx_3808)));
        h_3811 = i64f(m::ceil((40.0 * sy_3809)));
        s_3812 = (w_3810 + 2);
        fl_3813 = (f_3801.light_.get() > 0.0);
        A_3826 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        H_3827 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        U_3828 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        cw_3830 = (f_3801.x1_.get() - f_3801.x0_.get());
        y_3815 = 0;;
        'l1: while (y_3815 < h_3811) {
            x_3814 = 0;;
            'l2: while (x_3814 < w_3810) {
                a_3818 = { let a_ = { let a_ = { let a_ = 0.0; d_3821 = a_; a_ }; c_3820 = a_; a_ }; b_3819 = a_; a_ };;
                i_3816 = i64f(m::floor(((y_3815 as f64) / sy_3809)));;
                'l3: loop {
                    p_3824 = (m::min(((i_3816 + 1) as f64), (((y_3815 + 1) as f64) / sy_3809)) - m::max((i_3816 as f64), ((y_3815 as f64) / sy_3809)));;
                    if ((i_3816 < 40) && (p_3824 > 0.0)) {
                        j_3817 = i64f(m::floor(((x_3814 as f64) / sx_3808)));;
                        'l4: loop {
                            q_3825 = (m::min(((j_3817 + 1) as f64), (((x_3814 + 1) as f64) / sx_3808)) - m::max((j_3817 as f64), ((x_3814 as f64) / sx_3808)));;
                            if ((j_3817 < 148) && (q_3825 > 0.0)) {
                                g_3823 = ((i_3816 * 148) + (if fl_3813 { ((148 - 1) - j_3817) } else { j_3817 }));;
                                e_3822 = (((p_3824 * q_3825) * (M_3803.A_.r().geti(g_3823) as f64)) / 3.0);;
                                a_3818 = (a_3818 + e_3822);;
                                b_3819 = (b_3819 + (e_3822 * (M_3803.H_.r().geti(g_3823) as f64)));;
                                c_3820 = (c_3820 + (e_3822 * (M_3803.U_.r().geti(g_3823) as f64)));;
                                d_3821 = (d_3821 + (p_3824 * q_3825));;
                            }
                            j_3817 = j_3817 + 1;
                            if !(((j_3817 as f64) < (((x_3814 + 1) as f64) / sx_3808))) { break; }
                        }
                    }
                    i_3816 = i_3816 + 1;
                    if !(((i_3816 as f64) < (((y_3815 + 1) as f64) / sy_3809))) { break; }
                }
                g_3_7752 = ((((y_3815 + 1) * s_3812) + x_3814) + 1);;
                if (a_3818 > 0.0) {
                    A_3826.set(g_3_7752, (a_3818 / d_3821));;
                    H_3827.set(g_3_7752, ((b_3819 / a_3818) / 15.0));;
                    U_3828.set(g_3_7752, ((c_3820 / a_3818) / 15.0));;
                }
                x_3814 = x_3814 + 1;
            }
            y_3815 = y_3815 + 1;
        }
        e_3_7759 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3808))));;
        if (e_3_7759 > 1.01) {
            i_3_7739 = 0;;
            'l5: while (i_3_7739 < A_3826.len()) {
                { let t0 = i_3_7739; let t1 = self.f_cl_590_1((0.45 + ((H_3827.get(i_3_7739) - 0.45) * e_3_7759)), 0, 1); H_3827.set(t0, t1); };
                { let t2 = i_3_7739; let t3 = self.f_cl_590_1((0.4 + ((U_3828.get(i_3_7739) - 0.4) * e_3_7759)), 0, 1); U_3828.set(t2, t3); };
                i_3_7739 = i_3_7739 + 1;
            }
        }
        m_3829 = {  let t4 = R::new(S23 { w_: Cell::new((w_3810 as f64)), h_: Cell::new((h_3811 as f64)), sx_: Cell::new(sx_3808), sy_: Cell::new(sy_3809), A_: JC::new(A_3826.clone()), H_: JC::new(H_3827.clone()), U_: JC::new(U_3828.clone()), a_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), t_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), by_: JC::new(Ta::<i16>::new((w_3810 as f64))), ty_: JC::new(Ta::<i16>::new((w_3810 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3810 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3811 as f64))), rn_: JC::new(k_3802.r_.get()), fl_: Cell::new(fl_3813), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3801.m_.set(t4.clone()); t4 };;
        x_3_7724 = 0;;
        'l6: while (x_3_7724 < w_3810) {
            { let t8 = m_3829.by_.get(); let t9 = x_3_7724; let t10 = { let t5 = m_3829.ty_.get(); let t6 = x_3_7724; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7718 = 0;;
            'l7: while (y_2_7718 < h_3811) {
                if (A_3826.get(((((y_2_7718 + 1) * s_3812) + x_3_7724) + 1)) > 0.6) {
                    if (m_3829.ty_.r().geti(x_3_7724) < 0) {
                        m_3829.ty_.r().seti(x_3_7724, y_2_7718);;
                    }
                    m_3829.by_.r().seti(x_3_7724, y_2_7718);;
                }
                y_2_7718 = y_2_7718 + 1;
            }
            x_3_7724 = x_3_7724 + 1;
        }
        ma_3833 = 0.0;
        mb_3834 = 0.0;
        m_3829.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3829.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_7740 = 0;;
        'l8: while (i_4_7740 < 2) {
            c_3_7730 = 0;; y_3_7719 = 1;;
            'l9: while (y_3_7719 <= h_3811) {
                if (A_3826.get(((y_3_7719 * s_3812) + (if (i_4_7740 != 0) { (w_3810 - 1) } else { 2 }))) > 0.5) {
                    c_3_7730 = c_3_7730 + 1;
                }
                y_3_7719 = y_3_7719 + 1;
            }
            q_3_7749 = i64f({ let t11 = m_3829.L_.get(); let t12 = i_4_7740; let t13 = ((if (tr(k_3802.c_.get()) && ((c_3_7730 as f64) > (3.0 * sy_3809))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3808 * 1.1))) * self.f_cl_590_2((((c_3_7730 as f64) / 17.0) / sy_3809), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7760 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_7749 * h_3811) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7749 * h_3811) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7749 * h_3811) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7749 as f64))) });;
            let _ = m_3829.en_.r().push(e_4_7760.clone());
            d_3_7728 = (((f_3801.storm_.get() * 5.0) + (f_3801.id_.get() % 97.0)) + ((i_4_7740 * 40) as f64));;
            x_4_7725 = 0;;
            'l10: while (x_4_7725 < q_3_7749) {
                u_3807 = (((x_4_7725 as f64) + 0.5) / (q_3_7749 as f64));;
                j_3_7746 = (w_3810 - 1).min((3 + i64f(m::round(((x_4_7725 as f64) * 1.35)))));;
                if (i_4_7740 != 0) {
                    j_3_7746 = ((w_3810 - 1) - j_3_7746);;
                }
                g_4_7753 = m::max(0.0, (1.0 - (1.12 * u_3807)));;
                a_3_7736 = self.f_cl_590_2((m::pow(g_4_7753, 0.95) * (1.0 + ((0.55 * u_3807) * ((self.f_nz_591(((((x_4_7725 as f64) * 0.17) / sx_3808) + d_3_7728), 3.0) * 2.0) + self.f_nz_591(((((x_4_7725 as f64) * 0.45) / sx_3808) + d_3_7728), 9.0))))), 0.05, 1);;
                a_4_7737 = (1.0 - ((1.0 - a_3_7736) * m::min(1.0, ((x_4_7725 as f64) / 3.0))));;
                b_3_7734 = (((25.5 - (4.0 * u_3807)) + (3.0 * self.f_nz_591(((((x_4_7725 as f64) * 0.09) / sx_3808) + d_3_7728), 20.0))) * sy_3809);;
                lo_3831 = { let a_ = -1.0; hi_3832 = a_; a_ };;
                y_4_7720 = (h_3811 - 1);;
                'l11: while (y_4_7720 >= 0) {
                    if (A_3826.get(((((y_4_7720 + 1) * s_3812) + j_3_7746) + 1)) > 0.5) {
                        if (hi_3832 < 0.0) {
                            hi_3832 = (y_4_7720 as f64);;
                        }
                        lo_3831 = (y_4_7720 as f64);;
                    } else {
                        if ((hi_3832 >= 0.0) && ((lo_3831 - (y_4_7720 as f64)) > (1.5 * sy_3809))) {
                            break 'l11;
                        }
                    }
                    y_4_7720 = y_4_7720 - 1;
                }
                if ((x_4_7725 != 0) && (hi_3832 >= 0.0)) {
                    lo_3831 = (ma_3833 + ((lo_3831 - ma_3833) * 0.25));;
                    hi_3832 = (mb_3834 + ((hi_3832 - mb_3834) * 0.25));;
                } else {
                    if (x_4_7725 != 0) {
                        lo_3831 = ma_3833;;
                        hi_3832 = mb_3834;;
                    }
                }
                ma_3833 = lo_3831;;
                mb_3834 = hi_3832;;
                e_4_7760.m_.r().set(x_4_7725, (0.85 * m::min(1.0, (((x_4_7725 + 1) as f64) / 4.0))));;
                y_5_7721 = 0;;
                'l12: while (y_5_7721 < h_3811) {
                    'c12: {
                        g_5_7754 = (b_3_7734 + ((((y_5_7721 as f64) + 0.5) - b_3_7734) / (if ((y_5_7721 as f64) < b_3_7734) { a_4_7737 } else { (0.2 + (0.8 * a_4_7737)) })));;
                        p_3_7743 = i64f(m::floor(g_5_7754));;
                        if (((p_3_7743 < 0) && (k_3802.c_.get() == 2.0)) && (p_3_7743 > (-5))) {
                            p_3_7743 = 0;;
                        }
                        c_4_7731 = ((y_5_7721 * q_3_7749) + x_4_7725);;
                        if ((p_3_7743 < 0) || (p_3_7743 >= h_3811)) {
                            e_4_7760.k_.r().seti(c_4_7731, 0);;
                            break 'c12;
                        }
                        e_4_7760.p_.r().seti(c_4_7731, ((p_3_7743 * w_3810) + j_3_7746));;
                        g_6_7755 = ((0.5 + (self.f_nz_591((((((x_4_7725 as f64) * 0.1) / sx_3808) + ((y_5_7721 as f64) * 0.05)) + d_3_7728), ((((y_5_7721 as f64) * 0.62) / sy_3809) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7725 as f64) * 0.31) / sx_3808) + d_3_7728), ((((y_5_7721 as f64) * 0.9) / sy_3809) + 31.0)) * 0.45));;
                        { let t14 = e_4_7760.k_.get(); let t15 = c_4_7731; let t16 = self.f_cl_590_1((((g_6_7755 + 0.62) - ((1.25 * u_3807) * m::sqrt(u_3807))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7743 as f64) < (lo_3831 - 1.0)) {
                            { let t17 = e_4_7760.k_.get(); let t18 = c_4_7731; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7725 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7756 = self.f_cl_590_1((((p_3_7743 as f64) - lo_3831) / m::max(1.0, (hi_3832 - lo_3831))), 0, 1);;
                        { let t21 = e_4_7760.v_.get(); let t22 = c_4_7731; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7756)) + (0.4 * self.f_nz_591(((((x_4_7725 as f64) * 0.13) / sx_3808) + d_3_7728), ((((y_5_7721 as f64) * 0.3) / sy_3809) + 50.0)))) + ((if ((((if (i_4_7740 != 0) { 1 } else { (-1) }) as f64) * f_3801.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3807 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7721 = y_5_7721 + 1;
                }
                x_4_7725 = x_4_7725 + 1;
            }
            i_4_7740 = i_4_7740 + 1;
        }
        m_3829.F_.set(Ta::<f32>::new(((w_3810 * h_3811) as f64)));;
        i_5_7741 = 0;;
        'l13: while (i_5_7741 < 2) {
            if !tr(m_3829.L_.r().get(i_5_7741)) {
                y_6_7722 = 0;;
                'l14: while (y_6_7722 < h_3811) {
                    'c14: {
                        x_5_7726 = 0;;
                        'l15: while ((x_5_7726 < w_3810) && (A_3826.get((((y_6_7722 + 1) * s_3812) + (if (i_5_7741 != 0) { (w_3810 - x_5_7726) } else { (x_5_7726 + 1) }))) < 0.3)) {
                            m_3829.F_.r().seti(((y_6_7722 * w_3810) + (if (i_5_7741 != 0) { ((w_3810 - 1) - x_5_7726) } else { x_5_7726 })), 1);;
                            x_5_7726 = x_5_7726 + 1;
                        }
                        if (x_5_7726 >= w_3810) {
                            break 'c14;
                        }
                        j_4_7747 = 0;;
                        'l16: while ((j_4_7747 < 26) && ((x_5_7726 + j_4_7747) < w_3810)) {
                            c_5_7732 = (if (i_5_7741 != 0) { (((w_3810 - 1) - x_5_7726) - j_4_7747) } else { (x_5_7726 + j_4_7747) });;
                            g_8_7757 = ((0.45 + (self.f_nz_591(((((c_5_7732 as f64) * 0.09) / sx_3808) + ((i_5_7741 * 40) as f64)), ((((y_6_7722 as f64) * 0.34) / sy_3809) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7732 as f64) * 0.3) / sx_3808), ((((y_6_7722 as f64) * 0.8) / sy_3809) + 90.0)) * 0.35));;
                            { let t24 = m_3829.F_.get(); let t25 = ((y_6_7722 * w_3810) + c_5_7732); let t26 = m::max(m_3829.F_.r().get(((y_6_7722 * w_3810) + c_5_7732)), (1.0 - self.f_cl_590_1((((j_4_7747 as f64) - (sx_3808 * ((6.5 * self.f_cl_590_3(g_8_7757, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7722 as f64) / sy_3809) - 25.5) - (2.0 * self.f_nz_591((((c_5_7732 as f64) * 0.1) / sx_3808), 7.0)))))) * self.f_cl_590_1(((((y_6_7722 as f64) / sy_3809) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7747 = j_4_7747 + 1;
                        }
                    }
                    y_6_7722 = y_6_7722 + 1;
                }
            }
            i_5_7741 = i_5_7741 + 1;
        }
        m_3829.c_.set(k_3802.c_.get());;
        p_4_7744 = ((if fl_3813 { (148.0 - (k_3802.f_.get() + 10.0)) } else { (k_3802.f_.get() + 10.0) }) * sx_3808);;
        q_4_7750 = (f_3801.free_.get()[1] - f_3801.free_.get()[0]);;
        f_3801.rest_.set(((((f_3801.free_.get()[0] + f_3801.free_.get()[1]) / 2.0) - p_4_7744) + (((v3_3806 - 0.5) * q_4_7750) * 0.4)));;
        lo_3_7765 = ((f_3801.x1_.get() - (w_3810 as f64)) + 4.0);;
        hi_3_7763 = (f_3801.x0_.get() - 4.0);;
        if !tr(k_3802.c_.get()) {
            lo_3_7765 = { let a_ = f_3801.rest_.get(); hi_3_7763 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3801.rest_.get(), lo_3_7765, hi_3_7763))) as f64); f_3801.rest_.set(t27); };
        m_3829.Y_.set((i64f(m::round(((f_3801.base_.get() - (30.0 * sy_3809)) + ((v2_3805 - 0.5) * 1.6)))) as f64));;
        f_3801.row_.set(0.0);;
        f_3801.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3741: i64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { (a_3742 as f64) } else { (if ((v_3741 as f64) > b_3743) { b_3743 } else { (v_3741 as f64) }) });
    }

    fn f_step_599(&self, f_3835: &R<S16>, w_3836: f64, t_3837: f64) -> R<S16> {
        let mut dt_3838: f64 = f64::NAN;
        let mut u_3839: f64 = f64::NAN;
        let mut i_3840: f64 = f64::NAN;
        let mut p_3841: f64 = f64::NAN;
        let mut a_3842: f64 = f64::NAN;
        let mut m_3843: R<S23> = <R<S23>>::u();
        let mut k_3844: f64 = f64::NAN;
        let mut x_3845: f64 = f64::NAN;
        let mut n_3846: f64 = f64::NAN;
        let mut w_2_7766: f64 = f64::NAN;
        let mut p_2_7767: i64 = 0;
        let mut p_3_7768: f64 = f64::NAN;
        let mut p_4_7769: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7770: i64 = 0;
        let mut a_3_7771: f64 = f64::NAN;
        let mut u_2_7772: f64 = f64::NAN;
        let mut u_3_7773: f64 = f64::NAN;
        let mut u_4_7774: f64 = f64::NAN;
        let mut i_3_7776: i64 = 0;
        let mut k_3_7778: f64 = f64::NAN;
        let mut k_4_7779: f64 = f64::NAN;
        dt_3838 = (t_3837 - f_3835.t_.get());
        f_3835.t_.set(t_3837);;
        if !((dt_3838 > 0.0) && (dt_3838 < 0.3)) {
            dt_3838 = (if (dt_3838 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7766 = self.f_cl_590_0(w_3836, 0.0, 1.0);;
        if !tr(f_3835.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3835.w_.set(t2); t2 }; f_3835.bolt_.set(t1); t1 }; f_3835.flash_.set(t0); };
            if (w_2_7766 < 0.004) {
                f_3835.born_.set(1.0);;
                return f_3835.clone();
            }
            f_3835.on_.set(1.0);;
            {  let t3 = f_3835.storm_.get(); let n_ = t3 + 1.0; f_3835.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3835.id_.get(), f_3835.storm_.get(), f_3835.only_.get()); f_3835.kind_.set(t4); };
            f_3835.side_.set(1.0);;
            f_3835.clk_.set(1e-9);;
            f_3835.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3835.id_.get(), f_3835.storm_.get()) * 1.6)); f_3835.tb_.set(t5); };
            f_3835.ub_.set(9.01);;
            f_3835.bid_.set(-1.0);;
            f_3835.u_.set((if tr(f_3835.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7766) + 1e-9) }));;
            self.f_fit_598(&f_3835);
        }
        m_3843 = f_3835.m_.get();;
        f_3835.born_.set(1.0);;
        p_3841 = (1.0 - w_2_7766);;
        a_3842 = (dt_3838 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3841 - f_3835.u_.get()))))), ((0.03 + (0.7 * (if (f_3835.side_.get() > 0.0) { (1.03 - f_3835.u_.get()) } else { (f_3835.u_.get() + 0.02) }))) + (if (f_3835.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3835.u_.set((if (p_3841 > f_3835.u_.get()) { m::min(p_3841, (f_3835.u_.get() + a_3842)) } else { m::max(p_3841, (f_3835.u_.get() - a_3842)) }));;
        f_3835.w_.set(w_2_7766);;
        u_3839 = self.f_cl_590_1(((f_3835.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3839 >= 0.999) && (w_2_7766 < 0.004)) {
            f_3835.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3835.bolt_.set(t7); t7 }; f_3835.flash_.set(t6); };
            return f_3835.clone();
        }
        f_3835.sl_.set(u_3839);;
        if (u_3839 == 0.0) {
            f_3835.side_.set(-1.0);;
        }
        n_3846 = (f_3835.from_.get() * f_3835.side_.get());;
        f_3835.X_.set(((f_3835.rest_.get() + (if (n_3846 < 0.0) { ((-u_3839) * ((((f_3835.rest_.get() + m_3843.w_.get()) + m_3843.L_.r().get(1)) - f_3835.x0_.get()) + 1.0)) } else { (u_3839 * (((f_3835.x1_.get() - f_3835.rest_.get()) + m_3843.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3839) * 1.8) * m::sin(((t_3837 * 0.045) + f_3835.id_.get())))));;
        if ((w_2_7766 > 0.8) && (u_3839 < 0.2)) {
            {  let t8 = f_3835.clk_.get(); let t9 = (t8 + dt_3838); f_3835.clk_.set(t9);  };
        }
        {  let t10 = f_3835.ub_.get(); let t11 = (t10 + dt_3838); f_3835.ub_.set(t11);  };
        if (((f_3835.clk_.get() >= f_3835.tb_.get()) && (w_2_7766 > 0.8)) && (u_3839 < 0.2)) {
            i_3840 = ((f_3835.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3835.id_.get() + 5.0), f_3835.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3835.tb_.get(); let t13 = (t12 + self.g_GAP_3712.getf(i_3840)); f_3835.tb_.set(t13);  };
            f_3835.bs_.set(i_3840);;
            f_3835.ub_.set(0.0);;
            k_3844 = f_3835.last_.get();;
            a_2_7770 = 0;;
            'l1: while (a_2_7770 < 6) {
                x_3845 = (0.08 + (0.84 * self.f_hs_588_1(((f_3835.id_.get() + (f_3835.storm_.get() * 7.0)) + ((a_2_7770 * 3) as f64)), f_3835.nb_.get())));;
                if (m::abs((x_3845 - k_3844)) > 0.2) {
                    p_2_7767 = i64f(m::round(((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))) - f_3835.X_.get())));;
                    if (((p_2_7767 > 0) && ((p_2_7767 as f64) < m_3843.w_.get())) && (((m_3843.by_.r().geti(p_2_7767) - m_3843.ty_.r().geti(p_2_7767)) as f64) > (5.0 * m_3843.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7770 = a_2_7770 + 1;
            }
            f_3835.last_.set(x_3845);;
            f_3835.px_.set((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))));;
            p_3_7768 = self.f_cl_590_4(i64f(m::round((f_3835.px_.get() - f_3835.X_.get()))), 0, (m_3843.w_.get() - 1.0));;
            {  let t14 = (if (m_3843.by_.r().getif(p_3_7768) < 0) { (f_3835.base_.get() - (8.0 * m_3843.sy_.get())) } else { ((m_3843.Y_.get() + (m_3843.ty_.r().getif(p_3_7768) as f64)) + (((m_3843.by_.r().getif(p_3_7768) - m_3843.ty_.r().getif(p_3_7768)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3835.nb_.get(), f_3835.id_.get()))))) }); f_3835.py_.set(t14); };
            {  let t15 = f_3835.nb_.get(); let n_ = t15 + 1.0; f_3835.nb_.set(n_);  };
        }
        a_3_7771 = 0.0;;
        f_3835.bolt_.set(1e-9);;
        if (f_3835.ub_.get() < 2.4) {
            p_4_7769 = self.g_PUL_3714.getf(((((f_3835.nb_.get() * 2.0) + f_3835.id_.get()) + f_3835.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                p_4_7769 = self.g_PUL_3714.get(((i32f(f_3835.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7776 = 0;;
            'l2: while (i_3_7776 < p_4_7769.len()) {
                'c2: {
                    u_2_7772 = (f_3835.ub_.get() - p_4_7769.at(i_3_7776)[0]);;
                    if (u_2_7772 < 0.0) {
                        break 'c2;
                    }
                    u_3_7773 = ((if (u_2_7772 < 0.07) { (u_2_7772 / 0.07) } else { m::exp(((-(u_2_7772 - 0.07)) * 4.2)) }) * p_4_7769.at(i_3_7776)[1]);;
                    if (u_3_7773 >= a_3_7771) {
                        a_3_7771 = u_3_7773;;
                        {  let t16 = ((if (((i_3_7776 != 0) && same(f_3835.bid_.get(), f_3835.nb_.get())) && tr(f_3835.pn_.get())) { f_3835.bx_.get() } else { f_3835.px_.get() }) + (((self.f_hs_588_0(f_3835.nb_.get(), i_3_7776) - 0.5) * 17.0) * m_3843.sx_.get())); f_3835.fx_.set(t16); };
                        {  let t17 = (f_3835.py_.get() + (((self.f_hs_588_0(f_3835.nb_.get(), (i_3_7776 + 5)) - 0.5) * 6.0) * m_3843.sy_.get())); f_3835.fy_.set(t17); };
                    }
                }
                i_3_7776 = i_3_7776 + 1;
            }
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                u_4_7774 = ((f_3835.ub_.get() - p_4_7769.at(1)[0]) - 0.03);;
                k_3_7778 = (0.11 + (0.09 * self.f_hs_588_0(f_3835.nb_.get(), 9)));;
                if (u_4_7774 >= 0.0) {
                    f_3835.bolt_.set((if (u_4_7774 < k_3_7778) { 1.0 } else { m::exp(((-(u_4_7774 - k_3_7778)) * 6.0)) }));;
                }
                if (f_3835.bolt_.get() < 0.03) {
                    f_3835.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7779 = (self.f_cl_590_1(((w_2_7766 - 0.7) * 5.0), 0, 1) * f_3835.gain_.get());;
        f_3835.flash_.set((if (a_3_7771 < 0.02) { 1e-9 } else { (a_3_7771 * k_4_7779) }));;
        {  let t18 = f_3835.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7779)); f_3835.bolt_.set(t19);  };
        return f_3835.clone();
    }

    fn f_lum_601(&self, c_3880: &Arr<f64>) -> f64 {
        return ((((c_3880.get(0) * 0.3) + (c_3880.get(1) * 0.59)) + (c_3880.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3881: &R<S16>, hw_3882: &Ta<f64>, sky_3883: &Arr<Arr<f64>>, tones_3884: &Arr<[f64; 3]>) {
        let mut c_3885: Ta<f64> = <Ta<f64>>::u();
        let mut i_3886: i64 = 0;
        let mut n_3887: i64 = 0;
        let mut u_3888: f64 = f64::NAN;
        let mut k_3889: i64 = 0;
        let mut a_3890: Arr<f64> = <Arr<f64>>::u();
        let mut b_3891: Arr<f64> = <Arr<f64>>::u();
        let mut s_3892: f64 = f64::NAN;
        let mut g_3893: f64 = f64::NAN;
        let mut u_2_7796: f64 = f64::NAN;
        let mut u_4_7798: f64 = f64::NAN;
        let mut n_2_7800: i64 = 0;
        let mut n_3_7801: i64 = 0;
        c_3885 = f_3881.c_.get();
        i_3886 = 0;;
        'l1: while (i_3886 < 8) {
            if tones_3884.clone().some() {
                u_3888 = (((i_3886 as f64) / 7.0) * ((tones_3884.len() - 1) as f64));;
                k_3889 = (tones_3884.len() - 2).min(i64f(m::floor(u_3888)));;
                u_3888 = (u_3888 - (k_3889 as f64));;
                n_3887 = 0;;
                'l2: while (n_3887 < 3) {
                    c_3885.set(((i_3886 * 3) + n_3887), (vg(&tones_3884.at(k_3889), n_3887) + ((vg(&tones_3884.at((k_3889 + 1)), n_3887) - vg(&tones_3884.at(k_3889), n_3887)) * u_3888)));;
                    n_3887 = n_3887 + 1;
                }
            } else {
                n_2_7800 = 0;;
                'l3: while (n_2_7800 < 3) {
                    c_3885.set(((i_3886 * 3) + n_2_7800), (((vg(&self.g_RAMP_3711.at(0).at(i_3886), n_2_7800) * hw_3882.get(0)) + (vg(&self.g_RAMP_3711.at(1).at(i_3886), n_2_7800) * hw_3882.get(1))) + (vg(&self.g_RAMP_3711.at(2).at(i_3886), n_2_7800) * hw_3882.get(2))));;
                    n_2_7800 = n_2_7800 + 1;
                }
                if sky_3883.clone().some() {
                    a_3890 = sky_3883.get(0);;
                    b_3891 = sky_3883.get((sky_3883.len() - 1));;
                    f_3881.q_.r().set(0, c_3885.get((i_3886 * 3)));;
                    f_3881.q_.r().set(1, c_3885.get(((i_3886 * 3) + 1)));;
                    f_3881.q_.r().set(2, c_3885.get(((i_3886 * 3) + 2)));;
                    u_2_7796 = ((i_3886 as f64) / 7.0);;
                    g_3893 = (self.f_lum_601(&f_3881.q_.get()) / ((self.f_lum_601(&a_3890) * (1.0 - u_2_7796)) + (self.f_lum_601(&b_3891) * u_2_7796)));;
                    n_3_7801 = 0;;
                    'l4: while (n_3_7801 < 3) {
                        s_3892 = m::min(255.0, (((a_3890.get(n_3_7801) * (1.0 - u_2_7796)) + (b_3891.get(n_3_7801) * u_2_7796)) * g_3893));;
                        { let t0 = ((i_3886 * 3) + n_3_7801); let t1 = c_3885.get(t0); let t2 = (t1 + ((s_3892 - c_3885.get(((i_3886 * 3) + n_3_7801))) * f_3881.tint_.get())); c_3885.set(t0, t2);  };
                        n_3_7801 = n_3_7801 + 1;
                    }
                }
            }
            i_3886 = i_3886 + 1;
        }
        'l5: while (i_3886 < 11) {
            u_4_7798 = vg(&([0.5, 0.85, 1.0]), (i_3886 - 8));;
            c_3885.set((i_3886 * 3), (c_3885.get(21) + ((255.0 - c_3885.get(21)) * u_4_7798)));;
            c_3885.set(((i_3886 * 3) + 1), (c_3885.get(22) + ((251.0 - c_3885.get(22)) * u_4_7798)));;
            c_3885.set(((i_3886 * 3) + 2), (c_3885.get(23) + (((240.0 + (14.0 * hw_3882.get(2))) - c_3885.get(23)) * u_4_7798)));;
            i_3886 = i_3886 + 1;
        }
    }

    fn f_boil_600(&self, f_3847: &R<S16>, hw_3848: &Ta<f64>) {
        let mut m_3849: R<S23> = <R<S23>>::u();
        let mut w_3850: f64 = f64::NAN;
        let mut h_3851: f64 = f64::NAN;
        let mut s_3852: f64 = f64::NAN;
        let mut A_3853: Ta<f32> = <Ta<f32>>::u();
        let mut H_3854: Ta<f32> = <Ta<f32>>::u();
        let mut U_3855: Ta<f32> = <Ta<f32>>::u();
        let mut r_3856: f64 = f64::NAN;
        let mut x_3857: i64 = 0;
        let mut y_3858: f64 = f64::NAN;
        let mut p_3859: f64 = f64::NAN;
        let mut q_3860: f64 = f64::NAN;
        let mut X_3861: f64 = f64::NAN;
        let mut Y_3862: f64 = f64::NAN;
        let mut i_3863: i64 = 0;
        let mut j_3864: i64 = 0;
        let mut u_3865: f64 = f64::NAN;
        let mut v_3866: f64 = f64::NAN;
        let mut a_3867: f64 = f64::NAN;
        let mut b_3868: f64 = f64::NAN;
        let mut c_3869: f64 = f64::NAN;
        let mut d_3870: f64 = f64::NAN;
        let mut e_3871: f64 = f64::NAN;
        let mut t_3872: f64 = f64::NAN;
        let mut fx_3873: f64 = f64::NAN;
        let mut fy_3874: f64 = f64::NAN;
        let mut ax_3875: f64 = f64::NAN;
        let mut ay_3876: f64 = f64::NAN;
        let mut hu_3877: f64 = f64::NAN;
        let mut hd_3878: f64 = f64::NAN;
        let mut g_3879: f64 = f64::NAN;
        let mut q_2_7783: f64 = f64::NAN;
        m_3849 = f_3847.m_.get();
        w_3850 = m_3849.w_.get();
        h_3851 = m_3849.h_.get();
        s_3852 = (w_3850 + 2.0);
        A_3853 = m_3849.A_.get();
        H_3854 = m_3849.H_.get();
        U_3855 = m_3849.U_.get();
        r_3856 = f_3847.row_.get();
        t_3872 = (f_3847.t_.get() + f_3847.id_.get());
        fx_3873 = (0.17 / m_3849.sx_.get());
        fy_3874 = (0.17 / m_3849.sy_.get());
        ax_3875 = (2.5 * m_3849.sx_.get());
        ay_3876 = (2.1 * m_3849.sy_.get());
        hu_3877 = hw_3848.get(1);
        hd_3878 = (hw_3848.get(0) + hw_3848.get(2));
        y_3858 = (if tr(f_3847.fresh_.get()) { 0.0 } else { r_3856 });;
        'l1: while (y_3858 < h_3851) {
            g_3879 = (1.0 - ((0.6 * y_3858) / h_3851));;
            x_3857 = 0;;
            'l2: while ((x_3857 as f64) < w_3850) {
                'c2: {
                    p_3859 = ((y_3858 * w_3850) + (x_3857 as f64));;
                    q_3860 = ((((y_3858 + 1.0) * s_3852) + (x_3857 as f64)) + 1.0);;
                    if (((((A_3853.getf(q_3860) + A_3853.getf((q_3860 - 1.0))) + A_3853.getf((q_3860 + 1.0))) + A_3853.getf((q_3860 - s_3852))) + A_3853.getf((q_3860 + s_3852))) == 0.0) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    X_3861 = (((x_3857 + 1) as f64) + ((self.f_nz_591(((x_3857 as f64) * fx_3873), ((y_3858 * fy_3874) + (t_3872 * 0.1))) * ax_3875) * g_3879));;
                    Y_3862 = ((y_3858 + 1.0) + ((self.f_nz_591((((x_3857 as f64) * fx_3873) + 31.0), (((y_3858 * fy_3874) + (t_3872 * 0.13)) + 9.0)) * ay_3876) * g_3879));;
                    if (X_3861 < 1.0) {
                        X_3861 = 1.0;;
                    } else {
                        if (X_3861 > w_3850) {
                            X_3861 = w_3850;;
                        }
                    }
                    if (Y_3862 < 1.0) {
                        Y_3862 = 1.0;;
                    } else {
                        if (Y_3862 > h_3851) {
                            Y_3862 = h_3851;;
                        }
                    }
                    i_3863 = (i32f(X_3861) | i32i(0));;
                    j_3864 = (i32f(Y_3862) | i32i(0));;
                    u_3865 = (X_3861 - (i_3863 as f64));;
                    v_3866 = (Y_3862 - (j_3864 as f64));;
                    q_2_7783 = (((j_3864 as f64) * s_3852) + (i_3863 as f64));;
                    a_3867 = ((A_3853.getf(q_2_7783) * (1.0 - u_3865)) * (1.0 - v_3866));;
                    b_3868 = ((A_3853.getf((q_2_7783 + 1.0)) * u_3865) * (1.0 - v_3866));;
                    c_3869 = ((A_3853.getf((q_2_7783 + s_3852)) * (1.0 - u_3865)) * v_3866);;
                    d_3870 = ((A_3853.getf(((q_2_7783 + s_3852) + 1.0)) * u_3865) * v_3866);;
                    e_3871 = (((a_3867 + b_3868) + c_3869) + d_3870);;
                    if (e_3871 < 0.05) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    m_3849.a_.r().setf(p_3859, (if (e_3871 > 0.72) { 1.0 } else { ((e_3871 - 0.05) * 1.49) }));;
                    m_3849.t_.r().setf(p_3859, (((((((H_3854.getf(q_2_7783) * a_3867) + (H_3854.getf((q_2_7783 + 1.0)) * b_3868)) + (H_3854.getf((q_2_7783 + s_3852)) * c_3869)) + (H_3854.getf(((q_2_7783 + s_3852) + 1.0)) * d_3870)) * hd_3878) + (((((U_3855.getf(q_2_7783) * a_3867) + (U_3855.getf((q_2_7783 + 1.0)) * b_3868)) + (U_3855.getf((q_2_7783 + s_3852)) * c_3869)) + (U_3855.getf(((q_2_7783 + s_3852) + 1.0)) * d_3870)) * hu_3877)) / e_3871));;
                }
                x_3857 = x_3857 + 1;
            }
            y_3858 = (y_3858 + ((if tr(f_3847.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3847.row_.set(((r_3856 + 1.0) % 3.0));;
        f_3847.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3894: &R<S16>, x_3895: i64) -> f64 {
        return f_3894.ground_.get();
    }

    fn f_rain_604(&self, f_3896: &R<S16>, buf_3897: &Ta<u8>, bw_3898: f64, bh_3899: f64, X_3900: i64, mask_3901: &Arr<f64>) {
        let mut m_3902: R<S23> = <R<S23>>::u();
        let mut R_3903: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3904: i64 = 0;
        let mut x_3905: i64 = 0;
        let mut y_3906: f64 = f64::NAN;
        let mut r_3907: [f64; 4] = <[f64; 4]>::u();
        let mut a_3908: f64 = f64::NAN;
        let mut e_3909: f64 = f64::NAN;
        let mut j_3910: f64 = f64::NAN;
        let mut d_3911: i64 = 0;
        let mut xs_3912: i64 = 0;
        let mut x0_3913: f64 = f64::NAN;
        let mut x1_3914: f64 = f64::NAN;
        let mut sl_3915: f64 = f64::NAN;
        let mut n_3916: f64 = f64::NAN;
        let mut c_3917: Ta<f64> = <Ta<f64>>::u();
        let mut K_3918: f64 = f64::NAN;
        m_3902 = f_3896.m_.get();
        R_3903 = m_3902.rn_.get();
        c_3917 = f_3896.c_.get();
        K_3918 = (148.0 * m_3902.sx_.get());
        i_3904 = 0;;
        'l1: while (i_3904 < R_3903.len()) {
            r_3907 = R_3903.get(i_3904);;
            x0_3913 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[1]) } else { (r_3907[0] + 10.0) }) * m_3902.sx_.get());;
            x1_3914 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[0]) } else { (r_3907[1] + 10.0) }) * m_3902.sx_.get());;
            sl_3915 = (((if m_3902.fl_.get() { (-1) } else { 1 }) as f64) * r_3907[3]);;
            x_3905 = i64f(m::ceil(x0_3913));;
            'l2: while (((x_3905 as f64) < x1_3914) && ((x_3905 as f64) < K_3918)) {
                'c2: {
                    if (m_3902.by_.r().geti(x_3905) < 0) {
                        break 'c2;
                    }
                    e_3909 = ((m::min(m::min(1.0, ((((x_3905 as f64) - x0_3913) + 1.0) / (7.0 * m_3902.sx_.get()))), ((x1_3914 - (x_3905 as f64)) / (7.0 * m_3902.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3905 as f64) * 0.23) / m_3902.sx_.get()) + 7.0), ((f_3896.t_.get() * 0.14) + ((i_3904 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3905 as f64) * 0.7), ((f_3896.t_.get() * 0.3) + 20.0))))) * f_3896.rain_.get());;
                    if (e_3909 <= 0.02) {
                        break 'c2;
                    }
                    y_3906 = (m_3902.Y_.get() + (m_3902.by_.r().geti(x_3905) as f64));;
                    n_3916 = m::min((r_3907[2] * m_3902.sy_.get()), ((self.f_gnd_603_0(&f_3896, (x_3905 + X_3900)) - y_3906) + 1.0));;
                    d_3911 = 0;;
                    'l3: while ((d_3911 as f64) < n_3916) {
                        'c3: {
                            xs_3912 = ((X_3900 + x_3905) - i64f(m::round(((((y_3906 + (d_3911 as f64)) - m_3902.Y_.get()) - (26.0 * m_3902.sy_.get())) * sl_3915))));;
                            if (((((((xs_3912 as f64) < f_3896.x0_.get()) || ((xs_3912 as f64) >= f_3896.x1_.get())) || ((y_3906 + (d_3911 as f64)) < f_3896.y0_.get())) || ((y_3906 + (d_3911 as f64)) >= f_3896.y1_.get())) || ((y_3906 + (d_3911 as f64)) >= bh_3899)) || (mask_3901.clone().some() && !tr(mask_3901.getf((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)))))) {
                                break 'c3;
                            }
                            a_3908 = (e_3909 * (1.0 - ((d_3911 as f64) / n_3916)));;
                            j_3910 = ((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)) * 3.0);;
                            { let t0 = j_3910; let t1 = buf_3897.getif(t0); let t2 = ((t1 as f64) + ((c_3917.get(6) - (buf_3897.getif(j_3910) as f64)) * a_3908)); buf_3897.setf(t0, t2);  };
                            { let t3 = (j_3910 + 1.0); let t4 = buf_3897.getif(t3); let t5 = ((t4 as f64) + ((c_3917.get(7) - (buf_3897.getif((j_3910 + 1.0)) as f64)) * a_3908)); buf_3897.setf(t3, t5);  };
                            { let t6 = (j_3910 + 2.0); let t7 = buf_3897.getif(t6); let t8 = ((t7 as f64) + ((c_3917.get(8) - (buf_3897.getif((j_3910 + 2.0)) as f64)) * a_3908)); buf_3897.setf(t6, t8);  };
                        }
                        d_3911 = d_3911 + 1;
                    }
                }
                x_3905 = x_3905 + 1;
            }
            i_3904 = i_3904 + 1;
        }
    }

    fn f_R_607(&self, sd_3925: f64, r_3936: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3925, (50 + { let o_ = r_3936.get(); r_3936.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3950: i64, y_3951: f64, a_3952: f64, f_3919: &R<S16>) {
        if (f_3919.pn_.get() < 200.0) {
            f_3919.pp_.r().setif((f_3919.pn_.get() * 2.0), x_3950);;
            f_3919.pp_.r().setf(((f_3919.pn_.get() * 2.0) + 1.0), y_3951);;
            { let t0 = f_3919.pa_.get(); let t2 = {  let t1 = f_3919.pn_.get(); let n_ = t1 + 1.0; f_3919.pn_.set(n_); t1 }; let t3 = a_3952; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3919: &R<S16>, X_3920: i64, bw_3921: f64, bh_3922: f64, mask_3923: &Arr<f64>) {
        let mut m_3924: R<S23> = <R<S23>>::u();
        let mut sd_3925: f64 = f64::NAN;
        let mut i_3926: i64 = 0;
        let mut k_3927: i64 = 0;
        let mut x_3928: i64 = 0;
        let mut y_3929: f64 = f64::NAN;
        let mut y0_3930: f64 = f64::NAN;
        let mut g_3931: f64 = f64::NAN;
        let mut n_3932: i64 = 0;
        let mut d_3933: i64 = 0;
        let mut v_3934: f64 = f64::NAN;
        let mut run_3935: f64 = f64::NAN;
        let r_3936 = Cell::new(0);
        let mut bn_3937: i64 = 0;
        let mut bx_3938: f64 = f64::NAN;
        let mut by_3939: f64 = f64::NAN;
        let mut len_3940: f64 = f64::NAN;
        let mut ok_3941: i64 = 0;
        let mut S_3942: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3943: i64 = 0;
        let mut best_3944: i64 = 0;
        let mut bo_3945: f64 = f64::NAN;
        let mut xx_3946: f64 = f64::NAN;
        let mut lean_3947: f64 = f64::NAN;
        let mut lean_2_7819: f64 = f64::NAN;
        let mut run_2_7820: i64 = 0;
        let mut x_3_7822: i64 = 0;
        let mut k_3_7824: i64 = 0;
        let mut k_4_7825: f64 = f64::NAN;
        let mut k_5_7826: i64 = 0;
        let mut k_6_7827: i64 = 0;
        let mut k_7_7828: i64 = 0;
        let mut y0_3_7830: f64 = f64::NAN;
        let mut g_3_7832: f64 = f64::NAN;
        let mut n_3_7834: f64 = f64::NAN;
        let mut y_3_7837: f64 = f64::NAN;
        let mut y_4_7838: i64 = 0;
        let mut v_3_7840: f64 = f64::NAN;
        let mut v_4_7841: f64 = f64::NAN;
        let mut xx_2_7842: f64 = f64::NAN;
        let mut d_2_7843: i64 = 0;
        let mut i_3_7845: i64 = 0;
        let mut bn_3_7847: i64 = 0;
        m_3924 = f_3919.m_.get();
        sd_3925 = ((f_3919.id_.get() + (f_3919.storm_.get() * 31.0)) + (f_3919.nb_.get() * 7.0));
        r_3936.set(0);
        S_3942 = Arr::<[f64; 3]>::of(vec![]);
        best_3944 = (-1);
        bo_3945 = -1.0;
        f_3919.pn_.set(0.0);;
        f_3919.bid_.set(f_3919.nb_.get());;
        lean_3947 = ((f_3919.free_.get()[0] + f_3919.free_.get()[1]) / 2.0);;
        run_3935 = (((f_3919.free_.get()[1] - f_3919.free_.get()[0]) * 0.5) + 6.0);;
        tr_3943 = 0;;
        'l1: while (tr_3943 < 18) {
            'c1: {
                x_3928 = i64f(m::round((lean_3947 + (((self.f_R_607(sd_3925, &r_3936) * 2.0) - 1.0) * run_3935))));;
                if (((x_3928 as f64) < (f_3919.x0_.get() + 4.0)) || ((x_3928 as f64) > (f_3919.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3927 = (x_3928 - X_3920);;
                if (((k_3927 < 0) || ((k_3927 as f64) >= m_3924.w_.get())) || (m_3924.by_.r().geti(k_3927) < 0)) {
                    break 'c1;
                }
                y0_3930 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3927) as f64));;
                g_3931 = self.f_gnd_603_0(&f_3919, x_3928);;
                ok_3941 = { let a_ = 0; n_3932 = a_; a_ };;
                y_3929 = y0_3930;;
                'l2: while (y_3929 < g_3931) {
                    n_3932 = n_3932 + 1;
                    if (!mask_3923.clone().some() || ((tr(mask_3923.getf(((y_3929 * bw_3921) + (x_3928 as f64)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) + 2.0)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) - 2.0))))) {
                        ok_3941 = ok_3941 + 1;
                    }
                    y_3929 = y_3929 + 1.0;
                }
                if (n_3932 < 4) {
                    break 'c1;
                }
                v_3934 = (((((ok_3941 as f64) / (n_3932 as f64)) + (0.35 * m::min(1.0, (((m_3924.by_.r().geti(k_3927) - m_3924.ty_.r().geti(k_3927)) as f64) / (17.0 * m_3924.sy_.get()))))) - ((0.25 * m::abs(((x_3928 as f64) - f_3919.px_.get()))) / (f_3919.x1_.get() - f_3919.x0_.get()))) + (0.1 * self.f_R_607(sd_3925, &r_3936)));;
                if ((((ok_3941 as f64) / (n_3932 as f64)) > 0.6) && (v_3934 > bo_3945)) {
                    bo_3945 = v_3934;;
                    best_3944 = x_3928;;
                }
            }
            tr_3943 = tr_3943 + 1;
        }
        if (best_3944 < 0) {
            return;
        }
        x_3_7822 = best_3944;;
        k_3_7824 = (x_3_7822 - X_3920);;
        y0_3_7830 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3_7824) as f64));;
        g_3_7832 = self.f_gnd_603_0(&f_3919, x_3_7822);;
        f_3919.bx_.set((x_3_7822 as f64));;
        f_3919.by_.set(y0_3_7830);;
        n_3_7834 = (g_3_7832 - y0_3_7830);;
        lean_2_7819 = ((self.f_R_607(sd_3925, &r_3936) - 0.5) * 0.7);;
        v_3_7840 = 0.0;;
        run_2_7820 = 0;;
        xx_3946 = (x_3_7822 as f64);;
        d_3933 = (if (self.f_R_607(sd_3925, &r_3936) < 0.5) { (-1) } else { 1 });;
        y_3_7837 = (y0_3_7830 - 3.0);;
        'l3: while (y_3_7837 < g_3_7832) {
            if ({ let o_ = run_2_7820; run_2_7820 = o_ - 1; o_ } <= 0) {
                d_3933 = (if (m::abs((xx_3946 - (x_3_7822 as f64))) > (3.0 + (n_3_7834 * 0.2))) { (if (xx_3946 > (x_3_7822 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3925, &r_3936) < 0.72) { (-d_3933) } else { d_3933 }) });;
                k_4_7825 = self.f_R_607(sd_3925, &r_3936);;
                v_3_7840 = (((d_3933 as f64) * (if (k_4_7825 < 0.3) { 0.2 } else { (if (k_4_7825 < 0.65) { 0.5 } else { (if (k_4_7825 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7819);;
                run_2_7820 = (if ((v_3_7840 * v_3_7840) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 3.6)))) });;
            }
            i_3926 = i64f(m::round(xx_3946));;
            xx_3946 = self.f_cl_590_0((xx_3946 + v_3_7840), (f_3919.x0_.get() + 1.0), (f_3919.x1_.get() - 2.0));;
            k_5_7826 = i64f(m::round(xx_3946));;
            self.f_put_606(i_3926, y_3_7837, (if (y_3_7837 < y0_3_7830) { (0.35 + (0.2 * ((y_3_7837 - y0_3_7830) + 3.0))) } else { 1.0 }), &f_3919);
            if ((k_5_7826 - i_3926).abs() > 1) {
                bn_3937 = (i_3926 + (if (k_5_7826 > i_3926) { 1 } else { (-1) }));;
                'l4: while (bn_3937 != k_5_7826) {
                    self.f_put_606(bn_3937, y_3_7837, (if (y_3_7837 < y0_3_7830) { 0.4 } else { 1.0 }), &f_3919);
                    bn_3937 = (bn_3937 + (if (k_5_7826 > i_3926) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3942.push([(i_3926 as f64), y_3_7837, v_3_7840]);
            y_3_7837 = y_3_7837 + 1.0;
        }
        bn_3_7847 = (if (n_3_7834 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 2.99)))) });;
        i_3_7845 = 0;;
        'l5: while (i_3_7845 < bn_3_7847) {
            'c5: {
                k_6_7827 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7845 as f64) + (self.f_R_607(sd_3925, &r_3936) * 0.8))) / (bn_3_7847 as f64))) * n_3_7834))));;
                if (k_6_7827 >= (S_3942.len() - 2)) {
                    break 'c5;
                }
                bx_3938 = S_3942.at(k_6_7827)[0];;
                by_3939 = S_3942.at(k_6_7827)[1];;
                d_2_7843 = (if ((i_3_7845 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3925, 3) < 0.5) {
                    d_2_7843 = (-d_2_7843);;
                }
                len_3940 = m::min(((g_3_7832 - 1.0) - by_3939), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3925, &r_3936))) * n_3_7834)))) as f64));;
                v_4_7841 = ((d_2_7843 as f64) * (0.8 + (self.f_R_607(sd_3925, &r_3936) * 0.7)));;
                xx_2_7842 = (bx_3938 + (d_2_7843 as f64));;
                y_4_7838 = 1;;
                'l6: while ((y_4_7838 as f64) <= len_3940) {
                    self.f_put_606(i64f(m::round(xx_2_7842)), (by_3939 + (y_4_7838 as f64)), (0.72 - ((0.5 * (y_4_7838 as f64)) / len_3940)), &f_3919);
                    k_7_7828 = i64f(m::round(xx_2_7842));;
                    xx_2_7842 = (xx_2_7842 + (v_4_7841 * (0.45 + (1.0 * self.f_R_607(sd_3925, &r_3936)))));;
                    if ((((i64f(m::round(xx_2_7842)) - k_7_7828)).abs() > 1) && ((y_4_7838 as f64) < len_3940)) {
                        self.f_put_606((k_7_7828 + d_2_7843), (by_3939 + (y_4_7838 as f64)), (0.66 - ((0.5 * (y_4_7838 as f64)) / len_3940)), &f_3919);
                    }
                    y_4_7838 = y_4_7838 + 1;
                }
            }
            i_3_7845 = i_3_7845 + 1;
        }
    }

    fn f_dot_609(&self, x_3973: i64, y_3974: i64, r_3975: f64, g_3976: f64, bl_3977: f64, a_3978: f64, f_3953: &R<S16>, bh_3956: f64, mask_3959: &Arr<f64>, bw_3955: f64, buf_3954: &Ta<u8>) {
        let mut j_6547: f64 = f64::NAN;
        if ((((((x_3973 as f64) < f_3953.x0_.get()) || ((x_3973 as f64) >= f_3953.x1_.get())) || ((y_3974 as f64) < f_3953.y0_.get())) || ((y_3974 as f64) >= bh_3956)) || (mask_3959.clone().some() && !tr(mask_3959.getf((((y_3974 as f64) * bw_3955) + (x_3973 as f64)))))) {
            return;
        }
        j_6547 = ((((y_3974 as f64) * bw_3955) + (x_3973 as f64)) * 3.0);;
        { let t0 = j_6547; let t1 = buf_3954.getif(t0); let t2 = ((t1 as f64) + ((r_3975 - (buf_3954.getif(j_6547) as f64)) * a_3978)); buf_3954.setf(t0, t2);  };
        { let t3 = (j_6547 + 1.0); let t4 = buf_3954.getif(t3); let t5 = ((t4 as f64) + ((g_3976 - (buf_3954.getif((j_6547 + 1.0)) as f64)) * a_3978)); buf_3954.setf(t3, t5);  };
        { let t6 = (j_6547 + 2.0); let t7 = buf_3954.getif(t6); let t8 = ((t7 as f64) + ((bl_3977 - (buf_3954.getif((j_6547 + 2.0)) as f64)) * a_3978)); buf_3954.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3953: &R<S16>, buf_3954: &Ta<u8>, bw_3955: f64, bh_3956: f64, X_3957: i64, hw_3958: &Ta<f64>, mask_3959: &Arr<f64>) {
        let mut i_3960: i64 = 0;
        let mut x_3961: i64 = 0;
        let mut y_3962: i64 = 0;
        let mut a_3963: f64 = f64::NAN;
        let mut k_3965: i64 = 0;
        let mut b_3966: f64 = f64::NAN;
        let mut core_3967: f64 = f64::NAN;
        let mut hr_3968: f64 = f64::NAN;
        let mut hg_3969: i64 = 0;
        let mut hb_3970: f64 = f64::NAN;
        let mut q_3971: f64 = f64::NAN;
        let mut q_2_7855: f64 = f64::NAN;
        b_3966 = f_3953.bolt_.get();
        core_3967 = m::min(1.0, (b_3966 * 1.25));
        hr_3968 = (210.0 + (45.0 * hw_3958.get(1)));
        hg_3969 = 200;
        hb_3970 = (255.0 - (40.0 * hw_3958.get(1)));
        if !same(f_3953.bid_.get(), f_3953.nb_.get()) {
            self.f_forge_605(&f_3953, X_3957, bw_3955, bh_3956, &mask_3959);
        }
        k_3965 = 0;;
        'l1: while (k_3965 < 2) {
            i_3960 = 0;;
            'l2: while ((i_3960 as f64) < f_3953.pn_.get()) {
                x_3961 = f_3953.pp_.r().geti((i_3960 * 2));;
                y_3962 = f_3953.pp_.r().geti(((i_3960 * 2) + 1));;
                a_3963 = f_3953.pa_.r().get(i_3960);;
                if !(k_3965 != 0) {
                    q_3971 = (((0.3 * b_3966) * a_3963) * a_3963);;
                    if (q_3971 > 0.02) {
                        self.f_dot_609((x_3961 - 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                        self.f_dot_609((x_3961 + 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                    }
                } else {
                    q_2_7855 = self.f_cl_590_1(((b_3966 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3961, y_3962, (hr_3968 + ((255.0 - hr_3968) * q_2_7855)), ((hg_3969 as f64) + (((254 - hg_3969) as f64) * q_2_7855)), (hb_3970 + ((246.0 - hb_3970) * q_2_7855)), (core_3967 * a_3963), &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                }
                i_3960 = i_3960 + 1;
            }
            k_3965 = k_3965 + 1;
        }
    }

    fn f_draw_610(&self, f_3979: &R<S16>, buf_3980: &Ta<u8>, bw_3981: f64, bh_3982: f64, hw_3983: &Ta<f64>, sky_3984: &Arr<Arr<f64>>, tones_3985: &Arr<[f64; 3]>, mask_3986: &Arr<f64>) {
        let mut m_3987: R<S23> = <R<S23>>::u();
        let mut c_3988: Ta<f64> = <Ta<f64>>::u();
        let mut w_3989: f64 = f64::NAN;
        let mut h_3990: f64 = f64::NAN;
        let mut X_3991: i64 = 0;
        let mut Y_3992: f64 = f64::NAN;
        let mut x_3993: f64 = f64::NAN;
        let mut y_3994: i64 = 0;
        let mut p_3995: f64 = f64::NAN;
        let mut a_3996: f64 = f64::NAN;
        let mut v_3997: f64 = f64::NAN;
        let mut g_3998: f64 = f64::NAN;
        let mut i_3999: i64 = 0;
        let mut j_4000: f64 = f64::NAN;
        let mut k_4001: f64 = f64::NAN;
        let mut q_4002: f64 = f64::NAN;
        let mut n_4003: f64 = f64::NAN;
        let mut H_4004: f64 = f64::NAN;
        let mut xa_4005: f64 = f64::NAN;
        let mut xb_4006: f64 = f64::NAN;
        let mut F_4007: f64 = f64::NAN;
        let mut e_4008: i64 = 0;
        let mut Z_4009: f64 = f64::NAN;
        let mut E_4010: R<S24> = <R<S24>>::u();
        let mut L_4011: f64 = f64::NAN;
        let mut M_4012: f64 = f64::NAN;
        let mut R_4013: f64 = f64::NAN;
        let mut lv_4014: f64 = f64::NAN;
        let mut hz_4015: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7857: f64 = f64::NAN;
        let mut R_2_7858: f64 = f64::NAN;
        let mut x_3_7861: f64 = f64::NAN;
        let mut x_4_7862: f64 = f64::NAN;
        let mut v_3_7864: f64 = f64::NAN;
        let mut v_4_7865: f64 = f64::NAN;
        let mut v_5_7866: f64 = f64::NAN;
        let mut v_6_7867: f64 = f64::NAN;
        let mut v_7_7868: f64 = f64::NAN;
        let mut v_8_7869: f64 = f64::NAN;
        let mut y_3_7871: f64 = f64::NAN;
        let mut y_4_7872: f64 = f64::NAN;
        let mut E_2_7874: R<S24> = <R<S24>>::u();
        let mut q_2_7875: f64 = f64::NAN;
        let mut p_3_7877: f64 = f64::NAN;
        let mut j_3_7880: f64 = f64::NAN;
        let mut i_3_7884: f64 = f64::NAN;
        m_3987 = f_3979.m_.get();
        c_3988 = f_3979.c_.get();
        e_4008 = 0;
        Z_4009 = m::min(1.0, (f_3979.sl_.get() * 7.0));
        lv_4014 = f_3979.levels_.get();
        if (!tr(f_3979.on_.get()) || !m_3987.clone().some()) {
            return;
        }
        w_3989 = m_3987.w_.get();;
        h_3990 = m_3987.h_.get();;
        L_4011 = m_3987.L_.r().get(0);;
        M_4012 = m_3987.L_.r().get(1);;
        X_3991 = i64f(m::round(f_3979.X_.get()));;
        Y_3992 = m_3987.Y_.get();;
        self.f_ramp_602(&f_3979, &hw_3983, &sky_3984, &tones_3985);
        self.f_boil_600(&f_3979, &hw_3983);
        hz_4015 = (if sky_3984.clone().some() { sky_3984.get((sky_3984.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3979.rain_.get() > 0.0) {
            self.f_rain_604(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, &mask_3986);
        }
        F_4007 = f_3979.flash_.get();;
        if (F_4007 > 0.01) {
            R_4013 = ((15.0 * m_3987.sx_.get()) + 2.0);;
            x_3993 = (-L_4011);;
            'l1: while (x_3993 < (w_3989 + M_4012)) {
                v_3997 = (((x_3993 + (X_3991 as f64)) - f_3979.fx_.get()) / R_4013);;
                m_3987.gx_.r().setf((x_3993 + 50.0), m::exp(((-v_3997) * v_3997)));;
                x_3993 = x_3993 + 1.0;
            }
            R_2_7858 = ((10.0 * m_3987.sy_.get()) + 1.5);;
            y_3994 = 0;;
            'l2: while ((y_3994 as f64) < h_3990) {
                v_3_7864 = ((((y_3994 as f64) + Y_3992) - f_3979.fy_.get()) / R_2_7858);;
                if (v_3_7864 > 0.0) {
                    v_3_7864 = (v_3_7864 * 1.15);;
                }
                m_3987.gy_.r().set(y_3994, m::exp(((-v_3_7864) * v_3_7864)));;
                y_3994 = y_3994 + 1;
            }
        } else {
            F_4007 = 0.0;;
        }
        xa_4005 = m::max((-L_4011), (f_3979.x0_.get() - (X_3991 as f64)));;
        xb_4006 = m::min((w_3989 + M_4012), (f_3979.x1_.get() - (X_3991 as f64)));;
        y_3_7871 = m::max(0.0, (f_3979.y0_.get() - Y_3992));;
        'l3: while (((y_3_7871 < h_3990) && ((y_3_7871 + Y_3992) < f_3979.y1_.get())) && ((y_3_7871 + Y_3992) < bh_3982)) {
            H_4004 = (if hz_4015.clone().some() { (f_3979.haze_.get() * self.f_cl_590_1(((y_3_7871 - (20.0 * m_3987.sy_.get())) / (14.0 * m_3987.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7861 = xa_4005;;
            'l4: while (x_3_7861 < xb_4006) {
                'c4: {
                    e_2_7857 = 0.0;;
                    if ((x_3_7861 < 0.0) || (x_3_7861 >= w_3989)) {
                        E_4010 = m_3987.en_.r().get((if (x_3_7861 < 0.0) { 0 } else { 1 }));;
                        q_4002 = (if (x_3_7861 < 0.0) { (((y_3_7871 * L_4011) - 1.0) - x_3_7861) } else { (((y_3_7871 * M_4012) + x_3_7861) - w_3989) });;
                        if (E_4010.k_.r().getf(q_4002) == 0.0) {
                            break 'c4;
                        }
                        p_3995 = (E_4010.p_.r().getif(q_4002) as f64);;
                        a_3996 = (m_3987.a_.r().getf(p_3995) * E_4010.k_.r().getf(q_4002));;
                        e_2_7857 = E_4010.m_.r().getf((if (x_3_7861 < 0.0) { (-1.0 - x_3_7861) } else { (x_3_7861 - w_3989) }));;
                    } else {
                        p_3995 = ((y_3_7871 * w_3989) + x_3_7861);;
                        a_3996 = m_3987.a_.r().getf(p_3995);;
                        if (Z_4009 > 0.0) {
                            a_3996 = (a_3996 * (1.0 - (Z_4009 * m_3987.F_.r().getf(p_3995))));;
                            if (x_3_7861 < 3.0) {
                                p_3995 = (p_3995 + (3.0 - x_3_7861));;
                            } else {
                                if (x_3_7861 > (w_3989 - 4.0)) {
                                    p_3995 = (p_3995 - ((x_3_7861 - w_3989) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3996 == 0.0) {
                        break 'c4;
                    }
                    j_4000 = ((((y_3_7871 + Y_3992) * bw_3981) + x_3_7861) + (X_3991 as f64));;
                    if (mask_3986.clone().some() && !tr(mask_3986.getf(j_4000))) {
                        break 'c4;
                    }
                    v_4_7865 = (m_3987.t_.r().getf(p_3995) * 7.4);;
                    if (e_2_7857 != 0.0) {
                        v_4_7865 = (v_4_7865 + ((E_4010.v_.r().getf(q_4002) - v_4_7865) * e_2_7857));;
                    }
                    g_3998 = 0.0;;
                    if (F_4007 > 0.0) {
                        g_3998 = (m_3987.gx_.r().getf((x_3_7861 + 50.0)) * m_3987.gy_.r().getf(y_3_7871));;
                        v_4_7865 = (v_4_7865 + ((F_4007 * ((g_3998 * (2.1 + (0.5 * v_4_7865))) + 0.45)) * (if tr(lv_4014) { 0.55 } else { 1.0 })));;
                        g_3998 = (g_3998 * (F_4007 * 0.35));;
                    }
                    if tr(lv_4014) {
                        if (a_3996 < 0.5) {
                            break 'c4;
                        }
                        a_3996 = 1.0;;
                        v_5_7866 = ((((i64f(m::floor(((v_4_7865 / 8.0) * lv_4014))) as f64) + 0.5) / lv_4014) * 7.99);;
                        if ((v_5_7866 > 7.99) && (F_4007 == 0.0)) {
                            v_5_7866 = 7.99;;
                        }
                        k_4001 = (v_5_7866 - ((i32f(v_5_7866) | i32i(0)) as f64));;
                        i_3999 = (i32f(v_5_7866) | i32i(0));;
                    } else {
                        i_3999 = (i32f(v_4_7865) | i32i(0));;
                        v_4_7865 = (v_4_7865 - (i_3999 as f64));;
                        k_4001 = (if (i_3999 > 6) { v_4_7865 } else { (if (v_4_7865 > 0.68) { ((v_4_7865 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3999 > 7) && (F_4007 == 0.0)) {
                        i_3999 = 7;;
                        k_4001 = 0.0;;
                    } else {
                        if (i_3999 > 8) {
                            i_3999 = 9;;
                            k_4001 = 0.0;;
                        }
                    }
                    q_4002 = ((i_3999 * 3) as f64);;
                    j_4000 = (j_4000 * 3.0);;
                    n_4003 = (H_4004 * (1.0 - g_3998));;
                    v_6_7867 = (c_3988.getf(q_4002) + ((c_3988.getf((q_4002 + 3.0)) - c_3988.getf(q_4002)) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_6_7867 = (v_6_7867 + ((hz_4015.get(0) - v_6_7867) * n_4003));;
                    }
                    { let t0 = j_4000; let t1 = buf_3980.getif(t0); let t2 = ((t1 as f64) + ((v_6_7867 - (buf_3980.getif(j_4000) as f64)) * a_3996)); buf_3980.setf(t0, t2);  };
                    v_7_7868 = (c_3988.getf((q_4002 + 1.0)) + ((c_3988.getf((q_4002 + 4.0)) - c_3988.getf((q_4002 + 1.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_7_7868 = (v_7_7868 + ((hz_4015.get(1) - v_7_7868) * n_4003));;
                    }
                    { let t3 = (j_4000 + 1.0); let t4 = buf_3980.getif(t3); let t5 = ((t4 as f64) + ((v_7_7868 - (buf_3980.getif((j_4000 + 1.0)) as f64)) * a_3996)); buf_3980.setf(t3, t5);  };
                    v_8_7869 = (c_3988.getf((q_4002 + 2.0)) + ((c_3988.getf((q_4002 + 5.0)) - c_3988.getf((q_4002 + 2.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_8_7869 = (v_8_7869 + ((hz_4015.get(2) - v_8_7869) * n_4003));;
                    }
                    { let t6 = (j_4000 + 2.0); let t7 = buf_3980.getif(t6); let t8 = ((t7 as f64) + ((v_8_7869 - (buf_3980.getif((j_4000 + 2.0)) as f64)) * a_3996)); buf_3980.setf(t6, t8);  };
                }
                x_3_7861 = x_3_7861 + 1.0;
            }
            y_3_7871 = y_3_7871 + 1.0;
        }
        if ((m_3987.c_.get() == 2.0) && (Y_3992 > f_3979.y0_.get())) {
            y_4_7872 = f_3979.y0_.get();;
            'l5: while (y_4_7872 < Y_3992) {
                x_4_7862 = f_3979.x0_.get();;
                'l6: while (x_4_7862 < f_3979.x1_.get()) {
                    'c6: {
                        p_3_7877 = (x_4_7862 - (X_3991 as f64));;
                        if ((p_3_7877 < (-L_4011)) || (p_3_7877 >= (w_3989 + M_4012))) {
                            break 'c6;
                        }
                        if ((p_3_7877 < 0.0) || (p_3_7877 >= w_3989)) {
                            E_2_7874 = m_3987.en_.r().get((if (p_3_7877 < 0.0) { 0 } else { 1 }));;
                            q_2_7875 = (if (p_3_7877 < 0.0) { (-1.0 - p_3_7877) } else { (p_3_7877 - w_3989) });;
                            if ((E_2_7874.k_.r().getf(q_2_7875) * m_3987.a_.r().get(E_2_7874.p_.r().getif(q_2_7875))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3987.a_.r().getf(p_3_7877) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7880 = (((y_4_7872 * bw_3981) + x_4_7862) * 3.0);;
                        if (mask_3986.clone().some() && !tr(mask_3986.getf((j_3_7880 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7884 = (((Y_3992 * bw_3981) + x_4_7862) * 3.0);;
                        buf_3980.setif(j_3_7880, buf_3980.getif(i_3_7884));;
                        buf_3980.setif((j_3_7880 + 1.0), buf_3980.getif((i_3_7884 + 1.0)));;
                        buf_3980.setif((j_3_7880 + 2.0), buf_3980.getif((i_3_7884 + 2.0)));;
                    }
                    x_4_7862 = x_4_7862 + 1.0;
                }
                y_4_7872 = y_4_7872 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3713.getf(f_3979.bs_.get())) && (f_3979.ub_.get() < 0.3)) && !same(f_3979.bid_.get(), f_3979.nb_.get())) {
            self.f_forge_605(&f_3979, X_3991, bw_3981, bh_3982, &mask_3986);
        }
        if (f_3979.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, &hw_3983, &mask_3986);
        }
    }

    fn f_thunder_887(&self) {
        let l_g_HWS_5850 = self.g_HWS_5850.sl();
        let mut T_6316: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        T_6316 = Arr::of([0.0, 1.0, 2.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_6317: f64 = b0_;         let mut z_6318: [f64; 3] = <[f64; 3]>::u();
        let mut h_6319: i64 = 0;
        let mut j_6320: i64 = 0;
        z_6318 = [0.0, 0.0, 0.0];
        h_6319 = 0;;
        'l1: while (h_6319 < 3) {
            j_6320 = 0;;
            'l2: while (j_6320 < 3) {
                { let t0 = j_6320; let t1 = vg(&z_6318, t0); let t2 = (t1 + (vg(&self.g_TCO_5814.at(h_6319).atf(n_6317), j_6320) * l_g_HWS_5850.get(h_6319))); z_6318[t0 as usize] = t2;  };
                j_6320 = j_6320 + 1;
            }
            h_6319 = h_6319 + 1;
        }
        return z_6318;
 });
        self.f_draw_610(&self.g_s_5823.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HWS_5850, &Arr::<Arr<f64>>::of(vec![self.g_P_5824.r().d[3].get(), self.g_P_5824.r().d[5].get()]), &T_6316, &<Arr<f64>>::u());
    }

    fn f_heavens_886(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6300: i64 = 0;
        let mut y_6301: i64 = 0;
        let mut i_6302: i64 = 0;
        let mut i3_6303: i64 = 0;
        let mut u_6304: Arr<f64> = <Arr<f64>>::u();
        let mut a_6305: f64 = f64::NAN;
        let mut st_6306: [f64; 2] = <[f64; 2]>::u();
        let mut c_6307: Arr<f64> = <Arr<f64>>::u();
        let mut k0_6308: f64 = f64::NAN;
        let mut lit_6309: Arr<f64> = <Arr<f64>>::u();
        let mut mid_6310: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6311: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6312: Arr<f64> = <Arr<f64>>::u();
        let mut X_6313: f64 = f64::NAN;
        let mut v_6314: f64 = f64::NAN;
        let mut sf_6315: R<S16> = <R<S16>>::u();
        let mut y_2_8930: i64 = 0;
        let mut y_3_8931: i64 = 0;
        let mut y_4_8932: f64 = f64::NAN;
        let mut y_5_8933: i64 = 0;
        let mut y_6_8934: i64 = 0;
        let mut y_7_8935: i64 = 0;
        let mut y_8_8936: i64 = 0;
        let mut y_9_8937: i64 = 0;
        let mut u_3_8939: i64 = 0;
        let mut u_4_8940: i64 = 0;
        let mut u_5_8941: i64 = 0;
        let mut u_6_8942: f64 = f64::NAN;
        let mut x_3_8945: i64 = 0;
        let mut x_4_8946: i64 = 0;
        let mut x_5_8947: i64 = 0;
        let mut x_6_8948: i64 = 0;
        let mut x_7_8949: i64 = 0;
        let mut a_2_8950: f64 = f64::NAN;
        let mut a_3_8951: f64 = f64::NAN;
        let mut a_4_8952: f64 = f64::NAN;
        let mut a_5_8953: i64 = 0;
        let mut i_3_8955: i64 = 0;
        let mut i_4_8956: i64 = 0;
        let mut i_5_8957: i64 = 0;
        let mut st_2_8958: f64 = f64::NAN;
        let mut sh_2_8959: Arr<f64> = <Arr<f64>>::u();
        let mut k0_2_8960: f64 = f64::NAN;
        let mut k0_3_8961: f64 = f64::NAN;
        let mut k0_4_8962: f64 = f64::NAN;
        let mut X_2_8963: f64 = f64::NAN;
        let mut X_4_8965: f64 = f64::NAN;
        let mut c_3_8967: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_8968: Arr<f64> = <Arr<f64>>::u();
        let mut v_3_8970: i64 = 0;
        let mut hi_3_8972: Arr<f64> = <Arr<f64>>::u();
        self.g_sky_5843.set(self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5824.r().d[3].get()) }), R::new(S20 { _0_: Cell::new(12.0), _1_: JC::new(self.g_P_5824.r().d[4].get()) }), R::new(S20 { _0_: Cell::new(26.0), _1_: JC::new(self.g_P_5824.r().d[5].get()) }), R::new(S20 { _0_: Cell::new(38.0), _1_: JC::new(self.g_P_5824.r().d[6].get()) }), R::new(S20 { _0_: Cell::new(47.0), _1_: JC::new(self.g_P_5824.r().d[7].get()) })])));;
        y_6301 = 0;;
        'l1: while (y_6301 < 48) {
            u_6304 = self.g_sky_5843.r().get(y_6301);; i3_6303 = ((y_6301 * 128) * 3);; x_6300 = (i3_6303 + (128 * 3));;
            'l2: while (i3_6303 < x_6300) {
                l_g_fb_5.set(i3_6303, u_6304.get(0));;
                l_g_fb_5.set((i3_6303 + 1), u_6304.get(1));;
                l_g_fb_5.set((i3_6303 + 2), u_6304.get(2));;
                i3_6303 = (i3_6303 + 3);;
            }
            y_6301 = y_6301 + 1;
        }
        a_6305 = (self.g_wn_5836.get() * self.f_by_866(&Arr::<f64>::of(vec![1.0, 0.6, 0.9, 0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.0, 0.3, 0.0])));;
        if (a_6305 > 0.03) {
            i_6302 = 0;;
            'l3: while (i_6302 < 36) {
                x_3_8945 = i64f(m::floor((self.f_hs_831_0(((i_6302 as f64) * 3.1)) * 128.0)));;
                y_2_8930 = i64f(m::floor((self.f_hs_831_0(((i_6302 as f64) * 7.7)) * 34.0)));;
                if ((((x_3_8945 - 63) * (x_3_8945 - 63)) + ((y_2_8930 - 21) * (y_2_8930 - 21))) > 90) {
                    self.f_q_833_0(x_3_8945, y_2_8930, &self.g_foam_5840.get(), ((a_6305 * (0.35 + (0.4 * self.f_hs_831_1(i_6302)))) * (0.85 + (0.15 * m::sin(((self.g_t_5827.get() * 0.7) + ((i_6302 * 2) as f64)))))));
                }
                i_6302 = i_6302 + 1;
            }
        }
        st_6306 = (Arr::<[f64; 2]>::of(vec![[104.0, -16.0], [73.0, 42.0], [73.0, 60.0]])).getf(self.g_T3_5833.get());;
        if !((self.g_T3_5833.get() == 0.0) && (self.g_wd_5834.get() < 0.5)) {
            if ((self.g_T3_5833.get() == 0.0) && (self.g_s_5823.r().sun_.r().get(1) > 52.0)) {
                self.g_s_5823.r().sun_.r().set(0, 104.0);;
                self.g_s_5823.r().sun_.r().set(1, -16.0);;
            }
            i_3_8955 = 0;;
            'l4: while (i_3_8955 < 2) {
                { let t0 = (self.g_s_5823.r().sun_.get()); let t1 = i_3_8955; let t2 = t0.get(t1); let t3 = (t2 + (self.f_clamp_828_0(((vg(&st_6306, i_3_8955) - self.g_s_5823.r().sun_.r().get(i_3_8955)) * 0.5), (-8), 8) * self.g_dt_5828.get())); t0.set(t1, t3);  };
                i_3_8955 = i_3_8955 + 1;
            }
        }
        { let t4 = self.g_s_5823.get(); let t5 = t4.d[11].get(); let t6 = (t5 + (self.f_clamp_828_0(((vgf(&([56.0, 58.0, 21.0]), self.g_T3_5833.get()) - self.g_s_5823.r().d[11].get()) * 0.5), (-5), 5) * self.g_dt_5828.get())); t4.d[11].set(t6);  };
        if (((self.g_sunV_5837.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5823.r().sun_.r().get(1) < 56.0)) {
            a_2_8950 = m::min(1.0, ((self.g_sunV_5837.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))) * 1.3));;
            self.f_glo_838_0(self.g_s_5823.r().sun_.r().get(0), self.g_s_5823.r().sun_.r().get(1), 34, &self.g_low_5842.get(), (0.42 * a_2_8950));
            self.f_dsc_836_0(i64f(m::round(self.g_s_5823.r().sun_.r().get(0))), i64f(m::round(self.g_s_5823.r().sun_.r().get(1))), 8.3, &self.f_mx_832(&self.g_low_5842.get(), &Arr::<f64>::of(vec![255.0, 130.0, 50.0]), 0.35), (0.6 * a_2_8950));
            self.f_dsc_836_0(i64f(m::round(self.g_s_5823.r().sun_.r().get(0))), i64f(m::round(self.g_s_5823.r().sun_.r().get(1))), 6.6, &self.f_mx_832(&self.g_low_5842.get(), &Arr::<f64>::of(vec![255.0, 252.0, 230.0]), 0.6), a_2_8950);
        }
        if (((self.g_moonV_5838.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5823.r().d[11].get() < 53.0)) {
            y_3_8931 = i64f(m::round(self.g_s_5823.r().d[11].get()));;
            self.f_glo_838_1(63, y_3_8931, 22, &self.g_P_5824.r().d[7].get(), (0.42 * (self.g_moonV_5838.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5)))));
            self.f_dsc_836_1(63, y_3_8931, 5.4, [250.0, 244.0, 222.0], m::min(1.0, ((self.g_moonV_5838.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))) * 1.6)));
            self.f_bar_834_1((63 - 2), (y_3_8931 - 2), 2, 1, [218.0, 212.0, 200.0], (self.g_moonV_5838.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))));
            self.f_bar_834_1((63 + 1), (y_3_8931 + 1), 2, 2, [222.0, 216.0, 204.0], (self.g_moonV_5838.get() * (1.0 - self.f_sm_830_1(self.g_w_5829.r().get(10), 0, 0.5))));
        }
        { let t7 = self.g_s_5823.get(); let t8 = t7.d[21].get(); let t9 = (t8 + (self.g_dt_5828.get() * ((0.7 + (3.4 * self.g_w_5829.r().get(2))) + (2.6 * self.g_w_5829.r().get(11))))); t7.d[21].set(t9);  };
        lit_6309 = self.f_mx_832(&self.f_mx_832(&self.g_P_5824.r().d[2].get(), &self.g_P_5824.r().d[7].get(), 0.12), &self.g_low_5842.get(), (0.35 * self.g_wu_5835.get()));;
        mid_6310 = self.f_mx_832(&lit_6309, &self.g_P_5824.r().d[4].get(), 0.24);;
        sh_6311 = self.f_mx_832(&lit_6309, &self.g_P_5824.r().d[3].get(), 0.45);;
        k0_6308 = self.f_sm_830_0(self.g_w_5829.r().get(1), 0.02, 0.9);;
        if (k0_6308 > 0.01) {
            X_6313 = (self.f_wrap_870_0((116.0 + (self.g_s_5823.r().d[21].get() * 0.55)), 200) - 66.0);;
            self.f_mass_883(i64f(m::round((X_6313 + ((1.0 - k0_6308) * 140.0)))), 7, &self.g_FAIR_5815.get(0), 11, &lit_6309, &mid_6310, &sh_6311, 1);
            X_2_8963 = (self.f_wrap_870_0((8.0 + (self.g_s_5823.r().d[21].get() * 0.42)), 200) - 60.0);;
            self.f_mass_883(i64f(m::round((X_2_8963 + ((1.0 - k0_6308) * 140.0)))), 25, &self.g_FAIR_5815.get(1), 31, &lit_6309, &mid_6310, &sh_6311, 1);
        }
        a_3_8951 = self.g_w_5829.r().get(0);;
        if (a_3_8951 > 0.02) {
            self.f_streaks_884(3, (0.5 * a_3_8951), &self.f_mx_832(&self.g_P_5824.r().d[5].get(), &lit_6309, 0.6), 19, 33, 1.5, 3);
        }
        k0_2_8960 = self.f_sm_830_0(self.g_w_5829.r().get(2), 0.02, 0.8);;
        if (k0_2_8960 > 0.01) {
            c_6307 = (if (self.g_wu_5835.get() > 0.3) { self.f_mx_832(&self.g_P_5824.r().d[8].get(), &self.g_low_5842.get(), 0.5) } else { lit_6309.clone() });;
            i_4_8956 = 0;;
            'l5: while (i_4_8956 < 5) {
                X_4_8965 = ((self.f_wrap_870_0(((self.g_s_5823.r().d[21].get() * (1.5 + ((i_4_8956 as f64) * 0.13))) + ((i_4_8956 * 47) as f64)), 190) - 50.0) - ((1.0 - k0_2_8960) * 170.0));;
                y_4_8932 = vg(&([5.0, 12.0, 20.0, 27.0, 34.0]), i_4_8956);;
                u_3_8939 = (34 + (i_4_8956 * 6));;
                x_4_8946 = 0;;
                'l6: while (x_4_8946 < u_3_8939) {
                    v_6314 = (((m::sqrt(((x_4_8946 as f64) / (u_3_8939 as f64))) * (1.0 - ((x_4_8946 as f64) / (u_3_8939 as f64)))) * 2.6) * (1.4 + (2.6 * self.f_n1_851(((x_4_8946 as f64) / 7.0), (i_4_8956 + 70)))));;
                    if (v_6314 > 0.6) {
                        st_2_8958 = (((y_4_8932 - (i64f(m::floor((v_6314 * 0.6))) as f64)) - (i64f(m::floor(((x_4_8946 as f64) / 15.0))) as f64)) + (i64f(m::round((1.4 * self.f_n1_851(((x_4_8946 as f64) / 4.0), (i_4_8956 + 80))))) as f64));;
                        self.f_bar_834_2((X_4_8965 + (x_4_8946 as f64)), st_2_8958, 1, i64f(m::round(v_6314)), &c_6307, 0.85);
                        if (v_6314 > 2.4) {
                            self.f_bar_834_3((X_4_8965 + (x_4_8946 as f64)), ((st_2_8958 + (i64f(m::round(v_6314)) as f64)) - 1.0), 1, 1, &self.f_mx_832(&c_6307, &self.g_P_5824.r().d[4].get(), 0.3), 1);
                        }
                    }
                    x_4_8946 = x_4_8946 + 1;
                }
                i_4_8956 = i_4_8956 + 1;
            }
        }
        a_4_8952 = m::max(self.g_w_5829.r().get(3), (self.g_w_5829.r().get(9) * 0.55));;
        if (a_4_8952 > 0.02) {
            self.f_streaks_884(4, (0.5 * a_4_8952), &self.g_P_5824.r().d[3].get(), 3, 30, 3.0, 5);
            self.f_streaks_884(4, (0.45 * a_4_8952), &self.g_P_5824.r().d[6].get(), 8, 36, 2.4, 25);
        }
        if ((self.g_w_5829.r().get(3) > 0.02) && (self.g_wu_5835.get() > 0.02)) {
            y_5_8933 = 38;;
            'l7: while (y_5_8933 < 44) {
                self.f_bar_834_0((46 + ((y_5_8933 - 41).abs() * 4)), y_5_8933, (66 - ((y_5_8933 - 41).abs() * 9)), 1, &self.f_mx_832(&self.g_low_5842.get(), &Arr::<f64>::of(vec![255.0, 110.0, 60.0]), 0.3), ((vg(&([0.3, 0.7, 1.0, 1.0, 0.7, 0.3]), (y_5_8933 - 38)) * self.g_w_5829.r().get(3)) * self.g_wu_5835.get()));
                y_5_8933 = y_5_8933 + 1;
            }
        }
        if (self.g_w_5829.r().get(5) > 0.02) {
            self.f_ceiling_885(self.g_w_5829.r().get(5), 15, &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[4].get(), 0.15), &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[5].get(), 0.3), 3.0, 11);
        }
        if (self.g_w_5829.r().get(6) > 0.02) {
            self.f_ceiling_885(self.g_w_5829.r().get(6), 8, &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[4].get(), 0.1), &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[4].get(), 0.5), 1.6, 21);
        }
        if (self.g_w_5829.r().get(8) > 0.02) {
            self.f_ceiling_885(self.g_w_5829.r().get(8), 12, &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[4].get(), 0.1), &self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[5].get(), 0.4), 2.0, 31);
            self.f_streaks_884(3, (0.4 * self.g_w_5829.r().get(8)), &self.g_P_5824.r().d[3].get(), 16, 30, 3.0, 45);
        }
        k0_3_8961 = self.f_sm_830_0(self.g_w_5829.r().get(7), 0.02, 0.9);;
        if (k0_3_8961 > 0.01) {
            c_3_8967 = self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[9].get(), 0.35);;
            hi_6312 = self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[4].get(), 0.4);;
            x_5_8947 = 0;;
            'l8: while (x_5_8947 < 128) {
                u_4_8940 = i64f(m::round(((((6.0 + (10.0 * self.f_sm_830_3(x_5_8947, 20, 110))) + (3.0 * self.f_n1_851((((x_5_8947 as f64) - self.g_s_5823.r().d[21].get()) / 9.0), 51))) + (1.6 * self.f_n1_851((((x_5_8947 as f64) - self.g_s_5823.r().d[21].get()) / 3.0), 52))) - ((1.0 - k0_3_8961) * 28.0))));;
                y_6_8934 = 0;;
                'l9: while (y_6_8934 < u_4_8940) {
                    self.f_q_833_2(x_5_8947, y_6_8934, &(if (y_6_8934 > (u_4_8940 - 4)) { hi_6312.clone() } else { c_3_8967.clone() }), 1);
                    y_6_8934 = y_6_8934 + 1;
                }
                if (x_5_8947 > 76) {
                    y_7_8935 = 0.max(u_4_8940);;
                    'l10: while (y_7_8935 < 47) {
                        self.f_q_833_0(x_5_8947, y_7_8935, &hi_6312, ((0.3 * k0_3_8961) * self.f_sm_830_2((((x_5_8947 - 84) as f64) + (((y_7_8935 - 20) as f64) * 0.4)), 0, 38)));
                        y_7_8935 = y_7_8935 + 1;
                    }
                }
                x_5_8947 = x_5_8947 + 1;
            }
        }
        sf_6315 = { let t10 = self.g_s_5823.r().sfr_.get(); if t10.some() { t10 } else { { let t11 = self.g_s_5823.get(); let t12 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(138)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(46.0), top_: Cell::new(1.0), base_: Cell::new(27.0), ground_: Cell::new(41.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([30.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); t11.sfr_.set(t12.clone()); t12 } } };
        let _ = self.f_step_599(&sf_6315, self.g_w_5829.r().get(10), self.g_t_5827.get());
        self.g_s_5823.r().d[17].set(sf_6315.flash_.get());;
        if tr(sf_6315.on_.get()) {
            self.f_thunder_887();
        }
        k0_4_8962 = self.f_sm_830_0(self.g_w_5829.r().get(11), 0.02, 0.95);;
        if (k0_4_8962 > 0.01) {
            c_4_8968 = self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[9].get(), (0.12 * self.g_wd_5834.get()));;
            sh_2_8959 = self.f_mx_832(&self.g_P_5824.r().d[3].get(), &self.g_P_5824.r().d[0].get(), 0.3);;
            hi_3_8972 = self.f_mx_832(&self.g_P_5824.r().d[4].get(), &self.g_P_5824.r().d[5].get(), 0.35);;
            x_6_8948 = 0;;
            'l11: while (x_6_8948 < 128) {
                u_5_8941 = i64f(m::round(((((22.0 + (15.0 * m::pow(((x_6_8948 as f64) / 127.0), 0.8))) + (7.0 * (self.f_n1_851((((x_6_8948 as f64) - (self.g_s_5823.r().d[21].get() * 1.4)) / 15.0), 61) - 0.5))) + (3.0 * (self.f_n1_851((((x_6_8948 as f64) - (self.g_s_5823.r().d[21].get() * 1.4)) / 4.0), 62) - 0.5))) - ((1.0 - k0_4_8962) * 52.0))));;
                v_3_8970 = i64f(m::round((((u_5_8941 - 7) as f64) - (5.0 * self.f_n1_851((((x_6_8948 as f64) - self.g_s_5823.r().d[21].get()) / 17.0), 63)))));;
                i_5_8957 = i64f(m::round((((v_3_8970 - 7) as f64) - (6.0 * self.f_n1_851((((x_6_8948 as f64) - (self.g_s_5823.r().d[21].get() * 0.7)) / 23.0), 64)))));;
                y_8_8936 = 0;;
                'l12: while (y_8_8936 < u_5_8941) {
                    self.f_q_833_2(x_6_8948, y_8_8936, &(if (y_8_8936 < i_5_8957) { hi_3_8972.clone() } else { (if (y_8_8936 < v_3_8970) { c_4_8968.clone() } else { sh_2_8959.clone() }) }), 1);
                    y_8_8936 = y_8_8936 + 1;
                }
                x_6_8948 = x_6_8948 + 1;
            }
        }
        a_5_8953 = (if ((((tr(self.g_s_5823.r().d[31].get()) && (self.g_T3_5833.get() == 0.0)) && (self.g_pg_5832.get() < 4.0)) && (self.g_s_5823.r().d[24].get() > 14.0)) && (self.g_s_5823.r().d[24].get() < 95.0)) { 1 } else { 0 });;
        { let t13 = self.g_s_5823.get(); let t14 = self.f_clamp_828_1((self.g_s_5823.r().d[23].get() + (if (a_5_8953 != 0) { (self.g_dt_5828.get() / 6.0) } else { ((-self.g_dt_5828.get()) / 10.0) })), 0.0, 1.0); t13.d[23].set(t14); };
        if (self.g_s_5823.r().d[23].get() > 0.0) {
            y_9_8937 = 14;;
            'l13: while (y_9_8937 < 48) {
                x_7_8949 = 20;;
                'l14: while (x_7_8949 < 108) {
                    u_6_8942 = (m::sqrt(((((x_7_8949 - 64) * (x_7_8949 - 64)) + ((y_9_8937 - 54) * (y_9_8937 - 54))) as f64)) - 31.0);;
                    if ((u_6_8942 >= 0.0) && (u_6_8942 < 7.2)) {
                        self.f_q_833_1(x_7_8949, y_9_8937, self.g_BOWC_5820.get(i64f(m::floor((u_6_8942 / 1.2)))), (0.45 * self.f_sm_830_2(self.g_s_5823.r().d[23].get(), 0, 1)));
                    }
                    x_7_8949 = x_7_8949 + 1;
                }
                y_9_8937 = y_9_8937 + 1;
            }
        }
    }

    fn f_go_867_0(&self, key_6092: Sym, to_6093: i64, sp_6094: f64) -> f64 {
        { let t0 = self.g_s_5823.get(); let t1 = key_6092; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1(((to_6093 as f64) - self.g_s_5823.r().dg(key_6092)), ((-sp_6094) * self.g_dt_5828.get()), (sp_6094 * self.g_dt_5828.get()))); t0.ds(t1, t3);  };
        return self.g_s_5823.r().dg(key_6092);
    }

    fn f_pose_850(&self, Q_6035: &R<S26>, p_6036: f64) -> Arr<f64> {
        let mut S_6037: Arr<R<S27>> = <Arr<R<S27>>>::u();
        let mut n_6038: i64 = 0;
        let mut i_6039: i64 = 0;
        let mut j_6040: i64 = 0;
        let mut o_6041: Arr<f64> = <Arr<f64>>::u();
        let mut a_6042: R<S27> = <R<S27>>::u();
        let mut b_6043: R<S27> = <R<S27>>::u();
        let mut h_6044: f64 = f64::NAN;
        let mut t_6045: f64 = f64::NAN;
        let mut t2_6046: f64 = f64::NAN;
        let mut t3_6047: f64 = f64::NAN;
        let mut M_6048: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        S_6037 = Q_6035.S_.get();
        n_6038 = S_6037.len();
        i_6039 = (n_6038 - 1);
        o_6041 = Arr::<f64>::of(vec![]);
        'l1: while ((i_6039 > 0) && (p_6036 < S_6037.at(i_6039)._0_.get())) {
            i_6039 = i_6039 - 1;
        }
        a_6042 = S_6037.get(i_6039);
        b_6043 = S_6037.getf((((i_6039 + 1) as f64) % (n_6038 as f64)));
        h_6044 = (((b_6043._0_.get() - a_6042._0_.get()) + 1.0) % 1.0);
        t_6045 = ((p_6036 - a_6042._0_.get()) / h_6044);
        t2_6046 = (t_6045 * t_6045);
        t3_6047 = (t2_6046 * t_6045);
        M_6048 = Q_6035.M_.get();
        j_6040 = 0;;
        'l2: while (j_6040 < a_6042._1_.r().len()) {
            let _ = o_6041.push((((((((2.0 * t3_6047) - (3.0 * t2_6046)) + 1.0) * a_6042._1_.r().get(j_6040)) + ((((t3_6047 - (2.0 * t2_6046)) + t_6045) * h_6044) * M_6048.at(i_6039).get(j_6040))) + (((3.0 * t2_6046) - (2.0 * t3_6047)) * b_6043._1_.r().get(j_6040))) + (((t3_6047 - t2_6046) * h_6044) * M_6048.atf((((i_6039 + 1) as f64) % (n_6038 as f64))).get(j_6040))));
            j_6040 = j_6040 + 1;
        }
        return o_6041.clone();
    }

    fn f_fp_839(&self, R_5958: &Ta<u8>, p_5959: &Arr<Arr<f64>>, id_5960: i64, only_5961: f64) {
        let mut y_5962: i64 = 0;
        let mut i_5963: i64 = 0;
        let mut j_5964: i64 = 0;
        let mut n_5965: i64 = 0;
        let mut xs_5966: Arr<f64> = <Arr<f64>>::u();
        let mut a_5967: Arr<f64> = <Arr<f64>>::u();
        let mut b_5968: Arr<f64> = <Arr<f64>>::u();
        let mut x_5969: i64 = 0;
        let mut y0_5970: f64 = f64::NAN;
        let mut y1_5971: f64 = f64::NAN;
        let mut i_2_8751: i64 = 0;
        let mut i_3_8752: i64 = 0;
        let mut b_3_8757: i64 = 0;
        n_5965 = p_5959.len();
        y0_5970 = 1000000000.0;
        y1_5971 = -1000000000.0;
        i_5963 = 0;;
        'l1: while (i_5963 < n_5965) {
            y0_5970 = m::min(y0_5970, p_5959.at(i_5963).get(1));;
            y1_5971 = m::max(y1_5971, p_5959.at(i_5963).get(1));;
            i_5963 = i_5963 + 1;
        }
        y_5962 = 0.max(i64f(m::floor(y0_5970)));;
        'l2: while (y_5962 < 64.min(i64f(m::ceil(y1_5971)))) {
            xs_5966 = Arr::<f64>::of(vec![]);;
            i_2_8751 = 0;; j_5964 = (n_5965 - 1);;
            'l3: while (i_2_8751 < n_5965) {
                a_5967 = p_5959.get(i_2_8751);;
                b_5968 = p_5959.get(j_5964);;
                if ((a_5967.get(1) > ((y_5962 as f64) + 0.5)) != (b_5968.get(1) > ((y_5962 as f64) + 0.5))) {
                    let _ = xs_5966.push((a_5967.get(0) + (((((y_5962 as f64) + 0.5) - a_5967.get(1)) * (b_5968.get(0) - a_5967.get(0))) / (b_5968.get(1) - a_5967.get(1)))));
                }
                j_5964 = { let o_ = i_2_8751; i_2_8751 = o_ + 1; o_ };;
            }
            if (xs_5966.len() > 2) {
                let _ = xs_5966.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut m_5972: f64 = b0_; let mut q_5973: f64 = b1_;         return (m_5972 - q_5973);
 });
            } else {
                if (xs_5966.get(0) > xs_5966.get(1)) {
                    let _ = xs_5966.reverse();
                }
            }
            i_3_8752 = 0;;
            'l4: while ((i_3_8752 + 1) < xs_5966.len()) {
                x_5969 = 0.max(i64f(m::round(xs_5966.get(i_3_8752))));; b_3_8757 = 128.min(i64f(m::round(xs_5966.get((i_3_8752 + 1)))));;
                'l5: while (x_5969 < b_3_8757) {
                    if (only_5961.is_nan() || ((R_5958.geti(((y_5962 * 128) + x_5969)) as f64) == only_5961)) {
                        R_5958.seti(((y_5962 * 128) + x_5969), id_5960);;
                    }
                    x_5969 = x_5969 + 1;
                }
                i_3_8752 = (i_3_8752 + 2);;
            }
            y_5962 = y_5962 + 1;
        }
    }

    fn f_ridges_876(&self) {
        let mut a_6194: f64 = f64::NAN;
        let mut x_6195: i64 = 0;
        let mut y_6196: i64 = 0;
        let mut h_6197: f64 = f64::NAN;
        let mut u_6198: f64 = f64::NAN;
        let mut h_2_8851: i64 = 0;
        a_6194 = self.g_E_5826.d[7].get();
        { let t0 = self.g_s_5823.get(); let t1 = t0.d[33].get(); let t2 = (t1 + (self.g_dt_5828.get() * ((3.0 + (5.0 * self.g_g_5830.r().get(2))) + (6.0 * self.g_g_5830.r().get(11))))); t0.d[33].set(t2);  };
        x_6195 = 20;;
        'l1: while (x_6195 < 128) {
            u_6198 = m::abs(m::sin(((((x_6195 as f64) + self.g_s_5823.r().d[33].get()) * 0.085) + (0.6 * m::sin(((x_6195 as f64) * 0.03))))));;
            h_6197 = (((((1.0 - u_6198) * (1.0 - u_6198)) * 4.6) * a_6194) + (((1.0 - m::abs(m::sin(((((x_6195 as f64) + (self.g_s_5823.r().d[33].get() * 0.7)) * 0.047) + 2.0)))) * 3.0) * a_6194));;
            h_2_8851 = i64f(m::round((h_6197 - 0.6)));;
            y_6196 = (47 - h_2_8851);;
            'l2: while (y_6196 < 47) {
                if (h_2_8851 > 0) {
                    self.g_R_5825.r().seti(((y_6196 * 128) + x_6195), (if ((y_6196 == (47 - h_2_8851)) && (h_2_8851 > 3)) { 7 } else { 27 }));;
                }
                y_6196 = y_6196 + 1;
            }
            x_6195 = x_6195 + 1;
        }
    }

    fn f_rd_841(&self, R_5974: &Ta<u8>, cx_5975: f64, cy_5976: f64, r_5977: f64, id_5978: i64, only_5979: f64, ry_5980: f64) {
        let mut x_5981: i64 = 0;
        let mut y_5982: i64 = 0;
        let mut dy_5983: f64 = f64::NAN;
        let mut h_5984: f64 = f64::NAN;
        let mut x1_5985: i64 = 0;
        let mut y1_5986: i64 = 0;
        let mut p_5987: i64 = 0;
        let mut ry_2_8759: f64 = f64::NAN;
        let mut dy_2_8760: f64 = f64::NAN;
        ry_2_8759 = { let t0 = ry_5980; if tr(t0) { t0 } else { r_5977 } };;
        y1_5986 = (64 - 1).min(i64f(m::ceil((cy_5976 + ry_2_8759))));
        y_5982 = 0.max(i64f(m::floor((cy_5976 - ry_2_8759))));;
        'l1: while (y_5982 <= y1_5986) {
            'c1: {
                dy_5983 = ((((y_5982 as f64) + 0.5) - cy_5976) / ry_2_8759);;
                dy_2_8760 = (1.0 - (dy_5983 * dy_5983));;
                if (dy_2_8760 < 0.0) {
                    break 'c1;
                }
                h_5984 = (r_5977 * m::sqrt(dy_2_8760));;
                x_5981 = 0.max(i64f(m::ceil(((cx_5975 - h_5984) - 0.5))));;
                x1_5985 = (128 - 1).min(i64f(m::floor(((cx_5975 + h_5984) - 0.5))));;
                p_5987 = ((y_5982 * 128) + x_5981);;
                'l2: while (x_5981 <= x1_5985) {
                    if (only_5979.is_nan() || ((R_5974.geti(p_5987) as f64) == only_5979)) {
                        R_5974.seti(p_5987, id_5978);;
                    }
                    x_5981 = x_5981 + 1; p_5987 = p_5987 + 1;
                }
            }
            y_5982 = y_5982 + 1;
        }
    }

    fn f_stk_842(&self, R_5988: &Ta<u8>, p_5989: &Arr<Arr<f64>>, w0_5990: f64, w1_5991: f64, id_5992: i64) {
        let mut i_5993: i64 = 0;
        let mut j_5994: i64 = 0;
        let mut n_5995: i64 = 0;
        let mut m_5996: i64 = 0;
        let mut f_5997: f64 = f64::NAN;
        let mut w_5998: f64 = f64::NAN;
        m_5996 = (p_5989.len() - 1);
        i_5993 = 0;;
        'l1: while (i_5993 < m_5996) {
            n_5995 = 1.max(i64f(m::ceil(m::max(m::abs((p_5989.at((i_5993 + 1)).get(0) - p_5989.at(i_5993).get(0))), m::abs((p_5989.at((i_5993 + 1)).get(1) - p_5989.at(i_5993).get(1)))))));;
            j_5994 = 0;;
            'l2: while (j_5994 <= n_5995) {
                f_5997 = ((j_5994 as f64) / (n_5995 as f64));
                w_5998 = (self.f_lerp_829(w0_5990, w1_5991, (((i_5993 as f64) + f_5997) / (m_5996 as f64))) / 2.0);
                self.f_rd_841(&R_5988, self.f_lerp_829(p_5989.at(i_5993).get(0), p_5989.at((i_5993 + 1)).get(0), f_5997), self.f_lerp_829(p_5989.at(i_5993).get(1), p_5989.at((i_5993 + 1)).get(1), f_5997), m::max(0.6, w_5998), id_5992, f64::NAN, f64::NAN);
                j_5994 = j_5994 + 1;
            }
            i_5993 = i_5993 + 1;
        }
    }

    fn f_claws_875(&self, out_6174: &Arr<Arr<f64>>, m_6175: f64, F_6176: f64, K_6177: f64) {
        let mut ph_6178: f64 = f64::NAN;
        let mut i_6179: i64 = 0;
        let mut b0_6180: Arr<f64> = <Arr<f64>>::u();
        let mut bx_6181: f64 = f64::NAN;
        let mut bb_6182: f64 = f64::NAN;
        let mut fx_6183: f64 = f64::NAN;
        let mut Q_6184: f64 = f64::NAN;
        let mut tp_6185: Arr<f64> = <Arr<f64>>::u();
        let mut tb_6186: Arr<f64> = <Arr<f64>>::u();
        let mut an_6187: f64 = f64::NAN;
        let mut o7_6188: Arr<f64> = <Arr<f64>>::u();
        let mut aa_6189: f64 = f64::NAN;
        let mut l7_6190: f64 = f64::NAN;
        let mut i_2_8841: i64 = 0;
        ph_6178 = (self.g_p_5844.get() * 6.283185307179586);
        i_6179 = 0;;
        'l1: while (i_6179 < 5) {
            b0_6180 = out_6174.get((13 + (i_6179 * 3)));;
            bx_6181 = b0_6180.get(0);;
            bb_6182 = (b0_6180.get(1) + (4.5 * F_6176));;
            fx_6183 = m::sin(((ph_6178 * 3.0) - ((i_6179 as f64) * 0.55)));;
            Q_6184 = (vg(&([6.5, 10.0, 6.0, 11.0, 7.5]), i_6179) * K_6177);;
            self.f_stk_842(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(bx_6181 + 1.5), (bb_6182 - 2.0)]), Arr::<f64>::of(vec![(bx_6181 + 1.6), (bb_6182 + (Q_6184 * 0.45))]), Arr::<f64>::of(vec![((bx_6181 - 0.5) - (fx_6183 * 0.6)), (bb_6182 + (Q_6184 * 0.8))]), Arr::<f64>::of(vec![((bx_6181 - 3.0) - fx_6183), (bb_6182 + Q_6184)])]), (1.8 + (3.0 * K_6177)), (0.9 + (0.8 * K_6177)), 7);
            i_6179 = i_6179 + 1;
        }
        tp_6185 = out_6174.getf((m_6175 - 1.0));;
        tb_6186 = out_6174.getf((m_6175 - 5.0));;
        an_6187 = m::atan2((tp_6185.get(1) - tb_6186.get(1)), (tp_6185.get(0) - tb_6186.get(0)));;
        i_2_8841 = 0;;
        'l2: while (i_2_8841 < 4) {
            o7_6188 = out_6174.getf(((m_6175 - 1.0) - ((i_2_8841 * 4) as f64)));;
            aa_6189 = (((an_6187 - 0.5) - ((i_2_8841 as f64) * 0.22)) + (m::sin(((ph_6178 * 3.0) + (i_2_8841 as f64))) * 0.08));;
            l7_6190 = (((if (i_2_8841 != 0) { 8.0 } else { 5.5 }) * K_6177) + 1.0);;
            self.f_stk_842(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(o7_6188.get(0) + 1.0), (o7_6188.get(1) + 1.5)]), Arr::<f64>::of(vec![((o7_6188.get(0) + ((m::cos(aa_6189) * l7_6190) * 0.6)) + 0.6), ((o7_6188.get(1) + 2.0) + ((m::sin(aa_6189) * l7_6190) * 0.6))]), Arr::<f64>::of(vec![(o7_6188.get(0) + (m::cos((aa_6189 + 0.55)) * l7_6190)), ((o7_6188.get(1) + 2.5) + (m::sin((aa_6189 + 0.55)) * l7_6190))])]), (1.6 + (2.4 * K_6177)), (1.0 + (0.5 * K_6177)), 7);
            i_2_8841 = i_2_8841 + 1;
        }
    }

    fn f_wave_874(&self) {
        let mut rr_6130: f64 = f64::NAN;
        let mut P0_6131: Arr<f64> = <Arr<f64>>::u();
        let mut i_6133: i64 = 0;
        let mut j_6134: i64 = 0;
        let mut x_6135: i64 = 0;
        let mut y_6136: i64 = 0;
        let mut o_6137: Arr<f64> = <Arr<f64>>::u();
        let mut Ks_6138: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut h_6139: i64 = 0;
        let mut F_6140: f64 = f64::NAN;
        let mut K_6141: f64 = f64::NAN;
        let mut pt_6142: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sc_6143: f64 = f64::NAN;
        let mut A_6144: f64 = f64::NAN;
        let mut out_6145: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut inn_6146: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut m_6147: i64 = 0;
        let mut cr_6148: Arr<f64> = <Arr<f64>>::u();
        let mut u_6149: f64 = f64::NAN;
        let mut u2_6150: f64 = f64::NAN;
        let mut B_6151: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut C2_6152: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut f_6153: f64 = f64::NAN;
        let mut a0_6154: Arr<f64> = <Arr<f64>>::u();
        let mut a1_6155: [f64; 2] = <[f64; 2]>::u();
        let mut gg_6156: f64 = f64::NAN;
        let mut gap_6157: f64 = f64::NAN;
        let mut j_3_8823: i64 = 0;
        let mut j_4_8824: i64 = 0;
        let mut i_2_8825: i64 = 0;
        let mut i_3_8826: i64 = 0;
        let mut i_4_8827: i64 = 0;
        let mut f_3_8833: f64 = f64::NAN;
        P0_6131 = Arr::<f64>::of(vec![]);
        Ks_6138 = Arr::<R<S25>>::of(vec![R::new(S25 { _0_: JC::new(self.g_KC_5793.clone()), _1_: Cell::new(((1.0 - self.g_E_5826.d[4].get()) - self.g_E_5826.d[5].get())) }), R::new(S25 { _0_: JC::new(self.g_KR_5794.clone()), _1_: Cell::new(self.g_E_5826.d[4].get()) }), R::new(S25 { _0_: JC::new(self.g_KG_5795.clone()), _1_: Cell::new(self.g_E_5826.d[5].get()) })]);
        pt_6142 = Arr::<Arr<f64>>::of(vec![]);
        sc_6143 = (self.g_s_5823.r().d[13].get() * 4.0);
        A_6144 = (self.g_E_5826.d[1].get() * self.g_s_5823.r().d[4].get());
        let _ = self.g_R_5825.r().fill(0.0, f64::NAN, f64::NAN);
        h_6139 = 0;;
        'l1: while (h_6139 < 3) {
            'c1: {
                if (Ks_6138.at(h_6139)._1_.get() < 0.004) {
                    break 'c1;
                }
                o_6137 = self.f_pose_850(&Ks_6138.at(h_6139)._0_.get(), self.g_p_5844.get());;
                j_6134 = 0;;
                'l2: while (j_6134 < o_6137.len()) {
                    P0_6131.set(j_6134, ({ let t0 = P0_6131.get(j_6134); if tr(t0) { t0 } else { 0.0 } } + (o_6137.get(j_6134) * Ks_6138.at(h_6139)._1_.get())));;
                    j_6134 = j_6134 + 1;
                }
            }
            h_6139 = h_6139 + 1;
        }
        F_6140 = (P0_6131.get(0) * self.g_E_5826.d[3].get());;
        K_6141 = (P0_6131.get(1) * self.g_E_5826.d[6].get());;
        i_6133 = 2;;
        'l3: while (i_6133 < P0_6131.len()) {
            let _ = pt_6142.clone().push(Arr::<f64>::of(vec![(P0_6131.get(i_6133) + ((self.g_s_5823.r().d[2].get() * self.f_clamp_828_0(((134.0 - P0_6131.get(i_6133)) / 60.0), 0, 1)) * self.f_clamp_828_0(((60.0 - P0_6131.get((i_6133 + 1))) / 20.0), 0, 1))), (57.0 + ((P0_6131.get((i_6133 + 1)) - 57.0) * (if (P0_6131.get((i_6133 + 1)) < 57.0) { A_6144 } else { 1.0 })))]));
            i_6133 = (i_6133 + 2);;
        }
        self.f_fp_839(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![49.0, 32.0]), Arr::<f64>::of(vec![52.0, 32.0]), Arr::<f64>::of(vec![56.5, 37.0]), Arr::<f64>::of(vec![64.0, 43.6]), Arr::<f64>::of(vec![75.0, 49.0]), Arr::<f64>::of(vec![27.0, 49.0]), Arr::<f64>::of(vec![36.0, 44.0]), Arr::<f64>::of(vec![44.0, 37.4])]), 1, f64::NAN);
        self.f_fp_839(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![49.0, 32.0]), Arr::<f64>::of(vec![52.0, 32.0]), Arr::<f64>::of(vec![56.5, 37.0]), Arr::<f64>::of(vec![(59.0 + sc_6143), (40.0 + (sc_6143 * 0.8))]), Arr::<f64>::of(vec![55.0, (38.6 + (sc_6143 * 0.7))]), Arr::<f64>::of(vec![53.0, (41.0 + sc_6143)]), Arr::<f64>::of(vec![50.5, (38.4 + (sc_6143 * 0.6))]), Arr::<f64>::of(vec![48.0, (41.0 + sc_6143)]), Arr::<f64>::of(vec![46.0, (38.0 + (sc_6143 * 0.7))]), Arr::<f64>::of(vec![(41.5 - sc_6143), (39.8 + (sc_6143 * 0.8))]), Arr::<f64>::of(vec![44.0, 37.4])]), 2, 1.0);
        i_2_8825 = (47 * 128);;
        'l4: while (i_2_8825 < 8192) {
            self.g_R_5825.r().seti(i_2_8825, 3);;
            i_2_8825 = i_2_8825 + 1;
        }
        self.f_ridges_876();
        out_6145 = self.f_crv_843(&pt_6142.slice(0.0, 8.0), 5);;
        inn_6146 = self.f_crv_843(&pt_6142.slice(7.0, f64::NAN), 5);;
        m_6147 = out_6145.len();;
        cr_6148 = out_6145.get(17);;
        self.f_fp_839(&self.g_R_5825.get(), &out_6145.concat(&inn_6146).concat(&(Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![134.0, 66.0])]))), 4, f64::NAN);
        j_3_8823 = (-1);;
        'l5: while (j_3_8823 < 5) {
            'c5: {
                u_6149 = m::max(0.05, (((j_3_8823 as f64) + (self.g_s_5823.r().d[1].get() % 1.0)) / 5.0));;
                u2_6150 = ((((j_3_8823 as f64) + (self.g_s_5823.r().d[1].get() % 1.0)) / 5.0) + 0.085);;
                B_6151 = Arr::<Arr<f64>>::of(vec![]);;
                C2_6152 = Arr::<Arr<f64>>::of(vec![]);;
                if (u2_6150 < 0.07) {
                    break 'c5;
                }
                i_3_8826 = 0;;
                'l6: while (i_3_8826 <= 14) {
                    f_6153 = ((i_3_8826 as f64) / 14.0);;
                    a0_6154 = inn_6146.get((inn_6146.len() - 1).min(i64f(m::round((8.0 + (f_6153 * ((inn_6146.len() - 9) as f64)))))));;
                    a1_6155 = [self.f_lerp_829(cr_6148.get(0), 150.0, m::pow(f_6153, 0.8)), self.f_lerp_829((cr_6148.get(1) + 3.0), 70.0, f_6153)];;
                    let _ = B_6151.clone().push(Arr::<f64>::of(vec![self.f_lerp_829(a0_6154.get(0), a1_6155[0], u_6149), self.f_lerp_829(a0_6154.get(1), a1_6155[1], u_6149)]));
                    let _ = C2_6152.clone().push(Arr::<f64>::of(vec![self.f_lerp_829(a0_6154.get(0), a1_6155[0], u2_6150), self.f_lerp_829(a0_6154.get(1), a1_6155[1], u2_6150)]));
                    i_3_8826 = i_3_8826 + 1;
                }
                self.f_fp_839(&self.g_R_5825.get(), &B_6151.clone().concat(&C2_6152.reverse()), (if (((j_3_8823 + i64f(m::floor(self.g_s_5823.r().d[1].get()))) % 2) != 0) { 5 } else { 6 }), 4.0);
            }
            j_3_8823 = j_3_8823 + 1;
        }
        if (F_6140 > 0.06) {
            i_4_8827 = 11;;
            'l7: while (i_4_8827 < m_6147) {
                gg_6156 = (((i_4_8827 - 8) as f64) / ((m_6147 - 8) as f64));;
                gap_6157 = (if (self.g_p_5844.get() > 0.7) { (self.f_sm_830_0(self.g_p_5844.get(), 0.7, 0.92) * (2.0 + (self.f_hs_831_0(((i_4_8827 as f64) * 3.1)) * 5.0))) } else { 0.0 });;
                rr_6130 = ((((2.0 + (1.5 * m::sin((gg_6156 * 3.141592653589793)))) + (if ((i_4_8827 % 6) == 3) { 1.5 } else { 0.0 })) * F_6140) - gap_6157);;
                if (rr_6130 > 1.25) {
                    if (((i_4_8827 % 2) != 0) || (self.g_p_5844.get() > 0.6)) {
                        self.f_rd_841(&self.g_R_5825.get(), (out_6145.at(i_4_8827).get(0) + 0.5), (out_6145.at(i_4_8827).get(1) + m::min(rr_6130, 2.2)), rr_6130, 7, f64::NAN, m::max(0.8, (rr_6130 * (if (self.g_p_5844.get() > 0.7) { 0.8 } else { 1.0 }))));
                    }
                }
                if (((rr_6130 > 0.15) && (i_4_8827 < (m_6147 - 1))) && (gg_6156 > (1.0 - (F_6140 * 3.6)))) {
                    f_3_8833 = m::max(m::max(m::abs((out_6145.at((i_4_8827 + 1)).get(0) - out_6145.at(i_4_8827).get(0))), m::abs((out_6145.at((i_4_8827 + 1)).get(1) - out_6145.at(i_4_8827).get(1)))), 1.0);;
                    j_4_8824 = 0;;
                    'l8: while ((j_4_8824 as f64) <= f_3_8833) {
                        x_6135 = i64f(m::round(self.f_lerp_829(out_6145.at(i_4_8827).get(0), out_6145.at((i_4_8827 + 1)).get(0), ((j_4_8824 as f64) / f_3_8833))));;
                        y_6136 = i64f(m::round(self.f_lerp_829(out_6145.at(i_4_8827).get(1), out_6145.at((i_4_8827 + 1)).get(1), ((j_4_8824 as f64) / f_3_8833))));;
                        if ((((x_6135 >= 0) && (x_6135 < 128)) && (y_6136 >= 0)) && (y_6136 < 62)) {
                            self.g_R_5825.r().seti(((y_6136 * 128) + x_6135), 7);;
                            if (rr_6130 > 0.6) {
                                self.g_R_5825.r().seti((((y_6136 + 1) * 128) + x_6135), 7);;
                            }
                        }
                        j_4_8824 = j_4_8824 + 1;
                    }
                }
                i_4_8827 = i_4_8827 + 1;
            }
        }
        if (K_6141 > 0.12) {
            self.f_claws_875(&out_6145, (m_6147 as f64), F_6140, K_6141);
        }
        self.g_s_5823.r().out_.set(out_6145.clone());;
        self.g_s_5823.r().inn_.set(inn_6146.clone());;
        self.g_s_5823.r().cr_.set(cr_6148.clone());;
        self.g_s_5823.r().d[34].set((m_6147 as f64));;
        self.g_s_5823.r().d[35].set(F_6140);;
        self.g_s_5823.r().d[36].set(K_6141);;
    }

    fn f_crash_877(&self) {
        let l_g_LACE_5803 = self.g_LACE_5803.sl();
        let mut T_6200: f64 = f64::NAN;
        let mut A_6201: f64 = f64::NAN;
        let mut i_6202: i64 = 0;
        let mut u_6203: f64 = f64::NAN;
        let mut x_6204: f64 = f64::NAN;
        let mut y_6205: i64 = 0;
        let mut h_6206: f64 = f64::NAN;
        let mut wd2_6207: f64 = f64::NAN;
        let mut lean_6208: f64 = f64::NAN;
        let mut xx_6209: f64 = f64::NAN;
        let mut x0_6210: i64 = 0;
        let mut x1_6211: i64 = 0;
        let mut H0_6212: f64 = f64::NAN;
        let mut e_6213: f64 = f64::NAN;
        let mut X_6214: i64 = 0;
        let mut H0_2_8855: i64 = 0;
        let mut h_3_8858: f64 = f64::NAN;
        let mut x_3_8862: i64 = 0;
        let mut y_3_8864: i64 = 0;
        let mut e_3_8866: f64 = f64::NAN;
        T_6200 = self.g_s_5823.r().d[25].get();
        A_6201 = self.g_s_5823.r().d[26].get();
        if ((T_6200 > 3.6) || (A_6201 < 0.12)) {
            return;
        }
        i_6202 = 0;;
        'l1: while (i_6202 < 17) {
            'c1: {
                u_6203 = (((T_6200 - ((0.max((i_6202 - 3)) as f64) * 0.085)) - (self.f_hs_831_0(((i_6202 as f64) * 2.7)) * 0.3)) / (1.4 + (0.9 * self.f_hs_831_0(((i_6202 as f64) * 5.1)))));;
                if ((u_6203 <= 0.0) || (u_6203 >= 1.0)) {
                    break 'c1;
                }
                H0_6212 = ((A_6201 * (19.0 + (16.0 * self.f_hs_831_0(((i_6202 as f64) * 3.3))))) * (if (i_6202 < 10) { 1.0 } else { (1.0 - (((i_6202 - 9) as f64) * 0.08)) }));;
                h_6206 = (((H0_6212 * 4.0) * u_6203) * (1.0 - u_6203));;
                wd2_6207 = ((4.6 + (4.2 * self.f_hs_831_0((((i_6202 as f64) * 3.3) + (0.2 * ((i_6202 % 3) as f64)))))) * (0.7 + (0.5 * u_6203)));;
                lean_6208 = ((((-0.3) + ((i_6202 as f64) * 0.022)) + ((self.f_hs_831_1((i_6202 * 7)) - 0.5) * 0.24)) + (0.3 * self.g_E_5826.d[8].get()));;
                x_6204 = (((self.g_hx_5845.get() - 5.0) + ((i_6202 as f64) * 4.3)) - (T_6200 * 2.4));;
                y_6205 = 0;;
                'l2: while ((y_6205 as f64) < h_6206) {
                    'c2: {
                        e_6213 = (0.5 + ((wd2_6207 * m::pow((1.0 - ((y_6205 as f64) / h_6206)), 0.7)) * (0.72 + (0.56 * self.f_hs_831_0((((i64f(m::floor(((y_6205 as f64) / 2.0))) as f64) * 3.1) + (i_6202 as f64)))))));;
                        xx_6209 = ((x_6204 + (lean_6208 * (y_6205 as f64))) + ((self.f_hs_831_1((i64f(m::floor(((y_6205 as f64) / 3.0))) + (i_6202 * 9))) - 0.5) * 1.6));;
                        x0_6210 = i64f(m::round((xx_6209 - e_6213)));;
                        x1_6211 = i64f(m::round((xx_6209 + e_6213)));;
                        H0_2_8855 = (57 - y_6205);;
                        if ((H0_2_8855 < 0) || (H0_2_8855 > 63)) {
                            break 'c2;
                        }
                        X_6214 = 0.max(x0_6210);
                        'l3: while ((X_6214 <= x1_6211) && (X_6214 < 128)) {
                            self.g_R_5825.r().seti(((H0_2_8855 * 128) + X_6214), (if ((((y_6205 as f64) < (h_6206 * 0.7)) && (X_6214 > x0_6210)) && (l_g_LACE_5803.get((((i32i((i32i(y_6205) >> (2 & 31))) & i32i(15)) * 128) + (i32i(((X_6214 * 2) + (i_6202 * 5))) & i32i(127)))) > 0.55)) { 12 } else { 7 }));;
                            X_6214 = X_6214 + 1;
                        }
                    }
                    y_6205 = y_6205 + 1;
                }
            }
            i_6202 = i_6202 + 1;
        }
        e_3_8866 = (m::min(1.0, (T_6200 * 3.0)) * (1.0 - self.f_sm_830_0(T_6200, 1.8, 3.6)));;
        x_3_8862 = 0.max(i64f(m::round(((self.g_hx_5845.get() - 8.0) - (T_6200 * 3.0)))));;
        'l4: while (((x_3_8862 as f64) < ((self.g_hx_5845.get() + 62.0) - (T_6200 * 5.0))) && (x_3_8862 < 128)) {
            h_3_8858 = ((((2.0 + (5.5 * self.f_n1_851((((x_3_8862 as f64) / 3.4) + (T_6200 * 1.6)), 5))) + (3.0 * self.f_n1_851(((x_3_8862 as f64) / 1.7), 8))) * A_6201) * e_3_8866);;
            y_3_8864 = (-3);;
            'l5: while ((y_3_8864 as f64) < h_3_8858) {
                self.g_R_5825.r().seti((((57 - y_3_8864) * 128) + x_3_8862), (if (((y_3_8864 as f64) < (h_3_8858 * 0.5)) && (l_g_LACE_5803.get((((i32i(y_3_8864) & i32i(15)) * 128) + (i32i((x_3_8862 + i64f(m::floor((T_6200 * 9.0))))) & i32i(127)))) > 0.45)) { 12 } else { 7 }));;
                y_3_8864 = y_3_8864 + 1;
            }
            x_3_8862 = x_3_8862 + 1;
        }
    }

    fn f_d_879(&self, y0_6229: f64, k0_6230: f64, b_6220: f64) -> f64 {
        return (((b_6220 * k0_6230) * m::pow(((36.0 - y0_6229) / 14.0), 1.4)) * 2.6);
    }

    fn f_rock_878(&self) {
        let l_g_RK_5804 = self.g_RK_5804.sl();
        let mut x_6215: i64 = 0;
        let mut y_6216: i64 = 0;
        let mut i_6217: i64 = 0;
        let mut j_6218: i64 = 0;
        let mut m_6219: f64 = f64::NAN;
        let mut b_6220: f64 = f64::NAN;
        let mut o_6222: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k_6223: R<S28> = <R<S28>>::u();
        let mut X_6224: i64 = 0;
        let mut Y_6225: i64 = 0;
        let mut top_6226: f64 = f64::NAN;
        let mut v_6227: i64 = 0;
        let mut sn_6228: f64 = f64::NAN;
        let mut y_2_8871: f64 = f64::NAN;
        let mut y_3_8872: i64 = 0;
        let mut y_4_8873: i64 = 0;
        let mut y_5_8874: i64 = 0;
        let mut y_6_8875: i64 = 0;
        let mut x_3_8877: i64 = 0;
        let mut x_4_8878: i64 = 0;
        let mut x_5_8879: i64 = 0;
        let mut x_6_8880: i64 = 0;
        let mut i_3_8882: i64 = 0;
        let mut m_3_8884: i64 = 0;
        let mut o_2_8885: [f64; 2] = <[f64; 2]>::u();
        let mut v_3_8891: i64 = 0;
        b_6220 = self.g_s_5823.r().d[32].get();
        y_6216 = 33;;
        'l1: while (y_6216 < 64) {
            x_6215 = 0;; i_6217 = (y_6216 * 128);;
            'l2: while (x_6215 < 44) {
                if (l_g_RK_5804.geti(i_6217) != 0) {
                    self.g_R_5825.r().seti(i_6217, l_g_RK_5804.geti(i_6217));;
                }
                x_6215 = x_6215 + 1; i_6217 = i_6217 + 1;
            }
            y_6216 = y_6216 + 1;
        }
        j_6218 = 0;;
        'l3: while (j_6218 < self.g_LAN_5810.len()) {
            x_3_8877 = 0;;
            'l4: while (x_3_8877 < 9) {
                if tr({ let a_ = self.st.to_num(self.st.char_at(self.g_LAN_5810.get(j_6218), (x_3_8877 as f64))); m_6219 = a_; a_ }) {
                    self.g_R_5825.r().set(((((23 + j_6218) * 128) + 3) + x_3_8877), (20.0 + m_6219));;
                }
                x_3_8877 = x_3_8877 + 1;
            }
            j_6218 = j_6218 + 1;
        }
        
        o_6222 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![19.0, 36.0]), Arr::<f64>::of(vec![17.4, 33.0]), Arr::<f64>::of(vec![(18.0 + self.f_d_879(31.0, 1.0, b_6220)), 30.6]), Arr::<f64>::of(vec![(21.0 + self.f_d_879(29.0, 1.0, b_6220)), 28.2]), Arr::<f64>::of(vec![(26.0 + self.f_d_879(27.0, 1.0, b_6220)), 26.6]), Arr::<f64>::of(vec![(32.0 + self.f_d_879(25.0, 1.0, b_6220)), 25.4]), Arr::<f64>::of(vec![(38.0 + self.f_d_879(24.0, 1.0, b_6220)), 23.6])]);;
        self.f_stk_842(&self.g_R_5825.get(), &self.f_crv_843(&o_6222, 3), 3.6, 1.4, 16);
        self.f_stk_842(&self.g_R_5825.get(), &self.f_crv_843(&(o_6222.slice(0.0, 5.0)).map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q0_6231: Arr<f64> = b0_;         return Arr::<f64>::of(vec![(q0_6231.get(0) + 0.7), (q0_6231.get(1) - 0.5)]);
 }), 3), 1.4, 0.8, 17);
        self.f_stk_842(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(20.5 + self.f_d_879(29.0, 1.0, b_6220)), 28.4]), Arr::<f64>::of(vec![(24.0 + self.f_d_879(25.0, 1.0, b_6220)), 25.0])]), 1.6, 1.2, 16);
        self.f_stk_842(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(28.0 + self.f_d_879(26.0, 1.0, b_6220)), 26.4]), Arr::<f64>::of(vec![(33.0 + self.f_d_879(28.0, 1.0, b_6220)), 27.6])]), 1.4, 1.2, 16);
        self.f_stk_842(&self.g_R_5825.get(), &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(27.0 + self.f_d_879(26.0, 1.0, b_6220)), 26.0]), Arr::<f64>::of(vec![(33.0 + self.f_d_879(21.0, 1.0, b_6220)), 21.0])]), 1.6, 1.2, 16);
        i_3_8882 = 0;;
        'l5: while (i_3_8882 < self.g_PADS_5813.len()) {
            k_6223 = self.g_PADS_5813.get(i_3_8882);;
            X_6224 = i64f(m::round(((k_6223.x_.get() + self.f_d_879(k_6223.y_.get(), k_6223.k_.get(), b_6220)) + (if (self.g_s_5823.r().d[32].get() > 0.3) { ((0.5 * m::sin(((self.g_t_5827.get() * 3.0) + ((i_3_8882 as f64) * 1.7)))) * self.g_s_5823.r().d[32].get()) } else { 0.0 }))));;
            Y_6225 = i64f(m::round((k_6223.y_.get() + (((m::max(0.0, b_6220) * 0.9) * (k_6223.k_.get() - 0.6)) * 2.0))));;
            x_4_8878 = 0;;
            'l6: while ((x_4_8878 as f64) < k_6223.w_.get()) {
                o_2_8885 = k_6223.o_.r().get(x_4_8878);;
                if ((X_6224 + x_4_8878) >= 128) {
                    break 'l6;
                }
                y_2_8871 = (-(o_2_8885[1]));;
                'l7: while (y_2_8871 < o_2_8885[0]) {
                    self.g_R_5825.r().setif((((((Y_6225 as f64) - y_2_8871) * 128.0) + (X_6224 as f64)) + (x_4_8878 as f64)), (if (y_2_8871 < 1.0) { 18 } else { (if ((y_2_8871 >= (o_2_8885[0] - 2.0)) && (((((x_4_8878 as f64) + y_2_8871) + (i_3_8882 as f64)) % 4.0) != 0.0)) { 20 } else { 19 }) }));;
                    y_2_8871 = y_2_8871 + 1.0;
                }
                sn_6228 = (self.g_s_5823.r().d[13].get() * self.g_s_5823.r().padsn_.r().get(i_3_8882));;
                if (sn_6228 > 0.05) {
                    v_6227 = i64f(m::round(((sn_6228 * (1.0 + (1.4 * self.f_n1_851(((x_4_8878 as f64) / 2.4), (i_3_8882 + 40))))) + 0.2)));;
                    if ((x_4_8878 < 1) || ((x_4_8878 as f64) > (k_6223.w_.get() - 2.0))) {
                        v_6227 = v_6227.min(1);;
                    }
                    y_3_8872 = 0;;
                    'l8: while (y_3_8872 < v_6227) {
                        self.g_R_5825.r().setif((((((((Y_6225 as f64) - o_2_8885[0]) + 1.0) - (y_3_8872 as f64)) * 128.0) + (X_6224 as f64)) + (x_4_8878 as f64)), 25);;
                        y_3_8872 = y_3_8872 + 1;
                    }
                } else {
                    if (self.g_s_5823.r().d[14].get() > 0.1) {
                        if (self.f_hs_831_0((((x_4_8878 as f64) * 3.3) + (i_3_8882 as f64))) < (self.g_s_5823.r().d[14].get() * 0.75)) {
                            self.g_R_5825.r().setif(((((((Y_6225 as f64) - o_2_8885[0]) + 1.0) * 128.0) + (X_6224 as f64)) + (x_4_8878 as f64)), 26);;
                        }
                        if (((x_4_8878 % 4) == 1) && (self.g_s_5823.r().d[14].get() > 0.4)) {
                            y_4_8873 = 1;;
                            'l9: while (y_4_8873 < (1 + i64f(m::round((self.g_s_5823.r().d[14].get() * (1.0 + (2.0 * self.f_hs_831_1((x_4_8878 + (i_3_8882 * 3)))))))))) {
                                self.g_R_5825.r().setif(((((((Y_6225 as f64) + o_2_8885[1]) + (y_4_8873 as f64)) * 128.0) + (X_6224 as f64)) + (x_4_8878 as f64)), 28);;
                                y_4_8873 = y_4_8873 + 1;
                            }
                        }
                    } else {
                        if ((self.g_s_5823.r().d[15].get() > 0.05) && (self.f_hs_831_0((((x_4_8878 as f64) * 5.7) + ((i_3_8882 * 3) as f64))) < (self.g_s_5823.r().d[15].get() * 0.45))) {
                            self.g_R_5825.r().setif(((((((Y_6225 as f64) - o_2_8885[0]) + 1.0) * 128.0) + (X_6224 as f64)) + (x_4_8878 as f64)), 25);;
                        }
                    }
                }
                x_4_8878 = x_4_8878 + 1;
            }
            self.g_s_5823.r().pX_.set({ let t0 = self.g_s_5823.r().pX_.get(); if t0.some() { t0 } else { Arr::<[f64; 2]>::of(vec![]) } });;
            self.g_s_5823.r().pX_.r().set(i_3_8882, [(X_6224 as f64), (Y_6225 as f64)]);;
            i_3_8882 = i_3_8882 + 1;
        }
        x_5_8879 = 0;;
        'l10: while (x_5_8879 < 41) {
            'c10: {
                top_6226 = self.g_TOP_5805.get(x_5_8879);;
                if (!tr(top_6226) || ((x_5_8879 > (3 + 1)) && (x_5_8879 < (3 + 7)))) {
                    break 'c10;
                }
                if (self.g_s_5823.r().d[13].get() > 0.05) {
                    v_3_8891 = i64f(m::round(((self.g_s_5823.r().d[13].get() * (1.2 + (1.8 * self.f_n1_851(((x_5_8879 as f64) / 3.6), 60)))) * (if (x_5_8879 > 32) { 0.6 } else { 1.0 }))));;
                    y_5_8874 = 0;;
                    'l11: while (y_5_8874 < v_3_8891) {
                        self.g_R_5825.r().setif(((((top_6226 - 1.0) + (y_5_8874 as f64)) * 128.0) + (x_5_8879 as f64)), 25);;
                        y_5_8874 = y_5_8874 + 1;
                    }
                } else {
                    if ((self.g_s_5823.r().d[14].get() > 0.1) && (self.f_hs_831_0(((x_5_8879 as f64) * 1.9)) < (self.g_s_5823.r().d[14].get() * 0.9))) {
                        self.g_R_5825.r().setif(((top_6226 * 128.0) + (x_5_8879 as f64)), 26);;
                        if (((x_5_8879 % 3) == 0) && (x_5_8879 > 20)) {
                            y_6_8875 = 1;;
                            'l12: while ((y_6_8875 as f64) < (self.g_s_5823.r().d[14].get() * (2.0 + (4.0 * self.f_hs_831_1(x_5_8879))))) {
                                self.g_R_5825.r().setif((((top_6226 + (y_6_8875 as f64)) * 128.0) + (x_5_8879 as f64)), 28);;
                                y_6_8875 = y_6_8875 + 1;
                            }
                        }
                    } else {
                        if ((self.g_s_5823.r().d[15].get() > 0.05) && (self.f_hs_831_0(((x_5_8879 as f64) * 4.1)) < (self.g_s_5823.r().d[15].get() * 0.7))) {
                            self.g_R_5825.r().setif((((top_6226 - 1.0) * 128.0) + (x_5_8879 as f64)), 25);;
                            if (self.f_hs_831_1(x_5_8879) < 0.5) {
                                self.g_R_5825.r().setif(((top_6226 * 128.0) + (x_5_8879 as f64)), 25);;
                            }
                        }
                    }
                }
            }
            x_5_8879 = x_5_8879 + 1;
        }
        if ((self.g_s_5823.r().d[13].get() > 0.3) || (self.g_s_5823.r().d[14].get() > 0.3)) {
            x_6_8880 = 0;;
            'l13: while (x_6_8880 < 9) {
                m_3_8884 = (if (self.g_s_5823.r().d[13].get() > 0.3) { 25 } else { 26 });;
                if ((x_6_8880 > 0) && (x_6_8880 < 8)) {
                    self.g_R_5825.r().seti((((((23 + 2) - (if ((x_6_8880 > 2) && (x_6_8880 < 6)) { 1 } else { 0 })) * 128) + 3) + x_6_8880), m_3_8884);;
                }
                if (m_3_8884 == 25) {
                    if ((x_6_8880 < 1) || (x_6_8880 > 7)) {
                        self.g_R_5825.r().seti(((((23 + 3) * 128) + 3) + x_6_8880), m_3_8884);;
                    }
                    if (((self.g_s_5823.r().d[13].get() > 0.6) && (x_6_8880 > 2)) && (x_6_8880 < 6)) {
                        self.g_R_5825.r().seti((((23 * 128) + 3) + x_6_8880), m_3_8884);;
                    }
                    if (((self.g_s_5823.r().d[13].get() > 0.8) && (x_6_8880 > 0)) && (x_6_8880 < 8)) {
                        self.g_R_5825.r().seti(((((23 + 1) * 128) + 3) + x_6_8880), m_3_8884);;
                    }
                }
                if ((m_3_8884 == 26) && (((x_6_8880 == 0) || (x_6_8880 == 8)) || (x_6_8880 == 6))) {
                    self.g_R_5825.r().seti(((((23 + 4) * 128) + 3) + x_6_8880), 28);;
                    if (x_6_8880 != 0) {
                        self.g_R_5825.r().seti(((((23 + 5) * 128) + 3) + x_6_8880), 28);;
                    }
                }
                x_6_8880 = x_6_8880 + 1;
            }
        }
    }

    fn f_clamp_828_2(&self, v_5896: f64, a_5897: i64, b_5898: f64) -> f64 {
        return (if (v_5896 < (a_5897 as f64)) { (a_5897 as f64) } else { (if (v_5896 > b_5898) { b_5898 } else { v_5896 }) });
    }

    fn f_sm_830_4(&self, p_5902: f64, a_5903: f64, b_5904: i64) -> f64 {
        let mut t_5905: f64 = f64::NAN;
        t_5905 = self.f_clamp_828_0(((p_5902 - a_5903) / ((b_5904 as f64) - a_5903)), 0, 1);
        return ((t_5905 * t_5905) * (3.0 - (2.0 * t_5905)));
    }

    fn f_front_881(&self) {
        let l_g_LACE_5803 = self.g_LACE_5803.sl();
        let mut x_6232: i64 = 0;
        let mut y_6233: i64 = 0;
        let mut z_6234: i64 = 0;
        let mut T_6235: f64 = f64::NAN;
        let mut A_6236: f64 = f64::NAN;
        let mut i_6237: f64 = f64::NAN;
        let mut thr_6238: f64 = f64::NAN;
        let mut sx_6239: f64 = f64::NAN;
        let mut e_6240: f64 = f64::NAN;
        let mut l_6241: f64 = f64::NAN;
        let mut h_6243: f64 = f64::NAN;
        let mut lo_6244: f64 = f64::NAN;
        let mut hi_6245: f64 = f64::NAN;
        let mut base_6246: f64 = f64::NAN;
        let mut x_2_8893: i64 = 0;
        let mut x_3_8894: i64 = 0;
        let mut z_3_8896: i64 = 0;
        let mut z_4_8897: i64 = 0;
        let mut y_3_8899: i64 = 0;
        let mut y_4_8900: i64 = 0;
        T_6235 = self.g_s_5823.r().d[25].get();
        A_6236 = (self.f_clamp_828_2((self.g_s_5823.r().d[26].get() * 1.15), 0, 1.2) * (1.0 - (0.5 * self.g_E_5826.d[2].get())));
        base_6246 = ((((0.18 * (1.0 - self.g_E_5826.d[2].get())) + (0.3 * self.g_g_5830.r().get(11))) + (0.18 * self.g_g_5830.r().get(2))) + (0.2 * self.g_g_5830.r().get(6)));
        x_6232 = 0;;
        'l1: while (x_6232 < 128) {
            z_6234 = 0.max(i64f(m::round(self.g_s_5823.r().ns_.r().get((x_6232 + 6)))));; y_6233 = z_6234;;
            'l2: while (y_6233 < 64) {
                self.g_R_5825.r().seti(((y_6233 * 128) + x_6232), 8);;
                y_6233 = y_6233 + 1;
            }
            x_6232 = x_6232 + 1;
        }
        if ((T_6235 < 3.4) && (self.g_s_5823.r().d[26].get() > 0.2)) {
            x_2_8893 = 36.max(i64f(m::round(((self.g_hx_5845.get() - 8.0) - (T_6235 * 3.0)))));;
            'l3: while (((x_2_8893 as f64) < ((self.g_hx_5845.get() + 60.0) - (T_6235 * 5.0))) && (x_2_8893 < 128)) {
                z_3_8896 = i64f(m::round(((self.g_s_5823.r().ns_.r().get((x_2_8893 + 6)) + (((1.4 * self.f_n1_851((((x_2_8893 as f64) / 2.3) + T_6235), 9)) * m::min(1.0, (T_6235 * 3.0))) * (1.0 - self.f_sm_830_1(T_6235, 2, 3.4)))) + 0.2)));;
                y_3_8899 = i64f(m::round(self.g_s_5823.r().ns_.r().get((x_2_8893 + 6))));;
                'l4: while (y_3_8899 < z_3_8896) {
                    self.g_R_5825.r().seti(((y_3_8899 * 128) + x_2_8893), 9);;
                    y_3_8899 = y_3_8899 + 1;
                }
                x_2_8893 = x_2_8893 + 1;
            }
        }
        e_6240 = (self.f_sm_830_0(T_6235, 0.35, 1.3) * (1.0 - self.f_sm_830_0(T_6235, 3.2, 8.5)));;
        sx_6239 = ((26.0 * self.f_sm_830_0(T_6235, 0.2, 2.6)) - (34.0 * self.f_sm_830_0(T_6235, 2.9, 8.5)));;
        lo_6244 = (((self.g_hx_5845.get() - 6.0) - (44.0 * self.f_sm_830_0(T_6235, 0.3, 2.2))) + (26.0 * self.f_sm_830_4(T_6235, 3.4, 8)));;
        hi_6245 = ((self.g_hx_5845.get() + 58.0) + (8.0 * self.f_sm_830_2(T_6235, 1, 3)));;
        x_3_8894 = 0;;
        'l5: while (x_3_8894 < 128) {
            z_4_8897 = 0.max(i64f(m::round(self.g_s_5823.r().ns_.r().get((x_3_8894 + 6)))));;
            i_6237 = (0.62 + (0.38 * self.f_sm_830_3(x_3_8894, 34, 74)));;
            h_6243 = (self.f_clamp_828_0((((x_3_8894 as f64) - lo_6244) / 8.0), 0, 1) * self.f_clamp_828_0(((hi_6245 - (x_3_8894 as f64)) / 14.0), 0, 1));;
            y_4_8900 = z_4_8897;;
            'l6: while (y_4_8900 < 64) {
                l_6241 = l_g_LACE_5803.get((((i32i((y_4_8900 - z_4_8897)) & i32i(15)) * 128) + (i32i(i64f(m::floor(((((x_3_8894 as f64) + sx_6239) + (((y_4_8900 - z_4_8897) as f64) * 0.7)) + 1280.0)))) & i32i(127))));;
                thr_6238 = (1.04 - (m::max((((e_6240 * h_6243) * A_6236) * 0.95), (base_6246 * 0.55)) * i_6237));;
                if (((y_4_8900 - z_4_8897) < 2) && (x_3_8894 < 46)) {
                    thr_6238 = (thr_6238 - (0.25 * (1.0 - self.g_E_5826.d[2].get())));;
                }
                if (l_6241 > thr_6238) {
                    { let t0 = self.g_R_5825.get(); let t1 = ((y_4_8900 * 128) + x_3_8894); let t2 = (if (l_6241 > ((thr_6238 + 0.24) + (0.5 * (1.0 - self.f_sm_830_2(((x_3_8894 as f64) + (((y_4_8900 - 54) as f64) * (-1.5))), 26, 62))))) { 9 } else { 10 }); t0.seti(t1, t2); };
                }
                y_4_8900 = y_4_8900 + 1;
            }
            x_3_8894 = x_3_8894 + 1;
        }
    }

    fn f_leap_882(&self) {
        let l_g_LACE_5803 = self.g_LACE_5803.sl();
        let mut T_6247: f64 = f64::NAN;
        let mut A_6248: f64 = f64::NAN;
        let mut i_6249: i64 = 0;
        let mut u_6250: f64 = f64::NAN;
        let mut h_6251: f64 = f64::NAN;
        let mut x_6252: f64 = f64::NAN;
        let mut y_6253: i64 = 0;
        let mut e_6254: f64 = f64::NAN;
        let mut xx_6255: f64 = f64::NAN;
        let mut x0_6256: i64 = 0;
        let mut x1_6257: i64 = 0;
        let mut X_6258: i64 = 0;
        let mut Y_6259: i64 = 0;
        let mut lean_6260: f64 = f64::NAN;
        let mut w2_6261: f64 = f64::NAN;
        T_6247 = self.g_s_5823.r().d[28].get();
        A_6248 = self.g_s_5823.r().d[29].get();
        if ((T_6247 > 2.6) || (A_6248 < 0.15)) {
            return;
        }
        i_6249 = 0;;
        'l1: while (i_6249 < 9) {
            'c1: {
                u_6250 = ((T_6247 - (self.f_hs_831_0(((i_6249 as f64) * 4.7)) * 0.3)) / (1.1 + (0.7 * self.f_hs_831_0(((i_6249 as f64) * 2.9)))));;
                if ((u_6250 <= 0.0) || (u_6250 >= 1.0)) {
                    break 'c1;
                }
                h_6251 = ((((A_6248 * (14.0 + (21.0 * self.f_hs_831_0(((i_6249 as f64) * 6.1))))) * 4.0) * u_6250) * (1.0 - u_6250));;
                w2_6261 = ((2.6 + (3.0 * self.f_hs_831_0(((i_6249 as f64) * 8.3)))) * (0.75 + (0.5 * u_6250)));;
                lean_6260 = (((-0.2) + (((i_6249 - 4) as f64) * 0.085)) + (0.45 * self.g_E_5826.d[8].get()));;
                x_6252 = ((34.0 + ((i_6249 as f64) * 2.1)) - (2.0 * u_6250));;
                y_6253 = 0;;
                'l2: while ((y_6253 as f64) < h_6251) {
                    'c2: {
                        e_6254 = ((w2_6261 * m::pow((1.0 - ((y_6253 as f64) / h_6251)), 0.7)) * (0.7 + (0.6 * self.f_hs_831_0((((i64f(m::floor(((y_6253 as f64) / 2.0))) as f64) * 2.3) + ((i_6249 * 5) as f64))))));;
                        xx_6255 = ((x_6252 + (lean_6260 * (y_6253 as f64))) + ((self.f_hs_831_1((i64f(m::floor(((y_6253 as f64) / 3.0))) + (i_6249 * 4))) - 0.5) * 1.5));;
                        x0_6256 = i64f(m::round((xx_6255 - e_6254)));;
                        x1_6257 = i64f(m::round((xx_6255 + e_6254)));;
                        Y_6259 = (56 - y_6253);;
                        if ((Y_6259 < 0) || (Y_6259 > 63)) {
                            break 'c2;
                        }
                        X_6258 = 0.max(x0_6256);;
                        'l3: while (X_6258 <= x1_6257) {
                            self.g_R_5825.r().seti(((Y_6259 * 128) + X_6258), (if ((((y_6253 as f64) < (h_6251 * 0.7)) && (X_6258 > x0_6256)) && (l_g_LACE_5803.get((((i32i((i32i(y_6253) >> (2 & 31))) & i32i(15)) * 128) + (i32i(((X_6258 * 2) + (i_6249 * 7))) & i32i(127)))) > 0.55)) { 12 } else { 7 }));;
                            X_6258 = X_6258 + 1;
                        }
                    }
                    y_6253 = y_6253 + 1;
                }
            }
            i_6249 = i_6249 + 1;
        }
    }

    fn f_tone_890(&self, c_6353: &Arr<f64>, l_6354: f64, shc_6329: &Arr<f64>, lit_6332: &Arr<f64>, LL_6335: f64, fg_6326: &Arr<f64>) -> Arr<f64> {
        let mut c_2_8978: Arr<f64> = <Arr<f64>>::u();
        c_2_8978 = self.f_mx_832(&c_6353, &shc_6329, self.g_dark_5839.get());;
        if tr(l_6354) {
            c_2_8978 = self.f_mx_832(&c_2_8978, &lit_6332, (LL_6335 * l_6354));;
        }
        return (if (self.g_FOG_5847.get() > 0.01) { self.f_mx_832(&c_2_8978, &fg_6326, (self.g_FOG_5847.get() * 0.34)) } else { c_2_8978.clone() });
    }

    fn f_inks_889(&self) -> Arr<f64> {
        let mut y_6321: i64 = 0;
        let mut f_6322: f64 = f64::NAN;
        let mut fh_6323: f64 = f64::NAN;
        let mut u_6324: Arr<f64> = <Arr<f64>>::u();
        let mut far_6325: f64 = f64::NAN;
        let mut fg_6326: Arr<f64> = <Arr<f64>>::u();
        let mut i_6327: i64 = 0;
        let mut shc_6329: Arr<f64> = <Arr<f64>>::u();
        let mut lit_6332: Arr<f64> = <Arr<f64>>::u();
        let mut fuj_6333: Arr<f64> = <Arr<f64>>::u();
        let mut snw_6334: Arr<f64> = <Arr<f64>>::u();
        let mut LL_6335: f64 = f64::NAN;
        let mut sno_6336: Arr<f64> = <Arr<f64>>::u();
        let mut ic_6337: Arr<f64> = <Arr<f64>>::u();
        let mut S3_6339: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W4_6340: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W5_6341: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W6_6342: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut N8_6343: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rk_6344: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut tr_6345: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut pn_6346: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut st_6347: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut win_6348: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6349: Arr<f64> = <Arr<f64>>::u();
        let mut dsh_6350: Arr<f64> = <Arr<f64>>::u();
        let mut ridge_6351: Arr<f64> = <Arr<f64>>::u();
        let mut nh_6352: f64 = f64::NAN;
        far_6325 = self.f_by_866(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.1, 0.9, 0.25, 0.5, 0.08, 0.35, 0.12, 0.1, 0.25]));
        fg_6326 = self.f_mx_832(&self.g_P_5824.r().d[6].get(), &self.g_P_5824.r().d[7].get(), 0.5);
        shc_6329 = (if (self.g_wn_5836.get() > 0.3) { self.f_mx_832(&self.g_ik_5841.get(), &self.g_P_5824.r().d[9].get(), 0.35) } else { self.g_ik_5841.get() });
        lit_6332 = self.f_mx_832(&self.g_foam_5840.get(), &self.g_low_5842.get(), self.g_sunV_5837.get());
        fuj_6333 = self.f_mx_832(&self.g_P_5824.r().d[10].get(), &self.g_P_5824.r().d[6].get(), far_6325);
        snw_6334 = self.f_mx_832(&self.g_P_5824.r().d[11].get(), &self.g_P_5824.r().d[6].get(), (far_6325 * 0.85));
        LL_6335 = m::max((self.g_sunV_5837.get() * 0.75), (self.g_moonV_5838.get() * 0.5));
        sno_6336 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![252.0, 252.0, 255.0]), &self.g_P_5824.r().d[8].get(), 0.12), &self.g_P_5824.r().d[12].get(), self.f_clamp_828_1((self.g_dark_5839.get() * 0.7), 0.0, 1.0));
        ic_6337 = self.f_mx_832(&self.g_P_5824.r().d[12].get(), &Arr::<f64>::of(vec![216.0, 240.0, 248.0]), ((0.4 * self.g_wd_5834.get()) + (0.2 * self.g_wu_5835.get())));
        i_6327 = 0;;
        'l1: while (i_6327 < 29) {
            if !self.g_COL_5851.get(i_6327).some() {
                self.g_COL_5851.set(i_6327, Arr::<Arr<f64>>::of(vec![]));;
            }
            i_6327 = i_6327 + 1;
        }
        S3_6339 = self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(47.0), _1_: JC::new(self.g_P_5824.r().d[13].get()) }), R::new(S20 { _0_: Cell::new(58.0), _1_: JC::new(self.f_mx_832(&self.g_P_5824.r().d[13].get(), &self.g_P_5824.r().d[14].get(), 0.7)) })]));
        W4_6340 = self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(6.0), _1_: JC::new(self.f_mx_832(&self.g_P_5824.r().d[9].get(), &self.g_P_5824.r().d[15].get(), 0.35)) }), R::new(S20 { _0_: Cell::new(30.0), _1_: JC::new(self.g_P_5824.r().d[9].get()) }), R::new(S20 { _0_: Cell::new(60.0), _1_: JC::new(self.f_mx_832(&self.g_P_5824.r().d[9].get(), &self.g_P_5824.r().d[16].get(), 0.4)) })]));
        W5_6341 = self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(8.0), _1_: JC::new(self.g_P_5824.r().d[8].get()) }), R::new(S20 { _0_: Cell::new(60.0), _1_: JC::new(self.f_mx_832(&self.g_P_5824.r().d[8].get(), &self.g_P_5824.r().d[15].get(), 0.5)) })]));
        W6_6342 = self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(8.0), _1_: JC::new(self.g_P_5824.r().d[15].get()) }), R::new(S20 { _0_: Cell::new(60.0), _1_: JC::new(self.f_mx_832(&self.g_P_5824.r().d[15].get(), &self.g_P_5824.r().d[9].get(), 0.3)) })]));
        N8_6343 = self.f_rows_844(&Arr::<R<S20>>::of(vec![R::new(S20 { _0_: Cell::new(50.0), _1_: JC::new(self.g_P_5824.r().d[14].get()) }), R::new(S20 { _0_: Cell::new(63.0), _1_: JC::new(self.g_P_5824.r().d[16].get()) })]));
        rk_6344 = Arr::<Arr<f64>>::of(vec![self.f_tone_890(&self.g_RKC_5816.get(0), 0.0, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_RKC_5816.get(1), 0.12, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_RKC_5816.get(2), 0.5, &shc_6329, &lit_6332, LL_6335, &fg_6326)]);
        tr_6345 = Arr::<Arr<f64>>::of(vec![self.f_tone_890(&self.g_TRC_5818.get(0), f64::NAN, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_TRC_5818.get(1), 0.6, &shc_6329, &lit_6332, LL_6335, &fg_6326)]);
        pn_6346 = Arr::<Arr<f64>>::of(vec![self.f_tone_890(&self.g_PNC_5817.get(0), f64::NAN, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_PNC_5817.get(1), 0.08, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_PNC_5817.get(2), 0.42, &shc_6329, &lit_6332, LL_6335, &fg_6326)]);
        st_6347 = Arr::<Arr<f64>>::of(vec![self.f_tone_890(&self.g_STC_5819.get(0), f64::NAN, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_STC_5819.get(1), 0.1, &shc_6329, &lit_6332, LL_6335, &fg_6326), self.f_tone_890(&self.g_STC_5819.get(2), 0.45, &shc_6329, &lit_6332, LL_6335, &fg_6326)]);
        win_6348 = self.f_mx_832(&self.f_tone_890(&Arr::<f64>::of(vec![200.0, 190.0, 190.0]), f64::NAN, &shc_6329, &lit_6332, LL_6335, &fg_6326), &Arr::<f64>::of(vec![255.0, 224.0, 130.0]), self.g_s_5823.r().d[12].get());
        wt_6349 = self.f_mx_832(&rk_6344.get(1), &rk_6344.get(0), 0.45);
        dsh_6350 = self.f_mx_832(&self.g_P_5824.r().d[12].get(), &self.g_P_5824.r().d[15].get(), 0.22);
        ridge_6351 = self.f_mx_832(&self.g_P_5824.r().d[13].get(), &self.g_P_5824.r().d[9].get(), 0.4);
        y_6321 = 0;;
        'l2: while (y_6321 < 64) {
            fh_6323 = ((self.g_FOG_5847.get() * (0.95 - (0.8 * self.f_sm_830_3((41 - y_6321), 0, 20)))) * (if (y_6321 > 52) { (1.0 - (0.55 * self.f_sm_830_3(y_6321, 52, 62))) } else { 1.0 }));;
            f_6322 = (self.g_FOG_5847.get() * 0.55);;
            nh_6352 = ((self.g_s_5823.r().d[30].get() * 0.5) * self.f_sm_830_3(y_6321, 38, 52));;
            self.g_COL_5851.at(1).set(y_6321, fuj_6333.clone());;
            self.g_COL_5851.at(2).set(y_6321, snw_6334.clone());;
            self.g_COL_5851.at(3).set(y_6321, S3_6339.get(y_6321));;
            u_6324 = self.f_mx_832(&W4_6340.get(y_6321), &self.g_ik_5841.get(), (self.g_FOG_5847.get() * 0.42));;
            { let t0 = self.g_COL_5851.get(4); let t1 = y_6321; let t2 = self.f_mx_832(&u_6324, &fg_6326, fh_6323); t0.set(t1, t2); };
            { let t3 = self.g_COL_5851.get(5); let t4 = y_6321; let t5 = self.f_mx_832(&self.f_mx_832(&W5_6341.get(y_6321), &self.g_P_5824.r().d[9].get(), (self.g_FOG_5847.get() * 0.5)), &fg_6326, fh_6323); t3.set(t4, t5); };
            { let t6 = self.g_COL_5851.get(6); let t7 = y_6321; let t8 = self.f_mx_832(&self.f_mx_832(&W6_6342.get(y_6321), &self.g_ik_5841.get(), (self.g_FOG_5847.get() * 0.3)), &fg_6326, fh_6323); t6.set(t7, t8); };
            { let t9 = self.g_COL_5851.get(7); let t10 = y_6321; let t11 = self.f_mx_832(&self.g_foam_5840.get(), &fg_6326, (fh_6323 * 0.75)); t9.set(t10, t11); };
            { let t12 = self.g_COL_5851.get(8); let t13 = y_6321; let t14 = self.f_mx_832(&N8_6343.get(y_6321), &fg_6326, (self.g_FOG_5847.get() * 0.3)); t12.set(t13, t14); };
            self.g_COL_5851.at(9).set(y_6321, self.g_foam_5840.get());;
            { let t15 = self.g_COL_5851.get(10); let t16 = y_6321; let t17 = self.f_mx_832(&N8_6343.get(y_6321), &self.g_P_5824.r().d[12].get(), (if (y_6321 > 56) { 0.42 } else { 0.62 })); t15.set(t16, t17); };
            { let t18 = self.g_COL_5851.get(12); let t19 = y_6321; let t20 = self.f_mx_832(&dsh_6350, &fg_6326, (fh_6323 * 0.75)); t18.set(t19, t20); };
            { let t21 = self.g_COL_5851.get(13); let t22 = y_6321; let t23 = self.f_mx_832(&rk_6344.get(0), &wt_6349, nh_6352); t21.set(t22, t23); };
            { let t24 = self.g_COL_5851.get(14); let t25 = y_6321; let t26 = self.f_mx_832(&rk_6344.get(1), &wt_6349, nh_6352); t24.set(t25, t26); };
            { let t27 = self.g_COL_5851.get(15); let t28 = y_6321; let t29 = self.f_mx_832(&rk_6344.get(2), &wt_6349, (nh_6352 * 0.7)); t27.set(t28, t29); };
            self.g_COL_5851.at(16).set(y_6321, tr_6345.get(0));;
            self.g_COL_5851.at(17).set(y_6321, tr_6345.get(1));;
            self.g_COL_5851.at(18).set(y_6321, pn_6346.get(0));;
            self.g_COL_5851.at(19).set(y_6321, pn_6346.get(1));;
            self.g_COL_5851.at(20).set(y_6321, pn_6346.get(2));;
            self.g_COL_5851.at(21).set(y_6321, st_6347.get(0));;
            self.g_COL_5851.at(22).set(y_6321, st_6347.get(1));;
            self.g_COL_5851.at(23).set(y_6321, st_6347.get(2));;
            self.g_COL_5851.at(24).set(y_6321, win_6348.clone());;
            self.g_COL_5851.at(25).set(y_6321, sno_6336.clone());;
            { let t30 = self.g_COL_5851.get(26); let t31 = y_6321; let t32 = self.f_mx_832(&sno_6336, &self.g_P_5824.r().d[15].get(), 0.22); t30.set(t31, t32); };
            self.g_COL_5851.at(27).set(y_6321, ridge_6351.clone());;
            self.g_COL_5851.at(28).set(y_6321, ic_6337.clone());;
            y_6321 = y_6321 + 1;
        }
        return fg_6326.clone();
    }

    fn f_q_833_3(&self, x_5910: f64, y_5911: i64, c_5912: &Arr<f64>, a_5913: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = i64f(m::floor(x_5910));;
        y_2_8728 = y_5911;;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (a_5913.is_nan() || (a_5913 >= 1.0)) {
            l_g_fb_5.set(i_5914, c_5912.get(0));;
            l_g_fb_5.set((i_5914 + 1), c_5912.get(1));;
            l_g_fb_5.set((i_5914 + 2), c_5912.get(2));;
        } else {
            if (a_5913 > 0.0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912.get(0) - (l_g_fb_5.geti(i_5914) as f64)) * a_5913)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912.get(1) - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * a_5913)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912.get(2) - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * a_5913)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_roads_892(&self, gl_6377: f64, ml_6378: f64) {
        let mut y_6379: i64 = 0;
        let mut x_6380: i64 = 0;
        let mut u_6381: f64 = f64::NAN;
        let mut id_6382: i64 = 0;
        let mut i_6383: i64 = 0;
        let mut v_6384: f64 = f64::NAN;
        let mut k_6385: i64 = 0;
        let mut y_3_8990: i64 = 0;
        let mut y_4_8991: i64 = 0;
        let mut u_3_8993: f64 = f64::NAN;
        let mut u_4_8994: f64 = f64::NAN;
        let mut x_3_8996: i64 = 0;
        let mut x_4_8997: f64 = f64::NAN;
        let mut id_3_8999: i64 = 0;
        let mut id_4_9000: i64 = 0;
        if ((gl_6377 > 0.05) && (self.g_s_5823.r().sun_.r().get(1) < 56.0)) {
            y_6379 = 47;;
            'l1: while (y_6379 < 63) {
                u_6381 = ((7.0 - (((y_6379 - 47) as f64) * 0.05)) + (2.4 * m::sin((((y_6379 as f64) * 2.1) + (self.g_t_5827.get() * 1.1)))));;
                if ((y_6379 % 2) != 0) {
                    u_6381 = (u_6381 * 0.5);;
                }
                x_6380 = i64f(m::round(((73.0 - u_6381) + m::sin((((y_6379 as f64) * 1.7) + (self.g_t_5827.get() * 0.8))))));;
                'l2: while ((x_6380 as f64) < (73.0 + u_6381)) {
                    id_6382 = self.g_R_5825.r().geti(((y_6379 * 128) + x_6380));;
                    if ((id_6382 == 3) || (id_6382 == 8)) {
                        self.f_q_833_0(x_6380, y_6379, &self.g_low_5842.get(), (gl_6377 * (0.85 - (((y_6379 - 47) as f64) * 0.035))));
                    }
                    x_6380 = x_6380 + 1;
                }
                y_6379 = y_6379 + 1;
            }
        }
        if (ml_6378 > 0.05) {
            y_3_8990 = 48;;
            'l3: while (y_3_8990 < 63) {
                u_3_8993 = (5.0 + (2.0 * m::sin((((y_3_8990 as f64) * 1.9) + self.g_t_5827.get()))));;
                x_3_8996 = i64f(m::round(((63.0 - u_3_8993) + (m::sin(((y_3_8990 as f64) + (self.g_t_5827.get() * 0.7))) * 1.4))));;
                'l4: while ((x_3_8996 as f64) < (63.0 + u_3_8993)) {
                    id_3_8999 = self.g_R_5825.r().geti(((y_3_8990 * 128) + x_3_8996));;
                    if ((id_3_8999 == 3) || (id_3_8999 == 8)) {
                        self.f_q_833_0(x_3_8996, y_3_8990, &self.g_foam_5840.get(), (ml_6378 * 0.6));
                    }
                    x_3_8996 = x_3_8996 + 1;
                }
                y_3_8990 = (y_3_8990 + 2);;
            }
        }
        v_6384 = (0.5 - (0.2 * self.g_g_5830.r().get(4)));;
        i_6383 = 0;;
        'l5: while (i_6383 < 22) {
            'c5: {
                y_4_8991 = (if (i_6383 < 9) { (48 + (i_6383 % 5)) } else { (55 + (i_6383 % 9)) });;
                x_4_8997 = (self.f_wrap_870_0(((self.f_hs_831_0(((i_6383 as f64) * 3.7)) * 140.0) - (self.g_t_5827.get() * (if (i_6383 < 9) { 1.2 } else { 2.6 }))), 140) - 8.0);;
                u_4_8994 = ((((2.0 + (5.0 * self.f_hs_831_0(((i_6383 as f64) * 1.9)))) * (0.6 + (0.4 * m::sin(((self.g_t_5827.get() * 0.8) + ((i_6383 * 2) as f64)))))) * (if (i_6383 < 9) { 0.7 } else { 1.0 })) * (1.0 + self.g_g_5830.r().get(10)));;
                if (u_4_8994 < 1.0) {
                    break 'c5;
                }
                id_4_9000 = 0;;
                'l6: while ((id_4_9000 as f64) < u_4_8994) {
                    if ((((x_4_8997 + (id_4_9000 as f64)) >= 0.0) && ((x_4_8997 + (id_4_9000 as f64)) < 128.0)) && (y_4_8991 < 64)) {
                        k_6385 = self.g_R_5825.r().geti(((y_4_8991 * 128) + i64f(m::floor((x_4_8997 + (id_4_9000 as f64))))));
                        if (k_6385 == 3) {
                            self.f_q_833_3((x_4_8997 + (id_4_9000 as f64)), y_4_8991, &self.g_P_5824.r().d[14].get(), (v_6384 * 0.7));
                        } else {
                            if (k_6385 == 8) {
                                self.f_q_833_3((x_4_8997 + (id_4_9000 as f64)), y_4_8991, &self.g_P_5824.r().d[15].get(), (v_6384 * (if (x_4_8997 < 51.0) { 0.5 } else { 0.9 })));
                            }
                        }
                    }
                    id_4_9000 = id_4_9000 + 1;
                }
            }
            i_6383 = i_6383 + 1;
        }
    }

    fn f_mirror_893(&self, a_6386: f64) {
        let mut y_6387: i64 = 0;
        let mut x_6388: i64 = 0;
        let mut u_6389: f64 = f64::NAN;
        let mut c_6390: Arr<f64> = <Arr<f64>>::u();
        let mut id_6391: i64 = 0;
        c_6390 = self.f_mx_832(&self.f_mx_832(&self.g_foam_5840.get(), &self.g_P_5824.r().d[5].get(), 0.25), &Arr::<f64>::of(vec![255.0, 246.0, 214.0]), (self.g_s_5823.r().d[17].get() * 0.7));
        y_6387 = 48;;
        'l1: while (y_6387 < 63) {
            'c1: {
                u_6389 = ((17.0 - (((y_6387 - 54).abs() as f64) * 0.7)) + (3.0 * m::sin((((y_6387 as f64) * 1.9) + (self.g_t_5827.get() * 0.7)))));;
                if ((y_6387 % 3) == 2) {
                    break 'c1;
                }
                x_6388 = i64f(m::round(((76.0 - u_6389) + (2.0 * m::sin((((y_6387 as f64) * 2.7) + (self.g_t_5827.get() * 0.5)))))));;
                'l2: while ((x_6388 as f64) < (76.0 + (u_6389 * 0.8))) {
                    id_6391 = self.g_R_5825.r().geti(((y_6387 * 128) + x_6388));;
                    if ((id_6391 == 3) || (id_6391 == 8)) {
                        self.f_q_833_0(x_6388, y_6387, &c_6390, ((a_6386 * (0.22 + (0.5 * self.g_s_5823.r().d[17].get()))) * (if ((y_6387 % 3) != 0) { 1.0 } else { 0.6 })));
                    }
                    x_6388 = x_6388 + 1;
                }
            }
            y_6387 = y_6387 + 1;
        }
    }

    fn f_paint_891(&self) {
        let l_g_SUN_5800 = self.g_SUN_5800.sl();
        let l_g_MOON_5801 = self.g_MOON_5801.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6355: i64 = 0;
        let mut n_6356: i64 = 0;
        let mut x_6357: i64 = 0;
        let mut y_6358: i64 = 0;
        let mut id_6359: i64 = 0;
        let mut c_6360: Arr<f64> = <Arr<f64>>::u();
        let mut v_6361: f64 = f64::NAN;
        let mut ed_6362: bool = false;
        let mut kc_6363: Arr<f64> = <Arr<f64>>::u();
        let mut fg_6364: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6365: f64 = f64::NAN;
        let mut ml_6366: f64 = f64::NAN;
        let mut wm_6367: Arr<f64> = <Arr<f64>>::u();
        let mut gw_6368: f64 = f64::NAN;
        let mut key_6369: Arr<f64> = <Arr<f64>>::u();
        let mut rkey_6370: Arr<f64> = <Arr<f64>>::u();
        let mut day_6371: bool = false;
        let mut su_6372: f64 = f64::NAN;
        let mut mo_6373: f64 = f64::NAN;
        let mut fa_6374: f64 = f64::NAN;
        let mut fi_6375: Arr<f64> = <Arr<f64>>::u();
        let mut q0_6376: i64 = 0;
        let mut v_3_8987: f64 = f64::NAN;
        let mut v_4_8988: f64 = f64::NAN;
        i_6355 = 0;
        n_6356 = 0;
        fg_6364 = self.f_inks_889();
        gl_6365 = m::min(1.0, (self.g_sunV_5837.get() * 1.15));
        ml_6366 = self.g_moonV_5838.get();
        wm_6367 = self.f_mx_832(&self.g_low_5842.get(), &Arr::<f64>::of(vec![255.0, 150.0, 60.0]), 0.3);
        gw_6368 = ((self.g_wn_5836.get() * self.g_w_5829.r().get(3)) * 0.9);
        key_6369 = self.f_mx_832(&self.g_ik_5841.get(), &self.g_P_5824.r().d[9].get(), 0.25);
        rkey_6370 = self.f_mx_832(&self.f_mx_832(&self.g_ik_5841.get(), &self.g_P_5824.r().d[10].get(), 0.25), &fg_6364, (self.g_FOG_5847.get() * 0.4));
        day_6371 = (self.g_wd_5834.get() > 0.99);
        fa_6374 = self.g_s_5823.r().d[17].get();
        fi_6375 = self.f_mx_832(&self.g_ik_5841.get(), &fg_6364, (self.g_FOG_5847.get() * 0.6));
        y_6358 = 0;;
        'l1: while (y_6358 < 64) {
            x_6357 = 0;;
            'l2: while (x_6357 < 128) {
                'c2: {
                    id_6359 = self.g_R_5825.r().geti(i_6355);;
                    if !(id_6359 != 0) {
                        break 'c2;
                    }
                    c_6360 = self.g_COL_5851.at(id_6359).get(y_6358);;
                    ed_6362 = false;;
                    if ((((((id_6359 == 4) && (y_6358 < 48)) || (id_6359 == 7)) || (id_6359 == 13)) || (id_6359 == 14)) || (id_6359 == 15)) {
                        q0_6376 = (if (id_6359 > 12) { 13 } else { id_6359 });;
                        ed_6362 = (((((x_6357 > 0) && (self.g_R_5825.r().geti((i_6355 - 1)) < q0_6376)) || ((x_6357 < (128 - 1)) && (self.g_R_5825.r().geti((i_6355 + 1)) < q0_6376))) || ((y_6358 > 0) && (self.g_R_5825.r().geti((i_6355 - 128)) < q0_6376))) || ((y_6358 < (64 - 1)) && (self.g_R_5825.r().geti((i_6355 + 128)) < q0_6376)));;
                        if (((id_6359 > 12) && (y_6358 > 50)) && ed_6362) {
                            ed_6362 = (x_6357 > 30);;
                        }
                    }
                    if ((((ed_6362 && (id_6359 == 7)) && (x_6357 > 1)) && (x_6357 < (128 - 2))) && (if (self.g_R_5825.r().geti((i_6355 - 1)) < 7) { ((self.g_R_5825.r().geti((i_6355 + 1)) < 7) || (self.g_R_5825.r().geti((i_6355 + 2)) < 7)) } else { ((self.g_R_5825.r().geti((i_6355 + 1)) < 7) && (self.g_R_5825.r().geti((i_6355 - 2)) < 7)) })) {
                        ed_6362 = false;;
                    }
                    if (((((ed_6362 && (id_6359 == 7)) && (y_6358 > 1)) && (y_6358 < (64 - 2))) && (self.g_R_5825.r().geti((i_6355 - 128)) < 7)) && ((self.g_R_5825.r().geti((i_6355 + 128)) < 7) || (self.g_R_5825.r().geti((i_6355 + (2 * 128))) < 7))) {
                        ed_6362 = false;;
                    }
                    if ed_6362 {
                        kc_6363 = (if (id_6359 > 12) { rkey_6370.clone() } else { (if (id_6359 == 7) { key_6369.clone() } else { self.g_ik_5841.get() }) });;
                        if ((self.g_FOG_5847.get() > 0.02) && (id_6359 < 12)) {
                            kc_6363 = self.f_mx_832(&kc_6363, &c_6360, m::min(1.0, (self.g_FOG_5847.get() * (0.5 + (0.5 * self.f_sm_830_3(y_6358, 12, 30))))));;
                        }
                    }
                    if day_6371 {
                        if ed_6362 {
                            c_6360 = (if ((fa_6374 > 0.02) && (id_6359 < 12)) { self.f_mx_832(&kc_6363, &self.g_foam_5840.get(), ((fa_6374 * 0.8) * l_g_SUN_5800.get(i_6355))) } else { kc_6363.clone() });;
                        } else {
                            if (((fa_6374 > 0.02) && (id_6359 > 3)) && (id_6359 < 7)) {
                                c_6360 = self.f_mx_832(&c_6360, &self.g_foam_5840.get(), (((fa_6374 * 0.45) * l_g_SUN_5800.get(i_6355)) * (if (id_6359 == 5) { 1.0 } else { 0.4 })));;
                            }
                        }
                    } else {
                        su_6372 = l_g_SUN_5800.get(i_6355);;
                        mo_6373 = l_g_MOON_5801.get(i_6355);;
                        if ((((id_6359 == 7) || (id_6359 == 9)) || (id_6359 == 10)) || (id_6359 == 12)) {
                            if (id_6359 != 10) {
                                v_6361 = m::max(m::max(m::max(m::max((gl_6365 * (0.25 + (su_6372 * 1.1))), ((self.g_wu_5835.get() * (1.0 - gl_6365)) * 1.05)), (ml_6366 * (0.42 + (mo_6373 * 0.8)))), ((self.g_wn_5836.get() * (1.0 - ml_6366)) * 0.8)), self.g_wd_5834.get());;
                                if (id_6359 == 12) {
                                    v_6361 = (v_6361 * 0.9);;
                                }
                                if (v_6361 < 1.0) {
                                    c_6360 = self.f_mx_832(&self.g_P_5824.r().d[12].get(), &c_6360, v_6361);;
                                }
                            }
                            if ((gl_6365 * su_6372) > 0.1) {
                                c_6360 = self.f_mx_832(&c_6360, &wm_6367, ((gl_6365 * su_6372) * 0.35));;
                            }
                            if ed_6362 {
                                c_6360 = self.f_mx_832(&(if ((gl_6365 > 0.3) && (su_6372 > 0.3)) { self.f_mx_832(&kc_6363, &self.g_low_5842.get(), su_6372) } else { self.f_mx_832(&kc_6363, &c_6360, ((ml_6366 * mo_6373) * 0.4)) }), &self.g_P_5824.r().d[15].get(), (0.35 * self.g_wu_5835.get()));;
                            }
                        } else {
                            if (((id_6359 > 3) && (id_6359 < 7)) || (id_6359 == 27)) {
                                v_3_8987 = ((gl_6365 * su_6372) * (if (id_6359 == 5) { 1.15 } else { (if (id_6359 == 6) { 0.8 } else { 0.5 }) }));;
                                if (v_3_8987 > 0.01) {
                                    c_6360 = self.f_mx_832(&c_6360, &wm_6367, m::min(0.92, v_3_8987));;
                                }
                                v_4_8988 = (((ml_6366 * mo_6373) * (if (id_6359 == 5) { 0.6 } else { (if (id_6359 == 6) { 0.35 } else { 0.12 }) })) + ((fa_6374 * su_6372) * (if (id_6359 == 5) { 0.6 } else { 0.25 })));;
                                if (v_4_8988 > 0.01) {
                                    c_6360 = self.f_mx_832(&c_6360, &self.g_foam_5840.get(), v_4_8988);;
                                }
                                if ed_6362 {
                                    c_6360 = self.f_mx_832(&kc_6363, &(if (gl_6365 > 0.1) { self.g_low_5842.get() } else { self.g_foam_5840.get() }), m::min(0.9, ((((gl_6365 * su_6372) * 1.2) + ((ml_6366 * mo_6373) * 0.5)) + (fa_6374 * su_6372))));;
                                }
                                if ((gw_6368 > 0.02) && (id_6359 == 5)) {
                                    c_6360 = self.f_mx_832(&c_6360, &self.g_low_5842.get(), ((gw_6368 * 0.35) * self.f_sm_830_3(y_6358, 50, 20)));;
                                }
                            } else {
                                if ed_6362 {
                                    c_6360 = kc_6363.clone();;
                                } else {
                                    if (((id_6359 < 3) && (ml_6366 > 0.02)) && (x_6357 > 50)) {
                                        c_6360 = self.f_mx_832(&c_6360, &self.g_foam_5840.get(), (ml_6366 * 0.2));;
                                    }
                                }
                            }
                        }
                    }
                    l_g_fb_5.set(n_6356, c_6360.get(0));;
                    l_g_fb_5.set((n_6356 + 1), c_6360.get(1));;
                    l_g_fb_5.set((n_6356 + 2), c_6360.get(2));;
                }
                x_6357 = x_6357 + 1; i_6355 = i_6355 + 1; n_6356 = (n_6356 + 3);;
            }
            y_6358 = y_6358 + 1;
        }
        self.f_roads_892(gl_6365, ml_6366);
        if (self.g_w_5829.r().get(10) > 0.03) {
            self.f_mirror_893(self.g_w_5829.r().get(10));
        }
    }

    fn f_land_894_0(&self, x_6392: i64, y_6393: f64, c_6394: &Arr<f64>, a_6395: f64) {
        let mut x_2_9005: i64 = 0;
        let mut y_2_9006: i64 = 0;
        x_2_9005 = x_6392;;
        y_2_9006 = i64f(m::floor(y_6393));;
        if (((((x_2_9005 >= 0) && (x_2_9005 < 128)) && (y_2_9006 >= 0)) && (y_2_9006 < 64)) && ((self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) < 4) || (self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) == 27))) {
            self.f_q_833_0(x_2_9005, y_2_9006, &c_6394, a_6395);
        }
    }

    fn f_land_894_1(&self, x_6392: f64, y_6393: i64, c_6394: [f64; 3], a_6395: f64) {
        let mut x_2_9005: i64 = 0;
        let mut y_2_9006: i64 = 0;
        x_2_9005 = i64f(m::floor(x_6392));;
        y_2_9006 = y_6393;;
        if (((((x_2_9005 >= 0) && (x_2_9005 < 128)) && (y_2_9006 >= 0)) && (y_2_9006 < 64)) && ((self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) < 4) || (self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) == 27))) {
            self.f_q_833_1(x_2_9005, y_2_9006, c_6394, a_6395);
        }
    }

    fn f_go_867_1(&self, key_6092: Sym, to_6093: f64, sp_6094: f64) -> f64 {
        { let t0 = self.g_s_5823.get(); let t1 = key_6092; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_1((to_6093 - self.g_s_5823.r().dg(key_6092)), ((-sp_6094) * self.g_dt_5828.get()), (sp_6094 * self.g_dt_5828.get()))); t0.ds(t1, t3);  };
        return self.g_s_5823.r().dg(key_6092);
    }

    fn f_land_894_2(&self, x_6392: i64, y_6393: i64, c_6394: &Arr<f64>, a_6395: f64) {
        let mut x_2_9005: i64 = 0;
        let mut y_2_9006: i64 = 0;
        x_2_9005 = x_6392;;
        y_2_9006 = y_6393;;
        if (((((x_2_9005 >= 0) && (x_2_9005 < 128)) && (y_2_9006 >= 0)) && (y_2_9006 < 64)) && ((self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) < 4) || (self.g_R_5825.r().geti(((y_2_9006 * 128) + x_2_9005)) == 27))) {
            self.f_q_833_0(x_2_9005, y_2_9006, &c_6394, a_6395);
        }
    }

    fn f_shore_895(&self) {
        let mut c_6396: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6397: Arr<f64> = <Arr<f64>>::u();
        let mut x_6398: i64 = 0;
        let mut y_6399: f64 = f64::NAN;
        let mut i_6400: i64 = 0;
        let mut a_6401: f64 = f64::NAN;
        let mut j_6402: i64 = 0;
        let mut jc_6403: Arr<f64> = <Arr<f64>>::u();
        let mut js_6404: Arr<f64> = <Arr<f64>>::u();
        let mut h_6405: i64 = 0;
        let mut x_2_9007: f64 = f64::NAN;
        let mut x_3_9008: i64 = 0;
        let mut y_3_9010: i64 = 0;
        let mut y_4_9011: i64 = 0;
        let mut a_2_9012: f64 = f64::NAN;
        let mut i_3_9014: i64 = 0;
        let mut j_3_9016: i64 = 0;
        c_6396 = self.f_mx_832(&self.f_mx_832(&self.g_P_5824.r().d[10].get(), &self.g_P_5824.r().d[0].get(), 0.4), &self.g_P_5824.r().d[6].get(), self.f_by_866(&Arr::<f64>::of(vec![0.05, 0.0, 0.05, 0.1, 0.9, 0.3, 0.55, 0.05, 0.25, 0.1, 0.0, 0.15])));
        sc_6397 = self.f_mx_832(&c_6396, &self.g_P_5824.r().d[11].get(), 0.85);
        x_6398 = 22;;
        'l1: while (x_6398 < 79) {
            y_6399 = (48.0 - self.g_SHORE_5802.get(x_6398));;
            'l2: while (y_6399 < 49.0) {
                self.f_land_894_0(x_6398, y_6399, &c_6396, f64::NAN);
                y_6399 = y_6399 + 1.0;
            }
            if ((self.g_s_5823.r().d[13].get() > 0.05) && (self.f_hs_831_0(((x_6398 as f64) * 1.7)) < (self.g_s_5823.r().d[13].get() * 1.2))) {
                self.f_land_894_0(x_6398, (48.0 - self.g_SHORE_5802.get(x_6398)), &sc_6397, f64::NAN);
            }
            x_6398 = x_6398 + 1;
        }
        { let t0 = self.g_s_5823.get(); let t1 = self.f_clamp_828_1((self.g_s_5823.r().d[12].get() + (self.g_dt_5828.get() * (if (tr(self.g_T3_5833.get()) || (((((self.g_g_5830.r().get(4) + self.g_g_5830.r().get(5)) + self.g_g_5830.r().get(6)) + self.g_g_5830.r().get(11)) + self.g_g_5830.r().get(8)) > 0.5)) { 0.14 } else { (-0.2) }))), 0.0, 1.0); t0.d[12].set(t1); };
        a_6401 = ((self.g_s_5823.r().d[12].get() * (self.g_wu_5835.get() + self.g_wn_5836.get())) * (1.0 - (0.75 * self.g_w_5829.r().get(4))));;
        if (a_6401 > 0.02) {
            i_6400 = 0;;
            'l3: while (i_6400 < 6) {
                x_2_9007 = vg(&([45.0, 49.0, 53.0, 61.0, 66.0, 75.0]), i_6400);;
                y_3_9010 = (if ((i_6400 % 2) != 0) { 46 } else { 47 });;
                self.f_land_894_1(x_2_9007, y_3_9010, [255.0, 208.0, 110.0], a_6401);
                self.f_land_894_1((x_2_9007 + 1.0), y_3_9010, [255.0, 208.0, 110.0], a_6401);
                self.f_land_894_1(x_2_9007, 49, [255.0, 170.0, 90.0], (a_6401 * 0.5));
                i_6400 = i_6400 + 1;
            }
        }
        { let t2 = self.g_s_5823.get(); let t3 = t2.d[20].get(); let t4 = (t3 + (self.g_dt_5828.get() * 0.16)); t2.d[20].set(t4);  };
        if (self.g_s_5823.r().d[20].get() > 134.0) {
            self.g_s_5823.r().d[20].set(60.0);;
        }
        if ((self.g_s_5823.r().d[37].get()).is_nan()) {
            self.g_s_5823.r().d[37].set((if ((self.g_pg_5832.get() == 11.0) || (self.g_pg_5832.get() == 2.0)) { 0.45 } else { 1.0 }));;
        }
        let _ = self.f_go_867_1(Sym(146), (if ((self.g_pg_5832.get() == 11.0) || (self.g_pg_5832.get() == 2.0)) { 0.45 } else { 1.0 }), 0.12);
        x_3_9008 = i64f(m::round(self.g_s_5823.r().d[20].get()));;
        a_2_9012 = self.f_by_866(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.1, 0.8, 0.35, 0.6, 0.05, 0.35, 0.15, 0.05, 0.3]));;
        jc_6403 = self.f_mx_832(&self.f_mx_832(&self.g_ik_5841.get(), &self.g_P_5824.r().d[10].get(), 0.3), &self.g_P_5824.r().d[7].get(), a_2_9012);;
        js_6404 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![250.0, 244.0, 228.0]), &self.g_ik_5841.get(), (self.g_dark_5839.get() * 0.7)), &self.g_P_5824.r().d[7].get(), a_2_9012);;
        h_6405 = (47 - (if (((self.g_g_5830.r().get(11) + self.g_g_5830.r().get(2)) > 0.5) && (m::sin((self.g_t_5827.get() * 1.1)) > 0.0)) { 1 } else { 0 }));;
        y_4_9011 = (h_6405 - 9);;
        'l4: while (y_4_9011 < h_6405) {
            self.f_land_894_2((x_3_9008 + 4), y_4_9011, &jc_6403, f64::NAN);
            y_4_9011 = y_4_9011 + 1;
        }
        i_3_9014 = 0;;
        'l5: while (i_3_9014 < i64f(m::round((7.0 * self.g_s_5823.r().d[37].get())))) {
            j_6402 = 0;;
            'l6: while (j_6402 < (if (i_3_9014 > 4) { 6 } else { 7 })) {
                self.f_land_894_2(((x_3_9008 + 1) + j_6402), ((h_6405 - 2) - i_3_9014), &(if (j_6402 > 4) { self.f_mx_832(&js_6404, &jc_6403, 0.3) } else { js_6404.clone() }), f64::NAN);
                j_6402 = j_6402 + 1;
            }
            i_3_9014 = i_3_9014 + 1;
        }
        j_3_9016 = 0;;
        'l7: while (j_3_9016 < 9) {
            self.f_land_894_2((x_3_9008 + j_3_9016), h_6405, &jc_6403, f64::NAN);
            if ((j_3_9016 != 0) && (j_3_9016 < 8)) {
                self.f_land_894_2((x_3_9008 + j_3_9016), (h_6405 + 1), &jc_6403, f64::NAN);
            }
            if ((j_3_9016 < 2) || (j_3_9016 > 7)) {
                self.f_land_894_2((x_3_9008 + j_3_9016), (h_6405 - 1), &jc_6403, f64::NAN);
            }
            j_3_9016 = j_3_9016 + 1;
        }
    }

    fn f_clamp_828_3(&self, v_5896: i64, a_5897: i64, b_5898: i64) -> i64 {
        return (if (v_5896 < a_5897) { a_5897 } else { (if (v_5896 > b_5898) { b_5898 } else { v_5896 }) });
    }

    fn f_sea_868_0(&self, x_6095: f64) -> f64 {
        return self.g_s_5823.r().ns_.r().get(self.f_clamp_828_3((i64f(m::round(x_6095)) + 6), 0, (128 + 11)));
    }

    fn f_wrap_870_1(&self, v_6098: i64, n_6099: i64) -> f64 {
        return ((((v_6098 as f64) % (n_6099 as f64)) + (n_6099 as f64)) % (n_6099 as f64));
    }

    fn f_q_833_4(&self, x_5910: f64, y_5911: f64, c_5912: &Arr<f64>, a_5913: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = i64f(m::floor(x_5910));;
        y_2_8728 = i64f(m::floor(y_5911));;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (a_5913.is_nan() || (a_5913 >= 1.0)) {
            l_g_fb_5.set(i_5914, c_5912.get(0));;
            l_g_fb_5.set((i_5914 + 1), c_5912.get(1));;
            l_g_fb_5.set((i_5914 + 2), c_5912.get(2));;
        } else {
            if (a_5913 > 0.0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912.get(0) - (l_g_fb_5.geti(i_5914) as f64)) * a_5913)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912.get(1) - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * a_5913)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912.get(2) - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * a_5913)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_runs_897(&self) {
        let mut i_6410: i64 = 0;
        let mut j_6411: i64 = 0;
        let mut L_6412: Arr<f64> = <Arr<f64>>::u();
        let mut a_6413: f64 = f64::NAN;
        let mut y_6414: f64 = f64::NAN;
        let mut x_6415: f64 = f64::NAN;
        let mut n_6416: f64 = f64::NAN;
        let mut ic_6417: f64 = f64::NAN;
        let mut y_2_9021: f64 = f64::NAN;
        n_6416 = self.g_s_5823.r().d[30].get();
        ic_6417 = self.g_s_5823.r().d[14].get();
        if (n_6416 < 0.04) {
            return;
        }
        i_6410 = 0;;
        'l1: while (i_6410 < self.g_RUN_5807.len()) {
            'c1: {
                L_6412 = self.g_RUN_5807.get(i_6410);;
                a_6413 = (self.f_clamp_828_0(((n_6416 * 1.6) - ((i_6410 as f64) * 0.09)), 0, 1) * (1.0 - (0.6 * ic_6417)));;
                if (a_6413 < 0.05) {
                    break 'c1;
                }
                y_6414 = L_6412.get(1);;
                'l2: while ((y_6414 < L_6412.get(2)) && (y_6414 < self.f_sea_868_0(L_6412.get(0)))) {
                    'c2: {
                        x_6415 = (L_6412.get(0) + ((if ((y_6414 - L_6412.get(1)) > 5.0) { 1 } else { 0 }) as f64));;
                        if ((self.g_R_5825.r().getif(((y_6414 * 128.0) + x_6415)) < 13) || (self.g_R_5825.r().getif(((y_6414 * 128.0) + x_6415)) > 15)) {
                            break 'c2;
                        }
                        j_6411 = i64f(m::floor(((y_6414 - (self.g_t_5827.get() * ((15 + (i_6410 * 2)) as f64))) + ((i_6410 * 5) as f64))));;
                        if (self.f_wrap_870_1(j_6411, 7) < (4.0 + (2.0 * self.g_r_5831.r().get(6)))) {
                            self.f_q_833_4(x_6415, y_6414, &self.g_foam_5840.get(), (a_6413 * 0.9));
                        }
                        if ((self.g_r_5831.r().get(6) > 0.3) && (self.f_wrap_870_1((j_6411 + 2), 6) < 4.0)) {
                            self.f_q_833_4((x_6415 - 1.0), y_6414, &self.f_mx_832(&self.g_foam_5840.get(), &self.g_P_5824.r().d[12].get(), 0.5), (a_6413 * self.g_r_5831.r().get(6)));
                        }
                    }
                    y_6414 = y_6414 + 1.0;
                }
                if (a_6413 > 0.5) {
                    y_2_9021 = self.f_sea_868_0(L_6412.get(0));;
                    self.f_q_833_4((L_6412.get(0) - 1.0), y_2_9021, &self.g_foam_5840.get(), (0.7 * a_6413));
                    self.f_q_833_4((L_6412.get(0) + 2.0), y_2_9021, &self.g_foam_5840.get(), (0.7 * a_6413));
                }
            }
            i_6410 = i_6410 + 1;
        }
    }

    fn f_onsea_900(&self, x_6423: f64, y_6424: f64) -> bool {
        let mut x_2_9028: i64 = 0;
        let mut y_2_9029: i64 = 0;
        x_2_9028 = i64f(m::round(x_6423));;
        y_2_9029 = i64f(m::round(y_6424));;
        return ((((((x_2_9028 >= 0) && (x_2_9028 < 128)) && (y_2_9029 >= 0)) && (y_2_9029 < 64)) && (self.g_R_5825.r().geti(((y_2_9029 * 128) + x_2_9028)) > 7)) && (self.g_R_5825.r().geti(((y_2_9029 * 128) + x_2_9028)) < 13));
    }

    fn f_face_898(&self, u_6418: f64, f_6419: f64) -> [f64; 2] {
        let mut a0_6420: Arr<f64> = <Arr<f64>>::u();
        a0_6420 = self.g_s_5823.r().inn_.r().get((self.g_s_5823.r().inn_.r().len() - 1).min(i64f(m::round((8.0 + (f_6419 * ((self.g_s_5823.r().inn_.r().len() - 9) as f64)))))));
        return [self.f_lerp_829(a0_6420.get(0), self.f_lerp_829(self.g_s_5823.r().cr_.r().get(0), 150.0, m::pow(f_6419, 0.8)), u_6418), self.f_lerp_829(a0_6420.get(1), self.f_lerp_829((self.g_s_5823.r().cr_.r().get(1) + 3.0), 70.0, f_6419), u_6418)];
    }

    fn f_onwave_899(&self, x_6421: f64, y_6422: f64) -> bool {
        let mut x_2_9025: i64 = 0;
        let mut x_3_9026: i64 = 0;
        let mut y_2_9027: i64 = 0;
        x_2_9025 = i64f(m::round(x_6421));;
        y_2_9027 = i64f(m::round(y_6422));;
        if ((((x_2_9025 < 0) || (x_2_9025 >= 128)) || (y_2_9027 < 0)) || (y_2_9027 >= 64)) {
            return false;
        }
        x_3_9026 = self.g_R_5825.r().geti(((y_2_9027 * 128) + x_2_9025));;
        return ((x_3_9026 > 3) && (x_3_9026 < 7));
    }

    fn f_afloat_901(&self) {
        let mut a_6425: f64 = f64::NAN;
        let mut c1_6426: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6427: Arr<f64> = <Arr<f64>>::u();
        let mut i_6428: i64 = 0;
        let mut j_6429: i64 = 0;
        let mut X_6430: f64 = f64::NAN;
        let mut y_6431: f64 = f64::NAN;
        let mut x_6432: f64 = f64::NAN;
        let mut m_6433: f64 = f64::NAN;
        let mut rr_6434: f64 = f64::NAN;
        let mut i_2_9032: i64 = 0;
        let mut i_4_9034: i64 = 0;
        let mut rr_3_9036: f64 = f64::NAN;
        let mut X_3_9038: [f64; 2] = <[f64; 2]>::u();
        let mut X_4_9039: [f64; 2] = <[f64; 2]>::u();
        let mut y_3_9041: f64 = f64::NAN;
        let mut j_3_9043: i64 = 0;
        let mut m_3_9045: i64 = 0;
        a_6425 = self.g_s_5823.r().d[14].get();
        if (a_6425 > 0.1) {
            c1_6426 = self.f_mx_832(&self.g_foam_5840.get(), &self.g_P_5824.r().d[15].get(), 0.16);;
            c2_6427 = self.f_mx_832(&self.g_foam_5840.get(), &self.g_P_5824.r().d[15].get(), 0.48);;
            i_6428 = 0;;
            'l1: while (i_6428 < 26) {
                'c1: {
                    rr_6434 = ((1.8 + (self.f_hs_831_1((i_6428 * 3)) * 2.4)) * self.f_sm_830_0(a_6425, (self.f_hs_831_1(i_6428) * 0.5), ((self.f_hs_831_1(i_6428) * 0.5) + 0.4)));;
                    if (rr_6434 < 0.7) {
                        break 'c1;
                    }
                    X_6430 = (self.f_wrap_870_0(((self.f_hs_831_1((i_6428 * 7)) * 150.0) - (self.g_t_5827.get() * 1.6)), 146) - 6.0);;
                    y_6431 = ((self.f_sea_868_0(X_6430) + 2.0) + (self.f_hs_831_1((i_6428 * 5)) * 7.0));;
                    j_6429 = (-1);;
                    'l2: while (j_6429 <= 1) {
                        m_6433 = ((-rr_6434) + (j_6429.abs() as f64));;
                        'l3: while (m_6433 <= (rr_6434 - (j_6429.abs() as f64))) {
                            if self.f_onsea_900((X_6430 + m_6433), (y_6431 + (j_6429 as f64))) {
                                self.f_q_833_0(i64f(m::round((X_6430 + m_6433))), i64f(m::round((y_6431 + (j_6429 as f64)))), &(if (j_6429 > 0) { c2_6427.clone() } else { c1_6426.clone() }), (if ((X_6430 < 51.0) && (y_6431 > 56.0)) { 0.6 } else { 0.95 }));
                            }
                            m_6433 = m_6433 + 1.0;
                        }
                        j_6429 = j_6429 + 1;
                    }
                }
                i_6428 = i_6428 + 1;
            }
            i_2_9032 = 0;;
            'l4: while (i_2_9032 < 20) {
                X_3_9038 = self.f_face_898(((((i_2_9032 as f64) * 0.618) + (self.g_s_5823.r().d[1].get() * 0.2)) % 1.0), (self.f_hs_831_1((i_2_9032 * 9)) * 0.9));;
                rr_3_9036 = ((1.4 + (self.f_hs_831_1((i_2_9032 * 3)) * 2.0)) * self.f_sm_830_0(a_6425, 0.1, 0.8));;
                j_3_9043 = 0;;
                'l5: while (j_3_9043 < 2) {
                    m_3_9045 = ((-(i64f(m::round(rr_3_9036)))) + j_3_9043);;
                    'l6: while ((m_3_9045 as f64) <= (rr_3_9036 - (j_3_9043 as f64))) {
                        if self.f_onwave_899((X_3_9038[0] + (m_3_9045 as f64)), (X_3_9038[1] + (j_3_9043 as f64))) {
                            self.f_q_833_0(i64f(m::round((X_3_9038[0] + (m_3_9045 as f64)))), i64f(m::round((X_3_9038[1] + (j_3_9043 as f64)))), &(if (j_3_9043 != 0) { c2_6427.clone() } else { c1_6426.clone() }), 0.95);
                        }
                        m_3_9045 = m_3_9045 + 1;
                    }
                    j_3_9043 = j_3_9043 + 1;
                }
                i_2_9032 = i_2_9032 + 1;
            }
        }
        if (self.g_s_5823.r().d[15].get() > 0.05) {
            i_4_9034 = 0;;
            'l7: while (i_4_9034 < 60) {
                'c7: {
                    if (self.f_hs_831_0(((i_4_9034 as f64) * 2.2)) > self.g_s_5823.r().d[15].get()) {
                        break 'c7;
                    }
                    if ((i_4_9034 % 2) != 0) {
                        x_6432 = (self.f_hs_831_1((i_4_9034 * 7)) * 128.0);;
                        y_3_9041 = ((self.f_sea_868_0(x_6432) + 1.5) + (self.f_hs_831_1((i_4_9034 * 5)) * 8.0));;
                        if self.f_onsea_900(x_6432, y_3_9041) {
                            self.f_bar_834_2(x_6432, y_3_9041, 2, 1, &self.g_foam_5840.get(), (if ((x_6432 < 51.0) && (y_3_9041 > 56.0)) { 0.5 } else { 0.95 }));
                        }
                    } else {
                        X_4_9039 = self.f_face_898(((((i_4_9034 as f64) * 0.618) + (self.g_s_5823.r().d[1].get() * 0.2)) % 1.0), self.f_hs_831_1((i_4_9034 * 9)));;
                        if self.f_onwave_899(X_4_9039[0], X_4_9039[1]) {
                            self.f_bar_834_2(X_4_9039[0], X_4_9039[1], 2, 1, &self.g_foam_5840.get(), f64::NAN);
                        }
                    }
                }
                i_4_9034 = i_4_9034 + 1;
            }
        }
    }

    fn f_glo_838_2(&self, cx_5947: f64, cy_5948: i64, r_5949: i64, c_5950: &Arr<f64>, a_5951: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5952: Ta<f32> = <Ta<f32>>::u();
        let mut n_5953: i64 = 0;
        let mut x_5954: i64 = 0;
        let mut y_5955: i64 = 0;
        let mut d_5956: f64 = f64::NAN;
        let mut i_5957: i64 = 0;
        let mut cx_2_8742: i64 = 0;
        let mut cy_2_8743: i64 = 0;
        let mut y_3_8745: i64 = 0;
        let mut x_3_8747: i64 = 0;
        let mut d_3_8749: f64 = f64::NAN;
        cx_2_8742 = i64f(m::round(cx_5947));;
        cy_2_8743 = cy_5948;;
        g_5952 = self.g_GM_5779.get((r_5949 as f64));
        n_5953 = ((2 * r_5949) + 1);
        if (a_5951 <= 0.01) {
            return;
        }
        if !g_5952.clone().some() {
            g_5952 = { let t0 = r_5949; let t1 = Ta::<f32>::new(((n_5953 * n_5953) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5955 = (-r_5949);;
            'l1: while (y_5955 <= r_5949) {
                x_5954 = (-r_5949);;
                'l2: while (x_5954 <= r_5949) {
                    d_5956 = m::max(0.0, (1.0 - (m::sqrt((((x_5954 * x_5954) + (y_5955 * y_5955)) as f64)) / (r_5949 as f64))));;
                    g_5952.set(((((y_5955 + r_5949) * n_5953) + x_5954) + r_5949), ((d_5956 * d_5956) * (1.6 - (0.6 * d_5956))));;
                    x_5954 = x_5954 + 1;
                }
                y_5955 = y_5955 + 1;
            }
        }
        y_3_8745 = 0.max((cy_2_8743 - r_5949));;
        'l3: while (y_3_8745 <= (64 - 1).min((cy_2_8743 + r_5949))) {
            x_3_8747 = 0.max((cx_2_8742 - r_5949));;
            'l4: while (x_3_8747 <= (128 - 1).min((cx_2_8742 + r_5949))) {
                'c4: {
                    d_3_8749 = (g_5952.get(((((((y_3_8745 - cy_2_8743) + r_5949) * n_5953) + x_3_8747) - cx_2_8742) + r_5949)) * a_5951);;
                    if !tr(d_3_8749) {
                        break 'c4;
                    }
                    i_5957 = (((y_3_8745 * 128) + x_3_8747) * 3);;
                    l_g_fb_5.set(i_5957, m::min(255.0, ((l_g_fb_5.geti(i_5957) as f64) + (c_5950.get(0) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 1), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 1)) as f64) + (c_5950.get(1) * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 2), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 2)) as f64) + (c_5950.get(2) * d_3_8749))));;
                }
                x_3_8747 = x_3_8747 + 1;
            }
            y_3_8745 = y_3_8745 + 1;
        }
    }

    fn f_glows_905(&self) {
        let mut a_6452: f64 = f64::NAN;
        let mut i_6453: i64 = 0;
        let mut u_6454: f64 = f64::NAN;
        let mut x_6455: f64 = f64::NAN;
        let mut y_6456: f64 = f64::NAN;
        a_6452 = (self.g_wn_5836.get() * self.g_w_5829.r().get(3));
        if (a_6452 < 0.03) {
            return;
        }
        i_6453 = 0;;
        'l1: while (i_6453 < 10) {
            u_6454 = (((self.g_t_5827.get() * 0.22) + self.f_hs_831_1(i_6453)) % 1.0);;
            x_6455 = (40.0 + (self.f_hs_831_1(((i_6453 * 3) + i64f(m::floor(((self.g_t_5827.get() * 0.22) + self.f_hs_831_1(i_6453)))))) * 84.0));;
            y_6456 = ((self.f_sea_868_0(x_6455) + 2.0) + (self.f_hs_831_1((i_6453 * 5)) * 5.0));;
            if self.f_onsea_900(x_6455, y_6456) {
                self.f_bar_834_2((x_6455 - 2.0), y_6456, 5, 1, &self.g_low_5842.get(), (a_6452 * m::sin((u_6454 * 3.141592653589793))));
                self.f_glo_838_0(x_6455, y_6456, 6, &self.g_low_5842.get(), ((0.25 * a_6452) * m::sin((u_6454 * 3.141592653589793))));
            }
            i_6453 = i_6453 + 1;
        }
        if (self.g_s_5823.r().d[25].get() < 3.0) {
            self.f_glo_838_2((self.g_hx_5845.get() + 14.0), 50, 30, &self.g_low_5842.get(), ((0.3 * a_6452) * (1.0 - (self.g_s_5823.r().d[25].get() / 3.0))));
        }
    }

    fn f_shadow_906(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6457: f64 = f64::NAN;
        let mut n_6458: i64 = 0;
        let mut y_6459: i64 = 0;
        let mut x_6460: i64 = 0;
        let mut v_6461: f64 = f64::NAN;
        a_6457 = (self.g_w_5829.r().get(1) * (((0.36 * self.g_wd_5834.get()) + (0.3 * self.g_wn_5836.get())) + (0.26 * self.g_wu_5835.get())));
        { let t0 = self.g_s_5823.get(); let t1 = t0.d[22].get(); let t2 = (t1 + (self.g_dt_5828.get() * 7.0)); t0.d[22].set(t2);  };
        if (a_6457 < 0.02) {
            return;
        }
        y_6459 = 26;;
        'l1: while (y_6459 < 64) {
            x_6460 = 0;;
            'l2: while (x_6460 < 128) {
                'c2: {
                    n_6458 = ((y_6459 * 128) + x_6460);;
                    if (self.g_R_5825.r().geti(n_6458) < 3) {
                        break 'c2;
                    }
                    v_6461 = (self.f_sm_830_0(m::sin(((((((x_6460 as f64) * 0.9) + (((y_6459 - 46) as f64) * 1.6)) - self.g_s_5823.r().d[22].get()) + 40.0) * 0.0561)), (-0.1), 0.28) * a_6457);;
                    if (v_6461 < 0.01) {
                        break 'c2;
                    }
                    n_6458 = (n_6458 * 3);;
                    { let t3 = n_6458; let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 - (v_6461 * 1.05))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_6458 + 1); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (v_6461 * 0.95))); l_g_fb_5.set(t6, t8);  };
                    { let t9 = (n_6458 + 2); let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) * (1.0 - (v_6461 * 0.7))); l_g_fb_5.set(t9, t11);  };
                }
                x_6460 = x_6460 + 1;
            }
            y_6459 = y_6459 + 1;
        }
    }

    fn f_bar_834_4(&self, x_5915: f64, y_5916: f64, w_5917: f64, h_5918: i64, c_5919: &Arr<f64>, a_5920: f64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = i64f(m::round(x_5915));;
        y_2_8730 = i64f(m::round(y_5916));;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while ((i_5922 as f64) < w_5917) {
                self.f_q_833_0((x_2_8729 + i_5922), (y_2_8730 + j_5921), &c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_clamp_828_4(&self, v_5896: i64, a_5897: i64, b_5898: f64) -> f64 {
        return (if (v_5896 < a_5897) { (a_5897 as f64) } else { (if ((v_5896 as f64) > b_5898) { b_5898 } else { (v_5896 as f64) }) });
    }

    fn f_chop_902(&self) {
        let mut a_6435: f64 = f64::NAN;
        let mut i_6436: i64 = 0;
        let mut x_6437: f64 = f64::NAN;
        let mut y_6438: f64 = f64::NAN;
        let mut u_6439: f64 = f64::NAN;
        let mut f_6440: i64 = 0;
        let mut m_6441: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9047: f64 = f64::NAN;
        let mut a_3_9048: f64 = f64::NAN;
        let mut i_3_9050: i64 = 0;
        let mut i_4_9051: i64 = 0;
        let mut u_3_9053: f64 = f64::NAN;
        let mut u_4_9054: f64 = f64::NAN;
        let mut f_2_9055: f64 = f64::NAN;
        let mut f_4_9057: f64 = f64::NAN;
        let mut x_3_9059: f64 = f64::NAN;
        let mut y_3_9061: f64 = f64::NAN;
        let mut m_3_9063: Arr<f64> = <Arr<f64>>::u();
        a_6435 = m::max(self.g_g_5830.r().get(2), self.g_g_5830.r().get(11));
        if (a_6435 > 0.05) {
            i_6436 = 0;;
            'l1: while (i_6436 < 18) {
                'c1: {
                    u_6439 = (((self.g_t_5827.get() * 0.45) + (self.f_hs_831_1(i_6436) * 9.0)) % 1.0);;
                    f_6440 = i64f(m::floor(((self.g_t_5827.get() * 0.45) + (self.f_hs_831_1(i_6436) * 9.0))));;
                    x_6437 = ((40.0 + (self.f_hs_831_0((((i_6436 as f64) * 3.3) + (f_6440 as f64))) * 84.0)) + (u_6439 * 7.0));;
                    y_6438 = (if ((i_6436 % 3) != 0) { ((self.f_sea_868_0(x_6437) + 1.0) + (self.f_hs_831_1((i_6436 + (f_6440 * 2))) * 6.0)) } else { (49.0 + (self.f_hs_831_1((i_6436 + f_6440)) * 3.0)) });;
                    f_2_9055 = ((m::sin((u_6439 * 3.141592653589793)) * a_6435) * (if ((i_6436 % 3) != 0) { 5.0 } else { 2.5 }));;
                    if ((f_2_9055 < 0.6) || (!self.f_onsea_900(x_6437, y_6438) && ((i_6436 % 3) != 0))) {
                        break 'c1;
                    }
                    if (((i_6436 % 3) == 0) && (self.g_R_5825.r().geti(((i64f(m::round(y_6438)) * 128) + self.f_clamp_828_3(i64f(m::round(x_6437)), 0, 127))) != 3)) {
                        break 'c1;
                    }
                    self.f_bar_834_4((x_6437 - f_2_9055), y_6438, (f_2_9055 * 2.0), 1, &self.g_foam_5840.get(), 0.95);
                    if (f_2_9055 > 2.5) {
                        self.f_bar_834_4((x_6437 - (f_2_9055 * 0.7)), (y_6438 - 1.0), f_2_9055, 1, &self.g_foam_5840.get(), 0.95);
                    }
                }
                i_6436 = i_6436 + 1;
            }
        }
        a_2_9047 = ((self.g_E_5826.d[8].get() * self.f_sm_830_0(self.g_s_5823.r().d[35].get(), 0.3, 0.9)) * (1.0 - self.f_sm_830_0(self.g_p_5844.get(), 0.64, 0.7)));;
        if ((a_2_9047 > 0.03) && (self.g_s_5823.r().out_.get()).some()) {
            i_3_9050 = 0;;
            'l2: while (i_3_9050 < 52) {
                u_3_9053 = (((self.g_t_5827.get() * (0.5 + (self.f_hs_831_1(i_3_9050) * 0.25))) + self.f_hs_831_1((i_3_9050 * 5))) % 1.0);;
                m_6441 = (self.g_s_5823.r().out_.get()).getf(self.f_clamp_828_4((9 + i64f(m::floor((self.f_hs_831_0(((i_3_9050 as f64) * 3.7)) * 23.0)))), 0, (self.g_s_5823.r().d[34].get() - 1.0)));;
                x_3_9059 = (m_6441.get(0) + (u_3_9053 * 34.0));;
                y_3_9061 = (((m_6441.get(1) - 1.0) - (u_3_9053 * (5.0 + (self.f_hs_831_1((i_3_9050 * 7)) * 9.0)))) + ((u_3_9053 * u_3_9053) * 6.0));;
                f_4_9057 = (m::min(1.0, ((1.0 - u_3_9053) * 1.5)) * a_2_9047);;
                self.f_bar_834_2(x_3_9059, y_3_9061, (3 + i64f(m::floor((u_3_9053 * 7.0)))), (if (u_3_9053 < 0.45) { 2 } else { 1 }), &self.f_mx_832(&self.g_foam_5840.get(), &self.g_low_5842.get(), (0.35 * self.g_sunV_5837.get())), (f_4_9057 * 0.9));
                i_3_9050 = i_3_9050 + 1;
            }
        }
        a_3_9048 = self.f_clamp_828_0(((self.g_s_5823.r().d[36].get() - 0.2) * 2.0), 0, 1);;
        if ((a_3_9048 > 0.05) && (self.g_s_5823.r().out_.get()).some()) {
            m_3_9063 = self.g_s_5823.r().out_.r().getf((self.g_s_5823.r().d[34].get() - 1.0));;
            i_4_9051 = 0;;
            'l3: while (i_4_9051 < 9) {
                u_4_9054 = ((((self.g_s_5823.r().d[1].get() * 1.9) + ((i_4_9051 as f64) / 9.0)) + (self.f_hs_831_1(i_4_9051) * 0.1)) % 1.0);;
                self.f_bar_834_2((((m_3_9063.get(0) + 8.0) - (self.f_hs_831_1((i_4_9051 * 3)) * 8.0)) - (u_4_9054 * (4.0 + (self.f_hs_831_1((i_4_9051 * 5)) * 7.0)))), (((m_3_9063.get(1) - 4.0) + (self.f_hs_831_1((i_4_9051 * 9)) * 6.0)) + ((u_4_9054 * u_4_9054) * 24.0)), (if ((i_4_9051 % 3) != 0) { 1 } else { 2 }), (if ((i_4_9051 % 3) != 0) { 1 } else { 2 }), &self.g_foam_5840.get(), (a_3_9048 * (1.0 - (u_4_9054 * 0.6))));
                i_4_9051 = i_4_9051 + 1;
            }
        }
    }

    fn f_drift_903(&self) {
        let mut T_6442: f64 = f64::NAN;
        let mut A_6443: f64 = f64::NAN;
        let mut i_6444: i64 = 0;
        let mut u_6445: f64 = f64::NAN;
        let mut x_6446: f64 = f64::NAN;
        let mut y_6447: f64 = f64::NAN;
        let mut wx_6448: f64 = f64::NAN;
        let mut T_2_9064: f64 = f64::NAN;
        let mut A_2_9065: f64 = f64::NAN;
        let mut i_3_9067: i64 = 0;
        let mut u_3_9069: f64 = f64::NAN;
        let mut y_3_9071: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        T_6442 = self.g_s_5823.r().d[25].get();
        A_6443 = self.g_s_5823.r().d[26].get();
        wx_6448 = ((14.0 * self.g_E_5826.d[8].get()) + (3.0 * self.g_g_5830.r().get(11)));
        if ((T_6442 < 2.6) && (A_6443 > 0.32)) {
            i_6444 = 0;;
            'l1: while (i_6444 < 34) {
                'c1: {
                    u_6445 = (T_6442 - (self.f_hs_831_0(((i_6444 as f64) * 1.7)) * 0.6));;
                    if (u_6445 <= 0.0) {
                        break 'c1;
                    }
                    y_6447 = ((50.0 - (((18.0 + (self.f_hs_831_0(((i_6444 as f64) * 6.3)) * 24.0)) * m::sqrt(A_6443)) * u_6445)) + ((17.0 * u_6445) * u_6445));;
                    x_6446 = (((self.g_hx_5845.get() + (self.f_hs_831_1(i_6444) * 46.0)) - 6.0) + ((((self.f_hs_831_0(((i_6444 as f64) * 4.1)) - 0.62) * 22.0) + wx_6448) * u_6445));;
                    if (y_6447 > self.f_sea_868_0(x_6446)) {
                        break 'c1;
                    }
                    self.f_bar_834_2(x_6446, y_6447, (1 + (i_6444 % 2)), (1 + (if ((i_6444 % 3) != 0) { 1 } else { 0 })), &self.g_foam_5840.get(), f64::NAN);
                }
                i_6444 = i_6444 + 1;
            }
        }
        T_2_9064 = self.g_s_5823.r().d[28].get();;
        A_2_9065 = self.g_s_5823.r().d[29].get();;
        if ((T_2_9064 < 2.6) && (A_2_9065 > 0.25)) {
            i_3_9067 = 0;;
            'l2: while (i_3_9067 < 26) {
                'c2: {
                    u_3_9069 = (T_2_9064 - (self.f_hs_831_0(((i_3_9067 as f64) * 2.3)) * 0.5));;
                    if (u_3_9069 <= 0.0) {
                        break 'c2;
                    }
                    y_3_9071 = ((46.0 - (((20.0 + (self.f_hs_831_0(((i_3_9067 as f64) * 5.3)) * 24.0)) * m::sqrt(A_2_9065)) * u_3_9069)) + ((18.0 * u_3_9069) * u_3_9069));;
                    x_3_9073 = ((36.0 + (self.f_hs_831_1((i_3_9067 * 3)) * 12.0)) + ((((self.f_hs_831_0(((i_3_9067 as f64) * 7.1)) - 0.6) * 24.0) + wx_6448) * u_3_9069));;
                    if (y_3_9071 > { let t0 = self.g_TOP_5805.clone().get(self.f_clamp_828_3(i64f(m::round(x_3_9073)), 0, 43)); if tr(t0) { t0 } else { self.f_sea_868_0(x_3_9073) } }) {
                        break 'c2;
                    }
                    self.f_bar_834_2(x_3_9073, y_3_9071, (1 + (if ((i_3_9067 % 4) == 0) { 1 } else { 0 })), (1 + (i_3_9067 % 2)), &self.g_foam_5840.get(), f64::NAN);
                }
                i_3_9067 = i_3_9067 + 1;
            }
        }
    }

    fn f_shake_904(&self) {
        let mut i_6449: i64 = 0;
        let mut e_6450: Arr<f64> = <Arr<f64>>::u();
        let mut k_6451: i64 = 0;
        let mut i_3_9075: i64 = 0;
        let mut i_4_9076: i64 = 0;
        if ((((self.g_s_5823.r().d[13].get() > 0.4) && (self.g_s_5823.r().d[28].get() > 0.5)) && ((self.g_s_5823.r().d[28].get() - self.g_dt_5828.get()) <= 0.5)) && (self.g_s_5823.r().pX_.get()).some()) {
            i_6449 = 0;;
            'l1: while (i_6449 < 5) {
                if ((i_6449 != 1) && (self.g_s_5823.r().padsn_.r().get(i_6449) > 0.7)) {
                    self.g_s_5823.r().padsn_.r().set(i_6449, 0.15);;
                    k_6451 = 0;;
                    'l2: while (k_6451 < 4) {
                        let _ = (self.g_s_5823.r().clump_.get()).push(Arr::<f64>::of(vec![(((self.g_s_5823.r().pX_.r().at(i_6449)[0] + 1.0) + ((k_6451 * 3) as f64)) + self.f_hs_831_1((i_6449 + k_6451))), (self.g_s_5823.r().pX_.r().at(i_6449)[1] - 2.0), (self.f_hs_831_1(((k_6451 * 3) + i_6449)) * 4.0), ((2 + ((k_6451 + i_6449) % 2)) as f64)]));
                        k_6451 = k_6451 + 1;
                    }
                }
                i_6449 = i_6449 + 1;
            }
        }
        i_3_9075 = 0;;
        'l3: while (i_3_9075 < 5) {
            self.g_s_5823.r().padsn_.r().set(i_3_9075, m::min(1.0, (self.g_s_5823.r().padsn_.r().get(i_3_9075) + (self.g_dt_5828.get() * 0.1))));;
            i_3_9075 = i_3_9075 + 1;
        }
        i_4_9076 = (self.g_s_5823.r().clump_.r().len() - 1);;
        'l4: while (i_4_9076 >= 0) {
            'c4: {
                e_6450 = self.g_s_5823.r().clump_.r().get(i_4_9076);;
                {  let t0 = e_6450.get(2); let t1 = (t0 + (34.0 * self.g_dt_5828.get())); e_6450.set(2, t1);  };
                {  let t2 = e_6450.get(1); let t3 = (t2 + (e_6450.get(2) * self.g_dt_5828.get())); e_6450.set(1, t3);  };
                if (((e_6450.get(1) > { let t4 = self.g_TOP_5805.clone().get(self.f_clamp_828_3(i64f(m::round(e_6450.get(0))), 0, 43)); if tr(t4) { t4 } else { 99.0 } }) && (e_6450.get(0) < 41.0)) || (e_6450.get(1) > self.f_sea_868_0(e_6450.get(0)))) {
                    let _ = self.g_s_5823.r().clump_.r().splice((i_4_9076 as f64), 1.0, vec![]);
                    break 'c4;
                }
                self.f_bar_834_4(e_6450.get(0), e_6450.get(1), e_6450.get(3), 2, &self.g_COL_5851.at(25).get(20), f64::NAN);
            }
            i_4_9076 = i_4_9076 - 1;
        }
    }

    fn f_glo_838_3(&self, cx_5947: i64, cy_5948: i64, r_5949: i64, c_5950: [f64; 3], a_5951: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5952: Ta<f32> = <Ta<f32>>::u();
        let mut n_5953: i64 = 0;
        let mut x_5954: i64 = 0;
        let mut y_5955: i64 = 0;
        let mut d_5956: f64 = f64::NAN;
        let mut i_5957: i64 = 0;
        let mut cx_2_8742: i64 = 0;
        let mut cy_2_8743: i64 = 0;
        let mut y_3_8745: i64 = 0;
        let mut x_3_8747: i64 = 0;
        let mut d_3_8749: f64 = f64::NAN;
        cx_2_8742 = cx_5947;;
        cy_2_8743 = cy_5948;;
        g_5952 = self.g_GM_5779.get((r_5949 as f64));
        n_5953 = ((2 * r_5949) + 1);
        if (a_5951 <= 0.01) {
            return;
        }
        if !g_5952.clone().some() {
            g_5952 = { let t0 = r_5949; let t1 = Ta::<f32>::new(((n_5953 * n_5953) as f64)); self.g_GM_5779.set((t0 as f64), t1.clone()); t1 };;
            y_5955 = (-r_5949);;
            'l1: while (y_5955 <= r_5949) {
                x_5954 = (-r_5949);;
                'l2: while (x_5954 <= r_5949) {
                    d_5956 = m::max(0.0, (1.0 - (m::sqrt((((x_5954 * x_5954) + (y_5955 * y_5955)) as f64)) / (r_5949 as f64))));;
                    g_5952.set(((((y_5955 + r_5949) * n_5953) + x_5954) + r_5949), ((d_5956 * d_5956) * (1.6 - (0.6 * d_5956))));;
                    x_5954 = x_5954 + 1;
                }
                y_5955 = y_5955 + 1;
            }
        }
        y_3_8745 = 0.max((cy_2_8743 - r_5949));;
        'l3: while (y_3_8745 <= (64 - 1).min((cy_2_8743 + r_5949))) {
            x_3_8747 = 0.max((cx_2_8742 - r_5949));;
            'l4: while (x_3_8747 <= (128 - 1).min((cx_2_8742 + r_5949))) {
                'c4: {
                    d_3_8749 = (g_5952.get(((((((y_3_8745 - cy_2_8743) + r_5949) * n_5953) + x_3_8747) - cx_2_8742) + r_5949)) * a_5951);;
                    if !tr(d_3_8749) {
                        break 'c4;
                    }
                    i_5957 = (((y_3_8745 * 128) + x_3_8747) * 3);;
                    l_g_fb_5.set(i_5957, m::min(255.0, ((l_g_fb_5.geti(i_5957) as f64) + (c_5950[0] * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 1), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 1)) as f64) + (c_5950[1] * d_3_8749))));;
                    l_g_fb_5.set((i_5957 + 2), m::min(255.0, ((l_g_fb_5.geti((i_5957 + 2)) as f64) + (c_5950[2] * d_3_8749))));;
                }
                x_3_8747 = x_3_8747 + 1;
            }
            y_3_8745 = y_3_8745 + 1;
        }
    }

    fn f_lamp_896(&self) {
        let mut a_6406: f64 = f64::NAN;
        let mut n_6407: f64 = f64::NAN;
        let mut x_6408: i64 = 0;
        let mut y_6409: i64 = 0;
        a_6406 = (self.g_s_5823.r().d[12].get() * (0.94 + (0.06 * m::sin((self.g_t_5827.get() * 2.3)))));
        n_6407 = ((self.g_wn_5836.get() + (self.g_wu_5835.get() * 0.7)) + (self.g_wd_5834.get() * 0.25));
        if (a_6406 < 0.03) {
            return;
        }
        self.f_glo_838_3((3 + 4), (23 + 5), 19, [255.0, 150.0, 60.0], ((a_6406 * n_6407) * ((0.36 + (0.3 * self.g_FOG_5847.get())) - (0.12 * self.g_g_5830.r().get(11)))));
        self.f_glo_838_3((3 + 4), (23 + 5), 8, [255.0, 190.0, 90.0], ((a_6406 * n_6407) * 0.16));
        self.f_bar_834_0((3 + 3), (23 + 5), 3, 2, &self.f_mx_832(&Arr::<f64>::of(vec![255.0, 226.0, 140.0]), &Arr::<f64>::of(vec![255.0, 255.0, 220.0]), (0.4 * n_6407)), a_6406);
        if (n_6407 > 0.3) {
            x_6408 = 20;;
            'l1: while (x_6408 < 46) {
                y_6409 = 20;;
                'l2: while (y_6409 < 30) {
                    if (self.g_R_5825.r().geti(((y_6409 * 128) + x_6408)) == 18) {
                        self.f_q_833_1(x_6408, y_6409, [255.0, 170.0, 90.0], (((a_6406 * n_6407) * 0.3) * (1.0 - (((x_6408 - 18) as f64) / 30.0))));
                    }
                    y_6409 = y_6409 + 1;
                }
                x_6408 = x_6408 + 1;
            }
        }
    }

    fn f_q_833_5(&self, x_5910: i64, y_5911: f64, c_5912: &Arr<f64>, a_5913: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5914: i64 = 0;
        let mut x_2_8727: i64 = 0;
        let mut y_2_8728: i64 = 0;
        x_2_8727 = x_5910;;
        y_2_8728 = i64f(m::floor(y_5911));;
        if ((((x_2_8727 < 0) || (y_2_8728 < 0)) || (x_2_8727 >= 128)) || (y_2_8728 >= 64)) {
            return;
        }
        i_5914 = (((y_2_8728 * 128) + x_2_8727) * 3);
        if (a_5913.is_nan() || (a_5913 >= 1.0)) {
            l_g_fb_5.set(i_5914, c_5912.get(0));;
            l_g_fb_5.set((i_5914 + 1), c_5912.get(1));;
            l_g_fb_5.set((i_5914 + 2), c_5912.get(2));;
        } else {
            if (a_5913 > 0.0) {
                { let t0 = i_5914; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5912.get(0) - (l_g_fb_5.geti(i_5914) as f64)) * a_5913)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5914 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5912.get(1) - (l_g_fb_5.geti((i_5914 + 1)) as f64)) * a_5913)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5914 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5912.get(2) - (l_g_fb_5.geti((i_5914 + 2)) as f64)) * a_5913)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_mist_907(&self) {
        let mut a_6462: f64 = f64::NAN;
        let mut i_6463: i64 = 0;
        let mut j_6464: i64 = 0;
        let mut x_6465: i64 = 0;
        let mut y_6466: f64 = f64::NAN;
        let mut X_6467: f64 = f64::NAN;
        let mut v_6468: f64 = f64::NAN;
        let mut c_6469: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9085: f64 = f64::NAN;
        let mut y_3_9090: i64 = 0;
        let mut j_3_9092: i64 = 0;
        let mut j_4_9093: i64 = 0;
        let mut x_3_9095: i64 = 0;
        let mut v_3_9097: f64 = f64::NAN;
        a_6462 = self.g_FOG_5847.get();
        if (a_6462 > 0.02) {
            c_6469 = self.f_mx_832(&self.g_P_5824.r().d[6].get(), &self.g_P_5824.r().d[7].get(), 0.6);;
            i_6463 = 0;;
            'l1: while (i_6463 < 7) {
                X_6467 = (self.f_wrap_870_0(((self.f_hs_831_1((i_6463 * 3)) * 230.0) + (self.g_t_5827.get() * (1.4 + ((i_6463 as f64) * 0.5)))), 230) - 90.0);;
                y_6466 = vg(&([31.0, 35.0, 38.0, 41.0, 45.0, 49.0, 53.0]), i_6463);;
                j_6464 = 0;;
                'l2: while (j_6464 < 6) {
                    x_6465 = 0.max(i64f(m::floor(X_6467)));;
                    'l3: while ((x_6465 as f64) < m::min(128.0, (X_6467 + 90.0))) {
                        v_6468 = (((m::sin(((((x_6465 as f64) - X_6467) / 90.0) * 3.141592653589793)) * vg(&([0.3, 0.7, 1.0, 1.0, 0.7, 0.3]), j_6464)) * a_6462) * 0.6);;
                        if (x_6465 < 46) {
                            v_6468 = (v_6468 * 0.4);;
                        }
                        self.f_q_833_5(x_6465, (y_6466 + (j_6464 as f64)), &c_6469, v_6468);
                        x_6465 = x_6465 + 1;
                    }
                    j_6464 = j_6464 + 1;
                }
                i_6463 = i_6463 + 1;
            }
        }
        a_2_9085 = self.g_r_5831.r().get(6);;
        if (a_2_9085 > 0.02) {
            x_3_9095 = 0;;
            'l4: while (x_3_9095 < 128) {
                y_3_9090 = 60;;
                j_3_9092 = 12;;
                'l5: while (j_3_9092 < 60) {
                    if ((self.g_R_5825.r().geti(((j_3_9092 * 128) + x_3_9095)) > 3) && (self.g_R_5825.r().geti(((j_3_9092 * 128) + x_3_9095)) < 16)) {
                        y_3_9090 = j_3_9092;;
                        break 'l5;
                    }
                    j_3_9092 = j_3_9092 + 1;
                }
                v_3_9097 = (1.4 + ((1.2 * m::sin((((x_3_9095 as f64) * 0.5) + (self.g_t_5827.get() * 2.1)))) * m::sin((((x_3_9095 as f64) * 0.23) - self.g_t_5827.get()))));;
                j_4_9093 = 0;;
                'l6: while ((j_4_9093 as f64) < (v_3_9097 + 1.0)) {
                    self.f_q_833_0(x_3_9095, (y_3_9090 - j_4_9093), &self.g_foam_5840.get(), ((0.42 * a_2_9085) * (1.0 - ((j_4_9093 as f64) / 4.0))));
                    j_4_9093 = j_4_9093 + 1;
                }
                x_3_9095 = x_3_9095 + 1;
            }
        }
    }

    fn f_live_909(&self, id_6476: Sym, qn_6477: f64) -> bool {
        return ((qn_6477 > 0.01) || (self.g_s_5823.r().LV_.r().get((id_6476.0 as f64)) >= (self.g_s_5823.r().d[10].get() - 1.0)));
    }

    fn f_drops_908(&self, id_6470: Sym, i_6471: i64, lap_6472: i64, qn_6473: f64) -> f64 {
        let mut a_6474: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6475: Arr<f64> = <Arr<f64>>::u();
        a_6474 = { let t0 = self.g_s_5823.r().DF_.r().get((id_6470.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_s_5823.r().DF_.get()); let t2 = id_6470; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6475 = a_6474.get(i_6471);
        if !e_6475.clone().some() {
            e_6475 = { let t4 = i_6471; let t5 = Arr::<f64>::of(vec![(lap_6472 as f64), ({ let t6 = (self.g_s_5823.r().d[8].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6471 as f64) * 5.3) + 2.0)) < qn_6473) } else { t6 } } as i64 as f64)]); a_6474.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6475.get(0) != (lap_6472 as f64)) {
                e_6475.set(0, (lap_6472 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6471 as f64) * 5.3) + 2.0) + ((lap_6472 as f64) * 0.7))) < qn_6473) as i64 as f64); e_6475.set(1, t7); };
            }
        }
        if tr(e_6475.get(1)) {
            self.g_s_5823.r().LV_.r().set((id_6470.0 as f64), self.g_s_5823.r().d[10].get());;
        }
        return e_6475.get(1);
    }

    fn f_streak_911(&self, id_6480: Sym, i_6481: i64, n_6482: f64, v_6483: i64, span_6484: i64, len_6485: i64, sl_6486: f64, wide_6487: i64, off_6488: i64, col_6489: &Arr<f64>, al_6490: f64) {
        let mut u_6491: f64 = f64::NAN;
        let mut l_6492: i64 = 0;
        let mut y_6493: i64 = 0;
        let mut x_6494: i64 = 0;
        let mut j_6495: i64 = 0;
        let mut e_6496: i64 = 0;
        u_6491 = (((self.g_t_5827.get() * (v_6483 as f64)) / (span_6484 as f64)) + (((i_6481 as f64) * 0.618034) % 1.0));
        l_6492 = i64f(m::floor(u_6491));
        if !tr(self.f_drops_908(id_6480, i_6481, l_6492, n_6482)) {
            return;
        }
        y_6493 = (i64f(m::floor(((u_6491 - (l_6492 as f64)) * (span_6484 as f64)))) - len_6485);;
        x_6494 = i64f(m::floor((((self.f_hs_831_0((((i_6481 as f64) * 1.9) + ((l_6492 as f64) * 3.7))) * (wide_6487 as f64)) - (off_6488 as f64)) + (((y_6493 + len_6485) as f64) * sl_6486))));;
        e_6496 = (63 - ((i_6481 * 7) % 12));;
        if (y_6493 > e_6496) {
            return;
        }
        j_6495 = 0;;
        'l1: while (j_6495 < len_6485) {
            self.f_q_833_0((x_6494 + i64f(m::floor(((j_6495 as f64) * sl_6486)))), (y_6493 + j_6495), &col_6489, al_6490);
            j_6495 = j_6495 + 1;
        }
    }

    fn f_sea_868_1(&self, x_6095: i64) -> f64 {
        return self.g_s_5823.r().ns_.r().get(self.f_clamp_828_3((x_6095 + 6), 0, (128 + 11)));
    }

    fn f_bar_834_5(&self, x_5915: i64, y_5916: f64, w_5917: i64, h_5918: i64, c_5919: &Arr<f64>, a_5920: f64) {
        let mut j_5921: i64 = 0;
        let mut i_5922: i64 = 0;
        let mut x_2_8729: i64 = 0;
        let mut y_2_8730: i64 = 0;
        x_2_8729 = x_5915;;
        y_2_8730 = i64f(m::round(y_5916));;
        j_5921 = 0;
        'l1: while (j_5921 < h_5918) {
            i_5922 = 0;
            'l2: while (i_5922 < w_5917) {
                self.f_q_833_0((x_2_8729 + i_5922), (y_2_8730 + j_5921), &c_5919, a_5920);
                i_5922 = i_5922 + 1;
            }
            j_5921 = j_5921 + 1;
        }
    }

    fn f_surf_910(&self, x_6478: f64) -> f64 {
        let mut y_6479: i64 = 0;
        let mut x_2_9098: i64 = 0;
        x_2_9098 = i64f(m::round(x_6478));;
        if (((x_2_9098 > (-1)) && (x_2_9098 < 41)) && tr(self.g_TOP_5805.get(x_2_9098))) {
            return self.g_TOP_5805.get(x_2_9098);
        }
        if ((x_2_9098 > 60) && (x_2_9098 < 128)) {
            y_6479 = 8;
            'l1: while (y_6479 < 56) {
                if ((self.g_R_5825.r().geti(((y_6479 * 128) + x_2_9098)) > 3) && (self.g_R_5825.r().geti(((y_6479 * 128) + x_2_9098)) < 8)) {
                    return ((y_6479 + 1) as f64);
                }
                y_6479 = y_6479 + 1;
            }
        }
        return ((self.f_sea_868_1(x_2_9098) + 2.0) + (self.f_hs_831_0(((x_2_9098 as f64) * 1.3)) * 6.0));
    }

    fn f_fall_912(&self) {
        let mut pale_6497: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6498: Arr<f64> = <Arr<f64>>::u();
        let mut i_6499: i64 = 0;
        let mut j_6500: i64 = 0;
        let mut u_6501: f64 = f64::NAN;
        let mut l_6502: i64 = 0;
        let mut x_6503: f64 = f64::NAN;
        let mut y_6504: f64 = f64::NAN;
        let mut n_6505: f64 = f64::NAN;
        let mut v_6506: f64 = f64::NAN;
        let mut a_6507: f64 = f64::NAN;
        let mut X_6508: [f64; 2] = <[f64; 2]>::u();
        let mut i_3_9101: i64 = 0;
        let mut i_4_9102: i64 = 0;
        let mut i_5_9103: i64 = 0;
        let mut i_6_9104: i64 = 0;
        let mut i_7_9105: i64 = 0;
        let mut i_8_9106: i64 = 0;
        let mut i_9_9107: i64 = 0;
        let mut i_10_9108: i64 = 0;
        let mut n_2_9109: f64 = f64::NAN;
        let mut n_3_9110: f64 = f64::NAN;
        let mut u_3_9112: f64 = f64::NAN;
        let mut u_4_9113: f64 = f64::NAN;
        let mut u_5_9114: f64 = f64::NAN;
        let mut u_6_9115: f64 = f64::NAN;
        let mut u_7_9116: f64 = f64::NAN;
        let mut l_3_9118: i64 = 0;
        let mut l_4_9119: i64 = 0;
        let mut l_5_9120: i64 = 0;
        let mut l_6_9121: i64 = 0;
        let mut x_3_9123: i64 = 0;
        let mut x_4_9124: f64 = f64::NAN;
        let mut x_5_9125: f64 = f64::NAN;
        let mut y_3_9127: f64 = f64::NAN;
        let mut y_4_9128: f64 = f64::NAN;
        let mut y_5_9129: f64 = f64::NAN;
        let mut v_3_9131: i64 = 0;
        let mut v_4_9132: i64 = 0;
        let mut v_5_9133: f64 = f64::NAN;
        let mut v_6_9134: i64 = 0;
        let mut j_3_9136: f64 = f64::NAN;
        let mut a_3_9139: f64 = f64::NAN;
        pale_6497 = self.f_mx_832(&self.g_foam_5840.get(), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.4 * self.g_wd_5834.get()));
        dk_6498 = self.f_mx_832(&self.g_P_5824.r().d[0].get(), &self.g_P_5824.r().d[9].get(), 0.4);
        if self.f_live_909(Sym(133), self.g_r_5831.r().get(5)) {
            i_6499 = 0;;
            'l1: while (i_6499 < 84) {
                self.f_streak_911(Sym(133), i_6499, self.g_r_5831.r().get(5), (if ((i_6499 % 3) != 0) { 70 } else { 56 }), 84, 7, 0.3, 148, 20, &(if ((i_6499 % 3) != 0) { pale_6497.clone() } else { dk_6498.clone() }), (if ((i_6499 % 3) != 0) { 0.7 } else { 0.45 }));
                i_6499 = i_6499 + 1;
            }
        }
        if self.f_live_909(Sym(147), self.g_r_5831.r().get(6)) {
            i_3_9101 = 0;;
            'l2: while (i_3_9101 < 120) {
                self.f_streak_911(Sym(147), i_3_9101, self.g_r_5831.r().get(6), (if ((i_3_9101 % 3) != 0) { 104 } else { 84 }), 90, (if ((i_3_9101 % 3) != 0) { 12 } else { 9 }), 0.0, 128, 0, &(if ((i_3_9101 % 3) != 0) { pale_6497.clone() } else { dk_6498.clone() }), (if ((i_3_9101 % 3) != 0) { 0.6 } else { 0.38 }));
                i_3_9101 = i_3_9101 + 1;
            }
        }
        if self.f_live_909(Sym(148), self.g_r_5831.r().get(11)) {
            i_4_9102 = 0;;
            'l3: while (i_4_9102 < 100) {
                self.f_streak_911(Sym(148), i_4_9102, self.g_r_5831.r().get(11), (if ((i_4_9102 % 3) != 0) { 92 } else { 76 }), 88, 9, 0.95, 210, 82, &(if ((i_4_9102 % 3) != 0) { pale_6497.clone() } else { dk_6498.clone() }), (if ((i_4_9102 % 3) != 0) { 0.62 } else { 0.45 }));
                i_4_9102 = i_4_9102 + 1;
            }
        }
        n_6505 = (self.g_r_5831.r().get(5) * 12.0);;
        if (n_6505 > 0.5) {
            i_5_9103 = 0;;
            'l4: while ((i_5_9103 as f64) < n_6505) {
                u_6501 = (((self.g_t_5827.get() * 0.9) + ((i_5_9103 as f64) * 0.618)) % 1.0);;
                l_6502 = i64f(m::floor(((self.g_t_5827.get() * 0.9) + ((i_5_9103 as f64) * 0.618))));;
                x_6503 = (self.f_hs_831_1(((i_5_9103 * 3) + l_6502)) * 124.0);;
                y_6504 = ((self.f_sea_868_0(x_6503) + 2.0) + (self.f_hs_831_0(((i_5_9103 as f64) + ((l_6502 as f64) * 1.7))) * 7.0));;
                v_6506 = (1.0 + (u_6501 * 4.0));;
                j_6500 = 0;;
                'l5: while (j_6500 < 14) {
                    if self.f_onsea_900((x_6503 + (m::cos(((j_6500 as f64) * 0.449)) * v_6506)), (y_6504 + ((m::sin(((j_6500 as f64) * 0.449)) * v_6506) * 0.36))) {
                        self.f_q_833_4((x_6503 + (m::cos(((j_6500 as f64) * 0.449)) * v_6506)), (y_6504 + ((m::sin(((j_6500 as f64) * 0.449)) * v_6506) * 0.36)), &self.g_foam_5840.get(), ((if (x_6503 < 51.0) { 0.45 } else { 0.75 }) * (1.0 - u_6501)));
                    }
                    j_6500 = j_6500 + 1;
                }
                i_5_9103 = i_5_9103 + 1;
            }
        }
        n_2_9109 = m::max(m::max((self.g_r_5831.r().get(5) * 34.0), (self.g_r_5831.r().get(6) * 46.0)), (self.g_r_5831.r().get(11) * 14.0));;
        if (n_2_9109 > 0.5) {
            i_6_9104 = 0;;
            'l6: while ((i_6_9104 as f64) < n_2_9109) {
                'c6: {
                    u_3_9112 = (((self.g_t_5827.get() * 1.5) + ((i_6_9104 as f64) * 0.618)) % 1.0);;
                    l_3_9118 = i64f(m::floor(((self.g_t_5827.get() * 1.5) + ((i_6_9104 as f64) * 0.618))));;
                    X_6508 = self.f_face_898(self.f_hs_831_0((((i_6_9104 as f64) * 3.1) + (l_3_9118 as f64))), self.f_hs_831_0((((i_6_9104 as f64) * 1.3) + ((l_3_9118 as f64) * 1.7))));;
                    if ((u_3_9112 > 0.6) || !self.f_onwave_899(X_6508[0], X_6508[1])) {
                        break 'c6;
                    }
                    v_3_9131 = (if (u_3_9112 < 0.3) { 1 } else { 2 });;
                    self.f_q_833_0((i64f(m::round(X_6508[0])) - v_3_9131), (i64f(m::round(X_6508[1])) - (if (v_3_9131 > 1) { 1 } else { 0 })), &self.g_foam_5840.get(), 0.85);
                    self.f_q_833_0((i64f(m::round(X_6508[0])) + v_3_9131), (i64f(m::round(X_6508[1])) - (if (v_3_9131 > 1) { 1 } else { 0 })), &self.g_foam_5840.get(), 0.85);
                    self.f_q_833_0(i64f(m::round(X_6508[0])), (i64f(m::round(X_6508[1])) + 1), &self.g_foam_5840.get(), 0.6);
                }
                i_6_9104 = i_6_9104 + 1;
            }
        }
        n_3_9110 = m::max((self.g_r_5831.r().get(6) * 40.0), (self.g_r_5831.r().get(11) * 12.0));;
        if (n_3_9110 > 0.5) {
            i_7_9105 = 0;;
            'l7: while ((i_7_9105 as f64) < n_3_9110) {
                'c7: {
                    u_4_9113 = (((self.g_t_5827.get() * 1.7) + ((i_7_9105 as f64) * 0.618)) % 1.0);;
                    l_4_9119 = i64f(m::floor(((self.g_t_5827.get() * 1.7) + ((i_7_9105 as f64) * 0.618))));;
                    x_3_9123 = i64f(m::round((self.f_hs_831_1(((i_7_9105 * 3) + l_4_9119)) * 126.0)));;
                    y_3_9127 = (if (((i_7_9105 % 5) == 0) && (x_3_9123 < 40)) { self.g_TOP_5805.get(x_3_9123) } else { (i64f(m::round(((self.f_sea_868_1(x_3_9123) + 1.0) + (self.f_hs_831_0(((i_7_9105 as f64) + ((l_4_9119 as f64) * 1.7))) * 8.0)))) as f64) });;
                    if (u_4_9113 > 0.7) {
                        break 'c7;
                    }
                    v_4_9132 = (if (u_4_9113 < 0.35) { 1 } else { 2 });;
                    a_6507 = (if ((x_3_9123 < 51) && (y_3_9127 > 54.0)) { 0.45 } else { 0.9 });;
                    self.f_q_833_5((x_3_9123 - v_4_9132), (y_3_9127 - (v_4_9132 as f64)), &self.g_foam_5840.get(), a_6507);
                    self.f_q_833_5((x_3_9123 + v_4_9132), (y_3_9127 - (v_4_9132 as f64)), &self.g_foam_5840.get(), a_6507);
                    self.f_q_833_5(x_3_9123, (y_3_9127 - ((if (u_4_9113 < 0.35) { 2 } else { 3 }) as f64)), &self.g_foam_5840.get(), a_6507);
                    if ((i_7_9105 % 5) != 0) {
                        self.f_bar_834_5((x_3_9123 - 1), y_3_9127, 3, 1, &self.g_foam_5840.get(), (a_6507 * 0.7));
                    }
                }
                i_7_9105 = i_7_9105 + 1;
            }
        }
        if self.f_live_909(Sym(149), self.g_r_5831.r().get(7)) {
            i_8_9106 = 0;;
            'l8: while (i_8_9106 < 58) {
                'c8: {
                    u_5_9114 = ((self.g_t_5827.get() * (0.95 + (((i_8_9106 % 5) as f64) * 0.06))) + (((i_8_9106 as f64) * 0.618034) % 1.0));;
                    l_5_9120 = i64f(m::floor(u_5_9114));;
                    if !tr(self.f_drops_908(Sym(149), i_8_9106, l_5_9120, self.g_r_5831.r().get(7))) {
                        break 'c8;
                    }
                    u_5_9114 = (u_5_9114 - (l_5_9120 as f64));;
                    x_4_9124 = ((self.f_hs_831_0((((i_8_9106 as f64) * 12.9) + ((l_5_9120 as f64) * 78.2))) * 134.0) - 6.0);;
                    y_4_9128 = self.f_surf_910((x_4_9124 + 5.0));;
                    v_5_9133 = 0.62;;
                    if (u_5_9114 < v_5_9133) {
                        a_3_9139 = (-4.0 + (((y_4_9128 + 4.0) * u_5_9114) / v_5_9133));;
                        j_3_9136 = (x_4_9124 + ((5.0 * u_5_9114) / v_5_9133));;
                    } else {
                        u_6_9115 = ((u_5_9114 - v_5_9133) / (1.0 - v_5_9133));;
                        a_3_9139 = (y_4_9128 - (((((7 * 4) as f64) * u_6_9115) * (1.0 - u_6_9115)) * (0.6 + (0.6 * self.f_hs_831_1(i_8_9106)))));;
                        j_3_9136 = ((x_4_9124 + 5.0) + (((self.f_hs_831_1(((i_8_9106 * 3) + l_5_9120)) - 0.3) * 9.0) * u_6_9115));;
                    }
                    self.f_bar_834_2(j_3_9136, a_3_9139, 2, 2, &pale_6497, f64::NAN);
                    if ((i_8_9106 % 4) == 0) {
                        self.f_q_833_4((j_3_9136 + 1.0), (a_3_9139 + 1.0), &self.g_P_5824.r().d[12].get(), f64::NAN);
                    }
                }
                i_8_9106 = i_8_9106 + 1;
            }
        }
        if self.f_live_909(Sym(150), self.g_r_5831.r().get(8)) {
            i_9_9107 = 0;;
            'l9: while (i_9_9107 < 74) {
                if ((i_9_9107 % 2) != 0) {
                    self.f_streak_911(Sym(150), i_9_9107, self.g_r_5831.r().get(8), 40, 84, 2, 0.5, 160, 32, &pale_6497, 0.9);
                } else {
                    self.f_streak_911(Sym(150), i_9_9107, self.g_r_5831.r().get(8), 54, 84, 4, 0.5, 160, 32, &pale_6497, 0.55);
                }
                i_9_9107 = i_9_9107 + 1;
            }
        }
        if self.f_live_909(Sym(135), self.g_r_5831.r().get(9)) {
            i_10_9108 = 0;;
            'l10: while (i_10_9108 < 84) {
                'c10: {
                    v_6_9134 = (7 + (i_10_9108 % 6));;
                    u_7_9116 = (((self.g_t_5827.get() * (v_6_9134 as f64)) / 74.0) + (((i_10_9108 as f64) * 0.7549) % 1.0));;
                    l_6_9121 = i64f(m::floor(u_7_9116));;
                    if !tr(self.f_drops_908(Sym(135), i_10_9108, l_6_9121, self.g_r_5831.r().get(9))) {
                        break 'c10;
                    }
                    y_5_9129 = (((u_7_9116 - (l_6_9121 as f64)) * 74.0) - 4.0);;
                    x_5_9125 = ((((self.f_hs_831_0((((i_10_9108 as f64) * 1.9) + ((l_6_9121 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((self.g_t_5827.get() * 0.7) + (i_10_9108 as f64))) * 2.4)) + (y_5_9129 * 0.06));;
                    if (y_5_9129 > ((63 - ((i_10_9108 * 7) % 12)) as f64)) {
                        break 'c10;
                    }
                    if ((i_10_9108 % 5) < 2) {
                        self.f_bar_834_2(x_5_9125, y_5_9129, 2, 2, &pale_6497, f64::NAN);
                    } else {
                        self.f_q_833_4(x_5_9125, y_5_9129, &pale_6497, 0.95);
                    }
                }
                i_10_9108 = i_10_9108 + 1;
            }
        }
    }

    fn f_anon_915(&self, c_6512: &R<S9>, o_6513: &R<S0>) {
        self.f_begin_872(&c_6512, &o_6513);
        self.f_swell_873();
        self.f_heavens_886();
        let _ = self.f_go_867_0(Sym(143), (if (self.g_pg_5832.get() == 9.0) { 1 } else { 0 }), (if (self.g_s_5823.r().d[8].get() > 5.0) { 0.09 } else { 0.0 }));
        let _ = self.f_go_867_0(Sym(144), (if (self.g_pg_5832.get() == 8.0) { 1 } else { 0 }), (if (self.g_s_5823.r().d[8].get() > 5.0) { 0.09 } else { 0.0 }));
        let _ = self.f_go_867_0(Sym(145), (if (self.g_pg_5832.get() == 7.0) { 1 } else { 0 }), (if (self.g_s_5823.r().d[8].get() > 5.0) { (if (self.g_pg_5832.get() == 7.0) { 0.07 } else { 0.1 }) } else { 0.0 }));
        self.f_wave_874();
        self.f_crash_877();
        self.f_rock_878();
        self.f_front_881();
        self.f_leap_882();
        self.f_paint_891();
        self.f_shore_895();
        self.f_runs_897();
        self.f_afloat_901();
        self.f_glows_905();
        self.f_shadow_906();
        self.f_chop_902();
        self.f_drift_903();
        self.f_shake_904();
        self.f_lamp_896();
        self.f_mist_907();
        self.f_fall_912();
    }

    fn f___frame_918(&self, op_6515: f64, t_6516: f64, dt_6517: f64, tod_6518: Sym, wx_6519: Sym, wind_6520: f64, page_6521: Sym, haze_6522: f64, lights_6523: bool, k_6524: f64, tt_6525: f64, p_6526: f64) {
        let mut o_6527: R<S0> = <R<S0>>::u();
        let mut a_6528: R<S1> = <R<S1>>::u();
        let mut q_6529: R<S2> = <R<S2>>::u();
        let mut q_2_9140: R<S2> = <R<S2>>::u();
        let mut q_4_9142: R<S2> = <R<S2>>::u();
        let mut a_2_9143: R<S1> = <R<S1>>::u();
        let mut a_3_9144: R<S1> = <R<S1>>::u();
        let mut a_4_9145: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_917();
        }
        if (op_6515 == 9.0) {
            self.f_anon_611();
            self.g___c_312.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), gsw_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6527 = R::new(S0 { tod_: Cell::new(tod_6518), wx_: Cell::new(wx_6519), wind_: Cell::new(wind_6520), haze_: Cell::new(haze_6522), lights_: Cell::new(lights_6523), future_: Cell::new(wx_6519), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6521) });
        self.g___c_312.t_.set(t_6516);;
        self.g___c_312.dt_.set(dt_6517);;
        if (op_6515 == 1.0) {
            q_6529 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
            a_6528 = R::new(S1 { d_: JC::new(self.g___evd_316.getf(k_6524)), t0_: Cell::new(t_6516), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6525), skip_: Cell::new(false) });;
            self.g___c_312.st_.r().ev_.r().act_.set(a_6528.clone());;
            if (a_6528.d_.r().start_.get()).some() {
                self.call3((a_6528.d_.r().start_.get()), &a_6528.clone(), &q_6529.clone(), &self.g___c_312.clone());
            }
            self.g___skip_314.set(a_6528.skip_.get());;
            self.g___dur_315.set(a_6528.dur_.get());;
            if a_6528.skip_.get() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6515 == 2.0) {
            a_2_9143 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_2_9143.clone().some() {
                a_2_9143.tt_.set(tt_6525);;
                a_2_9143.p_.set(p_6526);;
                if (a_2_9143.d_.r().draw_.get()).some() {
                    q_2_9140 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call4((a_2_9143.d_.r().draw_.get()), &a_2_9143.clone(), &q_2_9140.clone(), &self.g___c_312.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6515 == 3.0) {
            a_3_9144 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_3_9144.clone().some() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9144.d_.r().end_.get()).some() {
                    q_4_9142 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
                    self.call5((a_3_9144.d_.r().end_.get()), &a_3_9144.clone(), &q_4_9142.clone(), &self.g___c_312.clone());
                }
            }
            return;
        }
        a_4_9145 = self.g___c_312.st_.r().ev_.r().act_.get();;
        if a_4_9145.clone().some() {
            a_4_9145.tt_.set(tt_6525);;
            a_4_9145.p_.set(p_6526);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_915(&self.g___c_312, &o_6527);
        self.f_noClip_19();
    }

    fn f_cyc_735(&self, y_5132: f64) -> f64 {
        return (m::log((2.3 + ((y_5132 - 41.0) * 0.3))) / 0.3);
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let l_g_PH_4947 = self.g_PH_4947.sl();
        let l_g_AM_4948 = self.g_AM_4948.sl();
        self.g_y_5142.set(41);;
        'l1: while (self.g_y_5142.get() < 64) {
            self.g_x_5141.set(0);;
            'l2: while (self.g_x_5141.get() < 128) {
                self.g_i_5143.set(((self.g_y_5142.get() * 128) + self.g_x_5141.get()));;
                { let t0 = self.g_i_5143.get(); let t1 = ((self.f_cyc_735(((self.g_y_5142.get() as f64) + 0.5)) + l_g_BEND_4950.get(self.g_x_5141.get())) + 40.0); l_g_PH_4947.set(t0, t1); };
                self.g_v_5145.set((0.5 + ((0.5 * m::sin((((self.g_x_5141.get() as f64) * (0.5 - (((self.g_y_5142.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5142.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5141.get() as f64) * 0.11) + ((self.g_y_5142.get() as f64) * 1.3))))));;
                l_g_AM_4948.set(self.g_i_5143.get(), (0.35 + (0.75 * self.g_v_5145.get())));;
                self.g_x_5141.set(self.g_x_5141.get() + 1);
            }
            self.g_y_5142.set(self.g_y_5142.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_722(&self, n_5075: f64) -> f64 {
        let mut n_2_8282: f64 = f64::NAN;
        n_2_8282 = (m::sin(((n_5075 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8282 - (i64f(m::floor(n_2_8282)) as f64));
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4951 = self.g_NZ_4951.sl();
        self.g_i_5143.set(0);;
        'l1: while (self.g_i_5143.get() < 8192) {
            { let t0 = self.g_i_5143.get(); let t1 = self.f_hs_722(((self.g_i_5143.get() as f64) * 1.37)); l_g_NZ_4951.set(t0, t1); };
            self.g_i_5143.set(self.g_i_5143.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_h_853(&self, a_6062: i64, b_6063: i64, p_6055: i64, s_6056: i64) -> f64 {
        return self.f_hs_831_0((((((((a_6062 as f64) % (p_6055 as f64)) + (p_6055 as f64)) % (p_6055 as f64)) * 7.13) + ((b_6063 as f64) * 57.7)) + (s_6056 as f64)));
    }

    fn f_n2_852(&self, x_6053: f64, y_6054: f64, p_6055: i64, s_6056: i64) -> f64 {
        let mut i_6057: i64 = 0;
        let mut j_6058: i64 = 0;
        let mut f_6059: f64 = f64::NAN;
        let mut g_6060: f64 = f64::NAN;
        let mut f_2_8790: f64 = f64::NAN;
        let mut g_2_8791: f64 = f64::NAN;
        i_6057 = i64f(m::floor(x_6053));
        j_6058 = i64f(m::floor(y_6054));
        f_6059 = (x_6053 - (i_6057 as f64));
        g_6060 = (y_6054 - (j_6058 as f64));
        f_2_8790 = ((f_6059 * f_6059) * (3.0 - (2.0 * f_6059)));;
        g_2_8791 = ((g_6060 * g_6060) * (3.0 - (2.0 * g_6060)));;
        return self.f_lerp_829(self.f_lerp_829(self.f_h_853(i_6057, j_6058, p_6055, s_6056), self.f_h_853((i_6057 + 1), j_6058, p_6055, s_6056), f_2_8790), self.f_lerp_829(self.f_h_853(i_6057, (j_6058 + 1), p_6055, s_6056), self.f_h_853((i_6057 + 1), (j_6058 + 1), p_6055, s_6056), f_2_8790), g_2_8791);
    }

    fn f_anon_855(&self) {
        let l_g_SUN_5800 = self.g_SUN_5800.sl();
        let l_g_MOON_5801 = self.g_MOON_5801.sl();
        let l_g_LACE_5803 = self.g_LACE_5803.sl();
        let l_g_RK_5804 = self.g_RK_5804.sl();
        let mut x_6064: i64 = 0;
        let mut y_6065: i64 = 0;
        let mut d_6066: f64 = f64::NAN;
        let mut j_6067: i64 = 0;
        let mut y_2_8792: i64 = 0;
        let mut y_3_8793: i64 = 0;
        let mut x_3_8795: i64 = 0;
        let mut x_4_8796: i64 = 0;
        let mut x_5_8797: i64 = 0;
        let mut d_2_8798: f64 = f64::NAN;
        let mut d_4_8800: f64 = f64::NAN;
        y_6065 = 0;;
        'l1: while (y_6065 < 64) {
            x_6064 = 0;;
            'l2: while (x_6064 < 128) {
                d_6066 = m::sqrt(((((x_6064 - 73) * (x_6064 - 73)) as f64) + ((((y_6065 - 42) * (y_6065 - 42)) as f64) * 1.3)));;
                l_g_SUN_5800.set(((y_6065 * 128) + x_6064), m::pow(m::max(0.0, (1.0 - (d_6066 / 46.0))), 1.4));;
                d_2_8798 = m::sqrt((((((x_6064 - 63) * (x_6064 - 63)) as f64) * 0.6) + (((y_6065 - 21) * (y_6065 - 21)) as f64)));;
                l_g_MOON_5801.set(((y_6065 * 128) + x_6064), m::pow(m::max(0.0, (1.0 - (d_2_8798 / 66.0))), 1.2));;
                x_6064 = x_6064 + 1;
            }
            y_6065 = y_6065 + 1;
        }
        x_3_8795 = 0;;
        'l3: while (x_3_8795 < 128) {
            let _ = self.g_SHORE_5802.clone().push(((if ((x_3_8795 < 22) || (x_3_8795 > 78)) { 0 } else { ((1 + (if (self.f_hs_831_0(((i64f(m::floor(((x_3_8795 as f64) / 3.0))) as f64) * 3.7)) > 0.45) { 1 } else { 0 })) + (if ((((x_3_8795 % 13) > 3) && ((x_3_8795 % 13) < 8)) && (x_3_8795 < 68)) { 1 } else { 0 })) }) as f64));
            x_3_8795 = x_3_8795 + 1;
        }
        y_2_8792 = 0;;
        'l4: while (y_2_8792 < 16) {
            x_4_8796 = 0;;
            'l5: while (x_4_8796 < 128) {
                d_4_8800 = ((0.62 * self.f_n2_852(((x_4_8796 as f64) / 8.0), ((y_2_8792 as f64) / 2.6), 16, 3)) + (0.38 * self.f_n2_852(((x_4_8796 as f64) / 4.0), ((y_2_8792 as f64) / 1.6), 32, 9)));;
                l_g_LACE_5803.set(((y_2_8792 * 128) + x_4_8796), (1.0 - m::min(1.0, (m::abs((d_4_8800 - 0.5)) * 4.6))));;
                x_4_8796 = x_4_8796 + 1;
            }
            y_2_8792 = y_2_8792 + 1;
        }
        self.f_fp_839(&self.g_RK_5804, &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![-2.0, 37.0]), Arr::<f64>::of(vec![2.0, 37.0]), Arr::<f64>::of(vec![2.0, 36.0]), Arr::<f64>::of(vec![14.0, 36.0]), Arr::<f64>::of(vec![15.0, 35.0]), Arr::<f64>::of(vec![24.0, 35.0]), Arr::<f64>::of(vec![25.0, 38.0]), Arr::<f64>::of(vec![29.0, 38.6]), Arr::<f64>::of(vec![30.0, 42.0]), Arr::<f64>::of(vec![35.0, 43.0]), Arr::<f64>::of(vec![35.6, 47.0]), Arr::<f64>::of(vec![37.0, 49.0]), Arr::<f64>::of(vec![41.0, 50.0]), Arr::<f64>::of(vec![42.0, 54.0]), Arr::<f64>::of(vec![40.0, 58.0]), Arr::<f64>::of(vec![42.0, 66.0]), Arr::<f64>::of(vec![-2.0, 66.0])]), 14, f64::NAN);
        (Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![-2.0, 40.0]), Arr::<f64>::of(vec![3.0, 38.0]), Arr::<f64>::of(vec![5.0, 42.0]), Arr::<f64>::of(vec![3.0, 48.0]), Arr::<f64>::of(vec![5.0, 55.0]), Arr::<f64>::of(vec![4.0, 66.0]), Arr::<f64>::of(vec![-2.0, 66.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![8.0, 41.0]), Arr::<f64>::of(vec![12.0, 39.0]), Arr::<f64>::of(vec![13.0, 45.0]), Arr::<f64>::of(vec![11.0, 50.0]), Arr::<f64>::of(vec![14.0, 56.0]), Arr::<f64>::of(vec![13.0, 66.0]), Arr::<f64>::of(vec![7.0, 66.0]), Arr::<f64>::of(vec![9.0, 50.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![18.0, 39.0]), Arr::<f64>::of(vec![22.0, 37.6]), Arr::<f64>::of(vec![24.0, 41.0]), Arr::<f64>::of(vec![22.0, 47.0]), Arr::<f64>::of(vec![24.0, 54.0]), Arr::<f64>::of(vec![22.0, 66.0]), Arr::<f64>::of(vec![16.0, 66.0]), Arr::<f64>::of(vec![19.0, 52.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![25.0, 41.0]), Arr::<f64>::of(vec![29.0, 41.0]), Arr::<f64>::of(vec![29.4, 46.0]), Arr::<f64>::of(vec![28.0, 52.0]), Arr::<f64>::of(vec![30.0, 58.0]), Arr::<f64>::of(vec![29.0, 66.0]), Arr::<f64>::of(vec![25.0, 66.0]), Arr::<f64>::of(vec![26.0, 52.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![31.0, 45.0]), Arr::<f64>::of(vec![35.0, 45.0]), Arr::<f64>::of(vec![35.0, 50.0]), Arr::<f64>::of(vec![36.0, 53.0]), Arr::<f64>::of(vec![35.0, 66.0]), Arr::<f64>::of(vec![32.0, 66.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![38.0, 54.0]), Arr::<f64>::of(vec![42.0, 53.6]), Arr::<f64>::of(vec![40.0, 58.0]), Arr::<f64>::of(vec![41.0, 66.0]), Arr::<f64>::of(vec![37.0, 66.0])])])).for_each(|b0_: Arr<Arr<f64>>, b1_: i64| { let mut o_6069: Arr<Arr<f64>> = b0_;         self.f_fp_839(&self.g_RK_5804, &o_6069, 13, 14.0);
 });
        (Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![3.0, 37.0]), Arr::<f64>::of(vec![14.0, 37.0]), Arr::<f64>::of(vec![14.0, 38.4]), Arr::<f64>::of(vec![10.0, 39.4]), Arr::<f64>::of(vec![4.0, 38.6])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![15.0, 35.0]), Arr::<f64>::of(vec![24.0, 35.0]), Arr::<f64>::of(vec![24.6, 37.6]), Arr::<f64>::of(vec![19.0, 37.6]), Arr::<f64>::of(vec![15.0, 38.6])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![5.6, 42.0]), Arr::<f64>::of(vec![8.0, 41.0]), Arr::<f64>::of(vec![8.4, 48.0]), Arr::<f64>::of(vec![6.0, 49.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![15.0, 41.0]), Arr::<f64>::of(vec![17.0, 40.0]), Arr::<f64>::of(vec![18.0, 49.0]), Arr::<f64>::of(vec![15.6, 52.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![24.0, 38.0]), Arr::<f64>::of(vec![29.6, 38.4]), Arr::<f64>::of(vec![30.0, 41.0]), Arr::<f64>::of(vec![25.0, 40.6])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![23.0, 47.0]), Arr::<f64>::of(vec![25.4, 45.0]), Arr::<f64>::of(vec![25.6, 54.0]), Arr::<f64>::of(vec![24.0, 55.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![30.0, 42.0]), Arr::<f64>::of(vec![35.4, 43.0]), Arr::<f64>::of(vec![35.4, 45.0]), Arr::<f64>::of(vec![30.4, 45.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![29.6, 48.0]), Arr::<f64>::of(vec![31.6, 47.0]), Arr::<f64>::of(vec![32.0, 58.0]), Arr::<f64>::of(vec![30.0, 58.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![36.0, 49.0]), Arr::<f64>::of(vec![41.0, 50.4]), Arr::<f64>::of(vec![41.6, 53.6]), Arr::<f64>::of(vec![37.0, 53.4])])])).for_each(|b0_: Arr<Arr<f64>>, b1_: i64| { let mut o_6070: Arr<Arr<f64>> = b0_;         self.f_fp_839(&self.g_RK_5804, &o_6070, 15, 14.0);
 });
        x_5_8797 = 0;;
        'l6: while (x_5_8797 < 44) {
            y_3_8793 = 1;;
            'l7: while (y_3_8793 < 64) {
                if ((l_g_RK_5804.geti(((y_3_8793 * 128) + x_5_8797)) != 0) && !(l_g_RK_5804.geti((((y_3_8793 - 1) * 128) + x_5_8797)) != 0)) {
                    self.g_TOP_5805.set(x_5_8797, (y_3_8793 as f64));;
                    break 'l7;
                }
                y_3_8793 = y_3_8793 + 1;
            }
            x_5_8797 = x_5_8797 + 1;
        }
        j_6067 = 0;;
        'l8: while (j_6067 < self.g_RUN_5807.len()) {
            self.g_RUN_5807.at(j_6067).set(1, m::max((self.g_RUN_5807.at(j_6067).get(1) - 3.0), { let t0 = self.g_TOP_5805.getf(self.g_RUN_5807.at(j_6067).get(0)); if tr(t0) { t0 } else { 0.0 } }));;
            j_6067 = j_6067 + 1;
        }
    }

    fn f_anon_854(&self) {
        self.f_anon_855();
    }

    fn call2(&self, f_: u16) {
        match f_ {
            854 => { self.f_anon_854(); },
            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_372: i64, y_373: i64, c_374: [f64; 3], a_375: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_376: i64 = 0;
        let mut x_2_6561: i64 = 0;
        let mut y_2_6562: i64 = 0;
        let mut c_2_6563: [f64; 3] = <[f64; 3]>::u();
        x_2_6561 = x_372;;
        y_2_6562 = y_373;;
        if (((((x_2_6561 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6561 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6562 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6562 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6563 = self.f_C_1(c_374);;
        i_376 = (((y_2_6562 * 128) + x_2_6561) * 3);
        if (a_375.is_nan() || (a_375 >= 1.0)) {
            l_g_fb_5.set(i_376, c_2_6563[0]);;
            l_g_fb_5.set((i_376 + 1), c_2_6563[1]);;
            l_g_fb_5.set((i_376 + 2), c_2_6563[2]);;
        } else {
            if (a_375 > 0.0) {
                l_g_fb_5.seti(i_376, (i32f((((l_g_fb_5.geti(i_376) as f64) + ((c_2_6563[0] - (l_g_fb_5.geti(i_376) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 1), (i32f((((l_g_fb_5.geti((i_376 + 1)) as f64) + ((c_2_6563[1] - (l_g_fb_5.geti((i_376 + 1)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 2), (i32f((((l_g_fb_5.geti((i_376 + 2)) as f64) + ((c_2_6563[2] - (l_g_fb_5.geti((i_376 + 2)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1321: i64, y_1322: i64, col_1323: [f64; 3], a_1324: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1324 = a_1324;
        let mut x_2_6958: i64 = 0;
        let mut y_2_6959: i64 = 0;
        x_2_6958 = x_1321;;
        y_2_6959 = y_1322;;
        if ((((x_2_6958 < 0) || (y_2_6959 < 0)) || (x_2_6958 >= 128)) || (y_2_6959 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_6959 * 128) + x_2_6958)) != 0) {
            a_1324 = ((if a_1324.is_nan() { 1.0 } else { a_1324 }) * 0.5);;
        }
        self.f_px_20(x_2_6958, y_2_6959, col_1323, a_1324);
    }

    fn f_ebird_148(&self, x_1383: i64, y_1384: i64, up_1385: i64, col_1386: [f64; 3], a_1387: i64) {
        let mut d_1388: i64 = 0;
        d_1388 = (if (up_1385 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1383 - 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 - 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0(x_1383, y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
    }

    fn f_anon_914(&self, e_6510: &R<S1>) {
        let mut i_6511: i64 = 0;
        i_6511 = 0;
        'l1: while (i_6511 < 4) {
            self.f_ebird_148(i64f(m::round(((-8.0 + (e_6510.p_.get() * 84.0)) - ((i_6511 * 6) as f64)))), i64f(m::round(((30.0 - (e_6510.p_.get() * 24.0)) + (((i_6511 % 2) * 4) as f64)))), (i64f(m::floor(((e_6510.tt_.get() * 2.0) + ((i_6511 as f64) * 0.6)))) % 2), [255.0, 255.0, 255.0], 1);
            i_6511 = i_6511 + 1;
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            914 => { self.f_anon_914(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
