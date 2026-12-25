// Converted from the JS world "stormplain" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("stormplain.bin");
static BLOBS: [&[u8]; 13] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    wk_: JC<R<S5>>,
    sp9_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp9_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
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
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S6 {
    /// on pon td ct el cov fw wn stn fg pud cv ice sf tw lamp gp wp so lf lx ly bw bt bx tx tr fr live rs
    d: [Cell<f64>; 30],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    cx_: JC<Ta<f64>>,
    kb_: JC<Ta<f32>>,
    sb_: JC<Ta<f64>>,
    tb_: JC<R<S16>>,
    hd_: JC<R<S17>>,
    I_: JC<Ta<f64>>,
    dp_: JC<Arr<R<S18>>>,
    spl_: JC<Arr<Arr<f64>>>,
    sfr_: JC<R<S19>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), cx_: Ld::ld(r), kb_: Ld::ld(r), sb_: Ld::ld(r), tb_: Ld::ld(r), hd_: Ld::ld(r), I_: Ld::ld(r), dp_: Ld::ld(r), spl_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S6: [Sym; 30] = [Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(134), Sym(135), Sym(136), Sym(137), Sym(138), Sym(139), Sym(141), Sym(142), Sym(143), Sym(144), Sym(140), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223)];
#[inline] fn K_S6_(k: Sym) -> Option<usize> { match k.0 { 205 => Some(0), 206 => Some(1), 207 => Some(2), 208 => Some(3), 209 => Some(4), 134 => Some(5), 135 => Some(6), 136 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 141 => Some(11), 142 => Some(12), 143 => Some(13), 144 => Some(14), 140 => Some(15), 210 => Some(16), 211 => Some(17), 212 => Some(18), 213 => Some(19), 214 => Some(20), 215 => Some(21), 216 => Some(22), 217 => Some(23), 218 => Some(24), 219 => Some(25), 220 => Some(26), 221 => Some(27), 222 => Some(28), 223 => Some(29), _ => None } }
impl S6 {
    fn dg(&self, k: Sym) -> f64 { match K_S6_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S6_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S24>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S8 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S5>>,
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
    dw_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    clr_: Cell<f64>,
    sun_: Cell<f64>,
    moon_: Cell<f64>,
    shade_: Cell<f64>,
    tc_: JC<NMap<Arr<f64>>>,
    G_: JC<Arr<R<S13>>>,
    M_: JC<Arr<f64>>,
    A_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sc2_: JC<Arr<f64>>,
    shq_: JC<Arr<f64>>,
    gq_: JC<Arr<f64>>,
    sunq_: Cell<[f64; 3]>,
    moq_: Cell<[f64; 3]>,
    mo2_: Cell<[f64; 3]>,
    sta_: Cell<[f64; 3]>,
    stb_: Cell<[f64; 3]>,
    rq_: JC<Arr<f64>>,
    r1_: JC<Arr<f64>>,
    r2_: JC<Arr<f64>>,
    rd_: JC<Arr<f64>>,
    rd2_: JC<Arr<f64>>,
    wl_: JC<Arr<f64>>,
    tq_: JC<Arr<f64>>,
    tq2_: JC<Arr<f64>>,
    bmq_: JC<Arr<f64>>,
    dr9_: JC<Arr<f64>>,
    fq_: JC<Arr<Arr<f64>>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), clr_: Ld::ld(r), sun_: Ld::ld(r), moon_: Ld::ld(r), shade_: Ld::ld(r), tc_: Ld::ld(r), G_: Ld::ld(r), M_: Ld::ld(r), A_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), sc2_: Ld::ld(r), shq_: Ld::ld(r), gq_: Ld::ld(r), sunq_: Ld::ld(r), moq_: Ld::ld(r), mo2_: Ld::ld(r), sta_: Ld::ld(r), stb_: Ld::ld(r), rq_: Ld::ld(r), r1_: Ld::ld(r), r2_: Ld::ld(r), rd_: Ld::ld(r), rd2_: Ld::ld(r), wl_: Ld::ld(r), tq_: Ld::ld(r), tq2_: Ld::ld(r), bmq_: Ld::ld(r), dr9_: Ld::ld(r), fq_: Ld::ld(r) } } }
pub struct S10 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S11 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 3] = [Sym(224), Sym(225), Sym(226)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 224 => Some(0), 225 => Some(1), 226 => Some(2), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S13 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S14 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 12] = [Sym(133), Sym(227), Sym(228), Sym(229), Sym(230), Sym(132), Sym(231), Sym(232), Sym(233), Sym(131), Sym(234), Sym(130)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 227 => Some(1), 228 => Some(2), 229 => Some(3), 230 => Some(4), 132 => Some(5), 231 => Some(6), 232 => Some(7), 233 => Some(8), 131 => Some(9), 234 => Some(10), 130 => Some(11), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    d_: JC<Ta<f32>>,
    v_: JC<Arr<Ta<f32>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S16 {
    on_: Cell<bool>,
    x_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { on_: Ld::ld(r), x_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S17 {
    on_: Cell<bool>,
    x_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { on_: Ld::ld(r), x_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S18 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S19 {
    m_: JC<R<S21>>,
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S21 {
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
    en_: JC<Arr<R<S22>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S22 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S23 {
    /// h b d l
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 4] = [Sym(106), Sym(100), Sym(102), Sym(110)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 100 => Some(1), 102 => Some(2), 110 => Some(3), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S11>,
    g_SKY_KEYS_85: Arr<R<S12>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S7>,
    g_DATA_3700: Arr<R<S2>>,
    g_MAPS_3705: Arr<R<S1>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_IX_6464: R<S14>,
    g_PAL_6466: Arr<Arr<Arr<[f64; 3]>>>,
    g_NV_6471: JC<Ta<f32>>,
    g_CA_6474: Arr<R<S15>>,
    g_CB_6475: Arr<R<S15>>,
    g_LIT_6478: Arr<[f64; 2]>,
    g_SPA_6484: Arr<f64>,
    g_SPB_6485: Arr<f64>,
    g_FLT_6486: Arr<[f64; 4]>,
    g_SHW_6490: Arr<f64>,
    g_MW_6504: JC<Ta<u8>>,
    g_OA_6506: Ta<f64>,
    g_OB_6507: Ta<f64>,
    g_ACT9_6508: Ta<i32>,
    g_DR9_6509: Ta<f64>,
    g_VR9_6510: Ta<f64>,
    g_AR9_6511: Ta<f64>,
    g_PR9_6512: Ta<i16>,
    g_PS9_6513: Ta<i16>,
    g_FR9_6514: Ta<f64>,
    g_TIER_6517: Arr<[f64; 6]>,
    g_VEIL_6520: Arr<[f64; 4]>,
    g_RBQ_6524: Arr<[f64; 3]>,
    g_GR_6527: JC<Ta<f32>>,
    g_GA_6528: JC<Ta<f32>>,
    g_GB_6529: JC<Ta<f32>>,
    g_GN_6530: JC<Ta<f32>>,
    g_GF_6531: JC<Ta<f32>>,
    g_GU_6532: JC<Ta<f32>>,
    g_GZ_6533: JC<Ta<f32>>,
    g_GC_6534: JC<Ta<f32>>,
    g_SHT_6535: JC<Ta<f32>>,
    g_CAR_6541: Arr<[f64; 3]>,
    g_POL_6544: Arr<[f64; 3]>,
    g_FEN_6551: Arr<[f64; 5]>,
    g_STM_6553: Arr<[f64; 5]>,
    g_TWD_6557: Arr<Arr<Sym>>,
    g_BI9_6559: Arr<Arr<Arr<Sym>>>,
    g_HDP_6560: Arr<[f64; 3]>,
    g_TUM_6564: Arr<f64>,
    g_HER_6565: Arr<f64>,
    g_RATE_6566: Arr<f64>,
    g_KIND_6567: Arr<f64>,
    g_SLN_6568: [f64; 6],
    g_VEL_6569: [f64; 6],
    g_PUD_6574: Arr<[f64; 3]>,
    g_COV_6577: Arr<f64>,
    g_FWS_6578: Arr<f64>,
    g_WIN_6579: Arr<f64>,
    g_LMP_6580: Arr<f64>,
    g_CLR_6581: Arr<f64>,
    g_MOO_6582: Arr<f64>,
    g_SUV_6583: Arr<f64>,
    g_SFT_6584: Arr<f64>,
    g_DL_6587: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "stormplain";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_IX_6464: Ld::ld(r), g_PAL_6466: Ld::ld(r), g_NV_6471: Ld::ld(r), g_CA_6474: Ld::ld(r), g_CB_6475: Ld::ld(r), g_LIT_6478: Ld::ld(r), g_SPA_6484: Ld::ld(r), g_SPB_6485: Ld::ld(r), g_FLT_6486: Ld::ld(r), g_SHW_6490: Ld::ld(r), g_MW_6504: Ld::ld(r), g_OA_6506: Ld::ld(r), g_OB_6507: Ld::ld(r), g_ACT9_6508: Ld::ld(r), g_DR9_6509: Ld::ld(r), g_VR9_6510: Ld::ld(r), g_AR9_6511: Ld::ld(r), g_PR9_6512: Ld::ld(r), g_PS9_6513: Ld::ld(r), g_FR9_6514: Ld::ld(r), g_TIER_6517: Ld::ld(r), g_VEIL_6520: Ld::ld(r), g_RBQ_6524: Ld::ld(r), g_GR_6527: Ld::ld(r), g_GA_6528: Ld::ld(r), g_GB_6529: Ld::ld(r), g_GN_6530: Ld::ld(r), g_GF_6531: Ld::ld(r), g_GU_6532: Ld::ld(r), g_GZ_6533: Ld::ld(r), g_GC_6534: Ld::ld(r), g_SHT_6535: Ld::ld(r), g_CAR_6541: Ld::ld(r), g_POL_6544: Ld::ld(r), g_FEN_6551: Ld::ld(r), g_STM_6553: Ld::ld(r), g_TWD_6557: Ld::ld(r), g_BI9_6559: Ld::ld(r), g_HDP_6560: Ld::ld(r), g_TUM_6564: Ld::ld(r), g_HER_6565: Ld::ld(r), g_RATE_6566: Ld::ld(r), g_KIND_6567: Ld::ld(r), g_SLN_6568: Ld::ld(r), g_VEL_6569: Ld::ld(r), g_PUD_6574: Ld::ld(r), g_COV_6577: Ld::ld(r), g_FWS_6578: Ld::ld(r), g_WIN_6579: Ld::ld(r), g_LMP_6580: Ld::ld(r), g_CLR_6581: Ld::ld(r), g_MOO_6582: Ld::ld(r), g_SUV_6583: Ld::ld(r), g_SFT_6584: Ld::ld(r), g_DL_6587: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1023(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_1022(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
    }

    fn f_bit_593(&self, c_3772: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut q_3773: i64 = 0;
        let mut b_3774: i64 = 0;
        let mut r_3775: i64 = 0;
        q_3773 = P_3762.geti(c_3772);
        b_3774 = (i64f(m::floor(((rng_3759.get() as f64) / 2048.0))) * q_3773);
        if (code_3760.get() < (b_3774 as f64)) {
            rng_3759.set(b_3774);;
            P_3762.seti(c_3772, (q_3773 + (i32i((2048 - q_3773)) >> (4 & 31))));;
            r_3775 = 0;;
        } else {
            code_3760.set((code_3760.get() - (b_3774 as f64)));;
            rng_3759.set((rng_3759.get() - b_3774));;
            P_3762.seti(c_3772, (q_3773 - (i32i(q_3773) >> (4 & 31))));;
            r_3775 = 1;;
        }
        'l1: while (rng_3759.get() < 16777216) {
            rng_3759.set((rng_3759.get() * 256));;
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3775;
    }

    fn f_sym_594(&self, c_3776: i64, n_3777: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut m_3778: i64 = 0;
        let mut i_3779: i64 = 0;
        m_3778 = 1;
        i_3779 = 0;;
        'l1: while (i_3779 < n_3777) {
            m_3778 = (i32i(i32i(i32i(m_3778) << (1 & 31))) | i32i(self.f_bit_593((c_3776 + m_3778), &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761)));;
            i_3779 = i_3779 + 1;
        }
        return (m_3778 - i32i(i32i(1) << (n_3777 & 31)));
    }

    fn f_open_592(&self, n_3750: f64) -> R<S1> {
        let mut s_3751: Sym = Sym(0);
        let mut L_3752: NMap<f64> = <NMap<f64>>::u();
        let mut i_3753: i64 = 0;
        let mut x_3754: i64 = 0;
        let mut y_3755: i64 = 0;
        let mut B_3756: Arr<f64> = <Arr<f64>>::u();
        let mut v_3757: i64 = 0;
        let mut k_3758: i64 = 0;
        let rng_3759 = Cell::new(0);
        let code_3760 = Cell::new(f64::NAN);
        let at_3761 = Cell::new(0);
        let mut P_3762: Ta<u16> = <Ta<u16>>::u();
        let mut A_3763: Ta<u8> = <Ta<u8>>::u();
        let mut H_3764: Ta<u8> = <Ta<u8>>::u();
        let mut U_3765: Ta<u8> = <Ta<u8>>::u();
        let mut l_3766: i64 = 0;
        let mut u_3767: i64 = 0;
        let mut p_3768: i64 = 0;
        let mut a_3769: i64 = 0;
        let mut k_2_8484: i64 = 0;
        let mut k_3_8485: i64 = 0;
        let mut k_4_8486: i64 = 0;
        let mut i_2_8487: i64 = 0;
        let mut i_3_8488: i64 = 0;
        let mut i_4_8489: i64 = 0;
        let mut p_2_8494: i64 = 0;
        if self.g_MAPS_3705.getf(n_3750).some() {
            return self.g_MAPS_3705.getf(n_3750);
        }
        s_3751 = self.g_DATA_3700.atf(n_3750).b_.get();
        L_3752 = <NMap<f64>>::of();
        B_3756 = Arr::<f64>::of(vec![]);
        v_3757 = 0;
        k_3758 = 0;
        rng_3759.set(4294967295);
        code_3760.set(0.0);
        at_3761.set(1);
        P_3762 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3763 = Ta::<u8>::new(((148 * 40) as f64));
        H_3764 = Ta::<u8>::new(((148 * 40) as f64));
        U_3765 = Ta::<u8>::new(((148 * 40) as f64));
        i_3753 = 0;;
        'l1: while (i_3753 < 64) {
            L_3752.set((self.st.char_at(self.g_C64_3707, (i_3753 as f64)).0 as f64), (i_3753 as f64));;
            i_3753 = i_3753 + 1;
        }
        i_2_8487 = 0;;
        'l2: while (i_2_8487 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8487 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8487 = i_2_8487 + 1;
        }
        i_3_8488 = 0;;
        'l3: while (i_3_8488 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8488 = i_3_8488 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8489 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8489 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8489 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8489; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8489, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8489, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8484 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8489; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8484) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8485 = (H_3764.geti(i_4_8489) - p_3768);;
                    k_4_8486 = (if (k_3_8485 < (-1)) { 0 } else { (if (k_3_8485 < 0) { 1 } else { (if (k_3_8485 == 0) { 2 } else { (if (k_3_8485 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8494 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8489; let t6 = self.f_sym_594((4096 + (((p_2_8494 * 5) + k_4_8486) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S1 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_C_1(&self, h_318: [f64; 3]) -> [f64; 3] {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318;
    }

    fn f_lin9_6(&self, v_332: f64) -> f64 {
        let mut v_332 = v_332;
        v_332 = (v_332 / 255.0);;
        return (if (v_332 <= 0.04045) { (v_332 / 12.92) } else { m::pow(((v_332 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_338: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_338 >= 0.0) && (v_338 <= 255.0)) && (v_338 == (i64f(m::floor(v_338)) as f64))) { l_g_LIN9_17.getf(v_338) } else { self.f_lin9_6(v_338) });
    }

    fn f_toLab_11(&self, c_342: [f64; 3]) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_7338: [f64; 3] = <[f64; 3]>::u();
        c_2_7338 = self.f_C_1(c_342);;
        r_343 = self.f_lin_9(c_2_7338[0]);
        g_344 = self.f_lin_9(c_2_7338[1]);
        b_345 = self.f_lin_9(c_2_7338[2]);
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_353);
    }

    fn f_dlin_10(&self, v_339: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_340: i64 = 0;
        let mut i_341: i64 = 0;
        a_340 = 0;
        i_341 = 128;;
        'l1: while (i_341 >= 1) {
            if (v_339 >= l_g_DLI9_18.get(((a_340 + i_341) - 1))) {
                a_340 = (a_340 + i_341);;
            }
            i_341 = (i32i(i_341) >> (1 & 31));;
        }
        return a_340;
    }

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> [f64; 3] {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_7339: f64 = f64::NAN;
        let mut m_2_7340: f64 = f64::NAN;
        let mut s_2_7341: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7339 = ((l_350 * l_350) * l_350);;
        m_2_7340 = ((m_351 * m_351) * m_351);;
        s_2_7341 = ((s_352 * s_352) * s_352);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7339) - (3.3077115913 * m_2_7340)) + (0.2309699292 * s_2_7341))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7339) + (2.6097574011 * m_2_7340)) - (0.3413193965 * s_2_7341))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7339) - (0.7034186147 * m_2_7340)) + (1.707614701 * s_2_7341))) as f64)];
    }

    fn f_mixLab_14(&self, a_354: [f64; 3], b_355: [f64; 3], t_356: f64) -> [f64; 3] {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(a_354);
        B_358 = self.f_labOf_13(b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<[f64; 3]> {
        let mut k_719: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut i_720: i64 = 0;
        let mut t_721: f64 = f64::NAN;
        k_719 = self.g_SKY_KEYS_85.clone();
        if (el_718 <= k_719.at(0).e_.get()) {
            return k_719.at(0).c_.get();
        }
        if (el_718 >= k_719.at((k_719.len() - 1)).e_.get()) {
            return k_719.at((k_719.len() - 1)).c_.get();
        }
        i_720 = 1;;
        'l1: while (i_720 < k_719.len()) {
            if (el_718 <= k_719.at(i_720).e_.get()) {
                t_721 = ((el_718 - k_719.at((i_720 - 1)).e_.get()) / (k_719.at(i_720).e_.get() - k_719.at((i_720 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_722: f64 = b0_;         return self.f_mixLab_14(k_719.at((i_720 - 1)).c_.r().getf(n_722), k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S10> = <R<S10>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(130));
        if (s_818.el_.get().is_nan()) {
            s_818.el_.set(T_819.el_.get());;
            s_818.bx_.set(T_819.bx_.get());;
            s_818.by_.set(T_819.by_.get());;
        }
        kk_823 = (1.0 - m::exp(((-dt_820) * 1.3)));
        {  let t4 = s_818.el_.get(); let t5 = (t4 + ((T_819.el_.get() - s_818.el_.get()) * kk_823)); s_818.el_.set(t5);  };
        {  let t6 = s_818.bx_.get(); let t7 = (t6 + ((T_819.bx_.get() - s_818.bx_.get()) * kk_823)); s_818.bx_.set(t7);  };
        {  let t8 = s_818.by_.get(); let t9 = (t8 + ((T_819.by_.get() - s_818.by_.get()) * kk_823)); s_818.by_.set(t9);  };
        {  let t10 = s_818.wind_.get(); let t11 = (t10 + ((o_817.wind_.get() - s_818.wind_.get()) * (1.0 - m::exp(((-dt_820) * 0.8))))); s_818.wind_.set(t11);  };
        wf_824 = (s_818.wind_.get() / 40.0);
        {  let t12 = s_818.dr_.get(); let t13 = (t12 + (dt_820 * (0.9 + (s_818.wind_.get() * 0.35)))); s_818.dr_.set(t13);  };
        {  let t14 = s_818.sw_.get(); let t15 = (t14 + (dt_820 * (0.7 + (wf_824 * 3.0)))); s_818.sw_.set(t15);  };
        if (storm_822 && (self.rng.next() < (dt_820 * 0.45))) {
            s_818.fl_.set(1.0);;
            s_818.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_818.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_818.fl_.set(m::max(0.0, (s_818.fl_.get() - (dt_820 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(132)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), clr_: Cell::new(f64::NAN), sun_: Cell::new(f64::NAN), moon_: Cell::new(f64::NAN), shade_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), G_: JC::new(<Arr<R<S13>>>::u()), M_: JC::new(<Arr<f64>>::u()), A_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sc2_: JC::new(<Arr<f64>>::u()), shq_: JC::new(<Arr<f64>>::u()), gq_: JC::new(<Arr<f64>>::u()), sunq_: Cell::new(<[f64; 3]>::u()), moq_: Cell::new(<[f64; 3]>::u()), mo2_: Cell::new(<[f64; 3]>::u()), sta_: Cell::new(<[f64; 3]>::u()), stb_: Cell::new(<[f64; 3]>::u()), rq_: JC::new(<Arr<f64>>::u()), r1_: JC::new(<Arr<f64>>::u()), r2_: JC::new(<Arr<f64>>::u()), rd_: JC::new(<Arr<f64>>::u()), rd2_: JC::new(<Arr<f64>>::u()), wl_: JC::new(<Arr<f64>>::u()), tq_: JC::new(<Arr<f64>>::u()), tq2_: JC::new(<Arr<f64>>::u()), bmq_: JC::new(<Arr<f64>>::u()), dr9_: JC::new(<Arr<f64>>::u()), fq_: JC::new(<Arr<Arr<f64>>>::u()) }) };
    }

    fn f_pn_946(&self, x_6595: f64, y_6596: f64, p_6597: i64) -> f64 {
        let mut i_6598: i64 = 0;
        let mut j_6599: i64 = 0;
        let mut f_6600: f64 = f64::NAN;
        let mut g_6601: f64 = f64::NAN;
        let mut a_6602: f64 = f64::NAN;
        let mut b_6603: i64 = 0;
        let mut u_6604: f64 = f64::NAN;
        let mut v_6605: f64 = f64::NAN;
        let mut i_2_9444: f64 = f64::NAN;
        let mut j_2_9445: i64 = 0;
        let mut f_2_9446: f64 = f64::NAN;
        let mut g_2_9447: f64 = f64::NAN;
        i_6598 = i64f(m::floor(x_6595));
        j_6599 = i64f(m::floor(y_6596));
        f_6600 = (x_6595 - (i_6598 as f64));
        g_6601 = (y_6596 - (j_6599 as f64));
        f_2_9446 = ((f_6600 * f_6600) * (3.0 - (2.0 * f_6600)));;
        g_2_9447 = ((g_6601 * g_6601) * (3.0 - (2.0 * g_6601)));;
        i_2_9444 = ((((i_6598 as f64) % (p_6597 as f64)) + (p_6597 as f64)) % (p_6597 as f64));;
        a_6602 = ((i_2_9444 + 1.0) % (p_6597 as f64));;
        b_6603 = i32i(i32i((i32i((j_6599 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9445 = i32i(i32i((i32i(j_6599) & i32i(63))) << (6 & 31));;
        u_6604 = self.g_NV_6471.r().getf(((j_2_9445 as f64) + i_2_9444));;
        v_6605 = self.g_NV_6471.r().getf(((b_6603 as f64) + i_2_9444));;
        u_6604 = (u_6604 + ((self.g_NV_6471.r().getf(((j_2_9445 as f64) + a_6602)) - u_6604) * f_2_9446));;
        v_6605 = (v_6605 + ((self.g_NV_6471.r().getf(((b_6603 as f64) + a_6602)) - v_6605) * f_2_9446));;
        return (u_6604 + ((v_6605 - u_6604) * g_2_9447));
    }

    fn f_rl_985(&self, y_6960: i64) -> f64 {
        return (58.0 - ((38.0 * ((y_6960 as f64) - 44.6)) / 18.4));
    }

    fn f_rr_986(&self, y_6961: i64) -> f64 {
        return (58.0 - ((9.0 * ((y_6961 as f64) - 44.6)) / 18.4));
    }

    fn f_n2_947_0(&self, x_6606: f64, y_6607: f64) -> f64 {
        return self.f_pn_946(x_6606, y_6607, 64);
    }

    fn f_place_987(&self) {
        let mut x_6962: i64 = 0;
        let mut y_6963: i64 = 0;
        let mut i_6964: i64 = 0;
        let mut v_6965: f64 = f64::NAN;
        let mut a_6966: f64 = f64::NAN;
        let mut y_2_9657: i64 = 0;
        let mut x_3_9659: i64 = 0;
        if self.g_GR_6527.get().some() {
            return;
        }
        self.g_GR_6527.set((Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN));;
        self.g_GA_6528.set(Ta::<f32>::new(8192.0));;
        self.g_GB_6529.set(Ta::<f32>::new(8192.0));;
        self.g_GN_6530.set(Ta::<f32>::new(8192.0));;
        self.g_GF_6531.set(Ta::<f32>::new(8192.0));;
        self.g_GU_6532.set(Ta::<f32>::new(8192.0));;
        self.g_GZ_6533.set(Ta::<f32>::new(8192.0));;
        self.g_GC_6534.set(Ta::<f32>::new(8192.0));;
        self.g_SHT_6535.set(Ta::<f32>::new(16384.0));;
        y_6963 = 0;;
        'l1: while (y_6963 < 64) {
            x_6962 = 0;;
            'l2: while (x_6962 < 256) {
                { let t0 = self.g_SHT_6535.get(); let t1 = ((y_6963 * 256) + x_6962); let t2 = ((self.f_pn_946(((x_6962 as f64) / 16.0), ((y_6963 as f64) / 8.0), 16) * 0.72) + (self.f_pn_946((((x_6962 as f64) / 6.4) + 3.0), (((y_6963 as f64) / 4.0) + 5.0), 40) * 0.28)); t0.set(t1, t2); };
                x_6962 = x_6962 + 1;
            }
            y_6963 = y_6963 + 1;
        }
        y_2_9657 = 45;;
        'l3: while (y_2_9657 < 64) {
            x_3_9659 = 0;;
            'l4: while (x_3_9659 < 128) {
                i_6964 = ((y_2_9657 * 128) + x_3_9659);;
                v_6965 = (((y_2_9657 - 45) as f64) / 19.0);;
                { let t3 = self.g_GR_6527.get(); let t4 = i_6964; let t5 = ((((x_3_9659 as f64) + 0.5) - self.f_rl_985(y_2_9657)) / (self.f_rr_986(y_2_9657) - self.f_rl_985(y_2_9657))); t3.set(t4, t5); };
                self.g_GU_6532.r().set(i_6964, ((((x_3_9659 - 64) as f64) * (0.42 + (2.6 / ((y_2_9657 - 42) as f64)))) + 600.0));;
                self.g_GZ_6533.r().set(i_6964, (40.0 * m::log(((y_2_9657 - 42) as f64))));;
                { let t6 = self.g_GF_6531.get(); let t7 = i_6964; let t8 = self.f_clamp_2_0((1.0 - (((y_2_9657 - 45) as f64) / 5.0)), 0, 1); t6.set(t7, t8); };
                a_6966 = (((self.f_n2_947_0((self.g_GU_6532.r().get(i_6964) * 0.045), (self.g_GZ_6533.r().get(i_6964) * 0.07)) - 0.5) * 0.6) * (1.0 - (self.g_GF_6531.r().get(i_6964) * 0.7)));;
                self.g_GA_6528.r().set(i_6964, ((0.7 - (v_6965 * 0.36)) + a_6966));;
                self.g_GB_6529.r().set(i_6964, (((0.86 - (m::sqrt((((((x_3_9659 - 23) * (x_3_9659 - 23)) as f64) * 0.4) + ((((y_2_9657 - 45) * (y_2_9657 - 45)) * 3) as f64))) / 82.0)) + (a_6966 * 0.8)) - (v_6965 * 0.16)));;
                self.g_GN_6530.r().set(i_6964, (((0.78 - (m::abs((((x_3_9659 - 40) as f64) - (v_6965 * 10.0))) / 140.0)) - (v_6965 * 0.26)) + (a_6966 * 0.8)));;
                { let t9 = self.g_GC_6534.get(); let t10 = i_6964; let t11 = self.f_clamp_2_0((0.5 + ((((self.f_n2_947_0((self.g_GU_6532.r().get(i_6964) * 0.085), ((self.g_GZ_6533.r().get(i_6964) * 0.15) + 3.0)) * 0.75) + (self.f_n2_947_0((self.g_GU_6532.r().get(i_6964) * 0.2), (self.g_GZ_6533.r().get(i_6964) * 0.3)) * 0.25)) - 0.5) * 1.5)), 0, 1); t9.set(t10, t11); };
                x_3_9659 = x_3_9659 + 1;
            }
            y_2_9657 = y_2_9657 + 1;
        }
    }

    fn f_cmap_948(&self) -> R<S15> {
        return { let t0: Ta<f32> = (Ta::<f32>::new(((256 * 45) as f64))).fill(-1.0, f64::NAN, f64::NAN); let t1: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![(Ta::<f32>::new(((256 * 45) as f64))).fill(0.5, f64::NAN, f64::NAN), (Ta::<f32>::new(((256 * 45) as f64))).fill(0.5, f64::NAN, f64::NAN), (Ta::<f32>::new(((256 * 45) as f64))).fill(0.5, f64::NAN, f64::NAN)]); R::new(S15 { d_: JC::new(t0), v_: JC::new(t1) }) };
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_put_949_0(&self, m_6608: &R<S15>, x_6609: i64, y_6610: i64, d_6611: f64, a_6612: f64, b_6613: f64, c_6614: f64) {
        let mut i_6615: f64 = f64::NAN;
        if ((y_6610 < 0) || (y_6610 >= 45)) {
            return;
        }
        i_6615 = (((y_6610 * 256) + (((x_6609 % 256) + 256) % 256)) as f64);
        if (d_6611 <= m_6608.d_.r().getf(i_6615)) {
            return;
        }
        m_6608.d_.r().setf(i_6615, m::min(1.0, d_6611));;
        { let t0 = (m_6608.v_.r().get(0)); let t1 = i_6615; let t2 = self.f_clamp_2_1(a_6612, 0.02, 0.99); t0.setf(t1, t2); };
        { let t3 = (m_6608.v_.r().get(1)); let t4 = i_6615; let t5 = self.f_clamp_2_1(b_6613, 0.02, 0.99); t3.setf(t4, t5); };
        { let t6 = (m_6608.v_.r().get(2)); let t7 = i_6615; let t8 = self.f_clamp_2_1((if c_6614.is_nan() { a_6612 } else { c_6614 }), 0.02, 0.99); t6.setf(t7, t8); };
    }

    fn f_tail_953(&self, m_6662: &R<S15>, x0_6663: i64, y0_6664: i64, len_6665: i64, rise_6666: i64, wid_6667: f64, sd_6668: i64, hk_6669: f64) {
        let mut x_6670: i64 = 0;
        let mut y_6671: i64 = 0;
        let mut s_6672: f64 = f64::NAN;
        let mut ax_6673: f64 = f64::NAN;
        let mut w_6674: f64 = f64::NAN;
        let mut n_6675: f64 = f64::NAN;
        let mut d_6676: f64 = f64::NAN;
        let mut a_6677: f64 = f64::NAN;
        let mut t_6678: f64 = f64::NAN;
        let mut s_2_9486: f64 = f64::NAN;
        x_6670 = (x0_6663 - len_6665);;
        'l1: while (x_6670 <= (x0_6663 + 4)) {
            y_6671 = 0;;
            'l2: while (y_6671 < 45) {
                'c2: {
                    s_6672 = (((x0_6663 - x_6670) as f64) / (len_6665 as f64));;
                    if (s_6672 < (-0.04)) {
                        break 'c2;
                    }
                    s_2_9486 = m::max(0.0, s_6672);;
                    ax_6673 = (((y0_6664 as f64) - ((rise_6666 as f64) * m::pow(s_2_9486, 1.5))) + ((if hk_6669.is_nan() { 5.0 } else { hk_6669 }) * m::sq((m::max(0.0, (0.1 - s_2_9486)) * 10.0))));;
                    w_6674 = ((wid_6667 * (0.3 + (0.9 * m::pow(s_2_9486, 0.6)))) * (1.0 - (0.35 * s_2_9486)));;
                    n_6675 = (((y_6671 as f64) - ax_6673) / w_6674);;
                    if (m::abs(n_6675) > 1.4) {
                        break 'c2;
                    }
                    a_6677 = ((self.f_n2_947_0(((n_6675 * 2.6) + (sd_6668 as f64)), ((s_2_9486 * 2.2) + (sd_6668 as f64))) * 0.6) + (self.f_n2_947_0(((n_6675 * 5.2) + ((sd_6668 * 3) as f64)), ((s_2_9486 * 3.0) + 7.0)) * 0.4));;
                    d_6676 = (((((1.0 - m::abs(n_6675)) * 1.5) + (((a_6677 - 0.42) - (s_2_9486 * 0.36)) * 3.6)) - (m::max(0.0, (s_2_9486 - 0.72)) * 5.0)) - (if (hk_6669 == 0.0) { (m::max(0.0, (0.2 - s_2_9486)) * 9.0) } else { 0.0 }));;
                    t_6678 = (((0.98 - (s_2_9486 * 0.55)) - (m::max(0.0, n_6675) * 0.3)) + ((a_6677 - 0.5) * 0.5));;
                    self.f_put_949_0(&m_6662, x_6670, y_6671, (d_6676 * 1.4), t_6678, ((t_6678 * 0.9) + (m::max(0.0, n_6675) * 0.4)), t_6678);
                }
                y_6671 = y_6671 + 1;
            }
            x_6670 = x_6670 + 1;
        }
    }

    fn f_n2_947_1(&self, x_6606: f64, y_6607: i64) -> f64 {
        return self.f_pn_946(x_6606, (y_6607 as f64), 64);
    }

    fn f_mass_950(&self, m_6616: &R<S15>, L_6617: &Arr<[f64; 4]>, base_6618: i64, sd_6619: f64, A_6620: f64, dk_6621: f64) -> R<S15> {
        let mut x0_6622: f64 = f64::NAN;
        let mut x1_6623: f64 = f64::NAN;
        let mut y0_6624: f64 = f64::NAN;
        let mut i_6625: i64 = 0;
        let mut j_6626: i64 = 0;
        let mut w_6627: i64 = 0;
        let mut h_6628: i64 = 0;
        let mut x_6629: i64 = 0;
        let mut y_6630: i64 = 0;
        let mut X_6631: f64 = f64::NAN;
        let mut Y_6632: f64 = f64::NAN;
        let mut a_6633: f64 = f64::NAN;
        let mut b_6634: f64 = f64::NAN;
        let mut d_6635: f64 = f64::NAN;
        let mut s_6636: f64 = f64::NAN;
        let mut q_6637: f64 = f64::NAN;
        let mut D_6638: Ta<f32> = <Ta<f32>>::u();
        let mut Z_6639: Ta<f32> = <Ta<f32>>::u();
        let mut n_6640: i64 = 0;
        let mut g_6641: i64 = 0;
        let mut cx_6642: f64 = f64::NAN;
        let mut hw_6643: f64 = f64::NAN;
        let mut top_6644: f64 = f64::NAN;
        let mut u_6645: i64 = 0;
        let mut v_6646: i64 = 0;
        let mut wa_6647: f64 = f64::NAN;
        let mut wb_6648: f64 = f64::NAN;
        let mut wc_6649: f64 = f64::NAN;
        let mut wd_6650: f64 = f64::NAN;
        let mut b1_6651: f64 = f64::NAN;
        let mut gx_6652: f64 = f64::NAN;
        let mut gy_6653: f64 = f64::NAN;
        let mut r_6654: f64 = f64::NAN;
        let mut o_6655: Arr<f64> = <Arr<f64>>::u();
        let mut x0_2_9448: i64 = 0;
        let mut x1_2_9449: i64 = 0;
        let mut y0_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        let mut x_3_9453: i64 = 0;
        let mut u_3_9455: i64 = 0;
        let mut v_3_9457: i64 = 0;
        let mut d_3_9465: f64 = f64::NAN;
        let mut s_3_9467: f64 = f64::NAN;
        let mut a_3_9470: f64 = f64::NAN;
        let mut b_3_9472: f64 = f64::NAN;
        let mut q_3_9474: f64 = f64::NAN;
        let mut b1_2_9475: f64 = f64::NAN;
        x0_6622 = 999.0;
        x1_6623 = -999.0;
        y0_6624 = 99.0;
        g_6641 = 3;
        L_6617.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut p_6656: [f64; 4] = b0_;         x0_6622 = m::min(x0_6622, (p_6656[0] - p_6656[2]));;
        x1_6623 = m::max(x1_6623, (p_6656[0] + p_6656[2]));;
        y0_6624 = m::min(y0_6624, (p_6656[1] - p_6656[3]));;
 });
        cx_6642 = ((x0_6622 + x1_6623) / 2.0);
        hw_6643 = ((x1_6623 - x0_6622) / 2.0);
        top_6644 = m::max(y0_6624, -4.0);
        x0_2_9448 = i64f(m::floor((x0_6622 - 5.0)));;
        x1_2_9449 = i64f(m::ceil((x1_6623 + 5.0)));;
        y0_2_9450 = i64f(m::floor((y0_6624 - 4.0)));;
        w_6627 = ((x1_2_9449 - x0_2_9448) + 1);;
        h_6628 = ((base_6618 + 3) - y0_2_9450);;
        D_6638 = Ta::<f32>::new(((w_6627 * h_6628) as f64));;
        Z_6639 = Ta::<f32>::new(((w_6627 * h_6628) as f64));;
        y_6630 = 0;;
        'l1: while (y_6630 < h_6628) {
            x_6629 = 0;;
            'l2: while (x_6629 < w_6627) {
                u_6645 = (x_6629 + x0_2_9448);
                v_6646 = (y_6630 + y0_2_9450);
                wa_6647 = (self.f_n2_947_0(((((u_6645 as f64) * 0.12) + 3.0) + sd_6619), (((v_6646 as f64) * 0.13) + 9.0)) - 0.5);
                wb_6648 = (self.f_n2_947_0(((((u_6645 as f64) * 0.12) + 40.0) + sd_6619), (((v_6646 as f64) * 0.13) + 19.0)) - 0.5);
                wc_6649 = (self.f_n2_947_0(((((u_6645 as f64) * 0.34) + 11.0) + sd_6619), (((v_6646 as f64) * 0.36) + 5.0)) - 0.5);
                wd_6650 = (self.f_n2_947_0((((u_6645 as f64) * 0.62) + sd_6619), (((v_6646 as f64) * 0.62) + 31.0)) - 0.5);
                X_6631 = ((u_6645 as f64) + ((((wa_6647 * 6.0) + (wc_6649 * 2.6)) + wd_6650) * A_6620));;
                Y_6632 = ((v_6646 as f64) + ((((wb_6648 * 4.4) + (wc_6649 * 2.0)) + wd_6650) * A_6620));;
                d_6635 = -9.0;;
                s_6636 = 0.0;;
                i_6625 = 0;;
                'l3: while (i_6625 < L_6617.len()) {
                    a_6633 = ((X_6631 - L_6617.at(i_6625)[0]) / L_6617.at(i_6625)[2]);;
                    b_6634 = ((Y_6632 - L_6617.at(i_6625)[1]) / L_6617.at(i_6625)[3]);;
                    q_6637 = ((1.0 - m::sqrt(((a_6633 * a_6633) + (b_6634 * b_6634)))) * m::min(L_6617.at(i_6625)[2], (L_6617.at(i_6625)[3] * 1.3)));;
                    if (q_6637 > d_6635) {
                        s_6636 = d_6635;;
                        d_6635 = q_6637;;
                    } else {
                        if (q_6637 > s_6636) {
                            s_6636 = q_6637;;
                        }
                    }
                    i_6625 = i_6625 + 1;
                }
                if ((s_6636 > 0.0) && (d_6635 > 0.0)) {
                    d_6635 = (d_6635 + (m::min(d_6635, s_6636) * 0.25));;
                }
                b1_6651 = (self.f_n2_947_0(((((u_6645 as f64) * 0.2) + 21.0) + sd_6619), (((v_6646 as f64) * 0.21) + 3.0)) - 0.5);
                b1_2_9475 = m::sqrt((((b1_6651 * b1_6651) * 4.0) + 0.02));;
                d_6635 = (d_6635 + ((((b1_2_9475 * 2.6) - 1.0) * A_6620) * 0.8));;
                Z_6639.set(((y_6630 * w_6627) + x_6629), m::sqrt((m::max(0.0, d_6635) * 16.0)));;
                { let t0 = ((y_6630 * w_6627) + x_6629); let t1 = m::min(d_6635, ((((base_6618 - v_6646) as f64) + ((self.f_n2_947_1((((u_6645 as f64) * 0.11) + sd_6619), 3) - 0.5) * 0.9)) * 1.2)); D_6638.set(t0, t1); };
                x_6629 = x_6629 + 1;
            }
            y_6630 = y_6630 + 1;
        }
        y_2_9451 = 0;;
        'l4: while (y_2_9451 < h_6628) {
            x_3_9453 = 0;;
            'l5: while (x_3_9453 < w_6627) {
                'c5: {
                    n_6640 = ((y_2_9451 * w_6627) + x_3_9453);;
                    d_3_9465 = D_6638.get(n_6640);;
                    if (d_3_9465 < (-2.4)) {
                        break 'c5;
                    }
                    gx_6652 = ((Z_6639.get(((y_2_9451 * w_6627) + (w_6627 - 1).min((x_3_9453 + g_6641)))) - Z_6639.get(((y_2_9451 * w_6627) + 0.max((x_3_9453 - g_6641))))) * 0.1);
                    gy_6653 = ((Z_6639.get((((h_6628 - 1).min((y_2_9451 + g_6641)) * w_6627) + x_3_9453)) - Z_6639.get(((0.max((y_2_9451 - g_6641)) * w_6627) + x_3_9453))) * 0.1);
                    r_6654 = m::sqrt(((1.0 + (gx_6652 * gx_6652)) + (gy_6653 * gy_6653)));
                    o_6655 = Arr::<f64>::of(vec![]);
                    u_3_9455 = (x_3_9453 + x0_2_9448);;
                    v_3_9457 = (y_2_9451 + y0_2_9450);;
                    q_3_9474 = self.f_clamp_2_0((((v_3_9457 as f64) - top_6644) / m::max(3.0, ((base_6618 as f64) - top_6644))), 0, 1);;
                    a_3_9470 = (((u_3_9455 as f64) - cx_6642) / hw_6643);;
                    b_3_9472 = ((self.f_n2_947_0(((((u_3_9455 as f64) * 0.15) + 50.0) + sd_6619), ((v_3_9457 as f64) * 0.18)) - 0.5) * 0.2);;
                    j_6626 = 0;;
                    'l6: while (j_6626 < 3) {
                        s_3_9467 = (((gx_6652 * (-(self.g_LIT_6478.at(j_6626)[0]))) + (gy_6653 * (-(self.g_LIT_6478.at(j_6626)[1])))) / r_6654);;
                        o_6655.set(j_6626, (if (j_6626 == 1) { ((((0.42 + (s_3_9467 * 0.3)) - (a_3_9470 * 0.26)) + b_3_9472) + ((q_3_9474 - 0.5) * 0.2)) } else { ((((0.72 + (s_3_9467 * 0.32)) - (a_3_9470 * 0.17)) + b_3_9472) - ((q_3_9474 - 0.3) * dk_6621)) }));;
                        j_6626 = j_6626 + 1;
                    }
                    if (((base_6618 - v_3_9457) as f64) < m::max(1.2, (((base_6618 as f64) - top_6644) * 0.13))) {
                        o_6655.set(0, m::min(o_6655.get(0), 0.1));;
                        o_6655.set(2, m::min(o_6655.get(2), 0.1));;
                        o_6655.set(1, m::max(o_6655.get(1), (0.7 - (a_3_9470 * 0.25))));;
                    }
                    self.f_put_949_0(&m_6616, u_3_9455, v_3_9457, m::max((-0.94), d_3_9465), o_6655.get(0), o_6655.get(1), o_6655.get(2));
                }
                x_3_9453 = x_3_9453 + 1;
            }
            y_2_9451 = y_2_9451 + 1;
        }
        return m_6616.clone();
    }

    fn f_hsh_84_0(&self, n_795: i64) -> f64 {
        let mut n_2_7484: f64 = f64::NAN;
        n_2_7484 = (m::sin((((n_795 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7484 - (i64f(m::floor(n_2_7484)) as f64));
    }

    fn f_put_949_1(&self, m_6608: &R<S15>, x_6609: i64, y_6610: i64, d_6611: i64, a_6612: f64, b_6613: f64, c_6614: f64) {
        let mut i_6615: f64 = f64::NAN;
        if ((y_6610 < 0) || (y_6610 >= 45)) {
            return;
        }
        i_6615 = (((y_6610 * 256) + (((x_6609 % 256) + 256) % 256)) as f64);
        if ((d_6611 as f64) <= m_6608.d_.r().getf(i_6615)) {
            return;
        }
        m_6608.d_.r().setif(i_6615, 1.min(d_6611));;
        { let t0 = (m_6608.v_.r().get(0)); let t1 = i_6615; let t2 = self.f_clamp_2_1(a_6612, 0.02, 0.99); t0.setf(t1, t2); };
        { let t3 = (m_6608.v_.r().get(1)); let t4 = i_6615; let t5 = self.f_clamp_2_1(b_6613, 0.02, 0.99); t3.setf(t4, t5); };
        { let t6 = (m_6608.v_.r().get(2)); let t7 = i_6615; let t8 = self.f_clamp_2_1((if c_6614.is_nan() { a_6612 } else { c_6614 }), 0.02, 0.99); t6.setf(t7, t8); };
    }

    fn f_put_949_2(&self, m_6608: &R<S15>, x_6609: f64, y_6610: f64, d_6611: f64, a_6612: f64, b_6613: f64, c_6614: f64) {
        let mut i_6615: f64 = f64::NAN;
        if ((y_6610 < 0.0) || (y_6610 >= 45.0)) {
            return;
        }
        i_6615 = ((y_6610 * 256.0) + (((x_6609 % 256.0) + 256.0) % 256.0));
        if (d_6611 <= m_6608.d_.r().getf(i_6615)) {
            return;
        }
        m_6608.d_.r().setf(i_6615, m::min(1.0, d_6611));;
        { let t0 = (m_6608.v_.r().get(0)); let t1 = i_6615; let t2 = self.f_clamp_2_1(a_6612, 0.02, 0.99); t0.setf(t1, t2); };
        { let t3 = (m_6608.v_.r().get(1)); let t4 = i_6615; let t5 = self.f_clamp_2_1(b_6613, 0.02, 0.99); t3.setf(t4, t5); };
        { let t6 = (m_6608.v_.r().get(2)); let t7 = i_6615; let t8 = self.f_clamp_2_1((if c_6614.is_nan() { a_6612 } else { c_6614 }), 0.02, 0.99); t6.setf(t7, t8); };
    }

    fn f_drawn_954(&self, m_6679: &R<S15>, x0_6680: f64, y0_6681: f64, len_6682: f64, h_6683: f64, sd_6684: f64) {
        let mut x_6685: f64 = f64::NAN;
        let mut y_6686: f64 = f64::NAN;
        let mut s_6687: f64 = f64::NAN;
        let mut t_6688: f64 = f64::NAN;
        let mut u_6689: f64 = f64::NAN;
        let mut d_6690: f64 = f64::NAN;
        let mut a_6691: f64 = f64::NAN;
        let mut b_6692: f64 = f64::NAN;
        let mut q_6693: f64 = f64::NAN;
        x_6685 = (x0_6680 - 3.0);;
        'l1: while (x_6685 <= (x0_6680 + len_6682)) {
            y_6686 = m::max(0.0, ((y0_6681 - h_6683) - 3.0));;
            'l2: while (y_6686 <= (y0_6681 + 3.0)) {
                s_6687 = self.f_clamp_2_0(((x_6685 - x0_6680) / len_6682), 0, 1);;
                a_6691 = (((self.f_n2_947_0(((x_6685 * 0.07) + sd_6684), ((y_6686 * 0.42) + sd_6684)) * 0.6) + (self.f_n2_947_0(((x_6685 * 0.16) + sd_6684), (y_6686 * 0.8)) * 0.4)) - 0.5);;
                b_6692 = (self.f_n2_947_1(((x_6685 * 0.14) + (sd_6684 * 2.0)), 7) - 0.5);;
                t_6688 = (((h_6683 * m::pow(m::min(1.0, ((s_6687 * 4.5) + 0.1)), 0.75)) * m::pow((1.0 - s_6687), 1.15)) * ((1.1 + (b_6692 * 0.35)) + ((self.f_n2_947_1(((x_6685 * 0.3) + sd_6684), 17) - 0.5) * 0.3)));;
                u_6689 = ((y0_6681 - y_6686) - ((s_6687 * h_6683) * 0.25));;
                d_6690 = ((m::min((t_6688 - u_6689), ((u_6689 * 1.2) + 1.0)) + (a_6691 * (1.2 + (s_6687 * 9.0)))) - (m::max(0.0, (s_6687 - 0.75)) * 6.0));;
                q_6693 = self.f_clamp_2_0((u_6689 / m::max(1.0, t_6688)), 0, 1);;
                self.f_put_949_2(&m_6679, x_6685, y_6686, d_6690, ((((0.3 + (q_6693 * 0.62)) - (s_6687 * 0.34)) + (a_6691 * 0.35)) + (if (s_6687 < 0.12) { 0.12 } else { 0.0 })), (((0.86 - (q_6693 * 0.4)) - (s_6687 * 0.5)) + (a_6691 * 0.4)), f64::NAN);
                y_6686 = y_6686 + 1.0;
            }
            x_6685 = x_6685 + 1.0;
        }
    }

    fn f_smooth01_150_0(&self, p_1388: f64, a_1389: i64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / (b_1390 - (a_1389 as f64))), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_sheet_952(&self, f_6657: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>) -> R<S15> {
        let mut m_6658: R<S15> = <R<S15>>::u();
        let mut x_6659: i64 = 0;
        let mut y_6660: i64 = 0;
        let mut q_6661: Arr<f64> = <Arr<f64>>::u();
        m_6658 = self.f_cmap_948();
        y_6660 = 0;;
        'l1: while (y_6660 < 45) {
            x_6659 = 0;;
            'l2: while (x_6659 < 256) {
                q_6661 = (f_6657.f())(self, (x_6659 as f64), (y_6660 as f64));;
                self.f_put_949_0(&m_6658, x_6659, y_6660, q_6661.get(0), q_6661.get(1), (if (q_6661.get(2).is_nan()) { q_6661.get(1) } else { q_6661.get(2) }), q_6661.get(3));
                x_6659 = x_6659 + 1;
            }
            y_6660 = y_6660 + 1;
        }
        return m_6658.clone();
    }

    fn f_smooth01_150_1(&self, p_1388: f64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_smooth01_150_2(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_sky0_955(&self) {
        let mut m_6694: R<S15> = <R<S15>>::u();
        let mut P_6695: i64 = 0;
        let mut i_6696: i64 = 0;
        let mut j_6697: i64 = 0;
        let mut w_6698: f64 = f64::NAN;
        let mut X_6699: i64 = 0;
        let mut m_2_9502: R<S15> = <R<S15>>::u();
        let mut m_3_9503: R<S15> = <R<S15>>::u();
        let mut m_4_9504: R<S15> = <R<S15>>::u();
        let mut m_5_9505: R<S15> = <R<S15>>::u();
        let mut m_6_9506: R<S15> = <R<S15>>::u();
        let mut m_7_9507: R<S15> = <R<S15>>::u();
        let mut m_8_9508: R<S15> = <R<S15>>::u();
        let mut i_2_9509: i64 = 0;
        let mut j_3_9511: i64 = 0;
        if (self.g_CA_6474.len() != 0) {
            return;
        }
        P_6695 = 256;
        m_6694 = self.f_cmap_948();;
        self.f_tail_953(&m_6694, 124, 21, 96, 17, 6.5, 3, f64::NAN);
        self.f_tail_953(&m_6694, 74, 31, 62, 10, 4.2, 9, f64::NAN);
        self.f_tail_953(&m_6694, 126, 37, 50, 6, 3.0, 15, f64::NAN);
        self.f_tail_953(&m_6694, 214, 26, 74, 16, 6.0, 21, f64::NAN);
        self.f_tail_953(&m_6694, 236, 38, 46, 7, 3.0, 27, f64::NAN);
        self.g_CA_6474.set(0, m_6694.clone());;
        m_2_9502 = self.f_cmap_948();;
        let _ = self.f_mass_950(&m_2_9502, &Arr::<[f64; 4]>::of(vec![[84.0, 11.0, 13.0, 9.0], [97.0, 14.0, 14.0, 8.0], [72.0, 16.0, 12.0, 6.0], [112.0, 18.0, 12.0, 5.0], [90.0, 19.0, 26.0, 6.0]]), 22, 4.0, 1.0, 0.34);
        let _ = self.f_mass_950(&m_2_9502, &Arr::<[f64; 4]>::of(vec![[186.0, 11.0, 11.0, 6.0], [198.0, 14.0, 14.0, 6.0], [176.0, 16.0, 12.0, 4.4]]), 19, 21.0, 1.0, 0.34);
        let _ = self.f_mass_950(&m_2_9502, &Arr::<[f64; 4]>::of(vec![[238.0, 13.0, 8.0, 4.0], [246.0, 15.0, 8.0, 3.0]]), 18, 33.0, 0.7, 0.34);
        let _ = self.f_mass_950(&m_2_9502, &Arr::<[f64; 4]>::of(vec![[24.0, 12.0, 10.0, 6.0], [35.0, 15.0, 10.0, 5.0], [15.0, 16.0, 9.0, 3.6]]), 20, 47.0, 0.9, 0.34);
        self.g_CA_6474.set(1, m_2_9502.clone());;
        m_3_9503 = self.f_cmap_948();;
        (Arr::<[f64; 5]>::of(vec![[22.0, 27.5, 9.0, 4.4, 1.0], [88.0, 28.4, 10.0, 3.6, 2.0], [132.0, 27.4, 11.0, 5.0, 3.0], [188.0, 28.5, 9.0, 3.4, 4.0], [226.0, 27.6, 11.0, 4.4, 5.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_6700: [f64; 5] = b0_;         let _ = self.f_mass_950(&m_3_9503, &Arr::<[f64; 4]>::of(vec![[q_6700[0], q_6700[1], (q_6700[2] * 0.6), q_6700[3]], [(q_6700[0] + (q_6700[2] * 0.5)), (q_6700[1] + 1.6), (q_6700[2] * 0.6), (q_6700[3] * 0.66)], [(q_6700[0] - (q_6700[2] * 0.5)), (q_6700[1] + 2.0), (q_6700[2] * 0.6), (q_6700[3] * 0.5)]]), 31, (q_6700[4] * 7.0), 0.6, 0.34);
 });
        (Arr::<[f64; 2]>::of(vec![[8.0, 6.0], [40.0, 8.0], [66.0, 5.0], [101.0, 7.0], [120.0, 5.0], [150.0, 8.0], [176.0, 6.0], [205.0, 8.0], [240.0, 6.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6701: [f64; 2] = b0_; let mut j_6702: i64 = b1_;         let _ = self.f_mass_950(&m_3_9503, &Arr::<[f64; 4]>::of(vec![[q_6701[0], 35.0, (q_6701[1] * 0.7), 2.2], [(q_6701[0] + (q_6701[1] * 0.5)), 35.6, (q_6701[1] * 0.6), 1.5]]), 37, (((j_6702 * 5) + 50) as f64), 0.3, 0.3);
 });
        i_6696 = 0;;
        'l1: while (i_6696 < 17) {
            j_6697 = 0;
            w_6698 = (2.0 + (self.f_hsh_84_0((i_6696 * 3)) * 2.6));
            X_6699 = i64f(m::round((((i_6696 * 15) as f64) + (self.f_hsh_84_0(i_6696) * 7.0))));
            'l2: while ((j_6697 as f64) < (w_6698 * 2.0)) {
                self.f_put_949_1(&m_3_9503, (X_6699 + j_6697), 41, 1, 0.3, 0.7, 0.3);
                if ((j_6697 > 0) && ((j_6697 as f64) < (w_6698 * 1.6))) {
                    self.f_put_949_1(&m_3_9503, (X_6699 + j_6697), 40, 1, (0.85 - (((j_6697 as f64) / w_6698) * 0.2)), 0.5, 0.8);
                }
                j_6697 = j_6697 + 1;
            }
            i_6696 = i_6696 + 1;
        }
        self.g_CB_6475.set(1, m_3_9503.clone());;
        m_4_9504 = self.f_cmap_948();;
        (Arr::<[f64; 5]>::of(vec![[34.0, 17.0, 92.0, 11.0, 1.0], [4.0, 29.0, 58.0, 7.0, 2.0], [78.0, 35.0, 66.0, 6.0, 3.0], [146.0, 18.0, 96.0, 12.0, 4.0], [170.0, 33.0, 70.0, 7.0, 5.0], [40.0, 40.0, 40.0, 3.0, 6.0], [250.0, 40.0, 34.0, 3.0, 7.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_6703: [f64; 5] = b0_;         self.f_drawn_954(&m_4_9504, q_6703[0], q_6703[1], q_6703[2], q_6703[3], (q_6703[4] * 11.0));
 });
        self.g_CA_6474.set(2, m_4_9504.clone());;
        {  let t0 = self.f_sheet_952(&{ let P_6695 = P_6695.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut x_6704: f64 = a0_; let mut y_6705: f64 = a1_;         let mut u_6706: f64 = f64::NAN;
        let mut w_6707: f64 = f64::NAN;
        let mut s_6708: f64 = f64::NAN;
        let mut f_6709: f64 = f64::NAN;
        let mut t_6710: f64 = f64::NAN;
        let mut l_6711: f64 = f64::NAN;
        u_6706 = (46.0 / (56.0 - y_6705));
        w_6707 = ((((w_.f_pn_946(((x_6704 * 4.0) / (P_6695 as f64)), 2.0, 4) - 0.5) * 1.5) + ((w_.f_pn_946(((x_6704 * 14.0) / (P_6695 as f64)), ((y_6705 * 0.1) + 4.0), 14) - 0.5) * 0.7)) + ((w_.f_pn_946(((x_6704 * 44.0) / (P_6695 as f64)), (y_6705 * 0.4), 44) - 0.5) * 0.36));
        s_6708 = (((u_6706 * 2.1) + (w_6707 * 0.6)) + 0.3);
        f_6709 = (s_6708 - (i64f(m::floor(s_6708)) as f64));
        t_6710 = (if (f_6709 < 0.42) { w_.f_smooth01_150_0(f_6709, 0, 0.42) } else { (1.0 - m::pow(((f_6709 - 0.42) / 0.58), 1.3)) });
        l_6711 = (y_6705 / 45.0);
        return Arr::<f64>::of(vec![w_.f_clamp_2_1((((41.0 - y_6705) + ((w_.f_pn_946(((x_6704 * 12.0) / (P_6695 as f64)), 3.0, 12) - 0.5) * 5.0)) * 0.5), (-0.9), 1.0), m::min(((0.04 + (t_6710 * 0.72)) + (l_6711 * 0.2)), (if (y_6705 < 16.0) { 0.79 } else { 0.99 })), (0.04 + (t_6710 * (0.4 + ((0.7 * l_6711) * l_6711)))), (0.06 + (t_6710 * 0.7))]);
 } }); FnV::of(r_) }); self.g_CA_6474.set(3, t0); };
        m_5_9505 = self.f_cmap_948();;
        self.f_tail_953(&m_5_9505, 104, 19, 84, 8, 5.4, 43, 0.0);
        self.f_tail_953(&m_5_9505, 226, 16, 84, 9, 5.4, 51, 0.0);
        self.g_CA_6474.set(4, m_5_9505.clone());;
        {  let t1 = self.f_sheet_952(&{ let P_6695 = P_6695.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut x_6712: f64 = a0_; let mut y_6713: f64 = a1_;         let mut hem_6714: f64 = f64::NAN;
        let mut a_6715: f64 = f64::NAN;
        let mut q_6716: f64 = f64::NAN;
        let mut t_6717: f64 = f64::NAN;
        hem_6714 = (((16.0 + ((w_.f_pn_946(((x_6712 * 7.0) / (P_6695 as f64)), 2.0, 7) - 0.5) * 10.0)) + ((w_.f_pn_946(((x_6712 * 23.0) / (P_6695 as f64)), 5.0, 23) - 0.5) * 5.0)) + ((w_.f_pn_946(((x_6712 * 64.0) / (P_6695 as f64)), 9.0, 64) - 0.5) * 2.0));
        a_6715 = ((w_.f_pn_946(((((x_6712 + y_6713) * 5.0) / (P_6695 as f64)) + 3.0), (y_6713 * 0.11), 5) * 0.66) + (w_.f_pn_946((((x_6712 + (y_6713 * 2.0)) * 15.0) / (P_6695 as f64)), (y_6713 * 0.24), 15) * 0.34));
        q_6716 = (hem_6714 - y_6713);
        t_6717 = ((0.42 + ((a_6715 - 0.5) * 1.1)) - (0.34 * (1.0 - w_.f_smooth01_150_1(q_6716, 0, 6))));
        return Arr::<f64>::of(vec![q_6716, t_6717, (t_6717 + (0.55 * (1.0 - w_.f_smooth01_150_0(q_6716, (-1), 2.4))))]);
 } }); FnV::of(r_) }); self.g_CA_6474.set(5, t1); };
        {  let t2 = self.f_sheet_952(&{ let P_6695 = P_6695.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut x_6718: f64 = a0_; let mut y_6719: f64 = a1_;         let mut hem_6720: f64 = f64::NAN;
        let mut a_6721: f64 = f64::NAN;
        let mut b_6722: f64 = f64::NAN;
        let mut c_6723: f64 = f64::NAN;
        let mut q_6724: f64 = f64::NAN;
        hem_6720 = ((12.0 + ((w_.f_pn_946(((x_6718 * 4.0) / (P_6695 as f64)), 2.0, 4) - 0.5) * 9.0)) + ((w_.f_pn_946(((x_6718 * 19.0) / (P_6695 as f64)), 5.0, 19) - 0.5) * 4.0));
        a_6721 = w_.f_pn_946(((x_6718 * 6.0) / (P_6695 as f64)), ((y_6719 * 0.16) + 3.0), 6);
        b_6722 = w_.f_pn_946(((((x_6718 + (y_6719 * 0.1)) * 15.0) / (P_6695 as f64)) + 2.0), ((y_6719 * 0.02) + 8.0), 15);
        c_6723 = w_.f_pn_946(((((x_6718 + (y_6719 * 0.1)) * 40.0) / (P_6695 as f64)) + 2.0), ((y_6719 * 0.02) + 3.0), 40);
        q_6724 = w_.f_smooth01_150_2(y_6719, (hem_6720 - 1.0), (hem_6720 + 2.0));
        return Arr::<f64>::of(vec![1.0, (((0.14 + ((a_6721 - 0.5) * 0.5)) * (1.0 - q_6724)) + (q_6724 * (((0.44 + ((b_6722 - 0.5) * 0.4)) + ((c_6723 - 0.5) * 0.5)) + (0.04 * w_.f_smooth01_150_1(y_6719, 26, 44)))))]);
 } }); FnV::of(r_) }); self.g_CA_6474.set(6, t2); };
        m_6_9506 = self.f_cmap_948();;
        let _ = self.f_mass_950(&m_6_9506, &Arr::<[f64; 4]>::of(vec![[70.0, 2.0, 30.0, 15.0], [98.0, 4.0, 26.0, 14.0], [46.0, 9.0, 20.0, 9.0], [116.0, 12.0, 17.0, 8.0], [80.0, 15.0, 42.0, 8.0]]), 22, 61.0, 1.0, 0.5);
        let _ = self.f_mass_950(&m_6_9506, &Arr::<[f64; 4]>::of(vec![[196.0, 2.0, 26.0, 13.0], [222.0, 8.0, 18.0, 9.0], [176.0, 12.0, 17.0, 6.0]]), 19, 77.0, 1.0, 0.5);
        self.g_CA_6474.set(7, m_6_9506.clone());;
        {  let t3 = self.f_sheet_952(&{ let P_6695 = P_6695.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut x_6725: f64 = a0_; let mut y_6726: f64 = a1_;         let mut a_6727: f64 = f64::NAN;
        let mut t_6728: f64 = f64::NAN;
        a_6727 = ((w_.f_pn_946((((x_6725 * 3.0) / (P_6695 as f64)) + 1.0), (y_6726 * 0.12), 3) * 0.7) + (w_.f_pn_946(((x_6725 * 9.0) / (P_6695 as f64)), (y_6726 * 0.3), 9) * 0.3));
        t_6728 = ((0.56 + ((a_6727 - 0.5) * 0.7)) + ((y_6726 / 45.0) * 0.14));
        if (y_6726 > 20.0) {
            t_6728 = m::min(t_6728, 0.79);;
        }
        return Arr::<f64>::of(vec![w_.f_clamp_2_1(((43.0 - y_6726) * 0.3), (-0.9), 1.0), t_6728, ((t_6728 * 0.8) + (0.4 * w_.f_smooth01_150_1(y_6726, 28, 42)))]);
 } }); FnV::of(r_) }); self.g_CA_6474.set(8, t3); };
        m_7_9507 = self.f_cmap_948();;
        (Arr::<[f64; 5]>::of(vec![[10.0, 13.0, 50.0, 8.0, 1.0], [84.0, 20.0, 62.0, 9.0, 2.0], [150.0, 12.0, 56.0, 7.0, 3.0], [206.0, 24.0, 48.0, 7.0, 4.0], [36.0, 33.0, 44.0, 5.0, 5.0], [168.0, 35.0, 40.0, 4.0, 6.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_6729: [f64; 5] = b0_;         self.f_drawn_954(&m_7_9507, q_6729[0], q_6729[1], q_6729[2], q_6729[3], ((q_6729[4] * 17.0) + 5.0));
 });
        i_2_9509 = 0;;
        'l3: while (i_2_9509 < (256 * 45)) {
            j_3_9511 = 0;;
            'l4: while (j_3_9511 < 3) {
                { let t4 = (m_7_9507.v_.r().get(j_3_9511)); let t5 = i_2_9509; let t6 = self.f_clamp_2_1(((m_7_9507.v_.r().at(j_3_9511).get(i_2_9509) * 0.55) - 0.08), 0.02, 0.5); t4.set(t5, t6); };
                j_3_9511 = j_3_9511 + 1;
            }
            i_2_9509 = i_2_9509 + 1;
        }
        self.g_CB_6475.set(8, m_7_9507.clone());;
        {  let t7 = self.f_sheet_952(&{ let P_6695 = P_6695.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut x_6730: f64 = a0_; let mut y_6731: f64 = a1_;         let mut hem_6732: f64 = f64::NAN;
        let mut sx_6733: f64 = f64::NAN;
        let mut b_6734: f64 = f64::NAN;
        let mut c_6735: f64 = f64::NAN;
        let mut t_6736: f64 = f64::NAN;
        let mut q_6737: f64 = f64::NAN;
        hem_6732 = ((14.0 + ((w_.f_pn_946(((x_6730 * 5.0) / (P_6695 as f64)), 2.0, 5) - 0.5) * 12.0)) + ((w_.f_pn_946(((x_6730 * 18.0) / (P_6695 as f64)), 2.0, 18) - 0.5) * 4.0));
        sx_6733 = (((x_6730 - (y_6731 * 0.95)) + ((w_.f_pn_946(((x_6730 * 36.0) / (P_6695 as f64)), ((y_6731 * 0.45) + 6.0), 36) - 0.5) * 7.0)) + ((w_.f_pn_946(((x_6730 * 64.0) / (P_6695 as f64)), (y_6731 * 0.9), 64) - 0.5) * 3.0));
        b_6734 = w_.f_pn_946(((sx_6733 * 11.0) / (P_6695 as f64)), 0.5, 11);
        c_6735 = w_.f_pn_946((((sx_6733 * 30.0) / (P_6695 as f64)) + 4.0), 7.5, 30);
        t_6736 = ((w_.f_pn_946(((x_6730 * 5.0) / (P_6695 as f64)), ((y_6731 * 0.16) + 12.0), 5) * 0.7) + (w_.f_pn_946(((x_6730 * 14.0) / (P_6695 as f64)), (y_6731 * 0.3), 14) * 0.3));
        q_6737 = w_.f_smooth01_150_2(y_6731, (hem_6732 - 1.0), (hem_6732 + 2.0));
        return Arr::<f64>::of(vec![1.0, (((0.3 + ((t_6736 - 0.5) * 0.9)) * (1.0 - q_6737)) + (q_6737 * m::min(0.78, (((0.64 + ((b_6734 - 0.5) * 0.42)) + ((c_6735 - 0.5) * 0.36)) + (0.03 * w_.f_smooth01_150_1(y_6731, 24, 43))))))]);
 } }); FnV::of(r_) }); self.g_CA_6474.set(9, t7); };
        m_8_9508 = self.f_cmap_948();;
        self.g_CA_6474.set(10, m_8_9508.clone());;
        self.g_CA_6474.set(11, <R<S15>>::u());;
    }

    fn f_newstate_1018(&self, k_7278: &R<S9>, on_7279: f64) -> R<S6> {
        let mut S_7280: R<S6> = <R<S6>>::u();
        S_7280 = { let t0: f64 = on_7279; let t1: f64 = on_7279; let t2: f64 = ((if (k_7278.el_.get() > 0.36) { 0 } else { (if (k_7278.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64); let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: f64 = 99.0; let t6: f64 = k_7278.el_.get(); let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: f64 = 1e-9; let t9: f64 = 1e-9; let t10: f64 = 1e-9; let t11: f64 = 1e-9; let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 0.5; let t20: f64 = 0.5; let t21: f64 = 0.5; let t22: f64 = 1e-9; let t23: f64 = 70.0; let t24: f64 = 10.0; let t25: f64 = 1e-9; let t26: f64 = (-1.0 - 1e-9); let t27: f64 = 60.5; let t28: f64 = 70.5; let t29: f64 = 66.5; let t30: f64 = 0.0; let t31: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); let t32: Ta<f64> = Ta::<f64>::new(128.0); let t33: R<S16> = R::new(S16 { on_: Cell::new(false), x_: Cell::new((-6.5)), t_: Cell::new((if (on_7279 == 2.0) { 3.5 } else { 8.5 })) }); let t34: R<S17> = R::new(S17 { on_: Cell::new(false), x_: Cell::new((-8.5)), t_: Cell::new((if ((on_7279 == 2.0) || (on_7279 == 11.0)) { 9.5 } else { 14.5 })) }); let t35: Ta<f64> = Ta::<f64>::new(6.0); let t36: Arr<R<S18>> = Arr::<R<S18>>::of(vec![]); let t37: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t38: f64 = (true as i64 as f64); R::new(S6 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t5), Cell::new(t6), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t38), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t3), v_: JC::new(t4), cx_: JC::new(t7), kb_: JC::new(t31), sb_: JC::new(t32), tb_: JC::new(t33), hd_: JC::new(t34), I_: JC::new(t35), dp_: JC::new(t36), spl_: JC::new(t37), sfr_: JC::new(<R<S19>>::u()) }) };
        { let t42 = S_7280.w_.get(); let t43 = on_7279; let t44 = { let t39 = S_7280.v_.get(); let t40 = on_7279; let t41 = 1; t39.setif(t40, t41); t41 }; t42.setif(t43, t44); };
        return S_7280.clone();
    }

    fn f_near_1014_0(&self, a_7245: f64, b_7246: f64, r_7247: f64) -> f64 {
        return (a_7245 + self.f_clamp_2_1((b_7246 - a_7245), (-r_7247), r_7247));
    }

    fn f_go_1016(&self, n_7260: Sym, to_7261: f64, r_7262: f64, d_7263: f64, fresh_7251: bool, S_7249: &R<S6>, dt_7255: f64) {
        if fresh_7251 {
            S_7249.ds(n_7260, to_7261);;
        } else {
            if (S_7249.d[3].get() > d_7263) {
                { let t0 = n_7260; let t1 = self.f_near_1014_0(S_7249.dg(n_7260), to_7261, (r_7262 * dt_7255)); S_7249.ds(t0, t1); };
            }
        }
    }

    fn f_near_1014_1(&self, a_7245: f64, b_7246: i64, r_7247: f64) -> f64 {
        return (a_7245 + self.f_clamp_2_1(((b_7246 as f64) - a_7245), (-r_7247), r_7247));
    }

    fn f_clock_1015(&self, k_7248: &R<S9>, S_7249: &R<S6>, on_7250: f64, fresh_7251: bool) {
        let mut i_7252: i64 = 0;
        let mut e_7253: f64 = f64::NAN;
        let mut w_7254: Ta<f64> = <Ta<f64>>::u();
        let mut dt_7255: f64 = f64::NAN;
        let mut td_7256: i64 = 0;
        let mut z_7257: f64 = f64::NAN;
        let mut i_2_9803: i64 = 0;
        let mut i_3_9804: i64 = 0;
        let mut i_4_9805: i64 = 0;
        e_7253 = (1.0 - m::exp(((-k_7248.dt_.get()) * 0.5)));
        w_7254 = S_7249.w_.get();
        dt_7255 = k_7248.dt_.get();
        z_7257 = 0.0;
        i_7252 = 0;;
        'l1: while (i_7252 < 12) {
            { let t0 = S_7249.v_.get(); let t1 = i_7252; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7252 as f64) == on_7250) { 1 } else { 0 }) as f64) - S_7249.v_.r().get(i_7252)) * e_7253)); t0.set(t1, t3);  };
            { let t4 = i_7252; let t5 = w_7254.get(t4); let t6 = (t5 + ((S_7249.v_.r().get(i_7252) - w_7254.get(i_7252)) * e_7253)); w_7254.set(t4, t6);  };
            if ((w_7254.get(i_7252) < 0.0015) && ((i_7252 as f64) != on_7250)) {
                w_7254.seti(i_7252, 0);;
            }
            z_7257 = (z_7257 + w_7254.get(i_7252));;
            i_7252 = i_7252 + 1;
        }
        i_2_9803 = 0;;
        'l2: while (i_2_9803 < 12) {
            { let t7 = i_2_9803; let t8 = w_7254.get(t7); let t9 = (t8 / z_7257); w_7254.set(t7, t9);  };
            i_2_9803 = i_2_9803 + 1;
        }
        {  let t10 = S_7249.d[4].get(); let t11 = (t10 + ((k_7248.el_.get() - S_7249.d[4].get()) * (1.0 - m::exp(((-dt_7255) * 0.35))))); S_7249.d[4].set(t11);  };
        k_7248.el_.set(S_7249.d[4].get());;
        td_7256 = (if (k_7248.el_.get() > (if (S_7249.d[2].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7248.el_.get() > (if (S_7249.d[2].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        S_7249.d[2].set((td_7256 as f64));;
        {  let t12 = self.f_clamp_2_0(((k_7248.el_.get() - 0.12) / 0.5), 0, 1); k_7248.dw_.set(t12); };
        if (k_7248.dw_.get() > 0.996) {
            k_7248.dw_.set(1.0);;
        }
        if (k_7248.dw_.get() < 0.004) {
            k_7248.dw_.set(0.0);;
        }
        {  let t13 = (if (k_7248.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7248.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7248.nW_.set(t13); };
        if (k_7248.nW_.get() > 0.996) {
            k_7248.nW_.set(1.0);;
        }
        k_7248.uW_.set(((1.0 - k_7248.dw_.get()) - k_7248.nW_.get()));;
        self.f_go_1016(Sym(134), self.g_COV_6577.getf(on_7250), 0.085, (if ((on_7250 > 6.0) && (on_7250 < 10.0)) { 5.0 } else { 2.5 }), fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(135), self.g_FWS_6578.getf(on_7250), 0.09, 4.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(136), self.g_WIN_6579.getf(on_7250), 0.15, 0.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(137), ((if (on_7250 == 7.0) { 1 } else { 0 }) as f64), 0.11, (if (on_7250 == 7.0) { 5.0 } else { 1.5 }), fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(138), ((if (on_7250 == 4.0) { 1 } else { 0 }) as f64), 0.12, 0.5, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(139), (if (on_7250 == 6.0) { 1.0 } else { (if (on_7250 == 8.0) { 0.62 } else { (if (on_7250 == 11.0) { 0.3 } else { (if (on_7250 == 5.0) { 0.24 } else { 0.0 }) }) }) }), 0.1, 5.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(140), (if (td_7256 > 0) { 1.0 } else { self.g_LMP_6580.getf(on_7250) }), 0.4, 1.5, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(141), (if (on_7250 == 9.0) { 1.0 } else { (if (on_7250 == 8.0) { 0.22 } else { 0.0 }) }), 0.08, 5.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(142), (if (on_7250 == 8.0) { 1.0 } else { (if (on_7250 == 9.0) { 0.4 } else { 0.0 }) }), 0.08, 5.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(143), self.g_SFT_6584.getf(on_7250), 0.12, 2.0, fresh_7251, &S_7249, dt_7255);
        self.f_go_1016(Sym(144), ((if (on_7250 == 11.0) { 1 } else { 0 }) as f64), 0.11, ((if (on_7250 == 11.0) { 7 } else { 0 }) as f64), fresh_7251, &S_7249, dt_7255);
        if !same(S_7249.d[0].get(), S_7249.d[1].get()) {
            if ((((S_7249.d[0].get() == 0.0) || (S_7249.d[0].get() == 1.0)) && (S_7249.d[1].get() > 4.0)) && (S_7249.d[1].get() < 9.0)) {
                S_7249.d[23].set(0.0);;
            } else {
                S_7249.d[23].set(-1.0);;
            }
            S_7249.d[1].set(S_7249.d[0].get());;
        }
        if (S_7249.d[23].get() >= 0.0) {
            {  let t14 = S_7249.d[23].get(); let t15 = (t14 + dt_7255); S_7249.d[23].set(t15);  };
        }
        {  let t16 = self.f_near_1014_1(S_7249.d[22].get(), (if (((S_7249.d[23].get() > 5.0) && (S_7249.d[23].get() < 82.0)) && (k_7248.dw_.get() > 0.6)) { 1 } else { 0 }), (dt_7255 * (if ((S_7249.d[23].get() > 0.0) && (S_7249.d[23].get() < 82.0)) { 0.18 } else { 0.1 }))); S_7249.d[22].set(t16); };
        {  let t17 = S_7249.d[16].get(); let t18 = (t17 + (dt_7255 * (0.12 + (S_7249.d[7].get() * 1.35)))); S_7249.d[16].set(t18);  };
        {  let t19 = S_7249.d[17].get(); let t20 = (t19 + (dt_7255 * (0.35 + (m::min(1.1, S_7249.d[7].get()) * 2.0)))); S_7249.d[17].set(t20);  };
        {  let t21 = S_7249.d[18].get(); let t22 = (t21 + (dt_7255 * (2.2 + (S_7249.d[7].get() * 2.0)))); S_7249.d[18].set(t22);  };
        S_7249.d[24].set((66.0 + (34.0 * m::sin(((k_7248.t_.get() * 0.13) + 1.0)))));;
        i_3_9804 = 0;;
        'l3: while (i_3_9804 < 12) {
            if (w_7254.get(i_3_9804) > 0.0) {
                { let t23 = S_7249.cx_.get(); let t24 = i_3_9804; let t25 = t23.get(t24); let t26 = (t25 + dt_7255); t23.set(t24, t26);  };
            }
            i_3_9804 = i_3_9804 + 1;
        }
        k_7248.clr_.set(0.0);;
        k_7248.sun_.set(0.0);;
        k_7248.moon_.set(0.0);;
        i_4_9805 = 0;;
        'l4: while (i_4_9805 < 12) {
            {  let t27 = k_7248.clr_.get(); let t28 = (t27 + (w_7254.get(i_4_9805) * self.g_CLR_6581.get(i_4_9805))); k_7248.clr_.set(t28);  };
            {  let t29 = k_7248.sun_.get(); let t30 = (t29 + (w_7254.get(i_4_9805) * self.g_SUV_6583.get(i_4_9805))); k_7248.sun_.set(t30);  };
            {  let t31 = k_7248.moon_.get(); let t32 = (t31 + (w_7254.get(i_4_9805) * self.g_MOO_6582.get(i_4_9805))); k_7248.moon_.set(t32);  };
            i_4_9805 = i_4_9805 + 1;
        }
        {  let t33 = k_7248.sun_.get(); let t34 = (t33 * k_7248.uW_.get()); k_7248.sun_.set(t34);  };
        {  let t35 = k_7248.moon_.get(); let t36 = (t35 * k_7248.nW_.get()); k_7248.moon_.set(t36);  };
        k_7248.shade_.set(((((w_7254.get(1) * (1.0 - (0.35 * k_7248.nW_.get()))) + (w_7254.get(7) * 0.3)) + (w_7254.get(2) * 0.6)) + (w_7254.get(3) * 0.25)));;
    }

    fn f_tints_968(&self, k_6752: &R<S9>, w_6753: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_6754: i64 = 0;
        let mut j_6755: i64 = 0;
        let mut n_6756: i64 = 0;
        let mut q_6757: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6758: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6759: [f64; 3] = <[f64; 3]>::u();
        let mut b_6760: [f64; 3] = <[f64; 3]>::u();
        let mut c_6761: [f64; 3] = <[f64; 3]>::u();
        Q_6758 = Arr::<Arr<f64>>::of(vec![]);
        j_6755 = 0;;
        'l1: while (j_6755 < 12) {
            q_6757 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
            i_6754 = 0;;
            'l2: while (i_6754 < 12) {
                if (w_6753.get(i_6754) > 0.002) {
                    a_6759 = self.g_PAL_6466.at(0).at(i_6754).get(j_6755);;
                    b_6760 = self.g_PAL_6466.at(1).at(i_6754).get(j_6755);;
                    c_6761 = self.g_PAL_6466.at(2).at(i_6754).get(j_6755);;
                    n_6756 = 0;;
                    'l3: while (n_6756 < 3) {
                        { let t0 = n_6756; let t1 = q_6757.get(t0); let t2 = (t1 + (w_6753.get(i_6754) * (((vg(&a_6759, n_6756) * k_6752.dw_.get()) + (vg(&b_6760, n_6756) * k_6752.uW_.get())) + (vg(&c_6761, n_6756) * k_6752.nW_.get())))); q_6757.set(t0, t2);  };
                        n_6756 = n_6756 + 1;
                    }
                }
                i_6754 = i_6754 + 1;
            }
            Q_6758.set(j_6755, q_6757.clone());;
            j_6755 = j_6755 + 1;
        }
        return Q_6758.clone();
    }

    fn f_mix_615(&self, a_4139: &Arr<f64>, b_4140: &Arr<f64>, t_4141: f64) -> Arr<f64> {
        let mut a_4139 = a_4139.clone();
        let mut b_4140 = b_4140.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4139.get(0) + ((b_4140.get(0) - a_4139.get(0)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(1) + ((b_4140.get(1) - a_4139.get(1)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(2) + ((b_4140.get(2) - a_4139.get(2)) * t_4141)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4199: &R<S9>, d_4200: &Arr<f64>, u_4201: &Arr<f64>, n_4202: &Arr<f64>) -> Arr<f64> {
        return (if (k_4199.el_.get() >= 0.12) { self.f_mix_615(&u_4201, &d_4200, self.f_clamp_2_0(((k_4199.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4202, &u_4201, self.f_clamp_2_0(((k_4199.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_nq_970(&self, k_6766: &R<S9>, h_6767: [f64; 3]) -> Arr<f64> {
        let mut q_6768: Arr<f64> = <Arr<f64>>::u();
        let mut c_6769: [f64; 3] = <[f64; 3]>::u();
        let mut v_6770: i64 = 0;
        let mut q_2_9522: Arr<f64> = <Arr<f64>>::u();
        q_6768 = k_6766.tc_.r().get(ckey(&h_6767));
        if q_6768.clone().some() {
            return q_6768.clone();
        }
        c_6769 = self.f_C_1(h_6767);;
        q_2_9522 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        v_6770 = 0;;
        'l1: while (v_6770 < 3) {
            q_2_9522.set(v_6770, ((vg(&c_6769, v_6770) * k_6766.M_.r().get(v_6770)) + k_6766.A_.r().get(v_6770)));;
            q_2_9522.set(v_6770, ((if (q_2_9522.get(v_6770) > 255.0) { 255 } else { (i32f(q_2_9522.get(v_6770)) | i32i(0)) }) as f64));;
            v_6770 = v_6770 + 1;
        }
        k_6766.tc_.r().set(ckey(&h_6767), q_2_9522.clone());;
        return q_2_9522.clone();
    }

    fn f_palette9_1017(&self, k_7264: &R<S9>, S_7265: &R<S6>, Q_7266: &Arr<Arr<f64>>) {
        let mut i_7267: i64 = 0;
        let mut w_7268: Ta<f64> = <Ta<f64>>::u();
        let mut dull_7269: f64 = f64::NAN;
        let mut d_7270: f64 = f64::NAN;
        let mut u_7271: f64 = f64::NAN;
        let mut n_7272: f64 = f64::NAN;
        let mut g_7273: f64 = f64::NAN;
        let mut MU_7274: [f64; 3] = <[f64; 3]>::u();
        let mut MN_7275: [f64; 3] = <[f64; 3]>::u();
        let mut AU_7276: [f64; 3] = <[f64; 3]>::u();
        let mut AN_7277: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_9806: i64 = 0;
        w_7268 = S_7265.w_.get();
        dull_7269 = 0.0;
        d_7270 = k_7264.dw_.get();
        u_7271 = k_7264.uW_.get();
        n_7272 = k_7264.nW_.get();
        g_7273 = ((((w_7268.get(6) * 0.5) + (w_7268.get(11) * 0.5)) + (w_7268.get(5) * 0.25)) + (w_7268.get(8) * 0.2));
        i_7267 = 3;;
        'l1: while (i_7267 < 12) {
            dull_7269 = (dull_7269 + (w_7268.get(i_7267) * self.g_DL_6587.get(i_7267)));;
            i_7267 = i_7267 + 1;
        }
        k_7264.tc_.set(<NMap<Arr<f64>>>::of());;
        k_7264.G_.set(Arr::<R<S13>>::of(vec![]));;
        k_7264.M_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        k_7264.A_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        MU_7274 = [0.94, 0.76, 0.76];
        MN_7275 = [0.52, 0.62, 0.84];
        AU_7276 = [8.0, 6.0, 16.0];
        AN_7277 = [16.0, 22.0, 38.0];
        i_2_9806 = 0;;
        'l2: while (i_2_9806 < 3) {
            k_7264.M_.r().set(i_2_9806, ((((d_7270 + (vg(&MU_7274, i_2_9806) * u_7271)) + (vg(&MN_7275, i_2_9806) * n_7272)) * (1.0 - dull_7269)) * (1.0 - (0.12 * g_7273))));;
            k_7264.A_.r().set(i_2_9806, (((vg(&AU_7276, i_2_9806) * u_7271) + (vg(&AN_7277, i_2_9806) * n_7272)) + (((Q_7266.at(4).get(i_2_9806) * 0.5) + (Q_7266.at(2).get(i_2_9806) * 0.42)) * dull_7269)));;
            i_2_9806 = i_2_9806 + 1;
        }
        {  let t0 = self.f_T3_624(&k_7264, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 224.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7264.wt_.set(t0); };
        {  let t1 = self.f_mix_615(&self.f_T3_624(&k_7264, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 228.0, 220.0]), &Arr::of(vec![200.0, 216.0, 248.0])), &Q_7266.get(2), (w_7268.get(8) * 0.5)); k_7264.sc_.set(t1); };
        {  let t2 = self.f_mix_615(&self.f_T3_624(&k_7264, &Arr::of(vec![204.0, 218.0, 244.0]), &Arr::of(vec![196.0, 168.0, 204.0]), &Arr::of(vec![144.0, 168.0, 220.0])), &Q_7266.get(4), (w_7268.get(8) * 0.35)); k_7264.sc2_.set(t2); };
        {  let t3 = self.f_mix_615(&self.f_T3_624(&k_7264, &Arr::of(vec![60.0, 92.0, 156.0]), &Arr::of(vec![76.0, 60.0, 124.0]), &Arr::of(vec![18.0, 36.0, 88.0])), &Q_7266.get(10), 0.35); k_7264.shq_.set(t3); };
        {  let t4 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 240.0, 200.0]), &Arr::of(vec![255.0, 228.0, 212.0]), u_7271), &Arr::of(vec![232.0, 228.0, 255.0]), n_7272); k_7264.gq_.set(t4); };
        {  let t5 = self.f_C_1([255.0, 244.0, 192.0]); k_7264.sunq_.set(t5); };
        {  let t6 = self.f_C_1([255.0, 248.0, 228.0]); k_7264.moq_.set(t6); };
        {  let t7 = self.f_C_1([212.0, 216.0, 228.0]); k_7264.mo2_.set(t7); };
        {  let t8 = self.f_C_1([196.0, 212.0, 252.0]); k_7264.sta_.set(t8); };
        {  let t9 = self.f_C_1([255.0, 244.0, 216.0]); k_7264.stb_.set(t9); };
        {  let t10 = self.f_mix_615(&self.f_mix_615(&Q_7266.get(3), &Q_7266.get(4), 0.45), &Q_7266.get(2), 0.1); k_7264.rq_.set(t10); };
        {  let t11 = self.f_mix_615(&self.f_nq_970(&k_7264, [244.0, 250.0, 255.0]), &k_7264.wt_.get(), 0.4); k_7264.r1_.set(t11); };
        {  let t12 = self.f_mix_615(&self.f_nq_970(&k_7264, [196.0, 212.0, 240.0]), &Q_7266.get(5), 0.35); k_7264.r2_.set(t12); };
        {  let t13 = self.f_mix_615(&self.f_nq_970(&k_7264, [246.0, 216.0, 168.0]), &Q_7266.get(8), 0.12); k_7264.rd_.set(t13); };
        {  let t14 = self.f_mix_615(&self.f_nq_970(&k_7264, [216.0, 164.0, 136.0]), &Q_7266.get(9), 0.12); k_7264.rd2_.set(t14); };
        {  let t15 = self.f_mix_615(&Q_7266.get(11), &k_7264.wt_.get(), 0.5); k_7264.wl_.set(t15); };
        {  let t16 = self.f_mix_615(&Q_7266.get(3), &Q_7266.get(4), 0.6); k_7264.tq_.set(t16); };
        {  let t17 = self.f_mix_615(&Q_7266.get(5), &Q_7266.get(4), 0.3); k_7264.tq2_.set(t17); };
        {  let t18 = self.f_T3_624(&k_7264, &Arr::of(vec![255.0, 244.0, 192.0]), &Arr::of(vec![255.0, 216.0, 152.0]), &Arr::of(vec![196.0, 220.0, 255.0])); k_7264.bmq_.set(t18); };
        {  let t19 = self.f_mix_615(&k_7264.sc2_.get(), &k_7264.shq_.get(), 0.24); k_7264.dr9_.set(t19); };
        {  let t20 = Arr::<Arr<f64>>::of(vec![Q_7266.get(6), self.f_mix_615(&Q_7266.get(6), &Q_7266.get(5), 0.7), self.f_mix_615(&Q_7266.get(5), &Q_7266.get(4), 0.55), self.f_mix_615(&Q_7266.get(4), &Q_7266.get(3), 0.3)]); k_7264.fq_.set(t20); };
    }

    fn f_idn_589(&self, s_3736: Sym) -> f64 {
        let mut i_3737: i64 = 0;
        let mut h_3738: f64 = f64::NAN;
        h_3738 = 7.0;
        i_3737 = 0;;
        'l1: while (i_3737 < self.st.len(s_3736)) {
            h_3738 = (((h_3738 * 31.0) + self.st.code_at(s_3736, (i_3737 as f64))) % 9973.0);;
            i_3737 = i_3737 + 1;
        }
        return h_3738;
    }

    fn f_make_595(&self, c_3780: &R<S20>) -> R<S19> {
        let mut f_3781: R<S19> = <R<S19>>::u();
        f_3781 = R::new(S19 { m_: JC::new(<R<S21>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(146)) { 1.0 } else { (if (c_3780.size_.get() == Sym(147)) { 0.66 } else { (if (c_3780.size_.get() == Sym(148)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_hs_588_0(&self, a_3733: f64, b_3734: i64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + ((b_3734 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_deal_597(&self, b_3794: i64, K_3786: i64, id_3782: f64) -> Arr<f64> {
        let mut i_3795: i64 = 0;
        let mut j_3796: i64 = 0;
        let mut v_3797: f64 = f64::NAN;
        let mut o_3798: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8497: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8497 = (K_3786 - 1);;
        'l2: while (i_2_8497 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8497) * ((i_2_8497 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8497);;
            o_3798.set(i_2_8497, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8497 = i_2_8497 - 1;
        }
        return o_3798.clone();
    }

    fn f_hs_588_1(&self, a_3733: f64, b_3734: f64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + (b_3734 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_pick_596(&self, id_3782: f64, n_3783: f64, only_3784: Sym) -> f64 {
        let mut L_3785: Sym = Sym(0);
        let mut K_3786: i64 = 0;
        let mut b_3787: i64 = 0;
        let mut i_3788: i64 = 0;
        let mut o_3789: Arr<f64> = <Arr<f64>>::u();
        let mut p_3790: f64 = f64::NAN;
        let mut v_3791: Sym = Sym(0);
        let mut V_3792: Arr<f64> = <Arr<f64>>::u();
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(149) } };
        K_3786 = self.st.len(L_3785);
        b_3787 = i64f(m::floor((n_3783 / (K_3786 as f64))));
        V_3792 = Arr::<f64>::of(vec![]);
        o_3789 = (if (K_3786 == 2) { Arr::<f64>::of(vec![(id_3782 % 2.0), (1.0 - (id_3782 % 2.0))]) } else { self.f_deal_597(b_3787, K_3786, id_3782) });;
        if ((K_3786 > 2) && (b_3787 > 0)) {
            p_3790 = (self.f_deal_597((b_3787 - 1), K_3786, id_3782)).get((K_3786 - 1));;
            if same(o_3789.get(0), p_3790) {
                o_3789.set(0, o_3789.get(1));;
                o_3789.set(1, p_3790);;
            }
        }
        v_3791 = self.st.char_at(L_3785, o_3789.getf((n_3783 - ((b_3787 * K_3786) as f64))));;
        i_3788 = 0;;
        'l1: while (i_3788 < 11) {
            if (self.st.char_at(self.g_DATA_3700.at(i_3788).n_.get(), 0.0) == v_3791) {
                let _ = V_3792.push((i_3788 as f64));
            }
            i_3788 = i_3788 + 1;
        }
        return V_3792.clone().getf((((b_3787 + i64f(m::floor((self.f_hs_588_1(id_3782, self.st.code_at(v_3791, 0.0)) * (V_3792.len() as f64))))) as f64) % (V_3792.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_nz_591(&self, x_3742: f64, y_3743: f64) -> f64 {
        let l_g_NZ_3706 = self.g_NZ_3706.sl();
        let mut i_3744: i64 = 0;
        let mut j_3745: i64 = 0;
        let mut f_3746: f64 = f64::NAN;
        let mut g_3747: f64 = f64::NAN;
        let mut a_3748: i64 = 0;
        let mut b_3749: i64 = 0;
        let mut j_2_8481: i64 = 0;
        let mut f_2_8482: f64 = f64::NAN;
        let mut g_2_8483: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8482 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8483 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8481 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8482)) + (l_g_NZ_3706.get((a_3748 + j_2_8481)) * f_2_8482)) * (1.0 - g_2_8483)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8482)) + (l_g_NZ_3706.get((b_3749 + j_2_8481)) * f_2_8482)) * g_2_8483));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S19>) {
        let mut k_3800: R<S2> = <R<S2>>::u();
        let mut M_3801: R<S1> = <R<S1>>::u();
        let mut v1_3802: f64 = f64::NAN;
        let mut v2_3803: f64 = f64::NAN;
        let mut v3_3804: f64 = f64::NAN;
        let mut u_3805: f64 = f64::NAN;
        let mut sx_3806: f64 = f64::NAN;
        let mut sy_3807: f64 = f64::NAN;
        let mut w_3808: i64 = 0;
        let mut h_3809: i64 = 0;
        let mut s_3810: i64 = 0;
        let mut fl_3811: bool = false;
        let mut x_3812: i64 = 0;
        let mut y_3813: i64 = 0;
        let mut i_3814: i64 = 0;
        let mut j_3815: i64 = 0;
        let mut a_3816: f64 = f64::NAN;
        let mut b_3817: f64 = f64::NAN;
        let mut c_3818: f64 = f64::NAN;
        let mut d_3819: f64 = f64::NAN;
        let mut e_3820: f64 = f64::NAN;
        let mut g_3821: i64 = 0;
        let mut p_3822: f64 = f64::NAN;
        let mut q_3823: f64 = f64::NAN;
        let mut A_3824: Ta<f32> = <Ta<f32>>::u();
        let mut H_3825: Ta<f32> = <Ta<f32>>::u();
        let mut U_3826: Ta<f32> = <Ta<f32>>::u();
        let mut m_3827: R<S21> = <R<S21>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8500: i64 = 0;
        let mut y_3_8501: i64 = 0;
        let mut y_4_8502: i64 = 0;
        let mut y_5_8503: i64 = 0;
        let mut y_6_8504: i64 = 0;
        let mut x_3_8506: i64 = 0;
        let mut x_4_8507: i64 = 0;
        let mut x_5_8508: i64 = 0;
        let mut d_3_8510: f64 = f64::NAN;
        let mut c_3_8512: i64 = 0;
        let mut c_4_8513: i64 = 0;
        let mut c_5_8514: i64 = 0;
        let mut b_3_8516: f64 = f64::NAN;
        let mut a_3_8518: f64 = f64::NAN;
        let mut a_4_8519: f64 = f64::NAN;
        let mut i_3_8521: i64 = 0;
        let mut i_4_8522: i64 = 0;
        let mut i_5_8523: i64 = 0;
        let mut p_3_8525: i64 = 0;
        let mut p_4_8526: f64 = f64::NAN;
        let mut j_3_8528: i64 = 0;
        let mut j_4_8529: i64 = 0;
        let mut q_3_8531: i64 = 0;
        let mut q_4_8532: f64 = f64::NAN;
        let mut g_3_8534: i64 = 0;
        let mut g_4_8535: f64 = f64::NAN;
        let mut g_5_8536: f64 = f64::NAN;
        let mut g_6_8537: f64 = f64::NAN;
        let mut g_7_8538: f64 = f64::NAN;
        let mut g_8_8539: f64 = f64::NAN;
        let mut e_3_8541: f64 = f64::NAN;
        let mut e_4_8542: R<S22> = <R<S22>>::u();
        let mut hi_3_8545: f64 = f64::NAN;
        let mut lo_3_8547: f64 = f64::NAN;
        k_3800 = self.g_DATA_3700.getf(f_3799.kind_.get());
        M_3801 = self.f_open_592(f_3799.kind_.get());
        v1_3802 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 1);
        v2_3803 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 2);
        v3_3804 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 4);
        sx_3806 = ((if tr(k_3800.c_.get()) { f_3799.sx_.get() } else { f_3799.sa_.get() }) * (1.0 + (0.07 * v1_3802)));
        sy_3807 = (f_3799.sy_.get() * (0.95 + (0.07 * v2_3803)));
        w_3808 = i64f(m::ceil((148.0 * sx_3806)));
        h_3809 = i64f(m::ceil((40.0 * sy_3807)));
        s_3810 = (w_3808 + 2);
        fl_3811 = (f_3799.light_.get() > 0.0);
        A_3824 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        H_3825 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        U_3826 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        cw_3828 = (f_3799.x1_.get() - f_3799.x0_.get());
        y_3813 = 0;;
        'l1: while (y_3813 < h_3809) {
            x_3812 = 0;;
            'l2: while (x_3812 < w_3808) {
                a_3816 = { let a_ = { let a_ = { let a_ = 0.0; d_3819 = a_; a_ }; c_3818 = a_; a_ }; b_3817 = a_; a_ };;
                i_3814 = i64f(m::floor(((y_3813 as f64) / sy_3807)));;
                'l3: loop {
                    p_3822 = (m::min(((i_3814 + 1) as f64), (((y_3813 + 1) as f64) / sy_3807)) - m::max((i_3814 as f64), ((y_3813 as f64) / sy_3807)));;
                    if ((i_3814 < 40) && (p_3822 > 0.0)) {
                        j_3815 = i64f(m::floor(((x_3812 as f64) / sx_3806)));;
                        'l4: loop {
                            q_3823 = (m::min(((j_3815 + 1) as f64), (((x_3812 + 1) as f64) / sx_3806)) - m::max((j_3815 as f64), ((x_3812 as f64) / sx_3806)));;
                            if ((j_3815 < 148) && (q_3823 > 0.0)) {
                                g_3821 = ((i_3814 * 148) + (if fl_3811 { ((148 - 1) - j_3815) } else { j_3815 }));;
                                e_3820 = (((p_3822 * q_3823) * (M_3801.A_.r().geti(g_3821) as f64)) / 3.0);;
                                a_3816 = (a_3816 + e_3820);;
                                b_3817 = (b_3817 + (e_3820 * (M_3801.H_.r().geti(g_3821) as f64)));;
                                c_3818 = (c_3818 + (e_3820 * (M_3801.U_.r().geti(g_3821) as f64)));;
                                d_3819 = (d_3819 + (p_3822 * q_3823));;
                            }
                            j_3815 = j_3815 + 1;
                            if !(((j_3815 as f64) < (((x_3812 + 1) as f64) / sx_3806))) { break; }
                        }
                    }
                    i_3814 = i_3814 + 1;
                    if !(((i_3814 as f64) < (((y_3813 + 1) as f64) / sy_3807))) { break; }
                }
                g_3_8534 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8534, (a_3816 / d_3819));;
                    H_3825.set(g_3_8534, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8534, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8541 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8541 > 1.01) {
            i_3_8521 = 0;;
            'l5: while (i_3_8521 < A_3824.len()) {
                { let t0 = i_3_8521; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8521) - 0.45) * e_3_8541)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8521; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8521) - 0.4) * e_3_8541)), 0, 1); U_3826.set(t2, t3); };
                i_3_8521 = i_3_8521 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S21 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S22>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8506 = 0;;
        'l6: while (x_3_8506 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8506; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8506; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8500 = 0;;
            'l7: while (y_2_8500 < h_3809) {
                if (A_3824.get(((((y_2_8500 + 1) * s_3810) + x_3_8506) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8506) < 0) {
                        m_3827.ty_.r().seti(x_3_8506, y_2_8500);;
                    }
                    m_3827.by_.r().seti(x_3_8506, y_2_8500);;
                }
                y_2_8500 = y_2_8500 + 1;
            }
            x_3_8506 = x_3_8506 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S22>>::of(vec![]));;
        i_4_8522 = 0;;
        'l8: while (i_4_8522 < 2) {
            c_3_8512 = 0;; y_3_8501 = 1;;
            'l9: while (y_3_8501 <= h_3809) {
                if (A_3824.get(((y_3_8501 * s_3810) + (if (i_4_8522 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8512 = c_3_8512 + 1;
                }
                y_3_8501 = y_3_8501 + 1;
            }
            q_3_8531 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8522; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8512 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8512 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8542 = R::new(S22 { p_: JC::new(Ta::<i32>::new(((q_3_8531 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8531 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8531 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8531 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8542.clone());
            d_3_8510 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8522 * 40) as f64));;
            x_4_8507 = 0;;
            'l10: while (x_4_8507 < q_3_8531) {
                u_3805 = (((x_4_8507 as f64) + 0.5) / (q_3_8531 as f64));;
                j_3_8528 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8507 as f64) * 1.35)))));;
                if (i_4_8522 != 0) {
                    j_3_8528 = ((w_3808 - 1) - j_3_8528);;
                }
                g_4_8535 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8518 = self.f_cl_590_1((m::pow(g_4_8535, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8507 as f64) * 0.17) / sx_3806) + d_3_8510), 3.0) * 2.0) + self.f_nz_591(((((x_4_8507 as f64) * 0.45) / sx_3806) + d_3_8510), 9.0))))), 0.05, 1);;
                a_4_8519 = (1.0 - ((1.0 - a_3_8518) * m::min(1.0, ((x_4_8507 as f64) / 3.0))));;
                b_3_8516 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8507 as f64) * 0.09) / sx_3806) + d_3_8510), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8502 = (h_3809 - 1);;
                'l11: while (y_4_8502 >= 0) {
                    if (A_3824.get(((((y_4_8502 + 1) * s_3810) + j_3_8528) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8502 as f64);;
                        }
                        lo_3829 = (y_4_8502 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8502 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8502 = y_4_8502 - 1;
                }
                if ((x_4_8507 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8507 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8542.m_.r().set(x_4_8507, (0.85 * m::min(1.0, (((x_4_8507 + 1) as f64) / 4.0))));;
                y_5_8503 = 0;;
                'l12: while (y_5_8503 < h_3809) {
                    'c12: {
                        g_5_8536 = (b_3_8516 + ((((y_5_8503 as f64) + 0.5) - b_3_8516) / (if ((y_5_8503 as f64) < b_3_8516) { a_4_8519 } else { (0.2 + (0.8 * a_4_8519)) })));;
                        p_3_8525 = i64f(m::floor(g_5_8536));;
                        if (((p_3_8525 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8525 > (-5))) {
                            p_3_8525 = 0;;
                        }
                        c_4_8513 = ((y_5_8503 * q_3_8531) + x_4_8507);;
                        if ((p_3_8525 < 0) || (p_3_8525 >= h_3809)) {
                            e_4_8542.k_.r().seti(c_4_8513, 0);;
                            break 'c12;
                        }
                        e_4_8542.p_.r().seti(c_4_8513, ((p_3_8525 * w_3808) + j_3_8528));;
                        g_6_8537 = ((0.5 + (self.f_nz_591((((((x_4_8507 as f64) * 0.1) / sx_3806) + ((y_5_8503 as f64) * 0.05)) + d_3_8510), ((((y_5_8503 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8507 as f64) * 0.31) / sx_3806) + d_3_8510), ((((y_5_8503 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8542.k_.get(); let t15 = c_4_8513; let t16 = self.f_cl_590_0((((g_6_8537 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8525 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8542.k_.get(); let t18 = c_4_8513; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8507 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8538 = self.f_cl_590_0((((p_3_8525 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8542.v_.get(); let t22 = c_4_8513; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8538)) + (0.4 * self.f_nz_591(((((x_4_8507 as f64) * 0.13) / sx_3806) + d_3_8510), ((((y_5_8503 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8522 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8503 = y_5_8503 + 1;
                }
                x_4_8507 = x_4_8507 + 1;
            }
            i_4_8522 = i_4_8522 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8523 = 0;;
        'l13: while (i_5_8523 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8523)) {
                y_6_8504 = 0;;
                'l14: while (y_6_8504 < h_3809) {
                    'c14: {
                        x_5_8508 = 0;;
                        'l15: while ((x_5_8508 < w_3808) && (A_3824.get((((y_6_8504 + 1) * s_3810) + (if (i_5_8523 != 0) { (w_3808 - x_5_8508) } else { (x_5_8508 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8504 * w_3808) + (if (i_5_8523 != 0) { ((w_3808 - 1) - x_5_8508) } else { x_5_8508 })), 1);;
                            x_5_8508 = x_5_8508 + 1;
                        }
                        if (x_5_8508 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8529 = 0;;
                        'l16: while ((j_4_8529 < 26) && ((x_5_8508 + j_4_8529) < w_3808)) {
                            c_5_8514 = (if (i_5_8523 != 0) { (((w_3808 - 1) - x_5_8508) - j_4_8529) } else { (x_5_8508 + j_4_8529) });;
                            g_8_8539 = ((0.45 + (self.f_nz_591(((((c_5_8514 as f64) * 0.09) / sx_3806) + ((i_5_8523 * 40) as f64)), ((((y_6_8504 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8514 as f64) * 0.3) / sx_3806), ((((y_6_8504 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8504 * w_3808) + c_5_8514); let t26 = m::max(m_3827.F_.r().get(((y_6_8504 * w_3808) + c_5_8514)), (1.0 - self.f_cl_590_0((((j_4_8529 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8539, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8504 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8514 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8504 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8529 = j_4_8529 + 1;
                        }
                    }
                    y_6_8504 = y_6_8504 + 1;
                }
            }
            i_5_8523 = i_5_8523 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8526 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8532 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8526) + (((v3_3804 - 0.5) * q_4_8532) * 0.4)));;
        lo_3_8547 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8545 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8547 = { let a_ = f_3799.rest_.get(); hi_3_8545 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8547, hi_3_8545))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S19>, w_3834: f64, t_3835: f64) -> R<S19> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S21> = <R<S21>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8548: f64 = f64::NAN;
        let mut p_2_8549: i64 = 0;
        let mut p_3_8550: f64 = f64::NAN;
        let mut p_4_8551: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8552: i64 = 0;
        let mut a_3_8553: f64 = f64::NAN;
        let mut u_2_8554: f64 = f64::NAN;
        let mut u_3_8555: f64 = f64::NAN;
        let mut u_4_8556: f64 = f64::NAN;
        let mut i_3_8558: i64 = 0;
        let mut k_3_8560: f64 = f64::NAN;
        let mut k_4_8561: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8548 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8548 < 0.004) {
                f_3833.born_.set(1.0);;
                return f_3833.clone();
            }
            f_3833.on_.set(1.0);;
            {  let t3 = f_3833.storm_.get(); let n_ = t3 + 1.0; f_3833.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3833.id_.get(), f_3833.storm_.get(), f_3833.only_.get()); f_3833.kind_.set(t4); };
            f_3833.side_.set(1.0);;
            f_3833.clk_.set(1e-9);;
            f_3833.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3833.id_.get(), f_3833.storm_.get()) * 1.6)); f_3833.tb_.set(t5); };
            f_3833.ub_.set(9.01);;
            f_3833.bid_.set(-1.0);;
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8548) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8548);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8548);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8548 < 0.004)) {
            f_3833.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3833.bolt_.set(t7); t7 }; f_3833.flash_.set(t6); };
            return f_3833.clone();
        }
        f_3833.sl_.set(u_3837);;
        if (u_3837 == 0.0) {
            f_3833.side_.set(-1.0);;
        }
        n_3844 = (f_3833.from_.get() * f_3833.side_.get());;
        f_3833.X_.set(((f_3833.rest_.get() + (if (n_3844 < 0.0) { ((-u_3837) * ((((f_3833.rest_.get() + m_3841.w_.get()) + m_3841.L_.r().get(1)) - f_3833.x0_.get()) + 1.0)) } else { (u_3837 * (((f_3833.x1_.get() - f_3833.rest_.get()) + m_3841.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3837) * 1.8) * m::sin(((t_3835 * 0.045) + f_3833.id_.get())))));;
        if ((w_2_8548 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8548 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8552 = 0;;
            'l1: while (a_2_8552 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8552 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8549 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8549 > 0) && ((p_2_8549 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8549) - m_3841.ty_.r().geti(p_2_8549)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8552 = a_2_8552 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8550 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8550) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8550) as f64)) + (((m_3841.by_.r().getif(p_3_8550) - m_3841.ty_.r().getif(p_3_8550)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8553 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8551 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8551 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8558 = 0;;
            'l2: while (i_3_8558 < p_4_8551.len()) {
                'c2: {
                    u_2_8554 = (f_3833.ub_.get() - p_4_8551.at(i_3_8558)[0]);;
                    if (u_2_8554 < 0.0) {
                        break 'c2;
                    }
                    u_3_8555 = ((if (u_2_8554 < 0.07) { (u_2_8554 / 0.07) } else { m::exp(((-(u_2_8554 - 0.07)) * 4.2)) }) * p_4_8551.at(i_3_8558)[1]);;
                    if (u_3_8555 >= a_3_8553) {
                        a_3_8553 = u_3_8555;;
                        {  let t16 = ((if (((i_3_8558 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8558) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8558 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8558 = i_3_8558 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8556 = ((f_3833.ub_.get() - p_4_8551.at(1)[0]) - 0.03);;
                k_3_8560 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8556 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8556 < k_3_8560) { 1.0 } else { m::exp(((-(u_4_8556 - k_3_8560)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8561 = (self.f_cl_590_0(((w_2_8548 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8553 < 0.02) { 1e-9 } else { (a_3_8553 * k_4_8561) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8561)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_stormFlash_966(&self, k_6741: &R<S9>, S_6742: &R<S6>) {
        let mut t_6743: f64 = f64::NAN;
        let mut i_6744: i64 = 0;
        let mut u_6745: f64 = f64::NAN;
        let mut a_6746: f64 = f64::NAN;
        let mut q_6747: [f64; 4] = <[f64; 4]>::u();
        let mut w_6748: f64 = f64::NAN;
        t_6743 = (k_6741.t_.get() % 36.6);
        a_6746 = 0.0;
        q_6747 = self.g_FLT_6486.get(0);
        w_6748 = S_6742.w_.r().get(10);
        if (S_6742.w_.r().get(11) > w_6748) {
            w_6748 = (S_6742.w_.r().get(11) * 0.7);;
        }
        S_6742.d[19].set(0.0);;
        if (w_6748 < 0.3) {
            return;
        }
        i_6744 = 0;;
        'l1: while (i_6744 < 6) {
            if (t_6743 >= self.g_FLT_6486.at(i_6744)[0]) {
                q_6747 = self.g_FLT_6486.get(i_6744);;
                u_6745 = (t_6743 - q_6747[0]);;
                a_6746 = (if (u_6745 < 0.3) { (u_6745 / 0.3) } else { m::exp(((-(u_6745 - 0.3)) * 1.3)) });;
                a_6746 = (a_6746 * q_6747[3]);;
            }
            i_6744 = i_6744 + 1;
        }
        S_6742.d[19].set((if (a_6746 < 0.02) { 0.0 } else { (a_6746 * w_6748) }));;
        S_6742.d[20].set(q_6747[1]);;
        S_6742.d[21].set(q_6747[2]);;
    }

    fn f_flash_965(&self, k_6738: &R<S9>, S_6739: &R<S6>) {
        let mut f_6740: R<S19> = <R<S19>>::u();
        f_6740 = { let t0 = S_6739.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S20 { id_: Cell::new(Sym(145)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(45.0), top_: Cell::new(1.0), base_: Cell::new(30.0), ground_: Cell::new(45.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([22.0, 84.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(146)) })); S_6739.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6740, self.f_smooth01_150_2(S_6739.w_.r().get(10), 0.03, 0.9), k_6738.t_.get());
        if tr(f_6740.on_.get()) {
            S_6739.d[19].set(f_6740.flash_.get());;
            S_6739.d[20].set(f_6740.fx_.get());;
            S_6739.d[21].set(f_6740.fy_.get());;
        } else {
            self.f_stormFlash_966(&k_6738, &S_6739);
        }
    }

    fn f_events_1007(&self, k_7183: &R<S9>, S_7184: &R<S6>, on_7185: f64) {
        let mut T_7186: R<S16> = <R<S16>>::u();
        let mut G_7187: R<S17> = <R<S17>>::u();
        let mut dt_7188: f64 = f64::NAN;
        let mut E_7189: f64 = f64::NAN;
        let mut F_7190: f64 = f64::NAN;
        T_7186 = S_7184.tb_.get();
        G_7187 = S_7184.hd_.get();
        dt_7188 = k_7183.dt_.get();
        E_7189 = self.g_TUM_6564.getf(on_7185);
        F_7190 = self.g_HER_6565.getf(on_7185);
        if T_7186.on_.get() {
            {  let t0 = T_7186.x_.get(); let t1 = (t0 + (dt_7188 * (16.0 + (S_7184.d[7].get() * 26.0)))); T_7186.x_.set(t1);  };
            if (T_7186.x_.get() > 134.0) {
                T_7186.on_.set(false);;
                T_7186.t_.set(0.0);;
            }
        } else {
            {  let t2 = T_7186.t_.get(); let t3 = (t2 + dt_7188); T_7186.t_.set(t3);  };
            if (tr(E_7189) && (T_7186.t_.get() > E_7189)) {
                T_7186.on_.set(true);;
                T_7186.x_.set(-6.0);;
            }
        }
        if G_7187.on_.get() {
            {  let t4 = G_7187.x_.get(); let t5 = (t4 + (dt_7188 * 21.0)); G_7187.x_.set(t5);  };
            if (G_7187.x_.get() > 180.0) {
                G_7187.on_.set(false);;
                G_7187.t_.set(0.0);;
            }
        } else {
            {  let t6 = G_7187.t_.get(); let t7 = (t6 + dt_7188); G_7187.t_.set(t7);  };
            if (tr(F_7190) && (G_7187.t_.get() > F_7190)) {
                G_7187.on_.set(true);;
                G_7187.x_.set(-8.0);;
            }
        }
        {  let t8 = S_7184.d[26].get(); let t9 = (t8 + (dt_7188 * 3.6)); S_7184.d[26].set(t9);  };
        if (S_7184.d[26].get() > 214.0) {
            {  let t10 = S_7184.d[26].get(); let t11 = (t10 - 226.0); S_7184.d[26].set(t11);  };
        }
    }

    fn f_steps_969(&self, L_6762: &Arr<Arr<f64>>) -> Ta<f32> {
        let mut o_6763: Ta<f32> = <Ta<f32>>::u();
        let mut i_6764: i64 = 0;
        let mut q_6765: Arr<f64> = <Arr<f64>>::u();
        o_6763 = Ta::<f32>::new(180.0);
        i_6764 = 0;;
        'l1: while (i_6764 < 60) {
            q_6765 = L_6762.get(i64f(m::floor((((i_6764 * L_6762.len()) as f64) / 60.0))));;
            o_6763.set((i_6764 * 3), q_6765.get(0));;
            o_6763.set(((i_6764 * 3) + 1), q_6765.get(1));;
            o_6763.set(((i_6764 * 3) + 2), q_6765.get(2));;
            i_6764 = i_6764 + 1;
        }
        return o_6763.clone();
    }

    fn f_skyfill_974(&self, k_6796: &R<S9>, S_6797: &R<S6>, Q_6798: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6799: i64 = 0;
        let mut x_6800: i64 = 0;
        let mut j_6801: i64 = 0;
        let mut t_6802: f64 = f64::NAN;
        let mut a_6803: Arr<f64> = <Arr<f64>>::u();
        let mut b_6804: Arr<f64> = <Arr<f64>>::u();
        let mut q0_6805: f64 = f64::NAN;
        let mut q1_6806: f64 = f64::NAN;
        let mut q2_6807: f64 = f64::NAN;
        y_6799 = 0;;
        'l1: while (y_6799 < 45) {
            t_6802 = m::pow(self.f_clamp_2_0(((y_6799 as f64) / 44.0), 0, 1), 1.15);;
            if (t_6802 < 0.55) {
                a_6803 = Q_6798.get(0);;
                b_6804 = Q_6798.get(1);;
                t_6802 = (t_6802 / 0.55);;
            } else {
                a_6803 = Q_6798.get(1);;
                b_6804 = Q_6798.get(2);;
                t_6802 = ((t_6802 - 0.55) / 0.45);;
            }
            q0_6805 = (a_6803.get(0) + ((b_6804.get(0) - a_6803.get(0)) * t_6802));;
            q1_6806 = (a_6803.get(1) + ((b_6804.get(1) - a_6803.get(1)) * t_6802));;
            q2_6807 = (a_6803.get(2) + ((b_6804.get(2) - a_6803.get(2)) * t_6802));;
            x_6800 = 0;; j_6801 = ((y_6799 * 128) * 3);;
            'l2: while (x_6800 < 128) {
                l_g_fb_5.set(j_6801, q0_6805);;
                l_g_fb_5.set((j_6801 + 1), q1_6806);;
                l_g_fb_5.set((j_6801 + 2), q2_6807);;
                x_6800 = x_6800 + 1; j_6801 = (j_6801 + 3);;
            }
            y_6799 = y_6799 + 1;
        }
    }

    fn f_dot9_972_0(&self, x_6783: f64, y_6784: f64, q_6785: [f64; 3], a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = i64f(m::round(x_6783));;
        y_2_9526 = i64f(m::round(y_6784));;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785[0] - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785[1] - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785[2] - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_milky_976(&self, k_6816: &R<S9>, S_6817: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6818: f64 = f64::NAN;
        let mut i_6819: i64 = 0;
        let mut x_6820: i64 = 0;
        let mut y_6821: i64 = 0;
        let mut u_6822: f64 = f64::NAN;
        let mut d_6823: f64 = f64::NAN;
        let mut a_6824: f64 = f64::NAN;
        let mut r_6825: f64 = f64::NAN;
        let mut s_6826: f64 = f64::NAN;
        let mut q_6827: [f64; 5] = <[f64; 5]>::u();
        let mut v_2_9548: f64 = f64::NAN;
        let mut y_3_9550: f64 = f64::NAN;
        let mut x_3_9552: f64 = f64::NAN;
        let mut a_3_9555: i64 = 0;
        let mut d_3_9557: f64 = f64::NAN;
        let mut r_3_9559: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut s_3_9561: [f64; 3] = <[f64; 3]>::u();
        let mut s_4_9562: f64 = f64::NAN;
        let mut i_3_9565: i64 = 0;
        let mut i_4_9566: i64 = 0;
        v_6818 = (k_6816.nW_.get() * S_6817.w_.r().get(0));
        if !self.g_MW_6504.get().some() {
            self.g_MW_6504.set(Ta::<u8>::new(((128 * 45) as f64)));;
            y_6821 = 0;;
            'l1: while (y_6821 < 45) {
                x_6820 = 0;;
                'l2: while (x_6820 < 128) {
                    u_6822 = (((x_6820 as f64) - (60.0 + (((44 - y_6821) as f64) * 1.02))) + ((self.f_n2_947_0(((x_6820 as f64) * 0.1), (((y_6821 as f64) * 0.1) + 3.0)) - 0.5) * 7.0));;
                    a_6824 = (0.5 + ((0.5 * (y_6821 as f64)) / 44.0));;
                    d_6823 = (1.0 - (m::abs(u_6822) / (17.0 - ((y_6821 as f64) * 0.12))));;
                    r_6825 = (m::abs(((u_6822 - 1.5) + ((self.f_n2_947_1(((y_6821 as f64) * 0.16), 8) - 0.5) * 9.0))) / (2.6 + (1.6 * self.f_n2_947_1(((y_6821 as f64) * 0.2), 14))));;
                    s_6826 = (d_6823 + ((self.f_n2_947_0((((x_6820 as f64) * 0.17) + 7.0), ((y_6821 as f64) * 0.17)) - 0.5) * 0.7));;
                    self.g_MW_6504.r().seti(((y_6821 * 128) + x_6820), (if (s_6826 < 0.08) { 0 } else { (if ((r_6825 < 1.0) && (d_6823 > 0.3)) { 1 } else { (if (s_6826 < 0.34) { 1 } else { (if (s_6826 < 0.66) { 2 } else { (if (s_6826 < 0.98) { 3 } else { 4 }) }) }) }) }));;
                    x_6820 = x_6820 + 1;
                }
                y_6821 = y_6821 + 1;
            }
        }
        if (v_6818 > 0.03) {
            q_6827 = [0.0, 0.2, 0.42, 0.6, 0.8];;
            r_3_9559 = Arr::<[f64; 3]>::of(vec![self.f_C_1([92.0, 132.0, 216.0]), self.f_C_1([92.0, 132.0, 216.0]), self.f_C_1([140.0, 156.0, 240.0]), self.f_C_1([192.0, 184.0, 252.0]), self.f_C_1([252.0, 220.0, 244.0])]);;
            i_6819 = 0;;
            'l3: while (i_6819 < (128 * 45)) {
                'c3: {
                    a_3_9555 = self.g_MW_6504.r().geti(i_6819);;
                    if !(a_3_9555 != 0) {
                        break 'c3;
                    }
                    s_3_9561 = r_3_9559.get(a_3_9555);;
                    d_3_9557 = (vg(&q_6827, a_3_9555) * v_6818);;
                    if ((i_6819 < 2304) && ((i32i(i_6819) & i32i(127)) < 62)) {
                        d_3_9557 = (d_3_9557 * 0.6);;
                    }
                    { let t0 = (i_6819 * 3); let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((s_3_9561[0] - (l_g_fb_5.geti((i_6819 * 3)) as f64)) * d_3_9557)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = ((i_6819 * 3) + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((s_3_9561[1] - (l_g_fb_5.geti(((i_6819 * 3) + 1)) as f64)) * d_3_9557)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = ((i_6819 * 3) + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((s_3_9561[2] - (l_g_fb_5.geti(((i_6819 * 3) + 2)) as f64)) * d_3_9557)); l_g_fb_5.set(t6, t8);  };
                }
                i_6819 = i_6819 + 1;
            }
        }
        v_2_9548 = (k_6816.nW_.get() * k_6816.clr_.get());;
        if (v_2_9548 < 0.05) {
            return;
        }
        i_3_9565 = 0;;
        'l4: while (i_3_9565 < 74) {
            'c4: {
                x_3_9552 = (self.f_hsh_84_0(((i_3_9565 * 7) + 3)) * 128.0);;
                y_3_9550 = (self.f_hsh_84_0(((i_3_9565 * 5) + 2)) * 38.0);;
                if (i_3_9565 > 34) {
                    if (S_6817.w_.r().get(0) < 0.1) {
                        break 'c4;
                    }
                    y_3_9550 = (self.f_hsh_84_0(((i_3_9565 * 7) + 3)) * 42.0);;
                    x_3_9552 = ((60.0 + ((44.0 - y_3_9550) * 1.02)) + (((self.f_hsh_84_0((i_3_9565 * 11)) + self.f_hsh_84_0((i_3_9565 * 13))) - 1.0) * 13.0));;
                }
                if (((k_6816.moon_.get() > 0.05) && (m::abs((x_3_9552 - 29.0)) < 9.0)) && (m::abs((y_3_9550 - 24.0)) < 9.0)) {
                    break 'c4;
                }
                self.f_dot9_972_0(x_3_9552, y_3_9550, (if ((i_3_9565 % 5) != 0) { k_6816.sta_.get() } else { k_6816.stb_.get() }), (((v_2_9548 * (0.4 + (0.5 * self.f_hsh_84_0((i_3_9565 * 3))))) * (0.86 + (0.14 * m::sin(((k_6816.t_.get() * 0.7) + (i_3_9565 as f64)))))) * (if ((y_3_9550 < 18.0) && (x_3_9552 < 62.0)) { 0.6 } else { 1.0 })));
            }
            i_3_9565 = i_3_9565 + 1;
        }
        s_4_9562 = ((k_6816.t_.get() % 23.0) - 9.0);;
        if (((s_4_9562 > 0.0) && (s_4_9562 < 1.1)) && (S_6817.w_.r().get(0) > 0.6)) {
            i_4_9566 = 0;;
            'l5: while (i_4_9566 < 9) {
                self.f_dot9_972_0(((118.0 - (s_4_9562 * 34.0)) + (i_4_9566 as f64)), ((12.0 + (s_4_9562 * 12.0)) - ((i_4_9566 as f64) * 0.36)), k_6816.stb_.get(), ((k_6816.nW_.get() * (1.0 - ((i_4_9566 as f64) / 9.0))) * m::min(m::min(1.0, (s_4_9562 * 6.0)), ((1.1 - s_4_9562) * 4.0))));
                i_4_9566 = i_4_9566 + 1;
            }
        }
    }

    fn f_dot9_972_1(&self, x_6783: i64, y_6784: i64, q_6785: [f64; 3], a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = x_6783;;
        y_2_9526 = y_6784;;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785[0] - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785[1] - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785[2] - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_halo_621_0(&self, cx_4177: i64, cy_4178: i64, r_4179: i64, q_4180: [f64; 3], a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: i64 = 0;
        let mut j_4183: i64 = 0;
        let mut rr_4184: i64 = 0;
        let mut v_4185: i64 = 0;
        let mut n_4186: i64 = 0;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8672: [f64; 3] = <[f64; 3]>::u();
        let mut v_2_8674: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8672 = self.f_C_1(q_4180);;
        cx_4177 = (i32i(cx_4177) | i32i(0));;
        cy_4178 = (i32i(cy_4178) | i32i(0));;
        j_4183 = (-r_4179).max((-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64)) {
            i_4182 = (-r_4179).max((-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8674 = (1.0 - (m::sqrt((v_4185 as f64)) / (r_4179 as f64)));;
                    v_2_8674 = (v_2_8674 * ((a_4181 * (0.5 + (0.5 * v_2_8674))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128) + cx_4177) + i_4182) * 3);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4186)) as f64) * q_2_8672[0]) * f_4187) * v_2_8674)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4186 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 1))) as f64) * q_2_8672[1]) * f_4187) * v_2_8674)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4186 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 2))) as f64) * q_2_8672[2]) * f_4187) * v_2_8674)); l_g_fb_5.set(t6, t8);  };
                }
                i_4182 = i_4182 + 1;
            }
            j_4183 = j_4183 + 1;
        }
    }

    fn f_lights_975(&self, k_6808: &R<S9>, S_6809: &R<S6>, Q_6810: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6811: f64 = f64::NAN;
        let mut x_6812: i64 = 0;
        let mut y_6813: i64 = 0;
        let mut d_6814: f64 = f64::NAN;
        let mut j_6815: i64 = 0;
        let mut v_2_9536: f64 = f64::NAN;
        let mut y_2_9537: i64 = 0;
        let mut y_4_9539: i64 = 0;
        let mut x_3_9541: i64 = 0;
        let mut x_4_9542: i64 = 0;
        let mut d_2_9543: f64 = f64::NAN;
        let mut d_4_9545: f64 = f64::NAN;
        let mut d_5_9546: f64 = f64::NAN;
        v_6811 = k_6808.sun_.get();
        if (v_6811 > 0.03) {
            y_6813 = 12;;
            'l1: while (y_6813 < 45) {
                x_6812 = 0;;
                'l2: while (x_6812 < 100) {
                    d_6814 = (1.0 - (m::sqrt((((((x_6812 - 23) * (x_6812 - 23)) as f64) * 0.34) + ((((y_6813 - 40) * (y_6813 - 40)) as f64) * 1.7))) / 34.0));;
                    if (d_6814 > 0.0) {
                        j_6815 = (((y_6813 * 128) + x_6812) * 3);;
                        d_2_9543 = (((d_6814 * d_6814) * 0.62) * v_6811);;
                        { let t0 = j_6815; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(j_6815)) as f64) * d_2_9543)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6815 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((232 - l_g_fb_5.geti((j_6815 + 1))) as f64) * d_2_9543)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6815 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((((150 - l_g_fb_5.geti((j_6815 + 2))) as f64) * d_2_9543) * 0.7)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6812 = x_6812 + 1;
                }
                y_6813 = y_6813 + 1;
            }
            y_2_9537 = (-8);;
            'l3: while (y_2_9537 <= 4) {
                x_3_9541 = (-8);;
                'l4: while (x_3_9541 <= 8) {
                    d_4_9545 = (7.7 - m::sqrt((((x_3_9541 * x_3_9541) + (y_2_9537 * y_2_9537)) as f64)));;
                    if (d_4_9545 > 0.0) {
                        self.f_dot9_972_1((23 + x_3_9541), (40 + y_2_9537), k_6808.sunq_.get(), (m::min(1.0, d_4_9545) * v_6811));
                    }
                    x_3_9541 = x_3_9541 + 1;
                }
                y_2_9537 = y_2_9537 + 1;
            }
        }
        v_2_9536 = (k_6808.moon_.get() * (1.0 - self.f_smooth01_150_0(S_6809.w_.r().get(10), 0, 0.5)));;
        if (v_2_9536 > 0.03) {
            self.f_halo_621_0(29, 24, 17, [124.0, 156.0, 224.0], (0.32 * v_2_9536));
            y_4_9539 = (-5);;
            'l5: while (y_4_9539 <= 5) {
                x_4_9542 = (-5);;
                'l6: while (x_4_9542 <= 5) {
                    d_5_9546 = (4.5 - m::sqrt((((x_4_9542 * x_4_9542) + (y_4_9539 * y_4_9539)) as f64)));;
                    if (d_5_9546 > 0.0) {
                        self.f_dot9_972_1((29 + x_4_9542), (24 + y_4_9539), k_6808.moq_.get(), (m::min(1.0, d_5_9546) * v_2_9536));
                    }
                    x_4_9542 = x_4_9542 + 1;
                }
                y_4_9539 = y_4_9539 + 1;
            }
            self.f_dot9_972_1((29 - 1), (24 - 1), k_6808.mo2_.get(), v_2_9536);
            self.f_dot9_972_1((29 - 2), (24 - 1), k_6808.mo2_.get(), v_2_9536);
            self.f_dot9_972_1((29 + 1), (24 + 2), k_6808.mo2_.get(), v_2_9536);
            self.f_dot9_972_1((29 + 2), (24 + 1), k_6808.mo2_.get(), (v_2_9536 * 0.7));
        }
    }

    fn f_rainbow_984(&self, k_6954: &R<S9>, S_6955: &R<S6>) {
        let mut a_6956: f64 = f64::NAN;
        let mut x_6957: i64 = 0;
        let mut y_6958: i64 = 0;
        let mut d_6959: f64 = f64::NAN;
        a_6956 = S_6955.d[22].get();
        if (a_6956 < 0.02) {
            return;
        }
        y_6958 = 3;;
        'l1: while (y_6958 < 45) {
            x_6957 = 56;;
            'l2: while (x_6957 < 128) {
                d_6959 = m::sqrt(((((x_6957 - 116) * (x_6957 - 116)) + ((y_6958 - 60) * (y_6958 - 60))) as f64));;
                if ((d_6959 < 54.0) && (d_6959 >= 47.0)) {
                    self.f_dot9_972_1(x_6957, y_6958, self.g_RBQ_6524.get(5.min((i32f((((54.0 - d_6959) / 7.0) * 6.0)) | i32i(0)))), ((0.56 * a_6956) * m::min(m::min(1.0, ((54.0 - d_6959) * 1.2)), ((d_6959 - 46.4) * 1.2))));
                }
                x_6957 = x_6957 + 1;
            }
            y_6958 = y_6958 + 1;
        }
    }

    fn f_clouds_977(&self, k_6828: &R<S9>, S_6829: &R<S6>, R_6830: &Ta<f32>) {
        let l_g_OA_6506 = self.g_OA_6506.sl();
        let l_g_OB_6507 = self.g_OB_6507.sl();
        let l_g_ACT9_6508 = self.g_ACT9_6508.sl();
        let l_g_PR9_6512 = self.g_PR9_6512.sl();
        let l_g_PS9_6513 = self.g_PS9_6513.sl();
        let l_g_FR9_6514 = self.g_FR9_6514.sl();
        let l_g_DR9_6509 = self.g_DR9_6509.sl();
        let l_g_VR9_6510 = self.g_VR9_6510.sl();
        let l_g_AR9_6511 = self.g_AR9_6511.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6831: Ta<f64> = <Ta<f64>>::u();
        let mut na_6832: i64 = 0;
        let mut i_6833: i64 = 0;
        let mut x_6834: i64 = 0;
        let mut y_6835: i64 = 0;
        let mut n_6836: i64 = 0;
        let mut m_6837: R<S15> = <R<S15>>::u();
        let mut d_6838: f64 = f64::NAN;
        let mut v_6839: f64 = f64::NAN;
        let mut a_6840: f64 = f64::NAN;
        let mut j_6841: i64 = 0;
        let mut p_6842: i64 = 0;
        let mut q_6843: i64 = 0;
        let mut f_6844: f64 = f64::NAN;
        let mut ox_6845: f64 = f64::NAN;
        let mut e_6846: f64 = f64::NAN;
        let mut u_6847: f64 = f64::NAN;
        let mut dv_6848: f64 = f64::NAN;
        let mut uv_6849: f64 = f64::NAN;
        let mut nv_6850: f64 = f64::NAN;
        let mut p2_6851: i64 = 0;
        let mut wi_6852: f64 = f64::NAN;
        let mut V0_6853: Ta<f32> = <Ta<f32>>::u();
        let mut V1_6854: Ta<f32> = <Ta<f32>>::u();
        let mut V2_6855: Ta<f32> = <Ta<f32>>::u();
        let mut cl9_6856: f64 = f64::NAN;
        let mut g_6857: i64 = 0;
        let mut md_6858: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9567: i64 = 0;
        let mut i_3_9568: i64 = 0;
        let mut n_2_9569: i64 = 0;
        let mut n_3_9570: i64 = 0;
        let mut n_4_9571: i64 = 0;
        let mut x_3_9573: i64 = 0;
        let mut x_4_9574: i64 = 0;
        let mut p_3_9577: i64 = 0;
        let mut d_2_9591: f64 = f64::NAN;
        w_6831 = S_6829.w_.get();
        na_6832 = 0;
        dv_6848 = k_6828.dw_.get();
        uv_6849 = k_6828.uW_.get();
        nv_6850 = k_6828.nW_.get();
        cl9_6856 = ((3.0 * w_6831.get(0)) * nv_6850);
        i_6833 = 0;;
        'l1: while (i_6833 < 12) {
            'c1: {
                if (w_6831.get(i_6833) < 0.01) {
                    break 'c1;
                }
                l_g_OA_6506.set(i_6833, (S_6829.cx_.r().get(i_6833) * self.g_SPA_6484.get(i_6833)));;
                l_g_OB_6507.set(i_6833, (S_6829.cx_.r().get(i_6833) * self.g_SPB_6485.get(i_6833)));;
                if self.g_CA_6474.get(i_6833).some() {
                    l_g_ACT9_6508.seti({ let o_ = na_6832; na_6832 = o_ + 1; o_ }, i_6833);;
                }
            }
            i_6833 = i_6833 + 1;
        }
        if !(na_6832 != 0) {
            return;
        }
        n_6836 = 0;;
        'l2: while (n_6836 < na_6832) {
            i_2_9567 = l_g_ACT9_6508.geti(n_6836);;
            x_6834 = 0;;
            'l3: while (x_6834 < 128) {
                ox_6845 = (((x_6834 as f64) - l_g_OA_6506.get(i_2_9567)) + ((1024 * 256) as f64));;
                p_6842 = i64f(m::floor(ox_6845));;
                l_g_PR9_6512.seti(((n_6836 * 128) + x_6834), (i32i(p_6842) & i32i(255)));;
                l_g_PS9_6513.seti(((n_6836 * 128) + x_6834), (i32i((p_6842 + 1)) & i32i(255)));;
                l_g_FR9_6514.set(((n_6836 * 128) + x_6834), (ox_6845 - (p_6842 as f64)));;
                x_6834 = x_6834 + 1;
            }
            n_6836 = n_6836 + 1;
        }
        y_6835 = 0;;
        'l4: while (y_6835 < 45) {
            q_6843 = (y_6835 * 256);;
            let _ = self.g_DR9_6509.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_VR9_6510.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_AR9_6511.fill(1e-7, f64::NAN, f64::NAN);
            n_2_9569 = 0;;
            'l5: while (n_2_9569 < na_6832) {
                i_3_9568 = l_g_ACT9_6508.geti(n_2_9569);;
                m_6837 = self.g_CA_6474.get(i_3_9568);;
                wi_6852 = w_6831.get(i_3_9568);;
                md_6858 = m_6837.d_.get();;
                V0_6853 = m_6837.v_.r().get(0);;
                V1_6854 = m_6837.v_.r().get(1);;
                V2_6855 = m_6837.v_.r().get(2);;
                x_3_9573 = 0;;
                'l6: while (x_3_9573 < 128) {
                    g_6857 = ((n_2_9569 * 128) + x_3_9573);;
                    p_3_9577 = (q_6843 + l_g_PR9_6512.geti(g_6857));;
                    p2_6851 = (q_6843 + l_g_PS9_6513.geti(g_6857));;
                    f_6844 = l_g_FR9_6514.get(g_6857);;
                    e_6846 = (md_6858.get(p_3_9577) + ((md_6858.get(p2_6851) - md_6858.get(p_3_9577)) * f_6844));;
                    { let t0 = x_3_9573; let t1 = l_g_DR9_6509.get(t0); let t2 = (t1 + (wi_6852 * e_6846)); l_g_DR9_6509.set(t0, t2);  };
                    if (e_6846 > (-0.95)) {
                        u_6847 = (wi_6852 * (e_6846 + 1.0));;
                        { let t3 = x_3_9573; let t4 = l_g_VR9_6510.get(t3); let t5 = (t4 + (u_6847 * ((((V0_6853.get(p_3_9577) + ((V0_6853.get(p2_6851) - V0_6853.get(p_3_9577)) * f_6844)) * dv_6848) + ((V1_6854.get(p_3_9577) + ((V1_6854.get(p2_6851) - V1_6854.get(p_3_9577)) * f_6844)) * uv_6849)) + ((V2_6855.get(p_3_9577) + ((V2_6855.get(p2_6851) - V2_6855.get(p_3_9577)) * f_6844)) * nv_6850)))); l_g_VR9_6510.set(t3, t5);  };
                        { let t6 = x_3_9573; let t7 = l_g_AR9_6511.get(t6); let t8 = (t7 + u_6847); l_g_AR9_6511.set(t6, t8);  };
                    }
                    x_3_9573 = x_3_9573 + 1;
                }
                n_2_9569 = n_2_9569 + 1;
            }
            x_4_9574 = 0;; j_6841 = ((y_6835 * 128) * 3);;
            'l7: while (x_4_9574 < 128) {
                'c7: {
                    d_6838 = l_g_DR9_6509.get(x_4_9574);;
                    v_6839 = l_g_VR9_6510.get(x_4_9574);;
                    a_6840 = l_g_AR9_6511.get(x_4_9574);;
                    d_2_9591 = ((d_6838 * 1.6) - cl9_6856);;
                    if (d_2_9591 <= 0.02) {
                        break 'c7;
                    }
                    if (d_2_9591 > 1.0) {
                        d_2_9591 = 1.0;;
                    }
                    n_3_9570 = (i32f(((v_6839 / a_6840) * 60.0)) | i32i(0));;
                    n_4_9571 = (if (n_3_9570 < 0) { 0 } else { (if (n_3_9570 > 59) { 59 } else { n_3_9570 }) });;
                    n_4_9571 = (n_4_9571 * 3);;
                    { let t9 = j_6841; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((R_6830.get(n_4_9571) - (l_g_fb_5.geti(j_6841) as f64)) * d_2_9591)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (j_6841 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((R_6830.get((n_4_9571 + 1)) - (l_g_fb_5.geti((j_6841 + 1)) as f64)) * d_2_9591)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (j_6841 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((R_6830.get((n_4_9571 + 2)) - (l_g_fb_5.geti((j_6841 + 2)) as f64)) * d_2_9591)); l_g_fb_5.set(t15, t17);  };
                }
                x_4_9574 = x_4_9574 + 1; j_6841 = (j_6841 + 3);;
            }
            y_6835 = y_6835 + 1;
        }
    }

    fn f_lower_978(&self, k_6859: &R<S9>, S_6860: &R<S6>, R_6861: &Ta<f32>, i_6862: i64) {
        let l_g_OB_6507 = self.g_OB_6507.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6863: f64 = f64::NAN;
        let mut m_6864: R<S15> = <R<S15>>::u();
        let mut x_6865: i64 = 0;
        let mut y_6866: i64 = 0;
        let mut j_6867: i64 = 0;
        let mut p_6868: i64 = 0;
        let mut p2_6869: i64 = 0;
        let mut q_6870: i64 = 0;
        let mut f_6871: f64 = f64::NAN;
        let mut ox_6872: f64 = f64::NAN;
        let mut e_6873: f64 = f64::NAN;
        let mut v_6874: f64 = f64::NAN;
        let mut n_6875: i64 = 0;
        let mut dv_6876: f64 = f64::NAN;
        let mut uv_6877: f64 = f64::NAN;
        let mut nv_6878: f64 = f64::NAN;
        let mut th_6879: f64 = f64::NAN;
        let mut V0_6880: Ta<f32> = <Ta<f32>>::u();
        let mut V1_6881: Ta<f32> = <Ta<f32>>::u();
        let mut V2_6882: Ta<f32> = <Ta<f32>>::u();
        let mut e_2_9599: f64 = f64::NAN;
        let mut p_2_9601: i64 = 0;
        let mut n_2_9606: i64 = 0;
        w_6863 = S_6860.w_.r().get(i_6862);
        m_6864 = self.g_CB_6475.get(i_6862);
        dv_6876 = k_6859.dw_.get();
        uv_6877 = k_6859.uW_.get();
        nv_6878 = k_6859.nW_.get();
        th_6879 = ((1.0 - w_6863) * 1.6);
        if ((w_6863 < 0.02) || !m_6864.clone().some()) {
            return;
        }
        V0_6880 = m_6864.v_.r().get(0);;
        V1_6881 = m_6864.v_.r().get(1);;
        V2_6882 = m_6864.v_.r().get(2);;
        y_6866 = 3;;
        'l1: while (y_6866 < 45) {
            q_6870 = (y_6866 * 256);;
            ox_6872 = (l_g_OB_6507.get(i_6862) * (if (i_6862 == 1) { (if (y_6866 > 38) { 0.3 } else { (if (y_6866 > 31) { 0.55 } else { 1.0 }) }) } else { 1.0 }));;
            x_6865 = 0;; j_6867 = ((y_6866 * 128) * 3);;
            'l2: while (x_6865 < 128) {
                'c2: {
                    e_6873 = (((x_6865 as f64) - ox_6872) + ((1024 * 256) as f64));;
                    p_6868 = i64f(m::floor(e_6873));;
                    f_6871 = (e_6873 - (p_6868 as f64));;
                    p_2_9601 = (q_6870 + (i32i(p_6868) & i32i(255)));;
                    p2_6869 = (q_6870 + (i32i((p_2_9601 + 1)) & i32i(255)));;
                    e_2_9599 = (((m_6864.d_.r().get(p_2_9601) + ((m_6864.d_.r().get(p2_6869) - m_6864.d_.r().get(p_2_9601)) * f_6871)) - th_6879) * 1.6);;
                    if (e_2_9599 <= 0.02) {
                        break 'c2;
                    }
                    if (e_2_9599 > 1.0) {
                        e_2_9599 = 1.0;;
                    }
                    v_6874 = ((((V0_6880.get(p_2_9601) + ((V0_6880.get(p2_6869) - V0_6880.get(p_2_9601)) * f_6871)) * dv_6876) + ((V1_6881.get(p_2_9601) + ((V1_6881.get(p2_6869) - V1_6881.get(p_2_9601)) * f_6871)) * uv_6877)) + ((V2_6882.get(p_2_9601) + ((V2_6882.get(p2_6869) - V2_6882.get(p_2_9601)) * f_6871)) * nv_6878));;
                    n_6875 = (i32f((v_6874 * 60.0)) | i32i(0));;
                    n_2_9606 = (if (n_6875 > 59) { 59 } else { n_6875 });;
                    n_2_9606 = (n_2_9606 * 3);;
                    { let t0 = j_6867; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((R_6861.get(n_2_9606) - (l_g_fb_5.geti(j_6867) as f64)) * e_2_9599)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_6867 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((R_6861.get((n_2_9606 + 1)) - (l_g_fb_5.geti((j_6867 + 1)) as f64)) * e_2_9599)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_6867 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((R_6861.get((n_2_9606 + 2)) - (l_g_fb_5.geti((j_6867 + 2)) as f64)) * e_2_9599)); l_g_fb_5.set(t6, t8);  };
                }
                x_6865 = x_6865 + 1; j_6867 = (j_6867 + 3);;
            }
            y_6866 = y_6866 + 1;
        }
    }

    fn f_curtains_981(&self, k_6920: &R<S9>, S_6921: &R<S6>, q_6922: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6923: f64 = f64::NAN;
        let mut n_6924: i64 = 0;
        let mut V_6925: [f64; 4] = <[f64; 4]>::u();
        let mut x_6926: i64 = 0;
        let mut y_6927: i64 = 0;
        let mut c_6928: f64 = f64::NAN;
        let mut s_6929: f64 = f64::NAN;
        let mut a_6930: f64 = f64::NAN;
        let mut j_6931: i64 = 0;
        let mut u_6932: f64 = f64::NAN;
        let mut e_6933: f64 = f64::NAN;
        let mut y0_6934: i64 = 0;
        let mut e_2_9643: f64 = f64::NAN;
        w_6923 = S_6921.w_.r().get(5);
        y0_6934 = 13;
        if (w_6923 < 0.02) {
            return;
        }
        n_6924 = 0;;
        'l1: while (n_6924 < 4) {
            V_6925 = self.g_VEIL_6520.get(n_6924);;
            c_6928 = ((((V_6925[0] + (k_6920.t_.get() * V_6925[2])) + 30.0) % 230.0) - 60.0);;
            y_6927 = y0_6934;;
            'l2: while (y_6927 < 45) {
                a_6930 = ((w_6923 * V_6925[3]) * m::min(1.0, (((y_6927 - y0_6934) as f64) / 4.0)));;
                x_6926 = 0.max(i64f(m::floor(((c_6928 - V_6925[1]) - 2.0))));;
                'l3: while ((x_6926 as f64) < m::min(128.0, ((c_6928 + V_6925[1]) + 22.0))) {
                    'c3: {
                        s_6929 = (((x_6926 as f64) - (((y_6927 - y0_6934) as f64) * 0.62)) - c_6928);;
                        u_6932 = (1.0 - (m::abs(s_6929) / V_6925[1]));;
                        if (u_6932 <= 0.0) {
                            break 'c3;
                        }
                        e_6933 = self.f_n2_947_1(((s_6929 * 0.3) + ((n_6924 * 17) as f64)), 12);;
                        e_2_9643 = (a_6930 * (if (u_6932 < 0.2) { 0.45 } else { (if (e_6933 > 0.56) { 1.0 } else { (if (e_6933 > 0.4) { 0.8 } else { 0.64 }) }) }));;
                        j_6931 = (((y_6927 * 128) + x_6926) * 3);;
                        { let t0 = j_6931; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6922.get(0) - (l_g_fb_5.geti(j_6931) as f64)) * e_2_9643)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6931 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6922.get(1) - (l_g_fb_5.geti((j_6931 + 1)) as f64)) * e_2_9643)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6931 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6922.get(2) - (l_g_fb_5.geti((j_6931 + 2)) as f64)) * e_2_9643)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6926 = x_6926 + 1;
                }
                y_6927 = y_6927 + 1;
            }
            n_6924 = n_6924 + 1;
        }
    }

    fn f_dot9_972_2(&self, x_6783: i64, y_6784: i64, q_6785: &Arr<f64>, a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = x_6783;;
        y_2_9526 = y_6784;;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785.get(0) - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785.get(1) - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785.get(2) - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_shaft_982(&self, k_6935: &R<S9>, S_6936: &R<S6>) {
        let mut w_6937: f64 = f64::NAN;
        let mut x_6938: i64 = 0;
        let mut y_6939: i64 = 0;
        let mut a_6940: f64 = f64::NAN;
        let mut u_6941: f64 = f64::NAN;
        let mut a_2_9648: f64 = f64::NAN;
        w_6937 = S_6936.w_.r().get(7);
        if (w_6937 < 0.02) {
            return;
        }
        y_6939 = 21;;
        'l1: while (y_6939 < 45) {
            x_6938 = 44;;
            'l2: while (x_6938 < 106) {
                u_6941 = ((x_6938 as f64) - (((y_6939 - 21) as f64) * 0.35));;
                a_6940 = (self.f_n2_947_1((u_6941 * 0.3), 22) * m::min(m::min(1.0, ((u_6941 - 48.0) / 6.0)), ((92.0 - u_6941) / 6.0)));;
                a_2_9648 = (if (a_6940 > 0.5) { 0.62 } else { (if (a_6940 > 0.3) { 0.42 } else { (if (a_6940 > 0.12) { 0.2 } else { 0.0 }) }) });;
                if tr(a_2_9648) {
                    self.f_dot9_972_2(x_6938, y_6939, &k_6935.wt_.get(), ((a_2_9648 * w_6937) * 0.85));
                }
                x_6938 = x_6938 + 1;
            }
            y_6939 = y_6939 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S19>, hw_3880: &Arr<f64>, sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8578: f64 = f64::NAN;
        let mut u_4_8580: f64 = f64::NAN;
        let mut n_2_8582: i64 = 0;
        let mut n_3_8583: i64 = 0;
        c_3883 = f_3879.c_.get();
        i_3884 = 0;;
        'l1: while (i_3884 < 8) {
            if tones_3882.clone().some() {
                u_3886 = (((i_3884 as f64) / 7.0) * ((tones_3882.len() - 1) as f64));;
                k_3887 = (tones_3882.len() - 2).min(i64f(m::floor(u_3886)));;
                u_3886 = (u_3886 - (k_3887 as f64));;
                n_3885 = 0;;
                'l2: while (n_3885 < 3) {
                    c_3883.set(((i_3884 * 3) + n_3885), (tones_3882.at(k_3887).get(n_3885) + ((tones_3882.at((k_3887 + 1)).get(n_3885) - tones_3882.at(k_3887).get(n_3885)) * u_3886)));;
                    n_3885 = n_3885 + 1;
                }
            } else {
                n_2_8582 = 0;;
                'l3: while (n_2_8582 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8582), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8582) * hw_3880.get(0)) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8582) * hw_3880.get(1))) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8582) * hw_3880.get(2))));;
                    n_2_8582 = n_2_8582 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8578 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8578)) + (self.f_lum_601(&b_3889) * u_2_8578)));;
                    n_3_8583 = 0;;
                    'l4: while (n_3_8583 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8583) * (1.0 - u_2_8578)) + (b_3889.get(n_3_8583) * u_2_8578)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8583); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8583))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8583 = n_3_8583 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8580 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8580)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8580)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880.get(2))) - c_3883.get(23)) * u_4_8580)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S19>, hw_3846: &Arr<f64>) {
        let mut m_3847: R<S21> = <R<S21>>::u();
        let mut w_3848: f64 = f64::NAN;
        let mut h_3849: f64 = f64::NAN;
        let mut s_3850: f64 = f64::NAN;
        let mut A_3851: Ta<f32> = <Ta<f32>>::u();
        let mut H_3852: Ta<f32> = <Ta<f32>>::u();
        let mut U_3853: Ta<f32> = <Ta<f32>>::u();
        let mut r_3854: f64 = f64::NAN;
        let mut x_3855: i64 = 0;
        let mut y_3856: f64 = f64::NAN;
        let mut p_3857: f64 = f64::NAN;
        let mut q_3858: f64 = f64::NAN;
        let mut X_3859: f64 = f64::NAN;
        let mut Y_3860: f64 = f64::NAN;
        let mut i_3861: i64 = 0;
        let mut j_3862: i64 = 0;
        let mut u_3863: f64 = f64::NAN;
        let mut v_3864: f64 = f64::NAN;
        let mut a_3865: f64 = f64::NAN;
        let mut b_3866: f64 = f64::NAN;
        let mut c_3867: f64 = f64::NAN;
        let mut d_3868: f64 = f64::NAN;
        let mut e_3869: f64 = f64::NAN;
        let mut t_3870: f64 = f64::NAN;
        let mut fx_3871: f64 = f64::NAN;
        let mut fy_3872: f64 = f64::NAN;
        let mut ax_3873: f64 = f64::NAN;
        let mut ay_3874: f64 = f64::NAN;
        let mut hu_3875: f64 = f64::NAN;
        let mut hd_3876: f64 = f64::NAN;
        let mut g_3877: f64 = f64::NAN;
        let mut q_2_8565: f64 = f64::NAN;
        m_3847 = f_3845.m_.get();
        w_3848 = m_3847.w_.get();
        h_3849 = m_3847.h_.get();
        s_3850 = (w_3848 + 2.0);
        A_3851 = m_3847.A_.get();
        H_3852 = m_3847.H_.get();
        U_3853 = m_3847.U_.get();
        r_3854 = f_3845.row_.get();
        t_3870 = (f_3845.t_.get() + f_3845.id_.get());
        fx_3871 = (0.17 / m_3847.sx_.get());
        fy_3872 = (0.17 / m_3847.sy_.get());
        ax_3873 = (2.5 * m_3847.sx_.get());
        ay_3874 = (2.1 * m_3847.sy_.get());
        hu_3875 = hw_3846.get(1);
        hd_3876 = (hw_3846.get(0) + hw_3846.get(2));
        y_3856 = (if tr(f_3845.fresh_.get()) { 0.0 } else { r_3854 });;
        'l1: while (y_3856 < h_3849) {
            g_3877 = (1.0 - ((0.6 * y_3856) / h_3849));;
            x_3855 = 0;;
            'l2: while ((x_3855 as f64) < w_3848) {
                'c2: {
                    p_3857 = ((y_3856 * w_3848) + (x_3855 as f64));;
                    q_3858 = ((((y_3856 + 1.0) * s_3850) + (x_3855 as f64)) + 1.0);;
                    if (((((A_3851.getf(q_3858) + A_3851.getf((q_3858 - 1.0))) + A_3851.getf((q_3858 + 1.0))) + A_3851.getf((q_3858 - s_3850))) + A_3851.getf((q_3858 + s_3850))) == 0.0) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    X_3859 = (((x_3855 + 1) as f64) + ((self.f_nz_591(((x_3855 as f64) * fx_3871), ((y_3856 * fy_3872) + (t_3870 * 0.1))) * ax_3873) * g_3877));;
                    Y_3860 = ((y_3856 + 1.0) + ((self.f_nz_591((((x_3855 as f64) * fx_3871) + 31.0), (((y_3856 * fy_3872) + (t_3870 * 0.13)) + 9.0)) * ay_3874) * g_3877));;
                    if (X_3859 < 1.0) {
                        X_3859 = 1.0;;
                    } else {
                        if (X_3859 > w_3848) {
                            X_3859 = w_3848;;
                        }
                    }
                    if (Y_3860 < 1.0) {
                        Y_3860 = 1.0;;
                    } else {
                        if (Y_3860 > h_3849) {
                            Y_3860 = h_3849;;
                        }
                    }
                    i_3861 = (i32f(X_3859) | i32i(0));;
                    j_3862 = (i32f(Y_3860) | i32i(0));;
                    u_3863 = (X_3859 - (i_3861 as f64));;
                    v_3864 = (Y_3860 - (j_3862 as f64));;
                    q_2_8565 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8565) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8565 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8565 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8565 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8565) * a_3865) + (H_3852.getf((q_2_8565 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8565 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8565 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8565) * a_3865) + (U_3853.getf((q_2_8565 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8565 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8565 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3892: &R<S19>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S19>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S21> = <R<S21>>::u();
        let mut R_3901: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3902: i64 = 0;
        let mut x_3903: i64 = 0;
        let mut y_3904: f64 = f64::NAN;
        let mut r_3905: [f64; 4] = <[f64; 4]>::u();
        let mut a_3906: f64 = f64::NAN;
        let mut e_3907: f64 = f64::NAN;
        let mut j_3908: f64 = f64::NAN;
        let mut d_3909: i64 = 0;
        let mut xs_3910: i64 = 0;
        let mut x0_3911: f64 = f64::NAN;
        let mut x1_3912: f64 = f64::NAN;
        let mut sl_3913: f64 = f64::NAN;
        let mut n_3914: f64 = f64::NAN;
        let mut c_3915: Ta<f64> = <Ta<f64>>::u();
        let mut K_3916: f64 = f64::NAN;
        m_3900 = f_3894.m_.get();
        R_3901 = m_3900.rn_.get();
        c_3915 = f_3894.c_.get();
        K_3916 = (148.0 * m_3900.sx_.get());
        i_3902 = 0;;
        'l1: while (i_3902 < R_3901.len()) {
            r_3905 = R_3901.get(i_3902);;
            x0_3911 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[1]) } else { (r_3905[0] + 10.0) }) * m_3900.sx_.get());;
            x1_3912 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[0]) } else { (r_3905[1] + 10.0) }) * m_3900.sx_.get());;
            sl_3913 = (((if m_3900.fl_.get() { (-1) } else { 1 }) as f64) * r_3905[3]);;
            x_3903 = i64f(m::ceil(x0_3911));;
            'l2: while (((x_3903 as f64) < x1_3912) && ((x_3903 as f64) < K_3916)) {
                'c2: {
                    if (m_3900.by_.r().geti(x_3903) < 0) {
                        break 'c2;
                    }
                    e_3907 = ((m::min(m::min(1.0, ((((x_3903 as f64) - x0_3911) + 1.0) / (7.0 * m_3900.sx_.get()))), ((x1_3912 - (x_3903 as f64)) / (7.0 * m_3900.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3903 as f64) * 0.23) / m_3900.sx_.get()) + 7.0), ((f_3894.t_.get() * 0.14) + ((i_3902 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3903 as f64) * 0.7), ((f_3894.t_.get() * 0.3) + 20.0))))) * f_3894.rain_.get());;
                    if (e_3907 <= 0.02) {
                        break 'c2;
                    }
                    y_3904 = (m_3900.Y_.get() + (m_3900.by_.r().geti(x_3903) as f64));;
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603_0(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
                    d_3909 = 0;;
                    'l3: while ((d_3909 as f64) < n_3914) {
                        'c3: {
                            xs_3910 = ((X_3898 + x_3903) - i64f(m::round(((((y_3904 + (d_3909 as f64)) - m_3900.Y_.get()) - (26.0 * m_3900.sy_.get())) * sl_3913))));;
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !tr(mask_3899.getf((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)))))) {
                                break 'c3;
                            }
                            a_3906 = (e_3907 * (1.0 - ((d_3909 as f64) / n_3914)));;
                            j_3908 = ((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)) * 3.0);;
                            { let t0 = j_3908; let t1 = buf_3895.getif(t0); let t2 = ((t1 as f64) + ((c_3915.get(6) - (buf_3895.getif(j_3908) as f64)) * a_3906)); buf_3895.setf(t0, t2);  };
                            { let t3 = (j_3908 + 1.0); let t4 = buf_3895.getif(t3); let t5 = ((t4 as f64) + ((c_3915.get(7) - (buf_3895.getif((j_3908 + 1.0)) as f64)) * a_3906)); buf_3895.setf(t3, t5);  };
                            { let t6 = (j_3908 + 2.0); let t7 = buf_3895.getif(t6); let t8 = ((t7 as f64) + ((c_3915.get(8) - (buf_3895.getif((j_3908 + 2.0)) as f64)) * a_3906)); buf_3895.setf(t6, t8);  };
                        }
                        d_3909 = d_3909 + 1;
                    }
                }
                x_3903 = x_3903 + 1;
            }
            i_3902 = i_3902 + 1;
        }
    }

    fn f_R_607(&self, sd_3923: f64, r_3934: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3923, (50 + { let o_ = r_3934.get(); r_3934.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S19>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S19>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S21> = <R<S21>>::u();
        let mut sd_3923: f64 = f64::NAN;
        let mut i_3924: i64 = 0;
        let mut k_3925: i64 = 0;
        let mut x_3926: i64 = 0;
        let mut y_3927: f64 = f64::NAN;
        let mut y0_3928: f64 = f64::NAN;
        let mut g_3929: f64 = f64::NAN;
        let mut n_3930: i64 = 0;
        let mut d_3931: i64 = 0;
        let mut v_3932: f64 = f64::NAN;
        let mut run_3933: f64 = f64::NAN;
        let r_3934 = Cell::new(0);
        let mut bn_3935: i64 = 0;
        let mut bx_3936: f64 = f64::NAN;
        let mut by_3937: f64 = f64::NAN;
        let mut len_3938: f64 = f64::NAN;
        let mut ok_3939: i64 = 0;
        let mut S_3940: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3941: i64 = 0;
        let mut best_3942: i64 = 0;
        let mut bo_3943: f64 = f64::NAN;
        let mut xx_3944: f64 = f64::NAN;
        let mut lean_3945: f64 = f64::NAN;
        let mut lean_2_8601: f64 = f64::NAN;
        let mut run_2_8602: i64 = 0;
        let mut x_3_8604: i64 = 0;
        let mut k_3_8606: i64 = 0;
        let mut k_4_8607: f64 = f64::NAN;
        let mut k_5_8608: i64 = 0;
        let mut k_6_8609: i64 = 0;
        let mut k_7_8610: i64 = 0;
        let mut y0_3_8612: f64 = f64::NAN;
        let mut g_3_8614: f64 = f64::NAN;
        let mut n_3_8616: f64 = f64::NAN;
        let mut y_3_8619: f64 = f64::NAN;
        let mut y_4_8620: i64 = 0;
        let mut v_3_8622: f64 = f64::NAN;
        let mut v_4_8623: f64 = f64::NAN;
        let mut xx_2_8624: f64 = f64::NAN;
        let mut d_2_8625: i64 = 0;
        let mut i_3_8627: i64 = 0;
        let mut bn_3_8629: i64 = 0;
        m_3922 = f_3917.m_.get();
        sd_3923 = ((f_3917.id_.get() + (f_3917.storm_.get() * 31.0)) + (f_3917.nb_.get() * 7.0));
        r_3934.set(0);
        S_3940 = Arr::<[f64; 3]>::of(vec![]);
        best_3942 = (-1);
        bo_3943 = -1.0;
        f_3917.pn_.set(0.0);;
        f_3917.bid_.set(f_3917.nb_.get());;
        lean_3945 = ((f_3917.free_.get()[0] + f_3917.free_.get()[1]) / 2.0);;
        run_3933 = (((f_3917.free_.get()[1] - f_3917.free_.get()[0]) * 0.5) + 6.0);;
        tr_3941 = 0;;
        'l1: while (tr_3941 < 18) {
            'c1: {
                x_3926 = i64f(m::round((lean_3945 + (((self.f_R_607(sd_3923, &r_3934) * 2.0) - 1.0) * run_3933))));;
                if (((x_3926 as f64) < (f_3917.x0_.get() + 4.0)) || ((x_3926 as f64) > (f_3917.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3925 = (x_3926 - X_3918);;
                if (((k_3925 < 0) || ((k_3925 as f64) >= m_3922.w_.get())) || (m_3922.by_.r().geti(k_3925) < 0)) {
                    break 'c1;
                }
                y0_3928 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3925) as f64));;
                g_3929 = self.f_gnd_603_0(&f_3917, x_3926);;
                ok_3939 = { let a_ = 0; n_3930 = a_; a_ };;
                y_3927 = y0_3928;;
                'l2: while (y_3927 < g_3929) {
                    n_3930 = n_3930 + 1;
                    if (!mask_3921.clone().some() || ((tr(mask_3921.getf(((y_3927 * bw_3919) + (x_3926 as f64)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0))))) {
                        ok_3939 = ok_3939 + 1;
                    }
                    y_3927 = y_3927 + 1.0;
                }
                if (n_3930 < 4) {
                    break 'c1;
                }
                v_3932 = (((((ok_3939 as f64) / (n_3930 as f64)) + (0.35 * m::min(1.0, (((m_3922.by_.r().geti(k_3925) - m_3922.ty_.r().geti(k_3925)) as f64) / (17.0 * m_3922.sy_.get()))))) - ((0.25 * m::abs(((x_3926 as f64) - f_3917.px_.get()))) / (f_3917.x1_.get() - f_3917.x0_.get()))) + (0.1 * self.f_R_607(sd_3923, &r_3934)));;
                if ((((ok_3939 as f64) / (n_3930 as f64)) > 0.6) && (v_3932 > bo_3943)) {
                    bo_3943 = v_3932;;
                    best_3942 = x_3926;;
                }
            }
            tr_3941 = tr_3941 + 1;
        }
        if (best_3942 < 0) {
            return;
        }
        x_3_8604 = best_3942;;
        k_3_8606 = (x_3_8604 - X_3918);;
        y0_3_8612 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8606) as f64));;
        g_3_8614 = self.f_gnd_603_0(&f_3917, x_3_8604);;
        f_3917.bx_.set((x_3_8604 as f64));;
        f_3917.by_.set(y0_3_8612);;
        n_3_8616 = (g_3_8614 - y0_3_8612);;
        lean_2_8601 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8622 = 0.0;;
        run_2_8602 = 0;;
        xx_3944 = (x_3_8604 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8619 = (y0_3_8612 - 3.0);;
        'l3: while (y_3_8619 < g_3_8614) {
            if ({ let o_ = run_2_8602; run_2_8602 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8604 as f64))) > (3.0 + (n_3_8616 * 0.2))) { (if (xx_3944 > (x_3_8604 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8607 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8622 = (((d_3931 as f64) * (if (k_4_8607 < 0.3) { 0.2 } else { (if (k_4_8607 < 0.65) { 0.5 } else { (if (k_4_8607 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8601);;
                run_2_8602 = (if ((v_3_8622 * v_3_8622) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8622), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8608 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8619, (if (y_3_8619 < y0_3_8612) { (0.35 + (0.2 * ((y_3_8619 - y0_3_8612) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8608 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8608 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8608) {
                    self.f_put_606(bn_3935, y_3_8619, (if (y_3_8619 < y0_3_8612) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8608 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8619, v_3_8622]);
            y_3_8619 = y_3_8619 + 1.0;
        }
        bn_3_8629 = (if (n_3_8616 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8627 = 0;;
        'l5: while (i_3_8627 < bn_3_8629) {
            'c5: {
                k_6_8609 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8627 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8629 as f64))) * n_3_8616))));;
                if (k_6_8609 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8609)[0];;
                by_3937 = S_3940.at(k_6_8609)[1];;
                d_2_8625 = (if ((i_3_8627 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8625 = (-d_2_8625);;
                }
                len_3938 = m::min(((g_3_8614 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8616)))) as f64));;
                v_4_8623 = ((d_2_8625 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8624 = (bx_3936 + (d_2_8625 as f64));;
                y_4_8620 = 1;;
                'l6: while ((y_4_8620 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8624)), (by_3937 + (y_4_8620 as f64)), (0.72 - ((0.5 * (y_4_8620 as f64)) / len_3938)), &f_3917);
                    k_7_8610 = i64f(m::round(xx_2_8624));;
                    xx_2_8624 = (xx_2_8624 + (v_4_8623 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8624)) - k_7_8610)).abs() > 1) && ((y_4_8620 as f64) < len_3938)) {
                        self.f_put_606((k_7_8610 + d_2_8625), (by_3937 + (y_4_8620 as f64)), (0.66 - ((0.5 * (y_4_8620 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8620 = y_4_8620 + 1;
                }
            }
            i_3_8627 = i_3_8627 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S19>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7328: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_7328 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7328; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7328) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7328 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7328 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7328 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7328 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S19>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: &Arr<f64>, mask_3957: &Arr<f64>) {
        let mut i_3958: i64 = 0;
        let mut x_3959: i64 = 0;
        let mut y_3960: i64 = 0;
        let mut a_3961: f64 = f64::NAN;
        let mut k_3963: i64 = 0;
        let mut b_3964: f64 = f64::NAN;
        let mut core_3965: f64 = f64::NAN;
        let mut hr_3966: f64 = f64::NAN;
        let mut hg_3967: i64 = 0;
        let mut hb_3968: f64 = f64::NAN;
        let mut q_3969: f64 = f64::NAN;
        let mut q_2_8637: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956.get(1)));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956.get(1)));
        if !same(f_3951.bid_.get(), f_3951.nb_.get()) {
            self.f_forge_605(&f_3951, X_3955, bw_3953, bh_3954, &mask_3957);
        }
        k_3963 = 0;;
        'l1: while (k_3963 < 2) {
            i_3958 = 0;;
            'l2: while ((i_3958 as f64) < f_3951.pn_.get()) {
                x_3959 = f_3951.pp_.r().geti((i_3958 * 2));;
                y_3960 = f_3951.pp_.r().geti(((i_3958 * 2) + 1));;
                a_3961 = f_3951.pa_.r().get(i_3958);;
                if !(k_3963 != 0) {
                    q_3969 = (((0.3 * b_3964) * a_3961) * a_3961);;
                    if (q_3969 > 0.02) {
                        self.f_dot_609((x_3959 - 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                        self.f_dot_609((x_3959 + 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                    }
                } else {
                    q_2_8637 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8637)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8637)), (hb_3968 + ((246.0 - hb_3968) * q_2_8637)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S19>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: &Arr<f64>, sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S21> = <R<S21>>::u();
        let mut c_3986: Ta<f64> = <Ta<f64>>::u();
        let mut w_3987: f64 = f64::NAN;
        let mut h_3988: f64 = f64::NAN;
        let mut X_3989: i64 = 0;
        let mut Y_3990: f64 = f64::NAN;
        let mut x_3991: f64 = f64::NAN;
        let mut y_3992: i64 = 0;
        let mut p_3993: f64 = f64::NAN;
        let mut a_3994: f64 = f64::NAN;
        let mut v_3995: f64 = f64::NAN;
        let mut g_3996: f64 = f64::NAN;
        let mut i_3997: i64 = 0;
        let mut j_3998: f64 = f64::NAN;
        let mut k_3999: f64 = f64::NAN;
        let mut q_4000: f64 = f64::NAN;
        let mut n_4001: f64 = f64::NAN;
        let mut H_4002: f64 = f64::NAN;
        let mut xa_4003: f64 = f64::NAN;
        let mut xb_4004: f64 = f64::NAN;
        let mut F_4005: f64 = f64::NAN;
        let mut e_4006: i64 = 0;
        let mut Z_4007: f64 = f64::NAN;
        let mut E_4008: R<S22> = <R<S22>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8639: f64 = f64::NAN;
        let mut R_2_8640: f64 = f64::NAN;
        let mut x_3_8643: f64 = f64::NAN;
        let mut x_4_8644: f64 = f64::NAN;
        let mut v_3_8646: f64 = f64::NAN;
        let mut v_4_8647: f64 = f64::NAN;
        let mut v_5_8648: f64 = f64::NAN;
        let mut v_6_8649: f64 = f64::NAN;
        let mut v_7_8650: f64 = f64::NAN;
        let mut v_8_8651: f64 = f64::NAN;
        let mut y_3_8653: f64 = f64::NAN;
        let mut y_4_8654: f64 = f64::NAN;
        let mut E_2_8656: R<S22> = <R<S22>>::u();
        let mut q_2_8657: f64 = f64::NAN;
        let mut p_3_8659: f64 = f64::NAN;
        let mut j_3_8662: f64 = f64::NAN;
        let mut i_3_8666: f64 = f64::NAN;
        m_3985 = f_3977.m_.get();
        c_3986 = f_3977.c_.get();
        e_4006 = 0;
        Z_4007 = m::min(1.0, (f_3977.sl_.get() * 7.0));
        lv_4012 = f_3977.levels_.get();
        if (!tr(f_3977.on_.get()) || !m_3985.clone().some()) {
            return;
        }
        w_3987 = m_3985.w_.get();;
        h_3988 = m_3985.h_.get();;
        L_4009 = m_3985.L_.r().get(0);;
        M_4010 = m_3985.L_.r().get(1);;
        X_3989 = i64f(m::round(f_3977.X_.get()));;
        Y_3990 = m_3985.Y_.get();;
        self.f_ramp_602(&f_3977, &hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, &hw_3981);
        hz_4013 = (if sky_3982.clone().some() { sky_3982.get((sky_3982.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3977.rain_.get() > 0.0) {
            self.f_rain_604(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &mask_3984);
        }
        F_4005 = f_3977.flash_.get();;
        if (F_4005 > 0.01) {
            R_4011 = ((15.0 * m_3985.sx_.get()) + 2.0);;
            x_3991 = (-L_4009);;
            'l1: while (x_3991 < (w_3987 + M_4010)) {
                v_3995 = (((x_3991 + (X_3989 as f64)) - f_3977.fx_.get()) / R_4011);;
                m_3985.gx_.r().setf((x_3991 + 50.0), m::exp(((-v_3995) * v_3995)));;
                x_3991 = x_3991 + 1.0;
            }
            R_2_8640 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8646 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8640);;
                if (v_3_8646 > 0.0) {
                    v_3_8646 = (v_3_8646 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8646) * v_3_8646)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8653 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8653 < h_3988) && ((y_3_8653 + Y_3990) < f_3977.y1_.get())) && ((y_3_8653 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8653 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8643 = xa_4003;;
            'l4: while (x_3_8643 < xb_4004) {
                'c4: {
                    e_2_8639 = 0.0;;
                    if ((x_3_8643 < 0.0) || (x_3_8643 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8643 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8643 < 0.0) { (((y_3_8653 * L_4009) - 1.0) - x_3_8643) } else { (((y_3_8653 * M_4010) + x_3_8643) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8639 = E_4008.m_.r().getf((if (x_3_8643 < 0.0) { (-1.0 - x_3_8643) } else { (x_3_8643 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8653 * w_3987) + x_3_8643);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8643 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8643));;
                            } else {
                                if (x_3_8643 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8643 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8653 + Y_3990) * bw_3979) + x_3_8643) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8647 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8639 != 0.0) {
                        v_4_8647 = (v_4_8647 + ((E_4008.v_.r().getf(q_4000) - v_4_8647) * e_2_8639));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8643 + 50.0)) * m_3985.gy_.r().getf(y_3_8653));;
                        v_4_8647 = (v_4_8647 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8647))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8648 = ((((i64f(m::floor(((v_4_8647 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8648 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8648 = 7.99;;
                        }
                        k_3999 = (v_5_8648 - ((i32f(v_5_8648) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8648) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8647) | i32i(0));;
                        v_4_8647 = (v_4_8647 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8647 } else { (if (v_4_8647 > 0.68) { ((v_4_8647 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3997 > 7) && (F_4005 == 0.0)) {
                        i_3997 = 7;;
                        k_3999 = 0.0;;
                    } else {
                        if (i_3997 > 8) {
                            i_3997 = 9;;
                            k_3999 = 0.0;;
                        }
                    }
                    q_4000 = ((i_3997 * 3) as f64);;
                    j_3998 = (j_3998 * 3.0);;
                    n_4001 = (H_4002 * (1.0 - g_3996));;
                    v_6_8649 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8649 = (v_6_8649 + ((hz_4013.get(0) - v_6_8649) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8649 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8650 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8650 = (v_7_8650 + ((hz_4013.get(1) - v_7_8650) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8650 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8651 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8651 = (v_8_8651 + ((hz_4013.get(2) - v_8_8651) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8651 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8643 = x_3_8643 + 1.0;
            }
            y_3_8653 = y_3_8653 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8654 = f_3977.y0_.get();;
            'l5: while (y_4_8654 < Y_3990) {
                x_4_8644 = f_3977.x0_.get();;
                'l6: while (x_4_8644 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8659 = (x_4_8644 - (X_3989 as f64));;
                        if ((p_3_8659 < (-L_4009)) || (p_3_8659 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8659 < 0.0) || (p_3_8659 >= w_3987)) {
                            E_2_8656 = m_3985.en_.r().get((if (p_3_8659 < 0.0) { 0 } else { 1 }));;
                            q_2_8657 = (if (p_3_8659 < 0.0) { (-1.0 - p_3_8659) } else { (p_3_8659 - w_3987) });;
                            if ((E_2_8656.k_.r().getf(q_2_8657) * m_3985.a_.r().get(E_2_8656.p_.r().getif(q_2_8657))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8659) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8662 = (((y_4_8654 * bw_3979) + x_4_8644) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8662 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8666 = (((Y_3990 * bw_3979) + x_4_8644) * 3.0);;
                        buf_3978.setif(j_3_8662, buf_3978.getif(i_3_8666));;
                        buf_3978.setif((j_3_8662 + 1.0), buf_3978.getif((i_3_8666 + 1.0)));;
                        buf_3978.setif((j_3_8662 + 2.0), buf_3978.getif((i_3_8666 + 2.0)));;
                    }
                    x_4_8644 = x_4_8644 + 1.0;
                }
                y_4_8654 = y_4_8654 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &hw_3981, &mask_3984);
        }
    }

    fn f_tower_967(&self, k_6749: &R<S9>, S_6750: &R<S6>, Q_6751: &Arr<Arr<f64>>) {
        self.g_SHW_6490.set(0, k_6749.dw_.get());;
        self.g_SHW_6490.set(1, k_6749.uW_.get());;
        self.g_SHW_6490.set(2, k_6749.nW_.get());;
        self.f_draw_610(&S_6750.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_SHW_6490, &Arr::<Arr<f64>>::of(vec![Q_6751.get(0), Q_6751.get(1), Q_6751.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_dot9_972_3(&self, x_6783: f64, y_6784: i64, q_6785: &Arr<f64>, a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = i64f(m::round(x_6783));;
        y_2_9526 = y_6784;;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785.get(0) - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785.get(1) - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785.get(2) - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_twister_980(&self, k_6906: &R<S9>, S_6907: &R<S6>, off_6908: i64) {
        let mut g_6909: f64 = f64::NAN;
        let mut y_6910: i64 = 0;
        let mut x_6911: f64 = f64::NAN;
        let mut w_6912: f64 = f64::NAN;
        let mut f_6913: f64 = f64::NAN;
        let mut i_6914: i64 = 0;
        let mut t_6915: f64 = f64::NAN;
        let mut c_6916: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6917: Arr<f64> = <Arr<f64>>::u();
        let mut X_6918: f64 = f64::NAN;
        let mut e_6919: f64 = f64::NAN;
        let mut y_2_9629: i64 = 0;
        let mut f_3_9631: f64 = f64::NAN;
        let mut i_3_9635: i64 = 0;
        g_6909 = S_6907.d[14].get();
        t_6915 = k_6906.t_.get();
        c_6916 = k_6906.tq_.get();
        c2_6917 = k_6906.tq2_.get();
        X_6918 = ((67.0 + (m::sin((t_6915 * 0.07)) * 5.0)) - (off_6908 as f64));
        e_6919 = (29.0 + (g_6909 * 17.0));
        if (g_6909 < 0.02) {
            return;
        }
        y_6910 = 31;;
        'l1: while (((y_6910 as f64) < e_6919) && (y_6910 < 45)) {
            f_6913 = (((y_6910 - 29) as f64) / 16.0);;
            x_6911 = (((X_6918 + ((m::sin(((f_6913 * 3.1) + (t_6915 * 0.5))) * 2.0) * f_6913)) + ((f_6913 * f_6913) * 7.0)) - 1.5);;
            w_6912 = ((7.0 * m::sq((1.0 - f_6913))) + 1.6);;
            if (g_6909 < 1.0) {
                w_6912 = (w_6912 * self.f_clamp_2_2(((e_6919 - (y_6910 as f64)) / 5.0), 0.3, 1));;
            }
            i_6914 = i64f(m::round((x_6911 - (w_6912 / 2.0))));;
            'l2: while ((i_6914 as f64) < ((x_6911 + (w_6912 / 2.0)) - 0.2)) {
                self.f_dot9_972_2(i_6914, y_6910, &(if ((i_6914 as f64) < ((x_6911 - (w_6912 * 0.18)) + (m::sin(((t_6915 * 4.0) - ((y_6910 as f64) * 0.8))) * 0.4))) { c2_6917.clone() } else { c_6916.clone() }), f64::NAN);
                i_6914 = i_6914 + 1;
            }
            S_6907.d[25].set(x_6911);;
            y_6910 = y_6910 + 1;
        }
        if (g_6909 > 0.95) {
            i_3_9635 = (-5);;
            'l3: while (i_3_9635 <= 5) {
                f_3_9631 = ((self.f_n2_947_0((((i_3_9635 as f64) * 0.8) + (t_6915 * 1.3)), ((t_6915 * 0.7) + 5.0)) * 3.6) - ((i_3_9635.abs() as f64) * 0.36));;
                y_2_9629 = 0;;
                'l4: while ((y_2_9629 as f64) < f_3_9631) {
                    self.f_dot9_972_3((S_6907.d[25].get() + (i_3_9635 as f64)), (44 - y_2_9629), &c2_6917, 0.8);
                    y_2_9629 = y_2_9629 + 1;
                }
                i_3_9635 = i_3_9635 + 1;
            }
        }
    }

    fn f_shelf_979(&self, k_6883: &R<S9>, S_6884: &R<S6>, R_6885: &Ta<f32>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6886: f64 = f64::NAN;
        let mut n_6887: i64 = 0;
        let mut x_6888: i64 = 0;
        let mut y_6889: i64 = 0;
        let mut j_6890: i64 = 0;
        let mut T_6891: [f64; 6] = <[f64; 6]>::u();
        let mut u_6892: f64 = f64::NAN;
        let mut b_6893: f64 = f64::NAN;
        let mut b0_6894: f64 = f64::NAN;
        let mut v_6895: f64 = f64::NAN;
        let mut a_6896: f64 = f64::NAN;
        let mut off_6897: i64 = 0;
        let mut t_6898: f64 = f64::NAN;
        let mut q_6899: f64 = f64::NAN;
        let mut l_6900: f64 = f64::NAN;
        let mut r_6901: f64 = f64::NAN;
        let mut RQ_6902: Arr<f64> = <Arr<f64>>::u();
        let mut e_6903: f64 = f64::NAN;
        let mut s_6904: i64 = 0;
        let mut B_6905: Ta<f64> = <Ta<f64>>::u();
        let mut x_2_9608: i64 = 0;
        let mut s_3_9610: i64 = 0;
        let mut e_3_9612: i64 = 0;
        let mut v_3_9614: f64 = f64::NAN;
        let mut y_3_9616: i64 = 0;
        let mut a_3_9618: f64 = f64::NAN;
        let mut j_3_9620: i64 = 0;
        let mut j_4_9621: i64 = 0;
        w_6886 = S_6884.w_.r().get(11);
        t_6898 = k_6883.t_.get();
        RQ_6902 = k_6883.rq_.get();
        B_6905 = S_6884.sb_.get();
        if (w_6886 < 0.01) {
            return;
        }
        off_6897 = i64f(m::round((m::pow((1.0 - self.f_smooth01_150_0(w_6886, 0, 0.92)), 1.3) * 175.0)));;
        x_6888 = 0;;
        'l1: while (x_6888 < 128) {
            s_6904 = (x_6888 + off_6897);;
            e_6903 = self.f_clamp_2_0((((50 - s_6904) as f64) / 26.0), 0, 1);;
            if (e_6903 > 0.0) {
                v_6895 = (if (self.f_n2_947_1((((x_6888 as f64) * 0.17) - (t_6898 * 0.35)), 41) > 0.5) { 0.92 } else { 0.74 });;
                y_6889 = 8;;
                'l2: while (y_6889 < 45) {
                    'c2: {
                        a_6896 = (self.f_clamp_2_0(((((50 - s_6904) as f64) - (((y_6889 - 20) as f64) * 0.45)) / 12.0), 0, 1) * v_6895);;
                        if (a_6896 <= 0.0) {
                            break 'c2;
                        }
                        j_6890 = (((y_6889 * 128) + x_6888) * 3);;
                        { let t0 = j_6890; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((RQ_6902.get(0) - (l_g_fb_5.geti(j_6890) as f64)) * a_6896)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6890 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((RQ_6902.get(1) - (l_g_fb_5.geti((j_6890 + 1)) as f64)) * a_6896)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6890 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((RQ_6902.get(2) - (l_g_fb_5.geti((j_6890 + 2)) as f64)) * a_6896)); l_g_fb_5.set(t6, t8);  };
                    }
                    y_6889 = y_6889 + 1;
                }
            }
            B_6905.seti(x_6888, 0);;
            x_6888 = x_6888 + 1;
        }
        n_6887 = 0;;
        'l3: while (n_6887 < 4) {
            T_6891 = self.g_TIER_6517.get(n_6887);;
            x_2_9608 = 0;;
            'l4: while (x_2_9608 < 128) {
                'c4: {
                    s_3_9610 = (x_2_9608 + off_6897);;
                    u_6892 = (((s_3_9610 as f64) - T_6891[0]) / (if ((s_3_9610 as f64) < T_6891[0]) { T_6891[1] } else { T_6891[2] }));;
                    if ((u_6892 <= -1.0) || (u_6892 >= 1.0)) {
                        break 'c4;
                    }
                    q_6899 = m::sqrt((1.0 - (u_6892 * u_6892)));;
                    a_3_9618 = m::asin(u_6892);;
                    r_6901 = (((self.f_n2_947_1(((((a_3_9618 * T_6891[5]) * 2.2) - (t_6898 * 0.16)) + 20.0), ((n_6887 * 7) + 3)) - 0.5) * 2.4) + ((self.f_n2_947_1(((((a_3_9618 * T_6891[5]) * 7.0) - (t_6898 * 0.5)) + 20.0), ((n_6887 * 5) + 9)) - 0.5) * 1.6));;
                    b_6893 = ((T_6891[4] + ((T_6891[3] - T_6891[4]) * m::pow(q_6899, 0.5))) + (r_6901 * m::min(0.8, q_6899)));;
                    b0_6894 = (if (n_6887 != 0) { B_6905.get(x_2_9608) } else { -2.0 });;
                    if (b_6893 <= b0_6894) {
                        break 'c4;
                    }
                    y_3_9616 = 0.max(i64f(m::ceil(b0_6894)));;
                    'l5: while ((y_3_9616 as f64) < b_6893) {
                        l_6900 = (((y_3_9616 as f64) - b0_6894) / (b_6893 - b0_6894));;
                        v_3_9614 = (((if ((((y_3_9616 as f64) - b0_6894) < 2.2) && (n_6887 != 0)) { 0.02 } else { (0.1 + (0.62 * l_6900)) }) + (if (u_6892 > 0.0) { (u_6892 * 0.42) } else { (u_6892 * 0.24) })) + ((self.f_n2_947_0((((((a_3_9618 * T_6891[5]) * 4.5) - (t_6898 * 0.42)) + ((y_3_9616 as f64) * 0.12)) + 20.0), (((y_3_9616 as f64) * 0.2) + ((n_6887 * 9) as f64))) - 0.5) * 0.34));;
                        j_3_9620 = (i32f((v_3_9614 * 60.0)) | i32i(0));;
                        j_4_9621 = ((if (j_3_9620 < 0) { 0 } else { (if (j_3_9620 > 59) { 59 } else { j_3_9620 }) }) * 3);;
                        e_3_9612 = (((y_3_9616 * 128) + x_2_9608) * 3);;
                        a_3_9618 = m::min(1.0, ((b_6893 - (y_3_9616 as f64)) * 1.6));;
                        { let t9 = e_3_9612; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((R_6885.get(j_4_9621) - (l_g_fb_5.geti(e_3_9612) as f64)) * a_3_9618)); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (e_3_9612 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((R_6885.get((j_4_9621 + 1)) - (l_g_fb_5.geti((e_3_9612 + 1)) as f64)) * a_3_9618)); l_g_fb_5.set(t12, t14);  };
                        { let t15 = (e_3_9612 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((R_6885.get((j_4_9621 + 2)) - (l_g_fb_5.geti((e_3_9612 + 2)) as f64)) * a_3_9618)); l_g_fb_5.set(t15, t17);  };
                        y_3_9616 = y_3_9616 + 1;
                    }
                    B_6905.set(x_2_9608, b_6893);;
                }
                x_2_9608 = x_2_9608 + 1;
            }
            n_6887 = n_6887 + 1;
        }
        self.f_twister_980(&k_6883, &S_6884, off_6897);
    }

    fn f_sht_988_0(&self, u_6967: f64, z_6968: f64) -> f64 {
        let mut z_6968 = z_6968;
        z_6968 = ((i32f(z_6968) & i32i(127)) as f64);;
        if (z_6968 > 63.0) {
            z_6968 = (127.0 - z_6968);;
        }
        return self.g_SHT_6535.r().get((i32i(i32f(z_6968) << (8 & 31)) + (i32i(i64f(m::floor(u_6967))) & i32i(255))));
    }

    fn f_plain_989(&self, k_6969: &R<S9>, S_6970: &R<S6>, Q_6971: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6972: f64 = f64::NAN;
        let mut R_6973: Ta<f32> = <Ta<f32>>::u();
        let mut y_6974: i64 = 0;
        let mut x_6975: i64 = 0;
        let mut i_6976: i64 = 0;
        let mut j_6977: i64 = 0;
        let mut v_6978: f64 = f64::NAN;
        let mut n_6979: i64 = 0;
        let mut q0_6980: f64 = f64::NAN;
        let mut q1_6981: f64 = f64::NAN;
        let mut q2_6982: f64 = f64::NAN;
        let mut f_6983: f64 = f64::NAN;
        let mut c_6984: Arr<f64> = <Arr<f64>>::u();
        let mut t_6985: f64 = f64::NAN;
        let mut dw_6986: f64 = f64::NAN;
        let mut uw_6987: f64 = f64::NAN;
        let mut nw_6988: f64 = f64::NAN;
        let mut FA_6989: Arr<f64> = <Arr<f64>>::u();
        let mut WA_6990: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6991: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6992: Arr<f64> = <Arr<f64>>::u();
        let mut cov_6993: f64 = f64::NAN;
        let mut am_6994: f64 = f64::NAN;
        let mut g1_6995: f64 = f64::NAN;
        let mut sh_6996: f64 = f64::NAN;
        let mut D_6997: Arr<f64> = <Arr<f64>>::u();
        let mut so_6998: f64 = f64::NAN;
        let mut rd_6999: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7000: Arr<f64> = <Arr<f64>>::u();
        let mut gm_7001: Arr<f64> = <Arr<f64>>::u();
        let mut fw_7002: f64 = f64::NAN;
        let mut sn_7003: f64 = f64::NAN;
        let mut WT_7004: Arr<f64> = <Arr<f64>>::u();
        let mut h_7005: f64 = f64::NAN;
        let mut wl_7006: Arr<f64> = <Arr<f64>>::u();
        let mut kr_7007: f64 = f64::NAN;
        let mut c_2_9668: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9669: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_9675: f64 = f64::NAN;
        let mut a_4_9676: f64 = f64::NAN;
        let mut a_5_9677: f64 = f64::NAN;
        let mut a_6_9678: f64 = f64::NAN;
        let mut a_7_9679: f64 = f64::NAN;
        let mut a_8_9680: f64 = f64::NAN;
        let mut a_9_9681: f64 = f64::NAN;
        let mut a_10_9682: f64 = f64::NAN;
        let mut a_11_9683: f64 = f64::NAN;
        R_6973 = self.f_steps_969(&Arr::<Arr<f64>>::of(vec![Q_6971.get(10), self.f_mix_615(&Q_6971.get(10), &Q_6971.get(9), 0.5), Q_6971.get(9), self.f_mix_615(&Q_6971.get(9), &Q_6971.get(8), 0.5), Q_6971.get(8), self.f_mix_615(&Q_6971.get(8), &k_6969.wt_.get(), 0.4)]));
        t_6985 = k_6969.t_.get();
        dw_6986 = k_6969.dw_.get();
        uw_6987 = k_6969.uW_.get();
        nw_6988 = k_6969.nW_.get();
        FA_6989 = Q_6971.get(7);
        WA_6990 = Q_6971.get(11);
        sc_6991 = k_6969.sc_.get();
        s2_6992 = k_6969.sc2_.get();
        cov_6993 = S_6970.d[5].get();
        am_6994 = (0.12 + (S_6970.d[7].get() * 0.42));
        g1_6995 = ((S_6970.d[16].get() * 5.0) * 3.2);
        sh_6996 = k_6969.shade_.get();
        D_6997 = k_6969.shq_.get();
        so_6998 = (S_6970.d[18].get() * 3.0);
        rd_6999 = k_6969.rd_.get();
        r2_7000 = k_6969.rd2_.get();
        gm_7001 = Q_6971.get(9);
        fw_7002 = (S_6970.d[6].get() * 0.3);
        sn_7003 = S_6970.d[8].get();
        WT_7004 = k_6969.wt_.get();
        wl_7006 = k_6969.wl_.get();
        kr_7007 = (1.0 - (cov_6993 * 0.94));
        y_6974 = 45;;
        'l1: while (y_6974 < 64) {
            x_6975 = 0;; i_6976 = (y_6974 * 128);; j_6977 = (i_6976 * 3);;
            'l2: while (x_6975 < 128) {
                f_6983 = self.g_GR_6527.r().get(i_6976);;
                if ((f_6983 > 0.0) && (f_6983 < 1.0)) {
                    h_7005 = (if (f_6983 < 0.5) { (f_6983 - 0.26) } else { (f_6983 - 0.74) });;
                    if (h_7005 < 0.0) {
                        h_7005 = (-h_7005);;
                    }
                    c_6984 = (if (h_7005 < 0.09) { r2_7000.clone() } else { rd_6999.clone() });;
                    q0_6980 = c_6984.get(0);;
                    q1_6981 = c_6984.get(1);;
                    q2_6982 = c_6984.get(2);;
                    if (((y_6974 > 48) && (f_6983 > 0.42)) && (f_6983 < 0.58)) {
                        q0_6980 = (q0_6980 + ((gm_7001.get(0) - q0_6980) * 0.5));;
                        q1_6981 = (q1_6981 + ((gm_7001.get(1) - q1_6981) * 0.5));;
                        q2_6982 = (q2_6982 + ((gm_7001.get(2) - q2_6982) * 0.5));;
                    }
                    if (cov_6993 > 0.02) {
                        a_6972 = (cov_6993 * (if (h_7005 < 0.09) { 0.8 } else { 1.0 }));;
                        c_2_9668 = (if (h_7005 < 0.09) { s2_6992.clone() } else { sc_6991.clone() });;
                        q0_6980 = (q0_6980 + ((c_2_9668.get(0) - q0_6980) * a_6972));;
                        q1_6981 = (q1_6981 + ((c_2_9668.get(1) - q1_6981) * a_6972));;
                        q2_6982 = (q2_6982 + ((c_2_9668.get(2) - q2_6982) * a_6972));;
                    }
                    if ((fw_7002 > (h_7005 + 0.02)) && (y_6974 > 45)) {
                        q0_6980 = WA_6990.get(0);;
                        q1_6981 = WA_6990.get(1);;
                        q2_6982 = WA_6990.get(2);;
                        a_3_9675 = (self.f_n2_947_0(((x_6975 as f64) * 0.3), (((y_6974 as f64) * 1.1) - (t_6985 * 1.4))) - 0.56);;
                        if (a_3_9675 > 0.0) {
                            a_4_9676 = 0.45;;
                            q0_6980 = (q0_6980 + ((wl_7006.get(0) - q0_6980) * a_4_9676));;
                            q1_6981 = (q1_6981 + ((wl_7006.get(1) - q1_6981) * a_4_9676));;
                            q2_6982 = (q2_6982 + ((wl_7006.get(2) - q2_6982) * a_4_9676));;
                        }
                    }
                } else {
                    v_6978 = (((self.g_GA_6528.r().get(i_6976) * dw_6986) + (self.g_GB_6529.r().get(i_6976) * uw_6987)) + (self.g_GN_6530.r().get(i_6976) * nw_6988));;
                    a_5_9677 = (self.f_sht_988_0(((self.g_GU_6532.r().get(i_6976) - g1_6995) + 4096.0), (self.g_GZ_6533.r().get(i_6976) + (self.g_GU_6532.r().get(i_6976) * 0.05))) - 0.5);;
                    v_6978 = (v_6978 + (((((if (a_5_9677 > 0.03) { ((a_5_9677 - 0.03) * 2.3) } else { (a_5_9677 * 0.8) }) * am_6994) * kr_7007) * (1.0 - (self.g_GF_6531.r().get(i_6976) * 0.8))) * 2.0));;
                    n_6979 = (i32f((v_6978 * 60.0)) | i32i(0));;
                    if (n_6979 < 0) {
                        n_6979 = 0;;
                    }
                    if (n_6979 > 59) {
                        n_6979 = 59;;
                    }
                    n_6979 = (n_6979 * 3);;
                    q0_6980 = R_6973.get(n_6979);;
                    q1_6981 = R_6973.get((n_6979 + 1));;
                    q2_6982 = R_6973.get((n_6979 + 2));;
                    a_6_9678 = self.g_GF_6531.r().get(i_6976);;
                    if (a_6_9678 > 0.0) {
                        a_6_9678 = (a_6_9678 * 0.7);;
                        q0_6980 = (q0_6980 + ((FA_6989.get(0) - q0_6980) * a_6_9678));;
                        q1_6981 = (q1_6981 + ((FA_6989.get(1) - q1_6981) * a_6_9678));;
                        q2_6982 = (q2_6982 + ((FA_6989.get(2) - q2_6982) * a_6_9678));;
                    }
                    if (cov_6993 > 0.02) {
                        a_7_9679 = self.f_clamp_2_0((((cov_6993 * 1.4) - self.g_GC_6534.r().get(i_6976)) * 5.0), 0, 1);;
                        c_3_9669 = (if (v_6978 > 0.48) { sc_6991.clone() } else { s2_6992.clone() });;
                        q0_6980 = (q0_6980 + ((c_3_9669.get(0) - q0_6980) * a_7_9679));;
                        q1_6981 = (q1_6981 + ((c_3_9669.get(1) - q1_6981) * a_7_9679));;
                        q2_6982 = (q2_6982 + ((c_3_9669.get(2) - q2_6982) * a_7_9679));;
                    }
                }
                if (sn_7003 > 0.03) {
                    a_8_9680 = (m::abs((((y_6974 as f64) - 50.3) + ((self.f_n2_947_1(((x_6975 as f64) * 0.07), 3) - 0.5) * 2.4))) + (self.f_n2_947_0(((x_6975 as f64) * 0.45), ((y_6974 as f64) * 0.9)) * 1.3));;
                    if (a_8_9680 < (3.1 * sn_7003)) {
                        a_9_9681 = 0.92;;
                        q0_6980 = (q0_6980 + ((WT_7004.get(0) - q0_6980) * a_9_9681));;
                        q1_6981 = (q1_6981 + ((WT_7004.get(1) - q1_6981) * a_9_9681));;
                        q2_6982 = (q2_6982 + ((WT_7004.get(2) - q2_6982) * a_9_9681));;
                    }
                }
                if (sh_6996 > 0.02) {
                    a_10_9682 = (self.f_sht_988_0((((self.g_GU_6532.r().get(i_6976) * 0.42) - so_6998) + 8192.0), ((self.g_GZ_6533.r().get(i_6976) * 0.32) + 21.0)) - 0.48);;
                    if (a_10_9682 > 0.0) {
                        a_11_9683 = (m::min(0.56, (a_10_9682 * 14.0)) * sh_6996);;
                        q0_6980 = (q0_6980 + ((D_6997.get(0) - q0_6980) * a_11_9683));;
                        q1_6981 = (q1_6981 + ((D_6997.get(1) - q1_6981) * a_11_9683));;
                        q2_6982 = (q2_6982 + ((D_6997.get(2) - q2_6982) * a_11_9683));;
                    }
                }
                l_g_fb_5.set(j_6977, q0_6980);;
                l_g_fb_5.set((j_6977 + 1), q1_6981);;
                l_g_fb_5.set((j_6977 + 2), q2_6982);;
                x_6975 = x_6975 + 1; i_6976 = i_6976 + 1; j_6977 = (j_6977 + 3);;
            }
            y_6974 = y_6974 + 1;
        }
    }

    fn f_R9_971_0(&self, x_6771: i64, y_6772: i64, w_6773: i64, h_6774: i64, q_6775: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6776: i64 = 0;
        let mut b_6777: i64 = 0;
        let mut c_6778: i64 = 0;
        let mut d_6779: i64 = 0;
        let mut i_6780: i64 = 0;
        let mut j_6781: i64 = 0;
        let mut n_6782: i64 = 0;
        a_6776 = 0.max(x_6771);
        b_6777 = 128.min((x_6771 + w_6773));
        c_6778 = 0.max(y_6772);
        d_6779 = 64.min((y_6772 + h_6774));
        j_6781 = c_6778;;
        'l1: while (j_6781 < d_6779) {
            i_6780 = a_6776;;
            'l2: while (i_6780 < b_6777) {
                n_6782 = (((j_6781 * 128) + i_6780) * 3);;
                l_g_fb_5.set(n_6782, q_6775.get(0));;
                l_g_fb_5.set((n_6782 + 1), q_6775.get(1));;
                l_g_fb_5.set((n_6782 + 2), q_6775.get(2));;
                i_6780 = i_6780 + 1;
            }
            j_6781 = j_6781 + 1;
        }
    }

    fn f_P_991(&self, x_7022: i64, y_7023: i64, w_7024: i64, h_7025: i64, q_7026: &Arr<f64>, hz_7011: &Arr<f64>, f_7018: f64) {
        let mut q_2_9688: Arr<f64> = <Arr<f64>>::u();
        q_2_9688 = self.f_mix_615(&hz_7011, &q_7026, f_7018);;
        self.f_R9_971_0(x_7022, y_7023, w_7024, h_7025, &q_2_9688);
    }

    fn f_far_990(&self, k_7008: &R<S9>, S_7009: &R<S6>, Q_7010: &Arr<Arr<f64>>) {
        let mut hz_7011: Arr<f64> = <Arr<f64>>::u();
        let mut a_7012: Arr<f64> = <Arr<f64>>::u();
        let mut b_7013: Arr<f64> = <Arr<f64>>::u();
        let mut r_7014: Arr<f64> = <Arr<f64>>::u();
        let mut i_7015: i64 = 0;
        let mut x_7016: i64 = 0;
        let mut f_7018: f64 = f64::NAN;
        let mut X_7019: f64 = f64::NAN;
        let mut d_7020: Arr<f64> = <Arr<f64>>::u();
        hz_7011 = Q_7010.get(2);
        a_7012 = self.f_nq_970(&k_7008, [244.0, 232.0, 220.0]);
        b_7013 = self.f_nq_970(&k_7008, [168.0, 164.0, 196.0]);
        r_7014 = self.f_nq_970(&k_7008, [216.0, 120.0, 104.0]);
        f_7018 = (((0.86 - (S_7009.w_.r().get(6) * 0.4)) - (S_7009.w_.r().get(4) * 0.3)) - (S_7009.w_.r().get(9) * 0.2));
        X_7019 = S_7009.d[26].get();
        d_7020 = self.f_mix_615(&self.f_nq_970(&k_7008, [84.0, 80.0, 124.0]), &hz_7011, 0.15);
        if (k_7008.sun_.get() > 0.05) {
            a_7012 = self.f_mix_615(&a_7012, &Q_7010.get(10), (0.62 * k_7008.sun_.get()));;
            b_7013 = self.f_mix_615(&b_7013, &Q_7010.get(10), (0.8 * k_7008.sun_.get()));;
            r_7014 = self.f_mix_615(&r_7014, &Q_7010.get(10), (0.5 * k_7008.sun_.get()));;
        }
        self.f_P_991(18, 36, 5, 9, &a_7012, &hz_7011, f_7018);
        self.f_P_991(21, 36, 2, 9, &b_7013, &hz_7011, f_7018);
        self.f_P_991(19, 34, 3, 2, &a_7012, &hz_7011, f_7018);
        self.f_P_991(21, 34, 1, 2, &b_7013, &hz_7011, f_7018);
        self.f_P_991(18, 35, 1, 1, &r_7014, &hz_7011, f_7018);
        self.f_P_991(22, 35, 1, 1, &r_7014, &hz_7011, f_7018);
        self.f_P_991(23, 40, 5, 5, &a_7012, &hz_7011, f_7018);
        self.f_P_991(26, 40, 2, 5, &b_7013, &hz_7011, f_7018);
        self.f_P_991(23, 39, 5, 1, &r_7014, &hz_7011, f_7018);
        if (S_7009.d[5].get() > 0.5) {
            self.f_P_991(18, 35, 5, 1, &k_7008.sc_.get(), &hz_7011, f_7018);
            self.f_P_991(23, 39, 5, 1, &k_7008.sc_.get(), &hz_7011, f_7018);
        }
        if (S_7009.d[15].get() > 0.05) {
            self.f_dot9_972_1(20, 38, self.f_C_1([255.0, 208.0, 112.0]), (S_7009.d[15].get() * f_7018));
        }
        if (S_7009.w_.r().get(4) < 0.9) {
            i_7015 = 12;;
            'l1: while (i_7015 >= 0) {
                'c1: {
                    x_7016 = (i64f(m::round(X_7019)) - (i_7015 * 6));;
                    if ((x_7016 < (-7)) || (x_7016 > 128)) {
                        break 'c1;
                    }
                    if !(i_7015 != 0) {
                        self.f_P_991(x_7016, 43, 6, 2, &self.f_nq_970(&k_7008, [232.0, 80.0, 72.0]), &hz_7011, f_7018);
                        self.f_P_991(x_7016, 42, 3, 1, &self.f_nq_970(&k_7008, [232.0, 80.0, 72.0]), &hz_7011, f_7018);
                        self.f_P_991((x_7016 + 4), 43, 1, 1, &a_7012, &hz_7011, f_7018);
                    } else {
                        self.f_P_991(x_7016, (if ((i_7015 % 4) == 2) { 43 } else { 42 }), 5, (if ((i_7015 % 4) == 2) { 2 } else { 3 }), &self.f_nq_970(&k_7008, self.g_CAR_6541.get((i_7015 - 1))), &hz_7011, f_7018);
                        if ((i_7015 % 3) == 1) {
                            self.f_P_991((x_7016 + 1), 42, 3, 1, &self.f_mix_615(&self.f_nq_970(&k_7008, self.g_CAR_6541.get((i_7015 - 1))), &k_7008.wt_.get(), 0.35), &hz_7011, f_7018);
                        }
                        if (S_7009.d[5].get() > 0.4) {
                            self.f_P_991(x_7016, (if ((i_7015 % 4) == 2) { 42 } else { 41 }), 5, 1, &k_7008.sc_.get(), &hz_7011, f_7018);
                        }
                        self.f_P_991((x_7016 + 5), 44, 1, 1, &self.f_mix_615(&d_7020, &hz_7011, 0.4), &hz_7011, f_7018);
                    }
                }
                i_7015 = i_7015 - 1;
            }
        }
    }

    fn f_beam_983(&self, k_6942: &R<S9>, S_6943: &R<S6>, Q_6944: &Arr<Arr<f64>>, y0_6945: i64, y1_6946: i64) {
        let mut v_6947: f64 = f64::NAN;
        let mut x_6948: i64 = 0;
        let mut y_6949: i64 = 0;
        let mut c_6950: f64 = f64::NAN;
        let mut h_6951: f64 = f64::NAN;
        let mut q_6952: Arr<f64> = <Arr<f64>>::u();
        let mut f_6953: f64 = f64::NAN;
        let mut f_2_9650: f64 = f64::NAN;
        v_6947 = S_6943.d[13].get();
        q_6952 = k_6942.bmq_.get();
        if (v_6947 < 0.03) {
            return;
        }
        y_6949 = y0_6945;;
        'l1: while (y_6949 < y1_6946) {
            'c1: {
                f_6953 = (((y_6949 - 14) as f64) / 31.0);;
                c_6950 = ((S_6943.d[24].get() - 7.0) + (f_6953 * 9.0));;
                h_6951 = (6.0 + (f_6953 * 4.0));;
                if (y_6949 >= 45) {
                    f_2_9650 = (((y_6949 - 50) as f64) / 5.4);;
                    if ((f_2_9650 * f_2_9650) >= 1.0) {
                        break 'c1;
                    }
                    h_6951 = ((12.0 * m::sqrt((1.0 - (f_2_9650 * f_2_9650)))) + (self.f_n2_947_1(((y_6949 as f64) * 0.7), 5) * 4.0));;
                    c_6950 = (S_6943.d[24].get() + 3.0);;
                }
                x_6948 = i64f(m::ceil((c_6950 - h_6951)));;
                'l2: while ((x_6948 as f64) < (c_6950 + h_6951)) {
                    self.f_dot9_972_2(x_6948, y_6949, &q_6952, (v_6947 * (if (y_6949 >= 45) { 0.42 } else { ((if (m::abs((((x_6948 as f64) - c_6950) + (h_6951 * 0.3))) < (h_6951 * 0.4)) { 0.42 } else { (if (m::abs((((x_6948 as f64) - c_6950) - (h_6951 * 0.72))) < (h_6951 * 0.2)) { 0.36 } else { 0.18 }) }) * m::min(1.0, (((y_6949 - 13) as f64) / 16.0))) })));
                    x_6948 = x_6948 + 1;
                }
            }
            y_6949 = y_6949 + 1;
        }
    }

    fn f_R9_971_1(&self, x_6771: f64, y_6772: f64, w_6773: i64, h_6774: i64, q_6775: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6776: f64 = f64::NAN;
        let mut b_6777: f64 = f64::NAN;
        let mut c_6778: f64 = f64::NAN;
        let mut d_6779: f64 = f64::NAN;
        let mut i_6780: f64 = f64::NAN;
        let mut j_6781: f64 = f64::NAN;
        let mut n_6782: f64 = f64::NAN;
        a_6776 = m::max(0.0, x_6771);
        b_6777 = m::min(128.0, (x_6771 + (w_6773 as f64)));
        c_6778 = m::max(0.0, y_6772);
        d_6779 = m::min(64.0, (y_6772 + (h_6774 as f64)));
        j_6781 = c_6778;;
        'l1: while (j_6781 < d_6779) {
            i_6780 = a_6776;;
            'l2: while (i_6780 < b_6777) {
                n_6782 = (((j_6781 * 128.0) + i_6780) * 3.0);;
                l_g_fb_5.setf(n_6782, q_6775.get(0));;
                l_g_fb_5.setf((n_6782 + 1.0), q_6775.get(1));;
                l_g_fb_5.setf((n_6782 + 2.0), q_6775.get(2));;
                i_6780 = i_6780 + 1.0;
            }
            j_6781 = j_6781 + 1.0;
        }
    }

    fn f_pools_1012(&self, k_7226: &R<S9>, S_7227: &R<S6>, Q_7228: &Arr<Arr<f64>>) {
        let mut v_7229: f64 = f64::NAN;
        let mut i_7230: i64 = 0;
        let mut p_7231: [f64; 3] = <[f64; 3]>::u();
        let mut r_7232: i64 = 0;
        let mut w_7233: Arr<f64> = <Arr<f64>>::u();
        let mut e_7234: Arr<f64> = <Arr<f64>>::u();
        let mut l_7235: Arr<f64> = <Arr<f64>>::u();
        let mut t_7236: i64 = 0;
        v_7229 = S_7227.d[10].get();
        w_7233 = Q_7228.get(11);
        e_7234 = k_7226.sc_.get();
        l_7235 = k_7226.wl_.get();
        if (v_7229 < 0.05) {
            return;
        }
        i_7230 = 0;;
        'l1: while (i_7230 < 7) {
            'c1: {
                p_7231 = self.g_PUD_6574.get(i_7230);;
                r_7232 = i64f(m::round((p_7231[2] * self.f_clamp_2_0(((v_7229 * 1.6) - ((i_7230 as f64) * 0.09)), 0, 1))));;
                if (r_7232 < 2) {
                    break 'c1;
                }
                self.f_R9_971_1((p_7231[0] - (r_7232 as f64)), p_7231[1], ((r_7232 * 2) + 1), 1, &w_7233);
                self.f_R9_971_1(((p_7231[0] - (r_7232 as f64)) + 2.0), (p_7231[1] - 1.0), ((r_7232 * 2) - 3), 1, &w_7233);
                self.f_R9_971_1(((p_7231[0] - (r_7232 as f64)) + 3.0), (p_7231[1] + 1.0), ((r_7232 * 2) - 4), 1, &w_7233);
                t_7236 = i64f(m::round((((k_7226.t_.get() * 2.0) + ((i_7230 * 5) as f64)) % ((r_7232 * 2) as f64))));;
                self.f_R9_971_1(((p_7231[0] - (r_7232 as f64)) + (1.max((t_7236 - 1)) as f64)), p_7231[1], 3, 1, &l_7235);
                if (S_7227.d[12].get() > 0.2) {
                    self.f_R9_971_1(((p_7231[0] - (r_7232 as f64)) - 1.0), p_7231[1], 3, 1, &e_7234);
                    self.f_R9_971_1(((p_7231[0] - (r_7232 as f64)) + 1.0), (p_7231[1] - 1.0), 3, 1, &e_7234);
                    self.f_R9_971_1(((p_7231[0] + (r_7232 as f64)) - 2.0), (p_7231[1] + 1.0), 4, 1, &e_7234);
                    self.f_R9_971_1(((p_7231[0] + (r_7232 as f64)) - 1.0), p_7231[1], 3, 1, &e_7234);
                }
            }
            i_7230 = i_7230 + 1;
        }
    }

    fn f_stones_1011(&self, k_7220: &R<S9>, S_7221: &R<S6>) {
        let mut i_7222: i64 = 0;
        let mut v_7223: f64 = f64::NAN;
        let mut x_7224: f64 = f64::NAN;
        let mut y_7225: f64 = f64::NAN;
        v_7223 = S_7221.d[8].get();
        if (v_7223 < 0.03) {
            return;
        }
        i_7222 = 0;;
        'l1: while (i_7222 < 70) {
            'c1: {
                if (self.f_hsh_84_0(((i_7222 * 3) + 9)) > v_7223) {
                    break 'c1;
                }
                y_7225 = (47.0 + (m::pow(self.f_hsh_84_0((i_7222 * 11)), 0.8) * 16.0));;
                x_7224 = (self.f_hsh_84_0(((i_7222 * 7) + 2)) * 128.0);;
                self.f_R9_971_0((i32f(x_7224) | i32i(0)), (i32f(y_7225) | i32i(0)), (if (y_7225 > 54.0) { 2 } else { 1 }), 1, &k_7220.wt_.get());
                if (((i32i(i_7222) & i32i(1)) != 0) && (y_7225 > 53.0)) {
                    self.f_R9_971_0(((i32f(x_7224) | i32i(0)) - 1), ((i32f(y_7225) | i32i(0)) + 1), 4, 1, &k_7220.sc2_.get());
                }
            }
            i_7222 = i_7222 + 1;
        }
    }

    fn f_dot9_972_4(&self, x_6783: i64, y_6784: f64, q_6785: &Arr<f64>, a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = x_6783;;
        y_2_9526 = i64f(m::round(y_6784));;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785.get(0) - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785.get(1) - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785.get(2) - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_dot9_972_5(&self, x_6783: f64, y_6784: f64, q_6785: &Arr<f64>, a_6786: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6786 = a_6786;
        let mut n_6787: i64 = 0;
        let mut x_2_9525: i64 = 0;
        let mut y_2_9526: i64 = 0;
        x_2_9525 = i64f(m::round(x_6783));;
        y_2_9526 = i64f(m::round(y_6784));;
        if ((((x_2_9525 < 0) || (x_2_9525 >= 128)) || (y_2_9526 < 0)) || (y_2_9526 >= 64)) {
            return;
        }
        n_6787 = (((y_2_9526 * 128) + x_2_9525) * 3);
        if a_6786.is_nan() {
            a_6786 = 1.0;;
        }
        { let t0 = n_6787; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6785.get(0) - (l_g_fb_5.geti(n_6787) as f64)) * a_6786)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6787 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6785.get(1) - (l_g_fb_5.geti((n_6787 + 1)) as f64)) * a_6786)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6787 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6785.get(2) - (l_g_fb_5.geti((n_6787 + 2)) as f64)) * a_6786)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_shades_1013(&self, k_7237: &R<S9>, S_7238: &R<S6>) {
        let mut v_7239: f64 = f64::NAN;
        let mut i_7240: i64 = 0;
        let mut n_7241: i64 = 0;
        let mut q_7242: Arr<f64> = <Arr<f64>>::u();
        let mut a_7243: f64 = f64::NAN;
        let mut v_2_9799: f64 = f64::NAN;
        let mut i_2_9800: i64 = 0;
        let mut n_2_9801: i64 = 0;
        v_7239 = m::max(k_7237.sun_.get(), (k_7237.moon_.get() * 0.6));
        q_7242 = k_7237.shq_.get();
        v_2_9799 = m::max(v_7239, ((S_7238.w_.r().get(10) * k_7237.dw_.get()) * 0.6));;
        if (k_7237.dw_.get() > 0.5) {
            i_7240 = 0;;
            'l1: while (i_7240 < 30) {
                self.f_dot9_972_2((100 + i_7240), 52, &q_7242, 0.4);
                i_7240 = i_7240 + 1;
            }
            return;
        }
        if (v_2_9799 < 0.04) {
            return;
        }
        n_7241 = 0;;
        'l2: while (n_7241 < 34) {
            a_7243 = ((0.5 * v_2_9799) * (1.0 - ((n_7241 as f64) / 44.0)));;
            self.f_dot9_972_2((94 + n_7241), (53 + (if (n_7241 > 12) { 1 } else { 0 })), &q_7242, a_7243);
            if (n_7241 > 5) {
                self.f_dot9_972_2((94 + n_7241), 52, &q_7242, (a_7243 * 1.3));
                self.f_dot9_972_2((94 + n_7241), 54, &q_7242, a_7243);
            }
            self.f_dot9_972_4((11 + n_7241), (59.0 + ((n_7241 as f64) * 0.08)), &q_7242, (a_7243 * 1.2));
            self.f_dot9_972_4((11 + n_7241), (60.0 + ((n_7241 as f64) * 0.08)), &q_7242, a_7243);
            if (n_7241 < 18) {
                self.f_dot9_972_2((35 + n_7241), 52, &q_7242, a_7243);
            }
            n_7241 = n_7241 + 1;
        }
        i_2_9800 = 0;;
        'l3: while (i_2_9800 < 6) {
            n_2_9801 = 0;;
            'l4: while ((n_2_9801 as f64) < (self.g_FEN_6551.at(i_2_9800)[2] * 2.0)) {
                self.f_dot9_972_5(((self.g_FEN_6551.at(i_2_9800)[0] + 1.0) + (n_2_9801 as f64)), (self.g_FEN_6551.at(i_2_9800)[1] + 1.0), &q_7242, (0.45 * v_2_9799));
                n_2_9801 = n_2_9801 + 1;
            }
            i_2_9800 = i_2_9800 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1388: f64, a_1389: f64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / ((b_1390 as f64) - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_dust_1006(&self, k_7175: &R<S9>, S_7176: &R<S6>) {
        let mut v_7177: f64 = f64::NAN;
        let mut x_7178: i64 = 0;
        let mut y_7179: i64 = 0;
        let mut a_7180: f64 = f64::NAN;
        let mut q_7181: Arr<f64> = <Arr<f64>>::u();
        let mut s_7182: f64 = f64::NAN;
        v_7177 = self.f_smooth01_150_3(S_7176.w_.r().get(2), 0.3, 1);
        q_7181 = self.f_mix_615(&k_7175.rd_.get(), &k_7175.wt_.get(), 0.3);
        s_7182 = (S_7176.d[16].get() * 13.0);
        if (v_7177 < 0.03) {
            return;
        }
        y_7179 = 48;;
        'l1: while (y_7179 < 62) {
            x_7178 = i64f(m::round(self.f_rl_985(y_7179)));;
            'l2: while (((x_7178 as f64) < (self.f_rr_986(y_7179) + 26.0)) && (x_7178 < 128)) {
                a_7180 = ((self.f_n2_947_0(((((x_7178 as f64) - s_7182) * 0.06) + 900.0), (((y_7179 as f64) * 0.34) + 50.0)) - 0.56) - (m::max(0.0, ((x_7178 as f64) - self.f_rr_986(y_7179))) * 0.006));;
                if (a_7180 > 0.0) {
                    self.f_dot9_972_2(x_7178, y_7179, &q_7181, (v_7177 * (if (a_7180 > 0.1) { 0.6 } else { 0.34 })));
                }
                x_7178 = x_7178 + 1;
            }
            y_7179 = y_7179 + 1;
        }
    }

    fn f_sea_1003(&self, k_7135: &R<S9>, S_7136: &R<S6>, Q_7137: &Arr<Arr<f64>>, near_7138: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7139: f64 = f64::NAN;
        let mut x_7140: i64 = 0;
        let mut y_7141: i64 = 0;
        let mut i_7142: i64 = 0;
        let mut j_7143: f64 = f64::NAN;
        let mut a_7144: f64 = f64::NAN;
        let mut tp_7145: f64 = f64::NAN;
        let mut l_7146: f64 = f64::NAN;
        let mut t_7147: f64 = f64::NAN;
        let mut c_7148: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_7149: Arr<f64> = <Arr<f64>>::u();
        let mut b_7150: f64 = f64::NAN;
        v_7139 = S_7136.d[9].get();
        t_7147 = k_7135.t_.get();
        c_7148 = k_7135.fq_.get();
        if (v_7139 < 0.02) {
            return;
        }
        x_7140 = 0;;
        'l1: while (x_7140 < 128) {
            tp_7145 = (if (near_7138 != 0) { ((48.4 + ((self.f_n2_947_1((((x_7140 as f64) * 0.05) - (t_7147 * 0.07)), 3) - 0.5) * 5.4)) + ((self.f_n2_947_1((((x_7140 as f64) * 0.16) - (t_7147 * 0.12)), 9) - 0.5) * 1.6)) } else { ((41.6 + ((self.f_n2_947_1(((((x_7140 as f64) * 0.035) - (t_7147 * 0.04)) + 20.0), 5) - 0.5) * 3.6)) + ((self.f_n2_947_1((((x_7140 as f64) * 0.13) - (t_7147 * 0.07)), 12) - 0.5) * 1.2)) });;
            tp_7145 = (tp_7145 + ((1.0 - v_7139) * 14.0));;
            b_7150 = (if (near_7138 != 0) { ((60.0 - (3.0 * self.f_n2_947_1((((x_7140 as f64) * 0.05) + (t_7147 * 0.03)), 30))) - ((1.0 - v_7139) * 6.0)) } else { 54.0 });;
            y_7141 = 30.max(i64f(m::floor(tp_7145)));;
            'l2: while ((y_7141 as f64) < b_7150) {
                l_7146 = ((y_7141 as f64) - tp_7145);;
                a_7144 = (((m::min(1.0, (l_7146 + 1.0)) * m::min(1.0, ((b_7150 - (y_7141 as f64)) / 4.0))) * (if (near_7138 != 0) { 0.93 } else { 0.96 })) * m::min(1.0, (v_7139 * 1.5)));;
                j_7143 = (if (l_7146 < 1.4) { 0.0 } else { ((l_7146 * (if (near_7138 != 0) { 0.2 } else { 0.3 })) + ((self.f_n2_947_0((((x_7140 as f64) * 0.06) - (t_7147 * (if (near_7138 != 0) { 0.09 } else { 0.05 }))), (((y_7141 as f64) * 0.3) + ((if (near_7138 != 0) { 40 } else { 20 }) as f64))) - 0.42) * 3.4)) });;
                q_7149 = c_7148.get((if (j_7143 < 0.8) { 0 } else { (if (j_7143 < 1.7) { 1 } else { (if (j_7143 < 2.6) { 2 } else { 3 }) }) }));;
                i_7142 = (((y_7141 * 128) + x_7140) * 3);;
                { let t0 = i_7142; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7149.get(0) - (l_g_fb_5.geti(i_7142) as f64)) * a_7144)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_7142 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7149.get(1) - (l_g_fb_5.geti((i_7142 + 1)) as f64)) * a_7144)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_7142 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7149.get(2) - (l_g_fb_5.geti((i_7142 + 2)) as f64)) * a_7144)); l_g_fb_5.set(t6, t8);  };
                y_7141 = y_7141 + 1;
            }
            x_7140 = x_7140 + 1;
        }
    }

    fn f_trainlamp_992(&self, k_7027: &R<S9>, S_7028: &R<S6>) {
        let mut v_7029: f64 = f64::NAN;
        let mut x_7030: i64 = 0;
        let mut y_7031: i64 = 0;
        let mut i_7032: i64 = 0;
        v_7029 = m::max(m::max(S_7028.d[15].get(), S_7028.w_.r().get(11)), S_7028.w_.r().get(6));
        x_7030 = (i64f(m::round(S_7028.d[26].get())) + 6);
        y_7031 = 43;
        if (((v_7029 < 0.05) || (x_7030 < (-8))) || (x_7030 > (128 + 8))) {
            return;
        }
        self.f_dot9_972_1(x_7030, y_7031, self.f_C_1([255.0, 244.0, 192.0]), v_7029);
        self.f_dot9_972_1((x_7030 + 1), y_7031, self.f_C_1([255.0, 228.0, 156.0]), (v_7029 * 0.8));
        i_7032 = 2;
        'l1: while (i_7032 < 10) {
            self.f_dot9_972_1((x_7030 + i_7032), (y_7031 + (if (i_7032 > 5) { 1 } else { 0 })), self.f_C_1([255.0, 228.0, 156.0]), ((v_7029 * 0.34) * (1.0 - ((i_7032 as f64) / 10.0))));
            i_7032 = i_7032 + 1;
        }
        v_7029 = (v_7029 * self.f_clamp_2_0((((98 - x_7030) as f64) / 8.0), 0, 1));;
        if (v_7029 > 0.02) {
            let _ = k_7027.G_.r().push(R::new(S13 { _0_: Cell::new((x_7030 as f64)), _1_: Cell::new((y_7031 as f64)), _2_: Cell::new(7.0), _3_: Cell::new([255.0, 216.0, 144.0]), _4_: Cell::new((0.5 * v_7029)) }));
        }
    }

    fn f_wire_995_0(&self, a_7053: f64, b_7054: f64, c_7055: f64, d_7056: i64, sg_7057: f64, q_7058: &Arr<f64>, al_7059: f64, sw_7060: f64) {
        let mut n_7061: i64 = 0;
        let mut i_7062: i64 = 0;
        let mut f_7063: f64 = f64::NAN;
        n_7061 = 2.max(i64f(m::ceil(m::abs((c_7055 - a_7053)))));
        i_7062 = 0;;
        'l1: while (i_7062 <= n_7061) {
            f_7063 = ((i_7062 as f64) / (n_7061 as f64));;
            self.f_dot9_972_5((a_7053 + ((c_7055 - a_7053) * f_7063)), ((b_7054 + (((d_7056 as f64) - b_7054) * f_7063)) + (((4.0 * f_7063) * (1.0 - f_7063)) * (sg_7057 + sw_7060))), &q_7058, al_7059);
            i_7062 = i_7062 + 1;
        }
    }

    fn f_wire_995_1(&self, a_7053: f64, b_7054: f64, c_7055: f64, d_7056: f64, sg_7057: f64, q_7058: &Arr<f64>, al_7059: f64, sw_7060: f64) {
        let mut n_7061: i64 = 0;
        let mut i_7062: i64 = 0;
        let mut f_7063: f64 = f64::NAN;
        n_7061 = 2.max(i64f(m::ceil(m::abs((c_7055 - a_7053)))));
        i_7062 = 0;;
        'l1: while (i_7062 <= n_7061) {
            f_7063 = ((i_7062 as f64) / (n_7061 as f64));;
            self.f_dot9_972_5((a_7053 + ((c_7055 - a_7053) * f_7063)), ((b_7054 + ((d_7056 - b_7054) * f_7063)) + (((4.0 * f_7063) * (1.0 - f_7063)) * (sg_7057 + sw_7060))), &q_7058, al_7059);
            i_7062 = i_7062 + 1;
        }
    }

    fn f_poles_994(&self, k_7034: &R<S9>, S_7035: &R<S6>, near_7036: i64) {
        let mut i_7037: i64 = 0;
        let mut p_7038: [f64; 3] = <[f64; 3]>::u();
        let mut q_7039: [f64; 3] = <[f64; 3]>::u();
        let mut x_7040: f64 = f64::NAN;
        let mut y_7041: i64 = 0;
        let mut h_7042: f64 = f64::NAN;
        let mut w_7043: i64 = 0;
        let mut c_7044: Arr<f64> = <Arr<f64>>::u();
        let mut l_7045: Arr<f64> = <Arr<f64>>::u();
        let mut wi_7046: Arr<f64> = <Arr<f64>>::u();
        let mut a_7047: f64 = f64::NAN;
        let mut s_7048: i64 = 0;
        let mut n_7049: i64 = 0;
        let mut u_7050: i64 = 0;
        let mut r_7051: i64 = 0;
        let mut sw_7052: f64 = f64::NAN;
        let mut i_2_9689: i64 = 0;
        let mut p_3_9691: [f64; 3] = <[f64; 3]>::u();
        let mut p_4_9692: [f64; 3] = <[f64; 3]>::u();
        let mut h_3_9695: i64 = 0;
        let mut n_2_9700: i64 = 0;
        let mut n_3_9701: i64 = 0;
        let mut q_3_9706: [f64; 3] = <[f64; 3]>::u();
        c_7044 = self.f_nq_970(&k_7034, [140.0, 108.0, 128.0]);
        l_7045 = self.f_mix_615(&self.f_nq_970(&k_7034, [216.0, 180.0, 160.0]), &c_7044, (0.7 * k_7034.nW_.get()));
        wi_7046 = self.f_mix_615(&self.f_nq_970(&k_7034, [84.0, 88.0, 124.0]), &k_7034.wt_.get(), ((0.55 * S_7035.d[12].get()) + (0.3 * S_7035.d[5].get())));
        sw_7052 = ((m::sin((k_7034.t_.get() * (1.0 + (S_7035.d[7].get() * 1.6)))) * 0.4) * S_7035.d[7].get());
        i_7037 = (if (near_7036 != 0) { 0 } else { 1 });;
        'l1: while (i_7037 < (if (near_7036 != 0) { 1 } else { 6 })) {
            p_7038 = self.g_POL_6544.get(i_7037);;
            x_7040 = p_7038[0];;
            h_7042 = p_7038[2];;
            y_7041 = i64f(m::round(p_7038[1]));;
            w_7043 = (if (i_7037 != 0) { 1 } else { 3 });;
            a_7047 = (if (i_7037 < 3) { 1.0 } else { 0.8 });;
            r_7051 = i64f(m::round(((y_7041 as f64) - h_7042)));;
            n_7049 = r_7051;;
            'l2: while (n_7049 <= y_7041) {
                self.f_dot9_972_3(x_7040, n_7049, &(if (i_7037 != 0) { c_7044.clone() } else { l_7045.clone() }), (if ((i_7037 != 0) && (n_7049 > (y_7041 - 3))) { 0.4 } else { (if ((i_7037 != 0) && (n_7049 > 40)) { (a_7047 * 0.62) } else { a_7047 }) }));
                if (w_7043 > 1) {
                    self.f_dot9_972_3((x_7040 + 1.0), n_7049, &c_7044, f64::NAN);
                    self.f_dot9_972_3((x_7040 + 2.0), n_7049, &c_7044, f64::NAN);
                }
                n_7049 = n_7049 + 1;
            }
            u_7050 = 1.max(i64f(m::round((h_7042 * 0.13))));;
            if (i_7037 < 4) {
                n_2_9700 = (-u_7050);;
                'l3: while (n_2_9700 <= ((u_7050 + w_7043) - 1)) {
                    self.f_dot9_972_3((x_7040 + (n_2_9700 as f64)), (r_7051 + 1.max((i32f(((u_7050 as f64) / 2.0)) | i32i(0)))), &c_7044, a_7047);
                    if (i_7037 < 2) {
                        self.f_dot9_972_3((x_7040 + (n_2_9700 as f64)), ((r_7051 + i64f(m::round(((u_7050 as f64) * 1.4)))) + 1), &c_7044, a_7047);
                    }
                    if ((S_7035.d[5].get() > 0.3) && (i_7037 < 2)) {
                        self.f_dot9_972_3((x_7040 + (n_2_9700 as f64)), (((r_7051 + (i32f(((u_7050 as f64) / 2.0)) | i32i(0))) - (if (i_7037 != 0) { 0 } else { 1 })) + (if (i_7037 != 0) { 0 } else { 0 })), &k_7034.sc_.get(), S_7035.d[5].get());
                    }
                    n_2_9700 = n_2_9700 + 1;
                }
                if (i_7037 < 2) {
                    n_3_9701 = (-u_7050);;
                    'l4: while (n_3_9701 <= ((u_7050 + w_7043) - 1)) {
                        if (n_3_9701 != 0) {
                            self.f_dot9_972_3((x_7040 + (n_3_9701 as f64)), ((r_7051 + 1.max((i32f(((u_7050 as f64) / 2.0)) | i32i(0)))) - 1), &(if (S_7035.d[5].get() > 0.4) { k_7034.sc_.get() } else { self.f_nq_970(&k_7034, [168.0, 236.0, 224.0]) }), a_7047);
                        }
                        n_3_9701 = (n_3_9701 + (if (u_7050 > 3) { 2 } else { u_7050 }));;
                    }
                }
            }
            i_7037 = i_7037 + 1;
        }
        if (near_7036 != 0) {
            s_7048 = 0;;
            'l5: while (s_7048 < 2) {
                q_7039 = self.g_POL_6544.get(0);;
                h_3_9695 = (if (s_7048 != 0) { 4 } else { (-4) });;
                p_3_9691 = [-38.0, (((44 + 27) + (s_7048 * 0)) as f64), 74.0];;
                self.f_wire_995_0((q_7039[0] + (h_3_9695 as f64)), (((q_7039[1] - q_7039[2]) + 2.0) - (s_7048 as f64)), p_3_9691[0], (-9), (4.0 + (S_7035.d[12].get() * 3.0)), &wi_7046, 0.62, sw_7052);
                self.f_wire_995_1((q_7039[0] + (h_3_9695 as f64)), (((q_7039[1] - q_7039[2]) + 2.0) - (s_7048 as f64)), (self.g_POL_6544.at(1)[0] + ((h_3_9695 as f64) * 0.5)), ((self.g_POL_6544.at(1)[1] - self.g_POL_6544.at(1)[2]) + 1.0), (4.5 + (S_7035.d[12].get() * 4.0)), &wi_7046, 0.62, sw_7052);
                s_7048 = s_7048 + 1;
            }
        } else {
            i_2_9689 = 1;;
            'l6: while (i_2_9689 < 5) {
                p_4_9692 = self.g_POL_6544.get(i_2_9689);;
                q_3_9706 = self.g_POL_6544.get((i_2_9689 + 1));;
                self.f_wire_995_1((p_4_9692[0] - 1.0), ((p_4_9692[1] - p_4_9692[2]) + 1.0), q_3_9706[0], ((q_3_9706[1] - q_3_9706[2]) + 1.0), ((4.5 + (S_7035.d[12].get() * 4.0)) / (((i_2_9689 as f64) * 1.6) + 0.6)), &wi_7046, 0.55, (sw_7052 / (i_2_9689 as f64)));
                i_2_9689 = i_2_9689 + 1;
            }
        }
    }

    fn f_ln9_973_0(&self, a_6788: i64, b_6789: i64, c_6790: i64, d_6791: i64, q_6792: &Arr<f64>, al_6793: f64) {
        let mut n_6794: i64 = 0;
        let mut i_6795: i64 = 0;
        let mut n_2_9527: i64 = 0;
        n_6794 = ((c_6790 - a_6788).abs()).max((d_6791 - b_6789).abs());
        n_2_9527 = 1.max(n_6794);;
        i_6795 = 0;;
        'l1: while (i_6795 <= n_2_9527) {
            self.f_dot9_972_5(((a_6788 as f64) + ((((c_6790 - a_6788) * i_6795) as f64) / (n_2_9527 as f64))), ((b_6789 as f64) + ((((d_6791 - b_6789) * i_6795) as f64) / (n_2_9527 as f64))), &q_6792, al_6793);
            i_6795 = i_6795 + 1;
        }
    }

    fn f_windpump_996(&self, k_7064: &R<S9>, S_7065: &R<S6>) {
        let mut m_7066: Arr<f64> = <Arr<f64>>::u();
        let mut d_7067: Arr<f64> = <Arr<f64>>::u();
        let mut r_7068: Arr<f64> = <Arr<f64>>::u();
        let mut y_7069: i64 = 0;
        let mut x_7070: i64 = 0;
        let mut a_7071: i64 = 0;
        let mut q_7072: Arr<f64> = <Arr<f64>>::u();
        let mut i_7073: f64 = f64::NAN;
        let mut f_7074: f64 = f64::NAN;
        let mut L_7075: i64 = 0;
        let mut l_7076: f64 = f64::NAN;
        let mut e_7077: i64 = 0;
        let mut y_2_9708: i64 = 0;
        let mut f_3_9710: f64 = f64::NAN;
        let mut a_3_9712: f64 = f64::NAN;
        let mut e_3_9714: f64 = f64::NAN;
        let mut x_3_9716: i64 = 0;
        m_7066 = self.f_nq_970(&k_7064, [232.0, 236.0, 248.0]);
        d_7067 = self.f_nq_970(&k_7064, [124.0, 132.0, 172.0]);
        r_7068 = self.f_nq_970(&k_7064, [232.0, 80.0, 72.0]);
        l_7076 = S_7065.d[17].get();
        y_7069 = 34;;
        'l1: while (y_7069 <= 52) {
            f_7074 = (((y_7069 - 34) as f64) / 18.0);;
            a_7071 = i64f(m::round((((91 - 1) as f64) - (f_7074 * 3.0))));;
            e_7077 = i64f(m::round((((91 + 1) as f64) + (f_7074 * 3.0))));;
            self.f_dot9_972_2(a_7071, y_7069, &m_7066, f64::NAN);
            self.f_dot9_972_2(e_7077, y_7069, &d_7067, f64::NAN);
            if ((y_7069 == 39) || (y_7069 == 45)) {
                x_7070 = (a_7071 + 1);;
                'l2: while (x_7070 < e_7077) {
                    self.f_dot9_972_2(x_7070, y_7069, &d_7067, f64::NAN);
                    x_7070 = x_7070 + 1;
                }
            }
            y_7069 = y_7069 + 1;
        }
        self.f_ln9_973_0((91 - 1), 40, (91 + 2), 44, &d_7067, 0.7);
        self.f_ln9_973_0((91 + 2), 46, (91 - 3), 51, &d_7067, 0.7);
        self.f_dot9_972_2(91, 35, &d_7067, f64::NAN);
        self.f_dot9_972_2(91, 34, &d_7067, f64::NAN);
        L_7075 = (91 + 6);;
        self.f_ln9_973_0((91 + 1), 29, (L_7075 + 1), 29, &d_7067, f64::NAN);
        self.f_R9_971_0((L_7075 + 1), (29 - 2), 4, 1, &r_7068);
        self.f_R9_971_0(L_7075, (29 - 1), 5, 3, &r_7068);
        self.f_R9_971_0((L_7075 + 1), (29 + 2), 4, 1, &self.f_nq_970(&k_7064, [168.0, 60.0, 80.0]));
        y_2_9708 = (-6);;
        'l3: while (y_2_9708 <= 6) {
            x_3_9716 = (-5);;
            'l4: while (x_3_9716 <= 5) {
                'c4: {
                    a_3_9712 = m::sqrt(((((x_3_9716 * x_3_9716) as f64) * 1.3) + ((y_2_9708 * y_2_9708) as f64)));;
                    if (a_3_9712 > 6.1) {
                        break 'c4;
                    }
                    f_3_9710 = m::atan2((y_2_9708 as f64), ((x_3_9716 as f64) * 1.14));;
                    if (a_3_9712 < 1.0) {
                        self.f_dot9_972_2((91 + x_3_9716), (29 + y_2_9708), &d_7067, f64::NAN);
                        break 'c4;
                    }
                    i_7073 = (0.5 + (0.5 * m::cos((6.0 * (f_3_9710 - l_7076)))));;
                    e_3_9714 = (0.5 - (0.5 * m::cos((f_3_9710 + 0.8))));;
                    if (a_3_9712 < 2.6) {
                        self.f_dot9_972_2((91 + x_3_9716), (29 + y_2_9708), &d_7067, (0.35 + (0.4 * i_7073)));
                        break 'c4;
                    }
                    q_7072 = self.f_mix_615(&d_7067, &m_7066, self.f_clamp_2_0(((0.75 * i_7073) + (e_3_9714 * 0.4)), 0, 1));;
                    self.f_dot9_972_2((91 + x_3_9716), (29 + y_2_9708), &q_7072, ((if (a_3_9712 > 5.6) { 0.8 } else { 0.96 }) * (0.42 + (0.58 * m::min(1.0, (i_7073 * 1.6))))));
                }
                x_3_9716 = x_3_9716 + 1;
            }
            y_2_9708 = y_2_9708 + 1;
        }
        self.f_dot9_972_2(91, 29, &r_7068, f64::NAN);
        if (S_7065.d[5].get() > 0.4) {
            self.f_R9_971_0((L_7075 + 1), (29 - 3), 4, 1, &k_7064.sc_.get());
        }
    }

    fn f_R9_971_2(&self, x_6771: f64, y_6772: i64, w_6773: f64, h_6774: i64, q_6775: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6776: f64 = f64::NAN;
        let mut b_6777: f64 = f64::NAN;
        let mut c_6778: i64 = 0;
        let mut d_6779: i64 = 0;
        let mut i_6780: f64 = f64::NAN;
        let mut j_6781: i64 = 0;
        let mut n_6782: f64 = f64::NAN;
        a_6776 = m::max(0.0, x_6771);
        b_6777 = m::min(128.0, (x_6771 + w_6773));
        c_6778 = 0.max(y_6772);
        d_6779 = 64.min((y_6772 + h_6774));
        j_6781 = c_6778;;
        'l1: while (j_6781 < d_6779) {
            i_6780 = a_6776;;
            'l2: while (i_6780 < b_6777) {
                n_6782 = ((((j_6781 * 128) as f64) + i_6780) * 3.0);;
                l_g_fb_5.setf(n_6782, q_6775.get(0));;
                l_g_fb_5.setf((n_6782 + 1.0), q_6775.get(1));;
                l_g_fb_5.setf((n_6782 + 2.0), q_6775.get(2));;
                i_6780 = i_6780 + 1.0;
            }
            j_6781 = j_6781 + 1;
        }
    }

    fn f_hsh_84_1(&self, n_795: f64) -> f64 {
        let mut n_2_7484: f64 = f64::NAN;
        n_2_7484 = (m::sin(((n_795 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7484 - (i64f(m::floor(n_2_7484)) as f64));
    }

    fn f_barn_997(&self, k_7078: &R<S9>, S_7079: &R<S6>) {
        let mut r_7080: Arr<f64> = <Arr<f64>>::u();
        let mut rl_7081: Arr<f64> = <Arr<f64>>::u();
        let mut rd_7082: Arr<f64> = <Arr<f64>>::u();
        let mut rk_7083: Arr<f64> = <Arr<f64>>::u();
        let mut w_7084: Arr<f64> = <Arr<f64>>::u();
        let mut t_7085: Arr<f64> = <Arr<f64>>::u();
        let mut t2_7086: Arr<f64> = <Arr<f64>>::u();
        let mut dk_7087: Arr<f64> = <Arr<f64>>::u();
        let mut y_7088: i64 = 0;
        let mut g_7089: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut X_7090: i64 = 0;
        let mut sc_7091: f64 = f64::NAN;
        let mut i_7092: i64 = 0;
        let mut g_2_9719: f64 = f64::NAN;
        let mut y_2_9720: i64 = 0;
        let mut y_3_9721: i64 = 0;
        let mut y_4_9722: i64 = 0;
        let mut i_2_9723: i64 = 0;
        let mut i_3_9724: i64 = 0;
        let mut i_4_9725: i64 = 0;
        r_7080 = self.f_nq_970(&k_7078, [228.0, 80.0, 60.0]);
        rl_7081 = self.f_nq_970(&k_7078, [244.0, 120.0, 88.0]);
        rd_7082 = self.f_nq_970(&k_7078, [176.0, 60.0, 76.0]);
        rk_7083 = self.f_nq_970(&k_7078, [140.0, 48.0, 80.0]);
        w_7084 = self.f_nq_970(&k_7078, [255.0, 244.0, 232.0]);
        t_7085 = self.f_nq_970(&k_7078, [184.0, 196.0, 228.0]);
        t2_7086 = self.f_nq_970(&k_7078, [132.0, 144.0, 188.0]);
        dk_7087 = self.f_nq_970(&k_7078, [92.0, 48.0, 80.0]);
        X_7090 = 99;
        sc_7091 = S_7079.d[5].get();
        g_7089 = Arr::<[f64; 2]>::of(vec![[4.0, 2.0], [3.0, 4.0], [2.0, 6.0], [1.0, 8.0], [1.0, 8.0], [0.0, 10.0], [0.0, 10.0], [0.0, 10.0]]);;
        y_7088 = 0;;
        'l1: while (y_7088 < 8) {
            self.f_R9_971_2(((X_7090 as f64) + g_7089.at(y_7088)[0]), (36 + y_7088), g_7089.at(y_7088)[1], 1, &r_7080);
            y_7088 = y_7088 + 1;
        }
        self.f_R9_971_0(X_7090, 44, 10, 8, &r_7080);
        self.f_R9_971_0(X_7090, 43, 2, 9, &rl_7081);
        self.f_R9_971_0((X_7090 + 10), 44, 12, 8, &rd_7082);
        self.f_R9_971_0((X_7090 + 5), 35, 12, 1, &t_7085);
        self.f_R9_971_0((X_7090 + 6), 36, 12, 1, &t_7085);
        self.f_R9_971_0((X_7090 + 7), 37, 12, 1, &t_7085);
        self.f_R9_971_0((X_7090 + 8), 38, 12, 1, &t_7085);
        self.f_R9_971_0((X_7090 + 9), 39, 12, 2, &t2_7086);
        self.f_R9_971_0((X_7090 + 10), 41, 12, 3, &t2_7086);
        self.f_R9_971_0((X_7090 + 10), 44, 12, 1, &rk_7083);
        i_7092 = 13;;
        'l2: while (i_7092 < 22) {
            self.f_R9_971_0((X_7090 + i_7092), 45, 1, 7, &rk_7083);
            i_7092 = (i_7092 + 3);;
        }
        self.f_ln9_973_0(X_7090, 41, (X_7090 + 1), 39, &w_7084, f64::NAN);
        self.f_R9_971_0((X_7090 + 1), 38, 1, 2, &w_7084);
        self.f_ln9_973_0((X_7090 + 2), 37, (X_7090 + 4), 35, &w_7084, f64::NAN);
        self.f_ln9_973_0((X_7090 + 5), 35, (X_7090 + 8), 38, &w_7084, f64::NAN);
        self.f_R9_971_0((X_7090 + 9), 39, 1, 2, &w_7084);
        self.f_R9_971_0((X_7090 + 9), 41, 1, 1, &w_7084);
        self.f_R9_971_0((X_7090 + 4), 39, 2, 2, &(if (S_7079.d[15].get() > 0.4) { self.f_mix_615(&dk_7087, &Arr::of(vec![255.0, 208.0, 112.0]), S_7079.d[15].get()) } else { dk_7087.clone() }));
        self.f_R9_971_0((X_7090 + 2), 45, 6, 7, &w_7084);
        self.f_R9_971_0((X_7090 + 3), 46, 4, 6, &r_7080);
        self.f_ln9_973_0((X_7090 + 6), 46, (X_7090 + 3), 51, &w_7084, f64::NAN);
        self.f_R9_971_0(122, 34, 6, 18, &t_7085);
        self.f_R9_971_0(122, 34, 2, 18, &self.f_nq_970(&k_7078, [240.0, 244.0, 255.0]));
        self.f_R9_971_0(126, 34, 2, 18, &t2_7086);
        y_2_9720 = 37;;
        'l3: while (y_2_9720 < 52) {
            self.f_R9_971_0(122, y_2_9720, 6, 1, &t2_7086);
            y_2_9720 = (y_2_9720 + 4);;
        }
        self.f_R9_971_0(123, 32, 5, 2, &self.f_nq_970(&k_7078, [240.0, 244.0, 255.0]));
        self.f_R9_971_0(124, 31, 3, 1, &t_7085);
        self.f_R9_971_0(126, 32, 2, 2, &t2_7086);
        if (sc_7091 > 0.03) {
            i_2_9723 = 0;;
            'l4: while (i_2_9723 < 14) {
                y_3_9721 = (35 + (if (i_2_9723 > 11) { (i_2_9723 - 11) } else { 0 }));;
                if (((i_2_9723 as f64) / 14.0) < (sc_7091 * 1.3)) {
                    self.f_R9_971_0((i32f((((X_7090 + 5) as f64) + ((i_2_9723 as f64) * 0.86))) | i32i(0)), 35, 1, 1, &k_7078.sc_.get());
                }
                i_2_9723 = i_2_9723 + 1;
            }
            g_2_9719 = self.f_clamp_2_0((sc_7091 * 1.25), 0, 1);;
            y_4_9722 = 0;;
            'l5: while (y_4_9722 < 9) {
                i_3_9724 = 0;;
                'l6: while (i_3_9724 < 12) {
                    if (((self.f_hsh_84_1((((i_3_9724 as f64) * 3.1) + ((y_4_9722 * 7) as f64))) * 0.5) + (((y_4_9722 as f64) / 9.0) * 0.5)) < g_2_9719) {
                        self.f_dot9_972_2(((X_7090 + (if (y_4_9722 < 5) { (5 + y_4_9722) } else { (if (y_4_9722 < 6) { 9 } else { 10 }) })) + i_3_9724), (35 + y_4_9722), &(if (y_4_9722 > 4) { k_7078.sc2_.get() } else { k_7078.sc_.get() }), f64::NAN);
                    }
                    i_3_9724 = i_3_9724 + 1;
                }
                y_4_9722 = y_4_9722 + 1;
            }
            self.f_ln9_973_0(X_7090, 41, (X_7090 + 1), 39, &k_7078.sc_.get(), g_2_9719);
            self.f_ln9_973_0((X_7090 + 2), 36, (X_7090 + 4), 34, &k_7078.sc_.get(), g_2_9719);
            self.f_R9_971_0(123, 31, 4, 1, &k_7078.sc_.get());
            self.f_R9_971_0(122, 32, 4, 1, &k_7078.sc_.get());
        }
        if (S_7079.d[12].get() > 0.2) {
            i_4_9725 = 0;;
            'l7: while (i_4_9725 < 6) {
                self.f_R9_971_0(((X_7090 + 10) + (i_4_9725 * 2)), 45, 1, ((i_4_9725 % 3) + 1), &k_7078.wt_.get());
                i_4_9725 = i_4_9725 + 1;
            }
        }
        if (S_7079.d[15].get() > 0.05) {
            self.f_dot9_972_1((X_7090 + 4), 43, self.f_C_1([255.0, 240.0, 176.0]), S_7079.d[15].get());
            self.f_dot9_972_1((X_7090 + 5), 43, self.f_C_1([255.0, 240.0, 176.0]), S_7079.d[15].get());
            if (k_7078.dw_.get() < 0.9) {
                let _ = k_7078.G_.r().push(R::new(S13 { _0_: Cell::new(((X_7090 + 5) as f64)), _1_: Cell::new(46.0), _2_: Cell::new(12.0), _3_: Cell::new([255.0, 176.0, 80.0]), _4_: Cell::new(((0.55 * S_7079.d[15].get()) * (1.0 - k_7078.dw_.get()))) }));
                let _ = k_7078.G_.r().push(R::new(S13 { _0_: Cell::new(((X_7090 + 3) as f64)), _1_: Cell::new(54.0), _2_: Cell::new(13.0), _3_: Cell::new([255.0, 168.0, 72.0]), _4_: Cell::new(((0.34 * S_7079.d[15].get()) * (1.0 - k_7078.dw_.get()))) }));
            }
        }
    }

    fn f_herd_1005(&self, k_7162: &R<S9>, S_7163: &R<S6>) {
        let mut G_7164: R<S17> = <R<S17>>::u();
        let mut i_7165: i64 = 0;
        let mut p_7166: [f64; 3] = <[f64; 3]>::u();
        let mut L_7167: Arr<Sym> = <Arr<Sym>>::u();
        let mut x_7168: i64 = 0;
        let mut y_7169: i64 = 0;
        let mut X_7170: i64 = 0;
        let mut Y_7171: f64 = f64::NAN;
        let mut c_7172: Sym = Sym(0);
        let mut q_7173: f64 = f64::NAN;
        let mut P_7174: R<S23> = <R<S23>>::u();
        let mut x_2_9773: i64 = 0;
        G_7164 = S_7163.hd_.get();
        if !G_7164.on_.get() {
            return;
        }
        P_7174 = { let t0: Arr<f64> = self.f_nq_970(&k_7162, [124.0, 72.0, 80.0]); let t1: Arr<f64> = self.f_nq_970(&k_7162, [184.0, 120.0, 88.0]); let t2: Arr<f64> = self.f_nq_970(&k_7162, [76.0, 52.0, 80.0]); let t3: Arr<f64> = self.f_nq_970(&k_7162, [92.0, 60.0, 80.0]); R::new(S23 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };;
        i_7165 = 0;;
        'l1: while (i_7165 < 6) {
            'c1: {
                p_7166 = self.g_HDP_6560.get(i_7165);;
                X_7170 = i64f(m::round((G_7164.x_.get() + p_7166[0])));;
                if ((X_7170 < (-8)) || (X_7170 > 128)) {
                    break 'c1;
                }
                q_7173 = (((G_7164.x_.get() * 0.16) + ((i_7165 as f64) * 0.37)) % 1.0);;
                if (q_7173 < 0.0) {
                    q_7173 = (q_7173 + 1.0);;
                }
                L_7167 = self.g_BI9_6559.atf(p_7166[2]).get((if (q_7173 < 0.5) { 0 } else { 1 }));;
                Y_7171 = ((52.0 + p_7166[1]) - ((if ((q_7173 > 0.25) && (q_7173 < 0.5)) { 1 } else { 0 }) as f64));;
                x_7168 = 0;;
                'l2: while (x_7168 < 6) {
                    self.f_dot9_972_4((X_7170 + x_7168), (56.0 + p_7166[1]), &k_7162.shq_.get(), 0.35);
                    x_7168 = x_7168 + 1;
                }
                y_7169 = 0;;
                'l3: while (y_7169 < 4) {
                    x_2_9773 = 0;;
                    'l4: while (x_2_9773 < self.st.len(L_7167.get(y_7169))) {
                        c_7172 = self.st.char_at(L_7167.get(y_7169), (x_2_9773 as f64));;
                        if (c_7172 != Sym(48)) {
                            self.f_dot9_972_4((X_7170 + x_2_9773), (Y_7171 + (y_7169 as f64)), &P_7174.dg(c_7172), f64::NAN);
                        }
                        x_2_9773 = x_2_9773 + 1;
                    }
                    y_7169 = y_7169 + 1;
                }
                if ((S_7163.d[10].get() < 0.2) && (S_7163.d[5].get() < 0.3)) {
                    self.f_dot9_972_4((X_7170 - 2), (55.0 + p_7166[1]), &k_7162.rd_.get(), 0.6);
                    self.f_dot9_972_4(((X_7170 - 3) - (i32i(i_7165) & i32i(1))), (54.0 + p_7166[1]), &k_7162.rd_.get(), 0.4);
                }
            }
            i_7165 = i_7165 + 1;
        }
    }

    fn f_weed_1004(&self, k_7151: &R<S9>, S_7152: &R<S6>) {
        let mut T_7153: R<S16> = <R<S16>>::u();
        let mut h_7154: f64 = f64::NAN;
        let mut f_7155: f64 = f64::NAN;
        let mut m_7156: i64 = 0;
        let mut x_7157: i64 = 0;
        let mut y_7158: i64 = 0;
        let mut L_7159: Arr<Sym> = <Arr<Sym>>::u();
        let mut a_7160: Arr<f64> = <Arr<f64>>::u();
        let mut b_7161: Arr<f64> = <Arr<f64>>::u();
        let mut m_2_9766: Sym = Sym(0);
        let mut x_2_9767: i64 = 0;
        T_7153 = S_7152.tb_.get();
        if !T_7153.on_.get() {
            return;
        }
        f_7155 = ((T_7153.x_.get() / 27.0) % 1.0);;
        if (f_7155 < 0.0) {
            f_7155 = (f_7155 + 1.0);;
        }
        h_7154 = ((((4.0 * f_7155) * (1.0 - f_7155)) * (4.0 + (S_7152.d[7].get() * 8.0))) * (0.7 + (0.5 * self.f_hsh_84_0((i64f(m::floor((T_7153.x_.get() / 27.0))) + 9)))));;
        m_7156 = (i64f(m::floor(((T_7153.x_.get() + 500.0) / 5.0))) % 3);;
        L_7159 = self.g_TWD_6557.get(m_7156);;
        a_7160 = self.f_nq_970(&k_7151, [232.0, 188.0, 124.0]);;
        b_7161 = self.f_nq_970(&k_7151, [176.0, 124.0, 120.0]);;
        x_7157 = (-3);;
        'l1: while (x_7157 <= 3) {
            self.f_dot9_972_3((T_7153.x_.get() + (x_7157 as f64)), 61, &k_7151.shq_.get(), 0.4);
            x_7157 = x_7157 + 1;
        }
        y_7158 = 0;;
        'l2: while (y_7158 < 7) {
            x_2_9767 = 0;;
            'l3: while (x_2_9767 < 7) {
                m_2_9766 = self.st.char_at(L_7159.get(y_7158), (x_2_9767 as f64));;
                if (m_2_9766 != Sym(48)) {
                    self.f_dot9_972_5(((T_7153.x_.get() - 3.0) + (x_2_9767 as f64)), (((54 + y_7158) as f64) - h_7154), &(if (m_2_9766 == Sym(99)) { a_7160.clone() } else { b_7161.clone() }), f64::NAN);
                } else {
                    if ((((x_2_9767 - 3) * (x_2_9767 - 3)) + ((y_7158 - 3) * (y_7158 - 3))) < 8) {
                        self.f_dot9_972_5(((T_7153.x_.get() - 3.0) + (x_2_9767 as f64)), (((54 + y_7158) as f64) - h_7154), &b_7161, 0.5);
                    }
                }
                x_2_9767 = x_2_9767 + 1;
            }
            y_7158 = y_7158 + 1;
        }
    }

    fn f_ln9_973_1(&self, a_6788: f64, b_6789: f64, c_6790: f64, d_6791: f64, q_6792: &Arr<f64>, al_6793: f64) {
        let mut n_6794: f64 = f64::NAN;
        let mut i_6795: i64 = 0;
        let mut n_2_9527: i64 = 0;
        n_6794 = m::max(m::abs((c_6790 - a_6788)), m::abs((d_6791 - b_6789)));
        n_2_9527 = 1.max(i64f(m::round(n_6794)));;
        i_6795 = 0;;
        'l1: while (i_6795 <= n_2_9527) {
            self.f_dot9_972_5((a_6788 + (((c_6790 - a_6788) * (i_6795 as f64)) / (n_2_9527 as f64))), (b_6789 + (((d_6791 - b_6789) * (i_6795 as f64)) / (n_2_9527 as f64))), &q_6792, al_6793);
            i_6795 = i_6795 + 1;
        }
    }

    fn f_R9_971_3(&self, x_6771: i64, y_6772: f64, w_6773: f64, h_6774: i64, q_6775: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6776: i64 = 0;
        let mut b_6777: f64 = f64::NAN;
        let mut c_6778: f64 = f64::NAN;
        let mut d_6779: f64 = f64::NAN;
        let mut i_6780: i64 = 0;
        let mut j_6781: f64 = f64::NAN;
        let mut n_6782: f64 = f64::NAN;
        a_6776 = 0.max(x_6771);
        b_6777 = m::min(128.0, ((x_6771 as f64) + w_6773));
        c_6778 = m::max(0.0, y_6772);
        d_6779 = m::min(64.0, (y_6772 + (h_6774 as f64)));
        j_6781 = c_6778;;
        'l1: while (j_6781 < d_6779) {
            i_6780 = a_6776;;
            'l2: while ((i_6780 as f64) < b_6777) {
                n_6782 = (((j_6781 * 128.0) + (i_6780 as f64)) * 3.0);;
                l_g_fb_5.setf(n_6782, q_6775.get(0));;
                l_g_fb_5.setf((n_6782 + 1.0), q_6775.get(1));;
                l_g_fb_5.setf((n_6782 + 2.0), q_6775.get(2));;
                i_6780 = i_6780 + 1;
            }
            j_6781 = j_6781 + 1.0;
        }
    }

    fn f_R9_971_4(&self, x_6771: i64, y_6772: f64, w_6773: i64, h_6774: i64, q_6775: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6776: i64 = 0;
        let mut b_6777: i64 = 0;
        let mut c_6778: f64 = f64::NAN;
        let mut d_6779: f64 = f64::NAN;
        let mut i_6780: i64 = 0;
        let mut j_6781: f64 = f64::NAN;
        let mut n_6782: f64 = f64::NAN;
        a_6776 = 0.max(x_6771);
        b_6777 = 128.min((x_6771 + w_6773));
        c_6778 = m::max(0.0, y_6772);
        d_6779 = m::min(64.0, (y_6772 + (h_6774 as f64)));
        j_6781 = c_6778;;
        'l1: while (j_6781 < d_6779) {
            i_6780 = a_6776;;
            'l2: while (i_6780 < b_6777) {
                n_6782 = (((j_6781 * 128.0) + (i_6780 as f64)) * 3.0);;
                l_g_fb_5.setf(n_6782, q_6775.get(0));;
                l_g_fb_5.setf((n_6782 + 1.0), q_6775.get(1));;
                l_g_fb_5.setf((n_6782 + 2.0), q_6775.get(2));;
                i_6780 = i_6780 + 1;
            }
            j_6781 = j_6781 + 1.0;
        }
    }

    fn f_fence_998(&self, k_7093: &R<S9>, S_7094: &R<S6>) {
        let mut i_7095: i64 = 0;
        let mut p_7096: [f64; 5] = <[f64; 5]>::u();
        let mut q_7097: [f64; 5] = <[f64; 5]>::u();
        let mut y_7098: f64 = f64::NAN;
        let mut x_7099: f64 = f64::NAN;
        let mut a_7100: Arr<f64> = <Arr<f64>>::u();
        let mut b_7101: Arr<f64> = <Arr<f64>>::u();
        let mut c_7102: Arr<f64> = <Arr<f64>>::u();
        let mut h_7103: f64 = f64::NAN;
        let mut n_7104: i64 = 0;
        let mut f_7105: f64 = f64::NAN;
        let mut v_7106: f64 = f64::NAN;
        let mut u_7107: f64 = f64::NAN;
        let mut dr_7108: f64 = f64::NAN;
        let mut m_7109: f64 = f64::NAN;
        let mut i_2_9726: i64 = 0;
        let mut p_3_9728: [f64; 5] = <[f64; 5]>::u();
        let mut n_3_9731: i64 = 0;
        let mut h_3_9733: f64 = f64::NAN;
        let mut x_3_9735: i64 = 0;
        let mut x_4_9736: i64 = 0;
        let mut x_5_9737: i64 = 0;
        let mut y_3_9739: i64 = 0;
        let mut y_4_9740: f64 = f64::NAN;
        let mut f_3_9745: f64 = f64::NAN;
        a_7100 = self.f_nq_970(&k_7093, [228.0, 208.0, 212.0]);
        b_7101 = self.f_nq_970(&k_7093, [160.0, 140.0, 164.0]);
        c_7102 = self.f_nq_970(&k_7093, [108.0, 96.0, 136.0]);
        dr_7108 = S_7094.d[11].get();
        i_7095 = 0;;
        'l1: while (i_7095 < 6) {
            p_7096 = self.g_FEN_6551.get(i_7095);;
            q_7097 = self.g_FEN_6551.get((i_7095 + 1));;
            n_7104 = 0;;
            'l2: while (n_7104 < 2) {
                h_7103 = (if (n_7104 != 0) { 0.42 } else { 0.84 });;
                x_7099 = (p_7096[0] + (p_7096[4] * h_7103));;
                y_7098 = (p_7096[1] - (p_7096[2] * h_7103));;
                u_7107 = (q_7097[0] + (q_7097[4] * h_7103));;
                v_7106 = (q_7097[1] - (q_7097[2] * h_7103));;
                if ((n_7104 != 0) && (i_7095 == 3)) {
                    v_7106 = (q_7097[1] - 1.0);;
                }
                self.f_ln9_973_1(x_7099, y_7098, u_7107, v_7106, &(if (i_7095 > 3) { a_7100.clone() } else { b_7101.clone() }), f64::NAN);
                if (i_7095 > 2) {
                    self.f_ln9_973_1(x_7099, (y_7098 + 1.0), u_7107, (v_7106 + 1.0), &(if (i_7095 > 3) { b_7101.clone() } else { c_7102.clone() }), (if (i_7095 > 3) { 1.0 } else { 0.6 }));
                }
                if (S_7094.d[5].get() > 0.5) {
                    self.f_ln9_973_1(x_7099, (y_7098 - 1.0), u_7107, (v_7106 - 1.0), &k_7093.sc_.get(), S_7094.d[5].get());
                }
                if ((S_7094.d[12].get() > 0.3) && (i_7095 > 1)) {
                    m_7109 = (x_7099 + 3.0);;
                    'l3: while (m_7109 < (u_7107 - 1.0)) {
                        f_7105 = ((m_7109 - x_7099) / (u_7107 - x_7099));;
                        self.f_R9_971_0((i32f(m_7109) | i32i(0)), (i64f(m::round((y_7098 + ((v_7106 - y_7098) * f_7105)))) + 2), 1, (1 + (i32f(m_7109) & i32i(1))), &k_7093.wt_.get());
                        m_7109 = (m_7109 + 4.0);;
                    }
                }
                n_7104 = n_7104 + 1;
            }
            i_7095 = i_7095 + 1;
        }
        i_2_9726 = 0;;
        'l4: while (i_2_9726 < 7) {
            p_3_9728 = self.g_FEN_6551.get(i_2_9726);;
            y_3_9739 = 0;;
            'l5: while ((y_3_9739 as f64) < p_3_9728[2]) {
                x_3_9735 = i64f(m::round((p_3_9728[0] + ((p_3_9728[4] * (y_3_9739 as f64)) / p_3_9728[2]))));;
                self.f_R9_971_3(x_3_9735, (p_3_9728[1] - (y_3_9739 as f64)), p_3_9728[3], 1, &a_7100);
                if (p_3_9728[3] > 1.0) {
                    self.f_R9_971_4((x_3_9735 + 1), (p_3_9728[1] - (y_3_9739 as f64)), 1, 1, &b_7101);
                }
                y_3_9739 = y_3_9739 + 1;
            }
            x_4_9736 = i64f(m::round((p_3_9728[0] + p_3_9728[4])));;
            if (S_7094.d[5].get() > 0.4) {
                self.f_R9_971_3(x_4_9736, (p_3_9728[1] - p_3_9728[2]), p_3_9728[3], 1, &k_7093.sc_.get());
            }
            i_2_9726 = i_2_9726 + 1;
        }
        if (dr_7108 > 0.05) {
            x_5_9737 = 58;;
            'l6: while (x_5_9737 < 128) {
                f_3_9745 = (((x_5_9737 - 58) as f64) / 70.0);;
                y_4_9740 = (55.0 + (f_3_9745 * 9.0));;
                h_3_9733 = ((((3.0 + (f_3_9745 * 7.0)) * dr_7108) * (0.35 + (1.0 * self.f_n2_947_1((((x_5_9737 as f64) * 0.1) + 2.0), 4)))) * m::min(1.0, (((x_5_9737 - 57) as f64) / 8.0)));;
                n_3_9731 = 0;;
                'l7: while ((n_3_9731 as f64) < h_3_9733) {
                    self.f_dot9_972_4(x_5_9737, (y_4_9740 - (n_3_9731 as f64)), &(if ((n_3_9731 as f64) > (h_3_9733 - 1.5)) { k_7093.wt_.get() } else { (if ((n_3_9731 as f64) > (h_3_9733 * 0.45)) { k_7093.dr9_.get() } else { (if (n_3_9731 > 1) { k_7093.sc2_.get() } else { k_7093.sc_.get() }) }) }), f64::NAN);
                    n_3_9731 = n_3_9731 + 1;
                }
                x_5_9737 = x_5_9737 + 1;
            }
        }
    }

    fn f_p9_1001(&self, i_7116: i64) -> f64 {
        return ((((i_7116 * 7) % 38) as f64) / 42.0);
    }

    fn f_sht_988_1(&self, u_6967: f64, z_6968: i64) -> f64 {
        let mut z_6968 = z_6968;
        z_6968 = (i32i(z_6968) & i32i(127));;
        if (z_6968 > 63) {
            z_6968 = (127 - z_6968);;
        }
        return self.g_SHT_6535.r().get((i32i(i32i(z_6968) << (8 & 31)) + (i32i(i64f(m::floor(u_6967))) & i32i(255))));
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_stems_1002(&self, k_7117: &R<S9>, S_7118: &R<S6>, Q_7119: &Arr<Arr<f64>>) {
        let mut i_7120: i64 = 0;
        let mut p_7121: [f64; 5] = <[f64; 5]>::u();
        let mut j_7122: i64 = 0;
        let mut h_7123: f64 = f64::NAN;
        let mut b_7124: f64 = f64::NAN;
        let mut x_7125: f64 = f64::NAN;
        let mut y_7126: f64 = f64::NAN;
        let mut g_7127: f64 = f64::NAN;
        let mut q_7128: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7129: Arr<f64> = <Arr<f64>>::u();
        let mut hd_7130: Arr<f64> = <Arr<f64>>::u();
        let mut hl_7131: Arr<f64> = <Arr<f64>>::u();
        let mut w_7132: f64 = f64::NAN;
        let mut f_7133: f64 = f64::NAN;
        let mut wn_7134: f64 = f64::NAN;
        let mut b_2_9749: f64 = f64::NAN;
        let mut f_3_9753: i64 = 0;
        let mut x_3_9755: f64 = f64::NAN;
        let mut y_3_9757: f64 = f64::NAN;
        g_7127 = S_7118.d[5].get();
        q_7128 = self.f_mix_615(&Q_7119.get(10), &Q_7119.get(9), 0.35);
        q2_7129 = self.f_mix_615(&Q_7119.get(9), &Q_7119.get(8), 0.5);
        hd_7130 = self.f_mix_615(&Q_7119.get(8), &self.f_nq_970(&k_7117, [255.0, 216.0, 112.0]), 0.5);
        hl_7131 = self.f_mix_615(&hd_7130, &k_7117.wt_.get(), 0.45);
        wn_7134 = S_7118.d[7].get();
        if (g_7127 > 0.4) {
            hl_7131 = k_7117.sc_.get();;
        }
        i_7120 = 0;;
        'l1: while (i_7120 < 76) {
            'c1: {
                if (((i32i(i_7120) & i32i(1)) != 0) && (g_7127 > (0.1 + self.f_p9_1001(i_7120)))) {
                    break 'c1;
                }
                p_7121 = self.g_STM_6553.get(i_7120);;
                h_7123 = (p_7121[1] * (1.0 - (g_7127 * 0.3)));;
                w_7132 = (self.f_sht_988_1(((((p_7121[0] * 0.6) + 600.0) - (S_7118.d[16].get() * 16.0)) + 4096.0), 60) - 0.4);;
                b_7124 = ((h_7123 * ((0.1 + (wn_7134 * 0.5)) + ((wn_7134 * w_7132) * 1.1))) + (m::sin(((k_7117.t_.get() * (1.1 + (wn_7134 * 1.2))) + (p_7121[2] * 7.0))) * (0.5 + (wn_7134 * 0.8))));;
                b_2_9749 = self.f_clamp_2_3(b_7124, (-2), (h_7123 * 0.95));;
                j_7122 = 0;;
                'l2: while ((j_7122 as f64) < h_7123) {
                    f_7133 = ((j_7122 as f64) / h_7123);;
                    x_7125 = (p_7121[0] + ((b_2_9749 * f_7133) * f_7133));;
                    y_7126 = ((p_7121[3] - (j_7122 as f64)) + (((m::max(0.0, (b_2_9749 - (h_7123 * 0.4))) * f_7133) * f_7133) * 0.5));;
                    self.f_dot9_972_5(x_7125, y_7126, &(if (f_7133 > 0.45) { q2_7129.clone() } else { q_7128.clone() }), f64::NAN);
                    j_7122 = j_7122 + 1;
                }
                x_3_9755 = (p_7121[0] + b_2_9749);;
                y_3_9757 = ((p_7121[3] - h_7123) + (m::max(0.0, (b_2_9749 - (h_7123 * 0.4))) * 0.5));;
                if tr(p_7121[4]) {
                    f_3_9753 = (if (b_2_9749 > (h_7123 * 0.4)) { 1 } else { 0 });;
                    self.f_dot9_972_5(x_3_9755, y_3_9757, &hd_7130, f64::NAN);
                    self.f_dot9_972_5((x_3_9755 + (f_3_9753 as f64)), ((y_3_9757 - 1.0) + (f_3_9753 as f64)), &hl_7131, f64::NAN);
                    self.f_dot9_972_5((x_3_9755 + 1.0), y_3_9757, &hd_7130, f64::NAN);
                    self.f_dot9_972_5((x_3_9755 - ((if (f_3_9753 != 0) { 1 } else { 0 }) as f64)), ((y_3_9757 + 1.0) - (f_3_9753 as f64)), &hd_7130, f64::NAN);
                }
            }
            i_7120 = i_7120 + 1;
        }
    }

    fn f_halo_621_1(&self, cx_4177: f64, cy_4178: f64, r_4179: f64, q_4180: [f64; 3], a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: f64 = f64::NAN;
        let mut j_4183: f64 = f64::NAN;
        let mut rr_4184: f64 = f64::NAN;
        let mut v_4185: f64 = f64::NAN;
        let mut n_4186: f64 = f64::NAN;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8672: [f64; 3] = <[f64; 3]>::u();
        let mut v_2_8674: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8672 = self.f_C_1(q_4180);;
        cx_4177 = ((i32f(cx_4177) | i32i(0)) as f64);;
        cy_4178 = ((i32f(cy_4178) | i32i(0)) as f64);;
        j_4183 = m::max((-r_4179), (-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64.0)) {
            i_4182 = m::max((-r_4179), (-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128.0)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8674 = (1.0 - (m::sqrt(v_4185) / r_4179));;
                    v_2_8674 = (v_2_8674 * ((a_4181 * (0.5 + (0.5 * v_2_8674))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128.0) + cx_4177) + i_4182) * 3.0);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4186)) as f64) * q_2_8672[0]) * f_4187) * v_2_8674)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4186 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 1.0))) as f64) * q_2_8672[1]) * f_4187) * v_2_8674)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4186 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 2.0))) as f64) * q_2_8672[2]) * f_4187) * v_2_8674)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4182 = i_4182 + 1.0;
            }
            j_4183 = j_4183 + 1.0;
        }
    }

    fn f_rnd_1008(&self, S_7191: &R<S6>) -> f64 {
        S_7191.d[29].set(((S_7191.d[29].get() * 16807.0) % 2147483647.0));;
        return (S_7191.d[29].get() / 2147483647.0);
    }

    fn f_pick9_1009(&self, S_7192: &R<S6>, q_7193: &R<S18>, warm_7194: i64) {
        let mut r_7195: f64 = f64::NAN;
        let mut z_7196: f64 = f64::NAN;
        let mut m_7197: i64 = 0;
        let mut a_7198: f64 = f64::NAN;
        let mut b_7199: f64 = f64::NAN;
        let mut l_7200: f64 = f64::NAN;
        let mut X_7201: f64 = f64::NAN;
        r_7195 = self.f_rnd_1008(&S_7192);
        z_7196 = 0.0;
        a_7198 = self.f_rnd_1008(&S_7192);
        b_7199 = self.f_rnd_1008(&S_7192);
        l_7200 = ((46.0 + ((b_7199 * b_7199) * 4.0)) + (b_7199 * 13.0));
        q_7193.k_.set(-1.0);;
        m_7197 = 0;;
        'l1: while (m_7197 < 6) {
            z_7196 = (z_7196 + S_7192.I_.r().get(m_7197));;
            if (r_7195 < z_7196) {
                q_7193.k_.set((m_7197 as f64));;
                break 'l1;
            }
            m_7197 = m_7197 + 1;
        }
        {  let t0 = (self.f_rnd_1008(&S_7192) * 0.8); q_7193.w_.set(t0); };
        if (q_7193.k_.get() < 0.0) {
            return;
        }
        X_7201 = (a_7198 * 128.0);;
        q_7193.g_.set(1.0);;
        if ((X_7201 > 100.0) && (b_7199 < 0.66)) {
            l_7200 = (if (X_7201 > 121.0) { 32.0 } else { (36.0 + (b_7199 * 10.0)) });;
            q_7193.g_.set(2.0);;
        }
        {  let t1 = (if (warm_7194 != 0) { (self.f_rnd_1008(&S_7192) * 60.0) } else { (-2.0 - (self.f_rnd_1008(&S_7192) * 26.0)) }); q_7193.y_.set(t1); };
        q_7193.s_.set(vgf(&self.g_SLN_6568, q_7193.k_.get()));;
        q_7193.l_.set(l_7200);;
        q_7193.x_.set((X_7201 - (q_7193.s_.get() * (l_7200 - q_7193.y_.get()))));;
        q_7193.b_.set(0.0);;
        {  let t2 = (self.f_rnd_1008(&S_7192) * 6.0); q_7193.h_.set(t2); };
        {  let t3 = (vgf(&self.g_VEL_6569, q_7193.k_.get()) * (0.85 + (self.f_rnd_1008(&S_7192) * 0.3))); q_7193.v_.set(t3); };
        if (q_7193.y_.get() > l_7200) {
            q_7193.y_.set((l_7200 - 1.0));;
        }
    }

    fn f_fall_1010(&self, k_7202: &R<S9>, S_7203: &R<S6>, fresh_7204: bool) {
        let mut i_7205: i64 = 0;
        let mut j_7206: i64 = 0;
        let mut q_7207: R<S18> = <R<S18>>::u();
        let mut n_7208: i64 = 0;
        let mut A_7209: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut I_7210: Ta<f64> = <Ta<f64>>::u();
        let mut to_7211: f64 = f64::NAN;
        let mut L_7212: i64 = 0;
        let mut x_7213: f64 = f64::NAN;
        let mut y_7214: f64 = f64::NAN;
        let mut c1_7215: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7216: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7217: Arr<f64> = <Arr<f64>>::u();
        let mut f_7218: f64 = f64::NAN;
        let mut sum_7219: f64 = f64::NAN;
        let mut i_2_9779: i64 = 0;
        let mut i_3_9780: i64 = 0;
        let mut i_4_9781: i64 = 0;
        let mut i_5_9782: i64 = 0;
        let mut q_3_9785: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9786: i64 = 0;
        let mut y_2_9788: i64 = 0;
        let mut j_3_9791: i64 = 0;
        n_7208 = 170;
        A_7209 = S_7203.dp_.get();
        I_7210 = S_7203.I_.get();
        c1_7215 = k_7202.r1_.get();
        c2_7216 = k_7202.r2_.get();
        cs_7217 = k_7202.wt_.get();
        sum_7219 = 0.0;
        i_7205 = 0;;
        'l1: while (i_7205 < 6) {
            to_7211 = (if ((self.g_KIND_6567.getf(S_7203.d[0].get()) == (i_7205 as f64)) && (S_7203.d[3].get() > 3.0)) { self.g_RATE_6566.getf(S_7203.d[0].get()) } else { 0.0 });;
            I_7210.set(i_7205, (if (to_7211 > I_7210.get(i_7205)) { m::min(to_7211, (I_7210.get(i_7205) + (k_7202.dt_.get() * (0.012 + (I_7210.get(i_7205) * 0.45))))) } else { m::max(to_7211, (I_7210.get(i_7205) - (k_7202.dt_.get() * (0.02 + (I_7210.get(i_7205) * 0.4))))) }));;
            sum_7219 = (sum_7219 + I_7210.get(i_7205));;
            i_7205 = i_7205 + 1;
        }
        if fresh_7204 {
            S_7203.d[29].set(4711.0);;
            i_2_9779 = 0;;
            'l2: while (i_2_9779 < 6) {
                I_7210.set(i_2_9779, (if (self.g_KIND_6567.getf(S_7203.d[0].get()) == (i_2_9779 as f64)) { self.g_RATE_6566.getf(S_7203.d[0].get()) } else { 0.0 }));;
                i_2_9779 = i_2_9779 + 1;
            }
            i_3_9780 = 0;;
            'l3: while (i_3_9780 < n_7208) {
                let _ = A_7209.push(R::new(S18 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_9780 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.1), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                self.f_pick9_1009(&S_7203, &A_7209.get(i_3_9780), 1);
                i_3_9780 = i_3_9780 + 1;
            }
        }
        if ((sum_7219 < 0.003) && !tr(S_7203.d[28].get())) {
            return;
        }
        S_7203.d[28].set((false as i64 as f64));;
        i_4_9781 = 0;;
        'l4: while (i_4_9781 < n_7208) {
            'c4: {
                q_7207 = A_7209.get(i_4_9781);;
                if (q_7207.k_.get() < 0.0) {
                    {  let t0 = q_7207.w_.get(); let t1 = (t0 - k_7202.dt_.get()); q_7207.w_.set(t1);  };
                    if ((q_7207.w_.get() < 0.0) && (sum_7219 > 0.004)) {
                        self.f_pick9_1009(&S_7203, &q_7207, 0);
                    }
                    break 'c4;
                }
                S_7203.d[28].set((true as i64 as f64));;
                if tr(q_7207.b_.get()) {
                    {  let t2 = q_7207.vy_.get(); let t3 = (t2 + (95.0 * k_7202.dt_.get())); q_7207.vy_.set(t3);  };
                    {  let t4 = q_7207.y_.get(); let t5 = (t4 + (q_7207.vy_.get() * k_7202.dt_.get())); q_7207.y_.set(t5);  };
                    {  let t6 = q_7207.x_.get(); let t7 = (t6 + (q_7207.s_.get() * k_7202.dt_.get())); q_7207.x_.set(t7);  };
                    if (q_7207.y_.get() > q_7207.l_.get()) {
                        q_7207.y_.set(q_7207.l_.get());;
                        {  let t8 = q_7207.b_.get(); let n_ = t8 + 1.0; q_7207.b_.set(n_);  };
                        q_7207.vy_.set(-14.0);;
                        if (q_7207.b_.get() > 4.0) {
                            q_7207.k_.set(-1.0);;
                            break 'c4;
                        }
                    }
                    self.f_dot9_972_5(q_7207.x_.get(), (q_7207.y_.get() - 1.0), &cs_7217, f64::NAN);
                    self.f_dot9_972_5((q_7207.x_.get() + 1.0), (q_7207.y_.get() - 1.0), &cs_7217, f64::NAN);
                    self.f_dot9_972_5(q_7207.x_.get(), q_7207.y_.get(), &cs_7217, f64::NAN);
                    self.f_dot9_972_5((q_7207.x_.get() + 1.0), q_7207.y_.get(), &c2_7216, f64::NAN);
                    break 'c4;
                }
                if (((q_7207.k_.get() == 4.0) && (self.g_KIND_6567.getf(S_7203.d[0].get()) != 4.0)) && (self.f_rnd_1008(&S_7203) < (k_7202.dt_.get() * 0.22))) {
                    q_7207.k_.set(-1.0);;
                    break 'c4;
                }
                {  let t9 = q_7207.y_.get(); let t10 = (t9 + (q_7207.v_.get() * k_7202.dt_.get())); q_7207.y_.set(t10);  };
                {  let t11 = q_7207.x_.get(); let t12 = (t11 + ((q_7207.v_.get() * q_7207.s_.get()) * k_7202.dt_.get())); q_7207.x_.set(t12);  };
                if (q_7207.y_.get() >= q_7207.l_.get()) {
                    if (q_7207.k_.get() == 2.0) {
                        q_7207.b_.set(1.0);;
                        {  let t13 = (-14.0 - (self.f_rnd_1008(&S_7203) * 13.0)); q_7207.vy_.set(t13); };
                        {  let t14 = ((self.f_rnd_1008(&S_7203) * 14.0) - 5.0); q_7207.s_.set(t14); };
                        if (q_7207.g_.get() == 2.0) {
                            {  let t15 = (52.0 + (self.f_rnd_1008(&S_7203) * 9.0)); q_7207.l_.set(t15); };
                            {  let t16 = (3.0 + (self.f_rnd_1008(&S_7203) * 8.0)); q_7207.s_.set(t16); };
                            q_7207.g_.set(1.0);;
                        }
                        break 'c4;
                    }
                    if ((q_7207.k_.get() != 4.0) && (S_7203.spl_.r().len() < 40)) {
                        let _ = S_7203.spl_.r().push(Arr::<f64>::of(vec![q_7207.x_.get(), q_7207.l_.get(), 0.01]));
                    }
                    self.f_pick9_1009(&S_7203, &q_7207, 0);
                    break 'c4;
                }
                x_7213 = q_7207.x_.get();;
                y_7214 = q_7207.y_.get();;
                if (q_7207.k_.get() == 4.0) {
                    x_2_9786 = i64f(m::round((x_7213 + (m::sin(((k_7202.t_.get() * 0.9) + q_7207.h_.get())) * 1.8))));;
                    y_2_9788 = i64f(m::round(y_7214));;
                    self.f_dot9_972_2(x_2_9786, y_2_9788, &cs_7217, f64::NAN);
                    if (q_7207.f_.get() == 1.0) {
                        self.f_dot9_972_2((x_2_9786 + 1), y_2_9788, &cs_7217, f64::NAN);
                        self.f_dot9_972_2(x_2_9786, (y_2_9788 + 1), &cs_7217, f64::NAN);
                        self.f_dot9_972_2((x_2_9786 + 1), (y_2_9788 + 1), &c2_7216, f64::NAN);
                    }
                    break 'c4;
                }
                if (q_7207.k_.get() == 2.0) {
                    self.f_dot9_972_5(x_7213, y_7214, &cs_7217, f64::NAN);
                    self.f_dot9_972_5((x_7213 + 1.0), y_7214, &cs_7217, f64::NAN);
                    self.f_dot9_972_5(x_7213, (y_7214 + 1.0), &cs_7217, f64::NAN);
                    self.f_dot9_972_5((x_7213 + 1.0), (y_7214 + 1.0), &c2_7216, f64::NAN);
                    break 'c4;
                }
                if (q_7207.k_.get() == 3.0) {
                    if ((i32i(i_4_9781) & i32i(1)) != 0) {
                        self.f_dot9_972_5(x_7213, y_7214, &cs_7217, f64::NAN);
                        self.f_dot9_972_5((x_7213 + 1.0), y_7214, &cs_7217, f64::NAN);
                        self.f_dot9_972_5(x_7213, (y_7214 + 1.0), &c2_7216, f64::NAN);
                    } else {
                        j_7206 = 0;;
                        'l5: while (j_7206 < 3) {
                            self.f_dot9_972_5((x_7213 - ((j_7206 as f64) * q_7207.s_.get())), (y_7214 - (j_7206 as f64)), &c2_7216, (0.9 - ((j_7206 as f64) * 0.2)));
                            j_7206 = j_7206 + 1;
                        }
                    }
                    break 'c4;
                }
                L_7212 = ((if (q_7207.k_.get() == 1.0) { 9 } else { (if (q_7207.k_.get() == 5.0) { 6 } else { 4 }) }) - (if (q_7207.f_.get() < 1.0) { 2 } else { 0 }));;
                j_3_9791 = 0;;
                'l6: while (j_3_9791 < L_7212) {
                    self.f_dot9_972_5((x_7213 - ((j_3_9791 as f64) * q_7207.s_.get())), (y_7214 - (j_3_9791 as f64)), &(if ((j_3_9791 < 2) && (q_7207.f_.get() == 1.0)) { c1_7215.clone() } else { c2_7216.clone() }), ((if (q_7207.f_.get() < 1.0) { 0.5 } else { 0.85 }) * (1.0 - (((j_3_9791 as f64) / (L_7212 as f64)) * 0.6))));
                    j_3_9791 = j_3_9791 + 1;
                }
            }
            i_4_9781 = i_4_9781 + 1;
        }
        i_5_9782 = (S_7203.spl_.r().len() - 1);;
        'l7: while (i_5_9782 >= 0) {
            'c7: {
                q_3_9785 = S_7203.spl_.r().get(i_5_9782);;
                {  let t17 = q_3_9785.get(2); let t18 = (t17 + (k_7202.dt_.get() * 3.6)); q_3_9785.set(2, t18);  };
                f_7218 = q_3_9785.get(2);;
                if (f_7218 > 1.0) {
                    let _ = S_7203.spl_.r().splice((i_5_9782 as f64), 1.0, vec![]);
                    break 'c7;
                }
                self.f_dot9_972_5(((q_3_9785.get(0) - 1.0) - (f_7218 * 2.0)), ((q_3_9785.get(1) - 1.0) - f_7218), &c1_7215, (0.75 * (1.0 - f_7218)));
                self.f_dot9_972_5(((q_3_9785.get(0) + 1.0) + (f_7218 * 2.0)), ((q_3_9785.get(1) - 1.0) - f_7218), &c1_7215, (0.75 * (1.0 - f_7218)));
            }
            i_5_9782 = i_5_9782 - 1;
        }
    }

    fn f_stage_1019(&self, k_7281: &R<S9>, S_7282: &R<S6>, Q_7283: &Arr<Arr<f64>>, fresh_7284: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7285: i64 = 0;
        let mut v_7286: f64 = f64::NAN;
        let mut f_7287: f64 = f64::NAN;
        let mut v_3_9808: R<S13> = <R<S13>>::u();
        let mut i_3_9810: i64 = 0;
        f_7287 = S_7282.d[19].get();
        {  let t0 = S_7282.d[13].get(); let t1 = (t0 * (1.0 - (0.45 * k_7281.nW_.get()))); S_7282.d[13].set(t1);  };
        self.f_beam_983(&k_7281, &S_7282, &Q_7283, 14, 57);
        {  let t2 = S_7282.d[13].get(); let t3 = (t2 / (1.0 - (0.45 * k_7281.nW_.get()))); S_7282.d[13].set(t3);  };
        self.f_pools_1012(&k_7281, &S_7282, &Q_7283);
        self.f_stones_1011(&k_7281, &S_7282);
        self.f_shades_1013(&k_7281, &S_7282);
        self.f_dust_1006(&k_7281, &S_7282);
        self.f_sea_1003(&k_7281, &S_7282, &Q_7283, 0);
        self.f_trainlamp_992(&k_7281, &S_7282);
        self.f_poles_994(&k_7281, &S_7282, 0);
        self.f_windpump_996(&k_7281, &S_7282);
        self.f_barn_997(&k_7281, &S_7282);
        self.f_herd_1005(&k_7281, &S_7282);
        self.f_sea_1003(&k_7281, &S_7282, &Q_7283, 1);
        self.f_poles_994(&k_7281, &S_7282, 1);
        self.f_weed_1004(&k_7281, &S_7282);
        self.f_fence_998(&k_7281, &S_7282);
        self.f_stems_1002(&k_7281, &S_7282, &Q_7283);
        if (f_7287 > 0.05) {
            v_7286 = (((0.34 * f_7287) * S_7282.w_.r().get(10)) + ((0.2 * f_7287) * S_7282.w_.r().get(11)));;
            i_7285 = ((45 * 128) * 3);;
            'l1: while (i_7285 < (8192 * 3)) {
                { let t4 = i_7285; let t5 = l_g_fb_5.geti(t4); let t6 = ((t5 as f64) + (((k_7281.gq_.r().get(0) - (l_g_fb_5.geti(i_7285) as f64)) * v_7286) * 0.4)); l_g_fb_5.set(t4, t6);  };
                { let t7 = (i_7285 + 1); let t8 = l_g_fb_5.geti(t7); let t9 = ((t8 as f64) + (((k_7281.gq_.r().get(1) - (l_g_fb_5.geti((i_7285 + 1)) as f64)) * v_7286) * 0.4)); l_g_fb_5.set(t7, t9);  };
                { let t10 = (i_7285 + 2); let t11 = l_g_fb_5.geti(t10); let t12 = ((t11 as f64) + (((k_7281.gq_.r().get(2) - (l_g_fb_5.geti((i_7285 + 2)) as f64)) * v_7286) * 0.4)); l_g_fb_5.set(t10, t12);  };
                i_7285 = (i_7285 + 3);;
            }
        }
        i_3_9810 = 0;;
        'l2: while (i_3_9810 < k_7281.G_.r().len()) {
            v_3_9808 = k_7281.G_.r().get(i_3_9810);;
            if (v_3_9808._4_.get() > 0.02) {
                self.f_halo_621_1(v_3_9808._0_.get(), v_3_9808._1_.get(), v_3_9808._2_.get(), v_3_9808._3_.get(), v_3_9808._4_.get());
            }
            i_3_9810 = i_3_9810 + 1;
        }
        self.f_fall_1010(&k_7281, &S_7282, fresh_7284);
    }

    fn f_anon_1020(&self, c_7288: &R<S7>, o_7289: &R<S0>) {
        let mut k_7290: R<S9> = <R<S9>>::u();
        let mut S_7291: R<S6> = <R<S6>>::u();
        let mut on_7292: f64 = f64::NAN;
        let mut fresh_7293: bool = false;
        let mut w_7294: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7295: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut R_7296: Ta<f32> = <Ta<f32>>::u();
        k_7290 = self.f_wk_88(&c_7288, &o_7289);
        S_7291 = c_7288.st_.r().sp9_.get();
        on_7292 = (if (o_7289.page_.get().some() && !((self.g_IX_6464.dg(o_7289.page_.get())).is_nan())) { self.g_IX_6464.dg(o_7289.page_.get()) } else { ((if k_7290.storm_.get() { 11 } else { (if k_7290.snow_.get() { 9 } else { (if k_7290.rain_.get() { 5 } else { (if k_7290.cloudy_.get() { 3 } else { (if (o_7289.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7293 = !S_7291.clone().some();
        self.f_place_987();
        self.f_sky0_955();
        if fresh_7293 {
            S_7291 = { let t0 = c_7288.st_.get(); let t1 = self.f_newstate_1018(&k_7290, on_7292); t0.sp9_.set(t1.clone()); t1 };;
        }
        if !same(S_7291.d[0].get(), on_7292) {
            S_7291.d[0].set(on_7292);;
            S_7291.d[3].set(0.0);;
        }
        {  let t2 = S_7291.d[3].get(); let t3 = (t2 + k_7290.dt_.get()); S_7291.d[3].set(t3);  };
        {  let t4 = S_7291.d[27].get(); let n_ = t4 + 1.0; S_7291.d[27].set(n_);  };
        self.f_clock_1015(&k_7290, &S_7291, on_7292, fresh_7293);
        w_7294 = S_7291.w_.get();;
        Q_7295 = self.f_tints_968(&k_7290, &w_7294);;
        self.f_palette9_1017(&k_7290, &S_7291, &Q_7295);
        self.f_flash_965(&k_7290, &S_7291);
        self.f_events_1007(&k_7290, &S_7291, on_7292);
        if (fresh_7293 || ((i32f(S_7291.d[27].get()) & i32i(1)) != 0)) {
            if !fresh_7293 {
                self.g_fb_5.put(&S_7291.kb_.r(), f64::NAN);
            }
            R_7296 = self.f_steps_969(&Arr::<Arr<f64>>::of(vec![Q_7295.get(3), Q_7295.get(4), self.f_mix_615(&Q_7295.get(4), &Q_7295.get(5), 0.55), Q_7295.get(5), Q_7295.get(6)]));;
            self.f_skyfill_974(&k_7290, &S_7291, &Q_7295);
            self.f_milky_976(&k_7290, &S_7291);
            self.f_lights_975(&k_7290, &S_7291, &Q_7295);
            self.f_rainbow_984(&k_7290, &S_7291);
            self.f_clouds_977(&k_7290, &S_7291, &R_7296);
            self.f_lower_978(&k_7290, &S_7291, &R_7296, 1);
            self.f_lower_978(&k_7290, &S_7291, &R_7296, 8);
            self.f_curtains_981(&k_7290, &S_7291, &k_7290.rq_.get());
            self.f_shaft_982(&k_7290, &S_7291);
            self.f_tower_967(&k_7290, &S_7291, &Q_7295);
            self.f_shelf_979(&k_7290, &S_7291, &R_7296);
            if fresh_7293 {
                self.f_plain_989(&k_7290, &S_7291, &Q_7295);
            }
            self.f_far_990(&k_7290, &S_7291, &Q_7295);
            S_7291.kb_.r().put(&self.g_fb_5, f64::NAN);
        } else {
            self.g_fb_5.put(&S_7291.kb_.r(), f64::NAN);
            self.f_plain_989(&k_7290, &S_7291, &Q_7295);
            S_7291.kb_.r().put(&self.g_fb_5, f64::NAN);
        }
        self.f_stage_1019(&k_7290, &S_7291, &Q_7295, fresh_7293);
    }

    fn f___frame_1023(&self, op_7298: f64, t_7299: f64, dt_7300: f64, tod_7301: Sym, wx_7302: Sym, wind_7303: f64, page_7304: Sym, haze_7305: f64, lights_7306: bool, k_7307: f64, tt_7308: f64, p_7309: f64) {
        let mut o_7310: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_1022();
        }
        if (op_7298 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), sp9_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7310 = R::new(S0 { tod_: Cell::new(tod_7301), wx_: Cell::new(wx_7302), wind_: Cell::new(wind_7303), haze_: Cell::new(haze_7305), lights_: Cell::new(lights_7306), future_: Cell::new(wx_7302), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7304) });
        self.g___c_310.t_.set(t_7299);;
        self.g___c_310.dt_.set(dt_7300);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1020(&self.g___c_310, &o_7310);
        self.f_noClip_19();
    }

    fn f_anon_945(&self) -> Ta<f32> {
        let mut a_6593: Ta<f32> = <Ta<f32>>::u();
        let mut i_6594: i64 = 0;
        a_6593 = Ta::<f32>::new(4096.0);
        i_6594 = 0;;
        'l1: while (i_6594 < 4096) {
            { let t0 = i_6594; let t1 = self.f_hsh_84_1((((i_6594 as f64) * 2.17) + 41.0)); a_6593.set(t0, t1); };
            i_6594 = i_6594 + 1;
        }
        return a_6593.clone();
    }

    fn f_anon_944(&self) {
        self.g_NV_6471.set(self.f_anon_945());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            944 => { self.f_anon_944(); },
            _ => undef_fn(f_),
        }
    }
}
